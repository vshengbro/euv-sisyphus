use super::*;

/// Pre-baked `64x64` 2x2-supersampled RGBA8 procedural icon atlas shared in O(1) via `ImageBuffer`.
#[derive(Clone, CustomDebug, Getter)]
pub struct IconAtlas {
    /// Array of 13 supersampled RGBA8 icons indexed by [`IconKind::index`].
    pub(crate) icons: [ImageBuffer; ICON_COUNT],
}

/// Visual parameters for rendering the 24-facet round-brilliant Fate Crystal and guilloché astrolabe bezel.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub(crate) struct StoneVisual {
    /// Stone center coordinate in logical pixels.
    #[get(type(copy))]
    pub(crate) center: Point,
    /// Base stone radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
    /// Elapsed animation clock in seconds.
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    /// Squash-stretch impact kick in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) kick: f32,
    /// Whether golden Flow State is active.
    #[get(type(copy))]
    pub(crate) in_flow: bool,
    /// Active entropy collapse risk percentage (`0..25`).
    #[get(type(copy))]
    pub(crate) risk_pct: f64,
    /// Active combo count.
    #[get(type(copy))]
    pub(crate) combo: u32,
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
    /// Central Fate Crystal push-your-luck arena rectangle.
    #[get(type(copy))]
    pub(crate) center_panel: Rect,
    /// Right market column panel (desktop) or active drawer container (mobile).
    #[get(type(copy))]
    pub(crate) right_panel: Rect,
    /// Fate Crystal clickable center coordinate.
    #[get(type(copy))]
    pub(crate) orb_center: Point,
    /// Fate Crystal clickable radius.
    #[get(type(copy))]
    pub(crate) orb_radius: f32,
    /// Cash-out button rectangle.
    #[get(type(copy))]
    pub(crate) cashout_btn: Rect,
    /// Four economic asset purchase card rectangles.
    #[get(type(copy))]
    pub(crate) asset_btns: [Rect; 4],
    /// Four philosophical school switcher card rectangles.
    #[get(type(copy))]
    pub(crate) school_btns: [Rect; 4],
    /// Eternal Recurrence ascend button rectangle.
    #[get(type(copy))]
    pub(crate) ascend_btn: Rect,
    /// Buy Gold Shards button rectangle.
    #[get(type(copy))]
    pub(crate) buy_shard_btn: Rect,
    /// Sell Gold Shards button rectangle.
    #[get(type(copy))]
    pub(crate) sell_shard_btn: Rect,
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

/// Read-only frame snapshot passed to the artisanal safe-area HUD renderer.
#[derive(CustomDebug, Data)]
pub struct HudView<'a> {
    /// Active UI screen mode.
    #[get(type(copy))]
    pub(crate) screen: UiScreen,
    /// Active return screen when closing Help.
    #[get(type(copy))]
    pub(crate) help_return: UiScreen,
    /// Effective safe-area insets in logical pixels.
    #[get(type(copy))]
    pub(crate) safe_insets: SafeAreaInsets,
    /// Active mobile drawer tab.
    #[get(type(copy))]
    pub(crate) mobile_tab: MobileTab,
    /// Current pointer coordinates in logical pixels.
    #[get(type(copy))]
    pub(crate) pointer: Point,
    /// Elapsed animation clock in seconds.
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    /// Smoothed frame rate.
    #[get(type(copy))]
    pub(crate) fps: f32,
    /// Current global mute flag.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Current passive Essence income per second.
    #[get(type(copy))]
    pub(crate) passive_eps: f64,
    /// Fate Stone impact squash-stretch kick in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) impact_kick: f32,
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
    /// Pre-baked procedural icon atlas.
    pub(crate) icons: &'a IconAtlas,
    /// Live player portfolio reference.
    pub(crate) portfolio: &'a Portfolio,
    /// Live market engine reference.
    pub(crate) market: &'a MarketEngine,
    /// Live behavioral psychology engine reference.
    pub(crate) flow: &'a FlowEngine,
    /// Live philosophy and prestige state reference.
    pub(crate) prestige: &'a PrestigeState,
}
