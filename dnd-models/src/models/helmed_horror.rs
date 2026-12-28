//! Helmed Horror, Medium, 25 mm base (#1137): a suit of enchanted plate with nobody inside it, risen off the
//! floor of the workshop that made it and hanging in the air on a rising coil of magic, shield up, a rune-cut
//! sword upright in its right gauntlet.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, modulo, rot, v, Pair, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::arms::Plate;
use crate::kits::monster::num::arclen;
use crate::kits::monster::undead::rf;
use crate::kits::parts::{Drum, Slab};
use crate::kits::pose;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Strokes (x0, y0, x1, y1) of the runes on the blade, circle and stones.
const RUNES: [&[[f64; 4]]; 6] = [
    &[[0.0, -0.5, 0.0, 0.5], [0.0, 0.5, 0.45, 0.1]],
    &[[-0.4, -0.5, 0.4, 0.5], [-0.4, 0.5, 0.4, -0.5]],
    &[[-0.3, -0.5, -0.3, 0.5], [-0.3, 0.2, 0.4, 0.5], [-0.3, -0.2, 0.4, 0.1]],
    &[[-0.4, -0.5, 0.0, 0.5], [0.0, 0.5, 0.4, -0.5]],
    &[[0.0, -0.5, 0.0, 0.5], [-0.4, 0.1, 0.4, -0.2]],
    &[[-0.4, 0.5, 0.35, 0.0], [0.35, 0.0, -0.4, -0.5]],
];

/// Heater shield at c, frame m (across, up, front normal): half width w, height from -lo to hi, bent round a vertical
/// cylinder of radius bend, thickness t. grow < 0 gives the field inside the border; `off` moves it forward.
struct Heater {
    c: V3,
    m: M3,
    w: f64,
    hi: f64,
    lo: f64,
    bend: f64,
    t: f64,
    grow: f64,
    off: f64,
}

/// Distance from a sheet with outline d2 and distance to its flat faces d1.
fn plate(d2: f64, d1: f64) -> f64 {
    d2.max(0.0).hypot(d1.max(0.0)) + d2.max(d1).min(0.0)
}

impl Prim for Heater {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.hi.max(self.lo) + self.w * 0.6);
        (self.c - r, self.c + r)
    }
    fn at(&self, p: V3) -> f64 {
        const ROUND: f64 = 0.15;
        let V3([a, b, n]) = self.m.inv(p - self.c);
        let n = n + a * a / (2.0 * self.bend) - self.off; // bent back toward the arm at the sides
        let q = (-(b - 0.15 * self.hi) / (self.lo + 0.15 * self.hi)).clamp(0.0, 1.0);
        let hw = self.w * (1.0 - q.powf(1.9)).max(0.0).sqrt() + 1e-3;
        let side = (a.abs() - hw) * (1.0 - 0.45 * q);
        let top = b - self.hi - 0.35 * ((a / self.w).clamp(-1.0, 1.0) * PI).cos();
        let d2 = (side.max(top) - self.grow).max(-b - self.lo - self.grow);
        plate(d2 + ROUND, n.abs() - self.t / 2.0 + ROUND) - ROUND
    }
}

/// Tapered elliptic drum from a down to b in the frame m: half widths r0 to r1 across, `ratio` times that deep.
struct EllDrum {
    a: V3,
    b: V3,
    r0: f64,
    r1: f64,
    ratio: f64,
    m: M3,
}

impl Prim for EllDrum {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r0.max(self.r1));
        (self.a.min(self.b) - r, self.a.max(self.b) + r)
    }
    fn at(&self, p: V3) -> f64 {
        let l = (self.b - self.a).len();
        let q = self.m.inv(p - self.a);
        let r = self.r0 + (self.r1 - self.r0) * (-q[2] / l).clamp(0.0, 1.0);
        plate((q[0].hypot(q[1] / self.ratio) - r) * self.ratio, (q[2] + l / 2.0).abs() - l / 2.0)
    }
}

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Ops for a sheet of thickness t over the point grid Q[i][j].
fn sheet(qq: &[Vec<V3>], t: f64, k: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for i in 0..qq.len() - 1 {
        for j in 0..qq[0].len() - 1 {
            let (a, b, c, d) = (qq[i][j], qq[i + 1][j], qq[i + 1][j + 1], qq[i][j + 1]);
            for tri in [[a, b, c], [a, c, d]] {
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).len() > 0.001 {
                    ops.push(add(Slab(tri, t), k));
                }
            }
        }
    }
    ops
}

/// One plate of a limb: a tapered drum from a to b with rolled rims and hollowed ends. The dish is cut
/// before the core is added, so the core comes out of an empty socket.
fn lame(cfg: &Cfg, a: V3, b: V3, r0: f64, r1: f64, rim: f64, dish: f64, k: f64) -> Vec<Op> {
    let ax = (b - a).unit();
    let mut ops = vec![add(Drum::new(a, b, r0, r1), k)];
    for (p, r) in [(a, r0), (b, r1)] {
        ops.push(add(Ring(p, ax.unit(), r, rf(cfg, rim)), 0.08));
    }
    for (p, r, sg) in [(a, r0, -1.0), (b, r1, 1.0)] {
        ops.push(sub(
            Ellipsoid(
                p + ax * sg * rf(cfg, rim) * 0.6,
                v((r - 0.45).max(0.3), (r - 0.45).max(0.3), dish + rf(cfg, rim) * 0.6),
                basis(ax, side(ax)),
            ),
            0.06,
        ));
    }
    ops
}

fn side(ax: V3) -> V3 {
    if ax[0].abs() < 0.8 {
        v(1.0, 0.0, 0.0)
    } else {
        v(0.0, 1.0, 0.0)
    }
}

/// Twisted rope of force along pts: a core and two strands wound round it.
fn core_ops(cfg: &Cfg, pts: &[V3], r: f64, twist: f64, k: f64) -> Vec<Op> {
    let qq = spline(pts, 8);
    let ll = arclen(&qq);
    let mut ops = vec![add(Tube::new(&qq, &vec![r; qq.len()], false), k)];
    if cfg.fdm {
        return ops;
    }
    for ph in [0.0, PI] {
        let mut pp = Vec::new();
        for (i, q) in qq.iter().copied().enumerate() {
            let tg = (qq[(i + 1).min(qq.len() - 1)] - qq[i.saturating_sub(1)]).unit();
            let u = tg.cross(side(tg)).unit();
            let vv = tg.cross(u);
            let a = ph + 2.0 * PI * ll[i] / twist;
            pp.push(q + (u * a.cos() + vv * a.sin()) * r * 0.62);
        }
        ops.push(add(Tube::new(&pp, &vec![r * 0.58; pp.len()], false), 0.06));
    }
    ops
}

/// Lick of fire: a seamless tube tapering to a point.
fn tongue(cfg: &Cfg, pts: &[V3], r0: f64, tip: f64, k: f64, ease: f64) -> Op {
    let qq = spline(pts, 6);
    let m = qq.len() - 1;
    let r1 = if !cfg.fdm { tip } else { 0.5 };
    add(
        Tube::new(
            &qq,
            &(0..m + 1).map(|i| r1 + (r0.max(r1) - r1) * (1.0 - (i as f64 / m as f64).powf(ease))).collect::<Vec<_>>(),
            false,
        ),
        k,
    )
}

fn stance(hh: f64) -> Pose {
    Pose {
        scale: 1.02,
        pelvis: v(0.2, 0.7, hh + 20.0),
        pelvis_rot: v(6.0, 0.0, 12.0),
        chest_rot: v(6.0, 0.0, 6.0),
        head_rot: v(4.0, 0.0, -14.0),
        span_mul: 1.12,
        head_scale: 1.0,
        ankle: Sides(v(-1.9, 5.6, hh + 10.3), v(1.7, 0.6, hh + 7.0)),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.1), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-6.4, -4.2, hh + 25.4), v(4.1, -5.4, hh + 24.4)),
        elbow_pole: Sides(v(-1.0, 0.7, -0.9), v(1.0, 0.7, -0.7)),
        ..Pose::default()
    }
}

/// Sugarloaf great helm. Returns (add, cut, late ops, P).
fn helm(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>, Vec<Op>, impl Fn(V3) -> V3) {
    let (s, rr, cc) = (jt.hs, jt.rh, jt.head);
    let pp = move |q: V3| cc + rr * (q * s);
    let ee = |q: V3, r: V3, k: f64| add(Ellipsoid(pp(q), r * s, rr), k);
    let up = rr * UP;
    // barrel pointed crown the face stands forward in a keel
    let mut ops = vec![
        add(Drum::new(pp(v(0.0, -0.1, -2.9)), pp(v(0.0, 0.0, 0.9)), 2.42 * s, 2.3 * s), 0.0),
        ee(v(0.0, 0.0, 0.9), v(2.3, 2.3, 2.75), 0.12),
        add(Cone(pp(v(0.0, 0.0, 2.9)), pp(v(0.0, 0.05, 3.9)), 0.95 * s, 0.4 * s), 0.5),
        ee(v(0.0, -1.55, -1.2), v(1.35, 1.35, 1.75), 0.35),
    ];
    ops.push(add(Cone(pp(v(0.0, -2.72, 1.6)), pp(v(0.0, -2.95, -2.7)), rf(cfg, 0.34), rf(cfg, 0.34)), 0.15));
    ops.push(add(Ring(pp(v(0.0, -0.1, -2.85)), up.unit(), 2.42 * s, rf(cfg, 0.36)), 0.08));
    let mut band = Vec::new();
    for a in linspace(-1.9, 1.9, 19) {
        // brow band over the sight
        band.push(pp(v(2.36 * a.sin(), -2.36 * a.cos() - 0.42 * a.cos().powi(6), 0.95)));
    }
    ops.push(add(Tube::new(&band, &vec![rf(cfg, 0.34); band.len()], false), 0.1));
    let crest = linspace(0.05, PI - 0.35, 17).map(|a| pp(v(0.0, -2.35 * a.cos(), 0.9 + 2.85 * a.sin()))).collect::<Vec<_>>();
    ops.push(add(Tube::new(&crest, &vec![rf(cfg, 0.36); crest.len()], false), 0.12)); // keel over the crown
    ops.push(add(Cone(pp(v(0.0, 2.3, 0.9)), pp(v(0.0, 2.35, -2.7)), rf(cfg, 0.36), rf(cfg, 0.34)), 0.12));
    let mut cut = Vec::new();
    let zs = cfg.pick(0.27, 0.4);
    for sx in [-1.0, 1.0] {
        // the sight: a slit on each side of the keel, angled down to the nose
        let mb = rr * rot(0.0, sx * 9.0, sx * 32.0);
        cut.push(sub(Cuboid(pp(v(sx * 1.05, -2.2, 0.32)), v(0.82, 1.15, zs) * s, 0.08, mb), 0.05));
        cut.push(sub(
            Cuboid(pp(v(sx * cfg.pick(0.6, 0.95), -2.75, -1.0)), v(cfg.pick(0.18, 0.26), 0.85, 1.3) * s, 0.06, rr),
            0.05,
        ));
    }
    if !cfg.fdm {
        for (_, [x, z]) in [[1.5, -0.95], [1.5, -1.6], [1.5, -2.25]].into_iter().enumerate() {
            // breaths on the right side
            let o = pp(v(-x, -1.95, z));
            cut.push(sub(Cone(o + rr * v(0.0, -1.2, 0.0), o + rr * v(0.0, 0.6, 0.0), 0.17 * s, 0.17 * s), 0.03));
        }
    }
    let mut late = Vec::new();
    for sx in [-1.0, 1.0] {
        // points of light behind the sight
        late.push(add(Sphere(pp(v(sx * 0.95, -1.5, 0.3)), cfg.pick(0.34, 0.45) * s), 0.04));
    }
    for a in [-1.55_f64, -1.0, -0.5, 0.5, 1.0, 1.55] {
        // rivets on the band
        late.push(add(Sphere(pp(v(2.5 * a.sin(), -2.5 * a.cos() - 0.4 * a.cos().powi(6), 0.95)), rf(cfg, 0.27)), 0.04));
    }
    // steel feathers swept back from a boss on each side
    let tf = cfg.pick(0.74, 1.1);
    for sx in [-1.0, 1.0] {
        let b = pp(v(sx * 2.35, -0.1, 0.35));
        late.push(add(Ellipsoid(b, v(0.5, 0.95, 0.95) * s, rr), 0.1));
        late.push(add(Sphere(pp(v(sx * 2.8, -0.1, 0.35)), rf(cfg, 0.4)), 0.06));
        for (i, [dy, dz, ln, w]) in [[2.6, 3.6, 1.0, 0.62], [3.4, 2.1, 0.92, 0.58], [3.6, 0.7, 0.8, 0.52]].into_iter().enumerate()
        {
            let e = pp(v(sx * (2.65 + 0.25 * i as f64), -0.1 + dy * ln, 0.35 + dz * ln));
            let wd = (rr * v(0.0, -dz, dy)).unit();
            late.push(add(
                FlatCone::new(b + rr * v(sx * 0.15 * i as f64, 0.2, 0.1), e, w * s, cfg.pick(0.34, 0.5), tf, wd).rounded(0.15),
                0.08,
            ));
            if !cfg.fdm {
                late.push(add(Cone(b, lerp(b, e, 0.85) + rr * v(sx * tf * 0.3, 0.0, 0.0), 0.2, 0.14), 0.05));
                // quill
            }
        }
    }
    (ops, cut, late, pp)
}

/// The binding circle: two raised rings, runes between them, three glyph stones.
fn circle(cfg: &Cfg, hh: f64, r_top: f64) -> Result<Manifold> {
    let z = hh + 0.32;
    let mut gg = vec![
        add(Ring(v(0.0, 0.0, z), UP.unit(), 10.6, cfg.pick(0.42, 0.52)), 0.0),
        add(Ring(v(0.0, 0.0, z), UP.unit(), 7.9, cfg.pick(0.42, 0.52)), 0.0),
    ];
    let n = cfg.choose(15, 12);
    let r = cfg.pick(0.3, 0.42);
    let stones = [-128.0_f64, -14.0, 112.0].into_iter().map(|a| a.to_radians()).collect::<Vec<_>>();
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + 0.12;
        if stones.iter().copied().any(|b| (modulo(a - b + PI, 2.0 * PI) - PI).abs() < 0.24) {
            continue;
        }
        let o = v(a.cos(), a.sin(), 0.0);
        let tg = UP.cross(o);
        let c = o * 9.25 + UP * (z + 0.02);
        for [x0, y0, x1, y1] in RUNES[i % RUNES.len()].iter().copied() {
            gg.push(add(Cone(c + tg * x0 * 1.5 + o * y0 * 1.6, c + tg * x1 * 1.5 + o * y1 * 1.6, r, r), 0.03));
        }
    }
    let mut cut = Vec::new();
    for (i, a) in stones.iter().copied().enumerate() {
        let o = v(a.cos(), a.sin(), 0.0);
        // the glyph faces the middle or the viewer
        let mut mm = M3([UP.cross(o), -o, UP]) * rot(-7.0, 0.0, v(-6.0, 5.0, 9.0)[i]);
        if o[1] > 0.0 {
            mm = M3([UP.cross(-o), o, UP]) * rot(7.0, 0.0, 5.0);
        }
        let c = o * 9.3 + UP * (hh + 1.75);
        gg.push(add(Cuboid(c, v(1.35, 0.55, 2.0), 0.22, mm), 0.05));
        gg.push(add(Ellipsoid(c + mm * v(0.0, 0.0, 1.8), v(1.3, 0.55, 0.85), mm), 0.1));
        gg.push(add(Cuboid(c - UP * 1.6, v(1.7, 0.95, 0.4), 0.15, mm), 0.08));
        for sg in [-1.0, 1.0] {
            let f0 = c + mm * v(0.0, sg * 0.56, 0.35);
            for [x0, y0, x1, y1] in RUNES[if (2 * i + 1) < 6 { 2 * i + 1 } else { 0 }].iter().copied() {
                cut.push(sub(
                    Cone(
                        f0 + mm * v(x0 * 1.5, 0.0, y0 * 2.0),
                        f0 + mm * v(x1 * 1.5, 0.0, y1 * 2.0),
                        cfg.pick(0.17, 0.25),
                        cfg.pick(0.17, 0.25),
                    ),
                    0.03,
                ));
            }
        }
    }
    let mut g = Field::from_ops(&[gg, cut].into_iter().flatten().collect::<Vec<_>>(), cfg.vox(0.11), 0.6);
    g.floor(hh - 0.6);
    g.within(r_top - 0.25);
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1137;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.13, 0.136));
    let mut rng = Rng::new(seed);
    let jt = stance(hh).solve();
    let (s, rcc, rp) = (jt.s, jt.rc, jt.rp);
    let (chest, pel) = (jt.chest, jt.pelvis);
    let pcc = |q: V3| chest + rcc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let (up_c, fwd_c, sd_c) = (rcc * UP, rcc * v(0.0, -1.0, 0.0), rcc * v(1.0, 0.0, 0.0));
    let up_p = rp * UP;
    let rc = cfg.pick(0.62, 0.8); // radius of the core of force
    let (mut ops, mut core) = (Vec::new(), Vec::new());
    // breastplate: deep-chested, keeled, cut off clean at the waist
    ops.push(add(Ellipsoid(pcc(v(0.0, 0.0, 0.2)), v(3.85, 2.85, 3.5) * s, rcc), 0.0));
    ops.push(add(Ellipsoid(pcc(v(0.0, 0.35, 1.7)), v(3.9, 2.35, 1.8) * s, rcc), 0.6));
    ops.push(add(Cone(pcc(v(0.0, -2.75, 1.6)), pcc(v(0.0, -2.6, -2.2)), rf(cfg, 0.42), rf(cfg, 0.42)), 0.35));
    for sx in [-1.0, 1.0] {
        // fluting fanned from the waist
        for (i, x) in [0.85, 1.75].into_iter().enumerate() {
            let (p0, p1) =
                (pcc(v(sx * x * 0.45, -2.55, -2.1)), pcc(v(sx * x * 1.25, -2.55 + 0.35 * i as f64, 1.1 - 0.3 * i as f64)));
            if !cfg.fdm {
                ops.push(add(Cone(p0, p1, 0.24, 0.3), 0.2));
            }
        }
    }
    ops.push(sub(Cuboid(pcc(v(0.0, 0.0, -4.6)), v(5.0, 5.0, 2.0) * s, 0.05, rcc), 0.1));
    // the skirt of the shell turns out
    ops.push(add(
        EllDrum { a: pcc(v(0.0, 0.0, -1.7)), b: pcc(v(0.0, 0.0, -2.6)), r0: 2.5 * s, r1: 3.05 * s, ratio: 0.75, m: rcc },
        0.25,
    ));
    ops.push(sub(Ellipsoid(pcc(v(0.0, 0.0, -2.7)), v(2.15, 1.45, 0.85) * s, rcc), 0.1)); // hollow inside
                                                                                         // rolled waist edge following the shell
    let ring = linspace(0.0, 2.0 * PI, 40).map(|a| pcc(v(3.0 * a.sin(), -2.22 * a.cos(), -2.55))).collect::<Vec<_>>();
    ops.push(add(Tube::new(&ring, &vec![rf(cfg, 0.38); 40], false), 0.12));
    // gorget: three stacked rings under the helm, open at the top
    let nk = jt.neck;
    for (i, r) in [2.35, 2.1, 1.9].into_iter().enumerate() {
        let p = nk + up_c * (-0.75 + 0.62 * i as f64) * s;
        ops.push(add(Drum::new(p - up_c * 0.35 * s, p + up_c * 0.3 * s, (r + 0.12) * s, (r - 0.05) * s), 0.06));
        ops.push(add(Ring(p + up_c * 0.3 * s, up_c.unit(), (r - 0.05) * s, rf(cfg, 0.3)), 0.05));
    }
    ops.push(sub(Ellipsoid(nk + up_c * 1.1 * s, v(1.35, 1.35, 0.8) * s, rcc), 0.06));
    // fauld: four flaring lames, hollow above and below, two tassets
    for i in 0..4 {
        let z = 1.55 - 0.85 * i as f64;
        let (r0, r1) = (2.35 + 0.28 * i as f64, 2.62 + 0.3 * i as f64);
        ops.push(add(
            EllDrum { a: pp(v(0.0, 0.05, z)), b: pp(v(0.0, 0.05, z - 0.95)), r0: r0 * s, r1: r1 * s, ratio: 0.8, m: rp },
            0.05,
        ));
        let rg =
            linspace(0.0, 2.0 * PI, 40).map(|a| pp(v(r1 * a.sin(), 0.05 - r1 * 0.8 * a.cos(), z - 0.92))).collect::<Vec<_>>();
        ops.push(add(Tube::new(&rg, &vec![rf(cfg, 0.3); 40], false), 0.06));
    }
    ops.push(sub(Ellipsoid(pp(v(0.0, 0.05, 1.75)), v(1.75, 1.3, 0.8) * s, rp), 0.08));
    ops.push(sub(Ellipsoid(pp(v(0.0, 0.05, -2.2)), v(2.6, 2.0, 1.2) * s, rp), 0.12));
    let tp = cfg.pick(0.7, 1.05);
    for sx in [-1.0, 1.0] {
        let (hp, kn) = (jt.hip[sx], jt.knee[sx]);
        let ax = (kn - hp).unit();
        let nq = (v(sx * 0.45, -1.0, 0.0).unit() - ax * ax.dot(v(sx * 0.45, -1.0, 0.0).unit())).unit();
        let uu = ax.cross(nq);
        for i in 0..3 {
            let c = hp + nq * (2.25 + 0.12 * i as f64) * s + ax * (0.9 + 1.15 * i as f64) * s;
            ops.push(add(Cuboid(c, v(1.5 * s - 0.14 * i as f64, 0.72 * s, tp / 2.0), 0.2, M3([uu, ax, nq])), 0.1));
            ops.push(add(
                Cone(
                    c + ax * 0.62 * s - uu * (1.15 - 0.14 * i as f64) * s,
                    c + ax * 0.62 * s + uu * (1.15 - 0.14 * i as f64) * s,
                    rf(cfg, 0.3),
                    rf(cfg, 0.3),
                ),
                0.08,
            ));
        }
    }
    // legs
    let (mut sole, mut toe_tip) = (Pair([V3::default(); 2]), Pair([V3::default(); 2]));
    for sx in [-1.0, 1.0] {
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let (axt, axs) = ((kn - hp).unit(), (an - kn).unit());
        ops.extend(lame(cfg, lerp(hp, kn, 0.2), lerp(hp, kn, 0.78), 1.72 * s, 1.34 * s, 0.3, 0.35, 0.0)); // cuisse
        let kf = ((kn - hp).unit() - (an - kn).unit()).unit(); // toward the outside of the bend
        ops.push(add(Ellipsoid(kn + kf * 0.35 * s, v(1.2, 1.2, 1.25) * s, basis(axt, kf)), 0.0)); // poleyn
        ops.push(add(
            Cone(kn + kf * 1.1 * s - axs * 0.7 * s, kn + kf * 1.75 * s + axs * 0.1, rf(cfg, 0.34), rf(cfg, 0.42)),
            0.15,
        ));
        let mut lat = axt.cross(kf).unit() * 1.0;
        if (lat[0] * sx) < 0.0 {
            lat = -lat;
        }
        for (_, a) in [-0.55, 0.0, 0.55].into_iter().enumerate() {
            // fan wing
            let d = (lat * 0.55 - kf * 0.8 + axs * a * 1.3).unit();
            ops.push(add(
                FlatCone::new(
                    kn + lat * 0.8 * s,
                    kn + lat * 1.15 * s + d * 1.35 * s,
                    rf(cfg, 0.42),
                    rf(cfg, 0.3),
                    cfg.pick(0.62, 1.05),
                    d.cross(lat),
                )
                .rounded(0.15),
                0.1,
            ));
        }
        ops.push(sub(Ellipsoid(kn - kf * 1.1 * s, v(0.95, 0.8, 0.95) * s, basis(axt, kf)), 0.1)); // open behind the knee
        ops.extend(lame(cfg, lerp(kn, an, 0.2), lerp(kn, an, 0.93), 1.4 * s, 1.0 * s, 0.3, 0.35, 0.0)); // greave
        let fr = (kf - axs * kf.dot(axs)).unit();
        ops.push(add(
            Cone(lerp(kn, an, 0.24) + fr * 1.35 * s, lerp(kn, an, 0.88) + fr * 1.0 * s, rf(cfg, 0.34), rf(cfg, 0.3)),
            0.2,
        ));
        ops.push(add(Ellipsoid(lerp(kn, an, 0.42) - fr * 0.45 * s, v(1.1, 1.0, 1.9) * s, basis(axs, fr)), 0.25)); // calf
                                                                                                                  // sabaton
                                                                                                                  // hanging toes
                                                                                                                  // down:
                                                                                                                  // overlapping
                                                                                                                  // lames to a
                                                                                                                  // long point
        let td = (fr * 0.62 + axs * 0.8).unit();
        let nf = (fr - td * fr.dot(td)).unit();
        let a0 = an + axs * 0.55 * s;
        ops.push(add(Ellipsoid(a0 - fr * 0.4 * s, v(1.05, 1.0, 1.05) * s, basis(td, nf)), 0.1)); // heel
        ops.push(add(Cone(a0 + td * 0.2 * s, a0 + td * 2.9 * s - nf * 0.3 * s, 0.85 * s, 0.62 * s), 0.1));
        for i in 0..5 {
            let r = (1.3 - 0.13 * i as f64) * s;
            let c = a0 + td * (0.3 + 0.66 * i as f64) * s + nf * (0.12 - 0.05 * i as f64);
            ops.push(add(Ellipsoid(c, v(r, r * 0.86, 0.6 * s), basis((td + nf * 0.25).unit(), nf)), 0.05));
        }
        ops.push(add(Cone(a0 + td * 2.9 * s - nf * 0.2, a0 + td * 4.9 * s + nf * 0.05, 0.7 * s, rf(cfg, 0.28)), 0.15));
        toe_tip[sx] = a0 + td * 4.4 * s;
        sole[sx] = a0 + td * 1.4 * s - nf * 0.4 * s;
        core.extend(core_ops(
            cfg,
            &[lerp(hp, kn, -0.05), lerp(hp, kn, 0.55), kn, lerp(kn, an, 0.5), an + axs * 0.4],
            rc,
            2.6,
            0.1,
        ));
    }
    // arms
    for sx in [-1.0, 1.0] {
        let (sh, el, wr, hd) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx], jt.hand[sx]);
        let (ax, axf) = ((el - sh).unit(), (wr - el).unit());
        ops.extend(lame(cfg, lerp(sh, el, 0.42), lerp(sh, el, 0.83), 1.2 * s, 1.06 * s, 0.28, 0.35, 0.0)); // rerebrace
        let be = if (ax - axf).len() > 0.1 { (ax - axf).unit() } else { -fwd_c };
        ops.push(add(Ellipsoid(el + be * 0.25 * s, v(1.05, 1.05, 1.05) * s, M3::ID), 0.0)); // couter
        ops.push(add(Cone(el + be * 0.9 * s, el + be * 1.75 * s, 0.6 * s, rf(cfg, 0.3)), 0.2));
        let mut wn = if ax.cross(axf).len() > 0.15 { ax.cross(axf).unit() } else { sd_c * sx };
        if (wn[0] * sx) < 0.0 {
            wn = -wn;
        }
        ops.push(add(Ellipsoid(el + wn * 0.75 * s, v(1.35, 1.35, cfg.pick(0.42, 0.58)) * s, basis(wn, be)), 0.12));
        ops.push(add(Sphere(el + wn * 1.05 * s, rf(cfg, 0.42)), 0.08));
        ops.push(sub(Ellipsoid(el - be * 1.0 * s, v(0.8, 0.8, 0.8) * s, M3::ID), 0.1));
        // vambrace flaring to the wrist
        ops.extend(lame(cfg, lerp(el, wr, 0.3), lerp(el, wr, 0.95), 1.0 * s, 1.12 * s, 0.28, 0.35, 0.0));
        core.extend(core_ops(cfg, &[lerp(sh, el, 0.1), lerp(sh, el, 0.6), el, lerp(el, wr, 0.5), wr, hd], rc * 0.92, 2.6, 0.1));
        // pauldron: four lames fanned down the arm, a standing guard at the neck
        let out = (rcc * v(sx * 1.0, -0.05, 0.75)).unit();
        let pc = sh + out * 0.45 * s;
        for i in 0..4 {
            let d = lerp(out, ax, 0.08 + 0.27 * i as f64).unit();
            let c = sh + d * (0.35 + 0.28 * i as f64) * s;
            let r = (2.2 - 0.17 * i as f64) * s;
            ops.push(add(Ellipsoid(c, v(r, r * 1.02, 0.95 * s), basis(d, fwd_c)), 0.05));
            let u = d.cross(side(d)).unit();
            let vv = d.cross(u);
            let rg = linspace(0.0, 2.0 * PI, 28).map(|a| c + (u * a.cos() + vv * a.sin()) * r * 0.98).collect::<Vec<_>>();
            ops.push(add(Tube::new(&rg, &vec![rf(cfg, 0.27); 28], false), 0.05));
        }
        ops.push(add(Ellipsoid(pc + out * 0.45 * s, v(1.75, 1.8, 1.0) * s, basis(out, fwd_c)), 0.1));
        ops.push(add(Sphere(pc + out * 1.4 * s, rf(cfg, 0.55)), 0.12));
        let g0 = pcc(v(sx * 2.75, 0.0, 3.55));
        let gu = linspace(-1.0, 1.0, 7)
            .map(|t| g0 + rcc * v(-sx * 0.35 * (1.0 - t.abs()), 1.75 * t, 0.55 * (1.0 - t * t)) * s)
            .collect::<Vec<_>>();
        let gd = gu.iter().copied().map(|q| q - up_c * 1.4 * s + sd_c * sx * 0.25).collect::<Vec<_>>();
        ops.extend(sheet(&[gd, gu.clone()], cfg.pick(0.66, 1.05), 0.08));
        ops.push(add(Tube::new(&gu, &vec![rf(cfg, 0.34); 7], false), 0.06));
    }
    let (hop, hcut, mut hlate, ph) = helm(cfg, &jt);
    // sword: upright in the right gauntlet, leaning a little out and back
    let hr = jt.hand[-1.0];
    let u = v(-0.16, 0.1, 1.0).unit();
    let wd = (v(1.0, -0.6, 0.0) - u * v(1.0, -0.6, 0.0).dot(u)).unit();
    let nb = u.cross(wd);
    let g = hr + u * 1.55;
    let lb = 12.4;
    let hw = 1.02;
    let mut sw = vec![add(
        Plate::new(
            g,
            u,
            wd,
            &[
                [0.0, -hw * 0.95],
                [lb * 0.55, -hw * 0.82],
                [lb * 0.8, -hw * 0.9],
                [lb, -cfg.pick(0.05, 0.4)],
                [lb, cfg.pick(0.05, 0.4)],
                [lb * 0.8, hw * 0.9],
                [lb * 0.55, hw * 0.82],
                [0.0, hw * 0.95],
            ],
            cfg.pick(0.8, 1.2),
            Some(cfg.pick(0.28, 0.8)),
            0.6,
            Some(&[true, true, true, true, true, true, true, false]),
            0.05,
        ),
        0.0,
    )];
    if !cfg.fdm {
        for i in 0..6 {
            // runes cut down both faces
            for sg in [-1.0, 1.0] {
                let c = g + u * (1.4 + 1.35 * i as f64) + nb * sg * 0.44;
                for [x0, y0, x1, y1] in RUNES[i % RUNES.len()].iter().copied() {
                    sw.push(sub(Cone(c + wd * x0 * 0.62 + u * y0 * 0.8, c + wd * x1 * 0.62 + u * y1 * 0.8, 0.11, 0.11), 0.02));
                }
            }
        }
    }
    let q = linspace(-2.3, 2.3, 9).map(|x| g + wd * x + u * (0.1 + 0.13 * x * x - 0.15)).collect::<Vec<_>>();
    sw.push(add(
        Tube::new(&q, &[[vec![rf(cfg, 0.42)], vec![rf(cfg, 0.36); 7]].concat(), vec![rf(cfg, 0.42)]].concat(), false),
        0.05,
    ));
    for e in [q[0], q[q.len() - 1]] {
        sw.push(add(Sphere(e, rf(cfg, 0.5)), 0.05));
    }
    sw.push(add(Ellipsoid(g, v(0.75, 0.55, 0.55), M3([wd, nb, u])), 0.08));
    sw.push(add(Cone(g, hr - u * 1.6, cfg.r_haft(0.46), cfg.r_haft(0.46)), 0.04));
    sw.push(add(Ellipsoid(hr - u * 2.1, v(0.78, 0.6, 0.72), M3([wd, nb, u])), 0.08));
    let (mut fr_b, fr_d) = pose::fist(cfg, hr, u, v(-1.0, 0.25, 0.0), s * 1.14);
    // shield on the left forearm
    let (el, wr, hl) = (jt.elbow[1.0], jt.wrist[1.0], jt.hand[1.0]);
    let nsh = v(0.42, -1.0, 0.1).unit();
    let ush = (UP + v(0.1, 0.0, 0.0) - nsh * (UP + v(0.1, 0.0, 0.0)).dot(nsh)).unit();
    let ms = M3([ush.cross(nsh), ush, nsh]);
    let cs = lerp(wr, hl, 0.6) + nsh * 1.65 + ush * 0.1 + ms.0[0] * 0.5;
    let t = cfg.pick(0.72, 1.1);
    let field = |t: f64, grow: f64, off: f64| Heater { c: cs, m: ms, w: 3.55, hi: 3.6, lo: 5.6, bend: 7.0, t, grow, off };
    // sunk field: leaves a raised border
    let mut shd = vec![add(field(t + 0.42, 0.0, 0.0), 0.0), sub(field(0.6, -0.62, t / 2.0 + 0.42), 0.04)];
    let star = cs + ush * 0.35 + nsh * (t / 2.0 - 0.02);
    for i in 0..8 {
        let a = PI * i as f64 / 4.0 + PI / 2.0;
        let d = ms.0[0] * a.cos() + ush * a.sin();
        let ln = if i % 2 == 0 { 2.5 } else { 1.7 };
        shd.push(add(
            FlatCone::new(
                star,
                star + d * ln - nsh * (d.dot(ms.0[0]) * ln).powi(2) / 14.0,
                0.62,
                cfg.pick(0.12, 0.5),
                cfg.pick(0.5, 0.7),
                d.cross(nsh),
            )
            .rounded(0.12),
            0.05,
        ));
    }
    shd.push(add(Ellipsoid(star, v(0.85, 0.85, 0.62), ms), 0.1));
    shd.push(add(Cone(cs - nsh * 0.3, hl, 0.7, 0.6), 0.1)); // grip and enarme behind the board
    shd.push(add(Cone(lerp(el, wr, 0.75), cs - nsh * 0.2 + ms.0[0] * 0.9, 0.6, 0.6), 0.1));
    let (fl_b, fl_d) = pose::fist(cfg, hl, ush, -nsh * 0.2 + v(1.0, 0.0, 0.0), s * 1.05);
    // cape: streaming back and to its right, folds deepening to a torn hem
    let (nu, nv) = (13, 12);
    let dirs = v(-0.12, 0.52, -0.85).unit();
    let mut qq = Vec::new();
    let tear = (0..nu + 1).map(|_| rng.uniform(0.72, 1.0)).collect::<Vec<_>>();
    for i in 0..nu + 1 {
        let a = -1.0 + 2.0 * i as f64 / nu as f64;
        let top = pcc(v(3.1 * a, 2.05 - 0.55 * a * a, 2.75 - 0.25 * a * a));
        let mut row = Vec::new();
        for j in 0..nv + 1 {
            let vv = j as f64 / nv as f64 * tear[i];
            let lift = v(0.0, 1.0, 0.75) * 2.3 * vv * vv; // the wind of the spell gets under the hem
            let fold = 0.75 * vv.powf(0.8) * (a * 7.2 + 2.2 * vv).sin();
            row.push(top + dirs * 14.4 * vv + lift + v(a * 1.7 * vv - 1.5 * vv * vv, 0.0, 0.0) + v(0.15, 0.75, 0.62) * fold);
        }
        qq.push(row);
    }
    let tc = cfg.pick(0.66, 1.05);
    let mut cape = sheet(&qq, tc, 0.12);
    let hem = qq.iter().map(|r| r[r.len() - 1]).collect::<Vec<_>>();
    cape.push(add(Tube::new(&hem, &vec![tc * 0.5 + 0.06; hem.len()], false), 0.05));
    for sx in [-1.0, 1.0] {
        // clasps
        cape.push(add(Ellipsoid(pcc(v(sx * 2.7, 1.6, 2.75)), v(0.6, 0.6, 0.55), rcc), 0.1));
    }
    // the core inside the trunk, and the force that lifts it
    core.extend(core_ops(
        cfg,
        &[pp(v(0.0, 0.0, -0.6)), pp(v(0.0, 0.0, 1.2)), pcc(v(0.0, 0.0, -3.0)), pcc(v(0.0, 0.0, -1.0))],
        rc * 1.75,
        3.4,
        0.1,
    ));
    core.extend(core_ops(cfg, &[pcc(v(0.0, 0.1, 1.5)), nk, ph(v(0.0, 0.0, -1.5))], rc * 1.5, 2.6, 0.1));
    for i in 0..5 {
        // licks of it escaping at the waist and neck
        let a = 2.0 * PI * i as f64 / 5.0 + 0.4;
        let o = rp * v(a.cos(), 0.75 * a.sin(), 0.0);
        let b = pp(v(0.0, 0.0, 1.5)) + o * 1.1 * s;
        core.push(tongue(
            cfg,
            &[b, b + o * 0.9 + up_p * 0.6, b + o * 1.5 + up_p * 1.7 - UP.cross(o) * 0.5],
            0.5,
            0.25,
            0.12,
            1.3,
        ));
    }
    let sole = sole[1.0];
    let g0 = v(sole[0] * 0.4, 0.6, hh - 0.2);
    core.extend(core_ops(
        cfg,
        &[g0, g0 + v(0.5, -0.5, 1.6), lerp(g0, sole, 0.72) + v(-0.3, 0.3, 0.0), sole],
        cfg.pick(0.95, 1.05),
        3.4,
        0.1,
    ));
    let rt = toe_tip[-1.0];
    core.extend(core_ops(
        cfg,
        &[g0 + v(-0.4, 0.4, 0.3), g0 + v(-1.9, 0.8, 1.6), rt + v(0.3, 0.3, -1.2), rt - v(0.0, 0.0, 0.0)],
        cfg.pick(0.72, 0.85),
        3.0,
        0.1,
    ));
    for i in 0..3 {
        // strands spiralling in from the circle and up round the feet
        let a0 = 2.0 * PI * i as f64 / 3.0 + 0.9;
        let mut ppp = Vec::new();
        for tt in linspace(0.0, 1.0, 13) {
            let a = a0 + 5.0 * tt;
            let r = 6.6 * (1.0 - tt).powf(1.5) + 1.7 + 0.5 * tt;
            ppp.push(v(g0[0] + r * a.cos(), g0[1] + r * a.sin(), hh + 0.05 + 8.6 * tt.powf(1.7)));
        }
        core.push(tongue(cfg, &ppp, cfg.pick(0.62, 0.75), 0.3, 0.12, 2.6));
    }
    for i in 0..7 {
        // low flames standing on the floor round the foot of the column
        let a = 2.0 * PI * i as f64 / 7.0;
        let o = v(a.cos(), a.sin(), 0.0);
        let b = g0 + o * 1.5;
        core.push(tongue(
            cfg,
            &[b, b + o * 0.9 + UP * 0.7, b + o * 1.25 + UP.cross(o) * 0.6 + UP * (1.7 + 0.5 * (i % 2) as f64)],
            0.62,
            0.25,
            0.12,
            1.3,
        ));
    }
    // plume of fire from the crown
    let mut pl = Vec::new();
    let (bk, uh) = (jt.rh * v(0.0, 1.0, 0.0), jt.rh * UP);
    let sdh = jt.rh * v(1.0, 0.0, 0.0);
    for (i, a) in [58.0_f64, 78.0, 98.0, 118.0, 138.0, 156.0].into_iter().map(f64::to_radians).enumerate() {
        // a mane of tongues along the crest, longest at the back
        let b = ph(v(0.0, -2.1 * a.cos(), 0.9 + 2.6 * a.sin()));
        let o = (-bk * a.cos() + uh * a.sin()).unit();
        let (ln, sww) = (2.6 + 0.62 * i as f64, 0.55 * (-1.0_f64).powf(i as f64));
        pl.push(tongue(
            cfg,
            &[
                b - o * 0.3,
                b + o * ln * 0.36 + sdh * sww * 0.4,
                b + o * ln * 0.55 + bk * ln * 0.32 + uh * 0.35 + sdh * sww,
                b + o * ln * 0.62 + bk * ln * 0.78 + uh * 1.2 - sdh * sww * 0.5,
            ],
            0.78 - 0.02 * i as f64,
            0.27,
            0.22,
            1.3,
        ));
    }
    for (_, [a, x]) in [[70.0_f64, 0.8_f64], [100.0, -0.9], [128.0, 0.85], [112.0, 0.7], [84.0, -0.75]].into_iter().enumerate() {
        // shorter licks at the sides
        let a = a.to_radians();
        let b = ph(v(x, -1.9 * a.cos(), 0.9 + 2.35 * a.sin()));
        let o = (-bk * a.cos() + uh * a.sin() + sdh * x * 0.7).unit();
        pl.push(tongue(
            cfg,
            &[b - o * 0.3, b + o * 0.9 + bk * 0.2, b + o * 1.3 + bk * 1.0 + uh * 0.3, b + o * 1.2 + bk * 1.9 + uh * 1.0],
            0.55,
            0.27,
            0.2,
            1.3,
        ));
    }
    // one field: plates first with their hollows, then everything that passes through or lies over them
    let mut f = Field::new(
        v(-r_top - 0.8, -r_top - 0.8, hh - 0.7),
        v(r_top + 0.8, r_top + 0.8, (ph(v(0.0, 0.0, 4.0))[2] + 6.5).max((g + u * lb)[2] + 1.0)),
        h,
    );
    f.apply_ops(&ops);
    f.apply_ops(&cape);
    f.apply_ops(&hop);
    f.apply_ops(&hcut);
    f.apply_ops(&core);
    hlate.extend(pl);
    f.apply_ops(&hlate);
    fr_b.extend(fl_b);
    f.apply_ops(&fr_b);
    f.apply_each(&fr_d);
    f.apply_each(&fl_d);
    f.apply_ops(&sw);
    let fs = Field::from_ops(&shd, h, 0.6); // the shield is cut in a field of its own
    f.floor(hh - 0.6);
    f.within(r_b - 0.1);
    let head_top = ph(v(0.0, 0.0, 3.9))[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let mut m = base.union(&circle(cfg, hh, r_top)?).union(&f.to_solid()?).union(&fs.to_solid()?);
    let parts = m.decompose();
    if parts.len() > 1 {
        // drop specks only: a real loose piece must fail the single-body check
        m = Manifold::batch_union(&parts.into_iter().filter(|q| q.volume() > 0.3).collect::<Vec<_>>());
    }
    figure(m, &[("head_top", head_top)])
}
