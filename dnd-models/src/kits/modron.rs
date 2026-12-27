//! Parts of the modrons, march machines of brass (`modron_monodrone.py`): bolted plates, tube limbs, plate feet, three-fingered
//! hands, wing vanes and the floor of gears under them.
use crate::Cfg;
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::prims::Disc;
use crate::sdf::{Cone, Cuboid, Func, Local, Op, Prim, Sphere, Tube, add};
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
