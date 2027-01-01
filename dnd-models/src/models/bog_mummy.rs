//! Bog Mummy, Medium, 25 mm base: an ancient sacrifice preserved in the peat, risen waist-deep from a
//! black bog pool, its leathery, flattened, shrivelled body stained dark, a braided leather noose still knotted
//! round its neck, a pointed sheepskin cap on its head, reaching out with long, tanned fingers.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{claws, pose};
use crate::mesh::largest;
use crate::noise::{Noise3, crust};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 361;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.08);
    let mut rng = Rng::new(seed);
    let ww = hh + 1.2;
    let zz = |z: f64| ww + z;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(22.0)), h);
    let wn = Noise3::new(0.6, seed + 7);
    // bog pool
    f.add(
        Displace(
            Cuboid(v(0.0, 0.0, (hh - 0.6 + ww) / 2.0), v(r_top, r_top, (ww - hh + 0.6) / 2.0), 0.2, M3::ID),
            move |p: V3| 0.05 * wn.at(p),
            0.08,
        ),
        0.0,
    );
    let pose = Pose {
        scale: 0.9,
        pelvis: v(0.0, 1.0, zz(0.6)),
        pelvis_rot: v(14.0, 0.0, 6.0),
        chest_rot: v(22.0, 0.0, 10.0),
        head_rot: v(6.0, 0.0, -16.0),
        span_mul: 0.88,
        head_scale: 0.92,
        arm_mul: 1.15,
        ankle: Sides(v(-1.6, 1.0, hh - 8.0), v(1.6, 1.0, hh - 8.0)),
        hand: Sides(v(-3.6, -6.4, zz(9.4)), v(4.0, -4.6, zz(6.6))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.6), v(1.0, 0.2, -0.8)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc) = (jt.s, jt.rc);
    let mut ops = pose::torso(&jt, -1.0, 0.85);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.78, true));
    }
    let (hb, hd) = pose::head(cfg, &jt, true, false, 0.9, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    // wrinkled leather skin
    let leather = crust(seed, 0.14, 0.06, 0.5);
    f.map(|p, d| if d.abs() < 0.35 && (p[2] > ww + 0.3) { d + leather(p) } else { d });
    // ribs showing
    let chest = jt.chest;
    let (upc, fwd_c, sdc) = (rc * v(0.0, 0.0, 1.0), rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    for i in 0..4 {
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for a in linspace(0.2, 1.3, 5) {
                let d = (sdc * sx * a.sin() + fwd_c * a.cos()).unit();
                if let Some(tp) = f.surface_point(chest + upc * (0.9 - 0.6 * i as f64), d, 5.0) {
                    pts.push(tp - d * 0.06);
                }
            }
            if pts.len() >= 3 {
                f.add(Tube::new(&pts, &vec![cfg.r_feature(0.28); pts.len()], false), 0.08);
            }
        }
    }
    // shrunken face, hair strands, sheepskin cap
    let (rh, hs) = (jt.rh, jt.hs);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(pp(v(sx * 1.0, -1.6, -0.9)), v(0.35, 0.5, 0.6) * hs, rh), 0.12); // hollow cheeks
        f.add(Ellipsoid(pp(v(sx * 0.6, -2.05, 0.0)), v(0.32, 0.12, 0.08) * hs, rh), 0.04); // closed lids
    }
    f.sub(Cuboid(pp(v(0.0, -2.25, -1.5)), v(0.55, 0.3, 0.1) * hs, 0.04, rh), 0.04); // lips drawn back
    let cap = vec![pp(v(0.0, 0.2, 1.4)), pp(v(0.1, 0.6, 2.6)), pp(v(0.3, 1.1, 3.4))];
    f.add(Tube::new(&cap, &[2.1 * hs, 1.3 * hs, cfg.r_feature(0.36)], false), 0.25); // pointed sheepskin cap
    f.add(Ring(pp(v(0.0, 0.1, 1.2)), (rh * v(0.0, 0.0, 1.0)).unit(), 2.05 * hs, cfg.r_feature(0.36)), 0.08); // rolled edge
    for sx in [-1.0, 1.0] {
        // chin strap
        f.add(Cone(pp(v(sx * 1.9, -0.2, 0.9)), pp(v(sx * 1.2, -1.2, -2.2)), cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.03);
    }
    // braided noose round the neck with a trailing end
    let nk = jt.neck - upc * 0.1;
    for kk in 0..2 {
        let ring = linspace(0.0, 2.0 * PI, 22)
            .map(|t| {
                nk + (sdc * t.cos() + fwd_c * t.sin()) * (1.2 * s + 0.12 * (3.0 * t + kk as f64 * PI).cos())
                    + upc * (0.12 + 0.5 * kk as f64) * (3.0 * t + kk as f64 * PI).sin()
            })
            .collect::<Vec<_>>();
        // two-strand braid, thick enough to read at arm's length
        f.add(Tube::new(&ring, &vec![cfg.r_feature(0.34); ring.len()], false), 0.04);
    }
    let kn = nk + sdc * 1.1 + fwd_c * 0.6;
    f.add(Sphere(kn, 0.5), 0.05); // slip knot
    // trailing end
    f.add(
        Tube::new(
            &[kn, kn + v(0.3, -0.3, -1.6), kn + v(0.4, -0.2, -3.2)],
            &[cfg.r_feature(0.34), cfg.r_feature(0.32), cfg.r_feature(0.3)],
            false,
        ),
        0.04,
    );
    // long fingers
    for sx in [-1.0, 1.0] {
        let mut ho = Vec::new();
        claws::hand(
            cfg,
            &mut ho,
            jt.wrist[sx],
            (jt.hand[sx] - jt.elbow[sx]).unit(),
            v(0.0, 0.0, -1.0),
            1.0,
            24.0,
            30.0,
            0.6,
            18.0,
        );
        f.apply_each(&ho);
    }
    for r in [3.6, 5.0] {
        f.add(Ring(v(0.0, 0.8, ww + 0.05), UP, r, cfg.r_feature(0.22)), 0.08);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // sedge tussocks, a cut peat bank, a bog-oak root
    let mut gops = Vec::new();
    let peat = crust(seed + 2, 0.15, 0.1, 0.8);
    gops.push(add(Displace(Cuboid(v(0.0, 9.6, ww + 0.6), v(9.0, 1.6, 1.2), 0.3, M3::ID), peat, 0.2), 0.2)); // peat bank
    for c in [[-7.4, -4.6], [7.0, -5.6], [-8.0, 3.0]] {
        let b = v(c[0], c[1], ww - 0.2);
        gops.push(add(Ellipsoid(b + v(0.0, 0.0, 0.3), v(1.2, 1.2, 0.6), M3::ID), 0.2));
        for kk in 0..9 {
            let a = 2.0 * PI * kk as f64 / 9.0;
            let d = v(a.cos() * 0.5, a.sin() * 0.5, 1.0);
            // sedge blades
            gops.push(add(Cone(b + v(0.0, 0.0, 0.4), b + d * rng.uniform(2.4, 3.6), 0.3, cfg.r_feature(0.22)), 0.04));
        }
    }
    let rt = v(6.4, 4.0, ww + 0.3);
    // bog-oak root
    gops.push(add(
        Tube::new(&[rt, rt + v(1.4, 1.0, 0.8), rt + v(2.6, 0.4, 1.8), rt + v(3.2, -0.6, 2.2)], &[0.8, 0.6, cfg.pick(0.45, 0.5), cfg.pick(0.35, 0.5)], false),
        0.1,
    ));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
