//! Duergar, Medium, 25 mm base: a grim, gaunt gray dwarf of the deep tunnels advancing out of a mine shaft, a heavy
//! war pick raised over its right shoulder and a spiked iron shield on its left arm, clad in scale mail and a spiked
//! iron skullcap, its long beard bound in iron rings and its sunken eyes glaring from under a heavy brow.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{rot, v, Pair, M3, UP, V3};
use crate::kits::human::Pose;
use crate::kits::{bandit, dwarf, human, props};
use crate::mesh::largest;
use crate::noise::crust;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const CROWN: f64 = 21.5;
pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1637;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.085);
    let g = hh - 0.15;
    let za = g + 1.35;
    let mut p = Pose {
        head_scale: 1.16,
        torso_mul: 0.84,
        leg_mul: 0.58,
        arm_mul: 0.8,
        span_mul: 1.22,
        pelvis_rot: v(-4.0, 0.0, 12.0),
        chest_rot: v(6.0, 0.0, 8.0),
        head_rot: v(-6.0, 0.0, -10.0),
        ankle: Pair([v(-2.6, -2.6, za), v(2.6, 2.2, za)]),
        toe: Pair([v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        hand: Pair([v(-4.2, 0.6, hh + CROWN - 2.4), v(4.6, -2.6, hh + CROWN - 9.0)]),
        elbow_pole: Pair([v(-1.0, 0.3, -0.4), v(1.0, 0.2, -0.6)]),
        ..Pose::default()
    };
    let j0 = human::solve_pose(&p);
    p.pelvis = v(0.0, 0.0, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let jt = human::solve_pose(&p);
    let (s, hs, rc, rp) = (jt.s, jt.hs, jt.rc, jt.rp);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(human::torso_ops(&jt, 0.0, 1.15));
    ops.push(add(Ellipsoid(jt.chest + rc * (v(0.0, -0.9, 0.3) * s), v(3.6, 1.6, 2.8) * s, rc), 1.2));
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.2, true));
        ops.extend(human::leg_ops(&jt, sx, 1.15));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let fc = v(an[0], an[1], g + 0.55) + tf * 0.7;
        ops.push(add(Cone(an, fc, 0.85, 0.8), 0.3));
        // metal foot
        ops.push(add(Ellipsoid(fc + tf * 0.5, v(1.0, 1.55, 0.6), M3([tf.cross(UP), tf, UP])), 0.2));
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.15, 0.6, true);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    det.extend(dwarf::dwarf_face_ops(cfg, &jt));
    det.extend(dwarf::skull_cap(cfg, &jt));
    // fists: the right (-1) on the pick haft, the left (+1) gripping the shield straps
    let (hand_r, hand_l) = (jt.hand[-1.0], jt.hand[1.0]);
    let hax = v(-0.6, 0.45, 0.7).unit(); // haft runs up, back and out over the right shoulder
    let (fb, fd) = human::fist_ops(cfg, hand_r, hax, v(-0.8, 0.1, 0.3), s * 1.05);
    ops.extend(fb);
    det.extend(fd);
    let (fb, fd) = human::fist_ops(cfg, hand_l, v(0.0, 0.2, 1.0), v(1.0, 0.0, 0.0), s * 1.05);
    ops.extend(fb);
    det.extend(fd);
    // war pick
    let butt = hand_r - hax * 2.2;
    let top = hand_r + hax * 7.6;
    let rh = cfg.r_haft(0.48);
    ops.push(add(Cone(butt, top, rh, rh), 0.0));
    let mut hd_ax = hax.cross(v(1.0, 0.0, 0.0)).unit(); // striking direction: forward
    if hd_ax[1] > 0.0 {
        hd_ax = -hd_ax;
    }
    let rhm = M3([hd_ax.cross(hax), hd_ax, hax]);
    let hc = top - hax * 0.4;
    ops.push(add(Cuboid(hc, v(0.7, 0.8, 0.9), 0.15, rhm), 0.1)); // socket
    let p1 = hc + hd_ax * 1.6 - hax * 0.2;
    ops.push(add(Cone(hc + hd_ax * 0.4, p1, 0.6, 0.45), 0.1)); // curved, downswept pick spike
    ops.push(add(Cone(p1, p1 + hd_ax * 1.4 - hax * 1.0, 0.45, cfg.r_feature(0.26)), 0.08));
    // hammer back
    ops.push(add(Cuboid(hc - hd_ax * 0.9, v(0.6, 0.6, 0.6), 0.1, rhm), 0.08));
    // field
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + CROWN + 6.5), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    dwarf::wide_belt(cfg, &mut f, &jt);
    // scale-mail coat: a solid coat to the knees, shingled with rows of flat scales
    f.add(Cone(jt.pelvis + rp * v(0.0, 0.0, 3.6) * s, jt.pelvis + rp * v(0.0, 0.0, -2.0) * s, 3.2 * s, 3.4 * s), 0.5);
    let pel = jt.pelvis;
    let upp = rp * UP;
    for row in 0..7 {
        let z = 6.0 - 1.0 * (row as f64);
        for j in 0..12 {
            let a = 2.0 * PI * (j as f64 + 0.5 * ((row % 2) as f64)) / 12.0;
            let d = rp * v(a.sin(), -a.cos(), 0.0);
            let c = pel + upp * z * s + d * (3.35 + 0.06 * (3.0 - row as f64).max(0.0) + 0.06 * (row as f64 - 5.0).max(0.0)) * s;
            f.add(Ellipsoid(c, v(0.8, 0.32, 0.68) * s, M3([upp.cross(d).unit(), d, upp]) * rot(-12.0, 0.0, 0.0)), 0.1);
        }
    }
    // round bronze shield on the left forearm
    let (el, wr) = (jt.elbow[1.0], jt.wrist[1.0]);
    let sc = el + (wr - el) * 0.55 + v(0.6, -1.0, 0.05).unit() * 1.2;
    let snrm = v(0.6, -1.0, 0.05).unit();
    props::shield(cfg, &mut f, sc, snrm, UP, seed);
    // iron spike on the boss
    f.add(Cone(sc + snrm * 1.4, sc + snrm * 3.0, 0.6, cfg.r_feature(0.26)), 0.08);
    // long beard bound into an iron-ringed braid; three spikes on the skullcap
    let rh0 = jt.rh;
    dwarf::beard_mass(&mut f, &jt, seed);
    let pts = [pp(v(0.0, -2.0, -3.6)), pp(v(0.1, -2.1, -4.6)), pp(v(0.2, -2.0, -5.6)), pp(v(0.25, -1.8, -6.4))];
    dwarf::braid(cfg, &mut f, &pts, 0.42 * hs, rh0 * v(0.0, -1.0, 0.0), &[0.35, 0.75]);
    for j in [-1.0, 0.0, 1.0] {
        let q = pp(v(j * 1.0, 0.3, 2.7 - 0.4 * j.abs()));
        let d = rh0 * v(j * 0.5, 0.1, 1.0).unit();
        f.add(Cone(q, q + d * 1.4 * hs, 0.42, cfg.r_feature(0.24)), 0.08);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // mine floor: rail sleepers and a rail, a pick-marked rock face, ore chunks
    let rock = crust(seed + 2, 0.2, 0.08, 1.3);
    let mut gops = Vec::new();
    // sleepers
    for j in 0..4 {
        let y = -9.0 + 2.6 * (j as f64);
        gops.push(add(Cuboid(v(7.4, y, hh + 0.3), v(2.6, 0.55, 0.3), 0.08, M3::ID), 0.05));
    }
    // rails
    for x in [6.0, 8.8] {
        gops.push(add(Cuboid(v(x, -5.2, hh + 0.75), v(0.25, 4.8, 0.25), 0.05, M3::ID), 0.05));
    }
    // rock face
    gops.push(add(Displace(Ellipsoid(v(-5.8, 5.8, hh + 1.4), v(3.6, 2.4, 2.8), rot(0.0, 0.0, 40.0)), rock.clone(), 0.3), 0.3));
    // pick marks
    for j in 0..5 {
        let q = v(-4.6 + 0.5 * (j as f64), 3.6 + 0.4 * (j as f64), hh + 1.6 + 0.4 * ((j % 2) as f64));
        gops.push(sub(rod(q, q + v(0.6, -0.6, -0.4), 0.22), 0.04));
    }
    for c in [(-8.6, -3.0), (-2.0, -9.4), (3.4, 9.0)] {
        gops.push(add(Displace(Ellipsoid(v(c.0, c.1, hh + 0.4), v(0.9, 0.7, 0.6), M3::ID), rock.clone(), 0.2), 0.1));
        // ore chunks
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
