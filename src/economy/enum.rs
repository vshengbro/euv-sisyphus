/// Economic production factors purchasable with Essence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssetKind {
    /// Linear base production with rising marginal cost.
    Labor,
    /// Multiplies active click output and critical resonance scaling.
    Capital,
    /// Generates compound percentage dividends on liquid Essence.
    Credit,
    /// Harvests market volatility automatically for arbitrage yield.
    Algorithm,
}

/// Macroeconomic regime governing live Essence Index drift and volatility.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarketPhase {
    /// Healthy upward drift with moderate volatility.
    Boom,
    /// Speculative euphoria with sharp upside and crash risk.
    Bubble,
    /// Sudden liquidity sell-off with steep downward pressure.
    Panic,
    /// Depressed bargain territory ideal for contrarian accumulation.
    Bust,
}
