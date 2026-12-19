use super::*;

/// Inherent implementation of [`FlowEngine`].
impl FlowEngine {
    /// Creates a fresh psychology engine ready at the base of Sisyphus Mountain.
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

    /// Returns the altitude risk-reward payout multiplier for the current climb height.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical school.
    ///
    /// # Returns
    ///
    /// - `f64` - Multiplier applied to `pending_pot` on cash-out or summit.
    pub fn altitude_multiplier(&self, school: School) -> f64 {
        let alt: f32 = self.get_altitude();
        let base: f64 = if alt >= 95.0 {
            7.5
        } else if alt >= 75.0 {
            4.0
        } else if alt >= 50.0 {
            2.4
        } else if alt >= 25.0 {
            1.5
        } else {
            1.0
        };
        if school == School::Existentialism && alt >= 50.0 {
            base * 1.8
        } else {
            base
        }
    }

    /// Returns the per-push entropy collapse probability in `[0.0, 0.25]`.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical school.
    ///
    /// # Returns
    ///
    /// - `f64` - Collapse probability for the next push.
    pub fn collapse_risk(&self, school: School) -> f64 {
        let alt: f32 = self.get_altitude();
        if alt < COLLAPSE_START_ALT {
            return 0.0;
        }
        let frac: f64 = ((alt - COLLAPSE_START_ALT) / (SUMMIT_ALTITUDE - COLLAPSE_START_ALT))
            .clamp(0.0, 1.0) as f64;
        let raw: f64 = 0.03 + frac * frac * 0.14;
        if school == School::Stoicism {
            raw * 0.5
        } else {
            raw
        }
    }

    /// Returns the active combo and Flow State output multiplier.
    ///
    /// # Returns
    ///
    /// - `f64` - Combined momentum and Flow State multiplier.
    pub fn flow_multiplier(&self) -> f64 {
        let combo_bonus: f64 = 1.0 + (self.get_combo().min(40) as f64) * 0.04;
        if self.get_in_flow() {
            combo_bonus * 2.0
        } else {
            combo_bonus
        }
    }

    /// Executes one Fate Stone push, rolling PRD crit, altitude gain, and collapse or summit.
    ///
    /// # Arguments
    ///
    /// - `f64` - Base click Essence before crit and flow multipliers.
    /// - `f64` - Additive critical multiplier bonus from Capital assets.
    /// - `School` - Active philosophical school.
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
        let dt_since: f32 = self.get_idle_secs().max(0.05);
        let inst_cps: f32 = (1.0 / dt_since).min(12.0);
        let next_cps: f32 = self.get_cps_ema() * 0.72 + inst_cps * 0.28;
        self.set_cps_ema(next_cps);
        self.set_idle_secs(0.0);
        self.set_total_pushes(self.get_total_pushes().saturating_add(1));
        self.set_combo(self.get_combo().saturating_add(1));
        self.set_momentum((self.get_momentum() + 0.16).min(1.0));
        self.set_stone_pulse(1.0);
        if next_cps >= FLOW_CPS_THRESHOLD && self.get_momentum() >= 0.55 {
            self.set_in_flow(true);
            self.set_ever_flowed(true);
        }
        let risk: f64 = self.collapse_risk(school);
        if risk > 0.0 && !force_crit && self.next_unit() < risk {
            let lost: f64 = self.get_pending_pot();
            self.set_pending_pot(0.0);
            self.set_altitude(0.0);
            self.set_combo(0);
            self.set_momentum(self.get_momentum() * 0.35);
            self.set_total_collapses(self.get_total_collapses().saturating_add(1));
            return PushOutcome::EntropyCollapse { lost_pot: lost };
        }
        let school_crit_add: f64 = if school == School::Hedonism {
            0.12
        } else {
            0.0
        };
        let frenzy_crit_add: f64 = if frenzy { 0.35 } else { 0.0 };
        let crit_chance: f64 = (BASE_CRIT_CHANCE
            + school_crit_add
            + frenzy_crit_add
            + (self.get_prd_miss_streak() as f64) * PRD_CRIT_STEP)
            .min(0.95);
        let is_crit: bool = force_crit || self.next_unit() < crit_chance;
        let crit_mult: f64 = if is_crit {
            self.set_prd_miss_streak(0);
            let school_cm: f64 = if school == School::Hedonism { 1.5 } else { 0.0 };
            let frenzy_cm: f64 = if frenzy { 3.0 } else { 1.0 };
            (2.8 + capital_crit_bonus + school_cm) * frenzy_cm
        } else {
            self.set_prd_miss_streak(self.get_prd_miss_streak().saturating_add(1));
            1.0
        };
        let total_gain: f64 = base_click * self.flow_multiplier() * crit_mult;
        let instant_gain: f64 = total_gain * 0.45;
        let pot_added: f64 = total_gain * 0.55;
        let next_pot: f64 = self.get_pending_pot() + pot_added;
        let step_alt: f32 = if is_crit { 8.5 } else { 5.4 };
        let next_alt: f32 = self.get_altitude() + step_alt;
        if next_alt >= SUMMIT_ALTITUDE {
            let mult: f64 = self.altitude_multiplier(school).max(7.5);
            let payout: f64 = next_pot * mult;
            let insight_awarded: u64 = if school == School::Existentialism {
                2
            } else {
                1
            };
            self.set_pending_pot(0.0);
            self.set_altitude(0.0);
            self.set_total_summits(self.get_total_summits().saturating_add(1));
            return PushOutcome::SummitJackpot {
                payout,
                insight_awarded,
            };
        }
        self.set_pending_pot(next_pot);
        self.set_altitude(next_alt);
        PushOutcome::Climbed {
            instant_gain,
            pot_added,
            is_crit,
            crit_mult,
        }
    }

    /// Safely banks the current leveraged climb pot and resets altitude to base.
    ///
    /// # Arguments
    ///
    /// - `School` - Active philosophical school.
    ///
    /// # Returns
    ///
    /// - `f64` - Banked Essence payout (`0.0` when pot is empty).
    pub fn cash_out(&mut self, school: School) -> f64 {
        let pot: f64 = self.get_pending_pot();
        if pot <= 0.01 {
            return 0.0;
        }
        let mult: f64 = self.altitude_multiplier(school);
        let payout: f64 = pot * mult;
        self.set_pending_pot(0.0);
        self.set_altitude(0.0);
        self.set_total_cashouts(self.get_total_cashouts().saturating_add(1));
        payout
    }

    /// Advances momentum decay, CPS smoothing, Flow State status, and stone pulse animation.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    /// - `School` - Active philosophical school.
    /// - `bool` - Whether a philosophical buff forces Flow State active.
    pub fn tick(&mut self, dt: f32, school: School, forced_flow: bool) {
        self.set_idle_secs(self.get_idle_secs() + dt);
        self.set_stone_pulse((self.get_stone_pulse() - dt * 4.5).max(0.0));
        let decay_rate: f32 = if school == School::Stoicism {
            0.09
        } else {
            0.18
        };
        if self.get_idle_secs() > 0.65 {
            self.set_momentum((self.get_momentum() - dt * decay_rate).max(0.0));
            self.set_cps_ema((self.get_cps_ema() - dt * 1.4).max(0.0));
        }
        if self.get_momentum() <= 0.02 && self.get_combo() > 0 {
            self.set_combo(0);
        }
        let active_flow: bool =
            forced_flow || (self.get_cps_ema() >= FLOW_CPS_THRESHOLD && self.get_momentum() > 0.35);
        self.set_in_flow(active_flow);
        if active_flow {
            self.set_ever_flowed(true);
        }
    }

    /// Evaluates the current Zeigarnik milestone progress and returns `(label, progress_0_to_1, completed_now)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Total owned economic assets.
    /// - `f64` - Cumulative realized arbitrage profit.
    /// - `u32` - Completed Eternal Recurrence ascensions.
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

    /// Resets transient climb state on Eternal Recurrence ascension while preserving lifetime milestones.
    pub fn reset_for_ascension(&mut self) {
        self.set_altitude(0.0);
        self.set_pending_pot(0.0);
        self.set_combo(0);
        self.set_momentum(0.0);
    }
}
