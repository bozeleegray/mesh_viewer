//! Grootslang, Large, 50 mm base: the primordial elephant-serpent of South African legend that lairs in a
//! bottomless cave in the Richtersveld, hoarding diamonds and luring the greedy to their deaths. It pours out of
//! the cave mouth, throws one heavy loop round its hoard and rears over it, ears flared, mouth open, trunk raised
//! to trumpet. The rest of it is still inside the hill: the tail comes out of a second hole in the rock.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{arange, arclen, gradient};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Func, Local, Op, Prim, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const MOUTH: [f64; 2] = [-9.0, 11.0];
const HOLE: [f64; 2] = [9.6, 15.6];
const SIZE: f64 = 1.18;
const HEAPS: [[f64; 5]; 3] = [[1.0, -17.6, 8.0, 3.6, 1.7], [-8.5, -2.0, 4.0, 5.5, 2.6], [5.5, 1.5, 5.5, 4.5, 2.2]];
/// Tube along a spline through pts, its radii interpolated from rs.
fn taper(pts: &[V3], rs: &[f64], n: usize) -> Tube {
    let qq = spline(pts, n);
    Tube::new(
        &qq,
        &linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
            .collect::<Vec<_>>(),
        false,
    )
}

/// Densely sampled center line.
struct Path {
    /// Length of the line up to each sample.
    s: Vec<f64>,
    /// The same in units of the local radius, so that the scales shrink with the body.
    u: Vec<f64>,
    q: Vec<V3>,
    r: Vec<f64>,
    /// Along the line, towards the back, and to the side.
    t: Vec<V3>,
    o: Vec<V3>,
    b: Vec<V3>,
}

impl Path {
    /// back: which way the back faces at each point.
    fn new(pts: &[V3], rs: &[f64], back: &[V3]) -> Path {
        const STEP: f64 = 0.05;
        let line = spline(pts, 30);
        let places = linspace(0.0, pts.len() as f64 - 1.0, line.len()).collect::<Vec<_>>();
        let l = arclen(&line);
        let s = arange(0.0, l[l.len() - 1], STEP).collect::<Vec<_>>();
        let knots = (0..pts.len()).map(|i| i as f64).collect::<Vec<_>>();
        let axis = |p: &[V3], i: usize| p.iter().map(|q| q[i]).collect::<Vec<_>>();
        let along = |xs: &[f64], p: &[V3], at: &[f64]| {
            let ys = [0, 1, 2].map(|i| axis(p, i));
            at.iter().map(|&x| V3(std::array::from_fn(|i| interp(x, xs, &ys[i])))).collect::<Vec<_>>()
        };
        let idx = s.iter().map(|&x| interp(x, &l, &places)).collect::<Vec<_>>();
        let q = along(&l, &line, &s);
        let r = idx.iter().map(|&x| interp(x, &knots, rs)).collect::<Vec<_>>();
        let t = gradient(&q).into_iter().map(V3::unit).collect::<Vec<_>>();
        let hint = along(&knots, back, &idx);
        let o = hint.iter().zip(&t).map(|(&h, &t)| (h - t * h.dot(t)).unit()).collect::<Vec<_>>();
        let b = t.iter().zip(&o).map(|(t, &o)| t.cross(o)).collect();
        let u = r.iter().scan(0.0, |sum, r| {
            let u = *sum;
            *sum += STEP / r.max(0.3);
            Some(u)
        });
        Path { u: u.collect(), s, q, r, t, o, b }
    }
}

/// Relief of a tube: (length along it, the same in radii, angle round it from the back, radius).
type Relief = Arc<dyn Fn(f64, f64, f64, f64) -> f64 + Send + Sync>;

/// Samples i0..i1 of a path as a tube with a relief of at most `amp`.
fn hide(path: &Arc<Path>, i0: usize, i1: usize, relief: &Relief, amp: f64) -> impl Prim + 'static {
    let (path, relief) = (path.clone(), relief.clone());
    let (lo, hi) = path.q[i0..i1].iter().fold((path.q[i0], path.q[i0]), |(a, b), &q| (a.min(q), b.max(q)));
    let rm = V3::splat(path.r[i0..i1].iter().copied().fold(0.0, f64::max) + amp);
    let shape = move |p: V3| {
        let (mut i, mut near) = (i0, f64::INFINITY);
        for (j, &q) in path.q[i0..i1].iter().enumerate() {
            let w = p - q;
            let far = w.dot(w);
            if far < near {
                (i, near) = (i0 + j, far);
            }
        }
        let w = p - path.q[i];
        let (a, x, y, r) = (w.dot(path.t[i]), w.dot(path.b[i]), w.dot(path.o[i]), path.r[i]);
        let end = i == i0 || i == i1 - 1;
        let d = (x * x + y * y + if end { a * a } else { 0.0 }).sqrt() - r;
        if d.abs() < 1.0 { d - relief(path.s[i], path.u[i] + a / r.max(0.3), x.atan2(y), r) } else { d }
    };
    Func(shape, lo - rm, hi + rm)
}

/// The path cut in overlapping pieces, so that each is evaluated in a small window.
fn tube_ops(path: &Arc<Path>, relief: &Relief, amp: f64, chunk: f64) -> Vec<Op> {
    let count = path.s.len();
    let n = ((path.s[count - 1] / chunk).round() as usize).max(1);
    let c = linspace(0.0, count as f64, n + 1).map(|x| x as usize).collect::<Vec<_>>();
    c.windows(2).map(|w| add(hide(path, w[0], (w[1] + 3).min(count), relief, amp), 0.0)).collect()
}

/// Overlapping rhombic scales, n round the body, each lifted at its tail-side corner and keeled.
fn scales(u: f64, th: f64, n: f64, amp: f64) -> f64 {
    let uu = u * n / (2.0 * PI) / 1.25;
    let vv = th * n / (2.0 * PI);
    let (fa, fb) = (modulo(uu + vv, 1.0), modulo(uu - vv, 1.0));
    let e = fa.min(1.0 - fa).min(fb.min(1.0 - fb));
    let lift = 1.0 - 0.5 * (fa + fb);
    let keel = (1.0 - (fa - fb).abs() / 0.22).clamp(0.0, 1.0);
    amp * smoothstep(0.0, 0.2, e) * (0.45 + 0.75 * lift + 0.35 * keel) - 0.5 * amp
}

/// Broad plates across the belly, each overlapping the next towards the tail.
fn plates(u: f64) -> f64 {
    let amp = 0.24;
    let f = modulo(u / 0.36, 1.0);
    amp * smoothstep(0.0, 0.16, f) * (1.25 - 0.85 * f) - 0.35 * amp
}

/// A net of folds: the zero lines of two noises, cut in as grooves.
fn creases(n1: &Noise3, n2: &Noise3, a: f64, b: f64, c: f64) -> f64 {
    let g1 = (1.0 - n1.at(v(a, b, c)).abs() / 0.24).clamp(0.0, 1.0);
    let g2 = (1.0 - n2.at(v(a, b, c)).abs() / 0.2).clamp(0.0, 1.0);
    -0.17 * g1 - 0.11 * g2
}

fn body_relief(cfg: &Cfg, seed: u64, ll: f64) -> Relief {
    let amp = cfg.pick(0.22, 0.17);
    let (n1, n2, n3) = (Noise3::new(1.0, seed), Noise3::new(0.75, seed + 1), Noise3::new(3.0, seed + 2));
    let relief = move |s: f64, u: f64, th: f64, r: f64| {
        let (x, y) = (th.sin() * r, th.cos() * r);
        let belly = smoothstep(2.12, 2.22, th.abs());
        let snake = scales(u, th, 20.0, amp) * (1.0 - belly) + plates(u) * belly;
        // vertebral ridge
        let snake = snake + 0.22 * (-(th / 0.22).powi(2)).exp() * (1.0 - belly);
        let hide = creases(&n1, &n2, s * 1.5, x * 0.55, y * 0.55) + 0.05;
        let w = smoothstep(ll - 11.0, ll - 5.5, s + 1.6 * n3.at(v(s, x, y))) * (1.0 - 0.85 * belly);
        snake * (1.0 - w) + hide * w
    };
    Arc::new(relief)
}

fn trunk_relief(seed: u64) -> Relief {
    let (n1, n2) = (Noise3::new(1.6, seed), Noise3::new(0.5, seed + 1));
    let relief = move |s: f64, _: f64, th: f64, r: f64| {
        let (x, y) = (th.sin() * r, th.cos() * r);
        let w = s + 0.32 * n1.at(v(s, x, y));
        let pitch = 0.72;
        let g = (1.0 - (modulo(w / pitch, 1.0) - 0.5).abs() / 0.24).clamp(0.0, 1.0);
        let top = 0.6 + 0.4 * th.cos(); // folds are deepest on the outer face
        let under = (-((th.abs() - 2.45) / 0.3).powi(2)).exp() - 1.2 * (-((th.abs() - PI) / 0.45).powi(2)).exp();
        -0.2 * g * top + 0.12 * r * 0.6 * under + 0.04 * n2.at(v(s, x, y))
    };
    Arc::new(relief)
}

/// Distance in cells from each cell where `inside` to the nearest cell where not, on a grid of nb columns
/// (`scipy.ndimage.distance_transform_edt`).
fn distance(inside: &[bool], nb: usize) -> Vec<f64> {
    let na = inside.len() / nb;
    let far = (na + nb) as f64;
    // nearest along a, then the best of those along b
    let mut along = vec![0.0; inside.len()];
    for j in 0..nb {
        let mut last = far;
        for i in 0..na {
            last = if inside[i * nb + j] { last + 1.0 } else { 0.0 };
            along[i * nb + j] = last;
        }
        last = far;
        for i in (0..na).rev() {
            last = if inside[i * nb + j] { last + 1.0 } else { 0.0 };
            along[i * nb + j] = along[i * nb + j].min(last);
        }
    }
    let best = |(n, &inside): (usize, &bool)| {
        let row = &along[n / nb * nb..][..nb];
        let square = |(j, g): (usize, &f64)| g * g + (j as f64 - (n % nb) as f64).powi(2);
        if inside { row.iter().enumerate().map(square).fold(f64::INFINITY, f64::min).sqrt() } else { 0.0 }
    };
    inside.iter().enumerate().map(best).collect()
}

/// Side of a cell of the maps of an ear.
const CELL: f64 = 0.05;
const EAR: [[f64; 2]; 14] = [
    [-1.2, 2.6],
    [0.9, 4.9],
    [3.4, 6.0],
    [6.2, 5.5],
    [8.3, 3.6],
    [8.9, 1.0],
    [8.2, -1.4],
    [7.0, -3.4],
    [5.9, -5.6],
    [4.5, -7.2],
    [3.1, -6.4],
    [1.9, -4.3],
    [0.4, -2.9],
    [-1.2, -2.2],
];

/// One ear: a thin sheet cut to an outline, cupped and rippled, with a rolled top edge, veins and torn hems. Columns of m:
/// outwards, up, forwards; s: its side.
fn ear(cfg: &Cfg, c: V3, m: M3, s: f64, seed: u64) -> impl Prim + 'static {
    let thick = cfg.pick(0.34, 0.54); // half of it
    let outline = EAR.iter().chain(&EAR[..1]).map(|&[a, b]| v(a, b, 0.0)).collect::<Vec<_>>();
    let outline = spline(&outline, 12);
    let mut rng = Rng::new(seed);
    let (lo, hi) = outline.iter().fold((outline[0], outline[0]), |(a, b), &q| (a.min(q), b.max(q)));
    let g0 = [lo[0] - 1.5, lo[1] - 1.5];
    let [na, nb] = [0, 1].map(|i| ((hi[i] + 1.5 - g0[i]) / CELL) as usize);
    let map = |g: &dyn Fn(f64, f64) -> f64| {
        (0..na * nb).map(|n| g(g0[0] + CELL * (n / nb) as f64, g0[1] + CELL * (n % nb) as f64)).collect::<Vec<_>>()
    };
    let within = |a: f64, b: f64| {
        let crossed =
            |w: &[V3]| (w[0][1] > b) != (w[1][1] > b) && a < w[0][0] + (w[1][0] - w[0][0]) * (b - w[0][1]) / (w[1][1] - w[0][1]);
        outline.windows(2).filter(|w| crossed(w)).count() % 2 == 1
    };
    // torn hem: narrow wedges and a hole
    let tears = [([8.9, 0.2], 186.0_f64, 1.7, 0.62), ([7.4, -3.0], 150.0, 1.4, 0.5), ([5.4, -6.6], 108.0, 1.3, 0.45)];
    let torn = |a: f64, b: f64| {
        let wedge = |&([pa, pb], angle, depth, width): &([f64; 2], f64, f64, f64)| {
            let (sa, ca) = angle.to_radians().sin_cos();
            let (la, lb) = ((a - pa) * ca + (b - pb) * sa, -(a - pa) * sa + (b - pb) * ca);
            la < depth && la > -2.0 && lb.abs() < width * (1.0 - la / depth) * 0.8 + 0.05
        };
        tears[if s > 0.0 { 0 } else { 1 }..].iter().any(wedge) || (s < 0.0 && (a - 6.7).hypot(b - 2.7) <= 0.5)
    };
    // distance outside the outline, negative inside
    let outside = |mask: Vec<bool>| {
        let rest = mask.iter().map(|m| !m).collect::<Vec<_>>();
        distance(&rest, nb).into_iter().zip(distance(&mask, nb)).map(|(o, i)| (o - i) * CELL).collect::<Vec<_>>()
    };
    let whole = map(&|a, b| f64::from(within(a, b))).into_iter().map(|x| x > 0.0).collect::<Vec<_>>();
    let ragged = map(&|a, b| f64::from(torn(a, b))).into_iter().zip(&whole).map(|(t, &w)| w && t == 0.0).collect::<Vec<_>>();
    let (edges, rims) = (outside(ragged), outside(whole));
    let wrinkles = Noise2::new(1.1, seed);
    let phase = rng.uniform(0.0, 6.0);
    // veins: fans from the root
    let mut lines = Vec::new();
    for angle in [62.0, 38.0, 14.0, -12.0, -38.0, -62.0_f64] {
        let mut q = [0.4, 0.4];
        for step in (0..14).map(f64::from) {
            let (sin, cos) = (angle + 14.0 * (step * 0.55 + angle).sin()).to_radians().sin_cos();
            lines.push((q, [0.55 * cos, 0.55 * sin], 0.012 * step));
            q = [q[0] + 0.55 * cos, q[1] + 0.55 * sin];
        }
    }
    let veins = map(&|a, b| {
        let far = |&(q, ab, more): &([f64; 2], [f64; 2], f64)| {
            let t = (((a - q[0]) * ab[0] + (b - q[1]) * ab[1]) / (ab[0] * ab[0] + ab[1] * ab[1])).clamp(0.0, 1.0);
            (a - q[0] - ab[0] * t).hypot(b - q[1] - ab[1] * t) + more
        };
        lines.iter().map(far).fold(9.0, f64::min)
    });
    // forward offset: cupped towards the front, hem rippled, top edge leaning over
    let sheet = move |a: f64, b: f64| {
        let q = (a / 8.5).clamp(0.0, 1.2);
        1.5 * q * q - 0.9 * (PI * q.min(1.0)).sin() + 0.55 * q * (b * 0.95 + phase * 0.1 + 0.6).sin() + 0.03 * b.max(0.0).powi(2)
    };
    let shape = move |p: V3| {
        let V3([a, b, h]) = m.inv((p - c) / SIZE);
        // bilinear, held at the edges
        let split = |x: f64, n: usize| {
            let x = x.clamp(0.0, (n - 1) as f64);
            let i = (x as usize).min(n - 2);
            (i, x - i as f64)
        };
        let ((i, fa), (j, fb)) = (split((a - g0[0]) / CELL, na), split((b - g0[1]) / CELL, nb));
        let at = |g: &[f64]| {
            let row = |i: usize| g[i * nb + j] * (1.0 - fb) + g[i * nb + j + 1] * fb;
            row(i) * (1.0 - fa) + row(i + 1) * fa
        };
        let (out, edge, vein) = (at(&edges), at(&rims), at(&veins));
        let z = h - sheet(a, b);
        let t = thick + 0.55 * (-a.max(0.0) / 1.6).exp(); // thick at the root
        let t = t + 0.15 * (1.0 - vein / 0.34).clamp(0.0, 1.0) + 0.05 * wrinkles.at(a * 1.3, b * 0.8);
        let flat = smax((z.abs() - t) * 0.85, out, 0.3);
        if b <= -1.8 {
            return SIZE * flat;
        }
        // rolled edge along the top and the outside
        let roll = (edge + 0.35).hypot(z - 0.25) - (thick + 0.16 - 0.3 * ((1.8 - b) / 3.6).clamp(0.0, 1.0));
        SIZE * flat.min(if a > 0.4 { smax(roll, out, 0.1) } else { 9.0 })
    };
    let e = V3::splat(12.0 * SIZE);
    Func(shape, c - e, c + e)
}

/// Elephant head. Local frame: face towards -y, z up, c in the middle of the skull. Returns the skin ops,
/// then the ops that go on after the skin has been creased.
fn head(cfg: &Cfg, c: V3, mm: M3) -> (Local, Vec<Op>, Vec<Op>) {
    let ll = Local { c: c, r: mm, s: SIZE };
    let tt = |pts: &[V3], rs: &[f64], n: usize| {
        taper(
            &pts.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| SIZE * r).collect::<Vec<_>>(),
            n,
        )
    };
    let mut skin = vec![
        add(ll.ell(v(0.0, 0.7, 0.7), v(3.3, 3.4, 3.5), M3::ID), 1.4),
        add(ll.ell(v(0.0, -2.2, -0.2), v(2.2, 2.0, 3.0), M3::ID), 1.2),
        add(ll.ell(v(0.0, -1.6, 2.6), v(2.1, 1.7, 1.7), M3::ID), 1.0),
    ];
    let mut hard = Vec::new();
    for s in [-1.0, 1.0] {
        // crown jowl hollow temple
        skin.push(add(ll.ell(v(s * 1.25, 0.2, 2.9), v(1.8, 2.3, 1.7), M3::ID), 0.7));
        skin.push(add(ll.ell(v(s * 2.3, 0.0, -1.6), v(1.3, 2.2, 2.2), M3::ID), 1.0));
        skin.push(sub(ll.ell(v(s * 3.35, -1.5, 2.3), v(0.9, 1.2, 1.3), M3::ID), 0.9));
        skin.push(add(
            tt(
                &[v(s * 1.3, -3.6, 1.75), v(s * 2.3, -3.2, 1.65), v(s * 3.0, -2.1, 1.15), v(s * 3.3, -0.8, 0.2)],
                &[0.5, 0.62, 0.62, 0.6],
                6,
            ),
            0.55,
        ));
        skin.push(add(
            tt(&[v(s * 1.35, -2.4, -0.9), v(s * 1.75, -3.7, -1.9), v(s * 2.05, -4.7, -2.6)], &[1.35, 1.2, 1.05], 6),
            0.7,
        ));
    }
    // open mouth between the tusks, then the jaw below it
    skin.push(sub(tt(&[v(0.0, -0.6, -2.9), v(0.0, -3.0, -3.5), v(0.0, -5.4, -3.8)], &[0.9, 1.25, 1.6], 6), 0.4));
    let jaw = vec![v(0.0, -0.2, -3.6), v(0.0, -2.0, -4.9), v(0.0, -3.6, -5.8), v(0.0, -4.9, -6.0)];
    for s in [-1.0, 1.0] {
        skin.push(add(
            tt(
                &[v(s * 1.9, 0.4, -2.6), v(s * 1.65, -1.6, -4.4), v(s * 1.0, -3.4, -5.5), v(s * 0.25, -4.7, -5.9)],
                &[1.15, 0.85, 0.7, 0.6],
                6,
            ),
            0.55,
        ));
    }
    skin.push(add(tt(&jaw, &[1.4, 1.0, 0.75, 0.6], 6), 0.4));
    // tongue
    hard.push(add(
        tt(&[v(0.0, -0.8, -3.5), v(0.0, -2.2, -4.2), v(0.0, -3.4, -4.9), v(0.0, -4.2, -5.0)], &[0.9, 0.72, 0.62, 0.5], 6),
        0.12,
    ));
    for s in [-1.0, 1.0] {
        let e = v(s * 2.42, -3.12, 0.72);
        let o = v(s * 0.72, -0.68, -0.05).unit();
        let ee = basis(o, v(0.0, 0.0, 1.0)); // columns: along the eye, up, outwards
        let qq = |a: f64, b: f64, d: f64| e + ee * v(a, b, d);
        hard.push(sub(ll.sphere(qq(0.0, 0.0, 0.35), 0.62), 0.2));
        hard.push(add(ll.sphere(qq(0.0, -0.02, -0.12), 0.56), 0.0));
        hard.push(sub(ll.cone(qq(0.0, 0.0, 0.36), qq(0.0, 0.0, 0.7), 0.15, 0.15), 0.03));
        for [up, rr] in [[1.0, 0.24], [-1.0, 0.2]] {
            // lids
            let arc = linspace(0.0, PI, 9)
                .map(|w| qq(0.78 * w.cos(), up * (if up > 0.0 { 0.46 } else { 0.42 }) * w.sin() + 0.02, 0.18 + 0.2 * w.sin()))
                .collect::<Vec<_>>();
            hard.push(add(Tube::new(&arc.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), &vec![rr; 9], false), 0.08));
        }
        for j in [1.0, 2.0] {
            // bags under the eye
            let arc = linspace(0.4, PI - 0.4, 7)
                .map(|w| qq((0.75 + 0.1 * j) * w.cos(), -(0.5 + 0.34 * j) * w.sin() - 0.05, 0.05 + 0.1 * w.sin()))
                .collect::<Vec<_>>();
            hard.push(add(Tube::new(&arc.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), &vec![0.17; 7], false), 0.14));
        }
        // tusk, out of a fold of lip
        let tk = vec![
            v(s * 1.75, -3.6, -1.9),
            v(s * 2.2, -5.5, -3.2),
            v(s * 3.0, -8.0, -4.2),
            v(s * 3.5, -10.6, -3.8),
            v(s * 3.3, -12.8, -2.0),
            v(s * 2.7, -13.9, 0.2),
        ];
        hard.push(add(tt(&tk, &[0.95, 0.92, 0.84, 0.72, 0.56, cfg.tip(0.24)], 8), 0.0));
        let (a, b) = (ll.p(tk[1]), ll.p(tk[2]));
        let (d, bb) = ((b - a).unit(), basis(b - a, v(0.0, 0.0, 1.0)));
        let ring = linspace(0.0, 2.0 * PI, 15).map(|w| a - d * 0.35 + bb * v(w.cos(), w.sin(), 0.0) * SIZE).collect::<Vec<_>>();
        hard.push(add(Tube::new(&ring, &vec![0.3; 15], false), 0.16));
    }
    (ll, skin, hard)
}

fn trunk(cfg: &Cfg, ll: &Local, seed: u64) -> Vec<Op> {
    let pts = vec![
        v(0.0, -1.9, 1.2),
        v(0.0, -3.6, 0.6),
        v(0.0, -5.6, -0.7),
        v(0.0, -7.8, -0.9),
        v(0.0, -9.6, 0.6),
        v(0.0, -10.1, 3.2),
        v(0.0, -9.4, 5.9),
        v(0.1, -9.3, 8.0),
        v(0.5, -10.7, 9.6),
        v(0.8, -12.3, 9.5),
    ];
    let back = [
        v(0.0, -0.6, 1.0),
        v(0.0, -0.4, 1.0),
        v(0.0, 0.1, 1.0),
        v(0.0, 0.6, 1.0),
        v(0.0, 1.0, 0.6),
        v(0.0, 1.0, 0.0),
        v(0.0, 1.0, 0.0),
        v(0.0, 1.0, 0.5),
        v(0.0, 0.5, 1.0),
        v(0.0, 0.1, 1.0),
    ]
    .into_iter()
    .map(|q| ll.r * q)
    .collect::<Vec<_>>();
    // the outer face of the trunk is its front, which turns under where it curls up
    let mut back = back.iter().copied().enumerate().map(|(i, b)| if i < 3 { b } else { -b.unit() }).collect::<Vec<_>>();
    back[2] = ll.r * v(0.6, -0.5, 0.5);
    back[3] = ll.r * v(0.6, -0.5, -0.6);
    let path = Path::new(
        &pts.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
        &[1.95, 1.95, 1.75, 1.55, 1.4, 1.25, 1.1, 0.96, 0.86, 0.86].into_iter().map(|r| SIZE * r).collect::<Vec<_>>(),
        &back,
    );
    let path = Arc::new(path);
    let mut ops = tube_ops(&path, &trunk_relief(seed), 0.35, 6.0);
    ops[0].k = 0.7;
    let (q, t, o) = (path.q[path.q.len() - 1], path.t[path.t.len() - 1], ll.r * v(0.0, 0.0, 1.0));
    let side = t.cross(o).unit();
    ops.push(add(Cone(q - t * 0.2, q + t * 0.25, 1.0, 1.02), 0.2));
    for [sg, l] in [[1.0, 0.35], [-1.0, 0.1]] {
        // the two fingers of an African elephant's trunk
        ops.push(add(Cone(q + o * sg * 0.62, q + t * (0.7 + l) + o * sg * 0.5, 0.45, cfg.r_feature(0.3)), 0.25));
        ops.push(sub(Cone(q + side * sg * 0.42 + t * 0.6, q + side * sg * 0.4 + t * 1.6, 0.3, 0.36), 0.08));
    }
    ops
}

/// Fractured boulder: random planes round an ellipsoid, shared tilted bedding, rough faces.
fn rock(c: V3, radii: V3, seed: u64, noise: &Arc<[Noise3; 2]>, planes: usize) -> impl Prim + 'static {
    let mut rng = Rng::new(seed);
    let turn = rng.uniform(0.0, 6.0);
    let normals = (0..planes).map(|i| {
        let i = i as f64 + 0.5;
        let (ph, th) = ((1.0 - 2.0 * i / planes as f64).acos(), PI * (1.0 + 5.0_f64.sqrt()) * i + turn);
        (v(ph.sin() * th.cos(), ph.sin() * th.sin(), ph.cos()) + rng.normal3(0.0, 0.16)).unit()
    });
    let normals = normals.collect::<Vec<_>>();
    let sides = normals.into_iter().map(|n| (n, rng.uniform(0.76, 1.0), n.zip(radii, |a, r| a / r).len())).collect::<Vec<_>>();
    let k = 0.05 * radii[0].min(radii[1]).min(radii[2]);
    let noise = noise.clone();
    let shape = move |p: V3| {
        let q = (p - c).zip(radii, |a, r| a / r);
        let d = sides.iter().map(|&(n, off, slope)| (n.dot(q) - off) / slope).reduce(|a, b| smax(a, b, k)).unwrap_or(0.0);
        if d.abs() >= 1.2 {
            return d;
        }
        let w1 = noise[0].at(p);
        // bedding: ledges of uneven depth, dipping to one side
        let f = modulo((p[2] + 0.22 * p[0] + 0.10 * p[1] + 0.5 * w1) / 1.9, 1.0);
        let ledge = 0.24 * f - 0.24 * (1.0 - f.min(1.0 - f) / 0.10).clamp(0.0, 1.0);
        let crack = 0.20 * (1.0 - w1.abs() / 0.07).clamp(0.0, 1.0);
        d - (ledge - crack + 0.13 * noise[1].at(p) - 0.1)
    };
    let e = radii * 1.25 + V3::splat(0.4);
    Func(shape, c - e, c + e)
}

/// Diamond as a convex hull: brilliant cut (table, crown, girdle, culet), or a rough octahedron.
fn gem(c: V3, r: f64, mm: M3, rough: bool) -> Manifold {
    let mut pts = vec![v(0.0, 0.0, -1.0)];
    if rough {
        pts = [1.0, -1.0].into_iter().flat_map(|s| [v(s, 0.0, 0.0), v(0.0, s, 0.0), v(0.0, 0.0, 1.1 * s)]).collect();
    } else {
        for i in 0..6 {
            let (sin, cos) = (PI / 3.0 * i as f64).sin_cos();
            pts.extend([v(cos, sin, -0.05), v(cos, sin, 0.05), v(0.5 * cos, 0.5 * sin, 0.56)]);
        }
    }
    Manifold::hull_pts(&pts.into_iter().map(|p| (c + mm * (p * r)).0).collect::<Vec<_>>())
}

fn skull(c: V3, mm: M3, s: f64) -> Vec<Op> {
    let ll = Local { c: c, r: mm, s: s };
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.25, 1.1), v(0.95, 1.2, 1.0), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.65, 0.45), v(0.66, 0.55, 0.75), M3::ID), 0.3),
        add(ll.cone(v(-0.55, -0.8, 1.05), v(0.55, -0.8, 1.05), 0.27, 0.27), 0.15),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ll.cone(v(sx * 0.5, -0.85, 0.45), v(sx * 0.95, 0.0, 0.5), 0.2, 0.2), 0.12));
        ops.push(sub(ll.sphere(v(sx * 0.4, -1.17, 0.72), 0.31), 0.05));
    }
    ops.push(sub(ll.cone(v(0.0, -1.3, 0.42), v(0.0, -1.3, 0.22), 0.13, 0.19), 0.03));
    for i in -2..3 {
        ops.push(sub(
            ll.cone(
                v(i as f64 * 0.2 + 0.1, -1.3 + 0.05 * (i as f64).abs(), 0.03),
                v(i as f64 * 0.2 + 0.1, -1.25 + 0.05 * (i as f64).abs(), -0.35),
                0.05,
                0.05,
            ),
            0.02,
        ));
    }
    ops
}

/// Haft from a (butt) to b (head); n is the direction of the points.
fn pickaxe(cfg: &Cfg, a: V3, b: V3, n: V3) -> Vec<Op> {
    let d = (b - a).unit();
    let n = (n - d * n.dot(d)).unit();
    let rh = cfg.r_haft(0.45);
    let mut ops = vec![add(Cone(a, b + d * 0.5, rh, rh * 1.1), 0.05), add(Cone(b - d * 0.35, b + d * 0.3, 0.8, 0.8), 0.08)];
    for s in [-1.0, 1.0] {
        ops.push(add(taper(&[b, b + n * s * 1.8 - d * 0.12, b + n * s * 3.7 - d * 0.95], &[0.66, 0.55, cfg.tip(0.25)], 6), 0.1));
    }
    ops
}

/// Split canvas sack lying on its side, its mouth open towards -y local.
fn sack(c: V3, yaw: f64) -> Vec<Op> {
    let mm = rot(0.0, 0.0, yaw);
    let ll = Local { c: c, r: mm, s: 1.0 };
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.6, 1.1), v(1.9, 2.2, 1.35), M3::ID), 0.0),
        add(ll.ell(v(0.2, -1.2, 0.9), v(1.25, 1.3, 0.95), M3::ID), 0.5),
    ];
    for i in 0..9 {
        let w = 2.0 * PI * i as f64 / 9.0;
        ops.push(add(
            ll.cone(v(1.0 * w.cos(), -1.9, 0.95 + 0.72 * w.sin()), v(1.55 * w.cos(), -3.0, 0.98 + 1.05 * w.sin()), 0.45, 0.42),
            0.3,
        ));
        ops.push(sub(
            taper(
                &[
                    ll.p(v(1.15 * w.cos(), -1.6, 0.9 + 0.9 * w.sin())),
                    ll.p(v(1.75 * (w + 0.1).cos(), -0.3, 1.05 + 1.25 * (w + 0.1).sin())),
                    ll.p(v(1.95 * (w + 0.2).cos(), 0.9, 1.1 + 1.4 * (w + 0.2).sin())),
                ],
                &[0.17, 0.14, 0.05],
                6,
            ),
            0.12,
        ));
    }
    ops.push(sub(ll.cone(v(0.1, -1.7, 0.95), v(0.0, -3.6, 1.0), 0.6, 0.95), 0.1));
    let ring = linspace(0.0, 2.0 * PI, 13).map(|w| ll.p(v(1.12 * w.cos(), -1.85, 0.93 + 0.84 * w.sin()))).collect::<Vec<_>>();
    ops.push(add(Tube::new(&ring, &vec![0.26; 13], false), 0.06));
    ops
}

/// Height of the piled-up hoard above the base top.
fn heap(x: f64, y: f64) -> f64 {
    let mut h: f64 = 0.0;
    for [cx, cy, a, b, t] in HEAPS {
        let q = ((x - cx) / a).powi(2) + ((y - cy) / b).powi(2);
        h = h.max(t * (1.0 - q).clamp(0.0, 1.0).powf(0.7));
    }
    h
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2047;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let r_out = r_top - 0.35;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 42.0), cfg.vox(0.125));
    // course of the body: out of the cave, one loop round the base, then up
    let (up, bk) = (v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.25));
    let course = vec![
        (v(-3.0, 16.0, 4.6), 3.0, up),
        (v(MOUTH[0], MOUTH[1], 4.2), 3.2, up),
        (v(-14.0, 5.6, 3.3), 3.4, up),
        (v(-16.2, -1.4, 3.0), 3.5, up),
        (v(-12.6, -8.4, 3.0), 3.6, up),
        (v(-4.6, -11.6, 3.05), 3.7, up),
        (v(4.6, -11.2, 3.1), 3.75, up),
        (v(12.6, -7.2, 3.1), 3.8, up),
        (v(15.4, 0.6, 3.1), 3.8, up),
        (v(10.8, 7.2, 3.3), 3.8, up),
        (v(3.0, 8.2, 4.3), 3.75, up),
        (v(-3.4, 4.6, 6.2), 3.7, v(0.2, 0.3, 1.0)),
        (v(-4.2, -1.4, 8.7), 3.45, v(-0.8, 0.3, 0.9)),
        (v(0.4, -3.2, 11.8), 3.2, v(-0.2, -0.3, 1.0)),
        (v(3.4, 0.4, 14.8), 2.95, v(0.9, 0.6, 0.4)),
        (v(2.2, 2.6, 18.6), 2.75, v(0.4, 1.0, 0.2)),
        (v(0.4, 1.4, 22.4), 2.6, bk),
        (v(0.0, -1.2, 25.2), 2.5, bk),
    ];
    let path = Path::new(
        &course.iter().copied().map(|(V3([x, y, z]), _, _)| v(x, y, hh + z)).collect::<Vec<_>>(),
        &course.iter().copied().map(|(_, r, _)| r).collect::<Vec<_>>(),
        &course.iter().copied().map(|(_, _, b)| b).collect::<Vec<_>>(),
    );
    let path = Arc::new(path);
    let mut body = tube_ops(&path, &body_relief(cfg, seed, path.s[path.s.len() - 1]), 0.45, 8.0);
    let tail = vec![
        (v(3.0, 15.8, 5.0), 2.5),
        (v(HOLE[0], HOLE[1], 6.0), 2.2),
        (v(14.4, 14.6, 4.4), 1.95),
        (v(17.8, 10.6, 1.7), 1.65),
        (v(20.2, 5.4, 1.15), 1.35),
        (v(21.4, -0.6, 0.95), 1.1),
        (v(20.6, -6.4, 0.85), 0.9),
        (v(17.6, -11.2, 0.8), 0.72),
        (v(14.6, -13.4, 0.9), 0.58),
        (v(13.8, -15.6, 0.8), 0.45),
        (v(15.6, -16.4, 0.75), cfg.r_feature(0.32)),
    ];
    let tpath = Path::new(
        &tail.iter().copied().map(|(V3([x, y, z]), _)| v(x, y, hh + z)).collect::<Vec<_>>(),
        &tail.iter().copied().map(|(_, r)| r).collect::<Vec<_>>(),
        &vec![up; tail.len()],
    );
    let tpath = Arc::new(tpath);
    let amp = cfg.pick(0.22, 0.17);
    let trel: Relief =
        Arc::new(move |_, u, th, r| (scales(u, th, 16.0, amp) + 0.12 * (-(th / 0.25).powi(2)).exp()) * (r / 2.1).clamp(0.3, 1.0));
    let tail = tube_ops(&tpath, &trel, 0.4, 8.0);
    // cave
    let noise = Arc::new([Noise3::new(3.2, seed + 11), Noise3::new(0.8, seed + 12)]);
    let rocks = vec![
        [v(-1.0, 16.8, hh + 2.0), v(8.0, 4.8, 8.0)],
        [v(-15.0, 11.8, hh + 2.2), v(3.6, 4.6, 8.2)],
        [v(-9.0, 15.6, hh + 4.0), v(6.4, 4.6, 9.8)],
        [v(-8.8, 13.0, hh + 10.2), v(6.6, 4.0, 3.4)],
        [v(-1.2, 14.4, hh + 2.0), v(3.6, 3.6, 8.2)],
        [v(6.2, 16.0, hh + 1.0), v(6.0, 4.4, 11.4)],
        [v(12.6, 14.8, hh + 0.4), v(3.8, 3.4, 4.4)],
        [v(-12.8, 14.4, hh + 11.6), v(3.0, 2.6, 2.6)],
        [v(-18.6, 7.2, hh + 0.2), v(2.2, 2.4, 2.6)],
        [v(5.0, 13.2, hh + 0.2), v(2.6, 2.0, 3.4)],
    ];
    f.apply_ops(
        &rocks
            .iter()
            .copied()
            .enumerate()
            .map(|(i, [c, r])| add(rock(c, r, seed + 20 + i as u64, &noise, 17), 0.0))
            .collect::<Vec<_>>(),
    );
    // keep the back of the crag rough where it meets the edge of the base
    f.map(|p, d| {
        let r = p[0].hypot(p[1]);
        if r > r_out - 2.6 && d < 0.5 {
            d.max(r - (r_out - 0.9 + 0.8 * noise[0].at(p) - 0.12 * (p[2] - hh) + 0.15 * noise[1].at(p)))
        } else {
            d
        }
    });
    let bore = (50..(path.s.len() as f64 * 0.14) as usize).step_by(25).map(|i| path.q[i] + v(0.0, 0.0, 0.7)).collect::<Vec<_>>();
    f.sub(Tube::new(&bore, &linspace(4.0, 5.0, bore.len()).collect::<Vec<_>>(), false), 0.3);
    let bore =
        (95..(tpath.s.len() as f64 * 0.36) as usize).step_by(20).map(|i| tpath.q[i] + v(0.0, 0.0, 0.2)).collect::<Vec<_>>();
    f.sub(Tube::new(&bore, &linspace(2.5, 2.75, bore.len()).collect::<Vec<_>>(), false), 0.25);
    let lintel = [
        [-13.6, 9.6, -0.3, 0.2],
        [-10.6, 10.6, 0.0, 0.3],
        [-7.2, 10.4, 0.1, 0.3],
        [-4.6, 9.4, 0.2, 0.1],
        [-15.6, 6.4, -0.1, 0.0],
        [-1.6, 6.0, 0.1, 0.2],
        [0.6, 4.0, 0.2, 0.3],
    ]
    .into_iter()
    .map(|[x, z, dx, dz]| [v(x, 13.8, hh + z), v(dx, -1.0, dz)])
    .map(|[o, d]| if f.sample(o) < 0.0 { f.surface_point(o, d, 40.0) } else { None })
    .collect::<Vec<_>>();
    // the hoard's bed, then the beast on top
    let bed = Noise2::new(1.3, seed + 5);
    f.add(
        Func(
            move |p: V3| (p[2] - hh - heap(p[0], p[1]) * (1.0 + 0.14 * bed.at(p[0], p[1])) + 0.25) * 0.7,
            v(-r_top, -r_top, hh - 1.0),
            v(r_top, 8.0, hh + 3.2),
        ),
        0.0,
    );
    body.extend(tail);
    f.apply_ops(&body);
    let hc = path.q[path.q.len() - 1] + v(0.0, -1.9, 0.6);
    let mh = rot(0.0, 0.0, -5.0) * rot(-6.0, 0.0, 0.0);
    let (ll, skin, hard) = head(cfg, hc, mh);
    f.apply_ops(&skin);
    // creased skin on the head (the neck below has its own)
    let (lo, hi) = (hc - v(6.5, 7.5, 8.8), hc + v(6.5, 6.0, 7.5));
    let (n1, n2, step) = (Noise3::new(1.0, seed + 31), Noise3::new(0.7, seed + 32), f.h);
    f.map(|p, d| {
        // to the first node past each side
        let on_head = (0..3).all(|i| p[i] > lo[i] - step && p[i] < hi[i] + step);
        if !on_head || d.abs() >= 0.6 {
            return d;
        }
        let q = mh.inv(p - hc) / SIZE;
        let fade = smoothstep(-7.0, -5.0, q[2]) * (1.0 - smoothstep(3.6, 5.2, q[1]));
        d - fade * (creases(&n1, &n2, q[0] * 0.7, q[1] * 0.8, q[2] * 1.3) + 0.04)
    });
    let mut ops = trunk(cfg, &ll, seed + 40);
    ops.extend(hard);
    f.apply_ops(&ops);
    for s in [-1.0, 1.0] {
        let out = mh * v(s * 0.9, 0.42, 0.06).unit();
        let fw = mh * v(s * 0.42, -0.9, 0.1).unit();
        let upv = fw.cross(out).unit() * s * -1.0;
        let upv = if upv[2] > 0.0 { upv } else { -upv };
        f.add(ear(cfg, ll.p(v(s * 2.9, 0.9, 1.0)), M3([out, upv, fw]), s, (seed as f64 + 50.0 + s) as u64), 0.55);
    }
    let head_top = ll.p(v(0.0, 0.2, 4.6))[2] - hh;
    // the last visitor
    let mut ops = skull(v(10.4, -17.4, hh + 0.1), rot(0.0, 0.0, 24.0) * rot(-8.0, 14.0, 0.0), 1.35);
    ops.extend(pickaxe(cfg, v(-7.6, -20.4, hh + 0.3), v(-9.6, -13.6, hh + 6.7), v(1.0, 0.35, 0.0)));
    ops.extend(sack(v(-13.6, -15.2, hh - 0.1), 38.0));
    for [x, y, a, l] in [[13.0_f64, -18.0_f64, 60.0_f64, 3.4_f64], [7.4, -20.6, -15.0, 3.0]] {
        // long bones
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * l / 2.0;
        let (c, rb) = (v(x, y, hh + 0.55), cfg.r_feature(0.36));
        let w = d.cross(v(0.0, 0.0, 1.0)).unit() * 0.3;
        ops.push(add(Cone(c - d, c + d, rb, rb), 0.0));
        ops.extend(
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|e| [-1.0, 1.0].into_iter().map(move |g| add(Sphere(c + d * e + w * g, rb * 1.3), 0.1)))
                .collect::<Vec<_>>(),
        );
    }
    for _ in 0..26 {
        // rubble
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(17.5, 22.6));
        let (x, y, r) = (rr * a.cos(), rr * a.sin(), rng.uniform(0.45, 0.95));
        let part = rng.integers(0, 1 << 30) as u64;
        ops.push(add(rock(v(x, y, hh + 0.15 * r), v(r * 1.2, r, r * 0.8), part, &noise, 11), 0.0));
    }
    f.apply_ops(&ops);
    // take the voxel steps off the scale edges and ledges
    f.map(|_, d| d.clamp(-1.5, 1.5));
    f.blur_cut(cfg.pick(0.6, 0.8), 2.5);
    if cfg.fdm {
        f.map(|_, d| d - 0.06);
    }
    f.floor(hh - 0.6);
    f.within(r_out);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let fig = f.to_solid()?.simplify(cfg.vox(0.012));
    // diamonds: seated on whatever is under them, bigger ones first
    let mut taken: Vec<(f64, f64, f64)> = Vec::new();
    let mut seat = |rng: &mut Rng, solids: &mut Vec<Manifold>, x: f64, y: f64, r: f64| {
        if x.hypot(y) + r > r_out || taken.iter().any(|&(a, b, c)| (x - a).hypot(y - b) < 0.72 * (r + c)) {
            return;
        }
        let z = hh + heap(x, y) - 0.1;
        if f.sample(v(x, y, z + 1.1 * r + 0.5)) < 0.1 {
            // under the coils
            return;
        }
        taken.push((x, y, r));
        let rough = rng.unit() < 0.5;
        let mm = rot(rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0), rng.uniform(0.0, 90.0));
        solids.push(gem(v(x, y, z + r * 0.23), r, mm, rough));
    };
    let mut solids = vec![textured_base(diam, Style::Rocky, seed, cfg)?, fig];
    for (r0, r1, n) in [(1.7, 2.1, 60), (1.2, 1.6, 260), (0.85, 1.1, 700)] {
        for _ in 0..n {
            let [cx, cy, a, b, _] = HEAPS[rng.integers(0, 3) as usize];
            let (w, q) = (rng.uniform(0.0, 2.0 * PI), 1.12 * rng.unit().sqrt());
            let r = rng.uniform(r0, r1);
            seat(&mut rng, &mut solids, cx + a * q * w.cos(), cy + b * q * w.sin(), r);
        }
    }
    for (x, y, r) in [(-11.4, -18.6, 1.0), (-10.2, -17.4, 0.9), (-10.0, -19.6, 1.1), (15.8, -13.2, 0.9)] {
        seat(&mut rng, &mut solids, x, y, r);
    }
    for p in lintel.into_iter().flatten() {
        // still in the rock round the cave mouth
        let r = rng.uniform(0.95, 1.35);
        let turn = rng.uniforms(-40.0, 40.0, 3);
        solids.push(gem(p + v(0.0, 0.25, 0.0), r, rot(turn[0], turn[1], turn[2]), true));
    }
    let m = Manifold::batch_union(&solids);
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
