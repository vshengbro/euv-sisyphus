use super::*;

/// Configurable visual effect and atmospheric rendering fidelity tier.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum GraphicsQuality {
    /// Full volumetric god-rays, rich embers/dust/debris, and dense parallax stars.
    #[default]
    High,
    /// Balanced god-rays and moderate particle density.
    Medium,
    /// Lightweight minimal particles optimized for battery and low-end GPUs.
    Low,
}

/// Diagnostic outcome returned when loading persisted game data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SaveLoadStatus {
    /// Loaded cleanly from the primary checksum-verified save slot.
    LoadedPrimary,
    /// Primary save was corrupted; automatically recovered from backup slot.
    RecoveredFromBackup,
    /// Migrated cleanly from a legacy un-enveloped v1 snapshot payload.
    MigratedFromV1,
    /// No prior save existed; initialized fresh state.
    EmptyDefault,
    /// Both primary and backup payloads were invalid; fell back safely to defaults.
    CorruptedFallback,
}
