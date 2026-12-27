//! Drider, Large, 50 mm base: a cursed elf fused at the waist to the body of a giant spider, rearing up on its eight
//! legs over a web-strung cavern floor. The upper body is lean and armoured, a curved blade drawn back in the right
//! hand, a ball of shadow-fire raised in the left. Long hair streams back from a narrow, sharp-featured face with
//! pointed ears.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, rot, v};
use crate::kits::bones::bezier_tube;
use crate::kits::parts::scimitar;
use crate::kits::pose::{Pose, Sides, arm, fist, head, open_hand, torso};
use crate::kits::spider::{abdomen_hair, abdomen_relief, jointed_leg, leg_points, spines};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, add};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 1123;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(0.13);
    let z = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let ceph = v(0.0, 1.0, z(9.5));
    let abd = v(0.0, 10.5, z(10.5));
    let amp = cfg.pick(0.07, 0.06); // setae groove depth
    let hair = Arc::new(Noise3::new(0.7, SEED + 3));
    let rel = abdomen_relief(abd);
    let ahair = abdomen_hair(abd, Noise3::new(0.9, SEED + 7), amp * 1.3);
    let mut ops = vec![
        add(Ellipsoid(ceph, v(4.4, 5.0, 2.8), M3::ID), 0.0),
        add(Cone(ceph + v(0.0, 3.8, 0.4), abd - v(0.0, 5.0, 0.6), 1.6, 1.8), 0.6),
        add(Displace(Ellipsoid(abd, v(5.6, 7.0, 5.0), M3::ID), move |p: V3| 1.25 * rel(p) + ahair(p), 0.5), 0.8),
    ]; // hairy abdomen: heart mark, sigilla, chevrons
    // spinnerets
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(abd + v(sx * 0.6, 6.4, -1.6), abd + v(sx * 0.9, 7.8, -2.4), 0.6, cfg.r_feature(0.4)), 0.2));
    }
    // legs
    let hips = [(-3.0, -55.0, -5.0, 0.95), (-1.0, -22.0, -3.0, 0.9), (1.0, 16.0, 3.0, 0.86), (3.0, 48.0, 4.0, 1.0)];
    let lens0 = [1.2, 0.8, 7.4, 2.4, 6.0, 6.4, 2.6];
    let elevs = [-10.0, 22.0, 52.0, 6.0, -30.0];
    let ground = h + 0.45;
    for s in [-1.0, 1.0] {
        for (i, (hy, yaw, ystep, sc)) in hips.iter().copied().enumerate() {
            let hip = ceph + v(s * 3.4, hy, -0.9);
            let mut k = sc;
            let pts = loop {
                let lens: Vec<f64> = lens0.iter().enumerate().map(|(i, l)| if i < 2 { *l } else { l * k }).collect();
                let pts = leg_points(hip, s, yaw, ystep, &lens, &elevs, ground);
                if pts.iter().all(|p| p[0].hypot(p[1]) <= r_top - 1.6) {
                    break pts;
                }
                k *= 0.97;
            };
            let fr = if i < 2 { 1.0 } else { 0.95 };
            // podomeres pinched at hinge joints, carrying combed setae (the giant spider's leg kit)
            let rj = [1.3 * fr, 1.15 * fr, 1.02 * fr, 1.04 * fr, 0.98 * fr, 0.78 * fr, 0.58, cfg.r_haft(0.45)];
            let mids =
                [(1.38 * fr, 0.5), (1.1 * fr, 0.5), (1.32 * fr, 0.38), (1.14 * fr, 0.5), (1.02 * fr, 0.35), (0.72 * fr, 0.3), (0.56, 0.25)];
            jointed_leg(&mut ops, &pts, &rj, &mids, &hair, amp, 0.8, 0.3);
            ops.push(add(Ellipsoid(hip, v(1.3, 1.3, 1.0), M3::ID), 0.45));
            let r_of = |j: usize| move |t: f64| rj[j] + (rj[j + 1] - rj[j]) * t + (mids[j].0 - rj[j]) * (PI * t).sin() * 0.6;
            if !cfg.fdm {
                // macrosetae: a dorsal femoral spine, ventro-lateral rows on tibia and metatarsus
                spines(cfg, &mut ops, pts[2], pts[3], r_of(2), &mut rng, &[0.0], 1, 0.8, (0.45, 0.6), 0.25);
                spines(cfg, &mut ops, pts[4], pts[5], r_of(4), &mut rng, &[-2.2, 2.2], 3, 0.9, (0.25, 0.85), 0.3);
                spines(cfg, &mut ops, pts[5], pts[6], r_of(5), &mut rng, &[-2.2, 2.2], 2, 0.75, (0.15, 0.6), 0.3);
            } else {
                spines(cfg, &mut ops, pts[4], pts[5], r_of(4), &mut rng, &[-1.8, 1.8], 2, 1.1, (0.25, 0.85), 0.3);
            }
            ops.push(add(Ellipsoid(pts[7] + v(0.0, 0.0, -0.05), v(0.65, 0.65, 0.45), M3::ID), 0.1));
        }
    }
    // the upper body rising from the front of the cephalothorax
    let pose = Pose {
        scale: 1.5,
        pelvis: v(0.0, -2.4, z(14.0)),
        pelvis_rot: v(-8.0, 0.0, 0.0),
        chest_rot: v(-6.0, 0.0, -14.0),
        head_rot: v(4.0, 0.0, 12.0),
        span_mul: 0.92,
        head_scale: 1.0,
        ankle: Sides(v(-1.0, -2.6, z(5.0)), v(1.0, -2.6, z(5.0))),
        hand: Sides(v(-10.0, 3.5, z(37.5)), v(5.8, -14.5, z(28.5))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.3), v(0.6, 0.0, -1.0)),
        ..Default::default()
    };
    let j = Pose::solve(&pose);
    let s = j.s;
    let (rc, rp) = (j.rc, j.rp);
    ops.extend(torso(&j, -0.5, 0.95));
    ops.push(add(Ellipsoid(j.pelvis + v(0.0, 0.6, -1.4), v(2.6, 2.4, 2.4) * s, rp), 1.2)); // waist into the body
    for t in [0.35, 0.7] {
        // a smooth flare from the hips down into the cephalothorax
        let q = j.pelvis * (1.0 - t) + (ceph + v(0.0, -1.5, 1.2)) * t;
        ops.push(add(Ellipsoid(q, v(3.2 + 1.2 * t, 3.0 + 1.0 * t, 2.2), M3::ID), 1.4));
    }
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&j, sx, 1.0, false));
    }
    let (hb, hd) = head(cfg, &j, true, false, 0.9, false);
    let pp = |q: V3| j.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // scimitar drawn back in the right fist, open left hand thrust forward
    let hc = j.hand[-1.0];
    let bax = v(0.5, 0.6, 0.6).unit();
    let (fb, fd) = fist(cfg, hc, bax, v(-1.0, 0.2, 0.1).unit(), s * 0.95);
    ops.extend(fb);
    det.extend(fd);
    ops.extend(scimitar(cfg, hc, bax, v(0.0, -1.0, 0.3), 11.0, s * 0.95));
    let lh = j.hand[1.0];
    let fwd_l = (lh - j.elbow[1.0]).unit();
    ops.extend(open_hand(cfg, lh, fwd_l, v(0.0, 0.0, 1.0), s, 1.5)); // palm up, cupping a spell
    let orb = lh + fwd_l * 3.2 + v(0.0, -0.6, 1.4);
    ops.push(add(Sphere(orb, 2.1), 0.3)); // an orb of shadow-fire balanced on the fingertips
    ops.push(add(Cone(lh + fwd_l * 1.6, orb, 0.8, 1.2), 0.5));
    for jj in 0..5 {
        // short flame tongues licking up off it, curling one way
        let a0 = jj as f64 * 2.0 * PI / 5.0 + 0.3;
        let b0 = orb + v(a0.cos() * 1.3, a0.sin() * 1.3, 1.4);
        let b1 = b0 + v((a0 + 1.2).cos() * 0.6, (a0 + 1.2).sin() * 0.6, 0.9);
        let b2 = b1 + v((a0 + 2.2).cos() * 0.4, (a0 + 2.2).sin() * 0.4, 0.6);
        ops.extend(bezier_tube(b0, b1, b2, 0.8, cfg.r_feature(0.3), 6, 0.2));
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(52.0)), hh);
    f.apply_ops(&ops);
    f.apply_ops(&det);
    let (hs, rh) = (j.hs, j.rh);
    // jerkin, studs, bracers, belt over the waist seam
    let pc = |q: V3| j.chest + rc * (q * s);
    f.add(Ellipsoid(pc(v(0.0, -0.3, 0.2)), v(3.0, 2.2, 3.0) * s, rc), 0.4);
    for zz in [1.6, 0.4, -0.8, -2.0] {
        for xx in [-1.8, -0.6, 0.6, 1.8] {
            if let Some(tp) = f.surface_point(pc(v(xx, 0.0, zz)), (rc * v(0.0, -1.0, 0.0)).unit(), 6.0) {
                f.add(Sphere(tp, cfg.r_feature(0.3)), 0.05);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        f.add(Cone(el + (wr - el) * 0.4, wr, 0.75 * s, 0.68 * s), 0.12);
    }
    // face: sharp elf features (angled brows, high cheekbones, narrow pointed chin, long swept ears)
    for sx in [-1.0, 1.0] {
        f.add(Cone(pp(v(sx * 0.2, -2.05, 0.38)), pp(v(sx * 1.15, -1.85, 0.62)), 0.2 * hs, 0.14 * hs), 0.12); // brow, angled up
        f.add(Ellipsoid(pp(v(sx * 1.0, -1.7, -0.3)), v(0.42, 0.32, 0.24) * hs, rh), 0.2); // high cheekbones
        let e0 = pp(v(sx * 1.95, 0.3, -0.1));
        f.add(Cone(e0, pp(v(sx * 2.6, 1.7, 0.85)), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.15); // long ear tip swept back
    }
    f.add(Ellipsoid(pp(v(0.0, -1.95, -2.05)), v(0.45, 0.4, 0.4) * hs, rh), 0.2); // narrow pointed chin
    f.add(Ellipsoid(pp(v(0.0, 0.45, 0.6)), v(2.05, 2.3, 2.0) * hs, rh), 0.3); // hair cap
    f.sub(Cone(pp(v(0.0, -1.6, 2.4)), pp(v(0.0, 1.3, 2.4)), 0.22 * hs, 0.16 * hs), 0.08); // a centre parting
    for sx in [-1.0, 1.0] {
        // the hair swept down from it either side in two soft waves
        f.add(Ellipsoid(pp(v(sx * 0.9, -0.6, 2.0)), v(0.7, 1.4, 0.35) * hs, rh * rot(0.0, sx * 30.0, 0.0)), 0.3);
        f.add(Ellipsoid(pp(v(sx * 1.6, -0.2, 1.3)), v(0.5, 1.4, 0.4) * hs, rh * rot(0.0, sx * 55.0, 0.0)), 0.3);
    }
    for jj in 0..13 {
        let a = -1.3 + 2.6 * jj as f64 / 12.0;
        let root = pp(v(1.65 * a.sin(), 1.0, 0.95 - 0.3 * a.abs()));
        let flow = v(1.0 * a.sin() + 1.0, 6.0 + rng.uniform(0.0, 1.4), -3.0 - rng.uniform(0.0, 1.8));
        f.apply_ops(&bezier_tube(
            root,
            root + flow * 0.5 + v(0.0, 0.0, 0.8),
            root + flow,
            cfg.r_feature(0.45),
            cfg.r_feature(0.3),
            10,
            0.2,
        ));
    }
    // spider details: eye cluster under the waist
    for (jj, (x, zz_)) in [(-1.4, 0.4), (1.4, 0.4), (-0.6, 0.9), (0.6, 0.9), (-2.2, 0.0), (2.2, 0.0)].into_iter().enumerate() {
        if let Some(q) = f.surface_point(ceph + v(x, -2.0, zz_ + 0.4), v(0.0, -1.0, 0.2), 6.0) {
            f.add(Sphere(q, if jj < 4 { 0.45 } else { 0.35 }), 0.05);
        }
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let tp = f.surface_point(j.head, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(j.crown[2] - h, |q| q[2] - h);
    let m_fig = f.to_solid()?;
    // cavern floor: rocks, web strands anchored between them, a wrapped cocoon
    let mut gops = Vec::new();
    let rocks = [v(-16.0, -12.0, z(0.5)), v(17.0, -9.0, z(0.5)), v(-15.0, 14.0, z(0.5)), v(14.0, 16.0, z(0.5))];
    for &c in &rocks {
        gops.push(add(Ellipsoid(c, v(2.6, 2.2, 2.4), M3::ID), 0.3));
    }
    let t_web = cfg.r_feature(cfg.pick(0.34, 0.5));
    for (a, b) in [(0, 1), (1, 3)] {
        // sagging guy lines between rocks
        let (p0, p1) = (rocks[a] + v(0.0, 0.0, 1.8), rocks[b] + v(0.0, 0.0, 1.8));
        let mid = (p0 + p1) / 2.0 + v(0.0, 0.0, -1.6);
        gops.extend(bezier_tube(p0, mid, p1, t_web, t_web, 12, 0.05));
    }
    // an orb-and-sheet web slung between the two left-hand rocks, its hub raised, anchored to the floor
    let hub = v(-18.2, 1.0, z(3.6));
    let anchors = [
        rocks[0] + v(0.4, 1.4, 1.6),
        v(-15.0, -3.5, z(0.2)),
        v(-19.6, -5.5, z(0.2)),
        v(-21.0, 0.5, z(0.2)),
        v(-19.8, 7.0, z(0.2)),
        rocks[2] + v(0.0, -1.5, 1.6),
        v(-15.5, 5.5, z(0.2)),
    ];
    let order = [0, 2, 3, 4, 5, 6, 1]; // around the hub
    for &an in &anchors {
        // radial threads
        let mid = (hub + an) / 2.0 + v(0.0, 0.0, -0.5);
        gops.extend(bezier_tube(hub, mid, an, t_web, t_web, 8, 0.06));
    }
    for fr_ in [0.25, 0.45, 0.65, 0.85] {
        // spiral threads joining the radials
        let ring = order.iter().map(|&i| hub + (anchors[i] - hub) * fr_ + v(0.0, 0.0, -0.5 * 4.0 * fr_ * (1.0 - fr_))).collect::<Vec<_>>();
        for (q0, q1) in (0..7).map(|i| (ring[i], ring[(i + 1) % 7])) {
            gops.push(add(Cone(q0, q1, t_web * 0.95, t_web * 0.95), 0.05));
        }
    }
    gops.push(add(Ellipsoid(hub, v(0.9, 0.9, 0.6), M3::ID), 0.15)); // dense silk at the hub
    for (i0, i1) in (0..7).map(|i| (order[i], order[(i + 1) % 7])) {
        // a sheet of matted silk filling the web's inner panels
        let (a0, a1) = (hub + (anchors[i0] - hub) * 0.25, hub + (anchors[i1] - hub) * 0.25);
        let c = (hub + a0 + a1) / 3.0;
        let nrm = (a0 - hub).cross(a1 - hub).unit();
        let x = ((a0 + a1) / 2.0 - hub).unit();
        let y = nrm.cross(x).unit();
        let w = (a1 - a0).len() * 0.33;
        let l = ((a0 + a1) / 2.0 - hub).len() * 0.55;
        gops.push(add(Cuboid(c, v(l, w, t_web * 0.9), t_web * 0.85, M3([x, y, nrm])), 0.1));
    }
    let cc = v(19.3, 3.0, z(1.2));
    gops.push(add(Ellipsoid(cc, v(2.0, 4.0, 1.6), rot(0.0, 0.0, 9.0)), 0.2)); // a wrapped victim cocoon
    for jj in 0..7 {
        let q = cc + rot(0.0, 0.0, 9.0) * v(0.0, -3.2 + 1.05 * jj as f64, 0.0);
        gops.push(add(Ring(q, rot(0.0, 0.0, 9.0) * v(0.0, 1.0, 0.0), 1.65 - 0.25 * (jj as f64 - 3.0).abs().powf(1.2) * 0.6, 0.3), 0.05));
    }
    let mut ground_f = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground_f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(d, Style::Rocky, SEED, cfg)?;
    let m = base.union(&ground_f.to_solid()?).union(&m_fig);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}
