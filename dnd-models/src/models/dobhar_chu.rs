//! Dobhar-chú, Large, 50 mm base: the "water hound" of Irish folklore, a huge otter-like beast of the loughs, larger
//! and fiercer than any otter, said to be the king of otters. In the best-known tale it seized a woman who had gone
//! down to wash at the shore of Glenade Lough in Co. Leitrim, and its mate rose whistling out of the water after her
//! husband. Here it heaves itself out of the lough onto a shore rock, forepaws planted, head raised and jaws open,
//! with the woman's washing left behind on the stones.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, rot, v, M3, V3};
use crate::kits::common::{gradient, largest};
use crate::kits::fur::{LockFur, catmull, frame_at, fur_pass, limb_regions, spline_regions};
use crate::kits::limbs::FlatCone;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1722;

const CTRL: [V3; 13] = [
    v(0.0, -18.6, 15.6),
    v(0.0, -16.4, 16.6),
    v(0.0, -13.8, 16.4),
    v(0.0, -11.4, 14.6),
    v(0.0, -8.6, 12.4),
    v(0.0, -5.0, 10.4),
    v(0.0, -1.2, 7.6),
    v(0.3, 2.8, 4.8),
    v(0.9, 6.6, 2.7),
    v(2.4, 10.4, 1.9),
    v(5.4, 13.8, 1.7),
    v(9.6, 15.4, 1.8),
    v(13.8, 13.8, 2.4),
];

const WATER: f64 = 2.0;

/// (half width, half height) of the body section in mm at u (0 = nose, 1 = tail tip).
fn profile(u: f64) -> (f64, f64) {
    let k = [
        (0.0, 0.6, 0.55),
        (0.025, 1.5, 1.25),
        (0.05, 2.3, 1.75),
        (0.085, 3.0, 2.15),
        (0.12, 3.1, 2.3),
        (0.16, 3.0, 2.6),
        (0.22, 3.3, 3.1),
        (0.3, 3.9, 3.6),
        (0.4, 4.1, 3.7),
        (0.5, 3.8, 3.4),
        (0.57, 3.1, 2.6),
        (0.65, 2.5, 1.7),
        (0.78, 1.8, 1.15),
        (0.9, 1.2, 0.8),
        (1.0, 0.45, 0.4),
    ];
    let us = k.map(|q| q.0);
    (interp(u, &us, &k.map(|q| q.1)), interp(u, &us, &k.map(|q| q.2)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(cfg.pick(0.12, 0.13));
    let wz = h + WATER;
    let (pts, u) = catmull(&CTRL.map(|p| p + v(0.0, 0.0, h)), 360);
    let tang = gradient(&pts);
    let n = pts.len() - 1;
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let (w, hh_) = profile(u[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, tang[i].len() * 1.8 + 0.4, hh_), frame_at(tang[i])), 0.9));
    }
    // forelegs: short and thick, the paws planted on the shore rock
    let rock_top = h + 6.0;
    let (mut legsegs, mut paws) = (Vec::new(), Vec::new());
    let i_sh = (0.27 * n as f64) as usize;
    let rs = frame_at(tang[i_sh]);
    for sx in [-1.0f64, 1.0] {
        let sh = pts[i_sh] + rs.0[0] * sx * 2.6 - rs.0[2] * 1.6;
        let el = v(sx * 3.6, sh[1] + 0.6, sh[2] - 3.2);
        let wr = v(sx * 3.9, sh[1] - (if sx < 0.0 { 2.0 } else { 1.2 }), rock_top + 1.1);
        ops.push(add(Ellipsoid(sh + v(sx * 0.3, 0.3, 0.8), v(1.8, 2.4, 2.8), rot(-20.0, 0.0, 0.0)), 1.0)); // shoulder
        ops.push(add(Cone(sh, el, 1.9, 1.5), 0.9));
        ops.push(add(Cone(el, wr, 1.5, 1.15), 0.6));
        let pc = wr + v(sx * 0.15, -1.0, -0.65);
        ops.push(add(Ellipsoid(pc, v(1.6, 1.9, 0.62), rot(0.0, 0.0, sx * 8.0)), 0.5)); // webbed paw
        for tk in 0..5 {
            let a = (sx * 8.0 + (tk as f64 - 2.0) * 17.0).to_radians();
            let dd = v(a.sin(), -a.cos(), 0.0);
            ops.push(add(Sphere(pc + dd * 1.75 + v(0.0, 0.0, 0.05), 0.42), 0.2)); // toe beads
        }
        paws.push((pc, sx));
        legsegs.extend([(sh, el, 1.9), (el, wr, 1.5)]);
    }
    // haunches breaking the surface, the hind legs below it
    let i_hp = (0.52 * n as f64) as usize;
    let rh_ = frame_at(tang[i_hp]);
    for sx in [-1.0, 1.0] {
        let hp = pts[i_hp] + rh_.0[0] * sx * 2.4;
        ops.push(add(Ellipsoid(hp + v(sx * 0.4, 0.0, -0.6), v(2.0, 3.0, 2.6), rot(25.0, 0.0, 0.0)), 1.0));
        ops.push(add(Cone(hp, v(sx * 4.0, hp[1] - 1.0, h + 0.2), 1.8, 1.3), 0.8));
    }
    let mut f = Field::from_ops(&ops, hh, 2.0);
    // coat: short, sleek, wet fur lying back along the body
    let mut regions = spline_regions(
        cfg,
        &pts,
        &u,
        profile,
        &[(0.0, 0.06, 0.3, 0.5, 0.02), (0.06, 0.2, 0.5, 1.1, 0.07), (0.2, 0.55, 0.6, 1.5, 0.1), (0.55, 1.0, 0.45, 0.9, 0.05)],
        SEED,
        5,
        0.2,
    );
    regions.extend(limb_regions(cfg, &legsegs, SEED + 40, 0.45, 0.9, 0.06));
    let body_fur = LockFur::new(cfg, vec![], v(0.0, 0.9, -0.4), 0.55, 1.3, 0.08, SEED + 70);
    let quiet = [
        &[(pts[0], pts[(0.03 * n as f64) as usize], 1.2)][..],
        &paws.iter().map(|&(pc, _)| (pc, pc + v(0.0, -1.8, 0.0), 1.4)).collect::<Vec<_>>()[..],
    ]
    .concat();
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.9);
    // claws
    for &(pc, sx) in &paws {
        for tk in 0..5 {
            let a = (sx * 8.0 + (tk as f64 - 2.0) * 17.0).to_radians();
            let dd = v(a.sin(), -a.cos(), 0.0);
            let b = pc + dd * 2.05 + v(0.0, 0.0, 0.05);
            f.add(Cone(b, b + dd * 0.75 + v(0.0, 0.0, -0.35), cfg.r_haft(0.24), cfg.r_feature(0.1)), 0.04);
        }
    }
    // head: beady eyes, small round ears, nose pad, whisker pads and whiskers, the jaws open
    let ih = (0.07 * n as f64) as usize;
    let rh_0 = frame_at(tang[ih]);
    let (hx, hy, hz) = (rh_0.0[0], rh_0.0[1], rh_0.0[2]);
    let (w, _) = profile(u[ih]);
    for sx in [-1.0, 1.0] {
        let e = pts[ih] + hx * sx * (w - 0.55) + hz * 0.95 - hy * 0.3;
        f.add(Sphere(e, 0.62), 0.1);
        f.add(Sphere(e + hx * sx * 0.32 - hy * 0.25 + hz * 0.28, 0.24), 0.03); // highlight bump
        let ea = pts[(0.125 * n as f64) as usize] + hx * sx * 2.75 + hz * 1.3;
        f.add(Ellipsoid(ea, v(0.55, 0.75, 0.8), rh_0), 0.25); // small round ear set low
        f.sub(Sphere(ea - hy * 0.45 + hx * sx * 0.15, 0.36), 0.06);
        let wp = pts[(0.022 * n as f64) as usize] + hx * sx * 0.95 - hz * 0.15;
        f.add(Sphere(wp, 0.7), 0.25); // whisker pad
        for zz in [0.3, -0.05, -0.4] {
            // whisker pores
            f.sub(Sphere(wp + hx * sx * 0.55 + hz * zz - hy * 0.1, 0.12), 0.02);
        }
    }
    if !cfg.fdm {
        // whiskers: raised strands laid along the cheeks, fanning back
        let (i0, i1) = ((0.02 * n as f64) as usize, (0.09 * n as f64) as usize);
        let (r0, r1) = (frame_at(tang[i0]), frame_at(tang[i1]));
        let (w0, w1) = (profile(u[i0]).0, profile(u[i1]).0);
        for sx in [-1.0, 1.0] {
            for (zz0, zz1) in [(0.25, 0.85), (0.0, 0.1), (-0.25, -0.75)] {
                let a0 = pts[i0] + r0.0[0] * sx * (w0 - 0.1) + r0.0[2] * zz0;
                let a1 = pts[i1] + r1.0[0] * sx * (w1 - 0.15) + r1.0[2] * zz1;
                f.add(Cone(a0, a1, cfg.r_feature(0.18), cfg.r_feature(0.16)), 0.03);
            }
        }
    }
    f.add(Ellipsoid(pts[0] - hy * 0.2 + hz * 0.3, v(0.75, 0.5, 0.45), rh_0), 0.15); // nose pad
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pts[0] - hy * 0.55 + hz * 0.3 + hx * sx * 0.32, 0.17), 0.03); // nostrils
    }
    let up_ = pts[(0.035 * n as f64) as usize] - hz * 0.95;
    f.sub(Ellipsoid(up_ + hy * 0.3, v(0.95, 2.1, 0.5), rh_0), 0.1); // palate
    let hinge = pts[(0.09 * n as f64) as usize] - hz * 1.2;
    let ja = 34.0f64.to_radians();
    let dj = (-hy * ja.cos() - hz * ja.sin()).unit();
    let nj = hx.cross(-dj);
    let jt = hinge + dj * 3.4;
    f.add(Cone(hinge, jt, 1.25, cfg.r_haft(0.85)), 0.4); // lower jaw
    f.add(Ellipsoid(hinge + dj * 1.6 - nj * 0.3, v(1.3, 0.9, 1.6), rh_0), 0.4); // chin and throat
    for sx in [-1.0, 1.0] {
        let q = up_ + hx * sx * 0.62 - hy * 1.25;
        f.add(Cone(q, q - hz * 0.95, cfg.r_feature(0.28), cfg.r_feature(0.12)), 0.03); // upper canine
        let ql = jt + hx * sx * 0.48 + nj * 0.45 - dj * 0.35;
        f.add(Cone(ql, ql + nj * 0.85, cfg.r_feature(0.26), cfg.r_feature(0.12)), 0.03); // lower canine
        for t in [0.3, 0.55] {
            // cheek teeth along the jaw
            let qt = hinge + dj * (3.4 * t + 0.8) + hx * sx * 0.75 + nj * 0.6;
            f.add(Cone(qt, qt + nj * 0.35, cfg.r_feature(0.22), cfg.r_feature(0.14)), 0.03);
        }
    }
    // clip at the water: the lough surface covers everything below it
    f.map(|p, d| d.max(wz - 0.5 - p[2]));
    let top = f.surface_point(pts[(0.12 * n as f64) as usize], v(0.0, 0.0, 1.0), 6.0);
    let head_top = top.map_or(0.0, |p| p[2] - h);
    let m_body = f.to_solid()?;
    // ground: the lough over the back, a shingle shore in front, the shore rock and the washing
    let mut rng = Rng::new(SEED);
    let wn = Noise3::new(1.4, SEED + 7);
    let shore = |x: f64| -1.2 + 1.4 * (0.21 * x + 0.8).sin() + 0.5 * (0.53 * x + 2.0).sin();
    let rings = [(0.6, 5.2, 1.0), (1.8, 9.0, 0.7), (13.0, 13.6, 0.8), (-12.0, 12.0, 0.5)];
    let water = move |p: V3| {
        let mut rip = 0.06 * wn.at(v(p[0], p[1], p[2] * 0.0 + 1.0));
        for &(rx, ry, a) in &rings {
            let q = ((p[0] - rx).powi(2) + (p[1] - ry).powi(2)).sqrt();
            rip = rip + a * 0.16 * (q * 2.0 * PI / 1.8).cos() * (-q / 4.0).exp();
        }
        // the surface shelves down to the shingle at the water's edge instead of ending in a step
        let level = h + 0.25 + (WATER - 0.25) * ((p[1] - shore(p[0])) / 3.5).clamp(0.0, 1.0).powf(0.7);
        (p[2] - (level + rip)).max((h - 0.6 - p[2]).max(shore(p[0]) - 0.6 - p[1]))
    };
    let mut gops = vec![add(Func(water, v(-r_top, -6.0, h - 0.7), v(r_top, r_top, wz + 0.6)), 0.0)];
    let crag = |nn: Noise3| move |p: V3| 0.5 * nn.at(p) - 0.2 * nn.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)).abs();
    // the shore rock under the forepaws: a broad, flat-topped boulder
    gops.push(add(
        Displace(Ellipsoid(v(0.0, -12.0, h + 2.6), v(7.0, 4.6, 3.6), rot(4.0, -3.0, 8.0)), crag(Noise3::new(2.2, SEED + 4)), 0.6),
        0.0,
    ));
    gops.push(add(Displace(Ellipsoid(v(-1.0, -12.4, h + 3.9), v(5.6, 3.6, 2.2), M3::ID), crag(Noise3::new(1.8, SEED + 5)), 0.35), 0.8));
    gops.push(add(Displace(Ellipsoid(v(5.4, -8.0, h + 1.0), v(2.6, 2.2, 1.8), M3::ID), crag(Noise3::new(1.5, SEED + 6)), 0.4), 0.5));
    // shingle along the shore
    for _ in 0..40 {
        let (x, y) = (rng.uniform(-r_top, r_top), rng.uniform(-r_top, 2.5));
        if x.hypot(y) > r_top - 1.2 || y > shore(x) + 1.6 || (x / 8.0).hypot((y + 12.0) / 5.4) < 1.0 {
            continue;
        }
        if (x + 11.5).hypot(y + 9.5) < 5.0 {
            // keep clear of the washing stone
            continue;
        }
        let r = rng.uniform(0.6, 1.3);
        gops.push(add(Ellipsoid(v(x, y, h + 0.05), v(r, r * rng.uniform(0.6, 0.9), r * 0.5), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.2));
    }
    // the washing stone with the washing left on it: a folded linen cloth and a wooden washing beetle
    let ws = v(-11.5, -9.5, h);
    gops.push(add(
        Displace(Cuboid(ws + v(0.0, 0.0, 0.8), v(4.2, 3.2, 1.2), 0.9, rot(0.0, 0.0, -18.0)), crag(Noise3::new(1.6, SEED + 8)), 0.3),
        0.3,
    ));
    let rw = rot(0.0, 0.0, -24.0);
    let st = h + 2.0; // top of the washing stone
    let cc = ws + rw * v(-0.6, 0.4, 0.0);
    let fold_t = cfg.pick(0.5, 0.7);
    for k in 0..3 {
        // three layers of the folded cloth, each a little smaller
        gops.push(add(
            Cuboid(
                cc + rw * v(0.1 * k as f64, -0.08 * k as f64, 0.0) + v(0.0, 0.0, st + fold_t * (k as f64 + 0.5)),
                v(2.4 - 0.15 * k as f64, 1.8 - 0.1 * k as f64, fold_t * 0.5),
                0.25,
                rw,
            ),
            0.08,
        ));
    }
    // a corner of the cloth hanging over the stone edge, draped to the shingle
    let hc0 = cc + rw * v(-2.3, -1.2, 0.0) + v(0.0, 0.0, st + 0.3);
    gops.push(add(Cuboid(hc0 + rw * v(-0.5, -0.3, -0.8), v(0.55, 1.3, 1.2), 0.25, rw * rot(0.0, 25.0, 0.0)), 0.2));
    // washing beetle: a flat paddle with a round handle, lying across the stone toward the water
    let rb = rot(0.0, 0.0, 40.0);
    let bc = ws + rb * v(0.0, -2.6, 0.0) + v(2.6, 0.6, st + 0.5);
    gops.push(add(Cuboid(bc, v(1.1, 2.4, 0.42), 0.3, rb), 0.0));
    let hd = rb * v(0.0, 1.0, 0.0);
    gops.push(add(Cone(bc + hd * 2.3, bc + hd * 5.2 + v(0.0, 0.0, -0.4), cfg.r_haft(0.5), cfg.r_haft(0.42)), 0.15));
    gops.push(add(Sphere(bc + hd * 5.3 + v(0.0, 0.0, -0.42), cfg.r_haft(0.55)), 0.1)); // knob
    gops.push(add(Cone(bc + hd * 5.2 + v(0.0, 0.0, -0.4), bc + hd * 5.3 + v(0.0, 0.0, -1.4), cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.1));
    // reeds in the water at the back right
    for (rx, ry, nn) in [(-14.0, 9.0, 9), (-8.0, 17.0, 6)] {
        for k in 0..nn {
            let a = 2.0 * PI * k as f64 / nn as f64 + rng.uniform(-0.3, 0.3);
            let g0 = v(rx + rng.uniform(-1.2, 1.2), ry + rng.uniform(-1.2, 1.2), wz - 0.4);
            let lean = v(a.cos() * 0.09, a.sin() * 0.09, 1.0);
            let l = rng.uniform(6.0, 10.5);
            let mid = g0 + lean * l * 0.55;
            let tip = g0 + (lean + v(a.cos() * 0.12, a.sin() * 0.12, 0.0)).unit() * l;
            let side = v(-a.sin(), a.cos(), 0.0);
            let t_bl = cfg.pick(0.8, 1.15);
            gops.push(add(FlatCone::new(g0, mid, cfg.pick(0.75, 0.9), cfg.pick(0.6, 0.8), t_bl, side).rounded(0.1), 0.06));
            gops.push(add(FlatCone::new(mid, tip, cfg.pick(0.6, 0.8), cfg.pick(0.4, 0.7), t_bl, side).rounded(0.1), 0.04));
        }
        let c = v(rx + 0.2, ry, wz + 8.0);
        gops.push(add(Cone(v(rx + 0.2, ry, wz - 0.4), c, cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.1)); // a bulrush
        gops.push(add(Ellipsoid(c + v(0.0, 0.0, 1.4), v(0.75, 0.75, 1.7), M3::ID), 0.15));
        gops.push(add(Cone(c + v(0.0, 0.0, 2.9), c + v(0.0, 0.0, 4.0), cfg.r_haft(0.4), cfg.r_feature(0.2)), 0.05));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.map(|p, d| d.max(h - 0.7 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.15)));
    let base = textured_base(d, Style::Rocky, SEED, cfg)?;
    // `largest` drops any crumb that does not touch the figure or the base
    Ok(Built { info: vec![("head_top", head_top)], ..largest(base.union(&ground.to_solid()?).union(&m_body)).into() })
}
