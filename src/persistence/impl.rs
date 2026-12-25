use super::*;

/// Default implementation of [`GameSettings`].
impl Default for GameSettings {
    /// Returns balanced Steam-ready defaults (`High` graphics, camera shake enabled, 85% volume).
    ///
    /// # Returns
    ///
    /// - `Self` - Default player settings.
    fn default() -> Self {
        Self {
            graphics_quality: GraphicsQuality::High,
            camera_shake: true,
            audio_volume: 0.85,
            muted: false,
            rhythm_guide: true,
        }
    }
}

/// Inherent implementation of [`GraphicsQuality`].
impl GraphicsQuality {
    /// Cycles through High -> Medium -> Low -> High.
    ///
    /// # Returns
    ///
    /// - `Self` - Next graphics quality preset.
    pub const fn next(self) -> Self {
        match self {
            Self::High => Self::Medium,
            Self::Medium => Self::Low,
            Self::Low => Self::High,
        }
    }

    /// Returns the localized Chinese label for this quality tier.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Quality label.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::High => QUALITY_HIGH_ZH,
            Self::Medium => QUALITY_MED_ZH,
            Self::Low => QUALITY_LOW_ZH,
        }
    }

    /// Returns the particle spawn scale factor for this quality tier.
    ///
    /// # Returns
    ///
    /// - `f32` - Multiplier in `(0.0, 1.0]`.
    pub const fn particle_scale(self) -> f32 {
        match self {
            Self::High => 1.0,
            Self::Medium => 0.62,
            Self::Low => 0.32,
        }
    }
}

/// Inherent implementation of [`SaveSnapshot`].
impl SaveSnapshot {
    /// Constructs a fresh initial save snapshot using the provided player settings.
    ///
    /// # Arguments
    ///
    /// - `GameSettings` - Active player settings to attach.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean initial run snapshot.
    pub fn fresh_default(settings: GameSettings) -> Self {
        Self {
            portfolio: Portfolio::create(),
            market: MarketEngine::create(),
            flow: FlowEngine::create(),
            prestige: PrestigeState::create(),
            settings,
        }
    }

    /// Sanitizes loaded floating-point fields against NaN, Infinity, or out-of-range corruption.
    pub fn sanitize(&mut self) {
        let port: &mut Portfolio = self.get_mut_portfolio();
        if !port.get_essence().is_finite() || port.get_essence() < 0.0 {
            port.set_essence(0.0);
        }
        if !port.get_run_essence().is_finite() || port.get_run_essence() < 0.0 {
            port.set_run_essence(0.0);
        }
        if !port.get_lifetime_essence().is_finite() || port.get_lifetime_essence() < 0.0 {
            port.set_lifetime_essence(0.0);
        }
        if !port.get_shards().is_finite() || port.get_shards() < 0.0 {
            port.set_shards(0.0);
        }
        if !port.get_short_stake().is_finite() || port.get_short_stake() < 0.0 {
            port.set_short_stake(0.0);
        }
        let mkt: &mut MarketEngine = self.get_mut_market();
        if !mkt.get_price().is_finite() {
            mkt.set_price(MARKET_INIT_PRICE);
        } else {
            mkt.set_price(mkt.get_price().clamp(MARKET_MIN_PRICE, MARKET_MAX_PRICE));
        }
        if mkt.get_history().len() != MARKET_HISTORY_LEN {
            let p: f64 = mkt.get_price();
            let hist: &mut VecDeque<f64> = mkt.get_mut_history();
            hist.clear();
            for _ in 0..MARKET_HISTORY_LEN {
                hist.push_back(p);
            }
        }
        let flow: &mut FlowEngine = self.get_mut_flow();
        let alt: f32 = if flow.get_altitude().is_finite() {
            flow.get_altitude().clamp(0.0, 99.9)
        } else {
            0.0
        };
        flow.set_altitude(alt);
        flow.set_zone(MountainZone::from_altitude(alt));
        flow.set_stamina(if flow.get_stamina().is_finite() {
            flow.get_stamina().clamp(0.0, MAX_GAUGE_VALUE)
        } else {
            MAX_GAUGE_VALUE
        });
        flow.set_grip(if flow.get_grip().is_finite() {
            flow.get_grip().clamp(0.0, MAX_GAUGE_VALUE)
        } else {
            MAX_GAUGE_VALUE
        });
        flow.set_rollback_active(false);
        flow.set_rollback_timer(0.0);
        let pres: &mut PrestigeState = self.get_mut_prestige();
        if !pres.get_permanent_yield_mult().is_finite() || pres.get_permanent_yield_mult() < 1.0 {
            pres.set_permanent_yield_mult(1.0);
        }
        let mut settings: GameSettings = self.get_settings();
        if !settings.get_audio_volume().is_finite() {
            settings.set_audio_volume(0.85);
        } else {
            settings.set_audio_volume(settings.get_audio_volume().clamp(0.0, 1.0));
        }
        self.set_settings(settings);
    }
}

/// Inherent implementation of [`SaveManager`].
impl SaveManager {
    /// Opens the platform-default cross-platform persistent store (atomic JSON on native, `localStorage` on Web).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized persistent save manager.
    pub fn platform_default() -> Self {
        let store: KeyValueStore = KeyValueStore::platform_default(SAVE_NAMESPACE);
        let has_saved: bool =
            store.get(SAVE_KEY_PRIMARY).is_some() || store.get(SAVE_KEY_BACKUP).is_some();
        Self {
            store,
            has_saved_run: has_saved,
            autosave_accum: 0.0,
        }
    }

    /// Creates an isolated in-memory save manager for headless tests and benchmarks.
    ///
    /// # Returns
    ///
    /// - `Self` - Ephemeral save manager.
    pub fn in_memory() -> Self {
        Self {
            store: KeyValueStore::in_memory(SAVE_NAMESPACE),
            has_saved_run: false,
            autosave_accum: 0.0,
        }
    }

    /// Opens a disk-backed save manager targeting an explicit directory on native hosts.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Target storage directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Directory-scoped save manager.
    pub fn with_dir(dir: PathBuf) -> Self {
        let store: KeyValueStore = KeyValueStore::with_dir(SAVE_NAMESPACE, dir);
        let has_saved: bool =
            store.get(SAVE_KEY_PRIMARY).is_some() || store.get(SAVE_KEY_BACKUP).is_some();
        Self {
            store,
            has_saved_run: has_saved,
            autosave_accum: 0.0,
        }
    }

    /// Computes a deterministic 64-bit FNV-1a integrity checksum over `bytes`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Input byte slice.
    ///
    /// # Returns
    ///
    /// - `u64` - 64-bit FNV-1a digest.
    pub fn fnv1a_64(bytes: &[u8]) -> u64 {
        let mut hash: u64 = FNV1A_OFFSET_BASIS;
        for &byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
        hash
    }

    /// Serializes `snapshot` into a versioned checksum-verified JSON envelope.
    ///
    /// # Arguments
    ///
    /// - `&SaveSnapshot` - Snapshot to encode.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Encoded envelope JSON or error string.
    pub fn encode_snapshot(snapshot: &SaveSnapshot) -> Result<String, String> {
        let payload_json: String = to_string(snapshot).map_err(|err: Error| err.to_string())?;
        let checksum: u64 = Self::fnv1a_64(payload_json.as_bytes());
        let env: SaveEnvelope = SaveEnvelope {
            schema_version: SAVE_SCHEMA_VERSION,
            checksum,
            payload_json,
        };
        to_string(&env).map_err(|err: Error| err.to_string())
    }

    /// Decodes a persisted string supporting v2 checksummed envelopes and legacy v1 raw snapshots.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON text from storage.
    ///
    /// # Returns
    ///
    /// - `Result<(SaveSnapshot, SaveLoadStatus), String>` - Sanitized snapshot and diagnostic status.
    pub fn decode_snapshot(raw: &str) -> Result<(SaveSnapshot, SaveLoadStatus), String> {
        if let Ok(env) = from_str::<SaveEnvelope>(raw) {
            if env.get_schema_version() == 0 || env.get_schema_version() > SAVE_SCHEMA_VERSION {
                return Err(ERR_UNSUPPORTED_SCHEMA.to_string());
            }
            let expected: u64 = Self::fnv1a_64(env.get_payload_json().as_bytes());
            if expected != env.get_checksum() {
                return Err(ERR_CHECKSUM_MISMATCH.to_string());
            }
            let mut snap: SaveSnapshot = from_str::<SaveSnapshot>(env.get_payload_json())
                .map_err(|err: Error| err.to_string())?;
            snap.sanitize();
            return Ok((snap, SaveLoadStatus::LoadedPrimary));
        }
        let mut legacy: SaveSnapshot =
            from_str::<SaveSnapshot>(raw).map_err(|err: Error| err.to_string())?;
        legacy.sanitize();
        Ok((legacy, SaveLoadStatus::MigratedFromV1))
    }

    /// Rotates the previous valid primary entry into backup and atomically persists `snapshot`.
    ///
    /// # Arguments
    ///
    /// - `&SaveSnapshot` - Snapshot to save.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when persistence succeeded.
    pub fn save_snapshot(&mut self, snapshot: &SaveSnapshot) -> bool {
        let Ok(encoded) = Self::encode_snapshot(snapshot) else {
            return false;
        };
        if let Some(prev_primary) = self.get_store().get(SAVE_KEY_PRIMARY)
            && Self::decode_snapshot(&prev_primary).is_ok()
        {
            let _: bool = self.get_store().set(SAVE_KEY_BACKUP, &prev_primary);
        } else if self.get_store().get(SAVE_KEY_BACKUP).is_none() {
            let _: bool = self.get_store().set(SAVE_KEY_BACKUP, &encoded);
        }
        let ok: bool = self.get_store().set(SAVE_KEY_PRIMARY, &encoded);
        if ok {
            self.set_has_saved_run(true);
            let _: bool = self.save_settings(&snapshot.get_settings());
        }
        ok
    }

    /// Loads the persisted snapshot, automatically recovering from backup when primary is corrupted.
    ///
    /// # Returns
    ///
    /// - `(Option<SaveSnapshot>, SaveLoadStatus)` - Loaded snapshot (if valid) and diagnostic status.
    pub fn load_snapshot(&mut self) -> (Option<SaveSnapshot>, SaveLoadStatus) {
        let primary_opt: Option<String> = self.get_store().get(SAVE_KEY_PRIMARY);
        let backup_opt: Option<String> = self.get_store().get(SAVE_KEY_BACKUP);
        if primary_opt.is_none() && backup_opt.is_none() {
            self.set_has_saved_run(false);
            return (None, SaveLoadStatus::EmptyDefault);
        }
        if let Some(raw_primary) = primary_opt
            && let Ok((snap, status)) = Self::decode_snapshot(&raw_primary)
        {
            self.set_has_saved_run(true);
            return (Some(snap), status);
        }
        if let Some(raw_backup) = backup_opt
            && let Ok((snap, _)) = Self::decode_snapshot(&raw_backup)
        {
            self.set_has_saved_run(true);
            return (Some(snap), SaveLoadStatus::RecoveredFromBackup);
        }
        self.set_has_saved_run(false);
        (None, SaveLoadStatus::CorruptedFallback)
    }

    /// Persists player preferences independently of active run data.
    ///
    /// # Arguments
    ///
    /// - `&GameSettings` - Player settings to write.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when persisted cleanly.
    pub fn save_settings(&self, settings: &GameSettings) -> bool {
        let Ok(encoded) = to_string(settings) else {
            return false;
        };
        self.get_store().set(SAVE_KEY_SETTINGS, &encoded)
    }

    /// Loads persisted player preferences, falling back safely to defaults on missing or invalid data.
    ///
    /// # Returns
    ///
    /// - `GameSettings` - Validated settings.
    pub fn load_settings(&self) -> GameSettings {
        if let Some(raw) = self.get_store().get(SAVE_KEY_SETTINGS)
            && let Ok(mut parsed) = from_str::<GameSettings>(&raw)
        {
            if !parsed.get_audio_volume().is_finite() {
                parsed.set_audio_volume(0.85);
            } else {
                parsed.set_audio_volume(parsed.get_audio_volume().clamp(0.0, 1.0));
            }
            return parsed;
        }
        GameSettings::default()
    }

    /// Clears saved run slots for starting a fresh New Run while retaining saved settings.
    pub fn clear_run_save(&mut self) {
        let _: Option<String> = self.get_store().remove(SAVE_KEY_PRIMARY);
        let _: Option<String> = self.get_store().remove(SAVE_KEY_BACKUP);
        self.set_has_saved_run(false);
    }

    /// Overwrites the raw primary save key for deterministic corruption-recovery testing.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw replacement payload string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when written to the backing store.
    pub fn overwrite_primary_raw_for_test(&self, raw: &str) -> bool {
        self.get_store().set(SAVE_KEY_PRIMARY, raw)
    }

    /// Overwrites the raw backup save key for deterministic corruption-recovery testing.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw replacement payload string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when written to the backing store.
    pub fn overwrite_backup_raw_for_test(&self, raw: &str) -> bool {
        self.get_store().set(SAVE_KEY_BACKUP, raw)
    }
}
