//! Troll, Large, 50 mm base: a gaunt, rangy, hunched brute lunging forward, the left claw
//! reaching low across the ground for its prey, the right arm flung up and back for a raking swipe, head
//! thrust out on a long neck with the jaws open.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, parts, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8484;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.75,
        pelvis: v(0.0, 4.0, zz(23.5)),
        pelvis_rot: v(22.0, 0.0, 0.0),
        chest_rot: v(30.0, 0.0, 6.0),
        head_rot: v(-48.0, 0.0, -8.0),
        arm_mul: 1.35,
        leg_mul: 1.1,
        span_mul: 0.92,
        torso_mul: 1.08,
        head_scale: 1.0,
        ankle: Sides(v(-6.5, 18.5, zz(3.0)), v(6.5, -5.0, zz(3.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-15.0, 0.0, zz(43.0)), v(8.0, -17.0, zz(7.5))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(0.9, 0.3, 0.2)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, -0.7, 0.86));
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    ops.push(add(Ellipsoid(pc(v(0.0, 1.2, 1.4)), v(3.2, 1.8, 2.6) * s, jt.rc), 1.0 * s)); // hunched upper back
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.82, true));
        ops.extend(pose::leg(&jt, sx, 0.82));
        ops.push(add(Sphere(jt.elbow[sx], 0.95 * s), 0.3 * s)); // knobbly elbows
        ops.push(add(Sphere(jt.knee[sx] + v(0.0, -0.4, 0.0) * s, 1.1 * s), 0.3 * s)); // knobbly knees
        fiend::troll_foot(cfg, &mut ops, jt.ankle[sx], jt.toe[sx], s * 0.85);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.15, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, jt.rh);
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let (wr, hdd) = (jt.wrist[sx], jt.hand[sx]);
        let fwd = (hdd - jt.elbow[sx]).unit();
        let palm = if sx == 1.0 { v(0.0, -0.3, -1.0) } else { v(0.6, -1.0, 0.2) };
        claws::hand(cfg, &mut hops, wr, fwd, palm, s * 1.25, 22.0, 30.0, 1.15, 18.0);
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(56.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    // ribs on the flanks and a hollow belly
    // each rib is a soft ridge that follows the curve of the flank, with a shallow intercostal hollow under it,
    // so it reads as skin stretched over bone rather than slats laid on top
    for sx in [-1.0, 1.0] {
        for j in 0..4 {
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 6) {
                let a = (-70.0 + 75.0 * t).to_radians(); // from the sternum side round to the flank
                let q = pc(v(
                    sx * (1.3 + 1.6 * (90.0_f64.to_radians() * t).sin()),
                    -1.9 * a.cos() * 0.95 + 0.3 * t,
                    0.1 - 0.7 * j as f64 - 0.35 * t,
                ));
                if let Some(tp) = f.surface_point(jt.chest + (q - jt.chest) * 0.4, q - jt.chest, 10.0) {
                    pts.push(tp);
                }
            }
            let r = cfg.r_feature(0.24 * s * (1.0 - 0.08 * j as f64));
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(a, b, r, r * 0.9), 0.5);
            }
            for (a, b) in pts[1..pts.len() - 2].iter().copied().zip(pts[2..pts.len() - 1].iter().copied()) {
                // hollow between this rib and the next
                let d = v(0.0, 0.0, -0.35 * s);
                f.sub(Cone(a + d, b + d, cfg.r_feature(0.16 * s), cfg.r_feature(0.16 * s)), 0.35);
            }
        }
    }
    f.sub(Ellipsoid(pp(v(0.0, -2.4, 2.4)), v(1.6, 0.6, 1.2) * s, jt.rp), 0.6);
    // sinew on the long limbs: forearm tendons, flexor and extensor bellies, calf heads, Achilles, quads
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let side = (ax.cross(v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit();
        let up = side.cross(ax);
        for (vv, w) in [(side, 0.45), (-side, 0.45), (up, 0.3), (-up, 0.35)] {
            let o = el + (wr - el) * 0.25;
            let tp0 = f.surface_point(o, vv, 6.0);
            let tp1 = f.surface_point(el + (wr - el) * 0.92, vv, 6.0);
            if let (Some(tp0), Some(tp1)) = (tp0, tp1) {
                f.add(Ellipsoid(tp0 * 0.6 + tp1 * 0.4 - vv * 0.25 * s, v(w, w, 1.6) * s, fiend::frame_to(ax, vv)), 0.35);
                // tendon to the wrist
                f.add(
                    Cone(
                        tp0 * 0.45 + tp1 * 0.55 - vv * 0.12 * s,
                        tp1 - vv * 0.15 * s,
                        cfg.r_feature(0.14 * s),
                        cfg.r_feature(0.11 * s),
                    ),
                    0.3,
                );
            }
        }
        let (kn, an, hp) = (jt.knee[sx], jt.ankle[sx], jt.hip[sx]);
        let ax = (an - kn).unit();
        let mut back = if ax[1].abs() < 0.95 { ax.cross(v(0.0, 1.0, 0.0)).cross(ax).unit() } else { v(0.0, 1.0, 0.0) };
        if back[1] < 0.0 {
            back = -back;
        }
        let sd = ax.cross(back).unit();
        for vv in [sd, -sd] {
            // the two heads of the calf muscle
            if let Some(tp) = f.surface_point(kn + (an - kn) * 0.3, (back + vv * 0.6).unit(), 6.0) {
                f.add(Ellipsoid(tp - back * 0.35 * s, v(0.55, 0.5, 1.5) * s, fiend::frame_to(ax, back)), 0.35);
            }
        }
        let t0 = f.surface_point(kn + (an - kn) * 0.55, back, 6.0);
        let t1 = f.surface_point(an + v(0.0, 0.0, 0.6) * s, back, 6.0);
        if let (Some(t0), Some(t1)) = (t0, t1) {
            // Achilles tendon
            f.add(Cone(t0 - back * 0.2, t1 + back * 0.05, cfg.r_feature(0.32 * s), cfg.r_feature(0.25 * s)), 0.3);
        }
        let ax = (kn - hp).unit();
        let mut fr = ax.cross(v(0.0, -1.0, 0.0)).cross(ax).unit();
        if fr[1] > 0.0 {
            fr = -fr;
        }
        for (vv, w) in [(fr, 0.0), ((fr + ax.cross(fr) * 0.8).unit(), 0.15), ((fr - ax.cross(fr) * 0.8).unit(), 0.3)] {
            if let Some(tp) = f.surface_point(hp + (kn - hp) * (0.6 + w * 0.3), vv, 7.0) {
                // quadriceps bellies above the knee
                f.add(Ellipsoid(tp - vv * 0.5 * s, v(0.75, 0.7, 2.0) * s, fiend::frame_to(ax, vv)), 0.45);
            }
        }
    }
    // spine knobs down the hunched back
    for j in 0..8 {
        let t = j as f64 / 7.0;
        let q = pc(v(0.0, 2.4 - 0.4 * t, 2.6 - 4.6 * t));
        if let Some(tp) = f.surface_point(q - jt.rc * v(0.0, 1.5, 0.0) * s, jt.rc * v(0.0, 1.0, 0.25), 8.0) {
            f.add(Sphere(tp, cfg.r_feature(0.6 - 0.25 * t)), 0.25);
        }
    }
    // the head: long hooked nose, snarl, fangs, tusks, ears, mane
    f.add(Cone(ppp(v(0.0, -2.1, 0.2)), ppp(v(0.0, -3.6, -1.15)), cfg.r_feature(0.45 * hs), cfg.r_feature(0.34 * hs)), 0.3);
    f.add(Cone(ppp(v(0.0, -3.6, -1.15)), ppp(v(0.0, -3.4, -1.45)), cfg.r_feature(0.34 * hs), cfg.r_feature(0.2 * hs)), 0.15);
    f.add(ee(v(0.0, -2.0, 0.55), v(1.45, 0.45, 0.35)), 0.3); // low heavy brow
    f.add(ee(v(0.0, -1.1, -3.05), v(1.35, 1.15, 0.6)), 0.4); // underslung lower jaw, dropped wide open
    f.add(ee(v(0.0, -1.6, -2.2), v(1.25, 0.75, 0.85)), 0.35); // lips and cheeks framing the gape
    f.sub(ee(v(0.0, -1.5, -2.2), v(0.95, 1.3, 0.62)), 0.12); // the open mouth, cut deep back into the head
    f.sub(ee(v(0.0, -0.6, -2.1), v(0.6, 0.7, 0.38)), 0.1); // throat
    f.add(ee(v(0.0, -1.2, -2.72), v(0.55, 0.85, 0.16)), 0.12); // tongue lying in the lower jaw
    for j in 0..5 {
        // jagged, uneven fangs: long canines at the corners
        let x = -0.72 + 0.36 * j as f64;
        let ln = if [0, 4].contains(&j) { 0.5 } else { 0.3 + 0.08 * (j % 2) as f64 };
        // upper
        f.add(Cone(ppp(v(x, -2.05, -1.62)), ppp(v(x * 1.05, -2.12, -1.62 - ln)), cfg.r_feature(0.16 * hs), cfg.tip(0.08)), 0.03);
        // lower
        f.add(
            Cone(ppp(v(x * 0.95, -1.95, -2.75)), ppp(v(x, -2.05, -2.75 + ln * 0.8)), cfg.r_feature(0.15 * hs), cfg.tip(0.08)),
            0.03,
        );
    }
    for sx in [-1.0, 1.0] {
        // tusks
        f.add(Cone(ppp(v(sx * 0.95, -1.8, -2.8)), ppp(v(sx * 1.2, -2.3, -1.5)), cfg.r_feature(0.28 * hs), cfg.tip(0.12)), 0.05);
        let b0 = ppp(v(sx * 1.8, 0.3, -0.1));
        f.add(Cone(b0, ppp(v(sx * 3.9, 1.6, 0.6)), cfg.r_feature(0.65 * hs), cfg.tip(0.2)), 0.3); // ragged swept-back ears
        // a notch tag
        f.add(Cone(ppp(v(sx * 2.6, 0.8, 0.2)), ppp(v(sx * 3.1, 1.2, -0.4)), cfg.r_feature(0.3 * hs), cfg.tip(0.15)), 0.1);
    }
    for j in 0..7 {
        // lank matted mane: uneven clumps of twisted, tangled locks off the back of the skull
        let a = (-115.0 + 230.0 * j as f64 / 6.0 + rng.uniform(-10.0, 10.0)).to_radians();
        let q0 = ppp(v(1.7 * a.sin(), 0.6 + 1.2 * a.cos(), 1.6 - 0.4 * a.sin().abs()));
        let out = (jt.rh * v(0.6 * a.sin(), 1.0, 0.2)).unit();
        let ln = rng.uniform(4.5, 9.0);
        let sway = (out.cross(v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit() * rng.uniform(-1.6, 1.6);
        let q2 = q0 + out * ln * 0.55 + v(0.0, 0.0, -ln * 0.75) + sway;
        // the clump
        f.apply_ops(&bones::bezier_tube(q0, q0 + out * 1.7, q2, cfg.r_feature(0.75), cfg.r_feature(0.35), 9, 0.25));
        let nl = rng.integers(2, 4) as usize as usize;
        for i in 0..nl {
            // locks twisting round it and straying from the clump
            let ph = 2.0 * PI * i as f64 / nl as f64 + rng.uniform(0.0, 1.0);
            let e1 = (out.cross(v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit();
            let e2 = out.cross(e1).unit();
            let off = |t: f64| (e1 * (ph + 4.0 * t).cos() + e2 * (ph + 4.0 * t).sin()) * cfg.r_feature(0.45);
            let l2 = ln * rng.uniform(0.7, 1.15);
            let p2 = q0 + out * l2 * 0.55 + v(0.0, 0.0, -l2 * 0.75) + sway * rng.uniform(0.6, 1.5) + off(1.0) * 2.0;
            f.apply_ops(&bones::bezier_tube(
                q0 + off(0.0),
                q0 + out * 1.9 + off(0.5),
                p2,
                cfg.r_feature(0.38),
                cfg.r_feature(0.22),
                8,
                0.12,
            ));
        }
    }
    // warts and lumps over the hide
    let origins = [
        vec![jt.chest, jt.pelvis],
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|sx| {
                [(jt.sh, jt.elbow), (jt.elbow, jt.wrist), (jt.hip, jt.knee), (jt.knee, jt.ankle)]
                    .into_iter()
                    .map(move |(a, b)| a[sx] * 0.5 + b[sx] * 0.5)
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    for _ in 0..150 {
        // warts in clusters: a few big flattened lumps, many small beads, some pitted
        let o = origins[rng.integers(0, origins.len() as i64) as usize];
        let d = rng.normal3(0.0, 1.0).unit();
        let Some(tp) = f.surface_point(o, d, 6.0) else { continue };
        if tp[2] <= zz(3.0) {
            continue;
        }
        let r = rng.normal(0.38_f64.ln(), 0.4).exp().clamp(0.25, 1.1);
        let flat = rng.uniform(0.35, 0.8); // height over width: lumps are flattened against the hide
        f.add(
            Ellipsoid(
                tp - d * r * flat * 0.35,
                v(r, r * rng.uniform(0.75, 1.0), (r * flat).max(cfg.r_feature(0.25))),
                fiend::frame_to(d, rng.normal3(0.0, 1.0).unit()),
            ),
            0.2 + 0.2 * r,
        );
        if r > 0.6 && rng.unit() < 0.4 {
            f.sub(Sphere(tp + d * r * flat * 0.55, 0.18), 0.08); // pitted crown
        }
        if rng.unit() < 0.35 {
            // satellite beads around it
            for _ in 0..rng.integers(1, 4) as usize as usize {
                let d2 = (d + rng.normal3(0.0, 1.0) * 0.18).unit();
                if let Some(tp2) = f.surface_point(o, d2, 6.0) {
                    if tp2[2] > zz(3.0) {
                        f.add(Sphere(tp2 - d2 * 0.08, cfg.r_feature(rng.uniform(0.25, 0.35))), 0.12);
                    }
                }
            }
        }
    }
    // coarse leathery hide: low-amplitude noise over the skin, in a thin band around the surface only
    let (n1, n2) = (Noise3::new(1.6, seed + 3), Noise3::new(0.55, seed + 4));
    f.ripple(0.6, |p| 0.09 * n1.at(p) + 0.04 * n2.at(p).abs());
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // rocky ground: gnawed bones, a skull, and the troll's own severed hand regrowing as it crawls away
    let mut gops = Vec::new();
    gops.extend(bones::bone(cfg, v(-15.0, -8.0, zz(0.6)), v(-9.0, -13.5, zz(0.6)), 0.7, 1.2));
    gops.extend(bones::bone(cfg, v(12.0, 10.0, zz(0.5)), v(17.5, 5.5, zz(0.5)), 0.6, 1.0));
    gops.extend(parts::small_skull(cfg, v(-16.5, 4.0, zz(1.7)), 40.0, -15.0, 0.0, 0.9, false, None));
    gops.push(add(Ellipsoid(v(-16.5, 4.0, zz(0.4)), v(1.8, 1.8, 0.6), M3::ID), 0.3));
    let mut sh = Vec::new();
    let wc = v(14.0, -9.5, zz(1.3));
    claws::hand(cfg, &mut sh, wc, v(-0.6, -0.8, -0.15), v(0.0, 0.0, -1.0), s * 1.2, 26.0, 38.0, 1.15, 18.0);
    gops.extend(sh);
    let stump_b = wc + v(0.9, 1.2, 0.2);
    gops.push(add(Cone(wc, stump_b, 1.15, 1.3), 0.4)); // severed wrist
    gops.push(add(Ellipsoid(stump_b + v(0.2, 0.3, 0.1), v(1.4, 0.9, 1.4), M3::ID), 0.4)); // stump end
    let sd = (stump_b - wc).unit();
    let face = stump_b + sd * 1.0 + v(0.2, 0.3, 0.1); // the cut face
    gops.push(sub(Sphere(face + sd * 0.55, 1.0), 0.25)); // raw concave wound
    for V3([dx, dz, r]) in [v(-0.35, 0.05, 0.42), v(0.4, -0.05, 0.34)] {
        // the two forearm bones jutting from the wound
        let b0 = face + v(dx, 0.0, dz) - sd * 0.6;
        let b1 = b0 + sd * 1.7;
        gops.push(add(Cone(b0, b1, cfg.r_feature(r), cfg.r_feature(r * 0.9)), 0.08));
        gops.push(add(Sphere(b1, cfg.r_feature(r * 1.12)), 0.1)); // bone end
    }
    for j in 0..6 {
        // sinews and strings of new flesh reaching out of the wound
        let a = 2.0 * PI * j as f64 / 6.0 + 0.4;
        let e1 = sd.cross(v(0.0, 0.0, 1.0)).unit();
        let e2 = sd.cross(e1);
        let rr = e1 * a.cos() + e2 * a.sin();
        let p0 = face + rr * 0.85;
        let p2 = p0 + sd * rng.uniform(0.9, 1.8) + rr * 0.6 + v(0.0, 0.0, if rr[2] < 0.0 { -0.4 } else { 0.0 });
        gops.extend(bones::bezier_tube(p0, p0 + sd * 0.7 + rr * 0.2, p2, cfg.r_feature(0.26), cfg.r_feature(0.18), 6, 0.08));
        if j % 2 == 0 {
            gops.push(add(Sphere(p2, cfg.r_feature(0.32)), 0.1)); // a budding nub at its end
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
