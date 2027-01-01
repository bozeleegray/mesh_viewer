//! Deer (#1088), Medium, 25 mm base: a doe who has robbed a cabbage patch, caught with the scarecrow's straw hat between her
//! teeth. She has frozen, head round, ears spread, tail up. The scarecrow, now bareheaded, has an arm across her back like
//! an old friend; a wren sits on the other one. Her fawn sleeps curled up among the cabbages.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, linspace, modulo, rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::parts_over;
use crate::kits::deer;
use crate::kits::foliage::Leaf;
use crate::kits::fur::{catmull, fur_pass, limb_regions, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 10881;
/// The doe is laid out at the size of the Elk and scaled by this; her head is a little larger.
const S: f64 = 0.74;
const HEAD: f64 = 0.84;

/// A point of the doe, in the Elk's millimeters above the base top.
fn beast(x: f64, y: f64, z: f64) -> V3 {
    v(x * S, (y - 1.8) * S, H + z * S)
}

/// A point of the ground, z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// The head's frame: it looks along local -y, up is z. She looks to her left.
fn head_frame() -> Local {
    Local::new(beast(1.7, -8.7, 27.3), rot(6.0, 0.0, 32.0), HEAD)
}

/// Joints of a leg from the shoulder or hip down to the fetlock, and the middle of the hoof's sole.
fn leg(front: bool, side: f64) -> ([V3; 4], V3) {
    let step = match (front, side > 0.0) {
        (true, true) => -1.2,
        (true, false) => 0.8,
        (false, true) => -1.2,
        (false, false) => 1.2,
    };
    let q = |x: f64, y: f64, z: f64, t: f64| beast(side * x, y + step * t, z);
    if front {
        ([q(2.1, -3.8, 15.0, 0.0), q(2.5, -2.4, 11.2, 0.15), q(2.4, -3.6, 6.4, 0.65), q(2.3, -3.9, 2.0, 0.95)], q(2.3, -4.5, 0.1, 1.0))
    } else {
        ([q(2.0, 9.0, 16.4, 0.0), q(2.8, 6.4, 11.6, 0.2), q(2.6, 11.4, 7.4, 0.7), q(2.5, 10.7, 2.0, 0.95)], q(2.5, 10.0, 0.1, 1.0))
    }
}

fn doe(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let ctrl = [beast(0.0, 12.9, 15.8), beast(0.0, 11.2, 16.4), beast(0.0, 7.4, 16.5), beast(0.0, 2.4, 15.7), beast(0.0, -2.4, 16.0), beast(0.0, -5.2, 17.0), beast(0.2, -6.9, 20.0),
        beast(0.8, -7.8, 23.2), beast(1.35, -8.3, 25.8), beast(1.65, -8.5, 27.1)];
    // (half width, half height) at the control points
    const WIDE: [(f64, f64); 10] = [(1.6, 2.3), (2.8, 3.5), (3.4, 4.0), (3.8, 4.5), (3.5, 4.7), (2.9, 4.2), (2.15, 3.2), (1.75, 2.5), (1.55, 2.0), (1.45, 1.6)];
    let mut ops = deer::torso(&ctrl, &WIDE, S);
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * S, m), k * S);
    ops.push(ell(beast(0.0, -2.6, 19.0), v(1.5, 3.0, 1.7), M3::ID, 1.4)); // withers
    ops.push(ell(beast(0.0, -6.4, 14.9), v(1.8, 1.7, 2.6), rot(-20.0, 0.0, 0.0), 1.2)); // breast
    // the tail, raised in alarm, broad and flat
    let (root, tip) = (beast(0.0, 13.5, 17.6), beast(0.0, 15.0, 22.2));
    ops.push(add(Cone(beast(0.0, 12.6, 17.0), root.lerp(tip, 0.3), 1.0 * S, 0.9 * S), 0.6 * S));
    ops.push(add(Ellipsoid(root.lerp(tip, 0.5), v(1.5, 0.95, 2.9) * S, basis(tip - root, v(0.0, 1.0, 0.0))), 0.4 * S));
    let mut segs: Vec<Cap> = Vec::new();
    let mut feet = Vec::new();
    for front in [true, false] {
        for s in [-1.0, 1.0] {
            let (joints, sole) = leg(front, s);
            ops.extend(deer::leg(&joints, front, s, 10.0, S));
            let [a, b, c, d] = joints;
            segs.extend([(a, b, 2.4 * S), (b, c, 1.7 * S), (c, d, 1.0 * S)]);
            feet.push((sole, d));
        }
    }
    ops.extend(deer::head(&l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.0], [0.0, -5.6, -0.95]]));
    f.apply_ops(&ops);

    // a short coat, longer on the neck and the tail
    let fur = |caps: Vec<Cap>, flow: V3, w: f64, len: f64, amp: f64, s: u64| LockFur::new(cfg, caps, flow.unit(), w, len, amp, SEED + s);
    let mut reg = vec![
        fur(vec![(ctrl[8], ctrl[6], 2.6)], v(0.0, 0.3, -1.0), 0.65, 1.7, 0.09, 1),
        fur(vec![(ctrl[6], ctrl[5], 3.4), (beast(0.0, -6.6, 15.6), beast(0.0, -6.6, 13.2), 1.6)], v(0.0, 0.4, -1.0), 0.7, 1.9, 0.11, 2),
        fur(vec![(ctrl[4], ctrl[3], 3.7)], v(0.0, 1.0, -0.35), 0.65, 1.7, 0.07, 3),
        fur(vec![(ctrl[3], ctrl[1], 3.5)], v(0.0, 0.9, -0.5), 0.65, 1.7, 0.07, 4),
        fur(vec![(root.lerp(tip, 0.2), tip, 1.1)], tip - root, 0.6, 1.5, 0.12, 5),
    ];
    reg.extend(limb_regions(cfg, &segs, SEED + 20, 0.6, 1.4, 0.05));
    let rest = fur(Vec::new(), v(0.0, 1.0, -0.4), 0.5, 1.2, 0.04, 40);
    fur_pass(f, &reg, &rest, &[(l.p(0.0, -2.2, -0.3), l.p(0.0, -6.4, -0.4), 1.8 * HEAD)], 0.9);

    // hooves; the lips and the groove under the nose
    let mut det: Vec<Op> = feet.iter().flat_map(|&(c, d)| deer::hoof(cfg, c, v(0.0, -1.0, 0.0), UP, d, S)).collect();
    det.push(sub(l.cone([0.0, -7.15, -0.6], [0.0, -7.1, -0.1], 0.12, 0.12), 0.05));
    for s in [-1.0, 1.0] {
        det.push(sub(l.cone([s * 0.98, -4.0, -0.8], [s * 0.72, -6.0, -0.66], 0.14, 0.16), 0.05));
    }
    f.apply_ops(&det);
    let ear = (v(1.0, 0.1, 0.35), v(0.15, -1.0, 0.1)); // spread, open to the front
    deer::face(f, &l, ear);
    if cfg.fdm {
        // the kit's ears are too thin for the nozzle at this size: thicken their backs
        for t in [-1.0, 1.0] {
            let turned = |q: V3| l.dir(t * q[0], q[1], q[2]);
            let (d, m) = (turned(ear.0), basis(turned(ear.0), turned(ear.1)));
            f.add(Ellipsoid(l.p(t * 1.25, 0.7, 0.55) + (d * 1.9 - m.0[1] * 0.35) * HEAD, v(0.95, 0.6, 1.8) * HEAD, m), 0.1);
        }
    }
}

/// The straw hat, hanging from her lips by its brim, the crown to the front.
fn hat(cfg: &Cfg, f: &mut Field) {
    const R: f64 = 3.5;
    let l = head_frame();
    let look = l.dir(0.0, -1.0, 0.0);
    let n = (v(look[0], look[1], 0.0).unit() * 0.93 - UP * 0.36).unit(); // the way the crown points
    let down = (n * UP.dot(n) - UP).unit();
    let c = l.p(0.0, -6.0, -0.75) + down * (R - 0.6);
    let h = Local::new(c, basis(n, down), 1.0);
    let t = cfg.pick(0.34, 0.52); // half thickness of the brim
    let braid = cfg.pick(0.07, 0.0);
    let straw = move |p: V3| {
        let q = h.local(p);
        let (rad, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        // a wavy brim, braided in rings
        let z = q[2] - 0.22 * (3.0 * a + 0.6).sin() * smoothstep(1.8, R, rad);
        let ring = braid * (2.0 * PI * rad / 0.62).sin();
        let brim = (z.abs() - t - ring).max(rad - R - 0.08 * (23.0 * a).sin());
        let wall = 1.95 - 0.13 * z + braid * (2.0 * PI * z / 0.62).sin();
        let dent = 0.35 * (-(q[0] / 0.6).powi(2)).exp(); // the crease in the crown
        let crown = (rad - wall).max(z - 2.5 + dent + 0.06 * rad * rad).max(-z);
        0.75 * brim.min(crown)
    };
    let e = V3::splat(R + 1.0);
    let mut ops = vec![add(Func(straw, c - e, c + e), 0.06)];
    ops.push(add(Ring(h.p(0.0, 0.0, t + 0.3), n, 1.8, cfg.pick(0.36, 0.5)), 0.05)); // the band
    // what she has eaten of it: three bites side by side
    for (deg, r) in [(24.0f64, 0.85), (46.0, 0.95), (68.0, 0.75)] {
        let a = deg.to_radians();
        ops.push(sub(Sphere(h.p(a.cos() * (R + 0.15), a.sin() * (R + 0.15), 0.0), r), 0.05));
    }
    // loose straws at the edge
    let s = cfg.r_feature(0.3);
    for deg in [-28.0f64, 104.0, 152.0, 205.0] {
        let a = deg.to_radians();
        let at = |r: f64, z: f64| h.p(a.cos() * r, a.sin() * r, z);
        ops.push(add(Cone(at(R - 0.6, 0.0), at(R + 0.9, 0.25), s, s), 0.08));
    }
    f.apply_ops(&ops);
}

/// Tufts of straw: strands from about p along `dir`, spread by `fan`.
fn straw(cfg: &Cfg, p: V3, dir: V3, fan: f64, len: f64, n: usize, rng: &mut Rng) -> Vec<Op> {
    let m = basis(dir, v(0.3, 1.0, 0.2));
    let r = cfg.pick(0.32, 0.5);
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
            let o = m * v(a.cos(), a.sin(), 0.0) * (fan * if i % 3 == 0 { 0.4 } else { 1.0 });
            let l = len * rng.uniform(0.8, 1.15);
            let d = dir.unit();
            add(limb(&[p + o * 0.35, p + d * l * 0.55 + o * 0.6, p + d * l + o * 1.15 - UP * 0.25], &[r + 0.06, r, r], 4), 0.1)
        })
        .collect()
}

/// The scarecrow at her right side, one arm across her back, the other held out for a wren.
fn scarecrow(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(SEED + 1);
    let post = |z: f64| v(-7.0 + 0.02 * (z - H), 1.0, z);
    let mut ops: Vec<Op> = Vec::new();
    // the post, with the grain of split wood
    let grain = Noise3::new(0.8, SEED + 60);
    ops.push(add(Displace(Cone(post(H - 0.5), post(21.6), 0.74, 0.6), move |p: V3| 0.09 * grain.at(v(p[0] * 1.6, p[1] * 1.6, p[2] * 0.25)), 0.1), 0.1));
    for a in linspace(0.0, 2.0 * PI, 7).take(6) {
        ops.push(add(Sphere(post(H + 0.1) + v(a.cos() * 1.05, a.sin() * 1.05, 0.0), 0.62), 0.25)); // earth trodden round its foot
    }
    // the shirt: shoulders, a sack of straw, a wide torn hem
    let cloth = Noise3::new(1.1, SEED + 61);
    let fold = move |p: V3| 0.2 * (1.0 - cloth.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.45)).abs() * 3.0).max(0.0) - 0.05;
    let c = post(15.9);
    ops.push(add(Displace(Cuboid(c + UP * 1.0, v(1.95, 1.2, 2.5), 0.9, M3::ID), fold.clone(), 0.2), 0.3));
    ops.push(add(Displace(Cone(c + UP * 0.2, c - UP * 2.6, 1.35, 1.65), fold.clone(), 0.2), 0.7));
    for i in 0..9 {
        let a = 2.0 * PI * f64::from(i) / 9.0;
        let o = v(a.cos() * 1.35, a.sin() * 1.2, 0.0);
        let q = c - UP * 3.0 + o;
        ops.push(add(Cone(q, q + o * 0.18 - UP * rng.uniform(1.3, 2.1), 0.72, cfg.r_feature(0.36)), 0.2));
    }
    ops.extend(straw(cfg, c - UP * 3.6, -UP, 1.0, 2.2, cfg.choose(9, 5), &mut rng));
    // the rope round his middle, knotted in front
    let w = post(13.9);
    let belt: Vec<V3> = linspace(0.0, 2.0 * PI, 25).map(|a| w + v(a.cos() * 1.72, a.sin() * 1.62, 0.12 * (3.0 * a).sin())).collect();
    let r = cfg.pick(0.36, 0.5);
    ops.push(add(Tube::new(&belt, &[r; 25], true), 0.06));
    let knot = w - v(0.0, 1.75, 0.0);
    ops.push(add(Sphere(knot, r + 0.2), 0.06));
    for s in [-1.0, 1.0] {
        ops.push(add(limb(&[knot, knot + v(0.35 * s, -0.25, -0.7), knot + v(0.5 * s, -0.05, -1.7)], &[r, r, r], 5), 0.06));
    }
    // the head: a tied sack, turned to look after his hat
    let k = Local::new(post(22.4), rot(6.0, -8.0, 30.0), 1.0);
    let sack = Noise3::new(0.9, SEED + 62);
    let base = k.c;
    let crease = move |p: V3| 0.16 * (1.0 - sack.at(v(p[0], p[1], p[2] * 0.4)).abs() * 3.0).max(0.0) * smoothstep(base[2] + 0.4, base[2] - 1.4, p[2]);
    ops.push(add(Displace(k.ell([0.0, 0.0, 0.0], [1.8, 1.75, 1.95]), crease, 0.17), 0.35));
    let neck = post(20.5);
    ops.push(add(Cone(neck - UP * 0.5, neck + UP * 0.4, 1.25, 1.05), 0.3));
    ops.push(add(Ring(neck, UP, 1.05, cfg.pick(0.34, 0.48)), 0.06));
    // a carrot end for a nose, button eyes, a stitched and rather hurt mouth
    ops.push(add(k.cone([0.0, -1.5, 0.0], [0.0, -2.75, -0.2], 0.48, cfg.r_feature(0.3)), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(k.ell([s * 0.72, -1.53, 0.55], [0.42, 0.34, 0.42]), 0.04));
        if !cfg.fdm {
            ops.push(sub(k.sphere([s * 0.72, -1.95, 0.55], 0.16), 0.03));
        }
    }
    let mouth: Vec<V3> = [(-0.95, -1.05), (-0.5, -0.82), (0.0, -0.74), (0.5, -0.82), (0.95, -1.05)]
        .map(|(x, z): (f64, f64)| k.p(x, -1.75 * (1.0 - (x / 1.8).powi(2) - (z / 1.95).powi(2)).sqrt(), z))
        .to_vec();
    ops.push(sub(Tube::new(&mouth, &[0.17; 5], true), 0.05));
    if !cfg.fdm {
        for &p in &mouth {
            let z = k.r.0[2] * 0.38;
            ops.push(sub(Cone(p + z, p - z, 0.12, 0.12), 0.04));
        }
    }
    ops.extend(straw(cfg, k.p(0.0, 0.2, 1.4), k.dir(0.1, 0.15, 1.0), 1.25, 1.9, cfg.choose(11, 6), &mut rng)); // where the hat was

    // the arm across her back: over the backbone, the glove hanging down her left side
    let shoulder = post(18.6);
    let lie = |f: &Field, x: f64, up: f64| f.surface_point(v(0.0, 0.2, 15.2), v(x, 0.05, 2.6), 6.0).map(|p| p + v(x, 0.0, 2.6).unit() * up);
    let sleeve = cfg.pick(0.98, 1.05);
    if let (Some(a), Some(b), Some(g)) = (lie(f, -1.3, 0.5), lie(f, 0.5, 0.5), lie(f, 1.9, 0.3)) {
        let line = [shoulder + v(1.0, 0.0, 0.2), shoulder.lerp(a, 0.55) + UP * 0.25, a, b];
        ops.push(add(Displace(limb(&line, &[1.15, sleeve, sleeve, sleeve + 0.15], 7), fold.clone(), 0.2), 0.35));
        // cuff, and four fingers and a thumb of an old glove
        let d = (g - b).unit();
        ops.push(add(Cone(b, b.lerp(g, 0.7), 0.7, 0.85), 0.15));
        for i in 0..cfg.choose(4, 3) {
            let y = cfg.pick(0.52, 0.72) * (f64::from(i) - cfg.pick(1.5, 1.0));
            let root = b.lerp(g, 0.75) + v(0.0, y * 0.7, 0.0);
            let end = f.surface_point(v(0.0, 0.2 + y * 1.35, 15.2), v(2.6, 0.0, 1.55), 6.0).unwrap_or(g + d);
            ops.push(add(limb(&[root, g + v(0.1, y, 0.12), end], &[cfg.tip(0.42), cfg.tip(0.42), cfg.pick(0.36, 0.5)], 5), 0.1));
        }
        ops.push(add(Cone(b.lerp(g, 0.6) - v(0.0, 0.4, 0.0), b.lerp(g, 0.9) - v(-0.1, 1.5, 0.0), cfg.tip(0.42), cfg.pick(0.36, 0.5)), 0.12));
    }
    // the other arm, short, with straw out of the sleeve
    let end = v(-10.8, 0.7, 19.0);
    ops.push(add(Displace(limb(&[shoulder - v(1.0, 0.0, -0.2), shoulder.lerp(end, 0.6) + UP * 0.1, end], &[1.15, 0.95, 1.12], 7), fold, 0.2), 0.35));
    ops.extend(straw(cfg, end - v(0.2, 0.0, 0.0), v(-1.0, -0.1, -0.35), 0.6, 1.9, cfg.choose(7, 4), &mut rng));
    // shirt buttons and a patch
    for z in [15.4, 17.0] {
        ops.push(add(Ellipsoid(post(z) - v(0.0, 1.3, 0.0), v(0.36, 0.3, 0.36), M3::ID), 0.04));
    }
    ops.push(add(Cuboid(post(16.0) - v(1.1, 1.15, 0.0), v(0.55, 0.32, 0.6), 0.12, rot(0.0, 12.0, 0.0)), 0.04));
    f.apply_ops(&ops);
    let perch = f.surface_point(end + v(0.6, 0.0, 0.0), UP, 3.0).unwrap_or(end + UP);
    f.apply_ops(&deer::wren(cfg, perch - UP * 0.1, v(0.75, -0.8, 0.0).unit()));
}

/// The fawn, asleep in a ring with its chin on its rump.
fn fawn(cfg: &Cfg, f: &mut Field) {
    let c = above(6.9, 3.3, 0.0);
    let turn = -85.0;
    let at = |deg: f64, r: f64, z: f64| {
        let a = (deg + turn).to_radians();
        c + v(a.cos() * r, a.sin() * r, z)
    };
    // rump, belly, chest, neck
    let back: Vec<V3> = [(70.0, 1.7, 1.0), (110.0, 1.85, 1.15), (165.0, 1.8, 1.1), (220.0, 1.85, 1.15), (262.0, 2.0, 1.4), (295.0, 2.05, 1.65)].map(|(a, r, z)| at(a, r, z)).to_vec();
    let mut ops = vec![add(limb(&back, &[1.2, 1.5, 1.35, 1.4, 1.0, 0.78], 8), 0.3)];
    ops.push(add(Sphere(c + UP * 0.5, 1.3), 0.6)); // no hole in the middle
    ops.push(add(Ellipsoid(at(95.0, 2.0, 1.15), v(1.1, 1.5, 1.35), rot(0.0, 0.0, 95.0 + turn)), 0.4)); // haunch
    let r = cfg.r_haft(0.45);
    ops.push(add(limb(&[at(118.0, 2.6, 0.6), at(86.0, 3.05, 0.4), at(52.0, 3.0, 0.35)], &[0.75, r, r], 6), 0.15)); // hind leg
    ops.push(add(limb(&[at(238.0, 2.5, 0.6), at(272.0, 3.05, 0.45), at(312.0, 3.1, 0.35)], &[0.75, r, r], 6), 0.15)); // foreleg
    ops.push(add(Cone(at(58.0, 1.7, 1.2), at(48.0, 1.1, 1.75), 0.5, r), 0.2)); // tail
    // the head
    let (skull, nose) = (at(312.0, 2.15, 1.8), at(32.0, 2.2, 1.4));
    let look = (nose - skull).unit();
    let l = Local::new(skull, basis(UP.perp(look), -look), 0.44);
    ops.extend(deer::head(&l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.0], [0.0, -5.6, -0.95]]));
    let t = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        let (a, d) = (l.p(s * 1.2, 0.6, 0.6), l.dir(s, 0.95, 0.35)); // ears laid back
        ops.push(add(Ellipsoid(a + d * 0.85, v(0.6, t, 1.15), basis(d, l.dir(0.3 * s, -0.3, 1.0))), 0.12));
        ops.push(add(l.sphere([s * 1.2, -1.9, 0.35], 0.62), 0.06)); // closed eye with its lid
        ops.push(sub(l.cone([s * 1.75, -1.3, 0.12], [s * 1.62, -2.5, 0.12], 0.17, 0.17), 0.03));
    }
    ops.push(sub(l.cone([-0.5, -7.05, 0.1], [0.5, -7.05, 0.1], 0.16, 0.16), 0.05)); // nostrils
    f.apply_ops(&ops);
    // two rows of spots along each side of the back
    let (line, _) = catmull(&back, 60);
    let spots: Vec<Op> = (0..18)
        .filter_map(|i| {
            let p = line[4 + (i / 3) * 7];
            let out = (p - v(c[0], c[1], p[2])).unit();
            let d = (out * [0.35, 0.95, 1.6][i % 3] + UP).unit();
            Some(add(Sphere(f.surface_point(p, d, 2.6)? - d * 0.2, cfg.pick(0.3, 0.42)), 0.04))
        })
        .collect();
    f.apply_ops(&spots);
}

/// Cabbage of size s; of an `eaten` one there is only the stump with torn leaves.
fn cabbage(cfg: &Cfg, x: f64, y: f64, s: f64, turn: f64, eaten: bool) -> Vec<Op> {
    let l = Local::new(above(x, y, 0.55 * s), rot(4.0, -5.0, turn), s);
    let t = cfg.pick(0.34, 0.5);
    let mut ops = Vec::new();
    for (n, rise, len, start) in [(6, 0.3, 2.6, 0.0), (5, 0.95, 2.2, 0.6)] {
        for i in 0..n {
            let a = 2.0 * PI * (f64::from(i) + start) / f64::from(n);
            let d = l.dir(a.cos(), a.sin(), rise);
            ops.push(add(Leaf::new(l.p(a.cos() * 0.3, a.sin() * 0.3, -0.2), d, UP, len * s, 1.25 * s, t, 0.35 * s), 0.08));
        }
    }
    if eaten {
        ops.push(add(l.cone([0.0, 0.0, -0.5], [0.0, 0.1, 1.2], 0.75, 0.62), 0.15)); // stalk
        for (a, r) in [(0.3f64, 1.9), (1.5, 2.1), (2.7, 1.8), (4.1, 2.0), (5.3, 2.1)] {
            ops.push(sub(l.sphere([a.cos() * r, a.sin() * r, 1.3], 0.72), 0.05));
        }
        return ops;
    }
    // the head, wrapped in overlapping leaves with raised veins
    let (vein, m) = (cfg.pick(0.05, 0.0), l);
    let wrap = move |p: V3| {
        let q = m.local(p) - v(0.0, 0.0, 0.75);
        let r = q.len() + 1e-6;
        let a = q[1].atan2(q[0]) + 1.1 * (q[2] / r).clamp(-1.0, 1.0).acos();
        let w = modulo(a * 5.0 / (2.0 * PI), 1.0);
        (r - 1.4 - 0.22 * w * ((1.0 - w) / 0.12).min(1.0) - vein * (9.0 * a).sin() * (7.0 * q[2]).sin()) * 0.7 * s
    };
    let (o, e) = (l.p(0.0, 0.0, 0.75), V3::splat(1.9 * s));
    ops.push(add(Func(wrap, o - e, o + e), 0.08));
    ops
}

/// The cabbage patch: three plants and a stump, leaves dropped on the way, weeds.
fn patch(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, s, turn, eaten) in [(6.7, -4.8, 0.85, 10.0, false), (0.2, -9.0, 0.68, 50.0, false), (-6.2, -5.8, 0.85, 25.0, true), (-5.8, 7.0, 0.7, 70.0, false)] {
        ops.extend(cabbage(cfg, x, y, s, turn, eaten));
    }
    for (x, y) in [(9.6, -1.0), (-9.7, -2.0), (3.6, 9.0), (-1.0, 9.6), (4.6, -8.8), (-3.6, -9.4)] {
        ops.extend(deer::grass(cfg, above(x, y, -0.3), &mut rng));
    }
    for (x, y, a) in [(-3.4, -3.4, 0.7f64), (3.6, -2.0, 2.4), (0.2, 1.6, 4.0), (-4.2, 3.6, 5.4)] {
        ops.push(add(Leaf::new(above(x, y, 0.1), v(a.cos(), a.sin(), 0.12).unit(), UP, 2.3, 0.95, cfg.pick(0.34, 0.5), 0.3), 0.1));
    }
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-14.2, -15.2, H - 0.8), v(r_top + 0.4, r_top + 0.4, 29.5), cfg.vox(cfg.pick(0.1, 0.11)));
    doe(cfg, &mut f);
    let withers = f.surface_point(beast(0.0, -2.6, 17.0), UP, 8.0).ok_or("no withers")?[2] - H;
    hat(cfg, &mut f);
    scarecrow(cfg, &mut f);
    fawn(cfg, &mut f);
    patch(cfg, &mut f);
    // what stands on the ground ends at the rim; her head, the hat and the wren reach over it
    f.map(|p, d| {
        let rim = if p[2] < H + 5.0 { p[0].hypot(p[1]) - r_top + 0.3 } else { f64::MIN };
        d.max(H - 0.6 - p[2]).max(rim)
    });
    let solid = parts_over(f.to_solid()?, 1.0);
    figure(on_base(cfg, DIAM, Style::Earth, SEED, &[solid])?, &[("top", withers)])
}
