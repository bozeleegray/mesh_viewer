//! Mastiff, Medium, 25 mm base: a heavy mastiff standing guard on a flagged yard, head low and thrust
//! forward, hackles up, jaws parted in a growl, all four paws planted.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::fur::{LockFur, first_hit, fur_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::canine::surface_details;
use crate::kits::monster::wolf;
use crate::kits::{bones, quadruped};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Long bone lying on the ground: a shaft with two knobbed ends.
fn bone(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, b: V3, r: f64) {
    let sd = (b - a).cross(UP).unit();
    ops.push(add(Cone(a, b, cfg.r_feature(r), cfg.r_feature(r * 0.85)), 0.05));
    for p in [a, b] {
        for sg in [-1.0, 1.0] {
            ops.push(add(Sphere(p + sd * sg * r * 0.7, cfg.r_feature(r * 1.15)), 0.06));
        }
    }
}
/// Folded drop ears: a thick, rounded triangular flap rooted high on the side of the skull, a rolled fold
/// where it breaks forward over the root, then hanging flat beside the cheek to below the eye, rounded at
/// the tip and held a little off the cheek so the edge casts a line.
fn ear_ops(cfg: &Cfg, cc: V3, rr: M3, s: f64) -> Vec<Op> {
    let pp = |q: V3| cc + rr * q * s;
    let fwd = rr * (v(0.0, -1.0, 0.0));
    let t = cfg.pick(0.8, 1.1);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = pp(v(sx * 1.2, 0.55, 1.25));
        let fold = pp(v(sx * 1.75, 0.2, 1.0));
        let tip = pp(v(sx * 2.1, -0.7, -0.95));
        ops.push(add(FlatCone::new(b0, fold, 0.95 * s, 0.98 * s, t, fwd.cross(fold - b0)).rounded(0.3 * t), 0.25 * s));
        ops.push(add(FlatCone::new(fold, tip, 1.0 * s, 0.5 * s, t, fwd.cross(tip - fold)).rounded(0.3 * t), 0.15 * s));
        // rolled fold
        ops.push(add(Ellipsoid(fold + rr * (v(sx * 0.05, 0.0, 0.08)) * s, v(0.42, 0.95, 0.4) * s, rr), 0.2 * s));
        ops.push(add(Ellipsoid(b0 + rr * (v(sx * 0.1, 0.1, -0.1)) * s, v(0.7, 0.6, 0.45) * s, rr), 0.25 * s)); // root
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4421;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.095);
    let g = hh + 0.15;
    let at = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let fr = [at(-1.8, -3.6, 8.5), at(-1.95, -3.0, 5.6), at(-2.0, -3.9, 2.3), at(-2.05, -4.3, 1.2)];
    let fl = [at(1.8, -3.6, 8.5), at(1.95, -3.0, 5.6), at(2.0, -3.9, 2.3), at(2.05, -4.3, 1.2)];
    let hl = [at(1.7, 4.3, 8.1), at(2.05, 3.2, 5.3), at(2.0, 5.3, 2.8), at(2.0, 4.9, 0.9)];
    let hr = [at(-1.7, 4.3, 8.1), at(-2.05, 3.0, 5.2), at(-2.0, 5.1, 2.7), at(-2.0, 4.7, 0.9)];
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // trunk: narrow chest, level back, tucked-up waist
    let bb = g - 1.3; // the trunk sits 1.3 mm lower than on the wolf kit: shorter legs, a deeper chest
    // brisket, down to the elbows broad point of the chest rear ribs loin: only a slight tuck-up croup
    ops.push(add(Ellipsoid(v(0.0, -2.2, bb + 10.4), v(2.6, 3.2, 3.05), rot(-8.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -3.3, bb + 8.9), v(2.05, 1.9, 2.1), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -4.1, bb + 10.2), v(1.95, 1.25, 1.8), M3::ID), 0.7));
    ops.push(add(Ellipsoid(v(0.0, 0.6, bb + 10.5), v(2.35, 2.3, 2.2), rot(6.0, 0.0, 0.0)), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 2.5, bb + 10.4), v(2.1, 1.7, 1.95), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 4.2, bb + 10.3), v(2.2, 1.8, 2.05), M3::ID), 0.8));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.45, -2.8, bb + 11.3), v(1.05, 1.8, 2.4), rot(-20.0, 0.0, 0.0)), 0.7)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 1.3, 4.2, bb + 8.8), v(1.1, 1.85, 2.1), rot(20.0, 0.0, 0.0)), 0.8)); // thigh
    }
    // neck: thick and muscular, forward and down from the hump to the nape
    let (hc, h_r) = (at(-0.5, -7.2, 8.7), rot(14.0, 0.0, -10.0));
    let nape = hc + h_r * (v(0.0, 1.4, 0.0));
    let root = v(0.0, -3.4, bb + 11.6);
    ops.extend(bones::bezier_tube(root, root + (nape - root) * 0.5 + v(0.0, 0.0, 0.5), nape, 2.5, 2.0, 7, 0.7));
    // throat and dewlap
    ops.push(add(Ellipsoid(root + (nape - root) * 0.45 + v(0.0, 0.0, -1.0), v(1.75, 1.6, 1.5), M3::ID), 0.8));
    // legs
    for leg in [&fr, &fl] {
        ops.extend(quadruped::foreleg(cfg, leg));
    }
    for leg in [&hl, &hr] {
        ops.extend(quadruped::hindleg(cfg, leg));
    }
    for leg in [&hl, &hr] {
        // hamstring mass behind each short thigh
        let (hp, st) = (leg[0], leg[1]);
        let sx = 1.0_f64.copysign(hp[0]);
        ops.push(add(Ellipsoid((hp + (st - hp) * 0.4) + v(sx * 0.1, 0.7, -0.1), v(0.95, 0.95, 1.8), rot(-30.0, 0.0, 0.0)), 0.55));
    }
    for leg in [&fr, &fl] {
        // thick, straight-boned forearms and heavy wrists
        let [_, el, wr, pw] = *leg;
        ops.push(add(Cone(el, wr, 0.98, 0.72), 0.35));
        ops.push(add(Cone(wr, pw, 0.72, 0.68), 0.2));
    }
    for leg in [&hl, &hr] {
        // muscled gaskin and a broad hock
        let [_, st, hk, pw] = *leg;
        ops.push(add(Cone(st, hk, 0.95, 0.62), 0.35));
        ops.push(add(Cone(hk, pw, 0.62, 0.6), 0.2));
    }
    for leg in [&fr, &fl] {
        // heavy triceps
        let (sh, el) = (leg[0], leg[1]);
        let sx = 1.0_f64.copysign(sh[0]);
        ops.push(add(Ellipsoid((sh + (el - sh) * 0.35) + v(sx * 0.3, 0.45, 0.0), v(0.85, 1.1, 1.8), rot(-12.0, 0.0, 0.0)), 0.55));
    }
    for (leg, front, side) in [(&fr, true, -1.0), (&fl, true, 1.0), (&hl, false, 1.0), (&hr, false, -1.0)] {
        let foot = leg[3];
        let c = v(foot[0], foot[1] - 0.2, g - 0.1);
        // big, round, well-knuckled paws
        let [b, d] = wolf::paw_ops(
            cfg,
            c,
            v(0.12 * foot[0].signum(), -1.0, 0.0).unit(),
            UP,
            if front { 1.32 } else { 1.25 },
            front,
            side,
            false,
        );
        ops.extend(b);
        det.extend(d);
    }
    // thick tail carried low, tapering
    let tail = vec![v(0.0, 5.9, bb + 9.7), v(0.2, 7.1, bb + 8.1), v(0.45, 7.8, bb + 6.0), v(0.6, 8.0, bb + 4.0)];
    ops.extend(bones::bezier_tube(tail[0], v(0.1, 6.7, bb + 9.3), tail[1], 0.95, 0.72, 6, 0.3));
    ops.extend(bones::bezier_tube(tail[1], v(0.35, 7.6, bb + 7.1), tail[2], 0.72, 0.55, 6, 0.2));
    ops.extend(bones::bezier_tube(tail[2], v(0.55, 8.0, bb + 5.0), tail[3], 0.55, cfg.r_haft(0.4), 6, 0.15));
    // head: short, deep blunt muzzle, broad skull with a sagittal crest and jaw muscles
    let (hb, hd, info) = wolf::head_ops(cfg, hc, h_r, 1.12, 1.15, 1.15, 24.0, -0.25);
    ops.extend(hb);
    det.extend(hd);
    let pp = |q: V3| hc + h_r * (q);
    ops.push(add(Ellipsoid(pp(v(0.0, 0.3, 1.25)), v(0.4, 1.5, 0.5), h_r), 0.5)); // sagittal crest
    for sx in [-1.0, 1.0] {
        // heavy jowls, brow ridges, and pendulous flews hanging below the lower jaw line
        ops.push(add(Ellipsoid(pp(v(sx * 1.25, -1.9, -0.95)), v(0.85, 1.35, 1.0), h_r), 0.5));
        ops.push(add(Ellipsoid(pp(v(sx * 0.75, -0.7, 0.85)), v(0.6, 0.9, 0.35), h_r), 0.4));
        ops.push(add(Ellipsoid(pp(v(sx * 0.95, -3.3, -1.45)), v(0.5, 1.05, 0.72), h_r * (rot(-8.0, 0.0, 0.0))), 0.35));
    }
    ops.push(add(Ellipsoid(pp(v(0.0, -3.6, -0.75)), v(1.0, 0.65, 0.68), h_r), 0.45)); // broad, square muzzle behind the nose
    if !cfg.fdm {
        // deep wrinkles across the brow and the stop
        for (y, z, w) in [(-1.25, 1.05, 0.75), (-1.65, 0.95, 0.65), (-2.05, 0.72, 0.55)] {
            det.push(sub(Cone(pp(v(-w, y, z)), pp(v(w, y - 0.08, z)), 0.08, 0.08), 0.05));
        }
    }
    let mut f = Field::from_ops(&ops, h, 1.4);
    // fur: short and close, a bristly mane up the neck crest and down the back
    let lf = [&fr, &fl, &hl, &hr].map(|j| (j[1] + (j[2] - j[1]) * 0.5, j[3], 1.0));
    let mane =
        vec![((nape) + v(0.0, 0.0, 1.2), v(0.0, -2.6, bb + 13.0), 0.8), (v(0.0, -2.6, bb + 13.0), v(0.0, 0.6, bb + 12.6), 0.6)];
    // neck mane: up lower legs: close
    let regions = vec![
        LockFur::plain(&vec![(info.muzzle0, info.muzzle1, 1.1)], h_r * (v(0.0, 1.0, 0.3)), 0.18, 0.3, 0.025, seed),
        LockFur::plain(
            &vec![(hc, info.skull, 1.7), (info.brow, info.muzzle0, 1.0)],
            h_r * (v(0.0, 1.0, 0.2)),
            0.22,
            0.4,
            0.05,
            seed + 1,
        ),
        LockFur::plain(&vec![(root, nape, 2.0)], v(0.0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),
        LockFur::plain(&mane, v(0.0, 0.35, 0.94), 0.3, 1.0, cfg.pick(0.22, 0.12), seed + 3),
        LockFur::plain(&lf, v(0.0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),
    ];
    let body_fur = LockFur::plain(&Vec::new(), v(0.0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6);
    let quiet = vec![(info.muzzle1, info.nose, 0.65), (info.jaw0, info.jaw1, 0.65)];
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
                // hackles stand up but rake back along the crest, the way raised hair lies over the withers
                let tip = q0 + v(sx * 0.4, rng.uniform(0.6, 0.9), cfg.pick(0.6, 0.55));
                mops.push(add(Cone(q0, tip, cfg.r_feature(0.32), cfg.r_feature(0.16)), 0.12));
            }
        }
    }
    f.apply_each(&mops);
    f.apply_each(&det);
    surface_details(&mut f, &info);
    // studded leather collar round the neck: a flat band following the fur surface, with studs and a ring
    let ax = ((nape) - root).unit();
    let cc = root + (nape - root) * 0.6;
    let u0 = ax.cross(v(1.0, 0.0, 0.0)).unit();
    let u1 = ax.cross(u0);
    let mut band = [Vec::new(), Vec::new()];
    let mut studs = Vec::new();
    for i in 0..36 {
        let a = 2.0 * PI * i as f64 / 36.0;
        let d = u0 * a.cos() + u1 * a.sin();
        for (line, o) in band.iter_mut().zip([-0.28, 0.28]) {
            let q = first_hit(&f, cc + ax * o, d, 5.0);
            line.push(q.unwrap_or(cc + ax * o + d * 2.2) + d * 0.08);
        }
        if i % 4 == 2 {
            studs.push((band[0][i] + band[1][i]) / 2.0 + d * 0.28);
        }
    }
    for line in &band {
        let ring: Vec<V3> = line.iter().chain(&line[..1]).copied().collect();
        f.add(Tube::new(&ring, &vec![cfg.r_feature(0.3); ring.len()], false), 0.12);
    }
    for q in studs.iter().copied() {
        f.add(Sphere(q, cfg.r_feature(0.24)), 0.05);
    }
    // D-ring hanging under the throat
    let lo = band[0].iter().copied().min_by(|a, b| a[2].total_cmp(&b[2])).ok_or("no collar")?;
    let ring = linspace(0.0, 2.0 * PI, 13)
        .map(|t| (lo) + v(0.55 * t.sin(), 0.12 * t.sin(), -0.55 * (1.0 - t.cos()) - 0.1))
        .collect::<Vec<_>>();
    f.add(Tube::new(&ring, &vec![cfg.r_feature(0.26); ring.len()], false), 0.05);
    // ears last, so no fur lands on them
    f.apply_each(&ear_ops(cfg, hc, h_r, 1.12));
    // keep everything above the ground plane and inside the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let top = f.surface_point(v(0.0, -2.6, bb + 12.6), UP, 40.0); // top of the withers
    let head_top = top.map(|top| top[2] - hh).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // ground: the scavenged carcass, pebbles and dry grass
    let mut gops = Vec::new();
    let paw = fr[3];
    // gnawed bone
    bone(cfg, &mut gops, v(paw[0] - 6.0, paw[1] - 2.4, hh + 0.35), v(paw[0] - 2.8, paw[1] - 5.0, hh + 0.35), 0.42);
    // torn leather leash: a flat strap lying in a loose S with a buckle at one end and a frayed, bitten end
    let st = cfg.fdm_min(0.36, 0.6);
    let strap = vec![v(4.0, -6.0, hh + 0.15), v(6.6, -3.4, hh + 0.15), v(6.0, 0.4, hh + 0.15)];
    let ts = linspace(0.0, 1.0, 14).collect::<Vec<_>>();
    let sp = ts
        .iter()
        .copied()
        .map(|t| strap[0] * (1.0 - t).powi(2) + strap[1] * (2.0 * (1.0 - t) * t) + strap[2] * (t * t))
        .collect::<Vec<_>>();
    for i in 0..sp.len() - 1 {
        let (a, b) = (sp[i], sp[i + 1]);
        let dd = b - a;
        let ang = dd[1].atan2(dd[0]).to_degrees();
        gops.push(add(
            Cuboid(
                (a + b) / 2.0 + v(0.0, 0.0, 0.04 * (i as f64).sin()),
                v(dd.len() / 2.0 + 0.05, 0.48, st / 2.0),
                0.08,
                rot(0.0, 0.0, ang),
            ),
            0.05,
        ));
    }
    let d0 = (sp[1] - sp[0]).unit();
    let n0 = v(-d0[1], d0[0], 0.0);
    let bk = sp[0] - d0 * 0.45 + v(0.0, 0.0, 0.12); // buckle frame and tongue
    let corners = vec![bk + n0 * 0.7 + d0 * 0.4, bk - n0 * 0.7 + d0 * 0.4, bk - n0 * 0.7 - d0 * 0.4, bk + n0 * 0.7 - d0 * 0.4];
    gops.push(add(Tube::new(&[corners.clone(), vec![corners[0]]].concat(), &vec![cfg.r_feature(0.22); 5], false), 0.03));
    gops.push(add(Cone(bk - d0 * 0.35, bk + d0 * 0.45, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.03));
    for kk in 0..4 {
        // bitten, frayed end: ragged tongues of leather
        let e = sp[sp.len() - 1] + n0 * (0.33 * (kk as f64 - 1.5)) * 0.9;
        let de = (sp[sp.len() - 1] - sp[sp.len() - 2]).unit();
        gops.push(add(Cone(e, e + de * (0.35 + 0.18 * (kk % 2) as f64), cfg.r_feature(0.18), cfg.r_feature(0.12)), 0.03));
    }
    bone(cfg, &mut gops, v(5.6, -6.6, hh + 0.25), v(7.8, -3.9, hh + 0.25), 0.26); // split shin bone
    gops.push(sub(Cone(v(7.3, -4.5, hh + 0.6), v(8.2, -3.4, hh + 0.6), 0.22, 0.22), 0.04));
    // ribcage arc at the left rear: a spine segment with five curved ribs
    let (sp0, sp1) = (v(5.2, 6.4, hh + 0.45), v(8.4, 1.6, hh + 0.45));
    gops.push(add(Cone(sp0, sp1, cfg.r_feature(0.38), cfg.r_feature(0.38)), 0.05));
    for k in 0..5 {
        let a = sp0 + (sp1 - sp0) * (0.12 + 0.19 * k as f64);
        let side = (sp1 - sp0).cross(UP).unit(); // toward the centre of the base
        let rl = 2.0 - 0.18 * (k as f64 - 1.5).abs(); // longest ribs mid-chest
        // arching up and over, curling back toward the ground
        let pts = linspace(0.0, 2.0, 7)
            .map(|t| a + side * rl * (1.0 - t.cos()) * 0.9 + v(0.0, 0.0, rl * t.sin() * 0.85))
            .collect::<Vec<_>>();
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            gops.push(add(Cone(q0, q1, cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.04));
        }
        gops.push(add(Sphere(a + v(0.0, 0.0, 0.3), cfg.r_feature(0.34)), 0.05)); // vertebra
    }
    for (c, r) in [([-6.8, 6.6], 0.55), ([-8.4, -2.4], 0.45), ([2.6, 9.6], 0.5), ([0.4, -10.4], 0.42)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], hh + 0.1), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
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
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
