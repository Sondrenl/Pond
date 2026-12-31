use std::f32::consts::PI;

/// Normalizes an angle in radians into `(-PI, PI]`. Non-finite inputs map to `0.0`.
#[inline]
fn wrap_angle(angle: f32) -> f32 {
    if !angle.is_finite() {
        return 0.0;
    }
    let mut a = (angle + PI).rem_euclid(2.0 * PI) - PI;
    if a <= -PI {
        a += 2.0 * PI;
    }
    a
}

/// Interpolates from angle `from` toward `to` along the shortest angular arc.
#[inline]
fn lerp_angle(from: f32, to: f32, weight: f32) -> f32 {
    let diff = wrap_angle(to - from);
    wrap_angle(from + diff * weight.clamp(0.0, 1.0))
}

/// Distinctive varieties of Japanese Koi fish, each with its own signature
/// coloration and patterning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KoiVariety {
    /// Pure white body with vivid scarlet/crimson (Hi) patches.
    Kohaku,
    /// White body with scarlet (Hi) and inky black (Sumi) patches.
    Sanke,
    /// Lustrous metallic golden-yellow body with amber highlights.
    YamabukiOgon,
    /// Deep black body adorned with vermilion and pure white markings.
    Showa,
    /// Snow-white body with an iconic circular crimson crown on the head.
    Tancho,
}

/// Biomechanical swimming state governing both idle burst-and-coast locomotion
/// (Weihs 1974) and the three-stage C-start escape response (Domenici & Blake 1997).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SwimState {
    /// Intermittent beat-and-glide cruising.
    Cruising,
    /// Stage 1 of C-start: rapid unilateral C-bend toward the escape direction.
    CStartBend {
        /// Remaining duration in Stage 1 (seconds).
        timer: f32,
        /// Total duration of Stage 1 (seconds).
        duration: f32,
        /// Signed bend side (`+1.0` or `-1.0`) matching the turn direction.
        side: f32,
    },
    /// Stage 2 of C-start: straightening and opposite tail whip launching the fish away.
    CStartLaunch {
        /// Remaining duration in Stage 2 (seconds).
        timer: f32,
        /// Total duration of Stage 2 (seconds).
        duration: f32,
        /// Opposite of Stage 1 side for the contralateral propulsive kick.
        side: f32,
    },
    /// Stage 3 of C-start: high-speed escape glide relaxing smoothly back to cruising.
    FleeCoast {
        /// Remaining duration in Stage 3 (seconds).
        timer: f32,
        /// Total duration of Stage 3 (seconds).
        duration: f32,
    },
}

/// Represents an autonomous 2D Koi fish swimming in the pond with multi-joint
/// spine inverse kinematics, organic steering, and reactive darting behaviors.
#[derive(Debug, Clone)]
pub struct KoiFish {
    /// Identifier for variety styling.
    pub variety: KoiVariety,
    /// Spine joint positions in world coordinates (index 0 is the head).
    pub spine: Vec<(f32, f32)>,
    /// Distance between adjacent spine joints.
    pub segment_length: f32,
    /// Overall scale factor for fish size variation.
    pub scale: f32,

    /// Current heading angle in radians.
    pub heading: f32,
    /// Target heading angle toward which the fish is smoothly steering.
    pub target_heading: f32,
    /// Current forward swimming speed in pixels per second.
    pub speed: f32,
    /// Normal cruising speed when relaxed.
    pub cruise_speed: f32,
    /// Maximum speed during panicked darting.
    pub burst_speed: f32,

    /// Wandering direction perturbation angle.
    pub wander_angle: f32,
    /// Timer for wandering direction changes.
    pub wander_timer: f32,

    /// Accumulated swim phase driving sinusoidal tail undulation.
    pub swim_phase: f32,
    /// Current tail oscillation frequency (Hz).
    pub tail_frequency: f32,
    /// Normalized wave amplitude multiplier `[0..~1.6]` driven by beat-and-glide / escape effort.
    pub tail_amplitude_scale: f32,
    /// Phase `[0, 1)` within the idle burst-and-coast cycle (Weihs 1974).
    pub glide_cycle: f32,

    /// Active locomotion / escape state machine.
    pub swim_state: SwimState,
    /// Remaining time of pectoral fin flutter excitement.
    pub fin_flutter: f32,
    /// Smoothed signed angular velocity (rad/s) driving tail-powered turn curvature.
    pub turn_rate: f32,
    /// Signed C-start lateral bend intensity `[-1.0, 1.0]` spanning the spine.
    pub c_bend: f32,
}

impl KoiFish {
    /// Number of spine joints along the body length.
    pub const SPINE_SEGMENTS: usize = 11;

    /// Idle burst-and-coast cycle period in seconds (Weihs 1974).
    const GLIDE_CYCLE_PERIOD: f32 = 2.4;
    /// Fraction of the idle cycle spent in the active tail-beat phase.
    const BEAT_FRACTION: f32 = 0.42;
    /// Stage 2 (propulsive contralateral tail kick) duration in seconds.
    const CSTART_LAUNCH_DURATION: f32 = 0.28;
    /// Stage 3 (escape coast/swim) duration in seconds.
    const FLEE_COAST_DURATION: f32 = 1.9;

    /// Maximum angular deflection (radians) allowed at each spine joint `i` (`1..SPINE_SEGMENTS`).
    /// Keeps the skull, neck, and shoulders stiff (~12° combined) while concentrating ~83% of
    /// total bend in the muscular posterior torso and tail peduncle (total ~116° max).
    const MAX_JOINT_BENDS: [f32; Self::SPINE_SEGMENTS - 1] = [
        0.05, // 0 -> 1 (rigid skull / head)
        0.07, // 1 -> 2 (stiff neck / gill plates)
        0.09, // 2 -> 3 (shoulders / pectoral base)
        0.13, // 3 -> 4 (mid torso)
        0.18, // 4 -> 5 (posterior muscle begins)
        0.22, // 5 -> 6
        0.26, // 6 -> 7
        0.30, // 7 -> 8
        0.34, // 8 -> 9
        0.38, // 9 -> 10 (powerful tail peduncle)
    ];

    /// Creates a new koi fish of the specified variety at initial position (x, y).
    pub fn new(variety: KoiVariety, x: f32, y: f32, heading: f32, scale: f32) -> Self {
        let heading = wrap_angle(heading);
        let segment_length = 8.5 * scale;
        let mut spine = Vec::with_capacity(Self::SPINE_SEGMENTS);

        // Lay out initial spine joints trailing behind the head
        let dir_x = -heading.cos();
        let dir_y = -heading.sin();
        for i in 0..Self::SPINE_SEGMENTS {
            let offset = i as f32 * segment_length;
            spine.push((x + dir_x * offset, y + dir_y * offset));
        }

        let cruise_speed = 42.0 * scale;
        let burst_speed = 165.0 * scale;

        Self {
            variety,
            spine,
            segment_length,
            scale,
            heading,
            target_heading: heading,
            speed: cruise_speed,
            cruise_speed,
            burst_speed,
            wander_angle: 0.0,
            wander_timer: 0.0,
            swim_phase: 0.0,
            tail_frequency: 0.95,
            tail_amplitude_scale: 1.0,
            // Stagger idle beat-and-glide phase per fish so the school doesn't pulse in unison
            glide_cycle: (heading.abs() / PI).rem_euclid(1.0),
            swim_state: SwimState::Cruising,
            fin_flutter: 0.0,
            turn_rate: 0.0,
            c_bend: 0.0,
        }
    }

    /// Returns true while the fish is executing any stage of a C-start escape.
    #[inline]
    pub fn is_panicking(&self) -> bool {
        !matches!(self.swim_state, SwimState::Cruising)
    }

    /// Returns the world position of the koi's head.
    #[inline]
    pub fn head_pos(&self) -> (f32, f32) {
        self.spine[0]
    }

    /// Triggers a biomechanical three-stage C-start escape away from `(disturbance_x, disturbance_y)`.
    pub fn trigger_panic(&mut self, disturbance_x: f32, disturbance_y: f32) {
        let (hx, hy) = self.head_pos();
        let dx = hx - disturbance_x;
        let dy = hy - disturbance_y;
        let dist_sq = dx * dx + dy * dy;

        if dist_sq > 0.001 {
            // Escape vector directly away from the disturbance.
            // Only break exact collinear symmetry (never flip an off-center click across ±PI).
            let base_angle = dy.atan2(dx);
            let rel = wrap_angle(base_angle - self.heading);
            let side = if rel != 0.0 {
                rel.signum()
            } else if (self.spine[0].0.abs() as usize) & 1 == 0 {
                1.0
            } else {
                -1.0
            };
            let escape_angle = if rel.abs() > PI - 0.08 {
                wrap_angle(base_angle - side * 0.25)
            } else {
                base_angle
            };

            let turn_mag = wrap_angle(escape_angle - self.heading).abs();
            // Stage 1 duration scales with required turn angle: fast (~0.08s) when facing away,
            // crisp (~0.34s) full C-bend when facing straight toward the click.
            let bend_duration = 0.08 + (turn_mag / PI) * 0.26;
            self.target_heading = escape_angle;
            self.swim_state = SwimState::CStartBend {
                timer: bend_duration,
                duration: bend_duration,
                side,
            };
            self.tail_frequency = 1.6;
            self.fin_flutter = 2.6;
        }
    }

    /// Updates autonomous swimming behaviors, steering, boundary avoidance, and spine IK.
    pub fn update(
        &mut self,
        dt: f32,
        bounds_width: f32,
        bounds_height: f32,
        cursor_pos: Option<(f32, f32)>,
        other_fish_positions: &[(f32, f32)],
    ) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let (mut hx, mut hy) = self.head_pos();

        // 1. Advance the locomotion / C-start state machine.
        self.swim_state = match self.swim_state {
            SwimState::Cruising => SwimState::Cruising,
            SwimState::CStartBend {
                timer,
                duration,
                side,
            } => {
                let next = timer - dt;
                if next <= 0.0 {
                    SwimState::CStartLaunch {
                        timer: Self::CSTART_LAUNCH_DURATION,
                        duration: Self::CSTART_LAUNCH_DURATION,
                        side: -side,
                    }
                } else {
                    SwimState::CStartBend {
                        timer: next,
                        duration,
                        side,
                    }
                }
            }
            SwimState::CStartLaunch {
                timer,
                duration,
                side,
            } => {
                let next = timer - dt;
                if next <= 0.0 {
                    SwimState::FleeCoast {
                        timer: Self::FLEE_COAST_DURATION,
                        duration: Self::FLEE_COAST_DURATION,
                    }
                } else {
                    SwimState::CStartLaunch {
                        timer: next,
                        duration,
                        side,
                    }
                }
            }
            SwimState::FleeCoast { timer, duration } => {
                let next = timer - dt;
                if next <= 0.0 {
                    SwimState::Cruising
                } else {
                    SwimState::FleeCoast {
                        timer: next,
                        duration,
                    }
                }
            }
        };
        let panicking = self.is_panicking();

        if self.fin_flutter > 0.0 {
            self.fin_flutter = (self.fin_flutter - dt).max(0.0);
        }

        // 2. Cursor proximity detection (fish gently moves away from approaching cursor)
        if let Some((cx, cy)) = cursor_pos {
            let dx = hx - cx;
            let dy = hy - cy;
            let dist_sq = dx * dx + dy * dy;
            let avoid_dist = 110.0 * self.scale;
            if dist_sq < avoid_dist * avoid_dist && dist_sq > 1.0 {
                let dist = dist_sq.sqrt();
                let escape_angle = dy.atan2(dx);
                let weight = ((1.0 - dist / avoid_dist) * (dt * 6.0)).clamp(0.0, 1.0);
                self.target_heading = lerp_angle(self.target_heading, escape_angle, weight);
                if !panicking && self.speed < self.cruise_speed * 1.4 {
                    self.speed += 30.0 * dt * self.scale;
                }
            }
        }

        // 3. Autonomous wandering behavior (mean-reverting and bounded to prevent endless circling)
        self.wander_timer -= dt;
        if self.wander_timer <= 0.0 {
            self.wander_timer = 1.4 + (self.heading.cos() * 0.6).abs();
            if !panicking {
                let delta =
                    ((hx.abs() as usize * 17 + hy.abs() as usize * 31) % 100) as f32 / 100.0 - 0.5;
                self.wander_angle = (self.wander_angle * 0.45 + delta * 1.2).clamp(-0.65, 0.65);
                self.target_heading = wrap_angle(self.heading + self.wander_angle);
            }
        }

        // 4. Boundary steering: Softly push fish away from window edges
        let margin = 130.0 * self.scale;
        let mut steer_x = 0.0;
        let mut steer_y = 0.0;

        if hx < margin {
            steer_x += (margin - hx) / margin;
        } else if hx > bounds_width - margin {
            steer_x -= (hx - (bounds_width - margin)) / margin;
        }

        if hy < margin {
            steer_y += (margin - hy) / margin;
        } else if hy > bounds_height - margin {
            steer_y -= (hy - (bounds_height - margin)) / margin;
        }

        if steer_x != 0.0 || steer_y != 0.0 {
            let avoid_heading = steer_y.atan2(steer_x);
            let urgency = (steer_x * steer_x + steer_y * steer_y).sqrt().min(1.0);
            let turn_weight = (urgency * (dt * 8.0)).clamp(0.0, 1.0);
            self.target_heading = lerp_angle(self.target_heading, avoid_heading, turn_weight);
        }

        // 5. School separation: Prevent excessive overlap with other fish
        // (softened during panic so fleeing fish don't deflect back toward the click origin)
        let sep_scale = if panicking { 0.25 } else { 1.0 };
        for &(ox, oy) in other_fish_positions {
            let dx = hx - ox;
            let dy = hy - oy;
            let dist_sq = dx * dx + dy * dy;
            let min_sep = 75.0 * self.scale;
            if dist_sq < min_sep * min_sep && dist_sq > 0.1 {
                let repulse_heading = dy.atan2(dx);
                let weight = (dt * 4.0).clamp(0.0, 0.35) * sep_scale;
                self.target_heading = lerp_angle(self.target_heading, repulse_heading, weight);
            }
        }

        // 6. Stage-driven speed, turn rate, tail wave amplitude, and C-bend curvature.
        let angle_diff = wrap_angle(self.target_heading - self.heading);
        let old_heading = self.heading;
        let max_turn_rate = match self.swim_state {
            SwimState::CStartBend {
                timer,
                duration,
                side,
            } => {
                // Stage 1: rapid unilateral C-bend turning toward the escape vector
                // while holding speed at or below cruise so the fish never charges the click.
                let progress = (1.0 - timer / duration).clamp(0.0, 1.0);
                let target_speed = self.cruise_speed * 0.72;
                self.speed += (target_speed - self.speed) * (dt * 12.0).min(1.0);
                let target_bend = side * (0.45 + 0.55 * progress);
                self.c_bend += (target_bend - self.c_bend) * (dt * 20.0).min(1.0);
                self.tail_frequency = 1.6;
                self.tail_amplitude_scale +=
                    (0.55 - self.tail_amplitude_scale) * (dt * 8.0).min(1.0);
                // Turn quickly enough to finish the C-bend right as Stage 1 hands off to Stage 2
                (angle_diff.abs() / timer.max(dt)).clamp(3.2, 8.8)
            }
            SwimState::CStartLaunch {
                timer,
                duration,
                side,
            } => {
                // Stage 2: explosive contralateral tail whip launching the fish away.
                let progress = (1.0 - timer / duration).clamp(0.0, 1.0);
                let target_speed = self.burst_speed;
                self.speed += (target_speed - self.speed) * (dt * 14.0).min(1.0);
                let target_bend = side * (0.85 * (1.0 - progress * 0.65));
                self.c_bend += (target_bend - self.c_bend) * (dt * 18.0).min(1.0);
                self.tail_frequency = 2.5;
                self.tail_amplitude_scale +=
                    (1.35 - self.tail_amplitude_scale) * (dt * 12.0).min(1.0);
                (self.speed / (22.0 * self.scale)).clamp(2.0, 4.5)
            }
            SwimState::FleeCoast { timer, duration } => {
                // Stage 3: smooth ease-out deceleration and calming tail beats back to cruise.
                let t = (timer / duration).clamp(0.0, 1.0);
                let decay = t * (2.0 - t);
                let target_speed =
                    self.cruise_speed + (self.burst_speed - self.cruise_speed) * decay;
                self.speed += (target_speed - self.speed) * (dt * 6.0).min(1.0);
                self.c_bend *= (1.0 - dt * 6.0).max(0.0);
                self.tail_frequency = 0.95 + 1.45 * decay;
                let target_amp = 0.55 + 0.70 * decay;
                self.tail_amplitude_scale +=
                    (target_amp - self.tail_amplitude_scale) * (dt * 5.0).min(1.0);
                (self.speed / (28.0 * self.scale)).clamp(1.2, 3.6)
            }
            SwimState::Cruising => {
                // Idle burst-and-coast (Weihs 1974): alternate a deliberate tail-beat surge
                // with a relaxed straight-body glide decelerating under water drag.
                self.glide_cycle =
                    (self.glide_cycle + dt / Self::GLIDE_CYCLE_PERIOD).rem_euclid(1.0);
                let beat_envelope = if self.glide_cycle < Self::BEAT_FRACTION {
                    let u = self.glide_cycle / Self::BEAT_FRACTION;
                    (u * PI).sin()
                } else {
                    0.0
                };
                let target_speed = self.cruise_speed * (0.68 + 0.62 * beat_envelope);
                let speed_rate = if target_speed > self.speed { 5.5 } else { 2.2 };
                self.speed += (target_speed - self.speed) * (dt * speed_rate).min(1.0);
                self.c_bend *= (1.0 - dt * 5.0).max(0.0);
                self.tail_frequency = 0.65 + 0.50 * beat_envelope;
                let target_amp = 0.24 + 0.86 * beat_envelope;
                self.tail_amplitude_scale +=
                    (target_amp - self.tail_amplitude_scale) * (dt * 6.0).min(1.0);
                (self.speed / (48.0 * self.scale)).clamp(0.7, 3.2)
            }
        };

        let max_turn = (max_turn_rate * dt).max(0.0);
        let d_heading = angle_diff.clamp(-max_turn, max_turn);
        self.heading = wrap_angle(self.heading + d_heading);

        // Smooth signed angular velocity used to drive tail-powered turning bend & amplitude
        let raw_turn_rate = d_heading / dt;
        self.turn_rate += (raw_turn_rate - self.turn_rate) * (dt * 10.0).min(1.0);

        // 7. Advance around the center of mass (behind the pectoral shoulders, ~2.5 segments
        // back) rather than pivoting on the nose/neck so the head sweeps cleanly into turns
        // while the posterior spine and tail swing across the water.
        let advance = self.speed * dt;
        let com_offset = 2.5 * self.segment_length;
        let com_x = hx - old_heading.cos() * com_offset + self.heading.cos() * advance;
        let com_y = hy - old_heading.sin() * com_offset + self.heading.sin() * advance;
        hx = com_x + self.heading.cos() * com_offset;
        hy = com_y + self.heading.sin() * com_offset;

        // Clamp to stay strictly on-screen (safe even for tiny transient window bounds)
        let min_x = 10.0_f32.min(bounds_width * 0.5);
        let max_x = (bounds_width - 10.0).max(min_x);
        let min_y = 10.0_f32.min(bounds_height * 0.5);
        let max_y = (bounds_height - 10.0).max(min_y);
        hx = hx.clamp(min_x, max_x);
        hy = hy.clamp(min_y, max_y);
        self.spine[0] = (hx, hy);

        // 8. Advance swimming phase for tail undulation (wrapped at common period 20*PI
        // of the 1.0 tail and 0.5 calm fin harmonics to preserve f32 precision long-term)
        self.swim_phase =
            (self.swim_phase + dt * self.tail_frequency * 2.0 * PI).rem_euclid(20.0 * PI);

        // 9. Angle-constrained Inverse Kinematics spine solver.
        // Enforces exact inter-joint spacing and anatomical per-joint bend limits so the
        // body can never kink, fold backward through itself, or curl into a circle.
        let mut ref_angle = wrap_angle(self.heading + PI);
        for i in 1..Self::SPINE_SEGMENTS {
            let prev = self.spine[i - 1];
            let curr = self.spine[i];

            let dx = curr.0 - prev.0;
            let dy = curr.1 - prev.1;
            let seg_angle = if dx * dx + dy * dy > 1e-8 {
                dy.atan2(dx)
            } else {
                ref_angle
            };

            let max_bend = Self::MAX_JOINT_BENDS[i - 1];
            let bend = wrap_angle(seg_angle - ref_angle).clamp(-max_bend, max_bend);
            let clamped_angle = wrap_angle(ref_angle + bend);

            self.spine[i] = (
                prev.0 + clamped_angle.cos() * self.segment_length,
                prev.1 + clamped_angle.sin() * self.segment_length,
            );
            ref_angle = clamped_angle;
        }
    }

    /// Evaluates the lateral midline offset for spine segment `segment_idx` `[0..N-1]`
    /// using the Videler & Hess (1984) quadratic envelope `A(s) = c0 + c1*s + c2*s^2`
    /// (with subtle head recoil around the shoulder minimum node) plus the active
    /// C-start bend and turn-rate curvature bias.
    #[inline]
    pub fn undulation_offset(&self, segment_idx: usize) -> f32 {
        let s = segment_idx as f32 / (Self::SPINE_SEGMENTS - 1) as f32;
        let wave_phase = self.swim_phase - (segment_idx as f32 * 0.56);
        let envelope = (1.0 - 3.0 * s + 9.5 * s * s) * self.scale * self.tail_amplitude_scale;
        let turn_bias = (self.turn_rate / 3.5).clamp(-1.0, 1.0) * 4.5 * self.scale * s.powf(1.65);
        // C-start curve bows the mid-body subtly outward while wrapping nose and tail inward
        let c_shape = (0.35 * (1.0 - s) * (1.0 - s) + s * s - 0.30) * 11.0 * self.scale;
        wave_phase.sin() * envelope + turn_bias + self.c_bend * c_shape
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_spine(fish: &KoiFish) {
        assert_eq!(fish.spine.len(), KoiFish::SPINE_SEGMENTS);
        assert!(fish.heading.is_finite() && fish.heading.abs() <= PI + 1e-5);
        assert!(fish.target_heading.is_finite() && fish.target_heading.abs() <= PI + 1e-5);

        let mut ref_angle = wrap_angle(fish.heading + PI);
        let mut total_bend = 0.0f32;

        for i in 1..KoiFish::SPINE_SEGMENTS {
            let prev = fish.spine[i - 1];
            let curr = fish.spine[i];
            assert!(curr.0.is_finite() && curr.1.is_finite());

            let dx = curr.0 - prev.0;
            let dy = curr.1 - prev.1;
            let dist = (dx * dx + dy * dy).sqrt();
            assert!(
                (dist - fish.segment_length).abs() < 1e-3,
                "segment {i} length drift: {dist} vs {}",
                fish.segment_length
            );

            let seg_angle = dy.atan2(dx);
            let bend = wrap_angle(seg_angle - ref_angle).abs();
            let max_bend = KoiFish::MAX_JOINT_BENDS[i - 1];
            assert!(
                bend <= max_bend + 1e-3,
                "segment {i} bend {bend:.4} rad exceeded anatomical limit {max_bend:.4} rad"
            );

            total_bend += bend;
            ref_angle = seg_angle;
        }

        // Total cumulative curvature must remain well below a U-turn/circle (< 135°)
        let max_total_bend: f32 = KoiFish::MAX_JOINT_BENDS.iter().sum();
        assert!(
            total_bend <= max_total_bend + 1e-2,
            "total spine bend {total_bend:.4} exceeded {max_total_bend:.4}"
        );

        // Non-adjacent joints (e.g. head vs tail) must never fold back onto each other
        for i in 0..KoiFish::SPINE_SEGMENTS {
            for j in (i + 2)..KoiFish::SPINE_SEGMENTS {
                let a = fish.spine[i];
                let b = fish.spine[j];
                let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
                assert!(
                    d > fish.segment_length * 1.5,
                    "joints {i} and {j} came too close ({d:.2}), indicating self-folding"
                );
            }
        }
    }

    #[test]
    fn test_fish_initialization() {
        let fish = KoiFish::new(KoiVariety::Kohaku, 200.0, 200.0, 0.0, 1.0);
        assert_eq!(fish.spine.len(), KoiFish::SPINE_SEGMENTS);
        assert_eq!(fish.head_pos(), (200.0, 200.0));
        assert!(fish.speed > 0.0);
        assert_valid_spine(&fish);
    }

    #[test]
    fn test_angle_wrapping_and_shortest_arc_lerp() {
        // Interpolating across the ±PI seam must stay near PI, never flip to 0
        let mid = lerp_angle(3.0, -3.0, 0.5);
        assert!(
            mid.abs() > 3.0,
            "expected shortest arc across ±PI, got {mid}"
        );

        // Large unwrapped inputs still normalize cleanly into (-PI, PI]
        let wrapped = wrap_angle(10.0 * PI + 0.5);
        assert!((wrapped - 0.5).abs() < 1e-4);
        assert!((wrap_angle(-PI) - PI).abs() < 1e-5);
        assert!((wrap_angle(PI) - PI).abs() < 1e-5);
        assert_eq!(wrap_angle(f32::NAN), 0.0);
        assert_eq!(wrap_angle(f32::INFINITY), 0.0);
    }

    #[test]
    fn test_negative_and_degenerate_inputs_do_not_panic_or_poison() {
        let mut fish = KoiFish::new(KoiVariety::Kohaku, 200.0, 200.0, 0.0, 1.0);
        let initial_spine = fish.spine.clone();

        // Coincident panic point is ignored without poisoning heading
        fish.trigger_panic(200.0, 200.0);
        assert!(!fish.is_panicking());

        // Zero, negative, and NaN dt are no-ops
        for bad_dt in [0.0, -0.5, f32::NAN, f32::INFINITY] {
            fish.update(bad_dt, 800.0, 600.0, None, &[]);
            assert_eq!(fish.spine, initial_spine);
        }

        // Zero bounds must not panic
        fish.update(1.0 / 60.0, 0.0, 0.0, None, &[]);
        assert_valid_spine(&fish);
    }

    #[test]
    fn test_fish_panic_reflex_turns_without_folding() {
        let mut fish = KoiFish::new(KoiVariety::Sanke, 600.0, 400.0, 0.0, 1.0);
        let normal_speed = fish.speed;
        let disturbance = (620.0, 400.0);

        // Click directly in front of the head (worst-case 180° C-start reversal)
        fish.trigger_panic(disturbance.0, disturbance.1);
        assert!(matches!(fish.swim_state, SwimState::CStartBend { .. }));
        // Must not spike speed immediately while still facing the click
        assert!((fish.speed - normal_speed).abs() < 1e-4);
        // Heading must not teleport instantaneously onto the reverse vector
        assert!(wrap_angle(fish.heading).abs() < 0.1);

        // Step through Stage 1 (CStartBend) -> Stage 2 (CStartLaunch) -> Stage 3 (FleeCoast)
        // verifying no acceleration toward the click during Stage 1, smooth head arc, and valid spine.
        let mut saw_launch = false;
        let mut saw_coast = false;
        for _ in 0..180 {
            let prev_head = fish.head_pos();
            let prev_heading = fish.heading;
            fish.update(1.0 / 60.0, 1200.0, 800.0, None, &[]);
            assert_valid_spine(&fish);

            match fish.swim_state {
                SwimState::CStartBend { .. } => {
                    assert!(
                        fish.speed <= normal_speed + 1e-3,
                        "fish accelerated toward click during Stage 1 C-bend: {:.1} > {:.1}",
                        fish.speed,
                        normal_speed
                    );
                }
                SwimState::CStartLaunch { .. } => saw_launch = true,
                SwimState::FleeCoast { .. } => saw_coast = true,
                SwimState::Cruising => {}
            }

            let (nx, ny) = fish.head_pos();
            let step_dist = ((nx - prev_head.0).powi(2) + (ny - prev_head.1).powi(2)).sqrt();
            let d_heading = wrap_angle(fish.heading - prev_heading).abs();
            if d_heading > 1e-3 {
                let radius = step_dist / d_heading;
                assert!(
                    radius >= 18.0 * fish.scale,
                    "turn radius {radius:.1}px too tight (nose-spinning)"
                );
            }
        }
        assert!(saw_launch, "C-start must enter Stage 2 launch");
        assert!(saw_coast, "C-start must enter Stage 3 flee coast");
        assert!(fish.speed < fish.burst_speed);

        let (hx, hy) = fish.head_pos();
        let escape_dist = ((hx - disturbance.0).powi(2) + (hy - disturbance.1).powi(2)).sqrt();
        assert!(
            escape_dist > 220.0,
            "expected fish to flee >220px from disturbance, got {escape_dist:.1}px"
        );

        // Rear click (already facing away) should launch briskly and flee far
        let mut rear_fish = KoiFish::new(KoiVariety::Sanke, 600.0, 400.0, 0.0, 1.0);
        rear_fish.trigger_panic(580.0, 400.0);
        let mut peak_speed = 0.0f32;
        for _ in 0..180 {
            rear_fish.update(1.0 / 60.0, 1200.0, 800.0, None, &[]);
            peak_speed = peak_speed.max(rear_fish.speed);
            assert_valid_spine(&rear_fish);
        }
        assert!(peak_speed > normal_speed * 2.5);
        assert!((rear_fish.head_pos().0 - 580.0) > 250.0);
    }

    #[test]
    fn test_off_center_front_click_turns_away_from_click_side() {
        // Heading +X (0.0); click slightly on +Y side (620, 405) -> escape must turn via -Y
        let mut fish = KoiFish::new(KoiVariety::Kohaku, 600.0, 400.0, 0.0, 1.0);
        fish.trigger_panic(620.0, 405.0);
        assert!(
            wrap_angle(fish.target_heading - fish.heading) < 0.0,
            "should turn toward -Y away from click at +Y, got target={}",
            fish.target_heading
        );

        // Symmetric click on -Y side (620, 395) -> escape must turn via +Y
        let mut fish2 = KoiFish::new(KoiVariety::Kohaku, 600.0, 400.0, 0.0, 1.0);
        fish2.trigger_panic(620.0, 395.0);
        assert!(
            wrap_angle(fish2.target_heading - fish2.heading) > 0.0,
            "should turn toward +Y away from click at -Y, got target={}",
            fish2.target_heading
        );
    }

    #[test]
    fn test_sustained_swimming_corners_and_clicks_never_coil_or_fold() {
        let mut fish = KoiFish::new(KoiVariety::Kohaku, 30.0, 30.0, -2.5, 1.05);

        for frame in 0..1200 {
            let cursor = if frame % 90 < 45 {
                let (hx, hy) = fish.head_pos();
                Some((
                    hx + fish.heading.cos() * 30.0,
                    hy + fish.heading.sin() * 30.0,
                ))
            } else {
                None
            };
            if frame % 150 == 10 {
                let (hx, hy) = fish.head_pos();
                fish.trigger_panic(
                    hx + fish.heading.cos() * 15.0,
                    hy + fish.heading.sin() * 15.0,
                );
            }
            fish.update(1.0 / 60.0, 800.0, 600.0, cursor, &[(100.0, 100.0)]);
            assert_valid_spine(&fish);
        }

        // Tiny transient bounds during resize must not panic or fold the spine
        fish.update(1.0 / 60.0, 12.0, 12.0, None, &[]);
        assert_valid_spine(&fish);
    }

    #[test]
    fn test_spine_undulation() {
        let mut fish = KoiFish::new(KoiVariety::Tancho, 100.0, 100.0, 0.0, 1.0);
        // Subtle Videler & Hess head recoil, minimum node near shoulders, wide tail sweep
        fish.swim_phase = PI * 0.5;
        let head = fish.undulation_offset(0).abs();
        let tail = fish.undulation_offset(KoiFish::SPINE_SEGMENTS - 1).abs();
        assert!(head > 0.0 && head < 1.5, "head recoil={head:.2}");
        assert!(
            tail > head * 4.0,
            "tail={tail:.2} should dominate head={head:.2}"
        );

        // During a hard turn / C-bend, tail bends strongly into the turn while neck stays controlled
        fish.swim_phase = 0.0;
        fish.turn_rate = 3.0;
        fish.c_bend = 0.8;
        let neck_bias = fish.undulation_offset(1).abs();
        let tail_bias = fish.undulation_offset(KoiFish::SPINE_SEGMENTS - 1);
        assert!(tail_bias > neck_bias * 5.0);
    }

    #[test]
    fn test_burst_and_coast_modulates_idle_speed_and_tail_amplitude() {
        let mut fish = KoiFish::new(KoiVariety::Kohaku, 600.0, 400.0, 0.0, 1.0);
        let mut min_speed = f32::MAX;
        let mut max_speed = 0.0f32;
        let mut min_amp = f32::MAX;
        let mut max_amp = 0.0f32;
        for _ in 0..180 {
            fish.update(1.0 / 60.0, 1200.0, 800.0, None, &[]);
            min_speed = min_speed.min(fish.speed);
            max_speed = max_speed.max(fish.speed);
            min_amp = min_amp.min(fish.tail_amplitude_scale);
            max_amp = max_amp.max(fish.tail_amplitude_scale);
        }
        assert!(
            max_speed > min_speed * 1.35,
            "idle burst-and-coast should surge and glide ({min_speed:.1}..{max_speed:.1})"
        );
        assert!(
            max_amp > min_amp * 2.5,
            "idle tail amplitude should beat and relax ({min_amp:.2}..{max_amp:.2})"
        );
    }
}
