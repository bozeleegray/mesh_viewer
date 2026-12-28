//! Ankheg, Large, 50 mm base: reared out of the king's road, spitting acid on a dwarf's shield.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{interp, linspace, modulo, rot, smoothstep, v, M3, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::num::{arclen, Cells};
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{axes, lay, Cubic, Drape, SKEW};
use crate::kits::prims::within;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

static F: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 0.0, 0.0), r: rot(0.0, 0.0, -37.0), s: 1.0 });
const HOLE: [f64; 2] = [0.5, 10.6];
const SPINE: [V3; 6] =
    [v(0.0, -0.6, 22.6), v(0.0, 3.6, 22.0), v(0.2, 7.6, 17.4), v(0.5, 9.8, 11.0), v(0.6, 10.6, 4.0), v(0.6, 10.8, -3.0)];
static HD: LazyLock<Local> =
    LazyLock::new(|| Local { c: F.p(v(0.0, -2.4, 22.6)), r: F.r * rot(27.0, 0.0, 0.0) * rot(0.0, 5.0, 0.0), s: 1.0 });
static DW: LazyLock<Local> = LazyLock::new(|| Local { c: F.p(v(0.4, -16.4, 0.35)), r: F.r * rot(0.0, 0.0, 180.0), s: 1.0 });
const ROW: f64 = 4.3;
const SH_C: V3 = v(0.5, -5.0, 8.4);
static SH_N: LazyLock<V3> = LazyLock::new(|| v(0.06, -0.84, 0.54).unit());
const SH_R: f64 = 4.9;
/// Segmented trunk along `SPINE`: center line, frames (across, dorsal, along), arc length and half axes of the section.
struct Shell {
    line: Cells,
    c: Vec<V3>,
    frame: Vec<M3>,
    s: Vec<f64>,
    /// Half width, and half height above and below.
    size: Vec<[f64; 3]>,
}

const REACH: f64 = 8.6;

impl Shell {
    fn new() -> Shell {
        let places = [0.0, 0.14, 0.36, 0.65, 1.0];
        let sizes = [[3.9, 5.2, 6.1, 5.7, 6.2], [3.4, 4.6, 5.3, 5.0, 5.4], [3.0, 3.9, 4.7, 4.6, 5.0]];
        let curve = Cubic::along(&SPINE.map(|p| F.p(p)));
        let t: Vec<f64> = linspace(0.0, 1.0, 600).collect();
        let c: Vec<V3> = t.iter().map(|&t| curve.at(t).0).collect();
        let dorsal = F.r * v(0.0, 0.72, 0.7);
        let frame = |&t: &f64| {
            let d = curve.at(t).1.unit();
            let n = (dorsal - d * d.dot(dorsal)).unit();
            M3([d.cross(n), n, d])
        };
        let size = |&t: &f64| sizes.map(|q| interp(t, &places, &q));
        Shell {
            line: Cells::new(&c, 1.0),
            s: arclen(&c),
            frame: t.iter().map(frame).collect(),
            size: t.iter().map(size).collect(),
            c,
        }
    }

    /// Point of the smooth trunk at arc length s and angle deg from the dorsal line, raised by lift, the outward
    /// direction and the direction along the trunk.
    fn at(&self, s: f64, deg: f64, lift: f64) -> (V3, V3, V3) {
        let i = (0..self.s.len()).min_by(|&a, &b| (self.s[a] - s).abs().total_cmp(&(self.s[b] - s).abs())).unwrap_or(0);
        let (a, [w, up, down], [b, n, d]) = (deg.to_radians(), self.size[i], self.frame[i].0);
        let o = b * a.sin() * w + n * a.cos() * if deg.abs() < 90.0 { up } else { down };
        (self.c[i] + o + o.unit() * lift, o.unit(), d)
    }
}

/// `Shell` with its plates.
struct Plates {
    trunk: Shell,
    pits: Noise3,
    cfg: Cfg,
}

impl Prim for Plates {
    fn bbox(&self) -> (V3, V3) {
        let c = &self.trunk.c;
        let (lo, hi) = c.iter().fold((c[0], c[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - V3::splat(REACH), hi + V3::splat(REACH))
    }
    fn at(&self, p: V3) -> f64 {
        let (cfg, t) = (&self.cfg, &self.trunk);
        let [(i, far)] = t.line.nearest_within::<1>(p, REACH);
        if far > REACH {
            return 3.0;
        }
        let V3([a, b, g]) = t.frame[i].inv(p - t.c[i]);
        let [w, up, down] = t.size[i];
        let hh = if b > 0.0 { up } else { down };
        let d = ((a / w).hypot(b / hh) - 1.0) * w.min(hh);
        let th = (a / w).atan2(b / hh).to_degrees();
        let at = th.abs();
        let s = t.s[i] + g.clamp(-0.2, 0.2);
        // tergites: rear edge drawn out over the keel and at the sides
        let e = s - 0.7 * (-(th / 16.0).powi(2)).exp() - 0.8 * (-((at - 88.0) / 16.0).powi(2)).exp();
        let e = e - cfg.pick(0.12, 0.0) * (th.to_radians() * 14.0).sin();
        let t = modulo(e / ROW + 0.5, 1.0);
        let band = |x: f64, w: f64| (1.0 - x.abs() / w).clamp(0.0, 1.0);
        let rise = 1.35 * (0.06 + 0.94 * t.powf(0.9));
        let rim = 0.28 * band((1.0 - t) * ROW - 0.55, 0.35) - cfg.pick(0.2, 0.0) * band((1.0 - t) * ROW - 1.15, 0.22);
        let keel = 0.55 * band(at, 7.5) + 0.42 * band(at - 48.0, 6.0);
        let wart = [(22.0_f64, 0.52, 0.85_f64), (68.0, 0.5, 0.8), (35.0, 0.28, 0.5), (11.0, 0.3, 0.45)].map(|(c, tc, rr)| {
            let x2 = ((at - c).to_radians() * w).powi(2) + ((t - tc) * ROW).powi(2);
            0.6 * rr * (1.0 - x2 / rr.powi(2)).clamp(0.0, 1.0).sqrt()
        });
        let h = rise + rim + keel * (PI * t.clamp(0.05, 0.85)).sin() + cfg.pick(1.0, 0.7) * wart.iter().sum::<f64>();
        let h = h - cfg.pick(0.3, 0.0) * (self.pits.at(p) - 0.5).clamp(0.0, 1.0);
        let h = h * smoothstep(0.0, cfg.pick(0.8, 1.0), (1.0 - t) * ROW);
        // belly: narrow plates with folds between them
        let fold = 0.75 * (PI * 2.0 * s / ROW + 0.25 * (th.to_radians() * 4.0).cos()).sin().abs().powf(0.55);
        let fold = fold + 0.2 * band(at - 150.0, 7.0);
        let k = ((at - 103.0) / 8.0 + 0.5).clamp(0.0, 1.0);
        (d - h * (1.0 - k) - fold * k).max(g.abs() - 0.35) * 0.7
    }
}

fn trunk(cfg: &Cfg, f: &mut Field) {
    let ss = Shell::new();
    f.add(Plates { trunk: Shell::new(), pits: Noise3::new(0.6, 77), cfg: *cfg }, 0.0);
    let mut s = ROW * 0.5;
    while s < ss.s[ss.s.len() - 1] - 7.0 {
        // side spines on every plate
        for sd in [-1.0, 1.0] {
            let (p, o, d) = ss.at(s - 0.2, sd * 88.0, 0.4);
            f.add(limb(&[p, p + o * 1.7 + d * 0.8, p + o * 2.5 + d * 2.3], &[1.0, 0.75, cfg.pick(0.3, 0.5)], 5), 0.3);
        }
        s += ROW;
    }
    for (s, deg, tilt) in [(10.4, -28.0, 0.5), (12.6, 24.0, -0.3), (17.5, -60.0, 0.2)] {
        // crossbow bolts
        let (p, o, d) = ss.at(s, deg, 0.0);
        let u = (o + d * tilt - ss.frame[0].0[2] * 0.1).unit();
        let q = p + u * 5.4;
        f.add(Cone(p, q, cfg.pick(0.36, 0.56), cfg.pick(0.36, 0.56)), 0.1);
        let mm = axes(u, SKEW);
        for i in 0..3 {
            let a = 2.0 * PI * i as f64 / 3.0;
            let w = mm.0[0] * a.cos() + mm.0[1] * a.sin();
            f.add(
                FlatCone::new(q - u * 1.9 + w * 0.35, q - u * 0.1 + w * 0.55, 0.45, 0.42, cfg.pick(0.62, 0.95), w).rounded(0.15),
                0.06,
            );
        }
    }
}

/// Jointed leg through root, knee, ankle and foot: flattened segments with a ridge, knobbed joints, spines, claws.
fn leg(cfg: &Cfg, f: &mut Field, pts: [V3; 4], r: f64, claw: Option<V3>) {
    let [root, kn, an, ft] = pts.map(|p| F.p(p));
    let up = (kn - (root + an) / 2.0).unit();
    f.add(Ellipsoid(root, v(r * 1.7, r * 1.7, r * 1.35), axes(kn - root, SKEW)), 0.5);
    // femur: spindle with a ridge along the outer edge
    let d = (kn - root).unit();
    f.add(limb(&[root, root * 0.6 + kn * 0.4 + up * 0.25, kn], &[r * 0.95, r * 1.3, r * 0.8], 7), 0.3);
    let e = (up - d * up.dot(d)).unit();
    f.add(
        limb(&[root * 0.8 + kn * 0.2 + e * r, root * 0.45 + kn * 0.55 + e * r * 1.3, kn + e * r * 0.7], &[0.42, 0.5, 0.42], 6),
        0.12,
    );
    f.add(Sphere(kn, r * 1.02), 0.12);
    f.add(Cone(kn, kn + e * r * 1.3 + d * r * 1.1, r * 0.6, cfg.pick(0.3, 0.5)), 0.2);
    // tibia with a double row of spines on the inside
    let t = (an - kn).unit();
    f.add(limb(&[kn, kn * 0.65 + an * 0.35, an], &[r * 0.72, r * 0.92, r * 0.58], 7), 0.1);
    let inn = -(up - t * up.dot(t)).unit();
    let sd = t.cross(inn);
    for i in 0..5 {
        let c = kn + (an - kn) * (0.25 + 0.7 * i as f64 / 5.0);
        for s in [-1.0, 1.0] {
            let o = (inn * 0.8 + sd * s * 0.7 + t * 0.6).unit();
            f.add(Cone(c + o * r * 0.4, c + o * (r * 0.75 + 1.0), cfg.pick(0.46, 0.58), cfg.pick(0.34, 0.52)), 0.1);
        }
    }
    f.add(Sphere(an, r * 0.78), 0.1);
    // tarsus: three beads, then the claws
    for i in 0..3 {
        let (a, b) = (an + (ft - an) * i as f64 / 3.0, an + (ft - an) * (i as f64 + 1.0) / 3.0);
        f.add(Cone(a, b, r * 0.5, r * 0.62), 0.05);
    }
    let g = (ft - an).unit();
    let cd = claw.map_or((v(g[0], g[1], 0.0) - v(0.0, 0.0, 0.12)).unit(), |claw| (F.r * claw).unit());
    let w = cd.cross(v(0.0, 0.0, 1.0)).unit();
    for s in [-1.0, 1.0] {
        let q = ft + w * s * 0.45;
        let c2 = (cd + w * s * 0.45).unit();
        let drop = claw.map_or(v(0.0, 0.0, -1.0), |_| (F.r * v(0.0, -0.2, -1.0)).unit());
        let n = if claw.is_none() { 1.0 } else { 1.7 };
        f.add(
            limb(
                &[q, q + c2 * 1.4 * n - drop * 0.25, q + c2 * 2.5 * n + drop * 0.35 * n],
                &[r * 0.6, r * 0.46, cfg.pick(0.28, 0.5)],
                6,
            ),
            0.08,
        );
    }
}

/// Point on the ground at the place p of the figure's own frame, raised by lift.
fn rest(f: &Field, p: V3, lift: f64) -> V3 {
    let q = F.p(p);
    lay(f, q[0], q[1], lift, 9.0)
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        // raised to strike; the right one is higher
        let h = if s < 0.0 { 1.8 } else { 0.0 };
        leg(
            cfg,
            f,
            [
                v(s * 4.4, 3.8, 18.2),
                v(s * 11.2, 1.2, 22.8 + h),
                v(s * 13.0, -6.2, 18.6 + 1.5 * h),
                v(s * 11.8, -9.0, 15.8 + 1.5 * h),
            ],
            1.15,
            Some(v(-s * 0.35, -0.75, -0.55)),
        );
        for mut pts in [
            [v(s * 5.0, 6.6, 12.8), v(s * 13.0, 3.6, 15.6), v(s * 14.8, -1.8, 4.8), v(s * 15.6, -3.8, 0.0)],
            [v(s * 5.2, 9.0, 7.6), v(s * 12.2, 11.6, 13.0), v(s * 16.6, 9.0, 4.4), v(s * 18.2, 7.4, 0.0)],
        ] {
            let g = rest(f, pts[3], 0.55);
            pts[3] = v(pts[3][0], pts[3][1], g[2]);
            leg(cfg, f, pts, 1.12, None);
        }
    }
}

/// Compound eye: hexagonal bosses.
fn facets(cfg: &Cfg, e: V3, rad: V3, rr: M3) -> impl Prim + 'static {
    let cfg = *cfg;
    let amp = cfg.pick(0.11, 0.0);
    let fn_ = move |p: V3| {
        let [_, y, z] = rr.inv(p - e).0;
        let k = 2.0 * PI / 0.72;
        -amp * ((k * y).cos() + (k * (0.5 * y + 0.866 * z)).cos() + (k * (0.5 * y - 0.866 * z)).cos()) / 1.5
    };
    Displace(Ellipsoid(e, rad, rr), fn_, 0.3)
}

/// Flared neck shield behind the head: a ribbed, arched plate with a scalloped rim.
fn collar(cfg: &Cfg, p: V3) -> f64 {
    let (u, vv, z) = (p[0], p[1] - 2.7, p[2]);
    let a = u.atan2(vv);
    let rho = ((u / 7.6).powi(2) + (vv / 5.6).powi(2)).sqrt();
    let zc = 4.5 - 0.052 * u * u - 0.028 * vv * vv + 1.5 * smoothstep(0.55, 1.05, rho) * (vv / 3.0 + 0.6).clamp(0.0, 1.0);
    let sc = (4.5 * a).sin().abs();
    let rib = (rho * 1.6 - 0.4).clamp(0.0, 1.0) * (0.42 * sc.powf(0.6) - 0.2) + 0.5 * (-(u / 0.6).powi(2)).exp();
    let edge = (rho - 1.0 + 0.07 * (1.0 - sc)) * 6.6;
    let rim = 0.3 * (1.0 - (edge + 0.55).abs() / 0.45).clamp(0.0, 1.0);
    let top = z - zc - 0.55 - rib - rim;
    smax(smax(top, zc - cfg.pick(0.55, 0.7) - z, 0.25), edge, 0.35) * 0.66
}

fn head(cfg: &Cfg, f: &mut Field) {
    let hh = &*HD;
    let hb = |pp: &[V3], r: &[f64], n: usize| limb(&pp.iter().copied().map(|q| hh.p(q)).collect::<Vec<_>>(), &r, n);
    f.add(hh.ell(v(0.0, 0.6, 0.2), v(4.4, 5.0, 3.6), M3::ID), 0.8);
    f.add(hh.ell(v(0.0, -3.2, -0.1), v(3.6, 3.2, 2.7), M3::ID), 0.7);
    f.add(
        within(
            hh,
            {
                let cfg = *cfg;
                move |p| collar(&cfg, p)
            },
            v(-8.4, -5.4, -1.0),
            v(8.4, 8.8, 7.5),
        ),
        0.25,
    );
    for i in 0..9 {
        // rim spikes
        let a = (-112.0 + 28.0 * i as f64).to_radians();
        let p = v(7.4 * a.sin(), 2.7 + 5.4 * a.cos(), 0.0);
        let vv = p[1] - 2.7;
        let z = 4.5 - 0.052 * p[0].powi(2) - 0.028 * vv * vv + 1.5 * (vv / 3.0 + 0.6).max(0.0).min(1.0) * 0.95;
        let o = v(a.sin(), a.cos(), 0.18);
        let q = v(p[0], p[1], z);
        f.add(Cone(hh.p(q - o * 0.6), hh.p(q + o * 1.7), 0.8, cfg.pick(0.28, 0.5)), 0.2);
    }
    // brow, frons and clypeus
    for s in [-1.0, 1.0] {
        f.add(
            hb(
                &[v(s * 1.0, -5.0, 1.7), v(s * 2.6, -4.4, 2.6), v(s * 4.5, -2.6, 3.3), v(s * 5.6, -0.2, 3.1)],
                &[0.5, 0.7, 0.8, 0.6],
                7,
            ),
            0.2,
        );
        f.add(facets(cfg, hh.p(v(s * 4.2, -2.5, 0.85)), v(2.1, 2.5, 2.2), hh.r * rot(0.0, 0.0, s * 28.0)), 0.05);
        f.add(hb(&[v(s * 2.9, -5.0, 0.0), v(s * 4.7, -3.4, -0.95), v(s * 5.2, -0.8, -0.8)], &[0.45, 0.55, 0.5], 6), 0.2);
        for y in [-0.2, 1.1, 2.4] {
            // creases of the cheek
            f.sub(hb(&[v(s * 4.7, y, 0.8), v(s * 4.5, y + 0.3, -1.0), v(s * 3.4, y + 0.5, -2.6)], &[0.28; 3], 5), 0.2);
        }
    }
    f.add(hb(&[v(0.0, -2.6, 3.0), v(0.0, -4.6, 2.3), v(0.0, -6.0, 0.9)], &[0.6, 0.75, 0.7], 6), 0.35);
    f.add(hh.ell(v(0.0, -6.0, 0.35), v(1.9, 0.9, 0.75), M3::ID), 0.25); // upper lip over the mouth
    f.sub(hh.ell(v(0.0, -6.4, -1.25), v(1.5, 2.0, 0.95), M3::ID), 0.3);
    f.add(hb(&[v(-1.5, -4.8, -2.3), v(0.0, -6.0, -2.6), v(1.5, -4.8, -2.3)], &[0.6, 0.7, 0.6], 6), 0.25);
    for s in [-1.0, 1.0] {
        // sickle mandibles: swollen root, ridge along the outside, three teeth and a hooked tip
        f.add(hh.sphere(v(s * 3.5, -4.6, -1.3), 1.55), 0.3);
        let pp = vec![
            v(s * 3.4, -4.6, -1.3),
            v(s * 5.6, -7.2, -1.3),
            v(s * 5.7, -10.0, -1.3),
            v(s * 4.1, -12.3, -1.5),
            v(s * 1.9, -13.2, -1.8),
        ];
        f.add(hb(&pp, &[1.35, 1.35, 1.12, 0.8, cfg.pick(0.32, 0.5)], 9), 0.15);
        f.add(
            hb(
                &[v(s * 4.6, -5.2, -0.7), v(s * 6.4, -7.6, -0.5), v(s * 6.3, -10.1, -0.6), v(s * 4.6, -12.5, -1.1)],
                &[0.45, 0.45, 0.4, 0.3],
                8,
            ),
            0.15,
        );
        for (q, l) in [(v(5.0, -7.3, -1.3), 1.5), (v(5.0, -8.9, -1.3), 1.9), (v(4.7, -10.5, -1.35), 1.5)] {
            f.add(hh.cone(v(s * q[0], q[1], q[2]), v(s * (q[0] - l), q[1] - 0.5, q[2] - 0.1), 0.7, cfg.pick(0.3, 0.5)), 0.12);
        }
        // palps
        f.add(
            hb(
                &[v(s * 1.7, -5.0, -2.3), v(s * 2.5, -6.6, -3.2), v(s * 2.4, -8.0, -3.0), v(s * 1.8, -9.0, -3.6)],
                &[cfg.pick(0.55, 0.65), 0.55, cfg.pick(0.46, 0.55), cfg.pick(0.5, 0.6)],
                5,
            ),
            0.12,
        );
        f.add(
            hb(
                &[v(s * 2.7, -4.0, -2.6), v(s * 3.9, -5.0, -4.1), v(s * 3.9, -6.2, -4.9)],
                &[0.6, cfg.pick(0.5, 0.58), cfg.pick(0.55, 0.62)],
                5,
            ),
            0.12,
        );
        // antennae: beaded, swept up and back
        let w = if s < 0.0 { 0.4 } else { -0.6 };
        let pp = [
            v(s * 1.5, -4.6, 2.3),
            v(s * 2.5, -6.0, 5.0),
            v(s * 4.4, -4.2, 8.2 + w),
            v(s * 7.2, 0.4, 10.2 + w),
            v(s * 9.6, 5.4, 9.8 + 2.0 * w),
        ]
        .into_iter()
        .map(|q| hh.p(q))
        .collect::<Vec<_>>();
        let ss = Cubic::new(&pp);
        let n = 17;
        f.add(hh.sphere(v(s * 1.5, -4.5, 2.2), 0.85), 0.15);
        for i in 0..n {
            let (a, b) = (ss.at(i as f64 / n as f64).0, ss.at((i as f64 + 1.0) / n as f64).0);
            let r = 0.62 - 0.2 * i as f64 / n as f64;
            f.add(Cone(a, b, cfg.pick(r - 0.12, 0.53), cfg.pick(r, 0.6)), 0.03);
        }
    }
}

/// Jet from the mouth to the point sh of the shield, whose outward normal is nrm.
fn acid(cfg: &Cfg, f: &mut Field, sh: V3, nrm: V3, rng: &mut Rng) {
    let a = HD.p(v(0.0, -5.0, -1.2));
    let b = sh;
    let x = F.r * v(1.0, 0.0, 0.0);
    let c = a * 0.5 + b * 0.5 + F.r * v(0.0, -0.9, 0.9);
    f.add(limb(&[a, c, b], &[1.0, 1.0, 1.5], 9), 0.3);
    for [ph, r] in [[0.0, 0.6], [2.1, 0.55], [4.2, 0.55]] {
        // strands twisted round it
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 9) {
            let q = a * (1.0 - t).powi(2) + c * (2.0 * t * (1.0 - t)) + b * t * t;
            let w = 0.55 + 0.9 * t;
            pp.push(q + x * w * (ph + 5.0 * t).cos() + (b - a).unit().cross(x) * w * (ph + 5.0 * t).sin());
        }
        f.add(limb(&pp, &[r, r * 0.8, r, r * 1.15, r * 0.8, r * 1.2, r, r * 1.2, r], 16), 0.2);
    }
    let mm = axes(nrm, SKEW);
    f.add(Ellipsoid(b + nrm * 0.2, v(2.7, 2.5, 0.9), mm), 0.4);
    for i in 0..cfg.choose(13, 9) {
        // burst
        let t = 2.0 * PI * (i as f64 + rng.uniform(-0.25, 0.25)) / cfg.pick(13.0, 9.0);
        let o = mm.0[0] * t.cos() + mm.0[1] * t.sin();
        let l = rng.uniform(2.6, 4.4);
        let up = rng.uniform(0.3, 1.0);
        let e = b + o * l + nrm * (0.4 + up * 1.7);
        f.add(
            limb(
                &[b + o * 1.4 + nrm * 0.3, b + o * l * 0.7 + nrm * (0.4 + up * 0.7), e],
                &[0.75, cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.55)],
                5,
            ),
            0.2,
        );
        f.add(Sphere(e, rng.uniform(0.52, 0.75)), 0.12);
    }
}

fn shield(cfg: &Cfg, f: &mut Field) -> Local {
    let mm = axes(*SH_N, SKEW);
    let ll = Local { c: DW.p(SH_C), r: DW.r * mm, s: 1.0 };
    let bites = [v(4.6, 1.2, 1.25), v(-2.2, 4.4, 1.15), v(-4.8, -1.8, 1.0), v(3.0, -4.3, 1.0)];
    let grain = cfg.pick(0.09, 0.0);
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let zz = p[2] + 0.035 * r * r;
        let rim = (1.0 - (r - SH_R + 0.55).abs() / 0.6).clamp(0.0, 1.0).powf(0.5);
        let seam = (1.0 - (modulo(p[0] + 0.8, 1.6) - 0.8).abs() / 0.18).clamp(0.0, 1.0);
        let th = cfg.pick(0.5, 0.65) + 0.28 * rim - cfg.pick(0.2, 0.12) * seam * (1.0 - rim)
            + grain * (9.0 * p[0] + 1.5 * (1.3 * p[1]).sin()).sin() * (1.0 - rim);
        let mut d = smax(zz.abs() - th, r - SH_R, 0.2);
        for V3([bx, by, br]) in bites.iter().copied() {
            // eaten through
            let a = (p[1] - by).atan2(p[0] - bx);
            let q = ((p[0] - bx).powi(2) + (p[1] - by).powi(2)).sqrt();
            d = smax(d, br * (1.0 + 0.16 * (5.0 * a).sin()) - q, 0.25);
        }
        d * 0.8
    };
    f.add(within(&ll, fn_, v(-5.2, -5.2, -2.2), v(5.2, 5.2, 1.2)), 0.05);
    for i in 0..12 {
        let a = 2.0 * PI * i as f64 / 12.0 + 0.2;
        let (x, y) = ((SH_R - 0.55) * a.cos(), (SH_R - 0.55) * a.sin());
        if bites.iter().copied().map(|q| (x - q[0]).hypot(y - q[1]) - q[2]).fold(f64::MAX, f64::min) > 0.5 {
            f.add(ll.sphere(v(x, y, -0.035 * (SH_R - 0.5).powi(2) + 0.75), cfg.pick(0.36, 0.45)), 0.05);
        }
    }
    // acid running down the face and off the lower rim
    let down = mm.inv(v(0.0, 0.0, -1.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let sid = v(-down[1], down[0], 0.0);
    for (o, l0, l1) in [(-1.6_f64, 1.0_f64, 4.5_f64), (0.2, 1.5, 4.9), (1.9, 1.0, 4.4)] {
        let pp = linspace(l0, l1, 5)
            .map(|t| ll.p(down * t + sid * (o + 0.25 * (3.0 * t).sin()) + v(0.0, 0.0, 0.75 - 0.035 * (t * t + o * o))))
            .collect::<Vec<_>>();
        let e = pp[pp.len() - 1] + v(0.0, 0.0, -1.7 - 0.5 * o.abs());
        f.add(limb(&[pp, vec![e]].concat(), &[0.6, 0.5, 0.55, 0.6, 0.55, cfg.pick(0.5, 0.6)], 10), 0.15);
        f.add(Sphere(e, 0.68), 0.15);
    }
    ll
}

fn dwarf(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> impl Prim + 'static {
    let ll = &*DW;
    let lb = |pp: &[V3], r: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &r.iter().copied().map(|vv| vv.max(cfg.pick(0.3, 0.5))).collect::<Vec<_>>(),
            n,
        )
    };
    let (hip, ch) = (v(0.0, 0.9, 4.7), v(0.1, 0.0, 8.0));
    // legs: right knee on the road, left foot forward
    f.add(ll.ell(hip, v(2.35, 2.0, 1.7), M3::ID), 0.2);
    for (pp, r) in [
        (vec![v(-1.2, 0.8, 4.2), v(-1.9, -1.0, 1.1)], [1.65, 1.35]),
        (vec![v(-1.9, -0.9, 1.0), v(-2.0, 3.0, 1.0)], [1.2, 1.1]),
        (vec![v(1.2, 0.4, 4.3), v(2.1, -2.7, 4.5)], [1.65, 1.35]),
        (vec![v(2.1, -2.7, 4.4), v(2.2, -2.2, 1.0)], [1.25, 1.1]),
    ] {
        f.add(lb(&pp, &r, 4), 0.2);
    }
    f.add(ll.ell(v(2.2, -3.2, 0.75), v(1.15, 2.0, 0.95), M3::ID), 0.2); // boots
    f.add(ll.ell(v(-2.0, 3.7, 0.8), v(1.05, 1.0, 1.35), M3::ID), 0.2);
    for (c, d) in [(v(2.2, -2.3, 2.5), v(0.0, 0.1, 1.0)), (v(-2.0, 1.7, 1.0), v(0.0, 1.0, 0.0))] {
        // fur cuffs
        let mm = axes(ll.r * d, SKEW);
        for i in 0..10 {
            let a = 2.0 * PI * i as f64 / 10.0;
            let o = mm.0[0] * a.cos() + mm.0[1] * a.sin();
            f.add(Ellipsoid(ll.p(c) + o * 1.1, v(0.55, 0.55, 0.85), mm), 0.08);
        }
    }
    f.add(ll.ell(v(2.15, -3.75, 4.8), v(1.05, 0.7, 1.15), M3::ID), 0.1); // knee plate
                                                                         // mail coat with a skirt
    let ring = cfg.pick(0.13, 0.0);
    let mail = move |p: V3| -ring * (p[0] * 6.2 + 0.4 * (p[2] * 8.5).sin()).sin() * (p[2] * 8.5).sin() * 1.3;
    f.add(
        Displace(
            limb(
                &[ll.p(hip + v(0.0, 0.0, -0.4)), ll.p(hip * 0.5 + ch * 0.5), ll.p(ch), ll.p(ch + v(0.0, -0.1, 1.2))],
                &[2.35, 2.55, 2.7, 1.9],
                7,
            ),
            mail,
            0.2,
        ),
        0.2,
    );
    for i in 0..9 {
        // skirt of leather tabs
        let a = (-160.0 + 40.0 * i as f64).to_radians();
        let o = v(a.sin(), a.cos(), 0.0);
        let p = hip + o.zip(v(2.2, 1.9, 0.0), |a, b| a * b) + v(0.0, 0.0, 0.3);
        f.add(
            FlatCone::new(
                ll.p(p),
                ll.p(p + o * 0.75 + v(0.0, 0.0, -2.2)),
                0.85,
                0.8,
                cfg.pick(0.7, 0.95),
                ll.r * v(o[1], -o[0], 0.0),
            )
            .rounded(0.2),
            0.08,
        );
    }
    f.add(Ring(ll.p(hip + v(0.0, -0.1, 0.75)), (ll.r * (ch - hip).unit()).unit(), 2.3, 0.5), 0.08);
    f.add(ll.cuboid(hip + v(0.0, -2.5, 0.55), v(0.75, 0.35, 0.7), 0.15, M3::ID), 0.05);
    // head tucked behind the shield, looking up
    let hh = Local { c: ll.p(v(-0.5, -0.9, 11.4)), r: ll.r * rot(-20.0, 6.0, 8.0), s: 1.0 };
    let hb = |pp: &[V3], r: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|q| hh.p(q)).collect::<Vec<_>>(),
            &r.iter().copied().map(|vv| vv.max(cfg.pick(0.28, 0.5))).collect::<Vec<_>>(),
            n,
        )
    };
    f.add(hh.ell(v(0.0, 0.0, 0.0), v(1.9, 1.9, 2.0), M3::ID), 0.2);
    for s in [-1.0, 1.0] {
        f.sub(hh.sphere(v(s * 0.75, -1.8, 0.3), 0.5), 0.12);
        f.add(hh.sphere(v(s * 0.75, -1.45, 0.3), 0.48), 0.03);
        f.add(hb(&[v(s * 0.25, -1.9, 0.75), v(s * 0.85, -1.85, 1.0), v(s * 1.5, -1.3, 0.75)], &[0.32, 0.38, 0.3], 4), 0.08);
        f.add(hh.ell(v(s * 1.0, -1.5, -0.45), v(0.55, 0.45, 0.42), M3::ID), 0.12);
    }
    f.add(hh.ell(v(0.0, -2.1, -0.15), v(0.55, 0.65, 0.6), M3::ID), 0.1);
    f.add(hh.ell(v(0.0, -1.2, -1.8), v(1.5, 1.1, 1.3), M3::ID), 0.25);
    f.sub(hh.ell(v(0.0, -2.1, -1.2), v(0.7, 0.7, 0.4), M3::ID), 0.1); // gritted mouth
    for s in [-1.0, 1.0] {
        // moustache
        f.add(
            hb(
                &[v(s * 0.15, -2.2, -0.75), v(s * 1.0, -2.1, -1.1), v(s * 1.8, -1.7, -2.0), v(s * 2.3, -1.6, -2.3)],
                &[0.45, 0.5, 0.42, 0.3],
                7,
            ),
            0.08,
        );
    }
    for i in 0..7 {
        // beard in locks
        let x = (i as f64 - 3.0) * 0.55;
        let w = rng.uniform(-0.2, 0.2);
        f.add(
            hb(
                &[
                    v(x, -1.6 + 0.12 * x * x, -1.9),
                    v(x * 1.1 + w, -2.0 + 0.1 * x * x, -3.2),
                    v(x * 0.8 - w, -1.7 + 0.1 * x * x, -4.5 - rng.uniform(0.0, 0.8)),
                ],
                &[0.62, 0.62, 0.36],
                7,
            ),
            0.06,
        );
    }
    // helm: ribbed dome, brow band, nose guard, wings
    f.add(hh.ell(v(0.0, 0.15, 0.95), v(2.25, 2.25, 1.95), M3::ID), 0.05);
    f.add(Ring(hh.p(v(0.0, 0.1, 0.95)), hh.r.0[2].unit(), 2.15, cfg.pick(0.4, 0.5)), 0.06);
    f.add(
        hb(&[v(0.0, -2.2, 1.1), v(0.0, -1.6, 2.3), v(0.0, 0.2, 2.95), v(0.0, 1.8, 2.3), v(0.0, 2.35, 1.1)], &[0.42; 5], 9),
        0.08,
    );
    f.add(
        hb(&[v(-2.2, 0.1, 1.1), v(-1.6, 0.1, 2.3), v(0.0, 0.2, 2.95), v(1.6, 0.1, 2.3), v(2.2, 0.1, 1.1)], &[0.42; 5], 9),
        0.08,
    );
    f.add(hb(&[v(0.0, -2.35, 1.0), v(0.0, -2.6, 0.2)], &[0.42, 0.36], 3), 0.06);
    f.add(hh.cone(v(0.0, 0.2, 2.9), v(0.0, 0.3, 4.2), 0.6, cfg.pick(0.32, 0.5)), 0.15);
    for s in [-1.0, 1.0] {
        // horns
        f.add(
            hb(
                &[v(s * 1.9, 0.3, 1.5), v(s * 3.1, 0.4, 1.8), v(s * 3.7, 0.2, 2.9), v(s * 3.6, -0.2, 3.9)],
                &[0.8, 0.7, 0.52, 0.3],
                8,
            ),
            0.12,
        );
        f.add(Ring(hh.p(v(s * 2.25, 0.3, 1.55)), (hh.r * v(s, 0.1, 0.25).unit()).unit(), 0.72, cfg.pick(0.28, 0.4)), 0.05);
    }
    // shoulder plates and arms
    let (sl, sr) = (ch + v(2.6, -0.1, 0.9), ch + v(-2.6, 0.2, 0.9));
    let (el, hl) = (v(3.9, -1.9, 7.6), v(1.0, -3.7, 8.0));
    let (er, hr) = (v(-5.2, 1.4, 8.2), v(-5.6, 0.0, 11.0));
    for [sh, e, h] in [[sl, el, hl], [sr, er, hr]] {
        f.add(lb(&[sh, e], &[1.4, 1.15], 4), 0.2);
        f.add(lb(&[e, h], &[1.15, 0.85], 4), 0.12);
        f.add(ll.sphere(h, 0.95), 0.1);
        let d = (h - e).unit();
        for t in [0.35, 0.6, 0.85] {
            // bracer
            f.add(Ring(ll.p(e + (h - e) * t), (ll.r * d).unit(), 1.0 - 0.12 * t, cfg.pick(0.27, 0.4)), 0.06);
        }
        let o = ((sh + e) / 2.0 - ch + v(0.0, 0.0, 1.2)).unit();
        for i in 0..3 {
            // lames over the shoulder
            let c = sh + (e - sh).unit() * (0.95 * i as f64 - 0.2) + o * 0.45;
            f.add(
                Ellipsoid(
                    ll.p(c),
                    v(1.75 - 0.12 * i as f64, 1.75 - 0.12 * i as f64, 0.95),
                    axes(ll.r * (o * (1.0 - 0.18 * i as f64) + (e - sh).unit() * 0.1).unit(), SKEW),
                ),
                0.05,
            );
        }
    }
    // axe drawn back over the shoulder
    let ax = v(-0.22, 0.42, 0.9).unit();
    let (a0, a1) = (hr - ax * 3.2, hr + ax * 5.6);
    f.add(ll.cone(a0, a1, cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6)), 0.05);
    f.add(ll.sphere(a0, 0.8), 0.08);
    f.add(ll.sphere(a1, 0.62), 0.08);
    for i in 0..4 {
        // fingers
        f.add(Ring(ll.p(hr + ax * (0.5 * i as f64 - 0.75)), (ll.r * ax).unit(), cfg.pick(0.6, 0.68), cfg.pick(0.36, 0.4)), 0.05);
    }
    let cfg = *cfg;
    let bl = ax.cross(v(1.0, 0.25, 0.0)).unit();
    let mm = M3([bl, ax.cross(bl), ax]);
    let bb = Local { c: ll.p(a1 - ax * 1.5), r: ll.r * mm, s: 1.0 };
    let blade = move |p: V3| {
        let q = p[0].abs();
        let w = 0.75 + 0.115 * q.powi(2);
        let edge = (q * q + p[2] * p[2] * 0.55).sqrt() - 3.9;
        let th = interp(q, &[0.0, 1.2, 3.0, 3.9], &[0.85, 0.6, 0.5, cfg.pick(0.3, 0.48)]);
        let th = th - cfg.pick(0.14, 0.0) * (1.0 - (((q - 2.0).powi(2) + p[2] * p[2]).sqrt() - 0.7).abs() / 0.18).clamp(0.0, 1.0);
        smax(smax(p[2].abs() - w, p[1].abs() - th, 0.12), edge, 0.12) * 0.75
    };
    f.add(within(&bb, blade, v(-4.1, -1.0, -3.0), v(4.1, 1.0, 3.0)), 0.06);
    // cloak dragged back by the wind of the blast
    let top = [v(-2.7, 1.5, 9.6), v(-1.2, 2.4, 9.9), v(0.8, 2.4, 9.9), v(2.6, 1.4, 9.7)]
        .into_iter()
        .map(|q| ll.p(q))
        .collect::<Vec<_>>();
    let bot = [v(-3.4, 4.6, 0.7), v(-0.8, 6.4, 1.5), v(2.0, 6.2, 0.9), v(4.6, 3.8, 0.6)]
        .into_iter()
        .map(|q| ll.p(q))
        .collect::<Vec<_>>();
    f.add(
        yokai::cloth(
            &cfg,
            &top,
            &bot,
            &Drape {
                wave: 0.5,
                n: 4.0,
                rag: 0.5,
                seed: 1.3,
                belly: -0.4,
                out: ll.r * v(0.0, 1.0, 0.2),
                size: 14.0,
                half: Some(cfg.pick(0.42, 0.6)),
            },
        ),
        0.15,
    );
    f.add(lb(&[v(-2.6, 1.2, 9.7), v(-1.0, 2.0, 10.0), v(1.0, 2.0, 10.0), v(2.6, 1.1, 9.8)], &[0.8, 0.75, 0.75, 0.8], 7), 0.2);
    lb(&[el, SH_C - *SH_N * 0.6], &[1.0, 1.0], 3)
}

fn road(cfg: &Cfg, f: &mut Field, rr: f64, seed: u64) {
    let (nz, fine, earth) = (Noise3::new(1.7, seed), Noise3::new(0.6, seed + 1), heightfield(Style::Earth, seed));
    let (grit, cleft, clods) = (cfg.pick(0.12, 0.0), cfg.pick(0.8, 0.45), cfg.pick(0.25, 0.1));
    let fn_ = move |p: V3| {
        let (wx, wy) = (p[0], p[1]);
        let V3([x, y, _]) = F.r.inv(v(wx, wy, 0.0));
        let (px, py) = (x - HOLE[0], y - HOLE[1]);
        let a = py.atan2(px);
        let q = px.hypot(py) - 8.2 - 0.6 * (5.0 * a + 1.0).sin() - 0.35 * (8.0 * a).sin();
        let verge = ((9.0 + 0.8 * nz.at(v(0.0, y * 0.6, 0.0)) - x.abs()) / 0.8).clamp(0.0, 1.0);
        let way = verge * ((q - 1.8) / 1.2).clamp(0.0, 1.0);
        let h = earth(wx, wy) * 0.9 + 0.35 * nz.at(v(x, y, 0.0));
        // cobbles
        let row = y / 2.15 + 0.12 * (0.8 * x).sin();
        let k = row.floor();
        let u = x / 2.5 + 0.5 * modulo(k, 2.0) + 0.22 * (7.3 * k).sin() + 0.1 * (1.3 * x + 5.0 * k).sin();
        let m = u.floor();
        let r = ((m * 12.9898 + k * 78.233).sin() * 43758.5453).abs().fract();
        let (eu, ev) = ((u - m - 0.5).abs() * 2.0, (row - k - 0.5).abs() * 2.0);
        let cob = 0.75 * (1.0 - (eu.powi(4) + ev.powi(4))).clamp(0.0, 1.0).sqrt() * (0.8 + 0.4 * r)
            + 0.1
            + grit * fine.at(v(x, y, 0.0));
        let h = h * (1.0 - way) + cob * way;
        // the burst: a raised lip, cracks and loose earth
        let h = h + 2.7 * (-(if q > 0.0 { q / 2.4 } else { q / 3.0 }).powi(2)).exp();
        let crack = (1.0 - (4.5 * a + 0.7 * (0.9 * q).sin()).sin().abs() * (q + 10.0) / 0.9).clamp(0.0, 1.0);
        let crack = crack * (1.0 - (q - 3.0).abs() / 4.0).clamp(0.0, 1.0);
        let lump = (-(q / 3.2).powi(2)).exp() * (0.7 * nz.at(v(1.2 * x, 1.2 * y, 0.0)) + clods * fine.at(v(x, y, 0.0)));
        let edge = ((rr - 0.2 - wx.hypot(wy)) / 1.5).clamp(0.0, 1.0).powf(0.7);
        (p[2] - (h - cleft * crack + lump) * edge) * 0.55
    };
    f.add(Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 5.5)), 0.3);
}

/// Pieces of the paving, thrown up with their cobbles on.
fn slabs(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for deg in [-160.0_f64, -128.0, -100.0, -72.0, -46.0, -14.0, 28.0, 62.0, 96.0, 130.0, 164.0] {
        let a = deg.to_radians();
        let rr = 8.3 + rng.uniform(-0.2, 0.8);
        let (x, y) = (HOLE[0] + a.cos() * rr, HOLE[1] + a.sin() * rr);
        if x.hypot(y) > 19.6 {
            continue;
        }
        let o = v(a.cos(), a.sin(), 0.0);
        let t = rng.uniform(25.0, 50.0).to_radians();
        let up = (-o * t.sin() * -1.0 + v(0.0, 0.0, t.cos()) + v(0.0, 0.0, 1.0).cross(o) * rng.uniform(-0.3, 0.3)).unit();
        let n = (o - up * o.dot(up)).unit(); // paved side faces out
        let mm = M3([n.cross(up), n, up]);
        let (w, l) = (rng.uniform(1.7, 2.5), rng.uniform(2.3, 3.1));
        let ph = rng.uniform(0.0, 6.0);
        let cfg = *cfg;
        let slab = move |V3([a, b, c]): V3| {
            let u = c / 1.45 + ph;
            let k = u.floor();
            let vv = a / 1.6 + 0.5 * modulo(k, 2.0) + 0.2 * ph;
            let e = (u - k).min(1.0 - (u - k)).min((vv - vv.floor()).min(1.0 - (vv - vv.floor())));
            let cob = 0.45 * (1.0 - (1.0 - (e / 0.35).clamp(0.0, 1.0)).powi(2)).clamp(0.0, 1.0).sqrt() * smoothstep(-0.4, 0.1, b);
            let j = cfg.pick(1.0, 0.3) * (0.35 * (2.3 * a + ph).sin() + 0.2 * (5.0 * a + ph).sin());
            let back = cfg.pick(0.15, 0.05) * (4.0 * c + ph).sin() * (3.0 * a).sin();
            smax(
                smax(a.abs() - w - 0.25 * (2.1 * c + ph).sin(), (b - 0.35 - cob).max(-1.05 - b - back), 0.3),
                c.abs() - l - j,
                cfg.pick(0.35, 0.7),
            ) * 0.7
        };
        f.add(within(&Local { c: F.p(v(x, y, 2.7)), r: F.r * mm, s: 1.0 }, slab, v(-3.0, -1.5, -3.8), v(3.0, 1.2, 3.8)), 0.12);
    }
    for _ in 0..cfg.choose(28, 15) {
        // loose cobbles and clods
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = 10.8 + rng.normal(0.0, 2.6).abs();
        let (x, y) = (HOLE[0] + a.cos() * rr, HOLE[1] + a.sin() * rr);
        if x.hypot(y) > 22.0 || (x.abs() < 5.0 && y < -9.0) {
            continue;
        }
        let s = rng.uniform(0.55, 1.05);
        let p = rest(f, v(x, y, 0.0), s * 0.3);
        f.add(
            Ellipsoid(p, V3(std::array::from_fn(|_| rng.uniform(0.75, 1.2))) * s, {
                let r = V3(std::array::from_fn(|_| rng.uniform(-60.0, 60.0)));
                rot(r[0], r[1], r[2])
            }),
            0.1,
        );
    }
}

fn tuft(cfg: &Cfg, f: &mut Field, x: f64, y: f64, rng: &mut Rng, s: f64) {
    let p = rest(f, v(x, y, 0.0), 0.1);
    for _ in 0..cfg.choose(8, 5) {
        let a = rng.uniform(0.0, 2.0 * PI);
        let o = v(a.cos(), a.sin(), 0.0);
        let l = s * rng.uniform(2.2, 4.0);
        let q = p + o * rng.uniform(0.2, 0.9);
        f.add(
            limb(
                &[q - v(0.0, 0.0, 0.2), q + o * 0.25 * l + v(0.0, 0.0, 0.65 * l), q + o * 0.75 * l + v(0.0, 0.0, l * 0.95)],
                &[cfg.pick(0.5, 0.65), cfg.pick(0.44, 0.58), cfg.pick(0.34, 0.53)],
                5,
            ),
            0.12,
        );
    }
}

fn milestone(cfg: &Cfg, f: &mut Field, x: f64, y: f64) {
    let p = rest(f, v(x, y, 0.0), 0.0);
    let ll = Local { c: p, r: rot(0.0, 0.0, 14.0) * rot(-6.0, 11.0, 0.0), s: 1.0 };
    let (nz, cfg) = (Noise3::new(1.1, 5), *cfg);
    let fn_ = move |p: V3| {
        let w = 1.9 - 0.03 * p[2];
        let top = (p[0] * p[0] + (p[2] - 5.2).max(0.0).powi(2)).sqrt() - w;
        let chip = 0.9 - ((p[0] - 1.9).powi(2) + (p[2] - 6.3).powi(2) + p[1] * p[1]).sqrt();
        let d = smax(smax(top, p[1].abs() - 1.05, 0.25), chip, 0.15) + cfg.pick(0.12, 0.06) * nz.at(p);
        let panel = smax((p[0] * p[0] + (p[2] - 5.0).max(0.0).powi(2)).sqrt() - w + 0.5, -p[1] - 5.0, 0.1);
        let d = d + (if p[1] < 0.0 { 0.22 * (-panel / 0.2).clamp(0.0, 1.0) } else { 0.0 });
        d.max(-1.0 - p[2]) * 0.8
    };
    f.add(within(&ll, fn_, v(-2.3, -1.4, -1.0), v(2.3, 1.4, 7.6)), 0.15);
    for [a, b] in [
        [[-0.9, 5.4], [-0.5, 3.4]],
        [[-0.1, 5.4], [-0.5, 3.4]],
        [[0.45, 5.4], [0.45, 3.4]],
        [[1.0, 5.4], [1.0, 3.4]],
        [[-0.8, 2.4], [0.9, 2.4]],
    ] {
        // VII over a line
        f.add(ll.cone(v(a[0], -0.95, a[1]), v(b[0], -0.95, b[1]), cfg.pick(0.26, 0.34), cfg.pick(0.26, 0.34)), 0.05);
    }
}

/// Cart wheel, half its rim gone, leaning on the verge.
fn wheel(cfg: &Cfg, f: &mut Field, x: f64, y: f64) {
    let r = 4.4;
    let p = rest(f, v(x, y, 0.0), 0.0);
    let n = v(0.55, -0.35, 0.95).unit();
    let mm = axes(n, SKEW);
    let c = p + v(0.0, 0.0, 2.6);
    let a0 = mm.0[1][2].atan2(mm.0[0][2]); // highest point of the rim
    let pp =
        linspace(a0 + 0.75, a0 + 2.0 * PI - 0.3, 26).map(|t| c + (mm.0[0] * t.cos() + mm.0[1] * t.sin()) * r).collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.62, 0.72); 26], 50), 0.08);
    f.add(limb(&pp.iter().copied().map(|q| q + n * 0.45).collect::<Vec<_>>(), &vec![cfg.pick(0.35, 0.5); 26], 50), 0.08);
    f.add(Cone(c - n * 0.9, c + n * 1.1, 1.05, 0.85), 0.1);
    f.add(Ring(c + n * 0.7, n.unit(), 0.95, cfg.pick(0.28, 0.4)), 0.05);
    for i in 0..8 {
        let t = a0 + 0.4 + 2.0 * PI * i as f64 / 8.0;
        let l = if i == 0 { 2.6 } else { r };
        let o = mm.0[0] * t.cos() + mm.0[1] * t.sin();
        f.add(Cone(c, c + o * l, cfg.pick(0.52, 0.62), cfg.pick(0.42, 0.55)), 0.08);
    }
}

fn pool(cfg: &Cfg, f: &mut Field, x: f64, y: f64, rng: &mut Rng) {
    let p = rest(f, v(x, y, 0.0), 0.0);
    let fn_ = |V3([a, b, c]): V3| {
        let t = b.atan2(a);
        let r = ((a / 1.25).powi(2) + b * b).sqrt() - 2.9 - 0.45 * (3.0 * t + 1.0).sin() - 0.25 * (7.0 * t).sin();
        smax(r, c.abs() - 0.55, 0.5) * 0.7
    };
    f.add(within(&Local { c: v(p[0], p[1], p[2] + 0.1), r: F.r, s: 1.0 }, fn_, v(-5.0, -4.2, -0.6), v(5.0, 4.2, 0.6)), 0.25);
    for _ in 0..cfg.choose(15, 8) {
        let (a, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.0).sqrt());
        let c = F.p(v(x + 3.3 * q * a.cos(), y + 2.5 * q * a.sin(), 0.0));
        let s = rng.uniform(0.4, 0.95);
        f.add(Sphere(v(c[0], c[1], p[2] + 0.55), s), 0.06);
        if !cfg.fdm && s > 0.75 {
            // burst bubble
            f.sub(Sphere(v(c[0], c[1], p[2] + 0.65 + s), s * 0.55), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3939;
    let diam = 50.0;
    let rr = base_dims(50.0).2;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 38.0, cfg.pick(0.12, 0.14));
    road(cfg, &mut f, rr, seed);
    slabs(cfg, &mut f, &mut rng);
    milestone(cfg, &mut f, 15.8, -10.2);
    wheel(cfg, &mut f, -14.6, -12.0);
    for [x, y] in [
        [12.6, -15.8],
        [18.6, -8.2],
        [13.0, -8.2],
        [-19.8, -6.6],
        [-10.6, -18.2],
        [-20.6, 2.6],
        [20.6, 2.4],
        [15.4, 14.2],
        [-15.2, 14.6],
        [-11.4, 18.2],
        [11.0, 18.6],
        [17.6, -12.6],
    ] {
        tuft(cfg, &mut f, x, y, &mut rng, 0.95);
    }
    trunk(cfg, &mut f);
    legs(cfg, &mut f);
    head(cfg, &mut f);
    pool(cfg, &mut f, -0.2, -9.6, &mut rng);
    let fore = dwarf(cfg, &mut f, &mut rng);
    let ll = shield(cfg, &mut f);
    f.add(fore, 0.1);
    acid(cfg, &mut f, ll.p(v(0.0, 0.4, 0.3)), ll.r.0[2], &mut rng);
    figure(yokai::finish(cfg, &mut f, diam, 0.0)?, &[("top", HD.p(v(0.0, 1.6, 5.4))[2])])
}
