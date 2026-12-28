//! Banker (#1692), tiefling, Medium NPC, 25 mm base: the scale says the coin is good. She holds it up to her eye all the
//! same, because somebody has bitten it before her. Her tail lies round the strongbox.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::{buttons, combed, hold};
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the marble over the base top.
const FLOOR: f64 = 0.4;
const SIDES: [f64; 2] = [-1.0, 1.0];

// ---------------------------------------------------------------- frames

/// As she stands: -Y ahead of her, x > 0 her left.
fn stand() -> Local {
    Local(at(-0.6, 2.4, FLOOR), rot(0.0, 0.0, 6.0), 1.0)
}
/// Trunk, z from the soles: very upright.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(-2.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 8.9) - m * v(0.0, 0.0, 8.9), m, 1.0)
}
/// Head, turned to the coin.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.6, 19.6), stand().r * rot(5.0, 5.0, -30.0), 0.95)
}
/// The coin before her right eye, the way it stands up out of the fist, and the fist.
fn coin_at() -> (V3, V3, V3) {
    let c = head_frame().p(-0.75, -5.0, -0.35);
    let up = stand().dir(0.1, -0.45, 0.88).unit();
    (c, up, c - up * 2.0)
}
/// Left fist on the stem of the balance.
fn stem() -> V3 {
    stand().p(4.9, -4.6, 17.4)
}

// ---------------------------------------------------------------- money

fn coin(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let n = n.unit();
    let t = cfg.pick(0.31, 0.5);
    let mut o = vec![add(Disc(c - n * t, c + n * t, r, 0.08), 0.03)];
    if !cfg.fdm {
        for s in SIDES {
            o.push(sub(hoop(c + n * (s * t), n, 0.68 * r, 0.09), 0.02));
        }
    }
    o
}

/// The doubtful one: a crown on its face, and the bite.
fn bitten(cfg: &Cfg) -> Vec<Op> {
    let (c, up, fist) = coin_at();
    let n = (head_frame().p(-0.68, -2.05, 0.04) - c).perp(up).unit();
    let x = up.cross(n);
    let mut o = coin(cfg, c, n, 1.05);
    let rim = c + (up * 0.8 - x * 0.6) * 1.08;
    for k in SIDES {
        o.push(sub(Cone(rim + x * (0.24 * k) + up * (0.18 * k) - n, rim + x * (0.24 * k) + up * (0.18 * k) + n, cfg.pick(0.27, 0.34), cfg.pick(0.27, 0.34)), 0.03));
    }
    // thumb and forefinger pinch its lower edge
    let r = cfg.pick(0.31, 0.46);
    for s in SIDES {
        let side = n * s;
        let p = [fist + up * 0.6 + side * 0.75, fist + up * 1.15 + side * 0.85, fist + up * 1.6 + side * (0.31 + r * 0.8)];
        o.push(add(curve(&p, &[r * 1.15, r * 1.1, r]), 0.08));
    }
    o
}

/// Hand balance: ring, stem, beam, two pans on cords. The weight has gone down, the coins up.
fn balance(cfg: &Cfg) -> Vec<Op> {
    let c = stem();
    let r = cfg.r_haft(0.45);
    let pivot = c - UP * 1.75;
    let along = stand().dir(0.72, -0.69, 0.0).unit();
    let beam = (along - UP * 0.2).unit();
    let mut o = vec![
        add(Cone(pivot, c + UP * 1.5, r, r), 0.05),
        add(hoop(c + UP * 2.1, along, 0.62, cfg.pick(0.3, 0.42)), 0.06),
        add(Sphere(pivot, 0.72), 0.08),
        add(curve(&[pivot - beam * 2.7, pivot - beam * 1.2 + UP * 0.15, pivot, pivot + beam * 1.2 + UP * 0.15, pivot + beam * 2.7], &[cfg.pick(0.36, 0.5), 0.46, 0.56, 0.46, cfg.pick(0.36, 0.5)]), 0.06),
    ];
    let t = cfg.pick(0.3, 0.46);
    for s in SIDES {
        let e = pivot + beam * (2.7 * s);
        let p = e - UP * 4.1;
        o.push(add(Sphere(e, cfg.pick(0.5, 0.58)), 0.05));
        for a in round(3, 0.5) {
            let d = v(a.cos(), a.sin(), 0.0);
            o.push(add(Cone(e - UP * 0.2, p + d * 1.12, t, t), 0.05));
        }
        o.push(add(Ellipsoid(p, v(1.32, 1.32, 0.78), M3::ID), 0.03));
        o.push(sub(Ellipsoid(p + UP * 0.72, v(1.1, 1.1, 0.72), M3::ID), 0.05));
        o.push(sub(Disc(p + UP * 0.12, p + UP * 0.75, 0.98, 0.1), 0.08));
        o.push(add(hoop(p, UP, 1.2, cfg.pick(0.27, 0.38)), 0.05));
        if s > 0.0 {
            // the weight with its knob
            o.push(add(Disc(p - UP * 0.4, p + UP * 0.75, 0.62, 0.12), 0.04));
            o.push(add(Sphere(p + UP * 1.0, cfg.pick(0.36, 0.48)), 0.06));
        } else {
            for (x, z) in [(0.0, -0.15), (0.18, 0.4)] {
                o.extend(coin(cfg, p + v(x, 0.1, z), UP, 0.66));
            }
        }
    }
    o
}

/// Iron-bound strongbox, its lid thrown back, coins heaped in it and dropped beside it.
fn strongbox(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.9, -3.9, FLOOR), rot(0.0, 0.0, 10.0), 1.0);
    let (hx, hy, h) = (2.2, 1.5, 3.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.5 * h - 0.1], [hx, hy, 0.5 * h + 0.1], 0.1), 0.05)];
    let iron = cfg.pick(0.28, 0.38);
    for x in [-1.45, 1.45] {
        o.push(add(l.cuboid([x, 0.0, 0.5 * h - 0.1], [0.36, hy + iron, 0.5 * h + 0.05], 0.08), 0.03));
        for z in [0.6, 1.5, 2.4] {
            o.push(add(l.sphere([x, -hy - iron, z], cfg.pick(0.22, 0.32)), 0.03));
        }
    }
    for z in [0.25, h - 0.3] {
        o.push(add(l.cuboid([0.0, 0.0, z], [hx + iron, hy + iron, 0.3], 0.08), 0.03));
    }
    // lock
    o.push(add(l.cuboid([0.0, -hy - iron, 1.75], [0.62, 0.26, 0.75], 0.1), 0.04));
    o.push(sub(l.sphere([0.0, -hy - iron - 0.26, 1.95], cfg.pick(0.2, 0.25)), 0.03));
    o.push(sub(l.cone([0.0, -hy - iron - 0.26, 1.85], [0.0, -hy - iron - 0.26, 1.45], cfg.pick(0.11, 0.17), cfg.pick(0.13, 0.19)), 0.03));
    // lid, leaning back on its hinges
    let k = Local(l.p(0.0, hy - 0.05, h - 0.2), l.r * rot(-16.0, 0.0, 0.0), 1.0);
    o.push(add(k.cuboid([0.0, 0.15, 1.45], [hx, 0.42, 1.6], 0.12), 0.05));
    for x in [-1.45, 1.45] {
        o.push(add(k.cuboid([x, 0.15, 1.45], [0.36, 0.42 + iron, 1.62], 0.08), 0.03));
    }
    o.push(add(k.cuboid([0.0, 0.15, 2.85], [hx + 0.1, 0.42 + iron, 0.27], 0.08), 0.03));
    // the heap
    o.push(add(l.ell([0.0, -0.1, h - 0.15], [1.85, 1.25, 0.95]), 0.1));
    for i in 0..cfg.choose(17, 9) {
        let q = (i as f64 + 0.4) / cfg.choose(17.0, 9.0);
        let (a, u) = (2.4 * i as f64, q.sqrt());
        let (x, y) = (1.65 * u * a.cos(), -0.1 + 1.05 * u * a.sin());
        let z = h - 0.1 + 0.95 * (1.0 - 0.85 * u * u).sqrt();
        let n = l.dir(0.55 * u * a.cos() + 0.15 * (3.0 * a).sin(), 0.55 * u * a.sin(), 1.0);
        o.extend(coin(cfg, l.p(x, y, z), n, 0.72));
    }
    // on the floor
    for (x, y, n) in [(0.9, -8.6, 3), (-1.0, -7.7, 1), (-2.6, -9.0, 2)] {
        for i in 0..n {
            let q = 0.6 * i as f64;
            o.extend(coin(cfg, at(x + 0.16 * (4.0 * q).sin(), y + 0.12 * (5.0 * q).cos(), FLOOR + 0.22 + q), UP, 0.85));
        }
    }
    o
}

/// Three ledgers, the abacus on top of them.
fn books(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let mut z = FLOOR - 0.1;
    for (h, turn, e) in [(0.72, 12.0, (2.25, 1.7)), (0.62, -4.0, (2.1, 1.6)), (0.68, 9.0, (2.15, 1.65))] {
        o.extend(book(cfg, &Local(at(-6.0, -4.0, z + h), rot(0.0, 0.0, turn), 1.0), [e.0, e.1, h]));
        z += 2.0 * h - 0.04;
    }
    // ribbon out of the middle one
    let r = cfg.pick(0.3, 0.44);
    o.push(add(curve(&[at(-6.4, -5.4, FLOOR + 2.0), at(-6.5, -6.0, FLOOR + 1.6), at(-6.3, -6.05, FLOOR + 0.5)], &[r]), 0.08));
    let l = Local(at(-5.95, -4.0, z + 0.32), rot(0.0, 0.0, -14.0), 1.0);
    let bar = cfg.pick(0.32, 0.45);
    for s in SIDES {
        o.push(add(l.cuboid([s * 1.95, 0.0, 0.0], [bar, 1.55, 0.42], 0.08), 0.03));
        o.push(add(l.cuboid([0.0, s * 1.35, 0.0], [2.2, bar, 0.42], 0.08), 0.03));
    }
    o.push(add(l.cuboid([0.45, 0.0, 0.0], [cfg.pick(0.27, 0.4), 1.4, 0.36], 0.06), 0.03));
    // wires with their beads
    for (i, y) in linspace(-0.8, 0.8, cfg.choose(3, 2)).enumerate() {
        let r = cfg.pick(0.25, 0.4);
        o.push(add(l.cone([-1.9, y, 0.0], [1.9, y, 0.0], r, r), 0.03));
        let row = [[-1.35, -0.75, 0.0, 1.35], [-1.35, -0.55, 0.05, 1.0], [-1.0, -0.4, 0.05, 1.35]][i];
        for x in row.into_iter().skip(cfg.choose(0, 1)) {
            o.push(add(l.ell([x, y, 0.1], [cfg.pick(0.29, 0.36), cfg.pick(0.38, 0.55), cfg.pick(0.45, 0.6)]), 0.03));
        }
    }
    o
}

/// Polished tiles laid on the diagonal, veins in the marble.
fn marble(cfg: &Cfg) -> Op {
    let (vein, fine) = (Noise2::new(4.2, 1692), Noise2::new(1.3, 1693));
    let (deep, wide) = (cfg.pick(0.26, 0.34), cfg.pick(0.17, 0.26));
    let cut = cfg.pick(0.12, 0.0);
    ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let (a, b) = ((x + y) / 2f64.sqrt() + 1.3, (x - y) / 2f64.sqrt() - 0.6);
        let to = |q: f64| { let u = q.rem_euclid(5.4); u.min(5.4 - u) };
        let gap = to(a).min(to(b));
        // a different run of veins in each tile
        let k = 7.3 * (a / 5.4).floor() + 3.1 * (b / 5.4).floor();
        let w = vein.at(x + k, y - k) + 0.3 * fine.at(x, y);
        FLOOR - deep * (1.0 - gap / wide).clamp(0.0, 1.0) - cut * (1.0 - w.abs() / 0.05).clamp(0.0, 1.0)
    })
}

// ---------------------------------------------------------------- the banker

fn dress(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let skirt = Gown {
        rows: vec![[-0.1, 3.6, 3.4, 0.0, 0.15], [2.6, 3.1, 2.9, 0.0, 0.1], [5.6, 2.6, 2.4, 0.0, 0.1], [8.6, 2.15, 1.9, 0.0, 0.05], [10.6, 1.65, 1.4, 0.0, 0.0]],
        folds: |a: f64, z: f64| ((9.0 - z) / 7.0).clamp(0.0, 1.0) * (0.3 * (9.0 * a + (2.0 * a).sin()).cos() + 0.08 * (4.0 * a + 1.0).cos()),
        frame: t,
    };
    let doublet = Gown {
        rows: vec![[8.1, 2.6, 2.35, 0.0, 0.1], [9.3, 2.2, 1.9, 0.0, 0.05], [10.8, 1.75, 1.45, 0.0, 0.0], [12.3, 1.98, 1.65, 0.0, 0.0], [13.7, 2.2, 1.8, 0.0, -0.08], [15.0, 2.25, 1.55, 0.0, 0.1], [16.2, 1.6, 1.25, 0.0, 0.2], [17.1, 1.05, 1.0, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((10.4 - z) / 2.0).clamp(0.0, 1.0) * 0.1 * (6.0 * a).cos(),
        frame: t,
    };
    let edge = cfg.pick(0.3, 0.42);
    let mut trim = vec![
        add(skirt.band(-180.0, 180.0, 0.55, -0.05, cfg.pick(0.34, 0.46)), 0.08),
        add(doublet.band(-180.0, 180.0, 8.35, -0.02, edge), 0.06),
        add(doublet.band(-180.0, 180.0, 10.75, 0.02, cfg.pick(0.36, 0.48)), 0.06),
    ];
    // seams that run in to the waist, buttons between them
    for s in SIDES {
        trim.push(add(curve(&doublet.line(&[(s * 50.0, 15.1), (s * 34.0, 13.6), (s * 22.0, 10.9), (s * 30.0, 8.4)], 0.0), &[cfg.pick(0.24, 0.38)]), 0.08));
    }
    trim.extend(buttons(cfg, &doublet, 0.0, cfg.choose(&[9.4, 11.8, 12.9, 14.0, 15.1][..], &[9.5, 12.2, 14.0][..]), 0.3));
    // coin purse at the left hip
    let (p, n) = doublet.on(66.0, 10.5, 0.2);
    let c = p + n * 0.55 - UP * 2.6;
    trim.push(add(Cone(p, c + UP * 1.2, cfg.pick(0.31, 0.46), cfg.pick(0.31, 0.46)), 0.08));
    trim.push(add(union![0.4; Ellipsoid(c, v(0.98, 0.98, 1.0), M3::ID), Cone(c + UP * 0.6, c + UP * 1.35, 0.55, 0.62)], 0.05));
    trim.push(add(hoop(c + UP * 0.92, UP, 0.52, cfg.pick(0.25, 0.36)), 0.05));
    // the ledger she never puts down hangs from the belt by a chain
    let (p, n) = doublet.on(-62.0, 10.6, 0.15);
    let m = Local(p + n * 0.75 - UP * 3.5, M3([UP.cross(n), UP, n]), 1.0);
    let hook = m.p(0.0, 1.5, 0.0);
    for x in [-0.55, 0.55] {
        let q = hook + m.dir(x, 0.0, 0.0);
        if cfg.fdm {
            trim.push(add(Cone(q, p, 0.46, 0.46), 0.05));
        } else {
            for i in 0..4 {
                let u = (i as f64 + 0.5) / 4.0;
                trim.push(add(hoop(mix(q, p, u), if i % 2 == 0 { n } else { m.dir(1.0, 0.0, 0.0) }, 0.3, 0.17), 0.03));
            }
            trim.push(add(Cone(q, p, 0.2, 0.2), 0.04));
        }
    }
    let mut o = vec![add(skirt, 0.1), add(doublet, 0.05)];
    for s in SIDES {
        o.push(add(t.ell([s * 0.85, -1.25, 13.5], [0.98, 0.85, 0.95]), 0.45));
    }
    o.extend(trim);
    o.extend(book(cfg, &m, [1.25, 1.6, 0.55]));
    o.push(add(Cone(t.p(0.0, 0.2, 16.4), l.p(0.0, 0.4, -1.2), 0.95, 0.92), 0.25));
    // toe of a shoe under the hem
    o.push(add(stand().ell([-1.1, -3.55, 0.35], [0.72, 0.95, 0.5]), 0.08));
    o
}

/// High collar, and the half cape that hangs from the left shoulder down her back.
fn cape(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let g = Gown {
        rows: vec![[6.2, 3.75, 3.5, 0.1, 0.6], [9.6, 3.25, 2.9, 0.05, 0.45], [13.2, 3.0, 2.4, 0.0, 0.25], [15.0, 2.8, 2.05, 0.0, 0.15], [16.2, 2.05, 1.65, 0.0, 0.2], [17.2, 1.4, 1.35, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((15.0 - z) / 7.0).clamp(0.0, 1.0) * 0.34 * (8.0 * a + 0.5).cos(),
        frame: t,
    };
    let hem = g.band(76.0, 212.0, 6.5, -0.2, cfg.pick(0.36, 0.48));
    let border = [76.0, 212.0].map(|a| curve(&g.line(&[(a, 6.5), (a, 9.5), (a, 12.5), (a, 15.0), (a + if a < 90.0 { 0.0 } else { -10.0 }, 16.6)], -0.2), &[cfg.pick(0.32, 0.46)]));
    // kept between those two edges
    let open = |a: f64| (a - 76.0).min(212.0 - a);
    let wall = cfg.pick(0.62, 0.8);
    let mut o = vec![
        add(shell(g, wall, move |q| {
            let a = q[0].atan2(-q[1]).to_degrees().rem_euclid(360.0);
            -open(a).to_radians().clamp(-0.6, 0.6) * q[0].hypot(q[1])
        }), 0.05),
        add(hem, 0.08),
    ];
    o.extend(border.map(|b| add(b, 0.08)));
    // cord across the chest with its clasp
    let r = cfg.pick(0.31, 0.45);
    o.push(add(t.tube(&[[2.2, -1.0, 15.3], [1.1, -1.75, 14.95], [-0.7, -1.85, 14.6], [-2.1, -1.1, 14.3], [-2.55, 0.4, 14.3], [-1.6, 1.9, 14.8]], &[r]), 0.08));
    o.push(add(t.sphere([1.75, -1.4, 15.2], cfg.pick(0.52, 0.6)), 0.05));
    // collar, higher behind
    let ring = |big: f64, z: f64, rise: f64| -> Vec<[f64; 3]> {
        linspace(26.0, 334.0, 13).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [big * s, 0.15 - big * c, z - rise * c] }).collect()
    };
    let e = cfg.pick(0.36, 0.48);
    o.push(add(t.tube(&ring(1.12, 16.6, 0.1), &[0.5]), 0.15));
    o.push(add(t.tube(&ring(1.3, 17.15, 0.25), &[0.42]), 0.2));
    o.push(add(t.tube(&ring(1.52, 17.7, 0.45), &[e]), 0.15));
    o
}

/// Close sleeve with a slashed puff at the shoulder and a turned-back cuff.
fn sleeve(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let (u, d) = ((e - sh).unit(), (w - e).unit());
    let mut o = vec![
        add(union![0.4; Sphere(sh, 1.05), Cone(sh, e, 1.05, 0.88), Cone(e, mix(e, w, 0.8), 0.9, 0.72)], 0.3),
        add(Cone(mix(e, w, 0.7), w, 0.62, 0.55), 0.05),
    ];
    let m = basis(u, UP);
    let c = mix(sh, e, 0.17);
    o.push(add(Ellipsoid(c, v(1.42, 1.42, 1.2), m), 0.15));
    for a in round(cfg.choose(8, 5), 0.2) {
        let x = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(sub(curve(&[c - u * 0.8 + x * 1.2, c + x * 1.5, c + u * 0.8 + x * 1.2], &[cfg.pick(0.15, 0.2)]), 0.1));
    }
    o.push(add(hoop(mix(sh, e, 0.46), u, 0.9, cfg.pick(0.27, 0.38)), 0.05));
    o.push(add(Cone(mix(e, w, 0.6), mix(e, w, 0.82), 0.98, 0.8), 0.05));
    o.push(add(hoop(mix(e, w, 0.58), d, 0.86, cfg.pick(0.26, 0.36)), 0.05));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let (_, up, fist) = coin_at();
    let left = (1.0, stem(), UP, b.dir(0.3, 0.9, 0.0), cfg.r_haft(0.45), b.dir(0.3, 0.3, -1.0));
    let right = (-1.0, fist, up, b.dir(-0.3, 0.5, -0.6), 0.35, b.dir(-0.15, 0.4, -1.0));
    let mut o = Vec::new();
    for (s, c, axis, out, rh, pole) in [left, right] {
        let out = out.perp(axis).unit();
        let (sh, w) = (t.p(2.05 * s, 0.1, 15.0), c + out * (rh + 0.8));
        let (e, w) = two_bone(sh, w, 4.1, 4.0, pole);
        o.extend(sleeve(cfg, sh, e, w));
        o.extend(hold(cfg, w, c, axis, out, rh, 0.95, 1.0));
    }
    // fills the fist behind the coin
    o.push(add(Cone(fist - up * 0.7, fist + up * 0.9, 0.42, 0.42), 0.08));
    o
}

/// Tail from under the cape down to the floor and round the strongbox, the point raised in front of it.
fn tail(cfg: &Cfg) -> Vec<Op> {
    let g = |x: f64, y: f64, z: f64| at(x, y, FLOOR + z);
    let p = [trunk().p(0.0, 1.4, 8.8), trunk().p(0.4, 3.3, 6.0), g(0.5, 6.4, 2.6), g(2.6, 7.0, 0.7), g(5.6, 5.2, 0.5), g(7.7, 1.7, 0.5), g(8.5, -2.2, 0.5), g(7.7, -5.8, 0.5), g(5.1, -7.0, 0.5), g(2.7, -6.4, 0.6), g(1.6, -5.5, 1.6)];
    let end = p[p.len() - 1];
    let mut o = vec![add(curve(&p, &[1.0, 0.9, 0.82, 0.74, 0.66, 0.6, cfg.r_haft(0.48)]), 0.12)];
    // spade, its flat side to the viewer
    let up = stand().dir(-0.35, -0.1, 1.0).unit();
    let n = v(0.15, -1.0, 0.0).perp(up).unit();
    let x = up.cross(n);
    let th = cfg.pick(0.36, 0.5);
    let m = basis(up, n);
    o.push(add(Ellipsoid(end + up * 0.95, v(0.95, th, 0.85), m), 0.1));
    o.push(add(Cone(end + up * 1.2, end + up * 2.5, 0.55, cfg.pick(0.27, 0.5)), 0.1));
    for s in SIDES {
        o.push(add(Cone(end + up * 0.75, end + up * 0.15 + x * (1.15 * s), 0.4, cfg.pick(0.28, 0.5)), 0.12));
    }
    o
}

/// One eyebrow up, the lips pressed to one side; horns swept back over the combed hair.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.42, -2.02, -1.28], [-0.15, -2.1, -1.33], [0.15, -2.1, -1.38], [0.44, -1.99, -1.47]];
    let mut o = woman(cfg, &l, &Woman { look: (-0.06, -0.04), brows: [0.3, 0.0], nose: (0.55, 0.23), broad: 0.93, mouth });
    for s in SIDES {
        o.push(add(l.ell([s * 1.1, -1.4, -0.45], [0.5, 0.45, 0.3]), 0.2)); // high cheekbones
    }
    o.extend(pointed_ears(cfg, &l, [0.95, 1.0, 0.8]));
    let knot = [0.0, 2.35, 0.1];
    o.extend(combed(cfg, &l, knot, 96.0));
    // coiled knot, a pen stuck through it
    let c = l.p(0.0, 2.6, 0.15);
    let back = l.dir(0.0, 1.0, 0.1).unit();
    o.push(add(Ellipsoid(c, v(1.1, 1.1, 0.8), basis(back, UP)), 0.1));
    o.push(add(hoop(c + back * 0.3, back, 0.88, 0.44), 0.05));
    let r = cfg.pick(0.31, 0.46);
    o.push(add(l.cone([-1.9, 2.7, -0.75], [1.9, 2.7, 1.1], r, r), 0.05));
    o.push(add(l.ell_r([2.35, 2.7, 1.32], [1.0, cfg.pick(0.3, 0.46), 0.5], rot(0.0, -26.0, 0.0)), 0.08));
    // horns with rings
    for s in SIDES {
        let line = [[s * 0.9, -1.05, 1.6], [s * 1.25, -1.0, 2.65], [s * 1.7, 0.25, 3.45], [s * 2.0, 1.95, 3.4], [s * 2.2, 3.25, 2.75]];
        o.push(add(l.tube(&line, &[0.68, 0.64, 0.55, 0.44, cfg.pick(0.27, 0.46)]), 0.1));
        if !cfg.fdm {
            let q = spline(&line.map(|q| l.p(q[0], q[1], q[2])), 5);
            let n = q.len() - 1;
            for i in (3..n - 3).step_by(2) {
                let u = i as f64 / n as f64;
                o.push(sub(hoop(q[i], q[i + 1] - q[i - 1], interp(u, &[(0.0, 0.7), (0.25, 0.65), (0.5, 0.56), (0.75, 0.46), (1.0, 0.3)]) * l.s + 0.01, 0.08), 0.04));
            }
        }
    }
    // earring in the left ear
    o.push(add(hoop(l.p(1.95, 0.05, -0.85), l.dir(0.3, 1.0, 0.0), 0.42, cfg.pick(0.24, 0.36)), 0.04));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![marble(cfg)];
    ops.extend(books(cfg));
    ops.extend(strongbox(cfg));
    ops.extend(dress(cfg));
    ops.extend(tail(cfg));
    ops.extend(cape(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(balance(cfg));
    ops.extend(bitten(cfg));
    let crown = head_frame().p(0.0, 0.35, 2.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
