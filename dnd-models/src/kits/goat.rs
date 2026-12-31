//! Goats of the buildings, joined from spheres and hulls: the head, and a goat standing on level ground or on a ladder. From the
//! Adobe Dwelling (`desert_adobe_house`).
use crate::geom::{v, V3};
use crate::kits::village::{chain, hull, sphere, union};
use crate::{Cfg, Manifold};

/// How a goat stands: where its front hooves are, where its neck ends, how the head is turned (down, to its left).
pub struct Goat {
    pub fore: [f64; 2],
    pub neck: V3,
    pub head: [f64; 2],
}

/// Ellipsoid at p.
pub fn lump(cfg: &Cfg, p: [f64; 3], r: [f64; 3]) -> Manifold {
    sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2])
}

/// Head round the end of the neck, facing -Y: skull and muzzle, full cheeks, beard, ears, horns.
pub fn head(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(18);
    let thin = cfg.pick(0.42, 0.55);
    let mut head = vec![
        hull(&[lump(cfg, [0.0, -0.3, 0.7], [1.05, 1.1, 1.05]), lump(cfg, [0.0, -2.5, -0.1], [0.75, 0.7, 0.65])]),
        chain(&[v(0.0, -2.1, -0.5), v(0.0, -2.3, -2.2)], &[0.6, thin], s),
    ];
    for q in [-1.0, 1.0] {
        head.push(lump(cfg, [q * 0.75, -1.4, 0.0], [0.75, 0.85, 0.75]));
        head.push(lump(cfg, [q * 0.85, -0.9, 1.15], [0.4, 0.45, 0.4]));
        head.push(chain(&[v(q * 0.8, 0.0, 1.0), v(q * 1.7, 0.1, 0.8), v(q * 2.4, -0.1, 0.1)], &[0.5, 0.6, thin], s));
        head.push(chain(&[v(q * 0.5, 0.1, 1.5), v(q * 0.8, 0.9, 3.0), v(q * 1.2, 2.2, 3.5)], &[0.65, 0.58, thin], s));
    }
    union(&head)
}

/// Goat 10 mm long and 13 mm high to the horns, facing -Y, its hooves on z = 0.
pub fn goat(cfg: &Cfg, g: &Goat) -> Manifold {
    let s = cfg.seg(18);
    let thin = cfg.pick(0.42, 0.55);
    let head = head(cfg).rotate(g.head[0], 0.0, 0.0).rotate(0.0, 0.0, g.head[1]).translate(g.neck[0], g.neck[1], g.neck[2]);
    let mut out = vec![
        chain(&[v(0.0, -2.5, 5.7), v(0.0, 0.2, 5.3), v(0.0, 2.6, 5.7)], &[1.75, 1.9, 1.7], cfg.seg(28)),
        chain(&[v(0.0, -3.0, 6.3), g.neck], &[1.35, 0.95], s),
        chain(&[v(0.0, 3.8, 6.6), v(0.0, 4.9, 7.9)], &[0.65, thin], s),
        head,
    ];
    for (q, y) in [-1.0, 1.0].into_iter().zip(g.fore) {
        let knee = v(q * 1.1, (y - 2.7) / 2.0 - 0.5, 2.7);
        out.push(chain(&[v(q * 1.0, -2.6, 5.0), knee, v(q * 1.1, y, 0.9)], &[0.95, 0.62, 0.55], s));
        out.push(lump(cfg, [q * 1.1, y - 0.1, 0.4], [0.65, 0.75, 0.6]));
        out.push(chain(&[v(q * 1.0, 2.7, 5.1), v(q * 1.15, 2.1, 3.3), v(q * 1.15, 3.3, 2.0), v(q * 1.1, 2.9, 0.9)], &[1.15, 0.8, 0.58, 0.55], s));
        out.push(lump(cfg, [q * 1.1, 2.8, 0.4], [0.65, 0.75, 0.6]));
    }
    union(&out)
}
