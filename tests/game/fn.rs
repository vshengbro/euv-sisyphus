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

#[test]
fn mobile_web_safe_insets_do_not_inject_fake_notches() {
    let web_portrait: SafeAreaInsets = resolve_safe_insets(
        SafeAreaInsets::default(),
        MobilePreviewMode::Desktop,
        390.0,
        844.0,
    );
    assert_eq!(web_portrait.get_top(), 0.0);
    assert_eq!(web_portrait.get_bottom(), 0.0);
    assert_eq!(web_portrait.get_left(), 0.0);
    assert_eq!(web_portrait.get_right(), 0.0);
    let web_landscape: SafeAreaInsets = resolve_safe_insets(
        SafeAreaInsets::default(),
        MobilePreviewMode::Desktop,
        844.0,
        390.0,
    );
    assert_eq!(web_landscape.get_top(), 0.0);
    assert_eq!(web_landscape.get_bottom(), 0.0);
    let live_notch: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let resolved_live: SafeAreaInsets =
        resolve_safe_insets(live_notch, MobilePreviewMode::Desktop, 390.0, 844.0);
    assert_eq!(resolved_live.get_top(), 47.0);
    assert_eq!(resolved_live.get_bottom(), 34.0);
}

#[test]
fn short_portrait_drawer_never_overflows_bottom_nav() {
    let insets: SafeAreaInsets = SafeAreaInsets::new(44.0, 0.0, 24.0, 0.0);
    for (vp_w, vp_h) in [(360.0_f32, 560.0_f32), (390.0_f32, 844.0_f32)] {
        for tab in MobileTab::all() {
            let lay: UiLayout = compute_ui_layout(vp_w, vp_h, insets, tab);
            assert_eq!(lay.get_mode(), LayoutMode::MobilePortrait);
            let drawer: Rect = lay.get_left_panel();
            assert!(
                drawer.bottom() <= lay.get_bottom_nav().get_y() + 0.5,
                "drawer bottom {} overflowed bottom_nav top {} at {}x{} ({:?})",
                drawer.bottom(),
                lay.get_bottom_nav().get_y(),
                vp_w,
                vp_h,
                tab
            );
            match tab {
                MobileTab::Assets => {
                    for btn in lay.get_asset_btns() {
                        assert!(btn.bottom() <= drawer.bottom() + 0.5);
                        assert!(btn.get_y() >= drawer.get_y() - 0.5);
                    }
                }
                MobileTab::Market => {
                    assert!(lay.get_buy_shard_btn().bottom() <= drawer.bottom() + 0.5);
                    assert!(lay.get_sell_shard_btn().bottom() <= drawer.bottom() + 0.5);
                    assert!(lay.get_short_hedge_btn().bottom() <= drawer.bottom() + 0.5);
                }
                MobileTab::Philosophy => {
                    for btn in lay.get_school_btns() {
                        assert!(btn.bottom() <= lay.get_ascend_btn().get_y() + 0.5);
                    }
                    assert!(lay.get_ascend_btn().bottom() <= drawer.bottom() + 0.5);
                    assert!(lay.get_open_forge_btn().bottom() <= drawer.bottom() + 0.5);
                }
            }
        }
    }
}

#[test]
fn title_screen_parity_card_containment_and_proportional_mountain() {
    for (vp_w, vp_h) in [
        (1440.0_f32, 900.0_f32),
        (390.0_f32, 844.0_f32),
        (360.0_f32, 560.0_f32),
        (844.0_f32, 390.0_f32),
        (932.0_f32, 430.0_f32),
    ] {
        let (peak, left_base, right_base): (Point, Point, Point) =
            backdrop_mountain_vertices(vp_w, vp_h);
        let mountain_h: f32 = vp_h - peak.get_y();
        let half_left: f32 = peak.get_x() - left_base.get_x();
        let half_right: f32 = right_base.get_x() - peak.get_x();
        assert!((half_left - half_right).abs() < 0.01);
        assert!(
            half_right / mountain_h >= 0.72,
            "squashed mountain ratio {} at {}x{}",
            half_right / mountain_h,
            vp_w,
            vp_h
        );
        let safe: Rect = compute_safe_rect(vp_w, vp_h, SafeAreaInsets::default());
        let safe_cx: f32 = safe.get_x() + safe.get_width() * 0.5;
        for has_saved_run in [false, true] {
            let tlay: TitleLayout = title_layout(safe, has_saved_run, 2.0);
            let card: Rect = tlay.get_card_rect();
            let badge: Rect = tlay.get_badge_rect();
            let badge_cx: f32 = badge.get_x() + badge.get_width() * 0.5;
            assert!((badge_cx - safe_cx).abs() < 0.5);
            assert!(card.get_x() >= safe.get_x() - 0.5);
            assert!(card.right() <= safe.right() + 0.5);
            assert!(card.bottom() <= safe.bottom() + 0.5);
            let sisyphus_lowest_foot_y: f32 =
                tlay.get_orb_center().get_y() + tlay.get_orb_radius() * 1.67 + 4.0;
            assert!(
                sisyphus_lowest_foot_y <= card.get_y() + 0.5,
                "Sisyphus lowest foot {} overlapped title card top {} at {}x{}",
                sisyphus_lowest_foot_y,
                card.get_y(),
                vp_w,
                vp_h
            );
            let btns: [Rect; 5] = [
                tlay.get_primary_btn(),
                tlay.get_new_run_btn(),
                tlay.get_codex_btn(),
                tlay.get_settings_btn(),
                tlay.get_help_btn(),
            ];
            for btn in btns {
                if btn.get_width() > 0.5 {
                    assert!(
                        btn.get_x() >= card.get_x() + 8.0,
                        "button left {} overflowed card left {} at {}x{}",
                        btn.get_x(),
                        card.get_x(),
                        vp_w,
                        vp_h
                    );
                    assert!(
                        btn.right() <= card.right() - 8.0,
                        "button right {} overflowed card right {} at {}x{}",
                        btn.right(),
                        card.right(),
                        vp_w,
                        vp_h
                    );
                    assert!(
                        btn.bottom() <= card.bottom() - 6.0,
                        "button bottom {} overflowed card bottom {} at {}x{}",
                        btn.bottom(),
                        card.bottom(),
                        vp_w,
                        vp_h
                    );
                }
            }
        }
    }
}

#[test]
fn landscape_toast_and_modals_never_overflow_or_collide() {
    for (vp_w, vp_h, insets) in [
        (390.0_f32, 844.0_f32, SafeAreaInsets::default()),
        (360.0_f32, 560.0_f32, SafeAreaInsets::default()),
        (844.0_f32, 390.0_f32, SafeAreaInsets::default()),
        (
            844.0_f32,
            340.0_f32,
            SafeAreaInsets::new(0.0, 24.0, 16.0, 24.0),
        ),
        (932.0_f32, 430.0_f32, SafeAreaInsets::default()),
    ] {
        let safe: Rect = compute_safe_rect(vp_w, vp_h, insets);
        let (pause_card, pause_btns): (Rect, [Rect; 6]) = pause_modal_rects(safe);
        assert!(pause_card.get_y() >= safe.get_y() - 0.5);
        assert!(pause_card.bottom() <= safe.bottom() + 0.5);
        assert!(pause_btns[5].bottom() <= pause_card.bottom() - 4.0);
        let (help_card, help_back): (Rect, Rect) = help_modal_rects(safe);
        assert!(help_card.get_y() >= safe.get_y() - 0.5);
        assert!(help_card.bottom() <= safe.bottom() + 0.5);
        assert!(help_back.bottom() <= help_card.bottom() - 4.0);
        let (codex_card, codex_tabs, codex_relics, codex_back): (Rect, [Rect; 4], [Rect; 6], Rect) =
            codex_modal_rects(safe);
        assert!(codex_card.get_y() >= safe.get_y() - 0.5);
        assert!(codex_card.bottom() <= safe.bottom() + 0.5);
        assert!(codex_card.get_x() >= safe.get_x() - 0.5);
        assert!(codex_card.right() <= safe.right() + 0.5);
        assert!(codex_tabs[0].get_y() >= codex_card.get_y());
        assert!(codex_relics[5].bottom() <= codex_back.get_y() + 0.5);
        assert!(codex_back.bottom() <= codex_card.bottom() - 4.0);
        let (set_card, set_btns, set_back): (Rect, [Rect; 4], Rect) = settings_modal_rects(safe);
        assert!(set_card.get_y() >= safe.get_y() - 0.5);
        assert!(set_card.bottom() <= safe.bottom() + 0.5);
        assert!(set_btns[3].bottom() <= set_back.get_y() - 4.0);
        assert!(set_back.bottom() <= set_card.bottom() - 4.0);
        if vp_w > vp_h {
            let lay: UiLayout = compute_ui_layout(vp_w, vp_h, insets, MobileTab::Assets);
            assert_eq!(lay.get_mode(), LayoutMode::MobileLandscape);
            let toast: Rect = compute_toast_rect(&lay, TOAST_WELCOME_MOBILE_ZH, 3.0);
            let stage: Rect = lay.get_center_panel();
            assert!(toast.get_x() >= stage.get_x() - 0.5);
            assert!(toast.right() <= stage.right() + 0.5);
            assert!(toast.right() < lay.get_bottom_nav().get_x());
        }
    }
}

#[test]
fn mobile_swipe_isolates_from_click_and_works_on_wide_landscape_phones() {
    for (vp_w, vp_h) in [(390.0_f32, 844.0_f32), (932.0_f32, 430.0_f32)] {
        let mut scene: SisyphusScene =
            SisyphusScene::create_with_mode(true, MobilePreviewMode::Desktop, None);
        scene.set_vp_w(vp_w);
        scene.set_vp_h(vp_h);
        scene.set_safe_insets(SafeAreaInsets::default());
        scene.set_screen(UiScreen::Playing);
        scene.get_mut_portfolio().add_essence(500.0);
        let lay: UiLayout = compute_ui_layout(
            vp_w,
            vp_h,
            SafeAreaInsets::default(),
            scene.get_mobile_tab(),
        );
        let start_pt: Point = Point::new(
            lay.get_asset_btns()[0].get_x() + 16.0,
            lay.get_asset_btns()[0].get_y() + 16.0,
        );
        let end_pt: Point = Point::new(start_pt.get_x() - 108.0, start_pt.get_y() + 4.0);
        let mut input: InputState = InputState::default();
        let wid: WindowId = WindowId::new(1);
        input.begin_frame();
        input.ingest(&WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Touch,
                start_pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        assert_eq!(scene.get_portfolio().asset_count(AssetKind::Labor), 0);
        assert_eq!(scene.get_flow().get_total_pushes(), 0);
        input.begin_frame();
        input.ingest(&WindowEvent::PointerMove(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Touch,
                end_pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        input.begin_frame();
        input.ingest(&WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Touch,
                end_pt,
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        assert_eq!(scene.get_mobile_tab(), MobileTab::Market);
        assert_eq!(scene.get_portfolio().asset_count(AssetKind::Labor), 0);
        assert_eq!(scene.get_flow().get_total_pushes(), 0);
        let orb_pt: Point = lay.get_orb_center();
        input.begin_frame();
        input.ingest(&WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                2,
                PointerDevice::Touch,
                orb_pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        assert_eq!(scene.get_flow().get_total_pushes(), 0);
        input.begin_frame();
        input.ingest(&WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                2,
                PointerDevice::Touch,
                orb_pt,
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        assert_eq!(scene.get_flow().get_total_pushes(), 1);
        assert_eq!(scene.get_mobile_tab(), MobileTab::Market);
        input.begin_frame();
        input.ingest(&WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                3,
                PointerDevice::Touch,
                orb_pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        input.begin_frame();
        input.ingest(&WindowEvent::PointerCancel(wid, 3));
        scene.fixed_update(FIXED_STEP_SECS, &input);
        assert_eq!(scene.get_flow().get_total_pushes(), 1);
    }
}

#[test]
fn mobile_welcome_toast_omits_desktop_keybinds() {
    let mut scene: SisyphusScene =
        SisyphusScene::create_with_mode(true, MobilePreviewMode::Landscape, None);
    scene.set_vp_w(844.0);
    scene.set_vp_h(390.0);
    let safe: Rect = compute_safe_rect(844.0, 390.0, scene.get_safe_insets());
    let tlay: TitleLayout = title_layout(safe, false, 1.0);
    let pri: Rect = tlay.get_primary_btn();
    let start_pt: Point = Point::new(
        pri.get_x() + pri.get_width() * 0.5,
        pri.get_y() + pri.get_height() * 0.5,
    );
    let mut input: InputState = InputState::default();
    let wid: WindowId = WindowId::new(1);
    input.begin_frame();
    input.ingest(&WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            start_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    scene.fixed_update(FIXED_STEP_SECS, &input);
    assert_eq!(scene.get_screen(), UiScreen::Playing);
    assert!(!scene.get_toast_text().contains("[Space]"));
    assert!(!scene.get_toast_text().contains("[F]"));
    assert!(!scene.get_toast_text().contains("[C]"));
}
