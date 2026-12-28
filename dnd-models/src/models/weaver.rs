//! Weaver (#1712), Medium NPC, 25 mm base: an old weaver holds the finished cloth up by its corners and has just found the
//! hole in it. The thread that is missing there runs down over the pattern to the kitten at her feet.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{woman, Eyes};
use crate::kits::folk::*;
use crate::kits::rustic::{arm, basket, yarn, Hold};
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// Where she stands: -Y ahead of her, x > 0 her left.
fn stand() -> Local {
    Local(at(0.6, 1.9, 0.3), rot(0.0, 0.0, -9.0), 1.0)
}
/// Trunk, bent a little with age; heights are counted from the ground, as in `stand`.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(7.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 11.0) - m * v(0.0, 0.0, 11.0), m, 1.0)
}
/// Head, bent toward the hole.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.75, 19.5), stand().r * rot(13.0, 5.0, 5.0), 1.0)
}
/// Loom behind her right shoulder: x across, z up, leaning back a little.
fn loom_frame() -> Local {
    Local(at(-4.4, 7.3, 0.0), rot(-5.0, 0.0, 28.0), 1.0)
}
/// Where the kitten sits, looking up at her.
fn kitten_frame() -> Local {
    Local(at(5.3, -6.7, 0.25), rot(0.0, 0.0, -28.0), 1.0)
}

// ---------------------------------------------------------------- the cloth

/// Half width of the cloth, its lower edge, the height of the hands and their distance from the middle.
const WIDE: f64 = 4.9;
const LOW: f64 = 4.9;
const HANDS: (f64, f64) = (4.3, 17.0);
/// The hole.
const HOLE: (f64, f64) = (0.9, 13.6);

/// Upper edge: it sags between the hands and drops beside them.
fn top(x: f64) -> f64 {
    let t = x.abs() / HANDS.0;
    if t < 1.0 { HANDS.1 - 1.0 * (1.0 - t * t) } else { HANDS.1 - 1.6 * (x.abs() - HANDS.0) }
}
/// Middle of the cloth in `stand`: it hangs back until its lower edge lies against her skirt.
fn drape(x: f64, z: f64) -> f64 {
    let t = ((z - LOW) / (HANDS.1 - LOW)).clamp(0.0, 1.0);
    -3.05 - 3.35 * t + (0.1 + 0.25 * t) * (TAU * x / 4.3).cos()
}
/// Point on the front of the cloth.
fn front(x: f64, z: f64, out: f64) -> V3 {
    stand().p(x, drape(x, z) - out, z)
}

fn cloth(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let th = cfg.pick(0.37, 0.5);
    let deep = cfg.pick(0.1, 0.06);
    let hole = cfg.pick(0.72, 0.85);
    // borders of plain bands, lozenges between them
    let pattern = move |x: f64, z: f64| {
        let u = (z - LOW) / 2.9;
        let k = u - u.floor();
        if k < 0.3 { (TAU * k / 0.15).cos() } else { 1.6 * (TAU * x / 1.9).cos() * (TAU * (k - 0.3) / 0.7).cos() }.clamp(-1.0, 1.0)
    };
    let sheet = move |p: V3| {
        let q = b.r.inv(p - b.c);
        let (x, z) = (q[0], q[2]);
        let edge = (x.abs() - WIDE).max(LOW - z).max(z - top(x));
        let h = hole + 0.12 * (5.0 * (z - HOLE.1).atan2(x - HOLE.0)).cos() - (x - HOLE.0).hypot(z - HOLE.1);
        smax(smax(edge, (q[1] - drape(x, z)).abs() * 0.95 - th - deep * pattern(x, z), 0.15), h, 0.1) * 0.8
    };
    let c = b.p(0.0, -4.6, 0.5 * (LOW + HANDS.1));
    let e = b.r.extent(v(WIDE + 0.3, 2.8, 0.5 * (HANDS.1 - LOW) + 0.4));
    let mut o = vec![add(Func(sheet, c - e, c + e), 0.03)];
    // hem along the upper edge
    o.push(add(curve(&linspace(-WIDE + 0.2, WIDE - 0.2, 15).map(|x| front(x, top(x) - 0.1, 0.0)).collect::<Vec<_>>(), &[cfg.pick(0.45, 0.55)]), 0.08));
    // fringe, knotted in tufts
    for x in linspace(-WIDE + 0.45, WIDE - 0.45, cfg.choose(10, 7)) {
        let r = cfg.pick(0.34, 0.5);
        let a = front(x, LOW + 0.1, 0.0);
        o.push(add(Sphere(a - UP * 0.15, r + 0.1), 0.05));
        o.push(add(Cone(a, a - UP * 1.25 + b.dir(0.0, -1.0, 0.0) * 0.1, r * 0.9, r), 0.05));
    }
    // loose ends round the hole, and the pulled thread
    if !cfg.fdm {
        for a in [0.5f64, 1.7, 2.6, 5.2] {
            let q = |r: f64| front(HOLE.0 + r * a.cos(), HOLE.1 + r * a.sin(), 0.1);
            o.push(add(Cone(q(hole + 0.45), q(hole - 0.25), 0.3, 0.27), 0.04));
        }
    }
    let r = cfg.pick(0.32, 0.48);
    let out = th + 0.12;
    let run = [(HOLE.0 + 0.1, HOLE.1 - hole - 0.05), (1.5, 11.3), (1.0, 9.2), (2.2, 7.2), (2.0, LOW + 0.2)];
    o.push(add(curve(&run.map(|(x, z)| front(x, z, out)), &[r]), 0.05));
    let paw = paw();
    let end = front(2.0, LOW + 0.2, out);
    o.push(add(curve(&[front(2.2, 6.0, out), end, mix(end, paw, 0.4) - UP * 1.3, mix(end, paw, 0.75) - UP * 0.9, paw], &[r * 1.1]), 0.05));
    o
}

/// The hand (s: -1 right, +1 left) on the upper edge.
fn hold(s: f64) -> Hold {
    let b = stand();
    Hold { c: front(s * HANDS.0, HANDS.1 - 0.15, 0.0), axis: b.dir(-1.0, 0.0, 0.0), rh: 0.45, out: b.dir(0.1 * s, 0.75, -0.7), thumb: s }
}

// ---------------------------------------------------------------- the weaver

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let l = head_frame();
    let mut o = Vec::new();
    for (s, x, y, turn) in [(1.0, 1.6, -1.5, 0.2), (-1.0, -1.6, -1.2, -0.25)] {
        let a = b.p(x, y, 1.05);
        o.push(add(Cone(a, b.p(s * 1.3, 0.0, 5.0), 0.9, 1.1), 0.1));
        o.extend(shoe(a, b.dir(turn, -1.0, 0.0), 0.9));
    }
    let skirt = Gown {
        rows: vec![[1.3, 3.35, 3.05, 0.0, 0.1], [4.2, 3.1, 2.8, 0.0, 0.05], [8.0, 2.85, 2.55, 0.0, 0.0], [11.0, 2.5, 2.15, 0.0, 0.0], [12.8, 2.2, 1.8, 0.0, 0.1]],
        folds: |a: f64, z: f64| {
            let k = ((12.0 - z) / 9.0).clamp(0.0, 1.0);
            k * (0.24 * (8.0 * a + 0.8 * (2.0 * a).sin()).cos() + 0.1 * (3.0 * a + 0.7).cos())
        },
        frame: b,
    };
    let bodice = Gown {
        rows: vec![[11.0, 2.4, 2.05, 0.0, 0.0], [12.6, 2.3, 1.95, 0.0, 0.0], [14.6, 2.55, 1.95, 0.0, 0.05], [16.2, 2.45, 1.75, 0.0, 0.2], [17.4, 1.5, 1.3, 0.0, 0.15]],
        folds: |_, _| 0.0,
        frame: t,
    };
    let mut trim = vec![
        add(skirt.band(-180.0, 180.0, 1.55, 0.0, cfg.pick(0.3, 0.42)), 0.1),
        // band and edge of the apron
        add(skirt.band(-180.0, 180.0, 11.2, 0.1, cfg.pick(0.38, 0.5)), 0.12),
        add(curve(&skirt.line(&[(-62.0, 11.0), (-60.0, 7.0), (-55.0, 3.4), (-28.0, 2.7), (0.0, 2.6), (28.0, 2.7), (55.0, 3.4), (60.0, 7.0), (62.0, 11.0)], 0.0), &[cfg.pick(0.34, 0.46)]), 0.15),
    ];
    // pocket at each hip, full of yarn
    for (s, turn) in [(1.0, 20.0), (-1.0, 75.0)] {
        let (p, n) = skirt.on(s * 66.0, 8.4, 0.25);
        let m = M3([UP.cross(n), -n, UP]);
        trim.push(add(Ellipsoid(p, v(1.35, 0.75, 1.2), m), 0.2));
        trim.push(add(curve(&[p + UP * 0.75 - m.0[0] * 1.3, p + UP * 0.6 + n * 0.75, p + UP * 0.75 + m.0[0] * 1.3], &[cfg.pick(0.3, 0.42)]), 0.06));
        trim.extend(yarn(cfg, p + UP * 1.05 + n * 0.15, 0.95, rot(turn, 0.0, turn)));
    }
    // shears on a ribbon, behind the left pocket
    let k = skirt.on(100.0, 11.2, 0.35).0;
    let (p, n) = skirt.on(104.0, 8.1, 0.25);
    let w = UP.cross(n).unit();
    trim.push(add(curve(&[k, mix(k, p, 0.5) + n * 0.15, p], &[cfg.pick(0.3, 0.44)]), 0.06));
    trim.push(add(Sphere(k, cfg.pick(0.5, 0.6)), 0.06));
    // spring bow at the top, two blades below it
    trim.push(add(hoop(p - UP * 0.55, n, 0.55, cfg.pick(0.3, 0.42)), 0.05));
    for s in [-1.0, 1.0] {
        trim.push(add(Cone(p - UP * 0.9 + w * (s * 0.5), p - UP * 3.6 + w * (s * 0.12), cfg.pick(0.36, 0.46), cfg.pick(0.3, 0.44)), 0.08));
    }

    // shawl: short in front, down to a point at the back
    let shawl = Gown {
        rows: vec![[8.6, 3.0, 2.75, 0.0, 0.3], [11.0, 3.05, 2.7, 0.0, 0.25], [13.0, 3.3, 2.65, 0.0, 0.15], [14.9, 3.75, 2.55, 0.0, 0.1], [16.2, 3.35, 2.25, 0.0, 0.2], [17.4, 1.95, 1.75, 0.0, 0.25], [18.1, 1.45, 1.4, 0.0, 0.2]],
        folds: |a: f64, z: f64| 0.12 * (9.0 * a + 0.5 * z).cos() * ((17.0 - z) / 2.0).clamp(0.0, 1.0),
        frame: t,
    };
    let hem = |deg: f64| 13.6 - 4.4 * (0.5 - 0.5 * deg.to_radians().cos()).powi(2);
    let line = |lo: f64, hi: f64, n: usize| linspace(lo, hi, n).map(|a| (a, hem(a) + 0.1)).collect::<Vec<_>>();
    trim.push(add(curve(&shawl.line(&line(-180.0, 180.0, 25), 0.0), &[cfg.pick(0.32, 0.45)]), 0.06));
    for (a, z) in line(-172.0, 172.0, cfg.choose(33, 19)) {
        let (p, n) = shawl.on(a, z, 0.05);
        let r = cfg.pick(0.3, 0.46);
        trim.push(add(Cone(p, p - UP * 0.95 + n * 0.05, r, r * 0.95), 0.06));
    }
    // seam where it crosses on the chest
    trim.push(sub(curve(&shawl.line(&[(14.0, 17.5), (4.0, 16.2), (-10.0, 14.6), (-20.0, 13.8)], 0.0), &[cfg.pick(0.16, 0.22)]), 0.12));
    let f = t;
    let below = Func(
        move |p: V3| {
            let q = f.local(p);
            (hem(q[0].atan2(-q[1]).to_degrees()) - q[2]) * 0.75
        },
        t.c + UP * 7.0 - V3::splat(6.0),
        t.c + UP * 20.0 + V3::splat(6.0),
    );
    o.push(add(skirt, 0.0));
    o.push(add(bodice, 0.35));
    o.extend(trim);
    for s in [-1.0, 1.0] {
        o.extend(arm(cfg, t.p(2.55 * s, 0.1, 15.4), hold(s), b.dir(0.75 * s, 0.35, -1.0), 0.97, 0.95).0);
    }
    o.push(add(Clip(shawl, below, 0.15), 0.12));
    o.push(add(Cone(t.p(0.0, 0.3, 16.8), l.p(0.0, 0.4, -1.2), 1.15, 1.05), 0.3));
    o
}

/// Old face over spectacles that have slid down her nose; hair drawn into a bun with the shuttle stuck through it.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    // the corners of the mouth drop
    let mouth = [[-0.55, -1.92, -1.5], [-0.2, -2.1, -1.34], [0.2, -2.1, -1.34], [0.55, -1.92, -1.52]];
    let mut o = woman(cfg, &l, Eyes::Open(0.02, -0.15), [(0.62, 0.16), (0.62, 0.16)], &mouth);
    for s in [-1.0, 1.0] {
        o.push(add(hoop(l.p(s * 0.76, -2.4, -0.2), l.dir(s * 0.14, -1.0, 0.12), cfg.pick(0.6, 0.64), cfg.pick(0.27, 0.42)), 0.03));
        o.push(add(l.tube(&[[s * 1.34, -2.28, -0.12], [s * 1.82, -1.25, 0.05], [s * 1.88, 0.05, 0.25]], &[cfg.pick(0.28, 0.44)]), 0.05));
        o.push(add(l.ell([s * 1.82, 0.15, -0.3], [cfg.pick(0.32, 0.45), 0.42, 0.62]), 0.1));
        if !cfg.fdm {
            // furrows of the brow, cheek and corner of the eye
            o.push(sub(l.tube(&[[s * 0.42, -2.0, -0.95], [s * 0.8, -1.95, -1.2], [s * 0.92, -1.75, -1.65]], &[0.1]), 0.06));
            for z in [1.0, 1.28] {
                o.push(sub(l.tube(&[[0.0, -1.86, z], [s * 0.55, -1.78, z + 0.06], [s * 1.05, -1.5, z - 0.02]], &[0.08]), 0.05));
            }
            o.push(sub(l.tube(&[[s * 1.22, -1.62, 0.12], [s * 1.52, -1.3, 0.3]], &[0.08]), 0.04));
        }
        // hair parted in the middle and drawn back over the ears
        for (i, z) in cfg.choose(vec![0.0, 0.35, 0.7, 1.0], vec![0.0, 0.8]).into_iter().enumerate() {
            let y = -1.35 + 1.1 * z;
            o.push(add(l.tube(&[[s * 0.1, y, 2.0 + 0.35 * z], [s * 1.1, y + 0.05, 1.75 + 0.35 * z], [s * 1.85, y + 0.75, 0.85], [s * 1.55, 1.5, 0.75 + 0.2 * i as f64], [s * 0.4, 2.35, 1.2]], &[cfg.pick(0.36, 0.5)]), 0.1));
        }
    }
    o.push(add(l.ell([0.0, 0.6, 0.35], [1.95, 1.9, 2.05]), 0.12));
    // the bun, wound up
    let bun = [0.0, 2.5, 1.75];
    o.push(add(l.sphere(bun, 1.12), 0.12));
    let coil: Vec<[f64; 3]> = linspace(0.0, 2.3 * TAU, 34).map(|a: f64| {
        let u = a / (2.3 * TAU);
        let (r, up) = (1.12 * (0.5 * PI * (1.0 - 0.88 * u)).sin(), 1.12 * (0.5 * PI * (1.0 - 0.88 * u)).cos());
        // the axis of the coil points up and back
        let (x, y) = (r * a.cos(), r * a.sin());
        [bun[0] + x, bun[1] + 0.77 * y + 0.64 * up, bun[2] - 0.64 * y + 0.77 * up]
    }).collect();
    o.push(add(l.tube(&coil, &[cfg.pick(0.33, 0.46)]), 0.05));
    // shuttle: a pointed boat with its spool
    let m = Local(l.p(0.0, 2.35, 2.35), l.r * rot(0.0, -14.0, 12.0), 1.0);
    o.push(add(m.cone([0.0, 0.0, 0.0], [2.7, 0.0, 0.0], 0.55, cfg.pick(0.3, 0.46)), 0.05));
    o.push(add(m.cone([0.0, 0.0, 0.0], [-2.7, 0.0, 0.0], 0.55, cfg.pick(0.3, 0.46)), 0.05));
    o
}

// ---------------------------------------------------------------- base

/// Upright loom: two posts, the cloth beam with the web begun on it, the warp below with its clay weights.
fn loom(cfg: &Cfg) -> Vec<Op> {
    let l = loom_frame();
    let mut o = Vec::new();
    let (w, tall) = (3.75, 13.6);
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([s * w, 0.0, 0.5 * tall], [0.6, 0.6, 0.5 * tall + 0.2], 0.12), 0.04));
        // fork that carries the beam
        o.push(add(l.cone([s * w, 0.0, tall - 0.3], [s * w, -0.95, tall + 0.35], 0.5, 0.5), 0.08));
        o.push(add(l.cuboid([s * w, 0.0, 0.35], [0.75, 1.5, 0.5], 0.15), 0.08));
    }
    let beam = tall - 0.45;
    o.push(add(Disc(l.p(-w - 1.25, 0.0, beam), l.p(w + 1.25, 0.0, beam), 0.75, 0.12), 0.05));
    o.push(add(l.cone([-w, 0.0, 3.6], [w, 0.0, 3.6], cfg.pick(0.45, 0.52), cfg.pick(0.45, 0.52)), 0.05));
    // the web above, the threads below: one sheet with deeper grooves
    let th = cfg.pick(0.4, 0.52);
    let pitch = cfg.pick(0.8, 1.15);
    let (half, fell) = (2.95, 8.1);
    let grain = Noise2::new(0.6, 1712);
    let deep = cfg.pick(0.12, 0.14);
    let warp = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (x, z) = (q[0], q[2]);
        let web = ((z - fell - 0.18 * (3.0 * x).sin()) / 0.3).clamp(0.0, 1.0);
        let relief = web * 0.07 * ((TAU * x / 0.75).cos() * (TAU * z / 0.75).cos() + 0.4 * grain.at(x, z)) + (1.0 - web) * deep * (TAU * x / pitch).cos();
        smax((x.abs() - half).max(z - beam).max(1.6 - z), q[1].abs() - th - relief, 0.12) * 0.8
    };
    let e = l.r.extent(v(half + 0.2, 0.9, 0.5 * tall));
    let c = l.p(0.0, 0.0, 0.5 * tall);
    o.push(add(Func(warp, c - e, c + e), 0.04));
    for x in linspace(-half + 0.6, half - 0.6, cfg.choose(5, 4)) {
        // weights standing on the floor
        o.push(add(Disc(l.p(x, -0.38, 1.0), l.p(x, 0.38, 1.0), 0.72, 0.15), 0.06));
        o.push(add(l.cone([x, 0.0, 1.0], [x, 0.0, 0.0], 0.5, 0.55), 0.1));
        if !cfg.fdm {
            o.push(sub(l.cone([x, -0.75, 1.15], [x, -0.3, 1.15], 0.2, 0.2), 0.03));
        }
    }
    // bands woven into the web
    for z in [fell + 1.1, fell + 1.9, fell + 3.6] {
        o.push(add(l.cuboid([0.0, 0.0, z], [half - 0.05, th + 0.12, cfg.pick(0.3, 0.42)], 0.1), 0.06));
    }
    // sword beater left in the warp
    o.push(add(l.cuboid_r([-0.5, -0.45, fell - 0.7], [3.6, cfg.pick(0.32, 0.5), 0.42], 0.15, rot(0.0, 3.0, 0.0)), 0.05));
    o
}

/// The paw that has the thread.
fn paw() -> V3 {
    kitten_frame().p(-1.9, -1.9, 3.2)
}

/// The kitten on its haunches, one paw up in the thread, two turns of it round its body.
fn kitten(cfg: &Cfg) -> Vec<Op> {
    let k = kitten_frame();
    let l = Local(k.p(-0.05, -0.55, 3.75), k.r * rot(-16.0, 9.0, -10.0), 0.88);
    let mut o = vec![
        add(union![0.6; k.ell([0.0, 0.45, 1.05], [1.35, 1.35, 1.2]), Cone(k.p(0.0, 0.2, 1.3), l.p(0.0, 0.35, -0.5), 1.15, 0.85)], 0.1),
        add(l.ell([0.0, 0.0, 0.0], [1.45, 1.22, 1.18]), 0.25),
        add(l.ell([0.0, -1.0, -0.36], [0.68, 0.52, 0.44]), 0.15),
        add(l.sphere([0.0, -1.5, -0.14], cfg.pick(0.2, 0.3)), 0.05),
        // tail round its feet
        add(k.tube(&[[0.6, 1.4, 0.45], [1.75, 1.0, 0.4], [1.95, -0.2, 0.4], [1.35, -1.2, 0.4]], &[0.5, 0.5, 0.46, cfg.pick(0.38, 0.5)]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.6, -0.88, 0.24], 0.42), 0.04));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 0.58, -1.31, 0.32], [0.13, 0.16, 0.24]), 0.02));
        }
        o.push(add(l.cone([s * 0.88, 0.15, 0.65], [s * 1.35, 0.3, 1.65], 0.62, cfg.pick(0.36, 0.55)), 0.12));
        o.push(sub(l.cone([s * 1.0, -0.42, 0.95], [s * 1.25, -0.2, 1.45], 0.24, 0.14), 0.05));
        // haunch and hind paw
        o.push(add(k.ell([s * 1.05, 0.35, 0.75], [0.62, 1.05, 0.85]), 0.15));
        o.push(add(k.ell([s * 1.0, -0.95, 0.3], [0.45, 0.7, 0.4]), 0.1));
    }
    o.push(add(k.cone([0.55, -0.65, 1.9], [0.5, -1.25, 0.35], 0.52, 0.46), 0.12));
    let paw = paw();
    o.push(add(curve(&[k.p(-0.65, -0.4, 2.1), k.p(-1.35, -1.25, 2.3), paw], &[0.55, 0.5, 0.52]), 0.12));
    o.push(add(Sphere(paw, 0.62), 0.08));
    // the thread: round the body, then off to the ball
    let r = cfg.pick(0.3, 0.46);
    for (z, tilt) in cfg.choose(vec![(1.25, 14.0), (1.75, -12.0)], vec![(1.5, 10.0)]) {
        let m = k.r * rot(tilt, tilt * 0.8, 0.0);
        let line: Vec<V3> = linspace(0.0, 360.0, 19).map(|a: f64| k.p(0.0, 0.3, z) + m * v(1.42 * a.to_radians().sin(), -1.38 * a.to_radians().cos(), 0.0)).collect();
        o.push(add(curve(&line, &[r]), 0.05));
    }
    let ball = at(1.7, -9.0, 0.95);
    o.extend(yarn(cfg, ball, 1.0, rot(20.0, 10.0, 0.0)));
    o.push(add(curve(&[k.p(-1.2, -0.2, 1.4), k.p(-1.9, -0.6, 0.45), mix(k.c, ball, 0.6) + UP * 0.3, ball], &[r]), 0.05));
    o
}

/// Basket with four balls of yarn and the end of one over the rim.
fn wool(cfg: &Cfg) -> Vec<Op> {
    let c = at(-6.9, -4.6, 0.2);
    let mut o = basket(cfg, c, 2.35, 2.9);
    for (i, (x, y, z)) in [(-1.0, 0.6, 2.75), (0.9, 0.95, 2.8), (0.3, -1.0, 2.8), (0.05, 0.25, 3.75)].into_iter().enumerate() {
        let turn = 37.0 * i as f64;
        o.extend(yarn(cfg, c + v(x, y, z), 1.12, rot(turn, 20.0, turn)));
    }
    let r = cfg.pick(0.31, 0.46);
    o.push(add(curve(&[c + v(0.9, -1.6, 3.2), c + v(1.4, -2.2, 3.35), c + v(1.55, -2.45, 1.8), c + v(1.9, -2.7, 0.3), c + v(3.3, -3.0, 0.25)], &[r]), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1712);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(loom(cfg));
    ops.extend(wool(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(cloth(cfg));
    ops.extend(kitten(cfg));
    let crown = head_frame().p(0.0, 0.4, 2.35)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
