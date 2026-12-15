//! The audio mixer's lock leak (ported from larp 18229595, GPL-3.0).
//!
//! `aud_mix_output_streams_q(manager, params)` (title+0x526_7720) takes the
//! stream manager's lock and, when the manager has no output stream
//! (`manager+0x52C` is 0), returns at once without giving it back (the `je`
//! at title+0x526_7747). The manager has no stream when the title's setup of
//! the default playback device failed (endpoint enumeration,
//! `ISpatialAudioClient` and its render stream). The job worker that ran the
//! engine update keeps the lock, the audio thread waits for it forever,
//! nothing empties the effect command buffers the game thread fills each
//! tick, and the title breaks in its command buffer write (title+0x4DC_BC9D)
//! once one is full, 15-25 s in (issue #55).
//!
//! The early return is pointed at the function's own unlocking exit
//! (title+0x526_7C7F), whose frame and epilogue are the same but for the
//! unlock: the title then runs on without sound. `VICTORY_AUDIO_MIX_UNLOCK=0`
//! leaves the code as it is.

use victory_loader::PreparedImage;

/// One build's sites.
struct Sites {
    blake3: &'static str,
    /// The early return's `je rel32` and its bytes.
    rva: u32,
    bytes: [u8; 6],
    /// The unlocking exit: `mov rcx, rdi; add rsp, 468h; pop rbx, rbp,
    /// rdi, rsi, r12-r15; vzeroupper; jmp <unlock>`.
    tail: u32,
    tail_bytes: [u8; 30],
}

const SITES: &[Sites] = &[Sites {
    blake3: "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
    rva: 0x526_7747,
    bytes: [0x0F, 0x84, 0xAE, 0x05, 0x00, 0x00],
    tail: 0x526_7C7F,
    tail_bytes: [
        0x48, 0x89, 0xF9, 0x48, 0x81, 0xC4, 0x68, 0x04, 0x00, 0x00, 0x5B, 0x5D, 0x5F, 0x5E, 0x41, 0x5C, 0x41, 0x5D, 0x41,
        0x5E, 0x41, 0x5F, 0xC5, 0xF8, 0x77, 0xE9, 0x13, 0x5E, 0xB3, 0xFF,
    ],
}];

impl Sites {
    /// The `je rel32` that goes to the unlocking exit instead.
    fn patched(&self) -> Option<[u8; 6]> {
        let rel = i32::try_from(self.tail as i64 - (self.rva as i64 + 6)).ok()?;
        let mut code = [0x0F, 0x84, 0, 0, 0, 0];
        code[2..].copy_from_slice(&rel.to_le_bytes());
        Some(code)
    }
}

fn bytes_at<'a>(image: &'a mut PreparedImage, rva: u32, len: usize) -> Option<&'a mut [u8]> {
    let off = image.info.rva_to_file_offset(rva)? as usize;
    image.bytes.get_mut(off..off + len)
}

/// Patches the early return for a known build whose bytes match; says why
/// when it does not.
pub fn apply(image: &mut PreparedImage, blake3_hex: &str) {
    if std::env::var_os("VICTORY_AUDIO_MIX_UNLOCK").is_some_and(|v| v == "0") {
        println!("audio mix      lock leak left as is (VICTORY_AUDIO_MIX_UNLOCK=0)");
        return;
    }
    let Some(s) = SITES.iter().find(|s| s.blake3.eq_ignore_ascii_case(blake3_hex)) else {
        println!("audio mix      no sites for this build: without a playback device the title's audio stalls");
        return;
    };
    let Some(new) = s.patched() else { return };
    match bytes_at(image, s.tail, s.tail_bytes.len()) {
        Some(tail) if tail == s.tail_bytes => {}
        found => {
            println!("audio mix      not patched: unlocking exit at {:#x} is {found:02x?}", s.tail);
            return;
        }
    }
    match bytes_at(image, s.rva, 6) {
        Some(code) if code == s.bytes => {
            code.copy_from_slice(&new);
            println!("audio mix      early return at {:#x} gives the stream lock back (larp 18229595)", s.rva);
        }
        found => println!("audio mix      not patched: {:#x} is {found:02x?}", s.rva),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_early_return_goes_to_the_unlocking_exit() {
        for s in SITES {
            let next = s.rva as i64 + 6;
            let old = i32::from_le_bytes(s.bytes[2..].try_into().unwrap()) as i64;
            assert!(next + old > s.tail as i64, "the plain epilogue follows the unlocking exit");
            let new = s.patched().unwrap();
            let rel = i32::from_le_bytes(new[2..].try_into().unwrap()) as i64;
            assert_eq!(next + rel, s.tail as i64);
        }
        assert_eq!(SITES[0].patched(), Some([0x0F, 0x84, 0x32, 0x05, 0x00, 0x00]));
    }
}
