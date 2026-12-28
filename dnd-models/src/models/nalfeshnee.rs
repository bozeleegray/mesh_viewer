//! Nalfeshnee, Large, 50 mm base: a hulking, obese demon of the Abyss with the head of a great boar,
//! lumbering forward on hooves with its clawed hands raised to cast, a pair of absurdly small feathered
//! wings fluttering on its humped back, a halo of unholy light flickering behind its head.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::fiend::placed;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{boar, bones, claws, griffon, parts, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1844;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.7,
        pelvis: v(0.0, 2.0, zz(16.0)),
        pelvis_rot: v(8.0, 0.0, 6.0),
        chest_rot: v(22.0, 0.0, 4.0),
        head_rot: v(-10.0, 0.0, -8.0),
        span_mul: 1.2,
        leg_mul: 0.8,
        arm_mul: 1.15,
        ankle: Sides(v(-6.0, 4.6, zz(2.8)), v(5.6, -1.8, zz(2.8))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        hand: Sides(v(-12.0, -6.0, zz(32.0)), v(12.0, -8.0, zz(30.0))),
        elbow_pole: Sides(v(-0.8, 0.5, -0.6), v(0.8, 0.5, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, 1.6, 1.25);
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pcc = |q: V3| jt.chest + jt.rc * (q * s);
    ops.push(add(Ellipsoid(pp(v(0.0, -1.6, 1.8)), v(4.4, 3.8, 3.6) * s, jt.rp), 1.2)); // enormous belly
    ops.push(add(Ellipsoid(pcc(v(0.0, 1.4, 1.4)), v(4.0, 2.4, 2.6) * s, jt.rc), 1.2)); // ape-like hunch
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.2, false));
        ops.extend(pose::leg(&jt, sx, 1.3));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let fc = v(an[0], an[1], zz(1.0)) + tf * 1.2;
        ops.push(add(Cone(an, fc, 1.4, 1.3), 0.5));
        for a in [-1.0, 1.0] {
            // cloven hooves
            let d = (tf + sd * a * 0.25).unit();
            ops.push(add(
                Ellipsoid(fc + d * 1.0 + sd * a * 0.6, v(0.9, 1.3, 0.9), M3([d.cross(v(0.0, 0.0, 1.0)), d, v(0.0, 0.0, 1.0)])),
                0.3,
            ));
        }
    }
    // the boar head, scaled up
    let rh = jt.rh;
    let hs = 1.65;
    let hc = jt.head + rh * v(0.0, -1.0, -0.6);
    let (hb, hd, info) = boar::head_ops(cfg, hc, rh, hs, 1.0);
    ops.extend(hb);
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jt.wrist[sx];
        claws::hand(cfg, &mut hops, wr, (jt.hand[sx] - jt.elbow[sx]).unit(), v(0.0, -0.4, 0.8), s * 1.15, 26.0, 30.0, 0.95, 18.0);
    }
    let mut wings = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = pcc(v(sx * 2.0, 2.3, 3.0));
        wings.extend(placed(griffon::feather_wing_ops(cfg, sx, V3::default()), 1.05, M3::ID, root, cfg.pick(0.2, 0.36)));
        // a fleshy root on the shoulder blade
        wings.push(add(Ellipsoid(root + v(-sx * 0.6, -0.4, -0.3), v(1.6, 1.3, 1.4), M3::ID), 0.9));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(52.0)), h);
    ops.extend(wings);
    f.apply_ops(&ops);
    // coarse bristly hide
    let n1 = Noise3::new(0.7, seed);
    let n2 = Noise3::new(0.3, seed + 1);
    f.ripple(0.6, |p| 0.1 * n1.at(p) + 0.05 * n2.at(p).abs());
    f.apply_each(&hd);
    f.apply_each(&hops);
    f.apply_each(&boar::ear_ops(cfg, hc, rh, hs));
    boar::eye_details(&mut f, &info);
    let ph = |q: V3| hc + rh * q * hs;
    for sx in [-1.0, 1.0] {
        // great curling boar tusks: out of the lip, out and up, curling back over the snout
        let (p0, p1, p2) = (ph(v(sx * 0.85, -4.6, -1.15)), ph(v(sx * 2.5, -5.5, -0.4)), ph(v(sx * 2.7, -4.7, 1.4)));
        let (p3, p4) = (ph(v(sx * 2.5, -3.6, 2.5)), ph(v(sx * 1.8, -3.3, 2.0)));
        f.apply_ops(&bones::bezier_tube(p0, p1, p2, 0.95, 0.62, 12, 0.15));
        f.apply_ops(&bones::bezier_tube(p2, p3, p4, 0.62, cfg.tip(0.2), 8, 0.06));
        for t in [0.1_f64, 0.22, 0.34] {
            // growth rings at the root
            let c = p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
            let dv = ((p1 - p0) * (2.0 * (1.0 - t)) + (p2 - p1) * (2.0 * t)).unit();
            f.add(Ring(c, dv.unit(), 0.95 - 0.3 * t, cfg.r_feature(0.16)), 0.03);
        }
        f.add(Ellipsoid(ph(v(sx * 0.95, -4.3, -0.95)), v(0.45, 1.0, 0.45) * 1.65, rh), 0.3); // lip curled up off the tusk
        f.sub(Ellipsoid(ph(v(sx * 0.3, -6.0, -0.72)), v(0.22, 0.45, 0.34) * 1.65, rh), 0.05); // deeper, flared nostrils
    }
    for j in 0..4 {
        // the snarl: skin wrinkled up across the snout
        let y = -3.4 - 0.55 * j as f64;
        f.add(
            Cone(
                ph(v(-0.85, y, 0.25 - 0.08 * j as f64)),
                ph(v(0.85, y - 0.1, 0.25 - 0.08 * j as f64)),
                cfg.r_feature(0.32),
                cfg.r_feature(0.32),
            ),
            0.15,
        );
    }
    for j in 0..14 {
        // a bristly mane from the poll down the nape to the shoulders
        let t = j as f64 / 13.0;
        let q0 = if t < 0.6 {
            ph(v(0.0, 0.4 + 2.4 * t, 1.7 - 1.6 * t))
        } else {
            pcc(v(0.0, 1.8 + 1.0 * (t - 0.6), 3.6 - 3.0 * (t - 0.6)))
        };
        for kkk in [-1.0_f64, 0.0, 1.0] {
            let d = (rh * v(0.45 * kkk, 0.6, 1.0)).unit();
            f.add(
                Cone(
                    q0 + rh * v(0.6 * kkk, 0.0, 0.0),
                    q0 + rh * v(0.6 * kkk, 0.0, 0.0) + d * (2.2 - 0.6 * kkk.abs()) + rh * v(0.25 * kkk, 0.2, 0.0),
                    cfg.r_feature(0.48),
                    cfg.tip(0.2),
                ),
                0.12,
            );
        }
    }
    // fat folds across the belly, and bristles over belly and chest
    let fwdp = (jt.rp * v(0.0, -1.0, 0.0)).unit();
    let sdp = jt.rp.0[0];
    for zf in [0.2, 2.6] {
        let o = pp(v(0.0, -1.0, zf));
        let mut crease = Vec::new();
        for a in linspace(-70.0, 70.0, 15) {
            let ar = a.to_radians();
            if let Some(q) = f.surface_point(o, (fwdp * ar.cos() + sdp * ar.sin() - jt.rp.0[2] * 0.15).unit(), 14.0) {
                crease.push(q);
            }
        }
        for (q0, q1) in crease.windows(2).map(|w| (w[0], w[1])) {
            // the soft roll above
            f.add(Cone(q0 + jt.rp.0[2] * 0.9 - fwdp * 0.3, q1 + jt.rp.0[2] * 0.9 - fwdp * 0.3, 0.95, 0.95), 0.9);
            f.sub(Cone(q0, q1, 0.32, 0.32), 0.35); // the crease under it
        }
    }
    for _ in 0..46 {
        let a = rng.uniform(-75.0, 75.0).to_radians();
        let o = pp(v(0.0, -1.0, rng.uniform(-1.5, 5.5)));
        if let Some(q) = f.surface_point(o, (fwdp * a.cos() + sdp * a.sin()).unit(), 14.0) {
            let d = (q - o + jt.rp.0[2] * rng.uniform(-0.5, 0.2)).unit();
            f.add(Cone(q - d * 0.2, q + d * rng.uniform(0.7, 1.1) + v(0.0, 0.0, -0.3), cfg.r_feature(0.42), cfg.tip(0.2)), 0.08);
        }
    }
    // bristle ridge down the spine
    let rcc = jt.rc;
    for j in 0..10 {
        let q = jt.chest + rcc * (v(0.0, 0.9, 3.4 - 0.85 * j as f64) * s);
        if let Some(tp) = f.surface_point(q, (rcc * v(0.0, 1.0, 0.3)).unit(), 10.0) {
            for kkk in 0..3 {
                let d = (rcc * v(0.4 * (kkk as f64 - 1.0), 1.0, 1.0)).unit();
                f.add(Cone(tp - d * 0.2, tp + d * 1.2, cfg.r_feature(0.42), cfg.r_feature(0.27)), 0.08);
            }
        }
    }
    // the jagged halo of unholy light behind the head, on a stalk from the hunch
    let hcen = hc + rh * v(0.0, 3.2, 3.4);
    let hn = (rh * v(0.0, 1.0, 0.25)).unit();
    let hu = hn.cross(v(1.0, 0.0, 0.0)).unit();
    let hv = hn.cross(hu);
    let mut ring = Vec::new();
    for j in 0..28 {
        // a jagged, crackling ring of unholy light, sawtoothed in and out
        let a = 2.0 * PI * j as f64 / 28.0;
        let rr = 4.0 + (if j % 2 == 1 { 0.45 } else { -0.35 }) + rng.uniform(-0.2, 0.2);
        ring.push(hcen + (hu * a.cos() + hv * a.sin()) * rr + hn * rng.uniform(-0.25, 0.25));
    }
    for (q0, q1) in ring.iter().copied().zip([&ring[1..], &ring[..1]].concat().iter().copied()) {
        f.add(Cone(q0, q1, cfg.r_feature(0.45), cfg.r_feature(0.45)), 0.08);
    }
    for j in 0..13 {
        // flame-like rays of uneven length, some forked
        let a = 2.0 * PI * (j as f64 + 0.3) / 13.0;
        if a.sin() < -0.75 {
            continue; // none below, where the ring rests on the hunch
        }
        let d = hu * a.cos() + hv * a.sin();
        let ln = rng.uniform(1.2, 2.6);
        let q0 = hcen + d * 4.2;
        let q1 = q0 + d * ln + hn * rng.uniform(-0.3, 0.3) + (hu * -a.sin() + hv * a.cos()) * rng.uniform(-0.5, 0.5);
        f.add(Cone(q0, q1, cfg.r_feature(0.5), cfg.tip(0.22)), 0.08);
        if j % 3 == 0 {
            f.add(
                Cone(q0 + (q1 - q0) * 0.45, q1 + (hu * -a.sin() + hv * a.cos()) * 0.9, cfg.r_feature(0.42), cfg.tip(0.2)),
                0.05,
            );
        }
    }
    let bot = hcen - hv * 3.65;
    if let Some(tgt) = f.surface_point(bot + hn * 0.0, (pcc(v(0.0, 2.0, 2.4)) - bot).unit(), 12.0) {
        if (tgt - bot).len() > 0.4 {
            // a short, thin root where the light meets the hunch
            f.add(Cone(bot, tgt, cfg.r_feature(0.42), cfg.r_feature(0.5)), 0.3);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // Abyssal rock, a broken iron cage, bones
    let mut gops = Vec::new();
    let cc = v(-14.0, -9.0, zz(0.0));
    let cr = 3.6;
    gops.push(add(Ring(cc + v(0.0, 0.0, 0.35), UP, cr, 0.5), 0.05));
    for j in 0..14 {
        let a = 2.0 * PI * j as f64 / 14.0;
        let b0 = cc + v(cr * a.cos(), cr * a.sin(), 0.3);
        let broken = [2, 3, 7, 11].contains(&j);
        let hgt = if broken { rng.uniform(1.8, 3.4) } else { 8.0 };
        let lean = v(a.cos(), a.sin(), 0.0) * (if broken { rng.uniform(0.3, 0.9) } else { -0.9 });
        let top = b0 + v(0.0, 0.0, hgt) + lean;
        gops.push(add(Cone(b0, top, cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56)), 0.05));
        if !broken {
            // bars curving in to the crown
            gops.push(add(Cone(top, cc + v(0.0, 0.0, 10.4), cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56)), 0.05));
        }
    }
    for [zc, rc] in [[4.0, cr - 0.35], [7.0, cr - 0.75]] {
        // crossbands, broken where the bars are
        for j in 0..14 {
            if [2, 3, 7, 11].contains(&j) || [2, 3, 7, 11].contains(&((j + 1) % 14)) {
                continue;
            }
            let (a0, a1) = (2.0 * PI * j as f64 / 14.0, 2.0 * PI * (j as f64 + 1.0) / 14.0);
            gops.push(add(
                Cone(
                    cc + v(rc * a0.cos(), rc * a0.sin(), zc),
                    cc + v(rc * a1.cos(), rc * a1.sin(), zc),
                    cfg.pick(0.36, 0.52),
                    cfg.pick(0.36, 0.52),
                ),
                0.04,
            ));
        }
    }
    gops.push(add(Sphere(cc + v(0.0, 0.0, 10.4), 0.9), 0.2)); // crown boss
    // the chained prisoner's bones slumped in the cage: skull, spine, ribs, a shackled arm
    let pc = cc + v(0.6, 0.8, 0.0);
    gops.extend(parts::small_skull(cfg, pc + v(-0.6, -0.4, 3.9), 30.0, 35.0, 0.0, 0.75, false, None));
    let (sp0, sp1) = (pc + v(0.2, 0.6, 0.8), pc + v(-0.4, 0.0, 3.0));
    gops.push(add(Cone(sp0, sp1, cfg.pick(0.45, 0.56), cfg.pick(0.45, 0.56)), 0.1));
    for j in 0..4 {
        let q = sp0 + (sp1 - sp0) * (0.35 + 0.17 * j as f64);
        for sx in [-1.0, 1.0] {
            gops.extend(bones::bezier_tube(
                q,
                q + v(sx * 1.3, -0.5, -0.1),
                q + v(sx * 1.2, -1.3, -0.4),
                cfg.pick(0.34, 0.52),
                cfg.pick(0.32, 0.5),
                5,
                0.05,
            ));
        }
    }
    gops.push(add(Ellipsoid(pc + v(0.2, 0.6, 0.6), v(1.3, 0.8, 0.6), M3::ID), 0.2)); // pelvis
    gops.extend(bones::bone(cfg, pc + v(0.6, 0.0, 0.5), pc + v(2.2, -2.4, 0.4), 0.45, 0.75));
    gops.extend(bones::bone(cfg, pc + v(-0.4, 0.2, 0.5), pc + v(-0.4, -2.8, 0.4), 0.45, 0.75));
    let arm_t = pc + v(-1.0, 0.9, 6.0); // the arm hanging from a shackle on the bars
    gops.extend(bones::bone(cfg, sp1 + v(-0.6, 0.0, 0.2), arm_t + v(0.0, 0.0, -0.6), 0.38, 0.6));
    gops.push(add(Ring(arm_t, v(0.0, 1.0, 0.3).unit(), 0.6, cfg.pick(0.32, 0.5)), 0.05));
    for j in 0..3 {
        // a few chain links up to the bar
        gops.push(add(
            Ring(
                arm_t + v(-0.3 * (j as f64 + 1.0), 0.35 * (j as f64 + 1.0), 0.55 * (j as f64 + 1.0)),
                (if j % 2 == 1 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) }).unit(),
                0.45,
                cfg.pick(0.3, 0.5),
            ),
            0.03,
        ));
    }
    // a fragment of the judgment seat: a broken stone throne on a stepped dais
    let tc = v(13.0, 9.5, zz(0.0));
    let t_r = rot(0.0, 0.0, -145.0);
    let tl = |q: V3| tc + t_r * q;
    // dais steps and seat
    gops.push(add(Cuboid(tl(v(0.0, 0.0, 0.5)), v(4.2, 3.4, 0.5), 0.1, t_r), 0.05));
    gops.push(add(Cuboid(tl(v(0.0, 0.5, 1.3)), v(3.4, 2.7, 0.4), 0.1, t_r), 0.05));
    gops.push(add(Cuboid(tl(v(0.0, 0.8, 2.6)), v(2.6, 1.7, 0.95), 0.15, t_r), 0.05));
    let back = Cuboid(tl(v(0.0, 2.3, 6.0)), v(2.6, 0.5, 4.2), 0.15, t_r);
    gops.push(add(back, 0.05));
    // broken off on a slant
    gops.push(sub(Cuboid(tl(v(2.4, 2.3, 9.6)), v(3.0, 1.0, 2.0), 0.0, t_r * rot(0.0, 28.0, 0.0)), 0.05));
    for sx in [-1.0, 1.0] {
        gops.push(add(Cuboid(tl(v(sx * 2.4, 0.9, 3.9)), v(0.4, 1.6, 0.4), 0.12, t_r), 0.05)); // armrests
    }
    gops.push(sub(Cuboid(tl(v(-0.4, 1.78, 5.2)), v(0.9, 0.12, 1.4), 0.1, t_r), 0.03)); // a carved panel on the back
    gops.push(add(Ellipsoid(tl(v(0.0, 1.85, 6.9)), v(0.7, 0.25, 0.7), t_r), 0.05)); // a sigil boss
    for kkk in 0..3 {
        // fallen chunks
        gops.push(add(
            Cuboid(
                tl(v(3.4 + 0.9 * kkk as f64, 4.0 - kkk as f64 * 1.3, 0.5)),
                v(0.7, 0.55, 0.5),
                0.12,
                rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 90.0)),
            ),
            0.05,
        ));
    }
    gops.extend(bones::bone(cfg, v(10.0, -13.0, zz(0.6)), v(14.6, -9.0, zz(0.6)), 0.7, 1.2));
    gops.push(add(Ellipsoid(v(-15.0, 8.0, zz(0.6)), v(2.9, 2.4, 1.9), M3::ID), 0.3));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
