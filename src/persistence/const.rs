/// Current persisted save schema version.
pub const SAVE_SCHEMA_VERSION: u32 = 2;

/// Platform key-value store namespace for EuvSisyphus.
pub(crate) const SAVE_NAMESPACE: &str = "euv-sisyphus";

/// Primary key storing the latest checksum-verified save envelope.
pub(crate) const SAVE_KEY_PRIMARY: &str = "ledger_save_v2";

/// Backup key storing the previous verified save envelope for corruption recovery.
pub(crate) const SAVE_KEY_BACKUP: &str = "ledger_save_v2_bak";

/// Settings key storing player graphics, camera shake, and audio preferences.
pub(crate) const SAVE_KEY_SETTINGS: &str = "ledger_settings_v2";

/// Periodic auto-save cadence in seconds during active play.
pub(crate) const AUTOSAVE_INTERVAL_SECS: f32 = 10.0;

/// FNV-1a 64-bit initial offset basis.
pub(crate) const FNV1A_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;

/// FNV-1a 64-bit prime multiplier.
pub(crate) const FNV1A_PRIME: u64 = 0x0000_0100_0000_01B3;

/// Graphics preset label: High.
pub(crate) const QUALITY_HIGH_ZH: &str = "极高画质";

/// Graphics preset label: Medium.
pub(crate) const QUALITY_MED_ZH: &str = "均衡画质";

/// Graphics preset label: Low.
pub(crate) const QUALITY_LOW_ZH: &str = "节能流畅";

/// Error message when envelope checksum verification fails.
pub(crate) const ERR_CHECKSUM_MISMATCH: &str = "save checksum verification failed";

/// Error message when save schema version is unsupported.
pub(crate) const ERR_UNSUPPORTED_SCHEMA: &str = "unsupported save schema version";
