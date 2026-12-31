//! Caramel Dragon, Large, 50 mm base: the oldest hunger in the candy realm, a dragon of slow, golden caramel that never
//! quite sets. It rears over a cluster of chocolate-dipped nuts with its wings half spread and its hide running off it in
//! ropes. Candy corn stands in a crest from its skull to its tail, and its horns are twisted barley sugar. Between its
//! forefeet squats a goblin with a stall to run: it holds an apple on a stick into the drool and a finger to its lips.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::dragon::skull;
use crate::kits::candy::{assemble, coat, corn_in, figure_field, frosting, sprinkles, stout_ops, TwistTube};
use crate::kits::dragon::eyes;
use crate::kits::goblin::{grip_hand_ops, head_ears, Mood};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::place::{two_bone, Local};
use crate::kits::true_dragon::{fore_leg, hind_leg, rock_z, spine, wing, ROCK};
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, rod, smax, sub, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// The apple in the drool: over the base top, and its radius.
const DIPPED: (V3, f64) = (v(-1.0, -10.3, 21.9), 1.6);

/// Body of an apple of radius r round c, its stalk toward `out`: broad shoulders, five lobes at both ends, a dimple.
fn fruit(c: V3, r: f64, out: V3) -> impl Prim {
    let m = basis(out, if out[0].abs() < 0.9 { v(1.0, 0.0, 0.0) } else { UP });
    let relief = move |p: V3| {
        let q = m.inv(p - c) / r;
        let lobe = 0.045 * r * (5.0 * q[1].atan2(q[0])).cos() * q[2].abs().min(1.0).powi(2);
        // narrower at the flower end, hollow round the stalk
        lobe - 0.07 * r * q[2].clamp(-1.0, 1.0) + 0.3 * r * (1.0 - q[0].hypot(q[1]) / 0.5).max(0.0).powi(2) * f64::from(u8::from(q[2] > 0.0))
    };
    Displace(Ellipsoid(c, v(r, r, 0.97 * r), m), relief, 0.12 * r)
}

/// Nut: a kernel with its long axis along x of m, furrowed lengthwise, with a skin that is flaking.
fn nut(n: &Arc<Noise3>, c: V3, radii: V3, m: M3) -> impl Prim {
    let n = Arc::clone(n);
    let relief = move |p: V3| {
        let q = m.inv(p - c);
        let a = (q[2] / radii[2]).atan2(q[1] / radii[1]);
        let furrow = (9.0 * a + 2.4 * n.at(v(q[0] * 0.8, q[1], q[2]))).sin();
        let flake = ((n.at(p * 1.7) - 0.25) / 0.06).clamp(0.0, 1.0);
        0.09 * furrow + 0.1 * n.at(p.zip(v(3.0, 3.0, 1.0), |a, b| a * b)) + 0.1 * flake
    };
    Displace(Ellipsoid(c, radii, m), relief, 0.2)
}

/// An apple of radius r with a stick toward `out`, `len` long from its middle; the hollow is where the stick goes in.
fn apple(cfg: &Cfg, c: V3, r: f64, out: V3, len: f64) -> [Op; 3] {
    let out = out.unit();
    [
        add(fruit(c, r, out), 0.04),
        sub(Sphere(c + out * (1.35 * r), 0.55 * r), 0.15),
        add(rod(c, c + out * len, cfg.r_haft(0.45)), 0.05),
    ]
}

/// A finished caramel apple, set down on its head: caramel up to a wavy edge and in a foot round it, the stick in the air.
fn finished(cfg: &Cfg, c: V3, r: f64, out: V3, foot: f64) -> Vec<Op> {
    let mut ops: Vec<Op> = apple(cfg, c, r, out, r + 3.0).into();
    let t = cfg.pick(0.32, 0.5);
    let skin = move |p: V3| {
        let q = p - c;
        let run = 0.05 * (9.0 * q[1].atan2(q[0]) + 2.0 * q[2]).sin(); // where the coat ran down before it set
        smax(q.len() - r - t - run, q[2] - 0.3 * r - 0.22 * (4.0 * q[1].atan2(q[0]) + c[0]).sin(), 0.25)
    };
    let e = V3::splat(r + t + 0.1);
    ops.push(add(Func(skin, c - e, c + e), 0.05));
    ops.push(add(Ellipsoid(v(c[0], c[1], foot), v(1.35 * r, 1.25 * r, 0.6), M3::ID), 0.35));
    ops
}

/// The goblin on the nuts between the forefeet, with the apple it is dipping.
fn goblin(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let on_nuts = |x: f64, y: f64| v(x, y, rock_z(x, y, h) + 0.2);
    let mut ops = vec![
        add(limb(&[at(0.1, -11.7, 12.6), at(0.2, -12.3, 14.2), at(0.5, -12.6, 16.0)], &[1.55, 1.7, 1.5], 6), 0.0),
        add(rod(at(-0.8, -12.4, 16.5), at(1.8, -12.6, 16.5), 0.95), 0.5), // shoulders
        add(rod(at(0.5, -12.6, 16.0), at(1.1, -13.1, 18.6), 0.85), 0.4),
    ];
    // backbone
    for u in linspace(0.0, 1.0, 5) {
        ops.push(add(Sphere(at(0.1 + 0.4 * u, -10.3 - 0.8 * u, 12.8 + 3.4 * u), 0.42), 0.15));
    }
    // it squats, knees out, the toes hooked over the nuts
    for sx in [-1.0, 1.0] {
        let ankle = on_nuts(sx * 1.4, -12.9) + UP * 0.7;
        let hip = at(0.1 + sx * 0.8, -11.9, 12.6);
        let (knee, ankle) = two_bone(hip, ankle, 3.2, 3.1, v(sx * 0.45, -1.0, 0.5));
        ops.push(add(limb_swell(&[hip, knee, ankle], &[1.15, 0.78, 0.58], 8, &[(0.5, 0.12)]), 0.35));
        let ball = on_nuts(sx * 1.45, -13.9) + UP * 0.15;
        ops.push(add(Tube::new(&[on_nuts(sx * 1.4, -12.5), ankle - UP * 0.35, ball], &[0.55, 0.55, 0.6], false), 0.25));
        for dx in [-0.45, 0.0, 0.45] {
            let toe = [ball + v(dx * 0.6, 0.0, 0.0), on_nuts(sx * 1.45 + dx, -14.7), on_nuts(sx * 1.45 + 1.3 * dx, -15.4)];
            ops.push(add(Tube::new(&toe, &[0.42, 0.42, cfg.r_feature(0.3)], false), 0.1));
        }
    }
    // the right arm holds the stick
    let (dip, r) = (DIPPED.0 + UP * h, DIPPED.1);
    let fist = at(-4.6, -12.2, 17.6);
    let axis = (dip - fist).unit();
    let sh = at(-0.8, -12.5, 16.5);
    let elbow = two_bone(sh, fist, 2.5, 2.5, v(-0.3, -0.3, -1.0)).0;
    let back = ((elbow - fist).unit() * 0.7 - v(0.0, 0.8, 0.0)).perp(axis);
    ops.push(add(limb_swell(&[sh, elbow, fist + back * 0.9], &[0.85, 0.62, 0.52], 8, &[(0.5, 0.1)]), 0.3));
    // the left forefinger lies on its lips: keep quiet
    let k = Local::new(at(1.1, -13.3, 19.1), rot(-8.0, 6.0, -12.0), 0.85);
    let hush = k.p(0.35, -3.0, -3.3);
    let sh = at(1.8, -12.6, 16.5);
    let elbow = two_bone(sh, hush, 2.5, 2.5, v(1.0, -0.1, -0.6)).0;
    ops.push(add(limb_swell(&[sh, elbow, hush], &[0.85, 0.62, 0.52], 8, &[(0.5, 0.1)]), 0.3));
    ops.push(add(k.ell([0.35, -3.0, -3.2], [0.8, 0.75, 0.9]), 0.2));
    for z in [-2.85, -3.35, -3.85] {
        ops.push(add(k.cone([-0.25, -3.55, z], [0.75, -3.6, z], 0.33, 0.33), 0.06));
    }
    ops.push(add(k.vine(&[[0.3, -2.95, -2.8], [0.22, -2.8, -1.9], [0.12, -2.55, -1.15]], &[0.42, 0.42, 0.38]), 0.06));
    // belt, loincloth and the sticks still to be used
    let waist = v(0.05, -0.3, 1.0).unit();
    let t = cfg.pick(0.65, 1.1);
    let flap = |a: V3, b: V3| FlatCone::new(a, b, 0.95, 0.75, t, v(1.0, 0.0, 0.0)).rounded(0.2);
    ops.push(add(flap(at(0.05, -13.6, 13.5), at(0.0, -14.5, 11.4)), 0.12));
    ops.push(add(flap(at(0.1, -10.3, 13.2), at(0.1, -9.5, 11.2)), 0.12));
    ops.push(add(Ring(at(0.15, -11.95, 13.4), waist, 1.6, 0.36), 0.08));
    for (dx, dz) in [(0.0, 0.0), (0.45, 0.5), (0.2, -0.4)] {
        ops.push(add(rod(at(1.5 + dx, -11.0 - dx, 12.0), at(2.0 + 1.5 * dx, -10.2 - dx, 15.4 + dz), cfg.r_haft(0.45)), 0.05));
    }
    stout_ops(cfg, &mut ops);
    // the ear beside the stick is laid back
    ops.extend(head_ears(cfg, &k, Mood::Grin, [[3.5, 1.2, 0.4], [4.6, 0.7, 1.3]]));
    // some of the drool has missed the apple
    ops.push(add(k.ell([0.3, 0.5, 2.1], [1.2, 1.1, 0.45]), 0.2));
    ops.push(add(k.vine(&[[-0.5, 0.0, 2.2], [-1.0, -0.9, 1.75], [-1.1, -1.45, 1.3]], &[0.5, 0.4, 0.45]), 0.15));

    ops.extend(apple(cfg, dip, r, fist - dip, (fist - dip).len() + 1.6));
    ops.push(add(coat(Sphere(dip, r), cfg.pick(0.32, 0.5), dip[2] + 0.1, 1.0, 6, seed, (dip[0], dip[1])), 0.05));
    ops.extend(grip_hand_ops(cfg, fist, axis, back, cfg.r_haft(0.45), 1.0, 245.0));
    ops
}

/// The stall round the nut cluster: a basket of apples, one bitten, two finished, and one on the dragon's tail. Returns
/// the parts and the discs (x, y, radius) they stand on.
fn stall(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<(f64, f64, f64)>) {
    let mut ops = Vec::new();
    for (x, y, lean) in [(9.6, -17.6, v(0.12, -0.05, 1.0)), (12.9, -14.9, v(-0.1, 0.12, 1.0))] {
        ops.extend(finished(cfg, v(x, y, h + 2.2), 1.7, lean, h + 0.75));
    }
    // the basket: a woven tub, heaped full
    let (c, rim) = (v(-10.2, -15.8, h), 3.7);
    let tub = move |p: V3| {
        let q = p - c;
        // round withies that pass in front of and behind eighteen stakes, every other row the other way
        let (row, a) = ((q[2] / 0.62).floor(), q[1].atan2(q[0]));
        let round = (1.0 - (2.0 * (q[2] / 0.62 - row) - 1.0).powi(2)).max(0.0).sqrt();
        let weave = 0.24 * round * (0.55 + 0.45 * (9.0 * a + PI * row).cos()) - 0.1;
        smax(q[0].hypot(q[1]) - 2.0 - 0.17 * q[2] - weave, (q[2] - 0.5 * rim).abs() - 0.5 * rim, 0.2) * 0.8
    };
    ops.push(add(Func(tub, c - v(3.0, 3.0, 0.1), c + v(3.0, 3.0, rim + 0.1)), 0.1));
    let top = c + UP * rim;
    for (x, y, z) in [(-1.15, -0.8, 0.5), (1.2, -0.7, 0.45), (0.0, 1.2, 0.5), (0.05, -0.1, 1.5)] {
        ops.push(add(fruit(top + v(x, y, z), 1.27, v(0.3 * x, 0.3 * y, 1.0).unit()), 0.03));
        let stalk = top + v(1.12 * x, 1.12 * y, z + 0.75);
        ops.push(add(rod(stalk, stalk + v(0.2 * x, 0.25, 0.85), cfg.r_haft(0.3)), 0.04));
    }
    ops.push(add(Ring(top, UP, 2.6, 0.42), 0.06));
    let handle: Vec<V3> = linspace(0.0, PI, 13).map(|a| top + v(2.45 * a.cos(), 0.9 * a.cos(), 3.9 * a.sin())).collect();
    ops.push(add(limb(&handle, &[cfg.fdm_min(0.48, 0.6); 2], 2), 0.1));
    // the one it could not wait for: three bites
    let c = v(-14.3, -13.0, h + 2.0);
    ops.push(add(fruit(c, 1.6, v(0.7, 0.5, 0.4).unit()), 0.1));
    for d in [v(0.55, -1.0, 0.75), v(-0.35, -1.15, 0.6), v(0.1, -1.0, 1.2)] {
        ops.push(sub(Displace(Sphere(c + d.unit() * 1.65, 0.75), |p: V3| 0.05 * (9.0 * p[0]).sin(), 0.06), 0.05)); // grooves of the teeth
    }
    // last time's got away: it is still stuck to the tail
    ops.extend(finished(cfg, v(13.7, 16.0, h + 2.4), 1.5, v(0.35, 0.3, 1.0), h + 0.8));
    (ops, vec![(9.6, -17.6, 3.0), (12.9, -14.9, 3.0), (-10.2, -15.8, 3.4), (-14.3, -13.0, 2.4), (13.7, 16.0, 2.8)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4826;
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let b = spine(cfg, h);
    let mut ops = b.tubes(0.1);
    for (y, z, rad, pitch, k) in [
        (-2.0, 19.6, v(4.5, 3.8, 4.4), 22.0, 1.5),
        (0.2, 15.2, v(4.3, 4.0, 4.3), 32.0, 1.5),
        (3.7, 11.6, v(3.9, 3.6, 3.4), 40.0, 1.2),
        (-3.6, 24.0, v(2.3, 2.3, 2.8), -5.0, 1.2),
    ] {
        ops.push(add(Ellipsoid(v(0.0, y, h + z), rad, rot(pitch, 0.0, 0.0)), k));
    }
    let (hc, h_r) = (v(0.0, -7.1, h + 33.6), rot(10.0, 0.0, 0.0));
    let hp = |x: f64, y: f64, z: f64| hc + h_r * v(x, y, z);
    // the bare head: horns, frills and crest are of candy. The last teeth, at the corners of the gape, are left out
    let head = skull(cfg, hc, h_r, 32.0, V3::splat(1.0));
    let in_front = |o: &Op| {
        let (lo, hi) = o.prim.bbox();
        o.cut || h_r.inv((lo + hi) / 2.0 - hc)[1] < -1.2
    };
    let mut det: Vec<Op> = head.det.into_iter().filter(in_front).collect();
    ops.extend(head.body);
    ops.push(add(limb(&[b.p[0], hp(0.0, 1.4, -0.4)], &[b.r[0], 1.75], 4), 0.7));
    for sx in [-1.0, 1.0] {
        hind_leg(cfg, sx, h, &mut ops, &mut det);
        fore_leg(cfg, sx, h, &mut ops, &mut det);
        let horn = [
            hp(sx * 1.15, 1.2, 1.4),
            hp(sx * 2.4, 3.0, 3.8),
            hp(sx * 3.4, 5.6, 4.2),
            hp(sx * 3.4, 7.8, 2.8),
            hp(sx * 4.2, 9.2, 3.8),
        ];
        det.push(add(TwistTube::tapered(&horn, &[1.15, 1.0, 0.8, 0.6, 0.36], 3, 0.24, 4.2), 0.25));
        // cheek horns of candy corn
        for (y, z, l) in [(0.6, -0.9, 1.9), (1.7, -0.3, 2.2)] {
            det.extend(corn_in(cfg, hp(sx * 1.7, y, z), h_r * v(sx * 0.7, 0.9, -0.1), l + 0.9, 0.72, 0.12, 0.08));
        }
    }
    // crest of candy corn down the spine
    let last = b.p.len() - 1;
    let end = b.s[last];
    let mut at = 0.6;
    while at < end - 0.8 {
        let i = b.s.partition_point(|&s| s < at);
        let l = interp(at, &[0.0, 6.0, 14.0, 22.0, 30.0, 45.0, end], &[1.9, 2.5, 3.7, 3.5, 2.9, 1.9, 1.3]);
        let root = b.p[i] + b.back[i] * (b.r[i] - 0.45);
        det.extend(corn_in(cfg, root, b.back[i] + b.t[i] * 0.45, l + 0.45, 0.36 * l, 0.15, 0.1));
        at += 0.8 * l;
    }
    // tail tip
    det.extend(corn_in(cfg, b.p[last] - b.t[last] * 0.6, b.t[last], 5.2, 1.7, 0.35, 0.09));
    let wings: Vec<Op> = [-1.0, 1.0].into_iter().flat_map(|sx| wing(cfg, sx, h)).collect();
    let mut drips = Vec::new();
    let drip = |p: V3, l: f64, r0: f64, k: f64| {
        let e = p - UP * l;
        [
            add(Tube::new(&[p + UP * 0.3, p - UP * 0.35 * l, e], &[r0, 0.55 * r0 + 0.12, rf(0.4 * r0)], false), k),
            add(Sphere(e, 0.72 * r0 + 0.06), 0.2),
        ]
    };
    for sx in [-1.0, 1.0] {
        for (x, y, z, l) in [
            (13.0, 4.2, 28.6, 2.6),
            (9.4, 4.2, 25.0, 3.4),
            (6.4, 4.2, 23.4, 2.4),
            (17.0, 11.4, 19.6, 3.6),
            (20.5, 7.6, 27.8, 2.8),
            (19.3, 3.2, 35.4, 2.2),
        ] {
            drips.extend(drip(v(sx * x, y, h + z), l * (if sx > 0.0 { 1.0 } else { 0.8 }), 0.85, 0.45));
        }
        drips.extend(drip(v(sx * 5.4, -2.9, h + 15.4), 2.6, 1.0, 0.45));
        drips.extend(drip(v(sx * 2.2, -4.2, h + 13.8), 2.4, 1.0, 0.45));
    }
    let under_jaw = |x: f64, y: f64| {
        let hinge = v(0.0, 1.0, -1.15);
        hc + h_r * (hinge + rot(32.0, 0.0, 0.0) * (v(x, y, -2.1) - hinge))
    };
    for (x, y, l) in [(0.7, -3.6, 2.0), (-0.8, -3.6, 2.6)] {
        drips.extend(drip(under_jaw(x, y), l, 0.7, 0.25));
    }
    // the longest runs from the chin onto the goblin's apple, drawn thin where it is about to part
    let (from, to) = (under_jaw(0.0, -5.2) + UP * 0.3, DIPPED.0 + UP * (h + DIPPED.1 - 0.2));
    let mid = from.lerp(to, 0.55) - v(-0.15, 0.0, 0.2);
    drips.push(add(limb(&[from, from.lerp(mid, 0.5), mid, to + UP * 0.6, to], &[1.0, 0.72, 0.5, 0.62, 1.05], 6), 0.25));

    // chocolate-dipped nut cluster in place of the boulder
    let (c0, rad) = (ROCK.0 + UP * h, ROCK.1);
    let n1 = Arc::new(Noise3::new(2.4, SEED));
    let mut rng = Rng::new(SEED);
    let mut rock = vec![add(Ellipsoid(c0, rad - V3::splat(0.5), M3::ID), 0.0)];
    let gold = PI * (3.0 - 5.0_f64.sqrt());
    for i in 0..46 {
        let z = 1.0 - (i as f64 + 0.5) / 34.0;
        if z < -0.4 {
            break;
        }
        let q = (1.0 - z * z).sqrt();
        let a = i as f64 * gold;
        let u = v(q * a.cos(), q * a.sin(), z);
        let c = c0 + u.zip(rad - V3::splat(1.75), |a, b| a * b);
        rock.push(add(
            nut(&n1, c, v(2.0, 1.55, 1.75), rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(0.0, 180.0))),
            0.22,
        ));
    }

    let bounds = [&ops, &rock, &wings, &det, &drips].map(|o| ops_bounds(o));
    let (lo, hi) = bounds.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let mut f = Field::new(v(lo[0] - 1.0, lo[1] - 1.0, (lo[2] - 1.0).max(h - 0.8)), hi + V3::splat(1.0), cfg.vox(0.146));
    f.apply_ops(&ops);
    // slow folds of caramel instead of scales, drawn into fine lines on the way down; bubbles from the boiling, some of
    // them burst
    let (burst, blister) = (bubbles(2.4, 0.3, (0.28, 0.5), SEED), bubbles(3.4, 0.3, (0.45, 0.85), SEED + 4));
    let muzzle = hp(0.0, -2.6, 0.0);
    f.ripple(0.8, |p| {
        let w = n1.at(v(p[0], p[1], p[2] * 0.45));
        let sag = (2.1 * (p[2] - h) + 2.6 * w + 0.5 * p[1]).sin();
        let quiet = (((p - muzzle).len() - 4.6) / 2.0).clamp(0.0, 1.0);
        let line = (5.5 * (p[0].abs() + 0.6 * p[1]) + 3.0 * w).sin() * (0.5 + 0.5 * sag);
        -quiet * (0.13 * sag + 0.16 * w + 0.045 * line - 0.2 * burst(p) + 0.17 * blister(p))
    });
    f.apply_ops(&rock);
    f.apply_each(&det);
    f.apply_each(&wings);
    f.apply_ops(&drips);
    eyes(&mut f, &head.marks);
    let top = f.surface_point(head.marks.top, UP, 4.0).ok_or("no crown")?;

    let mut ground = vec![frosting(h, r_top, SEED, 0.7, 1.0)];
    ground.extend(
        [(0.0, 1.0, 9.6, 8.2), (0.6, -11.4, 11.4, 8.4), (8.6, 14.6, 7.4, 4.2), (-9.4, 6.6, 4.4, 3.6), (14.4, 3.6, 3.2, 3.6)]
            .map(|(x, y, a, b)| add(Ellipsoid(v(x, y, h + 0.6), v(a, b, 0.85), M3::ID), 0.5)),
    );
    let (props, taken) = stall(cfg, h);
    let nuts = [(-14.4, -8.6, 30.0), (-16.6, -4.6, 80.0), (15.0, -9.6, 120.0), (-12.6, 13.6, 10.0), (-15.4, 11.4, 60.0)];
    for (x, y, a) in nuts.iter().copied() {
        ground.push(add(
            nut(&n1, v(x, y, h + 1.5), v(2.3, 1.45, 1.35), rot(0.0, 8.0, a)),
            0.12,
        ));
    }
    ground.extend(props);
    ground.extend(sprinkles(
        cfg,
        h,
        r_top,
        50,
        SEED,
        &[
            &[(0.0, 1.0, 9.4), (0.6, -11.4, 10.6), (8.6, 14.6, 6.4), (14.4, 3.6, 4.0)][..],
            &nuts.iter().copied().map(|(x, y, _)| (x, y, 3.2)).collect::<Vec<_>>(),
            &taken,
        ]
        .concat(),
        0.7,
    ));

    // on a finer grid than the dragon: its face is small
    let thief = figure_field(cfg, &goblin(cfg, h, SEED), h, 0.09);
    figure(assemble(cfg, DIAM, SEED, vec![f, thief], &ground, 0.134)?, &[("top", top[2] - h)])
}
