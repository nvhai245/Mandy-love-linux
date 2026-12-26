//! The Windows build's hooks (`source/src/hook.rs`, from Darner's `callhook`), on PengVIn: the same
//! thunk (saves the Win64 volatile registers, the flags and xmm0-5, calls a `win64` routine of ours
//! with the saved registers, restores, runs the replaced bytes, jumps on), placed by PengVIn.
//!
//! - The thunk's page comes from PengVIn (`alloc_near_stub`, within rel32 reach of the game).
//! - The game's code is written by PengVIn: before the game starts (`stage_patch`, while the mod
//!   is being loaded, as Darner does), or while it runs (`patch_live`).
//!
//! The game runs as a Win64 image inside a Linux process, so the routine the thunk calls is
//! `extern "win64"`; it keeps rsi, rdi and xmm6-15 as the game expects.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// The general registers as the thunk saved them, lowest address first; `ret` is the return
/// address on the stack.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Regs {
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub flags: u64,
    pub ret: u64,
}

/// Called before the hooked code, with the saved registers.
pub type Before = unsafe extern "win64" fn(*mut Regs);

/// Set while PengVIn is loading the mod, before the game runs: writes are staged then.
static PREBOOT: AtomicBool = AtomicBool::new(false);

pub fn set_preboot(on: bool) {
    PREBOOT.store(on, Relaxed);
}

/// Whether `code` (5 bytes at address `site`) is `call target`.
pub fn is_call_to(code: &[u8], site: usize, target: usize) -> bool {
    code.len() >= 5
        && code[0] == 0xE8
        && (site as i64 + 5 + i64::from(i32::from_le_bytes([code[1], code[2], code[3], code[4]]))) as usize == target
}

/// The thunk: saves, calls `before`, restores, runs `replaced`, jumps to `resume`. As the
/// Windows build's, byte for byte.
fn before_thunk(before: usize, replaced: &[u8], resume: usize) -> Vec<u8> {
    let mut c = vec![0x9C, 0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53];
    c.extend([0x48, 0x81, 0xEC, 0x88, 0, 0, 0]); // sub rsp, 0x88
    for x in 0..6u8 {
        c.extend([0xF3, 0x0F, 0x7F, 0x44 | x << 3, 0x24, 0x20 + 0x10 * x]); // movdqu [rsp+..], xmmN
    }
    c.extend([0x48, 0x8D, 0x8C, 0x24, 0x88, 0, 0, 0]); // lea rcx, [rsp+0x88]: the saved registers
    c.extend([0x48, 0xB8]);
    c.extend((before as u64).to_le_bytes()); // mov rax, before
    c.extend([0xFF, 0xD0]); // call rax
    for x in 0..6u8 {
        c.extend([0xF3, 0x0F, 0x6F, 0x44 | x << 3, 0x24, 0x20 + 0x10 * x]); // movdqu xmmN, [rsp+..]
    }
    c.extend([0x48, 0x81, 0xC4, 0x88, 0, 0, 0]); // add rsp, 0x88
    c.extend([0x41, 0x5B, 0x41, 0x5A, 0x41, 0x59, 0x41, 0x58, 0x5A, 0x59, 0x58, 0x9D]);
    c.extend(replaced);
    c.extend([0xFF, 0x25, 0, 0, 0, 0]); // jmp [rip]
    c.extend((resume as u64).to_le_bytes());
    c
}

/// Our code on a read-execute page PengVIn gives within rel32 reach of the game.
fn place(code: &[u8]) -> Result<usize, String> {
    let host = crate::host().ok_or("PengVIn's host is not there")?;
    // SAFETY: `code` is a whole thunk of ours.
    unsafe { host.hooks().alloc_near_stub(code) }.ok_or_else(|| "PengVIn gave no page near the game for a thunk".to_string())
}

fn rel32(from_end: usize, to: usize) -> Result<[u8; 4], String> {
    i32::try_from(to as i64 - from_end as i64).map(i32::to_le_bytes).map_err(|_| "thunk out of rel32 reach".to_string())
}

/// A change to the game's code: `new` over `expected` at `at`.
pub struct Patch {
    pub at: usize,
    pub expected: Vec<u8>,
    pub new: Vec<u8>,
    pub what: &'static str,
}

/// The patch that redirects the `call target` at `site` to a thunk running `before`. With
/// `skippable`, `before` may leave the call out: it sets `Regs::rax` to 0 for the call to be made,
/// or to the value the caller is to see in its place.
pub fn redirect_call(site: usize, target: usize, before: Before, skippable: bool, what: &'static str) -> Result<Patch, String> {
    let mut found = [0u8; 5];
    if !crate::mem::bytes(site, &mut found) || !is_call_to(&found, site, target) {
        return Err(format!("{what}: bytes at {site:#x} are {found:02x?}, not a call to {target:#x}"));
    }
    let mut code = before_thunk(before as usize, &[], target);
    if skippable {
        let at = code.len() - 14;
        code.splice(at..at, [0x48, 0x85, 0xC0, 0x74, 0x01, 0xC3]); // test rax, rax; jz +1; ret
    }
    let thunk = place(&code)?;
    let mut call = vec![0xE8];
    call.extend(rel32(site + 5, thunk)?);
    Ok(Patch { at: site, expected: found.to_vec(), new: call, what })
}

/// The patch that turns the entry `entry`, whose first bytes must be `prologue` (whole,
/// position-independent instructions, at least 5 bytes), into a jump to a thunk running `before`.
pub fn hook_entry(entry: usize, prologue: &[u8], before: Before, what: &'static str) -> Result<Patch, String> {
    let mut found = vec![0u8; prologue.len()];
    if !crate::mem::bytes(entry, &mut found) || found != prologue {
        return Err(format!("{what}: bytes at {entry:#x} are {found:02x?}, expected {prologue:02x?}"));
    }
    let thunk = place(&before_thunk(before as usize, prologue, entry + prologue.len()))?;
    let mut jump = vec![0xE9];
    jump.extend(rel32(entry + 5, thunk)?);
    jump.resize(prologue.len(), 0x90);
    Ok(Patch { at: entry, expected: prologue.to_vec(), new: jump, what })
}

/// Writes every patch through PengVIn: staged before the game starts, live once it runs. Every
/// patch's bytes are checked first, so a game whose code differs gets none of them.
pub fn write_live(patches: &[Patch]) -> Result<(), String> {
    let host = crate::host().ok_or("PengVIn's host is not there")?;
    for p in patches {
        let mut here = vec![0u8; p.expected.len()];
        if !crate::mem::bytes(p.at, &mut here) || here != p.expected {
            return Err(format!("{}: the bytes at {:#x} changed before they were written", p.what, p.at));
        }
    }
    let preboot = PREBOOT.load(Relaxed);
    for (i, p) in patches.iter().enumerate() {
        // SAFETY: the game's code at a place checked above; the new bytes are whole instructions.
        let ok = unsafe {
            if preboot {
                host.hooks().stage_patch(p.at, &p.expected, &p.new)
            } else {
                host.memory_ext().patch_live(p.at, Some(&p.expected), &p.new)
            }
        };
        if !ok {
            let how = if preboot { "stage_patch" } else { "patch_live" };
            let done = if i == 0 { String::new() } else { format!(" ({i} written before it)") };
            return Err(format!(
                "{}: PengVIn's {how} refused {:#x} (another mod may hook the same place; see PengVIn's log){done}",
                p.what, p.at
            ));
        }
    }
    Ok(())
}
