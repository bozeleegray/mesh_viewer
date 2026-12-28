//! Alchemist (#1727), Small NPC, 25 mm base: a gnome holding a flask at the end of her tongs as it boils over.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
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
use crate::kits::figure;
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
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
/// tile tops above the base top
const FLOOR: f64 = 0.35;
const HEAD_C: V3 = v(2.45, 0.2, 19.3);
const HS: f64 = 1.1;
const HEAD_R: M3 = M3([
    v(0.9022981971172461, 0.40172904005877397, -0.15643446504023087),
    v(-0.3957769557448408, 0.9157585458661428, 0.06889765579810342),
    v(0.17093438735466165, -0.00025307426503799014, 0.9852823814384903),
]);
const FLASK: V3 = v(-7.1, -5.9, 14.899999999999999);
const FLASK_R: f64 = 1.8;
/// where the tongs hold it
const NECK: V3 = v(-7.1, -5.9, 17.5);
const TONG_HAND: V3 = v(-4.55, -3.1, 14.7);
const TD: V3 = v(-0.5414207988806957, -0.5945012693591955, 0.5945012693591955);
const FREE_HAND: V3 = v(8.2, -1.2, 18.6);
const STAND: V3 = v(-7.1, -5.9, 3.2);
const COAT: [[f64; 5]; 8] = [
    [3.0, 3.9, 3.5, 0.7, 0.8],
    [5.0, 3.35, 3.0, 0.75, 0.7],
    [7.2, 2.6, 2.3, 0.95, 0.6],
    [8.2, 2.35, 2.05, 1.1, 0.6],
    [10.2, 2.6, 2.2, 1.5, 0.65],
    [12.0, 2.5, 1.85, 1.85, 0.65],
    [13.1, 1.7, 1.4, 2.05, 0.6],
    [14.0, 1.0, 1.0, 2.15, 0.5],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[4]).collect::<Vec<_>>()));
const SPILL: [((f64, f64), f64); 5] =
    [((-6.6, -6.4), 3.1), ((-3.6, -6.9), 2.1), ((-1.2, -8.2), 1.5), ((-8.4, -2.6), 1.8), ((-1.0, -5.4), 0.9)];
const CRACKS: [&[(f64, f64)]; 4] = [
    &[(-4.2, -5.0), (-1.6, -3.3), (0.6, -3.6), (3.0, -2.6), (5.6, -3.4)],
    &[(-1.6, -3.3), (-0.8, 0.0), (-1.9, 3.0), (-1.0, 6.0)],
    &[(-8.0, -1.0), (-6.4, 1.6), (-7.2, 4.4)],
    &[(-1.9, 3.0), (-4.8, 4.0)],
];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn legs(f: &mut Field) {
    for (_sx, hip, knee, ankle, fwd) in [
        (-1.0, at(-0.4, 0.4, 6.4), at(-1.75, -0.5, 4.1), at(-2.9, -1.0, FLOOR + 1.3), (-0.5, -1.0)),
        (1.0, at(2.1, 0.6, 6.4), at(3.2, -0.25, 4.2), at(3.0, 1.2, FLOOR + 1.3), (0.45, -1.0)),
    ] {
        f.add(Union(vec![Box::new(Cone(hip, knee, 1.45, 1.0)), Box::new(Cone(knee, ankle, 1.0, 0.8))], 0.35), 0.3);
        let (body, det) = figure::boot_ops(ankle, [fwd.0, fwd.1], 0.85, H + FLOOR - 0.1);
        f.apply_ops(&body);
        f.apply_ops(&det);
    }
}


/// Hem height round the coat: open in front, burnt away in bites on the side of the flask.
fn hem_z(cfg: &Cfg, th: f64) -> f64 {
    let mut z = 3.45 + 0.18 * (5.0 * th + 1.0).sin() + 2.4 * (-(th.abs() / 0.33).powi(3)).exp();
    for (a, w, h) in
        [(-1.15, 0.17, 1.3), (-1.75, 0.13, 0.75), (-0.72, 0.1, 0.6), (1.1, 0.13, 0.7), (2.5, 0.15, 1.0), (-2.6, 0.12, 0.6)]
            .into_iter()
            .take(cfg.choose(6, 1))
    {
        z = z + h * (1.25 - (modulo(th - a + PI, 2.0 * PI) - PI).abs() / w * 0.6).clamp(0.0, 1.0);
    }
    z
}

struct Coat {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Coat {
    fn new(cfg: &Cfg) -> Coat {
        Coat { lo: at(-4.8, -4.2, 2.6), hi: at(6.0, 6.0, 14.6), cfg: *cfg }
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
        let low = ((7.8 - z) / 3.4).clamp(0.0, 1.0);
        let blow = (th - 2.3).cos().clamp(0.0, 1.0).powi(2); // tails blown back, away from the flask
        let rc = rc
            + near * low * (0.26 * (9.0 * th + 0.8 * (2.0 * th).sin()).cos() + 0.1 * (4.0 * th + 1.0).cos() + 0.8 * low * blow);
        // overlapping front edge above the belt
        let rc = rc
            + near
                * 0.16
                * ((th + 0.12 - 0.05 * (z - 8.0)) / 0.06).clamp(0.0, 1.0)
                * ((0.95 - th) / 0.5).clamp(0.0, 1.0)
                * ((z - 6.2) / 0.5).clamp(0.0, 1.0);
        let hem = hem_z(&self.cfg, th);
        let hem = hem + (6.0 - hem) * ((rc - self.cfg.pick(1.0, 2.1) - r) / 0.8).clamp(0.0, 1.0); // hollow under the skirt
        let rc = rc + 0.12 * (1.0 - (z - hem - 0.3).abs() / 0.35).clamp(0.0, 1.0) * near; // curled, charred edge
        smax(0.82 * (r - rc), (0.6 * (hem + H - p[2])).max(p[2] - H - COAT[COAT.len() - 1][0]), 0.22)
    }
}

fn on_coat(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), v(a.sin(), -a.cos(), 0.0), 5.0).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Coat::new(cfg), 0.1);
    let fat = cfg.pick(0.0, 0.1);
    // belt and buckle
    let ring = {
        let mut list = Vec::new();
        for a in linspace(0.0, 360.0, 49) {
            list.push(on_coat(f, a, 8.0)?);
        }
        list
    };
    for dz in [-0.25, 0.0, 0.25] {
        f.add(
            Tube::new(&ring.iter().copied().map(|(q, _)| q + UP * dz).collect::<Vec<_>>(), &vec![0.34 + fat; ring.len()], false),
            0.05,
        );
    }
    let (mut q, mut n) = on_coat(f, 12.0, 8.0)?;
    let b = Local { c: q, r: M3([UP.cross(-n), -n, UP]), s: 1.0 };
    f.add(b.cuboid(v(0.0, 0.0, 0.0), v(0.8, 0.34, 0.7), 0.15, rot(0.0, 0.0, 0.0)), 0.04);
    if !cfg.fdm {
        f.sub(b.cuboid(v(0.0, -0.42, 0.0), v(0.48, 0.22, 0.38), 0.06, M3::ID), 0.03);
        f.add(b.cone(v(-0.5, -0.2, 0.0), v(0.45, -0.2, 0.0), 0.15, 0.15), 0.02);
    }
    // buttons on the overlap
    for z in [6.9, 9.2, 10.4] {
        (q, n) = on_coat(f, 14.0, z)?;
        f.add(Sphere(q + n * 0.02, 0.33 + fat), 0.04);
    }
    // burnt patches: a ragged dimple with a raised lip
    for (deg, z, r) in
        [(-62.0, 6.0, 0.62), (-95.0, 10.3, 0.5), (-38.0, 5.2, 0.4), (150.0, 6.2, 0.6), (-150.0, 5.6, 0.55), (172.0, 10.6, 0.5)]
    {
        (q, n) = on_coat(f, deg, z)?;
        let (u, vv, w) = frame(n, UP);
        let pp = linspace(0.0, 2.0 * PI, 15)
            .map(|a| q + (u * a.cos() + vv * a.sin()) * r * (1.0 + 0.22 * (3.0 * a + z).sin()))
            .collect::<Vec<_>>();
        if !cfg.fdm {
            f.add(Tube::new(&pp, &vec![0.2; 15], false), 0.1);
        }
        f.sub(Ellipsoid(q + n * 0.1, v(r * 0.85, r * 0.75, cfg.pick(0.4, 0.3)), M3([u, vv, w])), 0.1);
    }
    // bandolier: from the left shoulder to the right hip, and up the back
    let path = vec![
        (76.0, 12.6),
        (48.0, 12.0),
        (24.0, 11.3),
        (0.0, 10.5),
        (-26.0, 9.7),
        (-52.0, 9.0),
        (-80.0, 8.6),
        (-110.0, 8.8),
        (-140.0, 9.7),
        (-170.0, 10.8),
        (-200.0, 11.8),
        (-235.0, 12.6),
        (-284.0, 12.6),
    ];
    let pp = {
        let mut list = Vec::new();
        for (a, z) in linspace(0.0, 12.0, 49)
            .map(|t| {
                interp(
                    t,
                    &(0..13).map(|i| i as f64).collect::<Vec<_>>(),
                    &path.iter().copied().map(|p| p.0 as f64).collect::<Vec<_>>(),
                )
            })
            .zip(linspace(0.0, 12.0, 49).map(|t| {
                interp(t, &(0..13).map(|i| i as f64).collect::<Vec<_>>(), &path.iter().copied().map(|p| p.1).collect::<Vec<_>>())
            }))
        {
            list.push(on_coat(f, a, z)?);
        }
        list
    };
    for dz in [-0.28, 0.0, 0.28] {
        f.add(
            Tube::new(&pp.iter().copied().map(|(q, _)| q + UP * dz).collect::<Vec<_>>(), &vec![0.32 + fat; pp.len()], false),
            0.06,
        );
    }
    let spots = vec![(44.0_f64, 11.9), (22.0, 11.2), (0.0, 10.5), (-22.0, 9.85), (-44.0, 9.2)];
    let spots = if !cfg.fdm { spots } else { vec![(38.0_f64, 11.7), (6.0, 10.7), (-26.0, 9.7)] };
    let rv = cfg.pick(0.44, 0.6);
    for (_i, (a, z)) in spots.iter().copied().enumerate() {
        let aa = a.to_radians();
        q = f.surface_point(at(CX.at(z), CY.at(z), z), v(aa.sin(), -aa.cos(), 0.0), 5.0).ok_or("no surface here")?;
        n = v(aa.sin(), -aa.cos(), 0.1).unit();
        let t = (UP + v(0.22, 0.0, 0.0) + n * 0.1).unit();
        let c = q + n * (rv * 0.45);
        f.add(Cone(c - t * 0.75, c + t * 0.35, rv, rv), 0.04); // vial
        f.add(sculpt::disc(c + t * 0.5, c + t * 1.2, cfg.pick(0.31, 0.5), cfg.pick(0.31, 0.5), 0.1), 0.03); // cork
        f.add(Ring(c + t * 0.75, t.unit(), cfg.pick(0.3, 0.42), cfg.pick(0.15, 0.2)), 0.03);
        f.add(Ring(c - t * 0.15, t.unit(), rv - 0.02, cfg.pick(0.16, 0.18)), 0.04); // leather loop
    }
    // turned-up collar
    let nn = at(2.15, 0.5, 13.1);
    let d = v(0.1, -0.05, 1.0).unit();
    let _l = Local { c: nn, r: place::frame(d, v(0.0, 1.0, 0.0)), s: 1.0 };
    let collar = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - nn[0] - 0.1 * (p[2] - nn[2]), p[1] - nn[1], p[2] - nn[2]);
            let (th, r) = (x.atan2(-y), x.hypot(y));
            let t = cfg.pick(0.4, 0.55);
            let top = 0.35 + 1.25 * ((th.abs() - 0.35) / 1.2).clamp(0.0, 1.0);
            smax(((r - 1.75 - 0.28 * z).abs() - t) * 0.9, ((z - top) * 0.8).max(-0.6 - z), 0.2)
        }
    };
    f.add(Func(collar, nn - V3::splat(3.0), nn + V3::splat(3.0)), 0.12);
    Ok(())
}

/// Coat sleeves pushed into long rubber gloves with rolled, flared cuffs.
fn arms(cfg: &Cfg, f: &mut Field) {
    let vv = (UP - TD * UP.dot(TD)).unit();
    for (sx, s, hand, l1, l2, pole) in [
        (-1.0, at(-0.35, 0.25, 11.9), TONG_HAND + vv * 0.6 - TD * 0.5, 3.1, 3.2, v(-0.6, 0.7, -0.9)),
        (1.0, at(4.0, 0.55, 12.0), FREE_HAND, 3.3, 3.6, v(0.5, 0.7, -1.0)),
    ] {
        let (ee, w) = place::two_bone(s, hand, l1, l2, pole);
        let (d, e) = ((w - ee).unit(), (ee - s).unit());
        let w = w - d * 0.95;
        f.add(
            Union(vec![Box::new(Sphere(s, 1.4)), Box::new(Cone(s, ee, 1.35, 1.12)), Box::new(Cone(ee, w, 1.08, 0.75))], 0.35),
            0.35,
        );
        let u = e.cross(d).unit();
        for (t, r) in [(0.5, 0.18), (1.0, 0.16)] {
            // sleeve creases above the elbow
            f.sub(Ring(s + (ee - s) * (1.0 - 0.22 * t), (e + u * 0.2 + d * 0.25).unit(), 1.34, r), 0.2);
        }
        let a = ee + d * 0.55;
        let ln = (w - a).dot(d);
        let l = Local { c: a, r: place::frame(d, UP), s: 1.0 };
        let glove = {
            let cfg = *cfg;
            move |p: V3| {
                let V3([x, y, z]) = l.r.inv(p - l.c);
                let (r, th) = ((x * x + y * y).sqrt(), y.atan2(x));
                let t = (z / ln).clamp(0.0, 1.0);
                let wr = cfg.pick(0.07, 0.03) * (2.0 * PI * z / 0.75 + th.sin()).sin() * ((t - 0.25) * 4.0).clamp(0.0, 1.0); // rubber wrinkles
                smax((r - (0.82 + 0.55 * (1.0 - t).powf(1.5) + wr)) * 0.85, (-z).max(z - ln - 0.2), 0.3)
            }
        };
        f.add(Func(glove, a - V3::splat(3.6), a + V3::splat(3.6)), 0.05);
        f.add(Ring(a + d * 0.15, d.unit(), 1.22, cfg.pick(0.32, 0.42)), 0.06); // rolled edge
        f.add(Cone(w - d * 0.3, hand - d * 0.2, 0.78, 0.72), 0.15);
        if sx > 0.0 {
            f.apply_ops(&figure::open_hand_ops(
                cfg,
                hand + d * 0.35,
                (d + v(0.15, 0.0, 0.55)).unit(),
                v(-0.75, -0.75, 0.1).unit(),
                cfg.pick(1.48, 1.25),
                0.3,
                cfg.pick(0.3, 0.2),
            ));
        }
    }
    f.apply_ops(&human::grip_ops(cfg, TONG_HAND, TD, vv, 0.72, 1.1, 1.0, 245.0, false));
}

fn tongs(cfg: &Cfg, f: &mut Field) {
    let s = TD.cross(UP).unit();
    let r = cfg.r_haft(0.42);
    let ln = (NECK - TONG_HAND).dot(TD);
    for sg in [-1.0, 1.0] {
        let p = |t: f64, o: f64| TONG_HAND + TD * t + s * (o * sg);
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        p(-2.3, 0.62),
                        p(-0.8, 0.36),
                        p(0.9, 0.32),
                        p(1.7, 0.0),
                        p(2.5, -0.6),
                        p(ln - 0.5, -1.12),
                        p(ln + 0.55, -0.95),
                    ],
                    5,
                ),
                &vec![r; 31],
                false,
            ),
            0.05,
        );
        f.add(Ring(p(-3.0, 0.72), TD.cross(s).unit(), 0.68, cfg.pick(0.34, 0.5)), 0.06); // finger loops
    }
    f.add(Cone(TONG_HAND + TD * 1.7 - UP * 0.45, TONG_HAND + TD * 1.7 + UP * 0.45, 0.5, 0.5), 0.04); // rivet
}

fn flask(cfg: &Cfg, f: &mut Field) {
    f.add(Sphere(FLASK, FLASK_R), 0.05);
    f.add(
        Union(
            vec![
                Box::new(Cone(FLASK + UP * 1.2, FLASK + UP * 2.2, 0.95, 0.72)),
                Box::new(Cone(FLASK + UP * 2.2, FLASK + UP * 3.7, 0.72, 0.72)),
            ],
            0.3,
        ),
        0.4,
    );
    f.add(Ring(FLASK + UP * 3.75, UP, 0.75, cfg.pick(0.27, 0.38)), 0.05);
    // level of the liquid, bubbles behind the glass
    let zc: f64 = 0.55;
    f.sub(Ring(FLASK + UP * zc, UP, (FLASK_R.powi(2) - zc.powi(2)).sqrt() + 0.05, cfg.pick(0.13, 0.12)), 0.05);
    let mut rng = Rng::new(3);
    for _i in 0..cfg.choose(16, 7) {
        let (a, z) = (rng.uniform(0.0, 6.28), rng.uniform(-1.1, 0.25));
        let q = FLASK + v(a.cos(), a.sin(), 0.0) * (FLASK_R.powi(2) - z * z).sqrt() + UP * z;
        f.add(Sphere(q, rng.uniform(0.2, 0.34) + cfg.pick(0.0, 0.12)), 0.05);
    }
}

/// Foam bursting out of the neck, over the shoulder of the flask and down to the burner.
fn foam(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(1727);
    let top = FLASK + UP * 4.0;
    let jet = undead::spline(
        &[
            top - UP * 0.5,
            top + at(-0.1, -0.1, 1.0) - UP * H,
            top + at(-0.7, -0.4, 2.3) - UP * H,
            top + at(-0.3, -0.8, 3.5) - UP * H,
        ],
        5,
    );
    let o = v(-0.96, 0.05, 0.0).unit();
    let run = undead::spline(
        &[
            top + o * 0.3,
            top + o * 1.25 - UP * 0.5,
            FLASK + o * 1.55 + UP * 1.7,
            FLASK + o * 1.95,
            FLASK + o * 1.3 - UP * 1.55,
            FLASK + o * 0.3 - UP * 2.7,
            STAND + o * 0.2 + UP * 6.6,
            STAND + UP * 4.6,
        ],
        5,
    );
    for (p, r0, r1, amp) in [(&jet, 0.75, 1.0, 0.6), (&run, 0.66, 0.6, 0.42)] {
        let u = linspace(0.0, 1.0, p.len()).collect::<Vec<_>>();
        let rr = u.iter().copied().map(|t| r0 + (r1 - r0) * t).collect::<Vec<_>>();
        f.add(Tube::new(p, &rr.iter().copied().map(|t| t * cfg.pick(0.85, 1.0)).collect::<Vec<_>>(), false), 0.1);
        for i in 0..p.len() {
            for _j in 0..3 {
                let n = rng.normal3(0.0, 1.0).unit();
                let b = rng.uniform(0.35, 0.72) + cfg.pick(0.0, 0.08);
                f.add(Sphere(p[i] + n * rr[i] * amp * rng.uniform(0.6, 1.25), b), cfg.pick(0.04, 0.12));
            }
        }
    }
    let c = jet[jet.len() - 1];
    for i in 0..16 {
        // head of the plume
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / 16.0;
        let n = v((1.0 - z * z).sqrt() * (2.4 * i as f64).cos(), (1.0 - z * z).sqrt() * (2.4 * i as f64).sin(), z);
        f.add(Sphere(c + n * 1.05, rng.uniform(0.5, 0.85)), cfg.pick(0.05, 0.12));
    }
    for (q, r) in [(c + v(1.5, 0.5, 0.6), 0.62), (c + v(-0.2, -0.4, 1.9), 0.6)] {
        // big bubbles
        f.add(Sphere(q, r), 0.06);
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(2.1, 0.5, 13.3), l.p(v(0.0, 0.35, -1.2)), 1.1, 1.05), 0.3);
    let (body, _det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.9, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // round cheeks, pulled up by the grimace
        f.add(l.ball(v(sx * 1.05, -1.6, -0.75), v(0.62, 0.55, 0.5)), 0.25);
        // pointed ear
        f.add(l.cone(v(sx * 1.7, 0.1, -0.35), v(sx * 3.0, 0.75, 0.55), 0.62, cfg.r_feature(0.32)), 0.2);
        if !cfg.fdm {
            f.sub(l.cone(v(sx * 2.0, -0.45, -0.25), v(sx * 2.65, 0.1, 0.25), 0.26, 0.14), 0.12);
        }
    }
    // nose
    f.add(l.cone(v(0.0, -2.1, 0.0), v(0.0, -2.75, -0.62), 0.32, 0.5), 0.12);
    for sx in [-1.0, 1.0] {
        f.add(l.sphere(v(sx * 0.42, -2.45, -0.72), 0.27), 0.1);
    }
    // wide, crooked yell with the upper teeth showing
    f.add(l.ell(v(0.05, -1.75, -1.62), v(1.25, 0.62, 0.78), rot(0.0, 5.0, 0.0)), 0.2);
    f.sub(l.ell(v(0.05, -2.3, -1.6), v(1.02, 0.8, cfg.pick(0.55, 0.42)), rot(0.0, 5.0, 0.0)), cfg.pick(0.12, 0.2));
    if !cfg.fdm {
        f.add(
            Tube::new(
                &linspace(-0.72, 0.72, 11).map(|x| l.p(v(0.05 + x, -2.02 + 0.5 * x * x, -1.27 - 0.09 * x))).collect::<Vec<_>>(),
                &vec![0.26; 11],
                false,
            ),
            0.05,
        );
        for sx in [-1.0, 1.0] {
            // creases beside the mouth
            f.sub(l.cone(v(sx * 0.75, -2.3, -0.95), v(sx * 1.3, -1.85, -1.6), 0.09, 0.09), 0.08);
        }
    }
    // goggles
    for sx in [-1.0, 1.0] {
        let (c, n) = (l.p(v(sx * 0.82, -1.95, 0.2)), l.r * v(sx * 0.3, -1.0, 0.05).unit());
        f.add(sculpt::disc(c - n * 0.5, c + n * 0.42, 0.82 * HS, 0.82 * HS, 0.1), 0.08);
        f.add(Ring(c + n * 0.42, n.unit(), 0.72 * HS, cfg.pick(0.25, 0.32)), 0.04);
        f.sub(Ellipsoid(c + n * 0.62, v(0.58, 0.58, cfg.pick(0.3, 0.22)), place::frame(n, UP)), 0.03);
        f.add(Sphere(c + n * -0.15, 0.62), 0.03); // lens
        if !cfg.fdm {
            // wide pupil seen through the glass
            f.sub(Sphere(c + n * 0.5 + l.r * v(-0.1, 0.0, 0.0), 0.2), 0.04);
        }
        // raised brow
        let qq =
            undead::spline(&[l.p(v(sx * 0.35, -2.3, 1.2)), l.p(v(sx * 0.9, -2.0, 1.5)), l.p(v(sx * 1.5, -1.45, 1.15))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.32), cfg.r_feature(0.24), qq.len()).collect::<Vec<_>>(), false), 0.08);
    }
    f.add(l.cone(v(-0.2, -2.35, 0.25), v(0.2, -2.35, 0.25), cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.05); // bridge
    // hair: a cap of close stubble and tufts blown back from the flask
    f.add(l.ball(v(0.0, 0.55, 0.65), v(1.98, 2.12, 2.0)), 0.1);
    let wind = l.r.inv(v(0.7, 0.75, 0.28).unit());
    let mut rng = Rng::new(29);
    let n = cfg.choose(46, 26);
    let mut longest = (0.0, V3::default());
    for i in 0..n {
        let z = 1.0 - 1.35 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let q = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        if q[1] < -0.45 && q[2] < 0.72 || q[0].abs() > 0.75 && q[2] < 0.1 && q[1] < 0.35 {
            continue;
        }
        let p = v(0.0, 0.55, 0.65) + q.zip(v(1.9, 2.05, 1.95), |a, b| a * b);
        let lw = 1.35 + 0.75 * 0.0_f64.max(q.dot(wind)) + rng.uniform(-0.25, 0.35);
        let d1 = (q * 0.75 + wind * 0.6 + rng.normal3(0.0, 1.0) * 0.12).unit();
        let d2 = (q * 0.35 + wind + rng.normal3(0.0, 1.0) * 0.3).unit();
        let qq = undead::spline(&[l.p(p - q * 0.3), l.p(p + d1 * 0.6 * lw), l.p(p + d1 * 0.6 * lw + d2 * 0.75 * lw)], 4);
        let tip = cfg.pick(0.3, 0.5);
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.58, 0.72), tip, qq.len()).collect::<Vec<_>>(), false), cfg.pick(0.06, 0.18));
        if q[2] > 0.75 && qq[qq.len() - 1][2] > longest.0 {
            longest = (qq[qq.len() - 1][2], qq[qq.len() - 1]);
        }
    }
    st.crown = longest.0 as f64 - H;
    // braid blown out behind her, its end frayed and singed
    let b = undead::spline(
        &[
            l.p(v(0.5, 2.1, -0.4)),
            l.p(v(0.8, 3.0, -0.5)),
            l.p(v(0.8, 3.0, -0.5)) + v(1.4, 0.8, 0.5),
            l.p(v(0.8, 3.0, -0.5)) + v(2.6, 1.7, 0.2),
            l.p(v(0.8, 3.0, -0.5)) + v(3.6, 2.6, 0.9),
        ],
        8,
    );
    let w = linspace(0.95, 0.72, b.len()).collect::<Vec<_>>();
    f.add(Tube::new(&b, &w.iter().copied().map(|t| t * 0.6).collect::<Vec<_>>(), false), 0.1);
    let ph = linspace(0.0, 2.0 * PI * 2.6, b.len()).collect::<Vec<_>>();
    for j in 0..3 {
        // three plaited strands
        let mut qq: Vec<V3> = Vec::new();
        for (i, c) in b.iter().copied().enumerate() {
            let d = (b[(i + 1).min(b.len() - 1)] - b[i.saturating_sub(1)]).unit();
            let vv = (UP - d * UP.dot(d)).unit();
            let t = ph[i] + j as f64 * 2.0 * PI / 3.0;
            qq.push(c + (vv * 0.62 * t.sin() + d.cross(vv) * 0.42 * (2.0 * t).sin()) * w[i]);
        }
        f.add(
            Tube::new(&qq, &w.iter().copied().map(|h| h * cfg.pick(0.44, 0.52)).collect::<Vec<_>>(), false),
            cfg.pick(0.04, 0.15),
        );
    }
    let d = (b[b.len() - 1] - b[b.len() - 3]).unit();
    f.add(Ring(b[b.len() - 1], d.unit(), 0.55, cfg.pick(0.34, 0.42)), 0.05); // tie
    let e = undead::spline(&[b[b.len() - 1], b[b.len() - 1] + d * 0.9 + UP * 0.1, b[b.len() - 1] + d * 2.0 + UP * 0.7], 5); // singed brush
    f.add(
        Tube::new(
            &e,
            &linspace(0.0, 1.0, e.len()).map(|h| interp(h, &[0.0, 0.4, 1.0], &[0.5, 0.85, 0.4])).collect::<Vec<_>>(),
            false,
        ),
        0.1,
    );
    // smoke curling off a tuft
    let p = longest.1;
    let w = undead::spline(
        &[
            p - UP * 0.25,
            p + v(0.25, 0.1, 0.8),
            p + v(-0.35, 0.2, 1.7),
            p + v(0.3, 0.3, 2.6),
            p + v(1.0, 0.4, 2.7),
            p + v(0.95, 0.4, 1.95),
        ],
        5,
    );
    f.add(Tube::new(&w, &linspace(cfg.pick(0.36, 0.5), cfg.pick(0.44, 0.55), w.len()).collect::<Vec<_>>(), false), 0.12);
    // goggle strap over the hair
    let mut ss: Vec<V3> = Vec::new();
    for a in linspace(48.0_f64.to_radians(), 312.0_f64.to_radians(), 34) {
        let q = f.surface_point(l.p(v(0.0, 0.4, 0.25)), l.r * v(a.sin(), -a.cos(), 0.0), 2.35 * HS);
        ss.push(q.unwrap_or(l.p(v(2.02 * a.sin(), 0.45 - 2.2 * a.cos(), 0.25))));
    }
    for dz in [-0.18, 0.18] {
        f.add(
            Tube::new(
                &ss.iter().copied().map(|s| s + l.r.0[2] * dz).collect::<Vec<_>>(),
                &vec![cfg.pick(0.32, 0.42); ss.len()],
                false,
            ),
            0.06,
        );
    }
}

/// Signed distance (2D, blended circles) to the edge of the spill.
fn spill_d(x: f64, y: f64) -> f64 {
    let mut d: f64 = 9.0;
    for ((a, b), r) in SPILL.iter().copied() {
        let e = (x - a).hypot(y - b) - r;
        let h = (0.5 + 0.5 * (d - e) / 1.3).clamp(0.0, 1.0);
        d = d * (1.0 - h) + e * h - 1.3 * h * (1.0 - h);
    }
    d
}

fn floor_ops(r_top: f64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(2.6, 11), Noise2::new(0.7, 12));
    let (tt, rot_) = (4.3, 28.0_f64.to_radians());
    let mut rng = Rng::new(5);
    let lev = (0..20).map(|_| -> [f64; 20] { std::array::from_fn(|_| rng.uniform(-0.1, 0.06)) }).collect::<Vec<_>>();
    let tilt = (0..20).map(|_| -> [[f64; 2]; 20] { std::array::from_fn(|_| std::array::from_fn(|_| rng.uniform(-0.025, 0.025))) }).collect::<Vec<_>>();
    let fnfn = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let (u, vv) = (x * rot_.cos() + y * rot_.sin() + 1.1, -x * rot_.sin() + y * rot_.cos() + 0.7);
        let (i, j) = ((u / tt).floor(), (vv / tt).floor());
        let (uu, vv) = (u - (i + 0.5) * tt, vv - (j + 0.5) * tt);
        let e = tt / 2.0 - uu.abs().max(vv.abs());
        let (a, b) = (((i + 9.0) as usize).min(19), ((j + 9.0) as usize).min(19));
        let mut top = FLOOR + lev[a][b] + tilt[a][b][0] * uu + tilt[a][b][1] * vv + 0.03 * n2.at(x, y);
        // inlaid diamond on every other tile
        let dia = (uu.abs() + vv.abs() - 1.35).abs();
        if modulo(i + j, 2.0) == 0.0 {
            top -= 0.14 * (1.0 - dia / 0.24).clamp(0.0, 1.0);
        }
        top -= 0.32 * (1.0 - e / 0.3).clamp(0.0, 1.0);
        let mut c: f64 = 9.0;
        for w in CRACKS.iter().flat_map(|w| w.windows(2)) {
            let ((ax, ay), (dx, dy)) = (w[0], (w[1].0 - w[0].0, w[1].1 - w[0].1));
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            c = c.min((x - ax - t * dx).hypot(y - ay - t * dy));
        }
        c += 0.12 * n2.at(x * 1.3, y * 1.3);
        top -= 0.34 * (1.2 - c / 0.22).clamp(0.0, 1.0);
        let s = spill_d(x, y) + 0.25 * n1.at(x, y);
        let pool = 0.55 + 0.05 * (4.2 * (x - STAND[0]).hypot(y - STAND[1])).sin() * (-s).clamp(0.0, 1.0);
        let w = (-s / 0.7).clamp(0.0, 1.0);
        top -= 0.3 * (1.0 - s.abs() / 0.4).clamp(0.0, 1.0); // etched line round the spill
        top += (pool - top) * w * w * (3.0 - 2.0 * w);
        top -= 0.5 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    let mut ops = vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.2)), 0.0)];
    let mut r2 = Rng::new(8); // bubbles on the spill
    let pts = vec![
        (-4.2, -7.2),
        (-3.2, -6.0),
        (-2.2, -7.6),
        (-4.9, -8.6),
        (-9.0, -3.2),
        (-8.0, -2.2),
        (-1.1, -8.4),
        (-5.2, -4.6),
        (-3.6, -8.2),
        (-6.4, -8.6),
        (-8.7, -6.8),
        (-1.2, -5.5),
        (-4.0, -5.2),
    ];
    for (x, y) in pts.iter().copied() {
        let b = r2.uniform(0.4, 0.85);
        ops.push(add(Sphere(at(x, y, 0.45 + 0.1 * b), b), 0.06));
    }
    ops
}

/// Iron tripod with a spirit lamp under it, foam settling on the ring.
fn stand_ops(cfg: &Cfg) -> Vec<Op> {
    let c = STAND;
    let z: f64 = 4.3;
    let r = cfg.r_haft(0.42);
    let mut ops = vec![add(Ring(c + UP * z, UP, 1.75, r), 0.0)];
    for a in [0.5_f64, 2.6, 4.7] {
        let o = v(a.cos(), a.sin(), 0.0);
        ops.push(add(
            Tube::new(&[c + o * 1.75 + UP * z, c + o * 2.1 + UP * 1.6, c + o * 2.35 + UP * 0.45], &[r, r, r], false),
            0.05,
        ));
        ops.push(add(Ellipsoid(c + o * 2.45 + UP * 0.55, v(0.62, 0.62, 0.35), M3::ID), 0.1));
    }
    let prof = Pchip::new(vec![0.0, 0.5, 1.3, 1.9, 2.2, 2.7], vec![1.15, 1.3, 1.2, 0.7, 0.62, 0.62]);
    let lamp = move |p: V3| {
        let zz = p[2] - H;
        smax(((p[0] - c[0]).hypot(p[1] - c[1]) - prof.at(zz.clamp(0.0, 2.7))) * 0.8, (zz - 2.7).max(-0.3 - zz), 0.12)
    };
    ops.push(add(Func(lamp, c + v(-1.5, -1.5, -0.3), c + v(1.5, 1.5, 2.9)), 0.05));
    ops.push(add(Ring(c + UP * 2.1, UP, 0.66, cfg.pick(0.22, 0.3)), 0.04));
    ops.push(add(Cone(c + UP * 2.6, c + UP * 4.8, 0.62, 0.55), 0.1)); // flame, drowned in the foam
    let mut rng = Rng::new(4);
    for i in 0..22 {
        // foam heaped on the ring and dripping through it
        let a = 2.4 * i as f64;
        let q = c + v(a.cos(), a.sin(), 0.0) * 1.5 * ((i as f64 + 0.5) / 22.0).sqrt() + UP * (z + 0.75 - 0.9 * (i as f64 / 22.0));
        ops.push(add(Sphere(q, rng.uniform(0.5, 0.85)), cfg.pick(0.05, 0.12)));
    }
    for (a, ln) in [(3.6_f64, 1.6), (5.6, 2.2), (1.6, 1.3)] {
        let q = c + v(a.cos(), a.sin(), 0.0) * 1.75 + UP * z;
        ops.push(add(Tube::new(&[q, q - UP * ln * 0.6, q - UP * ln], &[0.6, cfg.pick(0.45, 0.55), 0.62], false), 0.1));
    }
    ops
}

/// The flask that came before: the bottom half with a jagged rim, and shards round it.
fn glass_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(5.6, -6.6, FLOOR + 1.25);
    let t = cfg.pick(0.44, 0.72);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (r, th) = ((x * x + y * y + z * z).sqrt(), y.atan2(x));
            let saw = (modulo(th * 7.0 / (2.0 * PI) + 0.15 * (2.0 * th).sin(), 1.0) - 0.5).abs() * 2.0;
            let top = -0.15 + cfg.pick(1.1, 0.6) * saw * (0.7 + 0.3 * (3.0 * th + 1.0).sin()) + 0.25 * x;
            smax((r - 1.7).abs() - t, (z - top) * 0.6, 0.15)
        }
    };
    let mut ops = vec![
        add(Func(fnfn, c - V3::splat(2.4), c + V3::splat(2.4)), 0.0),
        add(Ellipsoid(c - UP * 1.0, v(1.4, 1.4, cfg.pick(0.55, 1.1)), M3::ID), 0.1),
    ]; // dregs
    let big = cfg.pick(1.0, 1.3);
    for (x, y, a, s) in [
        (2.6, -7.6, 20.0, 1.0),
        (8.4, -4.6, 70.0, 0.9),
        (3.4, -9.4, 130.0, 0.8),
        (7.8, -8.0, 200.0, 0.75),
        (2.2, -5.7, 260.0, 0.75),
        (8.6, -2.6, 300.0, 0.75),
    ]
    .into_iter()
    .take(cfg.choose(6, 2))
    {
        let l = Local { c: at(x, y, FLOOR + 0.2), r: rot(cfg.choose(14, 4) as f64, cfg.choose(7, 3) as f64, a), s: s * big };
        let h = cfg.pick(0.38, 0.65);
        let shard = move |p: V3| {
            let V3([u, vv, w]) = l.r.inv(p - l.c);
            let (u, vv, w) = (u / s, vv / s, w);
            let tri = (-vv - 0.8).max(0.88 * u + 0.47 * vv - 0.75).max(-0.8 * u + 0.6 * vv - 0.85);
            smax(tri * s * 0.95, w.abs() - h, 0.18)
        };
        ops.push(add(Func(shard, l.c - V3::splat(2.2), l.c + V3::splat(2.2)), 0.0));
    }
    ops
}

/// Three books in a crooked stack, a marker hanging out, mortar and pestle on top.
fn books_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mut z = FLOOR - 0.1;
    let c = vec![5.2, 6.2];
    for (_i, (w, d, mut h, a, ox, oy)) in
        [(2.9, 2.2, 0.95, 24.0, 0.0, 0.0), (2.6, 2.0, 0.85, 3.0, 0.15, -0.1), (2.2, 1.7, 0.85, 38.0, -0.2, 0.1)]
            .into_iter()
            .enumerate()
    {
        let k = cfg.pick(0.62, 0.92);
        h = cfg.pick(h, h + 0.22);
        let l = Local { c: at(c[0] + ox, c[1] + oy, z + h), r: rot(0.0, 0.0, a), s: 1.0 };
        for s in [-1.0, 1.0] {
            // boards
            ops.push(add(l.cuboid(v(0.0, 0.0, s * (h - k / 2.0)), v(w, d, k / 2.0), 0.1, M3::ID), 0.0));
        }
        ops.push(add(
            l.cuboid(v(-0.12, 0.0, 0.0), v(w - cfg.pick(0.35, 0.27), d - cfg.pick(0.3, 0.13), h - 0.1), 0.05, M3::ID),
            0.02,
        ));
        ops.push(add(l.cuboid(v(-w + 0.2, 0.0, 0.0), v(0.35, d, h), 0.3, M3::ID), 0.05)); // spine
        if !cfg.fdm {
            for t in [-0.55, 0.0, 0.55] {
                // raised bands on the spine
                ops.push(add(l.cuboid(v(-w + 0.05, t * d, 0.0), v(0.32, 0.17, h * 0.92), 0.12, M3::ID), 0.05));
            }
        }
        z += 2.0 * h - 0.04;
    }
    let m = at(c[0] - 0.1, c[1] + 0.1, z);
    let prof = Pchip::new(vec![0.0, 0.35, 0.7, 1.5, 2.2], vec![1.05, 0.95, 0.8, 1.3, 1.5]);
    let bowl = {
        let cfg = *cfg;
        move |p: V3| {
            let zz = p[2] - m[2];
            let r = (p[0] - m[0]).hypot(p[1] - m[1]);
            let out = smax((r - prof.at(zz.clamp(0.0, 2.2))) * 0.8, (zz - 2.2).max(-0.25 - zz), 0.12);
            smax(
                out,
                -(((r / cfg.pick(0.95, 0.65)).powi(2) + ((zz - 2.35) / cfg.pick(1.0, 0.45)).powi(2)).sqrt() - 1.0)
                    * cfg.pick(0.95, 0.45),
                0.08,
            )
        }
    };
    ops.push(add(Func(bowl, m + v(-1.7, -1.7, -0.3), m + v(1.7, 1.7, 2.4)), 0.03));
    ops.push(add(Ring(m + UP * 2.12, UP, cfg.pick(1.32, 1.2), cfg.pick(0.27, 0.4)), 0.05));
    ops.push(add(
        Tube::new(
            &[m + v(-0.2, 0.0, 1.5), m + v(0.9, 0.2, 2.9), m + v(1.6, 0.35, 3.75)],
            &[0.62, cfg.pick(0.45, 0.52), 0.6],
            false,
        ),
        0.05,
    ));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1727;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 25.5), cfg.vox(0.115));
    legs(&mut f);
    clothes(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    tongs(cfg, &mut f);
    flask(cfg, &mut f);
    foam(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m = f.to_solid()?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = floor_ops(r_top);
            all.extend(stand_ops(cfg));
            all.extend(glass_ops(cfg));
            all.extend(books_ops(cfg));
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
