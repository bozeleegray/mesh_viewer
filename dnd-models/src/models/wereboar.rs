//! Wereboar (hybrid form), Medium, 25 mm base: a burly, hunched man-beast with the head of a great tusked boar,
//! charging forward out of a mud wallow with a heavy maul swung up over its right shoulder and its left fist driving
//! forward, a bristling mane down its spine, its torn clothes hanging off it.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::fur::LockFur;
use crate::kits::human::Pose;
use crate::kits::{boar, fur, human};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1078;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.09, 0.097));
    let z0 = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.4, z0(11.6)),
        pelvis_rot: v(14.0, 0.0, 8.0),
        chest_rot: v(24.0, 0.0, 10.0),
        head_rot: v(-18.0, 0.0, -8.0),
        span_mul: 1.08,
        head_scale: 1.0,
        leg_mul: 0.88,
        ankle: Pair([v(-2.6, -3.4, z0(1.8)), v(2.6, 4.6, z0(1.8))]),
        toe: Pair([v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        hand: Pair([v(-3.6, -0.6, z0(20.2)), v(2.6, -8.4, z0(14.0))]),
        elbow_pole: Pair([v(-1.0, -0.4, -0.6), v(0.6, 0.4, -0.8)]),
        ..Pose::default()
    };
    let jt = human::solve_pose(&pose);
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = human::torso_ops(&jt, 1.0, 1.3);
    ops.extend([
        add(Ellipsoid(pc(v(0.0, 1.2, 2.2)), v(3.0, 2.2, 2.2) * s, rc), 0.9),   // neck hump
        add(Ellipsoid(pc(v(0.0, -1.3, -2.2)), v(2.9, 2.6, 2.4) * s, rc), 0.9), // a heavy pig's gut
        add(Ellipsoid(pc(v(0.0, -1.6, -3.6)), v(2.4, 2.0, 1.0) * s, rc), 0.7), // its sag over the belt
    ]);
    // muscle: pectorals, deltoids, biceps, thighs
    for sx in [-1.0, 1.0] {
        ops.extend([
            add(Ellipsoid(pc(v(sx * 1.2, -1.9, 1.0)), v(1.4, 0.7, 1.0) * s, rc), 0.5),
            add(Ellipsoid(jt.sh[sx] + v(sx * 0.3, 0.0, 0.3), v(1.1, 1.1, 1.2) * s, M3::ID), 0.5),
        ]);
    }
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.25, false));
        ops.extend(human::leg_ops(&jt, sx, 1.25));
        let (sh_, el_) = (jt.sh[sx], jt.elbow[sx]);
        ops.push(add(Ellipsoid(sh_ + (el_ - sh_) * 0.5, v(0.9, 0.9, 1.4) * s, fz(el_ - sh_)), 0.4)); // biceps
        let (hp_, kn_) = (jt.hip[sx], jt.knee[sx]);
        // thigh
        ops.push(add(Ellipsoid(hp_ + (kn_ - hp_) * 0.45 + v(0.0, -0.4, 0.0), v(1.2, 1.2, 1.9) * s, fz(kn_ - hp_)), 0.5));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(UP);
        let fc = v(an[0], an[1], z0(0.7)) + tf * 0.6;
        ops.push(add(Cone(an, fc, 1.0, 0.9), 0.3));
        // cloven hooves
        for a in [-1.0, 1.0] {
            ops.push(add(Ellipsoid(fc + tf * 0.6 + sd * a * 0.45 + v(0.0, 0.0, -0.1), v(0.5, 0.85, 0.6), M3([sd, tf, UP])), 0.1));
        }
        let (fb, fd) = human::fist_ops(
            cfg,
            jt.hand[sx],
            if sx == 1.0 { v(sx * 0.3, -0.2, 1.0).unit() } else { v(0.3, 0.7, 0.7).unit() },
            v(sx * 1.0, 0.2, 0.2).unit(),
            1.15,
        );
        ops.extend(fb);
        det.extend(fd);
    }
    // boar head, lowered for the charge
    let hr = jt.rh * rot(-30.0, 0.0, 0.0);
    let hc = jt.head + jt.rh * v(0.0, 0.3, -0.5);
    let (hb, hd, head) = boar::head_ops(cfg, hc, hr, 1.08, 1.3); // a bigger head to suit the bulk
    ops.extend(hb);
    det.extend(hd);
    ops.push(add(Ellipsoid(pc(v(0.0, 1.3, 3.4)), v(2.6, 2.0, 1.7) * s, rc), 1.0)); // the hump running up into the head
    ops.push(add(Cone(pc(v(0.0, 0.8, 3.0)), hc + hr * v(0.0, 0.8, -0.2), 2.0, 1.6), 0.9));
    // maul over the right shoulder
    let gh = jt.hand[-1.0];
    let max_ = v(0.3, 0.7, 0.7).unit();
    let butt = gh - max_ * 2.2;
    let top = gh + max_ * 7.0;
    let rhh = cfg.r_haft(0.42);
    ops.push(add(Cone(butt, top, rhh, rhh), 0.0));
    let side = max_.cross(v(1.0, 0.0, 0.0)).unit();
    let mh = top + max_ * 0.8;
    let rm = M3([side.cross(max_).unit(), side, max_]);
    ops.push(add(Cuboid(mh, v(1.3, 2.2, 1.3), 0.35, rm), 0.15));
    for sg in [-1.0, 1.0] {
        ops.push(add(Cuboid(mh + side * sg * 1.5, v(1.42, 0.32, 1.42), 0.12, rm), 0.05)); // iron bands
        ops.push(add(Cuboid(mh + side * sg * 2.1, v(1.38, 0.28, 1.38), 0.2, rm), 0.05)); // iron-shod striking faces
        for cx in [-1.0, 1.0] {
            for cz in [-1.0, 1.0] {
                // rivets
                ops.push(add(Sphere(mh + side * sg * 1.5 + rm * v(cx * 1.42, 0.0, cz * 0.7), cfg.r_feature(0.3)), 0.03));
            }
        }
    }
    // centre band round the eye
    ops.push(add(Cuboid(mh + max_ * 0.0, v(1.42, 0.3, 1.42), 0.12, rm), 0.05));
    // a leather wrap spiralling round the grip
    for t in linspace(0.0, 1.0, 26) {
        let a = t * 2.0 * PI * 5.0;
        let q = gh - max_ * 1.4 + max_ * 3.0 * t + (side * a.cos() + max_.cross(side) * a.sin()) * rhh;
        ops.push(add(Sphere(q, cfg.r_feature(0.3)), 0.03));
    }
    ops.push(add(Ellipsoid(butt - max_ * 0.15, v(0.6, 0.6, 0.4), fz(max_)), 0.1)); // iron butt cap
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, z0(30.0)), h);
    f.apply_ops(&ops);
    // a coarse bristle coat (the Boar's fur kit): short on the face, coarse strands down the back,
    // locks lying down the chest, arms and legs, close on the shins
    let mut regions =
        vec![
            LockFur::new(&[(head.muzzle.0, head.muzzle.1, 1.3)], hr * v(0.0, 1.0, 0.25), 0.22, 0.4, 0.05, seed),
            LockFur::new(&[(head.brow, head.skull, 2.0)], hr * v(0.0, 1.0, 0.3), 0.3, 0.6, 0.09, seed + 1),
            LockFur::new(&[(pc(v(0.0, 1.5, 2.5)), jt.pelvis + rp * v(0.0, 1.4, 0.0), 3.0)], rc * v(0.0, 0.5, -1.0), 0.4, 1.3, 0.17, seed + 3)
                .strands(cfg, seed + 3, 0.8, 0.26),
            LockFur::new(&[(pc(v(0.0, -1.5, 1.5)), pc(v(0.0, -1.6, -2.4)), 2.6)], v(0.0, 0.2, -1.0), 0.38, 1.1, 0.13, seed + 4),
        ];
    for sx in [-1.0, 1.0] {
        regions.extend([
            LockFur::new(
                &[(jt.sh[sx], jt.wrist[sx], 1.6)],
                (jt.wrist[sx] - jt.sh[sx]).unit(),
                0.32,
                0.9,
                0.11,
                (seed + 5).wrapping_add_signed(sx as i64),
            ),
            LockFur::new(&[(jt.hip[sx], jt.knee[sx], 2.0)], v(0.0, 0.1, -1.0), 0.36, 1.0, 0.12, (seed + 8).wrapping_add_signed(sx as i64)),
            LockFur::new(&[(jt.knee[sx], jt.ankle[sx], 1.4)], v(0.0, 0.05, -1.0), 0.26, 0.5, 0.06, (seed + 11).wrapping_add_signed(sx as i64)),
        ]);
    }
    let body_fur = LockFur::new(&[], v(0.0, 0.6, -0.8), 0.4, 1.3, 0.14, seed + 14).strands(cfg, seed + 14, 0.8, 0.26);
    let mut quiet = vec![(head.muzzle.1, head.muzzle.1 + hr * v(0.0, 0.6, 0.0), 1.0), (head.jaw.0, head.jaw.1, 0.6)];
    quiet.extend([-1.0, 1.0].into_iter().map(|sx| (jt.hand[sx], jt.hand[sx] + v(0.0, 0.0, 0.01), 1.4)).collect::<Vec<_>>());
    quiet.extend([-1.0, 1.0].into_iter().map(|sx| (jt.ankle[sx], jt.ankle[sx] - v(0.0, 0.0, 1.5), 1.2)).collect::<Vec<_>>());
    quiet.extend([(butt, top + max_ * 2.5, 1.8)]); // the maul
    fur::fur_pass(&mut f, &regions, &body_fur, &quiet, 0.7);
    f.apply_each(&det);
    f.apply_each(&boar::ear_ops(cfg, hc, hr, 1.08));
    boar::eye_details(&mut f, &head);
    // bristle mane from the crown down the spine
    let br = cfg.pick(0.36, 0.5);
    let neck = [0.35, 0.7].into_iter().map(|t| hc + (pc(v(0.0, 0.5, 3.5)) - hc) * t);
    let spine_o: Vec<V3> = neck.chain(linspace(3.2, -3.0, 16).map(|z| pc(v(0.0, 0.3, z)))).collect();
    // the lie of the crest: down the back
    let down = (-(rc * UP) + rc * v(0.0, 0.25, 0.0)).unit();
    // a dense crest of bristle bundles from the nape down the spine, swept back
    for (j, o) in spine_o.iter().copied().enumerate() {
        let t = j as f64 / (spine_o.len() as f64 - 1.0);
        let d = (rc * v(0.0, 1.0, 0.35 - 0.3 * t)).unit();
        // the first crossing: the haft passes behind the back
        let Some(tp) = fur::first_hit(&f, o, d, 9.0) else { continue };
        // three rows, the middle one longest
        for lat in [-0.4, 0.0, 0.4] {
            let dd = (down * 0.75 + d * 0.65 + rng.normal3() * 0.1 + rc * v(lat * 0.6, 0.0, 0.0)).unit();
            let ln = (1.8 - 0.8 * t) * (if lat == 0.0 { 1.0 } else { 0.7 }) + rng.uniform(-0.15, 0.2);
            let q0 = tp + rc * v(lat, 0.0, 0.0) - d * 0.3;
            f.add(Cone(q0, q0 + dd * ln, br + 0.08, cfg.r_feature(0.3)), 0.12);
        }
    }
    // torn rag kilt and rope belt
    let pel = jt.pelvis;
    let up = rp * UP;
    f.add(Ring(pel + up * 0.6, up.unit(), 2.9 * s, cfg.r_feature(0.36)), 0.15);
    let tk = cfg.pick(0.42, 0.55);
    // ragged cloth: strips of uneven length flaring out, each torn into tatters of different length
    for j in 0..12 {
        let a = 2.0 * PI * (j as f64) / 12.0 + rng.uniform(-0.1, 0.1);
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let sdv = up.cross(d).unit();
        let top_ = pel + up * 0.35 + d * 2.75 * s;
        // two tatters per strip
        for half in [-1.0, 1.0] {
            let ln = rng.uniform(2.0, 3.9);
            let q0 = top_ + sdv * half * 0.4;
            let q1 = q0 + d * (0.7 + 0.15 * ln) - up * ln;
            let zz = (q1 - q0).unit();
            f.add(Cuboid((q0 + q1) / 2.0, v(0.48, tk, (q1 - q0).len() / 2.0), tk * 0.9, M3([sdv, zz.cross(sdv), zz])), 0.12);
            // a frayed point
            f.add(Cone(q1 - zz * 0.1, q1 + zz * 0.5 + sdv * half * 0.15, tk * 0.95, cfg.r_feature(0.3)), 0.08);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = f.surface_point(hc, UP, 5.0).unwrap_or(jt.crown)[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // a deep mud wallow: churned rim, a flat muddy puddle, splashes thrown up round the hooves, clods
    let wc = [1.5, 1.0];
    let water = z0(0.35);
    let puddle = move |p: V3| {
        let [x, y, zz0] = p.0;
        let e = (((x - wc[0]) / 6.0).powi(2) + ((y - wc[1]) / 4.6).powi(2)).sqrt() - 1.0;
        (e * 4.6).max((zz0 - water).max(hh - 0.6 - zz0))
    };
    let mut gops = vec![
        add(Ellipsoid(v(wc[0], wc[1], z0(-0.1)), v(7.6, 6.2, 1.0), M3::ID), 0.6), // churned mud heaped round the wallow
        sub(Ellipsoid(v(wc[0], wc[1], z0(0.85)), v(6.4, 5.0, 0.85), M3::ID), 0.4), // the hollow
        add(Func(puddle, v(wc[0] - 6.0, wc[1] - 4.6, hh - 0.6), v(wc[0] + 6.0, wc[1] + 4.6, z0(0.35))), 0.3), // its flat muddy water
    ];
    // mud clods on the churned rim
    for _ in 0..10 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let c = v(wc[0] + 7.0 * a.cos(), wc[1] + 5.6 * a.sin(), z0(0.55));
        if c[0].hypot(c[1]) < r_top - 1.2 {
            gops.push(add(Ellipsoid(c, v(rng.uniform(0.45, 0.8), rng.uniform(0.4, 0.7), 0.4), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.15));
        }
    }
    // splashes thrown up round each hoof: a ring of tongues with droplets
    for sx in [-1.0, 1.0] {
        let an = jt.ankle[sx];
        let c = v(an[0], an[1], z0(0.35));
        for j in 0..6 {
            let a = 2.0 * PI * (j as f64) / 6.0 + 0.3;
            let dv = v(a.cos(), a.sin(), 0.0);
            let q0 = c + dv * 1.4;
            let q1 = q0 + dv * 0.7 + v(0.0, 0.0, 0.55 + 0.2 * ((j % 2) as f64));
            gops.extend([
                add(Cone(q0, q1, 0.38, cfg.r_feature(0.3)), 0.08),
                add(Sphere(q1 + dv * 0.15 + v(0.0, 0.0, 0.25), cfg.r_feature(0.36)), 0.06),
            ]);
        }
    }
    // hoof prints left in the mud
    for c in [(-5.0, -7.5), (-7.2, -4.0), (6.0, -8.0)] {
        for a in [-1.0, 1.0] {
            gops.push(sub(Ellipsoid(v(c.0 + a * 0.4, c.1, z0(0.1)), v(0.38, 0.65, 0.35), M3::ID), 0.05));
        }
    }
    gops.push(add(Cone(v(-9.5, 4.0, z0(0.1)), v(-5.0, 9.0, z0(0.3)), 0.6, 0.4), 0.3)); // root
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Earth, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}

/// Frame whose Z is `z`.
fn fz(z: V3) -> M3 {
    let z = z.unit();
    let x = (if z[2].abs() < 0.9 { v(0.3, 0.1, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}
