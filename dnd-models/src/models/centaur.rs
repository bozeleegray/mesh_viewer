//! Centaur, Large, 50 mm base: a wild-haired centaur warrior pausing mid-stride on a grassy rise, his
//! human torso twisted toward the front and a longbow fully drawn, the arrow nocked and the string at his
//! cheek. A quiver of arrows is slung across his back.
//!
//! Horse body on the Horse kit (`horse.horse_ops`, no neck or head), with the right foreleg raised
//! mid-stride. Human torso on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`): the
//! waist grows out of the horse's chest, which is merged with a broad transition. The torso is bare and
//! muscled under a leather baldric, with a mane of hair falling down the back and a short beard. Bow:
//! `folk.bow_ops`, drawn to the right cheek, with the arrow along the line. The hands are
//! `human.fist_ops`.
//!
//! Base (earth): a grassy rise with tufts, a fallen arrow and stones.
//!
//! Engraved HP 45 (SRD 5.1 Centaur).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP};
use crate::kits::bow::bow_ops;
use crate::kits::common::largest;
use crate::kits::horse::horse_ops;
use crate::kits::pose::{arm, fist, head, torso, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1517;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.112);
    let mut rng = Rng::new(SEED);
    let rf = |r| cfg.r_feature(r);
    let s = 1.15;
    let y0 = 3.0;
    let (mut ops, tr) = horse_ops(hh, -1.0, s, y0);
    // human torso grown from the horse's chest
    let hs = 1.35;
    let pel = v(0.0, y0 - 8.6 * s, hh + 19.0 * s);
    let hand_bow = v(-0.6, pel[1] - 9.6, pel[2] + 12.8); // left hand pushes the bow forward
    let hand_draw = v(-1.5, pel[1] + 0.6, pel[2] + 13.8); // right hand at the cheek
                                                          // x > 0 is its left: the bow arm is the left (+1), the drawing arm the right (-1)
    let jj = Pose {
        scale: hs,
        pelvis: pel,
        pelvis_rot: v(-6.0, 0.0, 0.0),
        chest_rot: v(-6.0, 0.0, -28.0),
        head_rot: v(-4.0, 0.0, 22.0),
        head_scale: 1.1,
        hand: Sides(hand_draw, hand_bow + v(1.2, 0.0, 0.0)),
        elbow_pole: Sides(v(-0.6, 1.0, 0.1), v(0.6, 0.0, -0.8)),
        ..Default::default()
    }
    .solve();
    ops.extend(torso(&jj, 0.0, 1.1));
    ops.push(add(Ellipsoid(pel + v(0.0, 0.6, -2.0), v(3.6, 3.4, 3.4) * s, M3::ID), 1.6)); // waist into the withers
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&jj, sx, 1.0, true));
    }
    let (hb, mut det) = head(cfg, &jj, true, true, 1.0, false);
    ops.extend(hb);
    // long mane of hair down the back, and a short beard
    det.push(add(Ellipsoid(jj.on_head(v(0.0, 0.45, 0.55)), v(2.1, 2.3, 2.1) * jj.hs, jj.rh), 0.3)); // hair over the crown
    for j in (0..5).map(f64::from) {
        let a = jj.on_head(v((j - 2.0) * 0.7, 1.9, 0.2));
        let b = a + jj.rc * v((j - 2.0) * 0.25, 1.0, -3.4) * hs;
        // locks falling down the back
        det.push(add(Cone(a, b, 0.75 * hs, rf(0.4)), 0.4));
    }
    det.push(add(Ellipsoid(jj.on_head(v(0.0, -1.9, -1.6)), v(0.95, 0.6, 0.8) * jj.hs, jj.rh), 0.3)); // beard

    // fists
    let (draw_hand, bow_hand) = (jj.hand[-1.0], jj.hand[1.0]);
    let bow_axis = v(0.15, -0.1, 1.0).unit();
    let (fb, fd) = fist(cfg, bow_hand, bow_axis, v(1.0, 0.2, 0.0), hs);
    ops.extend(fb);
    det.extend(fd);
    let (fb, fd) = fist(cfg, draw_hand, UP, v(-1.0, 0.4, 0.2), hs);
    ops.extend(fb);
    det.extend(fd);
    // baldric across the chest
    let c0 = jj.sh[1.0] + v(0.0, 0.0, 0.3);
    let c1 = jj.pelvis + jj.rp * (v(-2.8, 0.0, 1.6) * hs);
    ops.push(add(Cone(c0 + v(0.0, -0.8, 0.0), c1 + v(0.0, -1.4, 0.0), 0.45, 0.45), 0.3));
    // quiver on the back with arrow fletchings
    let qb = jj.chest + jj.rc * (v(0.8, 2.5, -1.6) * hs);
    let qa = (jj.rc * v(-0.4, 0.15, 1.0)).unit();
    ops.push(add(Cone(qb - qa * 2.4, qb + qa * 2.0, 1.0, 1.15), 0.3));
    for j in (0..4).map(f64::from) {
        let o = qb + qa * 2.2 + jj.rc * v((j - 1.5) * 0.45, 0.0, 0.0);
        det.push(add(Cone(o, o + qa * 1.1, rf(0.34), rf(0.32)), 0.1));
    }
    // bow, drawn
    ops.extend(bow_ops(cfg, bow_hand, bow_axis, draw_hand - bow_hand, 16.0, 1.0, draw_hand));
    let ad = (bow_hand - draw_hand).unit();
    ops.push(add(Cone(draw_hand, bow_hand + ad * 2.5, rf(0.3), rf(0.3)), 0.05)); // arrow
    ops.push(add(Cone(bow_hand + ad * 2.5, bow_hand + ad * 3.4, 0.4, rf(0.18)), 0.05)); // arrowhead
    let mut f = Field::from_ops(&ops, h, 5.0);
    let n1 = Noise3::new(0.6, SEED);
    f.map(|p, d| if (d as f32).abs() < 0.5 { d + 0.03 * n1.at(p) } else { d });
    det.iter().for_each(|o| f.apply_op(o));
    // horse tail: a long flowing switch
    let ctrl = vec![tr, tr + v(0.0, 2.4, 0.4) * s, tr + v(0.6, 3.4, -3.0) * s, tr + v(1.0, 3.2, -8.0) * s];
    let tp = linspace(0.0, 1.0, 10)
        .map(|t| {
            ctrl[0] * (1.0 - t).powi(3)
                + ctrl[1] * (3.0 * (1.0 - t).powi(2) * t)
                + ctrl[2] * (3.0 * (1.0 - t) * t * t)
                + ctrl[3] * t.powi(3)
        })
        .collect::<Vec<_>>();
    for i in 0..9 {
        f.add(Cone(tp[i], tp[i + 1], (0.75 - 0.03 * i as f64) * s, (0.75 - 0.03 * (i as f64 + 1.0)) * s), 0.3);
    }
    for j in (0..7).map(f64::from) {
        let a = (j - 3.0) * 0.35;
        // hair strands
        f.add(
            Cone(tp[3] + v(a * 0.5, 0.0, 0.0), tp[9] + v(a * 1.8, 0.5 * a.abs() - 0.3, rng.uniform(-0.8, 0.6)), 0.48, rf(0.36)),
            0.2,
        );
    }
    f.map(|p, d| d.max(hh - 0.6 - p[2]));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let head_top = jj.crown[2] - hh;
    let m_fig = largest(f.to_solid()?);
    // grassy rise: tufts, stones, a fallen arrow
    let mut gops = vec![add(Ellipsoid(v(2.0, 4.0, hh - 0.6), v(16.0, 13.0, 1.6), M3::ID), 0.8)];
    for _ in 0..14 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 21.0));
        let c = v(r * a.cos(), r * a.sin(), hh + 0.2);
        for _ in 0..4 {
            let d = v(rng.normal(0.0, 1.0) * 0.4, rng.normal(0.0, 1.0) * 0.4, 1.0).unit();
            gops.push(add(Cone(c, c + d * rng.uniform(1.4, 2.4), 0.36, rf(0.3)), 0.1));
        }
    }
    for (c, r) in [((-16.0, -8.0), 1.4), ((14.0, 12.0), 1.1), ((-10.0, 16.0), 1.0)] {
        gops.push(add(Ellipsoid(v(c.0, c.1, hh + 0.3), v(r * 1.3, r, r * 0.8), M3::ID), 0.2));
    }
    let a0 = v(10.0, -14.0, hh + 0.5);
    gops.push(add(Cone(a0, a0 + v(-6.0, -2.0, 0.0), 0.36, 0.36), 0.1)); // fallen arrow
    gops.push(add(Cone(a0 + v(-6.0, -2.0, 0.0), a0 + v(-7.0, -2.33, 0.0), 0.5, rf(0.2)), 0.05));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.112), 0.8);
    ground.map(|p, d| d.max(hh - 0.6 - p[2]));
    ground.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(dd, Style::Earth, SEED, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..Manifold::batch_union(&[base, ground.to_solid()?, m_fig]).into() })
}
