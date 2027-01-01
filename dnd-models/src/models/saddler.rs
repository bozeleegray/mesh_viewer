//! Saddler, Medium, 25 mm base: a human woman leaning over a saddle tree on a trestle, her right hand pulling a waxed
//! thread tight with an awl in it, her left hand holding the leather down. Sleeves pushed up, a thimble on her
//! thread finger, a leather apron over a wool skirt. Base: earth, the trestle, a stirrup hanging from the saddle,
//! hide rolls on the ground. Described in `detailed/saddler.py`.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{v, M3, UP, V3};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bandit, pose};
use crate::mesh::largest;
use crate::sdf::{add, smax, Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

/// How far the apron stands out over the skirt, and half its width.
const APRON: [f64; 2] = [0.45, 1.9];

/// Apron that lies on the front of the skirt (#2846), `long` mm down from the waist.
fn apron(skirt: Cone, waist: V3, long: f64) -> impl Prim {
    let [thick, half] = APRON;
    let sheet = move |p: V3| {
        let q = p - waist;
        let edge = (q[0].abs() - half).max(q[2]).max(-long - q[2]).max(q[1]);
        smax(skirt.at(p) - thick, edge, 0.15)
    };
    Func(sheet, waist + v(-half, -6.0, -long), waist + v(half, 0.0, 0.0))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1847;
    let diam = 25.0;
    let (_, h0, r_top) = base_dims(diam);
    let h = cfg.vox(0.087);
    let g = h0 - 0.15;
    let za = g + 1.35;
    let pose = Pose {
        scale: 0.98,
        pelvis: v(0.0, 1.2, h0 + 13.0),
        pelvis_rot: v(6.0, 0.0, 0.0),
        chest_rot: v(16.0, 0.0, 0.0),
        head_rot: v(20.0, 0.0, -6.0),
        span_mul: 0.94,
        head_scale: 1.0,
        leg_mul: 1.0,
        arm_mul: 1.0,
        ankle: Sides(v(-2.2, 0.6, za), v(2.2, 0.6, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-3.0, -6.2, h0 + 11.8), v(3.2, -6.8, h0 + 13.2)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.5), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, -0.2, 0.9));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, true));
        ops.extend(pose::leg(&jt, sx, 1.0));
        let (b, d) = pose::boot_ops(&jt, sx, false, 0.62, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, true, 0.9, 0.2, false);
    ops.extend(hb);
    det.extend(hd);
    let p = |q: V3| jt.on_head(q);
    // awl in the right fist, thread running from it; left hand open over the leather
    let (hr, hl) = (jt.hand[-1.0], jt.hand[1.0]);
    let awl = v(0.2, 0.9, 0.3).unit();
    let (fb, fd) = pose::fist(cfg, hr, awl, v(-0.4, 0.0, 1.0), s);
    ops.extend(fb);
    det.extend(fd);
    ops.push(add(Cone(hr + awl * 0.6, hr + awl * 3.6, cfg.r_feature(0.42), cfg.r_feature(0.22)), 0.06)); // awl
    let (fb, fd) = pose::fist(cfg, hl, UP, v(1.0, 0.0, 0.0), s);
    ops.extend(fb);
    det.extend(fd);
    // thimble on the thread finger
    ops.push(add(Ring(hr + v(0.0, -0.4, 0.0), v(0.0, 1.0, 0.0), 0.5 * s, cfg.r_feature(0.3)), 0.05));
    let mut f = Field::new(v(-r_top, -r_top, h0 - 0.7), v(r_top, r_top, h0 + 25.0), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // hair in a bun at the nape
    let rh = jt.rh;
    f.add(Ellipsoid(p(v(0.0, 1.2, 0.4)), v(2.25, 2.4, 2.25) * jt.hs, rh), 0.3);
    f.add(Sphere(p(v(0.0, 3.4, -1.6)), 1.5 * jt.hs), 0.25);
    // wool skirt to the calves, flaring a little at the hem
    let pel = jt.pelvis;
    let skirt = Cone(pel + v(0.0, 0.2, -0.6), v(0.0, 1.0, g + 6.0), 2.8 * s, 3.6);
    f.add(skirt, 0.4);
    // leather apron over the front of the skirt, tied at the waist
    f.add(apron(skirt, pel, 6.4 * s), 0.1);
    f.floor(h0 - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - h0;
    let m_fig = largest(f.to_solid()?);
    // the trestle and the saddle on it: two splayed legs, a crossbar, a saddle tree with a pommel and a cantle
    let mut gops = Vec::new();
    let zt = h0 + 8.0;
    for sx in [-1.0, 1.0] {
        let foot = v(sx * 3.2, -9.4, h0 - 0.2);
        let top = v(sx * 0.9, -7.4, zt);
        gops.push(add(Cone(foot, top, cfg.r_feature(0.45), cfg.r_feature(0.5)), 0.2));
    }
    gops.push(add(Cuboid(v(0.0, -7.4, zt), v(3.0, 0.5, 0.5), 0.1, M3::ID), 0.15));
    gops.push(add(Ellipsoid(v(0.0, -7.2, zt + 1.4), v(2.9, 1.7, 0.7), M3::ID), 0.15)); // saddle seat
    gops.push(add(Cone(v(0.0, -7.2, zt + 1.7), v(0.0, -8.3, zt + 3.3), 0.7, 0.45), 0.1)); // pommel
    gops.push(add(Cone(v(0.0, -6.0, zt + 1.7), v(0.0, -5.6, zt + 3.0), 0.7, 0.5), 0.1)); // cantle
    // stirrup hanging from the near side
    let st: Vec<V3> = vec![v(-2.4, -7.2, zt + 1.3), v(-3.2, -7.1, zt - 0.2), v(-3.2, -7.6, zt - 2.6)];
    gops.push(add(Tube::new(&st, &[cfg.r_feature(0.28); 3], false), 0.05));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h0 - 0.6);
    ground.within(r_top - 0.3);
    let trestle = ground.to_solid()?;
    figure(on_base(cfg, diam, Style::Earth, seed, &[trestle, m_fig])?, &[("head_top", head_top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the waist to its lower edge and from side to side, the apron covers the skirt, which flares toward the hem.
    #[test]
    fn apron_lies_on_the_skirt() {
        let waist = v(0.0, 1.2, 13.0);
        let skirt = Cone(waist + v(0.0, 0.2, -0.6), v(0.0, 1.0, 5.85), 2.74, 3.6);
        let apron = apron(skirt, waist, 6.3);
        for z in [6.9, 8.0, 9.6, 11.2, 12.7] {
            for x in [-1.7, 0.0, 1.7] {
                // the front of the skirt: from before her toward her
                let y = (0..8000).map(|i| -6.0 + 0.001 * i as f64).find(|y| skirt.at(v(x, *y, z)) < 0.0).expect("the skirt is there");
                assert!(apron.at(v(x, y - 0.3, z)) < 0.0 && apron.at(v(x, y + 0.3, z)) < 0.0, "{x} {z}: front of the skirt at {y:.2}");
            }
        }
    }
}
