//! Candy Corn Gremlin, Small, 25 mm base: a kernel of candy corn whose teeth are not its own. It has levered a molar out
//! of a giant's jaw and hoists it on its pastry fork, one foot up on the next tooth, and it pays, as it always does, with
//! a chocolate coin.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{corn, frosting, glaze, sprinkles};
use crate::kits::figure::grip_ops;
use crate::kits::limbs::{limb_swell, FlatCone};
use crate::kits::person::open_hand;
use crate::kits::sculpt::*;
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 4813;
/// Top of the base.
const H: f64 = 3.2;
/// Height of the kernel and of the two joints between its colors.
const TOP: f64 = 14.2;
const JOINTS: [f64; 2] = [5.55, 9.5];

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Frame of the kernel: its foot, leaning away from the fork.
fn kernel() -> Local {
    Local::new(a(0.5, 2.3, 4.3), rot(5.0, 7.0, 6.0), 1.0)
}

/// Half width of the kernel at a height, and the bend of its middle line.
fn wide(z: f64) -> f64 {
    let keys = [(0.0, 4.6), (2.2, 5.0), (JOINTS[0], 4.25), (7.5, 3.4), (JOINTS[1], 2.45), (12.0, 1.5), (TOP, 0.75)];
    let i = (1..keys.len() - 1).find(|&i| z < keys[i].0).unwrap_or(keys.len() - 1);
    let ((z0, w0), (z1, w1)) = (keys[i - 1], keys[i]);
    lerp(w0, w1, ((z - z0) / (z1 - z0)).clamp(0.0, 1.0))
}

fn bend(z: f64) -> f64 {
    0.012 * (z - 5.0).max(0.0).powi(2)
}

const DEEP: f64 = 0.82;

/// Point on the front of the kernel, `lift` above its skin.
fn front(x: f64, z: f64, lift: f64) -> [f64; 3] {
    let w = wide(z);
    let q = (1.0 - ((x - bend(z)) / w).powi(2)).max(0.0).sqrt();
    [x, -(DEEP * w * q + lift), z]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    assert_eq!(h, H);
    let mut o = vec![frosting(H, r_top, SEED, 0.6, 1.0)];
    jaw(cfg, &mut o);
    body(cfg, &mut o);
    face(cfg, &mut o);
    legs(cfg, &mut o);
    trophy(cfg, &mut o);
    payment(cfg, &mut o);
    loot(cfg, &mut o);
    litter(cfg, r_top, &mut o);
    Ok(finish(cfg, DIAM, 0.085, cfg.pick(0.025, 0.075), &o)?.into())
}

// ---------------------------------------------------------------- teeth
/// Molar with four cusps, its crown round the middle of the frame; the roots reach down to z = -4.4.
fn molar(cfg: &Cfg, k: Local, roots: bool, o: &mut Vec<Op>) {
    o.push(add(k.cuboid([0.0, 0.0, 0.0], [1.28, 1.12, 0.92], 0.78), 0.04));
    for (x, y, z) in [(-0.58, -0.48, 0.52), (0.58, -0.47, 0.45), (-0.57, 0.48, 0.42), (0.58, 0.47, 0.5)] {
        o.push(add(k.ell([x, y, z], [0.72, 0.63, 0.6]), 0.22));
    }
    // fissures between the cusps, and one down the cheek side
    let r = cfg.pick(0.13, 0.17);
    o.push(sub(k.vine(&[[-1.15, 0.05, 1.05], [-0.3, -0.05, 0.92], [0.35, 0.06, 0.92], [1.15, -0.02, 1.05]], &[r]), 0.08));
    o.push(sub(k.vine(&[[0.05, -1.25, 0.35], [0.02, -0.95, 1.0], [0.0, 0.0, 0.95], [0.04, 1.1, 1.0]], &[r]), 0.08));
    if !cfg.fdm {
        // a cavity with an undercut rim, crazed enamel down the sides, tartar where the gum was
        o.push(sub(k.ell([0.62, -0.5, 1.02], [0.3, 0.26, 0.42]), 0.05));
        o.push(sub(k.sphere([0.66, -0.56, 0.78], 0.32), 0.05));
        for line in [
            [[-0.75, -1.2, 0.6], [-0.62, -1.22, 0.1], [-0.8, -1.2, -0.35], [-0.66, -1.1, -0.8]],
            [[0.5, -1.2, 0.3], [0.66, -1.2, -0.1], [0.52, -1.2, -0.4], [0.7, -1.1, -0.75]],
            [[1.32, -0.3, 0.5], [1.34, -0.05, 0.1], [1.32, -0.2, -0.3], [1.24, 0.05, -0.7]],
            [[-1.32, 0.3, 0.5], [-1.34, 0.05, 0.0], [-1.32, 0.2, -0.4], [-1.24, 0.0, -0.7]],
        ] {
            o.push(sub(k.vine(&line, &[0.07]), 0.03));
        }
        for i in 0..11 {
            let (s, c) = (TAU * f64::from(i) / 11.0).sin_cos();
            o.push(add(k.ell([1.17 * c, 1.02 * s, -0.74 + 0.07 * (2.3 * f64::from(i)).sin()], [0.26, 0.26, 0.16]), 0.08));
        }
    }
    if roots {
        o.push(add(k.ell([0.0, 0.0, -0.85], [1.12, 0.95, 0.75]), 0.12));
        for (x, y, c) in [(-1.0, -0.2, 0.25), (1.0, -0.2, -0.3), (0.0, 0.75, 0.0)] {
            let line = [[0.55 * x, 0.6 * y, -0.9], [1.0 * x, y, -2.1], [1.05 * x + 0.3 * c, 1.1 * y, -3.3], [0.75 * x + c, y, -4.3]];
            o.push(add(k.vine(&line, &[0.68, 0.58, 0.42, cfg.pick(0.24, 0.36)]), 0.2));
        }
    }
}

/// Small tooth hanging point down from p: a fang, or a molar with two roots up.
fn milk_tooth(cfg: &Cfg, p: V3, down: V3, side: V3, s: f64, fang: bool, o: &mut Vec<Op>) {
    let t = cfg.pick(0.24, 0.46);
    let root = p - down * (0.3 * s);
    if fang {
        o.push(add(vine(&[root, p + down * (0.7 * s), p + down * (1.6 * s) + side * (0.35 * s)], &[0.5 * s, cfg.pick(0.47, 0.54) * s, t]), 0.05));
        return;
    }
    let m = basis(down, side);
    for x in [-0.27, 0.27] {
        o.push(add(Cone(p - down * (0.25 * s) + side * (x * s), p + down * (0.6 * s) + side * (x * s), 0.24 * s, 0.32 * s), 0.05));
        o.push(add(Sphere(p + down * (1.02 * s) + side * (1.05 * x * s), 0.36 * s), 0.05));
    }
    o.push(add(Ellipsoid(p + down * (0.8 * s), v(0.42, 0.6, 0.46) * s, m), 0.08));
}

// ---------------------------------------------------------------- the giant's jaw
/// Point of the gum's ridge at an angle from the front, and the direction along it.
fn ridge(deg: f64, z: f64) -> (V3, V3) {
    let (s, c) = deg.to_radians().sin_cos();
    (a(9.4 * s, 1.9 - 9.6 * c, z), v(9.4 * c, 9.6 * s, 0.0).unit())
}

fn jaw(cfg: &Cfg, o: &mut Vec<Op>) {
    let nz = Noise3::new(1.1, SEED + 3);
    // bone, broken off at both ends, and the gum on it
    let bone: Vec<V3> = linspace(-88.0, 72.0, 26).map(|t| ridge(t, 0.75).0).collect();
    // it is porous, most of all where it broke, and grained along its length
    let (pit, pores) = (nz.clone(), bubbles(1.05, 0.5, (0.2, 0.4), SEED + 5));
    let (l, r) = (ridge(-88.0, 0.9).0, ridge(72.0, 0.9).0);
    let bony = move |p: V3| {
        let broken = (1.0 - (p - l).len().min((p - r).len()) / 4.5).clamp(0.0, 1.0);
        0.13 * pit.at(p) + 0.05 * (7.0 * p[2] + 2.5 * pit.at(p * 0.6)).sin() + (0.13 + 0.22 * broken) * pores(p)
    };
    o.push(add(Displace(Tube::new(&bone, &[1.45; 26], false), bony, 0.35), 0.15));
    let gum: Vec<V3> = linspace(-66.0, 58.0, 22).map(|t| ridge(t, 1.75).0 + UP * (0.12 * (t * 0.21).sin())).collect();
    // stippled, and drawn up between the teeth
    let wet = nz.clone();
    o.push(add(Displace(Tube::new(&gum, &[1.35; 22], false), move |p: V3| 0.1 * wet.at(p * 1.2) + 0.05 * wet.at(p * 2.6), 0.15), 0.25));
    for t in [-88.0, 72.0] {
        // splinters at the breaks
        let (p, d) = ridge(t, 0.9);
        let d = if t < 0.0 { -d } else { d };
        for (x, z, l) in [(-0.7, 0.5, 1.5), (0.6, 0.7, 1.0), (0.1, -0.2, 1.9), (0.75, -0.2, 1.3)] {
            let q = p + d.cross(UP) * x + UP * z;
            o.push(add(Cone(q, q + d * l + UP * 0.15, 0.55, cfg.pick(0.22, 0.42)), 0.12));
        }
    }
    // the teeth that are left, each in its collar of gum
    for (t, z, s, lean) in [(-33.0, 3.15, 1.28, 3.0), (31.0, 3.05, 1.2, -5.0), (-61.0, 2.6, 0.95, -8.0)] {
        let (p, d) = ridge(t, z);
        let m = basis(UP, -d.cross(UP)) * rot(0.0, lean, 0.0);
        let k = Local::new(p, m, s);
        o.push(add(k.ell([0.0, 0.0, -0.85], [1.62, 1.42, 0.62]), 0.25));
        molar(cfg, k, false, o);
    }
    // a stump, snapped off slantwise at an earlier try, its nerve hole open
    let (p, d) = ridge(55.0, 2.6);
    let out = d.cross(UP);
    let m = M3([d, UP.cross(d), UP]);
    o.push(add(Ellipsoid(p - UP * 0.35, v(1.5, 1.35, 0.6), m), 0.25));
    let whole = crate::sdf::Cuboid(p + UP * 0.35, v(1.12, 1.0, 1.1), 0.4, m);
    let breaks = [(d * 0.75 + UP, 0.75), (d * -0.9 + UP + out * 0.3, 1.05), (out * 1.1 + UP, 1.0)].map(|(n, at)| (n.unit(), at));
    let (lo, hi) = whole.bbox();
    o.push(add(Func(move |q: V3| breaks.iter().fold(whole.at(q), |e, (n, at)| smax(e, (q - p).dot(*n) - at, 0.05)), lo, hi), 0.06));
    o.push(sub(Cone(p + UP * 1.6, p + UP * 0.2, 0.36, 0.26), 0.06));
    // the empty socket: a torn rim round three root holes, jam running down the front
    let (p, d) = ridge(-1.0, 2.75);
    let out = d.cross(UP);
    let rim: Vec<V3> = linspace(0.0, TAU, 28)
        .map(|w| p + d * (1.75 * w.cos()) + out * (1.35 * w.sin()) + UP * (0.18 + 0.22 * (5.0 * w).sin()))
        .collect();
    o.push(add(Tube::new(&rim, &[cfg.pick(0.42, 0.5); 28], false), 0.2));
    let m = M3([d, UP.cross(d), UP]);
    o.push(sub(Ellipsoid(p + UP * 0.35, v(1.4, 1.0, 1.0), m), 0.12));
    for x in [-0.68, 0.68] {
        o.push(sub(Cone(p + d * x, p + d * (1.15 * x) - UP * 1.7, 0.52, 0.42), 0.1));
    }
    for (x, l) in [(-0.75, 1.2), (0.15, 2.1), (0.95, 1.5)] {
        let r = cfg.pick(0.27, 0.42);
        let q = |u: f64| p + d * x + out * (1.25 + 0.42 * (u * 2.2).min(1.2)) - UP * (l * u - 0.15);
        o.push(add(vine(&[q(0.0) - out * 0.4, q(0.4), q(1.0)], &[r, r, r * 1.6]), 0.1));
    }
}

// ---------------------------------------------------------------- the gremlin
/// The kernel: three bands of sugar with uneven joints, dented by handling.
fn body(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = kernel();
    let soft = Noise3::new(2.6, SEED + 1);
    let fine = Noise3::new(0.8, SEED + 2);
    let amp = cfg.pick(0.045, 0.0);
    let (glaze, craze) = (glaze(SEED, cfg.pick(0.12, 0.0)), glaze(SEED + 9, cfg.pick(0.1, 0.0)));
    let f = move |p: V3| {
        let q = k.local(p);
        let (x, y, z) = (q[0] - bend(q[2]), q[1] / DEEP, q[2]);
        let w = x.atan2(-y);
        let side = x.hypot(y) - wide(z);
        let mut d = side * DEEP;
        for (i, j) in JOINTS.into_iter().enumerate() {
            let j = j + 0.11 * (3.0 * w + 2.0 * i as f64).sin() + 0.05 * (7.0 * w).sin();
            // a lip above the joint, a groove at it
            d -= 0.05 * step(j - 0.05, j + 0.2, z) * step(j + 1.5, j + 0.3, z);
            d += 0.26 * bump(z - j, 0.45);
        }
        d += 0.16 * soft.at(p) + amp * fine.at(p) + glaze(p).max(craze(p * 0.6));
        smax(smax(d, -z, 2.6), z - TOP, 1.2) * 0.85
    };
    let e = V3::splat(9.0);
    let c = k.p(0.0, 0.0, 6.5);
    o.push(add(Func(f, c - e, c + e), 0.0));
    // warts of undissolved sugar on the shoulders and down one side
    for (x, z, r) in [(-3.1, 8.2, 0.36), (-2.7, 9.1, 0.27), (3.55, 6.1, 0.34), (3.9, 5.2, 0.26), (-4.2, 5.9, 0.3), (0.9, 12.4, 0.27), (-0.9, 11.2, 0.3)] {
        o.push(add(k.sphere(front(x, z, -0.05), r), 0.1));
    }
    // a bite out of the tip's side: somebody tried
    for (x, z) in [(2.35, 10.35), (2.15, 11.15), (1.95, 11.9)] {
        o.push(sub(k.sphere([x + bend(z), -0.75, z], 0.62), 0.06));
    }
}

/// Height of the middle of the grin, and half its opening.
fn grin(x: f64) -> (f64, f64) {
    (2.45 + 0.125 * x * x, 1.5 * (1.0 - (x / 4.35).powi(4)).max(0.0).sqrt())
}

fn face(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = kernel();
    let fat = |r: f64| cfg.pick(r, 0.45);
    // the mouth: a deep slot across the lower band, lips round it
    let slot = move |p: V3| {
        let q = k.local(p);
        let (m, w) = grin(q[0]);
        let s = front(q[0].clamp(-4.3, 4.3), q[2].clamp(0.5, 6.0), 0.0);
        let edge = (q[2] - m).abs() - w;
        (edge * 0.8).max(q[0].abs() - 4.3).max(q[1] - s[1] - 1.9)
    };
    let c = k.p(0.0, -2.6, 3.2);
    let (e, xs) = (V3::splat(5.4), linspace(-4.33, 4.33, 25).collect::<Vec<_>>());
    o.push(sub(Func(slot, c - e, c + e), 0.12));
    for g in [-1.0, 1.0] {
        let lip: Vec<V3> = xs.iter().map(|&x| (x, grin(x))).map(|(x, (m, w))| k.at(V3(front(x, m + g * (w + 0.12), 0.02)))).collect();
        o.push(add(Tube::new(&lip, &[fat(0.33); 25], false), 0.16));
        // gums behind the lips
        let gum: Vec<V3> = xs.iter().map(|&x| (x, grin(x))).map(|(x, (m, w))| k.at(V3(front(x * 0.96, m + g * (w - 0.1), -0.7)))).collect();
        o.push(add(Tube::new(&gum, &[0.5; 25], false), 0.12));
    }
    // tongue, licking the gap in the upper row
    o.push(add(k.vine(&[[-0.6, -1.6, 1.8], [0.3, -3.1, 2.0], [0.95, -3.95, 2.5], [1.05, -4.3, 3.3]], &[1.0, 0.85, 0.65, 0.48]), 0.1));
    // teeth of all sorts, no two from the same mouth: place, half width, length, half width of the tip
    let tip = |r: f64| cfg.pick(r, 0.4);
    for (x, r, l, t) in [
        (-3.4, 0.45, 0.95, 0.22),
        (-2.5, 0.56, 1.3, 0.5),
        (-1.5, 0.56, 2.1, 0.2),
        (-0.4, 0.64, 1.2, 0.62),
        (1.95, 0.56, 1.15, 0.48),
        (2.85, 0.5, 1.65, 0.2),
        (3.55, 0.4, 0.8, 0.26),
    ] {
        let (m, w) = grin(x);
        let (p, q) = (front(x, m + w + 0.15, -0.55), front(x * 0.99, m + w - l, -0.3));
        o.push(add(k.cone(p, q, r, tip(t)), 0.05));
    }
    for (x, r, l, t) in [(-3.0, 0.48, 1.15, 0.2), (-2.05, 0.56, 0.85, 0.5), (-1.05, 0.5, 1.25, 0.2), (-0.1, 0.54, 0.8, 0.46), (1.9, 0.54, 1.45, 0.2), (2.8, 0.52, 0.85, 0.45)] {
        let (m, w) = grin(x);
        let (p, q) = (front(x, m - w - 0.15, -0.6), front(x, m - w + l, -0.4));
        o.push(add(k.cone(p, q, r, tip(t)), 0.05));
    }
    for s in [-1.0, 1.0] {
        // cheeks pushed up by the grin, creases beside it
        let (m, _) = grin(4.0);
        o.push(add(k.ell([3.75 * s, -1.9, m + 0.75], [0.95, 0.9, 0.75]), 0.45));
        o.push(add(k.vine(&[[4.35 * s, -1.6, m + 0.4], [4.6 * s, -1.2, m - 0.9], [4.35 * s, -1.6, m - 2.2]], &[fat(0.22), fat(0.3), fat(0.18)]), 0.15));
    }
    // eyes: the right one bulging, the left one screwed up
    for (s, r, z) in [(-1.0, 1.3, 7.15), (1.0, 1.12, 7.1)] {
        let x = 1.45 * s + bend(z);
        let e = front(x, z, -0.35);
        o.push(sub(k.sphere([e[0], e[1] - 0.25, e[2]], r + 0.22), 0.15));
        o.push(add(k.sphere(e, r), 0.03));
        let look = V3([-0.18, -1.0, -0.12]).unit();
        let iris = V3(e) + look * (r - 0.02);
        o.push(add(Ring(k.at(iris - look * 0.1), k.r * look, 0.52, cfg.pick(0.13, 0.2)), 0.04));
        o.push(sub(k.sphere([iris[0], iris[1], iris[2]], cfg.pick(0.32, 0.36)), 0.03));
        // lids: how far each comes down or up over the eye
        let (up, low) = if s < 0.0 { (0.6, -0.66) } else { (0.5, -0.45) };
        for (lid, sag, g) in [(up, 0.22, 1.0), (low, 0.16, -1.0)] {
            let arc: Vec<V3> = linspace(-1.25, 1.25, 13)
                .map(|w: f64| {
                    let z = lid + sag * g * (w.cos() - 0.6);
                    let q = V3(e) + v(w.sin() * (1.0 - z * z).max(0.05).sqrt(), -w.cos() * (1.0 - z * z).max(0.05).sqrt(), z) * (r + 0.06);
                    k.at(q)
                })
                .collect();
            o.push(add(Tube::new(&arc, &[cfg.pick(0.26, 0.42); 13], false), 0.12));
        }
        // brow: a tuft of pulled sugar
        let y = |x: f64, z: f64, l: f64| front(x, z, l);
        let hi = if s < 0.0 { 0.75 } else { 0.0 };
        let brow = [y(0.35 * s + 0.1, 7.75 + 0.3 * hi, 0.55), y(1.5 * s, 8.45 + hi, 0.65), y(2.4 * s, 8.6 + hi, 0.3)];
        let end = V3(brow[2]) + v(0.4 * s, 0.3, 0.35);
        o.push(add(k.vine(&[brow[0], brow[1], brow[2], [end[0], end[1], end[2]]], &[0.5, 0.52, 0.48, cfg.pick(0.36, 0.52)]), 0.14));
        for u in [0.35, 0.7] {
            let p = V3(brow[0]).lerp(V3(brow[2]), u) + v(0.0, -0.15, 0.35);
            let q = p + v(0.55 * s, -0.25, 0.75);
            o.push(add(Cone(k.at(p), k.at(q), 0.36, cfg.pick(0.22, 0.46)), 0.1));
        }
        ear(cfg, &k, s, o);
    }
    // nose: a small kernel of its own
    let n = front(0.0, 5.75, -0.5);
    o.extend(corn(cfg, k.p(n[0], n[1], n[2]), k.dir(-0.12, -1.0, -0.28), 2.9, 0.78));
}

/// Long bat's ear with a hollow and a torn edge; a tooth hangs from the left one.
fn ear(cfg: &Cfg, k: &Local, s: f64, o: &mut Vec<Op>) {
    let p = |x: f64, y: f64, z: f64| k.p(x * s, y, z);
    let line = spline(&[p(2.7, 0.3, 7.3), p(4.6, 0.9, 8.3), p(6.3, 1.9, 8.7), p(7.7, 3.2, 8.2)], 4);
    let n = line.len();
    let half = ramp(&[0.75, 1.5, 1.15, cfg.pick(0.45, 0.6)], n);
    let face = k.dir(0.35 * s, -1.0, 0.1);
    for i in 0..n - 1 {
        let side = (line[i + 1] - line[i]).cross(face).unit();
        o.push(add(FlatCone::new(line[i], line[i + 1], half[i], half[i + 1], cfg.pick(0.95, 1.3), side).rounded(0.35), 0.1));
    }
    // hollow
    let q = |u: f64| line[(u * (n - 1) as f64) as usize] + face * 0.42;
    o.push(sub(vine(&[q(0.1), q(0.35), q(0.6), q(0.85)], &[0.4, 0.62, 0.45, 0.2]), 0.2));
    let up = k.dir(0.0, 0.0, 1.0);
    for (u, g) in [(0.5, 1.0), (0.74, -1.0)] {
        let i = (u * (n - 1) as f64) as usize;
        o.push(sub(Sphere(line[i] + up * (g * (half[i] + 0.12)), 0.42), 0.06)); // bites out of the edge
    }
    if s > 0.0 {
        let i = n / 2;
        let c = line[i] - up * (half[i] + 0.05);
        o.push(add(Ring(c, k.dir(1.0, 0.3, 0.0), 0.5, cfg.pick(0.2, 0.4)), 0.05));
        milk_tooth(cfg, c - UP * 0.75, -UP, k.dir(1.0, 0.2, 0.0), 0.95, false, o);
    }
}

/// Stringy limb with a knob at its middle joint and sinews.
fn stringy(cfg: &Cfg, p: V3, j: V3, q: V3, r: [f64; 3], bow: V3, o: &mut Vec<Op>) {
    o.push(add(limb_swell(&[p, p.lerp(j, 0.5) + bow * 0.3, j], &[r[0], r[0] * 0.92, r[1]], 7, &[(0.45, 0.2)]), 0.3));
    o.push(add(limb_swell(&[j, j.lerp(q, 0.45) - bow * 0.15, q], &[r[1], r[1] * 0.98, r[2]], 7, &[(0.33, 0.2)]), 0.12));
    o.push(add(Sphere(j + bow * 0.18, r[1] * 1.1), 0.2));
    let t = cfg.pick(0.17, 0.3);
    let n = (q - j).cross(bow).unit();
    for g in [-1.0, 1.0] {
        let w = |u: f64, k: f64| j.lerp(q, u) + (n * g - bow * 0.35).unit() * (r[1] * k);
        o.push(add(vine(&[w(0.05, 0.85), w(0.45, 1.0), w(0.92, 0.72)], &[t * 0.8, t, t * 0.8]), 0.1));
    }
}

/// Foot from the ankle over the ground at `sole`: three long clawed toes ahead, one behind.
fn foot(cfg: &Cfg, ankle: V3, sole: f64, fw: V3, s: f64, down: f64, o: &mut Vec<Op>) {
    let side = fw.cross(UP).unit();
    let mid = v(ankle[0], ankle[1], sole + 0.62) + fw * 0.7;
    o.push(add(limb_swell(&[ankle, ankle.lerp(mid, 0.5) + fw * 0.1, mid], &[0.62, 0.66, 0.62], 5, &[]), 0.2));
    for (w, l) in [(-0.62, 1.35), (0.0, 1.65), (0.62, 1.4), (3.0, 0.7)] {
        let (sn, cs) = f64::sin_cos(w);
        let d = (fw * cs + side * sn).unit();
        let (p, q) = (mid + d * (0.75 * l) + UP * 0.12, mid + d * (1.3 * l) - UP * (0.12 + down));
        o.push(add(vine(&[mid, p, q], &[0.54, cfg.pick(0.46, 0.56), cfg.pick(0.46, 0.56)]), 0.12));
        o.push(add(Sphere(p + UP * 0.1, 0.44 * s), 0.1)); // knuckle
        o.push(add(vine(&[q + UP * 0.05, q + d * 0.65 + UP * 0.05, q + d * 1.0 - UP * (0.35 + down)], &[cfg.pick(0.44, 0.52), cfg.pick(0.4, 0.52), cfg.pick(0.2, 0.46)]), 0.06));
    }
}

fn legs(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = kernel();
    // the right foot up on the tooth beside the socket
    let (t, _) = ridge(-33.0, 4.55);
    let ankle = t + v(0.0, 0.95, 1.35);
    let (knee, _) = two_bone(k.p(-3.0, -0.3, 0.9), ankle, 4.2, 3.6, v(-0.8, -0.35, 0.7));
    stringy(cfg, k.p(-3.0, -0.3, 0.9), knee, ankle, [1.15, 0.8, 0.6], v(-0.5, -0.4, 0.7).unit(), o);
    foot(cfg, ankle, t[2] - 0.15, v(-0.1, -1.0, 0.0).unit(), 1.0, 0.32, o);
    // the left one spread wide behind
    let ankle = a(6.0, 3.6, 1.7);
    let hip = k.p(2.9, 0.6, 0.8);
    let (knee, _) = two_bone(hip, ankle, 2.8, 2.8, v(0.8, -0.8, 0.6));
    stringy(cfg, hip, knee, ankle, [1.2, 0.82, 0.62], v(0.7, -0.6, 0.3).unit(), o);
    foot(cfg, ankle, H + 0.5, v(0.75, -0.75, 0.0).unit(), 1.0, 0.0, o);
}

fn shoulder(s: f64) -> V3 {
    kernel().p(4.0 * s, -0.2, 5.0)
}

/// The right arm with the fork, and the molar stuck on it, its roots hanging down on both sides of the haft.
fn trophy(cfg: &Cfg, o: &mut Vec<Op>) {
    let hand = a(-7.3, -1.3, 13.4);
    let d = v(-0.06, -0.10, 1.0).unit();
    let sh = shoulder(-1.0);
    let wr = hand + v(-0.1, 0.55, -1.0);
    let (el, wr) = two_bone(sh, wr, 3.7, 4.6, v(-1.0, 0.3, -0.5));
    o.push(add(Sphere(sh, 1.05), 0.35));
    stringy(cfg, sh, el, wr, [0.85, 0.68, 0.5], v(-0.8, 0.2, -0.5).unit(), o);
    let haft = cfg.r_haft(0.5);
    let out = v(-0.35, 1.0, 0.0).perp(d).unit();
    o.extend(grip_ops(cfg, hand, d, out, haft, 1.05));
    o.push(add(Cone(hand - d * 3.6, hand + d * 4.2, haft + 0.08, haft), 0.03));
    // turned butt
    for (z, r) in [(-3.7, 0.72), (-2.7, 0.62)] {
        o.push(add(Sphere(hand + d * z, haft.max(0.5) * r / 0.55), 0.08));
    }
    let k = Local::new(hand + d * 7.7, basis(d, v(0.3, 1.0, 0.0)), 1.75);
    molar(cfg, k, true, o);
    // the shoulders of the fork under the crown, its tines out at the top
    let e = k.dir(1.0, 0.0, 0.0);
    let root = hand + d * 4.0;
    for g in [-1.0, 1.0] {
        o.push(add(vine(&[root, root + e * (0.75 * g) + d * 0.7, root + e * (1.0 * g) + d * 2.4], &[haft, 0.5, 0.48]), 0.08));
        let q = hand + d * 9.0 + e * (1.02 * g);
        o.push(add(Cone(q, q + d * 2.1 + e * (0.12 * g), cfg.pick(0.46, 0.56), cfg.pick(0.24, 0.48)), 0.06));
    }
}

/// The left hand holds out a chocolate coin.
fn payment(cfg: &Cfg, o: &mut Vec<Op>) {
    let sh = shoulder(1.0);
    let hand = a(7.4, -4.6, 8.6);
    let (el, wr) = two_bone(sh, hand + v(0.1, 0.95, -0.1), 3.9, 3.9, v(0.7, 0.4, -0.9));
    o.push(add(Sphere(sh, 1.05), 0.35));
    stringy(cfg, sh, el, wr, [0.85, 0.68, 0.5], v(0.6, 0.4, -0.7).unit(), o);
    let fw = v(-0.05, -1.0, 0.15).unit();
    o.extend(open_hand(cfg, hand, fw, UP, 1.2, 0.55, 0.45, true));
    coin(cfg, hand + v(-0.05, -0.45, 1.75), v(-0.25, -1.0, 0.25), 1.55, o);
}

/// Chocolate coin in foil: a milled rim, a crowned tooth on its face.
fn coin(cfg: &Cfg, c: V3, n: V3, r: f64, o: &mut Vec<Op>) {
    let m = basis(n, UP);
    let k = Local::new(c, m, r);
    let t = cfg.pick(0.3, 0.42) / r;
    let mill = move |p: V3| {
        let q = k.local(p);
        let (d, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let notch = 0.03 * (22.0 * w).cos() * step(0.85, 0.95, d);
        smax(d - 1.0 + notch, q[2].abs() - t - 0.09 * bump(d - 0.87, 0.16), 0.08) * r * 0.85
    };
    o.push(add(Func(mill, c - V3::splat(r * 1.2), c + V3::splat(r * 1.2)), 0.04));
    let z = t - 0.02;
    o.push(add(k.ell([0.0, 0.2, z], [0.46, 0.3, 0.16]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.22 * s, 0.1, z], [0.27 * s, -0.46, z], 0.18, 0.12), 0.08));
    }
}

/// A cord of teeth round the belly and a sack of them on the back.
fn loot(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = kernel();
    // cord just over the hips, hanging a little in front
    let ring = |w: f64, lift: f64| {
        let z = 0.75 + 0.14 * w.cos();
        let r = wide(z) - 0.42;
        [r * w.sin() * (1.0 + lift / r), -DEEP * r * w.cos() * (1.0 + lift / r), z]
    };
    let cord: Vec<V3> = linspace(0.0, TAU, 49).map(|w| k.at(V3(ring(w, 0.05)))).collect();
    o.push(add(Tube::new(&cord, &[cfg.pick(0.3, 0.45); 49], false), 0.06));
    let n = cfg.choose(13, 9);
    let mut rng = Rng::new(SEED + 9);
    for i in 0..n {
        let w = TAU * (i as f64 + 0.5) / n as f64;
        let (p, side) = (k.at(V3(ring(w, 0.12))), k.dir(w.cos(), 0.5 * w.sin(), 0.0));
        let s = rng.uniform(0.85, 1.1);
        let inward = k.dir(-w.sin(), w.cos(), 0.0);
        milk_tooth(cfg, p, (k.dir(0.0, 0.0, -1.0) + inward * 0.25).unit(), side, s, i % 3 != 1, o);
    }
    // the sack: folds that gather at a tied neck, teeth heaped in its mouth
    let b = Local::new(k.p(-0.5, 4.9, 3.7), k.r * rot(-6.0, -8.0, 0.0), 0.95);
    let folds = Noise3::new(1.5, SEED + 7);
    let pleat = move |p: V3| {
        let q = b.local(p);
        let w = q[1].atan2(q[0]);
        0.16 * folds.at(p) + 0.14 * step(0.2, 2.2, q[2]) * (9.0 * w).sin()
    };
    let sack = Union(vec![Box::new(b.ell([0.0, 0.0, 0.0], [2.9, 2.2, 2.6])), Box::new(b.cone([0.0, 0.0, 1.8], [0.0, 0.0, 3.0], 1.5, 1.35))], 0.8);
    o.push(add(Displace(sack, pleat, 0.35), 0.15));
    o.push(add(Ring(b.p(0.0, 0.0, 2.55), b.dir(0.0, 0.0, 1.0), 1.4, cfg.pick(0.28, 0.42)), 0.05));
    let hem: Vec<V3> = linspace(0.0, TAU, 33).map(|w| b.p(1.95 * w.cos(), 1.75 * w.sin(), 3.6 + 0.22 * (4.0 * w).sin())).collect();
    o.push(add(Cone(b.p(0.0, 0.0, 2.6), b.p(0.0, 0.0, 3.3), 1.3, 1.65), 0.2));
    o.push(add(Tube::new(&hem, &[cfg.pick(0.34, 0.46); 33], false), 0.2));
    o.push(sub(b.ell([0.0, 0.0, 4.5], [1.6, 1.4, 0.8]), 0.12));
    let j = Local::new(b.p(-0.55, 0.15, 4.3), b.r * rot(35.0, -30.0, 20.0), 0.85);
    molar(cfg, j, false, o);
    o.push(add(Sphere(b.p(-0.3, 0.1, 3.7), 0.9), 0.1));
    for (x, y, dx, dy, fang) in [(0.9, 0.5, 0.5, 0.2, true), (0.75, -0.6, 0.4, -0.5, true), (-0.4, 1.05, -0.1, 0.6, false)] {
        let up = b.dir(dx, dy, 1.0);
        milk_tooth(cfg, b.p(x, y, 3.9), up, up.cross(b.dir(0.2, 1.0, 0.0)).unit(), 1.05, fang, o);
    }
    // a patch and its stitches
    let p = b.p(1.35, 1.75, -0.2);
    let n = (p - b.c).unit();
    let m = basis(n, UP) * rot(0.0, 0.0, 14.0);
    o.push(add(crate::sdf::Cuboid(p, v(0.95, 0.9, 0.42), 0.1, m), 0.05));
    if !cfg.fdm {
        for (x, y) in [(-0.9, -0.42), (-0.9, 0.42), (0.9, -0.42), (0.9, 0.42), (0.0, 0.86), (0.0, -0.86)] {
            let e = m * v(x, y, 0.0);
            o.push(add(Cone(p + e * 0.8 + n * 0.34, p + e * 1.22 + n * 0.1, 0.13, 0.13), 0.04));
        }
    }
    // straps to the arms
    for s in [-1.0, 1.0] {
        let pts = [b.p(1.5 * s, -0.8, 2.3), k.p(3.3 * s, 2.3, 5.9), k.p(4.35 * s, 0.2, 6.0), k.p(4.75 * s, -0.75, 4.7), k.p(4.75 * s, 0.6, 3.5), k.p(3.7 * s, 3.0, 3.0), b.p(2.0 * s, -0.3, -0.7)];
        o.push(add(vine(&pts, &[cfg.pick(0.32, 0.46)]), 0.08));
    }
}

// ---------------------------------------------------------------- the ground
fn litter(cfg: &Cfg, r_top: f64, o: &mut Vec<Op>) {
    for (x, y, w, z) in [(-7.6, 5.4, 0.5_f64, 0.95), (-3.4, 9.0, 3.5, 0.95), (3.4, 9.2, 5.6, 0.95), (9.3, 0.6, 1.2, 0.95), (1.8, -3.4, 3.6, 0.95)] {
        o.extend(corn(cfg, a(x, y, z), v(w.cos(), w.sin(), -0.07), 2.6, 1.05));
    }
    // wages paid earlier, and teeth that were not worth carrying
    coin(cfg, a(8.0, 6.6, 0.95), v(0.25, -0.2, 1.0), 1.45, o);
    coin(cfg, a(-2.6, -3.0, 0.9), v(0.2, 0.15, 1.0), 1.3, o);
    molar(cfg, Local::new(a(-8.7, 1.9, 1.15), rot(70.0, 20.0, 40.0), 0.72), false, o);
    let clear = [(-7.6, 5.4, 2.0), (-4.4, 8.7, 2.0), (3.4, 9.2, 2.0), (9.3, 0.6, 2.0), (1.8, -3.4, 1.8), (8.0, 6.6, 2.1), (-2.6, -3.0, 1.9), (-8.7, 1.9, 1.8), (6.8, 2.2, 2.6)];
    let jaw: Vec<(f64, f64, f64)> = linspace(-88.0, 72.0, 14).map(|t| ridge(t, 0.0).0).map(|p| (p[0], p[1], 2.3)).collect();
    o.extend(sprinkles(cfg, H, r_top, 16, SEED, &[&clear[..], &jaw[..]].concat(), 0.6));
}
