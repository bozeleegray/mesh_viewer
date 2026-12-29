//! Parts of the modrons, march machines of brass (`modron_monodrone.py`): bolted plates, tube limbs, plate feet, three-fingered
//! hands, wing vanes, square faces, the floor of gears under them, an hourglass and the snail that crosses it.
use crate::Cfg;
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::prims::Disc;
use crate::kits::undead::spline;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube, add, sub};
use std::f64::consts::PI;

/// Top of the floor gears above the base.
pub const GEAR_TOP: f64 = 1.25;

/// Flat round plate through c, normal n, radius r, half thickness t, rounded by `edge`.
pub fn disc(c: V3, n: V3, r: f64, t: f64, edge: f64) -> Disc {
    Disc(c, n.unit(), r, t, edge)
}

/// Metal wing vane from p along d: a flat blade, widest past the middle, with a midrib and a beveled edge.
pub fn vane(p: V3, d: V3, n: V3, len: f64, w: f64, t: f64) -> impl Prim + 'static {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = n.cross(d);
    let at = move |x: V3| {
        let V3([a, b, c]) = M3([d, s, n]).inv(x - p);
        let half = w * interp((a / len).clamp(0.0, 1.0), &[0.0, 0.55, 0.8, 0.93, 1.0], &[0.6, 1.0, 0.95, 0.65, 0.35]);
        let edge = (b.abs() - half).max((-a).max(a - len)) * 0.95;
        let th = t + 0.16 * (1.0 - b.abs() / 0.3).clamp(0.0, 1.0) - 0.10 * (1.0 - (half - b.abs()) / 0.25).clamp(0.0, 1.0);
        edge.max((c.abs() - th) * 0.9)
    };
    let e = d.abs() * len / 2.0 + s.abs() * w + n.abs() * (t + 0.2);
    let m = p + d * len / 2.0;
    Func(at, m - e, m + e)
}

/// Horizontal gear of radius r with n trapezoid teeth and a sunk web between rim, spokes and hub, cut off at `r_clip`
/// from the axis of the base.
#[allow(clippy::too_many_arguments)]
pub fn floor_gear(cfg: &Cfg, c: [f64; 2], r: f64, n: f64, phase: f64, z0: f64, z1: f64, spokes: f64, r_clip: f64) -> impl Prim + 'static {
    let (bias, spoke, sunk) = (cfg.pick(-0.12, 0.1), cfg.pick(0.5, 0.65), cfg.pick(0.55, 0.5));
    let at = move |p: V3| {
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let (q, a) = (dx.hypot(dy), dy.atan2(dx));
        let tooth = (1.7 * (n * (a - phase)).cos() + bias).clamp(-1.0, 1.0);
        let mid = phase + ((a - phase) * n / (2.0 * PI)).round_ties_even() * 2.0 * PI / n;
        // no slivers of teeth cut off by the base edge
        let tooth = if (c[0] + r * mid.cos()).hypot(c[1] + r * mid.sin()) > r_clip - 0.35 { -1.0 } else { tooth };
        let out = (q - r - 0.62 * tooth) * 0.75;
        let da = (modulo(a - phase + PI / spokes, 2.0 * PI / spokes) - PI / spokes).abs() * q; // arc to the next spoke
        let web = (r - 1.55 - q).min(q - 0.27 * r).min(da - spoke); // > 0 inside a window
        let top = z1 - sunk * (web / 0.22).clamp(0.0, 1.0);
        out.max((p[2] - top) * 0.8).max((z0 - p[2]).max(p[0].hypot(p[1]) - r_clip))
    };
    Func(at, v(c[0] - r - 0.9, c[1] - r - 0.9, z0), v(c[0] + r + 0.9, c[1] + r + 0.9, z1))
}

/// Circle of n bolt heads of radius r round c, `big_r` from the axis `ax`, the first at angle a0.
#[allow(clippy::too_many_arguments)]
pub fn bolts(o: &mut Vec<Op>, c: V3, ax: V3, big_r: f64, n: f64, r: f64, a0: f64, k: f64) {
    let ax = ax.unit();
    let u = ax.cross(if ax[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) }).unit();
    let w = ax.cross(u);
    for i in (0..n as usize).map(|i| i as f64) {
        let t = a0 + i * 2.0 * PI / n;
        o.push(add(Sphere(c + (u * t.cos() + w * t.sin()) * big_r, r), k));
    }
}

/// Limb tube from a to b with a collar at each end and a band in the middle; `flare` widens the lower end.
pub fn tube_limb(cfg: &Cfg, o: &mut Vec<Op>, a: V3, b: V3, r: f64, flare: f64) {
    let (d, len) = ((b - a).unit(), (b - a).len());
    o.push(add(Cone(a, b, r, r * flare), 0.08));
    for (t, w) in [(0.27, cfg.pick(0.18, 0.42)), (0.76, cfg.pick(0.26, 0.45))] {
        o.push(add(disc(a + d * len * t, d, r * (1.0 + (flare - 1.0) * t) + 0.2, w, 0.08), 0.04));
    }
}

/// Three-toed plate foot under the ankle `an`, heading `fwd` (degrees from -Y), pitched toes-up; the sole is `sole` lower.
pub fn foot(o: &mut Vec<Op>, an: V3, fwd: f64, pitch: f64, sole: f64) {
    let f = Local { c: an, r: rot(0.0, 0.0, fwd) * rot(pitch, 0.0, 0.0), s: 1.0 };
    o.push(add(f.cone(V3::default(), v(0.0, 0.0, -sole + 0.65), 0.95, 1.1), 0.1));
    for (a, len) in [(-27.0_f64, 2.35), (0.0, 2.75), (27.0, 2.35), (180.0, 1.5)] {
        let t = a.to_radians();
        let d = v(t.sin(), -t.cos(), 0.0);
        let plate = v(0.56, len * 0.5, 0.42);
        o.push(add(f.cuboid(d * len * 0.5 + v(0.0, 0.0, -sole + 0.42), plate, 0.14, rot(0.0, 0.0, a)), 0.05));
        let toe = d * (len - 0.1) + v(0.0, 0.0, -sole);
        o.push(add(f.cone(toe + UP * 0.55, toe + UP * 0.58, 0.55, 0.55), 0.08)); // toe cap
    }
    o.push(add(f.sphere(V3::default(), 1.02), 0.05));
}

/// Three-fingered hand at the wrist, reaching along d, the palm facing `palm`; `grip`: point and axis of a haft it holds.
pub fn hand(cfg: &Cfg, o: &mut Vec<Op>, wr: V3, d: V3, palm: V3, grip: Option<(V3, V3)>) {
    let d = d.unit();
    let palm = (palm - d * palm.dot(d)).unit();
    let s = d.cross(palm);
    o.push(add(Sphere(wr, 0.72), 0.05));
    let Some((g, ax)) = grip else {
        let p = wr + d * 1.2;
        o.push(add(Cuboid(p, v(0.95, 0.85, 0.42), 0.2, M3([s, d, palm])), 0.15));
        for (x, a, len) in [(-0.72, -0.24, 2.0), (0.0, 0.0, 2.3), (0.72, 0.24, 2.0)] {
            let q = p + s * x + d * 0.6;
            let e = (d + s * a).unit();
            let m = q + e * len * 0.55;
            o.push(add(Tube::new(&[q, m, m + (e + palm * 0.25).unit() * len * 0.45], &[cfg.pick(0.4, 0.5); 3], false), 0.05));
            o.push(add(Sphere(m, cfg.pick(0.48, 0.57)), 0.03));
        }
        let q = p + s * 0.8 - d * 0.35;
        let thumb = [q, q + s * 0.95 + d * 0.3, q + s * 1.35 + d * 1.1];
        o.push(add(Tube::new(&thumb, &[cfg.pick(0.42, 0.52); 3], false), 0.05));
        return;
    };
    o.push(add(Cuboid((wr + g) / 2.0 + (g - wr) * 0.12, v(0.6, 0.6, 0.95), 0.25, M3([ax.cross(d), d, ax])), 0.1));
    let u = (d - ax * d.dot(ax)).unit();
    let w = ax.cross(u);
    for z in [-0.95, 0.0, 0.95] {
        // rings of finger round the haft
        let p: Vec<V3> = linspace(-2.6, 2.2, 13).map(|t| g + ax * z + (u * t.cos() + w * t.sin()) * 0.68).collect();
        o.push(add(Tube::new(&p, &[cfg.pick(0.38, 0.46); 13], false), 0.04));
    }
}

/// Level unit vector, `deg` degrees from -Y toward the left side.
pub fn az(deg: f64) -> V3 {
    let t = deg.to_radians();
    v(t.sin(), -t.cos(), 0.0)
}

/// Eye in a square bezel, lid and mouth on the side at azimuth a, `hc` from the middle of the body.
/// lid_drop: height of the lid's edge above the eye's middle.
pub fn square_face(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, hc: f64, a: f64, lid_drop: f64, look: &[f64]) {
    let ff = bb.r * rot(0.0, 0.0, a); // x across, -y out, z up
    let (nn, ss, uu) = (-ff.0[1], ff.0[0], ff.0[2]);
    let on = |x: f64, z: f64, y: f64| bb.c + nn * (hc + y) + ss * x + uu * z;
    let ee = on(0.0, 0.8, 0.0);
    o.push(add(Cuboid(ee, v(cfg.pick(2.4, 2.55), 0.62, 2.4), 0.25, ff), 0.06));
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            o.push(add(Sphere(ee + (ss * x + uu * z) * cfg.pick(1.95, 2.05) + nn * 0.6, cfg.pick(0.36, 0.55)), 0.03));
        }
    }
    o.push(sub(Sphere(ee + nn * 0.75, cfg.pick(1.78, 1.72)), 0.03));
    let (er, ec) = (1.68, ee - nn * 0.05);
    o.push(add(Sphere(ec, er), 0.0));
    let gg = (nn + ss * look[0] + uu * look[1]).unit(); // line of sight
    if !cfg.fdm {
        o.push(sub(Ring(ec + gg * (er * er - 1.05_f64.powi(2)).sqrt(), gg.unit(), 1.05, 0.12), 0.03));
    }
    o.push(sub(Cone(ec + gg * (er + 0.3), ec + gg * (er - 0.32), 0.58, 0.46), 0.05));
    o.push(add(Sphere(ec + gg * (er - 0.38) - ss * 0.2 + uu * 0.24, cfg.pick(0.3, 0.42)), 0.05));
    let ln = (nn * 0.42 - uu).unit();
    let p0 = ec + nn * 0.8 + uu * cfg.pick(lid_drop, lid_drop.min(0.7));
    let cfg2 = *cfg;
    let lid = move |p: V3| {
        let q = ((p[0] - ec[0]).powi(2) + (p[1] - ec[1]).powi(2) + (p[2] - ec[2]).powi(2)).sqrt();
        let s = (p[0] - p0[0]) * ln[0] + (p[1] - p0[1]) * ln[1] + (p[2] - p0[2]) * ln[2];
        (q - er - cfg2.pick(0.7, 1.12)).max(s)
    };
    o.push(add(Func(lid, ec - V3::splat(er) - V3::splat(1.2), ec + V3::splat(er) + V3::splat(1.2)), 0.05));
    // square-cornered mouth with grille bars
    let (zc, w) = (-2.5, cfg.pick(1.8, 1.9));
    o.push(add(Cuboid(on(0.0, zc, -0.2), v(w, 0.55, 0.8), 0.2, ff), 0.05));
    o.push(sub(Cuboid(on(0.0, zc, cfg.pick(0.5, 0.72)), v(w - cfg.pick(0.55, 0.8), 0.55, cfg.pick(0.34, 0.28)), 0.06, ff), 0.02));
    for &x in cfg.choose(&[-0.44, 0.44][..], &[0.0][..]) {
        o.push(add(Cuboid(on(x, zc, -0.05), v(cfg.pick(0.27, 0.62), 0.3, 0.6), 0.04, ff), 0.02));
    }
}

/// Hourglass with its middle at c, along ax: two plates, two bulbs and three posts.
pub fn hourglass(cfg: &Cfg, o: &mut Vec<Op>, c: V3, ax: V3) {
    let ax = ax.unit();
    let u = ax.cross(v(0.0, 1.0, 0.0)).unit();
    let vv = ax.cross(u);
    for sg in [-1.0, 1.0] {
        o.push(add(disc(c + ax * sg * 2.45, ax, 1.75, cfg.pick(0.38, 0.58), 0.1), 0.04));
        o.push(add(disc(c + ax * sg * 2.9, ax, 1.1, 0.25, 0.08), 0.04));
        o.push(add(Ellipsoid(c + ax * sg * 1.3, v(1.12, 1.12, 1.15), M3([u, vv, ax])), 0.12));
    }
    o.push(add(Cone(c - ax * 0.6, c + ax * 0.6, 0.55, 0.55), 0.25));
    for i in 0..3 {
        let t = 2.0 * PI * i as f64 / 3.0 + 0.5;
        let q = (u * t.cos() + vv * t.sin()) * 1.42;
        o.push(add(Cone(c + q - ax * 2.4, c + q + ax * 2.4, cfg.pick(0.34, 0.58), cfg.pick(0.34, 0.58)), 0.03));
        o.push(add(Sphere(c + q, cfg.pick(0.42, 0.64)), 0.04));
    }
}

/// A snail on the gear: foot, raised head with two eye stalks and a coiled shell.
pub fn snail(cfg: &Cfg, o: &mut Vec<Op>, p: V3, yaw: f64) {
    let ss = Local { c: p, r: rot(0.0, 0.0, yaw), s: cfg.pick(1.0, 1.15) };
    let qq = spline(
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
