//! Giant Centipede, Medium, 25 mm base: the front of its body reared like a cobra's, venom claws spread, over the
//! skull of an earlier meal.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::grain;
use crate::kits::foliage::bowed_leaf;
use crate::kits::limbs::limb;
use crate::kits::monster::undead::skull_ops;
use crate::kits::parts::HardUnion;
use crate::kits::spine::{Place, Spine};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// The body's center line: points and the direction of its back.
const PATH: [(V3, V3); 11] = [
    (V3([-4.6, -8.3, 1.45]), UP),
    (V3([-7.6, -4.6, 1.5]), UP),
    (V3([-7.7, 0.6, 1.5]), UP),
    (V3([-4.9, 5.4, 1.5]), UP),
    (V3([0.3, 6.9, 1.6]), UP),
    (V3([3.7, 4.7, 1.9]), V3([0.0, 0.2, 1.0])),
    (V3([3.4, 2.0, 3.4]), V3([0.0, 0.8, 1.0])),
    (V3([2.0, 0.9, 6.0]), V3([0.0, 1.0, 0.2])),
    (V3([0.8, 0.5, 8.6]), V3([0.0, 1.0, 0.1])),
    (V3([0.1, -0.9, 10.7]), V3([0.0, 0.7, 0.8])),
    (V3([0.0, -3.0, 11.2]), V3([0.0, 0.05, 1.0])),
];
const SEG: f64 = 1.72; // length of one body segment

/// The body's half-width: narrow at the tail, full in the middle, slimmer at the neck.
fn width(sp: &Spine, s: f64) -> f64 {
    let t = s / sp.len;
    1.32 + 0.62 * step(0.0, 0.35, t) - 0.28 * step(0.86, 1.0, t)
}

/// Lays the trunk into the field: the plates are cut from the length (s), width (a) and height (b) in the spine's frame.
fn trunk(cfg: &Cfg, f: &mut Field, sp: &Spine, seed: u64) {
    let rough = Noise3::new(0.55, seed);
    let th = cfg.pick(0.62, 0.98);
    sp.lay(f, 3.3 + 8.0 * f.h, |q: Place| {
        let (s, aa, b, w) = (q.s, q.side.abs(), q.up, width(sp, q.s));
        let nz = rough.at(q.p);
        let ph = modulo(s / SEG, 1.0); // 0 at the hind edge of a plate, 1 at its front edge
        // soft body: flanks pinched between the segments
        let pinch = 0.07 * (2.0 * PI * ph).cos();
        let (cw, ch) = (w * 0.76 - pinch, w * 0.52);
        let core = ((aa / cw).hypot(b / ch) - 1.0) * cw.min(ch) * 0.9;
        // belly plates: a flat strip with a step at every joint
        let belly = smax(smax(-b - w * 0.56 - 0.05 * (ph - 0.5), aa - w * 0.5, 0.15), b, 0.1);
        let belly = belly.max(0.1 - 0.5 * SEG * ph.min(1.0 - ph));
        // back plates: a bowed slab, its hind lip lifted over the next plate, corners rounded
        let lift = 0.36 * (1.0 - ph).powf(1.6) * step(0.0, 0.15, ph); // rises over 0.25 mm, or the lip meshes as saw teeth
        let wide = w * (1.03 - 0.17 * (2.0 * ph - 1.0).abs().powi(3));
        let bell = |x: f64, r: f64| (-(x / r).powi(2)).exp();
        let top = w * 0.6 * (1.0 - 0.55 * (aa / w).powf(2.2)) + lift;
        let top = top - 0.09 * bell(aa - 0.36 * w, 0.13) * step(0.05, 0.2, ph) * step(1.0, 0.88, ph); // paired furrows
        let top = top + 0.05 * bell(ph - 0.09, 0.06) - 0.035 * nz * step(0.1, 0.25, ph) * step(1.0, 0.88, ph);
        let rim = 0.08 * bell(aa - wide + 0.16, 0.12); // raised side margin
        let plate = smax(smax(b - top - rim, top - th - b, 0.08), aa - wide, 0.16);
        let d = smin(plate.min(belly), core, 0.1) * 0.8;
        let cap = if s < 0.3 {
            0.3 - s
        } else if s > sp.len - 0.2 {
            s - sp.len + 0.2
        } else {
            -9.0
        };
        smax(d, cap, 0.3)
    });
}
fn step(a: f64, b: f64, x: f64) -> f64 {
    let q = ((x - a) / (b - a)).clamp(0.0, 1.0);
    q * q * (3.0 - 2.0 * q)
}

/// Jointed leg: thick base, three segments that swell and pinch at the joints, and a claw.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, root: V3, d1: V3, d2: V3, d3: V3, lens: V3) {
    let rt = cfg.pick(0.24, 0.5);
    let r = 0.5;
    let k = root + d1 * lens[0];
    let a = k + d2 * lens[1];
    let t = a + d3 * lens[2];
    let mut segs: Vec<Box<dyn Prim>> = Vec::new();
    for (p, q, r0, r1) in [(root, k, r, r * 0.86), (k, a, r * 0.86, r * 0.7), (a, t, r * 0.7, rt)] {
        let m = p + (q - p) * 0.4;
        let (r0, r1) = (f64::max(r0, rt), f64::max(r1, rt));
        segs.push(Box::new(limb(&[p, m, q], &[r0 * 0.86, (0.65 * r0 + 0.35 * r1) * 1.2, r1 * 0.95], 3)));
    }
    ops.push(add(HardUnion(segs), 0.06));
}

fn legs(cfg: &Cfg, ops: &mut Vec<Op>, sp: &Spine, hh: f64) {
    let zz = UP;
    // drawn in to the base, at height z
    let within = |p: V3, z: f64| {
        let k = (10.9 / p[0].hypot(p[1]).max(1e-6)).min(1.0);
        v(p[0] * k, p[1] * k, z)
    };
    for i in 1..(sp.len / SEG) as usize {
        let s = (i as f64 + 0.45) * SEG;
        if s > sp.len - 1.9 {
            break;
        }
        let [p, t, u, sd] = sp.at(s);
        let w = width(sp, s);
        for sx in [-1.0, 1.0] {
            let side = sd * sx;
            let root = p + side * w * 0.66 - u * 0.28 * w;
            let up = step(2.3, 5.0, p[2] - hh); // 0 on the ground, 1 on the reared part
            let wave = (i as f64 * 1.15 + (if sx > 0.0 { 0.9 } else { 0.0 })).sin();
            if up < 0.35 {
                let out = v(side[0], side[1], 0.0).unit();
                let fw = v(t[0], t[1], 0.0).unit() * (0.55 * wave - 0.25);
                let d = (out + fw).unit();
                let ln = 1.0 + 0.18 * step(0.4, 0.0, s / sp.len);
                let k = (d + zz * 0.62).unit();
                let kp = root + k * 1.35 * ln;
                let tip = root + d * 3.35 * ln;
                let tip = within(tip, hh + 0.32 + 0.35 * (wave - 0.55).max(0.0));
                let an = kp + (tip - kp) * 0.45 + zz * 0.42;
                leg(cfg, ops, root, k, (an - kp).unit(), (tip - an).unit(), v(1.35 * ln, (an - kp).len(), (tip - an).len()));
            } else {
                // reared: fanned out sideways, hooked in at the ends
                let f = 0.25 * wave;
                let k = (side + u * 0.32 + t * (0.25 + f)).unit();
                leg(
                    cfg,
                    ops,
                    root,
                    k,
                    (side * 0.8 - u * 0.55 + t * (0.1 + f)).unit(),
                    (side * 0.05 - u + t * (0.25 + f)).unit(),
                    v(1.5, 1.25, 1.25),
                );
            }
        }
    }
    // last pair: long, spined, trailing
    let [p, ..] = sp.at(0.35);
    for pts in [
        [v(0.0, 0.0, 0.0), v(1.5, -0.9, 0.9), v(3.9, -1.4, 0.55), v(6.0, -0.5, -0.75)],
        [v(0.0, 0.0, 0.0), v(1.1, 0.2, 1.0), v(3.0, 1.1, 0.6), v(4.4, 2.6, -0.75)],
    ] {
        let mut q = pts.map(|d| within(p + d, p[2] + d[2]));
        q[3][2] = hh + 0.4;
        ops.push(add(limb(&q, &[0.62, 0.56, 0.46, cfg.pick(0.28, 0.52)], 8), 0.12));
    }
}

/// Shield, venom claws, antennae and eyes at the raised end of the body.
fn head(cfg: &Cfg, f: &mut Field, sp: &Spine) {
    let p = sp.p[sp.p.len() - 1];
    let t = v(0.0, -1.0, -0.22).unit();
    let sd = v(1.0, 0.0, 0.0);
    let u = sd.cross(-t);
    let u = if u[2] > 0.0 { u } else { -u };
    let mm = M3([sd, -t, u]); // local -y forward, z up
    let c = p + t * 0.75 + u * 0.1;
    let ll = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    let ee = |x: f64, y: f64, z: f64, r: V3| Ellipsoid(ll(x, y, z), r, mm);
    let mut ops = Vec::new();
    ops.push(add(ee(0.0, 0.1, 0.0, v(1.55, 1.75, 0.72)), 0.2)); // shield
    ops.push(add(ee(0.0, -0.75, -0.02, v(1.15, 1.15, 0.6)), 0.25));
    ops.push(add(ee(0.0, 0.25, -0.75, v(1.75, 1.35, 0.62)), 0.12)); // base plate of the venom claws
    ops.push(add(ee(0.0, -1.1, -0.72, v(0.72, 0.62, 0.34)), 0.15)); // toothed front of it
    for sx in [-1.0, 1.0] {
        let rt = cfg.pick(0.24, 0.52);
        // venom claw: swollen base, elbow, long sickle that closes towards the middle
        ops.push(add(
            limb(
                &[
                    ll(sx * 1.35, 0.15, -0.85),
                    ll(sx * 2.2, -0.75, -0.95),
                    ll(sx * 2.45, -1.85, -1.1),
                    ll(sx * 1.95, -3.0, -1.35),
                    ll(sx * 0.85, -3.75, -1.6),
                ],
                &[0.85, 0.92, 0.74, 0.52, rt],
                7,
            ),
            0.12,
        ));
        ops.push(add(limb(&[ll(sx * 2.05, -1.55, -1.0), ll(sx * 1.45, -1.85, -1.05)], &[0.42, rt * 1.1], 2), 0.08));
        for q in [0.25, 0.62] {
            ops.push(add(limb(&[ll(sx * q, -1.35, -0.75), ll(sx * q, -1.95, -0.8)], &[0.27, rt], 2), 0.04));
        }
        // antenna, sweeping up and out, ringed
        let pts = vec![
            ll(sx * 0.55, -1.25, 0.3),
            ll(sx * 1.05, -2.4, 1.5),
            ll(sx * 2.2, -3.0, 3.0),
            ll(sx * 4.0, -2.8, 3.9),
            ll(sx * 5.9, -1.8, 3.2),
        ];
        let qq = spline(&pts, 12);
        let k = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
        let ring = |i: usize| if i % 3 == 0 { cfg.pick(0.05, 0.0) } else { 0.0 };
        let ra: Vec<f64> = k.iter().enumerate().map(|(i, tt)| (0.44 - 0.14 * tt).max(cfg.pick(0.3, 0.52)) + ring(i)).collect();
        ops.push(add(Tube::new(&qq, &ra, true), 0.1));
        for [x, y, z, r] in
            [[1.22, -0.78, 0.22, 0.27], [1.4, -0.38, 0.2, 0.27], [1.08, -0.62, 0.45, 0.24], [1.28, -0.2, 0.42, 0.24]]
        {
            ops.push(add(Sphere(ll(sx * x, y, z), cfg.pick(r, r + 0.1)), 0.03));
        }
        ops.push(sub(
            limb(&[ll(sx * 0.42, -0.9, 0.62), ll(sx * 0.5, 0.2, 0.82), ll(sx * 0.42, 1.2, 0.7)], &[0.13, 0.15, 0.13], 4),
            0.06,
        ));
    }
    f.apply_ops(&ops);
}

/// Rotten log: furrowed bark split from the wood, a hollow end with rings, a branch stub, bracket fungi.
fn log(hh: f64, seed: u64) -> Vec<Op> {
    let (a, b) = (v(8.0, -6.6, hh + 1.2), v(7.6, 3.4, hh + 1.35));
    let e = (b - a).unit();
    let sd = e.cross(UP).unit();
    let up = sd.cross(e);
    let ll = (b - a).len();
    let (nz, nb) = (Noise3::new(1.1, seed + 3), Noise3::new(3.0, seed + 4));
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let s = dx * e[0] + dy * e[1] + dz * e[2];
        let u = dx * sd[0] + dy * sd[1] + dz * sd[2];
        let vv = dx * up[0] + dy * up[1] + dz * up[2];
        let (r, th) = ((u * u + vv * vv).sqrt(), u.atan2(vv));
        let n = nz.at(p);
        let rr = 1.95 - 0.03 * s + 0.12 * nb.at(p);
        let ridge = (5.5 * th + 1.3 * nz.at(v(s * 0.45, th * 0.0 + 3.1, th * 0.0)) + 0.5 * n).sin().abs();
        let cross = (1.6 * s + 2.2 * (5.5 * th).sin() + n).sin().abs();
        let bark = 0.24 * (1.0 - ridge).powf(1.5) + 0.1 * (1.0 - cross).powi(4);
        // bark lost from a patch on top: bare, finely grained wood
        let patch = step(0.1, 0.2, 1.0 - (((s - 6.4) / 2.0).powi(2) + ((th + 0.35) / 0.75).powi(2)).sqrt() + 0.18 * n);
        let skin = rr - bark * (1.0 - patch) - patch * (0.3 + 0.045 * (17.0 * th + n).sin());
        let d = r - skin;
        let ends = (-s + 0.35 * n + 0.2 * (4.0 * th).sin()).max(s - ll + 0.12 * (4.0 * th).sin() + 0.15 * n);
        let d = smax(d, ends, 0.12);
        let hole = smax(r - 1.05 - 0.15 * n - 0.05 * (9.0 * r).sin(), s - 1.9, 0.2);
        smax(d, -hole, 0.1) * 0.72
    };
    let mut ops = vec![add(Func(fn_, a.min(b) - V3::splat(2.7), a.max(b) + V3::splat(2.7)), 0.0)];
    let stub = a + e * 4.0 + up * 1.4 + sd * 0.3;
    ops.push(add(limb(&[stub, stub + up * 1.2 + sd * 0.2, stub + up * 1.9 + e * 0.5], &[0.8, 0.62, 0.5], 5), 0.3));
    for (s, ang, r) in [(1.6_f64, -62.0_f64, 1.05_f64), (2.9, -78.0, 0.8), (2.3, -40.0, 0.7), (7.6, -70.0, 0.9)] {
        // brackets on the near side
        let w = up * ang.to_radians().cos() + sd * ang.to_radians().sin() * -1.0;
        let q = a + e * s + w * 1.8;
        ops.push(add(Ellipsoid(q + w * 0.25, v(r, r * 0.95, 0.46), rot(0.0, 0.0, 0.0)), 0.05));
        ops.push(sub(Ellipsoid(q + w * 0.25 + v(0.0, 0.0, 0.62), v(r * 0.8, r * 0.78, 0.4), rot(0.0, 0.0, 0.0)), 0.1));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 31;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 15.5), cfg.vox(0.092));
    let sp = Spine::new(&PATH.map(|(p, u)| (p + UP * hh, u)), 24, 0.12);
    trunk(cfg, &mut f, &sp, seed);
    let mut ops = Vec::new();
    legs(cfg, &mut ops, &sp, hh);
    f.apply_ops(&ops);
    head(cfg, &mut f, &sp);
    let mut ops = Vec::new();
    ops.extend(log(hh, seed));
    let (sk, _) = skull_ops(cfg, v(2.2, -7.4, hh + 1.35), rot(-10.0, 9.0, 24.0), 0.74, 4.0, true);
    ops.extend(sk);
    let fine = Arc::new(Noise3::new(0.5, seed + 2));
    for (x, y, q) in [
        (-1.6, -4.6, 0.8),
        (-2.6, -4.0, 0.5),
        (-3.0, 1.4, 0.7),
        (4.7, 8.9, 0.75),
        (-9.0, 5.0, 0.7),
        (-8.0, 6.4, 0.45),
        (4.6, -9.6, 0.5),
    ] {
        ops.push(add(
            Displace(Ellipsoid(v(x, y, hh + 0.3), v(q * 1.25, q, q * 0.8), rot(8.0, 0.0, x * 25.0)), grain([(0.1, &fine)]), 0.12),
            0.08,
        ));
    }
    for (c, yaw, ln, tilt) in [
        (v(0.2_f64, -9.0_f64, hh + 0.5_f64), 195.0_f64, 1.7_f64, 1.0_f64),
        (v(1.0, -4.2, hh + 0.5), -30.0, 1.5, -6.0),
        (v(-3.6, 9.4, hh + 0.5), 12.0, 1.5, 1.0),
        (v(9.0, 5.0, hh + 0.5), 145.0, 1.7, 1.0),
    ] {
        let t = yaw.to_radians();
        ops.push(add(bowed_leaf(cfg, c, v(t.cos(), t.sin(), 0.02 * tilt), v(0.1, 0.1, 1.0), ln * 1.5), 0.05));
    }
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.03, 0.08)); // grow thin edges over the minimum feature
    f.floor(hh - 0.5);
    f.map(|p, d| if p[2] < hh + 1.0 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let top = out.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    figure(out, &[("fig_top", top)])
}
