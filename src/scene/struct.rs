use super::*;

/// Top-level playable game scene wiring psychology, economics, philosophy, VFX, audio, safe-area layout, and UI.
#[derive(CustomDebug, Data)]
pub struct SisyphusScene {
    /// Active top-level UI screen mode.
    #[get(type(copy))]
    pub(crate) screen: UiScreen,
    /// Screen to restore when closing the Help modal.
    #[get(type(copy))]
    pub(crate) help_return: UiScreen,
    /// Active mobile form-factor and safe-area simulation preset.
    #[get(type(copy))]
    pub(crate) preview_mode: MobilePreviewMode,
    /// Active lower/right drawer tab on mobile portrait and landscape layouts.
    #[get(type(copy))]
    pub(crate) mobile_tab: MobileTab,
    /// Optional live OS or browser safe-area signal bound from `App::safe_area_signal()`.
    #[get(type(copy))]
    pub(crate) safe_area_signal: Option<Signal<SafeAreaInsets>>,
    /// Cached effective safe-area insets for the current frame.
    #[get(type(copy))]
    pub(crate) safe_insets: SafeAreaInsets,
    /// Pre-baked `64x64` supersampled procedural medallion and HUD icon atlas.
    pub(crate) icons: IconAtlas,
    /// Player economic portfolio and asset ledger.
    pub(crate) portfolio: Portfolio,
    /// Live macroeconomic Essence Index engine.
    pub(crate) market: MarketEngine,
    /// Behavioral psychology flow and push-your-luck engine.
    pub(crate) flow: FlowEngine,
    /// Philosophical schools, dilemmas, and Eternal Recurrence prestige state.
    pub(crate) prestige: PrestigeState,
    /// Procedural spark, shockwave, lightning, homing orb, and floating label VFX engine.
    pub(crate) vfx: VfxEngine,
    /// Stereo procedural audio synthesizer with dynamic ambience and Schroeder reverb.
    pub(crate) sound: SoundEngine,
    /// Global audio mute flag mirrored for HUD rendering.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Elapsed wall-clock animation time in seconds.
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    /// Remaining hit-stop impact freeze duration in seconds.
    #[get(type(copy))]
    pub(crate) hitstop_secs: f32,
    /// Accumulator for emitting passive Essence crystal streams from owned assets.
    #[get(type(copy))]
    pub(crate) passive_orb_accum: f32,
    /// Last known logical viewport width.
    #[get(type(copy))]
    pub(crate) vp_w: f32,
    /// Last known logical viewport height.
    #[get(type(copy))]
    pub(crate) vp_h: f32,
    /// Last observed pointer coordinate in logical pixels.
    #[get(type(copy))]
    pub(crate) pointer: Point,
    /// Smoothed frame rate for top telemetry display.
    #[get(type(copy))]
    pub(crate) fps: f32,
    /// Cached passive Essence income per second.
    #[get(type(copy))]
    pub(crate) passive_eps: f64,
    /// Active Zeigarnik milestone caption.
    #[get(type(copy))]
    pub(crate) milestone_label: &'static str,
    /// Active Zeigarnik milestone completion ratio.
    #[get(type(copy))]
    pub(crate) milestone_frac: f32,
    /// Current transient toast banner text.
    pub(crate) toast_text: String,
    /// Remaining visibility time for the toast banner in seconds.
    #[get(type(copy))]
    pub(crate) toast_timer: f32,
    /// Deterministic PRNG state for Pascal's Wager coin flip.
    #[get(type(copy))]
    pub(crate) rng_state: u64,
    /// Whether a horizontal tab-swipe gesture is currently active.
    #[get(type(copy))]
    pub(crate) swipe_active: bool,
    /// X coordinate where the active swipe gesture started.
    #[get(type(copy))]
    pub(crate) swipe_start_x: f32,
    /// Y coordinate where the active swipe gesture started.
    #[get(type(copy))]
    pub(crate) swipe_start_y: f32,
}
