use super::*;

/// Inherent implementation of [`MobileTab`].
impl MobileTab {
    /// Returns all three mobile drawer tabs in bottom-dock display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 3]` - Ordered mobile tab array.
    pub const fn all() -> [Self; 3] {
        [Self::Assets, Self::Market, Self::Philosophy]
    }

    /// Returns the zero-based slot index of this mobile tab.
    ///
    /// # Returns
    ///
    /// - `usize` - Index in `0..3`.
    pub const fn index(self) -> usize {
        match self {
            Self::Assets => 0,
            Self::Market => 1,
            Self::Philosophy => 2,
        }
    }

    /// Cycles forward to the next mobile drawer tab.
    ///
    /// # Returns
    ///
    /// - `Self` - Next mobile drawer tab.
    pub const fn next(self) -> Self {
        match self {
            Self::Assets => Self::Market,
            Self::Market => Self::Philosophy,
            Self::Philosophy => Self::Assets,
        }
    }

    /// Returns the Simplified Chinese caption displayed inside the mobile tab dock.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact four-character tab title.
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Assets => UI_TAB_ASSETS_ZH,
            Self::Market => UI_TAB_MARKET_ZH,
            Self::Philosophy => UI_TAB_PHILOSOPHY_ZH,
        }
    }

    /// Returns the medallion icon paired with this mobile drawer tab.
    ///
    /// # Returns
    ///
    /// - `IconKind` - Associated medallion icon identifier.
    pub const fn icon(self) -> IconKind {
        match self {
            Self::Assets => IconKind::Capital,
            Self::Market => IconKind::Credit,
            Self::Philosophy => IconKind::Stoicism,
        }
    }
}

/// Inherent implementation of [`IconKind`].
impl IconKind {
    /// Returns all thirteen procedural icon variants in atlas storage order.
    ///
    /// # Returns
    ///
    /// - `[Self; ICON_COUNT]` - Complete icon variant table.
    pub const fn all() -> [Self; ICON_COUNT] {
        [
            Self::Essence,
            Self::Labor,
            Self::Capital,
            Self::Credit,
            Self::Algorithm,
            Self::Stoicism,
            Self::Hedonism,
            Self::Utilitarianism,
            Self::Existentialism,
            Self::SoundOn,
            Self::SoundOff,
            Self::Guide,
            Self::Pause,
        ]
    }

    /// Returns the zero-based atlas slot index of this icon.
    ///
    /// # Returns
    ///
    /// - `usize` - Slot index in `0..ICON_COUNT`.
    pub const fn index(self) -> usize {
        match self {
            Self::Essence => 0,
            Self::Labor => 1,
            Self::Capital => 2,
            Self::Credit => 3,
            Self::Algorithm => 4,
            Self::Stoicism => 5,
            Self::Hedonism => 6,
            Self::Utilitarianism => 7,
            Self::Existentialism => 8,
            Self::SoundOn => 9,
            Self::SoundOff => 10,
            Self::Guide => 11,
            Self::Pause => 12,
        }
    }

    /// Maps an economic production factor to its dedicated artisanal medallion icon.
    ///
    /// # Arguments
    ///
    /// - `AssetKind` - Economic asset category.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding asset medallion icon.
    pub const fn for_asset(kind: AssetKind) -> Self {
        match kind {
            AssetKind::Labor => Self::Labor,
            AssetKind::Capital => Self::Capital,
            AssetKind::Credit => Self::Credit,
            AssetKind::Algorithm => Self::Algorithm,
        }
    }

    /// Maps a philosophical school to its dedicated classical emblem icon.
    ///
    /// # Arguments
    ///
    /// - `School` - Philosophical school variant.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding school emblem icon.
    pub const fn for_school(school: School) -> Self {
        match school {
            School::Stoicism => Self::Stoicism,
            School::Hedonism => Self::Hedonism,
            School::Utilitarianism => Self::Utilitarianism,
            School::Existentialism => Self::Existentialism,
        }
    }
}

/// Inherent implementation of [`IconAtlas`].
impl IconAtlas {
    /// Generates all thirteen `64x64` RGBA8 icons using `2x2` supersampled analytical signed-distance fields.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-baked zero-copy procedural icon atlas.
    pub fn create() -> Self {
        let variants: [IconKind; ICON_COUNT] = IconKind::all();
        let icons: [ImageBuffer; ICON_COUNT] = variants.map(Self::bake_icon);
        Self { icons }
    }

    /// Returns a zero-copy cloned `ImageBuffer` handle for the requested icon variant.
    ///
    /// # Arguments
    ///
    /// - `IconKind` - Target icon identifier.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Shared `64x64` RGBA8 image buffer.
    pub fn icon(&self, kind: IconKind) -> ImageBuffer {
        self.get_icons()[kind.index()].clone()
    }

    /// Evaluates distance from point `(px, py)` to line segment `(ax, ay)-(bx, by)`.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32)` - Sample point in normalized `[-1.0, 1.0]` icon coordinates.
    /// - `(f32, f32)` - Segment start coordinate.
    /// - `(f32, f32)` - Segment end coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Euclidean distance to segment.
    fn sd_segment(pt: (f32, f32), seg_a: (f32, f32), seg_b: (f32, f32)) -> f32 {
        let pax: f32 = pt.0 - seg_a.0;
        let pay: f32 = pt.1 - seg_a.1;
        let bax: f32 = seg_b.0 - seg_a.0;
        let bay: f32 = seg_b.1 - seg_a.1;
        let denom: f32 = (bax * bax + bay * bay).max(1e-6);
        let proj: f32 = ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0);
        (pax - bax * proj).hypot(pay - bay * proj)
    }

    /// Evaluates signed distance from `(px, py)` to an axis-aligned rounded box centered at `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32)` - Sample coordinate.
    /// - `(f32, f32)` - Box center coordinate.
    /// - `(f32, f32)` - Half-extents `(hx, hy)`.
    /// - `f32` - Corner radius.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed distance (`< 0.0` inside).
    fn sd_round_box(pt: (f32, f32), center: (f32, f32), half: (f32, f32), rad: f32) -> f32 {
        let qx: f32 = (pt.0 - center.0).abs() - half.0 + rad;
        let qy: f32 = (pt.1 - center.1).abs() - half.1 + rad;
        let out_d: f32 = qx.max(0.0).hypot(qy.max(0.0));
        let in_d: f32 = qx.max(qy).min(0.0);
        out_d + in_d - rad
    }

    /// Converts a signed distance into smooth coverage alpha in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Signed distance value.
    /// - `f32` - Anti-aliasing feather width.
    ///
    /// # Returns
    ///
    /// - `f32` - Coverage factor in `[0.0, 1.0]`.
    fn cov(sd: f32, aa: f32) -> f32 {
        let raw: f32 = ((aa - sd) / (aa * 2.0)).clamp(0.0, 1.0);
        raw * raw * (3.0 - 2.0 * raw)
    }

    /// Alpha-blends a premultiplied foreground RGBA sample over an accumulator RGBA color.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32, f32)` - Destination `(r, g, b, a)` in `[0.0, 1.0]`.
    /// - `(f32, f32, f32)` - Foreground RGB in `[0.0, 1.0]`.
    /// - `f32` - Foreground opacity in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32)` - Composited `(r, g, b, a)`.
    fn blend_over(
        dst: (f32, f32, f32, f32),
        fg: (f32, f32, f32),
        alpha: f32,
    ) -> (f32, f32, f32, f32) {
        let sa: f32 = alpha.clamp(0.0, 1.0);
        if sa <= 1e-4 {
            return dst;
        }
        let inv: f32 = 1.0 - sa;
        let out_a: f32 = sa + dst.3 * inv;
        if out_a <= 1e-5 {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let out_r: f32 = (fg.0 * sa + dst.0 * dst.3 * inv) / out_a;
        let out_g: f32 = (fg.1 * sa + dst.1 * dst.3 * inv) / out_a;
        let out_b: f32 = (fg.2 * sa + dst.2 * dst.3 * inv) / out_a;
        (out_r, out_g, out_b, out_a)
    }

    /// Evaluates the minimum signed distance to the foreground glyph geometry of an `IconKind`.
    ///
    /// # Arguments
    ///
    /// - `IconKind` - Icon variant being shaded.
    /// - `(f32, f32)` - Normalized coordinate `(nx, ny)` in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed distance (`< 0.0` inside glyph).
    fn glyph_sd(kind: IconKind, pt: (f32, f32)) -> f32 {
        let (nx, ny): (f32, f32) = pt;
        match kind {
            IconKind::Essence => {
                let d_oct: f32 = (nx.abs() * 0.82 + ny.abs() * 0.62) - 0.39;
                let d_star_h: f32 = Self::sd_segment(pt, (-0.48, 0.0), (0.48, 0.0)) - 0.032;
                let d_star_v: f32 = Self::sd_segment(pt, (0.0, -0.52), (0.0, 0.52)) - 0.032;
                d_oct.min(d_star_h).min(d_star_v)
            }
            IconKind::Labor => {
                let rad: f32 = nx.hypot(ny);
                let ang: f32 = ny.atan2(nx);
                let teeth: f32 = (ang * 8.0).cos().max(0.0) * 0.095;
                let outer: f32 = rad - (0.37 + teeth);
                let hole: f32 = 0.145 - rad;
                let ring: f32 = outer.max(hole);
                let hub: f32 = rad - 0.065;
                ring.min(hub)
            }
            IconKind::Capital => {
                let b1: f32 = Self::sd_round_box(pt, (-0.28, 0.18), (0.085, 0.18), 0.03);
                let b2: f32 = Self::sd_round_box(pt, (0.0, 0.06), (0.085, 0.30), 0.03);
                let b3: f32 = Self::sd_round_box(pt, (0.28, -0.08), (0.085, 0.44), 0.03);
                let trend: f32 = Self::sd_segment(pt, (-0.36, -0.04), (0.28, -0.44)) - 0.042;
                let tip_a: f32 = Self::sd_segment(pt, (0.28, -0.44), (0.10, -0.44)) - 0.040;
                let tip_b: f32 = Self::sd_segment(pt, (0.28, -0.44), (0.28, -0.26)) - 0.040;
                b1.min(b2).min(b3).min(trend).min(tip_a).min(tip_b)
            }
            IconKind::Credit => {
                let roof_l: f32 = Self::sd_segment(pt, (-0.42, -0.14), (0.0, -0.42)) - 0.048;
                let roof_r: f32 = Self::sd_segment(pt, (0.0, -0.42), (0.42, -0.14)) - 0.048;
                let beam: f32 = Self::sd_round_box(pt, (0.0, -0.12), (0.40, 0.042), 0.02);
                let col_a: f32 = Self::sd_round_box(pt, (-0.26, 0.12), (0.052, 0.19), 0.02);
                let col_b: f32 = Self::sd_round_box(pt, (0.0, 0.12), (0.052, 0.19), 0.02);
                let col_c: f32 = Self::sd_round_box(pt, (0.26, 0.12), (0.052, 0.19), 0.02);
                let base: f32 = Self::sd_round_box(pt, (0.0, 0.35), (0.43, 0.052), 0.025);
                roof_l
                    .min(roof_r)
                    .min(beam)
                    .min(col_a)
                    .min(col_b)
                    .min(col_c)
                    .min(base)
            }
            IconKind::Algorithm => {
                let core: f32 = (nx.abs() + ny.abs()) - 0.23;
                let mut trace: f32 = core;
                for (sx, sy) in [(-0.34, -0.34), (0.34, -0.34), (-0.34, 0.34), (0.34, 0.34)] {
                    let wire: f32 = Self::sd_segment(pt, (sx * 0.35, sy * 0.35), (sx, sy)) - 0.036;
                    let node: f32 = (nx - sx).hypot(ny - sy) - 0.082;
                    trace = trace.min(wire).min(node);
                }
                trace
            }
            IconKind::Stoicism => {
                let cap: f32 = Self::sd_round_box(pt, (0.0, -0.36), (0.34, 0.065), 0.025);
                let vol_l: f32 = (nx + 0.30).hypot(ny + 0.30) - 0.075;
                let vol_r: f32 = (nx - 0.30).hypot(ny + 0.30) - 0.075;
                let shaft_l: f32 = Self::sd_round_box(pt, (-0.14, 0.02), (0.042, 0.30), 0.02);
                let shaft_m: f32 = Self::sd_round_box(pt, (0.0, 0.02), (0.042, 0.30), 0.02);
                let shaft_r: f32 = Self::sd_round_box(pt, (0.14, 0.02), (0.042, 0.30), 0.02);
                let plinth: f32 = Self::sd_round_box(pt, (0.0, 0.36), (0.36, 0.065), 0.025);
                cap.min(vol_l)
                    .min(vol_r)
                    .min(shaft_l)
                    .min(shaft_m)
                    .min(shaft_r)
                    .min(plinth)
            }
            IconKind::Hedonism => {
                let bowl_outer: f32 = nx.hypot((ny + 0.06) * 1.15) - 0.34;
                let bowl_cut: f32 = -0.18 - ny;
                let bowl: f32 = bowl_outer.max(bowl_cut);
                let rim: f32 = Self::sd_round_box(pt, (0.0, -0.18), (0.36, 0.042), 0.02);
                let stem: f32 = Self::sd_round_box(pt, (0.0, 0.22), (0.048, 0.16), 0.02);
                let foot: f32 = Self::sd_round_box(pt, (0.0, 0.38), (0.24, 0.048), 0.024);
                let drop_gem: f32 = (nx.abs() * 1.2 + (ny + 0.38).abs()) - 0.11;
                bowl.min(rim).min(stem).min(foot).min(drop_gem)
            }
            IconKind::Utilitarianism => {
                let mast: f32 = Self::sd_round_box(pt, (0.0, 0.02), (0.042, 0.38), 0.02);
                let base: f32 = Self::sd_round_box(pt, (0.0, 0.38), (0.26, 0.048), 0.024);
                let beam: f32 = Self::sd_round_box(pt, (0.0, -0.24), (0.38, 0.038), 0.02);
                let cord_l: f32 = Self::sd_segment(pt, (-0.32, -0.24), (-0.32, 0.08)) - 0.026;
                let cord_r: f32 = Self::sd_segment(pt, (0.32, -0.24), (0.32, 0.08)) - 0.026;
                let pan_l: f32 = Self::sd_round_box(pt, (-0.32, 0.12), (0.14, 0.045), 0.02);
                let pan_r: f32 = Self::sd_round_box(pt, (0.32, 0.12), (0.14, 0.045), 0.02);
                mast.min(base)
                    .min(beam)
                    .min(cord_l)
                    .min(cord_r)
                    .min(pan_l)
                    .min(pan_r)
            }
            IconKind::Existentialism => {
                let v_star: f32 = (nx.abs() * 3.1 + ny.abs() * 0.72) - 0.44;
                let h_star: f32 = (nx.abs() * 0.72 + ny.abs() * 3.1) - 0.44;
                let d1: f32 = Self::sd_segment(pt, (-0.28, -0.28), (0.28, 0.28)) - 0.035;
                let d2: f32 = Self::sd_segment(pt, (-0.28, 0.28), (0.28, -0.28)) - 0.035;
                let core_ring: f32 = (nx.hypot(ny) - 0.18).abs() - 0.032;
                v_star.min(h_star).min(d1).min(d2).min(core_ring)
            }
            IconKind::SoundOn | IconKind::SoundOff => {
                let body: f32 = Self::sd_round_box(pt, (-0.34, 0.0), (0.12, 0.16), 0.04);
                let cone_a: f32 = Self::sd_segment(pt, (-0.26, -0.14), (0.02, -0.36)) - 0.065;
                let cone_b: f32 = Self::sd_segment(pt, (-0.26, 0.14), (0.02, 0.36)) - 0.065;
                let cone_v: f32 = Self::sd_round_box(pt, (-0.08, 0.0), (0.11, 0.28), 0.04);
                let horn: f32 = body.min(cone_a).min(cone_b).min(cone_v);
                if kind == IconKind::SoundOn {
                    let rx: f32 = nx - 0.02;
                    let rad: f32 = rx.hypot(ny);
                    let in_cone: bool = rx > 0.04 && ny.abs() < rx * 1.15;
                    let w1: f32 = if in_cone {
                        (rad - 0.26).abs() - 0.042
                    } else {
                        1.0
                    };
                    let w2: f32 = if in_cone {
                        (rad - 0.46).abs() - 0.042
                    } else {
                        1.0
                    };
                    horn.min(w1).min(w2)
                } else {
                    let x1: f32 = Self::sd_segment(pt, (0.18, -0.20), (0.48, 0.20)) - 0.048;
                    let x2: f32 = Self::sd_segment(pt, (0.18, 0.20), (0.48, -0.20)) - 0.048;
                    horn.min(x1).min(x2)
                }
            }
            IconKind::Guide => {
                let page_l: f32 =
                    (Self::sd_round_box(pt, (-0.23, 0.02), (0.23, 0.36), 0.05)).abs() - 0.042;
                let page_r: f32 =
                    (Self::sd_round_box(pt, (0.23, 0.02), (0.23, 0.36), 0.05)).abs() - 0.042;
                let spine: f32 = Self::sd_segment(pt, (0.0, -0.32), (0.0, 0.38)) - 0.044;
                let l1: f32 = Self::sd_segment(pt, (-0.34, -0.12), (-0.12, -0.12)) - 0.032;
                let l2: f32 = Self::sd_segment(pt, (-0.34, 0.06), (-0.12, 0.06)) - 0.032;
                let r1: f32 = Self::sd_segment(pt, (0.12, -0.12), (0.34, -0.12)) - 0.032;
                let r2: f32 = Self::sd_segment(pt, (0.12, 0.06), (0.34, 0.06)) - 0.032;
                page_l
                    .min(page_r)
                    .min(spine)
                    .min(l1)
                    .min(l2)
                    .min(r1)
                    .min(r2)
            }
            IconKind::Pause => {
                let bar_l: f32 = Self::sd_round_box(pt, (-0.20, 0.0), (0.095, 0.38), 0.05);
                let bar_r: f32 = Self::sd_round_box(pt, (0.20, 0.0), (0.095, 0.38), 0.05);
                bar_l.min(bar_r)
            }
        }
    }

    /// Returns the primary metallic/gemstone accent RGB tuple `(0.0..1.0)` and whether the icon has an ornate medallion base.
    ///
    /// # Arguments
    ///
    /// - `IconKind` - Target icon identifier.
    ///
    /// # Returns
    ///
    /// - `((f32, f32, f32), bool)` - `(accent_rgb, has_medallion_disc)`.
    fn icon_palette(kind: IconKind) -> ((f32, f32, f32), bool) {
        match kind {
            IconKind::Essence => ((1.0, 0.85, 0.36), true),
            IconKind::Labor => ((0.42, 0.88, 0.68), true),
            IconKind::Capital => ((1.0, 0.80, 0.32), true),
            IconKind::Credit => ((0.46, 0.78, 1.0), true),
            IconKind::Algorithm => ((0.76, 0.54, 1.0), true),
            IconKind::Stoicism => ((0.52, 0.80, 1.0), true),
            IconKind::Hedonism => ((1.0, 0.52, 0.68), true),
            IconKind::Utilitarianism => ((0.38, 0.92, 0.66), true),
            IconKind::Existentialism => ((1.0, 0.82, 0.32), true),
            IconKind::SoundOn => ((0.96, 0.91, 0.74), false),
            IconKind::SoundOff => ((0.96, 0.52, 0.50), false),
            IconKind::Guide => ((0.78, 0.89, 1.0), false),
            IconKind::Pause => ((1.0, 0.86, 0.48), false),
        }
    }

    /// Shades one normalized supersample `(nx, ny)` in `[-1.0, 1.0]` for the given `IconKind`.
    ///
    /// # Arguments
    ///
    /// - `IconKind` - Icon variant being baked.
    /// - `(f32, f32)` - Normalized subpixel coordinate in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32)` - RGBA color sample in `[0.0, 1.0]`.
    fn shade_sample(kind: IconKind, pt: (f32, f32)) -> (f32, f32, f32, f32) {
        let (accent, has_disc): ((f32, f32, f32), bool) = Self::icon_palette(kind);
        let aa: f32 = 1.35 / (ICON_TEX_SIZE as f32);
        let mut out: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 0.0);
        let rad: f32 = pt.0.hypot(pt.1);
        if has_disc {
            let disc_cov: f32 = Self::cov(rad - 0.91, aa);
            if disc_cov > 0.0 {
                let sheen: f32 = ((-pt.0 * 0.55 - pt.1 * 0.75) * 0.5 + 0.5).clamp(0.0, 1.0);
                let core_glow: f32 = (1.0 - (rad / 0.90).clamp(0.0, 1.0)).powi(2);
                let bg_r: f32 = 0.06 + accent.0 * core_glow * 0.24 + sheen * 0.07;
                let bg_g: f32 = 0.08 + accent.1 * core_glow * 0.24 + sheen * 0.07;
                let bg_b: f32 = 0.13 + accent.2 * core_glow * 0.26 + sheen * 0.08;
                out = Self::blend_over(out, (bg_r, bg_g, bg_b), disc_cov * 0.96);
            }
            let outer_rim_sd: f32 = (rad - 0.88).abs() - 0.042;
            let outer_rim_cov: f32 = Self::cov(outer_rim_sd, aa);
            if outer_rim_cov > 0.0 {
                let spec: f32 = ((-pt.0 * 0.6 - pt.1 * 0.8) * 0.5 + 0.5).clamp(0.0, 1.0);
                let rim_col: (f32, f32, f32) = (
                    (accent.0 * (0.65 + spec * 0.55)).min(1.0),
                    (accent.1 * (0.65 + spec * 0.55)).min(1.0),
                    (accent.2 * (0.65 + spec * 0.55)).min(1.0),
                );
                out = Self::blend_over(out, rim_col, outer_rim_cov);
            }
            let filigree_sd: f32 = (rad - 0.74).abs() - 0.015;
            let filigree_cov: f32 = Self::cov(filigree_sd, aa);
            if filigree_cov > 0.0 {
                out = Self::blend_over(out, (1.0, 0.95, 0.82), filigree_cov * 0.36);
            }
        }
        let sd_shadow: f32 = Self::glyph_sd(kind, (pt.0 - 0.035, pt.1 - 0.045));
        let shadow_cov: f32 = Self::cov(sd_shadow, aa * 2.2);
        if shadow_cov > 0.0 {
            out = Self::blend_over(out, (0.01, 0.02, 0.05), shadow_cov * 0.52);
        }
        let sd: f32 = Self::glyph_sd(kind, pt);
        let glow_cov: f32 = ((-sd.max(0.0) * 6.5).exp() * 0.36).clamp(0.0, 0.36);
        if glow_cov > 0.01 && (!has_disc || rad < 0.86) {
            out = Self::blend_over(out, accent, glow_cov);
        }
        let glyph_cov: f32 = Self::cov(sd, aa);
        if glyph_cov > 0.0 {
            let bevel: f32 = ((-pt.0 * 0.45 - pt.1 * 0.85) * 0.5 + 0.5).clamp(0.0, 1.0);
            let fg_col: (f32, f32, f32) = (
                (accent.0 * 0.72 + 0.28 * bevel + 0.14).min(1.0),
                (accent.1 * 0.72 + 0.28 * bevel + 0.14).min(1.0),
                (accent.2 * 0.72 + 0.28 * bevel + 0.14).min(1.0),
            );
            out = Self::blend_over(out, fg_col, glyph_cov);
        }
        out
    }

    /// Bakes one `64x64` RGBA8 `ImageBuffer` with `2x2` subpixel supersampling.
    ///
    /// # Arguments
    ///
    /// - `IconKind` - Icon variant to rasterize.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Anti-aliased `64x64` RGBA8 icon texture.
    fn bake_icon(kind: IconKind) -> ImageBuffer {
        let dim: usize = ICON_TEX_SIZE as usize;
        let inv_dim: f32 = 1.0 / (ICON_TEX_SIZE as f32);
        let mut bytes: Vec<u8> = Vec::with_capacity(dim * dim * 4);
        let offsets: [f32; 2] = [0.25, 0.75];
        for py in 0..dim {
            for px in 0..dim {
                let mut acc_r: f32 = 0.0;
                let mut acc_g: f32 = 0.0;
                let mut acc_b: f32 = 0.0;
                let mut acc_a: f32 = 0.0;
                for &oy in &offsets {
                    for &ox in &offsets {
                        let nx: f32 = ((px as f32 + ox) * inv_dim) * 2.0 - 1.0;
                        let ny: f32 = ((py as f32 + oy) * inv_dim) * 2.0 - 1.0;
                        let s: (f32, f32, f32, f32) = Self::shade_sample(kind, (nx, ny));
                        acc_r += s.0 * s.3;
                        acc_g += s.1 * s.3;
                        acc_b += s.2 * s.3;
                        acc_a += s.3;
                    }
                }
                let avg_a: f32 = (acc_a * 0.25).clamp(0.0, 1.0);
                let (ur, ug, ub): (u8, u8, u8) = if acc_a > 1e-5 {
                    (
                        ((acc_r / acc_a).clamp(0.0, 1.0) * 255.0).round() as u8,
                        ((acc_g / acc_a).clamp(0.0, 1.0) * 255.0).round() as u8,
                        ((acc_b / acc_a).clamp(0.0, 1.0) * 255.0).round() as u8,
                    )
                } else {
                    (0, 0, 0)
                };
                let ua: u8 = (avg_a * 255.0).round() as u8;
                bytes.extend_from_slice(&[ur, ug, ub, ua]);
            }
        }
        ImageBuffer::new(ICON_TEX_SIZE, ICON_TEX_SIZE, bytes)
    }
}
