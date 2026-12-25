use super::*;

/// Atmospheric and physical mountain zone scaled by current climb altitude.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum MountainZone {
    /// Volcanic underworld foothills (`0%..25%`).
    #[default]
    TartarusFoothills,
    /// Bronze sunset ridge with Doric ruins (`25%..50%`).
    ScorchedRidge,
    /// Blinding golden alpine clouds (`50%..75%`).
    CloudSpire,
    /// Cosmic solar eclipse summit threshold (`75%..100%`).
    OlympusThreshold,
}

/// Dynamic mountain weather condition shifting climb physics, yield, and risk.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum WeatherKind {
    /// Balanced visibility and traction.
    #[default]
    ClearSkies,
    /// Tailwind boosts stride speed while slightly loosening grip.
    SolarGale,
    /// Volcanic ash increases slope friction while enriching Essence yield.
    AshStorm,
    /// Rare cosmic eclipse amplifying crit chance, summit jackpots, and collapse tension.
    DivineEclipse,
}

/// Rhythmic timing quality evaluated on each boulder push.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StrideQuality {
    /// Standard push outside the rhythmic sweet spot.
    #[default]
    Normal,
    /// Timed inside the rhythmic stride window for bonus climb, lower fatigue, and higher crit chance.
    Perfect,
    /// Overexerted push executed with depleted stamina.
    Fatigued,
}

/// Outcome emitted by a single stone push, desperate catch, or expired rollback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PushOutcome {
    /// Normal or critical push that raised altitude and grew the unbanked pot.
    Climbed {
        /// Instant base Essence credited directly to liquid balance.
        instant_gain: f64,
        /// Essence added into the leveraged unbanked climb pot.
        pot_added: f64,
        /// Whether variable-ratio resonance critical hit triggered.
        is_crit: bool,
        /// Active critical multiplier applied (`1.0` when not a crit).
        crit_mult: f64,
        /// Rhythmic cadence quality of this stride.
        stride: StrideQuality,
        /// Newly entered mountain zone if this push crossed a zone threshold.
        zone_changed: Option<MountainZone>,
    },
    /// Stone reached 100% summit and paid out the full summit jackpot plus Insight.
    SummitJackpot {
        /// Total Essence paid out from the summit climb.
        payout: f64,
        /// Permanent Insight awarded for conquering the summit.
        insight_awarded: u64,
    },
    /// High-altitude slip triggered a dramatic Desperate Catch window before full collapse.
    RollbackTriggered {
        /// Unbanked pot currently threatened by the slip.
        pot_at_risk: f64,
    },
    /// Player braced in time during a rollback to salvage most of the unbanked pot.
    DesperateCatchSaved {
        /// Portion of the unbanked pot preserved after stabilizing the stone.
        salvaged_pot: f64,
        /// Immediate adrenaline Essence bonus awarded for the save.
        adrenaline_bonus: f64,
    },
    /// Uncaught rollback tumbled to the valley, wiping the pot while granting Tragic Resolve.
    EntropyCollapse {
        /// Amount of unbanked pot lost in the tumble.
        lost_pot: f64,
        /// Permanent Tragic Resolve meta-progress earned from the fall.
        tragic_resolve_gained: u64,
    },
}
