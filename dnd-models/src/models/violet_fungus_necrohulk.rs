//! Violet Fungus Necrohulk (#1055), Large plant, 50 mm base, no SRD stat block: a colony of violet fungi that walks in a
//! heap of rot. A club of fused skulls is raised for a slam, the other arm knuckles over the floor on root fingers, and
//! an adventurer is grafted to the chest up to the waist, screaming.
//! Heap: matted roots, dead leaves and bones over the carcass; an ox skull on the shoulder, a beast's ribs with toadstools
//! and a skull behind them, a shield, a sword, a boot and a hand sunk in it. Colony: one great cap in place of a head,
//! gilled caps in a crowd over the back, bracket fungi, whipping tendrils. Base: cavern floor, stalagmites, slime, mycelium,
//! a dropped torch.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::person;
use crate::kits::sculpt::*;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, RoundCone, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const ID: M3 = M3::ID;
const SIDES: [f64; 2] = [-1.0, 1.0];

// joints over the base top; x > 0 is its left
const CORE: V3 = v(0.0, 2.0, 23.0);
const CROWN: V3 = v(-3.6, -8.2, 32.4);
const R_LEG: [V3; 4] = [v(-5.0, 2.5, 13.5), v(-8.6, -2.4, 9.0), v(-9.2, -4.4, 4.5), v(-9.6, -5.4, 0.4)];
const L_LEG: [V3; 4] = [v(5.5, 4.0, 13.0), v(9.6, 3.6, 9.0), v(9.6, 7.4, 4.5), v(9.4, 8.6, 0.4)];
const R_ARM: [V3; 4] = [v(-9.0, 1.5, 29.5), v(-16.6, 2.4, 33.4), v(-18.0, -1.6, 39.0), v(-14.6, -6.4, 44.5)];
const L_ARM: [V3; 4] = [v(10.0, 0.5, 27.5), v(17.0, 0.2, 21.5), v(18.4, -4.4, 14.0), v(14.0, -9.0, 6.4)];
const CLUB: V3 = v(-13.2, -8.4, 47.0);
const WAIST: V3 = v(5.2, -7.4, 15.4);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let up = UP * h;
    let mut o = vec![cavern(h, r_top)];
    let trunk = vec![trunk(h)];
    let skin = Skin { f: Field::from_ops(&trunk, 0.4, 1.0), c: CORE + up };
    o.extend(trunk);
    limbs(cfg, h, &mut o);
    matting(cfg, &skin, &mut o);
    belly(cfg, h, &mut o);
    relics(cfg, &skin, &mut o);
    club(cfg, h, &mut o);
    captive(cfg, h, &mut o);
    colony(cfg, h, &skin, &mut o);
    whips(cfg, &skin, &mut o);
    floor(cfg, h, &mut o);
    Ok(finish(cfg, DIAM, 0.15, cfg.pick(0.06, 0.11), &o)?.into())
}

/// Frame whose -Y points along dir and whose Z leans toward up.
fn facing(dir: V3, up: V3) -> M3 {
    let y = dir.unit() * -1.0;
    let z = (up - y * up.dot(y)).unit();
    M3([y.cross(z), y, z])
}

/// Direction at an azimuth from the front (positive toward its left) and an elevation, degrees.
fn ray(az: f64, el: f64) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin())
}

/// Surface of the trunk, to plant things on.
struct Skin {
    f: Field,
    c: V3,
}

impl Skin {
    fn at(&self, az: f64, el: f64) -> (V3, V3) {
        let d = ray(az, el);
        on(&self.f, self.c, d, 30.0).unwrap_or((self.c + d * 9.0, d))
    }
}

// ---------------------------------------------------------------- heap
fn rough(seed: u64, a: f64, b: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let (n1, n2, n3) = (Noise3::new(4.2, seed), Noise3::new(1.5, seed + 1), Noise3::new(0.62, seed + 2));
    move |p| a * n1.at(p) + b * n2.at(p) + 0.3 * b * n3.at(p)
}

fn trunk(h: f64) -> Op {
    let q = |x: f64, y: f64, z: f64| v(x, y, z + h);
    let lumps = Blend(
        vec![
            Box::new(Ellipsoid(q(0.0, 3.0, 14.6), v(8.6, 7.4, 6.6), ID)),
            Box::new(Ellipsoid(q(0.0, 1.0, 21.5), v(9.6, 8.4, 8.0), rot(12.0, 0.0, 0.0))),
            Box::new(Ellipsoid(q(-0.4, 1.6, 28.0), v(12.4, 8.4, 6.8), rot(14.0, 4.0, 0.0))),
            Box::new(Ellipsoid(q(0.8, 5.4, 31.6), v(8.6, 6.6, 6.0), ID)),
            Box::new(RoundCone(q(-2.0, -3.0, 28.6), CROWN + UP * (h - 1.0), 4.4, 2.5)),
        ],
        2.6,
    );
    add(Displace(lumps, rough(1055, 1.5, 0.65), 2.2), 0.0)
}

/// Strands wound round a limb.
fn rope(cfg: &Cfg, path: &[V3], radii: &[f64], n: usize, turns: f64, r: f64, seed: f64, o: &mut Vec<Op>) {
    let p = spline(path, 6);
    let rr = ramp(radii, p.len());
    let last = p.len() - 1;
    for j in 0..n {
        let w0 = TAU * (j as f64 + 0.3 * (seed + 2.3 * j as f64).sin()) / n as f64;
        let pts: Vec<V3> = (0..=last)
            .map(|k| {
                let t = k as f64 / last as f64;
                let d = p[(k + 1).min(last)] - p[k.saturating_sub(1)];
                let m = basis(d.unit(), v(0.31, 0.95, 0.05));
                let a = w0 + TAU * turns * t + 0.35 * (7.0 * t + seed * 1.7 + j as f64).sin();
                p[k] + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (rr[k] * 0.96)
            })
            .collect();
        let q = r * (0.8 + 0.35 * (seed + 1.9 * j as f64).sin().abs());
        o.push(add(crate::sdf::Tube::new(&pts, &ramp(&[q, q * 1.15, q * 0.8], pts.len()), false), cfg.pick(0.14, 0.2)));
    }
}

fn limbs(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let up = |a: &[V3]| a.iter().map(|p| *p + UP * h).collect::<Vec<_>>();
    let sets: [(&[V3], [f64; 4], usize, f64, u64); 4] = [
        (&R_LEG, [5.2, 4.3, 3.6, 4.0], 8, 0.45, 11),
        (&L_LEG, [5.2, 4.4, 3.5, 3.9], 8, -0.4, 13),
        (&R_ARM, [5.0, 3.9, 3.2, 3.4], 7, 0.55, 17),
        (&L_ARM, [5.0, 3.9, 3.2, 3.6], 7, -0.5, 19),
    ];
    for (path, r, n, turns, seed) in sets {
        let p = up(path);
        o.push(add(Displace(vine(&p, &r), rough(seed, 0.8, 0.45), 1.2), 1.4));
        rope(cfg, &p, &r, n, turns, 0.72, seed as f64, o);
    }
    // feet: a mat of roots that grips the floor
    let mut rng = Rng::new(1056);
    for (c, turn, n) in [(R_LEG[3], -90.0, 8), (L_LEG[3], 90.0, 8)] {
        let c = c + UP * h;
        for i in 0..n {
            let a = f64::to_radians(turn + 360.0 * i as f64 / n as f64 + rng.uniform(-12.0, 12.0));
            let d = v(a.cos(), a.sin(), 0.0);
            let s = v(-a.sin(), a.cos(), 0.0) * rng.uniform(-1.3, 1.3);
            let len = rng.uniform(6.6, 8.4);
            let pts = [c + d * 2.4 + UP * 3.0, c + d * 4.0 + UP * 1.2 + s * 0.3, c + d * (0.78 * len) + UP * 0.75 + s, c + d * len + UP * 0.35 - s * 0.4];
            o.push(add(Displace(vine(&pts, &[1.5, 1.35, 0.95, 0.55]), rough(1060, 0.2, 0.18), 0.3), 0.5));
        }
    }
    // left hand: knuckles down, five root fingers
    let w = L_ARM[3] + UP * h;
    o.push(add(Displace(Ellipsoid(w + v(-0.3, -1.4, -1.6), v(4.2, 3.6, 3.5), rot(20.0, 0.0, -12.0)), rough(1061, 0.7, 0.4), 1.0), 1.2));
    for (i, (dx, dy, len)) in [(-0.95, -0.35, 6.6), (-0.62, -0.8, 8.0), (-0.12, -1.0, 8.2), (0.42, -0.85, 6.6), (0.85, -0.2, 4.6)].into_iter().enumerate() {
        let d = v(dx, dy, 0.0).unit();
        let len = linspace(len, 3.5, 20).find(|len| (w + d * (len + 1.9) - UP * w[2]).len() < 23.0).unwrap_or(3.5);
        let s = v(-d[1], d[0], 0.0) * if i % 2 == 0 { 0.5 } else { -0.6 };
        let k = w + d * 3.0 + UP * 0.4 - UP * 1.6;
        let tip = v(w[0], w[1], h) + d * len;
        let pts = [w + d * 1.4 - UP * 1.4, k + d * 0.6, k + d * (0.3 * len) - UP * 2.0 + s, tip + UP * 0.8, tip + d * 1.3 + UP * 0.45 + s];
        o.push(add(vine(&pts, &[1.6, 1.55, 1.25, 0.95, 0.55]), 0.35));
        o.push(add(Ellipsoid(k + d * 0.5 + UP * 0.3, v(1.75, 1.75, 1.45), ID), 0.5));
        for t in [0.35, 0.6] {
            let p = spline(&pts, 10)[(40.0 * t) as usize];
            o.push(add(Ellipsoid(p + UP * 0.55, v(0.75, 0.6, 0.4), rot(0.0, 0.0, 40.0 * i as f64)), 0.15));
        }
    }
}

/// Roots, dead leaves and bones over the trunk.
fn matting(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1057);
    for i in 0..26 {
        let mut az = 360.0 * i as f64 / 26.0 + rng.uniform(-6.0, 6.0);
        let drift = rng.uniform(-9.0, 9.0);
        let (e0, e1) = (rng.uniform(25.0, 68.0), rng.uniform(-62.0, -30.0));
        let pts: Vec<V3> = linspace(e0, e1, 9)
            .map(|el| {
                az += drift + rng.uniform(-7.0, 7.0);
                let (p, n) = skin.at(az, el);
                p + n * 0.12
            })
            .collect();
        let r = rng.uniform(0.5, 0.95);
        o.push(add(vine(&pts, &[r * 0.75, r, r * 1.1, r * 0.8]), 0.2));
    }
    let n = cfg.pick(130.0, 40.0) as usize;
    for _ in 0..n {
        let (p, nn) = skin.at(rng.uniform(-180.0, 180.0), rng.uniform(-45.0, 62.0));
        let down = v(rng.uniform(-0.7, 0.7), rng.uniform(-0.7, 0.7), -1.0).unit();
        leaf(cfg, p + nn * 0.5, down, nn, rng.uniform(0.95, 1.45), o);
    }
    for (az, el, len, tilt) in [(-62.0, 8.0, 5.0, 50.0), (88.0, -28.0, 5.2, -20.0), (150.0, -20.0, 5.6, 30.0), (-150.0, -34.0, 5.4, -40.0), (-20.0, -58.0, 4.4, 0.0), (55.0, -50.0, 4.8, 65.0)] {
        let (p, n) = skin.at(az, el);
        let t = basis(n, UP);
        let a = f64::to_radians(tilt);
        let d = (n * 0.75 + t.0[0] * a.sin() + t.0[1] * a.cos() * 0.6).unit();
        o.extend(person::bone(cfg, p - d * 2.0, p + d * len * 0.62, 0.5, 1.0));
    }
}

/// Dead leaf from its middle c, its tip toward `dir`, flat on a surface of normal n.
fn leaf(cfg: &Cfg, c: V3, dir: V3, n: V3, s: f64, o: &mut Vec<Op>) {
    let d = (dir - n * dir.dot(n) + n * 0.12).unit();
    let m = basis(d, n); // b: off the surface, c: along the leaf
    let l = Place::new(c, m, s);
    let t = cfg.pick(0.38, 0.52) / s;
    o.push(add(l.ell([0.0, 0.0, 0.0], [0.95, t, 1.6], ID), 0.1));
    if !cfg.fdm {
        o.push(sub(l.cone([0.0, 0.42 / s, -1.3], [0.0, 0.42 / s, 1.3], 0.24, 0.17), 0.05));
    }
}

fn belly(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Place::new(v(-4.4, -4.4, 16.6 + h), rot(0.0, 0.0, -24.0), 1.0);
    o.push(sub(l.ell([0.0, -1.6, 0.0], [4.1, 4.4, 5.0], ID), 0.7));
    // what it has eaten
    o.extend(person::skull(cfg, l.p(0.4, 0.5, -2.2), l.r * rot(-8.0, 10.0, 14.0), 0.95, false));
    for (x, z, r, len) in [(-2.4, 0.0, 1.35, 1.6), (2.5, 0.9, 1.2, 1.2), (-0.4, 1.6, 1.5, 1.4), (-2.6, -2.6, 1.0, 1.3)] {
        let y = -1.4 + 4.4 * f64::sqrt(1.0 - (x / 4.1f64).powi(2) - (z / 5.0f64).powi(2));
        toadstool(cfg, l.p(x, y, z), l.dir(0.0, -1.0, 0.35), r, len, (x * 10.0) as i64, o);
    }
    // ribs of a beast, open in the middle, one snapped
    for (i, z) in linspace(4.4, -4.0, 5).enumerate() {
        let w = 1.0 - 0.055 * (i as f64 - 2.0).powi(2);
        for s in SIDES {
            let q = |x: f64, y: f64, dz: f64| [s * x * w, y, z + dz];
            let r = cfg.pick(0.5, 0.62);
            let mut pts = vec![q(4.5, 1.6, 0.6), q(4.7, -1.4, 0.3), q(3.7, -4.0, -0.3), q(2.1, -5.4, -0.9), q(0.9, -5.7, -1.1)];
            if (i, s) == (2, -1.0) {
                pts.truncate(3);
            }
            o.push(add(l.vine(&pts, &[r * 1.3, r * 1.15, r, r * 0.95]), 0.15));
        }
    }
}

/// Things that sank into the heap.
fn relics(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    // ox skull on the left shoulder
    let (p, n) = skin.at(66.0, 40.0);
    ox_skull(cfg, &Place::new(p + n * 1.0 + v(1.4, -1.6, 0.8), facing(v(0.5, -0.86, -0.22), v(0.3, 0.0, 1.0)), 0.98), o);

    // round shield, rim and boss, over the right hip
    let (p, n) = skin.at(-104.0, -30.0);
    let d = (n + UP * 0.35).unit();
    let m = basis(d, UP);
    let l = Place::new(p + d * 0.6, m, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.9], [0.0, 0.0, 0.35], 4.3, 4.3, 0.15), 0.1));
    if !cfg.fdm {
        for x in [-2.6, -1.3, 0.0, 1.3, 2.6] {
            o.push(sub(l.cone([x, -4.3, 0.42], [x, 4.3, 0.42], 0.2, 0.2), 0.03));
        }
    }
    o.push(add(crate::sdf::Ring(l.p(0.0, 0.0, 0.3), d, 4.1, cfg.pick(0.42, 0.55)), 0.05));
    o.push(add(l.ell([0.0, 0.0, 0.3], [1.35, 1.35, 1.1], ID), 0.08));
    for i in 0..10 {
        let a = TAU * i as f64 / 10.0;
        o.push(add(l.ball([4.1 * a.cos(), 4.1 * a.sin(), 0.62], cfg.pick(0.25, 0.4)), 0.05));
    }
    o.push(sub(l.cone([-3.4, 3.6, 1.0], [-1.6, 1.9, 0.6], 0.55, 0.12), 0.08)); // hewn

    // sword, run through its right breast
    let (p, n) = skin.at(-52.0, 12.0);
    let d = (n + UP * 0.25).unit();
    let l = Place::new(p + d * 2.6, basis(d, UP), 1.0);
    let t = cfg.pick(0.32, 0.5);
    o.push(add(l.cuboid([0.0, 0.0, -1.0], [0.8, t, 3.6], 0.1, ID), 0.04));
    if !cfg.fdm {
        for s in SIDES {
            o.push(sub(l.cone([0.0, s * 0.42, -4.0], [0.0, s * 0.42, 2.4], 0.2, 0.2), 0.05)); // fuller
        }
    }
    o.push(add(l.vine(&[[-2.4, 0.0, 3.3], [-1.1, 0.0, 2.8], [1.1, 0.0, 2.8], [2.4, 0.0, 3.3]], &[0.68, 0.5, 0.5, 0.68]), 0.08));
    o.push(add(l.cone([0.0, 0.0, 2.6], [0.0, 0.0, 6.0], 0.5, 0.55), 0.08));
    if !cfg.fdm {
        for i in 0..6 {
            o.push(sub(crate::sdf::Ring(l.p(0.0, 0.0, 3.5 + 0.42 * i as f64), (d + l.dir(0.35, 0.0, 0.0)).unit(), 0.6, 0.1), 0.03));
        }
    }
    o.push(add(l.disc([0.0, -0.5, 6.6], [0.0, 0.5, 6.6], 0.95, 0.95, 0.2), 0.08));

    // a hand that still reaches out, and a boot
    let (p, n) = skin.at(108.0, -34.0);
    let d = (n + UP * 0.5).unit();
    o.push(add(Cone(p - d * 1.5, p + d * 2.6, 1.15, 0.85), 0.35));
    o.push(add(crate::sdf::Ring(p + d * 0.9, d, 1.15, 0.45), 0.12)); // torn cuff
    o.extend(person::open_hand(cfg, p + d * 3.7, d, v(0.0, -0.6, 0.8), 1.05, 0.5, 0.45, true));
    let (p, n) = skin.at(-158.0, -44.0);
    let d = (n + v(0.0, 0.0, 0.15)).unit();
    let l = Place::new(p + d * 1.2, facing(v(0.2, 0.3, -1.0), d), 0.92); // Z of the frame: out along the shin
    o.push(add(l.cone([0.0, 0.0, -3.0], [0.0, 0.0, 1.4], 1.25, 1.15), 0.3));
    o.push(add(l.ell([0.0, -0.6, 1.9], [1.1, 1.7, 1.05], ID), 0.4));
    o.push(add(l.ell([0.0, -2.3, 2.1], [1.05, 1.3, 0.8], ID), 0.4));
    o.push(add(l.cuboid([0.0, -1.2, 2.95], [1.1, 2.4, 0.22], 0.15, ID), 0.12));
    o.push(add(l.cuboid([0.0, 0.75, 3.15], [0.95, 0.6, 0.35], 0.12, ID), 0.08));
}

fn ox_skull(cfg: &Cfg, l: &Place, o: &mut Vec<Op>) {
    o.push(add(l.ell([0.0, 0.5, 0.2], [1.95, 1.9, 1.5], ID), 0.4));
    o.push(add(l.cone([0.0, -0.6, 0.1], [0.0, -4.7, -0.9], 1.5, 0.95), 0.35));
    o.push(add(l.ell([0.0, -5.3, -1.05], [1.2, 0.85, 0.6], ID), 0.3));
    o.push(add(l.cone([0.0, -0.8, 1.05], [0.0, -4.4, 0.1], 0.5, 0.35), 0.35));
    for s in SIDES {
        o.push(add(l.ell([s * 1.65, -0.9, 0.35], [0.6, 1.05, 0.95], ID), 0.3));
        o.push(add(l.cone([s * 1.75, -1.4, -0.5], [s * 1.0, -4.0, -1.1], 0.5, 0.4), 0.25));
        o.push(sub(l.ball([s * 2.1, -1.35, 0.4], 0.72), 0.1));
        o.push(sub(l.cone([s * 0.45, -4.7, 0.15], [s * 0.42, -5.9, -0.45], 0.24, 0.36), 0.08));
        for i in 0..cfg.pick(5.0, 3.0) as usize {
            let y = -1.9 - i as f64 * cfg.pick(0.5, 0.85);
            o.push(add(l.ell([s * (1.05 + 0.08 * (y + 3.9)), y, -1.35], [cfg.pick(0.32, 0.5), cfg.pick(0.24, 0.42), 0.45], ID), 0.04));
        }
        let horn = [[s * 1.5, 0.9, 1.0], [s * 3.2, 1.0, 1.35], [s * 4.7, 0.3, 2.3], [s * 5.1, -0.9, 3.9]];
        o.push(add(l.vine(&horn, &[1.0, 0.9, 0.68, 0.42]), 0.12));
        if !cfg.fdm {
            let p = spline(&horn.map(|q| l.p(q[0], q[1], q[2])), 5);
            for k in 1..5 {
                let d = (p[k + 1] - p[k]).unit();
                o.push(add(crate::sdf::Ring(p[k], d, 0.88 - 0.03 * k as f64, 0.14), 0.05));
            }
        }
    }
    o.push(sub(l.cone([0.3, 0.6, 1.9], [-0.5, -0.9, 1.5], 0.13, 0.08), 0.03)); // crack
}

fn club(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let c = CLUB + UP * h;
    o.push(add(Displace(Ellipsoid(c, v(4.4, 4.2, 4.5), ID), rough(1058, 0.9, 0.5), 1.2), 1.0));
    let mut rng = Rng::new(1059);
    for (dir, up, s, jaw) in [
        (v(0.25, -1.0, -0.05), v(0.2, 0.0, 1.0), 1.12, true),
        (v(1.0, -0.15, 0.25), v(0.1, -0.5, 1.0), 1.0, false),
        (v(-0.95, -0.5, 0.1), v(-0.3, 0.2, 1.0), 1.0, true),
        (v(-0.3, 0.9, 0.45), v(0.0, -0.4, 1.0), 1.0, false),
        (v(0.2, -0.45, 1.0), v(0.5, 1.0, 0.3), 0.95, false),
        (v(0.5, 0.55, -0.75), v(0.6, 0.0, 1.0), 0.9, false),
    ] {
        o.extend(person::skull(cfg, c + dir.unit() * 3.7, facing(dir, up), s, jaw));
    }
    // roots that hold it together
    for i in 0..9 {
        let m = rot(rng.uniform(0.0, 180.0), rng.uniform(0.0, 180.0), 40.0 * i as f64);
        let r = rng.uniform(4.3, 4.9);
        let pts: Vec<V3> = linspace(0.0, 1.0, 7).map(|t| {
            let a = t * 2.6;
            c + m * v(r * a.cos(), r * a.sin(), 0.5 * (5.0 * a).sin())
        }).collect();
        o.push(add(vine(&pts, &[0.5, 0.62, 0.5]), 0.18));
    }
    // splintered bones
    for d in [v(-0.6, -0.2, 0.9), v(0.75, 0.3, 0.75), v(-0.85, 0.55, -0.1), v(0.7, -0.75, 0.5), v(0.75, -0.6, -0.55)] {
        let d = d.unit();
        o.push(add(Cone(c + d * 2.5, c + d * 7.0, 0.8, cfg.pick(0.36, 0.5)), 0.12));
    }
}

// ---------------------------------------------------------------- captive
fn captive(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let w = WAIST + UP * h;
    let d = v(0.1, -0.66, 0.74).unit();
    let m = {
        let x = (v(1.0, 0.15, 0.0) - d * v(1.0, 0.15, 0.0).dot(d)).unit();
        M3([x, d.cross(x), d]) // -Y: its chest
    };
    let l = Place::new(w, m, 1.0);
    // lip of the heap closing round the waist
    o.push(add(Displace(l.ell([0.0, 0.3, -0.6], [4.4, 3.6, 2.2], ID), rough(1062, 0.6, 0.45), 0.9), 1.2));
    // quilted coat
    let quilt = move |p: V3| {
        let q = l.local(p);
        let (a, b) = (q[0] * 0.9 + q[2], q[0] * 0.9 - q[2]);
        let g = |t: f64| (1.0 - (t * 1.7).cos().abs()).powi(3);
        -0.17 * g(a).max(g(b))
    };
    let coat = Blend(
        vec![
            Box::new(l.ell([0.0, 0.0, 0.9], [2.75, 1.95, 2.8], ID)),
            Box::new(l.ell([0.0, -0.1, 4.6], [3.15, 2.15, 2.9], ID)),
            Box::new(l.cone([-2.5, 0.1, 6.2], [2.5, 0.1, 6.2], 1.45, 1.45)),
        ],
        1.0,
    );
    o.push(add(Displace(coat, quilt, 0.25), 0.3));
    o.push(add(l.cone([0.0, 0.0, 6.8], [0.0, -0.35, 9.0], 1.15, 1.0), 0.4));
    o.push(add(crate::sdf::Ring(l.p(0.0, -0.05, 7.4), l.dir(0.0, -0.15, 1.0), 1.4, 0.5), 0.15)); // collar
    // baldric with a buckle, belt end
    let strap = [[-2.4, 0.6, 7.0], [-1.6, -1.6, 6.3], [0.0, -2.35, 4.6], [1.6, -2.1, 2.6], [2.7, -0.9, 1.0]];
    for k in [-0.42, 0.0, 0.42] {
        o.push(add(l.vine(&strap.map(|q| [q[0] + 0.55 * k, q[1], q[2] + 0.8 * k]), &[0.36, 0.36]), 0.2));
    }
    o.push(add(l.cuboid([0.1, -2.55, 4.5], [0.72, 0.26, 0.6], 0.1, rot(0.0, 45.0, 0.0)), 0.04));
    o.push(sub(l.cuboid([0.1, -2.9, 4.5], [0.36, 0.3, 0.27], 0.05, rot(0.0, 45.0, 0.0)), 0.03));

    // head thrown back, screaming
    let hm = facing(v(0.12, -0.95, 0.3), v(0.18, 0.25, 1.0));
    let hc = l.p(0.0, -0.75, 10.7);
    o.extend(person::head(cfg, hc, hm, 0.96, 1.5));
    let k = Place::new(hc, hm, 0.96);
    let mut rng = Rng::new(1063);
    o.push(add(k.ell([0.0, 0.75, 0.75], [1.92, 1.95, 1.92], ID), 0.2));
    for i in 0..cfg.pick(28.0, 13.0) as usize {
        let a = f64::to_radians(-122.0 + 244.0 * (i as f64 + 0.5) / cfg.pick(28.0, 13.0));
        let (s, c) = (a.sin(), a.cos());
        let z = rng.uniform(-0.6, 0.6);
        let pts = [[0.3 * s, 0.1 - 0.7 * c, 2.72 + 0.1 * z], [1.72 * s, 0.5 + 1.4 * c, 2.0 + 0.15 * z], [2.25 * s, 0.65 + 2.1 * c, 0.2], [2.2 * s + 0.2, 0.9 + 2.5 * c, -1.7 + z]];
        o.push(add(k.vine(&pts, &[0.26, 0.3, 0.32, cfg.r_feature(0.24)]), 0.03));
    }

    // its right arm reaches for help
    let (s1, t1) = (l.p(-3.0, 0.1, 6.2), v(-1.6, -19.6, 24.2 + h));
    let (e1, w1) = two_bone(s1, t1, 5.0, 4.8, v(-0.7, 0.0, -1.0));
    sleeve(cfg, s1, e1, w1, o);
    let f = (w1 - e1).unit();
    o.extend(person::open_hand(cfg, w1 + f * 1.15, (f + UP * 0.25).unit(), v(0.1, -0.7, -0.6), 0.98, 0.35, 0.6, false));
    // its left arm is swallowed to the elbow
    let (s2, t2) = (l.p(3.0, 0.1, 6.2), v(12.4, -4.2, 17.6 + h));
    let (e2, w2) = two_bone(s2, t2, 5.0, 4.8, v(0.8, -0.8, -0.3));
    sleeve(cfg, s2, e2, w2, o);
    o.push(add(Displace(Sphere(lerp3(e2, w2, 0.72), 2.0), rough(1064, 0.5, 0.4), 0.7), 0.8));
    // shoulder plate, three lames
    for (i, (r, z)) in [(2.15, 0.35), (2.0, -0.55), (1.85, -1.35)].into_iter().enumerate() {
        let a = (e2 - s2).unit();
        let c = s2 - a * z;
        o.push(add(Ellipsoid(c + l.dir(0.35, 0.0, 0.2), v(r, r, 1.0 - 0.08 * i as f64), basis(a, UP)), 0.06));
    }
    // mycelium closing over it
    let web = |q: &[[f64; 3]], r: f64| add(l.vine(q, &[r * 1.5, r, r, r * 1.4]), 0.22);
    let r = cfg.pick(0.34, 0.5);
    o.push(web(&[[-4.4, 1.6, -1.6], [-2.9, -1.2, 0.6], [-1.0, -2.35, 1.6], [1.4, -2.35, 1.0], [3.6, -1.0, -1.2]], r));
    o.push(web(&[[-3.6, -1.8, -1.8], [-1.9, -2.2, 0.6], [-1.3, -2.45, 3.0], [-2.7, -1.2, 5.4], [-3.0, 1.5, 7.2]], r));
    o.push(web(&[[2.4, -2.2, -1.6], [1.9, -2.2, 1.2], [2.5, -1.8, 3.8], [3.0, -1.2, 5.8], [2.7, 1.4, 7.4]], r));
    o.push(web(&[[1.6, 2.4, 6.0], [1.5, 1.6, 8.0], [1.3, 0.3, 9.0], [1.8, -0.8, 9.8]], r));
    o.push(web(&[[-0.6, -2.4, -1.4], [-0.2, -2.3, 0.8], [0.6, -2.5, 2.4], [2.4, -1.8, 2.6], [4.0, -0.2, 1.6]], r));
    toadstool(cfg, l.p(-1.9, 1.3, 7.0), l.dir(-0.5, 0.8, 0.6), 1.25, 1.1, 5, o);
    toadstool(cfg, l.p(2.6, -1.5, 1.9), l.dir(0.7, -0.7, 0.2), 1.05, 0.9, 6, o);
}

fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Arm in a creased sleeve with a torn cuff.
fn sleeve(cfg: &Cfg, s: V3, e: V3, w: V3, o: &mut Vec<Op>) {
    o.push(add(vine(&[s, lerp3(s, e, 0.55), e], &[1.55, 1.4, 1.2]), 0.4));
    o.push(add(vine(&[e, lerp3(e, w, 0.45), w], &[1.2, 1.15, 0.78]), 0.3));
    if !cfg.fdm {
        for (a, b, t, r) in [(s, e, 0.55, 1.42), (s, e, 0.8, 1.32), (e, w, 0.12, 1.2), (e, w, 0.3, 1.18)] {
            let d = ((b - a).unit() + UP * 0.25).unit();
            o.push(sub(crate::sdf::Ring(lerp3(a, b, t), d, r + 0.05, 0.2), 0.12));
        }
    }
    let d = (w - e).unit();
    let m = basis(d, UP);
    let c = lerp3(e, w, 0.62);
    for i in 0..7 {
        let a = TAU * i as f64 / 7.0;
        let q = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(add(Cone(c + q * 0.8, c + q * 1.15 + d * (0.7 + 0.35 * (2.7 * i as f64).sin()), 0.5, cfg.pick(0.3, 0.5)), 0.08));
    }
}

// ---------------------------------------------------------------- colony
/// Cap of radius r and height t on the third axis of l, gills below, veil patches on top.
fn cap(cfg: &Cfg, l: Place, r: f64, t: f64, seed: i64, o: &mut Vec<Op>) {
    let ph = seed as f64 * 1.7;
    let n = (TAU * r / cfg.pick(0.95, 1.9)).round().max(7.0);
    let amp = cfg.pick(0.16, 0.24).min(0.08 * r);
    let (deep, c) = (0.5 * t + 0.12 * r, 1.14 * t);
    let silk = if cfg.fdm || r < 1.8 { 0.0 } else { 0.036 };
    let round = (0.14 * r).clamp(0.2, 0.4);
    let rim = move |a: f64| r * (1.0 + 0.05 * (3.0 * a + ph).sin() + 0.035 * (5.0 * a + 2.0 * ph).sin());
    let f = move |p: V3| {
        let q = l.local(p);
        let (rho, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let w = rim(a);
        let z = q[2] + c - t;
        let k0 = v(rho / w, z / c, 0.0).len();
        let k1 = v(rho / (w * w), z / (c * c), 0.0).len().max(1e-6);
        let dome = k0 * (k0 - 1.0) / k1;
        let below = -deep * (1.0 - rho / w) - 0.32 - q[2];
        let slope = (1.0 + (deep / w).powi(2)).sqrt();
        let gills = amp * (n * a).cos() * step(0.2, 0.45, rho / w) * step(1.0, 0.86, rho / w);
        let silk = silk * (n * 1.5 * a + 2.0 * (rho * 0.8 + ph).sin()).cos() * step(0.25, 0.6, rho / w);
        smax(0.85 * dome + silk, below / slope + gills, round)
    };
    let e = V3::splat(1.12 * r + 0.3 * t);
    o.push(add(Func(f, l.c - e, l.c + e), 0.08));
    // patches of the torn veil
    let mut rng = Rng::new(7000 + seed.unsigned_abs());
    let k = (r * cfg.pick(3.6, 2.0) * if r > 6.0 { 1.6 } else { 1.0 }) as usize;
    for i in 0..k {
        let u = ((i as f64 + 0.4) / k as f64).sqrt() * 0.86;
        let a = 2.4 * i as f64 + rng.uniform(-0.3, 0.3);
        let (x, y) = (u * r * a.cos(), u * r * a.sin());
        let z = c * (1.0 - u * u).sqrt() - (c - t);
        let nn = l.dir(x / (r * r), y / (r * r), (z + c - t) / (c * c)).unit();
        let s = r.sqrt() * rng.uniform(0.24, 0.44) * (1.15 - 0.6 * u);
        let s = s.max(cfg.pick(0.3, 0.5));
        let m = basis(nn, l.dir(a.cos(), a.sin(), 0.2));
        o.push(add(Ellipsoid(l.p(x, y, z) - nn * 0.16, v(s, s * rng.uniform(0.6, 0.95), cfg.pick(0.36, 0.46)), m), 0.05));
    }
}

/// Toadstool from a point on a surface of normal n: it grows out, then up. Returns the middle of its cap.
fn toadstool(cfg: &Cfg, p: V3, n: V3, r: f64, len: f64, seed: i64, o: &mut Vec<Op>) -> V3 {
    let up = (n * 0.4 + UP).unit();
    let mid = p + n * (0.6 * len) + UP * (0.1 * len);
    let top = mid + up * (0.7 * len);
    let q = (0.3 * r).max(cfg.pick(0.38, 0.55));
    o.push(add(vine(&[p - n * 0.8, mid, top + up * (0.2 * r)], &[q * 1.5, q * 1.05, q]), 0.25));
    if r > 2.2 {
        o.push(add(Disc(mid + up * (0.25 * len), mid + up * (0.25 * len + 0.75), q * 1.9, q * 1.2, 0.3), 0.15)); // ring
    }
    cap(cfg, Place::new(top + up * (0.3 * r), basis(up, v(0.2, 1.0, 0.0)), 1.0), r, 0.62 * r, seed, o);
    top
}

/// Bracket fungus: a half-round shelf out of a surface, zoned on top.
fn bracket(cfg: &Cfg, p: V3, out: V3, r: f64, o: &mut Vec<Op>) {
    let x = v(out[0], out[1], 0.0).unit();
    let m = M3([x, UP.cross(x), UP]);
    let l = Place::new(p - x * (0.35 * r), m, 1.0);
    let f = move |p: V3| {
        let q = l.local(p);
        let rho = q[0].hypot(q[1]);
        let a = q[1].atan2(q[0]);
        let w = r * 1.35 * (1.0 + 0.05 * (4.0 * a).cos());
        let t = rho / w;
        let top = 0.32 * r * (1.0 - t * t) + 0.09 * (rho * 5.2).sin();
        let low = -0.75 * r * (1.0 - t) - 0.25;
        smax(smax(0.85 * (q[2] - top), 0.75 * (low - q[2]), 0.12), rho - w, 0.25)
    };
    let e = V3::splat(1.5 * r);
    o.push(add(Func(f, l.c - e, l.c + e), cfg.pick(0.15, 0.2)));
}

fn colony(cfg: &Cfg, h: f64, skin: &Skin, o: &mut Vec<Op>) {
    // the great cap, where a head would be, a torn veil hanging under it
    let c = CROWN + UP * h;
    let m = rot(17.0, -9.0, 0.0);
    let l = Place::new(c, m, 1.0);
    o.push(add(l.vine(&[[0.6, 3.6, -4.2], [0.1, 0.8, -2.2], [0.0, 0.0, 1.2]], &[3.0, 2.2, 1.9]), 0.8));
    cap(cfg, l, 7.4, 4.7, 41, o);
    for i in 0..cfg.pick(17.0, 11.0) as usize {
        let a = f64::to_radians(-245.0 + 310.0 * i as f64 / cfg.pick(16.0, 10.0));
        let s = 0.5 + 0.5 * (4.1 * i as f64).sin();
        let q = |r: f64, z: f64| [r * a.cos(), r * a.sin(), z];
        o.push(add(l.vine(&[q(1.7, -1.5), q(2.7, -2.2), q(3.1, -3.2 - 0.6 * s), q(2.9, -4.3 - 1.8 * s)], &[0.62, 0.7, 0.58, cfg.pick(0.32, 0.5)]), 0.25));
    }

    // the crowd on the back and shoulders
    let mut rng = Rng::new(1066);
    let mut taken = vec![(l.p(0.0, 0.0, 1.5), 7.6), (v(-14.0, 1.6, 31.6 + h), 4.6), (v(12.4, -4.6, 33.0 + h), 5.0)];
    let mut seed = 50;
    for r in [4.6, 4.0, 3.6, 3.3, 3.0, 2.8, 2.6, 2.4, 2.3, 2.2, 2.0, 1.9, 1.8, 1.7, 1.6, 1.5, 1.4, 1.4, 1.3, 1.3, 1.2, 1.2, 1.1, 1.1, 1.0, 1.0] {
        for _ in 0..60 {
            let (az, el) = (rng.uniform(88.0, 272.0), rng.uniform(-30.0, 82.0));
            let (p, n) = skin.at(az, el);
            let len = r * rng.uniform(0.75, 1.1);
            let g = p + n * (0.8 * len) + UP * (0.5 * len);
            if taken.iter().all(|(q, s)| (g - *q).len() > 0.84 * (r + s)) {
                taken.push((g, r));
                toadstool(cfg, p, n, r, len, seed, o);
                seed += 1;
                break;
            }
        }
    }
    // on the arms and thighs
    let up = UP * h;
    for (p, n, r) in [
        (v(-17.4, 1.2, 35.6), v(-0.5, 0.3, 0.8), 1.9),
        (v(-14.0, 1.8, 35.4), v(0.3, 0.2, 0.95), 1.6),
        (v(-20.2, 0.8, 36.4), v(-0.9, 0.3, 0.3), 1.3),
        (v(18.6, 0.6, 24.2), v(0.7, 0.2, 0.7), 1.9),
        (v(20.0, -2.2, 20.0), v(0.85, 0.1, 0.5), 1.5),
        (v(16.4, 2.6, 24.6), v(0.1, 0.7, 0.7), 1.4),
        (v(19.6, -6.0, 14.2), v(0.8, 0.0, 0.6), 1.2),
        (v(-10.4, -5.4, 10.8), v(-0.5, -0.6, 0.6), 1.3),
        (v(-7.0, -6.0, 9.6), v(0.3, -0.8, 0.5), 1.0),
    ] {
        toadstool(cfg, p + up - n * 0.5, n, r, r * 0.9, seed, o);
        seed += 1;
    }
    for (p, d, r) in [
        (v(-12.2, -3.2, 7.6), v(-1.0, -0.1, 0.0), 2.3),
        (v(-12.4, -5.6, 5.2), v(-0.9, -0.5, 0.0), 1.8),
        (v(-11.4, -1.0, 10.4), v(-0.9, 0.5, 0.0), 1.7),
        (v(12.8, 5.6, 7.6), v(1.0, 0.1, 0.0), 2.4),
        (v(12.6, 7.4, 5.0), v(0.9, 0.3, 0.0), 1.9),
        (v(12.6, 3.2, 10.4), v(0.9, -0.4, 0.0), 1.8),
        (v(8.4, 11.6, 6.2), v(-0.1, 1.0, 0.0), 1.9),
        (v(20.6, -5.2, 11.2), v(1.0, -0.2, 0.0), 1.7),
        (v(-20.6, -1.4, 40.0), v(-1.0, 0.2, 0.0), 1.7),
        (v(-20.2, 1.6, 36.6), v(-0.7, 0.8, 0.0), 1.5),
    ] {
        bracket(cfg, p + up, d, r, o);
    }
}

/// Tendrils that whip from the back, blistered, their ends curled.
fn whips(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1067);
    for (az, el, tip, curl, r) in [
        (152.0, 46.0, v(13.6, 9.6, 21.0), 1.0, 1.25),
        (-168.0, 38.0, v(-6.4, 15.6, 22.6), -1.0, 1.3),
        (176.0, 8.0, v(4.6, 17.8, 9.4), 1.0, 1.2),
        (-140.0, -6.0, v(-15.2, 12.4, 5.0), -1.0, 1.15),
        (118.0, 20.0, v(18.0, 7.0, 8.6), -1.0, 1.1),
    ] {
        let (p, n) = skin.at(az, el);
        let e = skin.c + tip;
        let across = (e - p).cross(UP).unit() * rng.uniform(-1.6, 1.6);
        let mut pts = vec![p - n * 1.2, p + n * 2.6 + UP * 0.6, lerp3(p + n * 4.0, e, 0.5) + across + n * 0.8, lerp3(p + n * 4.0, e, 0.85) - across * 0.6];
        // the curl: a shrinking turn in the vertical plane of the whip
        let u = v(e[0], e[1], 0.0).unit() * curl;
        for i in 0..8 {
            let a = 0.75 * i as f64;
            let q = 2.3 * (1.0 - 0.085 * i as f64);
            pts.push(e + UP * (1.9 + q * -a.cos()) - u * (q * a.sin()));
        }
        let path = spline(&pts, 6);
        o.push(add(vine(&pts, &[r * 1.5, r * 1.1, r * 0.95, r * 0.75, r * 0.6, cfg.pick(0.42, 0.52)]), 0.35));
        for k in (8..path.len() - 14).step_by(4) {
            let d = (path[k + 1] - path[k]).unit();
            let m = basis(d, UP);
            let a = rng.uniform(0.0, TAU);
            let rk = r * (1.1 - 0.5 * k as f64 / path.len() as f64);
            let q = path[k] + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (rk * 0.85);
            let s = rng.uniform(0.45, 0.68);
            o.push(add(Ellipsoid(q, v(s, s, s * 1.25), m), 0.12));
        }
    }
}

// ---------------------------------------------------------------- base
fn cavern(h: f64, r_top: f64) -> Op {
    let (n1, n2, n3) = (Noise2::new(8.0, 1068), Noise2::new(3.0, 1069), Noise2::new(0.9, 1070));
    ground(h, r_top, 2.6, move |x, y| {
        let q = 0.9 + 0.75 * n1.at(x, y) + 0.3 * n2.at(x, y);
        let s = q / 0.5; // worn ledges
        let ledge = 0.5 * (s.floor() + step(0.25, 1.0, s - s.floor()));
        let crack = bump(n2.at(x + 40.0, y - 13.0), 0.11);
        (ledge + 0.07 * n3.at(x, y) - 0.32 * crack).clamp(0.05, 2.2)
    })
}

fn floor(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let q = |x: f64, y: f64, z: f64| v(x, y, z + h);
    // stalagmites, ringed by drips
    for (x, y, tall, r, dx, dy) in [(-17.4, 10.0, 11.5, 2.9, 0.4, -0.3), (-20.0, 6.2, 6.6, 2.1, -0.1, 0.2), (-14.6, 14.4, 5.2, 1.9, 0.2, 0.2), (15.4, 14.0, 7.6, 2.4, -0.4, 0.0), (19.2, 10.2, 4.4, 1.7, 0.0, 0.2)] {
        let nz = Noise3::new(1.6, 1071);
        let f = move |p: V3| 0.08 * (p[2] * 3.4 + 4.0 * nz.at(p * 0.4)).sin() + 0.45 * nz.at(p);
        o.push(add(Displace(vine(&[q(x, y, 0.2), q(x + 0.3 * dx, y + 0.3 * dy, tall * 0.35), q(x + dx, y + dy, tall)], &[r, r * 0.62, r * 0.42, 0.6]), f, 0.4), 0.5));
    }
    // slime, seeping from the heap
    for (x, y, a, b, turn) in [(1.2, -16.4, 5.0, 3.1, 14.0), (-1.4, -10.6, 3.2, 3.6, 0.0), (0.4, 15.6, 4.6, 3.0, -8.0)] {
        o.push(add(Ellipsoid(q(x, y, 0.9), v(a, b, 0.85), rot(0.0, 0.0, turn)), 0.6));
    }
    for (x, y, r) in [(-1.6, -16.8, 0.95), (0.4, -18.0, 0.6), (3.0, -15.2, 0.8), (1.6, -16.4, 0.5), (4.4, -17.2, 0.55), (-0.6, 16.2, 0.8), (1.8, 15.2, 0.55)] {
        o.push(add(Sphere(q(x, y, 1.65), r), 0.12));
    }
    // mycelium creeping out over the stone
    let mut rng = Rng::new(1072);
    for i in 0..15 {
        let mut a = TAU * i as f64 / 15.0 + rng.uniform(-0.15, 0.15);
        let mut p = v(9.0 * a.cos(), 9.0 * a.sin(), h + 1.0);
        let mut pts = vec![p];
        for _ in 0..5 {
            a += rng.uniform(-0.5, 0.5);
            p = p + v(a.cos(), a.sin(), 0.0) * 2.5;
            pts.push(p + UP * rng.uniform(-0.1, 0.3));
        }
        pts.retain(|p| p[0].hypot(p[1]) < 23.2);
        o.push(add(vine(&pts, &[0.75, 0.6, 0.5]), 0.3));
    }
    for (i, (x, y, r)) in [(-18.6, -9.2, 1.9), (-20.6, -6.6, 1.3), (-17.0, -6.2, 1.1), (-15.8, -9.8, 1.3), (6.4, 19.6, 1.8), (9.2, 18.2, 1.3), (4.0, 21.4, 1.1), (20.8, 5.2, 1.5), (18.8, 3.0, 1.1), (-7.6, 19.4, 1.6), (-10.2, 18.2, 1.1), (21.6, -8.4, 1.1), (-5.4, 21.0, 1.0)].into_iter().enumerate() {
        toadstool(cfg, q(x, y, 0.9), v(0.12 * (2.0 * i as f64).sin(), 0.12 * (3.0 * i as f64).cos(), 1.0).unit(), r, r * 1.15, 200 + i as i64, o);
    }
    // the torch it dropped, gone out
    let l = Place::new(q(-10.6, -17.4, 1.85), rot(0.0, 4.0, 24.0), 1.0);
    o.push(add(l.cone([-5.0, 0.0, 0.0], [2.6, 0.0, 0.0], 0.55, 0.72), 0.1));
    o.push(add(Displace(l.cone([2.4, 0.0, 0.0], [4.6, 0.0, 0.1], 1.15, 1.0), rough(1073, 0.2, 0.3), 0.4), 0.15));
    for i in 0..4 {
        o.push(add(crate::sdf::Ring(l.p(2.0 + 0.72 * i as f64, 0.0, 0.0), l.dir(1.0, 0.25, 0.1).unit(), 1.05, cfg.pick(0.28, 0.42)), 0.06));
    }
    // leavings of earlier meals
    o.extend(person::skull(cfg, q(-3.4, -20.2, 2.4), rot(12.0, 14.0, -28.0), 0.95, false));
    o.extend(person::bone(cfg, q(4.0, -21.2, 1.5), q(9.4, -20.0, 1.6), 0.5, 0.95));
    o.extend(person::bone(cfg, q(-16.6, -13.2, 1.5), q(-12.4, -14.0, 1.7), 0.5, 0.95));
    o.extend(person::bone(cfg, q(12.6, 13.6, 1.5), q(13.4, 18.4, 1.7), 0.5, 0.95));
    let r = cfg.pick(0.45, 0.6);
    for i in 0..4 {
        let (x, y) = (-3.6 + 1.5 * i as f64, 19.0 + 0.3 * i as f64);
        o.push(add(vine(&[q(x, y - 1.6, 0.8), q(x - 0.2, y - 1.3, 3.0), q(x, y + 0.4, 4.2), q(x + 0.3, y + 1.7, 3.0)], &[r * 1.2, r, r, r * 0.9]), 0.12));
    }
}
