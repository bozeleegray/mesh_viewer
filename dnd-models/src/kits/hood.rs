//! The deep cloth hood of the hooded stranger (`detailed/hooded_stranger.py`), also worn by the elf ranger, and the
//! elven features that show in it (`detailed/elf_wizard.py`).
use crate::Cfg;
use crate::geom::{UP, V3, basis, linspace, v};
use crate::kits::common::arange;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::prims::Diff;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Prim, Sphere, add, sub};
use std::f64::consts::PI;

/// Center and radii of the face opening, in head units.
const OPENING: (V3, V3) = (v(0.0, -3.25, -0.5), v(1.42, 1.55, 1.85));

/// Cloth hood a cloth thickness off the skull: a brim reaching just past the face, a soft peak behind the crown
/// drooping down the back, sides falling into a cowl over the shoulders, open at the face and the throat. Returns
/// (ops, detail ops).
pub fn hood_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, r, rc, sc) = (jt.hs, jt.rh, jt.rc, jt.s);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, radii: V3| Box::new(Ellipsoid(p(q), radii * s, r)) as Box<dyn Prim>;
    let fw = (r * v(0.0, -1.0, 0.0)).perp(UP);
    let sides = Cone(jt.head - fw * 0.5 * s + UP * 0.1 * s, jt.neck - fw * 0.35 * s - UP * 1.2 * sc, 2.25 * s, 2.55 * sc);
    let cowl = Ellipsoid(jt.neck + rc * (v(0.0, 0.3, 0.05) * sc), v(3.75, 3.0, 1.35) * sc, rc);
    let outer = Union(
        vec![
            e(v(0.0, 0.4, 0.12), v(2.3, 2.55, 2.38)),   // over the skull, a cloth thickness off it
            e(v(0.0, 2.45, 1.05), v(1.05, 0.75, 1.0)),  // slack cloth gathered behind the crown
            e(v(0.0, 2.75, -0.35), v(0.8, 0.5, 1.35)),  // its soft point, lying down the back
            e(v(0.0, -1.3, -0.25), v(2.3, 2.1, 2.6)),   // brim, overhanging the brow
            e(v(0.0, 0.15, -1.35), v(2.5, 2.35, 1.55)), // fuller round the jaw
            Box::new(sides),
            Box::new(cowl),
        ],
        0.85 * s,
    );
    let throat = Cone(p(v(0.0, -3.1, -1.7)), p(v(0.0, -3.6, -4.2)), 1.2 * s, 1.55 * s);
    let opening = Union(vec![e(OPENING.0, OPENING.1), Box::new(throat)], 0.4 * s);
    let mut seam: Vec<V3> = linspace(0.15, 0.62, 4).map(|t| p(v(0.0, 0.4 + 2.53 * t.sin(), 0.12 + 2.36 * t.cos()))).collect();
    seam.extend([(2.6, 1.6), (3.15, 0.6), (3.2, -0.6), (2.95, -1.5)].map(|(y, z)| p(v(0.0, y, z))));
    let rs = cfg.r_feature(0.12 * s); // center-back seam over the crown to the peak
    (vec![add(Diff(outer, opening, 0.16 * s), 0.3)], seam.windows(2).map(|w| add(Cone(w[0], w[1], rs, rs), 0.06 * s)).collect())
}

/// Rolled hem round the face opening: for each angle round the opening's axis, the first slice from the front of the
/// brim backward that holds hood material.
pub fn hood_hem(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (c, radii) = OPENING;
    let edge = |a: f64| {
        let d = v(a.sin(), 0.0, a.cos());
        arange(c[1] - radii[1], c[1] + 0.85, 0.05).into_iter().find_map(|y| {
            let q = |t: f64| v(0.0, y, c[2]) + d * t;
            let t = arange(0.6, 2.8, 0.05).into_iter().find(|&t| f.sample(jt.on_head(q(t))) < 0.0)?;
            Some(jt.on_head(q(t + 0.08) + v(0.0, 0.12, 0.0)))
        })
    };
    let rim: Vec<V3> = arange(-112.0, 113.0, 8.0).into_iter().filter_map(|a| edge(f64::to_radians(a))).collect();
    let r = cfg.pick(0.3, 0.6);
    for w in rim.windows(2).filter(|w| (w[1] - w[0]).len() < 1.5 * jt.hs) {
        f.add(Cone(w[0], w[1], r, r), 0.12 * jt.hs);
    }
}

/// Fine elven features over the naturalistic head: high cheekbones over hollow cheeks, a narrow pointed chin, a slim
/// nose bridge, arched brows; and long leaf ears. Returns (face ops, ear ops).
pub fn elf_face(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, r) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, radii: V3| Ellipsoid(p(q), radii * s, r);
    let mut ops = vec![
        add(Sphere(p(v(0.0, -1.95, -2.08)), 0.36 * s), 0.3), // narrow pointed chin
        add(Cone(p(v(0.0, -2.2, 0.25)), p(v(0.0, -2.5, -0.55)), 0.17 * s, 0.2 * s), 0.1), // slim, straight bridge
    ];
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.02, -1.62, -0.32), v(0.5, 0.42, 0.26)), 0.22)); // high cheekbones
        ops.push(sub(e(v(sx, -2.0, -1.0), v(0.3, 0.18, 0.32)), 0.25)); // soft hollow under the cheekbone
        if !cfg.fdm {
            let arch = |x: f64| p(v(sx * x, -2.17 + 0.12 * x * x, 0.47 + 0.2 * (PI * (x / 1.15).min(1.0)).sin()));
            let brow: Vec<V3> = linspace(0.2, 1.15, 5).map(arch).collect();
            ops.extend(brow.windows(2).map(|w| add(Cone(w[0], w[1], 0.085 * s, 0.085 * s), 0.04)));
        }
        let (base, tip) = (p(v(sx * 1.9, 0.2, -0.35)), p(v(sx * 2.95, 1.05, 0.3)));
        let mid = base + (tip - base) * 0.45 + r * v(sx * 0.15, 0.0, 0.0) * s;
        let nrm = (r * v(sx, -0.25, 0.1)).unit();
        let m = basis(nrm, tip - base); // across, along, normal
        ears.push(add(Ellipsoid(base + (tip - base) * 0.42, v(0.62 * s, 1.15 * s, cfg.pick(0.34, 0.5)), m), 0.15));
        ears.push(add(Cone(base, mid, 0.5 * s, 0.42 * s), 0.12));
        ears.push(add(Cone(mid, tip, 0.48 * s, cfg.r_feature(0.16)), 0.15));
        if !cfg.fdm {
            ears.push(sub(Ellipsoid(base + (mid - base) * 0.55 + nrm * 0.36, v(0.28, 0.5, 0.1) * s, m), 0.08)); // inner fold
        }
    }
    (ops, ears)
}
