use super::*;

/// Active polyphonic stereo synthesizer voice with optional pre-delay for arpeggios.
#[derive(Clone, Copy, CustomDebug, Data)]
pub(crate) struct Voice {
    /// Synthesizer voice algorithm and internal state.
    #[get(type(copy))]
    pub(crate) kind: VoiceKind,
    /// Remaining pre-delay before voice playback starts in seconds.
    #[get(type(copy))]
    pub(crate) delay: f32,
    /// Primary oscillator phase in radians.
    #[get(type(copy))]
    pub(crate) phase: f32,
    /// Secondary modulator or detuned oscillator phase in radians.
    #[get(type(copy))]
    pub(crate) aux_phase: f32,
    /// Elapsed active voice lifetime in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total active voice duration in seconds.
    #[get(type(copy))]
    pub(crate) duration: f32,
    /// Fundamental frequency in hertz.
    #[get(type(copy))]
    pub(crate) freq: f32,
    /// Linear output amplitude gain.
    #[get(type(copy))]
    pub(crate) gain: f32,
    /// Stereo pan position in `[-1.0, 1.0]` (`-1.0` left, `+1.0` right).
    #[get(type(copy))]
    pub(crate) pan: f32,
    /// Per-voice LFSR noise state.
    #[get(type(copy))]
    pub(crate) rng: u32,
}

/// Thread-safe procedural stereo synthesizer, ambient soundscape, and Schroeder reverb state.
#[derive(CustomDebug, Data)]
pub(crate) struct MixerState {
    /// Active polyphonic voices.
    pub(crate) voices: Vec<Voice>,
    /// Global mute flag.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Master output volume gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) master_volume: f32,
    /// Shared LFSR seed for pitch and stereo variation.
    #[get(type(copy))]
    pub(crate) seed: u32,
    /// Whether gameplay is actively running (enables dynamic ambient soundscape).
    #[get(type(copy))]
    pub(crate) active_play: bool,
    /// Smoothed ambient intensity driven by momentum (`[0.0, 1.0]`).
    #[get(type(copy))]
    pub(crate) intensity: f32,
    /// Smoothed danger tension driven by climb altitude above 50% (`[0.0, 1.0]`).
    #[get(type(copy))]
    pub(crate) danger: f32,
    /// Whether golden Flow State harmonic choir pad is active.
    #[get(type(copy))]
    pub(crate) in_flow: bool,
    /// Continuous ambient sub-drone phase A.
    #[get(type(copy))]
    pub(crate) drone_phase_a: f32,
    /// Continuous ambient fifth-pad phase B.
    #[get(type(copy))]
    pub(crate) drone_phase_b: f32,
    /// Continuous Flow State celestial shimmer phase C.
    #[get(type(copy))]
    pub(crate) flow_phase_c: f32,
    /// Continuous LFO phase for binaural breathing modulation and danger heartbeat.
    #[get(type(copy))]
    pub(crate) lfo_phase: f32,
    /// Left-channel Schroeder comb filter delay line.
    pub(crate) comb_l: Vec<f32>,
    /// Right-channel Schroeder comb filter delay line.
    pub(crate) comb_r: Vec<f32>,
    /// Comb filter L write cursor.
    #[get(type(copy))]
    pub(crate) comb_idx_l: usize,
    /// Comb filter R write cursor.
    #[get(type(copy))]
    pub(crate) comb_idx_r: usize,
    /// Stereo diffusion all-pass delay line L.
    pub(crate) allpass_l: Vec<f32>,
    /// Stereo diffusion all-pass delay line R.
    pub(crate) allpass_r: Vec<f32>,
    /// All-pass write cursor.
    #[get(type(copy))]
    pub(crate) allpass_idx: usize,
}

/// Real-time procedural stereo sound engine backed by macOS AudioToolbox.
#[derive(CustomDebug, Getter)]
pub(crate) struct SoundEngine {
    /// Shared thread-safe mixer state.
    pub(crate) mixer: Arc<Mutex<MixerState>>,
    /// Active macOS AudioQueue handle when not headless.
    #[cfg(target_os = "macos")]
    #[get(skip)]
    pub(crate) queue: Option<MacAudioQueue>,
}

/// Owned macOS CoreAudio AudioQueue handle with RAII cleanup.
#[cfg(target_os = "macos")]
#[derive(CustomDebug, Data)]
pub(crate) struct MacAudioQueue {
    /// Opaque CoreAudio AudioQueue pointer.
    #[get(type(copy))]
    pub(crate) queue: *mut c_void,
    /// Heap-boxed shared mixer pointer owned by the callback.
    #[get(type(copy))]
    pub(crate) user_data: *mut Arc<Mutex<MixerState>>,
}

/// CoreAudio linear PCM stream format descriptor.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct AudioStreamBasicDescription {
    /// Sample rate in frames per second.
    pub(crate) m_sample_rate: f64,
    /// FourCC format identifier.
    pub(crate) m_format_id: u32,
    /// Linear PCM format flags.
    pub(crate) m_format_flags: u32,
    /// Bytes per packet.
    pub(crate) m_bytes_per_packet: u32,
    /// Frames per packet.
    pub(crate) m_frames_per_packet: u32,
    /// Bytes per frame.
    pub(crate) m_bytes_per_frame: u32,
    /// Audio channel count per frame.
    pub(crate) m_channels_per_frame: u32,
    /// Bits per channel.
    pub(crate) m_bits_per_channel: u32,
    /// Reserved alignment padding.
    pub(crate) m_reserved: u32,
}

/// CoreAudio AudioQueue output buffer layout.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct AudioQueueBuffer {
    /// Buffer byte capacity.
    pub(crate) m_audio_data_bytes_capacity: u32,
    /// Pointer to PCM sample memory.
    pub(crate) m_audio_data: *mut c_void,
    /// Populated byte size for playback.
    pub(crate) m_audio_data_byte_size: u32,
    /// Optional user context pointer.
    pub(crate) m_user_data: *mut c_void,
    /// Packet description capacity.
    pub(crate) m_packet_description_capacity: u32,
    /// Packet description array pointer.
    pub(crate) m_packet_descriptions: *mut c_void,
    /// Active packet description count.
    pub(crate) m_packet_description_count: u32,
}
