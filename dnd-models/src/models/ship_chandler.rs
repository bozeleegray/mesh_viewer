//! Ship Chandler (#1740), Small NPC, 25 mm base: a gnome woman half buried in the goods for one voyage. A double block
//! rides in the crook of her right arm, its tackle running down to the hook block on the deck; one coil of rope hangs
//! across her chest, another from the left shoulder. The left hand lifts a lantern to look for whatever is still
//! missing, a short pipe between her teeth. Headscarf, braid, rolled sleeves, a long coat with stuffed pockets.
//! Base: caulked deck boards, the order list unrolled over them, an anchor leaning on a keg, stacked tins with a gull.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::human::grip_ops;
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const FLOOR: f64 = 0.35;
const SIDES: [f64; 2] = [-1.0, 1.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![deck(h, r_top)];
    let z0 = h + FLOOR;
    tins(cfg, z0, &mut o);
    keg_and_anchor(cfg, z0, &mut o);
    list(cfg, z0, &mut o);
    chandler(cfg, z0, &mut o);
    Ok(finish(cfg, DIAM, 0.1, cfg.pick(0.04, 0.12), &o)?.into())
}

// ---------------------------------------------------------------- shared parts
/// Laid rope along a line: three strands wound round it (one thick strand on FDM).
fn rope(cfg: &Cfg, line: &[V3], r: f64, o: &mut Vec<Op>) {
    let r = cfg.pick(r, r.max(0.5));
    if cfg.fdm {
        return o.push(add(Tube::new(line, &vec![r; line.len()], true), 0.05));
    }
    // even steps along the line
    let mut run = vec![0.0];
    for w in line.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).len());
    }
    let total = run[run.len() - 1];
    let n = (total / 0.3).ceil() as usize + 1;
    let axis: Vec<f64> = linspace(0.0, total, n).collect();
    let p: Vec<V3> = axis.iter().map(|&s| V3(std::array::from_fn(|k| crate::geom::interp(s, &run, &line.iter().map(|q| q[k]).collect::<Vec<_>>())))).collect();
    o.push(add(Tube::new(&p, &vec![0.72 * r; n], true), 0.04));
    for k in 0..3 {
        let strand: Vec<V3> = (0..n).map(|i| {
            let d = p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)];
            let m = basis(d, v(0.31, 0.22, 0.93));
            let a = axis[i] * 0.76 / r + k as f64 * TAU / 3.0;
            p[i] + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.5 * r)
        }).collect();
        o.push(add(Tube::new(&strand, &vec![0.52 * r; n], true), 0.02));
    }
}

/// Ship's block: wooden cheeks along z with `n` sheaves between them, an iron strap over the outer cheeks, a pin.
/// The sheaves turn round x, so the slots are seen from -y.
fn block(cfg: &Cfg, l: &Local, n: usize, o: &mut Vec<Op>) {
    let (pitch, cheek) = (cfg.pick(1.0, 1.2), cfg.pick(0.29, 0.38));
    let half = n as f64 * pitch / 2.0;
    for i in 0..=n {
        let x0 = i as f64 * pitch - half;
        let k = *l;
        let e = v(cheek + 0.2, 1.8, 2.4) * l.s;
        let c = l.p(x0, 0.0, 0.0);
        let e = l.r.extent(e);
        o.push(add(Func(move |p: V3| {
            let q = k.local(p);
            smax(((q[1] / 1.5).hypot(q[2] / 2.1) - 1.0) * 1.45, (q[0] - x0).abs() - cheek, 0.12) * k.s
        }, c - e, c + e), 0.02));
    }
    for i in 0..n {
        let x = (i as f64 + 0.5) * pitch - half;
        let w = pitch / 2.0;
        o.push(add(l.disc([x - w, 0.0, 0.0], [x + w, 0.0, 0.0], 1.08, 1.08, 0.05), 0.02));
    }
    let out = half + cheek;
    for z in SIDES {
        // the heads that hold the cheeks together
        o.push(add(l.cuboid([0.0, 0.0, z * 1.6], [half, 0.62, 0.3], 0.1), 0.05));
    }
    for s in SIDES {
        o.push(add(l.cuboid([s * out, 0.0, 0.1], [0.14, 0.36, 2.15], 0.06), 0.02)); // strap
        o.push(add(l.disc([s * (out - 0.1), 0.0, 0.0], [s * (out + 0.34), 0.0, 0.0], 0.52, 0.46, 0.08), 0.03)); // pin
        for z in [-1.35, 1.35] {
            o.push(add(l.sphere([s * (out + 0.12), 0.0, z], cfg.pick(0.2, 0.28)), 0.03));
        }
    }
    o.push(add(l.cuboid([0.0, 0.0, 2.2], [out + 0.12, 0.38, 0.2], 0.08), 0.03));
}

/// Hook standing on a swivel at the head of a block.
fn hook(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let r = cfg.pick(0.34, 0.46);
    o.push(add(l.disc([0.0, 0.0, 2.2], [0.0, 0.0, 2.85], 0.5, 0.42, 0.08), 0.04));
    let p = [[0.0, 0.0, 2.7], [0.0, 0.2, 3.3], [0.0, 0.85, 3.9], [0.0, 0.45, 4.75], [0.0, -0.4, 4.75], [0.0, -0.8, 4.15]];
    o.push(add(l.vine(&p, &[r, r * 1.05, r * 1.25, r * 1.25, r, cfg.pick(0.22, 0.4)]), 0.05));
}

// ---------------------------------------------------------------- base
/// Deck boards with pitch standing in the seams, butts, and pairs of treenails.
fn deck(h: f64, r_top: f64) -> Op {
    let (n1, n2) = (Noise2::new(1.0, 1740), Noise2::new(3.0, 1741));
    let (sn, cs) = (-9f64).to_radians().sin_cos();
    ground(h, r_top, 0.9, move |x, y| {
        let (b, a) = (x * cs + y * sn, -x * sn + y * cs);
        const W: f64 = 2.3;
        let i = (b / W).floor();
        let b0 = b - (i + 0.5) * W;
        let a0 = modulo(a + 4.7 * (i * 2.4).sin(), 12.0) - 6.0;
        let gap = (W / 2.0 - b0.abs()).min(6.0 - a0.abs());
        let grain = 0.04 * n1.at(b * 3.4, a * 0.35 + i * 7.0) + 0.025 * (b0 * 10.0 + 1.5 * n2.at(i * 4.0, a * 0.6)).sin();
        let nail = bump((6.0 - a0.abs() - 0.6).hypot(b0.abs() - 0.6), 0.36) * 0.16;
        // the seam: a groove with a bead of pitch in it
        FLOOR + 0.05 * (i * 5.1).sin() + grain + nail - 0.42 * bump(gap, 0.4) + 0.14 * bump(gap, 0.16)
    })
}

/// Tins of ship's biscuit in three tiers, and the gull that has found them.
fn tins(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let tin = |c: V3, turn: f64, r: f64, tall: f64, o: &mut Vec<Op>| {
        let l = Local::new(c, rot(0.0, 0.0, turn), 1.0);
        o.push(add(l.disc([0.0, 0.0, -0.15], [0.0, 0.0, tall], r, r, 0.08), 0.02));
        for z in [0.18, tall - 0.12] {
            o.push(add(Ring(l.p(0.0, 0.0, z), UP, r - 0.12, cfg.pick(0.27, 0.36)), 0.03));
        }
        // label with a raised mark, wrapped round the tin
        let f = Func(move |p: V3| {
            let q = l.local(p);
            let a = q[0].atan2(-q[1]);
            let (u, w) = (a * r, q[2] - tall / 2.0);
            let mark = 0.12 * bump((u.abs() + w.abs()) - 0.22, 0.2);
            (q[0].hypot(q[1]) - r - 0.12 - mark).max(r - 0.3 - q[0].hypot(q[1])).max(u.abs() - 0.85).max(w.abs() - tall * 0.27) * 0.8
        }, c - v(r + 0.5, r + 0.5, 0.2), c + v(r + 0.5, r + 0.5, tall + 0.2));
        o.push(add(f, 0.02));
    };
    tin(v(-7.7, 1.7, z0), -40.0, 1.5, 2.0, o);
    tin(v(-7.1, 5.0, z0), -25.0, 1.55, 2.0, o);
    tin(v(-4.2, 7.3, z0), 5.0, 1.5, 2.0, o);
    tin(v(-7.35, 3.5, z0 + 1.95), -50.0, 1.4, 1.8, o);
    tin(v(-5.2, 6.1, z0 + 1.95), -8.0, 1.4, 1.8, o);
    tin(v(-6.3, 4.8, z0 + 3.7), -28.0, 1.35, 1.6, o);
    // the gull, head turned toward the pipe smoke
    let g = Local::new(v(-6.3, 4.8, z0 + 5.3), rot(0.0, 0.0, 25.0), cfg.pick(1.0, 1.08));
    for s in SIDES {
        o.push(add(g.cone([s * 0.4, 0.0, -0.1], [s * 0.38, 0.05, 0.9], cfg.pick(0.24, 0.4), 0.34), 0.06));
        o.push(add(g.ell([s * 0.42, -0.3, 0.02], [0.32, 0.55, 0.2]), 0.05));
    }
    o.push(add(g.ell_r([0.0, 0.2, 1.45], [0.98, 1.6, 0.92], rot(-18.0, 0.0, 0.0)), 0.08));
    o.push(add(g.cone([0.0, -0.9, 1.9], [0.1, -1.15, 2.85], 0.68, 0.56), 0.25));
    o.push(add(g.sphere([0.12, -1.2, 3.0], 0.68), 0.12));
    o.push(add(g.vine(&[[0.12, -1.6, 2.98], [0.18, -2.25, 2.92], [0.2, -2.55, 2.65]], &[0.34, 0.27, cfg.pick(0.2, 0.36)]), 0.06));
    for s in SIDES {
        o.push(sub(g.sphere([0.12 + s * 0.52, -1.58, 3.12], 0.13), 0.03));
        // folded wing, the long feathers crossed over the tail
        o.push(add(g.ell_r([s * 0.82, 0.35, 1.55], [0.34, 1.35, 0.72], rot(-16.0, 0.0, s * -8.0)), 0.06));
        for (k, z) in [0.0, 0.35, 0.7].into_iter().enumerate() {
            let t = k as f64;
            o.push(add(g.vine(&[[s * 1.0, 0.0 + 0.3 * t, 1.15 + z], [s * 0.85, 1.4, 0.95 + z * 0.8], [s * 0.25, 2.5 - 0.35 * t, 0.85 + z * 0.6]], &[0.25, 0.3, cfg.pick(0.24, 0.4)]), 0.05));
        }
    }
    o.push(add(g.cuboid_r([0.0, 1.9, 0.95], [0.5, 0.75, 0.2], 0.12, rot(-14.0, 0.0, 0.0)), 0.15));
}

/// Tarred keg behind her left side, and the small anchor that leans on it.
fn keg_and_anchor(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let c = v(5.6, 5.6, z0);
    let staves = move |p: V3| {
        let (q, z) = (p - c, p[2] - z0);
        let r = q[0].hypot(q[1]);
        let a = q[1].atan2(q[0]);
        let seam = 0.1 * bump(modulo(a / TAU * 14.0, 1.0) - 0.5, 0.12);
        let w = 1.8 + 0.4 * (1.0 - ((z - 2.3) / 2.4).powi(2)).max(0.0);
        let lid = 4.7 - 0.3 * step(w - 0.68, w - 0.85, r);
        smax((r - w + seam) * 0.95, (z - lid).max(-0.2 - z), 0.06)
    };
    o.push(add(Func(staves, c - v(2.6, 2.6, 0.3), c + v(2.6, 2.6, 5.0)), 0.0));
    for z in [0.55, 1.45, 3.2, 4.1] {
        let w = 1.8 + 0.4 * (1.0 - ((z - 2.3) / 2.4_f64).powi(2));
        o.push(add(Ring(c + UP * z, UP, w - 0.02, cfg.pick(0.18, 0.25)), 0.02));
    }
    o.push(add(Cone(c + v(0.5, -0.3, 4.2), c + v(0.5, -0.3, 4.8), 0.4, 0.34), 0.03)); // bung

    // anchor: shank from the crown on the deck to the keg's rim
    let (a, b) = (v(7.0, -3.7, z0 + 0.35), v(6.5, 3.3, z0 + 5.1));
    let d = (b - a).unit();
    let l = Local::new(a, basis(d, v(-1.0, 0.0, 0.0)), 1.0); // z along the shank, y across it: the plane of the arms
    let len = (b - a).len() + 0.5;
    o.push(add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, len], cfg.pick(0.5, 0.6), cfg.pick(0.38, 0.5)), 0.05));
    for s in SIDES {
        o.push(add(l.vine(&[[0.0, 0.0, -0.05], [0.0, s * 1.2, 0.3], [0.0, s * 2.15, 1.05], [0.0, s * 2.6, 2.0]], &[0.55, 0.48, 0.4, cfg.pick(0.3, 0.42)]), 0.12));
        // fluke: a palm on the inner side of the arm
        let f = Local::new(l.p(0.0, s * 2.2, 1.35), l.r * rot(s * -28.0, 0.0, 0.0), 1.0);
        let c = f.c;
        o.push(add(Func(move |p: V3| {
            let q = f.local(p);
            // heart shape: broad at the foot, a point at the bill
            smax((q[0].abs() * 0.86 + q[2] * 0.5 - 0.62).max(-0.75 - q[2]), q[1].abs() - 0.34, 0.12)
        }, c - V3::splat(1.7), c + V3::splat(1.7)), 0.06));
    }
    // stock through the head of the shank, square to the arms
    let zs = len - 1.7;
    o.push(add(l.cone([-1.9, 0.0, zs], [1.9, 0.0, zs], cfg.pick(0.34, 0.46), cfg.pick(0.34, 0.46)), 0.05));
    for s in SIDES {
        o.push(add(l.sphere([s * 1.95, 0.0, zs], 0.55), 0.04));
    }
    o.push(add(l.disc([0.0, 0.0, zs - 0.5], [0.0, 0.0, zs + 0.5], 0.62, 0.62, 0.1), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, len + 0.75), l.dir(1.0, 0.2, 0.0), 0.85, cfg.pick(0.27, 0.4)), 0.05));
}

/// The order list, unrolled over the boards, lines written on it; its end is still a roll.
fn list(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(1.6, -7.2, z0), rot(0.0, 0.0, -14.0), 1.0);
    let fdm = cfg.fdm;
    let e = v(2.4, 3.2, 0.9);
    let sheet = move |p: V3| {
        let q = l.local(p);
        let wave = 0.12 + 0.12 * (1.6 * q[1] + 0.5).sin() + 0.1 * (q[0].abs() / 1.3).powi(3);
        // lines of writing, each with a tick in front of it
        let row = modulo(q[1] + 0.1, 0.72) - 0.36;
        let end = 0.95 - 0.35 * (3.1 * (q[1] / 0.72).floor()).sin().abs();
        let ink = if fdm { 0.0 } else { 0.13 * bump(row, 0.15) * step(0.08, 0.0, q[0] - end) * step(0.08, 0.0, -1.0 - q[0]) * step(0.05, 0.12, (q[0] + 0.62).abs()) };
        (q[2] - wave - 0.2 + ink).max(-0.4 - q[2]).max(q[0].abs() - 1.3).max(q[1].abs() - 2.6) * 0.8
    };
    o.push(add(Func(sheet, l.c - v(e[0], e[1], 0.5), l.c + e), 0.02));
    let roll = |y: f64, r: f64, o: &mut Vec<Op>| {
        o.push(add(l.disc([-1.32, y, r * 0.8], [1.32, y, r * 0.8], r, r, 0.06), 0.05));
        if !fdm {
            for s in SIDES {
                o.push(sub(Ring(l.p(s * 1.34, y, r * 0.8), l.dir(1.0, 0.0, 0.0), r * 0.5, 0.09), 0.02));
            }
        }
    };
    roll(-2.6, 0.58, o);
    roll(2.6, 0.45, o);
}

// ---------------------------------------------------------------- the chandler
fn chandler(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    // leaning to her left, away from the weight of the block
    let rows = [
        (2.1, 3.05, 2.75, -0.1, 1.75), (3.4, 2.8, 2.5, 0.0, 1.7), (5.0, 2.45, 2.15, 0.1, 1.6), (6.1, 2.15, 1.85, 0.2, 1.5),
        (7.5, 2.35, 2.0, 0.4, 1.35), (8.7, 2.1, 1.65, 0.6, 1.25), (9.5, 1.6, 1.3, 0.7, 1.2), (10.2, 0.95, 0.95, 0.75, 1.1),
    ];
    let shape = Profile(rows.iter().map(|&(z, a, b, x, y)| [z0 + z, a, b, x, y]).collect());
    let mut b: Vec<Op> = Vec::new();
    legs(cfg, z0, &mut b);
    let (lo, hi) = shape.bbox(0.9);
    let s = shape.clone();
    let coat = move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let low = step(5.9, 2.2, z);
        let folds = low * (0.24 * (7.0 * a + 0.9 * (2.0 * a).sin()).sin() + 0.08 * (13.0 * a + 1.0).sin());
        let gathers = 0.06 * bump(z - 6.9, 0.9) * (17.0 * a).sin();
        // the front closes to her left, and the skirt of the coat parts below the belt
        let over = 0.16 * step(-0.02, 0.05, a + 0.1) * step(0.6, 0.35, a);
        let part = 1.9 * bump(a + 0.12, 0.3 * low) * low;
        let hem = 2.35 + 0.12 * (3.0 * a).sin() + 0.5 * bump(a + 0.12, 0.6);
        smax((r - rc - folds - gathers - over) * 0.8, (hem - z).max(z - 10.2).max(if low > 0.05 { r - rc + part - 0.5 } else { -0.6 }), 0.2)
    };
    b.push(add(Func(coat, lo, hi), 0.0));
    // turned-up hem, belt with a buckle
    let s = shape.clone();
    b.push(add(Func(move |p: V3| {
        let (_, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0 - 6.0;
        smax(r - rc - 0.28, z.abs() - 0.36, 0.08) * 0.9
    }, lo, hi), 0.02));
    let probe = Field::from_ops(&b, cfg.vox(0.16), 0.8);
    let spot = |deg: f64, z: f64| {
        let (c, d) = shape.ray(deg, z0 + z);
        on(&probe, c, d, 5.0).map(|(p, n)| Local::new(p, basis(UP, -n), 1.0)) // -y is outward
    };
    o.extend(b);
    let nail = cfg.pick(0.2, 0.3);
    if let Some(l) = spot(4.0, 6.0) {
        o.push(add(l.cuboid([0.0, -0.08, 0.0], [0.62, 0.2, 0.52], 0.1), 0.02));
        o.push(sub(l.cuboid([0.0, -0.32, 0.0], [0.32, 0.16, 0.24], 0.04), 0.02));
        o.push(add(l.cone([-0.35, -0.2, 0.0], [0.3, -0.2, 0.0], 0.12, 0.12), 0.02));
    }
    for z in [7.0, 7.9, 8.75] {
        if let Some(l) = spot(3.0, z) {
            o.push(add(l.disc([0.0, 0.1, 0.0], [0.0, -0.16, 0.0], cfg.pick(0.3, 0.36), 0.26, 0.05), 0.02));
        }
    }
    // pockets all round the skirt, every one stuffed
    for (i, (deg, z)) in [(38.0, 4.15), (-42.0, 4.0), (88.0, 4.2), (-95.0, 4.1), (140.0, 4.2), (-145.0, 4.2)].into_iter().enumerate() {
        let Some(l) = spot(deg, z) else { continue };
        o.push(add(l.cuboid([0.0, 0.05, 0.0], [0.86, 0.36, 0.78], 0.18), 0.06));
        o.push(add(l.cuboid([0.0, -0.05, 0.72], [0.92, 0.36, 0.16], 0.1), 0.03)); // bound edge
        if !cfg.fdm {
            for s in SIDES {
                o.push(add(l.sphere([s * 0.72, -0.36, 0.72], nail * 0.8), 0.02)); // rivets
            }
        }
        match i {
            0 => {
                // a bundle of candles, wicks up
                for (x, t) in [(-0.45, 1.5), (0.05, 1.8), (0.5, 1.4)] {
                    o.push(add(l.disc([x, -0.12, 0.3], [x, -0.18, t], cfg.pick(0.27, 0.36), cfg.pick(0.27, 0.36), 0.06), 0.02));
                    if !cfg.fdm {
                        o.push(add(l.cone([x, -0.18, t - 0.1], [x + 0.06, -0.18, t + 0.22], 0.13, 0.12), 0.02));
                    }
                }
            }
            1 => {
                // a tar brush, bristles up
                o.push(add(l.cone([0.0, -0.1, 0.4], [0.05, -0.25, 1.4], 0.26, 0.26), 0.03));
                o.push(add(l.cuboid([0.06, -0.3, 1.65], [0.42, 0.28, 0.32], 0.1), 0.04));
            }
            2 | 4 => o.push(add(l.vine(&[[-0.3, -0.05, 0.5], [-0.25, -0.15, 1.2], [0.3, -0.2, 1.35], [0.35, -0.1, 0.6]], &[cfg.pick(0.24, 0.38)]), 0.04)), // a loop of line
            3 => {
                o.push(add(l.cuboid([0.1, -0.1, 1.0], [0.55, 0.22, 0.5], 0.06), 0.03)); // a tally book
            }
            _ => o.push(add(l.ell([0.0, -0.1, 0.9], [0.65, 0.35, 0.4]), 0.05)), // a rag
        }
    }
    // the first coil: over the right shoulder, across the chest to the left hip
    for k in 0..cfg.choose(3, 2) {
        let off = (k as f64 - cfg.pick(1.0, 0.5)) * cfg.pick(0.62, 0.95);
        let line: Vec<V3> = linspace(-180.0, 180.0, 49).map(|deg: f64| {
            let a = deg.to_radians();
            let z = 7.55 - 2.0 * a.sin() + off * (0.8 + 0.2 * a.cos().abs()) + 0.12 * (3.0 * a + k as f64).sin();
            let (c, d) = shape.ray(deg, z0 + z);
            let r = shape.polar(c[0] + d[0], c[1] + d[1], c[2]).2;
            c + d * (r + 0.42 + 0.25 * bump(k as f64 - 1.0, 0.5))
        }).collect();
        rope(cfg, &line, 0.42, o);
    }
    // the second coil hangs from the left shoulder, the arm through it
    let c = at(3.05, 1.35, 7.75);
    let m = basis(v(1.0, -0.12, 0.22), UP);
    for k in 0..cfg.choose(4, 3) {
        let t = k as f64;
        let (r, x) = (1.95 + 0.14 * (2.3 * t).sin(), cfg.pick(0.62, 0.8) * (t - 0.6));
        let line: Vec<V3> = linspace(0.0, TAU, 37).map(|a| c + m.0[2] * (x + 0.12 * (2.0 * a + t).sin()) + m.0[0] * (r * a.cos()) + m.0[1] * (1.12 * r * a.sin())).collect();
        rope(cfg, &line, 0.42, o);
    }
    // two turns that hold the coil together
    for a in [-1.35, -1.75_f64] {
        let q = c + m.0[2] * 0.6 + m.0[0] * (1.95 * a.cos()) + m.0[1] * (1.12 * 1.95 * a.sin());
        let t = (m.0[0] * -a.sin() + m.0[1] * a.cos()).unit();
        let u = m.0[2].cross(t).unit();
        let line: Vec<V3> = linspace(0.0, TAU, 21).map(|b| q + m.0[2] * (1.35 * b.cos()) + u * (0.62 * b.sin())).collect();
        o.push(add(Tube::new(&line, &vec![cfg.pick(0.24, 0.36); 21], true), 0.04));
    }

    let head = Local::new(at(1.05, 0.55, 11.85), rot(-3.0, 6.0, 24.0), 1.04);
    // neck in a standing collar
    o.push(add(Cone(at(0.75, 1.1, 9.4), head.p(0.0, 0.5, -1.2), 0.98, 0.85), 0.2));
    let k = Local::new(at(0.78, 1.0, 10.0), rot(-6.0, 6.0, 8.0), 1.0);
    let collar: Vec<V3> = linspace(-150.0, 150.0, 25).map(|t: f64| k.p(1.22 * t.to_radians().sin(), 1.15 * t.to_radians().cos(), 0.1 + 0.3 * t.to_radians().cos())).collect();
    o.push(add(Tube::new(&collar, &[cfg.pick(0.4, 0.46); 25], true), 0.08));
    face(cfg, &head, o);
    scarf(cfg, &head, z0, o);
    load_arm(cfg, z0, o);
    lantern_arm(cfg, z0, o);
}

/// Breeches and sea boots with turned-down tops; the left foot a step forward.
fn legs(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    for (hip, ankle, dir) in [(at(-1.2, 1.8, 3.8), at(-1.75, 1.9, 0.95), v(-0.45, -1.0, 0.0)), (at(1.1, 1.6, 3.8), at(1.6, -0.1, 0.95), v(0.35, -1.0, 0.0))] {
        o.push(add(Cone(hip, ankle, 1.3, 0.95), 0.2));
        let d = (ankle - hip).unit();
        let top = hip + (ankle - hip) * 0.55;
        o.push(add(disc(top - d * 0.35, top + d * 0.3, 1.32, 1.22, 0.16), 0.03));
        let f = Local::new(v(ankle[0], ankle[1], z0), basis(UP, -dir), 1.0);
        o.push(add(f.ell([0.0, -0.85, 0.65], [0.92, 1.65, 0.75]), 0.2));
        o.push(add(f.ell([0.0, -1.7, 0.6], [0.85, 0.85, 0.66]), 0.12)); // round toe
        o.push(add(f.cuboid([0.0, -0.9, 0.12], [0.9, 1.72, 0.2], 0.12), 0.03));
        o.push(add(f.cuboid([0.0, 0.45, 0.2], [0.72, 0.5, 0.3], 0.1), 0.04));
        if !cfg.fdm {
            for z in [1.05, 1.4] {
                o.push(sub(f.vine(&[[-0.8, -0.6, z], [0.0, -1.0 + 0.1 * z, z - 0.05], [0.8, -0.6, z]], &[0.06, 0.13, 0.06]), 0.08)); // creases
            }
        }
    }
}

fn face(cfg: &Cfg, l: &Local, o: &mut Vec<Op>) {
    let t = |r: f64| cfg.r_feature(r * l.s) / l.s;
    o.extend([
        add(l.ell([0.0, 0.3, 0.3], [1.9, 2.05, 2.0]), 0.05),
        add(l.ell([0.0, -0.7, -0.75], [1.5, 1.35, 1.2]), 0.55),
        add(l.ell([0.0, -1.55, -1.6], [0.62, 0.5, 0.45]), 0.35),
        add(l.ell([0.0, -1.7, 0.65], [1.25, 0.35, 0.3]), 0.3),
    ]);
    for s in SIDES {
        o.push(sub(l.ell([s * 0.78, -2.15, 0.12], [0.55, 0.36, 0.45]), 0.2));
        o.push(add(l.ell([s * 1.05, -1.5, -0.62], [0.68, 0.6, 0.52]), 0.22)); // round cheek
        o.push(add(l.ell([s * 0.78, -1.68, 0.12], [0.5, 0.38, 0.46]), 0.03)); // eye
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.78 + 0.1, -2.12, 0.17], 0.18), 0.02)); // pupils toward the lantern
            for (z, up, r) in [(0.1, 0.46, 0.15), (0.1, -0.4, 0.11)] {
                let lid: Vec<[f64; 3]> = [-1.0f64, -0.55, 0.0, 0.55, 1.0].iter().map(|&u| [s * 0.78 + 0.52 * u, -1.96 + 0.2 * u * u - 0.03, z + up * (1.0 - u * u)]).collect();
                o.push(add(l.vine(&lid, &[r]), 0.03));
            }
        }
        // brow, one raised higher
        let z = if s > 0.0 { 1.05 } else { 0.88 };
        o.push(add(l.vine(&[[s * 0.32, -2.0, z - 0.1], [s * 0.85, -2.0, z + 0.16], [s * 1.4, -1.6, z - 0.08]], &[t(0.2), t(0.22), t(0.15)]), 0.05));
        // long pointed ear with a ring in it
        o.push(add(l.cone([s * 1.65, 0.2, -0.15], [s * 3.2, 0.95, 0.85], 0.7, t(0.38)), 0.12));
        o.push(add(l.sphere([s * 1.9, 0.02, -0.75], 0.34), 0.12));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 2.0, -0.42, -0.12], [s * 2.8, 0.36, 0.52], 0.3, 0.13), 0.08));
        }
        o.push(add(Ring(l.p(s * 2.0, -0.05, -1.25), l.dir(0.3, 1.0, 0.0), 0.4 * l.s, cfg.pick(0.29, 0.4)), 0.04));
    }
    // button nose, smile pulled up on the side without the pipe
    o.push(add(l.cone([0.0, -1.95, 0.15], [0.0, -2.5, -0.42], 0.28, 0.46), 0.12));
    for s in SIDES {
        o.push(add(l.sphere([s * 0.38, -2.2, -0.52], 0.27), 0.1));
    }
    o.push(sub(l.vine(&[[-0.8, -1.8, -1.05], [-0.3, -2.05, -1.2], [0.35, -2.05, -1.16], [0.95, -1.7, -0.8]], &[0.12, 0.17, 0.17, 0.08]), 0.05));
    o.push(add(l.vine(&[[-0.5, -1.92, -1.42], [0.0, -2.02, -1.46], [0.5, -1.9, -1.38]], &[0.12, 0.2, 0.12]), 0.08));
    // short clay pipe in the right corner of the mouth
    let r = cfg.pick(0.31, 0.44);
    o.push(add(l.vine(&[[-0.5, -1.75, -1.15], [-0.85, -2.6, -1.3], [-1.05, -3.2, -1.35]], &[r]), 0.04));
    let bowl = Local::new(l.p(-1.1, -3.4, -1.0), l.r * rot(12.0, 0.0, 0.0), l.s);
    o.push(add(bowl.disc([0.0, 0.0, -0.55], [0.0, 0.0, 0.55], 0.5, 0.7, 0.12), 0.06));
    o.push(add(bowl.sphere([0.0, 0.0, -0.45], 0.44), 0.05));
    o.push(sub(bowl.disc([0.0, 0.0, 0.35], [0.0, 0.0, 1.0], 0.32, 0.36, 0.03), 0.02));
}

/// Headscarf knotted at the nape, curls escaping under it in front, one thick braid down the back.
fn scarf(cfg: &Cfg, l: &Local, z0: f64, o: &mut Vec<Op>) {
    // curls first, so that the scarf lies over their roots
    for (x, y, z, dx) in [(-1.25, -1.55, 1.15, -0.55), (-0.45, -1.85, 1.35, -0.45), (0.4, -1.85, 1.35, 0.5), (1.25, -1.5, 1.15, 0.6)] {
        let p = [[x * 0.8, y + 0.3, z + 0.35], [x, y - 0.25, z + 0.1], [x + dx * 0.7, y - 0.12, z - 0.12], [x + dx, y + 0.12, z + 0.12]];
        o.push(add(l.vine(&p, &[0.4, cfg.pick(0.34, 0.44), cfg.pick(0.27, 0.42), cfg.pick(0.22, 0.4)]), 0.06));
    }
    for s in SIDES {
        o.push(add(l.vine(&[[s * 1.6, -0.9, 0.7], [s * 1.9, -0.95, 0.0], [s * 1.65, -1.05, -0.65], [s * 1.95, -0.95, -1.0]], &[0.4, 0.35, 0.3, cfg.pick(0.24, 0.42)]), 0.06));
    }
    let k = *l;
    let cap = move |p: V3| {
        let q = k.local(p) - v(0.0, 0.35, 0.35);
        let r = v(q[0] / 2.15, q[1] / 2.3, q[2] / 2.25);
        let n = r.len();
        let a = q[0].atan2(q[1]);
        // folds drawn together at the knot
        let back = step(-0.3, 1.0, r[1] / n.max(0.2));
        let fold = 0.09 * back * (9.0 * a + 2.0 * q[2]).sin() + 0.05 * (3.0 * q[0] + 1.2 * q[1]).sin();
        let edge = 0.62 - 0.5 * q[1]; // rises toward the forehead
        smax((n - 1.0) * 2.0 - fold, (edge - q[2]) * 0.85, 0.15) * k.s
    };
    let e = V3::splat(3.0 * l.s);
    o.push(add(Func(cap, l.c - e, l.c + e), 0.03));
    // rolled edge
    let edge: Vec<V3> = linspace(0.0, TAU, 41).map(|a| {
        let y = 2.0 * a.cos();
        let z = 0.62 - 0.5 * y;
        let w = (1.0 - (z / 2.25).powi(2)).max(0.1).sqrt();
        l.p(2.15 * w * a.sin(), 0.35 + 2.32 * w * a.cos(), 0.35 + 0.62 - 0.5 * 2.32 * w * a.cos())
    }).collect();
    o.push(add(Tube::new(&edge, &[cfg.pick(0.34, 0.42) * l.s; 41], true), 0.06));
    // knot and its two ends
    o.push(add(l.ell([0.0, 2.75, -0.25], [0.62, 0.52, 0.5]), 0.08));
    for s in SIDES {
        o.push(add(l.vine(&[[s * 0.2, 2.8, -0.25], [s * 0.7, 3.05, -0.7], [s * 0.85, 2.95, -1.5]], &[0.34, 0.5, cfg.pick(0.38, 0.5)]), 0.05));
    }
    // braid: three strands passing over one another
    let line = spline(&[l.p(0.0, 2.1, -0.9), v(0.75, 3.35, z0 + 9.5), v(0.75, 3.95, z0 + 8.0), v(0.5, 4.0, z0 + 6.6)], 10);
    let n = line.len();
    for k in 0..3 {
        let p: Vec<V3> = line.iter().enumerate().map(|(i, &q)| {
            let a = i as f64 / (n - 1) as f64 * 2.4 * TAU + k as f64 * TAU / 3.0;
            q + v(0.45 * a.sin(), 0.26 * (2.0 * a).sin(), 0.0)
        }).collect();
        let r: Vec<f64> = linspace(0.5, cfg.pick(0.36, 0.46), n).collect();
        o.push(add(Tube::new(&p, &r, true), 0.03));
    }
    let end = line[n - 1];
    o.push(add(Ring(end, UP, 0.45, cfg.pick(0.27, 0.36)), 0.04));
    for x in [-0.25, 0.25] {
        o.push(add(Cone(end + v(x * 0.5, 0.0, 0.1), end + v(x, 0.05, -1.1), 0.45, cfg.pick(0.26, 0.44)), 0.06));
    }
}

/// Sleeve rolled above the elbow and the bare forearm.
fn arm(cfg: &Cfg, sh: V3, e: V3, w: V3, o: &mut Vec<Op>) {
    let (u, f) = ((e - sh).unit(), (w - e).unit());
    let c = sh + (e - sh) * 0.72;
    o.push(add(Union(vec![Box::new(Sphere(sh, 1.12)), Box::new(Cone(sh, c, 1.1, 1.16))], 0.3), 0.3));
    o.push(sub(Ring(sh + (e - sh) * 0.4, (u + f * 0.35).unit(), 1.2, 0.16), 0.15));
    for (k, r) in [(-0.2, 1.12), (0.28, 1.06)] {
        o.push(add(Ring(c + u * k, u, r - 0.16, cfg.pick(0.36, 0.4)), 0.04));
    }
    o.push(add(Cone(c, e, 0.8, 0.76), 0.08));
    o.push(add(Union(vec![Box::new(Cone(e, w, 0.76, 0.5)), Box::new(Ellipsoid(e + (w - e) * 0.32, v(0.84, 0.84, 1.1), basis(f, UP)))], 0.3), 0.15));
}

/// Right arm: under the double block, which rides on the hip; the tackle runs from it to the hook block on the deck.
fn load_arm(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    let big = Local::new(at(-3.7, -1.0, 7.4), rot(-10.0, -14.0, -32.0), 1.0);
    // reeve the tackle: over the sheaves, down in front, to the lower block
    let low = Local::new(at(-5.9, -5.6, 1.3), rot(-84.0, 0.0, -40.0), 0.95);
    let mut parts = Vec::new();
    block(cfg, &big, 2, &mut parts);
    hook(cfg, &big, &mut parts);
    block(cfg, &low, 1, &mut parts);
    hook(cfg, &low, &mut parts);
    let pitch = cfg.pick(1.0, 1.2);
    let r = cfg.pick(0.36, 0.5);
    for (i, x) in [-0.5, 0.5].into_iter().enumerate() {
        let x = x * pitch;
        let s = i as f64;
        // round the sheave from behind
        let mut line: Vec<V3> = linspace(-0.4, PI, 12).map(|a| big.p(x, 1.2 * a.cos(), 1.2 * a.sin())).collect();
        let a = line[line.len() - 1];
        let b = low.p((s - 0.5) * 0.35, -0.4 + 0.5 * s, 1.35);
        let mid = [a + v(-0.1, -0.35, -1.6), a.lerp(b, 0.62) + v(-0.7 + 0.7 * s, -0.5, -0.5), b];
        let tail = spline(&[a, mid[0], mid[1], mid[2]], 8);
        line.extend(tail.into_iter().skip(1));
        rope(cfg, &line, r, &mut parts);
    }
    // the loose end, thrown down in a ring
    let c = at(-2.7, -8.3, 0.36);
    let coil: Vec<V3> = linspace(0.0, 1.7 * TAU, 44).map(|a| c + v((1.85 - 0.125 * a) * a.cos(), (1.6 - 0.11 * a) * a.sin(), 0.0)).collect();
    rope(cfg, &coil, cfg.pick(0.44, 0.5), &mut parts);
    o.extend(parts);

    // forearm along the outside and under it, fingers up over the front
    let sh = at(-1.5, 1.3, 8.9);
    let palm = big.p(-0.1, -0.35, -2.15);
    let (e, w) = two_bone(sh, palm + v(-0.6, 0.75, -0.1), 3.0, 2.9, v(-1.0, 0.9, -0.7));
    arm(cfg, sh, e, w, o);
    let across = big.dir(1.0, 0.0, 0.0);
    let m = basis(big.dir(0.0, 0.25, 1.0), across);
    o.push(add(Cone(w, palm, 0.52, 0.6), 0.15));
    o.push(add(Ellipsoid(palm, v(0.95, 0.8, 0.45), M3([across, m.0[2].cross(across), m.0[2]])), 0.2));
    let n = cfg.choose(4, 3);
    for k in 0..n {
        let x = (k as f64 - (n - 1) as f64 / 2.0) * cfg.pick(0.52, 0.82);
        let len = 1.0 - 0.12 * (k as f64 - 1.2).abs();
        let r = cfg.pick(0.29, 0.44);
        let p = [[x * 0.9, -0.7, -2.15], [x, -1.3, -1.75], [x * 1.05, -1.62, -1.1], [x * 1.05, -1.66, -1.1 + 0.75 * len]];
        o.push(add(big.vine(&p, &[r * 1.1, r * 1.1, r, r * 0.92]), 0.06));
        o.push(add(big.sphere([x, -1.4, -1.62], r * 1.18), 0.06));
    }
}

/// Left arm: up and out, the lantern hanging from its bail in the fist.
fn lantern_arm(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    let hand = at(6.4, -2.0, 11.9);
    let sh = at(2.65, 1.25, 8.95);
    let along = v(0.75, 0.66, 0.0).unit(); // the bail runs across the fist
    let (e, w) = two_bone(sh, hand + v(-0.55, 0.45, -0.75), 3.0, 3.0, v(0.5, 0.2, -1.0));
    arm(cfg, sh, e, w, o);
    let out = (hand - w).unit();
    o.push(add(Cone(w, hand - out * 0.3, 0.52, 0.55), 0.12));
    o.extend(grip_ops(cfg, hand, along, UP, cfg.pick(0.3, 0.42), 0.92, -1.0, 235.0, true));
    // the lantern: cap with a chimney, four posts, a flame behind bars, a tray with a foot
    let l = Local::new(v(hand[0], hand[1], hand[2] - 2.2), basis(UP, along), 1.0); // y along the bail
    let r = cfg.pick(0.33, 0.48);
    let bail = [[0.0, -1.12, -0.35], [0.0, -1.15, 0.9], [0.0, -0.75, 2.0], [0.0, 0.0, 2.2], [0.0, 0.75, 2.0], [0.0, 1.15, 0.9], [0.0, 1.12, -0.35]];
    o.push(add(l.vine(&bail, &[r]), 0.04));
    for y in SIDES {
        o.push(add(l.sphere([0.0, y * 1.12, -0.4], 0.36), 0.04));
    }
    o.push(add(l.disc([0.0, 0.0, -0.75], [0.0, 0.0, -0.1], 1.25, 0.62, 0.08), 0.02));
    o.push(add(l.disc([0.0, 0.0, -1.1], [0.0, 0.0, -0.65], 1.12, 1.25, 0.1), 0.02)); // its thick eave
    o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.35], 0.55, 0.5, 0.06), 0.03));
    o.push(add(l.disc([0.0, 0.0, 0.3], [0.0, 0.0, 0.6], 0.74, 0.5, 0.08), 0.03));
    o.push(add(l.disc([0.0, 0.0, -3.3], [0.0, 0.0, -0.6], 0.86, 0.86, 0.05), 0.02)); // glass
    let n = cfg.choose(6, 4);
    for k in 0..n {
        let a = (k as f64 + 0.5) * TAU / n as f64;
        let (x, y) = (0.92 * a.cos(), 0.92 * a.sin());
        o.push(add(l.cone([x, y, -3.3], [x, y, -0.7], cfg.pick(0.2, 0.32), cfg.pick(0.2, 0.32)), 0.03));
    }
    o.push(add(Ring(l.p(0.0, 0.0, -2.0), UP, 0.96, cfg.pick(0.17, 0.26)), 0.03));
    if !cfg.fdm {
        // the flame, raised on the glass between the posts
        for k in 0..n {
            let a = k as f64 * TAU / n as f64;
            let q = |r: f64, z: f64| [r * a.cos(), r * a.sin(), z];
            o.push(add(l.vine(&[q(0.8, -3.0), q(0.88, -2.7), q(0.8, -2.3)], &[0.14, 0.24, 0.1]), 0.03));
        }
    }
    o.push(add(l.disc([0.0, 0.0, -3.65], [0.0, 0.0, -3.2], 1.12, 1.2, 0.08), 0.02));
    o.push(add(l.disc([0.0, 0.0, -3.95], [0.0, 0.0, -3.5], 0.8, 0.95, 0.08), 0.03));
}
