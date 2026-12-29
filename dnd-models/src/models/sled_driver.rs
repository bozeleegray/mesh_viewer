//! Sled Driver (#1702), human, Medium NPC, 25 mm base: he points the way with the stock of his whip. The lead dog knows a better
//! one, and only his grip on the harness keeps the two of them on the same snow. The pup on the sled sides with the dog.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{boot_leg, circle, coat, fur, hem_fur, hood, sleeve, snowshoe};
use crate::kits::city::brows;
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.7;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Middle line of dog and sled, and the two runners.
const TRACK: f64 = -6.1;
const RUNNERS: [f64; 2] = [TRACK - 1.7, TRACK + 1.7];

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, leaning away from the pull.
fn trunk() -> Local {
    Local(at(1.6, 1.4, 9.7), rot(8.0, 9.0, 0.0), 1.0)
}
/// Looking where he points.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.2, 11.4), rot(0.0, 0.0, 26.0) * rot(-2.0, -4.0, 0.0), 1.03)
}
/// The dog: origin on the snow under its middle, its nose toward the viewer's left.
fn dog_frame() -> Local {
    Local(at(-0.6, TRACK, SNOW - 0.05), rot(0.0, 0.0, -90.0), 1.0)
}
/// The handle on the harness, in his right hand.
fn handle() -> V3 {
    at(-1.7, -4.75, 10.7)
}
/// The left hand on the whip, and the way the stock points.
fn whip() -> (V3, V3) {
    (at(7.4, -4.2, 18.2), v(0.36, -0.5, 0.79).unit())
}

// ---------------------------------------------------------------- base

/// Packed snow with the tracks of the runners, and the furrows of the dog's paws between them.
fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1702), Noise2::new(0.8, 1703));
    let fine = cfg.pick(0.07, 0.03);
    ground(base_dims(DIAM).2, 1.6, move |x, y| {
        let mut z = SNOW + 0.2 * big.at(x, y) + fine * small.at(x, y);
        for r in [RUNNERS[0], RUNNERS[1], 7.2, 10.2] {
            // the second pair of tracks passed behind him earlier
            let d = (y - r - 0.12 * (0.5 * x).sin()) / 0.42;
            z += -0.42 * (-d.powi(4)).exp() + 0.16 * (-((d.abs() - 1.7) / 0.5).powi(2)).exp();
        }
        z
    })
}

/// The upturned nose of the sled at the edge of the base: runners, bow, slats, and the load with the pup.
fn sled(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.pick(0.42, 0.52);
    let mut o = Vec::new();
    for y in RUNNERS {
        let line = [at(12.3, y, SNOW + 0.1), at(9.2, y, SNOW + 0.1), at(7.4, y, SNOW + 0.75), at(6.5, y, SNOW + 2.3), at(6.9, y, SNOW + 4.1)];
        o.push(add(curve(&line, &[r + 0.06]), 0.06));
        o.push(add(Cone(at(8.6, y, SNOW), at(8.6, y, SNOW + 2.5), r, r), 0.08)); // stanchion
        o.push(add(Cone(at(6.55, y, SNOW + 2.5), at(12.0, y, SNOW + 2.5), r, r), 0.08));
    }
    let [a, b] = RUNNERS;
    o.push(add(Cone(at(6.9, a, SNOW + 4.1), at(6.9, b, SNOW + 4.1), r + 0.12, r + 0.12), 0.08));
    for x in cfg.choose(vec![7.5, 8.6, 9.7], vec![7.7, 9.4]) {
        o.push(add(Cuboid(at(x, TRACK, SNOW + 2.55), v(0.42, 1.95, cfg.pick(0.3, 0.42)), 0.12, M3::ID), 0.05));
    }
    // bundle of hides, corded
    let l = Local(at(9.6, TRACK, SNOW + 3.7), rot(0.0, 0.0, 6.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.6, 1.75, 1.1], 0.75), 0.08));
    let cord = cfg.pick(0.27, 0.42);
    o.push(add(l.tube(&[[-1.55, -0.95, -0.9], [-1.5, -0.95, 0.75], [0.0, -0.95, 1.15], [1.5, -0.95, 0.8]], &[cord]), 0.05));
    // the pup: chest on the bundle, forepaws over its edge, nose the way the dog wants to go
    let p = Local(l.p(-0.2, 0.35, 1.0), rot(0.0, 0.0, -84.0), 1.0);
    o.push(add(union![0.4; p.ell([0.0, 0.5, 0.35], [0.95, 1.15, 0.85]), p.cone([0.0, 0.0, 0.8], [0.0, -0.45, 1.6], 0.75, 0.68)], 0.12));
    let h = Local(p.p(0.0, -0.6, 2.1), p.r * rot(-8.0, 0.0, 0.0), 0.72);
    o.extend(dog_head(cfg, &h, false));
    for s in SIDES {
        o.push(add(p.tube(&[[s * 0.5, -0.3, 0.6], [s * 0.55, -1.2, 0.45], [s * 0.55, -1.75, -0.1]], &[0.42, cfg.pick(0.36, 0.45)]), 0.08));
    }
    o
}

// ---------------------------------------------------------------- the dog

/// Head of a sled dog in the frame h: origin in the skull, the muzzle along -y, nose at -2.6. `pull`: the mouth is open and
/// the tongue flies.
fn dog_head(cfg: &Cfg, h: &Local, pull: bool) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.15, 1.2, 1.05]), 0.15),
        add(h.cone([0.0, -0.75, -0.12], [0.0, -2.2, -0.3], 0.62, 0.43), 0.16),
        add(h.ell([0.0, -2.6, -0.12], [0.33, 0.27, 0.27]), 0.05),
    ];
    if pull {
        o.push(add(h.cone([0.0, -0.5, -0.65], [0.0, -1.95, -1.3], 0.48, cfg.pick(0.32, 0.4)), 0.12));
        o.push(add(h.tube(&[[0.0, -1.2, -0.85], [0.15, -2.1, -0.98], [0.55, -2.35, -1.45], [0.75, -2.0, -2.0]], &[0.36, cfg.pick(0.34, 0.42), cfg.pick(0.36, 0.45)]), 0.06));
    } else {
        o.push(sub(h.tube(&[[-0.5, -1.4, -0.48], [-0.3, -2.45, -0.5], [0.3, -2.45, -0.5], [0.5, -1.4, -0.48]], &[cfg.pick(0.1, 0.15)]), 0.03));
    }
    for s in SIDES {
        o.push(add(h.ell([s * 0.85, 0.05, -0.4], [0.5, 0.75, 0.6]), 0.15)); // cheek ruff
        let (root, tip) = if pull { ([s * 0.66, 0.35, 0.65], [s * 0.95, 1.15, 1.75]) } else { ([s * 0.62, 0.1, 0.7], [s * 0.8, 0.0, 1.95]) };
        o.push(add(h.cone(root, tip, 0.55, cfg.pick(0.26, 0.42) / h.s), 0.1));
        o.push(add(h.sphere([s * 0.5, -0.95, 0.3], cfg.pick(0.24, 0.32)), 0.03));
        if !cfg.fdm {
            // hollow of the ear, brow of the mask
            o.push(sub(h.cone([s * 0.68, root[1] - 0.42, 0.95], [s * 0.82, tip[1] - 0.3, tip[2] - 0.35], 0.22, 0.1), 0.05));
            o.push(sub(h.tube(&[[s * 0.15, -0.85, 0.75], [s * 0.6, -0.72, 0.85], [s * 1.0, -0.3, 0.5]], &[0.1]), 0.05));
        }
    }
    o
}

/// Leg through four joints with a paw.
fn dog_leg(cfg: &Cfg, l: &Local, j: [[f64; 3]; 4], r: [f64; 4]) -> Vec<Op> {
    let q = j[3];
    let mut o = vec![add(union![0.35; l.cone(j[0], j[1], r[0], r[1]), l.cone(j[1], j[2], r[1], r[2]), l.cone(j[2], j[3], r[2], r[3])], 0.25)];
    o.push(add(l.ell([q[0], q[1] - 0.3, 0.42], [0.55, 0.75, 0.42]), 0.12));
    if !cfg.fdm {
        for x in [-0.17, 0.17] {
            o.push(sub(l.cone([q[0] + x, q[1] - 1.08, 0.55], [q[0] + x, q[1] - 0.65, 0.8], 0.07, 0.07), 0.03));
        }
    }
    o
}

/// Lead dog, all its weight in the harness: chest low, hind legs stretched, tail over the back.
fn dog(cfg: &Cfg) -> Vec<Op> {
    let l = dog_frame();
    let mut o = vec![
        add(union![0.9; l.ell([0.0, -2.3, 5.2], [1.65, 2.0, 1.9]), l.ell([0.0, 0.3, 5.5], [1.4, 2.3, 1.5]), l.ell([0.0, 2.7, 5.9], [1.5, 1.6, 1.6])], 0.1),
        add(union![0.6; l.cone([0.0, -3.2, 5.9], [0.0, -5.0, 7.2], 1.55, 1.2), l.ell([0.0, -4.0, 6.0], [1.5, 1.2, 1.5])], 0.4),
        add(l.tube(&[[0.0, 3.8, 6.9], [0.1, 4.9, 8.0], [0.3, 4.5, 9.5], [0.5, 3.1, 9.9], [0.6, 2.1, 9.2]], &[0.65, 0.95, 1.0, 0.85, cfg.pick(0.4, 0.55)]), 0.2),
    ];
    for s in SIDES {
        // forelegs dig in one after the other
        let dy = if s > 0.0 { -1.5 } else { 0.3 };
        o.extend(dog_leg(cfg, &l, [[s * 1.0, -2.6, 4.6], [s * 1.1, -1.9 + 0.3 * dy, 3.0], [s * 1.05, -2.7 + 0.8 * dy, 1.4], [s * 1.0, -2.6 + dy, 0.5]], [1.0, 0.72, 0.55, 0.52]));
        let hy = if s > 0.0 { 1.6 } else { 0.4 };
        o.extend(dog_leg(cfg, &l, [[s * 0.95, 2.7, 5.4], [s * 1.2, 1.9 + 0.4 * hy, 3.5], [s * 1.05, 3.7 + 0.8 * hy, 2.1], [s * 1.0, 3.2 + hy, 0.5]], [1.3, 0.9, 0.52, 0.52]));
    }
    // coat: tufts in rows, longest on the ruff and the breeches
    let t = |r: f64| cfg.pick(r, r.max(0.5));
    for (row, y) in cfg.choose(vec![-3.6, -2.5, -1.4, -0.3, 0.8, 1.9, 3.0], vec![-3.0, 0.2, 2.6]).into_iter().enumerate() {
        let (rx, rz, z) = (interp(y, &[(-3.6, 1.45), (-2.3, 1.63), (0.3, 1.42), (2.7, 1.5), (3.4, 1.3)]), interp(y, &[(-3.6, 1.6), (-2.3, 1.88), (0.3, 1.52), (2.7, 1.6), (3.4, 1.4)]), interp(y, &[(-3.6, 5.7), (-2.3, 5.2), (0.3, 5.5), (2.7, 5.9), (3.4, 5.9)]));
        for i in 0..cfg.choose(12, 7) {
            let a = (i as f64 + 0.5 * (row % 2) as f64) * std::f64::consts::TAU / cfg.pick(12.0, 7.0);
            let (s, c) = a.sin_cos();
            let q = |k: f64, dy: f64| [k * rx * s, y + dy, z + k * rz * c - 0.15 * dy];
            o.push(add(l.tube(&[q(0.9, 0.0), q(1.02, 0.55), q(1.06, 1.15)], &[t(0.36), t(0.36), cfg.pick(0.25, 0.48)]), cfg.pick(0.1, 0.25)));
        }
    }
    for i in 0..cfg.choose(9, 5) {
        let a = (i as f64 + 0.5) * std::f64::consts::TAU / cfg.pick(9.0, 5.0);
        let (s, c) = a.sin_cos();
        o.push(add(l.tube(&[[1.15 * s, -4.9, 7.0 + 1.1 * c], [1.55 * s, -4.3, 6.55 + 1.5 * c], [1.75 * s, -3.4, 5.95 + 1.75 * c]], &[t(0.42), t(0.42), cfg.pick(0.28, 0.5)]), cfg.pick(0.12, 0.25)));
    }
    o.extend(harness(cfg, &l));
    o.extend(dog_head(cfg, &Local(l.p(0.0, -5.7, 7.75), l.r * rot(6.0, 0.0, 0.0), 1.0), true));
    o
}

/// Collar, girth, straps along the flanks, and the handle in his fist; the line runs back to the sled.
fn harness(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.36, 0.5);
    let ring = |y0: f64, y1: f64, z: f64, rx: f64, rz: f64| -> Vec<[f64; 3]> {
        linspace(0.0, std::f64::consts::TAU, 21).map(|a| [rx * a.sin(), 0.5 * (y0 + y1) + 0.5 * (y0 - y1) * a.cos(), z + rz * a.cos()]).collect()
    };
    let mut o = vec![
        add(l.tube(&ring(-2.9, -4.2, 5.75, 1.85, 2.0), &[r + 0.12]), 0.06),
        add(l.tube(&ring(-0.8, -0.8, 5.4, 1.72, 1.85), &[r]), 0.06),
    ];
    for s in SIDES {
        o.push(add(l.tube(&[[s * 1.85, -3.4, 5.7], [s * 1.78, -0.8, 5.6], [s * 1.7, 2.0, 5.9], [s * 1.35, 3.9, 6.0], [0.0, 4.75, 5.9]], &[r]), 0.06));
    }
    let h = handle();
    let t = cfg.r_haft(0.4);
    // two straps up to the handle: from the collar and from the girth
    o.push(add(curve(&[l.p(0.0, -3.0, 7.5), h - v(1.35, 0.0, 0.25), h - v(0.7, 0.0, 0.0)], &[t]), 0.06));
    o.push(add(curve(&[l.p(0.0, -0.7, 7.2), h + v(1.35, 0.0, -0.25), h + v(0.7, 0.0, 0.0)], &[t]), 0.06));
    o.push(add(Cone(h - v(1.1, 0.0, 0.0), h + v(1.1, 0.0, 0.0), t, t), 0.05));
    // the line, taut, tied round the bow of the sled
    let bow = at(6.9, TRACK, SNOW + 4.1);
    let line = cfg.pick(0.31, 0.46);
    o.push(add(Cone(l.p(0.0, 4.6, 5.9), bow, line, line), 0.06));
    o.push(add(hoop(bow, v(0.0, 1.0, 0.0), cfg.pick(0.56, 0.66), line), 0.05));
    o
}

// ---------------------------------------------------------------- the driver

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = Vec::new();
    // right foot braced against the pull, left one behind it
    o.extend(boot_leg(cfg, t.p(-1.4, 0.2, -0.4), at(-0.9, -0.3, SNOW + 1.22), v(-0.35, -1.0, 0.0), v(-0.35, -1.0, 0.2), 1));
    o.extend(boot_leg(cfg, t.p(1.4, 0.2, -0.4), at(5.0, 1.9, SNOW + 1.22), v(0.5, -1.0, 0.0), v(0.5, -1.0, 0.2), 2));
    // rags wound round the boots
    for (a, k) in [(at(-0.9, -0.3, SNOW + 1.9), v(0.12, 0.1, 1.0)), (at(5.0, 1.9, SNOW + 1.9), v(-0.2, 0.0, 1.0))] {
        for (i, h) in cfg.choose(vec![0.0, 0.8, 1.6], vec![0.2, 1.4]).into_iter().enumerate() {
            let tilt = if i % 2 == 0 { 0.3 } else { -0.3 };
            o.push(add(hoop(a + k * h, k + v(tilt, 0.1, 0.0), 1.22, cfg.pick(0.28, 0.42)), 0.06));
        }
    }
    let c = coat(t, -2.9, 0.9, 0.08);
    let mut trim = hem_fur(cfg, &c, 3);
    // belt with a knife; toggles down the front
    trim.push(add(c.band(0.0, 360.0, 1.1, 0.12, cfg.pick(0.46, 0.55)), 0.1));
    trim.push(add(hoop(c.on(0.0, 1.1, 0.45).0, c.on(0.0, 1.1, 0.0).1, 0.66, cfg.pick(0.28, 0.4)), 0.05));
    trim.push(sub(curve(&c.line(&[(0.0, 8.0), (0.0, 5.0), (0.0, 2.0)], 0.06), &[cfg.pick(0.14, 0.2)]), 0.06));
    for z in [3.0, 4.6, 6.2] {
        let (q, n) = c.on(0.0, z, 0.22);
        let w = n.cross(UP).unit() * 0.75;
        trim.push(add(Cone(q - w, q + w, cfg.pick(0.32, 0.48), cfg.pick(0.32, 0.48)), 0.05));
    }
    let k = c.line(&[(62.0, 1.6), (66.0, -0.6), (68.0, -2.2)], 0.4);
    trim.push(add(Cone(k[0], k[1], cfg.pick(0.4, 0.5), 0.5), 0.05));
    trim.push(add(Cone(k[1], k[2], 0.56, cfg.pick(0.36, 0.5)), 0.05));
    let strap = cfg.pick(0.34, 0.46);
    for s in SIDES {
        trim.push(add(curve(&c.line(&[(s * 20.0, 7.9), (s * 42.0, 6.4), (s * 78.0, 4.4), (s * 140.0, 4.2), (180.0 * s, 5.0)], 0.1), &[strap]), 0.06));
    }
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.6, 1.45), 0.4));
    o.push(add(t.cone([-2.7, 0.1, 7.0], [2.7, 0.1, 7.0], 1.6, 1.6), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    let (p, x) = circle(t.p(0.0, 0.15, 8.5), t.r, 2.0, 1.9);
    o.extend(fur(cfg, &p, &x, 0.62, 0.85, UP * -0.5, 4));
    // snowshoes crossed on his back, tails down
    for (s, y) in [(-1.0, 3.05), (1.0, 3.75)] {
        o.extend(snowshoe(cfg, Local(t.p(0.35 * s, y, 5.4), t.r * rot(0.0, s * 24.0, 0.0) * rot(-90.0, 0.0, 0.0), 1.0), -4.3, 4.7));
    }
    o.push(add(t.cone([0.0, 2.0, 5.2], [0.0, 4.1, 5.2], 0.7, 0.55), 0.1));
    // arms
    o.extend(sleeve(cfg, -1.0, t.p(-3.05, 0.1, 6.9), handle(), v(1.0, 0.0, 0.0), cfg.r_haft(0.4), v(-1.0, 0.3, -0.3), true, 5));
    let (h, d) = whip();
    o.extend(sleeve(cfg, 1.0, t.p(3.05, 0.1, 6.9), h, d, cfg.r_haft(0.45), v(1.0, 0.4, -0.8), true, 6));
    o
}

/// Whip: the stock with its bound grip; the lash is caught up in loops and tied to the butt.
fn lash(cfg: &Cfg) -> Vec<Op> {
    let (h, d) = whip();
    let r = cfg.r_haft(0.45);
    let (butt, tip) = (h - d * 2.0, h + d * 4.9);
    let mut o = vec![add(Cone(butt, tip, r + 0.04, r), 0.05), add(Sphere(butt, r + 0.22), 0.06), add(Sphere(tip, r + 0.12), 0.05)];
    for i in 0..cfg.choose(4, 2) {
        o.push(add(hoop(h + d * (1.5 + 0.5 * i as f64), d, r + 0.03, cfg.pick(0.22, 0.32)), 0.04));
    }
    let t = cfg.pick(0.3, 0.46);
    let out = v(0.9, 0.3, 0.0);
    for k in cfg.choose(vec![0.55, 1.0], vec![0.8]) {
        o.push(add(curve(&[tip, mix(tip, butt, 0.2) + out * (1.0 * k) - UP * 0.5, mix(tip, butt, 0.65) + out * (1.5 * k) - UP * (1.9 * k), butt + out * (0.7 * k) - UP * (1.3 * k), butt], &[t]), 0.05));
    }
    o
}

/// Shouting against the wind of the dog's opinion; beard and brows white with frost.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.1, 0.0), (0.5, 0.46), 0.0);
    o.extend(brows(cfg, &l, [(0.46, 0.72), (0.42, 0.8)], 0.27));
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    // beard
    for x in cfg.choose(vec![-1.25, -0.75, -0.25, 0.25, 0.75, 1.25], vec![-1.0, 0.0, 1.0]) {
        let y = -1.95 + 0.42 * x * x;
        o.extend(lock(cfg, &l, &[[x, y + 0.15, -1.75], [1.05 * x, y - 0.2, -2.6], [0.8 * x, y - 0.15, -3.7 + 0.45 * x * x]], [1.0, 0.0, 0.0], 0.24, 2, (0.38, 0.28), 0.1));
    }
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.15, -2.38, -0.85], [s * 0.85, -2.2, -0.98], [s * 1.35, -1.75, -1.6]], &[thin(0.3, 0.4), thin(0.34, 0.44), thin(0.26, 0.42)]), 0.06));
        o.push(add(l.tube(&[[s * 1.62, -0.85, 0.2], [s * 1.6, -1.05, -1.0], [s * 1.35, -1.4, -2.0]], &[0.4, 0.46, 0.46]), 0.12));
        // icicles in the mustache
        if !cfg.fdm {
            for (x, z) in [(0.75, -1.05), (1.15, -1.4)] {
                o.push(add(l.cone([s * x, -2.3 + 0.3 * x * x, z], [s * x, -2.32 + 0.3 * x * x, z - 0.75], 0.24, 0.13), 0.05));
            }
        }
    }
    o.extend(hood(cfg, &l, 7));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(sled(cfg));
    ops.extend(dog(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(lash(cfg));
    // the snow he has pushed up with his heel
    ops.push(add(Ellipsoid(at(-1.3, -2.9, SNOW), v(1.5, 0.7, 0.75), M3::ID), 0.3));
    let crown = head_frame().p(0.0, 0.2, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
