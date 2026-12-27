//! Oboroguruma, Medium, 25 mm base: the hazy-moon ox-cart of Japanese folklore, a noblewoman's resentment come back as
//! a phantom gissha. A huge, glaring face fills the front of the cab, its hair streaming down the sides; the cart rolls
//! out of a bank of mist with no ox between its shafts. Base (cobblestone): a Kyoto street.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::undead::{on_base, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 2929;
const WR: f64 = 4.6; // wheel radius
const AX_Y: f64 = 1.5;
// the cab: half width, front and rear
const CX: f64 = 3.2;
const CY0: f64 = -2.6;
const CY1: f64 = 5.4;
// front and rear edge of the roof
const RY0: f64 = CY0 - 1.6;
const RY1: f64 = CY1 + 1.2;

fn tube(pts: &[V3], rs: &[f64]) -> Tube {
    Tube::new(pts, rs, false)
}

/// Height of the roof's middle surface: arched across, upturned at both ends.
fn top_at(rz: f64, x: f64, y: f64) -> f64 {
    let u = (x.abs() / 4.4).min(1.2);
    rz + 1.6 * (1.0 - u * u) + 0.5 * ((y - (RY0 + RY1) / 2.0).abs() - (RY1 - RY0) / 2.0 + 1.5).max(0.0)
}

/// Roof with its second layer, rolled eaves, bargeboards, rafters and tassels. rz: height of the eaves; cz1: cab top.
fn roof(cfg: &Cfg, ops: &mut Vec<Op>, rz: f64, cz1: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rth = fp(0.45, 0.6);
    let lower = move |p: V3| {
        let top = top_at(rz, p[0], p[1]);
        let d = (p[2] - (top + rth)).max(top - rth - p[2]);
        (d * 0.7).max(p[0].abs() - 4.4).max(p[1] - RY1).max(RY0 - p[1])
    };
    ops.push(add(Func(lower, v(-5.0, RY0 - 0.5, rz - 1.0), v(5.0, RY1 + 0.5, rz + 3.5)), 0.15));
    // the cab's arched upper wall, filling up to the roof
    let fill = move |p: V3| {
        let d = (p[2] - (top_at(rz, p[0], p[1]) - rth + 0.2)).max(cz1 - 0.3 - p[2]);
        d.max(p[0].abs() - CX).max(p[1] - CY1).max(CY0 - p[1])
    };
    ops.push(add(Func(fill, v(-CX - 0.2, CY0 - 0.2, cz1 - 0.5), v(CX + 0.2, CY1 + 0.2, rz + 2.0)), 0.1));
    for sx in [-1.0, 1.0] {
        let eave: Vec<V3> = linspace(RY0 + 0.1, RY1 - 0.1, 12).map(|y| v(sx * 4.3, y, top_at(rz, 4.3, y))).collect();
        ops.push(add(tube(&eave, &[rth + 0.08; 12]), 0.1));
    }
    // upper layer of the shingled roof, stepped in from the edges
    let inset = fp(1.2, 1.6);
    let upper = move |p: V3| {
        let top = top_at(rz, p[0], p[1]) + rth + 0.25;
        let d = (p[2] - (top + 0.3)).max(top - 0.6 - p[2]);
        (d * 0.7).max(p[0].abs() - 3.7).max(p[1] - (RY1 - inset)).max(RY0 + inset - p[1])
    };
    ops.push(add(Func(upper, v(-4.3, RY0, rz), v(4.3, RY1, rz + 4.2)), 0.1));
    for (yb, sg) in [(RY0, 1.0), (RY1, -1.0)] {
        let (yc, half) = (yb + sg * 0.3, fp(0.3, 0.46));
        let barge = move |p: V3| {
            let top = top_at(rz, p[0], yc);
            let d = (p[2] - (top + 0.2)).max(top - 1.1 - p[2]);
            (d * 0.7).max(p[0].abs() - 4.3).max((p[1] - yc).abs() - half)
        };
        ops.push(add(Func(barge, v(-4.8, yb - 1.0, rz - 1.5), v(4.8, yb + 1.0, rz + 4.0)), 0.08));
        for x in linspace(-3.6, 3.6, 7) {
            let c = v(x, yb + sg * 1.1, top_at(rz, x, yb) - rth - 0.25);
            ops.push(add(Cuboid(c, v(fp(0.22, 0.32), 0.85, fp(0.22, 0.3)), 0.06, M3::ID), 0.06)); // rafter ends
        }
        for sx in [-1.0, 1.0] {
            let at = |z: f64| v(sx * 4.2, yb + sg * 0.35, rz + 0.75 - rth + z); // tassel on the roof corner
            ops.push(add(tube(&[at(0.0), at(-1.2)], &[fp(0.2, 0.5); 2]), 0.05));
            ops.push(add(Sphere(at(-1.25), fp(0.32, 0.5)), 0.05));
            ops.push(add(Cone(at(-1.4), at(-2.4), fp(0.38, 0.52), fp(0.45, 0.6)), 0.08));
        }
    }
}

/// The great face in the front opening, centered on fc.
fn face(cfg: &Cfg, ops: &mut Vec<Op>, fc: V3) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let p = |x, y, z| fc + v(x, y, z);
    ops.push(add(Ellipsoid(p(0.0, 0.9, 0.0), v(2.9, 1.6, 3.1), M3::ID), 0.3));
    ops.push(add(Ellipsoid(p(0.0, -0.4, 1.3), v(2.5, 0.7, 0.55), M3::ID), 0.3)); // furrowed brow
    for z in [1.85, 2.3] {
        let r = fp(0.22, 0.45);
        ops.push(add(tube(&[p(-1.5, -0.25, z), p(0.0, -0.45, z + 0.15), p(1.5, -0.25, z)], &[r, fp(0.25, 0.48), r]), 0.15));
    }
    for sx in [-1.0, 1.0] {
        let e = p(sx * 1.1, -0.55, 0.6);
        ops.push(sub(Sphere(e, 0.55), 0.08));
        ops.push(add(Sphere(e + v(0.0, 0.05, 0.0), 0.48), 0.04)); // glaring eyeballs
        ops.push(sub(Sphere(e + v(sx * -0.1, -0.45, 0.0), 0.22), 0.02)); // pupils
        ops.push(add(Ellipsoid(p(sx * 1.55, -0.3, -0.6), v(0.75, 0.55, 0.65), M3::ID), 0.25)); // puffed cheeks
        ops.push(add(Ellipsoid(p(sx * 0.95, -0.8, 1.25), v(0.5, 0.3, 0.22), rot(0.0, sx * 15.0, 0.0)), 0.08)); // ohaguro brow dots
    }
    ops.push(add(Cone(p(0.0, -0.6, 0.6), p(0.0, -1.3, -0.3), 0.45, 0.6), 0.2)); // broad nose
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(sx * 0.5, -1.2, -0.45), 0.5), 0.15)); // flared nostril wings
        ops.push(sub(Ellipsoid(p(sx * 0.38, -1.55, -0.62), v(0.24, 0.3, 0.18), M3::ID), 0.05)); // nostrils
        for dz in [-0.35, 0.0, 0.35] {
            let w = p(sx * 1.75, -0.45, 0.65); // crow's feet
            ops.push(add(tube(&[w, w + v(sx * 0.7, 0.35, dz)], &[fp(0.13, 0.42), fp(0.1, 0.4)]), 0.06));
        }
        let fold = spline(&[p(sx * 0.75, -1.05, -0.3), p(sx * 1.15, -0.95, -1.0), p(sx * 1.35, -0.75, -1.7)], 2);
        ops.push(add(tube(&fold, &[fp(0.18, 0.45); 5]), 0.12)); // deep folds from nose to mouth
    }
    let m = |x, y, z| fc + v(x, y - 0.6, z - 1.55);
    ops.push(sub(Ellipsoid(m(0.0, 0.0, 0.0), v(1.5, 0.6, 0.5), M3::ID), 0.1)); // snarling mouth
    for j in 0..6 {
        let x = -1.0 + 0.4 * j as f64;
        let (ra, rb) = (fp(0.2, 0.3), cfg.r_feature(0.12));
        ops.push(add(Cone(m(x, -0.35, 0.42), m(x, -0.35, 0.05), ra, rb), 0.02));
        ops.push(add(Cone(m(x + 0.2, -0.35, -0.42), m(x + 0.2, -0.35, -0.1), ra, rb), 0.02));
    }
    ops.push(add(Ellipsoid(p(0.0, -0.3, -2.4), v(1.3, 0.6, 0.55), M3::ID), 0.2)); // heavy chin
    let tongue = spline(&[m(0.1, 0.1, -0.1), m(0.25, -0.9, -0.35), m(0.4, -1.3, -1.2), m(0.45, -1.15, -2.0)], 3);
    let rs: Vec<f64> = linspace(0.62, fp(0.45, 0.55), tongue.len()).collect();
    ops.push(add(tube(&tongue, &rs), 0.12));
    if !cfg.fdm {
        let groove: Vec<V3> = tongue[3..].iter().map(|&q| q + v(0.0, -0.52, 0.0)).collect();
        ops.push(sub(tube(&groove, &vec![0.1; groove.len()]), 0.05));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let g = h + 0.2;
    let ax_z = g + WR - 0.15;
    let mut ops = Vec::new();

    // cab (gissha box) with its front opening and the raised frame strips of its sides
    let (cz0, cz1) = (ax_z - 0.8, ax_z + 6.2);
    let cc = v(0.0, (CY0 + CY1) / 2.0, (cz0 + cz1) / 2.0);
    let e = v(CX, (CY1 - CY0) / 2.0, (cz1 - cz0) / 2.0);
    ops.push(add(Cuboid(cc, e, 0.2, M3::ID), 0.1));
    ops.push(sub(Cuboid(v(0.0, CY0 + 0.6, cc[2] + 0.4), v(CX - fp(0.7, 0.98), 1.4, e[2] - 0.9), 0.2, M3::ID), 0.1));
    let strip = fp(0.3, 0.47);
    for x in [-CX - 0.1, CX + 0.1] {
        for y in linspace(CY0 + 0.3, CY1 - 0.3, 4) {
            ops.push(add(Cuboid(v(x, y, cc[2]), v(0.3, strip, e[2]), 0.08, M3::ID), 0.05));
        }
        for z in [cz0 + 2.2, cz1 - 0.4] {
            ops.push(add(Cuboid(v(x, cc[1], z), v(0.3, e[1], strip), 0.08, M3::ID), 0.05));
        }
    }
    let rz = cz1 + 0.1;
    roof(cfg, &mut ops, rz, cz1);
    // rear blind (sudare) with slats
    let (n, step) = if cfg.fdm { (5, 1.25) } else { (8, 0.75) };
    for i in 0..n {
        let z = cz0 + 0.8 + step * i as f64;
        ops.push(add(Cuboid(v(0.0, CY1 + 0.15, z), v(CX - 0.6, 0.3, fp(0.3, 0.48)), 0.1, M3::ID), 0.05));
    }
    let fc = v(0.0, CY0 - 0.2, cc[2] + 0.5);
    face(cfg, &mut ops, fc);

    // long hair from the crown out through the front opening and down the sides of the cab
    let mut rng = Rng::new(SEED);
    for sx in [-1.0, 1.0] {
        for k in 0..5 {
            let k = k as f64;
            let q = [
                fc + v(sx * (0.3 + 0.45 * k), 0.5, 2.55 - 0.08 * k),
                v(sx * (1.0 + 0.5 * k), CY0 - 0.9, cz1 - 0.3 + 0.1 * rng.normal(0.0, 1.0)),
                v(sx * (2.9 + 0.12 * k), CY0 - 1.1 + 0.12 * k, cz1 - 2.0 - 0.3 * k),
                v(sx * (3.4 + 0.1 * k), CY0 - 0.8 + 0.25 * k, cz0 + 0.6 - 0.2 * k),
                v(sx * (3.3 + 0.15 * k), CY0 - 0.5 + 0.5 * k + rng.uniform(-0.3, 0.3), cz0 - 1.6 - 0.25 * k),
            ];
            let q = spline(&q, 3);
            let rs: Vec<f64> = linspace(fp(0.5, 0.56), fp(0.36, 0.5), q.len()).collect();
            ops.push(add(tube(&q, &rs), 0.2));
        }
    }

    // great spoked wheels on their axle
    for sx in [-1.0, 1.0] {
        let wc = v(sx * fp(3.9, 4.25), AX_Y, ax_z);
        ops.push(add(Ring(wc, v(1.0, 0.0, 0.0), WR - 0.4, fp(0.45, 0.55)), 0.05));
        ops.push(add(tube(&[wc - v(sx * fp(0.6, 1.05), 0.0, 0.0), wc + v(sx * 0.7, 0.0, 0.0)], &[0.95, 0.75]), 0.1)); // hub
        let n = if cfg.fdm { 8 } else { 10 };
        for j in 0..n {
            let a = j as f64 * TAU / n as f64 + 0.15;
            let d = v(0.0, a.cos(), a.sin());
            ops.push(add(tube(&[wc + d * 0.7, wc + d * (WR - 0.6)], &[fp(0.38, 0.52), fp(0.35, 0.5)]), 0.05));
        }
    }
    ops.push(add(tube(&[v(-4.3, AX_Y, ax_z), v(4.3, AX_Y, ax_z)], &[fp(0.42, 0.52); 2]), 0.05));

    // shafts reaching forward to a stand (shiji)
    for sx in [-1.0, 1.0] {
        let q = [v(sx * 2.2, CY1 - 0.5, cz0 + 0.1), v(sx * 2.2, CY0 - 1.0, cz0 - 0.2), v(sx * 2.0, -10.2, g + 2.1)];
        ops.push(add(tube(&spline(&q, 3), &[fp(0.45, 0.52); 7]), 0.05));
    }
    ops.push(add(tube(&[v(-2.6, -9.6, g + 2.25), v(2.6, -9.6, g + 2.25)], &[fp(0.45, 0.52); 2]), 0.05)); // yoke bar
    for sx in [-1.0, 1.0] {
        ops.push(add(tube(&[v(sx * 1.4, -9.4, g - 0.3), v(sx * 1.6, -9.4, g + 2.0)], &[fp(0.42, 0.52); 2]), 0.05));
    }

    // mist: a low bank under the cart, with wisps spiraling up out of it and curling over at the top
    let nz = Arc::new(Noise3::new(0.8, SEED));
    let billow = |amp: f64, k: f64| {
        let nz = nz.clone();
        move |p: V3| amp * nz.at(p * k)
    };
    for (x, y, z, s) in [(0.0, 5.5, 0.3, 2.2), (3.8, 7.6, 0.3, 1.6), (-3.8, 7.2, 0.3, 1.7), (0.0, 0.8, 0.2, 1.5)] {
        let bank = Ellipsoid(v(x, y, g + z), v(s * 1.4, s, s * 0.45), M3::ID);
        ops.push(add(Displace(bank, billow(0.2, 1.4), 0.25), 0.6));
    }
    #[rustfmt::skip]
    let wisps = [(0.0, 7.8, 0.0, 6.0, 1.0), (3.8, 6.8, 1.5, 4.6, -1.0), (-3.8, 6.6, 3.0, 5.0, 1.0), (5.4, 2.6, 2.0, 3.0, -1.0),
                 (-5.4, 2.8, 4.0, 3.2, 1.0)];
    for (x, y, ph, rise, turn) in wisps {
        let ts = linspace(0.0, 1.0, 16);
        let at = |t: f64| {
            let (a, r) = (ph + turn * t * 1.6 * PI, 0.25 + 0.9 * t * t);
            v(x + r * a.cos(), y + r * a.sin(), g + 0.3 + rise * t)
        };
        let pts: Vec<V3> = ts.clone().map(at).collect();
        let rs: Vec<f64> = ts.map(|t| 1.5 * (1.0 - t).powf(1.3) + fp(0.32, 0.48)).collect();
        ops.push(add(Displace(tube(&pts, &rs), billow(0.12, 2.0), 0.15), 0.5));
    }

    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(fp(0.075, 0.08)));
    f.apply_ops(&ops);
    let solid = on_base(cfg, f, DIAM, Style::Cobblestone, SEED)?;
    Ok(Built { info: vec![("head_top", rz + 2.3 - h)], ..solid.into() })
}
