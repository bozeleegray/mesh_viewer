//! Sahuagin, Medium, 25 mm base: a shark-headed sea devil come ashore on a tide-pool rock, hunched
//! forward and snarling, a bone-and-coral trident in its right hand and its webbed left claw raised.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, interp, linspace, rot, v};
use crate::kits::common::{arange, arclen, smoothstep};
use crate::kits::monster::imp;
use crate::kits::monster::kobold::catmull;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::prims::{Inter, Plane};
use crate::kits::snake::ProfileLimb;
use crate::kits::{biped, claws};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Fin membrane stretched between fin rays running from roots[i] (inside the body) to tips[i]. The
/// panels between rays are bowed alternately to either side of the fin plane (normal nrm), so the fin is
/// fluted, with a thin, continuous free edge barely scalloped between the rays. The rays are low ridges
/// tapering into the membrane short of the edge; the first (leading) ray is `lead` times thicker and
/// runs out to the edge.
fn ray_fin(cfg: &Cfg, f: &mut Field, (roots, tips): (Vec<V3>, Vec<V3>), nrm: V3, k: f64) {
    let t = cfg.pick(0.68, 1.05);
    let (sag, scallop) = cfg.choose((0.06, 0.04), (0.024, 0.0));
    let rays = roots.iter().copied().zip(tips.iter().copied()).map(|(a, b)| [a, a + (b - a) * 0.5, b]).collect::<Vec<_>>();
    for i in 0..rays.len() - 1 {
        let ops = membrane(
            polyline(&rays[i]),
            polyline(&rays[i + 1]),
            Panel {
                t: t,
                nu: 6,
                nv: 3,
                scallop: scallop,
                sag: sag,
                hint: nrm * (if i % 2 == 1 { 1.0 } else { -1.0 }),
                k: 0.03,
                ..Panel::default()
            },
        );
        f.apply_each(&ops);
    }
    let nrm = nrm.unit();
    let (lr0, lr1) = (cfg.pick(0.4, 0.62), cfg.pick(0.36, 0.53));
    let [a, m, b] = rays[0];
    f.add(Tube::new(&[a, m, b], &[lr0, (lr0 + lr1) / 2.0, lr1], false), k * 1.2); // rounded leading edge
    for &[a, _, b] in &rays[1..] {
        let e = a + (b - a) * 0.9;
        if cfg.fdm {
            f.add(Cone(a, a + (b - a) * 0.5, 0.6, 0.53), k);
            continue;
        }
        for sg in [-1.0, 1.0] {
            // a fine ray ridge on each face, fading out short of the edge
            f.add(Cone(a + nrm * sg * t * 0.4, e + nrm * sg * t * 0.36, 0.17, 0.12), 0.05);
        }
        f.add(Cone(a, a + (b - a) * 0.25, 0.45, t / 2.0), k); // ray root thickening into the body
    }
}

/// n (root, tip) pairs: roots evenly along root0-root1, tips evenly by arc length along the
/// smoothed edge curve.
fn fan(root0: V3, root1: V3, edge: &[V3], n: usize) -> (Vec<V3>, Vec<V3>) {
    let edge = catmull(edge, 8);
    let ll = arclen(&edge);
    let u = |j: usize| j as f64 / (n as f64 - 1.0);
    let tip =
        |t: f64| V3(std::array::from_fn(|c| interp(t * ll[ll.len() - 1], &ll, &edge.iter().map(|q| q[c]).collect::<Vec<_>>())));
    ((0..n).map(|j| root0 + (root1 - root0) * u(j)).collect(), (0..n).map(|j| tip(u(j))).collect())
}

/// Knuckled finger or toe from base along d: waisted phalanges (swept sections with knuckle
/// swellings) curling toward `palm` by `curl` degrees per joint, ending in a tapering hooked claw.
/// Returns the joint points (base, knuckles, claw root).
fn finger(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    base: V3,
    d: V3,
    palm: V3,
    lens: &[f64],
    r: f64,
    curl: f64,
    claw: f64,
    claw_curl: f64,
) -> Vec<V3> {
    let (mut p, mut dd) = (base, d.unit());
    let mut pts = vec![p];
    let rmin = cfg.pick(0.29, 0.5);
    let mut rr = r;
    for (i, ll) in lens.iter().copied().enumerate() {
        let q = p + dd * ll;
        let pn = palm.perp(dd);
        rr = r * (1.0 - 0.1 * i as f64);
        let prof = [(0.0, rr * 1.16, rr * 1.1, 0.02), (0.5, rr * 0.88, rr * 0.82, 0.0), (1.0, rr * 1.04, rr, 0.01)];
        ops.push(add(ProfileLimb::with_min(rmin, p, q, -pn, &prof), 0.06));
        p = q;
        pts.push(p);
        let ax = dd.cross(pn).unit();
        dd = claws::rot_axis(dd, ax, curl).unit();
    }
    let pn = palm.perp(dd);
    ops.push(imp::claw(cfg, p, dd, dd.cross(pn).unit(), (rr * 0.85).max(rmin + 0.02), claw, claw_curl));
    pts
}

/// Scalloped webbing between consecutive digits, spanning their first n_pts joints, shifted by
/// palm_off (toward the palm / sole) from the digit centre lines.
fn web(cfg: &Cfg, ops: &mut Vec<Op>, digits: &[Vec<V3>], palm_off: V3, scallop: f64) {
    let tw = cfg.pick(0.6, 1.0);
    for (aa, bb) in digits.windows(2).map(|w| (&w[0], &w[1])) {
        let a = aa[..3].iter().copied().map(|p| p + palm_off).collect::<Vec<_>>();
        let b = bb[..3].iter().copied().map(|p| p + palm_off).collect::<Vec<_>>();
        ops.extend(membrane(
            polyline(&a),
            polyline(&b),
            Panel { t: tw, nu: 6, nv: 3, scallop: scallop, sag: 0.0, hint: palm_off, k: 0.04, ..Panel::default() },
        ));
    }
}

/// Webbed claw at the wrist, fingers fanned along fwd with the palm toward `palm`: a flattened
/// palm with knuckle heads and a thenar pad, four knuckled fingers with hooked claws and scalloped
/// webbing to the second knuckle, and an opposed thumb.
fn webbed_hand(cfg: &Cfg, f: &mut Field, wr: V3, fwd: V3, palm: V3, s: f64, spread: f64, curl: f64) {
    let fw = fwd.unit();
    let pn = palm.perp(fw);
    let sd = pn.cross(fw);
    let mut ops = Vec::new();
    let c = wr + fw * 0.7 * s;
    let mm = M3([sd, pn, fw]);
    ops.push(add(Ellipsoid(c, v(1.0, cfg.pick(0.48, 0.55), 0.85) * s, mm), 0.25));
    // thenar pad
    ops.push(add(Ellipsoid(c - sd * 0.45 * s + pn * 0.25 * s - fw * 0.15 * s, v(0.45, 0.32, 0.55) * s, mm), 0.15));
    let mut digits = Vec::new();
    for x in [-0.66_f64, -0.22, 0.22, 0.66] {
        let dv = (fw + sd * x * 0.75 * spread).unit();
        let kn = c + sd * x * 0.92 * s + fw * 0.6 * s;
        ops.push(add(Ellipsoid(kn - pn * 0.1 * s, v(0.3, 0.28, 0.3) * s, mm), 0.08)); // knuckle head
        let ln = (0.78 - 0.1 * x.abs()) * s;
        digits.push(finger(cfg, &mut ops, kn, dv, pn, &[ln, ln * 0.78, ln * 0.6], cfg.r_feature(0.3 * s), curl, 0.8 * s, 65.0));
    }
    web(cfg, &mut ops, &digits, pn * 0.08 * s, 0.18);
    let tb = c - sd * 0.9 * s - fw * 0.15 * s + pn * 0.2 * s;
    finger(
        cfg,
        &mut ops,
        tb,
        (fw * 0.6 - sd * 0.55 + pn * 0.5).unit(),
        pn,
        &[0.5 * s, 0.4 * s],
        cfg.r_feature(0.31 * s),
        18.0,
        0.5 * s,
        55.0,
    );
    f.apply_ops(&ops);
}

/// Webbed clawed foot: heel pad, a long sole with an instep, four splayed knuckled toes with hooked
/// claws that dig into the rock, scalloped webbing between the toes, a dewclaw. Returns
/// (body ops, toe ops).
fn foot_ops(cfg: &Cfg, ankle: V3, fwd: V3, g: f64, s: f64) -> [Vec<Op>; 2] {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(v(0.0, 0.0, 1.0));
    let up = v(0.0, 0.0, 1.0);
    let a = ankle;
    let mm = basis(up, fw);
    // heel instep
    let body = vec![
        add(Ellipsoid(v(a[0], a[1], g + 0.75) - fw * 0.1, v(1.15, 1.6, 0.8) * s, mm), 0.6),
        add(Ellipsoid(v(a[0], a[1], g + 0.62) + fw * 1.4 * s, v(1.3, 1.25, 0.6) * s, mm), 0.45),
    ];
    let mut ops = Vec::new();
    let ball = v(a[0], a[1], g) + fw * 2.0 * s;
    let r = cfg.pick(0.4, 0.5) * s;
    let mut toes = Vec::new();
    for x in [-0.8_f64, -0.27, 0.27, 0.8] {
        let dv = (fw + sd * x * 0.62 + up * 0.08).unit();
        let ln = (1.0 - 0.18 * x.abs()) * s;
        let st = ball + sd * x * 0.55 * s + up * (r * 1.05) - dv * 0.35;
        toes.push(finger(cfg, &mut ops, st, dv, -up, &[ln * 0.78, ln * 0.62, ln * 0.48], r, 11.0, 0.7 * s, 70.0));
    }
    web(cfg, &mut ops, &toes, -up * 0.12, 0.32);
    let dw = v(a[0], a[1], g + 1.05) - sd * 0.95 * s + fw * 0.35;
    finger(cfg, &mut ops, dw, (-sd * 0.6 + fw * 0.3 - up * 0.6).unit(), -up, &[0.32], cfg.r_feature(0.28), 0.0, 0.4, 55.0);
    [body, ops]
}

/// Heavy piscine-humanoid leg as swept elliptical sections: a quadriceps belly over a kneecap with
/// the vastus medialis bulging above it on the inside, a calf belly high behind the shin wasting to the
/// ankle, a shin crest and ankle bones.
fn leg_ops(cfg: &Cfg, jt: [V3; 3], sx: f64) -> Vec<Op> {
    let [hip, knee, ank] = jt;
    let fr = v(0.12 * sx, -1.0, 0.0);
    let mut ops = vec![
        add(
            ProfileLimb::new(
                cfg,
                hip,
                knee,
                fr,
                &[
                    (0.0, 2.0, 2.05, 0.0),
                    (0.28, 2.1, 2.25, 0.18),
                    (0.6, 1.75, 1.9, 0.16),
                    (0.86, 1.25, 1.28, 0.05),
                    (1.0, 1.1, 1.12, 0.0),
                ],
            ),
            0.75,
        ),
        add(
            ProfileLimb::new(
                cfg,
                knee,
                ank,
                fr,
                &[
                    (0.0, 1.05, 1.1, 0.0),
                    (0.2, 1.15, 1.38, -0.32),
                    (0.45, 1.0, 1.18, -0.26),
                    (0.78, 0.68, 0.7, -0.04),
                    (1.0, 0.72, 0.74, 0.0),
                ],
            ),
            0.4,
        ),
    ];
    let th = (knee - hip).unit();
    let kf = fr.perp(th);
    let sh_ax = (ank - knee).unit();
    let sf = fr.perp(sh_ax);
    let inner = th.cross(kf).unit() * (if (th.cross(kf)[0] * sx) < 0.0 { 1.0 } else { -1.0 });
    // kneecap
    ops.push(add(Ellipsoid(knee + (kf + fr.perp(sh_ax)).unit() * 0.75, v(0.62, 0.42, 0.7), basis(ank - hip, kf)), 0.3));
    // vastus medialis
    ops.push(add(Ellipsoid(hip + (knee - hip) * 0.78 + inner * 0.85 + kf * 0.35, v(0.7, 0.62, 1.05), basis(th, kf)), 0.45));
    // vastus lateralis
    ops.push(add(Ellipsoid(hip + (knee - hip) * 0.5 - inner * 1.0 - kf * 0.2, v(0.75, 0.95, 1.9), basis(th, kf)), 0.6));
    // shin crest
    ops.push(add(
        Tube::new(
            &[
                knee + (ank - knee) * 0.12 + sf * 0.8,
                knee + (ank - knee) * 0.5 + sf * 0.72,
                knee + (ank - knee) * 0.85 + sf * 0.45,
            ],
            &[0.42, 0.38, 0.32],
            false,
        ),
        0.3,
    ));
    for sg in [-1.0, 1.0] {
        // malleoli
        ops.push(add(Sphere(ank + inner * sg * 0.62 + sh_ax * (if sg > 0.0 { 0.15 } else { 0.3 }), 0.32), 0.2));
    }
    ops
}

/// Muscular arm as swept elliptical sections: a deltoid cap, biceps belly in front and triceps
/// behind, a bony olecranon at the elbow, a flexor belly below the elbow wasting to a flat wrist.
/// flex: direction of the flexor (palm) side of the forearm.
fn arm_ops(cfg: &Cfg, jt: [V3; 3], sx: f64, flex: V3) -> Vec<Op> {
    let [sh, el, wr] = jt;
    let (ua, fa) = ((el - sh).unit(), (wr - el).unit());
    let out = (el - (sh + wr) * 0.5).unit(); // outside of the elbow bend
    let fu = (-out).perp(ua); // biceps side
    let mut ops = vec![
        add(
            ProfileLimb::new(
                cfg,
                sh,
                el,
                fu,
                &[
                    (0.0, 1.35, 1.3, 0.0),
                    (0.3, 1.3, 1.38, 0.1),
                    (0.58, 1.12, 1.3, 0.18),
                    (0.88, 0.9, 0.92, 0.02),
                    (1.0, 0.84, 0.84, 0.0),
                ],
            ),
            0.55,
        ),
        add(
            ProfileLimb::new(
                cfg,
                el,
                wr,
                flex,
                &[(0.0, 0.88, 0.88, 0.0), (0.22, 1.05, 1.0, 0.1), (0.55, 0.85, 0.76, 0.04), (1.0, 0.62, 0.46, 0.0)],
            ),
            0.35,
        ),
    ];
    let lat = v(sx, 0.0, 0.25).unit();
    // deltoid
    ops.push(add(Ellipsoid(sh + (el - sh) * 0.12 + lat.perp(ua) * 0.35, v(1.45, 1.35, 1.85), basis(ua, lat.perp(ua))), 0.7));
    ops.push(add(Ellipsoid(sh + (el - sh) * 0.5 - fu * 0.7, v(0.8, 0.7, 1.7), basis(ua, fu)), 0.45)); // triceps
    ops.push(add(Ellipsoid(el + out * 0.62 - fa * 0.1, v(0.42, 0.42, 0.55), basis(fa, out)), 0.22)); // olecranon
    // brachioradialis
    ops.push(add(Ellipsoid(el + (wr - el) * 0.25 + fa.cross(flex).perp(fa) * 0.5, v(0.45, 0.45, 1.1), basis(fa, flex)), 0.3));
    ops
}

/// Shark head masses, local -Y forward: cranium, a flattened conical snout tapering to a blunt
/// point (one swept section), the dropped mandible thrust forward, jaw muscles.
fn head_ops(cfg: &Cfg, hc: V3, rrr: M3, skin_h: impl Fn(V3) -> f64 + Send + Sync + Clone + 'static, amp: f64) -> Vec<Op> {
    let pp = |q: V3| hc + rrr * q;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad, rr.map_or(rrr, |rr| rrr * rr));
    let zl = rrr.0[2];
    // cranium snout
    let mut ops = vec![
        add(Displace(ee(v(0.0, 0.85, 0.15), v(2.05, 2.4, 1.4), None), skin_h.clone(), amp), 1.0),
        add(
            Displace(
                ProfileLimb::new(
                    cfg,
                    pp(v(0.0, 0.4, 0.3)),
                    pp(v(0.0, -4.95, 0.2)),
                    zl,
                    &[
                        (0.0, 1.9, 1.45, 0.0),
                        (0.3, 1.7, 1.2, 0.0),
                        (0.6, 1.3, 0.88, 0.04),
                        (0.85, 0.88, 0.58, 0.06),
                        (1.0, 0.5, 0.36, 0.06),
                    ],
                ),
                skin_h.clone(),
                amp,
            ),
            0.6,
        ),
    ];
    // mandible: a U of bone dropped open and thrust forward, a throat floor between its arms
    let arch = mandible_arch(9);
    let rs = linspace(-1.0, 1.0, arch.len()).map(|u| 0.36 + 0.24 * u.abs()).collect::<Vec<_>>();
    ops.push(add(
        Displace(Tube::new(&arch.iter().copied().map(|q| pp(q)).collect::<Vec<_>>(), &rs, false), skin_h.clone(), amp),
        0.3,
    ));
    ops.push(add(Displace(ee(v(0.0, -0.9, -1.75), v(0.95, 1.6, 0.36), Some(rot(-12.0, 0.0, 0.0))), skin_h.clone(), amp), 0.35)); // throat
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 1.45, 0.3, -0.6), v(0.8, 1.25, 1.0), None), 0.5)); // jaw muscles
    }
    ops
}

/// U-shaped dental arch (local head coords): front at (0, y0, z0), corners at (+-hw, y0 + depth,
/// z0 + dz).
fn arch(y0: f64, depth: f64, hw: f64, z0: f64, dz: f64, n: usize) -> Vec<V3> {
    let mut out = Vec::new();
    for u in linspace(-1.0, 1.0, n) {
        out.push(v(hw * (1.2 * u).sin() / 1.2_f64.sin(), y0 + depth * u * u, z0 + dz * u * u));
    }
    out
}

fn upper_arch(n: usize) -> Vec<V3> {
    arch(-3.55, 3.0, 1.22, -0.5, 0.05, n)
}

fn mandible_arch(n: usize) -> Vec<V3> {
    arch(-3.2, 3.05, 1.18, -2.0, 0.95, n)
}

/// Open jaws with gums and two rows of teeth, labial furrows, lateral eyes with nictitating
/// membranes under a flattened supraorbital ridge, nostrils with flaps under the snout, ampullae pores,
/// a low crown crest.
fn head_details(cfg: &Cfg, f: &mut Field, hc: V3, rr: M3, rng: &mut Rng) {
    let pp = |q: V3| hc + rr * q;
    let (xx, yy, zl) = (rr.0[0], rr.0[1], rr.0[2]);
    let fine = !cfg.fdm;
    // mouth cavity between the jaws, open at the front
    f.sub(Ellipsoid(pp(v(0.0, -1.7, -1.15)), v(1.0, cfg.pick(2.1, 1.9), 0.48), rr * rot(-10.0, 0.0, 0.0)), 0.18);
    f.sub(Ellipsoid(pp(v(0.0, -0.2, -1.05)), v(0.9, 1.2, 0.36), M3::ID), 0.15); // throat
    // gums: rolled fleshy bands along both jaws
    let up_a = upper_arch(11).into_iter().map(|q| pp(q)).collect::<Vec<_>>();
    let lo_a = mandible_arch(11).into_iter().map(|q| pp(q + v(0.0, 0.08, 0.3 - 0.08 * (q[1] + 3.2) / 3.05))).collect::<Vec<_>>();
    let rg = cfg.pick(0.34, 0.5);
    f.add(Tube::new(&up_a, &vec![rg; up_a.len()], false), 0.15);
    f.add(Tube::new(&lo_a, &vec![rg * 0.88; lo_a.len()], false), 0.1);
    // teeth: an erect front row of triangular teeth, a smaller second row folded back behind it
    let mut rows = vec![(1.0, 0.0, 0.0, cfg.choose(9, 5), true)];
    if fine {
        // replacement teeth folded back against the palate
        rows.push((0.8, 0.3, 1.0, 7, false));
    }
    let rt = cfg.r_feature(0.21);
    for (scale, inset, fold, n, both) in rows {
        let n_t = n as f64;
        for (lower, arch, sgn) in [(false, upper_arch(n + 2), -1.0), (true, mandible_arch(n + 2), 1.0)] {
            if lower && !both {
                continue;
            }
            for (i, q) in arch[1..=n].iter().copied().enumerate() {
                let u = -1.0 + 2.0 * (i as f64 + 1.0) / (n_t + 1.0);
                let inward = v(-q[0] * 0.8, 1.0 - u.abs() * 0.2, 0.0).unit(); // toward the mouth interior
                let base = q + inward * (0.08 + inset) + v(0.0, 0.0, if lower { 0.28 } else { -0.08 });
                let ln = (0.82 - 0.28 * u.abs()) * scale * (if lower { 0.92 } else { 1.0 });
                let dirn = (v(0.0, 0.0, sgn) * (1.0 - 0.75 * fold) + inward * (0.15 + 0.85 * fold)
                    - v(0.0, 0.12, 0.0) * (1.0 - fold))
                    .unit();
                let root = pp(base);
                let tipp = pp(base + dirn * ln);
                f.add(
                    Cone(
                        root,
                        tipp,
                        rt * (if u.abs() < 0.6 { 1.12 } else { 1.0 }) * (if scale == 1.0 { 1.0 } else { 0.95 }),
                        cfg.tip(0.05),
                    ),
                    0.03,
                );
            }
        }
    }
    // labial furrows at the mouth corners
    if fine {
        for sx in [-1.0, 1.0] {
            let a = f.surface_point(pp(v(sx * 0.9, -0.35, -0.75)), xx * sx, 3.0);
            let b = f.surface_point(pp(v(sx * 0.9, -1.4, -0.45)), (xx * sx - zl * 0.3).unit(), 3.0);
            if let (Some(a), Some(b)) = (a, b) {
                f.sub(Cone(a + xx * sx * 0.06, b + xx * sx * 0.06, 0.15, 0.1), 0.04);
            }
        }
    }
    // eyes: lateral, socketed, the lower half under a nictitating membrane
    for sx in [-1.0, 1.0] {
        let ne = (xx * sx * 1.0 - yy * 0.25 + zl * 0.18).unit();
        let Some(q) = f.surface_point(pp(v(0.0, -1.45, 0.5)), ne, 4.0) else { continue };
        f.sub(Sphere(q + ne * 0.1, 0.6), 0.08); // socket
        let ec = q - ne * 0.34;
        f.add(Sphere(ec, 0.56), 0.03); // eyeball, glossy
        f.add(Inter(Sphere(ec, if fine { 0.61 } else { 0.63 }), Plane(ec - zl * 0.05, zl), 0.0), 0.04); // nictitating membrane over the lower half
        let fwd = (-yy).perp(ne);
        // supraorbital ridge
        f.add(
            Ellipsoid(q + zl * 0.5 - ne * 0.3 - fwd * 0.1, cfg.choose(v(0.22, 0.3, 0.8), v(0.5, 0.5, 1.0)), basis(fwd, ne)),
            0.45,
        );
        // nostril under the snout near the tip: a sunken slit with an anterior flap
        if let Some(q2) = f.surface_point(pp(v(sx * 0.55, -3.95, 0.15)), (-zl + xx * sx * 0.35).unit(), 3.0) {
            let nn = f.normal(q2);
            let ax = (-yy + xx * sx * 0.7).perp(nn);
            f.sub(Ellipsoid(q2, v(cfg.pick(0.2, 0.26), 0.18, 0.5), basis(ax, nn)), 0.05);
            if fine {
                f.add(Ellipsoid(q2 + ax * 0.3 + nn * 0.02, v(0.3, 0.16, 0.24), basis(ax, nn)), 0.06); // nasal flap
            }
        }
    }
    // ampullae of Lorenzini: clusters of pores over the snout (resin)
    if fine {
        let mut n_p = 0;
        for _ in 0..140 {
            if n_p >= 46 {
                break;
            }
            let t = rng.uniform(0.25, 0.92);
            let a = rng.uniform(-PI * 0.95, PI * 0.95); // around the snout axis, 0 = up
            if a.abs() > 2.3 {
                continue;
            }
            let o = pp(v(0.0, 0.4 - 5.35 * t, 0.25));
            let d = (zl * a.cos() + xx * a.sin() - yy * 0.2).unit();
            let Some(q) = f.surface_point(o, d, 3.0) else { continue };
            f.sub(Sphere(q + d * 0.05, 0.12), 0.02);
            n_p += 1;
        }
    }
    // crown crest: a low raked fin from the brow to the nape
    let roots = vec![pp(v(0.0, -0.6, 0.9)), pp(v(0.0, 0.6, 1.1)), pp(v(0.0, 1.8, 1.2)), pp(v(0.0, 2.8, 1.1))];
    let tips = vec![pp(v(0.0, 0.4, 1.95)), pp(v(0.0, 1.6, 2.15)), pp(v(0.0, 2.7, 2.05)), pp(v(0.0, 3.4, 1.65))];
    ray_fin(cfg, f, (roots, tips), xx, 0.1);
}

fn helix(c: V3, ax: V3, r: f64, z0: f64, z1: f64, pitch: f64) -> Vec<V3> {
    let (u, vv, w) = frame(ax, UP);
    let turns = (z1 - z0) / pitch;
    let n = ((turns * 10.0) as usize).max(4);
    let mut pts = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let a = 2.0 * PI * turns * t;
        pts.push(c + w * (z0 + (z1 - z0) * t) + (u * a.cos() + vv * a.sin()) * r);
    }
    pts
}

fn ring(c: V3, a: V3, b: V3, ra: f64, rb: f64, n: usize) -> Vec<V3> {
    linspace(0.0, 2.0 * PI, n + 1).map(|t| c + a * ra * t.cos() + b * rb * t.sin()).collect::<Vec<_>>()
}

/// Trident from the butt B along d: a straight grained shaft, a ferrule of cockle shells tied on
/// with cord runs between two wrapped collars below the head, a gnarled coral crossbar X-lashed to the shaft, three barbed bone
/// tines (the middle one longest) each bound at the root. Returns the shaft radius.
fn trident(cfg: &Cfg, f: &mut Field, bb: V3, d: V3, length: f64, seed: u64) {
    let mut rng = Rng::new(seed + 5);
    let bb = bb;
    let d = d.unit();
    let rh = cfg.r_haft(0.42);
    let rc = cfg.r_feature(0.2); // cord
    let fine = !cfg.fdm;
    let s1 = (v(1.0, 0.0, 0.0) - d * d[0]).unit(); // tine spread: across the figure's front
    let s2 = d.cross(s1);
    let tt = bb + d * length;
    biped::tube(f, &[bb, tt], &[rh * 1.05, rh * 0.95], 0.05, false);
    f.add(Sphere(bb + d * 0.15, rh * 1.15), 0.05); // butt knob
    if fine {
        // wood grain
        for gi in 0..6 {
            let a = 2.0 * PI * gi as f64 / 6.0 + rng.uniform(-0.2, 0.2);
            let o = s1 * a.cos() + s2 * a.sin();
            f.sub(Cone(bb + d * 1.0 + o * (rh + 0.02), tt - d * 3.0 + o * (rh * 0.95 + 0.02), 0.045, 0.045), 0.015);
        }
    }
    // ferrule: cockle shells lashed round the shaft just below the head
    let fc = tt - d * 1.6;
    let ns = cfg.choose(5, 3);
    for kk in 0..ns {
        let a = 2.0 * PI * kk as f64 / ns as f64;
        let o = s1 * a.cos() + s2 * a.sin();
        f.add(Ellipsoid(fc + o * (rh + 0.2), if fine { v(0.42, 0.62, 0.22) } else { v(0.55, 0.7, 0.5) }, basis(o, d)), 0.12);
    }
    if fine {
        // cross-wound lashing over the shells, a wrapped collar at each end
        for z in [-1.1, 1.0] {
            // a wrapped collar of cord at each end of the shells
            let hx = helix(fc + d * z, d, rh + 0.05, -0.45, 0.45, 0.62);
            f.add(Tube::new(&hx, &vec![rc; hx.len()], false), 0.04);
        }
        for kk in 0..ns {
            // a cord run between each pair of shells, collar to collar
            let a = 2.0 * PI * (kk as f64 + 0.5) / ns as f64;
            let o = s1 * a.cos() + s2 * a.sin();
            f.add(Cone(fc + o * (rh + 0.08) - d * 1.1, fc + o * (rh + 0.08) + d * 1.0, rc, rc), 0.04);
        }
    } else {
        for z in [-0.9, 0.85] {
            f.add(Cone(fc + d * (z - 0.18), fc + d * (z + 0.18), rh + 0.3, rh + 0.3), 0.1);
        }
    }
    // coral crossbar: a gnarled bar with a few polyp bumps, curving up at the ends
    let cb = tt + d * 0.4;
    let bar = vec![cb - s1 * 2.1 + d * 0.65, cb - s1 * 1.1, cb, cb + s1 * 1.1, cb + s1 * 2.1 + d * 0.65];
    biped::tube_even(f, &catmull(&bar, 4), cfg.r_feature(0.48), 0.12, false);
    f.add(Sphere(cb, rh * 1.35), 0.2);
    if fine {
        for _ in 0..7 {
            let t = rng.uniform(-2.0, 2.0);
            if t.abs() < 0.7 {
                continue;
            }
            let o = (s2 * rng.choice(&[-1.0, 1.0]) + d * rng.uniform(-0.6, 0.2)).unit();
            f.add(Sphere(cb + s1 * t + d * 0.3 * (t.abs() / 2.0).powi(2) + o * 0.42, rng.uniform(0.15, 0.22)), 0.05);
        }
        // X lashing binding the crossbar to the shaft: diagonal loops passing front and back
        for sg in [-1.0, 1.0] {
            let dg = (s1 + d * sg).unit();
            for off in [-0.12, 0.12] {
                f.add(Tube::new(&ring(cb + (s1 - d * sg).unit() * off, dg, s2, 0.66, rh * 1.3, 20), &vec![rc; 21], false), 0.04);
            }
        }
    }
    // tines: bone, tapering to points, each with a backward barb and a binding at the root
    for [xs, ln] in [[-1.95, 3.9], [0.0, 5.0], [1.95, 3.9]] {
        let base = cb + s1 * xs + d * (if xs != 0.0 { 0.65 } else { 0.4 });
        let lean = -s1 * xs * 0.04;
        let pts = vec![base, base + (d + lean).unit() * ln * 0.55, base + (d + lean * 2.0).unit() * ln];
        let r0 = cfg.pick(0.42, 0.55);
        f.add(Cone(pts[0], pts[1], r0, r0 * 0.85), 0.08);
        f.add(Cone(pts[1], pts[2], r0 * 0.85, cfg.tip(0.06)), 0.04);
        let bp = pts[1] + (pts[2] - pts[1]) * 0.45;
        let out = (s1 * (if xs != 0.0 { xs } else { 1.0 })).unit();
        f.add(Cone(bp, bp + out * 0.75 - d * 0.75, cfg.r_feature(0.24), cfg.tip(0.07)), 0.05); // barb
        if xs == 0.0 {
            f.add(Cone(bp, bp - out * 0.75 - d * 0.75, cfg.r_feature(0.24), cfg.tip(0.07)), 0.05);
        }
        if fine && xs != 0.0 {
            let hx = helix(base + d * 0.5, (d + lean).unit(), r0 * 0.8, -0.6, 0.6, 0.62);
            f.add(Tube::new(&hx, &vec![rc; hx.len()], false), 0.04);
        }
    }
}

/// Coral: a branch from p along d that forks `depth` more times.
fn branch(cfg: &Cfg, ops: &mut Vec<Op>, rng: &mut Rng, p: V3, d: V3, ln: f64, r: f64, depth: usize) {
    let q = p + d * ln;
    ops.push(add(Cone(p, q, r, r * 0.85), 0.12));
    ops.push(add(Sphere(q, r * 0.95), 0.08));
    if depth == 0 || r < cfg.r_feature(0.33) {
        return;
    }
    for &sg in if depth % 2 == 1 { &[-1.0, 1.0][..] } else { &[-1.0, 0.0, 1.0] } {
        let a = if sg != 0.0 { rng.uniform(0.35, 0.7) * sg } else { rng.uniform(0.05, 0.2) };
        let az = rng.uniform(0.0, 2.0 * PI);
        let dd = (d + v(az.cos(), az.sin(), 0.0) * a).unit();
        let next = ln * rng.uniform(0.68, 0.82);
        branch(cfg, ops, rng, q, dd, next, (r * 0.78).max(cfg.r_feature(0.33)), depth - 1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 29;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.1);
    let g = hh + 0.05;
    let z_at = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 40.5), h);
    let (n1, n2) = (Noise3::new(0.6, seed + 1), Noise3::new(0.22, seed + 2));
    let fine = !cfg.fdm;
    let lean = rot(20.0, 0.0, 0.0);
    let pc = z_at(0.0, 1.0, 12.8);
    let tor = |q: V3| pc + lean * q;
    let back_n = lean * v(0.0, 1.0, 0.0);
    let hc = z_at(0.0, -4.0, 23.0);
    let h_r = rot(-6.0, 0.0, 6.0); // looks slightly down and to its left
    let up_h = h_r.0[2];
    let step = cfg.pick(0.045, 0.0);
    let value = n1.clone();
    let denticles = move |p: V3| {
        let vv = 0.035 * value.at(p);
        if fine { vv + 0.025 * n2.at(p) } else { vv }
    };
    let (dent, noise) = (denticles.clone(), n1.clone());
    let skin = move |p: V3| {
        // limbs: dark denticle skin throughout
        dent(p) - step
    };
    let dent = denticles.clone();
    let skin_t = move |p: V3| {
        // trunk, neck and tail: countershaded, a dark rough back over a smooth pale belly
        let dd = (p - pc).dot(back_n);
        let w = smoothstep(-1.2, -0.7, dd);
        w * (dent(p) - step) + (1.0 - w) * 0.012 * noise.at(p)
    };
    let noise = Noise3::new(0.6, seed + 1);
    let skin_h = move |p: V3| {
        // head: the boundary runs along the jaw line
        let dz = (p - hc).dot(up_h);
        let w = smoothstep(-0.75, -0.35, dz);
        w * (denticles(p) - step) + (1.0 - w) * 0.012 * noise.at(p)
    };
    let amp = 0.11;
    // trunk
    // pelvis belly chest upper back hump
    let mut ops = vec![
        add(Displace(Ellipsoid(tor(v(0.0, 0.0, 0.0)), v(2.8, 2.25, 2.1), lean), skin_t.clone(), amp), 0.0),
        add(Displace(Ellipsoid(tor(v(0.0, -0.35, 3.0)), v(2.6, 2.15, 2.3), lean), skin_t.clone(), amp), 1.3),
        add(Displace(Ellipsoid(tor(v(0.0, -0.3, 6.2)), v(3.5, 2.6, 2.7), lean), skin_t.clone(), amp), 1.4),
        add(Displace(Ellipsoid(tor(v(0.0, 1.0, 7.0)), v(3.3, 2.1, 2.4), lean), skin_t.clone(), amp), 1.2),
    ];
    let sh = Pair([-1.0, 1.0].map(|sx: f64| tor(v(sx * 3.6, 0.1, 7.5))));
    for sx in [-1.0, 1.0] {
        // pectorals
        ops.push(add(Ellipsoid(tor(v(sx * 1.7, -2.1, 6.8)), v(1.6, 0.8, 1.3), lean * rot(10.0, 0.0, sx * 14.0)), 0.8));
        // shoulder blades
        ops.push(add(Ellipsoid(tor(v(sx * 1.6, 2.7, 7.0)), v(1.2, 0.55, 1.4), lean * rot(-10.0, 0.0, sx * 10.0)), 0.5));
        // latissimus
        ops.push(add(Ellipsoid(tor(v(sx * 2.4, 1.6, 4.4)), v(0.9, 1.3, 2.2), lean * rot(0.0, sx * 12.0, 0.0)), 0.7));
        // obliques
        ops.push(add(Ellipsoid(tor(v(sx * 2.2, -1.2, 2.4)), v(0.7, 1.0, 1.5), lean * rot(0.0, -sx * 8.0, 0.0)), 0.6));
    }
    // neck runs straight into the shoulders, head forward and a little low
    let neck0 = tor(v(0.0, 0.3, 8.0));
    let neck1 = hc + h_r * v(0.0, 1.5, -0.5);
    ops.push(add(Displace(Cone(neck0, neck1, 2.35, 1.95), skin_t.clone(), amp), 1.0));
    for sx in [-1.0, 1.0] {
        // trapezius slopes from the nape to the shoulders
        ops.push(add(Cone(tor(v(0.0, 1.6, 9.0)), tor(v(0.0, 1.6, 9.0)) + (sh[sx] - tor(v(0.0, 1.6, 9.0))) * 0.8, 1.1, 0.9), 0.9));
    }
    ops.extend(head_ops(cfg, hc, h_r, skin_h, amp));
    // legs
    let legs = Pair([
        [tor(v(-2.1, 0.1, -0.4)), z_at(-3.0, 0.9, 7.0), z_at(-3.2, 2.7, 1.9)],
        [tor(v(2.1, 0.1, -0.4)), z_at(2.9, -2.5, 7.1), z_at(3.0, -1.7, 1.9)],
    ]);
    let fwd = Pair([v(-0.2, -1.0, 0.0), v(0.15, -1.0, 0.0)]);
    let mut toe_ops = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(
            leg_ops(cfg, jt, sx)
                .into_iter()
                .enumerate()
                .map(|(i, o)| if i < 2 { add(Displace(o.prim, skin.clone(), amp), o.k) } else { o }),
        );
        let [b, tt] = foot_ops(cfg, jt[2], fwd[sx], g, 1.0);
        ops.extend(b);
        toe_ops.extend(tt);
    }
    // tail
    let tail_ctrl =
        vec![tor(v(0.0, 1.6, -0.4)), z_at(0.4, 4.6, 9.2), z_at(1.3, 6.8, 5.0), z_at(2.3, 8.0, 2.4), z_at(2.9, 8.6, 1.6)];
    let tail_pts = catmull(&tail_ctrl, 5);
    let nt = tail_pts.len();
    let tr = (0..nt).map(|i| (2.0 * (1.0 - i as f64 / (nt as f64 - 1.0)).powf(0.9)).max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    ops.push(add(Displace(Tube::new(&tail_pts, &tr, false), skin_t.clone(), amp), 0.6));
    // arms
    // right: hand round the trident shaft at hip height
    let bt = z_at(-7.0, 3.0, 0.3);
    let d_t = v(0.12, -0.28, 1.0).unit();
    let l_t = 30.0;
    let rh = cfg.r_haft(0.42);
    let grip_c = bt + d_t * 15.0;
    let o_r = (v(-1.0, 0.3, 0.0) - d_t * v(-1.0, 0.3, 0.0).dot(d_t)).unit();
    let el_r = z_at(-6.6, 1.0, 17.0);
    let wr_r = grip_c + o_r * (rh + 0.55);
    let wr_r = wr_r - (wr_r - el_r).unit() * 0.9;
    // left: raised, the webbed claw spread at head height
    let el_l = z_at(6.7, -1.6, 17.6);
    let wr_l = z_at(6.3, -4.3, 21.0);
    let arms = Pair([[sh[-1.0], el_r, wr_r], [sh[1.0], el_l, wr_l]]);
    let flex = Pair([v(1.0, -0.3, 0.0).unit(), v(0.1, -1.0, 0.35).unit()]);
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        ops.extend(
            arm_ops(cfg, jt, sx, flex[sx])
                .into_iter()
                .enumerate()
                .map(|(i, o)| if i < 2 { add(Displace(o.prim, skin.clone(), amp), o.k) } else { o }),
        );
    }
    f.apply_ops(&ops);
    f.apply_ops(&toe_ops);
    // head features
    head_details(cfg, &mut f, hc, h_r, &mut rng);
    // gills: five curved slits each side, each overhung by a flap
    for sx in [-1.0, 1.0] {
        for i in 0..5 {
            let t = 0.2 + 0.13 * i as f64;
            let c = neck1 + (neck0 - neck1) * t;
            let dside = v(sx * 1.0, -0.25, -0.15).unit();
            let Some(q0) = f.surface_point(c, dside, 5.0) else { continue };
            let nn = f.normal(q0);
            let ax = v(0.0, -0.3, 1.0).perp(nn); // slit runs up the neck
            let mut fw = nn.cross(ax).unit() * -sx; // toward the head
            if fw.dot(neck1 - neck0) < 0.0 {
                fw = -fw;
            }
            let ln = 1.6 - 0.1 * i as f64;
            let mut curve = Vec::new();
            for s in linspace(-1.0, 1.0, 7) {
                let p = q0 + ax * s * ln / 2.0 + fw * 0.22 * (1.0 - s * s); // bowed toward the head
                if let Some(q) = f.surface_point(p - nn * 1.5, nn, 3.0) {
                    curve.push(q);
                }
            }
            if curve.len() < 5 {
                continue;
            }
            let ends = |a: f64, b: f64| -> Vec<f64> {
                (0..curve.len()).map(|i| if i == 0 || i == curve.len() - 1 { a } else { b }).collect()
            };
            if fine {
                // the flap in front of the slit: thick at its free rear edge, feathering into the neck
                f.add(
                    Tube::new(
                        &curve.iter().copied().map(|q| q + fw * 0.45 - nn * 0.1).collect::<Vec<_>>(),
                        &ends(0.22, 0.32),
                        false,
                    ),
                    0.2,
                );
                f.sub(
                    Tube::new(
                        &curve.iter().copied().map(|q| q - fw * 0.16 + nn * 0.02).collect::<Vec<_>>(),
                        &ends(0.14, 0.24),
                        false,
                    ),
                    0.06,
                );
            } else {
                f.sub(
                    Tube::new(&curve.iter().copied().map(|q| q + nn * 0.12).collect::<Vec<_>>(), &vec![0.3; curve.len()], false),
                    0.05,
                );
            }
        }
    }
    // fins
    // dorsal fin, raked back from the spine between the shoulder blades
    let (roots, tips) = fan(
        tor(v(0.0, 1.6, 8.8)),
        tor(v(0.0, 2.3, 3.6)),
        &[v(0.0, 6.4, 11.4), v(0.0, 6.0, 9.9), v(0.0, 5.4, 8.2), v(0.0, 4.7, 6.2), v(0.0, 3.4, 4.0)]
            .into_iter()
            .map(|q| tor(q))
            .collect::<Vec<_>>(),
        8,
    );
    ray_fin(cfg, &mut f, (roots, tips), v(1.0, 0.0, 0.0), 0.14);
    let dt = tor(v(0.0, 6.3, 11.3));
    // forearm fins: raked back past the elbow on the outer edge
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        let (el, wr) = (jt[1], jt[2]);
        let ax = (el - wr).unit();
        let outer = v(sx * 1.0, 0.4, 0.0);
        let outer = (outer - ax * outer.dot(ax)).unit();
        let nrm = ax.cross(outer);
        let (roots, tips) = fan(
            el + (wr - el) * 0.6 + outer * 0.3,
            el + (wr - el) * 0.08 + outer * 0.3,
            &[
                el + (wr - el) * 0.45 + outer * 1.0,
                el + (wr - el) * 0.2 + outer * 1.45,
                el + ax * 0.9 + outer * 1.55,
                el + ax * 2.0 + outer * 1.05,
            ],
            5,
        );
        ray_fin(cfg, &mut f, (roots, tips), nrm, 0.1);
    }
    // calf fins
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        let c0 = jt[1] + (jt[2] - jt[1]) * 0.25 + v(0.0, 0.85, 0.0);
        let (roots, tips) = fan(
            c0,
            c0 + v(0.0, -0.1, -1.4),
            &[c0 + v(sx * 0.15, 1.2, -0.2), c0 + v(sx * 0.2, 2.1, -1.2), c0 + v(sx * 0.2, 1.6, -2.0)],
            4,
        );
        ray_fin(cfg, &mut f, (roots, tips), v(1.0, 0.0, 0.0), 0.1);
    }
    // caudal fin: a tall upper lobe and a short lower lobe resting on the rock
    let te = tail_pts[tail_pts.len() - 1];
    let tdir = (tail_pts[tail_pts.len() - 1] - tail_pts[tail_pts.len() - 3]).unit();
    let nrm_c = tdir.cross(v(0.0, 0.0, 1.0)).unit();
    let notch = z_at(3.3, 10.0, 2.3);
    let (roots, tips) = fan(
        te + v(-0.35, -0.45, 1.0),
        te + v(0.05, 0.15, 0.1),
        &[z_at(3.4, 10.7, 5.9), z_at(3.5, 10.95, 4.7), z_at(3.45, 10.6, 3.3), notch],
        6,
    );
    ray_fin(cfg, &mut f, (roots, tips), nrm_c, 0.18);
    let (roots, tips) =
        fan(te + v(0.0, -0.1, -0.35), te + v(-0.1, -0.2, 0.45), &[z_at(3.45, 11.0, 0.55), z_at(3.4, 10.65, 1.5), notch], 4);
    ray_fin(cfg, &mut f, (roots, tips), nrm_c, 0.18);
    // scars (resin: raised welts)
    if fine {
        for [c0, c1] in [[tor(v(-1.6, -2.6, 6.6)), tor(v(1.2, -2.5, 4.6))], [tor(v(0.6, -2.7, 7.4)), tor(v(2.2, -2.2, 5.9))]] {
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 7) {
                let p = c0 + (c1 - c0) * t;
                if let Some(q) = f.surface_point(p + v(0.0, 2.5, 0.0), v(0.0, -1.0, 0.0), 6.0) {
                    pts.push(q);
                }
            }
            biped::tube_even(&mut f, &pts, 0.16, 0.05, false);
        }
        let jt = legs[-1.0];
        for t0 in [0.3, 0.42] {
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 5) {
                let c = jt[0] + (jt[1] - jt[0]) * (t0 + 0.12 * t);
                if let Some(q) = f.surface_point(c, v(-0.6, -1.0, 0.1 - 0.3 * t).unit(), 5.0) {
                    pts.push(q);
                }
            }
            biped::tube_even(&mut f, &pts, 0.15, 0.05, false);
        }
    }
    // trident and right hand
    trident(cfg, &mut f, bt, d_t, l_t, seed);
    f.apply_each(&biped::grip_ops(cfg, grip_c, d_t, o_r, rh, 1.1, 4, None));
    let (uu, vvv, ww) = frame(d_t, o_r);
    for kf in 0..4 {
        // claw tips curling round the shaft
        let z = -0.62 * 1.1 * 1.5 + 0.62 * 1.1 * kf as f64;
        let a = 250.0_f64.to_radians();
        let p0 = grip_c + ww * z + (vvv * a.cos() + uu * a.sin()) * (rh + 0.35);
        f.add(Cone(p0, p0 + uu * 0.45 - vvv * 0.1, cfg.r_feature(0.22), cfg.tip(0.07)), 0.03);
    }
    let rc = cfg.r_feature(0.2);
    if fine {
        // cord wound in a spiral above and below the hand
        for [z0, z1] in [[-2.9, -1.6], [1.6, 2.9]] {
            let hx = helix(grip_c, d_t, rh + 0.02, z0, z1, 0.62);
            f.add(Tube::new(&hx, &vec![rc; hx.len()], false), 0.04);
        }
    }
    // left hand: webbed claw raised
    webbed_hand(cfg, &mut f, wr_l, v(0.05, -0.45, 1.0).unit(), v(0.1, -1.0, 0.35), 1.15, 1.1, 16.0);
    // belt, loincloth, necklace
    let belt_c = tor(v(0.0, 0.0, 1.0));
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 12.0).map(f64::to_radians).map(|a| (belt_c, v(a.cos(), a.sin(), 0.0))).collect::<Vec<_>>(),
        -0.05,
        6.0,
    );
    let loop_ = [belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), vec![belt[0].0]].concat();
    if cfg.fdm {
        biped::tube_even(&mut f, &loop_, 0.55, 0.06, false);
    } else {
        f.apply_each(&biped::rope_ops(&loop_, cfg.r_feature(0.36), 3.0));
    }
    if let Some(kn) = f.surface_point(belt_c, v(-0.8, -1.0, 0.0), 6.0) {
        // knot with two hanging kelp ends
        f.add(Sphere(kn + v(-0.8, -1.0, 0.0).unit() * 0.3, 0.65), 0.15);
        for dx in [-0.3, 0.3] {
            biped::tube_even(
                &mut f,
                &[kn + v(dx, -0.4, -0.3), kn + v(dx * 1.6, -0.6, -1.6), kn + v(dx * 1.2, -0.5, -2.8)],
                cfg.r_feature(0.34),
                0.05,
                false,
            );
        }
    }
    if let Some(front) = f.surface_point(belt_c, v(0.0, -1.0, 0.0), 6.0) {
        let (yb, zb) = (front[1] + 0.15, belt_c[2] - 0.2);
        let tk = cfg.pick(0.8, 1.1);
        let xb = front[0];
        let aa = vec![v(xb - 1.6, yb, zb), v(xb - 1.55, yb - 0.35, zb - 1.7), v(xb - 1.35, yb - 0.4, zb - 3.3)];
        let bb = vec![v(xb + 1.6, yb, zb), v(xb + 1.6, yb - 0.35, zb - 1.7), v(xb + 1.5, yb - 0.45, zb - 3.0)];
        f.apply_each(&membrane(
            polyline(&aa),
            polyline(&bb),
            Panel { t: tk, nu: 10, nv: 6, scallop: 0.15, sag: 0.25, hint: v(0.0, -1.0, 0.0), ..Panel::default() },
        ));
        for x in [-0.6, 0.5] {
            // torn hem
            f.sub(Ellipsoid(v(xb + x, yb - 0.42, zb - 3.3), v(0.2, 0.9, 0.5), M3::ID), 0.05);
        }
    }
    // necklace of shark teeth round the base of the neck
    let nk_c = neck0 + (neck1 - neck0) * 0.12 + v(0.0, 0.0, -0.5);
    let nax = (neck1 - neck0).unit();
    let mut ring = Vec::new();
    for a in arange(0.0, 360.0, 15.0).map(f64::to_radians).collect::<Vec<_>>() {
        let (u, vv, _) = frame(nax, UP);
        let d = u * a.cos() + vv * a.sin();
        if let Some(q) = f.surface_point(nk_c, d, 6.0) {
            ring.push((q, a));
        }
    }
    if ring.len() > 8 {
        let pts = [ring.iter().copied().map(|(q, _)| q).collect::<Vec<_>>(), vec![ring[0].0]].concat();
        biped::tube_even(&mut f, &pts, if !cfg.fdm { cfg.r_feature(0.2) } else { 0.5 }, 0.05, false);
        ring.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
        for &(q, _) in &ring[..cfg.choose(5, 3)] {
            let nn = f.normal(q);
            f.add(Cone(q + nn * 0.15, q + nn * 0.3 + v(0.0, 0.0, -1.0), cfg.pick(0.32, 0.5), cfg.tip(0.07)), 0.05);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let crown = hc + h_r * v(0.0, 1.6, 2.4);
    let m_body = f.to_solid()?;
    // ground: coral, starfish, cockle, rocks
    let mut gops = Vec::new();
    // branching coral stand at the front right
    let cr = v(-6.3, -5.6, hh - 0.2);
    let mut rng2 = Rng::new(seed + 9);
    gops.push(add(Ellipsoid(cr + v(0.0, 0.0, 0.3), v(1.2, 1.1, 0.7), M3::ID), 0.2));
    branch(cfg, &mut gops, &mut rng2, cr + v(0.0, 0.0, 0.5), v(-0.1, -0.1, 1.0).unit(), 2.0, cfg.pick(0.62, 0.7), 4);
    branch(cfg, &mut gops, &mut rng2, cr + v(0.6, 0.4, 0.4), v(0.5, 0.3, 1.0).unit(), 1.5, cfg.pick(0.5, 0.6), 3);
    // starfish on the rock at the front left
    let sf = v(5.6, -7.6, hh + 0.2);
    gops.push(add(Ellipsoid(sf, v(0.9, 0.9, 0.42), M3::ID), 0.0));
    for j in 0..5 {
        let a = (18.0 + 72.0 * j as f64).to_radians();
        let dd = v(a.cos(), a.sin(), 0.0);
        let tipp = sf + dd * 2.6 + v(0.0, 0.0, -0.05 + (if j == 2 { 0.25 } else { 0.0 }));
        gops.push(add(Ellipsoid(sf + (tipp - sf) * 0.5, v(0.55, 1.4, 0.35), basis(v(0.0, 0.0, 1.0), dd)), 0.3));
        if !cfg.fdm {
            for t in [0.3, 0.55, 0.8] {
                gops.push(add(Sphere(sf + (tipp - sf) * t + v(0.0, 0.0, 0.32 - 0.12 * t), 0.13), 0.04));
            }
        }
    }
    // cockle shell behind the left foot: ribbed dome
    let cs = v(7.6, 3.4, hh - 0.1);
    gops.push(add(Ellipsoid(cs, v(1.5, 1.3, 0.8), rot(0.0, 0.0, 30.0)), 0.0));
    for j in 0..cfg.choose(9, 5) {
        let a = (-70.0 + 140.0 * j as f64 / cfg.pick(8.0, 4.0) + 30.0 + 90.0).to_radians();
        let dd = v(a.cos(), a.sin(), 0.0);
        let hinge = cs - v(120.0_f64.to_radians().cos(), 120.0_f64.to_radians().sin(), 0.0) * 1.1;
        gops.push(add(
            Cone(hinge + v(0.0, 0.0, 0.55), cs + dd * 1.35 + v(0.0, 0.0, 0.1), cfg.r_feature(0.18), cfg.r_feature(0.22)),
            0.06,
        ));
    }
    // rocks and pebbles
    for [x, y, rx, ry, rz] in [[-5.4, 7.8, 1.6, 1.2, 1.1], [-8.2, 5.2, 1.0, 0.9, 0.7]] {
        gops.push(add(Ellipsoid(v(x, y, hh), v(rx, ry, rz), rot(0.0, 0.0, x * 17.0)), 0.3));
    }
    for (x, y, r) in [(-9.4, -2.0, 0.7), (0.6, -9.6, 0.55), (9.6, -2.4, 0.6), (6.4, 7.6, 0.6), (-2.4, -8.6, 0.5)] {
        gops.push(add(Ellipsoid(v(x, y, hh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.11), 0.8);
    gf.floor(hh - 0.6);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("crown", crown[2].max(dt[2]) - hh)])
}
