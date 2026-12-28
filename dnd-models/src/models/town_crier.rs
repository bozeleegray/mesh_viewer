//! Town Crier (#1720), Medium NPC, 25 mm base: a stout man in full voice, the bell swung high and the news unrolled.
use crate::figure;
use crate::bases::stones;
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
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
/// cobble tops above the base top
const FLOOR: f64 = 0.45;
const HEAD_C: V3 = v(0.15, 0.55, 24.2);
const HS: f64 = 1.12;
const HEAD_R: M3 = M3([
    v(0.9757648823399446, 0.20740522838853231, -0.0697564737441253),
    v(-0.21793181665686653, 0.9498152340241294, -0.2244030848814838),
    v(0.01971338836303906, 0.23416680476273588, 0.9719965482790865),
]);
const BELL_HAND: V3 = v(-5.7, -1.3, 25.2);
const BELL_D: V3 = v(-0.49546252205588626, -0.49546252205588626, 0.7134660317604762);
/// the scroll faces a little to his left
const YAW: f64 = 14.0;
static SHEET: LazyLock<Local> = LazyLock::new(|| Local { c: at(6.05, -4.9, 0.0), r: rot(0.0, 0.0, YAW), s: 1.0 });
const ROLL_Z: f64 = 15.2;
const SHEET_W: f64 = 1.95;
const SCROLL_HAND: V3 = v(2.993568462230611, -5.6620539711389535, 18.4);
const COAT: [[f64; 5]; 9] = [
    [3.6, 5.0, 4.5, 0.0, 0.75],
    [6.5, 4.45, 4.0, 0.0, 0.55],
    [9.0, 3.95, 3.65, 0.0, 0.1],
    [11.0, 3.95, 3.8, 0.0, -0.2],
    [12.8, 3.8, 3.6, 0.0, -0.05],
    [14.8, 3.55, 2.95, 0.0, 0.45],
    [16.3, 3.1, 2.3, 0.0, 0.75],
    [17.5, 2.0, 1.7, 0.0, 0.8],
    [18.6, 1.3, 1.3, 0.0, 0.7],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[4]).collect::<Vec<_>>()));
const POST: [f64; 2] = [7.3, 5.3];
const POST_H: f64 = 13.2;
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (hip, knee, ankle, fwd) in [
        (at(-1.7, 0.2, 9.0), at(-2.3, -1.3, 5.7), at(-2.5, -1.2, FLOOR + 1.7), (-0.35, -1.0)),
        (at(1.7, 0.5, 9.0), at(2.2, 0.2, 5.6), at(2.3, 1.5, FLOOR + 1.7), (0.4, -1.0)),
    ] {
        f.add(Union(vec![Box::new(Cone(hip, knee, 2.0, 1.4))], 0.3), 0.3);
        let d = (ankle - knee).unit();
        f.add(Ring(knee + d * 0.5, d.unit(), 1.02, cfg.pick(0.34, 0.42)), 0.1); // knee band of the breeches
        let calf = knee + (ankle - knee) * 0.42 + v(0.0, 0.28, 0.0);
        f.add(Union(vec![Box::new(Cone(knee, calf, 1.05, 1.18)), Box::new(Cone(calf, ankle, 1.18, 0.8))], 0.3), 0.12);
        shoe(cfg, f, ankle, fwd);
    }
}

fn shoe(cfg: &Cfg, f: &mut Field, ankle: V3, fwd: (f64, f64)) {
    let w = v(fwd.0, fwd.1, 0.0).unit();
    let l = Local { c: v(ankle[0], ankle[1], H + FLOOR - 0.12), r: M3([w.cross(UP), w, UP]), s: 1.0 }; // y is forward
    f.apply_ops(&[
        add(l.ball(v(0.0, 0.9, 0.95), v(1.02, 2.1, 0.85)), 0.35),
        add(l.ball(v(0.0, 2.1, 0.72), v(1.0, 1.05, 0.62)), 0.35),
        add(l.cone(v(0.0, -0.1, 1.0), v(0.0, 0.0, 2.0), 1.0, 0.92), 0.3),
        add(l.cuboid(v(0.0, 1.15, 0.24), v(0.98, 2.05, 0.25), 0.15, M3::ID), 0.08),
        add(l.cuboid(v(0.0, -0.45, 0.3), v(0.85, 0.7, 0.5), 0.15, M3::ID), 0.1),
    ]);
    let t = rot(-32.0, 0.0, 0.0);
    f.add(l.cuboid(v(0.0, 1.0, 1.85), v(0.62, 0.3, 0.85), 0.2, rot(-25.0, 0.0, 0.0)), 0.1); // tongue
    f.add(l.cuboid(v(0.0, 1.5, 1.55), v(0.85, 0.62, 0.3), 0.12, t), 0.05); // buckle
    if !cfg.fdm {
        f.sub(l.cuboid(v(0.0, 1.6, 1.86), v(0.5, 0.3, 0.2), 0.08, t), 0.04);
    }
}

/// Hem of the skirts: cut away from the waist in front, a vent at the back.
fn hem_z(cfg: &Cfg, th: f64) -> f64 {
    let a = th.abs();
    let z = 3.75 + 0.14 * (4.0 * th + 1.0).sin();
    let z = z + 5.6 * (1.0 - (a / 0.62).powf(1.5)).clamp(0.0, 1.0).powf(0.8);
    z + cfg.pick(3.2, 0.0) * (1.0 - (PI - a) / 0.13).clamp(0.0, 1.0)
}

struct Coat {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Coat {
    fn new(cfg: &Cfg) -> Coat {
        Coat { lo: at(-6.6, -6.0, 2.6), hi: at(6.6, 6.8, 18.8), cfg: *cfg }
    }
}

impl Prim for Coat {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(COAT[0][0], COAT[COAT.len() - 1][0]);
        let (rx, ry) = (RX.at(z), RY.at(z));
        let (x, y) = (p[0] - CX.at(z), p[1] - CY.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        let low = ((9.5 - z) / 5.0).clamp(0.0, 1.0);
        let side = ((th.abs() - 0.5) / 0.5).clamp(0.0, 1.0);
        let rc = rc + near * low * side * (0.42 * (10.0 * th).cos() + 0.16 * (5.0 * th + 1.0).cos());
        // overlapping front edge, and the pull of the buttons over the belly
        let rc = rc
            + near
                * 0.2
                * ((th + 0.05) / 0.05).clamp(0.0, 1.0)
                * ((0.75 - th) / 0.4).clamp(0.0, 1.0)
                * ((z - 8.6) / 0.5).clamp(0.0, 1.0);
        let hem = hem_z(&self.cfg, th);
        let hem = hem + (8.2 - hem) * ((rc - self.cfg.pick(1.05, 2.2) - r) / 0.8).clamp(0.0, 1.0); // hollow under the skirts
        let slope =
            (hem_z(&self.cfg, (th + 0.03).clamp(-PI, PI)) - hem_z(&self.cfg, (th - 0.03).clamp(-PI, PI))) / (0.06 * rc.max(1.0));
        let g = 1.0 / (1.0 + (slope * slope).min(60.0)).sqrt(); // the hem climbs steeply up the front edges
        let rc = rc
            + 0.2 * ((1.0 - ((z - hem) * g - 0.55).abs() / 0.3) * 3.0).clamp(0.0, 1.0) * near * ((8.6 - z) / 0.5).clamp(0.0, 1.0); // braid along the edge
        smax(0.82 * (r - rc), (0.9 * g * (hem + H - p[2])).max(p[2] - H - COAT[COAT.len() - 1][0]), 0.22)
    }
}

fn on_coat(f: &Field, deg: f64, z: f64, t_max: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), v(a.sin(), -a.cos(), 0.0), t_max).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Centre line of the baldric, from the left shoulder to the right hip and up the back: on the bare coat, lifted
/// clear of the frogging so that it lies flat over it.
fn baldric_path(f: &Field, n: usize) -> Result<Vec<V3>> {
    let path = vec![
        [100.0, 16.7],
        [62.0, 16.1],
        [40.0, 14.9],
        [18.0, 13.2],
        [-6.0, 11.6],
        [-32.0, 10.4],
        [-62.0, 9.6],
        [-95.0, 9.3],
        [-130.0, 9.9],
        [-158.0, 11.3],
        [-185.0, 13.2],
        [-215.0, 15.2],
        [-245.0, 16.5],
    ];
    let t = linspace(0.0, path.len() as f64 - 1.0, n).collect::<Vec<_>>();
    let col = |i: usize| Pchip::new((0..path.len()).map(|k| k as f64).collect(), path.iter().map(|p: &[f64; 2]| p[i]).collect());
    let (a, z) = (col(0), col(1));
    let mut out: Vec<_> = Vec::new();
    for (u, vv) in t.into_iter().map(|t| (a.at(t), z.at(t))) {
        let (q, m) = on_coat(f, u, vv, 6.5)?;
        out.push(q + m * 0.34 * ((50.0 - (u - 5.0).abs()) / 15.0).clamp(0.0, 1.0));
    }
    Ok(out)
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Coat::new(cfg), 0.1);
    let fat = cfg.pick(0.0, 0.1);
    let strap = baldric_path(f, 61)?;
    // frogging: a bar of braid with a loop at each end, a ball button in the middle
    let rows = cfg.choose(vec![9.4, 10.9, 12.4, 13.9, 15.3], vec![9.6, 11.8, 14.0]);
    for z in rows {
        let w = interp(z, &[9.0, 15.4], &[24.0, 30.0]);
        let p = {
            let mut list = Vec::new();
            for a in linspace(-w, w, 15) {
                list.push(on_coat(f, 1.0 + a, z + 0.25 * (a / w).powi(2), 6.5)?.0);
            }
            list
        };
        f.add(Tube::new(&p, &vec![0.3 + fat * 1.5; 15], false), 0.04);
        for e in [p[0], p[p.len() - 1]] {
            f.add(Sphere(e, 0.48 + fat), 0.05);
        }
        let (q, n) = on_coat(f, 1.0, z, 6.5)?;
        f.add(Sphere(q + n * 0.12, 0.5 + fat), 0.04);
    }
    // pocket flaps with buttons, coat-tail buttons at the back of the waist
    for sx in [-1.0, 1.0] {
        let (q, n) = on_coat(f, sx * 66.0, 8.4, 6.5)?;
        let n = v(n[0], n[1], 0.15).unit();
        let b = Local { c: q, r: M3([UP.cross(-n), -n, UP.cross(-n).cross(-n).unit()]), s: 1.0 };
        f.add(b.cuboid(v(0.0, 0.0, 0.0), v(1.35, 0.42, 0.7), 0.2, M3::ID), 0.06);
        if !cfg.fdm {
            f.add(b.sphere(v(0.0, -0.4, -0.15 * b.r.0[2][2]), 0.3), 0.04);
        }
        let (q, n) = on_coat(f, 180.0 - sx * 24.0, 10.0, 6.5)?;
        f.add(Sphere(q + n * 0.05, 0.48 + fat), 0.05);
    }
    // baldric carrying the staff
    for dz in [-0.4, 0.0, 0.4] {
        f.add(
            Tube::new(&strap.iter().copied().map(|q| q + UP * dz).collect::<Vec<_>>(), &vec![0.4 + fat; strap.len()], false),
            0.1,
        );
    }
    // neckcloth: a wrapped stock and a two-tier fall of lace
    let nn = at(0.1, 0.45, 18.0);
    for (dz, r) in [(-0.35, 1.72), (0.3, 1.66), (0.9, 1.6)] {
        f.add(Ring(nn + v(0.0, -0.12 * dz, dz), v(0.0, -0.15, 1.0).unit(), r, cfg.pick(0.42, 0.6)), cfg.pick(0.12, 0.3));
    }
    for (z0, ln, w) in [(15.75, 1.7, 1.25), (17.0, 1.6, 1.0)] {
        let (q, _n) = on_coat(f, 0.0, z0, 6.5)?;
        let n = v(0.0, -1.0, 0.35).unit();
        let u = v(1.0, 0.0, 0.0);
        for i in 0..5 {
            // pleats fanning out
            let s = (i as f64 - 2.0) / 2.0;
            f.add(
                Cone(
                    q + UP * 0.6 + n * 0.1 + u * s * w * 0.35,
                    q - UP * (ln - 0.6 - 0.25 * s.abs()) + n * 0.3 + u * s * w,
                    cfg.pick(0.34, 0.5),
                    cfg.pick(0.42, 0.62),
                ),
                cfg.pick(0.05, 0.2),
            );
        }
    }
    // turned-down collar
    let l = Local { c: at(0.0, 0.8, 17.2), r: place::frame(v(0.0, -0.12, 1.0).unit(), v(0.0, 1.0, 0.0)), s: 1.0 };
    let collar = {
        let cfg = *cfg;
        move |pt: V3| {
            let (x, y, z) = (pt[0] - l.c[0], pt[1] - l.c[1], pt[2] - l.c[2]);
            let (th, r) = (x.atan2(-y), (x / 1.12).hypot(y));
            let gap = (0.52 - th.abs()) * r; // open at the throat
            smax(((r - 2.3 + 0.34 * z).abs() - cfg.pick(0.42, 0.72)) * 0.85, (z - 1.0).max(-0.9 - z).max(gap), 0.25)
        }
    };
    f.add(Func(collar, l.c - V3::splat(3.6), l.c + V3::splat(3.6)), 0.1);
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, s, hand, axis, l1, l2, pole) in [
        (-1.0, at(-3.0, 0.7, 15.9), BELL_HAND, BELL_D, 4.4, 4.7, v(-1.0, 0.5, -0.3)),
        (1.0, at(3.0, 0.7, 15.9), SCROLL_HAND, SHEET.r.0[0], 4.3, 4.4, v(1.0, 0.1, -0.75)),
    ] {
        let (e0, _) = place::two_bone(s, hand, l1, l2, pole);
        let fo = (hand - e0).unit();
        let out = (-fo + (if sx > 0.0 { UP * 0.9 } else { v(-0.2, 0.5, 0.0) })).unit(); // back of the hand continues the forearm
        let out = (out - axis * out.dot(axis)).unit();
        let wrist = hand + out * 0.95 - fo * 0.55;
        let (ee, w) = place::two_bone(s, wrist, l1, l2 - 0.8, pole);
        let (d, e) = ((w - ee).unit(), (ee - s).unit());
        f.add(
            Union(
                vec![Box::new(Sphere(s, 1.75)), Box::new(Cone(s, ee, 1.7, 1.35)), Box::new(Cone(ee, w - d * 1.6, 1.35, 1.2))],
                0.35,
            ),
            0.4,
        );
        let u = e.cross(d).unit();
        for (t, r) in [(0.6, 0.2), (1.2, 0.18), (1.8, 0.15)] {
            // creases in the crook of the elbow
            f.sub(Ring(s + (ee - s) * (1.0 - 0.2 * t), (e + u * 0.25 + d * 0.3).unit(), 1.52, r), 0.22);
        }
        // deep turned-back cuff with braid and buttons
        let (a, b) = (w - d * 2.5, w - d * 0.75);
        f.add(sculpt::disc(a, b, 1.75, 1.6, 0.25), 0.06);
        f.add(Ring(a + d * 0.3, d.unit(), 1.7, cfg.pick(0.22, 0.3)), 0.05);
        if !cfg.fdm {
            for g in [-0.55_f64, 0.0, 0.55] {
                let m = (d.cross(u) * (g * 1.4).cos() + u * (g * 1.4).sin()).unit();
                for sg in [1.0, -1.0] {
                    f.add(Sphere(a + d * 1.05 + m * sg * 1.66, 0.3), 0.03);
                }
            }
        }
        // lace at the wrist
        for i in 0..cfg.choose(11, 7) {
            let m = 2.0 * PI * i as f64 / cfg.choose(11, 7) as f64;
            let (p1, p2, _) = frame(d, UP);
            let r = p1 * m.cos() + p2 * m.sin();
            f.add(
                Cone(w - d * 1.0 + r * 0.7, w - d * 0.1 + r * 1.05, cfg.pick(0.36, 0.55), cfg.pick(0.3, 0.55)),
                cfg.pick(0.05, 0.3),
            );
        }
        f.add(Cone(w - d * 1.0, w + d * 0.35, 0.85, 0.75), 0.15);
        f.apply_ops(&human::grip_ops(cfg, hand, axis, out, 0.6, 1.2, 1.0, 245.0, false));
    }
}

fn bell(cfg: &Cfg, f: &mut Field) {
    let d = BELL_D;
    f.add(Cone(BELL_HAND - d * 1.3, BELL_HAND + d * 1.5, cfg.r_haft(0.55), 0.6), 0.05);
    f.add(Sphere(BELL_HAND - d * 1.75, 0.82), 0.06);
    let c = BELL_HAND + d * 1.6;
    let l = Local { c, r: place::frame(d, UP), s: 1.0 };
    let ln: f64 = 4.3;
    let prof = Pchip::new(vec![0.0, 0.35, 0.8, 1.8, 3.0, 3.8, ln], vec![0.7, 1.15, 1.42, 1.62, 1.88, 2.2, 2.45]);
    let t = cfg.pick(0.72, 0.95);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = l.r.inv(p - l.c);
            let r = (x * x + y * y).sqrt();
            let zz = z.clamp(0.0, ln);
            let mut rr = prof.at(zz);
            for z0 in [1.05, 3.45] {
                rr = rr + 0.13 * (1.4 - (zz - z0).abs() / 0.16).clamp(0.0, 1.0);
            }
            let out = smax((r - rr) * 0.9, (-z).max(z - ln), 0.15);
            let inn = ((r - (rr - t)) * 0.9).max(cfg.pick(1.3, 2.0) - z);
            smax(out, -inn, 0.3)
        }
    };
    f.add(Func(fnfn, c - V3::splat(5.2), c + V3::splat(5.2)), 0.04);
    f.add(Ring(c + d * (ln - 0.12), d.unit(), 2.42, cfg.pick(0.4, 0.58)), 0.1); // rolled lip
    let s = l.r * v(0.0, 1.0, 0.0);
    let s = if s[2] < 0.0 { s } else { -s }; // the clapper falls to the low side of the lip
    let q = c + d * (ln + 0.1) + s * 1.25;
    f.add(Cone(c + d * 0.9, q, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.05);
    f.add(Sphere(q, 0.85), 0.05);
}

/// Side view of the scroll in its frame: (y, z) from the top roller to the roll lying in the street.
fn sheet_curve() -> Vec<[f64; 2]> {
    let g = FLOOR + 0.35;
    let p = vec![
        (0.0, ROLL_Z - 0.2),
        (-0.5, 13.0),
        (-0.75, 10.6),
        (-0.35, 8.0),
        (-0.2, 5.4),
        (-0.65, 3.0),
        (-1.1, 1.5),
        (-1.75, g + 0.15),
        (-2.7, g + 0.05),
        (-3.6, g + 0.35),
    ];
    undead::spline(&p.iter().copied().map(|(a, b)| v(a, b, 0.0)).collect::<Vec<_>>(), 5)
        .into_iter()
        .map(|q| [q[0], q[1]])
        .collect::<Vec<_>>()
}

fn scroll(cfg: &Cfg, f: &mut Field) {
    let cc = sheet_curve();
    let seg = cc.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).collect::<Vec<_>>();
    let mut acc = vec![0.0];
    for s in &seg {
        acc.push(acc[acc.len() - 1] + s);
    }
    let half = cfg.pick(0.47, 0.7);
    let mut rng = Rng::new(1720);
    let pitch = cfg.pick(0.95, 1.5);
    let nl = (acc[acc.len() - 1] / pitch) as usize;
    let ragged = rng.uniforms(0.55, 1.0, nl + 2);
    let gaps = (0..nl + 2).map(|_| -> [f64; 2] { std::array::from_fn(|_| rng.uniform(-1.3, 1.3)) }).collect::<Vec<_>>();
    let fnfn = {
        let cfg = *cfg;
        let cc = cc.clone();
        let acc = acc.clone();
        let seg = seg.clone();
        move |p: V3| {
            let V3([x, y, z]) = SHEET.r.inv(p - SHEET.c);
            let mut best: f64 = 99.0;
            let mut s: f64 = 0.0;
            for i in 0..seg.len() {
                let ([ay, az], [by, bz]) = (cc[i as usize], cc[i + 1]);
                let t = (((y - ay) * (by - ay) + (z - az) * (bz - az)) / seg[i as usize].powi(2)).clamp(0.0, 1.0);
                let d = (y - ay - t * (by - ay)).hypot(z - az - t * (bz - az));
                let m = d < best;
                best = if m { d } else { best };
                s = if m { acc[i as usize] + t * seg[i as usize] } else { s };
            }
            // lines of writing: grooves with word gaps and ragged ends; the first is a headline
            let i = (s / pitch).floor().clamp(0.0, nl as f64);
            let vv = s - (i + 0.5) * pitch;
            let end = -1.55 + 3.1 * ragged[i as usize];
            let mut ink = (1.5 - vv.abs() / cfg.pick(0.17, 0.26)).clamp(0.0, 1.0)
                * ((end - x) / 0.12).clamp(0.0, 1.0)
                * ((x + 1.55) / 0.12).clamp(0.0, 1.0);
            for j in 0..2 {
                ink = ink * (((x - gaps[i as usize][j]).abs() - 0.14) / 0.1).clamp(0.0, 1.0);
            }
            let ink = ink * f64::from(s > 1.4) * f64::from(s < acc[acc.len() - 1] - 0.8);
            let edge = SHEET_W + 0.05 * (3.1 * s).sin() + 0.04 * (7.3 * s + 1.0).sin();
            smax(best - half + 0.13 * ink, x.abs() - edge, 0.12)
        }
    };
    f.add(Func(fnfn, at(3.0, -9.8, -0.3), at(9.4, -3.2, 16.4)), 0.05);
    // top roller with turned knobs; the loose end rolled up in the street
    let zr = ROLL_Z;
    f.add(sculpt::disc(SHEET.p(v(-SHEET_W, 0.0, zr)), SHEET.p(v(SHEET_W, 0.0, zr)), 0.85, 0.85, 0.1), 0.05);
    f.add(Cone(SHEET.p(v(-SHEET_W - 2.0, 0.0, zr)), SHEET.p(v(SHEET_W + 0.5, 0.0, zr)), 0.55, 0.55), 0.05);
    f.add(Sphere(SHEET.p(v(SHEET_W + 0.75, 0.0, zr)), 0.75), 0.05);
    f.add(Sphere(SHEET.p(v(-SHEET_W - 2.4, 0.0, zr)), 0.75), 0.05);
    let c = vec![-3.65, FLOOR + 1.1];
    f.add(sculpt::disc(SHEET.p(v(-SHEET_W, c[0], c[1])), SHEET.p(v(SHEET_W, c[0], c[1])), 1.05, 1.05, 0.1), 0.06);
    f.add(Cone(SHEET.p(v(-SHEET_W - 0.4, c[0], c[1])), SHEET.p(v(SHEET_W + 0.4, c[0], c[1])), 0.55, 0.55), 0.05);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // the turns of the paper seen from the end
            f.sub(Ring(SHEET.p(v(sx * SHEET_W, c[0], c[1])), SHEET.r.0[0].unit(), 0.78, 0.1), 0.03);
        }
    }
    // wax seal on its ribbon, on the outer face near the top
    let q = SHEET.p(v(0.9, -0.95, 12.2));
    let n = -SHEET.r.0[1];
    for sx in [-0.35, 0.4] {
        f.add(Cone(q + n * -0.1, q + SHEET.r * v(sx, 0.02, -1.5), 0.36, cfg.pick(0.3, 0.42)), 0.04);
    }
    f.add(Ellipsoid(q, v(0.82, 0.82, 0.5), place::frame(n, UP)), 0.04);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.05, 0.6, 17.6), l.p(v(0.0, 0.3, -1.2)), 1.45, 1.35), 0.3);
    let (body, _det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.1, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // full cheeks
        f.add(l.ball(v(sx * 1.08, -1.5, -0.75), v(0.68, 0.62, 0.6)), 0.25);
    }
    f.add(l.ball(v(0.0, -1.05, -2.35), v(1.35, 1.1, 0.62)), 0.3); // double chin
    // open mouth: jaw dropped, lips as a rim, tongue and upper teeth inside
    f.add(l.ball(v(0.0, -1.7, -1.75), v(0.95, 0.75, 0.95)), 0.25);
    f.sub(l.ball(v(0.0, -2.4, -1.72), v(0.68, cfg.pick(1.0, 0.62), cfg.pick(0.72, 0.62))), cfg.pick(0.1, 0.2));
    let lip = linspace(0.0, 2.0 * PI, 25)
        .map(|a| l.p(v(0.78 * a.sin(), -2.32 + 0.12 * a.cos().powi(2) + 0.25 * a.sin().powi(2), -1.72 + 0.8 * a.cos())))
        .collect::<Vec<_>>();
    f.add(Tube::new(&lip, &vec![cfg.pick(0.2, 0.5); 25], false), 0.08);
    if !cfg.fdm {
        f.add(l.ball(v(0.0, -1.75, -2.12), v(0.42, 0.5, 0.24)), 0.06);
        f.add(l.cuboid(v(0.0, -1.98, -1.17), v(0.45, 0.2, 0.17), 0.08, M3::ID), 0.03);
    }
    // eyes screwed half shut under raised brows
    for sx in [-1.0, 1.0] {
        f.sub(l.ball(v(sx * 0.68, -2.12, 0.05), v(0.48, 0.32, 0.3)), 0.12);
        f.add(l.sphere(v(sx * 0.68, -1.86, 0.02), 0.36), 0.03);
        if !cfg.fdm {
            f.add(l.ell(v(sx * 0.68, -2.02, 0.26), v(0.47, 0.22, 0.13), rot(14.0, sx * 10.0, 0.0)), 0.04);
            f.add(l.ball(v(sx * 0.68, -2.0, -0.26), v(0.42, 0.18, 0.11)), 0.05);
            f.sub(l.sphere(v(sx * 0.64, -2.2, 0.0), 0.12), 0.02);
        }
        let q = undead::spline(&[l.p(v(sx * 0.3, -2.25, 0.9)), l.p(v(sx * 0.8, -2.12, 1.0)), l.p(v(sx * 1.35, -1.68, 0.5))], 4);
        f.add(Tube::new(&q, &linspace(cfg.r_feature(0.27), cfg.r_feature(0.22), q.len()).collect::<Vec<_>>(), false), 0.06);
        f.sub(l.cone(v(sx * 0.55, -2.35, -0.75), v(sx * 1.0, -2.05, -1.5), 0.09, 0.09), 0.08);
    }
    // bulbous nose
    f.add(l.cone(v(0.0, -2.1, 0.15), v(0.0, -2.6, -0.5), 0.27, 0.42), 0.12);
    f.add(l.sphere(v(0.0, -2.68, -0.6), 0.44), 0.08);
    for sx in [-1.0, 1.0] {
        f.add(l.sphere(v(sx * 0.36, -2.42, -0.68), 0.25), 0.08);
    }
    wig(cfg, f, l);
    hat(cfg, f, l);
}

fn wig(cfg: &Cfg, f: &mut Field, l: Local) {
    f.add(l.ball(v(0.0, 0.6, 0.1), v(2.05, 2.15, 2.0)), 0.08);
    f.add(l.ball(v(0.0, 1.1, -1.0), v(1.75, 1.5, 1.3)), 0.2);
    for sx in [-1.0, 1.0] {
        // two rolls over each ear, spiral ends
        for (z, r) in [(-0.35, 0.66), (-1.5, 0.6)] {
            let (a, b) = (l.p(v(sx * 2.05, -0.75, z)), l.p(v(sx * 1.95, 1.25, z - 0.1)));
            f.add(sculpt::disc(a, b, r * HS, r * HS, 0.2), 0.05);
            if !cfg.fdm {
                let n = (b - a).unit();
                f.sub(Ring(a, n.unit(), 0.36 * HS, 0.1), 0.05);
                for t in [0.3, 0.55, 0.8] {
                    // bound hair
                    f.sub(Ring(a + (b - a) * t, n.unit(), r * HS + 0.03, 0.09), 0.05);
                }
            }
        }
    }
    if !cfg.fdm {
        // combed back
        for i in 0..9 {
            let a = (105.0 + 150.0 * i as f64 / 8.0).to_radians();
            let p = linspace(1.0, -1.7, 8)
                .map(|z| {
                    l.p(v(
                        2.1 * a.sin() * (1.0 - (z / 2.4).powi(2)).sqrt() * (1.0 - 0.15 * f64::from(z < -0.8)),
                        0.65 - 2.2 * a.cos() * (1.0 - (z / 2.4).powi(2)).sqrt(),
                        z + 0.1,
                    ))
                })
                .collect::<Vec<_>>();
            f.sub(Tube::new(&p, &vec![0.11; 8], false), 0.08);
        }
    }
    // queue in a ribbon
    let q = undead::spline(&[l.p(v(0.0, 2.3, -1.3)), l.p(v(0.1, 3.5, -2.1)), l.p(v(0.35, 4.0, -3.5)), l.p(v(0.2, 4.2, -5.2))], 6);
    f.add(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len()).map(|w| interp(w, &[0.0, 0.25, 0.8, 1.0], &[0.8, 0.62, 0.62, 0.4])).collect::<Vec<_>>(),
            false,
        ),
        0.1,
    );
    for i in [9, 12] {
        f.add(Ring(q[i], (q[i + 1] - q[i]).unit(), 0.55, 0.22), 0.05);
    }
    let k = q[4];
    let n = l.r * v(0.0, 1.0, 0.2);
    f.add(Sphere(k + n * 0.55, 0.52), 0.05);
    for sx in [-1.0, 1.0] {
        // bow
        let x = l.r.0[0] * sx;
        f.add(
            Ellipsoid(
                k + n * 0.5 + x * 1.0 + UP * 0.2,
                v(0.85, cfg.pick(0.4, 0.6), cfg.pick(0.55, 0.65)),
                l.r * rot(0.0, -sx * 20.0, 0.0),
            ),
            0.05,
        );
        f.add(
            Cone(k + n * 0.5, k + n * 0.75 + x * 0.75 - UP * 1.5, cfg.pick(0.36, 0.55), cfg.pick(0.34, 0.6)),
            cfg.pick(0.05, 0.2),
        );
    }
}

/// Tricorn: a low crown and a brim turned up on three sides, a corner over the nose.
fn hat(cfg: &Cfg, f: &mut Field, l0: Local) {
    let l = Local { c: l0.p(v(0.0, 0.15, 1.15)), r: l0.r * rot(-3.0, 0.0, 0.0), s: HS };
    f.add(l.ball(v(0.0, 0.2, 0.2), v(2.05, 2.3, 1.85)), 0.05);
    f.add(l.cone(v(0.0, 0.2, 0.1), v(0.0, 0.2, 0.3), 2.0, 2.0), 0.1);
    let t = cfg.pick(0.33, 0.5);
    let brim = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = l.r.inv(p - l.c);
            let (x, y, z) = (x / HS, (y / HS - 0.15) / 1.08, z / HS);
            let (r, th) = ((x * x + y * y).sqrt(), x.atan2(-y));
            let c = ((1.0 + (3.0 * th).cos()) / 2.0).powf(1.6); // 1 at the corners, 0 midway between them
            let (r0, z0) = (1.8, -0.15);
            let (r1, z1) = (2.75 + 1.75 * c, 1.95 - 1.05 * c);
            // the brim runs out, then up: two segments in the (r, z) half-plane
            let (rm, zm) = (2.45 + 0.9 * c, 0.0 + 0.1 * c);
            let (mut best, tip) = (f64::INFINITY, (r - r1).hypot(z - z1));
            for ((ar, az), (br, bz)) in [((r0, z0), (rm, zm)), ((rm, zm), (r1, z1))] {
                let (dr, dz) = (br - ar, bz - az);
                let u = (((r - ar) * dr + (z - az) * dz) / (dr * dr + dz * dz)).clamp(0.0, 1.0);
                let d = (r - ar - u * dr).hypot(z - az - u * dz);
                best = best.min(d);
            }
            (best - t).min(tip - t - cfg.pick(0.12, 0.1)) * HS * 0.8 // braid along the edge
        }
    };
    f.add(Func(brim, l.c - V3::splat(5.8), l.c + V3::splat(5.8)), 0.06);
    // cockade on the left turn-up, with a feather swept back along the brim
    let a = 60.0_f64.to_radians();
    let d = l.r * v(a.sin(), -a.cos(), 0.05);
    let c = l.p(v(2.95 * a.sin(), 0.15 - 2.95 * a.cos(), 1.15));
    let p = undead::spline(
        &[c, c + l.r * v(0.45, 0.9, 1.2), c + l.r * v(0.7, 2.4, 2.2), c + l.r * v(0.5, 4.0, 2.4), c + l.r * v(0.3, 5.2, 1.7)],
        7,
    );
    let w = linspace(0.0, 1.0, p.len())
        .map(|w| interp(w, &[0.0, 0.35, 0.8, 1.0], &cfg.choose(vec![0.4, 0.62, 0.7, 0.45], vec![0.6, 0.85, 0.95, 0.6])))
        .collect::<Vec<_>>();
    f.add(Tube::new(&p, &w, false), 0.06);
    for i in 3..cfg.choose(p.len() - 1, 0) {
        // barbs
        let tn = (p[i + 1] - p[i as usize]).unit();
        for s in [-1.0, 1.0] {
            let b = (tn * 0.9 + UP * s).unit();
            f.add(Cone(p[i as usize], p[i as usize] + b * w[i as usize] * 1.75, 0.34, cfg.pick(0.3, 0.42)), cfg.pick(0.05, 0.2));
        }
    }
    f.add(Ellipsoid(c + d * 0.1, v(1.0, 1.0, 0.5), place::frame(d, UP)), 0.05);
    if !cfg.fdm {
        for i in 0..10 {
            let (p1, p2, _) = frame(d, UP);
            let m = p1 * (i as f64 * PI / 5.0).cos() + p2 * (i as f64 * PI / 5.0).sin();
            f.sub(Cone(c + d * 0.62 + m * 0.4, c + d * 0.4 + m * 1.1, 0.1, 0.1), 0.05);
        }
    }
    f.add(Sphere(c + d * 0.5, 0.42), 0.04);
}

fn staff(cfg: &Cfg, f: &mut Field) {
    let (a, b) = (at(-5.3, 5.55, 4.6), at(6.3, 2.95, 21.6));
    let d = (b - a).unit();
    f.add(Cone(a, b, cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.05);
    f.add(Cone(a - d * 0.1, a + d * 1.2, 0.68, 0.68), 0.05); // ferrule
    let l = Local { c: b, r: place::frame(d, UP), s: 1.0 };
    for (z, r) in [(-2.4, 0.78), (-0.4, 0.85), (0.4, 1.0)] {
        f.add(sculpt::disc(l.p(v(0.0, 0.0, z - 0.25)), l.p(v(0.0, 0.0, z + 0.25)), r, r, 0.1), 0.04);
    }
    f.add(l.cone(v(0.0, 0.0, -2.0), v(0.0, 0.0, -0.6), 0.62, 0.72), 0.05);
    // crown: a band with points round an orb
    f.add(l.sphere(v(0.0, 0.0, 1.55), 1.05), 0.05);
    let n = cfg.choose(6, 5);
    for i in 0..n {
        let m = 2.0 * PI * i as f64 / n as f64;
        let o = v(m.cos(), m.sin(), 0.0);
        f.add(
            l.cone(o * 0.95 + v(0.0, 0.0, 0.6), o * 1.3 + v(0.0, 0.0, 1.9), cfg.pick(0.38, 0.58), cfg.pick(0.32, 0.56)),
            cfg.pick(0.05, 0.2),
        );
    }
    f.add(l.sphere(v(0.0, 0.0, 2.75), 0.5), 0.12);
    // loop of the baldric that carries it
    for t in [0.43, 0.56] {
        f.add(Ring(a + (b - a) * t, d.unit(), 0.55, 0.32), 0.08);
        let q = a + (b - a) * t;
        f.add(Cone(q, at(CX.at(q[2] - H) + q[0] * 0.75, CY.at(q[2] - H) + 1.6, q[2] - H), 0.6, 0.6), 0.2);
    }
}

fn cobbles(r_top: f64) -> Vec<Op> {
    let (stones, n2) = (stones(2.7, 17, 1.0, 0.5), Noise2::new(0.7, 12));
    let paving = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let top = stones(p[0], p[1]) + 0.03 * n2.at(p[0], p[1]) - 0.6 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    vec![add(Func(paving, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.2)), 0.0)]
}

/// Notice post: a square oak post with a little cap, nailed papers on every side.
fn post_ops(cfg: &Cfg) -> Vec<Op> {
    let l = Local { c: at(POST[0], POST[1], 0.0), r: rot(0.0, 2.5, 24.0), s: 1.0 };
    let ww: f64 = 1.25;
    let n1 = Noise2::new(0.5, 5);
    let post = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = l.r.inv(p - l.c);
            let e = x.abs().max(y.abs());
            let g = cfg.pick(0.07, 0.04) * n1.at(x * 1.0 + y * 1.7 + 0.12 * (z * 0.8).sin(), z * 0.08);
            smax(smax(x.abs() - ww, y.abs() - ww, 0.25) + g, (z - POST_H).max(-0.6 - z), 0.1) * 0.95 + 0.0 * e
        }
    };
    let mut ops = vec![
        add(Func(post, at(POST[0] - 2.6, POST[1] - 2.6, -0.6), at(POST[0] + 2.8, POST[1] + 2.6, POST_H + 0.2)), 0.0),
        add(l.cuboid(v(0.0, 0.0, POST_H + 0.1), v(1.85, 1.85, 0.42), 0.12, M3::ID), 0.05),
        add(l.cuboid(v(0.0, 0.0, POST_H + 0.7), v(1.35, 1.35, 0.35), 0.15, M3::ID), 0.08),
    ];
    for (_i, a) in [0.5_f64, 1.7, 3.0, 4.1, 5.3].into_iter().enumerate() {
        // kerb stones packed round the foot
        let q = at(POST[0] + 2.0 * a.cos(), POST[1] + 2.0 * a.sin(), 0.55);
        ops.push(add(Ellipsoid(q, v(0.95, 0.75, 0.75), rot(0.0, 0.0, a.to_degrees() + 90.0)), 0.08));
    }
    let th = cfg.pick(0.34, 0.78);
    // face (yaw), across, height, half width, half height, tilt
    for (yaw, x, z, w, h, tilt) in [
        (0.0, -0.1, 9.6, 1.1, 1.7, 5.0),
        (0.0, 0.15, 5.2, 1.0, 1.35, -7.0),
        (90.0, 0.05, 10.4, 1.05, 1.35, -5.0),
        (90.0, 0.0, 6.6, 1.15, 1.75, 4.0),
        (180.0, 0.0, 9.4, 1.15, 1.8, -4.0),
        (180.0, 0.1, 5.0, 0.95, 1.2, 8.0),
        (270.0, 0.0, 8.4, 1.1, 1.7, 5.0),
    ] {
        let ff = Local { c: l.p(v(0.0, 0.0, 0.0)), r: l.r * rot(0.0, 0.0, yaw), s: 1.0 };
        let c = ff.p(v(x, -ww - th * 0.45, z));
        let m = Local { c, r: ff.r * rot(0.0, tilt, 0.0), s: 1.0 };
        // the lower corner curls off the post; lines of ink
        let (curl, line, stroke) = (cfg.pick(0.55, 0.15), cfg.pick(0.62, 1.2), cfg.pick(0.12, 0.18));
        let paper = move |p: V3| {
            let V3([u, t, s]) = m.r.inv(p - m.c);
            let t = t + curl * ((-s - h + 1.0 + 0.5 * u) / 1.3).clamp(0.0, 1.0).powi(2);
            let ln = (modulo(s / line, 1.0) - 0.5).abs() * line;
            let on = (u + 0.12 * (5.0 * s).sin()).abs() < w - 0.32 && (s + 0.25).abs() < h - 0.5 && t < 0.0;
            let ink = if on { (1.4 - ln / stroke).clamp(0.0, 1.0) } else { 0.0 };
            smax(t.abs() - th + 0.12 * ink, (u.abs() - w).max(s.abs() - h), 0.08) * 0.9
        };
        ops.push(add(Func(paper, c - V3::splat(2.4), c + V3::splat(2.4)), 0.03));
        ops.push(add(m.sphere(v(0.0, -th * 0.9, h - 0.38), cfg.pick(0.3, 0.48)), 0.03)); // nail
    }
    ops.extend(pigeon_ops(cfg, Local { c: l.p(v(0.0, 0.0, POST_H + 1.0)), r: rot(0.0, 0.0, 38.0), s: 1.0 }));
    ops
}

/// Pigeon crouched to take off, wings up; it faces -y of its frame.
fn pigeon_ops(cfg: &Cfg, l: Local) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(l.cone(v(sx * 0.5, 0.1, -0.1), v(sx * 0.5, 0.3, 1.1), cfg.pick(0.42, 0.68), cfg.pick(0.42, 0.68)), 0.1));
        ops.push(add(l.cone(v(sx * 0.55, -0.7, 0.05), v(sx * 0.5, 0.2, 0.05), cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.08));
    }
    ops.push(add(l.ell(v(0.0, 0.2, 1.75), v(1.0, 1.65, 1.0), rot(-22.0, 0.0, 0.0)), 0.15));
    ops.push(add(l.ball(v(0.0, -0.75, 2.05), v(0.88, 0.85, 0.95)), 0.25));
    ops.push(add(l.cone(v(0.0, -0.95, 2.6), v(0.0, -1.15, 3.45), 0.6, 0.52), 0.25));
    ops.push(add(l.sphere(v(0.0, -1.3, 3.7), 0.66), 0.12));
    ops.push(add(l.cone(v(0.0, -1.75, 3.65), v(0.0, -2.4, 3.45), 0.36, cfg.pick(0.3, 0.54)), 0.08));
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            ops.push(add(l.sphere(v(sx * 0.55, -1.5, 3.85), 0.17), 0.03));
            ops.push(sub(l.cone(v(sx * 0.7, -1.7, 2.75), v(sx * 0.2, -1.95, 2.7), 0.08, 0.08), 0.05));
        }
    }
    for i in 0..5 {
        // tail fan
        let a = (i as f64 - 2.0) * 0.24;
        ops.push(add(
            l.cone(
                v(0.0, 1.2, 1.35),
                v(a.sin() * 2.1, 1.2 + a.cos() * 1.95, 0.95 + 0.05 * (i as f64 - 2.0).abs()),
                cfg.pick(0.45, 0.6),
                cfg.pick(0.34, 0.68),
            ),
            cfg.pick(0.08, 0.3),
        ));
    }
    let n = cfg.choose(7, 4);
    for sx in [-1.0, 1.0] {
        // raised wing: an arm and a fan of flight feathers
        let (s, w) = (v(sx * 0.75, -0.35, 2.3), v(sx * 1.75, -0.75, 3.9));
        ops.push(add(l.cone(s, w, cfg.pick(0.55, 0.7), cfg.pick(0.45, 0.65)), 0.12));
        for i in 0..n {
            let t = i as f64 / (n as f64 - 1.0);
            let o = s + (w - s) * 1.0_f64.min(0.25 + 1.0 * t);
            let e = v(sx * (0.15 + 0.4 * t), 1.0 - 0.75 * t, 0.3 + 1.0 * t).unit();
            ops.push(add(l.cone(o, o + e * (1.9 + 1.0 * t), cfg.pick(0.42, 0.65), cfg.pick(0.32, 0.7)), cfg.pick(0.06, 0.35)));
        }
    }
    ops
}

/// A terrier sitting back to howl with the bell.
fn dog_ops(cfg: &Cfg) -> Vec<Op> {
    let l = Local { c: at(-6.7, -5.2, FLOOR - 0.05), r: rot(0.0, 0.0, 22.0), s: 0.95 };
    let mut ops = vec![
        add(l.ball(v(0.0, 1.1, 1.5), v(1.45, 1.6, 1.5)), 0.0),
        add(l.cone(v(0.0, 0.9, 2.0), v(0.0, -0.55, 4.0), 1.3, 1.15), 0.3),
        add(l.cone(v(0.0, -0.55, 4.0), v(0.0, -0.7, 5.7), 1.05, 0.85), 0.3),
    ]; // haunches
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell(v(sx * 1.15, 0.75, 1.15), v(0.7, 1.25, 1.15), rot(20.0, 0.0, 0.0)), 0.15));
        ops.push(add(l.cone(v(sx * 1.3, -0.55, 0.4), v(sx * 1.25, 0.8, 0.45), cfg.pick(0.45, 0.58), cfg.pick(0.5, 0.62)), 0.12));
        ops.push(add(l.cone(v(sx * 0.65, -0.9, 3.4), v(sx * 0.7, -1.15, 0.5), cfg.pick(0.6, 0.68), cfg.pick(0.46, 0.62)), 0.15));
        ops.push(add(l.ball(v(sx * 0.72, -1.45, 0.36), v(cfg.pick(0.52, 0.65), 0.68, cfg.pick(0.38, 0.6))), 0.1));
    }
    // head thrown back, jaws open to the sky
    ops.push(add(l.sphere(v(0.0, -0.75, 6.15), 1.12), 0.2));
    ops.push(add(l.cone(v(0.0, -1.2, 6.65), v(0.0, -1.75, 8.55), cfg.pick(0.66, 0.72), cfg.pick(0.48, 0.62)), 0.2));
    ops.push(add(l.sphere(v(0.0, -1.72, 8.75), cfg.pick(0.42, 0.55)), 0.05));
    ops.push(add(l.cone(v(0.0, -1.55, 6.2), v(0.0, -2.75, 7.45), cfg.pick(0.48, 0.65), cfg.pick(0.38, 0.6)), 0.12));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            l.cone(v(sx * 0.75, -0.15, 6.3), v(sx * 1.25, 0.95, 5.0), cfg.pick(0.5, 0.62), cfg.pick(0.38, 0.6)),
            cfg.pick(0.08, 0.2),
        )); // ears laid back
        if !cfg.fdm {
            ops.push(sub(l.sphere(v(sx * 0.62, -1.45, 7.0), 0.17), 0.05));
        }
    }
    // collar and tag
    ops.push(add(Ring(l.p(v(0.0, -0.62, 5.0)), (l.r * v(0.0, -0.1, 1.0).unit()).unit(), 1.0, cfg.pick(0.26, 0.34)), 0.04));
    ops.push(add(l.sphere(v(0.0, -1.75, 4.75), cfg.pick(0.36, 0.48)), 0.05));
    // upturned stump of a tail, wiry coat
    ops.push(add(
        Tube::new(
            &[(0.0, 2.4, 1.0), (0.1, 3.2, 1.6), (0.15, 3.35, 2.6)].into_iter().map(|p| l.p(v(p.0, p.1, p.2))).collect::<Vec<_>>(),
            &[cfg.pick(0.5, 0.62), cfg.pick(0.46, 0.6), cfg.pick(0.36, 0.58)],
            false,
        ),
        0.12,
    ));
    if !cfg.fdm {
        let mut rng = Rng::new(6);
        for _i in 0..46 {
            let z = rng.uniform(1.6, 5.4);
            let a = rng.uniform(0.0, 2.0 * PI);
            let cy = interp(z, &[1.5, 2.0, 4.0, 5.7], &[1.1, 0.9, -0.55, -0.7]);
            let r = interp(z, &[1.5, 2.6, 4.0, 5.4], &[1.5, 1.3, 1.12, 0.9]);
            let p = v(r * a.sin(), cy + r * a.cos(), z);
            if (z - 5.0).abs() < 0.55 {
                continue;
            }
            ops.push(add(
                l.cone(p.zip(v(0.97, 1.0, 1.0), |a, b| a * b), p + v(0.12 * a.sin(), 0.12 * a.cos() + 0.1, -0.75), 0.26, 0.17),
                0.05,
            ));
        }
    }
    ops
}

fn finish(f: &mut Field, extra: Option<bool>) -> Result<Manifold> {
    let (r, _, r_top) = base_dims(DIAM);
    f.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt()
            - match extra {
                Some(_extra) => {
                    if p[2] < H + 1.0 {
                        r_top - 0.1
                    } else {
                        r - 0.1
                    }
                }
                None => r - 0.1,
            };
        d.max(H - 0.6 - p[2]).max(rim)
    });
    f.fill_voids();
    Ok(f.to_solid()?)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1720;
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 30.5), cfg.vox(0.12));
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut f);
    staff(cfg, &mut f);
    bell(cfg, &mut f);
    scroll(cfg, &mut f);
    let m = finish(&mut f, None)?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = cobbles(r_top);
            all.extend(post_ops(cfg));
            all.extend(dog_ops(cfg));
            all
        },
        cfg.vox(0.12),
        0.6,
    );
    let out = bevel_base(DIAM, cfg).union(&finish(&mut g, Some(true))?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", HEAD_C[2] - H + 3.2 * HS)])
}
