//! Fish Smoker (#1786), Medium NPC, 25 mm base: she counts the fish on the pole over her shoulder, but the smoke of the
//! firepot has shut her eyes. On the end of the pole sits a gull with one fish that will be missing.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{boot_leg, circle, coat, fur, hem_fur, sleeve, woman, Eyes};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of the trodden snow and of the log over the base top.
const SNOW: f64 = 0.7;
const LOG: f64 = 1.75;

// ---------------------------------------------------------------- frames

/// The scene as she stands in it: -Y ahead of her, x > 0 her left; turned toward the left end of the base.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 38.0), 1.0)
}
/// Trunk from the pelvis up.
fn trunk() -> Local {
    let g = scene();
    Local(g.p(-0.1, 1.2, 10.2), g.r * rot(3.0, 0.0, 0.0), 1.0)
}
/// Head, turned away from the smoke toward the fish.
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.2, -0.5, 11.4), scene().r * rot(0.0, 0.0, -26.0) * rot(-5.0, 6.0, 0.0), 1.02)
}
/// Direction of the pole, forward, and the point s mm ahead of her shoulder.
fn along() -> V3 {
    scene().dir(0.0, -1.0, -0.14)
}
fn pole(s: f64) -> V3 {
    trunk().p(-3.1, 0.1, 8.75) + along() * s
}
/// Middle of the firepot in the scene.
const POT: (f64, f64) = (0.3, -8.0);
/// The rake: foot and the hand that holds it, in the scene.
const RAKE: ([f64; 3], [f64; 3]) = ([4.0, -7.4, 1.2], [3.7, -4.6, 12.4]);

// ---------------------------------------------------------------- base

fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1786), Noise2::new(0.8, 1787));
    let fine = cfg.pick(0.07, 0.03);
    let g = scene();
    ground(base_dims(DIAM).2, 1.4, move |x, y| {
        let q = g.r.inv(v(x, y, 0.0));
        // melted round the pot
        let melt = (1.0 - ((q[0] - POT.0).hypot(q[1] - POT.1) - 2.4) / 1.3).clamp(0.0, 1.0);
        SNOW + 0.2 * big.at(x, y) + fine * small.at(x, y) - 0.45 * melt
    })
}

/// Split log, the flat side up, bark below, year rings on the ends.
fn log(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(g.p(1.7, -1.9, LOG), g.r, 1.0);
    let bark = cfg.pick(0.1, 0.06);
    let half = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let a = q[1].atan2(-q[2]);
        let r = q[1].hypot(q[2]) - 2.2 - bark * (9.0 * a + 0.8 * (1.7 * q[0]).sin()).cos();
        let wear = 0.18 * (-(q[0] / 1.4).powi(2)).exp();
        r.max(q[2] + wear).max(q[0].abs() - 3.1) * 0.85
    };
    let e = g.r.extent(v(3.3, 2.5, 2.5));
    let mut o = vec![add(Func(half, l.c - e, l.c + e), 0.08)];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for r in [0.6, 1.1, 1.6] {
                let ring: Vec<[f64; 3]> = linspace(-80.0, 80.0, 9).map(|a: f64| [s * 3.12, r * a.to_radians().sin(), -r * a.to_radians().cos()]).collect();
                o.push(sub(l.tube(&ring, &[0.09]), 0.03));
            }
        }
    }
    o
}

/// The firepot on three feet with its embers, and the smoke that climbs to her face.
fn firepot(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let c = |x: f64, y: f64, z: f64| g.p(POT.0 + x, POT.1 + y, z);
    let mut o = vec![
        add(Ellipsoid(c(0.0, 0.0, 2.2), v(2.35, 2.35, 1.85), M3::ID), 0.05),
        add(Cone(c(0.0, 0.0, 0.2), c(0.0, 0.0, 1.0), 1.7, 1.5), 0.3),
        sub(Ellipsoid(c(0.0, 0.0, 4.1), v(1.75, 1.75, 1.35), M3::ID), 0.05),
        add(hoop(c(0.0, 0.0, 3.55), UP, 1.95, cfg.pick(0.38, 0.5)), 0.08),
    ];
    for a in round(6, 0.3) {
        // draft holes
        o.push(sub(Sphere(c(2.35 * a.sin(), -2.35 * a.cos(), 2.1), cfg.pick(0.38, 0.5)), 0.06));
    }
    for (i, a) in round(6, 0.0).enumerate() {
        o.push(add(Cuboid(c(1.0 * a.sin(), -1.0 * a.cos(), 3.05), v(0.62, 0.5, 0.45), 0.15, rot(18.0, 12.0 * i as f64, 50.0 * i as f64)), 0.05));
    }
    let path = [c(0.0, 0.0, 2.8), c(-0.3, 0.4, 5.5), c(0.6, 1.4, 8.8), c(-0.2, 1.7, 12.0), c(0.4, 2.5, 15.0), c(-0.1, 2.8, 17.6), c(0.6, 3.3, 19.4), c(1.4, 3.0, 19.9)];
    o.push(add(curve(&path, &[1.45, 1.05, 0.95, 0.95, 0.8, 0.7, 0.55, cfg.pick(0.38, 0.5)]), 0.2));
    // billows, turning round the column
    let q = spline(&path, 4);
    for (i, p) in q.iter().enumerate().skip(1).step_by(2).take(11) {
        let t = i as f64 / q.len() as f64;
        let a = 2.2 * i as f64;
        let r = 1.05 - 0.6 * t;
        o.push(add(Sphere(*p + (g.dir(1.0, 0.0, 0.0) * a.cos() + g.dir(0.0, 1.0, 0.0) * a.sin()) * (0.75 * r), r), 0.18));
    }
    o
}

/// Fire rake: a bar with teeth on a long handle, in the embers she has drawn out of the pot.
fn rake(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let (a, c) = (g.p(RAKE.0[0], RAKE.0[1], RAKE.0[2]), g.p(RAKE.1[0], RAKE.1[1], RAKE.1[2]));
    let d = (c - a).unit();
    let r = cfg.r_haft(0.47);
    let x = g.dir(1.0, 0.0, 0.0);
    let mut o = vec![
        add(rod(a, c + d * 4.2, r), 0.08),
        add(Sphere(c + d * 4.3, 0.62), 0.08),
        add(rod(a - x * 1.35, a + x * 1.35, cfg.pick(0.42, 0.52)), 0.08),
        add(Cone(a, a + d * 1.3, 0.68, r), 0.1),
    ];
    for i in cfg.choose(vec![-1.25, -0.42, 0.42, 1.25], vec![-1.2, 0.0, 1.2]) {
        o.push(add(Cone(a + x * i, a + x * i - UP * 1.3, 0.38, cfg.pick(0.3, 0.5)), 0.06));
    }
    for (dx, dy, s) in [(-0.9, -0.9, 0.55), (0.2, -1.2, 0.62), (1.1, -0.8, 0.5), (0.7, 0.9, 0.5), (-0.3, 0.9, 0.45)] {
        o.push(add(Cuboid(g.p(RAKE.0[0] + dx, RAKE.0[1] + dy, 0.75), v(s, 0.8 * s, 0.7 * s), 0.14, rot(20.0 * dx, 15.0, 70.0 * dy)), 0.08));
    }
    o
}

// ---------------------------------------------------------------- pole, fish and gull

/// Half of a split fish hanging from its tail at `root`, the flesh toward `out`, its middle `off` mm out.
fn fillet(cfg: &Cfg, root: V3, out: V3, off: f64) -> Vec<Op> {
    let l = Local(root, basis(UP, out), 1.0);
    let (th, len, wide) = (cfg.pick(0.44, 0.56), 2.5, 0.98);
    let mid = -3.5;
    let mut o = vec![
        add(l.ell([0.0, off, mid], [wide, th, len]), 0.08),
        add(l.cone([0.0, 0.8 * off, -1.5], [0.0, 0.0, 0.0], 0.48, cfg.pick(0.4, 0.5)), 0.15),
        add(l.ell([0.0, -0.05, 0.25], [0.78, cfg.pick(0.34, 0.5), 0.48]), 0.1),
    ];
    if !cfg.fdm {
        // backbone and the cuts across the flesh
        let y = |x: f64, z: f64| off + th * (1.0 - (x / wide).powi(2) - ((z - mid) / len).powi(2)).max(0.0).sqrt();
        o.push(sub(l.tube(&linspace(mid - 2.1, mid + 2.1, 7).map(|z| [0.0, y(0.0, z), z]).collect::<Vec<_>>(), &[0.1]), 0.03));
        for z in linspace(mid - 1.4, mid + 1.5, 5) {
            for s in [-1.0, 1.0] {
                o.push(sub(l.tube(&[[s * 0.12, y(0.12, z), z], [s * 0.62, y(0.62, z + 0.3), z + 0.3]], &[0.08]), 0.03));
            }
        }
    }
    o
}

fn catch(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let r = cfg.pick(0.52, 0.56);
    let mut o = vec![add(rod(pole(-10.9), pole(11.3), r), 0.06)];
    // knots of the wood
    for s in [-6.9, 1.9, 6.1] {
        o.push(add(Ellipsoid(pole(s), v(0.68, 0.68, 0.5), basis(along(), UP)), 0.1));
    }
    let side = g.dir(1.0, 0.0, 0.0);
    // each pair is tied by the tails and hangs over the pole
    for s in [-3.1, 7.5, 9.8] {
        for t in [-1.0, 1.0] {
            o.extend(fillet(cfg, pole(s) + side * (t * 0.35) + UP * 0.55, side * t, 0.42));
        }
        o.push(add(hoop(pole(s) + UP * 0.35, along(), 0.55, cfg.pick(0.26, 0.4)), 0.05));
    }
    // the gull on the end, behind her back
    let l = Local(pole(-8.1) + UP * 0.42, g.r * rot(8.0, 0.0, -7.0), 0.95);
    o.extend(gull(cfg, &l, false));
    for s in [-1.0, 1.0] {
        // webbed feet over the pole
        o.push(add(l.ell_r([s * 0.45, -0.75, -0.1], [0.42, 0.62, 0.36], rot(0.0, s * 20.0, 0.0)), 0.08));
    }
    o.extend(fillet(cfg, l.p(0.0, -2.8, 2.05), side * -1.0, 0.85));
    o
}

// ---------------------------------------------------------------- the woman

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t) = (scene(), trunk());
    let mut o = Vec::new();
    for (s, foot, turn, seed) in [(-1.0, [-1.8, 2.8, SNOW + 1.05], -20.0, 61), (1.0, [1.6, -1.0, LOG + 1.05], 8.0, 62)] {
        let fwd = g.r * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        o.extend(boot_leg(cfg, g.p(1.3 * s - 0.1, 1.2, 9.8), g.p(foot[0], foot[1], foot[2]), fwd, fwd + g.dir(0.25 * s, 0.0, 0.0), seed));
    }
    let c = coat(t, -4.4, 1.35, 0.0);
    let l = head_frame();
    let mut trim = hem_fur(cfg, &c, 63);
    // apron of hide, scorched at the edge, and its cord
    let edge: Vec<(f64, f64)> = vec![(-58.0, 0.9), (-55.0, -1.4), (-46.0, -3.0), (-24.0, -3.45), (0.0, -3.2), (24.0, -3.5), (46.0, -3.0), (55.0, -1.4), (58.0, 0.9)];
    trim.push(add(curve(&c.line(&edge, 0.05), &[cfg.pick(0.32, 0.46)]), 0.1));
    if !cfg.fdm {
        let seam: Vec<(f64, f64)> = edge.iter().map(|&(a, z)| (a * 0.86, z + 0.55 * f64::from(z < 0.0))).collect();
        trim.push(sub(curve(&c.line(&seam, 0.02), &[0.1]), 0.04));
    }
    trim.push(add(c.band(0.0, 360.0, 1.15, 0.12, cfg.pick(0.42, 0.52)), 0.12));
    let k = c.on(-20.0, 1.15, 0.45).0;
    trim.push(add(Sphere(k, 0.7), 0.08));
    for (a, z) in [(-30.0, -1.7), (-14.0, -2.1)] {
        trim.push(add(curve(&[k, c.on(0.5 * (a - 20.0), 0.0, 0.4).0, c.on(a, z, 0.3).0], &[cfg.pick(0.34, 0.5)]), 0.06));
    }
    // toggles down the front
    trim.push(sub(curve(&c.line(&[(0.0, 8.2), (0.0, 5.0), (0.0, 2.0)], 0.06), &[cfg.pick(0.14, 0.2)]), 0.06));
    for z in [3.1, 4.8, 6.4] {
        let (q, n) = c.on(0.0, z, 0.22);
        let w = n.cross(UP).unit() * 0.65;
        trim.push(add(Cone(q - w, q + w, cfg.pick(0.3, 0.48), cfg.pick(0.3, 0.48)), 0.05));
    }
    // collar
    let (p, x) = circle(t.p(0.0, 0.15, 8.55), t.r, 1.85, 1.75);
    trim.extend(fur(cfg, &p, &x, 0.62, 0.8, UP * -0.5, 64));
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.45, 1.25), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 7.0], [2.5, 0.1, 7.0], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    let d = (g.p(RAKE.1[0], RAKE.1[1], RAKE.1[2]) - g.p(RAKE.0[0], RAKE.0[1], RAKE.0[2])).unit();
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.9), pole(4.9), along(), 0.52, g.dir(-0.5, 0.1, -1.0), true, 65));
    o.extend(sleeve(cfg, 1.0, t.p(3.0, 0.1, 6.9), g.p(RAKE.1[0], RAKE.1[1], RAKE.1[2]), d, cfg.r_haft(0.47), g.dir(0.8, 0.5, -0.6), true, 66));
    o
}

/// Eyes shut tight, soot on the cheeks, a headscarf knotted at the nape.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.5, -1.98, -1.46], [-0.2, -2.1, -1.33], [0.15, -2.11, -1.33], [0.5, -1.96, -1.5]];
    let mut o = woman(cfg, &l, Eyes::Squeezed, [(0.42, 0.1), (0.42, 0.1)], &mouth);
    if !cfg.fdm {
        // three sooty fingers on each cheek
        for s in [-1.0, 1.0] {
            for i in 0..3 {
                let z = -0.55 - 0.3 * i as f64;
                o.push(sub(l.tube(&[[s * 0.78, -1.97, z - 0.05], [s * 1.12, -1.92, z], [s * 1.42, -1.72, z + 0.1]], &[0.1, 0.12, 0.08]), 0.04));
            }
        }
    }
    // hair at the temples, the scarf with its rolled edge
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.3, -1.45, 1.55], [s * 1.0, -1.45, 1.2], [s * 1.55, -1.05, 0.35], [s * 1.62, -0.75, -0.75]], &[cfg.pick(0.32, 0.45)]), 0.12));
        let edge = [[0.0, -1.4, 1.85], [s * 1.05, -1.2, 1.6], [s * 1.8, -0.6, 0.6], [s * 1.95, 0.35, -0.6], [s * 1.25, 1.75, -1.35], [0.0, 2.55, -1.45]];
        o.push(add(l.tube(&edge, &[cfg.pick(0.36, 0.48)]), 0.12));
        // ends of the knot
        let end = [[s * 0.2, 2.75, -1.5], [s * 0.75, 3.15, -2.1], [s * 0.95, 3.1, -3.1]];
        o.push(add(l.tube(&end, &[cfg.pick(0.4, 0.5), 0.6, cfg.pick(0.36, 0.5)]), 0.1));
        // folds running back to the knot
        o.push(sub(l.tube(&[[s * 0.9, -0.4, 2.35], [s * 1.35, 1.0, 1.45], [s * 0.7, 2.2, -0.4]], &[cfg.pick(0.13, 0.18)]), 0.15));
    }
    o.push(add(l.ell([0.0, 0.35, 0.9], [2.0, 2.05, 1.68]), 0.1));
    o.push(add(l.ell([0.0, 0.8, -0.1], [1.98, 1.85, 1.85]), 0.2));
    o.push(add(l.sphere([0.0, 2.75, -1.45], 0.68), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(log(cfg));
    ops.extend(firepot(cfg));
    ops.extend(rake(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(catch(cfg));
    let crown = head_frame().p(0.0, 0.2, 2.58)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
