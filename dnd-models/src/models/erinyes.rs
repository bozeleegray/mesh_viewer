//! Erinyes, Medium, 25 mm base: a fallen, avenging warrior-devil in plate, striding forward with her
//! longsword raised high to cut down, a coil of rope in her other hand, great feathered wings spread wide
//! behind her and long hair streaming back, on a broken stone floor.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn tilt(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(a.cos(), 0.0, -a.sin()), v(0.0, 1.0, 0.0), v(a.sin(), 0.0, a.cos())])
}

/// Rotation about Z taking local Y to the horizontal direction fwd.
fn yaw_to(fwd: V3) -> M3 {
    let y = v(fwd[0], fwd[1], 0.0).unit();
    let x = y.cross(v(0.0, 0.0, 1.0));
    M3([x, y, v(0.0, 0.0, 1.0)])
}

/// Frame with local Y along `out` (the plate's thin axis) and local Z roughly down the plate.
fn frame_y_out(out: V3) -> M3 {
    let y = out.unit();
    let x = if y[2].abs() < 0.95 { v(0.0, 0.0, 1.0).cross(y).unit() } else { v(1.0, 0.0, 0.0) };
    M3([x, y, x.cross(y)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1153;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.092, 0.099));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 0.8, zz(13.6)),
        pelvis_rot: v(4.0, 0.0, -10.0),
        chest_rot: v(2.0, 0.0, -14.0),
        head_rot: v(-6.0, 0.0, 14.0),
        span_mul: 0.9,
        head_scale: 1.02,
        ankle: Sides(v(-2.0, -3.2, zz(1.6)), v(2.0, 4.4, zz(1.6))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-5.2, -2.0, zz(25.0)), v(4.6, -2.8, zz(12.6))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(0.8, 0.4, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let mut ops = pose::torso(&jt, -0.4, 0.95);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, false));
        ops.extend(pose::leg(&jt, sx, 0.95));
        let (bb, bd) = pose::boot_ops(&jt, sx, false, 0.5, hh);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, true, 0.92, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // sword raised in the right fist, rope coil in the left
    let sh = jt.hand[-1.0];
    let sax = v(0.35, -0.55, 1.0).unit(); // blade direction
    let (fb, fd) = pose::fist(cfg, sh, -sax, v(-1.0, 0.3, 0.2).unit(), 0.95);
    ops.extend(fb);
    det.extend(fd);
    let tip = sh + sax * (2.2 + 9.0);
    let tip_b = tip - sax * 1.7; // the stock blade stops short; a tapered point is added to reach `tip`
    ops.extend(bones::sword(cfg, tip_b, -sax, 9.0 - 1.7, 40.0));
    let (u, vv, ww) = frame(-sax, UP);
    let rs = M3([u, vv, ww]) * rot(0.0, 0.0, 40.0);
    let tt = (cfg.min_feature() / 2.0 + 0.2).max(0.5);
    // tapering to a point
    let mut sword_det = vec![
        add(Ellipsoid(tip_b - sax * 0.9, v(0.95, tt, 2.3), rs), 0.1),
        add(Cone(tip_b + sax * 0.6, tip, cfg.r_feature(0.45), cfg.r_feature(0.15)), 0.1),
    ];
    for sg in [-1.0, 1.0] {
        // a deeper fuller down each face, running out before the point
        let a0 = tip_b - sax * 0.2 + rs.0[1] * sg * (tt + 0.1);
        let a1 = tip_b - sax * 6.6 + rs.0[1] * sg * (tt + 0.1);
        sword_det.push(sub(Cone(a0, a1, cfg.pick(0.28, 0.3), cfg.pick(0.3, 0.32)), 0.06));
    }
    let rh = jt.hand[1.0];
    let (fb, fd) = pose::fist(cfg, rh, v(0.0, 0.0, 1.0), v(1.0, 0.3, 0.0).unit(), 0.95);
    ops.extend(fb);
    det.extend(fd);
    let rope_r = cfg.r_feature(0.27);
    for j in 0..5 {
        // a looped coil of thin rope hanging from the fist
        let c = rh + v(0.3 + 0.08 * j as f64, -0.12 * j as f64 + 0.2, -2.0 - 0.06 * j as f64);
        ops.push(add(
            Ring(c, v(1.0, 0.14 * (j as f64 - 2.0), 0.06 * (j as f64 - 2.0)).unit(), 1.75 + 0.05 * (j % 2) as f64, rope_r),
            0.06,
        ));
    }
    let lasso_c = v(5.6, -7.6, zz(0.35));
    let end = lasso_c + v(-1.0, 1.25, 0.0);
    // trailing end to the ground
    ops.extend(bones::bezier_tube(
        rh + v(0.3, 0.0, -3.8),
        rh + v(1.4, -2.0, -8.0),
        end + v(0.0, 0.0, 0.1),
        rope_r,
        rope_r,
        14,
        0.08,
    ));
    ops.push(add(Ring(lasso_c, UP, 1.6, rope_r), 0.08)); // the lasso loop lying open on the floor
    ops.push(add(Ellipsoid(end, v(0.55, 0.55, 0.45), M3::ID), 0.1)); // its slip knot
    // wings: raised high in a dramatic arc, primaries spread into separate feathers
    let mut wing_ops = Vec::new();
    let t_f = cfg.pick(0.36, 0.55);
    for sx in [-1.0, 1.0] {
        let root = pc(v(sx * 1.4, 1.6, 1.6));
        let elbow = root + v(sx * 3.1, 1.8, 2.7);
        let wrist = elbow + v(sx * 2.3, 0.7, 5.2);
        let wtip = wrist + v(sx * 0.4, 0.1, 4.4);
        wing_ops.extend(bones::bezier_tube(
            root,
            root + v(sx * 1.4, 1.4, 0.4),
            elbow,
            cfg.r_feature(0.75),
            cfg.r_feature(0.55),
            8,
            0.2,
        ));
        wing_ops.extend(bones::bezier_tube(
            elbow,
            (elbow + wrist) / 2.0 + v(sx * 0.4, 0.0, 0.0),
            wrist,
            cfg.r_feature(0.55),
            cfg.r_feature(0.45),
            8,
            0.15,
        ));
        wing_ops.extend(bones::bezier_tube(
            wrist,
            (wrist + wtip) / 2.0 + v(sx * 0.25, 0.0, 0.0),
            wtip,
            cfg.r_feature(0.45),
            cfg.r_feature(0.3),
            8,
            0.12,
        ));
        let mut nrm = ((elbow - root).cross(wrist - elbow) * sx).unit();
        if nrm[1] < 0.0 {
            nrm = -nrm;
        }
        let feather = |a: V3, d: V3, ll: f64, w: f64, kk: f64| {
            let d = (d - nrm * d.dot(nrm)).unit();
            let x = nrm.cross(d).unit();
            let fm = M3([x, nrm, d]);
            add(Cuboid(a + d * ll * 0.5, v(w, t_f, ll * 0.5), t_f * 0.95, fm), kk) // flat vane of even thickness
        };
        let out_dn = v(sx * 0.9, 0.25, -1.0).unit();
        let hdir = (wtip - wrist).unit();
        for j in 0..6 {
            // primaries fanning from the hand, longest at the tip, separate at their ends
            let t = 0.12 + 0.88 * j as f64 / 5.0;
            let a = wrist + (wtip - wrist) * t;
            let d = (out_dn * (1.0 - j as f64 / 5.0) * 1.1 + hdir * (j as f64 / 5.0) + v(sx * 0.5, 0.0, 0.0)).unit();
            wing_ops.push(feather(a, d, 5.2 + 0.45 * j as f64, 0.62, 0.12));
        }
        for j in 0..7 {
            // secondaries along the forearm, the trailing edge
            let t = j as f64 / 6.0;
            let a = elbow + (wrist - elbow) * t;
            let d = (out_dn + v(0.0, 0.0, -0.25 * (1.0 - t)) - v(sx * 0.35 * (1.0 - t), 0.0, 0.0)).unit();
            wing_ops.push(feather(a, d, 4.3 + 0.4 * t, 0.68, 0.12));
        }
        for j in 0..3 {
            // tertials near the body
            let a = root + (elbow - root) * (0.35 + 0.3 * j as f64);
            wing_ops.push(feather(a, v(sx * 0.3, 0.3, -1.0).unit(), 3.2 + 0.3 * j as f64, 0.66, 0.12));
        }
        for seg in [[root, elbow], [elbow, wrist], [wrist, wtip]] {
            // a row of coverts over the bones
            for t in linspace(0.12, 0.88, 3) {
                let a = seg[0] + (seg[1] - seg[0]) * t;
                wing_ops.push(feather(a - out_dn * 0.2, out_dn, 2.1, 0.62, 0.15));
            }
        }
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(40.0)), h);
    ops.extend(wing_ops);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&sword_det);
    let (hs, rhh) = (jt.hs, jt.rh);
    let rv = cfg.r_feature(0.22);
    // armour: breastplate with a ridge, lower plate edge and rivets, gorget rim, pauldrons
    f.add(Ellipsoid(pc(v(0.0, -0.4, 0.4)), v(3.1, 2.25, 2.9) * s, rc), 0.4);
    f.add(Cone(pc(v(0.0, -2.55, 1.6)), pc(v(0.0, -2.4, -1.6)), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.2); // centre ridge
    f.add(Ring(pc(v(0.0, 0.1, 3.1)), (rc * v(0.0, 0.0, 1.0)).unit(), 1.5 * s, cfg.r_feature(0.3)), 0.15); // gorget rim
    let edge = linspace(0.0, 2.0 * PI, 19)
        .take(18)
        .map(|a| f.surface_point(pc(v(0.0, 0.0, -2.0)), rc * v(a.sin(), -a.cos(), 0.0), 6.0))
        .collect::<Vec<_>>();
    for (_, (p0, p1)) in edge.iter().copied().zip([&edge[1..], &edge[..1]].concat().iter().copied()).enumerate() {
        // the breastplate's rolled lower edge
        if let (Some(p0), Some(p1)) = (p0, p1) {
            f.add(Cone(p0, p1, cfg.r_feature(0.36), cfg.r_feature(0.36)), 0.12);
        }
    }
    for i in [16, 17, 0, 1, 2] {
        // rivets along it at the front
        if let Some(q) = edge[i] {
            f.add(Sphere(q + rc * v(0.0, 0.0, 0.55), rv), 0.05);
        }
    }
    for sx in [-1.0, 1.0] {
        let shp = jt.sh[sx];
        for j in 0..3 {
            let q = shp + rc * v(sx * 0.25 * j as f64, 0.0, 0.75 - 0.55 * j as f64) * s;
            f.add(Ellipsoid(q, v(1.55 - 0.1 * j as f64, 1.5, 0.5) * s, rc * tilt(sx * 22.0)), 0.15);
        }
        if let Some(tp) = f.surface_point(shp, rc * v(sx * 0.4, -0.3, 1.0), 5.0) {
            f.add(Sphere(tp, rv), 0.05); // pauldron rivet
        }
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        f.add(Cone(el + (wr - el) * 0.3, wr, 0.85 * s, 0.7 * s), 0.15); // vambrace
        f.add(Sphere(el, 0.82 * s), 0.12); // couter
        // legs: cuisses, poleyn with a side fan, a shaped greave with shin ridge and calf, sabatons
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        f.add(Cone(hp + (kn - hp) * 0.25, kn + (hp - kn) * 0.12, 1.25 * s, 1.0 * s), 0.2); // cuisse
        f.add(Sphere(kn + v(0.0, -0.35, 0.1), 0.88 * s), 0.15); // poleyn
        let sd = (kn - hp).cross(v(0.0, 1.0, 0.0)).unit();
        let sd = if sd[0] * sx > 0.0 { sd } else { -sd };
        // side fan
        f.add(
            Ellipsoid(kn + sd * 0.85 * s, v(0.3, 0.85, 0.75) * s, frame_y_out(sd) * M3([v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0), UP])),
            0.1,
        );
        f.add(Cone(kn + (an - kn) * 0.12, an + (kn - an) * 0.18, 0.98 * s, 0.72 * s), 0.15); // greave
        // calf swell
        f.add(Ellipsoid(kn + (an - kn) * 0.38 + v(0.0, 0.45, 0.0) * s, v(1.0, 1.0, 1.6) * s, fiend::frame_z(an - kn)), 0.3);
        if let Some(fr) = f.surface_point(kn + (an - kn) * 0.5, v(0.0, -1.0, 0.0), 4.0) {
            let ax = (an - kn).unit();
            f.add(Cone(fr - ax * 1.8 * s, fr + ax * 1.6 * s, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.12); // shin ridge
        }
        f.add(Cone(an + (kn - an) * 0.16, an + (kn - an) * 0.1, 0.98 * s, 0.98 * s), 0.06); // greave's flared lower edge
        let tf = jt.toe[sx];
        let tf = v(tf[0], tf[1], 0.0).unit();
        for j in 0..4 {
            // sabaton lames over the top of the foot
            let q = v(an[0], an[1], hh + 1.25 * s - 0.17 * j as f64 * s) + tf * (0.5 + 0.62 * j as f64) * s;
            f.add(
                Ellipsoid(
                    q,
                    v(0.95 - 0.06 * j as f64, 0.42, 0.62 - 0.05 * j as f64) * s,
                    fiend::frame_z(v(0.0, 0.0, 1.0)) * yaw_to(tf),
                ),
                0.06,
            );
        }
        // pointed toe
        f.add(Ellipsoid(v(an[0], an[1], hh + 0.45 * s) + tf * 3.05 * s, v(0.55, 0.9, 0.4) * s, yaw_to(tf)), 0.25);
    }
    // belt with a buckle, plate tassets over the hips, a cloth tabard front and back
    let mut belt = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 19).take(18) {
        let tp = f.surface_point(pp(v(0.0, 0.0, 0.9)), rp * v(a.sin(), -a.cos(), 0.0), 6.0);
        belt.push(tp);
    }
    for (p0, p1) in belt.iter().copied().zip([&belt[1..], &belt[..1]].concat().iter().copied()) {
        if let (Some(p0), Some(p1)) = (p0, p1) {
            f.add(Cone(p0, p1, cfg.r_feature(0.34), cfg.r_feature(0.34)), 0.1);
        }
    }
    let bf = belt[0];
    if let Some(bf) = bf {
        let out = (rp * v(0.0, -1.0, 0.0)).unit();
        f.add(Ellipsoid(bf + out * 0.15, v(0.75, 0.35, 0.6), frame_y_out(out)), 0.08); // buckle
        f.sub(Ellipsoid(bf + out * 0.5, v(0.38, 0.25, 0.28), frame_y_out(out)), 0.04);
    }
    let tab_t = cfg.pick(0.32, 0.55);
    for front in [1.0, -1.0] {
        // tabard panels hanging from the belt, swinging with the stride
        let b0 = if front == 1.0 { belt[0] } else { belt[9] };
        let Some(b0) = b0 else { continue };
        let out = (rp * v(0.0, -1.0 * front, 0.0)).unit();
        let p0 = b0 + out * 0.25;
        let p2 = p0 + out * 1.6 + v(0.2, 0.0, -7.0);
        let p1 = p0 + out * 1.2 + v(0.0, 0.0, -3.5);
        let n = 9;
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            let q0 = p0 * (1.0 - t0).powi(2) + p1 * (2.0 * (1.0 - t0) * t0) + p2 * (t0 * t0);
            let q1 = p0 * (1.0 - t1).powi(2) + p1 * (2.0 * (1.0 - t1) * t1) + p2 * (t1 * t1);
            let dz = (q1 - q0).unit();
            let x = dz.cross(out).unit();
            let y = dz.cross(x);
            let w = 1.45 - 0.1 * t0;
            f.add(Cuboid((q0 + q1) / 2.0, v(w, tab_t, (q1 - q0).len() * 0.5 + 0.15), 0.12, M3([x, y, dz])), 0.15);
        }
        let dz = (p2 - p1).unit();
        let x = dz.cross(out).unit();
        // a swallow-tail notch
        f.sub(Cuboid(p2 + dz * 0.35, v(0.7, 1.5, 0.7), 0.05, M3([x, dz.cross(x), dz]) * tilt(45.0)), 0.05);
        // hem at the belt
        f.add(Cone(p0 + x * 1.3 + dz * 0.1, p0 - x * 1.3 + dz * 0.1, cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.1);
    }
    for a in [-1.25_f64, -0.7, 0.7, 1.25] {
        // tassets: two overlapping lames over each hip
        let Some(tp) = f.surface_point(pp(v(0.0, 0.0, 0.6)), rp * v(a.sin(), -a.cos(), 0.0), 6.0) else { continue };
        let out = (rp * v(a.sin(), -a.cos(), -0.25)).unit();
        for j in 0..2 {
            let q = tp + out * (0.35 + 0.2 * j as f64) + v(0.0, 0.0, -0.9 - 1.05 * j as f64);
            f.add(Cuboid(q, v(1.0, cfg.pick(0.34, 0.52), 0.8), cfg.pick(0.3, 0.5), frame_y_out(out)), 0.08);
            f.add(Sphere(q + out * 0.3 + v(0.0, 0.0, 0.45), rv), 0.04); // rivet
        }
    }
    // face: stern brow, defined cheeks and lips; small backswept horns; circlet; long parted hair
    f.add(Ellipsoid(ppp(v(0.0, -1.95, 0.42)), v(1.2, 0.3, 0.22) * hs, rhh), 0.2);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(ppp(v(sx * 0.62, -2.0, 0.02)), v(0.4, 0.2, 0.22) * hs, rhh), 0.18); // eye sockets
        f.add(Ellipsoid(ppp(v(sx * 1.05, -1.55, -0.45)), v(0.45, 0.35, 0.3) * hs, rhh), 0.2); // high cheekbones
        f.apply_ops(&bones::bezier_tube(
            ppp(v(sx * 0.8, -1.0, 1.7)),
            ppp(v(sx * 1.3, 0.4, 2.4)),
            ppp(v(sx * 1.0, 2.0, 2.0)),
            cfg.r_feature(0.42),
            cfg.r_feature(0.15),
            8,
            0.1,
        ));
    }
    f.add(Ellipsoid(ppp(v(0.0, -2.05, -1.25)), v(0.5, 0.15, 0.12) * hs, rhh), 0.06); // lips
    let mut circ = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 21).take(20) {
        let o = ppp(v(0.0, 0.15, 0.95 - 0.35 * a.cos()));
        let tp = f.surface_point(o, rhh * v(a.sin(), -a.cos(), 0.0), 5.0);
        circ.push(tp);
    }
    for (p0, p1) in circ.iter().copied().zip([&circ[1..], &circ[..1]].concat().iter().copied()) {
        if let (Some(p0), Some(p1)) = (p0, p1) {
            f.add(Cone(p0, p1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.08);
        }
    }
    if let Some(q) = circ[0] {
        let fwd = (rhh * v(0.0, -1.0, 0.3)).unit();
        f.add(Sphere(q + fwd * 0.2, cfg.r_feature(0.4)), 0.08); // gem
        // a spike
        f.add(Cone(q + rhh * v(0.0, 0.0, 0.3), q + rhh * v(0.0, -0.1, 1.2), cfg.r_feature(0.32), cfg.r_feature(0.15)), 0.08);
    }
    f.sub(Cone(ppp(v(0.0, -1.2, 2.25)), ppp(v(0.0, 0.9, 2.2)), 0.16, 0.12), 0.06); // parting
    for j in 0..13 {
        let a = -1.3 + 2.6 * j as f64 / 12.0;
        let root = ppp(v(1.65 * a.sin(), 0.85, 1.15 - 0.35 * a.abs()));
        let flow = v(1.2 * a.sin() - 1.0, 5.0 + rng.uniform(0.0, 1.2), -2.4 - rng.uniform(0.0, 1.6));
        f.apply_ops(&bones::bezier_tube(
            root,
            root + flow * 0.5 + v(0.0, 0.0, 0.9),
            root + flow,
            cfg.r_feature(0.42),
            cfg.r_feature(0.15),
            10,
            0.18,
        ));
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    // broken flagstones and rubble
    let mut gops = Vec::new();
    for _ in 0..7 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 10.5));
        gops.push(add(
            Ellipsoid(v(r * a.cos(), r * a.sin(), zz(0.1)), v(rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.7), 0.45), M3::ID),
            0.1,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
