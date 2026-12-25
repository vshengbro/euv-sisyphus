use super::*;

/// Economic production factors purchasable with Essence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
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
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum MarketPhase {
    /// Healthy upward drift with moderate volatility.
    #[default]
    Boom,
    /// Speculative euphoria with sharp upside and crash risk.
    Bubble,
    /// Sudden liquidity sell-off with steep downward pressure.
    Panic,
    /// Depressed bargain territory ideal for contrarian accumulation.
    Bust,
}

/// Permanent mythic artifacts forged with Insight that persist across ascensions.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum RelicKind {
    /// Strengthens grip and widens Perfect Stride timing window.
    ChalkOfAtlas,
    /// Accelerates stamina regeneration and extends Titan Surge duration.
    HermesSandals,
    /// Amplifies compound interest and arbitrage trading profits.
    MidasLedger,
    /// Multiplies high-altitude output in Cloud Spire and Olympus Threshold.
    CamusLantern,
    /// Turns collapses into bonus Tragic Resolve and amplifies high-risk yields.
    AbyssalMirror,
    /// Grants global yield bonus and starting Labor after Eternal Return.
    OuroborosSeal,
}

/// Active emergent synergies formed by pairing relics with doctrines or companion relics.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SynergyKind {
    /// Stoicism + Chalk of Atlas.
    StoicBastion,
    /// Hedonism + Hermes Sandals.
    BacchanalRush,
    /// Pragmatism + Midas Ledger.
    GoldenCompound,
    /// Absurdism + Camus Lantern.
    SisyphusHappy,
    /// Nihilism + Abyssal Mirror.
    VoidAlchemy,
    /// Chalk of Atlas + Hermes Sandals.
    PerpetualStride,
    /// Midas Ledger + Ouroboros Seal.
    EternalLedger,
}
