//! Fruit Vendor (#1826), Medium NPC, 25 mm base: she carries the whole stall on her head and holds out half a papaya to the
//! next customer. The coati that sits up there among the fruit has been a customer all morning. Its ringed tail hangs down
//! her back beside her braid, and she has not noticed that there are two. Its young one waits below for the papaya.
use crate::bases::{base_dims, stones};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::foliage::Leaf;
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::kits::person::open_hand;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Radii of the basket at its foot and its rim, and its height.
const FOOT: f64 = 3.2;
const RIM: f64 = 4.6;
const DEEP: f64 = 2.7;

fn stand() -> Local {
    Local(at(1.8, 2.7, 0.42), rot(0.0, 0.0, -8.0), 1.0)
}
/// Trunk from the hips up, swung a little to her left.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.0, 11.0), b.1 * rot(-2.0, 3.0, -4.0), 1.0)
}
/// Her head is level: it has a load to carry.
fn head_frame() -> Local {
    let b = stand();
    Local(b.p(0.35, -0.35, 20.7), b.1 * rot(0.0, 0.0, 6.0), 1.0)
}
/// Middle of the basket's foot.
fn basket_frame() -> Local {
    let l = head_frame();
    Local(l.p(0.0, 0.45, 3.1), l.1 * rot(-1.5, 2.0, 0.0), 1.0)
}
/// Cut papaya: z out of the cut face, x along the fruit.
fn papaya_frame() -> Local {
    let n = v(0.05, -0.38, 0.92).unit();
    let f = fingers(n);
    let x = f.cross(n).unit();
    Local(at(7.0, -4.7, 16.4), M3([x, n.cross(x), n]), 1.0)
}
/// Direction of the fingers under it.
fn fingers(n: V3) -> V3 {
    v(0.35, -0.9, 0.0).perp(n).unit()
}

// ---- fruit ----

/// Pineapple upright in its frame, its foot at the origin; h: height without the crown.
fn pineapple(cfg: &Cfg, l: &Local, r: f64, h: f64) -> Vec<Op> {
    let m = *l;
    let (n, amp) = (cfg.pick(5.0, 4.0), cfg.pick(0.13, 0.12));
    let eyes = move |p: V3| {
        // two sets of spirals that cross: a diamond between each pair of grooves
        let q = m.1.inv(p - m.0);
        let (a, z) = (q[1].atan2(q[0]), q[2] * n / r * 0.9);
        let line = |x: f64| 1.0 - 2.0 * (1.0 - x.sin().abs()).powi(3);
        -amp * line(0.5 * (2.0 * n * a + z)).min(line(0.5 * (2.0 * n * a - z)))
    };
    let mut o = vec![add(Displace(l.ell([0.0, 0.0, h * 0.5], [r, r, h * 0.56]), eyes, amp), 0.06)];
    let t = cfg.pick(0.36, 0.52);
    o.push(add(l.cone([0.0, 0.0, h * 0.85], [0.0, 0.0, h + 0.9], r * 0.5, r * 0.3), 0.1));
    for (k, lean, up, z) in [(cfg.choose(7, 5), 1.25, 1.0, 0.0), (cfg.choose(5, 3), 0.7, 1.7, 0.45)] {
        for a in round(k, z * 1.4) {
            let (s, c) = a.sin_cos();
            let q = |d: f64, z: f64| [d * c, d * s, h + z];
            o.push(add(l.tube(&[q(0.15, z - 0.25), q(0.35 + 0.2 * lean, z + 0.4 * up), q(0.3 + lean, z + 0.8 * up)], &[t * 1.15, t * 1.1, cfg.pick(0.27, 0.5)]), 0.06));
        }
    }
    o
}

/// Bananas side by side from one stem at the origin of the frame; they reach along +x and curl toward +z.
fn bananas(cfg: &Cfg, l: &Local, n: usize, len: f64) -> Vec<Op> {
    let mut o = vec![add(l.cone([-0.75, 0.0, 0.25], [0.15, 0.0, 0.0], 0.42, 0.55), 0.08)];
    let r = cfg.pick(0.52, 0.6);
    for i in 0..n {
        let u = i as f64 - (n - 1) as f64 / 2.0;
        let y = |t: f64| u * (0.42 + 0.5 * t);
        let sag = 0.12 * u * u;
        let p = [[0.0, y(0.0), 0.0], [0.33 * len, y(0.5), -0.45 - sag], [0.72 * len, y(0.9), -0.25 - sag], [len, y(1.0), 0.5 - sag]];
        o.push(add(l.tube(&p, &[r * 0.75, r, r, cfg.pick(0.3, 0.5)]), 0.03));
    }
    o
}

/// Round fruit with the dimple and the stub of its stalk on top.
fn mango(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [r * 1.12, r * 0.95, r]), 0.03)];
    if !cfg.fdm {
        o.push(sub(l.sphere([r * 0.35, 0.0, r * 1.05], 0.3), 0.12));
        o.push(add(l.cone([r * 0.35, 0.0, r * 0.7], [r * 0.4, 0.0, r * 1.05], 0.2, 0.18), 0.04));
    }
    o
}

/// Melon with ribs, its stalk along z.
fn melon(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let m = *l;
    let amp = cfg.pick(0.1, 0.12);
    let ribs = move |p: V3| {
        let q = m.1.inv(p - m.0);
        -amp * (1.0 - 2.0 * (1.0 - (4.5 * q[1].atan2(q[0])).sin().abs()).powi(3)) * (q[0].hypot(q[1]) / r).min(1.0)
    };
    vec![add(Displace(l.ell([0.0, 0.0, 0.0], [r, r, r * 0.9]), ribs, amp), 0.03), add(l.cone([0.0, 0.0, r * 0.6], [0.15, 0.0, r * 1.15], 0.34, cfg.pick(0.27, 0.5)), 0.08)]
}

/// Half a papaya with its hollow full of seeds.
fn half_papaya(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let whole = union![0.8; l.ell([0.25, 0.0, 0.0], [1.95, 1.3, 1.35]), l.ell([-1.35, 0.0, 0.0], [1.05, 0.8, 0.85])];
    let mut o = vec![add(Clip(whole, l.cuboid([0.0, 0.0, -2.0], [4.0, 4.0, 2.0], 0.05), 0.1), 0.05)];
    o.push(sub(l.ell([0.2, 0.0, 0.1], [1.35, 0.66, 0.62]), 0.06));
    let r = cfg.pick(0.23, 0.36);
    for (i, x) in linspace(-0.75, 1.15, cfg.choose(6, 3)).enumerate() {
        for y in cfg.choose(vec![-0.24, 0.24], vec![0.0]) {
            o.push(add(l.sphere([x + y * 0.4, y, -0.37 + 0.05 * (i % 2) as f64], r), 0.02));
        }
    }
    o
}

// ---- the coatis ----

/// Coati that sits up, in a frame with its seat at the origin, facing -y, about 5.3 units high.
struct Coati<'a> {
    l: Local,
    /// Turn of the head: positive x looks down.
    look: M3,
    /// How far the lower jaw hangs.
    jaw: f64,
    /// Left paw; the right one mirrors it.
    paw: [f64; 3],
    /// World points from the rump to the tip of the tail.
    tail: &'a [V3],
}

fn coati(cfg: &Cfg, c: &Coati) -> Vec<Op> {
    let l = &c.l;
    let s1 = l.2;
    let thin = |r: f64| cfg.fdm_min(r, 0.5).max(0.27) / s1;
    let h = Local(l.p(0.0, -0.3, 4.4), l.1 * c.look, s1);
    let mut o = vec![
        add(union![0.7 * s1; l.ell([0.0, 0.35, 1.35], [1.35, 1.3, 1.5]), l.ell([0.0, 0.0, 2.9], [1.0, 0.95, 1.2]), Cone(l.p(0.0, -0.1, 3.4), h.p(0.0, 0.25, -0.1), 0.85 * s1, 0.75 * s1)], 0.12),
        // skull and the long snout, turned up at the end
        add(union![0.35 * s1; h.ell([0.0, 0.0, 0.0], [0.95, 1.0, 0.82]), h.cone([0.0, -0.6, -0.08], [0.0, -2.0, -0.12], 0.6, 0.36)], 0.12),
        add(h.ell([0.0, -2.15, 0.02], [0.36, 0.3, 0.3]), 0.08),
        add(h.cone([0.0, -0.6, -0.4], [0.0, -1.75, -0.42 - c.jaw], 0.42, thin(0.27).max(0.3)), 0.06),
    ];
    if c.jaw < 0.1 {
        for s in [-1.0, 1.0] {
            o.push(sub(h.tube(&[[0.0, -2.2, -0.38], [s * 0.36, -1.6, -0.36], [s * 0.6, -0.8, -0.34]], &[0.09]), 0.03));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.ell_r([s * 0.76, 0.2, 0.72], [0.42, thin(0.27), 0.42], rot(0.0, 0.0, s * 20.0)), 0.08)); // round ear
        if cfg.fdm {
            o.push(add(h.sphere([s * 0.62, -0.72, 0.24], 0.32), 0.03));
        } else {
            o.push(sub(h.ell([s * 0.8, -0.12, 0.76], [0.22, 0.2, 0.22]), 0.04));
            // eye between the pale spots of its mask
            o.push(add(h.sphere([s * 0.56, -0.8, 0.22], 0.24), 0.02));
            o.push(add(h.ell([s * 0.45, -0.72, 0.55], [0.26, 0.2, 0.15]), 0.05));
            o.push(add(h.ell([s * 0.68, -0.72, -0.12], [0.24, 0.22, 0.16]), 0.05));
        }
        // foreleg, and the paw with its long claws
        let p = [s * c.paw[0], c.paw[1], c.paw[2]];
        let e = [s * (0.55 * c.paw[0] + 0.85), c.paw[1] * 0.45, c.paw[2] * 0.5 + 0.85];
        o.push(add(l.tube(&[[s * 0.75, -0.15, 3.1], e, p], &[0.62 * s1, 0.5 * s1, cfg.pick(0.42, 0.52)]), 0.12));
        o.push(add(l.sphere(p, thin(0.46 * s1)), 0.06));
        // haunch and hind foot
        o.push(add(l.ell_r([s * 1.05, -0.05, 0.95], [0.62, 1.15, 1.0], rot(18.0, 0.0, s * 12.0)), 0.18));
        o.push(add(l.cone([s * 1.05, -0.6, 0.3], [s * 1.25, -1.75, 0.28], 0.42, thin(0.4 * s1)), 0.1));
        if !cfg.fdm {
            for d in [-0.24, 0.0, 0.24] {
                o.push(add(l.cone([s * 1.25 + d, -1.85, 0.3], [s * 1.27 + d * 1.2, -2.3, 0.18], thin(0.2), thin(0.2)), 0.03));
            }
        }
    }
    // coat: short tufts that lie down along the back, the flanks and the bib
    let n = cfg.choose(11, 7);
    for (i, (z, rx, ry, y)) in [(3.75, 0.88, 0.85, -0.02), (3.05, 1.0, 0.95, 0.02), (2.3, 1.15, 1.1, 0.2), (1.55, 1.33, 1.28, 0.33)].into_iter().enumerate() {
        for a in round(n, 0.5 * TAU / n as f64 * (i % 2) as f64) {
            let (x, d) = a.sin_cos();
            if d < -0.35 && i > 1 {
                continue; // the arms and the meal are here
            }
            let q = |k: f64, z: f64| [rx * k * x, y + ry * k * d, z];
            o.extend(lock(cfg, l, &[q(0.86, z + 0.25), q(1.04, z - 0.2), q(1.08, z - 0.75)], [d, -x, 0.0], 0.16, 2, (0.3 * s1, 0.27), 0.12));
        }
    }
    // tail: thick fur, the dark rings stand out in steps
    let p = spline(c.tail, 12);
    let m = p.len();
    let rings = cfg.pick(8.0, 6.0);
    let step = cfg.pick(0.09, 0.1);
    let rs: Vec<f64> = (0..m)
        .map(|i| {
            let t = i as f64 / (m - 1) as f64;
            let r = interp(t, &[(0.0, 0.72), (0.3, 0.74), (0.85, 0.6), (1.0, 0.48)]) * s1.max(0.85);
            r + step * (6.0 * (t * rings * TAU).sin()).tanh()
        })
        .collect();
    o.push(add(Tube::new(&p, &rs, true), 0.12));
    o
}

/// The one in the basket, with a banana.
fn thief(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (basket_frame(), trunk());
    let l = Local(b.p(0.25, 0.75, DEEP + 0.55), b.1 * rot(0.0, 0.0, 14.0), 0.95);
    let tail = [
        l.p(0.0, 1.0, 0.75),
        b.p(0.7, 3.5, DEEP + 1.15),
        b.p(1.25, 5.0, DEEP + 0.35),
        b.p(1.35, 5.2, DEEP - 2.2),
        t.p(1.25, 3.0, 8.1),
        t.p(1.15, 2.35, 5.4),
        t.p(1.3, 2.45, 2.9),
        t.p(1.95, 3.1, 1.2),
    ];
    let mut o = coati(cfg, &Coati { l, look: rot(14.0, 0.0, 0.0), jaw: 0.0, paw: [0.45, -1.85, 2.45], tail: &tail });
    // banana, peeled half way
    o.push(add(l.tube(&[[0.0, -1.7, 1.55], [0.0, -2.05, 2.5], [0.0, -2.3, 3.4], [0.0, -2.2, 3.95]], &[cfg.pick(0.4, 0.52), 0.55, 0.5, 0.46]), 0.04));
    for a in cfg.choose(vec![-2.2, -0.75, 0.75, 2.2], vec![-1.5, 0.0, 1.5]) {
        let (x, d) = f64::sin_cos(a);
        let q = |k: f64, z: f64| [k * x, -2.12 - k * d, z];
        o.push(add(l.tube(&[q(0.3, 2.75), q(0.75, 3.0), q(1.05, 2.5), q(1.0, 1.85)], &[cfg.pick(0.32, 0.5), cfg.pick(0.34, 0.5), cfg.pick(0.27, 0.5)]), 0.05));
    }
    o
}

/// The young one on the paving, all eyes for the papaya, its tail in the air.
fn beggar(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.7, -4.4, 0.25), rot(0.0, 0.0, -58.0), 0.78);
    let tail = [l.p(0.0, 1.0, 0.7), l.p(0.1, 2.3, 0.75), l.p(0.2, 2.95, 2.0), l.p(0.2, 2.7, 3.9), l.p(0.15, 2.9, 5.4), l.p(0.1, 2.2, 6.3), l.p(0.1, 1.5, 5.9)];
    coati(cfg, &Coati { l, look: rot(-38.0, 0.0, 6.0), jaw: 0.42, paw: [0.6, -1.55, 3.0], tail: &tail })
}

// ---- the vendor ----

/// Wrapped skirt; one end of the cloth lies over the other at her left.
fn skirt() -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    Gown {
        rows: vec![[2.6, 3.85, 3.4, 0.0, 0.0], [5.0, 3.6, 3.2, 0.0, 0.0], [8.4, 3.45, 2.95, 0.0, 0.05], [10.4, 3.05, 2.5, 0.0, 0.0], [11.9, 2.65, 2.15, 0.0, 0.0]],
        folds: |a: f64, z: f64| {
            let k = ((10.5 - z) / 7.0).clamp(0.0, 1.0);
            0.2 * k * (6.0 * a + 0.7 * (2.0 * a).sin() + 0.1 * z).cos() + 0.16 * k.sqrt() * ((a - 0.6) / 0.1).tanh() * (1.0 - (a / PI).powi(2))
        },
        frame: stand(),
    }
}

/// Loose blouse with an embroidered yoke.
fn blouse() -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    Gown {
        rows: vec![[0.2, 2.75, 2.25, 0.0, 0.0], [1.6, 2.6, 2.1, 0.0, 0.0], [3.5, 2.85, 2.1, 0.0, -0.05], [5.2, 2.8, 1.9, 0.0, 0.05], [6.3, 2.2, 1.55, 0.0, 0.15], [7.0, 1.55, 1.3, 0.0, 0.15]],
        folds: |a: f64, z: f64| 0.13 * ((3.4 - z) / 3.0).clamp(0.0, 1.0) * (8.0 * a + 0.5).cos(),
        frame: trunk(),
    }
}

/// Bare arm: shoulder, elbow, wrist.
fn arm(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let f = (w - e).unit();
    let mut o = vec![add(union![0.6; Sphere(sh, 1.15), Cone(sh, e, 1.08, 0.82), Cone(e, mix(e, w, 0.3), 0.82, 0.88), Cone(mix(e, w, 0.3), w, 0.88, 0.58)], 0.3)];
    if !cfg.fdm {
        o.push(add(Sphere(e - f * 0.35, 0.55), 0.25));
    }
    // short sleeve with a braided edge
    let (d, c) = ((e - sh).unit(), mix(sh, e, 0.45));
    o.push(add(union![0.5; Sphere(sh, 1.38), Cone(sh, c, 1.36, 1.5)], 0.35));
    o.push(add(hoop(c + d * 0.95, d, 1.18, cfg.pick(0.32, 0.45)), 0.08));
    // bracelets
    for t in cfg.choose(vec![0.76, 0.88], vec![0.82]) {
        o.push(add(hoop(mix(e, w, t), f, 0.68, cfg.pick(0.28, 0.42)), 0.05));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (t, b, p) = (trunk(), basket_frame(), papaya_frame());
    // left: the papaya on her palm. The kit's flag gives the thumb of the other hand (#2186), so it is turned round here
    let n = p.1 .0[2];
    let f = fingers(n);
    let c = p.0 - n * 1.5;
    let (sh, wrist) = (t.p(2.65, 0.1, 6.0), c - f * 1.05);
    let (e, w) = two_bone(sh, wrist, 4.4, 4.2, v(1.0, 0.2, -0.75));
    let mut o = arm(cfg, sh, e, w);
    o.push(add(Cone(w, c - f * 0.3, 0.6, 0.55), 0.2));
    o.extend(open_hand(cfg, c, f, n, 1.0, 0.45, 0.35, false));
    // right: steadies the basket, fingers over the rim
    let d = b.dir(-0.95, -0.32, 0.0);
    let z = 1.2;
    let f = (b.1 * UP + d * ((RIM - FOOT) / DEEP)).unit();
    let n = (d * -1.0).perp(f).unit();
    let c = b.p(0.0, 0.0, z) + d * (FOOT + (RIM - FOOT) * z / DEEP) - n * 0.42;
    let (sh, wrist) = (t.p(-2.6, 0.1, 6.15), c - f * 1.05 - n * 0.1);
    let (e, w) = two_bone(sh, wrist, 4.4, 4.2, v(-1.0, -0.25, 0.1));
    o.extend(arm(cfg, sh, e, w));
    o.push(add(Cone(w, c - f * 0.3, 0.6, 0.55), 0.2));
    o.extend(open_hand(cfg, c, f, n, 1.0, 0.35, 0.3, true));
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    for (s, a, d) in [(1.0, [1.45, 0.3, 1.3], [0.4, -1.0, 0.0]), (-1.0, [-1.35, -0.6, 1.3], [-0.35, -1.0, 0.0])] {
        let (hip, an) = (b.p(s * 1.4, 0.1, 6.0), b.p(a[0], a[1], a[2]));
        o.push(add(union![0.4; Cone(hip, an, 1.3, 0.72), Ellipsoid(mix(hip, an, 0.35) + b.1 * v(0.0, 0.35, 0.0), v(1.1, 1.1, 1.7), M3::ID)], 0.1));
        let (x, y) = bare_foot_ops(cfg, an, b.dir(d[0], d[1], d[2]), b.0[2] - 0.05, 0.95, 1.0);
        o.extend(x);
        o.extend(y);
        o.push(add(hoop(an + UP * 0.55, UP, 0.78, cfg.pick(0.29, 0.42)), 0.05)); // anklet
    }
    let g = skirt();
    let thread = cfg.pick(0.2, 0.32);
    let mut trim = vec![add(g.band(-180.0, 180.0, 2.95, 0.0, cfg.pick(0.32, 0.45)), 0.08)];
    // woven border: a zigzag between two lines, as on the temple walls
    for z in cfg.choose(vec![3.8, 5.9], vec![]) {
        trim.push(add(g.band(-180.0, 180.0, z, 0.0, thread), 0.05));
    }
    let n = cfg.choose(28, 18);
    let zig: Vec<V3> = (0..=2 * n).map(|i| g.on(-180.0 + 180.0 * f64::from(i) / f64::from(n), if i % 2 == 0 { 4.25 } else { 5.45 }, 0.02).0).collect();
    trim.push(add(Tube::new(&zig, &vec![thread; zig.len()], true), 0.05));
    // free edge of the cloth
    trim.push(add(curve(&g.line(&[(37.0, 2.9), (37.0, 5.0), (36.0, 8.0), (33.0, 10.8)], 0.0), &[cfg.pick(0.27, 0.4)]), 0.1));
    // sash with its knot and two fringed ends at her right
    for (z, r) in [(11.0, 0.42), (11.65, 0.42)] {
        trim.push(add(g.band(-180.0, 180.0, z, 0.12, r), 0.1));
    }
    let (q, m) = g.on(-42.0, 11.2, 0.35);
    trim.push(add(Ellipsoid(q, v(0.75, 0.75, 0.62), M3::ID), 0.1));
    for (a, len) in [(-50.0, 4.4), (-37.0, 3.5)] {
        let p = g.line(&[(-42.0, 11.0), (0.5 * (a - 42.0), 10.0), (a, 11.0 - 0.7 * len), (a, 11.0 - len)], 0.22);
        trim.push(add(curve(&p, &[0.42, cfg.pick(0.45, 0.52), 0.52]), 0.08));
        if !cfg.fdm {
            for k in [-3.5, 0.0, 3.5] {
                let p = g.line(&[(a + k, 11.2 - len), (a + k * 1.3, 10.3 - len)], 0.12);
                trim.push(add(Cone(p[0], p[1], 0.27, 0.27), 0.04));
            }
        }
    }
    if !cfg.fdm {
        trim.push(sub(curve(&[q + UP * 0.6 + m * 0.4, q + m * 0.72, q - UP * 0.6 + m * 0.4], &[0.12]), 0.06));
    }
    // fruit knife in a sheath at her left hip
    let k = g.line(&[(68.0, 12.0), (70.0, 10.9), (73.0, 7.6)], 0.45);
    trim.push(add(Cone(k[1], k[2], 0.55, cfg.pick(0.36, 0.5)), 0.08));
    trim.push(add(Cone(k[1], k[0] + UP * 0.9, cfg.pick(0.38, 0.5), cfg.pick(0.44, 0.55)), 0.04));
    trim.push(add(hoop(k[1], k[1] - k[2], 0.5, cfg.pick(0.24, 0.36)), 0.04));
    o.push(add(g, 0.08));
    o.extend(trim);

    let g = blouse();
    let mut trim = Vec::new();
    for s in [-1.0, 1.0] {
        trim.push(add(t.ell([s * 1.1, -1.35, 3.8], [1.15, 0.9, 1.05]), 0.7));
        // flowers on the yoke, front and back
        for (a, z) in [(24.0, 5.55), (156.0, 5.7)] {
            let (q, m) = g.on(s * a, z, 0.02);
            if cfg.fdm {
                trim.push(add(Sphere(q, 0.42), 0.05));
                continue;
            }
            let w = basis(m, UP);
            for x in round(5, 0.3) {
                trim.push(add(Sphere(q + (w.0[0] * x.cos() + w.0[1] * x.sin()) * 0.38, 0.23), 0.03));
            }
            trim.push(add(Sphere(q + m * 0.1, 0.22), 0.02));
        }
        // creases from the raised and the outstretched arm
        for (a, z) in [(62.0, 3.6), (70.0, 2.6)] {
            trim.push(sub(curve(&g.line(&[(s * a, z + 0.7), (s * (a - 22.0), z), (s * (a - 48.0), z - 0.9)], 0.0), &[0.12, cfg.pick(0.2, 0.26), 0.1]), 0.18));
        }
    }
    trim.push(add(g.band(-180.0, 180.0, 6.75, 0.05, cfg.pick(0.32, 0.45)), 0.06));
    o.push(add(t.cone([-2.2, 0.1, 6.0], [2.2, 0.1, 6.0], 1.2, 1.2), 0.3));
    o.push(add(Cone(t.p(0.0, 0.15, 6.3), head_frame().p(0.0, 0.45, -1.0), 1.12, 0.98), 0.25));
    o.push(add(g, 0.3));
    o.extend(trim);
    // seeds on a string round her neck
    let (r, k) = (cfg.pick(0.32, 0.46), cfg.choose(15, 9));
    let c = blouse();
    let string: Vec<V3> = linspace(-95.0, 95.0, k).map(|a: f64| c.on(a, 6.75 - 0.85 * a.to_radians().cos().max(0.0), 0.2).0).collect();
    o.push(add(curve(&string, &[cfg.pick(0.2, 0.34)]), 0.05));
    o.extend(string.iter().map(|&q| add(Sphere(q, r), 0.03)));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.78, 2.15, 2.1]), 0.2),
        add(l.ell([0.0, -0.7, -0.7], [1.45, 1.33, 1.5]), 0.55),
        add(l.ell([0.0, -1.5, -1.95], [0.5, 0.42, 0.38]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.0, -1.45, -0.72], [0.58, 0.5, 0.48]), 0.25)); // cheeks lifted by the smile
        o.push(sub(l.ell([s * 0.72, -2.15, 0.08], [0.52, 0.34, 0.36]), 0.2));
        o.push(add(l.ell([s * 0.72, -1.7, 0.04], [0.46, 0.34, 0.38]), 0.03));
        if !cfg.fdm {
            // she looks at the customer, a little to her left
            o.push(sub(l.sphere([s * 0.72 + 0.08, -2.07, 0.04], 0.17), 0.02));
            for (h, r) in [(0.38, 0.13), (-0.32, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7).map(|a: f64| { let (n, c) = a.to_radians().sin_cos(); [s * (0.74 + 0.47 * n), -1.98 + 0.2 * n.abs(), 0.03 + h * c] }).collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
        }
        o.push(add(l.tube(&[[s * 0.32, -1.98, 0.68], [s * 0.8, -1.9, 0.88], [s * 1.3, -1.5, 0.6]], &[cfg.pick(0.14, 0.22), cfg.pick(0.16, 0.24), 0.1]), 0.06));
        o.push(add(l.sphere([s * 0.24, -2.16, -0.6], 0.2), 0.1));
        // ear with a big disc in it
        o.push(add(l.ell_r([s * 1.82, 0.05, -0.15], [cfg.pick(0.3, 0.42), 0.42, 0.62], rot(-10.0, 0.0, s * 18.0)), 0.1));
        let (a, d) = (l.p(s * 1.85, -0.15, -1.05), l.dir(s, -0.55, 0.0));
        o.push(add(Disc(a - d * 0.4, a + d * 0.4, 0.68, 0.12), 0.05));
        if !cfg.fdm {
            o.push(sub(hoop(a + d * 0.42, d, 0.38, 0.1), 0.03));
        }
    }
    o.push(add(l.cone([0.0, -1.9, 0.22], [0.0, -2.28, -0.48], 0.2, 0.26), 0.14));
    o.push(add(l.sphere([0.0, -2.33, -0.55], 0.29), 0.1));
    // calling her wares: a wide smile, the upper teeth showing
    o.push(add(l.ell([0.0, -1.68, -1.25], [0.82, 0.45, 0.48]), 0.2));
    o.push(sub(l.tube(&[[-0.66, -1.98, -1.02], [0.0, -2.2, -1.3], [0.66, -1.98, -1.02]], &[0.1, cfg.pick(0.32, 0.34), 0.1]), 0.05));
    if !cfg.fdm {
        o.push(add(l.tube(&[[-0.42, -1.82, -1.02], [0.0, -1.95, -1.08], [0.42, -1.82, -1.02]], &[0.13, 0.15, 0.13]), 0.02));
    }

    // hair drawn back from a parting into a braid
    let teeth = cfg.pick(13.0, 8.0);
    let comb = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let (x, z) = (q[0].abs(), q[2] + 0.35 * q[1]);
        0.1 * (x / 0.6).min(1.0) * (teeth * 0.5 * z.atan2(x) * 2.0).sin()
    };
    o.push(add(Displace(l.ell([0.0, 0.62, 0.5], [2.1, 2.25, 2.15]), comb, 0.1), 0.08));
    o.push(add(l.ell([0.0, 1.6, -0.8], [1.45, 1.2, 1.5]), 0.4));
    let t = trunk();
    let p = spline(&[l.p(-0.4, 2.3, -0.9), l.p(-0.9, 2.75, -2.6), t.p(-1.0, 2.35, 6.0), t.p(-1.1, 2.3, 3.6), t.p(-1.15, 2.55, 1.4)], 8);
    let w = cfg.pick(0.85, 0.92);
    let mut run = 1.0;
    let end = p.len() - 1;
    for i in 1..=end {
        run += (p[i] - p[i - 1]).len();
        if run < w * 0.85 {
            continue;
        }
        run = 0.0;
        let k = w * (1.0 - 0.25 * i as f64 / end as f64);
        let d = (p[i] - p[i - 1]).unit();
        let m = basis(d, v(0.0, 1.0, 0.0));
        for s in [-1.0, 1.0] {
            let lean = (d + m.0[0] * (s * 0.62)).unit();
            o.push(add(Ellipsoid(p[i] - m.0[0] * (s * k * 0.45), v(0.62, 0.75, 0.95) * k, basis(lean, v(0.0, 1.0, 0.0))), cfg.pick(0.04, 0.12)));
        }
    }
    // ribbon and tuft
    let d = (p[end] - p[end - 3]).unit();
    o.push(add(hoop(p[end], d, 0.42, cfg.pick(0.34, 0.45)), 0.05));
    o.push(add(curve(&[p[end] - d * 0.6, p[end] + d * 0.7, p[end] + d * 1.7], &[0.42, 0.55, cfg.pick(0.3, 0.5)]), 0.06));
    o
}

// ---- the stall ----

fn basket(cfg: &Cfg) -> Vec<Op> {
    let (l, h) = (basket_frame(), head_frame());
    // pad of twisted cloth
    let c = h.p(0.0, 0.45, 2.65);
    let mut o = vec![add(Disc(c - UP * 0.3, c + UP * 0.8, 1.7, 0.1), 0.0), add(hoop(c, UP, 1.6, 0.68), 0.08)];
    if !cfg.fdm {
        for a in round(14, 0.2) {
            let (s, k) = a.sin_cos();
            let q = |r: f64, z: f64, t: f64| c + v(r * (k - t * s), r * (s + t * k), z);
            o.push(sub(curve(&[q(1.95, 0.6, -0.08), q(2.32, 0.0, 0.0), q(1.95, -0.6, 0.08)], &[0.11]), 0.06));
        }
    }
    // wickerwork: every row goes in front of the stakes that the row below passes behind
    let (n, rows) = (cfg.pick(15.0, 10.0), cfg.pick(5.0, 4.0));
    let amp = cfg.pick(0.14, 0.15);
    let wall = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let (r, a, u) = (q[0].hypot(q[1]), q[1].atan2(q[0]), (q[2] / DEEP).clamp(0.0, 1.0));
        let k = u * rows;
        let (row, y) = (k.floor(), k - k.floor());
        let over = (n * a + PI * row).sin();
        let edge = FOOT + (RIM - FOOT) * u + amp * (PI * y).sin() * (0.4 + 0.6 * over) - 0.05;
        smax((r - edge) * 0.8, (q[2] - DEEP).max(-q[2]), 0.25)
    };
    let e = V3::splat(RIM + 0.6);
    let m = l.p(0.0, 0.0, DEEP / 2.0);
    o.push(add(Func(wall, m - e, m + e), 0.05));
    // rim of two canes wound round each other, a cane at the foot
    let turn = cfg.pick(18.0, 11.0);
    let t = cfg.pick(0.32, 0.45);
    for ph in [0.0, PI] {
        let p: Vec<V3> = linspace(0.0, TAU, cfg.choose(145, 97)).map(|a: f64| {
            let (s, c) = (turn * a + ph).sin_cos();
            let r = RIM + 0.24 * c;
            l.p(r * a.cos(), r * a.sin(), DEEP + 0.24 * s)
        }).collect();
        o.push(add(Tube::new(&p, &vec![t; p.len()], true), 0.05));
    }
    o.push(add(hoop(l.p(0.0, 0.0, 0.15), l.1 * UP, FOOT, cfg.pick(0.32, 0.45)), 0.06));

    // the goods, heaped round the coati
    o.push(add(l.ell([0.0, 0.0, DEEP - 0.1], [4.35, 4.35, 0.95]), 0.05));
    let q = |x: f64, y: f64, z: f64, m: M3| Local(l.p(x, y, DEEP + z), l.1 * m, 1.0);
    o.extend(pineapple(cfg, &q(-2.1, 2.3, 0.1, rot(-16.0, -24.0, 0.0)), 1.3, 2.9));
    o.extend(melon(cfg, &q(2.95, 1.9, 0.75, rot(20.0, 30.0, 0.0)), 1.45));
    o.extend(bananas(cfg, &q(1.9, -1.9, 0.95, rot(0.0, 22.0, -28.0)), cfg.choose(4, 3), 3.5));
    o.extend(half_papaya(cfg, &q(-2.0, -2.55, 0.85, rot(38.0, 0.0, -38.0))));
    for (x, y, z, r, a) in [(0.1, -3.15, 0.65, 0.95, 20.0), (-3.35, -0.1, 0.6, 0.98, 100.0), (3.4, -0.2, 0.5, 0.85, 60.0), (-0.2, 3.45, 0.55, 0.9, 200.0), (-0.95, -1.7, 1.05, 0.85, 150.0), (1.3, 3.1, 0.6, 0.8, 0.0)] {
        o.extend(mango(cfg, &q(x, y, z, rot(12.0, -10.0, a)), r));
    }
    // what is left of an earlier banana, slung over the rim
    let r = |a: f64, r: f64, z: f64| { let (s, c) = f64::to_radians(a).sin_cos(); l.p(r * s, -r * c, DEEP + z) };
    let t = cfg.pick(0.34, 0.52);
    for (a, len) in [(-16.0, 1.7), (-5.0, 2.3), (6.0, 1.5)] {
        o.push(add(curve(&[r(-5.0, 4.1, 0.6), r(0.5 * (a - 5.0), 4.75, 0.55), r(a, 5.0, 0.0 - 0.3 * len), r(a, 4.75, -len)], &[t * 1.2, t * 1.15, t, cfg.pick(0.28, 0.5)]), 0.08));
    }
    o.push(add(Cone(r(-5.0, 4.2, 0.6), r(-5.0, 3.6, 1.0), 0.46, cfg.pick(0.32, 0.5)), 0.08));
    o
}

/// Reed mat with the rest of the stock and the takings: a bowl of cacao beans.
fn mat(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-4.6, -4.9, 0.3), rot(0.0, 0.0, 25.0), 1.0);
    let (hx, hy) = (3.4, 2.8);
    let (pitch, amp) = (cfg.pick(0.8, 1.2), cfg.pick(0.09, 0.08));
    let weave = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let (s, c) = ((q[0] * PI / pitch).sin(), (q[1] * PI / pitch).sin());
        let top = 0.4 + amp * (3.0 * s * c).tanh();
        smax((q[0].abs() - hx).max(q[1].abs() - hy), (q[2] - top).max(-0.6 - q[2]) * 0.8, 0.12)
    };
    let e = V3::splat(4.8);
    let mut o = vec![add(Func(weave, l.0 - e, l.0 + e), 0.03)];
    let k = cfg.choose(11, 6);
    for s in [-1.0, 1.0] {
        for y in linspace(-hy + 0.3, hy - 0.3, k) {
            o.push(add(l.cone([s * (hx - 0.2), y, 0.15], [s * (hx + 0.55), y + 0.12 * (y * 5.0).sin(), 0.08], cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4)), 0.04)); // fringe
        }
    }
    let q = |x: f64, y: f64, z: f64, m: M3| Local(l.p(x, y, z), l.1 * m, 1.0);
    o.extend(pineapple(cfg, &q(-1.95, 1.35, 0.25, rot(3.0, -5.0, 10.0)), 1.4, 3.3));
    for (x, y, z, a) in [(0.45, 1.65, 1.15, 0.0), (2.35, 1.6, 1.15, 70.0), (1.4, 0.1, 1.15, 140.0), (1.4, 1.1, 2.55, 30.0)] {
        o.extend(mango(cfg, &q(x, y, z, rot(8.0, 6.0, a)), 0.98)); // a pyramid
    }
    o.extend(melon(cfg, &q(-2.0, -1.35, 1.35, rot(-14.0, 10.0, 0.0)), 1.25));
    // the bowl
    let c = q(1.1, -1.75, 0.3, M3::ID);
    o.push(add(Clip(c.sphere([0.0, 0.0, 1.3], 1.35), Disc(c.p(0.0, 0.0, -0.1), c.p(0.0, 0.0, 1.15), 3.0, 0.05), 0.08), 0.06));
    o.push(add(hoop(c.p(0.0, 0.0, 1.05), UP, 1.25, cfg.pick(0.28, 0.42)), 0.05));
    o.push(sub(c.ell([0.0, 0.0, 1.35], [1.02, 1.02, 0.5]), 0.05));
    let mut rng = Rng::new(1826);
    for (n, r) in cfg.choose(vec![(6, 0.62), (1, 0.0)], vec![(3, 0.45)]) {
        for a in round(n, 0.4) {
            let b = c.p(r * a.cos(), r * a.sin(), 0.95 + 0.1 * f64::from(u8::from(r == 0.0)));
            let e = cfg.pick(1.0, 1.35);
            o.push(add(Ellipsoid(b, v(0.42, 0.27, 0.27) * e, rot(rng.uniform(-15.0, 15.0), rng.uniform(-15.0, 15.0), rng.uniform(0.0, 180.0))), 0.02));
        }
    }
    o
}

/// Plaza paving with a fern in a joint and the cores that came down from the basket.
fn plaza(cfg: &Cfg) -> Vec<Op> {
    let slabs = stones(4.2, 1826, cfg.pick(0.3, 0.42), 0.3);
    let mut o = vec![ground(base_dims(DIAM).2, 1.0, move |x, y| 0.12 + slabs(x, y))];
    let c = at(-6.9, 4.6, 0.25);
    o.push(add(Sphere(c, 0.7), 0.15));
    for (i, a) in round(cfg.choose(8, 6), 0.3).enumerate() {
        let k = (i % 2) as f64;
        let d = v(a.cos(), a.sin(), 0.9 + 0.7 * k);
        o.push(add(Leaf::new(c, d, UP, 3.1 - 0.4 * k, 0.72, cfg.pick(0.4, 0.56), 0.9), 0.12));
    }
    // mango stone and a peel with its ends in the air, behind her
    o.push(add(Ellipsoid(at(5.9, 6.6, 0.5), v(0.95, 0.6, 0.45), rot(0.0, 0.0, 35.0)), 0.05));
    let c = at(-1.6, 8.6, 0.55);
    for a in round(4, 0.5) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[c + UP * 0.25, c + d * 0.8 + UP * 0.1, c + d * 1.7 - UP * 0.05], &[cfg.pick(0.42, 0.55), cfg.pick(0.4, 0.55), cfg.pick(0.29, 0.5)]), 0.08));
    }
    o.push(add(Cone(c, c + v(0.15, 0.1, 0.95), 0.4, cfg.pick(0.29, 0.5)), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = plaza(cfg);
    ops.extend(mat(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(basket(cfg));
    ops.extend(arms(cfg));
    ops.extend(half_papaya(cfg, &papaya_frame()));
    ops.extend(thief(cfg));
    ops.extend(beggar(cfg));
    let mut built: Built = finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into();
    let b = basket_frame();
    // top of the coati's ears
    built.info.push(("height", b.p(0.25, 0.75, DEEP + 0.55 + 0.95 * 5.4)[2] - H));
    Ok(built)
}
