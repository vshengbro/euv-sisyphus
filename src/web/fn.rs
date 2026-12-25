use super::*;

/// Queries live browser CSS viewport dimensions and device pixel ratio without forcing layout thrashing.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
///
/// # Returns
///
/// - `(f64, f64, f64, f64, f32)` - `(left, top, css_width, css_height, clamped_dpr)`.
#[cfg(target_arch = "wasm32")]
fn query_browser_viewport(win: &Window) -> (f64, f64, f64, f64, f32) {
    let raw_dpr: f64 = win.device_pixel_ratio();
    let dpr: f32 = if raw_dpr.is_finite() && raw_dpr > 0.0 {
        ViewportMetrics::clamp_scale(raw_dpr as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
    } else {
        1.0
    };
    let mut css_w: f64 = win
        .inner_width()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|val: &f64| val.is_finite() && *val >= 64.0)
        .unwrap_or(APP_WINDOW_WIDTH as f64);
    let mut css_h: f64 = win
        .inner_height()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|val: &f64| val.is_finite() && *val >= 64.0)
        .unwrap_or(APP_WINDOW_HEIGHT as f64);
    if let Some(doc_el) = win
        .document()
        .and_then(|doc: Document| doc.document_element())
    {
        let cw: f64 = f64::from(doc_el.client_width());
        let ch: f64 = f64::from(doc_el.client_height());
        if cw >= 64.0 && ch >= 64.0 {
            css_w = cw;
            css_h = ch;
        }
    }
    (0.0, 0.0, css_w, css_h, dpr)
}

/// Synchronizes physical `<canvas>` dimensions, HiDPI scale, and CSS `env(safe-area-inset-*)` values into `App`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&HtmlCanvasElement` - Target `<canvas>` element.
#[cfg(target_arch = "wasm32")]
fn sync_browser_viewport_and_safe_area(win: &Window, canvas: &HtmlCanvasElement) {
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) = query_browser_viewport(win);
    WEB_VIEWPORT_CACHE.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((left, top, css_w, css_h, dpr));
    });
    let phys_w: u32 = ViewportMetrics::compute_lossless_physical_dim(css_w, dpr);
    let phys_h: u32 = ViewportMetrics::compute_lossless_physical_dim(css_h, dpr);
    if canvas.width() != phys_w {
        canvas.set_width(phys_w);
    }
    if canvas.height() != phys_h {
        canvas.set_height(phys_h);
    }
    let measured_safe: SafeAreaInsets = WebPlatform::query_safe_area_insets();
    WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            let ws: WindowState = app.get_window_state();
            if ws.get_physical_width() != phys_w
                || ws.get_physical_height() != phys_h
                || (ws.get_scale_factor() - dpr).abs() > 0.002
            {
                app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            }
            let current_safe: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
            if current_safe != measured_safe {
                let wid: WindowId = ws.get_id();
                app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, measured_safe));
            }
        }
    });
}

/// Converts a browser DOM `MouseEvent` / `PointerEvent` into a cross-platform `euv` [`PointerEvent`].
///
/// # Arguments
///
/// - `&MouseEvent` - Browser DOM pointer or mouse event.
/// - `Option<bool>` - Explicit pressed override (`Some(true)` on down, `Some(false)` on up, `None` on move).
///
/// # Returns
///
/// - `PointerEvent` - Normalized `euv` pointer event.
#[cfg(target_arch = "wasm32")]
fn translate_dom_pointer(dom_ev: &MouseEvent, force_pressed: Option<bool>) -> PointerEvent {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_VIEWPORT_CACHE.with(Cell::get);
    let lx: f32 = (f64::from(dom_ev.client_x()) - left) as f32;
    let ly: f32 = (f64::from(dom_ev.client_y()) - top) as f32;
    let pressed: bool = force_pressed.unwrap_or_else(|| dom_ev.buttons() != 0);
    let pressure: f32 = if pressed { 1.0 } else { 0.0 };
    let mods: Modifiers = Modifiers::new(
        dom_ev.shift_key(),
        dom_ev.ctrl_key(),
        dom_ev.alt_key(),
        dom_ev.meta_key(),
    );
    let button: PointerButton = match dom_ev.button() {
        2 => PointerButton::Secondary,
        1 => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    };
    PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(lx, ly),
        button,
        pressure,
        mods,
    )
}

/// Schedules the next browser `requestAnimationFrame` callback on `win`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
#[cfg(target_arch = "wasm32")]
fn schedule_next_raf(win: &Window) {
    WEB_RAF_CLOSURE.with(|slot: &RefCell<Option<Closure<dyn FnMut(f64)>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(cb) = guard.as_ref()
        {
            let func: &Function = cb.as_ref().unchecked_ref();
            drop(win.request_animation_frame(func));
        }
    });
}

/// Boots EuvSisyphus automatically inside the browser zero-JS WebAssembly shell (`euv build --target web`).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn euv_sisyphus_web_boot() {
    PanicForensicsRecord::install_hook();
    let Some(win): Option<Window> = window() else {
        return;
    };
    let Some(doc): Option<Document> = win.document() else {
        return;
    };
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) = query_browser_viewport(&win);
    WEB_VIEWPORT_CACHE.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((left, top, css_w, css_h, dpr));
    });
    let mut cfg: AppConfig = SisyphusApp::build_config_with_mode(false, MobilePreviewMode::Desktop);
    cfg.get_mut_window().set_size(
        css_w.round().max(320.0) as u32,
        css_h.round().max(240.0) as u32,
    );
    let mut hw_cfg: RenderConfig = RenderConfig::hardware_direct();
    hw_cfg.set_present_mode(PresentMode::Immediate);
    cfg.get_mut_window().set_render(hw_cfg);
    let Ok(mut app) = App::new(cfg) else {
        return;
    };
    app.set_fps_limit(None);
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let scene: SisyphusScene =
        SisyphusScene::create_with_mode(false, MobilePreviewMode::Desktop, Some(safe_sig));
    let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
    app.attach_game_host(host.clone());
    let viewport_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Paint::Background(Color::rgb(4, 6, 13))
    };
    app.mount(move || host.mount_viewport(viewport_style));
    let Ok(Some(raw_el)) = doc.query_selector(WEB_SELECTOR_CANVAS) else {
        return;
    };
    let Ok(canvas) = raw_el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    canvas.set_tab_index(0);
    WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(app);
        }
    });
    sync_browser_viewport_and_safe_area(&win, &canvas);
    WEB_RESIZE_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
    let canvas_down: HtmlCanvasElement = canvas.clone();
    let on_down: Closure<dyn FnMut(MouseEvent)> = Closure::wrap(Box::new(move |ev: MouseEvent| {
        let focused: bool = window()
            .and_then(|w: Window| w.document())
            .and_then(|d: Document| d.active_element())
            .is_some_and(|el: Element| el.is_equal_node(Some(canvas_down.as_ref())));
        if !focused {
            drop(canvas_down.focus());
        }
        let ptr: PointerEvent = translate_dom_pointer(&ev, Some(true));
        WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && let Some(app_ref) = guard.as_mut()
            {
                let wid: WindowId = app_ref.get_window_state().get_id();
                app_ref.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
                app_ref.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
            }
        });
    })
        as Box<dyn FnMut(MouseEvent)>);
    drop(
        canvas.add_event_listener_with_callback(
            WEB_EV_POINTER_DOWN,
            on_down.as_ref().unchecked_ref(),
        ),
    );
    on_down.forget();
    let on_move: Closure<dyn FnMut(MouseEvent)> = Closure::wrap(Box::new(move |ev: MouseEvent| {
        let ptr: PointerEvent = translate_dom_pointer(&ev, None);
        WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && let Some(app_ref) = guard.as_mut()
            {
                let wid: WindowId = app_ref.get_window_state().get_id();
                app_ref.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
            }
        });
    })
        as Box<dyn FnMut(MouseEvent)>);
    drop(
        canvas.add_event_listener_with_callback(
            WEB_EV_POINTER_MOVE,
            on_move.as_ref().unchecked_ref(),
        ),
    );
    on_move.forget();
    let on_up: Closure<dyn FnMut(MouseEvent)> = Closure::wrap(Box::new(move |ev: MouseEvent| {
        let ptr: PointerEvent = translate_dom_pointer(&ev, Some(false));
        WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && let Some(app_ref) = guard.as_mut()
            {
                let wid: WindowId = app_ref.get_window_state().get_id();
                app_ref.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
            }
        });
    }) as Box<dyn FnMut(MouseEvent)>);
    drop(win.add_event_listener_with_callback(WEB_EV_POINTER_UP, on_up.as_ref().unchecked_ref()));
    on_up.forget();
    let on_key_down: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key_str: String = ev.key();
            let code_str: String = ev.code();
            let mapped: KeyCode = WebBridge::map_browser_key(&key_str, &code_str);
            if matches!(mapped, KeyCode::Space | KeyCode::Tab) {
                ev.prevent_default();
            }
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(app_ref) = guard.as_mut()
                {
                    let wid: WindowId = app_ref.get_window_state().get_id();
                    app_ref.dispatch_window_event(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(mapped, mods, ev.repeat()),
                    ));
                }
            });
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(
        win.add_event_listener_with_callback(WEB_EV_KEY_DOWN, on_key_down.as_ref().unchecked_ref()),
    );
    on_key_down.forget();
    let on_key_up: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let mapped: KeyCode = WebBridge::map_browser_key(&ev.key(), &ev.code());
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(app_ref) = guard.as_mut()
                {
                    let wid: WindowId = app_ref.get_window_state().get_id();
                    app_ref.dispatch_window_event(WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(mapped, mods, false),
                    ));
                }
            });
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(win.add_event_listener_with_callback(WEB_EV_KEY_UP, on_key_up.as_ref().unchecked_ref()));
    on_key_up.forget();
    let on_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_RESIZE_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EV_RESIZE, on_resize.as_ref().unchecked_ref()));
    drop(
        win.add_event_listener_with_callback(
            WEB_EV_ORIENTATION,
            on_resize.as_ref().unchecked_ref(),
        ),
    );
    on_resize.forget();
    let win_raf: Window = win.clone();
    let canvas_raf: HtmlCanvasElement = canvas.clone();
    WEB_RAF_CLOSURE.with(|slot: &RefCell<Option<Closure<dyn FnMut(f64)>>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(Closure::wrap(Box::new(move |ts_ms: f64| {
                if WEB_RESIZE_DIRTY.with(|flag: &Cell<bool>| flag.replace(false)) {
                    sync_browser_viewport_and_safe_area(&win_raf, &canvas_raf);
                }
                let prev_ms: f64 = WEB_PREV_RAF_MS.with(|cell: &Cell<f64>| cell.replace(ts_ms));
                let dt: f32 = if prev_ms > 0.0 && ts_ms > prev_ms {
                    (((ts_ms - prev_ms) * 0.001) as f32).clamp(WEB_MIN_DT_SECS, WEB_MAX_DT_SECS)
                } else {
                    FIXED_STEP_SECS
                };
                WEB_APP_RUNTIME.with(|app_slot: &RefCell<Option<App>>| {
                    if let Ok(mut app_guard) = app_slot.try_borrow_mut()
                        && let Some(app_ref) = app_guard.as_mut()
                    {
                        let _: Result<FrameStats, PlatformError> = app_ref.step_game_frame(dt);
                    }
                });
                schedule_next_raf(&win_raf);
            }) as Box<dyn FnMut(f64)>));
        }
    });
    schedule_next_raf(&win);
}
