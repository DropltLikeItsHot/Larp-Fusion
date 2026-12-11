//! Optional removal of the title's vignette while aiming or moving quickly (`LARP_NO_AIM_VIGNETTE=1`).
//! Ported from Nerr 5.2 (GPL-3.0-or-later).

const AIM: (usize, &[u8]) = (0x49_6aaf, &[0x80, 0x3d, 0xf6, 0x0f, 0x70, 0x07, 0x01, 0x75, 0x27]);
const FAST: (usize, &[u8]) = (0x49_6b47, &[0xa8, 0x40, 0x0f, 0x94, 0xc1, 0x08, 0xd9, 0xf6, 0xc1, 0x01, 0x75, 0x43]);

fn matches(base: usize, size: usize, at: usize, bytes: &[u8]) -> bool {
    if at.checked_add(bytes.len()).is_none_or(|end| end > size) {
        return false;
    }
    unsafe { std::slice::from_raw_parts((base + at) as *const u8, bytes.len()) == bytes }
}

/// Applies the requested patch before the title's first thread starts.
pub fn install(base: usize, size: usize) {
    if std::env::var_os("LARP_NO_AIM_VIGNETTE").is_some_and(|value| value == "1") {
        tracing::info!("title patch: {}", aim_vignette(base, size));
    }
}

fn aim_vignette(base: usize, size: usize) -> String {
    if !matches(base, size, AIM.0, AIM.1) || !matches(base, size, FAST.0, FAST.1) {
        return "LARP_NO_AIM_VIGNETTE left out: the title's bytes are not the expected game build".into();
    }
    for (index, (at, bytes)) in [AIM, FAST].into_iter().enumerate() {
        let jne = base + at + bytes.len() - 2;
        if let Err(error) = unsafe { larp_loader::patch(jne, &[0x75], &[0xeb]) } {
            if index != 0 {
                let first = base + AIM.0 + AIM.1.len() - 2;
                if let Err(rollback) = unsafe { larp_loader::patch(first, &[0xeb], &[0x75]) } {
                    return format!("LARP_NO_AIM_VIGNETTE: patch failed: {error}; rollback failed: {rollback}");
                }
            }
            return format!("LARP_NO_AIM_VIGNETTE: title+{:#x} not patched: {error}", jne - base);
        }
    }
    "no vignette when aiming or moving fast (LARP_NO_AIM_VIGNETTE=1)".into()
}
