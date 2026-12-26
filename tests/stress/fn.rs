use super::*;

fn render_scene_frame(
    preview: MobilePreviewMode,
    scene: SisyphusScene,
    shot_name: Option<&str>,
) -> usize {
    let mut config: AppConfig = SisyphusApp::build_config_with_mode(true, preview);
    let shot_dir_opt: Option<String> = var("EUV_SISYPHUS_SHOT_DIR").ok();
    let app_res: Result<App, PlatformError> = if shot_dir_opt.is_some() && shot_name.is_some() {
        config.set_mode(AppMode::Windowed);
        let native_kind: PlatformKind = if cfg!(target_os = "macos") {
            PlatformKind::MacOs
        } else if cfg!(target_os = "windows") {
            PlatformKind::Windows
        } else {
            PlatformKind::Linux
        };
        let platform: HeadlessPlatform =
            HeadlessPlatform::emulating(native_kind, 1.0, SafeAreaInsets::default());
        App::with_platform(config, Box::new(platform))
    } else {
        App::new(config)
    };
    assert!(app_res.is_ok());
    let mut draw_cmds: usize = 0;
    if let Ok(mut app) = app_res {
        let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
        app.attach_game_host(host.clone());
        let viewport_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Paint::Background(Color::rgb(6, 8, 15))
        };
        app.mount(move || host.mount_viewport(viewport_style));
        let stats_res: Result<FrameStats, PlatformError> = app.run_frames(Some(3));
        assert!(stats_res.is_ok());
        if let Ok(stats) = stats_res {
            draw_cmds = stats.get_draw_commands();
            assert!(draw_cmds > 80);
        }
        let fb_opt: Option<&Framebuffer> = app.get_renderer().framebuffer();
        assert!(fb_opt.is_some());
        if let Some(fb) = fb_opt {
            let w: u32 = fb.get_width();
            let h: u32 = fb.get_height();
            let pixels: &[u8] = fb.get_pixels();
            let lit_pixels: usize = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px: &&[u8; 4]| px[0] > 10 || px[1] > 10 || px[2] > 14)
                .count();
            assert!(lit_pixels > (w * h) as usize / 5);
            let png_res: Result<Vec<u8>, String> = DecodedRgbaImage::encode_png_rgba(w, h, pixels);
            assert!(png_res.is_ok());
            if let Ok(png_bytes) = png_res {
                assert!(png_bytes.len() > 256);
                assert_eq!(&png_bytes[0..4], &[137, 80, 78, 71]);
                if let Some(file_name) = shot_name
                    && let Some(dir) = shot_dir_opt
                {
                    let mut out_path: PathBuf = PathBuf::from(dir);
                    out_path.push(file_name);
                    let write_res: Result<(), io::Error> = write(&out_path, &png_bytes);
                    assert!(write_res.is_ok());
                }
            }
        }
    }
    draw_cmds
}

#[test]
fn stress_simulation_60k_ticks_budget() {
    let start: Instant = Instant::now();
    let mut flow: FlowEngine = FlowEngine::create();
    let mut market: MarketEngine = MarketEngine::create();
    let mut port: Portfolio = Portfolio::create();
    let mut pres: PrestigeState = PrestigeState::create();
    let schools: [School; 5] = School::all();
    for tick in 0..60_000_u32 {
        let school: School = schools[(tick / 12_000) as usize % schools.len()];
        pres.adopt_school(school);
        let _: Option<PushOutcome> =
            flow.tick_with_relics(FIXED_STEP_SECS, school, true, port.get_relic_mask());
        market.update(FIXED_STEP_SECS, false, false);
        let _: (bool, bool) = pres.tick(FIXED_STEP_SECS);
        if pres.try_get_active_dilemma().is_some() {
            pres.set_active_dilemma(None);
            pres.set_dilemmas_resolved(pres.get_dilemmas_resolved().saturating_add(1));
        }
        if tick.is_multiple_of(8) {
            flow.set_stride_phase(0.5);
            let _: PushOutcome = flow.push_stone(
                24.0 + port.get_run_essence().sqrt(),
                0.25,
                school,
                false,
                false,
            );
        }
        if tick.is_multiple_of(120) {
            let _: bool = flow.activate_surge(school, false);
        }
        if tick.is_multiple_of(300) {
            let payout: f64 = flow.cash_out(school);
            port.add_essence(payout + 250.0);
            let disc: f64 = if school == School::Pragmatism {
                0.12
            } else {
                0.0
            };
            let _: bool = port.buy_asset_with_discount(AssetKind::Labor, disc);
            let _: f64 = port.buy_shards_half(market.get_price());
        }
        if tick.is_multiple_of(450) {
            let _: (f64, f64) = port.sell_all_shards(market.get_price(), 1.2);
            if port.get_short_stake() <= 0.01 {
                let _: f64 = port.open_short_hedge(market.get_price());
            } else {
                let _: (f64, f64) = port.close_short_hedge(market.get_price(), 1.1);
            }
        }
        if tick.is_multiple_of(6_000) && port.get_run_essence() >= ASCEND_THRESHOLD {
            let run_ess: f64 = port.get_run_essence();
            let gain: u64 = pres.perform_ascension(run_ess);
            assert!(gain >= 1);
            pres.record_run_history(RunRecord {
                ascension_num: pres.get_ascensions(),
                school,
                run_essence: run_ess,
                summits: flow.get_total_summits(),
                near_misses: flow.get_total_near_miss_saves(),
                play_secs: 180.0,
            });
            port.reset_for_ascension();
            flow.reset_for_ascension();
        }
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(flow.get_altitude().is_finite());
    assert!(port.get_essence().is_finite());
    assert!(market.get_price().is_finite());
    assert_eq!(market.get_history().len(), MARKET_HISTORY_LEN);
    assert!(pres.get_run_history().len() <= MAX_RUN_HISTORY);
    assert!(elapsed_ms < 2_500);
}

#[test]
fn stress_vfx_particle_storm_pool_caps() {
    let start: Instant = Instant::now();
    let mut vfx: VfxEngine = VfxEngine::create();
    let arena: Rect = Rect::new(360.0, 96.0, 640.0, 620.0);
    let gold: Color = Color::rgba(255, 214, 96, 255);
    let ember: Color = Color::rgba(255, 118, 62, 255);
    for step in 0..10_000_u32 {
        if step.is_multiple_of(4) {
            vfx.spawn_burst(680.0, 420.0, 12, gold, true);
            vfx.spawn_slope_debris(620.0, 460.0, 8, ember);
        }
        if step.is_multiple_of(7) {
            vfx.spawn_speed_lines(arena, 6, gold);
            vfx.spawn_lightning(680.0, 380.0, 3, 180.0, gold);
            vfx.spawn_homing_orbs_to(Point::new(680.0, 400.0), Point::new(80.0, 90.0), 4, gold);
            vfx.spawn_float(680.0, 340.0, "+1.2K".to_string(), 18.0, gold);
            vfx.add_trauma(0.25);
            vfx.add_zoom_impulse(0.14);
        }
        vfx.update(FIXED_STEP_SECS);
        assert!(vfx.get_particles().len() <= VFX_MAX_PARTICLES);
        assert!(vfx.get_rings().len() <= VFX_MAX_RINGS);
        assert!(vfx.get_floats().len() <= VFX_MAX_FLOATS);
        assert!(vfx.get_bolts().len() <= VFX_MAX_BOLTS);
        assert!(vfx.get_orbs().len() <= VFX_MAX_COINS);
        assert!(vfx.get_dust().len() <= VFX_MAX_DUST);
        assert!(vfx.get_pebbles().len() <= VFX_MAX_PEBBLES);
        assert!(vfx.get_speed_lines().len() <= VFX_MAX_SPEED_LINES);
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(vfx.get_trauma().is_finite());
    assert!(vfx.get_camera_zoom_impulse().is_finite());
    assert!(elapsed_ms < 2_500);
}

#[test]
fn stress_persistence_500_roundtrips_and_corruption() {
    let start: Instant = Instant::now();
    let mut mgr: SaveManager = SaveManager::in_memory();
    let mut flow: FlowEngine = FlowEngine::create();
    let mut port: Portfolio = Portfolio::create();
    let mut market: MarketEngine = MarketEngine::create();
    let mut pres: PrestigeState = PrestigeState::create();
    let settings: GameSettings = GameSettings::default();
    for iter in 0..500_u32 {
        port.add_essence(12.5 * (iter + 1) as f64);
        flow.set_altitude(((iter * 7) % 95) as f32);
        pres.set_insight(u64::from(iter));
        let snap: SaveSnapshot = SaveSnapshot {
            portfolio: port.clone(),
            market: market.clone(),
            flow: flow.clone(),
            prestige: pres.clone(),
            settings,
        };
        assert!(mgr.save_snapshot(&snap));
        if iter.is_multiple_of(25) {
            let _: bool = mgr.overwrite_primary_raw_for_test("{bad-json-checksum}");
        }
        let (loaded_opt, _status): (Option<SaveSnapshot>, SaveLoadStatus) = mgr.load_snapshot();
        assert!(loaded_opt.is_some());
        if let Some(loaded) = loaded_opt {
            assert!(loaded.get_portfolio().get_essence() > 0.0);
        }
        market.update(FIXED_STEP_SECS, false, false);
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(elapsed_ms < 2_500);
}

#[test]
fn stress_headless_all_screens_and_viewports() {
    let start: Instant = Instant::now();
    let mut title_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
    title_scene.set_screen(UiScreen::Title);
    title_scene.set_anim_time(2.4);
    title_scene.get_mut_save().set_has_saved_run(true);
    title_scene.get_mut_portfolio().add_essence(8_420.0);
    title_scene.get_mut_prestige().set_insight(24);
    title_scene.get_mut_prestige().set_ascensions(3);
    title_scene.get_mut_flow().set_altitude(62.0);
    let _: usize = render_scene_frame(
        MobilePreviewMode::Desktop,
        title_scene,
        Some("sisyphus-title-desktop.png"),
    );
    let mut tartarus_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
    tartarus_scene.set_screen(UiScreen::Playing);
    tartarus_scene.set_anim_time(4.2);
    tartarus_scene.get_mut_portfolio().add_essence(1_850.0);
    let _: bool = tartarus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Labor);
    let _: bool = tartarus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Capital);
    let _: bool = tartarus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Credit);
    tartarus_scene.get_mut_flow().set_altitude(21.0);
    tartarus_scene.get_mut_flow().set_pending_pot(640.0);
    tartarus_scene.get_mut_flow().set_momentum(0.68);
    tartarus_scene.get_mut_flow().set_stamina(82.0);
    tartarus_scene.get_mut_flow().set_grip(91.0);
    tartarus_scene.get_mut_flow().set_stride_phase(0.5);
    tartarus_scene.get_mut_flow().set_stride_streak(4);
    tartarus_scene.get_mut_vfx().spawn_burst(
        708.0,
        405.0,
        14,
        Color::rgba(255, 178, 84, 255),
        true,
    );
    tartarus_scene.get_mut_vfx().spawn_slope_debris(
        640.0,
        490.0,
        14,
        Color::rgba(246, 134, 72, 255),
    );
    let _: usize = render_scene_frame(
        MobilePreviewMode::Desktop,
        tartarus_scene,
        Some("sisyphus-play-tartarus.png"),
    );
    let mut olympus_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
    olympus_scene.set_screen(UiScreen::Playing);
    olympus_scene.set_anim_time(8.6);
    olympus_scene.get_mut_portfolio().add_essence(28_400.0);
    let _: bool = olympus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Labor);
    let _: bool = olympus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Capital);
    let _: bool = olympus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Credit);
    let _: bool = olympus_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Algorithm);
    let _: bool = olympus_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::ChalkOfAtlas);
    let _: bool = olympus_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::CamusLantern);
    olympus_scene
        .get_mut_prestige()
        .adopt_school(School::Absurdism);
    olympus_scene.get_mut_prestige().set_insight(32);
    olympus_scene.get_mut_prestige().set_ascensions(4);
    olympus_scene
        .get_mut_prestige()
        .set_active_dilemma(Some(DilemmaKind::GodsBargain));
    olympus_scene.get_mut_flow().set_altitude(86.0);
    olympus_scene.get_mut_flow().set_pending_pot(12_800.0);
    olympus_scene.get_mut_flow().set_momentum(0.95);
    olympus_scene.get_mut_flow().set_in_flow(true);
    olympus_scene.get_mut_flow().set_surge_secs(3.2);
    olympus_scene
        .get_mut_flow()
        .set_weather(WeatherKind::DivineEclipse);
    olympus_scene.get_mut_flow().set_stride_streak(9);
    olympus_scene.get_mut_vfx().spawn_lightning(
        706.0,
        368.0,
        5,
        118.0,
        Color::rgba(255, 226, 128, 255),
    );
    olympus_scene.get_mut_vfx().spawn_speed_lines(
        Rect::new(360.0, 100.0, 640.0, 620.0),
        20,
        Color::rgba(255, 234, 152, 235),
    );
    let _: usize = render_scene_frame(
        MobilePreviewMode::Desktop,
        olympus_scene,
        Some("sisyphus-play-olympus-dilemma.png"),
    );
    let mut olympus_surge_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
    olympus_surge_scene.set_screen(UiScreen::Playing);
    olympus_surge_scene.set_anim_time(9.2);
    olympus_surge_scene
        .get_mut_portfolio()
        .add_essence(42_500.0);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Labor);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Capital);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Credit);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Algorithm);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::ChalkOfAtlas);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::HermesSandals);
    let _: bool = olympus_surge_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::CamusLantern);
    olympus_surge_scene
        .get_mut_prestige()
        .adopt_school(School::Absurdism);
    olympus_surge_scene.get_mut_prestige().set_insight(38);
    olympus_surge_scene.get_mut_prestige().set_ascensions(5);
    olympus_surge_scene.get_mut_flow().set_altitude(91.0);
    olympus_surge_scene.get_mut_flow().set_pending_pot(19_400.0);
    olympus_surge_scene.get_mut_flow().set_momentum(0.98);
    olympus_surge_scene.get_mut_flow().set_combo(16);
    olympus_surge_scene.get_mut_flow().set_in_flow(true);
    olympus_surge_scene.get_mut_flow().set_surge_secs(3.6);
    olympus_surge_scene.get_mut_flow().set_stride_phase(0.5);
    olympus_surge_scene
        .get_mut_flow()
        .set_weather(WeatherKind::DivineEclipse);
    olympus_surge_scene.get_mut_flow().set_stride_streak(12);
    olympus_surge_scene.get_mut_vfx().spawn_lightning(
        706.0,
        368.0,
        5,
        132.0,
        Color::rgba(146, 236, 255, 255),
    );
    olympus_surge_scene.get_mut_vfx().spawn_speed_lines(
        Rect::new(360.0, 100.0, 640.0, 620.0),
        18,
        Color::rgba(255, 234, 152, 235),
    );
    olympus_surge_scene.get_mut_vfx().trigger_celebration(
        "✦ 踏入新山域 · 奥林匹斯日蚀 ✦".to_string(),
        "神谕日蚀极光 · 38° 终极险峰".to_string(),
        Color::rgba(232, 182, 255, 255),
        706.0,
        2.5,
    );
    let _: usize = render_scene_frame(
        MobilePreviewMode::Desktop,
        olympus_surge_scene,
        Some("sisyphus-play-olympus-surge.png"),
    );
    let mut codex_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
    codex_scene.set_screen(UiScreen::Codex);
    codex_scene.set_codex_tab(CodexTab::Relics);
    codex_scene.set_anim_time(5.1);
    codex_scene.get_mut_prestige().set_insight(45);
    codex_scene
        .get_mut_prestige()
        .adopt_school(School::Stoicism);
    let _: bool = codex_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::ChalkOfAtlas);
    let _: bool = codex_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::HermesSandals);
    let _: bool = codex_scene
        .get_mut_portfolio()
        .unlock_relic(RelicKind::MidasLedger);
    let _: usize = render_scene_frame(
        MobilePreviewMode::Desktop,
        codex_scene,
        Some("sisyphus-codex.png"),
    );
    let mut settings_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
    settings_scene.set_screen(UiScreen::Settings);
    settings_scene.set_anim_time(3.0);
    let _: usize = render_scene_frame(
        MobilePreviewMode::Desktop,
        settings_scene,
        Some("sisyphus-settings.png"),
    );
    let mut mobile_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Portrait, None);
    mobile_scene.set_screen(UiScreen::Playing);
    mobile_scene.set_anim_time(6.1);
    mobile_scene.get_mut_portfolio().add_essence(4_200.0);
    let _: bool = mobile_scene.get_mut_portfolio().buy_asset(AssetKind::Labor);
    let _: bool = mobile_scene
        .get_mut_portfolio()
        .buy_asset(AssetKind::Capital);
    mobile_scene.get_mut_flow().set_altitude(46.0);
    mobile_scene.get_mut_flow().set_pending_pot(2_150.0);
    mobile_scene.get_mut_flow().set_momentum(0.76);
    mobile_scene.get_mut_flow().set_stride_phase(0.5);
    let _: usize = render_scene_frame(
        MobilePreviewMode::Portrait,
        mobile_scene,
        Some("sisyphus-mobile-portrait.png"),
    );
    for tab in [CodexTab::Achievements, CodexTab::Quotes, CodexTab::Stats] {
        let mut s: SisyphusScene =
            SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
        s.set_screen(UiScreen::Codex);
        s.set_codex_tab(tab);
        let _: usize = render_scene_frame(MobilePreviewMode::Desktop, s, None);
    }
    for scr in [UiScreen::Paused, UiScreen::Help] {
        let mut s: SisyphusScene =
            SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
        s.set_screen(scr);
        let _: usize = render_scene_frame(MobilePreviewMode::Desktop, s, None);
    }
    let mut land_scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Landscape, None);
    land_scene.set_screen(UiScreen::Playing);
    land_scene.set_anim_time(7.4);
    land_scene.get_mut_portfolio().add_essence(9_600.0);
    let _: bool = land_scene.get_mut_portfolio().buy_asset(AssetKind::Labor);
    let _: bool = land_scene.get_mut_portfolio().buy_asset(AssetKind::Capital);
    land_scene.get_mut_flow().set_altitude(68.0);
    land_scene.get_mut_flow().set_pending_pot(4_400.0);
    land_scene.get_mut_flow().set_momentum(0.84);
    land_scene.get_mut_flow().set_in_flow(true);
    land_scene.get_mut_flow().set_stride_phase(0.5);
    let _: usize = render_scene_frame(
        MobilePreviewMode::Landscape,
        land_scene,
        Some("sisyphus-mobile-landscape.png"),
    );
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(elapsed_ms < 25_000);
}
