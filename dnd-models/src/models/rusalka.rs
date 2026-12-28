//! Rusalka, Medium, 25 mm base: the drowned water spirit of Slavic folklore, risen to the knees from a forest pool,
//! beckoning with one hand while the other draws a comb through hair that runs down into the water and spreads on it.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, rot, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::num::{Cells, arclen, gradient, units};
use crate::kits::monster::yokai;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const W: f64 = 0.75;
static RX: LazyLock<Pchip> = LazyLock::new(|| {
    pchip(&[
        (0.0, 5.6),
        (0.9, 5.0),
        (1.6, 4.1),
        (3.0, 3.45),
        (5.5, 2.95),
        (8.0, 2.8),
        (10.4, 1.95),
        (12.4, 2.15),
        (14.2, 2.4),
        (15.3, 2.2),
        (16.1, 1.3),
        (16.9, 0.86),
        (18.5, 0.85),
    ])
});
static RY: LazyLock<Pchip> = LazyLock::new(|| {
    pchip(&[
        (0.0, 5.2),
        (0.9, 4.6),
        (1.6, 3.7),
        (3.0, 3.1),
        (5.5, 2.55),
        (8.0, 2.25),
        (10.4, 1.5),
        (12.4, 1.65),
        (14.2, 1.7),
        (15.3, 1.4),
        (16.1, 1.05),
        (16.9, 0.86),
        (18.5, 0.85),
    ])
});
static CX: LazyLock<Pchip> =
    LazyLock::new(|| pchip(&[(0.0, 0.5), (4.0, 0.6), (8.0, 0.75), (10.4, 0.35), (13.5, -0.1), (16.0, 0.0), (18.5, -0.1)]));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| pchip(&[(0.0, 2.4), (4.0, 2.3), (8.0, 2.2), (10.4, 1.9), (13.5, 1.6), (16.0, 1.15), (18.5, 0.45)]));
const PADS: [[f64; 4]; 4] = [[-7.6, -2.6, 1.9, 0.3], [-7.0, 2.6, 1.5, 2.2], [1.7, -7.7, 2.1, 1.0], [8.1, -2.2, 1.6, 3.6]];
const DROWNED: [f64; 2] = [-3.4, -7.0];
fn pchip(kv: &[(f64, f64)]) -> Pchip {
    let (x, y) = kv.iter().copied().unzip();
    Pchip::new(x, y)
}

fn rad(a: f64, z: f64) -> f64 {
    1.0 / ((a.sin() / RX.at(z)).powi(2) + (a.cos() / RY.at(z)).powi(2)).sqrt()
}

/// Relief of the wet cloth at azimuth a (0 = front, positive toward its left) and height z.
fn relief(cfg: &Cfg, a: f64, z: f64) -> f64 {
    let g = ((9.4 - z) / 8.0).clamp(0.0, 1.0);
    let aw = a + 0.14 * (2.0 * a + 1.0).sin() + 0.09 * (5.0 * a + 0.4).sin() + 0.05 * (0.7 * z + 3.0 * a).sin();
    let main = 1.0 - ((5.5 * aw + 0.7 + 0.06 * z).sin().powi(2) + cfg.pick(0.04, 0.12)).sqrt();
    let fine = 0.5 + 0.5 * (19.0 * aw + 1.5 * (0.5 * z).sin()).cos();
    let out = cfg.pick(1.0, 0.8) * ((if g > 0.0 { 0.12 } else { 0.0 }) + 1.05 * g.powf(0.9)) * (main - 0.35)
        + cfg.pick(0.1, 0.03) * fine * g;
    // bodice: cloth pulled diagonally to the sash, small gathers under the neckband
    let b = ((z - 10.2) / 1.2).clamp(0.0, 1.0) * ((15.6 - z) / 1.5).clamp(0.0, 1.0);
    let out = out + 0.14 * b * (7.0 * a + 1.1 * z).sin() * ((14.6 - z) / 2.5).clamp(0.25, 1.0);
    let k = (-((z - 15.6) / 0.75).powi(2)).exp();
    out + cfg.pick(0.1, 0.05) * k * (18.0 * a).cos()
}

fn surf(cfg: &Cfg, a: f64, z: f64, lift: f64, folds: f64) -> V3 {
    let r = rad(a, z) + folds * relief(cfg, a, z) + lift;
    v(CX.at(z) + r * a.sin(), CY.at(z) - r * a.cos(), z)
}

fn shift(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let zz = p[2].clamp(0.0, 18.5);
        let (cx, cy) = (CX.at(zz), CY.at(zz));
        let a = (p[0] - cx).atan2(-(p[1] - cy));
        let r = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
        let d = (r - rad(a, zz) - relief(&cfg, a, zz)) * 0.75;
        smax(d, p[2] - 18.2, 0.2)
    };
    Func(fn_, v(-6.4, -4.6, -0.6), v(7.6, 9.0, 18.4))
}

/// Wide wet sleeve hanging from the line pts (shoulder side first) by drop[i] below it; open at the wrist end.
fn sleeve(cfg: &Cfg, pts: &[V3], drop: &[f64], seed: f64) -> impl Prim + 'static {
    let flat = pts.iter().map(|p| p.with_z(0.0)).collect::<Vec<_>>();
    let ll = arclen(&flat);
    let u = ll.iter().map(|q| q / ll[ll.len() - 1]).collect::<Vec<_>>();
    let line = |y: Vec<f64>| {
        let c = Pchip::new(u.clone(), y);
        linspace(0.0, 1.0, 700).map(|s| c.at(s)).collect::<Vec<_>>()
    };
    let [x, y, z] = [0, 1, 2].map(|k| line(pts.iter().map(|p| p[k]).collect()));
    let drops = line(drop.to_vec());
    let ss = linspace(0.0, 1.0, 700).collect::<Vec<_>>();
    let qq = x.iter().zip(&y).map(|(&x, &y)| v(x, y, 0.0)).collect::<Vec<_>>();
    let tt = units(&gradient(&qq));
    let near = Cells::new(&qq, 0.2);
    let fd = cfg.fdm;
    let fn_ = move |p: V3| {
        let [(i, _)] = near.nearest(p.with_z(0.0));
        let (e, t) = (p.with_z(0.0) - qq[i], tt[i]);
        let (side, end) = (e[1] * t[0] - e[0] * t[1], e.dot(t).abs());
        let (s, top, dr) = (ss[i], z[i], drops[i]);
        let vv = ((top - p[2]) / dr).clamp(0.0, 1.2);
        let wave = 0.42 * vv.clamp(0.0, 1.0) * (9.0 * s + 1.6 * vv + seed).sin();
        let half = 0.62 + 0.42 * (PI * vv.clamp(0.0, 1.0).powf(0.8)).sin() * (0.35 + 0.65 * s);
        let half = half + (if fd { 0.05 } else { 0.13 }) * (26.0 * s + 3.0 * vv + seed).cos() * (3.0 * vv).clamp(0.0, 1.0);
        let low = top - dr - 0.22 * (17.0 * s + seed).sin();
        let hz = (side - wave).abs() - half;
        let d = ((hz + 0.5).max(0.0).powi(2) + end.powi(2)).sqrt() + (hz + 0.5).min(0.0) - 0.5;
        smax(smax(d * 0.75, p[2] - top, 0.5), low - p[2], 0.5)
    };
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let (lo, hi) = (lo - V3::splat(1.9), hi + V3::splat(1.9));
    Func(fn_, lo.with_z(lo[2] + 1.5 - drop.iter().copied().fold(f64::MIN, f64::max)), hi)
}

fn hair_cap(cfg: &Cfg, ll: &Local) -> impl Prim + 'static {
    let (cfg, ll) = (*cfg, *ll);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let (px, py, pz) = ((x / 1.92).abs(), (y - 0.42) / 2.1, (z - 0.42) / 1.95);
        let d = ((px * px + py * py + pz * pz).sqrt() + 1e-6 - 1.0) * 1.95;
        let th = (py + 0.15 * px).atan2(pz + 0.75); // strands leave the parting and run down and back
        let strands = cfg.pick(0.10, 0.08) * (cfg.pick(24.0, 15.0) * th + 1.2 * px).sin() * (px * 4.0).clamp(0.0, 1.0);
        let part = cfg.pick(0.17, 0.2) * (-(x / 0.16).powi(2)).exp() * ((z - 0.4) * 2.0).clamp(0.0, 1.0);
        // the face: hair opens from the parting in two swags down to the cheeks
        let open = 1.62 - 0.82 * x.abs().powf(1.25);
        let face = smax(z - open, y + 0.62 + 0.25 * (-z).clamp(0.0, 2.0), 0.25);
        smax((d - strands + part) * 0.8, -face * 0.7, 0.2)
    };
    let e = 2.6;
    Func(fn_, ll.c - V3::splat(e), ll.c + V3::splat(e))
}

fn head_ops(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.3, 0.45), v(1.5, 1.8, 1.6), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.45, -0.55), v(1.2, 1.2, 1.5), M3::ID), 0.4),
        add(ll.sphere(v(0.0, -1.12, -1.78), 0.42), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // cheekbone sunken cheek
        ops.push(add(ll.ell(v(s * 0.78, -1.1, -0.45), v(0.4, 0.38, 0.3), M3::ID), 0.3));
        ops.push(sub(ll.ell(v(s * 0.88, -1.28, -1.15), v(0.3, 0.3, 0.42), M3::ID), 0.4));
        ops.push(sub(ll.ell(v(s * 0.56, -1.72, 0.05), v(0.44, 0.42, 0.33), M3::ID), 0.14));
    }
    ops.push(add(ll.cone(v(0.0, -1.5, 0.25), v(0.0, -1.86, -0.52), 0.17, 0.23), 0.14));
    ops.push(add(ll.ell(v(0.0, -1.7, -0.62), v(0.34, 0.24, 0.15), M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        // upper lid pupil brow, raised at the inner end
        ops.push(add(ll.sphere(v(s * 0.56, -1.22, 0.03), 0.34), 0.0));
        ops.push(add(ll.ell(v(s * 0.57, -1.4, 0.3), v(0.42, 0.24, 0.15), rot(0.0, s * 8.0, 0.0)), 0.06));
        ops.push(add(ll.ell(v(s * 0.57, -1.32, -0.27), v(0.36, 0.2, 0.14), M3::ID), 0.1));
        ops.push(sub(ll.sphere(v(s * 0.54, -1.66, 0.02), cfg.pick(0.15, 0.17)), 0.02));
        ops.push(add(ll.ell(v(s * 0.6, -1.5, 0.6), v(0.46, 0.2, 0.16), rot(0.0, -s * 12.0, 0.0)), 0.12));
    }
    ops.push(add(ll.ell(v(0.0, -1.5, -1.03), v(0.42, 0.2, 0.12), M3::ID), 0.08));
    ops.push(add(ll.ell(v(0.0, -1.46, -1.36), v(0.36, 0.22, 0.14), M3::ID), 0.08));
    ops.push(sub(ll.ell(v(0.0, -1.72, -1.19), v(0.34, 0.3, cfg.pick(0.075, 0.09)), M3::ID), 0.04));
    ops
}

/// Slender hand: from the wrist along d, palm facing palm; curls = total bend (degrees) of each finger, index first.
/// thumb: +1 if the thumb lies on the side cross(palm, d).
fn hand(cfg: &Cfg, wr: V3, d: V3, palm: V3, curls: &[f64], spread: f64, s: f64, thumb: f64) -> Vec<Op> {
    let d = d.unit();
    let pn = (palm - d * palm.dot(d)).unit();
    let sd = pn.cross(d) * thumb;
    let r = cfg.pick(0.33, 0.56) * s;
    let mm = M3([sd, pn, d]);
    let c = wr + d * 0.95 * s;
    let mut ops = vec![
        add(Cone(wr - d * 0.6, wr + d * 0.3, 0.5 * s, 0.47 * s), 0.2),
        add(Ellipsoid(c, v(0.92 * s, cfg.pick(0.46, 0.62) * s, 1.05 * s), mm), 0.2),
    ];
    let ln = [0.85, 0.95, 0.88, 0.7];
    for i in 0..4 {
        let o = (0.68 - 0.46 * i as f64) * s;
        let p = c + sd * o + d * (0.72 - 0.06 * (i as f64 - 1.0).abs()) * s;
        let f = (d + sd * spread * (1.5 - i as f64)).unit();
        let mut pts = vec![p];
        for k in 0..3 {
            let b = curls[i].to_radians() * v(0.2, 0.55, 1.0)[k];
            pts.push(pts[pts.len() - 1] + (f * b.cos() + pn * b.sin()) * ln[i] * v(1.0, 0.72, 0.55)[k] * s);
        }
        ops.push(add(limb(&pts, &[r * 1.05, r, r * 0.95, r * 0.88], 3), 0.05));
    }
    let p = wr + d * 0.55 * s + sd * 0.55 * s;
    ops.push(add(
        limb(
            &[p, p + (sd * 0.55 + d * 0.5 + pn * 0.25) * s, p + (sd * 0.72 + d * 1.25 + pn * 0.45) * s],
            &[r * 1.25, r * 1.1, r * 0.92],
            3,
        ),
        0.1,
    ));
    ops
}

/// Water lily: two whorls of pointed, cupped petals round a domed centre.
fn lily(cfg: &Cfg, c: V3, n: V3, s: f64, open: f64, seed: f64) -> Vec<Op> {
    let (u, vv, w) = frame(n, UP);
    let c = c;
    let t = cfg.pick(0.36, 0.56);
    let mut ops = vec![add(Sphere(c + w * 0.25 * s, 0.42 * s), 0.05)];
    let rows = if !cfg.fdm { [(7, 1.35, 0.32, 0.0), (5, 0.95, 0.95, 0.4)] } else { [(6, 1.35, 0.38, 0.0), (4, 0.85, 1.1, 0.4)] };
    for (m, ln, rise, ph) in rows {
        for i in 0..m {
            let a = 2.0 * PI * (i as f64 + ph) / m as f64 + seed;
            let o = u * a.cos() + vv * a.sin();
            let dr = (o * open + w * rise).unit();
            let sd = w.cross(o);
            let q = c + o * 0.3 * s + dr * ln * 0.5 * s;
            ops.push(add(Ellipsoid(q, v((0.52 * s).max(t), t, ln * 0.62 * s), M3([sd, dr.cross(sd), dr])), 0.03));
        }
    }
    ops
}

/// Pointed leaf with a midrib groove.
fn leaf(cfg: &Cfg, c: V3, d: V3, n: V3, ln: f64, w: f64) -> Vec<Op> {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let mm = M3([n.cross(d), n, d]);
    let c = c + d * ln * 0.5;
    let t = cfg.pick(0.33, 0.5);
    vec![
        add(Ellipsoid(c, v(w, t, ln * 0.62), mm), 0.04),
        sub(Cone(c + n * (t + 0.06) - d * ln * 0.45, c + n * (t + 0.02) + d * ln * 0.45, 0.1, 0.1), 0.04),
    ]
}

fn water(seed: u64) -> impl Prim {
    let (n1, n2, n3) = (Noise2::new(2.2, seed), Noise2::new(0.8, seed + 1), Noise2::new(5.0, seed + 2));
    let fn_ = move |p: V3| {
        let a = p[0].atan2(-p[1]);
        let rr = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let r1 = (((p[0] - 0.5) / 1.06).powi(2) + (p[1] - 2.4).powi(2)).sqrt();
        let r2 = ((p[0] - DROWNED[0]).powi(2) + (p[1] - DROWNED[1]).powi(2)).sqrt();
        let wob = 0.35 * n3.at(p[0], p[1]);
        let h = W + 0.17 * (2.0 * PI * (r1 + wob - 5.6) / 1.5).cos() * (-(r1 - 5.0).max(0.0) / 3.2).exp();
        let h = h + 0.13 * (2.0 * PI * (r2 - 0.9) / 1.05).cos() * (-r2 / 1.5).exp() + 0.03 * n1.at(p[0], p[1]);
        let back = 0.5 - 0.5 * a.cos(); // 0 at the front, 1 at the back
        let edge = 10.75 - 1.5 * back.powf(1.5) + 0.35 * (3.0 * a + 1.0).sin() + 0.25 * (7.0 * a).sin();
        let bank = W - 0.35
            + 1.25 * ((rr - edge + 0.6) / 1.2).clamp(0.0, 1.0).powf(0.8) * (0.55 + 0.6 * back)
            + 0.12 * n2.at(p[0], p[1])
            + 0.1 * n1.at(p[0], p[1]);
        let h = -smin(-h, -bank, 0.15);
        let fade = ((11.5 - rr) / 1.2).clamp(0.0, 1.0);
        let h = (h + 0.2) * fade * fade * (3.0 - 2.0 * fade) - 0.2;
        (p[2] - h) * 0.6
    };
    Func(fn_, v(-11.6, -11.6, -0.7), v(11.6, 11.6, 2.4))
}

/// Lily pad: a notched disc with a turned-up rim and radiating veins.
fn pad(cfg: &Cfg, x: f64, y: f64, r: f64, a0: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let t = cfg.pick(0.3, 0.45);
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - x, p[1] - y);
        let q = (dx * dx + dy * dy).sqrt();
        let a = dy.atan2(dx) - a0;
        let a = a.sin().atan2(a.cos());
        let rr = r * (1.0 + 0.04 * (5.0 * a + a0).sin() + 0.02 * (9.0 * a).sin());
        let u = (q / r).clamp(0.0, 1.2);
        let zc = W + 0.08 + 0.24 * ((u - 0.6) / 0.4).clamp(0.0, 1.0).powi(2) + 0.05 * (3.0 * a + a0).sin();
        let vein = if u > 0.12 { cfg.pick(0.09, 0.1) * (1.0 - (4.5 * a).sin().abs() * u * 5.0).clamp(0.0, 1.0) } else { 0.0 };
        // solid down into the water, so no thin plate is left
        let d = smax((p[2] - zc - t * 0.5 - vein) * 0.7, q - rr, 0.2);
        let notch = q * (a.abs().clamp(0.0, PI / 2.0) - 0.27).sin();
        smax(d, -notch - 0.02, 0.08)
    };
    let e = r * 1.1 + 0.2;
    Func(fn_, v(x - e, y - e, W - 0.5), v(x + e, y + e, W + 1.3))
}

fn stone(c: V3, e: V3, rz: f64, seed: u64) -> impl Prim {
    let nz = Noise3::new(1.1, seed);
    let b = Ellipsoid(c, e, rot(8.0, -6.0, rz));
    let (lo, hi) = b.bbox();
    Func(move |p: V3| b.at(p) + 0.16 * nz.at(p), lo - V3::splat(0.2), hi + V3::splat(0.2))
}

fn cattails(cfg: &Cfg, _rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let st = cfg.pick(0.33, 0.55);
    for [x, y, z, lx, ly] in [[-7.4, 6.6, 11.6, -0.7, 0.3], [-8.3, 5.2, 9.0, -0.9, -0.2], [-6.0, 7.9, 8.2, 0.3, 0.6]] {
        let (a, b) = (v(x, y, 0.3), v(x + lx, y + ly, z));
        let m = (a + b) / 2.0 + v(0.15 * lx, 0.15, 0.0);
        ops.push(add(limb(&[a, m, b], &[st * 1.15, st, st], 6), 0.05));
        let d = (b - m).unit();
        ops.push(add(Cone(b - d * 2.6, b - d * 0.4, cfg.pick(0.66, 0.85), cfg.pick(0.66, 0.85)), 0.05));
        ops.push(add(Cone(b, b + d * 1.0, st, cfg.r_feature(0.33)), 0.08));
    }
    // strap leaves: flat blades arching outward
    for [x, y, z, ox, oy] in [
        [-7.9, 6.2, 7.4, -1.6, 0.9],
        [-6.7, 7.4, 6.6, 0.6, 1.5],
        [-8.7, 4.5, 6.0, -1.5, -1.4],
        [-7.2, 5.6, 5.2, 0.9, -0.9],
        [-5.3, 8.4, 4.8, 1.5, 0.6],
    ] {
        let s = linspace(0.0, 1.0, 9).collect::<Vec<_>>();
        let pp =
            s.iter().map(|t| v(x + ox * t.powi(2), y + oy * t.powi(2), 0.3 + z * (t - 0.18 * t.powi(4)))).collect::<Vec<_>>();
        let w = v(ox, oy, 0.0).cross(v(0.0, 0.0, 1.0)).unit();
        let r = cfg.pick(0.34, 0.55);
        for o in [-0.32, 0.0, 0.32] {
            let blade =
                pp.iter().zip(&s).map(|(&p, t)| p + w * ((1.0 - t.powi(3) * 0.7) * o * cfg.pick(1.0, 1.1))).collect::<Vec<_>>();
            ops.push(add(limb(&blade, &[r; 9], 2), 0.12));
        }
    }
    ops
}

fn frog(cfg: &Cfg, c: V3, rz: f64, s: f64) -> Vec<Op> {
    let ll = Local { c: c, r: rot(0.0, 0.0, rz), s: s };
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.25, 0.5), v(0.72, 0.95, 0.5), rot(-24.0, 0.0, 0.0)), 0.0),
        add(ll.ell(v(0.0, -0.62, 0.86), v(0.58, 0.55, 0.36), M3::ID), 0.2),
    ];
    let r = cfg.pick(0.32, 0.5);
    for k in [-1.0, 1.0] {
        ops.push(add(ll.sphere(v(k * 0.36, -0.55, 1.15), 0.27), 0.05));
        ops.push(add(ll.ell(v(k * 0.78, 0.55, 0.42), v(0.36, 0.72, 0.4), rot(0.0, 0.0, k * 18.0)), 0.08));
        ops.push(add(ll.cone(v(k * 0.95, 0.35, 0.22), v(k * 1.15, -0.25, 0.12), r * 0.95, r * 0.95), 0.08));
        ops.push(add(ll.cone(v(k * 0.5, -0.45, 0.55), v(k * 0.68, -0.8, 0.12), r, r), 0.08));
    }
    ops.push(sub(ll.cone(v(-0.5, -1.16, 0.8), v(0.5, -1.16, 0.8), 0.07, 0.07), 0.03));
    ops
}

/// A man's hand clutching at the air, his sleeve cuff at the water, and his hat afloat.
fn drowned(cfg: &Cfg) -> Vec<Op> {
    let p = v(DROWNED[0], DROWNED[1], W - 0.6);
    let d = v(0.18, 0.3, 1.0).unit();
    let wr = p + d * 1.9;
    let mut ops = vec![add(Cone(p, p + d * 1.2, 0.95, 0.88), 0.1), add(Ring(p + d * 1.25, d.unit(), 0.68, 0.32), 0.05)];
    ops.extend(hand(cfg, wr, d, v(0.35, 1.0, 0.1), &[70.0, 55.0, 62.0, 85.0], 0.32, 1.0, -1.0));
    // felt hat, tipped on the water
    let c = v(6.3, -6.2, W + 0.2);
    let rr = rot(10.0, -12.0, 20.0);
    let t = cfg.pick(0.45, 0.62);
    ops.push(add(Ellipsoid(c - v(0.0, 0.0, 0.12), v(2.15, 1.95, t), rr), 0.0));
    ops.push(add(Ellipsoid(c + rr * v(0.0, 0.0, 0.55), v(1.25, 1.1, 1.25), rr), 0.12));
    ops.push(sub(Ellipsoid(c + rr * v(0.0, 0.0, 1.95), v(0.36, 0.95, 0.42), rr), 0.2));
    ops.push(add(Ring(c + rr * v(0.0, 0.0, 0.5), (rr * v(0.0, 0.0, 1.0)).unit(), 1.13, 0.2), 0.04));
    ops
}

/// Path of a lock at back angle b (0 = straight behind, positive toward its left): cap, back, skirt, water.
fn back_lock(cfg: &Cfg, b: f64, head: &Local, rng: &mut Rng, reach: f64, lift: f64, out0: f64, zend: f64) -> Vec<V3> {
    let r0 = head.p(v((1.6 + out0 * 0.3) * b.sin(), 0.45 + (1.75 + out0 * 0.3) * b.cos(), 0.75));
    let r1 = head.p(v((1.75 + out0) * b.sin(), 0.5 + (1.75 + out0) * b.cos(), -0.9));
    let mut pts = vec![r0, r1];
    let (ph, am) = (rng.uniform(0.0, 6.28), rng.uniform(0.05, 0.1));
    for z in [16.2, 14.4, 12.0, 9.6, 7.2, 4.8, 2.8, 1.6] {
        let a = PI - b * (0.78 + 0.22 * (1.0 - z / 17.0)) + am * (0.75 * z + ph).sin();
        let mut q = surf(cfg, a, z, lift, 0.35);
        if z > 14.0 {
            let c = v(CX.at(z), CY.at(z), z);
            let vv = q - c;
            let n = vv.len();
            q = c + vv / n * n.max(1.75 + lift + (16.2 - z) * 0.12);
        }
        pts.push(q);
    }
    let out = v(b.sin(), b.cos(), 0.0).unit();
    let sd = v(-out[1], out[0], 0.0);
    let e = pts[pts.len() - 1];
    let wv = rng.uniform(-0.5, 0.5);
    for k in [0.35, 0.7, 1.0] {
        let mut q = e + out * reach * k + sd * wv * (4.0 * k + ph).sin();
        q[2] = zend + 0.12 * (1.0 - k);
        pts.push(q);
    }
    pts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1861;
    let (_, hh, r_top) = base_dims(25.0);
    let fdm = cfg.fdm;
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 24.5), cfg.vox(0.08));
    f.add(shift(cfg), 0.0);
    // chest under the cloth, shoulders, arms
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(CX.at(13.4) + s * 1.0, 0.45, 13.2), v(0.95, 0.85, 1.05), M3::ID), 0.7);
    }
    let sh = Pair([v(-2.3, 1.35, 14.9), v(2.25, 1.35, 14.9)]);
    let el = Pair([v(-4.7, -0.3, 11.9), v(5.0, 0.9, 11.6)]);
    let wr = Pair([v(-4.5, -4.3, 13.5), v(4.0, -1.9, 14.0)]);
    for s in [-1.0, 1.0] {
        f.add(
            Displace(
                limb(&[sh[s], (sh[s] + el[s]) / 2.0 + v(s * 0.1, 0.1, 0.0), el[s]], &[1.18, 1.04, 0.98], 6),
                move |p: V3| 0.09 * (4.2 * p[2] + 1.7 * p[0] * s + 1.2 * (1.8 * p[1]).sin()).sin(),
                0.09,
            ),
            0.55,
        );
        f.add(limb(&[el[s], (el[s] + wr[s]) / 2.0, wr[s]], &[0.9, 0.78, 0.6], 6), 0.3);
        let m = el[s] + (wr[s] - el[s]) * 0.82;
        f.add(
            sleeve(
                cfg,
                &[sh[s] * 0.35 + el[s] * 0.65, el[s], el[s] * 0.5 + m * 0.5, m],
                &if s < 0.0 { [1.4, 2.6, 4.6, 6.4] } else { [1.4, 3.2, 5.2, 7.2] },
                1.0 + s,
            ),
            0.35,
        );
        // the open mouth of the sleeve below the wrist
        let ax = (wr[s] - el[s]).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let dp = if s < 0.0 { 6.4 } else { 7.2 };
        f.sub(
            Ellipsoid(
                m + ax * 0.75 - v(0.0, 0.0, dp * 0.52),
                v(cfg.pick(0.85, 0.6), cfg.pick(0.36, 0.24), dp * 0.32),
                M3([ax, v(0.0, 0.0, 1.0).cross(ax), v(0.0, 0.0, 1.0)]),
            ),
            0.12,
        );
        // embroidered cuff round the arm end of the sleeve
        f.add(Ring(m, (wr[s] - el[s]).unit(), 0.72, cfg.pick(0.32, 0.45)), 0.12);
    }
    // neckband, sash
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 41).map(|a| surf(cfg, a, 15.95 - 0.15 * a.cos(), 0.08, 0.0)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.32, 0.45); 41],
            2,
        ),
        0.06,
    );
    let zs = |a: f64| 10.1 - 0.35 * a.sin() - 0.25 * a.cos();
    for o in [-0.36, 0.36] {
        f.add(
            limb(
                &linspace(0.0, 2.0 * PI, 49)
                    .map(|a| surf(cfg, a, zs(a) + o + 0.12 * (6.0 * a + o).sin(), 0.12, 0.0))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.38, 0.48); 49],
                2,
            ),
            0.05,
        );
    }
    let kn = surf(cfg, 0.75, zs(0.75), 0.45, 0.0);
    f.add(Ellipsoid(kn, v(0.62, 0.55, 0.62), M3::ID), 0.08);
    for (a1, z1, r) in [(0.55, 4.4, 0.42), (0.98, 5.6, 0.42)] {
        let pp = [
            vec![kn],
            [0.2, 0.4, 0.6, 0.8, 1.0]
                .into_iter()
                .map(|t| surf(cfg, 0.75 + (a1 - 0.75) * t, zs(0.75) + (z1 - zs(0.75)) * t, 0.32 + 0.1 * (9.0 * t).sin(), 0.8))
                .collect::<Vec<_>>(),
        ]
        .concat();
        f.add(limb(&pp, &[vec![cfg.pick(r, 0.5); 5], vec![cfg.pick(0.46, 0.6)]].concat(), 6), 0.04);
    }
    // head
    let head = Local { c: v(-0.15, 0.15, 19.2), r: rot(0.0, 0.0, -14.0) * rot(3.0, 8.0, 0.0), s: 1.0 };
    f.add(Cone(surf(cfg, 0.0, 15.8, -0.9, 0.0) + v(0.0, 0.2, 0.0), head.p(v(0.0, 0.5, -0.8)), 0.86, 0.84), 0.35);
    let mut hf = Field::new(head.c - V3::splat(3.2), head.c + V3::splat(3.2), f.h);
    hf.apply_ops(&head_ops(cfg, &head));
    f.add(Func(move |p: V3| hf.sample(p), head.c - V3::splat(2.9), head.c + V3::splat(2.9)), 0.15);
    f.add(hair_cap(cfg, &head), 0.03);
    for s in [-1.0, 1.0] {
        // hair over the ears
        f.add(head.ell(v(s * 1.42, 0.1, -0.6), v(0.52, 1.0, 1.35), M3::ID), 0.2);
    }
    // hair down the back: broad locks under finer ones
    let under = linspace(-1.05, 1.05, 6).collect::<Vec<_>>();
    for b in under.iter().copied() {
        let pp = back_lock(cfg, b, &head, &mut rng, 1.8, 0.3, 0.0, W + 0.05);
        f.add(limb(&pp, &[[vec![0.62, 0.72], vec![0.8; 5]].concat(), vec![0.75, 0.7, 0.6, 0.5, 0.45, 0.4]].concat(), 4), 0.35);
    }
    let n = cfg.choose(17, 10);
    for (i, b) in linspace(-1.25, 1.25, n).enumerate() {
        let (b, reach) = (b + rng.uniform(-0.05, 0.05), rng.uniform(1.6, 3.3));
        let pp = back_lock(cfg, b, &head, &mut rng, reach, 0.85 + 0.25 * (i % 2) as f64, 0.62 + 0.14 * (i % 2) as f64, W + 0.05);
        let r = cfg.pick(rng.uniform(0.36, 0.5), 0.6);
        f.add(limb(&pp, &[vec![r; 11], vec![cfg.pick(0.36, 0.55), cfg.pick(0.31, 0.52)]].concat(), 5), 0.06);
    }
    // the lock drawn forward over its left shoulder and through the comb, and two over the right
    let cb = v(2.9, -2.6, 14.6);
    let fr = [
        head.p(v(1.25, -0.1, 1.35)),
        head.p(v(1.72, -0.25, 0.3)),
        head.p(v(1.95, -0.3, -1.4)),
        v(2.0, -1.0, 16.0),
        cb,
        v(2.7, -2.5, 12.2),
        v(2.5, -1.9, 9.6),
        v(2.9, -1.9, 6.6),
        v(2.6, -2.4, 3.6),
        v(2.9, -3.6, 1.5),
        v(3.7, -5.2, W + 0.1),
    ];
    for (j, o) in (if !fdm { &[-0.55, -0.15, 0.25, 0.62][..] } else { &[-0.45, 0.35] }).iter().copied().enumerate() {
        let mut pp = fr
            .iter()
            .copied()
            .enumerate()
            .map(|(i, p)| {
                p + v(o * (0.3 + 0.11 * i as f64).min(1.0), -0.18 * (3.0 * o).cos(), 0.0)
                    + (if i > 2 {
                        v((1.3 * i as f64 + 2.0 * j as f64).sin(), (1.7 * i as f64 + j as f64).cos(), 0.0) * 0.13
                    } else {
                        V3::splat(0.0)
                    })
            })
            .collect::<Vec<_>>();
        pp.push(pp[pp.len() - 1] + v(0.9 + 0.5 * o, -0.5 + 0.8 * o, -0.12));
        pp[10] = pp[10] + v(o * 0.7, 0.1 * j as f64, 0.0);
        f.add(
            limb(
                &pp,
                &[vec![cfg.pick(0.42, 0.62); 8], vec![cfg.pick(0.38, 0.55), cfg.pick(0.33, 0.52), cfg.pick(0.31, 0.5)]].concat(),
                5,
            ),
            0.08,
        );
    }
    for j in 0..cfg.choose(3, 2) {
        let o = 0.42 * j as f64;
        let mut pp = vec![
            head.p(v(-1.25, -0.1 + 0.2 * j as f64, 1.35)),
            head.p(v(-1.72, -0.15 + 0.2 * j as f64, 0.3)),
            head.p(v(-1.95, -0.25 + 0.3 * j as f64, -1.4)),
            v(-1.9 + 0.2 * o, -0.35 + o * 0.4, 16.2),
        ];
        pp.extend(
            [14.4, 12.6, 10.8, 9.0 + 0.9 * j as f64, 7.0 + 1.6 * j as f64]
                .into_iter()
                .map(|z| surf(cfg, -0.95 + 0.42 * o + 0.08 * (1.1 * z + 2.0 * j as f64).sin(), z, 0.42, 0.6))
                .collect::<Vec<_>>(),
        );
        f.add(limb(&pp, &[vec![cfg.pick(0.4, 0.58); 6], vec![cfg.pick(0.36, 0.55), cfg.pick(0.31, 0.5)]].concat(), 5), 0.08);
    }
    // wreath
    let ring = |a: f64, lift: f64| head.p(v((1.66 + lift) * a.sin(), 0.5 - (1.72 + lift) * a.cos(), 1.5 + 0.22 * a.cos()));
    f.add(limb(&linspace(0.0, 2.0 * PI, 33).map(|a| ring(a, 0.0)).collect::<Vec<_>>(), &vec![cfg.pick(0.36, 0.5); 33], 2), 0.05);
    let zup = head.r * v(0.0, 0.0, 1.0);
    let outd = |a: f64| head.r * v(a.sin(), -a.cos(), 0.0);
    for i in 0..cfg.choose(16, 10) {
        let a = 2.0 * PI * (i as f64 + 0.5) / cfg.pick(16.0, 10.0);
        let t = head.r * v(a.cos(), a.sin(), 0.0) * (if i % 2 == 1 { 1.0 } else { -1.0 });
        f.apply_ops(&leaf(
            cfg,
            ring(a, 0.1),
            t + zup * (if i % 3 > 0 { 0.6 } else { 0.1 }) + outd(a) * 0.3,
            outd(a),
            1.2,
            cfg.pick(0.46, 0.58),
        ));
    }
    for [a, s] in [[-0.85, 0.7], [0.28, 0.82], [1.6, 0.75], [-2.1, 0.72], [PI - 0.3, 0.82]] {
        f.apply_ops(&lily(cfg, ring(a, 0.22), outd(a) + zup * 0.9, s, 1.0, a));
    }
    // hands
    f.apply_ops(&hand(cfg, wr.0[0], v(0.12, -1.0, 0.42), v(0.15, 0.35, 1.0), &[118.0, 62.0, 48.0, 40.0], 0.13, 1.0, -1.0));
    f.apply_ops(&hand(cfg, wr.0[1], v(-0.35, -0.72, 0.6), v(-1.0, 0.1, -0.45), &[75.0, 82.0, 88.0, 92.0], 0.03, 1.0, 1.0));
    // comb: a bar with teeth, laid through the lock
    let mm = rot(-8.0, 6.0, 12.0);
    let t = cfg.pick(0.36, 0.55);
    let c = v(2.75, -3.25, 13.05);
    f.add(Cuboid(c - mm * v(0.0, 0.0, 0.35), v(1.3, t, 0.95), 0.12, mm), 0.03);
    f.add(Ellipsoid(c + mm * v(0.0, 0.0, 0.45), v(1.3, t * 1.15, 0.55), mm), 0.06); // arched back
    let nt = cfg.choose(6, 3);
    for i in 0..nt {
        // gaps between the teeth
        let x = ((i as f64 + 0.5) / nt as f64 - 0.5) * 2.3;
        f.sub(
            Cone(c + mm * v(x, -t - 0.04, 0.05), c + mm * v(x, -t - 0.04, -1.5), cfg.pick(0.12, 0.17), cfg.pick(0.12, 0.17)),
            0.02,
        );
    }
    // the pool
    let mut pool = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 14.5), f.h);
    pool.add(water(seed + 5), 0.0);
    for [x, y, r, a0] in PADS {
        pool.add(pad(cfg, x, y, r, a0), 0.02);
    }
    pool.apply_ops(&lily(cfg, v(-7.5, -2.3, W + 0.44), v(0.1, -0.1, 1.0), 1.15, 1.0, 0.3));
    pool.apply_ops(&lily(cfg, v(8.1, -2.1, W + 0.42), v(-0.1, 0.0, 1.0), 1.0, 0.8, 0.9));
    pool.apply_ops(&frog(cfg, v(1.7, -7.5, W + 0.2), 30.0, 1.35));
    for (c, e, rz) in [
        (v(7.5, 4.7, 0.9), v(1.9, 1.4, 1.2), 30.0),
        (v(8.9, 2.2, 0.7), v(1.1, 0.9, 0.8), 80.0),
        (v(6.0, 7.2, 0.8), v(1.3, 1.0, 0.85), -40.0),
        (v(-9.2, 0.6, 0.7), v(1.1, 0.9, 0.8), 0.0),
        (v(-2.9, 9.4, 0.7), v(1.2, 0.8, 0.7), 10.0),
    ] {
        pool.add(stone(c, e, rz, seed.strict_add_signed((10.0 * c[0]) as i64)), 0.12);
    }
    pool.apply_ops(&cattails(cfg, &mut rng));
    pool.apply_ops(&drowned(cfg));
    yokai::merge(&mut f, &pool, 0.12);
    f.floor(-0.55);
    f.within(r_top - 0.12);
    let m = f.to_solid()?;
    let head_top = m.bounding_box().ok_or("empty figure")?.max()[2];
    let m = largest(bevel_base(25.0, cfg).union(&m.translate(0.0, 0.0, hh)));
    figure(m.simplify(cfg.vox(0.004)), &[("head_top", head_top)])
}
