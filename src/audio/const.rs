pub(crate) const MIXER_INIT_SEED: u32 = 0x51A7_90F3;
pub(crate) const MIXER_SEED_STEP: u32 = 0x9E37_79B9;
pub(crate) const MIXER_VOICE_LIMIT: usize = 56;
pub(crate) const REVERB_COMB_A_LEN: usize = 1559;
pub(crate) const REVERB_COMB_B_LEN: usize = 2053;
pub(crate) const REVERB_ALLPASS_LEN: usize = 557;
pub(crate) const CRIT_HARMONICS: [f32; 4] = [1.0, 1.25, 1.5, 2.0];
pub(crate) const CASHOUT_CHORD: [f32; 4] = [523.25, 659.25, 783.99, 1046.50];
pub(crate) const ASCEND_CHORD: [f32; 6] = [130.81, 196.00, 261.63, 392.00, 523.25, 783.99];
pub(crate) const PENTATONIC_SCALE: [f32; 12] = [
    220.00, 261.63, 293.66, 329.63, 392.00, 440.00, 523.25, 587.33, 659.25, 783.99, 880.00, 1046.50,
];
#[cfg(target_os = "macos")]
pub(crate) const SAMPLE_RATE: f64 = 44_100.0;
#[cfg(target_os = "macos")]
pub(crate) const NUM_BUFFERS: usize = 3;
#[cfg(target_os = "macos")]
pub(crate) const BUFFER_FRAMES: u32 = 1024;
#[cfg(target_os = "macos")]
pub(crate) const LPCM_FORMAT_ID: u32 = 0x6C70_636D;
#[cfg(target_os = "macos")]
pub(crate) const LPCM_FORMAT_FLAGS: u32 = 12;
