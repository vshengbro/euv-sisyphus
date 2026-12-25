use super::*;

#[test]
fn psychology_prd_crit_flow_and_push_your_luck_verified() {
    let mut flow: FlowEngine = FlowEngine::create();
    let mut crits: u32 = 0;
    for _ in 0..8 {
        let out: PushOutcome = flow.push_stone(10.0, 0.0, School::Stoicism, false, false);
        if let PushOutcome::Climbed { is_crit, .. } = out
            && is_crit
        {
            crits += 1;
        }
    }
    assert!(crits >= 1 || flow.get_prd_miss_streak() > 0);
    assert!(flow.get_altitude() > 0.0);
    assert!(flow.get_pending_pot() > 0.0);
    let payout: f64 = flow.cash_out(School::Stoicism);
    assert!(payout > 0.0);
    assert_eq!(flow.get_altitude(), 0.0);
    assert_eq!(flow.get_pending_pot(), 0.0);
    assert_eq!(flow.get_total_cashouts(), 1);
    let mut summit_hit: bool = false;
    for _ in 0..24 {
        let out: PushOutcome = flow.push_stone(10.0, 0.5, School::Absurdism, false, true);
        if let PushOutcome::SummitJackpot {
            payout: jack,
            insight_awarded,
        } = out
        {
            assert!(jack > 100.0);
            assert_eq!(insight_awarded, 2);
            summit_hit = true;
            break;
        }
    }
    assert!(summit_hit);
    assert_eq!(flow.get_total_summits(), 1);
    let (label, frac, _done): (&'static str, f32, bool) = flow.evaluate_milestone(0, 0.0, 0);
    assert!(!label.is_empty());
    assert!(frac >= 0.0);
}

#[test]
fn economics_marginal_cost_compound_and_arbitrage_verified() {
    let mut port: Portfolio = Portfolio::create();
    let c0: f64 = port.asset_cost(AssetKind::Labor);
    port.add_essence(500.0);
    assert!(port.buy_asset(AssetKind::Labor));
    let c1: f64 = port.asset_cost(AssetKind::Labor);
    assert!(c1 > c0);
    assert!(port.buy_asset(AssetKind::Credit));
    let eps: f64 = port.passive_income_per_sec(120.0, 1.0, 1.5);
    assert!(eps > 1.8);
    let mut market: MarketEngine = MarketEngine::create();
    let initial_len: usize = market.get_history().len();
    assert_eq!(initial_len, MARKET_HISTORY_LEN);
    for _ in 0..120 {
        market.update(0.2, false, false);
    }
    assert_eq!(market.get_history().len(), MARKET_HISTORY_LEN);
    let bought: f64 = port.buy_shards_half(80.0);
    assert!(bought > 0.0);
    let (proceeds, profit): (f64, f64) = port.sell_all_shards(160.0, 1.35);
    assert!(proceeds > 0.0);
    assert!(profit > 0.0);
    assert!(port.get_total_arbitrage_profit() > 0.0);
}

#[test]
fn philosophy_schools_dilemmas_and_ascension_verified() {
    let mut pres: PrestigeState = PrestigeState::create();
    assert_eq!(pres.get_school(), School::Stoicism);
    assert_eq!(pres.pending_insight(500.0), 0);
    assert!(pres.pending_insight(ASCEND_THRESHOLD) >= 1);
    pres.set_school(School::Absurdism);
    let gained: u64 = pres.perform_ascension(ASCEND_THRESHOLD * 4.0);
    assert!(gained >= 4);
    assert_eq!(pres.get_ascensions(), 1);
    assert!(pres.global_multiplier() > 2.0);
    let mut spawned: bool = false;
    for _ in 0..40 {
        let (did_spawn, _): (bool, bool) = pres.tick(0.5);
        if did_spawn {
            spawned = true;
            break;
        }
    }
    assert!(spawned);
    assert!(pres.try_get_active_dilemma().is_some());
}

#[test]
fn cinematic_vfx_and_stereo_reverb_mixer_verified() {
    let mut vfx: VfxEngine = VfxEngine::create();
    vfx.add_trauma(0.8);
    vfx.trigger_flash(Color::rgba(255, 224, 96, 255), 0.5);
    vfx.spawn_burst(400.0, 300.0, 24, Color::rgba(255, 214, 86, 255), true);
    vfx.spawn_lightning(400.0, 300.0, 5, 180.0, Color::rgba(255, 232, 120, 255));
    vfx.spawn_homing_orbs_to(
        Point::new(400.0, 300.0),
        Point::new(35.0, 75.0),
        6,
        Color::rgba(116, 242, 168, 255),
    );
    assert_eq!(vfx.get_bolts().len(), 5);
    assert_eq!(vfx.get_orbs().len(), 6);
    assert!(vfx.get_rings().len() >= 2);
    let mut saw_ledger_pulse: bool = false;
    for _ in 0..30 {
        vfx.update(0.04);
        if vfx.get_ledger_pulse() > 0.0 {
            saw_ledger_pulse = true;
        }
    }
    assert!(saw_ledger_pulse);
    assert!(vfx.get_orbs().is_empty());
    let mut mixer: MixerState = MixerState::create();
    mixer.set_active_play(true);
    mixer.set_in_flow(true);
    mixer.set_danger(0.85);
    mixer.trigger(SoundEvent::CritResonance);
    mixer.trigger(SoundEvent::Ascend);
    let mut pcm: Vec<i16> = vec![0; 2048];
    mixer.mix_into(&mut pcm, 44_100.0);
    let energy: usize = pcm.iter().filter(|&&s: &&i16| s.abs() > 120).count();
    assert!(energy > 400);
}

#[test]
fn safe_area_mobile_layouts_and_supersampled_icon_atlas_verified() {
    let atlas: IconAtlas = IconAtlas::create();
    for kind in IconKind::all() {
        let buf: ImageBuffer = atlas.icon(kind);
        assert_eq!(buf.get_width(), 64);
        assert_eq!(buf.get_height(), 64);
        let non_transparent: usize = buf
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px: &&[u8; 4]| px[3] > 32)
            .count();
        assert!(non_transparent > 120);
    }
    for zone in MountainZone::all() {
        let boulder_buf: ImageBuffer = atlas.boulder(zone);
        assert_eq!(boulder_buf.get_width(), 160);
        assert_eq!(boulder_buf.get_height(), 160);
        let lit: usize = boulder_buf
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px: &&[u8; 4]| px[3] > 64)
            .count();
        assert!(lit > 10_000);
    }
    let portrait_insets: SafeAreaInsets = resolve_safe_insets(
        SafeAreaInsets::default(),
        MobilePreviewMode::Portrait,
        390.0,
        844.0,
    );
    assert_eq!(portrait_insets.get_top(), 52.0);
    assert_eq!(portrait_insets.get_bottom(), 32.0);
    for tab in MobileTab::all() {
        let lay: UiLayout = compute_ui_layout(390.0, 844.0, portrait_insets, tab);
        assert_eq!(lay.get_mode(), LayoutMode::MobilePortrait);
        let safe: Rect = lay.get_safe_rect();
        assert!(safe.get_y() >= portrait_insets.get_top());
        assert!(safe.bottom() <= 844.0 - portrait_insets.get_bottom() + 0.5);
        assert!(lay.get_top_bar().get_y() >= portrait_insets.get_top());
        assert!(lay.get_bottom_nav().bottom() <= 844.0 - portrait_insets.get_bottom() + 0.5);
        assert!(lay.get_dilemma_a_btn().get_height() >= 40.0);
        assert!(lay.get_dilemma_b_btn().get_y() > lay.get_dilemma_a_btn().get_y());
    }
    let landscape_insets: SafeAreaInsets = resolve_safe_insets(
        SafeAreaInsets::default(),
        MobilePreviewMode::Landscape,
        844.0,
        390.0,
    );
    assert_eq!(landscape_insets.get_left(), 48.0);
    assert_eq!(landscape_insets.get_right(), 48.0);
    let land_lay: UiLayout = compute_ui_layout(844.0, 390.0, landscape_insets, MobileTab::Market);
    assert_eq!(land_lay.get_mode(), LayoutMode::MobileLandscape);
    assert!(land_lay.get_center_panel().get_x() >= landscape_insets.get_left());
    assert!(land_lay.get_right_panel().right() <= 844.0 - landscape_insets.get_right() + 0.5);
    assert_eq!(WebBridge::map_browser_key(" ", "Space"), KeyCode::Space);
    assert_eq!(WebBridge::map_browser_key("Tab", "Tab"), KeyCode::Tab);
}

#[test]
fn headless_desktop_and_mobile_apps_render_visible_frames() {
    for preview in [
        MobilePreviewMode::Desktop,
        MobilePreviewMode::Portrait,
        MobilePreviewMode::Landscape,
    ] {
        let config: AppConfig = SisyphusApp::build_config_with_mode(true, preview);
        let app_res: Result<App, PlatformError> = App::new(config);
        assert!(app_res.is_ok());
        if let Ok(mut app) = app_res {
            let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
            let mut scene: SisyphusScene =
                SisyphusScene::create_with_mode(true, preview, Some(safe_sig));
            scene.set_screen(UiScreen::Playing);
            let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
            app.attach_game_host(host.clone());
            let viewport_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Paint::Background(Color::rgb(6, 8, 15))
            };
            app.mount(move || host.mount_viewport(viewport_style));
            let stats_res: Result<FrameStats, PlatformError> = app.run_frames(Some(2));
            assert!(stats_res.is_ok());
            if let Ok(stats) = stats_res {
                assert!(stats.get_draw_commands() > 140);
            }
            let fb_opt: Option<&Framebuffer> = app.get_renderer().framebuffer();
            assert!(fb_opt.is_some());
            if let Some(fb) = fb_opt {
                let lit_pixels: usize = fb
                    .get_pixels()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|px: &&[u8; 4]| px[0] > 14 || px[1] > 14 || px[2] > 20)
                    .count();
                assert!(lit_pixels > (fb.get_width() * fb.get_height()) as usize / 2);
            }
        }
    }
}
