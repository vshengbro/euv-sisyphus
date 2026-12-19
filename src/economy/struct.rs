use super::*;

/// Live macroeconomic market engine driving the Essence Index sparkline and arbitrage.
#[derive(CustomDebug, Data)]
pub struct MarketEngine {
    /// Current Essence Index price per Gold Shard.
    #[get(type(copy))]
    pub(crate) price: f64,
    /// Rolling price history used for rendering the live chart.
    pub(crate) history: Vec<f64>,
    /// Current macroeconomic cycle regime.
    #[get(type(copy))]
    pub(crate) phase: MarketPhase,
    /// Remaining seconds in the current macroeconomic phase.
    #[get(type(copy))]
    pub(crate) phase_timer: f32,
    /// Sub-tick accumulator for periodic price updates.
    #[get(type(copy))]
    pub(crate) tick_accum: f32,
    /// Deterministic xorshift64 pseudo-random state.
    #[get(type(copy))]
    pub(crate) rng_state: u64,
}

/// Player economic balance sheet tracking Essence, Gold Shards, and production assets.
#[derive(CustomDebug, Data)]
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
    /// Owned counts for `[Labor, Capital, Credit, Algorithm]`.
    #[get(type(copy))]
    pub(crate) asset_counts: [u32; 4],
    /// Cumulative realized arbitrage profit from buying low and selling high.
    #[get(type(copy))]
    pub(crate) total_arbitrage_profit: f64,
}
