//! Giant Frog, Medium, 25 mm base: a giant bullfrog / toad hybrid crouched low on its folded hind legs, mouth
//! agape, its tongue lashed out over the lower lip onto a beetle on the ground in front of it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::human::grad;
use crate::kits::monster::kobold::catmull;
use crate::kits::prims::Disc;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// A direction on the ground turned by deg.
fn turned(d: V3, deg: f64) -> V3 {
    let a = deg.to_radians();
    v(d[0] * a.cos() - d[1] * a.sin(), d[0] * a.sin() + d[1] * a.cos(), 0.0)
}

/// Rotation whose local z runs along axis (local x horizontal where possible).
fn along(axis: V3) -> M3 {
    let (u, vv, w) = frame(axis, UP);
    M3([u, vv, w])
}

/// Muscle belly: ellipsoid on segment a-b at parameter t, long axis along the segment.
fn spindle(a: V3, b: V3, t: f64, ru: f64, rv: f64, frac: f64, off: V3) -> impl Prim {
    let ll = (b - a).len();
    Ellipsoid(a + (b - a) * t + off, v(ru, rv, frac * ll), along(b - a))
}

/// Flat webbing slab: convex polygon pts (counter-clockwise, seen from above) at height zc, half thickness t,
/// with circular notches (center, radius) cut into the free edge.
fn web(pts: &[V3], zc: f64, t: f64, notches: Vec<(V3, f64)>) -> impl Prim + use<> {
    let edges: Vec<(V3, V3)> = (0..pts.len())
        .map(|i| {
            let d = pts[(i + 1) % pts.len()] - pts[i];
            (pts[i], v(d[1], -d[0], 0.0) / d.len()) // outward for counter-clockwise
        })
        .collect();
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let dist = move |p: V3| {
        let q = v(p[0], p[1], 0.0);
        let d = edges.iter().map(|&(a, n)| (q - a).dot(n)).fold(f64::NEG_INFINITY, f64::max);
        let d = notches.iter().fold(d, |d, &(c, r)| d.max(r - (q - c).len()));
        let dz = (p[2] - zc).abs() - t;
        d.max(0.0).hypot(dz.max(0.0)) + d.max(dz).min(0.0)
    };
    Func(dist, v(lo[0] - 0.3, lo[1] - 0.3, zc - t - 0.3), v(hi[0] + 0.3, hi[1] + 0.3, zc + t + 0.3))
}

/// Cones from point to point, tapering from r0 to r1.
fn chain(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let last = pts.len().max(2) as f64 - 1.0;
    for (i, w) in pts.windows(2).enumerate() {
        let r = |i: usize| r0 + (r1 - r0) * i as f64 / last;
        ops.push(add(Cone(w[0], w[1], r(i), r(i + 1)), k));
    }
}
/// One straight piece of a flat strap a-b: stadium cross-section of half width hw (tapering from
/// hwa to hwb) along u and half thickness ht along v, with rounded ends.
fn strap(a: V3, b: V3, u: V3, vv: V3, hwa: f64, hwb: f64, ht: f64) -> impl Prim {
    let ll = (b - a).len();
    let w = (b - a) / ll;
    let fn_ = move |p: V3| {
        let (px, py, pz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let s = px * w[0] + py * w[1] + pz * w[2];
        let sc = s.clamp(0.0, ll);
        let (qx, qy, qz) = (px - w[0] * sc, py - w[1] * sc, pz - w[2] * sc);
        let qa = (qx * u[0] + qy * u[1] + qz * u[2]).abs();
        let qb = qx * vv[0] + qy * vv[1] + qz * vv[2];
        let core = (hwa + (hwb - hwa) * sc / ll - ht).max(0.0);
        ((qa - core).max(0.0).powi(2) + qb * qb + (s - sc).powi(2)).sqrt() - ht
    };
    let e = hwa.max(hwb) + 0.1;
    Func(fn_, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e))
}

/// Width / thickness directions along pts, the width starting along ref and turning by twist degrees.
fn strap_frames(pts: &[V3], ref_: V3, twist: f64) -> Vec<(V3, V3)> {
    let n = pts.len();

    let mut out = Vec::new();
    for i in 0..n - 1 {
        let w = (pts[i + 1] - pts[i]).unit();
        let mut u0 = ref_ - w * ref_.dot(w);
        u0 = u0 / u0.len();
        let v0 = w.cross(u0);
        let th = (twist * i as f64 / (n as f64 - 2.0).max(1.0)).to_radians();
        let u = u0 * th.cos() + v0 * th.sin();
        out.push((u, w.cross(u)));
    }
    out
}

/// Flat strap leaf along pts: half width hw[i] (len(pts) values), half thickness ht, twisting.
fn ribbon(ops: &mut Vec<Op>, pts: &[V3], hw: &[f64], ht: f64, twist: f64, ref_: V3, k: f64) {
    for (i, (u, vv)) in strap_frames(pts, ref_, twist).into_iter().enumerate() {
        ops.push(add(strap(pts[i], pts[i + 1], u, vv, hw[i], hw[i + 1], ht), k));
    }
}

/// Folded crouch: thigh forward along the flank, shank folded back under it, tarsus forward again,
/// long foot with five toes in full webbing. Returns the thigh axis (hip, knee) for later details.
fn hind_leg(cfg: &Cfg, ops: &mut Vec<Op>, sx: f64, hh: f64) -> [V3; 3] {
    let hip = v(sx * 2.9, 5.0, hh + 3.8);
    let knee = v(sx * 5.9, 1.3, hh + 2.55);
    let ankle = v(sx * 4.5, 7.0, hh + 1.3);
    let tars = v(sx * 6.5, 3.8, hh + 0.62);
    // thigh: one smooth muscular mass, deepest a third of the way down, flattened against the flank
    ops.push(add(Cone(hip, knee, 1.75, 0.78), 0.9));
    ops.push(add(spindle(hip, knee, 0.4, 1.5, 1.3, 0.42, v(sx * 0.15, 0.0, 0.1)), 0.8));
    ops.push(add(spindle(hip, knee, 0.62, 1.05, 0.95, 0.3, v(sx * 0.25, 0.0, -0.15)), 0.5));
    ops.push(add(Sphere(knee, 0.78), 0.35));
    // shank: lies folded back under the thigh, calf belly behind the knee, slim towards the ankle
    ops.push(add(Cone(knee, ankle, 0.88, 0.5), 0.45));
    ops.push(add(spindle(knee, ankle, 0.3, 0.92, 0.78, 0.3, v(sx * 0.2, 0.0, -0.1)), 0.4));
    ops.push(add(Sphere(ankle, 0.55), 0.3));
    // tarsus: the frog's long ankle segment, running forward along the ground
    ops.push(add(Cone(ankle, tars, 0.55, 0.5), 0.3));
    let flat = |p: V3| v(p[0], p[1], 0.0);
    let d = flat(tars - ankle).unit();
    let lens = [2.2, 2.9, 3.7, 4.6, 3.4];
    let angs = [-40.0, -20.0, -2.0, 16.0, 36.0];
    let rt = cfg.pick(0.32, 0.5);
    let mut webs = Vec::new();
    for (j, (ll, a)) in lens.iter().copied().zip(angs.iter().copied()).enumerate() {
        let dd3 = turned(d, a * sx);
        let p0 = tars + v(0.0, 0.0, -0.05);
        let p1 = tars + dd3 * 0.36 * ll;
        let mut p2 = tars + dd3 * 0.72 * ll;
        p2[2] = hh + 0.68;
        let mut tip = tars + dd3 * ll;
        tip[2] = hh + 0.45;
        ops.push(add(Cone(p0, p1, 0.5, rt.max(0.42)), 0.25));
        ops.push(add(Cone(p1, p2, rt.max(0.42), rt.max(0.36)), 0.12));
        ops.push(add(Cone(p2, tip, rt.max(0.36), rt), 0.08));
        ops.push(add(Sphere(p2, (rt + 0.04).max(0.4)), 0.08)); // toe joint
        let tr = cfg.pick(0.42, 0.56); // tip tubercle
        ops.push(add(Ellipsoid(tip + dd3 * 0.05, v(tr, tr, tr * 0.78), along(dd3)), 0.08));

        webs.push(flat(tars) + dd3 * ll * (if j == 3 { 0.74 } else { 0.9 }));
        if j == 0 {
            // inner metatarsal tubercle (the toad's digging spade)
            let sp = tars + dd3 * 0.3 * ll + v(sx * 0.35 * d[1], -sx * 0.35 * d[0], 0.1);
            ops.push(add(Ellipsoid(sp, v(0.5, 0.32, 0.32), along(dd3)), 0.12));
        }
    }
    // full webbing between the toes, to near the tips (short of the fourth toe), with scalloped edges
    let hz = cfg.pick(0.3, 0.5);
    let mut pts = vec![flat(tars)];
    pts.extend(&webs);
    let area: f64 = (0..pts.len()).map(|i| (pts[i], pts[(i + 1) % pts.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    if area < 0.0 {
        pts[1..].reverse();
    }
    let notch = |w: &[V3]| {
        let m = (w[0] + w[1]) * 0.5;
        let c = (w[0] - w[1]).len();
        let s = 0.3 * c;
        let r = (c * c / 4.0 + s * s) / (2.0 * s);
        (m + (m - flat(tars)).unit() * (r - s), r)
    };
    let notches = webs.windows(2).map(notch).collect();
    ops.push(add(web(&pts, hh + 0.4, hz, notches), 0.2));
    [hip, knee, ankle]
}

/// Elbow out and back, forearm forward to a hand turned inward; four slender fingers with toe pads.
fn front_leg(cfg: &Cfg, ops: &mut Vec<Op>, sx: f64, hh: f64) -> [V3; 2] {
    let sh = v(sx * 3.3, -1.9, hh + 3.8);
    let el = v(sx * 5.0, -1.5, hh + 2.2);
    let wr = v(sx * 4.35, -5.1, hh + 0.85);
    ops.push(add(Cone(sh, el, 1.1, 0.78), 0.6));
    ops.push(add(spindle(sh, el, 0.4, 0.95, 0.85, 0.35, v(0.0, 0.0, 0.0)), 0.4));
    ops.push(add(Cone(el, wr, 0.8, 0.5), 0.35));
    ops.push(add(spindle(el, wr, 0.28, 0.82, 0.72, 0.28, v(0.0, 0.0, 0.05)), 0.35));
    let palm = wr + v(sx * -0.1, -0.4, -0.3);
    ops.push(add(Ellipsoid(palm, v(0.78, 0.72, 0.36), rot(0.0, 0.0, 20.0 * sx)), 0.3));
    let rt = cfg.pick(0.3, 0.5);

    for [a, ll] in [[-58.0, 1.5], [-24.0, 1.9], [6.0, 2.4], [36.0, 1.9]] {
        let dd3 = turned(v(0.0, -1.0, 0.0), (a - 22.0) * sx);
        let mut kn = palm + dd3 * 0.48 * ll;
        kn[2] = hh + 0.72;
        let mut tip = palm + dd3 * ll;
        tip[2] = hh + 0.42;
        ops.push(add(Cone(palm, kn, 0.4, rt.max(0.34)), 0.15));
        ops.push(add(Cone(kn, tip, rt.max(0.34), rt), 0.06));
        ops.push(add(Sphere(kn, (rt + 0.04).max(0.37)), 0.06)); // knuckle
        let pr = cfg.pick(0.42, 0.58); // toe pad
        ops.push(add(Ellipsoid(tip + dd3 * 0.08, v(pr, pr, pr * 0.62), along(dd3)), 0.06));
    }
    // nuptial pad on the inner side of the thumb
    let dd3 = turned(v(0.0, -1.0, 0.0), -80.0 * sx);
    ops.push(add(Ellipsoid(palm + dd3 * 0.55 + v(0.0, 0.0, 0.12), v(0.45, 0.32, 0.3), along(dd3)), 0.12));
    [sh, el]
}

/// Points on a ring round the limb axis a-b at parameter t, from angle a0 to a1 (deg; 0 = up).
fn ring_arc(a: V3, b: V3, t: f64, rad: f64, [a0, a1]: [f64; 2], n: usize) -> Vec<V3> {
    let (u, vv, _) = frame(b - a, UP);
    let c = a + (b - a) * t;
    linspace(a0, a1, n).map(|x| c + (vv * x.to_radians().cos() + u * x.to_radians().sin()) * rad).collect::<Vec<_>>()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 17;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.09);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 14.0), h);
    let skin = Arc::new(Noise3::new(1.6, seed + 1));
    let fine = Arc::new(Noise3::new(0.6, seed + 2));
    let papil = Arc::new(Noise3::new(0.3, seed + 3));
    let fdm = cfg.fdm;
    // skin undulation, fading towards the smooth belly
    let relief = grain([(0.07, &skin), (0.035, &fine)]);
    let sk = move |p: V3| ((p[2] - (hh + 2.2)) / 2.0).clamp(0.25, 1.0) * relief(p);
    // noise a on a finer scale k
    let finer = |a: f64, k: V3, n: &Arc<Noise3>| {
        let n = n.clone();
        move |p: V3| a * n.at(v(p[0] * k[0], p[1] * k[1], p[2] * k[2]))
    };
    let mut ops = Vec::new();
    // body
    let body_c = v(0.0, 2.0, hh + 3.9);
    ops.push(add(Displace(Ellipsoid(body_c, v(4.8, 5.4, 2.85), rot(-13.0, 0.0, 0.0)), sk.clone(), 0.11), 0.0));
    ops.push(add(Displace(Ellipsoid(v(0.0, -1.2, hh + 4.5), v(4.4, 2.7, 2.3), M3::ID), sk.clone(), 0.11), 1.4)); // shoulders
    for sx in [-1.0, 1.0] {
        // spreading flanks
        ops.push(add(Displace(Ellipsoid(v(sx * 3.1, 1.8, hh + 2.9), v(2.5, 4.3, 2.0), M3::ID), sk.clone(), 0.11), 1.2));
    }
    ops.push(add(Displace(Ellipsoid(v(0.0, 4.4, hh + 5.5), v(2.3, 1.9, 1.1), M3::ID), sk.clone(), 0.11), 1.2)); // sacral hump
    ops.push(add(Displace(Ellipsoid(v(0.0, 6.4, hh + 3.2), v(2.7, 1.7, 2.0), M3::ID), sk.clone(), 0.11), 1.0)); // rump to the vent
    ops.push(add(Ellipsoid(v(0.0, 0.8, hh + 1.6), v(3.8, 4.8, 1.5), M3::ID), 1.0)); // smooth belly
    // head: wide and flat, lower jaw dropped
    let (yh, zh) = (-1.3, hh + 5.2); // mouth corner (jaw hinge) line
    let (tu, tl) = (5.0_f64.to_radians().tan(), 15.0_f64.to_radians().tan());
    let rh = rot(15.0, 0.0, 0.0); // lower jaw turned down about the hinge
    let piv = v(0.0, yh, zh);
    ops.push(add(Displace(Ellipsoid(v(0.0, -4.5, zh + 0.8), v(4.5, 3.9, 1.55), rot(-5.0, 0.0, 0.0)), sk.clone(), 0.11), 1.2));
    ops.push(add(Displace(Ellipsoid(v(0.0, -6.9, zh + 0.8), v(2.8, 1.5, 1.1), rot(-5.0, 0.0, 0.0)), sk.clone(), 0.11), 0.9));
    ops.push(add(Displace(Ellipsoid(v(0.0, -2.2, zh + 0.65), v(4.4, 2.4, 1.75), M3::ID), sk.clone(), 0.11), 1.2)); // cheeks / temples
    let (c, rj) = (piv + rh * (v(0.0, -4.4, zh - 0.45) - piv), rh);
    ops.push(add(Displace(Ellipsoid(c, v(4.2, 3.8, 1.25), rj), sk.clone(), 0.11), 1.0)); // lower jaw
    ops.push(add(Ellipsoid(v(0.0, -3.0, hh + 3.0), v(3.5, 3.0, 1.35), M3::ID), 1.1)); // gular pouch
    ops.push(add(Ellipsoid(v(0.0, -2.6, hh + 2.3), v(2.7, 2.1, 0.9), M3::ID), 0.8)); // loose sag of the throat
    let zu = move |y: f64| zh + 0.06 + tu * (yh - y).max(0.0);
    let zl = move |y: f64| zh - 0.06 - tl * (yh - y).max(0.0);
    let mouth = move |p: V3| (p[2] - zu(p[1])).max(zl(p[1]) - p[2]).max(p[1] - yh);
    ops.push(sub(Func(mouth, v(-6.5, -11.0, zh - 3.0), v(6.5, yh + 0.6, zh + 1.5)), 0.18));
    // palate vault and mouth floor hollowed inside the lip margins
    let ry_p = cfg.pick(2.75, 2.35);
    ops.push(sub(Ellipsoid(v(0.0, -4.7, zu(-4.7)), v(cfg.pick(3.4, 3.0), ry_p, 0.5), rot(-5.0, 0.0, 0.0)), 0.3));
    let (c, rf) = (piv + rh * (v(0.0, -4.5, zh - 0.06) - piv), rh);
    ops.push(sub(Ellipsoid(c, v(cfg.pick(3.2, 2.8), cfg.pick(2.65, 2.3), 0.6), rf), 0.3));
    f.apply_ops(&ops);
    // limbs, eyes, tongue, beetle, scenery
    let mut ops = Vec::new();
    let sides = [-1.0, 1.0].map(|sx| (hind_leg(cfg, &mut ops, sx, hh), front_leg(cfg, &mut ops, sx, hh)));
    let (thighs, arms) = (Pair(sides.map(|s| s.0)), Pair(sides.map(|s| s.1)));
    // eyes: turret, eyeball, thick upper lid, thin lower lid
    let mut eyes = Vec::new();
    let er = 1.45_f64; // eyeball radius
    for sx in [-1.0, 1.0] {
        let ec = v(sx * 2.5, -4.35, hh + 8.0);
        let gz = v(sx * 0.8, -0.5, 0.3).unit();
        eyes.push((ec, gz));
        ops.push(add(Ellipsoid(v(sx * 2.3, -4.15, hh + 7.2), v(1.75, 1.95, 1.05), M3::ID), 0.6)); // eye turret
        ops.push(add(Sphere(ec, er), 0.12)); // eyeball, a full bulging globe
        let nu = (UP - gz * 0.35).unit();
        let lid_t = cfg.pick(0.34, 0.45);
        let lid = move |p: V3| {
            // a fold over the top of the globe only, its edge rolled
            let (dx, dy, dz) = (p[0] - ec[0], p[1] - ec[1], p[2] - ec[2]);
            let sph = (dx * dx + dy * dy + dz * dz).sqrt() - (er + lid_t);
            smax(sph, 0.62 * er - (dx * nu[0] + dy * nu[1] + dz * nu[2]), 0.3)
        };
        let e = er + lid_t + 0.1;
        ops.push(add(Func(lid, ec - V3::splat(e), ec + V3::splat(e)), 0.25)); // upper lid
        let nd = (v(0.0, 0.0, -1.0) - gz * 0.2).unit();
        let lt = cfg.pick(0.2, 0.35);
        let lowlid = move |p: V3| {
            let (dx, dy, dz) = (p[0] - ec[0], p[1] - ec[1], p[2] - ec[2]);
            let sph = (dx * dx + dy * dy + dz * dz).sqrt() - (er + lt);
            smax(sph, 0.75 * er - (dx * nd[0] + dy * nd[1] + dz * nd[2]), 0.2)
        };
        ops.push(add(Func(lowlid, ec - V3::splat(e), ec + V3::splat(e)), 0.1)); // lower lid
    }
    // tongue: flipped out from the front of the mouth floor, over the lower lip, arching down to the beetle
    let tp = vec![
        v(0.0, -5.0, zh - 1.25),
        v(-0.05, -7.0, zh - 1.2),
        v(-0.3, -8.7, zh - 1.3),
        v(-0.85, -10.0, zh - 0.95),
        v(-1.55, -10.7, hh + 2.6),
        v(-2.05, -10.45, hh + 1.55),
        v(-2.2, -10.1, hh + 1.25),
    ];
    let path = catmull(&tp, 7);
    let n = path.len();
    let uw = v(-0.3, -1.0, 0.0).unit().cross(UP).unit(); // width direction, normal to the arc
    let tht = cfg.pick(0.55, 0.62);
    let mut tframes: Vec<(V3, V3)> = Vec::new();
    for i in 0..n - 1 {
        let (a, b) = (path[i], path[i + 1]);
        let w = (b - a).unit();
        let mut u = uw - w * uw.dot(w);
        u = u / u.len();
        let mut vv = w.cross(u);
        if vv[2] < 0.0 && (i as f64) < 0.6 * (n as f64 - 1.0) {
            (vv, u) = (-vv, -u);
        }
        if tframes.last().is_some_and(|t| vv.dot(t.1) < 0.0) {
            (vv, u) = (-vv, -u);
        }
        tframes.push((u, vv));
        let (ta, tbb) = (i as f64 / (n as f64 - 1.0), (i as f64 + 1.0) / (n as f64 - 1.0));
        let el = strap(a, b, u, vv, 0.95 - 0.2 * ta, 0.95 - 0.2 * tbb, tht);
        if fdm {
            ops.push(add(el, 0.15));
        } else {
            ops.push(add(Displace(el, grain([(0.035, &papil)]), 0.04), 0.15));
        }
    }
    // the tongue's root: a broad fleshy body filling the mouth floor
    let (c, rt0) = (piv + rh * (v(0.0, -4.7, zh - 0.42) - piv), rh);
    let tb = Ellipsoid(c, v(cfg.pick(2.7, 2.3), cfg.pick(2.3, 2.0), 0.45), rt0);
    ops.push(if fdm { add(tb, 0.35) } else { add(Displace(tb, grain([(0.035, &papil)]), 0.04), 0.35) });
    let tip_c = v(-2.25, -10.0, hh + 1.4);
    let tuu = tframes[tframes.len() - 1].0;
    for s in [-1.0, 1.0] {
        // bilobed sticky pad
        ops.push(add(
            Displace(
                Ellipsoid(tip_c + tuu * s * 0.5, v(0.85, 0.9, 0.55), rot(0.0, 0.0, -20.0)),
                finer(0.05, V3::splat(2.0), &fine),
                0.05,
            ),
            0.35,
        ));
    }
    let mr = cfg.pick(0.32, 0.5);
    for [dx, dy] in [[-1.0, 0.3], [0.55, 0.75], [-0.2, -0.95], [0.9, -0.4]] {
        // mucus pooled round the pad
        ops.push(add(Ellipsoid(v(tip_c[0] + dx, tip_c[1] + dy, hh + 0.35), v(0.55, 0.45, 0.3), rot(0.0, 0.0, 40.0 * dx)), 0.3));
    }
    let i3 = (0.55 * (n as f64 - 1.0)) as usize; // mucus drip under the arch
    let top = path[i3] - tframes[i3].1 * (tht * 0.6);
    let bot = top + v(0.0, 0.0, -0.9);
    ops.push(add(Cone(top, bot, mr, mr * 0.9), 0.15));
    ops.push(add(Sphere(bot + v(0.0, 0.0, -0.1), mr + 0.1), 0.1));
    // mucus string from the palate to the tongue inside the gape
    let pa = v(0.9, -6.4, zu(-6.4) + 0.2);
    ops.push(add(Cone(pa, v(0.75, -6.55, zh - 0.9), mr, mr), 0.15));
    // beetle under the tongue pad
    let bc = v(-2.3, -9.85, hh + 0.75);
    let fwd = v(0.6, 0.8, 0.0).unit();
    let side = v(fwd[1], -fwd[0], 0.0);
    let yaw = (-fwd[0]).atan2(fwd[1]).to_degrees();
    ops.push(add(Ellipsoid(bc, v(1.0, 1.45, 0.65), rot(0.0, 0.0, yaw)), 0.1));
    let hc = bc + fwd * 1.55 + v(0.0, 0.0, -0.05);
    ops.push(add(Ellipsoid(hc, v(0.55, 0.45, 0.4), rot(0.0, 0.0, yaw)), 0.1));
    for s in [-1.0, 1.0] {
        // antennae and legs
        ops.push(add(
            Cone(
                hc + fwd * 0.3 + side * s * 0.25,
                hc + fwd * 1.1 + side * s * 0.75 + v(0.0, 0.0, -0.25),
                cfg.r_feature(0.3),
                cfg.r_feature(0.3),
            ),
            0.05,
        ));
        for (k, off) in [0.7, 0.0, -0.7].into_iter().enumerate() {
            let root = bc + fwd * off + side * s * 0.75 + v(0.0, 0.0, -0.2);
            let knee = root + side * s * 0.75 + fwd * (0.25 * (1.0 - k as f64)) + v(0.0, 0.0, 0.2);
            let mut foot = knee + side * s * 0.45 + fwd * (0.45 * (1.0 - k as f64)) + v(0.0, 0.0, -0.55);
            foot[2] = foot[2].max(hh + 0.25);
            ops.push(add(Cone(root, knee, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
            ops.push(add(Cone(knee, foot, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        }
    }
    // bulrushes at the back left: mud mound, twisting strap leaves, stalks with seed heads and spikes
    let clump = v(-6.3, 8.0, 0.0);
    ops.push(add(
        Displace(
            Ellipsoid(v(clump[0], clump[1], hh + 0.1), v(2.3, 1.9, 0.55), rot(0.0, 0.0, 35.0)),
            finer(0.15, v(1.5, 1.5, 1.0), &skin),
            0.16,
        ),
        0.4,
    ));
    let tang = v(-clump[1], clump[0], 0.0).unit(); // along the base rim
    let rad = clump.unit();
    let lht = cfg.pick(0.31, 0.55);
    let lhw = cfg.pick(0.85, 0.95);
    // (root offset along tang, radial), lean (tang, radial, inward-to-centre), height, twist, droop
    let leaves = [
        ([-1.0, 0.0], [-3.0, -1.2], 8.4, 170.0, 0.0),
        ([0.9, -0.2], [2.9, -1.2], 9.4, -150.0, 0.1),
        ([0.1, 0.3], [-0.9, 0.4], 10.4, 120.0, 0.0),
        ([-0.3, -0.6], [1.2, -2.4], 7.0, -200.0, 0.0),
        ([1.5, 0.0], [3.2, -1.0], 6.2, 140.0, 0.1),
        ([-1.6, -0.3], [-2.4, -2.0], 5.8, -120.0, 0.0),
    ];
    for ([ot, orr], [ltt, lr], ht, tw, droop) in leaves.iter().copied() {
        let root2 = clump + tang * ot + rad * orr;
        let lean = tang * ltt + rad * lr;
        let p0 = v(root2[0], root2[1], hh - 0.1);
        let p1 = v(root2[0] + 0.15 * lean[0], root2[1] + 0.15 * lean[1], hh + 0.45 * ht);
        let p2 = v(root2[0] + 0.5 * lean[0], root2[1] + 0.5 * lean[1], hh + 0.8 * ht);
        let p3 = v(root2[0] + lean[0], root2[1] + lean[1], hh + ht - droop);
        let pts = catmull(&[p0, p1, p2, p3], 18);
        let m = pts.len() - 1;
        let hw = (0..m + 1)
            .map(|i| {
                lhw * (if (i as f64) < 0.6 * m as f64 {
                    1.0 - 0.1 * i as f64 / m as f64
                } else {
                    (0.94 - 1.6 * (i as f64 / m as f64 - 0.6)).max(0.35)
                })
            })
            .collect::<Vec<_>>();
        let hw = hw.iter().copied().map(|x| x.max(cfg.pick(0.3, 0.5))).collect::<Vec<_>>();
        let refd = (if lean.len() > 0.001 { v(-lean[1], lean[0], 0.0) } else { v(1.0, 0.0, 0.0) }).unit();
        ribbon(&mut ops, &pts, &hw, lht, tw, refd, 0.12);
    }
    let stalks =
        [([-6.5, 7.7], [0.5, -0.3], 11.6, 3.0), ([-5.5, 8.5], [0.9, 0.1], 9.9, 2.6), ([-7.4, 6.8], [-0.3, -0.6], 8.3, 2.2)];
    let rs = cfg.r_haft(0.42);
    for ([x, y], lean, ht, hl) in stalks.iter().copied() {
        let hb = hh + ht - 1.6 - 0.3 - hl; // bottom of the seed head
        let p = vec![
            v(x, y, hh - 0.2),
            v(x + 0.25 * lean[0], y + 0.25 * lean[1], hh + 0.5 * (hb - hh)),
            v(x + lean[0], y + lean[1], hb),
        ];
        let pts = catmull(&p, 6);
        chain(&mut ops, &pts, rs + 0.05, rs, 0.05);
        let ax = (pts[pts.len() - 1] - pts[pts.len() - 3]).unit();
        let h_bot = pts[pts.len() - 1];
        let h_top = h_bot + ax * hl; // female head: a dense brown cylinder
        let s_bot = h_top + ax * 0.3; // short bare gap, then the thin male spike
        let top = s_bot + ax * 1.6;
        let hr = cfg.pick(0.88, 0.92);
        ops.push(add(Cone(h_bot, s_bot, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.05));
        let head = Disc((h_bot + h_top) * 0.5, ax, hr, hl / 2.0, 0.3);
        ops.push(add(Displace(head, finer(0.04, V3::splat(3.0), &fine), 0.045), 0.12));
        let sr = cfg.r_feature(0.3);
        ops.push(add(Displace(Cone(s_bot, top, sr + 0.05, sr), finer(0.03, V3::splat(4.0), &fine), 0.035), 0.05));
    }
    // stone at the front right
    ops.push(add(
        Displace(
            Ellipsoid(v(7.4, -6.4, hh + 0.55), v(1.6, 1.25, 1.0), rot(0.0, 0.0, 30.0)),
            finer(0.18, v(1.3, 1.3, 1.0), &skin),
            0.2,
        ),
        0.3,
    ));
    f.apply_ops(&ops);
    // surface details
    let mut ops = Vec::new();
    let (mut tymps, mut parot) = (Vec::new(), Vec::new());
    for (sx, (ec, _)) in [-1.0, 1.0].into_iter().zip(eyes.iter().copied()) {
        // tympanum: raised ring, recessed membrane, central papilla
        let nt = v(sx * 1.0, 0.12, 0.2).unit();
        let pt = f.surface_point(v(sx * 1.5, -1.95, zh + 1.45), nt, 40.0);
        let rt = 1.2_f64;
        if let Some(pt) = pt {
            tymps.push((pt, nt));
            let rtm = along(nt);
            ops.push(add(Ellipsoid(pt - nt * 0.12, v(rt + 0.1, rt + 0.1, 0.32), rtm), 0.25));
            ops.push(add(Ring(pt + nt * 0.15, nt, rt, cfg.pick(0.2, 0.35)), 0.08));
            // supratympanic fold: from behind the eye over the tympanum and down behind it to the shoulder
            let mut eu = UP - nt * nt[2];
            eu = eu / eu.len();
            let mut eb = nt.cross(eu) * sx * -1.0;
            if eb[1] < 0.0 {
                eb = -eb;
            }
            let mut fold = Vec::new();
            for a in linspace(150.0, -50.0, 9) {
                let q = pt + (eb * a.to_radians().cos() + eu * a.to_radians().sin()) * (rt + 0.55);
                if let Some(s) = f.surface_point(q - nt * 2.0, nt, 40.0) {
                    fold.push(s - nt * 0.1);
                }
            }
            let last = fold.last().copied().unwrap_or(pt);
            for q in [last + v(sx * 0.1, 0.6, -0.7), last + v(sx * 0.2, 1.0, -1.4)] {
                if let Some(s) = f.surface_point(q - v(sx * 2.0, 0.0, 0.0), v(sx, 0.0, 0.0), 40.0) {
                    fold.push(s - v(sx * 0.1, 0.0, 0.0));
                }
            }
            let fr = cfg.pick(0.36, 0.5);
            chain(&mut ops, &fold, fr, fr * 0.8, 0.3);
        }
        // parotoid gland behind the eye, above the fold
        let po = v(sx * 1.4, -0.9, hh + 4.5);
        let pdir = v(sx * 0.6, 0.0, 1.0).unit();
        if let Some(pp) = f.surface_point(po, pdir, 40.0) {
            let pn = grad(&f, pp);
            let long = (v(sx * 0.25, 1.0, -0.1) - pn * v(sx * 0.25, 1.0, -0.1).dot(pn)).unit();
            let rp = M3([long, pn.cross(long), pn]);
            ops.push(add(Displace(Ellipsoid(pp - pn * 0.15, v(2.0, 0.95, 0.62), rp), grain([(0.04, &fine)]), 0.05), 0.4));
            parot.push((pp, pn, long, pn.cross(long)));
        }
        // brow: the upper lid swelling and the toad's cranial crest along the inner edge of the eye
        let mut crest = Vec::new();
        for a in linspace(-60.0, 110.0, 7) {
            // 0 = straight inward, positive towards the back
            let dirv = v(-sx * a.to_radians().cos(), a.to_radians().sin(), 0.0);
            let q = ec + dirv * 1.75 + v(0.0, 0.0, -0.2);
            if let Some(s) = f.surface_point(q - v(0.0, 0.0, 2.0), UP, 40.0) {
                crest.push(s - v(0.0, 0.0, 0.12));
            }
        }
        chain(&mut ops, &crest, cfg.pick(0.33, 0.48), cfg.pick(0.3, 0.45), 0.3);
        // nostril rims at the snout tip, canthus ridge to the eye
        if let Some(nn) = f.surface_point(v(sx * 0.85, -6.6, zh + 0.8), v(0.0, -0.55, 0.85), 40.0) {
            ops.push(add(Sphere(nn, cfg.pick(0.38, 0.52)), 0.15));
            let mut can = Vec::new();
            for t in linspace(0.15, 0.85, 5) {
                let q = nn + (ec + v(0.0, -1.2, -0.6) - nn) * t;
                if let Some(s) = f.surface_point(v(q[0] * 0.3, q[1], zh), (q - v(q[0] * 0.3, q[1], zh)).unit(), 40.0) {
                    can.push(s - (q - v(q[0] * 0.3, q[1], zh)).unit() * 0.12);
                }
            }
            chain(&mut ops, &can, cfg.pick(0.28, 0.45), cfg.pick(0.3, 0.45), 0.25);
        }
        // fleshy mouth corner
        if let Some(mc) = f.surface_point(v(sx * 1.5, yh - 0.2, zh - 0.15), v(sx, 0.0, 0.0), 40.0) {
            ops.push(add(Ellipsoid(mc + v(-sx * 0.25, 0.35, -0.25), v(0.55, 1.0, 0.6), rot(30.0, 0.0, 0.0)), 0.3));
        }
        // dorsolateral ridge from behind the parotoid to the groin
        let mut ridge = Vec::new();
        for y in linspace(1.1, 5.8, 9) {
            let x = sx * (2.95 - 0.15 * (y - 1.1) / 4.7);
            if let Some(q) = f.surface_point(v(x * 0.5, y, hh + 4.0), v(x * 0.1, 0.0, 1.0), 40.0) {
                ridge.push(q - v(0.0, 0.0, 0.12));
            }
        }
        let rr = cfg.pick(0.36, 0.5);
        for (i, (a, b)) in ridge.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let ta = (0.55 + 0.45 * (i as f64).min(ridge.len() as f64 - 2.0 - i as f64) / 2.0).min(1.0);
            ops.push(add(Cone(a, b, rr * ta, rr * ta), 0.4));
        }
        // skin folds at the armpit (behind the arm root) and over the groin
        let [sh, el] = arms[sx];
        let ar = ring_arc(sh, el, 0.12, 1.05, [60.0, 200.0], 7);
        chain(&mut ops, &ar, cfg.pick(0.32, 0.5), cfg.pick(0.26, 0.5), 0.3);
        let [hip, knee, _] = thighs[sx];
        let gr = ring_arc(hip, knee, 0.16, 1.65, [-40.0, 110.0], 8);
        chain(&mut ops, &gr, cfg.pick(0.34, 0.5), cfg.pick(0.28, 0.5), 0.35);
    }
    // lip margins along both jaws
    let lr = cfg.pick(0.15, 0.45); // a thin jaw margin, not a rolled lip
    for upper in [true, false] {
        let mut lip = Vec::new();
        for a in linspace(-84.0, 84.0, 23) {
            let dr = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            let yg = -4.6 + dr[1] * 3.6;
            let z = if upper { zu(yg) + 0.22 } else { zl(yg) - 0.24 };
            let o = v(0.0, -4.6, z);
            if let Some(s) = f.surface_point(o, dr, 40.0) {
                if s[1] < yh - 0.4 {
                    lip.push(s - dr * 0.1);
                }
            }
        }
        for (a, b) in lip.windows(2).map(|w| (w[0], w[1])) {
            if (a - b).len() < 1.5 {
                ops.push(add(Cone(a, b, lr, lr), 0.15));
            }
        }
    }
    // warts and glands: mixed sizes, densest on the back, the parotoids and the haunches, none on the belly
    let mut warts: Vec<(V3, f64)> = Vec::new();
    let rmin = cfg.pick(0.3, 0.5);
    let mut try_wart = |rng: &mut Rng, warts: &mut Vec<(V3, f64)>, p: V3, nrm: V3, r: f64| {
        let near = |q: V3, d: f64| (p - q).len() < d;
        let jaws = p[1] < yh + 0.3 && p[2] < zh + 0.5;
        if nrm[2] < 0.12
            || jaws
            || p[2] < hh + 2.0
            || eyes.iter().any(|e| near(e.0, 2.1))
            || tymps.iter().any(|t| near(t.0, 1.75))
            || warts.iter().any(|&(q, rq)| near(q, 0.85 * (r + rq)))
        {
            return;
        }
        warts.push((p, r));
        let el = rng.uniform(1.0, 1.45);
        let across = (if nrm[2].abs() < 0.97 { nrm.cross(UP) } else { v(1.0, 0.0, 0.0) }).unit();
        let turn = rng.uniform(0.0, PI);
        let u = across * turn.cos() + nrm.cross(across) * turn.sin();
        ops.push(add(Ellipsoid(p - nrm * 0.2 * r, v(r * el, r, r * 0.6), M3([u, nrm.cross(u), nrm])), 0.1));
    };
    let wart_r = |rng: &mut Rng, dorsal: f64| {
        let x = rng.unit();
        if fdm {
            return if x < 0.35 * dorsal { rng.uniform(0.5, 0.7) } else { 0.5 };
        }
        if x < 0.22 * dorsal {
            return rng.uniform(0.5, 0.72);
        }
        if x < 0.65 {
            return rng.uniform(0.36, 0.5);
        }
        rng.uniform(0.3, 0.36)
    };
    let target = cfg.choose(210, 110);
    let mut tries = 0;
    let o = body_c + v(0.0, 0.3, -0.6);
    while warts.len() < target && tries < 5000 {
        tries += 1;
        let th = rng.uniform(0.0, 2.0 * PI);
        let ph = rng.uniform(0.0, 1.35);
        let d = v(th.cos() * ph.sin(), th.sin() * ph.sin() * 1.25, ph.cos());
        let Some(p) = f.surface_point(o, d, 40.0) else { continue };
        if p[1] < -2.2 {
            continue;
        }
        let nrm = grad(&f, p);
        let dorsal = nrm[2].clamp(0.0, 1.0);
        if rng.unit() > dorsal.powf(1.5) + 0.08 {
            // flanks get fewer
            continue;
        }
        let r = wart_r(&mut rng, dorsal);
        try_wart(&mut rng, &mut warts, p, nrm, r);
    }
    // small warts on the crown and around the parotoids
    for _ in 0..cfg.choose(60, 25) {
        let d = v(rng.uniform(-1.0, 1.0), rng.uniform(-0.5, 0.9), 0.9).unit();
        let Some(p) = f.surface_point(v(0.0, -3.2, zh + 0.6), d, 40.0) else { continue };
        let r = if fdm { rmin } else { rng.uniform(0.3, 0.38) };
        try_wart(&mut rng, &mut warts, p, grad(&f, p), r);
    }
    // tubercles on the upper surfaces of the thighs and shanks
    for sx in [-1.0, 1.0] {
        let [hip, knee, ankle] = thighs[sx];
        for _ in 0..cfg.choose(30, 14) {
            let [a, b] = if rng.unit() < 0.65 { [hip, knee] } else { [knee, ankle] };
            let c = a + (b - a) * rng.uniform(0.1, 0.9);
            let d = v(sx * rng.uniform(0.2, 1.0), rng.uniform(-0.4, 0.4), rng.uniform(0.4, 1.0)).unit();
            let Some(p) = f.surface_point(c, d, 40.0) else { continue };
            let r = if fdm { rmin } else { rng.uniform(0.3, 0.42) };
            try_wart(&mut rng, &mut warts, p, grad(&f, p), r);
        }
    }
    f.apply_ops(&ops);
    // fine cuts
    let mut ops = Vec::new();
    for (ec, gz) in eyes.iter().copied() {
        // horizontal pupils, iris rim
        let u = UP.cross(gz).unit();
        let rp = M3([u, gz.cross(u), gz]);
        if fdm {
            ops.push(sub(Ellipsoid(ec + gz * er, v(0.8, 0.38, 0.3), rp), 0.05));
        } else {
            ops.push(sub(Ellipsoid(ec + gz * er, v(0.74, 0.3, 0.2), rp), 0.03));
            ops.push(sub(Ring(ec + gz * (er - 0.15), gz, 0.78, 0.07), 0.02));
        }
    }
    for (pt, nt) in tymps.iter().copied() {
        // recessed membrane and its papilla
        ops.push(sub(Ellipsoid(pt + nt * 0.32, v(1.05, 1.05, 0.22), along(nt)), 0.08));
        if !fdm {
            ops.push(add(Sphere(pt + nt * 0.0, 0.24), 0.08));
        }
    }
    for sx in [-1.0, 1.0] {
        // nostril openings
        if let Some(nn) = f.surface_point(v(sx * 0.85, -6.6, zh + 0.8), v(0.0, -0.55, 0.85), 40.0) {
            ops.push(sub(Sphere(nn + v(sx * 0.05, -0.05, 0.12), cfg.pick(0.2, 0.36)), 0.05));
        }
    }
    if !fdm {
        for (pp, pn, lu, lv) in parot.iter().copied() {
            // gland pores
            for _ in 0..8 {
                let (a, b) = (rng.uniform(-0.75, 0.75), rng.uniform(-0.55, 0.55));
                if a * a + b * b > 0.6 {
                    continue;
                }
                let q = pp - pn * 0.15 + lu * a * 2.0 + lv * b * 0.95 + pn * 0.62 * (1.0 - a * a - b * b).max(0.0).sqrt();
                ops.push(sub(Sphere(q, 0.15), 0.04));
            }
        }
        for (p, r) in warts.iter().copied() {
            if r > 0.55 && rng.unit() < 0.6 {
                let nrm = grad(&f, p);
                ops.push(sub(Sphere(p + nrm * (r * 0.38), 0.13), 0.03));
            }
        }
    }
    // gular folds: loose transverse skin folds under the throat
    for y in [-2.2, -3.2, -4.1] {
        let mut g = Vec::new();
        for x in linspace(-2.3, 2.3, 7) {
            if let Some(s) = f.surface_point(v(x, y, hh + 3.4), v(0.0, -0.25, -1.0), 40.0) {
                if s[2] > hh + 1.7 {
                    g.push(s);
                }
            }
        }
        for (a, b) in g.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(a, b, cfg.pick(0.16, 0.3), cfg.pick(0.16, 0.3)), 0.15));
        }
    }
    // tongue: median sulcus on the exposed upper face
    for i in (0.25 * (n as f64 - 1.0)) as usize..(0.7 * (n as f64 - 1.0)) as usize {
        let (a, b) = (path[i], path[i + 1]);
        let vv = tframes[i].1;
        ops.push(sub(Cone(a + vv * (tht + 0.03), b + vv * (tht + 0.03), cfg.fdm_min(0.16, 0.4), cfg.fdm_min(0.16, 0.4)), 0.1));
    }
    f.apply_ops(&ops);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&fig);
    let fig_top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(out, &[("fig_top", fig_top)])
}
