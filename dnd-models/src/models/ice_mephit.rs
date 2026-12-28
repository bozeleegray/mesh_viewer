//! Ice Mephit, Small, 25 mm base: the show-off among the mephits. It has frozen an ice fisher's hole over with the fisher
//! in it, and figure-skates on the pond on blades of ice, one leg stretched out behind, the stolen scarf flying. The
//! fisher's boots stick out of the ice, a snowman wears the bobble hat, and the catch stands by in its bucket.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::membrane::Sheet;
use crate::kits::mephit::{bones, claw, wing};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 2002;

/// Height of the ice over the base.
const ICE: f64 = 0.55;
/// Where the skate touches the ice, and the way the mephit glides: degrees from the front toward its right.
const SKATE: (f64, f64) = (-0.2, -0.2);
const GLIDE: f64 = -32.0;
/// The frozen fishing hole, the snowman and the bucket.
const HOLE: (f64, f64) = (-6.0, -5.2);
const SNOWMAN: (f64, f64) = (6.0, -5.5);
const BUCKET: (f64, f64) = (-6.6, 6.0);

// ---------------------------------------------------------------- ice

/// Six-sided crystal from `a` to its point at `b`, r from its middle to a face.
fn crystal(a: V3, b: V3, r: f64, cfg: &Cfg) -> impl crate::sdf::Prim + 'static {
    let r = r.max(cfg.pick(0.4, 0.56));
    let len = (b - a).len();
    let m = basis((b - a).unit(), v(0.31, 0.2, 0.9));
    let point = (2.1 * r).min(0.7 * len);
    let n = point.hypot(r);
    let blunt = cfg.pick(0.22, 0.75) * point;
    let at = move |p: V3| {
        let q = m.inv(p - a);
        let mut d = (-q[2]).max(q[2] - len + blunt);
        for i in 0..6 {
            let (s, c) = (TAU / 6.0 * f64::from(i)).sin_cos();
            let u = q[0] * c + q[1] * s;
            d = d.max(u - r * (0.8 + 0.2 * (q[2] / (len - point)).clamp(0.0, 1.0))).max((point * u + r * (q[2] - len)) / n);
        }
        d
    };
    let e = V3::splat(1.2 * r);
    Func(at, a.min(b) - e, a.max(b) + e)
}

/// Icicle: hangs from `top`, thick at its root.
fn icicle(o: &mut Vec<Op>, top: V3, ln: f64, r: f64, cfg: &Cfg) {
    let r = r.max(cfg.pick(0.36, 0.52));
    o.push(add(Tube::new(&[top + UP * 0.1, top - UP * (0.35 * ln), top - UP * ln], &[r, r * 0.88, cfg.pick(0.29, 0.52)], true), 0.12));
}

/// Cut the surface into flat facets about `space` wide, as of split ice. `keep`: how much of it (0 to 1) at a point.
fn facets(f: &mut Field, space: f64, keep: impl Fn(V3) -> f64 + Sync) {
    let near = f.near_surface(0.5 * f.h);
    let cell = |p: V3| -> [i64; 3] { std::array::from_fn(|i| (p[i] / space).floor() as i64) };
    let around = |c: [i64; 3]| (0..27i64).map(move |i| [c[0] + i / 9 - 1, c[1] + i / 3 % 3 - 1, c[2] + i % 3 - 1]);
    let mut spots: HashMap<[i64; 3], Vec<(V3, V3)>> = HashMap::new();
    let n = near.len();
    let step = (0..).map(|i| 7919 + 2 * i).find(|s| gcd(*s, n) == 1).unwrap_or(1);
    for i in 0..n {
        let p = near[i * step % n];
        let c = cell(p);
        if around(c).filter_map(|c| spots.get(&c)).flatten().all(|(q, _)| (*q - p).len() > space) {
            let m = f.normal(p);
            let q = p - m * f.sample(p);
            spots.entry(c).or_default().push((q, m));
        }
    }
    f.map(|p, d| {
        if d.abs() > 0.45 {
            return d;
        }
        let mut best = -0.2f64;
        for (q, m) in around(cell(p)).filter_map(|c| spots.get(&c)).flatten() {
            let e = (p - *q).dot(*m) - d;
            best = best.max(if e > 0.0 { e.min(0.1) * smoothstep(0.5, 0.2, e) } else { e });
        }
        d + best * keep(p)
    });
    // take the burrs off the edges
    f.map(|_, d| d.clamp(-1.0, 1.0));
    f.blur(0.5);
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Distance in the plane from (x, y) to a line of points.
fn off_line(x: f64, y: f64, line: &[V3]) -> f64 {
    let p = v(x, y, 0.0);
    line.windows(2).fold(1e9, |b: f64, w| {
        let d = w[1] - w[0];
        let t = ((p - w[0]).dot(d) / (d.dot(d) + 1e-9)).clamp(0.0, 1.0);
        b.min((p - w[0] - d * t).len())
    })
}

/// The pond: clear ice with the tracks of the skates and cracks round the hole, snow blown up along the rim.
fn pond(h: f64, r_top: f64, cfg: &Cfg) -> Op {
    let at2 = |x: f64, y: f64| v(x, y, 0.0);
    let (sx, sy) = SKATE;
    // the last figure: a loop round the back that ends under the skate, and older ones
    let tracks = [
        spline(&[at2(sx - 0.6, sy - 1.1), at2(sx + 1.0, sy + 1.6), at2(4.6, 5.0), at2(8.2, 3.6), at2(8.0, -0.4), at2(4.0, -2.0), at2(-0.5, -4.6), at2(-1.6, -8.0), at2(1.0, -9.4), at2(2.8, -7.4), at2(1.2, -4.4), at2(-3.2, -0.4), at2(-7.6, 1.2), at2(-9.6, -1.0)], 9),
        spline(&[at2(-9.0, 2.6), at2(-4.0, 2.6), at2(0.2, 5.6), at2(3.6, 8.8)], 9),
    ];
    let mut g = Rng::new(SEED + 3);
    let cracks: Vec<Vec<V3>> = (0..7)
        .map(|i| {
            let mut a = TAU * (f64::from(i) + g.uniform(-0.25, 0.25)) / 7.0;
            let mut p = at2(HOLE.0, HOLE.1);
            let mut line = vec![p];
            for _ in 0..5 {
                p += v(a.cos(), a.sin(), 0.0) * g.uniform(0.7, 1.2);
                line.push(p);
                a += g.uniform(-0.7, 0.7);
            }
            line
        })
        .collect();
    let (soft, grain) = (Noise3::new(3.1, SEED + 1), Noise3::new(1.1, SEED + 2));
    let (deep, wide) = (cfg.pick(0.3, 0.32), cfg.pick(0.2, 0.3));
    let at = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let q = v(x, y, 0.0);
        let cut = tracks.iter().map(|t| off_line(x, y, t)).fold(1e9, f64::min);
        let split = cracks.iter().map(|t| off_line(x, y, t)).fold(1e9, f64::min);
        let mut z = ICE + 0.04 * grain.at(q) - deep * smoothstep(wide + 0.14, wide - 0.1, cut) + 0.1 * smoothstep(0.3, 0.1, (cut - wide - 0.2).abs());
        z -= 0.22 * smoothstep(0.24, 0.06, split);
        // snow: deepest at the back, open toward the front
        let a = y.atan2(x);
        let bank = 0.75 + 0.55 * (a - 1.5).cos() + 0.35 * soft.at(q);
        let edge = r_top - 1.5 - 1.1 * bank - 0.5 * soft.at(q * 1.7);
        let drift = smoothstep(edge - 0.1, edge + 1.5, r);
        z += drift * (0.35 + 1.15 * bank.max(0.0)) * (1.0 - 0.55 * smoothstep(r_top - 1.2, r_top, r)) + 0.09 * drift * grain.at(q * 1.6);
        smax((p[2] - h - z) * 0.75, (r - r_top + 0.42 + 0.1 * grain.at(p)) * 0.9, 0.3)
    };
    let e = v(r_top, r_top, 0.0);
    add(Func(at, -e + UP * (h - 0.6), e + UP * (h + 3.0)), 0.0)
}

// ---------------------------------------------------------------- the mephit

/// Skate of ice under a foot: c the sole, `fwd` along it, `up` toward the ankle.
fn skate(o: &mut Vec<Op>, c: V3, fwd: V3, up: V3, cfg: &Cfg) {
    let up = up.perp(fwd).unit();
    let m = M3([up.cross(fwd).unit(), fwd, up]);
    let p = |y: f64, z: f64| c + fwd * y + up * z;
    let t = cfg.pick(0.42, 0.55);
    o.push(add(Cuboid(p(0.15, -1.2), v(t, 1.95, 0.42), 0.1, m), 0.03));
    o.push(add(Tube::new(&spline(&[p(1.8, -1.2), p(2.6, -1.0), p(2.95, -0.35), p(2.6, 0.1)], 5), &linspace(0.44, cfg.pick(0.33, 0.5), 16).collect::<Vec<_>>(), true), 0.08));
    for y in [-1.0, 0.9] {
        o.push(add(Cone(p(y, -1.1), p(y * 0.85, 0.15), 0.42, 0.58), 0.12));
    }
}

/// The head, -y of `r` to the front: long icicle nose, brows drawn down over wide eyes, the mouth open in a laugh.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q, r * t);
    let id = M3::ID;
    o.push(add(e(0.0, 0.3, 0.65, v(1.95, 1.95, 1.65), id), 0.3));
    o.push(add(e(0.0, -0.7, -0.5, v(1.6, 1.35, 1.1), id), 0.4)); // muzzle
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(p(s * 1.35, -0.85, -0.05), 0.75), 0.25)); // cheek bone
    }
    // jaw, dropped
    late.push(add(Tube::new(&[p(-1.35, 0.1, -1.0), p(-0.85, -1.3, -1.9), p(0.0, -1.95, -2.15), p(0.85, -1.3, -1.9), p(1.35, 0.1, -1.0)], &[0.6, 0.55, 0.62, 0.55, 0.6], true), 0.25));
    late.push(add(e(0.0, -0.6, -1.9, v(0.95, 1.1, 0.5), id), 0.2));
    // the laugh: a crescent, its corners up in the cheeks
    let mouth = move |x: V3| {
        let q = r.inv(x - c);
        let top = -0.72 + 0.3 * q[0] * q[0];
        let low = -1.62 + 0.62 * q[0] * q[0];
        smax((q[2] - top) * 0.8, smax((low - q[2]) * 0.7, q[1] + 0.75, 0.1), 0.12)
    };
    late.push(sub(Func(mouth, p(0.0, -1.7, -1.0) - V3::splat(2.4), p(0.0, -1.7, -1.0) + V3::splat(2.4)), 0.08));
    let lip = |a: f64, b: f64, y: f64, w: f64| linspace(-1.0, 1.0, 11).map(|t| p(w * t, y + 0.85 * t * t, a + b * t * t)).collect::<Vec<_>>();
    late.push(add(even(&lip(-0.62, 0.52, -2.0, 1.45), cfg.pick(0.24, 0.32)), 0.12));
    late.push(add(e(0.0, -1.2, -1.68, v(0.6, 0.75, 0.36), rot(-12.0, 0.0, 0.0)), 0.08)); // tongue
    if !cfg.fdm {
        for (x, l) in [(-1.0, 0.42), (-0.55, 0.62), (-0.18, 0.42), (0.18, 0.42), (0.55, 0.62), (1.0, 0.42)] {
            let y = -1.98 + 0.42 * x * x;
            late.push(add(Cone(p(x, y, -0.66 + 0.25 * x * x), p(x, y, -0.76 - l + 0.25 * x * x), 0.23, 0.1), 0.02));
        }
        for x in [-0.72, -0.3, 0.3, 0.72] {
            let y = -2.0 + 0.45 * x * x;
            late.push(add(Cone(p(x, y, -1.8 + 0.3 * x * x), p(x, y, -1.28 + 0.3 * x * x), 0.22, 0.1), 0.02));
        }
    }
    for s in [-1.0, 1.0] {
        let (q, look) = (p(s * 0.85, -1.38, 0.62), r * v(s * 0.15, -1.0, 0.0).unit());
        late.push(sub(Sphere(q + look * 0.25, 0.84), 0.08));
        late.push(add(Sphere(q, 0.72), 0.02));
        late.push(sub(Sphere(q + look * 0.74 - r * v(s * 0.06, 0.0, 0.06), 0.2), 0.02));
        // brow of ice, low over the nose and flung up at its end
        let brow = [p(s * 0.22, -2.1, 1.05), p(s * 0.95, -1.75, 1.72), p(s * 1.9, -1.0, 2.05), p(s * 2.6, -0.3, 2.75)];
        late.push(add(taper(&spline(&brow, 5), 0.4, cfg.pick(0.32, 0.55)), 0.12));
        let bag = linspace(-1.0, 1.0, 9).map(|t| p(s * 0.88 + 0.7 * t, -1.85 + 0.4 * t * t, 0.02 + 0.26 * t * t)).collect::<Vec<_>>();
        late.push(add(even(&bag, 0.2), 0.12));
        // ears: a fan of shards
        for (x, y, z, a) in [(3.9, 1.0, 1.7, 0.5), (3.6, 1.35, 0.55, 0.42), (2.9, 1.4, -0.5, 0.36)] {
            late.push(add(crystal(p(s * 1.4, 0.45, 0.3), p(s * x, y, z), a, cfg), 0.05));
        }
        // horns
        late.push(add(crystal(p(s * 0.9, -0.1, 1.6), p(s * 1.75, 1.0, 4.6), 0.55, cfg), 0.05));
    }
    // crown of ice, swept back
    for (x, y, z, dx, dy, dz, a) in [
        (0.0, -0.7, 1.9, 0.0, 0.5, 2.4, 0.42),
        (0.0, 0.5, 1.9, 0.0, 1.6, 3.2, 0.55),
        (-0.4, 1.3, 1.4, -0.5, 2.6, 2.1, 0.48),
        (0.45, 1.35, 1.3, 0.6, 2.7, 1.9, 0.48),
        (0.0, 1.6, 0.5, 0.0, 2.7, 0.7, 0.48),
    ] {
        late.push(add(crystal(p(x, y, z - 0.4), p(x + dx, y + dy, z + dz), a, cfg), 0.05));
    }
    // the nose
    late.push(add(Tube::new(&[p(0.0, -1.5, 0.75), p(0.0, -2.5, 0.35), p(0.0, -3.5, 0.25), p(0.0, -4.4, 0.45)], &[0.42, 0.52, 0.42, cfg.pick(0.2, 0.5)], true), 0.12));
    for s in [-1.0, 1.0] {
        late.push(add(Sphere(p(s * 0.4, -2.2, 0.2), 0.32), 0.1));
    }
    // beard of icicles
    for (x, y, l) in [(-0.65, -1.6, 1.3), (0.0, -1.95, 2.0), (0.65, -1.6, 1.1)] {
        icicle(late, p(x, y, -2.3), l, 0.38, cfg);
    }
}

/// The mephit on its right skate. Returns skin, sharp parts, scarf, the middle of the head and its rotation.
fn mephit(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>, Vec<Op>, V3, M3) {
    let turn = rot(0.0, 0.0, GLIDE);
    let j = move |x: f64, y: f64, z: f64| v(SKATE.0, SKATE.1, h) + turn * v(x, y, z);
    let d = |x: f64, y: f64, z: f64| (turn * v(x, y, z)).unit();
    let t = |a: f64, b: f64, c: f64| turn * rot(a, b, c);
    let (mut o, mut late, mut scarf) = (Vec::new(), Vec::new(), Vec::new());
    // trunk, leaning into the glide
    o.push(add(Ellipsoid(j(0.1, 1.1, 10.3), v(1.6, 1.35, 1.35), t(35.0, 0.0, 0.0)), 0.1));
    o.push(add(Ellipsoid(j(0.05, 0.0, 11.6), v(1.4, 1.2, 1.6), t(38.0, 0.0, 0.0)), 0.45));
    o.push(add(Ellipsoid(j(0.0, -1.1, 13.1), v(1.95, 1.3, 1.65), t(36.0, 0.0, 0.0)), 0.45));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(j(s * 0.85, -2.0, 13.1), v(0.95, 0.5, 0.75), t(36.0, s * 12.0, 0.0)), 0.15));
        for (i, z) in [12.35, 11.8].into_iter().enumerate() {
            let k = i as f64;
            let rib: Vec<V3> = linspace(0.5, 1.9, 7).map(|a| j(s * (1.8 - 0.12 * k) * a.sin(), -0.55 + 0.5 * k - 1.35 * a.cos(), z + 0.5 * (a - 0.5))).collect();
            o.push(add(taper(&rib, cfg.pick(0.22, 0.3), 0.3), cfg.pick(0.1, 0.25)));
        }
    }
    // spine of ice
    for (y, z, l) in [(1.0, 13.9, 1.5), (1.65, 12.7, 1.3), (2.35, 11.6, 1.1)] {
        late.push(add(crystal(j(0.0, y - 0.9, z - 0.6), j(0.0, y + 0.55 * l, z + 0.75 * l), 0.42, cfg), 0.06));
    }
    let hc = j(0.2, -2.7, 17.0);
    o.push(add(limb(&[j(0.0, -1.2, 13.8), j(0.05, -1.9, 15.0), hc + v(0.0, 0.3, -0.3)], &[1.2, 0.9, 1.0], 5), 0.3));

    // the leg it glides on, knee bent
    let (hip, knee, ankle) = (j(-0.75, 1.0, 9.9), j(-1.05, -1.5, 6.6), j(-0.1, 0.25, 3.35));
    bones(&mut o, hip, knee, ankle, [1.3, 1.2, 0.85, 0.6], cfg);
    let sole = j(0.0, -0.1, 1.85);
    claw(&mut late, sole + UP * 0.6 + d(0.0, -1.0, 0.0) * 0.45, d(0.0, -1.0, 0.0), -UP, 0.85, 0.2, 0.42, 0.0, cfg.pick(1.17, 1.0), cfg);
    o.push(add(Sphere(sole + UP * 0.65 + d(0.0, 1.0, 0.0) * 0.5, 0.62), 0.2)); // heel
    skate(&mut late, sole, d(0.0, -1.0, 0.0), UP, cfg);
    // the other leg, stretched out behind
    let (hip, knee, ankle) = (j(0.8, 1.7, 10.2), j(1.5, 4.8, 10.4), j(1.0, 7.4, 12.6));
    bones(&mut o, hip, knee, ankle, [1.3, 1.15, 0.8, 0.55], cfg);
    let (along, up) = (d(-0.05, 0.42, 0.9), d(0.0, -0.9, 0.42));
    let sole = ankle - up * 1.2 + along * 0.55;
    claw(&mut late, sole + up * 0.6 + along * 0.4, along, -up, 0.85, 0.2, 0.42, 0.0, cfg.pick(1.17, 1.0), cfg);
    o.push(add(Sphere(sole + up * 0.65 - along * 0.5, 0.6), 0.2));
    skate(&mut late, sole, along, up, cfg);

    // arms flung out for balance, like a dancer
    let (sh, el, wr) = (j(-1.85, -1.3, 13.8), j(-4.4, -2.0, 12.6), j(-6.4, -4.2, 14.0));
    o.push(add(Sphere(sh, 1.0), 0.25));
    bones(&mut o, sh, el, wr, [0.85, 0.85, 0.62, 0.45], cfg);
    claw(&mut late, wr + d(-0.6, -0.6, 0.45) * 0.75, d(-0.6, -0.5, 0.6), d(0.2, -0.6, -0.75), 0.9, 0.22, 0.5, -1.0, cfg.pick(1.17, 1.0), cfg);
    icicle(&mut late, el - UP * 0.3, 1.7, 0.4, cfg);
    let (sh, el, wr) = (j(1.85, -1.1, 13.9), j(4.6, -1.3, 13.6), j(6.4, -2.7, 15.8));
    o.push(add(Sphere(sh, 1.0), 0.25));
    bones(&mut o, sh, el, wr, [0.85, 0.85, 0.62, 0.45], cfg);
    claw(&mut late, wr + d(0.5, -0.4, 0.75) * 0.75, d(0.75, -0.3, 0.6), d(0.4, -0.7, -0.6), 0.9, 0.22, 0.5, 1.0, cfg.pick(1.17, 1.0), cfg);
    icicle(&mut late, el - UP * 0.3, 2.0, 0.4, cfg);

    // the head turned toward whoever is watching
    let r = rot(0.0, 0.0, GLIDE * 0.4) * rot(-4.0, 0.0, 0.0) * rot(0.0, -8.0, 0.0);
    head(&mut o, &mut late, hc, r, cfg);

    // wings thrown up and back, icicles on the lower edges
    let sides = [
        (j(1.0, 0.3, 14.0), j(4.6, 2.8, 16.6), j(5.7, 3.1, 20.6), [j(9.7, 2.0, 22.0), j(10.3, 3.0, 17.4), j(7.6, 4.0, 13.6)], j(1.3, 1.6, 11.8)),
        (j(-1.0, 0.3, 14.0), j(-4.6, 3.0, 16.4), j(-6.0, 3.3, 20.2), [j(-9.9, 2.6, 21.0), j(-10.2, 3.6, 16.4), j(-7.4, 4.4, 13.0)], j(-1.3, 1.6, 11.8)),
    ];
    for (root, el, wr, tips, low) in sides {
        wing(&mut late, root, el, wr, tips, low, cfg);
        icicle(&mut late, tips[1], 2.0, 0.42, cfg);
        icicle(&mut late, tips[2], 2.4, 0.42, cfg);
        late.push(add(crystal(wr - (wr - el).unit() * 0.6, wr + (wr - el).unit() * 1.9, 0.5, cfg), 0.05));
    }

    // scarf: round the neck, the ends flying behind between the wings
    let n = d(0.0, -0.5, 1.0);
    let c = j(0.05, -1.75, 14.75);
    scarf.push(add(Ring(c, n, 1.15, 0.52), 0.05));
    scarf.push(add(Ring(c + n * 0.55 + d(0.0, 1.0, 0.0) * 0.1, d(0.12, -0.4, 1.0), 1.1, 0.42), 0.05));
    let end = |line: [V3; 5], o: &mut Vec<Op>| {
        let line = spline(&line, 7);
        let n = line.len();
        let across = |i: usize| d(1.0, 0.0, 0.25 + 0.35 * (i as f64 * 0.3).sin()) * (0.8 + 0.35 * i as f64 / n as f64);
        let edge = |s: f64| (0..n).map(|i| line[i] + across(i) * s).collect::<Vec<_>>();
        let t = cfg.pick(0.38, 0.54);
        o.push(add(Sheet::new(&edge(-1.0), &edge(1.0), 0.0, V3::splat(0.0), t), 0.1));
        for i in (4..n - 2).step_by(4) {
            o.push(add(Cone(line[i] - across(i), line[i] + across(i), t + 0.12, t + 0.12), 0.08)); // knitted stripes
        }
        let on = (line[n - 1] - line[n - 3]).unit();
        for k in [-1.0, -0.33, 0.33, 1.0] {
            let a = line[n - 1] + across(n - 1) * (0.92 * k);
            o.push(add(Cone(a - on * 0.2, a + on * 0.6 + across(n - 1) * (0.1 * k), cfg.pick(0.36, 0.52), cfg.pick(0.33, 0.52)), 0.04));
        }
    };
    end([j(0.3, -0.9, 15.0), j(0.7, 0.8, 16.2), j(0.4, 2.9, 16.0), j(0.9, 5.0, 17.0), j(0.7, 7.0, 16.4)], &mut scarf);
    end([j(-0.4, -0.9, 14.9), j(-0.8, 0.8, 15.2), j(-0.9, 2.6, 14.4), j(-0.5, 4.2, 14.9), j(-0.9, 5.8, 14.3)], &mut scarf);

    // ice sprays from under the skate
    let mut g = Rng::new(SEED + 7);
    for i in 0..cfg.choose(11, 8) {
        let t = f64::from(i) / f64::from(cfg.choose(10, 7));
        let foot = j(0.3 + 0.9 * t, 1.6 + 1.5 * t, 0.4);
        let l = 1.3 + 2.0 * (PI * (0.15 + 0.85 * t)).sin();
        let a = d(0.55 + g.uniform(-0.25, 0.25), 0.55 + 0.5 * t, 0.9 + g.uniform(-0.15, 0.3));
        late.push(add(crystal(foot - a * 0.4, foot + a * l, g.uniform(0.34, 0.46), cfg), 0.05));
    }
    (o, late, scarf, hc, r)
}

// ---------------------------------------------------------------- on the ice

/// A leg upside down: from the hole up to the ankle, the boot on top with its sole to the sky.
fn boot(o: &mut Vec<Op>, foot: V3, ankle: V3, toe: V3, cfg: &Cfg) {
    let a = (ankle - foot).unit();
    let t = toe.perp(a).unit();
    let m = M3([t.cross(a).unit(), t, a]);
    let p = |x: f64, y: f64, z: f64| ankle + m * v(x, y, z);
    let mid = foot.lerp(ankle, 0.5);
    o.push(add(Tube::new(&[foot, mid - a * 0.4, mid], &[0.98, 0.9, 0.84], true), 0.05)); // trousers
    o.push(add(Ring(mid - a * 0.55, (a + t * 0.2).unit(), 0.72, 0.28), 0.1));
    o.push(add(Cone(mid, ankle, 0.92, 0.82), 0.05));
    o.push(add(Ring(mid + a * 0.15, a, 0.85, 0.36), 0.05)); // fur cuff
    o.push(add(Ellipsoid(p(0.0, 0.1, 0.1), v(0.85, 0.95, 0.8), m), 0.2));
    o.push(add(Ellipsoid(p(0.0, 1.25, 0.32), v(0.82, 1.1, 0.68), m), 0.25));
    // sole and heel, with treads
    let (low, cut) = (cfg.pick(0.5, 0.2), cfg.pick(0.14, 0.05));
    let sole = move |x: V3| {
        let q = m.inv(x - ankle);
        let u = q[1] - 0.72;
        let side = q[0].hypot(0.55 * u) - 0.95 + 0.05 * u;
        let tread = if q[1] < 0.15 { 0.38 } else { 0.0 } - cut * smoothstep(0.16, 0.05, ((q[1] / 0.62).rem_euclid(1.0) - 0.5).abs() * 0.62);
        smax(side, (q[2] - 1.02 - tread).max(low - q[2]), 0.1) * 0.8
    };
    let e = V3::splat(3.0);
    o.push(add(Func(sole, ankle - e, ankle + e), 0.04));
    if !cfg.fdm {
        for y in [0.75, 1.2] {
            o.push(add(Cone(p(-0.55, y, -0.32 + 0.1 * y), p(0.55, y + 0.1, -0.32 + 0.1 * y), 0.17, 0.17), 0.05)); // laces
        }
    }
}

/// The hole, frozen over round the fisher's legs: plates of new ice pushed up.
fn hole(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(HOLE.0, HOLE.1, h + ICE);
    let mut g = Rng::new(SEED + 9);
    o.push(add(Ellipsoid(c - UP * 0.25, v(2.0, 1.8, 0.75), M3::ID), 0.2));
    for i in 0..9 {
        let a = TAU * (f64::from(i) + g.uniform(-0.2, 0.2)) / 9.0;
        let out = v(a.cos(), a.sin(), 0.0);
        let r = rot(0.0, 0.0, a.to_degrees()) * rot(0.0, g.uniform(-42.0, -22.0), g.uniform(-12.0, 12.0));
        o.push(add(Cuboid(c + out * 2.0 + UP * 0.12, v(g.uniform(0.7, 0.95), g.uniform(0.55, 0.8), cfg.pick(0.34, 0.5)), 0.06, r), 0.03));
    }
    boot(o, c + v(-0.55, 0.1, -0.3), c + v(-1.15, 0.2, 3.7), v(-0.8, -0.65, 0.0), cfg);
    boot(o, c + v(0.75, -0.1, -0.3), c + v(1.55, -0.55, 3.0), v(0.75, -0.7, 0.25), cfg);
}

/// Snowman with the fisher's bobble hat and one mitten, looking up at the skater with its mouth open.
fn snowman(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let r = rot(0.0, 0.0, -8.0) * rot(0.0, 4.0, 0.0);
    let p = |x: f64, y: f64, z: f64| v(SNOWMAN.0, SNOWMAN.1, h + ICE) + r * v(x, y, z);
    let f = |y: f64, x: f64, s: f64, z: f64| p(s * x.to_radians().sin() * y.to_radians().cos(), -s * x.to_radians().cos() * y.to_radians().cos(), z + s * y.to_radians().sin());
    for (z, s) in [(1.55, 2.3), (4.55, 1.72), (7.0, 1.35)] {
        let (c, nz) = (p(0.0, 0.0, z), Noise3::new(0.9, SEED + 20 + z as u64));
        o.push(add(Func(move |x: V3| (x - c).len() - s - 0.09 * nz.at(x), c - V3::splat(s + 0.2), c + V3::splat(s + 0.2)), 0.12));
    }
    let coal = cfg.pick(0.27, 0.36);
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(f(16.0, s * 24.0, 1.36, 7.0), coal * 1.1), 0.02));
    }
    for (a, b) in [(-30.0, -14.0), (-17.0, -26.0), (0.0, -31.0), (17.0, -26.0), (30.0, -14.0)] {
        o.push(add(Sphere(f(b, a, 1.36, 7.0), coal * 0.72), 0.02));
    }
    for a in [28.0, -2.0, -30.0] {
        o.push(add(Sphere(f(a, 0.0, 1.76, 4.55), coal * 1.1), 0.02));
    }
    o.push(add(Cone(f(0.0, 0.0, 1.0, 7.0), f(6.0, -8.0, 3.3, 7.0), 0.42, cfg.pick(0.22, 0.5)), 0.03)); // carrot
    // arms: a forked twig thrown up, a mitten on the other
    let t = cfg.pick(0.36, 0.52);
    let twig = [p(1.4, -0.1, 5.0), p(2.4, -0.1, 6.0), p(2.8, 0.0, 7.6)];
    o.push(add(Tube::new(&twig, &[t * 1.1, t, t], true), 0.06));
    for q in [p(2.1, -0.1, 8.9), p(3.1, 0.2, 9.1), p(3.75, -0.1, 8.2)] {
        o.push(add(Cone(twig[2].lerp(twig[1], 0.1), q, t, cfg.pick(0.3, 0.5)), 0.05));
    }
    let (a, b) = (p(-1.4, -0.4, 4.9), p(-3.1, -1.1, 5.6));
    o.push(add(Cone(a, b, t * 1.1, t), 0.06));
    let u = (b - a).unit();
    let w = UP.perp(u).unit();
    o.push(add(Ring(b, u, 0.42, 0.3), 0.05));
    o.push(add(Ellipsoid(b + u * 1.0, v(0.72, 0.55, 1.0), basis(u, u.cross(w))), 0.08));
    o.push(add(Cone(b + u * 0.5, b + u * 0.95 + w * 0.95, 0.36, 0.33), 0.1));
    // knitted hat with a rolled brim
    let (c, up) = (p(0.0, 0.05, 7.55), (r * v(-0.16, 0.12, 1.0)).unit());
    let m = basis(up, r * v(0.0, 1.0, 0.0));
    let (n, deep) = cfg.choose((18.0, 0.1), (12.0, 0.09));
    let cap = move |x: V3| {
        let q = m.inv(x - c);
        let a = q[1].atan2(q[0]);
        let rib = deep * (n * a).cos().abs();
        let dome = v(q[0], q[1], q[2] * 0.72).len() - 1.38 - rib;
        let brim = (q[0].hypot(q[1]) - 1.32).hypot((q[2] - 0.15) * 0.75) - 0.38 - rib;
        smin(dome.max(-q[2]), brim, 0.05) * 0.8
    };
    o.push(add(Func(cap, c - V3::splat(2.2), c + V3::splat(2.6)), 0.03));
    let mut g = Rng::new(SEED + 23);
    let bob = c + up * 2.2;
    o.push(add(Sphere(bob, 0.62), 0.05));
    for _ in 0..cfg.choose(22, 12) {
        let e = g.normal3(0.0, 1.0).unit();
        o.push(add(Sphere(bob + e * 0.5, cfg.pick(0.32, 0.4)), 0.03));
    }
}

/// Fish hanging head down in the bucket: from where it goes in to its tail.
fn fish(o: &mut Vec<Op>, a: V3, b: V3, flat: V3, cfg: &Cfg) {
    let u = (b - a).unit();
    let w = flat.perp(u).unit();
    o.push(add(Ellipsoid(a.lerp(b, 0.3), v(0.95, 0.6, 1.9), M3([w, u.cross(w), u])), 0.03));
    let t = cfg.pick(0.34, 0.5);
    o.push(add(Cone(a.lerp(b, 0.6), b, 0.6, 0.42), 0.15));
    for s in [-1.0, 1.0] {
        let tip = b + u * 1.5 + w * (1.15 * s);
        let c = b + u * 0.75;
        o.push(add(Sheet::new(&[b - u * 0.1, tip], &[b - u * 0.05 + w * (0.05 * s), c], 0.0, V3::splat(0.0), t), 0.06));
    }
}

/// Staved bucket with the catch.
fn bucket(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let r = rot(-5.0, -5.0, 0.0);
    let c = v(BUCKET.0, BUCKET.1, h + ICE + 0.3);
    let (gap, wall) = (cfg.pick(0.13, 0.12), cfg.pick(0.72, 1.1));
    let at = move |x: V3| {
        let q = r.inv(x - c);
        let (l, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let stave = ((a / TAU * 11.0).rem_euclid(1.0) - 0.5).abs() * TAU / 11.0 * l;
        let wide = 1.75 + 0.1 * q[2];
        let hoop = [0.75, 2.6].iter().map(|z| smoothstep(0.34, 0.24, (q[2] - z).abs())).fold(0.0, f64::max);
        let out = l - wide + (1.0 - hoop) * gap * smoothstep(0.2, 0.06, stave) - 0.17 * hoop;
        smax(out, smax(q[2] - 3.6, -0.8 - q[2], 0.0), 0.12).max(-(l - wide + wall).max(2.9 - q[2])) * 0.85
    };
    o.push(add(Func(at, c - V3::splat(3.2), c + v(3.2, 3.2, 4.5)), 0.05));
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    fish(o, p(-0.4, -0.2, 2.6), p(-1.0, -0.4, 6.0), v(1.0, 0.35, 0.0), cfg);
    fish(o, p(0.5, 0.3, 2.5), p(1.15, 0.7, 5.2), v(0.6, -0.8, 0.0), cfg);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut set = vec![pond(h, r_top, cfg)];
    hole(&mut set, h, cfg);
    snowman(&mut set, h, cfg);
    bucket(&mut set, h, cfg);
    let (skin, late, scarf, hc, r) = mephit(cfg, h);

    let (lo, hi) = (v(-r_top - 1.5, -r_top - 1.5, h - 1.2), v(r_top + 1.5, r_top + 1.5, h + 25.5));
    let mut f = Field::new(lo, hi, cfg.vox(0.115));
    f.apply_ops(&set);
    let mut b = Field::new(lo, hi, cfg.vox(0.115));
    b.apply_ops(&skin);
    // body of split ice; the face stays smooth
    facets(&mut b, cfg.pick(0.95, 1.2), |p| {
        let q = r.inv(p - hc);
        1.0 - smoothstep(0.4, -0.4, q[1]) * smoothstep(3.0, 2.6, q.len())
    });
    b.apply_ops(&late);
    b.apply_ops(&scarf);
    f.d.iter_mut().zip(&b.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.06) as f32);
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(if p[2] < h + 4.0 { p[0].hypot(p[1]) - (r_top - 0.2) } else { -1e3 }));
    f.fill_voids();
    let crown = f.surface_point(hc, UP, 6.0).map_or(0.0, |p| p[2] - h);
    let solid = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
        parts.retain(|p| p.volume() > 0.5);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}
