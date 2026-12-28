//! Mapinguari, Large, 50 mm base: the giant one-eyed beast of Amazonian folklore, a shaggy, ground-sloth-like
//! monster with huge hooked claws, a single great eye, a gaping fanged mouth in its belly and backward-turned feet.
//! It has reared up beside a rubber tree that somebody was tapping: one hand is hooked round the trunk, the other is
//! raised to strike, and the belly roars.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::loft::muscle;
use crate::kits::monster::loft::{cord, Loft};
use crate::kits::monster::num::{largest, sign, FieldExt};
use crate::kits::monster::{barlgura, undead};
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const BX: f64 = -3.0;
const GROW: f64 = 0.2;
const MOUTH_H: f64 = 6.2;
const MOUTH_W: f64 = 4.7;
const MOUTH_Z: f64 = 16.6;
const TREE: [f64; 2] = [14.6, 3.4];
const TREE_H: f64 = 38.0;
const TREE_R: f64 = 3.1;
const UP: V3 = v(0.0, 0.0, 1.0);

fn perp(n: V3, d: V3) -> V3 {
    (n - d * n.dot(d)).unit()
}

/// Sloth's hand: a long palm and three thick fingers, each ending in a long hooked claw. d: finger
/// direction, n: palm side, hook: how far (radians) the claw turns toward the palm.
fn claw_hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, n: V3, s: f64, curl: &[f64; 2], hook: f64, spread: f64, claw: f64) {
    let d = d.unit();
    let n = perp(n, d);
    let w = d.cross(n);
    let m = M3([w, n, d]);
    f.add(Ellipsoid(wr + d * 1.7 * s, v(2.5 * s, 1.35 * s, 2.6 * s), m), 0.8);
    for i in [-1.0, 0.0, 1.0] {
        f.add(Ellipsoid(wr + (d * 2.6 + w * 1.55 * i + n * 0.75) * s, v(0.8 * s, 0.6 * s, 1.0 * s), m), 0.25); // pads
        let e = (d + w * spread * i).unit();
        let nn = perp(n, e);
        let mut p = wr + (d * (3.3 - 0.3 * i.abs()) + w * 1.65 * i) * s;
        let (mut a, mut pts) = (0.0, vec![p]);
        for (c, ln) in curl.into_iter().zip([1.7, 1.5]) {
            a += c;
            p = p + (e * a.cos() + nn * a.sin()) * ln * s;
            pts.push(p);
        }
        for k in 0..2 {
            f.add(Cone(pts[k], pts[k + 1], (1.05 - 0.08 * k as f64) * s, (0.97 - 0.05 * k as f64) * s), 0.2);
            f.add(Sphere(pts[k] - nn * 0.22 * s, (1.12 - 0.06 * k as f64) * s), 0.2);
            // knuckle
        }
        let (mut q, l) = (pts[2], claw * s * (if i == 0.0 { 1.0 } else { 0.9 }));
        let mut cl = vec![q - (e * a.cos() + nn * a.sin()) * 0.5 * s];
        for k in 0..6 {
            let b = a - 0.25 + hook * k as f64 / 5.0;
            q = q + (e * b.cos() + nn * b.sin()) * l / 6.0;
            cl.push(q);
        }
        barlgura::horn(cfg, f, &cl, 0.86 * s, 0.3, 0.05, 1.7, 6);
        f.add(Ring(pts[2] + (e * a.cos() + nn * a.sin()) * 0.25 * s, (e * a.cos() + nn * a.sin()).unit(), 0.72 * s, 0.33), 0.12);
        // cuticle
    }
}

/// The rubber tree: buttress roots, smooth ringed bark, the tapped panel, a splintered top.
fn tree(cfg: &Cfg, h: f64, nz: &Arc<Noise3>) -> impl Prim {
    let cfg = *cfg;
    let [cx, cy] = TREE;
    let fins = [-75.0, -12.0, 48.0, 112.0, 176.0].into_iter().map(f64::to_radians).collect::<Vec<_>>();
    let func_ = {
        let nz = nz.clone();
        move |p: V3| {
            let z = p[2] - h;
            let (x, y) = (p[0] - cx - 0.03 * z, p[1] - cy);
            let (r, th) = ((x * x + y * y).sqrt(), y.atan2(x));
            let mut fl = 0.0;
            for (i, a) in fins.iter().copied().enumerate() {
                let q = th - a - 0.07 * (r - 3.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
                let da = q.sin().atan2(q.cos());
                let across = (r * da.sin()).abs(); // a plank of root: width falls off with distance from its plane
                fl = f64::max(fl, if da.cos() > 0.0 { (-(across / 1.0).powi(2)).exp() } else { 0.0 });
            }
            let flare = fl * (5.2 * (-z.max(0.0) / 3.6).exp());
            let bark = 0.05 * (2.3 * z + 1.3 * nz.at(v(p[0] * 0.4, p[1] * 0.4, p[2] * 0.4))).sin().clamp(0.3, 1.0)
                + 0.2 * nz.at(v(p[0] * 1.0, p[1] * 1.0, p[2] * 0.22))
                + 0.1 * nz.at(v(p[0] * 2.1, p[1] * 2.1, p[2] * 0.7));
            let side = (r - (TREE_R - 0.014 * z + flare + bark)) * (0.8 - 0.25 * f64::from(fl > 0.05) * f64::from(z < 9.0));
            let jag = cfg.pick(1.8, 0.8) * nz.at(v(x * 0.8, y * 0.8, z * 0.05)) + cfg.pick(0.7, 0.0) * nz.at(v(x * 1.8, y * 1.8, z * 0.05));
            side.max((z - (TREE_H + jag - 0.7 * x)) * 0.5)
        }
    };
    Func(func_, v(cx - 9.0, cy - 9.0, h - 1.0), v(cx + 10.5, cy + 9.0, h + TREE_H + 5.0))
}

fn trunk_pt(h: f64, ang: f64, z: f64, out: f64) -> V3 {
    let a = ang.to_radians();
    let r = TREE_R - 0.014 * z + out;
    v(TREE[0] + 0.03 * z + r * a.cos(), TREE[1] + r * a.sin(), h + z)
}

/// A big fallen leaf, curling up at its tip, with a midrib and side veins.
fn leaf(cfg: &Cfg, f: &mut Field, p0: V3, yaw: f64, l: f64, w: f64, rise: f64, roll: f64) {
    let yaw = yaw.to_radians();
    let (d, s) = (v(yaw.cos(), yaw.sin(), 0.0), v(-yaw.sin(), yaw.cos(), 0.0));
    let t = cfg.pick(0.36, 0.5);
    let top = move |u: f64| 0.35 + rise * 2.2 * (2.0 * u - 0.75).powi(2);
    let func_ = move |p: V3| {
        let q = v(p[0] - p0[0], p[1] - p0[1], p[2] - p0[2]);
        let a = (q[0] * d[0] + q[1] * d[1]) / l + 0.5;
        let b = q[0] * s[0] + q[1] * s[1];
        let c = a.clamp(0.0, 1.0);
        let hw = w * (PI * c.powf(0.8)).sin().max(0.0).powf(0.75);
        let z0 = top(c) + 0.16 * (b / w).powi(2) * w + roll * b;
        let rib = 0.26 * (-(b / 0.32).powi(2)).exp() + 0.13 * ((a * l - 0.7 * b.abs()) * 2.0 * PI / 1.5).cos().clamp(0.0, 1.0);
        let d1 = (q[2] - z0 - t - rib).max(z0 - t - q[2]);
        smax(smax(d1 * 0.75, (b.abs() - hw - 0.12) * 0.6, 0.3), (-a).max(a - 1.0) * l, 0.3)
    };
    let m = l.max(2.0 * w) / 2.0 + 0.6;
    f.add(Func(func_, p0 - v(m, m, 0.8), p0 + v(m, m, 3.6 + roll.abs() * w)), 0.08);
    f.add(
        cord(
            &[p0 - d * (l / 2.0 + 1.4) + UP * 0.35, p0 - d * l / 2.0 + UP * (top(0.0) + 0.1), p0 - d * l * 0.3 + UP * (top(0.2) + 0.1)],
            &[0.42, 0.4, 0.36],
        ),
        0.08,
    );
}

fn base_props(cfg: &Cfg, f: &mut Field, h: f64, nz0: &Arc<Noise3>, rng: &mut Rng) {
    let cfg = *cfg;
    let cfg = &cfg;
    let pt = |x: f64, y: f64, z: f64| v(x, y, h + z);
    // ---- the rubber tree
    f.add(tree(cfg, h, nz0), 0.15);
    let gw = cfg.pick(0.34, 0.5);
    for i in 0..cfg.pick(6.0, 4.0) as usize {
        // tapping cuts: half spirals sloping down to a channel, cut one under another
        let z = 11.4 + cfg.pick(1.55, 2.4) * i as f64;
        f.sub(
            Tube::new(
                &linspace(-150.0, -52.0, 14).map(|a| trunk_pt(h, a, z + (a + 150.0) * 0.026, 0.12)).collect::<Vec<_>>(),
                &vec![gw; 14],
                false,
            ),
            0.08,
        );
    }
    f.sub(Tube::new(&linspace(10.2, 19.6, 8).map(|z| trunk_pt(h, -152.0, z, 0.1)).collect::<Vec<_>>(), &vec![gw; 8], false), 0.08);
    let sp = trunk_pt(h, -152.0, 9.6, 0.2); // spout and cup
    let o = v((-152.0f64).to_radians().cos(), (-152.0f64).to_radians().sin(), 0.0).unit();
    f.add(Cone(sp - o * 0.4, sp + o * 1.1 - UP * 0.3, 0.45, 0.4), 0.08);
    let c = sp + o * 1.25 - UP * 2.6;
    f.add(Cone(c, c + UP * 1.3, 0.85, 1.25), 0.1);
    f.add(Ring(c + UP * 1.75, UP.unit(), 1.15, cfg.pick(0.36, 0.5)), 0.08);
    f.add(Sphere(c - o * 1.0 + UP * 0.6, 0.8), 0.3);
    f.add(cord(&[c + o * 1.2 + UP * 1.7, c + o * 1.42 + UP * 0.8, c + o * 1.2 - UP * 0.4], &[0.4, 0.4, 0.45]), 0.15); // latex running over
    for i in 0..3 {
        // claw furrows raked down the trunk
        f.sub(
            Tube::new(
                &linspace(0.0, 7.5 - i as f64, 9)
                    .map(|t| trunk_pt(h, -78.0 + 17.0 * i as f64 + 0.5 * t, 26.0 - t, 0.15))
                    .collect::<Vec<_>>(),
                &linspace(0.0, 1.0, 9).map(|a| interp(a, &[0.0, 0.2, 1.0], &[0.3, cfg.pick(0.5, 0.6), 0.2])).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    // liana wound up the trunk, its end hanging
    let lp = linspace(0.0, 1.0, 22)
        .map(|t| trunk_pt(h, 20.0 + 330.0 * t, 1.5 + 34.0 * t, 0.45 + 2.2 * 0.0f64.max(0.12 - t) / 0.12))
        .collect::<Vec<_>>();
    f.add(cord(&lp, &vec![cfg.pick(0.6, 0.65); 22]), 0.12);
    for k in [4, 8, 12, 16, 19] {
        // leaves on it
        let p0 = lp[k];
        let o = v(p0[0] - TREE[0] - 0.03 * (p0[2] - h), p0[1] - TREE[1], 0.0).unit();
        let sd = (UP.cross(o) * f64::powf(-1.0, k as f64) + o * 0.7 - UP * 0.6).unit();
        let mm = M3([sd.cross(o).unit(), perp(o, sd), sd]);
        f.add(Ellipsoid(p0 + sd * 1.3, v(0.95, 0.42, 1.5), mm), 0.12);
    }
    // ---- mud with the tracks: they point the way it came from
    f.add(
        Displace(
            Ellipsoid(pt(-3.6, 12.6, -0.2), v(16.0, 8.2, 1.15), M3::ID),
            {
                let nz = nz0.clone();
                move |p: V3| 0.14 * nz.at(v(p[0] * 0.7, p[1] * 0.7, p[2] * 0.7))
            },
            0.2,
        ),
        0.3,
    );
    for (x, y, yaw) in [(-14.4, 13.0, 14.0), (6.2, 17.4, -12.0)] {
        let a = f64::to_radians(yaw);
        let (d, s) = (v(-a.sin(), a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
        let c = pt(x, y, 1.0);
        f.add(Ellipsoid(c - UP * 0.5, v(3.0, 3.5, 0.95), M3([s, d, UP])), 0.5); // squeezed-up rim
        f.sub(Ellipsoid(c + UP * 0.25 - d * 0.5, v(1.8, 2.5, 0.85), M3([s, d, UP])), 0.2);
        for i in [-1.0, 0.0, 1.0] {
            let q = c + d * 2.1 + s * 1.25 * i + UP * 0.1;
            f.sub(Cone(q, q + d * 1.7 + s * 0.35 * i, 0.62, 0.35), 0.12);
        }
    }
    // ---- the tapper's straw hat, crown stove in
    let ss = Local::new(pt(6.6, -17.2, 0.9), rot(-9.0, 7.0, 25.0), 1.0);
    let (straw, crown) = (cfg.pick(0.09, 0.05), cfg.pick(0.08, 0.05));
    let weave = move |p: V3| straw * (((p[0] - ss.c[0]).powi(2) + (p[1] - ss.c[1]).powi(2)).sqrt() * 6.5).sin();
    f.add(Displace(ss.ell([0.0, 0.0, 0.0], [4.6, 4.3, 0.62]), weave, 0.12), 0.1);
    f.add(Displace(ss.ell([0.0, 0.0, 0.7], [2.35, 2.2, 2.3]), move |p: V3| crown * (p[2] * 7.0).sin(), 0.1), 0.25);
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 33).map(|a| ss.p(2.36 * a.cos(), 2.22 * a.sin(), 0.85)).collect::<Vec<_>>(),
            &vec![0.36; 33],
            false,
        ),
        0.06,
    );
    f.sub(ss.ell_r([0.5, -0.3, 3.3], [1.8, 1.0, 1.25], rot(0.0, 0.0, 30.0)), 0.25);
    // ---- machete
    let mm = rot(0.0, 0.0, 28.0);
    let cc = Local::new(pt(-6.4, -16.6, 0.62), mm, 1.0);
    let bl = cfg.pick(0.42, 0.52);
    let blade = move |p: V3| {
        let [u, vv, w] = mm.inv(p - cc.c).0;
        let vv = vv - 0.022 * (u + 4.4).powi(2); // the blade sweeps up to its point
        let hw = 0.75 + 0.1 * (u + 4.0);
        let tip = 0.75 * (u - 4.4) + 0.66 * (vv - 0.2);
        smax(smax(vv.abs() - hw, w.abs() - bl * (1.0 - 0.3 * (vv.abs() - 0.2)).clamp(0.75, 1.0), 0.25), smax(tip, -4.4 - u, 0.1), 0.25)
    };
    f.add(Func(blade, cc.c - V3::splat(6.5), cc.c + V3::splat(6.5)), 0.06);
    f.add(cc.cone([-4.2, 0.0, 0.0], [-7.2, -0.35, 0.1], 0.62, 0.8), 0.08);
    for u in [-5.0, -6.2] {
        // rivets
        f.add(cc.sphere([u, -0.15, 0.5], 0.4), 0.03);
    }
    // ---- leaves and a bromeliad
    for (x, y, yaw, l, w, ri) in [
        (13.4, -14.4, 60.0, 7.4, 1.9, 0.45),
        (-15.8, -12.0, 118.0, 7.6, 2.0, 0.5),
        (19.2, -7.2, 100.0, 6.2, 1.7, 0.45),
        (-20.4, 1.0, 80.0, 6.6, 1.8, 0.45),
        (-9.4, 19.6, 160.0, 6.0, 1.6, 0.45),
    ] {
        leaf(cfg, f, pt(x, y, 0.1), yaw, l, w, ri, rng.uniform(-0.12, 0.12));
    }
    for (ring, (m, l, up)) in [(7, 5.4, 0.9), (5, 4.4, 2.2)].into_iter().enumerate() {
        // a bromeliad: rosettes of arching strap leaves
        for i in 0..m {
            let a = 2.0 * PI * (i as f64 + 0.5 * ring as f64) / m as f64;
            let d = v(a.cos(), a.sin(), 0.0);
            let c0 = pt(17.6, 12.2, 0.4 + 0.5 * ring as f64);
            f.add(barlgura::lock(cfg, c0 + d * 0.3, d + UP * up, l, 0.95, UP.cross(d), d * 0.8 - UP * 0.55, 0.4, 11, 0.0), 0.12);
        }
    }
    for (x, y, q) in [(-19.6, -5.6, 1.1), (1.8, -14.2, 0.9), (-12.8, -16.8, 0.8), (20.6, -1.6, 0.9), (-3.4, 21.6, 0.9)] {
        f.add(
            Displace(
                Ellipsoid(pt(x, y, 0.2), v(q * 1.25, q, q * 0.85), rot(9.0, 12.0, 57.0 * x)),
                {
                    let nz = nz0.clone();
                    move |p: V3| 0.2 * nz.at(p)
                },
                0.3,
            ),
            0.2,
        );
    }
}

/// The maw: gullet, lips, fangs and tongue, set on the surface of the belly.
fn belly_mouth(cfg: &Cfg, f: &mut Field, snap: &Field, h: f64, belly: V3) {
    let mz = h + MOUTH_Z;
    // point and outward direction on the belly at angle a round the mouth (0 = its left corner), at k rim radii
    let rim = |a: f64, k: f64| {
        let (c, s) = (a.cos(), a.sin());
        let w = MOUTH_W * k * sign(c) * c.abs().powf(1.15);
        let q = v(BX + w, belly[1] - 1.0, mz + MOUTH_H * k * s);
        let p = snap.surface_point(q, v(0.0, -1.0, 0.0), 12.0).unwrap();
        (p, snap.grad(p, 0.4).unit())
    };
    let front = rim(0.0, 0.0).0;
    // creases of bare skin, spreading from the lips
    for i in 0..22 {
        let a = 2.0 * PI * (i as f64 + 0.5) / 22.0;
        let pts = [1.1, 1.26, 1.4].into_iter().map(|k| rim(a, k).0).collect::<Vec<_>>();
        f.add(Tube::new(&spline(&pts, 4), &linspace(0.62, 0.3, 9).collect::<Vec<_>>(), false), 0.4);
    }
    let n = 40;
    let aa = linspace(0.0, 2.0 * PI, n + 1).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &aa.iter().copied().map(|a| rim(a, 1.04).0 + rim(a, 1.0).1 * 0.1).collect::<Vec<_>>(),
            &[aa[..aa.len() - 1].iter().copied().map(|a| 1.0 + 0.1 * (7.0 * a).sin()).collect::<Vec<_>>(), vec![1.0]].concat(),
            false,
        ),
        0.4,
    ); // lips
    f.sub(Ellipsoid(front + v(0.0, 0.9, 0.0), v(MOUTH_W * 0.97, 7.6, MOUTH_H * 0.94), M3::ID), 0.35);
    // gullet: rings of muscle narrowing into the dark, and the gums
    for (k, y) in [(0.86, 4.0), (0.75, 5.4), (0.63, 6.4)] {
        f.add(
            Tube::new(
                &aa.iter().copied().map(|a| v(BX + MOUTH_W * k * a.cos(), front[1] + y, mz + MOUTH_H * k * a.sin())).collect::<Vec<_>>(),
                &vec![0.55; n + 1],
                false,
            ),
            0.3,
        );
    }
    f.add(Tube::new(&aa.iter().copied().map(|a| rim(a, 0.93).0 + v(0.0, 1.25, 0.0)).collect::<Vec<_>>(), &vec![0.7; n + 1], false), 0.35);
    for (row, (k, dy, l, r, m)) in [(0.97, 0.4, 2.1, 0.66, 20), (0.84, 2.2, 1.35, 0.5, 16)].into_iter().enumerate() {
        for i in 0..m {
            let a = 2.0 * PI * (i as f64 + 0.5) / m as f64;
            if (a.sin() + 1.0).abs() < (if row == 0 { 0.09 } else { 0.2 }) {
                // room for the tongue
                continue;
            }
            let (p, nr) = rim(a, k);
            let p = p + v(0.0, dy, 0.0);
            let inn = v(-a.cos() * 1.0, 0.0, -a.sin() * 0.75).unit();
            let ln = l * (1.0 + 0.22 * (2.0 * a).cos() + 0.18 * f64::powf(-1.0, i as f64));
            let q = p + inn * ln * 0.55 + nr * 0.55;
            barlgura::horn(cfg, f, &[p - inn * 0.3, q, p + inn * ln + nr * (if row == 0 { 0.45 } else { 0.1 })], r, 0.3, 0.12, 1.5, 6);
        }
    }
    // tongue, out over the lower lip and down
    let lo = rim(-PI / 2.0, 1.0).0;
    let pts = vec![
        v(BX + 0.1, front[1] + 8.4, mz - 2.2),
        v(BX - 0.1, front[1] + 4.0, mz - 3.4),
        lo + v(0.0, -0.3, 1.3),
        lo + v(0.35, -2.1, -0.6),
        lo + v(0.7, -2.2, -3.0),
        lo + v(0.2, -2.6, -5.2),
        lo + v(-0.8, -3.6, -6.4),
    ];
    let c = spline(&pts, 6);
    let u = linspace(0.0, 1.0, c.len()).collect::<Vec<_>>();
    let hw = u.iter().map(|&a| interp(a, &[0.0, 0.3, 0.6, 0.85, 1.0], &[1.5, 1.6, 1.45, 1.05, 0.5])).collect::<Vec<_>>();
    f.add(
        Loft::new(
            &c.iter()
                .copied()
                .zip(hw.iter().copied())
                .map(|(p, w)| [p[0], p[1], p[2], w, 0.62f64.max(0.44 * w), 0.62f64.max(0.44 * w)])
                .collect::<Vec<_>>(),
            Some(v(0.0, -1.0, 0.45)),
            40,
        ),
        0.12,
    );
    f.sub(
        Tube::new(
            &c[13..c.len() - 6].iter().copied().map(|p| p + v(0.0, -0.9, 0.5).unit() * 0.72).collect::<Vec<_>>(),
            &vec![cfg.pick(0.2, 0.28); c.len() - 19],
            false,
        ),
        0.12,
    );
}

/// Returns the height of the top of the skull.
fn head(cfg: &Cfg, f: &mut Field, hc: V3, mh: M3, rng: &mut Rng) -> f64 {
    let kk = Local::new(hc, mh, 1.22);
    let mut h = Vec::new();
    h.push(add(kk.ell([0.0, 0.4, 0.7], [3.4, 3.6, 3.1]), 0.0));
    for sx in [-1.0, 1.0] {
        h.push(add(kk.ell([sx * 1.95, -1.2, -1.0], [1.1, 1.7, 1.35]), 0.8)); // cheeks
    }
    h.push(add(kk.ell_r([0.0, -3.0, -1.1], [1.85, 2.3, 1.25], rot(8.0, 0.0, 0.0)), 0.7)); // muzzle
    let jaw = rot(20.0, 0.0, 0.0);
    h.push(add(kk.ell_r([0.0, -2.4, -3.15], [1.7, 2.5, 0.85], jaw), 0.4));
    h.push(sub(kk.ell_r([0.0, -3.9, -2.3], [1.5, 2.8, 0.85], rot(12.0, 0.0, 0.0)), 0.15));
    h.push(add(kk.ell_r([0.0, -3.0, -2.75], [0.8, 1.6, 0.35], jaw), 0.12));
    f.apply_ops(&h);
    let tube = |pts: &[V3], r: f64, k: f64, f: &mut Field| {
        f.add(
            Tube::new(&spline(&pts.iter().copied().map(|p| kk.at(p)).collect::<Vec<_>>(), 6), &vec![r; 6 * (pts.len() - 1) + 1], false),
            k,
        )
    };
    tube(&[v(-1.65, -2.7, -1.85), v(-1.25, -4.5, -1.8), v(0.0, -5.15, -1.7), v(1.25, -4.5, -1.8), v(1.65, -2.7, -1.85)], 0.42, 0.2, f);
    tube(&[v(-1.6, -2.4, -2.8), v(-1.25, -4.1, -3.3), v(0.0, -4.75, -3.5), v(1.25, -4.1, -3.3), v(1.6, -2.4, -2.8)], 0.42, 0.2, f);
    // the eye: ball, heavy lids, iris ring and pupil
    let e = v(0.0, -2.55, 1.35);
    f.sub(kk.sphere((e + v(0.0, -0.5, 0.0)).0, 1.75), 0.35);
    f.add(kk.sphere(e.0, 1.62), 0.04);
    let ax = v(0.0, -1.0, 0.06).unit();
    f.add(Ring(kk.at(e + ax * 1.42), (mh * ax).unit(), 0.82 * 1.22, cfg.pick(0.2, 0.26)), 0.06);
    f.sub(Ellipsoid(kk.at(e + ax * 1.72), v(0.36, 0.5, 0.72), mh), 0.05);
    for (sg, r, y) in [(1.0, 0.62, -0.95), (-1.0, 0.5, -0.85)] {
        // lids arch over and under the ball
        f.add(
            Tube::new(
                &spline(
                    &[
                        v(-1.85, -0.1, 0.05 * sg),
                        v(-1.15, y, 1.02 * sg),
                        v(0.0, y - 0.35, 1.32 * sg),
                        v(1.15, y, 1.02 * sg),
                        v(1.85, -0.1, 0.05 * sg),
                    ]
                    .into_iter()
                    .map(|q| kk.at(e + q))
                    .collect::<Vec<_>>(),
                    6,
                ),
                &vec![r; 25],
                false,
            ),
            0.18,
        );
    }
    f.add(
        Tube::new(
            &spline(
                &[v(-2.9, -1.3, 2.7), v(-1.6, -2.8, 3.2), v(0.0, -3.6, 2.75), v(1.6, -2.8, 3.2), v(2.9, -1.3, 2.7)]
                    .into_iter()
                    .map(|q| kk.at(q))
                    .collect::<Vec<_>>(),
                6,
            ),
            &vec![0.72; 25],
            false,
        ),
        0.6,
    ); // one brow
    for i in 0..3 {
        // frown over the snout
        tube(
            &[
                v(-1.3, -2.9 - 0.45 * i as f64, -0.45 - 0.12 * i as f64),
                v(0.0, -3.65 - 0.5 * i as f64, -0.28 - 0.12 * i as f64),
                v(1.3, -2.9 - 0.45 * i as f64, -0.45 - 0.12 * i as f64),
            ],
            0.3,
            0.14,
            f,
        );
    }
    f.add(kk.ell([0.0, -5.0, -0.7], [1.05, 0.65, 0.62]), 0.2); // nose
    for sx in [-1.0, 1.0] {
        f.sub(kk.ell_r([sx * 0.5, -5.6, -0.75], [0.3, 0.5, 0.26], rot(0.0, sx * 25.0, 0.0)), 0.08);
        let ea = kk.p(sx * 3.3, 0.9, 2.1); // small round ears
        let rm = mh * rot(0.0, sx * 25.0, sx * 20.0);
        f.add(Ellipsoid(ea, v(1.5, 0.85, 1.6), rm), 0.2);
        f.sub(Ellipsoid(ea + rm * v(sx * 0.15, -0.85, 0.1), v(0.85, 0.55, 0.95), rm), 0.12);
        barlgura::horn(
            cfg,
            f,
            &[kk.p(sx * 1.05, -4.5, -1.7), kk.p(sx * 1.15, -4.85, -2.7), kk.p(sx * 1.1, -4.7, -3.7)],
            0.6,
            0.3,
            0.06,
            1.8,
            6,
        );
        barlgura::horn(
            cfg,
            f,
            &[kk.p(sx * 0.4, -4.55, -3.45), kk.p(sx * 0.42, -4.75, -2.9), kk.p(sx * 0.42, -4.7, -2.45)],
            0.42,
            0.3,
            0.06,
            1.8,
            6,
        );
        for i in 0..3 {
            // folds from the corner of the mouth up the cheek
            tube(
                &[
                    v(sx * (1.55 + 0.35 * i as f64), -3.1 + 0.45 * i as f64, -2.1 + 0.1 * i as f64),
                    v(sx * (2.05 + 0.33 * i as f64), -2.6 + 0.5 * i as f64, -1.1 + 0.1 * i as f64),
                    v(sx * (1.9 + 0.4 * i as f64), -2.75 + 0.55 * i as f64, -0.2),
                ],
                0.28,
                0.16,
                f,
            );
        }
        for y in [-3.5, -2.8] {
            f.add(kk.cone([sx * 1.4, y, -1.85], [sx * 1.35, y, -2.5], 0.36, barlgura::tip(cfg, 0.3)), 0.04);
        }
    }
    // hair: crest swept back from the brow, ruff on the cheeks, beard
    for i in 0..6 {
        for j in (-3..4).map(|i| i as f64) {
            let x = j * 0.85 + 0.4 * (i % 2) as f64 + rng.uniform(-0.12, 0.12);
            let y = -2.4 + 1.05 * i as f64 + 0.2 * j.abs();
            let z = 0.7 + 3.1 * 0.04f64.max(1.0 - (x / 3.5).powi(2) - ((y - 0.4) / 3.7).powi(2)).sqrt();
            let nr = v(x / 3.4f64.powi(2), (y - 0.4) / 3.6f64.powi(2), (z - 0.7) / 3.1f64.powi(2)).unit();
            let tg = perp(v(x * 0.25, 1.0, -0.2), nr);
            f.add(
                barlgura::lock(
                    cfg,
                    kk.p(x, y, z) - mh * nr * 0.3,
                    mh * (tg + nr * 0.45),
                    rng.uniform(3.6, 4.8),
                    0.85,
                    mh * nr.cross(tg),
                    mh * (tg - UP * 0.5),
                    0.42,
                    11,
                    rng.uniform(-0.1, 0.1),
                ),
                0.1,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        for i in 0..7 {
            let q = v(sx * (3.25 - 0.12 * i as f64), 0.6 - 0.55 * i as f64, 0.6 - 0.62 * i as f64);
            for b in [0.0, 1.0] {
                f.add(
                    barlgura::lock(
                        cfg,
                        kk.at(q + v(sx * -0.1 * b, 0.9 * b, -0.5 * b)),
                        mh * v(sx * 0.8, 0.35, -0.6),
                        rng.uniform(3.4, 4.6),
                        0.85,
                        mh * v(0.2, 1.0, 0.0),
                        mh * v(sx * 0.12, 0.25, -1.0),
                        0.42,
                        11,
                        0.1,
                    ),
                    0.12,
                );
            }
        }
    }
    for j in (-2..3).map(|i| i as f64) {
        f.add(
            barlgura::lock(
                cfg,
                kk.p(j * 0.62, -3.4 + 0.25 * j.abs(), -3.7),
                mh * v(j * 0.15, -0.3, -1.0),
                4.2 - 0.5 * j.abs(),
                0.75,
                mh * v(1.0, 0.0, 0.0),
                mh * v(0.0, 0.35, -1.0),
                0.42,
                11,
                0.1,
            ),
            0.12,
        );
    }
    kk.p(0.0, 0.4, 3.8)[2]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1540;
    let dd = DIAM;
    let (r_b, h, r_top) = base_dims(dd);
    let mut f = Field::new(v(-r_b - 0.4, -r_b - 0.4, h - 0.7), v(r_b + 0.4, r_b + 0.4, h + 50.0), cfg.vox(0.185));
    let pt = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut rng = Rng::new(seed);
    let nz = Arc::new(Noise3::new(1.0, seed));
    // ---- trunk: heavy hips, hanging paunch, sloping shoulders
    let (pelvis, belly, chest) = (pt(BX, 4.6, 12.2), pt(BX, 1.4, 16.8), pt(BX, 0.6, 25.6));
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(pelvis, v(7.6, 6.2, 6.4), M3::ID), 0.0));
    ops.push(add(Ellipsoid(belly, v(8.4, 7.6, 7.8), M3::ID), 1.6));
    ops.push(add(Ellipsoid(chest, v(7.0, 5.6, 6.0), rot(10.0, 0.0, 0.0)), 2.2));
    ops.push(add(Ellipsoid(chest + v(0.0, 1.8, 3.4), v(6.0, 4.2, 3.4), M3::ID), 1.6)); // hump
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(chest + v(sx * 3.0, -4.2, 1.6), v(3.2, 1.8, 2.3), rot(0.0, sx * 16.0, 0.0)), 0.6));
    }
    let tail = spline(&[pelvis + v(0.0, 3.6, -2.6), pt(BX + 0.3, 12.6, 5.0), pt(BX + 1.0, 16.6, 2.2), pt(BX + 2.2, 20.0, 1.5)], 6);
    ops.push(add(Tube::new(&tail, &linspace(3.5, 1.3, tail.len()).collect::<Vec<_>>(), true), 1.2));
    let mut legs = Vec::new();
    for sx in [-1.0, 1.0] {
        let hip = pelvis + v(sx * 4.2, -0.6, -1.2);
        let (kn, an) = (pt(BX + sx * 8.6, -1.6, 8.6), pt(BX + sx * 7.9, 1.6, 2.6));
        legs.push([hip, kn, an]);
        ops.push(add(muscle(hip - (kn - hip).unit() * 1.8, kn + (kn - hip).unit() * 0.8, 4.0, 3.9, 0.5), 1.2));
        ops.push(add(Sphere(kn, 2.7), 0.8));
        ops.push(add(Cone(kn, an, 2.6, 2.1), 0.6));
    }
    // ---- arms: left hooked round the trunk, right raised
    let mut arms = Vec::new();
    let (w_l, w_r) = (pt(9.4, -2.2, 27.4), pt(-15.4, -4.8, 32.8));
    for (sh, wr, pole) in [(chest + v(7.0, -0.2, 2.6), w_l, v(0.35, -0.7, -1.0)), (chest + v(-7.0, -0.2, 2.8), w_r, v(-0.8, 0.5, -0.9))] {
        let el = undead::ik(sh, wr, 8.6, 9.4, pole);
        arms.push([sh, el, wr]);
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        ops.push(add(Sphere(sh, 3.5), 1.4));
        ops.push(add(muscle(sh - u * 2.2, el + u * 0.8, 3.2, 3.2, 0.5), 0.8));
        ops.push(add(Cone(sh, el, 2.7, 2.2), 0.6));
        ops.push(add(Sphere(el, 2.3), 0.5));
        ops.push(add(muscle(el - vv * 0.8, el + vv * 7.6, 2.8, 2.8, 0.5), 0.6));
        ops.push(add(Cone(el, wr, 2.3, 1.85), 0.5));
    }
    let hc = pt(BX - 0.5, -6.2, 32.4);
    ops.push(add(Cone(chest + v(0.0, 0.6, 3.0), hc + v(0.0, 2.0, -0.4), 4.6, 3.6), 1.4));
    f.apply_ops(&ops);
    let snap = Field { d: f.d.clone(), ..f };
    // ---- coat
    let mz = h + MOUTH_Z;
    let bare = |p: V3| {
        // skin round the maw, and above it as far as a lock would hang down over it
        p[1] < belly[1] - 2.0 && ((p[0] - BX) / (MOUTH_W * 1.42)).powi(2) + ((p[2] - mz - 3.0) / (MOUTH_H + 4.6)).powi(2) < 1.0
    };
    let trunk_skip = |a: V3, b: V3| {
        let snap = &snap;
        move |t: f64, d: V3| snap.surface_point(a + (b - a) * t, d, 10.0).is_none_or(bare)
    };
    let (a, b) = (chest + v(0.0, 0.8, 4.6), belly + v(0.0, 0.6, 1.0));
    barlgura::coat(cfg, &mut f, &snap, &mut rng, a, b, 7, 26, v(0.0, 0.12, -1.0), 5.8, 1.0, 10.0, &trunk_skip(a, b), 0.6, 0.3);
    let (a, b) = (belly + v(0.0, 0.6, 0.4), pelvis + v(0.0, 0.2, -3.0));
    barlgura::coat(cfg, &mut f, &snap, &mut rng, a, b, 6, 26, v(0.0, 0.12, -1.0), 5.4, 1.0, 10.0, &trunk_skip(a, b), 0.6, 0.3);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = arms[usize::from(sx < 0.0)];
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        let inn = v(-sx, 0.0, 0.0);
        for i in 0..75 {
            // cap of the shoulder
            let d = (v(0.35 * sx, 0.35 * (i % 2) as f64, 0.7) + V3(std::array::from_fn(|_| rng.normal(0.0, 0.5)))).unit();
            let p0 = snap.surface_point(sh, d, 7.0);
            if let Some(p0) = p0 {
                let tg = perp(u - UP * 0.4 + V3::splat(0.001), d);
                f.add(
                    barlgura::lock(
                        cfg,
                        p0 - d * 0.3,
                        tg + d * 0.3,
                        rng.uniform(4.2, 5.6),
                        0.95,
                        d.cross(tg),
                        (tg - UP * 0.5 - d * 0.2).unit(),
                        0.42,
                        11,
                        0.1,
                    ),
                    0.08,
                );
            }
        }
        barlgura::coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            sh,
            el,
            4,
            13,
            u * 0.6 - UP * 0.5,
            5.0,
            0.95,
            5.0,
            &|_: f64, d: V3| d.dot(inn) > 0.7,
            0.7,
            0.3,
        );
        let hang = if sx > 0.0 { vv } else { -vv * 0.35 - UP * 0.65 };
        barlgura::coat(cfg, &mut f, &snap, &mut rng, el - vv * 1.0, wr - vv * 0.6, 5, 13, hang, 4.8, 0.95, 4.4, &|_, _| false, 0.9, 0.3);
        let [hip, kn, an] = legs[usize::from(sx > 0.0)];
        barlgura::coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            hip + (kn - hip).unit() * 1.0,
            kn,
            4,
            14,
            (kn - hip).unit() * 0.3 - UP * 0.8,
            4.6,
            0.95,
            5.2,
            &|_: f64, d: V3| d.dot(inn) > 0.75,
            0.5,
            0.3,
        );
        barlgura::coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            kn + (an - kn) * 0.05,
            an - (an - kn) * 0.3,
            3,
            13,
            an - kn,
            3.2,
            0.9,
            4.2,
            &|t: f64, d: V3| t > 0.4 && d[1] < -0.2,
            0.5,
            0.3,
        ); // the heel stays bare
    }
    barlgura::coat(
        cfg,
        &mut f,
        &snap,
        &mut rng,
        tail[2],
        tail[tail.len() - 2],
        6,
        12,
        tail[tail.len() - 1] - tail[4],
        4.2,
        0.9,
        5.0,
        &|_: f64, d: V3| d[2] < -0.45,
        0.35,
        0.3,
    );
    barlgura::coat(
        cfg,
        &mut f,
        &snap,
        &mut rng,
        hc + v(0.0, 2.6, 0.4),
        chest + v(0.0, 1.6, 5.0),
        4,
        18,
        v(0.0, 1.0, -0.4),
        5.6,
        1.0,
        7.5,
        &|_: f64, d: V3| d[2] < -0.5,
        0.5,
        0.45,
    );
    // ---- hands and feet
    claw_hand(cfg, &mut f, w_l, v(1.0, 0.05, 0.1), v(0.0, 1.0, -0.1), 1.0, &[0.1, 0.5], 1.55, 0.3, 7.0);
    claw_hand(cfg, &mut f, w_r, v(-0.12, -0.25, 1.0), v(0.25, -1.0, -0.1), 1.08, &[0.05, 0.3], 1.5, 0.42, 7.0);
    for sx in [-1.0, 1.0] {
        let [_, _, an] = legs[usize::from(sx > 0.0)];
        let d = v(sx * 0.28, 1.0, 0.0).unit(); // toes to the rear
        let s = d.cross(UP);
        let m = M3([s, d, UP]);
        let g = v(an[0], an[1], h + 1.2);
        f.add(Ellipsoid(g - d * 1.7 + UP * 0.35, v(2.25, 2.1, 1.7), m), 0.7); // heel, to the front
        f.add(Ellipsoid(g + d * 2.4, v(2.6, 3.9, 1.25), m), 0.7);
        for i in 0..3 {
            // creases round the heel
            let z = 0.5 + 0.55 * i as f64;
            f.sub(
                Tube::new(
                    &linspace(0.6, PI - 0.6, 9)
                        .map(|t| g - d * 1.7 + UP * (z - 0.9) + (s * t.cos() * 2.35 - d * t.sin() * 2.2))
                        .collect::<Vec<_>>(),
                    &vec![cfg.pick(0.16, 0.2); 9],
                    false,
                ),
                0.15,
            );
        }
        for i in [-1.0, 0.0, 1.0] {
            let e = (d + s * 0.26 * i).unit();
            let q = g + d * (5.2 - 0.4 * i.abs()) + s * 1.7 * i;
            f.add(Cone(q, q + e * 1.6, 1.05, 0.95), 0.25);
            f.add(Sphere(q + e * 1.0 + UP * 0.25, 1.0), 0.2);
            let c = q + e * 2.0;
            barlgura::horn(
                cfg,
                &mut f,
                &[c, c + e * 1.6 + UP * 0.35, c + e * 3.0 - UP * 0.15, c + e * 3.9 - UP * 0.75],
                0.75,
                0.3,
                0.05,
                1.8,
                6,
            );
        }
    }
    belly_mouth(cfg, &mut f, &snap, h, belly);
    let head_top = head(cfg, &mut f, hc, rot(6.0, 0.0, -8.0), &mut rng) - h;
    // ---- hide: fine grain on the bare skin
    f.map(|p, d| if d.abs() < 0.4 { d + 0.05 * nz.at(p * 1.1) } else { d });
    base_props(cfg, &mut f, h, &nz, &mut rng);
    if cfg.fdm {
        f.map(|_, d| d - GROW);
    }
    f.map(|p, d| {
        let rad = p[0].hypot(p[1]);
        let d = d.max(h - 0.6 - p[2]);
        let d = if p[2] < h + 1.3 { d.max(rad - (r_top - 0.3)) } else { d };
        d.max(rad - (r_b - 0.05))
    });
    f.fill_voids();
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let all = base.union(&f.to_solid()?);
    Ok(Built { pieces: vec![("", largest(all))], info: vec![("head_top", head_top)] })
}
