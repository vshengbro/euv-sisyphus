use super::*;

/// CoreAudio output buffer callback signature.
#[cfg(target_os = "macos")]
pub(crate) type AudioQueueOutputCallback =
    extern "C" fn(*mut c_void, *mut c_void, *mut AudioQueueBuffer);
