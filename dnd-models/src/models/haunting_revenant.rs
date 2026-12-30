//! Haunting Revenant (#1074), Gargantuan, 50 mm base: the house would be so pleased if you came in. It has torn itself off its foundations, the
//! door gapes with broken boards for teeth, the carpet lolls down the steps. The mat says welcome. The last guests have left their boots on it.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::{boulder, curve, shoe, Local};
use crate::kits::legends::{floor, on, soil, TOP, WIDE};
use crate::kits::person::head as ghost;
use crate::kits::sculpt::{self, hull};
use crate::kits::temple_folk::smoke;
use crate::sdf::{add, sub, Cone, Cuboid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Half width and half depth of the ground floor and of the upper floor, height of either.
const LOW: [f64; 3] = [9.6, 8.0, 14.0];
const HIGH: [f64; 3] = [11.2, 9.0, 11.0];
/// Height of the gable.
const GABLE: f64 = 9.6;

/// Ground floor: the origin in the middle of its sill.
fn low() -> Local {
    Local(on(0.0, 4.4, 3.4), rot(-3.0, 3.0, 4.0), 1.0)
}

/// Upper floor: it leans out over the door.
fn high() -> Local {
    let l = low();
    Local(l.p(0.0, -0.6, LOW[2] - 0.8), l.r * rot(7.0, -6.0, -6.0), 1.0)
}

/// Timber from a to b, w thick; `out`: the way one of its faces looks.
fn beam(a: V3, b: V3, w: f64, out: V3) -> Op {
    let d = b - a;
    add(Cuboid(a.lerp(b, 0.5), v(w, w, 0.5 * d.len()), 0.15, basis(d, out)), 0.06)
}

/// Walls of a floor: planks, posts at the corners. half: half width, half depth, height.
fn walls(cfg: &Cfg, l: &Local, [w, d, h]: [f64; 3]) -> Vec<Op> {
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.5 * h], [w, d, 0.5 * h], 0.2), 0.1)];
    let n = (h / 1.55) as i32;
    let r = cfg.pick(0.2, 0.28);
    for i in 1..n {
        // gaps between the planks
        let z = h * f64::from(i) / f64::from(n);
        for s in [-1.0, 1.0] {
            o.push(sub(l.cone([-w, s * d, z], [w, s * d, z], r, r), 0.05));
            o.push(sub(l.cone([s * w, -d, z], [s * w, d, z], r, r), 0.05));
        }
    }
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            o.push(add(l.cuboid([x * w, y * d, 0.5 * h], [0.95, 0.95, 0.5 * h + 0.3], 0.15), 0.06));
        }
    }
    for z in [0.3, h] {
        for s in [-1.0, 1.0] {
            o.push(add(l.cuboid([0.0, s * d, z], [w + 0.9, 0.95, 0.7], 0.15), 0.06));
            o.push(add(l.cuboid([s * w, 0.0, z], [0.95, d + 0.9, 0.7], 0.15), 0.06));
        }
    }
    o
}

/// The mouth: door frame, teeth, a tongue of carpet down the steps.
fn mouth(cfg: &Cfg) -> Vec<Op> {
    let l = low();
    let y = -LOW[1];
    let mut o = vec![sub(l.cuboid([0.0, y, 5.0], [3.6, 3.4, 4.6], 0.3), 0.15), sub(l.disc([0.0, y - 3.0, 9.0], [0.0, y + 3.2, 9.0], 3.6, 3.6, 0.2), 0.15)];
    // frame, pulled wide at the corners
    let lip = [[-3.9, y - 0.2, 0.2], [-4.4, y - 0.3, 5.0], [-3.8, y - 0.3, 10.2], [0.0, y - 0.4, 12.9], [3.8, y - 0.3, 10.2], [4.4, y - 0.3, 5.0], [3.9, y - 0.2, 0.2]];
    o.push(add(l.tube(&lip, &[0.95]), 0.15));
    // broken boards
    let e = cfg.pick(0.28, 0.48);
    for (i, (x, len)) in [(-2.7, 3.0), (-1.6, 3.9), (-0.5, 3.2), (0.7, 4.3), (1.8, 3.3), (2.8, 2.7)].into_iter().enumerate() {
        let z = 12.6 - 0.24 * x * x;
        let a = l.p(x, y - 0.1, z);
        o.push(add(Cone(a, l.p(x + 0.25 * (i as f64 - 2.5) * 0.3, y - 0.5, z - len), 0.8, e), 0.08));
    }
    for (x, len) in [(-3.1, 2.8), (3.1, 3.1), (2.2, 2.0), (-2.2, 1.8)] {
        o.push(add(l.cone([x, y - 0.1, 0.0], [0.94 * x, y - 0.5, 0.4 + len], 0.78, e), 0.08));
    }
    // what looks out of the dark
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 1.1, y + 3.0, 7.0], 0.75), 0.05));
    }
    // steps
    for (i, (d, h)) in [(1.6, 2.6), (3.4, 1.7), (5.2, 0.9)].into_iter().enumerate() {
        let c = l.p(0.0, y - 0.5 * d, 0.0);
        o.push(add(Cuboid(v(c[0], c[1], TOP + 0.5 * h), v(4.6 + 0.3 * i as f64, 0.5 * d + 1.0, 0.5 * h + 0.3), 0.2, rot(0.0, 0.0, 4.0)), 0.08));
    }
    // the tongue
    let p = |y: f64, z: f64| v(0.2 * (0.5 * y).sin(), y, z + TOP);
    let line = [l.p(0.0, y + 2.6, 1.2), l.p(0.0, y - 0.4, 0.9), p(-6.6, 3.0), p(-8.4, 2.2), p(-10.2, 1.5), p(-12.6, 1.1), p(-14.2, 1.5)];
    for k in [-1.4, -0.7, 0.0, 0.7, 1.4] {
        let q: Vec<V3> = line.iter().map(|a| *a + v(k, 0.0, 0.0)).collect();
        o.push(add(curve(&q, &[0.62]), 0.25));
    }
    if !cfg.fdm {
        o.push(sub(curve(&line.map(|a| a + UP * 0.68), &[0.2]), 0.06)); // furrow
    }
    o
}

/// Window in the front of a floor, lit from inside: a frame, a deep opening, a pupil of light, a board across it for a brow.
fn window(cfg: &Cfg, l: &Local, x: f64, z: f64, y: f64, s: f64) -> Vec<Op> {
    let mut o = vec![
        add(l.cuboid([x, y, z], [2.75, 0.75, 2.55], 0.2), 0.06),
        sub(l.cuboid([x, y, z], [2.0, 2.4, 1.85], 0.15), 0.1),
        add(l.ell([x - 0.3 * s, y + 1.9, z - 0.2], [1.1, 1.0, 1.2]), 0.05),
        sub(l.sphere([x - 0.3 * s, y + 0.75, z - 0.3], 0.42), 0.05),
        add(l.cuboid([x, y - 0.5, z - 2.7], [3.1, 0.9, 0.4], 0.1), 0.06), // sill
    ];
    let brow = Cuboid(l.p(x + 0.1 * s, y - 0.75, z + 2.2), v(3.7, 0.5, 0.75), 0.15, l.r * rot(0.0, -20.0 * s, 0.0));
    o.push(add(brow, 0.06));
    // shutter off its hinge
    let m = l.r * rot(0.0, 9.0 * s, 26.0 * s);
    let c = l.p(x + 4.1 * s, y - 0.55, z - 0.3);
    o.push(add(Cuboid(c, v(1.35, 0.6, 2.5), 0.12, m), 0.08));
    for k in [-1.4, 0.0, 1.4] {
        let q = |x: f64| c + m * v(x, -0.6, k);
        o.push(sub(Cone(q(-0.95), q(0.95), cfg.pick(0.2, 0.27), cfg.pick(0.2, 0.27)), 0.04));
    }
    o
}

/// Gable roof with a hole in it, attic window, chimney and the ghost in its smoke.
fn roof(cfg: &Cfg) -> Vec<Op> {
    let l = high();
    let [w, d, h] = HIGH;
    let a = GABLE.atan2(w);
    let (sn, cs) = a.sin_cos();
    let n = |x: f64, y: f64, z: f64| l.r * v(x, y, z);
    let slope = w * sn;
    let mut o = vec![add(hull(l.p(0.0, 0.0, h), &[n(sn, 0.0, cs), n(-sn, 0.0, cs), n(0.0, 1.0, 0.0), n(0.0, -1.0, 0.0), n(0.0, 0.0, -1.0)], &[slope, slope, d, d, 0.6], 20.0), 0.1)];
    for s in [-1.0, 1.0] {
        let len = 0.5 * w.hypot(GABLE) + 1.1;
        let r = rot(0.0, s * a.to_degrees(), 0.0);
        let c = v(s * (0.5 * w + 0.6), 0.0, h + 0.5 * GABLE + 0.1);
        o.push(add(Cuboid(l.p(c[0], c[1], c[2]), v(len, d + 1.7, 0.7), 0.2, l.r * r), 0.08));
        // courses of shingles, their lower edges uneven
        let rows = cfg.choose(7, 5);
        for i in 0..rows {
            let t = -len + 0.5 + 2.0 * (len - 0.6) * f64::from(i) / f64::from(rows - 1);
            let line: Vec<V3> = (0..=12)
                .map(|k| {
                    let y = (d + 1.5) * (-1.0 + f64::from(k) / 6.0);
                    let q = c + r * v(s * t + 0.18 * (5.1 * f64::from(k) + 1.7 * f64::from(i)).sin(), y, 0.75);
                    l.p(q[0], q[1], q[2])
                })
                .collect();
            o.push(add(curve(&line, &[cfg.pick(0.38, 0.48)]), 0.1));
        }
    }
    o.push(add(l.cone([0.0, -d - 1.8, h + GABLE + 0.5], [0.0, d + 1.8, h + GABLE + 0.5], 0.95, 0.95), 0.1)); // ridge
    // hole on its left side, rafters in it
    let hole = l.p(7.4, -2.4, h + 4.6);
    o.push(sub(boulder(hole, v(3.0, 3.1, 2.7), l.r, 10781), 0.1));
    for y in [-4.0, -2.2, -0.4] {
        o.push(beam(l.p(4.0, y, h + 6.0), l.p(10.4, y, h + 0.6), 0.5, l.r * v(0.0, 1.0, 0.0)));
    }
    // round window under the ridge
    let (q, f) = (l.p(0.0, -d - 0.1, h + 3.8), l.r * v(0.0, 1.0, 0.0));
    o.push(add(Ring(q, f, 1.7, 0.5), 0.08));
    o.push(sub(sculpt::disc(q - f, q + f * 1.6, 1.35, 1.35, 0.1), 0.08));
    o.push(add(Sphere(q + f * 1.5, 0.8), 0.05));
    // chimney, out of line
    let c = Local(l.p(-5.0, 3.6, h + 3.0), l.r * rot(4.0, -10.0, 8.0), 1.0);
    o.push(add(c.cuboid([0.0, 0.0, 3.4], [1.9, 1.9, 5.2], 0.2), 0.1));
    o.push(add(c.cuboid([0.0, 0.0, 8.4], [2.4, 2.4, 0.7], 0.2), 0.08));
    for (i, z) in [1.4, 2.9, 4.4, 5.9, 7.2].into_iter().enumerate() {
        let g = cfg.pick(0.18, 0.26);
        for s in [-1.0, 1.0] {
            o.push(sub(c.cone([-1.9, s * 1.9, z], [1.9, s * 1.9, z], g, g), 0.04));
            o.push(sub(c.cone([s * 1.9, -1.9, z], [s * 1.9, 1.9, z], g, g), 0.04));
            let x = if i % 2 == 0 { 0.0 } else { 0.95 };
            o.push(sub(c.cone([x, s * 1.9, z], [x, s * 1.9, z + 1.4], g, g), 0.04));
        }
    }
    let top = c.p(0.0, 0.0, 8.8);
    let face = top + v(1.2, -2.8, 7.4);
    o.extend(smoke(cfg, &[top - UP * 0.6, top + v(-1.0, 0.8, 2.6), top + v(-0.4, 0.6, 5.2), face + v(0.0, 1.0, 0.2)], &[1.2, 1.4, 1.3, 1.5]));
    o.extend(ghost(cfg, face, rot(8.0, 0.0, 16.0), 1.15, 1.4));
    for (x, e) in [(-1.3, v(-2.2, 3.2, 1.6)), (1.3, v(2.0, 3.6, 0.8)), (0.0, v(0.2, 4.2, 2.6))] {
        let q = face + v(x, 0.6, 1.0);
        o.push(add(curve(&[q, q + e * 0.5 + UP * 0.5, q + e], &[1.0, 0.8, cfg.pick(0.35, 0.5)]), 0.3));
    }
    o
}

/// Arms of posts and floorboards: the right one leans on the ground, the left one has picked up a chair.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let l = high();
    let mut o = Vec::new();
    let front = v(0.0, -1.0, 0.0);
    // right
    let (s, e, w) = (l.p(-HIGH[0] + 0.6, -3.0, 6.6), on(-18.6, -6.4, 20.0), on(-17.0, -11.6, 5.6));
    o.extend([beam(s, e, 1.25, front), beam(e, w, 1.05, front), beam(s + v(0.0, 1.0, -3.6), e.lerp(w, 0.12), 0.7, front)]);
    o.push(add(Sphere(e, 1.9), 0.1));
    o.push(add(Sphere(w, 1.6), 0.1));
    for (i, d) in [v(-0.35, -0.75, 0.0), v(0.15, -0.9, 0.0), v(0.65, -0.65, 0.0), v(0.95, 0.1, 0.0)].into_iter().enumerate() {
        let k = w + d * 2.6 + UP * (0.2 - 0.3 * i as f64 * 0.3);
        o.push(beam(w, k, 0.62, UP));
        o.push(add(Cone(k, (k + d * 1.8).with_z(TOP + 0.4), 0.72, cfg.pick(0.35, 0.5)), 0.08));
    }
    // left
    let (s, e, w) = (l.p(HIGH[0] - 0.6, -3.0, 6.6), on(19.4, -4.6, 25.4), on(16.4, -10.0, 34.6));
    o.extend([beam(s, e, 1.25, front), beam(e, w, 1.05, front), beam(s + v(0.0, 1.0, -3.6), e.lerp(w, 0.12), 0.7, front)]);
    o.push(add(Sphere(e, 1.9), 0.1));
    o.push(add(Sphere(w, 1.6), 0.1));
    // chair by one leg, ready to throw
    let c = Local(w + v(-0.6, -0.8, 6.4), rot(-38.0, 24.0, 20.0), 1.0);
    let r = cfg.r_haft(0.55);
    o.push(add(c.cuboid([0.0, 0.0, 0.0], [2.7, 2.6, 0.6], 0.15), 0.05));
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            o.push(add(c.cone([2.2 * x, 2.1 * y, 0.0], [2.4 * x, 2.3 * y, -4.6], r, r), 0.06));
        }
        o.push(add(c.cone([2.2 * x, 2.2, 0.0], [2.3 * x, 2.9, 6.0], r, r), 0.06));
    }
    for z in [2.6, 4.2, 5.8] {
        o.push(add(c.cuboid([0.0, 2.45 + 0.08 * z, z], [2.4, 0.42, 0.5], 0.12), 0.05));
    }
    // fingers of board that close round the leg nearest to the wrist
    let legs = [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]].map(|[x, y]| c.p(2.35 * x, 2.25 * y, -3.4));
    let g = legs.into_iter().min_by(|a, b| (*a - w).len().total_cmp(&(*b - w).len())).expect("four legs");
    o.push(beam(w, g, 0.8, front));
    for (i, k) in [v(-1.5, -0.6, 0.6), v(-0.3, -1.6, 0.2), v(1.4, -0.7, -0.3), v(0.4, 1.4, 0.3)].into_iter().enumerate() {
        let a = w.lerp(g, 0.35 + 0.1 * i as f64) + k;
        o.push(beam(w, a, 0.6, UP));
        o.push(add(Cone(a, g + k * 0.35, 0.7, cfg.pick(0.4, 0.5)), 0.08));
    }
    o
}

/// Churned ground, foundation stones, the mat with the boots, a letter box that is full.
fn garden(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 10782))];
    for (i, (x, y, r)) in [(-8.6, -2.6, 3.0), (8.8, -2.0, 3.2), (-9.4, 6.0, 3.4), (9.4, 7.0, 3.3), (-5.4, 13.0, 3.2), (5.6, 13.4, 3.0), (0.0, 5.0, 5.2), (0.0, 12.8, 3.0)].into_iter().enumerate() {
        let i = i as u64;
        o.push(add(boulder(on(x, y, 1.6), v(r, 0.85 * r, 2.9), rot(0.0, 0.0, 41.0 * i as f64), 10783 + i), 0.15));
    }
    for (x, y, r) in [(-14.6, 9.0, 1.7), (15.6, 4.0, 1.9), (13.4, -14.0, 1.4), (-10.4, 17.6, 1.5)] {
        o.push(add(boulder(on(x, y, 0.5), v(r, 0.8 * r, 0.8 * r), rot(0.0, 0.0, 19.0 * x), 10795), 0.12));
    }
    // mat
    let c = on(0.0, -18.0, 0.8);
    o.push(add(Cuboid(c, v(4.6, 2.5, 0.55), 0.15, M3::ID), 0.05));
    if !cfg.fdm {
        o.push(sub(Cuboid(c + UP * 0.6, v(4.1, 2.0, 0.12), 0.05, M3::ID), 0.02));
        o.push(add(Cuboid(c + UP * 0.35, v(3.8, 1.7, 0.25), 0.05, M3::ID), 0.02));
    }
    for (x, turn) in [(-1.5, -0.12), (0.1, 0.05)] {
        let a = on(x, -18.6, 2.3);
        o.extend(shoe(a, v(turn, 1.0, 0.0), 0.95));
        o.push(add(Cone(a, a + UP * 1.7, 0.95, 1.1), 0.1));
        o.push(sub(Sphere(a + UP * 2.6, 0.95), 0.08)); // empty
    }
    // letter box on its post
    let p = on(11.0, -16.4, 0.0);
    o.push(add(Cuboid(p + UP * 3.2, v(0.65, 0.65, 3.8), 0.1, rot(0.0, 6.0, 0.0)), 0.1));
    let l = Local(p + v(0.7, 0.0, 7.4), rot(0.0, 6.0, -14.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.7, 2.3, 1.2], 0.15), 0.06));
    o.push(add(l.cone([0.0, -2.0, 1.1], [0.0, 2.0, 1.1], 1.55, 1.55), 0.1));
    for (x, t) in [(-0.7, -12.0), (0.2, 8.0), (0.9, 20.0)] {
        o.push(add(l.cuboid_r([x, -2.7, 0.6], [0.5, 0.95, 0.34], 0.05, rot(0.0, t, 0.0)), 0.04));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = garden(cfg);
    let (l, h) = (low(), high());
    o.extend(walls(cfg, &l, LOW));
    o.extend(walls(cfg, &h, HIGH));
    o.extend(mouth(cfg));
    for s in [-1.0, 1.0] {
        o.extend(window(cfg, &h, 5.2 * s, 5.8, -HIGH[1], s));
    }
    o.extend(roof(cfg));
    o.extend(arms(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = high().p(0.0, 0.0, HIGH[2] + GABLE + 1.4)[2] - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }
}
