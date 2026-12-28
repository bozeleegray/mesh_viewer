//! Mimic: an iron-bound plank chest whose lid gapes open as a mouth.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::common::{arclen, grain};
use crate::kits::monster::kobold::catmull;
use crate::kits::prims::Disc;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const EX: f64 = 7.0;
const EY: f64 = 4.6;
const HZ: f64 = 3.4;
const YC: f64 = 0.4;
const LIFT: f64 = 1.5;
const WALL: f64 = 1.3;
const DOME: f64 = 2.4;
const SKIRT: f64 = 1.3;
const OPEN: f64 = 68.0;

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Closed-lid outer shape in lid space: x in [-ex, ex], y in [-d, 0], straight skirt then an
/// elliptical vault along X. grow offsets the surface outward (approximately).
fn vault(ex: f64, d: f64, skirt: f64, dome: f64, grow: f64) -> impl Prim {
    let (yc, a, b) = (-d / 2.0, d / 2.0 + grow, dome + grow);
    let fn_ = move |p: V3| {
        let (ly, lz) = (p[1] - yc, (p[2] - skirt).max(0.0));
        let k0 = ((ly / a).powi(2) + (lz / b).powi(2)).sqrt();
        let k1 = ((ly / a.powi(2)).powi(2) + (lz / b.powi(2)).powi(2)).sqrt() + 1e-09;
        let e = k0 * (k0 - 1.0) / k1;
        e.max(p[0].abs() - (ex + grow)).max(-p[2] - grow)
    };
    let lo = v(-ex - grow - 0.2, -d - grow - 0.2, -grow - 0.2);
    let hi = v(ex + grow + 0.2, grow + 0.2, skirt + dome + grow + 0.2);
    Func(fn_, lo, hi)
}

/// Flattened elliptical tube along a line, its flat facing up, with a groove down the middle, a muscle ridge on either
/// side and papillae on the upper face.
struct Tongue {
    segs: Vec<TongueSeg>,
    groove: [f64; 2],
    papillae: f64,
    noise: Noise3,
}

struct TongueSeg {
    a: V3,
    ab: V3,
    axes: [V3; 3],
    /// Half width, half thickness and share of the length, at either end.
    w: [f64; 2],
    t: [f64; 2],
    s: [f64; 2],
    lo: V3,
    hi: V3,
}

impl Tongue {
    fn new(q: &[V3], w: &[f64], t: &[f64], groove: [f64; 2], papillae: f64, seed: u64) -> Tongue {
        let along = arclen(q);
        let segs = (0..q.len() - 1)
            .map(|i| {
                let (a, b) = (q[i], q[i + 1]);
                let dir = (b - a).unit();
                let hint = v(0.0, -1.3 * (-dir[2]).clamp(0.0, 1.0), 1.0);
                let up = (hint - dir * hint.dot(dir)).unit();
                let m = V3::splat(w[i].max(w[i + 1]) + 0.5);
                let ends = |x: &[f64]| [x[i], x[i + 1]];
                TongueSeg {
                    a,
                    ab: b - a,
                    axes: [up.cross(dir), up, dir],
                    w: ends(w),
                    t: ends(t),
                    s: ends(&along),
                    lo: a.min(b) - m,
                    hi: a.max(b) + m,
                }
            })
            .collect();
        Tongue { segs, groove, papillae, noise: Noise3::new(0.24, seed) }
    }
}

impl Prim for Tongue {
    fn bbox(&self) -> (V3, V3) {
        let s = &self.segs;
        (s.iter().fold(s[0].lo, |m, g| m.min(g.lo)), s.iter().fold(s[0].hi, |m, g| m.max(g.hi)))
    }
    fn at(&self, p: V3) -> f64 {
        let mut out = 1.0e3_f64;
        for g in &self.segs {
            if (0..3).any(|k| p[k] < g.lo[k] || p[k] > g.hi[k]) {
                continue;
            }
            let t = ((p - g.a).dot(g.ab) / g.ab.dot(g.ab)).clamp(0.0, 1.0);
            let mix = |e: [f64; 2]| e[0] + (e[1] - e[0]) * t;
            let q = p - g.a - g.ab * t;
            let [la, lb, lw] = g.axes.map(|x| q.dot(x));
            let (ww, hh) = (mix(g.w), mix(g.t));
            let k0 = ((la / ww).powi(2) + (lb / hh).powi(2) + (lw / hh).powi(2)).sqrt();
            let k1 = ((la / ww.powi(2)).powi(2) + (lb / hh.powi(2)).powi(2) + (lw / hh.powi(2)).powi(2)).sqrt() + 1e-9;
            let mut d = k0 * (k0 - 1.0) / k1;
            let s = mix(g.s);
            let top = (lb / (0.45 * hh)).clamp(0.0, 1.0);
            let fade = smooth(0.04, 0.14, s) * (1.0 - smooth(0.8, 0.94, s));
            d += self.groove[0] * fade * top * (-(la / (self.groove[1] * ww)).powi(2)).exp();
            d -= 0.045 * fade * top * (-((la.abs() / ww - 0.55) / 0.18).powi(2)).exp();
            if self.papillae > 0.0 {
                d -= self.papillae * top * smooth(0.1, 0.3, s) * self.noise.at(p).max(0.0);
            }
            out = out.min(d);
        }
        out
    }
}
/// Growth lines (sine of a warped phase, amplitude `amp`), fibre streaks and knots with rings.
fn grain_lines(amp: f64, mut phase: f64, warp: f64, fibre: f64, knots: &[(V3, f64)], p: V3) -> f64 {
    let mut k_d = 0.0;
    for (c, r) in knots.iter().copied() {
        let dk = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
        let g = (-(dk / r).powi(2)).exp();
        phase += 0.9 * (-(dk / (2.3 * r)).powi(2)).exp();
        k_d = k_d - 0.05 * g + 0.035 * (2.0 * PI * dk / 0.3).sin() * g;
    }
    amp * (2.0 * PI * (phase + warp)).sin() + 0.03 * fibre + k_d
}

/// Displacement for the chest body: three horizontal planks on every face.
fn body_wood(cfg: &Cfg, z0: f64, seed: u64, rng: &mut Rng) -> impl Fn(V3) -> f64 + use<> {
    let z1 = z0 + 2.0 * HZ;
    let (nw, nf, ns, nc) =
        (Noise3::new(1.6, seed + 20), Noise3::new(0.35, seed + 21), Noise3::new(1.3, seed + 22), Noise3::new(0.6, seed + 23));
    let seams = vec![z0 + 2.3, z0 + 4.6];
    let edges = vec![z0, seams[0], seams[1], z1];
    let aa = V3(std::array::from_fn(|_| rng.uniform(-0.05, 0.06))); // planks standing proud or sunk
    let bx = V3(std::array::from_fn(|_| rng.uniform(-0.05, 0.05))); // warp along the chest
    let by = V3(std::array::from_fn(|_| rng.uniform(-0.04, 0.04)));
    let [gd, gw] = cfg.choose([0.11, 0.12], [0.14, 0.22]);
    let knots = vec![
        (v(1.5, YC - EY, z0 + 3.45), 0.55),
        (v(-1.3, YC - EY, z0 + 1.1), 0.42),
        (v(2.5, YC + EY, z0 + 5.7), 0.5),
        (v(-2.0, YC + EY, z0 + 3.0), 0.45),
        (v(EX, YC + 1.5, z0 + 1.3), 0.5),
        (v(-EX, YC - 1.8, z0 + 5.6), 0.48),
    ];
    let amp = cfg.pick(0.028, 0.02);
    move |p: V3| {
        let s = seams
            .iter()
            .copied()
            .enumerate()
            .map(|(k, sz)| sz + 0.07 * ns.at(v(p[0] * 0.6, p[1] * 0.6, 10.0 * k as f64)))
            .collect::<Vec<_>>();
        let idx = usize::from(p[2] > s[0]) + usize::from(p[2] > s[1]);
        let (lo, hi) = (edges[idx], edges[idx + 1]);
        let rel = 2.0 * (p[2] - lo) / (hi - lo) - 1.0;
        let mut d = -(aa[idx] + bx[idx] * p[0] / EX + by[idx] * (p[1] - YC) / EY) + 0.06 * rel.powi(4);
        for k in 0..2 {
            // seams: uneven gaps
            d = d + gd
                * (0.65 + 0.6 * ns.at(v(p[0] * 0.3, p[1] * 0.3, 20.0 + k as f64)).abs())
                * (-((p[2] - s[k]) / gw).powi(2)).exp();
        }
        let ex = smooth(EX - 0.7, EX, p[0].abs()) * smooth(EY - 0.7, EY, (p[1] - YC).abs());
        let d = d + 0.14 * ex * (0.4 + 0.6 * nc.at(p).abs()); // worn, chipped vertical corners
        let g = grain_lines(
            amp,
            p[2] / 0.42,
            0.9 * nw.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 0.5)),
            nf.at(v(p[0] * 0.15, p[1] * 0.15, p[2])),
            &knots,
            p,
        );
        d + g
    }
}

/// Displacement for the lid: staves along X round the vault, the front skirt as one more plank.
fn lid_wood(cfg: &Cfg, diam: f64, seed: u64, rng: &mut Rng) -> impl Fn(V3) -> f64 + use<> {
    let (yc, a, b) = (-diam / 2.0, diam / 2.0, DOME);
    let rarc = 0.5 * (a + b);
    let (nw, nf, ns) = (Noise3::new(1.6, seed + 30), Noise3::new(0.35, seed + 31), Noise3::new(1.3, seed + 32));
    let seams = [-62.0, -34.0, -8.0, 18.0, 44.0].into_iter().map(f64::to_radians).collect::<Vec<_>>();
    let aa = rng.uniforms(-0.05, 0.06, 6);
    let bx = rng.uniforms(-0.05, 0.05, 6);
    let [gd, gw] = cfg.choose([0.11, 0.12], [0.14, 0.22]);
    let knots = vec![
        (v(2.2, yc + a * (-0.4_f64).sin(), SKIRT + b * (-0.4_f64).cos()), 0.5),
        (v(-3.0, yc + a * 0.6_f64.sin(), SKIRT + b * 0.6_f64.cos()), 0.42),
        (v(1.0, -diam, 0.6), 0.4),
    ];
    let amp = cfg.pick(0.028, 0.02);
    move |p: V3| {
        let (ly, lz) = (p[1] - yc, p[2] - SKIRT);
        let tt = (ly / a).atan2(lz.max(0.0) / b);
        let tt = tt + ly.signum() * (-lz).max(0.0) / rarc;
        let mut idx = 0;
        let we = smooth(EX - 0.6, EX - 0.1, p[0].abs()); // end panels: boards running along Y, no stave seams
        let mut d = 0.0;
        for (k, sk) in seams.iter().copied().enumerate() {
            let skw = sk + 0.025 * ns.at(v(p[0] * 0.6, 3.0 * k as f64, 0.0));
            idx += usize::from(tt > skw);
            d = d
                + (1.0 - we)
                    * gd
                    * (0.65 + 0.6 * ns.at(v(p[0] * 0.3, 7.0 + k as f64, 1.0)).abs())
                    * (-((tt - skw) * rarc / gw).powi(2)).exp();
        }
        let d = d - (aa[idx] + bx[idx] * p[0] / EX);
        let ph = (1.0 - we) * tt * rarc / 0.42 + we * (p[2] / 0.42 + 0.15 * p[1]);
        let g = grain_lines(
            amp,
            ph,
            0.9 * nw.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 0.5)),
            nf.at(v(p[0] * 0.15, p[1], p[2])),
            &knots,
            p,
        );
        d + g
    }
}

/// Dome-head rivet seated on a surface with normal n: size and seat vary a little.
fn rivet(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, n: V3, rng: &mut Rng, r: f64) {
    let across = n.unit().0.map(|x| 1.0 - x.abs());
    let c = c + V3(across.map(|k| rng.uniform(-0.07, 0.07) * k));
    let rr = cfg.r_feature(r * rng.uniform(0.85, 1.12));
    ops.push(add(Sphere(c - n.unit() * rr * rng.uniform(0.15, 0.35), rr), 0.05));
}

fn dented(prim: impl Prim, seed: u64) -> impl Prim {
    let nd = Noise3::new(1.1, seed);
    Displace(prim, move |p: V3| 0.035 * nd.at(p) + 0.03 * nd.at(v(p[0] * 1.7, p[1] * 1.7, p[2] * 1.7)).max(0.0), 0.07)
}

/// Lumpy gum lining along pts: one seamless tube whose radius swells irregularly.
fn gum(pts: &[V3], r: f64, seed: u64) -> impl Prim + use<> {
    let qq = catmull(pts, 6);
    let nz = Noise3::new(0.9, seed);
    let rs = qq.iter().copied().map(|q| r * (1.0 + 0.22 * nz.at(q))).collect::<Vec<_>>();
    Displace(Tube::new(&qq, &rs, false), grain([(0.05, &Arc::new(Noise3::new(0.5, seed + 1)))]), 0.06)
}

/// Curved, raked tooth tube from a root sunk in the gum; broken stubs get a chipped, slanted top.
fn tooth(
    cfg: &Cfg,
    root: V3,
    out: V3,
    inward: V3,
    along: V3,
    ll: f64,
    r0: f64,
    rng: &mut Rng,
    broken: bool,
    fang: bool,
) -> Vec<Op> {
    let (out, inward, along) = (out.unit(), inward.unit(), along.unit());
    let rake = rng.uniform(-0.28, 0.28);
    let curv = rng.uniform(0.15, 0.4) * (if fang { 1.6 } else { 1.0 });
    let rt = if !broken { cfg.r_feature(0.12) } else { cfg.r_feature(0.12).max(0.7 * r0) };
    let start = root - out * 0.45;
    let (mut qq, mut rs) = (Vec::new(), Vec::new());
    for s in linspace(0.0, 1.0, 8) {
        qq.push(start + out * (ll + 0.45) * s + inward * curv * ll * s * s + along * rake * ll * s);
        rs.push(rt + (r0 - rt) * (1.0 - s).powf(if broken { 1.0 } else { 1.25 }));
    }
    let mut ops = vec![add(Tube::new(&qq, &rs, false), 0.12)];
    if broken && !cfg.fdm {
        let tip = qq[qq.len() - 1];
        let n = (out + along * rng.choice(&[-0.7, 0.7]) + inward * 0.3).unit();
        let (u, vv, w) = frame(n, UP);
        let e = 1.05 * r0;
        ops.push(sub(Cuboid(tip - out * 0.12 + n * 0.5, v(e, e, 0.5), 0.0, M3([u, vv, w])), 0.04));
    }
    ops
}

/// Irregular row of teeth from a to b: uneven spacing, length and girth, a few broken stubs, none with x inside `gap`.
fn tooth_row(cfg: &Cfg, a: V3, b: V3, out: V3, inward: V3, rng: &mut Rng, gap: Option<(f64, f64)>, scale: f64) -> Vec<Op> {
    let along = (b - a).unit();
    let total = (b - a).len();
    let (mut broken_ops, mut ops) = (Vec::new(), Vec::new());
    let mut s = rng.uniform(0.2, 0.6);
    while s < total - 0.2 {
        let p = a + along * s + inward.unit() * rng.uniform(-0.08, 0.12);
        if gap.is_none_or(|(lo, hi)| p[0] <= lo || p[0] >= hi) {
            let roll = rng.unit();
            let broken = roll < 0.12;
            let mut ll = if broken {
                rng.uniform(1.0, 1.3)
            } else {
                if roll > 0.82 { rng.uniform(1.9, 2.4) } else { rng.uniform(1.0, 1.85) }
            };
            ll *= scale;
            let r0 = (0.3 + 0.12 * ll + rng.uniform(-0.05, 0.06)).clamp(cfg.pick(0.38, 0.55), 0.62);
            let gum = Ellipsoid(p + out.unit() * 0.1, v(r0 + 0.25, r0 + 0.25, r0 + 0.2), M3::ID);
            let row = if broken { &mut broken_ops } else { &mut ops };
            row.push(add(gum, 0.2));
            row.extend(tooth(cfg, p, out, inward, along, ll, r0, rng, broken, false));
        }
        s += rng.uniform(0.75, 1.45);
    }
    broken_ops.extend(ops);
    broken_ops
}

/// Lid in closed position, lid space (hinge axis = X axis through the origin).
fn lid(cfg: &Cfg, rng: &mut Rng, seed: u64) -> Result<Manifold> {
    let diam = 2.0 * EY;
    let h = cfg.vox(0.095);
    let mut f = Field::new(v(-EX - 1.5, -diam - 1.5, -3.6), v(EX + 1.5, 1.5, SKIRT + DOME + 1.2), h);
    let mut ops = Vec::new();
    let yc = -diam / 2.0;
    ops.push(add(Displace(vault(EX, diam, SKIRT, DOME, 0.0), lid_wood(cfg, diam, seed, rng), 0.45), 0.0));
    // dented iron bands over the vault, rivets
    let tt = cfg.fdm_min(0.28, 0.4);
    for (j, bx) in [-4.3, 4.3].into_iter().enumerate() {
        let band = vault(EX, diam, SKIRT, DOME, tt);
        let slab = Cuboid(v(bx, yc, 2.0), v(0.48, diam, 4.0), 0.12, M3::ID);
        ops.push(add(
            dented(
                Func(
                    move |p: V3| band.at(p).max(slab.at(p)).max(-p[2]),
                    v(bx - 0.6, -diam - 0.6, -0.4),
                    v(bx + 0.6, 0.6, SKIRT + DOME + 0.6),
                ),
                seed + 40 + j as u64,
            ),
            0.0,
        ));
        for ang in [-80.0, -50.0, -20.0, 10.0, 40.0, 70.0] {
            let t = (ang + rng.uniform(-4.0, 4.0)).to_radians();
            let (y, z) = (yc + (diam / 2.0 + tt) * t.sin(), SKIRT + (DOME + tt) * t.cos());
            rivet(cfg, &mut ops, v(bx, y, z), v(0.0, t.sin(), t.cos()), rng, 0.3);
        }
        rivet(cfg, &mut ops, v(bx, -diam - tt, 0.6), v(0.0, -1.0, 0.0), rng, 0.3);
    }
    // corner caps on the four lower corners of the lid
    for sx in [-1.0, 1.0] {
        for y0 in [-diam, 0.0] {
            ops.push(add(
                dented(
                    Cuboid(v(sx * (EX - 0.6), y0 + (if y0 < 0.0 { 0.6 } else { -0.6 }), 0.65), v(0.85, 0.85, 0.85), 0.15, M3::ID),
                    seed + 44,
                ),
                0.0,
            ));
            rivet(
                cfg,
                &mut ops,
                v(sx * (EX - 0.5), y0 + (if y0 < 0.0 { -0.25 } else { 0.25 }), 0.65),
                v(0.0, if y0 < 0.0 { -1.0 } else { 1.0 }, 0.0),
                rng,
                0.28,
            );
        }
    }
    // hasp hanging from the front edge
    ops.push(add(Cuboid(v(0.0, -diam - 0.22, 0.3), v(0.8, cfg.pick(0.3, 0.55), 1.5), 0.2, M3::ID), 0.0));
    ops.push(sub(Cuboid(v(0.0, -diam - 0.5, -0.65), v(0.25, 0.6, 0.38), 0.1, M3::ID), 0.0));
    ops.push(add(Cone(v(-0.55, -diam - 0.3, 1.3), v(0.55, -diam - 0.3, 1.3), cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05));
    // hollow: the inside of the lid is the upper jaw
    let inner = vault(EX - WALL, diam - 2.0 * WALL, SKIRT - 0.2, DOME - 1.0, 0.0);
    ops.push(sub(Func(move |p: V3| inner.at(p + v(0.0, WALL, 0.01)), v(-EX, -diam, -1.0), v(EX, 0.2, SKIRT + DOME)), 0.15));
    // palate: fleshy lining with curved transverse rugae and a median raphe
    let (pal, pw) = (Noise3::new(1.2, seed + 7), Noise3::new(0.9, seed + 8));
    let [per, ra, rw] = cfg.choose([0.95, 0.15, 0.3], [1.3, 0.17, 0.5]);
    let rugae = move |p: V3| {
        let ph = (p[1] - yc) / per + 0.09 * p[0].powi(2) + 0.3 * pw.at(p);
        let ridge = (0.5 + 0.5 * (2.0 * PI * ph).cos()).powi(3) * smooth(EX - WALL - 0.3, 1.5, p[0].abs());
        0.1 * pal.at(p) - ra * ridge - 0.1 * (-(p[0] / rw).powi(2)).exp()
    };
    ops.push(add(
        Displace(Ellipsoid(v(0.0, yc, SKIRT + DOME - 1.6), v(EX - WALL - 0.2, diam / 2.0 - WALL - 0.3, 0.9), M3::ID), rugae, 0.3),
        0.5,
    ));
    // fleshy lining over the inner back skirt (by the hinge), in folds running toward the throat
    let bf = Noise3::new(0.8, seed + 9);
    ops.push(add(
        Displace(
            Ellipsoid(v(0.0, -WALL - 0.05, SKIRT * 0.55), v(EX - WALL - 0.3, 0.5, 1.15), M3::ID),
            move |p: V3| {
                0.1 * bf.at(p) - 0.12 * (0.5 + 0.5 * (2.2 * p[0] + 1.4 * bf.at(v(p[0] * 0.4, p[1], p[2]))).sin()).powi(2)
            },
            0.25,
        ),
        0.45,
    ));
    // lumpy gum linings just inside the rim, teeth pointing down (toward the closed body)
    let gz = 0.15;
    let xi = EX - WALL + 0.1;
    ops.push(add(
        gum(
            &[v(-xi, -diam + WALL - 0.1, gz), v(0.0, -diam + WALL - 0.2, gz + 0.05), v(xi, -diam + WALL - 0.1, gz)],
            0.6,
            seed + 50,
        ),
        0.35,
    ));
    for (sx, s) in [(-1.0, seed + 50), (1.0, seed + 52)] {
        ops.push(add(gum(&[v(sx * xi, -diam + WALL, gz), v(sx * xi, -diam / 2.0, gz), v(sx * xi, -1.6, gz)], 0.6, s), 0.35));
    }
    let down = v(0.0, 0.0, -1.0);
    ops.extend(tooth_row(
        cfg,
        v(-EX + WALL + 0.9, -diam + WALL - 0.1, gz),
        v(EX - WALL - 0.9, -diam + WALL - 0.1, gz),
        down,
        v(0.0, 1.0, 0.0),
        rng,
        None,
        1.0,
    ));
    for sx in [-1.0, 1.0] {
        ops.extend(tooth_row(
            cfg,
            v(sx * xi, -diam + WALL + 1.2, gz),
            v(sx * xi, -2.0, gz),
            down,
            v(-sx, 0.0, 0.0),
            rng,
            None,
            0.9,
        ));
    }
    for sx in [-1.0, 1.0] {
        // long curved fangs at the front corners
        let ll = rng.uniform(2.5, 2.8);
        ops.extend(tooth(
            cfg,
            v(sx * (EX - WALL - 0.4), -diam + WALL + 0.3, gz),
            down,
            v(-sx * 0.4, 1.0, 0.0),
            v(sx, 0.0, 0.0),
            ll,
            0.7,
            rng,
            false,
            true,
        ));
    }
    f.apply_ops(&ops);
    f.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 11;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (rrr, hh, r_top) = base_dims(diam);
    let z0 = hh + LIFT;
    let z1 = z0 + 2.0 * HZ;
    let hinge = v(0.0, YC + EY, z1);
    let rl = rot(-OPEN, 0.0, 0.0);
    let to_world = |p: V3| hinge + rl * p;
    // lid
    let [x, y, z] = rl.0;
    let at = [x, y, z, hinge].map(|c| c.0).concat();
    let lid = lid(cfg, &mut rng, seed)?.transform(&std::array::from_fn(|i| at[i]));
    // body
    let h = cfg.vox(cfg.pick(0.1, 0.105));
    let mut f = Field::new(v(-rrr, -rrr, hh - 0.8), v(rrr, rrr, z1 + 3.0), h);
    let mut ops = Vec::new();
    let tt = cfg.fdm_min(0.28, 0.4);
    ops.push(add(
        Displace(Cuboid(v(0.0, YC, z0 + HZ), v(EX, EY, HZ), 0.35, M3::ID), body_wood(cfg, z0, seed, &mut rng), 0.5),
        0.0,
    ));
    // plank end butt joints, staggered, of uneven width
    for (x, zz, sy) in
        [(-2.2, z0 + 1.15, -1.0), (3.1, z0 + 3.45, -1.0), (-0.6, z0 + 5.75, -1.0), (0.9, z0 + 1.15, 1.0), (-3.0, z0 + 5.75, 1.0)]
    {
        let y = YC + sy * (EY + 0.08);
        let end = v(x + rng.uniform(-0.1, 0.1), y, zz + 0.95);
        let r = cfg.fdm_min(rng.uniform(0.12, 0.18), 0.35);
        ops.push(sub(Cone(v(x, y, zz - 0.95), end, r, r), 0.04));
    }
    // dented iron bands wrapping the body (front, bottom, back), with rivets
    for (j, bx) in [-4.3, 4.3].into_iter().enumerate() {
        ops.push(add(dented(Cuboid(v(bx, YC, z0 + HZ), v(0.48, EY + tt, HZ + tt), 0.12, M3::ID), seed + 60 + j as u64), 0.0));
        for zz in linspace(z0 + 0.7, z1 - 0.7, 4) {
            for sy in [-1.0, 1.0] {
                let c = v(bx, YC + sy * (EY + tt), zz + rng.uniform(-0.12, 0.12));
                rivet(cfg, &mut ops, c, v(0.0, sy, 0.0), &mut rng, 0.3);
            }
        }
    }
    // corner caps
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for zz in [z0 + 0.85, z1 - 0.85] {
                ops.push(add(
                    dented(
                        Cuboid(v(sx * (EX - 0.6), YC + sy * (EY - 0.6), zz), v(0.85 + tt, 0.85 + tt, 0.85 + tt), 0.15, M3::ID),
                        seed + 64,
                    ),
                    0.0,
                ));
                rivet(cfg, &mut ops, v(sx * (EX + tt), YC + sy * (EY - 0.4), zz), v(sx, 0.0, 0.0), &mut rng, 0.28);
                rivet(cfg, &mut ops, v(sx * (EX - 0.4), YC + sy * (EY + tt), zz), v(0.0, sy, 0.0), &mut rng, 0.28);
            }
        }
    }
    // lock plate with keyhole
    let lp = v(0.0, YC - EY - tt, z1 - 1.5);
    ops.push(add(dented(Cuboid(lp, v(1.15, 0.32, 1.25), 0.25, M3::ID), seed + 66), 0.0));
    ops.push(sub(Sphere(v(0.0, lp[1] - 0.25, lp[2] + 0.3), 0.32), 0.0));
    ops.push(sub(Cuboid(v(0.0, lp[1] - 0.25, lp[2] - 0.25), v(0.15, 0.4, 0.45), 0.05, M3::ID), 0.0));
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            rivet(cfg, &mut ops, v(sx * 0.8, lp[1] - 0.3, lp[2] + sz * 0.9), v(0.0, -1.0, 0.0), &mut rng, 0.22);
        }
    }
    // hinge knuckles at the back edge
    for [x0, x1] in [[-5.6, -3.2], [3.2, 5.6]] {
        ops.push(add(Cone(v(x0, hinge[1], z1), v(x1, hinge[1], z1), 0.85, 0.85), 0.1));
    }
    // the mouth: hollow the top of the body
    ops.push(sub(Cuboid(v(0.0, YC, z1 + 0.5), v(EX - WALL, EY - WALL, 3.6), 0.4, M3::ID), 0.0));
    // flesh floor of the mouth folding down into a throat at the back, ridges converging on it
    let fl = Noise3::new(1.1, seed + 3);
    let th = v(0.5, YC + 1.7, z1 - 2.2);
    let floor = move |p: V3| {
        let (dx, dy) = (p[0] - th[0], p[1] - th[1]);
        let (r, ang) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
        let ridges = (0.5 + 0.5 * (ang * 9.0 + 1.5 * fl.at(v(p[0] * 0.5, p[1] * 0.5, p[2]))).sin()).powi(2);
        0.12 * fl.at(p) - 0.16 * ridges * smooth(1.1, 2.0, r) * (-r / 4.0).exp()
    };
    ops.push(add(
        Displace(Ellipsoid(v(0.0, YC + 0.2, z1 - 3.4), v(EX - WALL + 0.1, EY - WALL + 0.1, 1.7), M3::ID), floor, 0.3),
        0.4,
    ));
    ops.push(sub(Ellipsoid(th, v(1.6, 1.1, 1.6), M3::ID), 0.5));
    // lumpy gum linings along the body rim, teeth pointing up
    let gz = z1 - 0.15;
    let xi = EX - WALL + 0.1;
    let yf = YC - EY + WALL - 0.1;
    ops.push(add(gum(&[v(-xi, yf, gz), v(-2.5, yf - 0.05, gz + 0.1), v(0.5, yf, gz), v(xi, yf, gz)], 0.62, seed + 71), 0.35));
    for (sx, s) in [(-1.0, seed + 71), (1.0, seed + 73)] {
        ops.push(add(gum(&[v(sx * xi, yf + 0.1, gz), v(sx * xi, YC, gz + 0.05), v(sx * xi, YC + EY - 1.4, gz)], 0.62, s), 0.35));
    }
    // fleshy lining over the inner back wall, in folds running down into the throat
    let bw = Noise3::new(0.8, seed + 75);
    let back_folds = move |p: V3| {
        0.1 * bw.at(p) - 0.12 * (0.5 + 0.5 * (2.2 * p[0] + 1.4 * bw.at(v(p[0] * 0.4, p[1], p[2] * 0.4))).sin()).powi(2)
    };
    ops.push(add(
        Displace(Ellipsoid(v(0.2, YC + EY - WALL + 0.1, z1 - 1.9), v(EX - WALL - 0.2, 0.55, 1.75), M3::ID), back_folds, 0.25),
        0.45,
    ));

    let up = UP;
    ops.extend(tooth_row(
        cfg,
        v(-EX + WALL + 0.9, yf, gz),
        v(EX - WALL - 0.9, yf, gz),
        up,
        v(0.0, 1.0, 0.0),
        &mut rng,
        Some((-3.9, -1.0)), // the tongue leaves the mouth here
        1.0,
    ));
    for sx in [-1.0, 1.0] {
        ops.extend(tooth_row(
            cfg,
            v(sx * xi, yf + 1.9, gz),
            v(sx * xi, YC + EY - 1.6, gz),
            up,
            v(-sx, 0.0, 0.0),
            &mut rng,
            None,
            0.9,
        ));
    }
    for sx in [-1.0, 1.0] {
        // lower fangs near the corners
        let ll = rng.uniform(2.4, 2.7);
        ops.extend(tooth(
            cfg,
            v(sx * (EX - WALL - 0.4), YC - EY + WALL + 1.1, gz),
            up,
            v(-sx * 0.3, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
            ll,
            0.68,
            &mut rng,
            false,
            true,
        ));
    }
    // tongue: one seamless swept muscle, out over the front rim and curling up off the flagstones
    let tp = vec![
        v(-1.6, YC + 1.0, z1 - 1.9),
        v(-2.4, YC - EY + 1.4, z1 + 0.3),
        v(-2.6, YC - EY - 0.6, z1 + 0.55),
        v(-2.9, YC - EY - 2.4, z1 - 1.0),
        v(-3.2, YC - EY - 3.8, z0 - 0.6),
        v(-2.8, YC - EY - 4.9, hh + 0.5),
        v(-1.2, YC - EY - 5.5, hh + 0.45),
        v(0.5, YC - EY - 5.2, hh + 0.55),
        v(1.3, YC - EY - 4.3, hh + 0.95),
        v(1.2, YC - EY - 3.6, hh + 1.6),
    ];
    let qq = catmull(&tp, 9);
    let n = qq.len();
    let (mut wt, mut ttt) = (Vec::new(), Vec::new());
    for i in 0..n {
        let s = i as f64 / (n as f64 - 1.0);
        let tip = (0.5 * PI * ((s - 0.82) / 0.18).max(0.0).min(1.0)).cos();
        wt.push((1.5 - 0.3 * s + 0.08 * (PI * s).sin()) * (0.4 + 0.6 * tip));
        ttt.push(((0.62 - 0.12 * s) * (0.62 + 0.38 * tip)).max(cfg.pick(0.3, 0.5)));
    }
    let groove = cfg.choose([0.13, 0.2], [0.15, 0.3]);
    ops.push(add(Tongue::new(&qq, &wt, &ttt, groove, cfg.pick(0.05, 0.0), seed + 80), 0.45));
    // pseudopods: muscular flesh tubes squeezed out from under the planks, spreading into lobed gripping pads
    let wr = Arc::new(Noise3::new(0.5, seed + 90));
    for (li, (sx, sy)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
        let j = V3(std::array::from_fn(|_| rng.uniform(-0.2, 0.2)));
        let p0 = v(sx * (EX - 2.0), YC + sy * (EY - 1.6), z0 + 0.8);
        let p1 = v(sx * (EX - 0.7), YC + sy * (EY - 0.5), z0 - 0.15);
        let p2 = v(sx * (EX + 0.7 + j[0]), YC + sy * (EY + 0.4 + j[1]), z0 - 0.6 + 0.5 * j[2]);
        let p3 = v(sx * (EX + 1.2), YC + sy * (EY + 0.7), hh + 0.8);
        let p4 = v(sx * (EX + 1.4), YC + sy * (EY + 0.85), hh + 0.45);
        let lq = catmull(&[p0, p1, p2, p3, p4], 6);
        let m = lq.len() - 1;
        let mut rs = Vec::new();
        for i in 0..m + 1 {
            let s = i as f64 / m as f64;
            rs.push(1.2 - 0.5 * s + 0.12 * (-((s - 0.42) / 0.15).powi(2)).exp() + 0.04 * (7.0 * s + li as f64).sin());
        }
        let wr = wr.clone();
        ops.push(add(
            Displace(Tube::new(&lq, &rs, false), move |p: V3| 0.06 * wr.at(v(p[0] * 0.45, p[1] * 0.45, p[2] * 1.8)), 0.07),
            0.4,
        ));
        // flesh collar bulging out where the limb leaves the wood
        ops.push(add(
            Displace(
                Ellipsoid(p1 + v(0.0, 0.0, 0.1), v(1.55, 1.35, 0.55), M3::ID),
                grain([(0.09, &Arc::new(Noise3::new(0.7, seed + 91 + li as u64)))]),
                0.1,
            ),
            0.45,
        ));
        if !cfg.fdm {
            // raised veins down the outer face
            let phi0 = rng.uniform(0.0, 2.0 * PI);
            let (mut vq, mut vr) = (Vec::new(), Vec::new());
            for i in (0.22 * m as f64) as usize..(0.85 * m as f64) as usize {
                let tng = (lq[i + 1] - lq[i - 1]).unit();
                let (u, vv, _) = frame(tng, UP);
                let phi = phi0 + 1.2 * (3.0 * i as f64 / m as f64).sin();
                vq.push(lq[i] + (u * phi.cos() + vv * phi.sin()) * (rs[i] - 0.1));
                vr.push(cfg.r_feature(0.3));
            }
            ops.push(add(Tube::new(&vq, &vr, false), 0.15));
        }
        // flat spreading pad with irregular lobes, hugging the flagstones
        let yaw = (sy * 0.75).atan2(sx);
        let foot = v(p4[0], p4[1], hh + 0.3);
        ops.push(add(Ellipsoid(foot, v(1.3, 1.05, 0.42), rot(0.0, 0.0, yaw.to_degrees())), 0.45));
        let count = rng.integers(3, 5) as usize;
        let mut offs = rng.sample(5, count);
        offs.sort_unstable();
        let offs = offs.into_iter().map(|i| [-1.05, -0.45, 0.2, 0.8, 1.3][i]).collect::<Vec<_>>();
        for (k, off) in offs.iter().copied().enumerate() {
            let ang = yaw + off + rng.uniform(-0.15, 0.15);
            let dvec = v(ang.cos(), ang.sin(), 0.0);
            let ln = rng.uniform(0.8, 1.45);
            let mut c = foot + dvec * (0.6 + 0.5 * ln);
            let rr = c[0].hypot(c[1]) + 0.55 * ln;
            if rr > r_top - 0.5 {
                let k = (r_top - 0.5 - 0.55 * ln) / c[0].hypot(c[1]);
                c = v(c[0] * k, c[1] * k, c[2]);
            }
            c[2] = hh + 0.26;
            let lobe = v(0.55 * ln, cfg.pick(0.42, 0.55), cfg.pick(0.28, 0.42));
            ops.push(add(Ellipsoid(c, lobe, rot(0.0, 0.0, ang.to_degrees())), 0.35));
            if [0, offs.len() - 1].contains(&k) {
                // hooked spurs on the outer lobes
                let mut tipp = c + dvec * 0.55 * ln;
                if tipp[0].hypot(tipp[1]) > r_top - 0.4 {
                    let k = (r_top - 0.4) / tipp[0].hypot(tipp[1]);
                    tipp = v(tipp[0] * k, tipp[1] * k, tipp[2]);
                }
                let cq =
                    vec![c + v(0.0, 0.0, 0.15), (c + tipp) * 0.5 + v(0.0, 0.0, 0.42), tipp + v(0.0, 0.0, 0.05 - (tipp[2] - hh))];
                ops.push(add(
                    Tube::new(&catmull(&cq, 3), &linspace(0.36, cfg.r_feature(0.15), 7).collect::<Vec<_>>(), false),
                    0.12,
                ));
            }
        }
    }
    let pad = Arc::new(Noise3::new(1.4, seed + 9));
    ops.push(add(
        Displace(Ellipsoid(v(0.0, YC, hh + 0.5), v(EX - 0.8, EY - 0.6, 1.0), M3::ID), grain([(0.12, &pad)]), 0.13),
        0.6,
    ));
    for (sx, s) in [(-1.0, seed + 95), (1.0, seed + 97)] {
        // flesh bulging from under the bottom planks
        ops.push(add(
            Displace(
                Ellipsoid(v(sx * 2.2, YC - EY + 0.6, z0 + 0.25), v(1.7, 0.9, 0.7), M3::ID),
                grain([(0.1, &Arc::new(Noise3::new(0.6, s)))]),
                0.11,
            ),
            0.5,
        ));
    }
    // saliva strands from the upper (lid) teeth down to the lower jaw
    for (x, zl, yb) in [(3.6, -1.5, YC - EY + WALL + 0.2), (-4.6, -1.3, YC - EY + WALL + 0.6)] {
        let top = to_world(v(x, -2.0 * EY + WALL + 0.3, zl));
        let bot = v(x + 0.1, yb, z1 + 0.2);
        let mid = (top + bot) * 0.5 + v(0.0, -0.35, -0.6);
        let r = cfg.r_haft(0.42);
        ops.push(add(Cone(top, mid, r, r * 1.05), 0.1));
        ops.push(add(Cone(mid, bot, r * 1.05, r * 1.2), 0.2));
        ops.push(add(Sphere(mid + v(0.0, 0.0, -0.25), r * 1.45), 0.25));
    }
    // mouth-corner flesh joining the jaws at the back of each side
    for (sx, s) in [(-1.0, seed + 97), (1.0, seed + 99)] {
        let a = v(sx * (EX - WALL + 0.2), YC + EY - 1.3, z1 - 0.2);
        let b = to_world(v(sx * (EX - WALL + 0.2), -2.2, 0.4));
        let mq = (a + b) * 0.5 + v(-sx * 0.25, 0.1, 0.0);
        let mqq = catmull(&[a, mq, b], 5);
        ops.push(add(
            Displace(
                Tube::new(&mqq, &linspace(0.95, 0.75, mqq.len()).collect::<Vec<_>>(), false),
                grain([(0.07, &Arc::new(Noise3::new(0.6, s)))]),
                0.08,
            ),
            0.5,
        ));
    }
    // coins spilled on the floor
    let coin_t = cfg.pick(0.32, 0.5);
    let coins = [
        ((4.6, -7.4), 0.0, 0.0),
        ((5.7, -6.1), 8.0, 0.0),
        ((5.2, -7.0), 0.0, 1.0),
        ((3.4, -8.6), 12.0, 0.0),
        ((-5.6, -6.6), 5.0, 0.0),
        ((-4.6, -8.2), 0.0, 0.0),
        ((-4.6, -8.2), 0.0, 1.0),
        ((-4.4, -8.1), 0.0, 2.0),
        ((6.6, -3.6), 18.0, 0.0),
        ((6.2, -8.0), 0.0, 0.0),
    ];
    for ((x, y), tilt, lev) in coins {
        let tilt = f64::to_radians(tilt);
        let nnn = v(tilt.sin(), 0.0, tilt.cos());
        let c = v(x, y, hh + 0.1 + coin_t + lev * (2.0 * coin_t - 0.02));
        ops.push(add(Disc(c, nnn, 0.95, coin_t, 0.1), 0.0));
        if !cfg.fdm {
            ops.push(sub(Disc(c + v(0.0, 0.0, coin_t + 0.02), UP, 0.55, 0.06, 0.1), 0.0));
        }
    }
    f.apply_ops(&ops);
    let body = f.to_solid()?;
    let m = body.union(&lid);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let out = base.union(&m);
    let head_top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(out, &[("fig_top", head_top)])
}
