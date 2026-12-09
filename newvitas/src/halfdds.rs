//! A block-compressed DDS picture read at half its size, a few rows at a time: the
//! Capital Wasteland's map (2048 x 2048 DXT5, 4 MiB) asked for one 4 MiB piece of the
//! heap the Vita did not have once it was full (device log 2026-12-07: OUT OF MEMORY
//! opening the Pip-Boy, the map tried again every frame). Read this way it takes 1 MiB,
//! and never more than two rows of blocks besides.
//!
//! DXT1 stays DXT1; DXT3 and DXT5 come out DXT5. Each 2 x 2 of pixels is averaged and
//! the blocks are encoded again by their colours' range (a map's flat colours keep well).

use std::io::Read;

const HEADER: usize = 128;

/// The picture at `path` at half its width and height, as a DDS file's bytes (one mip).
/// None when it is not DXT1/3/5, is smaller than 8 x 8, or cannot be read.
pub fn read_half(path: &std::path::Path) -> Option<Vec<u8>> {
    let f = std::fs::File::open(path).ok()?;
    half_from(std::io::BufReader::with_capacity(32 * 1024, f))
}

/// As [`read_half`], from any reader of a DDS file.
pub fn half_from(mut r: impl Read) -> Option<Vec<u8>> {
    let mut head = [0u8; HEADER];
    r.read_exact(&mut head).ok()?;
    if &head[0..4] != b"DDS " {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes([head[o], head[o + 1], head[o + 2], head[o + 3]]);
    let (height, width) = (u32_at(12) as usize, u32_at(16) as usize);
    let kind = match &head[84..88] {
        b"DXT1" => Kind::Dxt1,
        b"DXT3" => Kind::Dxt3,
        b"DXT5" => Kind::Dxt5,
        _ => return None,
    };
    if width < 8 || height < 8 || width % 8 != 0 || height % 8 != 0 {
        return None;
    }
    let in_block = if kind == Kind::Dxt1 { 8 } else { 16 };
    let out_block = in_block;
    let (bw, bh) = (width / 4, height / 4);
    let (ow, oh) = (width / 2, height / 2);
    let mut out = Vec::new();
    out.try_reserve_exact(HEADER + (ow / 4) * (oh / 4) * out_block).ok()?;
    // The header: half the size, one mip, DXT3 written as DXT5.
    let mut h = head;
    h[12..16].copy_from_slice(&(oh as u32).to_le_bytes());
    h[16..20].copy_from_slice(&(ow as u32).to_le_bytes());
    h[20..24].copy_from_slice((((ow / 4) * (oh / 4) * out_block) as u32).to_le_bytes().as_slice());
    h[28..32].copy_from_slice(&1u32.to_le_bytes());
    if kind == Kind::Dxt3 {
        h[84..88].copy_from_slice(b"DXT5");
    }
    out.extend_from_slice(&h);
    // Two rows of blocks in (8 rows of pixels), one row of blocks out.
    let mut rows = vec![0u8; 2 * bw * in_block];
    let mut px = vec![[0u8; 4]; 8 * width];
    for _ in 0..bh / 2 {
        r.read_exact(&mut rows).ok()?;
        for row in 0..2 {
            for bx in 0..bw {
                let o = (row * bw + bx) * in_block;
                let block = decode(kind, &rows[o..o + in_block]);
                for y in 0..4 {
                    for x in 0..4 {
                        px[(row * 4 + y) * width + bx * 4 + x] = block[y * 4 + x];
                    }
                }
            }
        }
        // Averaged 2 x 2: 4 rows of `ow` pixels, encoded a block at a time.
        for obx in 0..ow / 4 {
            let mut b = [[0u8; 4]; 16];
            for y in 0..4 {
                for x in 0..4 {
                    let (sx, sy) = ((obx * 4 + x) * 2, y * 2);
                    let mut s = [0u32; 4];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let p = px[(sy + dy) * width + sx + dx];
                        for c in 0..4 {
                            s[c] += p[c] as u32;
                        }
                    }
                    b[y * 4 + x] = [((s[0] + 2) / 4) as u8, ((s[1] + 2) / 4) as u8, ((s[2] + 2) / 4) as u8, ((s[3] + 2) / 4) as u8];
                }
            }
            if kind == Kind::Dxt1 {
                out.extend_from_slice(&encode_color(&b, true));
            } else {
                out.extend_from_slice(&encode_alpha(&b));
                out.extend_from_slice(&encode_color(&b, false));
            }
        }
    }
    Some(out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Dxt1,
    Dxt3,
    Dxt5,
}

fn rgb565(c: u16) -> [u8; 3] {
    let (r, g, b) = ((c >> 11) & 31, (c >> 5) & 63, c & 31);
    [((r << 3) | (r >> 2)) as u8, ((g << 2) | (g >> 4)) as u8, ((b << 3) | (b >> 2)) as u8]
}

fn to565(c: [u8; 3]) -> u16 {
    ((c[0] as u16 >> 3) << 11) | ((c[1] as u16 >> 2) << 5) | (c[2] as u16 >> 3)
}

/// A block's 16 pixels, RGBA, row by row.
fn decode(kind: Kind, b: &[u8]) -> [[u8; 4]; 16] {
    let mut out = [[0u8; 4]; 16];
    let (alpha, colour) = if kind == Kind::Dxt1 { (None, b) } else { (Some(&b[..8]), &b[8..16]) };
    let c0 = u16::from_le_bytes([colour[0], colour[1]]);
    let c1 = u16::from_le_bytes([colour[2], colour[3]]);
    let (p0, p1) = (rgb565(c0), rgb565(c1));
    let mix = |a: u8, b: u8, wa: u32, wb: u32| ((a as u32 * wa + b as u32 * wb) / (wa + wb)) as u8;
    let four = kind != Kind::Dxt1 || c0 > c1;
    let mut pal = [[0u8; 4]; 4];
    pal[0] = [p0[0], p0[1], p0[2], 255];
    pal[1] = [p1[0], p1[1], p1[2], 255];
    if four {
        pal[2] = [mix(p0[0], p1[0], 2, 1), mix(p0[1], p1[1], 2, 1), mix(p0[2], p1[2], 2, 1), 255];
        pal[3] = [mix(p0[0], p1[0], 1, 2), mix(p0[1], p1[1], 1, 2), mix(p0[2], p1[2], 1, 2), 255];
    } else {
        pal[2] = [mix(p0[0], p1[0], 1, 1), mix(p0[1], p1[1], 1, 1), mix(p0[2], p1[2], 1, 1), 255];
        pal[3] = [0, 0, 0, 0];
    }
    let idx = u32::from_le_bytes([colour[4], colour[5], colour[6], colour[7]]);
    for (i, p) in out.iter_mut().enumerate() {
        *p = pal[((idx >> (2 * i)) & 3) as usize];
    }
    match (kind, alpha) {
        (Kind::Dxt3, Some(a)) => {
            for (i, p) in out.iter_mut().enumerate() {
                let v = (a[i / 2] >> (4 * (i % 2))) & 15;
                p[3] = v * 17;
            }
        }
        (Kind::Dxt5, Some(a)) => {
            let (a0, a1) = (a[0] as u32, a[1] as u32);
            let mut ap = [0u32; 8];
            ap[0] = a0;
            ap[1] = a1;
            if a0 > a1 {
                for k in 1..7 {
                    ap[k + 1] = ((7 - k as u32) * a0 + k as u32 * a1) / 7;
                }
            } else {
                for k in 1..5 {
                    ap[k + 1] = ((5 - k as u32) * a0 + k as u32 * a1) / 5;
                }
                ap[6] = 0;
                ap[7] = 255;
            }
            let bits = a[2..8].iter().rev().fold(0u64, |acc, &x| (acc << 8) | x as u64);
            for (i, p) in out.iter_mut().enumerate() {
                p[3] = ap[((bits >> (3 * i)) & 7) as usize] as u8;
            }
        }
        _ => {}
    }
    out
}

/// A DXT colour block for 16 pixels: the ends of their range, each pixel the nearest of
/// the four colours between. `dxt1`: a transparent pixel (alpha under 128) makes the block
/// the three-colour kind with its transparent index.
fn encode_color(px: &[[u8; 4]; 16], dxt1: bool) -> [u8; 8] {
    let holes = dxt1 && px.iter().any(|p| p[3] < 128);
    let solid: Vec<[u8; 3]> = px.iter().filter(|p| !holes || p[3] >= 128).map(|p| [p[0], p[1], p[2]]).collect();
    let (mut lo, mut hi) = ([255u8; 3], [0u8; 3]);
    for p in &solid {
        for c in 0..3 {
            lo[c] = lo[c].min(p[c]);
            hi[c] = hi[c].max(p[c]);
        }
    }
    if solid.is_empty() {
        lo = [0; 3];
        hi = [0; 3];
    }
    let (mut c0, mut c1) = (to565(hi), to565(lo));
    let mut idx = 0u32;
    if holes {
        // Three colours and transparent: c0 <= c1.
        if c0 > c1 {
            std::mem::swap(&mut c0, &mut c1);
        }
        let (p0, p1) = (rgb565(c0), rgb565(c1));
        let mid = [((p0[0] as u32 + p1[0] as u32) / 2) as u8, ((p0[1] as u32 + p1[1] as u32) / 2) as u8, ((p0[2] as u32 + p1[2] as u32) / 2) as u8];
        let pal = [p0, p1, mid];
        for (i, p) in px.iter().enumerate() {
            let k = if p[3] < 128 { 3 } else { nearest(&pal, [p[0], p[1], p[2]]) };
            idx |= (k as u32) << (2 * i);
        }
    } else {
        if c0 < c1 {
            std::mem::swap(&mut c0, &mut c1);
        }
        if c0 == c1 {
            // One colour: all index 0 (four-colour mode needs c0 > c1 in DXT1 only to read
            // the in-betweens, which are not used).
        } else {
            let (p0, p1) = (rgb565(c0), rgb565(c1));
            let m = |a: u8, b: u8, wa: u32, wb: u32| ((a as u32 * wa + b as u32 * wb) / (wa + wb)) as u8;
            let pal = [p0, p1, [m(p0[0], p1[0], 2, 1), m(p0[1], p1[1], 2, 1), m(p0[2], p1[2], 2, 1)], [m(p0[0], p1[0], 1, 2), m(p0[1], p1[1], 1, 2), m(p0[2], p1[2], 1, 2)]];
            for (i, p) in px.iter().enumerate() {
                idx |= (nearest(&pal, [p[0], p[1], p[2]]) as u32) << (2 * i);
            }
        }
    }
    let mut out = [0u8; 8];
    out[0..2].copy_from_slice(&c0.to_le_bytes());
    out[2..4].copy_from_slice(&c1.to_le_bytes());
    out[4..8].copy_from_slice(&idx.to_le_bytes());
    out
}

fn nearest(pal: &[[u8; 3]], p: [u8; 3]) -> usize {
    let d = |a: [u8; 3]| (0..3).map(|c| (a[c] as i32 - p[c] as i32).pow(2)).sum::<i32>();
    (0..pal.len()).min_by_key(|&k| d(pal[k])).unwrap_or(0)
}

/// A DXT5 alpha block: the ends of the range and the six levels between.
fn encode_alpha(px: &[[u8; 4]; 16]) -> [u8; 8] {
    let a0 = px.iter().map(|p| p[3]).max().unwrap_or(255);
    let a1 = px.iter().map(|p| p[3]).min().unwrap_or(255);
    let mut out = [0u8; 8];
    out[0] = a0;
    out[1] = a1;
    if a0 == a1 {
        return out;
    }
    let mut pal = [0u32; 8];
    pal[0] = a0 as u32;
    pal[1] = a1 as u32;
    for k in 1..7u32 {
        pal[k as usize + 1] = ((7 - k) * a0 as u32 + k * a1 as u32) / 7;
    }
    let mut bits = 0u64;
    for (i, p) in px.iter().enumerate() {
        let k = (0..8).min_by_key(|&k| (pal[k] as i32 - p[3] as i32).abs()).unwrap_or(0);
        bits |= (k as u64) << (3 * i);
    }
    out[2..8].copy_from_slice(&bits.to_le_bytes()[..6]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dds(kind: &[u8; 4], w: usize, h: usize, blocks: &[u8]) -> Vec<u8> {
        let mut v = vec![0u8; HEADER];
        v[0..4].copy_from_slice(b"DDS ");
        v[4..8].copy_from_slice(&124u32.to_le_bytes());
        v[12..16].copy_from_slice(&(h as u32).to_le_bytes());
        v[16..20].copy_from_slice(&(w as u32).to_le_bytes());
        v[28..32].copy_from_slice(&1u32.to_le_bytes());
        v[84..88].copy_from_slice(kind);
        v.extend_from_slice(blocks);
        v
    }

    #[test]
    fn halves_a_flat_dxt5() {
        // 16 x 16, every block red, alpha 200.
        let mut blocks = Vec::new();
        for _ in 0..16 {
            blocks.extend_from_slice(&[200, 200, 0, 0, 0, 0, 0, 0]);
            let red = to565([255, 0, 0]).to_le_bytes();
            blocks.extend_from_slice(&[red[0], red[1], red[0], red[1], 0, 0, 0, 0]);
        }
        let out = half_from(&dds(b"DXT5", 16, 16, &blocks)[..]).unwrap();
        assert_eq!(out.len(), HEADER + 4 * 16);
        assert_eq!(u32::from_le_bytes([out[16], out[17], out[18], out[19]]), 8);
        let px = decode(Kind::Dxt5, &out[HEADER..HEADER + 16]);
        assert!(px.iter().all(|p| p[0] > 240 && p[1] < 10 && p[3] == 200));
    }

    #[test]
    fn halves_a_dxt1_gradient() {
        // 8 x 8: left blocks black, right blocks white.
        let w = to565([255, 255, 255]).to_le_bytes();
        let mut blocks = Vec::new();
        for _ in 0..2 {
            blocks.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
            blocks.extend_from_slice(&[w[0], w[1], 0, 0, 0, 0, 0, 0]);
        }
        let out = half_from(&dds(b"DXT1", 8, 8, &blocks)[..]).unwrap();
        let px = decode(Kind::Dxt1, &out[HEADER..HEADER + 8]);
        // Left half of the 4 x 4 black, right half white.
        for y in 0..4 {
            assert!(px[y * 4][0] < 10 && px[y * 4 + 1][0] < 10);
            assert!(px[y * 4 + 2][0] > 245 && px[y * 4 + 3][0] > 245);
        }
    }
}
