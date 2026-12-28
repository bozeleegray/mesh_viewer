//! Giant Weasel (#2138), Medium, 25 mm base: the weasel of the bestiaries, the one animal that can kill a cockatrice. It
//! arches over a young one with its jaws on the throat and a paw on the breast; the serpent tail winds round its waist.
//! Base: earth with rue, the herb that protects it, and a mouse the cockatrice has turned to stone.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{basis, interp, rot, smoothstep, tangents, v, M3, UP, V3};
use crate::kits::common::arclen;
use crate::kits::foliage::scatter;
use crate::kits::fur::{catmull, frame_at, patch, weight, Cap, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::parts::{membrane, polyline, tapered, trim, Panel};
use crate::kits::place::{facing, Local};
use crate::kits::sculpt::Boulder;
use crate::kits::serpent::Serpent;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 2138;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// How wide the weasel's jaws are open, in degrees.
const GAPE: f64 = 40.0;

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn weasel_head() -> Local {
    Local::new(above(0.3, -4.5, 8.3), rot(33.0, 0.0, 0.0) * rot(0.0, 9.0, 6.0), 1.0)
}

/// Where the jaws hold the cockatrice's neck.
fn bite() -> V3 {
    weasel_head().p(0.0, -2.75, -1.35)
}

// ------------------------------------------------------------------ weasel

/// The spine from nape to rump, and on into the tail.
fn spine() -> [V3; 13] {
    [
        weasel_head().p(0.0, 1.5, 0.0),
        above(0.0, -1.7, 9.0),
        above(0.0, 0.3, 8.7),
        above(0.4, 2.3, 9.0),
        above(0.9, 4.3, 8.3),
        above(1.3, 6.0, 6.2),
        above(1.7, 7.4, 4.2),
        above(3.0, 8.9, 2.4),
        above(5.4, 8.8, 1.6),
        above(7.9, 6.9, 1.5),
        above(9.3, 4.6, 2.2),
        above(9.8, 2.8, 4.2),
        above(9.6, 2.0, 6.8),
    ]
}

/// Half width and half height of the body at u along the spine.
fn trunk(u: f64) -> (f64, f64) {
    const U: [f64; 13] = [0.0, 0.08, 0.16, 0.25, 0.35, 0.44, 0.5, 0.55, 0.62, 0.72, 0.85, 0.95, 1.0];
    (
        interp(u, &U, &[1.7, 1.8, 2.05, 2.0, 1.8, 1.95, 1.75, 1.15, 0.95, 1.0, 1.0, 0.7, 0.35]),
        interp(u, &U, &[1.6, 1.9, 2.3, 2.1, 1.85, 2.1, 1.8, 1.15, 0.95, 1.0, 1.0, 0.7, 0.35]),
    )
}

/// Lower jaw, swung down about its hinge.
fn jaw(l: &Local) -> Local {
    Local::new(l.p(0.0, -0.35, -0.75), l.r * rot(GAPE, 0.0, 0.0), l.s)
}

/// Long flat skull, full cheeks, short muzzle and open jaw.
fn head_mass(l: &Local) -> Vec<Op> {
    let j = jaw(l);
    let mut ops = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.85, 2.15, 1.4]), 0.9),
        add(l.ell([0.0, -1.5, 0.05], [1.3, 1.5, 0.95]), 0.6),
        add(l.cone([0.0, -1.5, -0.1], [0.0, -3.3, -0.3], 1.0, 0.68), 0.5),
        add(l.ell([0.0, -3.2, -0.35], [0.85, 0.8, 0.55]), 0.3),
    ];
    for x in SIDES {
        ops.push(add(l.ell([x * 1.15, -0.1, -0.5], [0.95, 1.45, 0.95]), 0.6));
        ops.push(add(l.ell([x * 0.42, -3.1, -0.42], [0.52, 0.72, 0.46]), 0.2)); // whisker pad
    }
    ops.push(sub(Ellipsoid(l.p(0.0, -2.6, -1.1), v(0.95, 1.9, 0.5), l.r * rot(GAPE * 0.35, 0.0, 0.0)), 0.12));
    ops.push(add(j.cone([0.0, 0.0, -0.35], [0.0, -2.65, -0.3], 0.8, 0.52), 0.3));
    ops.push(add(j.ell([0.0, -2.65, -0.25], [0.55, 0.5, 0.42]), 0.2));
    ops.push(sub(j.ell([0.0, -1.5, 0.22], [0.4, 1.4, 0.28]), 0.1));
    ops
}

/// Eyes, ears, nose, teeth and whiskers.
fn head_features(cfg: &Cfg, f: &mut Field, l: &Local) {
    let j = jaw(l);
    f.add(l.ell([0.0, -3.98, -0.12], [0.5, 0.34, 0.36]), 0.06);
    for x in SIDES {
        if !cfg.fdm {
            f.sub(l.ell_r([x * 0.24, -4.3, -0.12], [0.12, 0.22, 0.13], rot(0.0, 0.0, x * 25.0)), 0.03);
            f.sub(tapered(&[l.p(0.0, -4.35, -0.35), l.p(0.0, -4.1, -0.75)], &[0.08, 0.08], 3), 0.03);
        }
        // bright eye under a scowling lid
        let o = l.dir(x * 0.72, -0.55, 0.6);
        if let Some(e) = f.surface_point(l.p(x * 0.25, -1.55, 0.0), o, 4.0) {
            // the lids are caps of a slightly larger ball, the upper one low toward the nose
            let fore = l.dir(0.0, -1.0, 0.0).perp(o);
            let over = o.cross(fore) * -x;
            let c = e - o * 0.27;
            f.add(Sphere(c, 0.56), 0.02);
            f.sub(Sphere(c + (o + fore * 0.25).unit() * 0.6, 0.17), 0.02);
            for (n, from) in [((over + fore * 0.3).unit(), 0.42), (-over, 0.42)] {
                let cap = move |p: V3| ((p - c).len() - 0.72).max(from - (p - c).dot(n));
                f.add(Func(cap, c - V3::splat(0.75), c + V3::splat(0.75)), 0.07);
            }
        }
        // small round ear, laid back
        let m = rot(-24.0, x * 34.0, x * 24.0);
        if let Some(e) = f.surface_point(l.p(x * 0.7, 0.85, 0.0), l.dir(x * 0.85, 0.12, 0.6), 4.0) {
            let c = e + l.dir(x * 0.6, 0.2, 0.75) * 0.3;
            f.add(Ellipsoid(c, v(0.78, cfg.pick(0.42, 0.6), 0.82), l.r * m), 0.2);
            f.sub(Ellipsoid(c + l.r * m * v(0.0, -cfg.pick(0.46, 0.66), 0.08), v(0.5, 0.28, 0.54), l.r * m), 0.06);
        }
        // lips drawn up, teeth in the neck
        f.add(tapered(&[l.p(x * 1.15, -1.0, -0.8), l.p(x * 0.95, -2.1, -0.6), l.p(x * 0.72, -3.1, -0.62), l.p(x * 0.25, -3.85, -0.6)], &[0.28, 0.28, 0.28, 0.24], 6), 0.1);
        f.add(tapered(&[j.p(x * 0.78, -0.6, 0.0), j.p(x * 0.55, -1.7, 0.0), j.p(x * 0.36, -2.6, 0.02)], &[0.28, 0.27, 0.27], 6), 0.1);
        let r = |r: f64| cfg.r_feature(r);
        f.add(tapered(&[l.p(x * 0.55, -3.3, -0.6), l.p(x * 0.57, -3.42, -1.15), l.p(x * 0.5, -3.25, -1.7)], &[r(0.28), r(0.24), cfg.tip(0.17)], 5), 0.03);
        f.add(tapered(&[j.p(x * 0.34, -2.6, 0.0), j.p(x * 0.38, -2.8, 0.55), j.p(x * 0.34, -2.65, 1.0)], &[r(0.26), r(0.22), cfg.tip(0.17)], 5), 0.03);
        for k in 0..cfg.choose(3, 0) {
            let t = f64::from(k) / 2.0;
            let a = l.p(x * (0.68 + 0.22 * t), -2.6 + 1.1 * t, -0.62);
            f.add(Cone(a, a - l.dir(0.0, 0.0, 1.0) * 0.5, 0.26, 0.13), 0.03);
        }
        // whiskers lying back along the cheek
        for k in 0..cfg.choose(3, 0) {
            let k = f64::from(k);
            let hair: Vec<V3> = (0..5)
                .filter_map(|i| {
                    let t = f64::from(i) / 4.0;
                    let y = -3.2 + 2.5 * t;
                    let o = l.p(0.0, y, -0.25);
                    f.surface_point(o, l.dir(x, 0.0, -0.32 + 0.3 * k * (0.35 + 0.65 * t)), 3.5)
                })
                .collect();
            if hair.len() == 5 {
                f.add(Tube::new(&hair, &[0.13, 0.13, 0.12, 0.1, 0.07], false), 0.03);
            }
        }
    }
}

/// A paw with five clawed toes. c: middle of the palm; m: -y along the toes, z the back of the paw.
struct Paw {
    c: V3,
    m: M3,
    spread: f64,
}

impl Paw {
    fn toe(&self, k: usize) -> (V3, V3) {
        let a = (self.spread * (k as f64 - 2.0) / 2.0).to_radians();
        let reach = [0.85, 1.12, 1.22, 1.12, 0.85][k];
        (self.c + self.m * v(a.sin() * reach * 1.1, -a.cos() * reach, -0.08), self.m * v(a.sin(), -a.cos(), 0.0))
    }
    fn mass(&self) -> Vec<Op> {
        let mut ops = vec![add(Ellipsoid(self.c, v(0.88, 1.05, 0.58), self.m), 0.35)];
        ops.extend((0..5).map(|k| add(Ellipsoid(self.toe(k).0, v(0.33, 0.48, 0.38), self.m), 0.12)));
        ops
    }
    fn claws(&self, cfg: &Cfg, f: &mut Field) {
        let up = self.m.0[2];
        for k in 0..5 {
            let (t, d) = self.toe(k);
            let a = t + d * 0.25 + up * 0.08;
            f.add(tapered(&[a, a + d * 0.42 + up * 0.03, a + d * 0.72 - up * 0.32], &[cfg.r_feature(0.27), cfg.r_feature(0.28), cfg.tip(0.13)], 5), 0.04);
        }
    }
}

/// The weasel. `breast`: where its right forepaw presses the cockatrice down. Returns the height of its back.
fn weasel(cfg: &Cfg, f: &mut Field, breast: V3) -> f64 {
    let (pts, u) = catmull(&spine(), 260);
    let (tang, last) = (tangents(&pts), pts.len() - 1);
    let l = weasel_head();
    let mut ops: Vec<Op> = Vec::new();
    for i in (0..=last).step_by(2) {
        let (w, h) = trunk(u[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, 0.6, h), frame_at(tang[i])), 0.5));
    }
    ops.extend(head_mass(&l));
    let paws = [
        Paw { c: breast, m: facing(v(-0.35, -0.9, -0.2), v(-0.1, -0.2, 1.0)), spread: 56.0 },
        Paw { c: above(3.5, -3.1, 2.75), m: facing(v(0.15, -1.0, -0.12), UP), spread: 44.0 },
        Paw { c: above(-1.4, 5.2, 0.75), m: facing(v(-0.25, -1.0, 0.0), UP), spread: 40.0 },
        Paw { c: above(4.2, 4.6, 0.75), m: facing(v(0.2, -1.0, 0.0), UP), spread: 40.0 },
    ];
    let legs: [(Vec<V3>, Vec<f64>); 4] = [
        (vec![above(-1.0, -0.7, 8.2), above(-2.7, 0.1, 6.8), breast + v(0.35, 1.2, 0.95), breast], vec![1.75, 1.2, 0.8, 0.66]),
        (vec![above(1.0, -0.7, 8.2), above(2.9, 0.2, 6.2), above(3.35, -1.7, 3.7), paws[1].c], vec![1.75, 1.2, 0.8, 0.66]),
        (vec![above(0.2, 6.0, 5.6), above(-1.5, 4.2, 4.0), above(-1.2, 6.9, 1.9), paws[2].c], vec![2.0, 1.4, 0.75, 0.66]),
        (vec![above(2.4, 6.0, 5.6), above(4.0, 3.8, 4.0), above(4.0, 6.5, 1.9), paws[3].c], vec![2.0, 1.4, 0.75, 0.66]),
    ];
    let mut segs: Vec<Cap> = Vec::new();
    for (q, r) in &legs {
        ops.push(add(limb(q, r, 10), 0.6));
        segs.extend((0..3).map(|i| (q[i], q[i + 1], r[i].min(r[i + 1] + 0.25))));
    }
    ops.extend(paws.iter().flat_map(Paw::mass));
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.12 / f.h);
    let top = (0..last / 2).filter_map(|i| f.surface_point(pts[i], UP, 5.0)).map(|p| p[2]).fold(0.0, f64::max) - H;

    // the way the coat lies: back along the trunk and down its sides, down the legs
    let nearest = |p: V3| (0..=last).min_by(|&a, &b| (p - pts[a]).len().total_cmp(&(p - pts[b]).len())).unwrap_or(0);
    let flow = |p: V3, i: usize| -> V3 {
        let side = frame_at(tang[i]).0[0].dot((p - pts[i]).unit()).abs();
        let mut d = tang[i].unit() - UP * if u[i] < 0.5 { 0.1 + 0.55 * side } else { 0.0 };
        for &(a, b, r) in &segs {
            d = d.lerp((b - a).unit(), 0.8 * weight(p, &[(a.lerp(b, 0.35), b, r)]));
        }
        d.unit()
    };
    let bare: Vec<Cap> = [(l.p(0.0, 0.0, 0.0), l.p(0.0, -4.0, -0.6), 1.7), (l.p(0.0, -0.4, -1.0), jaw(&l).p(0.0, -2.6, 0.0), 0.9)]
        .into_iter()
        .chain(paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -1.2, 0.0), 0.8)))
        .collect();
    let mut rng = Rng::new(SEED);
    let spots = scatter(f, cfg.pick(0.56, 0.85), &mut rng, |p| weight(p, &bare) < 0.4 && p[2] > H + 0.5);
    let wide = cfg.pick(1.0, 1.45);
    let skin = Field { lo: f.lo, h: f.h, n: f.n, d: f.d.clone() };
    for (p, n) in spots {
        let i = nearest(p);
        let along = flow(p, i);
        if along.dot(n).abs() > 0.97 {
            continue;
        }
        let along = along.perp(n);
        let tail = smoothstep(0.54, 0.64, u[i]) * smoothstep(2.6, 1.8, (p - pts[i]).len());
        let on_leg = weight(p, &segs) > 0.5 && p[2] < H + 5.6;
        // sleek on neck and legs, longer over the loin, brushy on the tail
        let len = (if on_leg { 0.85 } else { interp(u[i], &[0.0, 0.2, 0.4], &[0.95, 1.2, 1.45]) } + 0.9 * tail) * rng.uniform(0.8, 1.2);
        let w = (if on_leg { 0.27 } else { 0.36 } - 0.04 * tail) * wide * rng.uniform(0.85, 1.15);
        let d = (along + n.cross(along) * rng.uniform(-0.25, 0.25)).unit();
        // the tip lies on the skin, however that curves; on the tail it stands off
        let b = p + d * len * 0.8;
        let lift = rng.uniform(-0.18, -0.03) + 0.06 * tail;
        let (a, b) = (p - n * 0.14 - d * 0.2 * len, b - skin.normal(b) * (skin.sample(b) - lift));
        f.add(FlatCone::new(a, b, w, cfg.pick(0.17, 0.32), cfg.pick(0.52, 0.7), n.cross(d)).rounded(cfg.pick(0.15, 0.28)), 0.04);
    }
    // short hair on face and paws
    let face = LockFur::new(cfg, vec![(l.p(0.0, 0.6, 0.0), l.p(0.0, -3.1, -0.2), 1.7)], l.dir(0.0, 1.0, 0.1), 0.24, 0.6, 0.085, SEED + 1);
    let nose: Cap = (l.p(0.0, -3.4, -0.3), l.p(0.0, -4.2, -0.3), 0.5);
    patch(f, &face, &[nose], 0.6);
    let paw_fur = LockFur::new(cfg, paws.iter().map(|p| (p.c, p.c + p.m * v(0.0, -0.8, 0.0), 0.9)).collect(), v(0.0, -1.0, -0.3).unit(), 0.26, 0.55, 0.05, SEED + 2);
    patch(f, &paw_fur, &[], 0.6);
    // tuft at the tip of the tail
    let (t, c) = (tang[last].unit(), pts[last - 6]);
    let m = basis(t, UP);
    for k in 0..14 {
        let (a, ring) = (TAU * f64::from(k) / 7.0 + 0.45 * f64::from(k / 7), f64::from(k / 7));
        let o = m * v(a.cos(), a.sin(), 0.0);
        f.add(FlatCone::new(c - t * (0.9 - ring) + o * (0.42 - 0.2 * ring), c + t * (1.2 + 0.8 * ring) + o * (0.5 - 0.35 * ring), 0.42, cfg.pick(0.1, 0.32), cfg.pick(0.46, 0.66), o.cross(t)).rounded(0.17), 0.08);
    }
    for p in &paws {
        p.claws(cfg, f);
    }
    head_features(cfg, f, &l);
    top
}

// ------------------------------------------------------------------ cockatrice

/// Middle of the cockatrice's body. It lies on its back, breast toward +x.
const BODY: V3 = v(-5.0, -5.0, H + 2.6);

/// A feather lying at p on the skin (normal n) along d: narrow at the root, its end rounded and lifted.
fn feather(cfg: &Cfg, f: &mut Field, p: V3, n: V3, d: V3, len: f64, w: f64, lift: f64) {
    let (root, end) = (p - n * 0.12 - d * 0.3 * len, p + d * 0.6 * len + n * lift);
    f.add(FlatCone::new(end, root, w, w * 0.55, cfg.pick(0.5, 0.7), n.cross(d)).rounded(cfg.pick(0.14, 0.26)), 0.03);
}

/// Foot of a bird: three toes forward, one back, hooked claws. d: the way the shank points, front: where the toes spread.
fn talons(cfg: &Cfg, ops: &mut Vec<Op>, ankle: V3, d: V3, front: V3, close: f64) {
    let d = d.unit();
    let front = front.perp(d);
    let side = d.cross(front);
    for (a, len) in [(-50.0f64, 1.9), (0.0, 2.2), (50.0, 1.9), (180.0, 1.4)] {
        let o = front * a.to_radians().cos() + side * a.to_radians().sin();
        let at = |out: f64, on: f64| ankle + o * len * out + d * on;
        let q = [ankle, at(0.45, 0.15), at(0.85, 0.3 + 0.35 * close), at(1.06 - 0.15 * close, 0.7 + 0.45 * close), at(1.0 - 0.28 * close, 1.15 + 0.45 * close)];
        ops.push(add(tapered(&q, &[cfg.r_haft(0.45), cfg.r_haft(0.45), cfg.r_feature(0.38), cfg.r_feature(0.34), cfg.tip(0.13)], 5), 0.08));
    }
}

/// Shank with scutes from hock to ankle.
fn shank(cfg: &Cfg, ops: &mut Vec<Op>, hock: V3, ankle: V3) {
    let r = cfg.r_haft(0.5);
    ops.push(add(Cone(hock, ankle, r + 0.08, r), 0.15));
    ops.push(add(Sphere(hock, r + 0.18), 0.15));
    let n = cfg.choose(6, 0);
    for k in 0..n {
        let t = (f64::from(k) + 0.6) / f64::from(n);
        ops.push(add(Cone(hock.lerp(ankle, t), hock.lerp(ankle, t + 0.07), r + 0.06, r - 0.02), 0.03));
    }
}

/// A leathery wing: shoulder, elbow, wrist and the tips of its fingers, the last one next to the body.
fn wing(cfg: &Cfg, f: &mut Field, arm: [V3; 3], tips: &[V3], root: V3, hint: V3) {
    let [sh, el, wr] = arm;
    let mut ops = vec![add(limb(&[sh, el, wr], &[0.95, cfg.r_haft(0.62), cfg.r_haft(0.52)], 8), 0.2)];
    let t = cfg.pick(0.68, 1.05);
    let mut lines = Vec::new();
    for &tip in tips {
        let mid = (wr + tip) / 2.0 + hint * 0.7;
        let line: Vec<V3> = (0..=10).map(|i| f64::from(i) / 10.0).map(|u| wr * (1.0 - u).powi(2) + mid * (2.0 * u * (1.0 - u)) + tip * u * u).collect();
        ops.push(add(tapered(&line, &[cfg.r_haft(0.48), cfg.r_feature(0.42), cfg.r_feature(0.36), cfg.tip(0.26)], 2), 0.06));
        lines.push(line);
    }
    ops.push(add(tapered(&[wr, wr + (wr - el).unit() * 0.9 + hint * -0.3, wr + (wr - el).unit() * 1.3 + hint * -0.9], &[0.42, cfg.r_feature(0.34), cfg.tip(0.13)], 5), 0.08));
    lines.push(vec![sh, sh.lerp(root, 0.5), root]);
    let panel = Panel { t, nu: 9, nv: 5, scallop: 0.2, sag: 0.55, hint, ..Default::default() };
    for w in lines[..tips.len()].windows(2) {
        ops.extend(membrane(polyline(&w[0]), polyline(&w[1]), panel));
    }
    let arm_line = [vec![sh, el], lines[tips.len() - 1].clone()].concat();
    ops.extend(membrane(polyline(&arm_line), polyline(&lines[tips.len()]), Panel { scallop: 0.12, ..panel }));
    f.apply_ops(&ops);
    // two rows of coverts along the arm, on both faces
    let away = (tips[tips.len() - 1] - wr).unit();
    let n = hint.unit();
    for k in 0..7 {
        let s = (f64::from(k) + 0.4) / 7.0;
        let p = if s < 0.5 { sh.lerp(el, s * 2.0) } else { el.lerp(wr, s * 2.0 - 1.0) };
        for face in SIDES {
            for row in 0..cfg.choose(2, 1) {
                let q = p + away * (0.35 + 0.75 * f64::from(1 - row)) + n * face * (0.3 + 0.12 * f64::from(row));
                feather(cfg, f, q, n * face, away, 1.5, cfg.pick(0.42, 0.55), 0.08);
            }
        }
    }
}

fn cockatrice(cfg: &Cfg, f: &mut Field) {
    let b = bite();
    let neck = [BODY + v(1.2, -0.1, 0.5), BODY + v(2.8, -0.6, 1.2), b - v(1.5, -0.25, 0.25), b, b + v(1.5, -0.35, 0.05), b + v(2.9, -0.9, -0.45)];
    let head = Local::new(neck[5] + v(0.45, -0.25, -0.25), facing(v(0.80, -0.52, -0.30), v(0.05, 0.42, 1.0)), 1.0);
    // body, thighs, neck, skull
    let mut ops = vec![
        add(Ellipsoid(BODY, v(3.2, 2.3, 2.15), rot(0.0, -8.0, 6.0)), 0.0),
        add(Ellipsoid(BODY + v(1.3, 0.0, 0.35), v(2.1, 2.2, 2.05), M3::ID), 0.6),
        add(limb(&neck, &[1.9, 1.55, 1.1, 0.88, 0.95, 0.95], 8), 0.6),
        add(head.ell([0.0, 0.0, 0.0], [1.02, 1.25, 1.08]), 0.4),
    ];
    // hip, hock, ankle: one leg claws at the weasel, the other kicks
    let legs = [
        [BODY + v(-0.2, -1.5, 0.9), above(-5.7, -8.6, 5.0), above(-4.5, -7.2, 7.2)],
        [BODY + v(-1.9, -0.9, 0.8), above(-7.9, -6.9, 4.8), above(-7.9, -6.0, 7.5)],
    ];
    for [hip, hock, _] in legs {
        ops.push(add(limb(&[hip, hip.lerp(hock, 0.45) + v(0.0, 0.0, 0.2), hock], &[1.55, 1.2, 0.55], 8), 0.5));
    }
    f.apply_ops(&ops);
    f.blur(0.1 / f.h);

    // feathers: scallops on body and thighs, pointed hackles on the neck, all lying toward the tail
    let (line, u) = catmull(&neck, 60);
    let tang = tangents(&line);
    let mut rng = Rng::new(SEED + 20);
    let head_cap: Cap = (head.p(0.0, 0.2, 0.0), head.p(0.0, -2.0, 0.0), 1.05);
    let spots = scatter(f, cfg.pick(0.62, 0.95), &mut rng, |p| p[2] > H + 0.4 && weight(p, &[head_cap]) < 0.4);
    for (p, n) in spots {
        let i = (0..line.len()).min_by(|&a, &c| (p - line[a]).len().total_cmp(&(p - line[c]).len())).unwrap_or(0);
        let on_neck = u[i] > 0.3 && (p - line[i]).len() < 1.9;
        let thigh = legs.iter().find(|q| weight(p, &[(q[0].lerp(q[1], 0.35), q[1], 1.0)]) > 0.5);
        let d = if on_neck { -tang[i].unit() } else { thigh.map_or(v(-1.0, 0.0, -0.15).unit(), |q| (q[1] - q[0]).unit()) };
        if d.dot(n).abs() > 0.97 {
            continue;
        }
        let d = d.perp(n);
        let d = (d + n.cross(d) * rng.uniform(-0.15, 0.15)).unit();
        if on_neck {
            let len = 1.35 * rng.uniform(0.85, 1.2);
            f.add(FlatCone::new(p - n * 0.12 - d * 0.2 * len, p + d * 0.8 * len + n * 0.04, cfg.pick(0.34, 0.5), cfg.pick(0.18, 0.34), cfg.pick(0.5, 0.7), n.cross(d)).rounded(cfg.pick(0.15, 0.27)), 0.03);
        } else {
            feather(cfg, f, p, n, d, 1.15 * rng.uniform(0.9, 1.15), cfg.pick(0.42, 0.56), 0.04);
        }
    }
    let mut ops = Vec::new();
    for ([_, hock, ankle], close, front) in [(legs[0], 0.7, v(0.8, 0.6, 0.3)), (legs[1], 0.0, v(0.35, -1.0, 0.0))] {
        shank(cfg, &mut ops, hock, ankle);
        talons(cfg, &mut ops, ankle, ankle - hock, front, close);
    }
    f.apply_ops(&ops);

    // one wing beats behind it, the other is crushed on the ground
    wing(
        cfg,
        f,
        [BODY + v(-0.6, 1.2, 0.6), above(-7.6, -2.6, 6.4), above(-7.3, -1.9, 10.2)],
        &[above(-4.9, -0.7, 13.8), above(-8.9, -1.0, 13.9), above(-11.3, -1.8, 10.4), above(-11.3, -2.6, 5.9)],
        BODY + v(-2.5, 1.2, 0.0),
        v(0.0, 1.0, 0.0),
    );
    wing(
        cfg,
        f,
        [BODY + v(0.3, -1.6, -0.9), above(-3.4, -8.2, 1.15), above(-0.9, -8.9, 0.85)],
        &[above(2.7, -10.4, 0.7), above(0.9, -11.1, 0.7), above(-1.9, -11.1, 0.7), above(-5.0, -10.2, 0.7)],
        BODY + v(-1.4, -1.8, -1.7),
        v(0.0, 0.0, 0.6),
    );

    // head: hooked beak wide open, comb and wattles, a staring eye
    let j = Local::new(head.p(0.0, -0.6, -0.35), head.r * rot(36.0, 0.0, 0.0), 1.0);
    let r = |r: f64| cfg.r_feature(r);
    let mut ops = vec![
        add(head.vine(&[[0.0, -0.8, 0.2], [0.0, -1.7, 0.28], [0.0, -2.4, 0.02], [0.0, -2.6, -0.5]], &[0.62, r(0.5), r(0.36), cfg.tip(0.2)]), 0.12),
        add(j.vine(&[[0.0, 0.0, -0.1], [0.0, -0.9, -0.08], [0.0, -1.6, 0.05]], &[0.52, r(0.4), cfg.tip(0.26)]), 0.12),
        add(j.vine(&[[0.0, 0.0, 0.25], [0.0, -0.8, 0.42], [0.0, -1.35, 0.8]], &[0.34, r(0.34), cfg.tip(0.27)]), 0.04),
    ];
    for (y, z, tall) in [(-1.0, 0.8, 0.8), (-0.45, 1.05, 1.25), (0.15, 1.1, 1.45), (0.75, 0.95, 1.3), (1.25, 0.6, 1.0)] {
        // points of the comb, flat from side to side
        let a = head.p(0.0, y, z - 0.35);
        let d = head.dir(0.0, 0.32 + 0.3 * y, 1.0);
        ops.push(add(FlatCone::new(a, a + d * (0.35 + tall), 0.62, cfg.pick(0.24, 0.5), cfg.pick(0.7, 1.05), head.r.0[1]).rounded(0.2), 0.1));
    }
    for x in SIDES {
        ops.push(add(head.vine(&[[x * 0.35, -0.75, -0.6], [x * 0.5, -0.6, -1.1], [x * 0.45, -0.45, -1.4]], &[r(0.3), 0.42, 0.42]), 0.08));
        ops.push(add(head.ell([x * 0.85, 0.35, -0.35], [0.3, 0.42, 0.5]), 0.08));
        ops.push(add(head.ell([x * 0.8, -0.35, 0.3], [0.36, 0.5, 0.48]), 0.08)); // bare ring round the eye
        ops.push(sub(head.sphere([x * 1.17, -0.38, 0.32], 0.36), 0.03));
        ops.push(add(head.sphere([x * 0.88, -0.38, 0.32], 0.33), 0.02));
        if !cfg.fdm {
            ops.push(sub(head.ell([x * 0.42, -1.75, 0.42], [0.14, 0.2, 0.1]), 0.03));
        }
    }
    f.apply_ops(&ops);
    serpent_tail(cfg, f);
}

/// The snake's tail of the cockatrice: over the ground and round the weasel's waist, its barbed end in the air.
fn serpent_tail(cfg: &Cfg, f: &mut Field) {
    let (pts, u) = catmull(&spine(), 260);
    let tang = tangents(&pts);
    let mut ctrl = vec![BODY + v(-1.6, 0.2, -0.2), BODY + v(-3.4, 1.5, -1.0), above(-8.8, -0.4, 1.0), above(-7.4, 2.4, 0.95), above(-4.9, 3.6, 2.0), above(-3.0, 3.9, 4.0)];
    // coils round the waist
    let turns = 26;
    for k in 0..=turns {
        let t = f64::from(k) / f64::from(turns);
        let at = 0.355 - 0.115 * t;
        let i = u.partition_point(|&x| x < at).min(pts.len() - 1);
        let m = frame_at(tang[i]);
        let a = 3.5 + 1.62 * TAU * t;
        let r = interp(t, &[0.0, 0.5, 1.0], &[0.75, 0.62, 0.5]) - 0.12;
        let (w, h) = trunk(u[i]);
        ctrl.push(pts[i] + m.0[0] * a.cos() * (w + r) + m.0[2] * a.sin() * (h + r));
    }
    let end = ctrl[ctrl.len() - 1];
    let away = (end - ctrl[ctrl.len() - 2]).unit();
    ctrl.extend([end + away * 1.0 + v(0.6, -0.2, 0.1), end + away * 1.4 + v(1.7, -0.6, 0.4), end + away * 1.4 + v(2.6, -1.1, 1.3)]);
    let (line, s) = catmull(&ctrl, 300);
    let r: Vec<f64> = s.iter().map(|&t| interp(t, &[0.0, 0.12, 0.3, 0.65, 0.93, 1.0], &[1.5, 1.15, 0.85, 0.68, cfg.r_haft(0.48), cfg.r_haft(0.45)])).collect();
    let tip = line[line.len() - 1];
    let d = (tip - line[line.len() - 4]).unit();
    // its back is turned away from the weasel
    let total = arclen(&line);
    let (backs, whole) = (line.clone(), total[total.len() - 1]);
    let waist = pts[u.partition_point(|&x| x < 0.3)];
    let back = move |t: f64| {
        let i = total.partition_point(|&x| x < t * whole).min(backs.len() - 1);
        UP.lerp((backs[i] - waist).unit(), smoothstep(0.3, 0.45, t))
    };
    f.add(Serpent::new(cfg, line, r, 0.0, back), 0.15);
    // barb
    let (w, flat) = (cfg.pick(0.62, 1.0), d.cross(v(0.0, 1.0, 0.0)));
    f.add(FlatCone::new(tip + d * 0.35, tip + d * 1.9, 0.85, cfg.pick(0.12, 0.4), w, flat).rounded(0.2), 0.08);
    f.add(FlatCone::new(tip + d * 0.35, tip - d * 0.4, 0.8, 0.45, w, flat).rounded(0.2), 0.08);
}

// ------------------------------------------------------------------ base

/// Trodden earth with stones, the rock under the weasel's paw, rue, grass, and the stone mouse.
fn ground(cfg: &Cfg, f: &mut Field) {
    let r_top = base_dims(DIAM).2;
    let (big, mid, fine) = (Noise2::new(3.4, SEED), Noise2::new(1.2, SEED + 1), Noise2::new(0.5, SEED + 2));
    let floor = move |p: V3| {
        let [x, y, z] = p.0;
        let top = 0.4 + 0.2 * big.at(x, y) + 0.12 * mid.at(x, y) + 0.05 * fine.at(x, y);
        0.75 * (z - H - top * smoothstep(r_top, r_top - 0.9, x.hypot(y)))
    };
    f.add(Func(floor, above(-r_top, -r_top, -0.7), above(r_top, r_top, 2.0)), 0.0);
    let mut stones = vec![(3.7, -3.0, 0.8, 1.9, 1.7, 1.45, 20.0), (5.2, -4.4, 0.3, 1.0, 0.9, 0.8, 50.0)];
    for (x, y, r) in [(-10.0, 3.4, 0.8), (-2.8, 9.9, 1.0), (-1.2, 10.4, 0.6), (9.9, -1.6, 0.8), (10.3, -0.2, 0.5), (0.9, 0.6, 0.7), (-3.4, 0.4, 0.8), (5.6, 1.6, 0.6), (-9.6, -4.4, 0.7)] {
        stones.push((x, y, 0.3, r, r * 0.8, r * 0.7, x * 37.0));
    }
    for (i, (x, y, z, a, b, c, turn)) in stones.into_iter().enumerate() {
        f.add(Boulder::new(above(x, y, z), v(a, b, c), rot(0.0, 0.0, turn), SEED + 40 + i as u64, 14, 0.25), 0.12);
    }
    let mut rng = Rng::new(SEED + 30);
    let r = |r: f64| cfg.r_feature(r);
    for (x, y, n, h) in [(-9.9, 1.9, cfg.choose(4, 4), 2.6), (1.4, 10.6, cfg.choose(4, 4), 2.6), (5.3, -8.6, cfg.choose(4, 3), 2.3)] {
        for k in 0..n {
            let a = TAU * (f64::from(k) * 0.38 + rng.uniform(-0.05, 0.05));
            let lean = 0.12 + 0.6 * f64::from(k) / f64::from(n);
            let (o, h) = (v(a.cos(), a.sin(), 0.0), h * rng.uniform(0.8, 1.1));
            let at = |t: f64| above(x, y, 0.1) + o * (0.2 + lean * h * t * t) + UP * (h * (t - 0.35 * lean * t.powi(3)));
            f.add(tapered(&[at(0.0), at(0.4), at(0.8), at(1.0)], &[r(0.4), r(0.37), r(0.33), cfg.tip(0.17)], 5), 0.06);
        }
    }
    rue(cfg, f, above(-6.4, 7.0, 0.2));
    // feathers it has lost
    for (x, y, a) in [(7.0, -7.6, 0.5f64), (1.3, -7.4, 2.6), (-4.2, 1.6, 1.0)] {
        let (d, c) = (v(a.cos(), a.sin(), 0.0), above(x, y, 0.46));
        let t = cfg.pick(0.6, 0.8);
        f.add(FlatCone::new(c, c - d * 1.3, 0.72, 0.2, t, UP.cross(d)).rounded(0.18), 0.05);
        f.add(FlatCone::new(c, c + d * 0.9, 0.72, 0.18, t, UP.cross(d)).rounded(0.18), 0.05);
        f.add(Cone(c - d * 1.2, c - d * 2.1 - UP * 0.1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05);
        if !cfg.fdm {
            for k in 0..5 {
                let q = c + d * (0.35 * f64::from(k) - 0.9) + UP * 0.3;
                for x in SIDES {
                    f.sub(Cone(q, q + d * 0.45 + UP.cross(d) * x * 0.7, 0.07, 0.07), 0.02);
                }
            }
        }
    }
    mouse(cfg, f, Local::new(above(7.9, -4.3, 0.35), rot(0.0, 0.0, -50.0), 1.0));
}

/// Rue: stems with fans of small spoon-shaped leaves, flowers of four petals on top.
fn rue(cfg: &Cfg, f: &mut Field, at: V3) {
    let mut rng = Rng::new(SEED + 31);
    let mut ops = Vec::new();
    for (a, lean, h) in [(0.4f64, 0.25, 6.2), (2.3, 0.45, 4.9), (4.0, 0.42, 5.3), (5.3, 0.55, 3.9)] {
        let o = v(a.cos(), a.sin(), 0.0);
        let p = |t: f64| at + o * (0.25 + lean * h * t * t * 0.8) + UP * h * t;
        ops.push(add(tapered(&[p(0.0), p(0.35), p(0.7), p(1.0)], &[cfg.r_haft(0.45), cfg.r_haft(0.42), cfg.r_feature(0.36), cfg.r_feature(0.32)], 6), 0.1));
        let n = cfg.choose(6, 4);
        for k in 0..n {
            let t = 0.22 + 0.62 * f64::from(k) / f64::from(n - 1);
            let turn = a + 2.4 * f64::from(k) + rng.uniform(-0.2, 0.2);
            let d = (v(turn.cos(), turn.sin(), 0.0) + UP * 0.55).unit();
            let q = p(t) + d * 0.95;
            ops.push(add(Cone(p(t), q, r_leaf(cfg), r_leaf(cfg)), 0.05));
            let side = d.cross(UP).unit();
            for (s, l) in [(0.0, 0.85), (-0.85, 0.5), (0.85, 0.5)] {
                let e = (d + side * s).unit();
                ops.push(add(Ellipsoid(q + e * l * 0.7, v(cfg.pick(0.46, 0.62), 0.72, cfg.pick(0.36, 0.6)), facing(e, UP)), 0.05));
            }
        }
        // flower
        let top = p(1.0);
        for k in 0..4 {
            let e = TAU * (f64::from(k) / 4.0 + 0.1);
            let d = (v(e.cos(), e.sin(), 0.0) + UP * 0.35).unit();
            ops.push(add(Ellipsoid(top + d * 0.55, v(cfg.pick(0.38, 0.56), 0.5, cfg.pick(0.35, 0.56)), facing(d, UP)), 0.06));
        }
        ops.push(add(Sphere(top + UP * 0.28, 0.34), 0.05));
    }
    f.apply_ops(&ops);
}

fn r_leaf(cfg: &Cfg) -> f64 {
    cfg.r_feature(0.3)
}

/// A mouse reared up in alarm, turned to stone: bare, cracked, one ear broken off.
fn mouse(cfg: &Cfg, f: &mut Field, l: Local) {
    let r = |r: f64| cfg.r_feature(r);
    let mut ops = vec![
        add(l.ell([0.0, 0.25, 1.0], [1.1, 1.2, 1.15]), 0.15),
        add(l.ell([0.0, -0.05, 2.1], [0.8, 0.82, 1.15]), 0.4),
        add(l.ell_r([0.0, -0.45, 3.45], [0.72, 0.95, 0.72], rot(-18.0, 0.0, 0.0)), 0.25),
        add(l.cone([0.0, -0.9, 3.5], [0.0, -1.65, 3.62], 0.5, r(0.28)), 0.15),
        add(l.vine(&[[0.0, 1.2, 0.6], [0.4, 2.0, 0.35], [1.4, 2.2, 0.3], [2.1, 1.5, 0.3]], &[0.48, cfg.r_haft(0.45), cfg.r_haft(0.42), r(0.3)]), 0.12),
    ];
    for x in SIDES {
        ops.push(add(l.ell([x * 0.75, -0.2, 0.62], [0.55, 0.95, 0.75]), 0.15));
        ops.push(add(l.ell([x * 0.72, -1.15, 0.2], [0.36, 0.7, 0.32]), 0.08));
        ops.push(add(l.vine(&[[x * 0.6, -0.45, 2.5], [x * 0.85, -1.05, 2.1], [x * 0.5, -1.45, 2.65]], &[0.42, r(0.36), r(0.32)]), 0.1));
        ops.push(add(l.sphere([x * 0.52, -0.95, 3.75], r(0.22)), 0.02));
        let ear = [x * 0.72, 0.0, 4.2];
        let m = rot(0.0, x * 25.0, x * 20.0);
        ops.push(add(l.ell_r(ear, [0.68, cfg.pick(0.38, 0.6), 0.72], m), 0.08));
        ops.push(sub(Ellipsoid(l.at(V3(ear) + m * v(0.0, -cfg.pick(0.46, 0.76), 0.03)), v(0.44, 0.24, 0.48), l.r * m), 0.04));
    }
    // the broken ear, and cracks
    ops.push(sub(l.cuboid_r([-1.35, 0.0, 5.0], [0.9, 1.0, 0.6], 0.05, rot(0.0, 28.0, 0.0)), 0.03));
    let mut stone = f.like();
    stone.apply_ops(&ops);
    let c = cfg.pick(0.13, 0.22);
    for (o, path) in [
        ([0.0, 0.1, 2.0], vec![[1.0, -0.2, 1.0], [0.7, -0.7, 0.35], [1.0, -0.6, -0.1], [0.5, -1.0, -0.5]]),
        ([0.0, 0.2, 1.2], vec![[-0.9, 0.6, 0.9], [-1.0, 0.1, 0.5], [-1.0, 0.4, 0.0], [-0.9, -0.1, -0.4]]),
        ([0.0, -0.4, 3.4], vec![[0.2, 0.6, 0.9], [0.55, 0.0, 0.9], [0.9, 0.0, 0.35]]),
    ] {
        let o = l.at(V3(o));
        let q: Vec<V3> = path.into_iter().filter_map(|d: [f64; 3]| stone.surface_point(o, l.dir(d[0], d[1], d[2]), 3.0)).collect();
        if q.len() > 1 {
            stone.sub(Tube::new(&q, &vec![c; q.len()], false), 0.03);
        }
    }
    f.merge(&stone);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = DIAM / 2.0;
    let new = || Field::new(above(-r, -r, -0.7), above(r, r, 16.5), cfg.vox(cfg.pick(0.08, 0.095)));
    let mut bird = new();
    cockatrice(cfg, &mut bird);
    let breast = bird.surface_point(BODY + v(1.35, 0.1, 0.0), UP, 5.0).ok_or("no breast")? + UP * 0.3;
    let mut beast = new();
    let top = weasel(cfg, &mut beast, breast);
    let mut scene = new();
    ground(cfg, &mut scene);
    scene.merge(&bird);
    scene.merge(&beast);
    trim(&mut scene, DIAM);
    scene.fill_voids();
    let mut built: Built = one_body(&[bevel_base(DIAM, cfg), scene.to_solid()?.simplify(0.006)])?.into();
    built.info.push(("top", top));
    Ok(built)
}
