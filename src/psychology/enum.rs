/// Outcome emitted by a single stone push interaction.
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
    },
    /// Stone reached 100% summit and paid out the full summit jackpot plus Insight.
    SummitJackpot {
        /// Total Essence paid out from the summit climb.
        payout: f64,
        /// Permanent Insight awarded for conquering the summit.
        insight_awarded: u64,
    },
    /// Entropy collapse triggered above 50% altitude and wiped the unbanked pot.
    EntropyCollapse {
        /// Amount of unbanked pot lost in the collapse.
        lost_pot: f64,
    },
}
