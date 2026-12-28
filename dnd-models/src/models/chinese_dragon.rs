//! Chinese Dragon, Large, 50 mm base: the dragon of Chinese mythology, folklore and culture, which can fly among
//! the clouds or hide in water without wings. After Wang Fu's description it has the antlers of a stag, the head
//! of a camel, the eyes of a demon, the neck of a snake, the belly of a clam, the scales of a carp, the claws of
//! an eagle, the soles of a tiger and the ears of a cow, with a broad lump (the chimu) on its head, without which
//! it cannot ascend to the sky. Pictures often show a flaming pearl under its chin or in its claws. Here its long
//! body winds through cloud scrolls, dipping into them and arching high, while it holds the flaming pearl up in
//! one forefoot and turns its open jaws down toward it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::modulo;
use crate::geom::{M3, V3, frame, interp, linspace, rot, v};
use crate::kits::common::gradient;
use crate::kits::common::grain;
use crate::kits::common::over;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::spinefur::{SpineCoords, spine_coords_up};
use crate::kits::undead::spline;
use crate::kits::{bones, fiend};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const PEARL: V3 = v(-2.2, -15.6, 13.6);
const PEARL_R: f64 = 2.05;
/// Rotation whose local -Y is fwd and local +Z is (as near as possible) up.
fn facing(fwd: V3, up: V3) -> M3 {
    let f = fwd.unit();
    let x = f.cross(up).unit() * -1.0; // local +X
    let z = x.cross(-f);
    M3([x, -f, z])
}

/// A padded sole with `claws` toes fanned forward, each ending in a hooked eagle claw.
fn foot(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, fwd: V3, up: V3, claws: usize, s: f64) {
    let mm = facing(fwd, up);
    let pp = |q: V3| c + mm * q * s;
    ops.push(add(Ellipsoid(pp(v(0.0, 0.0, 0.35)), v(0.85, 0.95, 0.5) * s, mm), 0.3)); // sole pad (tiger's sole)
    for k in 0..claws {
        let a = (-64.0 + 128.0 * k as f64 / (claws as f64 - 1.0)).to_radians();
        let d = mm * v(a.sin(), -a.cos(), 0.0);
        let b0 = pp(v(0.0, 0.0, 0.4)) + d * 0.55 * s;
        let b1 = b0 + d * 0.8 * s + mm * v(0.0, 0.0, 0.18) * s;
        ops.push(add(Cone(b0, b1, 0.3 * s, 0.26 * s), 0.12)); // toe, knuckle up
        let tip = b1 + d * 0.45 * s - mm * v(0.0, 0.0, 0.62) * s;
        ops.push(add(Cone(b1, tip, cfg.r_feature(0.24 * s), cfg.tip(0.08)), 0.06)); // hooked claw, down to the ground
    }
}

fn leg(ops: &mut Vec<Op>, jt: &[V3], r: V3) {
    let (sh, el, wr) = (jt[0], jt[1], jt[2]);
    ops.push(add(Cone(sh, el, r[0], r[1]), 0.5));
    ops.push(add(Cone(el, wr, r[1], r[2]), 0.3));
    // muscle of the upper limb
    let (x, y, z) = frame(el - sh, UP);
    ops.push(add(Ellipsoid(sh + (el - sh) * 0.4, v(r[0] * 0.95, r[0] * 0.95, (el - sh).len() * 0.42), M3([x, y, z])), 0.4));
    ops.push(add(Sphere(el, r[1] * 1.05), 0.25)); // elbow / knee
}

/// An auspicious cloud lobe: a noisy puff, two side puffs and a curled spiral scroll on top.
fn cloud(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, r: f64, cn: &Arc<Noise3>) {
    ops.push(add(Displace(Ellipsoid(c, v(r * 1.3, r * 1.2, r * 0.75), M3::ID), grain([(0.12, cn)]), 0.15), 0.6));
    for [dx, dy] in [[r * 1.0, 0.4], [-r * 0.8, -0.5]] {
        ops.push(add(Sphere(c + v(dx, dy, -r * 0.2), r * 0.62), 0.5));
    }
    let mut sp = Vec::new();
    for t in linspace(0.0, 2.4 * PI, 30) {
        // the scroll: one continuous coiled rope, not a string of beads
        let rr = r * 0.2 + r * 0.2 * t;
        let (qx, qy) = (rr * t.cos(), rr * t.sin() * 0.8 - r * 0.2);
        let qz = r * 0.75 * (1.0 - (qx / (r * 1.3)).powi(2) - (qy / (r * 1.2)).powi(2)).max(0.0).sqrt() - 0.12;
        sp.push(c + v(qx, qy, qz));
    }
    ops.push(add(Tube::new(&sp, &vec![cfg.r_feature(0.42); sp.len()], false), 0.08));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8086;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 31.0), cfg.vox(cfg.pick(0.1, 0.11)));
    let mut rng = Rng::new(seed);
    // body: tail tip at the back, down into a cloud, a high arch, down into a second cloud, the
    // forequarters at the front and the neck rising to the head
    let ctrl = vec![
        v(11.2, 13.6, 3.4),
        v(15.5, 8.5, 2.5),
        v(13.5, 1.0, 7.5),
        v(7.0, 4.5, 12.5),
        v(0.5, 10.5, 9.0),
        v(-7.5, 11.0, 3.3),
        v(-13.5, 4.0, 5.5),
        v(-12.5, -4.5, 8.0),
        v(-6.0, -9.0, 9.5),
        v(-0.5, -7.0, 14.5),
        v(1.0, -5.5, 19.5),
    ];
    let pp = spline(&ctrl.iter().copied().map(|V3([x, y, z])| v(x, y, hh + z)).collect::<Vec<_>>(), 8);
    let n = pp.len();
    let s = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let rs =
        s.iter().map(|&s| interp(s, &[0.0, 0.12, 0.32, 0.72, 0.86, 1.0], &[0.5, 1.15, 1.9, 2.0, 1.65, 1.6])).collect::<Vec<_>>();
    f.add(Tube::new(&pp, &rs, false), 0.0);
    let tang = gradient(&pp);
    let hint = v(0.0, 0.35, 1.0).unit();
    let coords = spine_coords_up(&pp, &tang, hint);
    // carp scales over the back and flanks, transverse plates under the belly (the clam's belly)
    f.ripple(0.6, |p| {
        let SpineCoords { j, arc, along, ang, .. } = coords(p);
        let pitch = cfg.pick(1.05, 1.25);
        let vv = along / pitch;
        let row = vv.floor();
        let u = arc / pitch + 0.5 * (modulo(row, 2.0));
        let (fu, fv) = (u - u.floor() - 0.5, vv - row - 0.15);
        let scale_d = (fu.powi(2) + (fv * 1.15).powi(2)).sqrt().clamp(0.0, 0.62);
        let amp = cfg.pick(0.16, 0.12);
        let tail_fade = (s[j] / 0.08).clamp(0.0, 1.0);
        let back = ang.abs() < 2.1;
        let belly = ang.abs() > 2.35;
        let plate = along / cfg.pick(0.85, 1.0);
        let disp = (if back { amp * scale_d.powi(2) * 2.6 } else { 0.0 })
            + (if belly { amp * 0.9 * (plate - plate.floor()).powi(2) } else { 0.0 });
        disp * tail_fade
    });
    let mut ops = Vec::new();
    // dorsal ridge of small spines, swept back toward the tail
    for i in ((0.1 * n as f64) as usize..(0.97 * n as f64) as usize).step_by(2) {
        let t = tang[i].unit();
        let x = t.cross(hint).unit();
        let up = x.cross(t).unit();
        let q = pp[i] + up * rs[i] * 0.85;
        ops.push(add(Cone(q, q + up * (0.45 + 0.3 * rs[i]) - t * 0.95, cfg.r_feature(0.5), cfg.r_feature(0.18)), 0.22));
    }
    // tail tuft: locks fanned back and up from the tail tip
    let t0 = (pp[0] - pp[3]).zip(v(1.0, 1.0, 0.25), |a, b| a * b).unit(); // the tuft streams back nearly level
    let x0 = t0.cross(v(0.0, 0.0, 1.0)).unit();
    for k in 0..6 {
        let d = (t0 * 1.0 + x0 * (k as f64 - 2.5) * 0.32 + v(0.0, 0.0, 0.1 + 0.12 * (k % 2) as f64)).unit();
        let ln = 2.8 - 0.35 * (k as f64 - 2.5).abs();
        ops.extend(bones::bezier_tube(
            pp[1],
            pp[0] + d * ln * 0.45,
            pp[0] + d * ln - v(0.0, 0.0, 0.3),
            0.5,
            cfg.r_feature(0.2),
            6,
            0.25,
        ));
    }
    // legs (hip/shoulder, knee/elbow, ankle/wrist) and feet
    let hind_a = vec![v(-6.95, 9.85, hh + 3.7), v(-6.0, 8.2, hh + 5.3), v(-5.6, 6.9, hh + 2.8)];
    leg(&mut ops, &hind_a, v(1.0, 0.72, 0.52));
    foot(cfg, &mut ops, v(-5.45, 6.3, hh + 1.75), v(0.3, -0.95, 0.0), v(0.0, 0.0, 1.0), 5, 1.0);
    let hind_b = vec![v(-8.0, 12.3, hh + 3.7), v(-8.6, 14.3, hh + 5.7), v(-6.6, 15.4, hh + 4.5)];
    leg(&mut ops, &hind_b, v(1.0, 0.72, 0.52));
    foot(cfg, &mut ops, v(-5.7, 15.7, hh + 2.6), v(0.95, 0.25, -0.15), v(0.0, 0.0, 1.0), 5, 1.0);
    let fore_b = vec![v(-5.75, -7.65, hh + 9.5), v(-7.4, -6.2, hh + 7.0), v(-8.2, -6.9, hh + 3.7)];
    leg(&mut ops, &fore_b, v(1.0, 0.72, 0.52));
    foot(cfg, &mut ops, v(-8.4, -7.6, hh + 2.0), v(-0.3, -0.95, 0.0), v(0.0, 0.0, 1.0), 5, 1.0);
    // the near forefoot holds the pearl up: the sole under it, five claws closed round its lower half
    let cp = v(PEARL[0], PEARL[1], hh + PEARL[2]);
    let fore_a = vec![v(-6.3, -10.4, hh + 9.5), v(-6.5, -12.9, hh + 7.4), v(-4.0, -14.6, hh + 10.6)];
    leg(&mut ops, &fore_a, v(1.0, 0.72, 0.52));
    let palm = cp + v(-0.5, 0.35, -PEARL_R - 0.35);
    ops.push(add(Cone(fore_a[2], palm, 0.52, 0.6), 0.3));
    ops.push(add(Ellipsoid(palm, v(0.95, 0.95, 0.5), M3::ID), 0.3));
    for k in 0..5 {
        let az = (20.0 + 72.0 * k as f64).to_radians();
        let mut pts = linspace(-78.0, -28.0, 6)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|e| cp + v(e.cos() * az.cos(), e.cos() * az.sin(), e.sin()) * (PEARL_R + 0.25))
            .collect::<Vec<_>>();
        pts[0] = palm + (pts[0] - palm) * 0.5;
        ops.push(add(Tube::new(&pts, &linspace(0.32, 0.26, pts.len()).collect::<Vec<_>>(), false), 0.15));
        let tip = cp
            + v(
                (-10.0_f64).to_radians().cos() * az.cos(),
                (-10.0_f64).to_radians().cos() * az.sin(),
                (-10.0_f64).to_radians().sin(),
            ) * (PEARL_R + 0.05);
        ops.push(add(Cone(pts[pts.len() - 1], tip, cfg.r_feature(0.25), cfg.tip(0.08)), 0.06)); // claw hooked over the pearl
    }
    // head: a long camel-like head, turned down toward the pearl
    let p10 = pp[pp.len() - 1];
    let hc = p10 + v(0.0, -1.8, 1.7);
    let h_r = rot(30.0, 0.0, -8.0);
    let ph = |q: V3| hc + h_r * q;
    let eh = |q: V3, rad: V3, rrr: Option<M3>| Ellipsoid(ph(q), rad, rrr.map_or(h_r, |rrr| h_r * rrr));
    ops.push(add(Cone(pp[pp.len() - 4], hc + h_r * v(0.0, 0.9, -0.5), 1.7, 1.45), 0.8)); // neck into the head
    // cranium the chimu, a broad lump on the crown long snout (camel) upturned nose
    ops.push(add(eh(v(0.0, 0.4, 0.3), v(1.65, 2.0, 1.45), None), 0.6));
    ops.push(add(eh(v(0.0, -0.4, 1.55), v(0.95, 1.15, 0.55), None), 0.4));
    ops.push(add(eh(v(0.0, -2.5, 0.05), v(1.15, 2.2, 0.82), None), 0.6));
    ops.push(add(eh(v(0.0, -4.55, 0.45), v(1.05, 0.62, 0.7), None), 0.4));
    for sx in [-1.0, 1.0] {
        ops.push(add(eh(v(sx * 1.3, -0.6, -0.4), v(0.8, 1.1, 0.8), None), 0.5)); // cheeks
    }
    let jaw_open = 30.0;
    ops.push(sub(eh(v(0.0, -2.8, -0.72), v(0.9, 2.5, 0.3), Some(rot(jaw_open * 0.45, 0.0, 0.0))), 0.12)); // gape
    let piv = v(0.0, -0.4, -0.7);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let jt = |q: V3| hc + h_r * (piv + rj0 * (q - piv));
    let rj = h_r * rj0;
    ops.push(add(Ellipsoid(jt(v(0.0, -2.3, -0.95)), v(0.95, 2.1, 0.42), rj), 0.4)); // lower jaw
    ops.push(add(Ellipsoid(jt(v(0.0, -3.9, -0.95)), v(0.62, 0.55, 0.4), rj), 0.25)); // chin
    ops.push(add(Ellipsoid(jt(v(0.0, -2.3, -0.7)), v(0.55, 1.6, 0.16), rj), 0.1)); // tongue
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        det.push(add(Sphere(ph(v(sx * 0.45, -4.95, 0.85)), 0.42), 0.15)); // flared nostril
        det.push(sub(Sphere(ph(v(sx * 0.5, -5.2, 0.95)), cfg.r_feature(0.16)), 0.04));
        det.push(add(eh(v(sx * 0.95, -1.25, 1.15), v(0.72, 0.55, 0.38), Some(rot(0.0, -sx * 16.0, sx * 10.0))), 0.2)); // heavy brow
        let ec = v(sx * 1.15, -1.55, 0.62);
        det.push(add(Sphere(ph(ec), 0.56), 0.06)); // bulging demon eye
        if !cfg.fdm {
            det.push(sub(Sphere(ph(ec + v(sx * 0.1, -0.55, 0.0)), 0.17), 0.03)); // pupil
        }
        // fangs and teeth
        det.push(add(
            Cone(ph(v(sx * 0.82, -4.3, -0.65)), ph(v(sx * 0.8, -4.25, -1.55)), cfg.r_feature(0.24), cfg.tip(0.08)),
            0.05,
        ));
        det.push(add(Cone(jt(v(sx * 0.7, -3.95, -0.75)), jt(v(sx * 0.7, -4.0, -0.0)), cfg.r_feature(0.22), cfg.tip(0.08)), 0.05));
        for k in 0..5 {
            let yk = -3.7 + 0.5 * k as f64;
            det.push(add(
                Cone(ph(v(sx * 0.92, yk, -0.66)), ph(v(sx * 0.92, yk, -1.06)), cfg.r_feature(0.15), cfg.tip(0.07)),
                0.04,
            ));
            det.push(add(
                Cone(jt(v(sx * 0.82, yk + 0.2, -0.78)), jt(v(sx * 0.82, yk + 0.2, -0.42)), cfg.r_feature(0.14), cfg.tip(0.07)),
                0.04,
            ));
        }
        // whiskers: long, from the upper lip, sweeping back and out
        let w0 = ph(v(sx * 0.95, -4.3, 0.0));
        let w = vec![
            w0,
            w0 + h_r * v(sx * 1.4, 0.3, -0.6),
            w0 + h_r * v(sx * 2.6, 2.2, -1.4),
            w0 + h_r * v(sx * 3.4, 4.6, -1.2),
            w0 + h_r * v(sx * 3.6, 6.2, -0.2),
        ];
        det.push(add(
            Tube::new(
                &w,
                &[cfg.r_feature(0.34), cfg.r_feature(0.32), cfg.r_feature(0.3), cfg.r_feature(0.28), cfg.r_feature(0.26)],
                false,
            ),
            0.08,
        ));
        // cow ears
        let (b0, tip) = (ph(v(sx * 1.45, 0.75, 1.05)), ph(v(sx * 2.75, 1.7, 0.85)));
        det.push(add(
            FlatCone::new(b0, tip, 0.6, cfg.r_feature(0.3), cfg.pick(0.7, 1.1), h_r * v(0.0, -1.0, 0.3)).rounded(0.25),
            0.2,
        ));
        // stag antlers: a beam up and back, two tines
        let (a0, a1, a2) = (ph(v(sx * 0.85, 0.85, 1.5)), ph(v(sx * 1.45, 1.4, 3.3)), ph(v(sx * 2.0, 3.3, 4.4)));
        det.extend(bones::bezier_tube(a0, a1, a2, 0.46, cfg.r_feature(0.22), 12, 0.15));
        for (tt, d, ln) in [(0.35_f64, v(sx * 0.1, -0.5, 1.0), 1.5), (0.68, v(sx * 0.35, 0.1, 1.0), 1.2)] {
            let q = a0 * (1.0 - tt).powi(2) + a1 * (2.0 * (1.0 - tt) * tt) + a2 * (tt * tt);
            det.push(add(Cone(q, q + h_r * d.unit() * ln, cfg.r_feature(0.3), cfg.r_feature(0.18)), 0.08));
        }
        // mane: locks from the back of the jaw and the nape, flowing back down the neck
        for k in 0..6 {
            let m0 = ph(v(sx * (1.2 - 0.12 * k as f64), 0.6 + 0.45 * k as f64, -0.4 + 0.3 * k as f64));
            let d = h_r * v(sx * 0.45, 1.0, -0.55 + 0.05 * k as f64).unit();
            let ln = 2.6 + 0.3 * (k % 3) as f64;
            det.extend(bones::bezier_tube(
                m0,
                m0 + d * ln * 0.5 + v(0.0, 0.0, 0.3),
                m0 + d * ln,
                0.55,
                cfg.r_feature(0.2),
                6,
                0.2,
            ));
        }
    }
    for k in 0..5 {
        // beard under the chin
        let x = (k as f64 - 2.0) * 0.28;
        let b0 = jt(v(x, -3.4 + 0.15 * (k as f64 - 2.0).abs(), -1.25));
        det.extend(bones::bezier_tube(
            b0,
            b0 + v(x * 0.2, 0.4, -1.0),
            b0 + v(x * 0.4, 1.2, -1.9 + 0.2 * (k as f64 - 2.0).abs()),
            0.32,
            cfg.r_feature(0.18),
            5,
            0.12,
        ));
    }
    // the flaming pearl
    let mut pops = vec![add(Sphere(cp, PEARL_R), 0.2)];
    for k in 0..5 {
        // flames licking up off the top of the pearl
        let a = 2.0 * PI * k as f64 / 5.0 + 0.3;
        let el = (48.0 + 18.0 * (k % 2) as f64).to_radians();
        let d = v(a.cos() * el.cos(), a.sin() * el.cos(), el.sin());
        fiend::lick(
            cfg,
            &mut pops,
            cp + d * (PEARL_R - 0.25),
            d + v(0.0, 0.0, 0.3),
            rng.uniform(1.7, 2.3),
            cfg.r_feature(0.6),
            &mut rng,
            v(-d[1], d[0], 0.4),
            k % 2 == 0,
            7,
        );
    }
    ops.extend(det);
    ops.extend(pops);
    f.apply_ops(&ops);
    if !cfg.fdm {
        // spiral groove round the pearl
        for t in linspace(0.15, 0.85, 22) {
            let a = 4.0 * PI * t;
            let e = PI * (t - 0.5);
            let q = cp + v(e.cos() * a.cos(), e.cos() * a.sin(), e.sin()) * PEARL_R;
            f.sub(Sphere(q, 0.14), 0.05);
        }
    }
    // clouds where the body and the feet touch down, and two across the front
    let cn = Arc::new(Noise3::new(0.6, seed + 3));
    let mut cops = Vec::new();
    for (x, y, r) in [
        (15.0, 8.6, 2.6),
        (13.4, 11.8, 1.8),
        (17.2, 5.6, 1.7),
        (-8.0, 10.6, 3.0),
        (-5.4, 6.4, 1.9),
        (-10.9, 13.4, 1.9),
        (-5.7, 15.7, 1.6),
        (-8.6, -7.4, 2.2),
        (-11.0, -9.6, 1.6),
        (4.4, -15.6, 1.9),
        (9.6, -9.6, 2.0),
        (12.0, -12.4, 1.4),
    ] {
        cloud(cfg, &mut cops, v(x, y, hh + r * 0.55), r, &cn);
    }
    f.apply_ops(&cops);
    f.floor(hh - 0.6);
    f.within(r_top - 0.4);
    let top = f.surface_point(ph(v(0.0, -0.4, 1.0)), v(0.0, 0.0, 1.0), 4.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    // the dragon and the free-standing clouds: each joins the base below it
    let m = over(f.to_solid()?, 2.0);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&m);
    let out = largest(out);
    figure(out, &[("head_top", head_top)])
}
