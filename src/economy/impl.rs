use super::*;

/// Inherent implementation of [`AssetKind`].
impl AssetKind {
    /// Returns all four economic asset kinds in canonical hotkey order.
    ///
    /// # Returns
    ///
    /// - `[Self; 4]` - Ordered array of all asset variants.
    pub const fn all() -> [Self; 4] {
        [Self::Labor, Self::Capital, Self::Credit, Self::Algorithm]
    }

    /// Returns the zero-based storage index for this asset kind.
    ///
    /// # Returns
    ///
    /// - `usize` - Array slot index in `0..4`.
    pub const fn index(self) -> usize {
        match self {
            Self::Labor => 0,
            Self::Capital => 1,
            Self::Credit => 2,
            Self::Algorithm => 3,
        }
    }

    /// Returns the base Essence cost of the first unit.
    ///
    /// # Returns
    ///
    /// - `f64` - Initial unit price.
    pub const fn base_cost(self) -> f64 {
        match self {
            Self::Labor => 15.0,
            Self::Capital => 65.0,
            Self::Credit => 280.0,
            Self::Algorithm => 1200.0,
        }
    }

    /// Returns the exponential marginal cost growth factor per owned unit.
    ///
    /// # Returns
    ///
    /// - `f64` - Geometric cost multiplier.
    pub const fn cost_growth(self) -> f64 {
        match self {
            Self::Labor => 1.16,
            Self::Capital => 1.22,
            Self::Credit => 1.28,
            Self::Algorithm => 1.34,
        }
    }

    /// Returns the localized Chinese display name for this asset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized asset name.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Labor => ASSET_LABOR_NAME_ZH,
            Self::Capital => ASSET_CAPITAL_NAME_ZH,
            Self::Credit => ASSET_CREDIT_NAME_ZH,
            Self::Algorithm => ASSET_ALGO_NAME_ZH,
        }
    }

    /// Returns the concise Chinese mechanical effect label for this asset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized effect description.
    pub const fn desc_zh(self) -> &'static str {
        match self {
            Self::Labor => ASSET_LABOR_DESC_ZH,
            Self::Capital => ASSET_CAPITAL_DESC_ZH,
            Self::Credit => ASSET_CREDIT_DESC_ZH,
            Self::Algorithm => ASSET_ALGO_DESC_ZH,
        }
    }
}

/// Inherent implementation of [`MarketPhase`].
impl MarketPhase {
    /// Returns the localized Chinese label for the macroeconomic phase.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Phase label in Simplified Chinese.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Boom => PHASE_BOOM_ZH,
            Self::Bubble => PHASE_BUBBLE_ZH,
            Self::Panic => PHASE_PANIC_ZH,
            Self::Bust => PHASE_BUST_ZH,
        }
    }

    /// Returns the accent color representing this market regime.
    ///
    /// # Returns
    ///
    /// - `Color` - UI accent color.
    pub const fn color(self) -> Color {
        match self {
            Self::Boom => Color::rgba(82, 224, 146, 255),
            Self::Bubble => Color::rgba(255, 206, 84, 255),
            Self::Panic => Color::rgba(246, 92, 92, 255),
            Self::Bust => Color::rgba(116, 178, 255, 255),
        }
    }
}

/// Inherent implementation of [`RelicKind`].
impl RelicKind {
    /// Returns all six mythic relics in codex display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 6]` - Complete relic catalog.
    pub const fn all() -> [Self; 6] {
        [
            Self::ChalkOfAtlas,
            Self::HermesSandals,
            Self::MidasLedger,
            Self::CamusLantern,
            Self::AbyssalMirror,
            Self::OuroborosSeal,
        ]
    }

    /// Returns the persistent bitmask flag for this relic.
    ///
    /// # Returns
    ///
    /// - `u16` - Single-bit relic flag.
    pub const fn bit(self) -> u16 {
        match self {
            Self::ChalkOfAtlas => 1 << 0,
            Self::HermesSandals => 1 << 1,
            Self::MidasLedger => 1 << 2,
            Self::CamusLantern => 1 << 3,
            Self::AbyssalMirror => 1 << 4,
            Self::OuroborosSeal => 1 << 5,
        }
    }

    /// Returns the Insight cost required to forge this relic.
    ///
    /// # Returns
    ///
    /// - `u64` - Insight forge cost.
    pub const fn insight_cost(self) -> u64 {
        match self {
            Self::ChalkOfAtlas => 2,
            Self::HermesSandals => 3,
            Self::MidasLedger => 4,
            Self::CamusLantern => 5,
            Self::AbyssalMirror => 5,
            Self::OuroborosSeal => 7,
        }
    }

    /// Returns the localized Chinese display name for this relic.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Relic name.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::ChalkOfAtlas => RELIC_CHALK_NAME_ZH,
            Self::HermesSandals => RELIC_HERMES_NAME_ZH,
            Self::MidasLedger => RELIC_MIDAS_NAME_ZH,
            Self::CamusLantern => RELIC_CAMUS_NAME_ZH,
            Self::AbyssalMirror => RELIC_ABYSS_NAME_ZH,
            Self::OuroborosSeal => RELIC_OURO_NAME_ZH,
        }
    }

    /// Returns the localized Chinese effect summary for this relic.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Relic description.
    pub const fn desc_zh(self) -> &'static str {
        match self {
            Self::ChalkOfAtlas => RELIC_CHALK_DESC_ZH,
            Self::HermesSandals => RELIC_HERMES_DESC_ZH,
            Self::MidasLedger => RELIC_MIDAS_DESC_ZH,
            Self::CamusLantern => RELIC_CAMUS_DESC_ZH,
            Self::AbyssalMirror => RELIC_ABYSS_DESC_ZH,
            Self::OuroborosSeal => RELIC_OURO_DESC_ZH,
        }
    }

    /// Returns the accent color representing this relic.
    ///
    /// # Returns
    ///
    /// - `Color` - UI accent color.
    pub const fn color(self) -> Color {
        match self {
            Self::ChalkOfAtlas => Color::rgba(136, 206, 255, 255),
            Self::HermesSandals => Color::rgba(255, 162, 198, 255),
            Self::MidasLedger => Color::rgba(104, 238, 168, 255),
            Self::CamusLantern => Color::rgba(255, 214, 96, 255),
            Self::AbyssalMirror => Color::rgba(202, 148, 255, 255),
            Self::OuroborosSeal => Color::rgba(255, 178, 86, 255),
        }
    }
}

/// Inherent implementation of [`SynergyKind`].
impl SynergyKind {
    /// Returns all seven discoverable synergies.
    ///
    /// # Returns
    ///
    /// - `[Self; 7]` - Complete synergy list.
    pub const fn all() -> [Self; 7] {
        [
            Self::StoicBastion,
            Self::BacchanalRush,
            Self::GoldenCompound,
            Self::SisyphusHappy,
            Self::VoidAlchemy,
            Self::PerpetualStride,
            Self::EternalLedger,
        ]
    }

    /// Returns the localized Chinese title for this synergy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Synergy name.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::StoicBastion => SYN_STOIC_NAME_ZH,
            Self::BacchanalRush => SYN_HEDON_NAME_ZH,
            Self::GoldenCompound => SYN_PRAG_NAME_ZH,
            Self::SisyphusHappy => SYN_ABSURD_NAME_ZH,
            Self::VoidAlchemy => SYN_NIHIL_NAME_ZH,
            Self::PerpetualStride => SYN_STRIDE_NAME_ZH,
            Self::EternalLedger => SYN_LEDGER_NAME_ZH,
        }
    }

    /// Returns the localized Chinese mechanical effect description for this synergy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Synergy effect summary.
    pub const fn desc_zh(self) -> &'static str {
        match self {
            Self::StoicBastion => SYN_STOIC_DESC_ZH,
            Self::BacchanalRush => SYN_HEDON_DESC_ZH,
            Self::GoldenCompound => SYN_PRAG_DESC_ZH,
            Self::SisyphusHappy => SYN_ABSURD_DESC_ZH,
            Self::VoidAlchemy => SYN_NIHIL_DESC_ZH,
            Self::PerpetualStride => SYN_STRIDE_DESC_ZH,
            Self::EternalLedger => SYN_LEDGER_DESC_ZH,
        }
    }

    /// Tests whether this synergy is active given the current doctrine and relic bitmask.
    ///
    /// # Arguments
    ///
    /// - `School` - Currently active philosophical doctrine.
    /// - `u16` - Bitmask of owned relics.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all requirements are satisfied.
    pub const fn is_active(self, school: School, relic_mask: u16) -> bool {
        let has_chalk: bool = (relic_mask & RelicKind::ChalkOfAtlas.bit()) != 0;
        let has_hermes: bool = (relic_mask & RelicKind::HermesSandals.bit()) != 0;
        let has_midas: bool = (relic_mask & RelicKind::MidasLedger.bit()) != 0;
        let has_camus: bool = (relic_mask & RelicKind::CamusLantern.bit()) != 0;
        let has_abyss: bool = (relic_mask & RelicKind::AbyssalMirror.bit()) != 0;
        let has_ouro: bool = (relic_mask & RelicKind::OuroborosSeal.bit()) != 0;
        match self {
            Self::StoicBastion => matches!(school, School::Stoicism) && has_chalk,
            Self::BacchanalRush => matches!(school, School::Hedonism) && has_hermes,
            Self::GoldenCompound => matches!(school, School::Pragmatism) && has_midas,
            Self::SisyphusHappy => matches!(school, School::Absurdism) && has_camus,
            Self::VoidAlchemy => matches!(school, School::Nihilism) && has_abyss,
            Self::PerpetualStride => has_chalk && has_hermes,
            Self::EternalLedger => has_midas && has_ouro,
        }
    }

    /// Collects all synergies active for `school` and `relic_mask`.
    ///
    /// # Arguments
    ///
    /// - `School` - Currently active philosophical doctrine.
    /// - `u16` - Bitmask of owned relics.
    ///
    /// # Returns
    ///
    /// - `Vec<Self>` - Active synergies.
    pub fn active_for(school: School, relic_mask: u16) -> Vec<Self> {
        let mut active: Vec<Self> = Vec::with_capacity(4);
        for syn_kind in Self::all() {
            if syn_kind.is_active(school, relic_mask) {
                active.push(syn_kind);
            }
        }
        active
    }

    /// Counts active synergies without heap allocation for hot-loop queries.
    ///
    /// # Arguments
    ///
    /// - `School` - Currently active philosophical doctrine.
    /// - `u16` - Bitmask of owned relics.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of active synergies.
    pub const fn count_active(school: School, relic_mask: u16) -> usize {
        let all: [Self; 7] = Self::all();
        let mut idx: usize = 0;
        let mut count: usize = 0;
        while idx < all.len() {
            if all[idx].is_active(school, relic_mask) {
                count += 1;
            }
            idx += 1;
        }
        count
    }
}

/// Inherent implementation of [`MarketEngine`].
impl MarketEngine {
    /// Creates a new live market engine initialized at index 100.0 in the Boom regime.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized market engine with prefilled zero-alloc ring history.
    pub fn create() -> Self {
        let mut history: VecDeque<f64> = VecDeque::with_capacity(MARKET_HISTORY_LEN);
        for idx in 0..MARKET_HISTORY_LEN {
            let wave: f64 = ((idx as f64) * 0.22).sin() * 4.5;
            history.push_back(MARKET_INIT_PRICE + wave);
        }
        Self {
            price: MARKET_INIT_PRICE,
            history,
            phase: MarketPhase::Boom,
            phase_timer: 14.0,
            tick_accum: 0.0,
            volatility_index: 0.028,
            rng_state: MARKET_INIT_SEED,
        }
    }

    /// Advances the internal xorshift64 RNG and returns a uniform float in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f64` - Symmetric pseudo-random sample.
    fn next_signed_unit(&mut self) -> f64 {
        let mut x: u64 = self.get_rng_state();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.set_rng_state(x);
        ((x as f64) / (u64::MAX as f64)) * 2.0 - 1.0
    }

    /// Advances the macroeconomic cycle and updates the live Essence Index price in O(1).
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time in seconds.
    /// - `bool` - Whether the Stoic market-lock buff currently freezes price drops.
    /// - `bool` - Whether the Chaos buff doubles volatility for wider arbitrage.
    pub fn update(&mut self, dt: f32, market_locked: bool, chaos_active: bool) {
        let next_timer: f32 = self.get_phase_timer() - dt;
        if next_timer <= 0.0 {
            let next_phase: MarketPhase = match self.get_phase() {
                MarketPhase::Boom => MarketPhase::Bubble,
                MarketPhase::Bubble => MarketPhase::Panic,
                MarketPhase::Panic => MarketPhase::Bust,
                MarketPhase::Bust => MarketPhase::Boom,
            };
            let dur: f32 = match next_phase {
                MarketPhase::Boom => 15.0,
                MarketPhase::Bubble => 11.0,
                MarketPhase::Panic => 9.0,
                MarketPhase::Bust => 12.0,
            };
            self.set_phase(next_phase);
            self.set_phase_timer(dur);
        } else {
            self.set_phase_timer(next_timer);
        }
        let accum: f32 = self.get_tick_accum() + dt;
        if accum < MARKET_TICK_SECS {
            self.set_tick_accum(accum);
            return;
        }
        self.set_tick_accum(accum - MARKET_TICK_SECS);
        let (drift, vol): (f64, f64) = match self.get_phase() {
            MarketPhase::Boom => (0.012, 0.028),
            MarketPhase::Bubble => (0.032, 0.056),
            MarketPhase::Panic => (-0.044, 0.068),
            MarketPhase::Bust => (-0.006, 0.024),
        };
        let vol_scale: f64 = if chaos_active { 1.85 } else { 1.0 };
        let shock: f64 = self.next_signed_unit() * vol * vol_scale;
        let cur: f64 = self.get_price();
        let mean_pull: f64 = (MARKET_INIT_PRICE - cur) * 0.0018;
        let mut delta_pct: f64 = drift + shock + mean_pull;
        if market_locked && delta_pct < 0.0 {
            delta_pct = 0.0;
        }
        let next_vol: f64 = self.get_volatility_index() * 0.85 + delta_pct.abs() * 0.15;
        self.set_volatility_index(next_vol);
        let next_price: f64 = (cur * (1.0 + delta_pct)).clamp(MARKET_MIN_PRICE, MARKET_MAX_PRICE);
        self.set_price(next_price);
        let hist: &mut VecDeque<f64> = self.get_mut_history();
        while hist.len() >= MARKET_HISTORY_LEN {
            let _: Option<f64> = hist.pop_front();
        }
        hist.push_back(next_price);
    }

    /// Triggers an immediate macroeconomic pullback after an Epicurean frenzy expires.
    pub fn trigger_pullback(&mut self) {
        self.set_phase(MarketPhase::Panic);
        self.set_phase_timer(6.0);
        let dropped: f64 = (self.get_price() * 0.84).max(MARKET_MIN_PRICE);
        self.set_price(dropped);
    }
}

/// Inherent implementation of [`Portfolio`].
impl Portfolio {
    /// Creates a fresh portfolio with zero balances ready for a new run.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized player balance sheet.
    pub fn create() -> Self {
        Self {
            essence: 0.0,
            run_essence: 0.0,
            lifetime_essence: 0.0,
            peak_essence: 0.0,
            shards: 0.0,
            shard_avg_cost: MARKET_INIT_PRICE,
            short_stake: 0.0,
            short_entry_price: MARKET_INIT_PRICE,
            asset_counts: [0; 4],
            total_arbitrage_profit: 0.0,
            best_single_trade: 0.0,
            total_trades_executed: 0,
            relic_mask: 0,
        }
    }

    /// Tests whether the player owns `relic`.
    ///
    /// # Arguments
    ///
    /// - `RelicKind` - Target mythic relic.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when forged and owned.
    pub fn has_relic(&self, relic: RelicKind) -> bool {
        (self.get_relic_mask() & relic.bit()) != 0
    }

    /// Unlocks `relic` inside the persistent relic bitmask.
    ///
    /// # Arguments
    ///
    /// - `RelicKind` - Target mythic relic to unlock.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when newly unlocked (`false` if already owned).
    pub fn unlock_relic(&mut self, relic: RelicKind) -> bool {
        if self.has_relic(relic) {
            return false;
        }
        self.set_relic_mask(self.get_relic_mask() | relic.bit());
        true
    }

    /// Returns total count of owned mythic relics.
    ///
    /// # Returns
    ///
    /// - `u32` - Owned relic count in `0..=6`.
    pub fn owned_relic_count(&self) -> u32 {
        (self.get_relic_mask() & 0x003F).count_ones()
    }

    /// Credits Essence into liquid, run, lifetime, and peak ledgers.
    ///
    /// # Arguments
    ///
    /// - `f64` - Non-negative Essence amount to deposit.
    pub fn add_essence(&mut self, amount: f64) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        let next: f64 = self.get_essence() + amount;
        self.set_essence(next);
        self.set_run_essence(self.get_run_essence() + amount);
        self.set_lifetime_essence(self.get_lifetime_essence() + amount);
        if next > self.get_peak_essence() {
            self.set_peak_essence(next);
        }
    }

    /// Deducts a fraction of liquid Essence without going negative.
    ///
    /// # Arguments
    ///
    /// - `f64` - Fraction in `[0.0, 1.0]` to spend.
    ///
    /// # Returns
    ///
    /// - `f64` - Actual Essence amount deducted.
    pub fn spend_fraction(&mut self, fraction: f64) -> f64 {
        let clamped: f64 = fraction.clamp(0.0, 1.0);
        let spent: f64 = self.get_essence() * clamped;
        self.set_essence((self.get_essence() - spent).max(0.0));
        spent
    }

    /// Returns the owned unit count of a specific economic asset.
    ///
    /// # Arguments
    ///
    /// - `AssetKind` - Economic asset variant.
    ///
    /// # Returns
    ///
    /// - `u32` - Number of owned units.
    pub fn asset_count(&self, kind: AssetKind) -> u32 {
        self.get_asset_counts()[kind.index()]
    }

    /// Computes the current marginal Essence cost to purchase one more unit of an asset.
    ///
    /// # Arguments
    ///
    /// - `AssetKind` - Economic asset variant.
    ///
    /// # Returns
    ///
    /// - `f64` - Marginal purchase cost in Essence.
    pub fn asset_cost(&self, kind: AssetKind) -> f64 {
        self.asset_cost_with_discount(kind, 0.0)
    }

    /// Computes the discounted marginal Essence cost for one more unit of an asset.
    ///
    /// # Arguments
    ///
    /// - `AssetKind` - Economic asset variant.
    /// - `f64` - Fractional cost discount in `[0.0, 0.5]`.
    ///
    /// # Returns
    ///
    /// - `f64` - Discounted marginal purchase cost in Essence.
    pub fn asset_cost_with_discount(&self, kind: AssetKind, discount: f64) -> f64 {
        let owned: i32 = self.asset_count(kind) as i32;
        let factor: f64 = 1.0 - discount.clamp(0.0, 0.5);
        (kind.base_cost() * kind.cost_growth().powi(owned) * factor)
            .round()
            .max(1.0)
    }

    /// Purchases one unit of an economic asset when sufficient liquid Essence is available.
    ///
    /// # Arguments
    ///
    /// - `AssetKind` - Economic asset to buy.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the purchase succeeded.
    pub fn buy_asset(&mut self, kind: AssetKind) -> bool {
        self.buy_asset_with_discount(kind, 0.0)
    }

    /// Purchases one unit of an economic asset using an optional fractional cost discount.
    ///
    /// # Arguments
    ///
    /// - `AssetKind` - Economic asset to buy.
    /// - `f64` - Fractional cost discount in `[0.0, 0.5]`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the purchase succeeded.
    pub fn buy_asset_with_discount(&mut self, kind: AssetKind, discount: f64) -> bool {
        let cost: f64 = self.asset_cost_with_discount(kind, discount);
        if self.get_essence() < cost {
            return false;
        }
        self.set_essence((self.get_essence() - cost).max(0.0));
        let mut counts: [u32; 4] = self.get_asset_counts();
        let idx: usize = kind.index();
        counts[idx] = counts[idx].saturating_add(1);
        self.set_asset_counts(counts);
        true
    }

    /// Returns the active click multiplier granted by owned Capital gears.
    ///
    /// # Returns
    ///
    /// - `f64` - Multiplicative click scaling factor (`>= 1.0`).
    pub fn click_multiplier(&self) -> f64 {
        1.0 + (self.asset_count(AssetKind::Capital) as f64) * 0.35
    }

    /// Returns the critical resonance multiplier bonus from owned Capital gears.
    ///
    /// # Returns
    ///
    /// - `f64` - Additive critical multiplier bonus.
    pub fn crit_bonus_mult(&self) -> f64 {
        (self.asset_count(AssetKind::Capital) as f64) * 0.25
    }

    /// Computes total passive Essence income per second across Labor, Credit, and Algorithm.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    /// - `f64` - School, relic, and prestige passive multiplier.
    /// - `f64` - Extra compound dividend bonus multiplier.
    ///
    /// # Returns
    ///
    /// - `f64` - Passive Essence per second.
    pub fn passive_income_per_sec(
        &self,
        market_price: f64,
        passive_mult: f64,
        compound_bonus: f64,
    ) -> f64 {
        let labor_rate: f64 = (self.asset_count(AssetKind::Labor) as f64) * 1.8;
        let credit_cnt: f64 = self.asset_count(AssetKind::Credit) as f64;
        let credit_rate: f64 =
            (self.get_essence() * 0.012 * credit_cnt * compound_bonus).min(35_000.0 * credit_cnt);
        let algo_cnt: f64 = self.asset_count(AssetKind::Algorithm) as f64;
        let spread_factor: f64 = ((market_price - MARKET_INIT_PRICE).abs() / 35.0) + 1.0;
        let algo_rate: f64 = algo_cnt * 18.0 * spread_factor;
        let midas_mult: f64 = if self.has_relic(RelicKind::MidasLedger) {
            1.28
        } else {
            1.0
        };
        (labor_rate + credit_rate + algo_rate) * passive_mult * midas_mult
    }

    /// Converts half of liquid Essence into Gold Shards at the current market price.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    ///
    /// # Returns
    ///
    /// - `f64` - Number of Gold Shards bought (`0.0` when insufficient Essence).
    pub fn buy_shards_half(&mut self, market_price: f64) -> f64 {
        let spend: f64 = self.get_essence() * 0.5;
        if spend < 10.0 || market_price <= 1.0 {
            return 0.0;
        }
        let bought: f64 = spend / market_price;
        let old_shards: f64 = self.get_shards();
        let total_shards: f64 = old_shards + bought;
        let new_avg: f64 = if total_shards > 1e-6 {
            (old_shards * self.get_shard_avg_cost() + spend) / total_shards
        } else {
            market_price
        };
        self.set_essence((self.get_essence() - spend).max(0.0));
        self.set_shards(total_shards);
        self.set_shard_avg_cost(new_avg);
        self.set_total_trades_executed(self.get_total_trades_executed().saturating_add(1));
        bought
    }

    /// Liquidates all owned Gold Shards at the current market price and records arbitrage PnL.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    /// - `f64` - School and relic arbitrage bonus multiplier (`>= 1.0`).
    ///
    /// # Returns
    ///
    /// - `(f64, f64)` - Total Essence proceeds and realized net profit (or loss).
    pub fn sell_all_shards(&mut self, market_price: f64, arb_mult: f64) -> (f64, f64) {
        let held: f64 = self.get_shards();
        if held <= 1e-6 {
            return (0.0, 0.0);
        }
        let cost_basis: f64 = held * self.get_shard_avg_cost();
        let raw_proceeds: f64 = held * market_price;
        let net_profit: f64 = raw_proceeds - cost_basis;
        let midas_bonus: f64 = if self.has_relic(RelicKind::MidasLedger) {
            1.28
        } else {
            1.0
        };
        let boosted_proceeds: f64 = if net_profit > 0.0 {
            cost_basis + net_profit * arb_mult * midas_bonus
        } else {
            raw_proceeds
        };
        let realized: f64 = boosted_proceeds - cost_basis;
        self.set_shards(0.0);
        self.set_shard_avg_cost(market_price);
        self.add_essence(boosted_proceeds);
        self.set_total_trades_executed(self.get_total_trades_executed().saturating_add(1));
        if realized > 0.0 {
            self.set_total_arbitrage_profit(self.get_total_arbitrage_profit() + realized);
            if realized > self.get_best_single_trade() {
                self.set_best_single_trade(realized);
            }
        }
        (boosted_proceeds, realized)
    }

    /// Opens or tops up a contrarian crash-hedge short contract committing 35% of liquid Essence.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    ///
    /// # Returns
    ///
    /// - `f64` - Essence staked into the short hedge (`0.0` if insufficient funds).
    pub fn open_short_hedge(&mut self, market_price: f64) -> f64 {
        let stake: f64 = self.get_essence() * 0.35;
        if stake < 15.0 || market_price <= 1.0 {
            return 0.0;
        }
        let old_stake: f64 = self.get_short_stake();
        let next_stake: f64 = old_stake + stake;
        let next_entry: f64 = if next_stake > 1e-6 {
            (old_stake * self.get_short_entry_price() + stake * market_price) / next_stake
        } else {
            market_price
        };
        self.set_essence((self.get_essence() - stake).max(0.0));
        self.set_short_stake(next_stake);
        self.set_short_entry_price(next_entry);
        self.set_total_trades_executed(self.get_total_trades_executed().saturating_add(1));
        stake
    }

    /// Estimates unrealized profit or loss on the open contrarian short hedge.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    ///
    /// # Returns
    ///
    /// - `f64` - Unrealized net PnL in Essence (`> 0.0` when market fell below entry).
    pub fn short_unrealized_pnl(&self, market_price: f64) -> f64 {
        let stake: f64 = self.get_short_stake();
        let entry: f64 = self.get_short_entry_price();
        if stake <= 1e-6 || entry <= 1.0 {
            return 0.0;
        }
        let pct_drop: f64 = ((entry - market_price) / entry).clamp(-0.65, 2.0);
        stake * pct_drop * 1.45
    }

    /// Settles the active contrarian short hedge and credits principal plus leveraged PnL.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    /// - `f64` - Doctrine and synergy profit multiplier (`>= 1.0`).
    ///
    /// # Returns
    ///
    /// - `(f64, f64)` - `(total_payout, realized_net_profit)`.
    pub fn close_short_hedge(&mut self, market_price: f64, bonus_mult: f64) -> (f64, f64) {
        let stake: f64 = self.get_short_stake();
        if stake <= 1e-6 {
            return (0.0, 0.0);
        }
        let raw_pnl: f64 = self.short_unrealized_pnl(market_price);
        let final_pnl: f64 = if raw_pnl > 0.0 {
            raw_pnl * bonus_mult.max(1.0)
        } else {
            raw_pnl
        };
        let payout: f64 = (stake + final_pnl).max(stake * 0.25);
        let realized: f64 = payout - stake;
        self.set_short_stake(0.0);
        self.set_short_entry_price(market_price);
        self.add_essence(payout);
        self.set_total_trades_executed(self.get_total_trades_executed().saturating_add(1));
        if realized > 0.0 {
            self.set_total_arbitrage_profit(self.get_total_arbitrage_profit() + realized);
            if realized > self.get_best_single_trade() {
                self.set_best_single_trade(realized);
            }
        }
        (payout, realized)
    }

    /// Resets current-run Essence, Shards, Hedges, and Assets upon Eternal Return ascension.
    pub fn reset_for_ascension(&mut self) {
        self.set_essence(0.0);
        self.set_run_essence(0.0);
        self.set_shards(0.0);
        self.set_shard_avg_cost(MARKET_INIT_PRICE);
        self.set_short_stake(0.0);
        self.set_short_entry_price(MARKET_INIT_PRICE);
        self.set_asset_counts([0; 4]);
    }

    /// Resets current-run state upon Eternal Return while applying persistent Ouroboros Seal starter assets.
    pub fn reset_for_ascension_with_relics(&mut self) {
        self.reset_for_ascension();
        if self.has_relic(RelicKind::OuroborosSeal) {
            self.set_asset_counts([2, 0, 0, 0]);
        }
    }
}
