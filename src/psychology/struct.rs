use super::*;

/// Behavioral psychology engine managing Variable-Ratio crits, Flow State, and Push-Your-Luck climb.
#[derive(CustomDebug, Data)]
pub struct FlowEngine {
    /// Current climb altitude in `[0.0, 100.0]`.
    #[get(type(copy))]
    pub(crate) altitude: f32,
    /// Unbanked Essence pot multiplied by altitude tier when cashed out.
    #[get(type(copy))]
    pub(crate) pending_pot: f64,
    /// Continuous click momentum gauge in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) momentum: f32,
    /// Active combo counter incrementing on rapid pushes.
    #[get(type(copy))]
    pub(crate) combo: u32,
    /// Exponentially smoothed clicks-per-second measure for Flow Channel detection.
    #[get(type(copy))]
    pub(crate) cps_ema: f32,
    /// Elapsed seconds since the previous push click.
    #[get(type(copy))]
    pub(crate) idle_secs: f32,
    /// Consecutive non-crit pushes used by Pseudo-Random Distribution (PRD).
    #[get(type(copy))]
    pub(crate) prd_miss_streak: u32,
    /// Whether the player is currently inside the golden Flow State channel.
    #[get(type(copy))]
    pub(crate) in_flow: bool,
    /// Total stone pushes across the session.
    #[get(type(copy))]
    pub(crate) total_pushes: u64,
    /// Total successful cash-outs across the session.
    #[get(type(copy))]
    pub(crate) total_cashouts: u32,
    /// Total summit conquests across the session.
    #[get(type(copy))]
    pub(crate) total_summits: u32,
    /// Total entropy collapses suffered across the session.
    #[get(type(copy))]
    pub(crate) total_collapses: u32,
    /// Whether the player has ever entered Flow State.
    #[get(type(copy))]
    pub(crate) ever_flowed: bool,
    /// Completed Zeigarnik milestone stage in `0..=7`.
    #[get(type(copy))]
    pub(crate) milestone_stage: u8,
    /// Visual pulse animation factor in `[0.0, 1.0]` triggered on push.
    #[get(type(copy))]
    pub(crate) stone_pulse: f32,
    /// Deterministic xorshift64 RNG state for PRD crits and collapse rolls.
    #[get(type(copy))]
    pub(crate) rng_state: u64,
}
