//! Temple Abbot (#1808), Medium NPC, 25 mm base: an old abbot due to strike the wooden fish, and the cat asleep on it.
use crate::figure;
use crate::sdf::Func;
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Local;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const HEAD_C: V3 = v(0.15, 0.75, 19.8);
const HS: f64 = 1.12;
const HEAD_R: M3 = M3([
    v(0.9810602621904069, 0.17298739392508944, -0.08715574274765817),
    v(-0.12372462626597809, 0.9058223790688753, 0.40518888735174685),
    v(0.14904019191558393, -0.38673140436355624, 0.9100691413693562),
]);
const SEAT: V3 = v(0.0, 2.6, 3.3000000000000003);
const SEAT_R: f64 = 6.1;
const SEAT_H: f64 = 2.1;
const MALLET_HAND: V3 = v(-6.2, -0.9, 17.8);
const MALLET_AX: V3 = v(0.19741114796436385, -0.414563410725164, 0.8883501658396372);
const PRAY_HAND: V3 = v(1.0, -1.75, 13.399999999999999);
const DRUM: V3 = v(1.5, -6.9, 6.45);
const DRUM_RAD: V3 = v(3.05, 2.75, 2.35);
const BURNER: V3 = v(-6.5, -5.9, 3.3000000000000003);
const STAFF_A: V3 = v(6.5, 6.3, 3.2);
const STAFF_B: V3 = v(3.7, 4.6, 22.599999999999998);
const ROWS: [[f64; 5]; 8] = [
    [3.0, 3.9, 3.2, 0.0, 4.5],
    [5.0, 3.5, 2.95, 0.0, 4.2],
    [7.0, 3.2, 2.7, 0.0, 3.7],
    [9.0, 3.2, 2.5, 0.0, 3.2],
    [11.0, 3.25, 2.25, 0.0, 2.85],
    [12.3, 2.9, 1.9, 0.0, 2.6],
    [13.3, 1.9, 1.5, 0.05, 2.3],
    [14.3, 1.25, 1.3, 0.1, 2.0],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[4]).collect::<Vec<_>>()));
const SH: Pair<V3> = Pair([v(-2.75, 2.5, 15.2), v(2.75, 2.5, 15.100000000000001)]);
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Signed distance (mm, > 0 on the stole) from the upper edge of the stole, which runs from the right of the neck to the right hip.
fn edge(x: f64, z: f64) -> f64 {
    (x + 0.75) * 0.9 - (z - 13.6) * 0.42
}

struct Robe {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Robe {
    fn new(cfg: &Cfg) -> Robe {
        Robe { lo: at(-4.7, -0.2, 2.6), hi: at(4.7, 8.6, 14.7), cfg: *cfg }
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(ROWS[0][0], ROWS[ROWS.len() - 1][0]);
        let (rx, ry) = (RX.at(z), RY.at(z));
        let (x, y) = (p[0] - CX.at(z), p[1] - CY.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let e = edge(p[0], z);
        let on = (e / 0.4 + 0.5).clamp(0.0, 1.0);
        let fold = 0.13 * (2.6 * e + 0.8 * (2.0 * th).sin()).sin() * (1.0 - on);
        // stole: a hem along the edge, then patches with sunk seams (rows run along the edge)
        let w = self.cfg.pick(1.75, 2.5);
        let along = p[0] * 0.42 + z * 0.9 + 3.0 * (if th.abs() > PI / 2.0 { 1.0 } else { 0.0 });
        let row = ((e - 0.75) / w).floor();
        let s1 = ((e - 0.75) / w - ((e - 0.75) / w).round_ties_even()).abs() * w;
        let q = along / (1.5 * w) + 0.5 * modulo(row, 2.0);
        let s2 = if e > 0.75 { (q - q.round_ties_even()).abs() * 1.5 * w } else { 9.0 };
        let g = self.cfg.pick(0.17, 0.3);
        let seam = (-(s1 / g).powi(2)).exp() * f64::from(e > 0.3) + (-(s2 / g).powi(2)).exp();
        let rc = rc + fold + on * (0.42 - self.cfg.pick(0.2, 0.22) * seam.clamp(0.0, 1.0));
        let rc = if r < 0.6 { 1.0 } else { rc };
        smax(0.8 * (r - rc), (H + ROWS[0][0] - p[2]).max(p[2] - H - ROWS[ROWS.len() - 1][0]), 0.3)
    }
}

fn on_robe(f: &Field, th: f64, z: f64, t_max: f64) -> Result<(V3, V3)> {
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), v(th.sin(), -th.cos(), 0.0), t_max).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Round pleated cushion standing on c, with a piped seam (see `cushion`).
struct Cushion {
    c: V3,
    rr: f64,
    h: f64,
    n: f64,
    lo: V3,
    hi: V3,
}

impl Cushion {
    fn new(c: V3, r: f64, h: f64, n: f64) -> Cushion {
        let c_ = c;
        let rr_ = r;
        let h_ = h;
        let n_ = n;
        Cushion { c: c_, rr: rr_, h: h_, n: n_, lo: c - v(r + 0.4, r + 0.4, 0.3), hi: c + v(r + 0.4, r + 0.4, h + 0.4) }
    }
}

impl Prim for Cushion {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (x, y, z) = (p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2] - self.h / 2.0);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let e = self.h * 0.45;
        let fade = ((r - 0.35 * self.rr) / (0.5 * self.rr)).clamp(0.0, 1.0);
        let rel = 0.16 * ((0.5 * self.n * a).cos().abs().powf(0.6) - 0.6) * fade;
        let (q0, q1) = (r - (self.rr - e), z.abs() - (self.h / 2.0 - e));
        ((q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - e - rel) * 0.85
    }
}

fn cushion(cfg: &Cfg, f: &mut Field, c: V3, r: f64, h: f64, n: f64) {
    f.add(Cushion::new(c, r, h, n), 0.05);
    f.add(Ring(c + UP * h * 0.5, UP, r + 0.05, cfg.pick(0.24, 0.36)), 0.06);
}

fn lap(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let hip = at(0.0, 4.6, 4.0);
    let mut parts: Vec<Box<dyn Prim>> = vec![
        Box::new(Ellipsoid(hip, v(4.0, 3.4, 1.9), M3::ID)),
        Box::new(Ellipsoid(at(0.0, 2.4, 2.75), v(4.7, 5.2, 0.95), M3::ID)),
    ];
    for g in [-1.0, 1.0] {
        let knee = at(g * 2.75, -1.7, 3.35);
        parts.push(Box::new(Cone(hip + v(g * 1.7, -0.6, 0.0), knee, 1.75, 1.4)));
        parts.push(Box::new(Ellipsoid(at(g * 2.9, 2.2, 2.8), v(1.7, 4.4, 1.1), M3::ID)));
    }
    f.add(Union(parts, 0.9), 0.6);
    // cloth pulled from the knees to the hips and sagging between the thighs
    for g in [-1.0, 1.0] {
        for (x0, x1, y0, y1, r) in
            [(0.7, 1.9, 0.3, -2.4, 0.34), (1.6, 2.9, 0.4, -2.6, 0.3), (3.3, 3.7, 1.8, -1.6, 0.34), (4.2, 4.5, 4.4, -0.4, 0.36)]
        {
            let tt = linspace(0.0, 1.0, 11).collect::<Vec<_>>();
            let p =
                tt.iter().copied().map(|t| at(g * (x0 + (x1 - x0) * t.powf(1.3)), y0 + (y1 - y0) * t, 2.6)).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &p,
                &tt.iter().copied().map(|t| v(g * 0.18 * x1, -0.35 * t, 1.0).unit()).collect::<Vec<_>>(),
                r,
                r * 0.5,
                0.2,
                true,
                0.0,
                4.0,
                1.6,
            );
        }
    }
    for (x, r) in [(-0.55, 0.3), (0.5, 0.32)] {
        f.add(
            Tube::new(
                &undead::spline(&[at(x * 1.3, 0.6, 3.75), at(x, -1.3, 3.35), at(x * 1.4, -2.8, 2.5)], 5),
                &linspace(0.3, r + 0.1, 11).collect::<Vec<_>>(),
                false,
            ),
            0.35,
        );
    }
    // hem on the cushion
    let mut p: Vec<V3> = Vec::new();
    for a in linspace((-128.0_f64).to_radians(), 128.0_f64.to_radians(), 41) {
        let q = f.surface_point(at(0.0, 2.4, 2.6), v(a.sin(), -a.cos(), 0.0), 7.0).ok_or("no surface here")?;
        p.push(q - v(a.sin(), -a.cos(), 0.0) * 0.15 + UP * 0.12 * (9.0 * a).sin());
    }
    f.add(Tube::new(&p, &vec![cfg.pick(0.36, 0.5); p.len()], false), 0.15);
    // upturned soles behind him
    for g in [-1.0, 1.0] {
        let l = Local { c: at(g * 1.35, 7.5, 2.75), r: rot(-8.0, 0.0, g * 14.0), s: 1.0 };
        f.add(
            Union(
                vec![
                    Box::new(l.ball(v(0.0, -0.7, 0.0), v(0.95, 1.2, 0.72))),
                    Box::new(l.ball(v(0.0, 0.45, -0.05), v(1.02, 0.85, 0.55))),
                ],
                0.3,
            ),
            0.1,
        );
        for (i, x) in cfg.choose(vec![-0.8, -0.35, 0.05, 0.42, 0.78], vec![-0.7, 0.0, 0.7]).into_iter().enumerate() {
            let r = cfg.choose(vec![0.36, 0.3, 0.29, 0.27, 0.25], vec![0.5, 0.45, 0.45])[if g > 0.0 || cfg.fdm { i } else { i }];
            f.add(l.sphere(v(-g * x, 1.25 - 0.08 * (i as f64 - 1.0).abs(), -0.05), r), 0.06);
        }
    }
    Ok(())
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Robe::new(cfg), 0.35);
    // rolled edge of the stole, front and back
    for back in [0.0, 1.0] {
        let mut p: Vec<V3> = Vec::new();
        for z in linspace(13.2, 5.2, 19) {
            let x = -0.75 + (z - 13.6) * 0.42 / 0.9;
            let c = f.surface_point(at(x, CY.at(z), z), v(0.0, if back != 0.0 { 1.0 } else { -1.0 }, 0.0), 5.0);
            if let Some(c) = c {
                if x.abs() < RX.at(z) * 0.8 {
                    p.push(c);
                }
            }
        }
        if p.len() > 3 {
            f.add(Tube::new(&p, &vec![cfg.pick(0.32, 0.48); p.len()], false), 0.08);
        }
    }
    // crossed collar of the under-robe
    for (g, a1) in [(-1.0, 0.18), (1.0, -0.35)] {
        let p = {
            let mut list = Vec::new();
            for (z, a) in linspace(14.0, 11.2, 9).zip(linspace(g * 1.5, a1, 9)) {
                list.push(on_robe(f, a, z, 5.0)?.0);
            }
            list
        };
        let qq = undead::spline(&p, 3);
        f.add(Tube::new(&qq, &vec![cfg.pick(0.45, 0.58); qq.len()], false), 0.06);
    }
    // ring and cord that hold the stole at his left shoulder
    let (q, n) = on_robe(f, 0.82, 10.9, 5.0)?;
    f.add(Ring(q + n * 0.15, n.unit(), 0.72, cfg.pick(0.31, 0.48)), 0.05);
    for dx in [-0.25, 0.3] {
        let (e, m) = on_robe(f, 0.82 + dx * 0.55, 8.6 + dx, 5.0)?;
        f.add(
            Tube::new(&[q + n * 0.25 - UP * 0.6, (q + e) / 2.0 + n * 0.25, e + m * 0.1], &vec![cfg.pick(0.27, 0.46); 3], false),
            0.05,
        );
        f.add(Sphere(e + m * 0.1, cfg.pick(0.38, 0.52)), 0.05);
    }
    Ok(())
}

/// Wide cuff hanging from the forearm E-W: a fan of tapering folds down to a hem `drop` below the arm at the wrist end.
fn sleeve(cfg: &Cfg, f: &mut Field, e: V3, w: V3, drop: f64, seed: u64, spread: V3) {
    let d = (w - e).unit();
    let (mut tips, m) = (vec![], cfg.choose(8, 6) as f64);
    for (i, t) in linspace(0.02, 0.86, m as usize).enumerate() {
        let a = e + (w - e) * t;
        let ln = drop
            * (0.35 + 0.65 * (PI * 1.0_f64.min(0.18 + 0.75 * t)).sin())
            * (1.0 + 0.05 * (3.1 * i as f64 + seed as f64).sin());
        let b = a - UP * ln + spread * ln;
        f.add(Tube::new(&[a, (a + b) / 2.0, b], &[0.85, cfg.pick(0.58, 0.66), cfg.pick(0.46, 0.6)], false), 0.32);
        tips.push(b);
    }
    f.add(Tube::new(&undead::spline(&tips, 3), &vec![cfg.pick(0.42, 0.56); (3.0 * (m - 1.0) + 1.0) as usize], false), 0.12);
    f.add(Cone(e, e + d * (w - e).len() * 0.84, 1.1, 1.12), 0.35);
    let c = e + (w - e) * 0.87; // cuff mouth round the wrist
    f.add(Ring(c, d.unit(), 0.95, cfg.pick(0.34, 0.46)), 0.12);
}

fn arms(cfg: &Cfg, f: &mut Field) {
    // right arm: mallet up
    let s = SH[-1.0];
    let out = v(-0.55, 0.8, -0.1).unit();
    let (e, w) = place::two_bone(s, MALLET_HAND + out * 0.95 - UP * 0.4, 4.3, 4.4, v(-0.7, 0.4, -1.0));
    f.add(Union(vec![Box::new(Sphere(s, 1.45)), Box::new(Cone(s, e, 1.4, 1.2))], 0.3), 0.5);
    f.add(Cone(e, w, 0.85, 0.56), 0.15);
    sleeve(cfg, f, e, w - (w - e) * 0.12, 2.6, 0.4 as u64, v(0.3, 0.1, 0.0));
    let fan = linspace(0.42, 1.0, 6).zip([2.2, 3.4, 4.3, 4.9, 5.1, 4.6]).map(|(t, ln)| (s + (e - s) * t, ln)).collect::<Vec<_>>(); // the wide cuff, fallen back over the elbow
    let tips = fan
        .iter()
        .copied()
        .enumerate()
        .map(|(i, (a, ln))| a - UP * ln + v(-0.05 * i as f64, 0.12 * (i % 2) as f64, 0.0))
        .collect::<Vec<_>>();
    for ((a, _), b) in fan.iter().copied().zip(tips.iter().copied()) {
        f.add(Tube::new(&[a, (a + b) / 2.0, b], &[0.9, cfg.pick(0.62, 0.7), cfg.pick(0.5, 0.62)], false), 0.3);
    }
    f.add(Tube::new(&undead::spline(&tips, 3), &vec![cfg.pick(0.42, 0.56); 16], false), 0.12);
    f.apply_ops(&human::grip_ops(cfg, MALLET_HAND, MALLET_AX, out, 0.42, 1.2, 1.0, 245.0, true));
    let (a, b) = (MALLET_HAND - MALLET_AX * 2.0, MALLET_HAND + MALLET_AX * 4.6);
    f.add(Cone(a, b, cfg.pick(0.4, 0.52), cfg.pick(0.4, 0.52)), 0.05);
    f.add(Sphere(a, cfg.pick(0.55, 0.62)), 0.06);
    let m = place::frame(MALLET_AX, UP);
    let c = b + MALLET_AX * 0.7;
    f.add(Ellipsoid(c, v(1.2, 1.2, 1.45), m), 0.06);
    f.add(Ring(b - MALLET_AX * 0.5, MALLET_AX.unit(), 0.5, cfg.pick(0.3, 0.4)), 0.06);
    if !cfg.fdm {
        // wound cloth
        for (t, r) in [(-0.75, 1.03), (-0.25, 1.2), (0.3, 1.19), (0.8, 1.0)] {
            f.sub(Ring(c + MALLET_AX * t, (MALLET_AX + m.0[0] * 0.25).unit(), r, 0.12), 0.05);
        }
    }
    // left arm: hand upright before the chest
    let s = SH[1.0];
    let (e, w) = place::two_bone(s, PRAY_HAND - UP * 1.05 + v(0.25, 0.2, 0.0), 4.0, 4.3, v(1.0, 0.1, -0.9));
    f.add(Union(vec![Box::new(Sphere(s, 1.4)), Box::new(Cone(s, e, 1.35, 1.2))], 0.3), 0.5);
    f.add(Cone(e, w, 0.85, 0.6), 0.15);
    sleeve(cfg, f, e, w - (w - e) * 0.1, 3.4, 1.7 as u64, v(0.05, 0.0, 0.0));
    f.add(Cone(w, PRAY_HAND, 0.6, 0.6), 0.15);
    f.apply_ops(&figure::open_hand_ops(cfg, PRAY_HAND, v(-0.08, -0.12, 1.0).unit(), v(-1.0, 0.25, 0.0), 1.2, 0.08, 0.0));
    let d = v(-0.08, -0.12, 1.0).unit();
    f.add(Ellipsoid(PRAY_HAND + d * 1.35, v(0.26, 0.62, 1.2), place::frame(d, v(0.0, 1.0, 0.0))), 0.05); // fills the gaps between the fingers
}

/// String of beads over the upright hand, hanging in a loop in front of the lap.
fn beads(cfg: &Cfg, f: &mut Field) {
    let c = PRAY_HAND + v(0.0, 0.0, cfg.pick(0.35, -0.2));
    let q = undead::spline(
        &[
            c + v(0.0, -1.0, 0.25),
            c + v(-0.75, -0.75, -0.6),
            c + v(-0.75, -0.55, -2.6),
            c + v(-0.25, -0.7, -4.4),
            c + v(0.45, -0.7, -4.4),
            c + v(0.9, -0.55, -2.6),
            c + v(0.75, -0.75, -0.6),
            c + v(0.0, -1.0, 0.25),
        ],
        10,
    );
    let q = q.clone();
    let l = common::arclen(&q);
    f.add(Tube::new(&q.clone(), &vec![cfg.pick(0.31, 0.42); q.len()], false), 0.04);
    let n = (l[l.len() - 1] / cfg.pick(0.78, 1.15)) as usize;
    for i in 0..n {
        let s = l[l.len() - 1] * i as f64 / n as f64;
        let p = V3([0, 1, 2].map(|j| interp(s, &l, &q.iter().map(|a| a[j]).collect::<Vec<_>>())));
        f.add(Sphere(p, cfg.pick(0.4, 0.56)), 0.03);
    }
    let e = c + v(0.1, -0.75, -4.7);
    f.add(Sphere(e, cfg.pick(0.52, 0.62)), 0.04);
    f.add(Cone(e - UP * 0.4, e - UP * 1.5 - v(0.0, 0.1, 0.0), cfg.pick(0.3, 0.46), cfg.pick(0.46, 0.55)), 0.05);
}

fn staff(cfg: &Cfg, f: &mut Field) {
    let d = (STAFF_B - STAFF_A).unit();
    f.add(Cone(STAFF_A, STAFF_B, cfg.pick(0.46, 0.56), cfg.pick(0.46, 0.56)), 0.05);
    f.add(sculpt::disc(STAFF_A - d * 0.2, STAFF_A + d * 1.3, 0.75, 0.62, 0.1), 0.05);
    for t in [0.35, 0.93, 0.97] {
        f.add(Ring(STAFF_A + (STAFF_B - STAFF_A) * t, d.unit(), 0.5, cfg.pick(0.26, 0.36)), 0.06);
    }
    // finial: a pointed loop with loose rings
    let x = (v(1.0, 0.0, 0.0) - d * d[0]).unit();
    let n = d.cross(x);
    let at = |u: f64, vv: f64| STAFF_B + x * u + d * vv;
    let q = undead::spline(
        &[
            at(0.0, 0.0),
            at(-1.0, 0.45),
            at(-1.45, 1.6),
            at(-0.95, 2.7),
            at(0.0, 3.5),
            at(0.95, 2.7),
            at(1.45, 1.6),
            at(1.0, 0.45),
            at(0.0, 0.0),
        ],
        5,
    );
    f.add(Tube::new(&q, &vec![cfg.pick(0.34, 0.5); q.len()], false), 0.05);
    f.add(
        Tube::new(
            &[at(0.0, 3.4), at(0.0, 4.0), at(0.0, 4.9)],
            &[cfg.pick(0.4, 0.5), cfg.pick(0.5, 0.56), cfg.pick(0.26, 0.45)],
            false,
        ),
        0.05,
    );
    f.add(Tube::new(&[at(0.0, 0.0), at(0.0, 1.3), at(0.0, 1.9)], &[0.45, cfg.pick(0.42, 0.5), cfg.pick(0.3, 0.45)], false), 0.05);
    for g in [-1.0, 1.0] {
        for (u, vv) in cfg.choose(vec![(1.45, 1.6), (1.2, 0.75)], vec![(1.4, 1.3)]).into_iter() {
            f.add(Ring(at(g * (u + 0.35), vv - 0.5), (n + x * g * 0.3 + d * 0.15).unit(), 0.62, cfg.pick(0.3, 0.46)), 0.04);
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.05, 2.0, 13.2), l.p(v(0.0, 0.5, -1.2)), 1.2, 1.1), 0.35);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.95, 1.0, false);
    f.apply_ops(&body);
    f.add(l.ball(v(0.0, 0.35, 1.1), v(1.75, 1.95, 1.55)), 0.4); // high domed crown
    f.apply_ops(&det);
    f.add(l.ball(v(0.0, -1.8, 0.7), v(1.2, 0.45, 0.5)), 0.25);
    for sx in [-1.0, 1.0] {
        let up = if sx > 0.0 { 0.55 } else { 0.0 }; // one brow raised
        f.add(l.ball(v(sx * 1.05, -1.6, -0.75), v(0.6, 0.5, 0.48)), 0.25);
        if !cfg.fdm {
            // heavy upper lids: he looks down
            f.add(l.ball(v(sx * 0.62, -2.02, 0.12 + 0.1 * up), v(0.46, 0.27, 0.26)), 0.06);
            f.sub(
                Tube::new(
                    &linspace(-1.0, 1.0, 7)
                        .map(|c| l.p(v(sx * (0.62 + 0.38 * c), -2.28 + 0.16 * c * c, -0.14 - 0.1 * (1.0 - c * c))))
                        .collect::<Vec<_>>(),
                    &vec![0.11; 7],
                    false,
                ),
                0.04,
            );
            let q = undead::spline(
                &[l.p(v(sx * 0.42, -2.5, -0.85)), l.p(v(sx * 0.78, -2.3, -1.2)), l.p(v(sx * 0.8, -2.0, -1.75))],
                4,
            );
            f.sub(Tube::new(&q, &vec![0.11; q.len()], false), 0.07);
        }
        // eyebrows: long locks that sweep out and hang past the cheeks
        for i in 0..cfg.choose(3, 1) {
            let o = 0.2 * i as f64;
            let q = undead::spline(
                &[
                    l.p(v(sx * 0.3, -2.2, 0.5 + 0.4 * up + 0.4 * o)),
                    l.p(v(sx * 0.9, -2.15, 0.62 + 0.8 * up + 0.8 * o)),
                    l.p(v(sx * (1.42 + 0.3 * o), -1.75, 0.35 + 0.8 * up + 0.5 * o)),
                    l.p(v(sx * (1.66 + 0.5 * o), -1.5, -0.6)),
                    l.p(v(sx * (1.72 + 0.8 * o), -1.5, -1.6 + 0.4 * o)),
                    l.p(v(sx * (1.6 + 1.1 * o), -1.6, -2.6 + 1.6 * o)),
                ],
                5,
            );
            f.add(
                Tube::new(
                    &q,
                    &linspace(0.0, 1.0, q.len())
                        .map(|t| {
                            interp(
                                t,
                                &[0.0, 0.35, 0.75, 1.0],
                                &[cfg.pick(0.26, 0.5), cfg.pick(0.33, 0.58), cfg.pick(0.32, 0.55), cfg.pick(0.2, 0.46)],
                            )
                        })
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.06,
            );
        }
        // ears with long lobes
        let e = Local { c: l.p(v(sx * 1.8, 0.35, -0.35)), r: HEAD_R * rot(0.0, sx * 6.0, -sx * 22.0), s: HS };
        f.add(e.ball(v(0.0, 0.0, 0.0), v(cfg.pick(0.34, 0.52), 0.58, 0.88)), 0.12);
        f.add(e.ball(v(sx * 0.05, -0.12, -1.1), v(cfg.pick(0.33, 0.5), 0.38, 0.7)), 0.12);
        if !cfg.fdm {
            f.sub(e.ball(v(sx * 0.38, -0.05, 0.05), v(0.2, 0.28, 0.46)), 0.06);
        }
    }
    // a faint, patient smile and a tuft on the chin
    if !cfg.fdm {
        f.sub(
            Tube::new(
                &linspace(-0.75, 0.75, 9).map(|x| l.p(v(x, -2.42 + 0.3 * x * x, -1.46 + 0.3 * x * x))).collect::<Vec<_>>(),
                &vec![0.1; 9],
                false,
            ),
            0.05,
        );
        for (z, w) in [(1.15, 0.6), (1.5, 0.5)] {
            // brow lines
            let pp = {
                let mut list = Vec::new();
                for a in linspace(-w, w, 9) {
                    list.push(
                        f.surface_point(l.p(v(0.0, 0.0, z)), HEAD_R * v(a.sin(), -a.cos(), 0.06 * (5.0 * a).cos()), 3.6)
                            .ok_or("no surface here")?,
                    );
                }
                list
            };
            f.sub(Tube::new(&pp, &vec![0.11; 9], false), 0.05);
        }
        for x in [-0.68, 0.0, 0.68] {
            // ordination scars on the scalp
            for y in [-0.6, 0.1] {
                let p = f.surface_point(l.p(v(x, y, 0.8)), HEAD_R * v(0.0, -0.25, 1.0), 3.6).ok_or("no surface here")?;
                f.sub(Sphere(p, 0.2), 0.06);
            }
        }
    }
    for x in cfg.choose(vec![-0.7_f64, -0.36, 0.0, 0.36, 0.7], vec![-0.5, 0.0, 0.5]).into_iter() {
        let ln = 1.9 - 1.1 * x.abs();
        let q = undead::spline(
            &[
                l.p(v(x, -2.0 + 0.3 * x.abs(), -1.95 + 0.25 * x.abs())),
                l.p(v(x * 1.15, -2.3 + 0.3 * x.abs(), -2.0 - 0.45 * ln)),
                l.p(v(x * 0.55 + 0.12, -2.15, -2.0 - ln)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|t| interp(t, &[0.0, 0.4, 1.0], &[cfg.pick(0.3, 0.52), cfg.pick(0.32, 0.55), cfg.pick(0.2, 0.42)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.05, 0.25),
        );
    }
    Ok(())
}

fn drum(cfg: &Cfg, f: &mut Field) {
    cushion(cfg, f, at(DRUM[0], DRUM[1], 0.1), 3.2, 1.25, cfg.choose(18, 12) as f64);
    let r = rot(0.0, 0.0, -6.0);
    let l = Local { c: DRUM, r, s: 1.0 };
    let V3([aa, b, cc]) = DRUM_RAD;
    let e = Ellipsoid(DRUM, DRUM_RAD, r);
    let carved = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = r.inv(p - DRUM);
            let th = (x / aa).atan2(-y / b); // 0 at the mouth
            let s = (th.abs() - 1.05) * 2.9; // scales start behind the gills
            let p_ = cfg.pick(1.6, 2.0);
            let row = (s / (0.5 * p_)).floor();
            let mut best = 0.0;
            for o in [0.0, 1.0] {
                // overlapping round scales, the nearer row on top
                let rr = row - o;
                let u = modulo(z / p_ + 0.5 * modulo(rr, 2.0), 1.0) - 0.5;
                let q = (s - rr * 0.5 * p_).hypot(u * p_) / (0.62 * p_);
                if q < 1.0 && best == 0.0 {
                    best = 0.34 * q * q * ((1.0 - q) / 0.22).clamp(0.0, 1.0);
                }
            }
            let on = (s / 0.2).clamp(0.0, 1.0) * ((1.75 - z) / 0.3).clamp(0.0, 1.0);
            let gill = 0.22 * (-((s + 0.25) / 0.22).powi(2)).exp() * ((1.7 - z) / 0.4).clamp(0.0, 1.0);
            Ellipsoid(DRUM, DRUM_RAD, r).at(p) - best * on - gill
        }
    };
    let (lo, hi) = e.bbox();
    f.add(Func(carved, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.04);
    // mouth: the sounding slot, with a lip above and below and a round hole at each end
    let pt = |a: f64, z: f64, o: f64| {
        l.p(v((aa + o) * a.sin() * (1.0 - (z / cc).powi(2)).sqrt(), -(b + o) * a.cos() * (1.0 - (z / cc).powi(2)).sqrt(), z))
    };
    let aa2 = linspace(-0.8, 0.8, 17).collect::<Vec<_>>();
    let zm = |a: f64| -0.6 + 0.4 * a * a;
    for dz in [0.62, -0.62] {
        f.add(
            Tube::new(
                &aa2.iter().copied().map(|a| pt(a, zm(a) + dz * (1.0 - 0.35 * (a / 0.8).powi(2)), -0.2)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.5, 0.56); 17],
                false,
            ),
            0.12,
        );
    }
    for o in common::arange(0.6, -0.65, -0.3) {
        f.sub(
            Tube::new(&aa2.iter().copied().map(|a| pt(a, zm(a), o)).collect::<Vec<_>>(), &vec![cfg.pick(0.3, 0.36); 17], false),
            0.03,
        );
    }
    for g in [-1.0, 1.0] {
        f.sub(Cone(pt(g * 0.84, zm(0.84), 0.4), pt(g * 0.84, zm(0.84), -0.4), 0.46, 0.46), 0.06);
        let p = pt(g * 0.6, 0.95, 0.0);
        let n = (p - DRUM).unit();
        f.add(Sphere(p, 0.55), 0.06);
        if !cfg.fdm {
            f.add(Ring(p + n * 0.1, n.unit(), 0.72, 0.24), 0.06);
            f.sub(Sphere(p + n * 0.62, 0.24), 0.05);
        }
    }
}

/// Cat curled up on the drum, chin on its paw, tail hanging down over the fish's mouth.
fn cat(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let l = Local { c: DRUM + UP * (DRUM_RAD[2] - 0.35), r: rot(0.0, 0.0, -18.0), s: 1.0 };
    let ring = |a: f64, r: f64, z: f64| v(r * a.sin(), -r * 0.88 * a.cos(), z);
    // spine from the neck (front left of the viewer) round the back to the rump
    let aa = linspace((-62.0_f64).to_radians(), (-292.0_f64).to_radians(), 15).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &aa.iter()
                .copied()
                .enumerate()
                .map(|(i, a)| l.p(ring(a, 1.55, 0.75 + 0.12 * (PI * i as f64 / 14.0).sin())))
                .collect::<Vec<_>>(),
            &linspace(0.0, 1.0, 15)
                .map(|t| interp(t, &[0.0, 0.25, 0.5, 0.8, 1.0], &[0.82, 1.02, 1.08, 1.2, 1.0]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.15,
    );
    f.add(l.ball(v(0.0, 0.1, 0.65), v(1.5, 1.35, 0.85)), 0.3);
    f.add(l.ell(v(1.45, -0.35, 0.85), v(0.8, 1.05, 0.95), rot(0.0, 0.0, 25.0)), 0.12); // haunch
    f.add(l.cone(v(1.5, -1.3, 0.3), v(0.45, -1.75, 0.22), cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.52)), 0.08); // hind paw
    f.add(l.cone(v(-1.5, -1.2, 0.4), v(-0.35, -2.25, 0.02), cfg.pick(0.42, 0.55), cfg.pick(0.38, 0.52)), 0.08); // forepaw under the chin
    let cc = Local { c: l.p(v(-0.62, -1.55, 1.15)), r: l.r * rot(16.0, -14.0, -8.0), s: 1.12 };
    f.add(cc.ball(v(0.0, 0.0, 0.0), v(0.92, 0.84, 0.76)), 0.12);
    f.add(cc.ball(v(0.0, -0.68, -0.2), v(0.46, 0.36, 0.33)), 0.1);
    f.add(cc.sphere(v(0.0, -1.0, -0.06), cfg.pick(0.16, 0.25)), 0.05);
    for g in [-1.0, 1.0] {
        f.add(
            cc.cone(v(g * 0.52, 0.05, 0.5), v(g * 0.68, 0.0, cfg.pick(1.12, 0.85)), cfg.pick(0.42, 0.55), cfg.pick(0.24, 0.36)),
            0.06,
        );
        if !cfg.fdm {
            f.sub(cc.cone(v(g * 0.55, -0.36, 0.62), v(g * 0.66, -0.26, 0.98), 0.17, 0.08), 0.04);
            f.sub(
                Tube::new(
                    &linspace(-1.0, 1.0, 7)
                        .map(|c| cc.p(v(g * (0.42 + 0.24 * c), -0.8 + 0.1 * c + 0.04 * c * c, 0.1 - 0.12 * (1.0 - c * c))))
                        .collect::<Vec<_>>(),
                    &vec![0.09; 7],
                    false,
                ),
                0.03,
            );
            f.sub(cc.cone(v(g * 0.02, -1.04, -0.28), v(g * 0.3, -0.95, -0.36), 0.07, 0.07), 0.03);
        }
    }
    let q = undead::spline(
        &[
            l.p(v(1.75, -1.0, 0.7)),
            l.p(v(1.9, -1.9, 0.35)),
            l.p(v(1.75, -2.6, -0.5)),
            l.p(v(1.6, -2.95, -1.4)),
            l.p(v(1.2, -3.1, -2.1)),
            l.p(v(0.6, -3.2, -2.0)),
        ],
        5,
    );
    f.add(Tube::new(&q, &linspace(cfg.pick(0.44, 0.58), cfg.pick(0.35, 0.54), q.len()).collect::<Vec<_>>(), false), 0.08);
    if !cfg.fdm {
        // stripes over the back, toes
        for a in linspace((-105.0_f64).to_radians(), (-275.0_f64).to_radians(), 8) {
            let d = l.r * v(ring(a, 1.0, 0.0)[0], ring(a, 1.0, 0.0)[1], ring(a, 1.0, 0.0)[2]).unit();
            let c = l.p(ring(a, 1.5, 0.75));
            let pp = {
                let mut list = Vec::new();
                for t in linspace(0.15, 1.5, 7) {
                    list.push(f.surface_point(c, d * t.cos() + UP * t.sin(), 1.8).ok_or("no surface here")?);
                }
                list
            };
            let pp = pp.iter().copied().collect::<Vec<_>>();
            if pp.len() > 2 {
                f.sub(Tube::new(&pp, &linspace(0.1, 0.14, pp.len()).collect::<Vec<_>>(), false), 0.06);
            }
        }
    }
    Ok(())
}

/// Floorboards running away from the viewer, slightly askew, with butt joints.
struct Floor {
    n1: Noise2,
    n2: Noise2,
    lo: V3,
    hi: V3,
}

impl Floor {
    fn new(r: f64) -> Floor {
        let n1_ = Noise2::new(1.0, 5);
        let n2_ = Noise2::new(0.5, 9);
        Floor { n1: n1_, n2: n2_, lo: at(-r, -r, -0.6), hi: at(r, r, 1.0) }
    }
}

impl Prim for Floor {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let a = 14.0_f64.to_radians();
        let (u, vv) = (p[0] * a.cos() + p[1] * a.sin(), p[1] * a.cos() - p[0] * a.sin());
        let w: f64 = 3.3;
        let i = (u / w + 0.5).floor();
        let s = (u / w - i).abs() * w;
        let gap = w / 2.0 - s;
        let end = ((vv + 5.3 * i) / 13.0 - ((vv + 5.3 * i) / 13.0).round_ties_even()).abs() * 13.0;
        let h = 0.3 + 0.07 * (12.9 * i).sin() + 0.05 * self.n1.at(u * 2.2, vv * 0.22) + 0.04 * self.n2.at(u * 1.6, vv * 0.1);
        let h = h - 0.38 * (-(gap.min(end) / 0.17).powi(2)).exp();
        let nail = (s - 0.95).abs().hypot(end - 0.7);
        let h = h - 0.14 * (-(nail / 0.2).powi(2)).exp();
        let fade = ((11.45 - p[0].hypot(p[1])) / 0.8).clamp(0.0, 1.0);
        (p[2] - H - ((h + 0.12) * fade - 0.12)) * 0.75
    }
}

fn burner(cfg: &Cfg, f: &mut Field) {
    let b = BURNER;
    for i in 0..3 {
        let a = 2.0 * PI * i as f64 / 3.0 - PI / 2.0;
        let e = v(a.cos(), a.sin(), 0.0);
        f.add(
            Tube::new(
                &[b + e * 1.45, b + e * 1.2 + UP * 0.55, b + e * 0.95 + UP * 1.3],
                &[cfg.pick(0.4, 0.55), cfg.pick(0.36, 0.52), 0.6],
                false,
            ),
            0.08,
        );
    }
    f.add(Ellipsoid(b + UP * 1.85, v(1.7, 1.7, 1.05), M3::ID), 0.1);
    f.add(sculpt::disc(b + UP * 2.4, b + UP * 3.05, 1.35, 1.65, 0.12), 0.08);
    f.add(Ring(b + UP * 2.95, UP, 1.55, cfg.pick(0.26, 0.4)), 0.05);
    f.sub(sculpt::disc(b + UP * 2.8, b + UP * 3.6, 1.1, 1.2, 0.1), 0.05);
    f.add(Ellipsoid(b + UP * 2.6, v(1.3, 1.3, 0.42), M3::ID), 0.05); // ash
    for g in [-1.0, 1.0] {
        f.add(Ring(b + v(g * 1.75, 0.0, 2.95), v(0.0, 1.0, 0.0).unit(), 0.5, cfg.pick(0.3, 0.46)), 0.06);
    }
    if !cfg.fdm {
        f.add(Cone(b + v(0.45, 0.3, 2.8), b + v(0.75, 0.55, 4.7), 0.3, 0.3), 0.05);
        f.add(Cone(b + v(-0.45, 0.35, 2.8), b + v(-0.8, 0.6, 4.4), 0.3, 0.3), 0.05);
    }
    // stick and smoke in one line
    let t = b + UP * 4.6;
    f.add(Cone(b + UP * 2.7, t, cfg.pick(0.32, 0.55), cfg.pick(0.32, 0.55)), 0.05);
    let mut q = vec![t];
    for u in linspace(0.06, 1.0, 32) {
        let a = 1.35 * 2.0 * PI * u;
        let r = 0.95 * (PI * 1.0_f64.min(u * 1.1 + 0.02)).sin() * (0.45 + 0.75 * u);
        q.push(t + v(r * a.sin(), 0.5 * r * (1.0 - a.cos()), 5.4 * u));
    }
    q.push(q[q.len() - 1] + v(-0.45, 0.1, 0.3));
    q.push(q[q.len() - 1] + v(-0.85, 0.15, 0.1));
    q.push(q[q.len() - 1] + v(-0.8, 0.15, -0.4));
    f.add(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len())
                .map(|w| {
                    interp(
                        w,
                        &[0.0, 0.12, 0.6, 1.0],
                        &[cfg.pick(0.3, 0.52), cfg.pick(0.42, 0.58), cfg.pick(0.46, 0.6), cfg.pick(0.32, 0.5)],
                    )
                })
                .collect::<Vec<_>>(),
            false,
        ),
        0.08,
    );
}

/// Offering dish at the drum's side with the bones of a fish.
fn leftovers(cfg: &Cfg, f: &mut Field) {
    let c = at(7.7, -4.3, 0.2);
    f.add(sculpt::disc(c - UP * 0.3, c + UP * 1.0, 1.75, 2.3, 0.2), 0.06);
    f.sub(sculpt::disc(c + UP * 0.8, c + UP * 1.6, 1.6, 1.8, 0.1), 0.1);
    let l = Local { c: c + UP * 1.0, r: rot(0.0, 0.0, 38.0), s: 1.0 };
    f.add(l.cone(v(-1.4, 0.0, 0.0), v(1.45, 0.0, 0.12), cfg.pick(0.33, 0.46), cfg.pick(0.33, 0.46)), 0.04);
    f.add(l.ball(v(-1.65, 0.0, 0.1), v(0.72, 0.55, cfg.pick(0.42, 0.5))), 0.06);
    if !cfg.fdm {
        f.sub(l.sphere(v(-1.75, -0.2, 0.5), 0.17), 0.03);
    }
    for x in cfg.choose(vec![-0.7, -0.1, 0.5, 1.05], vec![-0.35, 0.6]).into_iter() {
        let w = 0.78 - 0.22 * (x + 0.7);
        for g in [-1.0, 1.0] {
            f.add(l.cone(v(x, 0.0, 0.0), v(x + 0.28, g * w, -0.05), cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.04);
        }
    }
    for g in [-1.0, 1.0] {
        f.add(l.cone(v(1.4, 0.0, 0.12), v(2.1, g * 0.55, 0.2), cfg.pick(0.3, 0.46), cfg.pick(0.3, 0.46)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (rr, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 25.5), cfg.vox(cfg.pick(0.115, 0.142)));
    f.add(Floor::new(12.5), 0.0);
    cushion(cfg, &mut f, SEAT, SEAT_R, SEAT_H, cfg.choose(30, 20) as f64);
    lap(cfg, &mut f)?;
    clothes(cfg, &mut f)?;
    staff(cfg, &mut f);
    arms(cfg, &mut f);
    head(cfg, &mut f)?;
    beads(cfg, &mut f);
    drum(cfg, &mut f);
    cat(cfg, &mut f)?;
    burner(cfg, &mut f);
    leftovers(cfg, &mut f);
    if cfg.fdm {
        // round off the thinnest edges and thicken everything a little
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.6);
        f.map(|_, d| d - 0.05);
    }
    f.map(|p, d| {
        let r = (p[0].powi(2) + p[1].powi(2)).sqrt();
        let rim = r - (if p[2] < H + 1.0 { r_top - 0.1 } else { rr - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    f.fill_voids();
    let out = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let out = largest(out);
    figure(out, &[("crown", (HEAD_C + HEAD_R * v(0.0, 0.0, 2.6) * HS)[2] - H)])
}
