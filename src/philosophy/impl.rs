use super::*;

/// Inherent implementation of [`School`].
impl School {
    /// Returns all five philosophical doctrines in UI display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 5]` - Ordered array of all five doctrines.
    pub const fn all() -> [Self; 5] {
        [
            Self::Stoicism,
            Self::Absurdism,
            Self::Hedonism,
            Self::Nihilism,
            Self::Pragmatism,
        ]
    }

    /// Returns the bitmask flag identifying this doctrine.
    ///
    /// # Returns
    ///
    /// - `u8` - Single-bit mask in `1..=16`.
    pub const fn bit(self) -> u8 {
        match self {
            Self::Stoicism => 1 << 0,
            Self::Absurdism => 1 << 1,
            Self::Hedonism => 1 << 2,
            Self::Nihilism => 1 << 3,
            Self::Pragmatism => 1 << 4,
        }
    }

    /// Returns the localized Chinese name of the doctrine.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Doctrine name in Simplified Chinese.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Stoicism => SCHOOL_STOIC_NAME_ZH,
            Self::Absurdism => SCHOOL_ABSURD_NAME_ZH,
            Self::Hedonism => SCHOOL_HEDON_NAME_ZH,
            Self::Nihilism => SCHOOL_NIHIL_NAME_ZH,
            Self::Pragmatism => SCHOOL_PRAG_NAME_ZH,
        }
    }

    /// Returns the concise Chinese mechanical bonus summary for the doctrine.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Bonus description.
    pub const fn desc_zh(self) -> &'static str {
        match self {
            Self::Stoicism => SCHOOL_STOIC_DESC_ZH,
            Self::Absurdism => SCHOOL_ABSURD_DESC_ZH,
            Self::Hedonism => SCHOOL_HEDON_DESC_ZH,
            Self::Nihilism => SCHOOL_NIHIL_DESC_ZH,
            Self::Pragmatism => SCHOOL_PRAG_DESC_ZH,
        }
    }

    /// Returns the localized Chinese strategic trade-off note for the doctrine.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Trade-off description.
    pub const fn tradeoff_zh(self) -> &'static str {
        match self {
            Self::Stoicism => SCHOOL_STOIC_TRADEOFF_ZH,
            Self::Absurdism => SCHOOL_ABSURD_TRADEOFF_ZH,
            Self::Hedonism => SCHOOL_HEDON_TRADEOFF_ZH,
            Self::Nihilism => SCHOOL_NIHIL_TRADEOFF_ZH,
            Self::Pragmatism => SCHOOL_PRAG_TRADEOFF_ZH,
        }
    }

    /// Returns the UI accent color associated with this doctrine.
    ///
    /// # Returns
    ///
    /// - `Color` - Doctrine highlight color.
    pub const fn color(self) -> Color {
        match self {
            Self::Stoicism => Color::rgba(116, 198, 255, 255),
            Self::Absurdism => Color::rgba(255, 206, 84, 255),
            Self::Hedonism => Color::rgba(255, 134, 178, 255),
            Self::Nihilism => Color::rgba(196, 136, 255, 255),
            Self::Pragmatism => Color::rgba(92, 232, 152, 255),
        }
    }
}

/// Inherent implementation of [`DilemmaKind`].
impl DilemmaKind {
    /// Returns all ten philosophical paradoxes and mountain encounters in rotation order.
    ///
    /// # Returns
    ///
    /// - `[Self; 10]` - Ordered dilemma list.
    pub const fn all() -> [Self; 10] {
        [
            Self::Trolley,
            Self::Epicurus,
            Self::StoicControl,
            Self::Nietzsche,
            Self::PascalWager,
            Self::Zhuangzi,
            Self::GodsBargain,
            Self::RockslideOmen,
            Self::RivalEcho,
            Self::ExistentialTemptation,
        ]
    }

    /// Returns localized `(title, description, choice_a, choice_b)` strings for the dilemma card.
    ///
    /// # Returns
    ///
    /// - `(&'static str, &'static str, &'static str, &'static str)` - Card text tuple.
    pub const fn copy_zh(self) -> (&'static str, &'static str, &'static str, &'static str) {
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
            Self::GodsBargain => (
                DIL_GODS_TITLE_ZH,
                DIL_GODS_DESC_ZH,
                DIL_GODS_A_ZH,
                DIL_GODS_B_ZH,
            ),
            Self::RockslideOmen => (
                DIL_ROCKSLIDE_TITLE_ZH,
                DIL_ROCKSLIDE_DESC_ZH,
                DIL_ROCKSLIDE_A_ZH,
                DIL_ROCKSLIDE_B_ZH,
            ),
            Self::RivalEcho => (
                DIL_RIVAL_TITLE_ZH,
                DIL_RIVAL_DESC_ZH,
                DIL_RIVAL_A_ZH,
                DIL_RIVAL_B_ZH,
            ),
            Self::ExistentialTemptation => (
                DIL_TEMPT_TITLE_ZH,
                DIL_TEMPT_DESC_ZH,
                DIL_TEMPT_A_ZH,
                DIL_TEMPT_B_ZH,
            ),
        }
    }
}

/// Inherent implementation of [`AchievementId`].
impl AchievementId {
    /// Returns all twelve achievements in display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 12]` - Complete achievement list.
    pub const fn all() -> [Self; 12] {
        [
            Self::FirstClimb,
            Self::PerfectRhythm,
            Self::FlowAwakened,
            Self::NearMissSavior,
            Self::MarketWolf,
            Self::ContrarianSage,
            Self::SummitConqueror,
            Self::RelicBearer,
            Self::SynergyMaster,
            Self::PhilosopherKing,
            Self::EternalReturn,
            Self::OlympusLegend,
        ]
    }

    /// Returns the bitmask flag for this achievement.
    ///
    /// # Returns
    ///
    /// - `u32` - Single-bit achievement flag.
    pub const fn bit(self) -> u32 {
        match self {
            Self::FirstClimb => 1 << 0,
            Self::PerfectRhythm => 1 << 1,
            Self::FlowAwakened => 1 << 2,
            Self::NearMissSavior => 1 << 3,
            Self::MarketWolf => 1 << 4,
            Self::ContrarianSage => 1 << 5,
            Self::SummitConqueror => 1 << 6,
            Self::RelicBearer => 1 << 7,
            Self::SynergyMaster => 1 << 8,
            Self::PhilosopherKing => 1 << 9,
            Self::EternalReturn => 1 << 10,
            Self::OlympusLegend => 1 << 11,
        }
    }

    /// Returns the localized Chinese achievement title.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Achievement title.
    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::FirstClimb => ACH_FIRST_CLIMB_TITLE,
            Self::PerfectRhythm => ACH_PERFECT_RHYTHM_TITLE,
            Self::FlowAwakened => ACH_FLOW_AWAKENED_TITLE,
            Self::NearMissSavior => ACH_NEARMISS_TITLE,
            Self::MarketWolf => ACH_MARKET_WOLF_TITLE,
            Self::ContrarianSage => ACH_CONTRARIAN_TITLE,
            Self::SummitConqueror => ACH_SUMMIT_TITLE,
            Self::RelicBearer => ACH_RELIC_TITLE,
            Self::SynergyMaster => ACH_SYNERGY_TITLE,
            Self::PhilosopherKing => ACH_POLYMATH_TITLE,
            Self::EternalReturn => ACH_ASCEND_TITLE,
            Self::OlympusLegend => ACH_LEGEND_TITLE,
        }
    }

    /// Returns the localized Chinese unlock requirement description.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Requirement summary.
    pub const fn desc_zh(self) -> &'static str {
        match self {
            Self::FirstClimb => ACH_FIRST_CLIMB_DESC,
            Self::PerfectRhythm => ACH_PERFECT_RHYTHM_DESC,
            Self::FlowAwakened => ACH_FLOW_AWAKENED_DESC,
            Self::NearMissSavior => ACH_NEARMISS_DESC,
            Self::MarketWolf => ACH_MARKET_WOLF_DESC,
            Self::ContrarianSage => ACH_CONTRARIAN_DESC,
            Self::SummitConqueror => ACH_SUMMIT_DESC,
            Self::RelicBearer => ACH_RELIC_DESC,
            Self::SynergyMaster => ACH_SYNERGY_DESC,
            Self::PhilosopherKing => ACH_POLYMATH_DESC,
            Self::EternalReturn => ACH_ASCEND_DESC,
            Self::OlympusLegend => ACH_LEGEND_DESC,
        }
    }

    /// Tests whether `id` is unlocked inside `mask`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Achievement bitmask.
    /// - `Self` - Target achievement.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when already unlocked.
    pub const fn is_unlocked(mask: u32, id: Self) -> bool {
        (mask & id.bit()) != 0
    }

    /// Unlocks `id` in `mask` and returns `(next_mask, newly_unlocked)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Existing achievement bitmask.
    /// - `Self` - Achievement to unlock.
    ///
    /// # Returns
    ///
    /// - `(u32, bool)` - Updated bitmask and whether this call newly unlocked it.
    pub const fn unlock(mask: u32, id: Self) -> (u32, bool) {
        let already: bool = Self::is_unlocked(mask, id);
        (mask | id.bit(), !already)
    }

    /// Counts the total number of unlocked achievements inside `mask`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Achievement bitmask.
    ///
    /// # Returns
    ///
    /// - `u32` - Unlocked achievement count.
    pub const fn count_unlocked(mask: u32) -> u32 {
        (mask & 0x0FFF).count_ones()
    }
}

/// Inherent implementation of [`CodexCatalog`].
impl CodexCatalog {
    /// Returns total philosophical aphorisms in the codex.
    ///
    /// # Returns
    ///
    /// - `usize` - Entry count.
    pub const fn count() -> usize {
        CODEX_ENTRIES.len()
    }

    /// Retrieves `(author, work_title, aphorism)` for `idx`, clamping to valid range.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based codex index.
    ///
    /// # Returns
    ///
    /// - `(&'static str, &'static str, &'static str)` - Author, source title, and quote.
    pub const fn entry(idx: usize) -> (&'static str, &'static str, &'static str) {
        let safe_idx: usize = if idx < CODEX_ENTRIES.len() {
            idx
        } else {
            CODEX_ENTRIES.len() - 1
        };
        CODEX_ENTRIES[safe_idx]
    }
}

/// Inherent implementation of [`PrestigeState`].
impl PrestigeState {
    /// Creates an initial philosophical state starting in Stoicism with starter codex entry.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized prestige and philosophy state.
    pub fn create() -> Self {
        Self {
            ascensions: 0,
            insight: 0,
            tragic_resolve: 0,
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
            buff_grip_shield_secs: 0.0,
            dilemmas_resolved: 0,
            achievement_mask: 0,
            codex_mask: 1 << 0,
            schools_used_mask: School::Stoicism.bit(),
            total_play_secs: 0.0,
            run_play_secs: 0.0,
            run_history: Vec::with_capacity(MAX_RUN_HISTORY),
        }
    }

    /// Adopts a philosophical doctrine and records its usage in lifetime history.
    ///
    /// # Arguments
    ///
    /// - `School` - Doctrine to adopt.
    pub fn adopt_school(&mut self, school: School) {
        self.set_school(school);
        let mask: u8 = self.get_schools_used_mask() | school.bit();
        self.set_schools_used_mask(mask);
        let codex_bit: u16 = match school {
            School::Stoicism => 1 << 1,
            School::Absurdism => 1 << 0,
            School::Hedonism => 1 << 3,
            School::Nihilism => 1 << 2,
            School::Pragmatism => 1 << 7,
        };
        self.set_codex_mask(self.get_codex_mask() | codex_bit);
    }

    /// Credits permanent Tragic Resolve earned from tumbles and unlocks Seneca's codex aphorism.
    ///
    /// # Arguments
    ///
    /// - `u64` - Tragic Resolve increment.
    pub fn record_tumble_resolve(&mut self, amount: u64) {
        if amount == 0 {
            return;
        }
        self.set_tragic_resolve(self.get_tragic_resolve().saturating_add(amount));
        self.set_codex_mask(self.get_codex_mask() | (1 << 5));
    }

    /// Appends a completed run summary while capping history to the latest ten ascensions.
    ///
    /// # Arguments
    ///
    /// - `RunRecord` - Completed run summary record.
    pub fn record_run_history(&mut self, record: RunRecord) {
        let hist: &mut Vec<RunRecord> = self.get_mut_run_history();
        if hist.len() >= MAX_RUN_HISTORY {
            let _: RunRecord = hist.remove(0);
        }
        hist.push(record);
    }

    /// Computes the global output multiplier from Insight, Tragic Resolve, achievements, and permanent bonuses.
    ///
    /// # Returns
    ///
    /// - `f64` - Global multiplier (`>= 1.0`).
    pub fn global_multiplier(&self) -> f64 {
        let insight_bonus: f64 = (self.get_insight() as f64) * 0.45;
        let resolve_bonus: f64 = (self.get_tragic_resolve() as f64) * 0.04;
        let ach_bonus: f64 =
            (AchievementId::count_unlocked(self.get_achievement_mask()) as f64) * 0.03;
        (1.0 + insight_bonus + resolve_bonus + ach_bonus) * self.get_permanent_yield_mult()
    }

    /// Computes how many Insight points an Eternal Return ascension would currently yield.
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
        let school_mult: f64 = if self.get_school() == School::Absurdism {
            2.0
        } else {
            1.0
        };
        (base * school_mult).round() as u64
    }

    /// Executes an Eternal Return ascension if pending Insight is positive.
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
        self.set_run_play_secs(0.0);
        self.set_codex_mask(self.get_codex_mask() | (1 << 2) | (1 << 4));
        gain
    }

    /// Evaluates all twelve achievement conditions and unlocks newly earned entries and codex pages.
    ///
    /// # Arguments
    ///
    /// - `&FlowEngine` - Live climb and psychology state.
    /// - `&Portfolio` - Live economic and relic state.
    ///
    /// # Returns
    ///
    /// - `Vec<AchievementId>` - Newly unlocked achievements during this evaluation.
    pub fn evaluate_achievements(
        &mut self,
        flow: &FlowEngine,
        portfolio: &Portfolio,
    ) -> Vec<AchievementId> {
        let mut unlocked_now: Vec<AchievementId> = Vec::new();
        let mut mask: u32 = self.get_achievement_mask();
        let active_synergies: usize =
            SynergyKind::count_active(self.get_school(), portfolio.get_relic_mask());
        let checks: [(AchievementId, bool); 12] = [
            (AchievementId::FirstClimb, flow.get_total_pushes() >= 10),
            (
                AchievementId::PerfectRhythm,
                flow.get_best_stride_streak() >= 5,
            ),
            (AchievementId::FlowAwakened, flow.get_ever_flowed()),
            (
                AchievementId::NearMissSavior,
                flow.get_total_near_miss_saves() >= 1,
            ),
            (
                AchievementId::MarketWolf,
                portfolio.get_total_arbitrage_profit() >= 500.0,
            ),
            (
                AchievementId::ContrarianSage,
                portfolio.get_total_trades_executed() >= 3,
            ),
            (
                AchievementId::SummitConqueror,
                flow.get_total_summits() >= 1,
            ),
            (
                AchievementId::RelicBearer,
                portfolio.owned_relic_count() >= 1,
            ),
            (AchievementId::SynergyMaster, active_synergies >= 2),
            (
                AchievementId::PhilosopherKing,
                (self.get_schools_used_mask() & 0x1F).count_ones() >= 5,
            ),
            (AchievementId::EternalReturn, self.get_ascensions() >= 1),
            (
                AchievementId::OlympusLegend,
                flow.get_total_summits() >= 5 || self.get_ascensions() >= 3,
            ),
        ];
        for (ach, cond) in checks {
            if cond {
                let (next_mask, is_new): (u32, bool) = AchievementId::unlock(mask, ach);
                mask = next_mask;
                if is_new {
                    unlocked_now.push(ach);
                }
            }
        }
        self.set_achievement_mask(mask);
        if portfolio.get_total_arbitrage_profit() > 1.0 {
            self.set_codex_mask(self.get_codex_mask() | (1 << 6));
        }
        unlocked_now
    }

    /// Advances active philosophical buff timers, play clock, and spawns periodic dilemma cards.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    ///
    /// # Returns
    ///
    /// - `(bool, bool)` - `(dilemma_spawned, frenzy_pullback_fired)`.
    pub fn tick(&mut self, dt: f32) -> (bool, bool) {
        self.set_total_play_secs(self.get_total_play_secs() + f64::from(dt));
        self.set_run_play_secs(self.get_run_play_secs() + dt);
        self.set_buff_flow_secs((self.get_buff_flow_secs() - dt).max(0.0));
        self.set_buff_zen_secs((self.get_buff_zen_secs() - dt).max(0.0));
        self.set_buff_active_secs((self.get_buff_active_secs() - dt).max(0.0));
        self.set_buff_market_lock_secs((self.get_buff_market_lock_secs() - dt).max(0.0));
        self.set_buff_chaos_secs((self.get_buff_chaos_secs() - dt).max(0.0));
        self.set_buff_grip_shield_secs((self.get_buff_grip_shield_secs() - dt).max(0.0));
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
        if self.try_get_active_dilemma().is_none() {
            let cd: f32 = self.get_dilemma_cooldown() - dt;
            if cd <= 0.0 {
                let all: [DilemmaKind; 10] = DilemmaKind::all();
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
