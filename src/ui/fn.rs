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

/// Linearly interpolates two RGB colors by normalized factor `t`.
///
/// # Arguments
///
/// - `(f32, f32, f32)` - Start RGB triplet in `0..=255`.
/// - `(f32, f32, f32)` - End RGB triplet in `0..=255`.
/// - `f32` - Normalized blend weight in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Interpolated RGB triplet.
fn lerp_rgb(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    let k: f32 = t.clamp(0.0, 1.0);
    (
        a.0 + (b.0 - a.0) * k,
        a.1 + (b.1 - a.1) * k,
        a.2 + (b.2 - a.2) * k,
    )
}

/// Measures horizontal text width in logical pixels using `euv`'s single-source-of-truth glyph advance cache.
///
/// # Arguments
///
/// - `&str` - String to measure.
/// - `f32` - Font size in logical points.
/// - `f32` - Display DPI scale factor.
///
/// # Returns
///
/// - `f32` - Measured width in logical pixels.
pub(crate) fn measure_text_w(text: &str, font: f32, scale: f32) -> f32 {
    let safe_scale: f32 = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let mut style: TextStyle = TextStyle::default();
    style.set_font_size(font);
    let inv_scale: f32 = 1.0 / safe_scale;
    SystemFontInfo::with_native_text_metrics(true, safe_scale, || {
        text.chars()
            .map(|ch: char| {
                SystemFontInfo::measure_effective_glyph_advance_phys(ch, style, safe_scale)
                    * inv_scale
            })
            .sum()
    })
}

/// Fits a dynamic text label inside `max_w` at display scale `scale`, scaling font down to `min_font` and appending ellipsis if still wider.
///
/// # Arguments
///
/// - `&str` - Candidate string to fit.
/// - `f32` - Preferred font size in logical points.
/// - `f32` - Minimum readable font size in logical points.
/// - `f32` - Maximum allowed horizontal width in logical pixels.
/// - `f32` - Display DPI scale factor.
///
/// # Returns
///
/// - `(String, f32)` - Fitted UTF-8 text and effective font size.
pub(crate) fn fit_text_to_width_scaled(
    text: &str,
    preferred_font: f32,
    min_font: f32,
    max_w: f32,
    scale: f32,
) -> (String, f32) {
    let limit: f32 = max_w.max(24.0);
    let raw_w: f32 = measure_text_w(text, preferred_font, scale);
    if raw_w <= limit {
        return (text.to_string(), preferred_font);
    }
    let scaled: f32 = (preferred_font * (limit / raw_w)).max(min_font);
    if measure_text_w(text, scaled, scale) <= limit {
        return (text.to_string(), scaled);
    }
    let safe_scale: f32 = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let inv_scale: f32 = 1.0 / safe_scale;
    let mut style: TextStyle = TextStyle::default();
    style.set_font_size(scaled);
    let ellipsis_w: f32 = measure_text_w("…", scaled, safe_scale);
    let budget: f32 = (limit - ellipsis_w).max(scaled);
    let mut acc_w: f32 = 0.0;
    let mut out: String = String::with_capacity(text.len());
    SystemFontInfo::with_native_text_metrics(true, safe_scale, || {
        for ch in text.chars() {
            let cw: f32 =
                SystemFontInfo::measure_effective_glyph_advance_phys(ch, style, safe_scale)
                    * inv_scale;
            if acc_w + cw > budget {
                break;
            }
            acc_w += cw;
            out.push(ch);
        }
    });
    out.push('…');
    (out, scaled)
}

/// Strips desktop hotkey brackets on mobile touch layouts.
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
    let mut current: String = text.to_string();
    while let Some(pos) = current.find('[') {
        let Some(rel_end) = current[pos..].find(']') else {
            break;
        };
        let end_idx: usize = pos + rel_end + 1;
        let prefix: &str = current[..pos].trim_end();
        let suffix: &str = current[end_idx..].trim_start();
        current = if suffix.is_empty() {
            prefix.to_string()
        } else if prefix.is_empty() {
            suffix.to_string()
        } else {
            format!("{prefix} {suffix}")
        };
    }
    current
}

/// Resolves effective `SafeAreaInsets` by combining live OS/browser insets with preview profiles and clamping safely.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Live insets reported by `App::safe_area_signal()`.
/// - `MobilePreviewMode` - Active preview preset.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
///
/// # Returns
///
/// - `SafeAreaInsets` - Sanitized safe-area insets.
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
    let max_h_each: f32 = (vp_w.max(320.0) * 0.16).max(0.0);
    let max_v_each: f32 = (vp_h.max(240.0) * 0.16).max(0.0);
    let top: f32 = clean_f32(live.get_top()).max(sim.get_top()).min(max_v_each);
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

/// Selects the responsive HUD topology (`Desktop`, `MobilePortrait`, or `MobileLandscape`).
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

/// Draws a tiny four-point diamond jewel stud centered at `center`.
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

/// Draws overflow-safe text centered horizontally and vertically within `rect` with crisp drop shadow.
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
    let scale: f32 = ctx.scale_factor();
    let (fitted, eff_font): (String, f32) = fit_text_to_width_scaled(
        text,
        font,
        (font * 0.74).max(9.5),
        rect.get_width() - 10.0,
        scale,
    );
    let tw: f32 = measure_text_w(&fitted, eff_font, scale);
    let tx: f32 = (rect.get_x() + (rect.get_width() - tw) * 0.5).max(rect.get_x() + 4.0);
    let ty: f32 = rect.get_y() + (rect.get_height() - eff_font * 1.24) * 0.5;
    if color.get_red() > 80 || color.get_green() > 80 || color.get_blue() > 80 {
        ctx.draw_text_str(
            Point::new(tx + 1.0, ty + 1.2),
            &fitted,
            eff_font,
            Color::rgba(4, 6, 12, 178),
        );
    }
    ctx.draw_text_str(Point::new(tx, ty), &fitted, eff_font, color);
}

/// Draws overflow-safe left-aligned text inside `max_w` with crisp drop shadow.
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
    let scale: f32 = ctx.scale_factor();
    let (fitted, eff_font): (String, f32) =
        fit_text_to_width_scaled(text, font, (font * 0.76).max(9.5), max_w, scale);
    ctx.draw_text_str(
        Point::new(pos.get_x() + 1.0, pos.get_y() + 1.1),
        &fitted,
        eff_font,
        Color::rgba(3, 5, 11, 165),
    );
    ctx.draw_text_str(pos, &fitted, eff_font, color);
}

/// Draws a museum-grade Greek-modernist obsidian filigree panel with antique gold cornice accents and corner brackets.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Panel rectangle.
/// - `Color` - Accent color for rim lighting and corner studs.
/// - `bool` - Whether the panel is energized (Flow, Surge, or active modal).
/// - `u8` - Background fill alpha allowing atmospheric backdrop transparency for the center diorama.
fn draw_monumental_panel(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    accent: Color,
    energized: bool,
    bg_alpha: u8,
) {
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
        Color::rgba(2, 4, 10, 148),
        14.0,
    );
    if energized {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() - 3.0,
                rect.get_y() - 3.0,
                rect.get_width() + 6.0,
                rect.get_height() + 6.0,
            ),
            Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 42),
            16.0,
        );
    }
    ctx.fill_rounded_rect(rect, Color::rgba(9, 12, 21, bg_alpha), 13.0);
    let sheen_h: f32 = (rect.get_height() * 0.16).clamp(16.0, 36.0);
    ctx.fill_rounded_rect(
        Rect::new(
            rect.get_x() + 2.0,
            rect.get_y() + 2.0,
            rect.get_width() - 4.0,
            sheen_h,
        ),
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 18),
        11.0,
    );
    ctx.stroke_rounded_rect(rect, 1.2, Color::rgba(4, 6, 12, 228), 13.0);
    let inner: Rect = Rect::new(
        rect.get_x() + 2.0,
        rect.get_y() + 2.0,
        (rect.get_width() - 4.0).max(2.0),
        (rect.get_height() - 4.0).max(2.0),
    );
    ctx.stroke_rounded_rect(
        inner,
        if energized { 1.6 } else { 1.0 },
        Color::rgba(
            accent.get_red(),
            accent.get_green(),
            accent.get_blue(),
            if energized { 218 } else { 96 },
        ),
        11.5,
    );
    let cornice_col: Color = Color::rgba(255, 236, 174, if energized { 210 } else { 112 });
    ctx.draw_line(
        Point::new(rect.get_x() + 22.0, rect.get_y() + 2.0),
        Point::new(rect.get_x() + rect.get_width() - 22.0, rect.get_y() + 2.0),
        1.3,
        cornice_col,
    );
    let inset: f32 = 8.0;
    let x0: f32 = rect.get_x() + inset;
    let y0: f32 = rect.get_y() + inset;
    let x1: f32 = rect.get_x() + rect.get_width() - inset;
    let y1: f32 = rect.get_y() + rect.get_height() - inset;
    let bracket_col: Color = Color::rgba(
        accent.get_red(),
        accent.get_green(),
        accent.get_blue(),
        if energized { 238 } else { 164 },
    );
    let fil_col: Color = Color::rgba(255, 234, 166, if energized { 224 } else { 126 });
    let arm: f32 = (rect.get_width().min(rect.get_height()) * 0.08).clamp(8.0, 18.0);
    ctx.draw_line(
        Point::new(x0 + 4.0, y0),
        Point::new(x0 + arm, y0),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x0, y0 + 4.0),
        Point::new(x0, y0 + arm),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x1 - arm, y0),
        Point::new(x1 - 4.0, y0),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x1, y0 + 4.0),
        Point::new(x1, y0 + arm),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x0 + 4.0, y1),
        Point::new(x0 + arm, y1),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x0, y1 - arm),
        Point::new(x0, y1 - 4.0),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x1 - arm, y1),
        Point::new(x1 - 4.0, y1),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(x1, y1 - arm),
        Point::new(x1, y1 - 4.0),
        1.1,
        fil_col,
    );
    ctx.draw_line(
        Point::new(rect.get_x() + 26.0, rect.bottom() - 2.0),
        Point::new(rect.right() - 26.0, rect.bottom() - 2.0),
        1.0,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 84),
    );
    draw_diamond_stud(ctx, Point::new(x0, y0), 2.6, bracket_col);
    draw_diamond_stud(ctx, Point::new(x1, y0), 2.6, bracket_col);
    draw_diamond_stud(ctx, Point::new(x0, y1), 2.6, bracket_col);
    draw_diamond_stud(ctx, Point::new(x1, y1), 2.6, bracket_col);
}

/// Draws a standard opaque glass panel delegating to [`draw_monumental_panel`].
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Panel rectangle.
/// - `Color` - Accent border color.
/// - `bool` - Whether energized.
fn draw_glass_panel(ctx: &mut GameRenderContext<'_>, rect: Rect, accent: Color, energized: bool) {
    draw_monumental_panel(ctx, rect, accent, energized, 232);
}

/// Draws a double-bezel tactile button with specular glass cap, optional leading icon, and overflow-safe caption.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Button rectangle.
/// - `Option<ImageBuffer>` - Optional `64x64` procedural icon texture.
/// - `&str` - Button caption.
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
            Color::rgba(255, 202, 68, if hovered { 88 } else { 48 })
        } else {
            Color::rgba(116, 198, 255, 52)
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
        Color::rgba(18, 22, 32, 178)
    } else if primary {
        if hovered {
            Color::rgba(250, 208, 86, 252)
        } else {
            Color::rgba(222, 170, 50, 248)
        }
    } else if hovered {
        Color::rgba(42, 56, 82, 248)
    } else {
        Color::rgba(20, 27, 41, 236)
    };
    let border: Color = if !enabled {
        Color::rgba(255, 255, 255, 34)
    } else if primary {
        Color::rgba(255, 248, 206, 252)
    } else if hovered {
        Color::rgba(255, 220, 112, 242)
    } else {
        Color::rgba(164, 196, 238, 92)
    };
    ctx.fill_rounded_rect(rect, bg, 10.0);
    if enabled {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() + 2.0,
                rect.get_y() + 2.0,
                (rect.get_width() - 4.0).max(2.0),
                rect.get_height() * 0.42,
            ),
            if primary {
                Color::rgba(255, 255, 242, 68)
            } else {
                Color::rgba(255, 255, 255, 24)
            },
            8.0,
        );
    }
    ctx.stroke_rounded_rect(
        rect,
        if hovered || primary { 1.6 } else { 1.1 },
        border,
        10.0,
    );
    if let Some(icon_buf) = icon_opt {
        if label.is_empty() {
            let isz: f32 = (rect.get_width().min(rect.get_height()) * 0.56).clamp(16.0, 24.0);
            let icx: f32 = rect.get_x() + rect.get_width() * 0.5;
            let icy: f32 = rect.get_y() + rect.get_height() * 0.5;
            if primary && enabled {
                ctx.fill_circle(
                    Point::new(icx, icy),
                    isz * 0.58,
                    Color::rgba(14, 18, 28, 240),
                );
            }
            ctx.draw_image(
                Rect::new(icx - isz * 0.5, icy - isz * 0.5, isz, isz),
                icon_buf,
            );
            return;
        }
        let isz: f32 = (rect.get_height() * 0.52).clamp(14.0, 21.0);
        let fg: Color = if !enabled {
            Color::rgba(126, 140, 162, 188)
        } else if primary {
            Color::rgba(10, 12, 18, 255)
        } else {
            Color::rgba(244, 248, 255, 252)
        };
        let scale: f32 = ctx.scale_factor();
        let avail_text_w: f32 = (rect.get_width() - isz - 16.0).max(24.0);
        let (fitted, eff_font): (String, f32) =
            fit_text_to_width_scaled(label, font, (font * 0.75).max(9.5), avail_text_w, scale);
        let tw: f32 = measure_text_w(&fitted, eff_font, scale);
        let group_w: f32 = isz + 6.0 + tw;
        let gx: f32 = (rect.get_x() + (rect.get_width() - group_w) * 0.5).max(rect.get_x() + 5.0);
        let iy: f32 = rect.get_y() + (rect.get_height() - isz) * 0.5;
        if primary && enabled {
            let ic_pt: Point = Point::new(gx + isz * 0.5, iy + isz * 0.5);
            ctx.fill_circle(ic_pt, isz * 0.58, Color::rgba(14, 18, 28, 242));
        }
        ctx.draw_image(Rect::new(gx, iy, isz, isz), icon_buf);
        let ty: f32 = rect.get_y() + (rect.get_height() - eff_font * 1.24) * 0.5;
        ctx.draw_text_str(Point::new(gx + isz + 6.0, ty), &fitted, eff_font, fg);
    } else {
        let fg: Color = if !enabled {
            Color::rgba(126, 140, 162, 188)
        } else if primary {
            Color::rgba(10, 12, 18, 255)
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
/// - `bool` - Whether hovered.
/// - `bool` - Whether primary gold styled.
/// - `bool` - Whether interactive.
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

/// Draws a multi-column carved Acropolis Doric temple colonnade with stepped stylobate, fluted columns, pediment, and acroterion rim lighting.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Base center coordinate perched on the ridge plateau.
/// - `f32` - Width scale of the temple silhouette.
/// - `Color` - Main silhouette fill color.
/// - `Color` - Sunlit marble cornice rim highlight color.
fn draw_greek_temple_silhouette(
    ctx: &mut GameRenderContext<'_>,
    base: Point,
    width: f32,
    fill: Color,
    rim: Color,
) {
    let bx: f32 = base.get_x();
    let by: f32 = base.get_y();
    let hw: f32 = width * 0.5;
    let col_h: f32 = width * 0.34;
    let ped_h: f32 = width * 0.16;
    ctx.fill_rect(Rect::new(bx - hw * 1.14, by - 2.0, width * 1.14, 4.0), fill);
    ctx.fill_rect(Rect::new(bx - hw * 1.07, by - 5.2, width * 1.07, 3.6), fill);
    ctx.fill_rect(Rect::new(bx - hw * 1.01, by - 8.2, width * 1.01, 3.2), fill);
    ctx.draw_line(
        Point::new(bx - hw * 1.06, by - 8.2),
        Point::new(bx + hw * 1.06, by - 8.2),
        0.9,
        Color::rgba(rim.get_red(), rim.get_green(), rim.get_blue(), 112),
    );
    let ent_y: f32 = by - 8.2 - col_h - 6.2;
    ctx.fill_rect(Rect::new(bx - hw * 1.03, ent_y, width * 1.03, 6.4), fill);
    ctx.draw_line(
        Point::new(bx - hw * 1.04, ent_y),
        Point::new(bx + hw * 1.04, ent_y),
        1.2,
        rim,
    );
    ctx.fill_triangle(
        Point::new(bx - hw * 1.08, ent_y),
        Point::new(bx, ent_y - ped_h),
        Point::new(bx + hw * 1.08, ent_y),
        fill,
    );
    ctx.fill_triangle(
        Point::new(bx - hw * 0.84, ent_y - 1.2),
        Point::new(bx, ent_y - ped_h * 0.74),
        Point::new(bx + hw * 0.84, ent_y - 1.2),
        Color::rgba(
            fill.get_red().saturating_sub(10),
            fill.get_green().saturating_sub(10),
            fill.get_blue().saturating_sub(8),
            fill.get_alpha(),
        ),
    );
    ctx.draw_line(
        Point::new(bx - hw * 1.08, ent_y),
        Point::new(bx, ent_y - ped_h),
        1.5,
        rim,
    );
    ctx.draw_line(
        Point::new(bx, ent_y - ped_h),
        Point::new(bx + hw * 1.08, ent_y),
        1.15,
        rim,
    );
    draw_diamond_stud(ctx, Point::new(bx, ent_y - ped_h - 2.2), 2.4, rim);
    let cols: usize = 8;
    let cw: f32 = (width * 0.056).max(2.0);
    for idx in 0..cols {
        let frac: f32 = idx as f32 / (cols - 1) as f32;
        let cx: f32 = bx - hw * 0.88 + frac * (width * 0.88) - cw * 0.5;
        ctx.fill_rect(Rect::new(cx, by - 8.2 - col_h, cw, col_h), fill);
        ctx.fill_rect(Rect::new(cx - 1.1, by - 8.2 - col_h, cw + 2.2, 2.4), fill);
        ctx.draw_line(
            Point::new(cx, by - 8.2 - col_h),
            Point::new(cx, by - 8.2),
            0.85,
            Color::rgba(rim.get_red(), rim.get_green(), rim.get_blue(), 118),
        );
    }
}

/// Draws a weathered Acropolis ruined colonnade stump and classical draped statue silhouette on a rocky terrace.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Base anchor coordinate on the cliff terrace.
/// - `f32` - Scale factor for the ruin cluster.
/// - `Color` - Silhouette fill color.
/// - `Color` - Rim highlight color.
fn draw_marble_ruin_silhouette(
    ctx: &mut GameRenderContext<'_>,
    base: Point,
    scale: f32,
    fill: Color,
    rim: Color,
) {
    let bx: f32 = base.get_x();
    let by: f32 = base.get_y();
    let pw: f32 = 16.0 * scale;
    let ph: f32 = 12.0 * scale;
    ctx.fill_rect(Rect::new(bx - pw * 0.5, by - ph, pw, ph), fill);
    ctx.draw_line(
        Point::new(bx - pw * 0.5, by - ph),
        Point::new(bx + pw * 0.5, by - ph),
        1.1,
        rim,
    );
    let torso_top: f32 = by - ph - 22.0 * scale;
    ctx.fill_triangle(
        Point::new(bx - 5.5 * scale, by - ph),
        Point::new(bx + 5.5 * scale, by - ph),
        Point::new(bx - 1.0 * scale, torso_top),
        fill,
    );
    ctx.fill_triangle(
        Point::new(bx - 6.0 * scale, torso_top + 6.0 * scale),
        Point::new(bx + 15.0 * scale, torso_top - 10.0 * scale),
        Point::new(bx + 3.0 * scale, torso_top + 11.0 * scale),
        fill,
    );
    ctx.fill_triangle(
        Point::new(bx - 2.0 * scale, torso_top + 4.0 * scale),
        Point::new(bx - 14.0 * scale, torso_top - 7.0 * scale),
        Point::new(bx - 5.0 * scale, torso_top + 10.0 * scale),
        fill,
    );
    ctx.fill_circle(
        Point::new(bx - 0.8 * scale, torso_top - 3.5 * scale),
        3.6 * scale,
        fill,
    );
    ctx.draw_line(
        Point::new(bx - 6.0 * scale, torso_top + 6.0 * scale),
        Point::new(bx + 15.0 * scale, torso_top - 10.0 * scale),
        1.1,
        rim,
    );
    let col_x: f32 = bx - 22.0 * scale;
    let col_h: f32 = 24.0 * scale;
    ctx.fill_rect(Rect::new(col_x, by - col_h, 5.2 * scale, col_h), fill);
    ctx.fill_triangle(
        Point::new(col_x, by - col_h),
        Point::new(col_x + 5.2 * scale, by - col_h),
        Point::new(col_x + 1.2 * scale, by - col_h - 4.5 * scale),
        fill,
    );
    ctx.draw_line(
        Point::new(col_x, by - col_h),
        Point::new(col_x, by),
        0.95,
        rim,
    );
    let col2_x: f32 = bx + 18.0 * scale;
    let col2_h: f32 = 15.0 * scale;
    ctx.fill_rect(Rect::new(col2_x, by - col2_h, 4.8 * scale, col2_h), fill);
    ctx.draw_line(
        Point::new(col2_x, by - col2_h),
        Point::new(col2_x, by),
        0.9,
        rim,
    );
}

/// Renders an organic jagged Cyclopean mountain ridgeline polygon from ordered crest vertices down to `base_y`.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `&[Point]` - Left-to-right mountain crest vertices.
/// - `f32` - Bottom baseline Y coordinate.
/// - `Color` - Mountain body silhouette fill color.
/// - `Color` - Sunlit upper ridge rim highlight color.
/// - `f32` - Ridge rim stroke width.
fn draw_ridge_range(
    ctx: &mut GameRenderContext<'_>,
    pts: &[Point],
    base_y: f32,
    fill: Color,
    rim: Color,
    rim_w: f32,
) {
    if pts.len() < 2 {
        return;
    }
    let solid_fill: Color = Color::rgb(fill.get_red(), fill.get_green(), fill.get_blue());
    for idx in 1..pts.len() {
        let p0: Point = pts[idx - 1];
        let p1: Point = pts[idx];
        let x0: f32 = p0.get_x() - 0.75;
        let x1: f32 = p1.get_x() + 0.75;
        let top0: Point = Point::new(x0, p0.get_y());
        let top1: Point = Point::new(x1, p1.get_y());
        let b0: Point = Point::new(x0, base_y + 2.0);
        let b1: Point = Point::new(x1, base_y + 2.0);
        ctx.fill_triangle(top0, top1, b1, solid_fill);
        ctx.fill_triangle(top0, b1, b0, solid_fill);
    }
    for idx in 1..pts.len() {
        ctx.draw_line(pts[idx - 1], pts[idx], rim_w, rim);
    }
}

/// Renders a silky zero-banding Gaussian radial atmospheric glow sprite centered at `center` with outer radius `radius`.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `&IconAtlas` - Pre-baked art atlas supplying the smooth Gaussian glow sheet.
/// - `Point` - Glow center coordinate.
/// - `f32` - Outer glow radius in logical pixels.
/// - `Color` - Multiplicative tint color and opacity.
fn draw_radial_glow(
    ctx: &mut GameRenderContext<'_>,
    icons: &IconAtlas,
    center: Point,
    radius: f32,
    tint: Color,
) {
    if radius <= 1.0 || tint.get_alpha() == 0 {
        return;
    }
    let diam: f32 = radius * 2.0;
    ctx.draw_sprite_frame(
        icons.get_glow_sheet(),
        0,
        Rect::new(center.get_x() - radius, center.get_y() - radius, diam, diam),
        tint,
    );
}

/// Renders one pre-baked painterly cumulus cloud bank with smooth lit underside and zero circle-overlap seams.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `&IconAtlas` - Pre-baked art atlas supplying the two-variant painterly cloud sheet.
/// - `u32` - Cloud silhouette variant (`0` or `1`).
/// - `Point` - Cloud center coordinate.
/// - `(f32, f32)` - `(width, height)` destination size in logical pixels.
/// - `Color` - Zone-reactive atmospheric tint and opacity.
fn draw_painterly_cloud(
    ctx: &mut GameRenderContext<'_>,
    icons: &IconAtlas,
    variant: u32,
    center: Point,
    size: (f32, f32),
    tint: Color,
) {
    if size.0 <= 2.0 || size.1 <= 2.0 || tint.get_alpha() == 0 {
        return;
    }
    ctx.draw_sprite_frame(
        icons.get_cloud_sheet(),
        variant % 2,
        Rect::new(
            center.get_x() - size.0 * 0.5,
            center.get_y() - size.1 * 0.5,
            size.0,
            size.1,
        ),
        tint,
    );
}

/// Analytically clips the exact mountain slope tangent line `contact + t * (tx, ty)` against the arena rectangle so the stone ramp never bends off the boulder contact point.
///
/// # Arguments
///
/// - `Point` - Boulder-on-ramp contact coordinate.
/// - `(f32, f32)` - Unit uphill slope tangent `(tx, ty)`.
/// - `Rect` - Clipping bounds rectangle.
///
/// # Returns
///
/// - `(Point, Point)` - Exact clipped `(low_pt, high_pt)` endpoints strictly on the slope line.
fn clip_slope_segment(contact: Point, tangent: (f32, f32), bounds: Rect) -> (Point, Point) {
    let ox: f32 = contact.get_x();
    let oy: f32 = contact.get_y();
    let tx: f32 = tangent.0;
    let ty: f32 = tangent.1;
    let mut t_min: f32 = -bounds.get_width() * 1.5;
    let mut t_max: f32 = bounds.get_width() * 1.5;
    if tx.abs() > 1e-4 {
        let tx0: f32 = (bounds.get_x() - ox) / tx;
        let tx1: f32 = (bounds.right() - ox) / tx;
        t_min = t_min.max(tx0.min(tx1));
        t_max = t_max.min(tx0.max(tx1));
    }
    if ty.abs() > 1e-4 {
        let ty0: f32 = (bounds.get_y() - oy) / ty;
        let ty1: f32 = (bounds.bottom() - oy) / ty;
        t_min = t_min.max(ty0.min(ty1));
        t_max = t_max.min(ty0.max(ty1));
    }
    if t_min >= t_max {
        return (
            Point::new(bounds.get_x(), oy.clamp(bounds.get_y(), bounds.bottom())),
            Point::new(bounds.right(), oy.clamp(bounds.get_y(), bounds.bottom())),
        );
    }
    (
        Point::new(ox + tx * t_min, oy + ty * t_min),
        Point::new(ox + tx * t_max, oy + ty * t_max),
    )
}

/// Renders a graceful animated two-segment soaring mountain eagle silhouette gliding across Cloud Spire skies.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Eagle torso coordinate.
/// - `f32` - Wingspan in logical pixels.
/// - `f32` - Wing-flap oscillation phase in radians.
/// - `Color` - Eagle silhouette color.
fn draw_soaring_eagle(
    ctx: &mut GameRenderContext<'_>,
    center: Point,
    span: f32,
    flap_phase: f32,
    color: Color,
) {
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let lift: f32 = flap_phase.sin() * span * 0.20;
    let tip_lift: f32 = (flap_phase - 0.55).sin() * span * 0.28;
    let l_mid: Point = Point::new(cx - span * 0.24, cy - span * 0.10 + lift);
    let r_mid: Point = Point::new(cx + span * 0.24, cy - span * 0.10 + lift);
    let l_tip: Point = Point::new(cx - span * 0.52, cy - span * 0.04 + tip_lift);
    let r_tip: Point = Point::new(cx + span * 0.52, cy - span * 0.04 + tip_lift);
    let body_tail: Point = Point::new(cx, cy + span * 0.08);
    ctx.fill_triangle(center, l_mid, body_tail, color);
    ctx.fill_triangle(center, r_mid, body_tail, color);
    ctx.draw_line(center, l_mid, 2.2, color);
    ctx.draw_line(l_mid, l_tip, 1.5, color);
    ctx.draw_line(center, r_mid, 2.2, color);
    ctx.draw_line(r_mid, r_tip, 1.5, color);
}

/// Renders a glowing Tartarus volcanic magma river snaking down dark obsidian cliffs.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `&[Point]` - Ordered river centerline vertices.
/// - `f32` - Base river stroke width.
/// - `f32` - Pulsing heat intensity in `[0.0, 1.0]`.
fn draw_volcanic_magma_river(
    ctx: &mut GameRenderContext<'_>,
    pts: &[Point],
    width: f32,
    pulse: f32,
) {
    let bloom_a: u8 = (46.0 + pulse * 36.0).clamp(0.0, 255.0) as u8;
    let mid_a: u8 = (165.0 + pulse * 65.0).clamp(0.0, 255.0) as u8;
    let core_a: u8 = (195.0 + pulse * 55.0).clamp(0.0, 255.0) as u8;
    for idx in 1..pts.len() {
        let p0: Point = pts[idx - 1];
        let p1: Point = pts[idx];
        let taper: f32 = 0.65 + (idx as f32 / pts.len() as f32) * 0.65;
        ctx.draw_line(
            p0,
            p1,
            width * 3.1 * taper,
            Color::rgba(255, 68, 22, bloom_a),
        );
        ctx.draw_line(
            p0,
            p1,
            width * 1.45 * taper,
            Color::rgba(255, 128, 36, mid_a),
        );
        ctx.draw_line(
            p0,
            p1,
            width * 0.55 * taper,
            Color::rgba(255, 232, 134, core_a),
        );
    }
}

/// Computes monumental central Olympus mountain pyramid vertices keeping authentic Greek slope proportions across desktop, portrait, and landscape viewports.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
///
/// # Returns
///
/// - `(Point, Point, Point)` - `(peak, left_base, right_base)` triangle vertices.
pub(crate) fn backdrop_mountain_vertices(vp_w: f32, vp_h: f32) -> (Point, Point, Point) {
    let peak_x: f32 = vp_w * 0.5;
    let peak_y: f32 = vp_h * 0.21;
    let mountain_h: f32 = (vp_h - peak_y).max(1.0);
    let half_base: f32 = (vp_w * 0.42).max(mountain_h * 0.78);
    (
        Point::new(peak_x, peak_y),
        Point::new(peak_x - half_base, vp_h),
        Point::new(peak_x + half_base, vp_h),
    )
}

/// Renders the monumental 4-zone panoramic Greek mountain architecture with zero-seam opaque cyclopean ridges, carved Acropolis colonnades & ruins, animated lit cloud decks, volumetric god-rays, and zone-reactive celestial phenomena framed directly around the active stage vista.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Size` - Viewport dimensions in logical pixels.
/// - `&IconAtlas` - Pre-baked procedural art atlas supplying smooth Gaussian glows and painterly clouds.
/// - `(f32, f32, bool, WeatherKind, GraphicsQuality)` - Backdrop environment tuple `(anim_time, altitude, in_flow, weather, quality)`.
/// - `(f32, f32, f32, f32, bool)` - Stage vista framing `(focal_x, span_w, stage_top, stage_h, is_title)`.
pub(crate) fn draw_backdrop(
    ctx: &mut GameRenderContext<'_>,
    vp: Size,
    icons: &IconAtlas,
    env: (f32, f32, bool, WeatherKind, GraphicsQuality),
    vista: (f32, f32, f32, f32, bool),
) {
    let (anim_time, altitude, in_flow, weather, quality): (
        f32,
        f32,
        bool,
        WeatherKind,
        GraphicsQuality,
    ) = env;
    let (focal_x, span_w, stage_top, stage_h, is_title): (f32, f32, f32, f32, bool) = vista;
    let vp_w: f32 = vp.get_width();
    let vp_h: f32 = vp.get_height();
    let alt_t: f32 = (altitude / 100.0).clamp(0.0, 1.0);
    let sky: [(f32, f32, f32); 4] = if alt_t < 0.33 {
        let u: f32 = alt_t / 0.33;
        [
            lerp_rgb((15.0, 8.0, 24.0), (18.0, 24.0, 48.0), u),
            lerp_rgb((72.0, 22.0, 28.0), (102.0, 48.0, 38.0), u),
            lerp_rgb((186.0, 62.0, 26.0), (222.0, 128.0, 56.0), u),
            lerp_rgb((255.0, 138.0, 58.0), (255.0, 206.0, 96.0), u),
        ]
    } else if alt_t < 0.67 {
        let u: f32 = (alt_t - 0.33) / 0.34;
        [
            lerp_rgb((18.0, 24.0, 48.0), (18.0, 48.0, 98.0), u),
            lerp_rgb((102.0, 48.0, 38.0), (68.0, 118.0, 178.0), u),
            lerp_rgb((222.0, 128.0, 56.0), (248.0, 216.0, 142.0), u),
            lerp_rgb((255.0, 206.0, 96.0), (255.0, 244.0, 176.0), u),
        ]
    } else {
        let u: f32 = (alt_t - 0.67) / 0.33;
        [
            lerp_rgb((18.0, 48.0, 98.0), (10.0, 9.0, 32.0), u),
            lerp_rgb((68.0, 118.0, 178.0), (54.0, 28.0, 98.0), u),
            lerp_rgb((248.0, 216.0, 142.0), (178.0, 92.0, 134.0), u),
            lerp_rgb((255.0, 244.0, 176.0), (248.0, 206.0, 255.0), u),
        ]
    };
    let zenith_rgb: (f32, f32, f32) = sky[0];
    let mid_rgb: (f32, f32, f32) = sky[1];
    let horizon_rgb: (f32, f32, f32) = sky[2];
    let sun_rgb: (f32, f32, f32) = sky[3];
    ctx.clear(Color::rgb(
        zenith_rgb.0 as u8,
        zenith_rgb.1 as u8,
        zenith_rgb.2 as u8,
    ));
    let bands: usize = match quality {
        GraphicsQuality::High => 48,
        GraphicsQuality::Medium => 30,
        GraphicsQuality::Low => 16,
    };
    let sky_top_y: f32 = if is_title {
        0.0
    } else {
        (stage_top - 48.0).max(0.0)
    };
    let sky_span_h: f32 = if is_title {
        vp_h
    } else {
        (stage_h + 150.0).max(200.0)
    };
    let bh: f32 = sky_span_h / bands as f32;
    for idx in 0..bands {
        let frac: f32 = idx as f32 / (bands - 1).max(1) as f32;
        let base_c: (f32, f32, f32) = if frac < 0.52 {
            lerp_rgb(zenith_rgb, mid_rgb, frac / 0.52)
        } else {
            lerp_rgb(mid_rgb, horizon_rgb, (frac - 0.52) / 0.48)
        };
        let flow_boost: f32 = if in_flow { 14.0 * frac } else { 0.0 };
        ctx.fill_rect(
            Rect::new(0.0, sky_top_y + idx as f32 * bh, vp_w, bh + 1.2),
            Color::rgb(
                (base_c.0 + flow_boost).clamp(0.0, 255.0) as u8,
                (base_c.1 + flow_boost * 0.72).clamp(0.0, 255.0) as u8,
                base_c.2.clamp(0.0, 255.0) as u8,
            ),
        );
    }
    let tight_stage: bool = !is_title && stage_h < 260.0;
    let sun_x: f32 = focal_x + if tight_stage { -span_w * 0.16 } else { 0.0 };
    let sun_y: f32 = if is_title {
        vp_h * 0.255
    } else if tight_stage {
        stage_top + stage_h * 0.27
    } else {
        stage_top + stage_h * 0.245
    };
    let ref_dim: f32 = if is_title {
        vp_w.min(vp_h)
    } else {
        span_w.min(stage_h)
    };
    let is_eclipse: bool = alt_t >= 0.72 || weather == WeatherKind::DivineEclipse;
    let sr: u8 = sun_rgb.0.clamp(0.0, 255.0) as u8;
    let sg: u8 = sun_rgb.1.clamp(0.0, 255.0) as u8;
    let sb: u8 = sun_rgb.2.clamp(0.0, 255.0) as u8;
    let (mtn_peak, mtn_l, mtn_r): (Point, Point, Point) = backdrop_mountain_vertices(vp_w, vp_h);
    let half_s: f32 = if is_title {
        ((mtn_r.get_x() - mtn_l.get_x()) * 0.62).max(vp_w * 0.54)
    } else {
        span_w * 0.56
    };
    if alt_t >= 0.62 || is_eclipse {
        let aurora_strength: f32 = if is_eclipse {
            1.0
        } else {
            ((alt_t - 0.62) / 0.14).clamp(0.0, 1.0)
        };
        let ribbon_segs: usize = match quality {
            GraphicsQuality::High => 22,
            GraphicsQuality::Medium => 14,
            GraphicsQuality::Low => 8,
        };
        let aur_x0: f32 = focal_x - half_s * 1.15;
        let aur_w: f32 = half_s * 2.30;
        for band in 0..2_usize {
            let b_off: f32 = band as f32 * 1.15;
            let base_y: f32 = stage_top + stage_h * (0.04 + band as f32 * 0.12);
            let col: Color = if band == 0 {
                Color::rgba(112, 242, 255, (aurora_strength * 72.0) as u8)
            } else {
                Color::rgba(226, 138, 255, (aurora_strength * 64.0) as u8)
            };
            for s in 0..ribbon_segs {
                let u0: f32 = s as f32 / ribbon_segs as f32;
                let u1: f32 = (s + 1) as f32 / ribbon_segs as f32;
                let x0: f32 = aur_x0 + u0 * aur_w;
                let x1: f32 = aur_x0 + u1 * aur_w;
                let w0: f32 = (u0 * 5.6 + anim_time * 0.44 + b_off).sin() * stage_h * 0.055;
                let w1: f32 = (u1 * 5.6 + anim_time * 0.44 + b_off).sin() * stage_h * 0.055;
                let h0: f32 = stage_h * (0.14 + (u0 * 7.2 - anim_time * 0.35).cos().abs() * 0.08);
                let h1: f32 = stage_h * (0.14 + (u1 * 7.2 - anim_time * 0.35).cos().abs() * 0.08);
                let p0: Point = Point::new(x0, base_y + w0);
                let p1: Point = Point::new(x1, base_y + w1);
                let p2: Point = Point::new(x1, base_y + w1 + h1);
                let p3: Point = Point::new(x0, base_y + w0 + h0);
                ctx.fill_triangle(p0, p1, p2, col);
                ctx.fill_triangle(p0, p2, p3, col);
            }
        }
    }
    let star_count: usize = match quality {
        GraphicsQuality::High => 46,
        GraphicsQuality::Medium => 28,
        GraphicsQuality::Low => 14,
    };
    let mut star_pts: [Point; 14] = [Point::new(0.0, 0.0); 14];
    let star_min_x: f32 = (focal_x - half_s * 0.96).max(16.0);
    let star_span_x: f32 = ((half_s * 1.92).min(vp_w - 32.0)).max(80.0);
    let star_min_y: f32 = (stage_top + 14.0).max(16.0);
    let star_span_y: f32 = (stage_h * 0.56).max(56.0);
    for idx in 0..star_count {
        let fidx: f32 = idx as f32;
        let speed: f32 = 1.2 + (idx % 4) as f32 * 0.9;
        let sx: f32 = star_min_x + ((fidx * 197.3 + anim_time * speed) % star_span_x);
        let sy: f32 = star_min_y
            + ((fidx * 73.9 + (anim_time * 0.22 + fidx).sin() * 6.0).rem_euclid(star_span_y));
        let pt: Point = Point::new(sx, sy);
        if idx < star_pts.len() {
            star_pts[idx] = pt;
        }
        let twinkle: f32 = (anim_time * 2.4 + fidx * 1.7).sin().abs();
        let vis_boost: f32 = if is_eclipse {
            0.98
        } else {
            0.44 + alt_t * 0.50
        };
        let alpha: u8 = ((42.0 + twinkle * 204.0) * vis_boost).clamp(0.0, 255.0) as u8;
        let is_hero: bool = idx % 7 == 0;
        let rad: f32 = if is_hero {
            1.9
        } else {
            0.9 + (idx % 3) as f32 * 0.42
        };
        let col: Color = if in_flow || idx % 3 == 0 {
            Color::rgba(255, 236, 162, alpha)
        } else {
            Color::rgba(206, 232, 255, alpha)
        };
        ctx.fill_circle(pt, rad, col);
        if is_hero && twinkle > 0.54 {
            let spark: f32 = 4.0 + twinkle * 2.6;
            ctx.draw_line(
                Point::new(sx - spark, sy),
                Point::new(sx + spark, sy),
                0.85,
                col,
            );
            ctx.draw_line(
                Point::new(sx, sy - spark),
                Point::new(sx, sy + spark),
                0.85,
                col,
            );
        }
    }
    let max_const_sq: f32 = (star_span_x * 0.28) * (star_span_x * 0.28);
    let const_col: Color = Color::rgba(220, 236, 255, if is_eclipse { 68 } else { 26 });
    for pair in 0..7_usize {
        let p0: Point = star_pts[pair * 2];
        let p1: Point = star_pts[pair * 2 + 1];
        let dx: f32 = p0.get_x() - p1.get_x();
        let dy: f32 = p0.get_y() - p1.get_y();
        if dx * dx + dy * dy < max_const_sq {
            ctx.draw_line(p0, p1, 0.85, const_col);
        }
    }
    let pulse: f32 = (anim_time * 1.4).sin() * 4.5;
    let sun_pt: Point = Point::new(sun_x, sun_y);
    let max_bloom_r: f32 = ref_dim * 0.54 + pulse;
    draw_radial_glow(
        ctx,
        icons,
        sun_pt,
        max_bloom_r,
        Color::rgba(sr, sg, sb, if in_flow { 138 } else { 104 }),
    );
    draw_radial_glow(
        ctx,
        icons,
        sun_pt,
        max_bloom_r * 0.52,
        Color::rgba(255, 240, 192, if is_eclipse { 168 } else { 126 }),
    );
    if (0.46..0.78).contains(&alt_t) && !is_eclipse {
        let mist_k: f32 = (1.0 - ((alt_t - 0.62).abs() / 0.16)).clamp(0.0, 1.0);
        draw_radial_glow(
            ctx,
            icons,
            Point::new(sun_x - ref_dim * 0.14, sun_y + ref_dim * 0.05),
            ref_dim * 0.26,
            Color::rgba(255, 202, 152, (mist_k * 72.0) as u8),
        );
        draw_radial_glow(
            ctx,
            icons,
            Point::new(sun_x + ref_dim * 0.14, sun_y + ref_dim * 0.05),
            ref_dim * 0.26,
            Color::rgba(142, 228, 255, (mist_k * 64.0) as u8),
        );
    }
    let ray_count: usize = match quality {
        GraphicsQuality::High => 10,
        GraphicsQuality::Medium => 6,
        GraphicsQuality::Low => 4,
    };
    let ray_bottom: f32 = (stage_top + stage_h + 48.0).min(vp_h);
    for ray_idx in 0..ray_count {
        let phase: f32 = anim_time * 0.11 + (ray_idx as f32 / ray_count as f32) * TAU;
        let spread: f32 = phase.sin() * half_s * 0.92;
        let half_w: f32 = (ref_dim * 0.045).clamp(16.0, 38.0) + phase.cos().abs() * 24.0;
        let shimmer: f32 = 0.65 + (anim_time * 0.9 + ray_idx as f32 * 1.3).sin().abs() * 0.35;
        let ray_alpha: u8 = ((if in_flow { 18.0 } else { 11.0 }) * shimmer) as u8;
        ctx.fill_triangle(
            sun_pt,
            Point::new(sun_x + spread - half_w, ray_bottom),
            Point::new(sun_x + spread + half_w, ray_bottom),
            Color::rgba(sr, sg, sb, ray_alpha),
        );
    }
    let disc_r: f32 = if is_title {
        (ref_dim * 0.076).clamp(26.0, 56.0)
    } else {
        (ref_dim * 0.088).clamp(17.0, 42.0)
    };
    if is_eclipse {
        let spikes: usize = 16;
        for idx in 0..spikes {
            let ang: f32 = (idx as f32 / spikes as f32) * TAU + anim_time * 0.11;
            let len: f32 =
                disc_r * (1.48 + (anim_time * 2.1 + idx as f32 * 1.7).sin().abs() * 0.48);
            let p_tip: Point = Point::new(sun_x + ang.cos() * len, sun_y + ang.sin() * len);
            let perp_x: f32 = -ang.sin() * disc_r * 0.18;
            let perp_y: f32 = ang.cos() * disc_r * 0.18;
            let p_base_a: Point = Point::new(
                sun_x + ang.cos() * disc_r * 0.92 + perp_x,
                sun_y + ang.sin() * disc_r * 0.92 + perp_y,
            );
            let p_base_b: Point = Point::new(
                sun_x + ang.cos() * disc_r * 0.92 - perp_x,
                sun_y + ang.sin() * disc_r * 0.92 - perp_y,
            );
            ctx.fill_triangle(
                p_base_a,
                p_tip,
                p_base_b,
                Color::rgba(255, 222, 146, if idx % 2 == 0 { 112 } else { 70 }),
            );
        }
        draw_radial_glow(
            ctx,
            icons,
            sun_pt,
            disc_r * 2.2,
            Color::rgba(255, 212, 132, 156),
        );
        ctx.fill_circle(sun_pt, disc_r * 1.08, Color::rgba(255, 250, 226, 250));
        ctx.fill_circle(sun_pt, disc_r, Color::rgb(9, 7, 22));
        let flare_ang: f32 = -0.66 + (anim_time * 0.36).sin() * 0.06;
        let fx: f32 = sun_x + flare_ang.cos() * disc_r * 1.04;
        let fy: f32 = sun_y + flare_ang.sin() * disc_r * 1.04;
        let flare_pt: Point = Point::new(fx, fy);
        draw_radial_glow(
            ctx,
            icons,
            flare_pt,
            disc_r * 0.72,
            Color::rgba(255, 240, 184, 172),
        );
        ctx.fill_circle(
            flare_pt,
            (disc_r * 0.20).clamp(4.0, 9.0),
            Color::rgba(255, 254, 242, 252),
        );
        let ray_l: f32 = disc_r * (0.95 + (anim_time * 3.0).sin().abs() * 0.25);
        ctx.draw_line(
            Point::new(fx - ray_l, fy),
            Point::new(fx + ray_l, fy),
            1.6,
            Color::rgba(255, 248, 212, 232),
        );
        ctx.draw_line(
            Point::new(fx, fy - ray_l),
            Point::new(fx, fy + ray_l),
            1.6,
            Color::rgba(255, 248, 212, 232),
        );
        let diag: f32 = ray_l * 0.56;
        ctx.draw_line(
            Point::new(fx - diag, fy - diag),
            Point::new(fx + diag, fy + diag),
            1.05,
            Color::rgba(176, 236, 255, 182),
        );
        ctx.draw_line(
            Point::new(fx - diag, fy + diag),
            Point::new(fx + diag, fy - diag),
            1.05,
            Color::rgba(255, 192, 240, 182),
        );
    } else {
        if (0.24..0.54).contains(&alt_t) {
            let corona_spikes: usize = 12;
            for idx in 0..corona_spikes {
                let ang: f32 = (idx as f32 / corona_spikes as f32) * TAU - anim_time * 0.09;
                let len: f32 =
                    disc_r * (1.42 + (anim_time * 1.8 + idx as f32 * 1.1).sin().abs() * 0.28);
                ctx.draw_line(
                    Point::new(
                        sun_x + ang.cos() * disc_r * 0.94,
                        sun_y + ang.sin() * disc_r * 0.94,
                    ),
                    Point::new(sun_x + ang.cos() * len, sun_y + ang.sin() * len),
                    2.0,
                    Color::rgba(255, 218, 122, 96),
                );
            }
        }
        draw_radial_glow(
            ctx,
            icons,
            sun_pt,
            disc_r * 1.85,
            Color::rgba(255, 236, 174, 212),
        );
        ctx.fill_circle(sun_pt, disc_r * 0.68, Color::rgba(255, 252, 234, 246));
    }
    let horizon_y: f32 = if is_title {
        vp_h * 0.59
    } else {
        stage_top + stage_h * 0.65
    };
    let m_h: f32 = if is_title {
        vp_h * 0.25
    } else {
        stage_h * 0.25
    };
    let far_rgb: (f32, f32, f32) = lerp_rgb(mid_rgb, (22.0, 24.0, 44.0), 0.50);
    let far_col: Color = Color::rgb(
        far_rgb.0.clamp(0.0, 255.0) as u8,
        far_rgb.1.clamp(0.0, 255.0) as u8,
        far_rgb.2.clamp(0.0, 255.0) as u8,
    );
    let far_rim: Color = Color::rgba(sr, sg, sb, 98);
    let far_olympus_y: f32 = if is_title {
        mtn_peak.get_y() + vp_h * 0.14
    } else {
        (sun_y + disc_r * 1.55).max(horizon_y - m_h * 0.66)
    };
    let far_plat: f32 = (half_s * 0.045).clamp(10.0, 26.0);
    let title_citadel_x: f32 = focal_x + half_s * 0.36;
    let title_citadel_y: f32 = vp_h * 0.27;
    let far_pts: [Point; 14] = if is_title {
        [
            Point::new(-24.0, horizon_y - m_h * 0.24),
            Point::new(focal_x - half_s * 0.92, horizon_y - m_h * 0.68),
            Point::new(focal_x - half_s * 0.72, horizon_y - m_h * 0.96),
            Point::new(focal_x - half_s * 0.54, horizon_y - m_h * 0.56),
            Point::new(focal_x - half_s * 0.34, horizon_y - m_h * 0.22),
            Point::new(focal_x - half_s * 0.14, horizon_y - m_h * 0.38),
            Point::new(focal_x, far_olympus_y + m_h * 0.26),
            Point::new(focal_x + half_s * 0.20, horizon_y - m_h * 0.42),
            Point::new(title_citadel_x - far_plat * 1.15, title_citadel_y),
            Point::new(title_citadel_x + far_plat * 1.15, title_citadel_y),
            Point::new(focal_x + half_s * 0.62, horizon_y - m_h * 0.56),
            Point::new(focal_x + half_s * 0.80, horizon_y - m_h * 0.88),
            Point::new(focal_x + half_s * 0.96, horizon_y - m_h * 0.52),
            Point::new(vp_w + 24.0, horizon_y - m_h * 0.22),
        ]
    } else {
        [
            Point::new(-24.0, horizon_y - m_h * 0.24),
            Point::new(focal_x - half_s * 0.92, horizon_y - m_h * 0.66),
            Point::new(focal_x - half_s * 0.72, horizon_y - m_h * 0.94),
            Point::new(focal_x - half_s * 0.54, horizon_y - m_h * 0.56),
            Point::new(focal_x - half_s * 0.36, horizon_y - m_h * 0.22),
            Point::new(focal_x - half_s * 0.16, horizon_y - m_h * 0.42),
            Point::new(focal_x - far_plat, far_olympus_y),
            Point::new(focal_x + far_plat, far_olympus_y),
            Point::new(focal_x + half_s * 0.18, horizon_y - m_h * 0.44),
            Point::new(focal_x + half_s * 0.38, horizon_y - m_h * 0.24),
            Point::new(focal_x + half_s * 0.58, horizon_y - m_h * 0.62),
            Point::new(focal_x + half_s * 0.78, horizon_y - m_h * 0.96),
            Point::new(focal_x + half_s * 0.96, horizon_y - m_h * 0.58),
            Point::new(vp_w + 24.0, horizon_y - m_h * 0.26),
        ]
    };
    draw_ridge_range(ctx, &far_pts, vp_h, far_col, far_rim, 1.25);
    if is_title {
        draw_greek_temple_silhouette(
            ctx,
            Point::new(title_citadel_x, title_citadel_y + 2.0),
            (vp_w * 0.042).clamp(36.0, 58.0),
            far_col,
            Color::rgba(255, 236, 166, 224),
        );
    }
    let far_cloud_cnt: usize = match quality {
        GraphicsQuality::High => 5,
        GraphicsQuality::Medium => 3,
        GraphicsQuality::Low => 2,
    };
    let far_cloud_tint: Color = Color::rgba(
        ((mid_rgb.0 * 0.44 + sun_rgb.0 * 0.56) as u8).max(88),
        ((mid_rgb.1 * 0.44 + sun_rgb.1 * 0.56) as u8).max(82),
        ((mid_rgb.2 * 0.52 + sun_rgb.2 * 0.48) as u8).max(96),
        if alt_t >= 0.40 { 138 } else { 88 },
    );
    let cloud_span: f32 = half_s * 2.4 + 220.0;
    let cloud_origin_x: f32 = focal_x - half_s * 1.2 - 110.0;
    for c_idx in 0..far_cloud_cnt {
        let speed: f32 = 5.0 + (c_idx % 3) as f32 * 2.2;
        let cx: f32 = cloud_origin_x
            + ((anim_time * speed + c_idx as f32 * (cloud_span / far_cloud_cnt as f32))
                % cloud_span);
        let cy: f32 = horizon_y - m_h * (0.28 - (c_idx % 2) as f32 * 0.24);
        let cw: f32 = (half_s * 0.46).clamp(115.0, 290.0);
        let ch: f32 = cw * 0.46;
        draw_painterly_cloud(
            ctx,
            icons,
            c_idx as u32,
            Point::new(cx, cy),
            (cw, ch),
            far_cloud_tint,
        );
    }
    if (0.44..0.82).contains(&alt_t) {
        let eagle_cnt: usize = match quality {
            GraphicsQuality::High => 4,
            GraphicsQuality::Medium => 3,
            GraphicsQuality::Low => 1,
        };
        let eagle_col: Color = Color::rgba(22, 28, 48, 224);
        let e_span: f32 = half_s * 2.2 + 80.0;
        let e_origin: f32 = focal_x - half_s * 1.1 - 40.0;
        for idx in 0..eagle_cnt {
            let fidx: f32 = idx as f32;
            let ex: f32 = e_origin
                + ((anim_time * (22.0 + fidx * 7.5) + fidx * (e_span / eagle_cnt as f32)) % e_span);
            let ey: f32 = stage_top
                + stage_h * (0.22 + (idx % 3) as f32 * 0.09)
                + (anim_time * 0.95 + fidx * 2.1).sin() * 10.0;
            let span: f32 = (ref_dim * 0.036).clamp(13.0, 22.0);
            draw_soaring_eagle(
                ctx,
                Point::new(ex, ey),
                span,
                anim_time * (3.6 + fidx * 0.4) + fidx * 1.9,
                eagle_col,
            );
        }
    }
    let mid_rgb_fill: (f32, f32, f32) = lerp_rgb(mid_rgb, (14.0, 17.0, 32.0), 0.72);
    let mid_col: Color = Color::rgb(
        mid_rgb_fill.0.clamp(0.0, 255.0) as u8,
        mid_rgb_fill.1.clamp(0.0, 255.0) as u8,
        mid_rgb_fill.2.clamp(0.0, 255.0) as u8,
    );
    let mid_rim: Color = Color::rgba(sr, sg, sb, 148);
    let acrop_l_x: f32 = focal_x - half_s * 0.58;
    let acrop_r_x: f32 = focal_x + half_s * 0.59;
    let acrop_l_y: f32 = horizon_y + m_h * 0.02;
    let acrop_r_y: f32 = horizon_y - m_h * 0.04;
    let plat_w: f32 = (half_s * 0.14).clamp(28.0, 74.0);
    let mid_pts: [Point; 15] = [
        Point::new(-24.0, horizon_y + m_h * 0.34),
        Point::new(focal_x - half_s * 0.92, horizon_y + m_h * 0.14),
        Point::new(acrop_l_x - plat_w, acrop_l_y),
        Point::new(acrop_l_x + plat_w, acrop_l_y),
        Point::new(focal_x - half_s * 0.32, horizon_y + m_h * 0.36),
        Point::new(focal_x - half_s * 0.16, horizon_y + m_h * 0.24),
        Point::new(focal_x, horizon_y + m_h * 0.46),
        Point::new(focal_x + half_s * 0.17, horizon_y + m_h * 0.28),
        Point::new(focal_x + half_s * 0.33, horizon_y + m_h * 0.38),
        Point::new(acrop_r_x - plat_w, acrop_r_y),
        Point::new(acrop_r_x + plat_w, acrop_r_y),
        Point::new(focal_x + half_s * 0.84, horizon_y + m_h * 0.12),
        Point::new(focal_x + half_s * 0.98, horizon_y + m_h * 0.24),
        Point::new(vp_w + 10.0, horizon_y + m_h * 0.34),
        Point::new(vp_w + 24.0, horizon_y + m_h * 0.36),
    ];
    draw_ridge_range(ctx, &mid_pts, vp_h, mid_col, mid_rim, 1.45);
    let temple_rim: Color = Color::rgba(sr, sg, sb, 208);
    let temple_w: f32 = (half_s * 0.15).clamp(38.0, 92.0);
    draw_greek_temple_silhouette(
        ctx,
        Point::new(acrop_l_x, acrop_l_y + 1.5),
        temple_w,
        mid_col,
        temple_rim,
    );
    draw_marble_ruin_silhouette(
        ctx,
        Point::new(acrop_r_x, acrop_r_y + 1.5),
        (temple_w / 78.0).clamp(0.58, 1.22),
        mid_col,
        temple_rim,
    );
    if alt_t < 0.36 {
        let lava_k: f32 = (1.0 - alt_t / 0.36).clamp(0.0, 1.0);
        let lava_pulse: f32 = (0.5 + (anim_time * 2.5).sin() * 0.5) * lava_k;
        draw_radial_glow(
            ctx,
            icons,
            Point::new(focal_x - half_s * 0.36, horizon_y + m_h * 0.12),
            half_s * 0.54,
            Color::rgba(255, 92, 28, (lava_k * 124.0) as u8),
        );
        draw_radial_glow(
            ctx,
            icons,
            Point::new(focal_x + half_s * 0.32, horizon_y - m_h * 0.18),
            half_s * 0.42,
            Color::rgba(255, 108, 36, (lava_k * 96.0) as u8),
        );
        let river_l: [Point; 5] = [
            Point::new(focal_x - half_s * 0.72, horizon_y - m_h * 0.72),
            Point::new(focal_x - half_s * 0.64, horizon_y - m_h * 0.32),
            Point::new(focal_x - half_s * 0.74, acrop_l_y + 12.0),
            Point::new(focal_x - half_s * 0.52, horizon_y + m_h * 0.34),
            Point::new(focal_x - half_s * 0.64, horizon_y + m_h * 0.64),
        ];
        let river_r: [Point; 5] = [
            Point::new(focal_x - half_s * 0.38, acrop_l_y + 6.0),
            Point::new(focal_x - half_s * 0.30, horizon_y + m_h * 0.24),
            Point::new(focal_x - half_s * 0.40, horizon_y + m_h * 0.48),
            Point::new(focal_x - half_s * 0.26, horizon_y + m_h * 0.70),
            Point::new(focal_x - half_s * 0.34, vp_h + 6.0),
        ];
        let river_far_r: [Point; 4] = [
            Point::new(focal_x + half_s * 0.74, horizon_y - m_h * 0.78),
            Point::new(focal_x + half_s * 0.64, horizon_y - m_h * 0.44),
            Point::new(focal_x + half_s * 0.70, acrop_r_y + 8.0),
            Point::new(focal_x + half_s * 0.54, horizon_y + m_h * 0.24),
        ];
        draw_volcanic_magma_river(ctx, &river_l, 4.6 * lava_k.max(0.65), lava_pulse);
        draw_volcanic_magma_river(ctx, &river_r, 4.2 * lava_k.max(0.60), lava_pulse);
        draw_volcanic_magma_river(ctx, &river_far_r, 4.0 * lava_k.max(0.60), lava_pulse);
    }
    if (0.22..0.56).contains(&alt_t) || weather == WeatherKind::SolarGale {
        let dust_k: f32 = if weather == WeatherKind::SolarGale {
            0.9
        } else {
            (1.0 - ((alt_t - 0.38).abs() / 0.18)).clamp(0.0, 1.0)
        };
        let streak_cnt: usize = match quality {
            GraphicsQuality::High => 8,
            GraphicsQuality::Medium => 5,
            GraphicsQuality::Low => 3,
        };
        let d_span: f32 = half_s * 2.4 + 180.0;
        let d_origin: f32 = focal_x - half_s * 1.2 - 90.0;
        for idx in 0..streak_cnt {
            let fidx: f32 = idx as f32;
            let sx: f32 =
                d_origin + ((anim_time * (76.0 + (idx % 3) as f32 * 28.0) + fidx * 163.0) % d_span);
            let sy: f32 = stage_top + stage_h * (0.28 + (idx % 5) as f32 * 0.12);
            let len: f32 = 72.0 + (idx % 4) as f32 * 28.0;
            ctx.draw_line(
                Point::new(sx, sy),
                Point::new(sx + len, sy - len * 0.16),
                1.6,
                Color::rgba(255, 182, 98, (dust_k * 44.0) as u8),
            );
        }
    }
    let fg_rgb_fill: (f32, f32, f32) = lerp_rgb(mid_rgb, (10.0, 13.0, 24.0), 0.88);
    let fg_col: Color = Color::rgb(
        fg_rgb_fill.0.clamp(0.0, 255.0) as u8,
        fg_rgb_fill.1.clamp(0.0, 255.0) as u8,
        fg_rgb_fill.2.clamp(0.0, 255.0) as u8,
    );
    let fg_rim: Color = Color::rgba(sr, sg, sb, 96);
    let fg_pts: [Point; 9] = [
        Point::new(-24.0, horizon_y + m_h * 0.72),
        Point::new(focal_x - half_s * 0.86, horizon_y + m_h * 0.56),
        Point::new(focal_x - half_s * 0.52, horizon_y + m_h * 0.82),
        Point::new(focal_x - half_s * 0.22, horizon_y + m_h * 1.06),
        Point::new(focal_x, horizon_y + m_h * 1.18),
        Point::new(focal_x + half_s * 0.24, horizon_y + m_h * 1.02),
        Point::new(focal_x + half_s * 0.58, horizon_y + m_h * 0.78),
        Point::new(focal_x + half_s * 0.88, horizon_y + m_h * 0.54),
        Point::new(vp_w + 24.0, horizon_y + m_h * 0.70),
    ];
    draw_ridge_range(ctx, &fg_pts, vp_h, fg_col, fg_rim, 1.1);
    let fg_cloud_cnt: usize = match quality {
        GraphicsQuality::High => 4,
        GraphicsQuality::Medium => 3,
        GraphicsQuality::Low => 2,
    };
    let fg_cloud_alpha: u8 = if alt_t >= 0.36 {
        (74.0 + ((alt_t - 0.36) / 0.64).clamp(0.0, 1.0) * 68.0) as u8
    } else {
        52
    };
    let fg_cloud_tint: Color = Color::rgba(
        ((mid_rgb.0 * 0.44 + sun_rgb.0 * 0.56) as u8).max(76),
        ((mid_rgb.1 * 0.44 + sun_rgb.1 * 0.56) as u8).max(72),
        ((mid_rgb.2 * 0.52 + sun_rgb.2 * 0.48) as u8).max(86),
        fg_cloud_alpha,
    );
    for c_idx in 0..fg_cloud_cnt {
        let speed: f32 = 9.0 + (c_idx % 3) as f32 * 3.8;
        let cx: f32 = cloud_origin_x
            + ((anim_time * speed + c_idx as f32 * (cloud_span / fg_cloud_cnt as f32))
                % cloud_span);
        let cy: f32 = horizon_y + m_h * (0.58 + (c_idx % 2) as f32 * 0.22);
        let cw: f32 = (half_s * 0.52).clamp(130.0, 340.0);
        let ch: f32 = cw * 0.44;
        draw_painterly_cloud(
            ctx,
            icons,
            (c_idx + 1) as u32,
            Point::new(cx, cy),
            (cw, ch),
            fg_cloud_tint,
        );
    }
    let mote_count: usize = match quality {
        GraphicsQuality::High => 22,
        GraphicsQuality::Medium => 14,
        GraphicsQuality::Low => 8,
    };
    let is_ember_zone: bool = alt_t < 0.42 || weather == WeatherKind::AshStorm;
    for idx in 0..mote_count {
        let fidx: f32 = idx as f32;
        let mx: f32 = star_min_x
            + ((fidx * 167.1 + anim_time * (20.0 + (idx % 4) as f32 * 8.0)) % star_span_x);
        let my: f32 = stage_top
            + (stage_h
                - ((fidx * 97.7 + anim_time * (32.0 + (idx % 3) as f32 * 14.0))
                    % stage_h.max(60.0)));
        let alpha: u8 = (76.0 + (anim_time * 3.4 + fidx).sin().abs() * 148.0) as u8;
        let col: Color = if is_ember_zone {
            if idx % 3 == 0 {
                Color::rgba(255, 212, 108, alpha)
            } else {
                Color::rgba(255, 118, 48, alpha)
            }
        } else if is_eclipse {
            Color::rgba(218, 198, 255, alpha)
        } else {
            Color::rgba(255, 236, 148, alpha)
        };
        let m_rad: f32 = 1.35 + (idx % 3) as f32 * 0.55;
        ctx.fill_circle(Point::new(mx, my), m_rad, col);
        if is_ember_zone && idx % 2 == 0 {
            ctx.draw_line(
                Point::new(mx, my),
                Point::new(mx - 3.5, my + 5.5),
                1.0,
                Color::rgba(255, 118, 48, alpha / 2),
            );
        }
    }
}

/// Draws a sculpted tapered anatomical limb segment connecting `p0` (radius `r0`) to `p1` (radius `r1`).
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Segment start joint coordinate.
/// - `Point` - Segment end joint coordinate.
/// - `f32` - Half-width at start joint.
/// - `f32` - Half-width at end joint.
/// - `Color` - Limb fill color.
fn draw_tapered_limb(
    ctx: &mut GameRenderContext<'_>,
    p0: Point,
    p1: Point,
    r0: f32,
    r1: f32,
    color: Color,
) {
    let dx: f32 = p1.get_x() - p0.get_x();
    let dy: f32 = p1.get_y() - p0.get_y();
    let len: f32 = dx.hypot(dy).max(1e-4);
    let px: f32 = -dy / len;
    let py: f32 = dx / len;
    let a0: Point = Point::new(p0.get_x() + px * r0, p0.get_y() + py * r0);
    let b0: Point = Point::new(p0.get_x() - px * r0, p0.get_y() - py * r0);
    let a1: Point = Point::new(p1.get_x() + px * r1, p1.get_y() + py * r1);
    let b1: Point = Point::new(p1.get_x() - px * r1, p1.get_y() - py * r1);
    ctx.fill_triangle(a0, a1, b1, color);
    ctx.fill_triangle(a0, b1, b0, color);
    ctx.fill_circle(p0, r0, color);
    ctx.fill_circle(p1, r1, color);
}

/// Draws the expressive, articulated classical-sculpture athletic Sisyphus figure leaning dynamically into the sculpted boulder with flowing multi-segment crimson/gold cloak and glowing rim-light contour.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Center of the boulder on the ramp.
/// - `f32` - Boulder radius in logical pixels.
/// - `f32` - Slope incline angle in radians.
/// - `&StoneVisual` - Live boulder, exertion, and animation parameters.
fn draw_sisyphus_figure(
    ctx: &mut GameRenderContext<'_>,
    center: Point,
    rad: f32,
    slope_rad: f32,
    vis: &StoneVisual,
) {
    let tx: f32 = slope_rad.cos();
    let ty: f32 = -slope_rad.sin();
    let nx: f32 = -slope_rad.sin();
    let ny: f32 = -slope_rad.cos();
    let scale: f32 = (rad / 56.0).clamp(0.58, 1.38);
    let steep_t: f32 = ((vis.get_slope_deg() - 18.0) / 20.0).clamp(0.0, 1.0);
    let foot_dist: f32 = rad * (1.56 - steep_t * 0.18);
    let ground_cx: f32 = center.get_x() - nx * (rad * 0.94);
    let ground_cy: f32 = center.get_y() - ny * (rad * 0.94);
    let base_x: f32 = ground_cx - tx * foot_dist;
    let base_y: f32 = ground_cy - ty * foot_dist;
    let stride_s: f32 = vis.get_stride_anim().sin();
    let stride_c: f32 = vis.get_stride_anim().cos();
    let exert: f32 = (vis.get_kick() * 0.62
        + if vis.get_in_surge() { 0.40 } else { 0.0 }
        + ((vis.get_slope_deg() - 18.0) / 22.0).clamp(0.0, 0.42))
    .clamp(0.0, 1.0);
    let brace_crouch: f32 = if vis.get_rollback_active() {
        0.78
    } else {
        1.0 - exert * 0.11
    };
    let lunge: f32 = vis.get_kick() * 4.4 * scale;
    let bob: f32 = stride_c.abs() * 2.2 * scale;
    let hip: Point = Point::new(
        base_x
            + tx * ((10.5 + exert * 4.5) * scale + lunge * 0.35)
            + nx * (28.5 * scale * brace_crouch + bob),
        base_y
            + ty * ((10.5 + exert * 4.5) * scale + lunge * 0.35)
            + ny * (28.5 * scale * brace_crouch + bob),
    );
    let waist: Point = Point::new(
        hip.get_x() + tx * (10.5 * scale) + nx * (9.5 * scale * brace_crouch),
        hip.get_y() + ty * (10.5 * scale) + ny * (9.5 * scale * brace_crouch),
    );
    let shoulder: Point = Point::new(
        hip.get_x()
            + tx * ((24.5 + exert * 5.8) * scale + lunge * 0.6)
            + nx * ((22.0 - exert * 2.0) * scale * brace_crouch),
        hip.get_y()
            + ty * ((24.5 + exert * 5.8) * scale + lunge * 0.6)
            + ny * ((22.0 - exert * 2.0) * scale * brace_crouch),
    );
    let chest_front: Point = Point::new(
        shoulder.get_x() + tx * (5.2 * scale) - nx * (8.4 * scale),
        shoulder.get_y() + ty * (5.2 * scale) - ny * (8.4 * scale),
    );
    let neck: Point = Point::new(
        shoulder.get_x() + tx * (5.0 * scale) + nx * (5.0 * scale),
        shoulder.get_y() + ty * (5.0 * scale) + ny * (5.0 * scale),
    );
    let head: Point = Point::new(
        neck.get_x() + tx * (4.6 * scale) + nx * (5.4 * scale),
        neck.get_y() + ty * (4.6 * scale) + ny * (5.4 * scale),
    );
    let hand_near: Point = Point::new(
        center.get_x() - tx * (rad * 0.92) + nx * (rad * 0.03),
        center.get_y() - ty * (rad * 0.92) + ny * (rad * 0.03),
    );
    let hand_far: Point = Point::new(
        center.get_x() - tx * (rad * 0.91) - nx * (rad * 0.14),
        center.get_y() - ty * (rad * 0.91) - ny * (rad * 0.14),
    );
    let elbow_bend: f32 = (6.8 - vis.get_kick() * 3.2) * scale;
    let elbow_near: Point = Point::new(
        (shoulder.get_x() + hand_near.get_x()) * 0.5 - nx * elbow_bend,
        (shoulder.get_y() + hand_near.get_y()) * 0.5 - ny * elbow_bend,
    );
    let elbow_far: Point = Point::new(
        (shoulder.get_x() + hand_far.get_x()) * 0.5 - nx * (elbow_bend * 1.15) + tx * (2.5 * scale),
        (shoulder.get_y() + hand_far.get_y()) * 0.5 - ny * (elbow_bend * 1.15) + ty * (2.5 * scale),
    );
    let f_stride: f32 = (14.5 + stride_s * 7.8) * scale;
    let b_stride: f32 = (-13.0 - stride_s * 6.8) * scale;
    let sole_lift: f32 = 2.0 * scale;
    let foot_front: Point = Point::new(
        base_x + tx * f_stride + nx * sole_lift,
        base_y + ty * f_stride + ny * sole_lift,
    );
    let foot_back: Point = Point::new(
        base_x + tx * b_stride + nx * sole_lift,
        base_y + ty * b_stride + ny * sole_lift,
    );
    let knee_front: Point = Point::new(
        (hip.get_x() + foot_front.get_x()) * 0.5
            + tx * ((10.5 + stride_c.max(0.0) * 3.2) * scale)
            + nx * (4.6 * scale),
        (hip.get_y() + foot_front.get_y()) * 0.5
            + ty * ((10.5 + stride_c.max(0.0) * 3.2) * scale)
            + ny * (4.6 * scale),
    );
    let knee_back: Point = Point::new(
        (hip.get_x() + foot_back.get_x()) * 0.5
            + tx * ((6.5 - stride_c.min(0.0) * 2.8) * scale)
            + nx * (3.8 * scale),
        (hip.get_y() + foot_back.get_y()) * 0.5
            + ty * ((6.5 - stride_c.min(0.0) * 2.8) * scale)
            + ny * (3.8 * scale),
    );
    let rim_col: Color = if vis.get_rollback_active() {
        Color::rgba(255, 118, 96, 245)
    } else if vis.get_in_surge() {
        Color::rgba(164, 242, 255, 248)
    } else if vis.get_in_flow() {
        Color::rgba(255, 238, 166, 242)
    } else {
        Color::rgba(246, 212, 148, 224)
    };
    let skin_far: Color = Color::rgba(102, 64, 48, 255);
    let skin_main: Color = Color::rgba(154, 98, 68, 255);
    let skin_hi: Color = Color::rgba(218, 162, 112, 255);
    let tunic_lit: Color = Color::rgba(236, 224, 198, 255);
    let tunic_shade: Color = Color::rgba(176, 158, 130, 255);
    let hair_col: Color = Color::rgba(36, 24, 22, 255);
    let sandal_dark: Color = Color::rgba(72, 44, 28, 255);
    let sandal_strap: Color = Color::rgba(222, 182, 102, 244);
    ctx.draw_line(
        Point::new(
            foot_back.get_x() - tx * 4.5 * scale,
            foot_back.get_y() - ty * 4.5 * scale,
        ),
        Point::new(
            foot_front.get_x() + tx * 8.5 * scale,
            foot_front.get_y() + ty * 8.5 * scale,
        ),
        4.6 * scale,
        Color::rgba(2, 4, 10, 156),
    );
    let wind_freq: f32 = if vis.get_in_surge() {
        14.0
    } else if vis.get_rollback_active() {
        12.0
    } else {
        6.8
    };
    let cloak_segs: usize = 6;
    let cloak_len: f32 = (54.0 + exert * 14.0) * scale;
    let clasp_pt: Point = Point::new(
        shoulder.get_x() - tx * (1.2 * scale) + nx * (4.6 * scale),
        shoulder.get_y() - ty * (1.2 * scale) + ny * (4.6 * scale),
    );
    let cloak_base_l: Point = Point::new(
        waist.get_x() - tx * (4.0 * scale) + nx * (2.5 * scale),
        waist.get_y() - ty * (4.0 * scale) + ny * (2.5 * scale),
    );
    let mut upper_pts: [Point; 7] = [clasp_pt; 7];
    let mut lower_pts: [Point; 7] = [cloak_base_l; 7];
    for idx in 1..=cloak_segs {
        let u: f32 = idx as f32 / cloak_segs as f32;
        let wave1: f32 = (vis.get_anim_time() * wind_freq - u * 4.2).sin() * (8.5 * u * scale);
        let wave2: f32 =
            (vis.get_anim_time() * wind_freq * 1.6 - u * 6.8).cos() * (3.2 * u * scale);
        let lift: f32 = (5.0 * u + wave1 + wave2) * if vis.get_in_surge() { 1.18 } else { 1.0 };
        let drop_w: f32 = (17.5 - u * 6.2) * scale;
        let ux: f32 = clasp_pt.get_x() - tx * (cloak_len * u) + nx * lift;
        let uy: f32 = clasp_pt.get_y() - ty * (cloak_len * u) + ny * lift;
        upper_pts[idx] = Point::new(ux, uy);
        lower_pts[idx] = Point::new(
            ux - nx * drop_w + tx * (2.8 * u * scale),
            uy - ny * drop_w + ty * (2.8 * u * scale),
        );
    }
    let cloak_inner: Color = if vis.get_rollback_active() {
        Color::rgba(148, 24, 24, 248)
    } else if vis.get_in_surge() {
        Color::rgba(186, 110, 22, 248)
    } else {
        Color::rgba(128, 24, 28, 248)
    };
    let cloak_main: Color = if vis.get_rollback_active() {
        Color::rgba(232, 54, 46, 252)
    } else if vis.get_in_surge() {
        Color::rgba(255, 198, 66, 252)
    } else if vis.get_in_flow() {
        Color::rgba(228, 86, 42, 252)
    } else {
        Color::rgba(198, 44, 42, 252)
    };
    let cloak_trim: Color = if vis.get_in_surge() {
        Color::rgba(216, 248, 255, 250)
    } else {
        Color::rgba(255, 226, 134, 248)
    };
    for idx in 0..cloak_segs {
        let u0: Point = upper_pts[idx];
        let u1: Point = upper_pts[idx + 1];
        let l0: Point = lower_pts[idx];
        let l1: Point = lower_pts[idx + 1];
        let m0: Point = Point::new(
            (u0.get_x() + l0.get_x()) * 0.5,
            (u0.get_y() + l0.get_y()) * 0.5,
        );
        let m1: Point = Point::new(
            (u1.get_x() + l1.get_x()) * 0.5,
            (u1.get_y() + l1.get_y()) * 0.5,
        );
        ctx.fill_triangle(m0, m1, l1, cloak_inner);
        ctx.fill_triangle(m0, l1, l0, cloak_inner);
        ctx.fill_triangle(u0, u1, m1, cloak_main);
        ctx.fill_triangle(u0, m1, m0, cloak_main);
        ctx.draw_line(u0, u1, 2.0, cloak_trim);
        ctx.draw_line(l0, l1, 1.3, Color::rgba(255, 212, 118, 192));
    }
    draw_tapered_limb(ctx, hip, knee_back, 7.6 * scale, 5.4 * scale, skin_far);
    draw_tapered_limb(
        ctx,
        knee_back,
        foot_back,
        5.2 * scale,
        3.4 * scale,
        skin_far,
    );
    draw_tapered_limb(ctx, shoulder, elbow_far, 5.4 * scale, 4.1 * scale, skin_far);
    draw_tapered_limb(ctx, elbow_far, hand_far, 4.0 * scale, 3.2 * scale, skin_far);
    let sh_top: Point = Point::new(
        shoulder.get_x() + nx * 7.8 * scale - tx * 2.4 * scale,
        shoulder.get_y() + ny * 7.8 * scale - ty * 2.4 * scale,
    );
    let hip_top: Point = Point::new(
        hip.get_x() + nx * 6.8 * scale - tx * 3.0 * scale,
        hip.get_y() + ny * 6.8 * scale - ty * 3.0 * scale,
    );
    let hip_bot: Point = Point::new(
        hip.get_x() - nx * 6.2 * scale + tx * 3.2 * scale,
        hip.get_y() - ny * 6.2 * scale + ty * 3.2 * scale,
    );
    let skirt_back: Point = Point::new(
        hip.get_x() - tx * 5.6 * scale - nx * 5.2 * scale,
        hip.get_y() - ty * 5.6 * scale - ny * 5.2 * scale,
    );
    let skirt_front: Point = Point::new(
        hip.get_x() + tx * 7.4 * scale - nx * 5.2 * scale,
        hip.get_y() + ty * 7.4 * scale - ny * 5.2 * scale,
    );
    ctx.fill_triangle(sh_top, chest_front, hip_bot, tunic_shade);
    ctx.fill_triangle(sh_top, hip_bot, hip_top, tunic_lit);
    ctx.fill_triangle(hip_top, hip_bot, skirt_front, tunic_lit);
    ctx.fill_triangle(hip_top, skirt_front, skirt_back, tunic_shade);
    ctx.draw_line(
        skirt_back,
        skirt_front,
        1.3 * scale,
        Color::rgba(226, 188, 108, 220),
    );
    ctx.draw_line(
        Point::new(
            waist.get_x() + nx * 6.4 * scale,
            waist.get_y() + ny * 6.4 * scale,
        ),
        Point::new(
            waist.get_x() - nx * 5.8 * scale,
            waist.get_y() - ny * 5.8 * scale,
        ),
        3.4 * scale,
        Color::rgba(198, 46, 42, 248),
    );
    ctx.draw_line(
        Point::new(
            waist.get_x() + nx * 6.0 * scale,
            waist.get_y() + ny * 6.0 * scale,
        ),
        Point::new(
            waist.get_x() - nx * 5.4 * scale,
            waist.get_y() - ny * 5.4 * scale,
        ),
        1.4 * scale,
        Color::rgba(255, 224, 118, 250),
    );
    draw_tapered_limb(ctx, hip, knee_front, 8.0 * scale, 5.6 * scale, skin_main);
    draw_tapered_limb(
        ctx,
        knee_front,
        foot_front,
        5.4 * scale,
        3.6 * scale,
        skin_main,
    );
    ctx.draw_line(
        Point::new(
            hip.get_x() + nx * 4.0 * scale,
            hip.get_y() + ny * 4.0 * scale,
        ),
        Point::new(
            knee_front.get_x() + nx * 3.0 * scale,
            knee_front.get_y() + ny * 3.0 * scale,
        ),
        2.0 * scale,
        skin_hi,
    );
    ctx.draw_line(
        Point::new(
            knee_front.get_x() + tx * 2.2 * scale,
            knee_front.get_y() + ty * 2.2 * scale,
        ),
        Point::new(
            foot_front.get_x() + tx * 1.8 * scale,
            foot_front.get_y() + ty * 1.8 * scale,
        ),
        1.6 * scale,
        skin_hi,
    );
    draw_tapered_limb(
        ctx,
        shoulder,
        elbow_near,
        6.2 * scale,
        4.6 * scale,
        skin_main,
    );
    draw_tapered_limb(
        ctx,
        elbow_near,
        hand_near,
        4.5 * scale,
        3.5 * scale,
        skin_main,
    );
    ctx.draw_line(
        Point::new(
            shoulder.get_x() + nx * 3.6 * scale,
            shoulder.get_y() + ny * 3.6 * scale,
        ),
        Point::new(
            elbow_near.get_x() + nx * 2.8 * scale,
            elbow_near.get_y() + ny * 2.8 * scale,
        ),
        1.8 * scale,
        skin_hi,
    );
    ctx.draw_line(
        Point::new(
            elbow_near.get_x() + nx * 2.4 * scale,
            elbow_near.get_y() + ny * 2.4 * scale,
        ),
        Point::new(
            hand_near.get_x() + nx * 2.0 * scale,
            hand_near.get_y() + ny * 2.0 * scale,
        ),
        1.5 * scale,
        skin_hi,
    );
    ctx.fill_circle(clasp_pt, 3.2 * scale, Color::rgba(255, 224, 114, 255));
    ctx.draw_line(hip_top, sh_top, 1.8 * scale, rim_col);
    draw_tapered_limb(ctx, shoulder, neck, 5.2 * scale, 4.4 * scale, skin_main);
    ctx.fill_circle(head, 8.2 * scale, skin_main);
    ctx.fill_triangle(
        Point::new(
            head.get_x() + tx * 5.2 * scale + nx * 1.6 * scale,
            head.get_y() + ty * 5.2 * scale + ny * 1.6 * scale,
        ),
        Point::new(
            head.get_x() + tx * 9.8 * scale - nx * 0.8 * scale,
            head.get_y() + ty * 9.8 * scale - ny * 0.8 * scale,
        ),
        Point::new(
            head.get_x() + tx * 4.2 * scale - nx * 5.4 * scale,
            head.get_y() + ty * 4.2 * scale - ny * 5.4 * scale,
        ),
        skin_hi,
    );
    ctx.fill_circle(
        Point::new(
            head.get_x() - tx * 2.2 * scale + nx * 2.6 * scale,
            head.get_y() - ty * 2.2 * scale + ny * 2.6 * scale,
        ),
        6.8 * scale,
        hair_col,
    );
    let band_a: Point = Point::new(
        head.get_x() + tx * 5.4 * scale + nx * 3.8 * scale,
        head.get_y() + ty * 5.4 * scale + ny * 3.8 * scale,
    );
    let band_b: Point = Point::new(
        head.get_x() - tx * 6.2 * scale + nx * 2.0 * scale,
        head.get_y() - ty * 6.2 * scale + ny * 2.0 * scale,
    );
    ctx.draw_line(band_a, band_b, 2.0 * scale, Color::rgba(255, 224, 114, 248));
    let rib_wave: f32 = (vis.get_anim_time() * (wind_freq + 2.2)).sin() * 2.8 * scale;
    let rib_mid: Point = Point::new(
        band_b.get_x() - tx * 5.5 * scale - nx * (1.0 * scale - rib_wave * 0.4),
        band_b.get_y() - ty * 5.5 * scale - ny * (1.0 * scale - rib_wave * 0.4),
    );
    let rib_tip: Point = Point::new(
        rib_mid.get_x() - tx * 5.2 * scale - nx * (1.8 * scale - rib_wave * 0.6),
        rib_mid.get_y() - ty * 5.2 * scale - ny * (1.8 * scale - rib_wave * 0.6),
    );
    ctx.draw_line(band_b, rib_mid, 1.4 * scale, Color::rgba(242, 188, 86, 222));
    ctx.draw_line(
        rib_mid,
        rib_tip,
        1.0 * scale,
        Color::rgba(222, 112, 62, 196),
    );
    let front_toe: Point = Point::new(
        foot_front.get_x() + tx * 8.2 * scale - nx * 0.8 * scale,
        foot_front.get_y() + ty * 8.2 * scale - ny * 0.8 * scale,
    );
    let back_toe: Point = Point::new(
        foot_back.get_x() + tx * 7.4 * scale - nx * 0.8 * scale,
        foot_back.get_y() + ty * 7.4 * scale - ny * 0.8 * scale,
    );
    ctx.draw_line(
        Point::new(
            foot_front.get_x() - tx * 2.4 * scale,
            foot_front.get_y() - ty * 2.4 * scale,
        ),
        front_toe,
        3.4 * scale,
        sandal_dark,
    );
    ctx.draw_line(foot_front, front_toe, 1.3 * scale, sandal_strap);
    ctx.draw_line(
        Point::new(
            foot_back.get_x() - tx * 2.0 * scale,
            foot_back.get_y() - ty * 2.0 * scale,
        ),
        back_toe,
        3.0 * scale,
        sandal_dark,
    );
    ctx.draw_line(foot_back, back_toe, 1.2 * scale, sandal_strap);
}

/// Renders one 3D-foreshortened carved ancient Greek runic glyph (`Ω`, `Σ`, `Δ`, `Φ`, `Ψ`, `Λ`) on the rolling boulder surface.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `usize` - Glyph index `0..6`.
/// - `Point` - Projected glyph center on the boulder hemisphere.
/// - `(f32, f32)` - `(horizontal_scale, vertical_scale)` incorporating spherical foreshortening.
/// - `f32` - Stroke thickness.
/// - `Color` - Luminous rune glow color.
fn draw_boulder_rune_glyph(
    ctx: &mut GameRenderContext<'_>,
    glyph_idx: usize,
    center: Point,
    scale_xy: (f32, f32),
    width: f32,
    color: Color,
) {
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let sx: f32 = scale_xy.0;
    let sy: f32 = scale_xy.1;
    match glyph_idx % 6 {
        0 => {
            ctx.draw_line(
                Point::new(cx - 0.90 * sx, cy + 0.80 * sy),
                Point::new(cx - 0.35 * sx, cy + 0.80 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx + 0.35 * sx, cy + 0.80 * sy),
                Point::new(cx + 0.90 * sx, cy + 0.80 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.35 * sx, cy + 0.80 * sy),
                Point::new(cx - 0.78 * sx, cy + 0.05 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.78 * sx, cy + 0.05 * sy),
                Point::new(cx - 0.45 * sx, cy - 0.78 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.45 * sx, cy - 0.78 * sy),
                Point::new(cx + 0.45 * sx, cy - 0.78 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx + 0.45 * sx, cy - 0.78 * sy),
                Point::new(cx + 0.78 * sx, cy + 0.05 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx + 0.78 * sx, cy + 0.05 * sy),
                Point::new(cx + 0.35 * sx, cy + 0.80 * sy),
                width,
                color,
            );
        }
        1 => {
            ctx.draw_line(
                Point::new(cx + 0.75 * sx, cy - 0.82 * sy),
                Point::new(cx - 0.75 * sx, cy - 0.82 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.75 * sx, cy - 0.82 * sy),
                Point::new(cx + 0.20 * sx, cy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx + 0.20 * sx, cy),
                Point::new(cx - 0.75 * sx, cy + 0.82 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.75 * sx, cy + 0.82 * sy),
                Point::new(cx + 0.75 * sx, cy + 0.82 * sy),
                width,
                color,
            );
        }
        2 => {
            ctx.draw_line(
                Point::new(cx, cy - 0.88 * sy),
                Point::new(cx - 0.82 * sx, cy + 0.82 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx, cy - 0.88 * sy),
                Point::new(cx + 0.82 * sx, cy + 0.82 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.82 * sx, cy + 0.82 * sy),
                Point::new(cx + 0.82 * sx, cy + 0.82 * sy),
                width,
                color,
            );
        }
        3 => {
            ctx.draw_line(
                Point::new(cx, cy - 0.92 * sy),
                Point::new(cx, cy + 0.92 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.72 * sx, cy),
                Point::new(cx, cy - 0.58 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx, cy - 0.58 * sy),
                Point::new(cx + 0.72 * sx, cy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx + 0.72 * sx, cy),
                Point::new(cx, cy + 0.58 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx, cy + 0.58 * sy),
                Point::new(cx - 0.72 * sx, cy),
                width,
                color,
            );
        }
        4 => {
            ctx.draw_line(
                Point::new(cx, cy - 0.88 * sy),
                Point::new(cx, cy + 0.88 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.76 * sx, cy - 0.62 * sy),
                Point::new(cx - 0.56 * sx, cy + 0.10 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx - 0.56 * sx, cy + 0.10 * sy),
                Point::new(cx + 0.56 * sx, cy + 0.10 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx + 0.56 * sx, cy + 0.10 * sy),
                Point::new(cx + 0.76 * sx, cy - 0.62 * sy),
                width,
                color,
            );
        }
        _ => {
            ctx.draw_line(
                Point::new(cx, cy - 0.88 * sy),
                Point::new(cx - 0.78 * sx, cy + 0.84 * sy),
                width,
                color,
            );
            ctx.draw_line(
                Point::new(cx, cy - 0.88 * sy),
                Point::new(cx + 0.78 * sx, cy + 0.84 * sy),
                width,
                color,
            );
        }
    }
}

/// Renders the monumental carved stone slope ramp, rotating normal-mapped runic boulder with live Greek runes, contact shadow, trailing momentum arcs, animated Sisyphus figure, and celestial Stride Rhythm astrolabe.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Arena bounds rectangle.
/// - `&IconAtlas` - Pre-baked art atlas supplying rotating sculpted zone boulder sheets.
/// - `StoneVisual` - Live boulder, slope, Sisyphus, and rhythm parameters.
fn draw_slope_diorama(
    ctx: &mut GameRenderContext<'_>,
    arena: Rect,
    icons: &IconAtlas,
    vis: StoneVisual,
) {
    let center: Point = vis.get_center();
    let rad: f32 = vis.get_radius();
    let slope_rad: f32 = vis.get_slope_deg().to_radians();
    let tx: f32 = slope_rad.cos();
    let ty: f32 = -slope_rad.sin();
    let nx: f32 = -slope_rad.sin();
    let ny: f32 = -slope_rad.cos();
    let roll_bob: f32 = (vis.get_boulder_rot() * 3.0).sin() * 1.15;
    let draw_center: Point = Point::new(
        center.get_x() + nx * roll_bob,
        center.get_y() + ny * roll_bob,
    );
    let cx: f32 = draw_center.get_x();
    let cy: f32 = draw_center.get_y();
    let contact_x: f32 = center.get_x() - nx * (rad * 0.94);
    let contact_y: f32 = center.get_y() - ny * (rad * 0.94);
    let floor_y: f32 = arena.bottom();
    let accent: Color = if vis.get_rollback_active() {
        Color::rgba(255, 72, 62, 248)
    } else if vis.get_in_surge() {
        Color::rgba(148, 236, 255, 252)
    } else if vis.get_in_flow() {
        Color::rgba(255, 224, 98, 250)
    } else {
        vis.get_zone().accent_color()
    };
    let danger: bool = vis.get_risk_pct() > 7.5 || vis.get_rollback_active();
    let aura_col: Color = if danger {
        Color::rgba(255, 76, 60, 128)
    } else if vis.get_in_surge() {
        Color::rgba(132, 228, 255, 138)
    } else if vis.get_in_flow() {
        Color::rgba(255, 214, 84, 112)
    } else {
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 84)
    };
    draw_radial_glow(ctx, icons, draw_center, rad * 1.78, aura_col);
    if vis.get_in_surge() {
        let segs: usize = 72;
        let surge_r: f32 = rad * 1.38 + (vis.get_anim_time() * 4.5).sin() * 1.8;
        let surge_inner_r: f32 = rad * 1.31;
        for w_idx in 0..segs {
            let f0: f32 = w_idx as f32 / segs as f32;
            let f1: f32 = (w_idx + 1) as f32 / segs as f32;
            let a0: f32 = f0 * TAU + vis.get_anim_time() * 1.4;
            let a1: f32 = f1 * TAU + vis.get_anim_time() * 1.4;
            ctx.draw_line(
                Point::new(cx + a0.cos() * surge_r, cy + a0.sin() * surge_r),
                Point::new(cx + a1.cos() * surge_r, cy + a1.sin() * surge_r),
                2.2,
                Color::rgba(136, 232, 255, 168),
            );
            ctx.draw_line(
                Point::new(cx + a0.cos() * surge_inner_r, cy + a0.sin() * surge_inner_r),
                Point::new(cx + a1.cos() * surge_inner_r, cy + a1.sin() * surge_inner_r),
                1.2,
                Color::rgba(255, 232, 134, 152),
            );
        }
        for spark_i in 0..6_usize {
            let ang: f32 = (spark_i as f32 / 6.0) * TAU + vis.get_anim_time() * 2.6;
            let spt: Point = Point::new(cx + ang.cos() * surge_r, cy + ang.sin() * surge_r);
            draw_diamond_stud(ctx, spt, 3.4, Color::rgba(224, 250, 255, 236));
        }
    }
    if vis.get_show_rhythm_guide() {
        let ring_r: f32 = rad * 1.24;
        let outer_r: f32 = ring_r + 6.0;
        let segs: usize = 72;
        let half_w: f32 = if vis.get_wide_rhythm() { 0.22 } else { 0.15 };
        for s in 0..segs {
            let f0: f32 = s as f32 / segs as f32;
            let f1: f32 = (s + 1) as f32 / segs as f32;
            let a0: f32 = f0 * TAU - TAU * 0.25;
            let a1: f32 = f1 * TAU - TAU * 0.25;
            let in_sweet: bool = ((f0 + f1) * 0.5 - 0.5).abs() <= half_w;
            ctx.draw_line(
                Point::new(cx + a0.cos() * outer_r, cy + a0.sin() * outer_r),
                Point::new(cx + a1.cos() * outer_r, cy + a1.sin() * outer_r),
                0.9,
                if in_sweet {
                    Color::rgba(255, 224, 108, 128)
                } else {
                    Color::rgba(182, 206, 236, 36)
                },
            );
            if in_sweet {
                ctx.draw_line(
                    Point::new(cx + a0.cos() * ring_r, cy + a0.sin() * ring_r),
                    Point::new(cx + a1.cos() * ring_r, cy + a1.sin() * ring_r),
                    6.2,
                    Color::rgba(255, 212, 76, 52),
                );
            }
            ctx.draw_line(
                Point::new(cx + a0.cos() * ring_r, cy + a0.sin() * ring_r),
                Point::new(cx + a1.cos() * ring_r, cy + a1.sin() * ring_r),
                if in_sweet { 3.2 } else { 1.15 },
                if in_sweet {
                    Color::rgba(255, 232, 114, 236)
                } else {
                    Color::rgba(176, 202, 236, 52)
                },
            );
        }
        for tick in 0..24_usize {
            let ang: f32 = (tick as f32 / 24.0) * TAU - TAU * 0.25;
            let is_cardinal: bool = tick % 6 == 0;
            let r_in: f32 = if is_cardinal {
                ring_r - 3.5
            } else {
                ring_r + 1.0
            };
            let r_out: f32 = if is_cardinal { outer_r + 2.8 } else { outer_r };
            ctx.draw_line(
                Point::new(cx + ang.cos() * r_in, cy + ang.sin() * r_in),
                Point::new(cx + ang.cos() * r_out, cy + ang.sin() * r_out),
                if is_cardinal { 1.35 } else { 0.8 },
                if is_cardinal {
                    Color::rgba(255, 228, 134, 172)
                } else {
                    Color::rgba(204, 220, 242, 70)
                },
            );
        }
        let cursor_phase: f32 = vis.get_stride_phase();
        let in_sweet_now: bool = (cursor_phase - 0.5).abs() <= half_w;
        for tail_idx in 1..=5_usize {
            let t0: f32 = (cursor_phase - (tail_idx - 1) as f32 * 0.016).rem_euclid(1.0);
            let t1: f32 = (cursor_phase - tail_idx as f32 * 0.016).rem_euclid(1.0);
            let a0: f32 = t0 * TAU - TAU * 0.25;
            let a1: f32 = t1 * TAU - TAU * 0.25;
            let fade: u8 = ((6 - tail_idx) as f32 * 34.0) as u8;
            ctx.draw_line(
                Point::new(cx + a0.cos() * ring_r, cy + a0.sin() * ring_r),
                Point::new(cx + a1.cos() * ring_r, cy + a1.sin() * ring_r),
                (4.6 - tail_idx as f32 * 0.65).max(1.1),
                if in_sweet_now {
                    Color::rgba(255, 232, 114, fade)
                } else {
                    Color::rgba(148, 218, 255, fade)
                },
            );
        }
        let cursor_ang: f32 = cursor_phase * TAU - TAU * 0.25;
        let cursor_pt: Point = Point::new(
            cx + cursor_ang.cos() * ring_r,
            cy + cursor_ang.sin() * ring_r,
        );
        ctx.fill_circle(
            cursor_pt,
            if in_sweet_now { 10.5 } else { 6.2 },
            if in_sweet_now {
                Color::rgba(255, 224, 96, 152)
            } else {
                Color::rgba(148, 212, 255, 92)
            },
        );
        draw_diamond_stud(
            ctx,
            cursor_pt,
            if in_sweet_now { 5.4 } else { 3.6 },
            Color::rgba(255, 252, 234, 255),
        );
    }
    let clip_box: Rect = Rect::new(
        arena.get_x(),
        arena.get_y() + 8.0,
        arena.get_width().max(20.0),
        (floor_y - (arena.get_y() + 8.0)).max(20.0),
    );
    let (clamped_low, clamped_high): (Point, Point) =
        clip_slope_segment(Point::new(contact_x, contact_y), (tx, ty), clip_box);
    let p_low_base: Point = Point::new(clamped_low.get_x(), floor_y);
    let p_high_base: Point = Point::new(clamped_high.get_x(), floor_y);
    let slope_fill: Color = match vis.get_zone() {
        MountainZone::TartarusFoothills => Color::rgb(24, 14, 18),
        MountainZone::ScorchedRidge => Color::rgb(32, 22, 20),
        MountainZone::CloudSpire => Color::rgb(24, 32, 50),
        MountainZone::OlympusThreshold => Color::rgb(17, 13, 34),
    };
    let slope_parapet: Color = match vis.get_zone() {
        MountainZone::TartarusFoothills => Color::rgb(46, 24, 26),
        MountainZone::ScorchedRidge => Color::rgb(58, 40, 32),
        MountainZone::CloudSpire => Color::rgb(46, 56, 82),
        MountainZone::OlympusThreshold => Color::rgb(34, 26, 62),
    };
    ctx.fill_triangle(clamped_low, clamped_high, p_high_base, slope_fill);
    ctx.fill_triangle(clamped_low, p_high_base, p_low_base, slope_fill);
    let rail_depth: f32 = 16.0;
    let rail_low_b: Point = Point::new(
        clamped_low.get_x() - nx * rail_depth,
        (clamped_low.get_y() - ny * rail_depth).min(floor_y),
    );
    let rail_high_b: Point = Point::new(
        clamped_high.get_x() - nx * rail_depth,
        (clamped_high.get_y() - ny * rail_depth).min(floor_y),
    );
    ctx.fill_triangle(clamped_low, clamped_high, rail_high_b, slope_parapet);
    ctx.fill_triangle(clamped_low, rail_high_b, rail_low_b, slope_parapet);
    ctx.draw_line(
        rail_low_b,
        rail_high_b,
        1.4,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 86),
    );
    ctx.draw_line(
        Point::new(
            clamped_low.get_x(),
            (clamped_low.get_y() + 34.0).min(floor_y),
        ),
        Point::new(
            clamped_high.get_x(),
            (clamped_high.get_y() + 34.0).min(floor_y),
        ),
        1.0,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 42),
    );
    ctx.draw_line(
        clamped_low,
        clamped_high,
        5.0,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 52),
    );
    ctx.draw_line(
        clamped_low,
        clamped_high,
        3.0,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 236),
    );
    ctx.draw_line(
        Point::new(
            clamped_low.get_x() + nx * 1.4,
            clamped_low.get_y() + ny * 1.4,
        ),
        Point::new(
            clamped_high.get_x() + nx * 1.4,
            clamped_high.get_y() + ny * 1.4,
        ),
        1.0,
        Color::rgba(255, 248, 218, 174),
    );
    let blocks: usize = 10;
    for step_idx in 0..blocks {
        let f: f32 = (step_idx as f32 + 0.5) / blocks as f32;
        let sx: f32 = clamped_low.get_x() + (clamped_high.get_x() - clamped_low.get_x()) * f;
        let sy: f32 = clamped_low.get_y() + (clamped_high.get_y() - clamped_low.get_y()) * f;
        let j_bot: Point = Point::new(sx - nx * rail_depth, (sy - ny * rail_depth).min(floor_y));
        ctx.draw_line(
            Point::new(sx, sy + 1.5),
            j_bot,
            1.4,
            Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 102),
        );
        if step_idx % 2 == 0 {
            let m_pt: Point = Point::new(
                sx - nx * (rail_depth * 0.52),
                (sy - ny * (rail_depth * 0.52)).min(floor_y),
            );
            draw_diamond_stud(
                ctx,
                m_pt,
                2.1,
                Color::rgba(
                    255,
                    232,
                    152,
                    if vis.get_in_flow() || vis.get_in_surge() {
                        182
                    } else {
                        92
                    },
                ),
            );
        }
    }
    for (hw_f, thick_f, alpha) in [
        (0.92_f32, 0.14_f32, 112_u8),
        (0.68, 0.095, 178),
        (0.42, 0.055, 232),
    ] {
        let sh_cx: f32 = contact_x - nx * (rad * 0.03);
        let sh_cy: f32 = contact_y - ny * (rad * 0.03);
        let p_left: Point = Point::new(sh_cx - tx * (rad * hw_f), sh_cy - ty * (rad * hw_f));
        let p_right: Point = Point::new(
            sh_cx + tx * (rad * hw_f * 0.88),
            sh_cy + ty * (rad * hw_f * 0.88),
        );
        let p_top: Point = Point::new(
            sh_cx + nx * (rad * thick_f * 0.65),
            sh_cy + ny * (rad * thick_f * 0.65),
        );
        let p_bot: Point = Point::new(
            sh_cx - nx * (rad * thick_f * 1.15),
            sh_cy - ny * (rad * thick_f * 1.15),
        );
        let sh_col: Color = Color::rgba(2, 3, 8, alpha);
        ctx.fill_triangle(p_left, p_top, p_right, sh_col);
        ctx.fill_triangle(p_left, p_right, p_bot, sh_col);
    }
    let mom_strength: f32 = vis.get_momentum().clamp(0.0, 1.0);
    if mom_strength > 0.25 || vis.get_in_flow() || vis.get_in_surge() {
        let arc_cnt: usize = if vis.get_in_surge() { 3 } else { 2 };
        let arc_col: Color = if vis.get_rollback_active() {
            Color::rgba(255, 86, 68, 128)
        } else if vis.get_in_surge() {
            Color::rgba(146, 236, 255, 148)
        } else {
            Color::rgba(255, 224, 108, (64.0 + mom_strength * 68.0) as u8)
        };
        for a_idx in 0..arc_cnt {
            let off_n: f32 = rad * (0.58 + a_idx as f32 * 0.24);
            let trail_len: f32 = rad * (0.95 + mom_strength * 0.85 + a_idx as f32 * 0.18);
            let p_start: Point = Point::new(
                cx - tx * (rad * 0.55) + nx * off_n,
                cy - ty * (rad * 0.55) + ny * off_n,
            );
            let p_mid: Point = Point::new(
                p_start.get_x() - tx * (trail_len * 0.52)
                    + nx * ((vis.get_anim_time() * 6.5 + a_idx as f32).sin() * 3.8),
                p_start.get_y() - ty * (trail_len * 0.52)
                    + ny * ((vis.get_anim_time() * 6.5 + a_idx as f32).sin() * 3.8),
            );
            let p_end: Point = Point::new(
                p_start.get_x() - tx * trail_len,
                p_start.get_y() - ty * trail_len,
            );
            ctx.draw_line(p_start, p_mid, 1.6, arc_col);
            ctx.draw_line(
                p_mid,
                p_end,
                0.9,
                Color::rgba(
                    arc_col.get_red(),
                    arc_col.get_green(),
                    arc_col.get_blue(),
                    arc_col.get_alpha() / 2,
                ),
            );
        }
    }
    let squash_x: f32 = 1.0 + vis.get_kick() * 0.10;
    let squash_y: f32 = 1.0 - vis.get_kick() * 0.07;
    let draw_w: f32 = rad * 2.14 * squash_x;
    let draw_h: f32 = rad * 2.14 * squash_y;
    let rot: f32 = vis.get_boulder_rot();
    let frame_norm: f32 = (rot.rem_euclid(TAU) / TAU) * BOULDER_SHEET_FRAMES as f32;
    let frame_idx: u32 = (frame_norm.floor() as u32) % BOULDER_SHEET_FRAMES as u32;
    ctx.draw_sprite_frame(
        icons.boulder_sheet(vis.get_zone()),
        frame_idx,
        Rect::new(cx - draw_w * 0.5, cy - draw_h * 0.5, draw_w, draw_h),
        Color::rgba(255, 255, 255, 255),
    );
    let ignited_runes: usize =
        if vis.get_in_surge() || vis.get_in_flow() || vis.get_rollback_active() {
            6
        } else {
            (1 + (vis.get_combo() as usize / 3) + vis.get_relic_count()).min(6)
        };
    let rune_base_col: Color = if danger {
        Color::rgba(255, 96, 78, 240)
    } else if vis.get_in_surge() {
        Color::rgba(148, 242, 255, 244)
    } else if vis.get_in_flow() {
        Color::rgba(255, 242, 162, 240)
    } else {
        Color::rgba(255, 214, 108, 218)
    };
    let rune_pulse: f32 = 0.80 + (vis.get_anim_time() * 4.5).sin().abs() * 0.20;
    for idx in 0..6_usize {
        let phi: f32 = rot + (idx as f32 / 6.0) * TAU;
        let lat: f32 = ((idx as f32 * 1.45).sin()) * 0.28;
        let cos_phi: f32 = phi.cos();
        let sin_phi: f32 = phi.sin();
        if cos_phi <= 0.16 {
            continue;
        }
        let rx_local: f32 = sin_phi * rad * 0.72;
        let ry_local: f32 = lat * rad * 0.74;
        let gx: f32 = cx + rx_local * tx - ry_local * ty;
        let gy: f32 = cy + rx_local * ty + ry_local * tx;
        let lit_rune: bool = idx < ignited_runes;
        let depth_fade: f32 = ((cos_phi - 0.16) / 0.84).clamp(0.0, 1.0);
        let alpha: u8 = (depth_fade * rune_pulse * if lit_rune { 228.0 } else { 78.0 }) as u8;
        let glyph_col: Color = Color::rgba(
            rune_base_col.get_red(),
            rune_base_col.get_green(),
            rune_base_col.get_blue(),
            alpha,
        );
        let g_scale_y: f32 = (rad * 0.155).clamp(4.8, 12.2);
        let g_scale_x: f32 = g_scale_y * cos_phi.clamp(0.28, 1.0);
        if lit_rune {
            ctx.fill_circle(
                Point::new(gx, gy),
                g_scale_y * 1.02,
                Color::rgba(
                    rune_base_col.get_red(),
                    rune_base_col.get_green(),
                    rune_base_col.get_blue(),
                    (alpha as f32 * 0.22) as u8,
                ),
            );
        }
        draw_boulder_rune_glyph(
            ctx,
            idx,
            Point::new(gx, gy),
            (g_scale_x, g_scale_y),
            if lit_rune { 1.75 } else { 1.05 },
            glyph_col,
        );
    }
    draw_sisyphus_figure(ctx, center, rad, slope_rad, &vis);
}

/// Computes complete safe-area-bounded Title screen geometry keeping hero Sisyphus/boulder strictly above the dark backdrop card and all buttons symmetrically inside the card.
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
/// - `bool` - Whether a persisted resumable run exists.
/// - `f32` - Active display DPI scale factor for badge text width measurement.
///
/// # Returns
///
/// - `TitleLayout` - Unified title-screen geometry.
pub(crate) fn title_layout(safe: Rect, has_saved_run: bool, scale: f32) -> TitleLayout {
    let cx: f32 = safe.get_x() + safe.get_width() * 0.5;
    let compact_h: bool = safe.get_height() < 460.0;
    let compact_w: bool = safe.get_width() < 520.0;
    let badge_copy: &str = if safe.get_width() < 480.0 {
        UI_BADGE_MOBILE_ZH
    } else {
        UI_BADGE_ZH
    };
    let badge_font: f32 = if compact_h { 11.2 } else { 12.0 };
    let badge_h: f32 = if compact_h { 24.0 } else { 28.0 };
    let badge_w: f32 = (measure_text_w(badge_copy, badge_font, scale) + 28.0)
        .min((safe.get_width() - 12.0).max(140.0));
    let badge_y: f32 = safe.get_y() + if compact_h { 4.0 } else { 14.0 };
    let badge_rect: Rect = Rect::new(cx - badge_w * 0.5, badge_y, badge_w, badge_h);
    let card_outer_x: f32 = if compact_w { 4.0 } else { 16.0 };
    let card_x: f32 = safe.get_x() + card_outer_x;
    let card_w: f32 = (safe.get_width() - card_outer_x * 2.0).max(200.0);
    let card_pad_x: f32 = if compact_w { 12.0 } else { 20.0 };
    let inner_w: f32 = (card_w - card_pad_x * 2.0).max(160.0);
    let card_pad_top: f32 = if compact_h { 8.0 } else { 12.0 };
    let card_pad_bottom: f32 = if compact_h { 8.0 } else { 16.0 };
    let title_font: f32 = if compact_h {
        22.0
    } else if compact_w {
        34.0
    } else {
        44.0
    };
    let en_gap: f32 = title_font * if compact_h { 1.06 } else { 1.12 };
    let sub_gap: f32 = if compact_h { 14.0 } else { 20.0 };
    let sub_h: f32 = if compact_h { 16.0 } else { 22.0 };
    let title_to_btn_gap: f32 = if compact_h { 6.0 } else { 10.0 };
    let pri_h: f32 = if compact_h {
        36.0
    } else if compact_w {
        44.0
    } else {
        48.0
    };
    let btn_gap: f32 = if compact_h { 6.0 } else { 10.0 };
    let sec_h: f32 = if compact_h {
        30.0
    } else if compact_w {
        36.0
    } else {
        40.0
    };
    let desired_card_h: f32 = card_pad_top
        + en_gap
        + sub_gap
        + sub_h
        + title_to_btn_gap
        + pri_h
        + btn_gap
        + sec_h
        + card_pad_bottom;
    let card_y: f32 = (safe.bottom() - desired_card_h).max(badge_rect.bottom() + 64.0);
    let card_rect: Rect = Rect::new(card_x, card_y, card_w, (safe.bottom() - card_y).max(120.0));
    let title_y: f32 = card_rect.get_y() + card_pad_top;
    let title_en_y: f32 = title_y + en_gap;
    let subtitle_y: f32 = title_en_y + sub_gap;
    let sec_y: f32 = card_rect.bottom() - card_pad_bottom - sec_h;
    let pri_y: f32 = sec_y - btn_gap - pri_h;
    let (primary_btn, new_run_btn): (Rect, Rect) = if has_saved_run {
        let total_w: f32 = inner_w.min(430.0);
        let cont_w: f32 = total_w * 0.62;
        let new_w: f32 = (total_w - cont_w - 10.0).max(76.0);
        let x0: f32 = cx - total_w * 0.5;
        (
            Rect::new(x0, pri_y, cont_w, pri_h),
            Rect::new(x0 + cont_w + 10.0, pri_y, new_w, pri_h),
        )
    } else {
        let w: f32 = inner_w.min(290.0).max(inner_w.min(210.0));
        (Rect::new(cx - w * 0.5, pri_y, w, pri_h), hidden_rect())
    };
    let row_w: f32 = inner_w.min(460.0);
    let gap: f32 = if compact_w { 6.0 } else { 8.0 };
    let btn_w: f32 = (row_w - gap * 2.0) / 3.0;
    let sx0: f32 = cx - row_w * 0.5;
    let codex_btn: Rect = Rect::new(sx0, sec_y, btn_w, sec_h);
    let settings_btn: Rect = Rect::new(sx0 + btn_w + gap, sec_y, btn_w, sec_h);
    let help_btn: Rect = Rect::new(sx0 + (btn_w + gap) * 2.0, sec_y, btn_w, sec_h);
    let hero_top: f32 = badge_rect.bottom() + if compact_h { 4.0 } else { 10.0 };
    let hero_bottom: f32 = card_rect.get_y() - if compact_h { 6.0 } else { 12.0 };
    let hero_h: f32 = (hero_bottom - hero_top).max(60.0);
    let max_rad_h: f32 = ((hero_h - 4.0) / 3.02).max(18.0);
    let max_rad_w: f32 = (safe.get_width() * 0.19).max(24.0);
    let max_cap: f32 = if compact_h { 54.0 } else { 74.0 };
    let orb_radius: f32 = max_rad_h.min(max_rad_w).clamp(18.0, max_cap);
    let needed_h: f32 = orb_radius * 2.98 + 4.0;
    let extra_h: f32 = (hero_h - needed_h).max(0.0);
    let orb_cy: f32 = hero_top + orb_radius * 1.28 + extra_h * 0.48;
    let orb_center: Point = Point::new(cx + orb_radius * 0.26, orb_cy);
    let diorama_rect: Rect = Rect::new(
        safe.get_x() - 28.0,
        badge_rect.bottom() + 4.0,
        safe.get_width() + 56.0,
        safe.bottom() - badge_rect.bottom() + 28.0,
    );
    TitleLayout {
        badge_rect,
        card_rect,
        card_pad_x,
        diorama_rect,
        orb_center,
        orb_radius,
        title_y,
        title_font,
        title_en_y,
        subtitle_y,
        primary_btn,
        new_run_btn,
        codex_btn,
        settings_btn,
        help_btn,
    }
}

/// Computes Title screen button rectangles (`continue_or_start`, `new_run`, `codex`, `settings`, `help`).
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
/// - `bool` - Whether a persisted resumable run exists.
///
/// # Returns
///
/// - `(Rect, Rect, Rect, Rect, Rect)` - Button layout rectangles.
fn title_buttons(safe: Rect, has_saved_run: bool) -> (Rect, Rect, Rect, Rect, Rect) {
    let tlay: TitleLayout = title_layout(safe, has_saved_run, 1.0);
    (
        tlay.get_primary_btn(),
        tlay.get_new_run_btn(),
        tlay.get_codex_btn(),
        tlay.get_settings_btn(),
        tlay.get_help_btn(),
    )
}

/// Computes Pause overlay card and six action button rectangles (`resume`, `save`, `codex`, `settings`, `help`, `title`).
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, [Rect; 6])` - Modal card rectangle and ordered button array.
pub(crate) fn pause_modal_rects(safe: Rect) -> (Rect, [Rect; 6]) {
    let max_w: f32 = (safe.get_width() - 12.0).max(200.0);
    let max_h: f32 = (safe.get_height() - 12.0).max(200.0);
    let cw: f32 = max_w.min(390.0);
    let ch: f32 = max_h.min(366.0);
    let cx: f32 = safe.get_x() + (safe.get_width() - cw) * 0.5;
    let cy: f32 = safe.get_y() + (safe.get_height() - ch) * 0.5;
    let card: Rect = Rect::new(cx, cy, cw, ch);
    let compact: bool = ch < 316.0;
    let bx: f32 = cx + 22.0;
    let bw: f32 = (cw - 44.0).max(120.0);
    let top_y: f32 = cy + if compact { 44.0 } else { 60.0 };
    let gap: f32 = if compact { 4.0 } else { 7.0 };
    let avail_h: f32 = (card.bottom() - 12.0 - top_y - gap * 5.0).max(120.0);
    let bh: f32 = (avail_h / 6.0).clamp(20.0, 42.0);
    let step: f32 = bh + gap;
    let btns: [Rect; 6] = [
        Rect::new(bx, top_y, bw, bh),
        Rect::new(bx, top_y + step, bw, bh),
        Rect::new(bx, top_y + step * 2.0, bw, bh),
        Rect::new(bx, top_y + step * 3.0, bw, bh),
        Rect::new(bx, top_y + step * 4.0, bw, bh),
        Rect::new(bx, top_y + step * 5.0, bw, bh),
    ];
    (card, btns)
}

/// Computes Help overlay card and back button rectangles.
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, Rect)` - `(card_rect, back_button_rect)`.
pub(crate) fn help_modal_rects(safe: Rect) -> (Rect, Rect) {
    let max_w: f32 = (safe.get_width() - 12.0).max(200.0);
    let max_h: f32 = (safe.get_height() - 12.0).max(200.0);
    let cw: f32 = max_w.min(780.0);
    let ch: f32 = max_h.min(480.0);
    let cx: f32 = safe.get_x() + (safe.get_width() - cw) * 0.5;
    let cy: f32 = safe.get_y() + (safe.get_height() - ch) * 0.5;
    let card: Rect = Rect::new(cx, cy, cw, ch);
    let back_h: f32 = if ch < 320.0 { 32.0 } else { 38.0 };
    let bw: f32 = 176.0_f32.min((cw - 36.0).max(120.0));
    let back: Rect = Rect::new(
        cx + (cw - bw) * 0.5,
        card.bottom() - back_h - 10.0,
        bw,
        back_h,
    );
    (card, back)
}

/// Computes Codex modal geometry (`card`, `tab_btns`, `relic_btns`, `back_btn`).
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, [Rect; 4], [Rect; 6], Rect)` - Modal container, 4 sub-tabs, 6 relic forge cards, and close button.
pub(crate) fn codex_modal_rects(safe: Rect) -> (Rect, [Rect; 4], [Rect; 6], Rect) {
    let max_w: f32 = (safe.get_width() - 12.0).max(200.0);
    let max_h: f32 = (safe.get_height() - 12.0).max(200.0);
    let cw: f32 = max_w.min(860.0);
    let ch: f32 = max_h.min(464.0);
    let cx: f32 = safe.get_x() + (safe.get_width() - cw) * 0.5;
    let cy: f32 = safe.get_y() + (safe.get_height() - ch) * 0.5;
    let card: Rect = Rect::new(cx, cy, cw, ch);
    let compact: bool = ch < 360.0;
    let tab_y: f32 = cy + if compact { 38.0 } else { 48.0 };
    let tab_h: f32 = if compact { 28.0 } else { 32.0 };
    let pad: f32 = if compact { 12.0 } else { 16.0 };
    let inner_w: f32 = (cw - pad * 2.0).max(160.0);
    let gap: f32 = if compact { 6.0 } else { 8.0 };
    let tw: f32 = (inner_w - gap * 3.0) / 4.0;
    let tabs: [Rect; 4] = [
        Rect::new(cx + pad, tab_y, tw, tab_h),
        Rect::new(cx + pad + tw + gap, tab_y, tw, tab_h),
        Rect::new(cx + pad + (tw + gap) * 2.0, tab_y, tw, tab_h),
        Rect::new(cx + pad + (tw + gap) * 3.0, tab_y, tw, tab_h),
    ];
    let back_h: f32 = if compact { 30.0 } else { 36.0 };
    let back_w: f32 = 176.0_f32.min(inner_w);
    let back: Rect = Rect::new(
        cx + (cw - back_w) * 0.5,
        card.bottom() - back_h - if compact { 8.0 } else { 12.0 },
        back_w,
        back_h,
    );
    let grid_y: f32 = tab_y + tab_h + 8.0;
    let syn_reserve: f32 = if compact { 32.0 } else { 44.0 };
    let grid_h: f32 = (back.get_y() - grid_y - syn_reserve).max(88.0);
    let cols: usize = if cw < 520.0 { 2 } else { 3 };
    let rows: usize = 6 / cols;
    let cell_w: f32 = (inner_w - gap * (cols - 1) as f32) / cols as f32;
    let cell_h: f32 = ((grid_h - gap * (rows - 1) as f32) / rows as f32).max(28.0);
    let mut relics: [Rect; 6] = [hidden_rect(); 6];
    for (idx, slot) in relics.iter_mut().enumerate() {
        let col: usize = idx % cols;
        let row: usize = idx / cols;
        *slot = Rect::new(
            cx + pad + col as f32 * (cell_w + gap),
            grid_y + row as f32 * (cell_h + gap),
            cell_w,
            cell_h,
        );
    }
    (card, tabs, relics, back)
}

/// Computes Settings modal geometry (`card`, `setting_btns[4]`, `back_btn`).
///
/// # Arguments
///
/// - `Rect` - Safe-area content rectangle.
///
/// # Returns
///
/// - `(Rect, [Rect; 4], Rect)` - Modal container, 4 setting toggle controls, and close button.
pub(crate) fn settings_modal_rects(safe: Rect) -> (Rect, [Rect; 4], Rect) {
    let max_w: f32 = (safe.get_width() - 12.0).max(200.0);
    let max_h: f32 = (safe.get_height() - 12.0).max(200.0);
    let cw: f32 = max_w.min(660.0);
    let ch: f32 = max_h.min(456.0);
    let cx: f32 = safe.get_x() + (safe.get_width() - cw) * 0.5;
    let cy: f32 = safe.get_y() + (safe.get_height() - ch) * 0.5;
    let card: Rect = Rect::new(cx, cy, cw, ch);
    let compact: bool = ch < 360.0;
    let btn_w: f32 = (cw * 0.34).clamp(104.0, 176.0);
    let btn_x: f32 = card.right() - btn_w - 20.0;
    let back_h: f32 = if compact { 30.0 } else { 36.0 };
    let back_w: f32 = 176.0_f32.min((cw - 40.0).max(120.0));
    let back: Rect = Rect::new(
        cx + (cw - back_w) * 0.5,
        card.bottom() - back_h - if compact { 8.0 } else { 12.0 },
        back_w,
        back_h,
    );
    let row_y0: f32 = cy + if compact { 44.0 } else { 62.0 };
    let avail_rows_h: f32 = (back.get_y() - row_y0 - 8.0).max(108.0);
    let step: f32 = (avail_rows_h / 4.0).clamp(27.0, 46.0);
    let btn_h: f32 = (step - 6.0).clamp(22.0, 36.0);
    let btns: [Rect; 4] = [
        Rect::new(btn_x, row_y0, btn_w, btn_h),
        Rect::new(btn_x, row_y0 + step, btn_w, btn_h),
        Rect::new(btn_x, row_y0 + step * 2.0, btn_w, btn_h),
        Rect::new(btn_x, row_y0 + step * 3.0, btn_w, btn_h),
    ];
    (card, btns, back)
}

/// Populates drawer hitboxes for the active mobile tab while hiding inactive controls off-screen.
///
/// # Arguments
///
/// - `Rect` - Active mobile drawer container rectangle.
/// - `MobileTab` - Currently selected mobile drawer tab.
///
/// # Returns
///
/// - `([Rect; 4], [Rect; 5], Rect, Rect, Rect, Rect, Rect)` - `(assets, schools, ascend, buy, sell, short, open_forge)`.
fn compute_mobile_drawer_hitboxes(
    drawer: Rect,
    tab: MobileTab,
) -> ([Rect; 4], [Rect; 5], Rect, Rect, Rect, Rect, Rect) {
    let mut asset_btns: [Rect; 4] = [hidden_rect(); 4];
    let mut school_btns: [Rect; 5] = [hidden_rect(); 5];
    let mut ascend_btn: Rect = hidden_rect();
    let mut buy_shard_btn: Rect = hidden_rect();
    let mut sell_shard_btn: Rect = hidden_rect();
    let mut short_hedge_btn: Rect = hidden_rect();
    let mut open_forge_btn: Rect = hidden_rect();
    let inner_x: f32 = drawer.get_x() + 10.0;
    let inner_w: f32 = (drawer.get_width() - 20.0).max(160.0);
    let compact: bool = drawer.get_height() < 168.0;
    let top_y: f32 = drawer.get_y() + if compact { 28.0 } else { 34.0 };
    let bottom_pad: f32 = if compact { 6.0 } else { 10.0 };
    let avail_h: f32 = (drawer.bottom() - bottom_pad - top_y).max(60.0);
    match tab {
        MobileTab::Assets => {
            let gap: f32 = if compact { 6.0 } else { 8.0 };
            let cell_w: f32 = ((inner_w - gap) * 0.5).max(72.0);
            let cell_h: f32 = ((avail_h - gap) * 0.5).clamp(26.0, 86.0);
            asset_btns = [
                Rect::new(inner_x, top_y, cell_w, cell_h),
                Rect::new(inner_x + cell_w + gap, top_y, cell_w, cell_h),
                Rect::new(inner_x, top_y + cell_h + gap, cell_w, cell_h),
                Rect::new(inner_x + cell_w + gap, top_y + cell_h + gap, cell_w, cell_h),
            ];
        }
        MobileTab::Market => {
            let btn_h: f32 = (avail_h * 0.28).clamp(28.0, 42.0);
            let btn_y: f32 = drawer.bottom() - btn_h - bottom_pad;
            let gap: f32 = 6.0;
            let btn_w: f32 = ((inner_w - gap * 2.0) / 3.0).max(52.0);
            buy_shard_btn = Rect::new(inner_x, btn_y, btn_w, btn_h);
            sell_shard_btn = Rect::new(inner_x + btn_w + gap, btn_y, btn_w, btn_h);
            short_hedge_btn = Rect::new(inner_x + (btn_w + gap) * 2.0, btn_y, btn_w, btn_h);
        }
        MobileTab::Philosophy => {
            let asc_h: f32 = (avail_h * 0.25).clamp(26.0, 38.0);
            let half_w: f32 = (inner_w - 8.0) * 0.5;
            let bottom_y: f32 = drawer.bottom() - asc_h - bottom_pad;
            ascend_btn = Rect::new(inner_x, bottom_y, half_w * 1.15, asc_h);
            open_forge_btn = Rect::new(
                ascend_btn.right() + 6.0,
                bottom_y,
                (inner_w - ascend_btn.get_width() - 6.0).max(60.0),
                asc_h,
            );
            let desc_reserve: f32 = if compact { 6.0 } else { 18.0 };
            let grid_avail_h: f32 = (bottom_y - top_y - desc_reserve).max(48.0);
            let gap: f32 = 6.0;
            let cell_h: f32 = ((grid_avail_h - gap) * 0.5).clamp(21.0, 52.0);
            let top_w: f32 = (inner_w - gap * 2.0) / 3.0;
            let bot_w: f32 = (inner_w - gap) * 0.5;
            school_btns = [
                Rect::new(inner_x, top_y, top_w, cell_h),
                Rect::new(inner_x + top_w + gap, top_y, top_w, cell_h),
                Rect::new(inner_x + (top_w + gap) * 2.0, top_y, top_w, cell_h),
                Rect::new(inner_x, top_y + cell_h + gap, bot_w, cell_h),
                Rect::new(inner_x + bot_w + gap, top_y + cell_h + gap, bot_w, cell_h),
            ];
        }
    }
    (
        asset_btns,
        school_btns,
        ascend_btn,
        buy_shard_btn,
        sell_shard_btn,
        short_hedge_btn,
        open_forge_btn,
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
            let pause_btn: Rect = Rect::new(top_bar.right() - 86.0, ctrl_y, 76.0, 36.0);
            let help_btn: Rect = Rect::new(pause_btn.get_x() - 44.0, ctrl_y, 38.0, 36.0);
            let settings_btn: Rect = Rect::new(help_btn.get_x() - 44.0, ctrl_y, 38.0, 36.0);
            let mute_btn: Rect = Rect::new(settings_btn.get_x() - 44.0, ctrl_y, 38.0, 36.0);
            let codex_btn: Rect = Rect::new(mute_btn.get_x() - 122.0, ctrl_y, 114.0, 36.0);
            let body_y: f32 = top_bar.bottom() + gap;
            let body_h: f32 = (safe.bottom() - body_y).max(380.0);
            let side_w: f32 = (safe.get_width() * 0.275).clamp(278.0, 382.0);
            let center_w: f32 = (safe.get_width() - side_w * 2.0 - gap * 2.0).max(320.0);
            let left_panel: Rect = Rect::new(safe.get_x(), body_y, side_w, body_h);
            let center_panel: Rect = Rect::new(left_panel.right() + gap, body_y, center_w, body_h);
            let right_panel: Rect = Rect::new(center_panel.right() + gap, body_y, side_w, body_h);
            let ax: f32 = left_panel.get_x() + 14.0;
            let aw: f32 = left_panel.get_width() - 28.0;
            let ay0: f32 = left_panel.get_y() + 40.0;
            let ah: f32 = ((body_h - 266.0) / 4.0).clamp(48.0, 64.0);
            let agap: f32 = 7.0;
            let asset_btns: [Rect; 4] = [
                Rect::new(ax, ay0, aw, ah),
                Rect::new(ax, ay0 + (ah + agap), aw, ah),
                Rect::new(ax, ay0 + (ah + agap) * 2.0, aw, ah),
                Rect::new(ax, ay0 + (ah + agap) * 3.0, aw, ah),
            ];
            let ascend_btn: Rect = Rect::new(ax, left_panel.bottom() - 52.0, aw, 42.0);
            let school_y: f32 = ay0 + (ah + agap) * 4.0 + 26.0;
            let sgap: f32 = 6.0;
            let sh: f32 = 36.0;
            let sw3: f32 = (aw - sgap * 2.0) / 3.0;
            let sw2: f32 = (aw - sgap) * 0.5;
            let school_btns: [Rect; 5] = [
                Rect::new(ax, school_y, sw3, sh),
                Rect::new(ax + sw3 + sgap, school_y, sw3, sh),
                Rect::new(ax + (sw3 + sgap) * 2.0, school_y, sw3, sh),
                Rect::new(ax, school_y + sh + sgap, sw2, sh),
                Rect::new(ax + sw2 + sgap, school_y + sh + sgap, sw2, sh),
            ];
            let orb_cx: f32 = center_panel.get_x() + center_panel.get_width() * 0.54;
            let orb_cy: f32 = center_panel.get_y() + center_panel.get_height() * 0.44;
            let orb_radius: f32 =
                (center_panel.get_width().min(center_panel.get_height()) * 0.165).clamp(56.0, 90.0);
            let action_w: f32 = (center_panel.get_width() - 36.0).max(220.0);
            let action_x: f32 = center_panel.get_x() + (center_panel.get_width() - action_w) * 0.5;
            let action_y: f32 = center_panel.bottom() - 108.0;
            let surge_w: f32 = (action_w - 10.0) * 0.42;
            let cash_w: f32 = action_w - surge_w - 10.0;
            let surge_btn: Rect = Rect::new(action_x, action_y, surge_w, 44.0);
            let cashout_btn: Rect = Rect::new(action_x + surge_w + 10.0, action_y, cash_w, 44.0);
            let rx: f32 = right_panel.get_x() + 14.0;
            let rw: f32 = right_panel.get_width() - 28.0;
            let chart_h: f32 = (body_h * 0.25).clamp(110.0, 156.0);
            let trade_y: f32 = right_panel.get_y() + 132.0 + chart_h;
            let tgap: f32 = 6.0;
            let tw: f32 = (rw - tgap * 2.0) / 3.0;
            let buy_shard_btn: Rect = Rect::new(rx, trade_y, tw, 40.0);
            let sell_shard_btn: Rect = Rect::new(rx + tw + tgap, trade_y, tw, 40.0);
            let short_hedge_btn: Rect = Rect::new(rx + (tw + tgap) * 2.0, trade_y, tw, 40.0);
            let open_forge_btn: Rect = Rect::new(rx, right_panel.bottom() - 52.0, rw, 42.0);
            let dw: f32 = (center_panel.get_width() + 24.0).clamp(560.0, 680.0);
            let dh: f32 = 168.0;
            let dx: f32 = safe.get_x() + (safe.get_width() - dw) * 0.5;
            let dy: f32 = (safe.bottom() - dh - 26.0).max(body_y + 12.0);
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
                surge_btn,
                cashout_btn,
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                short_hedge_btn,
                open_forge_btn,
                codex_btn,
                settings_btn,
                mute_btn,
                help_btn,
                pause_btn,
                dilemma_card,
                dilemma_a_btn,
                dilemma_b_btn,
            }
        }
        LayoutMode::MobilePortrait => {
            let short_vp: bool = safe.get_height() < 600.0;
            let gap: f32 = if short_vp { 6.0 } else { 8.0 };
            let top_h: f32 = if short_vp { 56.0 } else { 64.0 };
            let top_bar: Rect = Rect::new(safe.get_x(), safe.get_y(), safe.get_width(), top_h);
            let ledger_anchor: Point = Point::new(top_bar.get_x() + 22.0, top_bar.get_y() + 22.0);
            let icon_btn_sz: f32 = 34.0;
            let ctrl_y: f32 = top_bar.get_y() + 7.0;
            let pause_btn: Rect = Rect::new(
                top_bar.right() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let settings_btn: Rect = Rect::new(
                pause_btn.get_x() - icon_btn_sz - 5.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let codex_btn: Rect = Rect::new(
                settings_btn.get_x() - icon_btn_sz - 5.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let mute_btn: Rect = Rect::new(
                codex_btn.get_x() - icon_btn_sz - 5.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let help_btn: Rect = hidden_rect();
            let nav_h: f32 = if short_vp { 46.0 } else { 52.0 };
            let bottom_nav: Rect =
                Rect::new(safe.get_x(), safe.bottom() - nav_h, safe.get_width(), nav_h);
            let tab_btn_h: f32 = (nav_h - 8.0).max(32.0);
            let tab_w: f32 = (bottom_nav.get_width() - 16.0) / 3.0;
            let mobile_tab_btns: [Rect; 3] = [
                Rect::new(
                    bottom_nav.get_x() + 4.0,
                    bottom_nav.get_y() + 4.0,
                    tab_w,
                    tab_btn_h,
                ),
                Rect::new(
                    bottom_nav.get_x() + 8.0 + tab_w,
                    bottom_nav.get_y() + 4.0,
                    tab_w,
                    tab_btn_h,
                ),
                Rect::new(
                    bottom_nav.get_x() + 12.0 + tab_w * 2.0,
                    bottom_nav.get_y() + 4.0,
                    tab_w,
                    tab_btn_h,
                ),
            ];
            let mid_y: f32 = top_bar.bottom() + gap;
            let avail_mid: f32 = (bottom_nav.get_y() - gap - mid_y).max(120.0);
            let min_drawer_h: f32 = 128.0_f32.min((avail_mid - gap) * 0.44);
            let max_arena_h: f32 = (avail_mid - gap - min_drawer_h).max(96.0);
            let min_arena_h: f32 = 152.0_f32.min(max_arena_h);
            let arena_h: f32 = (avail_mid * 0.52).clamp(min_arena_h, max_arena_h.min(356.0));
            let center_panel: Rect = Rect::new(safe.get_x(), mid_y, safe.get_width(), arena_h);
            let drawer_y: f32 = center_panel.bottom() + gap;
            let drawer_h: f32 = (bottom_nav.get_y() - gap - drawer_y).max(60.0);
            let drawer_panel: Rect = Rect::new(safe.get_x(), drawer_y, safe.get_width(), drawer_h);
            let orb_cx: f32 = center_panel.get_x() + center_panel.get_width() * 0.57;
            let orb_cy: f32 = center_panel.get_y() + arena_h * 0.50;
            let orb_radius: f32 = (arena_h * 0.165)
                .min(center_panel.get_width() * 0.135)
                .clamp(32.0, 46.0);
            let row_w: f32 = (center_panel.get_width() - 24.0).max(180.0);
            let row_x: f32 = center_panel.get_x() + 12.0;
            let row_y: f32 = center_panel.bottom() - 52.0;
            let surge_w: f32 = (row_w - 8.0) * 0.40;
            let surge_btn: Rect = Rect::new(row_x, row_y, surge_w, 40.0);
            let cashout_btn: Rect =
                Rect::new(row_x + surge_w + 8.0, row_y, row_w - surge_w - 8.0, 40.0);
            let (
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                short_hedge_btn,
                open_forge_btn,
            ): ([Rect; 4], [Rect; 5], Rect, Rect, Rect, Rect, Rect) =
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
                surge_btn,
                cashout_btn,
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                short_hedge_btn,
                open_forge_btn,
                codex_btn,
                settings_btn,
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
            let icon_btn_sz: f32 = 34.0;
            let ctrl_y: f32 = top_bar.get_y() + 6.0;
            let pause_btn: Rect = Rect::new(
                top_bar.right() - icon_btn_sz - 6.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let settings_btn: Rect = Rect::new(
                pause_btn.get_x() - icon_btn_sz - 5.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let codex_btn: Rect = Rect::new(
                settings_btn.get_x() - icon_btn_sz - 5.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let mute_btn: Rect = Rect::new(
                codex_btn.get_x() - icon_btn_sz - 5.0,
                ctrl_y,
                icon_btn_sz,
                icon_btn_sz,
            );
            let help_btn: Rect = hidden_rect();
            let body_y: f32 = top_bar.bottom() + gap;
            let body_h: f32 = (safe.bottom() - body_y).max(120.0);
            let arena_w: f32 = (safe.get_width() * 0.43).clamp(220.0, 360.0);
            let center_panel: Rect = Rect::new(safe.get_x(), body_y, arena_w, body_h);
            let right_x: f32 = center_panel.right() + gap;
            let right_w: f32 = (safe.right() - right_x).max(220.0);
            let nav_h: f32 = 38.0;
            let bottom_nav: Rect = Rect::new(right_x, body_y, right_w, nav_h);
            let tab_w: f32 = (right_w - 14.0) / 3.0;
            let mobile_tab_btns: [Rect; 3] = [
                Rect::new(right_x + 3.0, body_y + 3.0, tab_w, 32.0),
                Rect::new(right_x + 7.0 + tab_w, body_y + 3.0, tab_w, 32.0),
                Rect::new(right_x + 11.0 + tab_w * 2.0, body_y + 3.0, tab_w, 32.0),
            ];
            let drawer_y: f32 = bottom_nav.bottom() + 6.0;
            let drawer_panel: Rect = Rect::new(
                right_x,
                drawer_y,
                right_w,
                (safe.bottom() - drawer_y).max(80.0),
            );
            let orb_cx: f32 = center_panel.get_x() + arena_w * 0.57;
            let orb_cy: f32 = center_panel.get_y() + body_h * 0.51;
            let orb_radius: f32 = (body_h * 0.165).min(arena_w * 0.152).clamp(28.0, 44.0);
            let row_w: f32 = (arena_w - 20.0).max(150.0);
            let row_x: f32 = center_panel.get_x() + 10.0;
            let row_y: f32 = center_panel.bottom() - 44.0;
            let surge_w: f32 = (row_w - 6.0) * 0.40;
            let surge_btn: Rect = Rect::new(row_x, row_y, surge_w, 36.0);
            let cashout_btn: Rect =
                Rect::new(row_x + surge_w + 6.0, row_y, row_w - surge_w - 6.0, 36.0);
            let (
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                short_hedge_btn,
                open_forge_btn,
            ): ([Rect; 4], [Rect; 5], Rect, Rect, Rect, Rect, Rect) =
                compute_mobile_drawer_hitboxes(drawer_panel, mobile_tab);
            let dw: f32 = (safe.get_width() * 0.78).clamp(320.0, 620.0);
            let dh: f32 = 158.0;
            let dx: f32 = safe.get_x() + (safe.get_width() - dw) * 0.5;
            let dy: f32 = (safe.bottom() - dh - 6.0).max(top_bar.bottom() + 6.0);
            let dilemma_card: Rect = Rect::new(dx, dy, dw, dh);
            let dbtn_w: f32 = (dw - 36.0) * 0.5;
            let dilemma_a_btn: Rect = Rect::new(dx + 12.0, dy + dh - 60.0, dbtn_w, 48.0);
            let dilemma_b_btn: Rect = Rect::new(dx + 24.0 + dbtn_w, dy + dh - 60.0, dbtn_w, 48.0);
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
                surge_btn,
                cashout_btn,
                asset_btns,
                school_btns,
                ascend_btn,
                buy_shard_btn,
                sell_shard_btn,
                short_hedge_btn,
                open_forge_btn,
                codex_btn,
                settings_btn,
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

/// Evaluates pointer hit-testing at an explicit logical point across all active UI screens and modals.
///
/// # Arguments
///
/// - `Point` - Logical pointer coordinate to hit-test.
/// - `(f32, f32)` - Logical viewport `(width, height)`.
/// - `SafeAreaInsets` - Effective safe-area insets.
/// - `(UiScreen, MobileTab, CodexTab, bool, bool)` - `(screen, mobile_tab, codex_tab, has_dilemma, has_saved_run)`.
///
/// # Returns
///
/// - `Option<UiAction>` - Hit interactive UI action, if any.
pub(crate) fn hit_test_ui_point(
    ptr: Point,
    vp: (f32, f32),
    insets: SafeAreaInsets,
    state: (UiScreen, MobileTab, CodexTab, bool, bool),
) -> Option<UiAction> {
    let (vp_w, vp_h): (f32, f32) = vp;
    let (screen, mobile_tab, codex_tab, has_dilemma, has_saved_run): (
        UiScreen,
        MobileTab,
        CodexTab,
        bool,
        bool,
    ) = state;
    let safe: Rect = compute_safe_rect(vp_w, vp_h, insets);
    match screen {
        UiScreen::Title => {
            let (pri_r, new_r, codex_r, set_r, help_r): (Rect, Rect, Rect, Rect, Rect) =
                title_buttons(safe, has_saved_run);
            if point_in_rect(ptr, pri_r) {
                return Some(UiAction::ContinueOrStart);
            }
            if point_in_rect(ptr, new_r) {
                return Some(UiAction::StartNewRun);
            }
            if point_in_rect(ptr, codex_r) {
                return Some(UiAction::ToggleCodex);
            }
            if point_in_rect(ptr, set_r) {
                return Some(UiAction::ToggleSettings);
            }
            if point_in_rect(ptr, help_r) {
                return Some(UiAction::ToggleHelp);
            }
            None
        }
        UiScreen::Paused => {
            let (_, btns): (Rect, [Rect; 6]) = pause_modal_rects(safe);
            if point_in_rect(ptr, btns[0]) {
                return Some(UiAction::ResumeGame);
            }
            if point_in_rect(ptr, btns[1]) {
                return Some(UiAction::SaveNow);
            }
            if point_in_rect(ptr, btns[2]) {
                return Some(UiAction::ToggleCodex);
            }
            if point_in_rect(ptr, btns[3]) {
                return Some(UiAction::ToggleSettings);
            }
            if point_in_rect(ptr, btns[4]) {
                return Some(UiAction::ToggleHelp);
            }
            if point_in_rect(ptr, btns[5]) {
                return Some(UiAction::ReturnTitle);
            }
            None
        }
        UiScreen::Help => {
            let (_, back): (Rect, Rect) = help_modal_rects(safe);
            if point_in_rect(ptr, back) {
                return Some(UiAction::ToggleHelp);
            }
            None
        }
        UiScreen::Codex => {
            let (_, tabs, relic_rects, back): (Rect, [Rect; 4], [Rect; 6], Rect) =
                codex_modal_rects(safe);
            if point_in_rect(ptr, back) {
                return Some(UiAction::ToggleCodex);
            }
            let all_tabs: [CodexTab; 4] = CodexTab::all();
            for (idx, rect) in tabs.iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(UiAction::SelectCodexTab(all_tabs[idx]));
                }
            }
            if codex_tab == CodexTab::Relics {
                let all_relics: [RelicKind; 6] = RelicKind::all();
                for (idx, rect) in relic_rects.iter().enumerate() {
                    if point_in_rect(ptr, *rect) {
                        return Some(UiAction::ForgeRelic(all_relics[idx]));
                    }
                }
            }
            None
        }
        UiScreen::Settings => {
            let (_, btns, back): (Rect, [Rect; 4], Rect) = settings_modal_rects(safe);
            if point_in_rect(ptr, back) {
                return Some(UiAction::ToggleSettings);
            }
            if point_in_rect(ptr, btns[0]) {
                return Some(UiAction::CycleGraphicsQuality);
            }
            if point_in_rect(ptr, btns[1]) {
                return Some(UiAction::ToggleCameraShake);
            }
            if point_in_rect(ptr, btns[2]) {
                return Some(UiAction::CycleAudioVolume);
            }
            if point_in_rect(ptr, btns[3]) {
                return Some(UiAction::ToggleRhythmGuide);
            }
            None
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
            if point_in_rect(ptr, lay.get_codex_btn()) {
                return Some(UiAction::ToggleCodex);
            }
            if point_in_rect(ptr, lay.get_settings_btn()) {
                return Some(UiAction::ToggleSettings);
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
            if point_in_rect(ptr, lay.get_surge_btn()) {
                return Some(UiAction::TriggerSurge);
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
            if point_in_rect(ptr, lay.get_short_hedge_btn()) {
                return Some(UiAction::ToggleShortHedge);
            }
            if point_in_rect(ptr, lay.get_open_forge_btn()) {
                return Some(UiAction::ToggleCodex);
            }
            let assets: [AssetKind; 4] = AssetKind::all();
            for (idx, rect) in lay.get_asset_btns().iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(UiAction::BuyAsset(assets[idx]));
                }
            }
            let schools: [School; 5] = School::all();
            for (idx, rect) in lay.get_school_btns().iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(UiAction::SelectSchool(schools[idx]));
                }
            }
            let oc: Point = lay.get_orb_center();
            let dist: f32 = (ptr.get_x() - oc.get_x()).hypot(ptr.get_y() - oc.get_y());
            if dist <= lay.get_orb_radius() * 1.45 || point_in_rect(ptr, lay.get_center_panel()) {
                return Some(UiAction::PushStone);
            }
            None
        }
    }
}

/// Evaluates pointer click hit-testing across all active UI screens and modals.
///
/// # Arguments
///
/// - `&InputState` - Current frame input snapshot.
/// - `(f32, f32)` - Logical viewport `(width, height)`.
/// - `SafeAreaInsets` - Effective safe-area insets.
/// - `(UiScreen, MobileTab, CodexTab, bool, bool)` - `(screen, mobile_tab, codex_tab, has_dilemma, has_saved_run)`.
///
/// # Returns
///
/// - `Option<UiAction>` - Clicked interactive UI action, if any.
pub(crate) fn poll_ui_click(
    input: &InputState,
    vp: (f32, f32),
    insets: SafeAreaInsets,
    state: (UiScreen, MobileTab, CodexTab, bool, bool),
) -> Option<UiAction> {
    if !input.is_button_just_pressed(PointerButton::Primary) {
        return None;
    }
    hit_test_ui_point(input.get_pointer_position(), vp, insets, state)
}

/// Renders the complete safe-area-bounded UI layer across desktop, mobile portrait, and mobile landscape modes with strict stage-clipped VFX and opaque outer matte framing.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `(f32, f32)` - Active screen-shake offset `(dx, dy)`.
/// - `&HudView<'_>` - Live read-only game state snapshot.
/// - `&VfxEngine` - Live VFX engine whose stage-bounded pass renders inside the playable arena behind HUD chrome.
pub(crate) fn draw_hud_view(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    shake: (f32, f32),
    view: &HudView<'_>,
    vfx: &VfxEngine,
) {
    let ptr: Point = view.get_pointer();
    let safe: Rect = compute_safe_rect(vp_w, vp_h, view.get_safe_insets());
    let mode: LayoutMode = detect_layout_mode(vp_w, vp_h, safe);
    let is_mobile: bool = mode != LayoutMode::Desktop;
    if view.get_screen() == UiScreen::Title {
        draw_title_screen(ctx, safe, is_mobile, ptr, view);
        return;
    }
    let lay: UiLayout =
        compute_ui_layout(vp_w, vp_h, view.get_safe_insets(), view.get_mobile_tab());
    let panel: Rect = lay.get_center_panel();
    let hdr_h: f32 = if is_mobile { 64.0 } else { 72.0 };
    let gauge_y: f32 = lay.get_surge_btn().get_y() - if is_mobile { 14.0 } else { 26.0 };
    let dock_top: f32 = gauge_y - if is_mobile { 14.0 } else { 18.0 };
    draw_center_stage(ctx, shake, &lay, view);
    let stage_clip: Rect = Rect::new(
        panel.get_x() + 4.0,
        panel.get_y() + hdr_h,
        (panel.get_width() - 8.0).max(24.0),
        (dock_top - (panel.get_y() + hdr_h)).max(40.0),
    );
    vfx.render_stage(ctx, stage_clip);
    let matte: Color = Color::rgb(10, 14, 24);
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, panel.get_y().max(0.0)), matte);
    ctx.fill_rect(
        Rect::new(0.0, panel.bottom(), vp_w, (vp_h - panel.bottom()).max(0.0)),
        matte,
    );
    ctx.fill_rect(
        Rect::new(
            0.0,
            panel.get_y(),
            panel.get_x().max(0.0),
            panel.get_height(),
        ),
        matte,
    );
    ctx.fill_rect(
        Rect::new(
            panel.right(),
            panel.get_y(),
            (vp_w - panel.right()).max(0.0),
            panel.get_height(),
        ),
        matte,
    );
    draw_center_chrome(ctx, ptr, shake, &lay, view);
    draw_top_bar(ctx, ptr, &lay, view);
    match lay.get_mode() {
        LayoutMode::Desktop => {
            draw_left_panel(ctx, ptr, &lay, view);
            draw_right_panel(ctx, ptr, &lay, view);
        }
        LayoutMode::MobilePortrait | LayoutMode::MobileLandscape => {
            draw_mobile_drawer(ctx, ptr, &lay, view);
            draw_mobile_tab_dock(ctx, ptr, &lay, view);
        }
    }
    let school: School = view.get_prestige().get_school();
    let risk_pct: f64 = view.get_flow().collapse_risk(school) * 100.0;
    if view.get_flow().get_surge_secs() > 0.0 {
        let pulse_a: u8 = (56.0 + (view.get_anim_time() * 9.5).sin().abs() * 68.0) as u8;
        ctx.stroke_rect(
            Rect::new(2.0, 2.0, vp_w - 4.0, vp_h - 4.0),
            7.5,
            Color::rgba(255, 214, 72, pulse_a),
        );
        ctx.stroke_rect(
            Rect::new(8.0, 8.0, vp_w - 16.0, vp_h - 16.0),
            2.2,
            Color::rgba(142, 236, 255, (pulse_a as f32 * 0.82) as u8),
        );
    } else if view.get_flow().get_in_flow() {
        let pulse_a: u8 = (26.0 + (view.get_anim_time() * 4.5).sin().abs() * 38.0) as u8;
        ctx.stroke_rect(
            Rect::new(2.0, 2.0, vp_w - 4.0, vp_h - 4.0),
            4.8,
            Color::rgba(255, 212, 78, pulse_a),
        );
    }
    if view.get_flow().get_rollback_active() || risk_pct > 5.0 {
        let is_rb: bool = view.get_flow().get_rollback_active();
        let beat: f32 = (view.get_anim_time() * 14.0).sin().abs();
        let danger_a: u8 = if is_rb {
            (118.0 + beat * 94.0).clamp(0.0, 220.0) as u8
        } else {
            ((risk_pct as f32 * 4.5) + (view.get_anim_time() * 7.5).sin().abs() * 42.0)
                .clamp(18.0, 128.0) as u8
        };
        if is_rb {
            let vig_col: Color = Color::rgba(52, 6, 12, (82.0 + beat * 54.0) as u8);
            let vw: f32 = vp_w * 0.24;
            let vh: f32 = vp_h * 0.24;
            ctx.fill_triangle(
                Point::new(0.0, 0.0),
                Point::new(vw, 0.0),
                Point::new(0.0, vh),
                vig_col,
            );
            ctx.fill_triangle(
                Point::new(vp_w, 0.0),
                Point::new(vp_w - vw, 0.0),
                Point::new(vp_w, vh),
                vig_col,
            );
            ctx.fill_triangle(
                Point::new(0.0, vp_h),
                Point::new(vw, vp_h),
                Point::new(0.0, vp_h - vh),
                vig_col,
            );
            ctx.fill_triangle(
                Point::new(vp_w, vp_h),
                Point::new(vp_w - vw, vp_h),
                Point::new(vp_w, vp_h - vh),
                vig_col,
            );
            let crack_col: Color = Color::rgba(255, 84, 68, (150.0 + beat * 95.0) as u8);
            let crack_core: Color = Color::rgba(255, 224, 152, (125.0 + beat * 85.0) as u8);
            let reach: f32 = vp_w.min(vp_h) * 0.22;
            let corners: [(f32, f32, f32, f32); 4] = [
                (0.0, 0.0, 1.0, 1.0),
                (vp_w, 0.0, -1.0, 1.0),
                (0.0, vp_h, 1.0, -1.0),
                (vp_w, vp_h, -1.0, -1.0),
            ];
            for (cx_0, cy_0, dx, dy) in corners {
                let p0: Point = Point::new(cx_0, cy_0);
                let p1: Point = Point::new(cx_0 + dx * reach * 0.38, cy_0 + dy * reach * 0.24);
                let p2: Point = Point::new(cx_0 + dx * reach * 0.56, cy_0 + dy * reach * 0.54);
                let p3: Point = Point::new(cx_0 + dx * reach * 0.92, cy_0 + dy * reach * 0.72);
                let br: Point = Point::new(cx_0 + dx * reach * 0.30, cy_0 + dy * reach * 0.62);
                ctx.draw_line(p0, p1, 3.0, crack_col);
                ctx.draw_line(p1, p2, 2.2, crack_col);
                ctx.draw_line(p2, p3, 1.5, crack_col);
                ctx.draw_line(p1, br, 1.6, crack_col);
                ctx.draw_line(p0, p1, 1.1, crack_core);
                ctx.draw_line(p1, p2, 0.9, crack_core);
            }
        }
        ctx.stroke_rect(
            Rect::new(0.0, 0.0, vp_w, vp_h),
            if is_rb { 10.5 } else { 6.5 },
            Color::rgba(248, 62, 52, danger_a),
        );
    }
}

/// Computes the toast notification banner rectangle clear of the zone header across desktop, mobile portrait, and mobile landscape layouts.
///
/// # Arguments
///
/// - `&UiLayout` - Active responsive HUD layout.
/// - `&str` - Toast notification text.
/// - `f32` - Active display DPI scale factor.
///
/// # Returns
///
/// - `Rect` - Toast banner bounding rectangle.
pub(crate) fn compute_toast_rect(lay: &UiLayout, text: &str, scale: f32) -> Rect {
    let stage: Rect = lay.get_center_panel();
    match lay.get_mode() {
        LayoutMode::MobileLandscape => {
            let max_tw: f32 = (stage.get_width() - 12.0).max(120.0);
            let desired_tw: f32 = (measure_text_w(text, 11.2, scale) + 20.0).min(max_tw);
            Rect::new(
                stage.get_x() + (stage.get_width() - desired_tw) * 0.5,
                stage.get_y() + 92.0,
                desired_tw,
                26.0,
            )
        }
        LayoutMode::MobilePortrait => {
            let safe: Rect = lay.get_safe_rect();
            let max_tw: f32 = (safe.get_width() - 16.0).max(180.0);
            let desired_tw: f32 = (measure_text_w(text, 12.0, scale) + 28.0).min(max_tw);
            Rect::new(
                safe.get_x() + (safe.get_width() - desired_tw) * 0.5,
                (lay.get_bottom_nav().get_y() - 36.0).max(stage.get_y() + 72.0),
                desired_tw,
                30.0,
            )
        }
        LayoutMode::Desktop => {
            let max_tw: f32 = (stage.get_width() - 24.0).clamp(200.0, 480.0);
            let desired_tw: f32 = (measure_text_w(text, 12.4, scale) + 32.0).min(max_tw);
            Rect::new(
                stage.get_x() + (stage.get_width() - desired_tw) * 0.5,
                stage.get_y() + 126.0,
                desired_tw,
                30.0,
            )
        }
    }
}

/// Renders modal overlays, dilemma scrims, and transient toasts above the live VFX layer.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `&HudView<'_>` - Live read-only game state snapshot.
pub(crate) fn draw_hud_overlays(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    view: &HudView<'_>,
) {
    if view.get_screen() == UiScreen::Title {
        return;
    }
    let ptr: Point = view.get_pointer();
    let safe: Rect = compute_safe_rect(vp_w, vp_h, view.get_safe_insets());
    let mode: LayoutMode = detect_layout_mode(vp_w, vp_h, safe);
    let is_mobile: bool = mode != LayoutMode::Desktop;
    let lay: UiLayout =
        compute_ui_layout(vp_w, vp_h, view.get_safe_insets(), view.get_mobile_tab());
    if let Some(dilemma) = view.get_prestige().try_get_active_dilemma() {
        draw_dilemma_modal(
            ctx,
            Size::new(vp_w, vp_h),
            ptr,
            &lay,
            *dilemma,
            view.get_anim_time(),
        );
    }
    if view.get_toast_timer() > 0.0 && !view.get_toast_text().is_empty() {
        let toast_copy: String = clean_mobile_label(view.get_toast_text(), is_mobile);
        let tr: Rect = compute_toast_rect(&lay, &toast_copy, ctx.scale_factor());
        ctx.fill_rounded_rect(
            Rect::new(
                tr.get_x() - 2.0,
                tr.get_y() - 2.0,
                tr.get_width() + 4.0,
                tr.get_height() + 4.0,
            ),
            Color::rgba(255, 208, 78, 42),
            11.0,
        );
        ctx.fill_rounded_rect(tr, Color::rgba(14, 20, 32, 246), 9.0);
        ctx.stroke_rounded_rect(tr, 1.4, Color::rgba(255, 220, 106, 238), 9.0);
        let toast_font: f32 = if mode == LayoutMode::MobileLandscape {
            11.4
        } else {
            12.8
        };
        draw_centered_text(
            ctx,
            tr,
            &toast_copy,
            toast_font,
            Color::rgba(255, 242, 190, 255),
        );
    }
    match view.get_screen() {
        UiScreen::Paused => draw_pause_overlay(ctx, vp_w, vp_h, safe, is_mobile, ptr),
        UiScreen::Help => draw_help_overlay(ctx, vp_w, vp_h, safe, is_mobile, ptr),
        UiScreen::Codex => draw_codex_overlay(ctx, vp_w, vp_h, safe, ptr, view),
        UiScreen::Settings => draw_settings_overlay(ctx, vp_w, vp_h, safe, is_mobile, ptr, view),
        UiScreen::Title | UiScreen::Playing => {}
    }
}

/// Renders the monumental animated Olympus title screen with sculpted boulder diorama and Steam-ready menu controls.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Safe-area content rectangle.
/// - `bool` - Whether mobile touch typography is active.
/// - `Point` - Current pointer coordinate.
/// - `&HudView<'_>` - Live read-only game state snapshot.
fn draw_title_screen(
    ctx: &mut GameRenderContext<'_>,
    safe: Rect,
    is_mobile: bool,
    ptr: Point,
    view: &HudView<'_>,
) {
    let compact_h: bool = safe.get_height() < 460.0;
    let has_save: bool = view.get_has_saved_run();
    let tlay: TitleLayout = title_layout(safe, has_save, ctx.scale_factor());
    let badge_copy: &str = if safe.get_width() < 480.0 {
        UI_BADGE_MOBILE_ZH
    } else {
        UI_BADGE_ZH
    };
    let badge_font: f32 = if compact_h { 11.2 } else { 12.0 };
    let badge_r: Rect = tlay.get_badge_rect();
    ctx.fill_rounded_rect(badge_r, Color::rgba(14, 18, 30, 232), 14.0);
    ctx.stroke_rounded_rect(badge_r, 1.2, Color::rgba(255, 216, 100, 212), 14.0);
    draw_centered_text(
        ctx,
        badge_r,
        badge_copy,
        badge_font,
        Color::rgba(255, 236, 158, 252),
    );
    let anim: f32 = view.get_anim_time();
    draw_slope_diorama(
        ctx,
        tlay.get_diorama_rect(),
        view.get_icons(),
        StoneVisual {
            center: tlay.get_orb_center(),
            radius: tlay.get_orb_radius(),
            anim_time: anim,
            kick: ((anim * 2.2).sin() * 0.5 + 0.5) * 0.14,
            boulder_rot: anim * 0.55,
            stride_anim: anim * 3.1,
            stride_phase: (anim * 0.75) % 1.0,
            show_rhythm_guide: true,
            wide_rhythm: false,
            slope_deg: 22.0,
            zone: if has_save {
                view.get_flow().zone_at_altitude()
            } else {
                MountainZone::ScorchedRidge
            },
            in_flow: true,
            in_surge: false,
            rollback_active: false,
            risk_pct: 0.0,
            combo: 8,
            relic_count: (view.get_portfolio().owned_relic_count() as usize).max(3),
            momentum: 0.76,
        },
    );
    let card_r: Rect = tlay.get_card_rect();
    draw_monumental_panel(ctx, card_r, Color::rgba(255, 216, 102, 255), true, 184);
    let pad_x: f32 = tlay.get_card_pad_x();
    let text_x: f32 = card_r.get_x() + pad_x;
    let text_w: f32 = (card_r.get_width() - pad_x * 2.0).max(160.0);
    let title_font: f32 = tlay.get_title_font();
    draw_centered_text(
        ctx,
        Rect::new(text_x, tlay.get_title_y(), text_w, title_font * 1.18),
        UI_TITLE_ZH,
        title_font,
        Color::rgba(255, 248, 228, 255),
    );
    draw_centered_text(
        ctx,
        Rect::new(
            text_x,
            tlay.get_title_en_y(),
            text_w,
            if compact_h { 14.0 } else { 18.0 },
        ),
        UI_TITLE_EN,
        if compact_h { 10.4 } else { 11.6 },
        Color::rgba(255, 218, 104, 244),
    );
    let div_y: f32 = tlay.get_title_en_y() + if compact_h { 14.0 } else { 18.0 };
    let div_cx: f32 = card_r.get_x() + card_r.get_width() * 0.5;
    let div_hw: f32 = (text_w * 0.28).clamp(48.0, 132.0);
    if div_y + 2.0 < tlay.get_subtitle_y() {
        ctx.draw_line(
            Point::new(div_cx - div_hw, div_y),
            Point::new(div_cx - 8.0, div_y),
            1.0,
            Color::rgba(255, 218, 106, 132),
        );
        ctx.draw_line(
            Point::new(div_cx + 8.0, div_y),
            Point::new(div_cx + div_hw, div_y),
            1.0,
            Color::rgba(255, 218, 106, 132),
        );
        draw_diamond_stud(
            ctx,
            Point::new(div_cx, div_y),
            2.8,
            Color::rgba(255, 232, 146, 224),
        );
    }
    let sub_copy: String = if has_save {
        format!(
            "已存档：轮回 {} · 海拔 {:.0}% · 存在点 {} · 顿悟 {}",
            view.get_prestige().get_ascensions(),
            view.get_flow().get_altitude(),
            format_num(view.get_portfolio().get_essence()),
            view.get_prestige().get_insight()
        )
    } else if safe.get_width() < 620.0 {
        UI_SUBTITLE_MOBILE_ZH.to_string()
    } else {
        UI_SUBTITLE_ZH.to_string()
    };
    draw_centered_text(
        ctx,
        Rect::new(
            text_x,
            tlay.get_subtitle_y(),
            text_w,
            if compact_h { 16.0 } else { 22.0 },
        ),
        &sub_copy,
        if compact_h { 11.0 } else { 12.4 },
        Color::rgba(216, 230, 246, 245),
    );
    let pri_r: Rect = tlay.get_primary_btn();
    let new_r: Rect = tlay.get_new_run_btn();
    let codex_r: Rect = tlay.get_codex_btn();
    let set_r: Rect = tlay.get_settings_btn();
    let help_r: Rect = tlay.get_help_btn();
    let primary_lbl: &str = if has_save {
        if is_mobile {
            UI_BTN_CONTINUE_MOBILE_ZH
        } else {
            UI_BTN_CONTINUE_DESKTOP_ZH
        }
    } else if is_mobile {
        UI_BTN_START_MOBILE_ZH
    } else {
        UI_BTN_START_DESKTOP_ZH
    };
    draw_button(
        ctx,
        pri_r,
        primary_lbl,
        if compact_h { 14.0 } else { 15.2 },
        point_in_rect(ptr, pri_r),
        true,
        true,
    );
    if has_save {
        draw_button(
            ctx,
            new_r,
            UI_BTN_NEW_RUN_ZH,
            if compact_h { 12.6 } else { 13.6 },
            point_in_rect(ptr, new_r),
            false,
            true,
        );
    }
    let sec_font: f32 = if compact_h { 11.4 } else { 12.4 };
    draw_icon_button(
        ctx,
        codex_r,
        Some(view.get_icons().icon(IconKind::Codex)),
        if is_mobile {
            UI_BTN_CODEX_MOBILE_ZH
        } else {
            UI_BTN_CODEX_DESKTOP_ZH
        },
        sec_font,
        (point_in_rect(ptr, codex_r), false, true),
    );
    draw_icon_button(
        ctx,
        set_r,
        Some(view.get_icons().icon(IconKind::Settings)),
        if is_mobile {
            UI_BTN_SETTINGS_MOBILE_ZH
        } else {
            UI_BTN_SETTINGS_DESKTOP_ZH
        },
        sec_font,
        (point_in_rect(ptr, set_r), false, true),
    );
    draw_icon_button(
        ctx,
        help_r,
        Some(view.get_icons().icon(IconKind::Guide)),
        if is_mobile {
            UI_BTN_HELP_MOBILE_ZH
        } else {
            UI_BTN_HELP_DESKTOP_ZH
        },
        sec_font,
        (point_in_rect(ptr, help_r), false, true),
    );
}

/// Renders the safe-area-bounded top ledger bar with Essence medallion, synergy/zone telemetry, milestone strip, and icon controls.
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
    let right_limit: f32 = if mode == LayoutMode::Desktop {
        lay.get_codex_btn().get_x()
    } else {
        lay.get_mute_btn().get_x()
    };
    let max_ledger_w: f32 = (right_limit - text_x - 10.0).max(80.0);
    let syn_cnt: usize = SynergyKind::count_active(
        view.get_prestige().get_school(),
        view.get_portfolio().get_relic_mask(),
    );
    if mode == LayoutMode::MobileLandscape {
        let line: String = format!(
            "{} (+{}/s · 顿悟{} x{:.1})",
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
            14.5,
            Color::rgba(255, 232, 134, 255),
        );
    } else {
        let bal_font: f32 = if mode == LayoutMode::MobilePortrait {
            17.0
        } else {
            20.0
        } + lp * 2.0;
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
                "+{}/s · 顿悟{} · 羁绊{}",
                format_num(view.get_passive_eps()),
                view.get_prestige().get_insight(),
                syn_cnt
            )
        } else {
            format!(
                "+{}/s · 顿悟 {} · 淬炼 {} · 全局 x{:.2} · {:.0} FPS",
                format_num(view.get_passive_eps()),
                view.get_prestige().get_insight(),
                view.get_prestige().get_tragic_resolve(),
                view.get_prestige().global_multiplier(),
                view.get_fps()
            )
        };
        draw_fitted_text(
            ctx,
            Point::new(text_x, bar.get_y() + 31.0),
            max_ledger_w,
            &sub_text,
            11.0,
            Color::rgba(186, 210, 238, 240),
        );
    }
    if mode == LayoutMode::Desktop {
        let ms_w: f32 = (bar.get_width() - 690.0).clamp(200.0, 390.0);
        let ms_x: f32 = bar.get_x() + (bar.get_width() - ms_w) * 0.5 - 26.0;
        if ms_x > text_x + 210.0 && ms_x + ms_w < lay.get_codex_btn().get_x() - 10.0 {
            let ms_box: Rect = Rect::new(ms_x, bar.get_y() + 8.0, ms_w, 44.0);
            ctx.fill_rounded_rect(ms_box, Color::rgba(16, 22, 34, 236), 10.0);
            ctx.stroke_rounded_rect(ms_box, 1.1, Color::rgba(255, 214, 96, 118), 10.0);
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
                11.0,
                Color::rgba(248, 240, 212, 250),
            );
            let bar_bg: Rect = Rect::new(ms_x + 10.0, ms_box.get_y() + 28.0, ms_w - 20.0, 7.0);
            ctx.fill_rounded_rect(bar_bg, Color::rgba(30, 38, 54, 236), 3.5);
            let ms_frac: f32 = view.get_milestone_frac().clamp(0.0, 1.0);
            if ms_frac > 0.005 {
                let fill_w: f32 = (bar_bg.get_width() * ms_frac).max(4.0);
                ctx.fill_rounded_rect(
                    Rect::new(bar_bg.get_x(), bar_bg.get_y(), fill_w, 7.0),
                    Color::rgba(255, 214, 86, 250),
                    3.5,
                );
            }
        }
    }
    let muted: bool = view.get_settings().get_muted();
    let sound_icon: ImageBuffer = icons.icon(if muted {
        IconKind::SoundOff
    } else {
        IconKind::SoundOn
    });
    if mode == LayoutMode::Desktop {
        let codex_lbl: String = format!("圣物 {}/6", view.get_portfolio().owned_relic_count());
        draw_icon_button(
            ctx,
            lay.get_codex_btn(),
            Some(icons.icon(IconKind::Codex)),
            &codex_lbl,
            11.8,
            (point_in_rect(ptr, lay.get_codex_btn()), syn_cnt > 0, true),
        );
        draw_icon_button(
            ctx,
            lay.get_mute_btn(),
            Some(sound_icon),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_mute_btn()), false, true),
        );
        draw_icon_button(
            ctx,
            lay.get_settings_btn(),
            Some(icons.icon(IconKind::Settings)),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_settings_btn()), false, true),
        );
        draw_icon_button(
            ctx,
            lay.get_help_btn(),
            Some(icons.icon(IconKind::Guide)),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_help_btn()), false, true),
        );
        draw_icon_button(
            ctx,
            lay.get_pause_btn(),
            Some(icons.icon(IconKind::Pause)),
            UI_BTN_PAUSE_ZH,
            11.6,
            (point_in_rect(ptr, lay.get_pause_btn()), false, true),
        );
    } else {
        draw_icon_button(
            ctx,
            lay.get_mute_btn(),
            Some(sound_icon),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_mute_btn()), false, true),
        );
        draw_icon_button(
            ctx,
            lay.get_codex_btn(),
            Some(icons.icon(IconKind::Codex)),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_codex_btn()), syn_cnt > 0, true),
        );
        draw_icon_button(
            ctx,
            lay.get_settings_btn(),
            Some(icons.icon(IconKind::Settings)),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_settings_btn()), false, true),
        );
        draw_icon_button(
            ctx,
            lay.get_pause_btn(),
            Some(icons.icon(IconKind::Pause)),
            "",
            11.0,
            (point_in_rect(ptr, lay.get_pause_btn()), false, true),
        );
    }
}

/// Renders one economic production asset card with discounted marginal cost and affordability highlight.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Asset card rectangle.
/// - `(usize, AssetKind, bool)` - `(hotkey_idx, asset_kind, compact_mobile)`.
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
    let cost: f64 = port.asset_cost_with_discount(kind, view.get_asset_discount());
    let owned: u32 = port.asset_count(kind);
    let afford: bool = port.get_essence() >= cost;
    let hovered: bool = point_in_rect(ptr, rect);
    let bg: Color = if afford {
        if hovered {
            Color::rgba(36, 52, 74, 248)
        } else {
            Color::rgba(22, 32, 48, 240)
        }
    } else {
        Color::rgba(15, 20, 31, 214)
    };
    let border: Color = if afford {
        if hovered {
            Color::rgba(255, 224, 112, 245)
        } else {
            Color::rgba(104, 238, 168, 178)
        }
    } else {
        Color::rgba(136, 162, 198, 52)
    };
    ctx.fill_rounded_rect(rect, bg, 10.0);
    if afford {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() + 2.0,
                rect.get_y() + 2.0,
                (rect.get_width() - 4.0).max(2.0),
                rect.get_height() * 0.36,
            ),
            Color::rgba(255, 255, 255, if hovered { 26 } else { 14 }),
            8.0,
        );
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() + 2.0,
                rect.get_y() + 6.0,
                3.0,
                (rect.get_height() - 12.0).max(4.0),
            ),
            if hovered {
                Color::rgba(255, 226, 114, 245)
            } else {
                Color::rgba(104, 238, 168, 225)
            },
            1.5,
        );
    }
    ctx.stroke_rounded_rect(rect, if afford { 1.4 } else { 1.0 }, border, 10.0);
    let isz: f32 = (rect.get_height() * 0.62).clamp(24.0, 34.0);
    ctx.draw_image(
        Rect::new(
            rect.get_x() + 8.0,
            rect.get_y() + (rect.get_height() - isz) * 0.5,
            isz,
            isz,
        ),
        view.get_icons().icon(IconKind::for_asset(kind)),
    );
    let tx: f32 = rect.get_x() + isz + 14.0;
    let tw: f32 = (rect.right() - tx - 10.0).max(48.0);
    let title: String = if compact {
        format!("{} ×{}", kind.name_zh(), owned)
    } else {
        format!("[{}] {}  ×{}", idx + 1, kind.name_zh(), owned)
    };
    draw_fitted_text(
        ctx,
        Point::new(tx, rect.get_y() + 6.0),
        tw,
        &title,
        if compact { 11.4 } else { 12.2 },
        if afford {
            Color::rgba(246, 250, 255, 252)
        } else {
            Color::rgba(164, 180, 202, 220)
        },
    );
    if compact {
        draw_fitted_text(
            ctx,
            Point::new(tx, rect.get_y() + rect.get_height() * 0.40),
            tw,
            kind.desc_zh(),
            9.6,
            Color::rgba(198, 218, 242, 234),
        );
        let cost_lbl: String = format!("费用 {}", format_num(cost));
        draw_fitted_text(
            ctx,
            Point::new(tx, rect.get_y() + rect.get_height() * 0.70),
            tw,
            &cost_lbl,
            10.2,
            if afford {
                Color::rgba(128, 246, 178, 250)
            } else {
                Color::rgba(154, 170, 194, 214)
            },
        );
    } else {
        let sub: String = format!("{} · 费用 {}", kind.desc_zh(), format_num(cost));
        draw_fitted_text(
            ctx,
            Point::new(tx, rect.get_y() + rect.get_height() * 0.52),
            tw,
            &sub,
            10.8,
            if afford {
                Color::rgba(128, 246, 178, 248)
            } else {
                Color::rgba(142, 158, 182, 202)
            },
        );
    }
}

/// Renders one philosophical doctrine card with classical emblem icon and active highlight.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Rect` - Doctrine card rectangle.
/// - `School` - Philosophical doctrine represented by this card.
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
        Color::rgba(36, 48, 70, 248)
    } else if hovered {
        Color::rgba(28, 36, 54, 236)
    } else {
        Color::rgba(19, 24, 36, 224)
    };
    ctx.fill_rounded_rect(rect, bg, 9.0);
    if is_active || hovered {
        ctx.fill_rounded_rect(
            Rect::new(
                rect.get_x() + 2.0,
                rect.get_y() + 2.0,
                (rect.get_width() - 4.0).max(2.0),
                rect.get_height() * 0.40,
            ),
            Color::rgba(
                sc_col.get_red(),
                sc_col.get_green(),
                sc_col.get_blue(),
                if is_active { 32 } else { 16 },
            ),
            7.0,
        );
    }
    ctx.stroke_rounded_rect(
        rect,
        if is_active { 1.7 } else { 1.0 },
        if is_active {
            sc_col
        } else {
            Color::rgba(255, 255, 255, 48)
        },
        9.0,
    );
    let isz: f32 = (rect.get_height() * 0.56).clamp(16.0, 22.0);
    ctx.draw_image(
        Rect::new(
            rect.get_x() + 6.0,
            rect.get_y() + (rect.get_height() - isz) * 0.5,
            isz,
            isz,
        ),
        view.get_icons().icon(IconKind::for_school(school)),
    );
    let label_rect: Rect = Rect::new(
        rect.get_x() + isz + 7.0,
        rect.get_y(),
        (rect.get_width() - isz - 10.0).max(28.0),
        rect.get_height(),
    );
    draw_centered_text(
        ctx,
        label_rect,
        school.name_zh(),
        11.6,
        if is_active {
            sc_col
        } else {
            Color::rgba(226, 236, 248, 238)
        },
    );
}

/// Renders the desktop left panel containing economic assets, five philosophical doctrines, and Eternal Return ascension.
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
        13.0,
        Color::rgba(255, 228, 134, 252),
    );
    let assets: [AssetKind; 4] = AssetKind::all();
    for (idx, rect) in lay.get_asset_btns().iter().enumerate() {
        draw_asset_card(ctx, *rect, (idx, assets[idx], false), ptr, view);
    }
    let school_hdr_y: f32 = lay.get_school_btns()[0].get_y() - 21.0;
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, school_hdr_y),
        panel.get_width() - 28.0,
        UI_SCHOOL_HEADER_ZH,
        12.4,
        Color::rgba(168, 218, 255, 250),
    );
    let schools: [School; 5] = School::all();
    for (idx, rect) in lay.get_school_btns().iter().enumerate() {
        draw_school_card(ctx, *rect, schools[idx], ptr, view);
    }
    let desc_y: f32 = lay.get_school_btns()[4].bottom() + 7.0;
    if desc_y + 16.0 < lay.get_ascend_btn().get_y() {
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + 14.0, desc_y),
            panel.get_width() - 28.0,
            active_school.desc_zh(),
            10.8,
            active_school.color(),
        );
    }
    if desc_y + 34.0 < lay.get_ascend_btn().get_y() {
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + 14.0, desc_y + 17.0),
            panel.get_width() - 28.0,
            active_school.tradeoff_zh(),
            10.2,
            Color::rgba(202, 218, 240, 242),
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
        12.4,
        point_in_rect(ptr, lay.get_ascend_btn()),
        pending > 0,
        pending > 0,
    );
}

/// Renders the playable boulder slope diorama spanning continuously down to the panel floor behind HUD chrome and stage VFX.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `(f32, f32)` - Active camera shake offset.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_center_stage(
    ctx: &mut GameRenderContext<'_>,
    shake: (f32, f32),
    lay: &UiLayout,
    view: &HudView<'_>,
) {
    let panel: Rect = lay.get_center_panel();
    let flow: &FlowEngine = view.get_flow();
    let school: School = view.get_prestige().get_school();
    let zone: MountainZone = flow.zone_at_altitude();
    let in_flow: bool = flow.get_in_flow();
    let in_surge: bool = flow.get_surge_secs() > 0.0;
    let risk_pct: f64 = flow.collapse_risk(school) * 100.0;
    let oc: Point = lay.get_orb_center();
    let cx: f32 = oc.get_x() + shake.0;
    let cy: f32 = oc.get_y() + shake.1;
    let zoom_scale: f32 = (1.0 + view.get_camera_zoom()).clamp(0.88, 1.16);
    let base_r: f32 = lay.get_orb_radius() * zoom_scale;
    let pulse: f32 =
        flow.get_stone_pulse() * (base_r * 0.09) + (view.get_anim_time() * 3.1).sin() * 1.8;
    let wide_rhythm: bool = view.get_portfolio().has_relic(RelicKind::ChalkOfAtlas);
    let stage_rect: Rect = Rect::new(
        panel.get_x(),
        panel.get_y(),
        panel.get_width(),
        panel.get_height(),
    );
    draw_slope_diorama(
        ctx,
        stage_rect,
        view.get_icons(),
        StoneVisual {
            center: Point::new(cx, cy),
            radius: base_r + pulse,
            anim_time: view.get_anim_time(),
            kick: view.get_impact_kick(),
            boulder_rot: view.get_display_boulder_rot(),
            stride_anim: view.get_display_stride_anim(),
            stride_phase: flow.get_stride_phase(),
            show_rhythm_guide: view.get_settings().get_rhythm_guide(),
            wide_rhythm,
            slope_deg: zone.slope_degrees(),
            zone,
            in_flow,
            in_surge,
            rollback_active: flow.get_rollback_active(),
            risk_pct,
            combo: flow.get_combo(),
            relic_count: view.get_portfolio().owned_relic_count() as usize,
            momentum: flow.get_momentum(),
        },
    );
}

/// Renders the center arena monumental frame, top zone header strip, pending pot plate, dark obsidian bottom dock, gauges, and action buttons cleanly above stage VFX.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Point` - Current pointer coordinate.
/// - `(f32, f32)` - Active camera shake offset.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_center_chrome(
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
    let zone: MountainZone = flow.zone_at_altitude();
    let weather: WeatherKind = flow.get_weather();
    let in_flow: bool = flow.get_in_flow();
    let in_surge: bool = flow.get_surge_secs() > 0.0;
    let risk_pct: f64 = flow.collapse_risk(school) * 100.0;
    let accent: Color = if flow.get_rollback_active() || risk_pct > 7.5 {
        Color::rgba(255, 86, 68, 255)
    } else if in_surge {
        Color::rgba(255, 224, 92, 255)
    } else if in_flow {
        Color::rgba(255, 210, 82, 255)
    } else {
        zone.accent_color()
    };
    let glow_active: bool = flow.get_rollback_active() || (in_flow || in_surge);
    let pad_x: f32 = if is_mobile { 10.0 } else { 16.0 };
    let gauge_y: f32 = lay.get_surge_btn().get_y() - if is_mobile { 14.0 } else { 26.0 };
    let dock_top: f32 = gauge_y - if is_mobile { 15.0 } else { 19.0 };
    let dock_rect: Rect = Rect::new(
        panel.get_x() + 2.0,
        dock_top,
        (panel.get_width() - 4.0).max(20.0),
        (panel.bottom() - dock_top - 2.0).max(40.0),
    );
    ctx.fill_rounded_rect(dock_rect, Color::rgba(9, 13, 23, 240), 10.0);
    ctx.draw_line(
        Point::new(dock_rect.get_x() + 10.0, dock_rect.get_y() + 0.5),
        Point::new(dock_rect.right() - 10.0, dock_rect.get_y() + 0.5),
        1.0,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 118),
    );
    draw_monumental_panel(ctx, panel, accent, glow_active, 0);
    let hdr_strip: Rect = Rect::new(
        panel.get_x() + 5.0,
        panel.get_y() + 4.0,
        panel.get_width() - 10.0,
        if is_mobile { 60.0 } else { 68.0 },
    );
    ctx.fill_rounded_rect(hdr_strip, Color::rgba(9, 13, 23, 228), 10.0);
    ctx.stroke_rounded_rect(
        hdr_strip,
        0.9,
        Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 72),
        10.0,
    );
    let bar_w: f32 = (panel.get_width() - pad_x * 2.0).max(120.0);
    let pill_w: f32 = if is_mobile { 116.0 } else { 148.0 };
    let flow_pill: Rect = Rect::new(
        panel.right() - pill_w - pad_x,
        panel.get_y() + 8.0,
        pill_w,
        22.0,
    );
    let header_str: String = format!(
        "{} ({:.0}°) · {}",
        zone.name_zh(),
        zone.slope_degrees(),
        weather.name_zh()
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + pad_x, panel.get_y() + 10.0),
        (flow_pill.get_x() - panel.get_x() - pad_x - 8.0).max(80.0),
        &header_str,
        if is_mobile { 11.4 } else { 12.8 },
        zone.accent_color(),
    );
    ctx.fill_rounded_rect(
        flow_pill,
        if in_surge {
            Color::rgba(255, 168, 42, 250)
        } else if in_flow {
            Color::rgba(236, 180, 46, 245)
        } else {
            Color::rgba(22, 28, 42, 232)
        },
        11.0,
    );
    ctx.stroke_rounded_rect(
        flow_pill,
        1.1,
        if in_surge || in_flow {
            Color::rgba(255, 248, 200, 250)
        } else {
            Color::rgba(130, 168, 218, 78)
        },
        11.0,
    );
    draw_centered_text(
        ctx,
        flow_pill,
        if in_surge {
            UI_SURGE_ACTIVE_ZH
        } else if in_flow {
            UI_FLOW_ACTIVE_ZH
        } else {
            UI_FLOW_IDLE_ZH
        },
        10.2,
        if in_surge || in_flow {
            Color::rgba(14, 16, 24, 255)
        } else {
            Color::rgba(186, 206, 232, 236)
        },
    );
    let alt: f32 = flow.get_altitude();
    let mult: f64 = flow.altitude_multiplier(school);
    let bar_y: f32 = panel.get_y() + if is_mobile { 33.0 } else { 39.0 };
    let alt_lbl: String = format!(
        "海拔 {:.0}% · 倍率 x{:.1} · 滑坡风险 {:.1}% · {}",
        alt,
        mult,
        risk_pct,
        weather.effect_zh()
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + pad_x, bar_y),
        bar_w,
        &alt_lbl,
        if is_mobile { 10.6 } else { 11.8 },
        if risk_pct > 6.0 {
            Color::rgba(255, 132, 106, 255)
        } else {
            Color::rgba(236, 244, 254, 250)
        },
    );
    let track_h: f32 = if is_mobile { 8.0 } else { 10.0 };
    let track: Rect = Rect::new(
        panel.get_x() + pad_x,
        bar_y + if is_mobile { 15.0 } else { 18.0 },
        bar_w,
        track_h,
    );
    ctx.fill_rounded_rect(track, Color::rgba(22, 28, 42, 242), track_h * 0.5);
    ctx.fill_rounded_rect(
        Rect::new(
            track.get_x() + track.get_width() * 0.5,
            track.get_y(),
            track.get_width() * 0.5,
            track_h,
        ),
        Color::rgba(240, 72, 62, 42),
        track_h * 0.5,
    );
    for tick_pct in [0.25_f32, 0.50, 0.75] {
        let tx: f32 = track.get_x() + track.get_width() * tick_pct;
        ctx.draw_line(
            Point::new(tx, track.get_y()),
            Point::new(tx, track.bottom()),
            1.2,
            Color::rgba(255, 255, 255, 92),
        );
    }
    let fill_col: Color = zone.accent_color();
    let fill_w: f32 = (track.get_width() * (alt / 100.0).clamp(0.0, 1.0)).max(5.0);
    ctx.fill_rounded_rect(
        Rect::new(track.get_x(), track.get_y(), fill_w, track_h),
        fill_col,
        track_h * 0.5,
    );
    ctx.fill_rounded_rect(
        Rect::new(
            track.get_x() + 1.0,
            track.get_y() + 1.0,
            (fill_w - 2.0).max(2.0),
            track_h * 0.42,
        ),
        Color::rgba(255, 255, 245, 72),
        track_h * 0.25,
    );
    if alt > 1.5 {
        ctx.fill_circle(
            Point::new(track.get_x() + fill_w, track.get_y() + track_h * 0.5),
            track_h * 0.48,
            Color::rgba(255, 252, 232, 236),
        );
    }
    let oc: Point = lay.get_orb_center();
    let cy: f32 = oc.get_y() + shake.1;
    let zoom_scale: f32 = (1.0 + view.get_camera_zoom()).clamp(0.88, 1.16);
    let base_r: f32 = lay.get_orb_radius() * zoom_scale;
    let pot_val: f64 = flow.get_pending_pot() * mult;
    let tight_stage: bool = panel.get_height() < 325.0;
    let plate_w: f32 = if is_mobile { 172.0 } else { 224.0 };
    let plate_h: f32 = if tight_stage {
        24.0
    } else if is_mobile {
        34.0
    } else {
        44.0
    };
    let plate_y: f32 = if tight_stage {
        hdr_strip.bottom() + 4.0
    } else {
        (hdr_strip.bottom() + 6.0)
            .min(cy - base_r - plate_h - 10.0)
            .max(hdr_strip.bottom() + 4.0)
    };
    let pot_plate: Rect = Rect::new(
        panel.get_x() + (panel.get_width() - plate_w) * 0.5,
        plate_y,
        plate_w,
        plate_h,
    );
    ctx.fill_rounded_rect(pot_plate, Color::rgba(10, 14, 24, 224), 10.0);
    ctx.stroke_rounded_rect(pot_plate, 1.2, Color::rgba(255, 234, 162, 185), 10.0);
    let pot_str: String = format!("待结算奖池 {}", format_num(pot_val));
    if tight_stage {
        draw_centered_text(
            ctx,
            pot_plate,
            &pot_str,
            11.8,
            Color::rgba(255, 238, 164, 255),
        );
    } else {
        draw_centered_text(
            ctx,
            Rect::new(
                pot_plate.get_x(),
                pot_plate.get_y() + 2.0,
                plate_w,
                plate_h * 0.54,
            ),
            &pot_str,
            if is_mobile { 12.6 } else { 15.8 },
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
            if is_mobile { 9.0 } else { 10.2 },
            Color::rgba(198, 220, 246, 238),
        );
    }
    if flow.get_rollback_active() {
        let alert_w: f32 = (panel.get_width() - 28.0).clamp(210.0, 380.0);
        let alert_r: Rect = Rect::new(
            panel.get_x() + (panel.get_width() - alert_w) * 0.5,
            cy - 30.0,
            alert_w,
            60.0,
        );
        ctx.fill_rounded_rect(
            Rect::new(
                alert_r.get_x() - 4.0,
                alert_r.get_y() - 4.0,
                alert_r.get_width() + 8.0,
                alert_r.get_height() + 8.0,
            ),
            Color::rgba(255, 64, 52, 86),
            15.0,
        );
        ctx.fill_rounded_rect(alert_r, Color::rgba(156, 18, 22, 248), 12.0);
        ctx.stroke_rounded_rect(alert_r, 2.2, Color::rgba(255, 236, 138, 252), 12.0);
        let catch_lbl: String = format!(
            "{} ({:.2}s)",
            if is_mobile {
                UI_ROLLBACK_CATCH_MOBILE_ZH
            } else {
                UI_ROLLBACK_CATCH_ZH
            },
            flow.get_rollback_timer().max(0.0)
        );
        draw_centered_text(
            ctx,
            Rect::new(alert_r.get_x(), alert_r.get_y() + 4.0, alert_w, 34.0),
            &catch_lbl,
            13.4,
            Color::rgba(255, 248, 212, 255),
        );
        let rb_frac: f32 = (flow.get_rollback_timer() / BASE_ROLLBACK_WINDOW_SECS).clamp(0.0, 1.0);
        let bar_r: Rect = Rect::new(
            alert_r.get_x() + 14.0,
            alert_r.bottom() - 14.0,
            alert_w - 28.0,
            6.5,
        );
        ctx.fill_rounded_rect(bar_r, Color::rgba(48, 8, 12, 238), 3.2);
        ctx.fill_rounded_rect(
            Rect::new(
                bar_r.get_x(),
                bar_r.get_y(),
                (bar_r.get_width() * rb_frac).max(4.0),
                6.5,
            ),
            Color::rgba(255, 226, 112, 252),
            3.2,
        );
    }
    let half_gw: f32 = (bar_w - 10.0) * 0.5;
    let stam_frac: f32 = (flow.get_stamina() / MAX_GAUGE_VALUE).clamp(0.0, 1.0);
    let grip_frac: f32 = (flow.get_grip() / MAX_GAUGE_VALUE).clamp(0.0, 1.0);
    let stam_lbl: String = format!("体力 {:.0}%", flow.get_stamina());
    let grip_lbl: String = format!("抓地 {:.0}%", flow.get_grip());
    let lbl_font: f32 = if is_mobile { 9.8 } else { 10.5 };
    let lbl_y: f32 = gauge_y - if is_mobile { 12.5 } else { 14.0 };
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + pad_x, lbl_y),
        half_gw,
        &stam_lbl,
        lbl_font,
        Color::rgba(132, 246, 178, 245),
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + pad_x + half_gw + 10.0, lbl_y),
        half_gw,
        &grip_lbl,
        lbl_font,
        if grip_frac < 0.35 {
            Color::rgba(255, 118, 96, 250)
        } else {
            Color::rgba(146, 210, 255, 245)
        },
    );
    let stam_r: Rect = Rect::new(panel.get_x() + pad_x, gauge_y, half_gw, 7.0);
    let grip_r: Rect = Rect::new(
        panel.get_x() + pad_x + half_gw + 10.0,
        gauge_y,
        half_gw,
        7.0,
    );
    let stam_fill_w: f32 = (half_gw * stam_frac).max(3.0);
    ctx.fill_rounded_rect(stam_r, Color::rgba(22, 28, 42, 236), 3.5);
    ctx.fill_rounded_rect(
        Rect::new(stam_r.get_x(), stam_r.get_y(), stam_fill_w, 7.0),
        Color::rgba(92, 236, 158, 248),
        3.5,
    );
    ctx.fill_rounded_rect(
        Rect::new(
            stam_r.get_x() + 1.0,
            stam_r.get_y() + 1.0,
            (stam_fill_w - 2.0).max(2.0),
            2.6,
        ),
        Color::rgba(255, 255, 250, 74),
        1.3,
    );
    let grip_fill_w: f32 = (half_gw * grip_frac).max(3.0);
    ctx.fill_rounded_rect(grip_r, Color::rgba(22, 28, 42, 236), 3.5);
    ctx.fill_rounded_rect(
        Rect::new(grip_r.get_x(), grip_r.get_y(), grip_fill_w, 7.0),
        if grip_frac < 0.35 {
            Color::rgba(255, 96, 78, 250)
        } else {
            Color::rgba(116, 198, 255, 248)
        },
        3.5,
    );
    ctx.fill_rounded_rect(
        Rect::new(
            grip_r.get_x() + 1.0,
            grip_r.get_y() + 1.0,
            (grip_fill_w - 2.0).max(2.0),
            2.6,
        ),
        Color::rgba(255, 255, 250, 74),
        1.3,
    );
    let can_surge: bool = flow.can_activate_surge();
    let surge_base: &str = if is_mobile {
        UI_BTN_SURGE_MOBILE_ZH
    } else {
        UI_BTN_SURGE_DESKTOP_ZH
    };
    let surge_lbl: String = if in_surge {
        format!("冲刺中 {:.1}s", flow.get_surge_secs())
    } else if flow.get_surge_cooldown() > 0.1 {
        format!("冷却 {:.0}s", flow.get_surge_cooldown())
    } else {
        surge_base.to_string()
    };
    draw_button(
        ctx,
        lay.get_surge_btn(),
        &surge_lbl,
        if is_mobile { 12.0 } else { 12.8 },
        point_in_rect(ptr, lay.get_surge_btn()),
        can_surge || in_surge,
        can_surge,
    );
    let can_cashout: bool = flow.get_pending_pot() > 0.01 && !flow.get_rollback_active();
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
        if is_mobile { 12.2 } else { 13.0 },
        point_in_rect(ptr, lay.get_cashout_btn()),
        can_cashout,
        can_cashout,
    );
    if !is_mobile {
        let mom_y: f32 = panel.bottom() - 52.0;
        let mom_lbl: String = format!(
            "心流动量 {:.0}% · 连击 {}x · 完美步频 {}连 · 登顶 {} · 绝境稳石 {}",
            flow.get_momentum() * 100.0,
            flow.get_combo(),
            flow.get_stride_streak(),
            flow.get_total_summits(),
            flow.get_total_near_miss_saves()
        );
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + pad_x, mom_y),
            bar_w,
            &mom_lbl,
            11.0,
            Color::rgba(202, 222, 246, 245),
        );
        let mom_track: Rect = Rect::new(panel.get_x() + pad_x, mom_y + 19.0, bar_w, 8.0);
        ctx.fill_rounded_rect(mom_track, Color::rgba(24, 30, 44, 238), 4.0);
        let mom_w: f32 = (mom_track.get_width() * flow.get_momentum().clamp(0.0, 1.0)).max(3.0);
        ctx.fill_rounded_rect(
            Rect::new(mom_track.get_x(), mom_track.get_y(), mom_w, 8.0),
            if in_surge || in_flow {
                Color::rgba(255, 216, 82, 252)
            } else {
                Color::rgba(96, 196, 255, 245)
            },
            4.0,
        );
    }
}

/// Renders the multi-band gradient Essence Index chart with HIGH/LOW callouts, entry cost lines, and live beacon.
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
    ctx.stroke_rounded_rect(snapped, 1.0, Color::rgba(132, 186, 248, 86), 10.0);
    for g_idx in 1..4 {
        let gy: f32 = (cy + ch_box * (g_idx as f32 / 4.0)).round() + 0.5;
        ctx.draw_line(
            Point::new(cx + 8.0, gy),
            Point::new(cx + cw_box - 8.0, gy),
            1.0,
            Color::rgba(164, 206, 255, 26),
        );
    }
    let hist: &VecDeque<f64> = market.get_history();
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
    let fill_a: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        72,
    );
    let fill_b: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        44,
    );
    let fill_c: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        22,
    );
    let fill_d: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        8,
    );
    let glow_wide: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        34,
    );
    let glow_line: Color = Color::rgba(
        phase_col.get_red(),
        phase_col.get_green(),
        phase_col.get_blue(),
        78,
    );
    let crest_col: Color = Color::rgba(
        phase_col.get_red().saturating_add(58),
        phase_col.get_green().saturating_add(58),
        phase_col.get_blue().saturating_add(58),
        255,
    );
    let mut last_pt: Point = Point::new((cx + pad_x).round() + 0.5, base_y);
    let hist_len: usize = hist.len();
    for idx in 1..hist_len {
        let prev_v: f64 = hist[idx - 1];
        let curr_v: f64 = hist[idx];
        let x0: f32 = (cx + pad_x + cw * ((idx - 1) as f32 / (hist_len - 1) as f32)).round() + 0.5;
        let x1: f32 = (cx + pad_x + cw * (idx as f32 / (hist_len - 1) as f32)).round() + 0.5;
        let y0: f32 =
            (cy + pad_y + ch * (1.0 - ((prev_v - lo) / span).clamp(0.0, 1.0) as f32)).round() + 0.5;
        let y1: f32 =
            (cy + pad_y + ch * (1.0 - ((curr_v - lo) / span).clamp(0.0, 1.0) as f32)).round() + 0.5;
        let band_cols: [Color; 4] = [fill_a, fill_b, fill_c, fill_d];
        for (b_idx, &b_col) in band_cols.iter().enumerate() {
            let t0: f32 = b_idx as f32 * 0.25;
            let t1: f32 = (b_idx + 1) as f32 * 0.25;
            let ay0: f32 = y0 + (base_y - y0) * t0;
            let ay1: f32 = y1 + (base_y - y1) * t0;
            let by0: f32 = y0 + (base_y - y0) * t1;
            let by1: f32 = y1 + (base_y - y1) * t1;
            ctx.fill_triangle(
                Point::new(x0, by0),
                Point::new(x0, ay0),
                Point::new(x1, ay1),
                b_col,
            );
            ctx.fill_triangle(
                Point::new(x0, by0),
                Point::new(x1, ay1),
                Point::new(x1, by1),
                b_col,
            );
        }
        if idx % 2 == 0 {
            let delta_norm: f32 =
                (((curr_v - prev_v).abs() / (span * 0.14)).clamp(0.08, 1.0)) as f32;
            let bar_h: f32 = (ch * 0.20 * delta_norm).clamp(2.0, 16.0);
            let bar_col: Color = if curr_v >= prev_v {
                Color::rgba(92, 236, 164, 68)
            } else {
                Color::rgba(255, 96, 86, 68)
            };
            ctx.fill_rect(Rect::new(x1 - 1.2, base_y - bar_h, 2.4, bar_h), bar_col);
        }
        ctx.draw_line(Point::new(x0, y0), Point::new(x1, y1), 5.6, glow_wide);
        ctx.draw_line(Point::new(x0, y0), Point::new(x1, y1), 3.0, glow_line);
        ctx.draw_line(Point::new(x0, y0), Point::new(x1, y1), 1.9, phase_col);
        ctx.draw_line(
            Point::new(x0, y0 - 0.5),
            Point::new(x1, y1 - 0.5),
            0.95,
            crest_col,
        );
        last_pt = Point::new(x1, y1);
    }
    ctx.draw_line(
        Point::new(cx + pad_x, last_pt.get_y()),
        Point::new(cx + cw_box - pad_x, last_pt.get_y()),
        0.9,
        Color::rgba(
            phase_col.get_red(),
            phase_col.get_green(),
            phase_col.get_blue(),
            64,
        ),
    );
    if port.get_shards() > 1e-4 {
        let avg_t: f32 = ((port.get_shard_avg_cost() - lo) / span).clamp(0.0, 1.0) as f32;
        let avg_y: f32 = (cy + pad_y + ch * (1.0 - avg_t)).round() + 0.5;
        let mut dx: f32 = cx + pad_x;
        while dx < cx + pad_x + cw {
            ctx.draw_line(
                Point::new(dx, avg_y),
                Point::new((dx + 6.0).min(cx + pad_x + cw), avg_y),
                1.2,
                Color::rgba(255, 224, 108, 225),
            );
            dx += 10.0;
        }
        let pill: Rect = Rect::new(cx + pad_x + 2.0, (avg_y - 13.0).max(cy + 14.0), 34.0, 12.0);
        ctx.fill_rounded_rect(pill, Color::rgba(36, 30, 14, 225), 3.5);
        draw_centered_text(
            ctx,
            pill,
            UI_CHART_AVG_ZH,
            8.6,
            Color::rgba(255, 232, 134, 250),
        );
    }
    if port.get_short_stake() > 1e-4 {
        let sh_t: f32 = ((port.get_short_entry_price() - lo) / span).clamp(0.0, 1.0) as f32;
        let sh_y: f32 = (cy + pad_y + ch * (1.0 - sh_t)).round() + 0.5;
        let mut dx: f32 = cx + pad_x;
        while dx < cx + pad_x + cw {
            ctx.draw_line(
                Point::new(dx, sh_y),
                Point::new((dx + 6.0).min(cx + pad_x + cw), sh_y),
                1.2,
                Color::rgba(212, 132, 255, 225),
            );
            dx += 10.0;
        }
        let pill: Rect = Rect::new(cx + pad_x + 40.0, (sh_y - 13.0).max(cy + 14.0), 34.0, 12.0);
        ctx.fill_rounded_rect(pill, Color::rgba(34, 18, 48, 225), 3.5);
        draw_centered_text(
            ctx,
            pill,
            UI_CHART_SHORT_ZH,
            8.6,
            Color::rgba(226, 174, 255, 250),
        );
    }
    ctx.draw_text(
        Point::new(cx + 8.0, cy + 3.0),
        format!("HIGH {:.0}", hi),
        9.5,
        Color::rgba(196, 220, 246, 224),
    );
    ctx.draw_text(
        Point::new(cx + 8.0, cy + ch_box - 14.0),
        format!("LOW {:.0}", lo),
        9.5,
        Color::rgba(196, 220, 246, 224),
    );
    let beacon_r: f32 = 6.5 + (view.get_anim_time() * 4.8).sin().abs() * 3.8;
    ctx.fill_circle(
        last_pt,
        beacon_r * 1.45,
        Color::rgba(
            phase_col.get_red(),
            phase_col.get_green(),
            phase_col.get_blue(),
            36,
        ),
    );
    ctx.fill_circle(
        last_pt,
        beacon_r,
        Color::rgba(
            phase_col.get_red(),
            phase_col.get_green(),
            phase_col.get_blue(),
            86,
        ),
    );
    ctx.fill_circle(last_pt, 3.8, phase_col);
    ctx.fill_circle(last_pt, 1.9, Color::rgba(255, 255, 250, 255));
    let live_str: String = format!("{:.1}", market.get_price());
    let live_pill: Rect = Rect::new(
        (last_pt.get_x() - 52.0).max(cx + 58.0),
        (last_pt.get_y() - 8.0).clamp(cy + 4.0, cy + ch_box - 19.0),
        42.0,
        15.0,
    );
    ctx.fill_rounded_rect(live_pill, Color::rgba(10, 14, 24, 236), 4.5);
    ctx.stroke_rounded_rect(live_pill, 1.0, phase_col, 4.5);
    draw_centered_text(
        ctx,
        live_pill,
        &live_str,
        9.2,
        Color::rgba(255, 250, 236, 252),
    );
}

/// Collects active temporary philosophical buff descriptions and active relic synergies for display.
///
/// # Arguments
///
/// - `&PrestigeState` - Live philosophy and prestige state.
/// - `u16` - Owned mythic relic bitmask.
///
/// # Returns
///
/// - `Vec<String>` - Active synergy and buff badge strings.
fn active_buff_lines(pres: &PrestigeState, relic_mask: u16) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for syn_kind in SynergyKind::active_for(pres.get_school(), relic_mask) {
        lines.push(format!(
            "★ 羁绊 · {} ({})",
            syn_kind.name_zh(),
            syn_kind.desc_zh()
        ));
    }
    if pres.get_buff_flow_secs() > 0.1 {
        lines.push(format!("黄金心流态 {:.0}s", pres.get_buff_flow_secs()));
    }
    if pres.get_buff_frenzy_secs() > 0.1 {
        lines.push(format!(
            "伊壁鸠鲁 3x 狂潮 {:.0}s",
            pres.get_buff_frenzy_secs()
        ));
    }
    if pres.get_buff_zen_secs() > 0.1 {
        lines.push(format!(
            "无为逍遥 3.5x 被动 {:.0}s",
            pres.get_buff_zen_secs()
        ));
    }
    if pres.get_buff_active_secs() > 0.1 {
        lines.push(format!(
            "有为精进 2.5x 点击 {:.0}s",
            pres.get_buff_active_secs()
        ));
    }
    if pres.get_buff_market_lock_secs() > 0.1 {
        lines.push(format!(
            "斯多葛市场护盾 {:.0}s",
            pres.get_buff_market_lock_secs()
        ));
    }
    if pres.get_buff_chaos_secs() > 0.1 {
        lines.push(format!("混沌波动翻倍 {:.0}s", pres.get_buff_chaos_secs()));
    }
    if pres.get_buff_grip_shield_secs() > 0.1 {
        lines.push(format!(
            "崩崖无滑护盾 {:.0}s",
            pres.get_buff_grip_shield_secs()
        ));
    }
    lines
}

/// Renders the desktop right market panel with live Essence Index chart, Long/Sell/Short Hedge deck, active synergies, and Relic Forge CTA.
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
    draw_glass_panel(ctx, panel, phase_col, false);
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 13.0),
        panel.get_width() - 28.0,
        UI_RIGHT_HEADER_ZH,
        13.0,
        Color::rgba(168, 218, 255, 252),
    );
    let price_line: String = format!(
        "存在指数 {:.1}  [{}]  波动 {:.1}%",
        market.get_price(),
        phase.name_zh(),
        market.get_volatility_index() * 100.0
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 42.0),
        panel.get_width() - 28.0,
        &price_line,
        15.0,
        phase_col,
    );
    let shards: f64 = port.get_shards();
    let long_pnl_pct: f64 = if shards > 1e-4 && port.get_shard_avg_cost() > 1.0 {
        ((market.get_price() - port.get_shard_avg_cost()) / port.get_shard_avg_cost()) * 100.0
    } else {
        0.0
    };
    let short_stake: f64 = port.get_short_stake();
    let short_pnl: f64 = port.short_unrealized_pnl(market.get_price());
    let pos_line: String = if short_stake > 1e-4 {
        format!(
            "多头 {:.2} ({:+.1}%) · 空单 {} ({:+.0})",
            shards,
            long_pnl_pct,
            format_num(short_stake),
            short_pnl
        )
    } else {
        format!(
            "持仓 {:.2} 金碎片 · 均价 {:.1} ({:+.1}%)",
            shards,
            port.get_shard_avg_cost(),
            long_pnl_pct
        )
    };
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 68.0),
        panel.get_width() - 28.0,
        &pos_line,
        11.2,
        Color::rgba(206, 224, 244, 242),
    );
    let arb_line: String = format!(
        "累计套利 {} · 单笔最佳 {}",
        format_num(port.get_total_arbitrage_profit()),
        format_num(port.get_best_single_trade())
    );
    draw_fitted_text(
        ctx,
        Point::new(panel.get_x() + 14.0, panel.get_y() + 89.0),
        panel.get_width() - 28.0,
        &arb_line,
        10.8,
        Color::rgba(154, 192, 224, 225),
    );
    let chart_top: f32 = panel.get_y() + 112.0;
    let chart_h: f32 = (lay.get_buy_shard_btn().get_y() - chart_top - 10.0).max(80.0);
    let chart: Rect = Rect::new(
        panel.get_x() + 14.0,
        chart_top,
        panel.get_width() - 28.0,
        chart_h,
    );
    draw_market_chart(ctx, chart, view);
    let can_buy: bool = port.get_essence() >= 20.0;
    let can_sell: bool = shards > 1e-4;
    let can_short: bool = short_stake > 1e-4 || port.get_essence() >= 45.0;
    draw_button(
        ctx,
        lay.get_buy_shard_btn(),
        UI_BTN_BUY_SHARD_DESKTOP_ZH,
        11.6,
        point_in_rect(ptr, lay.get_buy_shard_btn()),
        false,
        can_buy,
    );
    draw_button(
        ctx,
        lay.get_sell_shard_btn(),
        UI_BTN_SELL_SHARD_DESKTOP_ZH,
        11.6,
        point_in_rect(ptr, lay.get_sell_shard_btn()),
        can_sell && long_pnl_pct > 0.0,
        can_sell,
    );
    draw_button(
        ctx,
        lay.get_short_hedge_btn(),
        if short_stake > 1e-4 {
            UI_BTN_SHORT_CLOSE_DESKTOP_ZH
        } else {
            UI_BTN_SHORT_OPEN_DESKTOP_ZH
        },
        11.6,
        point_in_rect(ptr, lay.get_short_hedge_btn()),
        short_stake > 1e-4 && short_pnl > 0.0,
        can_short,
    );
    let buff_y: f32 = lay.get_buy_shard_btn().bottom() + 14.0;
    let max_buff_bottom: f32 = lay.get_open_forge_btn().get_y() - 10.0;
    if buff_y + 34.0 < max_buff_bottom {
        draw_fitted_text(
            ctx,
            Point::new(panel.get_x() + 14.0, buff_y),
            panel.get_width() - 28.0,
            UI_BUFF_HEADER_ZH,
            12.4,
            Color::rgba(255, 228, 136, 248),
        );
        let buffs: Vec<String> = active_buff_lines(view.get_prestige(), port.get_relic_mask());
        if buffs.is_empty() {
            draw_fitted_text(
                ctx,
                Point::new(panel.get_x() + 14.0, buff_y + 22.0),
                panel.get_width() - 28.0,
                UI_NO_BUFF_ZH,
                10.8,
                Color::rgba(154, 174, 198, 220),
            );
        } else {
            for (idx, line) in buffs.iter().enumerate() {
                let row_y: f32 = buff_y + 21.0 + idx as f32 * 26.0;
                if row_y + 22.0 > max_buff_bottom {
                    break;
                }
                let br: Rect =
                    Rect::new(panel.get_x() + 14.0, row_y, panel.get_width() - 28.0, 22.0);
                ctx.fill_rounded_rect(br, Color::rgba(28, 40, 60, 232), 7.0);
                ctx.stroke_rounded_rect(br, 1.0, Color::rgba(255, 218, 98, 165), 7.0);
                draw_fitted_text(
                    ctx,
                    Point::new(br.get_x() + 8.0, br.get_y() + 4.0),
                    br.get_width() - 16.0,
                    line,
                    10.6,
                    Color::rgba(255, 240, 182, 252),
                );
            }
        }
    }
    draw_icon_button(
        ctx,
        lay.get_open_forge_btn(),
        Some(view.get_icons().icon(IconKind::Codex)),
        UI_BTN_OPEN_FORGE_ZH,
        12.2,
        (
            point_in_rect(ptr, lay.get_open_forge_btn()),
            view.get_prestige().get_insight() >= 2 && port.owned_relic_count() < 6,
            true,
        ),
    );
}

/// Renders the active mobile drawer (`Assets`, `Market`, or `Philosophy`) for mobile portrait and landscape layouts.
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
                12.0,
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
            let short_stake: f64 = port.get_short_stake();
            let short_pnl: f64 = port.short_unrealized_pnl(market.get_price());
            let hdr: String = format!(
                "指数 {:.1} ({}) · 多 {:.1} · 空 {}",
                market.get_price(),
                phase.name_zh(),
                shards,
                format_num(short_stake)
            );
            draw_fitted_text(
                ctx,
                Point::new(drawer.get_x() + 12.0, drawer.get_y() + 9.0),
                drawer.get_width() - 24.0,
                &hdr,
                12.0,
                phase_col,
            );
            let chart_top: f32 = drawer.get_y() + 31.0;
            let chart_h: f32 = (lay.get_buy_shard_btn().get_y() - chart_top - 8.0).max(46.0);
            let chart: Rect = Rect::new(
                drawer.get_x() + 10.0,
                chart_top,
                drawer.get_width() - 20.0,
                chart_h,
            );
            draw_market_chart(ctx, chart, view);
            let can_buy: bool = port.get_essence() >= 20.0;
            let can_sell: bool = shards > 1e-4;
            let can_short: bool = short_stake > 1e-4 || port.get_essence() >= 45.0;
            draw_button(
                ctx,
                lay.get_buy_shard_btn(),
                UI_BTN_BUY_SHARD_MOBILE_ZH,
                11.6,
                point_in_rect(ptr, lay.get_buy_shard_btn()),
                false,
                can_buy,
            );
            draw_button(
                ctx,
                lay.get_sell_shard_btn(),
                UI_BTN_SELL_SHARD_MOBILE_ZH,
                11.6,
                point_in_rect(ptr, lay.get_sell_shard_btn()),
                can_sell && pnl_pct > 0.0,
                can_sell,
            );
            draw_button(
                ctx,
                lay.get_short_hedge_btn(),
                if short_stake > 1e-4 {
                    UI_BTN_SHORT_CLOSE_MOBILE_ZH
                } else {
                    UI_BTN_SHORT_OPEN_MOBILE_ZH
                },
                11.6,
                point_in_rect(ptr, lay.get_short_hedge_btn()),
                short_stake > 1e-4 && short_pnl > 0.0,
                can_short,
            );
        }
        MobileTab::Philosophy => {
            draw_fitted_text(
                ctx,
                Point::new(drawer.get_x() + 12.0, drawer.get_y() + 10.0),
                drawer.get_width() - 24.0,
                UI_SCHOOL_HEADER_ZH,
                12.0,
                Color::rgba(168, 218, 255, 252),
            );
            let schools: [School; 5] = School::all();
            for (idx, rect) in lay.get_school_btns().iter().enumerate() {
                draw_school_card(ctx, *rect, schools[idx], ptr, view);
            }
            let desc_y: f32 = lay.get_school_btns()[4].bottom() + 4.0;
            if desc_y + 13.0 < lay.get_ascend_btn().get_y() {
                draw_fitted_text(
                    ctx,
                    Point::new(drawer.get_x() + 12.0, desc_y),
                    drawer.get_width() - 24.0,
                    active_school.desc_zh(),
                    10.4,
                    active_school.color(),
                );
            }
            let pending: u64 = view.get_prestige().pending_insight(port.get_run_essence());
            let ascend_lbl: String = if pending > 0 {
                format!("轮回 +{} 顿悟", pending)
            } else {
                format!("轮回需 {}", format_num(ASCEND_THRESHOLD))
            };
            draw_button(
                ctx,
                lay.get_ascend_btn(),
                &ascend_lbl,
                11.6,
                point_in_rect(ptr, lay.get_ascend_btn()),
                pending > 0,
                pending > 0,
            );
            draw_button(
                ctx,
                lay.get_open_forge_btn(),
                UI_BTN_CODEX_MOBILE_ZH,
                11.6,
                point_in_rect(ptr, lay.get_open_forge_btn()),
                false,
                true,
            );
        }
    }
}

/// Renders the segmented three-tab dock on mobile portrait and landscape layouts.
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
            11.4,
            (hovered, selected, true),
        );
    }
}

/// Renders the safe-area-bounded philosophical dilemma and mountain encounter modal.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `Size` - Viewport dimensions for full-screen dim scrim.
/// - `Point` - Current pointer position.
/// - `&UiLayout` - Precomputed safe-area HUD geometry.
/// - `DilemmaKind` - Active dilemma variant.
/// - `f32` - Elapsed animation clock in seconds.
fn draw_dilemma_modal(
    ctx: &mut GameRenderContext<'_>,
    vp: Size,
    ptr: Point,
    lay: &UiLayout,
    dilemma: DilemmaKind,
    anim_time: f32,
) {
    ctx.fill_rect(
        Rect::new(0.0, 0.0, vp.get_width(), vp.get_height()),
        Color::rgba(4, 6, 12, 178),
    );
    let card: Rect = lay.get_dilemma_card();
    let is_mobile: bool = lay.get_mode() != LayoutMode::Desktop;
    let (title, desc, opt_a, opt_b): (&str, &str, &str, &str) = dilemma.copy_zh();
    let clean_title: String = clean_mobile_label(title, is_mobile);
    let clean_a: String = clean_mobile_label(opt_a, is_mobile);
    let clean_b: String = clean_mobile_label(opt_b, is_mobile);
    let halo_a: u8 = (46.0 + (anim_time * 3.8).sin().abs() * 44.0) as u8;
    ctx.fill_rounded_rect(
        Rect::new(
            card.get_x() - 6.0,
            card.get_y() - 6.0,
            card.get_width() + 12.0,
            card.get_height() + 12.0,
        ),
        Color::rgba(255, 206, 76, halo_a),
        18.0,
    );
    draw_monumental_panel(ctx, card, Color::rgba(255, 216, 92, 255), true, 250);
    draw_fitted_text(
        ctx,
        Point::new(card.get_x() + 16.0, card.get_y() + 14.0),
        card.get_width() - 32.0,
        &clean_title,
        if is_mobile { 14.0 } else { 16.0 },
        Color::rgba(255, 236, 148, 255),
    );
    draw_fitted_text(
        ctx,
        Point::new(card.get_x() + 16.0, card.get_y() + 42.0),
        card.get_width() - 32.0,
        desc,
        if is_mobile { 11.2 } else { 12.6 },
        Color::rgba(232, 242, 254, 252),
    );
    let btn_a: Rect = lay.get_dilemma_a_btn();
    let btn_b: Rect = lay.get_dilemma_b_btn();
    draw_button(
        ctx,
        btn_a,
        &clean_a,
        11.0,
        point_in_rect(ptr, btn_a),
        true,
        true,
    );
    draw_button(
        ctx,
        btn_b,
        &clean_b,
        11.0,
        point_in_rect(ptr, btn_b),
        point_in_rect(ptr, btn_b),
        true,
    );
    ctx.stroke_rounded_rect(btn_b, 1.5, Color::rgba(136, 214, 255, 215), 11.0);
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
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(4, 6, 12, 188));
    let (card, btns): (Rect, [Rect; 6]) = pause_modal_rects(safe);
    draw_glass_panel(ctx, card, Color::rgba(255, 214, 96, 255), true);
    draw_centered_text(
        ctx,
        Rect::new(card.get_x(), card.get_y() + 14.0, card.get_width(), 34.0),
        UI_PAUSE_TITLE_ZH,
        19.5,
        Color::rgba(255, 234, 154, 255),
    );
    let labels: [&str; 6] = [
        if is_mobile {
            UI_BTN_RESUME_MOBILE_ZH
        } else {
            UI_BTN_RESUME_DESKTOP_ZH
        },
        UI_BTN_SAVE_NOW_ZH,
        if is_mobile {
            UI_BTN_CODEX_MOBILE_ZH
        } else {
            UI_BTN_CODEX_DESKTOP_ZH
        },
        if is_mobile {
            UI_BTN_SETTINGS_MOBILE_ZH
        } else {
            UI_BTN_SETTINGS_DESKTOP_ZH
        },
        if is_mobile {
            UI_BTN_HELP_MOBILE_ZH
        } else {
            UI_BTN_HELP_DESKTOP_ZH
        },
        UI_BTN_TITLE_ZH,
    ];
    for (idx, rect) in btns.iter().enumerate() {
        draw_button(
            ctx,
            *rect,
            labels[idx],
            13.2,
            point_in_rect(ptr, *rect),
            idx == 0,
            true,
        );
    }
}

/// Renders the Ascension Codex, Relic Forge, Achievements, Quotes, and Run History modal.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `Rect` - Safe-area content rectangle.
/// - `Point` - Current pointer position.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_codex_overlay(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    safe: Rect,
    ptr: Point,
    view: &HudView<'_>,
) {
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(4, 6, 12, 198));
    let (card, tabs, relic_rects, back): (Rect, [Rect; 4], [Rect; 6], Rect) =
        codex_modal_rects(safe);
    draw_glass_panel(ctx, card, Color::rgba(255, 214, 96, 255), true);
    let hdr_str: String = format!(
        "{}  ·  当前可用顿悟 {}",
        UI_CODEX_TITLE_ZH,
        view.get_prestige().get_insight()
    );
    draw_centered_text(
        ctx,
        Rect::new(card.get_x(), card.get_y() + 12.0, card.get_width(), 28.0),
        &hdr_str,
        17.5,
        Color::rgba(255, 236, 158, 255),
    );
    let active_tab: CodexTab = view.get_codex_tab();
    let all_tabs: [CodexTab; 4] = CodexTab::all();
    for (idx, rect) in tabs.iter().enumerate() {
        let tab: CodexTab = all_tabs[idx];
        draw_button(
            ctx,
            *rect,
            tab.label_zh(),
            12.0,
            point_in_rect(ptr, *rect),
            tab == active_tab,
            true,
        );
    }
    let body_x: f32 = card.get_x() + 16.0;
    let body_w: f32 = card.get_width() - 32.0;
    let body_y: f32 = tabs[0].bottom() + 10.0;
    let body_bottom: f32 = back.get_y() - 10.0;
    let port: &Portfolio = view.get_portfolio();
    let pres: &PrestigeState = view.get_prestige();
    let flow: &FlowEngine = view.get_flow();
    match active_tab {
        CodexTab::Relics => {
            let all_relics: [RelicKind; 6] = RelicKind::all();
            for (idx, rect) in relic_rects.iter().enumerate() {
                let relic: RelicKind = all_relics[idx];
                let owned: bool = port.has_relic(relic);
                let can_buy: bool = !owned && pres.get_insight() >= relic.insight_cost();
                let hov: bool = point_in_rect(ptr, *rect);
                let col: Color = relic.color();
                ctx.fill_rounded_rect(
                    *rect,
                    if owned {
                        Color::rgba(18, 44, 42, 248)
                    } else if can_buy && hov {
                        Color::rgba(46, 54, 72, 248)
                    } else {
                        Color::rgba(16, 21, 33, 236)
                    },
                    10.0,
                );
                if owned || can_buy {
                    ctx.fill_rounded_rect(
                        Rect::new(
                            rect.get_x() + 2.0,
                            rect.get_y() + 2.0,
                            (rect.get_width() - 4.0).max(2.0),
                            rect.get_height() * 0.28,
                        ),
                        if owned {
                            Color::rgba(82, 236, 168, 28)
                        } else {
                            Color::rgba(col.get_red(), col.get_green(), col.get_blue(), 22)
                        },
                        8.0,
                    );
                }
                ctx.stroke_rounded_rect(
                    *rect,
                    if owned {
                        1.9
                    } else if can_buy {
                        1.5
                    } else {
                        1.0
                    },
                    if owned {
                        Color::rgba(82, 236, 168, 245)
                    } else if can_buy {
                        Color::rgba(255, 224, 108, 228)
                    } else {
                        Color::rgba(130, 152, 184, 64)
                    },
                    10.0,
                );
                let med_sz: f32 = 36.0;
                let med_cx: f32 = rect.get_x() + 8.0 + med_sz * 0.5;
                let med_cy: f32 = rect.get_y() + 9.0 + med_sz * 0.5;
                ctx.fill_circle(
                    Point::new(med_cx, med_cy),
                    med_sz * 0.58,
                    Color::rgba(
                        col.get_red(),
                        col.get_green(),
                        col.get_blue(),
                        if owned { 86 } else { 36 },
                    ),
                );
                ctx.draw_image(
                    Rect::new(rect.get_x() + 8.0, rect.get_y() + 9.0, med_sz, med_sz),
                    view.get_icons().icon(IconKind::for_relic(relic)),
                );
                let badge: String = if owned {
                    UI_RELIC_OWNED_ZH.to_string()
                } else if can_buy {
                    format!("点击锻造 · 消耗 {} 顿悟", relic.insight_cost())
                } else {
                    format!("锻造需 {} 顿悟", relic.insight_cost())
                };
                draw_fitted_text(
                    ctx,
                    Point::new(rect.get_x() + 50.0, rect.get_y() + 10.0),
                    rect.get_width() - 58.0,
                    relic.name_zh(),
                    13.6,
                    col,
                );
                draw_fitted_text(
                    ctx,
                    Point::new(rect.get_x() + 50.0, rect.get_y() + 30.0),
                    rect.get_width() - 58.0,
                    relic.desc_zh(),
                    10.2,
                    Color::rgba(226, 238, 250, 245),
                );
                if rect.get_height() >= 86.0 {
                    draw_fitted_text(
                        ctx,
                        Point::new(rect.get_x() + 12.0, rect.get_y() + 54.0),
                        rect.get_width() - 24.0,
                        UI_RELIC_SYNERGY_HINTS_ZH[idx],
                        10.0,
                        Color::rgba(255, 224, 132, 230),
                    );
                }
                let cta_r: Rect = Rect::new(
                    rect.get_x() + 10.0,
                    rect.bottom() - 32.0,
                    rect.get_width() - 20.0,
                    24.0,
                );
                if can_buy {
                    draw_button(ctx, cta_r, &badge, 10.8, hov, true, true);
                } else {
                    ctx.fill_rounded_rect(
                        cta_r,
                        if owned {
                            Color::rgba(24, 62, 48, 224)
                        } else {
                            Color::rgba(22, 28, 42, 210)
                        },
                        7.0,
                    );
                    ctx.stroke_rounded_rect(
                        cta_r,
                        1.0,
                        if owned {
                            Color::rgba(116, 244, 174, 175)
                        } else {
                            Color::rgba(130, 152, 184, 72)
                        },
                        7.0,
                    );
                    draw_centered_text(
                        ctx,
                        cta_r,
                        &badge,
                        10.8,
                        if owned {
                            Color::rgba(128, 248, 182, 252)
                        } else {
                            Color::rgba(156, 172, 196, 212)
                        },
                    );
                }
            }
            let active_syns: Vec<SynergyKind> =
                SynergyKind::active_for(pres.get_school(), port.get_relic_mask());
            let syn_summary: String = if active_syns.is_empty() {
                UI_SYN_EMPTY_ZH.to_string()
            } else {
                let names: Vec<&str> = active_syns
                    .iter()
                    .map(|s: &SynergyKind| s.name_zh())
                    .collect();
                format!(
                    "★ 当前已激活 {} 项羁绊：{}",
                    active_syns.len(),
                    names.join(" · ")
                )
            };
            let syn_y: f32 = if card.get_height() < 360.0 {
                back.get_y() - 22.0
            } else {
                body_bottom - 24.0
            };
            draw_fitted_text(
                ctx,
                Point::new(body_x, syn_y),
                body_w,
                &syn_summary,
                if card.get_height() < 360.0 {
                    10.8
                } else {
                    11.8
                },
                Color::rgba(255, 232, 134, 250),
            );
        }
        CodexTab::Achievements => {
            let mask: u32 = pres.get_achievement_mask();
            let count: u32 = AchievementId::count_unlocked(mask);
            let sum_lbl: String =
                format!("已解锁成就 {}/12  ·  永久全局加成 +{}%", count, count * 3);
            draw_fitted_text(
                ctx,
                Point::new(body_x, body_y),
                body_w,
                &sum_lbl,
                12.2,
                Color::rgba(255, 228, 132, 250),
            );
            let cols: usize = if card.get_width() < 540.0 { 2 } else { 3 };
            let rows: usize = 12 / cols;
            let gap: f32 = 7.0;
            let cw: f32 = (body_w - gap * (cols - 1) as f32) / cols as f32;
            let ch: f32 = ((body_bottom - body_y - 26.0) - gap * (rows - 1) as f32) / rows as f32;
            for (idx, ach) in AchievementId::all().iter().enumerate() {
                let col: usize = idx % cols;
                let row: usize = idx / cols;
                let r: Rect = Rect::new(
                    body_x + col as f32 * (cw + gap),
                    body_y + 24.0 + row as f32 * (ch + gap),
                    cw,
                    ch,
                );
                let ok: bool = AchievementId::is_unlocked(mask, *ach);
                ctx.fill_rounded_rect(
                    r,
                    if ok {
                        Color::rgba(32, 46, 62, 244)
                    } else {
                        Color::rgba(15, 20, 30, 224)
                    },
                    8.0,
                );
                ctx.stroke_rounded_rect(
                    r,
                    1.1,
                    if ok {
                        Color::rgba(255, 216, 92, 215)
                    } else {
                        Color::rgba(128, 146, 174, 54)
                    },
                    8.0,
                );
                let prefix: &str = if ok { "★ " } else { "○ " };
                let t_str: String = format!("{prefix}{}", ach.title_zh());
                draw_fitted_text(
                    ctx,
                    Point::new(r.get_x() + 8.0, r.get_y() + 6.0),
                    r.get_width() - 16.0,
                    &t_str,
                    11.8,
                    if ok {
                        Color::rgba(255, 236, 148, 255)
                    } else {
                        Color::rgba(156, 172, 196, 210)
                    },
                );
                draw_fitted_text(
                    ctx,
                    Point::new(r.get_x() + 8.0, r.get_y() + 24.0),
                    r.get_width() - 16.0,
                    ach.desc_zh(),
                    10.0,
                    Color::rgba(196, 212, 234, 228),
                );
            }
        }
        CodexTab::Quotes => {
            let mask: u16 = pres.get_codex_mask();
            let row_h: f32 =
                ((body_bottom - body_y) / CodexCatalog::count() as f32).clamp(32.0, 48.0);
            for idx in 0..CodexCatalog::count() {
                let ry: f32 = body_y + idx as f32 * row_h;
                if ry + 28.0 > body_bottom {
                    break;
                }
                let unlocked: bool = (mask & (1_u16 << idx)) != 0;
                let r: Rect = Rect::new(body_x, ry, body_w, row_h - 4.0);
                ctx.fill_rounded_rect(r, Color::rgba(18, 24, 38, 232), 7.0);
                ctx.stroke_rounded_rect(
                    r,
                    1.0,
                    if unlocked {
                        Color::rgba(255, 214, 96, 132)
                    } else {
                        Color::rgba(120, 140, 168, 48)
                    },
                    7.0,
                );
                if unlocked {
                    let (author, work, quote): (&str, &str, &str) = CodexCatalog::entry(idx);
                    let line: String = format!("{author} {work}：「{quote}」");
                    draw_fitted_text(
                        ctx,
                        Point::new(r.get_x() + 10.0, r.get_y() + (r.get_height() - 14.0) * 0.5),
                        r.get_width() - 20.0,
                        &line,
                        11.2,
                        Color::rgba(246, 242, 222, 250),
                    );
                } else {
                    draw_fitted_text(
                        ctx,
                        Point::new(r.get_x() + 10.0, r.get_y() + (r.get_height() - 14.0) * 0.5),
                        r.get_width() - 20.0,
                        UI_CODEX_LOCKED_ZH,
                        10.8,
                        Color::rgba(138, 154, 178, 198),
                    );
                }
            }
        }
        CodexTab::Stats => {
            let stats_lines: [String; 5] = [
                format!(
                    "累计推石 {} 次 · 完美步频 {} 次 (最高 {} 连) · 绝境稳石 {} 次",
                    flow.get_total_pushes(),
                    flow.get_total_perfect_strides(),
                    flow.get_best_stride_streak(),
                    flow.get_total_near_miss_saves()
                ),
                format!(
                    "累计登顶 {} 次 · 滑坡跌落 {} 次 · 悲剧淬炼 {} 点 (+{}% 全局)",
                    flow.get_total_summits(),
                    flow.get_total_collapses(),
                    pres.get_tragic_resolve(),
                    pres.get_tragic_resolve() * 4
                ),
                format!(
                    "生涯总存在点 {} · 峰值现金 {} · 累计套利 {} · 单笔最佳 {}",
                    format_num(port.get_lifetime_essence()),
                    format_num(port.get_peak_essence()),
                    format_num(port.get_total_arbitrage_profit()),
                    format_num(port.get_best_single_trade())
                ),
                format!(
                    "永恒轮回 {} 次 · 悖论抉择 {} 次 · 已铸圣物 {}/6 · 累计时长 {:.0}s",
                    pres.get_ascensions(),
                    pres.get_dilemmas_resolved(),
                    port.owned_relic_count(),
                    pres.get_total_play_secs()
                ),
                UI_HISTORY_HEADER_ZH.to_string(),
            ];
            for (idx, line) in stats_lines.iter().enumerate() {
                draw_fitted_text(
                    ctx,
                    Point::new(body_x, body_y + idx as f32 * 24.0),
                    body_w,
                    line,
                    11.8,
                    if idx == 4 {
                        Color::rgba(255, 224, 118, 250)
                    } else {
                        Color::rgba(226, 238, 252, 248)
                    },
                );
            }
            let hist_y: f32 = body_y + 126.0;
            let hist: &Vec<RunRecord> = pres.get_run_history();
            if hist.is_empty() {
                draw_fitted_text(
                    ctx,
                    Point::new(body_x, hist_y),
                    body_w,
                    UI_NO_HISTORY_ZH,
                    11.4,
                    Color::rgba(154, 174, 198, 224),
                );
            } else {
                for (idx, rec) in hist.iter().rev().enumerate() {
                    let ry: f32 = hist_y + idx as f32 * 22.0;
                    if ry + 18.0 > body_bottom {
                        break;
                    }
                    let row_str: String = format!(
                        "轮回 #{} · {} · 产出 {} · 登顶 {} · 绝境稳石 {} · 耗时 {:.0}s",
                        rec.get_ascension_num(),
                        rec.get_school().name_zh(),
                        format_num(rec.get_run_essence()),
                        rec.get_summits(),
                        rec.get_near_misses(),
                        rec.get_play_secs()
                    );
                    draw_fitted_text(
                        ctx,
                        Point::new(body_x, ry),
                        body_w,
                        &row_str,
                        11.0,
                        Color::rgba(208, 224, 246, 242),
                    );
                }
            }
        }
    }
    draw_button(
        ctx,
        back,
        UI_BTN_BACK_ZH,
        13.4,
        point_in_rect(ptr, back),
        true,
        true,
    );
}

/// Renders the Steam-ready Settings & Keybindings overlay modal.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active render context.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `Rect` - Safe-area content rectangle.
/// - `bool` - Whether mobile touch copy is active.
/// - `Point` - Current pointer position.
/// - `&HudView<'_>` - Live game state snapshot.
fn draw_settings_overlay(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    safe: Rect,
    is_mobile: bool,
    ptr: Point,
    view: &HudView<'_>,
) {
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(4, 6, 12, 194));
    let (card, btns, back): (Rect, [Rect; 4], Rect) = settings_modal_rects(safe);
    let compact: bool = card.get_height() < 360.0;
    draw_glass_panel(ctx, card, Color::rgba(255, 214, 96, 255), true);
    draw_centered_text(
        ctx,
        Rect::new(
            card.get_x(),
            card.get_y() + if compact { 8.0 } else { 14.0 },
            card.get_width(),
            if compact { 26.0 } else { 32.0 },
        ),
        if is_mobile {
            UI_SETTINGS_TITLE_MOBILE_ZH
        } else {
            UI_SETTINGS_TITLE_ZH
        },
        if compact { 16.5 } else { 19.5 },
        Color::rgba(255, 236, 158, 255),
    );
    let set: GameSettings = view.get_settings();
    let vol_lbl: String = if set.get_muted() {
        UI_BTN_MUTE_OFF_ZH.to_string()
    } else {
        format!("{:.0}%", set.get_audio_volume() * 100.0)
    };
    let rows: [(&str, String, bool); 4] = [
        (
            UI_SET_QUALITY_ZH,
            set.get_graphics_quality().name_zh().to_string(),
            set.get_graphics_quality() == GraphicsQuality::High,
        ),
        (
            UI_SET_SHAKE_ZH,
            if set.get_camera_shake() {
                UI_ON_ZH.to_string()
            } else {
                UI_OFF_ZH.to_string()
            },
            set.get_camera_shake(),
        ),
        (UI_SET_VOLUME_ZH, vol_lbl, !set.get_muted()),
        (
            UI_SET_RHYTHM_ZH,
            if set.get_rhythm_guide() {
                UI_ON_ZH.to_string()
            } else {
                UI_OFF_ZH.to_string()
            },
            set.get_rhythm_guide(),
        ),
    ];
    let lbl_w: f32 = (btns[0].get_x() - card.get_x() - 32.0).max(100.0);
    for (idx, (label, val_txt, hi)) in rows.iter().enumerate() {
        let br: Rect = btns[idx];
        draw_fitted_text(
            ctx,
            Point::new(
                card.get_x() + 20.0,
                br.get_y() + (br.get_height() - 16.0).max(4.0) * 0.5,
            ),
            lbl_w,
            label,
            if compact { 11.8 } else { 13.0 },
            Color::rgba(232, 242, 252, 250),
        );
        draw_button(
            ctx,
            br,
            val_txt,
            if compact { 11.4 } else { 12.4 },
            point_in_rect(ptr, br),
            *hi,
            true,
        );
    }
    let key_y: f32 = btns[3].bottom() + 12.0;
    let key_w: f32 = card.get_width() - 40.0;
    if key_y + 74.0 <= back.get_y() {
        let key_box: Rect = Rect::new(card.get_x() + 20.0, key_y, key_w, 72.0);
        ctx.fill_rounded_rect(key_box, Color::rgba(16, 22, 34, 232), 9.0);
        ctx.stroke_rounded_rect(key_box, 1.0, Color::rgba(152, 188, 236, 78), 9.0);
        let (line1, line2, line3): (&str, &str, &str) = if is_mobile {
            (UI_TOUCH_LINE1_ZH, UI_TOUCH_LINE2_ZH, UI_TOUCH_LINE3_ZH)
        } else {
            (UI_KEYS_LINE1_ZH, UI_KEYS_LINE2_ZH, UI_KEYS_LINE3_ZH)
        };
        draw_fitted_text(
            ctx,
            Point::new(key_box.get_x() + 10.0, key_box.get_y() + 8.0),
            key_w - 20.0,
            line1,
            10.8,
            Color::rgba(255, 234, 152, 246),
        );
        draw_fitted_text(
            ctx,
            Point::new(key_box.get_x() + 10.0, key_box.get_y() + 29.0),
            key_w - 20.0,
            line2,
            10.8,
            Color::rgba(216, 230, 246, 242),
        );
        draw_fitted_text(
            ctx,
            Point::new(key_box.get_x() + 10.0, key_box.get_y() + 50.0),
            key_w - 20.0,
            line3,
            10.8,
            Color::rgba(182, 206, 236, 236),
        );
    }
    draw_button(
        ctx,
        back,
        UI_BTN_BACK_ZH,
        13.4,
        point_in_rect(ptr, back),
        true,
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
/// - `bool` - Whether mobile touch copy is active.
/// - `Point` - Current pointer position.
fn draw_help_overlay(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    safe: Rect,
    is_mobile: bool,
    ptr: Point,
) {
    ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(4, 6, 12, 192));
    let (card, back): (Rect, Rect) = help_modal_rects(safe);
    draw_glass_panel(ctx, card, Color::rgba(255, 214, 96, 255), true);
    let compact: bool = card.get_height() < 360.0;
    draw_centered_text(
        ctx,
        Rect::new(
            card.get_x(),
            card.get_y() + if compact { 10.0 } else { 18.0 },
            card.get_width(),
            if compact { 26.0 } else { 30.0 },
        ),
        UI_HELP_TITLE_ZH,
        if compact { 16.5 } else { 20.0 },
        Color::rgba(255, 234, 154, 255),
    );
    let help_lines: &[&str; 8] = if is_mobile {
        &UI_HELP_LINES_MOBILE_ZH
    } else {
        &UI_HELP_LINES_ZH
    };
    let list_top: f32 = card.get_y() + if compact { 42.0 } else { 62.0 };
    let list_avail: f32 = (back.get_y() - list_top - 8.0).max(112.0);
    let row_step: f32 = (list_avail / (help_lines.len() as f32)).clamp(15.0, 38.0);
    let line_font: f32 = if compact || card.get_width() < 420.0 {
        10.4
    } else {
        12.4
    };
    for (idx, line) in help_lines.iter().enumerate() {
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
        13.6,
        point_in_rect(ptr, back),
        true,
        true,
    );
}
