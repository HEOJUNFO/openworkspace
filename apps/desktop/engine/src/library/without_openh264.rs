//! The library brings OpenH264, an encoder for H.264 that it was built from source with. For such a build nobody has
//! paid the fees of the format's patents, which is only so for the one its maker hands out itself. It may not be part
//! of the program, so H.264 is there only where the system has it, as on a Mac.
//!
//! The library calls it by the two functions below alone. Because the program has its own of these names, the linker
//! takes nothing of OpenH264 from the library. They say that no encoder can be made. Nobody asks either: `Library`
//! names H.264 among the formats this computer is `without`.

use std::ffi::c_void;

/// # Safety
/// `made` leads to where an encoder would be kept, or to nothing.
#[unsafe(no_mangle)]
unsafe extern "C" fn WelsCreateSVCEncoder(made: *mut *mut c_void) -> i32 {
    // SAFETY: by the above.
    unsafe {
        if !made.is_null() {
            made.write(std::ptr::null_mut());
        }
    }
    1
}

#[unsafe(no_mangle)]
extern "C" fn WelsDestroySVCEncoder(_: *mut c_void) {}

#[cfg(test)]
mod tests {
    use crate::library::Library;

    #[test]
    fn nothing_of_openh264_is_in_the_program() {
        // The library has to be in the program for this to say anything.
        drop(Library::new(false));
        let program = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let has = |name: &str| program.windows(name.len()).any(|at| at == name.as_bytes());
        assert!(has("PeerConnectionFactory"));
        // Backwards, so that this test does not find itself.
        let encoder: String = "redocnECVS462HsleWC".chars().rev().collect();
        assert!(!has(&encoder));
    }
}
