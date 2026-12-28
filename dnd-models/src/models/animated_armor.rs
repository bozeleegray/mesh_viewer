//! Animated Armor, Medium, 25 mm base: an empty suit of plate that has stepped down off its stand and is
//! advancing on the party, longsword raised for a blow.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, linspace, v};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::{arms, biped, fur::first_hit, human::grad, place::Union, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 30.0;
const SWORD_UP: V3 = v(0.22, 0.5, 0.84);
const BLADE: f64 = 11.6;
const GRIP: f64 = 2.6;
fn stance(hh: f64) -> (Pose, f64) {
    let s = 1.06;
    let g = hh - 0.15;
    let za = g + 1.45 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.4, 0.0),
        pelvis_rot: v(4.0, 0.0, -10.0),
        chest_rot: v(9.0, 0.0, -10.0),
        head_rot: v(12.0, 0.0, 8.0),
        ankle: Sides(v(-2.1, 3.9, za), v(2.3, -3.6, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-5.4, 0.4, hh + 27.6), v(3.6, -7.4, hh + 20.2)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.9), v(1.0, 0.4, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.4, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// (tip, ax from the point toward the hilt, grip centre).
fn sword_frame(jt: &Joints) -> [V3; 3] {
    let u = SWORD_UP.unit();
    let gc = jt.hand[-1.0];
    let g = gc + u * (0.9 + GRIP / 2.0);
    [g + u * BLADE, -u, gc]
}

/// Closed armet: skull, keel, brow band, pointed visor with an eye slit, breaths and pivots, a
/// bevor down to the gorget. Returns the parts to add and those to cut.
fn helm_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, rr, cc) = (jt.hs, jt.rh, jt.head);
    let pp = |q: V3| cc + rr * (q * s);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    let (mut ops, mut cut) = (Vec::new(), Vec::new());
    // skull, neck lame
    ops.push(add(
        Union(
            vec![Box::new(ee(v(0.0, 0.15, 0.25), v(2.2, 2.45, 2.35))), Box::new(ee(v(0.0, 1.25, -1.1), v(2.05, 1.5, 1.3)))],
            0.6 * s,
        ),
        0.0,
    ));
    // visor: a pointed snout over the face, upper and lower halves split by the slit
    ops.push(add(
        Union(
            vec![
                Box::new(ee(v(0.0, -1.05, -0.35), v(1.95, 1.6, 1.55))),
                Box::new(ee(v(0.0, -2.0, -0.55), v(0.95, 0.9, 1.05))),
                Box::new(Cone(pp(v(0.0, -2.3, -0.45)), pp(v(0.0, -2.95, -0.75)), 0.55 * s, 0.22 * s)),
            ],
            0.55 * s,
        ),
        0.25,
    ));
    // bevor: chin and throat down to the gorget
    ops.push(add(
        Union(
            vec![Box::new(ee(v(0.0, -0.85, -1.75), v(1.85, 1.35, 1.0))), Box::new(ee(v(0.0, -0.3, -2.55), v(1.75, 1.5, 0.8)))],
            0.5 * s,
        ),
        0.3,
    ));
    // keel ridge over the skull, front to back
    let keel = linspace(-1.2, 1.9, 13)
        .map(|a| pp(v(0.0, 2.55 * a.sin() * 0.98 + 0.15, 0.25 + 2.35 * a.cos() * 0.98)))
        .collect::<Vec<_>>();
    ops.extend(
        keel.windows(2)
            .map(|w| (w[0], w[1]))
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.32 * s), cfg.r_feature(0.32 * s)), 0.18))
            .collect::<Vec<_>>(),
    );
    // brow band round the skull just above the slit
    let band = linspace(-2.2, 2.2, 17).map(|a| pp(v(a.sin() * 2.24, 0.15 - a.cos() * 2.47, 0.55))).collect::<Vec<_>>();
    ops.extend(
        band.windows(2)
            .map(|w| (w[0], w[1]))
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.27 * s), cfg.r_feature(0.27 * s)), 0.1))
            .collect::<Vec<_>>(),
    );
    for i in (1..17).step_by(3) {
        let nrm = band[i] - pp(v(0.0, 0.15, 0.55));
        ops.push(add(Sphere(band[i] + nrm.unit() * 0.12 * s, cfg.r_feature(0.22 * s)), 0.04));
    }
    // visor pivots at the temples
    for sx in [-1.0, 1.0] {
        let pc = pp(v(sx * 2.1, -0.15, 0.2));
        ops.push(add(Cone(pc - rr * v(sx * 0.25, 0.0, 0.0), pc + rr * v(sx * 0.3, 0.0, 0.0), 0.55 * s, 0.55 * s), 0.12));
        ops.push(add(Sphere(pc + rr * v(sx * 0.32, 0.0, 0.0) * s, cfg.r_feature(0.3 * s)), 0.06));
    }
    // visor/bevor seam
    let seam =
        linspace(-1.5, 1.5, 11).map(|a| pp(v(a.sin() * 1.95, -1.0 - a.cos() * 1.55, -1.3 - 0.25 * a.cos()))).collect::<Vec<_>>();
    cut.extend(seam.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| sub(Cone(a, b, 0.07 * s, 0.07 * s), 0.03)).collect::<Vec<_>>());
    // eye slit: a deep horizontal cut across the visor, opening into the hollow helm
    let slit_h = cfg.pick(0.26, 0.4);
    for sx in [-1.0, 1.0] {
        let a = pp(v(sx * 0.25, -2.6, 0.12));
        let b = pp(v(sx * 1.55, -1.75, 0.18));
        cut.push(sub(
            Cuboid(
                a + (b - a) * 0.5 + rr * v(0.0, 0.7, 0.0) * s,
                v(0.5 * (b - a).len() + 0.1, 1.1 * s, slit_h),
                0.08,
                basis_side(b - a, rr),
            ),
            0.05,
        ));
    }
    cut.push(sub(Cuboid(pp(v(0.0, -2.2, 0.12)), v(0.5 * s, 1.2 * s, slit_h), 0.08, rr), 0.05));
    // the empty inside of the helm
    cut.push(sub(Ellipsoid(pp(v(0.0, 0.05, -0.05)), v(1.35, 1.55, 1.45) * s, rr), 0.3));
    if !cfg.fdm {
        // breaths: a column of small round holes on the right cheek of the visor
        for [y, z] in [[-1.95, -0.55], [-1.85, -0.95], [-1.65, -1.3], [-2.15, -0.9]] {
            let o = pp(v(-1.05, y + 0.25, z));
            let d = rr * v(-1.0, -0.8, 0.0).unit();
            cut.push(sub(Cone(o - d * 0.8, o + d * 0.9, 0.13 * s, 0.13 * s), 0.03));
        }
    }
    (ops, cut)
}

/// Box frame with x along `along` and z the helm's up.
fn basis_side(along: V3, rr: M3) -> M3 {
    let up = rr * UP;
    let x = along.unit();
    let z = (up - x * up.dot(x)).unit();
    M3([x, z.cross(x), z])
}

/// Cone shell from a to b split into n lames by grooves (the lower edge of each overlaps the next).
fn lames(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r0: f64, r1: f64, n: usize, gap: f64) {
    let ax = (b - a).unit();
    let ll = (b - a).len();
    for i in 0..n {
        let p0 = a + ax * ll * i as f64 / n as f64;
        let p1 = a + ax * ll * (i as f64 + 1.0) / n as f64;
        let ra = r0 + (r1 - r0) * i as f64 / n as f64;
        let rb = r0 + (r1 - r0) * (i as f64 + 1.0) / n as f64;
        f.add(Cone(p0, p1 + ax * 0.08, ra, rb * 0.97), 0.05);
        if !cfg.fdm && i < n - 1 {
            f.sub(Ring(p1, ax.unit(), rb * 0.97 + 0.02, gap), 0.03);
        }
    }
}

/// Tapered smoke curl along pts.
fn wisp(f: &mut Field, pts: &[V3], r0: f64, r1: f64) {
    let n = pts.len();
    for i in 0..n - 1 {
        let ra = r0 + (r1 - r0) * i as f64 / (n as f64 - 1.0);
        let rb = r0 + (r1 - r0) * (i as f64 + 1.0) / (n as f64 - 1.0);
        f.add(Cone(pts[i], pts[i + 1], ra, rb), 0.12);
    }
}

/// Points of a rising, spiralling curl from p0 heading along d0.
fn curl(p0: V3, d0: V3, up: V3, side: V3, ll: f64, turns: f64, rise: f64, n: usize, phase: f64) -> Vec<V3> {
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, n) {
        let a = phase + 2.0 * PI * turns * t;
        let rr = 0.9 * t * (1.2 - t);
        pts.push(
            p0 + d0 * ll * t * (1.0 - 0.35 * t)
                + up * rise * ll * t * t
                + side * rr * a.sin() * ll * 0.5
                + up * rr * (1.0 - a.cos()) * ll * 0.25,
        );
    }
    pts
}

/// Toppled armour stand behind the figure: post, shoulder yoke, cross-foot, snapped end.
fn stand(cfg: &Cfg, f: &mut Field, tt: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let n1 = Noise3::new(0.35, seed + 11);
    let rp = cfg.pick(0.72, 0.8);
    let a = v(-8.6, 5.2, tt + rp - 0.05);
    let b = v(4.6, 7.9, tt + rp - 0.05);
    let ax = (b - a).unit();
    let side = UP.cross(ax).unit();
    // post with grain (long noise), resting on the floor
    f.add(Displace(Cone(a, b, rp, rp * 0.95), move |p: V3| 0.04 * n1.at(v(p[0] * 0.3, p[1] * 0.3, p[2] * 3.0)), 0.05), 0.15);
    // shoulder yoke at the a end: a bar across, its far end on the floor
    let yc = a + ax * 1.2;
    let mut y0 = yc - side * 3.4 + v(0.0, 0.0, 0.1);
    let mut y1 = yc + side * 3.4 + v(0.0, 0.0, 0.1);
    for q in [&mut y0, &mut y1] {
        let r = (10.6 / q[0].hypot(q[1])).min(1.0);
        *q = v(q[0] * r, q[1] * r, q[2]);
    }
    f.add(Cuboid(y0 + (y1 - y0) * 0.5, v(0.5 * (y1 - y0).len(), 0.55, 0.6), 0.2, basis_side(y1 - y0, M3::ID)), 0.15);
    f.add(Cone(yc + v(0.0, 0.0, 0.2), yc + v(0.0, 0.0, 1.4) - ax * 0.3, 0.5, 0.42), 0.12); // neck peg
    // snapped end: jagged splinters pointing on along the post
    for i in 0..6 {
        let ang = 2.0 * PI * i as f64 / 6.0 + rng.uniform(-0.3, 0.3);
        let off = (side * ang.cos() + UP * ang.sin()) * rp * 0.55;
        let ll = rng.uniform(0.7, 1.6);
        f.add(Cone(b + off, b + off * 0.6 + ax * ll, cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.08);
    }
    // cross-foot: two short boards near the snapped end, one flat, one standing on edge
    let fc = a + (b - a) * 0.72;
    f.add(
        Cuboid(v(fc[0], fc[1], tt + 0.32) + side * 0.0, v(1.0, 2.6, 0.38), 0.12, {
            let M3([a, b, c]) = basis_side(side, M3::ID);
            M3([b, a, c])
        }),
        0.1,
    );
    // loose rivets on the flagstones
    for [x, y] in [[5.6, -5.8], [6.4, -4.9], [-6.2, -5.2], [7.8, 2.2]] {
        f.add(Sphere(v(x, y, tt + 0.12), cfg.r_feature(0.3)), 0.06);
        f.add(Cone(v(x, y, tt + 0.1), v(x + 0.4, y + 0.2, tt + 0.2), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 919;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.12);
    let (p, g) = stance(hh);
    let jt = p.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pel = jt.pelvis;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let up_c = rc * UP;
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let side_c = rc * v(1.0, 0.0, 0.0);
    let mut ops = pose::torso(&jt, 0.0, 1.1);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, false));
        ops.extend(pose::leg(&jt, sx, 1.1));
    }
    let (hops, hcut) = helm_ops(cfg, &jt);
    let [tip, sax, gc] = sword_frame(&jt);
    let (fb_r, fd_r) = pose::fist(cfg, gc, -sax, v(-0.75, 0.3, 0.2), s * 1.12);
    let lh = jt.hand[1.0];
    let larm = (lh - jt.wrist[1.0]).unit();
    let hand_l = pose::open_hand(cfg, lh + larm * 0.1, (larm + v(0.0, 0.0, -0.35)).unit(), v(0.1, 0.0, -1.0), s * 1.15, 1.6);
    let (body, helm) = (ops.len(), hops.len());
    ops.extend(hops);
    ops.extend(fb_r);
    let allops = ops;
    let (lo, hi) = ops_bounds(&allops);
    let mut lo = (lo - V3::splat(1.4)).min(tip.min(gc) - V3::splat(2.0));
    let mut hi = (hi + V3::splat(1.4)).max(tip.max(gc) + V3::splat(2.0));
    for k in 0..2 {
        lo[k] = lo[k].min(-r_top);
        hi[k] = hi[k].max(r_top);
    }
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    for o in &allops[..body] {
        f.apply(&*o.prim, o.cut, o.k, o.k + 1.7);
    } // breastplate and backplate: a smooth shell over the chest and belly, medial ridge
    f.add(Ellipsoid(pc(v(0.0, -0.1, -0.3)), v(3.7, 2.75, 3.3) * s, rc), 0.5);
    f.add(Ellipsoid(pp(v(0.0, -0.3, 2.4)), v(3.25, 2.55, 1.95) * s, rp), 0.6);
    f.add(Ellipsoid(pc(v(0.0, 0.55, 0.2)), v(3.5, 2.3, 3.1) * s, rc), 0.5);
    let mut ridge = Vec::new();
    for z in linspace(2.0, -4.8, 11) {
        if let Some(q) = f.surface_point(pc(v(0.0, 0.2, z)), fwd_c, 7.0) {
            ridge.push(q);
        }
    }
    biped::tube(&mut f, &ridge, &vec![cfg.r_feature(0.3); ridge.len()], 0.3, false);
    // plackart: a raised plate over the belly with a cusped top edge
    let mut pl = Vec::new();
    for a in linspace(-1.25, 1.25, 13) {
        let zz = -2.0 + 0.9 * a.abs().powf(1.4) - 0.55 * (1.0 - a.abs()).powi(3);
        if let Some(q) = f.surface_point(pc(v(0.0, 0.2, zz)), (fwd_c * a.cos() + side_c * a.sin()).unit(), 7.0) {
            pl.push(q);
        }
    }
    for (aa, b) in pl.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(aa, b, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.15);
    }
    // neck: rolled edge, then a three-lame gorget rising to the helm
    let neck = pose::surface_ring(&f, jt.neck - up_c * 0.85 * s, (up_c + fwd_c * 0.15).unit(), fwd_c, 30, 0.0, 5.0, None);
    for (aa, b) in neck.iter().copied().zip([&neck[1..], &neck[..1]].concat().iter().copied()) {
        if (b - aa).len() < 2.0 {
            f.add(Cone(aa, b, cfg.r_feature(0.4), cfg.r_feature(0.4)), 0.15);
        }
    }
    let nb = jt.neck - up_c * 0.6 * s;
    for i in 0..3 {
        let c0 = nb + up_c * (0.55 * i as f64) * s;
        f.add(Cone(c0, c0 + up_c * 0.6 * s, (1.95 - 0.18 * i as f64) * s, (1.78 - 0.18 * i as f64) * s), 0.06);
        if !cfg.fdm {
            f.sub(Ring(c0 + up_c * 0.6 * s, up_c.unit(), (1.78 - 0.18 * i as f64) * s + 0.02, 0.07), 0.03);
        }
    }
    // faulds and tassets
    for kk in 0..3 {
        let z = pel[2] + (1.2 - 0.62 * kk as f64) * s;
        let rg = pose::surface_ring(&f, v(pel[0], pel[1], z), UP, v(0.0, -1.0, 0.0), 44, 0.12 + 0.06 * kk as f64, 12.0, None);
        pose::add_strap(&mut f, &rg, v(pel[0], pel[1], z), cfg.fdm_min(0.62 * s, 1.2), cfg.fdm_min(0.4, 1.0), true, 0.1, 2.5);
    }
    for sx in [-1.0, 1.0] {
        let (hp, kn) = (jt.hip[sx], jt.knee[sx]);
        let ax = (kn - hp).unit();
        if let Some(q) = f.surface_point(hp + (kn - hp) * 0.16 + v(0.0, 0.0, 0.6), v(sx * 0.4, -1.0, 0.0).unit(), 7.0) {
            let nq = grad(&f, q);
            let uu = ax.cross(nq).unit();
            for kk in 0..3 {
                let c = q + nq * (0.28 + 0.05 * kk as f64) + ax * 0.95 * kk as f64 * s;
                f.add(Cuboid(c, v(1.35 * s - 0.08 * kk as f64, 0.52, cfg.fdm_min(0.32, 0.9)), 0.15, M3([uu, ax, nq])), 0.08);
                f.add(Sphere(c + nq * 0.2 + ax * 0.2 + uu * 0.8 * s, cfg.r_feature(0.2)), 0.04);
                f.add(Sphere(c + nq * 0.2 + ax * 0.2 - uu * 0.8 * s, cfg.r_feature(0.2)), 0.04);
            }
        }
    }
    // legs: cuisses with lame lines, poleyns, greaves, sabatons
    for sx in [-1.0, 1.0] {
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let axt = (kn - hp).unit();
        f.add(Cone(hp + (kn - hp) * 0.22, kn - axt * 0.5, 2.15 * s, 1.45 * s), 0.3); // cuisse
        if !cfg.fdm {
            for t in [0.5, 0.7] {
                let c0 = hp + (kn - hp) * t;
                let rr = (2.15 + (1.45 - 2.15) * (t - 0.22) / 0.78) * s;

                f.sub(Ring(c0, axt.unit(), rr + 0.05, 0.07), 0.03);
            }
        }
        let kfw = v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit();
        // poleyn cop
        f.add(
            Ellipsoid(kn + kfw * 0.75 * s, v(1.25, 0.7, 1.2) * s, {
                let M3([a, b, c]) = basis(kfw, UP);
                M3([a, c, b])
            }),
            0.15,
        );
        f.add(Ellipsoid(kn + kfw * 0.25 * s + v(sx * 1.0, 0.0, 0.0) * s, v(0.42, 1.0, 0.95) * s, M3::ID), 0.18); // side wing
        f.add(Sphere(kn + kfw * 1.3 * s, cfg.r_feature(0.3)), 0.06);
        let axs = (an - kn).unit();
        f.add(Cone(kn + axs * 0.9, an + axs * 0.2, 1.42 * s, 1.05 * s), 0.25); // greave
        f.add(Cone(an - axs * 0.05, an + axs * 0.5, 1.05 * s, 1.1 * s), 0.08); // ankle flare
        // realism: greave calf swell with a rear seam, rolled cuisse top, plate-edge grooves round the leg
        f.add(
            Ellipsoid(kn + (an - kn) * 0.38 + v(0.0, 0.45 * s, 0.0), v(1.18, 1.2, 1.9) * s, basis(axs, v(0.0, 1.0, 0.0))),
            0.25,
        );
        f.add(Ring(hp + (kn - hp) * 0.24, axt.unit(), 2.1 * s, cfg.r_feature(0.3)), 0.1);
        if !cfg.fdm {
            for t in [0.55, 0.75] {
                f.sub(Ring(kn + (an - kn) * t, axs.unit(), (1.42 + (1.05 - 1.42) * t) * s + 0.1, 0.07), 0.03);
            }
        }
        let shin = linspace(0.25, 0.85, 6).filter_map(|t| f.surface_point(kn + (an - kn) * t, kfw, 4.0)).collect::<Vec<_>>();
        biped::tube(&mut f, &shin, &vec![cfg.r_feature(0.25); shin.len()], 0.18, false);
        // sabaton: overlapping lames over the foot, a pointed toe cap, a sole
        let side = kfw.cross(UP);
        let heel = v(an[0], an[1], g) - kfw * 0.6 * s;
        f.add(Ellipsoid(heel + v(0.0, 0.0, 0.8 * s), v(1.0, 1.0, 0.9) * s, basis(UP, kfw)), 0.3);
        for i in 0..4 {
            let c = v(an[0], an[1], g) + kfw * (0.35 + 0.72 * i as f64) * s;
            let hgt = (1.2 - 0.22 * i as f64) * s;
            f.add(
                Ellipsoid(c + v(0.0, 0.0, hgt * 0.55), v(1.08 - 0.06 * i as f64, 0.55, hgt * 0.62) * s / s, basis(UP, kfw)),
                0.12,
            );
        }
        let toe = v(an[0], an[1], g) + kfw * 3.55 * s;
        f.add(Cone(toe - kfw * 0.9 + v(0.0, 0.0, 0.45), toe + v(0.0, 0.0, 0.3), 0.62 * s, cfg.r_feature(0.32)), 0.2);
        f.add(Ellipsoid(v(an[0], an[1], g + 0.25) + kfw * 1.4 * s, v(1.05, 2.6, 0.3) * s, basis(UP, kfw)), 0.1);
        if !cfg.fdm {
            for i in 1..4 {
                let c = v(an[0], an[1], g) + kfw * (0.35 + 0.72 * i as f64 - 0.36) * s;
                let hgt = (1.2 - 0.22 * i as f64) * s;
                let arc = linspace(0.1, PI - 0.1, 7)
                    .map(|a| c + side * a.cos() * 1.15 * s + v(0.0, 0.0, 0.15 + a.sin() * hgt * 1.1))
                    .collect::<Vec<_>>();
                for (aa, b) in arc.windows(2).map(|w| (w[0], w[1])) {
                    f.sub(Cone(aa, b, 0.07, 0.07), 0.03);
                }
            }
        }
    }
    // arms: pauldrons, rerebraces, couters, vambraces, gauntlet cuffs
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.55)).unit();
        let dome = sh + out * 0.35 * s + up_c * 0.3;
        f.add(Ellipsoid(dome, v(2.1, 2.15, 1.35) * s, basis(out, fwd_c)), 0.3);
        f.add(Ring(dome + out * 1.05 * s, out.unit(), 1.35 * s, cfg.r_feature(0.24)), 0.08);
        lames(cfg, &mut f, sh + ax * 0.8 * s + out * 0.2, sh + ax * 3.0 * s + out * 0.2, 1.72 * s, 1.42 * s, 3, 0.07);
        f.add(Cone(sh + ax * 3.0 * s, el - ax * 0.7, 1.12 * s, 1.0 * s), 0.15); // rerebrace
        let axf = (wr - el).unit();
        f.add(Sphere(el, 1.15 * s), 0.2); // couter cop
        let bend = ax.cross(axf);
        let wing_n = if bend.len() > 0.15 { bend.unit() } else { out };
        let mut outer = if (ax - axf).len() > 0.1 { wing_n.cross(ax - axf).unit() } else { out };
        if outer.dot(el - jt.chest) < 0.0 {
            outer = -outer;
        }
        f.add(Ellipsoid(el + outer * 0.55 * s, v(1.15, 1.25, 0.38) * s, basis(outer, axf)), 0.15); // fan wing
        f.add(Cone(el + axf * 0.8, wr - axf * 0.2, 0.98 * s, 0.86 * s), 0.2); // vambrace
        f.add(Cone(wr - axf * 0.2, wr + axf * 0.9 * s, 0.92 * s, 1.22 * s), 0.06); // flared gauntlet cuff
        if !cfg.fdm {
            f.sub(Ring(wr + axf * 0.15, axf.unit(), 1.02 * s, 0.07), 0.03);
        }
    }
    // right gauntlet on the sword grip, left gauntlet open, fingers hooked
    f.apply_each(&allops[body + helm..]);
    f.apply_each(&fd_r);
    f.apply_each(&hand_l);
    let lfw = (larm + v(0.0, 0.0, -0.35)).unit();
    let lsd = (v(0.1, 0.0, -1.0) - lfw * v(0.1, 0.0, -1.0).dot(lfw)).unit().cross(lfw);
    let lpn = lfw.cross(lsd);
    for i in 0..4 {
        // hooked fingertips (claw) and knuckle plates
        let x = (-0.6 + 0.4 * i as f64) * s * 1.15;
        let a = lh + larm * 0.1 + lsd * x + lfw * 0.75 * s * 1.15;
        let tipf = a + lfw * 1.2 * s * 1.15 + lsd * x * 0.24 + lpn * 0.29 * s * 1.15;
        f.add(Cone(tipf, tipf + lpn * 0.55 + lfw * 0.25, cfg.r_feature(0.21 * s * 1.15), cfg.r_feature(0.17)), 0.08);
        f.add(Sphere(a - lpn * 0.18, cfg.r_feature(0.27 * s)), 0.06);
    }
    f.add(Ellipsoid(lh + larm * 0.1 - lpn * 0.3 * s, v(0.95, 0.3, 0.75) * s * 1.1, M3([lsd, lpn, lfw])), 0.12); // back plate
    // the breach: a hole punched through the left breast, its edges bent in
    let bo = pc(v(1.75, -0.3, -0.5));
    let bq = f.surface_point(bo, (fwd_c + side_c * 0.35).unit(), 6.0);
    let mut breach = None;
    if let Some(bq) = bq {
        let bn = grad(&f, bq);
        let bu = up_c.cross(bn).unit();
        let bv = bn.cross(bu);
        let mut rng = Rng::new(seed + 5);
        let mut rim = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 11 + 1).take(11) {
            let rr = 0.95 + rng.uniform(-0.2, 0.25);
            rim.push(bq + (bu * a.cos() * 1.15 + bv * a.sin()) * rr);
        }
        for (aa, b) in rim.iter().copied().zip([&rim[1..], &rim[..1]].concat().iter().copied()) {
            f.add(Cone(aa + bn * 0.05, b + bn * 0.05, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.12); // raised, crumpled edge
        }
        f.sub(Ellipsoid(bq - bn * 1.35, v(1.05, 0.9, 1.7), M3([bu, bv, bn])), 0.15); // the hole into the hollow
        for a in linspace(0.3, 2.0 * PI + 0.3, 5 + 1).take(5) {
            // bent-in petals
            let d = bu * a.cos() * 1.05 + bv * a.sin();
            f.add(Cone(bq + d * 0.95 - bn * 0.15, bq + d * 0.4 - bn * 0.95, cfg.r_feature(0.26), cfg.r_feature(0.22)), 0.08);
        }
        breach = Some((bq, bn, bu));
    }
    // rivets on the pauldron lames, faulds and gorget
    let mut pdirs = Vec::new();
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.0)).unit();
        let ref_ = (out - ax * out.dot(ax)).unit();
        for kk in 0..3 {
            let c0 = sh + ax * (1.05 + 0.73 * kk as f64) * s;
            for a in [-0.6_f64, 0.0, 0.6] {
                let d = ref_ * a.cos() + ax.cross(ref_) * a.sin();
                pdirs.push((c0, d));
            }
        }
    }
    for (o, d) in pdirs {
        if let Some(q) = first_hit(&f, o, d, 4.0) {
            f.add(Sphere(q - d.unit() * 0.04, cfg.r_feature(0.2)), 0.04);
        }
    }
    // helm
    f.apply_each(&allops[body..body + helm]);
    f.apply_each(&hcut);
    // sword
    arms::longsword(cfg, &mut f, tip, sax, sax.cross(v(1.0, 0.0, 0.0)).unit(), BLADE, GRIP, None, None);
    // spirit wisp curling out of the breach
    let (rw0, rw1) = (cfg.pick(0.42, 0.6), cfg.pick(0.3, 0.5));
    if let Some((bq, bn, bu)) = breach {
        wisp(&mut f, &curl(bq + bn * 0.1, (bn + up_c * 0.6 + side_c * 0.5).unit(), up_c, bu, 3.6, 1.0, 0.7, 14, 1.0), rw0, rw1);
    }
    // base dressing
    stand(cfg, &mut f, hh, seed);
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let m_body = f.to_solid()?;

    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
