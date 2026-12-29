//! `barrels` (1x1): a dwarf has hacked the lid off a barrel of ale, leaned in to fill a tankard and fallen in head first.
//! The seat of his patched trousers fills the mouth of the barrel, his hobnailed boots kick the air, and one hand holds
//! the full tankard up over the rim: nothing spilled. The second barrel lies on chocks. Its tap drips, and a rat lies on
//! its back below with its mouth open and its feet up, like the dwarf. The third barrel serves as a table for his helmet
//! and a candle. On the ground: the lid with the axe in it, spare staves and a hoop.
use crate::geom::{M3, V3, interp, linspace, v};
use crate::kits::place::{Disc, Local};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, hull_points, place, relief_slab, rod, solid, sphere, torus, union};
use crate::kits::village_base::{PH, S, barrel, plate};
use crate::noise::{Noise2, Noise3};
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, add};
use crate::{Built, Cfg, Manifold, Result};

/// The open barrel: middle of its foot, radius, height, height of its rim.
const OPEN: V3 = v(-4.6, 3.8, PH);
const OPEN_R: f64 = 4.8;
const OPEN_H: f64 = 11.5;
const RIM: f64 = PH + OPEN_H;
/// The barrel that serves as a table, and the height of its lid.
const TABLE: V3 = v(-5.9, -6.2, PH);
const TABLE_H: f64 = 8.5;
const TOP: f64 = PH + TABLE_H - 0.4;
/// Axis of the lying barrel (x and z), and the mouth of its tap.
const LYING: [f64; 2] = [6.2, PH + 6.0];
const SPOUT: V3 = v(6.2, -5.45, 4.9);
/// Middle of the tankard.
const MUG: V3 = v(1.7, 0.9, 14.9);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![plate(S, S), ground(), open_barrel(cfg)];
    parts.extend(lying_barrel(cfg));
    parts.extend(table(cfg));
    parts.extend(lid_and_axe(cfg));
    parts.extend(spare_parts(cfg));
    for ops in [dwarf(cfg), rat(cfg)] {
        let body = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.5));
        parts.push(&body ^ &bx(-11.6, 11.6, -11.6, 11.6, PH - 0.4, 60.0));
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

/// Trodden earth on the plate, with a puddle under the tap.
fn ground() -> Manifold {
    let n = Noise2::new(2.4, 21);
    let xs: Vec<f64> = linspace(-11.1, 11.1, 60).collect();
    relief_slab(&xs, &xs, PH - 0.5, |x, y| {
        let earth = PH + 0.1 + (0.2 * n.at(x, y)).clamp(-0.25, 0.25);
        let puddle = ((x - 6.4) / 3.6).powi(2) + ((y + 6.6) / 3.4).powi(2) + 0.25 * n.at(0.7 * x, 0.7 * y);
        if puddle < 1.0 { PH + 0.12 } else { earth }
    })
}

/// The open barrel, full of ale to a hand's breadth below the rim.
fn open_barrel(cfg: &Cfg) -> Manifold {
    // a little wider than the recess of the lid, so that no rim of it is left
    let mouth = OPEN_R * 0.86 - cfg.pick(0.72, 1.18);
    let whole = barrel(cfg, OPEN[0], OPEN[1], OPEN[2], OPEN_R, OPEN_H);
    diff(&whole, &[cyl(OPEN[0], OPEN[1], RIM - 1.8, mouth, 3.0, cfg.seg(64))])
}

/// The barrel on its chocks, its head to the front, with the tap and the drip.
fn lying_barrel(cfg: &Cfg) -> Vec<Manifold> {
    let [x, z] = LYING;
    let seg = cfg.seg(20);
    let mut out = vec![barrel(cfg, 0.0, 0.0, 0.0, 4.0, 10.0).rotate(90.0, 0.0, 0.0).translate(x, 7.0, z)];
    for y in [-1.0, 5.0] {
        let foot = bx(x - 3.7, x + 3.7, y - 0.7, y + 0.7, PH - 0.1, PH + 1.0);
        out.push(hull(&[foot, bx(x - 3.0, x + 3.0, y - 0.7, y + 0.7, PH, PH + 3.2)]));
    }
    let tap = v(x, SPOUT[1], SPOUT[2] + 0.95);
    let key = v(x, -4.2, tap[2]);
    out.push(rod(v(x, -2.2, tap[2]), v(x, -3.1, tap[2]), 0.8, seg)); // collar in the head
    out.push(chain(&[v(x, -2.5, tap[2]), tap], &[0.55], seg));
    out.push(rod(tap, SPOUT, 0.5, seg));
    out.push(chain(&[key, key + v(0.0, 0.0, 1.5)], &[cfg.r_haft(0.45)], seg));
    out.push(chain(&[key + v(-0.85, 0.0, 1.5), key + v(0.85, 0.0, 1.5)], &[cfg.r_haft(0.45)], seg));
    // the ale runs into the rat's mouth
    out.push(chain(&[SPOUT + v(0.0, 0.0, 0.3), v(x, SPOUT[1], PH + 1.8)], &[cfg.r_feature(0.32)], seg));
    out
}

/// Upright barrel with the dwarf's helmet and a candle on it.
fn table(cfg: &Cfg) -> Vec<Manifold> {
    let seg = cfg.seg(32);
    let mut out = vec![barrel(cfg, TABLE[0], TABLE[1], TABLE[2], 4.0, TABLE_H)];

    // helmet: dome, ridge from front to back, brow band with rivets, two horns
    let mut parts = vec![
        sphere(1.0, seg).scale(1.75, 1.85, 2.2),
        sphere(1.0, seg).scale(cfg.pick(0.35, 0.55), 2.05, 2.45),
        cyl(0.0, 0.0, -0.2, 1.95, cfg.fdm_min(0.75, 1.0), seg),
    ];
    if !cfg.fdm {
        parts.extend((0..10).map(|i| {
            let (s, c) = (36.0 * f64::from(i) + 18.0).to_radians().sin_cos();
            at(&sphere(0.24, 12), v(1.93 * c, 1.93 * s, 0.2))
        }));
    }
    for s in [-1.0, 1.0] {
        let horn = [v(1.3 * s, 0.0, 1.1), v(2.3 * s, 0.0, 1.4), v(2.95 * s, -0.1, 2.1), v(3.05 * s, -0.2, 3.1)];
        parts.push(chain(&horn, &[0.65, 0.58, 0.46, cfg.r_feature(0.3)], cfg.seg(16)));
    }
    let helmet = &union(&parts) ^ &bx(-5.0, 5.0, -5.0, 5.0, -0.2, 6.0);
    out.push(at(&helmet.rotate(0.0, 0.0, 14.0), v(TABLE[0] - 0.7, TABLE[1] + 0.45, TOP + 0.05)));

    // candle in a pool of its wax
    let c = v(TABLE[0] + 1.6, TABLE[1] - 1.2, TOP - 0.1);
    out.push(at(&sphere(1.0, seg).scale(1.05, 0.95, 0.4), c + v(0.0, 0.0, 0.1)));
    out.push(cyl(c[0], c[1], c[2], 0.62, 1.9, seg));
    for (deg, low) in [(-110.0_f64, 0.5), (-20.0, 0.9), (130.0, 0.3)] {
        let (s, k) = deg.to_radians().sin_cos();
        let side = c + v(0.6 * k, 0.6 * s, 0.0);
        out.push(chain(&[side + v(0.0, 0.0, 1.75), side + v(0.0, 0.0, low)], &[cfg.r_feature(0.26)], 12));
    }
    let flame = [c + v(0.0, 0.0, 1.8), c + v(0.0, 0.0, 2.35), c + v(0.12, 0.0, 3.5)];
    out.push(chain(&flame, &[0.3, 0.48, cfg.r_feature(0.2)], cfg.seg(16)));
    out
}

/// The lid of the open barrel, split by the axe that still stands in it.
fn lid_and_axe(cfg: &Cfg) -> Vec<Manifold> {
    let c = v(1.2, -4.4, PH);
    let top = PH + 1.0;
    let hit = v(1.2, -4.6, PH + 0.7);
    let seam = |x: f64, w: f64, deep: f64| bx(c[0] + x - w / 2.0, c[0] + x + w / 2.0, -9.0, 0.0, top - deep, top + 1.0);
    // seams between the boards, and the split
    let cuts = [seam(-1.75, 0.3, 0.3), seam(1.75, 0.3, 0.3), seam(0.0, cfg.pick(0.35, 0.6), 0.6)];
    let lid = diff(&cyl(c[0], c[1], PH - 0.1, 2.9, 1.1, cfg.seg(64)), &cuts);

    // the edge points down and the haft up, both a little to the front
    let d = v(0.1, -0.78, 0.62).unit();
    let e = v(0.0, 0.0, -1.0).perp(d).unit();
    let m = M3([d, e.cross(d), e]);
    let eye = hit - e * 2.0;
    let (thick, edge) = (cfg.pick(0.5, 0.6), cfg.pick(0.12, 0.4));
    let mut pts = Vec::new();
    for a in [-1.0, 1.0] {
        for b in [-1.0, 1.0] {
            pts.push(v(0.65 * a, thick * b, -0.75));
            pts.push(v(0.65 * a, thick * b, 0.5));
            pts.push(v(1.45 * a, edge * b, 1.8));
            pts.push(v(0.9 * a, edge * b, 2.2));
        }
    }
    let haft = chain(&[eye - d * 0.95, eye + d * 6.4, eye + d * 7.2], &[cfg.r_haft(0.45), cfg.r_haft(0.45), 0.62], cfg.seg(16));
    vec![lid, place(&hull_points(&pts), m, eye), haft]
}

/// Staves and a hoop that were left over, behind the barrels.
fn spare_parts(cfg: &Cfg) -> Vec<Manifold> {
    // a stave is widest in the middle
    let stave = hull(&[bx(-3.6, 3.6, -0.5, 0.5, 0.0, 0.7), bx(-1.2, 1.2, -0.68, 0.68, 0.0, 0.7)]);
    let mut out: Vec<Manifold> = [(3.2, 9.0, 0.0, 4.0), (3.9, 10.4, 0.0, -3.0), (3.4, 9.7, 0.6, 17.0)]
        .into_iter()
        .map(|(x, y, z, turn)| at(&stave.rotate(0.0, 0.0, turn), v(x, y, PH + z)))
        .collect();
    out.push(at(&torus(1.8, cfg.fdm_min(0.4, 0.55), 8, cfg.seg(40)), v(8.8, 9.2, PH + 0.35)));
    out
}

/// Point on the outside of the open barrel, `out` proud of its staves; hoops stand 0.3 mm proud.
fn on_open(deg: f64, z: f64, out: f64) -> V3 {
    let h = z - PH;
    let r = OPEN_R * interp(h / OPEN_H, &[0.0, 0.25, 0.5, 0.75, 1.0], &[0.86, 0.95, 1.0, 0.95, 0.86]) + out;
    let (s, c) = deg.to_radians().sin_cos();
    v(OPEN[0] + r * c, OPEN[1] + r * s, z)
}

/// The dwarf, his back to the front: what sticks out of the barrel, with the tankard and the ale he has displaced.
fn dwarf(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(1.3, 5);
    let amp = cfg.pick(0.16, 0.06);
    let folds = move |p: V3| amp * n.at(v(1.2 * p[0], 1.2 * p[1], 0.6 * p[2]));
    let seat = v(OPEN[0], 3.6, 14.6);
    let mut o = vec![
        add(Ellipsoid(v(OPEN[0], 3.8, 11.3), v(3.0, 2.9, 3.6), M3::ID), 0.0), // paunch, stuck in the mouth of the barrel
        add(Displace(Ellipsoid(seat, v(3.1, 2.8, 2.4), M3::ID), folds.clone(), 0.2), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Displace(Sphere(seat + v(1.3 * s, -1.25, 0.5), 1.75), folds.clone(), 0.2), 0.3));
    }

    // legs: the left one kicks up, the right one is bent and shows its sole
    let legs = [
        (v(-6.1, 3.7, 15.4), v(-7.4, 4.6, 19.0), v(-8.2, 3.2, 22.4), v(0.0, 1.0, 0.0)),
        (v(-3.1, 3.9, 15.4), v(-2.0, 5.2, 19.0), v(-1.3, 1.6, 20.4), v(0.0, 0.0, 1.0)),
    ];
    for (hip, knee, ankle, _) in legs {
        o.push(add(Displace(Cone(hip, knee, 1.75, 1.25), folds.clone(), 0.2), 0.45));
        o.push(add(Displace(Cone(knee, ankle, 1.2, 1.0), folds.clone(), 0.2), 0.25));
    }
    for (_, knee, ankle, toes) in legs {
        o.extend(boot(cfg, knee, ankle, toes));
    }

    // belt, and a patch on the seat with its stitches
    o.push(add(Ring(v(OPEN[0], 3.7, 13.3), v(0.0, 0.0, 1.0), 2.7, cfg.pick(0.38, 0.5)), 0.05));
    let c = seat + v(1.3, -1.25, 0.5);
    let r = 1.75 + cfg.pick(0.24, 0.4);
    let patch = move |p: V3| {
        let q = p - c;
        (q.len() - r).max(q[0].abs() - 0.85).max((q[2] - 0.1).abs() - 0.8).max(q[1])
    };
    o.push(add(Func(patch, c - v(1.0, 2.3, 1.0), c + v(1.0, 0.1, 1.1)), 0.04));
    if !cfg.fdm {
        let on = |x: f64, z: f64| c + v(x, -(r * r - x * x - z * z).max(0.0).sqrt(), z);
        for t in [-0.45, 0.1, 0.6] {
            for s in [-1.0, 1.0] {
                o.push(add(Cone(on(0.7 * s, t), on(1.02 * s, t), 0.13, 0.13), 0.03));
                o.push(add(Cone(on(t, 0.1 + 0.65 * s), on(t, 0.1 + 0.97 * s), 0.13, 0.13), 0.03));
            }
        }
    }

    // the arm comes up between paunch and rim and lies on the rim
    let out = v(OPEN[0] - MUG[0], OPEN[1] - MUG[1], 0.0).unit();
    let (elbow, wrist) = (v(-2.3, 2.75, 12.6), MUG + out * 1.9 - v(0.0, 0.0, 0.1));
    o.push(add(Cone(v(-2.9, 3.3, 10.4), elbow, 0.95, 0.9), 0.1));
    let cuff = elbow.lerp(wrist, 0.6);
    o.push(add(Cone(elbow, cuff, 0.88, 0.85), 0.1));
    o.push(add(Ring(cuff, (wrist - elbow).unit(), 0.72, 0.34), 0.06)); // rolled-up sleeve
    o.push(add(Cone(cuff, wrist, 0.72, 0.6), 0.1));

    // tankard, upright: staves, two hoops, foam that stays in
    let up = v(0.0, 0.0, 1.0);
    o.push(add(Disc::new(MUG - up * 1.45, MUG + up * 1.5, 1.2, 1.08), 0.0));
    for z in [-1.2, 1.25] {
        o.push(add(Disc::new(MUG + up * (z - 0.22), MUG + up * (z + 0.22), 1.36, 1.36), 0.02));
    }
    o.extend(hand(cfg, out));
    let handle = cfg.r_haft(0.45);
    // between the tips of the fingers and the thumb
    let side = v(1.0, 0.0, 0.0);
    let bow = [MUG + side * 1.0 + up * 0.95, MUG + side * 2.1 + up * 0.75, MUG + side * 2.1 - up * 0.6, MUG + side * 1.0 - up * 0.95];
    for w in bow.windows(2) {
        o.push(add(Cone(w[0], w[1], handle, handle), 0.05));
    }
    for (x, y, z, r) in [(0.0, 0.0, 1.6, 0.8), (0.5, 0.3, 1.75, 0.5), (-0.5, 0.25, 1.75, 0.48), (0.1, -0.55, 1.7, 0.5), (0.05, 0.1, 2.25, 0.5)] {
        o.push(add(Sphere(MUG + v(x, y, z), r), 0.1));
    }

    // foam on the rim of the barrel, and the ale that ran over it
    for (deg, r) in [(-152.0, 0.6), (-140.0, 0.72), (-128.0, 0.55), (-92.0, 0.6), (-80.0, 0.7), (-62.0, 0.55), (170.0, 0.6), (60.0, 0.65), (95.0, 0.6)] {
        o.push(add(Sphere(on_open(deg, RIM + 0.05, -0.35), r), 0.15));
    }
    for (deg, low) in [(-142.0, 5.2), (-126.0, 8.6), (-84.0, 6.6), (-64.0, 9.4), (172.0, 7.0)] {
        let r = cfg.pick(0.36, 0.5);
        // over the upper hoops, which reach about 0.2 mm beyond the line of the staves
        let mut line: Vec<V3> = vec![on_open(deg, RIM, -0.2), on_open(deg, RIM - 0.5, 0.1)];
        line.extend(linspace(RIM - 1.6, low, 4).map(|z| on_open(deg, z, 0.12)));
        for w in line.windows(2) {
            o.push(add(Cone(w[0], w[1], r, r), 0.05));
        }
        o.push(add(Sphere(on_open(deg, low, 0.12), r * 1.35), 0.1)); // drop
    }
    o
}

/// The hand round the tankard: `out` points from the tankard to the arm. The fingers go round the front, the thumb below
/// them round the back.
fn hand(cfg: &Cfg, out: V3) -> Vec<Op> {
    let up = v(0.0, 0.0, 1.0);
    let front = up.cross(out);
    let r = cfg.pick(0.32, 0.5);
    let ring = |deg: f64, z: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        MUG + up * z + (out * c + front * s) * (1.14 + 0.8 * r)
    };
    let mut o = vec![add(Ellipsoid(MUG + out * 1.6, v(0.6, 0.85, 1.05), M3([out, up.cross(out), up])), 0.2)];
    let n = cfg.choose(4, 2);
    for i in 0..n {
        let z = 0.12 + (f64::from(i) - 0.5 * f64::from(n - 1)) * cfg.pick(0.56, 0.95);
        // the outer fingers are shorter
        let long = 150.0 - 9.0 * (f64::from(i) - 0.5 * f64::from(n - 1)).abs();
        let line = [15.0, 0.4 * long, 0.7 * long, long].map(|deg| ring(deg, z));
        for w in line.windows(2) {
            o.push(add(Cone(w[0], w[1], r, r), 0.04));
        }
        o.push(add(Sphere(ring(22.0, z), r * 1.22), 0.05)); // knuckle
    }
    let thumb = [ring(-15.0, -0.5), ring(-55.0, -0.65), ring(-95.0, -0.55)];
    for w in thumb.windows(2) {
        o.push(add(Cone(w[0], w[1], r * 1.2, r * 1.1), 0.08));
    }
    o
}

/// Boot at the end of a shin, the toes turned as far toward `toes` as the shin allows.
fn boot(cfg: &Cfg, knee: V3, ankle: V3, toes: V3) -> Vec<Op> {
    let up = (knee - ankle).unit();
    let t = toes.perp(up).unit();
    let k = Local::new(ankle, M3([t.cross(up), t, up]), 1.0);
    let mut o = vec![
        add(k.disc([0.0, -0.1, -0.6], [0.0, 0.0, 2.1], 1.12, 1.3, 0.15), 0.08),
        add(k.ell([0.0, 1.0, -0.65], [1.15, 2.1, 0.95]), 0.3),
        add(k.ell([0.0, 2.1, -0.75], [1.1, 1.05, 0.85]), 0.2), // toe cap
        add(Ring(k.p(0.0, 0.0, 2.0), up, 1.22, cfg.pick(0.36, 0.5)), 0.05),
        add(k.cuboid([0.0, 0.85, -1.4], [1.15, 2.25, 0.3], 0.2), 0.05), // sole
        add(k.cuboid([0.0, -0.72, -1.8], [1.05, 0.68, 0.4], 0.15), 0.05), // heel
    ];
    // laces over the instep
    for (y, z) in [(1.1, 0.95), (1.12, 0.35)] {
        o.push(add(k.cone([-0.6, y, z], [0.6, y, z + 0.25], cfg.pick(0.2, 0.35), cfg.pick(0.2, 0.35)), 0.04));
    }
    if !cfg.fdm {
        for (x, y) in [(-0.6, 0.6), (0.6, 0.6), (0.0, 1.1), (-0.6, 1.6), (0.6, 1.6), (0.0, 2.15), (-0.45, 2.6), (0.45, 2.6)] {
            o.push(add(k.sphere([x, y, -1.68], 0.22), 0.02)); // hobnails
        }
    }
    o
}

/// The rat on its back, head under the tap: paws on a full belly, feet in the air.
fn rat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(LYING[0], -8.2, PH), M3::ID, 1.0);
    let n = Noise3::new(0.7, 9);
    let amp = cfg.pick(0.12, 0.0);
    let fur = move |p: V3| amp * n.at(v(1.6 * p[0], 0.5 * p[1], 1.6 * p[2]));
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.0, 1.35], [1.55, 2.0, 1.4]), fur.clone(), 0.15), 0.0),
        add(Displace(k.ell([0.0, 1.7, 1.15], [1.15, 1.3, 1.05]), fur.clone(), 0.15), 0.4),
        add(Displace(k.ell([0.0, 2.9, 1.3], [0.95, 1.0, 0.9]), fur, 0.15), 0.3),
        // the snout points up; the lower jaw is on the side of the belly
        add(k.cone([0.0, 3.05, 1.6], [0.0, 3.3, 2.5], 0.7, 0.38), 0.2),
        add(k.cone([0.0, 2.6, 1.6], [0.0, 2.15, 2.4], 0.45, cfg.r_feature(0.28)), 0.12),
        add(k.sphere([0.0, 3.5, 2.7], cfg.pick(0.28, 0.42)), 0.05), // nose
    ];
    let thin = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.55 * s, 3.4, 1.95], cfg.pick(0.24, 0.34)), 0.03)); // eye
        o.push(add(k.ell([1.2 * s, 3.4, 0.95], [0.85, thin, 0.8]), 0.08)); // ear
        o.push(add(k.cone([1.0 * s, 1.6, 1.8], [1.4 * s, 0.9, 2.4], 0.45, 0.38), 0.15));
        o.push(add(k.cone([1.4 * s, 0.9, 2.4], [0.5 * s, 0.45, 2.85], 0.38, thin), 0.06)); // paw on the belly
        o.push(add(k.cone([1.0 * s, -1.1, 1.6], [1.5 * s, -1.9, 2.6], 0.8, 0.5), 0.25));
        o.push(add(k.cone([1.5 * s, -1.9, 2.6], [1.6 * s, -2.0, 4.1], 0.42, 0.42), 0.1)); // long foot
        for x in cfg.choose(vec![-0.42, 0.0, 0.42], vec![-0.4, 0.4]) {
            o.push(add(k.cone([1.6 * s, -2.0, 4.0], [1.6 * s + x, -1.9, 4.75], cfg.r_feature(0.24), cfg.r_feature(0.2)), 0.05));
        }
    }
    let tail = [[0.0, -1.7, 0.6], [-1.2, -2.6, 0.4], [-3.0, -2.6, 0.35], [-4.6, -1.7, 0.35], [-4.5, -0.6, 0.35], [-3.6, -0.3, 0.35]];
    let (thick, tip) = (0.55, cfg.r_haft(0.45));
    o.push(add(k.vine(&tail, &[thick, thick, 0.5, tip, tip, tip]), 0.1));
    o
}
