//! Switches for finding what breaks the picture (flat colours and triangles stretched across
//! the screen, even on a loading screen: the Citadel's lab, 2026-12-11), read once at boot
//! from `ux0:data/newf3tas/gfxtest.txt`. No file: everything as it always was.
//!
//! One `key value` a line (`#` starts a comment):
//! - `param_mib 32`: the GPU's parameter buffer (where a frame's triangles wait for their
//!   tiles) in MiB, instead of vitaGL's 16; it comes out of the VRAM pool.
//! - `circular_mib 20`: vitaGL's circular pool (each draw's uniforms) in MiB, instead of 12.
//! - `gxm_direct 0`: textures uploaded level by level through vitaGL, not as one chain.
//! - `prune 0`: textures nothing draws are not let go when VRAM runs low.
//! - `relief 0`: indoors, the outside's cells and LOD are not let go when VRAM runs low.
//!
//! What is drawn indoors (1 drawn, 0 left out), to find which drawing brings the garbage:
//! - `world 0`: the interior's own rooms and fixtures.
//! - `actors 0`: people, creatures, loose objects and objects that move.
//! - `body 0`: the player's own third-person body.
//! - `gun 0`: the first-person arms and gun.
//! - `hud 0`: the HUD, menus and loading screens.

use std::sync::OnceLock;

pub const FILE: &str = "ux0:data/newf3tas/gfxtest.txt";

#[derive(Debug, Clone)]
pub struct GfxTest {
    pub param_mib: u32,
    pub circular_mib: u32,
    pub gxm_direct: bool,
    pub prune: bool,
    pub relief: bool,
    pub world: bool,
    pub actors: bool,
    pub body: bool,
    pub gun: bool,
    pub hud: bool,
    /// Whether the file was there.
    pub from_file: bool,
}

impl Default for GfxTest {
    fn default() -> Self {
        GfxTest { param_mib: 0, circular_mib: 0, gxm_direct: true, prune: true, relief: true, world: true, actors: true, body: true, gun: true, hud: true, from_file: false }
    }
}

static TEST: OnceLock<GfxTest> = OnceLock::new();

/// The switches (read on the first call).
pub fn get() -> &'static GfxTest {
    TEST.get_or_init(|| match std::fs::read_to_string(FILE) {
        Ok(text) => parse(&text),
        Err(_) => GfxTest::default(),
    })
}

fn parse(text: &str) -> GfxTest {
    let mut t = GfxTest { from_file: true, ..GfxTest::default() };
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let mut it = line.split_whitespace();
        let (Some(key), Some(value)) = (it.next(), it.next()) else { continue };
        let num = value.parse::<u32>().ok();
        match (key.to_ascii_lowercase().as_str(), num) {
            ("param_mib", Some(n)) => t.param_mib = n.min(64),
            ("circular_mib", Some(n)) => t.circular_mib = n.min(32),
            ("gxm_direct", Some(n)) => t.gxm_direct = n != 0,
            ("prune", Some(n)) => t.prune = n != 0,
            ("relief", Some(n)) => t.relief = n != 0,
            ("world", Some(n)) => t.world = n != 0,
            ("actors", Some(n)) => t.actors = n != 0,
            ("body", Some(n)) => t.body = n != 0,
            ("gun", Some(n)) => t.gun = n != 0,
            ("hud", Some(n)) => t.hud = n != 0,
            _ => {}
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_switches() {
        let t = parse("param_mib 32 # bigger\n# circular_mib 20\ngxm_direct 0\nprune 1\nactors 0\n");
        assert!(!t.actors && t.world && t.hud);
        assert_eq!(t.param_mib, 32);
        assert_eq!(t.circular_mib, 0);
        assert!(!t.gxm_direct);
        assert!(t.prune);
        assert!(t.from_file);
    }
}
