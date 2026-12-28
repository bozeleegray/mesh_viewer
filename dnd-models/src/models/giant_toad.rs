//! Giant Toad (#1092), Large, 50 mm base: a fat old marsh toad halfway through swallowing an adventurer.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, frame, linspace, modulo, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::ghoul;
use crate::kits::monster::frog::{along, spindle, web};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const HINGE: V3 = v(0.0, -2.2, 15.0);
const OPEN_U: f64 = 13.0;
const OPEN_L: f64 = 15.0;
const EYE_R: f64 = 2.9;

/// Columns of a rotation whose z runs along axis, turned toward up.
fn axes(axis: V3, up: V3) -> M3 {
    let (u, w, n) = frame(axis, up);
    M3([u, w, n])
}

/// c turned by r about the jaw's hinge.
fn about(c: V3, r: M3) -> V3 {
    HINGE + r * (c - HINGE)
}

/// A direction on the ground turned by deg.
fn turned(d: V3, deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    v(d[0] * c - d[1] * s, d[0] * s + d[1] * c, 0.0)
}

/// Distance of a lip from the hinge plane: widest in the middle, closing toward the mouth corners.
fn gap(xx: f64, yy: f64, deg: f64) -> f64 {
    deg.to_radians().tan() * (HINGE[1] - yy).max(0.0) * (1.0 - 0.4 * (xx.abs() / 10.0).clamp(0.0, 1.0).powi(2))
}

fn body(f: &mut Field, seed: u64) {
    let (skin, fine) = (Noise3::new(3.0, seed + 1), Noise3::new(1.0, seed + 2));
    let sk = Arc::new(move |p: V3| {
        let w = ((p[2] - 6.0) / 5.0).clamp(0.2, 1.0);
        w * (0.16 * skin.at(p) + 0.07 * fine.at(p))
    });
    let lump = |c: V3, r: V3, rr: M3| {
        let sk = sk.clone();
        Displace(Ellipsoid(c, r, rr), move |p: V3| sk(p), 0.24)
    };
    let mut ops = Vec::new();
    ops.push(add(lump(v(0.0, 6.0, 10.2), v(11.3, 12.6, 8.2), rot(-24.0, 0.0, 0.0)), 0.0));
    ops.push(add(lump(v(0.0, 3.0, 5.2), v(12.2, 11.5, 5.6), M3::ID), 3.0)); // belly spread on the mud
    ops.push(add(lump(v(0.0, -3.5, 11.0), v(9.6, 7.0, 6.8), M3::ID), 2.5)); // shoulders
    ops.push(add(lump(v(0.0, 11.5, 11.4), v(5.2, 4.6, 3.8), rot(-35.0, 0.0, 0.0)), 3.0)); // sacral hump
    for s in [-1.0, 1.0] {
        ops.push(add(lump(v(s * 8.2, 4.0, 7.0), v(5.0, 8.5, 5.0), M3::ID), 2.5)); // sagging flanks
    }
    let (up, lo) = (rot(-OPEN_U * 0.7, 0.0, 0.0), rot(OPEN_L * 0.8, 0.0, 0.0));
    let (c, rr) = (about(v(0.0, -8.0, 17.8), up), up);
    ops.push(add(lump(c, v(10.0, 8.6, 3.9), rr), 2.2));
    let (c, rr) = (about(v(0.0, -12.6, 17.2), up), up);
    ops.push(add(lump(c, v(6.6, 4.4, 2.8), rr), 1.8)); // snout
    ops.push(add(lump(v(0.0, -3.4, 17.4), v(9.8, 5.0, 4.6), M3::ID), 2.4)); // temples
    let (c, rr) = (about(v(0.0, -8.0, 12.9), lo), lo);
    ops.push(add(lump(c, v(9.8, 8.5, 3.3), rr), 2.0)); // lower jaw
    ops.push(add(lump(v(0.0, -7.4, 7.8), v(8.2, 6.2, 5.0), M3::ID), 2.4)); // throat, full of adventurer
    let mouth = move |p: V3| {
        let (top, bot) = (HINGE[2] + 0.1 + gap(p[0], p[1], OPEN_U), HINGE[2] - 0.1 - gap(p[0], p[1], OPEN_L));
        (p[2] - top).max(bot - p[2]).max(p[1] - HINGE[1]) * 0.93
    };
    ops.push(sub(Func(mouth, v(-13.0, -22.0, 8.0), v(13.0, HINGE[1] + 0.8, 22.0)), 0.4));
    let rr = rot(-OPEN_U, 0.0, 0.0);
    let c = about(v(0.0, -8.2, 15.1), rr);
    ops.push(sub(Ellipsoid(c, v(7.4, 6.0, 1.3), rr), 0.5)); // palate
    let rr = rot(OPEN_L, 0.0, 0.0);
    let c = about(v(0.0, -8.2, 14.9), rr);
    ops.push(sub(Ellipsoid(c, v(7.4, 6.0, 1.2), rr), 0.5)); // mouth floor
    ops.push(add(Ellipsoid(c + v(0.0, -0.4, -0.4), v(5.2, 6.0, 1.1), rr), 0.5)); // tongue
    f.apply_ops(&ops);
}

fn legs(cfg: &Cfg, f: &mut Field) -> Pair<[V3; 6]> {
    let mut ops = Vec::new();
    let mut limbs = Pair([[V3::default(); 6]; 2]);
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle, tars) =
            (v(s * 8.2, 11.5, 7.6), v(s * 15.0, 2.6, 8.4), v(s * 12.2, 13.6, 2.7), v(s * 15.6, 6.6, 1.3));
        ops.push(add(Cone(hip, knee, 4.6, 2.3), 2.0));
        ops.push(add(spindle(hip, knee, 0.42, 4.3, 3.7, 0.5, v(s * 0.5, 0.0, 0.2)), 1.5));
        ops.push(add(Cone(knee, ankle, 2.3, 1.4), 0.8));
        ops.push(add(spindle(knee, ankle, 0.35, 2.5, 2.1, 0.34, v(s * 0.5, 0.0, -0.4)), 0.8));
        ops.push(add(Cone(ankle, tars, 1.5, 1.2), 0.6));
        let flat = |p: V3| v(p[0], p[1], 0.0);
        let d = flat(tars - ankle).unit();
        let mut webs = Vec::new();
        for (ll, a) in [(4.6, -50.0), (6.0, -26.0), (7.4, -4.0), (8.6, 16.0), (6.4, 40.0)] {
            let q = turned(d, a * s);
            let (mut k1, mut k2, mut tip) = (tars + q * 0.42 * ll, tars + q * 0.75 * ll, tars + q * ll);
            (k1[2], k2[2], tip[2]) = (1.35, 1.15, 0.75);
            ops.push(add(Cone(tars, k1, 1.05, 0.82), 0.5));
            ops.push(add(Cone(k1, k2, 0.82, 0.68), 0.2));
            ops.push(add(Cone(k2, tip, 0.68, 0.6), 0.15));
            ops.push(add(Sphere(k2, 0.84), 0.2));
            ops.push(add(Ellipsoid(tip, v(0.8, 0.95, 0.66), axes(v(0.0, 0.0, 1.0), q)), 0.15));
            webs.push(tars + q * ll * 0.84);
        }
        let mut pts = vec![flat(tars)];
        pts.extend(webs.iter().map(|&w| flat(w)));
        if (0..pts.len()).map(|i| pts[i].cross(pts[(i + 1) % pts.len()])[2]).sum::<f64>() < 0.0 {
            pts.reverse();
        }
        let mut notches = Vec::new();
        for (a, b) in webs.windows(2).map(|w| (w[0], w[1])) {
            let (m, c) = (flat(a + b) * 0.5, flat(a - b).len());
            let r = 0.72 * c;
            notches.push((m + (m - flat(tars)).unit() * (r - 0.3 * c), r));
        }
        ops.push(add(web(&pts, 0.62, cfg.pick(0.42, 0.55), notches), 0.4));
        // foreleg; the left hand stands on the shield
        let lift = if s > 0.0 { 1.0 } else { 0.0 };
        let (sh, el, wr) = (v(s * 8.4, -3.0, 11.5), v(s * 13.8, -2.6, 6.8), v(s * 11.6, -10.0, 2.5 + lift));
        ops.push(add(Cone(sh, el, 3.2, 2.1), 1.6));
        ops.push(add(spindle(sh, el, 0.45, 2.9, 2.6, 0.45, V3::default()), 1.0));
        ops.push(add(Cone(el, wr, 2.1, 1.3), 0.8));
        ops.push(add(spindle(el, wr, 0.32, 2.35, 2.1, 0.36, V3::default()), 0.8));
        let palm = wr + v(-s * 0.2, -0.9, -0.8);
        ops.push(add(Ellipsoid(palm, v(1.9, 1.7, 1.0), rot(0.0, 0.0, 20.0 * s)), 0.7));
        for (a, ll) in [(-62.0, 3.5), (-28.0, 4.5), (4.0, 5.2), (40.0, 4.3)] {
            let q = turned(v(0.0, -1.0, 0.0), (a - 16.0) * s);
            let (mut kn, mut tip) = (palm + q * 0.55 * ll, palm + q * ll);
            (kn[2], tip[2]) = (1.65 + lift, 0.7 + lift);
            ops.push(add(Cone(palm, kn, 0.95, 0.8), 0.4));
            ops.push(add(Cone(kn, tip, 0.8, 0.64), 0.12));
            ops.push(add(Sphere(kn, 0.9), 0.15));
            ops.push(add(Ellipsoid(tip, v(0.86, 0.95, 0.66), axes(v(0.0, 0.0, 1.0), q)), 0.15));
        }
        limbs[s] = [hip, knee, ankle, sh, el, wr];
    }
    f.apply_ops(&ops);
    limbs
}

/// What the later passes need to know of the face.
struct Face {
    /// Center and gaze.
    eyes: [(V3, V3); 2],
    /// Center and normal of the eardrums.
    ears: Vec<(V3, V3)>,
    /// Parotoid glands: center, normal, radius.
    glands: Vec<(V3, V3, f64)>,
    nostrils: Vec<V3>,
}

fn face(cfg: &Cfg, f: &mut Field) -> Result<Face> {
    let eyes = [-1.0, 1.0].map(|s| (v(s * 6.0, -8.4, 22.7), v(s * 0.72, -0.66, 0.12).unit()));
    let (mut ears, mut glands, mut nostrils) = (Vec::new(), Vec::new(), Vec::new());
    let mut ops = Vec::new();
    for (s, (ec, gz)) in [-1.0, 1.0].into_iter().zip(eyes) {
        ops.push(add(Ellipsoid(ec + v(-s * 0.4, 0.5, -2.7), v(3.7, 4.1, 2.3), M3::ID), 1.0)); // turret
        ops.push(add(Sphere(ec, EYE_R), 0.2));
        for (nrm, cut, t) in [
            ((v(0.0, 0.0, 1.0) - gz * 0.45).unit(), 0.2, cfg.pick(0.5, 0.6)),
            ((v(0.0, 0.0, -1.0) - gz * 0.3).unit(), 0.6, cfg.pick(0.4, 0.55)),
        ] {
            let lid = move |p: V3| {
                let (x, y, z) = (p[0] - ec[0], p[1] - ec[1], p[2] - ec[2]);
                smax((x * x + y * y + z * z).sqrt() - EYE_R - t, cut * EYE_R - (x * nrm[0] + y * nrm[1] + z * nrm[2]), 0.35)
            };
            let e = EYE_R + t + 0.2;
            ops.push(add(Func(lid, ec - V3::splat(e), ec + V3::splat(e)), 0.15));
        }
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for (s, (ec, _)) in [-1.0, 1.0].into_iter().zip(eyes) {
        // eardrum: ring round a sunk membrane
        let n = v(s, 0.15, 0.1).unit();
        let p = f.surface_point(v(s * 3.0, -3.0, 17.6), n, 40.0).ok_or("no eardrum")?;
        ears.push((p, n));
        ops.push(add(Ellipsoid(p - n * 0.3, v(2.0, 2.0, 0.7), along(n)), 0.4));
        ops.push(add(Ring(p + n * 0.25, n, 1.75, cfg.pick(0.38, 0.52)), 0.15));
        // parotoid gland, from behind the eye down over the shoulder
        for (y, x, r) in [(-2.6, 5.6, 2.0), (-0.6, 6.3, 2.5), (1.8, 7.0, 2.6), (4.2, 7.4, 1.9)] {
            let q = f.surface_point(v(s * x * 0.55, y, 13.5), v(s * 0.5, 0.0, 1.0).unit(), 40.0).ok_or("no gland")?;
            let nq = f.normal(q);
            glands.push((q, nq, r));
            ops.push(add(Ellipsoid(q - nq * 0.15, v(r, r * 1.1, 1.8), axes(nq, v(0.0, 1.0, 0.01))), 0.6));
        }
        // ridge from eye to nostril, nostril rim
        let no = f.surface_point(v(s * 1.9, -12.0, 18.5), v(s * 0.1, -0.75, 0.6).unit(), 40.0).ok_or("no nostril")?;
        nostrils.push(no);
        ops.push(add(Ring(no, f.normal(no), 0.62, cfg.pick(0.34, 0.5)), 0.25));
        let mut can = Vec::new();
        for t in linspace(0.12, 0.62, 5) {
            let q = no + (ec + v(-s * 0.6, -2.0, 0.0) - no) * t;
            if let Some(w) = f.surface_point(v(q[0], q[1], 18.6), v(0.0, 0.0, 1.0), 40.0) {
                can.push(w - v(0.0, 0.0, 0.2));
            }
        }
        ghoul::chain(&mut ops, &can, 0.55, 0.65, 0.5);
    }
    // rolled lips
    for up in [true, false] {
        let mut lip = Vec::new();
        for a in linspace(-88.0, 88.0, 45) {
            let q = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            let yg = -7.5 + q[1] * 7.5;
            let xg = q[0] * 9.0;
            let z = 15.0 + (if up { gap(xg, yg, OPEN_U) + 0.75 } else { -gap(xg, yg, OPEN_L) - 0.75 });
            if let Some(w) = f.surface_point(v(0.0, -7.5, z), q, 40.0) {
                lip.push(w - q * 0.3);
            }
        }
        for (a, b) in lip.windows(2).map(|w| (w[0], w[1])) {
            if (a - b).len() < 2.2 {
                ops.push(add(Cone(a, b, cfg.pick(0.6, 0.68), cfg.pick(0.6, 0.68)), 0.35));
            }
        }
    }
    f.apply_ops(&ops);
    Ok(Face { eyes, ears, glands, nostrils })
}

/// The place, normal and radius of every wart.
fn warts(cfg: &Cfg, f: &mut Field, face: &Face, limbs: &Pair<[V3; 6]>, palm: V3, rng: &mut Rng) -> Vec<(V3, V3, f64)> {
    let mut ops = Vec::new();
    let mut done: Vec<(V3, V3, f64)> = Vec::new();
    let mut put = |rng: &mut Rng, p: Option<V3>, r: f64| {
        let Some(p) = p.filter(|p| p[2] >= 4.5 && p[0].hypot(p[1]) <= 23.0) else { return };
        let n = f.normal(p);
        let lips = p[1] < -5.5 && p[2] < 19.5 && p[0].abs() < 11.5;
        if n[2] < -0.05
            || lips
            || face.eyes.iter().any(|e| (p - e.0).len() < 4.1)
            || face.ears.iter().any(|e| (p - e.0).len() < 2.8)
            || done.iter().any(|&(q, _, t)| (p - q).len() < 0.95 * (r + t))
            || (p[0] < -8.0 && (p - palm).len() < 5.4) // the hand under the skin stays clear
            || face.glands.iter().any(|&(g, _, t)| (p - g).len() < t + 0.7 * r + 0.3)
        {
            return;
        }
        let r = if p[1] < -9.0 { r.min(cfg.pick(0.55, 0.62)) } else { r };
        done.push((p, n, r));
        let size = v(r * rng.uniform(1.0, 1.25), r, r * 0.72);
        ops.push(add(Ellipsoid(p - n * 0.2 * r, size, axes(n, rng.normal3(0.0, 1.0))), 0.22));
    };
    let big = cfg.pick(0.45, 0.6);
    for (rlo, rhi, tries) in [(1.05, 1.5, 260), (0.7, 1.0, 700), (big, 0.68, cfg.choose(1500, 500))] {
        for _ in 0..tries {
            let r = rng.uniform(rlo, rhi);
            let u = rng.unit();
            if u < 0.62 {
                let mut q = rng.normal3(0.0, 1.0).zip(v(1.0, 1.1, 1.0), |a, b| a * b);
                q[2] = q[2].abs();
                put(rng, f.surface_point(v(0.0, 5.0, 9.0), q.unit(), 40.0), r);
            } else if u < 0.75 {
                let p = f.surface_point(v(rng.uniform(-5.0, 5.0), rng.uniform(-13.0, -2.0), 19.0), v(0.0, 0.0, 1.0), 40.0);
                put(rng, p, r.min(0.8));
            } else {
                let a = limbs[rng.choice(&[-1.0, 1.0])];
                let i = rng.choice(&[0, 0, 1, 3, 4]);
                let c = a[i] + (a[i + 1] - a[i]) * rng.uniform(0.05, 0.9);
                let d = v(c[0].signum() * rng.uniform(0.0, 1.0), rng.uniform(-0.6, 0.6), rng.uniform(0.1, 1.0));
                put(rng, f.surface_point(c, d.unit(), 40.0), r.min(0.95));
            }
        }
    }
    f.apply_ops(&ops);
    done
}

/// Open hand at the wrist c: fingers along q, fanned over `across`, palm facing -n.
fn hand(ops: &mut Vec<Op>, c: V3, q: V3, across: V3, n: V3, spread: f64, r: f64) {
    let rr = M3([across, q, n]);
    ops.push(add(Ellipsoid(c + q * 1.2, v(1.25, 1.4, 0.75), rr), 0.4));
    for (a, ll) in [-26.0_f64, -8.0, 9.0, 27.0].into_iter().zip([2.0, 2.4, 2.3, 1.9].into_iter()) {
        let a = (a * spread).to_radians();
        let d = (q * a.cos() + across * a.sin()).unit();
        let o = c + q * 1.6 + across * 1.8 * a.sin();
        let m = o + d * (ll * 0.6 + 0.4) + n * 0.25;
        ops.push(add(Cone(o, m, r * 1.1, r), 0.15));
        ops.push(add(Cone(m, m + d * ll * 0.5 - n * 0.35, r, r * 0.92), 0.08));
    }
    let d = (q * 0.5 - across).unit();
    ops.push(add(Cone(c + q * 0.5, c + q * 0.6 + d * 2.0, r * 1.25, r), 0.25));
}

/// The other hand, pushing the flank out from the inside.
fn swallowed_hand(f: &mut Field) -> Result<V3> {
    let n = v(-1.0, 0.05, 0.35).unit();
    let p = f.surface_point(v(0.0, 0.4, 9.4), n, 40.0).ok_or("no flank")?;
    let n = f.normal(p);
    let q = (v(0.0, -0.25, 1.0) - n * v(0.0, -0.25, 1.0).dot(n)).unit();
    let side = q.cross(n);
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(p - n * 0.2, v(3.2, 3.4, 1.2), M3([side, q, n])), 1.6));
    hand(&mut ops, p - q * 2.0 + n * 0.85, q, side, n, 1.35, 0.62);
    for op in &mut ops {
        op.k = op.k.max(0.35);
    }
    f.apply_ops(&ops);
    Ok(p)
}

fn victim(cfg: &Cfg, f: &mut Field, seed: u64) {
    let noise = Arc::new(Noise3::new(1.3, seed + 9));
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(v(0.0, -7.0, 14.6), v(3.5, 5.0, 2.7), M3::ID), 0.3)); // torso, going down
    ops.push(add(Ellipsoid(v(0.0, -13.4, 14.8), v(3.3, 3.0, 2.7), M3::ID), 0.5));
    let legs = [
        [v(-1.6, -14.2, 14.8), v(-6.9, -18.2, 15.6), v(-12.0, -16.0, 19.2), v(-0.3, -0.6, 0.7).unit()],
        [v(1.6, -14.2, 14.6), v(3.9, -19.4, 12.2), v(4.7, -18.3, 6.0), v(0.45, -0.75, -0.5).unit()],
    ];
    for [hip, knee, ank, toe] in legs.iter().copied() {
        let cloth = noise.clone();
        let fold = move |p: V3| {
            let r = (p - knee).len();
            0.13 * (4.2 * r + 2.5 * cloth.at(p)).sin() * (-(r / 4.0).powi(2)).exp() + 0.06 * cloth.at(p)
        };
        ops.push(add(Displace(Cone(hip, knee, 2.25, 1.65), fold.clone(), 0.2), 0.6));
        ops.push(add(Displace(Cone(knee, knee + (ank - knee) * 0.5, 1.6, 1.5), fold, 0.2), 0.3));
        let w = (ank - knee).unit();
        let cuff = knee + (ank - knee) * 0.42;
        ops.push(add(Cone(cuff, ank, 1.72, 1.3), 0.08)); // boot shaft
        ops.push(add(Ring(cuff + w * 0.15, w, 1.62, cfg.pick(0.42, 0.52)), 0.12));
        ops.push(add(Ring(ank - w * 0.5, w, 1.32, cfg.pick(0.3, 0.5)), 0.08)); // ankle strap
        let toe = (toe - w * toe.dot(w)).unit();
        let x = toe.cross(w);
        let rr = M3([x, toe, w]);
        ops.push(add(Ellipsoid(ank + w * 0.5 + toe * 1.3, v(1.35, 2.7, 1.15), rr), 0.5));
        ops.push(add(Ellipsoid(ank + w * 0.3 - toe * 0.4, v(1.3, 1.5, 1.4), rr), 0.4));
        let sole = ank + w * 1.45 + toe * 1.0;
        ops.push(add(Cuboid(sole, v(1.25, 2.9, 0.4), 0.38, rr), 0.1));
        ops.push(add(Cuboid(sole - toe * 2.0 + w * 0.5, v(1.15, 0.85, 0.55), 0.2, rr), 0.06)); // heel
    }
    // belt, buckle and a purse
    let pel = v(0.0, -13.6, 14.8);
    for (a, b) in linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>().windows(2).map(|w| (w[0], w[1])) {
        let g = |t: f64| pel + v(3.35 * t.cos(), 0.9, 2.75 * t.sin());
        ops.push(add(Cone(g(a), g(b), cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6)), 0.08));
    }
    // free arm out of the mouth corner
    let (el, wr) = (v(6.4, -9.5, 14.7), v(8.8, -16.0, 16.4));
    ops.push(add(Cone(v(4.5, -6.0, 14.4), el, 1.7, 1.5), 0.4));
    ops.push(add(Displace(Cone(el, wr, 1.5, 1.05), grain([(0.08, &noise)]), 0.09), 0.3));
    let d = (wr - el).unit();
    ops.push(add(Ring(wr - d * 0.5, d, 1.15, cfg.pick(0.36, 0.52)), 0.12));
    let side = d.cross(v(0.0, 0.0, 1.0)).unit();
    hand(
        &mut ops,
        wr,
        (d + v(0.0, 0.0, 0.35)).unit(),
        -side,
        (-side).cross((d + v(0.0, 0.0, 0.35)).unit()).unit(),
        1.5,
        cfg.pick(0.46, 0.58),
    );
    // slime strings between the lips
    for (x, y) in [(-7.4, -11.4), (-5.4, -13.6), (4.9, -13.9)] {
        let (a, b) = (v(x, y, 15.2 + gap(x, y, OPEN_U) + 0.3), v(x * 0.98, y + 0.2, 14.8 - gap(x, y, OPEN_L) - 0.3));
        let (m, r) = ((a + b) * 0.5, cfg.pick(0.36, 0.55));
        ops.push(add(Cone(a, m, r * 1.7, r), 0.3));
        ops.push(add(Cone(m, b, r, r * 1.6), 0.3));
    }
    f.apply_ops(&ops);
}

fn ground(cfg: &Cfg, f: &mut Field, seed: u64) {
    let cfg = *cfg;
    let (big, small) = (Noise2::new(5.0, seed + 20), Arc::new(Noise2::new(1.3, seed + 21)));
    let (pc, r0) = (v(-16.0, -8.0, 0.0), 5.6);
    let soil = small.clone();
    let ground = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let h = 0.42 + 0.26 * big.at(p[0], p[1]) + 0.12 * soil.at(p[0], p[1]);
        let q = (p[0] - pc[0]).hypot((p[1] - pc[1]) * 0.8) + 0.9 * big.at(p[0] + 9.0, p[1]);
        let w = ((r0 - q) / 0.9).clamp(0.0, 1.0);
        let water = 0.05 + 0.11 * (q * 2.0 * PI / 1.7).cos();
        let h = h + 0.28 * (-((q - r0 - 0.5) / 0.7).powi(2)).exp();
        let h = h * (1.0 - w) + water * w;
        (p[2] - (h * ((23.9 - r) / 1.3).clamp(0.0, 1.0) - 0.12)) * 0.85
    };
    f.add(Func(ground, v(-24.2, -24.2, -0.7), v(24.2, 24.2, 1.6)), 0.35);
    let mut ops = Vec::new();
    // shield under the left hand
    let (c, rr) = (v(14.2, -14.0, 0.75), rot(-3.0, 4.0, 25.0));
    let disc = move |at: V3| {
        let p = rr.inv(at - c);
        let r = p[0].hypot(p[1]);
        let top = 0.45 + 0.28 * ((r - 3.05) / 0.15).clamp(0.0, 1.0);
        let top = top
            - (if r < 3.0 { 0.16 * (-((modulo(p[0] + 0.65, 1.3) - 0.65) / cfg.pick(0.12, 0.17)).powi(2)).exp() } else { 0.0 });
        (p[2] - top).max(-p[2] - 1.0).max(r - 3.75) * 0.9
    };
    ops.push(add(Func(disc, c - V3::splat(4.2), c + V3::splat(4.2)), 0.06));
    for a in (0..8).map(|i| i as f64 * PI / 4.0) {
        ops.push(add(Sphere(c + rr * v(3.4 * a.cos(), 3.4 * a.sin(), 0.72), cfg.pick(0.36, 0.5)), 0.05));
    }
    // sword, point down in the mud
    let (b, u) = (v(-11.6, -18.2, 0.0), v(-0.14, 0.16, 1.0).unit());
    let rr = axes(u, v(0.75, 0.65, 0.0));
    let blade = 9.6;
    let sword = move |at: V3| {
        let p = rr.inv(at - b);
        let th = cfg.pick(0.62, 0.72) - 0.34 * p[0].abs() - cfg.pick(0.14, 0.0) * (-(p[0] / 0.22).powi(2)).exp();
        (p[1].abs() - th).max(p[0].abs() - 1.12).max((p[2] - blade).max(-p[2] - 0.6)) * 0.9
    };
    ops.push(add(Func(sword, b - V3::splat(3.0), b + v(3.0, 5.0, 11.0)), 0.05));
    let pp = |x: f64, z: f64| b + rr * v(x, 0.0, z);
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(pp(0.0, blade), pp(s * 2.5, blade - 0.45), 0.68, 0.55), 0.1));
        ops.push(add(Sphere(pp(s * 2.6, blade - 0.5), 0.75), 0.1));
    }
    ops.push(add(Cone(pp(0.0, blade), pp(0.0, blade + 3.4), 0.6, 0.6), 0.08));
    for z in arange(0.9, 3.0, 0.62).collect::<Vec<_>>() {
        ops.push(add(Ring(pp(0.0, blade + z), u, 0.5, cfg.pick(0.26, 0.3)), 0.05));
    }
    ops.push(add(Sphere(pp(0.0, blade + 3.9), 1.0), 0.1));
    ops.push(add(
        Displace(Ellipsoid(v(b[0], b[1], 0.1), v(2.2, 1.9, 0.9), M3::ID), move |p: V3| 0.15 * small.at(p[0], p[1]), 0.16),
        0.5,
    ));
    // toadstools
    for (x, y, h, r, t) in
        [(8.6, 18.4, 7.4, 3.0_f64, -8.0), (13.0, 16.2, 4.8, 2.2, 12.0), (4.4, 20.8, 3.4, 1.7, 5.0), (16.2, 14.6, 2.7, 1.4, 14.0)]
    {
        let top = v(x + 0.05 * t, y, h);
        ops.push(add(Cone(v(x, y, 0.0), top, 0.36 * r + 0.25, 0.27 * r + 0.15), 0.5));
        ops.push(add(Sphere(v(x, y, 0.3), 0.45 * r + 0.2), 0.5));
        let rc = rot(t, t, 0.0);
        let cap = move |at: V3| {
            let p = rc.inv(at - top);
            let e = ((p[0].powi(2) + p[1].powi(2) + (p[2] / 0.72).powi(2)).sqrt() - r) * 0.75;
            let gill = if r > 2.0 && !cfg.fdm { 0.12 * (p[1].atan2(p[0]) * (5.0 * r).round_ties_even()).cos() } else { 0.0 };
            let q = p[0].hypot(p[1]);
            smax(e, -p[2] - 0.35 * (1.0 - q / r) + gill * (q / r).clamp(0.0, 1.0), 0.3)
        };
        ops.push(add(Func(cap, top - V3::splat(r + 0.4), top + V3::splat(r + 0.4)), 0.25));
        for (a, el) in [(0.3_f64, 50.0_f64), (1.5, 35.0), (2.7, 48.0), (3.8, 34.0), (5.1, 46.0), (0.0, 88.0)] {
            let e = el.to_radians();
            let o = v(a.cos() * e.cos(), a.sin() * e.cos(), 0.72 * e.sin()) * r;
            ops.push(add(Ellipsoid(top + rc * (o * 0.97), v(0.17 * r + 0.08, 0.17 * r + 0.08, 0.1 * r + 0.1), rc), 0.15));
        }
    }
    // skull of an earlier meal
    let (c, rr) = (v(-9.4, 17.8, 1.7), rot(0.0, 0.0, 205.0) * rot(-14.0, 12.0, 0.0));
    let qqq = |qq: V3| c + rr * qq;
    ops.push(add(Ellipsoid(c, v(1.9, 2.3, 1.9), rr), 0.2));
    ops.push(add(Cuboid(qqq(v(0.0, -1.7, -1.1)), v(1.15, 0.85, 1.0), 0.4, rr), 0.5));
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(qqq(v(s * 1.25, -1.7, -0.5)), qqq(v(s * 1.7, -0.3, -0.6)), 0.45, 0.45), 0.25));
        ops.push(sub(Sphere(qqq(v(s * 0.8, -2.25, -0.15)), 0.6), 0.12));
    }
    ops.push(sub(Ellipsoid(qqq(v(0.0, -2.6, -1.0)), v(0.32, 0.5, 0.42), rr), 0.08));
    for x in [-0.6, 0.0, 0.6] {
        ops.push(sub(Cone(qqq(v(x, -2.65, -1.7)), qqq(v(x, -2.65, -2.4)), cfg.pick(0.1, 0.16), cfg.pick(0.1, 0.16)), 0.05));
    }
    f.apply_ops(&ops);
    let mut rng = Rng::new(seed + 3);
    for _ in 0..26 {
        let (a, q, s) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(16.0, 22.0), rng.uniform(0.5, 1.0));
        let p = v(q * a.cos(), q * a.sin(), 0.3);
        if {
            let q = p - pc;
            q[0].hypot(q[1])
        } > 6.5
            && {
                let q = p - c;
                q[0].hypot(q[1])
            } > 3.5
        {
            f.add(Ellipsoid(p, v(s * 1.3, s, s * 0.8), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.15);
        }
    }
}

fn cuts_part(cfg: &Cfg, f: &mut Field, face: &Face, warts: &[(V3, V3, f64)], rng: &mut Rng) {
    let mut ops = Vec::new();
    for (ec, gz) in face.eyes {
        let g = (gz + v(0.0, 0.0, 0.02)).unit();
        let u = v(0.0, 0.0, 1.0).cross(g).unit();
        let rr = M3([u, g.cross(u), g]);
        ops.push(sub(Ellipsoid(ec + g * EYE_R, v(1.35, 0.5, 0.5), rr), 0.06));
    }
    for (p, n) in face.ears.iter().copied() {
        ops.push(sub(Ellipsoid(p + n * 0.6, v(1.45, 1.45, 0.45), along(n)), 0.1));
    }
    for &no in &face.nostrils {
        ops.push(sub(Sphere(no + v(0.0, -0.1, 0.25), 0.5), 0.1));
    }
    for (bow, z) in [(0.7, 7.6), (-0.5, 5.4)] {
        // throat folds
        let mut g = Vec::new();
        for a in linspace(-62.0, 62.0, 17) {
            if let Some(w) = f.surface_point(
                v(0.0, -4.0, z + bow * (2.0 * a).to_radians().cos()),
                v(a.to_radians().sin(), -a.to_radians().cos(), 0.0),
                40.0,
            ) {
                if w[1] < -6.0 && w[0].hypot(w[1] + 4.0) < 11.5 && w[0].abs() < 7.5 {
                    g.push(w + (w - v(0.0, -4.0, w[2])).unit() * 0.13);
                }
            }
        }
        for (a, b) in g.windows(2).map(|w| (w[0], w[1])) {
            if (a - b).len() < 2.5 {
                ops.push(sub(Cone(a, b, 0.3, 0.3), 0.7));
            }
        }
    }
    if !cfg.fdm {
        for (p, n, r) in face.glands.iter().copied() {
            for _ in 0..7 {
                let q = p + along(n) * v(rng.uniform(-0.65, 0.65) * r, rng.uniform(-0.65, 0.65) * r, 0.0);
                if let Some(w) = f.surface_point(q - n * 1.0, n, 4.0) {
                    ops.push(sub(Sphere(w + n * 0.05, 0.24), 0.06));
                }
            }
        }
        for (p, n, r) in warts.iter().copied() {
            if r > 0.85 {
                ops.push(sub(Sphere(p + n * r * 0.6, 0.27), 0.08));
            }
        }
    }
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1092;
    let (_, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 28.5), cfg.vox(0.135));
    body(&mut f, seed);
    let limbs = legs(cfg, &mut f);
    let face = face(cfg, &mut f)?;
    let palm = swallowed_hand(&mut f)?;
    let warts = warts(cfg, &mut f, &face, &limbs, palm, &mut rng);
    cuts_part(cfg, &mut f, &face, &warts, &mut rng);
    victim(cfg, &mut f, seed);
    ground(cfg, &mut f, seed);
    if cfg.fdm {
        f.map(|_, d| d - 0.06); // grow every surface a little, as the roster's FDM_GROW does
    }
    f.floor(-0.55);
    f.within(r_top - 0.12);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = bevel_base(50.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh));
    if !cfg.draft && m.decompose().iter().filter(|p| p.volume() > 0.05).count() > 1 {
        return Err("detached piece".into());
    }
    figure(largest(m).simplify(cfg.vox(0.004)), &[("top", face.eyes[0].0[2] + EYE_R)])
}
