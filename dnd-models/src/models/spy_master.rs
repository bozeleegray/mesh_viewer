//! Spy Master (#1080), Medium, 25 mm base: every pigeon in the city reports to someone. High over the street, a boot on the chimney, the
//! spy master takes the evening's message from the last one home. The rapier drips on the tiles, a smoke bomb is already burning.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::{at, curve, face, grip, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::temple_folk::smoke;
use crate::kits::toughs::{belt, crossbow};
use crate::kits::troupe::{boot, coat, dressed};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Middle of the chimney and the height of its top.
const CHIMNEY: (f64, f64, f64) = (3.4, -4.6, 5.8);
const FEET: [V3; 2] = [at(-2.6, 1.8, 1.5), at(3.0, -3.6, CHIMNEY.2 + 1.1)];
const HILT: V3 = at(-6.2, -1.8, 15.2);
const PERCH: V3 = at(7.0, -5.0, 23.2);
/// Point of the rapier, on the tiles.
const POINT: V3 = at(-7.6, -7.4, 0.9);
const BOMB: V3 = at(-5.4, 7.0, 1.6);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.4, 14.5),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-2.0, 0.0, 4.0),
        head_rot: v(2.0, 0.0, 26.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HILT, PERCH),
        elbow_pole: Sides(v(-1.0, 0.6, -0.2), v(0.8, 0.2, -1.0)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Rows of round roof tiles that overlap toward the front, and the chimney.
fn roof(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, |x, y| {
        let row = (y / 3.4).floor();
        let u = (x / 2.6 + 0.5 * row.rem_euclid(2.0)).rem_euclid(1.0) - 0.5;
        // the lower edge of a tile is round and stands highest
        let t = (y / 3.4 + 0.9 * u * u).rem_euclid(1.0);
        let gap = ((0.5 - u.abs()) * 2.6 / 0.2).min(1.0);
        0.15 + (0.6 * (1.0 - t)) * (t / 0.08).min(1.0) * (0.5 + 0.5 * gap)
    })];
    let (x, y, h) = CHIMNEY;
    let l = Local(at(x, y, 0.0), rot(0.0, 0.0, 8.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.5 * h - 0.4], [2.7, 2.7, 0.5 * h], 0.15), 0.1));
    let r = cfg.pick(0.16, 0.24);
    for (i, z) in [0.9, 1.9, 2.9, 3.9].into_iter().enumerate() {
        let e = 2.72;
        for (a, b) in [([-e, -e], [e, -e]), ([e, -e], [e, e]), ([e, e], [-e, e]), ([-e, e], [-e, -e])] {
            o.push(sub(l.cone([a[0], a[1], z], [b[0], b[1], z], r, r), 0.04));
        }
        for k in [-1.8, 0.0, 1.8] {
            let q = k + 0.9 * (i % 2) as f64;
            for s in [-1.0, 1.0] {
                o.push(sub(l.cone([q, s * e, z], [q, s * e, z + 1.0], r, r), 0.04));
                o.push(sub(l.cone([s * e, q, z], [s * e, q, z + 1.0], r, r), 0.04));
            }
        }
    }
    o.push(add(l.cuboid([0.0, 0.0, h - 0.55], [3.15, 3.15, 0.55], 0.15), 0.06));
    o
}

/// Long coat, open in front, belt with letters in it, high boots, gloves.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, edge) = coat(cfg, j, H + 5.0, 0.0, [5.2, 4.9], [24.0, 62.0]);
    o.extend(dressed(j, 1.0, 1.12, 1.02));
    o.extend(edge);
    for s in [-1.0, 1.0] {
        o.extend(boot(cfg, j, s, 0.72));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.62), w, 1.12, 0.85), 0.08)); // gauntlet
        o.push(add(Ring(e.lerp(w, 0.62), (w - e).unit(), 1.05, cfg.pick(0.3, 0.42)), 0.06));
    }
    o.extend(belt(cfg, j, 1.7, [3.1, 2.4]));
    let l = Local(j.pelvis, j.rp, 1.0);
    // two rolled letters behind the belt, with their seals
    for (x, a) in [(1.7, 14.0), (2.5, -12.0)] {
        let m = rot(0.0, a, 0.0);
        let c = v(x, -2.25 + 0.25 * (x - 1.7), 2.4);
        o.push(add(sculpt::disc(l.c + l.r * (c - m * v(0.0, 0.0, 1.9)), l.c + l.r * (c + m * v(0.0, 0.0, 1.9)), 0.55, 0.55, 0.1), 0.05));
        o.push(add(Sphere(l.c + l.r * (c + m * v(0.0, -0.5, 1.0)), cfg.pick(0.34, 0.48)), 0.04));
    }
    // collar turned up round the jaw
    let c = Local(j.neck, j.rc, 1.0);
    for (r, z, t) in [(2.0, -0.5, 0.6), (2.15, 0.4, 0.52), (2.3, 1.2, 0.46)] {
        let q: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, k) = (35.0 + 290.0 * f64::from(i) / 24.0).to_radians().sin_cos(); [r * s, 0.25 - r * k, z] }).collect();
        o.push(add(c.tube(&q, &[t]), 0.25));
    }
    o
}

/// A calm face that nobody can describe afterwards, under a wide hat.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = face(cfg, &l, Mouth::Shut, (0.16, 0.06), (0.36, 0.3), 0.4);
    o.push(add(l.ell([0.0, 0.5, 0.5], [2.0, 2.0, 2.0]), 0.12));
    o.push(add(l.ell([0.0, 1.0, -0.9], [1.6, 1.25, 1.2]), 0.3));
    let m = Local(l.p(0.0, 0.25, 1.35), j.rh * rot(7.0, -6.0, 0.0), l.s);
    let t = cfg.pick(0.32, 0.5) / l.s;
    let rim = |a: f64, r: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [1.05 * r * s, -1.1 * r * c, 0.75 * (r / 4.0).powi(3) * s * s - 0.2 * c.max(0.0) * (r / 4.0).powi(3)]
    };
    // brim in rings, turned up at the sides
    for r in [1.9, 2.35, 2.8, 3.25, 3.7] {
        let q: Vec<[f64; 3]> = (0..=36).map(|i| rim(10.0 * f64::from(i), r)).collect();
        o.push(add(m.tube(&q, &[1.05 * t * l.s]), 0.25));
    }
    o.push(add(m.disc([0.0, 0.1, -0.2], [0.0, 0.2, 2.2], 2.1, 1.65, 0.4), 0.12));
    o.push(sub(m.cone([0.0, -1.2, 2.55], [0.0, 1.5, 2.55], 0.55, 0.4), 0.3)); // dented crown
    let band: Vec<[f64; 3]> = (0..=30).map(|i| { let (s, c) = (12.0 * f64::from(i)).to_radians().sin_cos(); [2.08 * s, 0.1 - 2.08 * c, 0.45] }).collect();
    o.push(add(m.tube(&band, &[cfg.pick(0.34, 0.46)]), 0.05));
    o
}

/// Rapier with rings and a knuckle bow, its point on a tile; what drips from it is not water.
fn rapier(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = (POINT - h).unit();
    let r = cfg.r_haft(0.42);
    let g = h + d * 1.6;
    let x = d.cross(v(0.0, 1.0, 0.2)).unit();
    let y = d.cross(x);
    let mut o = vec![
        add(Cone(h - d * 1.7, g, r, r), 0.05),
        add(Sphere(h - d * 2.1, 0.75), 0.06),
        add(Cone(g, POINT, 1.3 * r, r), 0.05),
        add(Cone(g - y * 2.3, g + y * 2.3, r, r), 0.06),
        add(Ring(g + d * 0.5, d, 1.15, cfg.pick(0.32, 0.45)), 0.08),
        add(Cone(g + d * 0.5 - x * 1.15, g + d * 0.5 + x * 1.15, r, r), 0.06),
        add(curve(&[g, h + d * 0.9 + (h - j.wrist[-1.0]).unit() * 1.9, h - d * 1.2 + (h - j.wrist[-1.0]).unit() * 1.6, h - d * 2.0], &[cfg.r_haft(0.36)]), 0.06),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(g + y * (2.3 * s), 0.62), 0.05));
    }
    for (t, k) in [(0.55, 0.62), (0.78, 0.7)] {
        o.push(add(Ellipsoid(g.lerp(POINT, t) - UP * 0.2, v(0.5, 0.5, 0.85) * k * 1.2, M3::ID), 0.1));
    }
    o.push(add(Ellipsoid(POINT - UP * 0.3, v(1.7, 1.3, 0.42), rot(0.0, 0.0, 25.0)), 0.12)); // puddle
    let back = (j.wrist[-1.0] - h).perp(d).unit();
    o.extend(grip(cfg, h, d, back, r, 0.95, 1.0));
    o
}

/// The pigeon on the fist, a letter tied to its leg.
fn pigeon(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let f = (h - j.elbow[1.0]).unit();
    let (mut o, det) = pose::fist(cfg, h, f.cross(UP).unit(), UP, 1.0);
    o.extend(det);
    let l = Local(h + UP * 0.75, rot(0.0, 0.0, -62.0), 0.92);
    o.push(add(l.ell_r([0.0, 0.3, 1.9], [1.35, 2.15, 1.4], rot(-24.0, 0.0, 0.0)), 0.1));
    o.push(add(l.cone([0.0, -1.0, 2.5], [0.0, -1.35, 4.0], 0.95, 0.68), 0.25));
    o.push(add(l.ell([0.0, -1.55, 4.45], [0.75, 0.85, 0.75]), 0.12));
    o.push(add(l.cone([0.0, -2.2, 4.4], [0.0, -2.95, 4.2], 0.34, cfg.pick(0.24, 0.42)), 0.06));
    o.push(add(l.ell_r([0.0, 2.9, 0.7], [0.85, 1.7, 0.42], rot(-24.0, 0.0, 0.0)), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([1.12 * s, 0.6, 1.95], [0.45, 1.95, 0.95], rot(-22.0, 0.0, 7.0 * s)), 0.06));
        o.push(add(l.cone([0.55 * s, -0.1, 0.9], [0.6 * s, -0.2, -0.1], 0.45, 0.42), 0.1));
        o.push(add(l.sphere([0.62 * s, -1.75, 4.6], cfg.pick(0.18, 0.28)), 0.02));
        if !cfg.fdm {
            for z in [1.75, 2.2] {
                o.push(sub(l.tube(&[[1.56 * s, -0.3, z + 0.3], [1.6 * s, 0.8, z - 0.1], [1.3 * s, 2.0, z - 0.7]], &[0.1]), 0.04));
            }
        }
    }
    let q = |x: f64| l.p(x, -0.75, 0.55);
    o.push(add(disc(q(-0.4), q(1.6), 0.5, 0.5, 0.1), 0.05));
    o
}

/// Hand crossbow across the small of the back.
fn sidearm(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.pelvis, j.rp, 1.0);
    // -y of the crossbow, its upper side, looks to the back
    let m = basis(l.dir(1.0, 0.0, 0.45), l.dir(0.0, -1.0, 0.0));
    crossbow(cfg, &Local(l.p(0.1, 3.1, 3.2), m, 0.68))
}

fn bomb(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![add(Sphere(BOMB, 1.5), 0.08), add(disc(BOMB, BOMB + v(0.25, -0.1, 1.9), 0.7, 0.62, 0.1), 0.05)];
    o.push(add(Ring(BOMB, v(0.3, 0.2, 1.0).unit(), 1.45, cfg.pick(0.26, 0.38)), 0.05));
    let line = [BOMB + UP * 1.4, at(-4.4, 7.6, 5.6), at(-6.6, 6.6, 9.2), at(-4.6, 7.4, 13.0), at(-6.4, 5.8, 17.0), at(-4.8, 6.6, 20.0)];
    o.extend(smoke(cfg, &line, &[0.6, 1.0, 1.35, 1.5, 1.2, 0.6]));
    for (a, b, c) in [(line[2], at(-8.4, 5.4, 10.4), at(-8.0, 4.0, 12.2)), (line[3], at(-2.6, 8.6, 14.4), at(-3.0, 8.4, 16.6))] {
        o.push(add(curve(&[a, b, c], &[1.0, 0.75, cfg.pick(0.4, 0.52)]), 0.3));
    }
    o.push(add(Cuboid(BOMB - UP * 1.2, v(0.9, 0.9, 0.5), 0.15, M3::ID), 0.2)); // it lies in the hollow of a tile
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = roof(cfg);
    o.extend(clothes(cfg, j));
    o.extend(head(cfg, j));
    o.extend(rapier(cfg, j));
    o.extend(pigeon(cfg, j));
    o.extend(sidearm(cfg, j));
    o.extend(bomb(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], HILT), (j.hand[1.0], PERCH), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
