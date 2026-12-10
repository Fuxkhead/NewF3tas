//! What a process read of the game's data, for a cooker that runs again only the steps whose
//! inputs changed (New Vitas's `nvv-cooker`). Off unless the environment names a file
//! (`NVF_READS`); then each thing read is appended to it once, a line each:
//!
//! - `nvf-reads 1`: the first line, written when the file is opened (a tool that never
//!   read anything tracked leaves it out, and its reads count as unknown);
//! - `record <SIG>`: a record of that type had its data read;
//! - `miss <FORMID>`: that load-order FormID (8 hex digits) was looked up and not found
//!   (a plugin added later may hold it); `miss` alone: one not found, which unknown;
//! - `asset <path>`: an asset (mesh, texture, sound...) was looked for, found or not, as a
//!   lower-case `\`-separated path under Data;
//! - `list <prefix>`: the assets under a folder were listed (`list *`: all of them);
//! - `file <path>`: a file read as it is (a cooked file of an earlier step, an .ini).
//!
//! The check while off is one atomic load: the readers call it on every record.

use std::collections::HashSet;
use std::io::Write;
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

/// The environment variable naming the file the reads go to.
pub const ENV: &str = "NVF_READS";

/// 0 unknown, 1 off, 2 on.
static STATE: AtomicU8 = AtomicU8::new(0);
static SINK: OnceLock<Option<Mutex<Sink>>> = OnceLock::new();
/// Record types already written, as a small open-addressed table (no lock on the hot path).
static SIGS: [AtomicU32; 512] = [const { AtomicU32::new(0) }; 512];

struct Sink {
    file: std::fs::File,
    seen: HashSet<String>,
}

fn sink() -> Option<&'static Mutex<Sink>> {
    SINK.get_or_init(|| {
        let path = std::env::var_os(ENV).filter(|p| !p.is_empty())?;
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        file.write_all(b"nvf-reads 1\n").ok()?;
        Some(Mutex::new(Sink { file, seen: HashSet::new() }))
    })
    .as_ref()
}

/// Whether reads are being written.
#[inline]
pub fn active() -> bool {
    match STATE.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let on = sink().is_some();
            STATE.store(if on { 2 } else { 1 }, Ordering::Relaxed);
            on
        }
    }
}

fn put(line: String) {
    let Some(s) = sink() else { return };
    let mut s = s.lock().unwrap_or_else(|e| e.into_inner());
    if s.seen.insert(line.clone()) {
        // A line cut short by a crash is not a whole line: the cooker reads whole lines only.
        let _ = s.file.write_all(format!("{line}\n").as_bytes());
    }
}

/// A record of type `sig` had its data read.
#[inline]
pub fn record(sig: &[u8; 4]) {
    if !active() {
        return;
    }
    let v = u32::from_le_bytes(*sig) | 1;
    let mut i = (v.wrapping_mul(0x9E37_79B9) >> 23) as usize;
    for _ in 0..SIGS.len() {
        let at = SIGS[i].load(Ordering::Relaxed);
        if at == v {
            return;
        }
        if at == 0 {
            if SIGS[i].compare_exchange(0, v, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                put(format!("record {}", String::from_utf8_lossy(sig)));
                return;
            }
            continue;
        }
        i = (i + 1) % SIGS.len();
    }
    put(format!("record {}", String::from_utf8_lossy(sig)));
}

/// A form looked up was not there.
pub fn miss() {
    if active() {
        put("miss".to_string());
    }
}

/// The load-order FormID `form` was looked up and was not there.
pub fn miss_form(form: u32) {
    if active() {
        put(format!("miss {form:08X}"));
    }
}

/// The lower-case, `\`-separated form of an asset path (no leading separator, no `data\`).
pub fn asset_key(path: &str) -> String {
    let p = path.replace('/', "\\").to_ascii_lowercase();
    let p = p.trim_start_matches('\\');
    p.strip_prefix("data\\").unwrap_or(p).to_string()
}

/// An asset was looked for.
pub fn asset(path: &str) {
    if active() {
        put(format!("asset {}", asset_key(path)));
    }
}

/// The assets under `prefix` were listed (`*`: every asset).
pub fn list(prefix: &str) {
    if active() {
        put(format!("list {}", if prefix == "*" { "*".to_string() } else { asset_key(prefix) }));
    }
}

/// A file was read as it is (its full path).
pub fn file(path: &std::path::Path) {
    if active() {
        put(format!("file {}", path.display()));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn asset_keys_are_one_form() {
        assert_eq!(super::asset_key("Data/Meshes/Weapons/Gun.NIF"), "meshes\\weapons\\gun.nif");
        assert_eq!(super::asset_key("\\textures\\a.dds"), "textures\\a.dds");
    }
}
