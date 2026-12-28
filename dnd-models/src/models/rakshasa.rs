//! Rakshasa, Medium, 25 mm base: a fiend with the head of a tiger, dressed as a noble in rich robes,
//! standing in a palace chamber beside a smoking brazier, the left hand raised in a spellcasting gesture
//! (its hands are reversed, the palms where the backs should be), the right holding a curved dagger low.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::parts::Slab;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{fiend, lion, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1100;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.09);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.8, zz(14.8)),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-2.0, 0.0, 8.0),
        head_rot: v(-13.0, 0.0, -10.0),
        span_mul: 1.0,
        head_scale: 1.12,
        ankle: Sides(v(-1.8, 1.6, zz(1.5)), v(1.8, -0.6, zz(1.5))),
        hand: Sides(v(-4.4, -3.6, zz(12.6)), v(5.6, -3.4, zz(23.0))),
        elbow_pole: Sides(v(-0.8, 0.4, -0.6), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, 0.1, 1.02);
    let mut det = Vec::new();
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.08, false));
    }
    // the long coat: pipe folds to the floor, split at the front
    for j in 0..16 {
        let a = 2.0 * PI * j as f64 / 16.0;
        if (a - 1.5 * PI).abs() < 0.3 {
            continue;
        }
        let top = pp(v(2.7 * a.cos(), 2.0 * a.sin(), 1.2));
        let bot = v(3.9 * a.cos(), 0.8 + 3.6 * a.sin(), zz(0.9));
        ops.push(add(Cone(top, bot, 0.65, 0.85), 0.3));
    }
    ops.push(add(Cone(pp(v(0.0, 0.0, 1.2)), v(0.0, 0.8, zz(1.0)), 2.5, 3.4), 0.5));
    // slippers with upturned toes peeping out at the front split
    for sx in [-1.0, 1.0] {
        let an = jt.ankle[sx];
        let c = v(an[0], an[1] - 1.8, zz(0.55));
        ops.push(add(Ellipsoid(c, v(0.8, 1.5, 0.55), M3::ID), 0.2));
        ops.push(add(Cone(c + v(0.0, -1.3, 0.1), c + v(0.0, -2.1, 0.75), 0.4, cfg.r_feature(0.24)), 0.15));
    }
    // the cat head with a ruff, set on the neck
    let rh = jt.rh;
    let sh = 1.7; // cat-head scale
    let hc = jt.head + rh * v(0.0, -0.3, -0.7);
    let (hb, hd, _) = lion::head_ops(cfg, hc, rh, sh, 24.0);
    ops.extend(hb);
    det.extend(hd); // (the Lion's thin ear shells are replaced by solid flaps below)
    let ppp = |q: V3| hc + rh * (q * sh);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(ppp(v(sx * 0.95, 0.0, -0.45)), v(0.6, 0.7, 0.75) * sh, rh), 0.5)); // cheek ruff
    }
    // hands, reversed: open left hand raised palm-out, the right gripping the dagger
    let hl = jt.hand[1.0];
    let fwd_l = (hl - jt.elbow[1.0]).unit();
    ops.extend(pose::open_hand(cfg, hl, fwd_l, v(0.0, 1.0, 0.0), 1.1, 1.6));
    let hr = jt.hand[-1.0];
    let dax = v(0.2, -0.8, -0.55).unit();
    let (fb, fd) = pose::fist(cfg, hr, dax, (hr - jt.elbow[-1.0]).unit(), 1.05);
    ops.extend(fb);
    det.extend(fd);
    let kside = dax.cross(v(0.0, 0.0, 1.0)).unit();
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(29.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // solid rounded ears with tufted tips (the Lion's thin ear shells do not survive the scale-up)
    for sx in [-1.0, 1.0] {
        let e0 = ppp(v(sx * 0.75, 0.25, 0.85));
        let re = rh * rot(0.0, sx * 22.0, 0.0);
        f.add(Ellipsoid(e0 + re * v(0.0, 0.0, 0.6) * sh, v(0.55, cfg.pick(0.32, 0.56), 0.75) * sh, re), 0.25);
        if !cfg.fdm {
            f.sub(Ellipsoid(e0 + re * v(0.0, -0.28, 0.65) * sh, v(0.3, 0.12, 0.45) * sh, re), 0.06);
        }
    }
    // bold tiger stripes on the brow, cheeks and the backs of the hands (a soft-edged displacement band)
    if !cfg.fdm {
        let noise = Noise3::new(0.9, seed + 7);
        let ss = |x: f64| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let hands = [(hl, fwd_l), (hr, (hr - jt.elbow[-1.0]).unit())];
        f.ripple(0.5, |p| {
            let nw = noise.at(p);
            let q = rh.inv(p - hc) / sh;
            let near = ((2.4 - q.len()) / 0.3).clamp(0.0, 1.0);
            let brow = ss((q[2] - 0.4) / 0.3) * ss((q[1] + 1.15) / 0.3) * ss((0.8 - q[1]) / 0.4);
            let cheek = ss((q[0].abs() - 0.95) / 0.25) * ss((q[1] + 0.9) / 0.3) * ss((0.45 - q[2]) / 0.3);
            let mut st = near
                * (brow * ss(((4.4 * q[0] * (1.0 + 0.3 * (q[1] + 1.0)) + 0.5 * nw).sin().abs() - 0.55) / 0.3)
                    + cheek * ss(((7.0 * (0.75 * q[2] - 0.65 * q[1]) + 0.8 * nw).sin() - 0.25) / 0.45));
            for (c, fw) in hands {
                // bands across the backs of the hands and wrists
                let dv = p - c;
                let along = dv.dot(fw);
                let on = ss((1.6 - (dv - fw * along).len()) / 0.4) * ss((1.4 - (along + 0.4).abs()) / 0.4);
                st += on * ss(((along * 6.5 + 0.8 * nw).sin() - 0.3) / 0.45);
            }
            0.11 * st.min(1.0)
        });
    }
    // the reversed left hand: its palm (pads, creases) shows where the back should be, towards the viewer
    let pn = (v(0.0, -1.0, 0.0) - fwd_l * v(0.0, -1.0, 0.0).dot(fwd_l)).unit();
    for V3([dx, dz, rr]) in [v(0.0, 0.2, 0.42), v(-0.4, -0.25, 0.32), v(0.4, -0.25, 0.32), v(0.0, -0.55, 0.3)] {
        let sd = pn.cross(fwd_l).unit();
        let q = hl + fwd_l * dz * 1.1 + sd * dx + pn * 0.35;
        f.add(Ellipsoid(q, v(rr, rr, rr * 0.55) * 1.1, M3([sd, fwd_l, pn])), 0.12); // pads
    }
    if !cfg.fdm {
        // a crease
        f.sub(
            Cone(
                hl + pn * 0.5 - fwd_l * 0.2 - pn.cross(fwd_l).unit() * 0.45,
                hl + pn * 0.5 + fwd_l * 0.3 + pn.cross(fwd_l).unit() * 0.45,
                0.06,
                0.06,
            ),
            0.03,
        );
    }
    // the jeweled diadem: a raised band on the brow, a peaked central setting with a big stone, side stones
    let band_c = ppp(v(0.0, 0.05, 0.55));
    f.add(Ring(band_c, (rh * v(0.0, -0.35, 1.0)).unit(), 1.12 * sh, cfg.r_feature(0.38)), 0.08);
    let front = ppp(v(0.0, -1.05, 0.95));
    f.add(Ellipsoid(front, v(0.45, 0.22, 0.55) * sh, rh), 0.08); // the peaked setting
    // its peak
    f.add(
        Cone(front + rh * v(0.0, 0.0, 0.3) * sh, front + rh * v(0.0, 0.05, 0.85) * sh, cfg.r_feature(0.3), cfg.r_feature(0.3)),
        0.06,
    );
    f.add(Sphere(front + rh * v(0.0, -0.18, 0.0) * sh, cfg.r_feature(0.42)), 0.03); // the big stone
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.85, -0.72, 0.78)), cfg.r_feature(0.32)), 0.03); // side stones
    }
    // the khanjar: a J-curved blade with a mid-rib, a jeweled hilt with a crossguard and a pommel stone
    let tb = cfg.pick(0.6, 1.0);
    let kk = |aa: f64, b: f64| hr + dax * aa + kside * b;
    let outline =
        vec![[0.9, 0.45], [2.4, 0.5], [3.6, 0.3], [4.5, -0.2], [5.0, -0.9], [4.4, -0.6], [3.4, -0.25], [2.2, -0.4], [0.9, -0.45]];
    let cen = kk(2.6, 0.0);
    for ([a0, b0], [a1, b1]) in outline.iter().copied().zip([&outline[1..], &outline[..1]].concat().iter().copied()) {
        f.add(Slab([cen, kk(a0, b0), kk(a1, b1)], tb), 0.02);
    }
    f.add(Cone(kk(1.0, 0.0), kk(3.8, -0.15), cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.06); // mid-rib
    f.add(Cone(kk(0.7, -0.8), kk(0.7, 0.8), cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05); // crossguard
    for sb in [-0.8, 0.8] {
        f.add(Sphere(kk(0.7, sb), cfg.r_feature(0.36)), 0.04); // its knobs
    }
    f.add(Cone(hr - dax * 0.9, hr + dax * 0.6, 0.38, 0.34), 0.05); // grip
    f.add(Sphere(hr - dax * 1.15, 0.5), 0.05); // pommel stone
    // coat details: high stand collar, buttons, sash and its hanging ends, cuffs
    f.add(Ring(jt.neck + v(0.0, 0.0, 0.3), (jt.rc * v(0.0, 0.0, 1.0)).unit(), 1.25 * s, cfg.r_feature(0.42)), 0.15);
    f.add(Cone(jt.neck - v(0.0, 0.0, 0.1), jt.neck + v(0.0, 0.0, 1.0), 1.35 * s, 1.3 * s), 0.2);
    for j in 0..6 {
        let y = if j == 0 { -2.12 } else { -2.32 }; // the chest falls back at the top button
        f.add(Sphere(pc(v(0.0, y, 2.0 - 0.7 * j as f64)), cfg.r_feature(0.22)), 0.02);
    }
    f.add(Ring(pp(v(0.0, 0.0, 2.5)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 2.75 * s, cfg.r_feature(0.55)), 0.2);
    for dx in [-0.7, 0.5] {
        let q = pp(v(1.6 + dx, -1.9, 2.4));
        f.add(Cone(q, q + v(0.2, -0.4, -4.5), cfg.r_feature(0.5), cfg.r_feature(0.42)), 0.15);
        f.add(Sphere(q + v(0.2, -0.4, -4.7), cfg.r_feature(0.5)), 0.05); // tassel knot
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let cuff = wr - (wr - el) * 0.12;
        f.add(Cone(cuff, cuff - (wr - el) * 0.16, 1.0 * s, 0.95 * s), 0.1);
    }
    // brocade: an embroidered band round the hem, studded bands down the front edges and round the collar
    for zzz in [0.55, 1.45] {
        f.add(Ring(v(0.0, 0.8, zz(zzz)), UP, if zzz < 1.0 { 3.85 } else { 3.6 }, cfg.r_feature(0.33)), 0.15); // hem cords
    }
    for j in 0..22 {
        let a = 2.0 * PI * j as f64 / 22.0;
        if (modulo(a - 1.5 * PI + PI, 2.0 * PI) - PI).abs() < 0.3 {
            continue;
        }
        let o = v(0.0, 0.8, zz(1.0));
        if let Some(tp) = f.surface_point(o, v(a.cos(), a.sin(), 0.0), 7.0) {
            // embroidered lozenges between the cords
            f.add(Ellipsoid(tp, cfg.choose(v(0.35, 0.35, 0.3), v(0.5, 0.5, 0.5)), M3::ID), 0.06);
        }
    }
    for sx in [-1.0, 1.0] {
        // the front edges of the split
        let a = 1.5 * PI + sx * 0.32;
        let mut prev = None;
        for t in linspace(0.0, 1.0, 9) {
            let top = pp(v(2.7 * a.cos(), 2.0 * a.sin(), 1.2));
            let bot = v(3.9 * a.cos(), 0.8 + 3.6 * a.sin(), zz(0.9));
            let q = top + (bot - top) * t + v(a.cos(), a.sin(), 0.0) * 0.55;
            if let Some(prev) = prev {
                f.add(Cone(prev, q, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.08);
            }
            if 0.0 < t && t < 1.0 {
                f.add(Sphere(q + v(a.cos(), a.sin(), 0.0) * 0.2, cfg.r_feature(0.3)), 0.04);
            }
            prev = Some(q);
        }
    }
    for j in 0..14 {
        // studs round the stand collar
        let a = 2.0 * PI * j as f64 / 14.0;
        let o = jt.neck + v(0.0, 0.0, 0.45);
        if let Some(tp) = f.surface_point(o, jt.rc * v(a.cos(), a.sin(), 0.0), 4.0) {
            f.add(Sphere(tp, cfg.r_feature(0.3)), 0.04);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // brazier on a tripod with flames, a tasselled cushion
    let bc = v(-7.2, -4.4, zz(4.6));
    // coals
    let mut gops = vec![
        add(Ellipsoid(bc, v(1.7, 1.7, 0.9), M3::ID), 0.0),
        sub(Ellipsoid(bc + v(0.0, 0.0, 0.7), cfg.choose(v(1.35, 1.35, 0.8), v(1.15, 1.15, 0.72)), M3::ID), 0.1),
        add(Ring(bc + v(0.0, 0.0, 0.55), UP, 1.55, cfg.pick(0.3, 0.5)), 0.1),
        add(Ellipsoid(bc + v(0.0, 0.0, 0.35), v(1.3, 1.3, 0.3), M3::ID), 0.1),
    ];
    for j in 0..3 {
        let a = 2.0 * PI * j as f64 / 3.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        gops.push(add(
            Cone(bc + d * 1.0 + v(0.0, 0.0, -0.5), v(bc[0], bc[1], zz(0.0)) + d * 2.0, cfg.pick(0.32, 0.52), cfg.pick(0.3, 0.52)),
            0.1,
        ));
    }
    let mut fops = Vec::new();
    for j in 0..5 {
        let a = 2.0 * PI * j as f64 / 5.0;
        fiend::lick(
            cfg,
            &mut fops,
            bc + v(0.6 * a.cos(), 0.6 * a.sin(), 0.55),
            v(0.1 * a.cos(), 0.1 * a.sin(), 1.0),
            rng.uniform(1.6, 2.6),
            cfg.r_feature(0.6),
            &mut rng,
            v(0.0, 0.6, 1.0),
            false,
            7,
        );
    }
    gops.extend(fops);
    for (kkk, V3([dz, dx, rr])) in
        [v(2.7, 0.1, 0.8), v(3.35, 0.45, 0.74), v(4.0, 0.95, 0.66), v(4.6, 1.25, 0.58), v(5.15, 1.2, 0.5)].into_iter().enumerate()
    {
        // smoke curling up from the flames
        let q = bc + v(dx, -0.25 * kkk as f64, dz);
        let ns = Noise3::new(0.8, seed + 4);
        gops.push(add(
            Displace(
                Ellipsoid(q, v(rr * 1.3, rr, rr * 0.85), M3::ID),
                move |p: V3| 0.2 * rr * ns.at(p),
                0.2 * rr,
            ),
            0.3,
        ));
    }
    gops.push(add(Cone(bc + v(0.1, 0.0, 2.2), bc + v(0.3, 0.0, 3.1), cfg.r_feature(0.4), cfg.r_feature(0.5)), 0.2));
    let cc = v(6.8, 4.6, zz(0.75));
    // piping round the seam the centre tuft
    gops.push(add(Cuboid(cc, v(2.0, 1.8, 0.55), 0.5, rot(0.0, 0.0, 20.0)), 0.0));
    gops.push(add(Ring(cc, UP, 1.95, cfg.pick(0.18, 0.4)), 0.05));
    gops.push(sub(Sphere(cc + v(0.0, 0.0, 0.75), 0.28), 0.08));
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let corner = cc + rot(0.0, 0.0, 20.0) * v(sx * 2.2, sy * 2.0, 0.0);
            let out = v(corner[0] - cc[0], corner[1] - cc[1], 0.0).unit();
            let knot = corner + out * 0.35;
            // tassel knot its flaring fringe
            gops.push(add(Sphere(knot, cfg.pick(0.42, 0.58)), 0.1));
            gops.push(add(
                Cone(knot + out * 0.15, knot + out * 0.55 + v(0.0, 0.0, -0.55), cfg.pick(0.3, 0.5), cfg.pick(0.55, 0.65)),
                0.08,
            ));
            if !cfg.fdm {
                for j in 0..6 {
                    let a = 2.0 * PI * j as f64 / 6.0;
                    let e = v(a.cos(), a.sin(), 0.0) * 0.45;
                    // fringe strands
                    gops.push(sub(
                        Cone(
                            knot + out * 0.5 + e + v(0.0, 0.0, -0.1),
                            knot + out * 0.62 + e * 1.2 + v(0.0, 0.0, -0.62),
                            0.06,
                            0.06,
                        ),
                        0.02,
                    ));
                }
            }
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
