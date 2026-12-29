//! Haunted Gothic Town (#141), batch 7: Blighted Farm (#161), 3x2. A sinking half-timbered farmhouse with boards over the holes
//! in its slates; five rows of withered corn with rotten pumpkins and a scarecrow that no crow is afraid of; a cart that has
//! lost a wheel; an animal pen with a broken rail and nothing left in it but a skull. The roof lifts off.
//!
//! Units mm, Z up, front = -Y. Prints: base, roof.
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::capital::{bed, hearth, stool, table};
use crate::kits::gothic::{
    Roof, Wear, ZF, ZG, boarded, cobweb, dead_ivy, doorway, shutter, stone, storey, warped_timber, window,
};
use crate::kits::gothic_outskirts::{earth, leaves, rail_fence, roof_patch};
use crate::kits::mountain::face_xf;
use crate::kits::ruin_props::barrel;
use crate::kits::steppe_camp::{cart_bed, wheel};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, chain, cyl_x, diff, field, hull, prism, rod, solid, sphere, union};
use crate::kits::village_props::crow;
use crate::kits::village_walls::floorboards;
use crate::kits::war::beast_skull;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Op, Ring, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sizes of the plate.
const HX: f64 = 1.5 * G;
const HY: f64 = G;
/// Walls of the house [x0, x1, y0, y1], top of its stone foot, wall head.
const R: [f64; 4] = [-36.2, -9.8, -4.0, 23.4];
const ZS: f64 = 8.0;
const ZH: f64 = 36.4;
/// The field [x0, x1, y0, y1], its first row and the distance of the rows.
const FIELD: [f64; 4] = [-3.4, 36.6, -23.8, 2.4];
const ROW: [f64; 2] = [-21.0, 5.2];
/// Foot of the scarecrow, on the third row.
const CROW: [f64; 2] = [16.0, -10.6];
/// The pen [x0, x1, y0, y1].
const PEN: [f64; 4] = [1.0, 36.0, 7.6, 23.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(161);
    let rng = &mut rng;
    let roof = Roof {
        r: R,
        z: ZH,
        pitch: 52.0,
        sag: 2.6,
        over: [1.4, 1.0],
        gable: "timber",
        window: Some(window(0.0, ZH + 4.0, 4.8, 8.6)),
        stack: Some([5.6, 7.6, 5.0]),
        lost: &[[1.0, -8.0, 5.0, 4.6], [1.0, 0.0, 2.0, 4.0], [-1.0, -9.0, 3.0, 4.6], [-1.0, 8.0, 5.0, 5.0]],
    };
    let patches = [([1.0, -4.0, 7.4], [6.6, 6.0], 7.0), ([1.0, 9.4, 5.6], [6.0, 5.4], -9.0), ([-1.0, 1.0, 10.0], [6.6, 6.6], -5.0), ([-1.0, -8.0, 14.4], [4.6, 5.0], 10.0)];
    let mut lid: Vec<Manifold> = patches.map(|(p, size, turn)| roof_patch(cfg, &roof, p, size, turn)).to_vec();
    lid.push(roof.build(cfg, rng));
    let base = union(&[ground(cfg), house(cfg, rng), rooms(cfg), corn(cfg, rng), scarecrow(cfg, rng), cart(cfg), pen(cfg, rng), litter(cfg, rng)]);
    filled(vec![("base", base), ("roof", union(&lid))])
}

/// Trodden earth with the ridges of the field.
fn ground(cfg: &Cfg) -> Manifold {
    earth(cfg, HX, HY, 1610, |x, y, z| {
        let [x0, x1, y0, y1] = FIELD;
        let inside = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
        let ridge = 0.5 + 0.5 * (2.0 * PI * (y - ROW[0]) / ROW[1]).cos();
        z + (1.1 * ridge - 0.2) * (inside / 1.6).clamp(0.0, 1.0)
    })
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = [doorway(5.0, ZF, 11.0, 30.0), window(-6.8, 14.0, 5.4, 12.0)];
    let left = window(-3.0, 14.0, 5.4, 12.0);
    let right = window(-6.0, 14.0, 5.4, 12.0);
    let ops = [("front", front.to_vec()), ("left", vec![left]), ("right", vec![right]), ("back", vec![window(-6.0, 15.0, 5.0, 11.0)])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.4, z - 2.8], [u + 1.2, z - 3.4], [u + 2.8, z - 0.2], [u + 1.0, z + 3.0], [u - 2.2, z + 1.8]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.4, z - 3.2], [u - 0.6, z - 6.0], [u + 0.8, z - 10.0]]);
    let wear = [
        ("front", vec![crack(-2.4, 33.0)]),
        ("left", vec![lath(7.0, 24.0), crack(-9.0, 33.0)]),
        ("right", vec![lath(5.0, 19.0), crack(1.0, 33.0)]),
        ("back", vec![lath(5.4, 26.0)]),
    ];
    // a stone foot with a sloped cap, half-timber above
    let skin = |face: &str, l: f64, rng: &mut Rng| {
        let parity = if matches!(face, "front" | "back") { 0 } else { 1 };
        let cap = prism(&[[0.3, ZS - 1.2], [-0.6, ZS - 0.4], [-0.8, ZS + 0.5], [0.3, ZS + 1.6]], -l / 2.0 - 0.6, l / 2.0 + 0.6);
        union(&[stone(cfg, l, 1.5, ZS, rng, parity), cap, warped_timber(cfg, l, ZS + 0.4, ZH, rng)])
    };
    let shell = storey(cfg, R, [1.2, ZH, ZF], &ops, &wear, "timber", &skin, rng);
    let (w, d) = (R[1] - R[0], R[3] - R[2]);
    let boards = floorboards(w, d, ZF, T, cfg.pick(2.8, 3.6)).translate((R[0] + R[1]) / 2.0, (R[2] + R[3]) / 2.0, 0.0);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R[0], R[1], R[2], R[3]);
    let ivy = [[-8.4, 2.0], [-10.0, 9.0], [-8.2, 16.0], [-10.2, 23.0], [-9.0, 29.0]];
    let xd = (R[0] + R[1]) / 2.0 + 5.0;
    union(&[
        diff(&shell, &[boards]),
        bx(xd - 6.6, xd + 6.6, R[2] - 3.4, R[2] + 0.2, 1.0, ZG + 0.5),
        on(boarded(cfg, &front[1], 3, rng), "front"),
        on(shutter(cfg, &left, 1.0, 12.0), "left"),
        on(shutter(cfg, &right, -1.0, 0.0), "right"),
        on(shutter(cfg, &right, 1.0, -9.0), "right"),
        on(dead_ivy(cfg, &ivy, rng), "back"),
    ])
}

/// One room: cold hearth under the chimney, bed, table laid for one, an upset stool.
fn rooms(cfg: &Cfg) -> Manifold {
    let (yw, xh) = (R[3] - T, -17.4);
    let (xt, yt, h) = (-15.6, 9.0, 6.6);
    let breast = bx(xh - 3.2, xh + 3.2, yw - 2.0, yw + 0.2, ZF + 9.5, ZH - 3.6);
    let g = cfg.pick(0.2, 0.3);
    let joints = [13.4, 16.6, 19.8, 23.0, 26.2].map(|z| bx(xh - 4.0, xh + 4.0, yw - 3.0, yw - 1.7, z - g, z + g));
    let lying = stool(cfg, 0.0, 0.0, 0.0, 4.4).rotate(90.0, 0.0, 35.0).translate(-22.4, 6.6, ZF + 1.1);
    union(&[
        hearth(cfg, xh, yw, ZF, 1.0),
        diff(&breast, &joints),
        bed(-33.7, -27.4, 9.4, yw + 0.1, ZF),
        table(cfg, xt, yt, ZF, 6.4, 8.6, h),
        // bowl and candle, tied to the wall by spiders
        &sphere(1.5, 24).translate(xt - 0.6, yt - 1.6, ZF + h + 0.9) - &union(&[sphere(1.0, 20).translate(xt - 0.6, yt - 1.6, ZF + h + 1.5), bx(-40.0, 0.0, 0.0, 20.0, ZF + h + 1.2, ZF + h + 4.0)]),
        chain(&[v(xt + 0.8, yt + 2.2, ZF + h - 0.3), v(xt + 0.8, yt + 2.2, ZF + h + 3.0)], &[cfg.pick(0.7, 0.8)], 14),
        cobweb(cfg, v(xt + 0.8, yt + 2.2, ZF + h + 2.8), &[4.0, 0.6, -3.0].map(|d| v(R[1] - T + 0.2, yt + 2.2 + d, ZF + h + 4.4 - 0.3 * d))),
        lying,
        bx(-33.9, -30.6, -1.8, 3.4, ZF - 0.3, ZF + 4.6),
    ])
}

/// Withered stalks on the ridges, most of them bent or broken, and pumpkins that nobody has gathered.
fn corn(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (r, thin) = (cfg.pick(0.55, 0.7), cfg.pick(0.42, 0.55));
    let pumpkins = [[3.6, -15.8, 2.0], [27.4, -21.0, 1.7], [31.6, -5.4, 2.2], [8.0, -0.2, 1.6]];
    let mut out: Vec<Manifold> = pumpkins.iter().map(|&[x, y, s]| pumpkin(cfg, s).rotate(12.0, -9.0, 40.0 * s).translate(x, y, ZG + 0.8)).collect();
    for k in 0..5 {
        let y = ROW[0] + ROW[1] * k as f64;
        for i in 0..9 {
            let x = 0.4 + 4.2 * i as f64 + rng.uniform(-0.6, 0.6);
            let (h, a, bend, missing) = (rng.uniform(6.0, 11.0), rng.uniform(0.0, 2.0 * PI), rng.uniform(0.6, 2.2), rng.unit() < 0.16);
            let taken = pumpkins.iter().any(|p| (x - p[0]).hypot(y - p[1]) < p[2] + 1.6);
            if missing || taken || (x - CROW[0]).hypot(y - CROW[1]) < 4.4 {
                continue;
            }
            let dir = v(a.cos(), 0.6 * a.sin(), 0.0);
            let foot = v(x, y, ZG);
            let (mid, top) = (foot + UP * (0.6 * h) + dir * 0.5, foot + UP * h + dir * bend);
            out.push(chain(&[foot, mid, top], &[r, r, thin], 10));
            // leaves droop to both sides
            for (s, f) in [(1.0, 0.45), (-1.0, 0.66)] {
                let p = foot.lerp(mid, f / 0.6);
                let q = v(-dir[1], dir[0], 0.0).unit() * s;
                out.push(chain(&[p, p + q * 1.3 + UP * 0.9, p + q * 2.4 - UP * 0.8], &[thin, thin * 1.25, thin], 8));
            }
        }
    }
    union(&out)
}

/// Pumpkin of radius r on the ground, fallen in on one side.
fn pumpkin(cfg: &Cfg, r: f64) -> Manifold {
    let lobes: Vec<Manifold> = (0..7)
        .map(|k| sphere(1.0, 20).scale(0.62 * r, 0.42 * r, 0.8 * r).translate(0.48 * r, 0.0, 0.62 * r).rotate(0.0, 0.0, 360.0 * k as f64 / 7.0))
        .collect();
    let core = sphere(1.0, 20).scale(0.7 * r, 0.7 * r, 0.7 * r).translate(0.0, 0.0, 0.6 * r);
    let stem = rod(v(0.0, 0.0, r), v(0.3, 0.2, 1.4 * r + 0.8), cfg.pick(0.45, 0.6), 10);
    let hole = sphere(0.5 * r, 16).translate(-0.75 * r, -0.75 * r, 1.0 * r);
    union(&[diff(&union(&[union(&lobes), core]), &[hole]), stem])
}

/// Scarecrow 30 mm high on its post, a crow on its arm.
fn scarecrow(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let fold = {
        let n = Noise3::new(1.3, 1612);
        move |p: V3| 0.24 * (1.0 - 3.0 * n.at(v(p[0] * 1.4, p[1] * 1.4, p[2] * 0.45)).abs()).max(0.0) - 0.05
    };
    let cloth = |c: Cone| Displace(c, fold.clone(), 0.25);
    let thin = cfg.pick(0.38, 0.52);
    let mut ops: Vec<Op> = vec![
        add(Cone(v(0.0, 0.0, -1.0), v(0.3, 0.0, 22.0), 0.95, 0.8), 0.1),
        add(Cone(v(-7.6, 0.0, 17.2), v(7.8, 0.0, 19.0), 0.7, 0.7), 0.1),
        add(Displace(Cuboid(v(0.2, 0.0, 15.2), v(2.3, 1.5, 3.4), 1.0, M3::ID), fold.clone(), 0.25), 0.3),
        add(cloth(Cone(v(0.1, 0.0, 14.0), v(0.0, 0.0, 10.4), 1.7, 2.1)), 0.6),
    ];
    // hem in rags
    for k in 0..8 {
        let a = 2.0 * PI * k as f64 / 8.0;
        let p = v(1.7 * a.cos(), 1.45 * a.sin(), 10.6);
        ops.push(add(Cone(p, p + v(0.35 * a.cos(), 0.35 * a.sin(), -rng.uniform(1.8, 3.6)), 0.85, thin), 0.25));
    }
    // sleeves over the bar, rags under them, straw at the cuffs
    for s in [-1.0, 1.0] {
        let bar = |x: f64| v(s * x, 0.0, 18.1 + 0.117 * s * x);
        ops.push(add(cloth(Cone(bar(1.4), bar(5.8), 1.25, 1.45)), 0.4));
        for x in [3.2, 4.4, 5.6] {
            let p = bar(x) - UP * 0.7;
            ops.push(add(Cone(p, p + v(0.2 * s, 0.0, -rng.uniform(1.4, 2.8)), 0.75, thin), 0.25));
        }
        for k in 0..cfg.choose(6, 4) {
            let a = 2.0 * PI * k as f64 / cfg.choose(6.0, 4.0) + 0.4;
            let q = v(0.0, a.cos(), a.sin());
            ops.push(add(Cone(bar(5.4) + q * 0.5, bar(8.2) + q * 1.25, thin, thin), 0.05));
        }
    }
    // a sack for a head, tied at the neck, that looks a little to its right
    let (c, m) = (v(0.3, -0.3, 21.8), rot(8.0, 7.0, -14.0));
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    ops.push(add(Displace(Ellipsoid(c, v(1.95, 1.85, 2.3), m), fold.clone(), 0.25), 0.3));
    ops.push(add(Ring(v(0.25, 0.0, 19.6), UP, 1.15, cfg.pick(0.4, 0.55)), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(p(s * 0.75, -1.75, 0.5), v(0.5, 0.7, 0.34), m * rot(0.0, -s * 26.0, 0.0)), 0.05));
    }
    let grin: Vec<V3> = [(-1.2, -0.55), (-0.7, -1.0), (-0.35, -0.8), (0.0, -1.15), (0.35, -0.8), (0.7, -1.0), (1.2, -0.55)]
        .map(|(x, z): (f64, f64)| p(x, -1.85 * (1.0 - (x / 1.95).powi(2) - (z / 2.3).powi(2)).sqrt(), z))
        .to_vec();
    ops.push(sub(Tube::new(&grin, &[cfg.pick(0.2, 0.28); 7], true), 0.03));
    // hat with a bent point
    ops.push(add(Displace(Ellipsoid(p(0.0, 0.2, 1.5), v(3.3, 3.1, 0.55), m), fold, 0.25), 0.15));
    ops.push(add(Cone(p(0.0, 0.2, 1.5), p(0.3, 0.6, 4.4), 1.8, 1.05), 0.3));
    ops.push(add(Cone(p(0.3, 0.6, 4.4), p(2.0, 1.0, 5.8), 1.05, cfg.pick(0.4, 0.5)), 0.2));
    ops.push(add(Ring(p(0.0, 0.25, 2.1), m * UP, 1.6, cfg.pick(0.35, 0.5)), 0.08));
    let doll = solid(field(cfg, &ops, 0.22, 1.0));
    union(&[doll, crow(cfg, 4.6, 0.0, 19.8, 200.0)]).translate(CROW[0], CROW[1], ZG)
}

/// Two-wheeled cart on one wheel and the end of its axle; the other wheel lies beside it.
fn cart(cfg: &Cfg) -> Manifold {
    let (y, r, zb) = (0.6, 4.2, 5.6);
    let mut parts = cart_bed(cfg, 12.0, 8.4, zb, 2.8);
    // boards that close its sides
    let p = cfg.pick(0.6, 1.0);
    parts.extend([-4.2, 4.2 - p].map(|x| bx(x, x + p, -6.0, 6.0, zb, zb + 1.5)));
    parts.push(cyl_x(y, r + 0.8, 0.8, -5.7, 6.0, 16));
    parts.push(bx(-3.0, 3.0, y - 1.2, y + 1.2, r + 0.4, zb + 0.3));
    parts.push(wheel(cfg, 5.3, y, 0.8, r, 8));
    // one shaft reaches the ground, the other is broken off
    let q = cfg.pick(0.7, 0.8);
    parts.push(rod(v(-2.8, -4.0, zb + 0.2), v(-2.4, -12.6, 3.0), q, 12));
    parts.push(rod(v(2.8, -4.0, zb + 0.2), v(2.7, -8.6, 4.6), q, 12));
    parts.push(bx(-3.2, 3.2, -6.9, -5.9, zb - 0.2, zb + 0.9));
    // it leans to the side of the lost wheel; the shafts point to +X
    let leaning = union(&parts).rotate(0.0, -17.5, 0.0).rotate(0.0, 0.0, 90.0).translate(-28.0, -16.6, ZG - 0.5 - 2.32);
    let gone = bx(-9.0, 9.0, 2.2, 9.0, -3.0, 3.0).rotate(0.0, 0.0, 30.0);
    let lost = wheel(cfg, 0.0, 0.0, -r, r, 8).rotate(0.0, 90.0, 0.0);
    let lost = diff(&lost, &[gone]).rotate(4.0, 3.0, 0.0).translate(-10.0, -18.4, ZG + 0.2);
    union(&[leaning, lost])
}

/// Pen behind the field: an open gate at the left of its front, a broken rail at the right, a dry trough and a skull.
fn pen(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = PEN;
    let h = 7.6;
    let gate = 9.0;
    let along_y = |m: Manifold, x: f64| m.rotate(0.0, 0.0, 90.0).translate(x, y0, 0.0);
    let mut parts = vec![
        rail_fence(cfg, x1 - x0, h, false, rng).translate(x0, y1, 0.0),
        along_y(rail_fence(cfg, y1 - y0, h, false, rng), x0),
        along_y(rail_fence(cfg, y1 - y0, h, false, rng), x1),
        // the front in two parts beside the gate: the broken rail lies toward the field
        rail_fence(cfg, 14.0, h, true, rng).translate(x0 + gate, y0, 0.0),
        rail_fence(cfg, x1 - x0 - gate - 14.0, h, false, rng).translate(x0 + gate + 14.0, y0, 0.0),
    ];
    // the leaf of the gate has swung inward and sagged to the ground
    let b = cfg.pick(0.5, 0.65);
    let leaf: Vec<Manifold> = [
        bx(0.0, 7.6, -b, b, 0.6, 2.0),
        bx(0.0, 7.6, -b, b, 4.6, 6.0),
        bx(0.0, 1.4, -b, b, 0.0, 6.8),
        bx(6.2, 7.6, -b, b, 0.0, 6.6),
        hull(&[bx(0.2, 1.4, -b, b, 0.8, 2.0), bx(6.2, 7.4, -b, b, 4.6, 5.8)]),
    ]
    .to_vec();
    parts.push(union(&leaf).rotate(0.0, 3.0, 62.0).translate(x0 + 0.3, y0 + 0.3, ZG + 0.2));
    // trough hewn from a log
    let trough = hull(&[bx(-5.0, 5.0, -1.5, 1.5, -0.4, 0.2), bx(-5.4, 5.4, -2.0, 2.0, 2.8, 3.2)]);
    let w = cfg.pick(0.8, 1.1);
    let hollow = hull(&[bx(w - 4.6, 4.6 - w, w - 1.3, 1.3 - w, 0.9, 1.0), bx(w - 5.4, 5.4 - w, w - 2.0, 2.0 - w, 3.4, 4.0)]);
    parts.push(diff(&trough, &[hollow]).rotate(0.0, 0.0, 5.0).translate(27.0, 20.0, ZG));
    parts.push(beast_skull(cfg, 1.7).rotate(8.0, 0.0, 24.0).translate(18.4, 15.0, ZG - 0.3));
    let bone = |x: f64, y: f64, a: f64, l: f64| {
        let q = cfg.pick(0.45, 0.6);
        let ends = linspace(-l / 2.0, l / 2.0, 2).map(|e| sphere(q + 0.3, 12).translate(e, 0.0, 0.0));
        let shaft = cyl_x(0.0, 0.0, q, -l / 2.0, l / 2.0, 10);
        union(&ends.chain([shaft]).collect::<Vec<_>>()).rotate(0.0, 0.0, a).translate(x, y, ZG + 0.3)
    };
    parts.extend([bone(23.4, 13.0, 30.0, 4.4), bone(12.6, 19.0, -50.0, 5.0), bone(21.0, 18.6, 100.0, 3.6)]);
    union(&parts)
}

/// Barrel at the wall, firewood that will not be burned, leaves.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![barrel(cfg, -6.2, 1.8, ZG - 0.3, 2.5, 7.0, true)];
    for (k, y) in [11.0, 13.3, 15.6].into_iter().enumerate() {
        parts.push(cyl_x(0.0, 0.0, 1.2, -3.2, 3.2, 14).rotate(0.0, 0.0, 4.0 * k as f64).translate(-5.6, y, ZG + 0.7));
    }
    parts.push(cyl_x(0.0, 0.0, 1.2, -3.0, 3.0, 14).rotate(0.0, 0.0, -5.0).translate(-5.4, 12.2, ZG + 2.5));
    parts.push(leaves(cfg, 16, [HX, HY, ZG], rng, |x, y| {
        let [x0, _, y0, _] = PEN;
        let yard = x < FIELD[0] - 2.0 && y < R[2] - 5.0 && !((-35.0..-13.0).contains(&x) && (-24.0..-10.0).contains(&y));
        yard || x > x0 + 2.0 && y > y0 + 2.0
    }));
    union(&parts)
}
