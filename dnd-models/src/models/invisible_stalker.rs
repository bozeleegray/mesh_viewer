//! Invisible Stalker, Medium, 25 mm base: the hunter of moving air that a wizard bound to a last errand, come back for the
//! wizard. It is seen only by what it carries.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::gradient;
use crate::kits::limbs::limb;
use crate::kits::monster::loft::curve;
use crate::kits::monster::num::Cells;
use crate::kits::monster::yokai::{self, Drape, SKEW, axes, lay};
use crate::kits::prims::Inter;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const FOOT: V3 = v(1.6, 4.2, 0.0);
const HIP: V3 = v(-0.3, 2.6, 10.2);
static CHEST: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -0.6, 16.4), r: rot(28.0, 0.0, -6.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.2, -5.4, 21.0), r: rot(12.0, 6.0, 8.0), s: 1.45 });
const SH_R: V3 = v(-4.0, -0.6, 18.9);
const EL_R: V3 = v(-8.3, 1.0, 20.6);
const WR_R: V3 = v(-8.2, -2.6, 24.6);
const SH_L: V3 = v(3.9, -1.5, 18.0);
const EL_L: V3 = v(7.5, 0.2, 14.4);
const WR_L: V3 = v(6.4, -4.6, 13.0);
const HAT_TOP: V3 = v(6.0, -6.3, 12.0);
/// Row of a `Wind`: a point, half width, half depth.
fn row(p: V3, a: f64, b: f64) -> [f64; 5] {
    [p[0], p[1], p[2], a, b]
}

/// Rope of wind along a curve: n strands wind `turns` times round it, `amp` deep; each is a rounded ridge with a sharp
/// valley, and they swell and thin along the way.
struct Wind {
    /// Center, side, up, tangent of each sample; the half depth lies along `up`.
    line: Vec<[V3; 4]>,
    r: Vec<[f64; 2]>,
    near: Cells,
    /// Mean step between the samples.
    step: f64,
    n: f64,
    turns: f64,
    amp: f64,
    seed: f64,
    /// Softness of the valleys, depth of the fine strands.
    soft: f64,
    fine: f64,
}

impl Wind {
    fn new(cfg: &Cfg, rows: &[[f64; 5]], n: usize, turns: f64, amp: f64, seed: f64) -> Wind {
        Wind::through(cfg, curve(rows, 160), n, turns, amp, seed)
    }

    fn through(cfg: &Cfg, q: Vec<[f64; 5]>, n: usize, turns: f64, amp: f64, seed: f64) -> Wind {
        let c: Vec<V3> = q.iter().map(|r| v(r[0], r[1], r[2])).collect();
        let mut u = v(0.0, -1.0, 0.2).unit();
        let frame = |(&c, t): (&V3, V3)| {
            let t = t.unit();
            u = (u - t * u.dot(t)).unit(); // carry the frame along
            [c, t.cross(u), u, t]
        };
        let line = c.iter().zip(gradient(&c)).map(frame).collect();
        let step = c.windows(2).map(|p| (p[1] - p[0]).len()).sum::<f64>() / (c.len() - 1) as f64;
        let r = q.iter().map(|r| [r[3].max(0.12), r[4].max(0.12)]).collect();
        let (soft, fine) = (cfg.pick(0.03, 0.05), cfg.pick(0.16, 0.0));
        Wind { line, r, near: Cells::new(&c, 0.6), step, n: n as f64, turns, amp, seed, soft, fine }
    }
}

impl Prim for Wind {
    fn bbox(&self) -> (V3, V3) {
        let far = V3::splat(f64::INFINITY);
        self.line.iter().zip(&self.r).fold((far, -far), |(lo, hi), (l, r)| {
            let e = V3::splat(r[0].max(r[1]) + self.amp);
            (lo.min(l[0] - e), hi.max(l[0] + e))
        })
    }
    fn at(&self, p: V3) -> f64 {
        let [(i, _)] = self.near.nearest(p);
        let last = self.line.len() - 1;
        let along = (p - self.line[i][0]).dot(self.line[i][3]) / self.step;
        let at = (i as f64 + along.clamp(-0.5, 0.5)).clamp(0.0, last as f64); // between the samples
        let j = (at as usize).min(last - 1);
        let w = at - j as f64;
        let [c, s, u, t] = std::array::from_fn(|k| self.line[j][k] * (1.0 - w) + self.line[j + 1][k] * w);
        let [ra, rb] = std::array::from_fn(|k| self.r[j][k] * (1.0 - w) + self.r[j + 1][k] * w);
        let q = p - c;
        let (x, y, z) = (q.dot(s) / ra, q.dot(u) / rb, q.dot(t));
        let thin = ra.min(rb);
        let rc = 0.8 * thin;
        let k0 = (x * x + y * y + (z / rc).powi(2)).sqrt();
        let k1 = ((x / ra).powi(2) + (y / rb).powi(2) + (z / (rc * rc)).powi(2)).sqrt() + 1e-6;
        let d = if k0 < 0.25 { -0.75 * thin } else { k0 * (k0 - 1.0) / k1 };
        let t = at / last as f64;
        let ph = y.atan2(x);
        let g =
            ph + 2.0 * PI * self.turns * t + 0.35 * (2.0 * ph + 5.0 * t + self.seed).sin() + 0.2 * (9.0 * t + self.seed).sin();
        let ridge = ((0.5 * self.n * g + self.seed).sin().powi(2) + self.soft).sqrt();
        let fine = self.fine * (2.0 * self.n * g + 3.0 * (6.0 * t).sin()).cos();
        let amp = self.amp * (thin / 1.1).clamp(0.25, 1.0) * (0.8 + 0.3 * (4.0 * ph + 8.0 * t + self.seed).sin());
        (d - amp * (ridge - 0.72 + fine * ridge)) * 0.8
    }
}

/// Sheaf of loose strands from the first point to the last, parting toward their tips.
fn gust(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let d = (pts[pts.len() - 1] - pts[0]).unit();
    let mm = axes(d, v(0.2, 0.3, 0.9));
    for &(a, ln) in cfg.choose(&[(0.3, 1.0), (2.4, 0.78), (4.5, 0.6)][..], &[(0.3, 1.0), (3.4, 0.7)]) {
        let mut qq = Vec::new();
        for (j, p) in pts.iter().copied().enumerate() {
            // the strands wind round one another, then part
            let t = a + 1.1 * j as f64;
            qq.push(pts[0] + (p - pts[0]) * ln + (mm.0[0] * t.cos() + mm.0[1] * t.sin()) * r0 * [0.75, 0.65, 0.8, 1.05][j]);
        }
        f.add(yokai::rod(cfg, &qq, &[r0, r0 * 0.9, r0 * 0.75, r1.max(cfg.pick(0.31, 0.5))], 8), k * 0.6);
    }
}

fn body(cfg: &Cfg, f: &mut Field) {
    let cc = &*CHEST;
    let am = cfg.pick(0.42, 0.34);
    // tail: S-curve from the floor to the waist, then the trunk
    f.add(
        Wind::through(
            cfg,
            curve(
                &[
                    row(FOOT, 2.4, 2.4),
                    row(FOOT + v(-0.6, 0.4, 1.3), 1.45, 1.45),
                    row(v(-0.1, 5.2, 3.8), 1.5, 1.5),
                    row(v(-0.9, 4.4, 7.0), 1.75, 1.7),
                    row(HIP, 2.0, 1.8),
                    row(cc.p(v(0.0, 0.4, -2.4)), 2.4, 1.8),
                    row(cc.p(v(0.0, 0.2, 0.6)), 3.3, 2.0),
                    row(cc.p(v(0.0, 0.6, 2.6)), 2.6, 1.5),
                ],
                260,
            ),
            cfg.choose(9, 7),
            1.7,
            am,
            0.4,
        ),
        0.3,
    );
    for s in [-1.0, 1.0] {
        // strands that fan out over the breast and the back
        f.add(
            Wind::new(
                cfg,
                &[
                    row(cc.p(v(s * 0.5, -0.9, -2.2)), 0.7, 0.5),
                    row(cc.p(v(s * 1.2, -1.55, -0.3)), 1.15, 0.75),
                    row(cc.p(v(s * 2.0, -1.25, 1.3)), 1.4, 0.9),
                    row(cc.p(v(s * 3.4, 0.0, 2.2)), 1.0, 0.9),
                ],
                cfg.choose(5, 4),
                0.5 * s,
                am * 0.9,
                1.0 + s,
            ),
            0.35,
        );
        f.add(
            Wind::new(
                cfg,
                &[
                    row(cc.p(v(s * 0.8, 1.3, -3.0)), 0.7, 0.5),
                    row(cc.p(v(s * 1.9, 1.5, -0.6)), 1.2, 0.8),
                    row(cc.p(v(s * 2.5, 1.3, 1.4)), 1.4, 0.9),
                    row(cc.p(v(s * 3.6, 0.4, 2.4)), 1.0, 0.9),
                ],
                cfg.choose(5, 4),
                -0.5 * s,
                am * 0.9,
                2.0 + s,
            ),
            0.35,
        );
        // yoke from the neck to the shoulder
        let sh = if s < 0.0 { SH_R } else { SH_L };
        f.add(
            Wind::new(
                cfg,
                &[row(HEAD.p(v(s * 0.25, 1.3, -0.6)), 0.9, 0.8), row(cc.p(v(s * 1.5, 0.5, 2.9)), 1.2, 1.0), row(sh, 1.5, 1.4)],
                cfg.choose(5, 4),
                0.6 * s,
                am * 0.9,
                3.0 + s,
            ),
            0.4,
        );
    }
    f.add(
        Wind::new(
            cfg,
            &[
                row(cc.p(v(0.0, 0.3, 1.8)), 1.7, 1.5),
                row(cc.p(v(0.0, 0.0, 3.6)), 1.35, 1.25),
                row(HEAD.p(v(0.0, 0.9, -0.5)), 1.25, 1.2),
            ],
            cfg.choose(7, 5),
            0.7,
            am * 0.8,
            4.0,
        ),
        0.4,
    );
    for (sh, el, wr, s) in [(SH_R, EL_R, WR_R, -1.0), (SH_L, EL_L, WR_L, 1.0)] {
        let (a, b) = (el - sh, wr - el);
        f.add(
            Wind::new(
                cfg,
                &[
                    row(sh - a * 0.12, 1.35, 1.35),
                    row(sh + a * 0.2, 1.65, 1.6),
                    row(sh + a * 0.62, 1.25, 1.25),
                    row(el, 0.98, 0.98),
                ],
                cfg.choose(6, 5),
                0.8 * s,
                am,
                5.0 + s,
            ),
            0.3,
        );
        f.add(
            Wind::new(
                cfg,
                &[
                    row(el - b * 0.08, 0.98, 0.98),
                    row(el + b * 0.3, 1.38, 1.25),
                    row(el + b * 0.7, 1.0, 0.95),
                    row(wr, 0.78, 0.74),
                ],
                cfg.choose(6, 5),
                0.65 * s,
                am * 0.8,
                6.0 + s,
            ),
            0.2,
        );
    }
}

/// Wind tearing off it backward: the figure drives forward and down.
fn gusts(cfg: &Cfg, f: &mut Field) {
    let cc = &*CHEST;
    let ff = [
        (SH_R + v(-0.3, 0.8, 0.8), v(-0.8, 2.2, 1.0), v(-1.0, 4.4, 0.8), v(-0.4, 7.0, 1.5), 0.55),
        (SH_L + v(0.3, 0.8, 0.8), v(0.9, 2.2, 0.9), v(1.4, 4.4, 0.5), v(1.1, 7.2, 1.1), 0.55),
        (EL_R + v(-0.2, 0.3, 0.0), v(-0.9, 1.6, -0.2), v(-1.2, 3.4, 0.3), v(-0.9, 5.6, 1.1), 0.48),
        (EL_L + v(0.2, 0.2, 0.0), v(0.6, 1.6, -0.3), v(0.7, 3.4, 0.2), v(0.3, 5.6, 0.8), 0.48),
        (cc.p(v(0.8, 1.6, 0.4)), v(0.5, 1.8, 0.4), v(0.2, 3.6, 0.2), v(-0.4, 5.8, 0.6), 0.52),
        (cc.p(v(-1.1, 1.4, -1.4)), v(-0.6, 1.7, 0.1), v(-1.0, 3.4, -0.2), v(-0.8, 5.4, 0.2), 0.48),
    ];
    for (p, a, b, c, r) in ff.iter().copied() {
        gust(cfg, f, &[p, p + a, p + b, p + c], r, 0.3, 0.35);
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &*HEAD;
    let mut ops = Vec::new();
    let strand = |pp: &[V3], rs: &[f64], n: usize| {
        limb(pp, &rs.iter().copied().map(|q| q.max(cfg.pick(0.31, 0.55))).collect::<Vec<_>>(), n)
    };
    ops.push(add(ll.ell(v(0.0, 0.35, 0.7), v(1.3, 1.7, 1.25), M3::ID), 0.3));
    ops.push(add(ll.ell(v(0.0, -0.75, 0.1), v(1.05, 1.0, 1.05), M3::ID), 0.35));
    // jaw stretched in a howl
    let jt = Local { c: ll.p(v(0.0, 0.1, -0.75)), r: ll.r * rot(24.0, 0.0, 0.0), s: ll.s };
    ops.push(add(
        strand(
            &[
                jt.p(v(-1.0, 0.5, 0.5)),
                jt.p(v(-0.82, -0.7, -0.5)),
                jt.p(v(0.0, -1.65, -0.85)),
                jt.p(v(0.82, -0.7, -0.5)),
                jt.p(v(1.0, 0.5, 0.5)),
            ],
            &[0.42, 0.42, 0.52, 0.42, 0.42],
            7,
        ),
        0.25,
    ));
    ops.push(add(strand(&[jt.p(v(0.0, 0.6, -0.4)), ll.p(v(0.0, 1.3, -1.2))], &[0.95, 1.2], 3), 0.4));
    // wisp off the chin
    ops.push(add(
        strand(
            &[jt.p(v(0.0, -1.6, -0.9)), jt.p(v(0.1, -1.9, -1.6)), jt.p(v(0.5, -1.7, -2.3))],
            &[0.42, 0.38, cfg.pick(0.24, 0.45)],
            5,
        ),
        0.2,
    ));
    ops.push(sub(ll.ell(v(0.0, -1.35, -0.95), v(0.62, 1.15, cfg.pick(0.62, 0.55)), rot(14.0, 0.0, 0.0)), 0.12));
    for s in [-1.0, 1.0] {
        // brow, cheek and temple are streams running back off the face
        ops.push(add(
            strand(
                &[
                    ll.p(v(s * 0.1, -1.75, 0.62)),
                    ll.p(v(s * 0.75, -1.6, 1.02)),
                    ll.p(v(s * 1.35, -0.4, 1.25)),
                    ll.p(v(s * 1.5, 1.2, 1.5)),
                    ll.p(v(s * 1.35, 2.6, 2.1)),
                ],
                &[0.36, 0.42, 0.46, 0.42, cfg.pick(0.25, 0.42)],
                8,
            ),
            0.14,
        ));
        ops.push(add(
            strand(
                &[
                    ll.p(v(s * 0.25, -1.75, -0.2)),
                    ll.p(v(s * 0.95, -1.25, -0.15)),
                    ll.p(v(s * 1.4, 0.0, 0.2)),
                    ll.p(v(s * 1.6, 1.5, 0.3)),
                    ll.p(v(s * 1.9, 2.9, 0.6)),
                ],
                &[0.3, 0.38, 0.42, 0.4, cfg.pick(0.25, 0.42)],
                8,
            ),
            0.12,
        ));
        ops.push(add(
            strand(
                &[jt.p(v(s * 0.9, -0.2, -0.1)), ll.p(v(s * 1.3, 0.9, -0.7)), ll.p(v(s * 1.6, 2.2, -0.8))],
                &[0.42, 0.42, cfg.pick(0.25, 0.42)],
                6,
            ),
            0.2,
        ));
        ops.push(sub(ll.ell(v(s * 0.6, -1.65, 0.34), v(0.42, 0.62, cfg.pick(0.33, 0.33)), rot(0.0, s * -16.0, 0.0)), 0.08));
        ops.push(add(ll.sphere(v(s * 0.58, -1.22, 0.3), cfg.pick(0.24, 0.32)), 0.03));
    }
    ops.push(add(
        strand(&[ll.p(v(0.0, -1.8, 0.62)), ll.p(v(0.0, -1.98, 0.02))], &[cfg.pick(0.24, 0.34), cfg.pick(0.3, 0.38)], 3),
        0.12,
    ));
    for [x, z, y1, z1] in [[0.0, 1.75, 3.6, 2.9], [-0.65, 1.7, 3.2, 2.2], [0.65, 1.7, 3.2, 2.5]] {
        // crown
        ops.push(add(
            strand(
                &[
                    ll.p(v(x * 0.5, -1.3, 1.25)),
                    ll.p(v(x, 0.2, z + 0.1)),
                    ll.p(v(x * 1.2, 1.8, z + 0.3)),
                    ll.p(v(x * 1.4, y1, z1)),
                ],
                &[0.34, 0.5, 0.46, cfg.pick(0.25, 0.42)],
                8,
            ),
            0.12,
        ));
    }
    for (i, [x, z]) in [[-1.0, 1.1], [-0.35, 1.45], [0.35, 1.4], [1.0, 1.05], [-0.75, 0.35], [0.0, 0.6], [0.75, 0.3]]
        .into_iter()
        .step_by(cfg.choose(1, 2))
        .enumerate()
    {
        // and down the back of it
        let w = 0.35 * (2.3 * i as f64).sin();
        ops.push(add(
            strand(
                &[
                    ll.p(v(x * 0.7, 0.3, z + 0.35)),
                    ll.p(v(x, 1.75, z)),
                    ll.p(v(x * 1.15 + w, 2.9, z - 0.1)),
                    ll.p(v(x * 1.3 - w, 4.1 - 0.35 * (i % 3) as f64, z + 0.5)),
                ],
                &[0.5, 0.56, 0.44, cfg.pick(0.23, 0.42)],
                8,
            ),
            0.12,
        ));
    }
    // teeth: short barbs of air
    for &a in cfg.choose(&[-50.0_f64, -25.0, 0.0, 25.0, 50.0][..], &[-35.0, 0.0, 35.0]) {
        let t = a.to_radians();
        let q = ll.p(v(0.68 * t.sin(), -0.7 - 1.0 * t.cos(), -0.42));
        ops.push(add(Cone(q, q + ll.r * v(0.0, 0.05, -0.62), cfg.pick(0.3, 0.42), cfg.pick(0.2, 0.4)), 0.04));
        if a != 0.0 && !cfg.fdm {
            let q = jt.p(v(0.72 * t.sin(), -0.62 - 0.85 * t.cos(), -0.45));
            ops.push(add(Cone(q, q + jt.r * v(0.0, 0.05, 0.6), 0.29, 0.2), 0.04));
        }
    }
    f.apply_ops(&ops);
}

/// Hand of wind: the forearm's strands part into four long hooked fingers and a thumb.
fn claw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, side: f64, curl: f64, spread: f64, s: f64, thumb: f64) {
    let (d, pn) = (d.unit(), palm);
    let pn = (pn - d * pn.dot(d)).unit();
    let sd = pn.cross(d) * side;
    let c = wr + d * 1.0 * s;
    f.add(Ellipsoid(c, v(1.15 * s, 0.72 * s, 1.3 * s), M3([sd, pn, d])), 0.3);
    for i in 0..4 {
        let o = (1.5 - i as f64) * 0.62 * s;
        let p = c + sd * o * 1.05 + d * (0.75 - 0.12 * (i as f64 - 1.2).abs()) * s;
        let q = (d + sd * spread * (1.5 - i as f64)).unit();
        let mut pp = vec![wr + sd * o * 0.45 - pn * 0.35, p];
        for (k, ln) in [1.5, 1.3, 1.25].into_iter().enumerate() {
            let b = curl.to_radians() * [0.12, 0.55, 1.0][k];
            pp.push(pp[pp.len() - 1] + (q * b.cos() + pn * b.sin()) * ln * s * [1.0, 1.08, 1.0, 0.85][i]);
        }
        f.add(yokai::rod(cfg, &pp, &[0.45 * s, 0.56 * s, 0.52 * s, 0.44 * s, cfg.pick(0.27, 0.52)], 7), 0.08);
        f.add(Sphere(pp[2], 0.55 * s), 0.1);
    }
    let p = wr + d * 0.5 * s + sd * 0.6 * s;
    let pp = vec![
        p,
        p + (sd * 1.0 + d * 0.5 + pn * 0.4) * s * thumb,
        p + (sd * 1.5 + d * 1.5 + pn * 0.9) * s * thumb,
        p + (sd * 1.3 + d * 2.3 + pn * 1.7) * s * thumb,
    ];
    f.add(yokai::rod(cfg, &pp, &[0.6 * s, 0.56 * s, 0.46 * s, cfg.pick(0.22, 0.5)], 7), 0.15);
}

/// The wizard's hat, held by its crumpled point: the cone bends over, the brim sags.
fn hat(cfg: &Cfg, f: &mut Field) {
    let c = HAT_TOP;
    let hh = Local { c: c + v(-0.1, -0.3, -5.9), r: rot(-14.0, 10.0, 0.0), s: 1.0 };
    let pts = vec![c + v(0.1, 0.1, 2.2), c, c + v(0.35, -0.1, -1.7), hh.p(v(0.1, 0.0, 2.5)), hh.p(v(0.0, 0.0, 0.9))];
    f.add(limb(&pts, &[0.45, 0.62, 0.95, 1.6, 2.35], 8), 0.1);
    f.sub(hh.cuboid(v(0.0, 0.0, -2.4), v(3.0, 3.0, 2.0), 0.0, M3::ID), 0.05);
    // its tip flops over the fist
    f.add(yokai::rod(cfg, &[c + v(0.1, 0.1, 2.0), c + v(0.6, -0.3, 2.9), c + v(1.4, -0.7, 2.6)], &[0.5, 0.42, 0.36], 5), 0.1);
    for (z, r, t) in [(3.5, 1.3, 22.0), (2.3, 1.75, -20.0)] {
        // creases
        f.add(Ring(hh.p(v(0.05, 0.0, z)), (hh.r * rot(t, t * 0.6, 0.0).0[2]).unit(), r, cfg.pick(0.26, 0.36)), 0.3);
    }
    let (at, turn, half) = (hh.c, hh.r, cfg.pick(0.34, 0.56));
    let brim = move |p: V3| {
        let V3([x, y, z]) = turn.inv(p - at);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let z = z + 0.1 + 0.42 * (r - 2.0).clamp(0.0, 3.0) * (0.55 + 0.75 * (2.0 * a + 0.6).sin() + 0.3 * (5.0 * a).sin());
        let w = (z.abs() - half).max(r - 4.1 - 0.15 * (5.0 * a).sin());
        w * 0.75
    };
    f.add(Func(brim, hh.c - V3::splat(5.2), hh.c + V3::splat(5.2)), 0.12);
    f.sub(hh.ell(v(0.0, 0.0, -1.55), v(1.9, 1.9, 2.4), M3::ID), 0.15); // empty inside
    f.add(Ring(hh.p(v(0.0, 0.0, 0.75)), hh.r.0[2].unit(), 2.2, cfg.pick(0.36, 0.45)), 0.05); // band
    let bb = Local { c: hh.p(v(-0.5, -2.45, 0.85)), r: hh.r * rot(0.0, 0.0, -12.0), s: 1.0 };
    f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(0.75, 0.36, 0.72), 0.1, M3::ID), 0.03); // buckle
    if !cfg.fdm {
        f.sub(bb.cuboid(v(0.0, -0.4, 0.0), v(0.4, 0.25, 0.36), 0.05, M3::ID), 0.02);
        for (x, z, r) in [(0.75, 2.2, 0.5), (-0.8, 2.9, 0.42)] {
            // stars sewn on
            let y = -((2.3_f64 - 0.27 * z).powi(2) - x * x).max(0.1).sqrt();
            let (q, n) = (hh.p(v(x, y, z)), hh.r * v(x, y, 0.4).unit());
            let mm = axes(n, SKEW);
            for i in 0..5 {
                let t = 2.0 * PI * i as f64 / 5.0;
                f.add(Cone(q, q + (mm.0[0] * t.cos() + mm.0[1] * t.sin()) * r * 1.3, 0.27, 0.14), 0.03);
            }
        }
    }
}

/// The gust round the tail: from the spellbook, once round and more, and into the belly.
fn spiral(n: usize) -> Vec<V3> {
    let mut out = Vec::new();
    for u in linspace(0.0, 1.0, n) {
        let a = (-125.0 + 450.0 * u).to_radians();
        let r = 5.6 - 2.4 * u.powf(1.5);
        let c = v(0.6 - 1.0 * u, 2.4 + 1.0 * (PI * u).sin(), 0.9 + 11.5 * u.powf(1.05));
        let w = ((u - 0.8) / 0.2).clamp(0.0, 1.0).powf(1.5);
        out.push((c + v(r * a.cos(), r * a.sin(), 0.0)) * (1.0 - w) + CHEST.p(v(0.6, -0.9, -2.2)) * w);
    }
    out
}

/// Loose leaf: centre p, upper edge along d, facing n; curled, with lines of writing.
fn page(cfg: &Cfg, f: &mut Field, p: V3, d: V3, n: V3, w: f64, h: f64, curl: f64, seed: f64) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let e = n.cross(d);
    let tt = [-1.0, -0.33, 0.33, 1.0].into_iter().map(|x| p + d * x * w + e * h + n * curl * (x * x - 0.3)).collect::<Vec<_>>();
    let bb = [-1.0, -0.33, 0.33, 1.0]
        .into_iter()
        .map(|x| p + d * x * w - e * h + n * curl * (0.6 * x * x - 0.2 + 0.7 * x))
        .collect::<Vec<_>>();
    let half = cfg.pick(0.31, 0.54);
    f.add(
        yokai::cloth(
            cfg,
            &tt,
            &bb,
            &Drape { wave: 0.12, n: 1.0, rag: 0.0, seed: seed, belly: curl * 0.5, out: n, size: 5.0, half: Some(half) },
        ),
        0.08,
    );
    if !cfg.fdm {
        for vv in [-0.62, -0.2, 0.22, 0.64] {
            let mut pp = Vec::new();
            for x in [-0.72, -0.2, 0.3, if vv < 0.6 { 0.7 } else { 0.35 }] {
                let q = p + d * x * w + e * vv * h;
                if let Some(g) = f.surface_point(q - n * 0.4 + n * curl * 0.2, n, 2.0) {
                    pp.push(g);
                }
            }
            if pp.len() > 2 {
                f.sub(limb(&pp, &[0.1, 0.1], 3), 0.03);
            }
        }
    }
}

fn whirl(cfg: &Cfg, f: &mut Field) {
    let ss = spiral(60);
    let r = cfg.pick(0.5, 0.62);
    f.add(yokai::rod(cfg, &ss.iter().copied().step_by(3).collect::<Vec<_>>(), &[0.4, r, r, r, r, 0.6], 6), 0.25);
    for (o, a, b, q) in [(v(0.0, 0.0, 0.75), 6, 40, 0.36), (v(0.0, 0.0, -0.7), 16, 54, 0.36)] {
        // thinner strands running with it
        let pp =
            (a..b + 1).step_by(3).map(|i| ss[i] + o * (PI * (i - a) as f64 / (b - a) as f64).sin().powf(0.6)).collect::<Vec<_>>();
        f.add(yokai::rod(cfg, &pp, &vec![cfg.pick(q, 0.55); 4], 5), 0.12);
    }
    for (i, t, cu, sd) in
        [(9, 0.5, 0.5, 0.0), (17, -0.4, 0.6, 1.0), (26, 0.35, -0.5, 2.0), (34, -0.5, 0.6, 3.0), (43, 0.4, 0.5, 4.0)]
    {
        let p = ss[i];
        let ax = v(0.0, 3.6, p[2]);
        let o = (p - ax).unit();
        let d = (ss[i + 1] - ss[i - 1]).unit();
        page(cfg, f, p + o * 0.55 + v(0.0, 0.0, 0.5), d + v(0.0, 0.0, t), o + v(0.0, 0.0, 0.35), 1.35, 1.75, cu, sd);
    }
}

/// Floorboards along x, with butt joints, nails and grain.
fn boards(cfg: &Cfg, rrr: f64, seed: u64) -> impl Prim + 'static {
    let deep = cfg.pick(0.075, 0.04);
    let mut rng = Rng::new(seed);
    let ww = 2.75;
    let (off, tilt, jt) = (rng.uniforms(-0.08, 0.1, 16), rng.uniforms(-0.04, 0.04, 16), rng.uniforms(-7.0, 7.0, 16));
    let (n1, n2) = (Noise2::new(1.0, seed + 1), Noise2::new(1.0, seed + 2));
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let row = ((y + 14.0) / ww).floor().clamp(0.0, 15.0);
        let i = row as usize;
        let vv = (y + 14.0) / ww - row;
        let e = vv.min(1.0 - vv) * ww;
        let e = e.min((x - jt[i]).abs());
        let g = (e / 0.3).clamp(0.0, 1.0);
        let h = 0.3 * g.sqrt() + off[i] + tilt[i] * x * 0.3;
        let ring = (9.0 * vv + 2.2 * n1.at(x / 5.0 + 3.0 * row, y / 1.4) + 1.5 * n2.at(x / 2.5, y / 0.7 + row)).sin();
        let mut h = h + deep * ring * g;
        for s in [-0.55, 0.55] {
            for u in [0.25, 0.75] {
                let rr = ((x - jt[i] - s).powi(2) + ((vv - u) * ww).powi(2)).sqrt();
                h = h - 0.14 * (1.4 - rr / 0.2).clamp(0.0, 1.0);
            }
        }
        let q = ((rrr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - h * q) * 0.7
    };
    Func(fn_, v(-rrr, -rrr, -0.7), v(rrr, rrr, 1.4))
}

/// Boards burst upward round the foot of the whirlwind.
fn splinters(cfg: &Cfg, g: &mut Field) {
    g.sub(Ellipsoid(FOOT + v(0.0, 0.0, 0.3), v(3.6, 3.1, 0.75), M3::ID), 0.1);
    for [a, ln, w, el, r] in [
        [15.0_f64, 3.2_f64, 1.1_f64, 42.0_f64, 2.9_f64],
        [75.0, 2.6, 0.9, 50.0, 2.8],
        [128.0, 3.4, 1.1, 38.0, 3.0],
        [182.0, 2.8, 1.0, 46.0, 3.0],
        [238.0, 2.2, 0.9, 34.0, 3.1],
        [300.0, 2.7, 1.0, 40.0, 3.1],
    ] {
        let t = a.to_radians();
        let o = v(t.cos(), t.sin(), 0.0);
        let d = (o * el.to_radians().cos() * -0.35 + o * 0.9 + v(0.0, 0.0, el.to_radians().tan())).unit();
        let s = d.cross(o).unit();
        let mm = M3([s, d.cross(s), d]);
        let p = FOOT + o * r;
        g.add(Cuboid(p + d * ln * 0.25, v(w, cfg.pick(0.4, 0.6), ln * 0.75), 0.1, mm), 0.1);
        for [x, e] in [[-0.62, 0.9], [0.05, 1.5], [0.6, 0.6]] {
            // splintered end
            let q = p + d * ln * 0.9 + s * x * w;
            g.add(Cone(q, q + d * e, cfg.pick(0.42, 0.58), cfg.pick(0.27, 0.52)), 0.08);
        }
    }
}

/// Spellbook open on the floor, its leaves lifting toward the whirlwind.
fn book(cfg: &Cfg, g: &mut Field) {
    let bb = Local { c: lay(g, -3.6, -6.6, 0.45, 9.0), r: rot(0.0, 0.0, 24.0), s: 1.0 };
    for s in [-1.0_f64, 1.0] {
        // covers
        g.add(bb.cuboid(v(s * 1.95, 0.0, 0.0), v(1.95, 2.55, cfg.pick(0.36, 0.5)), 0.08, rot(0.0, s * -5.0, 0.0)), 0.04);
        g.add(bb.cuboid(v(s * 1.75, 0.0, 0.62), v(1.65, 2.25, 0.5), 0.25, rot(0.0, s * 9.0, 0.0)), 0.1);
        if !cfg.fdm {
            for y in [-1.5, -0.95, -0.4, 0.15, 0.7, 1.25] {
                let pp = [-1.05, 0.0, 0.6 + 0.4 * f64::sin(7.0 * y)]
                    .into_iter()
                    .map(|x| bb.p(v(s * 1.75 + x, y, 1.12 - 0.155 * (s * 1.75 + x).abs() + 0.27)))
                    .collect::<Vec<_>>();
                g.sub(limb(&pp, &[0.1, 0.1], 2), 0.03);
            }
        }
        for y in [-2.25, 2.25] {
            // corner pieces
            g.add(bb.cuboid(v(s * 3.55, y, 0.08), v(0.45, 0.42, 0.42), 0.12, M3::ID), 0.04);
        }
    }
    g.sub(limb(&[bb.p(v(0.0, -2.6, 1.3)), bb.p(v(0.0, 2.6, 1.3))], &[0.2, 0.2], 2), 0.15);
    let half = cfg.pick(0.31, 0.54);
    for &(a, seed) in cfg.choose(&[(62.0_f64, 0.0), (100.0, 1.5)][..], &[(80.0, 0.0)]) {
        // leaves standing up
        let t = a.to_radians();
        let o = bb.r * v(t.cos(), 0.0, t.sin());
        let (b0, b1) = (bb.p(v(0.0, -2.1, 0.85)), bb.p(v(0.0, 2.1, 0.85)));
        g.add(
            yokai::cloth(
                cfg,
                &[b0, (b0 + b1) / 2.0, b1],
                &[b0 + o * 2.6 + v(0.3, 0.2, 0.0), (b0 + b1) / 2.0 + o * 3.1, b1 + o * 2.9 + v(0.6, 0.3, 0.0)],
                &Drape { wave: 0.25, n: 0.8, rag: 0.25, seed: seed, belly: 0.6, out: bb.r.0[0], size: 7.0, half: Some(half) },
            ),
            0.1,
        );
    }
}

/// Brass candlestick knocked flat, the candle broken from it and a pool of wax.
fn candlestick(cfg: &Cfg, g: &mut Field) {
    let p = lay(g, 4.1, -5.9, 0.0, 9.0);
    let cc = Local { c: p + v(0.0, 0.0, 1.15), r: axes(v(-0.5, 0.86, 0.05).unit(), UP), s: 1.0 };
    let stem = limb(
        &[-3.1, -2.7, -2.1, -0.4, 0.4, 1.4].into_iter().map(|z| cc.p(v(0.0, 0.0, z))).collect::<Vec<_>>(),
        &[1.3, 1.1, 0.5, 0.5, 0.62, 0.5],
        4,
    );
    g.add(Inter(stem, cc.cuboid(v(0.0, 0.0, 7.0), v(12.0, 12.0, 10.4), 0.0, M3::ID), 0.0), 0.05); // flat foot
    for [z, r] in [[-1.5, 0.55], [-0.2, 0.62], [1.4, 0.75]] {
        g.add(Ring(cc.p(v(0.0, 0.0, z)), cc.r.0[2].unit(), r, cfg.pick(0.28, 0.4)), 0.06);
    }
    g.add(cc.cone(v(0.0, 0.0, 1.3), v(0.0, 0.0, 3.3), 0.55, 0.52), 0.03);
    g.add(yokai::rod(cfg, &[cc.p(v(0.0, 0.0, 3.3)), cc.p(v(0.1, 0.1, 3.9))], &[0.31, 0.31], 3), 0.05);
    let q = cc.p(v(0.0, 0.0, 3.4));
    g.add(Ellipsoid(v(q[0] - 0.1, q[1], 0.3), v(1.3, 0.95, 0.34), M3::ID), 0.15); // wax
}

/// The wizard's staff, snapped: the head with its crystal by the book, the butt under the splinters.
fn staff(cfg: &Cfg, g: &mut Field) {
    let r = cfg.pick(0.45, 0.6);
    let (a, b) = (lay(g, -10.4, -0.8, 0.35, 9.0), lay(g, -4.6, 1.6, 0.4, 9.0));
    g.add(yokai::rod(cfg, &[a, a * 0.6 + b * 0.4 + v(0.0, 0.0, 0.05), b], &[r, r, r], 5), 0.05);
    let d = (b - a).unit();
    for [x, z] in [[0.25, 0.1], [-0.2, 0.25]] {
        g.add(Cone(b, b + d * 1.2 + v(x * 0.8, -x, z), 0.38, cfg.pick(0.28, 0.5)), 0.05);
    }
    let mm = axes(-d, SKEW);
    let c = a - d * 0.9;
    let c = c * (10.6 / c[0].hypot(c[1])).min(1.0) + v(0.0, 0.0, 0.55);
    for i in 0..3 {
        // claw round the crystal
        let t = 2.0 * PI * i as f64 / 3.0 + 0.5;
        let o = mm.0[0] * t.cos() + mm.0[1] * t.sin();
        g.add(yokai::rod(cfg, &[a, a + o * 0.95 + v(0.0, 0.0, 0.2), c + o * 0.8 - d * 0.6], &[0.36, 0.36, 0.33], 5), 0.06);
    }
    g.add(Ellipsoid(c, v(0.8, 0.8, 1.05), mm), 0.02);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1651;
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 31.0, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 9.0, 0.088);
    g.add(boards(cfg, r_top, seed), 0.0);
    splinters(cfg, &mut g);
    staff(cfg, &mut g);
    candlestick(cfg, &mut g);
    book(cfg, &mut g);
    body(cfg, &mut f);
    gusts(cfg, &mut f);
    head(cfg, &mut f);
    claw(cfg, &mut f, WR_R, v(0.25, -0.62, 0.74), v(0.2, -0.75, -0.63), 1.0, 100.0, cfg.pick(0.3, 0.42), 1.0, 1.0);
    hat(cfg, &mut f);
    yokai::grip(cfg, &mut f, WR_L, v(0.12, 0.1, 1.0), HAT_TOP, 0.62, -1.0); // the fist on the point of the hat
    whirl(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.3, 2.1))[2];
    figure(m, &[("head_top", head_top)])
}
