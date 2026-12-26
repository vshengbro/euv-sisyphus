use super::*;

/// Reads live browser `visualViewport` geometry and compares it with the layout viewport.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
///
/// # Returns
///
/// - `(f64, f64, f64, f64, bool)` - `(offset_left, offset_top, css_width, css_height, matches_layout_viewport)`.
#[cfg(target_arch = "wasm32")]
fn query_visual_viewport(win: &Window) -> (f64, f64, f64, f64, bool) {
    let mut layout_w: f64 = win
        .inner_width()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|val: &f64| val.is_finite() && *val >= 64.0)
        .unwrap_or(APP_WINDOW_WIDTH as f64);
    let mut layout_h: f64 = win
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
            layout_w = cw;
            layout_h = ch;
        }
    }
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|val: &f64| val.is_finite() && *val > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let vw: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0);
            let vh: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0);
            if let (Some(width_val), Some(height_val)) = (vw, vh) {
                let offset_left: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_LEFT))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .filter(|val: &f64| val.is_finite())
                    .unwrap_or(0.0)
                    .max(0.0);
                let offset_top: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_TOP))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .filter(|val: &f64| val.is_finite())
                    .unwrap_or(0.0)
                    .max(0.0);
                let matches_layout: bool = offset_left.abs() <= 0.5
                    && offset_top.abs() <= 0.5
                    && (width_val - layout_w).abs() <= 1.5
                    && (height_val - layout_h).abs() <= 1.5;
                return (
                    offset_left,
                    offset_top,
                    width_val,
                    height_val,
                    matches_layout,
                );
            }
        }
    }
    (0.0, 0.0, layout_w, layout_h, true)
}

/// Synchronizes `<canvas>` inline CSS dimensions against live `visualViewport` bounds so rotation and toolbar collapse never trap stale boot styles.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target `<canvas>` element.
/// - `(f64, f64, f64, f64, bool)` - `(offset_left, offset_top, css_width, css_height, matches_layout_viewport)`.
#[cfg(target_arch = "wasm32")]
fn sync_canvas_css_style(canvas: &HtmlCanvasElement, geom: (f64, f64, f64, f64, bool)) {
    let (offset_left, offset_top, css_w, css_h, matches_layout): (f64, f64, f64, f64, bool) = geom;
    let css_text: String = if matches_layout {
        WEB_CANVAS_STYLE_FILL.to_string()
    } else {
        format!(
            "{WEB_CANVAS_STYLE_FIXED_PREFIX}left:{offset_left:.2}px;top:{offset_top:.2}px;width:{css_w:.2}px;height:{css_h:.2}px;{WEB_CANVAS_STYLE_FIXED_SUFFIX}"
        )
    };
    drop(canvas.set_attribute(WEB_ATTR_STYLE, &css_text));
}

/// Queries live browser CSS viewport dimensions, `<canvas>` client rect offset, and device pixel ratio.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `Option<&HtmlCanvasElement>` - Optional mounted `<canvas>` whose inline CSS and bounding rect should be synchronized.
///
/// # Returns
///
/// - `(f64, f64, f64, f64, f32)` - `(left, top, css_width, css_height, clamped_dpr)`.
#[cfg(target_arch = "wasm32")]
fn query_browser_viewport(
    win: &Window,
    canvas: Option<&HtmlCanvasElement>,
) -> (f64, f64, f64, f64, f32) {
    let raw_dpr: f64 = win.device_pixel_ratio();
    let dpr: f32 = if raw_dpr.is_finite() && raw_dpr > 0.0 {
        ViewportMetrics::clamp_scale(raw_dpr as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
    } else {
        1.0
    };
    let geom: (f64, f64, f64, f64, bool) = query_visual_viewport(win);
    let (offset_left, offset_top, mut css_w, mut css_h, matches_layout): (
        f64,
        f64,
        f64,
        f64,
        bool,
    ) = geom;
    let mut left: f64 = offset_left;
    let mut top: f64 = offset_top;
    if let Some(canvas_el) = canvas {
        sync_canvas_css_style(canvas_el, geom);
        let rect: DomRect = canvas_el.get_bounding_client_rect();
        if rect.left().is_finite() {
            left = rect.left();
        }
        if rect.top().is_finite() {
            top = rect.top();
        }
        if matches_layout
            && rect.width().is_finite()
            && rect.width() >= 64.0
            && rect.height().is_finite()
            && rect.height() >= 64.0
        {
            css_w = rect.width();
            css_h = rect.height();
        }
    }
    (left, top, css_w, css_h, dpr)
}

/// Synchronizes `<canvas>` CSS style, physical backing dimensions, HiDPI scale, and live `env(safe-area-inset-*)` values into `App`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&HtmlCanvasElement` - Target `<canvas>` element.
#[cfg(target_arch = "wasm32")]
fn sync_browser_viewport_and_safe_area(win: &Window, canvas: &HtmlCanvasElement) {
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) =
        query_browser_viewport(win, Some(canvas));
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

/// Normalizes a browser `PointerEvent.pointerId` into a stable non-zero cross-platform pointer identifier.
///
/// # Arguments
///
/// - `&PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `u64` - Stable non-zero pointer identifier.
#[cfg(target_arch = "wasm32")]
fn normalize_dom_pointer_id(dom_ev: &PointerEvent) -> u64 {
    (dom_ev.pointer_id() as i64)
        .unsigned_abs()
        .saturating_add(1)
}

/// Converts a browser DOM `PointerEvent` into a cross-platform `euv` [`euv::PointerEvent`] preserving real pointer id, device class, and canvas client offset.
///
/// # Arguments
///
/// - `&PointerEvent` - Browser DOM pointer event.
/// - `Option<bool>` - Explicit pressed override (`Some(true)` on down, `Some(false)` on up, `None` on move).
///
/// # Returns
///
/// - `euv::PointerEvent` - Normalized `euv` pointer event.
#[cfg(target_arch = "wasm32")]
fn translate_dom_pointer(dom_ev: &PointerEvent, force_pressed: Option<bool>) -> euv::PointerEvent {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_VIEWPORT_CACHE.with(Cell::get);
    let lx: f32 = (f64::from(dom_ev.client_x()) - left) as f32;
    let ly: f32 = (f64::from(dom_ev.client_y()) - top) as f32;
    let pid: u64 = normalize_dom_pointer_id(dom_ev);
    let ptype: String = dom_ev.pointer_type();
    let device: PointerDevice = if ptype == WEB_PTR_TYPE_TOUCH {
        PointerDevice::Touch
    } else if ptype == WEB_PTR_TYPE_PEN {
        PointerDevice::Stylus
    } else {
        PointerDevice::Mouse
    };
    let pressed: bool =
        force_pressed.unwrap_or_else(|| dom_ev.buttons() != 0 || device == PointerDevice::Touch);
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
    euv::PointerEvent::new(pid, device, Point::new(lx, ly), button, pressure, mods)
}

/// Dispatches a `WindowEvent::PointerCancel` for `pid` into the active web runtime.
///
/// # Arguments
///
/// - `u64` - Normalized pointer identifier to cancel.
#[cfg(target_arch = "wasm32")]
fn dispatch_web_pointer_cancel(pid: u64) {
    WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app_ref) = guard.as_mut()
        {
            let wid: WindowId = app_ref.get_window_state().get_id();
            app_ref.dispatch_window_event(WindowEvent::PointerCancel(wid, pid));
        }
    });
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
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) =
        query_browser_viewport(&win, None);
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
    let on_down: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            let focused: bool = window()
                .and_then(|w: Window| w.document())
                .and_then(|d: Document| d.active_element())
                .is_some_and(|el: Element| el.is_equal_node(Some(canvas_down.as_ref())));
            if !focused {
                drop(canvas_down.focus());
            }
            drop(canvas_down.set_pointer_capture(ev.pointer_id()));
            let ptr: euv::PointerEvent = translate_dom_pointer(&ev, Some(true));
            WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(app_ref) = guard.as_mut()
                {
                    let wid: WindowId = app_ref.get_window_state().get_id();
                    app_ref.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
                    app_ref.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
                }
            });
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(
        canvas.add_event_listener_with_callback(
            WEB_EV_POINTER_DOWN,
            on_down.as_ref().unchecked_ref(),
        ),
    );
    on_down.forget();
    let on_move: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            let ptr: euv::PointerEvent = translate_dom_pointer(&ev, None);
            WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(app_ref) = guard.as_mut()
                {
                    let wid: WindowId = app_ref.get_window_state().get_id();
                    app_ref.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
                }
            });
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(
        canvas.add_event_listener_with_callback(
            WEB_EV_POINTER_MOVE,
            on_move.as_ref().unchecked_ref(),
        ),
    );
    on_move.forget();
    let canvas_up: HtmlCanvasElement = canvas.clone();
    let on_canvas_up: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            ev.stop_propagation();
            let ptr: euv::PointerEvent = translate_dom_pointer(&ev, Some(false));
            WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(app_ref) = guard.as_mut()
                {
                    let wid: WindowId = app_ref.get_window_state().get_id();
                    app_ref.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
                }
            });
            drop(canvas_up.release_pointer_capture(ev.pointer_id()));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EV_POINTER_UP,
        on_canvas_up.as_ref().unchecked_ref(),
    ));
    on_canvas_up.forget();
    let on_win_up: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            let ptr: euv::PointerEvent = translate_dom_pointer(&ev, Some(false));
            WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(app_ref) = guard.as_mut()
                {
                    let wid: WindowId = app_ref.get_window_state().get_id();
                    app_ref.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
                }
            });
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(
        win.add_event_listener_with_callback(WEB_EV_POINTER_UP, on_win_up.as_ref().unchecked_ref()),
    );
    on_win_up.forget();
    let on_cancel: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            ev.stop_propagation();
            dispatch_web_pointer_cancel(normalize_dom_pointer_id(&ev));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EV_POINTER_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    drop(canvas.add_event_listener_with_callback(
        WEB_EV_LOST_POINTER_CAPTURE,
        on_cancel.as_ref().unchecked_ref(),
    ));
    on_cancel.forget();
    let on_win_cancel: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            dispatch_web_pointer_cancel(normalize_dom_pointer_id(&ev));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EV_POINTER_CANCEL,
        on_win_cancel.as_ref().unchecked_ref(),
    ));
    on_win_cancel.forget();
    let on_ctx_menu: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |ev: Event| {
        ev.prevent_default();
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EV_CONTEXT_MENU,
        on_ctx_menu.as_ref().unchecked_ref(),
    ));
    on_ctx_menu.forget();
    let on_blur: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_APP_RUNTIME.with(|slot: &RefCell<Option<App>>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && let Some(app_ref) = guard.as_mut()
            {
                let wid: WindowId = app_ref.get_window_state().get_id();
                app_ref.dispatch_window_event(WindowEvent::Focused(wid, false));
            }
        });
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EV_BLUR, on_blur.as_ref().unchecked_ref()));
    on_blur.forget();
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
    drop(win.add_event_listener_with_callback(WEB_EV_FOCUS, on_resize.as_ref().unchecked_ref()));
    drop(win.add_event_listener_with_callback(WEB_EV_PAGESHOW, on_resize.as_ref().unchecked_ref()));
    if let Ok(screen_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN))
        && !screen_val.is_null()
        && !screen_val.is_undefined()
        && let Ok(orient_val) = Reflect::get(&screen_val, &JsValue::from_str(WEB_PROP_ORIENTATION))
        && let Ok(orient_target) = orient_val.dyn_into::<EventTarget>()
    {
        drop(
            orient_target.add_event_listener_with_callback(
                WEB_EV_CHANGE,
                on_resize.as_ref().unchecked_ref(),
            ),
        );
    }
    if let Ok(vv_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv_val.is_null()
        && !vv_val.is_undefined()
        && let Ok(vv_target) = vv_val.dyn_into::<EventTarget>()
    {
        drop(
            vv_target.add_event_listener_with_callback(
                WEB_EV_RESIZE,
                on_resize.as_ref().unchecked_ref(),
            ),
        );
        drop(
            vv_target.add_event_listener_with_callback(
                WEB_EV_SCROLL,
                on_resize.as_ref().unchecked_ref(),
            ),
        );
    }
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
