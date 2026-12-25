use super::*;

/// Inherent implementation of [`MixerState`].
impl MixerState {
    /// Creates an unmuted stereo mixer with Schroeder reverb buffers and dynamic ambience.
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized stereo mixer state.
    pub(crate) fn create() -> Self {
        Self {
            voices: Vec::with_capacity(64),
            muted: false,
            master_volume: 0.85,
            seed: MIXER_INIT_SEED,
            active_play: false,
            intensity: 0.0,
            danger: 0.0,
            in_flow: false,
            drone_phase_a: 0.0,
            drone_phase_b: 0.0,
            flow_phase_c: 0.0,
            lfo_phase: 0.0,
            comb_l: vec![0.0; REVERB_COMB_A_LEN],
            comb_r: vec![0.0; REVERB_COMB_B_LEN],
            comb_idx_l: 0,
            comb_idx_r: 0,
            allpass_l: vec![0.0; REVERB_ALLPASS_LEN],
            allpass_r: vec![0.0; REVERB_ALLPASS_LEN],
            allpass_idx: 0,
        }
    }

    /// Advances the internal LFSR and returns a pseudo-random sample in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Pseudo-random noise value.
    pub(crate) fn next_rand(&mut self) -> f32 {
        let mut x: u32 = self.get_seed();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.set_seed(x);
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Enqueues a single stereo voice with pre-delay and pan, pruning oldest voices if full.
    ///
    /// # Arguments
    ///
    /// - `Voice` - Configured stereo synthesizer voice.
    fn push_voice(&mut self, voice: Voice) {
        if self.get_voices().len() >= MIXER_VOICE_LIMIT {
            let _: Voice = self.get_mut_voices().remove(0);
        }
        self.get_mut_voices().push(voice);
    }

    /// Triggers a multi-layered procedural stereo sound event with sub-bass punch and FM harmonics.
    ///
    /// # Arguments
    ///
    /// - `SoundEvent` - Gameplay sound event to synthesize.
    pub(crate) fn trigger(&mut self, event: SoundEvent) {
        if self.get_muted() {
            return;
        }
        let jitter: f32 = 1.0 + self.next_rand() * 0.015;
        let pan_rnd: f32 = self.next_rand() * 0.45;
        let rseed: u32 = self.get_seed().wrapping_add(MIXER_SEED_STEP);
        match event {
            SoundEvent::PushStone(combo) => {
                let idx: usize = (combo as usize).min(PENTATONIC_SCALE.len() - 1);
                let octave: f32 = if combo >= 16 { 1.5 } else { 1.0 };
                let freq: f32 = PENTATONIC_SCALE[idx] * octave * jitter;
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.14,
                    freq: 64.0 + (idx as f32) * 2.5,
                    gain: 0.36,
                    pan: 0.0,
                    rng: rseed,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::FmBell {
                        mod_ratio: 2.0,
                        mod_index: 2.4 + (combo.min(20) as f32) * 0.08,
                    },
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.30,
                    freq,
                    gain: 0.24,
                    pan: pan_rnd,
                    rng: rseed ^ 0x1357,
                });
                if combo >= 6 {
                    self.push_voice(Voice {
                        kind: VoiceKind::SuperSaw,
                        delay: 0.015,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.22,
                        freq: freq * 1.5,
                        gain: 0.11,
                        pan: -pan_rnd,
                        rng: rseed ^ 0x2468,
                    });
                }
            }
            SoundEvent::CritResonance => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.34,
                    freq: 52.0,
                    gain: 0.56,
                    pan: 0.0,
                    rng: rseed,
                });
                for (i, &mult) in CRIT_HARMONICS.iter().enumerate() {
                    let pan: f32 = if i % 2 == 0 { -0.65 } else { 0.65 };
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 3.01,
                            mod_index: 4.2,
                        },
                        delay: (i as f32) * 0.026,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.62,
                        freq: 523.25 * mult * jitter,
                        gain: 0.22,
                        pan,
                        rng: rseed.wrapping_add(i as u32 * 97),
                    });
                }
                self.push_voice(Voice {
                    kind: VoiceKind::SuperSaw,
                    delay: 0.02,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.54,
                    freq: 261.63 * jitter,
                    gain: 0.20,
                    pan: 0.0,
                    rng: rseed ^ 0x99AA,
                });
            }
            SoundEvent::CashOut => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.26,
                    freq: 65.41,
                    gain: 0.44,
                    pan: 0.0,
                    rng: rseed,
                });
                for (i, &freq) in CASHOUT_CHORD.iter().enumerate() {
                    let pan: f32 = ((i as f32) - 1.5) * 0.42;
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 2.0,
                            mod_index: 3.1,
                        },
                        delay: (i as f32) * 0.042,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.68,
                        freq: freq * jitter,
                        gain: 0.21,
                        pan,
                        rng: rseed.wrapping_add(i as u32 * 131),
                    });
                }
            }
            SoundEvent::Collapse => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.72,
                    freq: 46.0,
                    gain: 0.68,
                    pan: 0.0,
                    rng: rseed,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::Rumble { lp: 0.0 },
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.95,
                    freq: 78.0,
                    gain: 0.56,
                    pan: -0.35,
                    rng: rseed ^ 0x55AA,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::Gong,
                    delay: 0.02,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.85,
                    freq: 116.54,
                    gain: 0.34,
                    pan: 0.35,
                    rng: rseed ^ 0xAA55,
                });
            }
            SoundEvent::BuyAsset => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.12,
                    freq: 82.0,
                    gain: 0.28,
                    pan: 0.0,
                    rng: rseed,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::Coin,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.22,
                    freq: 987.77 * jitter,
                    gain: 0.25,
                    pan: -0.3,
                    rng: rseed ^ 0x11,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::FmBell {
                        mod_ratio: 2.5,
                        mod_index: 2.2,
                    },
                    delay: 0.055,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.30,
                    freq: 1318.51 * jitter,
                    gain: 0.20,
                    pan: 0.3,
                    rng: rseed ^ 0x22,
                });
            }
            SoundEvent::MarketTrade => {
                for (i, mult) in [1.0_f32, 1.25, 1.5].into_iter().enumerate() {
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 3.5,
                            mod_index: 2.8,
                        },
                        delay: (i as f32) * 0.032,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.38,
                        freq: 880.0 * mult * jitter,
                        gain: 0.19,
                        pan: ((i as f32) - 1.0) * 0.55,
                        rng: rseed.wrapping_add(i as u32 * 53),
                    });
                }
            }
            SoundEvent::DilemmaAppear => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.65,
                    freq: 55.0,
                    gain: 0.52,
                    pan: 0.0,
                    rng: rseed,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::Gong,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 1.65,
                    freq: 146.83 * jitter,
                    gain: 0.38,
                    pan: -0.4,
                    rng: rseed ^ 0x7711,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::FmBell {
                        mod_ratio: 1.414,
                        mod_index: 3.8,
                    },
                    delay: 0.04,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 1.45,
                    freq: 220.0 * jitter,
                    gain: 0.24,
                    pan: 0.4,
                    rng: rseed ^ 0x8822,
                });
            }
            SoundEvent::Ascend => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.85,
                    freq: 48.0,
                    gain: 0.64,
                    pan: 0.0,
                    rng: rseed,
                });
                for (i, &freq) in ASCEND_CHORD.iter().enumerate() {
                    let pan: f32 = ((i as f32) - 2.5) * 0.32;
                    self.push_voice(Voice {
                        kind: VoiceKind::SuperSaw,
                        delay: (i as f32) * 0.048,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 1.35,
                        freq,
                        gain: 0.17,
                        pan,
                        rng: rseed.wrapping_add(i as u32 * 173),
                    });
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 2.0,
                            mod_index: 3.5,
                        },
                        delay: (i as f32) * 0.055 + 0.02,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 1.15,
                        freq: freq * 2.0,
                        gain: 0.13,
                        pan: -pan,
                        rng: rseed.wrapping_add(i as u32 * 211),
                    });
                }
            }
            SoundEvent::Milestone => {
                for (i, freq) in [440.0_f32, 554.37, 659.25, 880.0].into_iter().enumerate() {
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 2.0,
                            mod_index: 2.9,
                        },
                        delay: (i as f32) * 0.05,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.65,
                        freq,
                        gain: 0.22,
                        pan: ((i as f32) - 1.5) * 0.4,
                        rng: rseed.wrapping_add(i as u32 * 89),
                    });
                }
            }
            SoundEvent::UiClick => {
                self.push_voice(Voice {
                    kind: VoiceKind::Click,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.055,
                    freq: 760.0 * jitter,
                    gain: 0.18,
                    pan: 0.0,
                    rng: rseed,
                });
            }
            SoundEvent::PerfectStride(streak) => {
                let idx: usize = (streak as usize + 2).min(PENTATONIC_SCALE.len() - 1);
                let freq: f32 = PENTATONIC_SCALE[idx] * jitter;
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.16,
                    freq: 72.0,
                    gain: 0.42,
                    pan: 0.0,
                    rng: rseed,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::FmBell {
                        mod_ratio: 2.0,
                        mod_index: 3.2,
                    },
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.42,
                    freq: freq * 1.5,
                    gain: 0.28,
                    pan: -0.35,
                    rng: rseed ^ 0x41,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::FmBell {
                        mod_ratio: 3.0,
                        mod_index: 2.4,
                    },
                    delay: 0.025,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.38,
                    freq: freq * 2.0,
                    gain: 0.20,
                    pan: 0.35,
                    rng: rseed ^ 0x82,
                });
            }
            SoundEvent::SurgeIgnite => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.48,
                    freq: 54.0,
                    gain: 0.62,
                    pan: 0.0,
                    rng: rseed,
                });
                for (i, freq) in [220.0_f32, 329.63, 440.0, 659.25].into_iter().enumerate() {
                    self.push_voice(Voice {
                        kind: VoiceKind::SuperSaw,
                        delay: (i as f32) * 0.028,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.72,
                        freq: freq * jitter,
                        gain: 0.19,
                        pan: ((i as f32) - 1.5) * 0.45,
                        rng: rseed.wrapping_add(i as u32 * 67),
                    });
                }
            }
            SoundEvent::RollbackAlarm => {
                self.push_voice(Voice {
                    kind: VoiceKind::Rumble { lp: 0.0 },
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.65,
                    freq: 92.0,
                    gain: 0.48,
                    pan: -0.3,
                    rng: rseed,
                });
                self.push_voice(Voice {
                    kind: VoiceKind::Gong,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.75,
                    freq: 185.0,
                    gain: 0.34,
                    pan: 0.3,
                    rng: rseed ^ 0x333,
                });
            }
            SoundEvent::NearMissSave => {
                self.push_voice(Voice {
                    kind: VoiceKind::SubDrop,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 0.30,
                    freq: 68.0,
                    gain: 0.52,
                    pan: 0.0,
                    rng: rseed,
                });
                for (i, freq) in [392.0_f32, 523.25, 659.25, 1046.5].into_iter().enumerate() {
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 2.0,
                            mod_index: 3.4,
                        },
                        delay: (i as f32) * 0.032,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.68,
                        freq,
                        gain: 0.24,
                        pan: ((i as f32) - 1.5) * 0.42,
                        rng: rseed.wrapping_add(i as u32 * 101),
                    });
                }
            }
            SoundEvent::ZoneAscend => {
                for (i, freq) in [261.63_f32, 392.0, 523.25, 783.99].into_iter().enumerate() {
                    self.push_voice(Voice {
                        kind: VoiceKind::SuperSaw,
                        delay: (i as f32) * 0.055,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.90,
                        freq,
                        gain: 0.16,
                        pan: ((i as f32) - 1.5) * 0.38,
                        rng: rseed.wrapping_add(i as u32 * 149),
                    });
                }
            }
            SoundEvent::RelicUnlock => {
                self.push_voice(Voice {
                    kind: VoiceKind::Gong,
                    delay: 0.0,
                    phase: 0.0,
                    aux_phase: 0.0,
                    age: 0.0,
                    duration: 1.05,
                    freq: 293.66,
                    gain: 0.34,
                    pan: 0.0,
                    rng: rseed,
                });
                for (i, freq) in [587.33_f32, 880.0, 1174.66].into_iter().enumerate() {
                    self.push_voice(Voice {
                        kind: VoiceKind::FmBell {
                            mod_ratio: 2.5,
                            mod_index: 3.0,
                        },
                        delay: (i as f32) * 0.045,
                        phase: 0.0,
                        aux_phase: 0.0,
                        age: 0.0,
                        duration: 0.85,
                        freq,
                        gain: 0.22,
                        pan: ((i as f32) - 1.0) * 0.45,
                        rng: rseed.wrapping_add(i as u32 * 73),
                    });
                }
            }
        }
    }

    /// Mixes active stereo voices, dynamic ambient soundscape, and Schroeder stereo reverb into interleaved 16-bit stereo PCM (`[L, R, L, R, ...]`).
    ///
    /// # Arguments
    ///
    /// - `&mut [i16]` - Destination interleaved stereo PCM sample slice.
    /// - `f32` - Output sample rate in hertz.
    pub(crate) fn mix_into(&mut self, out: &mut [i16], sample_rate: f32) {
        if self.get_muted() {
            out.fill(0);
            return;
        }
        let dt: f32 = 1.0 / sample_rate;
        let frames: usize = out.len() / 2;
        for f_idx in 0..frames {
            let mut dry_l: f32 = 0.0;
            let mut dry_r: f32 = 0.0;
            if self.get_active_play() {
                let pa: f32 = (self.get_drone_phase_a() + 55.0 * dt * TAU).rem_euclid(TAU);
                let pb: f32 = (self.get_drone_phase_b() + 82.41 * dt * TAU).rem_euclid(TAU);
                let pc: f32 = (self.get_flow_phase_c() + 220.0 * dt * TAU).rem_euclid(TAU);
                let lfo_rate: f32 = 0.35 + self.get_danger() * 2.4;
                let plfo: f32 = (self.get_lfo_phase() + lfo_rate * dt * TAU).rem_euclid(TAU);
                self.set_drone_phase_a(pa);
                self.set_drone_phase_b(pb);
                self.set_flow_phase_c(pc);
                self.set_lfo_phase(plfo);
                let breath: f32 = 0.65 + 0.35 * plfo.sin();
                let base_pad: f32 =
                    (pa.sin() * 0.62 + (pa * 2.0).sin() * 0.22 + pb.sin() * 0.28) * 0.042 * breath;
                dry_l += base_pad * (0.9 + 0.1 * plfo.cos());
                dry_r += base_pad * (0.9 - 0.1 * plfo.cos());
                if self.get_in_flow() {
                    let shimmer: f32 = (pc.sin() * 0.55 + (pc * 1.5).sin() * 0.45)
                        * 0.036
                        * (0.7 + 0.3 * plfo.cos());
                    dry_l += shimmer * 1.1;
                    dry_r += shimmer * 0.9;
                }
                if self.get_danger() > 0.05 {
                    let pulse_gate: f32 = plfo.sin().max(0.0).powi(4);
                    let throb: f32 = (pa * 0.85).sin() * pulse_gate * self.get_danger() * 0.11;
                    dry_l += throb;
                    dry_r += throb;
                }
            }
            let mut i: usize = 0;
            while i < self.get_voices().len() {
                let mut v: Voice = self.get_voices()[i];
                if v.get_delay() > 0.0 {
                    v.set_delay((v.get_delay() - dt).max(0.0));
                    self.get_mut_voices()[i] = v;
                    i += 1;
                    continue;
                }
                v.set_age(v.get_age() + dt);
                if v.get_age() >= v.get_duration() {
                    let _: Voice = self.get_mut_voices().swap_remove(i);
                    continue;
                }
                let t: f32 = v.get_age() / v.get_duration();
                let env: f32 = (1.0 - t).powi(2);
                let mut r: u32 = v.get_rng();
                r ^= r << 13;
                r ^= r >> 17;
                r ^= r << 5;
                v.set_rng(r);
                let noise: f32 = (r as f32 / u32::MAX as f32) * 2.0 - 1.0;
                let mut kind: VoiceKind = v.get_kind();
                let s: f32 = match &mut kind {
                    VoiceKind::SubDrop => {
                        let sweep_f: f32 = v.get_freq() * (1.0 + 2.6 * (-t * 14.0).exp());
                        v.set_phase(v.get_phase() + sweep_f * dt * TAU);
                        let body: f32 = (v.get_phase().sin() * 1.45).tanh();
                        let click: f32 = (-t * 55.0).exp() * 0.35;
                        (body + click) * (1.0 - t).powf(1.35)
                    }
                    VoiceKind::FmBell {
                        mod_ratio,
                        mod_index,
                    } => {
                        let mod_f: f32 = v.get_freq() * (*mod_ratio);
                        v.set_aux_phase(v.get_aux_phase() + mod_f * dt * TAU);
                        let idx_env: f32 = (*mod_index) * (-t * 5.2).exp();
                        let fm_mod: f32 = v.get_aux_phase().sin() * idx_env;
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        let attack: f32 = (t * 45.0).min(1.0);
                        (v.get_phase() + fm_mod).sin() * attack * (-t * 3.4).exp()
                    }
                    VoiceKind::SuperSaw => {
                        v.set_phase((v.get_phase() + v.get_freq() * dt).rem_euclid(1.0));
                        v.set_aux_phase(
                            (v.get_aux_phase() + v.get_freq() * 1.011 * dt).rem_euclid(1.0),
                        );
                        let p3: f32 = (v.get_phase() * 0.989 + t * 0.3).rem_euclid(1.0);
                        let saw1: f32 = v.get_phase() * 2.0 - 1.0;
                        let saw2: f32 = v.get_aux_phase() * 2.0 - 1.0;
                        let saw3: f32 = p3 * 2.0 - 1.0;
                        let attack: f32 = (t * 18.0).min(1.0);
                        ((saw1 + saw2 + saw3) * 0.33) * attack * env
                    }
                    VoiceKind::Rumble { lp } => {
                        *lp += 0.07 * (noise - *lp);
                        let drop_f: f32 = v.get_freq() * (1.0 - t * 0.58);
                        v.set_phase(v.get_phase() + drop_f * dt * TAU);
                        ((*lp * 1.25 + v.get_phase().sin() * 0.75) * 1.3).tanh()
                            * (1.0 - t).powf(1.2)
                    }
                    VoiceKind::Coin => {
                        let step_f: f32 = if t > 0.30 {
                            v.get_freq() * 1.5
                        } else {
                            v.get_freq()
                        };
                        v.set_phase(v.get_phase() + step_f * dt * TAU);
                        (v.get_phase().sin() * 0.75 + (v.get_phase() * 3.0).sin() * 0.25) * env
                    }
                    VoiceKind::Gong => {
                        v.set_aux_phase(v.get_aux_phase() + v.get_freq() * 1.414 * dt * TAU);
                        let fm: f32 = v.get_aux_phase().sin() * 2.6 * (-t * 2.2).exp();
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        let attack: f32 = (t * 22.0).min(1.0);
                        ((v.get_phase() + fm).sin() * 0.7 + (v.get_phase() * 2.76).sin() * 0.3)
                            * attack
                            * (-t * 2.3).exp()
                    }
                    VoiceKind::Click => {
                        let drop_f: f32 = v.get_freq() * (1.0 - t * 0.45);
                        v.set_phase(v.get_phase() + drop_f * dt * TAU);
                        v.get_phase().sin() * env
                    }
                };
                v.set_kind(kind);
                self.get_mut_voices()[i] = v;
                let sample_val: f32 = s * v.get_gain();
                let pan_norm: f32 = (v.get_pan().clamp(-1.0, 1.0) + 1.0) * 0.5;
                let gain_l: f32 = (1.0 - pan_norm).sqrt();
                let gain_r: f32 = pan_norm.sqrt();
                dry_l += sample_val * gain_l;
                dry_r += sample_val * gain_r;
                i += 1;
            }
            let cl_idx: usize = self.get_comb_idx_l();
            let cr_idx: usize = self.get_comb_idx_r();
            let ap_idx: usize = self.get_allpass_idx();
            let del_l: f32 = self.get_comb_l()[cl_idx];
            let del_r: f32 = self.get_comb_r()[cr_idx];
            self.get_mut_comb_l()[cl_idx] = dry_l + del_r * 0.42;
            self.get_mut_comb_r()[cr_idx] = dry_r + del_l * 0.42;
            self.set_comb_idx_l((cl_idx + 1) % REVERB_COMB_A_LEN);
            self.set_comb_idx_r((cr_idx + 1) % REVERB_COMB_B_LEN);
            let ap_buf_l: f32 = self.get_allpass_l()[ap_idx];
            let ap_buf_r: f32 = self.get_allpass_r()[ap_idx];
            let wet_in_l: f32 = del_l * 0.24;
            let wet_in_r: f32 = del_r * 0.24;
            let wet_l: f32 = ap_buf_l - wet_in_l * 0.5;
            let wet_r: f32 = ap_buf_r - wet_in_r * 0.5;
            self.get_mut_allpass_l()[ap_idx] = wet_in_l + wet_l * 0.5;
            self.get_mut_allpass_r()[ap_idx] = wet_in_r + wet_r * 0.5;
            self.set_allpass_idx((ap_idx + 1) % REVERB_ALLPASS_LEN);
            let gain_scale: f32 = self.get_master_volume().clamp(0.0, 1.0);
            let out_l: f32 = ((dry_l + wet_l) * 1.12 * gain_scale).tanh();
            let out_r: f32 = ((dry_r + wet_r) * 1.12 * gain_scale).tanh();
            out[f_idx * 2] = (out_l * 32760.0) as i16;
            out[f_idx * 2 + 1] = (out_r * 32760.0) as i16;
        }
    }
}

/// Inherent implementation of [`SoundEngine`].
impl SoundEngine {
    /// Starts the real-time stereo audio engine or initializes a silent headless instance.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to skip OS audio device initialization in headless mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Running sound engine instance.
    pub(crate) fn create(headless: bool) -> Self {
        let mixer: Arc<Mutex<MixerState>> = Arc::new(Mutex::new(MixerState::create()));
        #[cfg(target_os = "macos")]
        let queue: Option<MacAudioQueue> = if headless {
            None
        } else {
            MacAudioQueue::start(Arc::clone(&mixer))
        };
        #[cfg(not(target_os = "macos"))]
        let _: bool = headless;
        Self {
            mixer,
            #[cfg(target_os = "macos")]
            queue,
        }
    }

    /// Triggers a procedural stereo sound effect immediately without blocking.
    ///
    /// # Arguments
    ///
    /// - `SoundEvent` - Gameplay sound event to play.
    pub(crate) fn play(&self, event: SoundEvent) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.trigger(event);
        }
    }

    /// Updates continuous adaptive soundscape telemetry (momentum, altitude danger, Flow State).
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether active gameplay screen is open.
    /// - `f32` - Normalized momentum in `[0.0, 1.0]`.
    /// - `f32` - Normalized high-altitude danger tension in `[0.0, 1.0]`.
    /// - `bool` - Whether golden Flow State is active.
    pub(crate) fn sync_ambience(
        &self,
        active_play: bool,
        intensity: f32,
        danger: f32,
        in_flow: bool,
    ) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.set_active_play(active_play);
            guard.set_intensity(intensity.clamp(0.0, 1.0));
            guard.set_danger(danger.clamp(0.0, 1.0));
            guard.set_in_flow(in_flow);
        }
    }

    /// Sets explicit master volume gain (`0.0..=1.0`) and mute flag on the live mixer.
    ///
    /// # Arguments
    ///
    /// - `f32` - Master volume gain in `[0.0, 1.0]`.
    /// - `bool` - Global mute flag.
    pub(crate) fn apply_settings(&self, volume: f32, muted: bool) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.set_master_volume(volume.clamp(0.0, 1.0));
            guard.set_muted(muted);
            if muted {
                guard.get_mut_voices().clear();
            }
        }
    }

    /// Synthesizes interleaved stereo 16-bit PCM frames for host audio callbacks or headless verification.
    ///
    /// # Arguments
    ///
    /// - `&mut [i16]` - Destination interleaved stereo PCM buffer.
    /// - `f32` - Target sample rate in hertz.
    pub(crate) fn mix_stereo_pcm(&self, out: &mut [i16], sample_rate: f32) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.mix_into(out, sample_rate);
        } else {
            out.fill(0);
        }
    }
}

#[cfg(target_os = "macos")]
/// Implements [`Drop`] for [`MacAudioQueue`].
impl Drop for MacAudioQueue {
    /// Stops and disposes the CoreAudio queue and frees its callback state.
    fn drop(&mut self) {
        unsafe {
            let _: i32 = AudioQueueStop(self.get_queue(), 1);
            let _: i32 = AudioQueueDispose(self.get_queue(), 1);
            if !self.get_user_data().is_null() {
                drop(Box::from_raw(self.get_user_data()));
            }
        }
    }
}

#[cfg(target_os = "macos")]
/// Inherent implementation of [`MacAudioQueue`].
impl MacAudioQueue {
    /// Allocates and starts a macOS CoreAudio interleaved stereo 16-bit PCM output queue.
    ///
    /// # Arguments
    ///
    /// - `Arc<Mutex<MixerState>>` - Shared mixer handle read by the audio thread.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Active CoreAudio queue handle on success.
    pub(crate) fn start(mixer: Arc<Mutex<MixerState>>) -> Option<Self> {
        let format: AudioStreamBasicDescription = AudioStreamBasicDescription {
            m_sample_rate: SAMPLE_RATE,
            m_format_id: LPCM_FORMAT_ID,
            m_format_flags: LPCM_FORMAT_FLAGS,
            m_bytes_per_packet: 4,
            m_frames_per_packet: 1,
            m_bytes_per_frame: 4,
            m_channels_per_frame: 2,
            m_bits_per_channel: 16,
            m_reserved: 0,
        };
        let user_data: *mut Arc<Mutex<MixerState>> = Box::into_raw(Box::new(mixer));
        let mut queue: *mut c_void = null_mut();
        let status: i32 = unsafe {
            AudioQueueNewOutput(
                &format,
                audio_queue_callback,
                user_data as *mut c_void,
                null_mut(),
                null_mut(),
                0,
                &mut queue,
            )
        };
        if status != 0 || queue.is_null() {
            unsafe {
                drop(Box::from_raw(user_data));
            }
            return None;
        }
        let byte_size: u32 = BUFFER_FRAMES * 4;
        for _ in 0..NUM_BUFFERS {
            let mut buf: *mut AudioQueueBuffer = null_mut();
            let alloc_st: i32 = unsafe { AudioQueueAllocateBuffer(queue, byte_size, &mut buf) };
            if alloc_st == 0 && !buf.is_null() {
                audio_queue_callback(user_data as *mut c_void, queue, buf);
            }
        }
        let start_st: i32 = unsafe { AudioQueueStart(queue, null()) };
        if start_st != 0 {
            unsafe {
                let _: i32 = AudioQueueDispose(queue, 1);
                drop(Box::from_raw(user_data));
            }
            return None;
        }
        Some(Self { queue, user_data })
    }
}
