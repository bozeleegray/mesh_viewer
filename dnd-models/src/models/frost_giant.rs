//! Frost Giant, Huge, on the 50 mm Large base (#1130): a raider of the frozen mountains, one boot up on a boulder
//! of the pass, greataxe hefted beside his head, looking down at whoever left a shield and a sword in the snow.
use crate::kits::fur::Bald;
use crate::kits::sculpt::hull;
use crate::kits::sculpt::ice_crystal;
use crate::bases::Style;
use crate::bases::textured_base;
use crate::geom::basis;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::kits::arms;
use crate::kits::biped;
use crate::kits::common::arange;
use crate::kits::common::gradient;
use crate::kits::common::grounded;
use crate::figure;
use crate::kits::fur::first_hit;
use crate::kits::monster;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::sdf::Cuboid;
use crate::sdf::Displace;
use crate::sdf::Ring;
use crate::sdf::Tube;
use std::sync::Arc;
use crate::bases::base_dims;
use crate::geom::modulo;
use crate::geom::{M3, UP, V3, v};
use crate::kits::fur::{LockFur, fur_pass};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{ghoul, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Prim, Sphere, add};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1130;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let fdm = cfg.fdm;
    let h = cfg.vox(0.165);
    let at_z = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Arc::new(Noise3::new(1.0, seed));
    let rock_top = 4.6;
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.4, 1.6, at_z(21.6)),
        pelvis_rot: v(4.0, 0.0, 6.0),
        chest_rot: v(6.0, -2.0, -12.0),
        head_rot: v(8.0, 0.0, 2.0),
        head_scale: 1.06,
        span_mul: 1.2,
        arm_mul: 1.12,
        leg_mul: 1.0,
        ankle: Sides(v(-6.6, 4.6, at_z(2.2)), v(6.6, -5.6, at_z(rock_top + 2.1))),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.35, -1.0, 0.2)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.22, -1.0, 0.0)),
        hand: Sides(v(-14.6, -5.6, at_z(28.0)), v(13.4, -6.8, at_z(21.5))),
        elbow_pole: Sides(v(-0.7, 0.6, -0.9), v(1.0, 0.7, -0.1)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rcc, rp, rh) = (jt.s, jt.hs, jt.rc, jt.rp, jt.rh);
    let pc = |q: V3| jt.chest + rcc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let ppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, at_z(54.0)), h);
    // torso in its scale coat
    let mut ops = pose::torso(&jt, 0.5, 1.2);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::leg(&jt, sx, 1.14));
    }
    ops.push(add(Ellipsoid(pc(v(0.0, 0.9, 2.7)), v(2.7, 1.6, 1.6) * s, rcc), 1.0));
    f.apply_ops(&ops);
    let (rowh, n) = (1.75, 22.0);
    f.ripple(0.9, |w| {
        let q = rcc.inv(w - jt.chest);
        let zlo = rp.inv(w - jt.pelvis)[2];
        let row = (-q[2] / rowh).floor();
        let mut best: f64 = -1.0;
        for k in [0.0, 1.0] {
            // each scale hangs over the row under it: take the higher of the two that overlap here
            let r = row - k;
            let a = q[0].atan2(-q[1]) * n / (2.0 * PI) + 0.5 * modulo(r, 2.0);
            let a: f64 = 2.0 * (a - a.floor()) - 1.0;
            let b = (-q[2] / rowh - r) / 1.5; // 0 at the root, 1 at the rounded tip
            let lim = 1.0 - 0.36 * a * a - 0.3 * a.powi(6);
            let hgt = 0.12 + 0.42 * b + 0.1 * (1.0 - a.abs() / 0.18).clamp(0.0, 1.0);
            best = best.max(if b < lim { hgt * ((lim - b) / 0.06 + 0.35).clamp(0.0, 1.0) } else { 0.0 });
        }
        let m = ((zlo + 1.0) / 0.8).clamp(0.0, 1.0) * ((9.0 - q[0].hypot(q[1])) / 0.8).clamp(0.0, 1.0);
        (0.2 - best) * m * cfg.pick(1.0, 0.5)
    });
    // bare arms
    let mut ao = Vec::new();
    ao.extend(pose::arm(&jt, -1.0, 1.14, false));
    ao.extend(pose::arm(&jt, 1.0, 1.14, false));
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (el - sh).unit();
        let fr = ax.cross((wr - el).unit()).cross(ax).unit(); // the side the elbow folds to: biceps
        let mm = M3([fr.cross(ax), fr, ax]);
        let ln = (el - sh).len();
        ao.push(add(Ellipsoid(sh + ax * ln * 0.56 + fr * 0.85, v(1.35, 1.3, 2.7), mm), 0.25));
        ao.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.9 + mm.0[0] * 0.5, v(1.1, 1.05, 2.9), mm), 0.25));
        ao.push(add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.9 - mm.0[0] * 0.6, v(1.1, 1.05, 2.6), mm), 0.25));
        ao.push(add(Sphere(el - fr * 0.55 + ax * 0.2, 1.05), 0.3));
        let fa = (wr - el).unit();
        let mf = M3([fr.cross(fa).unit(), (fr - fa * fr.dot(fa)).unit(), fa]);
        for o in [-0.75, 0.75] {
            ao.push(add(Ellipsoid(el + fa * 2.6 + mf.0[0] * o, v(1.05, 1.35, 2.5), mf), 0.3));
        }
    }
    f.apply_ops(&ao);
    // kilt: overlapping hide lappets, flaring over the thighs
    let yaw = 6.0;
    let zb = pp(v(0.0, 0.0, 0.7));
    for k in 0..13 {
        let a = (yaw - 180.0 + 360.0 * (k as f64 + 0.5) / 13.0).to_radians();
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let d = v(d[0], d[1], 0.0).unit();
        let Some(p) = f.surface_point(zb, d, 10.0) else { continue };
        let side = d.cross(UP);
        let front = (-d[1]).max(0.0);
        let ll = 7.6 + rng.uniform(-0.5, 0.5);
        f.add(
            ghoul::flap(
                p - d * 0.35,
                side,
                d,
                (ll, 1.45, 1.95),
                cfg.pick(1.15, 1.35),
                (0.22, 1.6),
                seed + k,
                ghoul::Hang { lean: 0.24 + 0.22 * front, jag: cfg.pick(0.35, 0.2), ..Default::default() },
            ),
            0.25,
        );
    }
    // fur boots
    for sx in [-1.0, 1.0] {
        let gr = if sx < 0.0 { at_z(0.1) } else { at_z(rock_top - 0.05) };
        let mut big = jt;
        big.s = 1.24 * s;
        let (bo, bd) = pose::boot_ops(&big, sx, true, 0.62, gr);
        f.apply_ops(&bo);
        if !fdm {
            f.apply_ops(&bd[..1]);
        }
    }
    // mantle and cloak
    let mut mo = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let ax = (jt.elbow[sx] - sh).unit();
        mo.push(add(Ellipsoid(sh + ax * 0.6 + UP * 0.5, v(3.3, 3.2, 2.9), M3::ID), 0.8));
        mo.push(add(Cone(pc(v(sx * 2.9, -0.7, 2.7)), pc(v(sx * 1.1, -2.05, 1.5)), 1.7, 1.35), 0.8));
    }
    mo.push(add(Ellipsoid(pc(v(0.0, 1.5, 2.3)), v(4.6, 1.6, 1.9) * s, rcc), 1.0));
    f.apply_ops(&mo);
    let back = pc(v(0.0, 2.0, 2.4));
    let bk = v((rcc * v(0.0, 1.0, 0.0))[0] * 0.6, 1.0, 0.0).unit();
    let side = UP.cross(bk);
    f.add(
        ghoul::flap(
            back,
            side,
            bk,
            (27.0, 5.6, 7.8),
            cfg.pick(2.3, 2.9),
            (cfg.pick(0.7, 0.35), 5.0),
            seed + 3,
            ghoul::Hang { cup: 0.028, lean: 0.06, jag: 0.25 },
        ),
        0.7,
    );
    let mut regs = Vec::new();
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        let sh = jt.sh[sx];
        let ax = (jt.elbow[sx] - sh).unit();
        regs.push(LockFur::new(
            cfg,
            vec![(pc(v(sx * 1.6, 0.4, 3.1)), sh + ax * 1.0, 3.4)],
            v(sx * 0.75, 0.0, -1.0).unit(),
            1.25,
            3.0,
            0.62,
            seed + i as u64,
        ));
        regs.push(LockFur::new(
            cfg,
            vec![(pc(v(sx * 2.9, -0.7, 2.7)), pc(v(sx * 1.1, -2.05, 1.5)), 1.6)],
            v(-sx * 0.3, -0.2, -1.0).unit(),
            1.1,
            2.6,
            0.55,
            seed + 4 + i as u64,
        ));
        let (an, kn) = (jt.ankle[sx], jt.knee[sx]);
        regs.push(LockFur::new(
            cfg,
            vec![(an + UP * 0.6, an + (kn - an) * 0.62, 2.0)],
            -UP,
            1.05,
            2.4,
            0.55,
            seed + 8 + i as u64,
        ));
    }
    for x in [-4.6, 0.0, 4.6] {
        regs.push(LockFur::new(
            cfg,
            vec![(back + side * x + bk * 1.6 + UP * 0.5, back + side * x * 1.2 + bk * 2.8 - UP * 26.0, 2.3)],
            -UP,
            cfg.pick(1.45, 1.8),
            3.6,
            cfg.pick(0.62, 0.5),
            seed + 20,
        ));
    }
    let face_quiet = vec![(jt.neck, ppp(v(0.0, 0.0, 0.0)), 2.0)];
    fur_pass(&mut f, &regs, &Bald, &face_quiet, 1.0);
    let grain = nz.clone();
    let strand = move |p: V3| 0.09 * grain.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 0.45));
    let lock_tube = |qq: &[V3], r0: f64, r1: f64, r2: f64| {
        let w = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.4, 1.0], &[r0, r1, cfg.pick(r2, r2.max(0.52))]))
            .collect::<Vec<_>>();
        Displace(Tube::new(&qq, &w, true), strand.clone(), 0.12)
    };
    // free locks along the lower edge of the mantle, over the arms and the chest, and on the collar
    let mut roots = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let ax = (jt.elbow[sx] - sh).unit();
        let e1 = ax.cross(v(0.0, 1.0, 0.2)).unit();
        let e2 = ax.cross(e1);
        for (ringg, (off, nn)) in [(2.3, 13), (0.7, 12)].into_iter().enumerate() {
            for j in 0..nn {
                let a = 2.0 * PI * (j as f64 + 0.5 * ringg as f64) / nn as f64 + rng.uniform(-0.12, 0.12);
                let d = e1 * a.cos() + e2 * a.sin();
                if d.dot(v(-sx, 0.0, 0.0)) > 0.75 {
                    continue;
                }
                if let Some(p) = f.surface_point(sh + ax * off, d, 5.0) {
                    roots.push((p, d, (ax * 0.9 - UP * 0.5 + d * 0.12).unit(), rng.uniform(2.5, 3.6)));
                }
            }
        }
        for j in 0..7 {
            let t = j as f64 / 6.0;
            let c = pc(v(sx * (3.0 - 1.9 * t), -0.4 - 1.3 * t, 2.5 - 1.0 * t));
            let d = (rcc * v(sx * 0.15, -1.0, -0.35)).unit();
            if let Some(p) = f.surface_point(c, d, 6.0) {
                roots.push((p, d, v(-sx * 0.12, -0.12, -1.0).unit(), rng.uniform(2.2, 3.2)));
            }
        }
    }
    let mut lk = Vec::new();
    for (p, d, fall, ln) in roots.iter().copied() {
        let qq = spline(
            &[p - d * 0.7 - fall * 0.5, p - d * 0.15 + fall * ln * 0.35, p - d * 0.05 + fall * ln * 0.7, p + fall * ln],
            3,
        );
        lk.push(add(lock_tube(&qq, 0.7, 0.78, 0.3), 0.2));
    }
    for sx in [-1.0, 1.0] {
        // locks hanging over the boot tops
        let (an, kn) = (jt.ankle[sx], jt.knee[sx]);
        let c = an + (kn - an) * 0.62;
        for j in 0..12 {
            let a = 2.0 * PI * j as f64 / 12.0;
            let d = v(a.cos(), a.sin(), 0.0);
            let qq = spline(
                &[
                    c + d * 1.5 + UP * 0.3,
                    c + d * 2.15 - UP * 0.4,
                    c + d * 2.2 - UP * 1.5,
                    c + d * 2.1 - UP * rng.uniform(2.3, 3.1),
                ],
                3,
            );
            lk.push(add(lock_tube(&qq, 0.6, 0.66, 0.3), 0.15));
        }
    }
    for j in 0..15 {
        // and along the hem of the cloak, longer in the middle
        let u = -7.0 + j as f64;
        let zc = back[2] - 25.6 + rng.uniform(-0.3, 0.3);
        let c = back + side * u + UP * (zc - back[2]);
        let inside = arange(-3.0, 6.0, h * 0.5).filter(|t| f.sample(c + bk * *t) < 0.0).collect::<Vec<_>>();
        let (Some(first), Some(last)) = (inside.first(), inside.last()) else { continue };
        let c = c + bk * (if last - first < 4.5 { 0.5 * (first + last) } else { last - 1.2 });
        let ln = rng.uniform(2.6, 3.8) - 0.012 * u * u;
        let w = v(rng.uniform(-0.35, 0.35), rng.uniform(-0.1, 0.4), 0.0);
        lk.push(add(
            lock_tube(
                &spline(&[c + UP * 1.2, c - UP * ln * 0.3, c + w * 0.5 - UP * ln * 0.7, c + w - UP * ln], 3),
                0.9,
                1.0,
                0.36,
            ),
            0.3,
        ));
    }
    f.apply_ops(&lk);
    // crossed thongs on the shins
    for sx in [-1.0, 1.0] {
        let (an, kn) = (jt.ankle[sx], jt.knee[sx]);
        let ax = (kn - an).unit();
        for ph in [0.0, PI] {
            let mut qq = Vec::new();
            for t in linspace(0.06, 0.42, 30) {
                let a = ph + t * 2.0 * PI * 2.6;
                let d = v(a.cos(), a.sin(), 0.0) - ax * ax.dot(v(a.cos(), a.sin(), 0.0));
                if let Some(p) = f.surface_point(an + (kn - an) * t, d, 3.4) {
                    qq.push(p - d.unit() * 0.05);
                }
            }
            if qq.len() > 3 {
                f.add(Tube::new(&qq, &vec![cfg.pick(0.36, 0.5); qq.len()], false), 0.06);
            }
        }
    }
    // belt with a boss, and the war horn
    let bc = pp(v(0.0, 0.0, 1.5));
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 49) {
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        if let Some(p) = first_hit(&f, bc, d, 9.0) {
            ring.push(bc + d * (p - bc).dot(d).min(5.4));
        }
    }
    for dz in [-0.55, 0.0, 0.55] {
        f.add(
            Tube::new(
                &ring.iter().copied().map(|pppp| pppp + UP * dz).collect::<Vec<_>>(),
                &vec![if dz == 0.0 { 0.75 } else { 0.62 }; ring.len()],
                false,
            ),
            0.08,
        );
    }
    let fw = (rp * v(0.0, -1.0, 0.0)).unit();
    let bp = ring[0] + fw * 0.5;
    f.add(Cone(bp - fw * 0.6, bp + fw * 0.05, 1.85, 1.75), 0.06);
    f.add(Ring(bp + fw * 1.0, fw.unit(), 1.75, 0.36), 0.08);
    f.add(Sphere(bp + fw * 1.2, 0.95), 0.1);
    for i in 0..8 {
        let a = 2.0 * PI * i as f64 / 8.0;
        let sd = fw.cross(UP);
        f.add(Sphere(bp + fw * 1.55 + (sd * a.cos() + UP * a.sin()) * 1.32, 0.27), 0.04);
    }
    let hr = ring[(ring.len() as f64 * 0.14) as usize] + v(0.7, -0.9, -0.6); // horn at the left front of the belt
    let qq = spline(&[hr + v(-1.5, -0.7, 0.4), hr + v(0.2, -1.0, -1.9), hr + v(2.6, -0.6, -2.6), hr + v(4.6, 0.2, -1.4)], 5);
    f.add(Tube::new(&qq, &linspace(0.5, 1.45, qq.len()).collect::<Vec<_>>(), true), 0.05);
    let he = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
    f.sub(Sphere(qq[qq.len() - 1] + he * 1.5, 1.05), 0.05);
    for (i, rrr) in [(3, 0.78), (8, 1.1), (13, 1.42)] {
        f.add(Ring(qq[i], (qq[i + 1] - qq[i - 1]).unit(), rrr, 0.28), 0.05);
    }
    f.add(Tube::new(&[hr + v(-0.4, 0.6, 0.6), qq[3]], &[0.42, 0.42], false), 0.1);
    f.add(Tube::new(&[hr + v(1.4, 1.2, 0.6), qq[8]], &[0.42, 0.42], false), 0.1);
    // bracers
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let ln = (wr - el).len();
        let (aa, bb) = (el + ax * ln * 0.42, el + ax * ln * 0.93);
        f.add(Cone(aa, bb, 1.85, 1.45), 0.0);
        f.add(Ring(aa - ax * 0.7, ax.unit(), 1.72, 0.42), 0.1);
        f.add(Ring(bb + ax * 0.4, ax.unit(), 1.36, 0.4), 0.1);
        f.add(Ring((aa + bb) * 0.5, ax.unit(), 1.68, 0.3), 0.08);
        let e1 = ax.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = ax.cross(e1);
        for [t, rrr] in [[0.24, 1.76], [0.76, 1.56]] {
            for i in 0..9 {
                let ann = 2.0 * PI * i as f64 / 9.0;
                f.add(Sphere(aa + (bb - aa) * t + (e1 * ann.cos() + e2 * ann.sin()) * rrr, 0.32), 0.04);
            }
        }
    }
    // the left fist
    let fa = (jt.hand[1.0] - jt.elbow[1.0]).unit();
    let hl = jt.hand[1.0] + fa * 1.5;
    f.add(Cone(jt.wrist[1.0], hl, 0.85 * s, 0.75 * s), 0.4);
    f.apply_ops(&biped::fist_ops(hl, fa, v(1.0, -0.35, 0.45), cfg.pick(1.65, 1.75)));
    for x in [-0.415, -0.005, 0.405] {
        // grooves between the fingers
        let mm = basis(fa, v(1.0, -0.35, 0.45));
        let g =
            [v(x, 0.62, 0.85), v(x, 0.2, 1.3), v(x, -0.5, 1.22)].into_iter().map(|qqq| hl + mm * qqq * 1.65).collect::<Vec<_>>();
        f.sub(Tube::new(&g, &vec![0.17; 3], false), 0.05);
    }
    // greataxe in the right fist
    let hand = jt.hand[-1.0];
    let ax = v(-0.1, 0.1, 1.0).unit();
    let bd = (v(1.0, -0.28, 0.0) - ax * v(1.0, -0.28, 0.0).dot(ax)).unit();
    let nrm = ax.cross(bd);
    let rs = 0.82;
    let (butt, top) = (hand - ax * 15.0, hand + ax * 17.0);
    let wood = |p: V3| 0.06 * nz.at(v(p[0] * 2.6, p[1] * 2.6, p[2] * 0.35));
    f.add(Displace(Cone(butt, top, rs, rs), wood, 0.1), 0.0);
    f.add(Sphere(butt, 1.25), 0.15);
    f.add(Cone(butt - ax * 0.6, butt - ax * 2.2, 0.95, cfg.pick(0.35, 0.55)), 0.15);
    f.add(Ring(butt + ax * 1.3, ax.unit(), rs + 0.1, 0.33), 0.06);
    for [z0, z1] in [[-7.5, -2.6], [2.7, 6.2]] {
        // bound grip
        for zz in arange(z0, z1, cfg.pick(0.62, 1.1)).collect::<Vec<_>>() {
            f.add(Ring(hand + ax * zz, (ax + bd * 0.18).unit(), rs + 0.02, cfg.pick(0.25, 0.36)), 0.05);
        }
    }
    let hc = hand + ax * 12.6;
    f.add(Cuboid(hc, v(1.35, 1.25, 2.5), 0.35, M3([bd, nrm, ax])), 0.1); // socket
    for zz in [-2.6, 2.6] {
        f.add(Ring(hc + ax * zz, ax.unit(), 1.2, 0.4), 0.1);
    }
    let arc = linspace(-1.36, 1.36, 15).map(|t| [5.9 * t.sin(), 2.4 + 4.6 * t.cos().powf(0.85)]).collect::<Vec<_>>();
    let poly =
        [[[vec![[-1.7, 0.6]], vec![[-2.1, 2.4], [-3.6, 3.0]]].concat(), arc].concat(), vec![[3.6, 3.0], [2.1, 2.4], [1.7, 0.6]]]
            .concat();
    let mask = [[vec![false; 3], vec![true; 14]].concat(), vec![false; 4]].concat();
    for sg in [-1.0, 1.0] {
        let pts = poly.iter().map(|[u, vv]| [*u, vv * (if sg > 0.0 { 1.0 } else { 0.92 })]).collect::<Vec<_>>();
        let vvv = bd * sg;
        f.add(
            monster::arms::Plate::new(hc, ax, vvv, &pts, cfg.pick(1.35, 1.7), Some(cfg.pick(0.42, 1.1)), 2.1, Some(&mask), 0.08),
            0.12,
        );
        if !fdm {
            for face in [-1.0, 1.0] {
                let o = hc + vvv * 3.3 + nrm * face * 0.72;
                for [[u0, w0], [u1, w1]] in [
                    [[-1.5, -0.4], [1.5, -0.4]],
                    [[0.2, -0.4], [1.0, 0.65]],
                    [[-0.8, -0.4], [0.0, 0.65]],
                    [[-1.5, 0.65], [-0.9, 0.1]],
                ] {
                    f.sub(Cone(o + ax * u0 + vvv * w0, o + ax * u1 + vvv * w1, 0.17, 0.17), 0.04);
                }
            }
        }
    }
    for (sg, u, rrr) in [(1.0, 1.9, 0.5), (1.0, -2.6, 0.38), (-1.0, 0.4, 0.45), (-1.0, -3.0, 0.35)] {
        // nicks in the edge
        let vvv = bd * sg;
        let edge = (2.4 + 4.6 * (1.0 - (u / 5.9_f64).powi(2)).max(0.0).sqrt().powf(0.85)) * (if sg > 0.0 { 1.0 } else { 0.92 });
        let c = hc + ax * u + vvv * (edge + 0.12);
        f.sub(Cone(c - nrm, c + nrm, rrr, rrr), 0.05);
    }
    f.add(Cone(top - ax * 1.5, top + ax * 2.6, 0.95, cfg.pick(0.34, 0.55)), 0.15);
    f.add(Cone(jt.wrist[-1.0], hand, 0.85 * s, 0.72 * s), 0.4);
    let (mut fb, fd) = pose::fist(cfg, hand, ax, (hand - jt.elbow[-1.0]).unit() * 0.6 + v(-0.8, -0.35, 0.1), 1.62);
    fb.extend(fd);
    f.apply_ops(&fb);
    // head
    f.apply_ops(&vec![
        add(ee(v(0.0, 0.2, 0.1), v(1.95, 2.2, 2.2), None), 0.35),
        add(ee(v(0.0, -0.75, -1.15), v(1.7, 1.5, 1.6), None), 0.7),
        add(ee(v(0.0, -1.72, 0.52), v(1.5, 0.6, 0.42), None), 0.35),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.02, -1.72, -0.55), v(0.62, 0.58, 0.4), None), 0.3);
        f.sub(ee(v(sx * 0.74, -2.32, 0.0), v(0.5, 0.5, 0.32), None), 0.14);
        f.add(Sphere(ppp(v(sx * 0.72, -1.84, -0.02)), 0.34 * hs), 0.03);
        f.add(ee(v(sx * 0.72, -2.08, 0.24), v(0.52, 0.22, 0.14), Some(rot(0.0, sx * 16.0, 0.0))), 0.07);
        f.add(ee(v(sx * 0.72, -2.06, -0.3), v(0.46, 0.2, 0.12), None), 0.07);
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.28, -2.4, 0.42)), ppp(v(sx * 0.8, -2.36, 0.66)), ppp(v(sx * 1.5, -1.85, 0.72))], 4),
                &linspace(0.42, 0.3, 9).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    f.add(Cone(ppp(v(0.0, -2.05, 0.25)), ppp(v(0.05, -2.75, -0.62)), 0.3 * hs, 0.44 * hs), 0.18);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.45, -2.38, -0.72)), 0.32 * hs), 0.12);
    }
    f.add(ee(v(0.0, -2.12, -1.72), v(0.7, 0.35, 0.22), None), 0.1); // lower lip
    f.sub(Cone(ppp(v(-0.6, -2.5, -1.45)), ppp(v(0.6, -2.5, -1.45)), 0.16 * hs, 0.16 * hs), 0.08);
    let braid = |f: &mut Field, pts: &[V3], r0: f64, r1: f64, turns: f64| {
        let qq = spline(pts, 10);
        let nnn = qq.len();
        let ttt = gradient(&qq);
        let core = linspace(r0, r1, nnn).collect::<Vec<_>>();
        f.add(Tube::new(&qq, &core.iter().copied().map(|tt| tt * 0.72).collect::<Vec<_>>(), false), 0.05);
        for ii in 0..3 {
            let mut out = Vec::new();
            for jj in 0..nnn {
                let tt = ttt[jj].unit();
                let sdd = tt.cross(rh * v(0.0, -1.0, 0.0)).unit();
                let frr = sdd.cross(tt);
                let www = 2.0 * PI * (turns * jj as f64 / (nnn as f64 - 1.0) + ii as f64 / 3.0);
                out.push(qq[jj] + sdd * core[jj] * 0.72 * www.sin() + frr * core[jj] * 0.42 * (2.0 * www).sin());
            }
            f.add(Tube::new(&out, &core.iter().copied().map(|tt| tt * 0.6).collect::<Vec<_>>(), false), 0.05);
        }
    };
    // hair behind and beside the face, falling over the mantle
    for j in 0..15 {
        let a = (-112.0 + 224.0 * j as f64 / 14.0).to_radians();
        let (c, sn) = (a.cos(), a.sin());
        let r1 = ppp(v(2.05 * sn, 0.35 + 2.2 * c, 0.4));
        let r2 = ppp(v(2.35 * sn, 0.5 + 2.5 * c, -1.6));
        let o = v(r2[0] - jt.head[0], r2[1] - jt.head[1], 0.0).unit();
        let ln = rng.uniform(3.8, 5.2) + 1.4 * c.max(0.0);
        let qq = spline(
            &[
                r1,
                r2,
                r2 + o * rng.uniform(0.9, 1.5) - UP * ln * 0.5,
                r2 + o * rng.uniform(1.3, 2.3) - UP * ln + V3(std::array::from_fn(|_| rng.uniform(-0.4, 0.4))),
            ],
            4,
        );
        f.add(lock_tube(&qq, 0.75, 0.82, 0.32), 0.08);
    }
    // beard: a combed mass from the cheeks, gathered into three braids
    for (roww, (nb, y0, z0, ln0)) in [(13, -1.2, -1.35, 2.6), (9, -1.75, -2.1, 3.2)].into_iter().enumerate() {
        for j in 0..nb {
            let u = -1.0 + 2.0 * j as f64 / (nb as f64 - 1.0);
            let p = ppp(v(1.8 * u * (1.0 - 0.25 * roww as f64), y0 + 0.95 * u * u, z0 + 0.85 * u * u));
            let d = rh * v(0.5 * u, -0.8 + 0.5 * u * u, -0.2).unit();
            let tip = p + d * 1.1 - UP * (ln0 * (1.1 - 0.35 * u.abs())) + v(-0.6 * u, -0.3, 0.0);
            f.add(lock_tube(&spline(&[p, p + d * 0.9, (p + d * 1.3 + tip) * 0.5, tip], 3), 0.6, 0.76, 0.36), 0.1);
        }
    }
    f.add(ee(v(0.0, -1.75, -3.0), v(1.35, 0.95, 1.3), None), 0.35);
    for (sx, ln, r0) in [(-1.0, 6.6, 0.88), (1.0, 6.6, 0.88), (0.0, 8.8, 1.05)] {
        let a = ppp(v(sx * 0.95, -2.2 - (if sx == 0.0 { 0.25 } else { 0.0 }), -3.0));
        let b = a + v(sx * 0.9, -1.5, -ln * 0.5);
        let e = a + v(sx * 1.25, -1.45, -ln);
        braid(&mut f, &vec![a, b, e], r0, r0 * 0.8, 2.6);
        let d = (e - b).unit();
        f.add(Ring(e, d.unit(), r0 * 0.85, 0.4), 0.05);
        f.add(Cone(e - d * 0.2, e + d * 0.3, r0 * 0.85, r0 * 0.85), 0.05);
        f.add(lock_tube(&vec![e, e + d * 0.9, e + d * 2.1], 0.7, 0.85, 0.35), 0.08);
    }
    for sx in [-1.0, 1.0] {
        // moustache
        let qq = spline(
            &[
                ppp(v(sx * 0.08, -2.5, -1.02)),
                ppp(v(sx * 0.75, -2.5, -1.2)),
                ppp(v(sx * 1.4, -2.2, -1.9)),
                ppp(v(sx * 1.7, -2.15, -3.0)),
            ],
            4,
        );
        f.add(lock_tube(&qq, 0.5, 0.72, 0.36), 0.08);
    }
    // helm: dome, brow band, cross bands, nasal, horns
    let up_h = rh * UP;
    let helm = |p: V3| {
        let q = rh.inv(p - jt.head) / hs - v(0.0, 0.15, 0.55);
        let r = v(q[0] / 2.3, q[1] / 2.55, q[2].max(0.0) / 2.45).len();
        ((r - 1.0) * 2.2).max(-q[2] - 0.05) * hs * 0.9
    };
    f.add(Func(helm, ppp(v(0.0, 0.0, 1.0)) - V3::splat(6.0), ppp(v(0.0, 0.0, 1.0)) + V3::splat(6.0)), 0.0);
    let nnn = 48;
    let band = linspace(0.0, 2.0 * PI, nnn + 1).map(|a| ppp(v(2.33 * a.sin(), 0.15 - 2.58 * a.cos(), 0.68))).collect::<Vec<_>>();
    f.add(Tube::new(&band, &vec![0.5; band.len()], false), 0.05);
    f.add(
        Tube::new(&band.iter().copied().map(|pppp| pppp + up_h * 0.55).collect::<Vec<_>>(), &vec![0.42; band.len()], false),
        0.05,
    );
    let dome = |az: f64, t: f64| ppp(v(2.32 * az.sin() * t.cos(), 0.15 - 2.57 * az.cos() * t.cos(), 0.55 + 2.47 * t.sin()));
    for az in [0.0, PI / 2.0, PI, 3.0 * PI / 2.0] {
        for off in [-0.2, 0.2] {
            f.add(
                Tube::new(
                    &linspace(0.1, 1.25, 12)
                        .map(|t| if t < 1.2 { dome(az + off * (1.0 - 0.0 * t), t) } else { ppp(v(0.0, 0.15, 3.02)) })
                        .collect::<Vec<_>>(),
                    &vec![0.34; 12],
                    false,
                ),
                0.08,
            );
        }
    }
    for j in 0..16 {
        let a = 2.0 * PI * (j as f64 + 0.5) / 16.0;
        f.add(Sphere(ppp(v(2.62 * a.sin(), 0.15 - 2.87 * a.cos(), 0.86)), 0.3), 0.04);
    }
    f.add(Cone(ppp(v(0.0, 0.15, 2.9)), ppp(v(0.0, 0.15, 3.75)), 0.85, cfg.pick(0.4, 0.55)), 0.25); // finial
    // nasal
    f.add(
        Tube::new(
            &spline(&[ppp(v(0.0, -2.45, 1.0)), ppp(v(0.0, -2.72, 0.25)), ppp(v(0.0, -2.98, -0.4))], 4),
            &[[vec![0.55; 4], vec![0.5; 4]].concat(), vec![0.55]].concat(),
            false,
        ),
        0.1,
    );
    for sx in [-1.0, 1.0] {
        let rt = ppp(v(sx * 1.9, 0.1, 1.35));
        let qq = spline(
            &[
                rt,
                ppp(v(sx * 3.3, 0.0, 1.55)),
                ppp(v(sx * 4.5, -0.25, 2.6)),
                ppp(v(sx * 4.7, -0.7, 4.2)),
                ppp(v(sx * 4.0, -1.1, 5.6)),
            ],
            6,
        );
        let w = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.3, 1.0], &[1.3, 1.15, cfg.pick(0.36, 0.55)]))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &w, true), 0.1);
        f.add(Ring(ppp(v(sx * 2.55, 0.05, 1.42)), (rh * v(sx, 0.0, 0.1)).unit(), 1.25, 0.42), 0.1);
        for i in (7..19).step_by(2) {
            // growth rings
            if !cfg.fdm {
                f.sub(Ring(qq[i], (qq[i + 1] - qq[i - 1]).unit(), w[i] + 0.05, 0.13), 0.04);
            }
        }
    }
    let head_top = ppp(v(0.0, 0.15, 3.75))[2] - hh;
    // boulder under the left boot
    let rc = v(7.2, -8.0, at_z(0.0));
    let crag = |p: V3| 0.16 * nz.at(v(p[0] * 0.8, p[1] * 0.8, p[2] * 0.8)) + 0.05 * nz.at(v(p[0] * 2.4, p[1] * 2.4, p[2] * 2.4));
    let (mut ns, mut ds) = (vec![UP, v(0.1, -0.35, 1.0), v(0.4, 0.1, 1.0)], vec![rock_top, rock_top * 1.03, rock_top * 1.05]);
    for i in 0..11 {
        let a = 2.0 * PI * i as f64 / 11.0 + rng.uniform(-0.2, 0.2);
        ns.push(v(a.cos(), a.sin(), rng.uniform(0.1, 0.75)));
        ds.push(1.0 / (a.cos() / 5.4).hypot(a.sin() / 8.0) * rng.uniform(0.95, 1.08));
    }
    f.add(Displace(hull(rc, &ns, &ds, 11.0), crag, 0.25), 0.12);
    for [x, y, rrrr, zt] in
        [[14.3, -11.0, 2.6, 2.4], [0.4, -11.8, 2.0, 1.8], [-15.5, 9.5, 3.4, 3.0], [-19.0, 5.2, 2.0, 1.9], [2.8, 18.6, 2.6, 2.2]]
    {
        let mut ns = vec![UP + rng.normal3(0.0, 1.0) * 0.2];
        let turn = rng.uniform(0.0, 1.0);
        ns.extend(arange(0.0, 6.2, 0.9).map(|a| v((a + turn).cos(), (a + turn).sin(), rng.uniform(0.1, 0.7))));
        let mut ds = vec![zt];
        ds.extend(ns[1..].iter().map(|_| rrrr * rng.uniform(0.85, 1.1)));
        f.add(Displace(hull(v(x, y, at_z(0.0)), &ns, &ds, rrrr * 2.0), crag, 0.25), 0.12);
    }
    // ice crystals
    for (i, [x, y, dx, dy, ll, rrr]) in [
        [15.4, 6.6, 0.12, 0.05, 17.0, 2.0],
        [18.4, 3.6, 0.22, -0.18, 10.5, 1.5],
        [12.6, 9.8, -0.1, 0.25, 11.5, 1.6],
        [17.0, 10.4, 0.2, 0.3, 8.0, 1.4],
        [19.6, 7.4, 0.35, 0.05, 6.5, 1.2],
        [13.0, 5.0, -0.3, -0.35, 6.5, 1.2],
        [-17.6, -5.2, -0.2, -0.15, 6.2, 1.2],
        [-19.4, -2.4, -0.3, 0.1, 4.4, 1.0],
    ]
    .into_iter()
    .enumerate()
    {
        f.add(ice_crystal(cfg, v(x, y, gg - 0.3), v(dx, dy, 1.0), ll, rrr, 0.4 + i as f64), 0.05);
    }
    // the defeated: a split round shield half under the snow, and a sword
    let sc = v(-10.6, -13.2, at_z(3.0));
    let ms = rot(38.0, -12.0, -24.0);
    let sr = 4.7;
    let shield = |p: V3| {
        let q = ms.inv(p - sc);
        let r = q[0].hypot(q[1]);
        let plank = (q[0] / 1.55 + 0.5 - (q[0] / 1.55 + 0.5).floor() - 0.5).abs();
        let t = cfg.pick(0.5, 0.65) - 0.2 * ((plank - 0.4) / 0.1).clamp(0.0, 1.0);
        let d = ((q[2] + 0.02 * r * r).abs() - t).max(r - sr);
        // an axe split it
        let notch = ((q[0] - 1.1 - 0.18 * q[1]).abs() - 0.28 * (q[1] - 0.6).clamp(0.0, 9.0)).max(0.6 - q[1]);
        d.max(-notch)
    };
    f.add(Func(shield, sc - V3::splat(5.6), sc + V3::splat(5.6)), 0.0);
    let snn = ms * UP;
    let rim =
        linspace(0.62, 2.0 * PI - 0.02, 40).map(|t| sc + ms * v(sr * t.sin(), sr * t.cos(), -0.02 * sr * sr)).collect::<Vec<_>>();
    f.add(Tube::new(&rim, &vec![0.6; rim.len()], false), 0.05);
    f.add(Ellipsoid(sc + snn * 0.4, v(1.35, 1.35, 1.05), ms), 0.06);
    f.add(Ring(sc + snn * 0.45, snn.unit(), 1.55, 0.32), 0.05);
    arms::longsword(
        cfg,
        &mut f,
        v(-1.8, -17.6, gg - 1.4),
        v(-0.22, -0.02, 1.0),
        v(0.35, -1.0, 0.0),
        8.4,
        2.4,
        Some(cfg.pick(0.9, 1.25)),
        Some(cfg.pick(0.5, 1.05)),
    );
    // snow: rounded drifts over the rock, banked round everything that stands in it
    let (n2, n3) = (Noise2::new(7.0, seed + 5), Noise2::new(2.2, seed + 6));
    let snow = |p: V3| {
        let mut vv = n2.at(p[0], p[1]) + 0.18 * n3.at(p[0], p[1]);
        for [x, y, rrr, www] in [
            [-9.0, -9.5, 4.0, 0.9],
            [-2.0, -17.5, 3.0, 0.9],
            [15.5, 7.0, 6.5, 0.9],
            [-6.6, 4.0, 5.5, 0.8],
            [-17.0, 3.0, 6.0, 0.7],
            [4.0, 17.0, 6.0, 0.6],
            [15.0, -9.0, 5.0, 0.6],
        ] {
            vv = vv + www * (-((p[0] - x).powi(2) + (p[1] - y).powi(2)) / (rrr * rrr)).exp();
        }
        let qqq = ((vv + 0.05) / 0.75).clamp(0.0, 1.0);
        let topp = gg - 0.25 + 1.55 * (1.0 - (1.0 - qqq).powi(2)).sqrt() * (1.0 + 0.15 * n3.at(p[0], p[1]));
        let rrr = (p[0] * p[0] + p[1] * p[1]).sqrt();
        (p[2] - (topp - 2.4 * ((rrr - r_top + 3.6) / 3.0).clamp(0.0, 1.0).powi(2))) * 0.8
    };
    f.add(Func(snow, v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 2.4)), 0.45);
    // snow lying on the boulder: a cap over its top, thinning out toward the boot
    let cap = |p: V3| {
        let e = (((p[0] - 7.6) / 4.6).powi(2) + ((p[1] + 7.6) / 7.0).powi(2)).sqrt()
            + 0.16 * n3.at(p[0], p[1])
            + 0.12 * n2.at(p[0], p[1]);
        let qqq = ((1.0 - e) / 0.35).clamp(0.0, 1.0);
        let tt = 0.75 * (1.0 - (1.0 - qqq).powi(2)).sqrt() * (1.0 + 0.2 * n3.at(p[0], p[1])) - 0.25;
        ((p[2] - at_z(rock_top) - tt) * 0.8).max((at_z(rock_top - 1.0) - p[2]).max((e - 1.0) * 3.0))
    };
    f.add(Func(cap, v(0.0, -17.0, at_z(rock_top - 1.0)), v(14.5, 2.0, at_z(rock_top + 1.2))), 0.3);
    // clip to the base
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3) - 0.6 * ((p[2] - at_z(6.0)) / 6.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hh);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
