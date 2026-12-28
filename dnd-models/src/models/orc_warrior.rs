//! Orc Warrior (#60), Medium, 25 mm base: a scarred, heavily muscled orc in a wide stance, a greataxe held
//! diagonally across the body in both hands, the right hand low near the butt and the left high on the haft.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::common::arclen;
use crate::kits::orc;
use crate::kits::outfit::{AxeBlade, ShellCap, SideDrape};
use crate::kits::{biped, garb, outfit, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Three-strand plait along a polyline (second realism pass): three continuous helical strands of
/// radius ~0.45 r, 120 degrees apart, each drawn as a chain of short capsules so the queue reads as
/// plaited hair rather than a string of beads (biped.rope_ops is made of spheres). `pitch` is the
/// length of one full turn in units of r * 2.
fn plait_ops(cfg: &Cfg, pts: &[V3], r: f64, pitch: f64) -> Vec<Op> {
    let at = arclen(pts);
    let total = at[at.len() - 1];
    let n = ((total / (r * 0.3)) as usize).max(8);
    let rs = cfg.pick(0.48, 0.58) * r;
    let strand = |k: usize, i: usize| {
        let t = total * i as f64 / n as f64;
        let j = (at.partition_point(|&l| l <= t) - 1).min(pts.len() - 2);
        let q = pts[j] + (pts[j + 1] - pts[j]) * ((t - at[j]) / (at[j + 1] - at[j]));
        let (u, w, _) = frame(pts[j + 1] - pts[j], v(1.0, 0.0, 0.0));
        let a = 2.0 * PI * (t / (pitch * 2.0 * r) + k as f64 / 3.0);
        let rad = 0.55 * r * (1.0 - 0.25 * t / total) * (1.0 + 0.18 * (2.0 * a).cos()); // strands cross over and under
        q + (u * a.cos() + w * a.sin()) * rad
    };
    (0..3)
        .flat_map(|k| (0..n).map(move |i| (k, i)))
        .map(|(k, i)| add(Cone(strand(k, i), strand(k, i + 1), rs, rs), 0.03))
        .collect()
}

/// Haft from butt B to the eye centre T; bearded blade toward the figure's left, in the plane of the
/// haft and +x; squared poll behind.
fn greataxe(cfg: &Cfg, f: &mut Field, bb: V3, tt: V3, seed: u64) {
    let d = (tt - bb).unit();
    let e = (v(1.0, 0.0, 0.0) - d * d[0]).unit();
    let nrm = d.cross(e);
    let rh = cfg.r_haft(0.55);
    let ll = (tt - bb).len();
    biped::tube(f, &[bb, tt + d * 1.45], &[rh * 1.06, rh], 0.05, false); // haft
    f.add(Cone(tt + d * 1.4, tt + d * 1.6, rh * 0.95, rh * 0.8), 0.06); // haft end, proud of the eye
    f.add(Cone(bb - d * 0.15, bb + d * 0.9, rh + 0.2, rh + 0.16), 0.05); // iron ferrule
    f.add(Sphere(bb - d * 0.25, rh + 0.12), 0.1);
    for t in [0.25, 0.75] {
        f.add(Cone(bb + d * (0.9 * t - 0.06), bb + d * (0.9 * t + 0.06), rh + 0.26, rh + 0.26), 0.03);
    }
    let (u, vv, _) = frame(d, UP);
    for [t0, t1] in [[0.08, 0.33], [0.47, 0.7]] {
        // spiral leather grip wraps
        let n_turn = (t1 - t0) * ll / 0.42;
        let ts = linspace(t0, t1, (n_turn * 10.0) as usize + 2).collect::<Vec<_>>();
        let pts = ts
            .iter()
            .copied()
            .map(|t| {
                bb + (tt - bb) * t
                    + (u * (2.0 * PI * n_turn * (t - t0) / (t1 - t0)).cos()
                        + vv * (2.0 * PI * n_turn * (t - t0) / (t1 - t0)).sin())
                        * (rh + 0.02)
            })
            .collect::<Vec<_>>();
        biped::tube_even(f, &pts, cfg.r_feature(0.17), 0.04, false);
        for t in [t0, t1] {
            // binding at each end
            let p = bb + (tt - bb) * t;
            f.add(Cone(p - d * 0.12, p + d * 0.12, rh + 0.2, rh + 0.2), 0.04);
        }
    }
    // socket, lips and langets
    let mh = M3([e, nrm, d]);
    f.add(Cuboid(tt - d * 0.15, v(0.95, 0.78, 1.35), 0.35, mh), 0.12); // eye: an oval socket drawn out along the haft
    for a in [-1.45, 1.15] {
        f.add(Cuboid(tt + d * a, v(1.02, 0.85, cfg.pick(0.3, 0.5)), 0.12, mh), 0.06); // forged lips
    }
    for s in [-1.0, 1.0] {
        let (a0, a1) = (tt - d * 1.5 + nrm * s * rh * 0.9, tt - d * 4.2 + nrm * s * rh * 0.9);
        f.add(Cuboid((a0 + a1) / 2.0, v(0.38, cfg.pick(0.32, 0.55), 1.35), 0.12, M3([e, nrm * s, d])), 0.06);
        for t in [0.35, 0.85] {
            f.add(Sphere(a0 + (a1 - a0) * t + nrm * s * 0.25, cfg.r_feature(0.2)), 0.03);
        }
    }
    let n_l = 5; // rawhide lashing below the langets, wound on a slant
    let pts = linspace(0.0, 1.0, n_l * 10 + 1)
        .map(|t| {
            tt - d * (4.3 + 1.5 * t)
                + (u * (2.0 * PI * n_l as f64 * t).cos() + vv * (2.0 * PI * n_l as f64 * t).sin()) * (rh + 0.04)
        })
        .collect::<Vec<_>>();
    biped::tube_even(f, &pts, cfg.r_feature(0.19), 0.04, false);
    // squared hammer poll behind the eye
    f.add(Cuboid(tt - e * 1.2, v(0.5, 0.62, 0.62), 0.16, mh), 0.15); // squared hammer poll
    f.add(Cuboid(tt - e * 1.62, v(cfg.pick(0.3, 0.5), 0.68, 0.68), 0.1, mh), 0.05); // its mushroomed striking face
    // bearded blade
    // top horn, crescent edge, hooked beard and the hollow throat back to the haft
    let beard = [
        [1.25, 0.6],
        [1.45, 1.6],
        [1.95, 2.7],
        [2.75, 3.85],
        [3.55, 4.75],
        [3.3, 5.15],
        [2.3, 5.45],
        [0.9, 5.65],
        [-0.7, 5.65],
        [-2.1, 5.45],
        [-3.4, 5.0],
        [-4.4, 4.3],
        [-4.95, 3.55],
        [-4.43, 3.06],
        [-3.73, 2.72],
        [-3.16, 2.2],
        [-2.74, 1.54],
        [-2.53, 0.79],
        [-2.4, 0.6],
    ];
    let te = cfg.pick(0.62, 1.02);
    f.add(AxeBlade::new(tt, d, e, nrm, &beard, (cfg.pick(1.6, 1.75), cfg.pick(1.05, 1.25), 3.2), (te, 0.22), seed), 0.18);
    for (a, b, r) in [(2.0, 5.4, 0.24), (-0.4, 5.66, 0.3), (-2.4, 5.36, 0.2), (-4.0, 4.6, 0.22)] {
        // nicks in the edge
        f.sub(Sphere(tt + d * a + e * (b + 0.12), r), 0.04);
    }
    if !cfg.fdm {
        // forge scale: a few shallow pits on both faces
        let mut rng = Rng::new(seed);
        for _ in 0..10 {
            let (a, b) = (rng.uniform(-2.5, 1.8), rng.uniform(1.6, 4.2));
            let s = rng.choice(&[-1.0, 1.0]);
            f.sub(Sphere(tt + d * a + e * b + nrm * s * 0.78, 0.22), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 60;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.112, 0.118));
    // the torso is lifted 1.8 mm over a straight-legged layout: the shift ramps from the ankles to the hips
    let z_at = |z: f64| hh + z + 1.8 * ((z - 2.4) / 12.6).max(0.0).min(1.0);
    let g = hh + 0.05;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let lean = rot(8.0, 0.0, 0.0);
    // torso
    // abdomen rib cage pelvis thick neck
    ops.push(add(Ellipsoid(v(0.0, -0.1, z_at(18.0)), v(3.2, 2.3, 2.7), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -0.35, z_at(22.4)), v(4.1, 2.7, 3.0), lean), 1.4));
    ops.push(add(Ellipsoid(v(0.0, 0.4, z_at(15.2)), v(3.4, 2.3, 2.2), M3::ID), 1.2));
    ops.push(add(Cone(v(0.0, 0.0, z_at(25.0)), v(0.0, -1.3, hh + 29.6), 1.85, 1.55), 0.8));
    for sx in [-1.0, 1.0] {
        // trapezius slope upper back pectorals lats obliques
        ops.push(add(Cone(v(sx * 0.9, 0.6, z_at(27.2)), v(sx * 4.4, 0.0, z_at(25.3)), 1.45, 0.9), 0.9));
        ops.push(add(Ellipsoid(v(sx * 1.7, 1.7, z_at(23.8)), v(1.9, 0.9, 2.6), rot(0.0, sx * 14.0, 0.0)), 0.8));
        ops.push(add(Ellipsoid(v(sx * 2.05, -2.35, z_at(23.0)), v(2.2, 1.0, 1.55), rot(8.0, -sx * 8.0, 0.0)), 0.55));
        ops.push(add(Ellipsoid(v(sx * 3.3, 0.6, z_at(20.8)), v(1.2, 2.0, 3.0), rot(0.0, -sx * 12.0, 0.0)), 0.8));
        ops.push(add(Ellipsoid(v(sx * 2.75, -0.7, z_at(16.9)), v(1.15, 1.7, 1.6), M3::ID), 0.7));
        // sternocleidomastoids
        ops.push(add(Cone(v(sx * 0.9, -1.3, hh + 29.8), v(sx * 0.45, -1.95, z_at(25.5)), 0.45, 0.4), 0.3));
        for z in [20.2, 21.2, 22.2] {
            // serratus fingers on the ribs
            det.push(add(
                Ellipsoid(
                    v(sx * 3.55, -1.25, z_at(z - (if sx > 0.0 { 0.4 } else { 0.0 }))),
                    v(0.35, 0.55, 0.36),
                    rot(0.0, 0.0, -sx * 35.0) * rot(25.0, 0.0, 0.0),
                ),
                0.2,
            ));
        }
        det.push(add(Ellipsoid(v(sx * 0.72, -2.18, z_at(17.4)), v(0.68, 0.38, 2.4), M3::ID), 0.35)); // rectus abdominis
        det.push(add(Ellipsoid(v(sx * 2.1, 1.0, z_at(24.6)), v(1.25, 0.45, 1.25), rot(0.0, sx * 18.0, 0.0)), 0.35)); // scapulae
        det.push(add(Ellipsoid(v(sx * 0.75, 1.75, z_at(19.0)), v(0.6, 0.55, 3.4), M3::ID), 0.4)); // erector spinae
        // lower border of the pecs
        det.push(sub(Cone(v(sx * 0.4, -3.15, z_at(21.6)), v(sx * 3.6, -2.3, z_at(21.4)), 0.16, 0.16), 0.12));
        det.push(sub(Cone(v(sx * 3.2, -1.5, z_at(16.5)), v(sx * 0.9, -2.8, z_at(13.7)), 0.15, 0.15), 0.12)); // inguinal line
    }
    for z in [16.55, 18.0, 19.45] {
        // tendinous intersections of the abs
        det.push(sub(Cone(v(-1.35, -2.85, z_at(z + 0.12)), v(1.35, -2.85, z_at(z - 0.12)), 0.13, 0.13), 0.1));
    }
    det.push(sub(Cone(v(0.0, -2.85, z_at(15.2)), v(0.0, -2.9, z_at(20.5)), 0.13, 0.13), 0.1)); // linea alba
    det.push(sub(Cone(v(0.0, -3.2, z_at(21.0)), v(0.0, -2.9, z_at(24.4)), 0.17, 0.17), 0.12)); // sternal furrow
    det.push(sub(Cone(v(0.0, 2.6, z_at(16.4)), v(0.0, 2.75, z_at(25.4)), 0.2, 0.2), 0.14)); // spinal furrow
    let head_c = v(0.0, -2.0, hh + 31.55);
    let head_r = rot(4.0, 0.0, 0.0);
    let (hb, hd, ears, rings, hair) = orc::head_ops(cfg, head_c, head_r);
    ops.extend(hb);
    det.extend(hd);
    // legs, wide stance, left foot forward
    let legs = Pair([
        vec![v(-2.2, 0.4, z_at(15.0)), v(-4.7, 0.2, z_at(8.2)), v(-6.1, 1.1, z_at(2.4))],
        vec![v(2.2, 0.3, z_at(15.0)), v(4.6, -1.3, z_at(8.2)), v(6.0, -1.2, z_at(2.4))],
    ]);
    let mut boots = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = &legs[sx];
        ops.extend(biped::limb_ops(jt, &[2.05, 1.45, 1.0], 0.7, 1.04));
        let th_b = basis(jt[1] - jt[0], v(0.0, -1.0, 0.0));
        // quadriceps
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.5 + v(0.0, -0.55, 0.0), v(1.6, 1.4, 2.8), th_b), 0.7));
        // vastus medialis
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.68 + v(sx * 0.55, -0.6, 0.0), v(0.95, 0.9, 1.4), th_b), 0.45));
        // hamstrings
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.45 + v(0.0, 0.5, 0.0), v(1.6, 1.4, 2.6), th_b), 0.7));
        ops.push(add(Ellipsoid(jt[1] + v(0.0, -0.85, -0.25), v(0.65, 0.45, 0.6), M3::ID), 0.3)); // kneecap
        // calf
        ops.push(add(
            Ellipsoid(
                jt[1] + (jt[2] - jt[1]) * 0.3 + v(0.0, 0.55, 0.0),
                v(1.3, 1.3, 1.9),
                basis(jt[2] - jt[1], v(0.0, -1.0, 0.0)),
            ),
            0.55,
        ));
        let (bo, bd, welt) = orc::boot_ops(jt[2], v(0.15 * sx, -1.0, 0.0), 1.2, g);
        ops.extend(bo);
        det.extend(bd);
        boots.push((jt[2], welt));
    }
    // arms and hands on the greataxe
    let bb = v(-5.2, -5.5, z_at(12.0));
    let tt = v(5.0, -4.6, z_at(35.0));
    let rh = cfg.r_haft(0.55);
    let d = (tt - bb).unit();
    let hands = Pair([
        (bb + (tt - bb) * 0.205, v(-6.4, -1.6, z_at(18.6)), v(-0.35, -1.0, -0.1)),
        (bb + (tt - bb) * 0.585, v(4.8, -4.4, z_at(20.4)), v(0.3, -1.0, 0.25)),
    ]);
    let (mut arms, mut grips) = (Pair([[V3::default(); 3]; 2]), Vec::new());
    for sx in [-1.0, 1.0] {
        let (hc, elbow, out) = hands[sx];
        let o = (out - d * out.dot(d)).unit();
        let wrist = hc + o * (rh + 0.85) + (elbow - hc).unit() * 1.15;
        let sh = v(sx * 4.85, -0.3, z_at(24.2));
        arms[sx] = [sh, elbow, wrist];
        ops.extend(orc::arm_ops(sh, elbow, wrist));
        grips.push((hc, o, elbow));
    }
    // field
    let (lo, mut hi) = {
        let (lo, hi) = ops_bounds(&ops);
        {
            let (lo, hi) = (lo - V3::splat(2.0), hi + V3::splat(2.0));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    hi[2] = hi[2].max(z_at(38.5));
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    // skin: low lumps and fine pores
    let (n_a, n_b) = (Noise3::new(1.4, seed), Noise3::new(0.32, seed + 1));
    f.ripple(0.6, |p: V3| 0.03 * n_a.at(p) + 0.035 * (0.25 - n_b.at(p).abs()).max(0.0) / 0.25);
    f.apply_each(&ears);
    f.apply_each(&hair);
    for pts in &rings {
        // iron rings through the left ear
        biped::tube_even(&mut f, pts, cfg.r_feature(0.14), 0.03, false);
    }
    // queue of hair bound at the nape, hanging onto the upper back
    let q0 = head_c + head_r * v(0.0, 2.35, 0.6);
    let qpath = vec![q0, q0 + v(0.0, 0.55, -0.9), q0 + v(0.0, 0.75, -2.1), q0 + v(0.15, 0.6, -3.4)];
    f.apply_each(&plait_ops(cfg, &qpath, 0.42, 1.5)); // three-strand plait of continuous tubes (were beads)
    f.add(Cone(qpath[0], qpath[qpath.len() - 1], 0.38, cfg.r_feature(0.3)), 0.1); // core of the braid
    for [t, r] in [[0.35, 0.62], [0.95, 0.55]] {
        // leather bindings
        let p = qpath[0] + (qpath[1] - qpath[0]) * t;
        let ax = (qpath[1] - qpath[0]).unit();
        f.add(Cone(p - ax * 0.15, p + ax * 0.15, r, r), 0.04);
    }
    // tuft at the end
    f.add(Cone(qpath[qpath.len() - 1], qpath[qpath.len() - 1] + v(0.05, -0.15, -0.7), 0.33, cfg.tip(0.18)), 0.08);
    // veins on the forearms and biceps
    for sx in [-1.0, 1.0] {
        let [ss, ee, ww] = arms[sx];
        outfit::vein(
            cfg,
            &mut f,
            ee + (ww - ee) * 0.1,
            ww - ee,
            0.8 * (ww - ee).len(),
            [(if sx < 0.0 { -110.0_f64 } else { 70.0 }).to_radians(), 0.35],
            (seed as f64 + 3.0 + sx) as u64,
            0.13,
        );
        outfit::vein(
            cfg,
            &mut f,
            ee + (ww - ee) * 0.05,
            ww - ee,
            0.7 * (ww - ee).len(),
            [(if sx < 0.0 { -160.0_f64 } else { 20.0 }).to_radians(), 0.3],
            (seed as f64 + 5.0 + sx) as u64,
            0.13,
        );
        outfit::vein(
            cfg,
            &mut f,
            ss + (ee - ss) * 0.35,
            ee - ss,
            0.5 * (ee - ss).len(),
            [90.0_f64.to_radians(), 0.25],
            (seed as f64 + 7.0 + sx) as u64,
            0.12,
        );
    }
    // scars: across the chest, the right upper arm and the right thigh
    outfit::scar(
        cfg,
        &mut f,
        &[
            v(-0.7, -1.0, 0.45),
            v(-0.45, -1.0, 0.25),
            v(-0.2, -1.0, 0.08),
            v(0.05, -1.0, -0.07),
            v(0.3, -1.0, -0.22),
            v(0.5, -1.0, -0.38),
        ]
        .into_iter()
        .map(|vv| (v(0.0, -0.5, z_at(22.4)), vv.unit()))
        .collect::<Vec<_>>(),
        0.13,
        true,
    );
    outfit::scar(
        cfg,
        &mut f,
        &[v(0.45, -1.0, 0.3), v(0.62, -1.0, 0.15), v(0.8, -1.0, 0.0)]
            .into_iter()
            .map(|vv| (v(0.0, -0.5, z_at(21.0)), vv.unit()))
            .collect::<Vec<_>>(),
        0.11,
        true,
    );
    for (sx, a, b, ts) in [
        (-1.0, arms[-1.0][0], arms[-1.0][1], [0.35, 0.45, 0.55, 0.65]),
        (-1.0, legs[-1.0][0], legs[-1.0][1], [0.58, 0.67, 0.76, 0.85]),
    ] {
        outfit::scar(
            cfg,
            &mut f,
            &ts.iter().copied().map(|t| (a + (b - a) * t, v(sx, -1.0, 0.7 - 1.2 * (t - ts[0]) / 0.3).unit())).collect::<Vec<_>>(),
            0.13,
            true,
        );
    }
    // hide bracers with laces
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        let (el, wr) = (jt[1], jt[2]);
        let ax = (wr - el).unit();
        for t in [0.5, 0.85] {
            let c0 = el + (wr - el) * t;
            let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
            let vv = ax.cross(u);
            let ring = biped::rays_points(
                &f,
                &arange(0.0, 360.0, 30.0).map(f64::to_radians).map(|a| (c0, u * a.cos() + vv * a.sin())).collect::<Vec<_>>(),
                0.0,
                3.5,
            );
            biped::strap(cfg, &mut f, &ring, if t < 0.6 { 0.85 } else { 0.7 }, 0.35, 0.08, true, 0, 0.28);
        }
        let rays = linspace(0.55, 0.82, 4)
            .map(|t| (el + (wr - el) * t, (ax.cross(v(0.0, 0.0, 1.0)) * -sx + v(0.0, -0.3, 0.6)).unit()))
            .collect::<Vec<_>>();
        for (q, nq) in biped::rays_points(&f, &rays, 0.15, 3.5) {
            // cross laces
            f.add(Cone(q - ax.cross(nq) * 0.45, q + ax.cross(nq) * 0.45, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.04);
        }
    }
    // boots: welt stitching, crossed binding straps spiralling up the shin, rolled cuff
    for (a, welt) in boots {
        if !cfg.fdm {
            for p in welt {
                f.sub(Sphere(p, 0.1), 0.02);
            }
        }
        for s in [-1.0, 1.0] {
            let mut rays = Vec::new();
            for t in linspace(0.0, 1.0, 13) {
                let ang = (s * 540.0 * t + (if s > 0.0 { 0.0 } else { 180.0 })).to_radians();
                rays.push((a + v(0.0, 0.0, 0.1 + 3.0 * t), v(ang.cos(), ang.sin(), 0.0)));
            }
            let band = biped::rays_points(&f, &rays, 0.0, 3.5);
            biped::strap(cfg, &mut f, &band, 0.5, 0.3, 0.08, false, 0, 0.28);
        }
        let ring = biped::rays_points(
            &f,
            &arange(0.0, 360.0, 30.0)
                .map(f64::to_radians)
                .map(|q| (a + v(0.0, 0.0, 3.55), v(q.cos(), q.sin(), 0.0)))
                .collect::<Vec<_>>(),
            0.0,
            3.5,
        );
        let rc = cfg.pick(0.42, 0.6);
        // rolled cuff
        biped::tube_even(
            &mut f,
            &[
                ring.iter().copied().map(|(p, nn)| p + nn * (0.4 - rc)).collect::<Vec<_>>(),
                vec![ring[0].0 + ring[0].1 * (0.4 - rc)],
            ]
            .concat(),
            rc,
            0.12,
            false,
        );
    }
    // belt, loincloth and skulls
    let th = cfg.pick(0.95, 1.15);
    // front
    f.add(garb::Drape::new(0.0, (2.0, 2.45), (-2.95, -3.75), (z_at(16.6), z_at(8.8)), th, seed + 40, (2.4, 0.38, 0.4)), 0.12);
    // back
    f.add(garb::Drape::new(0.0, (2.3, 2.7), (3.1, 3.85), (z_at(16.6), z_at(9.4)), th, seed + 41, (2.7, 0.4, 1.7)), 0.12);
    for sx in [-1.0, 1.0] {
        // shorter side flaps over the hips
        f.add(
            SideDrape(
                sx,
                0.0,
                garb::Drape::new(
                    0.0,
                    (1.5, 1.9),
                    (2.95, 4.2),
                    (z_at(16.3), z_at(11.8)),
                    th,
                    (seed as f64 + 42.0 + sx) as u64,
                    (2.2, 0.3, 0.9 * sx),
                ),
            ),
            0.12,
        );
    }
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 15.0)
            .map(f64::to_radians)
            .map(|a| (v(0.0, 0.3, z_at(16.4)), v(a.cos(), a.sin(), -0.05)))
            .collect::<Vec<_>>(),
        0.1,
        7.0,
    );
    biped::strap(cfg, &mut f, &belt, 1.35, 0.5, 0.08, true, 0, 0.28);
    let mut trophies = Vec::new();
    trophies.extend(parts::small_skull(cfg, v(0.0, -3.75, z_at(16.2)), 0.0, -5.0, 0.0, 0.5, false, None)); // skull buckle
    trophies.extend(parts::small_skull(cfg, v(4.25, -2.3, z_at(13.4)), -35.0, -10.0, 0.0, 0.42, true, None));
    trophies.extend(parts::small_skull(cfg, v(-4.15, 2.4, z_at(13.4)), 180.0 + 30.0, -10.0, 0.0, 0.42, true, None));
    for [a, b] in [[v(3.75, -2.4, z_at(16.2)), v(4.25, -2.3, z_at(14.2))], [v(-3.7, 2.4, z_at(16.2)), v(-4.15, 2.4, z_at(14.2))]]
    {
        trophies.push(add(Cone(a, b, cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.12));
    }
    f.apply_each(&trophies);
    // spiked pauldron on the left shoulder and its strap across the chest
    let ss = v(5.0, -0.3, z_at(24.6));
    let tl = cfg.pick(0.8, 1.1);
    f.add(Sphere(ss, 2.35), 0.6); // padding under the lames
    for (rrr, aa, al) in [(2.75, v(0.4, 0.0, 1.0), 44.0), (2.95, v(1.0, 0.0, 0.6), 36.0), (3.15, v(1.0, 0.0, -0.05), 32.0)] {
        f.add(ShellCap(ss, rrr, tl, aa, al), 0.08);
        let _u = aa.unit().cross(v(0.0, 1.0, 0.0)).unit();
        for s in [-1.0, 1.0] {
            // rivets along the lower rim
            let q = ss
                + (aa.unit() * (al - 8.0).to_radians().cos() + v(0.0, s, 0.0) * (al - 8.0).to_radians().sin()).unit()
                    * (rrr + tl * 0.5);
            f.add(Sphere(q, cfg.r_feature(0.22)), 0.03);
        }
    }
    for dv in [v(0.25, -0.45, 1.0), v(0.45, 0.25, 1.0), v(0.85, -0.1, 0.75)] {
        // spikes
        let dd = dv.unit();
        let q = ss + dd * 3.0;
        f.add(Cone(q - dd * 0.3, q + dd * 2.0, 0.55, cfg.tip(0.15)), 0.1);
    }
    let mut rays = linspace(0.0, 1.0, 9)
        .map(|t| {
            (v(4.0, -0.6, z_at(25.2)) + (v(-3.2, -0.3, z_at(19.6)) - v(4.0, -0.6, z_at(25.2))) * t, v(0.0, -1.0, 0.2).unit())
        })
        .collect::<Vec<_>>();
    rays.extend(
        linspace(0.05, 1.0, 9)
            .map(|t| {
                (v(-3.2, -0.3, z_at(19.6)) + (v(3.8, 0.4, z_at(25.4)) - v(-3.2, -0.3, z_at(19.6))) * t, v(0.0, 1.0, 0.2).unit())
            })
            .collect::<Vec<_>>(),
    );
    let band = biped::rays_points(&f, &rays, 0.05, 15.0);
    biped::strap(cfg, &mut f, &band, 1.05, 0.4, 0.08, false, 1, 0.28);
    // greataxe and hands
    greataxe(cfg, &mut f, bb, tt, seed + 50);
    for (hc, o, elb) in grips.iter().copied() {
        let (hops, _) = outfit::clawed_grip(cfg, hc, d, o, rh, 225.0, 1.0);
        f.apply_each(&hops);
        let (u, vv, w) = frame(d, o);
        for kf in 0..(if cfg.fdm { 0 } else { 4 }) {
            // flat nails at the fingertips
            let z = (kf as f64 - 1.5) * 0.86;
            let ae = 225.0_f64.to_radians();
            let rr = rh + cfg.pick(0.42, 0.52) * 1.8;
            let p = hc + w * z + (vv * ae.cos() + u * ae.sin()) * rr;
            f.add(
                Ellipsoid(
                    p - (vv * ae.cos() + u * ae.sin()).unit() * 0.1,
                    v(0.3, 0.25, 0.32),
                    M3([w, (vv * ae.cos() + u * ae.sin()).unit(), w.cross((vv * ae.cos() + u * ae.sin()).unit())]),
                ),
                0.05,
            );
        }
        let el_dir = (elb - hc).perp(d);
        for kf in 0..4 {
            // extensor tendons over the back of the hand, wrist to knuckle
            let z = (kf as f64 - 1.5) * 0.86;
            let kn = hc + w * z + (vv * (-35.0_f64).to_radians().cos() + u * (-35.0_f64).to_radians().sin()) * (rh + 0.6);
            f.add(
                Cone(
                    hc + vv * (rh + 1.35) + w * z * 0.55 + el_dir * 0.9,
                    kn + vv * 0.35,
                    cfg.r_feature(0.15),
                    cfg.r_feature(0.15),
                ),
                0.15,
            );
        }
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let cz = head_c + head_r * orc::CRANIUM.0;
    let ext = (0..3).map(|i| (head_r.0[i][2] * orc::CRANIUM.1[i]).powi(2)).sum::<f64>().sqrt();
    let head_top = cz[2] + ext - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
