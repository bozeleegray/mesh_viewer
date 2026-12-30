//! Vegetable Lamb (#2610), Medium, 25 mm base: the barometz of the medieval travel books, a living lamb that grows on a stalk
//! and lives as long as it can reach grass. This one has eaten everything round it. It strains toward the last daisy, tongue
//! out, legs paddling in the air, and a rabbit eats the daisy just out of its reach. A second lamb sleeps in its split pod.
//! The stalk stands at the back on the +x side; the lamb leans from it toward -x and the viewer.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::animal_lord::rabbit;
use crate::kits::legends::{blades, eye};
use crate::kits::place::Local;
use crate::kits::sculpt::{boulder, finish, ground, spline, vine};
use crate::kits::sheep::{fleece, head, leg};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2610;
/// Middle of the lamb's trunk over the base top.
const TRUNK: V3 = v(2.4, 1.6, 12.4);
/// Where its muzzle points: down at the daisy.
const GAZE: V3 = v(-0.5, -0.72, -0.48);
/// Foot of the stalk.
const ROOT: V3 = v(6.0, 4.4, 0.0);
/// Top of the tail over the base top.
const TOP: f64 = 16.4;

/// The trunk's frame: the lamb faces its -y, tipped forward.
fn trunk(at: V3) -> Local {
    Local::new(at + TRUNK, rot(15.0, 0.0, -60.0), 1.0)
}

/// Frame of a head at c whose muzzle (-y) points along `d`.
fn facing(c: V3, d: V3, s: f64) -> Local {
    let y = -d.unit();
    let z = UP.perp(y).unit();
    Local::new(c, M3([y.cross(z), y, z]), s)
}

/// A leaf along the points a, m, e, `wide` at its middle (half width), with a groove for the midrib.
fn leaf(o: &mut Vec<Op>, cfg: &Cfg, pts: [V3; 3], wide: f64) {
    let line = spline(&pts, 4);
    let n = line.len();
    let step = (line[n - 1] - line[0]).len() / (n - 1) as f64;
    let thick = cfg.pick(0.38, 0.55);
    for (i, (p, d)) in line.iter().zip(tangents(&line)).enumerate() {
        let t = i as f64 / (n - 1) as f64;
        // narrow at the stalk, widest past the middle, pointed
        let w = wide * (0.3 + 0.85 * (std::f64::consts::PI * t.powf(1.2)).sin()).min(1.0);
        o.push(add(Ellipsoid(*p, v(w, 1.25 * step, thick), basis(UP.perp(d), d)), 0.25));
    }
    let rib: Vec<V3> = line[1..n - 1].iter().map(|p| *p + UP * (thick + 0.08)).collect();
    o.push(sub(vine(&rib, &[cfg.pick(0.2, 0.28)]), 0.05));
}

/// The bent stalk with a tendril round it, its leaves, and the sepals that hold the lamb's belly.
fn plant(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = trunk(at);
    let root = at + ROOT;
    let line = spline(&[root - UP * 0.4, root + v(0.7, 0.4, 4.4), b.p(0.0, 0.2, -4.4), b.p(0.0, 0.2, -1.6)], 8);
    o.push(add(vine(&[line[0], line[8], line[16], line[24]], &[1.75, 1.3, 1.15, 1.3]), 0.5));
    // roots
    for (x, y) in [(-1.9, -1.2), (1.4, -2.0), (-0.6, 2.4), (2.4, 0.9)] {
        o.push(add(Cone(root + UP * 0.8, root + v(x, y, 0.1), 0.9, 0.55), 0.4));
    }
    let coil: Vec<V3> = line[3..20]
        .iter()
        .zip(&tangents(&line)[3..20])
        .enumerate()
        .map(|(i, (p, d))| {
            let m = basis(*d, v(1.0, 0.0, 0.0));
            let (s, c) = (0.62 * i as f64).sin_cos();
            *p + (m.0[0] * c + m.0[1] * s) * 1.35
        })
        .collect();
    o.push(add(vine(&coil, &[cfg.r_feature(0.4)]), 0.1));
    for (deg, len, rise) in [(5.0_f64, 4.4, 2.0), (95.0, 4.8, 2.6), (195.0, 5.8, 2.4), (300.0, 4.6, 1.6)] {
        let d = v(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
        let a = root + UP * 1.0;
        leaf(o, cfg, [a, a + d * (0.55 * len) + UP * rise, root + d * len + UP * 1.3], 1.5);
    }
    for i in 0..5 {
        let (s, c) = (std::f64::consts::TAU * i as f64 / 5.0 + 0.3).sin_cos();
        // from the stalk out along the belly, the point curling away from the wool
        leaf(o, cfg, [b.p(0.5 * c, 0.2 + 0.5 * s, -3.5), b.p(1.5 * c, 0.2 + 1.9 * s, -3.3), b.p(2.7 * c, 0.2 + 3.1 * s, -2.7)], 0.95);
    }
}

/// The hungry lamb.
fn lamb(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = trunk(at);
    let curl = cfg.pick(0.62, 0.8);
    // the bare neck, stretched as far as it goes
    o.push(add(b.vine(&[[0.0, -3.0, 0.4], [0.0, -5.8, 0.5], [0.0, -8.2, 0.2]], &[1.6, 1.25, 1.15]), 0.3));
    fleece(o, b.ell([0.0, 0.0, 0.0], [2.9, 4.2, 3.0]), curl, 0.3);
    fleece(o, b.ell([0.0, -3.7, 0.5], [1.95, 2.0, 1.95]), curl, 0.3);
    // tail, up with excitement
    for (y, z, r) in [(4.0, 0.9, 0.95), (4.8, 1.3, 0.85), (5.4, 1.9, 0.75)] {
        o.push(add(b.sphere([0.0, y, z], r), 0.1));
    }
    // legs that find no ground
    let ahead = b.dir(0.0, -1.0, 0.0);
    let toe = v(ahead[0], ahead[1], 0.0);
    let legs = [
        [[1.6, -2.4, -1.4], [2.3, -4.7, -2.4], [2.3, -6.9, -3.0]],
        [[-1.6, -2.4, -1.4], [-2.2, -4.4, -3.2], [-2.2, -3.6, -5.2]],
        [[1.7, 2.5, -1.2], [2.5, 3.8, -3.2], [2.4, 2.8, -5.0]],
        [[-1.7, 2.5, -1.2], [-2.3, 4.6, -2.4], [-2.2, 6.4, -2.9]],
    ];
    for q in legs {
        o.extend(leg(cfg, q.map(|q| b.p(q[0], q[1], q[2])), 0.95, toe));
    }
    let h = facing(b.p(0.0, -8.2, 0.2), GAZE, 2.0);
    o.extend(head(cfg, &h, false));
    for s in [-1.0, 1.0] {
        // eyes popping out toward the daisy
        o.extend(eye(cfg, &h, [0.6 * s, -0.66, 0.3], 0.34, [0.35 * s, -0.8, -0.5], [0.42, 0.42]));
    }
    o.push(add(h.vine(&[[0.0, -1.7, -0.72], [0.0, -2.3, -0.95], [0.1, -2.5, -1.5]], &[0.24, 0.24, 0.22]), 0.05));
    o.push(add(h.ell([0.1, -2.5, -1.5], [0.32, 0.23, 0.36]), 0.1));
}

/// The rabbit on its hind legs with the last daisy in its mouth.
fn last_daisy(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local::new(at + v(-3.8, -6.8, 0.3), rot(0.0, 0.0, -20.0), 0.7);
    o.extend(rabbit(cfg, &l));
    let c = l.p(-2.6, -2.6, 5.0);
    o.push(add(l.tube(&[[0.0, -1.7, 4.6], [-1.2, -2.4, 5.0], [-2.6, -2.6, 4.9]], &[cfg.r_feature(0.35)]), 0.06));
    let n = v(-0.2, -0.6, 0.75).unit();
    let m = basis(n, UP);
    let petals = cfg.choose(8, 6);
    for i in 0..petals {
        let (s, k) = (std::f64::consts::TAU * f64::from(i) / f64::from(petals)).sin_cos();
        let d = m.0[0] * k + m.0[1] * s;
        o.push(add(Ellipsoid(c + d * 0.75, v(cfg.pick(0.36, 0.48), 0.62, cfg.pick(0.27, 0.4)), basis(n, d)), 0.03));
    }
    o.push(add(Sphere(c + n * 0.15, 0.55), 0.03));
}

/// A split pod on a runner of the plant, a small lamb asleep in it with its chin on the edge.
fn pod(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local::new(at + v(4.2, -5.4, 0.0), rot(0.0, 0.0, -15.0), 1.0);
    let runner = [at + ROOT + UP * 0.5, at + v(8.0, 0.4, 0.5), l.p(0.6, 2.2, 1.4)];
    o.push(add(vine(&runner, &[0.8, 0.6, 0.75]), 0.3));
    o.push(add(l.ell([0.0, 0.0, 2.7], [2.7, 2.6, 2.9]), 0.2));
    // seams of the pod
    for i in 0..7 {
        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 7.0).sin_cos();
        let seam = [[2.25 * c, 2.15 * s, 1.1], [2.75 * c, 2.65 * s, 2.7], [2.2 * c, 2.1 * s, 4.4]];
        o.push(sub(l.vine(&seam, &[cfg.pick(0.2, 0.27)]), 0.1));
    }
    o.push(sub(l.ell([0.0, -0.3, 5.4], [2.05, 2.2, 1.7]), 0.1));
    // the husk peeled back at the sides and behind
    for deg in [-10.0_f64, 45.0, 90.0, 135.0, 190.0] {
        let (s, c) = deg.to_radians().sin_cos();
        leaf(o, cfg, [l.p(2.1 * c, 2.0 * s, 3.9), l.p(2.5 * c, 2.4 * s, 5.2), l.p(3.5 * c, 3.3 * s, 5.6)], 0.8);
    }
    fleece(o, l.ell([0.0, 0.3, 4.1], [1.5, 1.4, 1.3]), cfg.pick(0.5, 0.65), 0.1);
    let h = facing(l.p(0.0, -0.8, 5.1), l.dir(0.0, -1.0, -0.12), 1.25);
    o.extend(head(cfg, &h, true));
}

/// Stubble as far as the lamb reaches, tall grass beyond, stones.
fn meadow(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 1);
    for i in 0..cfg.choose(34, 22) {
        // bitten off level
        let a = 2.39996 * f64::from(i);
        let r = 1.8 * f64::from(i + 1).sqrt() * cfg.pick(0.92, 1.12);
        let c = at + v(r * a.cos(), r * a.sin(), 0.0);
        let lean = v(g.uniform(-0.2, 0.2), g.uniform(-0.2, 0.2), g.uniform(0.95, 1.2));
        o.push(add(Cone(c, c + lean, 0.5, cfg.pick(0.32, 0.42)), 0.12));
    }
    for (i, (x, y, z)) in [(-9.6, 2.6, 4.2), (-7.4, 7.0, 4.8), (-2.2, 10.0, 4.4), (0.4, -10.2, 2.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, 7, SEED + 10 + i as u64));
    }
    for (x, y, r) in [(-4.6, 4.4, 1.3), (-6.2, 3.4, 0.8), (-9.4, -2.6, 0.9)] {
        o.push(add(boulder(at + v(x, y, 0.2), v(r, 0.85 * r, 0.75 * r), &mut g, 14), 0.1));
    }
}

/// Bare, trodden soil.
fn soil(x: f64, y: f64) -> f64 {
    0.42 + 0.12 * (0.9 * x + (0.7 * y).sin()).sin() + 0.09 * (1.2 * y - 0.5 * x).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.0, soil)];
    meadow(&mut o, at, cfg);
    plant(&mut o, at, cfg);
    lamb(&mut o, at, cfg);
    pod(&mut o, at, cfg);
    last_daisy(&mut o, at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.0, 0.05), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
