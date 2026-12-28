//! Drow Tutor (#1842), Medium NPC, 25 mm base: a tutor of the Sorcerers' Academy burning a failed exam.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::elf;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::prims::Diff;
use crate::kits::sculpt;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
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
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const FLOOR: f64 = 0.35;
const HEAD_C: V3 = v(0.55, 0.55, 26.95);
const HS: f64 = 1.04;
const HEAD_R: M3 = M3([
    v(0.9374035767904598, 0.3411869994463997, -0.0697564737441253),
    v(-0.34806353124618394, 0.9243912131877685, -0.15605339854576158),
    v(0.01123888058879117, 0.17056469854576603, 0.9852823814384903),
]);
/// top edge of the paper between finger and thumb
const PINCH: V3 = v(-5.3, -5.7, 24.099999999999998);
const PALM: V3 = v(-2.0, -5.5, 16.5);
const ROBE: [[f64; 5]; 10] = [
    [0.2, 5.0, 4.7, -0.9, 1.1],
    [1.5, 4.5, 4.2, -0.85, 1.0],
    [4.0, 3.75, 3.4, -0.7, 0.7],
    [8.0, 3.05, 2.65, -0.45, 0.2],
    [11.0, 2.75, 2.3, -0.2, 0.0],
    [13.4, 2.2, 1.85, 0.0, 0.2],
    [16.4, 2.85, 2.05, 0.2, 0.5],
    [18.4, 2.95, 1.75, 0.3, 0.75],
    [19.7, 1.9, 1.4, 0.4, 0.85],
    [20.8, 1.1, 1.1, 0.45, 0.8],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[4]).collect::<Vec<_>>()));
/// half-width, height of the sheet
const PW: f64 = 2.55;
/// half-width, height of the sheet
const PH: f64 = 6.3;
static PAPER: LazyLock<Local> = LazyLock::new(|| Local { c: PINCH + v(-0.35, 0.0, 0.1), r: rot(4.0, -9.0, -6.0), s: 1.0 });
/// corner that has gone
const BURN: (f64, f64) = (2.8499999999999996, -6.5);
const CIRCLE: V3 = v(-0.6, -0.2, 0.0);
const STACK: [f64; 2] = [6.9, 4.6];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Angle of the middle and half-width of the front opening at height z.
fn opening(z: f64) -> (f64, f64) {
    (0.16, interp(z, &[0.0, 4.0, 11.0, 13.0], &[0.62, 0.44, 0.1, 0.03]))
}

struct Robe {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Robe {
    fn new(cfg: &Cfg) -> Robe {
        Robe { lo: at(-7.0, -5.2, -0.2), hi: at(5.6, 7.2, 21.0), cfg: *cfg }
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(ROBE[0][0], ROBE[ROBE.len() - 1][0]);
        let (rx, ry) = (RX.at(z), RY.at(z));
        let (x, y) = (p[0] - CX.at(z), p[1] - CY.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        let low = ((12.0 - z) / 10.0).clamp(0.0, 1.0);
        let rc = rc + near * low.powf(0.8) * (0.34 * (11.0 * th + 0.9 * (2.0 * th).sin()).cos() + 0.14 * (5.0 * th + 1.0).cos());
        let (c, w) = opening(z);
        let a = ((th - c).abs() - w) * rc; // arc length outside the opening
        let inn = (0.5 - a / 0.24).clamp(0.0, 1.0) * ((13.0 - z) / 1.0).clamp(0.0, 1.0);
        let pleat = self.cfg.pick(0.13, 0.06) * (26.0 * th).cos();
        let rc = rc - near * inn * (0.62 + pleat);
        let trim = (1.3 - (a - 0.5).abs() / 0.42).clamp(0.0, 1.0) * ((13.2 - z) / 0.5).clamp(0.0, 1.0);
        let rc = rc + 0.2 * near * trim;
        let rc = rc + 0.2 * near * (1.4 - (z - 1.3).abs() / 0.55).clamp(0.0, 1.0) * (1.0 - inn) * (1.0 - trim);
        // crossed fronts above the sash
        let rc = rc
            + near
                * 0.2
                * ((th - 0.05 + 0.13 * (z - 13.4)) / 0.07).clamp(0.0, 1.0)
                * ((1.3 - th) / 0.6).clamp(0.0, 1.0)
                * ((z - 13.2) / 0.5).clamp(0.0, 1.0)
                * ((19.0 - z) / 1.0).clamp(0.0, 1.0);
        smax(0.82 * (r - rc), (-p[2] + H + 0.0).max(p[2] - H - ROBE[ROBE.len() - 1][0]), 0.2)
    }
}

fn on_robe(f: &Field, deg: f64, z: f64, t_max: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), v(a.sin(), -a.cos(), 0.0), t_max).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Frame at q: local x to the viewer's right, -y outward, z up.
fn surface_local(q: V3, n: V3) -> Local {
    let vv = (UP - n * n[2]).unit();
    Local { c: q, r: M3([vv.cross(-n) * -1.0, -n, vv]) * M3([v(-1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)]), s: 1.0 }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Robe::new(cfg), 0.1);
    // toes of the boots under the hem
    for (a, fwd) in [(at(-2.3, -2.5, 1.4), (-0.3, -1.0)), (at(1.0, -3.2, 1.4), (0.3, -1.0))] {
        let (body, det) = figure::boot_ops(a, [fwd.0, fwd.1], 0.82, H + FLOOR - 0.1);
        for o in body.iter().take(2).chain(det.iter().take(1)) {
            f.apply_op(o);
        }
    }
    let fat = cfg.pick(0.0, 0.1);
    // sash, knotted at the front with two hanging ends
    let ring = {
        let mut list = Vec::new();
        for a in linspace(0.0, 360.0, 49) {
            list.push(on_robe(f, a, 13.1, 6.5)?);
        }
        list
    };
    for (dz, r) in [(-0.65, 0.34), (-0.2, 0.4), (0.25, 0.4), (0.7, 0.34)] {
        f.add(
            Tube::new(
                &ring
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(i, (q, _))| q + UP * (dz + 0.1 * (5.0 * i as f64 / 48.0 * 2.0 * PI).sin()))
                    .collect::<Vec<_>>(),
                &vec![r + fat; ring.len()],
                false,
            ),
            0.06,
        );
    }
    let (q, n) = on_robe(f, 34.0, 13.0, 6.5)?;
    f.add(Ellipsoid(q + n * 0.1, v(0.72, 0.6, 0.62), M3::ID), 0.1);
    for (d0, d1, zb) in [(36.0, 24.0, 8.8), (40.0, 44.0, 7.6)] {
        let mut pp: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            let (p, m) = on_robe(f, d0 + (d1 - d0) * t, 12.7 + (zb - 12.7) * t, 6.5)?;
            pp.push(p + m * 0.12);
        }
        f.add(Tube::new(&pp, &linspace(0.42 + fat, 0.62, 12).collect::<Vec<_>>(), false), 0.06);
    }
    // chest brooch: a spider
    let (q, n) = on_robe(f, 9.0, 18.0, 6.5)?;
    let l = surface_local(q, n);
    if cfg.fdm {
        f.add(l.ball(v(0.0, -0.1, 0.0), v(0.75, 0.5, 0.95)), 0.05);
    } else {
        f.add(l.ball(v(0.0, -0.1, -0.35), v(0.42, 0.38, 0.55)), 0.03);
        f.add(l.sphere(v(0.0, -0.15, 0.36), 0.34), 0.03);
        for sx in [-1.0, 1.0] {
            for (z0, x1, z1, x2, z2) in [
                (0.4, 0.7, 1.0, 0.75, 1.5),
                (0.2, 1.0, 0.5, 1.35, 0.75),
                (0.0, 1.0, -0.2, 1.35, -0.6),
                (-0.1, 0.75, -0.7, 0.8, -1.35),
            ] {
                f.add(
                    Tube::new(
                        &[l.p(v(0.0, -0.05, z0)), l.p(v(sx * x1, -0.06, z1)), l.p(v(sx * x2, 0.05, z2))],
                        &[0.26, 0.26, 0.22],
                        false,
                    ),
                    0.03,
                );
            }
        }
    }
    book_on_chain(cfg, f)?;
    // wand through the sash at the right hip
    let (q, n) = on_robe(f, -62.0, 13.1, 6.5)?;
    let t = (n.cross(UP) * 0.42 + UP + n * 0.12).unit();
    let r = cfg.r_haft(0.36);
    let c = q + n * 0.25;
    f.add(Tube::new(&[c - t * 4.4 + n * 0.25, c, c + t * 1.6], &[cfg.pick(0.34, 0.52), r, r], false), 0.05);
    f.add(Cone(c + t * 1.4, c + t * 2.6, r + 0.08, r + 0.14), 0.05);
    f.add(Sphere(c + t * 3.0, 0.62), 0.05);
    f.add(Ring(c + t * 1.4, t.unit(), r + 0.02, 0.24), 0.03);
    collar(cfg, f);
    Ok(())
}

fn book_on_chain(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fat = cfg.pick(0.0, 0.12);
    let (q, n) = on_robe(f, 74.0, 6.9, 6.5)?;
    let b = surface_local(q + n * 0.55, n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit());
    let b = Local { c: b.c, r: b.r * rot(0.0, 9.0, 0.0), s: 1.0 };
    let (w, h, d) = (1.55, 2.0, cfg.pick(0.82, 1.15));
    // chain from the sash
    let mut pp: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 15) {
        let (p, m) = on_robe(f, 62.0 + 12.0 * t, 12.6 - 3.7 * t, 6.5)?;
        pp.push(p + m * (0.22 + 0.3 * t));
    }
    if cfg.fdm {
        f.add(Tube::new(&pp, &vec![0.52; pp.len()], false), 0.08);
    } else {
        for (i, p) in pp[1..].iter().copied().enumerate() {
            let dd = (pp[i + 1] - pp[i]).unit();
            let side = if i % 2 != 0 { dd.cross(n).unit() } else { n };
            f.add(Ring(p, (side + n * 0.3).unit(), 0.27, 0.17), 0.02);
        }
        f.add(Tube::new(&pp, &vec![0.2; pp.len()], false), 0.02);
    }
    let c = cfg.pick(0.5, 0.75);
    for s in [-1.0, 1.0] {
        f.add(b.cuboid(v(0.0, s * (d - c / 2.0), 0.0), v(w, c / 2.0 + 0.05, h), 0.08, M3::ID), 0.02);
    }
    f.add(b.cuboid(v(-0.08, 0.0, 0.0), v(w - 0.22, d - 0.05, h - 0.2), 0.05, M3::ID), 0.02);
    f.add(b.cuboid(v(-w + 0.15, 0.0, 0.0), v(0.28, d, h), 0.2, M3::ID), 0.03);
    f.add(b.ball(v(0.0, -d, 0.0), v(0.6 + fat, 0.28, 0.78 + fat)), 0.03); // boss
    if !cfg.fdm {
        f.sub(b.ball(v(0.0, -d - 0.3, 0.0), v(0.2, 0.25, 0.5)), 0.03); // slit pupil: the book is looking
        for sx in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                f.add(b.sphere(v(sx * (w - 0.25), -d + 0.02, sz * (h - 0.25)), 0.27), 0.03);
            }
        }
        f.add(b.cuboid(v(w - 0.05, 0.0, 0.0), v(0.18, d + 0.05, 0.3), 0.08, M3::ID), 0.03); // clasp
    }
    f.add(b.sphere(v(0.0, 0.0, h + 0.1), 0.45 + fat), 0.05);
    Ok(())
}

/// Tall collar, open at the throat and flaring up behind the head to points beside the jaw.
fn collar(cfg: &Cfg, f: &mut Field) {
    let n = at(0.45, 0.75, 19.4);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - n[0], p[1] - n[1] - 0.12 * (p[2] - n[2]).clamp(0.0, 9.0), p[2] - n[2]);
            let (th, r) = (x.atan2(-y), x.hypot(y));
            let t = cfg.pick(0.36, 0.55);
            let zz = z.clamp(0.0, 5.0);
            let a = th.abs();
            let top = 1.0 + 2.3 * ((a - 0.5) / 0.55).clamp(0.0, 1.0) - 0.5 * ((a - 1.1) / 0.8).clamp(0.0, 1.0)
                + 0.9 * ((a - 2.0) / 1.1).clamp(0.0, 1.0);
            let gap = (0.33 + 0.1 * zz - a) * r.max(0.5);
            let shell = ((r - 1.85 - 0.26 * zz - 0.045 * zz * zz).abs() - t) * 0.85;
            let rim = ((shell + t).clamp(0.0, 9.0).powi(2) + (z - top + 0.1).powi(2)).sqrt() - t * 1.3;
            smax(shell, ((z - top) * 0.75).max(-0.7 - z).max(gap), 0.15).min(rim.max(gap))
        }
    };
    f.add(Func(fnfn, n - v(4.6, 4.6, 1.0), n + v(4.6, 4.9, 4.6)), 0.1);
}

/// Bell sleeve from the elbow to a flat, hollow mouth round C, its lower side hanging.
fn bell(cfg: &Cfg, e: V3, c: V3, d: V3) -> impl Prim + 'static {
    let down = (-UP + d * UP.dot(d)).unit();
    let m = M3([d.cross(down) * -1.0, down, d]);
    let l = Local { c: e, r: m, s: 1.0 };
    let ln = (c - e).dot(d);
    let t = cfg.pick(0.36, 0.55);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = l.r.inv(p - l.c);
            let u = (z / ln).clamp(0.0, 1.0);
            let g = u * u * (3.0 - 2.0 * u);
            let (rx, ry, cy) = (1.12 + 0.16 * g, 1.12 + 1.0 * g, 0.95 * g);
            let th = (x / rx).atan2((y - cy) / ry);
            let q = ((x / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt();
            let r = x.hypot(y - cy);
            let rc = r / q.max(0.001);
            let rc = rc
                + (q * 2.0 - 0.6).clamp(0.0, 1.0)
                    * (0.12 * u * (7.0 * th + 2.0 * u).cos() + 0.16 * (1.3 - (z - ln + 0.35).abs() / 0.3).clamp(0.0, 1.0));
            let out = smax((r - rc) * 0.8, (-z - 0.6).max(z - ln), 0.14);
            let hole = smax((r - (rc - 2.0 * t)) * 0.8, ln - cfg.pick(1.5, 0.8) - z, 0.3);
            smax(out, -hole, 0.08)
        }
    };
    Func(fnfn, e.min(c) - V3::splat(3.6), e.max(c) + V3::splat(3.6))
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, s, hand, pole) in [
        (-1.0, at(-2.75, 1.0, 18.35), PINCH + v(-0.4, 1.8, 0.6), v(-1.0, 0.25, -0.75)),
        (1.0, at(3.35, 0.0, 18.35), PALM + v(0.75, 0.75, 0.05), v(0.9, 0.1, -0.7)),
    ] {
        let (ee, w) = place::two_bone(s, hand, 4.85, 4.85, pole);
        let (d, e) = ((w - ee).unit(), (ee - s).unit());
        let c = w - d * 1.2; // middle of the wrist in the mouth of the sleeve
        let upper = Union(vec![Box::new(Sphere(s, 1.45)), Box::new(Cone(s, ee, 1.4, 1.15)), Box::new(Sphere(ee, 1.2))], 0.3);
        f.add(Diff(upper, Ring(s + (ee - s) * 0.8, (e + d * 0.3).unit(), 1.36, 0.16), 0.18), 0.45);
        f.add(bell(cfg, ee, c, d), 0.25);
        f.add(Cone(c - d * 0.4, w, 0.72, 0.6), 0.08);
        if sx > 0.0 {
            palm_hand(cfg, f, w, d);
        } else {
            pinch_hand(cfg, f, w, d);
        }
    }
}

fn palm_hand(cfg: &Cfg, f: &mut Field, w: V3, d: V3) {
    let fwd = v(d[0], d[1], 0.1).unit();
    // fingertips no thinner than the print limit
    let ops = figure::open_hand_min(
        cfg,
        PALM,
        fwd,
        UP,
        cfg.pick(1.4, 1.2),
        0.5,
        cfg.pick(0.45, 0.35),
        (cfg.pick(0.33, 0.56), cfg.pick(0.32, 0.54)),
    );
    f.apply_ops(&ops);
    f.add(Cone(w, PALM - UP * 0.1, 0.6, 0.55), 0.2);
}

/// Paper between the thumb and the first finger, the other fingers fanned out.
fn pinch_hand(cfg: &Cfg, f: &mut Field, w: V3, _d: V3) {
    let rf = cfg.pick(0.31, 0.52);
    let c = PINCH + v(-0.4, 1.35, 0.85);
    let fw = v(0.1, -1.0, -0.1).unit();
    f.add(Cone(w, c, 0.6, 0.6), 0.2);
    f.add(Ellipsoid(c, v(0.5, 0.95, 0.85), rot(0.0, 10.0, 0.0)), 0.2);
    let p = PINCH;
    f.add(
        Tube::new(
            &undead::spline(
                &[c + fw * 0.6 + UP * 0.25, p + v(-0.05, -0.1, 0.95), p + v(0.0, -0.55, 0.4), p + v(0.0, -0.52, -0.5)],
                4,
            ),
            &vec![rf * 1.05; 13],
            false,
        ),
        0.08,
    );
    f.add(
        Tube::new(&undead::spline(&[c - UP * 0.45, p + v(0.2, 0.75, 0.0), p + v(0.1, 0.5, -0.5)], 4), &vec![rf * 1.15; 9], false),
        0.1,
    );
    let fans = [(-0.15, 0.75, -1.0, 0.75), (-0.45, 0.6, -0.85, 1.3), (-0.8, 0.35, -0.6, 1.75)];
    for (i, (x, _z, dy, dz)) in fans.into_iter().step_by(cfg.choose(1, 2)).enumerate() {
        let i = i as f64;
        let a = c + v(x * 0.5, -0.45 + 0.2 * i, 0.3 + 0.12 * i);
        let b = a + v(x, dy, dz).unit() * 1.05;
        let e = b + v(x * 0.7, dy * 1.5, dz * 0.45).unit() * 0.85;
        f.add(Tube::new(&undead::spline(&[a, b, e], 4), &[rf; 9], false), 0.06);
    }
}

/// Offset of the sheet along its normal: a lazy curl, the lower edge lifting.
fn paper_w(u: f64, vv: f64) -> f64 {
    let t = (-vv / PH).clamp(0.0, 1.0);
    0.38 * (1.5 * u / PW + 0.6).sin() * (0.25 + t)
        - 0.75 * (t - 0.55).clamp(0.0, 1.0).powi(2) * 3.0 * (-u / PW + 0.2).clamp(0.0, 1.2)
}

fn seg_d(u: f64, vv: f64, a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((u - a.0) * dx + (vv - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (u - a.0 - t * dx).hypot(vv - a.1 - t * dy)
}

fn burn_d(u: f64, vv: f64) -> f64 {
    let a = (vv - BURN.1).atan2(u - BURN.0);
    (u - BURN.0).hypot(vv - BURN.1) - (2.35 + 0.22 * (9.0 * a).sin() + 0.12 * (17.0 * a + 1.0).sin())
}

fn paper(cfg: &Cfg, f: &mut Field) {
    let l = *PAPER;
    let t = cfg.pick(0.38, 0.6);
    let gw = cfg.pick(0.16, 0.24);
    // local -y faces the reader; x runs to the viewer's right
    let ff = vec![((-0.75, -2.35), (-0.75, -4.5)), ((-0.75, -2.35), (0.6, -2.35)), ((-0.75, -3.35), (0.3, -3.35))];
    let lines = vec![((-1.9, -0.95), (-0.9, -0.95)), ((0.9, -0.95), (1.9, -0.95)), ((-2.0, -5.35), (-0.6, -5.35))];
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([u, w, vv]) = l.r.inv(p - l.c);
            let w = w - paper_w(u, vv);
            let edge = (u.abs() - PW).max(vv).max(-vv - PH);
            let b = burn_d(u, vv);
            let edge = smax(edge, -b, 0.1);
            let th = t + 0.12 * (1.0 - (b - 0.3).abs() / 0.35).clamp(0.0, 1.0); // charred lip
            let d = smax((w.abs() - th) * 0.88, edge * 0.9, 0.16);
            let mut g: f64 = 9.0;
            for (a, c) in ff.iter().copied() {
                g = g.min(seg_d(u, vv, a, c) - gw * 1.45);
            }
            if !cfg.fdm {
                g = g.min((((u + 0.1) / 1.0).hypot(vv + 3.4) - 1.72).abs() - gw * 0.8); // ringed mark
                for (a, c) in lines.iter().copied() {
                    g = g.min(seg_d(u, vv, a, c) - 0.13);
                }
            }
            smax(d, -g.max(w + t - cfg.pick(0.2, 0.25)), 0.05)
        }
    };
    f.add(Func(fnfn, l.c - v(4.4, 2.6, 7.4), l.c + v(4.4, 2.6, 1.4)), 0.05);
}

/// Black flame standing in the palm, its tongues wrapping the burnt corner.
fn flame(cfg: &Cfg, f: &mut Field) {
    let c = PALM + UP * 0.35;
    let k = cfg.pick(0.12, 0.25);
    let tip = cfg.pick(0.33, 0.52);
    f.add(
        Union(
            vec![Box::new(Sphere(c + UP * 0.7, 0.95)), Box::new(Cone(c + UP * 0.8, c + UP * 2.6 + v(-0.3, 0.0, 0.0), 1.0, 0.55))],
            0.4,
        ),
        0.12,
    );
    let tongues = vec![
        ((0.5, -0.2), v(0.7, -0.4, 1.8), v(0.2, -0.3, 3.4), v(0.9, -0.2, 5.1), 0.72),
        ((-0.4, -0.3), v(-0.9, -0.5, 1.6), v(-0.5, -0.4, 2.9), v(-1.3, -0.5, 4.3), 0.72),
        ((-0.4, 0.4), v(-0.7, 0.6, 1.9), v(-0.3, 0.6, 3.7), v(-1.0, 0.7, 5.6), 0.72),
        ((0.4, 0.5), v(1.0, 0.6, 1.3), v(0.9, 0.5, 2.4), v(1.5, 0.5, 3.4), 0.6),
        ((0.0, -0.6), v(0.1, -1.0, 1.1), v(-0.2, -0.9, 2.1), v(0.2, -1.1, 3.1), 0.58),
    ];
    for ((x, y), a, b, e, r) in tongues[..cfg.choose(5, 4)].iter().copied() {
        let qq = undead::spline(&[c + v(x, y, 0.3), c + a, c + b, c + e], 6);
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &[0.0, 0.35, 1.0], &[r * 0.9, r, tip])).collect::<Vec<_>>(),
                false,
            ),
            k,
        );
    }
    // little flames running along the burnt edge
    let l = *PAPER;
    for (mut a, ln) in [(172.0_f64, 1.0), (140.0, 1.5), (106.0, 1.3)].into_iter().take(cfg.choose(3, 2)) {
        a = a.to_radians();
        let (u, vv) = (BURN.0 + 2.4 * a.cos(), BURN.1 + 2.4 * a.sin());
        let q = l.p(v(u, paper_w(u, vv) - 0.25, vv));
        f.add(
            Tube::new(
                &undead::spline(&[q - UP * 0.3, q + v(0.2, -0.3, 0.5 * ln), q + v(-0.05, -0.2, 1.2 * ln)], 5),
                &linspace(cfg.pick(0.45, 0.6), tip, 11).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.45, 0.8, 19.8), l.p(v(0.0, 0.4, -1.3)), 1.1, 1.02), 0.3);
    let jj = Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() };
    let (body, det) = bandit::head_ops(cfg, &jj, false, false, 0.82, 0.0, false);
    let (face, _ears) = elf::face_ops(cfg, &jj);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all.extend(face);
        all
    });
    for sx in [-1.0, 1.0] {
        // long drow ears, swept out and up
        let (a, b, t) = (v(sx * 1.75, 0.2, -0.35), v(sx * 2.85, 0.75, 0.3), v(sx * 4.05, 1.35, 1.35));
        f.add(
            Tube::new(&[a, b, t].into_iter().map(|q| l.p(q)).collect::<Vec<_>>(), &[0.62, 0.55, cfg.r_feature(0.32)], false),
            0.12,
        );
        if !cfg.fdm {
            f.sub(l.cone(v(sx * 2.05, -0.28, -0.15), v(sx * 3.0, 0.3, 0.52), 0.2, 0.12), 0.1);
            f.add(l.sphere(v(sx * 1.95, -0.15, -0.95), 0.26), 0.03); // stud
        }
    }
    // sneer: one corner of the mouth pulled down, deep fold
    if !cfg.fdm {
        f.sub(l.cone(v(-0.5, -2.2, -1.47), v(-0.82, -1.95, -1.75), 0.09, 0.09), 0.06);
        f.sub(l.cone(v(0.5, -2.2, -1.45), v(0.78, -2.0, -1.38), 0.08, 0.08), 0.06);
        for sx in [-1.0, 1.0] {
            f.add(l.cone(v(sx * 0.08, -2.2, -1.25), v(sx * 0.4, -2.17, -1.3), 0.13, 0.13), 0.06);
        }
    }
    f.add(l.cone(v(0.0, -1.95, -2.1), v(0.0, -2.3, cfg.pick(-2.95, -2.65)), cfg.pick(0.46, 0.6), cfg.r_feature(0.3)), 0.25); // pointed beard
    // brows: the right one flat and heavy, the left one arched over the monocle
    f.add(
        Tube::new(
            &[(-0.22, -2.3, 0.4), (-0.75, -2.18, 0.5), (-1.35, -1.8, 0.6)]
                .into_iter()
                .map(|q| l.p(v(q.0, q.1, q.2)) + l.r.0[1] * cfg.pick(0.0, 0.28))
                .collect::<Vec<_>>(),
            &[cfg.r_feature(0.24), cfg.r_feature(0.24), cfg.r_feature(0.16)],
            false,
        ),
        0.07,
    );
    f.add(
        Tube::new(
            &undead::spline(
                &[(0.22, -2.3, 0.62), (0.75, -2.08, 1.22), (1.4, -1.6, 0.95)]
                    .into_iter()
                    .map(|q| l.p(v(q.0, q.1, q.2)) + l.r.0[1] * cfg.pick(0.0, 0.28))
                    .collect::<Vec<_>>(),
                4,
            ),
            &vec![cfg.r_feature(0.22); 9],
            false,
        ),
        0.07,
    );
    // monocle and its cord
    let (c, n) = (l.p(v(0.68, -2.16, -0.05)), l.r * v(0.22, -1.0, 0.0).unit());
    f.add(sculpt::disc(c - n * 0.35, c + n * 0.12, 0.5 * HS, 0.5 * HS, 0.1), 0.04);
    f.add(Ring(c + n * 0.12, n.unit(), 0.62 * HS, cfg.pick(0.23, 0.36)), 0.03);
    if !cfg.fdm {
        f.sub(Ellipsoid(c + n * 0.34, v(0.46, 0.46, 0.27), place::frame(n, UP)), 0.03);
        let cord = undead::spline(
            &[
                l.p(v(1.1, -2.0, -0.35)),
                l.p(v(1.4, -1.55, -1.1)),
                l.p(v(1.45, -1.3, -2.0)),
                at(2.35, -0.9, 20.7),
                at(2.05, -1.3, 18.9),
            ],
            5,
        );
        f.add(Tube::new(&cord, &vec![0.33; cord.len()], false), 0.05);
    }
    // slicked hair: a cap with a widow's peak, combed grooves running back to the braid
    f.add(l.ball(v(0.0, 0.5, 0.72), v(1.95, 2.18, 1.98)), 0.06);
    // hairline: a raised edge from the temples up and down again to a widow's peak
    let mut line: Vec<V3> = Vec::new();
    for (mut a, z) in [
        (-72.0_f64, 0.55),
        (-60.0, 1.25),
        (-42.0, 1.75),
        (-22.0, 1.8),
        (0.0, 1.3),
        (22.0, 1.8),
        (42.0, 1.75),
        (60.0, 1.25),
        (72.0, 0.55),
    ] {
        a = a.to_radians();
        let q = f
            .surface_point(l.p(v(0.0, 0.4, 0.3)), l.r * v(a.sin() * 1.8, -a.cos() * 1.8, z - 0.3), 3.2)
            .ok_or("no surface here")?;
        line.push(q);
    }
    let line = undead::spline(&line, 5);
    let top = l.p(v(0.0, 0.3, 1.0));
    for j in 0..6 {
        // solid hair from the edge back over the crown
        f.add(
            Tube::new(
                &line
                    .iter()
                    .copied()
                    .map(|q| top + (q - top) * (1.03 - 0.09 * j as f64) + l.r.0[2] * 0.11 * j as f64)
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.3, 0.36); line.len()],
                false,
            ),
            0.12,
        );
    }
    for sx in [-1.0, 1.0] {
        f.add(l.cone(v(sx * 1.35, -0.55, 1.2), v(sx * cfg.pick(1.72, 1.45), -0.75, -0.2), 0.45, cfg.r_feature(0.3)), 0.2); // sideburn
    }
    let n = cfg.choose(17, 8);
    for i in 0..n {
        let a = (-96.0 + 192.0 * i as f64 / (n as f64 - 1.0)).to_radians();
        let mut qq: Vec<V3> = Vec::new();
        for t in linspace(cfg.pick(0.2, 0.32), 0.92, 12) {
            let b = PI * t;
            let q = v(a.sin() * b.sin(), -b.cos(), a.cos() * b.sin());
            let p = f.surface_point(l.p(v(0.0, 0.5, 0.7)), l.r * q, 2.6);
            if let Some(p) = p {
                qq.push(p);
            }
        }
        if qq.len() > 3 {
            f.sub(Tube::new(&qq, &vec![cfg.pick(0.1, 0.16); qq.len()], false), cfg.pick(0.12, 0.2));
        }
    }
    st.crown = l.p(v(0.0, 0.5, 2.7))[2] - H;
    braid(cfg, f, l)?;
    Ok(())
}

fn braid(cfg: &Cfg, f: &mut Field, l: Local) -> Result<()> {
    let a = l.p(v(0.0, 2.45, 0.5));
    let mut b = vec![a, l.p(v(-0.05, 3.35, -0.35)), v(0.35, 4.75, H + 21.4), v(0.2, 3.55, H + 19.4)];
    for z in [17.6_f64, 15.6, 13.4, 11.4, 9.6] {
        let (q, n) = on_robe(f, 180.0 + 3.0 * z.sin(), z, 6.5)?;
        b.push(q + n * 0.42);
    }
    let b = undead::spline(&b, 8);
    let w = linspace(0.86, 0.66, b.len()).collect::<Vec<_>>();
    f.add(Tube::new(&b, &w.iter().copied().map(|t| t * 0.72).collect::<Vec<_>>(), false), 0.1);
    let ph = linspace(0.0, 2.0 * PI * 4.6, b.len()).collect::<Vec<_>>();
    for j in 0..3 {
        let mut qq: Vec<V3> = Vec::new();
        for (i, c) in b.iter().copied().enumerate() {
            let d = (b[(i + 1).min(b.len() - 1)] - b[i.saturating_sub(1)]).unit();
            let x = (v(1.0, 0.0, 0.0) - d * d[0]).unit();
            let t = ph[i] + j as f64 * 2.0 * PI / 3.0;
            qq.push(c + (x * 0.62 * t.sin() + d.cross(x) * 0.42 * (2.0 * t).sin()) * w[i]);
        }
        f.add(
            Tube::new(&qq, &w.iter().copied().map(|h| h * cfg.pick(0.44, 0.52)).collect::<Vec<_>>(), false),
            cfg.pick(0.04, 0.15),
        );
    }
    let d = (b[b.len() - 1] - b[b.len() - 3]).unit();
    for q in [b[0], b[b.len() - 1]] {
        // clasps
        f.add(Ring(q, (if q == b[b.len() - 1] { d } else { (b[1] - b[0]).unit() }).unit(), 0.62, cfg.pick(0.32, 0.42)), 0.04);
    }
    f.add(Cone(b[b.len() - 1], b[b.len() - 1] + d * 1.7, 0.62, cfg.r_feature(0.32)), 0.08);
    Ok(())
}

/// Strokes of the runes between the two rings, as 2-D segments.
fn runes(cfg: &Cfg) -> Vec<(V3, V3)> {
    let glyphs = vec![
        vec![((0.0, -1.0), (0.0, 1.0)), ((0.0, 1.0), (0.7, 0.3))],
        vec![((-0.6, -1.0), (0.6, 1.0)), ((-0.6, 1.0), (0.6, -1.0))],
        vec![((-0.5, -1.0), (-0.5, 1.0)), ((-0.5, 0.0), (0.6, 0.9)), ((-0.5, 0.0), (0.6, -0.9))],
        vec![((-0.6, -1.0), (0.0, 1.0)), ((0.0, 1.0), (0.6, -1.0))],
        vec![((0.0, -1.0), (0.0, 1.0)), ((-0.7, 0.2), (0.0, 1.0)), ((0.7, 0.2), (0.0, 1.0))],
    ];
    let mut out: Vec<(V3, V3)> = Vec::new();
    let n = cfg.choose(18, 12);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let (o, t) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let c = CIRCLE + o * 8.75;
        let s = cfg.pick(0.6, 0.62);
        for (p, q) in glyphs[i * 2 % 5].iter().copied() {
            out.push((c + (t * p.0 + o * p.1) * s, c + (t * q.0 + o * q.1) * s));
        }
    }
    out
}

fn floor_ops(cfg: &Cfg, r_top: f64) -> Vec<Op> {
    let n2 = Noise2::new(0.8, 12);
    let (gw, gd) = (cfg.pick(0.2, 0.3), cfg.pick(0.34, 0.4));
    let mut segs = runes(cfg);
    let star = common::arange(0.0, 7.0, 1.0)
        .map(|t| t * 2.0 * PI / 7.0 - PI / 2.0)
        .map(|a| CIRCLE + v(a.cos(), a.sin(), 0.0) * 7.5)
        .collect::<Vec<_>>();
    segs.extend((0..7).map(|i| (star[i], star[(i + 3) % 7])));
    let fnfn = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let (cx, cy) = (x - CIRCLE[0], y - CIRCLE[1]);
        let rr = cx.hypot(cy);
        let mut g = (rr - 7.6).abs().min((rr - 9.9).abs()) - 0.06;
        for (a, b) in segs.iter() {
            g = g.min(seg_d(x, y, (a[0], a[1]), (b[0], b[1])));
        }
        let top = FLOOR + 0.025 * n2.at(x, y);
        // joints of the paving outside the circle
        let th = cy.atan2(cx);
        let j = (modulo(th * 12.0 / (2.0 * PI), 1.0) - 0.5).abs() * rr * 2.0 * PI / 12.0;
        let top = top - 0.3 * (1.2 - j / 0.2).clamp(0.0, 1.0) * f64::from(rr > 9.9);
        let top = top - gd * (1.4 - g / gw).clamp(0.0, 1.0);
        let top = top - 0.5 * ((r - r_top + 0.8) / 0.8).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 0.9)), 0.0)]
}

/// Books with the skull inkwell and its quill on top.
fn stack_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mut z = FLOOR - 0.1;
    for (_i, (w, d, mut h, a, ox, oy)) in [
        (2.65, 2.05, 0.95, 68.0, 0.0, 0.0),
        (2.4, 1.9, 0.8, 42.0, 0.0, 0.05),
        (2.35, 1.75, 0.95, 80.0, 0.05, -0.1),
        (2.0, 1.6, 0.75, 55.0, -0.05, 0.1),
    ]
    .into_iter()
    .take(cfg.choose(4, 3))
    .enumerate()
    {
        let k = cfg.pick(0.6, 0.9);
        h = cfg.pick(h, h + 0.3);
        let l = Local { c: at(STACK[0] + ox, STACK[1] + oy, z + h), r: rot(0.0, 0.0, a), s: 1.0 };
        for s in [-1.0, 1.0] {
            ops.push(add(l.cuboid(v(0.0, 0.0, s * (h - k / 2.0)), v(w, d, k / 2.0), 0.1, M3::ID), 0.0));
        }
        ops.push(add(
            l.cuboid(v(-0.12, 0.0, 0.0), v(w - cfg.pick(0.35, 0.27), d - cfg.pick(0.3, 0.13), h - 0.1), 0.05, M3::ID),
            0.02,
        ));
        ops.push(add(l.cuboid(v(-w + 0.2, 0.0, 0.0), v(0.35, d, h), 0.3, M3::ID), 0.05));
        if !cfg.fdm {
            for t in [-0.55, 0.0, 0.55] {
                ops.push(add(l.cuboid(v(-w + 0.05, t * d, 0.0), v(0.32, 0.17, h * 0.92), 0.12, M3::ID), 0.05));
            }
        }
        z += 2.0 * h - 0.04;
    }
    // skull, turned to the front
    let s: f64 = 0.82;
    let l = Local { c: at(STACK[0], STACK[1] - 0.1, z + 1.55 * s), r: rot(0.0, 0.0, 14.0), s };
    ops.push(add(l.ball(v(0.0, 0.3, 0.35), v(1.6, 1.85, 1.6)), 0.1));
    ops.push(add(l.ball(v(0.0, -1.0, -0.7), v(1.05, 0.8, 1.05)), 0.4));
    ops.push(add(l.cuboid(v(0.0, 0.1, -1.4), v(1.0, 1.2, 0.4), 0.2, M3::ID), 0.3));
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ball(v(sx * 1.05, -1.0, -0.35), v(0.45, 0.5, 0.3)), 0.15));
        ops.push(sub(l.ball(v(sx * 0.62, -1.7, 0.05), v(0.46, 0.7, 0.46)), 0.08));
        ops.push(sub(l.ball(v(sx * 1.6, -0.6, 0.0), v(0.4, 0.6, 0.6)), 0.2));
    }
    ops.push(sub(l.cone(v(0.0, -1.85, -0.75), v(0.0, -1.75, -0.45), 0.24, 0.12), 0.05));
    if !cfg.fdm {
        for x in [-0.6, -0.3, 0.0, 0.3, 0.6] {
            ops.push(sub(l.cone(v(x, -1.95 + 0.4 * x * x, -1.2), v(x, -1.95 + 0.4 * x * x, -1.75), 0.09, 0.09), 0.03));
        }
    }
    let top = l.p(v(0.0, 0.35, 1.8));
    ops.push(add(Ring(top, UP, 0.82, cfg.pick(0.3, 0.42)), 0.05)); // brass rim of the well
    if !cfg.fdm {
        ops.push(sub(Ellipsoid(top + UP * 0.35, v(0.62, 0.62, 0.75), M3::ID), 0.05));
    }
    // quill
    let a = top + v(-0.15, 0.0, -0.5);
    let q = undead::spline(&[a, a + v(0.5, 0.2, 1.9), a + v(1.15, 0.6, 3.7), a + v(1.5, 1.2, 5.4)], 6);
    let r0 = cfg.pick(0.36, 0.55);
    ops.push(add(Tube::new(&q, &linspace(r0, r0, q.len()).collect::<Vec<_>>(), false), 0.05));
    let d = (q[q.len() - 1] - q[5]).unit();
    let side = d.cross(v(0.3, -1.0, 0.2)).unit();
    let n = d.cross(side);
    let c = q[12];
    let vane = Ellipsoid(c + d * 0.3, v(0.95, cfg.pick(0.55, 0.72), 2.5), M3([side, n, d]));
    ops.push(add(vane, 0.08));
    if !cfg.fdm {
        for t in [-1.3, -0.5, 0.3, 1.1] {
            // split barbs
            let p = c + d * (0.3 + t);
            for sg in [-1.0, 1.0] {
                ops.push(sub(Cone(p + side * sg * 0.62, p + side * sg * 1.1 + d * 0.35, 0.08, 0.13), 0.04));
            }
        }
    }
    ops
}

/// Earlier exams: crumpled balls, a scorched sheet and flakes of ash.
fn litter_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for (i, (x, y, r)) in [(5.9, -5.6, 1.25), (8.6, -3.0, 0.95), (2.6, -9.0, 1.0)].into_iter().enumerate() {
        let c = at(x, y, FLOOR + r * 0.78);
        let mut rg = Rng::new((60 + i) as u64);
        let n = (0..26).map(|_| rg.normal3(0.0, 1.0).unit()).collect::<Vec<_>>();
        let d = rg.uniforms(0.8, 1.05, n.len()).into_iter().map(|t| r * t).collect::<Vec<_>>();
        let pit = cfg.pick(0.2, 0.0);
        // facets, with a groove along some of the creases between them
        let ball = move |q: V3| {
            let p = q - c;
            let (mut h0, mut h1) = (f64::NEG_INFINITY, f64::NEG_INFINITY); // the largest and the second
            for h in n.iter().zip(&d).map(|(n, d)| p.dot(*n) - d) {
                if h > h0 {
                    (h0, h1) = (h, h0);
                } else {
                    h1 = h1.max(h);
                }
            }
            let crease = f64::from((3.0 * p[0] + 4.0 * p[2]).sin() > -0.2);
            (h0 + pit * (1.0 - (h0 - h1) / 0.22).clamp(0.0, 1.0) * crease) * 0.7
        };
        ops.push(add(Func(ball, c - V3::splat(r + 0.5), c + V3::splat(r + 0.5)), 0.03));
    }
    let l = Local { c: at(-6.4, -6.6, FLOOR + 0.1), r: rot(0.0, 0.0, 32.0), s: 1.0 };
    let sheet = move |p: V3| {
        let V3([u, vv, w]) = l.r.inv(p - l.c);
        let w0 = 0.12 + 0.28 * (-u / 1.8).clamp(0.0, 1.2).powi(2);
        let a = (vv - 2.0).atan2(u - 1.7);
        let e = (u.abs() - 1.8).max(vv.abs() - 2.3).max(1.7 + 0.22 * (8.0 * a).sin() - (u - 1.7).hypot(vv - 2.0));
        let mut g: f64 = 9.0;
        for q in [-1.5, -0.7, 0.1] {
            g = g.min(seg_d(u, vv, (-1.2, q), (if q < 0.0 { 0.9 } else { 0.0 }, q)) - 0.1);
        }
        smax(smax((w - w0 - 0.3).max(-w - 0.4) * 0.85, e, 0.12), -g.max(w0 + 0.12 - w), 0.04)
    };
    ops.push(add(Func(sheet, l.c - v(3.2, 3.2, 0.5), l.c + v(3.2, 3.2, 1.2)), 0.02));
    let mut rng = Rng::new(42);
    for (x, y) in [(-2.6, -8.4), (-1.0, -7.4), (-4.0, -9.4), (-8.7, -3.4), (0.6, -8.0)].into_iter().take(cfg.choose(5, 0)) {
        ops.push(add(
            Ellipsoid(
                at(x, y, FLOOR),
                v(rng.uniform(0.45, 0.7), rng.uniform(0.35, 0.5), 0.32),
                rot(8.0, 5.0, rng.uniform(0.0, 180.0)),
            ),
            0.03,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 28.5), cfg.vox(0.115));
    clothes(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f)?;
    paper(cfg, &mut f);
    flame(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m = f.to_solid()?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = floor_ops(cfg, r_top);
            all.extend(stack_ops(cfg));
            all.extend(litter_ops(cfg));
            all
        },
        cfg.vox(0.115),
        0.6,
    );
    g.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    g.fill_voids();
    let out = bevel_base(DIAM, cfg).union(&g.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
