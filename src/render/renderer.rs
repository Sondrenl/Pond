use objc2::msg_send;
use objc2::runtime::{AnyObject, Bool};
use std::ffi::c_void;
use std::sync::Arc;
use tiny_skia::PixmapMut;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::render::fish_draw::FishDrawer;
use crate::simulation::world::PondWorld;

/// CoreFoundation `kCFNumberSInt32Type` (32-bit signed integer).
const CF_NUMBER_SINT32_TYPE: isize = 3;
/// `kCALayerWidthSizable | kCALayerHeightSizable` (`unsigned int` in `CALayer.h`).
const CA_LAYER_AUTORESIZING_WIDTH_HEIGHT: u32 = (1 << 1) | (1 << 4);
/// FourCC `'RGBA'` (`0x52474241`) premultiplied 32-bit RGBA matching `tiny-skia`.
const PIXEL_FORMAT_RGBA: i32 = 0x52474241;
/// Triple-buffered IOSurface pool so WindowServer compositing never races CPU writes.
const SURFACE_COUNT: usize = 3;

#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {
    static kIOSurfaceWidth: *const c_void;
    static kIOSurfaceHeight: *const c_void;
    static kIOSurfaceBytesPerRow: *const c_void;
    static kIOSurfaceBytesPerElement: *const c_void;
    static kIOSurfacePixelFormat: *const c_void;

    fn IOSurfaceCreate(properties: *const c_void) -> *mut c_void;
    fn IOSurfaceLock(buffer: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceUnlock(buffer: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceGetBaseAddress(buffer: *mut c_void) -> *mut c_void;
    fn IOSurfaceGetBytesPerRow(buffer: *mut c_void) -> usize;
    fn IOSurfaceGetAllocSize(buffer: *mut c_void) -> usize;
    fn IOSurfaceIsInUse(buffer: *mut c_void) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;

    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        numValues: isize,
        keyCallBacks: *const c_void,
        valueCallBacks: *const c_void,
    ) -> *mut c_void;
    fn CFNumberCreate(
        allocator: *const c_void,
        theType: isize,
        valuePtr: *const c_void,
    ) -> *mut c_void;
    fn CFRelease(cf: *const c_void);
}

struct SurfaceLayout {
    width_i32: i32,
    height_i32: i32,
    bytes_per_row_i32: i32,
    bytes_per_row: usize,
    buffer_size: usize,
}

fn validate_surface_layout(width: u32, height: u32) -> Result<SurfaceLayout, String> {
    if width == 0 || height == 0 {
        return Err(format!(
            "invalid non-positive surface dimensions: {width}x{height}"
        ));
    }
    let width_i32 = i32::try_from(width).map_err(|_| "surface width exceeds i32::MAX")?;
    let height_i32 = i32::try_from(height).map_err(|_| "surface height exceeds i32::MAX")?;
    let bytes_per_row_u32 = width
        .checked_mul(4)
        .ok_or_else(|| "surface bytes_per_row overflow".to_string())?;
    let bytes_per_row_i32 =
        i32::try_from(bytes_per_row_u32).map_err(|_| "surface bytes_per_row exceeds i32::MAX")?;
    let bytes_per_row = bytes_per_row_u32 as usize;
    let buffer_size = bytes_per_row
        .checked_mul(height as usize)
        .ok_or_else(|| "surface buffer size overflow".to_string())?;

    Ok(SurfaceLayout {
        width_i32,
        height_i32,
        bytes_per_row_i32,
        bytes_per_row,
        buffer_size,
    })
}

/// Allocates and validates a hardware-shared `IOSurface`.
fn create_iosurface(width: u32, height: u32) -> Result<*mut c_void, String> {
    let layout = validate_surface_layout(width, height)?;
    let bpe_val = 4i32;
    let pix_val = PIXEL_FORMAT_RGBA;

    unsafe {
        let v_width = CFNumberCreate(
            std::ptr::null(),
            CF_NUMBER_SINT32_TYPE,
            (&raw const layout.width_i32).cast(),
        );
        let v_height = CFNumberCreate(
            std::ptr::null(),
            CF_NUMBER_SINT32_TYPE,
            (&raw const layout.height_i32).cast(),
        );
        let v_bpr = CFNumberCreate(
            std::ptr::null(),
            CF_NUMBER_SINT32_TYPE,
            (&raw const layout.bytes_per_row_i32).cast(),
        );
        let v_bpe = CFNumberCreate(
            std::ptr::null(),
            CF_NUMBER_SINT32_TYPE,
            (&raw const bpe_val).cast(),
        );
        let v_pix = CFNumberCreate(
            std::ptr::null(),
            CF_NUMBER_SINT32_TYPE,
            (&raw const pix_val).cast(),
        );

        let values = [v_width, v_height, v_bpr, v_bpe, v_pix];
        if values.iter().any(|v| v.is_null()) {
            for v in values {
                if !v.is_null() {
                    CFRelease(v);
                }
            }
            return Err("CFNumberCreate returned null".to_string());
        }

        let keys = [
            kIOSurfaceWidth,
            kIOSurfaceHeight,
            kIOSurfaceBytesPerRow,
            kIOSurfaceBytesPerElement,
            kIOSurfacePixelFormat,
        ];

        let dict = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr().cast(),
            keys.len() as isize,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        );
        for v in values {
            CFRelease(v);
        }
        if dict.is_null() {
            return Err("CFDictionaryCreate returned null".to_string());
        }

        let surface = IOSurfaceCreate(dict);
        CFRelease(dict);
        if surface.is_null() {
            return Err(format!("IOSurfaceCreate failed for {width}x{height}"));
        }

        let actual_bpr = IOSurfaceGetBytesPerRow(surface);
        let actual_alloc = IOSurfaceGetAllocSize(surface);
        if actual_bpr != layout.bytes_per_row || actual_alloc < layout.buffer_size {
            CFRelease(surface);
            return Err(format!(
                "IOSurface stride/size mismatch: got bpr={actual_bpr}, alloc={actual_alloc}, expected bpr={}, size={}",
                layout.bytes_per_row, layout.buffer_size
            ));
        }

        Ok(surface)
    }
}

fn create_surface_pool(width: u32, height: u32) -> Result<[*mut c_void; SURFACE_COUNT], String> {
    let mut surfaces = [std::ptr::null_mut(); SURFACE_COUNT];
    for slot in &mut surfaces {
        match create_iosurface(width, height) {
            Ok(s) => *slot = s,
            Err(e) => {
                release_surface_pool(&mut surfaces);
                return Err(e);
            }
        }
    }
    Ok(surfaces)
}

fn release_surface_pool(surfaces: &mut [*mut c_void; SURFACE_COUNT]) {
    unsafe {
        for slot in surfaces.iter_mut() {
            if !slot.is_null() {
                CFRelease(*slot);
                *slot = std::ptr::null_mut();
            }
        }
    }
}

struct SurfaceLockGuard(*mut c_void);

impl Drop for SurfaceLockGuard {
    fn drop(&mut self) {
        unsafe {
            IOSurfaceUnlock(self.0, 0, std::ptr::null_mut());
        }
    }
}

/// Ultra-low power hardware-accelerated rendering pipeline.
///
/// Employs triple-buffered `IOSurface`s directly attached to a `CALayer`.
/// This eliminates client-to-WindowServer bitmap copies, allowing the macOS compositor
/// to sample frames directly on the GPU with minimal CPU overhead.
pub struct PondRenderer {
    _window: Arc<Window>,
    sublayer: *mut AnyObject,
    surfaces: [*mut c_void; SURFACE_COUNT],
    current_surface: usize,
    width: u32,
    height: u32,
    buffer_size: usize,
}

impl PondRenderer {
    /// Initializes the CoreAnimation sublayer and triple-buffered IOSurfaces.
    pub fn new(
        window: Arc<Window>,
        buffer_width: u32,
        buffer_height: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let layout = validate_surface_layout(buffer_width, buffer_height)?;
        let raw_handle = window.window_handle()?.as_raw();

        let root_layer: *mut AnyObject = match raw_handle {
            RawWindowHandle::AppKit(handle) => {
                let view: *mut AnyObject = handle.ns_view.as_ptr().cast();
                let _: () = unsafe { msg_send![view, setWantsLayer: Bool::YES] };
                let layer: *mut AnyObject = unsafe { msg_send![view, layer] };
                if layer.is_null() {
                    return Err("Failed to acquire root CALayer".into());
                }
                layer
            }
            _ => return Err("Expected AppKit window handle on macOS".into()),
        };

        let surfaces = create_surface_pool(buffer_width, buffer_height)?;

        let sublayer: *mut AnyObject = unsafe {
            let cls = objc2::class!(CALayer);
            let layer: *mut AnyObject = msg_send![cls, layer];
            if layer.is_null() {
                let mut pool = surfaces;
                release_surface_pool(&mut pool);
                return Err("Failed to allocate CALayer sublayer".into());
            }
            let bounds: objc2_foundation::NSRect = msg_send![root_layer, bounds];
            let _: () = msg_send![layer, setFrame: bounds];
            let _: () = msg_send![layer, setOpaque: Bool::NO];
            let _: () = msg_send![layer, setAutoresizingMask: CA_LAYER_AUTORESIZING_WIDTH_HEIGHT];
            let _: () = msg_send![root_layer, addSublayer: layer];
            layer
        };

        Ok(Self {
            _window: window,
            sublayer,
            surfaces,
            current_surface: 0,
            width: buffer_width,
            height: buffer_height,
            buffer_size: layout.buffer_size,
        })
    }

    /// Resizes the hardware IOSurface pool when screen dimensions change.
    /// Allocates replacements before releasing old surfaces so failures preserve valid state.
    pub fn resize(
        &mut self,
        buffer_width: u32,
        buffer_height: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.width == buffer_width && self.height == buffer_height {
            return Ok(());
        }
        let layout = validate_surface_layout(buffer_width, buffer_height)?;
        let new_surfaces = create_surface_pool(buffer_width, buffer_height)?;
        release_surface_pool(&mut self.surfaces);
        self.surfaces = new_surfaces;
        self.current_surface = 0;
        self.width = buffer_width;
        self.height = buffer_height;
        self.buffer_size = layout.buffer_size;
        Ok(())
    }

    /// Renders all active ripples and koi fish directly into an available hardware `IOSurface`
    /// and flips the layer contents with zero CPU-to-GPU memory copies.
    pub fn render(&mut self, world: &PondWorld) -> Result<(), Box<dyn std::error::Error>> {
        // Pick the next surface not currently held by WindowServer's compositor.
        let mut chosen = None;
        for offset in 0..SURFACE_COUNT {
            let idx = (self.current_surface + offset) % SURFACE_COUNT;
            let candidate = self.surfaces[idx];
            if !candidate.is_null() && !unsafe { IOSurfaceIsInUse(candidate) } {
                chosen = Some((idx, candidate));
                break;
            }
        }
        let Some((idx, surface)) = chosen else {
            // All surfaces are currently being sampled by WindowServer; skip frame cleanly.
            return Ok(());
        };
        self.current_surface = (idx + 1) % SURFACE_COUNT;

        unsafe {
            let lock_status = IOSurfaceLock(surface, 0, std::ptr::null_mut());
            if lock_status != 0 {
                return Err(format!("IOSurfaceLock failed with status {lock_status}").into());
            }
            let _lock_guard = SurfaceLockGuard(surface);

            let base_addr = IOSurfaceGetBaseAddress(surface) as *mut u8;
            if base_addr.is_null() {
                return Err("IOSurfaceGetBaseAddress returned null".into());
            }
            let slice = std::slice::from_raw_parts_mut(base_addr, self.buffer_size);

            // 1. Transparent background: zero out all RGBA bytes
            slice.fill(0);

            // 2. Anti-aliased 2D vector rasterization
            if let Some(mut pixmap) = PixmapMut::from_bytes(slice, self.width, self.height) {
                for ripple in &world.ripples {
                    FishDrawer::draw_ripple(&mut pixmap, ripple);
                }

                for fish in &world.fish {
                    FishDrawer::draw_fish(&mut pixmap, fish);
                }
            }
        }

        // 3. Hardware zero-copy presentation: pass IOSurface pointer directly to CALayer
        unsafe {
            let catransaction = objc2::class!(CATransaction);
            let _: () = msg_send![catransaction, begin];
            let _: () = msg_send![catransaction, setDisableActions: Bool::YES];
            let _: () = msg_send![self.sublayer, setContents: surface as *mut AnyObject];
            let _: () = msg_send![catransaction, commit];
        }

        Ok(())
    }
}

impl Drop for PondRenderer {
    fn drop(&mut self) {
        unsafe {
            if !self.sublayer.is_null() {
                let _: () =
                    msg_send![self.sublayer, setContents: std::ptr::null_mut::<AnyObject>()];
                let _: () = msg_send![self.sublayer, removeFromSuperlayer];
            }
        }
        release_surface_pool(&mut self.surfaces);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_surface_layout_validation_rejects_invalid_and_overflow() {
        assert!(validate_surface_layout(0, 600).is_err());
        assert!(validate_surface_layout(800, 0).is_err());
        assert!(validate_surface_layout(u32::MAX, 10).is_err());
        assert!(validate_surface_layout(i32::MAX as u32, 10).is_err());

        let ok = validate_surface_layout(800, 600).unwrap();
        assert_eq!(ok.bytes_per_row, 3200);
        assert_eq!(ok.buffer_size, 3200 * 600);
    }

    #[test]
    fn test_iosurface_create_and_release_valid_and_invalid() {
        assert!(create_iosurface(0, 600).is_err());
        assert!(create_iosurface(u32::MAX, 100).is_err());

        let surface = create_iosurface(800, 600).expect("valid 16px-aligned IOSurface");
        assert!(!surface.is_null());
        unsafe { CFRelease(surface) };
    }
}
