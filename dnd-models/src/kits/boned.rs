//! Undead with bare bones under cloth, from `detailed/hone_onna.py` and `skeleton_mage.py`: long bones, open hands, rib cages
//! and a skull.
use crate::Cfg;
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::yokai::{SKEW, axes};
use crate::sdf::{Ellipsoid, Field, Local, Sphere, add, sub};
use std::f64::consts::PI;

/// Long bone: a shaft with flared ends.
pub fn bone(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r: f64, k: f64, knob: f64) {
    let r = r.max(cfg.pick(0.32, 0.5));
    let e = r * (if !cfg.fdm { knob } else { 1.15 });
    f.add(limb(&[a, a * 0.8 + b * 0.2, a * 0.2 + b * 0.8, b], &[e, r, r, e], 4), k);
}

/// Open skeletal hand from the wrist wr along d; pn is the way the palm faces, side the thumb side.
pub fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, pn: V3, r: f64, spread: f64, curl: f64, ll: f64, side: f64) {
    let d = d.unit();
    let pn = (pn - d * pn.dot(d)).unit();
    let s = pn.cross(d) * side;
    f.add(Ellipsoid(wr + d * 0.3, v(0.62, 0.7, 0.45), M3([d, s, pn])), 0.06);
    let m = cfg.choose(4, 3);
    for i in 0..m {
        let q = (i as f64 / (m as f64 - 1.0) - 0.5) * 2.0;
        let o = (d + s * q * 0.34 * spread).unit();
        let l1 = ll * (1.0 - 0.13 * q * q);
        let k1 = wr + d * 0.4 + s * q * 0.5 + o * 1.45 * l1;
        let c = curl * (1.0 + 0.35 * q);
        let o2 = (o + pn * 0.5 * c).unit();
        let o3 = (o + pn * 1.5 * c).unit();
        let k2 = k1 + o2 * 1.15 * l1;
        let k3 = k2 + o3 * 0.9 * l1;
        let k4 = k3 + (o + pn * 2.4 * c).unit() * 0.65 * l1;
        f.add(limb(&[wr + d * 0.3 + s * q * 0.42, k1, k2, k3, k4], &[r, r, r * 0.97, r * 0.95, cfg.pick(0.29, 0.5)], 4), 0.03);
        if !cfg.fdm {
            for p in [k1, k2, k3] {
                f.add(Sphere(p, r * 1.24), 0.05);
            }
        }
    }
    let p = wr + d * 0.4 + s * 0.5;
    f.add(
        limb(
            &[p, p + d * 0.7 + s * 0.8 + pn * 0.15, p + d * 1.55 + s * 1.05 + pn * 0.45, p + d * 2.2 + s * 1.0 + pn * 0.9],
            &[r * 1.05, r * 1.1, r, cfg.pick(0.29, 0.5)],
            4,
        ),
        0.04,
    );
}

/// Rib cage in the frame L: m pairs of ribs sloping down to the breastbone over a recessed core.
pub fn ribs(cfg: &Cfg, f: &mut Field, ll: &Local, rad: V3, m: usize, lo: f64, hi: f64, core: f64) {
    let r = cfg.pick(0.32, 0.52);
    f.add(ll.ell(v(0.0, 0.05, 0.0), rad * core, M3::ID), 0.0);
    for i in 0..m {
        let z = rad[2] * (hi + (lo - hi) * i as f64 / (m as f64 - 1.0));
        let w = (1.0 - (z / rad[2]).powi(2)).max(0.1).sqrt();
        let w = w.max(0.62);
        for s in [-1.0, 1.0] {
            let mut pp = Vec::new();
            let stop = if i < m - 1 { 0.12 } else { 0.75 };
            for t in linspace(0.0, 1.0, 9) {
                let a = PI * (1.0 - t) + stop * t; // back to front
                pp.push(ll.p(v(
                    s * rad[0] * w * a.sin(),
                    -rad[1] * w * a.cos(),
                    z - rad[2] * 0.2 * t.powf(1.3) + 0.12 * (PI * t).sin(),
                )));
            }
            f.add(limb(&pp, &vec![r; 9], 3), 0.05);
        }
    }
    f.add(
        limb(
            &[
                ll.p(v(0.0, -rad[1] * 0.72, rad[2] * 0.68)),
                ll.p(v(0.0, -rad[1] * 0.98, rad[2] * 0.25)),
                ll.p(v(0.0, -rad[1] * 0.98, -rad[2] * 0.35)),
            ],
            &[cfg.pick(0.44, 0.58), cfg.pick(0.4, 0.56), cfg.pick(0.38, 0.55)],
            5,
        ),
        0.06,
    );
}

/// Skull facing -y in `ll`, on a neck at its origin.
pub fn skull(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let fr = |q: f64| (q * ll.s).max(cfg.pick(0.33, if ll.s > 0.9 { 0.4 } else { 0.32 }));
    let lb = |pp: &[V3], q: &[f64]| {
        limb(&pp.iter().map(|&q| ll.p(q)).collect::<Vec<_>>(), &q.iter().map(|&q| fr(q)).collect::<Vec<_>>(), 5)
    };
    let mut o = Vec::new();
    o.push(add(ll.ell(v(0.0, 0.4, 0.7), v(1.62, 1.9, 1.6), M3::ID), 0.0));
    o.push(add(ll.ell(v(0.0, -0.6, 0.35), v(1.3, 1.05, 1.15), M3::ID), 0.3));
    o.push(add(ll.ell(v(0.0, -1.05, -0.75), v(0.86, 0.75, 0.78), M3::ID), 0.25)); // upper jaw
    for s in [-1.0, 1.0] {
        o.push(sub(ll.ell(v(s * 1.75, -0.65, 0.35), v(0.42, 0.65, 0.75), M3::ID), 0.2)); // temple
        o.push(add(ll.ell(v(s * 0.7, -1.22, 0.66), v(0.72, 0.42, 0.25), rot(0.0, -s * 10.0, s * 20.0)), 0.15)); // brow
        // cheekbone
        o.push(add(
            lb(
                &[v(s * 0.75, -1.4, -0.42), v(s * 1.22, -1.05, -0.4), v(s * 1.52, -0.3, -0.25), v(s * 1.5, 0.5, -0.2)],
                &[0.27, 0.32, 0.26, 0.26],
            ),
            cfg.pick(0.1, 0.35),
        ));
        // jaw
        o.push(add(
            lb(
                &[v(s * 1.28, 0.1, -0.7), v(s * 1.22, -0.1, -1.75), v(s * 0.8, -1.05, -2.45), v(0.0, -1.55, -2.65)],
                &[0.33, 0.4, 0.4, 0.44],
            ),
            cfg.pick(0.12, 0.35),
        ));
    }
    o.push(add(ll.ell(v(0.0, -0.4, -1.6), v(1.05, 0.95, 1.1), M3::ID), 0.15)); // solid behind the teeth
    if ll.s > 0.9 && !cfg.fdm {
        o.push(sub(ll.ell(v(0.0, -1.1, -1.72), v(0.8, 0.8, 0.3), M3::ID), 0.08));
    } else {
        // gums filling the gap, with a groove for the mouth
        o.push(add(ll.ell(v(0.0, -1.0, -1.7), v(0.85, cfg.pick(0.55, 0.72), 0.9), M3::ID), 0.2));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(
            ll.ell(
                v(s * cfg.pick(0.69, 0.76), -1.5, 0.12),
                v(cfg.pick(0.45, 0.42), cfg.pick(0.7, 0.6), 0.5),
                rot(0.0, -s * 14.0, 0.0),
            ),
            0.08,
        ));
        if !cfg.fdm {
            o.push(sub(
                ll.cone(v(s * 0.68, -1.3, 0.12), v(s * 0.62, if ll.s > 0.9 { -0.2 } else { -1.0 }, 0.1), 0.38, 0.28),
                0.05,
            ));
        }
        // nose
        o.push(sub(
            ll.cone(v(s * 0.17, -1.95, -0.68), v(s * 0.02, cfg.pick(-1.35, -1.6), -0.2), cfg.pick(0.17, 0.2), 0.12),
            0.04,
        ));
    }
    if cfg.fdm {
        // teeth as grooves in the solid jaw
        let g = 0.13 / ll.s.powf(0.5);
        o.push(sub(
            limb(&[ll.p(v(-0.8, -1.4, -1.72)), ll.p(v(0.0, -1.8, -1.76)), ll.p(v(0.8, -1.4, -1.72))], &vec![g * ll.s; 3], 5),
            0.05,
        ));
        for x in [-0.36, 0.0, 0.36] {
            o.push(sub(ll.cone(v(x, -1.76 + 0.4 * x * x, -1.3), v(x, -1.76 + 0.4 * x * x, -2.15), g * 0.85, g * 0.85), 0.05));
        }
    } else {
        let n = if ll.s > 0.9 { 6 } else { 5 };
        let r = (0.17 / ll.s).max(0.19);
        for i in 0..n {
            let b = (i as f64 - (n as f64 - 1.0) / 2.0) * 0.32;
            let y = -1.62 + 0.42 * b * b;
            o.push(add(ll.cone(v(b, y, -1.1), v(b, y - 0.02, -1.5), r, r), 0.02));
            o.push(add(ll.cone(v(b * 0.95, y + 0.12, -2.4), v(b * 0.95, y + 0.06, -2.0), r * 1.15, r * 1.15), 0.02));
        }
    }
    if ll.s > 0.9 && !cfg.fdm {
        // a crack over the brow
        let pp =
            [[0.35, 1.2], [0.6, 1.45], [0.5, 1.75], [0.85, 2.0]].into_iter().map(|[x, z]| on_skull(ll, x, z)).collect::<Vec<_>>();
        o.push(sub(limb(&pp, &[0.05, 0.1, 0.09, 0.05], 3), 0.03));
    }
    f.apply_ops(&o);
}

/// Point on the front of the cranium.
pub fn on_skull(ll: &Local, x: f64, z: f64) -> V3 {
    ll.p(v(x, 0.4 - 1.9 * (1.0 - (x / 1.62).powi(2) - ((z - 0.7) / 1.6).powi(2)).max(0.0).sqrt(), z))
}

/// Frame of a skull at c that looks along n.
pub fn facing(c: V3, n: V3, s: f64, up: V3, roll: f64) -> Local {
    let n = n.unit();
    let up = if n.dot(up.unit()).abs() < 0.95 { up } else { v(0.0, -1.0, 0.1) };
    let z = (up - n * up.dot(n)).unit();
    let rr = M3([(-n).cross(z), -n, z]);
    Local { c, r: rr * rot(0.0, roll, 0.0), s }
}

/// A thigh or shin bone: waisted shaft with a pair of knuckles at each end (or a claw at b).
pub fn long_bone(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r: f64, k: f64, claw: bool) {
    let r = r.max(cfg.pick(0.36, 0.62));
    let d = b - a;
    let ll = d.len();
    let mm = axes(d, SKEW);
    f.add(limb(&[a, a + d * 0.25, a + d * 0.75, b], &[r * 1.2, r * 0.92, r * 0.92, if claw { 0.3 } else { r * 1.2 }], 4), k);
    for (e, s) in [(a, 1.0), (b, -1.0)] {
        if claw && s < 0.0 {
            continue;
        }
        for q in [-1.0, 1.0] {
            f.add(
                Ellipsoid(e + mm.0[0] * q * r * 0.8 + mm.0[2] * s * (0.2 * r).min(ll / 9.0), v(r * 1.05, r * 1.25, r * 1.2), mm),
                0.08,
            );
        }
    }
}
