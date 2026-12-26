use super::*;

/// Pre-baked `2x2`-supersampled procedural icon (`64x64`), sculpted zone boulder (`160x160`), 16-angle rotating boulder sheets (`512x512`), Gaussian glow sprite, and painterly volumetric cloud sheets shared in O(1).
#[derive(Clone, CustomDebug, Getter)]
pub struct IconAtlas {
    /// Array of 22 supersampled `64x64` RGBA8 icons indexed by [`IconKind::index`].
    pub(crate) icons: [ImageBuffer; ICON_COUNT],
    /// Array of 4 supersampled `160x160` RGBA8 physically shaded sculpted boulders per mountain zone.
    pub(crate) boulders: [ImageBuffer; BOULDER_ZONE_COUNT],
    /// Array of 4 pre-baked `512x512` `4x4` rotating normal-mapped boulder sprite sheets (16 angles per zone).
    pub(crate) boulder_sheets: [SpriteSheet; BOULDER_ZONE_COUNT],
    /// Pre-baked `128x128` smooth radial Gaussian glow sprite sheet for zero-banding sun bloom and auras.
    pub(crate) glow_sheet: SpriteSheet,
    /// Pre-baked `512x128` two-variant painterly cumulus cloud bank sprite sheet with lit undersides.
    pub(crate) cloud_sheet: SpriteSheet,
}

/// Precomputed title-screen safe-area geometry guaranteeing proportional hero diorama framing and card-contained buttons.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub(crate) struct TitleLayout {
    /// Top discipline pill badge rectangle.
    #[get(type(copy))]
    pub(crate) badge_rect: Rect,
    /// Bottom obsidian backdrop card strictly containing title copy and all menu buttons.
    #[get(type(copy))]
    pub(crate) card_rect: Rect,
    /// Horizontal inner padding inside `card_rect`.
    #[get(type(copy))]
    pub(crate) card_pad_x: f32,
    /// Diorama bounding rectangle spanning from below the badge to the bottom edge.
    #[get(type(copy))]
    pub(crate) diorama_rect: Rect,
    /// Hero boulder center coordinate framed cleanly above `card_rect`.
    #[get(type(copy))]
    pub(crate) orb_center: Point,
    /// Hero boulder radius scaled to prevent Sisyphus or the boulder from overlapping `card_rect`.
    #[get(type(copy))]
    pub(crate) orb_radius: f32,
    /// Main localized game title vertical anchor inside `card_rect`.
    #[get(type(copy))]
    pub(crate) title_y: f32,
    /// Main localized game title font size in logical points.
    #[get(type(copy))]
    pub(crate) title_font: f32,
    /// English monumental subtitle vertical anchor inside `card_rect`.
    #[get(type(copy))]
    pub(crate) title_en_y: f32,
    /// Localized feature or saved-run subtitle vertical anchor inside `card_rect`.
    #[get(type(copy))]
    pub(crate) subtitle_y: f32,
    /// Primary Continue/Start CTA button rectangle.
    #[get(type(copy))]
    pub(crate) primary_btn: Rect,
    /// Optional Start New Run secondary CTA rectangle.
    #[get(type(copy))]
    pub(crate) new_run_btn: Rect,
    /// Codex button rectangle.
    #[get(type(copy))]
    pub(crate) codex_btn: Rect,
    /// Settings button rectangle.
    #[get(type(copy))]
    pub(crate) settings_btn: Rect,
    /// Help guide button rectangle.
    #[get(type(copy))]
    pub(crate) help_btn: Rect,
}

/// Visual parameters for rendering the sculpted runic boulder, Sisyphus figure, and stride timing arc.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub(crate) struct StoneVisual {
    /// Boulder center coordinate in logical pixels.
    #[get(type(copy))]
    pub(crate) center: Point,
    /// Base boulder radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
    /// Elapsed animation clock in seconds.
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    /// Squash-stretch impact kick in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) kick: f32,
    /// Current cumulative boulder roll rotation angle in radians.
    #[get(type(copy))]
    pub(crate) boulder_rot: f32,
    /// Articulated Sisyphus stride animation phase in radians.
    #[get(type(copy))]
    pub(crate) stride_anim: f32,
    /// Rhythmic stride cadence phase in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) stride_phase: f32,
    /// Whether the stride rhythm timing guide is visible.
    #[get(type(copy))]
    pub(crate) show_rhythm_guide: bool,
    /// Whether the Chalk of Atlas widens the sweet-spot timing arc.
    #[get(type(copy))]
    pub(crate) wide_rhythm: bool,
    /// Active slope incline angle in degrees.
    #[get(type(copy))]
    pub(crate) slope_deg: f32,
    /// Active mountain zone controlling boulder material texture and rim tint.
    #[get(type(copy))]
    pub(crate) zone: MountainZone,
    /// Whether golden Flow State is active.
    #[get(type(copy))]
    pub(crate) in_flow: bool,
    /// Whether Titan Surge overdrive is active.
    #[get(type(copy))]
    pub(crate) in_surge: bool,
    /// Whether a dramatic rollback Desperate Catch is active.
    #[get(type(copy))]
    pub(crate) rollback_active: bool,
    /// Active rollback collapse risk percentage (`0..30`).
    #[get(type(copy))]
    pub(crate) risk_pct: f64,
    /// Active combo count.
    #[get(type(copy))]
    pub(crate) combo: u32,
    /// Count of permanently forged Mythic Relics driving progressive rune ignition (`0..=6`).
    #[get(type(copy))]
    pub(crate) relic_count: usize,
    /// Current continuous click momentum gauge in `[0.0, 1.0]` driving trailing arcs and exertion.
    #[get(type(copy))]
    pub(crate) momentum: f32,
}

/// Computed safe-area-bounded responsive geometry for desktop, mobile portrait, and mobile landscape HUDs.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct UiLayout {
    /// Active responsive layout topology.
    #[get(type(copy))]
    pub(crate) mode: LayoutMode,
    /// Safe-area-inset content envelope strictly inside hardware notches, islands, and gesture bars.
    #[get(type(copy))]
    pub(crate) safe_rect: Rect,
    /// Top ledger and quick-control bar rectangle.
    #[get(type(copy))]
    pub(crate) top_bar: Rect,
    /// Mobile segmented tab dock rectangle (off-screen on desktop).
    #[get(type(copy))]
    pub(crate) bottom_nav: Rect,
    /// Three mobile tab switcher button rectangles.
    #[get(type(copy))]
    pub(crate) mobile_tab_btns: [Rect; 3],
    /// Safe-area Essence medallion anchor targeted by homing crystal orbs.
    #[get(type(copy))]
    pub(crate) ledger_anchor: Point,
    /// Left column panel (desktop) or active drawer container (mobile).
    #[get(type(copy))]
    pub(crate) left_panel: Rect,
    /// Central monumental slope arena rectangle.
    #[get(type(copy))]
    pub(crate) center_panel: Rect,
    /// Right market column panel (desktop) or active drawer container (mobile).
    #[get(type(copy))]
    pub(crate) right_panel: Rect,
    /// Sculpted boulder clickable center coordinate.
    #[get(type(copy))]
    pub(crate) orb_center: Point,
    /// Sculpted boulder clickable radius.
    #[get(type(copy))]
    pub(crate) orb_radius: f32,
    /// Titan Surge button rectangle.
    #[get(type(copy))]
    pub(crate) surge_btn: Rect,
    /// Cash-out button rectangle.
    #[get(type(copy))]
    pub(crate) cashout_btn: Rect,
    /// Four economic asset purchase card rectangles.
    #[get(type(copy))]
    pub(crate) asset_btns: [Rect; 4],
    /// Five philosophical doctrine switcher card rectangles.
    #[get(type(copy))]
    pub(crate) school_btns: [Rect; 5],
    /// Eternal Return ascend button rectangle.
    #[get(type(copy))]
    pub(crate) ascend_btn: Rect,
    /// Buy Gold Shards button rectangle.
    #[get(type(copy))]
    pub(crate) buy_shard_btn: Rect,
    /// Sell Gold Shards button rectangle.
    #[get(type(copy))]
    pub(crate) sell_shard_btn: Rect,
    /// Toggle contrarian short-hedge button rectangle.
    #[get(type(copy))]
    pub(crate) short_hedge_btn: Rect,
    /// Right-panel quick open Relic Forge & Codex button rectangle.
    #[get(type(copy))]
    pub(crate) open_forge_btn: Rect,
    /// Top-bar Codex button rectangle.
    #[get(type(copy))]
    pub(crate) codex_btn: Rect,
    /// Top-bar Settings button rectangle.
    #[get(type(copy))]
    pub(crate) settings_btn: Rect,
    /// Top-bar mute button rectangle.
    #[get(type(copy))]
    pub(crate) mute_btn: Rect,
    /// Top-bar help button rectangle.
    #[get(type(copy))]
    pub(crate) help_btn: Rect,
    /// Top-bar pause button rectangle.
    #[get(type(copy))]
    pub(crate) pause_btn: Rect,
    /// Dilemma modal card container rectangle.
    #[get(type(copy))]
    pub(crate) dilemma_card: Rect,
    /// Dilemma choice A button rectangle.
    #[get(type(copy))]
    pub(crate) dilemma_a_btn: Rect,
    /// Dilemma choice B button rectangle.
    #[get(type(copy))]
    pub(crate) dilemma_b_btn: Rect,
}

/// Read-only frame snapshot passed to the monumental safe-area HUD renderer.
#[derive(CustomDebug, Data)]
pub struct HudView<'a> {
    /// Active UI screen mode.
    #[get(type(copy))]
    pub(crate) screen: UiScreen,
    /// Active return screen when closing overlays.
    #[get(type(copy))]
    pub(crate) help_return: UiScreen,
    /// Active Codex modal sub-tab.
    #[get(type(copy))]
    pub(crate) codex_tab: CodexTab,
    /// Whether a persisted resumable run exists for Title screen Continue button.
    #[get(type(copy))]
    pub(crate) has_saved_run: bool,
    /// Effective safe-area insets in logical pixels.
    #[get(type(copy))]
    pub(crate) safe_insets: SafeAreaInsets,
    /// Active mobile drawer tab.
    #[get(type(copy))]
    pub(crate) mobile_tab: MobileTab,
    /// Active player graphics, camera, and audio settings.
    #[get(type(copy))]
    pub(crate) settings: GameSettings,
    /// Current pointer coordinates in logical pixels.
    #[get(type(copy))]
    pub(crate) pointer: Point,
    /// Elapsed animation clock in seconds.
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    /// Smoothed frame rate.
    #[get(type(copy))]
    pub(crate) fps: f32,
    /// Current passive Essence income per second.
    #[get(type(copy))]
    pub(crate) passive_eps: f64,
    /// Active asset fractional discount from doctrine and synergies.
    #[get(type(copy))]
    pub(crate) asset_discount: f64,
    /// Fate Stone impact squash-stretch kick in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) impact_kick: f32,
    /// Dynamic camera zoom punch from Surge or crits.
    #[get(type(copy))]
    pub(crate) camera_zoom: f32,
    /// Top-left ledger arrival pulse in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) ledger_pulse: f32,
    /// Active Zeigarnik milestone caption.
    #[get(type(copy))]
    pub(crate) milestone_label: &'static str,
    /// Active Zeigarnik milestone completion ratio in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) milestone_frac: f32,
    /// Latest toast notification string.
    pub(crate) toast_text: &'a str,
    /// Remaining toast visibility timer in seconds.
    #[get(type(copy))]
    pub(crate) toast_timer: f32,
    /// Pre-baked procedural icon and boulder atlas.
    pub(crate) icons: &'a IconAtlas,
    /// Live player portfolio reference.
    pub(crate) portfolio: &'a Portfolio,
    /// Live market engine reference.
    pub(crate) market: &'a MarketEngine,
    /// Live behavioral psychology and slope-physics engine reference.
    pub(crate) flow: &'a FlowEngine,
    /// Live philosophy and prestige state reference.
    pub(crate) prestige: &'a PrestigeState,
    /// Smoothly interpolated visual boulder rotation angle in radians.
    #[get(type(copy))]
    pub(crate) display_boulder_rot: f32,
    /// Smoothly interpolated visual Sisyphus stride animation phase in radians.
    #[get(type(copy))]
    pub(crate) display_stride_anim: f32,
}
