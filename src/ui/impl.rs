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
    /// - `&'static str` - Compact tab title.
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

/// Inherent implementation of [`CodexTab`].
impl CodexTab {
    /// Returns all four Codex modal sub-tabs in header display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 4]` - Ordered Codex tab list.
    pub const fn all() -> [Self; 4] {
        [Self::Relics, Self::Achievements, Self::Quotes, Self::Stats]
    }

    /// Returns the localized Chinese label for this Codex tab.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Tab label.
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Relics => UI_CODEX_TAB_RELICS_ZH,
            Self::Achievements => UI_CODEX_TAB_ACH_ZH,
            Self::Quotes => UI_CODEX_TAB_QUOTES_ZH,
            Self::Stats => UI_CODEX_TAB_STATS_ZH,
        }
    }
}

/// Inherent implementation of [`IconKind`].
impl IconKind {
    /// Returns all sixteen procedural icon variants in atlas storage order.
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
            Self::Absurdism,
            Self::Hedonism,
            Self::Nihilism,
            Self::Pragmatism,
            Self::SoundOn,
            Self::SoundOff,
            Self::Codex,
            Self::Settings,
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
            Self::Absurdism => 6,
            Self::Hedonism => 7,
            Self::Nihilism => 8,
            Self::Pragmatism => 9,
            Self::SoundOn => 10,
            Self::SoundOff => 11,
            Self::Codex => 12,
            Self::Settings => 13,
            Self::Guide => 14,
            Self::Pause => 15,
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

    /// Maps a philosophical doctrine to its dedicated classical emblem icon.
    ///
    /// # Arguments
    ///
    /// - `School` - Philosophical doctrine variant.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding doctrine emblem icon.
    pub const fn for_school(school: School) -> Self {
        match school {
            School::Stoicism => Self::Stoicism,
            School::Absurdism => Self::Absurdism,
            School::Hedonism => Self::Hedonism,
            School::Nihilism => Self::Nihilism,
            School::Pragmatism => Self::Pragmatism,
        }
    }
}

/// Inherent implementation of [`IconAtlas`].
impl IconAtlas {
    /// Generates all 16 `64x64` icons and all 4 `160x160` physically shaded sculpted zone boulders once at startup.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-baked zero-copy procedural art atlas.
    pub fn create() -> Self {
        let variants: [IconKind; ICON_COUNT] = IconKind::all();
        let icons: [ImageBuffer; ICON_COUNT] = variants.map(Self::bake_icon);
        let zones: [MountainZone; BOULDER_ZONE_COUNT] = MountainZone::all();
        let boulders: [ImageBuffer; BOULDER_ZONE_COUNT] = zones.map(Self::bake_boulder);
        Self { icons, boulders }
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

    /// Returns a zero-copy cloned `ImageBuffer` handle for the sculpted boulder of `zone`.
    ///
    /// # Arguments
    ///
    /// - `MountainZone` - Active mountain zone.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Shared `160x160` RGBA8 sculpted boulder texture.
    pub fn boulder(&self, zone: MountainZone) -> ImageBuffer {
        let idx: usize = match zone {
            MountainZone::TartarusFoothills => 0,
            MountainZone::ScorchedRidge => 1,
            MountainZone::CloudSpire => 2,
            MountainZone::OlympusThreshold => 3,
        };
        self.get_boulders()[idx].clone()
    }

    /// Evaluates distance from point `(px, py)` to line segment `(ax, ay)-(bx, by)`.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32)` - Sample point in normalized `[-1.0, 1.0]` coordinates.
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

    /// Alpha-blends a foreground RGB sample over an accumulator RGBA color.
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

    /// Evaluates smooth trigonometric rock height noise for sculpted boulder normal mapping.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized X coordinate on the sphere.
    /// - `f32` - Normalized Y coordinate on the sphere.
    /// - `f32` - Normalized Z depth coordinate on the sphere.
    /// - `f32` - Zone seed phase offset.
    ///
    /// # Returns
    ///
    /// - `f32` - Rock surface elevation offset in `[-1.0, 1.0]`.
    fn rock_height(x: f32, y: f32, z: f32, seed: f32) -> f32 {
        let w1: f32 = (x * 5.2 + y * 3.7 + seed).sin() * (z * 4.8 - y * 2.9).cos();
        let w2: f32 = (x * 11.4 - z * 9.6 + seed * 1.7).sin() * 0.45;
        let w3: f32 = ((x * 21.0 + y * 19.0).cos() * (z * 18.0 - x * 14.0).sin()) * 0.22;
        let crater_a: f32 = ((x - 0.32).hypot(y + 0.24) * 4.5).clamp(0.0, 1.0);
        let crater_b: f32 = ((x + 0.36).hypot(y - 0.28) * 5.0).clamp(0.0, 1.0);
        let pits: f32 = (crater_a * crater_a - 1.0) * 0.38 + (crater_b * crater_b - 1.0) * 0.30;
        (w1 * 0.52 + w2 + w3 + pits).clamp(-1.0, 1.0)
    }

    /// Bakes one `160x160` `2x2`-supersampled physically shaded sculpted boulder texture with glowing Greek runic fissures.
    ///
    /// # Arguments
    ///
    /// - `MountainZone` - Mountain zone palette and rock material preset.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Pre-baked `160x160` RGBA8 sculpted boulder sprite.
    fn bake_boulder(zone: MountainZone) -> ImageBuffer {
        let sz: usize = BOULDER_TEX_SIZE as usize;
        let mut pixels: Vec<u8> = vec![0; sz * sz * 4];
        let palette: [(f32, f32, f32); 4] = match zone {
            MountainZone::TartarusFoothills => [
                (0.28, 0.22, 0.21),
                (0.08, 0.06, 0.07),
                (1.00, 0.44, 0.16),
                (1.00, 0.56, 0.18),
            ],
            MountainZone::ScorchedRidge => [
                (0.48, 0.36, 0.25),
                (0.14, 0.10, 0.08),
                (1.00, 0.78, 0.36),
                (1.00, 0.80, 0.32),
            ],
            MountainZone::CloudSpire => [
                (0.76, 0.72, 0.65),
                (0.24, 0.23, 0.28),
                (1.00, 0.92, 0.58),
                (1.00, 0.86, 0.34),
            ],
            MountainZone::OlympusThreshold => [
                (0.26, 0.22, 0.36),
                (0.07, 0.06, 0.12),
                (0.96, 0.78, 1.00),
                (1.00, 0.84, 0.38),
            ],
        };
        let rock_base: (f32, f32, f32) = palette[0];
        let rock_dark: (f32, f32, f32) = palette[1];
        let rim_col: (f32, f32, f32) = palette[2];
        let vein_col: (f32, f32, f32) = palette[3];
        let seed: f32 = match zone {
            MountainZone::TartarusFoothills => 0.7,
            MountainZone::ScorchedRidge => 2.1,
            MountainZone::CloudSpire => 3.4,
            MountainZone::OlympusThreshold => 4.9,
        };
        let key_dir: (f32, f32, f32) = (-0.54, -0.58, 0.61);
        let fill_dir: (f32, f32, f32) = (0.68, 0.46, 0.56);
        for py in 0..sz {
            for px in 0..sz {
                let mut acc_r: f32 = 0.0;
                let mut acc_g: f32 = 0.0;
                let mut acc_b: f32 = 0.0;
                let mut acc_a: f32 = 0.0;
                for sy in [0.25_f32, 0.75] {
                    for sx in [0.25_f32, 0.75] {
                        let nx: f32 = ((px as f32 + sx) / sz as f32) * 2.0 - 1.0;
                        let ny: f32 = ((py as f32 + sy) / sz as f32) * 2.0 - 1.0;
                        let ang: f32 = ny.atan2(nx);
                        let silhouette_wobble: f32 = (ang * 5.0 + seed).sin() * 0.022
                            + (ang * 9.0 - seed * 1.4).cos() * 0.014;
                        let edge_r: f32 = 0.91 + silhouette_wobble;
                        let dist: f32 = nx.hypot(ny);
                        let cov_a: f32 = Self::cov(dist - edge_r, 0.018);
                        if cov_a <= 0.001 {
                            continue;
                        }
                        let sx_n: f32 = (nx / edge_r).clamp(-1.0, 1.0);
                        let sy_n: f32 = (ny / edge_r).clamp(-1.0, 1.0);
                        let z_sq: f32 = (1.0 - sx_n * sx_n - sy_n * sy_n).max(0.0);
                        let sz_n: f32 = z_sq.sqrt();
                        let h0: f32 = Self::rock_height(sx_n, sy_n, sz_n, seed);
                        let hx: f32 = Self::rock_height(sx_n + 0.03, sy_n, sz_n, seed);
                        let hy: f32 = Self::rock_height(sx_n, sy_n + 0.03, sz_n, seed);
                        let bump_x: f32 = (h0 - hx) * 4.2;
                        let bump_y: f32 = (h0 - hy) * 4.2;
                        let raw_nx: f32 = sx_n + bump_x;
                        let raw_ny: f32 = sy_n + bump_y;
                        let raw_nz: f32 = sz_n + 0.22;
                        let inv_len: f32 = 1.0
                            / (raw_nx * raw_nx + raw_ny * raw_ny + raw_nz * raw_nz)
                                .sqrt()
                                .max(1e-5);
                        let fnx: f32 = raw_nx * inv_len;
                        let fny: f32 = raw_ny * inv_len;
                        let fnz: f32 = raw_nz * inv_len;
                        let ndotl: f32 =
                            (fnx * key_dir.0 + fny * key_dir.1 + fnz * key_dir.2).clamp(0.0, 1.0);
                        let fill_l: f32 = (fnx * fill_dir.0 + fny * fill_dir.1 + fnz * fill_dir.2)
                            .clamp(0.0, 1.0);
                        let half_x: f32 = key_dir.0;
                        let half_y: f32 = key_dir.1;
                        let half_z: f32 = key_dir.2 + 1.0;
                        let h_inv: f32 =
                            1.0 / (half_x * half_x + half_y * half_y + half_z * half_z).sqrt();
                        let spec_dot: f32 =
                            (fnx * half_x * h_inv + fny * half_y * h_inv + fnz * half_z * h_inv)
                                .clamp(0.0, 1.0);
                        let spec: f32 = spec_dot.powi(18) * 0.58;
                        let fresnel: f32 = (1.0 - sz_n).powi(3);
                        let ao: f32 = (0.55 + h0 * 0.45).clamp(0.28, 1.0);
                        let crack_wave: f32 = ((sx_n * 3.6 + sy_n * 2.4 + h0 * 0.9).sin()).abs();
                        let ring_band: f32 = ((sx_n * 0.52 - sy_n * 0.85).abs() - 0.14).abs();
                        let rune_tick: f32 = ((sx_n * 11.0 + sy_n * 7.0).cos() * 0.5 + 0.5).powi(3);
                        let crack_glow: f32 =
                            ((0.085 - crack_wave) / 0.085).clamp(0.0, 1.0).powi(2) * 0.85;
                        let band_glow: f32 = ((0.036 - ring_band) / 0.036).clamp(0.0, 1.0)
                            * (0.45 + rune_tick * 0.55);
                        let emissive: f32 = (crack_glow + band_glow * 0.9).clamp(0.0, 1.0);
                        let lit: f32 = (0.20 + ndotl * 0.86 + fill_l * 0.22) * ao;
                        let mut cr: f32 = rock_dark.0 + (rock_base.0 - rock_dark.0) * lit;
                        let mut cg: f32 = rock_dark.1 + (rock_base.1 - rock_dark.1) * lit;
                        let mut cb: f32 = rock_dark.2 + (rock_base.2 - rock_dark.2) * lit;
                        cr += rim_col.0 * (fresnel * 0.65 + spec * 0.85)
                            + vein_col.0 * emissive * 0.85;
                        cg += rim_col.1 * (fresnel * 0.65 + spec * 0.85)
                            + vein_col.1 * emissive * 0.85;
                        cb += rim_col.2 * (fresnel * 0.65 + spec * 0.85)
                            + vein_col.2 * emissive * 0.85;
                        acc_r += cr.clamp(0.0, 1.0) * cov_a;
                        acc_g += cg.clamp(0.0, 1.0) * cov_a;
                        acc_b += cb.clamp(0.0, 1.0) * cov_a;
                        acc_a += cov_a;
                    }
                }
                let final_a: f32 = (acc_a * 0.25).clamp(0.0, 1.0);
                let base_idx: usize = (py * sz + px) * 4;
                if final_a > 1e-4 {
                    pixels[base_idx] = ((acc_r / acc_a).clamp(0.0, 1.0) * 255.0) as u8;
                    pixels[base_idx + 1] = ((acc_g / acc_a).clamp(0.0, 1.0) * 255.0) as u8;
                    pixels[base_idx + 2] = ((acc_b / acc_a).clamp(0.0, 1.0) * 255.0) as u8;
                    pixels[base_idx + 3] = (final_a * 255.0) as u8;
                }
            }
        }
        ImageBuffer::new(BOULDER_TEX_SIZE, BOULDER_TEX_SIZE, pixels)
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
            IconKind::Absurdism => {
                let v_star: f32 = (nx.abs() * 3.1 + ny.abs() * 0.72) - 0.44;
                let h_star: f32 = (nx.abs() * 0.72 + ny.abs() * 3.1) - 0.44;
                let d1: f32 = Self::sd_segment(pt, (-0.28, -0.28), (0.28, 0.28)) - 0.035;
                let d2: f32 = Self::sd_segment(pt, (-0.28, 0.28), (0.28, -0.28)) - 0.035;
                let core_ring: f32 = (nx.hypot(ny) - 0.18).abs() - 0.032;
                v_star.min(h_star).min(d1).min(d2).min(core_ring)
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
            IconKind::Nihilism => {
                let outer_ring: f32 = (nx.hypot(ny) - 0.36).abs() - 0.055;
                let inner_cres: f32 = ((nx - 0.11).hypot(ny + 0.08) - 0.22).abs() - 0.035;
                let slash: f32 = Self::sd_segment(pt, (-0.36, 0.36), (0.36, -0.36)) - 0.038;
                outer_ring.min(inner_cres).min(slash)
            }
            IconKind::Pragmatism => {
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
            IconKind::Codex => {
                let crown_base: f32 = Self::sd_round_box(pt, (0.0, 0.28), (0.40, 0.09), 0.03);
                let p_l: f32 = Self::sd_segment(pt, (-0.38, 0.22), (-0.42, -0.24)) - 0.055;
                let p_m: f32 = Self::sd_segment(pt, (0.0, 0.22), (0.0, -0.38)) - 0.06;
                let p_r: f32 = Self::sd_segment(pt, (0.38, 0.22), (0.42, -0.24)) - 0.055;
                let v1: f32 = Self::sd_segment(pt, (-0.42, -0.24), (-0.18, 0.04)) - 0.045;
                let v2: f32 = Self::sd_segment(pt, (-0.18, 0.04), (0.0, -0.38)) - 0.045;
                let v3: f32 = Self::sd_segment(pt, (0.0, -0.38), (0.18, 0.04)) - 0.045;
                let v4: f32 = Self::sd_segment(pt, (0.18, 0.04), (0.42, -0.24)) - 0.045;
                crown_base
                    .min(p_l)
                    .min(p_m)
                    .min(p_r)
                    .min(v1)
                    .min(v2)
                    .min(v3)
                    .min(v4)
            }
            IconKind::Settings => {
                let rad: f32 = nx.hypot(ny);
                let ang: f32 = ny.atan2(nx);
                let teeth: f32 = (ang * 6.0).cos().max(0.0) * 0.11;
                let outer: f32 = rad - (0.36 + teeth);
                let hole: f32 = 0.18 - rad;
                outer.max(hole)
            }
            IconKind::Guide => {
                let q_cx: f32 = 0.0;
                let q_cy: f32 = -0.18;
                let dx: f32 = nx - q_cx;
                let dy: f32 = ny - q_cy;
                let ring_d: f32 = (dx.hypot(dy) - 0.22).abs() - 0.075;
                let arc_cut: f32 = if dy > 0.02 && dx < 0.02 { 0.4 } else { ring_d };
                let stem: f32 = Self::sd_segment(pt, (0.0, 0.04), (0.0, 0.16)) - 0.072;
                let hook_join: f32 = Self::sd_segment(pt, (0.14, -0.02), (0.0, 0.06)) - 0.068;
                let dot: f32 = nx.hypot(ny - 0.36) - 0.082;
                arc_cut.min(stem).min(hook_join).min(dot)
            }
            IconKind::Pause => {
                let bar_l: f32 = Self::sd_round_box(pt, (-0.20, 0.0), (0.105, 0.36), 0.045);
                let bar_r: f32 = Self::sd_round_box(pt, (0.20, 0.0), (0.105, 0.36), 0.045);
                bar_l.min(bar_r)
            }
        }
    }

    /// Bakes one `64x64` `2x2`-supersampled medallion or vector HUD control icon.
    ///
    /// # Arguments
    ///
    /// - `IconKind` - Icon variant to rasterize.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Pre-baked RGBA8 image buffer.
    fn bake_icon(kind: IconKind) -> ImageBuffer {
        let sz: usize = ICON_TEX_SIZE as usize;
        let mut pixels: Vec<u8> = vec![0; sz * sz * 4];
        let is_medallion: bool = !matches!(
            kind,
            IconKind::SoundOn
                | IconKind::SoundOff
                | IconKind::Codex
                | IconKind::Settings
                | IconKind::Guide
                | IconKind::Pause
        );
        let accent: (f32, f32, f32) = match kind {
            IconKind::Essence | IconKind::Absurdism | IconKind::Codex => (1.0, 0.84, 0.36),
            IconKind::Labor | IconKind::Stoicism | IconKind::SoundOn => (0.48, 0.80, 1.0),
            IconKind::Capital | IconKind::Pragmatism => (0.38, 0.92, 0.62),
            IconKind::Credit | IconKind::Settings => (0.98, 0.82, 0.42),
            IconKind::Algorithm | IconKind::Nihilism => (0.78, 0.56, 1.0),
            IconKind::Hedonism => (1.0, 0.54, 0.72),
            IconKind::SoundOff => (0.96, 0.46, 0.46),
            IconKind::Guide | IconKind::Pause => (0.96, 0.92, 0.78),
        };
        let aa: f32 = 2.2 / sz as f32;
        for py in 0..sz {
            for px in 0..sz {
                let mut acc: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 0.0);
                for sy in [0.25_f32, 0.75] {
                    for sx in [0.25_f32, 0.75] {
                        let nx: f32 = ((px as f32 + sx) / sz as f32) * 2.0 - 1.0;
                        let ny: f32 = ((py as f32 + sy) / sz as f32) * 2.0 - 1.0;
                        let mut sample: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 0.0);
                        if is_medallion {
                            let rad: f32 = nx.hypot(ny);
                            let disc_a: f32 = Self::cov(rad - 0.88, aa);
                            if disc_a > 0.001 {
                                let grad: f32 = (0.55 - ny * 0.38 - nx * 0.16).clamp(0.15, 1.0);
                                let bg_col: (f32, f32, f32) = (
                                    0.06 + accent.0 * 0.12 * grad,
                                    0.08 + accent.1 * 0.12 * grad,
                                    0.14 + accent.2 * 0.16 * grad,
                                );
                                sample = Self::blend_over(sample, bg_col, disc_a * 0.96);
                            }
                            let rim_sd: f32 = (rad - 0.85).abs() - 0.055;
                            let rim_a: f32 = Self::cov(rim_sd, aa);
                            if rim_a > 0.001 {
                                let sheen: f32 = (0.62 - ny * 0.48 - nx * 0.22).clamp(0.25, 1.2);
                                let rim_col: (f32, f32, f32) = (
                                    (accent.0 * sheen).min(1.0),
                                    (accent.1 * sheen).min(1.0),
                                    (accent.2 * sheen).min(1.0),
                                );
                                sample = Self::blend_over(sample, rim_col, rim_a);
                            }
                        }
                        let g_sd: f32 = Self::glyph_sd(kind, (nx, ny));
                        let glow_a: f32 = Self::cov(g_sd - 0.06, aa * 3.0) * 0.36;
                        if glow_a > 0.001 {
                            sample = Self::blend_over(sample, accent, glow_a);
                        }
                        let glyph_a: f32 = Self::cov(g_sd, aa);
                        if glyph_a > 0.001 {
                            let hi: f32 = (0.88 - ny * 0.26 - nx * 0.14).clamp(0.55, 1.25);
                            let fg: (f32, f32, f32) = (
                                (accent.0 * 0.52 + 0.48 * hi).min(1.0),
                                (accent.1 * 0.52 + 0.48 * hi).min(1.0),
                                (accent.2 * 0.52 + 0.48 * hi).min(1.0),
                            );
                            sample = Self::blend_over(sample, fg, glyph_a);
                        }
                        acc.0 += sample.0 * sample.3;
                        acc.1 += sample.1 * sample.3;
                        acc.2 += sample.2 * sample.3;
                        acc.3 += sample.3;
                    }
                }
                let final_a: f32 = (acc.3 * 0.25).clamp(0.0, 1.0);
                let base_idx: usize = (py * sz + px) * 4;
                if final_a > 1e-4 {
                    pixels[base_idx] = ((acc.0 / acc.3).clamp(0.0, 1.0) * 255.0) as u8;
                    pixels[base_idx + 1] = ((acc.1 / acc.3).clamp(0.0, 1.0) * 255.0) as u8;
                    pixels[base_idx + 2] = ((acc.2 / acc.3).clamp(0.0, 1.0) * 255.0) as u8;
                    pixels[base_idx + 3] = (final_a * 255.0) as u8;
                }
            }
        }
        ImageBuffer::new(ICON_TEX_SIZE, ICON_TEX_SIZE, pixels)
    }
}
