/// Gameplay audio cue events synthesized procedurally in stereo with dynamic ambience.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SoundEvent {
    /// Tactile sub-kick + pentatonic bell push whose pitch and stereo width scale with combo.
    PushStone(u32),
    /// Thunderous sub-drop + shimmering FM stereo arpeggio on resonance critical hits.
    CritResonance,
    /// Cascading golden major-9th arpeggio + sub punch confirming banked profits.
    CashOut,
    /// Seismic 808 sub-bass slam, rock crackle, and dark dissonance on entropy collapse.
    Collapse,
    /// Crisp stereo coin double-clink with warm bass body when purchasing an asset.
    BuyAsset,
    /// Crystalline stereo FM chime when executing Gold Shard market trades.
    MarketTrade,
    /// Deep cathedral temple gong + sub boom announcing a philosophical dilemma card.
    DilemmaAppear,
    /// Epic multi-octave orchestral supersaw + sub-drop + celestial choir on summit or ascension.
    Ascend,
    /// Tactile micro-transient pop for UI controls and school switches.
    UiClick,
    /// Ascending harmonic fanfare when completing a Zeigarnik milestone.
    Milestone,
    /// Bright harmonic octave bell on a rhythmic Perfect Stride push.
    PerfectStride(u32),
    /// Blazing supersaw ignition roar when triggering Titan Surge.
    SurgeIgnite,
    /// Urgent low-gong + gravel screech when a rollback Desperate Catch triggers.
    RollbackAlarm,
    /// Triumphant heroic brass chord on a Desperate Catch near-miss save.
    NearMissSave,
    /// Sweeping ethereal chord when crossing into a higher mountain zone.
    ZoneAscend,
    /// Shimmering anvil-forge chime when forging a mythic relic.
    RelicUnlock,
}

/// Active synthesizer waveform algorithm for a polyphonic stereo voice.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VoiceKind {
    /// Punchy pitch-sweeping 808 sub-bass kick drum for physical tactile impact.
    SubDrop,
    /// Two-operator FM metallic bell with rich harmonic sidebands.
    FmBell {
        /// Modulator frequency ratio relative to carrier.
        mod_ratio: f32,
        /// Initial FM modulation index.
        mod_index: f32,
    },
    /// Detuned three-oscillator unison supersaw lead/brass swell.
    SuperSaw,
    /// Deep pitch-dropping seismic rumble with low-pass filtered rock crackle.
    Rumble {
        /// Low-pass filter state.
        lp: f32,
    },
    /// Crisp dual-step metallic coin transient.
    Coin,
    /// Long-decay temple gong with inharmonic FM partials.
    Gong,
    /// Short clean UI transient pop.
    Click,
}
