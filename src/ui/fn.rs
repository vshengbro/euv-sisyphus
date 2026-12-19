use super::*;

/// Formats large Essence numbers into crisp human-readable suffixes (`1.2K`, `3.4M`, `5.6B`).
///
/// # Arguments
///
/// - `f64` - Numeric value to format.
///
/// # Returns
///
/// - `String` - Compact formatted representation.
pub(crate) fn format_num(val: f64) -> String {
    let abs_v: f64 = val.abs();
    if abs_v >= 1_000_000_000.0 {
        format!("{:.2}B", val / 1_000_000_000.0)
    } else if abs_v >= 1_000_000.0 {
        format!("{:.2}M", val / 1_000_000.0)
    } else if abs_v >= 10_000.0 {
        format!("{:.1}K", val / 1_000.0)
    } else if abs_v >= 100.0 {
        format!("{:.0}", val)
    } else {
        format!("{:.1}", val)
    }
}

/// Estimates horizontal text width for mixed ASCII and CJK labels.
///
/// # Arguments
///
/// - `&str` - String to measure.
/// - `f32` - Font size in logical points.
///
/// # Returns
///
/// - `f32` - Estimated width in logical pixels.
pub(crate) fn estimate_text_w(text: &str, font: f32) -> f32 {
    text.chars()
        .map(|ch: char| {
            if ch.is_ascii() {
                font * 0.58
            } else {
                font * 1.02
            }
        })
        .sum()
}

/// Fits a dynamic text label inside `max_w` by scaling font down to `min_font` and appending `"…"` if still wider.
///
/// # Arguments
///
/// - `&str` - Candidate string to fit.
/// - `f32` - Preferred font size in logical points.
/// - `f32` - Minimum readable font size in logical points.
/// - `f32` - Maximum allowed horizontal width in logical pixels.
///
/// # Returns
///
/// - `(String, f32)` - Fitted UTF-8 text and effective font size.
pub(crate) fn fit_text_to_width(
    text: &str,
    preferred_font: f32,
    min_font: f32,
    max_w: f32,
) -> (String, f32) {
    let limit: f32 = max_w.max(24.0);
    let raw_w: f32 = estimate_text_w(text, preferred_font);
    if raw_w <= limit {
        return (text.to_string(), preferred_font);
    }
    let scaled: f32 = (preferred_font * (limit / raw_w)).max(min_font);
    if estimate_text_w(text, scaled) <= limit {
        return (text.to_string(), scaled);
    }
    let ellipsis_w: f32 = estimate_text_w("…", scaled);
    let budget: f32 = (limit - ellipsis_w).max(scaled);
    let mut acc_w: f32 = 0.0;
    let mut out: String = String::with_capacity(text.len());
    for ch in text.chars() {
        let cw: f32 = if ch.is_ascii() {
            scaled * 0.58
        } else {
            scaled * 1.02
        };
        if acc_w + cw > budget {
            break;
        }
        acc_w += cw;
        out.push(ch);
    }
    out.push('…');
    (out, scaled)
}

/// Strips trailing desktop keyboard shortcut brackets such as `" [Q]"` on mobile touch layouts.
///
/// # Arguments
///
/// - `&str` - Original copy string.
/// - `bool` - Whether mobile touch mode is active.
///
/// # Returns
///
/// - `String` - Clean touch-friendly label string.
fn clean_mobile_label(text: &str, is_mobile: bool) -> String {
    if !is_mobile {
        return text.to_string();
    }
    if let Some(pos) = text.find('[')
        && text.contains(']')
    {
        let prefix: &str = text[..pos].trim_end();
        let after_idx: usize = text
            .find(']')
            .map(|idx: usize| idx + 1)
            .unwrap_or(text.len());
        let suffix: &str = text[after_idx..].trim_start();
        if suffix.is_empty() {
            return prefix.to_string();
        }
        if prefix.is_empty() {
            return suffix.to_string();
        }
        return format!("{prefix} {suffix}");
    }
    text.to_string()
}

/// Resolves effective `SafeAreaInsets` by combining live OS/browser insets with preview simulation profiles and clamping to viewport bounds.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Live insets reported by `App::safe_area_signal()`.
/// - `MobilePreviewMode` - Active preview preset (`Desktop`, `Portrait`, `Landscape`).
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
///
/// # Returns
///
/// - `SafeAreaInsets` - Sanitized safe-area insets guaranteed to preserve playable space.
pub(crate) fn resolve_safe_insets(
    live: SafeAreaInsets,
    preview: MobilePreviewMode,
    vp_w: f32,
    vp_h: f32,
) -> SafeAreaInsets {
    let sim: SafeAreaInsets = match preview {
        MobilePreviewMode::Desktop => SafeAreaInsets::default(),
        MobilePreviewMode::Portrait => {
            SafeAreaInsets::new(SIM_PORTRAIT_SAFE_TOP, 0.0, SIM_PORTRAIT_SAFE_BOTTOM, 0.0)
        }
        MobilePreviewMode::Landscape => SafeAreaInsets::new(
            0.0,
            SIM_LANDSCAPE_SAFE_SIDE,
            SIM_LANDSCAPE_SAFE_BOTTOM,
            SIM_LANDSCAPE_SAFE_SIDE,
        ),
    };
    let clean_f32: fn(f32) -> f32 = |val: f32| -> f32 {
        if val.is_finite() && val > 0.0 {
            val
        } else {
            0.0
        }
    };
    let is_portrait_mobile: bool = vp_h > vp_w && vp_w < 920.0;
    let is_landscape_mobile: bool = vp_w >= vp_h && vp_h < 540.0;
    let fallback_top: f32 = if is_portrait_mobile {
        SIM_PORTRAIT_SAFE_TOP
    } else if is_landscape_mobile {
        28.0
    } else {
        0.0
    };
    let max_h_each: f32 = (vp_w.max(320.0) * 0.16).max(0.0);
    let max_v_each: f32 = (vp_h.max(240.0) * 0.16).max(0.0);
    let top: f32 = clean_f32(live.get_top())
        .max(sim.get_top())
        .max(fallback_top)
        .min(max_v_each);
    let right: f32 = clean_f32(live.get_right())
        .max(sim.get_right())
        .min(max_h_each);
    let bottom: f32 = clean_f32(live.get_bottom())
        .max(sim.get_bottom())
        .min(max_v_each);
    let left: f32 = clean_f32(live.get_left())
        .max(sim.get_left())
        .min(max_h_each);
    SafeAreaInsets::new(top, right, bottom, left)
}

/// Computes the padded safe-area content envelope strictly inside hardware cutouts and gesture bars.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `SafeAreaInsets` - Effective safe-area insets.
///
/// # Returns
///
/// - `Rect` - Safe interactive content envelope.
pub(crate) fn compute_safe_rect(vp_w: f32, vp_h: f32, insets: SafeAreaInsets) -> Rect {
    let raw_w: f32 = (vp_w - insets.get_left() - insets.get_right()).max(200.0);
    let raw_h: f32 = (vp_h - insets.get_top() - insets.get_bottom()).max(200.0);
    let pad: f32 = if raw_w >= 920.0 && raw_h >= 540.0 {
        14.0
    } else {
        10.0
    };
    Rect::new(
        insets.get_left() + pad,
        insets.get_top() + pad,
        (raw_w - pad * 2.0).max(220.0),
        (raw_h - pad * 2.0).max(200.0),
    )
}

/// Selects the responsive HUD topology (`Desktop`, `MobilePortrait`, or `MobileLandscape`) from viewport and safe-area dimensions.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `Rect` - Computed safe-area content rectangle.
///
/// # Returns
///
/// - `LayoutMode` - Selected responsive layout mode.
pub(crate) fn detect_layout_mode(vp_w: f32, vp_h: f32, safe_rect: Rect) -> LayoutMode {
    if safe_rect.get_width() >= 920.0 && safe_rect.get_height() >= 520.0 && vp_w >= vp_h * 1.05 {
        LayoutMode::Desktop
    } else if vp_h >= vp_w {
        LayoutMode::MobilePortrait
    } else {
        LayoutMode::MobileLandscape
    }
}

/// Tests whether a 2D pointer coordinate lies inside a positive-area rectangle.
///
/// # Arguments
///
/// - `Point` - Pointer coordinate.
/// - `Rect` - Bounding rectangle.
///
/// # Returns
///
/// - `bool` - `true` when the point is inside the rectangle.
pub(crate) fn point_in_rect(pt: Point, rect: Rect) -> bool {
    if rect.get_width() <= 0.5 || rect.get_height() <= 0.5 {
        return false;
    }
    let px: f32 = pt.get_x();
    let py: f32 = pt.get_y();
    px >= rect.get_x()
        && px <= rect.get_x() + rect.get_width()
        && py >= rect.get_y()
        && py <= rect.get_y() + rect.get_height()
}

/// Returns an off-screen zero-sized hitbox rectangle for inactive drawer controls.
///
/// # Returns
///
/// - `Rect` - Disabled off-screen rectangle.
fn hidden_rect() -> Rect {
    Rect::new(-9999.0, -9999.0, 0.0, 0.0)
}

/// Draws a tiny four-point diamond jewel stud centered at `(cx, cy)`.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Diamond stud center coordinate.
/// - `f32` - Half-extent radius in logical pixels.
/// - `Color` - Fill color.
fn draw_diamond_stud(ctx: &mut GameRenderContext<'_>, center: Point, rad: f32, color: Color) {
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let top: Point = Point::new(cx, cy - rad);
    let right: Point = Point::new(cx + rad, cy);
    let bottom: Point = Point::new(cx, cy + rad);
    let left: Point = Point::new(cx - rad, cy);
    ctx.fill_triangle(top, right, bottom, color);
    ctx.fill_triangle(top, bottom, left, color);
}

/// Draws overflow-safe text centered horizontally and vertically within a target box with drop shadow.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Container rectangle.
/// - `&str` - Caption string.
/// - `f32` - Preferred font size in logical points.
/// - `Color` - Foreground text color.
fn draw_centered_text(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    text: &str,
    font: f32,
    color: Color,
) {
    let (fitted, eff_font): (String, f32) =
        fit_text_to_width(text, font, (font * 0.74).max(9.5), rect.get_width() - 10.0);
    let tw: f32 = estimate_text_w(&fitted, eff_font);
    let tx: f32 = (rect.get_x() + (rect.get_width() - tw) * 0.5).max(rect.get_x() + 4.0);
    let ty: f32 = rect.get_y() + (rect.get_height() - eff_font * 1.24) * 0.5;
    if color.get_red() > 80 || color.get_green() > 80 || color.get_blue() > 80 {
        ctx.draw_text(
            Point::new(tx + 1.0, ty + 1.2),
            fitted.clone(),
            eff_font,
            Color::rgba(4, 6, 12, 168),
        );
    }
    ctx.draw_text(Point::new(tx, ty), fitted, eff_font, color);
}

/// Draws overflow-safe left-aligned text inside `max_w` with subtle drop shadow.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Top-left origin.
/// - `f32` - Maximum horizontal width in logical pixels.
/// - `&str` - Text string.
/// - `f32` - Preferred font size in logical points.
/// - `Color` - Foreground text color.
fn draw_fitted_text(
    ctx: &mut GameRenderContext<'_>,
    pos: Point,
    max_w: f32,
    text: &str,
    font: f32,
    color: Color,
) {
    let (fitted, eff_font): (String, f32) =
        fit_text_to_width(text, font, (font * 0.76).max(9.5), max_w);
    ctx.draw_text(
        Point::new(pos.get_x() + 1.0, pos.get_y() + 1.1),
        fitted.clone(),
        eff_font,
        Color::rgba(3, 5, 11, 155),
    );
    ctx.draw_text(pos, fitted, eff_font, color);
}

/// Draws a double-bezel horological filigree glass panel with obsidian outer rim, inset champagne border, top sheen, and diamond corner studs.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Panel rectangle.
/// - `Color` - Accent color for rim lighting and corner studs.
/// - `bool` - Whether the panel is energized (e.g., Flow State or dilemma active).
fn draw_glass_panel(ctx: &mut GameRenderContext<'_>, rect: Rect, accent: Color, energized: bool) {
    if rect.get_width() <= 2.0 || rect.get_height() <= 2.0 {
        return;
    }
    ctx.fill_rounded_rect(
        Rect::new(
            rect.get_x() + 3.0,
            rect.get_y() + 5.0,
            rect.get_width(),
            rect.get_height(),
        ),
        Color::rgba(2, 4, 10, 156),
        15.0,
    );
    if energized {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() - 3.0,
                rect.get_y() - 3.0,
                rect.get_width() + 6.0,
                rect.get_height() + 6.0,
            ),
            Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 36),
            17.0,
        );
    }
    ctx.fill_rounded_rect(rect, Color::rgba(11, 15, 25, 238), 14.0);
    let sheen_h: f32 = (rect.get_height() * 0.22).clamp(18.0, 42.0);
    ctx.fill_rounded_rect(
        Rect::new(
            rect.get_x() + 2.0,
            rect.get_y() + 2.0,
            rect.get_width() - 4.0,
            sheen_h,
        ),
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 19),
        12.0,
    );
    ctx.stroke_rect(rect, 1.2, Color::rgba(4, 6, 12, 225));
    let inner: Rect = Rect::new(
        rect.get_x() + 2.0,
        rect.get_y() + 2.0,
        (rect.get_width() - 4.0).max(2.0),
        (rect.get_height() - 4.0).max(2.0),
    );
    ctx.stroke_rect(
        inner,
        if energized { 1.5 } else { 1.0 },
        Color::rgba(
            accent.get_red(),
            accent.get_green(),
            accent.get_blue(),
            if energized { 210 } else { 86 },
        ),
    );
    ctx.draw_line(
        Point::new(rect.get_x() + 18.0, rect.get_y() + 2.0),
        Point::new(rect.get_x() + rect.get_width() - 18.0, rect.get_y() + 2.0),
        1.2,
        Color::rgba(255, 246, 214, if energized { 188 } else { 92 }),
    );
    let stud_col: Color = Color::rgba(
        accent.get_red(),
        accent.get_green(),
        accent.get_blue(),
        if energized { 235 } else { 165 },
    );
    let inset: f32 = 7.0;
    let x0: f32 = rect.get_x() + inset;
    let y0: f32 = rect.get_y() + inset;
    let x1: f32 = rect.get_x() + rect.get_width() - inset;
    let y1: f32 = rect.get_y() + rect.get_height() - inset;
    draw_diamond_stud(ctx, Point::new(x0, y0), 2.6, stud_col);
    draw_diamond_stud(ctx, Point::new(x1, y0), 2.6, stud_col);
    draw_diamond_stud(ctx, Point::new(x0, y1), 2.6, stud_col);
    draw_diamond_stud(ctx, Point::new(x1, y1), 2.6, stud_col);
}

/// Draws a double-bezel tactile button with specular glass cap, optional leading icon, and overflow-safe caption.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Button rectangle.
/// - `Option<ImageBuffer>` - Optional `64x64` procedural icon texture.
/// - `&str` - Button caption (`""` for pure-icon mobile buttons).
/// - `f32` - Font size in logical points.
/// - `(bool, bool, bool)` - `(hovered, primary_gold, enabled)`.
fn draw_icon_button(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    icon_opt: Option<ImageBuffer>,
    label: &str,
    font: f32,
    state: (bool, bool, bool),
) {
    if rect.get_width() <= 1.0 || rect.get_height() <= 1.0 {
        return;
    }
    let (hovered, primary, enabled): (bool, bool, bool) = state;
    if enabled && (primary || hovered) {
        let glow_col: Color = if primary {
            Color::rgba(255, 202, 68, if hovered { 78 } else { 44 })
        } else {
            Color::rgba(116, 198, 255, 46)
        };
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() - 2.5,
                rect.get_y() - 2.5,
                rect.get_width() + 5.0,
                rect.get_height() + 5.0,
            ),
            glow_col,
            12.0,
        );
    }
    let bg: Color = if !enabled {
        Color::rgba(18, 22, 32, 174)
    } else if primary {
        if hovered {
            Color::rgba(248, 204, 78, 252)
        } else {
            Color::rgba(218, 168, 48, 245)
        }
    } else if hovered {
        Color::rgba(42, 58, 84, 246)
    } else {
        Color::rgba(22, 30, 44, 234)
    };
    let border: Color = if !enabled {
        Color::rgba(255, 255, 255, 32)
    } else if primary {
        Color::rgba(255, 246, 198, 252)
    } else if hovered {
        Color::rgba(255, 220, 112, 238)
    } else {
        Color::rgba(156, 192, 238, 88)
    };
    ctx.fill_rounded_rect(rect, bg, 10.0);
    if enabled {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() + 2.0,
                rect.get_y() + 2.0,
                (rect.get_width() - 4.0).max(2.0),
                rect.get_height() * 0.44,
            ),
            if primary {
                Color::rgba(255, 255, 240, 62)
            } else {
                Color::rgba(255, 255, 255, 22)
            },
            8.0,
        );
    }
    ctx.stroke_rect(rect, if hovered || primary { 1.6 } else { 1.1 }, border);
    if let Some(icon_buf) = icon_opt {
        if label.is_empty() {
            let isz: f32 = (rect.get_width().min(rect.get_height()) * 0.56).clamp(16.0, 26.0);
            ctx.draw_image(
                Rect::new(
                    rect.get_x() + (rect.get_width() - isz) * 0.5,
                    rect.get_y() + (rect.get_height() - isz) * 0.5,
                    isz,
                    isz,
                ),
                icon_buf,
            );
            return;
        }
        let isz: f32 = (rect.get_height() * 0.54).clamp(15.0, 22.0);
        let fg: Color = if !enabled {
            Color::rgba(126, 140, 162, 188)
        } else if primary {
            Color::rgba(14, 16, 24, 255)
        } else {
            Color::rgba(244, 248, 255, 252)
        };
        let avail_text_w: f32 = (rect.get_width() - isz - 18.0).max(24.0);
        let (fitted, eff_font): (String, f32) =
            fit_text_to_width(label, font, (font * 0.75).max(9.5), avail_text_w);
        let tw: f32 = estimate_text_w(&fitted, eff_font);
        let group_w: f32 = isz + 6.0 + tw;
        let gx: f32 = (rect.get_x() + (rect.get_width() - group_w) * 0.5).max(rect.get_x() + 6.0);
        ctx.draw_image(
            Rect::new(gx, rect.get_y() + (rect.get_height() - isz) * 0.5, isz, isz),
            icon_buf,
        );
        let ty: f32 = rect.get_y() + (rect.get_height() - eff_font * 1.24) * 0.5;
        ctx.draw_text(Point::new(gx + isz + 6.0, ty), fitted, eff_font, fg);
    } else {
        let fg: Color = if !enabled {
            Color::rgba(126, 140, 162, 188)
        } else if primary {
            Color::rgba(14, 16, 24, 255)
        } else {
            Color::rgba(244, 248, 255, 252)
        };
        draw_centered_text(ctx, rect, label, font, fg);
    }
}

/// Draws a standard text button delegating to [`draw_icon_button`] without a leading icon.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Button rectangle.
/// - `&str` - Button caption.
/// - `f32` - Font size in logical points.
/// - `bool` - Whether hovered by the pointer.
/// - `bool` - Whether highlighted with primary gold styling.
/// - `bool` - Whether enabled for interaction.
fn draw_button(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    label: &str,
    font: f32,
    hovered: bool,
    primary: bool,
    enabled: bool,
) {
    draw_icon_button(ctx, rect, None, label, font, (hovered, primary, enabled));
}

/// Draws the 24-facet round-brilliant Fate Crystal with chromatic caustic dispersion, 60-tick horological guilloché bezel, counter-rotating filigree ring, and constellation chords.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `StoneVisual` - Bundled visual and animation parameters for the crystal.
fn draw_celestial_stone(ctx: &mut GameRenderContext<'_>, vis: StoneVisual) {
    let center: Point = vis.get_center();
    let radius: f32 = vis.get_radius();
    let anim_time: f32 = vis.get_anim_time();
    let kick: f32 = vis.get_kick();
    let in_flow: bool = vis.get_in_flow();
    let risk_pct: f64 = vis.get_risk_pct();
    let combo: u32 = vis.get_combo();
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let danger: bool = risk_pct > 7.5;
    let ring_col: Color = if danger {
        Color::rgba(255, 98, 78, 178)
    } else if in_flow {
        Color::rgba(255, 220, 98, 205)
    } else {
        Color::rgba(122, 202, 255, 148)
    };
    ctx.fill_circle(
        center,
        radius * 1.54,
        if danger {
            Color::rgba(246, 62, 52, 28)
        } else if in_flow {
            Color::rgba(255, 204, 68, 42)
        } else {
            Color::rgba(88, 164, 255, 24)
        },
    );
    ctx.fill_circle(
        center,
        radius * 1.28,
        if danger {
            Color::rgba(255, 108, 74, 48)
        } else if in_flow {
            Color::rgba(255, 222, 96, 66)
        } else {
            Color::rgba(142, 206, 255, 42)
        },
    );
    let spin_speed: f32 = if in_flow { 1.55 } else { 0.58 } + (combo.min(30) as f32) * 0.038;
    let bezel_r: f32 = radius * 1.38;
    let bezel_base_ang: f32 = anim_time * spin_speed * 0.45;
    for tick in 0..36 {
        let ang: f32 = bezel_base_ang + (tick as f32 / 36.0) * TAU;
        let (sa, ca): (f32, f32) = ang.sin_cos();
        let is_cardinal: bool = tick % 9 == 0;
        let is_major: bool = tick % 3 == 0;
        let inner_len: f32 = if is_cardinal {
            radius * 0.13
        } else if is_major {
            radius * 0.082
        } else {
            radius * 0.042
        };
        let r0: f32 = bezel_r - inner_len;
        let p0: Point = Point::new(cx + ca * r0, cy + sa * r0);
        let p1: Point = Point::new(cx + ca * bezel_r, cy + sa * bezel_r);
        let tick_col: Color = if is_cardinal {
            Color::rgba(255, 246, 204, 236)
        } else if is_major {
            ring_col
        } else {
            Color::rgba(
                ring_col.get_red(),
                ring_col.get_green(),
                ring_col.get_blue(),
                74,
            )
        };
        ctx.draw_line(
            p0,
            p1,
            if is_cardinal {
                2.0
            } else if is_major {
                1.35
            } else {
                0.95
            },
            tick_col,
        );
    }
    let inner_ring_r: f32 = radius * 1.18;
    let inner_base_ang: f32 = -anim_time * spin_speed * 1.25;
    let inner_step: f32 = TAU / 24.0;
    let (mut prev_s, mut prev_c): (f32, f32) = inner_base_ang.sin_cos();
    let inner_col: Color = Color::rgba(255, 236, 162, 152);
    for seg in 0..24 {
        let next_ang: f32 = inner_base_ang + (seg as f32 + 1.0) * inner_step;
        let (next_s, next_c): (f32, f32) = next_ang.sin_cos();
        if seg % 4 != 3 {
            ctx.draw_line(
                Point::new(cx + prev_c * inner_ring_r, cy + prev_s * inner_ring_r),
                Point::new(cx + next_c * inner_ring_r, cy + next_s * inner_ring_r),
                1.5,
                inner_col,
            );
        }
        prev_s = next_s;
        prev_c = next_c;
    }
    let sat_count: usize = if in_flow { 6 } else { 4 };
    let mut sat_pts: [Point; 6] = [center; 6];
    for (idx, sat_slot) in sat_pts.iter_mut().enumerate().take(sat_count) {
        let ang: f32 = anim_time * (spin_speed * 1.12) + (idx as f32 / sat_count as f32) * TAU;
        *sat_slot = Point::new(cx + ang.cos() * bezel_r, cy + ang.sin() * bezel_r);
    }
    for idx in 0..sat_count {
        let next: usize = (idx + 1) % sat_count;
        ctx.draw_line(
            sat_pts[idx],
            sat_pts[next],
            0.9,
            Color::rgba(255, 236, 176, if in_flow { 64 } else { 36 }),
        );
        ctx.fill_circle(
            sat_pts[idx],
            5.8,
            Color::rgba(
                ring_col.get_red(),
                ring_col.get_green(),
                ring_col.get_blue(),
                92,
            ),
        );
        draw_diamond_stud(ctx, sat_pts[idx], 3.2, Color::rgba(255, 250, 228, 248));
    }
    let squash_x: f32 = 1.0 + kick * 0.12;
    let squash_y: f32 = 1.0 - kick * 0.09;
    let sides: usize = 12;
    let rot: f32 = anim_time * 0.26;
    let mut girdle: [Point; 12] = [center; 12];
    let mut star_ring: [Point; 12] = [center; 12];
    let mut table_ring: [Point; 12] = [center; 12];
    for idx in 0..sides {
        let a_girdle: f32 = rot + (idx as f32 / sides as f32) * TAU;
        let a_star: f32 = rot + ((idx as f32 + 0.5) / sides as f32) * TAU;
        girdle[idx] = Point::new(
            cx + a_girdle.cos() * radius * squash_x,
            cy + a_girdle.sin() * radius * squash_y,
        );
        star_ring[idx] = Point::new(
            cx + a_star.cos() * radius * 0.72 * squash_x,
            cy + a_star.sin() * radius * 0.72 * squash_y,
        );
        table_ring[idx] = Point::new(
            cx + a_girdle.cos() * radius * 0.44 * squash_x,
            cy + a_girdle.sin() * radius * 0.44 * squash_y,
        );
    }
    let (base_r, base_g, base_b): (f32, f32, f32) = if danger {
        (242.0, 78.0, 62.0)
    } else if in_flow {
        (254.0, 200.0, 64.0)
    } else {
        (214.0, 162.0, 64.0)
    };
    for idx in 0..sides {
        let next: usize = (idx + 1) % sides;
        let mid_ang: f32 = rot + ((idx as f32 + 0.5) / sides as f32) * TAU;
        let ndotl: f32 =
            ((-0.66 * mid_ang.cos() - 0.75 * mid_ang.sin()) * 0.5 + 0.5).clamp(0.0, 1.0);
        let disp: f32 = (mid_ang * 3.0 + anim_time * 1.9).sin() * 18.0;
        let sh_outer: f32 = 0.38 + ndotl * 0.82;
        ctx.fill_triangle(
            girdle[idx],
            girdle[next],
            star_ring[idx],
            Color::rgba(
                (base_r * sh_outer + disp).clamp(0.0, 255.0) as u8,
                (base_g * sh_outer).clamp(0.0, 255.0) as u8,
                (base_b * sh_outer - disp * 0.8 + 16.0).clamp(0.0, 255.0) as u8,
                250,
            ),
        );
        let sh_upper: f32 = (0.48 + ndotl * 0.84).min(1.34);
        ctx.fill_triangle(
            girdle[next],
            star_ring[idx],
            table_ring[next],
            Color::rgba(
                (base_r * sh_upper).clamp(0.0, 255.0) as u8,
                (base_g * sh_upper + disp * 0.4).clamp(0.0, 255.0) as u8,
                (base_b * sh_upper + 18.0).clamp(0.0, 255.0) as u8,
                252,
            ),
        );
        ctx.fill_triangle(
            girdle[idx],
            table_ring[idx],
            star_ring[idx],
            Color::rgba(
                (base_r * (sh_outer * 0.92)).clamp(0.0, 255.0) as u8,
                (base_g * (sh_outer * 0.94)).clamp(0.0, 255.0) as u8,
                (base_b * sh_outer + 26.0).clamp(0.0, 255.0) as u8,
                250,
            ),
        );
        ctx.fill_triangle(
            star_ring[idx],
            table_ring[idx],
            table_ring[next],
            Color::rgba(
                (base_r * (0.64 + ndotl * 0.68)).clamp(0.0, 255.0) as u8,
                (base_g * (0.64 + ndotl * 0.68)).clamp(0.0, 255.0) as u8,
                (base_b * (0.72 + ndotl * 0.68) + 28.0).clamp(0.0, 255.0) as u8,
                254,
            ),
        );
        let table_sh: f32 = 0.82 + ndotl * 0.48;
        ctx.fill_triangle(
            center,
            table_ring[idx],
            table_ring[next],
            Color::rgba(
                (base_r * table_sh).clamp(0.0, 255.0) as u8,
                (base_g * table_sh + 12.0).clamp(0.0, 255.0) as u8,
                (base_b * table_sh + 38.0).clamp(0.0, 255.0) as u8,
                255,
            ),
        );
        ctx.draw_line(
            girdle[idx],
            girdle[next],
            1.6,
            Color::rgba(255, 246, 206, 198),
        );
        ctx.draw_line(
            girdle[idx],
            star_ring[idx],
            0.95,
            Color::rgba(255, 248, 224, 112),
        );
        ctx.draw_line(
            star_ring[idx],
            table_ring[idx],
            0.9,
            Color::rgba(255, 250, 232, 124),
        );
        ctx.draw_line(
            table_ring[idx],
            table_ring[next],
            1.1,
            Color::rgba(255, 252, 236, 152),
        );
    }
    let flare_x: f32 = cx - radius * 0.25;
    let flare_y: f32 = cy - radius * 0.27;
    ctx.fill_circle(
        Point::new(flare_x, flare_y),
        radius * 0.19,
        Color::rgba(255, 252, 238, 126),
    );
    ctx.fill_circle(
        Point::new(flare_x - radius * 0.03, flare_y - radius * 0.03),
        radius * 0.075,
        Color::rgba(255, 255, 255, 228),
    );
    let glint_len: f32 = radius * (0.20 + (anim_time * 3.4).sin().abs() * 0.08);
    ctx.draw_line(
        Point::new(flare_x - glint_len, flare_y),
        Point::new(flare_x + glint_len, flare_y),
        1.2,
        Color::rgba(255, 255, 248, 210),
    );
    ctx.draw_line(
        Point::new(flare_x, flare_y - glint_len),
        Point::new(flare_x, flare_y + glint_len),
        1.2,
        Color::rgba(255, 255, 248, 210),
    );
}

/// Populates drawer hitboxes (`asset_btns`, `school_btns`, `ascend_btn`, `buy_shard_btn`, `sell_shard_btn`) for the active mobile tab while hiding inactive tabs' hitboxes.
///
/// # Arguments
///
/// - `Rect` - Active mobile drawer container rectangle.
/// - `MobileTab` - Currently selected mobile drawer tab.
///
/// # Returns
///
/// - `([Rect; 4], [Rect; 4], Rect, Rect, Rect)` - `(asset_btns, school_btns, ascend_btn, buy_shard_btn, sell_shard_btn)`.
fn compute_mobile_drawer_hitboxes(
    drawer: Rect,
    tab: MobileTab,
) -> ([Rect; 4], [Rect; 4], Rect, Rect, Rect) {
    let mut asset_btns: [Rect; 4] = [hidden_rect(); 4];
    let mut school_btns: [Rect; 4] = [hidden_rect(); 4];
    let mut ascend_btn: Rect = hidden_rect();
    let mut buy_shard_btn: Rect = hidden_rect();
    let mut sell_shard_btn: Rect = hidden_rect();
    let inner_x: f32 = drawer.get_x() + 10.0;
    let inner_w: f32 = (drawer.get_width() - 20.0).max(160.0);
    let top_y: f32 = drawer.get_y() + 34.0;
    let avail_h: f32 = (drawer.get_height() - 44.0).max(96.0);
    match tab {
        MobileTab::Assets => {
            let gap: f32 = 8.0;
            let cell_w: f32 = ((inner_w - gap) * 0.5).max(72.0);
            let cell_h: f32 = ((avail_h - gap) * 0.5).clamp(46.0, 86.0);
            asset_btns = [
                Rect::new(inner_x, top_y, cell_w, cell_h),
                Rect::new(inner_x + cell_w + gap, top_y, cell_w, cell_h),
                Rect::new(inner_x, top_y + cell_h + gap, cell_w, cell_h),
                Rect::new(inner_x + cell_w + gap, top_y + cell_h + gap, cell_w, cell_h),
            ];
        }
        MobileTab::Market => {
            let btn_h: f32 = 44.0_f32.min((avail_h * 0.30).max(38.0));
            let btn_y: f32 = drawer.get_y() + drawer.get_height() - btn_h - 10.0;
            let btn_w: f32 = ((inner_w - 8.0) * 0.5).max(72.0);
            buy_shard_btn = Rect::new(inner_x, btn_y, btn_w, btn_h);
            sell_shard_btn = Rect::new(inner_x + btn_w + 8.0, btn_y, btn_w, btn_h);
        }
        MobileTab::Philosophy => {
            let asc_h: f32 = 44.0_f32.min((avail_h * 0.28).max(38.0));
            ascend_btn = Rect::new(
                inner_x,
                drawer.get_y() + drawer.get_height() - asc_h - 10.0,
                inner_w,
                asc_h,
            );
            let grid_avail_h: f32 = (ascend_btn.get_y() - top_y - 26.0).max(76.0);
            let gap: f32 = 8.0;
            let cell_w: f32 = ((inner_w - gap) * 0.5).max(72.0);
            let cell_h: f32 = ((grid_avail_h - gap) * 0.5).clamp(38.0, 62.0);
            school_btns = [
                Rect::new(inner_x, top_y, cell_w, cell_h),
                Rect::new(inner_x + cell_w + gap, top_y, cell_w, cell_h),
                Rect::new(inner_x, top_y + cell_h + gap, cell_w, cell_h),
                Rect::new(inner_x + cell_w + gap, top_y + cell_h + gap, cell_w, cell_h),
            ];
        }
    }
    (
        asset_btns,
        school_btns,
        ascend_btn,
        buy_shard_btn,
        sell_shard_btn,
    )
}

/// Computes safe-area-bounded responsive HUD geometry across `Desktop`, `MobilePortrait`, and `MobileLandscape`.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `SafeAreaInsets` - Effective safe-area insets in logical pixels.
/// - `MobileTab` - Active mobile drawer tab.
///
/// # Returns
///
/// - `UiLayout` - Precomputed safe-area-compliant interactive geometry.
pub(crate) fn compute_ui_layout(
    vp_w: f32,
    vp_h: f32,
    insets: SafeAreaInsets,
    mobile_tab: MobileTab,
) -> UiLayout {
    let safe: Rect = compute_safe_rect(vp_w, vp_h, insets);
    let mode: LayoutMode = detect_layout_mode(vp_w, vp_h, safe);
    match mode {
        LayoutMode::Desktop => {
            let gap: f32 = 14.0;
            let top_h: f32 = 60.0;
            let top_bar: Rect = Rect::new(safe.get_x(), safe.get_y(), safe.get_width(), top_h);
            let ledger_anchor: Point = Point::new(top_bar.get_x() + 28.0, top_bar.get_y() + 30.0);
            let ctrl_y: f32 = top_bar.get_y() + (top_h - 36.0) * 0.5;
            let pause_btn: Rect = Rect::new(top_bar.right() - 106.0, ctrl_y, 94.0, 36.0);
            let help_btn: Rect = Rect::new(pause_btn.get_x() - 102.0, ctrl_y, 94.0, 36.0);
            let mute_btn: Rect = Rect::new(help_btn.get_x() - 108.0, ctrl_y, 100.0, 36.0);
            let body_y: f32 = top_bar.bottom() + gap;
            let body_h: f32 = (safe.bottom() - body_y).max(380.0);
            let side_w: f32 = (safe.get_width() * 0.275).clamp(272.0, 376.0);
            let center_w: f32 = (safe.get_width() - side_w * 2.0 - gap * 2.0).max(300.0);
            let left_panel: Rect = Rect::new(safe.get_x(), body_y, side_w, body_h);
            let center_panel: Rect = Rect::new(left_panel.right() + gap, body_y, center_w, body_h);
            let right_panel: Rect = Rect::new(center_panel.right() + gap, body_y, side_w, body_h);
            let ax: f32 = left_panel.get_x() + 14.0;
            let aw: f32 = left_panel.get_width() - 28.0;
            let ay0: f32 = left_panel.get_y() + 42.0;
            let ah: f32 = ((body_h - 246.0) / 4.0).clamp(52.0, 68.0);
            let agap: f32 = 8.0;
            let asset_btns: [Rect; 4] = [
                Rect::new(ax, ay0, aw, ah),
                Rect::new(ax, ay0 + (ah + agap), aw, ah),
                Rect::new(ax, ay0 + (ah + agap) * 2.0, aw, ah),
                Rect::new(ax, ay0 + (ah + agap) * 3.0, aw, ah),
            ];
            let ascend_btn: Rect = Rect::new(ax, left_panel.bottom() - 56.0, aw, 44.0);
            let school_y: f32 = ay0 + (ah + agap) * 4.0 + 28.0;
            let sw: f32 = (aw - 8.0) * 0.5;
            let sh: f32 = 38.0;
            let school_btns: [Rect; 4] = [
                Rect::new(ax, school_y, sw, sh),
                Rect::new(ax + sw + 8.0, school_y, sw, sh),
                Rect::new(ax, school_y + sh + 8.0, sw, sh),
                Rect::new(ax + sw + 8.0, school_y + sh + 8.0, sw, sh),
            ];
            let orb_cx: f32 = center_panel.get_x() + center_panel.get_width() * 0.5;
            let orb_cy: f32 = center_panel.get_y() + center_panel.get_height() * 0.44;
            let orb_radius: f32 =
                (center_panel.get_width().min(center_panel.get_height()) * 0.20).clamp(64.0, 108.0);
            let cash_w: f32 = (center_panel.get_width() - 48.0).clamp(196.0, 252.0);
            let cashout_btn: Rect = Rect::new(
                center_panel.get_x() + (center_panel.get_width() - cash_w) * 0.5,
                center_panel.bottom() - 114.0,
                cash_w,
                46.0,
            );
            let rx: f32 = right_panel.get_x() + 14.0;
            let rw: f32 = right_panel.get_width() - 28.0;
            let chart_h: f32 = (body_h * 0.28).clamp(118.0, 168.0);
            let trade_y: f32 = right_panel.get_y() + 138.0 + chart_h;
            let tw: f32 = (rw - 10.0) * 0.5;
            let buy_shard_btn: Rect = Rect::new(rx, trade_y, tw, 42.0);
            let sell_shard_btn: Rect = Rect::new(rx + tw + 10.0, trade_y, tw, 42.0);
            let dw: f32 = (safe.get_width() * 0.60).clamp(500.0, 720.0);
            let dh: f32 = 166.0;
            let dx: f32 = safe.get_x() + (safe.get_width() - dw) * 0.5;
            let dy: f32 = (safe.bottom() - dh - 8.0).max(body_y + 12.0);
            let dilemma_card: Rect = Rect::new(dx, dy, dw, dh);
            let dbtn_w: f32 = (dw - 40.0) * 0.5;
            let dilemma_a_btn: Rect = Rect::new(dx + 14.0, dy + dh - 66.0, dbtn_w, 52.0);
            let dilemma_b_btn: Rect = Rect::new(dx + 26.0 + dbtn_w, dy + dh - 66.0, dbtn_w, 52.0);
            UiLayout {
                mode,
                safe_rect: safe,
                top_bar,
                bottom_nav: hidden_rect(),
                mobile_tab_btns: [hidden_rect(); 3],
                ledger_anchor,
                left_panel,
                center_panel,
                right_panel,
                orb_center: Point::new(orb_cx, orb_cy),
                orb_radius,
                cashout_btn,
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                mute_btn,
                help_btn,
                pause_btn,
                dilemma_card,
                dilemma_a_btn,
                dilemma_b_btn,
            }
        }
        LayoutMode::MobilePortrait => {
            let gap: f32 = 8.0;
            let top_h: f32 = 66.0;
            let top_bar: Rect = Rect::new(safe.get_x(), safe.get_y(), safe.get_width(), top_h);
            let ledger_anchor: Point = Point::new(top_bar.get_x() + 23.0, top_bar.get_y() + 23.0);
            let icon_btn_sz: f32 = 38.0;
            let ctrl_y: f32 = top_bar.get_y() + 6.0;
            let pause_btn: Rect = Rect::new(
                top_bar.right() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let help_btn: Rect = Rect::new(
                pause_btn.get_x() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let mute_btn: Rect = Rect::new(
                help_btn.get_x() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let nav_h: f32 = 54.0;
            let bottom_nav: Rect =
                Rect::new(safe.get_x(), safe.bottom() - nav_h, safe.get_width(), nav_h);
            let tab_w: f32 = (bottom_nav.get_width() - 16.0) / 3.0;
            let mobile_tab_btns: [Rect; 3] = [
                Rect::new(
                    bottom_nav.get_x() + 4.0,
                    bottom_nav.get_y() + 5.0,
                    tab_w,
                    44.0,
                ),
                Rect::new(
                    bottom_nav.get_x() + 8.0 + tab_w,
                    bottom_nav.get_y() + 5.0,
                    tab_w,
                    44.0,
                ),
                Rect::new(
                    bottom_nav.get_x() + 12.0 + tab_w * 2.0,
                    bottom_nav.get_y() + 5.0,
                    tab_w,
                    44.0,
                ),
            ];
            let mid_y: f32 = top_bar.bottom() + gap;
            let mid_h: f32 = (bottom_nav.get_y() - gap - mid_y).max(248.0);
            let arena_h: f32 = (mid_h * 0.52).clamp(210.0, 356.0);
            let center_panel: Rect = Rect::new(safe.get_x(), mid_y, safe.get_width(), arena_h);
            let drawer_y: f32 = center_panel.bottom() + gap;
            let drawer_h: f32 = (bottom_nav.get_y() - gap - drawer_y).max(146.0);
            let drawer_panel: Rect = Rect::new(safe.get_x(), drawer_y, safe.get_width(), drawer_h);
            let orb_cx: f32 = center_panel.get_x() + center_panel.get_width() * 0.5;
            let orb_cy: f32 = center_panel.get_y() + arena_h * 0.43;
            let orb_radius: f32 = (arena_h * 0.24)
                .min(center_panel.get_width() * 0.19)
                .clamp(44.0, 74.0);
            let cash_w: f32 = (center_panel.get_width() - 28.0).clamp(176.0, 286.0);
            let cashout_btn: Rect = Rect::new(
                center_panel.get_x() + (center_panel.get_width() - cash_w) * 0.5,
                center_panel.bottom() - 56.0,
                cash_w,
                44.0,
            );
            let (asset_btns, school_btns, ascend_btn, buy_shard_btn, sell_shard_btn) =
                compute_mobile_drawer_hitboxes(drawer_panel, mobile_tab);
            let dw: f32 = (safe.get_width() - 4.0).max(220.0);
            let dh: f32 = 186.0;
            let dx: f32 = safe.get_x() + (safe.get_width() - dw) * 0.5;
            let dy: f32 = (bottom_nav.get_y() - dh - 8.0).max(top_bar.bottom() + 6.0);
            let dilemma_card: Rect = Rect::new(dx, dy, dw, dh);
            let dilemma_a_btn: Rect = Rect::new(dx + 12.0, dy + 80.0, dw - 24.0, 44.0);
            let dilemma_b_btn: Rect = Rect::new(dx + 12.0, dy + 132.0, dw - 24.0, 44.0);
            UiLayout {
                mode,
                safe_rect: safe,
                top_bar,
                bottom_nav,
                mobile_tab_btns,
                ledger_anchor,
                left_panel: drawer_panel,
                center_panel,
                right_panel: drawer_panel,
                orb_center: Point::new(orb_cx, orb_cy),
                orb_radius,
                cashout_btn,
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                mute_btn,
                help_btn,
                pause_btn,
                dilemma_card,
                dilemma_a_btn,
                dilemma_b_btn,
            }
        }
        LayoutMode::MobileLandscape => {
            let gap: f32 = 8.0;
            let top_h: f32 = 46.0;
            let top_bar: Rect = Rect::new(safe.get_x(), safe.get_y(), safe.get_width(), top_h);
            let ledger_anchor: Point = Point::new(top_bar.get_x() + 21.0, top_bar.get_y() + 23.0);
            let icon_btn_sz: f32 = 36.0;
            let ctrl_y: f32 = top_bar.get_y() + 5.0;
            let pause_btn: Rect = Rect::new(
                top_bar.right() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let help_btn: Rect = Rect::new(
                pause_btn.get_x() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let mute_btn: Rect = Rect::new(
                help_btn.get_x() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let body_y: f32 = top_bar.bottom() + gap;
            let body_h: f32 = (safe.bottom() - body_y).max(176.0);
            let arena_w: f32 = (safe.get_width() * 0.43).clamp(220.0, 360.0);
            let center_panel: Rect = Rect::new(safe.get_x(), body_y, arena_w, body_h);
            let right_x: f32 = center_panel.right() + gap;
            let right_w: f32 = (safe.right() - right_x).max(220.0);
            let nav_h: f32 = 40.0;
            let bottom_nav: Rect = Rect::new(right_x, body_y, right_w, nav_h);
            let tab_w: f32 = (right_w - 14.0) / 3.0;
            let mobile_tab_btns: [Rect; 3] = [
                Rect::new(right_x + 3.0, body_y + 3.0, tab_w, 34.0),
                Rect::new(right_x + 7.0 + tab_w, body_y + 3.0, tab_w, 34.0),
                Rect::new(right_x + 11.0 + tab_w * 2.0, body_y + 3.0, tab_w, 34.0),
            ];
            let drawer_panel: Rect = Rect::new(
                right_x,
                bottom_nav.bottom() + 6.0,
                right_w,
                (body_h - nav_h - 6.0).max(126.0),
            );
            let orb_cx: f32 = center_panel.get_x() + arena_w * 0.5;
            let orb_cy: f32 = center_panel.get_y() + body_h * 0.45;
            let orb_radius: f32 = (body_h * 0.21).min(arena_w * 0.19).clamp(34.0, 58.0);
            let cash_w: f32 = (arena_w - 24.0).clamp(150.0, 236.0);
            let cashout_btn: Rect = Rect::new(
                center_panel.get_x() + (arena_w - cash_w) * 0.5,
                center_panel.bottom() - 52.0,
                cash_w,
                38.0,
            );
            let (asset_btns, school_btns, ascend_btn, buy_shard_btn, sell_shard_btn) =
                compute_mobile_drawer_hitboxes(drawer_panel, mobile_tab);
            let dw: f32 = (safe.get_width() * 0.82)
                .clamp(340.0, 620.0)
                .min(safe.get_width());
            let dh: f32 = 152.0_f32.min(safe.get_height() - 8.0);
            let dx: f32 = safe.get_x() + (safe.get_width() - dw) * 0.5;
            let dy: f32 = (safe.bottom() - dh - 4.0).max(top_bar.bottom() + 4.0);
            let dilemma_card: Rect = Rect::new(dx, dy, dw, dh);
            let dbtn_w: f32 = (dw - 32.0) * 0.5;
            let dilemma_a_btn: Rect = Rect::new(dx + 12.0, dy + dh - 52.0, dbtn_w, 42.0);
            let dilemma_b_btn: Rect = Rect::new(dx + 20.0 + dbtn_w, dy + dh - 52.0, dbtn_w, 42.0);
            UiLayout {
                mode,
                safe_rect: safe,
                top_bar,
                bottom_nav,
                mobile_tab_btns,
                ledger_anchor,
                left_panel: drawer_panel,
                center_panel,
                right_panel: drawer_panel,
                orb_center: Point::new(orb_cx, orb_cy),
                orb_radius,
                cashout_btn,
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                mute_btn,
                help_btn,
                pause_btn,
                dilemma_card,
                dilemma_a_btn,
                dilemma_b_btn,
            }
        }
    }
}

/// Computes safe-area-bounded title screen button rectangles (`Start`, `Help`).
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, Rect)` - Primary Start button and secondary Help button rectangles.
fn title_buttons(safe: Rect) -> (Rect, Rect) {
    let compact_h: bool = safe.get_height() < 460.0;
    let bw: f32 = (safe.get_width() * 0.72).clamp(210.0, 272.0);
    let bh: f32 = if compact_h { 44.0 } else { 50.0 };
    let help_h: f32 = if compact_h { 40.0 } else { 44.0 };
    let gap: f32 = if compact_h { 10.0 } else { 14.0 };
    let cx: f32 = safe.get_x() + (safe.get_width() - bw) * 0.5;
    let max_y0: f32 = safe.bottom() - bh - help_h - gap - 10.0;
    let ideal_y0: f32 = safe.get_y() + safe.get_height() * if compact_h { 0.62 } else { 0.66 };
    let y0: f32 = ideal_y0.min(max_y0).max(safe.get_y() + 120.0);
    (
        Rect::new(cx, y0, bw, bh),
        Rect::new(cx, y0 + bh + gap, bw, help_h),
    )
}

/// Computes safe-area-bounded pause modal card and three action button rectangles.
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, Rect, Rect, Rect)` - `(card, resume_btn, help_btn, title_btn)`.
fn pause_modal_rects(safe: Rect) -> (Rect, Rect, Rect, Rect) {
    let cw: f32 = 344.0_f32.min(safe.get_width() - 8.0);
    let ch: f32 = 266.0_f32.min(safe.get_height() - 8.0);
    let cx: f32 = safe.get_x() + (safe.get_width() - cw) * 0.5;
    let cy: f32 = safe.get_y() + (safe.get_height() - ch) * 0.5;
    let card: Rect = Rect::new(cx, cy, cw, ch);
    let btn_h: f32 = ((ch - 100.0) / 3.4).clamp(36.0, 44.0);
    let step: f32 = btn_h + 10.0;
    let y0: f32 = cy + ch - step * 3.0 - 8.0;
    let bx: f32 = cx + 26.0;
    let bw: f32 = (cw - 52.0).max(140.0);
    (
        card,
        Rect::new(bx, y0, bw, btn_h),
        Rect::new(bx, y0 + step, bw, btn_h),
        Rect::new(bx, y0 + step * 2.0, bw, btn_h),
    )
}

/// Computes safe-area-bounded help modal card and close button rectangles.
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, Rect)` - `(card, back_btn)`.
fn help_modal_rects(safe: Rect) -> (Rect, Rect) {
    let cw: f32 = 696.0_f32.min(safe.get_width() - 6.0);
    let ch: f32 = 432.0_f32.min(safe.get_height() - 6.0);
    let cx: f32 = safe.get_x() + (safe.get_width() - cw) * 0.5;
    let cy: f32 = safe.get_y() + (safe.get_height() - ch) * 0.5;
    let card: Rect = Rect::new(cx, cy, cw, ch);
    let bw: f32 = 186.0_f32.min(cw - 40.0);
    let bh: f32 = if ch < 340.0 { 38.0 } else { 42.0 };
    let back: Rect = Rect::new(cx + (cw - bw) * 0.5, cy + ch - bh - 14.0, bw, bh);
    (card, back)
}

/// Hit-tests primary mouse clicks and mobile touch taps across safe-area-bounded screens, tabs, and HUD controls.
///
/// # Arguments
///
/// - `&InputState` - Current frame input snapshot.
/// - `(f32, f32)` - Viewport `(width, height)` in logical pixels.
/// - `SafeAreaInsets` - Effective safe-area insets in logical pixels.
/// - `(UiScreen, MobileTab, bool)` - `(active_screen, active_mobile_tab, has_active_dilemma)`.
///
/// # Returns
///
/// - `Option<UiAction>` - Triggered action when a control is clicked or tapped.
pub(crate) fn poll_ui_click(
    input: &InputState,
    viewport: (f32, f32),
    insets: SafeAreaInsets,
    state: (UiScreen, MobileTab, bool),
) -> Option<UiAction> {
    if !input.is_button_just_pressed(PointerButton::Primary) {
        return None;
    }
    let (vp_w, vp_h): (f32, f32) = viewport;
    let (screen, mobile_tab, has_dilemma): (UiScreen, MobileTab, bool) = state;
    let safe: Rect = compute_safe_rect(vp_w, vp_h, insets);
    let ptr: Point = input.get_pointer_position();
    match screen {
        UiScreen::Title => {
            let (start_r, help_r): (Rect, Rect) = title_buttons(safe);
            if point_in_rect(ptr, start_r) {
                Some(UiAction::StartGame)
            } else if point_in_rect(ptr, help_r) {
                Some(UiAction::ToggleHelp)
            } else {
                None
            }
        }
        UiScreen::Paused => {
            let (_, b0, b1, b2): (Rect, Rect, Rect, Rect) = pause_modal_rects(safe);
            if point_in_rect(ptr, b0) {
                Some(UiAction::ResumeGame)
            } else if point_in_rect(ptr, b1) {
                Some(UiAction::ToggleHelp)
            } else if point_in_rect(ptr, b2) {
                Some(UiAction::ReturnTitle)
            } else {
                None
            }
        }
        UiScreen::Help => {
            let (_, back): (Rect, Rect) = help_modal_rects(safe);
            if point_in_rect(ptr, back) {
                Some(UiAction::ToggleHelp)
            } else {
                None
            }
        }
        UiScreen::Playing => {
            let lay: UiLayout = compute_ui_layout(vp_w, vp_h, insets, mobile_tab);
            if has_dilemma {
                if point_in_rect(ptr, lay.get_dilemma_a_btn()) {
                    return Some(UiAction::ChooseDilemma(true));
                }
                if point_in_rect(ptr, lay.get_dilemma_b_btn()) {
                    return Some(UiAction::ChooseDilemma(false));
                }
                if point_in_rect(ptr, lay.get_dilemma_card()) {
                    return None;
                }
            }
            if point_in_rect(ptr, lay.get_mute_btn()) {
                return Some(UiAction::ToggleMute);
            }
            if point_in_rect(ptr, lay.get_help_btn()) {
                return Some(UiAction::ToggleHelp);
            }
            if point_in_rect(ptr, lay.get_pause_btn()) {
                return Some(UiAction::OpenPause);
            }
            let tabs: [MobileTab; 3] = MobileTab::all();
            for (idx, tab_rect) in lay.get_mobile_tab_btns().iter().enumerate() {
                if point_in_rect(ptr, *tab_rect) {
                    return Some(UiAction::SelectMobileTab(tabs[idx]));
                }
            }
            if point_in_rect(ptr, lay.get_cashout_btn()) {
                return Some(UiAction::CashOut);
            }
            if point_in_rect(ptr, lay.get_ascend_btn()) {
                return Some(UiAction::Ascend);
            }
            if point_in_rect(ptr, lay.get_buy_shard_btn()) {
                return Some(UiAction::BuyShard);
            }
            if point_in_rect(ptr, lay.get_sell_shard_btn()) {
                return Some(UiAction::SellShard);
            }
            let assets: [AssetKind; 4] = AssetKind::all();
            for (idx, rect) in lay.get_asset_btns().iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(UiAction::BuyAsset(assets[idx]));
                }
            }
            let schools: [School; 4] = School::all();
            for (idx, rect) in lay.get_school_btns().iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(UiAction::SelectSchool(schools[idx]));
                }
            }
            let oc: Point = lay.get_orb_center();
            let dist: f32 = (ptr.get_x() - oc.get_x()).hypot(ptr.get_y() - oc.get_y());
            if dist <= lay.get_orb_radius() * 1.38 || point_in_rect(ptr, lay.get_center_panel()) {
                return Some(UiAction::PushStone);
            }
            None
        }
    }
}

/// Renders the edge-to-edge full-bleed twilight-obsidian cosmos backdrop with 20 smooth gradient bands, constellation lines, god-rays, mountain ridges, and milestone trail shrines.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `f32` - Elapsed animation clock in seconds.
/// - `bool` - Whether golden Flow State aura is active.
/// - `f32` - Current climb altitude percentage (`0.0..100.0`).
pub(crate) fn draw_backdrop(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    anim_time: f32,
    in_flow: bool,
    altitude: f32,
) {
    ctx.clear(Color::rgb(4, 6, 13));
    let bands: usize = 12;
    let bh: f32 = vp_h / bands as f32;
    for idx in 0..bands {
        let frac: f32 = idx as f32 / bands as f32;
        let smooth: f32 = frac * frac;
        let red: u8 = if in_flow {
            (8.0 + frac * 22.0 + smooth * 14.0) as u8
        } else {
            (4.0 + frac * 11.0 + smooth * 8.0) as u8
        };
        let green: u8 = if in_flow {
            (10.0 + frac * 18.0 + smooth * 10.0) as u8
        } else {
            (6.0 + frac * 15.0 + smooth * 9.0) as u8
        };
        let blue: u8 = (15.0 + frac * 24.0 + smooth * 18.0) as u8;
        ctx.fill_rect(
            Rect::new(0.0, idx as f32 * bh, vp_w, bh + 0.6),
            Color::rgb(red, green, blue),
        );
    }
    let peak_x: f32 = vp_w * 0.5;
    let peak_y: f32 = vp_h * 0.19;
    let halo_scale: f32 = vp_w.min(vp_h) * 0.30;
    ctx.fill_circle(
        Point::new(peak_x, peak_y + 24.0),
        halo_scale + (anim_time * 1.4).sin() * 10.0,
        if in_flow {
            Color::rgba(255, 198, 68, 36)
        } else {
            Color::rgba(76, 148, 255, 26)
        },
    );
    ctx.fill_circle(
        Point::new(vp_w * 0.22, vp_h * 0.35),
        halo_scale * 0.64,
        Color::rgba(118, 68, 224, 18),
    );
    ctx.fill_circle(
        Point::new(vp_w * 0.78, vp_h * 0.33),
        halo_scale * 0.66,
        Color::rgba(48, 174, 232, 18),
    );
    for ray_idx in 0..5 {
        let phase: f32 = anim_time * 0.18 + ray_idx as f32 * 1.26;
        let (sp, cp): (f32, f32) = phase.sin_cos();
        let spread: f32 = sp * 0.36 * vp_w;
        let half_w: f32 = 30.0 + cp.abs() * 32.0;
        let ray_alpha: u8 = if in_flow { 24 } else { 13 };
        ctx.fill_triangle(
            Point::new(peak_x, peak_y),
            Point::new(peak_x + spread - half_w, vp_h),
            Point::new(peak_x + spread + half_w, vp_h),
            if in_flow {
                Color::rgba(255, 214, 102, ray_alpha)
            } else {
                Color::rgba(136, 196, 255, ray_alpha)
            },
        );
    }
    let mut star_pts: [Point; 10] = [Point::new(0.0, 0.0); 10];
    let max_x: f32 = (vp_w - 4.0).max(5.0);
    let max_y: f32 = (vp_h - 4.0).max(5.0);
    let sky_h: f32 = (vp_h * 0.66).max(64.0);
    for idx in 0..32_usize {
        let fidx: f32 = idx as f32;
        let speed: f32 = 2.6 + (idx % 4) as f32 * 1.9;
        let sx: f32 = ((fidx * 223.7 + anim_time * speed) % vp_w).clamp(4.0, max_x);
        let sy: f32 = ((fidx * 97.3 + (anim_time * 0.28 + fidx).sin() * 12.0).rem_euclid(sky_h))
            .clamp(4.0, max_y);
        let pt: Point = Point::new(sx, sy);
        if idx < star_pts.len() {
            star_pts[idx] = pt;
        }
        let twinkle: f32 = (anim_time * 2.1 + fidx * 1.7).sin().abs();
        let alpha: u8 = (46.0 + twinkle * 184.0) as u8;
        let is_hero: bool = idx % 8 == 0;
        let rad: f32 = if is_hero {
            2.1
        } else {
            1.0 + (idx % 3) as f32 * 0.55
        };
        let col: Color = if in_flow || idx % 4 == 0 {
            Color::rgba(255, 228, 138, alpha)
        } else {
            Color::rgba(188, 222, 255, alpha)
        };
        ctx.fill_circle(pt, rad, col);
        if is_hero && twinkle > 0.66 {
            let spark: f32 = 4.5 + twinkle * 2.2;
            ctx.draw_line(
                Point::new(sx - spark, sy),
                Point::new(sx + spark, sy),
                0.95,
                col,
            );
            ctx.draw_line(
                Point::new(sx, sy - spark),
                Point::new(sx, sy + spark),
                0.95,
                col,
            );
        }
    }
    let max_const_sq: f32 = (vp_w * 0.28) * (vp_w * 0.28);
    let const_col: Color = Color::rgba(186, 220, 255, 30);
    for pair in 0..5_usize {
        let p0: Point = star_pts[pair * 2];
        let p1: Point = star_pts[pair * 2 + 1];
        let dx: f32 = p0.get_x() - p1.get_x();
        let dy: f32 = p0.get_y() - p1.get_y();
        if dx * dx + dy * dy < max_const_sq {
            ctx.draw_line(p0, p1, 0.8, const_col);
        }
    }
    ctx.fill_triangle(
        Point::new(vp_w * 0.22, vp_h * 0.37),
        Point::new(-40.0, vp_h),
        Point::new(vp_w * 0.56, vp_h),
        Color::rgba(11, 16, 29, 198),
    );
    ctx.fill_triangle(
        Point::new(vp_w * 0.78, vp_h * 0.35),
        Point::new(vp_w * 0.44, vp_h),
        Point::new(vp_w + 40.0, vp_h),
        Color::rgba(14, 19, 34, 198),
    );
    ctx.fill_triangle(
        Point::new(peak_x, peak_y),
        Point::new(vp_w * 0.10, vp_h),
        Point::new(peak_x, vp_h),
        Color::rgba(16, 22, 36, 238),
    );
    ctx.fill_triangle(
        Point::new(peak_x, peak_y),
        Point::new(peak_x, vp_h),
        Point::new(vp_w * 0.90, vp_h),
        Color::rgba(31, 41, 64, 238),
    );
    ctx.draw_line(
        Point::new(vp_w * 0.10, vp_h),
        Point::new(peak_x, peak_y),
        2.0,
        if in_flow {
            Color::rgba(255, 214, 96, 168)
        } else {
            Color::rgba(128, 192, 255, 108)
        },
    );
    ctx.draw_line(
        Point::new(peak_x, peak_y),
        Point::new(vp_w * 0.90, vp_h),
        1.7,
        if in_flow {
            Color::rgba(255, 234, 152, 138)
        } else {
            Color::rgba(255, 226, 138, 92)
        },
    );
    let horizon_y: f32 = vp_h * 0.77;
    for g_idx in 0..6 {
        let frac: f32 = g_idx as f32 / 5.0;
        let gy: f32 = horizon_y + frac * frac * (vp_h - horizon_y);
        ctx.draw_line(
            Point::new(0.0, gy),
            Point::new(vp_w, gy),
            0.9,
            Color::rgba(112, 170, 242, (12.0 + frac * 22.0) as u8),
        );
    }
    let climb_t: f32 = (altitude / 100.0).clamp(0.0, 1.0);
    let trail_start: Point = Point::new(vp_w * 0.34, vp_h * 0.88);
    let trail_peak: Point = Point::new(peak_x, peak_y + 12.0);
    ctx.draw_line(trail_start, trail_peak, 1.8, Color::rgba(255, 214, 102, 42));
    for gate in [0.25_f32, 0.50, 0.75, 1.0] {
        let gx: f32 = trail_start.get_x() + (trail_peak.get_x() - trail_start.get_x()) * gate;
        let gy: f32 = trail_start.get_y() + (trail_peak.get_y() - trail_start.get_y()) * gate;
        let reached: bool = climb_t >= gate;
        draw_diamond_stud(
            ctx,
            Point::new(gx, gy),
            if gate >= 0.99 { 5.2 } else { 3.4 },
            if reached {
                Color::rgba(255, 236, 146, 240)
            } else {
                Color::rgba(255, 214, 112, 92)
            },
        );
    }
    if climb_t > 0.01 {
        let cur_x: f32 = trail_start.get_x() + (trail_peak.get_x() - trail_start.get_x()) * climb_t;
        let cur_y: f32 = trail_start.get_y() + (trail_peak.get_y() - trail_start.get_y()) * climb_t;
        ctx.draw_line(
            trail_start,
            Point::new(cur_x, cur_y),
            3.0,
            Color::rgba(255, 218, 88, 182),
        );
        ctx.fill_circle(Point::new(cur_x, cur_y), 7.5, Color::rgba(255, 208, 72, 92));
        ctx.fill_circle(
            Point::new(cur_x, cur_y),
            3.5,
            Color::rgba(255, 250, 224, 248),
        );
    }
}

/// Renders the complete safe-area-bounded UI layer across desktop, mobile portrait, and mobile landscape modes.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `(f32, f32)` - Active screen-shake offset `(dx, dy)`.
/// - `&HudView<'_>` - Live read-only game state snapshot.
pub(crate) fn draw_hud_view(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    shake: (f32, f32),
    view: &HudView<'_>,
) {
    let ptr: Point = view.get_pointer();
    let safe: Rect = compute_safe_rect(vp_w, vp_h, view.get_safe_insets());
    let mode: LayoutMode = detect_layout_mode(vp_w, vp_h, safe);
    let is_mobile: bool = mode != LayoutMode::Desktop;
    if view.get_screen() == UiScreen::Title {
        draw_title_screen(ctx, safe, is_mobile, ptr, view.get_anim_time());
        return;
    }
    let lay: UiLayout =
        compute_ui_layout(vp_w, vp_h, view.get_safe_insets(), view.get_mobile_tab());
    draw_top_bar(ctx, ptr, &lay, view);
    match lay.get_mode() {
        LayoutMode::Desktop => {
            draw_left_panel(ctx, ptr, &lay, view);
            draw_center_panel(ctx, ptr, shake, &lay, view);
            draw_right_panel(ctx, ptr, &lay, view);
        }
        LayoutMode::MobilePortrait | LayoutMode::MobileLandscape => {
            draw_center_panel(ctx, ptr, shake, &lay, view);
            draw_mobile_drawer(ctx, ptr, &lay, view);
            draw_mobile_tab_dock(ctx, ptr, &lay, view);
        }
    }
    let school: School = view.get_prestige().get_school();
    let risk_pct: f64 = view.get_flow().collapse_risk(school) * 100.0;
    if view.get_flow().get_in_flow() {
        let pulse_a: u8 = (24.0 + (view.get_anim_time() * 4.5).sin().abs() * 34.0) as u8;
        ctx.stroke_rect(
            Rect::new(2.0, 2.0, vp_w - 4.0, vp_h - 4.0),
            4.5,
            Color::rgba(255, 212, 78, pulse_a),
        );
    }
    if risk_pct > 5.0 {
        let danger_a: u8 = ((risk_pct as f32 * 4.5)
            + (view.get_anim_time() * 7.5).sin().abs() * 42.0)
            .clamp(18.0, 128.0) as u8;
        ctx.stroke_rect(
            Rect::new(0.0, 0.0, vp_w, vp_h),
            7.0,
            Color::rgba(248, 68, 56, danger_a),
        );
    }
    if let Some(dilemma) = view.get_prestige().get_active_dilemma() {
        draw_dilemma_modal(ctx, ptr, &lay, dilemma, view.get_anim_time());
    }
    if view.get_toast_timer() > 0.0 && !view.get_toast_text().is_empty() {
        let max_tw: f32 = (safe.get_width() - 16.0).max(180.0);
        let desired_tw: f32 = (estimate_text_w(view.get_toast_text(), 13.0) + 34.0).min(max_tw);
        let toast_y: f32 = lay.get_top_bar().bottom() + 6.0;
        let tr: Rect = Rect::new(
            safe.get_x() + (safe.get_width() - desired_tw) * 0.5,
            toast_y,
            desired_tw,
            32.0,
        );
        ctx.fill_rounded_rect(
            Rect::new(tr.get_x() - 2.0, tr.get_y() - 2.0, desired_tw + 4.0, 36.0),
            Color::rgba(255, 208, 78, 42),
            11.0,
        );
        ctx.fill_rounded_rect(tr, Color::rgba(14, 20, 32, 246), 9.0);
        ctx.stroke_rect(tr, 1.4, Color::rgba(255, 220, 106, 238));
        draw_centered_text(
            ctx,
            tr,
            view.get_toast_text(),
            12.8,
            Color::rgba(255, 242, 190, 255),
        );
    }
    if view.get_screen() == UiScreen::Paused {
        draw_pause_overlay(ctx, vp_w, vp_h, safe, is_mobile, ptr);
    } else if view.get_screen() == UiScreen::Help {
        draw_help_overlay(ctx, vp_w, vp_h, safe, ptr);
    }
}

/// Renders the safe-area-bounded animated cosmic title screen for both desktop and mobile viewports.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Safe-area content rectangle.
/// - `bool` - Whether mobile touch typography is active.
/// - `Point` - Current pointer coordinate.
/// - `f32` - Elapsed animation clock in seconds.
fn draw_title_screen(
    ctx: &mut GameRenderContext<'_>,
    safe: Rect,
    is_mobile: bool,
    ptr: Point,
    anim_time: f32,
) {
    let cx: f32 = safe.get_x() + safe.get_width() * 0.5;
    let compact_h: bool = safe.get_height() < 460.0;
    let (start_r, help_r): (Rect, Rect) = title_buttons(safe);
    let badge_copy: &str = if safe.get_width() < 480.0 {
        UI_BADGE_MOBILE_ZH
    } else {
        UI_BADGE_ZH
    };
    let badge_w: f32 = (estimate_text_w(badge_copy, 12.0) + 30.0).min(safe.get_width() - 12.0);
    let badge_y: f32 = safe.get_y() + if compact_h { 6.0 } else { 18.0 };
    let badge_r: Rect = Rect::new(cx - badge_w * 0.5, badge_y, badge_w, 28.0);
    ctx.fill_rounded_rect(badge_r, Color::rgba(16, 22, 36, 236), 14.0);
    ctx.stroke_rect(badge_r, 1.2, Color::rgba(255, 216, 100, 204));
    draw_centered_text(
        ctx,
        badge_r,
        badge_copy,
        12.0,
        Color::rgba(255, 232, 152, 252),
    );
    let title_block_h: f32 = if compact_h { 84.0 } else { 110.0 };
    let avail_orb_span: f32 = (start_r.get_y() - badge_r.bottom() - title_block_h).max(76.0);
    let orb_rad: f32 = (avail_orb_span * 0.30).clamp(32.0, 68.0);
    let orb_y: f32 = badge_r.bottom() + avail_orb_span * 0.52;
    let pulse_kick: f32 = ((anim_time * 2.1).sin() * 0.5 + 0.5) * 0.16;
    draw_celestial_stone(
        ctx,
        StoneVisual {
            center: Point::new(cx, orb_y),
            radius: orb_rad,
            anim_time,
            kick: pulse_kick,
            in_flow: true,
            risk_pct: 0.0,
            combo: 8,
        },
    );
    let title_y: f32 = (orb_y + orb_rad * 1.46).min(start_r.get_y() - title_block_h);
    let title_font: f32 = if compact_h {
        28.0
    } else if is_mobile {
        34.0
    } else {
        42.0
    };
    draw_centered_text(
        ctx,
        Rect::new(safe.get_x(), title_y, safe.get_width(), title_font * 1.2),
        UI_TITLE_ZH,
        title_font,
        Color::rgba(255, 248, 228, 255),
    );
    draw_centered_text(
        ctx,
        Rect::new(
            safe.get_x(),
            title_y + title_font * 1.15,
            safe.get_width(),
            20.0,
        ),
        UI_TITLE_EN,
        11.8,
        Color::rgba(255, 214, 98, 232),
    );
    let sub_copy: &str = if safe.get_width() < 620.0 {
        UI_SUBTITLE_MOBILE_ZH
    } else {
        UI_SUBTITLE_ZH
    };
    draw_centered_text(
        ctx,
        Rect::new(
            safe.get_x(),
            title_y + title_font * 1.15 + 22.0,
            safe.get_width(),
            24.0,
        ),
        sub_copy,
        12.5,
        Color::rgba(196, 216, 238, 242),
    );
    draw_button(
        ctx,
        start_r,
        if is_mobile {
            UI_BTN_START_MOBILE_ZH
        } else {
            UI_BTN_START_DESKTOP_ZH
        },
        15.5,
        point_in_rect(ptr, start_r),
        true,
        true,
    );
    draw_button(
        ctx,
        help_r,
        if is_mobile {
            UI_BTN_HELP_MOBILE_ZH
        } else {
            UI_BTN_HELP_DESKTOP_ZH
        },
        13.2,
        point_in_rect(ptr, help_r),
        false,
        true,
    );
}

/// Renders the safe-area-bounded top ledger bar with Essence medallion, passive telemetry, Zeigarnik progress strip, and icon controls.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer position.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_top_bar(ctx: &mut GameRenderContext<'_>, ptr: Point, lay: &UiLayout, view: &HudView<'_>) {
    let bar: Rect = lay.get_top_bar();
    let mode: LayoutMode = lay.get_mode();
    let icons: &IconAtlas = view.get_icons();
    draw_glass_panel(ctx, bar, Color::rgba(255, 214, 96, 255), false);
    let lp: f32 = view.get_ledger_pulse();
    let anchor: Point = lay.get_ledger_anchor();
    if lp > 0.02 {
        ctx.fill_circle(
            anchor,
            22.0 + lp * 18.0,
            Color::rgba(255, 216, 88, (lp * 74.0) as u8),
        );
    }
    let gem_sz: f32 = if mode == LayoutMode::MobileLandscape {
        26.0
    } else {
        30.0
    } + lp * 3.0;
    ctx.draw_image(
        Rect::new(
            anchor.get_x() - gem_sz * 0.5,
            anchor.get_y() - gem_sz * 0.5,
            gem_sz,
            gem_sz,
        ),
        icons.icon(IconKind::Essence),
    );
    let text_x: f32 = anchor.get_x() + gem_sz * 0.5 + 8.0;
    let max_ledger_w: f32 = (lay.get_mute_btn().get_x() - text_x - 10.0).max(80.0);
    if mode == LayoutMode::MobileLandscape {
        let line: String = format!(
            "{}  (+{}/s · 顿悟{} x{:.1})",
            format_num(view.get_portfolio().get_essence()),
            format_num(view.get_passive_eps()),
            view.get_prestige().get_insight(),
            view.get_prestige().global_multiplier()
        );
        draw_fitted_text(
            ctx,
            Point::new(text_x, bar.get_y() + 12.0),
            max_ledger_w,
            &line,
            15.0,
            Color::rgba(255, 232, 134, 255),
        );
    } else {
        let bal_font: f32 = if mode == LayoutMode::MobilePortrait {
            17.5
        } else {
            20.5
        } + lp * 2.2;
        let bal_text: String = format!("存在点 {}", format_num(view.get_portfolio().get_essence()));
        draw_fitted_text(
            ctx,
            Point::new(text_x, bar.get_y() + 7.0),
            max_ledger_w,
            &bal_text,
            bal_font,
            Color::rgba(255, 232, 132, 255),
        );
        let sub_text: String = if mode == LayoutMode::MobilePortrait {
            format!(
                "+{}/s · 顿悟 {} (x{:.2})",
                format_num(view.get_passive_eps()),
                view.get_prestige().get_insight(),
                view.get_prestige().global_multiplier()
            )
        } else {
            format!(
                "+{}/s · 顿悟 {} (全局 x{:.2}) · {:.0} FPS",
                format_num(view.get_passive_eps()),
                view.get_prestige().get_insight(),
                view.get_prestige().global_multiplier(),
                view.get_fps()
            )
        };
        draw_fitted_text(
            ctx,
            Point::new(text_x, bar.get_y() + 31.0),
            max_ledger_w,
            &sub_text,
            11.2,
            Color::rgba(184, 208, 236, 240),
        );
    }
    if mode == LayoutMode::Desktop {
        let ms_w: f32 = (bar.get_width() - 620.0).clamp(210.0, 410.0);
        let ms_x: f32 = bar.get_x() + (bar.get_width() - ms_w) * 0.5 - 16.0;
        if ms_x > text_x + 190.0 && ms_x + ms_w < lay.get_mute_btn().get_x() - 12.0 {
            let ms_box: Rect = Rect::new(ms_x, bar.get_y() + 8.0, ms_w, 44.0);
            ctx.fill_rounded_rect(ms_box, Color::rgba(18, 24, 36, 236), 10.0);
            ctx.stroke_rect(ms_box, 1.1, Color::rgba(255, 214, 96, 118));
            let ms_line: String = format!(
                "{} ({:.0}%)",
                view.get_milestone_label(),
                (view.get_milestone_frac() * 100.0).clamp(0.0, 100.0)
            );
            draw_fitted_text(
                ctx,
                Point::new(ms_x + 10.0, ms_box.get_y() + 5.0),
                ms_w - 20.0,
                &ms_line,
                11.2,
                Color::rgba(248, 240, 212, 250),
            );
            let bar_bg: Rect = Rect::new(ms_x + 10.0, ms_box.get_y() + 28.0, ms_w - 20.0, 7.0);
            ctx.fill_rounded_rect(bar_bg, Color::rgba(30, 38, 54, 236), 3.5);
            let fill_w: f32 =
                (bar_bg.get_width() * view.get_milestone_frac().clamp(0.0, 1.0)).max(4.0);
            ctx.fill_rounded_rect(
                Rect::new(bar_bg.get_x(), bar_bg.get_y(), fill_w, bar_bg.get_height()),
                Color::rgba(255, 208, 78, 252),
                3.5,
            );
        }
    } else if mode == LayoutMode::MobilePortrait {
        let strip_x: f32 = bar.get_x() + 10.0;
        let strip_w: f32 = bar.get_width() - 20.0;
        let strip_y: f32 = bar.get_y() + 51.0;
        ctx.fill_rounded_rect(
            Rect::new(strip_x, strip_y, strip_w, 8.0),
            Color::rgba(26, 34, 48, 236),
            4.0,
        );
        let fill_w: f32 = (strip_w * view.get_milestone_frac().clamp(0.0, 1.0)).max(6.0);
        ctx.fill_rounded_rect(
            Rect::new(strip_x, strip_y, fill_w, 8.0),
            Color::rgba(255, 210, 82, 248),
            4.0,
        );
    }
    let sound_icon: ImageBuffer = icons.icon(if view.get_muted() {
        IconKind::SoundOff
    } else {
        IconKind::SoundOn
    });
    let is_desktop: bool = mode == LayoutMode::Desktop;
    let mute_lbl: &str = if !is_desktop {
        ""
    } else if view.get_muted() {
        UI_BTN_MUTE_OFF_ZH
    } else {
        UI_BTN_MUTE_ON_ZH
    };
    draw_icon_button(
        ctx,
        lay.get_mute_btn(),
        Some(sound_icon),
        mute_lbl,
        11.2,
        (point_in_rect(ptr, lay.get_mute_btn()), false, true),
    );
    draw_icon_button(
        ctx,
        lay.get_help_btn(),
        Some(icons.icon(IconKind::Guide)),
        if is_desktop {
            UI_BTN_HELP_DESKTOP_ZH
        } else {
            ""
        },
        11.2,
        (point_in_rect(ptr, lay.get_help_btn()), false, true),
    );
    draw_icon_button(
        ctx,
        lay.get_pause_btn(),
        Some(icons.icon(IconKind::Pause)),
        if is_desktop { UI_BTN_PAUSE_ZH } else { "" },
        11.2,
        (point_in_rect(ptr, lay.get_pause_btn()), false, true),
    );
}

/// Renders one rich economic production-factor card with procedural medallion icon, owned count, cost pill, and affordability bar.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Card bounding rectangle.
/// - `(usize, AssetKind, bool)` - `(slot_index, asset_kind, compact_mobile_card)`.
/// - `Point` - Current pointer coordinate.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_asset_card(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    meta: (usize, AssetKind, bool),
    ptr: Point,
    view: &HudView<'_>,
) {
    if rect.get_width() <= 1.0 || rect.get_height() <= 1.0 {
        return;
    }
    let (idx, kind, compact): (usize, AssetKind, bool) = meta;
    let port: &Portfolio = view.get_portfolio();
    let cost: f64 = port.asset_cost(kind);
    let owned: u32 = port.asset_count(kind);
    let afford: bool = port.get_essence() >= cost;
    let afford_ratio: f32 = if cost > 0.0 {
        (port.get_essence() / cost).clamp(0.0, 1.0) as f32
    } else {
        1.0
    };
    let hovered: bool = point_in_rect(ptr, rect);
    if afford && hovered {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() - 2.0,
                rect.get_y() - 2.0,
                rect.get_width() + 4.0,
                rect.get_height() + 4.0,
            ),
            Color::rgba(96, 238, 162, 42),
            12.0,
        );
    }
    let bg: Color = if afford {
        if hovered {
            Color::rgba(34, 54, 68, 246)
        } else {
            Color::rgba(21, 34, 47, 238)
        }
    } else {
        Color::rgba(16, 20, 30, 212)
    };
    let border: Color = if afford {
        Color::rgba(102, 240, 166, if hovered { 250 } else { 188 })
    } else {
        Color::rgba(128, 156, 194, 52)
    };
    ctx.fill_rounded_rect(rect, bg, 10.0);
    ctx.fill_rounded_rect(
        Rect::new(
            rect.get_x() + 4.0,
            rect.bottom() - 4.5,
            (rect.get_width() - 8.0) * afford_ratio,
            3.0,
        ),
        if afford {
            Color::rgba(106, 244, 170, 238)
        } else {
            Color::rgba(255, 200, 84, 156)
        },
        1.5,
    );
    ctx.stroke_rect(rect, if afford && hovered { 1.6 } else { 1.1 }, border);
    let icon_sz: f32 = if compact {
        (rect.get_height() * 0.44).clamp(20.0, 28.0)
    } else {
        34.0
    };
    ctx.draw_image(
        Rect::new(rect.get_x() + 8.0, rect.get_y() + 7.0, icon_sz, icon_sz),
        view.get_icons().icon(IconKind::for_asset(kind)),
    );
    let text_x: f32 = rect.get_x() + icon_sz + 14.0;
    let cost_lbl: String = if compact {
        format_num(cost)
    } else {
        format!("花费 {}", format_num(cost))
    };
    let cost_font: f32 = if compact { 11.2 } else { 11.8 };
    let cost_w: f32 = estimate_text_w(&cost_lbl, cost_font);
    ctx.draw_text(
        Point::new(
            (rect.right() - cost_w - 8.0).max(text_x + 36.0),
            rect.get_y() + 8.0,
        ),
        cost_lbl,
        cost_font,
        if afford {
            Color::rgba(116, 246, 172, 252)
        } else {
            Color::rgba(242, 130, 130, 218)
        },
    );
    let title_str: String = if compact {
        format!("{} ×{}", kind.name_zh(), owned)
    } else {
        format!("[{}] {} ×{}", idx + 1, kind.name_zh(), owned)
    };
    let title_max_w: f32 = (rect.right() - text_x - cost_w - 14.0).max(42.0);
    draw_fitted_text(
        ctx,
        Point::new(text_x, rect.get_y() + 7.0),
        title_max_w,
        &title_str,
        if compact { 12.0 } else { 13.0 },
        if afford {
            Color::rgba(248, 252, 255, 255)
        } else {
            Color::rgba(182, 196, 216, 222)
        },
    );
    if rect.get_height() >= 46.0 {
        let desc_y: f32 = if compact {
            rect.bottom() - 21.0
        } else {
            rect.get_y() + 33.0
        };
        let desc_x: f32 = if compact { rect.get_x() + 8.0 } else { text_x };
        draw_fitted_text(
            ctx,
            Point::new(desc_x, desc_y),
            rect.right() - desc_x - 8.0,
            kind.desc_zh(),
            if compact { 10.2 } else { 11.0 },
            Color::rgba(166, 194, 222, 232),
        );
    }
}

/// Renders one philosophical school card with classical emblem icon and active school aura.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - School card rectangle.
/// - `School` - Philosophical school represented by this card.
/// - `Point` - Current pointer coordinate.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_school_card(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    school: School,
    ptr: Point,
    view: &HudView<'_>,
) {
    if rect.get_width() <= 1.0 || rect.get_height() <= 1.0 {
        return;
    }
    let is_active: bool = school == view.get_prestige().get_school();
    let hovered: bool = point_in_rect(ptr, rect);
    let sc_col: Color = school.color();
    if is_active {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() - 2.0,
                rect.get_y() - 2.0,
                rect.get_width() + 4.0,
                rect.get_height() + 4.0,
            ),
            Color::rgba(sc_col.get_red(), sc_col.get_green(), sc_col.get_blue(), 46),
            10.0,
        );
    }
    let bg: Color = if is_active {
        Color::rgba(36, 48, 70, 246)
    } else if hovered {
        Color::rgba(28, 36, 54, 236)
    } else {
        Color::rgba(19, 24, 36, 222)
    };
    ctx.fill_rounded_rect(rect, bg, 9.0);
    ctx.stroke_rect(
        rect,
        if is_active { 1.7 } else { 1.0 },
        if is_active {
            sc_col
        } else {
            Color::rgba(255, 255, 255, 48)
        },
    );
    let isz: f32 = (rect.get_height() * 0.56).clamp(18.0, 24.0);
    ctx.draw_image(
        Rect::new(
            rect.get_x() + 8.0,
            rect.get_y() + (rect.get_height() - isz) * 0.5,
            isz,
            isz,
        ),
        view.get_icons().icon(IconKind::for_school(school)),
    );
    let label_rect: Rect = Rect::new(
        rect.get_x() + isz + 10.0,
        rect.get_y(),
        (rect.get_width() - isz - 14.0).max(32.0),
        rect.get_height(),
    );
    draw_centered_text(
        ctx,
        label_rect,
        school.name_zh(),
        12.2,
        if is_active {
            sc_col
        } else {
            Color::rgba(226, 236, 248, 238)
        },
    );
}

/// Renders the desktop left panel containing economic assets, philosophical schools, and Eternal Recurrence ascension.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer position.
/// - `&UiLayout` - Precomputed HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_left_panel(
    ctx: &mut GameRenderContext<'_>,
    ptr: Point,
    lay: &UiLayout,
    view: &HudView<'_>,
) {
    let panel: Rect = lay.get_left_panel();
    let active_school: School = view.get_prestige().get_school();
    draw_glass_panel(ctx, panel, active_school.color(), false);
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 13.0),
        panel.get_width() - 28.0,
        UI_LEFT_HEADER_ZH,
        13.2,
        Color::rgba(255, 228, 134, 252),
    );
    let assets: [AssetKind; 4] = AssetKind::all();
    for (idx, rect) in lay.get_asset_btns().iter().enumerate() {
        draw_asset_card(ctx, *rect, (idx, assets[idx], false), ptr, view);
    }
    let school_hdr_y: f32 = lay.get_school_btns()[0].get_y() - 23.0;
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, school_hdr_y),
        panel.get_width() - 28.0,
        UI_SCHOOL_HEADER_ZH,
        12.8,
        Color::rgba(168, 218, 255, 250),
    );
    let schools: [School; 4] = School::all();
    for (idx, rect) in lay.get_school_btns().iter().enumerate() {
        draw_school_card(ctx, *rect, schools[idx], ptr, view);
    }
    let desc_y: f32 = lay.get_school_btns()[3].bottom() + 8.0;
    if desc_y + 18.0 < lay.get_ascend_btn().get_y() {
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + 14.0, desc_y),
            panel.get_width() - 28.0,
            active_school.desc_zh(),
            11.2,
            active_school.color(),
        );
    }
    let pending: u64 = view
        .get_prestige()
        .pending_insight(view.get_portfolio().get_run_essence());
    let ascend_lbl: String = if pending > 0 {
        format!("永恒轮回 [A] · 飞升 +{} 顿悟", pending)
    } else {
        format!("永恒轮回 (本轮需 {})", format_num(ASCEND_THRESHOLD))
    };
    draw_button(
        ctx,
        lay.get_ascend_btn(),
        &ascend_lbl,
        12.8,
        point_in_rect(ptr, lay.get_ascend_btn()),
        pending > 0,
        pending > 0,
    );
}

/// Renders the central Fate Crystal arena across desktop, mobile portrait, and mobile landscape modes.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer position.
/// - `(f32, f32)` - Active screen-shake offset.
/// - `&UiLayout` - Precomputed HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_center_panel(
    ctx: &mut GameRenderContext<'_>,
    ptr: Point,
    shake: (f32, f32),
    lay: &UiLayout,
    view: &HudView<'_>,
) {
    let panel: Rect = lay.get_center_panel();
    let is_mobile: bool = lay.get_mode() != LayoutMode::Desktop;
    let flow: &FlowEngine = view.get_flow();
    let school: School = view.get_prestige().get_school();
    let in_flow: bool = flow.get_in_flow();
    let risk_pct: f64 = flow.collapse_risk(school) * 100.0;
    let accent: Color = if risk_pct > 7.5 {
        Color::rgba(255, 96, 76, 255)
    } else if in_flow {
        Color::rgba(255, 214, 86, 255)
    } else {
        Color::rgba(116, 192, 255, 255)
    };
    draw_glass_panel(ctx, panel, accent, in_flow || risk_pct > 7.5);
    let pad_x: f32 = if is_mobile { 12.0 } else { 18.0 };
    let bar_w: f32 = (panel.get_width() - pad_x * 2.0).max(120.0);
    let pill_w: f32 = if is_mobile { 122.0 } else { 152.0 };
    let flow_pill: Rect = Rect::new(
        panel.right() - pill_w - pad_x,
        panel.get_y() + 8.0,
        pill_w,
        22.0,
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + pad_x, panel.get_y() + 10.0),
        (flow_pill.get_x() - panel.get_x() - pad_x - 8.0).max(80.0),
        if is_mobile {
            UI_CENTER_HEADER_MOBILE_ZH
        } else {
            UI_CENTER_HEADER_ZH
        },
        if is_mobile { 12.2 } else { 13.2 },
        Color::rgba(255, 228, 134, 252),
    );
    ctx.fill_rounded_rect(
        flow_pill,
        if in_flow {
            Color::rgba(236, 180, 46, 245)
        } else {
            Color::rgba(24, 30, 44, 228)
        },
        11.0,
    );
    ctx.stroke_rect(
        flow_pill,
        1.1,
        if in_flow {
            Color::rgba(255, 246, 190, 250)
        } else {
            Color::rgba(130, 168, 218, 74)
        },
    );
    draw_centered_text(
        ctx,
        flow_pill,
        if in_flow {
            UI_FLOW_ACTIVE_ZH
        } else {
            UI_FLOW_IDLE_ZH
        },
        10.5,
        if in_flow {
            Color::rgba(14, 16, 24, 255)
        } else {
            Color::rgba(186, 206, 232, 234)
        },
    );
    let alt: f32 = flow.get_altitude();
    let mult: f64 = flow.altitude_multiplier(school);
    let bar_y: f32 = panel.get_y() + if is_mobile { 34.0 } else { 44.0 };
    let alt_lbl: String = format!(
        "海拔 {:.0}% · 倍率 x{:.1} · 熵崩 {:.1}%",
        alt, mult, risk_pct
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + pad_x, bar_y),
        bar_w,
        &alt_lbl,
        if is_mobile { 11.2 } else { 12.2 },
        if risk_pct > 6.0 {
            Color::rgba(255, 132, 106, 255)
        } else {
            Color::rgba(228, 240, 252, 248)
        },
    );
    let track_h: f32 = if is_mobile { 9.0 } else { 12.0 };
    let track: Rect = Rect::new(
        panel.get_x() + pad_x,
        bar_y + if is_mobile { 17.0 } else { 20.0 },
        bar_w,
        track_h,
    );
    ctx.fill_rounded_rect(track, Color::rgba(24, 30, 44, 240), track_h * 0.5);
    ctx.fill_rounded_rect(
        Rect::new(
            track.get_x() + track.get_width() * 0.5,
            track.get_y(),
            track.get_width() * 0.5,
            track_h,
        ),
        Color::rgba(240, 72, 62, 36),
        track_h * 0.5,
    );
    for tick_pct in [0.25_f32, 0.50, 0.75] {
        let tx: f32 = track.get_x() + track.get_width() * tick_pct;
        ctx.draw_line(
            Point::new(tx, track.get_y()),
            Point::new(tx, track.bottom()),
            1.1,
            Color::rgba(255, 255, 255, 78),
        );
    }
    let fill_col: Color = if alt >= 75.0 {
        Color::rgba(255, 96, 72, 252)
    } else if alt >= 50.0 {
        Color::rgba(255, 196, 64, 252)
    } else {
        Color::rgba(86, 234, 168, 250)
    };
    let fill_w: f32 = (track.get_width() * (alt / 100.0).clamp(0.0, 1.0)).max(5.0);
    ctx.fill_rounded_rect(
        Rect::new(track.get_x(), track.get_y(), fill_w, track_h),
        fill_col,
        track_h * 0.5,
    );
    let oc: Point = lay.get_orb_center();
    let cx: f32 = oc.get_x() + shake.0;
    let cy: f32 = oc.get_y() + shake.1;
    let base_r: f32 = lay.get_orb_radius();
    let pulse: f32 =
        flow.get_stone_pulse() * (base_r * 0.12) + (view.get_anim_time() * 3.1).sin() * 2.2;
    draw_celestial_stone(
        ctx,
        StoneVisual {
            center: Point::new(cx, cy),
            radius: base_r + pulse,
            anim_time: view.get_anim_time(),
            kick: view.get_impact_kick(),
            in_flow,
            risk_pct,
            combo: flow.get_combo(),
        },
    );
    let pot_val: f64 = flow.get_pending_pot() * mult;
    let plate_w: f32 = if is_mobile { 148.0 } else { 176.0 };
    let plate_h: f32 = if is_mobile { 40.0 } else { 50.0 };
    let pot_plate: Rect = Rect::new(cx - plate_w * 0.5, cy - plate_h * 0.5, plate_w, plate_h);
    ctx.fill_rounded_rect(pot_plate, Color::rgba(10, 14, 24, 198), 11.0);
    ctx.stroke_rect(pot_plate, 1.1, Color::rgba(255, 238, 176, 168));
    let pot_str: String = format!("待结算 {}", format_num(pot_val));
    draw_centered_text(
        ctx,
        Rect::new(
            pot_plate.get_x(),
            pot_plate.get_y() + 2.0,
            plate_w,
            plate_h * 0.54,
        ),
        &pot_str,
        if is_mobile { 13.8 } else { 16.8 },
        Color::rgba(255, 238, 164, 255),
    );
    draw_centered_text(
        ctx,
        Rect::new(
            pot_plate.get_x(),
            pot_plate.get_y() + plate_h * 0.52,
            plate_w,
            plate_h * 0.44,
        ),
        if is_mobile {
            UI_ORB_HINT_MOBILE_ZH
        } else {
            UI_ORB_HINT_DESKTOP_ZH
        },
        if is_mobile { 9.8 } else { 10.8 },
        Color::rgba(198, 220, 246, 238),
    );
    let can_cashout: bool = flow.get_pending_pot() > 0.01;
    let cash_base: &str = if is_mobile {
        UI_BTN_CASHOUT_MOBILE_ZH
    } else {
        UI_BTN_CASHOUT_DESKTOP_ZH
    };
    let cash_lbl: String = if can_cashout {
        format!("{cash_base} (+{})", format_num(pot_val))
    } else {
        cash_base.to_string()
    };
    draw_button(
        ctx,
        lay.get_cashout_btn(),
        &cash_lbl,
        if is_mobile { 13.2 } else { 13.8 },
        point_in_rect(ptr, lay.get_cashout_btn()),
        can_cashout,
        can_cashout,
    );
    if is_mobile {
        let mom_track: Rect = Rect::new(panel.get_x() + pad_x, panel.bottom() - 10.0, bar_w, 5.0);
        ctx.fill_rounded_rect(mom_track, Color::rgba(24, 30, 44, 236), 2.5);
        let mom_w: f32 = (mom_track.get_width() * flow.get_momentum().clamp(0.0, 1.0)).max(3.0);
        ctx.fill_rounded_rect(
            Rect::new(mom_track.get_x(), mom_track.get_y(), mom_w, 5.0),
            if in_flow {
                Color::rgba(255, 216, 82, 252)
            } else {
                Color::rgba(96, 196, 255, 245)
            },
            2.5,
        );
    } else {
        let mom_y: f32 = panel.bottom() - 54.0;
        let mom_lbl: String = format!(
            "心流动量 {:.0}% · 连击 {}x · 节奏 {:.1} CPS · 登顶 {} 次",
            flow.get_momentum() * 100.0,
            flow.get_combo(),
            flow.get_cps_ema(),
            flow.get_total_summits()
        );
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + pad_x, mom_y),
            bar_w,
            &mom_lbl,
            11.4,
            Color::rgba(198, 218, 242, 242),
        );
        let mom_track: Rect = Rect::new(panel.get_x() + pad_x, mom_y + 20.0, bar_w, 9.0);
        ctx.fill_rounded_rect(mom_track, Color::rgba(24, 30, 44, 238), 4.5);
        let mom_w: f32 = (mom_track.get_width() * flow.get_momentum().clamp(0.0, 1.0)).max(3.0);
        ctx.fill_rounded_rect(
            Rect::new(mom_track.get_x(), mom_track.get_y(), mom_w, 9.0),
            if in_flow {
                Color::rgba(255, 216, 82, 252)
            } else {
                Color::rgba(96, 196, 255, 245)
            },
            4.5,
        );
    }
}

/// Renders the multi-band gradient Essence Index chart with `MAX`/`MIN` price callouts, average cost line, and pulsing live beacon.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Chart bounding rectangle.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_market_chart(ctx: &mut GameRenderContext<'_>, chart: Rect, view: &HudView<'_>) {
    if chart.get_width() <= 20.0 || chart.get_height() <= 24.0 {
        return;
    }
    let market: &MarketEngine = view.get_market();
    let port: &Portfolio = view.get_portfolio();
    let phase_col: Color = market.get_phase().color();
    let cx: f32 = chart.get_x().round();
    let cy: f32 = chart.get_y().round();
    let cw_box: f32 = chart.get_width().round();
    let ch_box: f32 = chart.get_height().round();
    let snapped: Rect = Rect::new(cx, cy, cw_box, ch_box);
    ctx.fill_rounded_rect(snapped, Color::rgba(6, 9, 16, 250), 10.0);
    ctx.stroke_rect(snapped, 1.0, Color::rgba(132, 186, 248, 86));
    for g_idx in 1..4 {
        let gy: f32 = (cy + ch_box * (g_idx as f32 / 4.0)).round() + 0.5;
        ctx.draw_line(
            Point::new(cx + 8.0, gy),
            Point::new(cx + cw_box - 8.0, gy),
            1.0,
            Color::rgba(164, 206, 255, 26),
        );
    }
    let hist: &Vec<f64> = market.get_history();
    if hist.len() < 2 {
        return;
    }
    let mut lo: f64 = f64::MAX;
    let mut hi: f64 = f64::MIN;
    for &val in hist {
        if val < lo {
            lo = val;
        }
        if val > hi {
            hi = val;
        }
    }
    let span: f64 = (hi - lo).max(16.0);
    let pad_x: f32 = 10.0;
    let pad_y: f32 = 16.0;
    let cw: f32 = (cw_box - pad_x * 2.0).max(10.0);
    let ch: f32 = (ch_box - pad_y * 2.0).max(10.0);
    let base_y: f32 = (cy + pad_y + ch).round();
    let fill_upper: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        42,
    );
    let fill_lower: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        14,
    );
    let glow_line: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        52,
    );
    let crest_col: Color = Color::rgba(
        phase_col.get_red().saturating_add(48),
        phase_col.get_green().saturating_add(48),
        phase_col.get_blue().saturating_add(48),
        255,
    );
    let mut last_pt: Point = Point::new((cx + pad_x).round() + 0.5, base_y);
    for idx in 1..hist.len() {
        let x0: f32 =
            (cx + pad_x + cw * ((idx - 1) as f32 / (hist.len() - 1) as f32)).round() + 0.5;
        let x1: f32 = (cx + pad_x + cw * (idx as f32 / (hist.len() - 1) as f32)).round() + 0.5;
        let y0: f32 =
            (cy + pad_y + ch * (1.0 - ((hist[idx - 1] - lo) / span).clamp(0.0, 1.0) as f32))
                .round()
                + 0.5;
        let y1: f32 = (cy + pad_y + ch * (1.0 - ((hist[idx] - lo) / span).clamp(0.0, 1.0) as f32))
            .round()
            + 0.5;
        let mid_y0: f32 = ((y0 + base_y) * 0.5).round();
        let mid_y1: f32 = ((y1 + base_y) * 0.5).round();
        ctx.fill_triangle(
            Point::new(x0, mid_y0),
            Point::new(x0, y0),
            Point::new(x1, y1),
            fill_upper,
        );
        ctx.fill_triangle(
            Point::new(x0, mid_y0),
            Point::new(x1, y1),
            Point::new(x1, mid_y1),
            fill_upper,
        );
        ctx.fill_triangle(
            Point::new(x0, base_y),
            Point::new(x0, mid_y0),
            Point::new(x1, mid_y1),
            fill_lower,
        );
        ctx.fill_triangle(
            Point::new(x0, base_y),
            Point::new(x1, mid_y1),
            Point::new(x1, base_y),
            fill_lower,
        );
        ctx.draw_line(Point::new(x0, y0), Point::new(x1, y1), 2.8, glow_line);
        ctx.draw_line(Point::new(x0, y0), Point::new(x1, y1), 1.8, phase_col);
        ctx.draw_line(
            Point::new(x0, y0 - 0.5),
            Point::new(x1, y1 - 0.5),
            0.9,
            crest_col,
        );
        last_pt = Point::new(x1, y1);
    }
    if port.get_shards() > 1e-4 {
        let avg_t: f32 = ((port.get_shard_avg_cost() - lo) / span).clamp(0.0, 1.0) as f32;
        let avg_y: f32 = (cy + pad_y + ch * (1.0 - avg_t)).round() + 0.5;
        ctx.draw_line(
            Point::new(cx + pad_x, avg_y),
            Point::new(cx + pad_x + cw, avg_y),
            1.0,
            Color::rgba(255, 224, 108, 220),
        );
    }
    ctx.draw_text(
        Point::new(cx + 8.0, cy + 3.0),
        format!("HIGH {:.0}", hi),
        9.5,
        Color::rgba(186, 212, 240, 215),
    );
    ctx.draw_text(
        Point::new(cx + 8.0, cy + ch_box - 14.0),
        format!("LOW {:.0}", lo),
        9.5,
        Color::rgba(186, 212, 240, 215),
    );
    let beacon_r: f32 = 5.5 + (view.get_anim_time() * 4.5).sin().abs() * 3.0;
    ctx.fill_circle(
        last_pt,
        beacon_r,
        Color::rgba(
            phase_col.get_red(),
            phase_col.get_green(),
            phase_col.get_blue(),
            68,
        ),
    );
    ctx.fill_circle(last_pt, 3.6, phase_col);
    ctx.fill_circle(last_pt, 1.8, Color::rgba(255, 255, 250, 255));
}

/// Collects active temporary philosophical buff descriptions for display.
///
/// # Arguments
///
/// - `&PrestigeState` - Live philosophy and prestige state.
///
/// # Returns
///
/// - `Vec<String>` - Active buff strings with remaining durations.
fn active_buff_lines(pres: &PrestigeState) -> Vec<String> {
    let mut buffs: Vec<String> = Vec::new();
    if pres.get_buff_flow_secs() > 0.1 {
        buffs.push(format!("黄金心流态 {:.0}s", pres.get_buff_flow_secs()));
    }
    if pres.get_buff_frenzy_secs() > 0.1 {
        buffs.push(format!(
            "伊壁鸠鲁 3x 狂潮 {:.0}s",
            pres.get_buff_frenzy_secs()
        ));
    }
    if pres.get_buff_zen_secs() > 0.1 {
        buffs.push(format!(
            "无为逍遥 3.5x 被动 {:.0}s",
            pres.get_buff_zen_secs()
        ));
    }
    if pres.get_buff_active_secs() > 0.1 {
        buffs.push(format!(
            "有为精进 2.5x 点击 {:.0}s",
            pres.get_buff_active_secs()
        ));
    }
    if pres.get_buff_market_lock_secs() > 0.1 {
        buffs.push(format!(
            "斯多葛护盾 {:.0}s",
            pres.get_buff_market_lock_secs()
        ));
    }
    if pres.get_buff_chaos_secs() > 0.1 {
        buffs.push(format!("混沌翻倍波动 {:.0}s", pres.get_buff_chaos_secs()));
    }
    buffs
}

/// Renders the desktop right panel with Essence Index chart, arbitrage trading buttons, and philosophical buffs.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer position.
/// - `&UiLayout` - Precomputed HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_right_panel(
    ctx: &mut GameRenderContext<'_>,
    ptr: Point,
    lay: &UiLayout,
    view: &HudView<'_>,
) {
    let panel: Rect = lay.get_right_panel();
    let market: &MarketEngine = view.get_market();
    let port: &Portfolio = view.get_portfolio();
    let phase: MarketPhase = market.get_phase();
    let phase_col: Color = phase.color();
    draw_glass_panel(ctx, panel, phase_col, phase == MarketPhase::Bubble);
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 13.0),
        panel.get_width() - 96.0,
        UI_RIGHT_HEADER_ZH,
        13.2,
        Color::rgba(154, 222, 255, 252),
    );
    let phase_pill: Rect = Rect::new(panel.right() - 78.0, panel.get_y() + 10.0, 64.0, 24.0);
    ctx.fill_rounded_rect(phase_pill, Color::rgba(22, 28, 42, 238), 12.0);
    ctx.stroke_rect(phase_pill, 1.4, phase_col);
    draw_centered_text(ctx, phase_pill, phase.name_zh(), 11.5, phase_col);
    let price_line: String = format!("当前指数 {:.1}", market.get_price());
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 42.0),
        panel.get_width() - 28.0,
        &price_line,
        20.0,
        phase_col,
    );
    let chart_h: f32 = (lay.get_buy_shard_btn().get_y() - (panel.get_y() + 74.0) - 58.0).max(96.0);
    let chart: Rect = Rect::new(
        panel.get_x() + 14.0,
        panel.get_y() + 74.0,
        panel.get_width() - 28.0,
        chart_h,
    );
    draw_market_chart(ctx, chart, view);
    let shards: f64 = port.get_shards();
    let pnl_pct: f64 = if shards > 1e-4 && port.get_shard_avg_cost() > 1.0 {
        ((market.get_price() - port.get_shard_avg_cost()) / port.get_shard_avg_cost()) * 100.0
    } else {
        0.0
    };
    let pos_line: String = format!("持仓筹码 {:.2} · 浮盈 {:+.1}%", shards, pnl_pct);
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, chart.bottom() + 8.0),
        panel.get_width() - 28.0,
        &pos_line,
        12.2,
        if pnl_pct >= 0.0 {
            Color::rgba(116, 244, 172, 250)
        } else {
            Color::rgba(252, 120, 120, 250)
        },
    );
    let arb_line: String = format!(
        "累计套利净利润 {}",
        format_num(port.get_total_arbitrage_profit())
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, chart.bottom() + 30.0),
        panel.get_width() - 28.0,
        &arb_line,
        11.2,
        Color::rgba(186, 206, 230, 232),
    );
    let can_buy: bool = port.get_essence() >= 20.0;
    let can_sell: bool = shards > 1e-4;
    draw_button(
        ctx,
        lay.get_buy_shard_btn(),
        UI_BTN_BUY_SHARD_DESKTOP_ZH,
        12.2,
        point_in_rect(ptr, lay.get_buy_shard_btn()),
        false,
        can_buy,
    );
    draw_button(
        ctx,
        lay.get_sell_shard_btn(),
        UI_BTN_SELL_SHARD_DESKTOP_ZH,
        12.2,
        point_in_rect(ptr, lay.get_sell_shard_btn()),
        can_sell && pnl_pct > 0.0,
        can_sell,
    );
    let buff_y: f32 = lay.get_buy_shard_btn().bottom() + 16.0;
    if buff_y + 36.0 < panel.bottom() {
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + 14.0, buff_y),
            panel.get_width() - 28.0,
            UI_BUFF_HEADER_ZH,
            12.8,
            Color::rgba(255, 228, 136, 248),
        );
        let buffs: Vec<String> = active_buff_lines(view.get_prestige());
        if buffs.is_empty() {
            draw_fitted_text(
                ctx,
                Point::new(panel.get_x() + 14.0, buff_y + 24.0),
                panel.get_width() - 28.0,
                UI_NO_BUFF_ZH,
                11.2,
                Color::rgba(154, 174, 198, 215),
            );
        } else {
            for (idx, line) in buffs.iter().enumerate() {
                let row_y: f32 = buff_y + 22.0 + idx as f32 * 28.0;
                if row_y + 24.0 > panel.bottom() - 6.0 {
                    break;
                }
                let br: Rect =
                    Rect::new(panel.get_x() + 14.0, row_y, panel.get_width() - 28.0, 24.0);
                ctx.fill_rounded_rect(br, Color::rgba(30, 42, 62, 232), 7.0);
                ctx.stroke_rect(br, 1.1, Color::rgba(255, 218, 98, 165));
                draw_fitted_text(
                    ctx,
                    Point::new(br.get_x() + 10.0, br.get_y() + 4.0),
                    br.get_width() - 20.0,
                    line,
                    11.2,
                    Color::rgba(255, 240, 182, 252),
                );
            }
        }
    }
}

/// Renders the active mobile drawer (`Assets`, `Market`, or `Philosophy`) for `MobilePortrait` and `MobileLandscape`.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer coordinate.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_mobile_drawer(
    ctx: &mut GameRenderContext<'_>,
    ptr: Point,
    lay: &UiLayout,
    view: &HudView<'_>,
) {
    let drawer: Rect = lay.get_left_panel();
    let tab: MobileTab = view.get_mobile_tab();
    let active_school: School = view.get_prestige().get_school();
    let market: &MarketEngine = view.get_market();
    let port: &Portfolio = view.get_portfolio();
    let accent: Color = match tab {
        MobileTab::Assets => Color::rgba(104, 240, 168, 255),
        MobileTab::Market => market.get_phase().color(),
        MobileTab::Philosophy => active_school.color(),
    };
    draw_glass_panel(ctx, drawer, accent, false);
    match tab {
        MobileTab::Assets => {
            draw_fitted_text(
                ctx,
                Point::new(drawer.get_x() + 12.0, drawer.get_y() + 10.0),
                drawer.get_width() - 24.0,
                UI_LEFT_HEADER_ZH,
                12.2,
                Color::rgba(255, 228, 134, 252),
            );
            let assets: [AssetKind; 4] = AssetKind::all();
            for (idx, rect) in lay.get_asset_btns().iter().enumerate() {
                draw_asset_card(ctx, *rect, (idx, assets[idx], true), ptr, view);
            }
        }
        MobileTab::Market => {
            let phase: MarketPhase = market.get_phase();
            let phase_col: Color = phase.color();
            let shards: f64 = port.get_shards();
            let pnl_pct: f64 = if shards > 1e-4 && port.get_shard_avg_cost() > 1.0 {
                ((market.get_price() - port.get_shard_avg_cost()) / port.get_shard_avg_cost())
                    * 100.0
            } else {
                0.0
            };
            let hdr: String = format!(
                "指数 {:.1} ({}) · 筹码 {:.2} ({:+.1}%)",
                market.get_price(),
                phase.name_zh(),
                shards,
                pnl_pct
            );
            draw_fitted_text(
                ctx,
                Point::new(drawer.get_x() + 12.0, drawer.get_y() + 9.0),
                drawer.get_width() - 24.0,
                &hdr,
                12.4,
                phase_col,
            );
            let chart_top: f32 = drawer.get_y() + 32.0;
            let chart_h: f32 = (lay.get_buy_shard_btn().get_y() - chart_top - 8.0).max(48.0);
            let chart: Rect = Rect::new(
                drawer.get_x() + 10.0,
                chart_top,
                drawer.get_width() - 20.0,
                chart_h,
            );
            draw_market_chart(ctx, chart, view);
            let can_buy: bool = port.get_essence() >= 20.0;
            let can_sell: bool = shards > 1e-4;
            draw_button(
                ctx,
                lay.get_buy_shard_btn(),
                UI_BTN_BUY_SHARD_MOBILE_ZH,
                12.8,
                point_in_rect(ptr, lay.get_buy_shard_btn()),
                false,
                can_buy,
            );
            draw_button(
                ctx,
                lay.get_sell_shard_btn(),
                UI_BTN_SELL_SHARD_MOBILE_ZH,
                12.8,
                point_in_rect(ptr, lay.get_sell_shard_btn()),
                can_sell && pnl_pct > 0.0,
                can_sell,
            );
        }
        MobileTab::Philosophy => {
            draw_fitted_text(
                ctx,
                Point::new(drawer.get_x() + 12.0, drawer.get_y() + 10.0),
                drawer.get_width() - 24.0,
                UI_SCHOOL_HEADER_ZH,
                12.2,
                Color::rgba(168, 218, 255, 252),
            );
            let schools: [School; 4] = School::all();
            for (idx, rect) in lay.get_school_btns().iter().enumerate() {
                draw_school_card(ctx, *rect, schools[idx], ptr, view);
            }
            let desc_y: f32 = lay.get_school_btns()[3].bottom() + 5.0;
            if desc_y + 14.0 < lay.get_ascend_btn().get_y() {
                draw_fitted_text(
                    ctx,
                    Point::new(drawer.get_x() + 12.0, desc_y),
                    drawer.get_width() - 24.0,
                    active_school.desc_zh(),
                    10.8,
                    active_school.color(),
                );
            }
            let pending: u64 = view.get_prestige().pending_insight(port.get_run_essence());
            let ascend_lbl: String = if pending > 0 {
                format!("永恒轮回 · 飞升 +{} 顿悟", pending)
            } else {
                format!("永恒轮回 (需产出 {})", format_num(ASCEND_THRESHOLD))
            };
            draw_button(
                ctx,
                lay.get_ascend_btn(),
                &ascend_lbl,
                12.5,
                point_in_rect(ptr, lay.get_ascend_btn()),
                pending > 0,
                pending > 0,
            );
        }
    }
}

/// Renders the segmented three-tab dock (`要素飞轮`, `行情套利`, `哲学轮回`) on mobile portrait and landscape layouts.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer coordinate.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_mobile_tab_dock(
    ctx: &mut GameRenderContext<'_>,
    ptr: Point,
    lay: &UiLayout,
    view: &HudView<'_>,
) {
    let nav: Rect = lay.get_bottom_nav();
    if nav.get_width() <= 1.0 || nav.get_height() <= 1.0 {
        return;
    }
    draw_glass_panel(ctx, nav, Color::rgba(255, 214, 96, 255), false);
    let active: MobileTab = view.get_mobile_tab();
    let tabs: [MobileTab; 3] = MobileTab::all();
    for (idx, rect) in lay.get_mobile_tab_btns().iter().enumerate() {
        let tab: MobileTab = tabs[idx];
        let selected: bool = tab == active;
        let hovered: bool = point_in_rect(ptr, *rect);
        draw_icon_button(
            ctx,
            *rect,
            Some(view.get_icons().icon(tab.icon())),
            tab.label_zh(),
            11.8,
            (hovered, selected, true),
        );
    }
}

/// Renders the safe-area-bounded philosophical dilemma modal with horizontally or vertically arranged choices.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer position.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `DilemmaKind` - Active dilemma variant.
/// - `f32` - Elapsed animation clock in seconds.
fn draw_dilemma_modal(
    ctx: &mut GameRenderContext<'_>,
    ptr: Point,
    lay: &UiLayout,
    dilemma: DilemmaKind,
    anim_time: f32,
) {
    let card: Rect = lay.get_dilemma_card();
    let is_mobile: bool = lay.get_mode() != LayoutMode::Desktop;
    let (title, desc, opt_a, opt_b): (&str, &str, &str, &str) = dilemma.copy_zh();
    let clean_title: String = clean_mobile_label(title, is_mobile);
    let clean_a: String = clean_mobile_label(opt_a, is_mobile);
    let clean_b: String = clean_mobile_label(opt_b, is_mobile);
    let halo_a: u8 = (40.0 + (anim_time * 3.8).sin().abs() * 44.0) as u8;
    ctx.fill_rounded_rect(
        Rect::new(
            card.get_x() - 5.0,
            card.get_y() - 5.0,
            card.get_width() + 10.0,
            card.get_height() + 10.0,
        ),
        Color::rgba(255, 206, 76, halo_a),
        18.0,
    );
    draw_glass_panel(ctx, card, Color::rgba(255, 216, 92, 255), true);
    draw_fitted_text(
        ctx,
        Point::new(card.get_x() + 14.0, card.get_y() + 12.0),
        card.get_width() - 28.0,
        &clean_title,
        if is_mobile { 14.2 } else { 15.8 },
        Color::rgba(255, 232, 140, 255),
    );
    draw_fitted_text(
        ctx,
        Point::new(card.get_x() + 14.0, card.get_y() + 38.0),
        card.get_width() - 28.0,
        desc,
        if is_mobile { 11.4 } else { 12.4 },
        Color::rgba(224, 236, 250, 248),
    );
    let btn_a: Rect = lay.get_dilemma_a_btn();
    let btn_b: Rect = lay.get_dilemma_b_btn();
    draw_button(
        ctx,
        btn_a,
        &clean_a,
        11.8,
        point_in_rect(ptr, btn_a),
        point_in_rect(ptr, btn_a) || is_mobile,
        true,
    );
    draw_button(
        ctx,
        btn_b,
        &clean_b,
        11.8,
        point_in_rect(ptr, btn_b),
        point_in_rect(ptr, btn_b),
        true,
    );
}

/// Renders the safe-area-bounded glassmorphic pause overlay.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `Rect` - Safe-area content rectangle.
/// - `bool` - Whether mobile touch labels are active.
/// - `Point` - Current pointer position.
fn draw_pause_overlay(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    safe: Rect,
    is_mobile: bool,
    ptr: Point,
) {
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(4, 6, 12, 182));
    let (card, b0, b1, b2): (Rect, Rect, Rect, Rect) = pause_modal_rects(safe);
    draw_glass_panel(ctx, card, Color::rgba(255, 214, 96, 255), true);
    draw_centered_text(
        ctx,
        Rect::new(card.get_x(), card.get_y() + 18.0, card.get_width(), 34.0),
        UI_PAUSE_TITLE_ZH,
        21.0,
        Color::rgba(255, 234, 154, 255),
    );
    draw_button(
        ctx,
        b0,
        if is_mobile {
            UI_BTN_RESUME_MOBILE_ZH
        } else {
            UI_BTN_RESUME_DESKTOP_ZH
        },
        14.0,
        point_in_rect(ptr, b0),
        true,
        true,
    );
    draw_button(
        ctx,
        b1,
        if is_mobile {
            UI_BTN_HELP_MOBILE_ZH
        } else {
            UI_BTN_HELP_DESKTOP_ZH
        },
        13.2,
        point_in_rect(ptr, b1),
        false,
        true,
    );
    draw_button(
        ctx,
        b2,
        UI_BTN_TITLE_ZH,
        13.2,
        point_in_rect(ptr, b2),
        false,
        true,
    );
}

/// Renders the safe-area-bounded three-discipline mechanics guide modal.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `Rect` - Safe-area content rectangle.
/// - `Point` - Current pointer position.
fn draw_help_overlay(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    safe: Rect,
    ptr: Point,
) {
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(4, 6, 12, 188));
    let (card, back): (Rect, Rect) = help_modal_rects(safe);
    draw_glass_panel(ctx, card, Color::rgba(255, 214, 96, 255), true);
    let compact: bool = card.get_height() < 360.0;
    draw_centered_text(
        ctx,
        Rect::new(
            card.get_x(),
            card.get_y() + if compact { 12.0 } else { 18.0 },
            card.get_width(),
            30.0,
        ),
        UI_HELP_TITLE_ZH,
        if compact { 17.5 } else { 20.5 },
        Color::rgba(255, 234, 154, 255),
    );
    let list_top: f32 = card.get_y() + if compact { 48.0 } else { 66.0 };
    let list_avail: f32 = (back.get_y() - list_top - 10.0).max(120.0);
    let row_step: f32 = (list_avail / (UI_HELP_LINES_ZH.len() as f32)).clamp(18.0, 38.0);
    let line_font: f32 = if compact || card.get_width() < 420.0 {
        11.2
    } else {
        12.8
    };
    for (idx, line) in UI_HELP_LINES_ZH.iter().enumerate() {
        draw_fitted_text(
            ctx,
            Point::new(card.get_x() + 18.0, list_top + idx as f32 * row_step),
            card.get_width() - 36.0,
            line,
            line_font,
            Color::rgba(234, 242, 252, 248),
        );
    }
    draw_button(
        ctx,
        back,
        UI_BTN_BACK_ZH,
        13.8,
        point_in_rect(ptr, back),
        true,
        true,
    );
}
