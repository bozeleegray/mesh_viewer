//! Parts shared by the tall-tale animals of the American lumber camps and their cousins (#2582, #174; no Python original): a
//! sitting animal, a cat's head, paws, stripes, a sawn stump, an axe.
use crate::geom::{linspace, rot, v, V3, UP};
use crate::kits::folk::Local;
use crate::kits::legends::toes;
use crate::noise::Noise3;
use crate::sdf::{add, ops_bounds, sub, Cone, Ellipsoid, Field, Func, Op};
use crate::Cfg;

/// Body of an animal that sits upright on the origin of l and faces -y: belly, chest and haunches, 8.5 units high. The neck joins at
/// (0, -0.6, 7.6); the hind paws belong at (2.7, -2.6, 0.5) on either side.
pub fn sitter(l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.5, 3.0], [2.9, 2.8, 3.2]), 0.0), add(l.cone([0.0, 0.2, 4.2], [0.0, -0.6, 7.6], 2.5, 1.75), 0.8 * l.s)];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 2.1, -0.3, 1.9], [1.35, 2.4, 1.95], rot(0.0, 0.0, s * 12.0)), 0.5 * l.s));
    }
    o
}

/// Paw on level ground: c lies 0.5 * s above the sole.
pub fn paw(cfg: &Cfg, o: &mut Vec<Op>, c: V3, fwd: V3, s: f64, claws: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    o.push(add(Ellipsoid(c + UP * (0.05 * s), v(0.85, 1.05, 0.65) * s, crate::geom::basis(UP, -f)), 0.25 * s));
    let spread: &[f64] = cfg.choose(&[-33.0, -11.0, 11.0, 33.0], &[-28.0, 0.0, 28.0]);
    toes(cfg, o, c + f * (0.45 * s), f, spread, 1.15 * s, 0.42 * s, claws);
}

/// Cat's head without its eyes, 4.2 units wide, its origin in the middle of the skull. ear: height of the ears.
pub fn cat_head(cfg: &Cfg, l: &Local, ear: f64) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [2.1, 2.0, 1.85]), 0.5),
        add(l.ell([0.0, -1.6, -0.6], [1.05, 0.85, 0.75]), 0.3),
        add(l.ell([0.0, -1.5, -1.25], [0.8, 0.7, 0.45]), 0.15), // chin
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.5, -2.0, -0.75], [0.6, 0.55, 0.48]), 0.08));
        o.push(add(l.cone([s * 1.2, 0.2, 1.1], [s * 1.6, 0.2, 1.1 + ear], 0.9, cfg.pick(0.3, 0.45)), 0.2));
        o.push(sub(l.cone([s * 1.22, -0.65, 1.5], [s * 1.55, -0.2, 0.75 + ear], 0.5, 0.16), 0.08));
        // tufts of the cheeks
        for z in cfg.choose(vec![-0.2, -0.8], vec![-0.5]) {
            o.push(add(l.cone([s * 1.6, -0.5, z], [s * 2.6, -0.2, z - 0.7], 0.55, cfg.pick(0.24, 0.42)), 0.2));
        }
    }
    o.push(add(l.ell([0.0, -2.45, -0.3], [0.42, 0.28, 0.3]), 0.04));
    o.push(sub(l.cone([0.0, -2.62, -0.6], [0.0, -2.5, -1.1], cfg.pick(0.1, 0.15), cfg.pick(0.1, 0.15)), 0.03));
    o
}

/// Head of a cat in a scene, about 2.2 units wide, looking toward -Y; its middle is the origin.
pub fn small_cat_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    // the tips of the ears keep their thickness at any scale
    let thin = cfg.r_feature(0.32) / h.s;
    let mut o = vec![add(h.ell([0.0, 0.0, 0.0], [1.08, 0.98, 0.95]), 0.2), add(h.ell([0.0, -0.8, -0.28], [0.55, 0.45, 0.4]), 0.12)];
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.6 * s, 0.1, 0.6], [0.82 * s, 0.15, 1.4], 0.48, thin), 0.06));
        o.push(add(h.sphere([0.45 * s, -0.75, 0.22], cfg.pick(0.27, 0.36)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.68 * s, -0.32, 0.95], 0.2), 0.05)); // hollow of the ear
        }
    }
    o
}

/// `n` grooves round the back of a body made of these parts, from one point of its axis to another. front: the side they leave free;
/// they reach round to `open` degrees from it. r: half their width.
#[allow(clippy::too_many_arguments)]
pub fn stripes(cfg: &Cfg, body: &[Op], a: V3, b: V3, n: usize, front: V3, open: f64, r: f64) -> Vec<Op> {
    let (lo, hi) = ops_bounds(body);
    let mut f = Field::new(lo - V3::splat(0.6), hi + V3::splat(0.6), cfg.vox(0.24));
    f.apply_ops(body);
    let axis = (b - a).unit();
    let front = front.perp(axis).unit();
    let side = axis.cross(front);
    let r = cfg.pick(r, 1.3 * r);
    let mut o = Vec::new();
    for t in linspace(0.0, 1.0, n) {
        for s in [-1.0, 1.0] {
            // the two halves of a stripe do not meet, and it dips toward its end
            let line: Vec<V3> = linspace(open, 172.0, 9)
                .filter_map(|deg| {
                    let (sn, c) = deg.to_radians().sin_cos();
                    let from = a.lerp(b, t) + axis * (0.006 * (deg - 172.0) + 0.15 * s);
                    f.surface_point(from, front * c + side * (s * sn), 8.0)
                })
                .collect();
            for (i, q) in line.windows(2).enumerate() {
                // it thins out toward both ends
                let w = |i: usize| r * (0.45 + 0.55 * (std::f64::consts::PI * i as f64 / 8.0).sin());
                o.push(sub(Cone(q[0], q[1], w(i), w(i + 1)), 0.06));
            }
        }
    }
    o
}

/// Stump of a sawn tree on the ground at c: roots, bark, year rings on its level top.
pub fn stump(cfg: &Cfg, c: V3, r: f64, h: f64, seed: u64) -> Op {
    let n = Noise3::new(2.0, seed);
    let ring = cfg.pick(0.1, 0.0);
    let f = move |p: V3| {
        let q = p - c;
        let (a, d) = (q[0].atan2(-q[1]), q[0].hypot(q[1]));
        let foot = 0.35 * r * (-q[2].max(0.0) / 1.3).exp() * (0.5 + 0.5 * (5.0 * a + 0.7).cos());
        let side = d - (r + foot + 0.13 * (9.0 * a).sin() + 0.2 * n.at(p));
        (0.75 * side).max(q[2] - h + ring * (5.5 * d).sin())
    };
    let w = v(1.5 * r + 0.6, 1.5 * r + 0.6, 0.0);
    add(Func(f, c - w - UP * 0.8, c + w + UP * (h + 0.3)), 0.2)
}

/// Axe in the frame l: its helve runs from the origin along +z to the head at `len`, the edge faces -x.
pub fn axe(cfg: &Cfg, l: &Local, len: f64) -> Vec<Op> {
    let r = cfg.r_haft(0.5 * l.s) / l.s;
    let z = len - 0.9;
    vec![
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, len], r, r), 0.0),
        add(l.sphere([0.15, 0.0, 0.1], 1.35 * r), 0.2),
        add(l.cuboid([0.0, 0.0, z], [1.0, 0.62, 0.8], 0.15), 0.05),
        add(l.ell([-1.7, 0.0, z], [1.5, cfg.pick(0.36, 0.52), 1.65]), 0.25),
    ]
}
