//! Brown Bear (new monster), Large, 50 mm base: a big brown bear on all fours on a forest floor,
//! shoulders humped, head low and thrust forward, jaws open in a roar, one forepaw lifted and
//! swiping.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, rot, v};
use crate::kits::bones;
use crate::kits::common::gradient;
use crate::kits::fur::{LockFur, catmull, frame_at, fur_pass, limb_regions, spline_regions};
use crate::kits::monster::imp::Cyl;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CTRL: [V3; 9] = [
    v(-0.8, -18.2, 7.0),
    v(-0.6, -15.8, 7.8),
    v(-0.3, -12.8, 9.2),
    v(0.0, -8.6, 11.4),
    v(0.0, -4.0, 12.2),
    v(0.0, 1.0, 11.4),
    v(0.0, 6.0, 11.0),
    v(0.0, 10.0, 10.4),
    v(0.0, 12.6, 8.8),
];

fn profile(u: f64) -> (f64, f64) {
    // realism pass: a squarer, longer muzzle (0..0.08) before the broad skull
    const K: [[f64; 3]; 11] = [
        [0.0, 1.9, 1.45],
        [0.05, 2.1, 1.7],
        [0.09, 2.5, 2.2],
        [0.14, 3.4, 3.0],
        [0.22, 3.6, 3.4],
        [0.32, 4.8, 4.8],
        [0.45, 5.6, 5.4],
        [0.65, 5.8, 5.2],
        [0.82, 5.6, 5.0],
        [0.95, 4.0, 3.6],
        [1.0, 2.0, 1.8],
    ];
    let col = |i: usize| K.map(|k| k[i]);
    (interp(u, &col(0), &col(1)), interp(u, &col(0), &col(2)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 34;
    let diam = 50.0;
    let (_, hhh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.13, 0.14));
    let (pts, u) = catmull(&CTRL.iter().copied().map(|V3([x, y, z])| v(x, y, hhh + z)).collect::<Vec<_>>(), 300);
    let tang = gradient(&pts);
    let nn = pts.len() - 1;
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let (w, hh) = profile(u[i]);
        let rm = frame_at(tang[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, tang[i].len() * 1.8 + 0.4, hh), rm), 0.8));
    }
    ops.push(add(Ellipsoid(v(0.0, -5.0, hhh + 15.6), v(4.2, 4.8, 2.6), M3::ID), 2.0)); // shoulder hump
    ops.push(add(Ellipsoid(pts[pts.len() - 1] + v(0.0, 1.2, 0.4), v(1.0, 0.9, 0.9), M3::ID), 0.4)); // stub tail
    // chest brisket and belly line: a deeper keel between the forelegs, a fuller flank
    ops.push(add(Ellipsoid(v(0.0, -7.2, hhh + 7.0), v(3.4, 4.6, 2.6), M3::ID), 1.4));
    ops.push(add(Ellipsoid(v(0.0, 4.0, hhh + 7.8), v(3.8, 5.0, 2.4), M3::ID), 1.4));
    // head volumes (realism pass): a domed forehead behind a dished stop, a squared muzzle,
    // and heavy cheeks (the lower jaw is added after the fur pass)
    let ih = (0.12 * nn as f64) as usize;
    let rhh = frame_at(tang[ih]);
    let (hx, hy, hz) = (rhh.0[0], rhh.0[1], rhh.0[2]);
    ops.push(add(Ellipsoid(pts[ih] + hz * 1.5 + hy * 0.9, v(2.7, 2.2, 1.6), rhh), 0.9)); // forehead dome
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pts[ih] + hx * sx * 2.2 - hz * 0.6 + hy * 0.6, v(1.4, 1.8, 1.6), rhh), 0.8)); // cheek
    }
    let im = (0.03 * nn as f64) as usize;
    ops.push(add(Ellipsoid(pts[im] + hz * 0.35, v(1.55, 2.4, 1.0), rhh), 0.5)); // squared muzzle bridge
    // legs (realism pass): shorter and heavier; plantigrade hind feet
    let mut paws = Vec::new();
    let mut legsegs = Vec::new();
    for (y, front) in [(-6.6, true), (8.4, false)] {
        for sx in [-1.0, 1.0] {
            let sh = v(sx * 3.6, y, hhh + (if front { 9.0 } else { 9.4 }));
            let raised = front && sx == -1.0;
            if front {
                let el;
                let pw;
                if raised {
                    el = v(-7.4, y - 3.4, hhh + 9.6);
                    pw = v(-8.6, y - 7.8, hhh + 8.4);
                } else {
                    el = v(sx * 4.6, y + 0.6, hhh + 5.0); // elbow tucked back
                    pw = v(sx * 4.7, y - 1.6, hhh + 1.4);
                }
                let r0 = 3.2;
                let mass = v(3.8, 3.6, 3.8);
                ops.push(add(Ellipsoid(sh + v(sx * 0.3, 0.0, 0.0), mass, M3::ID), 1.4));
                ops.push(add(Sphere(el + v(sx * 0.2, 0.8, 0.2), r0 * 0.74), 0.5)); // point of the elbow
                ops.push(add(Cone(sh, el, r0, r0 * 0.82), 1.2));
                ops.push(add(Cone(el, pw, r0 * 0.86, r0 * 0.7), 0.6));
                // heavy forearm muscle below the elbow
                let fm = el + (pw - el) * 0.3 + v(sx * 0.3, -0.3, 0.0);
                ops.push(add(Ellipsoid(fm, v(2.3, 2.3, 2.4), M3::ID), 0.8));
                ops.push(add(
                    Ellipsoid(
                        pw + (if !raised { v(0.0, -1.0, -0.3) } else { v(-0.4, -1.0, 0.0) }),
                        if !raised { v(2.2, 2.5, 1.2) } else { v(2.0, 2.3, 1.3) },
                        if raised { rot(70.0, 0.0, -30.0) } else { M3::ID },
                    ),
                    0.5,
                ));
                legsegs.push((sh, el, r0));
                legsegs.push((el, pw, r0 * 0.8));
                paws.push((pw, front, raised));
            } else {
                // haunch, knee forward, heel low behind, a long flat foot from heel to toes
                let kn = v(sx * 4.4, y - 1.6, hhh + 5.4);
                let heel = v(sx * 4.5, y + 2.0, hhh + 1.9);
                let pw = v(sx * 4.6, y - 0.6, hhh + 1.3); // toe-end reference for the claws
                ops.push(add(Ellipsoid(sh + v(sx * 0.3, 0.6, 0.0), v(3.6, 4.2, 3.8), M3::ID), 1.4)); // haunch
                ops.push(add(Cone(sh, kn, 3.6, 2.7), 1.2));
                ops.push(add(Cone(kn, heel, 2.6, 1.6), 0.6));
                ops.push(add(Sphere(heel + v(0.0, 0.3, -0.1), 1.45), 0.4)); // heel
                ops.push(add(Ellipsoid(v(sx * 4.55, y + 0.9, hhh + 0.95), v(2.0, 3.2, 1.0), M3::ID), 0.5)); // plantigrade sole
                ops.push(add(Ellipsoid(pw + v(0.0, -1.0, -0.3), v(2.1, 1.6, 1.0), M3::ID), 0.4)); // toes
                legsegs.push((sh, kn, 3.4));
                legsegs.push((kn, heel, 2.2));
                paws.push((pw, front, raised));
            }
        }
    }
    let mut f = Field::from_ops(&ops, h, 2.4);
    // coat (realism pass): directional locks along the body, long over the hump and ruff and on
    // the backs of the legs, short on the face and paws
    // muzzle: velvet skull and cheeks neck ruff: long back and flanks: shaggy rump
    let mut regions = spline_regions(
        cfg,
        &pts,
        &u,
        profile,
        &[
            (0.0, 0.1, 0.32, 0.55, 0.05),
            (0.1, 0.22, 0.45, 0.9, 0.12),
            (0.22, 0.36, 1.2, 2.8, 0.26),
            (0.36, 0.7, 1.45, 2.4, 0.2),
            (0.7, 1.0, 1.05, 2.0, 0.22),
        ],
        seed,
        3,
        0.45,
    );
    // hump
    regions.push(LockFur::new(
        cfg,
        vec![(v(0.0, -9.0, hhh + 14.6), v(0.0, -1.0, hhh + 15.0), 4.6)],
        v(0.0, 0.8, -0.45).unit(),
        1.25,
        3.0,
        0.26,
        seed + 40,
    ));
    regions.extend(limb_regions(cfg, &legsegs, seed + 50, 1.15, 2.3, 0.2)); // legs: long, hanging
    // paws: short and close
    let soles: Vec<_> = paws.iter().map(|&(pw, ..)| (pw + v(0.0, 0.0, 1.6), pw + v(0.0, -1.6, -0.2), 1.6)).collect();
    regions.extend(limb_regions(cfg, &soles, seed + 70, 0.35, 0.55, 0.05));
    let body_fur = LockFur::new(cfg, Vec::new(), v(0.0, 0.9, -0.4), 1.3, 2.2, 0.2, seed + 90);
    let nose = pts[0] - hy * 0.3 + hz * 0.6;
    let mc = pts[(0.04 * nn as f64) as usize] - hz * 0.9;
    let quiet = vec![(pts[0], pts[im], 1.3), (mc + hy * 1.5, mc - hy * 1.6, 1.4)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.3);
    // claws, and pads on the raised paw's palm
    for (pw, front, raised) in paws.iter().copied() {
        for k in 0..5 {
            let a = (-36.0 + 18.0 * k as f64).to_radians();
            let ll;
            let b;
            let d;
            if raised {
                d = v(-0.5 + a.sin() * 0.9, -1.0, -0.2 + 0.3 * a.cos()).unit();
                b = pw + v(-0.4, -2.6, 0.0) + v(a.sin() * 1.7, 0.0, a.cos() * 0.4 - 0.2);
                ll = 3.0;
            } else {
                d = v(a.sin(), -a.cos(), 0.0);
                b = pw + v(a.sin() * 1.4, -2.8, -0.5);
                ll = if front { 2.0 } else { 1.5 };
            }
            let c1 = b + d * ll * 0.6 + v(0.0, 0.0, 0.25);
            let c2 = b + d * ll + v(0.0, 0.0, if !raised { -0.55 } else { -0.9 });
            f.add(Cone(b, c1, cfg.r_haft(0.5), cfg.r_haft(0.4)), 0.1);
            f.add(Cone(c1, c2, cfg.r_haft(0.4), cfg.r_feature(0.15)), 0.04);
        }
        if raised {
            // palm turned down and out: a broad metacarpal pad and five toe pads
            let rp = rot(70.0, 0.0, -30.0);
            let pc = pw + v(-0.4, -1.0, 0.0);
            let nrm = (rp * v(0.0, 0.0, -1.0)).unit();
            f.add(Ellipsoid(pc + nrm * 1.05, v(1.3, 0.8, 0.3), rp), 0.15);
            for k in 0..5 {
                let a = (-36.0 + 18.0 * k as f64).to_radians();
                let tp = pw + v(-0.4, -2.3, 0.0) + v(a.sin() * 1.5, 0.0, a.cos() * 0.4 - 0.2);
                f.add(Sphere(tp + nrm * 0.75, 0.42), 0.1);
            }
        }
    }
    // head: eyes, ears, nose pad, open jaws, canines, teeth, curled lips, tongue
    let (w, _) = profile(u[ih]);
    for sx in [-1.0, 1.0] {
        let e = pts[ih] + hx * sx * (w - 0.5) + hz * 1.3 - hy * 0.2;
        f.sub(Sphere(e, 0.55), 0.15);
        f.add(Sphere(e + hy * 0.15, 0.42), 0.05); // small eye
        f.add(Ellipsoid(e + hz * 0.6 - hy * 0.05, v(0.95, 0.6, 0.38), rhh), 0.3); // heavy brow
        let ea = pts[(0.2 * nn as f64) as usize] + hx * sx * 3.0 + hz * 3.0;
        f.add(Ellipsoid(ea, v(0.95, 0.6, 1.0), rhh), 0.3); // small round ear
        f.sub(Sphere(ea - hy * 0.45 + hx * sx * 0.1, 0.55), 0.1);
    }
    f.add(Ellipsoid(nose, v(1.1, 0.65, 0.75), rhh), 0.25); // broad nose pad
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(nose - hy * 0.6 + hx * sx * 0.45, 0.27), 0.03);
    }
    f.sub(Cone(nose - hy * 0.55 + hz * 0.1, nose - hy * 0.55 - hz * 0.7, 0.1, 0.1), 0.03); // philtrum
    // the roar (realism pass): a palate cut under the muzzle, a lower jaw hinged below the eye and
    // dropped 32 degrees, lips curled back off the teeth, and a tongue lying in the jaw
    let up = pts[(0.04 * nn as f64) as usize] - hz * 1.35; // underside of the upper jaw
    f.sub(Ellipsoid(up + hy * 0.4, v(1.05, 2.4, 0.5), rhh), 0.2); // palate
    let hinge = pts[(0.12 * nn as f64) as usize] - hz * 1.6 - hy * 0.2;
    let ja = 32.0_f64.to_radians();
    let dj = (-hy * ja.cos() - hz * ja.sin()).unit(); // along the jaw, forward and down
    let rj = M3([hx, -dj, hx.cross(-dj)]); // columns: side, back along the jaw, jaw top normal
    let nj = rj.0[2];
    let jt = hinge + dj * 4.4; // chin
    f.add(Cone(hinge, jt, 1.6, 1.05), 0.5);
    f.add(Ellipsoid(hinge + dj * 1.6 - nj * 0.45, v(1.35, 1.9, 0.8), rj), 0.5); // jaw belly
    f.sub(Ellipsoid(hinge + dj * 2.6 + nj * 0.85, v(0.85, 1.9, 0.42), rj), 0.15); // mouth floor
    f.add(Ellipsoid(hinge + dj * 2.5 + nj * 0.55, v(0.7, 1.6, 0.28), rj), 0.12); // tongue
    for sx in [-1.0, 1.0] {
        // rolled upper lip along the muzzle, drawn back and up at the corner; a lower lip on the jaw
        f.add(
            Cone(up + hx * sx * 1.35 - hy * 1.6, up + hx * sx * 1.6 + hy * 1.6 + hz * 0.35, cfg.r_haft(0.34), cfg.r_haft(0.3)),
            0.3,
        );
        f.add(
            Cone(
                jt + hx * sx * 0.75 + nj * 0.55 + dj * 0.2,
                hinge + dj * 1.2 + hx * sx * 1.25 + nj * 0.95,
                cfg.r_haft(0.3),
                cfg.r_haft(0.3),
            ),
            0.35,
        );
        // upper canine and cheek teeth, pointing down out of the palate rim
        let q = up + hx * sx * 0.95 - hy * 1.7 + hz * 0.1;
        f.add(Cone(q, q - hz * 1.0, cfg.r_feature(0.34), cfg.r_feature(0.1)), 0.05);
        for t in [0.1, 1.0] {
            let qu = up + hx * sx * 1.1 + hy * t + hz * 0.05;
            f.add(Cone(qu, qu - hz * 0.42, cfg.r_feature(0.22), cfg.r_feature(0.1)), 0.03);
        }
        // lower canine near the chin and cheek teeth, pointing up from the jaw
        let ql = jt + hx * sx * 0.62 + nj * 0.65 - dj * 0.35;
        f.add(Cone(ql, ql + nj * 0.95, cfg.r_feature(0.32), cfg.r_feature(0.1)), 0.05);
        for t in [1.2, 2.1] {
            let qj = hinge + dj * t + hx * sx * 0.95 + nj * 0.9;
            f.add(Cone(qj, qj + nj * 0.38, cfg.r_feature(0.22), cfg.r_feature(0.1)), 0.03);
        }
        let qi = up + hx * sx * 0.3 - hy * 2.05 + hz * 0.1; // upper incisors
        f.add(Cone(qi, qi - hz * 0.5, cfg.r_feature(0.17), cfg.r_feature(0.1)), 0.02);
    }
    f.floor(hhh - 0.6);
    let top = f.surface_point(v(0.0, -5.0, hhh + 14.0), v(0.0, 0.0, 1.0), 8.0).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // forest floor: torn rotten log with splinters and grubs, a salmon by a stream edge, ferns
    let tt = hhh + 0.1;
    let mut gops = Vec::new();
    let mut rng = Rng::new(seed);
    let lc = v(13.0, -6.0, tt + 2.0);
    let la = v(0.3, 1.0, 0.0).unit();
    let bark = Noise3::new(0.9, seed + 5);
    gops.push(add(
        Displace(Cyl::new(lc, la, 2.2, 6.0, 0.3), move |p: V3| 0.12 * bark.at(v(p[0] * 1.4, p[1] * 0.35, p[2] * 1.4)), 0.15),
        0.0,
    ));
    let rl = rot(0.0, 0.0, -17.0);
    gops.push(sub(Ellipsoid(lc + v(0.0, -1.0, 1.4), v(1.6, 3.2, 1.6), rl), 0.3)); // torn open
    for _ in 0..7 {
        // splinters standing up round the tear, and fallen ones
        let a = rng.uniform(0.0, 2.0 * PI);
        let p0 = lc + rl * v(1.6 * a.cos(), -1.0 + 2.8 * a.sin(), 1.2);
        let p1 = p0 + v(rng.uniform(-0.6, 0.6), rng.uniform(-0.6, 0.6), rng.uniform(0.8, 1.6));
        gops.push(add(Cone(p0, p1, cfg.r_haft(0.42), cfg.r_feature(0.24)), 0.05));
    }
    for k in 0..4 {
        let p0 = lc + v(-2.8 - 1.2 * k as f64 * 0.5, -4.0 + 1.6 * k as f64, -1.85);
        gops.push(add(Cone(p0, p0 + v(-1.4, 0.6 * (k as f64 - 1.5), 0.0), cfg.r_haft(0.4), cfg.r_feature(0.24)), 0.05));
    }
    for [gx, gy] in [[-3.2, -3.0], [-3.8, -1.2], [-2.6, 0.6], [-0.6, -2.2]] {
        // grubs spilling out
        let g0 = lc + v(gx, gy, -1.7);
        let ang = rng.uniform(0.0, 2.0 * PI);
        let dd = v(ang.cos(), ang.sin(), 0.0);
        for j in 0..4 {
            // a curled, segmented C
            let c = g0 + dd * 0.38 * j as f64 + dd.cross(v(0.0, 0.0, 1.0)) * 0.12 * j as f64 * j as f64;
            gops.push(add(Sphere(c, cfg.r_haft(0.32 - 0.02 * j as f64)), 0.08));
        }
    }
    // stream along the back left edge: water-smoothed stones in a bank round a smooth, flat pool
    let pool_c = v(-12.5, 9.0, hhh + 0.18);
    gops.push(add(Ellipsoid(pool_c, v(7.0, 4.2, 0.35), rot(0.0, 0.0, 35.0)), 0.0));
    for k in 0..13 {
        let a = (-60.0 + 300.0 * k as f64 / 12.0).to_radians();
        let c = pool_c + rot(0.0, 0.0, 35.0) * v(7.4 * a.cos(), 4.7 * a.sin(), 0.0);
        if c[0].hypot(c[1]) > 23.0 {
            continue;
        }
        let r = rng.uniform(0.8, 1.4);
        gops.push(add(
            Ellipsoid(v(c[0], c[1], hhh + 0.15), v(r, r * 0.8, r * 0.55), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
            0.2,
        ));
    }
    // salmon on the bank: a deep body, a hooked jaw, dorsal and adipose fins, a forked tail
    let rff = rot(0.0, 0.0, 40.0);
    let fc = v(-9.0, -2.0, tt + 0.8);
    gops.push(add(Ellipsoid(fc, v(0.9, 3.0, 0.95), rff), 0.0));
    gops.push(add(Ellipsoid(fc + rff * v(0.0, -3.0, -0.05), v(0.6, 0.9, 0.6), rff), 0.3)); // head
    // kype
    gops.push(add(
        Cone(fc + rff * v(0.0, -3.6, 0.1), fc + rff * v(0.0, -4.1, -0.25), cfg.r_haft(0.25), cfg.r_feature(0.12)),
        0.05,
    ));
    let ft = cfg.pick(0.72, 1.1); // fin and leaflet thickness (full)
    gops.push(add(Ellipsoid(fc + rff * v(0.0, -0.2, 0.95), v(ft / 2.0, 0.9, 0.5), rff), 0.1)); // dorsal fin
    gops.push(add(Ellipsoid(fc + rff * v(0.0, 1.9, 0.6), v(ft / 2.0, 0.35, 0.25), rff), 0.1)); // adipose fin
    let tb = fc + rff * v(0.0, 3.0, 0.0);
    gops.push(add(Cone(fc + rff * v(0.0, 2.2, 0.0), tb, 0.55, 0.32), 0.2)); // wrist of the tail
    for sz in [-1.0, 1.0] {
        let tp = tb + rff * v(0.0, 1.2, sz * 0.75);
        gops.push(add(Cone(tb, tp, 0.32, cfg.r_feature(0.15)), 0.08));
        gops.push(add(Ellipsoid((tb + tp) / 2.0, v(ft / 2.0, 0.6, 0.35), rff * rot(sz * 30.0, 0.0, 0.0)), 0.08));
    }
    let eye = fc + rff * v(0.55, -3.05, 0.2);
    gops.push(sub(Sphere(eye, 0.2), 0.02));
    // ferns: arching fronds with paired leaflets
    for [fx, fy, fa, fl] in [[17.0_f64, 4.0_f64, 200.0_f64, 6.0_f64], [15.0, 8.0, 160.0, 5.0], [-4.0, 18.5, 110.0, 5.0]] {
        let base_p = v(fx, fy, hhh + 0.1);
        let dirn = v(fa.to_radians().cos(), fa.to_radians().sin(), 0.0);
        let mid = base_p + dirn * fl * 0.5 + v(0.0, 0.0, 2.0);
        let tip = base_p + dirn * fl + v(0.0, 0.0, 0.6);
        gops.extend(bones::bezier_tube(base_p, mid, tip, cfg.r_haft(0.4), cfg.r_feature(0.26), 10, 0.05));
        let side = dirn.cross(v(0.0, 0.0, 1.0));
        for j in 1..9 {
            let t = j as f64 / 9.5;
            let c = base_p * (1.0 - t).powi(2) + mid * (2.0 * (1.0 - t) * t) + tip * (t * t);
            let ln = 2.2 * (1.0 - t) + 0.5;
            for s in [-1.0, 1.0] {
                let lc2 = c + side * s * ln * 0.55;
                let a = (side[1] * s + dirn[1] * 0.5).atan2(side[0] * s + dirn[0] * 0.5).to_degrees();
                gops.push(add(Ellipsoid(lc2, v(ln * 0.5, 0.42, ft / 2.0), rot(0.0, 0.0, a)), 0.05));
            }
        }
    }
    for (x, y, r) in [(16.0, 10.0, 0.9), (6.0, -19.0, 0.7), (-17.0, -8.0, 0.8)] {
        gops.push(add(Ellipsoid(v(x, y, hhh), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.11), 0.6);
    gf.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("top", top[2] - hhh)])
}
