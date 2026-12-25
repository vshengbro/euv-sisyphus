use super::*;

/// Zero-sized namespace exposing the Philosophical Codex aphorism catalog.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CodexCatalog;

/// Archived summary of a completed Eternal Return ascension run.
#[derive(Clone, Copy, CustomDebug, Data, Deserialize, PartialEq, Serialize)]
pub struct RunRecord {
    /// One-based ascension sequence index.
    #[get(type(copy))]
    pub(crate) ascension_num: u32,
    /// Primary philosophical doctrine held at ascension.
    #[get(type(copy))]
    pub(crate) school: School,
    /// Cumulative run Essence earned before ascending.
    #[get(type(copy))]
    pub(crate) run_essence: f64,
    /// Summits conquered during the run.
    #[get(type(copy))]
    pub(crate) summits: u32,
    /// Near-miss catches performed during the run.
    #[get(type(copy))]
    pub(crate) near_misses: u32,
    /// Duration of the run in seconds.
    #[get(type(copy))]
    pub(crate) play_secs: f32,
}

/// Persistent philosophical doctrine, prestige progression, buffs, achievements, and codex state.
#[derive(Clone, CustomDebug, Data, Deserialize, Serialize)]
pub struct PrestigeState {
    /// Completed Eternal Recurrence ascension count.
    #[get(type(copy))]
    pub(crate) ascensions: u32,
    /// Permanent Insight currency earned from ascensions, summits, and dilemmas.
    #[get(type(copy))]
    pub(crate) insight: u64,
    /// Permanent Tragic Resolve earned from catastrophic tumbles (`+4%` yield each).
    #[get(type(copy))]
    pub(crate) tragic_resolve: u64,
    /// Currently adopted philosophical doctrine.
    #[get(type(copy))]
    pub(crate) school: School,
    /// Permanent multiplicative yield bonus accumulated from philosophical choices.
    #[get(type(copy))]
    pub(crate) permanent_yield_mult: f64,
    /// Currently displayed philosophical dilemma card, if any.
    pub(crate) active_dilemma: Option<DilemmaKind>,
    /// Countdown timer until the next dilemma card appears.
    #[get(type(copy))]
    pub(crate) dilemma_cooldown: f32,
    /// Rolling index cycling cleanly through all ten dilemma cards.
    #[get(type(copy))]
    pub(crate) next_dilemma_idx: usize,
    /// Remaining seconds of guaranteed Golden Flow State buff.
    #[get(type(copy))]
    pub(crate) buff_flow_secs: f32,
    /// Remaining seconds of 3x Epicurean frenzy buff.
    #[get(type(copy))]
    pub(crate) buff_frenzy_secs: f32,
    /// Whether an Epicurean pullback is armed to fire when frenzy ends.
    #[get(type(copy))]
    pub(crate) frenzy_pullback_armed: bool,
    /// Remaining seconds of Zhuangzi passive 3.5x buff.
    #[get(type(copy))]
    pub(crate) buff_zen_secs: f32,
    /// Remaining seconds of Zhuangzi active 2.5x click buff.
    #[get(type(copy))]
    pub(crate) buff_active_secs: f32,
    /// Remaining seconds of Stoic downside market lock buff.
    #[get(type(copy))]
    pub(crate) buff_market_lock_secs: f32,
    /// Remaining seconds of Chaos doubled-volatility buff.
    #[get(type(copy))]
    pub(crate) buff_chaos_secs: f32,
    /// Remaining seconds of Rockslide collapse-immunity shield.
    #[get(type(copy))]
    pub(crate) buff_grip_shield_secs: f32,
    /// Total dilemmas resolved by the player.
    #[get(type(copy))]
    pub(crate) dilemmas_resolved: u32,
    /// Bitmask of unlocked [`AchievementId`] entries.
    #[get(type(copy))]
    pub(crate) achievement_mask: u32,
    /// Bitmask of discovered philosophical codex aphorisms.
    #[get(type(copy))]
    pub(crate) codex_mask: u16,
    /// Bitmask of philosophical schools adopted across lifetime play.
    #[get(type(copy))]
    pub(crate) schools_used_mask: u8,
    /// Cumulative active play duration across all runs in seconds.
    #[get(type(copy))]
    pub(crate) total_play_secs: f64,
    /// Elapsed active play duration for the current run in seconds.
    #[get(type(copy))]
    pub(crate) run_play_secs: f32,
    /// Archived summary records of the most recent ten ascensions.
    pub(crate) run_history: Vec<RunRecord>,
}
