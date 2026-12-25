/// Maximum pooled comet spark particles.
pub(crate) const VFX_MAX_PARTICLES: usize = 520;

/// Maximum pooled floating feedback labels.
pub(crate) const VFX_MAX_FLOATS: usize = 48;

/// Maximum pooled concentric shockwave rings.
pub(crate) const VFX_MAX_RINGS: usize = 28;

/// Maximum pooled jagged lightning bolts.
pub(crate) const VFX_MAX_BOLTS: usize = 18;

/// Fixed vertex count per zero-allocation lightning bolt polyline.
pub(crate) const VFX_BOLT_POINTS: usize = 8;

/// Maximum pooled magnetically homing Essence crystal orbs.
pub(crate) const VFX_MAX_COINS: usize = 96;

/// Maximum pooled dust plumes rising behind the boulder and Sisyphus.
pub(crate) const VFX_MAX_DUST: usize = 96;

/// Maximum pooled tumbling rock pebbles bouncing down the slope.
pub(crate) const VFX_MAX_PEBBLES: usize = 72;

/// Maximum pooled speed lines streaking across the arena during Surge and Flow.
pub(crate) const VFX_MAX_SPEED_LINES: usize = 40;

/// Deterministic initial PRNG seed for particle trajectories.
pub(crate) const VFX_INIT_SEED: u32 = 0x7A3C_91E5;
