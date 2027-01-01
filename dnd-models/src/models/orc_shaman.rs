//! Orc Shaman, Medium, 25 mm base: a scarred, heavy-set orc spirit-caller standing among standing stones, a totem
//! staff topped with a tusked boar skull and hanging fetishes planted beside it, the other hand raised with a lick of
//! spirit-fire, a headdress of horns and bone over its brow and a wolf-pelt mantle on its shoulders.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::even;
use crate::kits::{claws, pose, orc, parts};
use crate::mesh::largest;
use crate::noise::{crust, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4040;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.089);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.8, zz(13.8)),
        pelvis_rot: v(4.0, 0.0, 8.0),
        chest_rot: v(6.0, 0.0, 10.0),
        head_rot: v(-8.0, 0.0, -12.0),
        span_mul: 1.2,
        head_scale: 1.0,
        arm_mul: 1.0,
        ankle: Sides(v(-2.6, 1.6, zz(1.4)), v(2.6, -1.4, zz(1.4))),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.8, -1.0, zz(15.6)), v(6.0, -5.0, zz(21.4))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.6), v(1.0, 0.0, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let mut ops = pose::torso(&jt, 0.8, 1.25);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.2, true));
        ops.extend(pose::leg(&jt, sx, 1.2));
        let (bb, bd) = pose::boot_ops(&jt, sx, false, 0.5, hh);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hc, rh) = (jt.head, jt.rh);
    let (hb, hd, ears, _rings, _hair) = orc::head_ops(cfg, hc, rh);
    ops.extend(hb);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(32.0)), h);
    f.apply_ops(&ops);
    for part in [det, hd, ears] {
        f.apply_each(&part);
    }
    let pp = |q: V3| hc + rh * q;
    let up_h = rh * UP;
    // headdress: bone-bead band, two curved horns, a fan of bone spikes
    f.add(Ring(pp(UP), up_h.unit(), 2.1, cfg.r_feature(0.38)), 0.06);
    for j in 0..12 {
        let a = 2.0 * PI * (j as f64) / 12.0;
        f.add(Sphere(pp(v(a.cos() * 2.12, a.sin() * 2.12, 1.0)), cfg.r_feature(0.36)), 0.03);
    }
    for sx in [-1.0, 1.0] {
        // horns
        f.add(
            Tube::new(
                &[pp(v(sx * 1.4, -0.6, 1.4)), pp(v(sx * 2.6, -0.4, 2.6)), pp(v(sx * 3.0, -1.2, 3.8)), pp(v(sx * 2.6, -2.0, 4.4))],
                &[0.55, cfg.pick(0.45, 0.5), cfg.pick(0.35, 0.5), cfg.r_feature(0.24)],
                false,
            ),
            0.1,
        );
    }
    for j in 0..5 {
        let a = ((-50 + 25 * j) as f64).to_radians();
        let root = pp(v(a.sin() * 1.6, 0.6, 1.8));
        f.add(Cone(root, root + rh * v(a.sin() * 0.8, 0.8, 2.0), 0.32, cfg.r_feature(0.22)), 0.05);
        // bone spikes
    }
    // wolf-pelt mantle with the wolf's head on the left shoulder
    let chest = jt.chest;
    let (upc, fwd_c, sdc) = (rc * UP, rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    let fur = crust(seed, 0.16, 0.0, 0.6);
    for j in 0..11 {
        let a = PI * (-0.1 + 1.2 * (j as f64) / 10.0);
        let d = sdc * a.cos() - fwd_c * a.sin();
        let top = jt.neck - upc * 0.6 + d * 2.0;
        let bot = chest - upc * (1.0 + rng.uniform(0.0, 1.0)) + d * 3.6;
        f.add(Displace(Cone(top, bot, 1.0, 0.8), fur.clone(), 0.18), 0.5);
    }
    let wh = jt.sh[1.0] + upc * 1.0 - fwd_c * 0.2;
    f.add(Displace(Ellipsoid(wh, v(1.2, 1.4, 1.0), M3::ID), fur.clone(), 0.15), 0.3); // wolf head
    f.add(Cone(wh - fwd_c * 0.8, wh - fwd_c * 2.4 - upc * 0.2, 0.6, 0.35), 0.2); // muzzle
    for sg in [-1.0, 1.0] {
        // ears
        f.add(Cone(wh + sdc * sg * 0.6 + upc * 0.5, wh + sdc * sg * 0.8 + upc * 1.4, 0.4, cfg.r_feature(0.22)), 0.05);
    }
    // necklace of tusks and bones
    for j in 0..9 {
        let a = PI * (0.15 + 0.7 * (j as f64) / 8.0);
        let q = jt.neck - upc * 1.2 + (sdc * a.cos() + fwd_c * a.sin()) * 2.1;
        f.add(Sphere(q, cfg.r_feature(0.3)), 0.03);
        if j % 2 == 0 {
            f.add(Cone(q, q - upc * 0.9 + fwd_c * 0.2, cfg.r_feature(0.32), cfg.r_feature(0.22)), 0.03);
            // tusks
        }
    }
    // hide kilt, belt and pouches
    let pel = jt.pelvis;
    let upp = rp * UP;
    for j in 0..12 {
        if (8..11).contains(&j) {
            continue;
        }
        let a = 2.0 * PI * (j as f64) / 12.0;
        let d = rp * v(a.cos(), a.sin(), 0.0);
        f.add(Cone(pel + upp * 0.8 + d * 2.6, pel - upp * 2.6 + d * 3.2, 0.7, 0.6), 0.45);
    }
    // front hide flap
    f.add(Cuboid(pel + rp * v(0.0, -2.75, -1.0), v(2.3, 0.45, 2.0), 0.3, rp), 0.3);
    // hide strap over the chest, right shoulder to left hip, with a bone toggle
    let (a0, a1) = (jt.sh[-1.0] - fwd_c * 0.9 + upc * 0.3, pel + rp * v(2.4, -2.4, 0.9));
    let mid = (a0 + a1) / 2.0 + fwd_c * 1.6;
    f.add(Tube::new(&[a0, mid, a1], &[0.55, 0.55, 0.55], false), 0.2);
    f.add(Ellipsoid(mid + fwd_c * 0.5, v(0.5, 0.35, 0.5), M3::ID), 0.05);
    f.add(Ring(pel + upp * 0.9, upp.unit(), 2.85, cfg.r_feature(0.42)), 0.12);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pel + rp * v(sx * 2.6, -1.2, -0.4), v(0.7, 0.55, 0.85), M3::ID), 0.15);
        // pouches
    }
    // totem staff in the right fist
    let hr = jt.hand[-1.0];
    let (fb, fd) = pose::fist(cfg, hr, UP, v(-1.0, 0.0, 0.0), s);
    for part in [fb, fd] {
        f.apply_each(&part);
    }
    let (s0, s1) = (v(hr[0] - 0.3, hr[1] + 0.2, hh + 0.3), hr + v(0.2, 0.1, 7.0));
    f.add(even(&[s0, (s0 + hr) / 2.0 + v(0.4, 0.0, 0.0), hr, s1], cfg.r_haft(0.45)), 0.05);
    for z in [0.2, 0.5, 0.8] {
        f.add(Ring(hr + (s1 - hr) * z, (s1 - hr).unit(), cfg.r_haft(0.45) + 0.1, cfg.r_feature(0.22)), 0.02);
        // cord
    }
    let sk = s1 + v(0.0, -0.3, 0.9);
    f.apply_each(&parts::small_skull(cfg, sk, 0.0, -6.0, 0.0, 0.6, false, None));
    for sx in [-1.0, 1.0] {
        // boar tusks
        f.add(
            Tube::new(
                &[sk + v(sx * 0.6, -1.0, -0.9), sk + v(sx * 1.1, -1.5, -0.2), sk + v(sx * 1.0, -1.4, 0.6)],
                &[cfg.pick(0.32, 0.5), cfg.pick(0.28, 0.48), cfg.r_feature(0.22)],
                false,
            ),
            0.03,
        );
        // hanging feathers and bone charms
        for j in 0..2 {
            let a0 = sk + v(sx * (0.9 + 0.4 * (j as f64)), 0.4, -1.0);
            f.add(Cone(a0, a0 - v(0.0, 0.0, 1.6), cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.02);
            f.add(Ellipsoid(a0 - v(0.0, 0.0, 2.2), v(0.25, 0.25, 0.6), M3::ID), 0.02);
        }
    }
    // raised left hand with spirit-fire
    let mut ho = Vec::new();
    claws::hand(cfg, &mut ho, jt.wrist[1.0], (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.3, 1.0), 1.15, 26.0, 26.0, 0.6, 18.0);
    f.apply_each(&ho);
    f.apply_ops(&claws::flame_ops(cfg, jt.hand[1.0] + v(0.0, -0.3, 1.2), 1.1, &Arc::new(Noise3::new(0.4, seed + 4))));
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // standing stones with spirals, pebble ring, brazier
    let stone = crust(seed + 2, 0.15, 0.06, 1.2);
    let mut gops = Vec::new();
    for ((x, y), hgt, yaw) in [((-7.6, 4.6), 5.6, 20.0), ((7.4, 5.2), 4.4, -30.0)] {
        let b = v(x, y, hh);
        let m = rot(0.0, 0.0, yaw);
        gops.push(add(Displace(Cuboid(b + v(0.0, 0.0, hgt / 2.0), v(1.2, 0.8, hgt / 2.0), 0.5, m), stone.clone(), 0.2), 0.1));
        for t in linspace(0.0, 3.0 * PI, 14) {
            let r = 0.15 + 0.12 * t;
            let q = b + m * v(r * t.cos(), -0.85, hgt * 0.6 + r * t.sin());
            gops.push(add(Sphere(q, cfg.r_feature(0.24)), 0.02)); // carved spiral
        }
    }
    for j in 0..10 {
        let a = 2.0 * PI * (j as f64) / 10.0;
        gops.push(add(Ellipsoid(v(a.cos() * 9.6, a.sin() * 9.6, hh + 0.15), v(0.6, 0.5, 0.35), M3::ID), 0.1));
    }
    let bz = v(5.6, -6.4, hh);
    for j in 0..3 {
        let a = 2.0 * PI * (j as f64) / 3.0;
        gops.push(add(Cone(bz + v(a.cos() * 0.9, a.sin() * 0.9, 0.0), bz + v(a.cos() * 0.6, a.sin() * 0.6, 1.6), 0.25, 0.22), 0.04));
    }
    gops.push(add(Ellipsoid(bz + v(0.0, 0.0, 1.9), v(1.6, 1.6, 0.6), M3::ID), 0.08)); // bowl
    gops.extend(claws::flame_ops(cfg, bz + v(0.0, 0.0, 2.6), 1.0, &Arc::new(Noise3::new(0.4, seed + 5)))); // fire
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
