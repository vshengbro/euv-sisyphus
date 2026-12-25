use super::*;

/// Live macroeconomic market engine driving the Essence Index sparkline, arbitrage, and short hedges.
#[derive(Clone, CustomDebug, Data, Deserialize, Serialize)]
pub struct MarketEngine {
    /// Current Essence Index price per Gold Shard.
    #[get(type(copy))]
    pub(crate) price: f64,
    /// Fixed-capacity ring buffer of recent prices for zero-alloc live charting.
    pub(crate) history: VecDeque<f64>,
    /// Current macroeconomic cycle regime.
    #[get(type(copy))]
    pub(crate) phase: MarketPhase,
    /// Remaining seconds in the current macroeconomic phase.
    #[get(type(copy))]
    pub(crate) phase_timer: f32,
    /// Sub-tick accumulator for periodic price updates.
    #[get(type(copy))]
    pub(crate) tick_accum: f32,
    /// Smoothed realized price volatility measure (`>= 0.0`).
    #[get(type(copy))]
    pub(crate) volatility_index: f64,
    /// Deterministic xorshift64 pseudo-random state.
    #[get(type(copy))]
    pub(crate) rng_state: u64,
}

/// Player economic balance sheet tracking Essence, Gold Shards, Short Hedges, Relics, and production assets.
#[derive(Clone, CustomDebug, Data, Deserialize, Serialize)]
pub struct Portfolio {
    /// Liquid Essence currency available for purchases and market trades.
    #[get(type(copy))]
    pub(crate) essence: f64,
    /// Cumulative Essence earned across the current run.
    #[get(type(copy))]
    pub(crate) run_essence: f64,
    /// Cumulative Essence earned across all ascensions.
    #[get(type(copy))]
    pub(crate) lifetime_essence: f64,
    /// Highest liquid Essence balance achieved.
    #[get(type(copy))]
    pub(crate) peak_essence: f64,
    /// Owned Gold Shard units exposed to live Essence Index price swings.
    #[get(type(copy))]
    pub(crate) shards: f64,
    /// Weighted average Essence cost paid per owned Gold Shard.
    #[get(type(copy))]
    pub(crate) shard_avg_cost: f64,
    /// Liquid Essence staked in an active contrarian crash-hedge short contract.
    #[get(type(copy))]
    pub(crate) short_stake: f64,
    /// Market price recorded when the active short hedge was opened.
    #[get(type(copy))]
    pub(crate) short_entry_price: f64,
    /// Owned counts for `[Labor, Capital, Credit, Algorithm]`.
    #[get(type(copy))]
    pub(crate) asset_counts: [u32; 4],
    /// Cumulative realized arbitrage and hedge profit.
    #[get(type(copy))]
    pub(crate) total_arbitrage_profit: f64,
    /// Highest single-trade realized profit across lifetime play.
    #[get(type(copy))]
    pub(crate) best_single_trade: f64,
    /// Total market buy, sell, and hedge trades executed.
    #[get(type(copy))]
    pub(crate) total_trades_executed: u32,
    /// Persistent bitmask of forged mythic relics.
    #[get(type(copy))]
    pub(crate) relic_mask: u16,
}
