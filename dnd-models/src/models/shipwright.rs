//! Shipwright (#1694), Medium NPC, 25 mm base: astride a curved rib he swings his adze back over the shoulder. The ship has
//! no hull yet, but her first passenger is already aboard: a rat with its bundle waits at the end of the rib.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::folk::*;
use crate::kits::rustic::{apron, arm, Hold};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// The yard: the rib lies along y, its worked end ahead of him at -y; x > 0 is his left.
fn yard() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 25.0), 1.0)
}
/// Where he stands, astride the rib.
fn stand() -> Local {
    let y = yard();
    Local(y.p(0.0, 2.6, 0.25), y.r, 1.0)
}
/// Trunk from the pelvis up, wound up to the right for the blow.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.3, 9.2), b.r * rot(0.0, 0.0, -16.0) * rot(7.0, -3.0, 0.0), 1.0)
}
/// Head, bent toward the timber.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.9, 11.6), stand().r * rot(17.0, 5.0, 4.0), 1.06)
}
/// The fists on the haft, in `stand`: the left one near its butt, the right one below the head.
const BUTT: [f64; 3] = [-2.0, -5.5, 14.6];
const NECK: [f64; 3] = [-4.7, -3.0, 17.3];
/// Point of the haft, t mm beyond the right fist toward the head of the adze.
fn haft(t: f64) -> V3 {
    let b = stand();
    let (l, r) = (b.p(BUTT[0], BUTT[1], BUTT[2]), b.p(NECK[0], NECK[1], NECK[2]));
    r + (r - l).unit() * t
}

// ---------------------------------------------------------------- the rib

/// Half width and half depth of the timber, where it ends, and how far it has been worked.
const HALF: (f64, f64) = (1.2, 1.15);
const ENDS: (f64, f64) = (-10.9, 10.3);
const WORKED: f64 = -0.4;

/// Middle of the rib and its slope.
fn sweep(y: f64) -> (f64, f64) {
    (2.9 + 0.028 * (y - 1.0) * (y - 1.0), 0.056 * (y - 1.0))
}
/// Point on the top of the rib, `out` above it.
fn deck(x: f64, y: f64, out: f64) -> V3 {
    let (z, s) = sweep(y);
    yard().p(x, y, z + (HALF.1 + out) * s.hypot(1.0))
}

fn rib(cfg: &Cfg) -> Vec<Op> {
    let l = yard();
    let bark = Noise2::new(1.1, 1694);
    let grain = Noise2::new(0.55, 1695);
    let (deep, rough) = (cfg.pick(0.16, 0.14), cfg.pick(0.24, 0.18));
    let timber = move |p: V3| {
        let q = l.local(p);
        let (z, s) = sweep(q[1]);
        let d = (q[2] - z) / s.hypot(1.0);
        // from the worked face to the waney edge that still has its bark: a step, not a slope
        let k = ((q[1] - WORKED) / 0.5).clamp(0.0, 1.0);
        let worked = smax(q[0].abs() - HALF.0, d.abs() - HALF.1, 0.12)
            // scallops of the adze across the top
            + deep * (1.0 - (TAU * (q[1] + 0.12 * q[0]) / 1.5).cos().abs()) * ((d - 0.5) / 0.4).clamp(0.0, 1.0);
        let raw = q[0].hypot(d) - 1.62 - rough * bark.at(q[1], 2.2 * q[0].atan2(d)) - 0.07 * (7.0 * q[0].atan2(d)).cos();
        let side = worked * (1.0 - k) + raw * k + 0.04 * grain.at(3.0 * d, 0.5 * q[1]);
        smax(side, (ENDS.0 - q[1]).max(q[1] - ENDS.1), 0.15) * 0.78
    };
    let c = l.p(0.0, 0.5 * (ENDS.0 + ENDS.1), 4.6);
    let e = l.r.extent(v(2.2, 0.5 * (ENDS.1 - ENDS.0) + 0.3, 4.3));
    let mut o = vec![add(Func(timber, c - e, c + e), 0.05)];
    // two blocks under it
    for (y, turn) in [(-5.7, 3.0), (6.9, -5.0)] {
        let top = sweep(y).0 - HALF.1 + 0.25;
        o.push(add(l.cuboid_r([0.0, y, 0.5 * top - 0.2], [2.5, 1.25, 0.5 * top + 0.2], 0.15, rot(0.0, 0.0, turn)), 0.05));
        // wedges that keep it from rolling
        for s in [-1.0, 1.0] {
            o.push(add(l.cone([s * 1.55, y, top + 0.15], [s * 2.05, y, top + 0.05], 0.6, cfg.pick(0.32, 0.45)), 0.05));
        }
    }
    // chip still hanging where the last blow went in
    o.push(add(curve(&[deck(0.0, WORKED - 0.1, -0.1), deck(0.0, WORKED - 0.7, 0.45), deck(0.1, WORKED - 0.9, 1.2), deck(0.2, WORKED - 0.3, 1.6)], &[0.62, 0.5, 0.42, cfg.pick(0.32, 0.45)]), 0.08));
    // bolt holes along the worked side
    if !cfg.fdm {
        for y in [-8.6, -5.0, -2.4] {
            let z = sweep(y).0;
            for s in [-1.0, 1.0] {
                o.push(sub(l.cone([s * 1.5, y, z], [s * 0.7, y, z], 0.27, 0.27), 0.03));
            }
        }
    }
    o
}

/// The first passenger, facing the noise, its bundle over the shoulder, the tail over the end of the timber.
fn rat(cfg: &Cfg) -> Vec<Op> {
    let y = yard();
    let foot = deck(0.0, -9.0, -0.08);
    let l = Local(foot, y.r * rot(0.0, 0.0, 158.0), 1.3);
    // the tail lies over the edge: its points are those of the yard
    let q = |x: f64, y1: f64, z: f64| { let p = l.local(y.p(x, y1, z)); [p[0], p[1], p[2]] };
    let z = sweep(-10.0).0 + 1.45;
    let tail = [q(0.1, -9.9, z + 0.3), q(0.5, -10.7, z + 0.35), q(0.6, -11.15, z - 0.8), q(0.2, -11.1, z - 2.4)];
    let mut o = mouse(cfg, &l, &tail);
    // longer nose than a mouse
    o.push(add(l.cone([0.0, -0.75, 1.3], [0.0, -1.2, 1.22], 0.27, cfg.pick(0.18, 0.32)), 0.1));
    // stick and bundle
    let r = cfg.pick(0.3, 0.45) / l.s;
    o.push(add(l.cone([0.55, -0.85, 1.0], [0.75, 1.55, 2.35], r, r), 0.05));
    o.push(add(l.ell([0.78, 1.6, 1.75], [0.75, 0.72, 0.7]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.76, 1.55, 2.4], [0.76 + 0.5 * s, 1.65, 2.8], r, r), 0.06));
    }
    o
}

// ---------------------------------------------------------------- the adze

fn adze(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.48);
    let d = (haft(1.0) - haft(0.0)).unit();
    // the blade points the way the head travels: up while the haft lies back
    let n = UP.perp(d).unit();
    let m = basis(n, d); // x along the edge, y along the haft, z out to the edge
    let end = haft(6.6);
    let l = Local(end, m, 1.0);
    let th = cfg.pick(0.32, 0.45);
    let blade = move |p: V3| {
        let q = l.local(p);
        let t = (q[2] / 3.3).clamp(0.0, 1.0);
        // it widens to the edge and curves toward the hands
        let bend = -0.75 * t * t;
        smax(smax(q[0].abs() - 0.75 - 0.75 * t, (q[1] - bend).abs() - th * (1.35 - 0.35 * t), 0.1), (q[2] - 3.3).max(-0.4 - q[2]), 0.1) * 0.85
    };
    let c = l.p(0.0, -0.3, 1.5);
    let e = m.extent(v(1.8, 1.5, 2.2));
    vec![
        // haft: a swell at the butt so that it does not fly off
        add(Cone(haft(-6.7), end + d * 0.5, r, r), 0.05),
        add(Cone(haft(-6.9), haft(-5.9), r + 0.22, r), 0.12),
        add(l.cuboid([0.0, 0.0, 0.0], [0.82, 0.85, 0.95], 0.2), 0.05),
        // poll behind the eye
        add(l.cuboid([0.0, 0.0, -1.2], [0.6, 0.55, 0.6], 0.12), 0.08),
        add(Func(blade, c - e, c + e), 0.1),
    ]
}

// ---------------------------------------------------------------- the shipwright

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let l = head_frame();
    let mut o = Vec::new();
    for (s, x, y, turn) in [(1.0, 3.3, -1.1, 0.25), (-1.0, -3.3, 1.3, -0.45)] {
        let (hip, a, f) = (t.p(1.55 * s, 0.1, -0.2), b.p(x, y, 1.2), b.dir(turn, -1.0, 0.0));
        let (k, a) = two_bone(hip, a, 4.4, 4.3, b.dir(0.35 * s, -1.0, 0.0));
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(hip, k, 1.95, 1.45), Cone(k, mix(k, a, 0.55), 1.42, 1.3)], 0.3));
        // trousers rolled above the ankle
        o.push(add(hoop(mix(k, a, 0.58), d, 1.12, cfg.pick(0.45, 0.52)), 0.08));
        o.push(add(Cone(mix(k, a, 0.55), a, 0.95, 0.8), 0.06));
        o.extend(shoe(a, f, 1.12));
        // patch on the knee
        let n = b.dir(0.25 * s, -1.0, 0.1).perp(d).unit();
        o.push(add(Ellipsoid(k + n * 1.12, v(0.85, cfg.pick(0.42, 0.5), 0.95), basis(d, n)), 0.05));
    }
    let shirt = Gown {
        rows: vec![[-2.0, 3.1, 2.7, 0.0, 0.1], [0.0, 2.95, 2.5, 0.0, 0.0], [2.4, 3.05, 2.45, 0.0, 0.0], [5.0, 3.7, 2.7, 0.0, 0.05], [7.0, 3.55, 2.4, 0.0, 0.2], [8.4, 2.3, 1.85, 0.0, 0.25], [9.2, 1.55, 1.4, 0.0, 0.1]],
        folds: |a: f64, z: f64| 0.09 * (5.0 * a + 1.3 * z).cos(),
        frame: t,
    };
    // canvas, short enough to clear the timber
    let sheet = Gown {
        rows: vec![[-3.6, 3.75, 3.65, 0.0, -0.2], [-1.8, 3.5, 3.2, 0.0, -0.05], [0.0, 3.3, 2.85, 0.0, 0.0], [2.4, 3.4, 2.8, 0.0, 0.0], [5.0, 4.0, 3.0, 0.0, 0.05], [6.6, 3.85, 2.75, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((0.4 - z) / 3.0).clamp(0.0, 1.0) * 0.16 * (6.0 * a + 0.4).cos(),
        frame: t,
    };
    let mut trim = vec![
        add(shirt.band(-180.0, 180.0, -1.85, 0.0, cfg.pick(0.3, 0.42)), 0.1),
        add(sheet.band(-180.0, 180.0, 0.4, -0.05, cfg.pick(0.42, 0.52)), 0.12),
    ];
    for s in [-1.0, 1.0] {
        // straps over the shoulders, crossed behind, and the bow
        trim.push(add(t.tube(&[[1.55 * s, -2.55, 6.2], [2.0 * s, -1.6, 7.9], [1.75 * s, 0.6, 8.6], [0.9 * s, 2.5, 7.0], [-0.5 * s, 2.8, 4.6], [-1.6 * s, 2.7, 0.7]], &[cfg.pick(0.4, 0.5)]), 0.12));
        trim.push(add(t.tube(&[[0.0, 2.9, 0.4], [s * 0.95, 3.4, 1.1], [s * 1.7, 3.15, 0.5], [s * 0.85, 3.05, 0.1], [0.0, 2.9, 0.4]], &[cfg.pick(0.33, 0.5)]), 0.06));
    }
    // pocket on the bib with the folding rule, one joint folded out
    let (p, n) = sheet.on(14.0, 3.7, 0.12);
    let m = Local(p, basis(t.r.0[2], n), 1.0);
    trim.push(add(m.cuboid([0.0, 0.0, 0.0], [1.05, cfg.pick(0.36, 0.48), 0.95], 0.12), 0.08));
    let (w, th) = (cfg.pick(0.36, 0.48), cfg.pick(0.3, 0.45));
    trim.push(add(m.cuboid_r([0.25, 0.12, 1.5], [w, th, 1.55], 0.08, rot(0.0, 8.0, 0.0)), 0.04));
    trim.push(add(m.cone([0.46, 0.0, 2.85], [0.46, 0.5, 2.85], 0.42, 0.42), 0.04));
    trim.push(add(m.cuboid_r([-0.32, 0.18, 2.2], [w, th, 1.15], 0.08, rot(0.0, 52.0, 0.0)), 0.04));
    // caulking mallet, head up, and the iron beside it, through the string at his left hip
    let (p, n) = sheet.on(82.0, 0.2, 0.45);
    let m = Local(p, basis(t.r.0[2], n) * rot(0.0, 10.0, 0.0), 1.0);
    let rh = cfg.r_haft(0.42);
    trim.push(add(m.cone([0.0, 0.0, 1.4], [0.0, 0.0, -3.4], rh, rh), 0.05));
    trim.push(add(Disc(m.p(-1.9, 0.1, 1.45), m.p(1.9, 0.1, 1.45), 0.68, 0.12), 0.05));
    for x in [-1.45, 1.45] {
        trim.push(add(hoop(m.p(x, 0.1, 1.45), m.dir(1.0, 0.0, 0.0), 0.62, cfg.pick(0.25, 0.36)), 0.04));
    }
    let (p, n) = sheet.on(114.0, 0.2, 0.4);
    let m = Local(p, basis(t.r.0[2], n), 1.0);
    trim.push(add(m.cone([0.0, 0.0, 1.1], [0.0, 0.0, -1.0], cfg.pick(0.36, 0.48), cfg.pick(0.34, 0.48)), 0.05));
    trim.push(add(m.sphere([0.0, 0.0, 1.2], 0.55), 0.05));
    trim.push(add(m.cuboid([0.0, 0.0, -1.7], [0.85, cfg.pick(0.32, 0.46), 0.85], 0.12), 0.12));

    o.push(add(Cone(t.p(0.0, 0.2, 8.0), l.p(0.0, 0.4, -1.1), 1.75, 1.6), 0.4));
    o.push(add(shirt, 0.25));
    o.extend(apron(cfg, sheet, &[(-3.6, 3.1), (-1.8, 2.95), (0.6, 2.7), (2.2, 2.2), (6.6, 1.75)]));
    o.extend(trim);
    let (l0, r0) = (b.p(BUTT[0], BUTT[1], BUTT[2]), haft(0.0));
    let ax = haft(1.0) - haft(0.0);
    let rh = cfg.r_haft(0.48);
    let left = Hold { c: l0, axis: ax, rh, out: b.dir(0.73, 0.05, 0.68), thumb: 1.0 };
    let right = Hold { c: r0, axis: ax, rh, out: b.dir(-0.35, 0.5, -0.8), thumb: 1.0 };
    for (s, hold, elbow) in [(-1.0, right, b.dir(-1.0, 0.0, -1.0)), (1.0, left, b.dir(1.0, 0.0, 1.0))] {
        o.extend(arm(cfg, t.p(3.35 * s, 0.15, 7.0), hold, elbow, 1.13, 1.18).0);
    }
    o
}

/// Tongue between the teeth, short beard, knitted cap, the stub of a pencil behind the left ear.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.0, -0.14), (0.62, 0.42), 0.15);
    // tongue in the corner of the mouth
    o.push(add(l.ell([0.42, -2.2, -1.32], [0.27, 0.42, 0.24]), 0.05));
    for s in [-1.0, 1.0] {
        // brows drawn down
        o.push(add(l.tube(&[[s * 0.28, -2.18, 0.48], [s * 0.85, -2.12, 0.72], [s * 1.45, -1.65, 0.62]], &[cfg.pick(0.27, 0.42), cfg.pick(0.32, 0.44), cfg.pick(0.27, 0.42)]), 0.08));
        // moustache
        o.extend(lock(cfg, &l, &[[s * 0.12, -2.25, -0.88], [s * 0.7, -2.15, -1.0], [s * 1.2, -1.75, -1.45]], [0.0, -0.3, 1.0], 0.2, 2, (0.27, 0.27), 0.06));
        // hair below the cap
        for (y, z) in [(0.7, -0.9), (1.4, -1.0), (2.0, -0.9)] {
            let x = s * (1.95 - 0.35 * (y - 0.4) * (y - 0.4));
            o.push(add(l.tube(&[[x * 0.95, y, 0.6], [x, y + 0.1, -0.1], [x * 0.88, y + 0.15, z]], &[cfg.pick(0.42, 0.5), cfg.pick(0.38, 0.5), cfg.pick(0.28, 0.45)]), 0.1));
        }
    }
    // the beard runs from ear to ear, in locks that point down
    let n = cfg.choose(13, 8);
    for (i, a) in linspace(-84.0, 84.0, n).enumerate() {
        let (s, c) = f64::to_radians(a).sin_cos();
        let z = -1.75 + 1.25 * (1.0 - c);
        let drop = 1.05 + 0.35 * c + 0.14 * (i % 2) as f64;
        o.push(add(l.tube(&[[1.55 * s, -0.35 - 1.35 * c, z], [1.65 * s, -0.4 - 1.6 * c, z - 0.55 * drop], [1.35 * s, -0.45 - 1.6 * c, z - drop]], &[0.55, 0.48, cfg.pick(0.28, 0.48)]), 0.14));
    }
    // cap: ribbed crown, rolled edge
    let cap = move |p: V3| {
        let q = l.local(p);
        let r = v(q[0] / 2.1, (q[1] - 0.2) / 2.3, (q[2] - 0.75) / 2.15).len();
        let a = q[0].atan2(-q[1]);
        let rib = 0.07 * (16.0 * a).cos() * ((3.0 - q[2]) / 0.8).clamp(0.0, 1.0);
        smax((r - 1.0) * 2.05 - rib, 0.95 - q[2] - 0.12 * q[1], 0.15) * 0.8 * l.s
    };
    o.push(add(Func(cap, l.p(0.0, 0.2, 1.6) - V3::splat(3.2), l.p(0.0, 0.2, 1.6) + V3::splat(3.2)), 0.06));
    let rim: Vec<[f64; 3]> = linspace(-180.0, 180.0, 25).map(|a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let y = 0.2 - 2.3 * c;
        [2.08 * s, y, 1.15 - 0.12 * y]
    }).collect();
    o.push(add(l.tube(&rim, &[cfg.pick(0.5, 0.56)]), 0.06));
    // pencil
    let r = cfg.pick(0.3, 0.45);
    o.push(add(l.cone([2.32, -1.55, 0.25], [2.42, 1.1, 0.72], r, r), 0.05));
    o.push(add(l.cone([2.32, -1.5, 0.26], [2.28, -2.15, 0.14], r * 0.95, cfg.pick(0.2, 0.4)), 0.03));
    o
}

// ---------------------------------------------------------------- yard

/// Bucket of pitch with the brush standing in it; it has run over the rim.
fn pitch(cfg: &Cfg) -> Vec<Op> {
    let y = yard();
    let c = y.p(-6.9, -2.6, 0.1);
    let (r, h) = (1.95, 3.5);
    let n = 12.0;
    let deep = cfg.pick(0.13, 0.12);
    let staves = move |p: V3| {
        let q = p - c;
        let (d, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r0 = r + 0.12 * q[2];
        let joint = deep * (1.0 - (0.5 * n * a).sin().abs() / 0.22).clamp(0.0, 1.0);
        smax(smax(d - r0 + joint, q[2] - h, 0.1), -(d - r0 + 0.6).max(h - 0.75 - q[2]), 0.1) * 0.85
    };
    let e = r + 0.7;
    let mut o = vec![add(Func(staves, c + v(-e, -e, -0.5), c + v(e, e, h + 0.2)), 0.04)];
    for z in [0.75, 2.6] {
        o.push(add(hoop(c + UP * z, UP, r + 0.12 * z, cfg.pick(0.28, 0.4)), 0.04));
    }
    // skin of the pitch, and what ran down outside
    let front = |a: f64, d: f64, z: f64| c + v(a.cos() * d, a.sin() * d, z);
    let rim = r + 0.12 * h;
    for (a, low) in [(-1.9f64, 1.5), (-1.45, 0.4), (-0.5, 2.0)] {
        let t = cfg.pick(0.36, 0.48);
        o.push(add(curve(&[front(a, rim - 0.8, h - 0.7), front(a, rim - 0.2, h + 0.12), front(a, rim + 0.12, h - 0.7), front(a, r + 0.12 * low + 0.12, low)], &[t]), 0.1));
        o.push(add(Sphere(front(a, r + 0.12 * low + 0.16, low), t + 0.13), 0.08));
    }
    o.push(add(Ellipsoid(front(-1.45, r + 0.5, 0.15), v(0.95, 0.75, 0.35), rot(0.0, 0.0, 10.0)), 0.1));
    // brush: bristles in the pitch, the handle against the rim
    let foot = c + v(0.35, 0.3, 2.6);
    let top = c + v(-1.9, -0.6, 8.2);
    let r = cfg.r_haft(0.42);
    o.push(add(Cone(foot, top, r, r), 0.05));
    o.push(add(Cone(foot, mix(foot, top, 0.28), 0.95, 0.62), 0.1));
    o.push(add(hoop(mix(foot, top, 0.27), top - foot, 0.55, cfg.pick(0.3, 0.4)), 0.05));
    o
}

/// Tarred oakum for the seams, laid in a coil, one end loose.
fn oakum(cfg: &Cfg) -> Vec<Op> {
    let y = yard();
    let c = y.p(7.2, 0.6, 0.35);
    let r = cfg.pick(0.52, 0.58);
    let turns = 3.0;
    let coil: Vec<V3> = linspace(0.0, 1.0, 61).map(|t| {
        let a = TAU * turns * t;
        let d = 1.75 - 0.12 * (a * 0.5).sin();
        c + v(d * a.cos(), d * a.sin(), 0.15 + 0.82 * turns * t)
    }).collect();
    let mut o = vec![
        add(crate::sdf::Tube::new(&coil, &[r; 61], true), 0.05),
        add(Disc(c - UP * 0.5, c + UP * 1.7, 1.5, 0.2), 0.05),
        add(curve(&[c + v(1.6, -0.6, 0.1), c + v(2.2, -1.9, 0.05), c + v(1.6, -3.0, 0.0), c + v(0.4, -3.3, 0.0)], &[r, r, cfg.pick(0.42, 0.5)]), 0.05),
    ];
    // twist of the strand
    if !cfg.fdm {
        for i in (2..59).step_by(2) {
            let d = (coil[i + 1] - coil[i - 1]).unit();
            let out = (coil[i] - c).perp(UP).unit();
            let up = d.cross(out).unit();
            o.push(sub(Cone(coil[i] + out * 0.5 + up * 0.35 - d * 0.18, coil[i] + out * 0.5 - up * 0.35 + d * 0.18, 0.09, 0.09), 0.03));
        }
    }
    o
}

/// Shavings and chips: curls that lie where they fell.
fn shavings(cfg: &Cfg) -> Vec<Op> {
    let y = yard();
    let mut rng = Rng::new(1694);
    let mut o = Vec::new();
    let r = cfg.pick(0.27, 0.42);
    for (i, (x, y0)) in [(2.7, -4.2), (3.4, -6.6), (-3.0, -4.6), (-3.2, -7.3), (2.5, -8.6), (5.6, -4.3), (-2.9, -0.4), (3.2, 5.0), (-4.3, 5.6)].into_iter().enumerate() {
        let c = y.p(x, y0, 0.5);
        let a = rng.uniform(0.0, PI);
        let d = v(a.cos(), a.sin(), 0.0);
        if i % 3 == 2 {
            // flat chip
            o.push(add(crate::sdf::Cuboid(c - UP * 0.25, v(0.85, 0.5, cfg.pick(0.28, 0.4)), 0.1, rot(0.0, rng.uniform(4.0, 12.0), a.to_degrees())), 0.05));
            continue;
        }
        let side = d.cross(UP);
        let big = rng.uniform(0.6, 0.75);
        let curl: Vec<V3> = linspace(0.0, 1.0, 15).map(|t| {
            let g = -0.5 * PI + 1.35 * TAU * t;
            c + d * (1.7 * (t - 0.5)) + side * (big * g.cos()) + UP * (0.05 + big * (1.0 + g.sin()) - 0.35)
        }).collect();
        o.push(add(crate::sdf::Tube::new(&curl, &[r; 15], true), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Earth, 1694);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| 0.1 + relief(x, y))];
    ops.extend(rib(cfg));
    ops.extend(rat(cfg));
    ops.extend(pitch(cfg));
    ops.extend(oakum(cfg));
    ops.extend(shavings(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(adze(cfg));
    let crown = head_frame().p(0.0, 0.2, 2.9)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.12), DIAM)?, &[("crown", crown)])
}
