//! Modron Monodrone (#1067), Medium, 25 mm base: the lowest rank of the clockwork servants of Mechanus, a ball with one
//! eye, two arms, two legs and a pair of small metal wings. It can hold one order at a time, and the order was to march.
//! A snail is crossing the gear in front of it, so it has stopped with one foot in the air to look.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::one_piece;
use crate::kits::monster::kobold::catmull;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const GEAR_TOP: f64 = 1.25;
/// Flat round plate through c, normal n, radius r, half-thickness t, rounded by edge.
fn disc(c: V3, n: V3, r: f64, t: f64, edge: f64) -> impl Prim {
    let (c, n) = (c, n.unit());
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let a = dx * n[0] + dy * n[1] + dz * n[2];
        let q = (dx * dx + dy * dy + dz * dz - a * a).max(0.0).sqrt() - (r - edge);
        let w = a.abs() - (t - edge);
        q.max(w).min(0.0) + (q.max(0.0).powi(2) + w.max(0.0).powi(2)).sqrt() - edge
    };
    let m = r + t;
    Func(fn_, c - V3::splat(m), c + V3::splat(m))
}

fn abs3(a: V3) -> V3 {
    V3(a.0.map(f64::abs))
}

/// Metal wing vane from p along d: a flat blade, widest past the middle, with a midrib and a bevelled edge.
fn vane(p: V3, d: V3, n: V3, ll: f64, w: f64, t: f64) -> impl Prim {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = n.cross(d);
    let fn_ = move |at: V3| {
        let (dx, dy, dz) = (at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [a, b, c] = [d, s, n].map(|e| dx * e[0] + dy * e[1] + dz * e[2]);
        let u = (a / ll).clamp(0.0, 1.0);
        let half = w * interp(u, &[0.0, 0.55, 0.8, 0.93, 1.0], &[0.6, 1.0, 0.95, 0.65, 0.35]);
        let edge = (b.abs() - half).max((-a).max(a - ll)) * 0.95;
        let th = t + 0.16 * (1.0 - b.abs() / 0.3).clamp(0.0, 1.0) - 0.1 * (1.0 - (half - b.abs()) / 0.25).clamp(0.0, 1.0);
        edge.max((c.abs() - th) * 0.9)
    };
    let e = abs3(d) * ll / 2.0 + abs3(s) * w + abs3(n) * (t + 0.2);
    let m = p + d * ll / 2.0;
    Func(fn_, m - e, m + e)
}

/// Horizontal gear with trapezoid teeth and a sunk web between rim, spokes and hub.
fn floor_gear(
    cfg: &Cfg,
    c: &[f64],
    r: f64,
    n: f64,
    phase: f64,
    z0: f64,
    z1: f64,
    spokes: f64,
    r_clip: f64,
) -> impl Prim + 'static {
    let lo = v(c[0] - r - 0.9, c[1] - r - 0.9, z0);
    let hi = v(c[0] + r + 0.9, c[1] + r + 0.9, z1);
    let (cfg, c) = (*cfg, [c[0], c[1]]);
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let (q, a) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
        let tooth = (1.7 * (n * (a - phase)).cos() + cfg.pick(-0.12, 0.1)).clamp(-1.0, 1.0);
        let at = phase + ((a - phase) * n / (2.0 * PI)).round() * 2.0 * PI / n;
        let ac = (c[0] + r * at.cos()).hypot(c[1] + r * at.sin());
        let tooth = if ac > r_clip - 0.35 { -1.0 } else { tooth }; // no slivers of teeth cut off by the base edge
        let out = (q - r - 0.62 * tooth) * 0.75;
        let da = (modulo(a - phase + PI / spokes, 2.0 * PI / spokes) - PI / spokes).abs() * q; // arc to the next spoke
        let web = (r - 1.55 - q).min(q - 0.27 * r).min(da - cfg.pick(0.5, 0.65)); // > 0 inside a window
        let top = z1 - cfg.pick(0.55, 0.5) * (web / 0.22).clamp(0.0, 1.0);
        out.max((p[2] - top) * 0.8).max((z0 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - r_clip))
    };
    Func(fn_, lo, hi)
}

fn bolts(o: &mut Vec<Op>, c: V3, ax: V3, rr: f64, n: usize, r: f64, a0: f64, k: f64) {
    let ax = ax.unit();
    let u = (if ax[2].abs() < 0.9 { ax.cross(v(0.0, 0.0, 1.0)) } else { ax.cross(v(1.0, 0.0, 0.0)) }).unit();
    let vv = ax.cross(u);
    for i in 0..n {
        let t = a0 + i as f64 * 2.0 * PI / n as f64;
        o.push(add(Sphere(c + (u * t.cos() + vv * t.sin()) * rr, r), k));
    }
}

/// Limb tube from a to b with a collar at each end and a band in the middle; flare widens the lower end.
fn tube_limb(cfg: &Cfg, o: &mut Vec<Op>, a: V3, b: V3, r: f64, flare: f64) {
    let d = (b - a).unit();
    let ll = (b - a).len();
    o.push(add(Cone(a, b, r, r * flare), 0.08));
    for [t, w] in [[0.27, cfg.pick(0.18, 0.42)], [0.76, cfg.pick(0.26, 0.45)]] {
        o.push(add(disc(a + d * ll * t, d, r * (1.0 + (flare - 1.0) * t) + 0.2, w, 0.08), 0.04));
    }
}

fn body_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, r: f64) {
    let g = cfg.pick(0.17, 0.2); // seam depth
    let (c, rrr) = (bb.c, bb.r);
    let cfg = *cfg;
    let shell = move |p: V3| {
        let [x, y, z] = rrr.inv(p - c).0;
        let q = (x * x + y * y + z * z).sqrt() + 1e-9;
        let a = x.atan2(-y);
        let rho = x.hypot(y);
        let mut seam = 9.0_f64;
        for (m, up) in [(6.0, 1.0), (4.0, -1.0)] {
            // meridian seams: six plates above, four below
            let s = rho * ((modulo(a / (2.0 * PI) * m, 1.0) - 0.5).abs() / m * 2.0 * PI);
            if z * up > 0.0 && rho > 2.3 {
                seam = seam.min(s);
            }
        }
        let seam = seam.min((rho - 2.3).abs() + if z < 0.0 { 9.0 } else { 0.0 }); // crown cap
        let w = cfg.pick(0.15, 0.24);
        let cut = g * ((w + 0.12 - seam) / 0.12).clamp(0.0, 1.0);
        // equator band, a little low
        let band = 0.32 * ((0.95 - (z + 0.9).abs()) / 0.12).clamp(0.0, 1.0);
        q - r + if band == 0.0 { cut } else { 0.0 } - band
    };
    o.push(add(Func(shell, c - V3::splat(r) - V3::splat(0.5), c + V3::splat(r) + V3::splat(0.5)), 0.0));
    let rv = cfg.pick(0.27, 0.45);
    for i in 0..20 {
        // band rivets
        let a = (i as f64 + 0.5) * 2.0 * PI / 20.0;
        let rr = ((r + 0.32).powi(2) - 0.9_f64.powi(2)).sqrt();
        o.push(add(bb.sphere(v(rr * a.sin(), -rr * a.cos(), -0.9), rv), 0.03));
    }
    for (m, zs) in [(6, &[0.42_f64, 0.78][..]), (4, &[-0.62])] {
        // rivets beside the seams
        for i in 0..m {
            for s in [-1.0, 1.0] {
                for z in zs.iter().copied() {
                    let rho = r * (1.0 - z * z).sqrt();
                    let a = (i as f64 + 0.5) * 2.0 * PI / m as f64 + s * 0.62 / rho;
                    o.push(add(bb.sphere(v(rho * a.sin(), -rho * a.cos(), z * r), rv), 0.03));
                }
            }
        }
    }
    o.push(add(bb.ell(v(0.0, 0.0, r), v(0.95, 0.95, 0.5), M3::ID), 0.1)); // crown boss
    o.push(add(bb.sphere(v(0.0, 0.0, r + 0.5), 0.42), 0.12));
}

fn face_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, r: f64) {
    let e0 = v(0.0, -r + 0.75, 1.0);
    let n = v(0.0, -1.0, 0.1).unit();
    let ee = bb.p(e0);
    let nn = bb.r * n;
    // bezel, eyeball, iris (the bezel is wider on FDM, so its rim prints)
    o.push(add(disc(ee + nn * 0.1, nn, cfg.pick(3.05, 3.4), 0.75, 0.2), 0.1));
    bolts(o, ee + nn * 0.82, nn, cfg.pick(2.72, 2.92), cfg.choose(12, 8), cfg.pick(0.24, 0.42), PI / 12.0, 0.03);
    o.push(sub(Sphere(ee + nn * 0.75, 2.38), 0.03));
    let er = 2.25;
    let ec = ee - nn * 0.15;
    o.push(add(Sphere(ec, er), 0.0));
    let iris = ec + nn * 0.05;
    for [t, w] in [[1.42, cfg.pick(0.13, 0.17)], [0.0, 0.0]] {
        if t != 0.0 {
            o.push(sub(Ring(iris + nn * (er * er - t * t).sqrt(), nn.unit(), t, w), 0.03));
        }
    }
    o.push(sub(Cone(ec + nn * (er + 0.3), ec + nn * (er - 0.35), 0.78, 0.62), 0.05));
    o.push(add(Sphere(ec + nn * (er - 0.42) + bb.r * v(-0.3, 0.0, 0.32), cfg.pick(0.36, 0.5)), 0.05)); // glint
    // upper lid: a hood over the top of the ball, thick at its lip
    let lid_n = bb.r * v(0.1, -0.42, -1.0).unit();
    let lo = ec + nn * 0.9 + bb.r * v(0.0, 0.0, 0.72);
    let cfg = *cfg;
    let lid = move |p: V3| {
        let q = ((p[0] - ec[0]).powi(2) + (p[1] - ec[1]).powi(2) + (p[2] - ec[2]).powi(2)).sqrt();
        let s = (p[0] - lo[0]) * lid_n[0] + (p[1] - lo[1]) * lid_n[1] + (p[2] - lo[2]) * lid_n[2];
        let lip = 0.16 * ((s + 0.5) / 0.1).clamp(0.0, 1.0);
        (q - er - cfg.pick(0.42, 0.6) - lip).max(s)
    };
    o.push(add(Func(lid, ec - V3::splat(er) - V3::splat(0.7), ec + V3::splat(er) + V3::splat(0.7)), 0.05));
    // mouth: rolled lip round a slot, with grille bars
    let face = |x: f64, z: f64, lift: f64| {
        let y = -((r + lift).powi(2) - x * x - z * z).max(0.0).sqrt();
        bb.p(v(x, y, z))
    };
    let zc = -3.05;
    let ring = linspace(0.0, 2.0 * PI, 41)
        .map(|t| face(1.6 * t.cos(), zc + 0.62 * t.sin() + 0.22 * t.cos().powi(2), 0.02))
        .collect::<Vec<_>>();
    let slot = linspace(-1.3, 1.3, 11).map(|x| face(x, zc + 0.22 * (x / 1.6).powi(2), 0.15)).collect::<Vec<_>>();
    o.push(sub(Tube::new(&slot, &vec![0.55; 11], false), 0.05));
    o.push(add(Tube::new(&ring, &vec![cfg.pick(0.32, 0.46); 41], false), 0.06));
    for x in cfg.choose(&[-0.85, 0.0, 0.85][..], &[0.0]).iter().copied() {
        o.push(add(Cone(face(x, zc - 0.65, -0.12), face(x, zc + 0.75, -0.12), cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.03));
    }
}

fn back_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, r: f64) {
    let n = v(0.0, 1.0, 0.12).unit();
    let (nn, cc) = (bb.r * n, bb.p(n * r * 0.93));
    o.push(add(disc(cc, nn, 1.95, 0.62, 0.15), 0.1)); // gear-case cover between the wings
    bolts(o, cc + nn * 0.62, nn, 1.55, 8, cfg.pick(0.23, 0.36), 0.0, 0.03);
    o.push(add(disc(cc + nn * 0.55, nn, 0.85, 0.42, 0.1), 0.05));
    o.push(sub(Cuboid(cc + nn * 1.05, v(0.68, 0.25, cfg.pick(0.17, 0.22)), 0.02, bb.r), 0.02)); // screw slot
    for s in [-1.0, 1.0] {
        let a = v(s * 0.62, 0.72, 0.42).unit();
        let pp = bb.p(a * (r + 0.55));
        let mm = (bb.r * a).unit();
        o.push(add(Cone(bb.p(a * (r - 0.6)), pp, 1.05, 0.95), 0.25)); // bracket
        let nw = v(s * 0.22, 1.0, -0.42).unit(); // wings nearly in the plane facing the viewer, leaning a little back
        let nw = bb.r * nw;
        let out = bb.r * v(s, -0.22 * 1.0, 0.0).unit();
        let up = nw.cross(out).unit() * 1.0;
        let up = if up[2] > 0.0 { up } else { -up };
        let ww = pp + mm * 0.35;
        for (j, [deg, ll]) in [[82.0_f64, 9.0_f64], [61.0, 8.8], [40.0, 7.9], [19.0, 6.6], [-3.0, 5.2]].into_iter().enumerate() {
            let t = deg.to_radians();
            let d = out * t.cos() + up * t.sin();
            o.push(add(vane(ww + nw * (0.42 - 0.21 * j as f64), d, nw + up * 0.1, ll, 1.18, cfg.pick(0.42, 0.56)), 0.04));
        }
        o.push(add(disc(ww + nw * 0.35, nw, 1.35, 0.85, 0.12), 0.05));
        let nt = cfg.choose(10, 7);
        for i in 0..nt {
            let t = i as f64 * 2.0 * PI / nt as f64;
            let q = out * t.cos() + up * t.sin();
            o.push(add(
                Cuboid(
                    ww + nw * 0.75 + q * 1.45,
                    v(cfg.pick(0.33, 0.55), 0.3, cfg.pick(0.42, 0.55)),
                    0.05,
                    M3([nw.cross(q), q, nw]),
                ),
                0.03,
            ));
        }
        o.push(add(Sphere(ww + nw * 1.25, 0.55), 0.05));
    }
}

/// Three-toed plate foot under the ankle an, heading fwd (degrees from -Y), pitched toes-up.
fn foot(o: &mut Vec<Op>, an: V3, fwd: f64, pitch: f64, sole: f64) {
    let ff = Local { c: an, r: rot(0.0, 0.0, fwd) * rot(pitch, 0.0, 0.0), s: 1.0 };
    o.push(add(ff.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, -sole + 0.65), 0.95, 1.1), 0.1));
    for [a, ll] in [[-27.0_f64, 2.35_f64], [0.0, 2.75], [27.0, 2.35], [180.0, 1.5]] {
        let t = a.to_radians();
        let d = v(t.sin(), -t.cos(), 0.0);
        let rr = rot(0.0, 0.0, a);
        o.push(add(ff.cuboid(d * ll * 0.5 + v(0.0, 0.0, -sole + 0.42), v(0.56, ll * 0.5, 0.42), 0.14, rr), 0.05));
        // toe cap
        o.push(add(
            ff.cone(d * (ll - 0.1) + v(0.0, 0.0, -sole + 0.55), d * (ll - 0.1) + v(0.0, 0.0, -sole + 0.58), 0.55, 0.55),
            0.08,
        ));
    }
    o.push(add(ff.sphere(v(0.0, 0.0, 0.0), 1.02), 0.05));
}

/// Three-fingered hand at the wrist, reaching along d, palm facing palm. grip: point and axis of a haft.
fn hand(cfg: &Cfg, o: &mut Vec<Op>, wr: V3, d: V3, palm: V3, grip: Option<[V3; 2]>) {
    let d = d.unit();
    let palm = (palm - d * palm.dot(d)).unit();
    let s = d.cross(palm);
    let rr = M3([s, d, palm]);
    o.push(add(Sphere(wr, 0.72), 0.05));
    let Some([g, ax]) = grip else {
        let pp = wr + d * 1.2;
        o.push(add(Cuboid(pp, v(0.95, 0.85, 0.42), 0.2, rr), 0.15));
        for (x, a, ll) in [(-0.72, -0.24, 2.0), (0.0, 0.0, 2.3), (0.72, 0.24, 2.0)] {
            let q = pp + s * x + d * 0.6;
            let e = (d + s * a).unit();
            let m = q + e * ll * 0.55;
            o.push(add(Tube::new(&[q, m, m + (e + palm * 0.25).unit() * ll * 0.45], &vec![cfg.pick(0.4, 0.5); 3], false), 0.05));
            o.push(add(Sphere(m, cfg.pick(0.48, 0.57)), 0.03));
        }
        let q = pp + s * 0.8 - d * 0.35;
        o.push(add(Tube::new(&[q, q + s * 0.95 + d * 0.3, q + s * 1.35 + d * 1.1], &vec![cfg.pick(0.42, 0.52); 3], false), 0.05));
        return;
    };
    o.push(add(Cuboid((wr + g) / 2.0 + (g - wr) * 0.12, v(0.6, 0.6, 0.95), 0.25, M3([ax.cross(d), d, ax])), 0.1));
    let u = (d - ax * d.dot(ax)).unit();
    let vv = ax.cross(u);
    for z in [-0.95, 0.0, 0.95] {
        // rings of finger round the haft
        let pp = linspace(-2.6, 2.2, 13).map(|t| g + ax * z + (u * t.cos() + vv * t.sin()) * 0.68).collect::<Vec<_>>();
        o.push(add(Tube::new(&pp, &vec![cfg.pick(0.38, 0.46); 13], false), 0.04));
    }
}

/// A snail on the gear: foot, raised head with two eye stalks and a coiled shell.
fn snail(cfg: &Cfg, o: &mut Vec<Op>, p: V3, yaw: f64) {
    let ss = Local { c: p, r: rot(0.0, 0.0, yaw), s: cfg.pick(1.0, 1.15) };
    let qq = catmull(
        &[v(0.0, 1.9, 0.2), v(0.0, 0.9, 0.38), v(0.0, -0.7, 0.45), v(0.0, -1.6, 0.65), v(0.0, -2.0, 1.15)]
            .into_iter()
            .map(|q| ss.p(q))
            .collect::<Vec<_>>(),
        5,
    );
    o.push(add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &[0.0, 0.3, 0.6, 1.0], &[0.3, 0.55, 0.6, 0.52])).collect::<Vec<_>>(),
            false,
        ),
        0.05,
    ));
    for s in [-1.0, 1.0] {
        o.push(add(ss.cone(v(s * 0.22, -2.05, 1.35), v(s * 0.55, -2.5, 2.0), cfg.pick(0.3, 0.46), cfg.pick(0.31, 0.5)), 0.05));
    }
    let c = v(0.0, 0.35, 1.5);
    o.push(add(ss.ell(c, v(0.72, 1.15, 1.15), M3::ID), 0.08));
    let t = linspace(0.0, 4.0 * PI, 60).collect::<Vec<_>>(); // raised coil on both faces
    for s in [-1.0, 1.0] {
        let rr = t.iter().copied().map(|tt| 0.12 + 0.95 * tt / t[59]).collect::<Vec<_>>();
        o.push(add(
            Tube::new(
                &t.iter()
                    .copied()
                    .zip(rr.iter().copied())
                    .map(|(a, q)| ss.p(c + v(s * (0.86 - 0.42 * (q / 1.07).powi(2)), q * a.sin(), -q * a.cos())))
                    .collect::<Vec<_>>(),
                &t.iter()
                    .map(|&t| interp(t, &[0.0, 4.0 * PI], &[cfg.pick(0.17, 0.25), cfg.pick(0.32, 0.46)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.04,
        ));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 30.0), cfg.vox(0.088));
    let r = 5.45;
    let bb = Local { c: vv(-0.6, 0.6, 15.0), r: rot(11.0, 0.0, 0.0) * rot(0.0, 7.0, 9.0), s: 1.0 };
    let mut o = Vec::new();
    body_ops(cfg, &mut o, &bb, r);
    face_ops(cfg, &mut o, &bb, r);
    // brow plate with the one stroke of its rank
    let a = v(0.0, -0.53, 0.85).unit();
    let (nn, pp) = (bb.r * a, bb.p(a * r));
    let tt = bb.r * v(1.0, 0.0, 0.0);
    let mm = M3([tt, nn.cross(tt), nn]);
    o.push(add(Cuboid(pp, v(0.85, 0.8, 0.42), 0.12, mm), 0.05));
    o.push(sub(Cuboid(pp + nn * 0.45, v(cfg.pick(0.2, 0.26), 0.52, 0.24), 0.02, mm), 0.02));
    back_ops(cfg, &mut o, &bb, r);
    // legs: right one planted, left one stopped in the air over the snail
    for (s, kn, an, yaw, pitch) in [
        (-1.0, vv(-3.1, -0.9, 6.6), vv(-2.2, 1.1, GEAR_TOP + 1.75), -8.0, 0.0),
        (1.0, vv(3.3, -5.3, 10.2), vv(3.4, -5.5, 6.6), 10.0, 14.0),
    ] {
        let hip = bb.p(v(s * 2.35, -0.1, -4.75));
        o.push(add(Sphere(hip, 1.45), 0.15));
        // socket ring
        o.push(add(disc(hip + (bb.p(v(0.0, 0.0, 0.0)) - hip) * 0.13, bb.p(v(0.0, 0.0, 0.0)) - hip, 1.75, 0.35, 0.1), 0.06));
        tube_limb(cfg, &mut o, hip, kn, 0.95, 1.0);
        tube_limb(cfg, &mut o, kn, an, 0.82, 1.2);
        o.push(add(Sphere(kn, 1.2), 0.06));
        let ax = (kn - hip).cross(an - kn).unit();
        o.push(add(disc(kn, ax, 0.72, 1.32, 0.12), 0.04)); // knee pin
        foot(&mut o, an, yaw, pitch, 1.75);
    }
    // arms
    let jv = vv(-8.4, -4.0, 0.0); // javelin foot
    let jx = v(-0.02, 0.05, 1.0).unit();
    let g = jv + jx * 14.2;
    for (s, el, wr) in [(-1.0, vv(-9.0, 1.7, 11.6), g + v(0.15, 1.35, -0.1)), (1.0, vv(8.4, 0.9, 13.6), vv(8.7, -1.9, 17.3))] {
        let sh = bb.p(v(s * (r + 0.55), 0.0, 0.2));
        o.push(add(disc(bb.p(v(s * (r + 0.05), 0.0, 0.2)), sh - bb.c, 1.55, 0.45, 0.12), 0.06));
        o.push(add(Sphere(sh, 1.2), 0.08));
        tube_limb(cfg, &mut o, sh, el, 0.74, 1.0);
        tube_limb(cfg, &mut o, el, wr, 0.68, 1.12);
        o.push(add(Sphere(el, 1.0), 0.05));
        o.push(add(disc(el, (el - sh).cross(wr - el), 0.6, 1.12, 0.1), 0.04));
        if s < 0.0 {
            hand(cfg, &mut o, wr, g - wr, v(1.0, 0.0, 0.0), Some([g, jx]));
        } else {
            hand(cfg, &mut o, wr, v(0.12, -0.25, 1.0), v(0.0, -1.0, -0.2), None);
        }
    }
    // javelin
    let top = jv + jx * 24.6;
    o.push(add(Cone(jv, top, cfg.r_haft(0.46), cfg.r_haft(0.46)), 0.03));
    o.push(add(Cone(top - jx * 1.0, top + jx * 0.2, 0.72, 0.66), 0.05));
    o.push(add(disc(top - jx * 1.2, jx, 0.88, 0.24, 0.08), 0.03));
    o.push(add(Cone(g - jx * 1.9, g - jx * 1.6, 0.66, 0.66), 0.05));
    for sx in [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)] {
        // four-edged point
        let side = (sx - jx * sx.dot(jx)).unit();
        let cfg = *cfg;
        let head = move |p: V3| {
            let (dx, dy, dz) = (p[0] - top[0], p[1] - top[1], p[2] - top[2]);
            let a = dx * jx[0] + dy * jx[1] + dz * jx[2];
            let b = (dx * side[0] + dy * side[1] + dz * side[2]).abs();
            let n = jx.cross(side);
            let c = (dx * n[0] + dy * n[1] + dz * n[2]).abs();
            let w = interp(a, &[0.0, 0.9, 4.6], &[0.5, 1.15, cfg.pick(0.24, 0.5)]);
            let vvv = interp(a, &[0.0, 0.9, 4.6], &[0.5, cfg.pick(0.75, 1.0), cfg.pick(0.24, 0.5)]);
            ((b / w + c / vvv - 1.0) * 0.42).max(-a).max(a - 4.3)
        };
        o.push(add(Func(head, top - V3::splat(1.3), top + v(1.3, 1.3, 4.4)), 0.06));
    }
    // floor of gears
    let (c1, r1, n1) = ([-1.5, 1.7], 7.2, cfg.pick(24.0, 16.0)); // coarser teeth on FDM
    let mut c_snail = c1;
    let ph1 = 0.05;
    let rc = r_top - 0.25;
    o.push(add(floor_gear(cfg, &c1, r1, n1, ph1, hh - 0.6, hh + GEAR_TOP, 6.0, rc), 0.0));
    for (deg, n2, dz) in [
        (-54.0_f64, cfg.pick(14.0_f64, 9.0_f64), 0.0_f64),
        (201.0, cfg.pick(12.0, 8.0), -0.3),
        (42.0, cfg.pick(16.0, 11.0), -0.15),
    ] {
        let r2 = r1 * n2 / n1;
        let th = deg.to_radians();
        let c2 = [c1[0] + (r1 + r2 + 0.12) * th.cos(), c1[1] + (r1 + r2 + 0.12) * th.sin()];
        let ph2 = th + PI - (n1 * (ph1 - th) + PI) / n2;
        o.push(add(floor_gear(cfg, &c2, r2, n2, ph2, hh - 0.6, hh + GEAR_TOP + dz, 5.0, rc), 0.0));
        o.push(add(Ellipsoid(v(c2[0], c2[1], hh + GEAR_TOP + dz), v(0.8, 0.8, 0.45), M3::ID), 0.05));
        if deg == -54.0 {
            c_snail = c2;
        }
    }
    o.push(add(Ellipsoid(v(c1[0], c1[1], hh + GEAR_TOP), v(1.3, 1.3, 0.3), M3::ID), 0.05));
    snail(cfg, &mut o, vv(c_snail[0] - 0.7, c_snail[1] + 0.6, GEAR_TOP - 0.05), 62.0);
    f.apply_ops(&o);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    figure(one_piece(bevel_base(diam, cfg).union(&f.to_solid()?), 0.05)?, &[])
}
