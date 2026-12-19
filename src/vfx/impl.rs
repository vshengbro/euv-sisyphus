use super::*;

/// Inherent implementation of [`VfxEngine`].
impl VfxEngine {
    /// Creates an empty high-impact VFX engine with preallocated pools.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized VFX engine.
    pub fn create() -> Self {
        Self {
            particles: Vec::with_capacity(VFX_MAX_PARTICLES),
            rings: Vec::with_capacity(VFX_MAX_RINGS),
            bolts: Vec::with_capacity(VFX_MAX_BOLTS),
            orbs: Vec::with_capacity(VFX_MAX_COINS),
            floats: Vec::with_capacity(VFX_MAX_FLOATS),
            trauma: 0.0,
            flash_alpha: 0.0,
            flash_color: Color::rgba(255, 224, 120, 255),
            impact_kick: 0.0,
            ledger_pulse: 0.0,
            clock: 0.0,
            seed: VFX_INIT_SEED,
        }
    }

    /// Generates a pseudo-random float in `[0.0, 1.0)`.
    ///
    /// # Returns
    ///
    /// - `f32` - Uniform pseudo-random sample.
    fn next_unit(&mut self) -> f32 {
        let mut x: u32 = self.get_seed();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.set_seed(x);
        (x as f32) / (u32::MAX as f32)
    }

    /// Adds screen-shake trauma clamped to `1.0` and triggers stone squash-stretch kick.
    ///
    /// # Arguments
    ///
    /// - `f32` - Trauma increment in `[0.0, 1.0]`.
    pub fn add_trauma(&mut self, amount: f32) {
        self.set_trauma((self.get_trauma() + amount).clamp(0.0, 1.0));
        self.set_impact_kick((self.get_impact_kick() + amount * 1.15).clamp(0.0, 1.0));
    }

    /// Triggers a full-viewport additive tint flash for major moments (crit, collapse, summit, ascension).
    ///
    /// # Arguments
    ///
    /// - `Color` - Flash tint color.
    /// - `f32` - Initial flash opacity in `[0.0, 1.0]`.
    pub fn trigger_flash(&mut self, color: Color, strength: f32) {
        self.set_flash_color(color);
        self.set_flash_alpha(strength.clamp(0.0, 0.85).max(self.get_flash_alpha()));
    }

    /// Computes the current screen-shake pixel offset `(dx, dy)` with punchy quadratic falloff.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Horizontal and vertical shake offset in logical pixels.
    pub fn shake_offset(&self) -> (f32, f32) {
        let t: f32 = self.get_trauma();
        if t <= 0.01 {
            return (0.0, 0.0);
        }
        let mag: f32 = t * t * 22.0;
        let c: f32 = self.get_clock();
        (
            (c * 67.0).sin() * mag + (c * 131.0).cos() * mag * 0.35,
            (c * 83.0).cos() * mag + (c * 149.0).sin() * mag * 0.35,
        )
    }

    /// Spawns a high-velocity comet spark burst and concentric shockwave rings at `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Horizontal center coordinate.
    /// - `f32` - Vertical center coordinate.
    /// - `usize` - Number of comet sparks to emit.
    /// - `Color` - Primary burst color.
    /// - `bool` - Whether to emit dual concentric shockwave rings.
    pub fn spawn_burst(&mut self, cx: f32, cy: f32, count: usize, color: Color, ring: bool) {
        for _ in 0..count {
            if self.get_particles().len() >= VFX_MAX_PARTICLES {
                let _: SparkParticle = self.get_mut_particles().swap_remove(0);
            }
            let ang: f32 = self.next_unit() * TAU;
            let spd: f32 = 120.0 + self.next_unit() * 390.0;
            let life: f32 = 0.38 + self.next_unit() * 0.54;
            let rad: f32 = 2.4 + self.next_unit() * 4.2;
            self.get_mut_particles().push(SparkParticle {
                x: cx,
                y: cy,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 52.0,
                age: 0.0,
                lifetime: life,
                radius: rad,
                color,
            });
        }
        if ring {
            if self.get_rings().len() + 2 >= VFX_MAX_RINGS {
                let _: ShockwaveRing = self.get_mut_rings().swap_remove(0);
            }
            self.get_mut_rings()
                .push(ShockwaveRing::new(cx, cy, 0.0, 0.54, 235.0, 3.8, color));
            self.get_mut_rings().push(ShockwaveRing::new(
                cx,
                cy,
                0.0,
                0.36,
                148.0,
                2.2,
                Color::rgba(255, 250, 230, 255),
            ));
        }
    }

    /// Spawns jagged high-voltage lightning bolts radiating outward from `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Origin horizontal coordinate.
    /// - `f32` - Origin vertical coordinate.
    /// - `usize` - Number of lightning branches to emit.
    /// - `f32` - Bolt reach radius in logical pixels.
    /// - `Color` - Lightning outer glow color.
    pub fn spawn_lightning(&mut self, cx: f32, cy: f32, count: usize, reach: f32, color: Color) {
        for idx in 0..count {
            if self.get_bolts().len() >= VFX_MAX_BOLTS {
                let _: LightningBolt = self.get_mut_bolts().remove(0);
            }
            let base_ang: f32 =
                (idx as f32 / count.max(1) as f32) * TAU + (self.next_unit() - 0.5) * 0.7;
            let segs: usize = 7;
            let mut pts: Vec<Point> = Vec::with_capacity(segs + 1);
            pts.push(Point::new(cx, cy));
            let dir_x: f32 = base_ang.cos();
            let dir_y: f32 = base_ang.sin();
            let perp_x: f32 = -dir_y;
            let perp_y: f32 = dir_x;
            for s in 1..=segs {
                let frac: f32 = s as f32 / segs as f32;
                let jitter: f32 = if s == segs {
                    0.0
                } else {
                    (self.next_unit() - 0.5) * 42.0
                };
                let px: f32 = cx + dir_x * (reach * frac) + perp_x * jitter;
                let py: f32 = cy + dir_y * (reach * frac) + perp_y * jitter;
                pts.push(Point::new(px, py));
            }
            let width: f32 = 2.4 + self.next_unit() * 1.6;
            let life: f32 = 0.24 + self.next_unit() * 0.14;
            self.get_mut_bolts().push(LightningBolt {
                points: pts,
                age: 0.0,
                lifetime: life,
                width,
                color,
            });
        }
    }

    /// Spawns a stream of glowing Essence crystal orbs homing toward the default desktop ledger anchor.
    ///
    /// # Arguments
    ///
    /// - `f32` - Origin horizontal coordinate.
    /// - `f32` - Origin vertical coordinate.
    /// - `usize` - Number of homing orbs to launch.
    /// - `Color` - Crystal orb color.
    pub fn spawn_homing_orbs(&mut self, sx: f32, sy: f32, count: usize, color: Color) {
        self.spawn_homing_orbs_to(Point::new(sx, sy), Point::new(128.0, 26.0), count, color);
    }

    /// Spawns a stream of glowing Essence crystal orbs curving along Bezier arcs into a safe-area-aware target coordinate.
    ///
    /// # Arguments
    ///
    /// - `Point` - Origin coordinate.
    /// - `Point` - Safe-area ledger target coordinate.
    /// - `usize` - Number of homing orbs to launch.
    /// - `Color` - Crystal orb color.
    pub fn spawn_homing_orbs_to(
        &mut self,
        origin: Point,
        target: Point,
        count: usize,
        color: Color,
    ) {
        let sx: f32 = origin.get_x();
        let sy: f32 = origin.get_y();
        let target_x: f32 = target.get_x();
        let target_y: f32 = target.get_y();
        for _ in 0..count {
            if self.get_orbs().len() >= VFX_MAX_COINS {
                let _: HomingOrb = self.get_mut_orbs().remove(0);
            }
            let spread_x: f32 = (self.next_unit() - 0.5) * 240.0;
            let spread_y: f32 = (self.next_unit() - 0.65) * 190.0;
            let ctrl_x: f32 = (sx + target_x) * 0.5 + spread_x;
            let ctrl_y: f32 = sy.min(target_y) + spread_y;
            let dur: f32 = 0.42 + self.next_unit() * 0.34;
            let rad: f32 = 3.5 + self.next_unit() * 2.8;
            let ex: f32 = target_x + (self.next_unit() - 0.5) * 34.0;
            let ey: f32 = target_y + (self.next_unit() - 0.5) * 8.0;
            self.get_mut_orbs().push(HomingOrb {
                start_x: sx,
                start_y: sy,
                ctrl_x,
                ctrl_y,
                end_x: ex,
                end_y: ey,
                age: 0.0,
                duration: dur,
                radius: rad,
                color,
            });
        }
    }

    /// Spawns a rising floating text feedback label with elastic pop-in at `(x, y)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Starting horizontal coordinate.
    /// - `f32` - Starting vertical coordinate.
    /// - `String` - Label text to render.
    /// - `f32` - Font size in logical points.
    /// - `Color` - Text foreground color.
    pub fn spawn_float(&mut self, x: f32, y: f32, text: String, font_size: f32, color: Color) {
        if self.get_floats().len() >= VFX_MAX_FLOATS {
            let _: FloatingLabel = self.get_mut_floats().remove(0);
        }
        let jitter_x: f32 = (self.next_unit() - 0.5) * 38.0;
        self.get_mut_floats().push(FloatingLabel {
            x: (x + jitter_x).max(8.0),
            y,
            vy: -78.0,
            age: 0.0,
            lifetime: 1.15,
            font_size,
            text,
            color,
        });
    }

    /// Advances all particles, shockwaves, lightning bolts, homing orbs, floating labels, flash, and shake.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    pub fn update(&mut self, dt: f32) {
        self.set_clock(self.get_clock() + dt);
        self.set_trauma((self.get_trauma() - dt * 2.15).max(0.0));
        self.set_flash_alpha((self.get_flash_alpha() - dt * 2.8).max(0.0));
        self.set_impact_kick((self.get_impact_kick() - dt * 6.5).max(0.0));
        self.set_ledger_pulse((self.get_ledger_pulse() - dt * 4.8).max(0.0));
        let particles: &mut Vec<SparkParticle> = self.get_mut_particles();
        let mut i: usize = 0;
        while i < particles.len() {
            let mut p: SparkParticle = particles[i];
            let next_age: f32 = p.get_age() + dt;
            if next_age >= p.get_lifetime() {
                let _: SparkParticle = particles.swap_remove(i);
                continue;
            }
            let drag: f32 = (1.0 - dt * 1.8).max(0.5);
            p.set_age(next_age);
            p.set_x(p.get_x() + p.get_vx() * dt);
            p.set_y(p.get_y() + p.get_vy() * dt);
            p.set_vx(p.get_vx() * drag);
            p.set_vy(p.get_vy() * drag + 380.0 * dt);
            particles[i] = p;
            i += 1;
        }
        let rings: &mut Vec<ShockwaveRing> = self.get_mut_rings();
        let mut r: usize = 0;
        while r < rings.len() {
            let mut ring: ShockwaveRing = rings[r];
            let next_age: f32 = ring.get_age() + dt;
            if next_age >= ring.get_lifetime() {
                let _: ShockwaveRing = rings.swap_remove(r);
                continue;
            }
            ring.set_age(next_age);
            rings[r] = ring;
            r += 1;
        }
        let bolts: &mut Vec<LightningBolt> = self.get_mut_bolts();
        let mut b: usize = 0;
        while b < bolts.len() {
            let next_age: f32 = bolts[b].get_age() + dt;
            if next_age >= bolts[b].get_lifetime() {
                let _: LightningBolt = bolts.swap_remove(b);
                continue;
            }
            bolts[b].set_age(next_age);
            b += 1;
        }
        let mut arrived: u32 = 0;
        {
            let orbs: &mut Vec<HomingOrb> = self.get_mut_orbs();
            let mut o: usize = 0;
            while o < orbs.len() {
                let mut orb: HomingOrb = orbs[o];
                let next_age: f32 = orb.get_age() + dt;
                if next_age >= orb.get_duration() {
                    let _: HomingOrb = orbs.swap_remove(o);
                    arrived = arrived.saturating_add(1);
                    continue;
                }
                orb.set_age(next_age);
                orbs[o] = orb;
                o += 1;
            }
        }
        if arrived > 0 {
            self.set_ledger_pulse((self.get_ledger_pulse() + 0.35 * arrived as f32).min(1.0));
        }
        let floats: &mut Vec<FloatingLabel> = self.get_mut_floats();
        let mut f: usize = 0;
        while f < floats.len() {
            let next_age: f32 = floats[f].get_age() + dt;
            if next_age >= floats[f].get_lifetime() {
                let _: FloatingLabel = floats.swap_remove(f);
                continue;
            }
            let vy: f32 = floats[f].get_vy();
            let next_y: f32 = floats[f].get_y() + vy * dt * (1.0 - next_age * 0.45).max(0.2);
            floats[f].set_age(next_age);
            floats[f].set_y(next_y);
            f += 1;
        }
    }

    /// Renders full-screen impact flash, shockwave rings, lightning arcs, velocity-streaked comet sparks, homing crystal orbs, and drop-shadowed floating labels.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    pub fn render(&self, ctx: &mut GameRenderContext<'_>) {
        let vp: Size = ctx.viewport_size();
        for ring in self.get_rings() {
            let t: f32 = (ring.get_age() / ring.get_lifetime()).clamp(0.0, 1.0);
            let ease: f32 = 1.0 - (1.0 - t).powi(3);
            let rad: f32 = 24.0 + ease * ring.get_max_radius();
            let alpha: u8 = ((1.0 - t) * 215.0).clamp(0.0, 255.0) as u8;
            let base: Color = ring.get_color();
            let col: Color = Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha);
            let stroke_w: f32 = (ring.get_thickness() * (1.0 - t * 0.65)).max(1.0);
            let segs: usize = 36;
            for s in 0..segs {
                let a0: f32 = (s as f32 / segs as f32) * TAU;
                let a1: f32 = ((s + 1) as f32 / segs as f32) * TAU;
                ctx.draw_line(
                    Point::new(ring.get_x() + a0.cos() * rad, ring.get_y() + a0.sin() * rad),
                    Point::new(ring.get_x() + a1.cos() * rad, ring.get_y() + a1.sin() * rad),
                    stroke_w,
                    col,
                );
            }
        }
        for bolt in self.get_bolts() {
            let t: f32 = (bolt.get_age() / bolt.get_lifetime()).clamp(0.0, 1.0);
            let alpha_outer: u8 = ((1.0 - t) * 190.0) as u8;
            let alpha_core: u8 = ((1.0 - t * t) * 255.0) as u8;
            let base: Color = bolt.get_color();
            let outer_col: Color = Color::rgba(
                base.get_red(),
                base.get_green(),
                base.get_blue(),
                alpha_outer,
            );
            let core_col: Color = Color::rgba(255, 252, 240, alpha_core);
            let pts: &Vec<Point> = bolt.get_points();
            for w_idx in 1..pts.len() {
                ctx.draw_line(
                    pts[w_idx - 1],
                    pts[w_idx],
                    bolt.get_width() * 2.5,
                    outer_col,
                );
                ctx.draw_line(pts[w_idx - 1], pts[w_idx], bolt.get_width(), core_col);
            }
        }
        for p in self.get_particles() {
            let t: f32 = (p.get_age() / p.get_lifetime()).clamp(0.0, 1.0);
            let alpha: u8 = ((1.0 - t) * 250.0).clamp(0.0, 255.0) as u8;
            let rad: f32 = (p.get_radius() * (1.0 - t * 0.55)).max(1.0);
            let base: Color = p.get_color();
            let tail_x: f32 = p.get_x() - p.get_vx() * 0.032;
            let tail_y: f32 = p.get_y() - p.get_vy() * 0.032;
            ctx.draw_line(
                Point::new(tail_x, tail_y),
                Point::new(p.get_x(), p.get_y()),
                rad * 1.35,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha / 2),
            );
            ctx.fill_circle(
                Point::new(p.get_x(), p.get_y()),
                rad,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha),
            );
            ctx.fill_circle(
                Point::new(p.get_x(), p.get_y()),
                (rad * 0.45).max(0.8),
                Color::rgba(255, 252, 238, alpha),
            );
        }
        for orb in self.get_orbs() {
            let t: f32 = (orb.get_age() / orb.get_duration()).clamp(0.0, 1.0);
            let u: f32 = t * t * (3.0 - 2.0 * t);
            let inv: f32 = 1.0 - u;
            let ox: f32 = inv * inv * orb.get_start_x()
                + 2.0 * inv * u * orb.get_ctrl_x()
                + u * u * orb.get_end_x();
            let oy: f32 = inv * inv * orb.get_start_y()
                + 2.0 * inv * u * orb.get_ctrl_y()
                + u * u * orb.get_end_y();
            let u_prev: f32 = (u - 0.08).max(0.0);
            let inv_p: f32 = 1.0 - u_prev;
            let px: f32 = inv_p * inv_p * orb.get_start_x()
                + 2.0 * inv_p * u_prev * orb.get_ctrl_x()
                + u_prev * u_prev * orb.get_end_x();
            let py: f32 = inv_p * inv_p * orb.get_start_y()
                + 2.0 * inv_p * u_prev * orb.get_ctrl_y()
                + u_prev * u_prev * orb.get_end_y();
            let base: Color = orb.get_color();
            ctx.draw_line(
                Point::new(px, py),
                Point::new(ox, oy),
                orb.get_radius() * 1.4,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), 145),
            );
            ctx.fill_circle(
                Point::new(ox, oy),
                orb.get_radius() * 1.9,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), 68),
            );
            ctx.fill_circle(
                Point::new(ox, oy),
                orb.get_radius(),
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), 248),
            );
            ctx.fill_circle(
                Point::new(ox, oy),
                orb.get_radius() * 0.48,
                Color::rgba(255, 255, 245, 250),
            );
        }
        for fl in self.get_floats() {
            let t: f32 = (fl.get_age() / fl.get_lifetime()).clamp(0.0, 1.0);
            let pop: f32 = if t < 0.14 {
                0.72 + (t / 0.14) * 0.46
            } else if t < 0.28 {
                1.18 - ((t - 0.14) / 0.14) * 0.18
            } else {
                1.0
            };
            let fsz: f32 = fl.get_font_size() * pop;
            let alpha: u8 = ((1.0 - t * t) * 255.0).clamp(0.0, 255.0) as u8;
            let base: Color = fl.get_color();
            ctx.draw_text(
                Point::new(fl.get_x() + 1.5, fl.get_y() + 1.8),
                fl.get_text().clone(),
                fsz,
                Color::rgba(4, 6, 12, (alpha as u16 * 3 / 4) as u8),
            );
            ctx.draw_text(
                Point::new(fl.get_x(), fl.get_y()),
                fl.get_text().clone(),
                fsz,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha),
            );
        }
        if self.get_flash_alpha() > 0.01 {
            let fc: Color = self.get_flash_color();
            let fa: u8 = (self.get_flash_alpha() * 135.0).clamp(0.0, 165.0) as u8;
            ctx.fill_rect(
                Rect::new(0.0, 0.0, vp.get_width(), vp.get_height()),
                Color::rgba(fc.get_red(), fc.get_green(), fc.get_blue(), fa),
            );
        }
    }
}
