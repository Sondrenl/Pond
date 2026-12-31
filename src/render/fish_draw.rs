use crate::simulation::fish::{KoiFish, KoiVariety};
use crate::simulation::ripple::Ripple;
use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, PixmapMut, Stroke, Transform,
};

const N: usize = KoiFish::SPINE_SEGMENTS;
/// Classic top-down koi silhouette: rounded bullet snout, plump shoulders,
/// and a smooth gradual taper down to a sleek caudal wrist.
const BASE_WIDTHS: [f32; N] = [6.4, 11.0, 13.8, 13.4, 12.0, 10.2, 8.3, 6.5, 4.9, 3.5, 2.4];

#[derive(Clone, Copy)]
struct FishPalette {
    body: (u8, u8, u8, u8),
    primary: (u8, u8, u8, u8),
    secondary: (u8, u8, u8, u8),
    fin: (u8, u8, u8, u8),
    /// Soft tone-on-tone contour & subtle detail color (never harsh black ink).
    edge: (u8, u8, u8, u8),
    ray: (u8, u8, u8, u8),
    scale: (u8, u8, u8, u8),
    eye: (u8, u8, u8, u8),
}

impl FishPalette {
    fn for_variety(variety: KoiVariety) -> Self {
        match variety {
            KoiVariety::Kohaku => Self {
                body: (250, 247, 241, 246),
                primary: (238, 82, 20, 244),
                secondary: (220, 62, 16, 228),
                fin: (246, 243, 238, 155),
                edge: (186, 178, 166, 95),
                ray: (172, 164, 154, 68),
                scale: (182, 162, 144, 62),
                eye: (34, 36, 40, 232),
            },
            KoiVariety::Sanke => Self {
                body: (248, 245, 239, 246),
                primary: (232, 74, 20, 244),
                secondary: (36, 38, 44, 236),
                fin: (244, 242, 236, 155),
                edge: (182, 174, 162, 95),
                ray: (166, 158, 148, 66),
                scale: (176, 158, 140, 60),
                eye: (30, 32, 36, 234),
            },
            KoiVariety::YamabukiOgon => Self {
                body: (236, 192, 118, 246),
                primary: (202, 134, 52, 210),
                secondary: (248, 222, 162, 175),
                fin: (228, 180, 102, 162),
                edge: (166, 116, 56, 105),
                ray: (154, 102, 46, 74),
                scale: (164, 104, 42, 78),
                eye: (56, 38, 22, 234),
            },
            KoiVariety::Showa => Self {
                body: (42, 44, 50, 246),
                primary: (232, 74, 20, 244),
                secondary: (246, 243, 236, 238),
                fin: (218, 220, 226, 138),
                edge: (24, 26, 30, 110),
                ray: (132, 136, 142, 62),
                scale: (128, 124, 118, 52),
                eye: (18, 20, 24, 240),
            },
            KoiVariety::Tancho => Self {
                body: (250, 248, 244, 246),
                primary: (226, 46, 24, 245),
                secondary: (202, 36, 18, 228),
                fin: (246, 246, 244, 158),
                edge: (188, 182, 172, 92),
                ray: (174, 168, 160, 64),
                scale: (186, 178, 168, 56),
                eye: (34, 36, 40, 232),
            },
        }
    }
}

#[inline]
fn paint_rgba((r, g, b, a): (u8, u8, u8, u8)) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(r, g, b, a);
    paint
}

#[inline]
fn round_stroke(width: f32) -> Stroke {
    Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }
}

pub struct FishDrawer;

impl FishDrawer {
    /// Computes unit left-hand normals along a spine polyline pointing forward (index 0 = head).
    #[inline]
    fn compute_normals<const M: usize>(pts: &[(f32, f32); M]) -> [(f32, f32); M] {
        let mut normals = [(0.0f32, 0.0f32); M];
        for i in 0..M {
            let (tan_x, tan_y) = if i == 0 {
                (pts[0].0 - pts[1].0, pts[0].1 - pts[1].1)
            } else if i == M - 1 {
                (pts[M - 2].0 - pts[M - 1].0, pts[M - 2].1 - pts[M - 1].1)
            } else {
                (pts[i - 1].0 - pts[i + 1].0, pts[i - 1].1 - pts[i + 1].1)
            };

            let len = (tan_x * tan_x + tan_y * tan_y).sqrt().max(0.001);
            normals[i] = (-tan_y / len, tan_x / len);
        }
        normals
    }

    pub fn draw_ripple(pixmap: &mut PixmapMut, ripple: &Ripple) {
        let alpha = ripple.alpha();
        if alpha <= 0.01 {
            return;
        }

        let mut pb = PathBuilder::new();
        pb.push_circle(ripple.x, ripple.y, ripple.radius);
        if let Some(path) = pb.finish() {
            let a = (alpha * 210.0).clamp(0.0, 255.0) as u8;
            let paint = paint_rgba((200, 235, 255, a));
            pixmap.stroke_path(
                &path,
                &paint,
                &round_stroke(2.4),
                Transform::identity(),
                None,
            );
        }

        if ripple.radius > 16.0 {
            let mut pb2 = PathBuilder::new();
            pb2.push_circle(ripple.x, ripple.y, ripple.radius - 14.0);
            if let Some(path2) = pb2.finish() {
                let a2 = (alpha * 140.0).clamp(0.0, 255.0) as u8;
                let paint2 = paint_rgba((160, 215, 255, a2));
                pixmap.stroke_path(
                    &path2,
                    &paint2,
                    &round_stroke(1.6),
                    Transform::identity(),
                    None,
                );
            }
        }

        if ripple.radius > 32.0 {
            let mut pb3 = PathBuilder::new();
            pb3.push_circle(ripple.x, ripple.y, ripple.radius - 28.0);
            if let Some(path3) = pb3.finish() {
                let a3 = (alpha * 75.0).clamp(0.0, 255.0) as u8;
                let paint3 = paint_rgba((130, 200, 245, a3));
                pixmap.stroke_path(
                    &path3,
                    &paint3,
                    &round_stroke(1.0),
                    Transform::identity(),
                    None,
                );
            }
        }
    }

    pub fn draw_fish(pixmap: &mut PixmapMut, fish: &KoiFish) {
        if fish.spine.len() < N {
            return;
        }

        let palette = FishPalette::for_variety(fish.variety);
        let scale = fish.scale;

        // 1. Undulated spine centerline and local normals on the stack
        let spine_arr: [(f32, f32); N] = std::array::from_fn(|i| fish.spine[i]);
        let base_normals = Self::compute_normals(&spine_arr);
        let points: [(f32, f32); N] = std::array::from_fn(|i| {
            let lat_offset = fish.undulation_offset(i);
            (
                spine_arr[i].0 + base_normals[i].0 * lat_offset,
                spine_arr[i].1 + base_normals[i].1 * lat_offset,
            )
        });
        let normals = Self::compute_normals(&points);

        let left_hull: [(f32, f32); N] = std::array::from_fn(|i| {
            let w = BASE_WIDTHS[i] * scale;
            (
                points[i].0 + normals[i].0 * w,
                points[i].1 + normals[i].1 * w,
            )
        });
        let right_hull: [(f32, f32); N] = std::array::from_fn(|i| {
            let w = BASE_WIDTHS[i] * scale;
            (
                points[i].0 - normals[i].0 * w,
                points[i].1 - normals[i].1 * w,
            )
        });

        // 2. Underneath layer: proportionally sized translucent koi fins
        Self::draw_pectoral_fins(pixmap, fish, &points, &normals, &palette);
        Self::draw_ventral_fins(pixmap, fish, &points, &normals, &palette);
        Self::draw_caudal_fin(pixmap, fish, &points, &palette);

        // 3. Body fill, smooth organic markings, subtle scales, soft gill seam, tone-on-tone edge
        let body_path = Self::build_body_path(&points, &normals, &left_hull, &right_hull, scale);
        if let Some(ref path) = body_path {
            pixmap.fill_path(
                path,
                &paint_rgba(palette.body),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }

        Self::draw_variety_patterns(pixmap, fish, &points, &normals, &palette);
        Self::draw_scales(pixmap, &points, &normals, scale, &palette);
        Self::draw_gill_arcs(pixmap, &points, &normals, scale, &palette);

        if let Some(ref path) = body_path {
            pixmap.stroke_path(
                path,
                &paint_rgba(palette.edge),
                &round_stroke(1.0 * scale),
                Transform::identity(),
                None,
            );
        }

        // 4. Top details: soft translucent dorsal fin and almond eyes
        Self::draw_dorsal_fin(pixmap, fish, &points, &normals, &palette);
        Self::draw_eyes(pixmap, &points[1], normals[1], scale, &palette);
    }

    fn build_body_path(
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        left: &[(f32, f32); N],
        right: &[(f32, f32); N],
        scale: f32,
    ) -> Option<Path> {
        let mut pb = PathBuilder::new();
        let (fx, fy) = (normals[0].1, -normals[0].0);
        let snout = (
            points[0].0 + fx * 7.8 * scale,
            points[0].1 + fy * 7.8 * scale,
        );

        pb.move_to(snout.0, snout.1);
        pb.quad_to(
            left[0].0 + fx * 2.0 * scale,
            left[0].1 + fy * 2.0 * scale,
            left[1].0,
            left[1].1,
        );
        for i in 2..N {
            let mid_x = (left[i - 1].0 + left[i].0) * 0.5;
            let mid_y = (left[i - 1].1 + left[i].1) * 0.5;
            pb.quad_to(left[i - 1].0, left[i - 1].1, mid_x, mid_y);
        }
        pb.line_to(left[N - 1].0, left[N - 1].1);
        pb.line_to(right[N - 1].0, right[N - 1].1);

        for i in (1..N).rev() {
            let mid_x = (right[i].0 + right[i - 1].0) * 0.5;
            let mid_y = (right[i].1 + right[i - 1].1) * 0.5;
            pb.quad_to(right[i].0, right[i].1, mid_x, mid_y);
        }
        pb.quad_to(
            right[0].0 + fx * 2.0 * scale,
            right[0].1 + fy * 2.0 * scale,
            snout.0,
            snout.1,
        );
        pb.close();

        pb.finish()
    }

    /// Normalized `(burst_fold, turn_norm, amp_scale)` driving water flow across all fins.
    #[inline]
    fn flow_state(fish: &KoiFish) -> (f32, f32, f32) {
        let speed_norm = (fish.speed / fish.cruise_speed).clamp(0.5, 4.0);
        let burst_fold = ((speed_norm - 1.0) / 3.0).clamp(0.0, 1.0);
        let turn_norm = (fish.turn_rate / 3.5).clamp(-1.0, 1.0);
        let amp_scale = fish.tail_amplitude_scale.clamp(0.25, 1.4);
        (burst_fold, turn_norm, amp_scale)
    }

    /// Flowing translucent pectoral fans responding to speed drag, turning flare, and trailing lag.
    fn draw_pectoral_fins(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        palette: &FishPalette,
    ) {
        let anchor = points[2];
        let (nx, ny) = normals[2];
        let scale = fish.scale;
        let (burst_fold, turn_norm, amp_scale) = Self::flow_state(fish);

        let fin_length = 23.0 * scale * (1.0 + 0.08 * burst_fold);
        let arc_span = 0.62f32 * (1.0 - 0.16 * burst_fold);
        const RAYS: usize = 5;

        // Local trailing angle (-T = (-ny, nx)); normal +N lies at (base_angle - PI/2)
        let base_angle = nx.atan2(-ny);
        let fill_paint = paint_rgba(palette.fin);
        let ray_paint = paint_rgba(palette.ray);
        let ray_stroke = round_stroke(0.7 * scale);

        for side in [1.0f32, -1.0] {
            // Water folds fins back at high speed; inside turn fin flares to pivot/brake
            let drag_fold = 0.42 * burst_fold;
            let turn_flare = side * turn_norm * 0.28;
            let stroke_phase = fish.swim_phase * 0.5 + if side > 0.0 { 0.0 } else { 0.35 };
            let paddle = stroke_phase.sin() * (0.16 + 0.12 * amp_scale);
            let sweep = (0.95 - drag_fold + turn_flare + paddle).clamp(0.38, 1.28);
            let lead_angle = base_angle - side * sweep;

            // Trailing edge lags behind the stiffer leading edge as water drags across the blade
            let tip_lag = (stroke_phase - 1.15).sin() * (0.12 + 0.16 * amp_scale);

            let root = (
                anchor.0 + nx * side * 9.0 * scale,
                anchor.1 + ny * side * 9.0 * scale,
            );
            let rear_root = (
                anchor.0 + nx * side * 6.5 * scale - ny * 5.5 * scale,
                anchor.1 + ny * side * 6.5 * scale + nx * 5.5 * scale,
            );

            let mut tips = [(0.0f32, 0.0f32); RAYS + 1];
            for (k, tip) in tips.iter_mut().enumerate() {
                let t = k as f32 / RAYS as f32;
                let ang = lead_angle + side * (arc_span * t) + tip_lag * t;
                let len = fin_length * (1.0 - 0.34 * t * t);
                *tip = (root.0 + ang.cos() * len, root.1 + ang.sin() * len);
            }

            let lead_ctrl = (
                root.0 + lead_angle.cos() * (fin_length * 0.58) + nx * side * 5.0 * scale,
                root.1 + lead_angle.sin() * (fin_length * 0.58) + ny * side * 5.0 * scale,
            );

            let mut pb = PathBuilder::new();
            pb.move_to(root.0, root.1);
            pb.quad_to(lead_ctrl.0, lead_ctrl.1, tips[0].0, tips[0].1);
            for k in 0..RAYS {
                let mx = (tips[k].0 + tips[k + 1].0) * 0.5;
                let my = (tips[k].1 + tips[k + 1].1) * 0.5;
                pb.quad_to(tips[k].0, tips[k].1, mx, my);
            }
            pb.line_to(tips[RAYS].0, tips[RAYS].1);
            pb.quad_to(
                (tips[RAYS].0 + rear_root.0) * 0.5,
                (tips[RAYS].1 + rear_root.1) * 0.5,
                rear_root.0,
                rear_root.1,
            );
            pb.close();

            if let Some(path) = pb.finish() {
                pixmap.fill_path(
                    &path,
                    &fill_paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }

            for (k, &tip) in tips.iter().enumerate().skip(1).take(RAYS - 1) {
                let t = k as f32 / RAYS as f32;
                let ang = lead_angle + side * (arc_span * t) + tip_lag * (0.4 * t);
                let ray_len = fin_length * (1.0 - 0.34 * t * t);
                let ctrl = (
                    root.0 + (ang - side * 0.08).cos() * (ray_len * 0.55),
                    root.1 + (ang - side * 0.08).sin() * (ray_len * 0.55),
                );
                let mut rpb = PathBuilder::new();
                rpb.move_to(root.0, root.1);
                rpb.quad_to(ctrl.0, ctrl.1, tip.0, tip.1);
                if let Some(rpath) = rpb.finish() {
                    pixmap.stroke_path(
                        &rpath,
                        &ray_paint,
                        &ray_stroke,
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
    }

    /// Compact translucent ventral (pelvic) fins that fold with speed and lag behind body waves.
    fn draw_ventral_fins(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        palette: &FishPalette,
    ) {
        let anchor = points[5];
        let (nx, ny) = normals[5];
        let scale = fish.scale;
        let (burst_fold, turn_norm, amp_scale) = Self::flow_state(fish);
        let fin_len = 11.5 * scale;
        let arc_span = 0.36f32 * (1.0 - 0.14 * burst_fold);
        let base_angle = nx.atan2(-ny);
        let fill_paint = paint_rgba(palette.fin);
        let ray_paint = paint_rgba(palette.ray);
        let ray_stroke = round_stroke(0.65 * scale);

        for side in [1.0f32, -1.0] {
            // Phase-lagged behind the pectoral fins (3 segments farther back on the body)
            let wave = (fish.swim_phase - 1.9 + if side > 0.0 { 0.0 } else { 0.25 }).sin()
                * (0.14 + 0.16 * amp_scale);
            let drag_fold = 0.26 * burst_fold;
            let turn_flare = side * turn_norm * 0.18;
            let sweep = (0.56 - drag_fold + turn_flare + wave * 0.45).clamp(0.24, 0.88);
            let lead_angle = base_angle - side * sweep;
            let rear_angle = lead_angle + side * arc_span + wave * 0.55;
            let root = (
                anchor.0 + nx * side * 7.2 * scale,
                anchor.1 + ny * side * 7.2 * scale,
            );
            let rear_root = (
                anchor.0 + nx * side * 4.5 * scale - ny * 4.5 * scale,
                anchor.1 + ny * side * 4.5 * scale + nx * 4.5 * scale,
            );
            let tip = (
                root.0 + lead_angle.cos() * fin_len,
                root.1 + lead_angle.sin() * fin_len,
            );
            let rear_edge = (
                root.0 + rear_angle.cos() * (fin_len * 0.72),
                root.1 + rear_angle.sin() * (fin_len * 0.72),
            );
            let lead_ctrl = (
                root.0 + lead_angle.cos() * (fin_len * 0.55) + nx * side * 2.4 * scale,
                root.1 + lead_angle.sin() * (fin_len * 0.55) + ny * side * 2.4 * scale,
            );

            let mut pb = PathBuilder::new();
            pb.move_to(root.0, root.1);
            pb.quad_to(lead_ctrl.0, lead_ctrl.1, tip.0, tip.1);
            pb.quad_to(
                (tip.0 + rear_edge.0) * 0.5,
                (tip.1 + rear_edge.1) * 0.5,
                rear_edge.0,
                rear_edge.1,
            );
            pb.line_to(rear_root.0, rear_root.1);
            pb.close();

            if let Some(path) = pb.finish() {
                pixmap.fill_path(
                    &path,
                    &fill_paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }

            let mid_ang = (lead_angle + rear_angle) * 0.5;
            let mut rpb = PathBuilder::new();
            rpb.move_to(root.0, root.1);
            rpb.line_to(
                root.0 + mid_ang.cos() * (fin_len * 0.80),
                root.1 + mid_ang.sin() * (fin_len * 0.80),
            );
            if let Some(rpath) = rpb.finish() {
                pixmap.stroke_path(&rpath, &ray_paint, &ray_stroke, Transform::identity(), None);
            }
        }
    }

    /// Proportional forked koi caudal fin with phase-lagged root-to-tip whip and speed streamlining.
    fn draw_caudal_fin(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32); N],
        palette: &FishPalette,
    ) {
        let stem = points[N - 1];
        let pre_stem = points[N - 2];
        let scale = fish.scale;
        let (burst_fold, _, amp_scale) = Self::flow_state(fish);

        let dir_x = stem.0 - pre_stem.0;
        let dir_y = stem.1 - pre_stem.1;
        // Negative sign aligns with backward-pointing peduncle coordinates so the flexible
        // blade trails behind peduncle velocity (`dy/dt`) instead of canceling its swing.
        let base_phase = fish.swim_phase - ((N - 1) as f32) * 0.56;
        let fin_lag = -(base_phase - 0.50).sin() * (0.25 * amp_scale);
        let tip_whip = -(base_phase - 1.10).sin() * (0.20 * amp_scale);
        let tail_angle = dir_y.atan2(dir_x) + fin_lag;
        let tip_angle = tail_angle + tip_whip;
        let (tx, ty) = (tail_angle.cos(), tail_angle.sin());
        let (fnx, fny) = (-ty, tx);
        let (wtx, wty) = (tip_angle.cos(), tip_angle.sin());
        let (wnx, wny) = (-wty, wtx);

        let lobe_len = 26.0 * scale * (1.0 + 0.08 * burst_fold);
        let lobe_spread = 14.5 * scale * (1.0 - 0.14 * burst_fold);
        let fork_len = 16.5 * scale;
        let base_half = BASE_WIDTHS[N - 1] * 0.85 * scale;

        let tip_top = (
            stem.0 + wtx * lobe_len + wnx * lobe_spread,
            stem.1 + wty * lobe_len + wny * lobe_spread,
        );
        let tip_bot = (
            stem.0 + wtx * lobe_len - wnx * lobe_spread,
            stem.1 + wty * lobe_len - wny * lobe_spread,
        );
        let fork_notch = (stem.0 + tx * fork_len, stem.1 + ty * fork_len);

        let mut pb = PathBuilder::new();
        pb.move_to(stem.0 + fnx * base_half, stem.1 + fny * base_half);
        pb.quad_to(
            stem.0 + tx * (lobe_len * 0.45) + fnx * (lobe_spread * 0.88),
            stem.1 + ty * (lobe_len * 0.45) + fny * (lobe_spread * 0.88),
            tip_top.0,
            tip_top.1,
        );
        pb.quad_to(
            stem.0 + wtx * (fork_len + 8.0 * scale) + wnx * (lobe_spread * 0.36),
            stem.1 + wty * (fork_len + 8.0 * scale) + wny * (lobe_spread * 0.36),
            fork_notch.0,
            fork_notch.1,
        );
        pb.quad_to(
            stem.0 + wtx * (fork_len + 8.0 * scale) - wnx * (lobe_spread * 0.36),
            stem.1 + wty * (fork_len + 8.0 * scale) - wny * (lobe_spread * 0.36),
            tip_bot.0,
            tip_bot.1,
        );
        pb.quad_to(
            stem.0 + tx * (lobe_len * 0.45) - fnx * (lobe_spread * 0.88),
            stem.1 + ty * (lobe_len * 0.45) - fny * (lobe_spread * 0.88),
            stem.0 - fnx * base_half,
            stem.1 - fny * base_half,
        );
        pb.close();

        if let Some(path) = pb.finish() {
            pixmap.fill_path(
                &path,
                &paint_rgba(palette.fin),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }

        let ray_paint = paint_rgba(palette.ray);
        let ray_stroke = round_stroke(0.75 * scale);
        for f in [-0.74f32, -0.42, -0.14, 0.14, 0.42, 0.74] {
            let r_len = fork_len + (lobe_len - fork_len) * (f.abs() / 0.74).powf(0.85);
            let lat = lobe_spread * f;
            let end = (
                stem.0 + wtx * r_len + wnx * lat,
                stem.1 + wty * r_len + wny * lat,
            );
            let ctrl = (
                stem.0 + tx * (r_len * 0.45) + fnx * (lat * 0.70),
                stem.1 + ty * (r_len * 0.45) + fny * (lat * 0.70),
            );
            let mut rpb = PathBuilder::new();
            rpb.move_to(stem.0, stem.1);
            rpb.quad_to(ctrl.0, ctrl.1, end.0, end.1);
            if let Some(rpath) = rpb.finish() {
                pixmap.stroke_path(&rpath, &ray_paint, &ray_stroke, Transform::identity(), None);
            }
        }
    }

    /// Builds a smooth, organic koi blotch ribbon using quadratic curves in spine-relative
    /// coordinates `(seg_idx, left_frac, right_frac)` clamped inside `[-0.96, 0.96]`.
    fn draw_organic_patch(
        pixmap: &mut PixmapMut,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        scale: f32,
        spans: &[(usize, f32, f32)],
        paint: &Paint,
    ) {
        if spans.len() < 2 {
            return;
        }
        let sample = |idx: usize, frac: f32| -> (f32, f32) {
            let w = BASE_WIDTHS[idx] * scale * frac.clamp(-0.96, 0.96);
            (
                points[idx].0 + normals[idx].0 * w,
                points[idx].1 + normals[idx].1 * w,
            )
        };

        let left_pts: Vec<(f32, f32)> = spans.iter().map(|&(i, l, _)| sample(i, l)).collect();
        let right_pts: Vec<(f32, f32)> = spans.iter().map(|&(i, _, r)| sample(i, r)).collect();

        let mut pb = PathBuilder::new();
        let n_s = spans.len();
        pb.move_to(
            (left_pts[0].0 + right_pts[0].0) * 0.5,
            (left_pts[0].1 + right_pts[0].1) * 0.5,
        );
        pb.quad_to(left_pts[0].0, left_pts[0].1, left_pts[1].0, left_pts[1].1);
        for k in 1..n_s - 1 {
            let mx = (left_pts[k].0 + left_pts[k + 1].0) * 0.5;
            let my = (left_pts[k].1 + left_pts[k + 1].1) * 0.5;
            pb.quad_to(left_pts[k].0, left_pts[k].1, mx, my);
        }
        pb.quad_to(
            left_pts[n_s - 1].0,
            left_pts[n_s - 1].1,
            (left_pts[n_s - 1].0 + right_pts[n_s - 1].0) * 0.5,
            (left_pts[n_s - 1].1 + right_pts[n_s - 1].1) * 0.5,
        );
        pb.quad_to(
            right_pts[n_s - 1].0,
            right_pts[n_s - 1].1,
            right_pts[n_s - 2].0,
            right_pts[n_s - 2].1,
        );
        for k in (1..n_s - 1).rev() {
            let mx = (right_pts[k].0 + right_pts[k - 1].0) * 0.5;
            let my = (right_pts[k].1 + right_pts[k - 1].1) * 0.5;
            pb.quad_to(right_pts[k].0, right_pts[k].1, mx, my);
        }
        pb.quad_to(
            right_pts[0].0,
            right_pts[0].1,
            (left_pts[0].0 + right_pts[0].0) * 0.5,
            (left_pts[0].1 + right_pts[0].1) * 0.5,
        );
        pb.close();

        if let Some(path) = pb.finish() {
            pixmap.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    fn draw_variety_patterns(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        palette: &FishPalette,
    ) {
        let scale = fish.scale;
        let primary = paint_rgba(palette.primary);
        let secondary = paint_rgba(palette.secondary);

        match fish.variety {
            KoiVariety::Kohaku => {
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[
                        (0, 0.90, 0.08),
                        (1, 0.96, -0.18),
                        (2, 0.94, -0.88),
                        (3, 0.62, -0.92),
                        (4, 0.25, -0.42),
                    ],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(4, 0.94, 0.05), (5, 0.92, -0.52), (6, 0.58, -0.25)],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(7, -0.05, -0.92), (8, 0.88, -0.78), (9, 0.72, -0.18)],
                    &primary,
                );
            }
            KoiVariety::Sanke => {
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[
                        (0, 0.82, -0.15),
                        (1, 0.94, -0.35),
                        (2, 0.92, -0.75),
                        (3, 0.55, -0.42),
                    ],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(5, 0.90, -0.12), (6, 0.92, -0.70), (7, 0.60, -0.55)],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(2, 0.85, 0.28), (3, 0.94, 0.35), (4, 0.52, 0.12)],
                    &secondary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(7, -0.12, -0.88), (8, -0.05, -0.92)],
                    &secondary,
                );
            }
            KoiVariety::YamabukiOgon => {
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[
                        (1, 0.52, -0.52),
                        (3, 0.74, -0.74),
                        (5, 0.70, -0.70),
                        (7, 0.58, -0.58),
                        (9, 0.45, -0.45),
                    ],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(0, 0.68, -0.68), (1, 0.54, -0.54), (2, 0.32, -0.32)],
                    &secondary,
                );
            }
            KoiVariety::Showa => {
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(1, 0.92, -0.20), (2, 0.94, -0.65), (3, 0.64, -0.25)],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(5, 0.42, -0.94), (6, 0.22, -0.92), (7, 0.55, -0.65)],
                    &primary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(2, -0.10, -0.94), (3, 0.12, -0.94), (4, 0.05, -0.72)],
                    &secondary,
                );
                Self::draw_organic_patch(
                    pixmap,
                    points,
                    normals,
                    scale,
                    &[(6, 0.94, 0.12), (7, 0.92, 0.20), (8, 0.68, 0.05)],
                    &secondary,
                );
            }
            KoiVariety::Tancho => {
                let mut pb = PathBuilder::new();
                pb.push_circle(points[0].0, points[0].1, 5.4 * scale);
                if let Some(path) = pb.finish() {
                    pixmap.fill_path(
                        &path,
                        &primary,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
    }

    /// Subtle interlocking crescent scales across the mid-torso.
    fn draw_scales(
        pixmap: &mut PixmapMut,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        scale: f32,
        palette: &FishPalette,
    ) {
        let paint = paint_rgba(palette.scale);
        let stroke = round_stroke(0.7 * scale);

        for i in 2..=7 {
            let w = BASE_WIDTHS[i] * scale;
            let (nx, ny) = normals[i];
            let (bx, by) = (-ny, nx);
            let cols: &[f32] = if i % 2 == 0 {
                &[-0.56, -0.18, 0.18, 0.56]
            } else {
                &[-0.38, 0.0, 0.38]
            };
            let half_w = (w * 0.20).max(1.8 * scale);
            let depth = (half_w * 0.85).max(1.5 * scale);
            for &frac in cols {
                let cx = points[i].0 + nx * (w * frac);
                let cy = points[i].1 + ny * (w * frac);
                let mut pb = PathBuilder::new();
                pb.move_to(cx + nx * half_w, cy + ny * half_w);
                pb.quad_to(
                    cx + bx * depth,
                    cy + by * depth,
                    cx - nx * half_w,
                    cy - ny * half_w,
                );
                if let Some(path) = pb.finish() {
                    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
    }

    /// Soft, single gill seam behind the cheeks.
    fn draw_gill_arcs(
        pixmap: &mut PixmapMut,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        scale: f32,
        palette: &FishPalette,
    ) {
        let paint = paint_rgba(palette.edge);
        let stroke = round_stroke(0.95 * scale);
        let (nx, ny) = normals[2];
        let (fx, fy) = (ny, -nx);

        for side in [-1.0f32, 1.0] {
            let outer = (
                points[2].0 + nx * side * (BASE_WIDTHS[2] * 0.90 * scale),
                points[2].1 + ny * side * (BASE_WIDTHS[2] * 0.90 * scale),
            );
            let inner = (
                points[2].0 + fx * 3.4 * scale + nx * side * (BASE_WIDTHS[2] * 0.44 * scale),
                points[2].1 + fy * 3.4 * scale + ny * side * (BASE_WIDTHS[2] * 0.44 * scale),
            );
            let ctrl = (
                points[2].0 - fx * 1.4 * scale + nx * side * (BASE_WIDTHS[2] * 0.72 * scale),
                points[2].1 - fy * 1.4 * scale + ny * side * (BASE_WIDTHS[2] * 0.72 * scale),
            );
            let mut pb = PathBuilder::new();
            pb.move_to(outer.0, outer.1);
            pb.quad_to(ctrl.0, ctrl.1, inner.0, inner.1);
            if let Some(path) = pb.finish() {
                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
        }
    }

    /// Soft translucent dorsal fin ribbon trailing behind the traveling wave and turns.
    fn draw_dorsal_fin(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32); N],
        normals: &[(f32, f32); N],
        palette: &FishPalette,
    ) {
        let scale = fish.scale;
        let (_, turn_norm, amp_scale) = Self::flow_state(fish);
        let turn_drift = -turn_norm * 3.0 * scale;
        let ribbon_w = 2.4 * scale;

        let mut base_pts = [(0.0f32, 0.0f32); 7];
        let mut ridge_pts = [(0.0f32, 0.0f32); 7];
        for (k, i) in (2..=8).enumerate() {
            let frac = k as f32 / 6.0;
            let arch = (frac * std::f32::consts::PI).sin();
            let wave =
                (fish.swim_phase - (i as f32) * 0.56 - 1.1).sin() * (2.6 * amp_scale * scale);
            let offset = (wave + turn_drift) * arch;
            base_pts[k] = points[i];
            ridge_pts[k] = (
                points[i].0 + normals[i].0 * (offset + ribbon_w * arch),
                points[i].1 + normals[i].1 * (offset + ribbon_w * arch),
            );
        }

        let mut pb = PathBuilder::new();
        pb.move_to(base_pts[0].0, base_pts[0].1);
        for &pt in &ridge_pts[1..] {
            pb.line_to(pt.0, pt.1);
        }
        for &pt in base_pts[..6].iter().rev() {
            pb.line_to(pt.0, pt.1);
        }
        pb.close();

        if let Some(path) = pb.finish() {
            pixmap.fill_path(
                &path,
                &paint_rgba(palette.fin),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }

        let ray_paint = paint_rgba(palette.ray);
        let ray_stroke = round_stroke(0.75 * scale);
        for k in 1..6 {
            let mut rpb = PathBuilder::new();
            rpb.move_to(base_pts[k].0, base_pts[k].1);
            rpb.line_to(ridge_pts[k].0, ridge_pts[k].1);
            if let Some(rpath) = rpb.finish() {
                pixmap.stroke_path(&rpath, &ray_paint, &ray_stroke, Transform::identity(), None);
            }
        }
    }

    /// Almond-shaped dark eyes set along the cheek margin with crisp highlight speck.
    fn draw_eyes(
        pixmap: &mut PixmapMut,
        cranium: &(f32, f32),
        normal: (f32, f32),
        scale: f32,
        palette: &FishPalette,
    ) {
        let (nx, ny) = normal;
        let (fx, fy) = (ny, -nx);
        let eye_dist = 6.8 * scale;
        let eye_paint = paint_rgba(palette.eye);
        let glint_paint = paint_rgba((255, 255, 255, 210));

        for side in [-1.0f32, 1.0] {
            let cx = cranium.0 + fx * 1.4 * scale + nx * side * eye_dist;
            let cy = cranium.1 + fy * 1.4 * scale + ny * side * eye_dist;
            let front = (cx + fx * 2.5 * scale, cy + fy * 2.5 * scale);
            let back = (cx - fx * 2.5 * scale, cy - fy * 2.5 * scale);
            let outer = (cx + nx * side * 2.0 * scale, cy + ny * side * 2.0 * scale);
            let inner = (cx - nx * side * 1.4 * scale, cy - ny * side * 1.4 * scale);

            let mut pb = PathBuilder::new();
            pb.move_to(front.0, front.1);
            pb.quad_to(outer.0, outer.1, back.0, back.1);
            pb.quad_to(inner.0, inner.1, front.0, front.1);
            pb.close();
            if let Some(path) = pb.finish() {
                pixmap.fill_path(
                    &path,
                    &eye_paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }

            let mut gpb = PathBuilder::new();
            gpb.push_circle(cx + fx * 0.7 * scale, cy + fy * 0.7 * scale, 0.7 * scale);
            if let Some(gpath) = gpb.finish() {
                pixmap.fill_path(
                    &gpath,
                    &glint_paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn test_fins_sweep_outward_from_spine_across_headings() {
        for step in 0..8 {
            let heading = -PI + (step as f32) * (PI / 4.0);
            let fish = KoiFish::new(KoiVariety::Kohaku, 200.0, 200.0, heading, 1.0);
            let pts: [(f32, f32); N] = std::array::from_fn(|i| fish.spine[i]);
            let normals = FishDrawer::compute_normals(&pts);

            // Pectoral anchor (index 2, body half-width 13.8)
            let (nx2, ny2) = normals[2];
            let base2 = nx2.atan2(-ny2);
            let l_angle = base2 - 0.95;
            let r_angle = base2 + 0.95;
            let l_lat = 9.0 + (l_angle.cos() * nx2 + l_angle.sin() * ny2) * 23.0;
            let r_lat = -9.0 + (r_angle.cos() * nx2 + r_angle.sin() * ny2) * 23.0;
            assert!(
                l_lat > BASE_WIDTHS[2],
                "left pectoral tip ({l_lat:.2}) must extend outside +N hull"
            );
            assert!(
                r_lat < -BASE_WIDTHS[2],
                "right pectoral tip ({r_lat:.2}) must extend outside -N hull"
            );

            // Ventral anchor (index 5, body half-width 10.2)
            let (nx5, ny5) = normals[5];
            let base5 = nx5.atan2(-ny5);
            let vl_lat = 7.2 + ((base5 - 0.56).cos() * nx5 + (base5 - 0.56).sin() * ny5) * 11.5;
            let vr_lat = -7.2 + ((base5 + 0.56).cos() * nx5 + (base5 + 0.56).sin() * ny5) * 11.5;
            assert!(
                vl_lat > BASE_WIDTHS[5],
                "left ventral tip ({vl_lat:.2}) must extend outside +N hull"
            );
            assert!(
                vr_lat < -BASE_WIDTHS[5],
                "right ventral tip ({vr_lat:.2}) must extend outside -N hull"
            );
        }
        let mut tail_min = f32::MAX;
        let mut tail_max = f32::MIN;
        let mut ped_min = f32::MAX;
        let mut ped_max = f32::MIN;
        for step in 0..60 {
            let mut fish = KoiFish::new(KoiVariety::Kohaku, 200.0, 200.0, 0.0, 1.0);
            fish.swim_phase = 2.0 * PI * (step as f32) / 60.0;
            let spine_arr: [(f32, f32); N] = std::array::from_fn(|i| fish.spine[i]);
            let base_normals = FishDrawer::compute_normals(&spine_arr);
            let pts: [(f32, f32); N] = std::array::from_fn(|i| {
                let lat = fish.undulation_offset(i);
                (
                    spine_arr[i].0 + base_normals[i].0 * lat,
                    spine_arr[i].1 + base_normals[i].1 * lat,
                )
            });
            let (dir_x, dir_y) = (pts[N - 1].0 - pts[N - 2].0, pts[N - 1].1 - pts[N - 2].1);
            let ped = ((dir_y.atan2(dir_x) - PI) + PI).rem_euclid(2.0 * PI) - PI;
            let base_phase = fish.swim_phase - ((N - 1) as f32) * 0.56;
            let fin_lag = -(base_phase - 0.50).sin() * 0.25;
            let blade = ped + fin_lag;
            ped_min = ped_min.min(ped);
            ped_max = ped_max.max(ped);
            tail_min = tail_min.min(blade);
            tail_max = tail_max.max(blade);
        }
        assert!(
            (tail_max - tail_min) > (ped_max - ped_min),
            "caudal fin lag must amplify peduncle swing, not cancel it"
        );
    }
}
