use super::*;

/// Persistent philosophical school, prestige progression, active buffs, and dilemma state.
#[derive(CustomDebug, Data)]
pub struct PrestigeState {
    /// Completed Eternal Recurrence ascension count.
    #[get(type(copy))]
    pub(crate) ascensions: u32,
    /// Permanent Insight currency earned from ascensions, summits, and dilemmas.
    #[get(type(copy))]
    pub(crate) insight: u64,
    /// Currently adopted philosophical school.
    #[get(type(copy))]
    pub(crate) school: School,
    /// Permanent multiplicative yield bonus accumulated from utilitarian choices.
    #[get(type(copy))]
    pub(crate) permanent_yield_mult: f64,
    /// Currently displayed philosophical dilemma card, if any.
    #[get(type(copy))]
    pub(crate) active_dilemma: Option<DilemmaKind>,
    /// Countdown timer until the next dilemma card appears.
    #[get(type(copy))]
    pub(crate) dilemma_cooldown: f32,
    /// Rolling index cycling cleanly through all six dilemma cards.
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
    /// Total dilemmas resolved by the player.
    #[get(type(copy))]
    pub(crate) dilemmas_resolved: u32,
}
