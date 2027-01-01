//! Yamata no Orochi, Large, 50 mm base: the eight-headed, eight-tailed great serpent of the Kojiki, whose body spanned
//! eight valleys and eight hills, with moss and cypress growing on its back and a belly bloody and inflamed, slain by the
//! storm god Susanoo after he set out eight vats of strong sake and cut it apart while it slept drunk. Its great body
//! lies in a stacked coil on a rolling hillside, five of its eight necks arched down so the heads drink from the sake
//! vats, three reared high, its eight tails fanned out across the hills behind; little Susanoo waits on a rock in front
//! with his sword.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, smoothstep, v, M3, UP, V3};
use crate::kits::common::over;
use crate::kits::monster::num::{arclen, gradient, Cells};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::ops::Range;

/// Center of the coil.
const CC: [f64; 2] = [0.0, 3.0];

/// The line through pts at even steps of about `step` mm: points and the fraction of the length at each.
fn resample(pts: &[V3], step: f64) -> (Vec<V3>, Vec<f64>) {
    let s = arclen(pts);
    let total = s[s.len() - 1];
    let axis = [0, 1, 2].map(|k| pts.iter().map(|p| p[k]).collect::<Vec<_>>());
    linspace(0.0, total, 2.max((total / step) as usize + 1))
        .map(|t| (V3(axis.each_ref().map(|a| interp(t, &s, a))), t / total))
        .unzip()
}

fn tangents(pts: &[V3]) -> Vec<V3> {
    gradient(pts).into_iter().map(|t| t.unit()).collect()
}

/// Rotation-minimizing 'up' vectors along pts, starting from u.
fn rmf(pts: &[V3], mut u: V3) -> Vec<V3> {
    let carry = |t: V3| {
        u = (u - t * u.dot(t)).unit();
        u
    };
    tangents(pts).into_iter().map(carry).collect()
}

/// The relief of a serpent: staggered shingled scales (pitch pa along, pc round, depth amp) and, where the angle from the
/// dorsal line exceeds `belly`, transverse scutes (pitch pb, depth ab). `inflamed` swells the belly and raises blisters and
/// cracks.
struct Hide {
    pa: f64,
    pc: f64,
    amp: f64,
    belly: f64,
    pb: f64,
    ab: f64,
    inflamed: f64,
}

/// Tube through dense samples with that relief in its own frame.
struct Scaly {
    pts: Vec<V3>,
    r: Vec<f64>,
    /// Along the tube, toward its back, and across.
    axes: Vec<M3>,
    s: Vec<f64>,
    cells: Cells,
    hide: Hide,
    noise: [Noise3; 2],
    bbox: (V3, V3),
}

impl Scaly {
    fn new(pts: &[V3], r: &[f64], up: &[V3], hide: Hide, seed: u64) -> Scaly {
        let frame = |(t, &u): (V3, &V3)| {
            let u = (u - t * u.dot(t)).unit();
            M3([t, u, t.cross(u)])
        };
        let e = V3::splat(r.iter().copied().fold(0.0, f64::max) + 0.6 + hide.inflamed);
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        Scaly {
            pts: pts.to_vec(),
            r: r.to_vec(),
            axes: tangents(pts).into_iter().zip(up).map(frame).collect(),
            s: arclen(pts),
            cells: Cells::new(pts, 1.0),
            hide,
            noise: [Noise3::new(0.55, seed + 11), Noise3::new(1.6, seed + 12)],
            bbox: (lo - e, hi + e),
        }
    }
}

impl Prim for Scaly {
    fn bbox(&self) -> (V3, V3) {
        self.bbox
    }
    fn at(&self, p: V3) -> f64 {
        let [(j, _)] = self.cells.nearest::<1>(p);
        let w = p - self.pts[j];
        let d = w.len() - self.r[j];
        if d.abs() >= 1.2 {
            return d;
        }
        let k = &self.hide;
        let [va, vu, vv] = self.axes[j].inv(w).0;
        let ang = vv.atan2(vu);
        let along = self.s[j] + va;
        let row = (along / k.pa).floor();
        let u = along / k.pa - row;
        let q = ang * self.r[j] / k.pc + 0.5 * modulo(row, 2.0);
        let hs = (0.3 + 0.7 * (1.0 - u)) * (1.0 - (2.0 * (q - q.floor()) - 1.0).abs().powi(3)); // shingled scale, free edge toward the tail
        let ub = along / k.pb - (along / k.pb).floor();
        let hb = (4.0 * ub * (1.0 - ub)).clamp(0.0, 1.0).sqrt(); // domed transverse scute
        let b = smoothstep(k.belly - 0.2, k.belly + 0.15, ang.abs());
        let mut h = k.amp * hs * (1.0 - b) + k.ab * hb * b;
        if k.inflamed > 0.0 {
            let (nb, n2) = (self.noise[0].at(p), self.noise[1].at(p));
            let bi = b * smoothstep(k.belly + 0.1, k.belly + 0.4, ang.abs());
            h += bi * (k.inflamed * (0.75 + 0.25 * n2) + 0.32 * (nb - 0.35).max(0.0) / 0.65); // swelling, blisters
            if n2 > -0.1 {
                h -= bi * 0.22 * (1.0 - (ub - 0.5).abs() / 0.06).clamp(0.0, 1.0);
                // raw split between scutes
            }
        }
        d - h
    }
}

/// Ground height of the rolling hillside (eight hills and valleys round the coil).
fn hill_z(x: f64, y: f64, gg: f64) -> f64 {
    let mut z = gg - 0.6 + 3.4 * (-((x - CC[0]).powi(2) / 15.0_f64.powi(2) + (y - CC[1]).powi(2) / 13.0_f64.powi(2))).exp();
    for k in 0..8 {
        let a = (-10.0 + 25.0 * k as f64).to_radians();
        let (hx, hy) = (18.0 * a.cos(), 18.0 * a.sin() + 1.0);
        z = z + 1.5 * (-((x - hx).powi(2) + (y - hy).powi(2)) / 10.0).exp();
    }
    z
}

/// A horned, fanged serpent-dragon head at p looking along fwd.
fn head(cfg: &Cfg, f: &mut Field, p: V3, fwd: V3, s: f64) {
    let fwd = fwd.unit();
    let side = fwd.cross(v(0.0, 0.0, 1.0)).unit();
    let up = side.cross(fwd).unit();
    let rot_ = M3([side, fwd, up]);
    f.add(Ellipsoid(p, v(1.3 * s, 1.6 * s, 1.0 * s), rot_), 0.3); // skull
    f.add(Ellipsoid(p + fwd * 1.8 * s + up * 0.1 * s, v(0.8 * s, 1.4 * s, 0.55 * s), rot_), 0.3); // upper snout
    f.add(Ellipsoid(p + fwd * 1.5 * s - up * 0.75 * s, v(0.7 * s, 1.3 * s, 0.35 * s), rot_), 0.2); // open lower jaw
    for sx in [-1.0, 1.0] {
        // brow ridge
        f.add(Ellipsoid(p + side * sx * 0.75 * s + fwd * 0.5 * s + up * 0.6 * s, v(0.35 * s, 0.8 * s, 0.3 * s), rot_), 0.1);
        // slit eye
        f.sub(Ellipsoid(p + side * sx * 0.95 * s + fwd * 0.6 * s + up * 0.35 * s, v(0.12, 0.3 * s, 0.15), rot_), 0.02);
        let hb = p + side * sx * 0.6 * s + up * 0.7 * s - fwd * 0.4 * s;
        // backswept horn
        f.add(
            Tube::new(
                &spline(
                    &[
                        hb,
                        hb - fwd * 1.0 * s + up * 0.6 * s + side * sx * 0.3 * s,
                        hb - fwd * 2.0 * s + up * 0.5 * s + side * sx * 0.4 * s,
                    ],
                    2,
                ),
                &[0.45 * s, 0.38 * s, 0.32 * s, cfg.pick(0.28, 0.45), cfg.r_feature(0.22)],
                false,
            ),
            0.05,
        );
        // fangs
        f.add(
            Cone(
                p + fwd * 2.6 * s + side * sx * 0.45 * s - up * 0.2 * s,
                p + fwd * 2.6 * s + side * sx * 0.45 * s - up * 0.8 * s,
                0.25,
                cfg.r_feature(0.15),
            ),
            0.02,
        );
    }
    let tg = p + fwd * 2.0 * s - up * 0.45 * s;
    f.add(Tube::new(&[tg, tg + fwd * 1.6 * s - up * 0.3 * s], &[cfg.pick(0.28, 0.5), cfg.pick(0.26, 0.45)], false), 0.03); // forked tongue
    for sx in [-1.0, 1.0] {
        f.add(
            Cone(
                tg + fwd * 1.6 * s - up * 0.3 * s,
                tg + fwd * 2.1 * s - up * 0.35 * s + side * sx * 0.35 * s,
                0.26,
                cfg.r_feature(0.15),
            ),
            0.02,
        );
    }
}

/// Dorsal ridge plates along samples P[i0:i1], leaning toward the tail.
fn ridge(cfg: &Cfg, f: &mut Field, pp: &[V3], uu: &[V3], rad: &[f64], plate: [f64; 3], range: Range<usize>, skip: &[V3]) {
    let [step, h, ra] = plate;
    let (tt, s) = (tangents(pp), arclen(pp));
    let mut next = s[range.start];
    for i in range {
        if s[i] < next {
            continue;
        }
        next = s[i] + step;
        if skip.iter().any(|&q| (pp[i] - q).len() < 2.2) {
            continue;
        }
        let u = (uu[i] - tt[i] * uu[i].dot(tt[i])).unit();
        f.add(Cone(pp[i] + u * rad[i] * 0.7, pp[i] + u * (rad[i] + h) - tt[i] * h * 0.45, ra, cfg.r_feature(0.22)), 0.12);
    }
}

/// A little hinoki cypress: trunk and three stacked, tufted conical tiers.
fn cypress(cfg: &Cfg, f: &mut Field, p: V3, hgt: f64, nz: &Noise3) {
    f.add(Tube::new(&[p - v(0.0, 0.0, 0.6), p + v(0.0, 0.0, hgt * 0.45)], &[0.5, 0.42], false), 0.1);
    for [z, r] in [[0.26, 1.8], [0.5, 1.35], [0.72, 0.9]] {
        let c = p + v(0.0, 0.0, z * hgt);
        f.add(
            Displace(
                Cone(c, c + v(0.0, 0.0, 0.36 * hgt), r, cfg.r_feature(0.3)),
                |p: V3| 0.14 * nz.at(v(p[0] * 1.1, p[1] * 1.1, p[2] * 1.1)),
                0.16,
            ),
            0.1,
        );
    }
}

/// Susanoo, about 10 mm tall, in a wide stance holding the Totsuka sword raised in a guard; c = between his feet.
fn susanoo(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3) {
    let fwd = fwd.unit();
    let sd = fwd.cross(v(0.0, 0.0, 1.0)).unit(); // his right
    let z = v(0.0, 0.0, 1.0);
    let ll = |a: f64, b: f64, h: f64| c + sd * a + fwd * b + z * h;
    let lr = cfg.r_feature(0.46).max(0.46);
    for [sx, fb] in [[1.0, -1.0], [-1.0, 1.0]] {
        // right leg back, left leg forward
        let (hip, knee, ank) = (ll(0.5 * sx, 0.2 * fb, 4.4), ll(0.85 * sx, 0.75 * fb, 2.3), ll(1.0 * sx, 1.1 * fb, 0.5));
        f.add(Tube::new(&[hip, knee, ank + z * 0.3], &[0.8, 0.85, 0.95], false), 0.2); // hakama leg
        f.add(Ellipsoid(ank - z * 0.25 + fwd * 0.35, v(0.4, 0.8, 0.3), M3([sd, fwd, z])), 0.15);
        // foot
    }
    f.add(Ellipsoid(ll(0.0, 0.0, 4.5), v(1.05, 0.75, 0.5), M3::ID), 0.3); // hips
    f.add(Ellipsoid(ll(0.0, 0.0, 6.0), v(1.0, 0.65, 1.45), M3::ID), 0.35); // torso
    f.add(Ring(ll(0.0, 0.0, 4.85), UP, 0.85, 0.22), 0.05); // belt
    f.add(Sphere(ll(0.0, 0.05, 8.05), 0.72), 0.25); // head
    f.add(Ellipsoid(ll(0.0, 0.45, 7.6), v(0.4, 0.3, 0.42), M3::ID), 0.15); // beard
    f.add(Ellipsoid(ll(0.0, -0.15, 8.5), v(0.62, 0.6, 0.35), M3::ID), 0.15); // hair
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(ll(0.72 * sx, -0.05, 7.75), v(0.28, 0.32, 0.5), M3::ID), 0.12);
        // mizura loop
    }
    let (sh_r, sh_l) = (ll(1.0, 0.0, 7.15), ll(-1.0, 0.0, 7.15));
    let (grip_a, grip_b) = (ll(0.55, 0.75, 7.4), ll(0.4, 0.95, 6.75));
    f.add(Tube::new(&[sh_r, ll(1.55, 0.2, 6.3), grip_a], &[lr + 0.05, lr, lr], false), 0.15);
    f.add(Tube::new(&[sh_l, ll(-0.6, 0.85, 6.1), grip_b], &[lr + 0.05, lr, lr], false), 0.15);
    for g in [grip_a, grip_b] {
        f.add(Sphere(g, lr + 0.08), 0.08); // fists
    }
    let d = (fwd * 0.75 + z * 1.0 + sd * 0.15).unit(); // blade raised and slanted toward the serpent
    let tsuba = grip_a + d * 0.45;
    f.add(Tube::new(&[grip_b - d * 0.5, tsuba], &[cfg.pick(0.32, 0.5); 2], false), 0.05); // hilt
    f.add(Ring(grip_b - d * 0.75, sd.unit(), 0.3, if !cfg.fdm { 0.16 } else { 0.25 }), 0.05); // ring pommel
    f.add(Ellipsoid(tsuba, v(0.55, 0.55, 0.18), M3([sd, d.cross(sd), d])), 0.05); // guard
    let (bw, bt) = (0.5, cfg.pick(0.3, 0.5));
    let blen = 5.4;
    let rr = M3([sd, d.cross(sd).unit(), d]);
    f.add(Cuboid(tsuba + d * (blen / 2.0 + 0.1), v(bw, bt, blen / 2.0), 0.1, rr), 0.05); // straight double-edged blade
    f.add(Cone(tsuba + d * (blen + 0.1), tsuba + d * (blen + 1.0), bw * 0.95, cfg.r_feature(0.15)), 0.05);
    // point
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9797;
    let (_, hh, r_top) = base_dims(50.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 33.0), cfg.vox(0.14));
    let nz = Noise3::new(0.6, seed);
    let gg = hh + 0.2;
    let hz = |x: f64, y: f64| hill_z(x, y, gg);
    // the rolling hillside
    let nh = Noise3::new(1.3, seed + 5);
    f.add(
        Func(
            |p: V3| 0.8 * (p[2] - hill_z(p[0], p[1], gg)) + 0.3 * nh.at(v(p[0], p[1], p[2] * 2.0)),
            v(-r_top, -r_top, hh - 0.7),
            v(r_top, r_top, gg + 5.5),
        ),
        0.3,
    );
    // the coil: one and a half turns, the inner turn heaped on the outer
    let (a0, turns) = (155.0_f64.to_radians(), 1.55);
    let mut ctrl = Vec::new();
    for i in 0..40 {
        let t = i as f64 / 39.0;
        let a = a0 - 2.0 * PI * turns * t;
        let r = 11.2 - 5.4 * t;
        let (x, y) = (CC[0] + r * a.cos(), CC[1] + r * a.sin());
        let rb = 2.7 + 0.7 * (PI * (t * 1.6).min(1.0)).sin();
        ctrl.push(v(x, y, hz(x, y) + 0.55 * rb + 4.3 * smoothstep(0.42, 0.72, t)));
    }
    let (pp, tt) = resample(&spline(&ctrl, 3), 0.18);
    let rad: Vec<f64> =
        tt.iter().map(|&t| 2.7 + 0.7 * (PI * (t * 1.6).min(1.0)).sin() - 0.25 * smoothstep(0.85, 1.0, t)).collect();
    // dorsal line tilted in: belly shows outside
    let roll = 58.0_f64.to_radians();
    let uu: Vec<V3> = pp.iter().map(|p| UP * roll.cos() - v(p[0] - CC[0], p[1] - CC[1], 0.0).unit() * roll.sin()).collect();
    let hide = Hide { pa: 1.05, pc: 1.15, amp: 0.22, belly: 1.8, pb: 1.0, ab: 0.3, inflamed: 0.45 };
    f.add(Scaly::new(&pp, &rad, &uu, hide, seed), 0.3);
    let zt = pp[pp.len() - 1][2];
    let hub = v(CC[0], CC[1] + 0.5, zt + 0.4);
    f.add(
        Displace(Ellipsoid(hub, v(4.6, 4.4, 2.9), M3::ID), |p: V3| 0.15 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)), 0.18),
        0.8,
    );
    // eight tails rooted along the rear of the outer coil, winding out over the hills to the rim
    for k in 0..8 {
        let phi = (152.0 - 124.0 * k as f64 / 7.0).to_radians();
        let dr = v(phi.cos(), phi.sin(), 0.0);
        let (nrm, center) = (UP.cross(dr), v(CC[0], CC[1], 0.0));
        let r0 = 9.4;
        let (mut lo, mut hi) = (r0, 40.0);
        for _ in 0..40 {
            // radius from the coil center at which the tail reaches the rim
            let mid = 0.5 * (lo + hi);
            (lo, hi) = if (center + dr * mid).len() < r_top - 1.7 { (mid, hi) } else { (lo, mid) };
        }
        let lt = lo - r0;
        let knot = |u: f64| {
            let q = center + dr * (r0 + lt * u) + nrm * (1.4 * (2.6 * PI * u + 1.3 * k as f64).sin() * u);
            v(q[0], q[1], hz(q[0], q[1]) + 0.55 * (1.55 - u) + 1.2 * (1.0 - u).powi(2))
        };
        let (mut pt, mut ut) = resample(&spline(&linspace(0.0, 1.0, 9).map(knot).collect::<Vec<_>>(), 3), 0.18);
        let flat = |p: &V3| p[0].hypot(p[1]);
        if flat(&pt[pt.len() - 1]) > r_top - 1.0 {
            (pt, ut) = pt.iter().zip(&ut).filter(|(p, _)| flat(p) < r_top - 1.0).unzip();
        }
        let rt: Vec<f64> = ut.iter().map(|u| (1.55 - u).max(cfg.r_haft(0.5))).collect();
        let hide = Hide { pa: 0.75, pc: 0.8, amp: 0.15, belly: 2.3, pb: 0.7, ab: 0.15, inflamed: 0.0 };
        f.add(Scaly::new(&pt, &rt, &vec![UP; pt.len()], hide, seed + k), 0.35);
    }
    // the sake vats on the low ground in front and to the sides
    let vat_ang = [-205.0, -180.0, -155.0, -128.0, -52.0, -25.0, 0.0, 25.0];
    let mut vats = Vec::new();
    let (rv, hv) = (2.4, 3.6);
    for a in vat_ang {
        let a = f64::to_radians(a);
        let xy = [19.4 * a.cos(), 19.4 * a.sin() * 0.95 - 0.5];
        let vc = v(xy[0], xy[1], hz(xy[0], xy[1]) - 0.4);
        vats.push(vc);
        let (zb, zs, ztp, ri) = (vc[2], vc[2] + hv - 0.6, vc[2] + hv, rv - 0.75);
        let vat = move |p: V3| {
            let (dx, dy) = (p[0] - vc[0], p[1] - vc[1]);
            let radd = (dx * dx + dy * dy).sqrt();
            let th = dy.atan2(dx);
            let stave = 0.12 * (1.0 - (9.0 * th).sin().abs() / 0.12).clamp(0.0, 1.0);
            let bulge = 0.12 * (PI * ((p[2] - zb) / hv).clamp(0.0, 1.0)).sin();
            let outer = (radd - (rv + bulge - stave)).max((zb - p[2]).max(p[2] - ztp));
            let hole = (radd - ri).max(zs - p[2]);
            outer.max(-hole)
        };
        f.add(Func(vat, vc - v(rv + 0.4, rv + 0.4, 0.2), vc + v(rv + 0.4, rv + 0.4, hv + 0.3)), 0.05);
        for zz in [0.7, hv - 0.7] {
            f.add(Ring(vc + v(0.0, 0.0, zz), UP, rv + 0.1 * (PI * zz / hv).sin() + 0.02, 0.28), 0.02);
        }
    }
    // eight necks from the hub: five arched down into vats, three reared
    let s = 1.2;
    let drink = [0_usize, 1, 2, 4, 6];
    let mut heads = Vec::new();
    for vi in drink {
        let vc = vats[vi];
        let o = v(vc[0] - hub[0], vc[1] - hub[1], 0.0).unit();
        let fwd = (o * 0.45 + v(0.0, 0.0, -1.0)).unit();
        let tip = v(vc[0], vc[1], vc[2] + hv - 0.75);
        let hp = tip - fwd * 3.15 * s;
        let root = hub + o * 2.6 + v(0.0, 0.0, 1.6);
        let hd = (hp - root)[0].hypot((hp - root)[1]);
        let mut apex = root + o * (hd * 0.45);
        apex[2] = hp[2] + 6.5 + 0.8 * (vi % 2) as f64;
        let ctrl_n = vec![root, root + o * 1.2 + v(0.0, 0.0, 3.0), apex, hp - fwd * 2.4 + o * 0.2, hp];
        heads.push((ctrl_n, hp, fwd, o));
    }
    let rear = [
        [v(-4.0, -4.5, 22.0), v(-0.35, -1.0, 0.15)],
        [v(2.0, -3.0, 27.5), v(0.1, -1.0, 0.4)],
        [v(7.5, 0.5, 19.5), v(0.75, -0.7, -0.05)],
    ];
    for [V3([x, y, zz]), fw] in rear {
        let hp = v(x, y, gg + zz);
        let fwd = fw.unit();
        let o = v(x - hub[0], y - hub[1], 0.0).unit();
        let root = hub + o * 2.2 + v(0.0, 0.0, 2.0);
        let mid = root + v(0.0, 0.0, (hp[2] - root[2]) * 0.55) + (hp - root).zip(v(0.3, 0.3, 0.0), |a, b| a * b) - o * 0.8;
        let ctrl_n = vec![root, mid, hp - fwd * 2.6 - v(0.0, 0.0, 0.8), hp];
        heads.push((ctrl_n, hp, fwd, o));
    }
    for (ctrl_n, hp, fwd, o) in heads {
        let (pn, un) = resample(&spline(&ctrl_n, 4), 0.15);
        let rn: Vec<f64> = un.iter().map(|u| 1.85 - 0.7 * u).collect();
        let up = rmf(&pn, (UP - o * 1.2).unit());
        let hide = Hide { pa: 0.7, pc: 0.75, amp: 0.14, belly: 2.2, pb: 0.6, ab: 0.2, inflamed: 0.0 };
        f.add(Scaly::new(&pn, &rn, &up, hide, seed + 31), 0.45);
        let at = |t: f64| (pn.len() as f64 * t) as usize;
        ridge(cfg, &mut f, &pn, &up, &rn, [1.0, 0.65, 0.42], at(0.12)..at(0.9), &[]);
        head(cfg, &mut f, hp, fwd, s);
    }
    // sake in the vats (after the heads, so each drinking snout dips into it)
    for vc in vats {
        f.add(
            Func(
                move |p: V3| ((p[0] - vc[0]).hypot(p[1] - vc[1]) - (rv - 0.6)).max((p[2] - (vc[2] + hv - 0.9)).abs() - 0.35),
                vc + v(-rv, -rv, hv - 1.5),
                vc + v(rv, rv, hv - 0.3),
            ),
            0.05,
        );
    }
    // dorsal ridge plates on the inner turn, moss and cypress trees on its back
    let tree_at = [0.58, 0.7, 0.8, 0.9, 0.45];
    let mut tops = Vec::new();
    for tq in tree_at.into_iter().chain([0.5, 0.63, 0.75, 0.85, 0.95, 0.38]) {
        let i = (tq * (pp.len() as f64 - 1.0)) as usize;
        if let Some(q) = f.surface_point(pp[i], v(0.0, 0.0, 1.0), 8.0) {
            tops.push((tq, q));
        }
    }
    let trees: Vec<V3> = tops.iter().filter(|(tq, _)| tree_at.contains(tq)).map(|t| t.1).collect();
    ridge(cfg, &mut f, &pp, &uu, &rad, [1.5, 1.0, 0.75], (pp.len() as f64 * 0.4) as usize..pp.len() - 1, &trees);
    for (tq, q) in tops {
        // moss mat
        f.add(
            Displace(
                Ellipsoid(q - v(0.0, 0.0, 0.2), v(2.3, 1.9, 0.75), M3::ID),
                |p: V3| 0.22 * nz.at(v(p[0] * 0.9, p[1] * 0.9, p[2] * 0.9)),
                0.24,
            ),
            0.4,
        );
        if let Some(i) = tree_at.iter().position(|&t| t == tq) {
            cypress(cfg, &mut f, q + v(0.0, 0.0, 0.2), 6.2 + 1.4 * (i * 7 % 3) as f64 / 2.0, &nz);
        }
    }
    // Susanoo on a rock in front, sword raised, facing the drinking heads
    let sp = [0.6, -19.0];
    let rz = hz(sp[0], sp[1]);
    f.add(
        Displace(
            Ellipsoid(v(sp[0], sp[1], rz + 0.9), v(3.2, 2.8, 2.0), M3::ID),
            |p: V3| 0.3 * nz.at(v(p[0] * 1.0, p[1] * 1.0, p[2] * 1.0)),
            0.35,
        ),
        0.4,
    );
    let top = f.surface_point(v(sp[0], sp[1], rz), v(0.0, 0.0, 1.0), 5.0).ok_or("no skin where top belongs")?;
    susanoo(cfg, &mut f, v(sp[0], sp[1], top[2] - 0.25), v(0.25, 1.0, 0.0));
    let head_top = gg + 27.5 + 1.6 - hh;
    // clip to the base
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(50.0, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
