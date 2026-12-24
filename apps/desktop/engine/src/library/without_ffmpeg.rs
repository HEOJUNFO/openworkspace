//! WebRTC's own decoder for H.264 is FFmpeg's, which is under the LGPL and linked into the library that is fetched.
//! Such code may not be part of a program here (decision 0019). FFmpeg is called by that decoder alone, by the
//! functions below. Because the program has its own of these names, the linker takes none of FFmpeg from the library.
//!
//! They say that there is no decoder for H.264. The library asks once, hears it, and offers what is left: H.264 where
//! the system decodes it, as a Mac does, and VP8, VP9 and AV1 everywhere. The encoder is `without_openh264`.

use std::ffi::c_void;

/// The decoder fills in a description of what it wants before it asks whether there is such a decoder. The
/// description is about a kilobyte long, and nothing ever reads it.
type Description = [u64; 8192];

#[unsafe(no_mangle)]
extern "C" fn avcodec_alloc_context3(_: *const c_void) -> *mut Description {
    Box::into_raw(Box::new([0; _]))
}

/// # Safety
/// `kept` leads to what `avcodec_alloc_context3` gave, or to nothing.
#[unsafe(no_mangle)]
unsafe extern "C" fn avcodec_free_context(kept: *mut *mut Description) {
    // SAFETY: by the above, and what is given back is forgotten where it was kept.
    unsafe {
        let given = kept.replace(std::ptr::null_mut());
        if !given.is_null() {
            drop(Box::from_raw(given));
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn avcodec_find_decoder(_: i32) -> *const c_void {
    std::ptr::null()
}

/// What is only called of a decoder that was found.
macro_rules! never_called {
    ($($name:ident)*) => {$(
        #[unsafe(no_mangle)]
        extern "C" fn $name() -> *mut c_void {
            std::ptr::null_mut()
        }
    )*};
}
never_called! {
    av_buffer_create av_buffer_get_opaque av_frame_alloc av_frame_free av_frame_unref av_image_check_size
    av_packet_alloc av_packet_free avcodec_align_dimensions avcodec_open2 avcodec_receive_frame avcodec_send_packet
}

#[cfg(test)]
mod tests {
    use crate::library::Library;

    #[test]
    fn nothing_of_ffmpeg_is_in_the_program() {
        // The library has to be in the program for this to say anything.
        drop(Library::new(false));
        let program = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let has = |name: &str| program.windows(name.len()).any(|at| at == name.as_bytes());
        assert!(has("PeerConnectionFactory"));
        for part in ["codec/", "util/"] {
            // Put together here, so that this test does not find itself.
            assert!(!has(&format!("libav{part}")));
        }
    }
}
