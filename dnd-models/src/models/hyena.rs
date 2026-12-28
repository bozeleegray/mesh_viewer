//! Hyena, Medium, 25 mm base: a spotted hyena standing over a scavenged carcass, head carried low and
//! turned to its right, jaws open in its cackling call, the right fore paw planted on a gnawed femur.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::bones;
use crate::kits::fur::{LockFur, first_hit, fur_pass, surface_details};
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
        head: v(-0.9, -6.6, g + 11.6),
        head_r: rot(22.0, 0.0, -16.0),
        // forelegs long (point of shoulder, elbow, carpus, paw); hind legs short and bent (hip, stifle, hock, paw)
        rf: [v(-1.7, -4.0, g + 11.6), v(-1.85, -2.7, g + 8.2), v(-1.95, -4.4, g + 2.9), v(-2.0, -4.9, g + 1.45)],
        lf: [v(1.7, -4.0, g + 11.6), v(1.85, -2.7, g + 8.2), v(2.0, -3.3, g + 2.3), v(2.05, -3.75, g + 0.85)],
        lh: [v(1.45, 5.0, g + 9.9), v(1.7, 3.4, g + 6.2), v(1.7, 6.6, g + 3.1), v(1.7, 6.0, g + 0.85)],
        rh: [v(-1.45, 5.0, g + 9.9), v(-1.7, 3.6, g + 6.1), v(-1.75, 6.9, g + 3.0), v(-1.75, 6.5, g + 0.85)],
    }
}

/// Large, upright, rounded hyena ears set wide on the skull and pricked forward: a broad flat
/// blade with a round tip (a wide FlatCone ending in a large radius), cupped forward with a rim left
/// round the cup and an inner ridge.
fn ear_ops(cfg: &Cfg, c: V3, rr: M3, s: f64) -> Vec<Op> {
    let pp = |q: V3| c + rr * q * s;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = pp(v(sx * 1.0, 0.5, 1.0));
        let tip = pp(v(sx * 1.5, 0.45, 2.3));
        let opening = rr * v(sx * 0.3, -1.0, 0.15).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.85, 1.15);
        ops.push(add(FlatCone::new(b0, tip, 0.88 * s, 0.7 * s, t, side).rounded(0.4 * t), 0.3 * s));
        // broad round tip
        ops.push(add(FlatCone::new(tip + (b0 - tip) * 0.25, tip, 0.72 * s, 0.6 * s, t, side).rounded(0.45 * t), 0.25 * s));
        ops.push(add(Ellipsoid(b0 + rr * v(0.0, 0.15, -0.2) * s, v(0.7, 0.6, 0.5) * s, rr), 0.25 * s));
        let cut = opening * (t * 0.5 + 0.22 * s); // shallow cup: the blade keeps its thickness behind it
        ops.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.2 + cut, b0 + (tip - b0) * 0.8 + cut, 0.52 * s, 0.4 * s, 0.6 * s, side),
            0.2 * s,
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
    // trunk: deep heavy chest and high withers, the back falling to a low, narrow croup
    // brisket between the elbows point of the chest withers hump rear ribs short loin, falling low narrow croup
    ops.push(add(Ellipsoid(v(0.0, -1.6, g + 11.7), v(2.25, 3.7, 3.15), rot(-12.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -3.2, g + 10.0), v(1.6, 2.0, 2.0), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, -4.3, g + 11.3), v(1.5, 1.2, 1.6), M3::ID), 0.7));
    ops.push(add(Ellipsoid(v(0.0, -2.3, g + 14.4), v(1.55, 2.5, 1.15), rot(-10.0, 0.0, 0.0)), 0.8));
    ops.push(add(Ellipsoid(v(0.0, 1.6, g + 11.2), v(1.95, 2.0, 2.15), rot(24.0, 0.0, 0.0)), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 3.2, g + 11.4), v(1.55, 2.3, 1.55), rot(-14.0, 0.0, 0.0)), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 5.3, g + 10.4), v(1.6, 1.9, 1.7), rot(-22.0, 0.0, 0.0)), 0.8));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.5, -2.6, g + 12.5), v(0.95, 2.0, 2.8), rot(-22.0, 0.0, 0.0)), 0.7)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 1.3, 4.9, g + 8.9), v(0.9, 1.9, 2.1), rot(24.0, 0.0, 0.0)), 0.8)); // short thigh
    }
    // neck: thick and muscular, forward and down from the hump to the nape
    let (hc, h_r) = (ss.head, ss.head_r);
    let nape = hc + h_r * v(0.0, 1.4, 0.0);
    let root = v(0.0, -3.4, g + 13.4);
    ops.extend(bones::bezier_tube(root, root + (nape - root) * 0.5 + v(0.0, 0.0, 0.6), nape, 2.15, 1.55, 7, 0.7));
    ops.push(add(Ellipsoid(root + (nape - root) * 0.45 + v(0.0, 0.0, -1.0), v(1.55, 1.5, 1.5), M3::ID), 0.8)); // throat
    ops.push(add(Ellipsoid(v(0.0, -4.6, g + 11.6), v(1.45, 1.15, 1.4), M3::ID), 0.7)); // chest bib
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
        ops.push(add(Ellipsoid(hp + (st - hp) * 0.4 + v(sx * 0.1, 0.7, -0.1), v(0.85, 0.85, 1.8), rot(-30.0, 0.0, 0.0)), 0.55));
    }
    for leg in [ss.rf, ss.lf] {
        // heavy triceps
        let (sh, el) = (leg[0], leg[1]);
        let sx = 1.0_f64.copysign(sh[0]);
        ops.push(add(Ellipsoid(sh + (el - sh) * 0.35 + v(sx * 0.3, 0.45, 0.0), v(0.8, 1.15, 1.7), rot(-12.0, 0.0, 0.0)), 0.55));
    }
    for leg in [ss.rf, ss.lf] {
        // heavy forearm: extensor belly in front, flexors behind, thick to the carpus
        let (el, wr) = (leg[1], leg[2]);
        let ax = (wr - el).unit();
        let mut fwd = v(1.0, 0.0, 0.0).cross(ax).unit();
        if fwd[1] > 0.0 {
            fwd = -fwd;
        }
        ops.push(add(
            Ellipsoid(el + (wr - el) * 0.3 + fwd * 0.2, v(0.95, 0.95, 1.9), rot(ax[1].atan2(-ax[2]).to_degrees(), 0.0, 0.0)),
            0.5,
        ));
        ops.push(add(Cone(el + (wr - el) * 0.2 - fwd * 0.35, el + (wr - el) * 0.8 - fwd * 0.2, 0.7, 0.5), 0.45));
        ops.push(add(Cone(el + (wr - el) * 0.7, wr, 0.66, 0.6), 0.3)); // cannon, not a stilt
    }
    for leg in [ss.lh, ss.rh] {
        // gaskin and hock: muscled second thigh, a broad flat hock
        let (st, hk) = (leg[1], leg[2]);
        ops.push(add(
            Ellipsoid(
                st + (hk - st) * 0.35 + v(0.0, 0.3, 0.0),
                v(0.85, 1.0, 1.4),
                rot((hk[1] - st[1]).atan2(st[2] - hk[2]).to_degrees(), 0.0, 0.0),
            ),
            0.5,
        ));
        ops.push(add(Ellipsoid(hk + v(0.0, 0.1, 0.1), v(0.62, 0.7, 0.62), M3::ID), 0.35));
    }
    for (leg, front, side) in [(ss.rf, true, -1.0), (ss.lf, true, 1.0), (ss.lh, false, 1.0), (ss.rh, false, -1.0)] {
        let foot = leg[3];
        // planted on top of the femur
        let lifted = foot == ss.rf[3];
        let c = if lifted { v(foot[0], foot[1] - 0.2, foot[2] - 0.95) } else { v(foot[0], foot[1] - 0.2, g - 0.1) };
        let (b, d) = paw_ops(cfg, c, v(0.1 * foot[0].signum(), -1.0, 0.0).unit(), v(0.0, 0.0, 1.0), 1.0, front, side, false);
        ops.extend(b);
        det.extend(d);
    }
    // short tail ending in a bushy tuft at the hocks
    let tail = [v(0.0, 6.9, g + 10.9), v(0.15, 8.0, g + 9.2), v(0.35, 8.4, g + 6.4), v(0.5, 8.5, g + 4.0)];
    ops.extend(bones::bezier_tube(tail[0], v(0.05, 7.7, g + 10.4), tail[1], 0.72, 0.55, 6, 0.25));
    ops.extend(bones::bezier_tube(tail[1], v(0.25, 8.35, g + 7.9), tail[2], 0.55, cfg.r_haft(0.6), 6, 0.25));
    ops.extend(bones::bezier_tube(tail[2], v(0.45, 8.6, g + 5.0), tail[3], 0.95, cfg.r_haft(0.55), 6, 0.35)); // tuft
    ops.push(add(Ellipsoid(tail[2] + (tail[3] - tail[2]) * 0.4, v(0.95, 0.9, 1.5), M3::ID), 0.4));
    // head: short, deep blunt muzzle, broad skull with a sagittal crest and jaw muscles
    let (hb, hd, info) = head_ops(cfg, hc, h_r, 1.0, 1.05, 1.08, 30.0, -0.2);
    ops.extend(hb);
    det.extend(hd);
    let pp = |q: V3| hc + h_r * q;
    ops.push(add(Ellipsoid(pp(v(0.0, 0.3, 1.25)), v(0.4, 1.7, 0.6), h_r), 0.5)); // sagittal crest
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pp(v(sx * 1.15, 0.2, 0.55)), v(0.75, 1.3, 0.9), h_r), 0.5)); // temporalis
        ops.push(add(Ellipsoid(pp(v(sx * 1.25, -1.0, -1.05)), v(0.7, 1.0, 0.85), h_r), 0.45)); // masseter
    }
    let mut f = Field::from_ops(&ops, h, 1.4);
    // fur: short and close, a bristly mane up the neck crest and down the back
    let lf = [ss.rf, ss.lf, ss.lh, ss.rh].map(|j| (lerp(j[1], j[2], 0.5), j[3], 1.0)).to_vec();
    let mane =
        vec![(nape + v(0.0, 0.0, 1.2), v(0.0, -2.6, g + 15.3), 0.9), (v(0.0, -2.6, g + 15.3), v(0.0, 2.6, g + 13.0), 0.75)];
    // neck mane: up lower legs: close tuft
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
        LockFur::new(cfg, mane.clone(), v(0.0, 0.35, 0.94), 0.3, 1.0, cfg.pick(0.22, 0.12), seed + 3),
        LockFur::new(cfg, lf, v(0.0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),
        LockFur::new(cfg, vec![(tail[2], tail[3], 1.2)], v(0.05, 0.1, -1.0), 0.3, 1.2, 0.18, seed + 5),
    ];
    let body_fur = LockFur::new(cfg, Vec::new(), v(0.0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6);
    let quiet = [(info.muzzle.1, info.nose, 0.65), (info.jaw.0, info.jaw.1, 0.65)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    // mane: a ridge of erect locks, raised along the crest of the neck and back (after the fur pass)
    let mut mops = Vec::new();
    for (a, b, _) in mane.iter().copied() {
        for t in linspace(0.0, 1.0, 9).take(8) {
            let p = a + (b - a) * (t + rng.uniform(-0.03, 0.03));
            let top = first_hit(&f, p + v(0.0, 0.0, 2.5), v(0.0, 0.0, -1.0), 5.0);
            let Some(top) = top else { continue };
            for sx in [-0.25, 0.25] {
                let q0 = top + v(sx, 0.0, -0.15);
                let tip = q0 + v(sx * 0.5, rng.uniform(0.2, 0.5), cfg.pick(0.85, 0.7));
                mops.push(add(Cone(q0, tip, cfg.r_feature(0.32), cfg.r_feature(0.16)), 0.12));
            }
        }
    }
    f.apply_each(&mops);
    // spotted coat: shallow round dimples over neck, flanks, haunches and upper legs
    // broad and very shallow, with a soft edge, so they read as coat markings and not as pits
    let (n_spots, rs, dep) = cfg.choose((90, 0.55, 0.06), (55, 0.6, 0.09));
    let spine = [v(0.0, -4.0, g + 12.6), v(0.0, 0.0, g + 12.0), v(0.0, 4.8, g + 10.3)];
    let mut placed: Vec<V3> = Vec::new();
    let mut tries = 0;
    while placed.len() < n_spots && tries < 2000 {
        tries += 1;
        let sxx = rng.choice(&[-1.0, 1.0]);
        let u = rng.uniform(0.0, 1.0);
        let c = if u < 0.5 {
            spine[0] + (spine[1] - spine[0]) * (u * 2.0)
        } else {
            spine[1] + (spine[2] - spine[1]) * (u * 2.0 - 1.0)
        };
        let el = rng.uniform(-70.0, 55.0); // angle above/below horizontal
        let d = v(sxx * el.to_radians().cos(), rng.uniform(-0.35, 0.35), el.to_radians().sin()).unit();
        let p = first_hit(&f, c + d * 0.5, d, 5.0);
        let Some(p) = p else { continue };
        if p[2] < g + 5.5 || placed.iter().any(|&q| (p - q).len() < rs * 2.4) {
            continue;
        }
        placed.push(p);
        f.sub(Sphere(p + d * (rs - dep), rs), 0.12);
    }
    f.apply_each(&det);
    surface_details(&mut f, &info);
    // ears last, so no fur lands on them
    f.apply_each(&ear_ops(cfg, hc, h_r, 1.0));
    // keep everything above the ground plane and inside the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let top = f.surface_point(v(0.0, -2.4, g + 13.0), v(0.0, 0.0, 1.0), 40.0); // top of the withers hump (mane)
    let head_top = top.map(|top| top[2] - hh).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // ground: the scavenged carcass, pebbles and dry grass
    let mut gops = Vec::new();
    let rf_paw = ss.rf[3];
    // femur
    long_bone(
        cfg,
        &mut gops,
        v(rf_paw[0] - 2.4, rf_paw[1] - 1.2, hh + 0.42),
        v(rf_paw[0] + 2.8, rf_paw[1] + 0.6, hh + 0.42),
        0.46,
    );
    carcass(cfg, &mut gops, hh, &mut rng);
    for [cx, cy] in [[-8.2, 2.4], [6.6, -8.0], [-3.6, 9.4]] {
        for _ in 0..8 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), hh - 0.2);
            let lean = rng.uniform(25.0, 55.0);
            let ln = rng.uniform(1.0, 1.8);
            let d = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            let mid = p0 + v(0.0, 0.0, ln * 0.5) + d * ln * 0.2;
            gops.extend(bones::bezier_tube(p0, mid, p0 + d * ln, cfg.r_feature(0.3), cfg.r_feature(0.2), 4, 0.05));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.within(r_top - 0.45);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
