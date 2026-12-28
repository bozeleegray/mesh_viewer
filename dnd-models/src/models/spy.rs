//! Spy (spy) (#2192), Medium, 25 mm base: a hooded agent standing at ease, weight on the left leg, a dagger held low
//! in the right hand and a hand crossbow held level in the left, its stock along the line of fire and the bow across
//! the front. The bandits' hood and cloth mask; a long cloak open at the front, its hem falling to the calves.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::figure::grip_ops_end;
use crate::kits::garb::cloth_noise;
use crate::kits::limbs::chain;
use crate::kits::monster::human::dagger_ops;
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::Skirt;
use crate::kits::{bandit, pose};
use crate::sdf::{add, ops_bounds, Cuboid, Field, Op};
use crate::{figure, Built, Cfg, Result};

/// Skull crown above the base top.
const CROWN: f64 = 30.6;

/// Standing pose: both soles flat, the right hand low by the hip with the dagger, the left held out level at the
/// waist. Returns the pose with the pelvis set so the crown sits at CROWN above the base top, and the ground under
/// the boots.
fn stance(hh: f64) -> (Pose, f64) {
    let s = 1.08;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.9, 0.0),
        pelvis_rot: v(-3.0, 0.0, 6.0),
        chest_rot: v(-5.0, 0.0, -8.0),
        head_rot: v(-8.0, 3.0, 6.0),
        ankle: Sides(v(-2.4, 1.4, za), v(2.4, -1.4, za)),
        toe: Sides(v(-0.6, -0.9, 0.0), v(0.6, -0.9, 0.0)),
        hand: Sides(v(-3.4, -5.2, hh + 17.0), v(3.6, -6.8, hh + 17.5)),
        elbow_pole: Sides(v(-0.8, 0.0, -0.6), v(0.9, 0.2, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.9, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Hand crossbow held level in the left hand: a stock along the line of fire, the hand gripping its middle, a short
/// steel bow across the front of the stock with its tips curving back toward the spy, and a trigger guard.
fn crossbow_ops(hand: V3, s: f64) -> Vec<Op> {
    let a = v(0.0, -1.0, 0.0); // level, facing forward (-Y)
    let w = a.cross(UP); // toward the spy's right (-X)
    let m = M3([w, UP, a]); // box frame: x side, y up, z along the line of fire
    let p = |along: f64, up: f64, side: f64| hand + a * along * s + UP * up * s + w * side * s;
    let block = |along: f64, up: f64, e: V3, round: f64| Cuboid(p(along, up, 0.0), e * s, round * s, m);
    let mut ops = vec![
        add(block(-0.5, 0.0, v(0.42, 0.55, 2.0), 0.25), 0.2 * s), // stock
        add(block(-2.9, 0.05, v(0.5, 0.6, 0.4), 0.2), 0.2 * s),   // butt
        add(block(2.0, 0.1, v(0.45, 0.5, 0.5), 0.2), 0.2 * s),    // stock head, the bow's seat
        add(block(0.6, -0.5, v(0.12, 0.4, 0.3), 0.05), 0.1 * s),  // trigger guard
    ];
    // bow: one steel arc across the front, tips curving back toward the spy
    let bow: Vec<V3> = linspace(0.0, 1.0, 9)
        .map(|t| p(2.0 + 1.1 * (1.0 - (2.0 * t - 1.0).powi(2)), 0.25, -3.4 + 6.8 * t))
        .collect();
    let rad: Vec<f64> = vec![0.22 * s; 9];
    ops.extend(chain(&bow, &rad, 0.12));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1080;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.095);
    let (p, g) = stance(hh);
    let jt = p.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.0, 1.0));
    ops.extend(bandit::torso_extra_ops(&jt));
    ops.extend(bandit::garment_ops(&jt, 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.12, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.06));
        let (b, d) = bandit::boot_ops(cfg, &jt, sx, g, 0.42, true, 0.3);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, true, true, 1.0, 0.0, true);
    ops.extend(hb);
    det.extend(hd);
    let (mo, md) = bandit::mask_ops(cfg, &jt, -0.2);
    let (hood, hood_det) = bandit::hood_ops(cfg, &jt);
    // long cloak, open at the front, hanging to the calves
    let pel = jt.pelvis;
    let cloak = || Skirt {
        flare: 0.2,
        open: (0.22, 1.12),
        folds: (0.16, 10.0),
        hem_amp: 0.16,
        vent: 0.0,
        yaw: -6.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.15, 0.0), 3.0 * s, 2.2 * s, pel[2] + 0.9, pel[2] - 6.4 * s, cfg.pick(0.85, 1.1))
    };
    // weapons: dagger low in the right hand, blade down and forward; hand crossbow level in the left
    let rh = jt.hand[-1.0];
    let r_ax = v(-0.1, -0.45, -0.9).unit();
    let fb_r = grip_ops_end(cfg, rh, r_ax, v(-0.8, 0.1, -0.5), cfg.r_haft(0.45), s, 1.0);
    let dag_r = dagger_ops(cfg, rh, r_ax, v(-0.9, 0.0, 0.3), 3.9, s, true);
    let xb = crossbow_ops(jt.hand[1.0], s);
    let cloak_box = [add(cloak(), 0.0)];
    let sets = [&ops[..], &det, &mo, &md, &hood, &cloak_box, &fb_r, &dag_r, &xb];
    let boxes: Vec<_> = sets.iter().filter(|o| o.iter().any(|o| !o.cut)).map(|o| ops_bounds(o)).collect();
    let lo = boxes.iter().map(|b| b.0).fold(V3::splat(f64::MAX), V3::min) - V3::splat(1.2);
    let hi = boxes.iter().map(|b| b.1).fold(V3::splat(f64::MIN), V3::max) + V3::splat(1.2);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(hh - 1.0)), hi, h);
    f.apply_each(&ops);
    f.add(cloak(), 0.25);
    cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 2.9 * s)]); // not on the face
    f.apply_each(&det);
    f.apply_each(&mo);
    f.apply_each(&md);
    f.apply_each(&hood);
    f.apply_each(&hood_det);
    bandit::garment_details(cfg, &mut f, &jt, true, 4);
    f.apply_each(&fb_r);
    f.apply_each(&dag_r);
    f.apply_each(&xb);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
