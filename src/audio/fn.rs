use super::*;

#[cfg(target_os = "macos")]
#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    /// Allocates a new CoreAudio output queue.
    ///
    /// # Arguments
    ///
    /// - `*const AudioStreamBasicDescription` - Stream format descriptor.
    /// - `AudioQueueOutputCallback` - Buffer refill callback.
    /// - `*mut c_void` - User data pointer.
    /// - `*mut c_void` - Optional run loop pointer.
    /// - `*mut c_void` - Optional run loop mode pointer.
    /// - `u32` - Creation flags.
    /// - `*mut *mut c_void` - Output queue handle pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueNewOutput(
        in_format: *const AudioStreamBasicDescription,
        in_callback_proc: AudioQueueOutputCallback,
        in_user_data: *mut c_void,
        in_callback_run_loop: *mut c_void,
        in_callback_run_loop_mode: *mut c_void,
        in_flags: u32,
        out_aq: *mut *mut c_void,
    ) -> i32;

    /// Allocates an AudioQueue PCM buffer.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - AudioQueue handle.
    /// - `u32` - Requested buffer byte capacity.
    /// - `*mut *mut AudioQueueBuffer` - Output buffer pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueAllocateBuffer(
        in_aq: *mut c_void,
        in_buffer_byte_size: u32,
        out_buffer: *mut *mut AudioQueueBuffer,
    ) -> i32;

    /// Enqueues a filled PCM buffer for playback.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - AudioQueue handle.
    /// - `*mut AudioQueueBuffer` - Filled buffer pointer.
    /// - `u32` - Packet descriptor count.
    /// - `*const c_void` - Optional packet descriptors pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueEnqueueBuffer(
        in_aq: *mut c_void,
        in_buffer: *mut AudioQueueBuffer,
        in_num_packet_descs: u32,
        in_packet_descs: *const c_void,
    ) -> i32;

    /// Starts CoreAudio queue playback.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - AudioQueue handle.
    /// - `*const c_void` - Optional start timestamp pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueStart(in_aq: *mut c_void, in_start_time: *const c_void) -> i32;

    /// Stops CoreAudio queue playback.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - AudioQueue handle.
    /// - `u8` - Non-zero for immediate stop.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueStop(in_aq: *mut c_void, in_immediate: u8) -> i32;

    /// Disposes a CoreAudio output queue.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - AudioQueue handle.
    /// - `u8` - Non-zero for immediate disposal.
    ///
    /// # Returns
    ///
    /// - `i32` - OSStatus result code.
    pub(crate) fn AudioQueueDispose(in_aq: *mut c_void, in_immediate: u8) -> i32;
}

/// CoreAudio callback that mixes active voices into the next PCM output buffer.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to the boxed `Arc<Mutex<MixerState>>`.
/// - `*mut c_void` - Active CoreAudio AudioQueue handle.
/// - `*mut AudioQueueBuffer` - Output buffer to fill and re-enqueue.
#[cfg(target_os = "macos")]
pub(crate) extern "C" fn audio_queue_callback(
    in_user_data: *mut c_void,
    in_aq: *mut c_void,
    in_buffer: *mut AudioQueueBuffer,
) {
    if in_user_data.is_null() || in_buffer.is_null() {
        return;
    }
    unsafe {
        let mixer: &Arc<Mutex<MixerState>> = &*(in_user_data as *const Arc<Mutex<MixerState>>);
        let buf: &mut AudioQueueBuffer = &mut *in_buffer;
        let sample_count: usize = (buf.m_audio_data_bytes_capacity / 2) as usize;
        let samples: &mut [i16] = from_raw_parts_mut(buf.m_audio_data as *mut i16, sample_count);
        if let Ok(mut guard) = mixer.lock() {
            guard.mix_into(samples, SAMPLE_RATE as f32);
        } else {
            samples.fill(0);
        }
        buf.m_audio_data_byte_size = (sample_count * 2) as u32;
        let _: i32 = AudioQueueEnqueueBuffer(in_aq, in_buffer, 0, null());
    }
}
