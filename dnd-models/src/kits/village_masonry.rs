//! Masonry and wall styles beyond stone, plank and half-timber, from `village/vkit_masonry.py`.
use crate::kits::village::{arange, bounds, bx, cyl_x, diff, face_ops, on_face, union, Opening, T};
use crate::kits::village_walls::{face_len, opening_cut, opening_dress, shell, stone_texture};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// Block rectangles (xa, xb, za, zb, quoin) of a coursed face with q-mm quoin zones at the ends.
pub fn courses(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    course: [f64; 2],
    length: [f64; 2],
    q: f64,
    parity: i64,
) -> Vec<(f64, f64, f64, f64, bool)> {
    let mut out: Vec<(f64, f64, f64, f64, bool)> = Vec::new();
    let (mut z, mut row) = (z0, 0);
    while z < z1 - 0.8 {
        let mut ch = rng.uniform(course[0], course[1]).min(z1 - z);
        // no sliver course at the top
        if z1 - z - ch < course[0] * 0.6 {
            ch = z1 - z;
        }
        let mut x = -l / 2.0 + q - rng.uniform(0.0, length[0]);
        while x < l / 2.0 - q {
            let ln = rng.uniform(length[0], length[1]);
            let (xa, xb) = (x.max(-l / 2.0 + q), (x + ln).min(l / 2.0 - q));
            // FDM: no block end narrower than 1.45 mm after its joints
            if xb - xa > cfg.pick(1.2, 2.0) {
                out.push((xa, xb, z, z + ch, false));
            }
            x += ln;
        }
        if q > 0.0 {
            for s in [-1, 1] {
                let ln = if (row + parity + i64::from(s > 0)).rem_euclid(2) == 0 { q } else { q * 0.6 };
                out.push(if s > 0 {
                    (l / 2.0 - ln, l / 2.0 + 0.5, z, z + ch, true)
                } else {
                    (-l / 2.0 - 0.5, -l / 2.0 + ln, z, z + ch, true)
                });
            }
        }
        z += ch;
        row += 1;
    }
    out
}

/// Dressed ashlar. Joints 0.3 mm (0.55 mm FDM); blocks 0.15 mm proud (quoins 0.5 mm); FDM courses
/// are 4.0-4.4 mm. drafted (resin only): each block carries a boss 0.25 mm prouder inside a drafted
/// margin 0.6 mm wide. FDM keeps plain blocks: a 0.25 mm step reads as a thin feature and is below
/// what a 0.4 mm nozzle resolves.
pub fn ashlar_texture(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    parity: i64,
    quoins: bool,
    drafted: bool,
    course: Option<[f64; 2]>,
    length: [f64; 2],
) -> Manifold {
    let course = course.unwrap_or(cfg.choose([3.4, 3.6], [4.0, 4.4]));
    let gap = cfg.pick(0.3, 0.55);
    let m = 0.6;
    let mut out: Vec<Manifold> = Vec::new();
    for (xa, xb, za, zb, quoin) in courses(cfg, l, z0, z1, rng, course, length, if quoins { 5.2 } else { 0.0 }, parity) {
        let lo = if quoin { -0.5 } else { -0.15 };
        let (xa_, xb_) = (xa + (if xa > -l / 2.0 { gap / 2.0 } else { 0.0 }), xb - (if xb < l / 2.0 { gap / 2.0 } else { 0.0 }));
        let mut blk = bx(xa_, xb_, lo, 0.3, za + gap / 2.0, zb - gap / 2.0);
        // smallest boss
        let bmin = 1.0;
        if drafted && !cfg.fdm && xb_ - xa_ > 2.0 * m + bmin && zb - za - gap > 2.0 * m + bmin {
            blk = &blk + &bx(xa_ + m, xb_ - m, lo - 0.25, 0.0, za + gap / 2.0 + m, zb - gap / 2.0 - m);
        }
        out.push(blk);
    }
    union(&out)
}

/// White plaster panels between exposed timbers: corner posts (ends), posts every post_pitch mm,
/// a sill at z0, a head beam at z1 and a tie beam at the fraction `tie` of the height; no braces.
/// Timbers are bw wide (1.6 mm resin, 1.8 mm FDM) and `proud` mm off the flat plaster. cuts: opening
/// cutters (face-local); the frame is cleared 1.2 mm round each.
pub fn plaster_timber_texture(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    cuts: &[Manifold],
    post_pitch: f64,
    proud: f64,
    ends: bool,
    tie: f64,
) -> Manifold {
    let bw = cfg.pick(1.6, 1.8);
    let mut t: Vec<Manifold> = Vec::new();
    if ends {
        t.extend([
            bx(-l / 2.0 - 0.4, -l / 2.0 + 2.0, -proud, 0.3, z0, z1),
            bx(l / 2.0 - 2.0, l / 2.0 + 0.4, -proud, 0.3, z0, z1),
        ]);
    }
    let zt = z0 + (z1 - z0) * tie;
    t.extend([
        bx(-l / 2.0, l / 2.0, -proud, 0.3, z0, z0 + bw),
        bx(-l / 2.0, l / 2.0, -proud, 0.3, z1 - bw, z1),
        bx(-l / 2.0, l / 2.0, -proud, 0.3, zt - bw / 2.0, zt + bw / 2.0),
    ]);
    let n = ((l / post_pitch).round_ties_even() as i64).max(1);
    for k in 1..n {
        let x = -l / 2.0 + k as f64 * l / n as f64;
        t.push(bx(x - bw / 2.0, x + bw / 2.0, -proud, 0.3, z0, z1));
    }
    let mut grown: Vec<Manifold> = Vec::new();
    for c in cuts {
        let [x0, _, cz0, x1, _, cz1] = bounds(c);
        grown.push(bx(x0 - 1.2, x1 + 1.2, -5.0, 5.0, cz0 - 1.2, cz1 + 1.2));
    }
    diff(&union(&t), &grown)
}

/// Face-local square lattice filling a window opening at mid-depth of the wall (bars 0.6 mm,
/// 1.0 mm FDM, at 2.0 mm pitch, 2.6 mm FDM).
pub fn lattice_screen(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, t: f64) -> Manifold {
    let bw = cfg.fdm_min(0.6, 1.0);
    let pitch = cfg.pick(2.0, 2.6);
    let (y0, y1) = (t * 0.3, t * 0.3 + cfg.fdm_min(0.8, 1.1));
    let mut bars: Vec<Manifold> = Vec::new();
    for x in arange(u_ - w / 2.0 + pitch, u_ + w / 2.0 - pitch / 3.0, pitch) {
        bars.push(bx(x - bw / 2.0, x + bw / 2.0, y0, y1, z0 - 0.1, z0 + h + 0.1));
    }
    for z in arange(z0 + pitch, z0 + h - pitch / 3.0, pitch) {
        bars.push(bx(u_ - w / 2.0 - 0.1, u_ + w / 2.0 + 0.1, y0, y1, z - bw / 2.0, z + bw / 2.0));
    }
    union(&bars)
}

/// Face-local sliding lattice screen slid open along the outer wall face, with its rail above
/// running `rail` mm past x0. The paper panes are shallow pockets between proud lattice bars (no
/// through holes); the bottom 4 mm is a solid kick panel.
pub fn shoji_panel(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, rail: f64) -> Manifold {
    let y0 = cfg.pick(-1.2, -1.5);
    let panel = bx(x0, x1, y0, 0.05, z0, z1);
    // outer frame
    let fr = cfg.fdm_min(1.2, 1.4);
    // lattice bar
    let bw = cfg.fdm_min(0.6, 1.0);
    let dep = cfg.pick(0.4, 0.5);
    let mut pockets: Vec<Manifold> = Vec::new();
    let cols = (((x1 - x0 - 2.0 * fr) / 2.8).round_ties_even() as i64).max(2);
    let rows = (((z1 - z0 - 2.0 * fr - 4.0) / 3.4).round_ties_even() as i64).max(3);
    let pw = (x1 - x0 - 2.0 * fr - (cols as f64 - 1.0) * bw) / cols as f64;
    let ph = (z1 - z0 - 2.0 * fr - 4.0 - (rows as f64 - 1.0) * bw) / rows as f64;
    for i in 0..cols {
        for j in 0..rows {
            let px = x0 + fr + i as f64 * (pw + bw);
            let pz = z0 + fr + 4.0 + j as f64 * (ph + bw);
            pockets.push(bx(px, px + pw, y0 - 0.1, y0 + dep, pz, pz + ph));
        }
    }
    let rail_ = bx(x0 - rail, x1 + 0.5, y0 - 0.6, 0.05, z1 + 0.3, z1 + 1.8);
    union(&[diff(&panel, &pockets), rail_])
}

/// Face-local ashlar of one wall face, cleared round the opening cutters.
pub fn face_texture(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, cuts: &[Manifold], parity: i64) -> Manifold {
    let tex = ashlar_texture(cfg, l, z0, z1, rng, parity, true, true, None, [6.0, 8.5]);
    let mut grown: Vec<Manifold> = Vec::new();
    for c in cuts {
        let [x0, y0, cz0, x1, y1, cz1] = bounds(c);
        grown.push(bx(x0 - 1.2, x1 + 1.2, y0, y1, cz0 - 1.2, cz1 + 1.2));
    }
    diff(&tex, &grown)
}

/// vkit wall shell of outer size w x d and height hw faced in ashlar on all four faces, with the
/// openings of `faces` ({face: [opening dicts]}) cut and dressed in stone.
pub fn masonry_walls(
    cfg: &Cfg,
    w: f64,
    d_: f64,
    hw: f64,
    faces: &[(&str, Vec<Opening>)],
    rng: &mut Rng,
    t: f64,
    floor: f64,
    chamfer: f64,
) -> Manifold {
    let s = shell(w, d_, hw, t, floor, chamfer);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let ops = face_ops(&faces, face);
        let l = face_len(face, w, d_);
        let lc = ops.iter().map(|o| opening_cut(cfg, o, t)).collect::<Vec<_>>();
        adds.push(on_face(&face_texture(cfg, l, 0.0, hw, rng, &lc, i as i64), face, w, d_));
        for o in ops {
            adds.push(on_face(&opening_dress(cfg, o, "stone", t), face, w, d_));
        }
        for c in &lc {
            cuts.push(on_face(c, face, w, d_));
        }
    }
    union(&[vec![diff(&s, &cuts)], adds].concat())
}

/// Face-local patches of coursed mud brick where the plaster has fallen away (proud 0.25-0.45 mm).
/// avoid: face-local rectangles (u0, u1, za, zb) kept clear.
pub fn brick_patches(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, n: i64, avoid: &[[f64; 4]]) -> Manifold {
    if l < 14.0 || z1 - z0 < 8.0 {
        return Manifold::empty();
    }
    let tex = stone_texture(l, z0, z1, rng, 0, [2.0, 2.5], [3.8, 5.2], cfg.pick(0.4, 0.5), [0.25, 0.45], false, 0.0);
    let mut blobs: Vec<Manifold> = Vec::new();
    for _ in 0..n * 12 {
        if (blobs.len() as i64) >= n {
            break;
        }
        let (w, h) = (rng.uniform(6.0, 11.0), rng.uniform(4.0, 7.0));
        if l / 2.0 - w / 2.0 - 3.0 <= -l / 2.0 + w / 2.0 + 3.0 || z1 - h - 3.0 <= z0 + 3.0 {
            continue;
        }
        let u_ = rng.uniform(-l / 2.0 + w / 2.0 + 3.0, l / 2.0 - w / 2.0 - 3.0);
        let z = rng.uniform(z0 + 3.0, z1 - h - 3.0);
        if avoid
            .iter()
            .copied()
            .any(|[a, b, c, d]| u_ + w / 2.0 + 1.0 > a && u_ - w / 2.0 - 1.0 < b && z + h + 3.0 > c && z - 3.0 < d)
        {
            continue;
        }
        blobs.push(union(&[
            bx(u_ - w / 2.0, u_ + w / 2.0, -2.0, 1.0, z, z + h),
            bx(
                u_ - w / 2.0 + rng.uniform(1.0, 3.0),
                u_ + w / 2.0 - rng.uniform(0.5, 2.0),
                -2.0,
                1.0,
                z + h - 0.1,
                z + h + rng.uniform(1.5, 2.6),
            ),
            bx(
                u_ - w / 2.0 + rng.uniform(0.5, 2.0),
                u_ + w / 2.0 - rng.uniform(1.0, 3.0),
                -2.0,
                1.0,
                z - rng.uniform(1.5, 2.4),
                z + 0.1,
            ),
        ]));
    }
    if !blobs.is_empty() {
        &tex ^ &union(&blobs)
    } else {
        Manifold::empty()
    }
}

/// Horizontal log courses of a face, each log running `ext` mm past both corners (corner notching); `offset` shifts the
/// courses by half a pitch on alternate faces so the log ends interleave at the corners.
#[allow(clippy::too_many_arguments)]
pub fn log_texture(cfg: &Cfg, l: f64, z0: f64, z1: f64, ext: f64, offset: f64, r: f64, pitch: f64) -> Manifold {
    let mut parts = Vec::new();
    let mut z = z0 + r + offset;
    while z + r <= z1 + 0.01 {
        parts.push(cyl_x(0.4, z, r, -l / 2.0 - ext, l / 2.0 + ext, cfg.seg(20)));
        z += pitch;
    }
    union(&parts)
}

/// Open-topped log shell w x d, walls 0..hw (no floor): a frame T thick faced with round-log courses that run `ext` past every
/// corner, those on the side faces offset half a pitch (saddle-notched look).
pub fn log_walls(cfg: &Cfg, w: f64, d: f64, hw: f64, r: f64, pitch: f64, ext: f64) -> Manifold {
    let (hx, hy) = (w / 2.0, d / 2.0);
    let mut parts = vec![&bx(-hx, hx, -hy, hy, 0.0, hw) - &bx(-hx + T, hx - T, -hy + T, hy - T, -1.0, hw + 1.0)];
    for (face, l, off) in [("front", w, 0.0), ("right", d, pitch / 2.0), ("back", w, 0.0), ("left", d, pitch / 2.0)] {
        parts.push(on_face(&log_texture(cfg, l, 0.0, hw - 1.0, ext, off, r, pitch), face, w, d));
    }
    union(&parts)
}
