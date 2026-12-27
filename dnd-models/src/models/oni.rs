//! Oni, Large, 50 mm base: an ogre-mage, a towering horned brute in lacquered lamellar armour, taking a
//! wide guard stance on a shrine's stone path, a great glaive held across the body in both fists, its face
//! twisted in a fanged scowl under a wild mane bound in a topknot.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::fur::{FurRegion, LockFur, fur_pass};
use crate::kits::parts::{Band, Slab};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Rotation whose local Z axis is ax.
fn fz(ax: V3) -> M3 {
    let z = ax.unit();
    let x = (if z[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}

/// A curved plate strip of slab quads between two matching point rows.
fn strip(f: &mut Field, pts_top: &[V3], pts_bot: &[V3], t: f64, k: f64) {
    for i in 0..pts_top.len() - 1 {
        f.add(Slab([pts_top[i], pts_bot[i], pts_bot[i + 1]], t), k);
        f.add(Slab([pts_top[i], pts_bot[i + 1], pts_top[i + 1]], t), k);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4242;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.72,
        pelvis: v(0.0, 1.0, zz(21.0)),
        pelvis_rot: v(4.0, 0.0, -10.0),
        chest_rot: v(6.0, 0.0, -8.0),
        head_rot: v(-6.0, 0.0, 14.0),
        span_mul: 1.1,
        head_scale: 1.05,
        ankle: Sides(v(-7.4, 4.0, zz(2.6)), v(6.8, -3.6, zz(2.6))),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        hand: Sides(v(-5.0, -8.0, zz(27.0)), v(6.0, -7.0, zz(19.0))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.6), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, 0.2, 1.15);
    let mut det = Vec::new();
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, false));
        let (shh, ell, wrr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ua = (ell - shh).unit();
        // biceps triceps forearm
        ops.push(add(
            Ellipsoid(shh + (ell - shh) * 0.45 + ua.cross(v(1.0, 0.0, 0.0)).unit() * 0.4 * s, v(0.8, 0.8, 1.4) * s, fz(ua)),
            0.4,
        ));
        ops.push(add(
            Ellipsoid(shh + (ell - shh) * 0.4 - ua.cross(v(1.0, 0.0, 0.0)).unit() * 0.45 * s, v(0.75, 0.75, 1.5) * s, fz(ua)),
            0.4,
        ));
        ops.push(add(Ellipsoid(ell + (wrr - ell) * 0.25, v(0.85, 0.8, 1.35) * s, fz(wrr - ell)), 0.35));
        ops.extend(pose::leg(&jt, sx, 1.1));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let fc = v(an[0], an[1], zz(1.1)) + tf * 2.2;
        let mf = M3([tf.cross(v(0.0, 0.0, 1.0)), tf, v(0.0, 0.0, 1.0)]);
        // foot on a sandal
        ops.push(add(Ellipsoid(fc, v(1.25, 2.6, 0.8) * s, mf), 0.8));
        ops.push(add(Cuboid(fc + v(0.0, 0.0, -0.75), v(1.4, 2.9, 0.3) * s, 0.15, mf), 0.1));
        let straps = vec![
            [fc + mf * v(0.0, 1.2, 0.0) * s, mf.0[1]],
            [fc + mf * v(0.0, -0.6, 0.15) * s, mf.0[1]],
            [an + v(0.0, 0.0, -0.3), v(0.0, 0.0, 1.0)],
        ];
        for [cc, n] in straps.iter().copied() {
            // sandal straps over the instep and round the ankle
            ops.push(add(Ring(cc, n.unit(), if n[2] < 0.5 { 1.15 * s } else { 0.85 * s }, cfg.r_feature(0.32)), 0.08));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.2, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // the glaive across the body, in both fists
    let (h_r, h_l) = (jt.hand[-1.0], jt.hand[1.0]);
    let ax = (h_r - h_l).unit();
    let (butt, top) = (h_l - ax * 9.0, h_r + ax * 10.0);
    let rh = cfg.r_haft(0.75);
    ops.push(add(Cone(butt, top, rh, rh * 0.95), 0.0));
    for (sx, c) in [(-1.0, h_r), (1.0, h_l)] {
        let (fb, fd) = pose::fist(cfg, c, ax, (c - jt.elbow[sx] + v(0.0, 0.0, 0.5)).unit(), 1.75);
        ops.extend(fb);
        det.extend(fd);
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(54.0)), h);
    f.apply_ops(&ops);
    let torso = Field { lo: f.lo, h: f.h, n: f.n, d: f.d.clone() };
    f.apply_each(&det);
    let hs = jt.hs;
    let rhh = jt.rh;
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, rhh);
    // face: a wild scowl (brows crushed down into a furrow), bulging glaring eyes, broad nose, tusks, fangs,
    // horns, ears, topknot, and a mane of thick wild locks
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 0.62, -2.0, 0.55), v(0.75, 0.38, 0.3)), 0.25);
        f.add(Ellipsoid(ppp(v(sx * 0.6, -2.05, 0.5)), v(0.7, 0.32, 0.26) * hs, rhh * rot(0.0, -sx * 28.0, 0.0)), 0.2); // scowl
        let ec = ppp(v(sx * 0.55, -2.1, 0.12));
        f.sub(Sphere(ec, 0.34 * hs), 0.06);
        f.add(Sphere(ec + rhh * v(0.0, -0.08, 0.0) * hs, 0.29 * hs), 0.02); // bulging glaring eye
        if !cfg.fdm {
            f.sub(Sphere(ec + rhh * v(0.0, -0.36, 0.0) * hs, 0.1 * hs), 0.02); // pupil
        }
        f.sub(Cone(ppp(v(sx * 0.16, -2.25, 0.4)), ppp(v(sx * 0.26, -2.15, 0.95)), 0.07 * hs, 0.07 * hs), 0.04); // furrow
    }
    f.add(ee(v(0.0, -2.4, -0.55), v(0.65, 0.42, 0.45)), 0.25); // broad flat nose
    f.sub(ee(v(0.0, -2.2, -1.45), v(0.95, 0.34, 0.3)), 0.08); // snarling mouth
    for sx in [-1.0, 1.0] {
        // tusks
        f.add(
            Cone(ppp(v(sx * 0.7, -2.05, -1.75)), ppp(v(sx * 0.9, -2.35, -0.85)), cfg.r_feature(0.26 * hs), cfg.tip(0.12)),
            0.05,
        );
        // fangs
        f.add(
            Cone(ppp(v(sx * 0.35, -2.2, -1.28)), ppp(v(sx * 0.33, -2.25, -1.68)), cfg.r_feature(0.15 * hs), cfg.tip(0.08)),
            0.02,
        );
        // curved horns
        f.apply_ops(&bones::bezier_tube(
            ppp(v(sx * 0.85, -1.4, 1.5)),
            ppp(v(sx * 1.6, -1.0, 3.2)),
            ppp(v(sx * 1.3, 0.4, 4.4)),
            cfg.r_feature(0.6 * hs),
            cfg.tip(0.2),
            10,
            0.2,
        ));
        // pointed ears
        f.add(Cone(ppp(v(sx * 1.9, 0.2, -0.3)), ppp(v(sx * 2.9, 0.8, 0.4)), cfg.r_feature(0.45 * hs), cfg.tip(0.15)), 0.2);
    }
    let tk = ppp(v(0.0, 0.9, 2.4));
    f.add(Ellipsoid(tk, v(0.7, 0.7, 1.1) * hs, rhh), 0.3); // topknot
    f.add(Ring(ppp(v(0.0, 0.7, 1.9)), (rhh * v(0.0, 0.3, 1.0)).unit(), 0.65 * hs, cfg.r_feature(0.24)), 0.05); // its cord
    let mut mane = Vec::new();
    for j in 0..22 {
        // thick, wild, spiky locks flaring out behind and round the head
        let a = (-140.0 + 280.0 * j as f64 / 21.0).to_radians() + rng.uniform(-0.08, 0.08);
        let q0 = ppp(v(1.75 * a.sin(), 0.5 + 1.25 * a.cos() * 0.55, rng.uniform(0.3, 1.5)));
        let out = (rhh * v(a.sin() * 0.9, 0.7 + 0.3 * a.cos(), rng.uniform(-0.6, 0.3))).unit();
        let ln = rng.uniform(3.0, 5.5);
        let c1 = q0 + out * ln * 0.5 + v(0.0, 0.0, -ln * 0.15);
        let c2 = q0 + out * ln + v(0.0, 0.0, -ln * rng.uniform(0.2, 0.6));
        mane.push([q0, c1, c2]);
        f.apply_ops(&bones::bezier_tube(q0, c1, c2, cfg.r_feature(1.0), cfg.r_feature(0.35), 8, 0.3));
    }
    // strands combed along each lock
    fur_pass(
        &mut f,
        &mane
            .iter()
            .copied()
            .enumerate()
            .map(|(i, [q0, _, c2])| {
                LockFur::new(cfg, vec![(q0, c2, 1.2)], (c2 - q0).unit(), 0.4, 0.7, 0.12, seed + 30 + i as u64)
            })
            .collect::<Vec<_>>(),
        &FurRegion::new(&[], v(0.0, 0.0, -1.0), 0.3, 2.0, 0.0, seed + 60),
        &[],
        0.9,
    );
    // lamellar cuirass: crisp, flat, overlapping plate rows (an offset of the torso, each row stepping out
    // over the one below) laced in vertical cords
    let rc = jt.rc;
    let limbs = [-1.0, 1.0].map(|sx| (jt.sh[sx], jt.elbow[sx], jt.hand[sx]));
    // distance from the line a-b, prolonged to `end` times its length
    let away = |p: V3, a: V3, b: V3, end: f64| {
        let (dv, ab) = (p - a, b - a);
        (dv - ab * (dv.dot(ab) / ab.dot(ab)).clamp(0.0, end)).len()
    };
    f.map(|p, d| {
        let d0 = torso.sample(p);
        if d0.abs() >= 0.8 {
            return d;
        }
        let z = rc.inv(p - jt.chest)[2] / s;
        let mut e = (z - 2.5).max(-3.1 - z); // > 0 outside the cuirass's height
        for (sh, el, hd) in limbs {
            e = e.max(1.55 * s - away(p, sh, el, 1.0)); // not on the arms
            e = e.max(1.5 * s - away(p, el, hd, 1.25)); // nor the forearms and fists
        }
        e = e.max(rh + 0.9 - away(p, butt, top, 1.0)); // nor the haft
        let row = (2.5 - z) / 0.9;
        let off = 0.3 + 0.22 * (row - row.floor()); // each row thickens downwards, so its bottom edge stands proud over the next
        d.min(d0 - off + (e / 0.12).clamp(0.0, 1.0))
    });
    if !cfg.fdm {
        for xc in linspace(-2.6, 2.6, 7) {
            // vertical lacing cords: a stitch over each row
            for rrr in 0..6 {
                let z = 2.5 - 0.9 * (rrr as f64 + 0.5);
                let o = jt.chest + rc * v(0.0, 0.0, z) * s;
                if let Some(tp) = f.surface_point(o, rc * v(xc, -2.3 + 0.3 * xc.abs(), 0.0).unit(), 10.0) {
                    if (tp - o).len() < 3.8 * s {
                        f.add(Cone(tp + rc * v(0.0, 0.0, 0.3), tp - rc * v(0.0, 0.0, 0.3), 0.17, 0.17), 0.03);
                    }
                }
            }
        }
    }
    // skirt: six hanging lamellar panels (split at the front, sides and back), four lames each, laced
    let tt = cfg.pick(0.9, 1.0);
    for j in 0..6 {
        let a0 = 2.0 * PI * j as f64 / 6.0 + 0.12;
        let a1 = a0 + 2.0 * PI / 6.0 - 0.24;
        let angs = linspace(a0, a1, 6).collect::<Vec<_>>();
        for rrr in 0..4 {
            let (rr0, rr1) = (3.25 + 0.18 * rrr as f64, 3.45 + 0.18 * rrr as f64);
            let (z0, z1) = (1.9 - 1.45 * rrr as f64, 1.9 - 1.45 * rrr as f64 - 1.75);
            let topp = angs.iter().copied().map(|a| pp(v(rr0 * a.cos(), rr0 * 0.75 * a.sin(), z0))).collect::<Vec<_>>();
            let bot = angs.iter().copied().map(|a| pp(v(rr1 * a.cos(), rr1 * 0.75 * a.sin(), z1))).collect::<Vec<_>>();
            strip(&mut f, &topp, &bot, tt, 0.03);
        }
        if !cfg.fdm {
            for a in [a0 + 0.25_f64, a1 - 0.25] {
                // lacing down each panel
                let pts = (0..4)
                    .map(|rrr| {
                        pp(v(
                            (3.4 + 0.18 * rrr as f64) * a.cos(),
                            (3.4 + 0.18 * rrr as f64) * 0.75 * a.sin(),
                            1.9 - 1.45 * rrr as f64 - 0.8,
                        ))
                    })
                    .collect::<Vec<_>>();
                for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
                    let nrm = v(a.cos(), a.sin(), 0.0).unit();
                    f.add(Cone(q0 + nrm * 0.5, q1 + nrm * 0.5, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05);
                }
            }
        }
    }
    // sode: large, flat shoulder guards of five stacked lames hanging over each upper arm, laced
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let out = (rc * v(sx * 1.0, 0.0, 0.0)).unit();
        for rrr in 0..5 {
            let w = 3.6;
            let z0 = 1.8 - 1.25 * rrr as f64;
            let ys = linspace(-w, w, 6).collect::<Vec<_>>();
            let topp = ys
                .iter()
                .copied()
                .map(|y| sh + out * (1.9 + 0.2 * rrr as f64) + rc * v(0.0, y, z0) - out * 0.05 * y * y)
                .collect::<Vec<_>>();
            let bot = ys
                .iter()
                .copied()
                .map(|y| sh + out * (2.2 + 0.2 * rrr as f64) + rc * v(0.0, y, z0 - 1.6) - out * 0.05 * y * y)
                .collect::<Vec<_>>();
            strip(&mut f, &topp, &bot, tt, 0.03);
        }
        if !cfg.fdm {
            for y in [-2.0, 0.0, 2.0] {
                let pts = (0..5)
                    .map(|rrr| sh + out * (2.6 + 0.2 * rrr as f64) + rc * v(0.0, y, 1.0 - 1.25 * rrr as f64) - out * 0.05 * y * y)
                    .collect::<Vec<_>>();
                for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
                    f.add(Cone(q0, q1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05);
                }
            }
        }
    }
    f.add(Ring(pp(v(0.0, 0.0, 2.6)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 3.0 * s, cfg.r_feature(0.8)), 0.3); // sash
    for sx in [-1.0, 1.0] {
        // bracers and greaves
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        f.add(Cone(el + (wr - el) * 0.35, wr - (wr - el) * 0.05, 0.95 * s, 0.85 * s), 0.15);
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        f.add(Cone(kn + (an - kn) * 0.15, an + (kn - an) * 0.12, 1.2 * s, 0.95 * s), 0.2);
        f.add(Ellipsoid(kn + v(0.0, -0.7, 0.2) * s, v(1.0, 0.5, 1.0) * s, M3::ID), 0.2); // knee cop
    }
    // glaive: binding, guard ring, broad curved blade with a back spike, butt cap
    for j in 0..6 {
        f.add(Ring(top - ax * (1.2 + 0.4 * j as f64), ax.unit(), rh + 0.08, cfg.r_feature(0.22)), 0.03);
    }
    f.add(Ring(top, ax.unit(), rh + 0.35, cfg.r_feature(0.38)), 0.06);
    let mut side = ax.cross(v(0.0, 0.0, 1.0)).unit();
    if side[2] < 0.0 {
        side = -side;
    }
    let mut up = side.cross(ax).unit();
    if up[2] < 0.0 {
        up = -up;
    }
    let tb = cfg.pick(0.7, 1.0);
    let bb = |aa: f64, b: f64| top + ax * aa + up * b;
    let spine = vec![[0.3, 0.55], [2.5, 0.75], [5.0, 1.15], [7.2, 1.9], [8.9, 3.1]];
    let edge = vec![[8.9, 3.1], [7.6, 1.6], [5.6, 0.2], [3.0, -0.65], [0.3, -0.7]];
    let outline = [&spine[..], &edge[1..]].concat();
    let cen = bb(4.0, 0.6);
    for i in 0..outline.len() {
        let ([a0, b0], [a1, b1]) = (outline[i], outline[(i + 1) % outline.len()]);
        f.add(Slab([cen, bb(a0, b0), bb(a1, b1)], tb), 0.02);
    }
    f.add(Cone(bb(0.6, 0.25), bb(6.5, 1.2), cfg.r_feature(0.38), cfg.r_feature(0.32)), 0.08); // the shinogi ridge
    f.add(Cone(top - ax * 0.3, top + ax * 0.6, rh * 1.4, rh * 1.35), 0.06); // habaki collar
    f.add(Cone(top + ax * 1.5 - up * 0.6, top + ax * 1.0 - up * 2.4, cfg.r_feature(0.5), cfg.tip(0.2)), 0.1); // back spike
    f.add(Sphere(butt, rh * 1.6), 0.1);
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // shrine path: a tall carved stone lantern, moss between the flagstones, fallen leaves
    let lc = v(-14.5, -9.0, zz(0.0));
    let rl = rot(0.0, 0.0, 20.0);
    // base pillar carved rings middle platform firebox
    let mut gops = vec![
        add(Cone(lc, lc + v(0.0, 0.0, 1.2), 2.6, 2.3), 0.1),
        add(Cone(lc + v(0.0, 0.0, 1.2), lc + v(0.0, 0.0, 6.2), 1.0, 0.9), 0.2),
        add(Ring(lc + v(0.0, 0.0, 3.0), UP, 1.0, 0.25), 0.05),
        add(Ring(lc + v(0.0, 0.0, 4.4), UP, 0.95, 0.25), 0.05),
        add(Cone(lc + v(0.0, 0.0, 6.2), lc + v(0.0, 0.0, 6.8), 1.9, 2.1), 0.1),
        add(Cuboid(lc + v(0.0, 0.0, 7.9), v(1.9, 1.9, 1.1), 0.2, rl), 0.1),
    ];
    for kk in 0..2 {
        // light windows through the firebox, both ways
        gops.push(sub(Cuboid(lc + v(0.0, 0.0, 7.9), v(0.75, 2.2, 0.65), 0.1, rl * rot(0.0, 0.0, 90.0 * kk as f64)), 0.05));
    }
    gops.push(add(Cone(lc + v(0.0, 0.0, 9.0), lc + v(0.0, 0.0, 10.4), 3.0, 0.6), 0.1)); // roof
    for kk in 0..4 {
        // upturned roof corners
        let cc = lc
            + v(0.0, 0.0, 9.1)
            + rl * v(2.4 * (PI / 4.0 + kk as f64 * PI / 2.0).cos(), 2.4 * (PI / 4.0 + kk as f64 * PI / 2.0).sin(), 0.0);
        gops.push(add(Cone(cc, cc + (cc - lc - v(0.0, 0.0, 9.1)) * 0.25 + v(0.0, 0.0, 0.6), 0.4, 0.3), 0.15));
    }
    // hoju finial
    gops.push(add(Sphere(lc + v(0.0, 0.0, 10.8), 0.6), 0.1));
    gops.push(add(Cone(lc + v(0.0, 0.0, 11.2), lc + v(0.0, 0.0, 11.9), 0.35, cfg.r_feature(0.25)), 0.05));
    for _ in 0..16 {
        // moss creeping between the stones
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(9.0, 22.0));
        let c = v(r * a.cos(), r * a.sin(), zz(0.05));
        let rr = rng.uniform(0.9, 1.7);
        let nm = Noise3::new(0.6, seed + 9);
        gops.push(add(
            Displace(
                Ellipsoid(c, v(rr * 1.6, rr, 0.35), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                move |p: V3| 0.12 * nm.at(p),
                0.12,
            ),
            0.2,
        ));
    }
    for _ in 0..12 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(12.0, 21.0));
        let c = v(r * a.cos(), r * a.sin(), zz(0.12));
        gops.push(add(Band::new(c, v(0.0, 0.0, 1.0), 0.95, 0.5, 0.14, Some(v((a * 3.0).cos(), (a * 3.0).sin(), 0.0))), 0.05));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
