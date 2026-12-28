//! Water Weird, Large, 50 mm base: a thief has waded into a temple fountain for the offerings. The water has risen behind
//! them: one coil closes round their chest and hauls them back from the rim, the head comes down from above. They cling
//! to the stone with one hand; the other will not let go of the purse.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::flame::Flame;
use crate::kits::sculpt::{bump, disc, finish, ground, lerp, step, two_bone, vine, Local};
use crate::kits::sweep::Sweep;
use crate::kits::{figure as hands, person};
use crate::noise::Noise3;
use crate::sdf::{add, smax, smin, sub, Cone, Ellipsoid, Func, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 1058;
/// Top of the base.
const H: f64 = 3.6;
/// Middle of the fountain, and the still level of its water over the base top.
const POOL: V3 = v(0.0, 3.5, 0.0);
const LEVEL: f64 = 6.2;
/// Where the column breaks the surface, and where the tail does.
const RISE: V3 = v(3.4, 10.6, 0.0);
const TAIL: V3 = v(-9.6, 4.6, 0.0);
const DIVE: V3 = v(8.6, 3.4, 0.0);

/// A point given over the base top.
const fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + H)
}

/// The thief's trunk, bent forward over the rim: feet down, facing -y.
fn trunk() -> Local {
    Local::new(a(-1.6, -4.6, 10.3), rot(13.0, 0.0, -8.0), 0.95)
}

/// A stream of water swept along a line: `n` sheets wound round it, each lapping over the next, with fine streaks.
struct Stream {
    body: Sweep,
    n: f64,
    /// Length in which the sheets run once round.
    turn: f64,
    amp: f64,
    streak: f64,
    nz: Noise3,
}

impl Prim for Stream {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.body.bbox();
        (lo - V3::splat(0.8), hi + V3::splat(0.8))
    }
    fn at(&self, p: V3) -> f64 {
        let d = Prim::at(&self.body, p);
        if d > 1.6 {
            return d - 0.7;
        }
        let (s, x, y) = self.body.round_coords(p);
        let (_, _, r) = self.body.at(s);
        let t = self.n * (x.atan2(y) / TAU + s / self.turn) + 0.3 * self.nz.at(p);
        let u = t.rem_euclid(1.0);
        let lap = step(0.0, 0.8, u).powf(0.8) * (1.0 - step(0.8, 1.0, u));
        let fine = self.streak * (3.0 * TAU * t).cos() * step(0.1, 0.4, u) * step(0.95, 0.75, u);
        (d - self.amp * r[0] * (lap - 0.5) - fine) * 0.8
    }
}

/// The column, from under the water to the nape.
fn column() -> Sweep {
    let pts = [
        (a(3.0, 10.4, 3.0), v(0.3, 1.0, 0.1)),
        (a(5.6, 11.4, 10.5), v(0.4, 1.0, 0.0)),
        (a(7.2, 12.0, 17.5), v(0.4, 1.0, 0.2)),
        (a(4.6, 12.0, 24.5), v(0.3, 1.0, 0.4)),
        (a(-0.4, 10.6, 30.4), v(0.0, 0.8, 0.8)),
        (a(-3.4, 7.0, 35.0), v(-0.1, 0.5, 1.0)),
        (a(-3.2, 2.6, 37.0), v(0.0, 0.1, 1.0)),
        (a(-1.9, -1.0, 36.2), v(0.0, -0.2, 1.0)),
    ];
    let sec = [[0.0, 5.0, 5.0], [0.15, 4.3, 4.3], [0.35, 3.7, 3.7], [0.55, 3.3, 3.3], [0.75, 2.9, 2.9], [0.9, 2.5, 2.6], [1.0, 2.4, 2.5]];
    Sweep::new(&pts, &sec, [0.5, 1.5])
}

/// The coil: up out of the pool, round the thief's chest, over and down again.
fn coil() -> Sweep {
    let t = trunk();
    let mut pts = vec![(a(TAIL[0] + 0.4, TAIL[1] + 1.4, 2.5), v(-1.0, 0.3, 0.0)), (a(TAIL[0] + 0.3, TAIL[1] - 1.6, 8.0), v(-1.0, 0.0, 0.5))];
    for f in linspace(-88.0, 128.0, 8) {
        let (s, c) = f64::to_radians(f).sin_cos();
        let out = t.dir(s, -c, 0.0);
        pts.push((t.p(4.7 * s, 0.1 - 3.9 * c, lerp(-1.3, 1.6, (f + 88.0) / 216.0)), out));
    }
    pts.push((a(4.9, 1.5, 13.5), v(0.3, 0.3, 1.0)));
    pts.push((a(7.6, 3.2, 12.0), v(0.8, 0.0, 0.7)));
    pts.push((a(DIVE[0] + 0.3, DIVE[1], 7.0), v(1.0, 0.0, 0.2)));
    pts.push((a(DIVE[0] - 0.4, DIVE[1] + 0.4, 2.5), v(1.0, 0.0, 0.0)));
    let sec = [[0.0, 1.7, 1.7], [0.2, 1.65, 1.65], [0.5, 1.75, 1.75], [0.75, 2.0, 2.0], [1.0, 2.5, 2.5]];
    Sweep::new(&pts, &sec, [0.5, 0.5])
}

/// A breaking wave: a crest that stands on a surface at q, flat across, leans toward `along` and curls over into a
/// hooked point, with a smaller one breaking on either side of it.
fn breaker(cfg: &Cfg, q: V3, out: V3, along: V3, s: f64, o: &mut Vec<Op>) {
    let out = out.unit();
    let al = along.perp(out).unit();
    let side = out.cross(al);
    for (x, y, k) in [(0.0, 0.0, 1.0), (-1.15, -1.3, 0.62), (1.15, -0.5, 0.56)] {
        let p = |y1: f64, z: f64| q + side * ((x + 0.12 * x * z) * s) + al * ((y + y1 * k) * s) + out * (z * k * s - 0.12 * x.abs() * s);
        let pts = [p(-1.4, -0.9), p(-1.1, 0.7), p(-0.3, 2.2), p(1.0, 3.2), p(2.3, 3.2), p(2.9, 2.4), p(2.6, 1.8)];
        o.push(add(Flame { tip: cfg.pick(0.27, 0.5), ..Flame::new(cfg, &pts, al, 1.7 * k * s, 0.75 * k * s) }, 0.4));
    }
}

/// Water thrown up in a ring where something breaks the surface.
fn splash(cfg: &Cfg, c: V3, r: f64, n: usize, high: f64, o: &mut Vec<Op>) {
    let c = v(c[0], c[1], H + LEVEL);
    let k = n as f64;
    let wall = move |p: V3| {
        let q = p - c;
        let (d, f) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let top = high * (0.42 + 0.2 * (k * f).cos());
        let flare = r + 0.16 * q[2].max(0.0).powi(2);
        smax((d - flare).abs() - lerp(0.75, 0.42, (q[2] / top).clamp(0.0, 1.0)), q[2] - top, 0.3) * 0.75
    };
    let e = v(r + 2.5, r + 2.5, 0.0);
    o.push(add(Func(wall, c - e - UP * 1.2, c + e + UP * high), 0.35));
    let b = cfg.pick(0.32, 0.5);
    for i in 0..n {
        let f = TAU * i as f64 / k;
        let d = v(f.cos(), f.sin(), 0.0);
        let l = high * (0.85 + 0.2 * (2.7 * i as f64).sin());
        let p = [c + d * r, c + d * (r + 0.25) + UP * (0.45 * l), c + d * (r + 0.85) + UP * (0.8 * l), c + d * (r + 1.6) + UP * (0.98 * l)];
        o.push(add(vine(&p, &[0.7, 0.55, b * 1.1, b]), 0.35));
        o.push(add(Sphere(p[3], b * 1.35), 0.12));
    }
}

fn head() -> Local {
    Local::new(a(-1.5, -2.2, 36.0), rot(27.0, 0.0, -10.0), 1.08)
}

/// The weird's head: wide jaws, hollow sockets with a bead of light in each, crests swept back like surf.
fn head_ops(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = head();
    let j = Local::new(k.p(0.0, 0.4, -0.9), k.r * rot(38.0, 0.0, 0.0), k.s);
    let jaw = |l: &Local, rows: &[[f64; 4]]| {
        let len = rows[0][0] - rows[rows.len() - 1][0];
        let pts: Vec<_> = rows.iter().map(|r| (l.p(0.0, r[0], r[1]), l.dir(0.0, 0.0, 1.0))).collect();
        let sec: Vec<_> = rows.iter().map(|r| [(rows[0][0] - r[0]) / len, r[2] * l.s, r[3] * l.s]).collect();
        Sweep::new(&pts, &sec, [0.6, 0.7])
    };
    let up = [[2.6, 0.4, 2.6, 2.4], [0.4, 0.5, 2.9, 2.2], [-1.6, 0.4, 2.6, 1.75], [-3.6, 0.0, 2.0, 1.2], [-5.6, -0.2, 1.75, 1.0], [-7.4, -0.5, 1.3, 0.85]];
    let low = [[1.0, -0.4, 2.3, 1.2], [-1.0, -0.5, 2.3, 1.0], [-3.4, -0.5, 1.8, 0.75], [-5.4, -0.3, 1.4, 0.65], [-6.8, 0.1, 1.0, 0.6]];
    o.push(add(jaw(&k, &up), 0.6));
    o.push(add(jaw(&j, &low), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([s * 1.9, 1.0, -0.9], [1.0, 1.6, 1.6]), 0.6)); // corner of the jaws
        // cheek current, from the snout back under the eye
        o.push(add(k.vine(&[[s * 1.2, -6.6, 0.1], [s * 2.05, -4.2, 0.1], [s * 2.75, -1.6, -0.1], [s * 3.0, 0.8, 0.0]], &[0.35, 0.5, 0.6, 0.5]), 0.35));
    }
    o.push(sub(k.ell_r([0.0, -3.6, -1.35], [1.45, 4.0, 0.55], rot(-3.0, 0.0, 0.0)), 0.25)); // roof of the mouth
    o.push(sub(j.ell([0.0, -3.4, 0.75], [1.2, 3.6, 0.6]), 0.25));
    for s in [-1.0, 1.0] {
        o.push(sub(k.ell_r([s * 2.15, -1.9, 1.15], [1.0, 1.25, 0.8], rot(-12.0, 0.0, -s * 20.0)), 0.2));
        o.push(add(k.sphere([s * 1.8, -1.85, 1.05], 0.62), 0.05));
        o.push(sub(k.ell_r([s * 0.75, -7.3, 0.35], [0.36, 0.7, 0.3], rot(20.0, 0.0, s * 30.0)), 0.12)); // nostril
        // brow, flaring back into a horn of spray
        let b = [k.p(s * 0.9, -4.3, 1.1), k.p(s * 1.8, -2.6, 2.1), k.p(s * 2.6, -0.4, 2.7), k.p(s * 3.1, 2.4, 3.6), k.p(s * 3.0, 5.0, 5.6), k.p(s * 2.6, 6.2, 7.6)];
        o.push(add(Flame::new(cfg, &b, k.dir(s * 1.0, 0.0, -0.5), 0.85, 0.75), 0.3));
    }
    // tongue: a jet that curls up at the end
    o.push(add(j.vine(&[[0.0, -0.6, 0.0], [0.0, -3.2, 0.75], [0.1, -5.4, 1.35], [0.2, -7.0, 1.2], [0.3, -8.2, 1.9]], &[0.9, 0.7, 0.55, 0.45, cfg.pick(0.32, 0.5)]), 0.2));
    // teeth: icicles, the fangs in front the longest
    let tip = cfg.pick(0.2, 0.5);
    let ys: &[(f64, f64)] = cfg.choose(&[(-6.9, 2.2), (-5.7, 1.3), (-4.6, 1.5), (-3.5, 1.1), (-2.4, 1.0)], &[(-6.7, 1.9), (-4.9, 1.3), (-3.1, 1.1)]);
    for &(y, l) in ys {
        let w = lerp(1.05, 2.05, (y + 6.9) / 4.5);
        for s in [-1.0, 1.0] {
            let r = cfg.pick(0.4, 0.62);
            o.push(add(k.cone([s * w, y, -0.75], [s * (w + 0.05), y + 0.1, -1.1 - l], r, tip), 0.12));
            let w = 0.86 * w;
            let y = y + 0.75;
            o.push(add(j.cone([s * w, y, 0.0], [s * w, y - 0.1, 0.45 + 0.8 * l], r, tip), 0.12));
        }
    }
    // the mane: sheets of water torn back from the crown and cheeks
    for (deg, y, len, wide) in [
        (0.0, 0.2, 7.0, 1.5), (-34.0, 1.2, 6.2, 1.2), (34.0, 1.2, 6.2, 1.2), (-100.0, 1.0, 5.6, 1.25), (100.0, 1.0, 5.6, 1.25), (-136.0, 0.6, 4.8, 1.1), (136.0, 0.6, 4.8, 1.1),
        (-17.0, 2.6, 5.6, 1.35), (17.0, 2.6, 5.6, 1.35), (-62.0, 2.4, 5.6, 1.4), (62.0, 2.4, 5.6, 1.4), (-115.0, 2.6, 4.6, 1.2), (115.0, 2.6, 4.6, 1.2),
    ] {
        let (s, c) = f64::to_radians(deg).sin_cos();
        let p = |r: f64, y1: f64| k.p(r * s, y + y1 * len, 0.3 + r * c * 0.92);
        let pts = [p(1.7, -0.25), p(2.7, 0.05), p(3.7, 0.3), p(4.9, 0.55), p(5.4, 0.8), p(5.1, 1.0)];
        o.push(add(Flame::new(cfg, &pts, k.dir(c, 0.0, -s), wide, 0.65), 0.35));
    }
    // water running off the lower jaw
    let r = cfg.pick(0.34, 0.52);
    for (x, y, l) in [(-1.0, -5.6, 2.6), (0.35, -6.9, 3.6), (1.25, -4.4, 2.0)] {
        let q = j.p(x, y, -0.6);
        o.push(add(vine(&[q + UP * 0.4, q - UP * (0.4 * l), q - UP * l], &[0.6, r, r]), 0.25));
        o.push(add(Ellipsoid(q - UP * (l + 0.3), v(1.0, 1.0, 1.4) * (1.55 * r), rot(0.0, 0.0, 0.0)), 0.15));
    }
}

fn weird(cfg: &Cfg, o: &mut Vec<Op>) {
    head_ops(cfg, o);
    let (col, coil) = (column(), coil());
    let streak = cfg.pick(0.09, 0.0);
    // crests down the back, turn about left and right of the middle
    let len = col.len();
    let n = 7;
    for i in 0..n {
        let t = i as f64 / (n - 1) as f64;
        let (c, m, r) = col.at(lerp(0.2, 0.9, t) * len);
        let f: f64 = if i % 2 == 0 { 0.5 } else { -0.5 };
        let out = m * v(f.sin(), f.cos(), 0.0);
        // crests of uneven height (#2108), so the row does not read as equal teeth; only ever larger, never thinner
        let uneven = 1.0 + 0.2 * (1.3 * i as f64).sin().abs();
        breaker(cfg, c + out * (0.9 * r[0]), out, m.0[2] + m.0[0] * (0.5 * f), lerp(1.35, 0.95, t) * uneven, o);
    }
    // and a few on the coil, away from the thief
    for (t, f) in [(0.15, 0.2), (0.7, -0.2), (0.84, 0.2)] {
        let (c, m, r) = coil.at(t * coil.len());
        let out = m * v(f64::sin(f), f64::cos(f), 0.0);
        breaker(cfg, c + out * (0.85 * r[0]), out, m.0[2], 0.7, o);
    }
    o.push(add(Stream { body: col, n: 5.0, turn: 30.0, amp: 0.2, streak, nz: Noise3::new(5.0, SEED) }, 0.3));
    o.push(add(Stream { body: coil, n: 4.0, turn: 17.0, amp: 0.2, streak, nz: Noise3::new(4.0, SEED + 1) }, 0.12));
}

/// Distance over a plane (r, z) to a box with round corners.
fn block(r: f64, z: f64, r0: f64, r1: f64, z0: f64, z1: f64, round: f64) -> f64 {
    let (x, y) = ((r - 0.5 * (r0 + r1)).abs() - 0.5 * (r1 - r0) + round, (z - 0.5 * (z0 + z1)).abs() - 0.5 * (z1 - z0) + round);
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - round
}

/// Section of the basin: step, foot, wall and lip.
fn section(r: f64, z: f64) -> f64 {
    let wall = smin(block(r, z, 13.6, 16.0, 0.0, 7.0, 0.1), block(r, z, 13.2, 16.7, 1.0, 2.5, 0.4), 0.25);
    block(r, z, 0.0, 19.2, -1.0, 1.3, 0.25).min(smin(wall, block(r, z, 13.2, 17.0, 5.9, 7.5, 0.5), 0.25))
}

/// The fountain: running waves carved round its wall, joints between the stones, chipped edges; the brimming water with
/// a whirl round the column; and a place where it runs over.
fn fountain(cfg: &Cfg, o: &mut Vec<Op>) {
    let nz = Noise3::new(1.1, SEED + 2);
    let waves: f64 = cfg.choose(24.0, 18.0);
    let (line, deep) = (cfg.pick(0.34, 0.5), cfg.pick(0.38, 0.42));
    let w = TAU * 16.0 / waves;
    let curl: Vec<[f64; 2]> = [
        [-0.5, -1.0], [-0.32, -0.86], [-0.16, -0.35], [-0.04, 0.3], [0.1, 0.85], [0.27, 1.05], [0.42, 0.8], [0.45, 0.25], [0.35, -0.2], [0.2, -0.2], [0.17, 0.2],
    ]
    .iter()
    .map(|q| [q[0] * w, q[1]])
    .collect();
    let stone = move |p: V3| {
        let q = p - POOL - UP * H;
        let (r, f) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let mut d = section(r, q[2]) + 0.05 * nz.at(q);
        if d > 1.0 {
            return d;
        }
        // stones of the lip and, set off by half, of the step
        let joint = |n: f64, off: f64| (((f / TAU * n + off).rem_euclid(1.0) - 0.5).abs() * TAU / n * r).min(9.0);
        if q[2] > 5.7 {
            d += 0.3 * bump(joint(18.0, 0.0), 0.34) + 0.5 * step(0.32, 0.55, nz.at(q * 0.55)) * step(-0.7, 0.0, d);
        } else if r > 16.9 {
            d += 0.28 * bump(joint(20.0, 0.5), 0.34) + 0.4 * step(0.34, 0.55, nz.at(q * 0.5)) * step(-0.7, 0.0, d);
        } else if r > 15.6 {
            let (x, z) = ((f / TAU * waves).rem_euclid(1.0) * w - 0.5 * w, q[2] - 4.2);
            let mut e = f64::INFINITY;
            for turn in [-1.0, 0.0, 1.0] {
                for s in curl.windows(2) {
                    let (px, pz) = (x - turn * w - s[0][0], z - s[0][1]);
                    let (dx, dz) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
                    let t = ((px * dx + pz * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
                    e = e.min((px - t * dx).hypot(pz - t * dz));
                }
            }
            d -= deep * step(line + 0.16, line - 0.1, e);
        }
        d * 0.85
    };
    let e = v(19.6, 19.6, 0.0);
    o.push(add(Func(stone, a(0.0, 3.5, -0.6) - e, a(0.0, 3.5, 8.0) + e), 0.0));

    let n2 = Noise3::new(3.0, SEED + 3);
    let t = trunk().c;
    let water = move |p: V3| {
        let q = p - POOL;
        let r = q[0].hypot(q[1]);
        let from = |c: V3| (p[0] - c[0]).hypot(p[1] - c[1]);
        let ring = |c: V3, r0: f64, wide: f64, reach: f64| {
            let d = from(c) - r0;
            0.2 * (TAU * d / wide).cos() * step(reach, 0.2 * reach, d)
        };
        let g = (p[1] - RISE[1]).atan2(p[0] - RISE[0]);
        let far = from(RISE);
        let whirl = 0.24 * (3.0 * g - 1.5 * far.max(3.0)).sin() * step(3.0, 6.0, far) * step(22.0, 12.0, far);
        let top = LEVEL + 0.2 + whirl + ring(t, 3.2, 1.9, 5.0) + ring(TAIL, 2.4, 1.6, 4.0) + ring(DIVE, 3.2, 1.6, 4.0) + 0.22 * n2.at(p);
        (0.8 * (p[2] - H - top)).max(r - 14.0)
    };
    let e = v(14.2, 14.2, 0.0);
    o.push(add(Func(water, a(0.0, 3.5, 0.5) - e, a(0.0, 3.5, 7.8) + e), 0.1));

    // the overflow, a sheet that follows the stone down to the floor
    let mid = -2.45_f64;
    let n3 = Noise3::new(2.0, SEED + 4);
    let sheet = move |p: V3| {
        let q = p - POOL - UP * H;
        let r = q[0].hypot(q[1]);
        let x = (q[1].atan2(q[0]) - mid) * r;
        let down = step(7.6, 1.0, q[2]);
        let strands = 0.16 * (3.1 * x + 0.8 * n3.at(q)).cos();
        let half = 2.6 + 0.9 * down + 0.5 * (0.9 * q[2]).sin() + 0.4 * n3.at(q * 0.7);
        let wall = smin(section(r, q[2]), 0.7 * (q[2] + 0.2).hypot((r - 15.0).min(0.0)), 0.0).min(smin(section(r, q[2]), q[2], 1.2));
        smax(smax(wall - 0.5 - strands, x.abs() - half, 0.4), (r - 20.8).max(12.8 - r), 0.3) * 0.75
    };
    let c = POOL + v(mid.cos(), mid.sin(), 0.0) * 16.5 + UP * H;
    o.push(add(Func(sheet, c - v(6.0, 6.0, 0.5), c + v(6.0, 6.0, 8.6)), 0.15));
}

/// A coin of the offering: raised rim and a boss.
fn coin(cfg: &Cfg, c: V3, n: V3, o: &mut Vec<Op>) {
    let n = n.unit();
    let r = cfg.pick(0.92, 1.05);
    let t = cfg.pick(0.27, 0.36);
    o.push(add(disc(c - n * t, c + n * t, r, r, 0.1), 0.03));
    if !cfg.fdm {
        o.push(add(Ring(c + n * t, n, r - 0.17, 0.13), 0.03));
        o.push(add(Ellipsoid(c + n * t, v(0.34, 0.34, 0.16), basis(n, v(0.3, 1.0, 0.2))), 0.03));
    }
}

fn thief(cfg: &Cfg, o: &mut Vec<Op>) {
    let l = trunk();
    // head thrown back, screaming
    let hd = Local::new(l.p(-0.1, -0.9, 6.9), l.r * rot(-34.0, -6.0, 12.0), 0.9);
    o.extend(person::head(cfg, hd.c, hd.r, hd.s, 1.3));
    for i in 0..11 {
        // short hair in locks that stand up with fright
        let f = f64::to_radians(-112.0 + 224.0 * f64::from(i) / 10.0);
        let (s, c) = f.sin_cos();
        let p = |r: f64, z: f64| [r * 1.9 * s, 0.35 + r * 2.25 * c, z];
        let flip = if i % 2 == 0 { 1.2 } else { 1.08 };
        o.push(add(hd.vine(&[p(0.1, 2.25), p(0.75, 1.95), p(1.05, 0.9), p(flip, 0.1)], &[0.5, 0.55, 0.5, cfg.pick(0.32, 0.5)]), 0.12));
    }
    for (x, z) in [(-1.25, 0.1), (-0.65, 0.35), (0.0, 0.1), (0.65, 0.4), (1.25, 0.1)] {
        o.push(add(hd.vine(&[[0.9 * x, -1.55, 1.55], [x, -1.0, 2.2 + 0.4 * z], [1.05 * x, 0.1, 2.6 + z], [1.15 * x, 1.3, 2.7 + z]], &[0.36, 0.52, 0.5, cfg.pick(0.3, 0.5)]), 0.12));
    }
    // jerkin, the hood fallen back between the shoulders
    o.push(add(l.ell([0.0, 0.0, 0.6], [2.8, 2.0, 3.4]), 0.1));
    o.push(add(l.ell([0.0, 0.1, -3.4], [2.85, 2.2, 3.6]), 0.5));
    o.push(add(l.ell([0.0, 0.3, 2.8], [3.15, 1.7, 1.3]), 0.6));
    o.push(add(l.vine(&[[-2.6, 0.2, -1.6], [-1.6, 1.75, -1.6], [0.0, 2.15, -1.6], [1.6, 1.75, -1.6], [2.6, 0.2, -1.6]], &[0.4, 0.4]), 0.05)); // belt
    o.push(add(l.cone([0.0, 0.1, 3.4], [0.0, -0.5, 5.2], 1.0, 0.95), 0.2));
    o.push(add(Ring(l.p(0.0, 0.2, 3.9), l.dir(0.0, -0.25, 1.0), 1.5, 0.52), 0.15));
    o.push(add(l.ell([0.0, 2.0, 3.2], [1.7, 0.9, 1.5]), 0.25));
    o.push(add(l.vine(&[[-1.4, 1.5, 4.3], [0.0, 2.7, 4.5], [1.4, 1.5, 4.3]], &[0.45, 0.5, 0.45]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.2, -1.45, 3.7], [s * 0.25, -2.05, 1.6], 0.42, 0.34), 0.08)); // lapels
        o.push(add(l.ell_r([s * 2.75, 0.1, 3.4], [1.15, 1.2, 0.6], rot(0.0, s * 28.0, 0.0)), 0.1)); // shoulder leathers
    }
    let mut arm = |sh: V3, el: V3, wr: V3| {
        let (d, e) = ((el - sh).unit(), (wr - el).unit());
        let cuff = wr - e * 1.3;
        o.push(add(Sphere(sh, 0.98), 0.7));
        o.push(add(Cone(sh, el, 1.0, 0.76), 0.35));
        o.push(add(Cone(el, cuff, 0.78, 0.72), 0.2));
        o.push(add(Cone(cuff, wr, 0.55, 0.48), 0.05));
        o.push(add(disc(cuff - e * 1.1, cuff + e * 0.5, 0.88, 0.76, 0.15), 0.06)); // bracer and its straps
        for t in [-0.75, 0.1] {
            o.push(add(Ring(cuff + e * t, e, 0.84, 0.17), 0.03));
        }
        for (t, f) in [(0.35, 0.5), (0.68, -0.45)] {
            o.push(add(Ring(sh.lerp(el, t), (d + UP.cross(d) * f).unit(), 0.84, 0.23), 0.18));
        }
        o.push(add(Ring(el.lerp(cuff, 0.12), (e + v(0.3, 1.0, 0.0).cross(e) * 0.4).unit(), 0.76, 0.22), 0.18));
    };
    let (sl, sr) = (l.p(2.9, 0.0, 3.0), l.p(-2.9, 0.0, 3.0));
    let (el, wl) = two_bone(sl, a(4.0, -11.2, 8.7), 4.0, 4.2, v(0.9, 0.3, 0.7));
    let (er, wr) = two_bone(sr, a(-8.3, -7.6, 17.2), 4.0, 4.2, v(-0.8, 0.0, -0.8));
    arm(sl, el, wl);
    arm(sr, er, wr);
    // the hand on the rim, fingers hooked over its outer edge
    let f = v(0.1, -1.0, -0.22).unit();
    o.extend(person::open_hand(cfg, wl + f * 0.75, f, v(0.0, 0.2, -1.0), 1.05, 0.75, 0.5, true));
    // the fist round the neck of the purse
    let g = (wr - er).unit();
    let axis = v(0.15, 0.1, 1.0).unit();
    let c = wr + g * 0.85;
    o.extend(hands::grip_ops(cfg, c, axis, v(0.75, 0.75, 0.1), 0.45, 0.98));
    o.push(add(Cone(c - axis * 1.6, c + axis * 1.2, 0.5, 0.45), 0.05));
    for i in 0..5 {
        let f = TAU * f64::from(i) / 5.0;
        let d = v(f.cos(), f.sin(), 0.0);
        o.push(add(Cone(c + axis * 1.0, c + axis * 2.0 + d * 0.75, 0.42, cfg.pick(0.3, 0.5)), 0.1)); // its gathered mouth
    }
    let bag = Local::new(c - axis * 3.4, basis(axis, v(0.0, 1.0, 0.0)), 1.0);
    let m = bag;
    let nz = Noise3::new(1.3, SEED + 5);
    let sack = move |p: V3| {
        let q = m.local(p);
        let f = q[1].atan2(q[0]);
        let up = step(-0.6, 2.0, q[2]);
        let r = lerp(1.85, 0.5, up.powf(0.9)) + 0.13 * (7.0 * f).cos() * up + 0.1 * nz.at(q);
        smin(0.8 * smax(q[0].hypot(q[1]) - r, (q[2] - 0.6).abs() - 1.7, 0.4), (q + UP * 0.35).len() - 1.95 - 0.1 * nz.at(q), 0.3) * 0.85
    };
    o.push(add(Func(sack, bag.c - V3::splat(2.7), bag.c + V3::splat(2.7)), 0.05));
    o.push(add(Ring(bag.p(0.0, 0.0, 1.55), axis, 0.72, 0.26), 0.04));
    // it is so full that coins push out through a burst seam
    for (x, y, z, n) in [(-0.65, -1.75, 0.0, v(-0.5, -0.8, 0.5)), (0.5, -1.85, -0.5, v(0.5, -0.8, 0.3)), (-0.3, -1.75, -1.3, v(-0.1, -0.8, -0.6))] {
        coin(cfg, bag.p(x, y, z), n, o);
    }
}

/// What lies about: offerings on the rim and the floor, votive candles, the thief's lantern and boots left on the step.
fn offerings(cfg: &Cfg, o: &mut Vec<Op>) {
    let rim = |deg: f64, r: f64| {
        let (s, c) = f64::to_radians(deg).sin_cos();
        POOL + v(r * c, r * s, H + 7.5)
    };
    // candles that have run, one still tall
    for (deg, z) in [(18.0, 2.9), (27.5, 1.7), (152.0, 3.4), (162.0, 2.2), (142.5, 1.4), (-22.0, 2.2)] {
        let q = rim(deg, 15.2);
        o.push(add(disc(q - UP * 0.3, q + UP * z, 0.95, 0.85, 0.2), 0.05));
        o.push(add(Ellipsoid(q + UP * 0.05, v(1.45, 1.35, 0.45), rot(0.0, 0.0, deg)), 0.25));
        for i in 0..4 {
            let f = 1.7 * f64::from(i) + deg;
            let d = v(f.cos(), f.sin(), 0.0);
            let low = z * (0.25 + 0.17 * f64::from(i));
            o.push(add(Cone(q + d * 0.8 + UP * (z - 0.15), q + d * 0.92 + UP * low, 0.2, 0.33), 0.1));
        }
        let r = cfg.pick(0.32, 0.5);
        o.push(add(vine(&[q + UP * (z - 0.2), q + UP * (z + 0.7), q + v(0.15, 0.05, z + 1.6)], &[r, 1.45 * r, r * 0.8]), 0.06));
    }
    // coins on the lip and on the floor
    for (deg, r, t) in [(-46.0, 15.3, 0.1), (-39.0, 14.7, 0.25), (-36.0, 15.9, -0.2), (-111.0, 15.6, 0.15), (84.0, 15.2, 0.1), (92.0, 15.0, -0.2), (205.0, 15.2, 0.2)] {
        coin(cfg, rim(deg, r) + UP * 0.2, v(t, 0.4 * t, 1.0), o);
    }
    coin(cfg, rim(-41.5, 15.2) + UP * 0.72, v(-0.2, 0.15, 1.0), o);
    for (x, y, t) in [(2.6, -18.0, 0.2), (4.9, -19.8, -0.2), (0.3, -20.6, 0.1), (7.0, -18.9, 0.3), (-3.8, -21.3, -0.15), (13.6, -17.2, 0.1)] {
        let up = if v(x, y, 0.0).zip(POOL, |a, b| a - b).len() < 19.0 { 1.3 } else { 0.25 };
        coin(cfg, a(x, y, up + 0.25), v(t, 0.2, 1.0), o);
    }
    // the boots, taken off to wade: one standing, one fallen over
    for (c, m) in [(a(10.4, -12.9, 1.3), rot(0.0, 0.0, 28.0)), (a(12.9, -9.9, 2.2), rot(0.0, 0.0, -30.0) * rot(0.0, 86.0, 0.0))] {
        let b = Local::new(c, m, 1.0);
        o.push(add(b.ell([0.0, -1.5, 0.75], [0.95, 1.7, 0.85]), 0.05));
        o.push(add(b.disc([0.0, 0.1, 0.1], [0.0, 0.25, 3.9], 0.9, 1.15, 0.15), 0.35));
        o.push(add(b.disc([0.0, 0.2, 3.0], [0.0, 0.3, 4.2], 1.35, 1.45, 0.2), 0.05)); // turned-down top
        o.push(sub(b.disc([0.0, 0.25, 3.3], [0.0, 0.35, 5.0], 0.85, 0.95, 0.1), 0.05));
        o.push(add(b.cuboid([0.0, -1.35, 0.16], [0.92, 1.85, 0.16], 0.15), 0.04)); // sole
        o.push(add(b.cuboid([0.0, 0.35, 0.25], [0.8, 0.6, 0.3], 0.12), 0.04));
        o.push(add(Ring(b.p(0.0, -0.1, 1.3), b.dir(0.0, -0.5, 1.0), 1.0, 0.2), 0.05));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let flags = heightfield(Style::Flagstone, SEED);
    // puddle under the overflow
    let nz = Noise3::new(3.0, SEED + 6);
    let floor = move |x: f64, y: f64| {
        let n = nz.at(v(x, y, 0.0));
        let wet = step(5.4, 4.2, (x + 13.6).hypot(y + 13.4) + 1.6 * n);
        lerp(flags(x, y), 0.42 + 0.06 * (2.2 * (x + 11.0).hypot(y + 10.0)).cos(), wet)
    };
    let mut o = vec![ground(H, r_top, 1.5, floor)];
    fountain(cfg, &mut o);
    offerings(cfg, &mut o);
    weird(cfg, &mut o);
    splash(cfg, RISE, 5.0, 12, 5.6, &mut o);
    splash(cfg, TAIL, 2.5, 7, 2.8, &mut o);
    splash(cfg, DIVE, 3.2, 8, 3.0, &mut o);
    thief(cfg, &mut o);
    let solid = finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?;
    let top = solid.bounding_box().ok_or("empty figure")?.max()[2] - H;
    figure(solid, &[("height", top)])
}
