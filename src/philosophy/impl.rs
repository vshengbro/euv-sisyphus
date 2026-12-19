use super::*;

/// Inherent implementation of [`School`].
impl School {
    /// Returns all four philosophical schools in UI display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 4]` - Ordered array of all schools.
    pub fn all() -> [Self; 4] {
        [
            Self::Stoicism,
            Self::Hedonism,
            Self::Utilitarianism,
            Self::Existentialism,
        ]
    }

    /// Returns the localized Chinese name of the school.
    ///
    /// # Returns
    ///
    /// - `&'static str` - School name in Simplified Chinese.
    pub fn name_zh(self) -> &'static str {
        match self {
            Self::Stoicism => SCHOOL_STOIC_NAME_ZH,
            Self::Hedonism => SCHOOL_HEDON_NAME_ZH,
            Self::Utilitarianism => SCHOOL_UTIL_NAME_ZH,
            Self::Existentialism => SCHOOL_EXIST_NAME_ZH,
        }
    }

    /// Returns the concise Chinese mechanical bonus summary for the school.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Bonus description.
    pub fn desc_zh(self) -> &'static str {
        match self {
            Self::Stoicism => SCHOOL_STOIC_DESC_ZH,
            Self::Hedonism => SCHOOL_HEDON_DESC_ZH,
            Self::Utilitarianism => SCHOOL_UTIL_DESC_ZH,
            Self::Existentialism => SCHOOL_EXIST_DESC_ZH,
        }
    }

    /// Returns the UI accent color associated with this school.
    ///
    /// # Returns
    ///
    /// - `Color` - School highlight color.
    pub fn color(self) -> Color {
        match self {
            Self::Stoicism => Color::rgba(116, 198, 255, 255),
            Self::Hedonism => Color::rgba(255, 138, 186, 255),
            Self::Utilitarianism => Color::rgba(92, 232, 152, 255),
            Self::Existentialism => Color::rgba(255, 206, 84, 255),
        }
    }
}

/// Inherent implementation of [`DilemmaKind`].
impl DilemmaKind {
    /// Returns all six philosophical paradoxes in deterministic rotation order.
    ///
    /// # Returns
    ///
    /// - `[Self; 6]` - Ordered dilemma list.
    pub fn all() -> [Self; 6] {
        [
            Self::Trolley,
            Self::Epicurus,
            Self::StoicControl,
            Self::Nietzsche,
            Self::PascalWager,
            Self::Zhuangzi,
        ]
    }

    /// Returns localized `(title, description, choice_a, choice_b)` strings for the dilemma card.
    ///
    /// # Returns
    ///
    /// - `(&'static str, &'static str, &'static str, &'static str)` - Card text tuple.
    pub fn copy_zh(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Self::Trolley => (
                DIL_TROLLEY_TITLE_ZH,
                DIL_TROLLEY_DESC_ZH,
                DIL_TROLLEY_A_ZH,
                DIL_TROLLEY_B_ZH,
            ),
            Self::Epicurus => (
                DIL_EPICURUS_TITLE_ZH,
                DIL_EPICURUS_DESC_ZH,
                DIL_EPICURUS_A_ZH,
                DIL_EPICURUS_B_ZH,
            ),
            Self::StoicControl => (
                DIL_STOIC_TITLE_ZH,
                DIL_STOIC_DESC_ZH,
                DIL_STOIC_A_ZH,
                DIL_STOIC_B_ZH,
            ),
            Self::Nietzsche => (
                DIL_NIETZSCHE_TITLE_ZH,
                DIL_NIETZSCHE_DESC_ZH,
                DIL_NIETZSCHE_A_ZH,
                DIL_NIETZSCHE_B_ZH,
            ),
            Self::PascalWager => (
                DIL_PASCAL_TITLE_ZH,
                DIL_PASCAL_DESC_ZH,
                DIL_PASCAL_A_ZH,
                DIL_PASCAL_B_ZH,
            ),
            Self::Zhuangzi => (
                DIL_ZHUANGZI_TITLE_ZH,
                DIL_ZHUANGZI_DESC_ZH,
                DIL_ZHUANGZI_A_ZH,
                DIL_ZHUANGZI_B_ZH,
            ),
        }
    }
}

/// Inherent implementation of [`PrestigeState`].
impl PrestigeState {
    /// Creates an initial philosophical state starting in Stoicism with no ascensions.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized prestige and philosophy state.
    pub fn create() -> Self {
        Self {
            ascensions: 0,
            insight: 0,
            school: School::Stoicism,
            permanent_yield_mult: 1.0,
            active_dilemma: None,
            dilemma_cooldown: 16.0,
            next_dilemma_idx: 0,
            buff_flow_secs: 0.0,
            buff_frenzy_secs: 0.0,
            frenzy_pullback_armed: false,
            buff_zen_secs: 0.0,
            buff_active_secs: 0.0,
            buff_market_lock_secs: 0.0,
            buff_chaos_secs: 0.0,
            dilemmas_resolved: 0,
        }
    }

    /// Computes the global output multiplier granted by Insight and permanent philosophical choices.
    ///
    /// # Returns
    ///
    /// - `f64` - Global multiplier (`>= 1.0`).
    pub fn global_multiplier(&self) -> f64 {
        (1.0 + (self.get_insight() as f64) * 0.45) * self.get_permanent_yield_mult()
    }

    /// Computes how many Insight points an Eternal Recurrence ascension would currently yield.
    ///
    /// # Arguments
    ///
    /// - `f64` - Cumulative Essence earned during the current run.
    ///
    /// # Returns
    ///
    /// - `u64` - Pending Insight gain (`0` when below the ascension threshold).
    pub fn pending_insight(&self, run_essence: f64) -> u64 {
        if run_essence < ASCEND_THRESHOLD {
            return 0;
        }
        let base: f64 = (run_essence / ASCEND_THRESHOLD).sqrt().floor().max(1.0);
        let school_mult: f64 = if self.get_school() == School::Existentialism {
            2.0
        } else {
            1.0
        };
        (base * school_mult).round() as u64
    }

    /// Executes an Eternal Recurrence ascension if pending Insight is positive.
    ///
    /// # Arguments
    ///
    /// - `f64` - Cumulative Essence earned during the current run.
    ///
    /// # Returns
    ///
    /// - `u64` - Insight awarded (`0` if ascension was not yet available).
    pub fn perform_ascension(&mut self, run_essence: f64) -> u64 {
        let gain: u64 = self.pending_insight(run_essence);
        if gain == 0 {
            return 0;
        }
        self.set_insight(self.get_insight().saturating_add(gain));
        self.set_ascensions(self.get_ascensions().saturating_add(1));
        gain
    }

    /// Advances active philosophical buff timers and spawns periodic dilemma cards.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    ///
    /// # Returns
    ///
    /// - `(bool, bool)` - `(dilemma_spawned, frenzy_pullback_fired)`.
    pub fn tick(&mut self, dt: f32) -> (bool, bool) {
        self.set_buff_flow_secs((self.get_buff_flow_secs() - dt).max(0.0));
        self.set_buff_zen_secs((self.get_buff_zen_secs() - dt).max(0.0));
        self.set_buff_active_secs((self.get_buff_active_secs() - dt).max(0.0));
        self.set_buff_market_lock_secs((self.get_buff_market_lock_secs() - dt).max(0.0));
        self.set_buff_chaos_secs((self.get_buff_chaos_secs() - dt).max(0.0));
        let mut pullback_fired: bool = false;
        let prev_frenzy: f32 = self.get_buff_frenzy_secs();
        if prev_frenzy > 0.0 {
            let next_frenzy: f32 = (prev_frenzy - dt).max(0.0);
            self.set_buff_frenzy_secs(next_frenzy);
            if next_frenzy <= 0.0 && self.get_frenzy_pullback_armed() {
                self.set_frenzy_pullback_armed(false);
                pullback_fired = true;
            }
        }
        let mut spawned: bool = false;
        if self.get_active_dilemma().is_none() {
            let cd: f32 = self.get_dilemma_cooldown() - dt;
            if cd <= 0.0 {
                let all: [DilemmaKind; 6] = DilemmaKind::all();
                let idx: usize = self.get_next_dilemma_idx() % all.len();
                self.set_active_dilemma(Some(all[idx]));
                self.set_next_dilemma_idx(idx.wrapping_add(1));
                self.set_dilemma_cooldown(DILEMMA_INTERVAL_SECS);
                spawned = true;
            } else {
                self.set_dilemma_cooldown(cd);
            }
        }
        (spawned, pullback_fired)
    }
}
