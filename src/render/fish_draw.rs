use crate::simulation::fish::{KoiFish, KoiVariety};
use crate::simulation::ripple::Ripple;
use tiny_skia::{FillRule, LineCap, Paint, Path, PathBuilder, PixmapMut, Stroke, Transform};

#[inline]
fn antialiased_paint() -> Paint<'static> {
    Paint {
        anti_alias: true,
        ..Default::default()
    }
}

pub struct FishDrawer;

impl FishDrawer {
    /// Computes unit left-hand normals along a spine polyline pointing forward (index 0 = head).
    #[inline]
    fn compute_normals<const N: usize>(pts: &[(f32, f32); N]) -> [(f32, f32); N] {
        let mut normals = [(0.0f32, 0.0f32); N];
        for i in 0..N {
            let (tan_x, tan_y) = if i == 0 {
                (pts[0].0 - pts[1].0, pts[0].1 - pts[1].1)
            } else if i == N - 1 {
                (pts[N - 2].0 - pts[N - 1].0, pts[N - 2].1 - pts[N - 1].1)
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
            let mut paint = antialiased_paint();
            let a = (alpha * 210.0).clamp(0.0, 255.0) as u8;
            paint.set_color_rgba8(200, 235, 255, a);
            let stroke = Stroke {
                width: 2.4,
                line_cap: LineCap::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }

        if ripple.radius > 16.0 {
            let mut pb2 = PathBuilder::new();
            pb2.push_circle(ripple.x, ripple.y, ripple.radius - 14.0);
            if let Some(path2) = pb2.finish() {
                let mut paint2 = antialiased_paint();
                let a2 = (alpha * 140.0).clamp(0.0, 255.0) as u8;
                paint2.set_color_rgba8(160, 215, 255, a2);
                let stroke2 = Stroke {
                    width: 1.6,
                    line_cap: LineCap::Round,
                    ..Default::default()
                };
                pixmap.stroke_path(&path2, &paint2, &stroke2, Transform::identity(), None);
            }
        }

        if ripple.radius > 32.0 {
            let mut pb3 = PathBuilder::new();
            pb3.push_circle(ripple.x, ripple.y, ripple.radius - 28.0);
            if let Some(path3) = pb3.finish() {
                let mut paint3 = antialiased_paint();
                let a3 = (alpha * 75.0).clamp(0.0, 255.0) as u8;
                paint3.set_color_rgba8(130, 200, 245, a3);
                let stroke3 = Stroke {
                    width: 1.0,
                    line_cap: LineCap::Round,
                    ..Default::default()
                };
                pixmap.stroke_path(&path3, &paint3, &stroke3, Transform::identity(), None);
            }
        }
    }

    pub fn draw_fish(pixmap: &mut PixmapMut, fish: &KoiFish) {
        const N: usize = KoiFish::SPINE_SEGMENTS;
        if fish.spine.len() < N {
            return;
        }

        // 1. Calculate undulated spine points and local normal vectors on the stack
        let spine_arr: [(f32, f32); N] = std::array::from_fn(|i| fish.spine[i]);
        let base_normals = Self::compute_normals(&spine_arr);
        let points: [(f32, f32); N] = std::array::from_fn(|i| {
            let lat_offset = fish.undulation_offset(i);
            (
                spine_arr[i].0 + base_normals[i].0 * lat_offset,
                spine_arr[i].1 + base_normals[i].1 * lat_offset,
            )
        });
        // Recompute normals along the undulated centerline so hull and fins track local curvature
        let normals = Self::compute_normals(&points);

        const BASE_WIDTHS: [f32; N] = [7.5, 11.0, 13.5, 13.0, 11.8, 10.0, 8.2, 6.5, 4.8, 3.2, 2.0];
        let scale = fish.scale;
        let mut left_hull = [(0.0f32, 0.0f32); N];
        let mut right_hull = [(0.0f32, 0.0f32); N];

        for i in 0..N {
            let w = BASE_WIDTHS[i] * scale;
            let (px, py) = points[i];
            let (nx, ny) = normals[i];
            left_hull[i] = (px + nx * w, py + ny * w);
            right_hull[i] = (px - nx * w, py - ny * w);
        }

        Self::draw_pectoral_fins(pixmap, fish, &points, &normals);
        Self::draw_ventral_fins(pixmap, fish, &points, &normals);
        Self::draw_caudal_fin(pixmap, fish, &points, &normals);

        let body_path =
            Self::build_body_path(&points, &left_hull, &right_hull, fish.heading, scale);
        if let Some(path) = body_path {
            let mut paint = antialiased_paint();
            let (r, g, b, a) = match fish.variety {
                KoiVariety::Kohaku | KoiVariety::Sanke | KoiVariety::Tancho => (248, 246, 242, 245),
                KoiVariety::YamabukiOgon => (238, 188, 42, 245),
                KoiVariety::Showa => (35, 36, 40, 245),
            };
            paint.set_color_rgba8(r, g, b, a);
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );

            let stroke = Stroke {
                width: 1.0,
                ..Default::default()
            };
            let mut stroke_paint = antialiased_paint();
            stroke_paint.set_color_rgba8(
                r.saturating_sub(40),
                g.saturating_sub(40),
                b.saturating_sub(40),
                120,
            );
            pixmap.stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
        }

        Self::draw_variety_patterns(pixmap, fish, &points);
        Self::draw_dorsal_ridge(pixmap, &points, scale);
        Self::draw_eyes(pixmap, &points[1], normals[1], scale);
    }

    fn build_body_path(
        points: &[(f32, f32)],
        left: &[(f32, f32)],
        right: &[(f32, f32)],
        heading: f32,
        scale: f32,
    ) -> Option<Path> {
        let mut pb = PathBuilder::new();
        let snout = (
            points[0].0 + heading.cos() * 8.0 * scale,
            points[0].1 + heading.sin() * 8.0 * scale,
        );

        pb.move_to(snout.0, snout.1);
        pb.quad_to(left[0].0, left[0].1, left[1].0, left[1].1);
        for i in 2..left.len() {
            let mid_x = (left[i - 1].0 + left[i].0) * 0.5;
            let mid_y = (left[i - 1].1 + left[i].1) * 0.5;
            pb.quad_to(left[i - 1].0, left[i - 1].1, mid_x, mid_y);
        }
        let last = left.len() - 1;
        pb.line_to(left[last].0, left[last].1);
        pb.line_to(right[last].0, right[last].1);

        for i in (1..right.len()).rev() {
            let mid_x = (right[i].0 + right[i - 1].0) * 0.5;
            let mid_y = (right[i].1 + right[i - 1].1) * 0.5;
            pb.quad_to(right[i].0, right[i].1, mid_x, mid_y);
        }
        pb.quad_to(right[0].0, right[0].1, snout.0, snout.1);
        pb.close();

        pb.finish()
    }

    fn draw_pectoral_fins(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32)],
        normals: &[(f32, f32)],
    ) {
        let anchor = points[2];
        let (nx, ny) = normals[2];
        let scale = fish.scale;

        let flutter = if fish.fin_flutter > 0.0 {
            fish.swim_phase.sin() * 0.28
        } else {
            (fish.swim_phase * 0.5).sin() * 0.14
        };

        let fin_length = 26.0 * scale;
        let fin_spread = 15.0 * scale;
        // Local trailing angle (-T = (-ny, nx)) at the pectoral anchor;
        // normal +N lies at (base_angle - PI/2), so left fins sweep by subtracting angle
        // and right fins sweep by adding angle, keeping both outside the hull.
        let base_angle = nx.atan2(-ny);
        let left_angle = base_angle - 0.95 - flutter;
        let right_angle = base_angle + 0.95 + flutter;

        let (r, g, b) = match fish.variety {
            KoiVariety::YamabukiOgon => (245, 205, 80),
            _ => (240, 244, 250),
        };
        let mut paint = antialiased_paint();
        paint.set_color_rgba8(r, g, b, 140);

        let left_root = (anchor.0 + nx * 8.0 * scale, anchor.1 + ny * 8.0 * scale);
        let left_tip = (
            left_root.0 + left_angle.cos() * fin_length,
            left_root.1 + left_angle.sin() * fin_length,
        );
        let left_rear = (
            left_root.0 + (left_angle + 0.5).cos() * fin_spread,
            left_root.1 + (left_angle + 0.5).sin() * fin_spread,
        );

        let mut pb_left = PathBuilder::new();
        pb_left.move_to(left_root.0, left_root.1);
        pb_left.quad_to(
            left_root.0 + left_angle.cos() * (fin_length * 0.6) + nx * 6.0 * scale,
            left_root.1 + left_angle.sin() * (fin_length * 0.6) + ny * 6.0 * scale,
            left_tip.0,
            left_tip.1,
        );
        pb_left.quad_to(left_rear.0, left_rear.1, left_root.0, left_root.1);
        pb_left.close();

        if let Some(path) = pb_left.finish() {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }

        let right_root = (anchor.0 - nx * 8.0 * scale, anchor.1 - ny * 8.0 * scale);
        let right_tip = (
            right_root.0 + right_angle.cos() * fin_length,
            right_root.1 + right_angle.sin() * fin_length,
        );
        let right_rear = (
            right_root.0 + (right_angle - 0.5).cos() * fin_spread,
            right_root.1 + (right_angle - 0.5).sin() * fin_spread,
        );

        let mut pb_right = PathBuilder::new();
        pb_right.move_to(right_root.0, right_root.1);
        pb_right.quad_to(
            right_root.0 + right_angle.cos() * (fin_length * 0.6) - nx * 6.0 * scale,
            right_root.1 + right_angle.sin() * (fin_length * 0.6) - ny * 6.0 * scale,
            right_tip.0,
            right_tip.1,
        );
        pb_right.quad_to(right_rear.0, right_rear.1, right_root.0, right_root.1);
        pb_right.close();

        if let Some(path) = pb_right.finish() {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    fn draw_ventral_fins(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32)],
        normals: &[(f32, f32)],
    ) {
        let anchor = points[5];
        let (nx, ny) = normals[5];
        let scale = fish.scale;
        let fin_len = 12.0 * scale;
        // Local trailing angle along the spine at the ventral anchor
        let base_angle = nx.atan2(-ny);

        let mut paint = antialiased_paint();
        paint.set_color_rgba8(240, 244, 250, 110);

        let l_root = (anchor.0 + nx * 6.0 * scale, anchor.1 + ny * 6.0 * scale);
        let l_tip = (
            l_root.0 + (base_angle - 0.45).cos() * fin_len,
            l_root.1 + (base_angle - 0.45).sin() * fin_len,
        );
        let mut pb_l = PathBuilder::new();
        pb_l.move_to(l_root.0, l_root.1);
        pb_l.line_to(l_tip.0, l_tip.1);
        pb_l.line_to(l_root.0 + nx * 2.0 * scale, l_root.1 + ny * 2.0 * scale);
        pb_l.close();
        if let Some(p) = pb_l.finish() {
            pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }

        let r_root = (anchor.0 - nx * 6.0 * scale, anchor.1 - ny * 6.0 * scale);
        let r_tip = (
            r_root.0 + (base_angle + 0.45).cos() * fin_len,
            r_root.1 + (base_angle + 0.45).sin() * fin_len,
        );
        let mut pb_r = PathBuilder::new();
        pb_r.move_to(r_root.0, r_root.1);
        pb_r.line_to(r_tip.0, r_tip.1);
        pb_r.line_to(r_root.0 - nx * 2.0 * scale, r_root.1 - ny * 2.0 * scale);
        pb_r.close();
        if let Some(p) = pb_r.finish() {
            pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    fn draw_caudal_fin(
        pixmap: &mut PixmapMut,
        fish: &KoiFish,
        points: &[(f32, f32)],
        normals: &[(f32, f32)],
    ) {
        let n = points.len();
        let stem = points[n - 1];
        let pre_stem = points[n - 2];
        let (nx, ny) = normals[n - 1];
        let scale = fish.scale;

        let dir_x = stem.0 - pre_stem.0;
        let dir_y = stem.1 - pre_stem.1;
        // Phase-lagged flexible caudal blade scales with beat-and-glide amplitude so the
        // tail whips forcefully during bursts/kicks and straightens naturally during glides.
        let fin_lag = (fish.swim_phase - (n as f32) * 0.56 - 0.85).sin()
            * (0.36 * fish.tail_amplitude_scale.clamp(0.2, 1.4));
        let tail_angle = dir_y.atan2(dir_x) + fin_lag;
        let (fnx, fny) = (-tail_angle.sin(), tail_angle.cos());

        let tail_len = 28.0 * scale;
        let tail_width = 16.0 * scale;

        let tip_top = (
            stem.0 + tail_angle.cos() * tail_len + fnx * tail_width,
            stem.1 + tail_angle.sin() * tail_len + fny * tail_width,
        );
        let tip_bot = (
            stem.0 + tail_angle.cos() * tail_len - fnx * tail_width,
            stem.1 + tail_angle.sin() * tail_len - fny * tail_width,
        );
        let tip_center = (
            stem.0 + tail_angle.cos() * (tail_len * 0.72),
            stem.1 + tail_angle.sin() * (tail_len * 0.72),
        );

        let mut pb = PathBuilder::new();
        pb.move_to(stem.0, stem.1);
        pb.quad_to(
            stem.0 + nx * (tail_width * 0.5),
            stem.1 + ny * (tail_width * 0.5),
            tip_top.0,
            tip_top.1,
        );
        pb.quad_to(tip_center.0, tip_center.1, tip_bot.0, tip_bot.1);
        pb.quad_to(
            stem.0 - nx * (tail_width * 0.5),
            stem.1 - ny * (tail_width * 0.5),
            stem.0,
            stem.1,
        );
        pb.close();

        let (r, g, b) = match fish.variety {
            KoiVariety::YamabukiOgon => (250, 210, 75),
            _ => (242, 245, 252),
        };

        let mut paint = antialiased_paint();
        paint.set_color_rgba8(r, g, b, 150);

        if let Some(path) = pb.finish() {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    fn draw_variety_patterns(pixmap: &mut PixmapMut, fish: &KoiFish, points: &[(f32, f32)]) {
        let scale = fish.scale;
        let mut paint_red = antialiased_paint();
        paint_red.set_color_rgba8(228, 55, 30, 240);

        let mut paint_black = antialiased_paint();
        paint_black.set_color_rgba8(26, 26, 28, 240);

        let mut paint_white = antialiased_paint();
        paint_white.set_color_rgba8(248, 248, 248, 240);

        match fish.variety {
            KoiVariety::Kohaku => {
                Self::draw_spot(pixmap, points[1].0, points[1].1, 7.5 * scale, &paint_red);
                Self::draw_spot(pixmap, points[3].0, points[3].1, 9.5 * scale, &paint_red);
                Self::draw_spot(pixmap, points[6].0, points[6].1, 6.5 * scale, &paint_red);
            }
            KoiVariety::Sanke => {
                Self::draw_spot(pixmap, points[1].0, points[1].1, 7.0 * scale, &paint_red);
                Self::draw_spot(pixmap, points[3].0, points[3].1, 9.0 * scale, &paint_red);
                Self::draw_spot(pixmap, points[6].0, points[6].1, 6.0 * scale, &paint_red);

                Self::draw_spot(
                    pixmap,
                    points[2].0 + 3.0 * scale,
                    points[2].1,
                    4.2 * scale,
                    &paint_black,
                );
                Self::draw_spot(
                    pixmap,
                    points[5].0 - 3.0 * scale,
                    points[5].1,
                    4.5 * scale,
                    &paint_black,
                );
                Self::draw_spot(pixmap, points[8].0, points[8].1, 3.2 * scale, &paint_black);
            }
            KoiVariety::YamabukiOgon => {
                let mut paint_gold = antialiased_paint();
                paint_gold.set_color_rgba8(255, 220, 85, 210);
                Self::draw_spot(pixmap, points[2].0, points[2].1, 6.0 * scale, &paint_gold);
                Self::draw_spot(pixmap, points[4].0, points[4].1, 5.0 * scale, &paint_gold);
            }
            KoiVariety::Showa => {
                Self::draw_spot(pixmap, points[1].0, points[1].1, 7.5 * scale, &paint_red);
                Self::draw_spot(pixmap, points[4].0, points[4].1, 8.5 * scale, &paint_red);
                Self::draw_spot(pixmap, points[7].0, points[7].1, 5.5 * scale, &paint_red);

                Self::draw_spot(
                    pixmap,
                    points[2].0 - 4.0 * scale,
                    points[2].1,
                    5.0 * scale,
                    &paint_white,
                );
                Self::draw_spot(
                    pixmap,
                    points[5].0 + 4.0 * scale,
                    points[5].1,
                    5.0 * scale,
                    &paint_white,
                );
            }
            KoiVariety::Tancho => {
                let crown_center = points[0];
                let mut paint_crown = antialiased_paint();
                paint_crown.set_color_rgba8(218, 32, 22, 245);
                Self::draw_spot(
                    pixmap,
                    crown_center.0,
                    crown_center.1,
                    5.8 * scale,
                    &paint_crown,
                );
            }
        }
    }

    fn draw_spot(pixmap: &mut PixmapMut, x: f32, y: f32, radius: f32, paint: &Paint) {
        let mut pb = PathBuilder::new();
        pb.push_circle(x, y, radius);
        if let Some(path) = pb.finish() {
            pixmap.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    fn draw_dorsal_ridge(pixmap: &mut PixmapMut, points: &[(f32, f32)], scale: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(points[2].0, points[2].1);
        for pt in &points[3..=8] {
            pb.line_to(pt.0, pt.1);
        }
        if let Some(path) = pb.finish() {
            let stroke = Stroke {
                width: 1.4 * scale,
                line_cap: LineCap::Round,
                ..Default::default()
            };

            let mut paint = antialiased_paint();
            paint.set_color_rgba8(255, 255, 255, 75);
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    fn draw_eyes(pixmap: &mut PixmapMut, cranium: &(f32, f32), normal: (f32, f32), scale: f32) {
        let eye_dist = 6.8 * scale;
        let eye_r = 1.4 * scale;

        let left_eye = (
            cranium.0 + normal.0 * eye_dist,
            cranium.1 + normal.1 * eye_dist,
        );
        let right_eye = (
            cranium.0 - normal.0 * eye_dist,
            cranium.1 - normal.1 * eye_dist,
        );

        let mut paint = antialiased_paint();
        paint.set_color_rgba8(20, 20, 24, 230);

        Self::draw_spot(pixmap, left_eye.0, left_eye.1, eye_r, &paint);
        Self::draw_spot(pixmap, right_eye.0, right_eye.1, eye_r, &paint);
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
            let pts: [(f32, f32); KoiFish::SPINE_SEGMENTS] = std::array::from_fn(|i| fish.spine[i]);
            let normals = FishDrawer::compute_normals(&pts);

            // Pectoral anchor (index 2, body half-width 13.5)
            let (nx2, ny2) = normals[2];
            let base2 = nx2.atan2(-ny2);
            let l_angle = base2 - 0.95;
            let r_angle = base2 + 0.95;
            let l_lat = 8.0 + (l_angle.cos() * nx2 + l_angle.sin() * ny2) * 26.0;
            let r_lat = -8.0 + (r_angle.cos() * nx2 + r_angle.sin() * ny2) * 26.0;
            assert!(
                l_lat > 13.5,
                "left pectoral tip ({l_lat:.2}) must extend outside +N hull"
            );
            assert!(
                r_lat < -13.5,
                "right pectoral tip ({r_lat:.2}) must extend outside -N hull"
            );

            // Ventral anchor (index 5, body half-width 10.0)
            let (nx5, ny5) = normals[5];
            let base5 = nx5.atan2(-ny5);
            let vl_lat = 6.0 + ((base5 - 0.45).cos() * nx5 + (base5 - 0.45).sin() * ny5) * 12.0;
            let vr_lat = -6.0 + ((base5 + 0.45).cos() * nx5 + (base5 + 0.45).sin() * ny5) * 12.0;
            assert!(
                vl_lat > 10.0,
                "left ventral tip ({vl_lat:.2}) must extend outside +N hull"
            );
            assert!(
                vr_lat < -10.0,
                "right ventral tip ({vr_lat:.2}) must extend outside -N hull"
            );
        }
    }
}
