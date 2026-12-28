//! Parts shared by the Mountain Stone Town.
use crate::geom::{modulo, v, M3, V3};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, face_ops, hull, on_face, prism, prism_on, rod, sphere, union, Opening, T,
};
use crate::kits::village_walls::{gable_roof, opening_cut, opening_dress, shell};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::sync::Arc;

/// parapet breast height, merlon height above it
pub const BREAST: f64 = 5.0;
/// parapet breast height, merlon height above it
pub const MERLON: f64 = 4.5;
/// crenel width
pub const CW: f64 = 3.6;
/// usable half-extent of the 2x2 footprint
pub const HALF: f64 = 24.8;
/// gravel yard plate thickness
pub const PLATE: f64 = 1.4;

/// One rubble stone proud of the face by p, its face beveled so the edges read as rounded.
pub fn stone(xa: f64, xb: f64, za: f64, zb: f64, p: f64, y_back: f64) -> Manifold {
    if xb - xa < 0.6 || zb - za < 0.6 {
        return Manifold::empty();
    }
    let bev = (p * 0.55).min((xb - xa) * 0.25).min((zb - za) * 0.25).min(0.35);
    let body = bx(xa, xb, -p + bev, y_back, za, zb);
    let face = bx(xa + bev, xb - bev, -p, -p + 0.01, za + bev, zb - bev);
    hull(&[body, face])
}

/// Course heights of the corner quoins. Seeded per building so the two faces meeting at a
/// corner share the same rows and the long and short stones alternate round the corner.
pub fn quoin_rows(z0: f64, z1: f64, seed: i64) -> Vec<[f64; 2]> {
    let mut rng = Rng::new(seed as u64);
    let (mut rows, mut z) = (Vec::new(), z0);
    while z < z1 - 0.5 {
        let mut h = rng.uniform(4.6, 6.0);
        if z1 - z - h < 2.5 {
            h = z1 - z;
        }
        rows.push([z, z + h]);
        z += h;
    }
    rows
}

/// Dry-laid rubble face: unmortared courses of irregular stones with wide open joints, small
/// pinning stones in some joints, occasional through-stones standing further out, and large
/// alternating long-and-short corner quoins that wrap the corner (quoins=True).
pub fn drystone_texture(
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    parity: i64,
    quoins: bool,
    qseed: i64,
    q_long: f64,
    q_short: f64,
    gap: f64,
    proud: [f64; 2],
    course: [f64; 2],
    length: [f64; 2],
) -> Manifold {
    let mut stones: Vec<Manifold> = Vec::new();
    let qx = if quoins { q_long + gap } else { 0.0 };
    let (xa_lim, xb_lim) = (-l / 2.0 + qx, l / 2.0 - qx);
    let mut z = z0;
    while z < z1 - 0.8 {
        let mut ch = rng.uniform(course[0], course[1]).min(z1 - z);
        if z1 - z - ch < 1.8 {
            ch = z1 - z;
        }
        let mut x = xa_lim - rng.uniform(0.0, length[0]);
        while x < xb_lim {
            let ln = rng.uniform(length[0], length[1]);
            let (xa, xb) = (x.max(xa_lim), (x + ln).min(xb_lim));
            if xb - xa > 1.6 {
                let mut p = rng.uniform(proud[0], proud[1]);
                if rng.unit() < 0.06 {
                    // through-stone
                    p = proud[1] + 0.5;
                }
                // irregular bed and top lines
                let ta = rng.uniform(0.0, 0.45);
                let tb = rng.uniform(0.0, 0.45);
                stones.push(stone(xa + gap / 2.0, xb - gap / 2.0, z + gap / 2.0 + ta, z + ch - gap / 2.0 - tb, p, 0.3));
                // pinning stone in the joint
                if rng.unit() < 0.3 && x + ln < xb_lim - 1.0 && ch > 2.6 {
                    let pz = z + rng.uniform(0.8, ch - 1.8);
                    stones.push(stone(x + ln - 0.55, x + ln + 0.55, pz, pz + 1.1, proud[0] * 0.8, 0.3));
                }
            }
            x += ln;
        }
        z += ch;
    }
    if quoins {
        for (row, [za, zb]) in quoin_rows(z0, z1, qseed).into_iter().enumerate() {
            for s in [-1, 1] {
                let long = (row as i64 + parity + i64::from(s > 0)).rem_euclid(2) == 0;
                let ln = if long { q_long } else { q_short };
                let pq = proud[1] + 0.2;
                let xa: f64;
                let xb: f64;
                if s > 0 {
                    xa = l / 2.0 - ln;
                    xb = l / 2.0 + pq;
                } else {
                    xa = -l / 2.0 - pq;
                    xb = -l / 2.0 + ln;
                }
                stones.push(stone(
                    xa + gap / 2.0 * (s > 0) as i64 as f64,
                    xb - gap / 2.0 * (s < 0) as i64 as f64,
                    za + gap / 2.0,
                    zb - gap / 2.0,
                    pq,
                    0.3,
                ));
                // filler stone beside a short quoin
                if !long {
                    let [fa, fb] = if s > 0 {
                        [l / 2.0 - q_long - gap / 2.0, l / 2.0 - q_short - gap / 2.0]
                    } else {
                        [-l / 2.0 + q_short + gap / 2.0, -l / 2.0 + q_long + gap / 2.0]
                    };
                    stones.push(stone(
                        fa + gap / 2.0,
                        fb - gap / 2.0,
                        za + gap / 2.0 + 0.3,
                        zb - gap / 2.0 - 0.2,
                        proud[0] + 0.1,
                        0.3,
                    ));
                }
            }
        }
    }
    union(&stones)
}

/// Incised chevron band (an original geometric pattern) cut into a face at y_face: a zigzag of
/// V-grooves between two border lines. Returns the cutter.
pub fn rune_band(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, y_face: f64, pitch: f64) -> Manifold {
    let gw = cfg.pick(0.35, 0.55);
    let dep = cfg.pick(0.35, 0.45);
    let mut cuts = [z0 + 0.5, z1 - 0.5 - gw]
        .into_iter()
        .map(|z| bx(x0 + 0.6, x1 - 0.6, y_face - 1.0, y_face + dep, z, z + gw))
        .collect::<Vec<_>>();
    let zm = (z0 + z1) / 2.0;
    let hh = (z1 - z0) / 2.0 - 1.3;
    if hh > 0.4 {
        let ln = (pitch / 2.0).hypot(2.0 * hh);
        let ang = (2.0 * hh).atan2(pitch / 2.0).to_degrees();
        let mut x = x0 + 1.4;
        let mut k = 0;
        while x + pitch / 2.0 < x1 - 1.4 {
            let a = if i64::rem_euclid(k, 2) == 0 { ang } else { -ang };
            let g = bx(-ln / 2.0, ln / 2.0, y_face - 1.0, y_face + dep, -gw / 2.0, gw / 2.0).rotate(0.0, -a, 0.0);
            cuts.push(g.translate(x + pitch / 4.0, 0.0, zm));
            x += pitch / 2.0;
            k += 1;
        }
    }
    union(&cuts)
}

/// Window in a dry-stone wall dressed with laid stones instead of the kit's flat jamb boards:
/// alternating long-and-short jamb stones (one per course, both sides), a projecting sill stone
/// and a through-lintel running well past the jambs. o["carve"] cuts a chevron band in the lintel.
/// Mullion and transom as in the kit window.
pub fn drystone_window(cfg: &Cfg, o: &Opening, t: f64) -> Manifold {
    let (u_, z0, w, h) = (o.u, o.z0, o.w, o.h);
    let mf = cfg.min_feature().max(1.0);
    let cut = opening_cut(cfg, o, t);
    let bars = &union(&[
        bx(u_ - mf / 2.0, u_ + mf / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, z0, z0 + h),
        bx(u_ - w / 2.0, u_ + w / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, z0 + h * 0.55 - mf / 2.0, z0 + h * 0.55 + mf / 2.0),
    ]) ^ &cut;
    let mut parts = vec![bars, stone(u_ - w / 2.0 - 2.4, u_ + w / 2.0 + 2.4, z0 - 1.8, z0, 1.3, 0.3)];
    let mut lint = stone(u_ - w / 2.0 - 3.6, u_ + w / 2.0 + 3.6, z0 + h, z0 + h + 3.2, 1.1, 0.3);
    if o.carve {
        lint = diff(&lint, &[rune_band(cfg, u_ - w / 2.0 - 2.9, u_ + w / 2.0 + 2.9, z0 + h + 0.2, z0 + h + 3.0, -1.1, 3.0)]);
    }
    parts.push(lint);
    let n = ((h / 3.0).round_ties_even() as i64).max(2);
    let ch = h / n as f64;
    for i in 0..n {
        let wide = if i % 2 == 0 { 3.2 } else { 2.0 };
        let (za, zb) = (z0 + i as f64 * ch + 0.25, z0 + (i as f64 + 1.0) * ch - 0.25);
        parts.push(stone(u_ + w / 2.0, u_ + w / 2.0 + wide - 0.25, za, zb, 0.9, 0.3));
        parts.push(stone(u_ - w / 2.0 - wide + 0.25, u_ - w / 2.0, za, zb, 0.9, 0.3));
    }
    union(&parts)
}

/// Shell of thick dry-stone walls with large corner quoins; openings dressed in stone.
/// win_style="drystone" dresses windows with drystone_window (laid jambs, sill and through-lintel)
/// and clears the rubble back to a straight line beside them.
pub fn drystone_walls(
    cfg: &Cfg,
    w: f64,
    d_: f64,
    hw: f64,
    faces: &[(&str, Vec<Opening>)],
    rng: &mut Rng,
    qseed: i64,
    t: f64,
    floor: f64,
    win_style: &str,
) -> Manifold {
    let s = shell(w, d_, hw, t, floor, 0.0);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let ops = face_ops(&faces, face);
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let lc = ops.iter().map(|o| opening_cut(cfg, o, t)).collect::<Vec<_>>();
        let dry = ops.iter().map(|o| win_style == "drystone" && o.kind == "window").collect::<Vec<_>>();
        let grow = ops
            .iter()
            .zip(dry.iter().copied())
            .map(|(o, dr)| {
                if dr {
                    bx(o.u - o.w / 2.0 - 3.7, o.u + o.w / 2.0 + 3.7, -3.0, 1.0, o.z0 - 2.0, o.z0 + o.h + 3.4)
                } else {
                    bx(o.u - o.w / 2.0 - 2.4, o.u + o.w / 2.0 + 2.4, -3.0, 1.0, o.z0 - 1.2, o.z0 + o.h + 2.8)
                }
            })
            .collect::<Vec<_>>();
        let tex = diff(
            &drystone_texture(l, 0.0, hw, rng, (i % 2) as i64, true, qseed, 9.0, 5.5, 0.5, [0.3, 0.8], [2.2, 4.4], [3.5, 9.0]),
            &grow,
        );
        adds.push(on_face(&tex, face, w, d_));
        for (o, dr) in ops.iter().zip(dry.iter().copied()) {
            adds.push(on_face(&(if dr { drystone_window(cfg, o, t) } else { opening_dress(cfg, o, "stone", t) }), face, w, d_));
        }
        for c in &lc {
            cuts.push(on_face(c, face, w, d_));
        }
    }
    union(&[vec![diff(&s, &cuts)], adds].concat())
}

/// Dressed ridge stones along X: saddle blocks with a rounded back and splayed feet that sit
/// down over both slopes of a 45-degree roof whose upper surface meets at z_ridge.
/// joined=True: one continuous saddle with shallow joints at varied block lengths (4.5-7.5 mm),
/// so the ridge reads as a laid run of stones rather than a row of separate blocks.
pub fn ridge_stones(cfg: &Cfg, x0: f64, x1: f64, z_ridge: f64, block: f64, gap: f64, joined: bool, seed: i64) -> Manifold {
    if joined {
        let saddle =
            hull(&[bx(x0, x1, -3.3, 3.3, z_ridge - 3.4, z_ridge - 3.3), cyl_x(0.0, z_ridge - 0.3, 2.3, x0, x1, cfg.seg(40))]);
        let mut rng = Rng::new(seed as u64);
        let gw = cfg.pick(0.35, 0.5);
        let core = cyl_x(0.0, z_ridge - 0.3, 2.3 - cfg.pick(0.4, 0.5), x0 - 1.0, x1 + 1.0, cfg.seg(40));
        let mut joints: Vec<Manifold> = Vec::new();
        let mut x = x0 + rng.uniform(4.5, 7.5);
        while x < x1 - 3.0 {
            joints.push(&bx(x - gw / 2.0, x + gw / 2.0, -4.0, 4.0, z_ridge - 3.5, z_ridge + 3.0) - &core);
            x += rng.uniform(4.5, 7.5);
        }
        return diff(&saddle, &joints);
    }
    let mut out: Vec<Manifold> = Vec::new();
    let mut x = x0;
    while x < x1 - 0.5 {
        let xb = (x + block).min(x1);
        let foot = bx(
            x + gap / 2.0 * (x > x0) as i64 as f64,
            xb - gap / 2.0 * (xb < x1) as i64 as f64,
            -3.3,
            3.3,
            z_ridge - 3.4,
            z_ridge - 3.3,
        );
        let back = cyl_x(
            0.0,
            z_ridge - 0.3,
            2.3,
            x + gap / 2.0 * (x > x0) as i64 as f64,
            xb - gap / 2.0 * (xb < x1) as i64 as f64,
            cfg.seg(40),
        );
        out.push(hull(&[foot, back]));
        x = xb;
    }
    union(&out)
}

/// Squat dry-stone stack: plain core from z0, rubble texture above z_tex, a corbelled cap
/// course on a 45-degree underside and an open flue.
pub fn stone_chimney(x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z_tex: f64, z_top: f64, rng: &mut Rng, qseed: f64) -> Manifold {
    let core = bx(x0, x1, y0, y1, z0, z_top);
    let (lx, ly) = (x1 - x0, y1 - y0);
    let tex = vec![
        drystone_texture(
            lx,
            z_tex,
            z_top,
            rng,
            0,
            true,
            qseed as i64,
            (lx / 2.0 - 0.6).min(4.0),
            2.6,
            0.5,
            [0.25, 0.6],
            [2.0, 3.2],
            [2.4, 4.5],
        )
        .translate((x0 + x1) / 2.0, y0, 0.0),
        drystone_texture(
            lx,
            z_tex,
            z_top,
            rng,
            0,
            true,
            qseed as i64,
            (lx / 2.0 - 0.6).min(4.0),
            2.6,
            0.5,
            [0.25, 0.6],
            [2.0, 3.2],
            [2.4, 4.5],
        )
        .rotate(0.0, 0.0, 180.0)
        .translate((x0 + x1) / 2.0, y1, 0.0),
        drystone_texture(
            ly,
            z_tex,
            z_top,
            rng,
            1,
            true,
            qseed as i64,
            (lx / 2.0 - 0.6).min(4.0),
            2.6,
            0.5,
            [0.25, 0.6],
            [2.0, 3.2],
            [2.4, 4.5],
        )
        .rotate(0.0, 0.0, -90.0)
        .translate(x0, (y0 + y1) / 2.0, 0.0),
        drystone_texture(
            ly,
            z_tex,
            z_top,
            rng,
            1,
            true,
            qseed as i64,
            (lx / 2.0 - 0.6).min(4.0),
            2.6,
            0.5,
            [0.25, 0.6],
            [2.0, 3.2],
            [2.4, 4.5],
        )
        .rotate(0.0, 0.0, 90.0)
        .translate(x1, (y0 + y1) / 2.0, 0.0),
    ];
    let o = 1.0;
    let cap = hull(&[bx(x0, x1, y0, y1, z_top - o, z_top - o + 0.01), bx(x0 - o, x1 + o, y0 - o, y1 + o, z_top, z_top + 1.6)]);
    let flue = bx(x0 + 1.8, x1 - 1.8, y0 + 1.8, y1 - 1.8, z_top - 5.0, z_top + 3.0);
    diff(&union(&[vec![core, cap], tex].concat()), &[flue])
}

/// Removable slate gable roof (ridge along X) with dry-stone gables and dressed ridge stones.
/// chimney = (x0, x1, y0, y1): a squat stone stack in the roof piece, its foot at the lip bottom.
/// row: slate-row pitch along the slope (None = vkit default 2.6 mm; about 4.6 for stone slabs).
/// ridge_joined: continuous ridge with shallow joints (ridge_stones joined=True).
/// kind: "slate" or "slab" (heavy stone slabs, vkit roof_rows).
pub fn slate_roof(
    cfg: &Cfg,
    w: f64,
    d: f64,
    hw: f64,
    seed: i64,
    pitch: f64,
    chimney: Option<[f64; 4]>,
    oe: f64,
    og: f64,
    row: Option<f64>,
    ridge_joined: bool,
    kind: &str,
) -> Manifold {
    let (roof, info) =
        gable_roof(cfg, w, d, hw, &mut Rng::new((seed + 1) as u64), pitch, kind, oe, og, T, "none", None, None, 3.0, row);
    let (r_und, r_top) = (info.ridge_under, info.ridge_top);
    let tri = vec![[-d / 2.0, hw], [d / 2.0, hw], [0.0, r_und + 0.2]];
    let mut parts = vec![roof];
    for s in [-1, 1] {
        let xo = s as f64 * w / 2.0;
        let st = drystone_texture(
            d,
            hw,
            r_und,
            &mut Rng::new((seed + 20 + s) as u64),
            0,
            false,
            0,
            9.0,
            5.5,
            0.5,
            [0.3, 0.7],
            [2.2, 4.4],
            [3.5, 9.0],
        );
        let st = st.rotate(0.0, 0.0, if s < 0 { -90.0 } else { 90.0 }).translate(xo, 0.0, 0.0);
        parts.push(&st ^ &prism(&tri, xo - 1.2, xo + 1.2));
    }
    parts.push(ridge_stones(cfg, -(w / 2.0 + og), w / 2.0 + og, r_top + 0.4, 6.0, 0.35, ridge_joined, seed + 40));
    if let Some(chimney) = chimney {
        let [x0, x1, y0, y1] = chimney;
        parts.push(stone_chimney(x0, x1, y0, y1, hw - 3.0, r_top - 5.0, r_top + 5.5, &mut Rng::new((seed + 30) as u64), 5.0));
    }
    union(&parts)
}

/// Low lumpy boulder bedded in the gravel plate: a hull of jittered flattened spheres.
pub fn plate_boulder(cfg: &Cfg, x: f64, y: f64, r: f64, zg: f64, rng: &mut Rng) -> Manifold {
    let offsets =
        (0..5).map(|_| v(rng.normal(0.0, r * 0.3), rng.normal(0.0, r * 0.3), rng.normal(0.0, r * 0.3))).collect::<Vec<_>>();
    let pts = offsets
        .iter()
        .copied()
        .map(|o| {
            sphere(r * rng.uniform(0.55, 0.8), cfg.seg(20)).scale(1.0, 1.0, 0.6).translate(
                x + o[0],
                y + o[1],
                zg + 0.2 + o[2] * 0.5,
            )
        })
        .collect::<Vec<_>>();
    &hull(&pts) ^ &bx(x - 3.0 * r, x + 3.0 * r, y - 3.0 * r, y + 3.0 * r, zg - 0.5, 100.0)
}

/// Shallow diagonal pick marks on the dressed facade (cutters, facade-local).
pub fn tool_marks(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, rng: &mut Rng, skip: &[[f64; 4]]) -> Manifold {
    if cfg.fdm {
        return Manifold::empty();
    }
    let mut cuts: Vec<Manifold> = Vec::new();
    for z in arange(z0 + 1.5, z1 - 1.0, 2.6) {
        for x in arange(x0 + 1.0 + rng.uniform(0.0, 1.5), x1 - 1.0, 2.2) {
            if skip.iter().copied().any(|[a, b, c, e]| (a - 0.8 < x && x < b + 0.8) && (c - 0.8 < z && z < e + 0.8)) {
                continue;
            }
            let g = bx(-0.55, 0.55, -1.0, 0.12, -0.12, 0.12).rotate(0.0, rng.uniform(30.0, 50.0), 0.0);
            cuts.push(g.translate(x + rng.uniform(-0.3, 0.3), 0.0, z + rng.uniform(-0.4, 0.4)));
        }
    }
    union(&cuts)
}

pub fn flags(x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, size: f64) -> Manifold {
    let mut g: Vec<Manifold> = Vec::new();
    for y in arange(y0 + size, y1 - 1.0, size) {
        g.push(bx(x0, x1, y - 0.2, y + 0.2, z - 0.3, z + 0.1));
    }
    let ys = [arange(y0, y1 - 1.0, size), vec![y1]].concat();
    for (ya, yb) in ys.windows(2).map(|w| (w[0], w[1])) {
        for x in arange(x0 + rng.uniform(1.0, size), x1 - 1.0, size) {
            g.push(bx(x - 0.2, x + 0.2, ya, yb, z - 0.3, z + 0.1));
        }
    }
    union(&g)
}

pub fn barrel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let b = &cyl(x, y, z, r, h, cfg.seg(40)) + &cyl(x, y, z + h * 0.35, r + 0.25, h * 0.3, cfg.seg(40));
    let hoops = [z + 0.7, z + h - 1.5]
        .into_iter()
        .map(|zz| cyl(x, y, zz, r + 0.15, cfg.fdm_min(0.6, 1.0), cfg.seg(40)))
        .collect::<Vec<_>>();
    union(&[vec![b], hoops].concat())
}

/// Yard surface: coarse pebbly lumps with a fine grit.
pub fn gravel(cfg: &Cfg, seed: i64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let (n1, n2) = (Arc::new(Noise3::new(1.1, seed as u64)), Arc::new(Noise3::new(0.45, (seed + 1) as u64)));
    let grit = cfg.pick(0.12, 0.05);
    move |p: V3| 0.32 * n1.at(p) + grit * n2.at(p)
}

/// One foot bellows along X, nozzle at x1: a fixed bottom board, a top board hinged at the
/// nozzle end and raised at the back, the leather between them gathered in pleats, a foot cleat
/// on the top board and a tapered iron nozzle.
pub fn foot_bellows(cfg: &Cfg, x0: f64, x1: f64, yc: f64, z0: f64) -> Manifold {
    let wb = 5.2;
    let hb = cfg.fdm_min(0.9, 1.2);
    let bot = bx(x0, x1, yc - wb / 2.0, yc + wb / 2.0, z0, z0 + hb);
    // back end of the top board above the bottom one
    let lift = 4.6;
    let top = prism_on(
        &[[x0, z0 + hb + lift], [x1, z0 + hb + 0.4], [x1, z0 + 2.0 * hb + 0.4], [x0, z0 + 2.0 * hb + lift]],
        yc - wb / 2.0,
        yc + wb / 2.0,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        V3::splat(0.0),
    );
    // leather: a wedge slightly inset from the boards, with horizontal pleat grooves
    let mut leather = prism_on(
        &[[x0 + 0.8, z0 + hb - 0.05], [x1 - 0.3, z0 + hb - 0.05], [x1 - 0.3, z0 + hb + 0.45], [x0 + 0.8, z0 + hb + lift + 0.05]],
        yc - wb / 2.0 + 0.6,
        yc + wb / 2.0 - 0.6,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        V3::splat(0.0),
    );
    if !cfg.fdm {
        let mut pleats: Vec<Manifold> = Vec::new();
        for f in [0.33, 0.66] {
            let zc = z0 + hb + f * lift;
            pleats.push(
                &bx(x0 + 0.6, x1 - 4.0, yc - wb / 2.0, yc + wb / 2.0, zc - 0.17, zc + 0.17)
                    - &bx(x0 + 0.6 + 0.5, x1 - 4.0 + 1.0, yc - wb / 2.0 + 0.95, yc + wb / 2.0 - 0.95, zc - 1.0, zc + 1.0),
            );
        }
        leather = diff(&leather, &pleats);
    }
    let cleat =
        bx(x0 + 1.0, x0 + 2.4, yc - wb / 2.0 + 0.6, yc + wb / 2.0 - 0.6, z0 + 2.0 * hb + lift - 1.0, z0 + 2.0 * hb + lift + 0.9);
    // r 0.85: the two nozzles sit 1.6 mm apart, so at r 0.8 they touched along a line (#511)
    let nozzle = rod(v(x1 - 0.5, yc, z0 + hb + 0.6), v(x1 + 2.4, yc, z0 + hb + 0.6), cfg.fdm_min(0.85, 1.0), 16);
    union(&[bot, top, leather, cleat, nozzle])
}

/// Blind cross-shaped arrow loop in a dressed frame, face-local. Returns (frame, cut, clear),
/// clear being the area the rubble texture is removed from.
pub fn arrow_loop(cfg: &Cfg, u_: f64, z0: f64, h: f64) -> [Manifold; 3] {
    let w = cfg.pick(1.2, 1.5);
    let fw = 2.4;
    let clear = bx(u_ - fw - 0.6, u_ + fw + 0.6, -2.0, 0.0, z0 - 2.2, z0 + h + 2.4);
    // lintel
    let frame = union(&[
        stone(u_ - fw, u_ + fw, z0 - 1.8, z0 + h + 2.0, 0.6, 0.3),
        stone(u_ - fw - 0.5, u_ + fw + 0.5, z0 + h + 0.2, z0 + h + 2.2, 0.8, 0.3),
    ]);
    let zc = z0 + h * 0.55;
    // flared foot (the oillet), a short splay toward the bottom
    let cut = union(&[
        bx(u_ - w / 2.0, u_ + w / 2.0, -2.0, 1.8, z0, z0 + h),
        bx(u_ - 1.9, u_ + 1.9, -2.0, 1.8, zc - w / 2.0, zc + w / 2.0),
        bx(u_ - w, u_ + w, -2.0, 1.8, z0, z0 + cfg.pick(1.2, 1.5)),
    ]);
    [frame, cut, clear]
}

/// Place a face-local part (x along the face, y = 0 on the surface, proud toward -y) on one
/// face of the box x0..x1, y0..y1.
pub fn face_xf(m: &Manifold, face: &str, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let (xc, yc) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    if face == "front" {
        return m.translate(xc, y0, 0.0);
    }
    if face == "back" {
        return m.rotate(0.0, 0.0, 180.0).translate(xc, y1, 0.0);
    }
    if face == "right" {
        return m.rotate(0.0, 0.0, 90.0).translate(x1, yc, 0.0);
    }
    if face == "left" {
        return m.rotate(0.0, 0.0, -90.0).translate(x0, yc, 0.0);
    }
    panic!("ValueError(face)");
}

/// Cutters for k evenly spaced crenels in a parapet from zb (see crenellate).
pub fn crenel_cuts(x0: f64, x1: f64, y0: f64, y1: f64, zb: f64, k: i64, along: &str) -> Vec<Manifold> {
    let (zm, zt) = (zb + BREAST, zb + BREAST + MERLON);
    let [a0, a1] = if along == "x" { [x0, x1] } else { [y0, y1] };
    let l = a1 - a0;
    let mut cuts: Vec<Manifold> = Vec::new();
    for i in 0..k {
        let c = a0 + (i as f64 + 0.5) * l / k as f64;
        if along == "x" {
            cuts.push(bx(c - CW / 2.0, c + CW / 2.0, y0 - 1.0, y1 + 1.0, zm, zt + 1.0));
        } else {
            cuts.push(bx(x0 - 1.0, x1 + 1.0, c - CW / 2.0, c + CW / 2.0, zm, zt + 1.0));
        }
    }
    cuts
}

/// Parapet from zb with BREAST then merlons; k crenels spaced evenly so the ends finish in
/// half-merlons that meet the next parapet (or a tower face) as solid corners.
pub fn crenellate(x0: f64, x1: f64, y0: f64, y1: f64, zb: f64, k: i64, along: &str) -> Manifold {
    diff(&bx(x0, x1, y0, y1, zb, zb + BREAST + MERLON), &crenel_cuts(x0, x1, y0, y1, zb, k, along))
}

/// Flagstone joint grooves on a floor at height z: rows along x, staggered cross joints.
pub fn flag_joints(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z: f64,
    rng: &mut Rng,
    size: f64,
    skip: &[Manifold],
) -> Vec<Manifold> {
    let gw = cfg.pick(0.35, 0.55);
    let mut g: Vec<Manifold> = Vec::new();
    let ys = arange(y0 + size * rng.uniform(0.7, 1.0), y1 - 1.2, size);
    let edges = [vec![y0], ys.clone(), vec![y1]].concat();
    for y in ys.iter().copied() {
        g.push(bx(x0, x1, y - gw / 2.0, y + gw / 2.0, z - 0.35, z + 1.0));
    }
    for (ya, yb) in edges.windows(2).map(|w| (w[0], w[1])) {
        for x in arange(x0 + rng.uniform(1.5, size), x1 - 1.2, size * rng.uniform(0.9, 1.2)) {
            g.push(bx(x - gw / 2.0, x + gw / 2.0, ya, yb, z - 0.35, z + 1.0));
        }
    }
    if !skip.is_empty() {
        g.iter().map(|c| diff(c, &skip.to_vec())).collect::<Vec<_>>()
    } else {
        g
    }
}

/// rune_band whose border grooves sit on the band's edges (as notched arrises) instead of
/// 0.5 mm inside them, which would leave a thin strip along each edge. In FDM the chevrons'
/// sharp V tips would print as slivers, so the band is a row of sunk lozenges instead.
pub fn band_cut(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, y_face: f64, pitch: f64) -> Manifold {
    if !cfg.fdm {
        return rune_band(cfg, x0, x1, z0 - 0.5, z1 + 0.5, y_face, pitch);
    }
    let h = z1 - z0;
    // lozenge half-diagonal ~ a / sqrt(2) * sqrt(2)
    let a = (h * 0.62).min(2.6) / 2.0_f64.sqrt();
    let step = a * 2.0_f64.sqrt() + 1.4;
    let n = (((x1 - x0 - 1.4) / step).floor() as i64).max(1);
    let x = (x0 + x1) / 2.0 - (n as f64 - 1.0) * step / 2.0;
    let mut cuts: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let sq = bx(-a / 2.0, a / 2.0, y_face - 1.0, y_face + 0.45, -a / 2.0, a / 2.0).rotate(0.0, 45.0, 0.0);
        cuts.push(sq.translate(x + k as f64 * step, 0.0, (z0 + z1) / 2.0));
    }
    union(&cuts)
}

/// Yard plate over the whole footprint with a beveled edge and scattered gravel and small
/// stones on top (skipped over the boxes in holes, which are built on).
pub fn gravel_plate(cfg: &Cfg, rng: &mut Rng, holes: &[[f64; 4]]) -> Manifold {
    let base = hull(&[
        bx(-HALF, HALF, -HALF, HALF, 0.0, PLATE - 0.5),
        bx(-HALF + 0.5, HALF - 0.5, -HALF + 0.5, HALF - 0.5, PLATE - 0.01, PLATE),
    ]);
    let mut stones: Vec<Manifold> = Vec::new();
    let n = if !cfg.draft { 90 } else { 40 };
    let mut tries = 0.0;
    while (stones.len() as i64) < n && tries < 2000.0 {
        tries += 1.0;
        let (x, y) = (rng.uniform(-HALF + 2.0, HALF - 2.0), rng.uniform(-HALF + 2.0, HALF - 2.0));
        if holes.iter().copied().any(|[a, b, c, e]| (a - 1.5 < x && x < b + 1.5) && (c - 1.5 < y && y < e + 1.5)) {
            continue;
        }
        let r = rng.uniform(cfg.pick(0.6, 0.9), cfg.pick(1.4, 1.7));
        let h = rng.uniform(0.45, 0.8) * r;
        let st = sphere(1.0, 12).scale(r * rng.uniform(0.8, 1.3), r, h).rotate(0.0, 0.0, rng.uniform(0.0, 180.0));
        stones.push(st.translate(x, y, PLATE - 0.15));
    }
    union(&[vec![base], stones].concat())
}

/// Cutters for a door post: a sunk panel framing a vertical column of stacked lozenges and
/// tick marks (an original rune-like pattern), cut into the post face at y_face.
pub fn post_carving(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, y_face: f64) -> Vec<Manifold> {
    let gw = cfg.pick(0.35, 0.55);
    let dep = cfg.pick(0.35, 0.45);
    let xm = (x0 + x1) / 2.0;
    let mut cuts: Vec<Manifold> = Vec::new();
    // FDM: a single column of drilled dots (border grooves would leave thin fields)
    if cfg.fdm {
        let mut z = z0 + 2.0;
        while z < z1 - 1.5 {
            cuts.push(cyl_y(xm, z, 0.6, y_face - 1.0, y_face + dep, 16));
            z += 3.4;
        }
        return cuts.clone();
    }
    let ins = 0.5;
    // border grooves
    for xx in [x0 + ins, x1 - ins - gw] {
        cuts.push(bx(xx, xx + gw, y_face - 1.0, y_face + dep, z0 + ins, z1 - ins));
    }
    for zz in [z0 + ins, z1 - ins - gw] {
        cuts.push(bx(x0 + ins, x1 - ins, y_face - 1.0, y_face + dep, zz, zz + gw));
    }
    // FDM: a column of drilled dots inside the border instead of the lozenge chain
    if cfg.fdm {
        let mut z = z0 + 3.0;
        while z < z1 - 2.5 {
            cuts.push(cyl_y(xm, z, 0.6, y_face - 1.0, y_face + dep, 16));
            z += 3.4;
        }
        return cuts.clone();
    }
    // lozenges: two crossing grooves per cell, ticks between cells
    let half = (x1 - x0) / 2.0 - 1.3;
    let pitch = 5.4;
    let mut z = z0 + 1.6;
    let mut k = 0;
    while z + pitch < z1 - 1.2 {
        let zm = z + pitch / 2.0;
        let ln = half.hypot(pitch / 2.0);
        let ang = (pitch / 2.0).atan2(half).to_degrees();
        for sx in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                let g = bx(-ln / 2.0, ln / 2.0, y_face - 1.0, y_face + dep, -gw / 2.0, gw / 2.0).rotate(0.0, sx * sz * ang, 0.0);
                cuts.push(g.translate(xm + sx * half / 2.0, 0.0, zm + sz * pitch / 4.0));
            }
        }
        // dot in alternate lozenges
        if i64::rem_euclid(k, 2) == 0 {
            cuts.push(cyl_y(xm, zm, cfg.pick(0.5, 0.6), y_face - 1.0, y_face + dep, 16));
        }
        z += pitch;
        k += 1;
    }
    cuts
}

pub fn shrine_rod(a: [f64; 3], b: [f64; 3], r: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    hull(&[at(&sphere(r, 20), a), at(&sphere(r, 20), b)])
}

/// Hooded stone guardian standing in the niche, hands folded over a sword set point-down,
/// its back fused to the niche wall. Faces -Y.
pub fn statue(cfg: &Cfg, x: f64, y_back: f64, z0: f64) -> Manifold {
    let yb = y_back;
    let yc = yb - 2.4;
    let seg = cfg.seg(40);
    let plinth = bx(x - 3.2, x + 3.2, yc - 2.6, yb + 0.2, z0, z0 + 1.6);
    let robe = cone(x, yc, z0 + 1.6, 2.9, 2.0, 9.4, seg);
    let hem = cyl(x, yc, z0 + 1.6, 3.1, 0.8, seg);
    let chest = sphere(2.2, seg).scale(1.15, 0.9, 1.0).translate(x, yc, z0 + 10.8);
    let hood = sphere(1.75, seg).scale(1.0, 1.05, 1.15).translate(x, yc + 0.2, z0 + 13.3);
    let face = sphere(1.25, seg).translate(x, yc - 0.55, z0 + 13.0);
    // cowl edge over the face
    let brow = sphere(1.3, seg).scale(1.15, 0.7, 0.5).translate(x, yc - 0.9, z0 + 14.1);
    let head = union(&[hood, face, brow]);
    // cowl opening rim and shoulder cape
    let cape = cone(x, yc, z0 + 9.6, 2.7, 2.1, 1.6, seg);
    let arms = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            shrine_rod(
                [x + s * 2.0, yc - 0.2, z0 + 11.3],
                [x + s * 0.5, yc - 2.2, z0 + 8.4],
                (cfg.min_feature() / 2.0 + 0.2).max(0.85),
            )
        })
        .collect::<Vec<_>>();
    let hands = sphere(1.0, seg).scale(1.3, 0.9, 0.9).translate(x, yc - 2.4, z0 + 8.3);
    // sword: pommel over the hands, cross-guard, blade down the robe front to the plinth
    let bw = cfg.fdm_min(0.9, 1.1);
    let bt = cfg.fdm_min(0.8, 1.2);
    let blade = hull(&[
        bx(x - bw / 2.0 - 0.25, x + bw / 2.0 + 0.25, yc - 2.4 - bt, yc - 1.8, z0 + 6.6, z0 + 6.7),
        bx(x - bw / 2.0, x + bw / 2.0, yc - 2.4 - bt, yc - 1.8, z0 + 1.6, z0 + 1.7),
    ]);
    let guard = bx(x - 1.8, x + 1.8, yc - 2.4 - bt - 0.3, yc - 1.8, z0 + 6.6, z0 + 6.6 + cfg.fdm_min(0.8, 1.2));
    let pommel = sphere(0.6, 20).translate(x, yc - 2.8, z0 + 9.6);
    // fuse to niche wall
    let back = bx(x - 2.0, x + 2.0, yc, yb + 0.2, z0 + 1.6, z0 + 13.0);
    union(&[vec![plinth, robe, hem, chest, head, cape, hands, blade, guard, pommel, back], arms].concat())
}

/// Grain sack: a soft rounded body, a gathered neck with a tie and a tuft.
pub fn sack(cfg: &Cfg, x: f64, y: f64, z: f64, sx: f64, sy: f64, h: f64) -> Manifold {
    let body = hull(&[
        sphere(1.0, cfg.seg(20)).scale(sx / 2.0, sy / 2.0, 1.4).translate(x, y, z + 1.3),
        sphere(1.0, cfg.seg(20)).scale(sx / 2.0 * 0.85, sy / 2.0 * 0.85, 1.2).translate(x, y, z + h - 2.4),
    ]);
    let neck = cone(x, y, z + h - 1.6, 1.0, 0.8, 1.4, 16);
    let tie = cyl(x, y, z + h - 1.2, 1.25, cfg.fdm_min(0.6, 1.0), 16);
    let tuft = sphere(1.0, 16).scale(1.3, 1.1, 0.8).translate(x, y, z + h);
    union(&[body, neck, tie, tuft])
}

/// Woven basket: tapered tub with weave grooves and a rim band, optionally heaped with produce.
pub fn basket(
    cfg: &Cfg,
    x: f64,
    y: f64,
    z: f64,
    rng: &mut Rng,
    r: f64,
    h: f64,
    fill: Option<&dyn Fn(f64, f64, f64, &mut Rng) -> Manifold>,
) -> Manifold {
    let seg = cfg.seg(40);
    // stays above the minimum feature under the weave grooves
    let wall = cfg.pick(0.9, 1.4);
    let tub = diff(&cone(x, y, z, r * 0.82, r, h, seg), &[cone(x, y, z + wall, r * 0.82 - wall, r - wall, h + 1.0, seg)]);
    let gw = cfg.pick(0.3, 0.5);
    let grooves = arange(z + 0.9, z + h - 0.6, cfg.pick(0.9, 1.6))
        .into_iter()
        .map(|zz| {
            &cyl(x, y, zz, r + 1.0, gw, seg) - &cyl(x, y, zz - 1.0, r * 0.82 + (r - r * 0.82) * (zz - z) / h - 0.25, 3.0, seg)
        })
        .collect::<Vec<_>>();
    let tub = diff(&tub, &grooves);
    let rh = cfg.pick(0.8, 1.3);
    let rim = diff(&cyl(x, y, z + h - rh + 0.2, r + 0.25, rh, seg), &[cyl(x, y, z + h - 2.0, r - wall, 4.0, seg)]);
    let mut parts = vec![tub, rim];
    if let Some(fill) = fill {
        parts.push(cone(x, y, z + wall - 0.1, r * 0.82 - wall + 0.2, r - wall + 0.2, h - wall - 0.4, seg));
        for k in 0..3 {
            let a = (120.0 * k as f64 + 30.0).to_radians();
            parts.push(fill(x + a.cos() * r * 0.42, y + a.sin() * r * 0.42, z + h - 1.8, rng));
        }
    }
    union(&parts)
}

/// Iron fire basket (cresset): a dished pan, six bars flaring up to a top ring, filled with
/// split logs laid crosswise, unlit and ready to fire.
pub fn fire_basket(cfg: &Cfg, cx: f64, cy: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let rb = cfg.pick(cfg.r_haft(0.45), 0.65);
    let (r0, r1, h) = (2.4, 3.6, 5.0);
    let pan = cone(cx, cy, z0, r0 - 0.6, r0, 1.2, cfg.seg(40));
    let mut bars: Vec<Manifold> = Vec::new();
    for k in 0..6 {
        let a = (30.0 + 60.0 * k as f64).to_radians();
        bars.push(rod(
            v(cx + r0 * a.cos(), cy + r0 * a.sin(), z0 + 0.6),
            v(cx + r1 * a.cos(), cy + r1 * a.sin(), z0 + h),
            rb,
            12,
        ));
        // curled finial
        bars.push(rod(
            v(cx + r1 * a.cos(), cy + r1 * a.sin(), z0 + h),
            v(cx + (r1 + 0.9) * a.cos(), cy + (r1 + 0.9) * a.sin(), z0 + h + 1.4),
            rb,
            12,
        ));
    }
    let ring_w = cfg.fdm_min(0.7, 1.0);
    let rw = cfg.pick(0.4, 0.7);
    let ring = &cyl(cx, cy, z0 + h - 0.8, r1 + rw, ring_w, cfg.seg(48)) - &cyl(cx, cy, z0 + h - 2.0, r1 - rw, 4.0, cfg.seg(48));
    let mid = &cyl(cx, cy, z0 + h * 0.45 - 0.35, r0 + (r1 - r0) * 0.45 + rw, ring_w, cfg.seg(48))
        - &cyl(cx, cy, z0, r0 + (r1 - r0) * 0.45 - rw, h, cfg.seg(48));
    let mut logs: Vec<Manifold> = Vec::new();
    let lr = 0.75;
    for layer in 0..4 {
        let zc = z0 + 1.2 + lr + layer as f64 * (2.0 * lr - 0.25);
        let span = r0 + (r1 - r0) * (zc - z0) / h - 0.4;
        let ang = 90.0 * modulo(layer as f64, 2.0) + rng.uniform(-12.0, 12.0);
        for off in [-1.0, 1.0] {
            let d = v(ang.to_radians().cos(), ang.to_radians().sin(), 0.0);
            let n = v(-d[1], d[0], 0.0);
            let c = v(cx, cy, zc) + n * off * 1.0;
            logs.push(rod(c - d * span, c + d * span, lr * rng.uniform(0.9, 1.0), 16));
        }
    }
    let kindling = (0..4)
        .map(|_| {
            rod(
                v(cx + rng.uniform(-1.0, 1.0), cy + rng.uniform(-1.0, 1.0), z0 + h - 0.3),
                v(cx + rng.uniform(-1.5, 1.5), cy + rng.uniform(-1.5, 1.5), z0 + h + 1.8),
                rb,
                10,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![pan, ring, mid], bars, logs, kindling].concat())
}
