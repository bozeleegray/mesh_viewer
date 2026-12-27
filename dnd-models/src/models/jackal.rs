//! Jackal, Small, 25 mm base: a lean golden jackal trotting across dry ground, head up and turned to
//! its right, ears pricked, jaws parted mid-yip, the left fore paw lifted.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, rot, v};
use crate::kits::bones;
use crate::kits::fur::{LockFur, fur_pass, surface_details};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::wolf::{foreleg_ops, hindleg_ops, lerp};
use crate::kits::quadruped::Stance;
use crate::kits::wolf::{carcass, head_ops, long_bone, paw_ops};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn skeleton(hh: f64) -> Stance {
    let g = hh + 0.15;
    Stance {
        head: v(-0.7, -7.0, g + 13.0),
        head_r: rot(-8.0, 0.0, -18.0),
        // long thin legs; hips as high as the shoulders; the left fore paw lifted
        rf: [v(-1.35, -3.6, g + 10.6), v(-1.45, -2.9, g + 7.2), v(-1.5, -4.0, g + 2.7), v(-1.55, -4.3, g + 1.2)],
        lf: [v(1.35, -3.6, g + 10.6), v(1.5, -3.0, g + 7.4), v(1.6, -5.6, g + 6.0), v(1.65, -6.4, g + 5.0)],
        lh: [v(1.2, 4.3, g + 10.0), v(1.4, 3.3, g + 6.6), v(1.4, 5.6, g + 3.4), v(1.4, 5.2, g + 0.85)],
        rh: [v(-1.2, 4.3, g + 10.0), v(-1.4, 3.1, g + 6.5), v(-1.4, 5.4, g + 3.2), v(-1.4, 5.0, g + 0.85)],
    }
}

/// Large, upright, pointed jackal ears pricked forward and angled a little out: a tapering blade
/// with a rounded back and rim (large edge radius), cupped forward with a rim left round the cup and
/// an inner ridge.
fn ear_ops(cfg: &Cfg, c: V3, rr: M3, s: f64) -> Vec<Op> {
    let pp = |q: V3| c + rr * q * s;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = pp(v(sx * 0.82, 0.45, 0.95));
        let tip = pp(v(sx * 1.45, 0.3, 3.1));
        let opening = rr * v(sx * 0.3, -1.0, 0.15).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.7, 1.1);
        // broad based, softly pointed
        ops.push(add(FlatCone::new(b0, tip, 0.85 * s, 0.16 * s, t, side).rounded(0.48 * t), 0.3 * s));
        ops.push(add(Ellipsoid(b0 + rr * v(0.0, 0.15, -0.2) * s, v(0.7, 0.6, 0.5) * s, rr), 0.25 * s));
        let cut = opening * (t * 0.5 + 0.1 * s);
        ops.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.55 * s, 0.1 * s, 0.6 * s, side),
            0.15 * s,
        ));
        let ax = (tip - b0).unit();
        let q0 = b0 + ax * 0.2 * s + opening * 0.12 * s;
        // inner ridge
        ops.extend(bones::bezier_tube(
            q0,
            q0 + ax * 0.5 * s + opening * 0.02 * s,
            q0 + ax * 0.95 * s,
            cfg.r_feature(0.17),
            cfg.r_feature(0.14),
            5,
            0.05,
        ));
        if !cfg.fdm {
            // tufts of pale fur inside the cup, from its base
            let sd = side.unit();
            for o in [-0.2, 0.2] {
                let f0 = b0 + ax * 0.15 * s + opening * 0.15 * s + sd * o * s;
                ops.push(add(
                    Cone(f0, f0 + ax * 0.5 * s + sd * o * 0.6 * s + opening * 0.1 * s, cfg.r_feature(0.15), cfg.r_feature(0.1)),
                    0.04,
                ));
            }
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4421;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.095);
    let ss = skeleton(hh);
    let g = hh + 0.15;
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // trunk: narrow chest, level back, tucked-up waist
    // brisket point of the chest rear ribs tucked waist croup
    ops.push(add(Ellipsoid(v(0.0, -2.2, g + 10.4), v(1.7, 3.0, 2.35), rot(-8.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -3.3, g + 9.0), v(1.3, 1.6, 1.6), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -4.1, g + 10.2), v(1.25, 1.0, 1.35), M3::ID), 0.7));
    ops.push(add(Ellipsoid(v(0.0, 0.6, g + 10.6), v(1.55, 2.1, 1.75), rot(6.0, 0.0, 0.0)), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 2.5, g + 10.4), v(1.25, 1.6, 1.3), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 4.2, g + 10.3), v(1.5, 1.7, 1.6), M3::ID), 0.8));
    for sx in [-1.0, 1.0] {
        // shoulder blade, flush with the back line
        ops.push(add(Ellipsoid(v(sx * 1.25, -2.8, g + 10.9), v(0.65, 1.5, 1.9), rot(-20.0, 0.0, 0.0)), 0.7));
        ops.push(add(Ellipsoid(v(sx * 1.15, 4.2, g + 8.8), v(0.75, 1.6, 1.9), rot(20.0, 0.0, 0.0)), 0.8)); // thigh
    }
    // neck (realism pass): slim, rising from the withers to the nape
    let (hc, h_r) = (ss.head, ss.head_r);
    let nape = hc + h_r * v(0.0, 1.4, 0.0);
    let root = v(0.0, -3.4, g + 11.8);
    ops.extend(bones::bezier_tube(root, root + (nape - root) * 0.5 + v(0.0, 0.0, 0.3), nape, 1.4, 1.0, 7, 0.6));
    ops.push(add(Ellipsoid(root + (nape - root) * 0.45 + v(0.0, 0.0, -0.8), v(0.95, 1.05, 1.0), M3::ID), 0.7)); // throat
    // legs
    for leg in [ss.rf, ss.lf] {
        ops.extend(foreleg_ops(cfg, &leg));
    }
    for leg in [ss.lh, ss.rh] {
        ops.extend(hindleg_ops(cfg, &leg));
    }
    for leg in [ss.lh, ss.rh] {
        // hamstring mass behind each short thigh
        let (hp, st) = (leg[0], leg[1]);
        let sx = 1.0_f64.copysign(hp[0]);
        ops.push(add(Ellipsoid(hp + (st - hp) * 0.4 + v(sx * 0.1, 0.7, -0.1), v(0.65, 0.7, 1.6), rot(-30.0, 0.0, 0.0)), 0.55));
    }
    for leg in [ss.rf, ss.lf] {
        // triceps
        let (sh, el) = (leg[0], leg[1]);
        let sx = 1.0_f64.copysign(sh[0]);
        ops.push(add(Ellipsoid(sh + (el - sh) * 0.35 + v(sx * 0.2, 0.4, 0.0), v(0.5, 0.8, 1.35), rot(-12.0, 0.0, 0.0)), 0.55));
    }
    for (leg, front, side) in [(ss.rf, true, -1.0), (ss.lf, true, 1.0), (ss.lh, false, 1.0), (ss.rh, false, -1.0)] {
        let foot = leg[3];
        // lifted, dangling
        let lifted = foot == ss.lf[3];
        let c = if lifted { v(foot[0], foot[1] - 0.2, foot[2] - 0.5) } else { v(foot[0], foot[1] - 0.2, g - 0.1) };
        // the lifted paw shows its pads
        let (b, d) = paw_ops(cfg, c, v(0.1 * foot[0].signum(), -1.0, 0.0).unit(), v(0.0, 0.0, 1.0), 0.88, front, side, lifted);
        ops.extend(b);
        det.extend(d);
    }
    // bushy tail carried low, black-tipped
    let tail = [v(0.0, 5.7, g + 10.1), v(0.3, 7.6, g + 8.3), v(0.8, 9.3, g + 5.4), v(1.4, 10.0, g + 3.0)];
    ops.extend(bones::bezier_tube(tail[0], v(0.1, 6.8, g + 9.8), tail[1], 0.7, 0.9, 6, 0.25));
    ops.extend(bones::bezier_tube(tail[1], v(0.6, 8.6, g + 7.0), tail[2], 0.9, 1.0, 6, 0.25));
    ops.extend(bones::bezier_tube(tail[2], v(1.1, 9.8, g + 4.0), tail[3], 1.0, cfg.r_haft(0.55), 6, 0.35));
    ops.push(add(Ellipsoid(tail[2] + (tail[3] - tail[2]) * 0.4, v(0.95, 1.1, 1.6), M3::ID), 0.4));
    // head (realism pass): a rounded, narrow fox-like skull and a fine pointed muzzle of natural
    // length (the stretch was 0.28, which drew the snout out like a crocodile's); jaws parted for
    // the yip without the wolf head's snarl wrinkles
    let (hb, hd, mut info) = head_ops(cfg, hc, h_r, 0.9, 0.76, 0.74, 15.0, -0.06);
    info.grooves = Vec::new(); // yipping, not snarling: no snarl wrinkles across the nose
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, h, 1.4);
    // fur: short and close, a bristly mane up the neck crest and down the back
    let lf = [ss.rf, ss.lf, ss.lh, ss.rh].map(|j| (lerp(j[1], j[2], 0.5), j[3], 1.0)).to_vec();
    let saddle = vec![(v(0.0, -2.8, g + 12.6), v(0.0, 3.4, g + 11.6), 1.5)];
    // neck saddle: coarser guard hair lying back lower legs: close tuft
    let regions = vec![
        LockFur::new(cfg, vec![(info.muzzle.0, info.muzzle.1, 1.1)], h_r * v(0.0, 1.0, 0.3), 0.18, 0.3, 0.025, seed),
        LockFur::new(
            cfg,
            vec![(hc, info.skull, 1.7), (info.brow, info.muzzle.0, 1.0)],
            h_r * v(0.0, 1.0, 0.2),
            0.22,
            0.4,
            0.05,
            seed + 1,
        ),
        LockFur::new(cfg, vec![(root, nape, 2.0)], v(0.0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),
        LockFur::new(cfg, saddle, v(0.0, 0.9, -0.42), 0.34, 0.85, 0.11, seed + 3),
        LockFur::new(cfg, lf, v(0.0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),
        LockFur::new(cfg, vec![(tail[2], tail[3], 1.2)], v(0.05, 0.1, -1.0), 0.3, 1.2, 0.18, seed + 5),
    ];
    let body_fur = LockFur::new(cfg, Vec::new(), v(0.0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6);
    let quiet = [(info.muzzle.1, info.nose, 0.65), (info.jaw.0, info.jaw.1, 0.65)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    f.apply_each(&det);
    surface_details(&mut f, &info);
    // muzzle (detail pass): a moist nose pad with nostrils, whisker pads, a lip line, a tongue in the
    // parted jaws
    let (sdh, uph, fwh) = (h_r * v(1.0, 0.0, 0.0), h_r * v(0.0, 0.0, 1.0), h_r * v(0.0, -1.0, 0.0));
    let nz = info.nose;
    f.add(Ellipsoid(nz - fwh * 0.1 + uph * 0.05, v(0.42, 0.3, 0.3), h_r), 0.08);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            f.sub(Sphere(nz + fwh * 0.12 + sdh * sx * 0.16 - uph * 0.02, 0.1), 0.02); // nostrils
        }
    }
    let m1 = info.muzzle.1;
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(m1 - fwh * 0.6 + sdh * sx * 0.42 - uph * 0.1, v(0.34, 0.5, 0.3), h_r), 0.12); // whisker pads
        if !cfg.fdm {
            for j in 0..3 {
                // whisker pits
                f.sub(Sphere(m1 - fwh * (0.4 + 0.25 * j as f64) + sdh * sx * 0.7 - uph * (0.05 + 0.08 * j as f64), 0.08), 0.01);
            }
        }
    }
    let jm = lerp(info.jaw.0, info.jaw.1, 0.62);
    f.add(Ellipsoid(jm + uph * 0.32, v(0.38, 0.85, if !cfg.fdm { 0.16 } else { 0.5 }), h_r), 0.08); // tongue
    // ears last, so no fur lands on them
    f.apply_each(&ear_ops(cfg, hc, h_r, 1.0));
    // the black brush of the tail tip: locks gathered to a point, a groove where the colour changes
    let (t2, t3) = (tail[2], tail[3]);
    let td = (t3 - t2).unit();
    for j in 0..7 {
        let a = 2.0 * PI * j as f64 / 7.0;
        let o = td.cross(v(1.0, 0.0, 0.0)).unit() * a.cos() + td.cross(td.cross(v(1.0, 0.0, 0.0))).unit() * a.sin();
        let bb = t3 - td * 0.6 + o * 0.45;
        f.add(
            Cone(
                bb,
                t3 + td * 0.9 + o * 0.12,
                cfg.r_feature(0.32).max(cfg.pick(0.0, 0.58)),
                cfg.r_feature(0.2).max(cfg.pick(0.0, 0.56)),
            ),
            0.08,
        );
    }
    // keep everything above the ground plane and inside the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let top = f.surface_point(v(0.0, -2.6, g + 12.6), v(0.0, 0.0, 1.0), 40.0); // top of the withers (saddle ridge)
    let head_top = top.map(|top| top[2] - hh).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // ground: the scavenged carcass, pebbles and dry grass
    let mut gops = Vec::new();
    let rf_paw = ss.rf[3];
    // gnawed bone
    long_bone(cfg, &mut gops, v(rf_paw[0] - 5.2, rf_paw[1] - 1.2, hh + 0.3), v(rf_paw[0] - 1.0, rf_paw[1] - 3.2, hh + 0.3), 0.36);
    carcass(cfg, &mut gops, hh, &mut rng);
    for [cx, cy] in [[-8.2, 2.4], [6.6, -8.0], [-3.6, 9.4]] {
        for _ in 0..8 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), hh - 0.2);
            let lean = rng.uniform(25.0, 55.0);
            let ln = rng.uniform(1.0, 1.8);
            let d = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            let bt = cfg.pick(0.31, 0.6);
            for kk in 0..6 {
                // a flat dry blade arching over
                let t0 = kk as f64 / 6.0;
                let q = p0 + d * ln * t0 + v(0.0, 0.0, 0.12 - 0.35 * ln * t0 * t0);
                let w = 0.3 * (1.0 - 0.6 * t0) + bt * 0.5;
                gops.push(add(
                    Ellipsoid(q, v(w, bt, 0.3), rot(0.0, 0.0, a.to_degrees() + 90.0) * rot(lean * (1.0 - t0), 0.0, 0.0)),
                    0.05,
                ));
            }
        }
    }
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
