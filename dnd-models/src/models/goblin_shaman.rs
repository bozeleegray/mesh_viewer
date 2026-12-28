//! Goblin Shaman, Small, 25 mm base: a wizened, hunched goblin witch-doctor capering beside a smoking ritual
//! cauldron, a gnarled staff topped with a horned animal skull, feathers and dangling charms thrust up in its right
//! hand, and the left hand flung out with a lick of witch-fire dancing on the palm.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::pose::{Pose, Sides};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::even;
use crate::kits::{claws, pose, parts};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// A feather: a flat vane along a quill.
fn feather(cfg: &Cfg, f: &mut Field, root: V3, d: V3, ln: f64) {
    let d = d.unit();
    let side = (if d[2].abs() < 0.9 { d.cross(UP) } else { d.cross(v(1.0, 0.0, 0.0)) }).unit();
    f.add(FlatCone::new(root, root + d * ln, 0.35, cfg.r_feature(0.2), cfg.pick(0.55, 0.65), side).rounded(0.15), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 707;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.07);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let s = 0.7;
    let pose = Pose {
        scale: s,
        pelvis: v(0.0, 1.0, zz(8.0)),
        pelvis_rot: v(12.0, 0.0, 10.0),
        chest_rot: v(26.0, 0.0, 12.0),
        head_rot: v(-30.0, 0.0, -14.0),
        span_mul: 0.95,
        head_scale: 1.25,
        arm_mul: 1.2,
        leg_mul: 0.9,
        ankle: Sides(v(-2.4, 2.6, zz(0.9)), v(2.0, -1.4, zz(1.4))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.7, -1.0, 0.0), v(0.7, -1.0, 0.0)),
        hand: Sides(v(-3.6, -1.0, zz(15.0)), v(5.2, -3.4, zz(10.6))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.4), v(1.0, 0.3, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (rc, rp) = (jt.rc, jt.rp);
    let mut ops = pose::torso(&jt, 0.5, 0.9);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.9, true));
        ops.extend(pose::leg(&jt, sx, 0.9));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let ball = v(an[0], an[1], zz(0.4)) + tf * 1.2;
        ops.push(add(Ellipsoid(ball - tf * 0.4, v(0.75, 1.3, 0.45), M3([tf.cross(UP), tf, UP])), 0.3));
        for a in [-24.0, -8.0, 8.0, 24.0] {
            let d = rot(0.0, 0.0, a) * tf;
            ops.push(add(Cone(ball, ball + d * 0.9, 0.24, cfg.r_feature(0.2)), 0.06));
            // long toes
        }
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(22.0)), h);
    f.apply_ops(&ops);
    let skin = Noise3::new(1.1, seed);
    f.ripple(0.35, |p| 0.04 * skin.at(p));
    // head
    let (c0, rh, hs) = (jt.head, jt.rh, jt.hs);
    let pp = |q: V3| c0 + rh * (q * hs);
    let e = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    f.add(e(v(0.0, 0.3, 0.3), v(2.0, 2.2, 2.1)), 0.2); // cranium
    f.add(e(v(0.0, -1.2, -1.0), v(1.5, 1.3, 1.1)), 0.4); // jaw
    f.add(Cone(pp(v(0.0, -2.0, 0.2)), pp(v(0.0, -3.6, -0.9)), 0.45 * hs, 0.3 * hs), 0.15); // long hooked nose
    f.add(Sphere(pp(v(0.0, -3.5, -1.0)), 0.36 * hs), 0.1);
    f.sub(Ellipsoid(pp(v(0.0, -2.1, -1.35)), v(1.15, 0.5, 0.22) * hs, rh), 0.05); // wide grin
    for sx in [-1.0, 1.0] {
        // fangs
        f.add(Cone(pp(v(sx * 0.75, -2.15, -1.2)), pp(v(sx * 0.72, -2.2, -1.65)), cfg.r_feature(0.24), cfg.r_feature(0.2)), 0.02);
        // brow
        f.add(Cone(pp(v(sx * 0.2, -2.05, 0.75)), pp(v(sx * 1.3, -1.6, 0.6)), cfg.r_feature(0.28), cfg.r_feature(0.26)), 0.1);
        f.add(Sphere(pp(v(sx * 0.72, -1.95, 0.25)), 0.26 * hs), 0.03); // beady eyes
        let b0 = pp(v(sx * 1.8, 0.1, 0.2));
        let tip = pp(v(sx * 4.6, 0.9, -0.6));
        let opening = rh * v(sx * 0.2, -1.0, 0.3).unit();
        // long ears
        f.add(FlatCone::new(b0, tip, 0.9, cfg.r_feature(0.2), cfg.pick(0.7, 0.85), opening.cross(tip - b0)).rounded(0.2), 0.2);
    }
    // warts
    for _ in 0..5 {
        let d = (rng.normal3(0.0, 1.0) + rh * v(0.0, -1.0, 0.4)).unit();
        if let Some(tp) = f.surface_point(c0, d, 4.0) {
            f.add(Sphere(tp, cfg.r_feature(0.26)), 0.03);
        }
    }
    // feather mantle over the shoulders
    let (upc, fwd_c, sdc) = (rc * UP, rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    for row in 0..2 {
        for j in 0..11 {
            let a = PI * (-0.15 + 1.3 * (j as f64) / 10.0);
            let d = sdc * a.cos() - fwd_c * a.sin() * 0.9;
            let root = jt.neck - upc * (0.4 + 0.9 * (row as f64)) + d * (1.6 + 0.5 * (row as f64)) * s;
            feather(cfg, &mut f, root, d * 0.5 - upc * 1.0, 2.0 + 0.4 * (row as f64));
        }
    }
    // necklace of bones and teeth
    for j in 0..9 {
        let a = PI * (0.15 + 0.7 * (j as f64) / 8.0);
        let q = jt.neck - upc * 0.9 + (sdc * a.cos() + fwd_c * a.sin()) * 1.7 * s;
        f.add(Sphere(q, cfg.r_feature(0.24)), 0.03);
        if j % 2 == 1 {
            f.add(Cone(q, q - upc * 0.7, cfg.r_feature(0.26), cfg.r_feature(0.2)), 0.03);
        }
    }
    // loincloth
    let pel = jt.pelvis;
    let upp = rp * UP;
    f.add(Ring(pel + upp * 0.4, upp.unit(), 2.1 * s * 1.15, cfg.r_feature(0.32)), 0.12);
    for sg in [-1.0, 1.0] {
        let d = rp * v(0.0, sg * 1.0, 0.0);
        let top = pel + upp * 0.2 + d * 1.7 * s;
        let sd_ = upp.cross(d);
        f.add(
            Cuboid(
                top - upp * 1.1 + d * 0.25,
                v(1.05, cfg.pick(0.32, 0.4), 1.2),
                0.15,
                M3([
                    sd_, // hide flap
                    d, upp,
                ]),
            ),
            0.2,
        );
    }
    // hands: staff (right), clawed hand with flame (left)
    let hr = jt.hand[-1.0];
    let sax = v(0.1, -0.2, 1.0).unit();
    let (fb, fd) = pose::fist(cfg, hr, sax, v(-1.0, 0.0, 0.0), s * 1.2);
    for part in [fb, fd] {
        f.apply_each(&part);
    }
    let (s0, s1) = (v(hr[0] - 0.8, hr[1] + 1.6, zz(0.3)), hr + sax * 5.0);
    let mid = (s0 + s1) / 2.0 + v(0.5, 0.0, 0.0);
    f.add(even(&[s0, mid, hr, s1], cfg.r_haft(0.42)), 0.05); // crooked staff
    for t in [0.55, 0.62, 0.69] {
        let q = if t < 0.5 { s0 + (mid - s0) * (2.0 * t) } else { mid + (hr - mid) * (2.0 * t - 1.0) };
        f.add(Ring(q, (hr - mid).unit(), cfg.r_haft(0.42) + 0.1, cfg.r_feature(0.2)), 0.02);
        // cord wraps
    }
    let st = s1 + sax * 0.9;
    f.apply_each(&parts::small_skull(cfg, st, 0.0, -10.0, 0.0, 0.45, false, None));
    // horns on the skull
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[st + v(sx * 0.6, 0.2, 0.6), st + v(sx * 1.6, 0.4, 1.4), st + v(sx * 1.7, -0.4, 2.3)],
                &[0.32, 0.26, cfg.r_feature(0.2)],
                false,
            ),
            0.05,
        );
        feather(cfg, &mut f, st + v(sx * 0.7, 0.6, -0.4), v(sx * 0.6, 0.4, -1.0), 2.4);
    }
    // dangling charms
    for j in 0..3 {
        let a0 = st + v((j as f64 - 1.0) * 0.7, -0.5, -0.9);
        f.add(Cone(a0, a0 - v(0.0, 0.0, 1.4), cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.02);
        f.add(Sphere(a0 - v(0.0, 0.0, 1.6), cfg.r_feature(0.32)), 0.02);
    }
    let mut ho = Vec::new();
    claws::hand(cfg, &mut ho, jt.wrist[1.0], (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.2, 1.0), 0.85, 30.0, 24.0, 0.8, 18.0);
    f.apply_each(&ho);
    f.apply_ops(&claws::flame_ops(cfg, jt.hand[1.0] + v(0.0, -0.3, 1.0), 0.85, &Arc::new(Noise3::new(0.4, seed + 4))));
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = pp(v(0.0, 0.3, 2.4))[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // cauldron over fire stones, smoke curl, pebbles
    let mut gops = Vec::new();
    let cc = v(6.2, 4.4, hh);
    for j in 0..7 {
        let a = 2.0 * PI * (j as f64) / 7.0;
        // fire stones
        gops.push(add(Ellipsoid(cc + v(a.cos() * 2.7, a.sin() * 2.7, 0.35), v(0.8, 0.65, 0.5), M3::ID), 0.15));
    }
    for j in 0..3 {
        let a = 2.0 * PI * (j as f64) / 3.0 + 0.3;
        // legs
        gops.push(add(Cone(cc + v(a.cos() * 1.3, a.sin() * 1.3, 0.1), cc + v(a.cos() * 1.1, a.sin() * 1.1, 1.4), 0.3, 0.28), 0.05));
    }
    gops.push(add(Ellipsoid(cc + v(0.0, 0.0, 2.4), v(2.0, 2.0, 1.6), M3::ID), 0.1)); // pot
    gops.push(add(Ring(cc + v(0.0, 0.0, 3.6), UP, 1.5, cfg.r_feature(0.36)), 0.08)); // rim
    gops.push(sub(Ellipsoid(cc + v(0.0, 0.0, 3.8), v(1.3, 1.3, 0.6), M3::ID), 0.08)); // mouth
    gops.push(add(Ellipsoid(cc + v(0.0, 0.0, 3.4), v(1.25, 1.25, 0.22), M3::ID), 0.06)); // brew surface
    // a split log under the pot, the fire it feeds
    gops.push(add(Tube::new(&[cc + v(-2.3, -0.7, 0.35), cc + v(2.3, 0.9, 0.35)], &[0.32, 0.3], false), 0.05));
    // a wisp of spirit smoke coiling up out of the brew: beads that shrink as they rise, close enough to join
    for j in 0..7 {
        let t = j as f64 / 6.0;
        let a = t * PI * 1.8;
        let q = cc + v(0.6 * t * a.sin() + 0.2, 0.5 * a.cos() * (1.0 - 0.3 * t), 3.9 + 0.6 * j as f64);
        gops.push(add(Sphere(q, 0.8 - 0.07 * j as f64), 0.12));
    }
    for (c, r) in [((-7.0, -5.6), 0.7), ((-8.4, 3.0), 0.5), ((3.0, -9.0), 0.6)] {
        gops.push(add(Ellipsoid(v(c.0, c.1, hh + 0.15), v(r * 1.2, r, r * 0.7), M3::ID), 0.15));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
