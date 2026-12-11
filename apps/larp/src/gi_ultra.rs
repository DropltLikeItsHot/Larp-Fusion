//! Global illumination ultra (the title's quality 3), made usable: its row of the ray-tracing
//! quality table, as shipped on both consoles, has three empty ranges.
//!
//! Ported from Nerr 5.2 (GPL-3.0-or-later, after sov87's larp-rt-ultra).
//!
//! The table (title+0x6B4D760, `.data`) holds four rows of 0x100 bytes by the global illumination
//! quality, low to ultra. At +0x80, +0x90 and +0xA0 of a row are three ranges (f32 x 4 each: start,
//! end, then two more) that `sr_init_reset` copies into the reflections' live globals at every frame
//! reset; the reflections' constants take 1 / (end - start) of each. The ultra row has [1, 1, 1, 1]
//! in all three, so at ultra those constants are a division by zero. This guards the ultra row with
//! medium's finite ranges `[0.75, 1.0, 0.75, 0.75]` once before the title runs.
//!
//! Every byte of the four rows' ranges is compared first; on any difference (another build)
//! nothing is written. `LARP_GI_ULTRA_FIX=0` writes nothing.

const TABLE: usize = 0x6B4_D760;
const ROW: usize = 0x100;
const ULTRA: usize = 3;
const RANGES: [usize; 3] = [0x80, 0x90, 0xA0];

const SHIPPED: [[f32; 4]; 4] = [
    [0.5, 1.0, 0.5, 0.5],
    [0.75, 1.0, 0.75, 0.75],
    [0.0, 0.25, 0.0, 0.0],
    [1.0, 1.0, 1.0, 1.0],
];

const GUARDED: [f32; 4] = [0.75, 1.0, 0.75, 0.75];

/// Guards the ultra row of the image mapped at `base` (`size` bytes).
///
/// # Safety
/// The image is mapped at `base` for `size` bytes, its `.data` writable, and no title thread runs.
pub unsafe fn install(base: usize, size: usize) {
    if std::env::var("LARP_GI_ULTRA_FIX").is_ok_and(|v| matches!(v.trim(), "0" | "off")) {
        tracing::info!("gi ultra: LARP_GI_ULTRA_FIX=0, the ultra row is left as shipped");
        return;
    }
    if TABLE + 4 * ROW > size {
        tracing::info!("gi ultra: the image is too small for this build's table; nothing written");
        return;
    }
    let at = |row: usize, range: usize| base + TABLE + row * ROW + range;
    let read = |addr: usize| -> [f32; 4] { unsafe { (addr as *const [f32; 4]).read_unaligned() } };
    for (row, shipped) in SHIPPED.iter().enumerate() {
        for range in RANGES {
            let found = read(at(row, range));
            if found.map(f32::to_bits) != shipped.map(f32::to_bits) {
                tracing::warn!(
                    "gi ultra: row {row} +{range:#x} is {found:?}, not this build's {shipped:?}; the ultra row is left as it is"
                );
                return;
            }
        }
    }
    for range in RANGES {
        unsafe { (at(ULTRA, range) as *mut [f32; 4]).write_unaligned(GUARDED) };
    }
    tracing::info!(
        "gi ultra: the ultra row's three reflection ranges were [1, 1, 1, 1] (a division by zero); now medium's {GUARDED:?}"
    );
}
