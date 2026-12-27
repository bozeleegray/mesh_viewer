//! Specter, Medium, 25 mm base: the hate-filled ghost of a murdered soul rising out of a cracked tomb slab,
//! its gaunt, hollow-eyed body ending at the waist in a twisting plume of mist, both clawed hands reaching
//! out to grasp, its hair and the rags of its burial shroud streaming back as though in a cold wind, its mouth
//! open in a soundless scream.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A flowing, tattered strip of burial cloth along a quadratic Bezier: a smooth sheet of even thickness
/// (`membrane.membrane_ops` between its two edges), rippling and twisting gently, narrowing toward a torn
/// end with ragged notches.
fn ribbon_ops(
    cfg: &Cfg,
    p0: V3,
    p1: V3,
    p2: V3,
    width: f64,
    rng: &mut Rng,
    n: usize,
    t: Option<f64>,
    hint: V3,
    ragged: bool,
) -> Vec<Op> {
    let t = t.unwrap_or(cfg.pick(0.78, 1.15));
    let ts = linspace(0.0, 1.0, n + 1).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|u| p0 * (1.0 - u).powi(2) + p1 * (2.0 * (1.0 - u) * u) + p2 * (u * u)).collect::<Vec<_>>();
    let ph = rng.uniform(0.0, 2.0 * PI);
    let hv = hint;
    let (mut aa, mut bb) = (Vec::new(), Vec::new());
    for (i, u) in ts.iter().copied().enumerate() {
        let zz = (pts[(i + 1).min(n)] - pts[i.saturating_sub(1)]).unit();
        let xx = if zz.cross(hv).len() > 0.001 { zz.cross(hv).unit() } else { zz.cross(v(1.0, 0.0, 0.0)).unit() };
        let tw = 0.45 * (ph + 2.5 * u).sin();
        let xr = xx * tw.cos() + zz.cross(xx) * tw.sin();
        let w = (width * (1.0 - 0.4 * u) * (0.88 + 0.12 * (ph + 7.0 * u).sin())).max(t);
        let c = pts[i] + zz.cross(xr) * 0.25 * (ph + 5.0 * u).sin(); // the cloth ripples as it streams
        aa.push(c - xr * w);
        bb.push(c + xr * w);
    }
    if ragged {
        // torn end: the two edges end unevenly, one ripped back short of the other
        let sh = rng.uniform(0.35, 0.6);
        if rng.unit() < 0.5 {
            aa[n] = aa[n - 1] + (aa[n] - aa[n - 1]) * sh;
        } else {
            bb[n] = bb[n - 1] + (bb[n] - bb[n - 1]) * sh;
        }
    }
    membrane(polyline(&aa), polyline(&bb), Panel { t, nu: 2 * n, nv: 1, hint: hv, k: 0.04, ..Panel::default() })
}

/// A funerary urn on a lathe profile (foot, swelling body, waisted neck, flared lip), hollow at the mouth.
fn urn_ops(c: V3, axis: V3, ll: f64, r0: f64) -> Vec<Op> {
    let (c, ax) = (c, axis.unit());
    let zs = [0.0, 0.12, 0.25, 0.55, 0.8, 0.9, 1.0];
    let rs = [0.62, 0.5, 0.85, 1.0, 0.8, 0.78, 0.92].map(|r| r * r0);
    let fn_ = move |p: V3| {
        let d = p - c;
        let zl = d.dot(ax);
        let r = (d.dot(d) - zl * zl).max(0.0).sqrt();
        (r - interp((zl / ll).clamp(0.0, 1.0), &zs, &rs)).max(-zl).max(zl - ll) * 0.85
    };
    let e = ll + r0 + 0.5;
    // a shallow dished mouth
    vec![
        add(Func(fn_, c - V3::splat(e), c + V3::splat(e)), 0.0),
        sub(Ellipsoid(c + ax * (ll + 0.35), v(r0 * 0.5, r0 * 0.5, 0.5), fz(ax)), 0.08),
    ]
}

fn fz(z: V3) -> M3 {
    let z = z.unit();
    let x = (if z[2].abs() < 0.9 { z.cross(v(0.0, 0.0, 1.0)) } else { z.cross(v(1.0, 0.0, 0.0)) }).unit();
    M3([x, z.cross(x), z])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1022;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.08, 0.086));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let slab_c = v(0.0, 1.0, zz(0.8));
    let crack = v(0.3, 1.6, zz(1.4));
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.2, 0.0, zz(13.0)),
        pelvis_rot: v(10.0, 0.0, 0.0),
        chest_rot: v(12.0, 0.0, 4.0),
        head_rot: v(-14.0, 0.0, -6.0),
        span_mul: 0.9,
        head_scale: 1.0,
        ankle: Sides(v(-1.0, 0.0, zz(4.0)), v(1.0, 0.0, zz(4.0))),
        hand: Sides(v(-5.6, -7.0, zz(21.0)), v(5.0, -7.4, zz(19.0))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(1.0, 0.5, -0.4)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, -1.0, 0.86);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.78, true));
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.9, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        claws::hand(
            cfg,
            &mut hops,
            jt.wrist[sx],
            (jt.hand[sx] - jt.elbow[sx]).unit(),
            v(0.0, 0.3, -1.0),
            1.15,
            34.0,
            26.0,
            0.9,
            18.0,
        );
    }
    // mist plume: from the waist spiralling down into the crack in the slab
    let pel = jt.pelvis;
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, 24) {
        let a = 2.0 * PI * 1.25 * t;
        let rr = 0.9 * (1.0 - t) + 0.2;
        pts.push(pel * (1.0 - t) + crack * t + v(rr * a.cos(), rr * a.sin(), 0.0));
    }
    for i in 0..pts.len() - 1 {
        let r0 = 1.7 * (1.0 - i as f64 / 23.0) + 0.6;
        let r1 = 1.7 * (1.0 - (i as f64 + 1.0) / 23.0) + 0.6;
        ops.push(add(Cone(pts[i], pts[i + 1], r0, r1), 0.6));
    }
    let mut wrng = Rng::new(seed + 2);
    for i in (1..21).step_by(2) {
        // layered wisps of vapour curling off the plume, swept up and back
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let sd = tg.cross(v(0.0, 0.0, 1.0)).unit();
        let ang = 2.1 * i as f64;
        let d = (sd * ang.cos() + tg.cross(sd) * ang.sin() * 0.6 + v(0.0, 0.25, 0.35)).unit();
        let r = 1.7 * (1.0 - i as f64 / 23.0) + 0.6;
        let a = pts[i] + d * r * 0.55;
        let ln = 1.6 + 1.6 * (1.0 - i as f64 / 21.0);
        ops.extend(ribbon_ops(
            cfg,
            a,
            a + d * ln * 0.6 + v(0.0, 0.3, 0.5),
            a + d * ln + d.cross(tg) * 0.8 + v(0.0, 0.9, 1.4),
            0.55 + 0.35 * (1.0 - i as f64 / 21.0),
            &mut wrng,
            7,
            None,
            tg,
            false,
        ));
    }
    for t0 in [0.15, 0.45, 0.75] {
        // bands of vapour spiralling round the plume
        for kk in 0..6 {
            let u = t0 + 0.04 * kk as f64;
            let i = (u * 23.0) as usize;
            if i >= 22 {
                break;
            }
            let a = 2.0 * PI * (1.25 * u + 0.6 * kk as f64 / 6.0 + t0);
            let r = 1.7 * (1.0 - i as f64 / 23.0) + 0.6;
            let dv = v(a.cos(), a.sin(), 0.0);
            ops.push(add(Ellipsoid(pts[i] + dv * r * 0.85, v(0.55, 0.95, 0.38), fz(dv.cross(v(0.0, 0.0, 1.0)))), 0.3));
        }
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(30.0)), h);
    f.apply_ops(&ops);
    // turbulence: the mist plume's surface churned and rippled, smoothly fading out up into the body
    let zt = pel[2] - 0.5;
    let nt = Noise3::new(1.0, seed + 6);
    let (churn, ripple) = (cfg.pick(0.12, 0.09), cfg.pick(0.06, 0.04));
    f.ripple(0.35, |p| {
        let mask = ((zt - p[2]) / 2.5).clamp(0.0, 1.0);
        let turn = (p[1] - crack[1]).atan2(p[0] - crack[0]);
        mask * (churn * nt.at(p) + ripple * (4.0 * turn + 2.2 * p[2]).sin())
    });
    f.apply_each(&det);
    f.apply_each(&hops);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // gaunt face: hollow eyes, sunken cheeks, a stretched, gaping scream
    // a skull-like cast: deep, dark orbits under a sharp brow, jutting cheekbones over hollow cheeks, a
    // nasal cavity in place of a nose, and a long, stretched scream dropping the jaw
    f.add(ee(v(0.0, -1.95, 0.5), v(1.25, 0.35, 0.25)), 0.2); // brow ridge
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 0.6, -2.15, 0.05), v(0.52, 0.6, 0.55)), 0.12); // deep orbits
        f.sub(Sphere(pp(v(sx * 0.58, -1.75, 0.05)), 0.3 * hs), 0.08); // deeper still at the back
        f.add(ee(v(sx * 1.05, -1.75, -0.45), v(0.42, 0.42, 0.3)), 0.15); // jutting cheekbone
        f.sub(ee(v(sx * 1.0, -1.45, -1.15), v(0.42, 0.62, 0.5)), 0.22); // hollow cheek
    }
    f.sub(ee(v(0.0, -2.3, -0.55), v(0.22, 0.4, 0.3)), 0.06); // nasal cavity
    f.sub(ee(v(0.0, -2.15, -1.75), v(0.45, 0.55, 0.82)), 0.1); // long, stretched scream
    f.add(ee(v(0.0, -1.65, -2.75), v(0.75, 0.8, 0.45)), 0.3); // dropped chin
    for sx in [-1.0, 1.0] {
        for j in 0..2 {
            // teeth
            f.add(
                Cone(
                    pp(v(sx * (0.18 + 0.2 * j as f64), -2.4, -1.05)),
                    pp(v(sx * (0.17 + 0.2 * j as f64), -2.42, -1.32)),
                    cfg.r_feature(0.27),
                    cfg.r_feature(0.27),
                ),
                0.03,
            );
        }
    }
    // ribs on the gaunt chest
    for j in 0..4 {
        if let Some(tp) = f.surface_point(pc(v(0.0, 0.0, 0.6 - 0.75 * j as f64)), (rc * v(0.0, -1.0, 0.0)).unit(), 6.0) {
            f.add(Ellipsoid(tp, v(2.0, 0.34, 0.34) * s, rc), 0.15);
        }
    }
    // hair floating up and back
    let mut hrng = Rng::new(seed + 4);
    f.add(ee(v(0.0, 0.55, 0.7), v(1.55, 1.75, 1.35)), 0.25); // hair swept flat over the skull
    let rh0 = cfg.pick(0.34, 0.5);
    for j in 0..20 {
        // fine strands streaming back, splitting into wisps that thin to nothing
        let a = -1.35 + 2.7 * j as f64 / 19.0 + hrng.uniform(-0.05, 0.05);
        let root = pp(v(1.55 * a.sin(), 0.6 + 0.3 * hrng.unit(), 1.3 - 0.35 * a.abs()));
        let out = (root - jt.head).unit();
        let ln = 3.2 + hrng.uniform(0.0, 1.8);
        let mid = root + out * 0.7 + v(0.0, 1.4, 0.0);
        let end = root + out * 0.9 + v(hrng.uniform(-0.8, 0.8) + 0.6 * a.sin(), ln, -1.6 + hrng.uniform(0.0, 1.0));
        let mut hp = bones::bezier_tube(root, mid, end, rh0, cfg.r_feature(0.3), 10, 0.15);
        hp[1..].iter_mut().for_each(|o| o.k = 0.04);
        f.apply_ops(&hp);
        if j % 3 == 0 {
            // a wisp splitting off and curling away
            let q = (root + mid * 2.0 + end) / 4.0;
            let mut hp = bones::bezier_tube(
                q,
                q + v(hrng.uniform(-0.6, 0.6), 0.8, 0.9),
                q + v(hrng.uniform(-1.0, 1.0), 1.6, 0.4),
                cfg.r_feature(0.3),
                cfg.r_feature(0.3),
                6,
                0.04,
            );
            hp[0].k = 0.08;
            f.apply_ops(&hp);
        }
    }
    // torn shroud strips drifting up from the shoulders and arms, a ragged hem at the waist
    let mut srng = Rng::new(seed + 8);
    for sx in [-1.0, 1.0] {
        // tattered shroud ribbons streaming back off the shoulders and arms
        for (j, t) in [0.15, 0.55, 0.95].into_iter().enumerate() {
            let a = jt.sh[sx] + (jt.elbow[sx] - jt.sh[sx]) * t + v(0.0, 0.45, 0.1);
            let ln = srng.uniform(3.0, 4.5);
            f.apply_ops(&ribbon_ops(
                cfg,
                a,
                a + v(sx * 0.8, ln * 0.5, -0.7),
                a + v(sx * 1.4, ln, 0.4 + 0.3 * j as f64),
                0.9,
                &mut srng,
                9,
                None,
                v(sx * 0.2, 0.0, 1.0),
                true,
            ));
        }
    }
    for j in 0..9 {
        // ragged hem of the shroud round the waist, its rags trailing down and back into the mist
        let a = 2.0 * PI * j as f64 / 9.0 + srng.uniform(-0.15, 0.15);
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let q = pel + rp * v(0.0, 0.0, 1.4) * s + d * 2.15 * s;
        let ln = srng.uniform(2.6, 4.2);
        f.apply_ops(&ribbon_ops(
            cfg,
            q,
            q + d * 0.9 + v(0.0, 0.5, -ln * 0.5),
            q + d * 1.3 + v(srng.uniform(-0.5, 0.5), 1.4, -ln),
            0.95,
            &mut srng,
            8,
            None,
            d,
            true,
        ));
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // crypt floor: a cracked, upheaved tomb slab, rubble, a fallen urn
    let rs = rot(0.0, 0.0, 15.0);
    let mut gops = vec![
        add(Cuboid(slab_c + rs * v(-2.0, 0.0, 0.0), v(2.6, 6.0, 0.9), 0.2, rs * rot(0.0, -8.0, 0.0)), 0.0),
        add(Cuboid(slab_c + rs * v(2.4, 0.0, 0.2), v(2.2, 6.0, 0.9), 0.2, rs * rot(0.0, 10.0, 0.0)), 0.0),
    ];
    let ss = |q: V3| slab_c + rs * q;
    // the fissure: jagged teeth along both broken edges, a deep dark split between the halves, and the mist
    // pouring down into it
    for j in 0..9 {
        let y = -5.4 + 1.35 * j as f64;
        let sg = if j % 2 == 1 { 1 } else { -1 };
        gops.push(add(
            Cuboid(ss(v(0.2 + 0.35 * sg as f64, y, 0.55)), v(0.55, 0.42, 0.6), 0.12, rs * rot(0.0, 0.0, 25.0 * sg as f64)),
            0.05,
        ));
    }
    gops.push(sub(Cuboid(ss(v(0.25, 0.0, 0.6)), v(0.2, 5.6, 1.4), 0.08, rs), 0.04)); // the dark split
    // an inscription cut into the larger half: rows of rune-like strokes under a carved border
    for sg in [-1.0, 1.0] {
        gops.push(sub(Cuboid(ss(v(-2.0, sg * 5.2, 0.95)), v(1.9, 0.12, 0.12), 0.06, rs * rot(0.0, -8.0, 0.0)), 0.02));
    }
    let mut irng = Rng::new(seed + 12);
    for row in 0..5 {
        let y = -3.4 + 1.5 * row as f64;
        let mut x = -3.4;
        while x < -0.9 {
            let w = irng.uniform(0.18, 0.4);
            let ang = irng.choice(&[0.0, 35.0, -35.0, 90.0]);
            gops.push(sub(
                Cuboid(
                    ss(v(x, y, 1.05 - 0.14 * (x + 2.0))),
                    v(w, 0.09, 0.14),
                    0.04,
                    rs * rot(0.0, -8.0, 0.0) * rot(0.0, 0.0, ang),
                ),
                0.01,
            ));
            x += w * 2.0 + 0.25;
        }
    }
    for _ in 0..6 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(7.0, 10.0));
        gops.push(add(
            Cuboid(
                v(r * a.cos(), r * a.sin(), zz(0.3)),
                v(0.7, 0.55, 0.45) * rng.uniform(0.8, 1.3),
                0.15,
                rot(0.0, 0.0, rng.uniform(0.0, 90.0)),
            ),
            0.05,
        ));
    }
    // a toppled funerary urn, its ashes spilled across the floor in a fan with a few bone fragments
    let uax = v(0.55, -0.8, 0.0).unit();
    let uc = v(-8.4, -2.6, zz(1.05));
    gops.extend(urn_ops(uc, uax, 3.6, 1.15));
    gops.push(add(Ring(uc + uax * 0.9, uax.unit(), 0.95, cfg.pick(0.32, 0.5)), 0.05)); // band round the swell of the body
    let mouth = uc + uax * 3.6;
    let ash = v(mouth[0], mouth[1], zz(0.0));
    for j in 0..6 {
        let q = ash + uax * (0.8 + 0.7 * j as f64) + uax.cross(v(0.0, 0.0, 1.0)) * (0.3 * (2.0 * j as f64).sin());
        if q[0].hypot(q[1]) < r_top - 1.6 {
            gops.push(add(Ellipsoid(q, v(0.9 + 0.15 * j as f64, 0.8 + 0.12 * j as f64, 0.35), M3::ID), 0.35)); // spilled ash
        }
    }
    for [q, dv] in [[[-5.2, -6.0], [0.6, 0.3]], [[-4.4, -5.0], [0.2, 0.7]]] {
        let a = v(q[0], q[1], zz(0.4));
        gops.push(add(Cone(a, a + v(dv[0], dv[1], 0.05), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05)); // bone fragments
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
