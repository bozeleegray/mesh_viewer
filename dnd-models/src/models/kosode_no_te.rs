//! Kosode-no-te, Medium, 25 mm base: the kimono hands of Japanese folklore (Toriyama Sekien). An empty kosode hangs
//! spread on its lacquered ikō rack; pale, bony hands reach out of both sleeves and a third creeps out of the hem. With
//! it: a clothes chest, a mirror and a candle stand. Base (flagstone): a dark room floor.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::undead::{on_base, spline};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

/// A long, bony hand from the wrist along d, palm normal up: wrist bones, knuckles, long nails.
fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, d: V3, up: V3, spread: f64) {
    let (d, up) = (d.unit(), up.unit());
    let side = d.cross(up).unit();
    let palm = wrist + d * 0.7;
    ops.push(add(Ellipsoid(palm, v(0.55, 0.65, cfg.pick(0.28, 0.42)), M3([side, d, up])), 0.1));
    for o in [-0.25, 0.25] {
        ops.push(add(Sphere(wrist + side * o + up * 0.12, cfg.pick(0.24, 0.36)), 0.06)); // wrist bones
    }
    let fr = cfg.pick(0.28, 0.46);
    for k in 0..4 {
        let o = k as f64 - 1.5;
        let b = palm + side * o * 0.28 + d * 0.45;
        let fd = (d + side * o * 0.15 * spread).unit();
        let q = spline(&[b, b + fd * 0.8 + up * 0.15, b + fd * 1.4 - up * 0.2, b + fd * 1.7 - up * 0.6], 2);
        ops.push(add(Tube::new(&q, &[fr; 7], false), 0.04));
        for c in [b, q[2], q[4]] {
            ops.push(add(Sphere(c + up * 0.05, fr * 1.25), 0.04)); // knuckles
        }
        ops.push(add(Cone(q[6], q[6] + (q[6] - q[5]).unit() * 0.45, fr, cfg.r_feature(0.2)), 0.03)); // long nail
    }
    let t = palm - side * 0.5;
    let q = spline(&[t, t - side * 0.5 + d * 0.4, t - side * 0.6 + d * 0.9], 2);
    ops.push(add(Tube::new(&q, &[fr; 5], false), 0.04)); // thumb
    ops.push(add(Cone(q[4], q[4] + (q[4] - q[3]).unit() * 0.45, fr, cfg.r_feature(0.12)), 0.03));
}

/// The hanging cloth: y of its middle surface over (x, z), for the body and for the sleeves.
#[derive(Clone, Copy)]
struct Cloth {
    g: f64,
    y: f64,
    top: f64,
    thick: f64,
}

impl Cloth {
    /// 0 at the bar, 1 at the hem.
    fn drop(&self, z: f64) -> f64 {
        ((self.top - z) / 11.0).clamp(0.0, 1.0)
    }
    fn body_y(&self, x: f64, z: f64) -> f64 {
        let u = self.drop(z);
        self.y + 0.3 * (x * 2.1 + 0.6 * (z * 0.7).sin()).sin() * u + 0.25 * (x * 0.9 + 1.0).sin() * u * u
    }
    fn sleeve_y(&self, x: f64, z: f64) -> f64 {
        let x = x.abs();
        // dragged forward where the arms come out
        let twist = -1.1 * (-((x - 5.0).powi(2) / 1.4 + (z - (self.g + 8.9)).powi(2) / 1.2)).exp();
        self.y + 0.18 * (z * 1.8 + x).sin() + twist - 0.3 * ((self.g + 11.0 - z) / 3.0).clamp(0.0, 1.0)
    }
    /// Lower edge of the sleeves, sagging.
    fn sleeve_z(&self, x: f64) -> f64 {
        self.g + 8.0 - 0.7 * (((x.abs() - 2.6) / 4.0).clamp(0.0, 1.0) * PI).sin()
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = p;
        let half = 2.6 + 0.6 * self.drop(z);
        let hem = self.g + 2.3 - 0.3 * (x * 1.3).sin();
        let body = (x.abs() - half).max((y - self.body_y(x, z)).abs() - self.thick).max(z - self.top).max(hem - z);
        let sleeve = ((x.abs() - 4.6).abs() - 2.0).max((y - self.sleeve_y(x, z)).abs() - self.thick);
        body.min(sleeve.max(z - self.top).max(self.sleeve_z(x) - z)) * 0.8
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let (_, h, r_top) = base_dims(DIAM);
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let g = h + 0.2;
    let mut ops = Vec::new();

    // ikō rack: two posts on feet, crossbar with upturned ends
    let yb = 2.5;
    let post = fp(0.35, 0.47);
    for x in [-6.0, 6.0] {
        ops.push(add(Cuboid(v(x, yb, g + 0.3), v(0.45, 2.2, post), 0.1, M3::ID), 0.03));
        ops.push(add(Cuboid(v(x, yb, g + 7.0), v(post, post, 7.0), 0.05, M3::ID), 0.03));
    }
    let bar = fp(0.38, 0.48);
    ops.push(add(Cuboid(v(0.0, yb, g + 13.6), v(6.2, bar, bar), 0.05, M3::ID), 0.03));
    for sx in [-1.0, 1.0] {
        let q = spline(&[v(sx * 6.0, yb, g + 13.6), v(sx * 7.3, yb, g + 13.8), v(sx * 8.0, yb, g + 14.6)], 2);
        ops.push(add(Tube::new(&q, &[bar; 5], false), 0.05));
    }
    ops.push(add(Cuboid(v(0.0, yb, g + 11.0), v(6.0, fp(0.3, 0.47), fp(0.3, 0.47)), 0.05, M3::ID), 0.03)); // lower bar

    // the kosode hanging spread over the bar
    let yk = yb - 0.55;
    let cloth = Cloth { g, y: yk, top: g + 13.3, thick: fp(0.38, 0.56) };
    ops.push(add(Func(move |p| cloth.at(p), v(-7.0, yk - 2.4, g + 1.5), v(7.0, yk + 1.2, g + 13.6)), 0.1));
    let hem = cloth.thick + 0.06;
    for sx in [-1.0, 1.0] {
        // rolled hems down the body's side edges and along the sleeves' lower edges
        let side: Vec<V3> = linspace(g + 2.5, g + 11.0, 10)
            .map(|z| {
                let x = sx * (2.6 + 0.6 * (cloth.top - z) / 11.0 - 0.05);
                v(x, cloth.body_y(x, z), z)
            })
            .collect();
        ops.push(add(Tube::new(&side, &[hem; 10], false), 0.1));
        let low: Vec<V3> = linspace(2.8, 6.5, 9)
            .map(|x| {
                let z = cloth.sleeve_z(x) + 0.05;
                v(sx * x, cloth.sleeve_y(x, z), z)
            })
            .collect();
        ops.push(add(Tube::new(&low, &[hem; 9], false), 0.1));
    }
    ops.push(add(Tube::new(&[v(-6.6, yb, g + 13.45), v(6.6, yb, g + 13.45)], &[fp(0.62, 0.66); 2], false), 0.15)); // cloth over the bar
    let collar = [v(-1.0, yk - 0.35, g + 13.3), v(-0.2, yk - 0.45, g + 7.5), v(0.6, yk - 0.45, g + 2.4)];
    ops.push(add(Tube::new(&collar, &[fp(0.35, 0.5); 3], false), 0.08)); // collar band, front edge
    ops.push(add(Cuboid(v(0.0, yk - 0.05, g + 2.4), v(3.2, fp(0.5, 0.6), 0.35), 0.1, M3::ID), 0.05)); // hem band

    // a raised cherry-blossom pattern, with a branch
    #[rustfmt::skip]
    let blossoms = [(-1.9, 11.4), (-0.6, 9.8), (1.7, 10.8), (2.2, 7.6), (-2.0, 6.2), (0.9, 5.0), (-0.8, 3.6), (2.4, 3.4),
                    (-4.4, 11.6), (4.0, 11.9), (5.6, 10.4), (-5.4, 9.7f64)];
    for (x, z) in blossoms {
        let z = g + z;
        let y = if f64::abs(x) > 2.9 { cloth.sleeve_y(x, z) } else { cloth.body_y(x, z) };
        let c = v(x, y - cloth.thick, z);
        for k in 0..5 {
            let a = k as f64 * TAU / 5.0 + x;
            let petal = v(fp(0.24, 0.3), fp(0.14, 0.22), fp(0.18, 0.26));
            ops.push(add(Ellipsoid(c + v(a.cos(), 0.0, a.sin()) * 0.3, petal, rot(0.0, -a.to_degrees(), 0.0)), 0.04));
        }
        ops.push(add(Sphere(c + v(0.0, -0.08, 0.0), fp(0.13, 0.22)), 0.03));
    }
    let branch: Vec<V3> = linspace(0.0, 1.0, 9)
        .map(|t| {
            let (x, z) = (-2.6 + 4.8 * t, g + 4.0 + 6.0 * t + 0.6 * (t * 6.0).sin());
            v(x, cloth.body_y(x, z) - cloth.thick + 0.05, z)
        })
        .collect();
    ops.push(add(Tube::new(&branch, &[fp(0.14, 0.4); 9], false), 0.05));
    for sx in [-1.0, 1.0] {
        // sleeve cuffs, rolled and twisted toward the reaching arms
        let q = v(sx * 4.3, yk - 0.6, g + 9.0);
        ops.push(add(Tube::new(&[q, q + v(sx * 0.8, -0.7, -0.4), v(sx * 5.8, yk - 0.9, g + 8.4)], &[fp(0.45, 0.5); 3], false), 0.08));
    }

    // the pale, bony hands reaching out
    let arm = |a, b| [a, b, fp(0.3, 0.47), fp(0.28, 0.47), fp(0.27, 0.47)];
    for sx in [-1.0, 1.0] {
        let cuff = v(sx * 5.0, yk - 0.7, g + 8.8);
        let el = cuff + v(sx * 0.4, -1.6, -0.3);
        let wr = el + v(sx * 0.3, -1.8, 0.6);
        ops.push(add(Tube::new(&spline(&[cuff, el, wr], 2), &arm(fp(0.38, 0.5), fp(0.33, 0.48)), false), 0.1));
        hand(cfg, &mut ops, wr, v(sx * 0.25, -1.0, 0.35), v(0.0, 0.3, 1.0), 1.0);
    }
    let hm = v(1.0, yk - 0.6, g + 2.4); // a third hand creeping from the hem toward the floor
    let wr = hm + v(0.3, -1.6, -1.4);
    let q = spline(&[hm, hm + v(0.1, -0.9, -0.3), wr], 2);
    ops.push(add(Tube::new(&q, &arm(fp(0.36, 0.5), fp(0.32, 0.48)), false), 0.1));
    hand(cfg, &mut ops, wr, v(0.2, -1.0, -0.15), v(0.0, 0.1, 1.0), 1.6);

    // lacquered clothes chest and a mirror stand
    let (ch, m) = (v(-6.0, -5.0, g), rot(0.0, 0.0, 20.0));
    ops.push(add(Cuboid(ch + v(0.0, 0.0, 1.3), v(2.0, 1.4, 1.3), 0.15, m), 0.03));
    ops.push(add(Cuboid(ch + v(0.0, 0.0, 2.7), v(2.15, 1.55, fp(0.2, 0.47)), 0.1, m), 0.03));
    for z in [0.8, 1.8] {
        ops.push(sub(Cuboid(ch + v(0.48 * 0.3, -1.4 * 0.95, z), v(1.6, 0.12, fp(0.08, 0.15)), 0.02, m), 0.01));
    }
    let ms = v(6.3, -5.0, g);
    ops.push(add(Cuboid(ms + v(0.0, 0.0, 0.4), v(1.2, 0.9, fp(0.4, 0.47)), 0.1, M3::ID), 0.03));
    ops.push(add(Tube::new(&[ms + v(0.0, 0.0, 0.8), ms + v(0.0, 0.0, 3.0)], &[fp(0.3, 0.48); 2], false), 0.03));
    ops.push(add(Ellipsoid(ms + v(0.0, 0.0, 4.0), v(1.1, fp(0.45, 0.6), 1.1), M3::ID), 0.05)); // round mirror
    ops.push(add(Ring(ms + v(0.0, -0.2, 4.0), v(0.0, 1.0, 0.0), 1.05, fp(0.28, 0.45)), 0.02));

    // a candle stand (shokudai) lighting the scene
    let cs = v(-1.8, -7.2, g);
    let at = |x, y, z| cs + v(x, y, z);
    for a in [90f64, 210.0, 330.0] {
        let (s, c) = a.to_radians().sin_cos();
        ops.push(add(Tube::new(&[at(0.0, 0.0, 0.9), at(c, s, 0.15)], &[fp(0.29, 0.47); 2], false), 0.05)); // tripod feet
    }
    ops.push(add(Tube::new(&[at(0.0, 0.0, 0.8), at(0.0, 0.0, 5.2)], &[fp(0.3, 0.47); 2], false), 0.04)); // stem
    ops.push(add(Sphere(at(0.0, 0.0, 2.6), 0.4), 0.08)); // knop
    let half = fp(0.28, 0.46);
    let pan = move |p: V3| ((p[0] - cs[0]).hypot(p[1] - cs[1]) - 0.9).max((p[2] - cs[2] - 5.3).abs() - half);
    ops.push(add(Func(pan, at(-1.1, -1.1, 4.5), at(1.1, 1.1, 6.0)), 0.05)); // drip pan
    ops.push(add(Tube::new(&[at(0.0, 0.0, 5.4), at(0.0, 0.0, 6.6)], &[fp(0.32, 0.5), fp(0.3, 0.5)], false), 0.05)); // candle
    ops.push(add(Tube::new(&[at(0.25, -0.2, 6.4), at(0.33, -0.27, 5.7)], &[fp(0.2, 0.3), fp(0.18, 0.3)], false), 0.05)); // wax
    ops.push(add(Cone(at(0.0, 0.0, 6.85), at(0.0, 0.0, 7.6), fp(0.3, 0.5), cfg.r_feature(0.1)), 0.1)); // flame

    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(0.07));
    f.apply_ops(&ops);
    let solid = on_base(cfg, f, DIAM, Style::Flagstone, 4747)?;
    Ok(Built { info: vec![("head_top", g + 14.8 - h)], ..solid.into() })
}
