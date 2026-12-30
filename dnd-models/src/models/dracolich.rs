//! Dracolich (#1123), Huge, 50 mm base: it has been dead for six hundred years and has not missed a day at the hoard. The strongbox under its claw
//! is the last thing it still wants. The last knight who asked for it looks out between the ribs as from a cell.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::bones::{bone, plain_skull};
use crate::kits::folk::{curve, spline, Local};
use crate::kits::great_dragon::{adult_pose, crown, hoard};
use crate::kits::harness::sword;
use crate::kits::legends::{floor, on, TOP, WIDE};
use crate::kits::sculpt;
use crate::kits::temple_folk::paving;
use crate::kits::true_dragon::{claw, wing_posed, WingPose};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

/// The pose is the one of the living adult dragon; its bones are drawn at this scale.
const K: f64 = 1.2;
const BOX: V3 = on(-6.5, -11.8, 3.1);

fn big(q: V3) -> V3 {
    on(K * q[0], K * q[1], K * q[2])
}

/// Backbone from the skull to the tip of the tail, with the radii of the vertebrae.
fn backbone() -> (Vec<V3>, Vec<f64>) {
    let spine = adult_pose().spine;
    let p: Vec<V3> = spine.iter().map(|q| big(q.0 + UP * (0.25 * q.1))).collect();
    let line = spline(&p, 8);
    let last = spine.len() - 1;
    let r = (0..line.len()).map(|i| {
        let t = (i as f64 / 8.0).min(last as f64);
        let k = (t as usize).min(last - 1);
        let q = spine[k].1 + (spine[k + 1].1 - spine[k].1) * (t - k as f64);
        (0.42 * K * q).clamp(0.55, 1.6)
    });
    let r: Vec<f64> = r.collect();
    (line, r)
}

fn back(p: V3) -> V3 {
    // up on the trunk and the tail; to the rear on the neck
    UP.lerp(v(0.0, 1.0, 0.35), sculpt::step(24.0, 31.0, p[2]))
}

/// One vertebra after another: body, spine, two short wings.
fn vertebrae(cfg: &Cfg) -> Vec<Op> {
    let (p, r) = backbone();
    let least = cfg.pick(0.0, 0.1);
    let core: Vec<f64> = r.iter().map(|r| 0.72 * r + least).collect();
    let mut o = vec![add(curve(&p.iter().step_by(4).copied().chain([p[p.len() - 1]]).collect::<Vec<_>>(), &core.iter().step_by(4).copied().chain([core[core.len() - 1]]).collect::<Vec<_>>()), 0.0)];
    let mut run = 0.0;
    for i in 1..p.len() - 2 {
        run += (p[i] - p[i - 1]).len();
        let k = r[i];
        if run < 1.75 * k {
            continue;
        }
        run = 0.0;
        let d = (p[i + 1] - p[i - 1]).unit();
        let m = basis(d, back(p[i]));
        o.push(add(Ellipsoid(p[i], v(1.12 * k, 1.05 * k, 0.72 * k), m), 0.1));
        let h = 1.5 * k + 0.5;
        o.push(add(Cone(p[i] + m.0[1] * (0.5 * k), p[i] + m.0[1] * (k + h) + d * (0.45 * k), 0.5 * k, cfg.pick(0.24, 0.36)), 0.12));
        for s in [-1.0, 1.0] {
            o.push(add(Cone(p[i] + m.0[0] * (s * 0.6 * k), p[i] + (m.0[0] * s + m.0[1] * 0.3) * (1.75 * k), 0.42 * k, cfg.pick(0.26, 0.38)), 0.1));
        }
    }
    let (a, b) = (p[p.len() - 2], p[p.len() - 1]);
    o.extend(claw(cfg, b, (b - a).unit(), UP, 3.0, 0.7)); // sting of bone
    o
}

/// Ribs from the backbone to the breastbone, the hip, the shoulder blades.
fn cage(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let (p, _) = backbone();
    let at_y = |y: f64| *p.iter().filter(|q| q[2] > TOP + 12.0 && q[2] < TOP + 21.0).min_by(|a, b| (a[1] - y).abs().total_cmp(&(b[1] - y).abs())).expect("a trunk");
    let r = cfg.pick(0.52, 0.6);
    let keel = |y: f64| TOP + 11.4 - 0.10 * (y + 4.0);
    let n = 8;
    for i in 0..n {
        let y = -4.8 + 1.72 * f64::from(i);
        let a = at_y(y);
        let long = i < 6; // the last two end free
        let w = [3.9, 4.6, 4.9, 4.9, 4.7, 4.4, 4.0, 3.5][i as usize];
        for s in [-1.0, 1.0] {
            let mut q = vec![a, a + v(s * 0.62 * w, 0.2, -0.3), a + v(s * w, 0.5, -3.2)];
            if long {
                q.push(v(s * 0.72 * w, a[1] - 0.2, keel(y) + 1.5));
                q.push(v(0.0, a[1] - 0.6, keel(y)));
            } else {
                q.push(a + v(s * 0.92 * w, 0.4, -5.6));
            }
            o.push(add(curve(&q, &[1.15 * r, r, 0.95 * r, 0.9 * r, r]), 0.15));
        }
    }
    let b: Vec<V3> = linspace(-6.0, 4.4, 6).map(|y| v(0.0, y, keel(y))).collect();
    o.push(add(curve(&b, &[0.9, 1.1, 0.95, 0.7]), 0.2));
    let pose = adult_pose();
    let hip = at_y(8.2);
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        let h = pose.hind[i].joints[0];
        let e = big(v(s * h[0], h[1], h[2]));
        o.push(add(curve(&[hip, hip.lerp(e, 0.5) + v(s * 0.9, 0.4, 1.1), e], &[1.3, 1.6, 1.35]), 0.4));
        o.push(add(curve(&[e, e + v(-s * 1.0, 2.4, -1.4), v(0.0, e[1] + 3.0, e[2] - 1.0)], &[1.0, 0.75, 0.7]), 0.3));
        let f = pose.fore[i].joints[0];
        let e = big(v(s * f[0], f[1], f[2]));
        let t = at_y(-1.4) + v(s * 2.6, 0.6, 0.6);
        o.push(add(curve(&[e, e.lerp(t, 0.5) + v(s * 0.5, 0.0, 0.0), t, at_y(-1.0)], &[1.1, 1.3, 1.2, 0.8]), 0.3)); // shoulder blade
        o.push(add(curve(&[e, e + v(-s * 1.6, -1.6, -1.6), v(0.0, -5.6, keel(-5.6))], &[0.9, 0.6, 0.7]), 0.2)); // collar bone
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let pose = adult_pose();
    let mut o = Vec::new();
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        for (leg, size) in [(&pose.hind[i], 1.0), (&pose.fore[i], 0.88)] {
            let j = leg.joints.map(|q| big(v(s * q[0], q[1], q[2])));
            for k in 0..3 {
                let r = [0.95, 0.85, 0.75][k] * size;
                o.extend(bone(cfg, j[k], j[k + 1], r, 1.75 * r));
                o.push(add(Sphere(j[k + 1], 1.45 * r), 0.2));
            }
            // foot: a fan of toes, each of two bones and a claw; a curled one lies on the box
            let f = v(s * leg.toes[0], leg.toes[1], 0.0).unit();
            let side = f.cross(UP);
            let a = j[3];
            o.push(add(Sphere(a, 1.2 * size), 0.3));
            for t in [-1.0, -0.33, 0.33, 1.0] {
                let d = (f + side * (0.55 * t)).unit();
                let low = if leg.curl > 0.0 { -1.0 } else { -0.55 };
                let (b, c) = (a + d * (1.9 * size) + UP * (0.45 + 0.2 * low), a + d * (3.5 * size) + UP * low);
                o.push(add(curve(&[a, b, c], &[0.75 * size, 0.62 * size, 0.55 * size]), 0.15));
                o.push(add(Sphere(b, 0.78 * size), 0.1));
                o.extend(claw(cfg, c, d, -UP, 2.2 * size, 0.52 * size));
            }
            o.push(add(Cone(a, a - f * (1.6 * size) - UP * 0.4, 0.7 * size, cfg.pick(0.3, 0.42)), 0.15)); // spur
        }
    }
    o
}

/// Wings: bones of the living dragon's size, the skin in rags.
fn wings(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let mut holes = Vec::new();
    let mut rng = crate::rng::Rng::new(11231);
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        let pose = adult_pose();
        let w = &pose.wings[i];
        let k = |q: V3| q * K;
        let pose = WingPose { shoulder: k(w.shoulder), elbow: k(w.elbow), wrist: k(w.wrist), tips: w.tips.map(k), hint: w.hint, thumb: None, flank: w.flank.map(k) };
        o.extend(wing_posed(cfg, s, TOP, &pose));
        o.push(add(Ellipsoid(on(s * (pose.shoulder[0] + 0.2), pose.shoulder[1], pose.shoulder[2] - 0.4), v(1.5, 1.8, 1.7), M3::ID), 0.5));
        // holes between the fingers, away from the bones
        for n in 0..3 {
            for t in [0.36, 0.56, 0.76] {
                let e = pose.tips[n].lerp(pose.tips[n + 1], 0.5 + rng.uniform(-0.08, 0.08));
                let q = pose.wrist.lerp(e, t + rng.uniform(-0.05, 0.05));
                holes.push(sub(Ellipsoid(on(s * q[0], q[1], q[2]), v(0.9, 1.6, 1.0) * (0.55 + 0.75 * t), rot(0.0, 0.0, 30.0 * s)), 0.1));
            }
        }
        let c = (pose.elbow + pose.tips[3] + pose.flank[1]) / 3.0;
        for (x, y, z, r) in [(0.0, 0.0, 0.6, 1.25), (0.2, 2.2, -0.6, 0.9), (-0.2, -1.2, -1.8, 0.85)] {
            holes.push(sub(Sphere(on(s * (c[0] + x), c[1] + y, c[2] + z), r), 0.1));
        }
    }
    o.extend(holes);
    o
}

/// Skull with open jaws, embers in the sockets, horns, a crown it does not take off.
fn skull(cfg: &Cfg) -> Vec<Op> {
    let (c, [pitch, yaw], _) = adult_pose().head;
    let l = Local(big(c) + UP * 0.6, rot(pitch, 0.0, yaw), 1.25);
    let (p, _) = backbone();
    let mut o = vec![
        add(Cone(p[0], l.p(0.0, 1.0, -0.2), 1.15, 1.5), 0.3),
        add(l.ell([0.0, 0.0, 0.5], [2.0, 2.2, 1.7]), 0.2),
        add(l.ell([0.0, -3.0, 0.1], [1.45, 3.0, 1.05]), 0.6),
        add(l.ell([0.0, -5.4, 0.1], [1.15, 1.2, 0.95]), 0.4),
        add(l.tube(&[[0.0, 0.0, 2.1], [0.0, -2.4, 1.3], [0.0, -5.6, 1.1]], &[0.45, 0.42, 0.3]), 0.3),
        sub(l.ell([0.0, -3.0, -1.25], [0.9, 3.4, 0.75]), 0.15), // palate
    ];
    let jaw = |x: f64, d: f64, z: f64| { let (n, k) = 27f64.to_radians().sin_cos(); [x, 0.1 - d * k + z * n, -1.1 - d * n + z * k] };
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.7, 0.4, 0.4], [s * 1.75, 0.3, -0.5], jaw(s * 1.45, 0.4, 0.0), jaw(s * 1.1, 3.0, 0.0), jaw(s * 0.4, 5.8, 0.2)], &[0.6, 0.62, 0.62, 0.55, 0.5]), 0.2));
        o.push(add(l.ell([s * 1.55, -1.1, -0.1], [0.55, 1.4, 0.45]), 0.2)); // cheekbone
        o.push(sub(l.sphere([s * 1.35, -1.35, 0.95], 0.85), 0.12)); // socket
        o.push(add(l.sphere([s * 0.95, -1.35, 0.95], cfg.pick(0.52, 0.6)), 0.05)); // ember
        o.push(add(l.tube(&[[s * 0.7, -2.4, 1.35], [s * 1.35, -1.5, 1.95], [s * 1.8, -0.2, 1.7]], &[0.42, 0.48, 0.42]), 0.12)); // brow
        o.push(sub(l.ell([s * 0.6, -5.7, 0.85], [0.3, 0.55, 0.35]), 0.08));
        // teeth of both jaws
        for i in 0..5 {
            let t = f64::from(i) / 4.0;
            let (x, y) = (s * (1.15 - 0.35 * t), -2.0 - 3.8 * t);
            let h = [0.8, 0.95, 0.75, 1.2, 0.9][i as usize];
            o.push(add(l.cone([x, y, -0.45], [x * 1.02, y + 0.1, -0.6 - h], cfg.pick(0.3, 0.42), cfg.pick(0.13, 0.27)), 0.06));
            let (a, b) = (jaw(s * (1.15 - 0.16 * f64::from(i)), 2.4 + 0.75 * f64::from(i), 0.2), jaw(s * (1.17 - 0.16 * f64::from(i)), 2.4 + 0.75 * f64::from(i), 1.15));
            o.push(add(l.cone(a, b, cfg.pick(0.28, 0.4), cfg.pick(0.13, 0.27)), 0.06));
        }
        // horns: a long pair, two short ones on the cheek
        o.push(add(l.tube(&[[s * 1.0, 0.9, 1.4], [s * 1.8, 3.0, 2.6], [s * 2.2, 5.2, 2.7], [s * 2.0, 7.2, 3.8]], &[0.85, 0.72, 0.5, cfg.pick(0.16, 0.3)]), 0.15));
        for (y, z, h) in [(0.8, -0.3, 1.9), (0.3, -1.0, 1.4)] {
            o.push(add(l.cone([s * 1.7, y, z], [s * 2.3, y + h, z - 0.2], 0.48, cfg.pick(0.16, 0.3)), 0.1));
        }
    }
    o.push(add(l.tube(&[jaw(-0.45, 5.7, 0.1), jaw(0.0, 6.2, 0.1), jaw(0.45, 5.7, 0.1)], &[0.5]), 0.1));
    o.extend(crown(cfg, &Local(l.p(0.0, 0.5, 1.75), l.r * rot(8.0, -9.0, 0.0), l.s), 1.5));
    o
}

/// The knight inside the ribs: skull at the gap, both hands on the bars.
fn prisoner(cfg: &Cfg) -> Vec<Op> {
    let c = on(2.5, -2.0, 14.4);
    let m = rot(0.0, 10.0, 62.0);
    let mut o = plain_skull(cfg, c, m, 0.62, None);
    let r = cfg.pick(0.4, 0.5);
    let l = Local(c, m, 1.0);
    let hip = on(0.0, 0.2, 9.8);
    o.push(add(curve(&[l.p(0.0, 0.3, -0.9), l.p(0.0, 1.2, -2.6), hip], &[0.5, 0.55, 0.7]), 0.1));
    for s in [-1.0, 1.0] {
        let (sh, e, h) = (l.p(s * 0.9, 1.3, -1.9), l.p(s * 1.9, 0.5, -3.1), l.p(s * 1.9, -1.9, -1.2));
        o.push(add(Cone(l.p(0.0, 1.1, -2.1), sh, r, r), 0.08));
        o.push(add(Cone(sh, e, r, r), 0.05));
        o.push(add(Cone(e, h, r, 0.9 * r), 0.05));
        o.push(add(Sphere(h, 0.7), 0.1));
    }
    o.push(add(Ellipsoid(hip, v(1.2, 1.0, 0.8), M3::ID), 0.3));
    o
}

/// Coins, the strongbox, a chalice, the knight's sword and shield, all in their places.
fn treasure(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, paving(cfg, 7.0, 11232))];
    for (i, (x, y, a, b, h)) in [(-9.0, -12.6, 8.4, 6.4, 2.0), (3.4, -14.6, 7.0, 4.8, 2.4), (11.6, 1.6, 6.0, 7.6, 2.0), (-10.6, 5.6, 6.6, 7.4, 2.2), (1.6, 0.6, 6.2, 8.0, 1.5)].into_iter().enumerate() {
        o.extend(hoard(cfg, on(x, y, 0.2), v(a, b, h), cfg.choose(46, 26), 11240 + i as u64));
    }
    // the strongbox: bands, a lid, a lock, and a gem that glows through the grille
    let l = Local(BOX, rot(0.0, 0.0, 10.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, -0.4], [3.4, 2.5, 2.4], 0.2), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 1.7], [3.7, 2.8, 0.75], 0.25), 0.05));
    for x in [-2.4, 2.4] {
        o.push(add(l.cuboid([x, 0.0, -0.1], [0.5, 2.85, 2.65], 0.12), 0.04));
        for z in [-1.6, 0.0, 1.7] {
            o.push(add(l.sphere([x, -2.85, z], cfg.pick(0.38, 0.5)), 0.04));
        }
    }
    o.push(add(l.cuboid([0.0, -2.5, -0.3], [1.35, 0.45, 1.3], 0.15), 0.05));
    o.push(sub(l.sphere([0.0, -2.95, 0.05], 0.42), 0.04));
    o.push(sub(l.cone([0.0, -2.95, 0.0], [0.0, -2.95, -0.75], 0.2, 0.3), 0.04));
    // shield with a bite out of it, sword, chalice
    let q = Local(on(7.6, -15.2, 3.4), rot(-32.0, 0.0, 24.0), 1.0);
    o.push(add(q.disc([0.0, 0.35, 0.0], [0.0, -0.35, 0.0], 3.6, 3.5, 0.15), 0.06));
    o.push(add(Ring(q.p(0.0, -0.3, 0.0), q.dir(0.0, 1.0, 0.0), 3.3, cfg.pick(0.4, 0.5)), 0.06));
    o.push(add(q.ell([0.0, -0.4, 0.0], [1.1, 0.8, 1.1]), 0.1));
    for (x, z) in [(3.5, 1.6), (3.0, 2.8), (3.9, 0.3)] {
        o.push(sub(q.ell([x, 0.0, z], [0.85, 1.6, 0.85]), 0.08));
    }
    o.push(add(Cuboid(q.p(0.0, 1.4, -1.6), v(1.8, 1.4, 1.2), 0.2, q.r), 0.2));
    o.extend(sword(cfg, on(1.0, -16.4, 8.8), v(0.1, 0.1, -1.0), v(0.2, -1.0, 0.0), 1.3, [7.0, 0.95], 2.1));
    let g = Local(on(-14.8, -9.6, 1.1), rot(5.0, 6.0, 0.0), 1.4);
    o.extend(crate::kits::vampires::goblet(cfg, &g));
    o
}

/// All but the wings.
fn bones(cfg: &Cfg) -> Vec<Op> {
    [vertebrae(cfg), cage(cfg), prisoner(cfg), legs(cfg), skull(cfg)].into_iter().flatten().collect()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    // the holes in the wings are cut before there are bones they could hit
    let mut o = treasure(cfg);
    o.extend(wings(cfg));
    o.extend(bones(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = big(adult_pose().head.0)[2] + 3.6 - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("head_top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The skin of the wings is slow to sample; of them only the arm bones and the muscles at the shoulders are checked.
    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, |cfg| {
            let mut o = treasure(cfg);
            o.extend(bones(cfg));
            let mut w: Vec<_> = wings(cfg).into_iter().filter(|q| !q.cut).collect();
            let half = w.len() / 2;
            o.push(w.swap_remove(half));
            o.push(w.swap_remove(0));
            o
        });
    }

    /// The raised forefoot lies on the box.
    #[test]
    fn claw_is_on_the_box() {
        let q = adult_pose().fore[0].joints[3];
        let a = big(v(-q[0], q[1], q[2]));
        let gap = a[2] - (BOX[2] + 2.45);
        assert!((0.0..2.2).contains(&gap), "{gap}");
        assert!((a[0] - BOX[0]).abs() < 3.4 && (a[1] - BOX[1]).abs() < 2.8, "{a:?}");
    }
}
