//! Sluagh, Medium, 25 mm base: the host of the unforgiven dead in Scottish and Irish folklore (the sluagh na
//! marbh), restless souls that fly from the west at night in a great flock like starlings or crows, seeking the
//! dying. They come in through west-facing windows to carry a soul away, which is why west windows were kept shut
//! where someone lay ill. Here the host streams up out of the moor in a twisting column of rags, crow-spirits,
//! faces and reaching arms, and the foremost of them, a gaunt, winged corpse, has hooked its claws over the wall
//! of a ruined cottage beside the open west window.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{claws, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, Tube, add};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

/// Ragged crow wing raised behind the shoulder: bone, a fan of feathers and a torn vane between them.
fn wing(cfg: &Cfg, sx: f64, root: V3, ry: M3, rng: &mut Rng, t_mem: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| root + ry * v(sx * x, y, z);
    let el = vv(2.3, 1.7, 1.9);
    let wr = vv(4.4, 2.5, 4.6);
    let mut ops = vec![
        add(
            Tube::new(
                &spline(&[root, el, wr], 3),
                &linspace(cfg.pick(0.62, 0.7), cfg.pick(0.42, 0.55), 7).collect::<Vec<_>>(),
                false,
            ),
            0.25,
        ),
        add(Sphere(el, cfg.pick(0.55, 0.62)), 0.15),
        add(Sphere(wr, cfg.pick(0.48, 0.58)), 0.12),
    ];
    ops.push(add(Cone(wr, vv(4.7, 1.9, 5.5), cfg.pick(0.32, 0.5), cfg.r_feature(0.18)), 0.06)); // alula claw
    let mut feathers = Vec::new();
    // primaries from the wrist, fanning from up to out-and-down; secondaries along the forearm, down and back
    let prim = [
        (v(0.2, 0.25, 1.0), 4.3),
        (v(0.45, 0.3, 0.9), 4.7),
        (v(0.7, 0.4, 0.7), 4.9),
        (v(0.9, 0.45, 0.4), 4.8),
        (v(1.0, 0.5, 0.1), 4.4),
    ];
    for (d, ll) in prim.iter().copied() {
        feathers.push((wr, (ry * v(sx * d[0], d[1], d[2])).unit(), ll));
    }
    for (t, d, ll) in [
        (0.8, v(0.85, 0.6, -0.3), 4.0),
        (0.55, v(0.7, 0.7, -0.6), 3.8),
        (0.3, v(0.5, 0.75, -0.8), 3.5),
        (0.05, v(0.3, 0.8, -0.9), 3.1),
    ] {
        let b = if t > 0.2 { el + (wr - el) * t } else { root + (el - root) * 0.6 };
        feathers.push((b, (ry * v(sx * d[0], d[1], d[2])).unit(), ll));
    }
    let broken = rng.sample(feathers.len(), 2);
    let mut lines = Vec::new();
    for (j, (b, d, ll)) in feathers.iter().copied().enumerate() {
        let ll = ll * if broken.contains(&j) { 0.62 } else { rng.uniform(0.88, 1.02) };
        let bend = ry * v(0.0, 0.35, 0.0); // feathers sweep back a little
        let pts = spline(&[b, b + d * ll * 0.5 + bend * 0.5, b + d * ll + bend], 3);
        ops.push(add(
            Tube::new(
                &pts,
                &linspace(cfg.pick(0.3, 0.5), cfg.r_feature(cfg.pick(0.16, 0.4)), pts.len()).collect::<Vec<_>>(),
                false,
            ),
            0.06,
        ));
        lines.push(vec![b, b + d * ll * 0.5 + bend * 0.5, b + d * ll * 0.9 + bend * 0.95]);
    }
    for a in 0..lines.len() - 1 {
        // the vane, torn along its trailing edge
        ops.extend(membrane(
            polyline(&lines[a]),
            polyline(&lines[a + 1]),
            Panel { t: t_mem, nu: 6, nv: 2, scallop: 0.22, sag: 0.25, hint: ry * v(0.0, 1.0, 0.0), k: 0.04, ..Panel::default() },
        ));
    }
    ops.extend(membrane(
        polyline(&[root, el, wr]),
        polyline(&lines[lines.len() - 1]),
        Panel { t: t_mem, nu: 5, nv: 2, scallop: 0.2, sag: 0.1, hint: ry * v(0.0, 1.0, 0.0), k: 0.04, ..Panel::default() },
    ));
    ops
}

/// A small crow-spirit in flight: body, head, beak, a tail fan and two raised wings of three feathers.
fn crow(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, up: V3, s: f64, flap: f64) {
    let (fwd, up) = (fwd.unit(), up.unit());
    let side = fwd.cross(up).unit();
    let mm = M3([side, fwd, up]);
    f.add(Ellipsoid(c, v(0.55, 1.15, 0.5) * s, mm), 0.1);
    let hd = c + fwd * 1.15 * s + up * 0.25 * s;
    f.add(Sphere(hd, 0.46 * s), 0.15);
    // beak
    f.add(Cone(hd + fwd * 0.3 * s, hd + fwd * 1.05 * s - up * 0.12 * s, cfg.pick(0.24, 0.4) * s, cfg.r_feature(0.12)), 0.05);
    for t in [-0.35, 0.0, 0.35] {
        // tail fan
        f.add(
            Cone(c - fwd * 0.8 * s, c - fwd * 1.9 * s + side * t * s, cfg.pick(0.26, 0.42), cfg.r_feature(cfg.pick(0.18, 0.38))),
            0.06,
        );
    }
    for sg in [-1.0, 1.0] {
        let sh = c + side * sg * 0.35 * s + fwd * 0.25 * s + up * 0.2 * s;
        for (j, [a, ll]) in [[0.0, 1.9], [0.3, 1.7], [0.6, 1.35]].into_iter().enumerate() {
            let d = (side * sg + up * flap - fwd * a).unit();
            f.add(
                Cone(
                    sh - fwd * 0.25 * j as f64 * s,
                    sh - fwd * 0.25 * j as f64 * s + d * ll * s,
                    cfg.pick(0.3, 0.45),
                    cfg.r_feature(cfg.pick(0.14, 0.36)),
                ),
                0.06,
            );
        }
    }
}

/// A gaunt face of the dead pressing out of the column: skull dome, deep sockets, gaping mouth.
fn face(f: &mut Field, c: V3, out: V3, up: V3, s: f64) {
    let (out, up) = (out.unit(), up.unit());
    let side = up.cross(out).unit();
    let mm = M3([side, out, up]);
    f.add(Ellipsoid(c, v(0.95, 0.8, 1.15) * s, mm), 0.35);
    f.add(Ellipsoid(c + out * 0.55 * s + up * 0.3 * s, v(0.85, 0.3, 0.22) * s, mm), 0.15); // brow
    for sg in [-1.0, 1.0] {
        f.sub(Sphere(c + out * 0.85 * s + side * sg * 0.38 * s + up * 0.05 * s, 0.3 * s), 0.08); // sockets
    }
    f.sub(Ellipsoid(c + out * 0.8 * s - up * 0.6 * s, v(0.3, 0.3, 0.38) * s, mm), 0.1); // gaping mouth
}

/// A thin arm of the dead reaching from the column, ending in three hooked fingers.
fn reaching_arm(cfg: &Cfg, f: &mut Field, a: V3, b: V3) {
    let d = (b - a).unit();
    f.add(
        Tube::new(
            &spline(&[a, (a + b) / 2.0 + v(0.0, 0.0, 0.4), b], 3),
            &linspace(cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.5), 7).collect::<Vec<_>>(),
            false,
        ),
        0.2,
    );
    f.add(Sphere(b + d * 0.25, cfg.pick(0.42, 0.55)), 0.1);
    let side = d.cross(v(0.0, 0.0, 1.0)).unit();
    for t in [-0.3, 0.0, 0.3] {
        let q = b + d * 0.5 + side * t;
        f.add(
            Tube::new(
                &[q, q + d * 0.6 + side * t * 0.4, q + d * 0.9 - v(0.0, 0.0, 0.4)],
                &[cfg.pick(0.2, 0.42), cfg.r_feature(cfg.pick(0.17, 0.4)), cfg.r_feature(cfg.pick(0.15, 0.38))],
                false,
            ),
            0.05,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1171;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.1, 0.105));
    let at_z = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(0.6, seed);
    let yaw = -22.0;
    let ry = rot(0.0, 0.0, yaw);
    let pose = Pose {
        scale: 0.8,
        pelvis: v(1.4, 1.6, at_z(11.0)),
        pelvis_rot: v(20.0, 0.0, yaw),
        chest_rot: v(12.0, 0.0, -4.0),
        head_rot: v(-16.0, 0.0, -10.0),
        span_mul: 0.88,
        head_scale: 1.08,
        arm_mul: 1.22,
        ankle: Sides(v(0.4, 2.0, at_z(4.0)), v(2.4, 2.0, at_z(4.0))),
        hand: Sides(v(-7.9, -1.0, at_z(11.6)), v(4.8, -5.8, at_z(15.4))),
        elbow_pole: Sides(v(-0.4, 0.8, 0.6), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc) = (jt.s, jt.rc);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(29.5)), h);
    let mut ops = pose::torso(&jt, -0.5, 0.82);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.82, true));
    }
    // its own skull face below
    let (hb, _) = pose::head(cfg, &jt, false, false, 0.82, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (rh, hs) = (jt.rh, jt.hs);
    let (up_h, fwd_h) = (rh * v(0.0, 0.0, 1.0), rh * v(0.0, -1.0, 0.0));
    // skull face: deep empty sockets, hollow nose, sunken cheeks, gaping mouth
    f.add(Ellipsoid(pp(v(0.0, -1.98, 0.5)), v(1.35, 0.42, 0.34) * hs, rh), 0.25); // heavy brow
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp(v(sx * 0.68, -2.2, -0.1)), 0.5 * hs), 0.1); // deep, empty sockets
        f.sub(Sphere(pp(v(sx * 1.2, -1.75, -1.05)), 0.5 * hs), 0.2); // sunken cheeks
        f.add(Ellipsoid(pp(v(sx * 1.0, -1.8, -0.55)), v(0.42, 0.36, 0.28) * hs, rh), 0.12); // cheekbones
    }
    f.sub(Ellipsoid(pp(v(0.0, -2.3, -0.75)), v(0.28, 0.25, 0.34) * hs, rh), 0.06); // hollow nose
    f.sub(Ellipsoid(pp(v(0.0, -2.15, -1.75)), v(0.62, 0.45, 0.6) * hs, rh), 0.1); // gaping mouth
    for sx in [-0.45, -0.15, 0.15, 0.45] {
        // a few long teeth at the top of the mouth
        let b = pp(v(sx, -2.2, -1.3));
        f.add(Cone(b, b - up_h * 0.42 * hs + fwd_h * 0.05, cfg.r_feature(cfg.pick(0.13, 0.25) * hs), cfg.r_feature(0.08)), 0.03);
    }
    // lank hair blown back from the crown
    for j in 0..9 {
        let a = PI * (0.1 + 0.8 * j as f64 / 8.0);
        let r0 = pp(v(a.cos() * 1.6, 0.4 + a.sin() * 0.6, 1.4 - 0.3 * a.cos().abs()));
        let back = ry * v(a.cos() * 0.6, 3.2 + rng.uniform(0.0, 1.2), -1.4 - rng.uniform(0.0, 1.0));
        let qq = spline(&[r0, r0 + back * 0.45 + v(0.0, 0.0, 0.45), r0 + back], 3);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(cfg.pick(0.42, 0.52), cfg.r_feature(cfg.pick(0.24, 0.42)), qq.len()).collect::<Vec<_>>(),
                    false,
                ),
                |p: V3| 0.05 * nz.at(p * 2.5),
                0.06,
            ),
            0.15,
        );
    }
    f.add(Ellipsoid(pp(v(0.0, 0.5, 0.7)), v(2.0, 2.2, 1.9) * hs, rh), 0.3); // hair cap
    // emaciated chest: ribs showing, sunken belly
    let pc = |q: V3| jt.chest + rc * (q * s);
    for z in [-1.9, -1.1, -0.3] {
        let arc = linspace(-1.1, -0.2, 4)
            .map(|t| pc(v(t.sin() * 2.75, -t.cos() * 1.95 + 0.05, z - 0.25 * t.sin().abs())))
            .collect::<Vec<_>>();
        f.sub(Tube::new(&arc, &vec![0.2 * s; 4], false), 0.08);
        let arc = linspace(0.2, 1.1, 4)
            .map(|t| pc(v(t.sin() * 2.75, -t.cos() * 1.95 + 0.05, z - 0.25 * t.sin().abs())))
            .collect::<Vec<_>>();
        f.sub(Tube::new(&arc, &vec![0.2 * s; 4], false), 0.08);
    }
    f.sub(Tube::new(&[pc(v(0.0, -2.0, -0.4)), pc(v(0.0, -1.9, -2.4))], &vec![0.22 * s; 2], false), 0.1); // breastbone hollow
    // shroud rags over the shoulders
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for (t, [dx, dy]) in [[0.3, -1.0], [0.6, 0.0], [0.2, 1.1]].into_iter().enumerate() {
            let a0 = sh + rc * v(-sx * 0.6, dy * 0.6, 0.9) * s;
            let a1 = sh + ry * v(sx * dx, dy * 0.8 + 0.6, -3.2 - 0.6 * t as f64);
            f.add(Displace(Cone(a0, a1, 0.9, 0.42), |p: V3| 0.06 * nz.at(p), 0.08), 0.35);
        }
    }
    // the shroud below the waist, streaming down into the column
    let pel = jt.pelvis;
    let col_top = pel + v(0.4, 1.4, -2.6);
    let col_bot = v(3.0, 4.2, gg - 0.3);
    for j in 0..11 {
        let a = 2.0 * PI * j as f64 / 11.0;
        let d = ry * v(a.cos(), a.sin(), 0.0);
        let top = pel + d * 1.9 + v(0.0, 0.0, 1.4);
        let bot = col_top + d * 1.2 + v(0.0, 0.0, -1.8 - rng.uniform(0.0, 1.6));
        f.add(Displace(Cone(top, bot, 1.05, 0.55), |p: V3| 0.07 * nz.at(p), 0.1), 0.5);
    }
    for j in 0..7 {
        // torn rag ends of the shroud fluttering back in the wind of the flight
        let a = (-30.0 + 240.0 * j as f64 / 6.0).to_radians();
        let d = ry * v(a.cos(), a.sin().abs() * 0.6 + 0.5, 0.0);
        let q0 = pel + d * 1.6 + v(0.0, 0.0, -1.0 - 0.5 * (j % 3) as f64);
        let ll = 3.0 + rng.uniform(0.0, 1.4);
        let q2 = q0 + (d + ry * v(0.0, 1.2, -0.2)).unit() * ll;
        let qq = spline(&[q0, (q0 + q2) / 2.0 + v(0.0, 0.0, 0.5 * (-1.0_f64).powf(j as f64)), q2], 3);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(cfg.pick(0.7, 0.8), cfg.r_feature(cfg.pick(0.22, 0.42)), qq.len()).collect::<Vec<_>>(),
                    false,
                ),
                |p: V3| 0.06 * nz.at(p * 2.0),
                0.08,
            ),
            0.25,
        );
    }
    // the host: a whirling column of twisted rag strands rising out of the moor
    let axis = |t: f64| col_bot + (col_top - col_bot) * t + v(0.9 * (PI * t).sin(), -0.5 * (PI * t).sin(), 0.0);
    // core
    f.add(
        Displace(
            Tube::new(&linspace(0.0, 1.0, 9).map(axis).collect::<Vec<_>>(), &linspace(1.5, 1.15, 9).collect::<Vec<_>>(), false),
            |p: V3| 0.12 * nz.at(p * 1.5),
            0.15,
        ),
        0.4,
    );
    for j in 0..4 {
        let (mut pts, mut rs) = (Vec::new(), Vec::new());
        for t in linspace(0.0, 1.0, 16) {
            let ang = 2.0 * PI * (j as f64 / 4.0 + 1.1 * t);
            let rad = 2.6 - 1.4 * t + 0.6 * t * t;
            pts.push(axis(t) + v(ang.cos() * rad, ang.sin() * rad, 0.0));
            rs.push(cfg.pick(0.8, 0.85) - 0.25 * t);
        }
        f.add(Displace(Tube::new(&pts, &rs, false), |p: V3| 0.08 * nz.at(p * 2.0), 0.1), 0.3);
    }
    f.add(Ellipsoid(col_bot + v(0.0, 0.0, 0.4), v(3.0, 3.0, 1.0), M3::ID), 0.6); // swirl of rags where it leaves the ground
    // five crow-spirits flying round the column
    for (j, [t, ang]) in [[0.12_f64, 200.0_f64], [0.3, 320.0], [0.5, 80.0], [0.66, 170.0], [0.85, 280.0]].into_iter().enumerate()
    {
        let a = ang.to_radians();
        let rad = 2.6 - 1.4 * t + 0.6 * t * t;
        let c = axis(t) + v(a.cos(), a.sin(), 0.0) * (rad + 1.4);
        let tang = v(-a.sin(), a.cos(), 0.35); // flying round and upward with the whirl
        crow(cfg, &mut f, c, tang, v(0.0, 0.0, 1.0), 1.3, 0.6 + 0.4 * (j % 2) as f64);
    }
    // three faces of the dead pressing out of the column
    for [t, ang] in [[0.22_f64, 260.0_f64], [0.45, 20.0], [0.7, 120.0]] {
        let a = ang.to_radians();
        let out = v(a.cos(), a.sin(), 0.1);
        face(&mut f, axis(t) + out * 1.3, out, v(0.0, 0.0, 1.0), 1.0);
    }
    // two thin arms reaching out of it
    for (t, ang, ll) in [(0.35_f64, 150.0_f64, 3.6_f64), (0.58, 300.0, 3.2)] {
        let a = ang.to_radians();
        let out = v(a.cos(), a.sin(), 0.25);
        let b0 = axis(t) + out * 1.0;
        reaching_arm(cfg, &mut f, b0, b0 + out.unit() * ll);
    }
    // ragged crow wings
    let t_mem = cfg.pick(0.6, 1.25);
    let mut wops = Vec::new();
    for sx in [-1.0, 1.0] {
        wops.extend(wing(cfg, sx, jt.chest + rc * (v(sx * 1.4, 1.7, 1.3) * s), ry, &mut rng, t_mem));
    }
    f.apply_ops(&wops);
    // the ruined cottage wall with the open west window (its outside faces +x, toward the host)
    let (wx, wt) = (-8.6_f64, 1.0); // wall centre line and half thickness
    let (win_y, win_z) = ([-3.0, 0.4], [at_z(4.9), at_z(8.5)]);
    let top_of = |y: f64| at_z(10.4) - 1.6 * ((y - 1.8) / 2.5).max(0.0) - 1.2 * ((-4.2 - y) / 2.0).max(0.0);
    for (ci, z0) in arange(gg - 0.4, at_z(11.2), 1.3).enumerate() {
        let mut y = -6.6 + (if ci % 2 == 1 { 0.9 } else { 0.0 });
        while y < 4.4 {
            let ln = rng.uniform(1.6, 2.4);
            let (yc, zc) = (y + ln / 2.0, z0 + 0.6);
            let inside_win = ((win_y[0] - 0.2) < yc && yc < win_y[1] + 0.2) && ((win_z[0] - 0.3) < zc && zc < win_z[1] + 0.3);
            if zc < top_of(yc) && !inside_win && wx.hypot(yc) < r_top + 0.5 {
                let e = v(wt + rng.uniform(-0.08, 0.1), ln / 2.0 - 0.08, 0.6);
                f.add(
                    Displace(
                        Cuboid(v(wx + rng.uniform(-0.1, 0.1), yc, zc), e, 0.25, M3::ID),
                        |p: V3| 0.07 * nz.at(p * 3.0),
                        0.08,
                    ),
                    0.05,
                );
                // mortar core: seams stay shallow
                f.add(Cuboid(v(wx, yc, zc), v(wt - cfg.pick(0.25, 0.18), ln / 2.0 + 0.12, 0.72), 0.1, M3::ID), 0.02);
            }
            y += ln;
        }
    }
    // solid footing behind the courses
    f.add(Cuboid(v(wx, (win_y[0] + win_y[1]) / 2.0, at_z(2.0)), v(wt * 0.95, 5.0, 2.0), 0.3, M3::ID), 0.1);
    for yj in [win_y[0] - 0.45, win_y[1] + 0.45] {
        // dressed jamb stones
        f.add(
            Cuboid(v(wx, yj, (win_z[0] + win_z[1]) / 2.0), v(wt + 0.12, 0.55, (win_z[1] - win_z[0]) / 2.0 + 0.2), 0.2, M3::ID),
            0.05,
        );
    }
    // sill
    f.add(
        Cuboid(v(wx + 0.4, (win_y[0] + win_y[1]) / 2.0, win_z[0] - 0.3), v(wt + 0.55, 2.4, cfg.pick(0.32, 0.55)), 0.15, M3::ID),
        0.05,
    );
    f.add(Cuboid(v(wx, (win_y[0] + win_y[1]) / 2.0, win_z[1] + 0.45), v(wt + 0.15, 2.6, 0.5), 0.2, M3::ID), 0.05); // lintel
    // the shutter, hanging open on its hinge at the window's back jamb, swung out toward the host
    let ha = 55.0_f64.to_radians();
    let hinge = v(wx + wt + 0.1, win_y[1] + 0.1, 0.0);
    let dirn = v(ha.sin(), -ha.cos(), 0.0);
    let (sh_w, sh_t) = (3.2, cfg.pick(0.6, 1.2));
    let rss = rot(0.0, 0.0, dirn[1].atan2(dirn[0]).to_degrees());
    let sc = hinge + dirn * sh_w / 2.0;
    f.add(Cuboid(v(sc[0], sc[1], (win_z[0] + win_z[1]) / 2.0), v(sh_w / 2.0, sh_t / 2.0, 1.75), 0.12, rss), 0.05);
    for zz in [win_z[0] + 0.6, win_z[1] - 0.6] {
        // ledges and iron hinge straps
        f.add(Cuboid(v(sc[0], sc[1], zz), v(sh_w / 2.0 - 0.1, sh_t / 2.0 + 0.22, cfg.pick(0.28, 0.5)), 0.1, rss), 0.03);
        f.add(Cuboid(v(hinge[0], hinge[1], zz), v(0.35, 0.35, 0.3), 0.1, M3::ID), 0.05);
    }
    let nrm = v(-dirn[1], dirn[0], 0.0);
    for &kk in cfg.choose(&[-1.0, 0.0, 1.0][..], &[]) {
        // plank joints, grooved into both faces (resin only)
        for sg in [-1.0, 1.0] {
            let q = sc + dirn * kk * 0.8 + nrm * sg * sh_t / 2.0;
            f.sub(Cuboid(v(q[0], q[1], (win_z[0] + win_z[1]) / 2.0), v(0.08, 0.14, 1.5), 0.0, rss), 0.02);
        }
    }
    // rubble at the wall foot and a few moor stones
    for (x, y, r) in [(-6.6, -5.0, 1.0), (-6.4, 3.0, 0.95), (-7.0, 1.6, 0.8), (6.8, -5.8, 1.2), (7.6, 3.8, 1.0)] {
        f.add(
            Displace(Ellipsoid(v(x, y, gg + 0.15), v(r, r * 0.85, r * 0.6), M3::ID), |p: V3| 0.1 * r * nz.at(p * 2.0), 0.15),
            0.2,
        );
    }
    // the hands: right hooked over the wall top beside the window, left reaching forward
    for (sx, palm) in [(-1.0, v(0.0, 0.0, -1.0)), (1.0, v(0.0, -0.4, -1.0))] {
        let mut ho = Vec::new();
        claws::hand(
            cfg,
            &mut ho,
            jt.wrist[sx],
            jt.hand[sx] - jt.elbow[sx],
            palm,
            0.7,
            14.0,
            if sx < 0.0 { 50.0 } else { 26.0 },
            1.0,
            18.0,
        );
        f.apply_each(&ho);
    }
    let head_top = jt.crown[2] - hh;
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    // without the loose crumbs and whatever does not reach the ground
    let mut parts = f.to_solid()?.decompose();
    if parts.len() > 1 {
        parts.retain(|q| q.volume() > 1.0 && q.bounding_box().unwrap().min()[2] < hh);
    }
    let m = Manifold::batch_union(&parts);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
