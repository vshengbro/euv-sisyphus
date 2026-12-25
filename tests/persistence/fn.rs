use super::*;

#[test]
fn persistence_roundtrip_backup_recovery_and_v1_migration() {
    let mut mgr: SaveManager = SaveManager::in_memory();
    let mut port: Portfolio = Portfolio::create();
    port.add_essence(4200.0);
    let _: bool = port.buy_asset(AssetKind::Labor);
    let _: bool = port.unlock_relic(RelicKind::CamusLantern);
    let mut flow: FlowEngine = FlowEngine::create();
    flow.set_altitude(62.5);
    flow.set_pending_pot(880.0);
    flow.set_total_summits(3);
    let mut pres: PrestigeState = PrestigeState::create();
    pres.set_school(School::Absurdism);
    pres.set_insight(11);
    pres.record_tumble_resolve(4);
    let mut settings: GameSettings = GameSettings::default();
    settings.set_graphics_quality(GraphicsQuality::Medium);
    settings.set_camera_shake(false);
    settings.set_audio_volume(0.6);
    let snap: SaveSnapshot = SaveSnapshot {
        portfolio: port,
        market: MarketEngine::create(),
        flow,
        prestige: pres,
        settings,
    };
    assert!(mgr.save_snapshot(&snap));
    assert!(mgr.get_has_saved_run());
    let (loaded_opt, status): (Option<SaveSnapshot>, SaveLoadStatus) = mgr.load_snapshot();
    assert_eq!(status, SaveLoadStatus::LoadedPrimary);
    assert!(loaded_opt.is_some());
    if let Some(loaded) = loaded_opt {
        assert!((loaded.get_portfolio().get_essence() - 4185.0).abs() < 1.0);
        assert!(loaded.get_portfolio().has_relic(RelicKind::CamusLantern));
        assert_eq!(loaded.get_prestige().get_school(), School::Absurdism);
        assert_eq!(loaded.get_prestige().get_insight(), 11);
        assert_eq!(loaded.get_flow().get_total_summits(), 3);
        assert!(!loaded.get_settings().get_camera_shake());
    }
    let _: bool = mgr.save_snapshot(&snap);
    let _: bool = mgr.overwrite_primary_raw_for_test("{corrupted_json");
    let (rec_opt, rec_status): (Option<SaveSnapshot>, SaveLoadStatus) = mgr.load_snapshot();
    assert_eq!(rec_status, SaveLoadStatus::RecoveredFromBackup);
    assert!(rec_opt.is_some());
    let _: bool = mgr.overwrite_primary_raw_for_test("broken");
    let _: bool = mgr.overwrite_backup_raw_for_test("also_broken");
    let (fail_opt, fail_status): (Option<SaveSnapshot>, SaveLoadStatus) = mgr.load_snapshot();
    assert_eq!(fail_status, SaveLoadStatus::CorruptedFallback);
    assert!(fail_opt.is_none());
    let raw_v1: String = to_string(&snap).unwrap_or_default();
    let migrated_res: Result<(SaveSnapshot, SaveLoadStatus), String> =
        SaveManager::decode_snapshot(&raw_v1);
    assert!(migrated_res.is_ok());
    if let Ok((mig, mig_status)) = migrated_res {
        assert_eq!(mig_status, SaveLoadStatus::MigratedFromV1);
        assert_eq!(mig.get_prestige().get_insight(), 11);
    }
}

#[test]
fn persistence_disk_atomic_roundtrip_survives_reopen() {
    let dir: PathBuf = temp_dir().join("euv_sisyphus_persist_test");
    let _: Result<(), io::Error> = remove_dir_all(&dir);
    let mut writer: SaveManager = SaveManager::with_dir(dir.clone());
    let mut settings: GameSettings = GameSettings::default();
    settings.set_graphics_quality(GraphicsQuality::Low);
    settings.set_muted(true);
    assert!(writer.save_settings(&settings));
    let mut snap: SaveSnapshot = SaveSnapshot::fresh_default(settings);
    snap.get_mut_prestige().set_insight(7);
    assert!(writer.save_snapshot(&snap));
    let mut reader: SaveManager = SaveManager::with_dir(dir.clone());
    let loaded_settings: GameSettings = reader.load_settings();
    assert_eq!(loaded_settings.get_graphics_quality(), GraphicsQuality::Low);
    assert!(loaded_settings.get_muted());
    let (loaded_opt, status): (Option<SaveSnapshot>, SaveLoadStatus) = reader.load_snapshot();
    assert_eq!(status, SaveLoadStatus::LoadedPrimary);
    assert!(loaded_opt.is_some());
    if let Some(loaded) = loaded_opt {
        assert_eq!(loaded.get_prestige().get_insight(), 7);
    }
    let _: Result<(), io::Error> = remove_dir_all(&dir);
}
