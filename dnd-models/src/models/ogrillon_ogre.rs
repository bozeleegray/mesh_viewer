//! Ogrillon Ogre, Large, 50 mm base: battleaxe on the shoulder, a stolen ham on a javelin. Sculpted at the size of the
//! Ogre, whose head, arms, legs and hands it shares, and scaled down to its own height in the end.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::common::whole;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::pose::{add_strap, surface_ring};
use crate::kits::sculpt::boulder;
use crate::kits::{bones, ogre};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::TAU;

/// An ogrillon stands a little over 8 feet tall, the Ogre about 10.
const SCALE: f64 = 0.86;

/// Trunk without arms: less belly than the Ogre, a deep chest, a neck as wide as the head.
fn trunk(f: &mut Field) {
    let mut ops = vec![
        add(Ellipsoid(v(0.0, -1.4, 25.6), v(7.6, 6.4, 7.6), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, -2.6, 22.6), v(6.4, 5.4, 4.0), M3::ID), 1.8), // a small paunch over the belt
        add(Ellipsoid(v(0.0, -0.2, 33.6), v(9.4, 6.3, 6.2), M3::ID), 2.2),
        add(Ellipsoid(v(0.0, 2.6, 38.0), v(7.6, 4.4, 4.4), M3::ID), 2.2),
        add(Ellipsoid(v(0.0, 1.2, 41.2), v(6.6, 4.1, 3.4), M3::ID), 2.0),
        add(Ellipsoid(v(0.0, -1.2, 42.6), v(4.6, 4.2, 3.3), M3::ID), 1.5),
        add(Ellipsoid(v(0.0, 0.8, 20.5), v(7.3, 5.4, 4.4), M3::ID), 2.4),
    ];
    for sx in [-1.0, 1.0] {
        ops.extend([
            add(Ellipsoid(v(sx * 3.7, -4.5, 34.4), v(3.9, 2.2, 2.9), rot(0.0, sx * 8.0, 0.0)), 1.0), // chest
            add(Cone(v(sx * 2.4, 0.4, 43.4), v(sx * 8.4, 0.8, 39.8), 2.5, 2.2), 1.8),                // trapezius
            add(Ellipsoid(v(sx * 7.2, 2.0, 32.4), v(2.3, 3.0, 5.0), M3::ID), 2.2),                   // back muscle
            add(Ellipsoid(v(sx * 4.3, 4.6, 35.4), v(3.1, 1.5, 4.0), rot(0.0, 0.0, sx * 10.0)), 1.3), // shoulder blade
            add(Ellipsoid(v(sx * 1.9, 4.0, 26.5), v(1.6, 1.6, 6.0), M3::ID), 1.5),                   // along the spine
            add(Ellipsoid(v(sx * 3.4, 3.6, 19.5), v(3.6, 3.0, 3.6), M3::ID), 1.5),                   // buttock
            add(Cone(v(sx * 3.0, -1.6, 45.0), v(sx * 1.0, -4.7, 40.0), 1.0, 0.8), 0.9),              // cord of the neck
        ]);
        for z in [30.4, 27.6, 24.9] {
            ops.push(add(Ellipsoid(v(sx * 1.9, -6.9, z), v(1.7, 1.1, 1.3), M3::ID), 0.9)); // belly muscles
        }
    }
    f.apply_ops(&ops);
}

/// Hide boot: a broad sole, the foot wrapped in hide and tied up the shin with thongs, a shaggy cuff under the calf.
fn boot(cfg: &Cfg, f: &mut Field, knee: V3, ankle: V3, toe: V3, ground: f64) {
    let d = v(toe[0], toe[1], 0.0).unit();
    let side = d.cross(UP);
    let m = M3([side, d, UP]);
    let at = |along: f64, z: f64| v(ankle[0], ankle[1], ground + z) + d * along;
    f.add(Ellipsoid(at(2.6, 1.5), v(2.9, 4.6, 1.9), m), 0.9);
    f.add(Ellipsoid(at(-0.6, 1.5), v(2.4, 2.4, 2.0), m), 0.8);
    f.add(Ellipsoid(at(1.3, 2.7), v(2.3, 3.0, 1.6), m), 0.9); // instep
    f.add(Cuboid(at(2.0, 0.35), v(2.8, 4.9, 0.55), 0.5, m), 0.25); // sole
    f.sub(limb(&[at(4.6, 1.7) + side * 2.7, at(5.4, 3.2), at(4.6, 1.7) - side * 2.7], &[0.2, 0.2], 5), 0.12); // seam of the toe cap
    let up = (knee - ankle).unit();
    let long = (knee - ankle).len();
    for (t, r) in [(0.12, 2.75), (0.3, 2.95), (0.48, 3.35)] {
        f.add(Ring(ankle + up * (t * long), (up + side * 0.22).unit(), r, cfg.r_feature(0.5)), 0.12); // thongs
    }
    let cuff = ankle + up * (0.6 * long);
    let (a, b, _) = frame(up, d);
    f.add(Ring(cuff, up, 3.3, 0.95), 0.4);
    for i in 0..13 {
        let t = TAU * f64::from(i) / 13.0;
        let out = a * t.cos() + b * t.sin();
        let p = cuff + out * 3.5;
        f.add(Cone(p, p + out * 0.75 - up * (2.0 + 0.5 * f64::from(i % 3)), 0.95, cfg.r_feature(0.42)), 0.25);
    }
}

/// Battleaxe along `axis` with its grip at c: a haft with a thong, a bearded blade toward `edge`, a spike behind it.
fn axe(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, edge: V3, rh: f64) {
    let e = edge.perp(axis);
    let l = Local { c: c + axis * 16.5, r: M3([e, axis.cross(e), axis]), s: 1.0 };
    f.add(Cone(c - axis * 5.0, l.p(v(0.0, 0.0, 2.6)), rh, rh * 0.95), 0.0);
    f.add(Sphere(c - axis * 5.2, rh * 1.35), 0.15);
    f.add(l.cuboid(v(0.0, 0.0, 0.0), v(1.7, 1.45, 2.1), 0.35, M3::ID), 0.15); // eye of the head
    let least = cfg.pick(0.36, 0.6) / SCALE;
    let blade = move |p: V3| {
        // x from the haft to the edge, z along the haft; the lower horn hangs down as a beard
        let q = l.inv(p);
        let x = q[0].max(0.0);
        let (hi, lo) = (1.5 + 0.052 * x * x, -1.5 - 0.085 * x * x);
        let arc = 7.6 - 0.045 * (q[2] + 0.8) * (q[2] + 0.8);
        let flat = (0.72 * (q[2] - hi)).max(0.72 * (lo - q[2])).max(q[0] - arc).max(-q[0]);
        let half = (1.1 - 0.12 * x).max(least);
        flat.max(q[1].abs() - half)
    };
    f.add(Func(blade, l.c - V3::splat(10.0), l.c + V3::splat(10.0)), 0.1);
    f.add(l.cone(v(-1.2, 0.0, 0.0), v(-4.8, 0.0, 0.3), 1.05, cfg.tip(0.3)), 0.15); // spike
    // notches in the edge
    for (z, r) in [(1.6, 0.5), (-2.4, 0.65)] {
        f.sub(l.sphere(v(7.7, 0.0, z), r), 0.05);
    }
    for z in [-2.6, 2.4] {
        f.add(Ring(l.p(v(0.0, 0.0, z)), axis, rh + 0.1, cfg.r_feature(0.4)), 0.05); // iron bands
    }
}

/// Javelin from a to its point at b.
fn javelin(cfg: &Cfg, f: &mut Field, a: V3, b: V3) {
    let d = (b - a).unit();
    let r = cfg.r_haft(0.62);
    f.add(Cone(a, b - d * 3.0, r, r), 0.05);
    f.add(Ring(b - d * 4.2, d, r + 0.05, cfg.r_feature(0.36)), 0.05);
    f.add(FlatCone::new(b - d * 3.6, b, 1.15, cfg.tip(0.35), cfg.pick(0.9, 1.25), v(1.0, 0.0, 0.0)), 0.1);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1149;
    let diam = 50.0;
    let fine = &cfg.before_scaling(SCALE);
    let (r_b, hh, r_top) = base_dims(diam);
    let reach = r_b / SCALE;
    let mut rng = Rng::new(seed);
    // the base top is z = 0 here
    let mut f = Field::new(v(-reach, -reach, -1.0), v(reach, reach, 60.0), cfg.vox(0.165) / SCALE);
    trunk(&mut f);
    // the way of the belt and of the quiver's strap, before the limbs are there
    let waist = v(0.0, 0.4, 21.6);
    let belt = surface_ring(&f, waist, v(0.0, 0.06, 1.0), v(0.0, 1.0, 0.0), 60, 0.25, 14.0, None);
    let breast = v(0.0, 0.0, 33.0);
    let strap = surface_ring(&f, breast, v(-0.72, 0.0, 0.69), v(0.0, 1.0, 0.0), 64, 0.2, 16.0, None);
    // stride: the right foot up on a rock
    let step = 2.2;
    let legs = [
        [v(-5.0, 0.4, 20.0), v(-6.6, -6.0, 13.6), v(-6.2, -6.8, 3.1 + step)],
        [v(5.0, 0.8, 20.0), v(6.4, 1.6, 11.4), v(6.8, 5.4, 3.1)],
    ];
    let arms = [
        [v(-9.6, 0.6, 37.8), v(-14.3, -1.2, 28.6), v(-13.0, -7.2, 34.4)],
        [v(9.6, 0.6, 37.8), v(13.8, -0.8, 28.2), v(13.6, -7.0, 24.4)],
    ];
    let mut ops = Vec::new();
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        ops.extend(ogre::leg(legs[i], sx));
        ops.extend(ogre::arm(arms[i], sx));
    }
    // head: turned to the ham
    let head_c = v(0.4, -3.9, 46.2);
    let head_r = rot(0.0, 0.0, 24.0) * rot(3.0, -5.0, 0.0);
    let (hb, hd) = ogre::head_ops(fine, head_c, head_r, 1.14);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (n1, n2) = (Noise3::new(5.0, seed), Noise3::new(1.2, seed + 1));
    f.ripple(0.8, |p| 0.18 * n1.at(p) + 0.03 * n2.at(p));
    f.apply_each(&hd);
    let on_head = |x: f64, y: f64, z: f64| head_c + head_r * v(x, y, z) * 1.14;
    // orcish hair: a strip from the brow to the nape, ending in a tied tail
    for i in 0..9 {
        let t = f64::from(i) / 8.0;
        let a = -0.75 + 2.5 * t;
        let root = on_head(0.0, 0.6 + 3.2 * a.sin(), 0.5 + 2.9 * a.cos());
        let out = head_r * v(0.0, a.sin(), a.cos());
        for x in [-0.55, 0.55] {
            let e = root + head_r * v(x * 1.3, 0.55, 0.0) + out * (1.9 - 0.5 * t);
            f.add(Cone(root + head_r * v(x, 0.0, 0.0), e, 0.85, fine.r_feature(0.42)), 0.2);
        }
    }
    let tie = on_head(0.0, 4.3, 0.9);
    let back = head_r * v(0.0, 1.0, 0.0);
    f.add(
        limb(&[on_head(0.0, 2.8, 1.4), tie, tie + back * 1.7 - UP * 1.6, tie + back * 1.8 - UP * 4.6], &[1.1, 0.85, 1.2, 0.5], 6),
        0.3,
    );
    f.add(Ring(tie, (back - UP * 0.3).unit(), 0.9, fine.r_feature(0.4)), 0.06);
    // scars: across the chest and the left upper arm
    for (from, dirs) in [
        (v(-2.0, 0.0, 35.0), linspace(-0.5, 0.45, 7).map(|t| v(t, -1.0, 0.35 * t + 0.05)).collect::<Vec<_>>()),
        (v(11.0, 0.1, 34.2), linspace(-0.7, 0.4, 6).map(|t| v(1.0, t - 0.4, 0.5 * t)).collect::<Vec<_>>()),
    ] {
        let pts: Vec<V3> = dirs.into_iter().filter_map(|d| f.surface_point(from, d, 12.0)).collect();
        if pts.len() > 2 {
            f.sub(Tube::new(&pts, &vec![0.2; pts.len()], false), 0.1);
        }
    }
    // coarse hair on the chest and the forearms
    let chest = ogre::cone_dirs(v(0.0, -1.0, 0.0), 26.0, 60, &mut rng);
    ogre::hair_patch(fine, &mut f, v(0.0, -1.0, 34.4), &chest, -UP, &mut rng, 1.1);
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        let [_, e, w] = arms[i];
        for t in linspace(0.2, 0.85, 5) {
            let dirs = ogre::cone_dirs(v(sx, -0.2, 0.2).perp((w - e).unit()), 60.0, 8, &mut rng);
            ogre::hair_patch(fine, &mut f, e.lerp(w, t), &dirs, w - e, &mut rng, 0.9);
        }
        // hide wrapped round the wrist
        let (o, d) = (e.lerp(w, 0.78), (w - e).unit());
        for k in [-0.9, 0.0, 0.9] {
            f.add(Ring(o + d * k, (d + v(0.1 * k, 0.12, 0.0)).unit(), 1.75, 0.62), 0.12);
        }
    }

    // kilt of hide strips: each hangs from the belt over what is under it
    let n = 14;
    for i in 0..n {
        let a = TAU * f64::from(i) / f64::from(n);
        let d = v(a.sin(), -a.cos(), 0.0);
        let long = 9.2 + rng.uniform(-1.2, 1.4);
        let mut pts: Vec<V3> = Vec::new();
        let mut far = 0.0_f64;
        for (k, t) in linspace(0.0, 1.0, 6).enumerate() {
            let z = 21.4 - long * t;
            let hit = f.surface_point(v(0.0, 0.4, z), d, 13.0).map(|p| (p - v(0.0, 0.4, z)).len());
            far = match hit {
                Some(r) if k == 0 => r + 0.2,
                Some(r) => (r + 0.35).clamp(far - 0.1, far + 2.2),
                None => far.max(5.5) + 0.1,
            };
            pts.push(v(0.0, 0.4, z) + d * far);
        }
        let side = d.cross(UP);
        let half = 1.75;
        let t = fine.pick(0.95, 1.25) / 2.0;
        for (k, w) in pts.windows(2).enumerate() {
            // pointed at the lower end
            let r = |j: usize| half * (1.0 - 0.6 * ((j as f64 - 3.0) / 2.0).clamp(0.0, 1.0));
            f.add(FlatCone::new(w[0], w[1], r(k), r(k + 1), 2.0 * t, side), 0.12);
        }
        if i % 2 == 0 {
            f.add(Sphere(pts[1] + d * 0.45, 0.62), 0.06); // stud
        }
    }
    let mid = |p: &[V3]| p.iter().fold(V3::default(), |a, b| a + *b) / p.len() as f64;
    add_strap(&mut f, &belt, mid(&belt), 2.5, 1.5, true, 0.06, 4.0);
    // buckle: the iron rim of a small shield
    if let Some(p) = f.surface_point(waist, v(0.0, -1.0, 0.0), 14.0) {
        f.add(Ellipsoid(p, v(2.3, 0.75, 2.1), M3::ID), 0.05);
        f.add(Ring(p - v(0.0, 0.45, 0.0), v(0.0, 1.0, 0.0), 1.75, fine.r_feature(0.42)), 0.06);
        f.add(Sphere(p - v(0.0, 0.5, 0.0), 0.75), 0.06);
    }
    // two bones on the belt
    for (x, ln) in [(-4.6, 3.4), (-3.2, 2.8)] {
        if let Some(p) = f.surface_point(v(x, 0.0, 20.4), v(0.0, -1.0, 0.0), 14.0) {
            f.apply_each(&bones::bone(fine, p - v(0.0, 0.2, 0.0), p - v(0.0, 0.35, ln), 0.5, 0.85));
        }
    }
    add_strap(&mut f, &strap, mid(&strap), 2.1, 1.2, true, 0.06, 4.0);
    for p in strap.iter().step_by(5) {
        let o = (*p - mid(&strap)).unit();
        f.add(Sphere(*p + o * 0.45, 0.55), 0.05);
    }
    // quiver on the back with the other two javelins
    let (q0, q1) = (v(-4.4, 6.6, 24.0), v(4.0, 8.2, 39.5));
    let qd = (q1 - q0).unit();
    f.add(Cone(q0, q1 - qd * 1.6, 1.75, 2.1), 0.25);
    f.add(Ring(q1 - qd * 0.6, qd, 1.75, 0.6), 0.1);
    f.add(Ring(q0 + qd * 3.0, qd, 1.75, 0.5), 0.1);
    for (o, ln) in [(v(-0.75, 0.0, 0.4), 11.5), (v(0.75, 0.25, -0.4), 9.5)] {
        javelin(fine, &mut f, q1 - qd * 6.0 + o, q1 + o * 1.5 + qd * ln);
    }
    // iron plate on the left shoulder, held by a strap round the arm
    let sh = Local { c: v(11.2, 0.4, 39.4), r: rot(0.0, 32.0, 0.0), s: 1.0 };
    f.add(sh.ball(v(0.0, 0.0, 0.6), v(4.5, 4.8, 3.3)), 0.1);
    f.add(Ring(sh.p(v(0.0, 0.0, 0.5)), sh.r.0[2], 4.5, 0.62), 0.08);
    for (x, y, ln) in [(0.4, 0.0, 3.6), (-0.2, -2.6, 2.6), (-0.2, 2.6, 2.6)] {
        let b = sh.p(v(x, y, 2.6));
        let d = (b - sh.p(v(0.0, 0.0, -2.0))).unit();
        f.add(Cone(b, b + d * (ln + 0.6), 1.05, fine.tip(0.3)), 0.12);
    }
    let round = arms[1][0].lerp(arms[1][1], 0.52);
    f.add(Ring(round, (arms[1][1] - arms[1][0]).unit(), 2.95, 0.7), 0.1);

    // battleaxe over the right shoulder
    let rh = fine.r_haft(1.05);
    let grip_a = v(-12.4, -8.6, 37.2);
    let along = v(0.08, 0.8, 0.5).unit();
    axe(fine, &mut f, grip_a, along, v(-0.75, -0.2, 0.6), rh);
    f.apply_each(&ogre::grip(fine, grip_a, along, arms[0][2] - grip_a, rh, Some(arms[0][2]), 1.0));
    // the third javelin upright in the left hand, a ham and an onion on it
    let grip_j = v(13.4, -9.7, 23.2);
    let shaft = v(0.02, -0.04, 1.0).unit();
    let on_shaft = |z: f64| grip_j + shaft * (z - grip_j[2]);
    javelin(fine, &mut f, on_shaft(-0.6), on_shaft(50.0));
    f.apply_each(&ogre::grip(fine, grip_j, shaft, arms[1][2] - grip_j, fine.r_haft(0.8), Some(arms[1][2]), 1.0));
    let skin = Noise3::new(1.5, seed + 4);
    let ham = Local { c: on_shaft(38.0), r: rot(0.0, 14.0, -20.0), s: 1.0 };
    f.add(Displace(ham.ball(v(0.0, 0.0, 0.4), v(3.3, 2.9, 3.7)), move |p: V3| 0.14 * skin.at(p), 0.15), 0.15);
    f.add(ham.cone(v(0.0, 0.0, 2.6), v(0.9, 0.0, 5.0), 1.7, 1.0), 0.8); // shank
    f.apply_each(&bones::bone(fine, ham.p(v(0.8, 0.0, 4.6)), ham.p(v(1.7, 0.0, 7.2)), 0.6, 0.95));
    for k in 0..3 {
        // a bite out of the side toward the mouth, tooth by tooth
        f.sub(ham.sphere(v(-2.9 + 0.35 * f64::from(k), -1.4 + 0.2 * f64::from(k), -0.9 + 1.0 * f64::from(k)), 1.15), 0.08);
    }
    for k in [-1.0, 0.0, 1.0] {
        // scored rind, on the side away from the bite
        let pts: Vec<V3> = linspace(-0.9, 0.9, 6)
            .filter_map(|t| f.surface_point(ham.c, ham.r * v(1.0, 0.5 * k + 0.7 * t, 0.7 * t - 0.4 * k), 6.0))
            .collect();
        if pts.len() > 2 {
            f.sub(Tube::new(&pts, &vec![0.22; pts.len()], false), 0.08);
        }
    }
    let onion = on_shaft(32.0);
    f.add(Ellipsoid(onion, v(1.9, 1.9, 1.6), basis(shaft, v(0.0, 1.0, 0.0))), 0.1);

    // boots, and the rock under the right one
    f.add(boulder(v(-6.4, -8.2, 0.2), v(6.2, 6.4, step + 0.4), &mut rng, 15), 0.2);
    boot(fine, &mut f, legs[0][1], legs[0][2], v(-0.12, -1.0, 0.0), step);
    boot(fine, &mut f, legs[1][1], legs[1][2], v(0.35, -1.0, 0.0), 0.0);
    // what is left of the farm: a gnawed bone, a skull, stones
    f.apply_each(&bones::bone(fine, v(5.4, -16.0, 0.8), v(11.4, -18.0, 0.9), 0.8, 1.2));
    f.apply_each(&bones::plain_skull(fine, v(-12.0, 12.6, 1.8), rot(-6.0, 0.0, -70.0), 0.95, None));
    for (x, y, r) in [(17.0, 13.0, 2.6), (-20.0, 4.0, 2.0), (2.0, 20.5, 1.7), (19.8, -9.0, 1.5)] {
        f.add(boulder(v(x, y, 0.2), v(r, r * 0.85, r * 0.75), &mut rng, 12), 0.2);
    }
    let crown = f.surface_point(on_head(2.0, 0.4, 0.4), UP, 12.0).ok_or("no scalp over the head")?[2] * SCALE;
    f.floor(-0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < 1.2 { r_top - 0.3 } else { r_b - 0.15 }) / SCALE));
    f.fill_voids();
    let body = whole(f.to_solid()?).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, hh);
    figure(textured_base(diam, Style::Earth, seed, cfg)?.union(&body), &[("crown", crown)])
}
