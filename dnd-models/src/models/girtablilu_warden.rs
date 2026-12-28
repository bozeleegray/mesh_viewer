//! Girtablilu Warden, Large, 50 mm base: the scorpion-man of Mesopotamian myth, who with his mate guards
//! the gate of Mount Mashu, where the sun goes in and out; in the Epic of Gilgamesh their glance is death. On the
//! Babylonian boundary stones he is an archer. Here he mounts the threshold of the gate at full draw, the sting
//! arched over his cap, with the last man who would not turn back lying under him.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::human::Pchip;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord as lcord;
use crate::kits::monster::loft::lock;
use crate::kits::monster::loft::muscle;
use crate::kits::monster::mushhushshu::Swept;
use crate::kits::parts::Drum;
use crate::kits::parts::HardUnion;
use crate::kits::place;
use crate::mesh::no_specks;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const BODY: [[f64; 6]; 8] = [
    [0.0, -8.2, 9.6, 3.0, 1.5, 1.5],
    [0.0, -6.4, 9.5, 4.3, 2.1, 2.2],
    [0.0, -3.6, 9.0, 5.0, 2.4, 2.6],
    [0.0, -0.4, 8.3, 5.4, 2.5, 2.8],
    [0.0, 3.0, 7.7, 5.7, 2.6, 2.9],
    [0.0, 6.4, 7.2, 5.4, 2.5, 2.7],
    [0.0, 9.4, 7.0, 4.3, 2.3, 2.3],
    [0.0, 11.8, 7.1, 2.9, 2.0, 1.9],
];
const TAIL: [V3; 6] =
    [v(0.0, 11.6, 7.2), v(0.2, 15.4, 8.9), v(0.7, 18.7, 12.7), v(1.5, 20.2, 18.0), v(2.4, 18.9, 24.0), v(3.2, 14.3, 29.6)];
const VES: V3 = v(3.6, 10.5, 32.6);
const STING: [V3; 4] = [v(3.8, 8.0, 33.6), v(3.9, 5.2, 33.7), v(3.9, 2.9, 32.3), v(3.8, 1.9, 29.8)];
const LEGS: [[[V3; 5]; 4]; 2] = [
    [
        [v(-3.2, -6.6, 8.4), v(-8.6, -10.8, 14.6), v(-11.6, -13.4, 12.2), v(-13.0, -15.0, 6.6), v(-13.3, -15.2, 3.75)],
        [v(-4.0, -3.8, 7.6), v(-11.4, -5.0, 13.4), v(-15.2, -5.7, 10.0), v(-18.4, -6.4, 2.6), v(-20.0, -6.7, 0.25)],
        [v(-4.4, -1.0, 7.0), v(-11.6, 1.7, 12.6), v(-15.4, 3.2, 9.2), v(-18.6, 4.4, 2.4), v(-20.2, 5.0, 0.25)],
        [v(-4.4, 1.6, 6.6), v(-10.0, 7.4, 11.6), v(-12.8, 9.9, 8.2), v(-15.6, 12.2, 2.3), v(-16.8, 13.2, 0.25)],
    ],
    [
        [v(3.2, -6.6, 8.4), v(9.0, -9.4, 15.0), v(12.4, -11.2, 12.8), v(14.4, -12.6, 7.6), v(15.0, -13.0, 5.1)],
        [v(4.0, -3.8, 7.6), v(11.6, -4.0, 13.2), v(15.4, -4.3, 9.8), v(18.7, -4.6, 2.6), v(20.4, -4.8, 0.25)],
        [v(4.4, -1.0, 7.0), v(11.2, 2.9, 12.8), v(14.8, 5.0, 9.4), v(17.9, 6.9, 2.4), v(19.3, 7.7, 0.25)],
        [v(4.4, 1.6, 6.6), v(8.8, 8.3, 11.8), v(11.2, 11.6, 8.4), v(13.7, 14.7, 2.3), v(14.6, 15.9, 0.25)],
    ],
];
const NOCK: V3 = v(-2.5, -6.0, 25.1);
const GRIP: V3 = v(1.7, -18.2, 24.4);
const AIM: V3 = v(0.32503495373192026, -0.9441491513165302, -0.05417249228865359);
const CHEST_YAW: f64 = 42.0;
const HEAD_C: V3 = v(-0.1, -5.6, 27.7);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    top: f64,
}

/// `loft.cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    lcord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

/// Yaw (degrees) that turns -Y to the horizontal direction d.
fn yaw_of(d: V3) -> f64 {
    d[0].atan2(-d[1]).to_degrees()
}

/// A segment of `arthro.jointed_ops` whose radius follows a curve.
struct Segment {
    a: V3,
    b: V3,
    side: V3,
    up: V3,
    t: Vec<f64>,
    r: Vec<f64>,
    flat: f64,
    square: f64,
    keels: usize,
    amp: f64,
    phase: f64,
}

impl Prim for Segment {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r.iter().copied().fold(0.0, f64::max) + self.amp + 0.05);
        (self.a.min(self.b) - m, self.a.max(self.b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let l = (self.b - self.a).len();
        let d = (self.b - self.a) / l;
        let q = p - self.a;
        let (s, u, w) = (q.dot(d), q.dot(self.side), q.dot(self.up));
        let t = (s / l).clamp(0.0, 1.0);
        let mut r = interp(t, &self.t, &self.r);
        let e = if self.square == 2.0 {
            (u * u + (w / self.flat).powi(2)).sqrt()
        } else {
            (u.abs().powf(self.square) + (w / self.flat).abs().powf(self.square)).powf(1.0 / self.square)
        };
        if self.keels > 0 && self.amp > 0.0 {
            let th = u.atan2(w / self.flat);
            let ridge = (self.keels as f64 * th - self.phase).cos().max(0.0).powi(6);
            let win = (t / 0.18).clamp(0.0, 1.0) * ((1.0 - t) / 0.18).clamp(0.0, 1.0);
            r += self.amp * ridge * win;
        }
        ((e - r) * self.flat.min(1.0)).max(-s).max(s - l)
    }
}

/// What `limb` takes besides the joints and the radii.
struct Section<'a> {
    flat: &'a [f64],
    keels: &'a [usize],
    amp: f64,
    square: f64,
    phase: f64,
    membrane: f64,
}

/// `arthro.jointed_ops` with the radius of each segment on a smooth curve, not straight between five knots.
fn limb(cfg: &Cfg, ops: &mut Vec<Op>, pts: &[V3], prof: &[[f64; 4]], up: impl Fn(usize) -> V3, sec: Section, k: (f64, f64)) {
    let n = pts.len() - 1;
    let segment = |i: usize| {
        let [ra, rm, rb, tm] = prof[i];
        let (ra, rb) = if i == n - 1 { (cfg.r_haft(ra), cfg.r_haft(rb)) } else { (ra, rb) };
        let neck = if i == 0 { 1.0 } else { 0.72 };
        let flat = sec.flat[i % sec.flat.len()];
        let flat = cfg.pick(flat, flat.max(0.92));
        let (a, b) = (pts[i], pts[i + 1]);
        let d = (b - a).unit();
        let u = up(i) - d * up(i).dot(d);
        let u = if u.len() < 1e-6 { v(1.0, 0.0, 0.0) - d * d[0] } else { u }.unit();
        let knots = [0.0, 0.12, tm, 0.9, 1.0];
        let radii = [ra * neck, ra, rm, rb, rb * 1.06].map(|r| r.max(cfg.pick(0.0, 0.5 / flat)));
        let curve = Pchip::new(knots.to_vec(), radii.to_vec());
        let t = linspace(0.0, 1.0, 33).collect::<Vec<_>>();
        let r = t.iter().map(|&t| curve.at(t)).collect();
        let (keels, amp) = (sec.keels[i % sec.keels.len()], sec.amp);
        Segment { a, b, side: u.cross(d), up: u, t, r, flat, square: sec.square, keels, amp, phase: sec.phase }
    };
    let skin = |i: usize| {
        let r = sec.membrane * prof[i - 1][2].min(prof[i][0]) * sec.flat[i % sec.flat.len()].min(1.0);
        Sphere(pts[i], r.max(cfg.r_haft(0.3)).max(cfg.pick(0.0, 0.55)))
    };
    ops.push(add(segment(0), k.0));
    let rest = (1..n).map(|i| Box::new(segment(i)) as Box<dyn Prim>).chain((1..n).map(|i| Box::new(skin(i)) as Box<dyn Prim>));
    ops.push(add(HardUnion(rest.collect()), k.1));
}

/// The scorpion's trunk: a carapace, then n lapped tergites, granular and keeled, over pleated flanks.
struct Plated {
    form: Swept,
    cfg: Cfg,
    n: f64,
    noise: Noise3,
    /// the carapace's rear edge
    s0: f64,
}

impl Plated {
    fn new(cfg: &Cfg, rows: &[[f64; 6]], n: f64, seed: u64) -> Plated {
        Plated { form: Swept::new(rows, Some(UP)), cfg: *cfg, n, noise: Noise3::new(0.6, seed), s0: 6.0 }
    }
}

impl Prim for Plated {
    fn bbox(&self) -> (V3, V3) {
        self.form.bbox()
    }
    fn pad(&self) -> f64 {
        0.9
    }
    fn at(&self, p: V3) -> f64 {
        let f = &self.form;
        let (d, j, th) = f.coords(p);
        if d.abs() >= 1.5 {
            return d;
        }
        let th = th.abs();
        let s = f.len[j] + (p - f.c[j]).dot(f.t[j]);
        let pitch = (f.len[f.len.len() - 1] - self.s0) / self.n;
        let q = (s - self.s0) / pitch;
        // 0 at the front of a plate, 1 at its lip
        let pl = if q < 0.0 { (1.0 + q * 0.35).clamp(0.0, 1.0) } else { q.rem_euclid(1.0) };
        let lip = pl.powf(1.5) * (1.0 - smoothstep(0.93, 1.0, pl));
        let back = 1.0 - smoothstep(1.32, 1.42, th); // the plates end in a free edge on the flank
        let x = p[0].abs();
        let keel =
            [0.0, 1.9].iter().map(|c| (1.0 - (x - c).abs() / 0.3).clamp(0.0, 1.0)).sum::<f64>() * smoothstep(0.1, 0.35, pl);
        let mut gran = smoothstep(0.15, 0.5, self.noise.at(p));
        gran *= (1.6 - 1.6 * pl).clamp(0.0, 1.0); // smooth toward the lip
        let mut h = back * (0.1 + 0.62 * lip + self.cfg.pick(0.2, 0.26) * keel + self.cfg.pick(0.12, 0.0) * gran);
        let side = smoothstep(1.4, 1.5, th) * (1.0 - smoothstep(2.0, 2.2, th));
        h += side * 0.13 * (q * 6.0 * PI).sin(); // pleats of the membrane
        let belly = smoothstep(2.1, 2.25, th);
        h += belly * 0.3 * lip;
        d - h
    }
}

/// prim with a low noise relief.
struct Rough<P> {
    prim: P,
    noise: Noise3,
    amp: f64,
}

impl<P: Prim> Rough<P> {
    fn new(prim: P, cell: f64, amp: f64, seed: u64) -> Rough<P> {
        Rough { prim, noise: Noise3::new(cell, seed), amp }
    }
}

impl<P: Prim> Prim for Rough<P> {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.prim.bbox();
        (lo - V3::splat(self.amp), hi + V3::splat(self.amp))
    }
    fn at(&self, p: V3) -> f64 {
        self.prim.at(p) - self.amp * self.noise.at(p)
    }
}

/// Faceted boulder: an ellipsoid cut by random planes, strata showing on its sides.
fn rock(c: V3, rad: V3, seed: u64) -> impl Prim + 'static {
    let n = 15;
    let mut rng = Rng::new(seed);
    let mut normals = (0..n).map(|_| rng.normal3(0.0, 1.0).unit()).collect::<Vec<_>>();
    normals.push(UP);
    let mut shares = rng.uniforms(0.7, 0.88, n);
    shares.push(0.8);
    let off =
        normals.iter().zip(shares).map(|(a, s)| v(a[0] * rad[0], a[1] * rad[1], a[2] * rad[2]).len() * s).collect::<Vec<_>>();
    let ns = Noise3::new(1.7, seed + 1);
    let cut = move |p: V3| {
        let mut d: f64 = -99.0;
        for (a, o) in normals.iter().zip(off.iter()) {
            d = d.max(a[0] * (p[0] - c[0]) + a[1] * (p[1] - c[1]) + a[2] * (p[2] - c[2]) - o);
        }
        let w = ns.at(p);
        d + 0.16 * w + 0.12 * (((p[2] + 0.25 * p[0] + 0.5 * w) * 3.6).sin() - 0.5).clamp(0.0, 1.0)
    };
    Func(cut, c - rad, c + rad)
}

fn scorpion_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let zz = |q: V3| q + v(0.0, 0.0, hh);
    let rows = BODY.map(|[x, y, z, hw, up, down]| [x, y, z + hh, hw, up, down]);
    let mut ops = vec![add(Plated::new(cfg, &rows, 7.0, 71), 0.0)];
    for s in [-1.0, 1.0] {
        // side eyes in a row on the carapace's front corner; stubs of the palps
        for k in 0..3 {
            ops.push(add(Sphere(zz(v(s * (3.3 + 0.35 * k as f64), -7.7 + 0.75 * k as f64, 10.7 + 0.05 * k as f64)), 0.36), 0.05));
        }
        ops.push(add(
            cord(cfg, &[zz(v(s * 1.3, -8.2, 8.9)), zz(v(s * 1.6, -9.8, 8.8)), zz(v(s * 1.5, -10.8, 8.3))], &[1.05, 1.1, 0.85]),
            0.25,
        ));
        for (dx, dz) in [(0.45, 0.15), (-0.4, -0.35)] {
            // two short fingers to each jaw
            ops.push(add(
                cord(
                    cfg,
                    &[
                        zz(v(s * 1.5, -10.6, 8.3)),
                        zz(v(s * (1.5 + dx), -11.6, 7.9 + dz)),
                        zz(v(s * (1.45 + dx * 0.4), -12.2, 7.1 + dz)),
                    ],
                    &[0.6, 0.48, 0.32],
                ),
                0.08,
            ));
        }
        // comb organs under the body
        ops.push(add(
            cord(cfg, &[zz(v(s * 0.8, 2.0, 5.0)), zz(v(s * 3.0, 3.4, 4.4)), zz(v(s * 5.0, 5.4, 4.2))], &[0.6, 0.6, 0.5]),
            0.2,
        ));
    }
    // legs
    for legs in LEGS {
        for leg in legs {
            let [a, k, p, t, f] = leg.map(zz);
            let c = a + (k - a) * 0.27 + v(0.0, 0.0, -0.7);
            let out = v((k - a)[0], (k - a)[1], 0.0).unit();
            let m = f + (t - f) * 0.45;
            let sec = Section {
                flat: &[1.0, 0.8, 0.82, 0.85, 0.95, 1.0],
                keels: &cfg.choose([0, 4, 4, 2, 0, 0], [0; 6]),
                amp: 0.2,
                square: 2.0,
                phase: 0.0,
                membrane: 0.8,
            };
            let prof = [
                [1.35, 1.4, 1.15, 0.5],
                [1.0, 1.5, 1.05, 0.42],
                [0.95, 1.2, 0.92, 0.45],
                [0.8, 0.95, 0.72, 0.35],
                [0.62, 0.66, 0.58, 0.5],
                [0.52, 0.56, 0.48, 0.5],
            ];
            limb(cfg, &mut ops, &[a, c, k, p, t, m, f], &prof, |_| UP, sec, (0.5, 0.04));
            let si = out.cross(v(0.0, 0.0, 1.0));
            for (q0, u) in [(k, 0.75), (p, 0.6)] {
                // spurs over the knee and shin joints
                ops.push(add(
                    Cone(q0 + v(0.0, 0.0, u * 0.6), q0 + out * 0.8 + v(0.0, 0.0, u * 1.75), 0.45, cfg.r_feature(0.28)),
                    0.12,
                ));
            }
            for w in [-1.0, 1.0] {
                // paired claws
                ops.push(add(
                    cord(
                        cfg,
                        &[
                            f + v(0.0, 0.0, 0.15),
                            f + out * 0.75 + si * w * 0.5 + v(0.0, 0.0, 0.2),
                            f + out * 1.3 + si * w * 0.75 - v(0.0, 0.0, 0.45),
                        ],
                        &[0.45, 0.4, cfg.r_feature(0.28)],
                    ),
                    0.08,
                ));
            }
            if !cfg.fdm {
                // bristles down the shin
                for u in [0.25, 0.5, 0.75] {
                    let q = p + (t - p) * u + out * 0.55;
                    ops.push(add(Cone(q, q + out * 0.8 - v(0.0, 0.0, 0.35), 0.32, 0.26), 0.05));
                }
            }
        }
    }
    // tail
    let tt = TAIL.iter().copied().map(|q| zz(q)).collect::<Vec<_>>();
    let dors = |i: usize| v(1.0, 0.0, 0.0).cross(tt[i + 1] - tt[i]) * 1.0;
    let prof = [
        [2.0, 2.25, 2.0, 0.55],
        [1.9, 2.15, 1.95, 0.55],
        [1.85, 2.1, 1.85, 0.55],
        [1.75, 2.0, 1.75, 0.55],
        [1.65, 1.95, 1.6, 0.5],
    ];
    let sec = Section { flat: &[0.94], keels: &[4], amp: cfg.pick(0.24, 0.26), square: 3.2, phase: PI, membrane: 0.95 };
    limb(cfg, &mut ops, &tt, &prof, dors, sec, (0.6, 0.05));
    for i in 0..5 {
        let (a, b) = (tt[i], tt[i + 1]);
        let d = (b - a).unit();
        let o = dors(i).unit();
        let si = d.cross(o);
        if i != 0 {
            ops.push(add(Ring(a, (d + (a - tt[i - 1]).unit()).unit(), prof[i][0] * 0.8, 0.42), 0.15));
        }
        let (l, r) = ((b - a).len(), prof[i][1]);
        for sg in [-1.0, 1.0] {
            // teeth along the two upper keels, the last the largest
            for (u, h) in [(0.24, 0.35), (0.42, 0.45), (0.6, 0.55), (0.79, 0.85)] {
                let q = a + d * l * u + (o * 0.72 + si * sg * 0.72) * r * 0.98;
                ops.push(add(
                    Cone(q, q + (o * 0.8 + si * sg * 0.45) * h + d * h * 0.7, cfg.pick(0.4, 0.55), cfg.r_feature(0.28)),
                    0.1,
                ));
            }
        }
        for sg in [-1.0, 1.0] {
            // granules along the two lower keels
            for u in linspace(0.2, 0.84, cfg.choose(7, 4)) {
                let q = a + d * l * u + (-o * 0.76 + si * sg * 0.76) * r * (0.9 + 0.12 * (PI * u).sin());
                ops.push(add(Sphere(q, cfg.pick(0.36, 0.55)), 0.08));
            }
        }
        if !cfg.fdm {
            let q = [0.18, 0.5, 0.84]
                .into_iter()
                .map(|u| a + d * l * u - o * r * 0.94 * (0.9 + 0.1 * (PI * u).sin()))
                .collect::<Vec<_>>();
            ops.push(add(cord(cfg, &q, &[0.28, 0.34, 0.28]), 0.1));
        }
    }
    // sting
    let (vv, ss) = (zz(VES), STING.iter().copied().map(|q| zz(q)).collect::<Vec<_>>());
    let d5 = (vv - tt[tt.len() - 1]).unit();
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = tt[tt.len() - 1];
                    [q0[0], q0[1], q0[2], 1.0, 1.0, 1.0]
                },
                {
                    let q0 = tt[tt.len() - 1] + d5 * 1.6;
                    [q0[0], q0[1], q0[2], 1.9, 1.8, 1.9]
                },
                [vv[0], vv[1], vv[2], 2.45, 2.3, 2.5],
                {
                    let q0 = ss[0];
                    [q0[0], q0[1], q0[2], 1.6, 1.5, 1.7]
                },
                {
                    let q0 = ss[1];
                    [q0[0], q0[1], q0[2], 0.95, 0.9, 0.95]
                },
                {
                    let q0 = ss[2];
                    [q0[0], q0[1], q0[2], 0.68, 0.65, 0.65]
                },
                {
                    let q0 = ss[3];
                    [q0[0], q0[1], q0[2], cfg.r_feature(0.28), cfg.r_feature(0.28), cfg.r_feature(0.28)]
                },
            ],
            Some(v(0.0, 0.0, 1.0)),
            26,
        )
        .cap(0.8),
        0.25,
    ));
    ops.push(add(Cone(vv + v(0.0, -2.2, -1.3), vv + v(0.0, -3.4, -2.6), 0.7, cfg.r_feature(0.3)), 0.3)); // tooth under the sting
    if !cfg.fdm {
        let mut rng = Rng::new(3);
        for _ in 0..46 {
            let q = rng.normal3(0.0, 1.0).unit();
            ops.push(add(Sphere(vv + v(0.0, 0.4, 0.0) + v(q[0] * 2.35, q[1] * 2.2, q[2] * 2.3), 0.3), 0.1));
        }
    }
    ops
}

/// Columns: his left, his back, up; the chest faces his right of the line of the body.
fn chest_frame(yaw: f64) -> M3 {
    rot(0.0, 0.0, -yaw)
}

/// Deltoid, upper arm and forearm as muscles over a tapered core.
fn arm(cfg: &Cfg, sh: V3, el: V3, wr: V3, bulge: f64) -> Vec<Op> {
    let (u, f) = ((el - sh).unit(), (wr - el).unit());
    let n = if u.cross(f).len() > 0.15 { u.cross(f).cross(u).unit() } else { v(0.0, 0.0, 1.0) };
    let (l, m) = ((el - sh).len(), (wr - el).len());
    vec![
        add(cord(cfg, &[sh, sh + u * l * 0.5, el], &[1.35, 1.2, 1.0]), 0.5),
        add(muscle(sh - u * 1.1 + v(0.0, 0.0, 0.35), sh + u * l * 0.52 + v(0.0, 0.0, 0.25), 1.75, 1.7, 0.5), 0.4),
        add(muscle(sh + u * l * 0.3 + n * 0.5, el + n * 0.3, 1.05 * bulge, 1.0 * bulge, 0.5), 0.25),
        add(muscle(sh + u * l * 0.25 - n * 0.6, el - u * 0.4 - n * 0.3, 1.1, 1.0, 0.5), 0.25),
        add(cord(cfg, &[el, el + f * m * 0.3, wr], &[1.0, 1.15, 0.72]), 0.3),
        add(muscle(el - u * 0.4 + n * 0.25, el + f * m * 0.62 + n * 0.2, 0.85, 0.85, 0.5), 0.25),
        add(muscle(el + f * 0.1 - n * 0.3, el + f * m * 0.6 - n * 0.3, 0.85, 0.75, 0.5), 0.25),
    ]
}

fn bracelets(cfg: &Cfg, sh: V3, el: V3, wr: V3) -> Vec<Op> {
    let (u, f) = ((el - sh).unit(), (wr - el).unit());
    let q = sh + (el - sh) * 0.66;
    let mut ops =
        [-0.35, 0.35].into_iter().map(|k| add(Ring(q + u * k, u.unit(), 1.28, cfg.r_feature(0.32)), 0.08)).collect::<Vec<_>>();
    let w = wr - f * 0.5;
    ops.extend([-0.4, 0.35].into_iter().map(|k| add(Ring(w + f * k, f.unit(), 0.85, cfg.r_feature(0.32)), 0.08)));
    let side = f.cross(v(0.0, 0.0, 1.0)).unit();
    for sg in [-1.0, 1.0] {
        // rosette
        let c = w + side * sg * 1.1;
        ops.push(add(Ellipsoid(c, v(0.75, 0.75, 0.35), place::frame(side, UP)), 0.05));
        ops.push(add(Sphere(c + side * sg * 0.3, 0.32), 0.03));
    }
    ops
}

fn torso_ops(cfg: &Cfg, h: f64) -> (Vec<Op>, impl Fn(V3) -> V3 + use<>, M3) {
    let r = chest_frame(CHEST_YAW);
    let rw = chest_frame(20.0);
    let cc = v(0.0, -4.0, 19.6 + h);
    let p = move |q: V3| cc + r * q;
    let w = |q: V3| v(0.0, -4.2, 14.2 + h) + rw * q;
    let e = |q: V3, rad: V3, rr: Option<M3>| {
        Ellipsoid(
            p(q),
            rad,
            match rr {
                Some(rr) => r * rr,
                None => r,
            },
        )
    };
    let mut ops = vec![
        add(Ellipsoid(w(v(0.0, 0.2, -2.0)), v(3.3, 2.7, 2.8), rw), 0.0),
        add(Ellipsoid(w(v(0.0, 0.0, 1.0)), v(2.8, 2.1, 3.4), rw), 0.8),
        add(e(v(0.0, 0.0, 0.2), v(3.6, 2.35, 3.4), None), 0.9),
        add(e(v(0.0, 0.3, 2.2), v(4.0, 1.8, 1.4), None), 0.8),
        add(Cone(p(v(0.0, 0.2, 2.6)), HEAD_C + v(0.2, 0.7, h - 1.5), 1.55, 1.3), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // pectorals
        // flank of the back
        // shoulder blade
        // trapezius
        // collarbone
        ops.push(add(e(v(s * 1.8, -1.75, 1.3), v(1.95, 0.95, 1.35), Some(rot(12.0, 0.0, s * 14.0))), 0.18));
        ops.push(add(e(v(s * 2.95, 0.7, -0.6), v(1.1, 1.6, 2.9), Some(rot(0.0, s * 14.0, 0.0))), 0.4));
        ops.push(add(e(v(s * 1.9, 1.75, 1.2), v(1.3, 0.75, 1.5), Some(rot(0.0, 0.0, s * -12.0))), 0.2));
        ops.push(add(
            cord(cfg, &[p(v(s * 0.55, 1.95, -4.4)), p(v(s * 0.6, 2.2, -1.6)), p(v(s * 0.6, 2.0, 1.4))], &[0.65, 0.65, 0.5]),
            0.25,
        ));
        ops.push(add(
            cord(cfg, &[HEAD_C + v(0.0, 0.8, h - 1.8), p(v(s * 1.5, 0.5, 3.2)), p(v(s * 3.7, 0.4, 2.7))], &[0.95, 0.95, 0.6]),
            0.4,
        ));
        ops.push(add(
            cord(cfg, &[p(v(s * 0.4, -1.5, 2.75)), p(v(s * 2.0, -1.55, 3.05)), p(v(s * 3.6, -0.6, 2.9))], &[0.42, 0.4, 0.38]),
            0.2,
        ));
        ops.push(sub(Sphere(p(v(s * 2.1, -2.75, 0.75)), cfg.pick(0.12, 0.05)), 0.03));
        ops.push(add(Sphere(p(v(s * 2.1, -2.62, 0.75)), 0.24), 0.05));
        for k in 0..3 {
            // ribs under the arm, belly
            ops.push(add(
                cord(
                    cfg,
                    &[
                        p(v(s * (3.3 - 0.15 * k as f64), -0.6, -0.7 - 0.85 * k as f64)),
                        p(v(s * (2.7 - 0.2 * k as f64), -1.65, -1.25 - 0.85 * k as f64)),
                    ],
                    &[0.3, 0.26],
                ),
                0.4,
            ));
            ops.push(add(Ellipsoid(p(v(s * 0.78, -2.0 + 0.1 * k as f64, -0.9 - 1.2 * k as f64)), v(0.78, 0.5, 0.58), r), 0.14));
        }
    }
    // baldric from his right shoulder to the left hip, plaque on the chest
    let path = vec![
        v(-2.6, 0.6, 3.75),
        v(-2.3, -1.3, 3.1),
        v(-1.2, -2.75, 1.5),
        v(0.6, -2.7, -0.7),
        v(2.3, -1.75, -3.0),
        v(3.0, 0.2, -3.6),
        v(2.0, 2.2, -2.0),
        v(0.0, 2.75, 0.8),
        v(-1.8, 2.1, 3.0),
        v(-2.6, 0.6, 3.75),
    ];
    ops.push(add(
        Loft::new(
            &path
                .iter()
                .copied()
                .map(|q| {
                    let q0 = p(q);
                    [q0[0], q0[1], q0[2], 0.38, 0.72, 0.72]
                })
                .collect::<Vec<_>>(),
            Some(r * v(1.0, 0.0, 1.1).unit()),
            44,
        )
        .blade(0.0),
        0.06,
    ));
    (ops, p, r)
}

fn quiver_ops(cfg: &Cfg, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (a, b) = (p(v(1.6, 4.0, -4.2)), p(v(-2.4, 4.1, 3.6)));
    let d = (b - a).unit();
    let (u, vv, _) = frame(d, UP);
    let mut ops = vec![
        add(Drum::new(a, b, 1.15, 1.5), 0.1),
        add(Ellipsoid(a, v(1.2, 1.2, 0.8), M3([u, vv, d])), 0.1),
        add(Cone(p(v(0.0, 1.6, 0.0)), p(v(-0.3, 3.4, 0.0)), 1.0, 1.0), 0.3),
    ];
    for t in [0.06, 0.3, 0.7, 0.97] {
        ops.push(add(Ring(a + (b - a) * t, d.unit(), 1.15 + 0.35 * t, cfg.r_feature(0.3)), 0.08));
    }
    for i in 0..6 {
        // bosses round the middle
        let g = 2.0 * PI * i as f64 / 6.0;
        ops.push(add(Sphere(a + (b - a) * 0.5 + (u * g.cos() + vv * g.sin()) * 1.3, 0.5), 0.05));
    }
    for i in 0..4 {
        let g = 2.0 * PI * i as f64 / 4.0 + 0.4;
        let o = u * g.cos() + vv * g.sin();
        let s0 = b + o * 0.75 - d;
        let t0 = b + o * 1.0 + d * (2.6 + 0.35 * (i % 2) as f64);
        ops.push(add(Cone(s0, t0, cfg.r_feature(0.34), cfg.r_feature(0.34)), 0.05));
        for k in 0..3 {
            let w = d.cross(o).unit() * (2.0 * PI * k as f64 / 3.0).cos() + o * (2.0 * PI * k as f64 / 3.0).sin();
            let m = t0 - d * 0.75;
            ops.push(add(
                Loft::new(
                    &vec![
                        {
                            let q0 = m - d * 0.8 + w * 0.2;
                            [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.3, 0.3]
                        },
                        {
                            let q0 = m + w * 0.45;
                            [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.55, 0.55]
                        },
                        {
                            let q0 = m + d * 0.8 + w * 0.5;
                            [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.35, 0.35]
                        },
                    ],
                    Some(w),
                    14,
                )
                .blade(0.0),
                0.04,
            ));
        }
    }
    ops
}

/// Studded belt over four tiers of fleece tufts, falling over the front of the carapace.
fn kilt_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let cc = v(0.0, -4.1, h);
    let mut ops = vec![add(
        Loft::new(
            &vec![
                [0.0, -4.1, h + 13.4, 3.0, 2.5, 2.5],
                [0.0, -4.1, h + 11.8, 3.5, 3.2, 3.1],
                [0.0, -4.0, h + 9.8, 4.0, 3.9, 3.9],
            ],
            Some(v(0.0, 1.0, 0.0)),
            14,
        )
        .cap(0.3),
        0.5,
    )];
    for (tier, (z, a, b, n, l)) in
        [(9.9, 4.2, 4.1, 18, 2.3), (10.95, 3.95, 3.8, 17, 2.3), (12.0, 3.65, 3.4, 16, 2.3), (13.0, 3.3, 2.9, 15, 2.2)]
            .into_iter()
            .enumerate()
    {
        for i in 0..n {
            let g = 2.0 * PI * (i as f64 + 0.5 * (tier % 2) as f64) / n as f64;
            let o = v(g.sin(), -g.cos(), 0.0);
            let q = cc + v(o[0] * a, o[1] * b, z);
            let side = v(g.cos(), g.sin(), 0.0);
            ops.push(add(
                lock(
                    cfg,
                    q,
                    (o * 0.6 - v(0.0, 0.0, 1.0)).unit(),
                    l,
                    0.7,
                    side,
                    (o * 0.75 - v(0.0, 0.0, 0.8)).unit(),
                    0.55,
                    11,
                    0.0,
                ),
                0.03,
            ));
        }
    }
    let bb = |g: f64, z: f64, k: f64| cc + v(g.sin() * (3.3 + k), -g.cos() * (2.75 + k), z);
    for z in [13.3, 14.7] {
        ops.push(add(cord(cfg, &linspace(0.0, 2.0 * PI, 21).map(|g| bb(g, z, 0.0)).collect::<Vec<_>>(), &vec![0.36; 21]), 0.08));
    }
    ops.push(add(
        Loft::new(
            &vec![[0.0, -4.1, h + 13.2, 3.25, 2.7, 2.7], [0.0, -4.1, h + 14.8, 3.2, 2.65, 2.65]],
            Some(v(0.0, 1.0, 0.0)),
            14,
        )
        .cap(0.1),
        0.1,
    ));
    for i in 0..14 {
        ops.push(add(Sphere(bb(2.0 * PI * i as f64 / 14.0, 14.0, 0.25), 0.55), 0.05));
    }
    // sash end hanging in front, fringed
    ops.push(add(
        Loft::new(
            &vec![
                [0.6, -7.0, h + 13.6, 0.4, 0.8, 0.8],
                [0.8, -8.1, h + 11.6, 0.42, 0.95, 0.95],
                [0.9, -9.0, h + 9.0, 0.42, 1.1, 1.1],
            ],
            Some(v(1.0, 0.0, 0.0)),
            14,
        )
        .blade(0.0),
        0.1,
    ));
    for k in [-0.75, 0.0, 0.75] {
        ops.push(add(Cone(v(0.9 + k, -9.0, h + 9.0), v(0.9 + k * 1.15, -9.25, h + 7.4), 0.42, 0.36), 0.05));
    }
    ops
}

fn head_ops(cfg: &Cfg, h: f64) -> (Vec<Op>, f64) {
    let s: f64 = 1.17;
    let rr = rot(3.0, 0.0, yaw_of(AIM));
    let cc = HEAD_C + v(0.0, 0.0, h);
    let pp = |q: V3| cc + rr * q * s;
    let e = |q: V3, rad: V3| Ellipsoid(pp(q), rad * s, rr);
    let kk = |pts: &[V3], rs: &[f64]| {
        cord(cfg, &pts.iter().copied().map(|p| pp(p)).collect::<Vec<_>>(), &rs.iter().copied().map(|r| r * s).collect::<Vec<_>>())
    };
    let mut ops = vec![add(e(v(0.0, 0.1, 0.5), v(1.6, 1.85, 1.75)), 0.0), add(e(v(0.0, -0.75, -0.75), v(1.25, 1.1, 1.35)), 0.4)];
    for x in [-1.0, 1.0] {
        ops.push(sub(e(v(x * 0.68, -1.75, 0.22), v(0.55, 0.42, 0.36)), 0.12));
        ops.push(add(e(v(x * 0.68, -1.32, 0.2), v(0.45, 0.36, 0.32)), 0.03));
        ops.push(sub(Sphere(pp(v(x * 0.66, -1.72, 0.2)), cfg.pick(0.12, 0.1)), 0.02));
        ops.push(add(
            kk(&[v(x * 0.18, -1.68, 0.12), v(x * 0.65, -1.72, 0.5), v(x * 1.22, -1.3, 0.2)], &[0.13, 0.17, 0.13]),
            0.05,
        ));
        ops.push(add(
            kk(&[v(x * 0.18, -1.68, 0.1), v(x * 0.68, -1.66, -0.12), v(x * 1.22, -1.3, 0.18)], &[0.12, 0.14, 0.12]),
            0.05,
        ));
        ops.push(add(
            kk(
                &[v(0.0, -1.95, 0.72), v(x * 0.6, -1.88, 1.0), v(x * 1.3, -1.35, 0.8), v(x * 1.6, -0.9, 0.35)],
                &[0.22, 0.27, 0.23, 0.16],
            ),
            0.06,
        ));
        ops.push(add(e(v(x * 0.9, -1.2, -0.45), v(0.5, 0.45, 0.4)), 0.2));
        ops.push(add(e(v(x * 0.3, -2.0, -0.45), v(0.24, 0.3, 0.22)), 0.08));
        ops.push(add(e(v(x * 1.62, 0.15, 0.1), v(0.26, 0.45, 0.62)), 0.08));
        ops.push(add(Ring(pp(v(x * 1.72, 0.05, -0.95)), rr.0[1].unit(), 0.42 * s, cfg.r_feature(0.27)), 0.04));
        ops.push(add(
            kk(
                &[v(0.0, -2.12, -0.75), v(x * 0.6, -1.98, -0.88), v(x * 1.15, -1.6, -1.15), v(x * 1.35, -1.35, -0.95)],
                &[0.24, 0.27, 0.22, 0.17],
            ),
            0.06,
        )); // joined brows
    }
    ops.push(add(kk(&[v(0.0, -1.7, 0.75), v(0.0, -2.15, 0.05), v(0.0, -2.42, -0.4)], &[0.24, 0.3, 0.33]), 0.1));
    ops.push(add(e(v(0.0, -1.95, -1.2), v(0.45, 0.25, 0.18)), 0.05));
    // beard: tiers of ringlets, the bottom one cut square
    ops.push(add(Cuboid(pp(v(0.0, -1.35, -2.9)), v(1.35, 0.62, 1.75) * s, 0.35 * s, rr * rot(-9.0, 0.0, 0.0)), 0.3));
    ops.push(add(e(v(0.0, -0.8, -1.4), v(1.6, 1.15, 0.9)), 0.3));
    let r = cfg.pick(0.29, 0.36);
    for i in 0..5 {
        let n = cfg.choose(6, 5);
        let z = -1.62 - 0.68 * i as f64;
        for k in linspace(-1.0, 1.0, n) {
            let y = -1.95 + 0.42 * k * k - 0.05 * i as f64;
            ops.push(add(Sphere(pp(v(k * 1.3, y, z)), r * s), 0.03));
            if !cfg.fdm {
                ops.push(sub(Sphere(pp(v(k * 1.3, y - 0.3, z)), 0.1), 0.02));
            }
        }
        for x in [-1.0, 1.0] {
            ops.push(add(Sphere(pp(v(x * 1.42, -1.05 + 0.05 * i as f64, z + 0.1)), r * s), 0.03));
            if i < 2 {
                ops.push(add(Sphere(pp(v(x * (1.5 + 0.08 * i as f64), -0.75, z + 1.2 - i as f64 * 0.05)), r * s), 0.03));
            }
        }
    }
    // hair combed back into a roll at the nape
    for g in linspace(-75.0, 75.0, cfg.choose(11, 8)) {
        let a = g.to_radians();
        let (sx, cy) = (a.sin(), a.cos());
        ops.push(add(
            kk(
                &[v(1.55 * sx, 0.3 + 1.6 * cy, 1.2), v(1.75 * sx, 0.35 + 1.75 * cy, 0.0), v(1.7 * sx, 0.5 + 1.75 * cy, -1.2)],
                &[0.3, 0.34, 0.3],
            ),
            0.1,
        ));
    }
    ops.push(add(
        kk(
            &[v(-1.9, 0.6, -1.5), v(-1.2, 2.0, -1.7), v(0.0, 2.45, -1.75), v(1.2, 2.0, -1.7), v(1.9, 0.6, -1.5)],
            &[0.55, 0.8, 0.85, 0.8, 0.55],
        ),
        0.15,
    ));
    for x in linspace(-1.7, 1.7, cfg.choose(7, 5)) {
        ops.push(add(Sphere(pp(v(x, 2.95 - 0.42 * x * x, -1.75)), 0.42 * s), 0.06));
    }
    // cap of divinity: a tall cap, four pairs of horns meeting over the brow
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = pp(v(0.0, 0.25, 1.1));
                    [q0[0], q0[1], q0[2], 1.85 * s, 1.95 * s, 1.95 * s]
                },
                {
                    let q0 = pp(v(0.0, 0.3, 2.6));
                    [q0[0], q0[1], q0[2], 1.7 * s, 1.75 * s, 1.75 * s]
                },
                {
                    let q0 = pp(v(0.0, 0.35, 4.3));
                    [q0[0], q0[1], q0[2], 1.35 * s, 1.35 * s, 1.35 * s]
                },
                {
                    let q0 = pp(v(0.0, 0.4, 5.3));
                    [q0[0], q0[1], q0[2], 0.9 * s, 0.9 * s, 0.9 * s]
                },
            ],
            Some(rr * v(0.0, -1.0, 0.0)),
            14,
        )
        .cap(0.5),
        0.1,
    ));
    ops.push(add(Sphere(pp(v(0.0, 0.42, 6.1)), 0.62 * s), 0.15));
    ops.push(add(Ring(pp(v(0.0, 0.4, 5.6)), rr.0[2].unit(), 0.6 * s, cfg.r_feature(0.28)), 0.06));
    ops.push(add(Ring(pp(v(0.0, 0.22, 1.25)), rr.0[2].unit(), 1.88 * s, 0.36), 0.08));
    for lv in 0..4 {
        let (z, rad) = (1.95 + 0.86 * lv as f64, 1.88 - 0.17 * lv as f64);
        for x in [-1.0, 1.0] {
            let mut pts: Vec<V3> = Vec::new();
            for u in linspace(0.0, 1.0, 7) {
                let g = (150.0 - 136.0 * u).to_radians();
                let bul = rad + 0.12 + 0.28 * (PI * u).sin();
                pts.push(v(x * bul * g.sin(), 0.3 - bul * g.cos(), z - 0.3 * (PI * u).sin() + 0.75 * u.powi(4)));
            }
            ops.push(add(kk(&pts, &[0.3, 0.36, 0.38, 0.36, 0.33, 0.29, 0.25]), 0.05));
        }
    }
    (ops, pp(v(0.0, 0.2, 2.2))[2])
}

/// Fist closed round `axis` through c; `back`: from the axis toward the wrist.
fn hand_ops(cfg: &Cfg, c: V3, axis: V3, back: V3, wrist: V3, s: f64) -> Vec<Op> {
    let ax = axis.unit();
    let b = (back - ax * back.dot(ax)).unit();
    let n = ax.cross(b);
    let mut ops = vec![
        add(Ellipsoid(c + b * 0.55, v(0.8 * s, 0.95 * s, 1.25 * s), M3([n, b, ax])), 0.2),
        add(Cone(wrist, c + b * 0.6, 0.72, 0.75), 0.3),
    ];
    for k in 0..4 {
        let z = ax * (k as f64 - 1.5) * 0.6;
        let pts =
            vec![c + z + b * 0.5 + n * 0.8, c + z - b * 0.35 + n * 0.72, c + z - b * 0.72 - n * 0.05, c + z - b * 0.25 - n * 0.7];
        ops.push(add(cord(cfg, &pts, &[0.33, 0.35, 0.34, 0.3]), 0.05));
    }
    ops.push(add(
        cord(
            cfg,
            &[c + b * 0.5 - n * 0.8 + ax * 0.6, c - n * 0.95 + ax * 0.95, c - b * 0.6 - n * 0.5 + ax * 1.05],
            &[0.36, 0.36, 0.3],
        ),
        0.08,
    ));
    ops
}

fn bow_ops(cfg: &Cfg, h: f64) -> (Vec<Op>, V3) {
    let (nn, gg) = (NOCK + v(0.0, 0.0, h), GRIP + v(0.0, 0.0, h));
    let up = (v(0.16, 0.0, 1.0) - AIM * AIM.dot(v(0.16, 0.0, 1.0))).unit();
    let b = |u: f64, w: f64| gg + up * u + AIM * w;
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        let prof = vec![
            v(0.0, 0.0, 0.62),
            v(1.5, 0.25, 0.6),
            v(3.0, 0.35, 0.62),
            v(4.7, -0.5, 0.6),
            v(6.0, -1.9, 0.52),
            v(6.9, -2.9, 0.46),
            v(7.9, -3.0, 0.42),
            v(8.5, -2.3, 0.4),
        ];
        ops.push(add(
            cord(
                cfg,
                &prof.iter().copied().map(|V3([u, w, _])| b(s * u, w)).collect::<Vec<_>>(),
                &prof.iter().copied().map(|V3([_, _, r])| r).collect::<Vec<_>>(),
            ),
            0.08,
        ));
        for (u, w, t) in [(1.75, 0.27, 0.62), (2.2, 0.32, 0.62), (4.5, -0.38, 0.62), (6.5, -2.5, 0.5)] {
            // sinew bindings
            ops.push(add(
                Ring(b(s * u, w), (up * s - AIM * (if u < 3.0 { 0.0 } else { 0.9 })).unit(), t, cfg.r_feature(0.27)),
                0.05,
            ));
        }
        ops.push(add(Cone(b(s * 7.4, -3.2), nn, cfg.pick(0.3, 0.52), cfg.pick(0.3, 0.52)), 0.03));
        ops.push(add(Sphere(b(s * 7.4, -3.1), 0.6), 0.08));
    }
    // arrow, resting on the grip
    ops.push(add(Cone(nn - AIM * 0.5, gg + AIM * 2.0, cfg.pick(0.34, 0.52), cfg.pick(0.34, 0.52)), 0.03));
    let ti = gg + AIM * 2.0;
    let (u, vv, _) = frame(AIM, UP);
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = ti - AIM * 0.3;
                    [q0[0], q0[1], q0[2], 0.4, 0.5, 0.5]
                },
                {
                    let q0 = ti + AIM * 0.7;
                    [q0[0], q0[1], q0[2], 0.42, 0.95, 0.95]
                },
                {
                    let q0 = ti + AIM * 2.2;
                    [q0[0], q0[1], q0[2], cfg.r_feature(0.28), cfg.r_feature(0.28), cfg.r_feature(0.28)]
                },
            ],
            Some(up),
            14,
        )
        .blade(0.0),
        0.05,
    ));
    for k in 0..3 {
        let g = 2.0 * PI * k as f64 / 3.0 + 0.5;
        let w = u * g.cos() + vv * g.sin();
        let q = nn + AIM * 1.7;
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = q - AIM * 0.9 + w * 0.5;
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.5, 0.5]
                    },
                    {
                        let q0 = q + w * 0.5;
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.55, 0.55]
                    },
                    {
                        let q0 = q + AIM * 1.2 + w * 0.25;
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.25, 0.25]
                    },
                ],
                Some(w),
                14,
            )
            .blade(0.0),
            0.04,
        ));
    }
    (ops, up)
}

/// Returns (body masses, details).
fn archer_ops(cfg: &Cfg, hh: f64) -> (Vec<Op>, Vec<Op>, f64) {
    let (mut body, p, _) = torso_ops(cfg, hh);
    let mut fine = quiver_ops(cfg, &p);
    let (nn, g) = (NOCK + v(0.0, 0.0, hh), GRIP + v(0.0, 0.0, hh));
    let (bow, up) = bow_ops(cfg, hh);
    let (shl, shr) = (p(v(4.5, 0.1, 2.0)), p(v(-4.4, 0.4, 2.1)));
    let wrl = g - AIM * 1.7 + v(0.25, 0.0, -0.15);
    let ell = (shl + wrl) / 2.0 + v(0.45, 0.0, -0.55);
    let wrr = nn - AIM * 1.35 + v(-0.35, 0.0, 0.0);
    let m = (shr + wrr) / 2.0;
    let d = wrr - shr;
    let o = v(-1.0, 0.25, 0.12);
    let o = (o - d * o.dot(d) / d.dot(d)).unit();
    let elr = m + o * 1.0_f64.max(5.3_f64.powi(2) - d.dot(d) / 4.0).sqrt();
    body.extend({
        let mut all: Vec<Op> = arm(cfg, shl, ell, wrl, 1.0);
        all.extend(arm(cfg, shr, elr, wrr, 1.25));
        all
    });
    fine.extend({
        let mut all: Vec<Op> = bracelets(cfg, shl, ell, wrl);
        all.extend(bracelets(cfg, shr, elr, wrr));
        all
    });
    fine.extend({
        let mut all: Vec<Op> = bow;
        all.extend(hand_ops(cfg, g, up, -AIM, wrl, 1.0));
        all
    });
    // drawing hand: fingers hooked round the string at the nock
    let side = AIM.cross(up).unit();
    fine.push(add(Ellipsoid(nn - AIM * 0.75 - side * 0.15, v(0.75, 1.0, 1.1), M3([side, AIM, up])), 0.2));
    fine.push(add(Cone(wrr, nn - AIM * 0.8, 0.72, 0.72), 0.3));
    for k in [-1.05, -0.4, 0.45, 1.05] {
        let q = nn + up * k * 0.85;
        fine.push(add(
            cord(
                cfg,
                &[
                    q - AIM * 0.7 - side * 0.7,
                    q + AIM * 0.25 - side * 0.65,
                    q + AIM * 0.45 + side * 0.05,
                    q - AIM * 0.15 + side * 0.4,
                ],
                &[0.34, 0.34, 0.33, 0.3],
            ),
            0.05,
        ));
    }
    let (h, top) = head_ops(cfg, hh);
    (
        body,
        {
            let mut all: Vec<Op> = kilt_ops(cfg, hh);
            all.extend(h);
            all.extend(fine);
            all
        },
        top,
    )
}

/// Boundary stone: rounded top, star, moon and sun over ruled lines of cuneiform, on both faces.
fn stele_ops(cfg: &Cfg, c: V3, yaw: f64) -> Vec<Op> {
    let m = rot(0.0, 0.0, yaw);
    let p = |q: V3| c + m * q;
    let (w, t) = (3.0, 1.35);
    let mut ops = vec![
        add(Rough::new(Cuboid(p(v(0.0, 0.0, 5.4)), v(w, t, 5.8), 0.45, m), 1.4, 0.12, 9), 0.0),
        add(Rough::new(Ellipsoid(p(v(0.0, 0.0, 10.6)), v(w, t, 2.9), m), 1.4, 0.12, 9), 0.25),
        add(rock(p(v(0.0, 0.0, 0.2)), v(4.2, 2.6, 1.6), 31), 0.2),
    ];
    let mut rng = Rng::new(4);
    for f in [-1.0, 1.0] {
        let y = f * (t + 0.02);
        let nrm = m * v(0.0, f, 0.0);
        for zc in [8.3, 5.6] {
            // register lines
            ops.push(add(Cone(p(v(-w + 0.4, y, zc)), p(v(w - 0.4, y, zc)), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        }
        // star of Ishtar, crescent of Sin, sun of Shamash
        let y1 = f * (t - 0.1);
        for k in 0..8 {
            let a = PI * k as f64 / 4.0;
            ops.push(add(
                Cone(
                    p(v(0.0, y1, 11.9)),
                    p(v(0.95 * a.sin(), y1, 11.9 + 0.95 * a.cos())),
                    cfg.pick(0.36, 0.42),
                    cfg.r_feature(0.28),
                ),
                0.03,
            ));
        }
        ops.push(add(
            cord(
                cfg,
                &linspace(-1.9, 1.9, 7)
                    .map(|a| p(v(-1.6 + 0.95 * a.sin(), y1 + f * 0.1, 10.1 - 0.95 * a.cos())))
                    .collect::<Vec<_>>(),
                &[0.28, 0.36, 0.42, 0.45, 0.42, 0.36, 0.28],
            ),
            0.04,
        ));
        ops.push(add(Ring(p(v(1.5, y, 9.9)), nrm.unit(), 0.95, cfg.r_feature(0.28)), 0.04));
        ops.push(add(Sphere(p(v(1.5, y1, 9.9)), 0.5), 0.03));
        for k in 0..4 {
            let a = PI * k as f64 / 2.0;
            ops.push(add(Cone(p(v(1.5, y, 9.9)), p(v(1.5 + 0.9 * a.sin(), y, 9.9 + 0.9 * a.cos())), 0.3, 0.3), 0.03));
        }
        // middle register: altar with the spade of Marduk, and the stylus of Nabu
        for x in [-1.45, 1.45] {
            ops.push(add(Cuboid(p(v(x, y, 6.35)), v(0.85, 0.3, 0.45), 0.08, m), 0.03));
            ops.push(add(Cone(p(v(x, y, 6.6)), p(v(x, y, 7.8)), cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.03));
        }
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = p(v(-1.45, y, 7.2));
                        [q0[0], q0[1], q0[2], 0.3, 0.3, 0.3]
                    },
                    {
                        let q0 = p(v(-1.45, y, 7.8));
                        [q0[0], q0[1], q0[2], 0.3, 0.6, 0.6]
                    },
                ],
                Some(m.0[0]),
                14,
            )
            .blade(0.0),
            0.03,
        ));
        ops.push(add(Cuboid(p(v(1.45, y, 7.6)), v(0.7, 0.3, 0.25), 0.08, m), 0.03));
        for zc in [4.7, 3.7, 2.7] {
            // wedges
            let mut x = -w + 0.75;
            while x < w - 0.6 {
                let tilt: f64 = rng.choice(&[0.0, 0.0, 0.9]);
                let (dx, dz) = (0.55 * tilt.sin(), 0.55 * tilt.cos());
                ops.push(sub(
                    Cone(p(v(x, y, zc + dz * 0.6)), p(v(x + dx, y + f * 0.12, zc - dz * 0.6)), cfg.pick(0.26, 0.32), 0.1),
                    0.02,
                ));
                x += cfg.pick(0.72, 0.95);
            }
        }
    }
    ops.push(sub(rock(p(v(3.5, 0.0, 12.3)), v(1.5, 2.6, 1.6), 5), 0.1)); // broken corner
    ops
}

/// Fallen cedar gatepost bound in bronze, snapped at the near end.
fn post_ops(a: V3, b: V3) -> Vec<Op> {
    let d = (b - a).unit();
    let (u, vv, _) = frame(d, UP);
    let l = (b - a).len();
    let r: f64 = 1.45;
    let wood = move |p: V3| {
        let q = vec![p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let s = (0..3).map(|k| q[k] * d[k]).sum::<f64>();
        let (x, y) = ((0..3).map(|k| q[k] * u[k]).sum::<f64>(), (0..3).map(|k| q[k] * vv[k]).sum::<f64>());
        let th = y.atan2(x);
        let rr = (x * x + y * y).sqrt();
        let frac = 0.9
            * (modulo(th * 9.0 / (2.0 * PI) + 0.5, 1.0) * 2.0 - 1.0).abs()
            * (0.8 + 0.3 * (2.0 * th).sin())
            * (rr / 0.8).clamp(0.0, 1.0);
        (rr - r - 0.09 * (9.0 * th + 0.5 * (s * 0.9).sin()).sin()).max(((frac * 1.8 - s) * 0.5).max(s - l))
    };
    let (lo, hi) = (a.min(b) - V3::splat(r) - V3::splat(0.2), a.max(b) + V3::splat(r) + V3::splat(0.2));
    let mut ops = vec![add(Func(wood, lo, hi), 0.0), add(Sphere(b, 0.9), 0.2)];
    for (s, w) in [(0.36, 1.0), (0.82, 0.8)] {
        let q = a + d * l * s;
        ops.push(add(Drum::new(q - d * w, q + d * w, r + 0.22, r + 0.22), 0.05));
        ops.extend([-1.0, 1.0].into_iter().map(|e| add(Ring(q + d * w * e, d.unit(), r + 0.2, 0.3), 0.05)));
        for k in 0..8 {
            let g = 2.0 * PI * k as f64 / 8.0;
            ops.push(add(Sphere(q + (u * g.cos() + vv * g.sin()) * (r + 0.2), 0.42), 0.04));
        }
    }
    ops
}

/// Skeleton on its back under the forelegs, round shield beside it with an arrow standing in the boards.
fn victim_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let z = |q: V3| v(q[0], q[1], q[2] + h);
    let mut ops: Vec<Op> = Vec::new();
    // skull, thrown back, jaw open
    let (c, rr) = (z(v(-6.6, -20.0, 1.5)), rot(-48.0, 0.0, 24.0));
    let p = |q: V3| c + rr * q;
    let ee = |q: V3, rad: V3| Ellipsoid(p(q), rad, rr);
    ops.push(add(ee(v(0.0, 0.2, 0.4), v(1.35, 1.6, 1.4)), 0.0));
    ops.push(add(ee(v(0.0, -0.9, -0.5), v(0.9, 0.75, 0.8)), 0.25));
    ops.push(add(
        cord(
            cfg,
            &[p(v(-1.1, 0.0, -0.9)), p(v(-0.6, -1.1, -1.9)), p(v(0.6, -1.1, -1.9)), p(v(1.1, 0.0, -0.9))],
            &[0.34, 0.4, 0.4, 0.34],
        ),
        0.1,
    ));
    for s in [-1.0, 1.0] {
        ops.push(sub(ee(v(s * 0.55, -1.5, 0.1), v(0.42, 0.55, 0.42)), 0.06));
        ops.push(add(ee(v(s * 1.0, -0.85, -0.3), v(0.35, 0.6, 0.25)), 0.12));
    }
    ops.push(sub(ee(v(0.0, -1.7, -0.45), v(0.22, 0.4, 0.3)), 0.04));
    // spine, ribs, arm bones
    let sp = vec![z(v(-5.6, -18.4, 0.7)), z(v(-4.4, -16.4, 0.9)), z(v(-3.0, -14.2, 1.0)), z(v(-1.8, -12.0, 0.8))];
    ops.push(add(cord(cfg, &sp, &vec![0.55; 4]), 0.1));
    let d = (sp[2] - sp[0]).unit();
    let n = v(-d[1], d[0], 0.0);
    for i in 0..5 {
        let q = sp[0] + d * (1.0 + 1.05 * i as f64) + v(0.0, 0.0, 0.25);
        let w = 1.9 - 0.12 * (i as f64 - 2.0).abs();
        for s in [-1.0, 1.0] {
            if i == 3 && s > 0.0 {
                continue; // broken away
            }
            ops.push(add(
                cord(
                    cfg,
                    &[
                        q,
                        q + n * s * w * 0.75 + v(0.0, 0.0, 0.45),
                        q + n * s * w - d * 0.1 + v(0.0, 0.0, 1.3),
                        q + n * s * w * 0.62 - d * 0.35 + v(0.0, 0.0, 2.0),
                    ],
                    &[cfg.r_haft(0.45), cfg.r_haft(0.45), cfg.r_haft(0.42), cfg.r_haft(0.42)],
                ),
                0.08,
            ));
        }
    }
    for (mut a, mut b) in [
        (v(-8.4, -16.0, 0.7), v(-9.6, -12.2, 0.55)),
        (v(-3.2, -18.6, 0.6), v(0.4, -19.9, 0.55)),
        (v(-0.4, -11.6, 0.6), v(2.6, -9.4, 0.5)),
    ] {
        (a, b) = (z(a), z(b));
        let e = (b - a).unit();
        let m = v(-e[1], e[0], 0.0);
        ops.push(add(Cone(a, b, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.0));
        ops.extend(
            {
                let mut list = Vec::new();
                for q in [a, b] {
                    for s in [-1.0, 1.0] {
                        list.push(add(Sphere(q + m * s * 0.36, 0.55), 0.1));
                    }
                }
                list
            }
            .into_iter(),
        );
    }
    // shield: bronze-faced, ringed, tipped on a stone
    let (c, ax) = (z(v(5.0, -17.6, 1.7)), v(0.12, -0.42, 1.0).unit());
    let mm = place::frame(ax, UP);
    let ss = |q: V3| c + mm * q;
    let (c0, c1) = (ss(v(0.0, 0.0, -8.6)), ss(v(0.0, 0.0, -2.4)));
    let dome = Func(
        move |pt: V3| {
            (((pt[0] - c0[0]).powi(2) + (pt[1] - c0[1]).powi(2) + (pt[2] - c0[2]).powi(2)).sqrt() - 9.3)
                .max(-((pt[0] - c1[0]) * ax[0] + (pt[1] - c1[1]) * ax[1] + (pt[2] - c1[2]) * ax[2]))
        },
        c - V3::splat(5.6),
        c + V3::splat(5.6),
    );
    let cyl = Drum::new(ss(v(0.0, 0.0, -2.4)), ss(v(0.0, 0.0, 1.4)), 3.7, 3.7);
    ops.push(add(Func(move |pt: V3| dome.at(pt).max(cyl.at(pt)), c - V3::splat(5.0), c + V3::splat(5.0)), 0.05));
    let zr = |r: f64| (9.3_f64.powi(2) - r * r).sqrt() - 8.6;
    ops.extend(
        [(3.55, 0.42), (2.3, cfg.pick(0.3, 0.34))]
            .into_iter()
            .map(|(r, q)| add(Ring(ss(v(0.0, 0.0, zr(r) - 0.05)), ax.unit(), r, q), 0.05)),
    );
    ops.push(add(Sphere(ss(v(0.0, 0.0, 0.6)), 0.85), 0.1));
    ops.extend(
        common::arange(0.0, 9.0, 1.0)
            .map(|t| t * 2.0 * PI / 9.0)
            .map(|g| add(Sphere(ss(v(2.95 * g.cos(), 2.95 * g.sin(), zr(2.95))), 0.42), 0.04)),
    );
    // the arrow in it
    let (q, e) = (ss(v(1.4, 0.9, 0.4)), v(0.1, 0.5, 1.0).unit());
    ops.push(add(Cone(q, q + e * 5.4, cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.08));
    for k in 0..3 {
        let g = 2.0 * PI * k as f64 / 3.0;
        let (uu, vv, _) = frame(e, UP);
        let w = uu * g.cos() + vv * g.sin();
        let t = q + e * 4.6;
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = t - e * 0.8 + w * 0.25;
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.25, 0.25]
                    },
                    {
                        let q0 = t + w * 0.45;
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.55, 0.55]
                    },
                    {
                        let q0 = t + e * 0.9 + w * 0.5;
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.45, 0.45]
                    },
                ],
                Some(w),
                14,
            )
            .blade(0.0),
            0.04,
        ));
    }
    ops
}

fn ground_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let z = |q: V3| v(q[0], q[1], q[2] + h);
    let mut ops = vec![
        add(rock(z(v(-12.6, -14.3, 1.2)), v(4.4, 3.9, 3.7), 21), 0.0),
        add(rock(z(v(14.0, -12.0, 1.8)), v(4.2, 4.3, 4.5), 22), 0.0),
        add(rock(z(v(11.4, -16.9, 0.4)), v(2.4, 2.0, 1.7), 23), 0.1),
        add(rock(z(v(-17.6, -11.4, 0.4)), v(2.0, 2.6, 1.8), 24), 0.1),
        add(rock(z(v(4.4, -13.9, 0.3)), v(2.0, 1.8, 1.4), 25), 0.1),
        add(rock(z(v(21.2, 1.6, 0.1)), v(1.4, 1.6, 1.1), 26), 0.1),
        add(rock(z(v(-21.0, -0.8, 0.1)), v(1.3, 1.6, 1.0), 27), 0.1),
        add(rock(z(v(5.6, 21.0, 0.2)), v(2.0, 1.6, 1.3), 28), 0.1),
        add(rock(z(v(-5.0, 21.6, 0.1)), v(1.4, 1.2, 1.0), 29), 0.1),
    ];
    ops.extend(stele_ops(cfg, z(v(-10.2, 17.6, 0.0)), -24.0));
    ops.extend(post_ops(z(v(5.2, 13.2, 1.5)), z(v(16.8, 10.0, 1.5))));
    {
        let mut all: Vec<Op> = ops;
        all.extend(victim_ops(cfg, h));
        all
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5353;
    let mut st = State::default();
    let d = DIAM;
    let (_, h, _) = base_dims(d);
    let (lo, hi) = (v(-24.4, -24.4, h - 0.9), v(24.4, 24.4, h + 37.5));
    let mut f = Field::new(lo, hi, cfg.vox(0.125));
    f.apply_ops(&ground_ops(cfg, h));
    let mut g = Field::new(lo, hi, f.h);
    g.apply_ops(&scorpion_ops(cfg, h));
    f.merge(&g);
    let (body, fine, top) = archer_ops(cfg, h);
    let mut g = Field::new(lo, hi, f.h);
    g.apply_ops(&body);
    g.apply_ops(&fine);
    f.merge(&g);
    f.map(|p, dist| dist.max(h - 0.6 - p[2]));
    f.map(|p, dist| dist.max((p[0].powi(2) + p[1].powi(2)).sqrt() - 23.8));
    f.fill_voids();
    st.top = top - h;
    let mut m = f.to_solid()?;
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01);
    }
    let base = textured_base(d, Style::Rocky, seed, cfg)?;
    let out = no_specks(&base.union(&m), 400)?;
    let parts = common::largest(out);
    figure(parts, &[("top", st.top)])
}
