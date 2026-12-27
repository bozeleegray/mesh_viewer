//! Bone Devil (Osyluth), Large, 50 mm base: a towering, emaciated devil, dried hide stretched over its
//! skeleton, stalking forward over a field of bones, tattered membrane wings half-raised behind it and a
//! great scorpion tail arched high over its skull, the stinger poised to strike. The left claw reaches out,
//! the right is drawn back to rake.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::parts::Band;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, parts, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1142;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.55,
        pelvis: v(0.0, 2.6, zz(20.5)),
        pelvis_rot: v(8.0, 0.0, 6.0),
        chest_rot: v(16.0, 0.0, 8.0),
        head_rot: v(-16.0, 0.0, -8.0),
        span_mul: 0.95,
        head_scale: 1.2,
        leg_mul: 1.05,
        arm_mul: 1.1,
        ankle: Sides(v(-5.0, 8.0, zz(2.6)), v(4.6, -3.0, zz(2.6))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-13.0, -1.0, zz(24.0)), v(9.0, -14.0, zz(26.0))),
        elbow_pole: Sides(v(-0.6, 1.0, 0.2), v(1.0, 0.4, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let rc = jt.rc;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, -1.0, 0.85);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.72, true));
        ops.extend(pose::leg(&jt, sx, 0.72));
        // knobbed joints
        ops.push(add(Sphere(jt.elbow[sx], 0.95 * s), 0.3));
        ops.push(add(Sphere(jt.knee[sx], 1.15 * s), 0.3));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let ball = v(an[0], an[1], zz(0.9)) + tf * 2.6;
        ops.push(add(Cone(an, ball, 1.0, 0.9), 0.3));
        ops.push(add(Sphere(an + v(0.0, 0.0, -0.9) - tf * 0.6, 0.9), 0.3));
        for a in [-1.0, 0.0, 1.0] {
            // splayed clawed toes
            let d = (tf + sd * a * 0.45).unit();
            ops.push(add(Cone(ball, ball + d * 2.0 + v(0.0, 0.0, -0.3), 0.6, 0.5), 0.15));
            ops.push(add(
                Cone(ball + d * 2.0 + v(0.0, 0.0, -0.3), ball + d * 3.3 + v(0.0, 0.0, -0.9), 0.45, cfg.r_feature(0.3)),
                0.06,
            ));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.85, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jt.wrist[sx];
        let palm = if sx == -1.0 { v(0.3, -1.0, -0.2) } else { v(-0.4, 0.0, -1.0) };
        claws::hand(cfg, &mut hops, wr, (jt.hand[sx] - jt.elbow[sx]).unit(), palm, s * 1.05, 30.0, 38.0, 1.15, 18.0);
    }
    // the scorpion tail arching high over the skull
    let tc = vec![jt.pelvis + jt.rp * v(0.0, 2.6, -1.0), v(0.0, 17.0, zz(14.0)), v(2.0, 13.0, zz(57.0)), v(1.0, -1.5, zz(51.0))];
    let tpts = linspace(0.0, 1.0, 34).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    fiend::tube(&mut ops, &tpts, 2.0, 0.85, 0.3, 0.3);
    for i in (2..33).step_by(2) {
        // crisp plated segments, overlapping like shingles, each with a dorsal spur
        let tg = (tpts[i + 1] - tpts[i - 1]).unit();
        let r = 2.0 - 1.15 * i as f64 / 33.0;
        ops.push(add(Band::new(tpts[i] + tg * 0.15, tg, r * 1.22, r * 1.22, (0.32 * r).max(0.32), None).rounded(0.08), 0.06));
        ops.push(add(Band::new(tpts[i] - tg * 0.25, tg, r * 1.08, r * 1.08, (0.18 * r).max(0.3), None).rounded(0.06), 0.04));
        let mut out = tg.cross((if tg[1].abs() < 0.9 { v(0.0, 1.0, 0.0) } else { v(1.0, 0.0, 0.0) }).cross(tg)).unit();
        if out[1] < 0.0 {
            out = -out;
        }
        ops.push(add(
            Cone(tpts[i] + out * r * 1.05, tpts[i] + out * (r * 1.05 + 0.7) - tg * 0.4, cfg.r_feature(0.36), cfg.r_feature(0.3)),
            0.05,
        ));
    }
    let end = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit();
    let gl = end + td * 1.2;
    ops.push(add(Ellipsoid(gl, v(1.5, 1.5, 2.0), fiend::frame_z(td)), 0.4)); // venom gland
    // poised forward over the head
    let sting = vec![gl + td * 1.6, gl + td * 2.8 + v(0.0, -1.2, -0.3), gl + td * 3.0 + v(0.0, -3.0, -0.9)];
    ops.push(add(Cone(gl, sting[0], 1.0, 0.75), 0.2));
    ops.push(add(Cone(sting[0], sting[1], 0.75, 0.5), 0.1));
    ops.push(add(Cone(sting[1], sting[2], 0.5, cfg.r_feature(0.3)), 0.06));
    // the wings, rooted at the shoulder blades
    let t_mem = cfg.pick(0.85, 1.1);
    let (mut wing_ops, mut holes) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let root = pc(v(sx * 2.0, 1.6, 1.8));
        let (w, hl) = fiend::bone_wing(cfg, sx, root, &mut rng, t_mem, true);
        wing_ops.extend(w);
        holes.extend(hl);
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(62.0)), h);
    ops.extend(wing_ops);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    for (c, r) in holes.iter().copied() {
        f.sub(Sphere(c, r), 0.06);
    }
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // skull face: sunken eye sockets with pin-point eyes, lipless toothed jaw, ridged crown, horns
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 0.68, -2.0, 0.05), v(0.58, 0.75, 0.52)), 0.15); // deep orbits
        f.add(Sphere(pp(v(sx * 0.66, -1.45, 0.0)), cfg.r_feature(0.32)), 0.05); // pin-point eyes far back in them
        f.add(ee(v(sx * 0.7, -2.0, 0.62), v(0.55, 0.3, 0.2)), 0.12); // the brow over each orbit
        f.add(ee(v(sx * 1.1, -1.2, -1.75), v(0.35, 0.65, 0.55)), 0.3); // the angle of the jaw
        f.add(ee(v(sx * 1.15, -1.6, -0.55), v(0.45, 0.4, 0.35)), 0.2); // cheekbones
        f.sub(ee(v(sx * 1.05, -1.3, -1.2), v(0.3, 0.5, 0.4)), 0.2); // hollow cheeks
        // backswept horns
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 0.9, -0.6, 1.7)),
            pp(v(sx * 2.1, 0.8, 2.4)),
            pp(v(sx * 1.7, 3.0, 1.6)),
            cfg.r_feature(0.7),
            cfg.r_feature(0.32),
            10,
            0.15,
        ));
    }
    f.sub(ee(v(0.0, -2.1, -0.55), v(0.22, 0.25, 0.3)), 0.08); // nasal hole
    f.add(ee(v(0.0, -1.75, -1.85), v(1.05, 0.75, 0.45)), 0.35); // a heavy, jutting jaw
    f.sub(ee(v(0.0, -2.15, -1.45), v(0.85, 0.35, 0.26)), 0.08);
    for [row, z0] in [[0.0, -1.25], [1.0, -1.68]] {
        for j in 0..7 {
            let x = -0.6 + 0.2 * j as f64;
            let (a, b) = if row == 0.0 {
                (pp(v(x, -2.02, z0)), pp(v(x, -2.14, z0 - 0.3)))
            } else {
                // the lower teeth jut forward with the jaw
                (pp(v(x * 1.05, -2.2, z0 - 0.1)), pp(v(x * 1.05, -2.32, z0 + 0.32)))
            };
            f.add(Cone(a, b, cfg.r_feature(0.18), cfg.r_feature(0.15)), 0.02);
        }
    }
    for j in 0..4 {
        // ridged crown
        let q = pp(v(0.0, -1.2 + 0.9 * j as f64, 2.2 - 0.05 * j as f64 * j as f64));
        f.add(Ellipsoid(q, v(0.25, 0.6, 0.35) * hs, rh), 0.15);
    }
    // ribs standing out of the chest and flanks, a ridge of vertebrae down the back
    let up = rc * v(0.0, 0.0, 1.0);
    let fwd = rc * v(0.0, -1.0, 0.0);
    for j in 0..6 {
        let c = pc(v(0.0, 0.2, 1.6 - 0.85 * j as f64));
        for sx in [-1.0, 1.0] {
            let arc = if sx > 0.0 { (0.25, 2.2) } else { (-2.2, -0.25) };
            let pts = pose::surface_ring(&f, c, up, fwd, 12, -0.05, 8.0, Some(arc));
            for i in 0..pts.len() - 1 {
                if (pts[i + 1] - pts[i]).len() < 2.0 {
                    f.add(Cone(pts[i], pts[i + 1], cfg.r_feature(0.36), cfg.r_feature(0.36)), 0.12);
                }
            }
        }
    }
    for j in 0..11 {
        let q = jt.chest + rc * (v(0.0, 0.3, 3.2 - 1.0 * j as f64) * s);
        if let Some(tp) = f.surface_point(q, (rc * v(0.0, 1.0, 0.1)).unit(), 8.0) {
            f.add(Ellipsoid(tp, v(0.55, 0.45, 0.4), M3::ID), 0.15);
        }
    }
    for sx in [-1.0, 1.0] {
        // collarbones and shoulder knobs
        f.add(Cone(pc(v(0.0, -1.6, 2.6)), pc(v(sx * 3.8, -0.6, 2.6)), cfg.r_feature(0.4), cfg.r_feature(0.45)), 0.2);
        f.add(Sphere(jt.sh[sx] + v(0.0, 0.0, 0.4), 0.75), 0.3);
    }
    // bony upper arms and thighs to match the ribcage: a shaft crest, condyle knobs and corded sinew
    for sx in [-1.0, 1.0] {
        for (a, b, rr) in [(jt.sh[sx], jt.elbow[sx], 0.42), (jt.hip[sx], jt.knee[sx], 0.5)] {
            let ax = (b - a).unit();
            let ref_ = (if ax[2].abs() < 0.95 { ax.cross(v(0.0, 0.0, 1.0)) } else { ax.cross(v(1.0, 0.0, 0.0)) }).unit();
            for ang in [0.0_f64, 1.5, 3.0, 4.4] {
                let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
                let p0 = f.surface_point(a + (b - a) * 0.14, d, 6.0);
                let pm = f.surface_point(a + (b - a) * 0.5, d, 6.0);
                let p1 = f.surface_point(a + (b - a) * 0.86, d, 6.0);
                let (Some(p0), Some(p1), Some(pm)) = (p0, p1, pm) else {
                    continue;
                };
                if ang == 0.0 {
                    // the crest of the bone shaft
                    f.add(Cone(p0, pm + d * 0.15, cfg.r_feature(rr), cfg.r_feature(rr * 0.9)), 0.2);
                    f.add(Cone(pm + d * 0.15, p1, cfg.r_feature(rr * 0.9), cfg.r_feature(rr)), 0.2);
                } else {
                    f.add(Cone(p0, pm - d * 0.05, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.15);
                    f.add(Cone(pm - d * 0.05, p1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.15);
                }
            }
            for side in [-1.0, 1.0] {
                // condyles at the joint end
                if let Some(q) = f.surface_point(b - ax * 0.9, ax.cross(ref_) * side, 6.0) {
                    f.add(Sphere(q, rr * 1.2), 0.2);
                }
            }
        }
    }
    // stringy sinew on the forearms and shins
    for sx in [-1.0, 1.0] {
        for [a, b] in [[jt.elbow[sx], jt.wrist[sx]], [jt.knee[sx], jt.ankle[sx]]] {
            for ang in [0.6_f64, 2.2] {
                let ax = (b - a).unit();
                let ref_ = ax.cross(v(0.0, 0.0, 1.0)).unit();
                let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
                let p0 = f.surface_point(a + (b - a) * 0.15, d, 5.0);
                let p1 = f.surface_point(a + (b - a) * 0.85, d, 5.0);
                if let (Some(p0), Some(p1)) = (p0, p1) {
                    f.add(Cone(p0, p1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.15);
                }
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    // a field of bones
    let mut gops = Vec::new();
    for (c, yaw, sc, jaw, pitch, dz, dk) in [
        ([-12.0, -10.0], 30.0, 1.0, true, -10.0, 0.9, None),
        ([13.0, 8.0], -60.0, 0.85, false, 25.0, 0.5, Some(7)),
        ([-14.0, 9.0], 120.0, 1.1, false, -35.0, 0.2, Some(11)),
        ([6.5, -15.5], 200.0, 0.75, true, 0.0, 0.7, None),
    ] {
        // varied, some half-buried
        gops.extend(parts::small_skull(cfg, v(c[0], c[1], zz(dz)), yaw, pitch, 0.0, sc, jaw, dk));
    }
    for j in 0..13 {
        // scattered vertebrae, five still in a short run
        let (c, yaw) = if j < 5 {
            (v(-3.0 + 1.25 * j as f64, 16.0 - 0.25 * j as f64, zz(0.55)), 80.0)
        } else {
            let ang = rng.uniform(0.0, 2.0 * PI);
            let rrr = rng.uniform(11.0, 19.0);
            let c = v(rrr * ang.cos(), rrr * ang.sin(), zz(0.5));
            (c, rng.uniform(0.0, 360.0))
        };
        let rv = rot(rng.uniform(-15.0, 15.0), rng.uniform(-15.0, 15.0), yaw);
        // the body spinous process
        gops.push(add(Cone(c - rv * v(0.4, 0.0, 0.0), c + rv * v(0.4, 0.0, 0.0), 0.62, 0.62), 0.15));
        gops.push(add(Cone(c + rv * v(0.0, 0.5, 0.1), c + rv * v(0.0, 1.5, 0.5), cfg.pick(0.36, 0.52), cfg.pick(0.3, 0.5)), 0.1));
        gops.push(add(
            Cone(c + rv * v(0.0, 0.45, 0.1), c + rv * v(0.0, 0.7, 1.2), cfg.pick(0.33, 0.52), cfg.pick(0.3, 0.5)),
            0.1,
        ));
        gops.push(add(
            Cone(c + rv * v(0.0, 0.45, 0.1), c + rv * v(0.0, 0.7, -1.0), cfg.pick(0.33, 0.52), cfg.pick(0.3, 0.5)),
            0.1,
        ));
    }
    for [a, b] in
        [[[-6.0, -17.0], [2.0, -15.0]], [[11.0, -12.0], [16.0, -4.0]], [[-18.0, -2.0], [-12.0, 2.0]], [[4.0, 14.0], [10.0, 18.0]]]
    {
        gops.extend(bones::bone(cfg, v(a[0], a[1], zz(0.5)), v(b[0], b[1], zz(0.5)), 0.7, 1.1));
    }
    for (c, a) in [([15.0_f64, -3.0_f64], 0.4_f64), ([-8.0, 15.0], 2.0)] {
        let rrrr = rot(90.0, 0.0, a.to_degrees());
        for j in 0..3 {
            gops.extend(bones::rib(
                cfg,
                v(c[0] + 1.2 * j as f64 * a.cos(), c[1] + 1.2 * j as f64 * a.sin(), zz(-1.4)),
                rrrr,
                2.6,
                0.2,
                2.9,
                0.45,
            ));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
