use super::*;

/// Inherent implementation of [`VfxEngine`].
impl VfxEngine {
    /// Creates an empty high-impact VFX engine with preallocated zero-alloc steady-state pools.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized VFX engine.
    pub fn create() -> Self {
        Self {
            particles: Vec::with_capacity(VFX_MAX_PARTICLES),
            rings: Vec::with_capacity(VFX_MAX_RINGS),
            bolts: Vec::with_capacity(VFX_MAX_BOLTS),
            dust: Vec::with_capacity(VFX_MAX_DUST),
            pebbles: Vec::with_capacity(VFX_MAX_PEBBLES),
            speed_lines: Vec::with_capacity(VFX_MAX_SPEED_LINES),
            orbs: Vec::with_capacity(VFX_MAX_COINS),
            floats: Vec::with_capacity(VFX_MAX_FLOATS),
            trauma: 0.0,
            shake_enabled: true,
            quality_scale: 1.0,
            camera_zoom_impulse: 0.0,
            flash_alpha: 0.0,
            flash_color: Color::rgba(255, 224, 120, 255),
            impact_kick: 0.0,
            ledger_pulse: 0.0,
            clock: 0.0,
            seed: VFX_INIT_SEED,
            banner_timer: 0.0,
            banner_duration: 1.0,
            banner_x: 0.0,
            banner_color: Color::rgba(255, 224, 112, 255),
            banner_title: String::with_capacity(64),
            banner_subtitle: String::with_capacity(96),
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

    /// Scales a requested particle count by the active graphics quality tier while keeping at least 1.
    ///
    /// # Arguments
    ///
    /// - `usize` - Base requested particle count.
    ///
    /// # Returns
    ///
    /// - `usize` - Quality-adjusted particle count.
    fn scaled_count(&self, base: usize) -> usize {
        if base == 0 {
            return 0;
        }
        ((base as f32) * self.get_quality_scale().clamp(0.25, 1.0))
            .round()
            .max(1.0) as usize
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

    /// Applies a dynamic camera zoom punch (positive zooms in on crits/surge, negative pulls wide on summits).
    ///
    /// # Arguments
    ///
    /// - `f32` - Zoom impulse delta.
    pub fn add_zoom_impulse(&mut self, delta: f32) {
        let next: f32 = (self.get_camera_zoom_impulse() + delta).clamp(-0.12, 0.16);
        self.set_camera_zoom_impulse(next);
    }

    /// Triggers a full-viewport additive tint flash for major moments.
    ///
    /// # Arguments
    ///
    /// - `Color` - Flash tint color.
    /// - `f32` - Initial flash opacity in `[0.0, 1.0]`.
    pub fn trigger_flash(&mut self, color: Color, strength: f32) {
        self.set_flash_color(color);
        self.set_flash_alpha(strength.clamp(0.0, 0.85).max(self.get_flash_alpha()));
    }

    /// Triggers a monumental celebratory milestone crest banner and piercing heavenly light column.
    ///
    /// # Arguments
    ///
    /// - `String` - Primary celebration title.
    /// - `String` - Secondary celebration subtitle.
    /// - `Color` - Zone or ascension light-column accent color.
    /// - `f32` - Horizontal center coordinate of the vertical light column.
    /// - `f32` - Banner and column duration in seconds.
    pub fn trigger_celebration(
        &mut self,
        title: String,
        subtitle: String,
        color: Color,
        column_x: f32,
        duration: f32,
    ) {
        let safe_dur: f32 = duration.max(0.4);
        self.set_banner_title(title);
        self.set_banner_subtitle(subtitle);
        self.set_banner_color(color);
        self.set_banner_x(column_x);
        self.set_banner_duration(safe_dur);
        self.set_banner_timer(safe_dur);
    }

    /// Returns whether a monumental celebration banner and light column are currently animating.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while the celebration banner timer is active.
    pub fn has_active_celebration(&self) -> bool {
        self.get_banner_timer() > 0.01 && !self.get_banner_title().is_empty()
    }

    /// Emits triple harmonic concentric golden astrolabe pulse rings on `PerfectStride`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Ring center horizontal coordinate.
    /// - `f32` - Ring center vertical coordinate.
    /// - `Color` - Primary harmonic ring accent color.
    pub fn spawn_harmonic_pulse(&mut self, cx: f32, cy: f32, color: Color) {
        while self.get_rings().len() + 3 > VFX_MAX_RINGS {
            let _: ShockwaveRing = self.get_mut_rings().swap_remove(0);
        }
        self.get_mut_rings()
            .push(ShockwaveRing::new(cx, cy, 0.0, 0.50, 152.0, 2.4, color));
        self.get_mut_rings().push(ShockwaveRing::new(
            cx,
            cy,
            0.0,
            0.38,
            108.0,
            1.8,
            Color::rgba(255, 248, 206, 255),
        ));
        self.get_mut_rings().push(ShockwaveRing::new(
            cx,
            cy,
            0.0,
            0.28,
            72.0,
            1.4,
            Color::rgba(148, 232, 255, 255),
        ));
    }

    /// Emits directional friction sparks spraying backward along the mountain ramp from the boulder contact point.
    ///
    /// # Arguments
    ///
    /// - `f32` - Contact horizontal coordinate.
    /// - `f32` - Contact vertical coordinate.
    /// - `usize` - Base spark count to spawn.
    /// - `f32` - Slope incline angle in radians.
    /// - `Color` - Spark accent color.
    pub fn spawn_friction_sparks(
        &mut self,
        cx: f32,
        cy: f32,
        count: usize,
        slope_rad: f32,
        color: Color,
    ) {
        let actual: usize = self.scaled_count(count);
        let base_ang: f32 = TAU * 0.5 - slope_rad;
        for _ in 0..actual {
            if self.get_particles().len() >= VFX_MAX_PARTICLES {
                let _: SparkParticle = self.get_mut_particles().swap_remove(0);
            }
            let spread: f32 = (self.next_unit() - 0.5) * 0.68;
            let ang: f32 = base_ang + spread;
            let spd: f32 = 120.0 + self.next_unit() * 200.0;
            let life: f32 = 0.22 + self.next_unit() * 0.28;
            let rad: f32 = 1.2 + self.next_unit() * 1.4;
            let px: f32 = cx + (self.next_unit() - 0.5) * 10.0;
            let py: f32 = cy + (self.next_unit() - 0.5) * 6.0;
            self.get_mut_particles().push(SparkParticle {
                x: px,
                y: py,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 36.0,
                age: 0.0,
                lifetime: life,
                radius: rad,
                color,
            });
        }
    }

    /// Computes the current screen-shake pixel offset `(dx, dy)` respecting player camera-shake toggle.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Horizontal and vertical shake offset in logical pixels.
    pub fn shake_offset(&self) -> (f32, f32) {
        if !self.get_shake_enabled() {
            return (0.0, 0.0);
        }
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

    /// Spawns a high-velocity comet spark burst and optional concentric shockwave rings at `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Horizontal center coordinate.
    /// - `f32` - Vertical center coordinate.
    /// - `usize` - Number of comet sparks to emit.
    /// - `Color` - Primary burst color.
    /// - `bool` - Whether to emit dual concentric shockwave rings.
    pub fn spawn_burst(&mut self, cx: f32, cy: f32, count: usize, color: Color, ring: bool) {
        let actual: usize = self.scaled_count(count);
        for _ in 0..actual {
            if self.get_particles().len() >= VFX_MAX_PARTICLES {
                let _: SparkParticle = self.get_mut_particles().swap_remove(0);
            }
            let ang: f32 = self.next_unit() * TAU;
            let spd: f32 = 105.0 + self.next_unit() * 275.0;
            let life: f32 = 0.30 + self.next_unit() * 0.42;
            let rad: f32 = 1.4 + self.next_unit() * 1.9;
            self.get_mut_particles().push(SparkParticle {
                x: cx,
                y: cy,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 46.0,
                age: 0.0,
                lifetime: life,
                radius: rad,
                color,
            });
        }
        if ring {
            while self.get_rings().len() + 2 > VFX_MAX_RINGS {
                let _: ShockwaveRing = self.get_mut_rings().swap_remove(0);
            }
            self.get_mut_rings()
                .push(ShockwaveRing::new(cx, cy, 0.0, 0.46, 148.0, 2.6, color));
            self.get_mut_rings().push(ShockwaveRing::new(
                cx,
                cy,
                0.0,
                0.32,
                96.0,
                1.6,
                Color::rgba(255, 250, 230, 255),
            ));
        }
    }

    /// Spawns expanding dust plumes and tumbling pebbles kicked off the mountain ramp.
    ///
    /// # Arguments
    ///
    /// - `f32` - Contact horizontal coordinate.
    /// - `f32` - Contact vertical coordinate.
    /// - `usize` - Number of dust/pebble units to emit.
    /// - `Color` - Zone-tinted dust and stone color.
    pub fn spawn_slope_debris(&mut self, cx: f32, cy: f32, count: usize, color: Color) {
        let actual: usize = self.scaled_count(count);
        for _ in 0..actual {
            if self.get_dust().len() >= VFX_MAX_DUST {
                let _: DustPlume = self.get_mut_dust().swap_remove(0);
            }
            let dx: f32 = cx + (self.next_unit() - 0.5) * 26.0;
            let dy: f32 = cy + (self.next_unit() - 0.5) * 14.0;
            let vx: f32 = -45.0 - self.next_unit() * 95.0;
            let vy: f32 = -16.0 - self.next_unit() * 42.0;
            let rad: f32 = 7.0 + self.next_unit() * 11.0;
            let life: f32 = 0.55 + self.next_unit() * 0.45;
            self.get_mut_dust().push(DustPlume {
                x: dx,
                y: dy,
                vx,
                vy,
                age: 0.0,
                lifetime: life,
                radius: rad,
                color,
            });
            if self.get_pebbles().len() >= VFX_MAX_PEBBLES {
                let _: PebbleDebris = self.get_mut_pebbles().swap_remove(0);
            }
            let px: f32 = cx + (self.next_unit() - 0.5) * 20.0;
            let pvx: f32 = -90.0 - self.next_unit() * 170.0;
            let pvy: f32 = -65.0 - self.next_unit() * 125.0;
            let ang: f32 = self.next_unit() * TAU;
            let spin: f32 = (self.next_unit() - 0.5) * 14.0;
            let sz: f32 = 2.6 + self.next_unit() * 3.8;
            let plife: f32 = 0.48 + self.next_unit() * 0.46;
            self.get_mut_pebbles().push(PebbleDebris {
                x: px,
                y: cy,
                vx: pvx,
                vy: pvy,
                angle: ang,
                spin,
                age: 0.0,
                lifetime: plife,
                size: sz,
                color,
            });
        }
    }

    /// Spawns high-velocity diagonal speed lines across a target arena rectangle during Surge or Flow.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Arena bounds rectangle.
    /// - `usize` - Number of speed lines to emit.
    /// - `Color` - Streak color.
    pub fn spawn_speed_lines(&mut self, arena: Rect, count: usize, color: Color) {
        let actual: usize = self.scaled_count(count);
        for _ in 0..actual {
            if self.get_speed_lines().len() >= VFX_MAX_SPEED_LINES {
                let _: SpeedLine = self.get_mut_speed_lines().swap_remove(0);
            }
            let sx: f32 = arena.get_x() + self.next_unit() * arena.get_width();
            let sy: f32 = arena.get_y() + self.next_unit() * arena.get_height();
            let len: f32 = 55.0 + self.next_unit() * 85.0;
            let life: f32 = 0.16 + self.next_unit() * 0.14;
            self.get_mut_speed_lines().push(SpeedLine {
                x: sx,
                y: sy,
                dx: -len * 0.85,
                dy: len * 0.48,
                age: 0.0,
                lifetime: life,
                color,
            });
        }
    }

    /// Spawns zero-alloc jagged high-voltage lightning bolts radiating outward from `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Origin horizontal coordinate.
    /// - `f32` - Origin vertical coordinate.
    /// - `usize` - Number of lightning branches to emit.
    /// - `f32` - Bolt reach radius in logical pixels.
    /// - `Color` - Lightning outer glow color.
    pub fn spawn_lightning(&mut self, cx: f32, cy: f32, count: usize, reach: f32, color: Color) {
        let actual: usize = self.scaled_count(count);
        for idx in 0..actual {
            if self.get_bolts().len() >= VFX_MAX_BOLTS {
                let _: LightningBolt = self.get_mut_bolts().swap_remove(0);
            }
            let base_ang: f32 =
                (idx as f32 / actual.max(1) as f32) * TAU + (self.next_unit() - 0.5) * 0.7;
            let mut pts: [Point; VFX_BOLT_POINTS] = [Point::new(cx, cy); VFX_BOLT_POINTS];
            let dir_x: f32 = base_ang.cos();
            let dir_y: f32 = base_ang.sin();
            let perp_x: f32 = -dir_y;
            let perp_y: f32 = dir_x;
            let segs: usize = VFX_BOLT_POINTS - 1;
            for (s, slot) in pts.iter_mut().enumerate().skip(1) {
                let frac: f32 = s as f32 / segs as f32;
                let jitter: f32 = if s == segs {
                    0.0
                } else {
                    (self.next_unit() - 0.5) * 42.0
                };
                *slot = Point::new(
                    cx + dir_x * (reach * frac) + perp_x * jitter,
                    cy + dir_y * (reach * frac) + perp_y * jitter,
                );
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
        let actual: usize = self.scaled_count(count);
        for _ in 0..actual {
            if self.get_orbs().len() >= VFX_MAX_COINS {
                let _: HomingOrb = self.get_mut_orbs().swap_remove(0);
            }
            let spread_x: f32 = (self.next_unit() - 0.5) * 32.0;
            let spread_y: f32 = (self.next_unit() - 0.5) * 14.0;
            let ctrl_x: f32 = sx * 0.52 + target_x * 0.48 + spread_x;
            let ctrl_y: f32 = target_y + 10.0 + spread_y;
            let dur: f32 = 0.38 + self.next_unit() * 0.28;
            let rad: f32 = 2.0 + self.next_unit() * 1.1;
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
            let _: FloatingLabel = self.get_mut_floats().swap_remove(0);
        }
        let jitter_x: f32 = (self.next_unit() - 0.5) * 34.0;
        let mut target_x: f32 = (x + jitter_x).max(8.0);
        let mut target_y: f32 = y;
        for step in 0..5_usize {
            let mut collides: bool = false;
            for existing in self.get_floats() {
                if (existing.get_x() - target_x).abs() < 86.0
                    && (existing.get_y() - target_y).abs() < 22.0
                {
                    collides = true;
                    break;
                }
            }
            if !collides {
                break;
            }
            target_y = (target_y - 24.0).max(16.0);
            let dir: f32 = if step % 2 == 0 { 18.0 } else { -18.0 };
            target_x = (target_x + dir).max(8.0);
        }
        self.get_mut_floats().push(FloatingLabel {
            x: target_x,
            y: target_y,
            vy: -68.0,
            age: 0.0,
            lifetime: 1.05,
            font_size,
            text,
            color,
        });
    }

    /// Advances all pooled VFX entities with zero steady-state heap allocations.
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
        if self.get_banner_timer() > 0.0 {
            self.set_banner_timer((self.get_banner_timer() - dt).max(0.0));
        }
        let zoom_damp: f32 = (1.0 - dt * 6.0).max(0.0);
        self.set_camera_zoom_impulse(self.get_camera_zoom_impulse() * zoom_damp);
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
        let dust: &mut Vec<DustPlume> = self.get_mut_dust();
        let mut d: usize = 0;
        while d < dust.len() {
            let mut dm: DustPlume = dust[d];
            let next_age: f32 = dm.get_age() + dt;
            if next_age >= dm.get_lifetime() {
                let _: DustPlume = dust.swap_remove(d);
                continue;
            }
            dm.set_age(next_age);
            dm.set_x(dm.get_x() + dm.get_vx() * dt);
            dm.set_y(dm.get_y() + dm.get_vy() * dt);
            dm.set_vx(dm.get_vx() * (1.0 - dt * 2.4).max(0.4));
            dust[d] = dm;
            d += 1;
        }
        let pebbles: &mut Vec<PebbleDebris> = self.get_mut_pebbles();
        let mut pb: usize = 0;
        while pb < pebbles.len() {
            let mut rock: PebbleDebris = pebbles[pb];
            let next_age: f32 = rock.get_age() + dt;
            if next_age >= rock.get_lifetime() {
                let _: PebbleDebris = pebbles.swap_remove(pb);
                continue;
            }
            rock.set_age(next_age);
            rock.set_x(rock.get_x() + rock.get_vx() * dt);
            rock.set_y(rock.get_y() + rock.get_vy() * dt);
            rock.set_vy(rock.get_vy() + 520.0 * dt);
            rock.set_angle(rock.get_angle() + rock.get_spin() * dt);
            pebbles[pb] = rock;
            pb += 1;
        }
        let speed_lines: &mut Vec<SpeedLine> = self.get_mut_speed_lines();
        let mut sl: usize = 0;
        while sl < speed_lines.len() {
            let mut line: SpeedLine = speed_lines[sl];
            let next_age: f32 = line.get_age() + dt;
            if next_age >= line.get_lifetime() {
                let _: SpeedLine = speed_lines.swap_remove(sl);
                continue;
            }
            line.set_age(next_age);
            line.set_x(line.get_x() + line.get_dx() * dt * 5.2);
            line.set_y(line.get_y() + line.get_dy() * dt * 5.2);
            speed_lines[sl] = line;
            sl += 1;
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
            let mut bolt: LightningBolt = bolts[b];
            let next_age: f32 = bolt.get_age() + dt;
            if next_age >= bolt.get_lifetime() {
                let _: LightningBolt = bolts.swap_remove(b);
                continue;
            }
            bolt.set_age(next_age);
            bolts[b] = bolt;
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

    /// Analytically clips a 2D line segment `(p0, p1)` against `bounds` using Liang-Barsky clipping so stage VFX never bleed into HUD chrome.
    ///
    /// # Arguments
    ///
    /// - `Point` - Segment start coordinate.
    /// - `Point` - Segment end coordinate.
    /// - `Rect` - Stage clipping rectangle.
    ///
    /// # Returns
    ///
    /// - `Option<(Point, Point)>` - Clipped visible segment endpoints, or `None` when completely outside.
    fn clip_line_to_rect(p0: Point, p1: Point, bounds: Rect) -> Option<(Point, Point)> {
        let x0: f32 = p0.get_x();
        let y0: f32 = p0.get_y();
        let dx: f32 = p1.get_x() - x0;
        let dy: f32 = p1.get_y() - y0;
        let min_x: f32 = bounds.get_x();
        let max_x: f32 = bounds.right();
        let min_y: f32 = bounds.get_y();
        let max_y: f32 = bounds.bottom();
        let mut t0: f32 = 0.0;
        let mut t1: f32 = 1.0;
        let edges: [(f32, f32); 4] = [
            (-dx, x0 - min_x),
            (dx, max_x - x0),
            (-dy, y0 - min_y),
            (dy, max_y - y0),
        ];
        for (p, q) in edges {
            if p.abs() < 1e-6 {
                if q < 0.0 {
                    return None;
                }
            } else {
                let r: f32 = q / p;
                if p < 0.0 {
                    if r > t1 {
                        return None;
                    }
                    if r > t0 {
                        t0 = r;
                    }
                } else {
                    if r < t0 {
                        return None;
                    }
                    if r < t1 {
                        t1 = r;
                    }
                }
            }
        }
        Some((
            Point::new(x0 + t0 * dx, y0 + t0 * dy),
            Point::new(x0 + t1 * dx, y0 + t1 * dy),
        ))
    }

    /// Tests whether a circle centered at `(x, y)` with radius `r` lies cleanly inside `bounds`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Circle center X coordinate.
    /// - `f32` - Circle center Y coordinate.
    /// - `f32` - Circle radius.
    /// - `Rect` - Stage clipping rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the circle fits inside `bounds`.
    fn circle_in_rect(x: f32, y: f32, r: f32, bounds: Rect) -> bool {
        x - r >= bounds.get_x()
            && x + r <= bounds.right()
            && y - r >= bounds.get_y()
            && y + r <= bounds.bottom()
    }

    /// Renders stage-bounded VFX (dust plumes, pebbles, speed lines, 64-segment shockwaves, lightning arcs, refined sparks, and floating labels) strictly clipped inside `bounds`.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `Rect` - Inner playable stage clipping rectangle.
    pub fn render_stage(&self, ctx: &mut GameRenderContext<'_>, bounds: Rect) {
        if bounds.get_width() <= 4.0 || bounds.get_height() <= 4.0 {
            return;
        }
        let max_stage_ring: f32 = bounds.get_width().min(bounds.get_height()) * 0.44;
        for dm in self.get_dust() {
            let t: f32 = (dm.get_age() / dm.get_lifetime()).clamp(0.0, 1.0);
            let rad: f32 = dm.get_radius() * (1.0 + t * 1.65);
            if !Self::circle_in_rect(dm.get_x(), dm.get_y(), rad, bounds) {
                continue;
            }
            let alpha: u8 = ((1.0 - t) * (1.0 - t) * 96.0).clamp(0.0, 255.0) as u8;
            let base: Color = dm.get_color();
            ctx.fill_circle(
                Point::new(dm.get_x(), dm.get_y()),
                rad,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha),
            );
        }
        for rock in self.get_pebbles() {
            let sz: f32 = rock.get_size();
            if !Self::circle_in_rect(rock.get_x(), rock.get_y(), sz, bounds) {
                continue;
            }
            let t: f32 = (rock.get_age() / rock.get_lifetime()).clamp(0.0, 1.0);
            let alpha: u8 = ((1.0 - t) * 235.0).clamp(0.0, 255.0) as u8;
            let base: Color = rock.get_color();
            let col: Color = Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha);
            let (sa, ca): (f32, f32) = rock.get_angle().sin_cos();
            let p0: Point = Point::new(rock.get_x() + ca * sz, rock.get_y() + sa * sz);
            let p1: Point = Point::new(rock.get_x() - sa * sz * 0.8, rock.get_y() + ca * sz * 0.8);
            let p2: Point = Point::new(rock.get_x() - ca * sz * 0.9, rock.get_y() - sa * sz * 0.9);
            ctx.fill_triangle(p0, p1, p2, col);
        }
        for line in self.get_speed_lines() {
            let p0: Point = Point::new(line.get_x(), line.get_y());
            let p1: Point = Point::new(line.get_x() + line.get_dx(), line.get_y() + line.get_dy());
            let Some((c0, c1)) = Self::clip_line_to_rect(p0, p1, bounds) else {
                continue;
            };
            let t: f32 = (line.get_age() / line.get_lifetime()).clamp(0.0, 1.0);
            let alpha: u8 = ((1.0 - t) * 92.0).clamp(0.0, 255.0) as u8;
            let base: Color = line.get_color();
            ctx.draw_line(
                c0,
                c1,
                1.1,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha),
            );
        }
        for ring in self.get_rings() {
            let t: f32 = (ring.get_age() / ring.get_lifetime()).clamp(0.0, 1.0);
            let ease: f32 = 1.0 - (1.0 - t).powi(3);
            let eff_max: f32 = ring.get_max_radius().min(max_stage_ring);
            let rad: f32 = 22.0 + ease * eff_max;
            let alpha: u8 = ((1.0 - t) * 195.0).clamp(0.0, 255.0) as u8;
            let base: Color = ring.get_color();
            let col: Color = Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha);
            let stroke_w: f32 = (ring.get_thickness() * (1.0 - t * 0.62)).max(0.9);
            let segs: usize = 64;
            for s in 0..segs {
                let a0: f32 = (s as f32 / segs as f32) * TAU;
                let a1: f32 = ((s + 1) as f32 / segs as f32) * TAU;
                let p0: Point =
                    Point::new(ring.get_x() + a0.cos() * rad, ring.get_y() + a0.sin() * rad);
                let p1: Point =
                    Point::new(ring.get_x() + a1.cos() * rad, ring.get_y() + a1.sin() * rad);
                if let Some((c0, c1)) = Self::clip_line_to_rect(p0, p1, bounds) {
                    ctx.draw_line(c0, c1, stroke_w, col);
                }
            }
        }
        for bolt in self.get_bolts() {
            let t: f32 = (bolt.get_age() / bolt.get_lifetime()).clamp(0.0, 1.0);
            let alpha_outer: u8 = ((1.0 - t) * 165.0) as u8;
            let alpha_core: u8 = ((1.0 - t * t) * 245.0) as u8;
            let base: Color = bolt.get_color();
            let outer_col: Color = Color::rgba(
                base.get_red(),
                base.get_green(),
                base.get_blue(),
                alpha_outer,
            );
            let core_col: Color = Color::rgba(255, 252, 240, alpha_core);
            let pts: [Point; VFX_BOLT_POINTS] = bolt.get_points();
            let seg_den: f32 = (VFX_BOLT_POINTS - 1).max(1) as f32;
            for w_idx in 1..VFX_BOLT_POINTS {
                let Some((c0, c1)) = Self::clip_line_to_rect(pts[w_idx - 1], pts[w_idx], bounds)
                else {
                    continue;
                };
                let taper: f32 = 1.0 - ((w_idx - 1) as f32 / seg_den) * 0.72;
                let seg_w: f32 = (bolt.get_width() * taper * 0.85).max(0.7);
                ctx.draw_line(c0, c1, seg_w * 2.1, outer_col);
                ctx.draw_line(c0, c1, seg_w, core_col);
            }
        }
        for p in self.get_particles() {
            let t: f32 = (p.get_age() / p.get_lifetime()).clamp(0.0, 1.0);
            let alpha: u8 = ((1.0 - t) * 242.0).clamp(0.0, 255.0) as u8;
            let rad: f32 = (p.get_radius() * (1.0 - t * 0.55)).max(0.8);
            let base: Color = p.get_color();
            let head: Point = Point::new(p.get_x(), p.get_y());
            let tail: Point = Point::new(
                p.get_x() - p.get_vx() * 0.016,
                p.get_y() - p.get_vy() * 0.016,
            );
            if let Some((c0, c1)) = Self::clip_line_to_rect(tail, head, bounds) {
                ctx.draw_line(
                    c0,
                    c1,
                    (rad * 0.78).max(0.8),
                    Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha / 2),
                );
            }
            if Self::circle_in_rect(p.get_x(), p.get_y(), rad, bounds) {
                ctx.fill_circle(
                    head,
                    rad,
                    Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha),
                );
                ctx.fill_circle(
                    head,
                    (rad * 0.48).max(0.6),
                    Color::rgba(255, 252, 238, alpha),
                );
            }
        }
        for fl in self.get_floats() {
            let t: f32 = (fl.get_age() / fl.get_lifetime()).clamp(0.0, 1.0);
            let pop: f32 = if t < 0.14 {
                0.76 + (t / 0.14) * 0.38
            } else if t < 0.28 {
                1.14 - ((t - 0.14) / 0.14) * 0.14
            } else {
                1.0
            };
            let fsz: f32 = fl.get_font_size() * pop;
            let fx: f32 = fl.get_x().clamp(
                bounds.get_x() + 8.0,
                (bounds.right() - 78.0).max(bounds.get_x() + 8.0),
            );
            let fy: f32 = fl.get_y();
            if fy < bounds.get_y() + 4.0 || fy + fsz > bounds.bottom() - 4.0 {
                continue;
            }
            let alpha: u8 = ((1.0 - t * t) * 255.0).clamp(0.0, 255.0) as u8;
            let base: Color = fl.get_color();
            ctx.draw_text_str(
                Point::new(fx + 1.5, fy + 1.8),
                fl.get_text(),
                fsz,
                Color::rgba(4, 6, 12, (alpha as u16 * 3 / 4) as u8),
            );
            ctx.draw_text_str(
                Point::new(fx, fy),
                fl.get_text(),
                fsz,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), alpha),
            );
        }
    }

    /// Renders full-viewport overlay VFX (delicate stardust homing orbs, subtle impact flash, and monumental celebration crest banners) above HUD panels.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    pub fn render_overlay(&self, ctx: &mut GameRenderContext<'_>) {
        let vp: Size = ctx.viewport_size();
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
            let u_prev: f32 = (u - 0.055).max(0.0);
            let inv_p: f32 = 1.0 - u_prev;
            let px: f32 = inv_p * inv_p * orb.get_start_x()
                + 2.0 * inv_p * u_prev * orb.get_ctrl_x()
                + u_prev * u_prev * orb.get_end_x();
            let py: f32 = inv_p * inv_p * orb.get_start_y()
                + 2.0 * inv_p * u_prev * orb.get_ctrl_y()
                + u_prev * u_prev * orb.get_end_y();
            let base: Color = orb.get_color();
            let r: f32 = orb.get_radius().min(3.0);
            ctx.draw_line(
                Point::new(px, py),
                Point::new(ox, oy),
                1.5,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), 92),
            );
            ctx.fill_circle(
                Point::new(ox, oy),
                r * 1.45,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), 48),
            );
            ctx.fill_circle(
                Point::new(ox, oy),
                r,
                Color::rgba(base.get_red(), base.get_green(), base.get_blue(), 224),
            );
            ctx.fill_circle(
                Point::new(ox, oy),
                (r * 0.45).max(0.8),
                Color::rgba(255, 255, 245, 242),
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
        if self.has_active_celebration() {
            let rem: f32 = self.get_banner_timer();
            let dur: f32 = self.get_banner_duration().max(0.4);
            let elapsed: f32 = (dur - rem).clamp(0.0, dur);
            let fade_in: f32 = (elapsed / 0.14).clamp(0.22, 1.0);
            let fade_out: f32 = (rem / 0.48).clamp(0.0, 1.0);
            let env: f32 = fade_in * fade_out;
            let bc: Color = self.get_banner_color();
            let col_x: f32 = if self.get_banner_x() > 16.0 {
                self.get_banner_x()
            } else {
                vp.get_width() * 0.5
            };
            let col_env: f32 =
                ((1.0 - (elapsed / (dur * 0.72)).clamp(0.0, 1.0)) * fade_in).max(0.0);
            if col_env > 0.01 {
                let col_h: f32 = if vp.get_width() < 680.0 && vp.get_height() > vp.get_width() {
                    vp.get_height() * 0.56
                } else {
                    vp.get_height()
                };
                let max_w: f32 =
                    (vp.get_width() * 0.18).clamp(88.0, 210.0) * (0.82 + col_env * 0.36);
                let feather_steps: usize = 7;
                for step in (0..feather_steps).rev() {
                    let frac: f32 = (step + 1) as f32 / feather_steps as f32;
                    let w: f32 = max_w * frac;
                    let falloff: f32 = (1.0 - frac * 0.85).powi(2);
                    let alpha: u8 = (col_env * (6.0 + falloff * 24.0)).clamp(1.0, 64.0) as u8;
                    ctx.fill_rect(
                        Rect::new(col_x - w * 0.5, 0.0, w, col_h),
                        Color::rgba(bc.get_red(), bc.get_green(), bc.get_blue(), alpha),
                    );
                }
                let core_w: f32 = max_w * 0.09;
                ctx.fill_rect(
                    Rect::new(col_x - core_w * 0.5, 0.0, core_w, col_h),
                    Color::rgba(255, 252, 236, (col_env * 64.0).clamp(0.0, 255.0) as u8),
                );
            }
            let compact: bool = vp.get_width() < 680.0;
            let slide_y: f32 = (1.0 - fade_in) * -12.0;
            let bw: f32 = if compact {
                (vp.get_width() - 32.0).clamp(220.0, 320.0)
            } else {
                (vp.get_width() * 0.38).clamp(260.0, 440.0)
            };
            let bh: f32 = if compact { 46.0 } else { 56.0 };
            let bx: f32 = (col_x - bw * 0.5).clamp(14.0, (vp.get_width() - bw - 14.0).max(14.0));
            let by: f32 = if compact {
                (vp.get_height() * 0.165).clamp(112.0, 152.0)
            } else {
                (vp.get_height() * 0.255).clamp(176.0, 232.0)
            } + slide_y;
            let bg_a: u8 = (env * 234.0).clamp(0.0, 255.0) as u8;
            let rim_a: u8 = (env * 246.0).clamp(0.0, 255.0) as u8;
            let glow_a: u8 = (env * 52.0).clamp(0.0, 255.0) as u8;
            ctx.fill_rounded_rect(
                Rect::new(bx - 4.0, by - 4.0, bw + 8.0, bh + 8.0),
                Color::rgba(bc.get_red(), bc.get_green(), bc.get_blue(), glow_a),
                14.0,
            );
            ctx.fill_rounded_rect(
                Rect::new(bx, by, bw, bh),
                Color::rgba(9, 12, 22, bg_a),
                11.0,
            );
            ctx.stroke_rounded_rect(
                Rect::new(bx, by, bw, bh),
                1.6,
                Color::rgba(bc.get_red(), bc.get_green(), bc.get_blue(), rim_a),
                11.0,
            );
            ctx.stroke_rounded_rect(
                Rect::new(bx + 3.0, by + 3.0, bw - 6.0, bh - 6.0),
                0.9,
                Color::rgba(255, 244, 198, (env * 168.0).clamp(0.0, 255.0) as u8),
                8.5,
            );
            let wing_y: f32 = by + bh * 0.5;
            let wing_l: f32 = if compact { 18.0 } else { 32.0 } * env;
            ctx.draw_line(
                Point::new(bx - wing_l, wing_y),
                Point::new(bx - 5.0, wing_y),
                1.6,
                Color::rgba(bc.get_red(), bc.get_green(), bc.get_blue(), rim_a),
            );
            ctx.draw_line(
                Point::new(bx + bw + 5.0, wing_y),
                Point::new(bx + bw + wing_l, wing_y),
                1.6,
                Color::rgba(bc.get_red(), bc.get_green(), bc.get_blue(), rim_a),
            );
            let title_text: &str = self.get_banner_title();
            let sub_text: &str = self.get_banner_subtitle();
            let scale: f32 = ctx.scale_factor();
            let t_font: f32 = if compact { 14.2 } else { 17.0 };
            let s_font: f32 = if compact { 10.0 } else { 11.2 };
            let t_w: f32 = measure_text_w(title_text, t_font, scale);
            let s_w: f32 = measure_text_w(sub_text, s_font, scale);
            ctx.draw_text_str(
                Point::new(
                    (bx + (bw - t_w) * 0.5).max(bx + 10.0),
                    by + if compact { 7.0 } else { 9.5 },
                ),
                title_text,
                t_font,
                Color::rgba(255, 246, 206, rim_a),
            );
            ctx.draw_text_str(
                Point::new(
                    (bx + (bw - s_w) * 0.5).max(bx + 10.0),
                    by + if compact { 27.0 } else { 35.0 },
                ),
                sub_text,
                s_font,
                Color::rgba(bc.get_red(), bc.get_green(), bc.get_blue(), rim_a),
            );
        }
    }

    /// Renders dust plumes, pebbles, speed lines, shockwaves, lightning arcs, comet sparks, homing orbs, floating labels, and screen flash.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    pub fn render(&self, ctx: &mut GameRenderContext<'_>) {
        let vp: Size = ctx.viewport_size();
        self.render_stage(ctx, Rect::new(0.0, 0.0, vp.get_width(), vp.get_height()));
        self.render_overlay(ctx);
    }
}
