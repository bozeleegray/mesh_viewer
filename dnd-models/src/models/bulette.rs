//! Bulette, Large, 50 mm base: the "land shark" breaching through a halfling's kitchen garden.
use crate::bases::base_dims;
use crate::bases::{Style, heightfield};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::Sites;
use crate::kits::common::{arange, arclen};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::bounds;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const YAW: f64 = 7.0;
const HINGE: V3 = v(-0.6, -0.6, 19.6);
static HF: LazyLock<Local> = LazyLock::new(|| Local { c: HINGE, r: rot(0.0, 0.0, YAW), s: 1.0 });
static UJ: LazyLock<Local> = LazyLock::new(|| Local { c: HINGE, r: rot(0.0, 0.0, YAW) * rot(-31.0, 5.0, 0.0), s: 1.0 });
static LJ: LazyLock<Local> = LazyLock::new(|| Local { c: HINGE, r: rot(0.0, 0.0, YAW) * rot(27.0, 3.0, 0.0), s: 1.0 });
const SPINE: [V3; 5] = [v(-0.4, -1.5, 21.0), v(0.4, 3.0, 17.2), v(1.6, 7.2, 11.2), v(2.4, 9.8, 4.6), v(2.8, 11.2, -3.0)];
const CRATER: V3 = v(2.3, 8.2, 0.0);
const Y: [f64; 8] = [-15.2, -14.6, -13.0, -10.0, -6.0, -1.0, 4.0, 7.0];
const WU: [f64; 8] = [1.0, 2.3, 3.7, 5.2, 6.5, 7.5, 7.9, 7.4];
const HU: [f64; 8] = [1.2, 2.3, 3.5, 4.7, 5.9, 7.0, 7.4, 7.0];
const WL: [f64; 8] = [0.8, 2.0, 3.3, 4.8, 6.0, 6.8, 7.0, 6.6];
const HL: [f64; 8] = [0.9, 1.7, 2.4, 3.1, 3.9, 4.8, 5.6, 5.8];
/// The solid `inner`, given in the frame of `ll` (scale 1), inside the local box lo..hi.
fn in_part(ll: &Local, inner: impl Fn(V3) -> f64 + Sync + Send + 'static, lo: V3, hi: V3) -> impl Prim {
    let corner = |i: usize| ll.p(V3([0, 1, 2].map(|k| if i >> k & 1 == 0 { lo[k] } else { hi[k] })));
    let (lo, hi) = bounds((0..8).map(|i| (corner(i), corner(i))));
    let (r, o) = (ll.r, ll.c);
    Func(move |p: V3| inner(r.inv(p - o)), lo, hi)
}

/// Overlapping scutes: length of a row and width of a scute in mm, how high they stand, their keel, and the grain of their horn.
#[derive(Clone, Copy)]
struct Scutes {
    row: f64,
    width: f64,
    amp: f64,
    keel: f64,
    seed: f64,
    chips: f64,
    line: f64,
}

impl Scutes {
    fn new(cfg: &Cfg, row: f64, width: f64, amp: f64, keel: f64, seed: u64) -> Scutes {
        Scutes { row, width, amp, keel, seed: seed as f64, chips: cfg.pick(0.045, 0.0), line: cfg.pick(0.1, 0.0) }
    }

    /// Their height. u: coordinate along the rows (one row per unit, rear edge toward +u), c: coordinate across (one scute per
    /// unit). Each scute rises to a pointed rear edge that lies over the next row.
    fn at(&self, u: f64, c: f64) -> f64 {
        let mut out = 0.0_f64;
        for j in [u.floor() - 1.0, u.floor()] {
            let q = c + 0.5 * modulo(j, 2.0);
            let i = q.floor();
            let e = (q - i - 0.5).abs() * 2.0; // 0 on the keel, 1 at the seam
            let r = ((i * 12.9898 + j * 78.233 + self.seed).sin() * 43758.5453).abs().fract();
            let t = u - j;
            let end = 1.32 - 0.42 * e.powf(2.2) + 0.1 * (r - 0.5);
            let chip = self.chips * (13.0 * q + 9.0 * r).sin() * (7.0 * q + 4.0 * r).sin();
            let mut h = self.amp * (0.12 + 0.88 * (t / 1.2).clamp(0.0, 1.0).powf(0.8)) * (0.84 + 0.3 * r);
            h += self.keel * self.amp * (1.0 - e * 1.5).clamp(0.0, 1.0) * (t * 1.4 - 0.1).clamp(0.0, 1.0);
            h -= self.line * (1.0 - (end - t - 0.2).abs() * self.row / 0.16).clamp(0.0, 1.0); // line inside the rim
            let edge = ((end + chip - t) * self.row).min((1.0 - e) * self.width * 0.5 - 0.02);
            out = out.max(h * smoothstep(0.0, 0.42, edge));
        }
        out
    }
}

/// Section of an armored tube: places along it (0..1), and half width, height over and depth under the axis there.
struct Section<'a> {
    ts: &'a [f64],
    w: &'a [f64],
    up: &'a [f64],
    down: &'a [f64],
}

/// Tube along the points ctrl, covered in n scutes a turn, in rows of length `row` and `amp` high. belly: angle (degrees from
/// the dorsal line) beyond which the hide is bare and folded.
#[allow(clippy::too_many_arguments)]
fn armor(
    cfg: &Cfg,
    ctrl: &[V3],
    sec: Section,
    dorsal: V3,
    row: f64,
    n: f64,
    amp: f64,
    seed: u64,
    belly: Option<f64>,
    start: f64,
) -> (impl Prim, Cubic) {
    let u = arclen(ctrl);
    let line = Cubic::new(&u.iter().map(|x| x / u[u.len() - 1]).collect::<Vec<_>>(), ctrl);
    let tt = linspace(0.0, 1.0, 500).collect::<Vec<_>>();
    let cc = tt.iter().map(|&t| line.at(t)).collect::<Vec<_>>();
    let s = arclen(&cc);
    // at each sample: frame (side, back, along), and half width, height and depth
    let place = |&t: &f64| {
        let d = line.slope(t).unit();
        let n = (dorsal - d * d.dot(dorsal)).unit();
        (M3([d.cross(n), n, d]), V3([sec.w, sec.up, sec.down].map(|q| interp(t, sec.ts, q))))
    };
    let at = tt.iter().map(place).collect::<Vec<_>>();
    let tree = Sites::new(cc.clone(), 1.5);
    let rmax = [sec.w, sec.up, sec.down].concat().into_iter().fold(0.0, f64::max) + 2.0 * amp + 0.6;
    let noise = Noise3::new(1.1, seed);
    let grain = cfg.pick(0.05, 0.0);
    let scutes = Scutes::new(cfg, row, 2.0 * PI * (sec.w.iter().sum::<f64>() / sec.w.len() as f64) / n, amp, 0.5, seed);
    let (lo, hi) = bounds(cc.iter().map(|c| (*c, *c)));
    let hide = move |q: V3| {
        let [(i, dist)] = tree.nearest::<1>(q, rmax + 1.5);
        if dist >= rmax + 1.5 {
            return 3.0;
        }
        let (m, V3([w, up, down])) = at[i];
        let V3([a, b, g]) = m.inv(q - cc[i]);
        let h = if b > 0.0 { up } else { down };
        let d = ((a / w).hypot(b / h) - 1.0) * w.min(h);
        let th = (a / w).atan2(b / h);
        let ss = s[i] + g.clamp(-0.2, 0.2) + start;
        let mut rel = scutes.at(ss / row, th * n / (2.0 * PI) + 0.5);
        if let Some(belly) = belly {
            let m = ((th.abs().to_degrees() - belly) / 9.0 + 0.5).clamp(0.0, 1.0);
            let fold = 0.55 * (PI * ss / 1.75 + 0.35 * (3.0 * th).sin()).sin().abs().powf(0.6) - 0.1;
            rel = rel * (1.0 - m) + fold * m;
        }
        if grain > 0.0 {
            rel += grain * noise.at(q);
        }
        (d - rel).max(g.abs() - 0.35) * 0.75 // flat ends
    };
    (Func(hide, lo - V3::splat(rmax), hi + V3::splat(rmax)), line)
}

/// Half of the snout, in the frame of its jaw: half widths and heights at the stations `Y`, horn in front of y0 and scutes behind.
#[allow(clippy::too_many_arguments)]
fn dome(
    cfg: &Cfg,
    ws: [f64; 8],
    hs: [f64; 8],
    sgn: f64,
    amp: f64,
    n: f64,
    row: f64,
    y0: f64,
    seed: u64,
) -> impl Fn(V3) -> f64 + Sync + Send + 'static {
    let sharp = 2.35_f64;
    let scutes = Scutes::new(cfg, row, 2.0 * PI * 6.0 / n, amp, 0.45, seed);
    let (pits, lumps) = (Noise3::new(0.55, seed), Noise3::new(1.9, seed + 1));
    let rough = cfg.pick(1.0, 0.0);
    move |p: V3| {
        let z = p[2] * sgn;
        let (w, h) = (interp(p[1], &Y, &ws), interp(p[1], &Y, &hs));
        let (a, b) = (p[0].abs() / w, z.max(0.0) / h);
        let d = ((a.powf(sharp) + b.powf(sharp)).powf(1.0 / sharp) - 1.0) * w.min(h);
        let th = (p[0] / w).atan2(z.max(0.0) / h + 1e-06);
        let g = ((p[1] - y0) / 0.8).clamp(0.0, 1.0);
        let rel = scutes.at((p[1] - y0) / row, th * n / (2.0 * PI) + 0.5);
        let rel = rel * g * ((z - 0.4) / 0.8).clamp(0.0, 1.0);
        let d = d - rel - 0.14 * lumps.at(v(p[0], p[1], z)) + rough * 0.13 * (pits.at(v(p[0], p[1], z)) - 0.25).clamp(0.0, 1.0);
        // growth lines of the horn
        let d =
            d + rough * (1.0 - g) * 0.12 * (1.0 - (modulo(p[1] + 0.05 * p[0] * p[0], 1.1) - 0.55).abs() / 0.2).clamp(0.0, 1.0);
        let d = smax(d, -z - 0.7, 0.5);
        smax(d, Y[0] + 0.1 - p[1], 0.8).max(p[1] - Y[Y.len() - 1]) * 0.75
    }
}

fn jaws(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(HF.ell(v(0.0, 3.4, 0.3), v(6.9, 4.6, 6.0), M3::ID), 0.3);
    f.add(
        in_part(&LJ, dome(cfg, WL, HL, -1.0, cfg.pick(0.75, 0.8), 9.0, 3.6, -11.8, 7), v(-9.0, -16.0, -8.0), v(9.0, 7.2, 1.0)),
        0.35,
    );
    f.add(
        in_part(&UJ, dome(cfg, WU, HU, 1.0, cfg.pick(1.0, 1.0), 9.0, 4.0, -10.6, 3), v(-10.0, -16.0, -1.0), v(10.0, 7.2, 10.0)),
        0.35,
    );
    // mouth
    f.sub(UJ.ell(v(0.0, -6.6, -0.6), v(4.9, 7.4, cfg.pick(2.7, 2.3)), M3::ID), 0.5);
    f.sub(LJ.ell(v(0.0, -6.4, 0.5), v(4.6, 7.3, cfg.pick(2.3, 2.1)), M3::ID), 0.5);
    f.sub(HF.ell(v(0.0, -2.0, 0.0), v(4.7, 4.2, 3.6), M3::ID), 0.8);
    f.sub(HF.ell(v(0.0, 1.4, -0.4), v(2.6, 2.6, 2.2), M3::ID), 0.6); // gullet
    for y in arange(-11.6, -4.6, 1.3).collect::<Vec<_>>() {
        // ribbed palate
        let w = interp(y, &Y, &WU) * 0.62;
        let pp = linspace(-1.0, 1.0, 7)
            .map(|t| {
                UJ.p(v(
                    w * t,
                    y + 0.9 * t.abs(),
                    2.7 * (1.0 - ((y + 0.9 * t.abs() + 6.6) / 7.4).powi(2) - (w * t / 4.9).powi(2)).max(0.0).sqrt() - 0.5,
                ))
            })
            .collect::<Vec<_>>();
        f.add(limb(&pp, &vec![cfg.pick(0.36, 0.5); 3], 3), 0.25);
    }
    f.add(
        limb(
            &[v(0.0, 1.0, -0.6), v(0.2, -4.0, -0.9), v(-0.3, -8.0, -1.0), v(-0.6, -11.0, -0.3)]
                .into_iter()
                .map(|q| LJ.p(q))
                .collect::<Vec<_>>(),
            &[2.0, 2.3, 2.1, 1.3],
            8,
        ),
        0.4,
    );
    f.sub(
        limb(
            &[v(0.0, -1.0, 1.55), v(0.2, -4.0, 1.5), v(-0.3, -8.0, 1.2), v(-0.6, -10.5, 1.1)]
                .into_iter()
                .map(|q| LJ.p(q))
                .collect::<Vec<_>>(),
            &vec![0.32; 4],
            6,
        ),
        0.35,
    );
    // cheeks: hide stretched between the jaws, and the armoured joint
    for s in [-1.0, 1.0] {
        for (y0, y1, r) in [(-1.6, 0.2, 0.95), (-3.4, -1.0, 0.75)] {
            f.add(
                limb(
                    &[UJ.p(v(s * 6.0, y0 - 1.0, 0.2)), HF.p(v(s * 5.9, y1, 0.0)), LJ.p(v(s * 5.5, y0 - 1.0, -0.2))],
                    &[r + 0.25, r, r + 0.25],
                    7,
                ),
                0.8,
            );
        }
        let c = HF.p(v(s * 7.3, 1.6, 0.0));
        let ax = HF.r * v(s, -0.1, 0.05);
        f.add(Ellipsoid(c, v(2.6, 2.6, 1.5), axes(ax, SKEW)), 0.25);
        f.add(Ring(c + ax * 1.0, ax.unit(), 1.45, cfg.pick(0.36, 0.5)), 0.12);
        f.add(Sphere(c + ax * 1.0, 0.85), 0.12);
    }
    // beak: horn hooks down over the lower lip, and a chin plate under it
    f.add(
        limb(
            &[v(0.0, -11.0, 3.6), v(0.0, -13.4, 2.7), v(0.0, -15.1, 0.9), v(0.0, -15.3, -1.5)]
                .into_iter()
                .map(|q| UJ.p(q))
                .collect::<Vec<_>>(),
            &[1.5, 1.7, 1.5, 0.45],
            8,
        ),
        0.7,
    );
    f.add(
        limb(
            &[v(0.0, -11.5, -2.4), v(0.0, -13.9, -1.6), v(0.0, -15.0, 0.1), v(0.0, -14.8, 1.4)]
                .into_iter()
                .map(|q| LJ.p(q))
                .collect::<Vec<_>>(),
            &[1.4, 1.5, 1.2, 0.45],
            8,
        ),
        0.6,
    );
    for s in [-1.0, 1.0] {
        // horny lips
        for (ll, ww, z) in [(&UJ, WU, -0.2), (&LJ, WL, 0.2)] {
            let pp = linspace(-14.2, -2.0, 9).map(|y| ll.p(v(s * (interp(y, &Y, &ww) - 0.35), y, z))).collect::<Vec<_>>();
            f.add(limb(&pp, &vec![0.62; 3], 4), 0.25);
        }
    }
    // teeth
    let m = cfg.choose(9, 7);
    for s in [-1.0, 1.0] {
        for (ll, ww, d, big) in [(&UJ, WU, -1.0, [1, 4]), (&LJ, WL, 1.0, [0, 3])] {
            for i in 0..m {
                let y = -13.3 + 10.6 * (i as f64 + (if d < 0.0 { 0.0 } else { 0.45 })) / m as f64;
                let w = interp(y, &Y, &ww) - 1.05;
                let long = if big.contains(&i) { 2.7 } else { 1.75 + 0.35 * rng.uniform(-1.0, 1.0) }
                    * (1.0 - 0.35 * i as f64 / m as f64);
                let p = ll.p(v(s * w, y, -d * 0.4));
                let q = ll.p(v(s * (w - 0.15), y + rng.uniform(-0.15, 0.3), d * long));
                f.add(Cone(p, q, cfg.pick(0.74, 0.85), cfg.pick(0.2, 0.42)), 0.1);
            }
        }
    }
    // eyes, brows, nostrils
    for s in [-1.0, 1.0] {
        let e = UJ.p(v(s * 5.55, -7.0, 3.1));
        let o = UJ.r * v(s * 0.86, -0.42, 0.3).unit();
        f.sub(Ellipsoid(e + o * 0.5, v(1.75, 1.2, 1.2), UJ.r * rot(0.0, 0.0, s * 62.0)), 0.3);
        f.add(Sphere(e - o * 0.35, 1.05), 0.05);
        if !cfg.fdm {
            let up = UJ.r * v(0.0, 0.25, 1.0);
            f.sub(Cone(e + o * 0.72 - up * 0.45, e + o * 0.72 + up * 0.45, 0.16, 0.16), 0.03);
        }
        f.add(
            limb(
                &[v(s * 3.9, -10.1, 3.4), v(s * 5.3, -8.5, 4.35), v(s * 6.4, -6.2, 4.9), v(s * 7.3, -3.4, 5.4)]
                    .into_iter()
                    .map(|q| UJ.p(q))
                    .collect::<Vec<_>>(),
                &[0.6, 0.95, 1.05, 0.5],
                7,
            ),
            0.18,
        );
        f.add(
            limb(
                &[v(s * 4.9, -9.0, 2.2), v(s * 6.0, -7.0, 1.75), v(s * 6.7, -5.0, 2.4)]
                    .into_iter()
                    .map(|q| UJ.p(q))
                    .collect::<Vec<_>>(),
                &[0.5, 0.6, 0.5],
                5,
            ),
            0.2,
        );
        f.sub(UJ.ell(v(s * 1.75, -13.3, 3.0), v(0.45, 0.85, 0.7), rot(20.0, 0.0, s * 30.0)), 0.15);
    }
}

fn body(cfg: &Cfg, f: &mut Field) -> Cubic {
    let (b, ss) = armor(
        cfg,
        &SPINE,
        Section {
            ts: &[0.0, 0.25, 0.55, 1.0],
            w: &[7.6, 9.0, 10.0, 10.2],
            up: &[6.9, 8.2, 9.2, 9.6],
            down: &[6.0, 7.2, 8.2, 8.6],
        },
        v(0.0, 0.75, 0.75),
        4.5,
        13.0,
        1.15,
        11,
        Some(112.0),
        1.6,
    );
    f.add(b, 0.0);
    ss
}

/// Fan of plates that rises on the shoulders; every plate lies over the one behind it.
fn crest(cfg: &Cfg, f: &mut Field, ss: &Cubic) {
    let p = ss.at(0.3);
    let t = ss.slope(0.3).unit();
    let n = (v(0.0, 0.75, 0.75) - t * t.dot(v(0.0, 0.75, 0.75))).unit();
    let mm = M3([t, n, t.cross(n)]);
    let ll = Local { c: p + n * 1.8, r: mm, s: 1.0 };
    let m = 6.0_f64;
    let (rib, least, grain) = (cfg.pick(0.22, 0.12), cfg.pick(0.42, 0.58), cfg.pick(0.05, 0.0));
    let fan = move |V3([a, b, c]): V3| {
        let ph = a.atan2(b).to_degrees();
        let rho = (a * a + b * b).sqrt();
        let vv = (ph + 38.0) / 17.0;
        let j = vv.floor().clamp(0.0, m - 1.0);
        let fr = (vv - j).clamp(0.0, 1.0);
        let lim = [13.2, 16.6, 17.4, 16.2, 14.2, 11.6];
        let rr = lim[j as usize] - 3.0 * (fr - 0.38).abs().powf(1.4);
        let th = 0.95 - 0.045 * (rho - 6.0) - 0.42 * fr + rib * (-((fr - 0.38) / 0.13).powi(2)).exp();
        let th = th.max(least);
        let gr = grain * (rho * 5.2).sin();
        let e = (-38.0 - ph).max(ph + 38.0 - 17.0 * m) * PI / 180.0 * rho;
        smax(smax(c.abs() - th - gr, rho - rr, 0.3), e, 0.3) * 0.7
    };
    f.add(in_part(&ll, fan, v(-12.0, 0.5, -2.0), v(18.0, 19.0, 2.0)), 0.35);
}

fn foreleg(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, wr: V3, out: V3, seed: u64) {
    f.add(Ellipsoid(sh, v(4.6, 5.0, 5.2), M3::ID), 1.2);
    let (a, _) = armor(
        cfg,
        &[sh, sh * 0.45 + el * 0.55 + v(0.0, 0.0, 0.6), el],
        Section { ts: &[0.0, 0.6, 1.0], w: &[4.5, 4.2, 3.5], up: &[4.3, 4.0, 3.3], down: &[4.2, 3.8, 3.3] },
        out,
        3.3,
        8.0,
        cfg.pick(0.85, 0.9),
        seed,
        None,
        0.0,
    );
    f.add(a, 0.3);
    let (b, _) = armor(
        cfg,
        &[el, el * 0.5 + wr * 0.5, wr],
        Section { ts: &[0.0, 0.45, 1.0], w: &[3.4, 3.3, 2.5], up: &[3.2, 3.1, 2.4], down: &[3.1, 3.0, 2.3] },
        out,
        2.9,
        7.0,
        cfg.pick(0.8, 0.85),
        seed + 1,
        None,
        0.0,
    );
    f.add(b, 0.3);
    let u = (el - (sh + wr) / 2.0).unit(); // elbow plate and spur
    f.add(Ellipsoid(el + u * 1.2, v(3.1, 3.1, 2.3), axes(u, SKEW)), 0.3);
    f.add(Cone(el + u * 2.2, el + u * 5.4 + v(0.0, 0.6, 0.5), 1.5, cfg.pick(0.35, 0.5)), 0.35);
}

/// Broad digging foot: four toes with knuckle plates and long grooved claws.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, up: V3, spread: f64, curl: f64, ll: f64) {
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let sd = d.cross(up);
    let mm = M3([sd, d, up]);
    f.add(Ellipsoid(wr + d * 1.2, v(3.6, 3.0, 2.1), mm), 0.6);
    for i in 0..4 {
        let a = (spread * (i as f64 - 1.5)).to_radians();
        let e = d * a.cos() + sd * a.sin();
        let l = ll * [0.88, 1.0, 1.0, 0.85][i];
        let b = wr + d * 1.0 + sd * 1.55 * (i as f64 - 1.5);
        let k1 = b + e * 2.7 + up * 0.35;
        f.add(limb(&[b, k1], &[1.5, 1.3], 3), 0.2);
        let me = M3([e.cross(up), e, up]);
        for q in [0.4, 1.6, 2.8] {
            // three overlapping plates over the toe
            f.add(Ellipsoid(b + e * q + up * 0.95, v(1.45, 1.05, 0.72), me * rot(14.0, 0.0, 0.0)), 0.06);
        }
        let pp = vec![
            k1,
            k1 + e * l * 0.35 + up * 0.35,
            k1 + e * l * 0.68 - up * 0.1 * curl * l,
            k1 + e * l * 0.93 - up * 0.34 * curl * l,
        ];
        f.add(limb(&pp, &[1.12, 1.0, 0.68, cfg.pick(0.24, 0.48)], 7), 0.05);
        if !cfg.fdm {
            f.sub(
                limb(
                    &pp[1..]
                        .iter()
                        .copied()
                        .zip([1.0, 0.86, 0.45].into_iter())
                        .map(|(q, w)| q + up * 1.02 * w)
                        .collect::<Vec<_>>(),
                    &[0.15, 0.15, 0.1],
                    5,
                ),
                0.08,
            );
        }
    }
}

fn farmer(cfg: &Cfg, f: &mut Field) {
    let ll = &HF;
    let r = |vv: f64| vv.max(cfg.pick(0.3, 0.5));
    let lb = |pp: &[V3], q: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| r(vv)).collect::<Vec<_>>(),
            n,
        )
    };
    let (hip, ch) = (v(-0.3, -7.6, -2.3), v(-0.35, -8.7, 1.0));
    // breeches and bare hairy feet
    let (ftl, ftr) = (LJ.p(v(2.0, -8.8, 0.55)), LJ.p(v(-1.6, -12.2, 1.35)));
    let to_l = |p: V3| ll.r.inv(p - ll.c);
    let (al, ar) = (to_l(ftl) + v(0.0, 0.5, 0.85), to_l(ftr) + v(0.0, 1.0, 0.5));
    f.add(ll.ell(hip, v(1.75, 1.45, 1.4), M3::ID), 0.1);
    let (kl, kr) = (v(2.5, -9.9, -2.1), v(-2.3, -10.4, -1.9));
    for (s, k, a) in [(1.0, kl, al), (-1.0, kr, ar)] {
        f.add(lb(&[hip + v(s * 0.8, 0.0, -0.1), k], &[1.2, 1.0], 4), 0.2);
        let c = k * 0.45 + a * 0.55;
        f.add(lb(&[k, c], &[1.0, 0.95], 3), 0.1);
        f.add(Ring(ll.p(c), (ll.r * (a - k).unit()).unit(), 0.72, cfg.pick(0.3, 0.42)), 0.06); // rolled hem
        f.add(lb(&[c, a], &[0.66, 0.58], 3), 0.08);
    }
    for [a, d] in [[al, v(0.25, -1.0, -0.5)], [ar, v(-0.1, -1.0, 0.75)]] {
        let d = d.unit();
        f.add(lb(&[a + v(0.0, 0.2, -0.1), a + d * 1.2, a + d * 2.0], &[0.72, 0.72, 0.78], 4), 0.15);
        for i in 0..cfg.choose(4, 3) {
            let x = (i as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.42, 0.55);
            f.add(ll.sphere(a + d * 2.55 + v(x, 0.0, 0.05), cfg.pick(0.34, 0.45)), 0.08);
        }
    }
    // shirt, waistcoat edge, braces
    f.add(lb(&[hip, (hip + ch) / 2.0, ch, ch + v(0.0, -0.1, 0.9)], &[1.6, 1.62, 1.72, 1.1], 6), 0.25);
    f.add(Ring(ll.p(hip + v(0.0, -0.15, 0.95)), (ll.r * (ch - hip).unit()).unit(), 1.5, cfg.pick(0.32, 0.45)), 0.06);
    for s in [-1.0, 1.0] {
        f.add(
            lb(
                &[
                    hip + v(s * 0.8, -1.35, 0.9),
                    (hip + ch) / 2.0 + v(s * 0.85, -1.5, 0.2),
                    ch + v(s * 0.95, -1.35, 0.4),
                    ch + v(s * 0.95, -0.2, 1.3),
                ],
                &vec![0.3; 4],
                6,
            ),
            0.05,
        );
    }
    // pitchfork jammed between the jaws
    let (p0, p1) = (to_l(LJ.p(v(3.4, -10.9, -0.6))), to_l(UJ.p(v(2.9, -10.4, -0.4))));
    let u = (p1 - p0).unit();
    let ln = (p1 - p0).len();
    let q = p0 + u * (ln - 2.7);
    f.add(ll.cone(p0, q, cfg.pick(0.46, 0.58), cfg.pick(0.46, 0.58)), 0.04);
    f.add(ll.sphere(q, cfg.pick(0.62, 0.72)), 0.08);
    f.add(
        lb(
            &[q + v(-1.35, 0.0, 0.45), q + v(-0.7, 0.0, 0.05), q, q + v(0.7, 0.0, 0.05), q + v(1.35, 0.0, 0.45)],
            &vec![0.36; 5],
            6,
        ),
        0.08,
    );
    for x in cfg.choose(&[-1.35, 0.0, 1.35][..], &[-1.35, 1.35]).iter().copied() {
        f.add(ll.cone(q + v(x, 0.0, 0.3), q + u * 3.3 + v(x, 0.0, 0.0), cfg.pick(0.34, 0.52), cfg.pick(0.3, 0.5)), 0.05);
    }
    // arms: left on the shaft, right against the palate
    let (shl, shr) = (ch + v(1.5, 0.0, 0.35), ch + v(-1.5, 0.0, 0.35));
    let gl = p0 + u * ln * 0.52;
    let ell = v(3.3, -8.4, -0.3);
    f.add(lb(&[shl, ell], &[0.98, 0.9], 3), 0.15);
    f.add(lb(&[ell, ell * 0.45 + gl * 0.55], &[0.9, 0.95], 3), 0.08);
    f.add(lb(&[ell, gl + v(-0.1, 0.55, 0.0)], &[0.6, 0.55], 3), 0.06);
    f.add(ll.sphere(gl + v(0.0, 0.35, 0.0), 0.72), 0.06);
    for i in 0..3 {
        f.add(Ring(ll.p(gl + u * (0.5 * i as f64 - 0.5)), (ll.r * u).unit(), cfg.pick(0.5, 0.6), cfg.pick(0.27, 0.36)), 0.05);
    }
    let pr = to_l(UJ.p(v(-3.1, -10.2, -0.5)));
    let elr = v(-3.4, -8.9, 2.4);
    f.add(lb(&[shr, elr], &[0.98, 0.9], 3), 0.15);
    f.add(lb(&[elr, elr * 0.45 + pr * 0.55], &[0.9, 0.92], 3), 0.08);
    f.add(lb(&[elr, pr], &[0.6, 0.55], 3), 0.06);
    f.add(ll.ell(pr + v(0.0, -0.1, 0.1), v(0.75, 0.75, 0.5), M3::ID), 0.1);
    for i in 0..4 {
        let x = (i as f64 - 1.5) * 0.45;
        f.add(lb(&[pr + v(x, -0.4, 0.15), pr + v(x * 1.5, -1.45, 0.55)], &[0.32, 0.29], 3), 0.05);
    }
    // head, howling
    let hh = Local { c: ll.p(ch + v(0.3, -1.6, 2.75)), r: ll.r * rot(6.0, -9.0, 10.0), s: 1.06 };
    let hb = |pp: &[V3], q: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|vv| hh.p(vv)).collect::<Vec<_>>(),
            &q.iter().copied().map(|vv| r(vv)).collect::<Vec<_>>(),
            n,
        )
    };
    f.add(hb(&[v(0.0, 0.6, -2.2), v(0.0, 0.2, -1.0)], &[0.85, 0.9], 3), 0.15);
    f.add(hh.ell(v(0.0, 0.05, 0.25), v(1.82, 1.75, 1.8), M3::ID), 0.1);
    f.add(hh.ell(v(0.0, -0.5, -1.15), v(1.35, 1.2, 1.15), M3::ID), 0.35);
    for s in [-1.0, 1.0] {
        f.sub(hh.sphere(v(s * 0.72, -1.72, 0.5), 0.5), 0.12);
        f.add(hh.sphere(v(s * 0.72, -1.32, 0.48), 0.5), 0.03);
        if !cfg.fdm {
            f.sub(hh.sphere(v(s * 0.7, -1.86, 0.5), 0.15), 0.03);
        }
        f.add(hb(&[v(s * 0.3, -1.62, 1.5), v(s * 0.8, -1.5, 1.45), v(s * 1.35, -1.12, 1.0)], &[0.2, 0.2, 0.2], 4), 0.07);
        f.add(hh.ell(v(s * 1.0, -1.15, -0.25), v(0.6, 0.5, 0.48), M3::ID), 0.15);
        f.add(
            FlatCone::new(
                hh.p(v(s * 1.5, 0.1, 0.1)),
                hh.p(v(s * 2.75, 0.7, 1.15)),
                0.62,
                cfg.pick(0.25, 0.42),
                cfg.pick(0.65, 0.95),
                hh.r * v(0.0, 0.0, 1.0),
            )
            .rounded(0.2),
            0.12,
        );
        // sideburns
        f.add(hb(&[v(s * 1.62, -0.6, 0.7), v(s * 1.6, -0.75, -0.2), v(s * 1.45, -0.85, -0.9)], &[0.45, 0.42, 0.32], 5), 0.1);
    }
    f.add(hh.ell(v(0.0, -1.95, 0.0), v(0.48, 0.55, 0.45), M3::ID), 0.1);
    f.sub(hh.ell(v(0.0, -1.7, -1.1), v(0.8, 1.0, 0.75), M3::ID), 0.08);
    f.add(hh.ell(v(0.0, -1.1, -1.6), v(0.48, 0.6, 0.28), M3::ID), 0.05);
    let mut rng = Rng::new(5);
    for _ in 0..cfg.choose(60, 26) {
        // curls
        let z = rng.uniform(-0.45, 1.0);
        let a = rng.uniform(0.0, 2.0 * PI);
        let q = v(a.cos() * (1.0 - z * z).sqrt(), a.sin() * (1.0 - z * z).sqrt(), z);
        if (q[1] < -0.35 && q[2] < 0.66) || (q[2] < 0.1 && q[1] < 0.15) {
            continue;
        }
        f.add(
            hh.sphere(q.zip(v(1.8, 1.75, 1.8), |a, b| a * b) + v(0.0, 0.1, 0.3), cfg.pick(rng.uniform(0.42, 0.62), 0.68)),
            0.05,
        );
    }
}

/// Distance from the rim of the crater, along the ground.
fn ring(xx: f64, yy: f64) -> [f64; 2] {
    let (x, y) = (xx - CRATER[0], yy - CRATER[1]);
    let a = y.atan2(x);
    [((x / 1.02).powi(2) + (y / 0.98).powi(2)).sqrt() - 11.6 - 0.7 * (5.0 * a + 1.0).sin() - 0.4 * (9.0 * a).sin(), a]
}

fn soil(cfg: &Cfg, f: &mut Field, rr: f64, seed: u64) {
    let nz = Noise3::new(1.5, seed);
    let fine = Noise3::new(0.6, seed + 1);
    let (earth, clod) = (heightfield(Style::Earth, seed), cfg.pick(0.22, 0.1));
    let ground = move |p: V3| {
        let [q, a] = ring(p[0], p[1]);
        let c = p[0] * 0.35_f64.cos() + p[1] * 0.35_f64.sin() + 0.25 * (0.5 * p[1]).sin();
        let far = ((q - 1.0) / 3.0).clamp(0.0, 1.0);
        let h = earth(p[0], p[1]) * 0.8 + far * 0.62 * (2.0 * PI * c / 4.4).sin();
        let crack = (1.0 - (5.5 * a + 0.6 * (0.9 * q).sin()).sin().abs() * (q + 13.0) / 0.9).clamp(0.0, 1.0)
            * (1.0 - (q - 3.0).abs() / 4.0).clamp(0.0, 1.0);
        let h = h + 3.1 * (-(if q > 0.0 { q / 2.6 } else { q / 3.2 }).powi(2)).exp() - 1.0 * crack;
        let lump = (-(q / 3.6).powi(2)).exp();
        let h = h + lump * (0.75 * nz.at(v(p[0], p[1], 0.0)) + clod * fine.at(v(p[0], p[1], 0.0)));
        let edge = ((rr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.6).clamp(0.0, 1.0).powf(0.7);
        (p[2] - h * edge) * 0.62
    };
    f.add(Func(ground, v(-rr, -rr, -0.7), v(rr, rr, 5.5)), 0.3);
}

/// Turf thrown up round the hole: slabs that lean outward, with grass on their upper side, and clods.
fn slabs(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for deg in [-148.0_f64, -118.0, -92.0, -64.0, -38.0, -8.0, 22.0, 158.0, 184.0] {
        let a = deg.to_radians();
        let rr = 11.7 + rng.uniform(-0.3, 0.9);
        let V3([x, y, _]) = CRATER + v(a.cos(), a.sin(), 0.0) * rr;
        if x.hypot(y) > 20.5 {
            continue;
        }
        let o = v(a.cos(), a.sin(), 0.0);
        let s = v(0.0, 0.0, 1.0).cross(o);
        let t = rng.uniform(18.0, 42.0).to_radians(); // lean away from the hole
        let up = (o * t.sin() + v(0.0, 0.0, t.cos()) + s * rng.uniform(-0.3, 0.3)).unit();
        let s = up.cross(o).unit();
        let mm = M3([s, up, s.cross(up)]);
        let (w, l, th) = (rng.uniform(2.1, 3.0), rng.uniform(3.0, 4.0), rng.uniform(0.75, 1.0));
        let ph = rng.uniform(0.0, 6.0);
        let layers = cfg.pick(0.13, 0.0);
        let slab = move |V3([a, b, c]): V3| {
            let g = (1.9 * a + ph).sin().abs() * 0.7 + 0.2 * (3.3 * a + 2.0 * ph).sin(); // torn upper edge
            let ww = w - 0.35 * (1.7 * b + ph).sin() - 0.12 * (b + l);
            let layer = layers * (5.5 * b + 0.8 * (1.4 * a + ph).sin()).sin() + 0.2 * (1.5 * a + ph).sin() * (1.3 * b).sin();
            smax(smax(a.abs() - ww, c.abs() - th - layer, 0.3), (b - l + g).max(-b - l), 0.3) * 0.75
        };
        f.add(in_part(&Local { c: v(x, y, 2.5), r: mm, s: 1.0 }, slab, v(-3.8, -4.4, -1.6), v(3.8, 4.4, 1.6)), 0.2);
    }
    for _ in 0..cfg.choose(26, 16) {
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = 13.0 + rng.normal(0.0, 2.6).abs();
        let V3([x, y, _]) = CRATER + v(a.cos(), a.sin(), 0.0) * rr;
        if x.hypot(y) > 22.3 {
            continue;
        }
        let s = rng.uniform(0.5, 1.15);
        let p = lay(f, x, y, s * 0.25, 9.0);
        f.add(
            Cuboid(p, V3(std::array::from_fn(|_| rng.uniform(0.7, 1.15))) * s, 0.3 * s, {
                let r = V3(std::array::from_fn(|_| rng.uniform(-60.0, 60.0)));
                rot(r[0], r[1], r[2])
            }),
            0.12,
        );
    }
}

fn cabbage(cfg: &Cfg, f: &mut Field, x: f64, y: f64, s: f64, seed: f64, tip: f64) {
    let p = lay(f, x, y, 0.9 * s, 9.0);
    let ll = Local { c: p, r: rot(tip, tip * 0.5, 50.0 * seed), s: s };
    for i in 0..6 {
        // outer leaves, laid open
        let a = 2.0 * PI * i as f64 / 6.0 + 0.3 * seed;
        let o = v(a.cos(), a.sin(), 0.0);
        let e = if i % 2 == 1 { 0.55 } else { 0.25 };
        let n = (v(0.0, 0.0, 1.0) - o * e).unit();
        let d = (o + v(0.0, 0.0, e)).unit();
        let mm = M3([d.cross(n), d, n]);
        let c = o * 1.55 + v(0.0, 0.0, -0.55 + 0.5 * e);
        f.add(ll.ell(c, v(1.3, 1.35, cfg.pick(0.36, 0.55)), mm), 0.08);
        f.add(
            limb(
                &[ll.p(o * 0.6 + v(0.0, 0.0, -0.6)), ll.p(c + d * 1.1 + n * 0.25)],
                &[cfg.pick(0.38, 0.5) * s, cfg.pick(0.3, 0.5) * s],
                3,
            ),
            0.1,
        );
    }
    let vein = cfg.pick(0.05, 0.0);
    let head = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() + 1e-06;
        let a = p[1].atan2(p[0]) + 1.1 * (p[2] / r).clamp(-1.0, 1.0).acos();
        let w = modulo(a * 5.0 / (2.0 * PI), 1.0);
        (r - 1.55 * s - 0.24 * s * w * ((1.0 - w) / 0.1).clamp(0.0, 1.0) - vein * (9.0 * a).sin() * (7.0 * p[2]).sin()) * 0.7
    };
    f.add(
        in_part(&Local { c: ll.p(v(0.0, 0.0, 0.35)), r: ll.r, s: 1.0 }, head, v(-2.0, -2.0, -2.0) * s, v(2.0, 2.0, 2.0) * s),
        0.08,
    );
}

fn pumpkin(cfg: &Cfg, f: &mut Field, x: f64, y: f64, s: f64, tilt: V3, sink: f64) {
    let p = lay(f, x, y, 1.45 * s - sink, 9.0);
    let ll = Local {
        c: p,
        r: {
            let r = tilt;
            rot(r[0], r[1], r[2])
        },
        s: 1.0,
    };
    let gourd = move |p: V3| {
        let q = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let a = p[1].atan2(p[0]);
        let lobe = 1.0 - 0.17 * (1.0 - (4.5 * a).sin().abs().powf(0.6)) * (q / (0.8 * s)).clamp(0.0, 1.0);
        let z = p[2] + 0.5 * s * (-(q / (0.75 * s)).powi(2)).exp() * p[2].signum();
        (((q / (2.15 * lobe)).powi(2) + (z / 1.65).powi(2)).sqrt() - s) * 1.45
    };
    f.add(in_part(&ll, gourd, v(-2.4, -2.4, -2.0) * s, v(2.4, 2.4, 2.0) * s), 0.08);
    f.add(
        limb(
            &[ll.p(v(0.0, 0.0, 0.9) * s), ll.p(v(0.1, 0.0, 1.9) * s), ll.p(v(0.7, 0.2, 2.5) * s)],
            &[0.55, 0.42, cfg.pick(0.42, 0.55)],
            4,
        ),
        0.15,
    );
}

fn carrot(cfg: &Cfg, f: &mut Field, x: f64, y: f64, deg: f64, s: f64) {
    let d = v(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
    let a = lay(f, x, y, 0.45 * s, 9.0);
    let q = a + d * 3.4 * s;
    let b = lay(f, q[0], q[1], 0.2, 9.0);
    f.add(Cone(a, b, cfg.pick(0.72, 0.8) * s, cfg.pick(0.3, 0.5)), 0.08);
    for j in [-1.0, 0.0, 1.0] {
        let e = (-d + v(0.0, 0.0, 1.0).cross(d) * 0.45 * j).unit();
        let c = a + e * 2.3 * s;
        let c = lay(f, c[0], c[1], 0.35, 9.0);
        f.add(
            limb(
                &[a - d * 0.3, (a + c) / 2.0 + v(0.0, 0.0, 0.3), c],
                &[cfg.pick(0.36, 0.52), cfg.pick(0.34, 0.52), cfg.pick(0.48, 0.6)],
                4,
            ),
            0.1,
        );
    }
}

/// Picket fence along the side of the bed, trampled where the animal came up.
fn fence(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let pp = vec![
        [-9.8, -19.4],
        [-13.0, -17.3],
        [-15.9, -14.7],
        [-18.3, -11.6],
        [-20.0, -8.2],
        [-21.1, -4.6],
        [-21.5, -0.9],
        [-21.2, 2.9],
    ];
    let mut tops = Vec::new();
    for (i, [x, y]) in pp.iter().copied().enumerate() {
        let o = v(x, y, 0.0).unit();
        let s = v(0.0, 0.0, 1.0).cross(o);
        let lean = [0.05, -0.1, 0.12, 0.35, -0.08, 0.1, -0.05, 0.12][i];
        let side = [0.05, 0.1, -0.12, 0.2, 0.0, -0.08, 0.05, 0.14][i];
        let u = (v(0.0, 0.0, 1.0) - o * lean * 0.5 + s * side).unit();
        let broken = [2, 5].contains(&i);
        let h = (if broken { 4.4 } else { 7.0 }) + rng.uniform(-0.3, 0.3);
        let b = v(x, y, 0.0);
        let mut mm = M3([s, o, u]);
        mm.0[0] = mm.0[1].cross(u).unit();
        mm.0[1] = u.cross(mm.0[0]);
        let (w, t) = (cfg.pick(0.95, 1.0), cfg.pick(0.42, 0.58));
        let grain = cfg.pick(0.06, 0.0);
        let slat = move |V3([a, c, z]): V3| {
            let top = h - if broken { 0.9 * (2.6 * a + i as f64).sin().abs() + 0.5 * (5.0 * a).sin() } else { 0.95 * a.abs() };
            let g = grain * (7.0 * a + 0.8 * (1.3 * z + i as f64).sin()).sin();
            smax(smax(a.abs() - w, c.abs() - t - g, 0.12), ((z - top) * 0.7).max(-1.0 - z), 0.12) * 0.85
        };
        f.add(in_part(&Local { c: b, r: mm, s: 1.0 }, slat, v(-1.2, -0.8, -1.0), v(1.2, 0.8, 8.0)), 0.08);
        tops.push((b, u, o));
    }
    for h in [2.2, 4.4] {
        // rails on the inside
        for i in 0..pp.len() - 1 {
            if h > 3.0 && [2, 4, 5].contains(&i) {
                continue;
            }
            let ((b0, u0, o0), (b1, u1, o1)) = (tops[i], tops[i + 1]);
            f.add(Cone(b0 + u0 * h - o0 * 0.62, b1 + u1 * h - o1 * 0.62, cfg.pick(0.46, 0.56), cfg.pick(0.46, 0.56)), 0.06);
        }
    }
}

/// Hen running for it, wings out and neck stretched.
fn hen(cfg: &Cfg, f: &mut Field, x: f64, y: f64, deg: f64, s: f64) {
    let g = lay(f, x, y, 0.0, 9.0);
    let ll = Local { c: g + v(0.0, 0.0, 2.5 * s), r: rot(0.0, 0.0, deg) * rot(10.0, 0.0, 0.0), s: s };
    let feet = [-1.0, 1.0]
        .into_iter()
        .map(|sd| {
            let p = ll.p(v(sd * 0.75, 0.1 + sd * 0.9, 0.0));
            lay(f, p[0], p[1], 0.25, 9.0)
        })
        .collect::<Vec<_>>();
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(1.45, 2.0, 1.45), M3::ID), 0.1);
    f.add(
        limb(
            &[v(0.0, -1.2, 0.5), v(0.0, -2.1, 1.5), v(0.0, -2.5, 2.3)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[1.1 * s, 0.75 * s, 0.68 * s],
            5,
        ),
        0.3,
    );
    f.add(ll.cone(v(0.0, -2.9, 2.35), v(0.0, -3.95, 2.25), 0.42, cfg.pick(0.22, 0.42)), 0.08);
    for (y0, z0) in [(-2.75, 3.0), (-2.35, 3.2), (-1.95, 3.0)] {
        f.add(ll.sphere(v(0.0, y0, z0), 0.36), 0.1);
    }
    f.add(ll.ell(v(0.0, -2.95, 1.65), v(0.32, 0.32, 0.5), M3::ID), 0.08);
    for i in -2..3 {
        // tail
        f.add(
            FlatCone::new(
                ll.p(v(0.25 * i as f64, 1.2, 0.4)),
                ll.p(v(0.75 * i as f64, 3.1, 2.3 - 0.18 * (i as f64).abs())),
                0.62 * s,
                0.45 * s,
                cfg.pick(0.6, 0.9),
                ll.r * v(0.4, 0.0, 1.0),
            )
            .rounded(0.2),
            0.1,
        );
    }
    for sd in [-1.0, 1.0] {
        for i in 0..4 {
            // wing feathers
            let (a, b) = (
                ll.p(v(sd * 1.1, -0.7 + 0.45 * i as f64, 0.55)),
                ll.p(v(sd * (3.6 - 0.42 * i as f64), -0.5 + 1.0 * i as f64, 2.1 - 0.3 * i as f64)),
            );
            f.add(FlatCone::new(a, b, 0.62 * s, 0.42 * s, cfg.pick(0.62, 0.95), ll.r * v(0.0, 1.0, 0.1)).rounded(0.2), 0.1);
        }
        let ft = feet[usize::from(sd > 0.0)];
        f.add(limb(&[ll.p(v(sd * 0.65, 0.1, -1.1)), ft], &[cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.52)], 3), 0.12);
        for j in [-1.0, 0.0, 1.0] {
            let e = ll.r * v(0.6 * j, -1.0, 0.0).unit();
            f.add(
                Cone(ft, v(ft[0] + e[0] * 0.95, ft[1] + e[1] * 0.95, ft[2] - 0.05), cfg.pick(0.31, 0.5), cfg.pick(0.28, 0.45)),
                0.08,
            );
        }
    }
}

fn hat(cfg: &Cfg, f: &mut Field, x: f64, y: f64, deg: f64) {
    let p = lay(f, x, y, 0.5, 9.0);
    let ll = Local { c: p, r: rot(12.0, -7.0, deg), s: 1.0 };
    let weave = cfg.pick(0.07, 0.0);
    let thick = cfg.pick(0.38, 0.55);
    let brim = move |p: V3| {
        let q = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let z = p[2] - 0.25 * (2.0 * p[1].atan2(p[0])).sin() * (q / 3.0).powi(2);
        smax(q - 3.0, z.abs() - thick - weave * (q * 9.0).sin(), 0.2) * 0.8
    };
    f.add(in_part(&ll, brim, v(-3.2, -3.2, -1.1), v(3.2, 3.2, 1.1)), 0.1);
    f.add(ll.ell(v(0.0, 0.0, 0.5), v(1.65, 1.6, 1.5), M3::ID), 0.15);
    f.sub(ll.ell(v(0.0, 0.0, 2.3), v(0.45, 1.2, 0.55), M3::ID), 0.3);
    f.add(Ring(ll.p(v(0.0, 0.0, 0.65)), ll.r.0[2].unit(), 1.6, cfg.pick(0.33, 0.45)), 0.06);
}

fn garden(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    slabs(cfg, f, rng);
    fence(cfg, f, rng);
    pumpkin(cfg, f, 9.6, -13.2, 1.0, v(14.0, -18.0, 0.0), 0.5); // by the forefoot
    pumpkin(cfg, f, 20.6, -1.2, 0.85, v(-12.0, 10.0, 40.0), 0.3);
    pumpkin(cfg, f, -14.6, 3.2 - 12.0, 0.95, v(8.0, 14.0, 10.0), 0.3);
    cabbage(cfg, f, 0.4, -13.6, 0.95, 1.0, 0.0);
    cabbage(cfg, f, 5.6, -18.6, 1.0, 2.0, 12.0);
    cabbage(cfg, f, 19.8, 6.6, 0.95, 3.0, 0.0);
    cabbage(cfg, f, -16.6, 11.6, 0.95, 4.0, -10.0);
    carrot(cfg, f, 12.4, -18.2, 40.0, 1.0);
    carrot(cfg, f, 10.3, -19.6, 15.0, 0.9);
    hat(cfg, f, -0.6, -19.8, 20.0);
    hen(cfg, f, -7.4, -14.4, 38.0, 0.95);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9494;
    let diam = 50.0;
    let rr = base_dims(50.0).2;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 42.0, cfg.pick(0.125, 0.14));
    soil(cfg, &mut f, rr, seed);
    garden(cfg, &mut f, &mut rng);
    let ss = body(cfg, &mut f);
    crest(cfg, &mut f, &ss);
    foreleg(cfg, &mut f, v(7.6, 3.4, 13.0), v(14.6, 0.6, 9.4), v(14.2, -6.2, 3.6), v(0.75, 0.1, 0.7), 21);
    paw(cfg, &mut f, v(14.2, -7.0, 2.7), v(0.12, -1.0, -0.12), v(0.0, 0.0, 1.0), 19.0, 1.0, 7.2);
    foreleg(cfg, &mut f, v(-7.4, 3.2, 14.4), v(-14.8, 1.8, 13.0), v(-15.8, -5.0, 18.4), v(-0.7, 0.5, 0.7), 31);
    paw(cfg, &mut f, v(-15.8, -5.6, 19.2), v(0.12, -0.72, 0.62), v(-0.1, 0.62, 0.72), 24.0, 1.25, 7.0);
    jaws(cfg, &mut f, &mut rng);
    let head_top = UJ.p(v(0.0, -3.0, 7.0))[2];
    farmer(cfg, &mut f);
    figure(yokai::finish(cfg, &mut f, diam, 0.0)?, &[("head_top", head_top)])
}
