use super::*;

/// Form-factor and safe-area simulation preset for desktop and mobile previews.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MobilePreviewMode {
    /// Standard wide desktop window using live OS/Web safe-area insets.
    #[default]
    Desktop,
    /// Mobile portrait preview (`390x844`) with simulated Dynamic Island and home-indicator insets.
    Portrait,
    /// Mobile landscape preview (`844x390`) with simulated side sensor-housing and home-bar insets.
    Landscape,
}

/// Responsive HUD layout topology selected from live viewport and safe-area dimensions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutMode {
    /// Full three-column desktop command dashboard.
    Desktop,
    /// Single-hand mobile portrait layout with hero Fate Crystal arena, switchable drawer, and bottom tab dock.
    MobilePortrait,
    /// Two-pane mobile landscape layout with left Fate Crystal arena and right tabbed drawer.
    MobileLandscape,
}

/// Active lower/right drawer tab on mobile portrait and mobile landscape viewports.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MobileTab {
    /// Economic production factors and compound interest flywheel.
    #[default]
    Assets,
    /// Live Essence Index sparkline chart, arbitrage trading, and active buffs.
    Market,
    /// Philosophical school stances and Eternal Recurrence ascension.
    Philosophy,
}

/// Pre-baked supersampled procedural medallion and HUD control icon identifiers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IconKind {
    /// Radiant faceted Essence star-gem medallion.
    Essence,
    /// Interlocking precision gear medallion for Labor.
    Labor,
    /// Ascending compound-growth bars and trend spear medallion for Capital.
    Capital,
    /// Classical pediment temple pillars medallion for Credit.
    Credit,
    /// Neural diamond circuit medallion for Algorithm.
    Algorithm,
    /// Fluted Doric marble column emblem for Stoicism.
    Stoicism,
    /// Golden nectar chalice emblem for Hedonism.
    Hedonism,
    /// Balanced twin-pan scale emblem for Utilitarianism.
    Utilitarianism,
    /// Blazing horizon compass star emblem for Existentialism.
    Existentialism,
    /// Crisp vector speaker with acoustic waves (`Sound: On`).
    SoundOn,
    /// Crisp vector speaker with mute slash (`Sound: Muted`).
    SoundOff,
    /// Inscribed open codex icon (`Guide / Help`).
    Guide,
    /// Twin champagne-gold pillars icon (`Pause`).
    Pause,
}

/// Active top-level UI screen mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiScreen {
    /// Animated cosmic title screen before entering play.
    Title,
    /// Active interactive gameplay dashboard.
    Playing,
    /// Glassmorphic pause overlay.
    Paused,
    /// Concise three-discipline mechanics and hotkey guide.
    Help,
}

/// Interactive UI action emitted by clicking or tapping HUD buttons, tabs, or overlays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiAction {
    /// Starts or resumes active gameplay from the title screen.
    StartGame,
    /// Resumes active gameplay from the pause overlay.
    ResumeGame,
    /// Opens or closes the mechanics help guide.
    ToggleHelp,
    /// Opens the pause overlay.
    OpenPause,
    /// Toggles global procedural sound mute.
    ToggleMute,
    /// Returns to the animated title screen.
    ReturnTitle,
    /// Switches the active mobile drawer tab.
    SelectMobileTab(MobileTab),
    /// Pushes the central Fate Stone once.
    PushStone,
    /// Banks the leveraged unbanked climb pot safely.
    CashOut,
    /// Purchases one unit of an economic asset.
    BuyAsset(AssetKind),
    /// Buys Gold Shards with half of liquid Essence.
    BuyShard,
    /// Liquidates all owned Gold Shards at current market price.
    SellShard,
    /// Switches the active philosophical school.
    SelectSchool(School),
    /// Resolves the active philosophical dilemma (`true` = Choice A, `false` = Choice B).
    ChooseDilemma(bool),
    /// Triggers Eternal Recurrence ascension when eligible.
    Ascend,
}
