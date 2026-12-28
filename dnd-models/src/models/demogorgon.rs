//! Demogorgon, a demon prince of the Abyss (Huge, on the repository's 50 mm Large base, as the hydra and
//! iron golem are): a hulking, two-headed demon rearing among the ruins of a temple, one tentacle arm raised
//! and lashing forward, the other coiled tight round a broken column, its two baboon heads on long serpentine
//! necks each with its own temper: the right head roars up and out with its jaws gaping, the left glares
//! down at the viewer, head cocked, lips drawn back off its fangs.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::Band;
use crate::kits::{bones, parts, place};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// De Casteljau point on the Bezier curve with control points ctrl at t.
fn bez(ctrl: &[V3], t: f64) -> V3 {
    let mut pp = ctrl.iter().copied().map(|p| p).collect::<Vec<_>>();
    while pp.len() > 1 {
        pp = pp.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| a + (b - a) * t).collect::<Vec<_>>();
    }
    pp[0]
}

fn curve(ctrl: &[V3], n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| bez(ctrl, t)).collect::<Vec<_>>()
}

/// Cone chain along pts with radii rads; the first segment blends with k0.
fn tube(pts: &[V3], rads: &[f64], k: f64, k0: f64) -> Vec<Op> {
    (0..pts.len() - 1)
        .map(|i| add(Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), if i == 0 { k0 } else { k }))
        .collect::<Vec<_>>()
}

/// Rotation whose local -Y is fwd and local +Z is as close to up_hint as possible, rolled about fwd.
fn head_frame(fwd: V3, up_hint: V3, roll: f64) -> M3 {
    let fw = fwd.unit();
    let side = up_hint.cross(fw).unit();
    let up = side.cross(-fw);
    let rr = M3([side, -fw, up]);
    if roll != 0.0 { rr * rot(0.0, roll, 0.0) } else { rr }
}

/// What the rest of a figure needs of a head: cranium, rotation, scale, where the neck joins, highest point.
#[derive(Clone, Copy)]
struct Info {
    c: V3,
    r: M3,
    s: f64,
    neck: V3,
    top: V3,
}

/// Mandrill-like baboon head at cranium centre C, rotation R (local -Y forward), scale s.
/// Returns (body ops, detail ops, info).

fn head(cfg: &Cfg, cc: V3, rrr: M3, s: f64, jaw_open: f64, snarl: f64, rng: &mut Rng) -> (Vec<Op>, Vec<Op>, Info) {
    let cc = cc;
    let pp = |q: V3| cc + rrr * q * s;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad * s, rr.map_or(rrr, |rr| rr));
    let piv = v(0.0, -0.4, -1.35);
    let rjl = rot(jaw_open, 0.0, 0.0);
    let jt = |q: V3| pp(piv + rjl * (q - piv));
    let rj = rrr * rjl;
    let lift = 0.25 * snarl;
    // cranium occipital crest heavy overhanging brow ridge throat and jowls into the neck
    let mut body = vec![
        add(ee(v(0.0, 0.4, 0.3), v(2.3, 2.5, 2.1), None), 0.0),
        add(ee(v(0.0, 1.4, 1.35), v(0.75, 1.3, 0.8), None), 0.5 * s),
        add(ee(v(0.0, -1.6, 1.15), v(2.35, 0.95, 0.85), None), 0.5 * s),
        add(ee(v(0.0, -1.2, -2.0), v(1.6, 1.4, 1.0), None), 0.6 * s),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.65, -1.2, -0.2), v(1.0, 1.4, 0.95), None), 0.5 * s)); // cheekbones
    }
    for [q, rad] in [
        [v(0.0, -2.9, -0.15), v(1.75, 1.5, 1.35)],
        [v(0.0, -4.4, -0.3), v(1.55, 1.3, 1.15)],
        [v(0.0, -5.6, -0.35), v(1.35, 0.9, 1.0)],
    ] {
        body.push(add(ee(q, rad, None), 0.5 * s)); // the long muzzle
    }
    body.push(add(ee(v(0.0, -3.8, 0.75), v(0.55, 2.2, 0.38), None), 0.4 * s)); // raised nasal bridge
    body.push(add(ee(v(0.0, -6.3, -0.1), v(1.3, 0.42, 0.92), None), 0.25 * s)); // broad, flat nose pad
    for sx in [-1.0, 1.0] {
        // swollen, ridged cheek pads along the muzzle
        body.push(add(ee(v(sx * 1.35, -3.9, 0.15), v(0.75, 2.0, 0.85), None), 0.35 * s));
    }
    for sx in [-1.0, 1.0] {
        // snarling upper-lip rolls
        body.extend(bones::bezier_tube(
            pp(v(sx * 1.4, -2.6, -1.05 + lift)),
            pp(v(sx * 1.3, -4.3, -1.15 + lift)),
            pp(v(sx * 0.85, -6.0, -1.05 + lift * 0.5)),
            0.34 * s,
            0.26 * s,
            8,
            0.2 * s,
        ));
    }
    // the mouth
    body.push(sub(Ellipsoid(pp(v(0.0, -4.2, -1.55)), v(1.15, 2.7, 0.5) * s, rrr * rot(jaw_open * 0.5, 0.0, 0.0)), 0.12 * s));
    for [q, rad] in [
        [v(0.0, -2.4, -1.75), v(1.25, 1.4, 0.7)],
        [v(0.0, -3.8, -1.85), v(1.0, 1.25, 0.55)],
        [v(0.0, -5.0, -1.85), v(0.8, 0.7, 0.5)],
        [v(0.0, -5.25, -2.2), v(0.7, 0.5, 0.45)],
    ] {
        body.push(add(Ellipsoid(jt(q), rad * s, rj), 0.35 * s)); // hinged lower jaw and chin
    }
    body.push(add(Ellipsoid(jt(v(0.0, -3.7, -1.38)), v(0.62, 1.5, 0.25) * s, rj), 0.1 * s)); // tongue
    for sx in [-1.0, 1.0] {
        // small rounded ears pinned back
        let (b0, tip) = (pp(v(sx * 2.05, 0.7, 0.7)), pp(v(sx * 2.55, 1.9, 1.7)));
        let op = rrr * v(sx * 0.6, -1.0, 0.1).unit();
        body.push(add(FlatCone::new(b0, tip, 0.85 * s, 0.45 * s, cfg.pick(0.85, 1.1), op.cross(tip - b0)), 0.25 * s));
        // the ear's cup
        body.push(sub(
            FlatCone::new(
                b0 + (tip - b0) * 0.2 + op * 0.62,
                b0 + (tip - b0) * 0.8 + op * 0.58,
                0.45 * s,
                0.2 * s,
                0.45 * s,
                op.cross(tip - b0),
            ),
            0.2 * s,
        ));
    }
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        // upper gums
        det.extend(bones::bezier_tube(
            pp(v(sx * 1.15, -2.7, -1.3 + lift)),
            pp(v(sx * 1.05, -4.2, -1.4 + lift)),
            pp(v(sx * 0.7, -5.8, -1.3 + lift * 0.5)),
            0.28 * s,
            0.24 * s,
            7,
            0.08 * s,
        ));
        // lower gums
        det.extend(bones::bezier_tube(
            jt(v(sx * 0.95, -2.7, -1.45)),
            jt(v(sx * 0.85, -4.0, -1.5)),
            jt(v(sx * 0.55, -5.2, -1.45)),
            0.26 * s,
            0.22 * s,
            7,
            0.08 * s,
        ));
        let ln = 1.5 + 1.2 * (jaw_open / 40.0).min(1.0);
        // sabre canines
        det.push(add(
            Cone(
                pp(v(sx * 1.02, -4.55, -1.35 + lift)),
                pp(v(sx * 1.12, -4.8, -1.35 - ln)),
                cfg.r_feature(0.42 * s),
                cfg.tip(0.1),
            ),
            0.06 * s,
        ));
        // lower canines
        det.push(add(
            Cone(jt(v(sx * 0.72, -4.55, -1.5)), jt(v(sx * 0.75, -4.7, -0.45)), cfg.r_feature(0.34 * s), cfg.tip(0.1)),
            0.05 * s,
        ));
        for k in 0..3 {
            // premolars, upper and lower
            let yk = -2.9 - 0.45 * k as f64;
            det.push(add(
                Cone(
                    pp(v(sx * 1.08, yk, -1.35 + lift)),
                    pp(v(sx * 1.06, yk - 0.05, -1.85 + lift)),
                    cfg.r_feature(0.27 * s),
                    cfg.tip(0.12),
                ),
                0.04 * s,
            ));
            det.push(add(
                Cone(jt(v(sx * 0.9, yk, -1.5)), jt(v(sx * 0.9, yk - 0.05, -1.08)), cfg.r_feature(0.25 * s), cfg.tip(0.12)),
                0.04 * s,
            ));
        }
    }
    for k in 0..4 {
        // incisors
        let x = -0.45 + 0.3 * k as f64;
        det.push(add(
            Cone(
                pp(v(x, -5.85 + 0.05 * (k as f64 - 1.5).abs(), -1.25 + lift * 0.5)),
                pp(v(x, -5.9, -1.7 + lift * 0.5)),
                cfg.r_feature(0.2 * s),
                cfg.r_feature(0.16 * s),
            ),
            0.04 * s,
        ));
        det.push(add(
            Cone(jt(v(x * 0.85, -5.15, -1.55)), jt(v(x * 0.85, -5.2, -1.15)), cfg.r_feature(0.19 * s), cfg.r_feature(0.15 * s)),
            0.04 * s,
        ));
    }
    let mut eyes = Vec::new();
    for sx in [-1.0, 1.0] {
        // deep-set eyes under the brow
        det.push(sub(Sphere(pp(v(sx * 0.98, -1.85, 0.32)), 0.62 * s), 0.15 * s));
        det.push(add(Sphere(pp(v(sx * 0.98, -1.8, 0.3)), 0.5 * s), 0.05 * s));
        // heavy lid
        det.push(add(
            Ellipsoid(pp(v(sx * 0.98, -1.95, 0.66)), v(0.62, 0.32, 0.26) * s, rrr * rot(-15.0, 0.0, -sx * 12.0)),
            0.1 * s,
        ));
        if !cfg.fdm {
            det.push(sub(Sphere(pp(v(sx * 0.98, -2.28, 0.28)), 0.15), 0.02)); // pupil
        }
        eyes.push(pp(v(sx * 0.98, -1.72, 0.3)));
        det.push(sub(Sphere(pp(v(sx * 0.45, -6.7, -0.05)), 0.24 * s), 0.05 * s)); // flared nostrils
        det.push(add(Ellipsoid(pp(v(sx * 0.7, -6.45, 0.0)), v(0.36, 0.28, 0.34) * s, rrr), 0.08 * s));
    }
    det.push(sub(Cone(pp(v(0.0, -6.72, -0.45)), pp(v(0.0, -6.45, -0.95)), 0.08 * s, 0.08 * s), 0.05 * s)); // philtrum
    // mane: strand clumps over the back of the head and down the neck, cheek tufts, beard
    for row in 0..2 {
        let nrow = if row == 0 { 9 } else { 8 };
        for j in 0..nrow {
            let a = (-100.0 + 200.0 * (j as f64 + 0.5 * row as f64) / (nrow as f64 - 1.0 + 0.5 * row as f64)).to_radians();
            let q0 = pp(v(2.0 * a.sin(), 0.5 + 1.9 * a.cos(), 1.4 - 1.1 * row as f64));
            let back = rrr * v(a.sin() * 0.55, 1.5 + 0.3 * a.cos(), -0.7);
            let jit = rng.normal3(0.0, 1.0) * 0.15;
            let q1 = q0 + back * s + v(0.0, 0.0, -0.9) + jit;
            let q2 = q1 + rrr * v(a.sin() * 0.35, 0.8, -0.8) * s + v(0.0, 0.0, -1.8) + jit;
            // a ruff lying down over the nape
            det.extend(bones::bezier_tube(q0, q1, q2, cfg.r_feature(0.55 * s), cfg.r_feature(0.36), 8, 0.03));
        }
    }
    for sx in [-1.0, 1.0] {
        for j in 0..5 {
            let q0 = pp(v(sx * 1.9, -0.9 + 0.35 * j as f64, -0.6 - 0.25 * j as f64));
            let q2 = q0
                + rrr * v(sx * (1.5 - 0.1 * j as f64), 0.9 + 0.2 * j as f64, -0.5 - 0.2 * j as f64) * s
                + rng.normal3(0.0, 1.0) * 0.15;
            det.extend(bones::bezier_tube(
                q0,
                (q0 + q2) / 2.0 + rrr * v(sx * 0.3, 0.0, 0.25) * s,
                q2,
                cfg.r_feature(0.42 * s),
                cfg.r_feature(0.34),
                6,
                0.03,
            ));
        }
    }
    for j in 0..4 {
        let x = -0.45 + 0.3 * j as f64;
        let q0 = jt(v(x, -4.7, -2.2));
        let q2 = q0 + rj * v(x * 0.4, 1.0, -1.4) * s + rng.normal3(0.0, 1.0) * 0.12;
        det.extend(bones::bezier_tube(
            q0,
            (q0 + q2) / 2.0 + rj * v(0.0, -0.2, -0.1) * s,
            q2,
            cfg.r_feature(0.38 * s),
            cfg.r_feature(0.34),
            6,
            0.03,
        ));
    }
    let info = Info { c: cc, r: rrr, s, neck: pp(v(0.0, 1.7, -1.4)), top: pp(v(0.0, 0.4, 2.4)) };
    (body, det, info)
}

/// Ring folds of uneven spacing and depth cut round a tube.
fn ring_folds(f: &mut Field, pts: &[V3], rads: &[f64], rng: &mut Rng, start: usize, end: usize) {
    let mut i = start;
    while i < end {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        f.sub(Ring(pts[i], tg.unit(), rads[i] + 0.05, rng.uniform(0.11, 0.18)), 0.06);
        i += rng.integers(2, 5) as usize;
    }
}

/// A double row of cupped suckers (resin) or domed studs (FDM) along the side of a tentacle facing under(i).
fn suckers(cfg: &Cfg, f: &mut Field, pts: &[V3], rads: &[f64], under: impl Fn(usize, V3) -> V3, start: usize, step: usize) {
    for i in (start..pts.len() - 3).step_by(step) {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let u = under(i, pts[i]);
        let dn = u - tg * tg.dot(u);
        if dn.len() < 0.001 {
            continue;
        }
        let dn = dn.unit();
        let sd = tg.cross(dn);
        for e in [-1.0, 1.0] {
            let Some(q) = f.surface_point(pts[i] + sd * e * rads[i] * 0.4, dn, rads[i] + 1.0) else { continue };
            if cfg.fdm {
                f.add(Sphere(q - dn * 0.1, cfg.r_feature(0.55)), 0.05);
            } else {
                let rs = (rads[i] * 0.3).max(0.42);
                f.add(Sphere(q - dn * rs * 0.45, rs), 0.06); // a domed sucker
                f.sub(Sphere(q + dn * rs * 0.42, rs * 0.42), 0.03); // with its cup
            }
        }
    }
}

/// Overlapping scale rows round the limb segment a-b (radii ra, rb), each scale an ellipsoid on the surface.
fn scales(f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, rows: usize, around: usize, size: f64) {
    let ax = (b - a).unit();
    let (u, vv, _) = frame(ax, UP);
    for i in 0..rows {
        let t = (i as f64 + 0.5) / rows as f64;
        let c = a + (b - a) * t;
        let r = ra + (rb - ra) * t;
        for j in 0..around {
            let ang = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / around as f64;
            let d = u * ang.cos() + vv * ang.sin();
            let Some(q) = f.surface_point(c, d, r + 3.0) else { continue };
            let tn = d.cross(ax);
            f.add(Ellipsoid(q - d * 0.1 - ax * 0.15, v(size * 0.9, size * 1.15, size * 0.32), M3([tn, ax, d])), 0.06);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6660;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    // coarser for FDM, which grows the surface, to keep under the Large triangle limit
    let h = cfg.vox(cfg.pick(0.165, 0.17));
    let zz = |z: f64| hh + z;
    let vv = |x: f64, y: f64, z: f64| v(x, y, zz(z));
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    // trunk: pelvis, belly, barrel chest leaning forward, back hump, shoulders
    ops.push(add(Ellipsoid(vv(0.0, 4.5, 16.0), v(6.5, 5.0, 4.5), M3::ID), 0.0));
    ops.push(add(Ellipsoid(vv(0.0, 2.6, 21.0), v(7.0, 5.5, 5.5), M3::ID), 2.0));
    ops.push(add(Ellipsoid(vv(0.0, 1.0, 27.0), v(9.0, 6.0, 5.6), rot(-12.0, 0.0, 0.0)), 2.0));
    ops.push(add(Ellipsoid(vv(0.0, 4.6, 29.5), v(7.5, 4.5, 4.6), M3::ID), 1.6));
    for sx in [-1.0, 1.0] {
        // trapezius into the neck roots pectorals, flat slabs lats / serratus mass
        ops.push(add(Sphere(vv(sx * 9.5, 1.5, 29.5), 4.0), 1.6));
        ops.push(add(Ellipsoid(vv(sx * 4.6, 2.6, 32.0), v(3.6, 3.2, 2.4), rot(0.0, sx * 20.0, 0.0)), 1.4));
        ops.push(add(Ellipsoid(vv(sx * 4.3, -3.9, 28.2), v(4.4, 1.5, 2.5), rot(-20.0, sx * 12.0, sx * 14.0)), 1.0));
        ops.push(add(Ellipsoid(vv(sx * 7.0, -0.8, 23.5), v(1.6, 3.0, 3.6), rot(0.0, 0.0, sx * 25.0)), 1.0));
    }
    // legs: short and heavy, bowed out at the knees, sprawling
    let mut legs = Pair([[V3::default(); 3]; 2]);
    for sx in [-1.0, 1.0] {
        let (hip, knee, ank) = (vv(sx * 5.5, 4.5, 15.5), vv(sx * 11.0, -1.5, 10.5), vv(sx * 8.2, 2.2, 3.8));
        legs[sx] = [hip, knee, ank];
        // thigh muscle calf heel
        ops.push(add(Cone(hip, knee, 3.7, 2.8), 1.5));
        ops.push(add(Sphere(knee, 2.7), 0.6));
        ops.push(add(Cone(knee, ank, 2.5, 1.7), 0.6));
        ops.push(add(
            Ellipsoid(hip + (knee - hip) * 0.45 + v(sx * 0.6, 0.6, 0.6), v(3.4, 3.0, 4.0), place::frame((knee - hip).unit(), UP)),
            1.0,
        ));
        ops.push(add(
            Ellipsoid(knee + (ank - knee) * 0.35 + v(0.0, 1.0, 0.0), v(2.3, 2.3, 2.8), place::frame((ank - knee).unit(), UP)),
            0.6,
        ));
        ops.push(add(Ellipsoid(ank + v(0.0, 1.6, -1.6), v(1.6, 1.7, 1.5), M3::ID), 0.6));
    }
    // arms: muscled to the elbow
    let arms = Pair([[vv(-10.5, 1.5, 30.0), vv(-15.5, -1.0, 23.0)], [vv(10.5, 1.5, 30.0), vv(15.5, -1.0, 22.0)]]);
    for sx in [-1.0, 1.0] {
        let [sh, el] = arms[sx];
        let ax = (el - sh).unit();
        let mm = place::frame(ax, UP);
        // deltoid biceps triceps
        ops.push(add(Cone(sh, el, 3.0, 2.3), 1.0));
        ops.push(add(Ellipsoid(sh + ax * 1.2 + v(sx * 0.8, 0.0, 0.6), v(3.2, 3.0, 3.4), mm), 1.0));
        ops.push(add(Ellipsoid(sh + (el - sh) * 0.55 + v(0.0, -1.1, 0.0), v(2.2, 2.0, 3.0), mm), 0.6));
        ops.push(add(Ellipsoid(sh + (el - sh) * 0.5 + v(sx * 0.3, 1.2, 0.2), v(2.1, 2.0, 3.0), mm), 0.6));
        ops.push(add(Sphere(el, 2.35), 0.5));
    }
    // tentacles from the elbows
    let mut t_r =
        curve(&[arms[-1.0][1], vv(-21.0, 0.0, 26.0), vv(-20.5, -5.0, 33.0), vv(-17.0, -13.0, 36.0), vv(-14.0, -17.0, 34.0)], 30);
    t_r.extend(
        &curve(&[vv(-14.0, -17.0, 34.0), vv(-11.0, -17.5, 32.0), vv(-10.5, -15.0, 30.0), vv(-12.5, -14.5, 29.0)], 12)[1..],
    );
    let r_r = (0..t_r.len()).map(|i| 2.2 - 1.65 * (i as f64 / (t_r.len() as f64 - 1.0)).powf(0.85)).collect::<Vec<_>>();
    let cc = vec![13.5, -11.5]; // the column the left tentacle coils round
    let mut hel = Vec::new();
    for i in 0..46 {
        let u = i as f64 / 45.0;
        let th = (29.0 - 540.0 * u).to_radians();
        hel.push(v(cc[0] + 3.55 * th.cos(), cc[1] + 3.55 * th.sin(), zz(14.0 - 12.0 * u)));
    }
    let mut t_l = curve(&[arms[1.0][1], vv(19.0, -3.0, 20.5), vv(15.6, -8.0, 15.0), hel[0]], 18);
    t_l.extend(&hel[1..]);
    t_l.extend(
        &curve(
            &[hel[hel.len() - 1], hel[hel.len() - 1] + (hel[hel.len() - 1] - hel[hel.len() - 2]) * 3.0, vv(8.5, -14.5, 0.8)],
            6,
        )[1..],
    );
    let r_l = (0..t_l.len()).map(|i| 2.2 - 1.5 * (i as f64 / (t_l.len() as f64 - 1.0)).powf(0.8)).collect::<Vec<_>>();
    let r_l = r_l.iter().copied().map(|r| r.max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    let r_r = r_r.iter().copied().map(|r| r.max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    ops.extend(tube(&t_r, &r_r, 0.12, 0.6));
    ops.extend(tube(&t_l, &r_l, 0.12, 0.6));
    // the forked tail, along the ground behind
    let tail = curve(&[vv(0.0, 7.5, 14.0), vv(0.0, 12.5, 9.0), vv(2.0, 15.5, 2.5), vv(7.0, 17.0, 1.8)], 20);
    let r_t = (0..20).map(|i| 3.0 - 1.4 * i as f64 / 19.0).collect::<Vec<_>>();
    let fork1 = curve(&[tail[tail.len() - 1], vv(12.0, 17.0, 1.6), vv(15.5, 12.0, 2.0), vv(16.0, 8.0, 4.5)], 16);
    let fork2 = curve(&[tail[tail.len() - 1], vv(9.0, 19.8, 1.3), vv(6.0, 21.0, 1.0), vv(2.5, 20.8, 0.45)], 16);
    let r_f = (0..16).map(|i| (1.6 - 0.95 * i as f64 / 15.0).max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    ops.push(add(Ellipsoid(vv(0.0, 8.0, 14.5), v(4.0, 3.6, 3.6), M3::ID), 1.0)); // tail root
    ops.extend(tube(&tail, &r_t, 0.3, 1.0));
    ops.extend(tube(&fork1, &r_f, 0.12, 0.4));
    ops.extend(tube(&fork2, &r_f, 0.12, 0.4));
    // two serpentine necks and the heads
    let ra = head_frame(v(-0.55, -0.8, 0.32), v(0.0, 0.0, 1.0), -8.0);
    let rb = head_frame(v(0.2, -1.0, -0.12), v(0.0, 0.0, 1.0), 14.0);
    let (ca, cb) = (vv(-10.2, -5.0, 45.5), vv(6.8, -4.6, 49.0));
    let (h_a_body, mut h_a_det, info_a) = head(cfg, ca, ra, 1.3, 40.0, 1.0, &mut rng);
    let (h_b_body, h_b_det, info_b) = head(cfg, cb, rb, 1.3, 14.0, 1.6, &mut rng);
    let mut necks = Vec::new();
    for (root, c1, c2, info) in [
        (vv(-3.6, 1.2, 31.5), vv(-7.2, 3.8, 38.0), vv(-6.0, -1.0, 42.0), info_a),
        (vv(3.6, 1.2, 31.5), vv(6.6, 4.2, 40.0), vv(9.2, -0.5, 45.0), info_b),
    ] {
        let pts = curve(&[root, c1, c2, info.neck], 22);
        let rads = (0..22).map(|i| 2.9 - 0.6 * i as f64 / 21.0).collect::<Vec<_>>();

        ops.extend(tube(&pts, &rads, 0.25, 1.4));
        necks.push((pts, rads));
    }
    ops.extend(h_a_body);
    ops.extend(h_b_body);
    ops.push(add(Sphere(info_a.neck, 2.4), 0.8));
    ops.push(add(Sphere(info_b.neck, 2.4), 0.8));
    // feet: four splayed toes with hooked claws, webbing, a back spur
    let mut feet = Vec::new();
    for sx in [-1.0, 1.0] {
        let ank = legs[sx][2];
        let tf = v(sx * 0.3, -1.0, 0.0).unit();
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let ball = v(ank[0], ank[1], zz(0.9)) + tf * 2.8;
        ops.push(add(Cone(ank, ball, 1.6, 1.2), 0.6));
        ops.push(add(Ellipsoid(ball, v(1.9, 1.4, 0.9), M3([sd, tf, v(0.0, 0.0, 1.0)])), 0.5));
        let mut tips = Vec::new();
        for (_, [a, ln]) in [[-40.0_f64, 3.0_f64], [-13.0, 3.6], [13.0, 3.6], [40.0, 3.0]].into_iter().enumerate() {
            let d = (tf * a.to_radians().cos() + sd * a.to_radians().sin() * sx).unit();
            let k1 = ball + d * ln * 0.5 + v(0.0, 0.0, 0.05);
            let t = ball + d * ln + v(0.0, 0.0, -0.35);
            ops.push(add(Cone(ball, k1, 0.78, 0.66), 0.2));
            ops.push(add(Sphere(k1, 0.72), 0.1));
            ops.push(add(Cone(k1, t, 0.66, 0.55), 0.1));
            feet.push([t, d]);
            tips.push(t);
        }
        for j in 0..3 {
            // scalloped webbing between the toes
            let mid = (tips[j] + tips[j + 1]) / 2.0;
            let q = ball + (mid - ball) * 0.62;
            let dd = (mid - ball).unit();
            ops.push(add(
                Ellipsoid(
                    q + v(0.0, 0.0, -0.05),
                    v(1.05, (mid - ball).len() * 0.55, cfg.pick(0.32, 0.55)),
                    M3([dd.cross(v(0.0, 0.0, 1.0)), dd, v(0.0, 0.0, 1.0)]),
                ),
                0.25,
            ));
        }
        let sp = ank + v(0.0, 1.9, -1.5);
        ops.push(add(Cone(sp, sp + v(sx * 0.4, 1.4, -1.0), 0.6, cfg.tip(0.2)), 0.2)); // back spur
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(60.0)), h);
    f.apply_ops(&ops);
    // a lumpy hide

    let (n1, n2) = (Noise3::new(2.0, seed + 1), Noise3::new(0.6, seed + 2));
    f.ripple(0.6, |p| -0.12 * n1.at(p).max(0.0) + 0.035 * n2.at(p));
    h_a_det.extend(h_b_det);
    f.apply_ops(&h_a_det);
    // the muzzle ridges: grooves cut along each side of each muzzle
    for info in [info_a, info_b] {
        let (pp, rh) = (|q: V3| info.c + info.r * q * info.s, info.r);
        for sx in [-1.0, 1.0] {
            for zj in [0.6, 0.1, -0.4] {
                let mut qs = Vec::new();
                for y in linspace(-2.5, -5.5, 6) {
                    if let Some(q) = f.surface_point(pp(v(0.0, y, -0.3)), rh * (v(sx, 0.0, zj).unit()), 3.5) {
                        qs.push(q);
                    }
                }
                for (q0, q1) in qs.windows(2).map(|w| (w[0], w[1])) {
                    f.sub(Cone(q0, q1, cfg.r_feature(0.17), cfg.r_feature(0.17)), 0.06);
                }
            }
        }
    }
    // claws on the toes
    for [t, d] in feet.iter().copied() {
        f.add(Cone(t - d * 0.2, t + d * 1.1 + v(0.0, 0.0, -0.6), 0.5, cfg.tip(0.15)), 0.05);
    }
    // elbow collars with hooked spurs where the arms become tentacles
    for sx in [-1.0, 1.0] {
        let [_, el] = arms[sx];
        let tp = if sx < 0.0 { &t_r } else { &t_l };
        let tg = (tp[2] - tp[0]).unit();
        f.add(Ring(el + tg * 0.9, tg.unit(), 2.0, 0.55), 0.3);
        let (u, vvv, _) = frame(tg, UP);
        for j in 0..6 {
            let a = 2.0 * PI * j as f64 / 6.0 + 0.3;
            let d = u * a.cos() + vvv * a.sin();
            let q = el + tg * 0.9 + d * 2.1;
            f.add(Cone(q, q + d * 0.9 - tg * 1.0, cfg.r_feature(0.45), cfg.tip(0.15)), 0.08);
        }
    }
    // tentacle ring folds and suckers: the raised one's underside down and in, the coiled one's toward the column
    ring_folds(&mut f, &t_r, &r_r, &mut rng, 5, t_r.len() - 2);
    ring_folds(&mut f, &t_l, &r_l, &mut rng, 5, t_l.len() - 2);
    suckers(cfg, &mut f, &t_r, &r_r, |_, _| v(0.3, 0.2, -1.0), 6, 2);
    suckers(cfg, &mut f, &t_l, &r_l, |i, p| if i >= 18 { v(cc[0], cc[1], p[2]) - p } else { v(0.0, 0.0, -1.0) }, 6, 2);
    // necks: ring folds, dorsal spines, twisted torcs
    for (pts, rads) in &necks {
        ring_folds(&mut f, &pts, &rads, &mut rng, 6, 17);
        for i in (3..19).step_by(2) {
            let tg = (pts[i + 1] - pts[i - 1]).unit();
            let dors = v(0.0, 1.0, 0.45) - tg * tg.dot(v(0.0, 1.0, 0.45));
            let dors = dors.unit();
            if let Some(q) = f.surface_point(pts[i], dors, rads[i] + 2.0) {
                f.add(
                    Cone(
                        q - dors * 0.3,
                        q + (dors - tg * 0.4).unit() * (1.5 - 0.04 * i as f64),
                        cfg.r_feature(0.6),
                        cfg.r_feature(0.3),
                    ),
                    0.12,
                );
            }
        }
        let i = 6;
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let rt = rads[i] + 0.25;
        f.add(Ring(pts[i], tg.unit(), rt, 0.5), 0.1);
        let (u, vvv, _) = frame(tg, UP);
        for j in 0..18 {
            // the twist of the torc
            let a = 2.0 * PI * j as f64 / 18.0;
            let d = u * a.cos() + vvv * a.sin();
            f.add(Sphere(pts[i] + d * rt + tg * (if j % 2 == 1 { 0.28 } else { -0.28 }), cfg.r_feature(0.33)), 0.05);
        }
        let fw = v(0.0, -1.0, 0.0) - tg * tg.dot(v(0.0, -1.0, 0.0));
        let fw = fw.unit();
        let sdn = tg.cross(fw);
        for e in [-1.0, 1.0] {
            // knobbed terminals at the front
            f.add(Sphere(pts[i] + (fw * 0.3_f64.cos() + sdn * e * 0.3_f64.sin()) * (rt + 0.2), 0.75), 0.08);
        }
    }
    // dorsal ridge of spines from the pelvis to the neck roots, flanked by bony plates
    for j in 0..10 {
        let z = 15.5 + 1.6 * j as f64;
        let o = vv(0.0, 3.0, z);
        let dn = v(0.0, 1.0, 0.25 - 0.03 * j as f64).unit();
        let Some(q) = f.surface_point(o, dn, 12.0) else { continue };
        let ln = 2.4 + 1.8 * (PI * j as f64 / 9.0).sin() + rng.uniform(-0.3, 0.3);
        let sp = (dn + v(0.0, 0.2, 0.9)).unit();
        f.add(Cone(q - dn * 0.5, q + sp * ln * 0.55, cfg.r_feature(1.05), cfg.r_feature(0.6)), 0.2);
        // hooked back at the tip
        f.add(Cone(q + sp * ln * 0.5, q + sp * ln + v(0.0, 0.5, 0.0), cfg.r_feature(0.66), cfg.r_feature(0.32)), 0.08);
        for sx in [-1.0, 1.0] {
            let o2 = vv(sx * 1.9, 3.0, z + 0.8);
            let d2 = v(sx * 0.45, 1.0, 0.2).unit();
            if let Some(q2) = f.surface_point(o2, d2, 12.0) {
                f.add(Band::new(q2 - d2 * 0.15, d2, 1.15, 0.8, 0.42, Some(v(0.0, 0.0, 1.0))), 0.3);
                // a thorn on each plate
                f.add(
                    Cone(q2 - d2 * 0.1, q2 + (d2 + v(0.0, 0.0, 0.8)).unit() * 1.0, cfg.r_feature(0.55), cfg.r_feature(0.3)),
                    0.12,
                );
            }
        }
    }
    // shoulder spurs
    for sx in [-1.0, 1.0] {
        let [sh, _] = arms[sx];
        for (j, d) in [v(sx * 0.4, 0.2, 1.0), v(sx * 0.9, 0.5, 0.7), v(sx * 0.5, 0.9, 0.6)].into_iter().enumerate() {
            let d = d.unit();
            if let Some(q) = f.surface_point(sh, d, 10.0) {
                f.add(
                    Cone(
                        q - d * 0.5,
                        q + (d + v(sx * 0.2, 0.3, 0.3)).unit() * (2.6 - 0.4 * j as f64),
                        cfg.r_feature(0.8),
                        cfg.r_feature(0.3),
                    ),
                    0.15,
                );
            }
        }
    }
    // chest: sternum groove, rib ridges on the flanks; belly scutes
    if let Some(sq) = f.surface_point(vv(0.0, 1.0, 27.0), v(0.0, -1.0, 0.05), 12.0) {
        // a shallow furrow between the pectorals
        f.sub(Ellipsoid(sq + v(0.0, 0.15, 0.4), v(0.55, 0.35, 2.4), rot(-20.0, 0.0, 0.0)), 0.35);
    }
    for sx in [-1.0, 1.0] {
        for j in 0..4 {
            let z = 27.5 - 1.5 * j as f64;
            let mut qs = Vec::new();
            for phi in linspace(25.0, 85.0, 7) {
                let p = phi.to_radians();
                if let Some(q) = f.surface_point(vv(0.0, 1.5, z), v(sx * p.sin(), -p.cos() * 0.5, -0.12).unit(), 14.0) {
                    qs.push(q);
                }
            }
            for (q0, q1) in qs.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(q0, q1, cfg.r_feature(0.38), cfg.r_feature(0.38)), 0.2);
            }
        }
    }
    for j in 0..7 {
        let z = 16.6 + 1.25 * j as f64;
        let dn = v(0.0, -1.0, 0.12).unit();
        if let Some(q) = f.surface_point(vv(0.0, 3.0, z), dn, 12.0) {
            let wdt = 3.2 - 0.12 * (j as f64 - 3.0).abs();
            f.add(Band::new(q - dn * 0.1, dn, wdt, 0.7, 0.38, Some(v(1.0, 0.0, 0.0))), 0.2);
        }
    }
    // girdle: a rolled belt with studs and a demon-face boss; a ragged loincloth
    let mut ring = Vec::new();
    let cz = 16.8;
    for j in 0..36 {
        let a = 2.0 * PI * j as f64 / 36.0;
        let d = v(a.sin(), -a.cos(), 0.0);
        if let Some(q) = f.surface_point(vv(0.0, 3.8, cz + 0.6 * a.cos()), d, 12.0) {
            ring.push(q + d * 0.02);
        }
    }
    for (q0, q1) in ring.iter().copied().zip([&ring[1..], &ring[..1]].concat().iter().copied()) {
        if (q1 - q0).len() < 2.5 {
            f.add(Cone(q0, q1, 0.8, 0.8), 0.3);
        }
    }
    for q in ring.iter().copied().step_by(3) {
        let dd = v(q[0], q[1] - 3.8, 0.0).unit();
        f.add(Sphere(q + dd * 0.4, cfg.r_feature(0.42)), 0.06);
    }
    if let Some(bq) = f.surface_point(vv(0.0, 3.0, cz + 0.6), v(0.0, -1.0, 0.0), 12.0) {
        // the boss: a little demon face with horns
        f.add(Sphere(bq + v(0.0, 0.4, 0.0), 1.45), 0.1);
        for sx in [-1.0, 1.0] {
            f.sub(Sphere(bq + v(sx * 0.5, -0.95, 0.35), 0.3), 0.04);
            f.add(Cone(bq + v(sx * 0.8, -0.6, 0.9), bq + v(sx * 1.6, -0.7, 2.0), cfg.r_feature(0.4), cfg.r_feature(0.3)), 0.05);
        }
        f.sub(Ellipsoid(bq + v(0.0, -1.0, -0.5), v(0.6, 0.3, 0.18), M3::ID), 0.04);
    }
    if let Some(lc) = f.surface_point(vv(0.0, 3.0, cz - 0.8), v(0.0, -1.0, 0.0), 12.0) {
        let th = cfg.pick(0.95, 1.1);
        let (top, bot) = (lc + v(0.0, -0.5, 0.2), lc + v(0.0, -1.0, -5.4));
        let ax = (bot - top).unit();
        let side = v(1.0, 0.0, 0.0);
        let nrm = side.cross(ax).unit();
        f.add(FlatCone::new(top, bot, 1.7, 2.3, th, side).rounded(0.15), 0.25); // the hide flap, flaring toward the hem
        for [x, z0] in [[-1.1, 0.0], [0.05, 0.5], [1.15, 0.1]] {
            // hanging folds
            f.add(
                Cone(
                    top + side * x * 0.7 + nrm * th * 0.2,
                    bot + side * x * 1.15 + nrm * th * 0.25 + ax * (-0.4 - z0),
                    cfg.r_feature(0.42),
                    cfg.r_feature(0.36),
                ),
                0.25,
            );
        }
        for [x, ln] in [[-1.6, 1.6], [-0.5, 2.4], [0.6, 1.3], [1.6, 2.0]] {
            // a ragged, torn hem: tongues of hide of uneven length
            let q0 = bot + side * x * 0.8;
            f.add(FlatCone::new(q0, q0 + ax * ln + side * x * 0.15, 0.75, cfg.r_feature(0.45), th, side).rounded(0.15), 0.15);
        }
        for [x, z] in [[-0.8, 2.2], [0.9, 4.4]] {
            // stitched patches
            let q = top + ax * z + side * x - nrm * th * 0.5;
            for j in 0..4 {
                f.add(Sphere(q + side * (j as f64 - 1.5) * 0.45, cfg.r_feature(0.3)), 0.03);
            }
        }
    }
    // scales on the legs and over the top of the tail and its forks
    for sx in [-1.0, 1.0] {
        let [hip, knee, ank] = legs[sx];
        scales(&mut f, hip + (knee - hip) * 0.1, knee, 3.7, 2.8, 7, 11, 0.75);
        scales(&mut f, knee, ank + (knee - ank) * 0.12, 2.5, 1.7, 7, 10, 0.62);
    }
    for (pts, rads) in [(&tail, &r_t), (&fork1, &r_f), (&fork2, &r_f)] {
        for i in (2..pts.len() - 2).step_by(1) {
            let tg = (pts[i + 1] - pts[i - 1]).unit();
            let sd = tg.cross(v(0.0, 0.0, 1.0));
            if sd.len() < 0.001 {
                continue;
            }
            let sd = sd.unit();
            let dors = sd.cross(tg).unit();
            for kk in -2..3 {
                let a = (32.0 * kk as f64 + (if i % 2 == 1 { 16.0 } else { 0.0 })).to_radians();
                let nn = dors * a.cos() + sd * a.sin();
                if let Some(q) = f.surface_point(pts[i], nn, rads[i] + 2.0) {
                    let sz = (rads[i] * 0.32).max(0.45);
                    f.add(Ellipsoid(q - nn * 0.1 - tg * 0.2, v(sz * 0.9, sz * 1.1, 0.28), M3([nn.cross(tg), tg, nn])), 0.06);
                }
            }
        }
        for i in (3..pts.len() - 3).step_by(3) {
            // dorsal spines down the tail
            let tg = (pts[i + 1] - pts[i - 1]).unit();
            let sd = tg.cross(v(0.0, 0.0, 1.0));
            let dors = if sd.len() > 0.001 { sd.cross(tg).unit() } else { v(0.0, 0.0, 1.0) };
            if let Some(q) = f.surface_point(pts[i], dors, rads[i] + 2.0) {
                f.add(
                    Cone(
                        q - dors * 0.3,
                        q + (dors + tg * 0.6).unit() * (rads[i] * 0.8).max(0.9),
                        cfg.r_feature(0.7),
                        cfg.tip(0.2),
                    ),
                    0.12,
                );
            }
        }
    }
    // barbed spades on the tail forks
    for pts in [&fork1, &fork2] {
        let (e, d) = (pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 3]).unit());
        let flat = v(0.0, 0.0, 1.0) - d * d[2];
        let flat = flat.unit();
        let wd = d.cross(flat).unit();
        let t = cfg.pick(0.85, 1.1);
        f.add(FlatCone::new(e - d * 0.3, e + d * 2.6, 1.7, cfg.r_feature(0.35), t, wd), 0.2);
        for sg in [-1.0, 1.0] {
            // barbs swept back
            let q = e + wd * sg * 1.3 + d * 0.1;
            f.add(FlatCone::new(q, q - d * 1.4 + wd * sg * 0.7, 0.6, cfg.r_feature(0.32), t, d), 0.15);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let head_top =
        [info_a, info_b].iter().filter_map(|i| f.surface_point(i.top - UP * 1.5, UP, 8.0)).map(|q| q[2] - hh).fold(0.0, f64::max);
    let m_fig = f.to_solid()?;
    // Abyssal temple ruins: a broken fluted column, a fallen drum, rubble, skulls, bones, crystal shards
    let col = v(cc[0], cc[1], zz(0.0));
    // plinth
    let mut gops = vec![
        add(Cone(col + v(0.0, 0.0, -0.6), col + v(0.0, 0.0, 1.0), 4.0, 4.0), 0.0),
        add(Cone(col + v(0.0, 0.0, 1.0), col + v(0.0, 0.0, 1.6), 3.6, 3.4), 0.15),
        add(Cone(col + v(0.0, 0.0, 1.4), col + v(0.0, 0.0, 13.0), 3.05, 2.9), 0.2),
    ];
    for j in 0..10 {
        // flutes
        let a = 2.0 * PI * j as f64 / 10.0;
        let d = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(Cone(col + d * 3.2 + v(0.0, 0.0, 3.0), col + d * 3.05 + v(0.0, 0.0, 13.5), 0.45, 0.45), 0.15));
    }
    // the snapped top
    gops.push(sub(Cuboid(col + v(0.0, 0.0, 15.2), v(5.0, 5.0, 2.0), 0.0, rot(14.0, -10.0, 30.0)), 0.3));
    gops.push(sub(Sphere(col + v(2.3, -2.0, 12.9), 1.3), 0.3));
    gops.push(sub(Sphere(col + v(-3.0, 0.8, 12.2), 1.1), 0.3));
    gops.push(sub(Sphere(col + v(0.5, 3.1, 13.4), 1.2), 0.3));
    let (dc, dd) = (vv(-14.5, 9.5, 1.6), v(1.0, 0.45, 0.0).unit());
    gops.push(add(Cone(dc - dd * 3.0, dc + dd * 3.0, 2.5, 2.5), 0.0)); // a fallen drum, half sunk
    let (u, vvv, _) = frame(dd, UP);
    for j in 0..10 {
        let a = 2.0 * PI * j as f64 / 10.0;
        let dv = u * a.cos() + vvv * a.sin();
        if dv[2] < 0.2 {
            continue; // no flutes near the ground line, where they would leave slivers
        }
        gops.push(sub(Cone(dc - dd * 2.4 + dv * 2.65, dc + dd * 2.4 + dv * 2.65, 0.4, 0.4), 0.12));
    }
    gops.push(sub(Sphere(dc + dd * 3.2 + v(0.0, 0.0, 1.6), 1.2), 0.2));
    gops.push(sub(Sphere(dc - dd * 3.0 + v(0.5, -1.0, 1.4), 0.9), 0.2));
    for c in [[-19.0, 3.0], [-9.5, -17.0], [9.0, -19.5], [19.0, -4.0], [-5.0, 18.5], [18.0, -11.0], [-17.5, -6.5]] {
        let g = vv(c[0], c[1], 0.3);
        // rubble
        gops.push(add(
            Cuboid(g, V3(std::array::from_fn(|_| rng.uniform(0.7, 1.4))), 0.25, {
                let r = rng.uniforms(-30.0, 30.0, 2);
                rot(r[0], r[1], rng.uniform(0.0, 180.0))
            }),
            0.1,
        ));
    }
    gops.extend(parts::small_skull(cfg, vv(-14.5, -13.0, 1.3), -30.0, -15.0, 0.0, 0.9, false, None));
    gops.extend(parts::small_skull(cfg, vv(3.0, -18.5, 1.1), 20.0, -10.0, 15.0, 0.75, false, None));
    gops.extend(bones::bone(cfg, vv(-7.0, -16.5, 0.6), vv(-2.5, -19.5, 0.6), 0.6, 1.0));
    gops.extend(bones::bone(cfg, vv(-20.0, -2.0, 0.6), vv(-18.0, 2.5, 0.6), 0.55, 0.95));
    gops.extend(bones::bone(cfg, vv(11.0, 19.0, 0.6), vv(14.5, 16.0, 0.6), 0.55, 0.95));
    for (c, n) in [([-19.0, -9.0], 5.0), ([19.5, 1.0], 4.0), ([-3.0, 21.0], 4.0)] {
        // clusters of jagged Abyssal crystal shards
        let g = vv(c[0], c[1], -0.3);
        for j in 0..n as usize {
            let a = 2.0 * PI * j as f64 / n + rng.uniform(-0.3, 0.3);
            let lean = (v(a.cos() * 0.45, a.sin() * 0.45, 1.0) * (if j == 0 { 0.5 } else { 1.0 })
                + v(0.0, 0.0, if j == 0 { 0.5 } else { 0.0 }))
            .unit();
            let ln = if j == 0 { rng.uniform(4.5, 6.5) } else { rng.uniform(2.2, 4.0) };
            let b0 = g + v(a.cos(), a.sin(), 0.0) * (if j == 0 { 0.0 } else { 0.8 });
            gops.push(add(
                Cone(
                    b0,
                    b0 + lean * ln,
                    if j == 0 { rng.uniform(0.95, 1.25) } else { rng.uniform(0.7, 0.9) },
                    cfg.r_feature(0.36),
                ),
                0.1,
            ));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.14), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
