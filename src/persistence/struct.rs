use super::*;

/// Persistent player preferences covering graphics, camera shake, audio volume, and rhythm guide.
#[derive(Clone, Copy, CustomDebug, Data, Deserialize, PartialEq, Serialize)]
pub struct GameSettings {
    /// Active visual fidelity tier.
    #[get(type(copy))]
    pub(crate) graphics_quality: GraphicsQuality,
    /// Whether trauma screen-shake is enabled.
    #[get(type(copy))]
    pub(crate) camera_shake: bool,
    /// Master procedural audio gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) audio_volume: f32,
    /// Global audio mute flag.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Whether the visual stride-rhythm timing arc is displayed around the boulder.
    #[get(type(copy))]
    pub(crate) rhythm_guide: bool,
}

/// Checksum-protected versioned outer wrapper serialized to platform storage.
#[derive(Clone, CustomDebug, Data, Deserialize, Serialize)]
pub struct SaveEnvelope {
    /// Schema format version (`SAVE_SCHEMA_VERSION`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// FNV-1a 64-bit integrity checksum over `payload_json`.
    #[get(type(copy))]
    pub(crate) checksum: u64,
    /// Canonical JSON encoding of [`SaveSnapshot`].
    pub(crate) payload_json: String,
}

/// Complete persistable game state covering current run, meta-progression, codex, and settings.
#[derive(Clone, CustomDebug, Data, Deserialize, Serialize)]
pub struct SaveSnapshot {
    /// Player economic portfolio, short hedges, and forged relics.
    pub(crate) portfolio: Portfolio,
    /// Live macroeconomic market state and ring history.
    pub(crate) market: MarketEngine,
    /// Climb physics, stamina, grip, weather, and milestones.
    pub(crate) flow: FlowEngine,
    /// Doctrines, Insight, Tragic Resolve, achievements, codex, and run history.
    pub(crate) prestige: PrestigeState,
    /// Player graphics, camera, and audio preferences.
    #[get(type(copy))]
    pub(crate) settings: GameSettings,
}

/// Cross-platform atomic save manager backed by `euv::KeyValueStore` with backup corruption fallback.
#[derive(Clone, CustomDebug, Data)]
pub struct SaveManager {
    /// Unified native/WASM persistent key-value store.
    pub(crate) store: KeyValueStore,
    /// Whether a valid resumable run save currently exists.
    #[get(type(copy))]
    pub(crate) has_saved_run: bool,
    /// Elapsed seconds since the previous periodic auto-save.
    #[get(type(copy))]
    pub(crate) autosave_accum: f32,
}
