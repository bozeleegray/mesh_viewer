//! Tizzie-Whizie (#2773), Tiny, 25 mm base: the shy water fairy of Windermere in the English Lake District, with the body of a
//! hedgehog, the tail of a squirrel, the wings of a bee and a pair of feelers. The boatmen of Bowness lured it with ginger biscuits
//! and warm milk.
//! Here the bait has worked and the trap has not. It sits with a biscuit nearly as large as itself, cheeks full, a milk moustache on
//! its snout. Another biscuit is already dunked in the mug, and the landing net behind it has a hole bitten through it.
//! The creature sits right of the middle (x < 0), the mug and the net stand on its left.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::legends::{blades, eye, floor, hide, soil};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::prims::Blade;
use crate::kits::sculpt::{finish, spline, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2773;
/// Middle of the creature from side to side.
const X: f64 = -1.5;
const BODY: V3 = v(X, 1.0, 5.6);
const BODY_R: V3 = v(4.7, 4.3, 5.4);
const HEAD: V3 = v(X, -1.2, 12.0);
const HEAD_R: V3 = v(3.1, 3.2, 2.9);
/// A little to its right, so that the bite in the biscuit shows beside the snout.
const FORWARD: V3 = v(-0.25, -1.0, -0.06);
/// The biscuit: middle, where its face points, radius and half thickness.
const BISCUIT: V3 = v(X, -4.0, 6.0);
const FACE: V3 = v(0.1, -0.93, 0.34);
const ROUND: [f64; 2] = [3.5, 0.62];
const ARM: [f64; 2] = [2.7, 2.6];
const MUG: V3 = v(6.6, -4.2, 0.0);
/// The landing net: middle of its hoop, where it faces, its radius, and the foot of its pole.
const HOOP: V3 = v(6.0, 6.2, 19.8);
const NET_FACE: V3 = v(-0.35, -0.94, 0.0);
const HOOP_R: f64 = 4.4;
const POLE: V3 = v(7.0, 5.6, -0.4);
/// The bitten hole in the frame of the net (across, up) and its radius.
const HOLE: [f64; 3] = [-0.2, 0.3, 2.0];
/// Upper edge of the hoop, the top of the figure.
const TOP: f64 = 24.85;

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0)
}

/// x to its left, y up, z out of the face of the biscuit.
fn biscuit_frame(at: &Local) -> Local {
    Local::new(at.at(BISCUIT), basis(FACE, UP), 1.0)
}

/// Middle of a paw, on the rim of the biscuit below the bite.
fn paw(s: f64) -> V3 {
    biscuit_frame(&Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0)).p(3.55 * s, -0.4, 0.0)
}

fn shoulder(s: f64) -> V3 {
    v(X + 3.0 * s, -0.9, 8.3)
}

/// Quills all over an ellipsoid except where `keep` says no, given the direction from its middle. They lie back and hang a little.
fn quills(o: &mut Vec<Op>, cfg: &Cfg, c: V3, r: V3, n: usize, seed: u64, keep: impl Fn(V3) -> bool) {
    let mut g = Rng::new(seed);
    let (root, tip) = (cfg.pick(0.5, 0.62), cfg.pick(0.16, 0.42));
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let (s, k) = (2.39996 * i as f64).sin_cos();
        let w = (1.0 - z * z).sqrt();
        let u = v(w * k, w * s, z);
        let len = g.uniform(1.5, 2.0);
        let shake = v(g.uniform(-0.12, 0.12), g.uniform(-0.12, 0.12), g.uniform(-0.12, 0.12));
        if keep(u) {
            let q = c + u.zip(r, |a, b| a * b);
            let out = u.zip(r, |a, b| a / b).unit();
            let d = (out + v(0.0, 0.6, -0.3) + shake).unit();
            o.push(add(Cone(q - d * 0.5, q + d * len, root, tip), 0.06));
        }
    }
}

/// Trunk, hind legs with the soles toward the viewer, and the quills of the back.
fn body(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(hide(at.ell(BODY.0, BODY_R.0), 0.8, 0.14, SEED + 1), 0.4));
    for s in [-1.0, 1.0] {
        let x = |d: f64| X + d * s;
        o.push(add(at.cone([x(2.5), -0.8, 2.1], [x(2.8), -4.0, 1.3], 1.8, 1.0), 0.5));
        o.push(add(at.ell([x(2.85), -4.8, 1.5], [1.1, 0.8, 1.55]), 0.25));
        for (i, h) in [2.6, 3.05, 2.65].into_iter().enumerate() {
            o.push(add(at.sphere([x(2.15 + 0.7 * i as f64), -5.05, h], cfg.pick(0.45, 0.52)), 0.08));
        }
        o.push(add(at.ell([x(2.85), -5.5, 1.3], [0.6, 0.3, 0.7]), 0.08)); // pad
    }
    quills(o, cfg, at.at(BODY), BODY_R, cfg.choose(190, 100), SEED + 2, |u| u[1] > -0.12 && u[2] > -0.72);
}

/// Snout, stuffed cheeks, wide eyes, milk moustache, ears and feelers.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    o.push(add(l.ell([0.0; 3], HEAD_R.0), 0.7));
    quills(o, cfg, l.c, HEAD_R, cfg.choose(120, 66), SEED + 3, |u| u[1] > -0.2 + 0.25 * (1.0 - u[2]) && u[2] > -0.5);
    o.push(add(l.cone([0.0, -1.9, -0.4], [0.0, -5.3, -0.7], 1.7, 0.75), 0.5));
    o.push(add(l.sphere([0.0, -6.0, -0.45], 0.78), 0.06)); // nose
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([2.0 * s, -2.0, -1.0], [1.4, 1.3, 1.25]), 0.3));
        o.extend(eye(cfg, &l, [1.45 * s, -2.6, 0.95], 0.88, [0.35 * s, -0.92, 0.2], [0.42, 0.48]));
        let b = cfg.pick(0.36, 0.5);
        o.push(add(l.vine(&[[0.65 * s, -2.55, 1.65], [1.5 * s, -2.2, 1.95], [2.3 * s, -1.3, 1.7]], &[b, 1.15 * b, b]), 0.1));
        // ear
        o.push(add(l.ell([2.5 * s, -0.7, 2.2], [1.05, 0.55, 1.15]), 0.2));
        o.push(sub(l.ell([2.55 * s, -1.25, 2.3], [0.6, 0.32, 0.7]), 0.08));
        // feeler with a knob
        let r = cfg.pick(0.42, 0.52);
        o.push(add(l.vine(&[[0.75 * s, -1.0, 2.3], [1.0 * s, -1.5, 4.0], [1.9 * s, -2.3, 5.2], [2.7 * s, -2.7, 5.1]], &[1.3 * r, r, r, r]), 0.15));
        o.push(add(l.sphere([2.9 * s, -2.75, 5.0], 0.72), 0.08));
        // milk, with a drop at the end
        let m = cfg.pick(0.4, 0.5);
        o.push(add(l.vine(&[[0.0, -5.3, -0.95], [0.75 * s, -4.5, -1.1], [1.35 * s, -3.6, -1.5], [1.5 * s, -3.45, -2.2]], &[m, 1.2 * m, m, 1.15 * m]), 0.05));
    }
}

/// Two bee's wings a side, with veins on the front.
fn wings(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let t = cfg.pick(0.8, 1.05);
    let vein = cfg.pick(0.3, 0.42);
    for s in [-1.0, 1.0] {
        let x = |d: f64| X + d * s;
        let upper = ([x(1.2), 3.4, 9.2], [x(5.3), 4.5, 15.0], [0.7, 1.3, 1.9, 2.0, 1.3]);
        let lower = ([x(1.6), 3.3, 8.0], [x(5.9), 4.4, 9.2], [0.6, 1.0, 1.35, 1.4, 0.9]);
        for (a, b, hw) in [upper, lower] {
            let (a, b) = (at.at(V3(a)), at.at(V3(b)));
            let d = (b - a).unit();
            let n = v(0.12 * s, -1.0, 0.1).perp(d).unit();
            let side = n.cross(d);
            let pts: Vec<V3> = linspace(0.0, 1.0, 5).map(|u| a.lerp(b, u)).collect();
            o.push(add(Blade::new(&pts, &hw, t, n), 0.15));
            let front = n * (0.5 * t);
            for (u, w) in [(1.0, 0.75), (1.08, 0.0), (0.92, -0.75)] {
                let end = a.lerp(b, u) + side * (w * hw[3]) + front;
                o.push(add(vine(&[a + front, a.lerp(b, 0.5) + side * (0.45 * w * hw[2]) + front, end], &[vein]), 0.05));
            }
            // cross vein
            let m = a.lerp(b, 0.72) + front;
            o.push(add(Cone(m - side * (0.55 * hw[3]), m + side * (0.55 * hw[3]), vein, vein), 0.05));
        }
    }
}

/// The squirrel's tail: up behind the back and over to its right, with locks that lie along it.
fn tail(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let line = [[-1.5, 4.2, 1.6], [-2.0, 7.4, 3.0], [-2.4, 8.1, 8.5], [-2.8, 7.7, 14.0], [-4.0, 7.2, 18.3], [-6.4, 6.8, 19.9], [-8.0, 6.3, 18.4]];
    let radii = [1.3, 2.0, 2.4, 2.5, 2.2, 1.7, 0.8];
    o.push(add(at.vine(&line, &radii), 0.4));
    let p = spline(&line.map(|q| at.at(V3(q))), 6);
    let last = p.len() - 1;
    let mut g = Rng::new(SEED + 4);
    let end = cfg.pick(0.22, 0.45);
    let around = cfg.choose(10, 7);
    for i in (5..last).step_by(cfg.choose(3, 4)) {
        let u = i as f64 / last as f64 * (radii.len() - 1) as f64;
        let k = (u as usize).min(radii.len() - 2);
        let r = radii[k] + (radii[k + 1] - radii[k]) * (u - k as f64);
        let d = (p[(i + 1).min(last)] - p[i - 1]).unit();
        let m = basis(d, v(0.0, -1.0, 0.1));
        let turn = g.uniform(0.0, TAU);
        for j in 0..around {
            let (s, c) = (turn + TAU * j as f64 / around as f64).sin_cos();
            let out = m.0[0] * s + m.0[1] * c;
            let len = g.uniform(1.9, 2.7);
            let q = p[i] + out * (0.85 * r);
            o.push(add(vine(&[q, q + d * (0.5 * len) + out * (0.18 * r), q + d * len + out * (0.32 * r)], &[0.6, 0.52, end]), 0.12));
        }
    }
}

/// The ginger biscuit with its cracks and the bite, and the arms that hold it.
fn biscuit(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = biscuit_frame(at);
    let [r, t] = ROUND;
    o.push(add(hide(l.disc([0.0, 0.0, -t], [0.0, 0.0, t], r, r, 0.3), 0.9, 0.08, SEED + 5), 0.05));
    let w = cfg.pick(0.16, 0.24);
    let cracks: [&[[f64; 2]]; 4] = [
        &[[-2.6, 1.4], [-1.3, 0.9], [-0.5, 1.5], [0.4, 0.8]],
        &[[-1.3, 0.9], [-1.5, -0.3], [-0.6, -1.2], [-0.9, -2.6]],
        &[[0.4, 0.8], [0.5, -0.4], [1.6, -1.0], [2.0, -2.2]],
        &[[-0.6, -1.2], [0.5, -0.4]],
    ];
    for c in cracks {
        let line: Vec<[f64; 3]> = c.iter().map(|q| [q[0], q[1], t]).collect();
        o.push(sub(l.vine(&line, &[w]), 0.03));
    }
    for deg in [24.0_f64, 43.0, 62.0] {
        let (s, c) = deg.to_radians().sin_cos();
        o.push(sub(l.cone([3.35 * c, 3.35 * s, -1.6], [3.35 * c, 3.35 * s, 1.6], 0.85, 0.85), 0.04));
    }
    let f = cfg.pick(0.42, 0.52);
    for s in [-1.0, 1.0] {
        let (a, w) = (at.at(shoulder(s)), at.at(paw(s)));
        let (e, w) = two_bone(a, w, ARM[0], ARM[1], v(0.9 * s, 0.2, -0.5));
        o.push(add(Cone(a, e, 1.2, 0.95), 0.4));
        o.push(add(Cone(e, w, 0.95, 0.75), 0.2));
        o.push(add(Sphere(w, 1.0), 0.15));
        for y in [-1.05, -0.4, 0.25] {
            o.push(add(l.vine(&[[3.6 * s, y, 0.2], [3.4 * s, y, 0.95], [2.4 * s, 1.15 * y + 0.05, 0.9]], &[f]), 0.06));
        }
    }
}

/// Mug of milk with a dunked biscuit, a drip down its side and the handle toward the viewer.
fn mug(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(MUG), M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 6.2], 2.7, 2.9, 0.2), 0.06));
    for z in [1.1, 5.6] {
        o.push(add(Ring(l.p(0.0, 0.0, z), UP, 2.8, cfg.pick(0.35, 0.5)), 0.08));
    }
    let r = 2.95 - cfg.pick(0.8, 1.05);
    o.push(sub(l.disc([0.0, 0.0, 5.3], [0.0, 0.0, 7.5], r, r, 0.1), 0.06));
    // the dunked biscuit, and a ring in the milk round it
    let b = Local::new(l.p(-0.1, 0.2, 6.2), basis(v(0.35, -0.9, 0.25), UP), 1.0);
    o.push(add(b.disc([0.0, 0.0, -0.45], [0.0, 0.0, 0.45], 1.65, 1.65, 0.2), 0.12));
    for (x, y) in [(-0.6, 0.5), (0.5, 0.8), (0.1, -0.1)] {
        o.push(sub(b.sphere([x, y, 0.55], cfg.pick(0.24, 0.3)), 0.03));
    }
    let d = v(0.35, -0.94, 0.0);
    let q = |out: f64, z: f64| (d * out + UP * z).0;
    let h = cfg.pick(0.55, 0.65);
    o.push(add(l.vine(&[q(2.5, 4.9), q(3.9, 4.9), q(4.4, 3.6), q(3.8, 2.2), q(2.4, 1.9)], &[h]), 0.12));
    // milk has run over the rim
    let e = v(-0.62, -0.78, 0.0);
    let q = |out: f64, z: f64| (e * out + UP * z).0;
    let m = cfg.pick(0.42, 0.52);
    o.push(add(l.vine(&[q(2.2, 5.4), q(2.6, 6.2), q(3.0, 5.8), q(2.95, 4.4), q(2.85, 3.0)], &[m, 1.2 * m, 1.1 * m, m, 1.5 * m]), 0.08));
}

/// Landing net: pole, hoop and knotted mesh. The threads end where the creature has bitten its way out.
fn net(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(HOOP), basis(NET_FACE, UP), 1.0); // x across, y up, z out of its face
    let bar = cfg.pick(0.65, 0.7);
    o.push(add(Ring(l.c, l.dir(0.0, 0.0, 1.0), HOOP_R, bar), 0.1));
    let foot = l.p(0.0, -HOOP_R, 0.0);
    o.push(add(Cone(at.at(POLE), foot, 0.9, 0.75), 0.15));
    let d = (foot - at.at(POLE)).unit();
    o.push(add(Cone(foot - d * 2.2, foot, 1.0, 1.05), 0.12)); // ferrule
    for (i, z) in [2.6, 3.4, 4.2].into_iter().enumerate() {
        o.push(add(Ring(at.at(POLE) + d * (z + 4.0), d, 0.85 + 0.01 * i as f64, cfg.pick(0.3, 0.42)), 0.06)); // cord round the grip
    }

    let r = cfg.pick(0.36, 0.5);
    let [hx, hy, hole] = HOLE;
    let half = 0.5_f64.sqrt();
    let n = cfg.choose(5, 4);
    let pitch = 2.0 * HOOP_R / n as f64;
    for (dx, dy) in [(half, half), (half, -half)] {
        for i in 0..n {
            let off = pitch * (i as f64 + 0.5) - HOOP_R;
            let reach = (HOOP_R * HOOP_R - off * off).sqrt();
            // the mesh sags away from the viewer
            let q = |t: f64| {
                let (x, y) = (dx * t - dy * off, dy * t + dx * off);
                l.p(x, y, -1.3 * (1.0 - x.hypot(y).powi(2) / (HOOP_R * HOOP_R)))
            };
            // where the thread enters and leaves the hole
            let along = (hx * dx + hy * dy, hy * dx - hx * dy - off);
            let gap = (hole * hole - along.1 * along.1).max(0.0).sqrt();
            let runs = if gap > 0.0 { vec![(-reach, along.0 - gap), (along.0 + gap, reach)] } else { vec![(-reach, reach)] };
            for (a, b) in runs.into_iter().filter(|(a, b)| b - a > 0.3) {
                o.push(add(vine(&linspace(a, b, 5).map(q).collect::<Vec<_>>(), &[r]), 0.06));
            }
        }
    }
}

/// Crumbs, shingle of the lake shore and grass.
fn floor_things(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 6);
    for (x, y) in [(-1.6, -7.2), (0.4, -7.9), (-3.0, -8.4), (1.7, -6.6), (-0.8, -9.4), (-5.6, -6.8)] {
        let r = g.uniform(0.5, 0.75);
        o.push(add(hide(at.ell([x, y, 0.55], [r, 0.85 * r, 0.8 * r]), 0.4, 0.12, SEED + 7), 0.04));
    }
    for (x, y, r) in [(-8.6, -3.4, 1.5), (-9.4, -0.6, 1.1), (-7.2, -5.6, 0.95), (9.2, 1.0, 1.4), (7.4, 1.7, 0.9), (2.6, 9.4, 1.2)] {
        let turn = basis(UP, v(g.uniform(-1.0, 1.0), 1.0, 0.0));
        o.push(add(at.ell_r([x, y, 0.35], [r, 0.75 * r, 0.6 * r], turn), 0.06));
    }
    for (i, (x, y, z)) in [(-8.8, 3.0, 3.6), (9.6, 3.4, 3.0), (3.6, 7.6, 3.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at.p(x, y, 0.2), z, 5, SEED + 8 + i as u64));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, _) = base_dims(DIAM);
    let at = Local::new(UP * h, M3::ID, 1.0);
    let mut o = vec![floor(DIAM, soil(cfg, SEED))];
    floor_things(&mut o, &at, cfg);
    net(&mut o, &at, cfg);
    tail(&mut o, &at, cfg);
    body(&mut o, &at, cfg);
    wings(&mut o, &at, cfg);
    head(&mut o, &at, cfg);
    biscuit(&mut o, &at, cfg);
    mug(&mut o, &at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> Local {
        Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn paws_reach_the_biscuit() {
        for s in [-1.0, 1.0] {
            let far = (shoulder(s) - paw(s)).len();
            assert!(far < 0.98 * (ARM[0] + ARM[1]), "side {s}: {far:.2}");
        }
    }

    #[test]
    fn nothing_covers_the_eyes_the_bite_and_the_hole() {
        // seen from the front and a little above, by the parts that come before them
        let (o, at) = (parts(&Cfg::default()), world());
        let (l, b) = (head_frame(&at), biscuit_frame(&at));
        let n = Local::new(at.at(HOOP), basis(NET_FACE, UP), 1.0);
        let view = v(0.0, -0.94, 0.34).unit();
        let points = [l.p(-1.75, -3.6, 1.15), l.p(1.75, -3.6, 1.15), b.p(2.6, 1.8, 0.7), n.p(HOLE[0], HOLE[1], 0.0)];
        for (i, q) in points.into_iter().enumerate() {
            for t in linspace(0.3, 16.0, 90) {
                let near = o.iter().filter(|a| !a.cut).map(|a| a.prim.at(q + view * t)).fold(f64::INFINITY, f64::min);
                assert!(near > 0.0, "point {i} is covered {t:.1} mm before it");
            }
        }
    }

    #[test]
    fn net_stands_clear_of_wing_and_tail() {
        // of the hoop and the pole, only the foot may touch other parts
        let (cfg, at) = (Cfg { fdm: true, ..Cfg::default() }, world());
        let mut o = Vec::new();
        tail(&mut o, &at, &cfg);
        wings(&mut o, &at, &cfg);
        head(&mut o, &at, &cfg);
        let n = Local::new(at.at(HOOP), basis(NET_FACE, UP), 1.0);
        let foot = n.p(0.0, -HOOP_R, 0.0);
        let pole = linspace(0.1, 1.0, 40).map(|t| (at.at(POLE).lerp(foot, t), 1.05));
        let hoop = linspace(0.0, TAU, 80).map(|a| (n.p(HOOP_R * a.cos(), HOOP_R * a.sin(), 0.0), 0.7));
        for (p, r) in pole.chain(hoop) {
            let near = o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min) - r;
            assert!(near > 0.3, "{near:.2} mm at {p:?}");
        }
    }

    #[test]
    fn the_hoop_is_the_top() {
        let h = base_dims(DIAM).1;
        let n = Local::new(world().at(HOOP), basis(NET_FACE, UP), 1.0);
        assert!((n.p(0.0, HOOP_R, 0.0)[2] + 0.65 - h - TOP).abs() < 1e-6);
        // a tube along the diagonal has a larger box than body, so ask the parts themselves
        let o = parts(&Cfg::default());
        for x in linspace(-12.0, 12.0, 49) {
            for y in linspace(-12.0, 12.0, 49) {
                let p = v(x, y, h + TOP + 0.05);
                assert!(o.iter().filter(|a| !a.cut).all(|a| a.prim.at(p) > 0.0), "higher at {p:?}");
            }
        }
    }
}
