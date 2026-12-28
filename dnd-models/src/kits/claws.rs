//! Bony clawed hands (`detailed/ghoul.py`) and licks of flame (`detailed/imp.py`).
use crate::geom::{v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::parts::bezier_tube_ops;
use crate::kits::prims::MuscleSeg;
use crate::noise::Noise3;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Op};
use crate::Cfg;
use std::sync::Arc;

/// Rodrigues rotation of v about unit axis ax by deg.
pub fn rot_axis(vv: V3, ax: V3, deg: f64) -> V3 {
    let t = deg.to_radians();
    vv * t.cos() + ax.cross(vv) * t.sin() + ax * ax.dot(vv) * (1.0 - t.cos())
}

/// Lick of fire at c: a lumpy core and three curling tongues rising to points.
pub fn flame_ops(cfg: &Cfg, c: V3, s: f64, nz: &Arc<Noise3>) -> Vec<Op> {
    let mut ops = Vec::new();
    let nz = nz.clone();
    let core = Displace(Ellipsoid(c, v(0.75, 0.75, 0.95) * s, M3::ID), move |p: V3| 0.12 * nz.at(p), 0.12);
    ops.push(add(core, 0.0));
    for (ang, hgt, lean) in [(0.0, 2.3, 0.25), (130.0, 1.7, 0.55), (250.0, 1.5, 0.6)] {
        let a = f64::to_radians(ang);
        let d = v(a.cos(), a.sin(), 0.0);
        let p0 = c + d * 0.3 * s + v(0.0, 0.0, 0.3 * s);
        let p1 = c + d * (0.25 + lean * 0.4) * s + v(0.0, 0.0, hgt * 0.55 * s);
        let p2 = c + d * lean * 0.5 * s - v(-d[1], d[0], 0.0) * 0.35 * s + v(0.0, 0.0, hgt * s);
        ops.extend(bezier_tube_ops(p0, p1, p2, 0.6 * s, cfg.r_feature(0.16), 9, 0.15));
    }
    ops
}

/// Bony finger or toe: waisted phalanges with swollen knuckles, curling about curl_ax by `curl`
/// degrees per joint, ending in a tapering hooked talon. dorsal: back-of-finger direction (knuckle side).
pub fn digit(cfg: &Cfg, ops: &mut Vec<Op>, base: V3, d: V3, curl_ax: V3, lens: &[f64], r: f64, curl: f64, talon: f64, t_curl: f64, dorsal: V3) {
    let (mut p, mut dd) = (base, d.unit());
    let ax = curl_ax.unit();
    let rmin = cfg.pick(0.31, 0.5);
    for (i, l) in lens.iter().copied().enumerate() {
        let q = p + dd * l;
        let dv = dorsal.perp(dd);
        let rr = r * (1.0 - 0.1 * (i as f64));
        let prof = [[0.0, rr * 1.18, rr * 1.12, 0.03], [0.45, rr * 0.92, rr * 0.86, 0.0], [1.0, rr * 1.04, rr * 1.0, 0.02]];
        ops.push(add(MuscleSeg::new(p, q, dv, &prof, rmin), 0.07));
        p = q;
        dd = rot_axis(dd, ax, curl).unit();
    }
    // talon: keratin hook from the last joint, tapering to a point and curving on along the curl
    let rt0 = (r * 0.82).max(rmin);
    let tip_r = cfg.pick(0.09, 0.5);
    let mut pts = vec![p];
    let mut dt = dd;
    let seg = talon / 4.0;
    for i in 0..4 {
        dt = rot_axis(dt, ax, t_curl / 4.0 * (1.0 + 0.3 * (i as f64))).unit();
        pts.push(pts[pts.len() - 1] + dt * seg);
    }
    for i in 0..4 {
        let ra = rt0 + (tip_r - rt0) * (i as f64 / 4.0).powf(2.5);
        let rb = rt0 + (tip_r - rt0) * ((i + 1) as f64 / 4.0).powf(2.5);
        ops.push(add(Cone(pts[i], pts[i + 1], ra, rb), if i == 0 { 0.04 } else { 0.0 }));
    }
}

/// Long, bony hand: a flat palm with metacarpal tendons on the back, four three-jointed knuckled fingers
/// ending in hooked talons, and a two-jointed thumb.
pub fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm_n: V3, s: f64, spread: f64, curl: f64, talon: f64, thumb_curl: f64) {
    let f = fwd.unit();
    let pn = (palm_n).perp(f); // palm side
    let sd = pn.cross(f).unit();
    let bk = -pn; // back of the hand
    let m = M3([sd, pn, f]);
    let pc = wrist + f * 0.75 * s;
    ops.push(add(Ellipsoid(pc - pn * 0.02, v(0.68, cfg.pick(0.3, 0.5), 0.85) * s, m), 0.22));
    ops.push(add(Ellipsoid(pc + pn * 0.12 - sd * 0.32 * s - f * 0.25 * s, v(0.26, 0.2, 0.36) * s, m), 0.18)); // thenar pad
    let r = cfg.pick(0.3, 0.5) * s;
    let tr = cfg.pick(0.1, 0.42);
    for a in [-1.5_f64, -0.5, 0.5, 1.5] {
        let d = rot_axis(f, pn, a * spread);
        let knk = pc + f * 0.7 * s + sd * a * 0.32 * s;
        // metacarpal tendon on the back of the hand from the wrist to the knuckle
        ops.push(add(Cone(wrist + f * 0.15 * s + sd * a * 0.12 * s + bk * 0.18 * s, knk + bk * 0.2 * s, tr, tr), 0.1));
        ops.push(add(Ellipsoid(knk + bk * 0.12 * s, v(0.22, 0.2, 0.24) * s, m), 0.08)); // knuckle head
        let ln = (0.95 - 0.13 * a.abs() - (if a > 1.0 { 0.08 } else { 0.0 })) * s;
        digit(cfg, ops, knk, d, -sd, &[ln, ln * 0.72, ln * 0.55], r, curl, talon * 0.95 * s, 40.0, bk);
    }
    let tb = pc - sd * 0.6 * s - f * 0.25 * s + pn * 0.12 * s;
    let td = (f * 0.6 - sd * 0.6 + pn * 0.5).unit();
    digit(cfg, ops, tb, td, -sd, &[0.6 * s, 0.48 * s], r * 1.05, thumb_curl, talon * 0.75 * s, 40.0, (bk - sd * 0.5).perp(td));
}

/// A hand: d along the fingers, palm the way the palm faces, thumb the side the thumb is on.
pub fn slim_hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, d: V3, palm: V3, thumb: V3, curl: f64, spread: f64, s: f64) -> V3 {
    let d = d.unit();
    let palm = (palm - d * palm.dot(d)).unit();
    let t = d.cross(palm);
    let t = if t.dot(thumb) > 0.0 { t } else { -t };
    let c = wrist + d * 0.75 * s;
    ops.push(add(Ellipsoid(c, v(0.72, 0.42, 0.9) * s, M3([t, palm, d])), 0.2));
    let r = cfg.r_feature(0.3);
    let ls = if cfg.fdm { &[1.25, 1.45, 1.15][..] } else { &[1.25, 1.4, 1.3, 1.05] }; // room for a gap between thicker fingers
    for (i, l_) in ls.iter().enumerate() {
        let k = 0.6 - 1.2 * i as f64 / (ls.len() as f64 - 1.0);
        let a = c + (d * 0.55 + t * k) * s;
        let b = a + (d * *l_ * 0.55 + t * k * 0.5 * spread + palm * curl * 0.35) * s;
        let e = b + (d * *l_ * 0.5 * (1.0 - 0.5 * curl) + t * k * 0.45 * spread + palm * curl * 0.7) * s;
        ops.push(add(limb(&[a, b, e], &[r * 1.05, r, r * 0.95], 4), 0.06));
    }
    let a = c + (t * 0.45 - d * 0.4) * s;
    ops.push(add(
        limb(&[a, a + (t * 0.6 + d * 0.45 + palm * 0.3) * s, a + (t * 0.75 + d * 1.0 + palm * 0.6) * s], &[r * 1.15, r * 1.05, r], 4),
        0.08,
    ));
    c
}
