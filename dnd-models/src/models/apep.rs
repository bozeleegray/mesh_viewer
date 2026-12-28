//! Apep (Apophis), Large, 50 mm base: the serpent of chaos of Egyptian myth, risen from the waters of the underworld to
//! swallow the sun. One coil has caught the barque of Ra by the stern; Set stands at the prow and drives his spear up
//! into its jaw, as he does every night.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::edt::edt;
use crate::kits::monster::num::Cells;
use crate::kits::monster::num::arange;
use crate::kits::monster::num::arclen;
use crate::kits::monster::num::gradient;
use crate::kits::monster::num::interp3;
use crate::kits::monster::num::units;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::smin;
use crate::sdf::sub;
use rayon::prelude::*;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 50.0;
/// mean water level above the base top
const WATER: f64 = 1.3;
const PATH: [(V3, V3); 26] = [
    (v(20.6, -1.5, 11.0), v(1.0, 0.3, 0.0)),
    (v(21.3, -4.3, 8.6), v(1.0, 0.0, 0.3)),
    (v(20.6, -8.2, 5.0), v(1.0, -0.2, 0.5)),
    (v(18.4, -12.6, 1.9), v(0.5, -0.4, 1.0)),
    (v(14.4, -15.9, 0.9), v(0.2, -0.5, 1.0)),
    (v(10.6, -15.2, 2.6), v(0.0, -1.0, 0.6)),
    (v(9.0, -11.8, 6.3), v(0.0, -0.7, 0.8)),
    (v(8.0, -7.0, 7.9), v(0.0, 0.0, 1.0)),
    (v(7.4, -2.2, 6.0), v(0.0, 0.7, 0.8)),
    (v(8.6, 1.9, 2.4), v(0.2, 0.8, 0.8)),
    (v(12.6, 5.6, 0.7), v(0.0, 0.0, 1.0)),
    (v(15.8, 8.8, 1.9), v(0.4, 0.0, 1.0)),
    (v(13.8, 13.2, 5.9), v(0.5, 0.3, 1.0)),
    (v(8.0, 16.6, 9.2), v(0.0, 0.3, 1.0)),
    (v(1.0, 17.8, 7.4), v(-0.3, 0.3, 1.0)),
    (v(-6.0, 17.6, 2.9), v(-0.5, 0.3, 1.0)),
    (v(-12.2, 14.4, 0.9), v(-0.2, 0.2, 1.0)),
    (v(-16.9, 9.4, 1.6), v(-0.4, 0.0, 1.0)),
    (v(-16.6, 3.9, 4.6), v(-0.8, -0.2, 0.7)),
    (v(-12.2, 1.6, 9.4), v(-0.7, 0.3, 0.6)),
    (v(-6.4, 3.2, 14.4), v(-0.4, 0.8, 0.4)),
    (v(-1.0, 6.4, 19.6), v(-0.1, 1.0, 0.1)),
    (v(2.4, 7.8, 25.6), v(0.3, 1.0, 0.0)),
    (v(2.6, 5.4, 31.2), v(0.3, 0.8, 0.6)),
    (v(0.2, 0.8, 34.0), v(0.1, 0.2, 1.0)),
    (v(-2.6, -3.2, 33.6), v(0.0, 0.0, 1.0)),
];
static BARQUE: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(0.0, -9.2, 0.0), r: rot(0.0, 0.0, 17.0) * rot(9.0, 7.0, 0.0), s: 1.0 });
fn unit(p: V3) -> V3 {
    p.unit()
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Seamless tapering tube through pts with radii rs.
fn limb(pts: &[V3], rs: &[f64], n: usize) -> impl Prim + 'static {
    let q = undead::spline(pts, n);
    Tube::new(
        &q,
        &linspace(0.0, 1.0, q.len())
            .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs))
            .collect::<Vec<_>>(),
        true,
    )
}

/// The serpent's spine, sampled every 0.12 mm, with its frame (tangent, back, side) at each sample.
struct Serpent {
    length: f64,
    s: Vec<f64>,
    p: Vec<V3>,
    t: Vec<V3>,
    u: Vec<V3>,
    side: Vec<V3>,
    tree: Cells,
}

impl Serpent {
    fn new(hh: f64) -> Serpent {
        let line = undead::spline(&PATH.iter().map(|&(p, _)| p + v(0.0, 0.0, hh)).collect::<Vec<_>>(), 16);
        let along: Vec<f64> = linspace(0.0, (PATH.len() - 1) as f64, line.len()).collect();
        let lengths = arclen(&line);
        let length = lengths[lengths.len() - 1];
        let s: Vec<f64> = arange(0.0, length, 0.12).collect();
        let p: Vec<V3> = s.iter().map(|&x| interp3(x, &lengths, &line)).collect();
        let t = units(&gradient(&p));
        let ups: Vec<V3> = PATH.iter().map(|&(_, u)| unit(u)).collect();
        let knots: Vec<f64> = (0..PATH.len()).map(|i| i as f64).collect();
        let u: Vec<V3> = s
            .iter()
            .zip(&t)
            .map(|(&x, &t)| {
                let u = interp3(interp(x, &lengths, &along), &knots, &ups);
                unit(u - t * u.dot(t))
            })
            .collect();
        let side = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        let tree = Cells::new(&p, 1.5);
        Serpent { length, s, p, t, u, side, tree }
    }

    fn r(&self, s: f64) -> f64 {
        let l = self.length;
        0.55 + 2.0 * ss(-6.0, 40.0, s) + 1.15 * ss(36.0, 74.0, s) - 1.1 * ss(l - 42.0, l - 12.0, s) + 0.45 * ss(l - 9.0, l, s)
    }

    /// Index of the sample nearest control point k (k may be fractional).
    fn at(&self, k: f64) -> usize {
        let (a, b) = (PATH[k as usize].0, PATH[(k as usize + 1).min(PATH.len() - 1)].0);
        self.tree.nearest::<1>(a + (b - a) * (k % 1.0) + v(0.0, 0.0, self.p[0][2] - PATH[0].0[2]))[0].0
    }
}

/// Trunk and scales in one step: every voxel near the spine is measured in the spine's own frame.
fn skin(cfg: &Cfg, f: &mut Field, sp: &Serpent) {
    let q = 8;
    let [nx, ny, nz] = f.n;
    let (lo, h) = (f.lo, f.h);
    let (bx, by, bz) = (nx.div_ceil(q), ny.div_ceil(q), nz.div_ceil(q));
    let reach = 5.4 + h * q as f64;
    let center = |a: usize, i: usize| lo[a] + h * ((i * q) as f64 + q as f64 / 2.0);
    let near: Vec<bool> = (0..bx * by * bz)
        .into_par_iter()
        .map(|i| {
            let c = v(center(0, i / (by * bz)), center(1, i / bz % by), center(2, i % bz));
            sp.tree.nearest_within::<1>(c, reach)[0].1 <= reach
        })
        .collect();
    // overlapping keeled scales on an offset lattice, free edge towards the tail
    let (ps, na) = (cfg.pick(1.55, 1.8), cfg.choose(15, 13) as f64);
    let (pl, head_r) = (cfg.pick(1.45, 1.7), sp.r(0.0));
    f.d.par_iter_mut().enumerate().for_each(|(at, out)| {
        let (i, j, k) = (at / (ny * nz), at / nz % ny, at % nz);
        if !near[(i / q * by + j / q) * bz + k / q] {
            return;
        }
        let x = lo + v(i as f64, j as f64, k as f64) * h;
        let n = sp.tree.nearest::<1>(x)[0].0;
        let vv = x - sp.p[n];
        let along = vv.dot(sp.t[n]);
        let s = sp.s[n] + along;
        let (a, b) = (vv.dot(sp.side[n]), vv.dot(sp.u[n]));
        let phi = a.atan2(b); // 0 = back, +-pi = belly
        let r = sp.r(s);
        let mut d = ((a / 1.04).powi(2) + (b / 0.98).powi(2)).sqrt() - r * (1.0 + 0.07 * (-(phi / 0.35).powi(2)).exp());
        if d.abs() < 0.9 {
            let (u, w) = (s / ps, phi / (2.0 * PI) * na);
            let (mut best, mut second) = (9.0_f64, 9.0_f64);
            let (mut lip, mut keel, mut cc) = (0.0_f64, 0.0_f64, 0.0_f64);
            let r0 = u.floor();
            for dr in [-1.0, 0.0, 1.0, 2.0] {
                let row: f64 = r0 + dr;
                let off = 0.5 * row.rem_euclid(2.0);
                let col = (w - off).round_ties_even();
                for dc in [-1.0, 0.0, 1.0] {
                    let (du, dv) = (u - row - 0.5, w - (col + dc + off));
                    let e = du.abs() * 0.96 + dv.abs();
                    if e < best {
                        second = best;
                        (lip, keel) = (-du, dv.abs());
                        cc = col + dc + off;
                        best = e;
                    } else {
                        second = second.min(e);
                    }
                }
            }

            let gap = ((second - best) / 0.38).clamp(0.0, 1.0);
            let g = (r / 2.6).clamp(0.35, 1.15);
            let mut rel = g * (0.20 * (0.5 - gap.powf(0.6)) - 0.17 * lip - 0.09 * (1.0 - keel / 0.16).clamp(0.0, 1.0) * gap);
            let crest = f64::from(cc.abs() < 0.3); // the row on the spine stands up as blunt saw teeth
            rel -= crest * g * 0.62 * gap.powf(0.8) * (0.62 + lip).clamp(0.0, 1.1);
            let ph = (s / pl).rem_euclid(1.0); // belly plates
            let mut scute = 0.3 * (ph - 0.5) + 0.05;
            if ph < 0.2 {
                scute += 0.3 * (0.2 - ph) / 0.2;
            }
            scute *= g;
            let wb = ss(2.12, 2.24, phi.abs());
            d += (rel * (1.0 - wb) + (scute + 0.12 * f64::from(wb < 0.98) * f64::from(wb > 0.0)) * wb) * ss(0.8, 4.0, s);
        }
        if n == 0 {
            d = (x - sp.p[0]).len() - head_r;
        }
        if n == sp.p.len() - 1 {
            d = d.max(along);
        }
        *out = f64::from(*out).min(d * 0.9) as f32;
    });
}

/// Frames of the two jaws; coordinates are (left, up, forward) from the hinge, in mm.
struct Head {
    c: V3,
    m: Local,
    up: Local,
    lo: Local,
}

impl Head {
    fn new(sp: &Serpent) -> Head {
        let c = sp.p[sp.p.len() - 1];
        let f = unit(v(-0.50, -0.74, -0.34));
        let lift = v(-0.10, 0.0, 1.0);
        let u = unit(lift - f * f.dot(lift));
        let m = M3([u.cross(f), u, f]);
        Head {
            c,
            m: Local { c, r: m, s: 1.0 },
            up: Local { c, r: m * rot(-16.0, 0.0, 0.0), s: 1.0 },
            lo: Local { c, r: m * rot(37.0, 0.0, 0.0), s: 1.0 },
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field, hd: &Head) {
    let (aa, bb, m) = (hd.up, hd.lo, hd.m);
    let mut o = Vec::<Op>::new();
    // skull: braincase, cheeks, muzzle
    o.push(add(m.ball(v(0.0, 0.1, -1.6), v(3.0, 2.7, 3.6)), 1.2));
    o.push(add(aa.ball(v(0.0, 1.0, 1.4), v(3.3, 2.0, 4.4)), 1.2));
    o.push(add(aa.ball(v(0.0, 0.95, 6.4), v(2.35, 1.45, 4.6)), 1.2));
    o.push(add(aa.ball(v(0.0, 0.9, 10.0), v(1.75, 1.25, 1.9)), 0.9));
    for sx in [-1.0, 1.0] {
        o.push(add(m.ell(v(sx * 2.75, -0.2, -0.9), v(1.55, 2.0, 3.0), rot(0.0, sx * -8.0, 0.0)), 0.9));
        // lower jaw
        o.push(add(
            limb(
                &[
                    bb.p(v(sx * 2.9, -0.4, -1.0)),
                    bb.p(v(sx * 2.7, -0.75, 3.2)),
                    bb.p(v(sx * 1.75, -0.7, 7.4)),
                    bb.p(v(sx * 0.5, -0.5, 9.9)),
                ],
                &[1.35, 1.15, 0.95, 0.9],
                6,
            ),
            0.5,
        ));
    }
    o.push(add(bb.ball(v(0.0, -1.1, 3.6), v(2.5, 0.75, 5.6)), 0.6));
    o.push(add(m.ball(v(0.0, -2.1, -2.0), v(2.5, 2.0, 3.4)), 1.3));
    f.apply_ops(&o);
    // mouth
    let mut o = Vec::<Op>::new();
    o.push(sub(aa.ball(v(0.0, -1.0, 6.0), v(1.55, 1.15, 5.2)), 0.35));
    o.push(sub(m.ball(v(0.0, -0.9, 1.6), v(1.9, 1.5, 3.2)), 0.4));
    o.push(sub(bb.ball(v(0.0, 0.35, 5.0), v(1.55, 0.95, 4.6)), 0.35));
    f.apply_ops(&o);
    plates(f, hd);
    let mut o = Vec::<Op>::new();
    for z in [3.2, 4.5, 5.8, 7.1, 8.4] {
        // ridged palate
        o.push(add(
            limb(
                &[aa.p(v(-1.25, -0.15, z - 0.4)), aa.p(v(0.0, 0.16, z + 0.3)), aa.p(v(1.25, -0.15, z - 0.4))],
                &vec![cfg.r_feature(0.24); 3],
                6,
            ),
            0.12,
        ));
    }
    for sx in [-1.0, 1.0] {
        // brow, eye
        o.push(add(
            limb(
                &[
                    aa.p(v(sx * 1.6, 2.0, 5.9)),
                    aa.p(v(sx * 2.5, 2.6, 4.0)),
                    aa.p(v(sx * 2.9, 2.7, 1.9)),
                    aa.p(v(sx * 2.7, 2.7, 0.0)),
                ],
                &[0.42, 0.72, 0.85, 0.7],
                6,
            ),
            0.3,
        ));
        let eye = aa.p(v(sx * 2.55, 1.45, 3.7));
        o.push(sub(Sphere(eye + aa.r * (v(sx * 0.45, 0.0, 0.1)), 0.95), 0.15));
        o.push(add(Sphere(eye, 0.92), 0.06));
        o.push(sub(Cone(eye + aa.r * (v(sx * 0.95, 0.5, 0.12)), eye + aa.r * (v(sx * 0.95, -0.5, 0.12)), 0.17, 0.17), 0.04));
        o.push(add(
            limb(
                &[aa.p(v(sx * 2.2, 0.75, 5.0)), aa.p(v(sx * 3.05, 0.42, 3.7)), aa.p(v(sx * 3.1, 0.8, 2.3))],
                &[0.25, 0.36, 0.3],
                6,
            ),
            0.15,
        ));
        // horns swept back from the brow, cheek and jaw
        for (a, b, c, r0) in [
            (v(2.4, 2.6, 0.6), v(3.4, 4.0, -2.4), v(3.7, 4.4, -6.2), 0.95),
            (v(3.4, 1.2, -1.0), v(4.8, 1.8, -3.2), v(5.4, 1.8, -5.6), 0.75),
            (v(3.6, -0.9, -1.6), v(4.7, -1.2, -3.4), v(5.1, -1.6, -5.2), 0.65),
        ] {
            o.push(add(
                limb(
                    &[m.p(v(sx * a[0], a[1], a[2])), m.p(v(sx * b[0], b[1], b[2])), m.p(v(sx * c[0], c[1], c[2]))],
                    &[cfg.pick(r0, r0 * 1.15), cfg.pick(r0 * 0.75, r0 * 0.9), cfg.pick(0.32, 0.46)],
                    6,
                ),
                0.25,
            ));
        }
        // nostril with a raised rim, canthal ridge
        o.push(add(aa.ball(v(sx * 0.95, 1.75, 10.3), v(0.55, 0.45, 0.7)), 0.25));
        o.push(sub(Sphere(aa.p(v(sx * 1.2, 1.85, 10.9)), 0.36), 0.08));
        o.push(add(
            limb(
                &[aa.p(v(sx * 1.7, 2.05, 5.4)), aa.p(v(sx * 1.35, 1.95, 7.7)), aa.p(v(sx * 0.95, 1.95, 9.8))],
                &[0.4, 0.36, 0.34],
                6,
            ),
            0.2,
        ));
        // skin stretched between the jaws at the corner of the mouth
        for (t, z) in [(-0.75, 2.6), (-0.1, 3.5), (0.55, 2.7)] {
            o.push(add(
                limb(
                    &[aa.p(v(sx * 2.35, -0.1, z * 0.95)), m.p(v(sx * 2.25, -1.4, 1.2 + 0.5 * t)), bb.p(v(sx * 2.3, 0.1, z))],
                    &[0.5, cfg.pick(0.42, 0.52), 0.5],
                    6,
                ),
                0.35,
            ));
        }
        // lips
        o.push(add(
            limb(
                &[
                    aa.p(v(sx * 2.75, -0.2, 1.8)),
                    aa.p(v(sx * 2.25, -0.15, 5.6)),
                    aa.p(v(sx * 1.6, -0.1, 9.2)),
                    aa.p(v(sx * 0.5, 0.0, 11.3)),
                ],
                &[0.5, 0.5, 0.48, 0.45],
                6,
            ),
            0.2,
        ));
        // fangs and teeth
        let root = v(sx * 1.25, -0.1, 9.1);
        o.push(add(aa.ball(root + v(0.0, -0.15, 0.0), v(0.7, 0.62, 0.8)), 0.15));
        o.push(add(
            limb(
                &[aa.p(root), aa.p(root + v(0.0, -1.7, 0.55)), aa.p(root + v(0.0, -3.3, 0.3)), aa.p(root + v(0.0, -4.5, -0.5))],
                &[cfg.pick(0.62, 0.8), cfg.pick(0.55, 0.7), cfg.pick(0.44, 0.56), cfg.pick(0.24, 0.44)],
                6,
            ),
            0.1,
        ));
        for (z, l) in cfg.choose(vec![(3.2, 1.0), (4.6, 1.2), (6.0, 1.35), (7.4, 1.25)], vec![(3.6, 1.2), (6.2, 1.5)]).into_iter()
        {
            // fewer, stouter on FDM
            let x = 2.25 - 0.155 * (z - 3.2);
            o.push(add(
                Cone(
                    aa.p(v(sx * x, -0.2, z)),
                    aa.p(v(sx * (x - 0.05), -0.4 - l, z - 0.35)),
                    cfg.pick(0.46, 0.74),
                    cfg.pick(0.2, 0.42),
                ),
                0.08,
            ));
        }
        for (z, l) in cfg
            .choose(vec![(3.6, 0.9), (5.0, 1.05), (6.4, 1.2), (7.8, 1.5), (9.2, 1.9)], vec![(4.2, 1.1), (6.7, 1.4), (9.1, 1.9)])
            .into_iter()
        {
            let x = 2.5 - 0.29 * (z - 3.2);
            o.push(add(
                Cone(bb.p(v(sx * x, 0.0, z)), bb.p(v(sx * x, 0.45 + l, z - 0.3)), cfg.pick(0.46, 0.74), cfg.pick(0.2, 0.42)),
                0.08,
            ));
        }
    }
    // forked tongue, lying along the lower jaw and curling up over the teeth
    let tr = cfg.pick(0.5, 0.62);
    let fk = bb.p(v(0.2, 2.5, 10.3));
    o.push(add(
        limb(&[bb.p(v(0.0, -0.6, 1.5)), bb.p(v(0.0, 0.1, 5.0)), bb.p(v(0.1, 1.2, 8.0)), fk], &[0.95, 0.8, 0.65, tr], 6),
        0.15,
    ));
    for sx in [-1.0, 1.0] {
        o.push(add(
            limb(&[fk, bb.p(v(0.2 + sx * 0.8, 3.2, 11.8)), bb.p(v(0.2 + sx * 1.7, 4.4, 12.9))], &[tr, tr * 0.9, tr * 0.75], 6),
            0.06,
        ));
    }
    f.apply_ops(&o);
}

/// Head shields: Voronoi plates with sunk seams, small on the cheeks and larger on the crown, kept out of the mouth.
fn plates(f: &mut Field, hd: &Head) {
    let [_, ny, nz] = f.n;
    let (lo, h) = (f.lo, f.h);
    let i0: [usize; 3] =
        std::array::from_fn(|a| (((hd.c[a] - 13.5 - lo[a]) / h).floor() as i64).clamp(0, f.n[a] as i64) as usize);
    let i1: [usize; 3] =
        std::array::from_fn(|a| (((hd.c[a] + 13.5 - lo[a]) / h).ceil() as i64 + 1).clamp(0, f.n[a] as i64) as usize);
    let mut skin: Vec<(usize, V3)> = Vec::new();
    for i in i0[0]..i1[0] {
        for j in i0[1]..i1[1] {
            for k in i0[2]..i1[2] {
                let at = (i * ny + j) * nz + k;
                if f.d[at].abs() < 0.7 {
                    skin.push((at, lo + v(i as f64, j as f64, k as f64) * h));
                }
            }
        }
    }
    let mut rng = Rng::new(5);
    let cand: Vec<V3> =
        (0..60000).map(|_| v(rng.uniform(-13.0, 13.0), rng.uniform(-13.0, 13.0), rng.uniform(-13.0, 13.0))).collect();
    let mut pts: Vec<V3> = Vec::new();
    for c in cand.into_iter().filter(|&c| f.sample(c + hd.c).abs() < 0.35) {
        // dart throwing
        let l = hd.m.r.inv(c);
        let sz = if l[1] > 1.2 && l[2] > 0.0 { 1.45 } else { 1.15 };
        if pts.iter().all(|&p| (c - p).dot(c - p) > sz * sz) {
            pts.push(c);
        }
    }
    let tree = Cells::new(&pts, 1.3);
    for (at, x) in skin {
        let p = x - hd.c;
        let q = hd.m.r.inv(p);
        let (qa, qb) = (hd.up.r.inv(p), hd.lo.r.inv(p));
        let inside = qa[1] < -0.1 && qb[1] > -0.1 && q[2] > -0.5; // mouth: between the two jaw planes
        let dd = tree.nearest::<2>(p);
        let gap = ((dd[1].1 - dd[0].1) / 0.5).clamp(0.0, 1.0);
        // and off the front of the neck
        let fade = ss(-6.0, -2.5, q[2]) * f64::from(!inside) * ss(-4.2, -3.2, qb[1]);
        f.d[at] += (0.24 * (0.5 - gap.powf(0.6)) * fade) as f32;
    }
}

fn sheer(x: f64) -> f64 {
    2.7 + 0.017 * x * x
}

fn hull(cfg: &Cfg, l: Local) -> impl Prim + 'static {
    let rim = cfg.pick(0.85, 1.05);
    let (c, r) = (l.c, l.r);
    let plank = cfg.pick(1.15, 1.5);
    let shell = move |p: V3| {
        let q = r.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let ax = x.abs().clamp(0.0, 13.6);
        let (top, keel) = (sheer(ax), -2.6 + 0.03 * ax.powi(2));
        let q = ((z - keel) / (top - keel)).clamp(0.0, 1.0);
        let hw = 4.0 * (1.0 - (ax / 13.7).powf(2.4)) * q.powf(0.45) + 0.25;
        let mut side = (y.abs() - hw) * 0.85;
        // planks: clinker strakes, each overlapping the one below, with butt joints
        let st = q * 5.0;
        let (k, fr) = (st.floor(), st.rem_euclid(1.0));
        side += 0.2 * ((if fr < 0.7 { fr / 0.7 } else { (1.0 - fr) / 0.3 }) - 0.5) * f64::from(x.abs() < 12.5);
        let jt = (((x + k * 2.3) / 5.2).rem_euclid(1.0) - 0.5).abs() * 5.2;
        side += 0.13 * (1.0 - jt / 0.16).clamp(0.0, 1.0);
        side -= 0.34 * (-((z - top + 0.35) / 0.36).powi(2)).exp(); // gunwale
        let d = smax(smax(smax(side, z - top, 0.35), x.abs() - 13.2, 0.3), (keel - z) * 0.85, 0.3);
        let deck = ((y.abs() - (hw - rim)) * 0.85).max(top - 1.1 - z).max(x.abs() - 11.4);
        let pl = ((x / plank).rem_euclid(1.0) - 0.5).abs();
        let deck = deck - 0.12 * (1.0 - (0.5 - pl) / 0.13).clamp(0.0, 1.0); // deck boards
        smax(d, -deck, 0.2)
    };
    let ext = r.extent(v(14.0, 4.8, 5.5));
    let mid = l.p(v(0.0, 0.0, 1.8));
    Func(shell, mid - ext, mid + ext)
}

fn barque(cfg: &Cfg, o: &mut Vec<Op>, l: Local) {
    o.push(add(hull(cfg, l), 0.0));
    for pts in [
        vec![v(-11.0, 0.0, 3.3), v(-13.6, 0.0, 5.2), v(-15.3, 0.0, 7.4), v(-15.9, 0.0, 9.6), v(-15.5, 0.0, 11.2)],
        vec![v(11.0, 0.0, 3.3), v(13.2, 0.0, 5.4), v(14.6, 0.0, 8.6), v(14.2, 0.0, 11.6), v(12.6, 0.0, 13.0)],
    ] {
        // stem and stern: papyrus stalks bound with cord, ending in an open flower
        let pp = pts.iter().copied().map(|p| l.p(p)).collect::<Vec<_>>();
        o.push(add(limb(&pp, &[1.5, 1.15, 0.9, 0.8, 0.8], 6), 0.5));
        let q = undead::spline(&pp, 8);
        for i in [9_usize, 11, 20, 22] {
            o.push(add(
                Ring(
                    q[i],
                    unit(q[i + 1] - q[i - 1]).unit(),
                    interp(i as f64, &[0.0, 8.0, 16.0, 32.0], &[1.5, 1.15, 0.9, 0.8]),
                    0.24,
                ),
                0.05,
            ));
        }
        let d = unit(q[q.len() - 1] - q[q.len() - 3]);
        let w = Local { c: q[q.len() - 1] - d * 0.3, r: M3([l.r.0[1], d.cross(l.r.0[1]), d]), s: 1.0 };
        o.push(add(Func(flower(w), w.p(v(0.0, 0.0, 1.8)) - V3::splat(3.3), w.p(v(0.0, 0.0, 1.8)) + V3::splat(3.3)), 0.08));
    }
    // shrine: battered walls, torus moulding, cavetto cornice
    let z0 = sheer(0.0) - 1.3;
    let s = Local { c: l.p(v(0.6, 0.0, z0)), r: l.r, s: 1.0 };
    o.push(add(s.cuboid(v(0.0, 0.0, 0.3), v(3.3, 2.7, 0.5), 0.1, M3::ID), 0.05));
    let (c, r) = (s.c, s.r);
    let walls = move |p: V3| {
        let q = r.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let g = -0.05 * z + 1.0 * ss(5.6, 6.9, z).powf(1.6);
        let d = (x.abs() - 2.75 - g).max(y.abs() - 2.15 - g);
        let flute = 0.09 * (2.0 * PI * (x + y) / 1.0).cos() * f64::from(z > 5.65) * f64::from(z < 6.85);
        smax(d * 0.85 + flute, z - 7.3, 0.2).max(0.2 - z)
    };
    let ext = r.extent(v(4.0, 3.4, 4.0));
    let mid = s.p(v(0.0, 0.0, 3.7));
    o.push(add(Func(walls, mid - ext, mid + ext), 0.03));
    for sy in [-1.0, 1.0] {
        o.push(add(s.cone(v(-2.55, sy * 1.95, 5.5), v(2.55, sy * 1.95, 5.5), 0.3, 0.3), 0.04));
        for sx in [-1.0, 1.0] {
            o.push(add(s.cone(v(sx * 2.6, sy * 2.0, 0.4), v(sx * 2.45, sy * 1.85, 5.5), 0.36, 0.36), 0.04));
        }
    }
    for sx in [-1.0, 1.0] {
        o.push(add(s.cone(v(sx * 2.55, -1.95, 5.5), v(sx * 2.55, 1.95, 5.5), 0.3, 0.3), 0.04));
    }
    // doorway with Ra standing in it: falcon head under the disc, sceptre
    o.push(sub(s.cuboid(v(0.0, -2.4, 2.8), v(1.65, 1.35, 2.35), 0.2, M3::ID), 0.05));
    let y: f64 = -1.75;
    o.push(add(limb(&[s.p(v(0.0, y, 0.5)), s.p(v(0.0, y, 1.5)), s.p(v(0.0, y, 2.5))], &[0.72, 0.66, 0.5], 6), 0.05));
    o.push(add(s.ball(v(0.0, y, 2.95), v(0.9, 0.5, 0.55)), 0.15));
    for sx in [-1.0, 1.0] {
        o.push(add(
            limb(
                &[s.p(v(sx * 0.85, y, 3.1)), s.p(v(sx * 0.98, y - 0.15, 2.3)), s.p(v(sx * 0.7, y - 0.65, 1.95))],
                &vec![0.32; 3],
                6,
            ),
            0.05,
        ));
    }
    o.push(add(s.ball(v(0.0, y - 0.05, 3.8), v(0.46, 0.5, 0.45)), 0.08));
    o.push(add(s.cone(v(0.0, y - 0.4, 3.8), v(0.0, y - 0.85, 3.6), 0.28, 0.3), 0.06));
    o.push(add(s.cone(v(0.72, y - 0.75, 0.6), v(0.72, y - 0.75, 3.6), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
    o.push(add(s.ball(v(0.0, y + 0.1, 4.65), v(0.75, 0.42, 0.62)), 0.06));
    for sx in [-1.0, 1.0] {
        // back wall and ends: panelled
        o.push(sub(s.cuboid(v(sx * 2.85, 0.0, 2.9), v(0.3, 1.2, 1.9), 0.1, M3::ID), 0.05));
        o.push(sub(s.cuboid(v(sx * 1.15, 2.4, 2.9), v(0.7, 0.42, 1.9), 0.1, M3::ID), 0.05));
    }
    // the sun disc on the roof, between two rearing cobras
    let dc = s.p(v(0.0, 0.0, 10.0));
    let rd = s.r * rot(90.0, 0.0, 0.0);
    let roof = Local { c: dc, r: rd, s: 1.0 };
    o.push(add(Func(disc(roof, 2.75, 0.72), dc - V3::splat(3.2), dc + V3::splat(3.2)), 0.0));
    o.push(add(s.cuboid(v(0.0, 0.0, 7.4), v(1.7, 0.95, 0.45), 0.12, M3::ID), 0.1));
    for sx in [-1.0, 1.0] {
        o.push(add(
            limb(
                &[
                    s.p(v(sx * 1.6, 0.0, 7.3)),
                    s.p(v(sx * 3.0, -0.1, 7.7)),
                    s.p(v(sx * 3.15, 0.0, 9.0)),
                    s.p(v(sx * 3.0, -0.2, 10.4)),
                    s.p(v(sx * 3.05, -0.9, 10.9)),
                ],
                &[0.5, 0.55, 0.62, 0.5, 0.42],
                6,
            ),
            0.12,
        ));
        o.push(add(s.ball(v(sx * 3.1, 0.0, 9.7), v(0.85, 0.42, 1.0)), 0.15));
    }
    // steering oar over the stern quarter
    o.push(add(limb(&[l.p(v(10.6, -3.4, 6.8)), l.p(v(13.2, -4.6, 0.2))], &vec![cfg.r_haft(0.48); 2], 6), 0.08));
    o.push(add(Cone(l.p(v(10.9, -1.6, 3.9)), l.p(v(11.5, -3.9, 4.6)), 0.5, 0.5), 0.15));
}

/// Open papyrus flower: a fluted bell with a scalloped, hollow rim.
fn flower(l: Local) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let (c, r) = (l.c, l.r);
    move |p: V3| {
        let q = r.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let (rr, pt) = ((x * x + y * y).sqrt(), (4.0 * y.atan2(x)).cos().abs());
        let out = 0.8 + 1.5 * (z.clamp(0.0, 4.0) / 3.4).powf(1.7) + 0.26 * (pt - 0.6);
        let d = ((rr - out) * 0.75).max(z - 3.0 - 0.35 * pt).max(-z);
        smax(d, (z - 2.35 - 0.2 * rr) * 0.9, 0.2)
    }
}

fn disc(l: Local, r: f64, t: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let (c, turn) = (l.c, l.r);
    move |p: V3| {
        let q = turn.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let rr = (x * x + y * y).sqrt();
        let tt = t + 0.12 * (-((rr - r + 0.35) / 0.25).powi(2)).exp() + 0.3 * (1.0 - (rr / (r * 0.8)).powi(2)).clamp(0.0, 1.0);
        smax(rr - r, z.abs() - tt, 0.25)
    }
}

/// Pleated kilt: a flat-bottomed frustum round the hips.
fn kilt(l: Local) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let (c, turn) = (l.c, l.r);
    move |p: V3| {
        let q = turn.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let r = 1.18 - 0.32 * z + 0.07 * (12.0 * y.atan2(x)).cos();
        smax(((x * x + (y * 1.1).powi(2)).sqrt() - r) * 0.85, (z + 0.4).abs() - 1.1, 0.12)
    }
}

/// Set at the prow, both hands on the spear whose point is in the serpent's jaw.
fn set(cfg: &Cfg, o: &mut Vec<Op>, l: Local, target: V3) -> V3 {
    let foot = |x: f64, y: f64| l.p(v(x, y, sheer(x) - 1.15));
    let (fa, fb) = (foot(-5.6, 0.7), foot(-8.6, -0.5));
    let z = v(0.0, 0.0, 1.0);
    let hip = (fa + fb) / 2.0 + z * 4.7;
    let fd = unit((target - hip).zip(v(1.0, 1.0, 0.0), |a, b| a * b));
    let sd = z.cross(fd); // his left
    let chest = hip + z * 2.8 + fd * 0.35;
    let neck = chest + z * 1.35 + fd * 0.15;
    for (ft, sg) in [(fa, 1.0), (fb, -1.0)] {
        let kn = (ft + hip) / 2.0 + fd * 0.65 + z * 0.2 + sd * sg * 0.1;
        o.push(add(limb(&[hip + (ft - hip) * 0.1, kn, ft + z * 0.4], &[0.8, 0.62, 0.5], 6), 0.1));
        o.push(add(Cone(ft + z * 0.22 - fd * 0.2, ft + z * 0.12 + fd * 1.0, 0.5, 0.42), 0.1));
    }
    let k = Local { c: hip, r: M3([sd, fd, z]), s: 1.0 };
    o.push(add(Func(kilt(k), hip - V3::splat(2.2), hip + V3::splat(2.2)), 0.0));
    o.push(add(Ring(hip + z * 0.62, z.unit(), 0.86, 0.26), 0.05));
    o.push(add(k.cuboid(v(0.0, 1.12, -0.45), v(0.34, 0.26, 1.0), 0.12, rot(14.0, 0.0, 0.0)), 0.05)); // apron
    o.push(add(limb(&[hip + z * 0.4, (hip + chest) / 2.0, chest], &[0.76, 0.78, 0.95], 6), 0.15));
    o.push(add(limb(&[chest - sd * 0.95 + z * 0.45, chest + sd * 0.95 + z * 0.45], &[0.72, 0.72], 2), 0.3));
    // spear
    let grip = chest + fd * 1.55 + z * 0.5;
    let ax = unit(target - grip);
    let rh = cfg.r_haft(0.45);
    o.push(add(Cone(grip - ax * 5.2, target, rh, rh), 0.03));
    for (sg, at) in [(1.0, 2.3), (-1.0, -1.6)] {
        let (hand, sh) = (grip + ax * at, chest + sd * sg * 1.35 + z * 0.55);
        let el = (hand + sh) / 2.0 + sd * sg * 0.75 - z * 0.55;
        o.push(add(limb(&[sh, el, hand], &[0.62, 0.5, 0.46], 6), 0.12));
        o.push(add(Sphere(hand, 0.72), 0.08));
    }
    // head: long down-curved snout, tall square-topped ears, wig
    let hc = neck + z * 1.05 - fd * 0.15;
    let look = unit(fd + z * 0.12 - sd * 1.7); // head turned, so the profile shows from the front
    let top = unit(z - look * z.dot(look));
    let hs = top.cross(look);
    o.push(add(limb(&[neck - z * 0.5, hc], &[0.6, 0.66], 6), 0.1));
    o.push(add(Ellipsoid(hc, v(0.82, 1.0, 0.88), M3([hs, look, top])), 0.1));
    o.push(add(
        limb(&[hc + look * 0.5, hc + look * 1.6 + top * 0.1, hc + look * 2.6 - top * 0.35], &[0.66, 0.5, cfg.pick(0.4, 0.5)], 6),
        0.1,
    ));
    for a in [-0.62, 0.0, 0.62] {
        // wig, in three locks
        o.push(add(
            limb(
                &[
                    hc - look * 0.35 + top * 0.2 + hs * a * 0.6,
                    hc - look * 0.95 - top * 0.6 + hs * a,
                    neck - look * 0.95 - z * 0.75 + hs * a * 1.3,
                ],
                &[0.55, 0.5, 0.42],
                6,
            ),
            0.05,
        ));
    }
    for sg in [-1.0, 1.0] {
        // ears: widening to a square-cut top
        let ea = unit(top + hs * sg * 0.3 - look * 0.28);
        let ew = unit(look - ea * look.dot(ea));
        let e = M3([ew.cross(ea), ew, ea]);
        let b = hc + top * 0.5 + hs * sg * 0.42 - look * 0.15;
        o.push(add(Cone(b, b + ea * 1.4, cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.08));
        o.push(add(Cuboid(b + ea * 1.6, v(cfg.pick(0.36, 0.5), 0.55, 1.0), 0.12, e), 0.1));
    }
    ax
}

/// The point, driven up into the lower jaw.
fn spearhead(cfg: &Cfg, o: &mut Vec<Op>, p: V3, ax: V3) {
    o.push(add(Cone(p, p + ax * 1.0, 0.62, 0.8), 0.05));
    o.push(add(Cone(p + ax * 1.0, p + ax * 2.9, 0.8, cfg.pick(0.25, 0.42)), 0.02));
}

/// Broad temple knife sunk in the serpent's back at sample i: curved blade, bound grip, pommel.
fn knife(cfg: &Cfg, o: &mut Vec<Op>, sp: &Serpent, i: usize, lean: (f64, f64), s: f64) {
    let (t, u, side) = (sp.t[i], sp.u[i], sp.side[i]);
    let up = unit(u + t * lean.0 + side * lean.1);
    let wd = unit(t - up * t.dot(up));
    let f = M3([wd.cross(up), wd, up]);
    let k = Local { c: sp.p[i] + unit(u + side * lean.1 * 0.6) * sp.r(sp.s[i]) * 0.97, r: f, s };
    for (z, y, w) in [(-0.8, 0.25, 1.05), (0.1, 0.1, 1.15), (1.0, 0.0, 1.15), (1.8, 0.0, 1.0)] {
        o.push(add(k.ball(v(0.0, y, z), v(cfg.pick(0.42, 0.6), w, 0.95)), 0.12));
    }
    o.push(add(k.cuboid(v(0.0, 0.0, 2.7), v(0.55, 1.35, 0.36), 0.15, M3::ID), 0.06));
    o.push(add(k.cone(v(0.0, 0.0, 2.8), v(0.0, 0.0, 5.4), 0.52, 0.58), 0.05));
    for z in [3.4, 4.0, 4.6] {
        o.push(add(k.cone(v(0.0, 0.0, z - 0.08), v(0.0, 0.0, z + 0.08), 0.7, 0.7), 0.04));
    }
    o.push(add(k.ball(v(0.0, 0.0, 5.8), v(0.72, 0.95, 0.55)), 0.06));
    for a in (0..360).step_by(60) {
        // torn scales round the wound
        let e = f.0[0] * (a as f64).to_radians().cos() * 1.0 + f.0[1] * (a as f64).to_radians().sin() * 1.6;
        o.push(add(Ellipsoid(k.c + e * s - up * 0.1, v(0.5, 0.5, 0.45), f), 0.15));
    }
}

fn lotus(cfg: &Cfg, o: &mut Vec<Op>, x: f64, y: f64, z: f64, s: f64) {
    let c = v(x, y, z);
    for (n, r, h, t) in [(8, 1.75, 1.0, 0.0), (6, 1.05, 1.9, 0.4), (3, 0.4, 2.2, 0.2)] {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + t) / n as f64;
            let e = v(a.cos(), a.sin(), 0.0);
            let vv = unit(e * (r + 0.25) + v(0.0, 0.0, h));
            let b = v(0.0, 0.0, 1.0).cross(e);
            o.push(add(
                Ellipsoid(
                    c + vv * 0.95 * s + v(0.0, 0.0, 0.15),
                    v(0.62, cfg.pick(0.34, 0.5), 1.35) * s,
                    M3([b, vv.cross(b), vv]),
                ),
                0.05,
            ));
        }
    }
}

/// Lotus leaf floating on the water: raised rim, radial veins, a notch.
fn pad(x: f64, y: f64, z: f64, r: f64, yaw: f64) -> impl Prim + 'static {
    let leaf = move |p: V3| {
        let (px, py, pz) = (p[0] - x, p[1] - y, p[2] - z);
        let rr = (px * px + py * py).sqrt();
        let a = py.atan2(px) - yaw;
        let a = (a + PI).rem_euclid(2.0 * PI) - PI;
        let h = 0.3 + 0.3 * ss(r - 0.8, r, rr) + 0.09 * (a * 11.0).cos();
        let d = smax(rr - r, (pz - h).max(-0.9 - pz), 0.2) * 0.85;
        d.max((0.32 - a.abs()) * rr.min(2.0) * f64::from(a.abs() < 1.5) - 9.0 * f64::from(a.abs() >= 1.5))
    };
    Func(leaf, v(x - r, y - r, z - 1.0), v(x + r, y + r, z + 1.0))
}

/// Height field: swell and chop, with rings and a lip of foam round everything standing in the water.
fn water(f: &mut Field, hh: f64, r_top: f64, seed: u64) {
    let k = ((hh + WATER - f.lo[2]) / f.h).round_ties_even() as usize;
    // horizontal distance to what breaks the surface, from the slice of the field at water level
    let (a, b, c) = (Noise2::new(6.0, seed), Noise2::new(1.7, seed + 1), Noise2::new(0.6, seed + 2));
    let [n0, n1, nz] = f.n;
    let wet: Vec<bool> = (0..n0 * n1).map(|i| f.d[i * nz + k] > 0.0).collect();
    let dist = edt(&wet, [1, n0, n1]);
    let (lo, e) = (f.lo, f.h);
    f.d.par_chunks_mut(nz).enumerate().for_each(|(i, col)| {
        let (x, y) = (lo[0] + e * (i / n1) as f64, lo[1] + e * (i % n1) as f64);
        let di = dist[i] * e;
        let q = 2.0 * PI * (di / 2.3 + 0.35 * a.at(x, y));
        let h = WATER + 0.28 * a.at(x, y) + 0.16 * b.at(x, y) + (0.42 * (-di / 7.0).exp() + 0.06) * (q + 0.35 * q.sin()).cos();
        let foam = (-(di / 0.75).powi(2)).exp();
        let h = h + foam * (0.45 + 0.35 * b.at(x, y) + 0.22 * c.at(x, y));
        let rr = (x * x + y * y).sqrt();
        let h = h * ((r_top - 0.2 - rr) / 1.5).clamp(0.0, 1.0).powf(0.5);
        for (k, d) in col.iter_mut().enumerate() {
            let z = lo[2] + e * k as f64;
            let w = ((z - hh - h) * 0.72).max(rr - (r_top - 0.2)) as f32;
            *d = smin(f64::from(*d), f64::from(w), 0.12) as f32;
        }
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4711;
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 41.0), cfg.vox(0.155));
    let sp = Serpent::new(h);
    let hd = Head::new(&sp);
    skin(cfg, &mut f, &sp);
    head(cfg, &mut f, &hd);
    let boat = Local { c: BARQUE.c + v(0.0, 0.0, h + 1.3), r: BARQUE.r, s: 1.0 };
    let mut o = Vec::<Op>::new();
    barque(cfg, &mut o, boat);
    let jaw = hd.lo.p(v(0.0, -1.6, 7.2));
    let ax = set(cfg, &mut o, boat, jaw);
    spearhead(cfg, &mut o, hd.lo.p(v(0.0, -0.6, 7.2)), ax);
    for (k, lean, s) in [(13.1, (-0.35, 0.25), 1.0), (15.2, (0.4, -0.45), 0.9), (21.5, (-0.45, 0.35), 0.95)] {
        knife(cfg, &mut o, &sp, sp.at(k), lean, s);
    }
    f.apply_ops(&o);
    water(&mut f, h, r_top, seed);
    let mut o = Vec::<Op>::new();
    for (x, y, r, yw) in [(-3.6, -19.6, 2.5, 0.6), (1.6, -20.6, 1.8, 2.4), (-8.0, -19.8, 1.6, 4.0), (-19.8, -4.6, 2.2, 1.2)] {
        o.push(add(pad(x, y, h + WATER + 0.25, r, yw), 0.06));
    }
    lotus(cfg, &mut o, -5.9, -18.2, h + WATER + 0.15, 1.0);
    lotus(cfg, &mut o, -20.2, -1.6, h + WATER + 0.15, 0.85);
    f.apply_ops(&o);
    f.map(|_, d| d - cfg.pick(0.03, 0.1));
    f.map(|p, d| d.max(h - 0.5 - p[2]));
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.1)));
    f.fill_voids(); // no sealed air pockets
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let top = out.bounding_box().ok_or("an empty figure")?.max()[2] - h;
    figure(out, &[("fig_top", top)])
}
