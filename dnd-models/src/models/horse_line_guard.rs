//! Horse Line Guard (#1854), Medium, 25 mm base: a guard of the steppe horse lines, asleep on his feet. Chin on the
//! chest, the head drooped forward under a fur cap pulled down to the brows; the right hand on a lance whose butt is
//! grounded beside the right boot; the left hand on the back of a round shield held out from the arm; a tether stake in the base.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::garb::cloth_noise;
use crate::kits::human::grip_ops;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane};
use crate::sdf::{add, ops_bounds, Cone, Cuboid, Ellipsoid, Field, Op};
use crate::{figure, Built, Cfg, Result};

const CROWN: f64 = 31.0;

/// Joints and the ground under the boots. The guard leans forward with his head dropped, so his hands sit at the waist.
fn stance(top: f64) -> (Joints, f64) {
    let s = 1.05;
    let g = top - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 1.5, 0.0),
        chest_rot: v(10.0, 0.0, 3.0),
        head_rot: v(30.0, 0.0, -10.0),
        ankle: Sides(v(-2.6, 3.0, za), v(2.4, 3.0, za)),
        toe: Sides(v(-0.6, -0.9, 0.0), v(0.6, -0.9, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-3.4, -5.0, top + 13.0), v(3.2, -5.4, top + 13.0)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.6), v(1.0, 0.2, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 1.5, top + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p.solve(), g)
}

/// Lance: butt on the ground beside the right boot, shaft through the right hand, leaf head at the top.
fn lance_ops(cfg: &Cfg, jt: &Joints, top: f64, s: f64) -> Vec<Op> {
    let ground = v(-5.8, -1.3, top);
    let d = (jt.hand[-1.0] - ground).unit();
    let tip = ground + d * ((top + 36.0 - ground[2]) / d[2]);
    vec![
        add(Cone(ground, tip - d * 2.6 * s, cfg.r_haft(0.42) * s, cfg.r_haft(0.4) * s), 0.05), // ash shaft
        add(Cone(ground, ground + d * 0.9 * s, cfg.r_haft(0.5) * s, cfg.tip(0.2) * s), 0.05), // iron butt
        add(Cone(tip - d * 2.4 * s, tip, 0.45 * s, cfg.tip(0.1) * s), 0.06),                 // leaf head
    ]
}

/// Round shield on the left arm: a disc held out to the side and a little forward, with a boss.
fn shield_ops(c: V3, s: f64) -> Vec<Op> {
    let n = v(1.0, -0.4, 0.0).unit(); // faces out to the guard's left and forward
    let a = n.cross(UP).unit();
    let m = M3([n, UP, a]); // rows: thin axis along the face normal, then up, then across the disc
    vec![
        add(Cuboid(c, v(0.45, 2.6, 2.6) * s, 0.25 * s, m), 0.1 * s), // planked disc with rounded rim
        add(Ellipsoid(c + n * 0.3 * s, v(0.45, 0.8, 0.8) * s, m), 0.1 * s), // central boss
    ]
}

/// Fur cap pulled down to the brows, over the top of the head, with the edge cut level across the forehead.
fn cap_ops(jt: &Joints, s: f64) -> Vec<Op> {
    let r = jt.rh;
    let p = |q: V3| jt.on_head(q);
    let cc = v(0.0, 0.45, 0.55);
    let skull = Ellipsoid(p(cc), v(2.2, 2.5, 2.25) * s, r);
    let (up, fwd) = (r * UP, r * v(0.0, -1.0, 0.0));
    let n = -(up - fwd * 0.6).unit();
    let p0 = p(v(0.0, -1.9, 0.35));
    vec![add(Inter(skull, Plane(p0, n), 0.05 * s), 0.1 * s)]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (seed, diam): (u64, f64) = (1854, 25.0);
    let (_, top, _) = base_dims(diam);
    let (jt, g) = stance(top);
    let s = jt.s;
    let (mut ops, mut det) = (pose::torso(&jt, 0.0, 1.06), Vec::new());
    ops.extend(bandit::torso_extra_ops(&jt));
    ops.extend(bandit::garment_ops(&jt, 1.04));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.22, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.06));
        let (b, d) = bandit::boot_ops(cfg, &jt, sx, g, 0.5, true, 0.16);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, true, 1.0, 0.0, true);
    ops.extend(hb);
    det.extend(hd);
    ops.extend(cap_ops(&jt, s));

    // Hands: the right on the lance, the left on the back of the shield.
    let lance = lance_ops(cfg, &jt, top, s);
    let shield_n = v(1.0, -0.4, 0.0).unit();
    let shield_c = jt.hand[1.0] + shield_n * 1.2 * s;
    let shield = shield_ops(shield_c, s);
    let lance_dir = (jt.hand[-1.0] - v(-5.8, -1.3, top)).unit();
    let mut hands = grip_ops(cfg, jt.hand[-1.0] + UP * 0.1 * s, lance_dir, v(1.0, 0.0, 0.0), 0.5 * s, s, 1.0, 245.0, true);
    hands.extend(grip_ops(cfg, jt.hand[1.0], -shield_n, UP, 0.5 * s, s, -1.0, 245.0, true));

    let boxes = [&ops[..], &det, &lance, &shield, &hands].map(ops_bounds);
    let lo = boxes.iter().map(|b| b.0).fold(V3::splat(f64::MAX), V3::min) - V3::splat(1.2);
    let hi = boxes.iter().map(|b| b.1).fold(V3::splat(f64::MIN), V3::max) + V3::splat(1.2);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(top - 1.0)), hi, cfg.vox(0.095));
    f.apply_each(&ops);
    cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 2.9 * s)]);
    f.apply_each(&det);
    bandit::garment_details(cfg, &mut f, &jt, true, 0);
    for part in [&lance, &shield, &hands] {
        f.apply_each(part);
    }
    f.floor(top - 0.6);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[f.to_solid()?])?, &[("crown", jt.crown[2] - top)])
}
