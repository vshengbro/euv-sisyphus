use super::*;

/// Philosophical doctrine governing mechanics, trade-offs, and relic synergies.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum School {
    /// Halves momentum decay, cuts collapse risk by 45%, and extends Desperate Catch window.
    #[default]
    Stoicism,
    /// Multiplies high-altitude summit payout, Eternal Return Insight, and Perfect Stride climb.
    Absurdism,
    /// Boosts critical resonance chance, critical multiplier, and stamina recovery on crits.
    Hedonism,
    /// Converts high-altitude danger and market panics into raw yield and collapse Insight.
    Nihilism,
    /// Boosts passive production, arbitrage profits, compound dividends, and asset discounts.
    Pragmatism,
}

/// Interactive philosophical paradox or mountain encounter card.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum DilemmaKind {
    /// Utilitarian sacrifice vs deontological flow protection.
    Trolley,
    /// Intense short-term frenzy vs calm annuity yield.
    Epicurus,
    /// Downside market lock vs doubled arbitrage volatility.
    StoicControl,
    /// Trade momentum for permanent Insight vs instant full momentum burst.
    Nietzsche,
    /// Asymmetric positive-EV gamble vs safe compound dividend.
    PascalWager,
    /// Wu-wei passive multiplier vs active push multiplier.
    Zhuangzi,
    /// Zeus lightning climb loan vs Prometheus stolen-fire permanent multiplier.
    GodsBargain,
    /// Hold the steepening ridge for pot surge vs brace for full grip and shield.
    RockslideOmen,
    /// Race a phantom rival for Surge burst vs absorb its cadence for Insight.
    RivalEcho,
    /// Abandon altitude for immediate windfall vs double down on absurdity.
    ExistentialTemptation,
}

/// Steam-ready persistent achievements granting permanent global yield bonuses.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AchievementId {
    /// Completed 10 stone pushes.
    FirstClimb,
    /// Achieved a 5x consecutive Perfect Stride streak.
    PerfectRhythm,
    /// Awakened Golden Flow State for the first time.
    FlowAwakened,
    /// Executed a Desperate Catch near-miss save.
    NearMissSavior,
    /// Earned over 500 Essence in cumulative market arbitrage profit.
    MarketWolf,
    /// Executed at least 3 market trades or short hedges.
    ContrarianSage,
    /// Reached the 100% Olympus summit for the first time.
    SummitConqueror,
    /// Forged at least 1 Mythic Relic.
    RelicBearer,
    /// Activated at least 2 simultaneous Relic-Doctrine or pair synergies.
    SynergyMaster,
    /// Adopted all 5 philosophical doctrines.
    PhilosopherKing,
    /// Completed Eternal Return ascension.
    EternalReturn,
    /// Conquered 5 summits or 3 Eternal Return ascensions.
    OlympusLegend,
}
