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
    /// Single-hand mobile portrait layout with hero slope arena, switchable drawer, and bottom tab dock.
    MobilePortrait,
    /// Two-pane mobile landscape layout with left slope arena and right tabbed drawer.
    MobileLandscape,
}

/// Active lower/right drawer tab on mobile portrait and mobile landscape viewports.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MobileTab {
    /// Economic production factors and compound interest flywheel.
    #[default]
    Assets,
    /// Live Essence Index sparkline chart, long/short hedge trading, and active buffs.
    Market,
    /// Five philosophical doctrines, relics quick link, and Eternal Return ascension.
    Philosophy,
}

/// Active sub-tab inside the Ascension Codex & Statistics modal.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CodexTab {
    /// Six forgeable Mythic Relics and seven active synergy recipes.
    #[default]
    Relics,
    /// Twelve Steam-ready persistent achievements.
    Achievements,
    /// Eight classical philosophical aphorisms.
    Quotes,
    /// Lifetime telemetry statistics and recent Ascension Run History.
    Stats,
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
    /// Blazing horizon compass star emblem for Absurdism.
    Absurdism,
    /// Golden nectar chalice emblem for Hedonism.
    Hedonism,
    /// Eclipsed dark-sun ring emblem for Nihilism.
    Nihilism,
    /// Balanced twin-pan scale emblem for Pragmatism.
    Pragmatism,
    /// Crisp vector speaker with acoustic waves (`Sound: On`).
    SoundOn,
    /// Crisp vector speaker with mute slash (`Sound: Muted`).
    SoundOff,
    /// Radiant relic crown & codex emblem (`Codex & Relics`).
    Codex,
    /// Precision mechanical dial emblem (`Settings`).
    Settings,
    /// Inscribed open codex icon (`Guide / Help`).
    Guide,
    /// Twin champagne-gold pillars icon (`Pause`).
    Pause,
    /// Bespoke sculpted Atlas celestial sphere & marble cradle medallion (`ChalkOfAtlas`).
    RelicChalkOfAtlas,
    /// Bespoke sculpted feathered Hermes Talaria winged sandal medallion (`HermesSandals`).
    RelicHermesSandals,
    /// Bespoke sculpted crowned golden coin-ledger medallion (`MidasLedger`).
    RelicMidasLedger,
    /// Bespoke sculpted blazing Mediterranean beacon lantern medallion (`CamusLantern`).
    RelicCamusLantern,
    /// Bespoke sculpted fractured obsidian crescent mirror medallion (`AbyssalMirror`).
    RelicAbyssalMirror,
    /// Bespoke sculpted coiled Ouroboros sun-seal medallion (`OuroborosSeal`).
    RelicOuroborosSeal,
}

/// Active top-level UI screen mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiScreen {
    /// Monumental animated Olympus title screen.
    Title,
    /// Active interactive gameplay dashboard.
    Playing,
    /// Glassmorphic pause overlay.
    Paused,
    /// Three-discipline mechanics and hotkey guide.
    Help,
    /// Ascension Codex, Relic Forge, Achievements, and Run History modal.
    Codex,
    /// Graphics, camera shake, audio volume, and keybindings settings modal.
    Settings,
}

/// Interactive UI action emitted by clicking, tapping, or hotkey pressing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiAction {
    /// Continues the saved run (or starts fresh if none exists).
    ContinueOrStart,
    /// Starts a completely fresh run after clearing run progress.
    StartNewRun,
    /// Resumes active gameplay from any modal overlay.
    ResumeGame,
    /// Opens or closes the mechanics help guide.
    ToggleHelp,
    /// Opens or closes the Ascension Codex & Relic Forge modal.
    ToggleCodex,
    /// Switches the active sub-tab inside the Codex modal.
    SelectCodexTab(CodexTab),
    /// Opens or closes the Settings modal.
    ToggleSettings,
    /// Cycles graphics quality preset in Settings.
    CycleGraphicsQuality,
    /// Toggles camera trauma shake in Settings.
    ToggleCameraShake,
    /// Cycles master audio volume level in Settings.
    CycleAudioVolume,
    /// Toggles the visual stride rhythm guide arc in Settings.
    ToggleRhythmGuide,
    /// Triggers an immediate manual persistence flush.
    SaveNow,
    /// Opens the pause overlay.
    OpenPause,
    /// Toggles global procedural sound mute.
    ToggleMute,
    /// Returns to the animated title screen after saving.
    ReturnTitle,
    /// Switches the active mobile drawer tab.
    SelectMobileTab(MobileTab),
    /// Pushes the sculpted boulder once (or performs Desperate Catch during rollback).
    PushStone,
    /// Ignites Titan Surge overexertion when eligible.
    TriggerSurge,
    /// Banks the leveraged unbanked climb pot safely.
    CashOut,
    /// Purchases one unit of an economic asset.
    BuyAsset(AssetKind),
    /// Buys Gold Shards with half of liquid Essence.
    BuyShard,
    /// Liquidates all owned Gold Shards at current market price.
    SellShard,
    /// Opens a contrarian crash-hedge short or settles the active short hedge.
    ToggleShortHedge,
    /// Switches the active philosophical doctrine.
    SelectSchool(School),
    /// Forges a Mythic Relic using permanent Insight.
    ForgeRelic(RelicKind),
    /// Resolves the active philosophical dilemma (`true` = Choice A, `false` = Choice B).
    ChooseDilemma(bool),
    /// Triggers Eternal Return ascension when eligible.
    Ascend,
}
