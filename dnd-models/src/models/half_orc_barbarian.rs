//! Half-Orc Barbarian (#25), Medium, 25 mm base: a muscular half-orc in a wide, aggressive stance (left foot
//! forward), a double-bitted greataxe raised overhead in both hands mid-swing: the left hand low near the butt,
//! the right hand above it, the haft rising over the right shoulder with the head poised to come down.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::fur::{LockFur, patch};
use crate::kits::orc;
use crate::kits::outfit::{AxeBlade, ShellCap, SideDrape};
use crate::kits::{biped, garb, outfit, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub const CRESCENT: [[f64; 2]; 15] = [
    [0.95, 0.6],
    [1.25, 1.6],
    [2.05, 2.85],
    [3.05, 4.1],
    [3.6, 4.85],
    [2.7, 5.2],
    [1.35, 5.4],
    [0.0, 5.45],
    [-1.35, 5.4],
    [-2.7, 5.2],
    [-3.6, 4.85],
    [-3.05, 4.1],
    [-2.05, 2.85],
    [-1.25, 1.6],
    [-0.95, 0.6],
];
/// Strand fur (realism pass): lock tiers along `flow`, streaked with fine hair strands, where the
/// capsules apply; elsewhere the surface is left as it is.
pub fn strand_fur(
    cfg: &Cfg,
    f: &mut Field,
    caps: &[(V3, V3, f64)],
    flow: V3,
    seed: u64,
    width: f64,
    length: f64,
    amp: f64,
    quiet: &[(V3, V3, f64)],
) {
    patch(f, &LockFur::plain(caps, flow, width, length, amp, seed).strands(cfg, seed, 0.8, 0.24), quiet, 0.7);
}

/// Scar cut as a groove of radius r along surface points hit by rays.
pub fn groove_scar(f: &mut Field, rays: &[(V3, V3)], r: f64) {
    let mut pts: Vec<V3> = Vec::new();
    for (p, _) in biped::rays_points(f, rays, 0.0, 6.0) {
        if pts.last().is_none_or(|&l| (p - l).len() < 2.2) {
            pts.push(p);
        }
    }
    if pts.len() >= 2 {
        biped::tube_even(f, &pts, r, 0.04, true);
    }
}

/// Haft from butt B to the eye centre T; two crescent blades along +-e, e being fwd_hint made
/// perpendicular to the haft. Returns e.
pub fn double_greataxe(cfg: &Cfg, f: &mut Field, bb: V3, tt: V3, fwd_hint: V3, seed: u64) -> V3 {
    let d = (tt - bb).unit();
    let e = fwd_hint.perp(d);
    let nrm = d.cross(e);
    let rh = cfg.r_haft(0.55);
    let ll = (tt - bb).len();
    biped::tube(f, &[bb, tt + d * 1.45], &[rh * 1.06, rh], 0.05, false); // haft
    f.add(Cone(tt + d * 1.4, tt + d * 1.65, rh * 0.95, rh * 0.75), 0.06); // haft end, proud of the eye
    f.add(Cone(bb - d * 0.15, bb + d * 0.9, rh + 0.2, rh + 0.16), 0.05); // iron ferrule
    f.add(Sphere(bb - d * 0.25, rh + 0.12), 0.1);
    for t in [0.25, 0.75] {
        f.add(Cone(bb + d * (0.9 * t - 0.06), bb + d * (0.9 * t + 0.06), rh + 0.26, rh + 0.26), 0.03);
    }
    let (u, vv, _) = frame(d, UP);
    let (t0, t1) = (0.1, 0.55); // one long spiral leather grip under both hands
    let n_turn = (t1 - t0) * ll / 0.42;
    let ts = linspace(t0, t1, (n_turn * 10.0) as usize + 2).collect::<Vec<_>>();
    let pts = ts
        .iter()
        .copied()
        .map(|t| {
            bb + (tt - bb) * t
                + (u * (2.0 * PI * n_turn * (t - t0) / (t1 - t0)).cos() + vv * (2.0 * PI * n_turn * (t - t0) / (t1 - t0)).sin())
                    * (rh + 0.02)
        })
        .collect::<Vec<_>>();
    biped::tube_even(f, &pts, cfg.r_feature(0.17), 0.04, false);
    for t in [t0, t1] {
        let p = bb + (tt - bb) * t;
        f.add(Cone(p - d * 0.12, p + d * 0.12, rh + 0.2, rh + 0.2), 0.04);
    }
    let mh = M3([e, nrm, d]);
    f.add(Cuboid(tt, v(0.9, 0.8, 1.45), 0.35, mh), 0.12); // oval socket
    for a in [-1.5, 1.4] {
        f.add(Cuboid(tt + d * a, v(0.98, 0.88, cfg.pick(0.3, 0.5)), 0.12, mh), 0.06); // forged lips
    }
    for s in [-1.0, 1.0] {
        // short riveted langets down the haft
        let (a0, a1) = (tt - d * 1.55 + nrm * s * rh * 0.9, tt - d * 3.0 + nrm * s * rh * 0.9);
        f.add(Cuboid((a0 + a1) / 2.0, v(0.36, cfg.pick(0.32, 0.55), 0.78), 0.12, M3([e, nrm * s, d])), 0.06);
        f.add(Sphere(a0 + (a1 - a0) * 0.6 + nrm * s * 0.25, cfg.r_feature(0.2)), 0.03);
    }
    let te = cfg.pick(0.62, 1.02);
    let mut rng = Rng::new(seed);
    for sg in [-1.0, 1.0] {
        let es = e * sg;
        f.add(
            AxeBlade::new(
                tt,
                d,
                es,
                d.cross(es),
                &CRESCENT,
                (cfg.pick(1.6, 1.75), cfg.pick(1.05, 1.25), 3.0),
                (te, 0.22),
                seed + u64::from(sg > 0.0),
            ),
            0.18,
        );
        for (a, b, r) in [(1.9 * sg, 5.25, 0.24), (-0.5 * sg, 5.47, 0.28), (-2.4 * sg, 5.12, 0.2)] {
            // nicks
            f.sub(Sphere(tt + d * a + es * (b + 0.12), r), 0.04);
        }
        if !cfg.fdm {
            // forge scale pits
            for _ in 0..6 {
                let (a, b) = (rng.uniform(-2.0, 2.0), rng.uniform(1.6, 3.8));
                f.sub(Sphere(tt + d * a + es * b + nrm * rng.choice(&[-1.0, 1.0]) * 0.78, 0.22), 0.05);
            }
        }
    }
    e
}

/// Leather strip spiralling round the forearm from the wrist toward the elbow, with a binding at each end.
pub fn forearm_wrap(cfg: &Cfg, f: &mut Field, el: V3, wr: V3, seed: f64, turns: f64) {
    let ax = (wr - el).unit();
    let u = ax.cross(v(0.3, 0.2, 1.0)).unit();
    let vv = ax.cross(u);
    let mut rays = Vec::new();
    for t in linspace(0.0, 1.0, (turns * 10.0) as usize + 1) {
        let a = 2.0 * PI * turns * t + seed;
        rays.push((wr + (el - wr) * (0.05 + 0.55 * t), u * a.cos() + vv * a.sin()));
    }
    let band = biped::rays_points(f, &rays, 0.0, 3.5);
    biped::strap(cfg, f, &band, 0.62, 0.28, 0.08, false, 0, 0.28);
    for t in [0.05, 0.62] {
        let c0 = wr + (el - wr) * t;
        let ring = biped::rays_points(
            f,
            &arange(0.0, 360.0, 30.0)
                .collect::<Vec<_>>()
                .into_iter()
                .map(f64::to_radians)
                .collect::<Vec<_>>()
                .into_iter()
                .map(|a| (c0, u * a.cos() + vv * a.sin()))
                .collect::<Vec<_>>(),
            0.0,
            3.5,
        );
        biped::strap(cfg, f, &ring, 0.5, 0.3, 0.08, true, 0, 0.28);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 25;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.112, 0.118));
    let z_at = |z: f64| hh + z + 1.8 * ((z - 2.4) / 12.6).max(0.0).min(1.0); // torso lifted over the straight-leg layout
    let g = hh + 0.05;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let lean = rot(8.0, 0.0, 0.0);
    // torso (the orc kit's muscle groups)
    // abdomen rib cage pelvis thick neck
    ops.push(add(Ellipsoid(v(0.0, -0.1, z_at(18.0)), v(3.1, 2.25, 2.7), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -0.35, z_at(22.4)), v(3.95, 2.65, 3.0), lean), 1.4));
    ops.push(add(Ellipsoid(v(0.0, 0.4, z_at(15.2)), v(3.3, 2.25, 2.2), M3::ID), 1.2));
    ops.push(add(Cone(v(0.0, 0.0, z_at(25.0)), v(0.0, -1.3, hh + 29.6), 1.8, 1.5), 0.8));
    for sx in [-1.0, 1.0] {
        // trapezius, shrugged upper back pecs, stretched up lats, stretched obliques
        ops.push(add(Cone(v(sx * 0.9, 0.6, z_at(27.2)), v(sx * 4.3, 0.0, z_at(25.9)), 1.45, 0.95), 0.9));
        ops.push(add(Ellipsoid(v(sx * 1.7, 1.7, z_at(23.8)), v(1.9, 0.9, 2.6), rot(0.0, sx * 14.0, 0.0)), 0.8));
        ops.push(add(Ellipsoid(v(sx * 2.0, -2.3, z_at(23.2)), v(2.15, 1.0, 1.6), rot(8.0, -sx * 14.0, 0.0)), 0.55));
        ops.push(add(Ellipsoid(v(sx * 3.3, 0.6, z_at(21.2)), v(1.25, 2.0, 3.3), rot(0.0, -sx * 16.0, 0.0)), 0.8));
        ops.push(add(Ellipsoid(v(sx * 2.7, -0.7, z_at(16.9)), v(1.1, 1.65, 1.6), M3::ID), 0.7));
        // sternocleidomastoids
        ops.push(add(Cone(v(sx * 0.9, -1.3, hh + 29.8), v(sx * 0.45, -1.95, z_at(25.5)), 0.45, 0.4), 0.3));
        for z in [20.2, 21.2, 22.2] {
            // serratus fingers
            det.push(add(
                Ellipsoid(
                    v(sx * 3.5, -1.25, z_at(z - (if sx > 0.0 { 0.4 } else { 0.0 }))),
                    v(0.35, 0.55, 0.36),
                    rot(0.0, 0.0, -sx * 35.0) * rot(25.0, 0.0, 0.0),
                ),
                0.2,
            ));
        }
        det.push(add(Ellipsoid(v(sx * 0.72, -2.15, z_at(17.4)), v(0.66, 0.38, 2.4), M3::ID), 0.35)); // rectus abdominis
        // scapulae, rotated up
        det.push(add(Ellipsoid(v(sx * 2.1, 1.0, z_at(24.6)), v(1.25, 0.45, 1.25), rot(0.0, sx * 30.0, 0.0)), 0.35));
        det.push(add(Ellipsoid(v(sx * 0.75, 1.75, z_at(19.0)), v(0.6, 0.55, 3.4), M3::ID), 0.4)); // erector spinae
        // lower border of the pecs
        det.push(sub(Cone(v(sx * 0.4, -3.1, z_at(21.8)), v(sx * 3.5, -2.3, z_at(21.9)), 0.16, 0.16), 0.12));
        det.push(sub(Cone(v(sx * 3.2, -1.5, z_at(16.5)), v(sx * 0.9, -2.8, z_at(13.7)), 0.15, 0.15), 0.12)); // inguinal line
    }
    for z in [16.55, 18.0, 19.45] {
        // tendinous intersections
        det.push(sub(Cone(v(-1.35, -2.82, z_at(z + 0.12)), v(1.35, -2.82, z_at(z - 0.12)), 0.13, 0.13), 0.1));
    }
    det.push(sub(Cone(v(0.0, -2.82, z_at(15.2)), v(0.0, -2.87, z_at(20.5)), 0.13, 0.13), 0.1)); // linea alba
    det.push(sub(Cone(v(0.0, -3.15, z_at(21.0)), v(0.0, -2.9, z_at(24.4)), 0.17, 0.17), 0.12)); // sternal furrow
    det.push(sub(Cone(v(0.0, 2.6, z_at(16.4)), v(0.0, 2.75, z_at(25.4)), 0.2, 0.2), 0.14)); // spinal furrow
    let head_c = v(0.0, -2.0, hh + 31.4);
    let head_r = rot(-6.0, 0.0, -8.0); // chin up a little, turned toward the swing
    let pp = |q: V3| head_c + head_r * q;
    let (hb, hd, _, _, hair) = orc::head_ops(cfg, head_c, head_r);
    ops.extend(hb);
    det.extend(hd);
    let (mut ears, mut rings) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        // shorter half-orc ears
        let (eo, er) = orc::ear_ops(
            cfg,
            pp(v(sx * 1.9, 0.0, 0.15)),
            pp(v(sx * 2.95, 0.85, 0.7)),
            head_r * v(sx * 0.4, -1.0, 0.25),
            if sx > 0.0 { 2 } else { 0 },
        );
        ears.extend(eo);
        rings.extend(er);
    }
    // legs: wide aggressive stance, left foot forward
    let legs = Pair([
        vec![v(-2.2, 0.4, z_at(15.0)), v(-4.8, 0.9, z_at(8.2)), v(-6.0, 2.4, z_at(2.4))],
        vec![v(2.2, 0.3, z_at(15.0)), v(4.7, -1.9, z_at(8.2)), v(6.0, -2.4, z_at(2.4))],
    ]);
    let mut boots = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = &legs[sx];
        ops.extend(biped::limb_ops(jt, &[2.0, 1.42, 1.0], 0.7, 1.04));
        let th_b = basis(jt[1] - jt[0], v(0.0, -1.0, 0.0));
        // quadriceps
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.5 + v(0.0, -0.55, 0.0), v(1.55, 1.4, 2.8), th_b), 0.7));
        // vastus medialis
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.68 + v(sx * 0.55, -0.6, 0.0), v(0.95, 0.9, 1.4), th_b), 0.45));
        // hamstrings
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.45 + v(0.0, 0.5, 0.0), v(1.55, 1.4, 2.6), th_b), 0.7));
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
        let (bo, bd, welt) = orc::boot_ops(jt[2], v(0.2 * sx, -1.0, 0.0), 1.15, g);
        ops.extend(bo);
        det.extend(bd);
        boots.push((jt[2], welt));
    }
    // arms raised, both hands on the haft above the head
    let hand = Pair([v(-0.8, -2.6, hh + 38.4), v(1.0, -3.0, hh + 37.0)]);
    let d = (hand[-1.0] - hand[1.0]).unit();
    let bb = hand[1.0] - d * 1.6;
    let tt = bb + d * 10.0;
    let rh = cfg.r_haft(0.55);
    let elbows = Pair([v(-4.4, -1.5, hh + 32.9), v(4.7, -2.1, hh + 31.8)]);
    let outs = Pair([v(-0.35, -1.0, 0.25), v(0.35, -1.0, 0.25)]);
    let (mut arms, mut grips) = (Pair([(V3::default(), V3::default(), V3::default()); 2]), Vec::new());
    for sx in [-1.0, 1.0] {
        let (hc, elbow) = (hand[sx], elbows[sx]);
        let o = outs[sx].perp(d);
        let wrist = hc + o * (rh + 0.85) + (elbow - hc).unit() * 1.15;
        let sh = v(sx * 4.8, -0.3, z_at(25.4));
        arms[sx] = (sh, elbow, wrist);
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
    hi[2] = hi[2].max(tt[2] + 7.5);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    let (n_a, n_b) = (Noise3::new(1.4, seed), Noise3::new(0.32, seed + 1));
    f.ripple(0.6, |p: V3| 0.03 * n_a.at(p) + 0.03 * (0.25 - n_b.at(p).abs()).max(0.0) / 0.25);
    f.apply_each(&ears);
    f.apply_each(&hair);
    for pts in &rings {
        biped::tube_even(&mut f, pts, cfg.r_feature(0.14), 0.03, false);
    }
    // queue bound at the nape
    let q0 = head_c + head_r * v(0.0, 2.35, 0.6);
    let qpath = vec![q0, q0 + v(0.0, 0.6, -0.9), q0 + v(0.1, 0.8, -2.1), q0 + v(0.25, 0.65, -3.3)];
    f.apply_each(&biped::rope_ops(&qpath, 0.42, 2.4));
    f.add(Cone(qpath[0], qpath[qpath.len() - 1], 0.38, cfg.r_feature(0.3)), 0.1);
    for [t, r] in [[0.35, 0.62], [0.95, 0.55]] {
        let p = qpath[0] + (qpath[1] - qpath[0]) * t;
        let ax = (qpath[1] - qpath[0]).unit();
        f.add(Cone(p - ax * 0.15, p + ax * 0.15, r, r), 0.04);
    }
    f.add(Cone(qpath[qpath.len() - 1], qpath[qpath.len() - 1] + v(0.05, -0.15, -0.7), 0.33, cfg.tip(0.18)), 0.08);
    // veins
    for sx in [-1.0, 1.0] {
        let (ss, ee, ww) = arms[sx];
        outfit::vein(
            cfg,
            &mut f,
            ee + (ww - ee) * 0.1,
            ww - ee,
            0.8 * (ww - ee).len(),
            [(if sx < 0.0 { -110.0 } else { 70.0_f64 }).to_radians(), 0.35],
            (seed as f64 + 3.0 + sx) as u64,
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
    // scars as 0.15 mm grooves: chest, right upper arm, left thigh
    groove_scar(
        &mut f,
        &[v(-0.65, -1.0, 0.42), v(-0.4, -1.0, 0.22), v(-0.15, -1.0, 0.06), v(0.1, -1.0, -0.1), v(0.35, -1.0, -0.26)]
            .into_iter()
            .map(|vv| (v(0.0, -0.5, z_at(22.2)), vv.unit()))
            .collect::<Vec<_>>(),
        0.15,
    );
    groove_scar(
        &mut f,
        &[v(0.4, -1.0, 0.3), v(0.58, -1.0, 0.15), v(0.75, -1.0, 0.0)]
            .into_iter()
            .map(|vv| (v(0.0, -0.5, z_at(20.6)), vv.unit()))
            .collect::<Vec<_>>(),
        0.15,
    );
    let (ss, ee, _) = arms[-1.0];
    groove_scar(
        &mut f,
        &[0.3, 0.42, 0.54, 0.66]
            .into_iter()
            .map(|t| (ss + (ee - ss) * t, v(-1.0, -0.7, -0.2 + 0.8 * (t - 0.3)).unit()))
            .collect::<Vec<_>>(),
        0.15,
    );
    let jt = &legs[1.0];
    groove_scar(
        &mut f,
        &[0.35, 0.45, 0.55, 0.65]
            .into_iter()
            .map(|t| (jt[0] + (jt[1] - jt[0]) * t, v(0.6, -1.0, 0.6 - 1.4 * (t - 0.35)).unit()))
            .collect::<Vec<_>>(),
        0.15,
    );
    // leather wraps on the forearms
    for sx in [-1.0, 1.0] {
        let (_, ee, ww) = arms[sx];
        forearm_wrap(cfg, &mut f, ee, ww, 1.3 + sx, 3.0);
    }
    // boots: welt stitching, crossed bindings, rolled cuff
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
                .collect::<Vec<_>>()
                .into_iter()
                .map(f64::to_radians)
                .collect::<Vec<_>>()
                .into_iter()
                .map(|q| (a + v(0.0, 0.0, 3.55), v(q.cos(), q.sin(), 0.0)))
                .collect::<Vec<_>>(),
            0.0,
            3.5,
        );
        let rc = cfg.pick(0.42, 0.6);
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
    // fur loincloth on a belt with a skull buckle
    let th = cfg.pick(1.0, 1.55);
    f.add(garb::Drape::new(0.0, (2.1, 2.6), (-2.95, -3.85), (z_at(16.6), z_at(9.2)), th, seed + 40, (2.2, 0.42, 0.4)), 0.12);
    f.add(garb::Drape::new(0.0, (2.4, 2.8), (3.1, 3.95), (z_at(16.6), z_at(9.6)), th, seed + 41, (2.5, 0.42, 1.7)), 0.12);
    for sx in [-1.0, 1.0] {
        f.add(
            SideDrape(
                sx,
                0.0,
                garb::Drape::new(
                    0.0,
                    (1.5, 1.9),
                    (2.95, 4.2),
                    (z_at(16.3), z_at(12.0)),
                    th,
                    (seed as f64 + 42.0 + sx) as u64,
                    (2.2, 0.3, 0.9 * sx),
                ),
            ),
            0.12,
        );
    }
    let caps = vec![
        (v(0.0, -3.4, z_at(15.8)), v(0.0, -3.8, z_at(9.6)), 2.9),
        (v(0.0, 3.5, z_at(15.8)), v(0.0, 3.9, z_at(10.0)), 3.1),
        (v(3.4, 0.0, z_at(15.8)), v(3.6, 0.0, z_at(12.4)), 2.2),
        (v(-3.4, 0.0, z_at(15.8)), v(-3.6, 0.0, z_at(12.4)), 2.2),
    ];

    strand_fur(
        cfg,
        &mut f,
        &caps,
        v(0.0, 0.0, -1.0),
        seed + 7,
        0.45,
        1.3,
        cfg.pick(0.17, 0.13),
        &[(v(-6.0, 0.0, z_at(9.0)), v(6.0, 0.0, z_at(9.0)), 1.2)],
    );
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 15.0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| (v(0.0, 0.3, z_at(16.5)), v(a.cos(), a.sin(), -0.05)))
            .collect::<Vec<_>>(),
        0.1,
        7.0,
    );
    biped::strap(cfg, &mut f, &belt, 1.35, 0.5, 0.08, true, 0, 0.28);
    f.apply_each(&parts::small_skull(cfg, v(0.0, -3.75, z_at(16.3)), 0.0, -5.0, 0.0, 0.5, false, None));
    // fur mantle over the left shoulder, a paw hanging on the chest, strap to the right hip
    let sm = v(3.9, -0.3, z_at(24.2));
    let tm = cfg.pick(1.0, 1.55);
    f.add(ShellCap(sm, 2.9, tm, v(0.35, 0.0, 1.0), 62.0), 0.25);
    f.add(ShellCap(sm + v(0.0, 0.3, -0.4), 3.2, tm, v(0.15, 0.85, 0.45), 48.0), 0.3); // hanging down the back
    f.add(ShellCap(sm + v(0.0, -0.2, -0.4), 3.2, tm, v(0.1, -0.9, 0.35), 42.0), 0.3); // and over the pec
    let paw0 = v(2.4, -3.35, z_at(21.4));
    let paw1 = v(2.2, -3.55, z_at(19.4));
    f.add(Cone(paw0 + v(0.2, 0.3, 0.9), paw1, 0.75, 0.62), 0.25); // foreleg of the pelt
    f.add(Ellipsoid(paw1 + v(0.0, -0.05, -0.35), v(0.85, 0.55, 0.6), M3::ID), 0.2); // paw
    for j in [-1.0, 0.0, 1.0] {
        // three claws
        let c0 = paw1 + v(0.42 * j, -0.25, -0.75);
        f.add(Cone(c0, c0 + v(0.05 * j, 0.25, -0.75), cfg.r_feature(0.26), cfg.tip(0.1)), 0.06);
    }
    let caps_m = vec![
        (sm + v(-0.6, 0.0, 1.2), sm + v(1.4, 0.0, 0.6), 3.4),
        (sm + v(-0.4, 1.8, -1.2), sm + v(-0.4, 2.4, -3.0), 2.4),
        (paw0, paw1, 1.0),
    ];
    strand_fur(cfg, &mut f, &caps_m, v(0.25, 0.0, -1.0), seed + 9, 0.42, 1.15, cfg.pick(0.17, 0.13), &[(head_c, head_c, 2.8)]);
    let mut rays = linspace(0.0, 1.0, 9)
        .map(|t| {
            (v(2.2, -0.6, z_at(23.6)) + (v(-3.4, -0.2, z_at(16.8)) - v(2.2, -0.6, z_at(23.6))) * t, v(0.0, -1.0, 0.25).unit())
        })
        .collect::<Vec<_>>();
    rays.extend(
        linspace(0.08, 1.0, 9)
            .map(|t| {
                (v(-3.4, -0.2, z_at(16.8)) + (v(2.4, 0.4, z_at(23.8)) - v(-3.4, -0.2, z_at(16.8))) * t, v(0.0, 1.0, 0.25).unit())
            })
            .collect::<Vec<_>>(),
    );
    let band = biped::rays_points(&f, &rays, 0.05, 15.0);
    biped::strap(cfg, &mut f, &band, 0.95, 0.4, 0.08, false, 0, 0.28);
    // greataxe and hands
    double_greataxe(cfg, &mut f, bb, tt, v(0.0, -1.0, 0.0), seed + 50);
    for (hc, o, elb) in grips.iter().copied() {
        let (hops, _) = outfit::clawed_grip(cfg, hc, d, o, rh, 225.0, 1.0);
        f.apply_each(&hops);
        let (u, vv, w) = frame(d, o);
        for kf in 0..(if cfg.fdm { 0 } else { 4 }) {
            // flat nails
            let z = (kf as f64 - 1.5) * 0.86;
            let ae = 225.0_f64.to_radians();
            let rr = rh + cfg.pick(0.42, 0.52) * 1.8;
            let nd = (vv * ae.cos() + u * ae.sin()).unit();
            let p = hc + w * z + nd * rr;
            f.add(Ellipsoid(p - nd * 0.1, v(0.3, 0.25, 0.32), M3([w, nd, w.cross(nd)])), 0.05);
        }
        let el_dir = (elb - hc).perp(d);
        for kf in 0..4 {
            // extensor tendons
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
