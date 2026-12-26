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
    /// Returns all twenty-two procedural icon variants in atlas storage order.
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
            Self::RelicChalkOfAtlas,
            Self::RelicHermesSandals,
            Self::RelicMidasLedger,
            Self::RelicCamusLantern,
            Self::RelicAbyssalMirror,
            Self::RelicOuroborosSeal,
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
            Self::RelicChalkOfAtlas => 16,
            Self::RelicHermesSandals => 17,
            Self::RelicMidasLedger => 18,
            Self::RelicCamusLantern => 19,
            Self::RelicAbyssalMirror => 20,
            Self::RelicOuroborosSeal => 21,
        }
    }

    /// Maps a Mythic Relic to its bespoke sculpted medallion icon.
    ///
    /// # Arguments
    ///
    /// - `RelicKind` - Mythic relic variant.
    ///
    /// # Returns
    ///
    /// - `Self` - Dedicated distinct relic medallion icon.
    pub const fn for_relic(relic: RelicKind) -> Self {
        match relic {
            RelicKind::ChalkOfAtlas => Self::RelicChalkOfAtlas,
            RelicKind::HermesSandals => Self::RelicHermesSandals,
            RelicKind::MidasLedger => Self::RelicMidasLedger,
            RelicKind::CamusLantern => Self::RelicCamusLantern,
            RelicKind::AbyssalMirror => Self::RelicAbyssalMirror,
            RelicKind::OuroborosSeal => Self::RelicOuroborosSeal,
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
    /// Generates all 22 `64x64` icons, all 4 `160x160` sculpted zone boulders, all 4 `512x512` 16-angle rotating boulder sprite sheets, the smooth Gaussian glow sprite, and the painterly cloud sprite sheet once at startup.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-baked zero-copy procedural art atlas.
    pub fn create() -> Self {
        let variants: [IconKind; ICON_COUNT] = IconKind::all();
        let icons: [ImageBuffer; ICON_COUNT] = variants.map(Self::bake_icon);
        let zones: [MountainZone; BOULDER_ZONE_COUNT] = MountainZone::all();
        let boulders: [ImageBuffer; BOULDER_ZONE_COUNT] = zones.map(Self::bake_boulder);
        let boulder_sheets: [SpriteSheet; BOULDER_ZONE_COUNT] = zones.map(Self::bake_boulder_sheet);
        let glow_sheet: SpriteSheet = Self::bake_glow_sheet();
        let cloud_sheet: SpriteSheet = Self::bake_cloud_sheet();
        Self {
            icons,
            boulders,
            boulder_sheets,
            glow_sheet,
            cloud_sheet,
        }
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
        let idx: usize = Self::zone_index(zone);
        self.get_boulders()[idx].clone()
    }

    /// Returns a reference to the pre-baked 16-angle rotating normal-mapped boulder [`SpriteSheet`] for `zone`.
    ///
    /// # Arguments
    ///
    /// - `MountainZone` - Active mountain zone.
    ///
    /// # Returns
    ///
    /// - `&SpriteSheet` - Shared `512x512` `4x4` rotating boulder sprite sheet.
    pub fn boulder_sheet(&self, zone: MountainZone) -> &SpriteSheet {
        let idx: usize = Self::zone_index(zone);
        &self.get_boulder_sheets()[idx]
    }

    /// Maps a [`MountainZone`] to its zero-based boulder atlas slot index.
    ///
    /// # Arguments
    ///
    /// - `MountainZone` - Active mountain zone.
    ///
    /// # Returns
    ///
    /// - `usize` - Index in `0..BOULDER_ZONE_COUNT`.
    fn zone_index(zone: MountainZone) -> usize {
        match zone {
            MountainZone::TartarusFoothills => 0,
            MountainZone::ScorchedRidge => 1,
            MountainZone::CloudSpire => 2,
            MountainZone::OlympusThreshold => 3,
        }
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

    /// Returns rock material colors and procedural seed for a given [`MountainZone`].
    ///
    /// # Arguments
    ///
    /// - `MountainZone` - Mountain zone preset.
    ///
    /// # Returns
    ///
    /// - `([(f32, f32, f32); 4], f32)` - `[rock_base, rock_dark, rim_col, vein_col]` and deterministic seed.
    fn zone_boulder_palette(zone: MountainZone) -> ([(f32, f32, f32); 4], f32) {
        let palette: [(f32, f32, f32); 4] = match zone {
            MountainZone::TartarusFoothills => [
                (0.32, 0.24, 0.23),
                (0.08, 0.05, 0.07),
                (1.00, 0.46, 0.16),
                (1.00, 0.58, 0.16),
            ],
            MountainZone::ScorchedRidge => [
                (0.54, 0.40, 0.27),
                (0.14, 0.09, 0.07),
                (1.00, 0.80, 0.36),
                (1.00, 0.84, 0.30),
            ],
            MountainZone::CloudSpire => [
                (0.80, 0.76, 0.69),
                (0.24, 0.24, 0.31),
                (1.00, 0.94, 0.60),
                (1.00, 0.88, 0.34),
            ],
            MountainZone::OlympusThreshold => [
                (0.30, 0.25, 0.42),
                (0.07, 0.06, 0.13),
                (0.98, 0.80, 1.00),
                (1.00, 0.86, 0.38),
            ],
        };
        let seed: f32 = match zone {
            MountainZone::TartarusFoothills => 0.7,
            MountainZone::ScorchedRidge => 2.1,
            MountainZone::CloudSpire => 3.4,
            MountainZone::OlympusThreshold => 4.9,
        };
        (palette, seed)
    }

    /// Shades one normalized point `(nx, ny)` on a sculpted normal-mapped 3D boulder rotated by `rot` under fixed Olympian world lighting.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32)` - Normalized sprite coordinates `(nx, ny)` in `[-1.0, 1.0]`.
    /// - `(f32, f32)` - Precomputed `(sin_rot, cos_rot)` of boulder Z-axis roll angle.
    /// - `f32` - Zone seed offset.
    /// - `[(f32, f32, f32); 4]` - `[rock_base, rock_dark, rim_col, vein_col]`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32)` - Shaded `(r, g, b, coverage_alpha)` in `[0.0, 1.0]`.
    fn shade_boulder_sample(
        pt: (f32, f32),
        sin_cos: (f32, f32),
        seed: f32,
        palette: [(f32, f32, f32); 4],
    ) -> (f32, f32, f32, f32) {
        let (nx, ny): (f32, f32) = pt;
        let (s_rot, c_rot): (f32, f32) = sin_cos;
        let ox_raw: f32 = nx * c_rot + ny * s_rot;
        let oy_raw: f32 = -nx * s_rot + ny * c_rot;
        let ang: f32 = oy_raw.atan2(ox_raw);
        let silhouette_wobble: f32 =
            (ang * 5.0 + seed).sin() * 0.024 + (ang * 9.0 - seed * 1.4).cos() * 0.015;
        let edge_r: f32 = 0.90 + silhouette_wobble;
        let dist: f32 = nx.hypot(ny);
        let cov_a: f32 = Self::cov(dist - edge_r, 0.020);
        if cov_a <= 0.001 {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let sx_n: f32 = (nx / edge_r).clamp(-1.0, 1.0);
        let sy_n: f32 = (ny / edge_r).clamp(-1.0, 1.0);
        let z_sq: f32 = (1.0 - sx_n * sx_n - sy_n * sy_n).max(0.0);
        let sz_n: f32 = z_sq.sqrt();
        let ox: f32 = sx_n * c_rot + sy_n * s_rot;
        let oy: f32 = -sx_n * s_rot + sy_n * c_rot;
        let h0: f32 = Self::rock_height(ox, oy, sz_n, seed);
        let hx: f32 = Self::rock_height(ox + 0.032, oy, sz_n, seed);
        let hy: f32 = Self::rock_height(ox, oy + 0.032, sz_n, seed);
        let obx: f32 = (h0 - hx) * 4.5;
        let oby: f32 = (h0 - hy) * 4.5;
        let bump_x: f32 = obx * c_rot - oby * s_rot;
        let bump_y: f32 = obx * s_rot + oby * c_rot;
        let raw_nx: f32 = sx_n + bump_x;
        let raw_ny: f32 = sy_n + bump_y;
        let raw_nz: f32 = sz_n + 0.24;
        let inv_len: f32 = 1.0
            / (raw_nx * raw_nx + raw_ny * raw_ny + raw_nz * raw_nz)
                .sqrt()
                .max(1e-5);
        let fnx: f32 = raw_nx * inv_len;
        let fny: f32 = raw_ny * inv_len;
        let fnz: f32 = raw_nz * inv_len;
        let key_dir: (f32, f32, f32) = (-0.58, -0.62, 0.53);
        let fill_dir: (f32, f32, f32) = (0.64, 0.42, 0.64);
        let ndotl: f32 = (fnx * key_dir.0 + fny * key_dir.1 + fnz * key_dir.2).clamp(0.0, 1.0);
        let fill_l: f32 = (fnx * fill_dir.0 + fny * fill_dir.1 + fnz * fill_dir.2).clamp(0.0, 1.0);
        let half_x: f32 = key_dir.0;
        let half_y: f32 = key_dir.1;
        let half_z: f32 = key_dir.2 + 1.0;
        let h_inv: f32 = 1.0 / (half_x * half_x + half_y * half_y + half_z * half_z).sqrt();
        let spec_dot: f32 =
            (fnx * half_x * h_inv + fny * half_y * h_inv + fnz * half_z * h_inv).clamp(0.0, 1.0);
        let spec: f32 = spec_dot.powi(24) * 0.48;
        let fresnel: f32 = (1.0 - sz_n).powi(3) * (0.35 + ndotl * 0.65);
        let crack_wave: f32 = ((ox * 3.8 + oy * 2.6 + h0 * 0.95).sin()).abs();
        let ring_band: f32 = ((ox * 0.48 - oy * 0.88).abs() - 0.16).abs();
        let cross_band: f32 = ((ox * 0.88 + oy * 0.48).abs() - 0.14).abs();
        let rune_tick: f32 = ((ox * 12.0 + oy * 8.0).cos() * 0.5 + 0.5).powi(3);
        let groove_cut: f32 = ((0.068 - crack_wave) / 0.068)
            .clamp(0.0, 1.0)
            .max(((0.030 - ring_band) / 0.030).clamp(0.0, 1.0) * 0.78)
            .max(((0.024 - cross_band) / 0.024).clamp(0.0, 1.0) * 0.55);
        let ao: f32 = ((0.44 + h0 * 0.56) * (1.0 - groove_cut * 0.52) * (0.64 + sz_n * 0.36))
            .clamp(0.14, 1.0);
        let crack_glow: f32 = ((0.032 - crack_wave) / 0.032).clamp(0.0, 1.0).powi(2) * 0.62;
        let band_glow: f32 = ((0.018 - ring_band) / 0.018).clamp(0.0, 1.0)
            * (0.38 + rune_tick * 0.62)
            + ((0.015 - cross_band) / 0.015).clamp(0.0, 1.0) * 0.34;
        let emissive: f32 = (crack_glow + band_glow * 0.66).clamp(0.0, 1.0);
        let rock_base: (f32, f32, f32) = palette[0];
        let rock_dark: (f32, f32, f32) = palette[1];
        let rim_col: (f32, f32, f32) = palette[2];
        let vein_col: (f32, f32, f32) = palette[3];
        let lit: f32 = (0.10 + ndotl * 1.08 + fill_l * 0.16) * ao;
        let cr: f32 = (rock_dark.0 * 0.78
            + (rock_base.0 - rock_dark.0 * 0.78) * lit
            + rim_col.0 * (fresnel * 0.28 + spec * 0.56)
            + vein_col.0 * emissive * 0.46)
            .clamp(0.0, 1.0);
        let cg: f32 = (rock_dark.1 * 0.78
            + (rock_base.1 - rock_dark.1 * 0.78) * lit
            + rim_col.1 * (fresnel * 0.28 + spec * 0.56)
            + vein_col.1 * emissive * 0.46)
            .clamp(0.0, 1.0);
        let cb: f32 = (rock_dark.2 * 0.78
            + (rock_base.2 - rock_dark.2 * 0.78) * lit
            + rim_col.2 * (fresnel * 0.28 + spec * 0.56)
            + vein_col.2 * emissive * 0.46)
            .clamp(0.0, 1.0);
        (cr, cg, cb, cov_a)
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
        let (palette, seed): ([(f32, f32, f32); 4], f32) = Self::zone_boulder_palette(zone);
        let sin_cos: (f32, f32) = (0.0, 1.0);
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
                        let (cr, cg, cb, cov_a): (f32, f32, f32, f32) =
                            Self::shade_boulder_sample((nx, ny), sin_cos, seed, palette);
                        if cov_a > 0.001 {
                            acc_r += cr * cov_a;
                            acc_g += cg * cov_a;
                            acc_b += cb * cov_a;
                            acc_a += cov_a;
                        }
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

    /// Bakes a `512x512` `4x4` sprite sheet containing 16 smoothly rotated normal-mapped sculpted boulders for `zone`.
    ///
    /// # Arguments
    ///
    /// - `MountainZone` - Mountain zone rock material preset.
    ///
    /// # Returns
    ///
    /// - `SpriteSheet` - Pre-baked 16-angle rotating boulder sprite sheet.
    fn bake_boulder_sheet(zone: MountainZone) -> SpriteSheet {
        let frame_sz: usize = BOULDER_FRAME_SIZE as usize;
        let cols: usize = BOULDER_SHEET_COLS as usize;
        let sheet_w: usize = frame_sz * cols;
        let mut pixels: Vec<u8> = vec![0; sheet_w * sheet_w * 4];
        let (palette, seed): ([(f32, f32, f32); 4], f32) = Self::zone_boulder_palette(zone);
        for frame_idx in 0..BOULDER_SHEET_FRAMES {
            let rot: f32 = (frame_idx as f32 / BOULDER_SHEET_FRAMES as f32) * TAU;
            let sin_cos: (f32, f32) = rot.sin_cos();
            let col_off: usize = (frame_idx % cols) * frame_sz;
            let row_off: usize = (frame_idx / cols) * frame_sz;
            for py in 0..frame_sz {
                let ny_c: f32 = ((py as f32 + 0.5) / frame_sz as f32) * 2.0 - 1.0;
                for px in 0..frame_sz {
                    let nx_c: f32 = ((px as f32 + 0.5) / frame_sz as f32) * 2.0 - 1.0;
                    let radial: f32 = nx_c.hypot(ny_c);
                    if radial > 0.99 {
                        continue;
                    }
                    let base_idx: usize = ((row_off + py) * sheet_w + (col_off + px)) * 4;
                    if radial < 0.83 {
                        let (cr, cg, cb, cov_a): (f32, f32, f32, f32) =
                            Self::shade_boulder_sample((nx_c, ny_c), sin_cos, seed, palette);
                        if cov_a > 1e-4 {
                            pixels[base_idx] = (cr * 255.0) as u8;
                            pixels[base_idx + 1] = (cg * 255.0) as u8;
                            pixels[base_idx + 2] = (cb * 255.0) as u8;
                            pixels[base_idx + 3] = (cov_a * 255.0) as u8;
                        }
                    } else {
                        let mut acc_r: f32 = 0.0;
                        let mut acc_g: f32 = 0.0;
                        let mut acc_b: f32 = 0.0;
                        let mut acc_a: f32 = 0.0;
                        for sy in [0.25_f32, 0.75] {
                            for sx in [0.25_f32, 0.75] {
                                let nx: f32 = ((px as f32 + sx) / frame_sz as f32) * 2.0 - 1.0;
                                let ny: f32 = ((py as f32 + sy) / frame_sz as f32) * 2.0 - 1.0;
                                let (cr, cg, cb, cov_a): (f32, f32, f32, f32) =
                                    Self::shade_boulder_sample((nx, ny), sin_cos, seed, palette);
                                if cov_a > 0.001 {
                                    acc_r += cr * cov_a;
                                    acc_g += cg * cov_a;
                                    acc_b += cb * cov_a;
                                    acc_a += cov_a;
                                }
                            }
                        }
                        let final_a: f32 = (acc_a * 0.25).clamp(0.0, 1.0);
                        if final_a > 1e-4 {
                            pixels[base_idx] = ((acc_r / acc_a).clamp(0.0, 1.0) * 255.0) as u8;
                            pixels[base_idx + 1] = ((acc_g / acc_a).clamp(0.0, 1.0) * 255.0) as u8;
                            pixels[base_idx + 2] = ((acc_b / acc_a).clamp(0.0, 1.0) * 255.0) as u8;
                            pixels[base_idx + 3] = (final_a * 255.0) as u8;
                        }
                    }
                }
            }
        }
        let tex: ImageBuffer = ImageBuffer::new(sheet_w as u32, sheet_w as u32, pixels);
        SpriteSheet::from_grid(tex, BOULDER_FRAME_SIZE, BOULDER_FRAME_SIZE)
    }

    /// Bakes a `128x128` smooth radial Gaussian glow texture for zero-banding sun blooms, eclipse coronas, and energy auras.
    ///
    /// # Returns
    ///
    /// - `SpriteSheet` - Single-frame smooth radial white-alpha glow sprite sheet.
    fn bake_glow_sheet() -> SpriteSheet {
        let sz: usize = GLOW_TEX_SIZE as usize;
        let mut pixels: Vec<u8> = vec![0; sz * sz * 4];
        for py in 0..sz {
            let ny: f32 = ((py as f32 + 0.5) / sz as f32) * 2.0 - 1.0;
            for px in 0..sz {
                let nx: f32 = ((px as f32 + 0.5) / sz as f32) * 2.0 - 1.0;
                let r2: f32 = nx * nx + ny * ny;
                if r2 >= 1.0 {
                    continue;
                }
                let edge: f32 = 1.0 - r2;
                let falloff: f32 = edge * edge * (-2.6 * r2).exp();
                let a: u8 = (falloff.clamp(0.0, 1.0) * 255.0).round() as u8;
                let idx: usize = (py * sz + px) * 4;
                pixels[idx] = 255;
                pixels[idx + 1] = 255;
                pixels[idx + 2] = 255;
                pixels[idx + 3] = a;
            }
        }
        let tex: ImageBuffer = ImageBuffer::new(GLOW_TEX_SIZE, GLOW_TEX_SIZE, pixels);
        SpriteSheet::from_grid(tex, GLOW_TEX_SIZE, GLOW_TEX_SIZE)
    }

    /// Bakes a `512x128` two-variant painterly cumulus cloud bank sprite sheet with volumetric core shading and sunlit undersides.
    ///
    /// # Returns
    ///
    /// - `SpriteSheet` - Two-frame tintable cloud bank sprite sheet with zero circle-overlap seams.
    fn bake_cloud_sheet() -> SpriteSheet {
        let fw: usize = CLOUD_FRAME_W as usize;
        let fh: usize = CLOUD_FRAME_H as usize;
        let total_w: usize = fw * 2;
        let mut pixels: Vec<u8> = vec![0; total_w * fh * 4];
        let lobes_a: [(f32, f32, f32, f32); 6] = [
            (-0.62, 0.24, 0.30, 0.34),
            (-0.34, 0.04, 0.34, 0.48),
            (-0.02, -0.10, 0.38, 0.56),
            (0.30, 0.02, 0.35, 0.48),
            (0.60, 0.20, 0.28, 0.34),
            (0.04, 0.28, 0.68, 0.26),
        ];
        let lobes_b: [(f32, f32, f32, f32); 6] = [
            (-0.56, 0.22, 0.32, 0.34),
            (-0.22, -0.06, 0.38, 0.54),
            (0.16, -0.02, 0.36, 0.52),
            (0.46, 0.14, 0.32, 0.40),
            (0.68, 0.26, 0.22, 0.28),
            (-0.04, 0.28, 0.66, 0.25),
        ];
        let variants: [[(f32, f32, f32, f32); 6]; 2] = [lobes_a, lobes_b];
        for (v_idx, lobes) in variants.iter().enumerate() {
            let x_off: usize = v_idx * fw;
            for py in 0..fh {
                let ny: f32 = ((py as f32 + 0.5) / fh as f32) * 2.0 - 1.0;
                for px in 0..fw {
                    let nx: f32 = ((px as f32 + 0.5) / fw as f32) * 2.0 - 1.0;
                    let mut density: f32 = 0.0;
                    for &(lx, ly, rx, ry) in lobes {
                        let dx: f32 = (nx - lx) / rx;
                        let dy: f32 = (ny - ly) / ry;
                        let d2: f32 = dx * dx + dy * dy;
                        if d2 < 1.0 {
                            let contrib: f32 = (1.0 - d2) * (1.0 - d2);
                            if contrib > density {
                                density = contrib;
                            }
                        }
                    }
                    let billow: f32 =
                        ((nx * 6.4 + v_idx as f32 * 1.7).sin() * (ny * 5.2).cos()) * 0.08;
                    let base_cut: f32 = ((0.58 - ny) / 0.36).clamp(0.0, 1.0);
                    let raw_a: f32 = ((density + billow) * 2.2).clamp(0.0, 1.0) * base_cut;
                    let alpha: f32 = raw_a * raw_a * (3.0 - 2.0 * raw_a);
                    if alpha <= 0.004 {
                        continue;
                    }
                    let under_lit: f32 = ((ny + 0.10) / 0.65).clamp(0.0, 1.0);
                    let top_rim: f32 =
                        ((1.0 - density) * (-ny).clamp(0.0, 1.0) * 1.4).clamp(0.0, 1.0);
                    let shade: f32 = (0.58 + under_lit * 0.34 + top_rim * 0.24).clamp(0.45, 1.0);
                    let warm_r: f32 = (shade + under_lit * 0.10).clamp(0.0, 1.0);
                    let warm_g: f32 = (shade + under_lit * 0.04).clamp(0.0, 1.0);
                    let warm_b: f32 = (shade - under_lit * 0.04 + top_rim * 0.06).clamp(0.0, 1.0);
                    let idx: usize = (py * total_w + (x_off + px)) * 4;
                    pixels[idx] = (warm_r * 255.0) as u8;
                    pixels[idx + 1] = (warm_g * 255.0) as u8;
                    pixels[idx + 2] = (warm_b * 255.0) as u8;
                    pixels[idx + 3] = (alpha * 255.0) as u8;
                }
            }
        }
        let tex: ImageBuffer = ImageBuffer::new(total_w as u32, CLOUD_FRAME_H, pixels);
        SpriteSheet::from_grid(tex, CLOUD_FRAME_W, CLOUD_FRAME_H)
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
            IconKind::RelicChalkOfAtlas => {
                let gcy: f32 = -0.14;
                let globe_ring: f32 = (nx.hypot(ny - gcy) - 0.29).abs() - 0.042;
                let meridian: f32 = ((nx * 2.15).hypot(ny - gcy) - 0.29).abs() - 0.026;
                let equator: f32 = Self::sd_segment(pt, (-0.28, gcy), (0.28, gcy)) - 0.026;
                let cradle_l: f32 = Self::sd_segment(pt, (-0.38, 0.12), (-0.18, 0.34)) - 0.048;
                let cradle_r: f32 = Self::sd_segment(pt, (0.38, 0.12), (0.18, 0.34)) - 0.048;
                let cradle_b: f32 = Self::sd_round_box(pt, (0.0, 0.36), (0.26, 0.052), 0.024);
                let dust_a: f32 = (nx + 0.42).hypot(ny + 0.36) - 0.048;
                let dust_b: f32 = (nx - 0.42).hypot(ny + 0.32) - 0.044;
                globe_ring
                    .min(meridian)
                    .min(equator)
                    .min(cradle_l)
                    .min(cradle_r)
                    .min(cradle_b)
                    .min(dust_a)
                    .min(dust_b)
            }
            IconKind::RelicHermesSandals => {
                let sole: f32 = Self::sd_segment(pt, (-0.36, 0.34), (0.36, 0.26)) - 0.052;
                let vamp: f32 = Self::sd_segment(pt, (-0.14, 0.30), (0.26, 0.10)) - 0.042;
                let heel: f32 = Self::sd_segment(pt, (-0.34, 0.32), (-0.28, 0.04)) - 0.046;
                let wing_spine: f32 = Self::sd_segment(pt, (-0.22, 0.14), (0.34, -0.38)) - 0.045;
                let f1: f32 = Self::sd_segment(pt, (-0.10, 0.04), (0.40, -0.26)) - 0.040;
                let f2: f32 = Self::sd_segment(pt, (-0.02, 0.12), (0.38, -0.10)) - 0.036;
                let f3: f32 = Self::sd_segment(pt, (-0.20, -0.02), (0.16, -0.40)) - 0.036;
                let f4: f32 = Self::sd_segment(pt, (-0.28, 0.04), (-0.06, -0.34)) - 0.034;
                sole.min(vamp)
                    .min(heel)
                    .min(wing_spine)
                    .min(f1)
                    .min(f2)
                    .min(f3)
                    .min(f4)
            }
            IconKind::RelicMidasLedger => {
                let tablet_out: f32 = Self::sd_round_box(pt, (0.0, 0.08), (0.34, 0.34), 0.06);
                let tablet_in: f32 = Self::sd_round_box(pt, (0.0, 0.08), (0.26, 0.26), 0.04);
                let frame: f32 = tablet_out.max(-tablet_in);
                let coin: f32 = (nx.hypot(ny - 0.02) - 0.13).abs() - 0.032;
                let coin_core: f32 = nx.hypot(ny - 0.02) - 0.052;
                let rule_b: f32 = Self::sd_segment(pt, (-0.18, 0.26), (0.18, 0.26)) - 0.026;
                let cr_l: f32 = Self::sd_segment(pt, (-0.22, -0.28), (-0.16, -0.46)) - 0.036;
                let cr_m: f32 = Self::sd_segment(pt, (0.0, -0.28), (0.0, -0.50)) - 0.038;
                let cr_r: f32 = Self::sd_segment(pt, (0.22, -0.28), (0.16, -0.46)) - 0.036;
                let cr_bar: f32 = Self::sd_segment(pt, (-0.22, -0.28), (0.22, -0.28)) - 0.036;
                frame
                    .min(coin)
                    .min(coin_core)
                    .min(rule_b)
                    .min(cr_l)
                    .min(cr_m)
                    .min(cr_r)
                    .min(cr_bar)
            }
            IconKind::RelicCamusLantern => {
                let bail: f32 = (nx.hypot(ny + 0.42) - 0.11).abs() - 0.030;
                let cap: f32 = Self::sd_round_box(pt, (0.0, -0.26), (0.24, 0.045), 0.022);
                let foot: f32 = Self::sd_round_box(pt, (0.0, 0.36), (0.26, 0.052), 0.024);
                let post_l: f32 = Self::sd_segment(pt, (-0.20, -0.22), (-0.24, 0.32)) - 0.036;
                let post_r: f32 = Self::sd_segment(pt, (0.20, -0.22), (0.24, 0.32)) - 0.036;
                let flame: f32 = (nx.abs() * 1.35 + (ny - 0.06).abs() * 0.82) - 0.14;
                let ray_l: f32 = Self::sd_segment(pt, (-0.46, 0.04), (-0.34, 0.04)) - 0.026;
                let ray_r: f32 = Self::sd_segment(pt, (0.34, 0.04), (0.46, 0.04)) - 0.026;
                let ray_ul: f32 = Self::sd_segment(pt, (-0.42, -0.16), (-0.32, -0.09)) - 0.024;
                let ray_ur: f32 = Self::sd_segment(pt, (0.32, -0.09), (0.42, -0.16)) - 0.024;
                bail.min(cap)
                    .min(foot)
                    .min(post_l)
                    .min(post_r)
                    .min(flame)
                    .min(ray_l)
                    .min(ray_r)
                    .min(ray_ul)
                    .min(ray_ur)
            }
            IconKind::RelicAbyssalMirror => {
                let oval_r: f32 = (nx * 1.24).hypot((ny + 0.06) * 0.92);
                let frame: f32 = (oval_r - 0.35).abs() - 0.048;
                let crest: f32 = (nx.abs() + (ny + 0.44).abs()) - 0.085;
                let crack_a: f32 = Self::sd_segment(pt, (-0.16, -0.24), (0.04, -0.04)) - 0.026;
                let crack_b: f32 = Self::sd_segment(pt, (0.04, -0.04), (-0.06, 0.12)) - 0.026;
                let crack_c: f32 = Self::sd_segment(pt, (-0.06, 0.12), (0.16, 0.24)) - 0.026;
                let glint: f32 = ((nx - 0.10).abs() + (ny + 0.16).abs()) - 0.072;
                let stem: f32 = Self::sd_round_box(pt, (0.0, 0.36), (0.046, 0.09), 0.02);
                let plinth: f32 = Self::sd_round_box(pt, (0.0, 0.44), (0.24, 0.042), 0.02);
                frame
                    .min(crest)
                    .min(crack_a)
                    .min(crack_b)
                    .min(crack_c)
                    .min(glint)
                    .min(stem)
                    .min(plinth)
            }
            IconKind::RelicOuroborosSeal => {
                let rad: f32 = nx.hypot(ny);
                let ang: f32 = ny.atan2(nx);
                let body_w: f32 = 0.062 + ((ang + 1.57).sin() * 0.5 + 0.5) * 0.028;
                let coil: f32 = (rad - 0.36).abs() - body_w;
                let head_a: f32 = Self::sd_segment(pt, (-0.02, -0.36), (0.18, -0.44)) - 0.056;
                let head_b: f32 = Self::sd_segment(pt, (-0.02, -0.36), (0.16, -0.26)) - 0.048;
                let sun_v: f32 = (nx.abs() * 2.4 + ny.abs() * 0.85) - 0.19;
                let sun_h: f32 = (nx.abs() * 0.85 + ny.abs() * 2.4) - 0.19;
                let sun_c: f32 = rad - 0.095;
                coil.min(head_a)
                    .min(head_b)
                    .min(sun_v)
                    .min(sun_h)
                    .min(sun_c)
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
        let is_relic: bool = matches!(
            kind,
            IconKind::RelicChalkOfAtlas
                | IconKind::RelicHermesSandals
                | IconKind::RelicMidasLedger
                | IconKind::RelicCamusLantern
                | IconKind::RelicAbyssalMirror
                | IconKind::RelicOuroborosSeal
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
            IconKind::RelicChalkOfAtlas => (0.56, 0.88, 1.0),
            IconKind::RelicHermesSandals => (1.0, 0.76, 0.34),
            IconKind::RelicMidasLedger => (0.48, 0.96, 0.66),
            IconKind::RelicCamusLantern => (1.0, 0.90, 0.46),
            IconKind::RelicAbyssalMirror => (0.84, 0.58, 1.0),
            IconKind::RelicOuroborosSeal => (1.0, 0.62, 0.38),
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
                            let disc_a: f32 = Self::cov(rad - 0.90, aa);
                            if disc_a > 0.001 {
                                let grad: f32 = (0.58 - ny * 0.40 - nx * 0.18).clamp(0.14, 1.0);
                                let depth: f32 = (1.0 - rad * 0.52).clamp(0.32, 1.0);
                                let bg_col: (f32, f32, f32) = (
                                    (0.05 + accent.0 * 0.16 * grad) * depth,
                                    (0.07 + accent.1 * 0.15 * grad) * depth,
                                    (0.13 + accent.2 * 0.19 * grad) * depth,
                                );
                                sample = Self::blend_over(sample, bg_col, disc_a * 0.98);
                            }
                            let rim_sd: f32 = (rad - 0.86).abs() - 0.054;
                            let rim_a: f32 = Self::cov(rim_sd, aa);
                            if rim_a > 0.001 {
                                let sheen: f32 = (0.68 - ny * 0.46 - nx * 0.24).clamp(0.28, 1.24);
                                let rim_col: (f32, f32, f32) = if is_relic {
                                    (
                                        ((accent.0 * 0.55 + 0.45) * sheen).min(1.0),
                                        ((accent.1 * 0.55 + 0.38) * sheen).min(1.0),
                                        ((accent.2 * 0.55 + 0.18) * sheen).min(1.0),
                                    )
                                } else {
                                    (
                                        (accent.0 * sheen).min(1.0),
                                        (accent.1 * sheen).min(1.0),
                                        (accent.2 * sheen).min(1.0),
                                    )
                                };
                                sample = Self::blend_over(sample, rim_col, rim_a);
                            }
                            let inner_ring_sd: f32 = (rad - 0.75).abs() - 0.016;
                            let inner_ring_a: f32 = Self::cov(inner_ring_sd, aa) * 0.55;
                            if inner_ring_a > 0.001 {
                                sample = Self::blend_over(sample, (1.0, 0.92, 0.66), inner_ring_a);
                            }
                            if is_relic {
                                for (rx, ry) in
                                    [(0.0_f32, -0.84_f32), (0.0, 0.84), (-0.84, 0.0), (0.84, 0.0)]
                                {
                                    let stud_a: f32 =
                                        Self::cov((nx - rx).hypot(ny - ry) - 0.052, aa);
                                    if stud_a > 0.001 {
                                        sample =
                                            Self::blend_over(sample, (1.0, 0.94, 0.72), stud_a);
                                    }
                                }
                            }
                        }
                        let g_sd: f32 = Self::glyph_sd(kind, (nx, ny));
                        let glow_a: f32 = Self::cov(g_sd - 0.065, aa * 3.2) * 0.42;
                        if glow_a > 0.001 {
                            sample = Self::blend_over(sample, accent, glow_a);
                        }
                        let glyph_a: f32 = Self::cov(g_sd, aa);
                        if glyph_a > 0.001 {
                            let hi: f32 = (0.90 - ny * 0.28 - nx * 0.16).clamp(0.55, 1.28);
                            let fg: (f32, f32, f32) = (
                                (accent.0 * 0.48 + 0.52 * hi).min(1.0),
                                (accent.1 * 0.48 + 0.52 * hi).min(1.0),
                                (accent.2 * 0.48 + 0.52 * hi).min(1.0),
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
