//! Wayfinder Beacon (#1503), 1x1, one piece: a tall crystal held by a stone claw on a plinth ringed with direction
//! marks, three star lanterns on brackets round it, mist curling round its foot.
use crate::geom::{linspace, v, V3};
use crate::kits::underdark::Area;
use crate::kits::eth::*;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// Half size of a 1-square plate, less a hair.
const L: f64 = 12.6;
// two steps and the top of the plinth
const Z1: f64 = PH + 1.7;
const Z2: f64 = PH + 3.4;
const Z3: f64 = PH + 9.6;
/// Drum of the plinth.
const RP: f64 = 6.9;
/// Collar that carries the lanterns.
const ZC: f64 = PH + 24.0;

/// Pointer lying on a level face, from radius r0 out to its tip at r1.
fn arrow(cfg: &Cfg, r0: f64, r1: f64, w: f64, z0: f64, z1: f64) -> Manifold {
    let (b, s, h, t) = (r1 - w * 1.25, w * 0.32, w * 0.95, cfg.pick(0.28, 0.5));
    extrude(&shape(&[[-s, -r0], [-s, -b], [-h, -b], [-t, -r1], [t, -r1], [h, -b], [s, -b], [s, -r0]]), z0, z1)
}

/// Eight-sided frustum with the apothems r0 and r1 and a face at the front.
fn oct(r0: f64, r1: f64, z0: f64, z1: f64) -> Manifold {
    let c = 22.5f64.to_radians().cos();
    cyl(z0, z1 - z0, r0 / c, r1 / c, 8).rotate(0.0, 0.0, 22.5)
}

/// Two octagonal steps in separate slabs and a drum of eight marked faces under a molded coping with eight pointers.
fn plinth(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let e = cfg.pick(0.2, -0.02); // open joints are too fine for FDM
    let flat = |r, z0, z1| oct(r, r, z0, z1);
    let mut out = vec![flat(10.9, PH - 1.0, Z1 - 0.45), flat(8.9, PH - 1.0, Z2 - 0.45), flat(RP - 0.45, PH - 1.0, Z3)];
    let t = 22.5f64.to_radians().tan();
    for (r0, r1, z0, z1) in [(8.0, 11.2, PH - 0.8, Z1), (6.0, 9.2, Z1 - 0.8, Z2)] {
        for i in 0..8 {
            // one slab to each face, its upper edge eased
            let top = z1 + rng.uniform(-0.1, 0.1);
            let mut p = Vec::new();
            for s in [-1.0, 1.0] {
                for z in [z0, top - 0.3] {
                    p.extend([v(s * (r1 * t - e), -r1, z), v(s * (r0 * t - e), -r0, z)]);
                }
                p.extend([v(s * (r1 * t - e - 0.2), -r1 + 0.3, top), v(s * (r0 * t - e), -r0, top)]);
            }
            out.push(turn(&hull(&p), 45.0 * i as f64));
        }
    }
    // molded foot and coping, 45 degrees below
    out.extend([
        flat(RP + 0.7, Z2 - 0.5, Z2 + 0.5),
        oct(RP + 0.7, RP, Z2 + 0.49, Z2 + 1.2),
        oct(RP - 0.1, RP + 1.2, Z3 - 2.2, Z3 - 0.9),
        flat(RP + 1.2, Z3 - 0.91, Z3 - 0.2),
        oct(RP + 1.2, RP + 0.9, Z3 - 0.21, Z3 + 0.1),
    ]);
    // direction marks: a different one on each neighbor; on FDM bold signs in place of the fine ones, star and ring in turn
    let disc = cyl(-1.2, 1.35, 2.05, 2.05, cfg.seg(36)).rotate(90.0, 0.0, 0.0);
    for i in 0..8 {
        let quarter = i % 2 == 0;
        let sign = match (cfg.fdm, quarter) {
            (false, _) => mark(cfg, i, 1.3, -0.6, 0.6),
            (true, true) => upright(&star(cfg, 1.75, 4, 0.5), -0.75, 0.6),
            (true, false) => upright(&(&CrossSection::circle(1.75, 32) - &CrossSection::circle(0.65, 24)), -0.75, 0.6),
        };
        let a = 45.0 * i as f64;
        out.push(turn(&(&disc + &sign).translate(0.0, -RP + 0.25, (Z2 + Z3 - 0.9) / 2.0), a));
        let (r, w) = if quarter { (0.85, cfg.pick(1.25, 1.7)) } else { (0.4, cfg.pick(0.95, 1.4)) };
        out.push(turn(&arrow(cfg, 4.4, RP + r, w, Z3 - 0.3, Z3 + 0.6), a));
    }
    out
}

/// The beacon itself: a long six-sided crystal, widest at two thirds of its height, cut to a slanting point, with lesser
/// crystals grown from its foot and slim blades grown against it.
fn great_crystal(cfg: &Cfg) -> Vec<Manifold> {
    let mut p = vec![v(-0.8, 0.4, PH + 55.2), v(-0.35, 0.4, PH + 55.2)];
    for (z, r, dx, dy, slope) in [(Z3 - 1.0, 2.7, 0.0, 0.0, 0.0), (PH + 41.0, 4.1, 0.3, 0.0, 1.6), (PH + 53.0, 1.3, -0.5, 0.3, 0.8)] {
        p.extend((0..6).map(|i| {
            let (s, c) = (60.0 * i as f64).to_radians().sin_cos();
            v(dx + r * c, dy + r * s, z + slope * c)
        }));
    }
    let mut out = vec![hull(&p)];
    let f = cfg.pick(1.0, 1.15);
    // distance, direction, root, radius, height, tilt, twist
    for (r, a, z, q, h, tilt, twist) in [
        (2.3, 60.0, Z3 - 0.5, 1.35, 21.0, 7.0, 20.0),
        (2.4, 180.0, Z3 - 0.5, 1.2, 15.5, 9.0, 20.0),
        (2.3, 300.0, Z3 - 0.5, 1.45, 24.0, 6.0, 20.0),
        (2.9, 25.0, Z3 - 0.5, 0.95, 10.0, 15.0, 20.0),
        (2.9, 145.0, Z3 - 0.5, 1.0, 11.0, 14.0, 20.0),
        (2.9, 215.0, Z3 - 0.5, 0.9, 8.6, 16.0, 20.0),
        (2.9, 335.0, Z3 - 0.5, 0.95, 9.4, 15.0, 20.0),
        (2.6, 30.0, PH + 27.0, 1.15, 15.0, 5.0, 10.0),
        (2.6, 150.0, PH + 30.0, 1.0, 12.0, 5.0, 10.0),
        (2.6, 270.0, PH + 25.0, 1.1, 17.0, 5.0, 10.0),
    ] {
        let (x, y) = polar(0.0, 0.0, r, a);
        out.push(crystal(cfg, v(x, y, z), q * f, h, tilt, a, twist));
    }
    out
}

/// Radius of a talon at the fraction t of its length: thick at the root and at the knuckle, thin at the tip.
fn talon_radius(cfg: &Cfg, t: f64) -> f64 {
    let k = [(0.0, 2.1), (0.2, 1.65), (0.55, 1.35), (0.62, 1.75), (0.7, 1.3), (1.0, cfg.pick(0.42, 0.6))];
    let i = k.iter().rposition(|p| p.0 <= t).unwrap_or(0).min(k.len() - 2);
    k[i].1 + (k[i + 1].1 - k[i].1) * (t - k[i].0) / (k[i + 1].0 - k[i].0)
}

/// Three stone talons rise from the plinth between the lanterns, bow outward, and close on the crystal above the collar;
/// each has a knuckle, a ridge and a scaled root.
fn claw(cfg: &Cfg) -> Vec<Manifold> {
    let axis = [(-5.0, Z3 - 1.0), (-6.6, Z3 + 4.0), (-7.0, Z3 + 9.5), (-5.9, ZC + 2.5), (-5.5, ZC + 7.5), (-4.0, ZC + 12.0), (-3.0, ZC + 13.6)];
    let p = smooth(&axis.map(|(y, z)| v(0.0, y, z)), 5);
    let r: Vec<f64> = linspace(0.0, 1.0, p.len()).map(|t| talon_radius(cfg, t)).collect();
    let mut t = Vec::new();
    for i in 0..p.len() - 1 {
        let d = p[i + 1] - p[i];
        let pitch = d[2].atan2(-d[1]).to_degrees(); // 90 = straight up
        let disc = |c: V3, q: f64| cyl(-0.05, 0.1, q, q, 10).scale(0.8, 1.0, 1.0).rotate(90.0, 0.0, 0.0).rotate(-pitch, 0.0, 0.0).translate(c[0], c[1], c[2]);
        t.push(Manifold::batch_hull(&[disc(p[i], r[i]), disc(p[i + 1], r[i + 1])]));
    }
    // overlapping scales down the outer side, blunt and well backed
    for i in (1..9).step_by(if cfg.fdm { 4 } else { 2 }) {
        let (w, y, z) = (r[i] * 0.8, p[i][1] - r[i] + cfg.pick(0.0, 0.2), p[i][2]);
        let mut q = vec![v(0.0, y + 0.1, z - 1.7), v(0.0, y + r[i], z + 2.2), v(0.0, y + r[i], z - 1.7)];
        for (x, o, dz) in [(1.0, 0.75, 1.3), (0.45, -0.5, 1.2), (0.45, -0.5, 0.6), (0.9, 0.6, -1.7)] {
            q.extend([v(-x * w, y + o, z + dz), v(x * w, y + o, z + dz)]);
        }
        t.push(hull(&q));
    }
    // spread root on the coping
    for s in [-2.7, 2.7] {
        let (b, k) = (Z3 - 0.3, s * 2.4 / 2.7);
        t.push(hull(&[v(0.0, -4.0, b), v(0.0, -6.9, b), v(s, -4.5, b), v(s, -5.7, b), v(0.0, -5.0, Z3 + 3.4), v(0.0, -6.4, Z3 + 3.0), v(k, -4.6, Z3 + 0.8), v(k, -5.6, Z3 + 0.8)]));
    }
    let talon = union(t);
    [0.0, 120.0, 240.0].map(|a| turn(&talon, a)).into()
}

/// Six-sided star lantern on a scrolled bracket that springs from the collar.
fn lantern(cfg: &Cfg) -> Manifold {
    let w = cfg.pick(0.62, 0.72);
    let (y0, y, z) = (-5.0, -9.6, ZC + 0.6);
    let (b, o) = (1.75, cfg.pick(0.3, 0.12));
    let end = v(0.0, y, z + 0.5);
    let body = [[0.0, -8.0], [0.5, -8.0], [b + o, -6.4], [b + o, -5.6], [b, -5.3], [b, -3.45], [b + o, -3.1], [b + o, -2.2], [0.62, -0.7], [0.62, 0.3], [0.0, 0.3]];
    let mut out = vec![
        wisp(cfg, &[v(0.0, y0, z - 2.6), v(0.0, y0 - 1.8, z - 1.2), v(0.0, y0 - 3.4, z + 0.3), end], w * 1.2, w, 12),
        wisp(cfg, &[v(0.0, y0, z + 0.2), v(0.0, y0 - 2.4, z + 0.9), end], w * 1.2, w, 12),
        ball(cfg, end, 0.95, 16),
        lathe(cfg, &body, 6).translate(0.0, y, z),
    ];
    // a star on every pane (every other one on FDM)
    let s = upright(&star(cfg, cfg.pick(1.05, 1.25), 4, 0.6), -b * 0.866 - cfg.pick(0.32, 0.4), 0.0);
    for i in (0..6).step_by(if cfg.fdm { 2 } else { 1 }) {
        out.push(turn(&s, 60.0 * i as f64 + 30.0).translate(0.0, y, z - 4.4));
    }
    union(out)
}

/// Ring round the crystal that ties the talons together and carries the lantern brackets.
fn collar(cfg: &Cfg) -> Vec<Manifold> {
    let prof = [[2.0, -4.4], [3.2, -4.4], [5.6, -2.0], [5.6, -1.4], [5.2, -1.0], [5.2, 0.2], [5.6, 0.6], [5.6, 1.2], [4.7, 2.1], [2.0, 2.1]];
    let mut out = vec![lathe(cfg, &prof, cfg.seg(72)).translate(0.0, 0.0, ZC)];
    let r = cfg.pick(0.6, 0.75);
    let stud = cyl(-0.6, 1.1, r, r, 16).rotate(90.0, 0.0, 0.0).translate(0.0, -5.2, ZC - 0.4);
    out.extend((0..6).map(|i| turn(&stud, 60.0 * i as f64 + 30.0)));
    let arm = &lantern(cfg) + &cuboid([-1.2, 1.2], [-6.2, -4.0], [ZC - 2.0, ZC + 1.9]);
    for a in [60.0, 180.0, 300.0] {
        let (x, y) = polar(0.0, 0.0, 4.9, a);
        out.extend([turn(&arm, a), crystal(cfg, v(x, y, ZC + 1.6), 1.0, 5.0, 0.0, a, 30.0)]);
    }
    out
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1503;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, r, h) in [(-10.4, -10.0, 2.9, 3.4), (10.2, -10.4, 2.6, 2.6), (-10.2, 10.4, 3.0, 4.2), (10.4, 10.0, 2.8, 3.2)] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    let mut parts = vec![mist_plate(cfg, 1, 1, SEED, &[Area::Disc([0.0, 0.0, 10.6])], &[], ops, 0.3)?];
    parts.extend(plinth(cfg, &mut rng));
    parts.extend(great_crystal(cfg));
    parts.extend(claw(cfg));
    parts.extend(collar(cfg));
    parts.extend([
        curl(cfg, v(-9.4, -10.2, PH + 1.0), 6.6, 20.0, 0.95),
        curl(cfg, v(9.8, -9.2, PH + 0.6), cfg.pick(5.0, 5.6), 110.0, cfg.pick(1.0, 1.15)),
        curl(cfg, v(-9.6, 9.2, PH + 1.2), 7.4, 250.0, 1.0),
    ]);
    // the corner of the steps behind on the right breaks up and drifts off round the plinth
    let path = [v(8.4, 8.4, PH + 1.6), v(9.6, 9.2, 8.0), v(9.0, 9.8, 13.5), v(6.6, 10.4, 18.0)];
    let ribbon = Drift { n: 3, size: [cfg.pick(3.4, 3.8), cfg.pick(2.1, 2.9)], r: cfg.pick(0.85, 1.05), end: 3.6, ang: 170.0 };
    parts.push(drift(cfg, &path, &mut rng, ribbon));
    parts.push(shard(v(10.4, 6.6, PH + 1.6), cfg.pick(2.8, 3.4), &mut rng));
    parts.push(shard(v(6.4, 10.4, PH + 1.6), cfg.pick(3.0, 3.4), &mut rng));
    let all = &union(parts) ^ &cuboid([-L, L], [-L, L], [0.0, 90.0]);
    Ok(Built { pieces: vec![("beacon", all)], info: Vec::new() })
}
