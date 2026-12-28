//! Bearded Devil, Medium, 25 mm base: a lean fiend of the Hells' shock troops striding forward with a
//! saw-toothed glaive levelled at chest height in both clawed hands, its beard of writhing, barbed tentacles
//! squirming from its chin, its tail lashing behind.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::monster::num::Cells;
use crate::kits::parts::Slab;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Rotation whose local Z axis is ax.
fn fz(ax: V3) -> M3 {
    let z = ax.unit();
    let x = (if z[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5252;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.085);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 1.4, zz(11.8)),
        pelvis_rot: v(10.0, 0.0, 6.0),
        chest_rot: v(14.0, 0.0, 12.0),
        head_rot: v(-10.0, 0.0, -8.0),
        span_mul: 0.95,
        head_scale: 1.02,
        ankle: Sides(v(-2.6, 4.6, zz(2.0)), v(2.6, -2.6, zz(2.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-2.2, 1.0, zz(12.6)), v(0.9, -3.4, zz(14.6))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.6), v(0.9, 0.3, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.6, 0.92);
    let mut det = Vec::new();
    let rc = jt.rc;
    let pc = |q: V3| jt.chest + rc * (q * s);
    for sx in [-1.0, 1.0] {
        // sinewy musculature: pectorals, abdominal blocks, lats, quads and calves
        ops.push(add(Ellipsoid(pc(v(sx * 1.4, -1.35, 0.7)), v(1.35, 0.7, 0.95) * s, rc), 0.4));
        ops.push(add(Ellipsoid(pc(v(sx * 2.3, 0.7, 0.2)), v(0.9, 1.0, 1.9) * s, rc * rot(0.0, -sx * 12.0, 0.0)), 0.5));
        for rr in 0..3 {
            ops.push(add(Ellipsoid(pc(v(sx * 0.55, -1.55, -1.0 - 0.8 * rr as f64)), v(0.5, 0.32, 0.38) * s, rc), 0.2));
        }
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        ops.push(add(
            Ellipsoid(hp + (kn - hp) * 0.55 + (kn - hp).cross(v(1.0, 0.0, 0.0)).unit() * 0.0, v(1.0, 1.0, 2.0) * s, fz(kn - hp)),
            0.4,
        ));
        ops.push(add(Ellipsoid(kn + (an - kn) * 0.3 + v(0.0, 0.4, 0.0) * s, v(0.8, 0.85, 1.5) * s, fz(an - kn)), 0.35));
    }
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.88, true));
        ops.extend(pose::leg(&jt, sx, 0.88));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let g = zz(0.0);
        let heel = an + v(0.0, 0.0, -0.6);
        let ball = v(an[0], an[1], g + 0.55) + tf * 2.2;
        ops.push(add(Cone(heel, ball, 0.7, 0.6), 0.3));
        ops.push(add(Sphere(heel - tf * 0.3, 0.6), 0.2));
        for a in [-1.0, 0.0, 1.0] {
            let d = (tf + tf.cross(v(0.0, 0.0, 1.0)) * a * 0.35).unit();
            // toe claws
            ops.push(add(Cone(ball, ball + d * 1.0, 0.36, 0.3), 0.12));
            ops.push(add(Cone(ball + d * 1.0, ball + d * 1.7 + v(0.0, 0.0, -0.45), 0.28, cfg.r_feature(0.27)), 0.05));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.88, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let hops = Vec::new();
    let (h_r, h_l) = (jt.hand[-1.0], jt.hand[1.0]);
    let gax = (h_l - h_r).unit();
    // a shorter haft, levelled forward at chest height inside the footprint
    let (gbutt, gtop) = (h_r - gax * 3.6, h_l + gax * 2.1);
    let grh = cfg.r_haft(0.42);
    ops.push(add(Cone(gbutt, gtop, grh, grh * 0.95), 0.0));
    for (sx, c) in [(-1.0, h_r), (1.0, h_l)] {
        let (fb, fd) = pose::fist(cfg, c, gax, (c - jt.elbow[sx] + v(0.0, 0.0, 0.4)).unit(), 1.0);
        ops.extend(fb);
        det.extend(fd);
    }
    // the tail: whipping out behind, ending in an arrow-headed hooked barb
    let tc = vec![jt.pelvis + jt.rp * v(0.0, 2.0, -0.8), v(-1.0, 9.0, zz(5.0)), v(6.0, 10.5, zz(2.0)), v(8.6, 4.0, zz(5.5))];
    let tpts = linspace(0.0, 1.0, 30).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    for i in 0..29 {
        let (r0, r1) = (0.75 - 0.42 * i as f64 / 29.0, 0.75 - 0.42 * (i as f64 + 1.0) / 29.0);
        ops.push(add(
            Cone(tpts[i], tpts[i + 1], r0.max(cfg.r_feature(0.34)), r1.max(cfg.r_feature(0.34))),
            if i > 0 { 0.15 } else { 0.5 },
        ));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(27.0)), h);
    f.apply_ops(&ops);
    if !cfg.fdm {
        // a scaly hide: small cellular scales (Worley seams) over the body
        let skin = f.near_surface(0.05);
        let seeds: Vec<V3> = rng.sample(skin.len(), skin.len().min(6000)).into_iter().map(|i| skin[i]).collect();
        let cells = Cells::new(&seeds, 0.4);
        f.ripple(0.3, |p| {
            let [a, b] = cells.nearest(p);
            0.032 * (1.0 - (b.1 - a.1) / 0.07).clamp(0.0, 1.0) - 0.01
        });
    }
    f.apply_each(&det);
    f.apply_each(&hops);
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, jt.rh);
    // the devil's face: long chin, heavy brow, hooked nose, needle-tooth grin, horns, spine crest
    f.add(ee(v(0.0, -1.75, -2.25), v(0.55, 0.55, 0.6)), 0.3); // long pointed chin
    f.add(ee(v(0.0, -1.95, 0.5), v(1.35, 0.42, 0.35)), 0.3); // heavy brow
    f.add(Cone(pp(v(0.0, -2.3, 0.2)), pp(v(0.0, -2.75, -0.85)), cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.15); // hooked nose
    f.sub(ee(v(0.0, -2.15, -1.45), v(0.95, 0.35, 0.25)), 0.08); // wide grin
    for j in 0..10 {
        // needle teeth, upper and lower, long and sharp
        let x = -0.8 + 0.178 * j as f64;
        f.add(Cone(pp(v(x, -2.12, -1.22)), pp(v(x * 0.97, -2.22, -1.66)), cfg.r_feature(0.16), cfg.tip(0.07)), 0.02);
        if 0 < j && j < 9 {
            f.add(Cone(pp(v(x * 0.95, -2.08, -1.7)), pp(v(x * 0.93, -2.18, -1.3)), cfg.r_feature(0.15), cfg.tip(0.07)), 0.02);
        }
    }
    for sx in [-1.0, 1.0] {
        // deep-set eyes glinting under the brow
        let ec = pp(v(sx * 0.5, -2.05, 0.1));
        f.sub(Sphere(ec, 0.36 * hs), 0.08);
        f.add(Sphere(ec + jt.rh * v(0.0, -0.05, 0.0) * hs, 0.27 * hs), 0.03);
        // scowl
        f.add(Ellipsoid(pp(v(sx * 0.55, -2.15, 0.42)), v(0.5, 0.2, 0.12) * hs, jt.rh * rot(0.0, -sx * 25.0, 0.0)), 0.1);
    }
    for sx in [-1.0, 1.0] {
        // swept-back horns
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 0.9, -0.8, 1.6)),
            pp(v(sx * 1.9, 0.5, 2.6)),
            pp(v(sx * 2.0, 2.6, 2.5)),
            cfg.r_feature(0.5),
            cfg.r_feature(0.28),
            9,
            0.15,
        ));
        // pointed ears
        f.add(Cone(pp(v(sx * 1.85, 0.1, -0.2)), pp(v(sx * 2.9, 0.9, 0.5)), cfg.r_feature(0.36), cfg.r_feature(0.27)), 0.15);
    }
    for j in 0..5 {
        let q = pp(v(0.0, -0.4 + 0.75 * j as f64, 2.15 - 0.2 * j as f64 * j as f64 * 0.2));
        // crest spines
        f.add(Cone(q, q + jt.rh * v(0.0, 0.6, 0.9) * (1.0 - 0.1 * j as f64), cfg.r_feature(0.36), cfg.r_feature(0.27)), 0.1);
    }
    let rc = jt.rc;
    for j in 0..7 {
        // a row of short spines down the back
        let q = jt.chest + rc * (v(0.0, 0.5, 2.6 - 0.9 * j as f64) * s);
        if let Some(tp) = f.surface_point(q, (rc * v(0.0, 1.0, 0.2)).unit(), 5.0) {
            let d = (rc * v(0.0, 1.0, 0.7)).unit();
            f.add(Cone(tp - d * 0.15, tp + d * (0.9 - 0.06 * j as f64), cfg.r_feature(0.4), cfg.r_feature(0.27)), 0.08);
        }
    }
    // the beard: a dense mass of writhing tentacles from chin and jaw, curling at the ends, barbed, suckered (resin)
    f.add(ee(v(0.0, -1.55, -2.3), v(1.1, 0.75, 0.75)), 0.4); // the root mass under the chin
    let rh = jt.rh;
    for j in 0..15 {
        let a = (-78.0 + 156.0 * j as f64 / 14.0).to_radians() + rng.uniform(-0.06, 0.06);
        let q0 = pp(v(0.95 * a.sin(), -1.55 - 0.55 * a.cos(), -1.95 + 0.3 * a.sin().abs()));
        let ln = rng.uniform(2.6, 4.4);
        let sdw = rh * v(a.cos(), 0.0, 0.0) * (if j % 2 == 1 { 1.0 } else { -1.0 });
        let c1 = q0 + rh * v(0.35 * a.sin(), -0.7, -ln * 0.35) + sdw * rng.uniform(0.4, 0.9);
        let c2 = q0 + rh * v(0.7 * a.sin(), -1.1, -ln * 0.8) - sdw * rng.uniform(0.4, 1.0);
        // the tip curling back up
        let c3 = q0 + rh * v(0.9 * a.sin(), -1.6 + rng.uniform(-0.3, 0.3), -ln * 0.75) + sdw * 0.6;
        let pts = linspace(0.0, 1.0, 11).map(|t| fiend::cubic(&[q0, c1, c2, c3], t)).collect::<Vec<_>>();
        for i in 0..10 {
            f.add(
                Cone(pts[i], pts[i + 1], cfg.r_feature(0.44 - 0.012 * i as f64), cfg.r_feature(0.44 - 0.012 * (i as f64 + 1.0))),
                if i > 0 { 0.1 } else { 0.2 },
            );
        }
        for i in [3, 6, 8] {
            // hooked barbs along the outer side
            let tg = (pts[i + 1] - pts[i - 1]).unit();
            let o = tg.cross(rh * v(0.0, 1.0, 0.0)).unit();
            f.add(Cone(pts[i] + o * 0.3, pts[i] + o * 0.75 - tg * 0.3, cfg.r_feature(0.3), cfg.tip(0.1)), 0.04);
        }
        if !cfg.fdm {
            for i in [2, 4, 5, 7] {
                // suckers on the inner side
                let tg = (pts[i + 1] - pts[i - 1]).unit();
                let o = tg.cross(rh * v(0.0, 1.0, 0.0)).unit();
                f.sub(Sphere(pts[i] - o * 0.42, 0.13), 0.03);
            }
        }
    }
    for i in (3..27).step_by(3) {
        // barbs ringing the tail
        let tg = (tpts[i + 1] - tpts[i - 1]).unit();
        let sd = tg.cross(v(0.0, 0.0, 1.0)).unit();
        for d in [v(0.0, 0.0, 1.0), sd, -sd] {
            let q = tpts[i] + d * (0.72 - 0.4 * i as f64 / 29.0);
            f.add(Cone(q, q + (d - tg * 0.7).unit() * 0.7, cfg.r_feature(0.3), cfg.r_feature(0.27)), 0.05);
        }
    }
    let end = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit();
    let sd = td.cross(v(0.0, 0.0, 1.0)).unit();
    f.add(Cone(end, end + td * 2.0, cfg.r_feature(0.55), cfg.r_feature(0.28)), 0.1); // arrowhead barb
    for sg in [-1.0, 1.0] {
        f.add(Cone(end + td * 0.8, end + td * 0.1 + sd * sg * 1.1, cfg.r_feature(0.42), cfg.r_feature(0.28)), 0.06);
    }
    // the glaive: binding, a broad blade with a saw-toothed back, a butt cap
    for j in 0..4 {
        f.add(Ring(gtop - gax * (0.3 + 0.3 * j as f64), gax.unit(), grh + 0.06, cfg.r_feature(0.17)), 0.03);
    }
    let gsd = gax.cross(v(0.0, 0.0, 1.0)).unit();
    let mut gup = gsd.cross(gax).unit();
    if gup[2] < 0.0 {
        gup = -gup;
    }
    let tb = cfg.pick(0.6, 1.0);
    let bb = |aa: f64, b: f64| gtop + gax * aa + gup * b;
    let mut outline = vec![[0.0, 0.35], [1.0, 0.85], [2.6, 1.05], [4.0, 0.85], [5.2, 0.42], [6.1, 0.0], [5.1, -0.3]];
    for i in 0..4 {
        // the saw-toothed back edge: big hooked teeth raking back
        let a0 = 4.6 - 0.95 * i as f64;
        outline.push([a0, -0.36]);
        outline.push([a0 - 0.5, -1.2]);
        outline.push([a0 - 0.72, -0.36]);
    }
    outline.push([0.6, -0.38]);
    outline.push([0.0, -0.38]);
    let cen = bb(2.4, 0.3);
    for ([a0, b0], [a1, b1]) in outline.iter().copied().zip([&outline[1..], &outline[..1]].concat().iter().copied()) {
        f.add(Slab([cen, bb(a0, b0), bb(a1, b1)], tb), 0.02);
    }
    f.add(Cone(bb(0.2, 0.2), bb(4.6, 0.25), cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.08); // the mid-rib
    f.add(Cone(gtop - gax * 0.2, gtop + gax * 0.6, grh * 1.5, grh * 1.4), 0.08); // socket collar
    f.add(Sphere(gbutt, grh * 1.6), 0.08);
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // hellstone: brimstone lumps, a jet of flame from a crack
    let mut gops = Vec::new();
    for (c, r) in [([-7.6, -5.0], 0.9), ([8.4, -4.4], 0.7), ([-8.6, 3.4], 0.8), ([-3.6, -9.2], 0.6), ([3.0, -10.0], 0.55)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], zz(0.1)), v(r * 1.3, r, r * 0.8), M3::ID), 0.2));
    }
    for j in 0..5 {
        // hellstone fissures: branching cracks with molten beads welling in them
        let mut a = 2.0 * PI * j as f64 / 5.0 + 0.4;
        let mut pts = vec![v(2.5 * a.cos(), 2.5 * a.sin(), zz(0.05))];
        for _ in 0..5 {
            a += rng.uniform(-0.45, 0.45);
            pts.push(pts[pts.len() - 1] + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.2, 1.8));
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            if q1[0].hypot(q1[1]) < r_top - 1.0 {
                gops.push(add(Cone(q0 - v(0.0, 0.0, 0.1), q1 - v(0.0, 0.0, 0.1), 0.42, 0.36), 0.2)); // raised lips
                gops.push(sub(Cone(q0 + v(0.0, 0.0, 0.3), q1 + v(0.0, 0.0, 0.3), 0.25, 0.2), 0.05)); // the crack
                gops.push(add(Cone(q0, q1, cfg.r_feature(0.3) * 0.6, cfg.r_feature(0.3) * 0.55), 0.03)); // molten bead in it
            }
        }
    }
    let jet = v(-6.0, 7.4, zz(0.0));
    gops.push(sub(Cone(jet - v(2.5, 0.8, 0.0), jet + v(2.5, 0.8, 0.0), 0.35, 0.35), 0.05));
    let mut fl = Vec::new();
    for j in 0..4 {
        let a = 2.0 * PI * j as f64 / 4.0;
        fiend::lick(
            cfg,
            &mut fl,
            jet + v(0.4 * a.cos(), 0.4 * a.sin(), -0.2),
            v(0.15 * a.cos(), 0.15 * a.sin(), 1.0),
            rng.uniform(2.2, 3.4),
            cfg.r_feature(0.65),
            &mut rng,
            v(0.3, 0.3, 1.0),
            false,
            7,
        );
    }
    gops.extend(fl);
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
