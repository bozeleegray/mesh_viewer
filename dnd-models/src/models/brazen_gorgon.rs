//! Brazen Gorgon, Large, 50 mm base: a hollow bull of brass, a walking furnace built by the followers of Moloch,
//! charging with its ribs thrown open and a victim caught in the fire inside.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, grain};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Local, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// Points on the Bezier curve with control points P.
/// Elliptical drum from a to b: radii (across, up) ra at a and rb at b; `up` fixes the second axis; r rounds the edges.
struct Lame {
    a: V3,
    b: V3,
    ra: [f64; 2],
    rb: [f64; 2],
    m: M3,
    r: f64,
}

fn axes(direction: V3, up: V3) -> M3 {
    let (u, v, w) = frame(direction, up);
    M3([u, v, w])
}

/// A lame whose second axis is the vertical one.
fn lame(a: V3, b: V3, ra: [f64; 2], rb: [f64; 2], r: f64) -> Lame {
    Lame { a, b, ra, rb, m: axes(b - a, UP), r }
}

/// A round drum of one radius.
fn drum(a: V3, b: V3, radius: f64, r: f64) -> Lame {
    lame(a, b, [radius; 2], [radius; 2], r)
}

impl Prim for Lame {
    fn bbox(&self) -> (V3, V3) {
        let [x, y] = [0, 1].map(|i| self.ra[i].max(self.rb[i]));
        let e = V3([0, 1, 2].map(|i| self.m.0[0][i].abs() * x + self.m.0[1][i].abs() * y));
        (self.a.min(self.b) - e, self.a.max(self.b) + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, t]) = self.m.inv(p - self.a);
        let l = (self.b - self.a).len();
        let s = (t / l).clamp(0.0, 1.0);
        let [rx, ry] = [0, 1].map(|i| self.ra[i] + (self.rb[i] - self.ra[i]) * s);
        let k0 = (x / rx).hypot(y / ry);
        let k1 = (x / (rx * rx)).hypot(y / (ry * ry)) + 1e-6;
        let side = if k0 < 1e-3 { -rx.min(ry) } else { k0 * (k0 - 1.0) / k1 } + self.r;
        let cap = (t - l / 2.0).abs() - l / 2.0 + self.r;
        side.max(0.0).hypot(cap.max(0.0)) + side.max(cap).min(0.0) - self.r
    }
}

/// Points on the Bezier curve with control points pp.
fn curve(pp: &[V3], n: usize) -> Vec<V3> {
    let at = |t: f64| {
        let mut q = pp.to_vec();
        while q.len() > 1 {
            q = q.windows(2).map(|w| w[0] * (1.0 - t) + w[1] * t).collect();
        }
        q[0]
    };
    linspace(0.0, 1.0, n).map(at).collect()
}

fn tube(f: &mut Field, pts: &[V3], r0: f64, r1: f64) {
    let rs = linspace(r0, r1, pts.len()).collect::<Vec<_>>();
    for i in 0..pts.len() - 1 {
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), if i == 0 { 0.0 } else { 0.05 });
    }
}

fn rivet(cfg: &Cfg, f: &mut Field, p: V3, r: f64) {
    f.add(Sphere(p, cfg.r_feature(r)), 0.05);
}

/// One tongue of fire: a fat root drawn up into an S-bent point.
fn flame(cfg: &Cfg, f: &mut Field, p: V3, h: f64, r: f64, lean: V3, rng: &mut Rng, k: f64) {
    let side = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0).unit() * 0.22 * h;
    let pts =
        curve(&[p, p + v(0.0, 0.0, 0.4 * h) + side, p + v(0.0, 0.0, 0.7 * h) + lean * 0.5 - side, p + v(0.0, 0.0, h) + lean], 9);
    let rs = [0.85, 1.0, 0.98, 0.88, 0.74, 0.6, 0.45, 0.3, 0.0].map(|q| q * r);
    let tip = cfg.tip(cfg.pick(0.28, 0.45));
    for i in 0..8 {
        f.add(Cone(pts[i], pts[i + 1], rs[i].max(tip), rs[i + 1].max(tip)), if i == 0 { k } else { 0.15 });
    }
}

/// A clump of fire: one tall tongue with two shorter ones licking off its root at different heights.
fn fire(cfg: &Cfg, f: &mut Field, p: V3, h: f64, r: f64, lean: V3, rng: &mut Rng, k: f64) {
    flame(cfg, f, p, h, r, lean, rng, k);
    let a0 = rng.uniform(0.0, 2.0 * PI);
    for [a, q] in [[a0, 0.68_f64], [a0 + rng.uniform(1.9, 2.9), 0.48]] {
        let o = v(a.cos(), a.sin(), 0.0);
        flame(cfg, f, p + o * r * 0.75, h * q, r * 0.75, lean * q + o * r * 0.7, rng, 0.45);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1108;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 37.0), cfg.vox(0.145));
    // body shells: lames overlapping toward the tail, each wider at its rear lip
    let mut shell = |keys: [[f64; 4]; 4]| {
        const FLARE: f64 = 0.5;
        let ks = keys.map(|k| k[0]);
        let at = |y: f64| [1, 2, 3].map(|j| interp(y, &ks, &keys.map(|k| k[j])));
        let ys = linspace(ks[0], ks[3], 5).collect::<Vec<_>>();
        for (y0, y1) in ys.windows(2).map(|w| (w[0], w[1])) {
            let ([z0, w0, h0], [z1, w1, h1]) = (at(y0), at(y1));
            let ends = ([w0 - 0.05, h0 - 0.05], [w1 + FLARE, h1 + FLARE]);
            f.add(lame(vv(0.0, y0 - 0.3, z0), vv(0.0, y1 + 0.35, z1), ends.0, ends.1, 0.25), 0.0);
            for a in linspace(-115.0, 115.0, 9).map(f64::to_radians) {
                let q = 0.62;
                let [z, w, h] = [(z0, z1), (w0, w1), (h0, h1)].map(|(s, e)| (1.0 - q) * s + q * e);
                let p = vv((w + FLARE * q) * a.sin(), y0 + (y1 - y0) * q, z + (h + FLARE * q) * a.cos());
                rivet(cfg, &mut f, p, 0.34);
            }
        }
    };
    shell([[-12.0, 21.0, 4.3, 5.0], [-9.5, 20.8, 5.9, 6.8], [-6.5, 20.3, 6.8, 7.7], [-3.4, 19.6, 6.9, 7.5]]);
    shell([[7.4, 19.0, 6.7, 6.8], [10.0, 19.0, 6.6, 6.7], [13.0, 18.8, 5.6, 6.0], [15.6, 18.6, 3.7, 4.5]]);
    f.add(Ellipsoid(vv(0.0, 15.0, 18.6), v(3.8, 2.6, 4.6), M3::ID), 0.15); // domed rump plate
    for [y, z, w, h] in [[-3.2, 19.6, 7.4, 8.0], [7.2, 19.0, 7.2, 7.4]] {
        // the hoops framing the cage
        f.add(lame(vv(0.0, y - 0.75, z), vv(0.0, y + 0.75, z), [w, h], [w, h], 0.35), 0.0);
        for a in linspace(0.0, 2.0 * PI, 16 + 1).take(16) {
            for s in [-1.0, 1.0] {
                rivet(cfg, &mut f, vv((w - 0.9) * a.sin(), y + s * 0.72, z + (h - 0.9) * a.cos()), 0.34);
            }
        }
    }
    // spine beam and its hinge knuckles
    f.add(Cuboid(vv(0.0, 2.0, 26.0), v(1.5, 6.5, 1.0), 0.3, M3::ID), 0.1);
    for y in linspace(-10.5, 13.0, 11) {
        // ridge of keeled plates from the withers to the rump
        let z = interp(y, &[-11.0, -6.5, -3.0, 7.0, 13.5], &[26.2, 28.0, 27.3, 26.4, 24.6]);
        f.add(Cuboid(vv(0.0, y, z), v(cfg.pick(0.6, 0.75), 1.05, 1.5), 0.3, rot(-24.0, 0.0, 0.0)), 0.15);
    }
    // fire trough under the cage: a half drum, hollowed, with a rolled rim
    f.add(lame(vv(0.0, -3.6, 17.5), vv(0.0, 7.6, 17.0), [6.5, 6.2], [6.5, 6.2], 0.2), 0.0);
    f.sub(Cuboid(vv(0.0, 2.0, 21.9), v(9.0, 4.55, 7.0), 0.3, M3::ID), 0.0);
    f.sub(lame(vv(0.0, -2.4, 17.6), vv(0.0, 6.4, 17.1), [5.1, 4.8], [5.1, 4.8], 0.6), 0.0);
    f.add(Cuboid(vv(0.0, 2.0, 26.0), v(1.5, 6.5, 1.0), 0.3, M3::ID), 0.05); // the beam again, past the cut
    for s in [-1.0, 1.0] {
        f.add(Cone(vv(s * 6.0, -3.0, 15.2), vv(s * 6.0, 7.0, 15.2), 0.85, 0.85), 0.15);
    }
    for y in [-1.6, 2.0, 5.6] {
        // straps round the trough
        for a in arange(100.0, 261.0, 8.0).map(f64::to_radians) {
            f.add(
                Cuboid(vv(6.5 * a.sin(), y, 17.2 + 6.2 * a.cos()), v(0.75, 0.55, 0.35), 0.15, rot(0.0, a.to_degrees(), 0.0)),
                0.05,
            );
        }
    }
    // ribs
    let rr = cfg.pick(0.72, 0.8);
    for (i, y) in [-1.3, 0.9, 3.1, 5.3].into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            // hinge barrels
            f.add(drum(vv(s * 1.9, y - 0.8, 26.3), vv(s * 1.9, y + 0.8, 26.3), 1.05, 0.2), 0.08);
        }
        let a = curve(&[vv(-1.9, y, 26.3), vv(-7.6, y, 27.2), vv(-9.0, y, 19.5), vv(-6.1, y, 15.0)], 16); // right: shut
        tube(&mut f, &a, rr, rr);
        let fan = (i as f64 - 1.5) * 0.55; // left: swung up and out, spreading like fingers
        let tip = 0.8 * (1.5 - (i as f64 - 1.5).abs());
        let b = curve(
            &[vv(1.9, y, 26.3), vv(5.0, y + 0.3 * fan, 33.0), vv(12.5 + tip, y + fan, 33.5), vv(13.6 + tip, y + 1.5 * fan, 25.6)],
            18,
        );
        tube(&mut f, &b[..12], rr, rr);
        tube(&mut f, &b[11..], rr, cfg.tip(cfg.pick(0.3, 0.45)));
        for q in [b[5], b[9]] {
            // collars
            f.add(Sphere(q, rr + 0.27), 0.1);
        }
        for q in [a[5], a[10]] {
            f.add(Sphere(q, rr + 0.27), 0.1);
        }
    }
    // the fire in the trough
    let n2 = Arc::new(Noise3::new(1.3, seed + 3));
    f.add(Displace(Ellipsoid(vv(0.0, 2.0, 14.0), v(5.6, 5.0, 1.9), M3::ID), grain([(0.45, &n2)]), 0.5), 0.3);
    for [x, y, h, r, lx] in [
        [-3.9, -1.0, 8.0, 1.25, -0.6],
        [-4.3, 2.0, 9.5, 1.4, -0.4],
        [-3.9, 5.0, 8.2, 1.3, -0.8],
        [-1.6, 0.0, 10.5, 1.4, 0.2],
        [-1.4, 4.2, 10.0, 1.5, -0.3],
        [2.0, 5.3, 8.5, 1.3, 1.2],
        [4.4, 5.2, 5.6, 1.1, 1.4],
        [4.6, -1.6, 4.8, 1.0, 1.4],
        [1.5, -1.5, 7.0, 1.2, 0.3],
    ] {
        fire(cfg, &mut f, vv(x, y, 13.6), h, r, v(lx, 0.9, 0.0), &mut rng, 0.3);
    }
    // neck and head
    let neck = curve(&[vv(0.0, -10.5, 21.6), vv(0.0, -13.0, 21.8), vv(0.0, -15.0, 19.6)], 5);
    for i in 0..4 {
        let (r0, r1) = (4.5 - 0.42 * i as f64, 4.35 - 0.42 * i as f64);
        let d = (neck[i + 1] - neck[i]).unit();
        f.add(lame(neck[i] - d * 0.5, neck[i + 1] + d * 0.3, [r0 - 0.25, r0 + 0.3], [r1 + 0.25, r1 + 0.75], 0.25), 0.0);
    }
    let hd = Local { c: vv(0.0, -16.0, 19.3), r: rot(24.0, 0.0, 0.0) * rot(0.0, 6.0, 8.0), s: 0.98 };
    f.add(hd.ell(v(0.0, 0.0, 0.0), v(3.1, 3.0, 2.9), M3::ID), 0.3);
    f.add(hd.cone(v(0.0, -1.0, 0.0), v(0.0, -5.3, -0.8), 2.45, 1.85), 0.5);
    f.add(hd.ell(v(0.0, -5.7, -0.9), v(2.2, 1.5, 1.65), M3::ID), 0.35); // muzzle
    f.sub(hd.cuboid(v(0.0, -4.8, -2.7), v(3.2, 3.2, 0.75), 0.2, rot(12.0, 0.0, 0.0)), 0.0); // the mouth
    f.add(hd.cone(v(0.0, 0.2, -2.6), v(0.0, -5.0, -4.7), 1.85, 1.35), 0.2); // jaw
    f.add(hd.cone(v(0.0, -1.0, -2.0), v(0.0, -3.6, -3.0), 1.5, 0.9), 0.3); // fire in the mouth
    for s in [-1.0, 1.0] {
        f.add(hd.cone(v(s * 0.7, -3.4, -3.0), v(s * 0.95, -6.4, -3.1), 0.75, cfg.r_feature(0.35)), 0.3);
        f.add(hd.cone(v(s * 2.45, 0.3, -1.6), v(s * 1.6, -2.6, -3.3), 0.75, 0.6), 0.2); // jaw strut
        f.add(hd.ell(v(s * 2.65, 0.4, -1.5), v(0.6, 1.25, 1.25), M3::ID), 0.05); // jaw hinge disc
        f.add(hd.sphere(v(s * 3.2, 0.4, -1.5), cfg.r_feature(0.45)), 0.05);
        f.sub(hd.ell(v(s * 2.15, -2.9, 0.3), v(0.95, 1.25, 0.75), rot(24.0, 0.0, s * 14.0)), 0.1); // hollow slanted eye
        f.add(hd.sphere(v(s * 1.6, -2.95, 0.25), cfg.r_feature(0.48)), 0.05); // ember in it
                                                                              // brow plate
        f.add(hd.cuboid(v(s * 1.7, -2.3, 1.75), v(0.9, 1.35, cfg.pick(0.34, 0.5)), 0.3, rot(20.0, s * 24.0, s * 20.0)), 0.1);
        f.sub(hd.ell(v(s * 1.15, -6.95, -0.6), v(0.55, 0.75, 0.5), M3::ID), 0.12); // nostril
        for j in 0..3 {
            // cheek rivets
            let q = hd.p(v(s * 0.2, -3.9 - 0.9 * j as f64, -0.9));
            if let Some(p) = f.surface_point(q, hd.r * v(s, 0.0, 0.0), 4.0) {
                rivet(cfg, &mut f, p, 0.3);
            }
        }
        f.add(hd.cone(v(s * 2.6, 0.8, 0.6), v(s * 5.0, 1.8, -0.5), 0.85, cfg.r_feature(0.4)), 0.2); // ear
                                                                                                    // horns: out, then hard
                                                                                                    // forward and up
        let hp = curve(&[v(s * 2.0, 0.3, 1.7), v(s * 7.6, 1.6, 0.8), v(s * 10.0, -2.6, 3.8), v(s * 6.2, 0.2, 9.6)], 20)
            .into_iter()
            .map(|q| hd.p(q))
            .collect::<Vec<_>>();
        let rs = linspace(0.0, 1.0, 20)
            .map(|t| interp(t, &[0.0, 0.5, 1.0], &[1.6, 1.15, cfg.tip(cfg.pick(0.32, 0.48))]))
            .collect::<Vec<_>>();
        for i in 0..19 {
            f.add(Cone(hp[i], hp[i + 1], rs[i], rs[i + 1]), if i == 0 { 0.2 } else { 0.03 });
        }
        for i in [3, 6, 9] {
            // bands
            f.add(
                drum(hp[i] - (hp[i + 1] - hp[i]).unit() * 0.4, hp[i] + (hp[i + 1] - hp[i]).unit() * 0.4, rs[i] + 0.32, 0.15),
                0.0,
            );
        }
    }
    // flame sigil on the forehead: a tall tongue between two short ones
    for (x, _, l) in [(0.0, 0.0, 2.5), (-0.95, 0.0, 1.4), (0.95, 0.0, 1.4)] {
        let (q0, q1) = (hd.p(v(x * 0.5, -2.9, 2.0)), hd.p(v(x * 1.5, -2.9 + l, 2.85)));
        f.add(Cone(q0, q1, cfg.r_feature(0.5), cfg.r_feature(0.3)), 0.12);
    }
    // nose ring
    f.add(Ring(hd.p(v(0.0, -7.35, -2.0)), (hd.r * v(0.0, -0.75, 0.5).unit()).unit(), 1.25, cfg.pick(0.38, 0.52)), 0.08);
    // flues on the hump
    for s in [-1.0, 1.0] {
        let (a, b) = (vv(s * 3.3, -6.6, 25.5), vv(s * 4.6, -4.6, 31.0));
        let d = (b - a).unit();
        f.add(lame(a, b, [1.25; 2], [1.15; 2], 0.15), 0.2);
        f.add(drum(b - d * 0.9, b, 1.6, 0.2), 0.0);
        f.add(drum(a + d * 1.9, a + d * 2.6, 1.55, 0.2), 0.0);
        f.sub(drum(b - d * 0.9, b + d * 0.5, 0.95, 0.1), 0.0);
        fire(cfg, &mut f, b - d * 1.0, 5.2, 0.95, v(s * 0.5, 2.8, 0.0), &mut rng, 0.1);
    }
    // legs: plated columns on hinge discs
    let disc = |f: &mut Field, p: V3, r: f64, s: f64, w: f64| {
        f.add(drum(p - v(w, 0.0, 0.0), p + v(w, 0.0, 0.0), r, 0.3), 0.0);
        f.add(drum(p, p + v(s * (w + 0.35), 0.0, 0.0), r * 0.62, 0.2), 0.0);
        f.add(Sphere(p + v(s * (w + 0.25), 0.0, 0.0), cfg.r_feature(r * 0.3)), 0.05);
    };
    let segment = |f: &mut Field, a: V3, b: V3, r0: f64, r1: f64, n: usize| {
        let pp = linspace(0.0, 1.0, n + 1).map(|t| a + (b - a) * t).collect::<Vec<_>>();
        let r = linspace(r0, r1, n + 1).collect::<Vec<_>>();
        let d = (b - a).unit();
        let up = v(0.0, -1.0, 0.0);
        for i in 0..n {
            f.add(
                Lame {
                    a: pp[i] - d * 0.25,
                    b: pp[i + 1] + d * 0.25,
                    ra: [r[i] - 0.1, r[i] * 1.15 - 0.1],
                    rb: [r[i + 1] + 0.32, r[i + 1] * 1.15 + 0.32],
                    m: axes(pp[i + 1] + d * 0.25 - (pp[i] - d * 0.25), up),
                    r: 0.22,
                },
                0.0,
            );
        }
    };
    let hoof = |f: &mut Field, c: V3, down: V3, fwd: V3| {
        let down = down.unit();
        let fwd = (fwd - down * fwd.dot(down)).unit();
        let sd = down.cross(fwd);
        f.add(drum(c - down * 0.6, c + down * 0.5, 1.85, 0.25), 0.0);
        f.add(
            Lame {
                a: c + down * 0.2,
                b: c + down * 3.0 + fwd * 0.5,
                ra: [1.55, 1.75],
                rb: [2.2, 2.6],
                m: axes(c + down * 3.0 + fwd * 0.5 - (c + down * 0.2), fwd),
                r: 0.3,
            },
            0.1,
        );
        f.sub(Cuboid(c + down * 2.0 + fwd * 2.7, v(cfg.pick(0.3, 0.38), 1.7, 2.4), 0.1, M3([sd, fwd, sd.cross(fwd)])), 0.1);
    };
    let z3 = 3.0; // fetlock height of a hoof standing flat
    let fwd = v(0.0, -1.0, 0.0);
    // side, shoulder / hip, (stifle), knee / hock, fetlock, hoof direction
    let legs = vec![
        (-1.0, vec![vv(-6.0, -7.4, 18.5), vv(-6.5, -9.6, 10.6), vv(-6.5, -8.8, z3)], v(0.0, 0.0, -1.0)),
        (1.0, vec![vv(6.0, -7.4, 18.5), vv(6.5, -13.2, 13.2), vv(6.5, -11.3, 7.2)], v(0.0, 0.72, -0.7)),
        (-1.0, vec![vv(-5.6, 11.2, 18.6), vv(-6.4, 9.0, 12.2), vv(-6.2, 15.4, 8.6), vv(-6.2, 14.4, z3)], v(0.0, 0.0, -1.0)),
        (1.0, vec![vv(5.6, 11.2, 18.6), vv(6.4, 7.4, 12.4), vv(6.2, 12.6, 8.0), vv(6.2, 10.6, z3)], v(0.0, 0.0, -1.0)),
    ];
    for (s, jt, dn) in legs {
        f.add(Ellipsoid(jt[0], v(2.6, 3.8, 4.6), rot(12.0, 0.0, 0.0)), 0.25); // shoulder / haunch plate
        f.add(Ellipsoid(jt[0] + v(s * 0.7, 0.0, 0.6), v(2.5, 2.8, 3.4), rot(12.0, 0.0, 0.0)), 0.0);
        for a in linspace(0.0, 2.0 * PI, 10 + 1).take(10) {
            let q = jt[0] + v(0.0, 3.25 * a.cos(), 0.4 + 4.0 * a.sin());
            if let Some(p) = f.surface_point(q - v(s * 1.0, 0.0, 0.0), v(s, 0.0, 0.0), 6.0) {
                rivet(cfg, &mut f, p, 0.34);
            }
        }
        let rads = if jt.len() == 3 { vec![2.7, 2.0, 1.45] } else { vec![2.9, 2.2, 1.6, 1.4] };
        for i in 0..jt.len() - 1 {
            segment(&mut f, jt[i], jt[i + 1], rads[i], rads[i + 1], if i == 0 || jt.len() == 3 { 3 } else { 2 });
        }
        for i in 1..jt.len() - 1 {
            disc(&mut f, jt[i], rads[i] + 0.45, s, 1.75);
        }
        hoof(&mut f, jt[jt.len() - 1], dn, fwd);
        if dn[1] == 0.0 {
            // burning hoofprints
            let c = jt[jt.len() - 1];
            for a in [35.0_f64, 95.0, 160.0, 215.0].into_iter().map(f64::to_radians) {
                // trailing behind the hoof
                let q = v(c[0] + 2.5 * a.cos(), c[1] + 2.6 * a.sin(), hh + 0.1);
                fire(cfg, &mut f, q, rng.uniform(2.6, 4.4), 0.8, v(0.0, 1.5, 0.0), &mut rng, 0.5);
            }
        }
    }
    // tail: a chain of brass drums ending in a flame-shaped blade
    let tl = curve(&[vv(0.0, 15.0, 20.5), vv(0.5, 20.5, 23.0), vv(7.5, 21.0, 21.5), vv(10.6, 17.6, 15.0)], 10);
    for i in 0..9 {
        let r = 1.35 - 0.055 * i as f64;
        let d = (tl[i + 1] - tl[i]).unit();
        f.add(lame(tl[i] - d * 0.35, tl[i + 1] + d * 0.3, [r - 0.2; 2], [r + 0.15; 2], 0.2), 0.0);
    }
    let e = (tl[tl.len() - 1] - tl[tl.len() - 2]).unit();
    for [off, l] in [[0.0, 4.4], [0.9, 3.0], [-0.9, 3.0]] {
        let o = v(-0.3, 1.0, 0.0) * off;
        f.add(Cone(tl[tl.len() - 1], tl[tl.len() - 1] + e * l * 0.45 + o * 1.3, 0.8, 0.85), 0.2);
        f.add(
            Cone(
                tl[tl.len() - 1] + e * l * 0.45 + o * 1.3,
                tl[tl.len() - 1] + e * l + o * 0.9,
                0.85,
                cfg.tip(cfg.pick(0.3, 0.45)),
            ),
            0.1,
        );
    }
    // the victim, half out over the rim
    let (pel, chest, hc) = (vv(2.2, 1.6, 15.6), vv(6.6, 1.2, 19.2), vv(9.5, 0.7, 22.1));
    let ax = (chest - pel).unit();
    let mm = M3([v(0.0, 1.0, 0.0).cross(ax), v(0.0, 1.0, 0.0), ax]);
    f.add(Cone(pel, chest - ax * 1.2, 1.9, 1.7), 0.3);
    f.add(Ellipsoid(chest - ax * 0.4, v(1.55, 2.6, 2.5), mm), 0.6);
    for s in [-1.0, 1.0] {
        // thighs vanish into the coals
        f.add(Cone(pel + v(0.0, s * 1.0, 0.0), vv(-0.6, 1.6 + s * 1.7, 14.2), 1.25, 1.0), 0.3);
    }
    for t in [-1.6, -0.6, 0.4] {
        // folds of the shirt
        f.sub(Ring(chest + ax * (t - 1.6), (ax + v(0.0, 0.25 * t, 0.0)).unit(), 2.0, 0.16), 0.1);
    }
    f.add(Cone(chest + ax * 1.4, hc - ax * 0.8, 0.95, 0.85), 0.3);
    let h_r = rot(0.0, 0.0, 78.0) * rot(-14.0, 0.0, 0.0); // face toward +x, thrown back
    let h = Local { c: hc + v(0.3, 0.0, 0.4), r: h_r, s: 1.0 };
    f.add(h.ell(v(0.0, 0.15, 0.35), v(1.42, 1.65, 1.6), M3::ID), 0.2);
    f.add(h.ell(v(0.0, -0.4, -0.85), v(1.05, 1.1, 1.25), M3::ID), 0.35);
    f.sub(h.ell(v(0.0, -1.6, -1.15), v(0.48, 0.75, 0.62), M3::ID), 0.08); // the scream
    f.add(h.cone(v(0.0, -1.4, 0.35), v(0.0, -1.68, -0.15), 0.24, 0.3), 0.15);
    for s in [-1.0, 1.0] {
        f.sub(h.ell(v(s * 0.6, -1.6, 0.3), v(0.42, 0.42, 0.26), M3::ID), 0.1);
        f.add(h.cone(v(s * 0.2, -1.4, 0.72), v(s * 1.05, -1.15, 0.85), 0.24, 0.24), 0.12);
        f.add(h.ell(v(s * 1.42, 0.2, -0.05), v(0.32, 0.4, 0.55), M3::ID), 0.1);
    }
    for a in arange(0.0, 360.0, 40.0).map(f64::to_radians) {
        // hair blown back by the heat
        let q = v(a.cos() * 0.95, 0.75, 0.75 + 0.85 * a.sin());
        f.add(h.cone(q, q + v(0.2 * a.cos(), 0.95, 0.3 + 0.2 * a.sin()), 0.65, 0.42), 0.15);
    }
    // arms: the left claws at the air, the right is braced on the rim
    let sh = [-1.0, 1.0].into_iter().map(|s| chest + ax * 0.9 + v(0.0, s * 2.3, 0.0)).collect::<Vec<_>>();
    let (el, ha) = (vv(12.0, -2.8, 18.6), vv(14.6, -4.4, 22.2));
    f.add(Sphere(sh[0], 1.2), 0.4);
    f.add(Cone(sh[0], el, 1.1, 0.85), 0.3);
    f.add(Cone(el, ha, 0.85, 0.62), 0.15);
    let (u, vvv, w) = frame(ha - el, UP);
    f.add(Ellipsoid(ha + w * 0.5, v(0.95, 0.5, 0.95), M3([u, vvv, w])), 0.2);
    for (_, a) in [-42.0_f64, -14.0, 14.0, 42.0].into_iter().map(f64::to_radians).enumerate() {
        let q = ha + w * 0.9 + u * 0.75 * a.sin() * 1.4;
        let m = q + (w * a.cos() + u * a.sin()) * 0.95;
        f.add(Cone(q, m, cfg.r_feature(0.33), cfg.r_feature(0.32)), 0.1);
        f.add(Cone(m, m + (w * 0.6 + u * a.sin() * 0.6 + vvv * 0.55) * 0.9, cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.05);
    }
    f.add(Cone(ha + w * 0.3 - u * 0.5, ha + w * 0.8 - u * 1.5 + vvv * 0.5, cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.1);
    let (el2, ha2) = (vv(9.6, 4.9, 17.6), vv(6.6, 4.4, 16.1));
    f.add(Sphere(sh[1], 1.2), 0.4);
    f.add(Cone(sh[1], el2, 1.1, 0.85), 0.3);
    f.add(Cone(el2, ha2, 0.85, 0.65), 0.15);
    f.add(Ellipsoid(ha2, v(0.9, 1.15, 0.6), M3::ID), 0.2);
    // on the floor: sword, shield, skull, broken stone
    let g = 0.35;
    let c = vv(15.6, -5.6, g + 0.45); // shield, lying on a stone
    let sr = rot(14.0, -10.0, 30.0);
    let ez = sr.0[2];
    f.add(drum(c - ez * 0.5, c + ez * 0.4, 4.0, 0.25), 0.0);
    f.add(Ring(c + ez * 0.4, ez.unit(), 3.65, 0.4), 0.05);
    f.add(Ellipsoid(c + ez * 0.4, v(1.25, 1.25, 1.0), sr), 0.1);
    for a in linspace(0.0, 2.0 * PI, 8 + 1).take(8) {
        rivet(cfg, &mut f, c + sr * v(2.4 * a.cos(), 2.4 * a.sin(), 0.45), 0.34);
    }
    f.add(Displace(Ellipsoid(c - v(0.0, 0.0, 0.9), v(3.2, 3.2, 1.0), M3::ID), grain([(0.2, &n2)]), 0.2), 0.1);
    let (a, b) = (vv(13.0, 4.0, g + 0.35), vv(19.4, 11.6, g + 0.35)); // sword
    let d = (b - a).unit();
    let br = M3([d.cross(v(0.0, 0.0, 1.0)), d, v(0.0, 0.0, 1.0)]);
    f.add(Cuboid((a + b) / 2.0, v(0.85, (b - a).len() / 2.0, 0.45), 0.2, br), 0.0);
    f.add(Cone(b - d * 0.4, b + d * 1.2, 0.75, 0.35), 0.1);
    f.add(Cuboid(a, v(2.1, 0.5, 0.6), 0.25, br), 0.0);
    f.add(Cone(a, a - d * 2.4, 0.55, 0.55), 0.0);
    f.add(Sphere(a - d * 2.7, 0.8), 0.05);
    let s = Local { c: vv(-13.5, -13.2, 1.55), r: rot(0.0, 0.0, -35.0) * rot(14.0, 8.0, 0.0), s: 1.0 }; // skull
    f.add(s.ell(v(0.0, 0.4, 0.3), v(1.55, 1.9, 1.55), M3::ID), 0.0);
    f.add(s.cuboid(v(0.0, -1.0, -0.9), v(0.95, 0.85, 0.9), 0.35, M3::ID), 0.3);
    for q in [-1.0, 1.0] {
        f.sub(s.ell(v(q * 0.65, -1.5, 0.05), v(0.48, 0.6, 0.45), M3::ID), 0.08);
        f.add(s.ell(v(q * 1.15, -0.8, -0.45), v(0.4, 0.85, 0.3), M3::ID), 0.12);
    }
    f.sub(s.ell(v(0.0, -1.85, -0.6), v(0.24, 0.5, 0.32), M3::ID), 0.05);
    for q in [-0.4, 0.0, 0.4] {
        f.sub(s.cone(v(q, -2.0, -1.3), v(q, -2.0, -2.0), 0.11, 0.11), 0.0);
    }
    for (x, y, r) in
        [(-16.5, 2.0, 2.0), (-19.0, 5.2, 1.3), (-15.8, -2.2, 1.2), (1.0, 20.2, 1.6), (10.5, -18.0, 1.5), (-1.5, -20.0, 1.1)]
    {
        let rrr = rot(rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0), rng.uniform(0.0, 90.0));
        f.add(Displace(Cuboid(vv(x, y, 0.35 * r), v(r, 0.75 * r, 0.7 * r), 0.2, rrr), grain([(0.12, &n2)]), 0.15), 0.05);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.fill_voids();
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let top = fig.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(base.union(&fig), &[("top", top)])
}
