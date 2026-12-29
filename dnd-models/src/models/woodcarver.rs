//! Woodcarver (#1698), Medium NPC, 25 mm base: an elf kneels before a living stump and brings an owl out of it with mallet
//! and chisel. The model does not hold its pose: the little owl has flown onto her head to see how the portrait is coming on.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::fungi::{bracket, toadstool};
use crate::kits::rustic::{arm, Hold};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// The ground under her hips; she faces the stump (-Y of the frame).
fn stand() -> Local {
    Local(at(-5.0, 2.2, 0.25), rot(0.0, 0.0, 60.0), 1.0)
}
/// Trunk from the pelvis up, leaning toward the work.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.0, 5.9), b.r * rot(0.0, 0.0, -10.0) * rot(10.0, 0.0, 0.0), 1.0)
}
/// Head, turned a little to the viewer, eyes on the edge of the chisel.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 9.5), rot(0.0, 0.0, 50.0) * rot(17.0, -4.0, 0.0), 0.95)
}
/// Middle of the stump and the height of its top.
const STUMP: V3 = v(4.9, -2.2, H);
const TOP: f64 = 4.5;
/// The carved owl, looking out at the viewer.
fn owl_frame() -> Local {
    Local(STUMP + UP * TOP, rot(0.0, 0.0, -16.0), 1.0)
}
/// Edge of the chisel, on the rough wing, and the direction from there to the butt of its handle.
fn edge() -> V3 {
    owl_frame().p(-2.75, -0.35, 4.9)
}
fn chisel_axis() -> V3 {
    v(-0.82, 0.2, 0.53).unit()
}
/// The right fist on the mallet, and the direction of its head.
fn mallet() -> (V3, V3) {
    (at(-7.2, -4.0, 11.6), v(-0.3, -0.2, 0.93).unit())
}

// ---------------------------------------------------------------- stump and carving

/// Radius of the stump at an angle and a height: roots at the foot.
fn girth(a: f64, z: f64) -> f64 {
    3.0 + 1.9 * (-z.max(0.0) / 1.0).exp() * (0.55 + 0.45 * (5.0 * a + 0.6).cos()) + 0.12 * (2.0 * a + 1.0).cos()
}

fn stump(cfg: &Cfg) -> Vec<Op> {
    let deep = cfg.pick(0.2, 0.16);
    let rough = Noise2::new(0.8, 1698);
    let wood = move |p: V3| {
        let q = p - STUMP;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        // bark in long plates
        let bark = deep * (1.0 - (6.5 * a + 0.9 * (0.9 * q[2]).sin()).sin().abs() / 0.35).clamp(0.0, 1.0) - 0.09 * rough.at(3.0 * a, 0.7 * q[2]);
        // rings on the cut
        let ring = rings(r, a);
        smax((r - girth(a, q[2]) + bark) * 0.7, q[2] - TOP + ring, 0.2)
    };
    let e = 5.2;
    let mut o = vec![add(Func(wood, STUMP - v(e, e, 0.6), STUMP + v(e, e, TOP + 0.3)), 0.08)];
    // a living shoot with leaves on the side toward the viewer
    let (s, c) = (-1.15f64).sin_cos();
    let q = |r: f64, z: f64, t: f64| STUMP + v(r * c - t * s, r * s + t * c, z);
    let twig = [q(2.7, 2.2, 0.0), q(3.7, 2.7, 0.1), q(4.1, 3.9, 0.2), q(3.9, 5.1, 0.5)];
    o.push(add(curve(&twig, &[cfg.pick(0.42, 0.52), cfg.pick(0.36, 0.5), cfg.pick(0.32, 0.48)]), 0.12));
    for (p, d, n) in [(twig[1], v(0.7, -0.5, 0.5), v(0.3, -0.6, 0.8)), (twig[2], v(-0.8, -0.5, 0.4), v(-0.2, -0.7, 0.7)), (twig[3], v(0.3, -0.4, 0.9), v(0.1, -1.0, -0.2))] {
        let d = d.unit();
        let m = basis(d, n);
        o.push(add(Ellipsoid(p + d * 0.95, v(0.72, cfg.pick(0.3, 0.45), 1.15), m), 0.08));
        if !cfg.fdm {
            o.push(sub(Cone(p + d * 0.2 + m.0[1] * 0.34, p + d * 1.9 + m.0[1] * 0.3, 0.09, 0.09), 0.03));
        }
    }
    // bracket fungus on the bark, toadstools between the roots
    let a = -2.35f64;
    for (da, z, w) in [(0.0, 1.9, 0.95), (0.25, 2.9, 0.75)] {
        let out = v((a + da).cos(), (a + da).sin(), 0.0);
        o.extend(bracket(STUMP + out * 2.85 + UP * z, out, w, cfg.pick(0.35, 0.48)));
    }
    for (x, y, h, r) in [(0.4, -7.3, 2.1, 1.05), (1.7, -8.6, 1.5, 0.85), (-0.9, -8.3, 1.2, 0.75)] {
        o.extend(toadstool(cfg, x, y, H + 0.25, h, r, (0.25, -0.2)));
    }
    o
}

/// Depth of the year rings.
fn rings(r: f64, a: f64) -> f64 {
    0.05 * (TAU * (r + 0.06 * (3.0 * a).cos()) / 0.62).cos()
}

/// The owl in the wood: finished on its left side, still a block with the marks of the gouge on its right.
fn carving(cfg: &Cfg) -> Vec<Op> {
    let l = owl_frame();
    let mut o = Vec::new();
    // the block it still stands in, cut in facets
    let facet = Noise2::new(1.0, 1699);
    let block = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let k = PI / 4.0;
        let b = (a / k).round() * k;
        let flat = r * (a - b).cos();
        let w = 2.55 - 0.3 * q[2] + 0.1 * facet.at(a * 2.0, q[2] * 1.5);
        smax(flat - w, q[2] - 1.5, 0.15) * 0.85
    };
    o.push(add(Func(block, l.p(0.0, 0.0, 0.0) - v(3.5, 3.5, 0.5), l.p(0.0, 0.0, 0.0) + v(3.5, 3.5, 1.9)), 0.05));
    // breast with rows of feathers
    let (row, wide) = (cfg.pick(0.72, 1.0), cfg.pick(0.85, 1.2));
    let lift = cfg.pick(0.17, 0.15);
    let breast = move |p: V3| {
        let q = l.local(p) - v(0.0, 0.0, 3.35);
        let k = v(q[0] / 2.05, q[1] / 1.85, q[2] / 3.2);
        let a = q[0].atan2(-q[1]);
        let i = (q[2] / row).floor();
        let u = (1.95 * a / wide + 0.5 * i).fract().abs() - 0.5;
        // each feather stands out at its lower, rounded end
        let t = q[2] / row - i;
        let feather = lift * (1.0 - t - 1.6 * u * u).clamp(0.0, 1.0) * if q[1] < 0.6 { 1.0 } else { 0.0 };
        (k.len() - 1.0) * 1.85 * 0.8 - feather
    };
    o.push(add(Func(breast, l.p(0.0, 0.0, 3.35) - V3::splat(3.6), l.p(0.0, 0.0, 3.35) + V3::splat(3.6)), 0.12));
    // head
    o.push(add(l.ell([0.0, -0.1, 6.55], [2.0, 1.75, 1.65]), 0.25));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.15, -0.45, 7.5], [s * 1.75, -0.65, 8.7], 0.65, cfg.pick(0.3, 0.46)), 0.15));
        // disc of the face, eye, heavy brow
        let e = [s * 0.82, -1.55, 6.6];
        let n = l.dir(s * 0.35, -1.0, 0.0);
        o.push(add(l.sphere([s * 0.8, -1.3, 6.6], 0.8), 0.1));
        o.push(add(hoop(l.p(e[0], e[1] - 0.2, e[2]), n, 0.85, cfg.pick(0.27, 0.4)), 0.05));
        o.push(add(l.sphere([e[0] + s * 0.05, e[1] - 0.45, e[2]], 0.42), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([e[0] + s * 0.07, e[1] - 0.88, e[2]], 0.17), 0.02));
        }
        o.push(add(l.tube(&[[s * 0.12, -2.05, 6.9], [s * 0.8, -1.95, 7.5], [s * 1.7, -1.15, 8.1]], &[cfg.pick(0.3, 0.44), cfg.pick(0.36, 0.46), cfg.pick(0.28, 0.44)]), 0.08));
        // toes on the block
        for x in cfg.choose(vec![0.45, 0.95, 1.45], vec![0.55, 1.35]) {
            let r = cfg.pick(0.33, 0.45);
            o.push(add(l.tube(&[[s * x * 0.9, -1.45, 1.55], [s * x, -2.0, 1.55], [s * x, -2.3, 1.1]], &[r, r, cfg.pick(0.27, 0.42)]), 0.05));
        }
    }
    o.push(add(l.tube(&[[0.0, -1.7, 6.65], [0.0, -2.35, 6.25], [0.0, -2.2, 5.75]], &[0.42, 0.38, cfg.pick(0.26, 0.42)]), 0.06));
    // the finished wing: coverts in two rows, long quills below
    o.push(add(l.ell_r([1.95, 0.2, 3.7], [0.65, 1.45, 2.4], rot(8.0, -6.0, 0.0)), 0.1));
    let r = cfg.pick(0.36, 0.5);
    for (z, n, len) in [(5.0, cfg.choose(4, 3), 1.3), (3.9, cfg.choose(4, 3), 1.5), (2.7, cfg.choose(5, 3), 2.0)] {
        for y in linspace(-1.05, 1.35, n) {
            let x = 2.5 - 0.22 * (y - 0.2) * (y - 0.2) + 0.05 * (5.0 - z);
            o.push(add(l.tube(&[[x, y, z], [x + 0.18, y + 0.15, z - 0.55 * len], [x + 0.02, y + 0.35, z - len]], &[r, r * 1.1, cfg.pick(0.27, 0.45)]), 0.04));
        }
    }
    // the rough one: a slab with flats, a shoulder sawn square, grooves of the gouge
    let slab = Local(l.p(-1.95, 0.2, 3.7), l.r * rot(6.0, 5.0, 0.0), 1.0);
    o.push(add(slab.cuboid([0.0, 0.0, 0.0], [0.85, 1.45, 2.35], 0.12), 0.04));
    for (y, z, tilt) in [(-0.95, 1.5, 24.0), (0.1, 1.75, 10.0), (1.05, 1.35, -14.0), (-0.8, -0.1, 20.0), (0.35, 0.1, 4.0), (-0.55, -1.45, 16.0), (0.75, -1.3, -8.0)] {
        let (s, c) = f64::to_radians(tilt).sin_cos();
        o.push(sub(slab.cone([-1.12, y + 0.55 * s, z + 0.55 * c], [-1.02, y - 0.55 * s, z - 0.55 * c], 0.38, 0.42), 0.04));
    }
    // cut where the chisel stands, the chip still rolling off it
    let (e, a) = (edge(), chisel_axis());
    let side = a.cross(UP).unit();
    o.push(add(curve(&[e - UP * 0.5 + a * 0.05, e - UP * 0.9 + a * 0.65, e - UP * 1.5 + a * 0.75, e - UP * 1.6 + a * 0.2 + side * 0.2], &[cfg.pick(0.32, 0.46)]), 0.06));
    o
}

// ---------------------------------------------------------------- the carver

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let l = head_frame();
    let mut o = Vec::new();
    // left foot set forward beside the roots
    let (hip, ankle) = (t.p(1.25, 0.0, 0.0), b.p(2.5, -3.5, 1.05));
    let (k, a) = two_bone(hip, ankle, 4.5, 4.4, b.dir(0.15, -1.0, 0.7));
    o.push(add(union![0.4; Cone(hip, k, 1.5, 1.12), Cone(k, a, 1.1, 0.72)], 0.25));
    o.extend(shoe(a, b.dir(0.25, -1.0, 0.0), 0.92));
    o.push(add(Cone(mix(k, a, 0.45), a, 1.05, 0.9), 0.08));
    o.push(add(hoop(mix(k, a, 0.45), a - k, 1.0, cfg.pick(0.32, 0.44)), 0.06));
    // right knee on the ground, the toes tucked under behind it
    let (hip, k, a, toe) = (t.p(-1.25, 0.0, 0.0), b.p(-1.7, -0.6, 1.0), b.p(-1.75, 3.5, 1.9), b.p(-1.75, 4.0, 0.5));
    o.push(add(union![0.4; Cone(hip, k, 1.5, 1.12), Cone(k, a, 1.1, 0.75)], 0.25));
    o.push(add(Cone(mix(k, a, 0.45), a, 1.05, 0.9), 0.08));
    o.push(add(hoop(mix(k, a, 0.45), a - k, 1.0, cfg.pick(0.32, 0.44)), 0.06));
    o.push(add(union![0.3; Cone(a, toe, 0.95, 0.75), Cone(toe, toe - b.dir(0.0, 1.0, 0.0) * 0.9 - UP * 0.1, 0.72, 0.62)], 0.12));

    let tunic = Gown {
        rows: vec![[-2.6, 3.15, 3.1, 0.0, -0.2], [-1.2, 2.75, 2.6, 0.0, -0.1], [0.4, 2.35, 2.05, 0.0, 0.0], [2.0, 2.05, 1.75, 0.0, 0.0], [4.0, 2.4, 1.95, 0.0, -0.05], [5.6, 2.35, 1.7, 0.0, 0.15], [6.9, 1.4, 1.25, 0.0, 0.1]],
        folds: |a: f64, z: f64| ((1.2 - z) / 3.0).clamp(0.0, 1.0) * 0.24 * (7.0 * a + 0.5).cos(),
        frame: t,
    };
    let mut trim = vec![
        // hem with a leaf edge, belt
        add(tunic.band(-180.0, 180.0, -2.4, 0.0, cfg.pick(0.3, 0.42)), 0.1),
        add(tunic.band(-180.0, 180.0, 1.5, 0.0, cfg.pick(0.38, 0.5)), 0.08),
        add(tunic.band(-180.0, 180.0, 6.5, 0.0, cfg.pick(0.32, 0.44)), 0.08),
    ];
    for a in linspace(-160.0, 180.0, cfg.choose(18, 11)) {
        let (p, n) = tunic.on(a, -2.4, 0.0);
        trim.push(add(Cone(p, p - UP * 0.6 + n * 0.12, cfg.pick(0.45, 0.55), cfg.pick(0.27, 0.45)), 0.08));
    }
    // tool roll across the chest, from the right shoulder to the left hip and round the back: a band with pockets
    let roll = [(-52.0, 6.0), (-28.0, 5.0), (-4.0, 3.9), (22.0, 2.9), (52.0, 2.2), (90.0, 1.9), (130.0, 2.6), (165.0, 3.9), (195.0, 5.0), (228.0, 6.0), (270.0, 6.35), (308.0, 6.0)];
    let rt = cfg.pick(0.42, 0.5);
    for dz in [-0.45, 0.0, 0.45] {
        trim.push(add(curve(&tunic.line(&roll.map(|(a, z)| (a, z + dz)), 0.12), &[rt]), 0.08));
    }
    for (i, a) in cfg.choose(vec![-36.0, -18.0, 0.0, 18.0, 36.0], vec![-30.0, 0.0, 30.0]).into_iter().enumerate() {
        let z = interp(a, &roll[..6]);
        let (p, n) = tunic.on(a, z, 0.42);
        let up = (t.r.0[2] + t.r.0[0] * 0.35).perp(n).unit();
        let r = cfg.pick(0.38, 0.5);
        // pocket, and the handle of a gouge in it
        trim.push(add(Cone(p - up * 0.7, p + up * 0.35, r + 0.1, r + 0.1), 0.06));
        trim.push(add(Cone(p + up * 0.3, p + up * (1.25 + 0.25 * (i % 2) as f64), r * 0.8, r * 1.05), 0.03));
    }
    o.push(add(Cone(t.p(0.0, 0.15, 6.2), l.p(0.0, 0.35, -1.2), 1.0, 0.92), 0.3));
    o.push(add(tunic, 0.2));
    o.extend(trim);

    let (e, a) = (edge(), chisel_axis());
    let rh = cfg.r_haft(0.45);
    let (m, d) = mallet();
    let left = Hold { c: e + a * 2.8, axis: a, rh, out: b.dir(0.8, 0.5, -0.3), thumb: 1.0 };
    let right = Hold { c: m, axis: d, rh, out: b.dir(0.4, 0.91, 0.0), thumb: 1.0 };
    o.extend(arm(cfg, t.p(2.45, 0.1, 5.5), left, v(0.2, 0.9, -0.8), 0.95, 0.92).0);
    o.extend(arm(cfg, t.p(-2.45, 0.1, 5.5), right, b.dir(0.0, 1.0, -0.5), 0.95, 0.92).0);
    // chisel: handle with a ring at the butt, blade that widens to the edge
    o.push(add(Cone(e + a * 1.8, e + a * 4.5, rh, rh + 0.12), 0.05));
    o.push(add(hoop(e + a * 4.35, a, rh + 0.08, cfg.pick(0.26, 0.36)), 0.04));
    o.push(add(Cone(e + a * 0.9, e + a * 2.0, cfg.pick(0.32, 0.46), cfg.pick(0.34, 0.46)), 0.05));
    o.push(add(Cuboid(e + a * 0.45, v(0.62, cfg.pick(0.27, 0.42), 0.8), 0.08, basis(a, UP)), 0.06));
    // carver's mallet: a turned barrel on its handle
    o.push(add(Cone(m - d * 1.7, m + d * 2.2, rh, rh), 0.05));
    o.push(add(Cone(m - d * 1.8, m - d * 1.6, rh + 0.16, rh + 0.16), 0.06));
    let barrel = move |p: V3| {
        let q = p - m - d * 3.55;
        let z = q.dot(d);
        let r = (q - d * z).len();
        smax(r - 1.45 - 0.06 * z + 0.05 * z * z, z.abs() - 1.75, 0.2) * 0.9
    };
    let c = m + d * 3.55;
    o.push(add(Func(barrel, c - V3::splat(2.6), c + V3::splat(2.6)), 0.05));
    for z in [-1.0, 1.0] {
        o.push(add(hoop(c + d * z, d, 1.42 + 0.06 * z - 0.05, cfg.pick(0.25, 0.36)), 0.04));
    }
    o
}

/// Lips pressed together, long ears, hair drawn back into a braid that hangs to the belt.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let face = Woman {
        look: (0.05, -0.12),
        brows: [0.05, 0.2],
        nose: (0.5, 0.25),
        broad: 0.92,
        mouth: [[-0.45, -1.98, -1.36], [-0.15, -2.1, -1.33], [0.15, -2.1, -1.33], [0.48, -1.96, -1.27]],
    };
    let mut o = woman(cfg, &l, &face);
    for s in [-1.0, 1.0] {
        // ears through the hair
        o.push(add(l.tube(&[[s * 1.65, -0.1, -0.25], [s * 2.35, 0.45, 0.35], [s * 3.0, 1.35, 1.15]], &[0.6, 0.48, cfg.pick(0.28, 0.46)]), 0.1));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 1.98, -0.42, 0.0], [s * 2.5, 0.25, 0.55]], &[0.24, 0.13]), 0.06));
        }
        // strands combed back
        for (i, z) in cfg.choose(vec![0.1, 0.8, 1.4], vec![0.3, 1.2]).into_iter().enumerate() {
            o.push(add(l.tube(&[[s * (1.75 - 0.4 * z), -0.8 + 0.2 * z, 0.75 + 0.8 * z], [s * (1.9 - 0.35 * z), 0.7, 0.6 + 0.85 * z], [s * 0.9, 2.2, 0.1 + 0.4 * i as f64], [0.0, 2.5, -0.5]], &[cfg.pick(0.33, 0.5)]), 0.1));
        }
    }
    let t = trunk();
    let line = [l.p(0.0, 2.3, -0.3), l.p(0.0, 2.75, -1.6), t.p(0.1, 2.35, 5.4), t.p(0.3, 2.45, 3.2), t.p(0.4, 2.75, 0.9), t.p(0.3, 3.2, -0.6)];
    o.extend(plait(cfg, &line, t.dir(0.0, 1.0, 0.0), 0.95));
    o
}

/// The model, on her head: it leans over her brow and tilts its own head to look at the likeness.
fn critic(cfg: &Cfg) -> Vec<Op> {
    let h = head_frame();
    let c = h.p(0.0, 0.35, 2.12);
    let l = Local(c, rot(0.0, 0.0, 42.0) * rot(16.0, 0.0, 0.0), 1.0);
    let f = Local(l.p(0.0, -0.45, 2.55), l.r * rot(8.0, 24.0, 0.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.15, 1.1], [1.15, 1.2, 1.45]), 0.08),
        add(f.ell([0.0, 0.0, 0.15], [1.25, 1.1, 1.0]), 0.12),
        // tail down over the hair
        add(l.ell_r([0.0, 1.35, 0.2], [0.6, cfg.pick(0.38, 0.5), 1.0], rot(28.0, 0.0, 0.0)), 0.1),
        // beak
        add(f.cone([0.0, -1.0, 0.1], [0.0, -1.42, -0.25], 0.3, cfg.pick(0.2, 0.36)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(f.cone([s * 0.75, -0.1, 0.8], [s * 1.1, -0.15, 1.6], 0.42, cfg.pick(0.25, 0.42)), 0.1));
        // round eyes with a ring
        o.push(add(f.sphere([s * 0.52, -0.72, 0.28], 0.5), 0.04));
        if cfg.fdm {
            o.push(sub(f.sphere([s * 0.55, -1.25, 0.28], 0.24), 0.03));
        } else {
            o.push(add(hoop(f.p(s * 0.54, -0.98, 0.28), f.dir(s * 0.22, -1.0, 0.0), 0.47, 0.17), 0.03));
            o.push(sub(f.sphere([s * 0.52, -1.22, 0.2], 0.16), 0.02));
        }
        // folded wings
        o.push(add(l.ell_r([s * 1.05, 0.4, 1.1], [0.42, 0.9, 1.2], rot(18.0, 0.0, s * 8.0)), 0.06));
        if !cfg.fdm {
            for y in [0.15, 0.65] {
                o.push(sub(l.tube(&[[s * 1.5, y - 0.1, 1.5], [s * 1.48, y + 0.1, 0.9], [s * 1.35, y + 0.35, 0.35]], &[0.09]), 0.04));
            }
        }
        // feet in her hair
        o.push(add(l.cone([s * 0.5, -0.5, 0.1], [s * 0.55, -1.05, -0.12], cfg.pick(0.36, 0.46), cfg.pick(0.3, 0.44)), 0.06));
    }
    // speckles on the breast
    if !cfg.fdm {
        for (x, z) in [(-0.4, 1.3), (0.35, 1.35), (0.0, 0.9), (-0.5, 0.65), (0.5, 0.7)] {
            let y = 0.15 - 1.2 * (1.0 - (x / 1.15f64).powi(2) - ((z - 1.1) / 1.45f64).powi(2)).max(0.0).sqrt();
            o.push(sub(l.cone([x - 0.14, y - 0.04, z + 0.1], [x, y - 0.04, z - 0.08], 0.09, 0.09), 0.02));
            o.push(sub(l.cone([x + 0.14, y - 0.04, z + 0.1], [x, y - 0.04, z - 0.08], 0.09, 0.09), 0.02));
        }
    }
    o
}

/// Chips round the stump.
fn chips(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(1698);
    let n = cfg.choose(16, 10);
    let mut o = Vec::new();
    for i in 0..n {
        let a = 1.9 + 3.1 * (i as f64 + rng.uniform(0.0, 0.7)) / n as f64;
        let d = rng.uniform(4.3, 6.0);
        let p = STUMP + v(d * a.cos(), d * a.sin(), 0.28);
        let m: M3 = rot(rng.uniform(-10.0, 10.0), rng.uniform(-12.0, 12.0), rng.uniform(0.0, 180.0));
        o.push(add(Cuboid(p, v(rng.uniform(0.6, 0.9), rng.uniform(0.4, 0.55), cfg.pick(0.3, 0.42)), 0.1, m), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Earth, 1698);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| 0.1 + relief(x, y))];
    ops.extend(stump(cfg));
    ops.extend(carving(cfg));
    ops.extend(chips(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(critic(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.2)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
