//! vitaGL bring-up with explicit memory pools and a locked 30 FPS.
//!
//! The pools are sized by thresholds (what to leave free), not absolute sizes: vitaGL starts
//! sceGxm first, which takes some CDRAM (its parameter buffer and more), and only then measures
//! what is free. Sizing the CDRAM pool from a measurement taken before that made the pool's
//! allocation fail, and the first texture upload crashed (observed on the user's Vita).

use crate::config::{self, MIB};
use crate::{cpu, mem, sys};
use std::path::Path;

pub struct Gfx {
    pub ram_pool: u32,
    pub vram_pool: u32,
    #[allow(dead_code)] // reported by the renderer once it uses phycont buffers
    pub phycont_pool: u32,
}

fn shader_compiler_present() -> bool {
    Path::new("ur0:data/libshacccg.suprx").exists() || Path::new("ur0:data/external/libshacccg.suprx").exists()
}

/// vitaGL's `vglSetParamBufferSize` (before `vglInit`), linked weakly: a vitaGL without it
/// leaves the parameter buffer as it is and says so in the log.
#[cfg(target_os = "vita")]
fn set_param_buffer(bytes: u32) {
    extern "C" {
        #[linkage = "extern_weak"]
        static vglSetParamBufferSize: Option<unsafe extern "C" fn(u32)>;
    }
    match unsafe { vglSetParamBufferSize } {
        Some(f) => {
            unsafe { f(bytes) };
            crate::info!("Graphics test: the GPU's parameter buffer asked for at {} MiB", bytes / MIB);
        }
        None => crate::warn!("Graphics test: this vitaGL has no vglSetParamBufferSize; the parameter buffer stays as it is"),
    }
}

#[cfg(not(target_os = "vita"))]
fn set_param_buffer(_bytes: u32) {}

pub fn init() -> Option<Gfx> {
    if !shader_compiler_present() {
        crate::error!("libshacccg.suprx not found in ur0:data/: vitaGL cannot compile shaders. Install it with ShaRKBR33D.");
    }
    // The test switches (gfxtest.txt), if any.
    let test = crate::gfxtest::get();
    let circular = if test.circular_mib > 0 { test.circular_mib * MIB } else { config::GL_CIRCULAR_POOL };
    if test.from_file {
        crate::info!(
            "Graphics test ({}): parameter buffer {}, circular pool {} MiB, whole DXT chains {}, unused textures let go {}, outside let go indoors {}; drawn indoors: rooms {}, actors and objects {}, own body {}, arms and gun {}, HUD {}",
            crate::gfxtest::FILE,
            if test.param_mib > 0 { format!("{} MiB", test.param_mib) } else { "vitaGL's own".to_string() },
            circular / MIB,
            test.gxm_direct,
            test.prune,
            test.relief,
            test.world,
            test.actors,
            test.body,
            test.gun,
            test.hud
        );
    }
    // vitaGL's garbage collector runs on core 2, away from the main thread.
    unsafe {
        sys::vglSetupGarbageCollector(0x1000_0101, cpu::core_mask(2));
        sys::vglSetCircularPoolSize(circular);
    }
    if test.param_mib > 0 {
        set_param_buffer(test.param_mib * MIB);
    }

    // Leave everything but GL_RAM_POOL of main RAM free, keeping at least KERNEL_USER_RESERVE
    // for thread stacks even without DMR.skprx; give vitaGL all CDRAM and phycont that sceGxm
    // leaves; no common-dialog pool.
    let free = mem::query_free();
    let ram_threshold = free.user.saturating_sub(config::GL_RAM_POOL).max(config::KERNEL_USER_RESERVE);
    // The return value is NOT success: vitaGL returns true only when the requested resolution
    // was above the display's maximum and it fell back to that maximum (vgl.c, res_fallback).
    let fell_back = unsafe {
        sys::vglInitWithCustomThreshold(
            0,
            960,
            544,
            ram_threshold as i32,
            config::CDRAM_MARGIN as i32,
            config::PHYCONT_MARGIN as i32,
            i32::MAX, // larger than the common-dialog budget: no pool there
            sys::SCE_GXM_MULTISAMPLE_NONE,
        )
    };
    if fell_back != 0 {
        crate::warn!("vitaGL: 960x544 is above this display's maximum; using the maximum instead");
    }
    unsafe { sys::eglSwapInterval(core::ptr::null_mut(), config::SWAP_INTERVAL) };

    let (vram_pool, ram_pool, phycont_pool) = unsafe {
        (
            sys::vglMemTotal(sys::VGL_MEM_VRAM) as u32,
            sys::vglMemTotal(sys::VGL_MEM_RAM) as u32,
            sys::vglMemTotal(sys::VGL_MEM_SLOW) as u32,
        )
    };
    let line = format!(
        "vitaGL up: 960x544, swap interval {} ({} FPS lock), pools: VRAM {:.1} MiB, RAM {:.1} MiB (circular {:.1} MiB), phycont {:.1} MiB",
        config::SWAP_INTERVAL,
        config::TARGET_FPS,
        vram_pool as f32 / MIB as f32,
        ram_pool as f32 / MIB as f32,
        circular as f32 / MIB as f32,
        phycont_pool as f32 / MIB as f32
    );
    if vram_pool == 0 {
        crate::perf!(VmemBound, "{line}: no VRAM pool, textures and buffers fall back to main RAM");
    } else {
        crate::info!("{line}");
    }
    Some(Gfx { ram_pool, vram_pool, phycont_pool })
}

/// Placeholder frame: a slow amber pulse.
pub fn draw_placeholder(frame: u32) {
    let t = frame as f32 / config::TARGET_FPS as f32;
    unsafe {
        sys::glClearColor(0.35 + 0.15 * t.sin(), 0.22 + 0.08 * t.sin(), 0.05, 1.0);
        sys::glClear(sys::GL_COLOR_BUFFER_BIT | sys::GL_DEPTH_BUFFER_BIT);
    }
}

pub fn present() {
    // With a system dialog up (the Vita's keyboard) vitaGL runs the dialogs' update too.
    unsafe { sys::vglSwapBuffers(crate::ime::dialog_up() as u8) };
}
