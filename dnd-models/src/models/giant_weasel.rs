//! Giant Weasel (new monster), Medium, 25 mm base: a long, sinuous weasel caught mid-bound across a
//! woodland floor, back arched, head raised and jaws open, beside a bird's nest it has knocked down.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, rot, smoothstep, v};
use crate::kits::common::{capsule_weight, gradient};
use crate::kits::fur::{LockFur, catmull, frame_at, fur_pass, limb_regions, spline_regions_near};
use crate::kits::limbs::FlatCone;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CTRL: [V3; 12] = [
    v(-1.4, -10.6, 6.0),
    v(-1.0, -8.8, 6.3),
    v(-0.5, -6.8, 5.0),
    v(0.0, -4.6, 3.7),
    v(0.4, -1.6, 5.0),
    v(0.4, 1.4, 6.5),
    v(0.2, 4.0, 5.3),
    v(0.0, 5.8, 3.7),
    v(1.4, 8.0, 2.8),
    v(4.4, 9.4, 2.4),
    v(7.4, 8.0, 2.4),
    v(9.0, 5.0, 3.2),
];

fn profile(u: f64) -> (f64, f64) {
    // realism pass: a flatter, broader skull (wider than deep), the neck as thick as the head, a deep
    // chest tapering to the lean loin, and a tail that tapers from a thick root to a softly
    // pointed tip instead of swelling into a club at the end
    const K: [[f64; 3]; 15] = [
        [0.0, 0.3, 0.28],
        [0.03, 0.62, 0.5],
        [0.05, 0.95, 0.68],
        [0.09, 1.5, 1.0],
        [0.14, 1.25, 1.05],
        [0.22, 1.45, 1.45],
        [0.32, 1.75, 1.85],
        [0.42, 1.7, 1.7],
        [0.52, 1.55, 1.45],
        [0.6, 1.3, 1.2],
        [0.66, 0.9, 0.88],
        [0.8, 0.86, 0.86],
        [0.92, 0.8, 0.8],
        [0.97, 0.55, 0.55],
        [1.0, 0.22, 0.22],
    ];
    let col = |i: usize| K.map(|k| k[i]);
    (interp(u, &col(0), &col(1)), interp(u, &col(0), &col(2)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9;
    let diam = 25.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.075, 0.085));
    let (pts, u) = catmull(&CTRL.iter().copied().map(|V3([x, y, z])| v(x, y, hhh + z)).collect::<Vec<_>>(), 300);
    let tang = gradient(&pts);
    let nn = pts.len() - 1;
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let (w, hh) = profile(u[i]);
        let rm = frame_at(tang[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, tang[i].len() * 1.8 + 0.25, hh), rm), 0.45));
    }
    // legs (realism pass): short, in a bound. The forelegs reach forward to land, the left one
    // further ahead; the hind legs stretch back pushing off, heels raised.
    let (mut legs, mut legsegs) = (Vec::new(), Vec::new());
    for (ui, front) in [(0.24, true), (0.56, false)] {
        let i = (ui * nn as f64) as usize;
        let rm = frame_at(tang[i]);
        let (w, hh) = profile(ui);
        for sx in [-1.0, 1.0] {
            let sh = pts[i] + rm.0[0] * sx * w * 0.55 - rm.0[2] * hh * 0.35;
            let dz = sh[2] - hhh;
            let ft;
            let j1;
            let j2;
            let rr;
            if front {
                let reach = if sx == 1.0 { 2.9 } else { 2.1 };
                ft = v(sh[0] + sx * 0.45, sh[1] - reach, hhh + 0.5);
                j1 = v(sh[0] + sx * 0.25, sh[1] + 0.35, hhh + dz * 0.5); // elbow, tucked back
                j2 = v(ft[0], ft[1] + 0.55, hhh + 0.95); // wrist, reaching forward
                // shoulder blade and triceps
                ops.push(add(
                    Ellipsoid(sh + rm.0[2] * 0.45 + v(sx * 0.15, 0.1, 0.0), v(0.72, 1.1, 1.35), rot(-18.0, 0.0, 0.0)),
                    0.55,
                ));
                rr = [0.8, 0.6, 0.42, 0.38];
            } else {
                ft = v(sh[0] + sx * 0.4, sh[1] + (if sx == 1.0 { 2.4 } else { 1.9 }), hhh + 0.5);
                j1 = v(sh[0] + sx * 0.3, sh[1] - 0.5, hhh + dz * 0.5); // stifle
                j2 = v(ft[0], ft[1] + 0.35, hhh + 1.35); // hock, stretched back and raised
                ops.push(add(Ellipsoid(sh + v(sx * 0.1, 0.2, 0.4), v(0.75, 1.3, 1.3), rot(30.0, 0.0, 0.0)), 0.6)); // thigh
                rr = [1.05, 0.64, 0.42, 0.38];
            }
            ops.push(add(Cone(sh, j1, rr[0], rr[1]), 0.6));
            if front {
                ops.push(add(Sphere(j1 + v(0.0, 0.12, 0.0), rr[1] * 0.8), 0.3));
            }
            ops.push(add(Cone(j1, j2, rr[1], rr[2]), 0.3));
            ops.push(add(Cone(j2, ft + v(0.0, 0.1, 0.25), rr[2], rr[3]), 0.25));
            ops.push(add(Ellipsoid(ft + v(0.0, -0.35, -0.08), v(0.55, 0.8, 0.36), M3::ID), 0.25));
            for tk in 0..4 {
                // toe beads
                let tx = (tk as f64 - 1.5) * 0.27;
                ops.push(add(Sphere(ft + v(tx, -0.95 + 0.08 * (tk as f64 - 1.5).abs(), -0.12), 0.2), 0.12));
            }
            legs.push(ft);
            legsegs.push((sh, j1, rr[0]));
            legsegs.push((j1, j2, rr[1]));
            legsegs.push((j2, ft, rr[2]));
        }
    }
    let mut f = Field::from_ops(&ops, h, 1.6);
    // coat (realism pass): short, sleek lock fur following the body (canine.fur_pass), longer and
    // fluffier on the tail, and a finer, flatter texture on the tail tip (the dark tip, shown by a
    // change of texture)
    // face neck and body: short, sleek tail: fluffy dark tip: fine
    let mut regions = spline_regions_near(
        cfg,
        &pts,
        &u,
        profile,
        &[
            (0.0, 0.1, 0.18, 0.3, 0.015),
            (0.1, 0.62, 0.3, 0.85, 0.045),
            (0.62, 0.92, 0.42, 1.1, 0.09),
            (0.92, 1.0, 0.2, 0.35, 0.02),
        ],
        seed,
        4,
        0.3,
        0.6,
    );
    regions.extend(limb_regions(cfg, &legsegs, seed + 40, 0.22, 0.4, 0.02));
    let body_fur = LockFur::new(cfg, Vec::new(), v(0.0, 0.9, -0.4), 0.3, 0.85, 0.04, seed + 70);
    let quiet = vec![(pts[0], pts[(0.03 * nn as f64) as usize], 0.6)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.5);
    // pale belly and throat bib (realism pass): a colour-break line as a shallow step (the pale
    // underside sits 0.06 mm proud of the darker back), not a raised band
    let mut caps = Vec::new();
    for i in ((0.04 * nn as f64) as usize..(0.58 * nn as f64) as usize).step_by(6) {
        let rm = frame_at(tang[i]);
        let (w, hh) = profile(u[i]);
        caps.push((
            pts[i] - rm.0[2] * hh * 0.85,
            pts[(i + 6).min(nn)] - frame_at(tang[(i + 6).min(nn)]).0[2] * hh * 0.85,
            w * 0.62,
        ));
    }
    let step = cfg.pick(0.06, 0.0);
    f.ripple(0.5, |p| -step * smoothstep(0.45, 0.55, capsule_weight(p, &caps)));
    // feet claws
    for ft in legs {
        for k in 0..4 {
            let a = (-30.0 + 20.0 * k as f64).to_radians();
            let d = v(a.sin(), -a.cos(), 0.0);
            let b = ft + v((k as f64 - 1.5) * 0.27, -1.05, -0.12) + d * 0.1;
            f.add(Cone(b, b + d * 0.5 + v(0.0, 0.0, -0.22), cfg.r_haft(0.18), cfg.r_feature(0.08)), 0.03);
        }
    }
    // head (realism pass): a pointed muzzle with the mouth open on small teeth, beady eyes with a
    // highlight bump, round ears set low, a nose pad, and whiskers (resin)
    let ih = (0.06 * nn as f64) as usize;
    let rhh = frame_at(tang[ih]);
    let (hx, hy, hz) = (rhh.0[0], rhh.0[1], rhh.0[2]);
    let (w, _) = profile(u[ih]);
    for sx in [-1.0, 1.0] {
        let e = pts[ih] + hx * sx * (w - 0.22) + hz * 0.32;
        f.add(Sphere(e, 0.32), 0.05);
        f.add(Sphere(e + hx * sx * 0.18 - hy * 0.12 + hz * 0.14, 0.14), 0.02); // highlight bump
        let ea = pts[(0.11 * nn as f64) as usize] + hx * sx * 1.4 + hz * 0.6;
        f.add(Ellipsoid(ea, v(0.32, 0.55, 0.55), rhh), 0.15);
        f.sub(Sphere(ea - hy * 0.27 + hx * sx * 0.1, 0.22), 0.04);
        let wp = pts[(0.02 * nn as f64) as usize] + hx * sx * 0.36 - hz * 0.05;
        f.add(Sphere(wp, 0.24), 0.12); // whisker pad
    }
    if !cfg.fdm {
        // whiskers: fine raised strands laid along the muzzle sides, fanning back
        let (i0, i1) = ((0.015 * nn as f64) as usize, (0.075 * nn as f64) as usize);
        let (r0, r1) = (frame_at(tang[i0]), frame_at(tang[i1]));
        let (w0, w1) = (profile(u[i0]).0, profile(u[i1]).0);
        for sx in [-1.0, 1.0] {
            for [zz0, zz1] in [[0.05, 0.35], [-0.05, 0.0], [-0.15, -0.4]] {
                let a0 = pts[i0] + r0.0[0] * sx * (w0 - 0.12) + r0.0[2] * zz0;
                let a1 = pts[i1] + r1.0[0] * sx * (w1 - 0.12) + r1.0[2] * zz1;
                f.add(Cone(a0, a1, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.02);
            }
        }
    }
    f.add(Sphere(pts[0] - hy * 0.12 + hz * 0.08, 0.3), 0.08); // nose pad
    let up = pts[(0.03 * nn as f64) as usize] - hz * 0.32;
    f.sub(Ellipsoid(up + hy * 0.15, v(0.32, 0.9, 0.18), rhh), 0.05); // palate
    let hinge = pts[(0.07 * nn as f64) as usize] - hz * 0.45;
    let ja = 30.0_f64.to_radians();
    let dj = (-hy * ja.cos() - hz * ja.sin()).unit();
    let nj = hx.cross(-dj);
    let jt = hinge + dj * 1.5;
    f.add(Cone(hinge, jt, 0.5, cfg.r_haft(0.45)), 0.2);
    for sx in [-1.0, 1.0] {
        let q = up + hx * sx * 0.25 - hy * 0.55;
        f.add(Cone(q, q - hz * 0.45, cfg.r_feature(0.15), cfg.r_feature(0.1)), 0.02); // upper canine
        let ql = jt + hx * sx * 0.2 + nj * 0.2 - dj * 0.15;
        f.add(Cone(ql, ql + nj * 0.4, cfg.r_feature(0.15), cfg.r_feature(0.1)), 0.02); // lower canine
    }
    f.floor(hhh - 0.6);
    let top = f.surface_point(pts[(0.4 * pts.len() as f64) as usize], v(0.0, 0.0, 1.0), 4.0).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // woodland floor (realism pass): a bird's nest knocked onto its side with a broken shell and a
    // whole egg spilled from it, fallen leaves, grass tufts, a mushroom, a twig and pebbles
    let tt = hhh + 0.1;
    let mut gops = Vec::new();
    let nc = v(-6.6, -6.4, tt + 1.2); // nest on its side, mouth towards the weasel
    let rn = rot(70.0, 0.0, -35.0);
    let nax = rn.0[2];
    let mut rng = Rng::new(seed);
    gops.push(add(Ellipsoid(nc, v(1.9, 1.9, 1.2), rn), 0.0));
    if !cfg.fdm {
        // the cup, 0.6 mm walls (FDM keeps a solid nest, its walls would be too thin)
        gops.push(sub(Ellipsoid(nc + nax * 0.6, v(1.35, 1.35, 1.0), rn), 0.1));
    }
    for k in 0..16 {
        // woven twigs round the rim and over the outside
        let a = 2.0 * PI * k as f64 / 16.0 + rng.uniform(-0.2, 0.2);
        let r = 1.95;
        let c = nc + rn * v(r * a.cos(), r * a.sin(), rng.uniform(-0.6, 0.6));
        let t = rn * v(-a.sin(), a.cos(), rng.uniform(-0.4, 0.4));
        gops.push(add(Cone(c - t * 0.9, c + t * 0.9, cfg.r_haft(0.3), cfg.r_haft(0.26)), 0.05));
    }
    for _ in 0..3 {
        // stray twigs fallen out
        let c = nc + v(rng.uniform(-2.5, 2.5), rng.uniform(1.5, 2.8), -1.0);
        let a = rng.uniform(0.0, PI);
        let t = v(a.cos(), a.sin(), 0.0);
        gops.push(add(Cone(c - t * 0.9, c + t * 0.9, cfg.r_haft(0.28), cfg.r_haft(0.24)), 0.05));
    }
    gops.push(add(Ellipsoid(v(-4.0, -9.2, tt + 0.9), v(0.95, 1.25, 0.95), rot(80.0, 0.0, 20.0)), 0.0)); // whole egg
    let shc = v(-8.6, -3.4, tt + 0.6); // broken shell halves
    for d in [v(0.0, 0.0, 0.0), v(1.5, 1.2, 0.0)] {
        let c = shc + d;
        gops.push(add(Ellipsoid(c, v(0.95, 0.95, 0.75), M3::ID), 0.0));
        if !cfg.fdm {
            gops.push(sub(Ellipsoid(c + v(0.0, 0.0, 0.55), v(0.4, 0.4, 0.6), M3::ID), 0.05)); // hollow, 0.55 mm walls
        }
    }
    for _ in 0..7 {
        // fallen leaves
        let c = v(rng.uniform(-9.0, 9.0), rng.uniform(-9.0, 9.0), tt + 0.15);
        if c[0].hypot(c[1]) > 10.0 || c[0].hypot(c[1]) < 4.0 {
            continue;
        }
        let a = rng.uniform(0.0, 180.0);
        gops.push(add(Ellipsoid(c, v(0.9, 1.7, cfg.pick(0.3, 0.5)), rot(0.0, 0.0, a)), 0.1));
    }
    for [gx, gy] in [[7.4, -6.2], [-9.4, 3.6], [4.0, 9.6], [9.6, 2.0]] {
        // grass tufts
        let g0 = v(gx, gy, hhh + 0.05);
        for k in 0..7 {
            let a = 2.0 * PI * k as f64 / 7.0 + rng.uniform(-0.3, 0.3);
            let lean = v(a.cos() * 0.22, a.sin() * 0.22, 1.0);
            let ll = rng.uniform(2.0, 3.0);
            let mid = g0 + lean * ll * 0.55;
            let tip = g0 + (lean + v(a.cos() * 0.35, a.sin() * 0.35, 0.0)).unit() * ll;
            let side = v(-a.sin(), a.cos(), 0.0); // blade faces outward, flat across the tangent
            let t_bl = cfg.pick(0.72, 1.1);
            gops.push(add(FlatCone::new(g0, mid, cfg.pick(0.5, 0.62), cfg.pick(0.4, 0.56), t_bl, side).rounded(0.08), 0.05));
            gops.push(add(FlatCone::new(mid, tip, cfg.pick(0.4, 0.56), cfg.pick(0.34, 0.54), t_bl, side).rounded(0.08), 0.03));
        }
    }
    let mc = v(8.4, 5.8, hhh); // mushroom: a stem, a domed cap with a lip, and a small one beside it
    gops.push(add(Cone(mc, mc + v(0.0, 0.0, 1.9), cfg.r_haft(0.5), cfg.r_haft(0.42)), 0.1));
    gops.push(add(Ellipsoid(mc + v(0.0, 0.0, 2.1), v(1.25, 1.25, 0.65), M3::ID), 0.15));
    if !cfg.fdm {
        // gill hollow under the cap (FDM: solid cap)
        gops.push(sub(Ellipsoid(mc + v(0.0, 0.0, 1.55), v(0.95, 0.95, 0.35), M3::ID), 0.1));
    }
    // stem through the gill cut
    gops.push(add(Cone(mc + v(0.0, 0.0, 0.5), mc + v(0.0, 0.0, 2.0), cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.1));
    let m2 = mc + v(-1.3, 0.9, 0.0);
    gops.push(add(Cone(m2, m2 + v(0.0, 0.0, 0.9), cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.1));
    gops.push(add(Ellipsoid(m2 + v(0.0, 0.0, 1.05), v(0.7, 0.7, 0.42), M3::ID), 0.12));
    gops.push(add(Cone(v(6.0, -8.0, tt + 0.35), v(9.0, -4.0, tt + 0.35), cfg.r_haft(0.4), cfg.r_haft(0.3)), 0.1)); // twig
    for (x, y, r) in [(-9.0, -0.5, 0.7), (3.0, -10.0, 0.6)] {
        gops.push(add(Ellipsoid(v(x, y, hhh), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(hhh - 0.6);
    gf.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.2)));
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("top", top[2] - hhh)])
}
