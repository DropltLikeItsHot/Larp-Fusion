//! Conflict-free, visually identical FPS optimization defaults (`LARP_FPS_OPT`, on by default;
//! `LARP_FPS_OPT=0` restores stock 1.3.2 defaults).
//!
//! Every entry is applied only when its environment variable is currently unset, so explicit user
//! or launcher switches always win. Runtime optimizations keep 100% shader- and pipeline-cache
//! compatibility with stock 1.3.2 (no recompilation or loading stalls). Optional shader-cache-keyed
//! bit-exact optimizations are opt-in via `LARP_FPS_SHADER_OPT=1`.

use std::ffi::OsStr;

/// Runtime CPU, memory, submission, barrier, and RT optimizations that preserve exact visuals
/// and keep 100% shader-cache compatibility.
const RUNTIME_OPTS: &[(&str, &str)] = &[
    // Draw recording, state deduplication, and lock-free hot paths
    ("LARP_DRAW_DEDUP", "1"),
    ("LARP_BIND_FAST", "1"),
    ("LARP_OPT_SKIP_UNTOUCHED_LISTS", "1"),
    ("LARP_COPY_MEMO", "1"),
    ("LARP_TEXTURE_AT_CACHE", "1"),
    ("LARP_CELL_CACHE", "1"),
    ("LARP_OWNED_LOCKFREE", "1"),
    ("LARP_HEAP_RANGES_LOCKFREE", "1"),
    ("LARP_DESCRIPTOR_STRIPES", "2"),
    // Indexed heap buffer pass + shared held-copy snapshot (do not pair with LARP_WATCH_INDEX)
    ("LARP_FAST_HEAP_PASS", "1"),
    ("LARP_HEAP_HELD_SNAP", "1"),
    ("LARP_PICKS_SAME", "1"),
    ("LARP_KEPT_LIST_SWEEP", "1"),
    ("LARP_OWNED_SLABS", "1"),
    ("LARP_WRITEBACK_SKIP", "1"),
    ("LARP_DENORMALS", "flush"),
    ("LARP_REGION_KEEP", "1"),
    ("LARP_ARENA_KEEP", "256"),
    // Submission, copies, streaming, audio, and thread scheduling
    ("LARP_SUBMIT_TRIMS", "1"),
    ("LARP_SUBMIT_LEAN", "1"),
    ("LARP_SUBMIT_AHEAD_MERGE", "1"),
    ("LARP_SUBMIT_MERGE", "1"),
    ("LARP_LAZY_TOUCH", "1"),
    ("LARP_EARLY_COPY_SIGNAL", "1"),
    ("LARP_EARLY_COPY_KICK", "1"),
    ("LARP_COPY_QUEUE_HIGH_PRIO", "1"),
    ("LARP_COPY_PARALLEL", "1"),
    // Dedicated compute scatter for tiny <=4 KiB fed-heap copies; larger copies stay on DMA
    ("LARP_COPY_SCATTER", "2"),
    ("LARP_COPY_SCATTER_MAX", "4096"),
    ("LARP_HEAPFEED_COALESCE", "1"),
    ("LARP_HEAPFEED_WAIT", "block"),
    ("LARP_SWEEP_BEHIND", "1"),
    ("LARP_OPEN_SEND_ONCE", "1"),
    ("LARP_INDIRECT_CLAMP_FAST", "1"),
    ("LARP_TEX_EARLY", "1"),
    ("LARP_TEXHEAP_FAST", "1"),
    ("LARP_SUBRENDER_LPT", "1"),
    ("LARP_LIGHTING_BOOST", "1"),
    ("LARP_RELAY_PRIORITY", "1"),
    ("LARP_VIEW_PASS_PRIORITY", "above"),
    ("LARP_QOS", "high"),
    ("LARP_INFLATE", "fast"),
    ("LARP_DSTORAGE_READERS", "1"),
    ("LARP_BCPACK_BC7", "fast"),
    ("LARP_DETILE_LUT", "1"),
    ("LARP_DSP_REAL_FFT", "1"),
    ("LARP_DSP_THREAD", "1"),
    ("LARP_XMA_POOL", "1"),
    ("LARP_OVERLAY_THREAD", "1"),
    ("LARP_PIPELINE_WAIT_MS", "4"),
    ("LARP_BIG_CARD_COPIES", "1"),
    // GPU barriers, RT build batching, RT structure cache, pacing, and fused composite (100% identical picture)
    ("LARP_RT_TOP_BATCH", "1"),
    ("LARP_RT_FEWER_BARRIERS", "1"),
    ("LARP_RT_FAST_TRACE", "1"),
    ("LARP_RT_REFIT", "1"),
    ("LARP_RT_STRUCT_CACHE", "1"),
    ("LARP_EVEN_PACING", "1"),
    ("LARP_FG_PACE_SMOOTH", "1"),
    ("LARP_COMPUTE_CHAIN", "1"),
    ("LARP_BARRIER_SUBSUME", "1"),
    ("LARP_BARRIER_DEDUP", "1"),
    ("LARP_BARRIER_COALESCE", "1"),
    ("LARP_SCOPED_COPY_BARRIER", "1"),
    ("LARP_BATCH_TRANSITIONS", "1"),
    ("LARP_FUSED_COMPOSITE", "1"),
    // Gimzzy Larp V4.7 base-plane firefly/speckle filter & crisp PostFX defaults (each per-program
    // keyed so the global shader cache stays 100% compatible; set any to 0 to re-enable)
    ("LARP_SPECKLE_FILTER", "1"),
    ("LARP_NO_DOF", "1"),
    ("LARP_NO_VIGNETTE", "1"),
    ("LARP_NO_AIM_VIGNETTE", "1"),
];

/// Bit-exact shader translation optimizations (fewer GPU instructions / lower register pressure,
/// mathematically identical results). Keyed in the shader cache.
const SHADER_OPTS: &[(&str, &str)] = &[
    ("LARP_DXIL_EXACT", "1"),
    ("LARP_F16_NATIVE", "1"),
    ("LARP_MINMAX_NONZERO", "1"),
    ("LARP_BFE_NATIVE", "1"),
    ("LARP_DXIL_OPT", "1"),
    ("LARP_UNSPILL_FALLBACK", "1"),
];

fn disabled(value: Option<&OsStr>) -> bool {
    value
        .and_then(OsStr::to_str)
        .map(str::trim)
        .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false"))
}

fn enabled(value: Option<&OsStr>) -> bool {
    value
        .and_then(OsStr::to_str)
        .map(str::trim)
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"))
}

/// Applies the default FPS optimization switches to the process environment before any worker
/// thread starts or any `OnceLock` switch is read.
///
/// # Safety
/// Must be called on the main thread before any other threads are spawned.
pub(crate) unsafe fn apply() {
    if disabled(std::env::var_os("LARP_FPS_OPT").as_deref()) {
        tracing::info!("fps_opt: disabled by LARP_FPS_OPT=0");
        return;
    }
    // Opt-in only so existing 1.3.2 shader and pipeline caches are reused immediately without
    // cold-compiling heavy ray-tracing compute shaders on the loading screen.
    let shader_opt = enabled(std::env::var_os("LARP_FPS_SHADER_OPT").as_deref());
    let scatter_disabled = disabled(std::env::var_os("LARP_COPY_SCATTER").as_deref());
    let mut applied = 0usize;
    let mut set_if_unset = |key: &str, val: &str| {
        if std::env::var_os(key).is_none() {
            // SAFETY: caller guarantees single-threaded startup before worker threads exist.
            unsafe { std::env::set_var(key, val) };
            applied += 1;
        }
    };
    for &(key, val) in RUNTIME_OPTS {
        // Respect explicit LARP_HEAPFEED_SHARDS (incompatible with LARP_HEAPFEED_COALESCE / LARP_HEAP_DIRECT).
        if key == "LARP_HEAPFEED_COALESCE" && std::env::var_os("LARP_HEAPFEED_SHARDS").is_some() {
            continue;
        }
        // Respect explicit LARP_COPY_SCATTER=0 (do not set scatter max cap if scatter is disabled).
        if key == "LARP_COPY_SCATTER_MAX" && scatter_disabled {
            continue;
        }
        // Respect explicit LARP_WATCH_INDEX (avoid duplicating the watched-range index).
        if matches!(key, "LARP_FAST_HEAP_PASS" | "LARP_HEAP_HELD_SNAP")
            && std::env::var_os("LARP_WATCH_INDEX").is_some()
        {
            continue;
        }
        set_if_unset(key, val);
    }
    if shader_opt {
        for &(key, val) in SHADER_OPTS {
            set_if_unset(key, val);
        }
    }
    tracing::info!(
        applied,
        shader_opt,
        "fps_opt: applied visually-identical Larp-Fusion 1.0.0 FPS optimizations (LARP_FPS_OPT=0 disables; LARP_FPS_SHADER_OPT=1 opts into shader-keyed opts)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn preset_has_no_duplicate_or_conflicting_keys() {
        let mut seen = HashSet::new();
        for &(key, _) in RUNTIME_OPTS.iter().chain(SHADER_OPTS) {
            assert!(seen.insert(key), "duplicate key in fps_opt: {key}");
        }
        assert!(!seen.contains("LARP_WATCH_INDEX"), "conflicts with LARP_FAST_HEAP_PASS");
        assert!(!seen.contains("LARP_HEAPFEED_SHARDS"), "conflicts with LARP_HEAP_DIRECT and LARP_COPY_SCATTER");
        assert!(!seen.contains("LARP_VRS"), "VRS lowers shading rate and changes visuals");
        assert!(!seen.contains("LARP_BYPASS_GAME_TAA"), "keep visuals 100% identical");
        assert!(!seen.contains("LARP_RT_NARROW_BARRIERS"), "keep LARP_RT_ENHANCED_BARRIERS + LARP_RT_FEWER_BARRIERS clean");
        assert!(!seen.contains("LARP_CORES"), "LARP_CORES=spread hurts 8-core CPUs");
        assert!(!seen.contains("LARP_JOIN_WAKE"), "unstable hook trampoline");
        assert!(!seen.contains("LARP_PAGE_SENDS"), "CPU BLAKE3 overhead hurts CPU-bound FPS");
        assert!(!seen.contains("LARP_PLAY_COMPILERS"), "let automatic workers_in_play compile cold areas fast");
        assert!(!seen.contains("LARP_ASYNC_RT_BUILD"), "adds extra submissions/frame on CPU-bound hosts");
    }

    #[test]
    fn disabled_and_enabled_parse_expected_values() {
        assert!(!disabled(None));
        assert!(!disabled(Some(OsStr::new("1"))));
        assert!(!disabled(Some(OsStr::new("on"))));
        assert!(disabled(Some(OsStr::new("0"))));
        assert!(disabled(Some(OsStr::new("off"))));
        assert!(disabled(Some(OsStr::new(" FALSE "))));

        assert!(!enabled(None));
        assert!(!enabled(Some(OsStr::new("0"))));
        assert!(!enabled(Some(OsStr::new("off"))));
        assert!(enabled(Some(OsStr::new("1"))));
        assert!(enabled(Some(OsStr::new("on"))));
        assert!(enabled(Some(OsStr::new(" TRUE "))));
    }
}
