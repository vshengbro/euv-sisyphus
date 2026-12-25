use super::*;

/// Behavioral psychology and slope-physics engine managing stride rhythm, stamina, grip, surge, weather, and rollback drama.
#[derive(Clone, CustomDebug, Data, Deserialize, Serialize)]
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
    /// Current Sisyphus physical stamina gauge in `[0.0, 100.0]`.
    #[get(type(copy))]
    pub(crate) stamina: f32,
    /// Current boulder-on-slope traction grip gauge in `[0.0, 100.0]`.
    #[get(type(copy))]
    pub(crate) grip: f32,
    /// Cyclic rhythmic stride cadence phase in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) stride_phase: f32,
    /// Consecutive Perfect Strides executed inside the rhythm sweet spot.
    #[get(type(copy))]
    pub(crate) stride_streak: u32,
    /// Highest consecutive Perfect Stride streak achieved.
    #[get(type(copy))]
    pub(crate) best_stride_streak: u32,
    /// Lifetime count of Perfect Strides.
    #[get(type(copy))]
    pub(crate) total_perfect_strides: u64,
    /// Remaining active Titan Surge duration in seconds.
    #[get(type(copy))]
    pub(crate) surge_secs: f32,
    /// Remaining cooldown before Titan Surge can be re-triggered in seconds.
    #[get(type(copy))]
    pub(crate) surge_cooldown: f32,
    /// Whether a dramatic rollback Desperate Catch window is currently active.
    #[get(type(copy))]
    pub(crate) rollback_active: bool,
    /// Remaining seconds to press Space and brace against a rollback tumble.
    #[get(type(copy))]
    pub(crate) rollback_timer: f32,
    /// Visual boulder tumble velocity down the slope during rollbacks.
    #[get(type(copy))]
    pub(crate) rollback_drop_vel: f32,
    /// Total successful Desperate Catch near-miss saves across lifetime play.
    #[get(type(copy))]
    pub(crate) total_near_miss_saves: u32,
    /// Current active mountain weather modifier.
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    /// Remaining seconds until the mountain weather shifts.
    #[get(type(copy))]
    pub(crate) weather_timer: f32,
    /// Visual cumulative boulder roll rotation angle in radians.
    #[get(type(copy))]
    pub(crate) boulder_rot: f32,
    /// Articulated Sisyphus stride animation phase in radians.
    #[get(type(copy))]
    pub(crate) sisyphus_stride_anim: f32,
    /// Cached mountain zone corresponding to current altitude.
    #[get(type(copy))]
    pub(crate) zone: MountainZone,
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
    /// Deterministic xorshift64 RNG state for PRD crits and rollback rolls.
    #[get(type(copy))]
    pub(crate) rng_state: u64,
}
