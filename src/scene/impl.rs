use super::*;

/// Inherent implementation of [`SisyphusScene`].
impl SisyphusScene {
    /// Creates a new playable EuvSisyphus scene ready for desktop or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless verification mode without OS audio or disk side effects.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized scene instance.
    pub fn create(headless: bool) -> Self {
        Self::create_with_mode(headless, MobilePreviewMode::Desktop, None)
    }

    /// Creates a new playable EuvSisyphus scene bound to a form-factor preview preset and optional live safe-area signal.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless verification mode without OS audio or disk side effects.
    /// - `MobilePreviewMode` - Initial viewport form-factor and safe-area simulation profile.
    /// - `Option<Signal<SafeAreaInsets>>` - Optional live `App::safe_area_signal()` handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized scene instance with pre-baked art atlas and restored persistent save.
    pub fn create_with_mode(
        headless: bool,
        preview_mode: MobilePreviewMode,
        safe_area_signal: Option<Signal<SafeAreaInsets>>,
    ) -> Self {
        let (init_w, init_h): (f32, f32) = match preview_mode {
            MobilePreviewMode::Desktop => (APP_WINDOW_WIDTH as f32, APP_WINDOW_HEIGHT as f32),
            MobilePreviewMode::Portrait => (APP_MOBILE_WIDTH as f32, APP_MOBILE_HEIGHT as f32),
            MobilePreviewMode::Landscape => {
                (APP_LANDSCAPE_WIDTH as f32, APP_LANDSCAPE_HEIGHT as f32)
            }
        };
        let live_safe: SafeAreaInsets = safe_area_signal
            .map(|sig: Signal<SafeAreaInsets>| sig.get_untracked())
            .unwrap_or_default();
        let safe_insets: SafeAreaInsets =
            resolve_safe_insets(live_safe, preview_mode, init_w, init_h);
        let mut save: SaveManager = if headless {
            SaveManager::in_memory()
        } else {
            SaveManager::platform_default()
        };
        let mut settings: GameSettings = save.load_settings();
        let (loaded_opt, _load_status): (Option<SaveSnapshot>, SaveLoadStatus) =
            save.load_snapshot();
        let (portfolio, market, flow, prestige): (
            Portfolio,
            MarketEngine,
            FlowEngine,
            PrestigeState,
        ) = if let Some(snap) = loaded_opt {
            settings = snap.get_settings();
            (
                snap.get_portfolio().clone(),
                snap.get_market().clone(),
                snap.get_flow().clone(),
                snap.get_prestige().clone(),
            )
        } else {
            (
                Portfolio::create(),
                MarketEngine::create(),
                FlowEngine::create(),
                PrestigeState::create(),
            )
        };
        let mut vfx: VfxEngine = VfxEngine::create();
        vfx.set_shake_enabled(settings.get_camera_shake());
        vfx.set_quality_scale(settings.get_graphics_quality().particle_scale());
        let sound: SoundEngine = SoundEngine::create(headless);
        sound.apply_settings(settings.get_audio_volume(), settings.get_muted());
        let init_rot: f32 = flow.get_boulder_rot();
        let init_stride: f32 = flow.get_sisyphus_stride_anim();
        Self {
            screen: UiScreen::Title,
            help_return: UiScreen::Title,
            codex_tab: CodexTab::Relics,
            preview_mode,
            mobile_tab: MobileTab::Assets,
            safe_area_signal,
            safe_insets,
            icons: IconAtlas::create(),
            save,
            settings,
            portfolio,
            market,
            flow,
            prestige,
            vfx,
            sound,
            anim_time: 0.0,
            hitstop_secs: 0.0,
            passive_orb_accum: 0.0,
            surge_vfx_accum: 0.0,
            vp_w: init_w,
            vp_h: init_h,
            pointer: Point::new(0.0, 0.0),
            fps: 60.0,
            passive_eps: 0.0,
            milestone_label: MS_0_ZH,
            milestone_frac: 0.0,
            toast_text: String::new(),
            toast_timer: 0.0,
            rng_state: 0x5159_9405_u64,
            swipe_active: false,
            swipe_start_x: 0.0,
            swipe_start_y: 0.0,
            display_boulder_rot: init_rot,
            display_stride_anim: init_stride,
        }
    }

    /// Synchronizes `safe_insets` from the live `App::safe_area_signal()` and active preview profile.
    fn refresh_safe_insets(&mut self) {
        let live_safe: SafeAreaInsets = self
            .try_get_safe_area_signal()
            .map(|sig: Signal<SafeAreaInsets>| sig.get_untracked())
            .unwrap_or_default();
        let resolved: SafeAreaInsets = resolve_safe_insets(
            live_safe,
            self.get_preview_mode(),
            self.get_vp_w(),
            self.get_vp_h(),
        );
        self.set_safe_insets(resolved);
    }

    /// Captures a complete serializable snapshot of the live game state.
    ///
    /// # Returns
    ///
    /// - `SaveSnapshot` - Current run, meta-progression, and settings snapshot.
    pub fn build_save_snapshot(&self) -> SaveSnapshot {
        SaveSnapshot {
            portfolio: self.get_portfolio().clone(),
            market: self.get_market().clone(),
            flow: self.get_flow().clone(),
            prestige: self.get_prestige().clone(),
            settings: self.get_settings(),
        }
    }

    /// Flushes the live game snapshot atomically to persistent storage.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when persistence succeeded.
    pub fn persist_now(&mut self) -> bool {
        let snap: SaveSnapshot = self.build_save_snapshot();
        self.get_mut_save().save_snapshot(&snap)
    }

    /// Applies updated graphics, camera shake, and audio settings immediately to VFX, audio, and storage.
    ///
    /// # Arguments
    ///
    /// - `GameSettings` - New settings configuration.
    fn apply_and_save_settings(&mut self, settings: GameSettings) {
        self.set_settings(settings);
        self.get_mut_vfx()
            .set_shake_enabled(settings.get_camera_shake());
        self.get_mut_vfx()
            .set_quality_scale(settings.get_graphics_quality().particle_scale());
        self.get_sound()
            .apply_settings(settings.get_audio_volume(), settings.get_muted());
        let _: bool = self.get_save().save_settings(&settings);
    }

    /// Synthesizes interleaved stereo 16-bit PCM samples from the live procedural soundscape and active voices.
    ///
    /// # Arguments
    ///
    /// - `&mut [i16]` - Destination interleaved stereo PCM buffer (`[L, R, ...]`).
    /// - `f32` - Output sample rate in hertz.
    pub fn mix_audio_pcm(&self, out: &mut [i16], sample_rate: f32) {
        self.get_sound().mix_stereo_pcm(out, sample_rate);
    }

    /// Computes the active safe-area-aware HUD layout for the current viewport and mobile tab.
    ///
    /// # Returns
    ///
    /// - `UiLayout` - Active HUD layout geometry.
    fn active_layout(&self) -> UiLayout {
        compute_ui_layout(
            self.get_vp_w(),
            self.get_vp_h(),
            self.get_safe_insets(),
            self.get_mobile_tab(),
        )
    }

    /// Returns whether the active viewport resolves to a mobile touch layout (`MobilePortrait` or `MobileLandscape`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when mobile touch layout is active.
    fn is_mobile_layout(&self) -> bool {
        self.active_layout().get_mode() != LayoutMode::Desktop
    }

    /// Checks whether a case-insensitive ASCII character key was pressed this frame.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input snapshot.
    /// - `char` - Lowercase ASCII character key to test.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when either case variant was just pressed.
    fn key_just_ch(input: &InputState, lower: char) -> bool {
        input.is_key_just_pressed(KeyCode::Character(lower))
            || input.is_key_just_pressed(KeyCode::Character(lower.to_ascii_uppercase()))
    }

    /// Advances the internal xorshift64 RNG and returns a uniform float in `[0.0, 1.0)`.
    ///
    /// # Returns
    ///
    /// - `f64` - Uniform pseudo-random value.
    fn next_unit(&mut self) -> f64 {
        let mut x: u64 = self.get_rng_state();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.set_rng_state(x);
        (x as f64) / (u64::MAX as f64)
    }

    /// Displays a transient toast notification banner inside the top safe area.
    ///
    /// # Arguments
    ///
    /// - `String` - Message text to display.
    fn show_toast(&mut self, msg: String) {
        self.set_toast_text(msg);
        self.set_toast_timer(TOAST_DURATION_SECS);
    }

    /// Computes total owned economic assets across all four categories.
    ///
    /// # Returns
    ///
    /// - `u32` - Total owned asset count.
    fn total_owned_assets(&self) -> u32 {
        let counts: [u32; 4] = self.get_portfolio().get_asset_counts();
        counts[0]
            .saturating_add(counts[1])
            .saturating_add(counts[2])
            .saturating_add(counts[3])
    }

    /// Computes active fractional asset purchase discount from Pragmatism doctrine and Golden Compound synergy.
    ///
    /// # Returns
    ///
    /// - `f64` - Fractional asset discount in `[0.0, 0.27]`.
    fn active_asset_discount(&self) -> f64 {
        let school: School = self.get_prestige().get_school();
        let mask: u16 = self.get_portfolio().get_relic_mask();
        let mut disc: f64 = if school == School::Pragmatism {
            0.12
        } else {
            0.0
        };
        if SynergyKind::GoldenCompound.is_active(school, mask) {
            disc += 0.15;
        }
        disc
    }

    /// Computes the combined passive Essence multiplier from doctrine, relics, synergies, and buffs.
    ///
    /// # Returns
    ///
    /// - `(f64, f64)` - `(passive_multiplier, compound_bonus)`.
    fn passive_multipliers(&self) -> (f64, f64) {
        let pres: &PrestigeState = self.get_prestige();
        let mask: u16 = self.get_portfolio().get_relic_mask();
        let school: School = pres.get_school();
        let school_mult: f64 = if school == School::Pragmatism {
            1.45
        } else {
            1.0
        };
        let zen_mult: f64 = if pres.get_buff_zen_secs() > 0.0 {
            3.5
        } else {
            1.0
        };
        let ouro_mult: f64 = if self.get_portfolio().has_relic(RelicKind::OuroborosSeal) {
            1.25
        } else {
            1.0
        };
        let ledger_syn: f64 = if SynergyKind::EternalLedger.is_active(school, mask) {
            1.35
        } else {
            1.0
        };
        let compound_bonus: f64 = if school == School::Pragmatism {
            1.55
        } else {
            1.0
        };
        (
            pres.global_multiplier() * school_mult * zen_mult * ouro_mult * ledger_syn,
            compound_bonus,
        )
    }

    /// Computes the base Essence yielded by one stone push before flow and crit scaling.
    ///
    /// # Returns
    ///
    /// - `f64` - Base click Essence.
    fn base_push_power(&self) -> f64 {
        let pres: &PrestigeState = self.get_prestige();
        let active_mult: f64 = if pres.get_buff_active_secs() > 0.0 {
            2.5
        } else {
            1.0
        };
        let ouro_mult: f64 = if self.get_portfolio().has_relic(RelicKind::OuroborosSeal) {
            1.25
        } else {
            1.0
        };
        BASE_PUSH_ESSENCE
            * self.get_portfolio().click_multiplier()
            * pres.global_multiplier()
            * active_mult
            * ouro_mult
    }

    /// Evaluates newly earned achievements and surfaces fanfare + toast when unlocked.
    fn check_new_achievements(&mut self) {
        let flow_ref: FlowEngine = self.get_flow().clone();
        let port_ref: Portfolio = self.get_portfolio().clone();
        let newly: Vec<AchievementId> = self
            .get_mut_prestige()
            .evaluate_achievements(&flow_ref, &port_ref);
        if let Some(first) = newly.first() {
            self.get_sound().play(SoundEvent::Milestone);
            self.get_mut_vfx()
                .trigger_flash(Color::rgba(255, 224, 110, 255), 0.24);
            self.show_toast(format!(
                "★ 成就解锁：{}（全局产出永久 +3%）",
                first.title_zh()
            ));
            let _: bool = self.persist_now();
        }
    }

    /// Executes one sculpted boulder push or Desperate Catch with full slope debris, stride rhythm, lightning, and stereo audio.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to force a critical resonance hit.
    fn execute_push(&mut self, force_crit: bool) {
        let lay: UiLayout = self.active_layout();
        let oc: Point = lay.get_orb_center();
        let ledger_target: Point = lay.get_ledger_anchor();
        let base_click: f64 = self.base_push_power();
        let crit_bonus: f64 = self.get_portfolio().crit_bonus_mult();
        let school: School = self.get_prestige().get_school();
        let frenzy: bool = self.get_prestige().get_buff_frenzy_secs() > 0.0;
        let relic_mask: u16 = self.get_portfolio().get_relic_mask();
        let grip_shield: bool = self.get_prestige().get_buff_grip_shield_secs() > 0.0;
        let outcome: PushOutcome = self.get_mut_flow().push_stone_with_bonuses(
            base_click,
            crit_bonus,
            school,
            [frenzy, force_crit, grip_shield],
            relic_mask,
        );
        let zone_col: Color = self.get_flow().zone_at_altitude().accent_color();
        match outcome {
            PushOutcome::Climbed {
                instant_gain,
                pot_added,
                is_crit,
                crit_mult,
                stride,
                zone_changed,
            } => {
                self.get_mut_portfolio().add_essence(instant_gain);
                let combo: u32 = self.get_flow().get_combo();
                let slope_rad: f32 = self
                    .get_flow()
                    .zone_at_altitude()
                    .slope_degrees()
                    .to_radians();
                let contact_x: f32 = oc.get_x() - lay.get_orb_radius() * 0.42;
                let contact_y: f32 = oc.get_y() + lay.get_orb_radius() * 0.72;
                self.get_mut_vfx().spawn_slope_debris(
                    contact_x,
                    contact_y,
                    if is_crit { 9 } else { 4 },
                    zone_col,
                );
                let friction_col: Color = if self.get_flow().get_surge_secs() > 0.0 {
                    Color::rgba(142, 232, 255, 252)
                } else {
                    Color::rgba(255, 204, 92, 248)
                };
                self.get_mut_vfx().spawn_friction_sparks(
                    contact_x,
                    contact_y,
                    if is_crit {
                        12
                    } else if stride == StrideQuality::Perfect {
                        8
                    } else {
                        5
                    },
                    slope_rad,
                    friction_col,
                );
                if let Some(new_zone) = zone_changed {
                    self.get_sound().play(SoundEvent::ZoneAscend);
                    self.get_mut_vfx().add_zoom_impulse(-0.06);
                    self.get_mut_vfx()
                        .trigger_flash(new_zone.accent_color(), 0.34);
                    self.get_mut_vfx().spawn_harmonic_pulse(
                        oc.get_x(),
                        oc.get_y(),
                        new_zone.accent_color(),
                    );
                    self.get_mut_vfx().trigger_celebration(
                        format!("✦ 踏入新山域 · {} ✦", new_zone.name_zh()),
                        new_zone.subtitle_zh().to_string(),
                        new_zone.accent_color(),
                        oc.get_x(),
                        2.5,
                    );
                }
                if is_crit {
                    self.get_sound().play(SoundEvent::CritResonance);
                    self.set_hitstop_secs(0.042);
                    self.get_mut_vfx().add_trauma(0.64);
                    self.get_mut_vfx().add_zoom_impulse(0.09);
                    self.get_mut_vfx()
                        .trigger_flash(Color::rgba(255, 218, 86, 255), 0.32);
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        34,
                        Color::rgba(255, 224, 92, 255),
                        true,
                    );
                    self.get_mut_vfx().spawn_lightning(
                        oc.get_x(),
                        oc.get_y(),
                        5,
                        195.0,
                        Color::rgba(255, 214, 78, 255),
                    );
                    self.get_mut_vfx().spawn_homing_orbs_to(
                        oc,
                        ledger_target,
                        7,
                        Color::rgba(255, 224, 98, 255),
                    );
                    let lbl: String = format!(
                        "共鸣暴击 x{:.1}! +{}",
                        crit_mult,
                        format_num(instant_gain + pot_added)
                    );
                    self.get_mut_vfx().spawn_float(
                        oc.get_x() - 68.0,
                        oc.get_y() - 48.0,
                        lbl,
                        18.5,
                        Color::rgba(255, 240, 132, 255),
                    );
                } else if stride == StrideQuality::Perfect {
                    let streak: u32 = self.get_flow().get_stride_streak();
                    self.get_sound().play(SoundEvent::PerfectStride(streak));
                    self.get_mut_vfx().add_trauma(0.32);
                    self.get_mut_vfx().add_zoom_impulse(0.045);
                    self.get_mut_vfx().spawn_harmonic_pulse(
                        oc.get_x(),
                        oc.get_y(),
                        Color::rgba(255, 226, 98, 255),
                    );
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        20,
                        Color::rgba(255, 226, 102, 252),
                        false,
                    );
                    self.get_mut_vfx().spawn_homing_orbs_to(
                        oc,
                        ledger_target,
                        3,
                        Color::rgba(255, 228, 118, 252),
                    );
                    self.get_mut_vfx().spawn_float(
                        oc.get_x() - 46.0,
                        oc.get_y() - 40.0,
                        format!(
                            "{} {}连 +{}",
                            FLOAT_PERFECT_ZH,
                            streak,
                            format_num(instant_gain)
                        ),
                        16.0,
                        Color::rgba(255, 238, 148, 255),
                    );
                } else {
                    self.get_sound().play(SoundEvent::PushStone(combo));
                    self.get_mut_vfx().add_trauma(0.20);
                    let spark_col: Color = if self.get_flow().get_in_flow() {
                        Color::rgba(255, 214, 96, 248)
                    } else {
                        zone_col
                    };
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        12,
                        spark_col,
                        combo.is_multiple_of(4),
                    );
                    self.get_mut_vfx()
                        .spawn_homing_orbs_to(oc, ledger_target, 2, spark_col);
                    self.get_mut_vfx().spawn_float(
                        oc.get_x() - 24.0,
                        oc.get_y() - 30.0,
                        format!("+{}", format_num(instant_gain)),
                        14.0,
                        Color::rgba(238, 248, 255, 250),
                    );
                }
            }
            PushOutcome::RollbackTriggered { .. } => {
                self.get_sound().play(SoundEvent::RollbackAlarm);
                self.get_mut_vfx().add_trauma(0.75);
                self.get_mut_vfx().add_zoom_impulse(0.08);
                self.get_mut_vfx()
                    .trigger_flash(Color::rgba(248, 62, 52, 255), 0.36);
                self.get_mut_vfx().spawn_slope_debris(
                    oc.get_x(),
                    oc.get_y() + lay.get_orb_radius() * 0.65,
                    14,
                    Color::rgba(255, 118, 86, 255),
                );
                let alert_copy: &str = if self.is_mobile_layout() {
                    TOAST_ROLLBACK_ALERT_MOBILE_ZH
                } else {
                    TOAST_ROLLBACK_ALERT_ZH
                };
                self.show_toast(alert_copy.to_string());
            }
            PushOutcome::DesperateCatchSaved {
                salvaged_pot,
                adrenaline_bonus,
            } => {
                self.get_mut_portfolio().add_essence(adrenaline_bonus);
                self.get_sound().play(SoundEvent::NearMissSave);
                self.set_hitstop_secs(0.055);
                self.get_mut_vfx().add_trauma(0.72);
                self.get_mut_vfx().add_zoom_impulse(-0.08);
                self.get_mut_vfx()
                    .trigger_flash(Color::rgba(116, 244, 178, 255), 0.42);
                self.get_mut_vfx().spawn_burst(
                    oc.get_x(),
                    oc.get_y(),
                    42,
                    Color::rgba(118, 248, 182, 255),
                    true,
                );
                self.get_mut_vfx().spawn_lightning(
                    oc.get_x(),
                    oc.get_y(),
                    6,
                    220.0,
                    Color::rgba(132, 248, 192, 255),
                );
                self.get_mut_vfx().spawn_float(
                    oc.get_x() - 48.0,
                    oc.get_y() - 44.0,
                    format!("{} 保住 {}", FLOAT_CATCH_ZH, format_num(salvaged_pot)),
                    20.0,
                    Color::rgba(138, 252, 194, 255),
                );
                self.show_toast(format!(
                    "{} (保底 {} · 肾上腺 +{})",
                    TOAST_CATCH_SAVED_ZH,
                    format_num(salvaged_pot),
                    format_num(adrenaline_bonus)
                ));
                self.check_new_achievements();
            }
            PushOutcome::SummitJackpot {
                payout,
                insight_awarded,
            } => {
                self.get_mut_portfolio().add_essence(payout);
                let next_ins: u64 = self
                    .get_prestige()
                    .get_insight()
                    .saturating_add(insight_awarded);
                self.get_mut_prestige().set_insight(next_ins);
                if SynergyKind::SisyphusHappy.is_active(school, relic_mask) {
                    self.get_mut_prestige().set_buff_flow_secs(10.0);
                }
                self.get_sound().play(SoundEvent::Ascend);
                self.set_hitstop_secs(0.085);
                self.get_mut_vfx().add_trauma(1.0);
                self.get_mut_vfx().add_zoom_impulse(-0.11);
                self.get_mut_vfx()
                    .trigger_flash(Color::rgba(255, 228, 112, 255), 0.62);
                self.get_mut_vfx().spawn_burst(
                    oc.get_x(),
                    oc.get_y(),
                    72,
                    Color::rgba(255, 218, 76, 255),
                    true,
                );
                self.get_mut_vfx().spawn_lightning(
                    oc.get_x(),
                    oc.get_y(),
                    9,
                    290.0,
                    Color::rgba(255, 234, 128, 255),
                );
                self.get_mut_vfx().spawn_homing_orbs_to(
                    oc,
                    ledger_target,
                    20,
                    Color::rgba(255, 224, 88, 255),
                );
                self.get_mut_vfx().spawn_float(
                    oc.get_x() - 62.0,
                    oc.get_y() - 52.0,
                    FLOAT_SUMMIT_ZH.to_string(),
                    24.0,
                    Color::rgba(255, 242, 148, 255),
                );
                self.get_mut_vfx().trigger_celebration(
                    UI_CELEB_SUMMIT_TITLE_ZH.to_string(),
                    UI_CELEB_SUMMIT_SUB_ZH.to_string(),
                    Color::rgba(255, 226, 98, 255),
                    oc.get_x(),
                    2.8,
                );
                self.show_toast(format!(
                    "{} (+{} 存在点, +{} 顿悟)",
                    TOAST_SUMMIT_ZH,
                    format_num(payout),
                    insight_awarded
                ));
                self.check_new_achievements();
                let _: bool = self.persist_now();
            }
            PushOutcome::EntropyCollapse {
                lost_pot,
                tragic_resolve_gained,
            } => {
                self.handle_collapse_outcome(lost_pot, tragic_resolve_gained);
            }
        }
    }

    /// Processes a catastrophic tumble outcome, granting Tragic Resolve, Nihilist Insight, and seismic VFX.
    ///
    /// # Arguments
    ///
    /// - `f64` - Unbanked pot lost in the tumble.
    /// - `u64` - Permanent Tragic Resolve earned.
    fn handle_collapse_outcome(&mut self, lost_pot: f64, tragic_resolve_gained: u64) {
        let lay: UiLayout = self.active_layout();
        let oc: Point = lay.get_orb_center();
        self.get_mut_prestige()
            .record_tumble_resolve(tragic_resolve_gained);
        if self.get_prestige().get_school() == School::Nihilism {
            let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
            self.get_mut_prestige().set_insight(next_ins);
        }
        self.get_sound().play(SoundEvent::Collapse);
        self.set_hitstop_secs(0.075);
        self.get_mut_vfx().add_trauma(0.96);
        self.get_mut_vfx().add_zoom_impulse(-0.10);
        self.get_mut_vfx()
            .trigger_flash(Color::rgba(248, 56, 56, 255), 0.52);
        self.get_mut_vfx().spawn_burst(
            oc.get_x(),
            oc.get_y(),
            48,
            Color::rgba(252, 78, 72, 255),
            true,
        );
        self.get_mut_vfx().spawn_slope_debris(
            oc.get_x(),
            oc.get_y() + lay.get_orb_radius() * 0.65,
            18,
            Color::rgba(232, 92, 72, 255),
        );
        self.get_mut_vfx().spawn_lightning(
            oc.get_x(),
            oc.get_y(),
            6,
            230.0,
            Color::rgba(255, 84, 72, 255),
        );
        self.get_mut_vfx().spawn_float(
            oc.get_x() - 42.0,
            oc.get_y() - 38.0,
            format!("{} +{}淬炼", FLOAT_COLLAPSE_ZH, tragic_resolve_gained),
            21.0,
            Color::rgba(255, 114, 114, 255),
        );
        self.show_toast(format!(
            "{} (-{} · +{} 悲剧淬炼)",
            TOAST_COLLAPSE_ZH,
            format_num(lost_pot),
            tragic_resolve_gained
        ));
        let _: bool = self.persist_now();
    }

    /// Resolves the currently active philosophical dilemma or mountain encounter card.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` for Choice A (`[Q]`), `false` for Choice B (`[E]`).
    fn resolve_dilemma(&mut self, choose_a: bool) {
        let Some(dilemma) = self.get_mut_prestige().get_mut_active_dilemma().take() else {
            return;
        };
        let resolved: u32 = self
            .get_prestige()
            .get_dilemmas_resolved()
            .saturating_add(1);
        self.get_mut_prestige().set_dilemmas_resolved(resolved);
        let lay: UiLayout = self.active_layout();
        let oc: Point = lay.get_orb_center();
        match dilemma {
            DilemmaKind::Trolley => {
                if choose_a {
                    let _: f64 = self.get_mut_portfolio().spend_fraction(0.20);
                    let mut counts: [u32; 4] = self.get_portfolio().get_asset_counts();
                    for cnt in &mut counts {
                        *cnt = cnt.saturating_add(1);
                    }
                    self.get_mut_portfolio().set_asset_counts(counts);
                    let next_m: f64 = self.get_prestige().get_permanent_yield_mult() * 1.10;
                    self.get_mut_prestige().set_permanent_yield_mult(next_m);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(TOAST_TROLLEY_A_ZH.to_string());
                } else {
                    let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
                    self.get_mut_prestige().set_insight(next_ins);
                    self.get_mut_prestige().set_buff_flow_secs(14.0);
                    self.get_sound().play(SoundEvent::Ascend);
                    self.show_toast(TOAST_TROLLEY_B_ZH.to_string());
                }
            }
            DilemmaKind::Epicurus => {
                if choose_a {
                    self.get_mut_prestige().set_buff_frenzy_secs(15.0);
                    self.get_mut_prestige().set_frenzy_pullback_armed(true);
                    self.get_sound().play(SoundEvent::CritResonance);
                    self.show_toast(TOAST_EPICURUS_A_ZH.to_string());
                } else {
                    let bonus: f64 = (self.get_portfolio().get_essence() * 0.15).max(30.0);
                    self.get_mut_portfolio().add_essence(bonus);
                    self.get_mut_flow().set_stamina(MAX_GAUGE_VALUE);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(format!("{} (+{})", TOAST_EPICURUS_B_ZH, format_num(bonus)));
                }
            }
            DilemmaKind::StoicControl => {
                if choose_a {
                    self.get_mut_prestige().set_buff_market_lock_secs(30.0);
                    self.get_mut_flow().set_grip(MAX_GAUGE_VALUE);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(TOAST_STOIC_A_ZH.to_string());
                } else {
                    self.get_mut_prestige().set_buff_chaos_secs(20.0);
                    self.get_sound().play(SoundEvent::MarketTrade);
                    self.show_toast(TOAST_STOIC_B_ZH.to_string());
                }
            }
            DilemmaKind::Nietzsche => {
                if choose_a {
                    self.get_mut_flow().set_momentum(0.0);
                    let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
                    self.get_mut_prestige().set_insight(next_ins);
                    self.get_mut_prestige().record_tumble_resolve(2);
                    self.get_sound().play(SoundEvent::Ascend);
                    self.show_toast(TOAST_NIETZSCHE_A_ZH.to_string());
                } else {
                    self.get_mut_flow().set_momentum(1.0);
                    self.get_mut_flow().set_stamina(MAX_GAUGE_VALUE);
                    self.execute_push(true);
                    self.show_toast(TOAST_NIETZSCHE_B_ZH.to_string());
                }
            }
            DilemmaKind::PascalWager => {
                if choose_a {
                    let roll: f64 = self.next_unit();
                    if roll < 0.55 {
                        let cur: f64 = self.get_portfolio().get_essence().max(50.0);
                        self.get_mut_portfolio().add_essence(cur);
                        self.get_sound().play(SoundEvent::Ascend);
                        self.show_toast(format!("{} (+{})", TOAST_PASCAL_WIN_ZH, format_num(cur)));
                    } else {
                        let _: f64 = self.get_mut_portfolio().spend_fraction(0.35);
                        let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
                        self.get_mut_prestige().set_insight(next_ins);
                        self.get_sound().play(SoundEvent::Collapse);
                        self.show_toast(TOAST_PASCAL_LOSE_ZH.to_string());
                    }
                } else {
                    let reward: f64 = (self.get_passive_eps() * 14.0).max(45.0);
                    self.get_mut_portfolio().add_essence(reward);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(format!("{} (+{})", TOAST_PASCAL_B_ZH, format_num(reward)));
                }
            }
            DilemmaKind::Zhuangzi => {
                if choose_a {
                    self.get_mut_prestige().set_buff_zen_secs(20.0);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(TOAST_ZHUANGZI_A_ZH.to_string());
                } else {
                    self.get_mut_prestige().set_buff_active_secs(20.0);
                    self.get_mut_flow().set_grip(MAX_GAUGE_VALUE);
                    self.get_sound().play(SoundEvent::CritResonance);
                    self.show_toast(TOAST_ZHUANGZI_B_ZH.to_string());
                }
            }
            DilemmaKind::GodsBargain => {
                if choose_a {
                    let next_alt: f32 = (self.get_flow().get_altitude() + 18.0).min(96.0);
                    self.get_mut_flow().set_altitude(next_alt);
                    self.get_mut_flow()
                        .set_zone(MountainZone::from_altitude(next_alt));
                    self.get_mut_prestige().set_buff_flow_secs(12.0);
                    self.get_sound().play(SoundEvent::ZoneAscend);
                    self.show_toast(TOAST_GODS_A_ZH.to_string());
                } else {
                    let next_m: f64 = self.get_prestige().get_permanent_yield_mult() * 1.08;
                    self.get_mut_prestige().set_permanent_yield_mult(next_m);
                    let bonus: f64 = (self.get_portfolio().get_essence() * 0.20).max(40.0);
                    self.get_mut_portfolio().add_essence(bonus);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(format!("{} (+{})", TOAST_GODS_B_ZH, format_num(bonus)));
                }
            }
            DilemmaKind::RockslideOmen => {
                if choose_a {
                    let next_pot: f64 = (self.get_flow().get_pending_pot() * 1.85).max(50.0);
                    self.get_mut_flow().set_pending_pot(next_pot);
                    let next_grip: f32 = (self.get_flow().get_grip() - 25.0).max(12.0);
                    self.get_mut_flow().set_grip(next_grip);
                    self.get_sound().play(SoundEvent::CritResonance);
                    self.show_toast(TOAST_ROCKSLIDE_A_ZH.to_string());
                } else {
                    self.get_mut_flow().set_grip(MAX_GAUGE_VALUE);
                    self.get_mut_flow().set_stamina(MAX_GAUGE_VALUE);
                    self.get_mut_prestige().set_buff_grip_shield_secs(12.0);
                    self.get_sound().play(SoundEvent::NearMissSave);
                    self.show_toast(TOAST_ROCKSLIDE_B_ZH.to_string());
                }
            }
            DilemmaKind::RivalEcho => {
                if choose_a {
                    self.get_mut_flow().set_surge_secs(7.0);
                    self.get_mut_flow().set_in_flow(true);
                    self.get_mut_flow().set_ever_flowed(true);
                    self.get_sound().play(SoundEvent::SurgeIgnite);
                    self.execute_push(true);
                    self.show_toast(TOAST_RIVAL_A_ZH.to_string());
                } else {
                    let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
                    self.get_mut_prestige().set_insight(next_ins);
                    let next_st: u32 = self.get_flow().get_stride_streak().saturating_add(5);
                    self.get_mut_flow().set_stride_streak(next_st);
                    if next_st > self.get_flow().get_best_stride_streak() {
                        self.get_mut_flow().set_best_stride_streak(next_st);
                    }
                    self.get_sound().play(SoundEvent::PerfectStride(next_st));
                    self.show_toast(TOAST_RIVAL_B_ZH.to_string());
                }
            }
            DilemmaKind::ExistentialTemptation => {
                if choose_a {
                    let windfall: f64 = (self.get_passive_eps() * 25.0).max(120.0);
                    self.get_mut_portfolio().add_essence(windfall);
                    self.get_mut_flow().set_altitude(0.0);
                    self.get_mut_flow()
                        .set_zone(MountainZone::TartarusFoothills);
                    self.get_mut_flow().set_pending_pot(0.0);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(format!("{} (+{})", TOAST_TEMPT_A_ZH, format_num(windfall)));
                } else {
                    let next_m: f64 = self.get_prestige().get_permanent_yield_mult() * 1.12;
                    self.get_mut_prestige().set_permanent_yield_mult(next_m);
                    let next_pot: f64 = (self.get_flow().get_pending_pot() * 2.0).max(60.0);
                    self.get_mut_flow().set_pending_pot(next_pot);
                    self.get_sound().play(SoundEvent::Ascend);
                    self.show_toast(TOAST_TEMPT_B_ZH.to_string());
                }
            }
        }
        self.get_mut_vfx().add_trauma(0.45);
        self.get_mut_vfx()
            .trigger_flash(Color::rgba(255, 224, 118, 255), 0.26);
        self.get_mut_vfx().spawn_burst(
            oc.get_x(),
            oc.get_y(),
            28,
            Color::rgba(255, 214, 96, 245),
            true,
        );
        self.get_mut_vfx().spawn_lightning(
            oc.get_x(),
            oc.get_y(),
            4,
            175.0,
            Color::rgba(255, 224, 120, 255),
        );
        let _: bool = self.persist_now();
    }

    /// Applies an interactive UI, touch, or keyboard action to the active game state.
    ///
    /// # Arguments
    ///
    /// - `UiAction` - Action to execute.
    fn apply_action(&mut self, action: UiAction) {
        let lay: UiLayout = self.active_layout();
        let oc: Point = lay.get_orb_center();
        let ledger_target: Point = lay.get_ledger_anchor();
        match action {
            UiAction::ContinueOrStart => {
                let had_save: bool = self.get_save().get_has_saved_run();
                self.set_screen(UiScreen::Playing);
                self.get_sound().play(SoundEvent::CashOut);
                self.get_mut_vfx()
                    .trigger_flash(Color::rgba(255, 224, 116, 255), 0.28);
                self.get_mut_vfx().spawn_burst(
                    oc.get_x(),
                    oc.get_y(),
                    28,
                    Color::rgba(255, 218, 96, 255),
                    true,
                );
                let is_mobile: bool = self.is_mobile_layout();
                self.show_toast(if had_save {
                    TOAST_RESUMED_SAVE_ZH.to_string()
                } else if is_mobile {
                    TOAST_WELCOME_MOBILE_ZH.to_string()
                } else {
                    TOAST_WELCOME_ZH.to_string()
                });
            }
            UiAction::StartNewRun => {
                self.get_mut_save().clear_run_save();
                self.set_portfolio(Portfolio::create());
                self.set_market(MarketEngine::create());
                self.set_flow(FlowEngine::create());
                self.set_prestige(PrestigeState::create());
                self.set_display_boulder_rot(0.0);
                self.set_display_stride_anim(0.0);
                self.set_screen(UiScreen::Playing);
                self.get_sound().play(SoundEvent::Ascend);
                self.get_mut_vfx()
                    .trigger_flash(Color::rgba(255, 224, 116, 255), 0.34);
                let welcome_copy: &str = if self.is_mobile_layout() {
                    TOAST_WELCOME_MOBILE_ZH
                } else {
                    TOAST_WELCOME_ZH
                };
                self.show_toast(welcome_copy.to_string());
                let _: bool = self.persist_now();
            }
            UiAction::ResumeGame => {
                self.set_screen(UiScreen::Playing);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::SaveNow => {
                let _: bool = self.persist_now();
                self.get_sound().play(SoundEvent::CashOut);
                self.show_toast(TOAST_SAVED_OK_ZH.to_string());
            }
            UiAction::ToggleHelp => {
                if self.get_screen() == UiScreen::Help {
                    let ret: UiScreen = self.get_help_return();
                    self.set_screen(ret);
                } else {
                    let cur: UiScreen = self.get_screen();
                    if matches!(cur, UiScreen::Title | UiScreen::Playing | UiScreen::Paused) {
                        self.set_help_return(cur);
                    }
                    self.set_screen(UiScreen::Help);
                }
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleCodex => {
                if self.get_screen() == UiScreen::Codex {
                    let ret: UiScreen = self.get_help_return();
                    self.set_screen(ret);
                } else {
                    let cur: UiScreen = self.get_screen();
                    if matches!(cur, UiScreen::Title | UiScreen::Playing | UiScreen::Paused) {
                        self.set_help_return(cur);
                    }
                    self.set_screen(UiScreen::Codex);
                }
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::SelectCodexTab(tab) => {
                self.set_codex_tab(tab);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleSettings => {
                if self.get_screen() == UiScreen::Settings {
                    let ret: UiScreen = self.get_help_return();
                    self.set_screen(ret);
                } else {
                    let cur: UiScreen = self.get_screen();
                    if matches!(cur, UiScreen::Title | UiScreen::Playing | UiScreen::Paused) {
                        self.set_help_return(cur);
                    }
                    self.set_screen(UiScreen::Settings);
                }
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::CycleGraphicsQuality => {
                let mut s: GameSettings = self.get_settings();
                s.set_graphics_quality(s.get_graphics_quality().next());
                self.apply_and_save_settings(s);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleCameraShake => {
                let mut s: GameSettings = self.get_settings();
                s.set_camera_shake(!s.get_camera_shake());
                self.apply_and_save_settings(s);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::CycleAudioVolume => {
                let mut s: GameSettings = self.get_settings();
                if s.get_muted() {
                    s.set_muted(false);
                    s.set_audio_volume(1.0);
                } else if s.get_audio_volume() > 0.85 {
                    s.set_audio_volume(0.65);
                } else if s.get_audio_volume() > 0.45 {
                    s.set_audio_volume(0.30);
                } else {
                    s.set_muted(true);
                }
                self.apply_and_save_settings(s);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleRhythmGuide => {
                let mut s: GameSettings = self.get_settings();
                s.set_rhythm_guide(!s.get_rhythm_guide());
                self.apply_and_save_settings(s);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::OpenPause => {
                let _: bool = self.persist_now();
                self.set_screen(UiScreen::Paused);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleMute => {
                let mut s: GameSettings = self.get_settings();
                let next_muted: bool = !s.get_muted();
                s.set_muted(next_muted);
                self.apply_and_save_settings(s);
                self.show_toast(if next_muted {
                    TOAST_MUTED_ZH.to_string()
                } else {
                    TOAST_UNMUTED_ZH.to_string()
                });
            }
            UiAction::ReturnTitle => {
                let _: bool = self.persist_now();
                self.set_screen(UiScreen::Title);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::SelectMobileTab(tab) => {
                if self.get_mobile_tab() != tab {
                    self.set_mobile_tab(tab);
                    self.get_sound().play(SoundEvent::UiClick);
                }
            }
            UiAction::PushStone => {
                self.execute_push(false);
            }
            UiAction::TriggerSurge => {
                let school: School = self.get_prestige().get_school();
                let hermes: bool = self.get_portfolio().has_relic(RelicKind::HermesSandals);
                if self.get_mut_flow().activate_surge(school, hermes) {
                    self.get_sound().play(SoundEvent::SurgeIgnite);
                    self.get_mut_vfx().add_trauma(0.55);
                    self.get_mut_vfx().add_zoom_impulse(0.12);
                    self.get_mut_vfx()
                        .trigger_flash(Color::rgba(255, 208, 72, 255), 0.34);
                    self.get_mut_vfx().spawn_speed_lines(
                        lay.get_center_panel(),
                        16,
                        Color::rgba(255, 224, 102, 245),
                    );
                    self.show_toast(TOAST_SURGE_ON_ZH.to_string());
                } else {
                    self.show_toast(TOAST_SURGE_LOCKED_ZH.to_string());
                }
            }
            UiAction::CashOut => {
                let school: School = self.get_prestige().get_school();
                let payout: f64 = self.get_mut_flow().cash_out(school);
                if payout > 0.0 {
                    self.get_mut_portfolio().add_essence(payout);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.set_hitstop_secs(0.035);
                    self.get_mut_vfx().add_trauma(0.46);
                    self.get_mut_vfx()
                        .trigger_flash(Color::rgba(96, 244, 168, 255), 0.25);
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        32,
                        Color::rgba(104, 244, 172, 255),
                        true,
                    );
                    self.get_mut_vfx().spawn_homing_orbs_to(
                        oc,
                        ledger_target,
                        12,
                        Color::rgba(112, 248, 176, 255),
                    );
                    self.get_mut_vfx().spawn_float(
                        oc.get_x() - 48.0,
                        oc.get_y() - 38.0,
                        format!("落袋 +{}", format_num(payout)),
                        18.5,
                        Color::rgba(132, 252, 184, 255),
                    );
                    let _: bool = self.persist_now();
                }
            }
            UiAction::BuyAsset(kind) => {
                let disc: f64 = self.active_asset_discount();
                if self.get_mut_portfolio().buy_asset_with_discount(kind, disc) {
                    self.get_sound().play(SoundEvent::BuyAsset);
                    let btn: Rect = lay.get_asset_btns()[kind.index()];
                    let (bx, by): (f32, f32) = if btn.get_width() > 1.0 {
                        (
                            btn.get_x() + btn.get_width() * 0.5,
                            btn.get_y() + btn.get_height() * 0.5,
                        )
                    } else {
                        (oc.get_x(), oc.get_y())
                    };
                    self.get_mut_vfx().add_trauma(0.22);
                    self.get_mut_vfx().spawn_burst(
                        bx,
                        by,
                        16,
                        Color::rgba(104, 242, 168, 255),
                        true,
                    );
                    let cnt: u32 = self.get_portfolio().asset_count(kind);
                    self.show_toast(format!("已购入 {} (当前 ×{})", kind.name_zh(), cnt));
                } else {
                    self.show_toast(TOAST_NO_FUNDS_ZH.to_string());
                }
            }
            UiAction::BuyShard => {
                let price: f64 = self.get_market().get_price();
                let bought: f64 = self.get_mut_portfolio().buy_shards_half(price);
                if bought > 0.0 {
                    self.get_sound().play(SoundEvent::MarketTrade);
                    let btn: Rect = lay.get_buy_shard_btn();
                    let (bx, by): (f32, f32) = if btn.get_width() > 1.0 {
                        (
                            btn.get_x() + btn.get_width() * 0.5,
                            btn.get_y() + btn.get_height() * 0.5,
                        )
                    } else {
                        (oc.get_x(), oc.get_y())
                    };
                    self.get_mut_vfx().add_trauma(0.20);
                    self.get_mut_vfx().spawn_burst(
                        bx,
                        by,
                        14,
                        Color::rgba(116, 206, 255, 255),
                        true,
                    );
                    self.show_toast(format!("做多建仓 {:.2} 金碎片 @ {:.1}", bought, price));
                    self.check_new_achievements();
                } else {
                    self.show_toast(TOAST_NO_FUNDS_ZH.to_string());
                }
            }
            UiAction::SellShard => {
                let price: f64 = self.get_market().get_price();
                let school: School = self.get_prestige().get_school();
                let mask: u16 = self.get_portfolio().get_relic_mask();
                let mut arb_mult: f64 = if school == School::Pragmatism {
                    1.45
                } else {
                    1.0
                };
                if SynergyKind::GoldenCompound.is_active(school, mask) {
                    arb_mult *= 1.30;
                }
                let (proceeds, profit): (f64, f64) =
                    self.get_mut_portfolio().sell_all_shards(price, arb_mult);
                if proceeds > 0.0 {
                    self.get_sound().play(SoundEvent::CashOut);
                    let btn: Rect = lay.get_sell_shard_btn();
                    let origin: Point = if btn.get_width() > 1.0 {
                        Point::new(
                            btn.get_x() + btn.get_width() * 0.5,
                            btn.get_y() + btn.get_height() * 0.5,
                        )
                    } else {
                        oc
                    };
                    self.get_mut_vfx().add_trauma(0.34);
                    self.get_mut_vfx().spawn_burst(
                        origin.get_x(),
                        origin.get_y(),
                        22,
                        Color::rgba(255, 218, 86, 255),
                        true,
                    );
                    self.get_mut_vfx().spawn_homing_orbs_to(
                        origin,
                        ledger_target,
                        10,
                        Color::rgba(255, 224, 96, 255),
                    );
                    self.show_toast(format!(
                        "平仓回笼 {} (净盈亏 {:+.1})",
                        format_num(proceeds),
                        profit
                    ));
                    self.check_new_achievements();
                } else {
                    self.show_toast(TOAST_NO_SHARDS_ZH.to_string());
                }
            }
            UiAction::ToggleShortHedge => {
                let price: f64 = self.get_market().get_price();
                if self.get_portfolio().get_short_stake() > 1e-4 {
                    let school: School = self.get_prestige().get_school();
                    let mask: u16 = self.get_portfolio().get_relic_mask();
                    let mut bonus: f64 = if school == School::Nihilism {
                        1.40
                    } else {
                        1.0
                    };
                    if SynergyKind::VoidAlchemy.is_active(school, mask) {
                        bonus *= 1.50;
                    }
                    let (payout, net): (f64, f64) =
                        self.get_mut_portfolio().close_short_hedge(price, bonus);
                    self.get_sound().play(SoundEvent::CashOut);
                    self.get_mut_vfx().add_trauma(0.34);
                    self.get_mut_vfx().spawn_homing_orbs_to(
                        oc,
                        ledger_target,
                        8,
                        Color::rgba(208, 148, 255, 255),
                    );
                    self.show_toast(format!(
                        "平空结算 {} (净盈亏 {:+.1})",
                        format_num(payout),
                        net
                    ));
                    self.check_new_achievements();
                } else {
                    let staked: f64 = self.get_mut_portfolio().open_short_hedge(price);
                    if staked > 0.0 {
                        self.get_sound().play(SoundEvent::MarketTrade);
                        self.show_toast(format!(
                            "已开立 {} 做空对冲 @ {:.1}（指数下跌获利）",
                            format_num(staked),
                            price
                        ));
                        self.check_new_achievements();
                    } else {
                        self.show_toast(TOAST_NO_FUNDS_ZH.to_string());
                    }
                }
            }
            UiAction::SelectSchool(school) => {
                self.get_mut_prestige().adopt_school(school);
                self.get_sound().play(SoundEvent::MarketTrade);
                self.get_mut_vfx()
                    .spawn_burst(oc.get_x(), oc.get_y(), 16, school.color(), true);
                self.show_toast(format!(
                    "切换学派：{} · {}",
                    school.name_zh(),
                    school.desc_zh()
                ));
                self.check_new_achievements();
            }
            UiAction::ForgeRelic(relic) => {
                if self.get_portfolio().has_relic(relic) {
                    self.show_toast(TOAST_RELIC_ALREADY_ZH.to_string());
                    return;
                }
                let cost: u64 = relic.insight_cost();
                let cur_ins: u64 = self.get_prestige().get_insight();
                if cur_ins < cost {
                    self.show_toast(TOAST_RELIC_NO_INSIGHT_ZH.to_string());
                    return;
                }
                self.get_mut_prestige().set_insight(cur_ins - cost);
                let _: bool = self.get_mut_portfolio().unlock_relic(relic);
                self.get_sound().play(SoundEvent::RelicUnlock);
                self.get_mut_vfx().trigger_flash(relic.color(), 0.36);
                self.show_toast(format!(
                    "★ 锻造圣物：{} · {}",
                    relic.name_zh(),
                    relic.desc_zh()
                ));
                self.check_new_achievements();
                let _: bool = self.persist_now();
            }
            UiAction::ChooseDilemma(choose_a) => {
                self.resolve_dilemma(choose_a);
            }
            UiAction::Ascend => {
                let run_ess: f64 = self.get_portfolio().get_run_essence();
                let run_school: School = self.get_prestige().get_school();
                let run_summits: u32 = self.get_flow().get_total_summits();
                let run_saves: u32 = self.get_flow().get_total_near_miss_saves();
                let run_secs: f32 = self.get_prestige().get_run_play_secs();
                let gained: u64 = self.get_mut_prestige().perform_ascension(run_ess);
                if gained > 0 {
                    let asc_num: u32 = self.get_prestige().get_ascensions();
                    self.get_mut_prestige().record_run_history(RunRecord {
                        ascension_num: asc_num,
                        school: run_school,
                        run_essence: run_ess,
                        summits: run_summits,
                        near_misses: run_saves,
                        play_secs: run_secs,
                    });
                    self.get_mut_portfolio().reset_for_ascension_with_relics();
                    self.get_mut_flow().reset_for_ascension();
                    self.get_sound().play(SoundEvent::Ascend);
                    self.set_hitstop_secs(0.095);
                    self.get_mut_vfx().add_trauma(1.0);
                    self.get_mut_vfx().add_zoom_impulse(-0.12);
                    self.get_mut_vfx()
                        .trigger_flash(Color::rgba(255, 234, 136, 255), 0.72);
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        80,
                        Color::rgba(255, 224, 108, 255),
                        true,
                    );
                    self.get_mut_vfx().spawn_lightning(
                        oc.get_x(),
                        oc.get_y(),
                        10,
                        320.0,
                        Color::rgba(255, 238, 148, 255),
                    );
                    self.get_mut_vfx().trigger_celebration(
                        format!("✦ 永恒轮回 #{} 飞升 ✦", asc_num),
                        UI_CELEB_ASCEND_SUB_ZH.to_string(),
                        Color::rgba(232, 182, 255, 255),
                        oc.get_x(),
                        3.0,
                    );
                    self.set_display_boulder_rot(0.0);
                    self.set_display_stride_anim(0.0);
                    self.show_toast(format!(
                        "永恒轮回 #{} 完成！获得 +{} 顿悟 (全局倍率 x{:.2})",
                        asc_num,
                        gained,
                        self.get_prestige().global_multiplier()
                    ));
                    self.check_new_achievements();
                    let _: bool = self.persist_now();
                } else {
                    self.show_toast(TOAST_ASCEND_LOCKED_ZH.to_string());
                }
            }
        }
    }

    /// Polls keyboard shortcuts for the currently active screen across desktop and WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input snapshot.
    ///
    /// # Returns
    ///
    /// - `Option<UiAction>` - Keyboard-triggered UI action, if any.
    fn poll_hotkeys(&self, input: &InputState) -> Option<UiAction> {
        let screen: UiScreen = self.get_screen();
        if input.is_key_just_pressed(KeyCode::Escape) {
            return match screen {
                UiScreen::Title => None,
                UiScreen::Playing => Some(UiAction::OpenPause),
                UiScreen::Paused => Some(UiAction::ResumeGame),
                UiScreen::Help => Some(UiAction::ToggleHelp),
                UiScreen::Codex => Some(UiAction::ToggleCodex),
                UiScreen::Settings => Some(UiAction::ToggleSettings),
            };
        }
        if screen == UiScreen::Title {
            if input.is_key_just_pressed(KeyCode::Space)
                || input.is_key_just_pressed(KeyCode::Enter)
            {
                return Some(UiAction::ContinueOrStart);
            }
            if Self::key_just_ch(input, 'x') {
                return Some(UiAction::ToggleCodex);
            }
            if Self::key_just_ch(input, 'o') {
                return Some(UiAction::ToggleSettings);
            }
            if Self::key_just_ch(input, 'h') {
                return Some(UiAction::ToggleHelp);
            }
            return None;
        }
        if screen == UiScreen::Help {
            if Self::key_just_ch(input, 'h') {
                return Some(UiAction::ToggleHelp);
            }
            return None;
        }
        if screen == UiScreen::Codex {
            if Self::key_just_ch(input, 'x') {
                return Some(UiAction::ToggleCodex);
            }
            return None;
        }
        if screen == UiScreen::Settings {
            if Self::key_just_ch(input, 'o') {
                return Some(UiAction::ToggleSettings);
            }
            return None;
        }
        if screen == UiScreen::Paused {
            return None;
        }
        if input.is_key_just_pressed(KeyCode::Tab) {
            return Some(UiAction::SelectMobileTab(self.get_mobile_tab().next()));
        }
        if self.get_prestige().try_get_active_dilemma().is_some() {
            if Self::key_just_ch(input, 'q') {
                return Some(UiAction::ChooseDilemma(true));
            }
            if Self::key_just_ch(input, 'e') {
                return Some(UiAction::ChooseDilemma(false));
            }
        }
        if input.is_key_just_pressed(KeyCode::Space) {
            return Some(UiAction::PushStone);
        }
        if Self::key_just_ch(input, 'f') {
            return Some(UiAction::TriggerSurge);
        }
        if Self::key_just_ch(input, 'c') {
            return Some(UiAction::CashOut);
        }
        if Self::key_just_ch(input, '1') {
            return Some(UiAction::BuyAsset(AssetKind::Labor));
        }
        if Self::key_just_ch(input, '2') {
            return Some(UiAction::BuyAsset(AssetKind::Capital));
        }
        if Self::key_just_ch(input, '3') {
            return Some(UiAction::BuyAsset(AssetKind::Credit));
        }
        if Self::key_just_ch(input, '4') {
            return Some(UiAction::BuyAsset(AssetKind::Algorithm));
        }
        if Self::key_just_ch(input, 'b') {
            return Some(UiAction::BuyShard);
        }
        if Self::key_just_ch(input, 's') {
            return Some(UiAction::SellShard);
        }
        if Self::key_just_ch(input, 'v') {
            return Some(UiAction::ToggleShortHedge);
        }
        if Self::key_just_ch(input, 'a') {
            return Some(UiAction::Ascend);
        }
        if Self::key_just_ch(input, 'x') {
            return Some(UiAction::ToggleCodex);
        }
        if Self::key_just_ch(input, 'o') {
            return Some(UiAction::ToggleSettings);
        }
        if Self::key_just_ch(input, 'm') {
            return Some(UiAction::ToggleMute);
        }
        if Self::key_just_ch(input, 'h') {
            return Some(UiAction::ToggleHelp);
        }
        None
    }
}

/// Implements [`GameScene`] for [`SisyphusScene`].
impl GameScene for SisyphusScene {
    /// Advances economics, psychology, slope physics, rollbacks, auto-save, hit-stop, VFX, audio, and touch/pointer input.
    ///
    /// # Arguments
    ///
    /// - `f32` - Fixed simulation delta time in seconds.
    /// - `&InputState` - Current frame input snapshot.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let safe_dt: f32 = if dt.is_finite() {
            dt.clamp(1e-4, 0.05)
        } else {
            FIXED_STEP_SECS
        };
        self.refresh_safe_insets();
        self.set_pointer(input.get_pointer_position());
        if self.get_toast_timer() > 0.0 {
            self.set_toast_timer((self.get_toast_timer() - safe_dt).max(0.0));
        }
        if let Some(action) = self.poll_hotkeys(input) {
            self.apply_action(action);
        } else {
            let ptr: Point = input.get_pointer_position();
            let has_dilemma: bool = self.get_prestige().try_get_active_dilemma().is_some();
            let has_save: bool = self.get_save().get_has_saved_run();
            let is_mobile_play: bool =
                self.get_screen() == UiScreen::Playing && self.is_mobile_layout() && !has_dilemma;
            if is_mobile_play {
                if input.is_button_just_pressed(PointerButton::Primary) {
                    self.set_swipe_active(true);
                    self.set_swipe_start_x(ptr.get_x());
                    self.set_swipe_start_y(ptr.get_y());
                }
                if input.is_button_just_released(PointerButton::Primary) && self.get_swipe_active()
                {
                    let dx: f32 = ptr.get_x() - self.get_swipe_start_x();
                    let dy: f32 = ptr.get_y() - self.get_swipe_start_y();
                    self.set_swipe_active(false);
                    if dx.abs() >= 56.0 && dx.abs() > dy.abs() * 1.4 {
                        let next_tab: MobileTab = if dx < 0.0 {
                            self.get_mobile_tab().next()
                        } else {
                            self.get_mobile_tab().next().next()
                        };
                        self.apply_action(UiAction::SelectMobileTab(next_tab));
                    } else if dx.hypot(dy) < 24.0
                        && let Some(action) = hit_test_ui_point(
                            ptr,
                            (self.get_vp_w(), self.get_vp_h()),
                            self.get_safe_insets(),
                            (
                                self.get_screen(),
                                self.get_mobile_tab(),
                                self.get_codex_tab(),
                                has_dilemma,
                                has_save,
                            ),
                        )
                    {
                        self.apply_action(action);
                    }
                } else if !input.is_button_down(PointerButton::Primary) && self.get_swipe_active() {
                    self.set_swipe_active(false);
                }
            } else {
                self.set_swipe_active(false);
                if let Some(action) = poll_ui_click(
                    input,
                    (self.get_vp_w(), self.get_vp_h()),
                    self.get_safe_insets(),
                    (
                        self.get_screen(),
                        self.get_mobile_tab(),
                        self.get_codex_tab(),
                        has_dilemma,
                        has_save,
                    ),
                ) {
                    self.apply_action(action);
                }
            }
        }
        let is_playing: bool = self.get_screen() == UiScreen::Playing;
        let danger_norm: f32 = if self.get_flow().get_rollback_active() {
            1.0
        } else {
            ((self.get_flow().get_altitude() - 50.0) / 50.0).clamp(0.0, 1.0)
        };
        self.get_sound().sync_ambience(
            is_playing,
            self.get_flow().get_momentum(),
            danger_norm,
            self.get_flow().get_in_flow(),
        );
        if self.get_hitstop_secs() > 0.0 {
            self.set_hitstop_secs((self.get_hitstop_secs() - safe_dt).max(0.0));
            self.get_mut_vfx().update(safe_dt * 0.35);
            return;
        }
        self.set_anim_time(self.get_anim_time() + safe_dt);
        self.get_mut_vfx().update(safe_dt);
        if !is_playing {
            return;
        }
        let target_rot: f32 = self.get_flow().get_boulder_rot();
        let target_stride: f32 = self.get_flow().get_sisyphus_stride_anim();
        let smooth_k: f32 = (safe_dt * 14.0).clamp(0.0, 1.0);
        let cur_rot: f32 = self.get_display_boulder_rot();
        let cur_stride: f32 = self.get_display_stride_anim();
        self.set_display_boulder_rot(cur_rot + (target_rot - cur_rot) * smooth_k);
        self.set_display_stride_anim(cur_stride + (target_stride - cur_stride) * smooth_k);
        if self.get_flow().get_surge_secs() > 0.0 || self.get_flow().get_rollback_active() {
            let next_sv: f32 = self.get_surge_vfx_accum() + safe_dt;
            if next_sv >= 0.085 {
                self.set_surge_vfx_accum(0.0);
                let lay: UiLayout = self.active_layout();
                let arena: Rect = lay.get_center_panel();
                let oc: Point = lay.get_orb_center();
                let slope_rad: f32 = self
                    .get_flow()
                    .zone_at_altitude()
                    .slope_degrees()
                    .to_radians();
                if self.get_flow().get_rollback_active() {
                    self.get_mut_vfx().spawn_friction_sparks(
                        oc.get_x(),
                        oc.get_y() + lay.get_orb_radius() * 0.72,
                        6,
                        slope_rad,
                        Color::rgba(255, 92, 68, 250),
                    );
                } else {
                    self.get_mut_vfx()
                        .spawn_speed_lines(arena, 5, Color::rgba(255, 224, 108, 224));
                    self.get_mut_vfx().spawn_friction_sparks(
                        oc.get_x() - lay.get_orb_radius() * 0.40,
                        oc.get_y() + lay.get_orb_radius() * 0.72,
                        4,
                        slope_rad,
                        Color::rgba(146, 232, 255, 245),
                    );
                    self.get_mut_vfx().spawn_lightning(
                        oc.get_x(),
                        oc.get_y(),
                        1,
                        lay.get_orb_radius() * 1.65,
                        Color::rgba(136, 226, 255, 238),
                    );
                }
            } else {
                self.set_surge_vfx_accum(next_sv);
            }
        }
        let (spawned, pullback_fired): (bool, bool) = self.get_mut_prestige().tick(safe_dt);
        if spawned {
            self.get_sound().play(SoundEvent::DilemmaAppear);
            self.get_mut_vfx().add_trauma(0.40);
            self.get_mut_vfx()
                .trigger_flash(Color::rgba(255, 214, 96, 255), 0.22);
            let dilemma_copy: &str = if self.is_mobile_layout() {
                TOAST_DILEMMA_SPAWN_MOBILE_ZH
            } else {
                TOAST_DILEMMA_SPAWN_ZH
            };
            self.show_toast(dilemma_copy.to_string());
        }
        if pullback_fired {
            self.get_mut_market().trigger_pullback();
            self.get_sound().play(SoundEvent::Collapse);
            self.get_mut_vfx().add_trauma(0.55);
            self.show_toast(TOAST_FRENZY_PULLBACK_ZH.to_string());
        }
        let locked: bool = self.get_prestige().get_buff_market_lock_secs() > 0.0;
        let chaos: bool = self.get_prestige().get_buff_chaos_secs() > 0.0;
        self.get_mut_market().update(safe_dt, locked, chaos);
        let school: School = self.get_prestige().get_school();
        let forced_flow: bool = self.get_prestige().get_buff_flow_secs() > 0.0;
        let relic_mask: u16 = self.get_portfolio().get_relic_mask();
        if let Some(PushOutcome::EntropyCollapse {
            lost_pot,
            tragic_resolve_gained,
        }) = self
            .get_mut_flow()
            .tick_with_relics(safe_dt, school, forced_flow, relic_mask)
        {
            self.handle_collapse_outcome(lost_pot, tragic_resolve_gained);
        }
        let (passive_mult, compound_bonus): (f64, f64) = self.passive_multipliers();
        let price: f64 = self.get_market().get_price();
        let eps: f64 =
            self.get_portfolio()
                .passive_income_per_sec(price, passive_mult, compound_bonus);
        self.set_passive_eps(eps);
        if eps > 0.0 {
            self.get_mut_portfolio().add_essence(eps * safe_dt as f64);
            let next_acc: f32 = self.get_passive_orb_accum() + safe_dt;
            if next_acc >= 0.85 {
                self.set_passive_orb_accum(0.0);
                let lay: UiLayout = self.active_layout();
                let bar: Rect = lay.get_top_bar();
                let origin: Point = Point::new(bar.get_x() + 96.0, bar.bottom() + 14.0);
                self.get_mut_vfx().spawn_homing_orbs_to(
                    origin,
                    lay.get_ledger_anchor(),
                    1,
                    Color::rgba(104, 240, 168, 255),
                );
            } else {
                self.set_passive_orb_accum(next_acc);
            }
        }
        let total_assets: u32 = self.total_owned_assets();
        let arb_profit: f64 = self.get_portfolio().get_total_arbitrage_profit();
        let ascensions: u32 = self.get_prestige().get_ascensions();
        let (ms_label, ms_frac, ms_done): (&'static str, f32, bool) = self
            .get_mut_flow()
            .evaluate_milestone(total_assets, arb_profit, ascensions);
        self.set_milestone_label(ms_label);
        self.set_milestone_frac(ms_frac);
        if ms_done {
            let bonus: f64 = (self.get_portfolio().get_essence() * 0.12).max(25.0);
            self.get_mut_portfolio().add_essence(bonus);
            self.get_sound().play(SoundEvent::Milestone);
            self.get_mut_vfx().add_trauma(0.38);
            self.get_mut_vfx()
                .trigger_flash(Color::rgba(255, 224, 106, 255), 0.24);
            self.show_toast(format!("里程碑达成：{} (+{})", ms_label, format_num(bonus)));
            self.check_new_achievements();
        }
        let next_auto: f32 = self.get_save().get_autosave_accum() + safe_dt;
        if next_auto >= AUTOSAVE_INTERVAL_SECS {
            self.get_mut_save().set_autosave_accum(0.0);
            let _: bool = self.persist_now();
        } else {
            self.get_mut_save().set_autosave_accum(next_auto);
        }
    }

    /// Smooths the displayed frame-rate counter from variable per-frame delta time.
    ///
    /// # Arguments
    ///
    /// - `f32` - Variable frame delta time in seconds.
    /// - `&InputState` - Current frame input snapshot.
    fn update(&mut self, dt: f32, _input: &InputState) {
        if dt.is_finite() && dt > 1e-4 && dt < 1.0 {
            let inst_fps: f32 = 1.0 / dt;
            self.set_fps(self.get_fps() * 0.90 + inst_fps * 0.10);
        }
    }

    /// Renders the monumental 4-zone atmospheric backdrop, safe-area-bounded HUD, and pooled high-impact VFX.
    ///
    /// # Arguments
    ///
    /// - `f32` - Interpolation alpha between fixed updates.
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let vp: Size = ctx.viewport_size();
        let vp_w: f32 = vp.get_width().max(320.0);
        let vp_h: f32 = vp.get_height().max(240.0);
        self.set_vp_w(vp_w);
        self.set_vp_h(vp_h);
        self.refresh_safe_insets();
        let in_flow_or_surge: bool =
            self.get_flow().get_in_flow() || self.get_flow().get_surge_secs() > 0.0;
        let is_title: bool = self.get_screen() == UiScreen::Title;
        let bg_altitude: f32 = if is_title && !self.get_save().get_has_saved_run() {
            42.0
        } else {
            self.get_flow().get_altitude()
        };
        let vista: (f32, f32, f32, f32, bool) = if is_title {
            (vp_w * 0.5, vp_w, 0.0, vp_h, true)
        } else {
            let lay: UiLayout = self.active_layout();
            let panel: Rect = lay.get_center_panel();
            let is_mob: bool = lay.get_mode() != LayoutMode::Desktop;
            let hdr_h: f32 = if is_mob { 66.0 } else { 74.0 };
            let bot_h: f32 = if is_mob { 74.0 } else { 116.0 };
            (
                panel.get_x() + panel.get_width() * 0.5,
                panel.get_width(),
                panel.get_y() + hdr_h,
                (panel.get_height() - hdr_h - bot_h).max(120.0),
                false,
            )
        };
        draw_backdrop(
            ctx,
            Size::new(vp_w, vp_h),
            self.get_icons(),
            (
                self.get_anim_time(),
                bg_altitude,
                in_flow_or_surge,
                self.get_flow().get_weather(),
                self.get_settings().get_graphics_quality(),
            ),
            vista,
        );
        let shake: (f32, f32) = self.get_vfx().shake_offset();
        let view: HudView<'_> = HudView {
            screen: self.get_screen(),
            help_return: self.get_help_return(),
            codex_tab: self.get_codex_tab(),
            has_saved_run: self.get_save().get_has_saved_run(),
            safe_insets: self.get_safe_insets(),
            mobile_tab: self.get_mobile_tab(),
            settings: self.get_settings(),
            pointer: self.get_pointer(),
            anim_time: self.get_anim_time(),
            fps: self.get_fps(),
            passive_eps: self.get_passive_eps(),
            asset_discount: self.active_asset_discount(),
            impact_kick: self.get_vfx().get_impact_kick(),
            camera_zoom: self.get_vfx().get_camera_zoom_impulse(),
            ledger_pulse: self.get_vfx().get_ledger_pulse(),
            milestone_label: self.get_milestone_label(),
            milestone_frac: self.get_milestone_frac(),
            toast_text: self.get_toast_text().as_str(),
            toast_timer: self.get_toast_timer(),
            icons: self.get_icons(),
            portfolio: self.get_portfolio(),
            market: self.get_market(),
            flow: self.get_flow(),
            prestige: self.get_prestige(),
            display_boulder_rot: self.get_display_boulder_rot(),
            display_stride_anim: self.get_display_stride_anim(),
        };
        draw_hud_view(ctx, vp_w, vp_h, shake, &view, self.get_vfx());
        self.get_vfx().render_overlay(ctx);
        draw_hud_overlays(ctx, vp_w, vp_h, &view);
    }
}
