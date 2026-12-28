//! Plate armor: plates turned round a limb, laminated domes and lapped fingers. From `detailed/death_knight.py`.
use crate::geom::{M3, V3, smoothstep};
use crate::kits::human::Pchip;
use crate::sdf::{Cone, Func, Op, Prim, Sphere, add, smax};
use std::f64::consts::FRAC_PI_2;

/// Frame (side, front, along) for a limb running along w with its outer face toward `front`.
pub fn axes(w: V3, front: V3) -> M3 {
    let w = w.unit();
    let fr = (front - w * front.dot(w)).unit();
    M3([fr.cross(w), fr, w])
}

/// Profile of overlapping plates over one plate, fr 0..1: rises to the lower edge, then a steep sloped return.
pub fn lap(fr: f64) -> f64 {
    if fr < 0.66 { fr / 0.66 - 0.5 } else { 0.5 - (fr - 0.66) / 0.34 }
}

/// Rolled edge: a round bead of width w and height h at t0.
pub fn rim(t: f64, t0: f64, w: f64, h: f64) -> f64 {
    h * (1.0 - ((t - t0) / w).powi(2)).clamp(0.0, 1.0).sqrt()
}

/// Plate turned round the line a-b. rows: [t, half width, front depth, back depth], t in 0..1 from a to b. keel: height and
/// width of a ridge down the front. relief(t, angle, mm from a) adds to the radius, by 0.5 mm at most.
pub fn shell(
    a: V3,
    b: V3,
    front: V3,
    rows: &[[f64; 4]],
    [keel, keel_w]: [f64; 2],
    edge: f64,
    relief: impl Fn(f64, f64, f64) -> f64 + Send + Sync,
) -> impl Prim {
    let length = (b - a).len();
    let r = axes(b - a, front);
    let t: Vec<f64> = rows.iter().map(|q| q[0]).collect();
    let (t0, t1) = (t[0], t[t.len() - 1]);
    let [rx, rf, rb] = [1, 2, 3].map(|i| Pchip::new(t.clone(), rows.iter().map(|q| q[i]).collect()));
    let m = rows.iter().flat_map(|q| &q[1..]).copied().fold(0.0, f64::max) + keel + 0.5;
    let at = move |p: V3| {
        let [u, v, w] = r.inv(p - a).0;
        let t = (w / length).clamp(t0, t1);
        let g = u.atan2(v);
        let depth = if v > 0.0 { rf.at(t) } else { rb.at(t) };
        let rad = 1.0 / ((g.sin() / rx.at(t)).powi(2) + (g.cos() / depth).powi(2)).sqrt();
        let rad = rad + keel * (-(g / keel_w).powi(2)).exp() + relief(t, g, w);
        smax((u.hypot(v) - rad) * 0.8, (t0 * length - w).max(w - t1 * length), edge)
    };
    let (e0, e1) = (a + (b - a) * t0, a + (b - a) * t1);
    Func(at, e0.min(e1) - V3::splat(m), e0.max(e1) + V3::splat(m))
}

/// Laminated dome (pauldron, couter): a cap round the axis w, then `lames` overlapping plates between the polar angles th0
/// and th1, each rising by `step`. radii: side, front, height along w.
pub fn dome(c: V3, w: V3, front: V3, radii: V3, lames: f64, step: f64, [th0, th1]: [f64; 2], ridge: f64) -> impl Prim {
    let r = axes(w, front);
    let (least, most) = (radii[0].min(radii[1]).min(radii[2]), radii[0].max(radii[1]).max(radii[2]));
    let at = move |p: V3| {
        let [u, v, q] = r.inv(p - c).0;
        let (x, y, z) = (u / radii[0], v / radii[1], q / radii[2]);
        let (th, g) = (x.hypot(y).atan2(z), u.atan2(v));
        let s = ((th - th0) / (th1 - th0) * lames).clamp(0.0, lames);
        let mut rel = if s > 0.0 { step * lap(s - s.floor()) } else { 0.0 }; // each plate rises to its lower edge
        if th < th0 {
            rel += 0.5 * step * smoothstep(th0 - 0.3, th0 - 0.06, th);
        }
        rel += ridge * (-((g.abs() - FRAC_PI_2) * th.clamp(0.2, 9.0) / 0.22).powi(2)).exp();
        smax(((x * x + y * y + z * z).sqrt() - 1.0) * least * 0.85 - rel, (th - th1) * least * 0.8, 0.12)
    };
    let m = V3::splat(most + step + ridge + 0.2);
    Func(at, c - m, c + m)
}

/// Armored finger: lapped plates, one over each bone.
pub fn finger(p: &[V3], r: f64) -> Vec<Op> {
    p.windows(2).flat_map(|q| [add(Cone(q[0], q[1], r * 1.08, r * 0.92), 0.03), add(Sphere(q[0], r * 1.17), 0.04)]).collect()
}
