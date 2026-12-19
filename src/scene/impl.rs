use super::*;

/// Inherent implementation of [`SisyphusScene`].
impl SisyphusScene {
    /// Creates a new playable EuvSisyphus scene ready for desktop or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless verification mode without OS audio.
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
    /// - `bool` - Whether running in headless verification mode without OS audio.
    /// - `MobilePreviewMode` - Initial viewport form-factor and safe-area simulation profile.
    /// - `Option<Signal<SafeAreaInsets>>` - Optional live `App::safe_area_signal()` handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized scene instance with pre-baked `64x64` procedural icon atlas.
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
        Self {
            screen: UiScreen::Title,
            help_return: UiScreen::Title,
            preview_mode,
            mobile_tab: MobileTab::Assets,
            safe_area_signal,
            safe_insets,
            icons: IconAtlas::create(),
            portfolio: Portfolio::create(),
            market: MarketEngine::create(),
            flow: FlowEngine::create(),
            prestige: PrestigeState::create(),
            vfx: VfxEngine::create(),
            sound: SoundEngine::create(headless),
            muted: false,
            anim_time: 0.0,
            hitstop_secs: 0.0,
            passive_orb_accum: 0.0,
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
        }
    }

    /// Synchronizes `safe_insets` from the live `App::safe_area_signal()` and active preview profile.
    fn refresh_safe_insets(&mut self) {
        let live_safe: SafeAreaInsets = self
            .get_safe_area_signal()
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

    /// Computes the combined passive Essence multiplier from school, prestige, and buffs.
    ///
    /// # Returns
    ///
    /// - `(f64, f64)` - `(passive_multiplier, compound_bonus)`.
    fn passive_multipliers(&self) -> (f64, f64) {
        let pres: &PrestigeState = self.get_prestige();
        let school_mult: f64 = if pres.get_school() == School::Utilitarianism {
            1.4
        } else {
            1.0
        };
        let zen_mult: f64 = if pres.get_buff_zen_secs() > 0.0 {
            3.5
        } else {
            1.0
        };
        let compound_bonus: f64 = if pres.get_school() == School::Utilitarianism {
            1.5
        } else {
            1.0
        };
        (
            pres.global_multiplier() * school_mult * zen_mult,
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
        BASE_PUSH_ESSENCE
            * self.get_portfolio().click_multiplier()
            * pres.global_multiplier()
            * active_mult
    }

    /// Executes one Fate Crystal push with lightning, safe-area ledger homing orbs, hit-stop, and stereo FM audio.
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
        let outcome: PushOutcome = self
            .get_mut_flow()
            .push_stone(base_click, crit_bonus, school, frenzy, force_crit);
        match outcome {
            PushOutcome::Climbed {
                instant_gain,
                pot_added,
                is_crit,
                crit_mult,
            } => {
                self.get_mut_portfolio().add_essence(instant_gain);
                let combo: u32 = self.get_flow().get_combo();
                if is_crit {
                    self.get_sound().play(SoundEvent::CritResonance);
                    self.set_hitstop_secs(0.045);
                    self.get_mut_vfx().add_trauma(0.66);
                    self.get_mut_vfx()
                        .trigger_flash(Color::rgba(255, 218, 86, 255), 0.34);
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        36,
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
                        oc.get_y() - 46.0,
                        lbl,
                        19.0,
                        Color::rgba(255, 240, 132, 255),
                    );
                } else {
                    self.get_sound().play(SoundEvent::PushStone(combo));
                    self.get_mut_vfx().add_trauma(0.22);
                    let spark_col: Color = if self.get_flow().get_in_flow() {
                        Color::rgba(255, 214, 96, 248)
                    } else {
                        Color::rgba(130, 212, 255, 245)
                    };
                    self.get_mut_vfx().spawn_burst(
                        oc.get_x(),
                        oc.get_y(),
                        14,
                        spark_col,
                        combo.is_multiple_of(4),
                    );
                    self.get_mut_vfx()
                        .spawn_homing_orbs_to(oc, ledger_target, 2, spark_col);
                    let lbl: String = format!("+{}", format_num(instant_gain));
                    self.get_mut_vfx().spawn_float(
                        oc.get_x() - 24.0,
                        oc.get_y() - 30.0,
                        lbl,
                        14.5,
                        Color::rgba(238, 248, 255, 250),
                    );
                }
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
                self.get_sound().play(SoundEvent::Ascend);
                self.set_hitstop_secs(0.085);
                self.get_mut_vfx().add_trauma(1.0);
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
                    oc.get_x() - 56.0,
                    oc.get_y() - 52.0,
                    FLOAT_SUMMIT_ZH.to_string(),
                    24.0,
                    Color::rgba(255, 242, 148, 255),
                );
                self.show_toast(format!(
                    "{} (+{} 存在点, +{} 顿悟)",
                    TOAST_SUMMIT_ZH,
                    format_num(payout),
                    insight_awarded
                ));
            }
            PushOutcome::EntropyCollapse { lost_pot } => {
                self.get_sound().play(SoundEvent::Collapse);
                self.set_hitstop_secs(0.075);
                self.get_mut_vfx().add_trauma(0.96);
                self.get_mut_vfx()
                    .trigger_flash(Color::rgba(248, 56, 56, 255), 0.54);
                self.get_mut_vfx().spawn_burst(
                    oc.get_x(),
                    oc.get_y(),
                    48,
                    Color::rgba(252, 78, 72, 255),
                    true,
                );
                self.get_mut_vfx().spawn_lightning(
                    oc.get_x(),
                    oc.get_y(),
                    6,
                    230.0,
                    Color::rgba(255, 84, 72, 255),
                );
                self.get_mut_vfx().spawn_float(
                    oc.get_x() - 34.0,
                    oc.get_y() - 38.0,
                    FLOAT_COLLAPSE_ZH.to_string(),
                    23.0,
                    Color::rgba(255, 108, 108, 255),
                );
                self.show_toast(format!("{} (-{})", TOAST_COLLAPSE_ZH, format_num(lost_pot)));
            }
        }
    }

    /// Resolves the currently active philosophical dilemma card.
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
                    self.get_mut_prestige().set_buff_flow_secs(12.0);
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
                    self.get_sound().play(SoundEvent::CashOut);
                    self.show_toast(format!("{} (+{})", TOAST_EPICURUS_B_ZH, format_num(bonus)));
                }
            }
            DilemmaKind::StoicControl => {
                if choose_a {
                    self.get_mut_prestige().set_buff_market_lock_secs(30.0);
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
                    let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
                    self.get_mut_prestige().set_insight(next_ins);
                    self.get_sound().play(SoundEvent::Ascend);
                    self.show_toast(TOAST_NIETZSCHE_A_ZH.to_string());
                } else {
                    self.execute_push(true);
                    self.show_toast(TOAST_NIETZSCHE_B_ZH.to_string());
                }
            }
            DilemmaKind::PascalWager => {
                if choose_a {
                    let roll: f64 = self.next_unit();
                    if roll < 0.5 {
                        let cur: f64 = self.get_portfolio().get_essence().max(50.0);
                        self.get_mut_portfolio().add_essence(cur);
                        self.get_sound().play(SoundEvent::Ascend);
                        self.show_toast(format!("{} (+{})", TOAST_PASCAL_WIN_ZH, format_num(cur)));
                    } else {
                        let _: f64 = self.get_mut_portfolio().spend_fraction(0.45);
                        let next_ins: u64 = self.get_prestige().get_insight().saturating_add(1);
                        self.get_mut_prestige().set_insight(next_ins);
                        self.get_sound().play(SoundEvent::Collapse);
                        self.show_toast(TOAST_PASCAL_LOSE_ZH.to_string());
                    }
                } else {
                    let reward: f64 = (self.get_passive_eps() * 12.0).max(40.0);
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
                    self.get_sound().play(SoundEvent::CritResonance);
                    self.show_toast(TOAST_ZHUANGZI_B_ZH.to_string());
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
            UiAction::StartGame => {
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
                self.show_toast(TOAST_WELCOME_ZH.to_string());
            }
            UiAction::ResumeGame => {
                self.set_screen(UiScreen::Playing);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleHelp => {
                if self.get_screen() == UiScreen::Help {
                    let ret: UiScreen = self.get_help_return();
                    self.set_screen(ret);
                } else {
                    self.set_help_return(self.get_screen());
                    self.set_screen(UiScreen::Help);
                }
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::OpenPause => {
                self.set_screen(UiScreen::Paused);
                self.get_sound().play(SoundEvent::UiClick);
            }
            UiAction::ToggleMute => {
                let muted: bool = self.get_sound().toggle_mute();
                self.set_muted(muted);
                self.show_toast(if muted {
                    TOAST_MUTED_ZH.to_string()
                } else {
                    TOAST_UNMUTED_ZH.to_string()
                });
            }
            UiAction::ReturnTitle => {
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
                }
            }
            UiAction::BuyAsset(kind) => {
                if self.get_mut_portfolio().buy_asset(kind) {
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
                        18,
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
                        16,
                        Color::rgba(116, 206, 255, 255),
                        true,
                    );
                    self.show_toast(format!("建仓 {:.2} 金碎片 @ {:.1}", bought, price));
                } else {
                    self.show_toast(TOAST_NO_FUNDS_ZH.to_string());
                }
            }
            UiAction::SellShard => {
                let price: f64 = self.get_market().get_price();
                let arb_mult: f64 = if self.get_prestige().get_school() == School::Utilitarianism {
                    1.35
                } else {
                    1.0
                };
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
                        24,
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
                } else {
                    self.show_toast(TOAST_NO_SHARDS_ZH.to_string());
                }
            }
            UiAction::SelectSchool(school) => {
                self.get_mut_prestige().set_school(school);
                self.get_sound().play(SoundEvent::MarketTrade);
                self.get_mut_vfx()
                    .spawn_burst(oc.get_x(), oc.get_y(), 16, school.color(), true);
                self.show_toast(format!(
                    "切换学派：{} · {}",
                    school.name_zh(),
                    school.desc_zh()
                ));
            }
            UiAction::ChooseDilemma(choose_a) => {
                self.resolve_dilemma(choose_a);
            }
            UiAction::Ascend => {
                let run_ess: f64 = self.get_portfolio().get_run_essence();
                let gained: u64 = self.get_mut_prestige().perform_ascension(run_ess);
                if gained > 0 {
                    self.get_mut_portfolio().reset_for_ascension();
                    self.get_mut_flow().reset_for_ascension();
                    self.get_sound().play(SoundEvent::Ascend);
                    self.set_hitstop_secs(0.095);
                    self.get_mut_vfx().add_trauma(1.0);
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
                    self.show_toast(format!(
                        "永恒轮回完成！获得 +{} 顿悟 (全局倍率 x{:.2})",
                        gained,
                        self.get_prestige().global_multiplier()
                    ));
                } else {
                    self.show_toast(TOAST_ASCEND_LOCKED_ZH.to_string());
                }
            }
        }
    }

    /// Polls keyboard shortcuts for the currently active screen, including `[Tab]` mobile-drawer cycling.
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
            };
        }
        if screen == UiScreen::Title {
            if input.is_key_just_pressed(KeyCode::Space)
                || input.is_key_just_pressed(KeyCode::Enter)
            {
                return Some(UiAction::StartGame);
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
        if screen == UiScreen::Paused {
            return None;
        }
        if input.is_key_just_pressed(KeyCode::Tab) {
            return Some(UiAction::SelectMobileTab(self.get_mobile_tab().next()));
        }
        if self.get_prestige().get_active_dilemma().is_some() {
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
        if Self::key_just_ch(input, 'a') {
            return Some(UiAction::Ascend);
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
    /// Advances economics, psychology, philosophy, hit-stop, VFX, adaptive soundscape, and safe-area touch/pointer handling.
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
            let mut swipe_consumed: bool = false;
            if self.get_screen() == UiScreen::Playing && self.get_vp_w() < 920.0 {
                if input.is_button_just_pressed(PointerButton::Primary) {
                    self.set_swipe_active(true);
                    self.set_swipe_start_x(ptr.get_x());
                    self.set_swipe_start_y(ptr.get_y());
                } else if !input.is_button_down(PointerButton::Primary) && self.get_swipe_active() {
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
                        swipe_consumed = true;
                    }
                }
            } else {
                self.set_swipe_active(false);
            }
            if !swipe_consumed {
                let has_dilemma: bool = self.get_prestige().get_active_dilemma().is_some();
                if let Some(action) = poll_ui_click(
                    input,
                    (self.get_vp_w(), self.get_vp_h()),
                    self.get_safe_insets(),
                    (self.get_screen(), self.get_mobile_tab(), has_dilemma),
                ) {
                    self.apply_action(action);
                }
            }
        }
        let is_playing: bool = self.get_screen() == UiScreen::Playing;
        let danger_norm: f32 = ((self.get_flow().get_altitude() - 50.0) / 50.0).clamp(0.0, 1.0);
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
        let (spawned, pullback_fired): (bool, bool) = self.get_mut_prestige().tick(safe_dt);
        if spawned {
            self.get_sound().play(SoundEvent::DilemmaAppear);
            self.get_mut_vfx().add_trauma(0.40);
            self.get_mut_vfx()
                .trigger_flash(Color::rgba(255, 214, 96, 255), 0.22);
            self.show_toast(TOAST_DILEMMA_SPAWN_ZH.to_string());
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
        self.get_mut_flow().tick(safe_dt, school, forced_flow);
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
                let lp: Rect = lay.get_left_panel();
                let origin: Point =
                    Point::new(lp.get_x() + lp.get_width() * 0.55, lp.get_y() + 64.0);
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

    /// Renders the edge-to-edge cosmos backdrop, safe-area-bounded responsive HUD, and high-impact VFX.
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
        draw_backdrop(
            ctx,
            vp_w,
            vp_h,
            self.get_anim_time(),
            self.get_flow().get_in_flow(),
            self.get_flow().get_altitude(),
        );
        let shake: (f32, f32) = self.get_vfx().shake_offset();
        let view: HudView<'_> = HudView {
            screen: self.get_screen(),
            help_return: self.get_help_return(),
            safe_insets: self.get_safe_insets(),
            mobile_tab: self.get_mobile_tab(),
            pointer: self.get_pointer(),
            anim_time: self.get_anim_time(),
            fps: self.get_fps(),
            muted: self.get_muted(),
            passive_eps: self.get_passive_eps(),
            impact_kick: self.get_vfx().get_impact_kick(),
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
        };
        draw_hud_view(ctx, vp_w, vp_h, shake, &view);
        self.get_vfx().render(ctx);
    }
}
