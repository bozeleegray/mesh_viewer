//! Jackalwere (hybrid form), Medium, 25 mm base: a lean, jackal-headed shapechanger prowling through desert ruins,
//! scimitar drawn low and back in the right hand, the clawed left hand reaching out, its long muzzle lifted to scent
//! the wind and its tall ears pricked.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::pose::{Pose, Sides};
use crate::kits::limbs::FlatCone;
use crate::kits::{claws, pose};
use crate::mesh::largest;
use crate::noise::{crust, Noise3};
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2917;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.08);
    let zz = |z: f64| hh + z;
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 1.2, zz(10.6)),
        pelvis_rot: v(14.0, 0.0, -10.0),
        chest_rot: v(24.0, 0.0, -16.0),
        head_rot: v(-20.0, 0.0, 14.0),
        span_mul: 1.0,
        head_scale: 0.9,
        arm_mul: 1.1,
        leg_mul: 1.02,
        ankle: Sides(v(-2.2, 4.0, zz(2.0)), v(2.4, -2.8, zz(1.6))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-5.4, 3.0, zz(11.8)), v(3.4, -6.4, zz(16.6))),
        elbow_pole: Sides(v(-0.8, 0.6, -0.4), v(1.0, 0.2, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let fur = Noise3::new(1.6, seed);
    let mut ops = pose::torso(&jt, -0.3, 1.0);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.95, true));
        ops.extend(pose::leg(&jt, sx, 0.98));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let ball = v(an[0], an[1], zz(0.5)) + tf * 1.8;
        ops.push(add(Cone(an, ball, 0.7, 0.62), 0.25)); // long digitigrade foot
        for a in [-22.0, -7.0, 8.0, 22.0] {
            let d = rot(0.0, 0.0, a) * tf;
            ops.push(add(Cone(ball, ball + d * 0.9 + v(0.0, 0.0, -0.1), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.1));
            // toes
        }
    }
    // jackal head
    let (c, rh, hs) = (jt.head, jt.rh, jt.hs);
    let pp = |q: V3| c + rh * (q * hs);
    let e = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    ops.extend([
        add(e(v(0.0, 0.5, 0.2), v(1.8, 2.2, 1.9)), 0.0),                                      // cranium
        add(Cone(pp(v(0.0, -1.0, -0.2)), pp(v(0.0, -4.6, -0.7)), 1.25 * hs, 0.55 * hs), 0.6), // muzzle
        // lower jaw; deeper on FDM, as the mouth line is cut out of its top
        add(Cone(pp(v(0.0, -1.0, -1.1)), pp(v(0.0, -4.0, cfg.pick(-1.4, -1.7))), 0.95 * hs, cfg.pick(0.4, 0.7) * hs), 0.4),
        add(Cone(pp(v(0.0, 0.6, -1.4)), jt.neck, 1.4 * hs, 1.9 * s), 0.6),                    // throat
    ]);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(30.0)), h);
    f.apply_ops(&ops);
    f.ripple(0.4, |p| 0.07 * fur.at(p)); // short fur
    f.sub(Ellipsoid(pp(v(0.0, -3.0, -0.95)), v(0.5, 1.7, 0.22) * hs, rh), 0.06); // parted mouth line
    f.add(e(v(0.0, -4.65, -0.5), v(0.45, 0.4, 0.35)), 0.08); // nose pad
    for sx in [-1.0, 1.0] {
        // fangs
        f.add(Cone(pp(v(sx * 0.35, -3.6, -0.95)), pp(v(sx * 0.33, -3.65, -1.35)), cfg.r_feature(0.28), cfg.r_feature(0.2)), 0.03);
        f.sub(Ellipsoid(pp(v(sx * 0.75, -1.55, 0.3)), v(0.42, 0.3, 0.24) * hs, rh), 0.06); // eye socket
                                                                                           // eye
        f.add(Sphere(pp(v(sx * 0.72, -1.45, 0.28)), 0.26 * hs), 0.03);
        // brow
        f.add(Cone(pp(v(sx * 0.25, -1.9, 0.62)), pp(v(sx * 1.15, -1.3, 0.75)), cfg.r_feature(0.28), cfg.r_feature(0.24)), 0.1);
        let b0 = pp(v(sx * 0.95, 0.6, 1.5));
        let tip = pp(v(sx * 1.5, 1.1, 4.8));
        let opening = rh * v(sx * 0.25, -1.0, 0.1).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.7, 1.25);
        f.add(FlatCone::new(b0, tip, 0.95, cfg.r_feature(0.18), t, side).rounded(0.3 * t), 0.25); // tall ear
        let cut = opening * (t * 0.5 + cfg.pick(0.1, 0.15)); // leaves 1.1 mm of the ear behind it on FDM
        f.sub(FlatCone::new(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.8 + cut, 0.6, 0.12, 0.6, side), 0.12);
    }
    // ruff at the throat
    for j in 0..7 {
        let a = ((-60 + 20 * j) as f64).to_radians();
        let q = pp(v(a.sin() * 1.5, -0.5 - a.cos() * 0.3, -1.8));
        f.add(Cone(q, q + rh * v(a.sin() * 0.3, -0.4, -0.9), 0.45, cfg.r_feature(0.22)), 0.12);
    }
    // hands: scimitar fist (right), clawed reaching hand (left)
    let hr = jt.hand[-1.0];
    let gax = v(-0.3, 0.85, -0.4).unit(); // grip axis toward the blade
    let (fb, fd) = pose::fist(cfg, hr, gax, v(-1.0, 0.0, 0.2), s);
    for part in [fb, fd] {
        f.apply_each(&part);
    }
    let g0 = hr - gax * 1.4;
    f.add(Cone(g0, hr + gax * 0.9, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.05); // grip
    f.add(Sphere(g0 - gax * 0.2, 0.55), 0.05); // pommel
    let side_b = gax.cross(UP).unit();
    f.add(Cuboid(hr + gax * 1.0, v(1.2, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.12, M3([side_b, gax.cross(side_b), gax])), 0.05); // guard
    let curve_n = side_b.cross(gax).unit(); // the blade curves toward its back edge
    let blade = linspace(0.0, 1.0, 9).map(|t| hr + gax * 1.2 + gax * (7.0 * t) + curve_n * (1.6 * t * t)).collect::<Vec<_>>();
    let bw = [0.62, 0.66, 0.7, 0.72, 0.72, 0.68, 0.58, 0.42, cfg.r_feature(0.24)];
    for i in 0..8 {
        let dd = (blade[i + 1] - blade[i]).unit();
        let m = M3([dd.cross(side_b).unit(), side_b, dd]);
        let l = (blade[i + 1] - blade[i]).len();
        f.add(Cuboid((blade[i] + blade[i + 1]) / 2.0, v((bw[i] + bw[i + 1]) / 2.0, cfg.pick(0.3, 0.52), l / 2.0 + 0.05), 0.08, m), 0.03);
    }
    let mut ho = Vec::new();
    claws::hand(cfg, &mut ho, jt.wrist[1.0], (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.2, -1.0), 1.0, 24.0, 32.0, 1.0, 18.0);
    f.apply_each(&ho);
    // kilt, sash, beaded collar
    let pel = jt.pelvis;
    let upp = rp * UP;
    // pleated kilt from flat pleat panels; on FDM thick enough that the valleys between them are not thin either
    for j in 0..16 {
        let a = 2.0 * PI * (j as f64) / 16.0;
        let d = rp * v(a.cos(), a.sin(), 0.0);
        let top = pel + upp * 0.4 + d * 2.45 * s;
        let bot = pel - upp * 3.0 + d * 3.0 * s;
        f.add(Cone(top, bot, cfg.pick(0.5, 0.66), cfg.pick(0.42, 0.74)), 0.25);
    }
    f.add(Ring(pel + upp * 0.6, upp.unit(), 2.55 * s, cfg.r_feature(0.42)), 0.15); // sash
    let nk = jt.neck;
    let upc = rc * UP;
    for ring in [1.7, 2.2] {
        // beaded collar rows
        f.add(Ring(nk - upc * (0.6 + (ring - 1.7) * 0.7), upc.unit(), ring * s, cfg.r_feature(0.32)), 0.1);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = pp(v(0.0, 0.5, 2.1))[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // desert ruin: toppled obelisk block with glyph bands, a half-buried urn, sand ripples
    let stone = crust(seed + 2, 0.12, 0.06, 1.3);
    let mut gops = Vec::new();
    let ob = v(-6.4, -5.0, hh + 1.3);
    let mo = rot(0.0, 4.0, 35.0);
    gops.push(add(Displace(Cuboid(ob, v(3.4, 1.4, 1.4), 0.2, mo), stone.clone(), 0.2), 0.1));
    for xx in [-2.2, -0.4, 1.4] {
        gops.push(sub(Cuboid(ob + mo * v(xx, 0.0, 1.42), v(0.5, 1.0, 0.12), 0.05, mo), 0.04));
        // glyph cuts
    }
    // broken end
    gops.push(add(Displace(Cuboid(ob + mo * v(3.6, 0.0, 0.0), v(0.6, 1.2, 1.2), 0.1, mo * rot(0.0, 25.0, 0.0)), stone.clone(), 0.25), 0.1));
    let uc = v(6.8, 4.6, hh);
    gops.push(add(Ellipsoid(uc + v(0.0, 0.0, 0.8), v(1.6, 1.6, 1.8), M3::ID), 0.1)); // urn body
    gops.push(add(Cone(uc + v(0.0, 0.0, 2.3), uc + v(0.0, 0.0, 3.0), cfg.pick(1.05, 1.4), cfg.pick(1.22, 1.55)), 0.1)); // neck
    gops.push(sub(Cone(uc + v(0.0, 0.0, 2.6), uc + v(0.0, 0.0, 3.6), 0.42, cfg.pick(0.55, 0.45)), 0.05)); // mouth
    gops.push(sub(Cuboid(uc + v(0.0, 0.0, 4.4), v(1.6, 1.6, 1.0), 0.05, M3::ID), 0.05)); // flat rim
    for j in 0..4 {
        let y = -8.0 + 4.2 * (j as f64);
        gops.push(add(Ellipsoid(v(3.0, y, hh - 0.1), v(6.0, 0.6, 0.3), rot(0.0, 0.0, 15.0)), 0.3));
        // sand ripples
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Earth, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
