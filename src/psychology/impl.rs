use super::*;

/// Inherent implementation of [`MountainZone`].
impl MountainZone {
    /// Returns all four mountain altitude zones from base to summit.
    ///
    /// # Returns
    ///
    /// - `[Self; 4]` - Ordered array of mountain zones.
    pub const fn all() -> [Self; 4] {
        [
            Self::TartarusFoothills,
            Self::ScorchedRidge,
            Self::CloudSpire,
            Self::OlympusThreshold,
        ]
    }

    /// Maps an altitude percentage (`0.0..=100.0`) to its mountain zone.
    ///
    /// # Arguments
    ///
    /// - `f32` - Current climb altitude percentage.
    ///
    /// # Returns
    ///
    /// - `Self` - Active mountain zone.
    pub fn from_altitude(altitude: f32) -> Self {
        if altitude >= 75.0 {
            Self::OlympusThreshold
        } else if altitude >= 50.0 {
            Self::CloudSpire
        } else if altitude >= 25.0 {
            Self::ScorchedRidge
        } else {
            Self::TartarusFoothills
        }
    }

    /// Returns the physical slope incline angle in degrees for this zone.
    ///
    /// # Returns
    ///
    /// - `f32` - Slope grade in degrees (`18.0` to `38.0`).
    pub const fn slope_degrees(self) -> f32 {
        match self {
            Self::TartarusFoothills => 18.0,
            Self::ScorchedRidge => 24.0,
            Self::CloudSpire => 31.0,
            Self::OlympusThreshold => 38.0,
        }
    }

    /// Returns the terrain friction resistance multiplier for this zone.
    ///
    /// # Returns
    ///
    /// - `f32` - Friction resistance scalar (`>= 1.0`).
    pub const fn friction(self) -> f32 {
        match self {
            Self::TartarusFoothills => 1.0,
            Self::ScorchedRidge => 1.12,
            Self::CloudSpire => 1.28,
            Self::OlympusThreshold => 1.48,
        }
    }

    /// Returns the base cash-out payout multiplier granted by reaching this zone.
    ///
    /// # Returns
    ///
    /// - `f64` - Base zone payout multiplier.
    pub const fn base_multiplier(self) -> f64 {
        match self {
            Self::TartarusFoothills => 1.0,
            Self::ScorchedRidge => 1.8,
            Self::CloudSpire => 3.5,
            Self::OlympusThreshold => 6.8,
        }
    }

    /// Returns the localized Chinese name of the zone.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Zone name.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::TartarusFoothills => ZONE_TARTARUS_NAME_ZH,
            Self::ScorchedRidge => ZONE_SCORCHED_NAME_ZH,
            Self::CloudSpire => ZONE_CLOUD_NAME_ZH,
            Self::OlympusThreshold => ZONE_OLYMPUS_NAME_ZH,
        }
    }

    /// Returns the localized Chinese atmospheric subtitle of the zone.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Zone subtitle.
    pub const fn subtitle_zh(self) -> &'static str {
        match self {
            Self::TartarusFoothills => ZONE_TARTARUS_SUB_ZH,
            Self::ScorchedRidge => ZONE_SCORCHED_SUB_ZH,
            Self::CloudSpire => ZONE_CLOUD_SUB_ZH,
            Self::OlympusThreshold => ZONE_OLYMPUS_SUB_ZH,
        }
    }

    /// Returns the primary atmospheric accent color for this zone.
    ///
    /// # Returns
    ///
    /// - `Color` - Zone accent color.
    pub const fn accent_color(self) -> Color {
        match self {
            Self::TartarusFoothills => Color::rgba(255, 118, 64, 255),
            Self::ScorchedRidge => Color::rgba(244, 174, 82, 255),
            Self::CloudSpire => Color::rgba(255, 224, 118, 255),
            Self::OlympusThreshold => Color::rgba(218, 152, 255, 255),
        }
    }
}

/// Inherent implementation of [`WeatherKind`].
impl WeatherKind {
    /// Returns all four mountain weather conditions.
    ///
    /// # Returns
    ///
    /// - `[Self; 4]` - Complete weather cycle.
    pub const fn all() -> [Self; 4] {
        [
            Self::ClearSkies,
            Self::SolarGale,
            Self::AshStorm,
            Self::DivineEclipse,
        ]
    }

    /// Advances cyclically to the next mountain weather state.
    ///
    /// # Returns
    ///
    /// - `Self` - Next weather variant.
    pub const fn next(self) -> Self {
        match self {
            Self::ClearSkies => Self::SolarGale,
            Self::SolarGale => Self::AshStorm,
            Self::AshStorm => Self::DivineEclipse,
            Self::DivineEclipse => Self::ClearSkies,
        }
    }

    /// Returns the localized Chinese name for this weather condition.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Weather label.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::ClearSkies => WEATHER_CLEAR_NAME_ZH,
            Self::SolarGale => WEATHER_GALE_NAME_ZH,
            Self::AshStorm => WEATHER_ASH_NAME_ZH,
            Self::DivineEclipse => WEATHER_ECLIPSE_NAME_ZH,
        }
    }

    /// Returns the localized Chinese effect summary for this weather condition.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Weather modifier summary.
    pub const fn effect_zh(self) -> &'static str {
        match self {
            Self::ClearSkies => WEATHER_CLEAR_DESC_ZH,
            Self::SolarGale => WEATHER_GALE_DESC_ZH,
            Self::AshStorm => WEATHER_ASH_DESC_ZH,
            Self::DivineEclipse => WEATHER_ECLIPSE_DESC_ZH,
        }
    }

    /// Returns the climb step speed multiplier applied by this weather.
    ///
    /// # Returns
    ///
    /// - `f32` - Stride distance multiplier.
    pub const fn speed_mult(self) -> f32 {
        match self {
            Self::ClearSkies => 1.0,
            Self::SolarGale => 1.20,
            Self::AshStorm => 0.90,
            Self::DivineEclipse => 1.06,
        }
    }

    /// Returns the grip wear multiplier applied by this weather.
    ///
    /// # Returns
    ///
    /// - `f32` - Grip drain multiplier.
    pub const fn grip_drain_mult(self) -> f32 {
        match self {
            Self::ClearSkies => 1.0,
            Self::SolarGale => 1.12,
            Self::AshStorm => 1.18,
            Self::DivineEclipse => 1.08,
        }
    }

    /// Returns the Essence output multiplier applied by this weather.
    ///
    /// # Returns
    ///
    /// - `f64` - Yield scalar.
    pub const fn yield_mult(self) -> f64 {
        match self {
            Self::ClearSkies => 1.0,
            Self::SolarGale => 1.08,
            Self::AshStorm => 1.35,
            Self::DivineEclipse => 1.25,
        }
    }

    /// Returns the additive critical hit probability bonus granted by this weather.
    ///
    /// # Returns
    ///
    /// - `f64` - Additive crit chance.
    pub const fn crit_bonus(self) -> f64 {
        match self {
            Self::DivineEclipse => 0.15,
            Self::SolarGale => 0.04,
            Self::ClearSkies | Self::AshStorm => 0.0,
        }
    }

    /// Returns the collapse risk scaling factor for this weather.
    ///
    /// # Returns
    ///
    /// - `f64` - Risk multiplier.
    pub const fn risk_mult(self) -> f64 {
        match self {
            Self::ClearSkies => 1.0,
            Self::SolarGale => 1.06,
            Self::AshStorm => 1.10,
            Self::DivineEclipse => 1.18,
        }
    }

    /// Returns the UI badge color representing this weather condition.
    ///
    /// # Returns
    ///
    /// - `Color` - Weather badge color.
    pub const fn color(self) -> Color {
        match self {
            Self::ClearSkies => Color::rgba(148, 212, 255, 255),
            Self::SolarGale => Color::rgba(255, 208, 92, 255),
            Self::AshStorm => Color::rgba(255, 134, 88, 255),
            Self::DivineEclipse => Color::rgba(208, 144, 255, 255),
        }
    }
}

/// Inherent implementation of [`FlowEngine`].
impl FlowEngine {
    /// Creates a fresh psychology and physics engine ready at Tartarus Foothills.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized flow and climb engine.
    pub fn create() -> Self {
        Self {
            altitude: 0.0,
            pending_pot: 0.0,
            momentum: 0.0,
            combo: 0,
            cps_ema: 0.0,
            idle_secs: 0.0,
            prd_miss_streak: 0,
            in_flow: false,
            stamina: MAX_GAUGE_VALUE,
            grip: MAX_GAUGE_VALUE,
            stride_phase: 0.5,
            stride_streak: 0,
            best_stride_streak: 0,
            total_perfect_strides: 0,
            surge_secs: 0.0,
            surge_cooldown: 0.0,
            rollback_active: false,
            rollback_timer: 0.0,
            rollback_drop_vel: 0.0,
            total_near_miss_saves: 0,
            weather: WeatherKind::ClearSkies,
            weather_timer: WEATHER_INTERVAL_SECS,
            boulder_rot: 0.0,
            sisyphus_stride_anim: 0.0,
            zone: MountainZone::TartarusFoothills,
            total_pushes: 0,
            total_cashouts: 0,
            total_summits: 0,
            total_collapses: 0,
            ever_flowed: false,
            milestone_stage: 0,
            stone_pulse: 0.0,
            rng_state: FLOW_INIT_SEED,
        }
    }

    /// Generates a deterministic uniform random value in `[0.0, 1.0)`.
    ///
    /// # Returns
    ///
    /// - `f64` - Uniform pseudo-random value.
    fn next_unit(&mut self) -> f64 {
        let mut x: u64 = self.get_rng_state();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.set_rng_state(x);
        (x as f64) / (u64::MAX as f64)
    }

    /// Returns the mountain zone corresponding to the current climb altitude.
    ///
    /// # Returns
    ///
    /// - `MountainZone` - Current altitude zone.
    pub fn zone_at_altitude(&self) -> MountainZone {
        MountainZone::from_altitude(self.get_altitude())
    }

    /// Checks whether the rhythmic stride cadence cursor currently sits inside the Perfect Stride sweet spot.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether the Chalk of Atlas relic widens the timing window.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when pushing right now triggers a Perfect Stride.
    pub fn is_stride_sweet_spot(&self, wide_window: bool) -> bool {
        let phase: f32 = self.get_stride_phase();
        let half_w: f32 = if wide_window { 0.22 } else { 0.15 };
        (phase - 0.5).abs() <= half_w
    }

    /// Returns the altitude risk-reward payout multiplier for the current climb height and doctrine.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical doctrine.
    ///
    /// # Returns
    ///
    /// - `f64` - Multiplier applied to `pending_pot` on cash-out or summit.
    pub fn altitude_multiplier(&self, school: School) -> f64 {
        let alt: f32 = self.get_altitude();
        let base: f64 = if alt >= 95.0 {
            9.5
        } else {
            MountainZone::from_altitude(alt).base_multiplier()
        };
        let doctrine_mult: f64 = if alt >= 50.0 {
            match school {
                School::Absurdism => 1.85,
                School::Nihilism => 1.55,
                _ => 1.0,
            }
        } else {
            1.0
        };
        base * doctrine_mult
    }

    /// Returns the per-push rollback slip probability in `[0.0, 0.30]`.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical doctrine.
    ///
    /// # Returns
    ///
    /// - `f64` - Rollback slip probability for the next push.
    pub fn collapse_risk(&self, school: School) -> f64 {
        let alt: f32 = self.get_altitude();
        if alt < COLLAPSE_START_ALT {
            return 0.0;
        }
        let frac: f64 = ((alt - COLLAPSE_START_ALT) / (SUMMIT_ALTITUDE - COLLAPSE_START_ALT))
            .clamp(0.0, 1.0) as f64;
        let grip_penalty: f64 = ((100.0 - self.get_grip()).clamp(0.0, 100.0) as f64) * 0.0008;
        let raw: f64 =
            (0.025 + frac * frac * 0.135 + grip_penalty) * self.get_weather().risk_mult();
        let doctrine_scale: f64 = match school {
            School::Stoicism => 0.55,
            School::Nihilism => 1.25,
            _ => 1.0,
        };
        (raw * doctrine_scale).clamp(0.0, 0.30)
    }

    /// Returns the combined combo, Perfect Stride, Flow State, and Titan Surge output multiplier.
    ///
    /// # Returns
    ///
    /// - `f64` - Active multiplicative output boost.
    pub fn flow_multiplier(&self) -> f64 {
        let combo_bonus: f64 = 1.0 + (self.get_combo().min(45) as f64) * 0.04;
        let stride_bonus: f64 = 1.0 + (self.get_stride_streak().min(12) as f64) * 0.06;
        let flow_scale: f64 = if self.get_in_flow() { 2.0 } else { 1.0 };
        let surge_scale: f64 = if self.get_surge_secs() > 0.0 {
            2.2
        } else {
            1.0
        };
        combo_bonus * stride_bonus * flow_scale * surge_scale
    }

    /// Checks whether Titan Surge overexertion is currently eligible to ignite.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when momentum, stamina, and cooldown conditions are satisfied.
    pub fn can_activate_surge(&self) -> bool {
        self.get_momentum() >= 0.55
            && self.get_stamina() >= 25.0
            && self.get_surge_secs() <= 0.0
            && self.get_surge_cooldown() <= 0.0
            && !self.get_rollback_active()
    }

    /// Ignites Titan Surge overexertion for blistering climb speed and multiplier at stamina cost.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical doctrine.
    /// - `bool` - Whether Hermes Sandals relic is owned.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Titan Surge ignited.
    pub fn activate_surge(&mut self, school: School, hermes_relic: bool) -> bool {
        if !self.can_activate_surge() {
            return false;
        }
        let base_dur: f32 = if school == School::Hedonism { 5.8 } else { 4.5 };
        let dur: f32 = if hermes_relic {
            base_dur + 1.8
        } else {
            base_dur
        };
        self.set_surge_secs(dur);
        self.set_surge_cooldown(10.0);
        self.set_stamina((self.get_stamina() - 18.0).max(5.0));
        self.set_in_flow(true);
        self.set_ever_flowed(true);
        true
    }

    /// Attempts a Desperate Catch during an active rollback to stop the tumble and salvage the pot.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical doctrine.
    /// - `bool` - Whether Chalk of Atlas relic is owned.
    ///
    /// # Returns
    ///
    /// - `PushOutcome` - `DesperateCatchSaved` when stabilized.
    pub fn attempt_desperate_catch(&mut self, school: School, chalk_relic: bool) -> PushOutcome {
        let pot: f64 = self.get_pending_pot();
        let save_frac: f64 = if school == School::Stoicism && chalk_relic {
            0.80
        } else if school == School::Stoicism || chalk_relic {
            0.72
        } else {
            0.65
        };
        let salvaged: f64 = pot * save_frac;
        let adrenaline: f64 = (pot * 0.12).max(20.0);
        self.set_pending_pot(salvaged);
        self.set_rollback_active(false);
        self.set_rollback_timer(0.0);
        self.set_rollback_drop_vel(0.0);
        self.set_grip(68.0);
        self.set_stamina((self.get_stamina() + 24.0).min(MAX_GAUGE_VALUE));
        self.set_momentum((self.get_momentum() + 0.25).min(1.0));
        self.set_in_flow(true);
        self.set_ever_flowed(true);
        self.set_total_near_miss_saves(self.get_total_near_miss_saves().saturating_add(1));
        PushOutcome::DesperateCatchSaved {
            salvaged_pot: salvaged,
            adrenaline_bonus: adrenaline,
        }
    }

    /// Executes one Fate Stone push using default relic flags.
    ///
    /// # Arguments
    ///
    /// - `f64` - Base click Essence before crit and flow multipliers.
    /// - `f64` - Additive critical multiplier bonus from Capital assets.
    /// - `School` - Active philosophical doctrine.
    /// - `bool` - Whether an Epicurean frenzy buff is active.
    /// - `bool` - Whether a forced crit is triggered by a philosophical choice.
    ///
    /// # Returns
    ///
    /// - `PushOutcome` - Structured result of the push.
    pub fn push_stone(
        &mut self,
        base_click: f64,
        capital_crit_bonus: f64,
        school: School,
        frenzy: bool,
        force_crit: bool,
    ) -> PushOutcome {
        self.push_stone_with_bonuses(
            base_click,
            capital_crit_bonus,
            school,
            [frenzy, force_crit, false],
            0,
        )
    }

    /// Executes one Fate Stone push integrating stride rhythm, stamina, grip, relics, synergies, and rollback catches.
    ///
    /// # Arguments
    ///
    /// - `f64` - Base click Essence before crit and flow multipliers.
    /// - `f64` - Additive critical multiplier bonus from Capital assets.
    /// - `School` - Active philosophical doctrine.
    /// - `[bool; 3]` - Push modifier flags `[frenzy, force_crit, grip_shield]`.
    /// - `u16` - Owned mythic relic bitmask.
    ///
    /// # Returns
    ///
    /// - `PushOutcome` - Structured result of the push or catch.
    pub fn push_stone_with_bonuses(
        &mut self,
        base_click: f64,
        capital_crit_bonus: f64,
        school: School,
        flags: [bool; 3],
        relic_mask: u16,
    ) -> PushOutcome {
        let frenzy: bool = flags[0];
        let force_crit: bool = flags[1];
        let grip_shield: bool = flags[2];
        let has_chalk: bool = (relic_mask & RelicKind::ChalkOfAtlas.bit()) != 0;
        let has_camus: bool = (relic_mask & RelicKind::CamusLantern.bit()) != 0;
        let has_abyss: bool = (relic_mask & RelicKind::AbyssalMirror.bit()) != 0;
        let has_stoic_syn: bool = SynergyKind::StoicBastion.is_active(school, relic_mask);
        let has_hedon_syn: bool = SynergyKind::BacchanalRush.is_active(school, relic_mask);
        let has_absurd_syn: bool = SynergyKind::SisyphusHappy.is_active(school, relic_mask);
        let has_nihil_syn: bool = SynergyKind::VoidAlchemy.is_active(school, relic_mask);
        let has_stride_syn: bool = SynergyKind::PerpetualStride.is_active(school, relic_mask);
        if self.get_rollback_active() {
            return self.attempt_desperate_catch(school, has_chalk);
        }
        let dt_since: f32 = self.get_idle_secs().max(0.05);
        let inst_cps: f32 = (1.0 / dt_since).min(12.0);
        let next_cps: f32 = self.get_cps_ema() * 0.72 + inst_cps * 0.28;
        self.set_cps_ema(next_cps);
        self.set_idle_secs(0.0);
        self.set_total_pushes(self.get_total_pushes().saturating_add(1));
        self.set_combo(self.get_combo().saturating_add(1));
        let sweet: bool = self.is_stride_sweet_spot(has_chalk);
        let cur_stamina: f32 = self.get_stamina();
        let stride: StrideQuality = if cur_stamina < 10.0 && !sweet {
            StrideQuality::Fatigued
        } else if sweet {
            StrideQuality::Perfect
        } else {
            StrideQuality::Normal
        };
        let zone_before: MountainZone = self.zone_at_altitude();
        let weather: WeatherKind = self.get_weather();
        let stamina_cost: f32 = match stride {
            StrideQuality::Perfect => {
                if has_stride_syn {
                    0.0
                } else {
                    3.2 * zone_before.friction()
                }
            }
            StrideQuality::Normal => 6.4 * zone_before.friction(),
            StrideQuality::Fatigued => 4.0,
        };
        let grip_cost: f32 = if grip_shield {
            0.0
        } else {
            let base_g: f32 = if stride == StrideQuality::Perfect {
                2.0
            } else {
                4.2
            };
            let chalk_scale: f32 = if has_chalk { 0.70 } else { 1.0 };
            base_g * zone_before.friction() * weather.grip_drain_mult() * chalk_scale
        };
        self.set_stamina((cur_stamina - stamina_cost).clamp(0.0, MAX_GAUGE_VALUE));
        self.set_grip((self.get_grip() - grip_cost).clamp(0.0, MAX_GAUGE_VALUE));
        if stride == StrideQuality::Perfect {
            let next_st: u32 = self.get_stride_streak().saturating_add(1);
            self.set_stride_streak(next_st);
            if next_st > self.get_best_stride_streak() {
                self.set_best_stride_streak(next_st);
            }
            self.set_total_perfect_strides(self.get_total_perfect_strides().saturating_add(1));
            self.set_momentum((self.get_momentum() + 0.22).min(1.0));
        } else {
            self.set_stride_streak(0);
            self.set_momentum((self.get_momentum() + 0.14).min(1.0));
        }
        self.set_stone_pulse(1.0);
        self.set_boulder_rot(
            self.get_boulder_rot()
                + if stride == StrideQuality::Perfect {
                    0.56
                } else {
                    0.38
                },
        );
        self.set_sisyphus_stride_anim(self.get_sisyphus_stride_anim() + 1.15);
        if (next_cps >= FLOW_CPS_THRESHOLD && self.get_momentum() >= 0.52)
            || self.get_stride_streak() >= 3
        {
            self.set_in_flow(true);
            self.set_ever_flowed(true);
        }
        let mut risk: f64 = self.collapse_risk(school);
        if has_stoic_syn {
            risk *= 0.75;
        }
        if grip_shield {
            risk = 0.0;
        }
        if risk > 0.0 && !force_crit && self.next_unit() < risk {
            let window: f32 = BASE_ROLLBACK_WINDOW_SECS
                + if school == School::Stoicism {
                    0.35
                } else {
                    0.0
                }
                + if has_chalk { 0.20 } else { 0.0 };
            self.set_rollback_active(true);
            self.set_rollback_timer(window);
            self.set_rollback_drop_vel(16.0);
            return PushOutcome::RollbackTriggered {
                pot_at_risk: self.get_pending_pot(),
            };
        }
        let school_crit_add: f64 = if school == School::Hedonism {
            0.14
        } else {
            0.0
        };
        let stride_crit_add: f64 = if stride == StrideQuality::Perfect {
            0.10
        } else {
            0.0
        };
        let frenzy_crit_add: f64 = if frenzy { 0.35 } else { 0.0 };
        let crit_chance: f64 = (BASE_CRIT_CHANCE
            + school_crit_add
            + stride_crit_add
            + frenzy_crit_add
            + weather.crit_bonus()
            + (self.get_prd_miss_streak() as f64) * PRD_CRIT_STEP)
            .min(0.95);
        let is_crit: bool = force_crit || self.next_unit() < crit_chance;
        let crit_mult: f64 = if is_crit {
            self.set_prd_miss_streak(0);
            let school_cm: f64 = if school == School::Hedonism { 1.6 } else { 0.0 };
            let syn_cm: f64 = if has_hedon_syn { 0.5 } else { 0.0 };
            let frenzy_cm: f64 = if frenzy { 3.0 } else { 1.0 };
            if school == School::Hedonism {
                let refund: f32 = if has_hedon_syn { 14.0 } else { 8.0 };
                self.set_stamina((self.get_stamina() + refund).min(MAX_GAUGE_VALUE));
            }
            (2.8 + capital_crit_bonus + school_cm + syn_cm) * frenzy_cm
        } else {
            self.set_prd_miss_streak(self.get_prd_miss_streak().saturating_add(1));
            1.0
        };
        let high_alt_bonus: f64 = if self.get_altitude() >= 50.0 {
            let lantern: f64 = if has_camus { 1.40 } else { 1.0 };
            let abyss: f64 = if has_abyss { 1.25 } else { 1.0 };
            let void_syn: f64 = if has_nihil_syn { 1.35 } else { 1.0 };
            lantern * abyss * void_syn
        } else {
            1.0
        };
        let total_gain: f64 =
            base_click * self.flow_multiplier() * crit_mult * weather.yield_mult() * high_alt_bonus;
        let instant_gain: f64 = total_gain * 0.45;
        let pot_added: f64 = total_gain * 0.55;
        let next_pot: f64 = self.get_pending_pot() + pot_added;
        let base_step: f32 = if is_crit { 8.2 } else { 5.2 };
        let stride_scale: f32 = match stride {
            StrideQuality::Perfect => {
                let mut s: f32 = 1.45;
                if school == School::Absurdism {
                    s *= 1.35;
                }
                if has_stride_syn {
                    s *= 1.25;
                }
                s
            }
            StrideQuality::Normal => 1.0,
            StrideQuality::Fatigued => 0.62,
        };
        let surge_step_mult: f32 = if self.get_surge_secs() > 0.0 {
            1.65
        } else {
            1.0
        };
        let step_alt: f32 = (base_step * stride_scale * surge_step_mult * weather.speed_mult())
            / zone_before.friction().sqrt();
        let next_alt: f32 = self.get_altitude() + step_alt;
        if next_alt >= SUMMIT_ALTITUDE {
            let mut mult: f64 = self.altitude_multiplier(school).max(9.5);
            if weather == WeatherKind::DivineEclipse {
                mult *= 1.45;
            }
            if has_absurd_syn {
                mult *= 1.35;
            }
            let payout: f64 = next_pot * mult;
            let insight_awarded: u64 = if school == School::Absurdism { 2 } else { 1 };
            self.set_pending_pot(0.0);
            self.set_altitude(0.0);
            self.set_zone(MountainZone::TartarusFoothills);
            self.set_stamina(MAX_GAUGE_VALUE);
            self.set_grip(MAX_GAUGE_VALUE);
            self.set_total_summits(self.get_total_summits().saturating_add(1));
            return PushOutcome::SummitJackpot {
                payout,
                insight_awarded,
            };
        }
        self.set_pending_pot(next_pot);
        self.set_altitude(next_alt);
        let zone_after: MountainZone = MountainZone::from_altitude(next_alt);
        let zone_changed: Option<MountainZone> = if zone_after != zone_before {
            self.set_zone(zone_after);
            Some(zone_after)
        } else {
            None
        };
        PushOutcome::Climbed {
            instant_gain,
            pot_added,
            is_crit,
            crit_mult,
            stride,
            zone_changed,
        }
    }

    /// Safely banks the current leveraged climb pot and resets altitude to base.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical doctrine.
    ///
    /// # Returns
    ///
    /// - `f64` - Banked Essence payout (`0.0` when pot is empty).
    pub fn cash_out(&mut self, school: School) -> f64 {
        let pot: f64 = self.get_pending_pot();
        if pot <= 0.01 || self.get_rollback_active() {
            return 0.0;
        }
        let mult: f64 = self.altitude_multiplier(school);
        let payout: f64 = pot * mult;
        self.set_pending_pot(0.0);
        self.set_altitude(0.0);
        self.set_zone(MountainZone::TartarusFoothills);
        self.set_grip(MAX_GAUGE_VALUE);
        self.set_total_cashouts(self.get_total_cashouts().saturating_add(1));
        payout
    }

    /// Advances stride cadence, stamina/grip regeneration, weather cycle, Surge timers, and active rollbacks.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    /// - `School` - Active philosophical doctrine.
    /// - `bool` - Whether a philosophical buff forces Flow State active.
    ///
    /// # Returns
    ///
    /// - `Option<PushOutcome>` - `Some(EntropyCollapse)` if an uncaught rollback expired this tick.
    pub fn tick(&mut self, dt: f32, school: School, forced_flow: bool) -> Option<PushOutcome> {
        self.tick_with_relics(dt, school, forced_flow, 0)
    }

    /// Advances climb physics with relic bonuses and resolves expired rollback catches into Tragic Resolve.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    /// - `School` - Active philosophical doctrine.
    /// - `bool` - Whether a philosophical buff forces Flow State active.
    /// - `u16` - Owned mythic relic bitmask.
    ///
    /// # Returns
    ///
    /// - `Option<PushOutcome>` - `Some(EntropyCollapse)` if an uncaught rollback expired this tick.
    pub fn tick_with_relics(
        &mut self,
        dt: f32,
        school: School,
        forced_flow: bool,
        relic_mask: u16,
    ) -> Option<PushOutcome> {
        self.set_idle_secs(self.get_idle_secs() + dt);
        self.set_stone_pulse((self.get_stone_pulse() - dt * 4.5).max(0.0));
        let cadence_hz: f32 = if self.get_surge_secs() > 0.0 {
            1.65
        } else if self.get_in_flow() {
            1.35
        } else {
            1.05
        };
        let next_phase: f32 = (self.get_stride_phase() + dt * cadence_hz) % 1.0;
        self.set_stride_phase(next_phase);
        let next_weather_t: f32 = self.get_weather_timer() - dt;
        if next_weather_t <= 0.0 {
            self.set_weather(self.get_weather().next());
            self.set_weather_timer(WEATHER_INTERVAL_SECS);
        } else {
            self.set_weather_timer(next_weather_t);
        }
        if self.get_surge_secs() > 0.0 {
            self.set_surge_secs((self.get_surge_secs() - dt).max(0.0));
            self.set_stamina((self.get_stamina() - dt * 7.5).max(0.0));
        } else if self.get_surge_cooldown() > 0.0 {
            self.set_surge_cooldown((self.get_surge_cooldown() - dt).max(0.0));
        }
        let has_hermes: bool = (relic_mask & RelicKind::HermesSandals.bit()) != 0;
        let has_abyss: bool = (relic_mask & RelicKind::AbyssalMirror.bit()) != 0;
        let stam_regen: f32 = (if self.get_idle_secs() > 0.30 {
            22.0
        } else {
            8.5
        }) * if has_hermes { 1.30 } else { 1.0 };
        let grip_regen: f32 = if self.get_idle_secs() > 0.35 {
            16.0
        } else {
            4.5
        };
        if self.get_surge_secs() <= 0.0 && !self.get_rollback_active() {
            self.set_stamina((self.get_stamina() + stam_regen * dt).min(MAX_GAUGE_VALUE));
            self.set_grip((self.get_grip() + grip_regen * dt).min(MAX_GAUGE_VALUE));
        }
        if self.get_rollback_active() {
            let next_rb: f32 = self.get_rollback_timer() - dt;
            let drop_vel: f32 = self.get_rollback_drop_vel() + dt * 28.0;
            self.set_rollback_drop_vel(drop_vel);
            self.set_boulder_rot(self.get_boulder_rot() - dt * 5.8);
            self.set_altitude((self.get_altitude() - drop_vel * dt * 0.35).max(8.0));
            if next_rb <= 0.0 {
                let lost: f64 = self.get_pending_pot();
                let mut resolve: u64 = ((self.get_altitude() / 35.0).round() as u64).max(1);
                if school == School::Absurdism {
                    resolve = resolve.saturating_mul(2);
                }
                if has_abyss {
                    resolve = resolve.saturating_add(2);
                }
                self.set_rollback_active(false);
                self.set_rollback_timer(0.0);
                self.set_rollback_drop_vel(0.0);
                self.set_pending_pot(0.0);
                self.set_altitude(0.0);
                self.set_zone(MountainZone::TartarusFoothills);
                self.set_combo(0);
                self.set_stride_streak(0);
                self.set_momentum(self.get_momentum() * 0.30);
                self.set_grip(MAX_GAUGE_VALUE);
                self.set_stamina(MAX_GAUGE_VALUE);
                self.set_total_collapses(self.get_total_collapses().saturating_add(1));
                return Some(PushOutcome::EntropyCollapse {
                    lost_pot: lost,
                    tragic_resolve_gained: resolve,
                });
            }
            self.set_rollback_timer(next_rb);
        }
        let decay_rate: f32 = if school == School::Stoicism {
            0.09
        } else {
            0.18
        };
        if self.get_idle_secs() > 0.65 && self.get_surge_secs() <= 0.0 {
            self.set_momentum((self.get_momentum() - dt * decay_rate).max(0.0));
            self.set_cps_ema((self.get_cps_ema() - dt * 1.4).max(0.0));
        }
        if self.get_momentum() <= 0.02 && self.get_combo() > 0 {
            self.set_combo(0);
            self.set_stride_streak(0);
        }
        let active_flow: bool = forced_flow
            || self.get_surge_secs() > 0.0
            || (self.get_cps_ema() >= FLOW_CPS_THRESHOLD && self.get_momentum() > 0.35);
        self.set_in_flow(active_flow);
        if active_flow {
            self.set_ever_flowed(true);
        }
        None
    }

    /// Evaluates the current Zeigarnik milestone progress and returns `(label, progress_0_to_1, completed_now)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Total owned economic assets.
    /// - `f64` - Cumulative realized arbitrage profit.
    /// - `u32` - Completed Eternal Return ascensions.
    ///
    /// # Returns
    ///
    /// - `(&'static str, f32, bool)` - Active milestone label, completion ratio, and newly completed flag.
    pub fn evaluate_milestone(
        &mut self,
        total_assets: u32,
        arb_profit: f64,
        ascensions: u32,
    ) -> (&'static str, f32, bool) {
        let stage: u8 = self.get_milestone_stage();
        let (label, frac, done): (&'static str, f32, bool) = match stage {
            0 => (
                MS_0_ZH,
                (self.get_total_pushes() as f32 / 10.0).min(1.0),
                self.get_total_pushes() >= 10,
            ),
            1 => (
                MS_1_ZH,
                if self.get_total_cashouts() >= 1 {
                    1.0
                } else {
                    (self.get_altitude() / 30.0).min(0.95)
                },
                self.get_total_cashouts() >= 1,
            ),
            2 => (
                MS_2_ZH,
                if total_assets >= 1 { 1.0 } else { 0.0 },
                total_assets >= 1,
            ),
            3 => (
                MS_3_ZH,
                if self.get_ever_flowed() {
                    1.0
                } else {
                    self.get_momentum().min(0.95)
                },
                self.get_ever_flowed(),
            ),
            4 => (
                MS_4_ZH,
                if arb_profit > 1.0 { 1.0 } else { 0.0 },
                arb_profit > 1.0,
            ),
            5 => (
                MS_5_ZH,
                if self.get_total_summits() >= 1 {
                    1.0
                } else {
                    (self.get_altitude() / 100.0).min(0.99)
                },
                self.get_total_summits() >= 1,
            ),
            6 => (
                MS_6_ZH,
                if ascensions >= 1 { 1.0 } else { 0.0 },
                ascensions >= 1,
            ),
            _ => (MS_DONE_ZH, 1.0, false),
        };
        if done {
            self.set_milestone_stage(stage.saturating_add(1));
        }
        (label, frac, done)
    }

    /// Resets transient climb state on Eternal Return ascension while preserving lifetime milestones.
    pub fn reset_for_ascension(&mut self) {
        self.set_altitude(0.0);
        self.set_zone(MountainZone::TartarusFoothills);
        self.set_pending_pot(0.0);
        self.set_combo(0);
        self.set_stride_streak(0);
        self.set_momentum(0.0);
        self.set_stamina(MAX_GAUGE_VALUE);
        self.set_grip(MAX_GAUGE_VALUE);
        self.set_surge_secs(0.0);
        self.set_surge_cooldown(0.0);
        self.set_rollback_active(false);
        self.set_rollback_timer(0.0);
        self.set_rollback_drop_vel(0.0);
    }
}
