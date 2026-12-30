//! Bat (#1089), Tiny, 25 mm base: laundry day. A small vampire count has mistaken the bat for his black cape, washed it and pegged
//! it on the line by both wrists and one ear, over the tub it came out of. Another bat waits in the basket. The bats are well over
//! life size, the count far below his. Coordinates count z from the top of the base.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{interp, rot, v, UP, V3};
use crate::kits::deer::grass;
use crate::kits::insect::polygon;
use crate::kits::legends::fur;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{disc, finish, ground, lerp, vine, Local};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 10_895;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// How far back the line hangs, and where the posts stand to either side.
const LINE_Y: f64 = 1.5;
const POST_X: f64 = 9.9;
/// Middle of the tub, radius at the ground and at the rim, height.
const TUB: (f64, f64, f64, f64, f64) = (0.0, -0.7, 3.2, 3.6, 3.3);
/// Middle of the basket, radius at the rim, height.
const BASKET: (f64, f64, f64, f64) = (6.3, -5.5, 2.2, 2.4);

/// Edge of the left wing seen from the front, from the neck over the wrist and the tips of three fingers to the ankle.
const EDGE: [[f64; 2]; 22] = [
    [0.3, 12.8],
    [1.2, 12.8],
    [2.2, 13.1],
    [3.3, 14.1],
    [4.3, 15.8],
    [4.9, 17.0],
    [5.5, 17.0],
    [6.7, 16.0],
    [7.7, 14.3],
    [8.3, 12.4],
    [8.55, 10.4],
    [7.95, 9.4],
    [7.75, 8.2],
    [8.0, 6.9],
    [7.1, 7.5],
    [6.0, 7.1],
    [5.1, 5.6],
    [4.1, 6.7],
    [2.8, 6.8],
    [1.4, 5.6],
    [0.8, 5.9],
    [0.3, 6.0],
];

fn over(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + base_dims(DIAM).1)
}

/// Height of the line at x.
fn line_z(x: f64) -> f64 {
    interp(x.abs(), &[0.0, 1.9, 5.2, POST_X], &[16.7, 16.8, 17.0, 17.6])
}

/// Head of the hanging bat, pulled askew by the ear on the line.
fn head() -> Local {
    Local::new(over(0.0, -0.9, 13.8), rot(6.0, 10.0, 0.0), 1.1)
}

// ------------------------------------------------------------------ the bats

/// Skull, cheeks and muzzle of a bat, in its frame.
fn head_mass(l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.1], [1.75, 1.6, 1.6]), 0.4),
        add(l.ell([0.0, -1.35, -0.5], [0.95, 0.9, 0.7]), 0.4),
    ];
    for s in SIDES {
        o.push(add(l.ell([0.9 * s, -0.6, -0.7], [0.8, 0.85, 0.7]), 0.4));
    }
    o
}

/// Pads of the nose, eyes and mouth. `cross`: half-shut lids and a mouth turned down with the fangs out; otherwise the eyes are
/// wide open and the mouth is round.
fn face(o: &mut Vec<Op>, cfg: &Cfg, l: &Local, cross: bool) {
    let fine = cfg.pick(0.12, 0.18) / l.s;
    o.push(add(l.ell([0.0, -2.12, -0.2], [0.5, 0.3, 0.36]), 0.06));
    for s in SIDES {
        o.push(sub(l.sphere([0.2 * s, -2.42, -0.2], fine), 0.02));
        let r = if cross { 0.62 } else { 0.72 };
        let c = [0.78 * s, -1.2, 0.42];
        o.push(add(l.sphere(c, r), 0.05));
        // both look at the one who did it, down to the right
        let look = v(-0.3, -1.0, if cross { -0.25 } else { 0.05 }).unit() * r;
        o.push(sub(l.sphere([c[0] + look[0], c[1] + look[1], c[2] + look[2]], (0.36 * r).max(1.4 * fine)), 0.02));
        if cross {
            // the lid: the upper part of a ball round the eye, its edge slanting down to the nose
            let (at, big) = (Local::new(l.p(c[0], c[1], c[2]), l.r, l.s), (r + cfg.pick(0.13, 0.17)) * l.s);
            let mid = at.c;
            let n = at.dir(-0.3 * s, 0.0, 1.0);
            let lid = move |p: V3| ((p - mid).len() - big).max(0.1 - (p - mid).dot(n));
            o.push(add(Func(lid, mid - V3::splat(big), mid + V3::splat(big)), 0.03));
        }
    }
    if cross {
        let way = [[-0.55, -1.8, -0.95], [-0.33, -2.1, -0.8], [0.0, -2.21, -0.7], [0.33, -2.1, -0.8], [0.55, -1.8, -0.95]];
        o.push(sub(l.vine(&way, &[fine; 5]), 0.03));
        for s in SIDES {
            o.push(add(l.cone([0.36 * s, -2.0, -0.75], [0.36 * s, -2.1, -1.4], cfg.pick(0.22, 0.32) / l.s, cfg.pick(0.12, 0.28) / l.s), 0.03));
        }
    } else {
        o.push(sub(l.ell([0.0, -2.1, -0.85], [0.3, 0.45, 0.34]), 0.03));
    }
}

/// An ear in two pieces, cupped toward `open`. w: half its width.
fn ear(o: &mut Vec<Op>, cfg: &Cfg, [root, mid, tip]: [V3; 3], w: f64, open: V3) {
    let t = cfg.pick(0.85, 1.15);
    let side = open.cross(tip - root);
    let end = cfg.pick(0.42, 0.55);
    o.push(add(FlatCone::new(root, mid, 0.9 * w, w, t, side).rounded(0.35 * t), 0.2));
    o.push(add(FlatCone::new(mid, tip, w, end, t, side).rounded(0.35 * t), 0.2));
    let c = open.unit() * (0.5 * t + 0.18);
    o.push(sub(FlatCone::new(root.lerp(mid, 0.3) + c, mid + c, 0.55 * w, 0.62 * w, 0.7, side), 0.15));
    o.push(sub(FlatCone::new(mid + c, mid.lerp(tip, 0.7) + c, 0.62 * w, 0.25 * w, 0.7, side), 0.15));
}

/// How far back the wing hangs at a place seen from the front: it billows between body and tips and falls in soft folds.
fn hang(x: f64, z: f64) -> f64 {
    let x = x.abs();
    let u = ((x - 1.0) / 7.5).clamp(0.0, 1.0);
    0.8 + 0.5 * (PI * u).sin() + 0.18 * u * (2.1 * x + 0.35 * z).sin()
}

/// Sheet of thickness t in the wing on side s, inside the outline `within(|x|, z)`.
fn sheet(s: f64, t: f64, lo: [f64; 2], hi: [f64; 2], within: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> impl Prim + 'static {
    let h = base_dims(DIAM).1;
    let f = move |p: V3| {
        let (x, z) = (s * p[0], p[2] - h);
        smax(0.88 * (p[1] - hang(x, z)).abs() - 0.5 * t, within(x, z), 0.25)
    };
    let (a, b) = (lo[0] * s, hi[0] * s);
    Func(f, over(a.min(b), -0.4, lo[1]), over(a.max(b), 2.4, hi[1]))
}

/// Wings from the wrists on the line to the ankles: membrane, arm, three fingers, thumb, drops at the tips, and a patch.
fn wings(o: &mut Vec<Op>, cfg: &Cfg) {
    let t = cfg.pick(0.9, 1.15);
    let bone = 0.5 * t;
    for s in SIDES {
        let at = |x: f64, z: f64| over(s * x, hang(x, z), z);
        o.push(add(sheet(s, t, [0.0, 5.2], [9.0, 17.5], |x, z| polygon([x, z], &EDGE)), 0.05));
        let wrist = at(5.2, 16.7);
        let elbow = over(3.6 * s, 0.7, 12.4);
        o.push(add(vine(&[over(1.4 * s, 0.3, 11.6), elbow, wrist], &[0.95, 0.68, 0.62]), 0.2));
        o.push(add(Sphere(wrist, 0.75), 0.15));
        let r = [bone + 0.22, bone + 0.2, bone + 0.08];
        for way in [[[7.45, 14.4], [8.1, 12.4], [8.4, 10.5]], [[6.8, 12.6], [7.55, 9.8], [7.9, 7.1]], [[5.5, 12.6], [5.4, 9.0], [5.1, 5.9]]] {
            let p = [wrist, at(way[0][0], way[0][1]), at(way[1][0], way[1][1]), at(way[2][0], way[2][1])];
            o.push(add(vine(&p, &[r[0], r[1], r[1], r[2]]), 0.05));
            o.push(add(Sphere(p[1], r[0] + 0.12), 0.08)); // knuckle
            let drop = p[3] - UP * 0.65;
            o.push(add(Ellipsoid(drop, v(cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52), 0.62), rot(0.0, 0.0, 0.0)), 0.15));
        }
        // the thumb hooks over the line
        let z = line_z(4.2);
        let thumb = [wrist, over(4.5 * s, 0.6, 17.2), over(4.2 * s, 0.75, z + 0.75), over(4.1 * s, 1.5, z + 0.75)];
        o.push(add(vine(&thumb, &[0.55, 0.45, 0.4, cfg.pick(0.25, 0.4)]), 0.06));
    }

    // the count has mended his cape before
    let (cx, cz, half) = (6.35, 10.2, 0.85);
    let (sn, cs) = 14.0_f64.to_radians().sin_cos();
    let square = move |x: f64, z: f64| {
        let (a, b) = ((x - cx) * cs + (z - cz) * sn, (z - cz) * cs - (x - cx) * sn);
        (a.abs() - half).max(b.abs() - half)
    };
    o.push(add(sheet(1.0, t + cfg.pick(0.4, 0.6), [cx - 1.4, cz - 1.4], [cx + 1.4, cz + 1.4], square), 0.0));
    if !cfg.fdm {
        for k in 0..8 {
            let q = if k % 2 == 0 { -0.4 } else { 0.4 };
            let (a, b) = [(q, half), (half, q), (q, -half), (-half, q)][k / 2];
            let (da, db) = if (k / 2) % 2 == 0 { (0.0, 0.32) } else { (0.32, 0.0) };
            let put = |a: f64, b: f64| {
                let (x, z) = (cx + a * cs - b * sn, cz + a * sn + b * cs);
                let proud = if square(x, z) < 0.0 { 0.28 } else { 0.08 }; // from the patch down to the wing
                over(x, hang(x, z) - 0.5 * t - proud, z)
            };
            o.push(add(Cone(put(a - da, b - db), put(a + da, b + db), 0.15, 0.15), 0.02));
        }
    }
}

/// The bat on the line.
fn hanging(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head();
    let mut mass = vec![
        add(Ellipsoid(over(0.0, 0.0, 10.6), v(2.0, 1.65, 2.4), rot(0.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(over(0.0, -0.1, 8.2), v(1.8, 1.7, 2.1), rot(0.0, 0.0, 0.0)), 0.6),
        add(Cone(over(0.0, -0.2, 11.8), l.c, 1.35, 1.3), 0.5),
    ];
    mass.extend(head_mass(&l));
    let (nose, eyes) = (l.p(0.0, -1.6, -0.55), SIDES.map(|s| l.p(0.78 * s, -1.2, 0.42)));
    // wet, so in points that hang down
    let trunk = [(over(0.0, 0.0, 12.0), over(0.0, 0.0, 6.6))];
    let coat = fur(cfg, &mass, &trunk, 0.95, (0.3, 1.15), SEED, |p| (p - nose).len() > 1.8);
    let skull = [(l.p(0.0, 0.3, 1.3), l.p(0.0, 0.2, -1.2))];
    let short = fur(cfg, &mass, &skull, 0.8, (0.26, 0.75), SEED + 20, |p| (p - nose).len() > 1.6 && eyes.iter().all(|e| (p - *e).len() > 1.2));
    o.extend(mass);
    o.extend(coat);
    o.extend(short);
    wings(o, cfg);
    face(o, cfg, &l, true);
    // the right ear is pegged to the line, the left one droops
    let front = v(0.0, -1.0, 0.0);
    ear(o, cfg, [l.p(-0.95, 0.1, 1.1), over(-1.65, -0.1, 16.2), over(-1.9, 1.2, 17.5)], 0.95, v(0.0, -1.0, 0.45));
    ear(o, cfg, [l.p(1.0, -0.1, 1.0), over(2.6, -1.0, 15.7), over(3.9, -1.2, 14.0)], 1.0, front);

    for (x, y, z, r) in [(0.1, 0.0, 1.75, 0.85), (0.75, -0.35, 1.6, 0.6), (-0.35, -0.6, 1.6, 0.55), (0.25, -0.1, 2.45, 0.6), (0.3, -0.85, 1.4, 0.48)] {
        o.push(add(l.sphere([x, y, z], r), 0.04)); // suds
    }
    for s in SIDES {
        let ankle = over(1.0 * s, -0.5, 4.5);
        o.push(add(vine(&[over(0.95 * s, 0.1, 7.0), over(1.3 * s, -0.6, 5.7), ankle], &[0.85, 0.6, 0.5]), 0.25));
        for k in -1..=1 {
            let x = s + 0.55 * f64::from(k);
            o.push(add(vine(&[ankle, over(x, -1.1, 4.1), over(x, -1.25, 3.3)], &[cfg.pick(0.34, 0.45); 3]), 0.05));
        }
    }
}

/// The next one: up to its eyes in the basket.
fn waiting(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(over(BASKET.0 - 0.1, BASKET.1 + 0.1, 3.5), rot(-6.0, 0.0, -14.0), 0.88);
    let mass = head_mass(&l);
    let (nose, eyes) = (l.p(0.0, -1.6, -0.55), SIDES.map(|s| l.p(0.78 * s, -1.2, 0.42)));
    let skull = [(l.p(0.0, 0.3, 1.3), l.p(0.0, 0.2, -1.0))];
    let coat = fur(cfg, &mass, &skull, 0.8, (0.26, 0.65), SEED + 30, |p| (p - nose).len() > 1.4 && eyes.iter().all(|e| (p - *e).len() > 1.1));
    o.extend(mass);
    o.extend(coat);
    face(o, cfg, &l, false);
    for s in SIDES {
        ear(o, cfg, [l.p(1.0 * s, 0.1, 0.9), l.p(1.7 * s, 0.2, 2.2), l.p(2.0 * s, 0.4, 3.5)], 0.85, l.dir(0.35 * s, -1.0, 0.1));
        // claws of its thumbs on the rim
        let (x, y) = (BASKET.0 + 1.45 * s, BASKET.1 - 1.6);
        o.push(add(vine(&[over(x, y + 0.75, 2.5), over(x, y, 2.95), over(x, y - 0.45, 2.3)], &[0.42, 0.42, cfg.pick(0.28, 0.4)]), 0.06));
    }
}

// ------------------------------------------------------------------ the count

/// The count in shirtsleeves, bow tie and apron, 7 mm high. He presents his work and holds the brush in the other hand.
fn count(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(over(-6.5, -5.3, 0.1), rot(0.0, 0.0, 14.0), 1.0);
    for s in SIDES {
        o.push(add(l.vine(&[[0.5 * s, 0.0, 2.4], [0.6 * s, 0.0, 1.3], [0.65 * s, 0.0, 0.3]], &[0.68, 0.6, 0.52]), 0.08));
        o.push(add(l.ell([0.7 * s, -0.4, 0.25], [0.48, 0.95, 0.4]), 0.06));
    }
    o.push(add(l.cone([0.0, 0.0, 2.5], [0.0, 0.0, 3.6], 1.05, 0.95), 0.12));
    // apron: skirt with a hem, bib, bow behind
    o.push(add(l.disc([0.0, -0.1, 0.9], [0.0, 0.0, 2.7], 1.4, 1.1, 0.12), 0.06));
    o.push(add(Ring(l.p(0.0, 0.0, 2.65), UP, 1.08, cfg.pick(0.2, 0.28)), 0.03));
    o.push(add(l.cuboid([0.0, -0.85, 3.2], [0.6, 0.25, 0.55], 0.08), 0.04));
    for s in SIDES {
        o.push(add(l.ell_r([0.5 * s, 1.25, 2.7], [0.55, 0.3, 0.36], rot(0.0, 20.0 * s, 0.0)), 0.05));
        // collar and bow tie
        o.push(add(l.cone([0.15 * s, -0.82, 4.05], [0.6 * s, -0.78, 4.05], cfg.pick(0.18, 0.26), cfg.pick(0.34, 0.4)), 0.03));
    }

    let brush = [-2.15, -1.15, 2.7];
    let show = [2.3, -0.1, 5.4];
    for (root, elbow, hand) in [([-0.85, 0.0, 3.8], [-1.75, 0.1, 3.1], brush), ([0.85, 0.0, 3.8], [1.8, 0.0, 4.0], show)] {
        o.push(add(l.vine(&[root, elbow, hand], &[0.55, 0.56, cfg.pick(0.42, 0.52)]), 0.1));
        o.push(add(l.sphere(hand, 0.5), 0.06));
    }
    // open hand
    for k in -1..=1 {
        let k = f64::from(k);
        o.push(add(l.cone(show, [show[0] + 0.55 + 0.1 * k, show[1] + 0.45 * k, show[2] + 0.6], cfg.pick(0.27, 0.42), cfg.pick(0.24, 0.4)), 0.05));
    }
    // scrubbing brush, bristles down
    let [x, y, z] = brush;
    o.push(add(l.cuboid([x, y - 0.1, z - 0.3], [0.48, 1.0, 0.26], 0.1), 0.03));
    o.push(add(l.cuboid([x, y - 0.1, z - 0.75], [0.4, 0.88, 0.32], 0.05), 0.03));
    if !cfg.fdm {
        for k in -2..=2 {
            let q = y - 0.1 + 0.34 * f64::from(k);
            o.push(sub(l.cone([x - 0.6, q, z - 1.0], [x + 0.6, q, z - 1.0], 0.1, 0.1), 0.02));
        }
    }

    // head, turned a little up to the visitor
    let h = Local::new(l.p(0.0, -0.1, 5.45), l.r * rot(-6.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.1], [1.25, 1.15, 1.25]), 0.08));
    o.push(add(h.ell([0.0, -0.4, -0.75], [0.6, 0.6, 0.55]), 0.2)); // chin
    o.push(add(h.cone([0.0, -1.05, 0.15], [0.0, -1.35, -0.12], 0.2, cfg.pick(0.22, 0.28)), 0.06));
    // hair combed back, with a widow's peak
    let (c, m) = (h.c, h.r);
    let hair = move |p: V3| {
        let q = m.inv(p - c);
        let shell = 0.8 * ((q[0] / 1.42).hypot((q[1] - 0.05) / 1.36).hypot((q[2] - 0.15) / 1.42) - 1.0) * 1.36;
        let front = interp(q[0].abs(), &[0.0, 0.5, 0.95, 1.2], &[0.5, 1.05, 0.6, -0.2]);
        let edge = lerp(front, -0.95, ((q[1] + 0.35) / 0.7).clamp(0.0, 1.0));
        shell.max(0.45 * (edge - q[2]))
    };
    o.push(add(Func(hair, c - V3::splat(1.7), c + V3::splat(1.7)), 0.03));
    for s in SIDES {
        o.push(add(h.cone([1.05 * s, 0.05, 0.0], [1.85 * s, 0.35, 0.7], 0.38, cfg.pick(0.2, 0.32)), 0.06)); // ear
        o.push(add(h.vine(&[[0.2 * s, -1.11, 0.42], [0.5 * s, -0.96, 0.62], [0.85 * s, -0.73, 0.6]], &[cfg.pick(0.13, 0.18); 3]), 0.03)); // brow
        o.push(sub(h.sphere([0.45 * s, -1.12, 0.22], cfg.pick(0.17, 0.22)), 0.03));
        o.push(add(h.cone([0.3 * s, -0.96, -0.62], [0.3 * s, -1.05, -0.98], cfg.pick(0.17, 0.26), cfg.pick(0.12, 0.24)), 0.03)); // fang
    }
    // pleased with himself
    o.push(sub(h.vine(&[[-0.6, -0.92, -0.36], [0.0, -1.02, -0.58], [0.6, -0.92, -0.36]], &[cfg.pick(0.12, 0.17); 3]), 0.03));
}

// ------------------------------------------------------------------ the yard

/// A dolly peg astride the line at x.
fn peg(o: &mut Vec<Op>, cfg: &Cfg, x: f64) {
    let z = line_z(x);
    let at = |y: f64, up: f64| over(x, LINE_Y + y, z + up);
    let r = cfg.pick(0.42, 0.5);
    o.push(add(Sphere(at(0.0, 1.75), 0.65), 0.05));
    o.push(add(Cone(at(0.0, 0.5), at(0.0, 1.3), 0.62, 0.42), 0.05));
    for s in SIDES {
        o.push(add(Cone(at(0.4 * s, 0.4), at(0.68 * s, -1.5), r, 0.9 * r), 0.08));
    }
}

/// Two forked posts and the line between them.
fn line(o: &mut Vec<Op>, cfg: &Cfg) {
    let r = cfg.pick(0.48, 0.62);
    let xs = [-POST_X - 0.5, -POST_X, -5.2, -1.9, 0.0, 1.9, 5.2, POST_X, POST_X + 0.5];
    o.push(add(vine(&xs.map(|x| over(x, LINE_Y, line_z(x))), &[r; 9]), 0.03));
    for s in SIDES {
        let at = |x: f64, y: f64, z: f64| over(s * (POST_X + x), LINE_Y + y, z);
        o.push(add(vine(&[at(0.0, 0.0, -0.4), at(0.12, 0.1, 5.5), at(-0.1, -0.05, 11.5), at(0.0, 0.0, 16.8)], &[1.05, 0.9, 0.85, 0.85]), 0.05));
        for t in SIDES {
            o.push(add(vine(&[at(0.0, 0.1 * t, 16.4), at(0.0, 0.95 * t, 17.6), at(0.0, 1.2 * t, 19.0)], &[0.7, 0.58, 0.5]), 0.12));
        }
        o.push(add(Ring(at(0.0, 0.0, 16.1), UP, 0.88, cfg.pick(0.3, 0.38)), 0.04)); // the end of the line, wound round
        o.push(add(Ring(at(0.0, 0.0, 15.55), v(0.1 * s, 0.1, 1.0).unit(), 0.88, cfg.pick(0.3, 0.38)), 0.04));
        o.push(add(Cone(at(-0.2, -0.6, 7.6 + s), at(-0.5, -1.3, 8.4 + s), 0.45, 0.38), 0.12)); // stub of a twig
        for k in 0..cfg.choose(4, 2) {
            let (a, z) = (1.7 * f64::from(k) - 2.2, 2.0 + 3.1 * f64::from(k));
            let q = |z: f64| at(0.95 * a.cos(), 0.95 * a.sin(), z);
            o.push(sub(Cone(q(z), q(z + 2.4), 0.13, 0.1), 0.05)); // cracks in the wood
        }
    }
    for x in [-5.2, -1.9, 5.2, 7.7] {
        peg(o, cfg, x);
    }
}

/// The tub with its staves and hoops, full of suds that run over.
fn tub(o: &mut Vec<Op>, cfg: &Cfg) {
    let (cx, cy, r0, r1, high) = TUB;
    o.push(add(disc(over(cx, cy, -0.3), over(cx, cy, high), r0, r1, 0.12), 0.05));
    o.push(sub(disc(over(cx, cy, high - 0.5), over(cx, cy, high + 0.6), r1 - 0.75, r1 - 0.7, 0.05), 0.04));
    let wall = |z: f64| lerp(r0, r1, (z + 0.3) / (high + 0.3));
    let n = 15;
    for k in 0..n {
        let (s, c) = (TAU * f64::from(k) / f64::from(n)).sin_cos();
        let at = |z: f64| over(cx + (wall(z) + 0.03) * c, cy + (wall(z) + 0.03) * s, z);
        o.push(sub(Cone(at(0.1), at(high + 0.1), cfg.pick(0.12, 0.17), cfg.pick(0.12, 0.17)), 0.04));
    }
    for z in [0.85, 2.35] {
        o.push(add(Ring(over(cx, cy, z), UP, wall(z), cfg.pick(0.22, 0.3)), 0.03));
    }
    let mut g = Rng::new(SEED + 40);
    for k in 0..24 {
        // spread evenly over the water, then shaken
        let a = 2.4 * f64::from(k) + g.uniform(-0.2, 0.2);
        let q = 2.45 * ((f64::from(k) + 0.5) / 24.0).sqrt();
        o.push(add(Sphere(over(cx + q * a.cos(), cy + q * a.sin(), g.uniform(3.0, 3.35)), g.uniform(0.62, 0.95)), 0.04));
    }
    for (deg, q, z, r) in [(-112.0, 3.4, 3.2, 0.75), (-100.0, 3.55, 2.5, 0.6), (-118.0, 3.55, 1.9, 0.5), (-105.0, 3.7, 0.4, 0.8), (-122.0, 3.9, 0.3, 0.6), (-92.0, 4.0, 0.3, 0.55), (-58.0, 3.45, 3.1, 0.6)] {
        let (s, c) = f64::to_radians(deg).sin_cos();
        o.push(add(Sphere(over(cx + q * c, cy + q * s, z), r), 0.05));
    }
}

/// Wickerwork, a cloth over its rim, and a cake of soap beside it.
fn basket(o: &mut Vec<Op>, cfg: &Cfg) {
    let (cx, cy, r, high) = BASKET;
    let amp = cfg.pick(0.13, 0.17);
    let weave = move |p: V3| {
        let a = (p[1] - cy).atan2(p[0] - cx);
        -amp * (10.0 * a).sin() * (TAU * p[2] / 1.3).sin()
    };
    o.push(add(Displace(disc(over(cx, cy, -0.3), over(cx, cy, high), r - 0.35, r, 0.1), weave, amp), 0.05));
    o.push(add(Ring(over(cx, cy, high), UP, r - 0.08, cfg.pick(0.32, 0.38)), 0.05));
    // the washing still to be done, and a sock that hangs out
    for (x, y, z, q) in [(1.2, 0.6, 2.4, 0.8), (0.2, 1.3, 2.5, 0.75), (-1.2, 0.7, 2.4, 0.8)] {
        o.push(add(Sphere(over(cx + x, cy + y, z), q), 0.15));
    }
    let sock = [over(cx + 1.0, cy + 0.2, 2.5), over(cx + 2.1, cy + 0.1, 2.9), over(cx + 2.7, cy, 1.9), over(cx + 2.6, cy - 0.1, 0.8), over(cx + 2.7, cy - 1.0, 0.45)];
    o.push(add(vine(&sock, &[0.5, 0.55, 0.6, 0.62, 0.55]), 0.05));

    let l = Local::new(over(1.6, -8.4, 0.45), rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.15, 0.75, 0.55], 0.25), 0.03));
    o.push(sub(l.ell([0.0, 0.0, 0.6], [0.75, 0.42, 0.18]), 0.04));
    o.push(add(l.sphere([1.1, 0.5, 0.0], 0.5), 0.04));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![ground(h, r_top, 1.2, heightfield(Style::Earth, SEED))];
    let mut g = Rng::new(SEED + 60);
    for (x, y) in [(-8.9, -0.9), (9.0, -1.0), (-5.2, 7.4), (4.6, 8.0), (-0.6, 9.2), (8.0, 5.0)] {
        o.extend(grass(cfg, over(x, y, -0.2), &mut g));
    }
    tub(&mut o, cfg);
    basket(&mut o, cfg);
    line(&mut o, cfg);
    hanging(&mut o, cfg);
    waiting(&mut o, cfg);
    count(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // the crown of the head under the suds
    let top = head().p(0.0, 0.0, 1.7)[2] - base_dims(DIAM).1;
    figure(finish(cfg, DIAM, 0.09, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}
