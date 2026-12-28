//! Cyclops Sentry, Huge, on the 50 mm Large base (#1053): a one-eyed giant on guard, its weight on a knobbed
//! club planted at its right side, the left hand open at its hip, a hide loincloth and a leather belt with iron rings.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{UP, V3, basis, frame, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{ogre, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1053;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let zz = |z: f64| hh + z;
    // the right hand (x < 0) grips the club; the left hangs open at the hip
    let club_c = v(-8.8, -8.2, zz(23.0));
    let tip = v(-9.9, -15.5, zz(1.6));
    let ca = (tip - club_c).unit();
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.0, 0.6, zz(19.2)),
        chest_rot: v(4.0, 0.0, 3.0),
        head_rot: v(-6.0, 0.0, 0.0),
        head_scale: 1.04,
        span_mul: 1.24,
        arm_mul: 1.17,
        leg_mul: 0.86,
        torso_mul: 1.08,
        ankle: Sides(v(-6.6, 1.0, zz(2.9)), v(6.6, 1.0, zz(2.9))),
        knee_pole: Sides(v(-0.7, -1.0, 0.0), v(0.7, -1.0, 0.0)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(club_c, v(9.0, -4.0, zz(17.5))),
        elbow_pole: Sides(v(-1.0, 0.25, -0.75), v(1.0, 0.4, -0.7)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rp, rhh) = (jt.s, jt.hs, jt.rp, jt.rh);
    let p = |q: V3| jt.on_head(q);

    // body: a heavy trunk with a full belly, long arms and legs on the human kit
    let mut ops = pose::torso(&jt, 1.4, 1.25);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, true));
        ops.extend(pose::leg(&jt, sx, 1.0));
        let (bb, bd) = pose::boot_ops(&jt, sx, false, 0.22, hh);
        ops.extend(bb);
        det.extend(bd);
    }
    // head: the cranium, cheeks and jaw from the human kit (its eyes are replaced by the one below)
    let (hb, _hd) = pose::head(cfg, &jt, false, false, 1.12, false);
    ops.extend(hb);
    // heavy brow ridge running across the whole forehead above the single eye
    ops.push(add(Ellipsoid(p(v(0.0, -2.35, 0.95)), v(2.2, 0.95, 0.7) * hs, rhh), 0.6));
    // mouth and jaw: a broad lower jaw with a thick lower lip
    ops.push(add(Ellipsoid(p(v(0.0, -1.9, -1.6)), v(1.9, 1.2, 0.9) * hs, rhh), 0.5));
    // the club, gripped in the right hand: a haft tapering toward the knobbed head, iron spikes round it
    let wr = jt.wrist[-1.0];
    let rh_club = cfg.r_haft(1.3);
    ops.extend(ogre::grip(cfg, club_c, ca, wr - club_c, rh_club, Some(wr), 1.0));
    ops.push(add(Cone(club_c - ca * 5.0, tip - ca * 2.5, rh_club * 1.05, rh_club), 0.1));
    ops.push(add(Ellipsoid(tip, v(2.5, 2.5, 3.4), basis(ca, UP)), 0.4));
    let (cu, cv, _) = frame(ca, UP);
    for k in 0..4 {
        let a = k as f64 * PI / 2.0 + 0.4;
        let d = cu * a.cos() + cv * a.sin();
        let base = tip + d * 1.6;
        ops.push(add(Cone(base, base + d * 2.6, cfg.tip(0.45), cfg.tip(0.12)), 0.1));
    }
    // the left hand, open at the hip with the palm turned in
    ops.extend(pose::open_hand(cfg, jt.hand[1.0], v(0.0, 0.0, -1.0), v(-1.0, 0.0, 0.0), s, 0.5));

    // details: the single eye in its socket, iris, nose, lower lip and mouth line
    det.push(sub(Sphere(p(v(0.0, -2.22, 0.02)), 0.95 * hs), 0.12)); // eye socket
    det.push(add(Sphere(p(v(0.0, -2.0, 0.05)), 0.8 * hs), 0.05)); // eyeball
    det.push(add(Sphere(p(v(0.0, -2.72, 0.05)), 0.38 * hs), 0.03)); // iris
    det.push(add(Cone(p(v(0.0, -2.1, 0.1)), p(v(0.0, -2.6, -0.7)), 0.24 * hs, 0.33 * hs), 0.18)); // nose
    det.push(add(Ellipsoid(p(v(0.0, -2.4, -1.6)), v(0.9, 0.22, 0.18) * hs, rhh), 0.1)); // lower lip
    det.push(sub(Cone(p(v(-1.1, -2.36, -1.5)), p(v(1.1, -2.36, -1.5)), 0.1 * hs, 0.1 * hs), 0.06)); // mouth line

    // the trunk, in one field with its details
    let mut f = Field::new(v(-rr - 0.5, -rr - 0.5, hh - 0.7), v(rr + 0.5, rr + 0.5, zz(44.0)), cfg.vox(0.165));
    f.apply_ops(&ops);
    let n_a = Noise3::new(1.3, seed);
    f.ripple(0.5, |q| 0.035 * n_a.at(q)); // faint skin texture
    f.apply_each(&det);

    // belt with iron rings, and a hide loincloth hanging from it
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.6) * s);
    let mut belt = vec![add(Ring(wc, UP, 4.4, cfg.r_feature(0.6)), 0.2)];
    for k in 0..3 {
        let a = -0.8 + k as f64 * 0.8;
        let c = wc + rp * v(a * 2.4, -4.4, -0.2);
        belt.push(add(Ring(c, rp * v(0.0, -1.0, 0.0), 0.9, cfg.r_feature(0.22)), 0.05)); // iron rings, facing out
    }
    f.apply_ops(&belt);
    for x in [-1.6, 0.0, 1.6] {
        let c = wc + rp * v(x * s, -3.6 * s, -2.6 * s);
        f.add(Cuboid(c, v(1.1 * s, 0.25 * s, 2.5 * s), 0.12, rp), 0.1);
    }

    // trim the body to the base footprint and flatten the soles
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let m_fig = largest(f.to_solid()?);
    let crown = jt.crown[2] - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_fig), &[("crown", crown)])
}
