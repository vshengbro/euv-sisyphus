use super::*;

/// Inherent implementation of [`SisyphusApp`].
impl SisyphusApp {
    /// Builds the native window and rendering configuration for desktop or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to configure software rendering for headless verification.
    ///
    /// # Returns
    ///
    /// - `AppConfig` - Configured `euv` application settings.
    pub fn build_config(headless: bool) -> AppConfig {
        Self::build_config_with_mode(headless, MobilePreviewMode::Desktop)
    }

    /// Builds the native window configuration for desktop, mobile portrait, mobile landscape, or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to configure software rendering for headless verification.
    /// - `MobilePreviewMode` - Target viewport form factor and safe-area preview mode.
    ///
    /// # Returns
    ///
    /// - `AppConfig` - Configured `euv` application settings with immersive safe-area support enabled.
    pub fn build_config_with_mode(headless: bool, preview: MobilePreviewMode) -> AppConfig {
        let mut config: AppConfig = AppConfig::default();
        let (win_w, win_h): (u32, u32) = match preview {
            MobilePreviewMode::Desktop => (APP_WINDOW_WIDTH, APP_WINDOW_HEIGHT),
            MobilePreviewMode::Portrait => (APP_MOBILE_WIDTH, APP_MOBILE_HEIGHT),
            MobilePreviewMode::Landscape => (APP_LANDSCAPE_WIDTH, APP_LANDSCAPE_HEIGHT),
        };
        config
            .get_mut_window()
            .set_title(APP_WINDOW_TITLE.to_string());
        config.get_mut_window().set_size(win_w, win_h);
        config
            .get_mut_window()
            .set_min_window_size(APP_MIN_WIDTH, APP_MIN_HEIGHT);
        config.get_mut_window().set_immersive(true);
        let render_cfg: RenderConfig = if headless {
            RenderConfig::software()
        } else {
            let mut hw_cfg: RenderConfig = RenderConfig::hardware_direct();
            hw_cfg.set_present_mode(PresentMode::Immediate);
            hw_cfg
        };
        if headless {
            config.set_mode(AppMode::Headless);
        }
        config.get_mut_window().set_render(render_cfg);
        config
    }

    /// Launches the EuvSisyphus application loop in either desktop or headless mode.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a short headless frame verification instead of a desktop window.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok when the application exits cleanly.
    pub fn run(headless: bool) -> Result<(), PlatformError> {
        Self::run_with_mode(headless, MobilePreviewMode::Desktop)
    }

    /// Launches the EuvSisyphus application loop with explicit mobile/desktop form-factor and live OS safe-area signal binding.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a short headless frame verification instead of an interactive window.
    /// - `MobilePreviewMode` - Form-factor preset and safe-area simulation profile.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok when the application exits cleanly.
    pub fn run_with_mode(headless: bool, preview: MobilePreviewMode) -> Result<(), PlatformError> {
        let config: AppConfig = Self::build_config_with_mode(headless, preview);
        let mut app: App = App::new(config)?;
        app.set_fps_limit(None);
        let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
        let scene: SisyphusScene =
            SisyphusScene::create_with_mode(headless, preview, Some(safe_sig));
        let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
        app.attach_game_host(host.clone());
        let viewport_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Paint::Background(Color::rgb(4, 6, 13))
        };
        app.mount(move || host.mount_viewport(viewport_style));
        if headless {
            let _: FrameStats = app.run_frames(Some(3))?;
        } else {
            let _: FrameStats = app.run_frames(None)?;
        }
        Ok(())
    }

    /// Creates an embedded mobile `App` backed by a simulated host `PlatformKind` for Android/iOS bridges.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target mobile host platform kind.
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<App, PlatformError>` - Configured application runtime ready for surface attachment.
    pub fn create_mobile_app(
        platform: PlatformKind,
        mode: RenderMode,
    ) -> Result<App, PlatformError> {
        let mut config: AppConfig =
            Self::build_config_with_mode(false, MobilePreviewMode::Portrait);
        if mode == RenderMode::Software {
            config.get_mut_window().set_render(RenderConfig::software());
        } else {
            let mut hw_cfg: RenderConfig = RenderConfig::hardware_direct();
            hw_cfg.set_present_mode(PresentMode::VSync);
            config.get_mut_window().set_render(hw_cfg);
        }
        let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
            platform,
            1.0,
            SafeAreaInsets::default(),
        ));
        let mut app: App = App::with_platform(config, backend)?;
        app.set_fps_limit(None);
        let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
        let scene: SisyphusScene =
            SisyphusScene::create_with_mode(false, MobilePreviewMode::Portrait, Some(safe_sig));
        let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
        app.attach_game_host(host.clone());
        let viewport_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Paint::Background(Color::rgb(4, 6, 13))
        };
        app.mount(move || host.mount_viewport(viewport_style));
        Ok(app)
    }

    /// Entrypoint invoked by the binary target, parsing `--headless`, `--mobile`, and `--mobile-landscape`.
    pub fn run_cli() {
        let cli_args: Vec<String> = args().collect();
        let headless: bool = cli_args.iter().any(|arg: &String| arg == HEADLESS_FLAG);
        let preview: MobilePreviewMode = if cli_args
            .iter()
            .any(|arg: &String| arg == MOBILE_LANDSCAPE_FLAG)
        {
            MobilePreviewMode::Landscape
        } else if cli_args
            .iter()
            .any(|arg: &String| arg == MOBILE_PORTRAIT_FLAG)
        {
            MobilePreviewMode::Portrait
        } else {
            MobilePreviewMode::Desktop
        };
        if let Err(err) = Self::run_with_mode(headless, preview) {
            eprintln!("EuvSisyphus launch failed: {err:?}");
            exit(1);
        }
    }
}
