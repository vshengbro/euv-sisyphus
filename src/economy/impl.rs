use super::*;

/// Inherent implementation of [`AssetKind`].
impl AssetKind {
    /// Returns all four economic asset kinds in canonical hotkey order.
    ///
    /// # Returns
    ///
    /// - `[Self; 4]` - Ordered array of all asset variants.
    pub fn all() -> [Self; 4] {
        [Self::Labor, Self::Capital, Self::Credit, Self::Algorithm]
    }

    /// Returns the zero-based storage index for this asset kind.
    ///
    /// # Returns
    ///
    /// - `usize` - Array slot index in `0..4`.
    pub fn index(self) -> usize {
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
    pub fn base_cost(self) -> f64 {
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
    pub fn cost_growth(self) -> f64 {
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
    pub fn name_zh(self) -> &'static str {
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
    pub fn desc_zh(self) -> &'static str {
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
    pub fn name_zh(self) -> &'static str {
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
    pub fn color(self) -> Color {
        match self {
            Self::Boom => Color::rgba(82, 224, 146, 255),
            Self::Bubble => Color::rgba(255, 206, 84, 255),
            Self::Panic => Color::rgba(246, 92, 92, 255),
            Self::Bust => Color::rgba(116, 178, 255, 255),
        }
    }
}

/// Inherent implementation of [`MarketEngine`].
impl MarketEngine {
    /// Creates a new live market engine initialized at index 100.0 in the Boom regime.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized market engine with prefilled sparkline history.
    pub fn create() -> Self {
        let mut history: Vec<f64> = Vec::with_capacity(MARKET_HISTORY_LEN);
        for idx in 0..MARKET_HISTORY_LEN {
            let wave: f64 = ((idx as f64) * 0.22).sin() * 4.5;
            history.push(MARKET_INIT_PRICE + wave);
        }
        Self {
            price: MARKET_INIT_PRICE,
            history,
            phase: MarketPhase::Boom,
            phase_timer: 14.0,
            tick_accum: 0.0,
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

    /// Advances the macroeconomic cycle and updates the live Essence Index price.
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
        let next_price: f64 = (cur * (1.0 + delta_pct)).clamp(MARKET_MIN_PRICE, MARKET_MAX_PRICE);
        self.set_price(next_price);
        let hist: &mut Vec<f64> = self.get_mut_history();
        if hist.len() >= MARKET_HISTORY_LEN {
            let _: f64 = hist.remove(0);
        }
        hist.push(next_price);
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
            asset_counts: [0; 4],
            total_arbitrage_profit: 0.0,
        }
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
        let owned: i32 = self.asset_count(kind) as i32;
        (kind.base_cost() * kind.cost_growth().powi(owned)).round()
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
        let cost: f64 = self.asset_cost(kind);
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
    /// - `f64` - School and prestige passive multiplier.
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
            (self.get_essence() * 0.012 * credit_cnt * compound_bonus).min(25_000.0 * credit_cnt);
        let algo_cnt: f64 = self.asset_count(AssetKind::Algorithm) as f64;
        let spread_factor: f64 = ((market_price - MARKET_INIT_PRICE).abs() / 35.0) + 1.0;
        let algo_rate: f64 = algo_cnt * 18.0 * spread_factor;
        (labor_rate + credit_rate + algo_rate) * passive_mult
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
        bought
    }

    /// Liquidates all owned Gold Shards at the current market price and records arbitrage PnL.
    ///
    /// # Arguments
    ///
    /// - `f64` - Current live Essence Index price.
    /// - `f64` - School arbitrage bonus multiplier (`>= 1.0`).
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
        let boosted_proceeds: f64 = if net_profit > 0.0 {
            cost_basis + net_profit * arb_mult
        } else {
            raw_proceeds
        };
        let realized: f64 = boosted_proceeds - cost_basis;
        self.set_shards(0.0);
        self.set_shard_avg_cost(market_price);
        self.add_essence(boosted_proceeds);
        if realized > 0.0 {
            self.set_total_arbitrage_profit(self.get_total_arbitrage_profit() + realized);
        }
        (boosted_proceeds, realized)
    }

    /// Resets current-run Essence, Shards, and Assets upon Eternal Recurrence ascension.
    pub fn reset_for_ascension(&mut self) {
        self.set_essence(0.0);
        self.set_run_essence(0.0);
        self.set_shards(0.0);
        self.set_shard_avg_cost(MARKET_INIT_PRICE);
        self.set_asset_counts([0; 4]);
    }
}
