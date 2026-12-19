use super::*;

/// Single 2D spark or velocity-aligned comet streak particle.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct SparkParticle {
    /// Horizontal viewport coordinate.
    #[get(type(copy))]
    pub(crate) x: f32,
    /// Vertical viewport coordinate.
    #[get(type(copy))]
    pub(crate) y: f32,
    /// Horizontal velocity in pixels per second.
    #[get(type(copy))]
    pub(crate) vx: f32,
    /// Vertical velocity in pixels per second.
    #[get(type(copy))]
    pub(crate) vy: f32,
    /// Elapsed lifetime in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total lifetime in seconds.
    #[get(type(copy))]
    pub(crate) lifetime: f32,
    /// Initial particle core radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
    /// Particle base color.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// Expanding concentric shockwave ring with customizable stroke thickness.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct ShockwaveRing {
    /// Horizontal center coordinate.
    #[get(type(copy))]
    pub(crate) x: f32,
    /// Vertical center coordinate.
    #[get(type(copy))]
    pub(crate) y: f32,
    /// Elapsed ring lifetime in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total ring duration in seconds.
    #[get(type(copy))]
    pub(crate) lifetime: f32,
    /// Maximum expansion radius in logical pixels.
    #[get(type(copy))]
    pub(crate) max_radius: f32,
    /// Base stroke width in logical pixels.
    #[get(type(copy))]
    pub(crate) thickness: f32,
    /// Ring base color.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// Jagged high-voltage lightning arc radiating across the arena on criticals and summits.
#[derive(Clone, CustomDebug, Data)]
pub struct LightningBolt {
    /// Polyline vertex points along the jagged arc.
    pub(crate) points: Vec<Point>,
    /// Elapsed arc age in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total arc lifetime in seconds.
    #[get(type(copy))]
    pub(crate) lifetime: f32,
    /// Core stroke thickness in logical pixels.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Outer glow color of the bolt.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// Magnetically homing Essence crystal orb that curves along a cubic Bezier path into the top ledger.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct HomingOrb {
    /// Starting horizontal coordinate.
    #[get(type(copy))]
    pub(crate) start_x: f32,
    /// Starting vertical coordinate.
    #[get(type(copy))]
    pub(crate) start_y: f32,
    /// Bezier control point horizontal coordinate.
    #[get(type(copy))]
    pub(crate) ctrl_x: f32,
    /// Bezier control point vertical coordinate.
    #[get(type(copy))]
    pub(crate) ctrl_y: f32,
    /// Target ledger horizontal coordinate.
    #[get(type(copy))]
    pub(crate) end_x: f32,
    /// Target ledger vertical coordinate.
    #[get(type(copy))]
    pub(crate) end_y: f32,
    /// Elapsed travel time in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total travel duration in seconds.
    #[get(type(copy))]
    pub(crate) duration: f32,
    /// Crystal radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
    /// Crystal glow color.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// Rising floating feedback number or banner label with elastic pop-in animation.
#[derive(Clone, CustomDebug, Data)]
pub struct FloatingLabel {
    /// Horizontal viewport coordinate.
    #[get(type(copy))]
    pub(crate) x: f32,
    /// Vertical viewport coordinate.
    #[get(type(copy))]
    pub(crate) y: f32,
    /// Vertical rise speed in logical pixels per second.
    #[get(type(copy))]
    pub(crate) vy: f32,
    /// Elapsed lifetime in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total lifetime in seconds.
    #[get(type(copy))]
    pub(crate) lifetime: f32,
    /// Target font size in logical points.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Display string content.
    pub(crate) text: String,
    /// Foreground text color.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// High-impact 2D VFX manager featuring comet sparks, shockwaves, lightning arcs, homing orbs, screen flash, and trauma shake.
#[derive(CustomDebug, Data)]
pub struct VfxEngine {
    /// Active velocity-aligned comet spark particles.
    pub(crate) particles: Vec<SparkParticle>,
    /// Active expanding shockwave rings.
    pub(crate) rings: Vec<ShockwaveRing>,
    /// Active jagged lightning bolts.
    pub(crate) bolts: Vec<LightningBolt>,
    /// Active magnetically homing Essence crystal orbs.
    pub(crate) orbs: Vec<HomingOrb>,
    /// Active elastic floating text labels.
    pub(crate) floats: Vec<FloatingLabel>,
    /// Screen shake trauma accumulator in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) trauma: f32,
    /// Full-viewport impact flash intensity in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) flash_alpha: f32,
    /// Full-viewport impact flash tint color.
    #[get(type(copy))]
    pub(crate) flash_color: Color,
    /// Fate Stone impact squash/kick impulse in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) impact_kick: f32,
    /// Ledger counter pulse when homing orbs arrive in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) ledger_pulse: f32,
    /// Elapsed visual clock for procedural animations.
    #[get(type(copy))]
    pub(crate) clock: f32,
    /// Deterministic PRNG seed for particle trajectories.
    #[get(type(copy))]
    pub(crate) seed: u32,
}
