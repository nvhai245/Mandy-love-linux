//! Reads of the game's memory that fail instead of faulting: PengVIn's guarded reads (the Windows
//! build uses ReadProcessMemory for the same).

pub fn bytes(address: usize, out: &mut [u8]) -> bool {
    if address < 0x1_0000 {
        return false;
    }
    match crate::host() {
        Some(host) => host.memory().read(address, out),
        None => false,
    }
}

pub fn u8(address: usize) -> Option<u8> {
    let mut b = [0; 1];
    bytes(address, &mut b).then(|| b[0])
}

pub fn u32(address: usize) -> Option<u32> {
    let mut b = [0; 4];
    bytes(address, &mut b).then(|| u32::from_le_bytes(b))
}

pub fn u64(address: usize) -> Option<u64> {
    let mut b = [0; 8];
    bytes(address, &mut b).then(|| u64::from_le_bytes(b))
}
