//! Beekeeper (#1760), Small NPC, 25 mm base: a halfling calmly lifting a dripping comb out of a log hive while a bear cub
//! behind him empties his honey jar.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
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
use crate::noise::Noise3;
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
/// mean ground level above the base top
const TURF: f64 = 0.6;
const HEAD_C: V3 = v(0.0, -0.7, 19.7);
const HS: f64 = 1.06;
const YAW: f64 = 20.0;
const HEAD_R: M3 = M3([
    v(0.9374035767904598, 0.3411869994463997, -0.0697564737441253),
    v(-0.3474592690712623, 0.9297807211713702, -0.12157247580974431),
    v(0.023379276227387905, 0.13820000704344848, 0.9901283591011188),
]);
const COMB_HAND: V3 = v(6.9, -4.1, 21.2);
const BAR: V3 = v(0.928006925367382, -0.36920705632895845, 0.04989284544985925);
const HIVE: V3 = v(6.5, -3.9, 3.2);
const HIVE_R: f64 = 3.05;
const HIVE_H: f64 = 7.6;
const SMOKE_HAND: V3 = v(-5.0, -3.6, 13.0);
const LID: V3 = v(0.9, -5.6, 4.15);
static CUB: LazyLock<Local> = LazyLock::new(|| Local { c: at(-6.3, 4.9, TURF - 0.1), r: rot(0.0, 0.0, -24.0), s: 1.0 });
const SMOCK: [[f64; 5]; 7] = [
    [4.4, 3.25, 2.95, 0.05, 0.3],
    [6.2, 3.0, 2.75, 0.0, 0.2],
    [8.0, 2.75, 2.6, 0.0, 0.05],
    [10.0, 2.7, 2.35, 0.0, 0.0],
    [11.9, 2.6, 1.95, 0.05, -0.05],
    [13.1, 1.8, 1.5, 0.05, -0.2],
    [14.1, 1.05, 1.05, 0.0, -0.35],
];
static CF: LazyLock<Local> =
    LazyLock::new(|| Local { c: COMB_HAND, r: M3([BAR, UP.cross(BAR).unit(), BAR.cross(UP.cross(BAR)).unit()]), s: 1.0 });
/// position, heading (degrees left of +y)
const PRINTS: [((f64, f64), f64); 6] = [
    ((-3.6, -8.6), 62.0),
    ((-6.4, -7.7), 40.0),
    ((-6.6, -5.2), 14.0),
    ((-9.0, -3.7), 8.0),
    ((-7.6, -1.6), -8.0),
    ((-10.0, 0.0), -10.0),
];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
    arms: Pair<(V3, V3, V3, V3)>,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Bee sitting on a surface at p (normal n), heading along d: banded abdomen, thorax, head, two folded wings.
fn bee_ops(cfg: &Cfg, p: V3, n: V3, d: V3, s: f64) -> Vec<Op> {
    let s = s * cfg.pick(0.92, 1.1);
    let n = n.unit();
    let d = d;
    let d = (d - n * d.dot(n)).unit();
    let l = Local { c: p + n * 0.16 * s, r: M3([d.cross(n), d, n]), s };
    let mut ops = vec![
        add(l.ball(v(0.0, -0.5, 0.0), v(0.44, 0.72, 0.42)), 0.05),
        add(l.sphere(v(0.0, 0.28, 0.08), 0.42), 0.06),
        add(l.ball(v(0.0, 0.74, 0.0), v(0.33, 0.27, 0.29)), 0.03),
    ];
    if !cfg.fdm {
        for y in [-0.88, -0.56, -0.24] {
            ops.push(sub(Ring(l.p(v(0.0, y, 0.0)), l.r.0[1].unit(), (if y > -0.8 { 0.44 } else { 0.38 }) * s, 0.08), 0.04));
        }
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(
            l.ell(v(sx * 0.48, -0.5, -0.02), v(0.37, 0.74, cfg.pick(0.4, 0.5)), rot(0.0, sx * 14.0, sx * 26.0)),
            cfg.pick(0.05, 0.2),
        ));
    }
    ops
}

/// spots: (ray origin, ray direction, heading, size); the bee sits where the ray leaves the surface.
fn bees_on(cfg: &Cfg, f: &mut Field, spots: &[(V3, V3, V3, f64)]) -> Result<()> {
    let mut todo: Vec<Op> = Vec::new();
    for (o, r, d, s) in spots.iter().copied() {
        let q = f.surface_point(o, r, 6.0).ok_or("no surface here")?;
        todo.extend(bee_ops(cfg, q, human::grad(f, q), d, s));
    }
    f.apply_ops(&todo);
    Ok(())
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (_sx, hip, knee, ankle, g, fwd) in [
        (-1.0, at(-1.35, 0.3, 6.2), at(-2.0, -0.5, 4.0), at(-2.2, 0.9, TURF + 1.35), H + TURF, (-0.4, -1.0)),
        (1.0, at(1.35, 0.1, 6.2), at(1.75, -2.55, 5.5), at(1.35, -2.35, 2.95), H + 1.5, (0.0, -1.0)),
    ] {
        let sh = (ankle - knee).unit();
        let mid = knee + (ankle - knee) * 0.42;
        f.add(Union(vec![Box::new(Cone(hip, knee, 1.75, 1.35)), Box::new(Cone(knee, mid, 1.35, 1.25))], 0.4), 0.3);
        f.add(Ring(mid, sh.unit(), 1.02, cfg.pick(0.34, 0.42)), 0.06); // rolled trouser hem
        f.add(Cone(mid, ankle, 0.92, 0.68), 0.1);
        let (body, det) = human::bare_foot_ops(cfg, ankle, v(fwd.0, fwd.1, 0.0), g, 0.92, 1.05);
        if cfg.fdm {
            f.add(
                Ellipsoid(v(ankle[0], ankle[1], g + 0.4) + v(fwd.0, fwd.1, 0.0).unit() * 2.75, v(0.95, 0.75, 0.45), M3::ID),
                0.2,
            );
        }
        f.apply_ops(&{
            let mut all: Vec<Op> = body;
            all.extend(det.into_iter().filter(|o| !o.cut).collect::<Vec<_>>());
            all
        });
        let d = v(fwd.0, fwd.1, 0.0).unit();
        let side = d.cross(UP);
        for (a, x) in [(0.55, -0.35), (0.6, 0.3), (1.15, 0.0), (1.25, -0.5), (1.3, 0.5)] {
            // hair on the instep
            if cfg.fdm {
                break;
            }
            let q = f.surface_point(v(ankle[0], ankle[1], g + 0.45) + d * a + side * x, UP, 1.8);
            if let Some(q) = q {
                f.add(Cone(q, q + d * 0.62 + UP * 0.05 + side * x * 0.4, 0.29, 0.2), 0.1);
            }
        }
    }
}

struct Smock {
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Smock {
    fn new() -> Smock {
        let f_ = (1..5)
            .map(|i| Pchip::new(SMOCK.iter().map(|r| r[0]).collect::<Vec<_>>(), SMOCK.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Smock { f: f_, lo: at(-4.6, -4.4, 3.2), hi: at(4.6, 4.6, 14.6) }
    }
}

impl Prim for Smock {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(SMOCK[0][0], SMOCK[SMOCK.len() - 1][0]);
        let [rx, ry, cx, cy]: [f64; 4] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        let (low, high) =
            (((7.9 - z) / 3.2).clamp(0.0, 1.0), ((z - 8.0) / 0.6).clamp(0.0, 1.0) * ((11.0 - z) / 2.4).clamp(0.0, 1.0));
        let rc = rc + near * low * (0.27 * (9.0 * th + 0.7 * (2.0 * th).sin()).cos() + 0.1 * (4.0 * th + 1.0).cos());
        let rc = rc + near * high * 0.13 * (13.0 * th + 0.5 * z).cos(); // gathers above the belt
        let yoke = 11.55 + 0.25 * (2.0 * th).cos();
        let rc = rc - near * 0.13 * (-((z - yoke) / 0.12).powi(2)).exp();
        let hem = 4.55 + 1.15 * (-((th - 0.55) / 0.5).powi(2)).exp() + 0.12 * (5.0 * th).sin(); // lifted by the raised thigh
        let rc = rc + 0.13 * (1.0 - (z - hem - 0.35).abs() / 0.3).clamp(0.0, 1.0) * near; // turned hem
        smax(0.85 * (r - rc), (0.8 * (hem + H - p[2])).max(p[2] - H - SMOCK[SMOCK.len() - 1][0]), 0.25)
    }
}

fn on_smock(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(at(0.0, 0.0, z), v(a.sin(), -a.cos(), 0.0), 4.6).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Smock::new(), 0.1);
    // laced slit at the throat
    if !cfg.fdm {
        let (q0, q1) = (on_smock(f, 4.0, 12.6)?.0, on_smock(f, 4.0, 10.3)?.0);
        f.sub(Cone(q0, q1, 0.13, 0.13), 0.06);
        for z in [10.8, 11.35, 11.9] {
            let (a, b) = (on_smock(f, -5.0, z)?.0, on_smock(f, 13.0, z + 0.3)?.0);
            f.add(Cone(a, b, 0.17, 0.17), 0.03);
        }
    }
    // apron strings crossing on the back
    for s in [-1.0, 1.0] {
        let mut p: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 14) {
            let (q, n) = on_smock(f, 180.0 + s * (48.0 - 96.0 * t), 12.2 - 3.9 * t)?;
            p.push(q + n * 0.02);
        }
        f.add(Tube::new(&p, &vec![cfg.pick(0.34, 0.45); p.len()], false), 0.05);
    }
    // belt, buckle
    let ring = {
        let mut list = Vec::new();
        for a in linspace(0.0, 360.0, 49) {
            list.push(on_smock(f, a, 7.95)?);
        }
        list
    };
    for dz in [-0.27, 0.0, 0.27] {
        f.add(
            Tube::new(
                &ring.iter().copied().map(|(q, _)| q + UP * dz).collect::<Vec<_>>(),
                &vec![cfg.pick(0.34, 0.42); ring.len()],
                false,
            ),
            0.05,
        );
    }
    let (q, _n) = on_smock(f, 2.0, 7.95)?;
    f.add(Local { c: q, r: M3::ID, s: 1.0 }.cuboid(v(0.0, -0.05, 0.0), v(0.85, 0.36, 0.72), 0.15, M3::ID), 0.04);
    if !cfg.fdm {
        f.sub(Local { c: q, r: M3::ID, s: 1.0 }.cuboid(v(0.0, -0.45, 0.0), v(0.5, 0.2, 0.4), 0.06, M3::ID), 0.03);
        f.add(Cone(q + at(-0.1, -0.22, 0.0) - UP * H, q + at(0.7, -0.22, 0.0) - UP * H, 0.15, 0.15), 0.02);
    }
    // bow at the back
    let (q, _n) = on_smock(f, 180.0, 7.95)?;
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(q + v(s * 0.95, 0.3, 0.15), v(0.9, cfg.pick(0.42, 0.55), 0.52), rot(0.0, s * -18.0, 0.0)), 0.1);
        if !cfg.fdm {
            f.sub(Ellipsoid(q + v(s * 1.05, 0.75, 0.15), v(0.45, 0.25, 0.22), rot(0.0, s * -18.0, 0.0)), 0.08);
        }
        f.add(
            Tube::new(
                &undead::spline(&[q + v(0.0, 0.25, 0.0), q + v(s * 0.5, 0.3, -1.2), q + v(s * 0.95, 0.42, -2.5)], 5),
                &linspace(0.36, 0.45, 11).map(|w| w + cfg.pick(0.0, 0.12)).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    f.add(Sphere(q + v(0.0, 0.35, 0.0), 0.5), 0.08);
    // comb knife in a sheath on the right hip
    let (mut q, mut n) = on_smock(f, -82.0, 7.6)?;
    let k = Local { c: q + n * 0.35, r: place::frame(v(-0.12, 0.25, -1.0).unit(), n), s: 1.0 };
    f.add(k.cuboid(v(0.0, 0.0, 1.5), v(0.6, cfg.pick(0.4, 0.55), 1.7), 0.25, M3::ID), 0.1);
    f.add(k.cone(v(0.0, 0.0, -0.4), v(0.0, 0.0, -1.7), 0.42, 0.5), 0.06);
    // patch on the skirt
    if !cfg.fdm {
        (q, n) = on_smock(f, -34.0, 6.0)?;
        let m = place::frame(UP, n);
        let p = Local { c: q, r: m, s: 1.0 };
        f.add(p.cuboid(v(0.0, 0.0, 0.0), v(0.85, 0.24, 0.75), 0.1, rot(0.0, 12.0, 0.0)), 0.05);
    }
    Ok(())
}

/// Full sleeves tucked into long gloves with flared, turned cuffs reaching the elbow.
fn arms(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for (sx, s, hand, l1, l2, pole) in [
        (-1.0, at(-2.45, -0.15, 12.2), SMOKE_HAND, 3.5, 3.6, v(-1.0, 0.5, -0.6)),
        (1.0, at(2.45, -0.3, 12.5), COMB_HAND + UP * 0.1, 4.0, 4.3, v(0.5, 0.6, -1.0)),
    ] {
        let (ee, w) = place::two_bone(s, hand, l1, l2, pole);
        let (d, e) = ((w - ee).unit(), (ee - s).unit());
        let w = w - d * 0.95;
        st.arms[sx] = (s, ee, w, hand);
        f.add(
            Union(vec![Box::new(Sphere(s, 1.5)), Box::new(Cone(s, ee, 1.45, 1.3)), Box::new(Cone(ee, w, 1.2, 0.8))], 0.35),
            0.35,
        );
        let u = e.cross(d).unit();
        for (t, r) in [(0.5, 0.3), (0.95, 0.26), (1.4, 0.22)] {
            // sleeve creases at the elbow
            let c = s + (ee - s) * (1.0 - 0.2 * t);
            f.sub(Ring(c, (e + u * 0.2 + d * 0.25).unit(), 1.52, r * 0.6), 0.2);
        }
        // gauntlet: flared from the wrist to just below the elbow
        let a = ee + d * 0.75;
        let ln = (w - a).dot(d);
        let l = Local { c: a, r: place::frame(d, UP), s: 1.0 };
        let cuff = {
            let cfg = *cfg;
            move |p: V3| {
                let V3([x, y, z]) = l.r.inv(p - l.c);
                let (r, th) = ((x * x + y * y).sqrt(), y.atan2(x));
                let t = (z / ln).clamp(0.0, 1.0);
                let rc = 0.8 + 0.6 * (1.0 - t).powf(1.6) + 0.07 * (1.0 - t) * (6.0 * th).cos();
                smax((r - rc) * 0.85, (-z).max(z - ln - 0.2), cfg.pick(0.35, 0.6))
            }
        };
        f.add(Func(cuff, a - V3::splat(3.6), a + V3::splat(3.6)), 0.05);
        if !cfg.fdm {
            f.add(Ring(a + d * 0.25, d.unit(), 1.16, cfg.pick(0.34, 0.45)), 0.1);
        }
        f.add(Cone(w - d * 0.3, hand - d * 0.2, 0.74, 0.7), 0.15);
        f.add(Ring(w - d * 0.15, d.unit(), 0.72, cfg.pick(0.27, 0.36)), 0.06);
    }
}

/// Woven veil hanging from the brim round the back and sides, solid behind the head, spread on the shoulders.
fn veil(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: rot(0.0, 0.0, YAW), s: HS };
    let prof = Pchip::new(vec![-3.3, -2.4, -1.0, 1.6], vec![cfg.pick(3.3, 3.05), 2.95, 2.7, 2.65]);
    let m = cfg.choose(9, 7) as f64;
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = V3(l.r.inv(p - l.c).0.map(|q| q / HS));
            let y = (y - 0.35) / 1.04;
            let (th, r) = (x.atan2(-y), x.hypot(y));
            let near = ((r - 1.4) / 0.6).clamp(0.0, 1.0);
            let rc = prof.at(z.clamp(-3.3, 1.6)) + near * 0.13 * (8.0 * th).cos() * ((1.4 - z) / 3.0).clamp(0.0, 1.0);
            let w: f64 = 2.0; // lattice: two families of crossing cords
            let (g1, g2) = ((m * th + w * z).sin().abs(), (m * th - w * z).sin().abs());
            let net = (1.0 - g1.min(g2) / 0.6).clamp(0.0, 1.0);
            let net = net * net * (3.0 - 2.0 * net);
            let rc = rc + near * cfg.pick(0.14, 0.08) * (net - 0.4);
            let hem = cfg.pick(-3.05, -3.2) + 0.18 * (8.0 * th).cos() + 0.3 * th.cos();
            smax(0.85 * (r - rc), (0.9 * (hem - z)).max(z - 1.6), 0.2) * HS
        }
    };
    f.add(Func(fnfn, HEAD_C - V3::splat(4.6), HEAD_C + V3::splat(4.6)), 0.05);
    f.sub(l.ball(v(0.0, -2.7, -1.35), v(1.95, 2.75, 3.3)), 0.2);
    // corded edge of the opening
    for sx in [-1.0, 1.0] {
        let mut p: Vec<V3> = Vec::new();
        for t in linspace(-0.5, 0.75, 13) {
            let zz = -1.35 + 3.3 * t.sin();
            let q = f
                .surface_point(l.p(v(sx * (1.95 * t.cos() + 0.32), 0.5, zz)), l.r * v(0.0, -1.0, 0.0), 3.6)
                .ok_or("no surface here")?;
            p.push(q);
        }
        if p.len() > 3 {
            f.add(Tube::new(&p, &vec![cfg.pick(0.34, 0.46); p.len()], false), 0.15);
        }
    }
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.0, -0.3, 13.4), l.p(v(0.0, 0.35, -1.2)), 1.15, 1.1), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.95, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // round cheeks lifted by a contented smile
        f.add(l.ball(v(sx * 0.98, -1.55, -0.8), v(0.66, 0.6, 0.56)), 0.3);
        f.add(l.ball(v(sx * 0.8, -1.15, -1.6), v(0.75, 0.8, 0.65)), 0.3);
    }
    f.add(l.ball(v(0.0, -1.6, -2.0), v(0.8, 0.6, 0.5)), 0.25);
    f.apply_ops(&det.into_iter().filter(|o| o.prim.bbox().1[2] > l.p(v(0.0, 0.0, -0.95))[2]).collect::<Vec<_>>());
    f.add(l.sphere(v(0.0, -2.62, -0.72), 0.4), 0.12); // button nose
    // smile
    let mut qq = linspace(-0.8, 0.8, 11).map(|x| l.p(v(x, -2.34 + 0.55 * x * x, -1.5 + 0.36 * x * x))).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &qq.iter().copied().map(|q| q - UP * 0.17).collect::<Vec<_>>(),
            &{
                let mut all: Vec<f64> = linspace(0.2, 0.3, 5).collect::<Vec<_>>();
                all.extend(vec![0.31]);
                all.extend(linspace(0.3, 0.2, 5).collect::<Vec<_>>());
                all
            },
            false,
        ),
        0.2,
    );
    f.sub(
        Tube::new(&qq.iter().copied().map(|q| q - l.r.0[1] * 0.1).collect::<Vec<_>>(), &vec![cfg.pick(0.16, 0.19); 11], false),
        0.08,
    );
    for sx in [-1.0, 1.0] {
        qq = undead::spline(&[l.p(v(sx * 0.3, -2.26, 0.6)), l.p(v(sx * 0.72, -2.16, 0.85)), l.p(v(sx * 1.25, -1.75, 0.55))], 4); // bushy brows
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.26, 0.32), cfg.pick(0.17, 0.26), qq.len()).collect::<Vec<_>>(), false), 0.08);
        // side whiskers curling forward on the jaw
        for (_i, (p0, p1, p2)) in [
            (v(1.75, -0.6, 0.5), v(1.85, -0.9, -0.5), v(1.5, -1.45, -1.15)),
            (v(1.75, -0.4, 0.0), v(1.8, -0.6, -1.0), v(1.35, -1.3, -1.75)),
            (v(1.7, -0.2, -0.5), v(1.6, -0.4, -1.5), v(1.05, -1.25, -2.2)),
        ]
        .into_iter()
        .enumerate()
        {
            qq = undead::spline(&[p0, p1, p2].into_iter().map(|V3([a, b, c])| l.p(v(sx * a, b, c))).collect::<Vec<_>>(), 5);
            f.add(
                Tube::new(
                    &qq,
                    &linspace(0.0, 1.0, qq.len())
                        .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.36, 0.42, cfg.r_feature(0.2)]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                cfg.pick(0.06, 0.2),
            );
        }
    }
    // straw hat: spiral-plaited brim and crown
    let k = Local { c: l.p(v(0.0, 0.15, 1.35)), r: HEAD_R * rot(-6.0, -3.0, 0.0), s: HS };
    let t = cfg.pick(0.46, 0.64);
    let brim = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = V3(k.r.inv(p - k.c).0.map(|q| q / HS));
            let (a, r) = (x.atan2(-y), x.hypot(y));
            let q = ((r - 1.8) / 2.1).clamp(0.0, 1.2);
            let zc = -0.55 * q.powf(1.5) + 0.13 * q * (3.0 * a + 0.6).sin();
            let plait = if cfg.fdm {
                0.0
            } else {
                0.07 * (2.0 * PI * r / 0.62).sin() * ((r - 1.9) * 3.0).clamp(0.0, 1.0) * (0.6 + 0.4 * (26.0 * a + 5.0 * r).sin())
            };
            smax(((z - zc).abs() - t - plait) * 0.85, r - 3.85 - 0.07 * (7.0 * a).sin(), 0.3) * HS
        }
    };
    f.add(Func(brim, k.c - V3::splat(4.6), k.c + V3::splat(4.6)), 0.06);
    let crown = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = V3(k.r.inv(p - k.c).0.map(|q| q / HS));
            let (r, a) = (((x / 1.95).powi(2) + (y / 2.1).powi(2) + (z / 2.35).powi(2)).sqrt(), x.atan2(-y));
            let plait = if cfg.fdm {
                0.0
            } else {
                0.06 * (2.0 * PI * z / 0.6).sin() * (0.6 + 0.4 * (18.0 * a + 5.0 * z).sin()) * (2.0 - z).clamp(0.0, 1.0)
            };
            smax((r - 1.0) * 1.95 - plait, -0.2 - z, 0.1) * HS
        }
    };
    f.add(Func(crown, k.c - V3::splat(2.7), k.c + V3::splat(2.7)), 0.12);
    for z0 in [0.55, 0.95] {
        // band
        f.add(Ring(k.p(v(0.0, 0.0, z0)), k.r.0[2].unit(), (2.0 - 0.13 * z0) * HS, cfg.pick(0.3, 0.38)), 0.06);
    }
    st.crown = k.p(v(0.0, 0.0, 2.35))[2] - H;
    bees_on(cfg, f, &[(k.p(v(0.0, 0.0, 1.0)), k.r * v(-0.55, -0.8, 0.75).unit(), k.r * v(0.5, 0.3, 1.0), 1.05)])?;
    bees_on(cfg, f, &[(k.p(v(-2.6, 1.6, -0.2)), k.r.0[2], k.r * v(1.0, -0.6, 0.0), 0.95)])?;
    Ok(())
}

fn comb(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let pitch = cfg.pick(0.98, 1.6);
    let (depth, half) = (5.6, cfg.pick(0.82, 0.95));
    let cells = |x: f64, z: f64| {
        let (mut best, mut idx) = (9.0, 0.0);
        for k in [0.0, 1.0] {
            let (u, w) = (x / pitch - 0.5 * k, z / (pitch * 1.732) - 0.5 * k);
            let (i, j) = (u.round_ties_even(), w.round_ties_even());
            let d = ((u - i) * pitch).hypot((w - j) * pitch * 1.732);
            if d < best {
                (best, idx) = (d, i * 7.0 + j * 13.0 + 3.0 * k);
            }
        }
        (best, idx)
    };
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = CF.r.inv(p - CF.c);
            let w = (-z / depth).clamp(0.0, 1.0);
            let out = (x + 0.1 * (2.0 * z).sin()).abs() - 2.75 * (1.0 - w.powf(2.4)).clamp(0.0, 1.0).sqrt() - 0.02;
            let edge = (out * 0.75).max(-depth - z);
            let (d, idx) = cells(x, z);
            let capped = z > -1.5 + 0.5 * (1.7 * x).sin() || (idx * 12.9).sin() > 0.93; // sealed honey above, open cells below
            let s = ((pitch * 0.42 - d) / 0.16).clamp(0.0, 1.0);
            let relief = if capped { 0.12 * s } else { -cfg.pick(0.34, 0.17) * s };
            smax((y.abs() - half - relief) * 0.8, edge.max(z), 0.25)
        }
    };
    f.add(Func(fnfn, COMB_HAND - V3::splat(6.2), COMB_HAND + V3::splat(6.2)), 0.04);
    f.add(CF.cuboid(v(0.0, 0.0, 0.15), v(3.0, 0.5, 0.48), 0.12, M3::ID), 0.05);
    let (_ss, _e, ww, _hand) = st.arms[1.0];
    f.apply_ops(&human::grip_ops(
        cfg,
        COMB_HAND + UP * 0.1,
        BAR,
        (ww - COMB_HAND + v(0.0, 0.6, 0.6)).unit(),
        0.5,
        1.12,
        1.0,
        245.0,
        true,
    ));
    // honey running off the comb: sagging beads and one long string down to the hive
    let r = cfg.r_haft(0.42);
    let b = CF.p(v(-0.3, 0.0, -depth + 0.4));
    let top = HIVE + UP * (HIVE_H - 0.5);
    let low = v(b[0], b[1], top[2] - 0.2);
    f.add(
        Tube::new(&[b, b - UP * 1.0, (b + low) / 2.0, low + UP * 0.9, low], &[0.95, 0.62, r + 0.02, r + 0.1, 0.95], false),
        0.15,
    );
    for (x, z, ln) in [(-1.75, -4.0, 1.15), (1.35, -4.6, 1.6)] {
        let p = CF.p(v(x, 0.0, z));
        f.add(Tube::new(&[p, p - UP * (ln * 0.7 + 0.4), p - UP * (ln + 0.6)], &[0.75, r, 0.56], false), 0.12);
    }
    if !cfg.fdm {
        for (x, z0, z1) in [(-1.9, -1.2, -3.0), (2.1, -0.9, -2.2)] {
            // runs down the face
            f.add(Cone(CF.p(v(x, -half, z0)), CF.p(v(x, -half - 0.05, z1)), 0.24, 0.38), 0.1);
        }
    }
    bees_on(
        cfg,
        f,
        &vec![
            (CF.p(v(0.8, 0.0, -3.3)), -CF.r.0[1], CF.r * v(-0.6, 0.0, 1.0), 1.0),
            (CF.p(v(-0.9, 0.0, -2.6)), CF.r.0[1], CF.r * v(0.3, 0.0, 1.0), 1.0),
            (CF.p(v(1.2, 0.0, -3.4)), CF.r.0[1], CF.r * v(-1.0, 0.0, 0.4), 1.0),
        ][..cfg.choose(3, 1)],
    )?;
    Ok(())
}

/// Tin fire pot with a hooked spout, bellows behind it in the fist, and the smoke.
fn smoker(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let d = v(0.3, -0.95, 0.0).unit();
    let z = (UP + d * 0.16).unit();
    let y = (d - z * d.dot(z)).unit();
    let l = Local { c: SMOKE_HAND, r: M3([y.cross(z), y, z]), s: 1.0 }; // y toward the pot
    // bellows: two boards and pleats between them
    let n = cfg.choose(4, 3) as f64;
    let bellows = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, yy, zz]) = l.r.inv(p - l.c);
            let hy = 0.95 - 0.1 * zz;
            let pleat = cfg.pick(0.08, 0.04) * (2.0 * PI * n * (yy + 0.95) / 1.9).cos();
            smax(smax(x.abs() - 0.75 - pleat, yy.abs() - hy, 0.1), zz.abs() - 1.75 - pleat, 0.15) * 0.8
        }
    };
    f.add(Func(bellows, SMOKE_HAND - V3::splat(2.8), SMOKE_HAND + V3::splat(2.8)), 0.05);
    f.add(l.cuboid(v(0.0, 1.05, 0.0), v(1.0, cfg.pick(0.32, 0.5), 1.95), 0.12, M3::ID), 0.04);
    let c: f64 = 2.75;
    f.add(Union(vec![Box::new(sculpt::disc(l.p(v(0.0, c, -2.0)), l.p(v(0.0, c, 1.55)), 1.4, 1.4, 0.1))], 0.0), 0.08);
    for (zz, rr) in [(-1.8, 1.32), (-0.3, 1.32), (1.4, 1.32)] {
        f.add(Ring(l.p(v(0.0, c, zz)), z.unit(), rr, cfg.pick(0.27, 0.36)), cfg.pick(0.05, 0.12));
    }
    let tip = l.p(v(0.0, c + 0.65, 3.5));
    f.add(
        Union(
            vec![
                Box::new(Cone(l.p(v(0.0, c, 1.45)), l.p(v(0.0, c + 0.1, 2.3)), 1.3, 0.85)),
                Box::new(Cone(l.p(v(0.0, c + 0.1, 2.3)), tip, 0.85, 0.62)),
            ],
            0.15,
        ),
        0.05,
    );
    f.add(Ring(tip, (tip - l.p(v(0.0, c + 0.1, 2.3))).unit(), 0.58, cfg.pick(0.24, 0.34)), 0.04);
    let (_s, _e, w, _hand) = st.arms[-1.0];
    f.apply_ops(&human::grip_ops(cfg, SMOKE_HAND - y * 0.1, z, (w - SMOKE_HAND).unit(), 0.82, 1.12, 1.0, 245.0, true));
    // smoke: puffs climbing out of the spout and growing, the topmost curling over
    let way = undead::spline(
        &[
            tip,
            tip + v(-0.35, 0.1, 1.4),
            tip + v(0.15, 0.3, 2.9),
            tip + v(-0.7, 0.6, 4.4),
            tip + v(-2.0, 0.9, 5.3),
            tip + v(-2.75, 0.9, 4.5),
        ],
        6,
    );
    let u = linspace(0.0, 1.0, way.len()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &way,
            &u.iter().copied().map(|t| interp(t, &[0.0, 0.3, 0.8, 1.0], &[0.55, 0.62, 0.8, 0.45])).collect::<Vec<_>>(),
            false,
        ),
        0.08,
    );
    let mut rng = Rng::new(1760);
    for i in 3..way.len() {
        for q in 0..2 {
            let a = 2.4 * (2.0 * i as f64 + q as f64) + 0.4;
            let off = v(a.cos(), 0.8 * a.sin(), 0.25 * (3.0 * a).sin()) * (0.25 + 0.6 * u[i]) * (1.0 - 0.7 * u[i].powi(5));
            f.add(
                Sphere(
                    way[i] + off,
                    (0.42 + 0.5 * u[i].powf(0.8) * (1.55 - 0.6 * u[i])) * (1.0 - 0.5 * u[i].powi(5)) * rng.uniform(0.75, 1.2),
                ),
                0.05,
            );
        }
    }
    bees_on(cfg, f, &[(way[15], v(0.6, -0.9, 0.5), v(1.0, 0.0, 0.6), 0.95)])?;
    Ok(())
}

/// Upright hollow log: bark, two withy bands, combs hanging inside the open top, a door full of bees.
fn hive_ops(cfg: &Cfg) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(0.55, 5), Noise2::new(1.6, 6));
    let c = HIVE;
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - H);
            let (th, r) = (y.atan2(x), x.hypot(y));
            let a = th * HIVE_R;
            let crack = (1.55 * a * 1.0327 + 1.5 * n2.at(a * 0.35 + 9.0, z * 0.45)).sin().abs();
            let rc = HIVE_R + 0.32 * ((1.8 - z) / 1.8).clamp(0.0, 1.0).powi(2)
                - cfg.pick(0.32, 0.2) * (-(crack / 0.3).powi(2)).exp()
                + cfg.pick(0.06, 0.0) * n1.at(a, z * 0.5);
            let top = HIVE_H + 0.18 * n2.at(x * 0.7, y * 0.7);
            let body = smax((r - rc) * 0.8, (z - top).max(-0.7 - z), 0.2);
            let inner = smax(r - (HIVE_R - cfg.pick(1.0, 1.35)), HIVE_H - 1.7 - z, 0.15);
            let slab = ((-x * BAR[1] + y * BAR[0]) / 1.45 - ((-x * BAR[1] + y * BAR[0]) / 1.45).round_ties_even()).abs() * 1.45
                - cfg.pick(0.4, 0.6);
            let slab = slab.max(z - HIVE_H + 0.45); // combs standing in the hollow
            body.max(-inner.max(-slab))
        }
    };
    let mut ops = vec![add(Func(fnfn, c + v(-3.6, -3.6, -0.7), c + v(3.6, 3.6, HIVE_H + 0.5)), 0.0)];
    for z in [1.75, 6.35] {
        // withy bands
        let aa = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>();
        for s in [0.0, PI] {
            ops.push(add(
                Tube::new(
                    &aa.iter()
                        .copied()
                        .map(|a| c + v((HIVE_R + 0.05) * a.cos(), (HIVE_R + 0.05) * a.sin(), z + 0.2 * (6.0 * a + s).sin()))
                        .collect::<Vec<_>>(),
                    &vec![cfg.pick(0.3, 0.42); 41],
                    false,
                ),
                0.05,
            ));
        }
    }
    let d = v(-0.25, -0.97, 0.0);
    let p = c + d * (HIVE_R - 0.1) + UP * 3.25;
    ops.push(add(Ring(p, d.unit(), 0.95, 0.35), 0.1));
    ops.push(sub(Ellipsoid(p + d * 0.3, v(0.8, 0.9, 0.8), M3::ID), 0.08));
    // honey over the rim where the comb came out
    for (a, ln) in [(-2.35_f64, 1.7), (-0.9, 1.1)] {
        let q = c + v(a.cos(), a.sin(), 0.0) * (HIVE_R - 0.05);
        ops.push(add(
            Tube::new(
                &[q + UP * (HIVE_H - 0.1) - (q - c) * 0.12, q + UP * (HIVE_H - 0.3), q + UP * (HIVE_H - ln)],
                &[0.42, 0.42, 0.52],
                false,
            ),
            0.12,
        ));
    }
    ops
}

fn hive_bees(cfg: &Cfg, g: &mut Field) -> Result<()> {
    let mut sp: Vec<(V3, V3, V3, f64)> = Vec::new();
    for (deg, z, h, s) in [
        (-103.0_f64, 5.05, v(0.3, 0.0, -1.0), 1.0),
        (-137.0, 4.6, v(1.0, -0.6, -0.4), 1.0),
        (-72.0, 3.7, v(-1.0, 0.0, -0.2), 1.0),
        (-134.0, 2.85, v(0.8, 0.0, 0.5), 1.0),
        (-50.0, 5.1, v(-1.0, -0.8, -0.5), 1.0),
        (-42.0, 3.0, v(-0.5, -0.6, 0.8), 1.0),
        (-160.0, 5.2, v(0.2, -1.0, -0.4), 1.0),
        (-8.0, 4.3, v(0.0, -1.0, 0.5), 1.0),
        (35.0, 5.0, v(0.3, -0.2, 1.0), 1.0),
        (75.0, 3.6, v(0.5, 0.0, -1.0), 1.0),
        (110.0, 5.0, v(0.4, 0.0, 1.0), 1.0),
    ] {
        if cfg.fdm && [-137.0, -42.0, 35.0, -8.0].contains(&deg) {
            continue;
        }
        let a = deg.to_radians();
        sp.push((HIVE + UP * z, v(a.cos(), a.sin(), 0.0), h, s));
    }
    bees_on(cfg, g, &sp)?;
    Ok(())
}

/// Sawn slab laid in the grass, bark on its edge, growth rings on top, a stone on it.
fn lid_ops(cfg: &Cfg) -> Vec<Op> {
    let c = LID;
    let n1 = Noise2::new(0.7, 8);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (r, th) = (x.hypot(y), y.atan2(x));
            let rc = 3.1 + 0.12 * (5.0 * th).sin() + 0.12 * n1.at(th * 4.0, z);
            let ring = if cfg.fdm { 0.0 } else { 0.06 * (2.0 * PI * r / 0.62 + 0.8 * (2.0 * th).sin()).sin() };
            smax(r - rc, (z - 0.58 - ring).max(-1.6 - z), 0.15) * 0.9
        }
    };
    let mut ops = vec![add(Func(fnfn, c - V3::splat(3.6), c + V3::splat(3.6)), 0.0)];
    if !cfg.fdm {
        for a in [0.5_f64, 2.7, 4.0] {
            ops.push(sub(Cone(c + UP * 0.72, c + UP * 0.68 + v(a.cos(), a.sin(), 0.0) * 3.0, 0.08, 0.2), 0.04));
        }
    }
    ops
}

/// Bear cub sitting behind him, one paw in the honey jar, licking the other.
fn cub_ops(cfg: &Cfg) -> Vec<Op> {
    let l = *CUB;
    let body: Vec<Box<dyn Prim>> = vec![
        Box::new(l.ball(v(0.0, 0.35, 1.9), v(2.25, 2.1, 2.0))),
        Box::new(l.ball(v(0.0, -0.05, 3.7), v(1.75, 1.55, 1.75))),
        Box::new(l.ball(v(0.0, -0.4, 6.0), v(1.6, 1.5, 1.4))),
        Box::new(l.ball(v(0.0, -1.6, 5.6), v(0.78, 0.95, 0.62))),
        Box::new(l.cone(v(1.45, -0.2, 4.2), v(2.0, -1.4, 3.3), 0.95, 0.8)),
        Box::new(l.cone(v(2.0, -1.4, 3.3), v(0.75, -2.5, 3.0), 0.8, 0.62)),
        Box::new(l.cone(v(-1.45, -0.2, 4.2), v(-2.15, -1.5, 3.6), 0.95, 0.78)),
        Box::new(l.cone(v(-2.15, -1.5, 3.6), v(-1.0, -2.35, 4.7), 0.78, 0.66)),
        Box::new(l.cone(v(1.45, -0.4, 1.1), v(2.05, -2.3, 0.85), 1.05, 0.8)),
        Box::new(l.cone(v(-1.45, -0.4, 1.1), v(-2.05, -2.3, 0.85), 1.05, 0.8)),
    ];
    let u = Union(body, 0.35);
    let (n1, n2) = (Noise3::new(0.42, 21), Noise3::new(1.0, 22));
    let amp = cfg.pick(0.17, 0.06);
    let (lo, hi) = u.bbox();
    let fur = {
        move |p: V3| {
            let V3([x, y, z]) = l.r.inv(p - l.c);
            let keep = (((x * x + (y + 1.9).powi(2) + (z - 5.5).powi(2)).sqrt() - 0.9) / 0.5).clamp(0.1, 1.0); // smooth muzzle
            let w = 0.7 * n2.at(v(x, y, z * 0.6));
            u.at(p) - amp * keep * n1.at(v(x + w, y + w, z * 0.33))
        }
    };
    let mut ops = vec![add(Func(fur, lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.0)];
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 1.2, -0.15, 7.15), 0.66), 0.12));
        ops.push(sub(l.ball(v(s * 1.22, -0.72, 7.25), v(0.32, 0.3, 0.36)), 0.08));
        ops.push(add(l.sphere(v(s * 0.62, -1.62, 6.25), 0.24), 0.02));
        ops.push(add(l.cone(v(s * 0.35, -1.65, 6.6), v(s * 0.95, -1.4, 6.62), 0.2, 0.16), 0.1));
        ops.push(add(l.ball(v(s * 2.1, -2.75, 1.0), v(0.8, 0.5, 1.0)), 0.15));
        ops.push(add(l.ball(v(s * 2.1, -3.15, 0.75), v(0.45, 0.22, 0.38)), 0.05));
        for t in cfg.choose(vec![-0.45, 0.0, 0.45], vec![]).into_iter() {
            // toe pads on the soles
            ops.push(add(l.sphere(v(s * 2.1 + t, -3.12, 1.5 - t.abs() * 0.35), cfg.pick(0.27, 0.34)), cfg.pick(0.1, 0.25)));
        }
    }
    ops.push(add(l.ball(v(0.0, -2.5, 5.85), v(0.36, 0.27, 0.27)), 0.04));
    ops.push(sub(l.cone(v(-0.45, -2.38, 5.3), v(0.45, -2.38, 5.3), 0.1, 0.1), 0.05));
    ops.push(add(l.ball(v(-0.42, -2.5, 5.05), v(0.34, 0.45, 0.3)), 0.06)); // nose, mouth, tongue on the paw
    for k in [-0.4, 0.0, 0.4] {
        ops.push(add(l.sphere(v(-0.85 + k * 0.6, -2.75, 4.75 + k * 0.5), cfg.pick(0.31, 0.4)), cfg.pick(0.1, 0.25)));
    }
    // honey jar
    let jar = Pchip::new(vec![0.0, 0.5, 1.4, 2.1, 2.5], vec![0.95, 1.25, 1.35, 1.0, 1.08]);
    let j = Local { c: l.p(v(0.55, -3.1, 0.0)), r: l.r, s: 1.0 };
    let pot = move |p: V3| {
        let V3([x, y, z]) = j.r.inv(p - j.c);
        smax((x.hypot(y) - jar.at(z.clamp(0.0, 2.5))) * 0.85, (z - 2.5).max(-0.4 - z), 0.12)
    };
    ops.push(add(Func(pot, j.c - v(1.6, 1.6, 0.4), j.c + v(1.6, 1.6, 2.7)), 0.04));
    ops.push(add(Ring(j.p(v(0.0, 0.0, 2.45)), UP, 1.02, cfg.pick(0.27, 0.36)), 0.05));
    ops.push(add(l.ball(v(0.62, -2.75, 2.75), v(0.66, 0.7, 0.5)), 0.12));
    for (a, z) in [(-1.9_f64, 1.2), (-0.7, 1.6)] {
        let o = v(a.cos(), a.sin(), 0.0);
        ops.push(add(j.cone(o * 1.05 + v(0.0, 0.0, 2.45), o * 1.32 + v(0.0, 0.0, z), 0.32, 0.42), 0.1));
    }
    ops
}

fn ground(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(3.4, seed), Noise2::new(0.8, seed + 1));
    let mut pits: Vec<(Vec<f64>, Vec<f64>, Vec<f64>, f64, f64)> = Vec::new();
    for ((x, y), mut a) in PRINTS.iter().copied() {
        a = a.to_radians();
        let (fw, sd) = (vec![-a.sin(), a.cos()], vec![a.cos(), a.sin()]);
        let c = vec![x, y];
        pits.push((c.clone(), fw.clone(), sd.clone(), 0.9, 0.62));
        for t in [-0.85_f64, -0.3, 0.3, 0.85] {
            let q = c
                .iter()
                .copied()
                .zip(fw.iter().copied())
                .zip(sd.iter().copied())
                .map(|((w, q), b)| w + q * (1.4 - 0.45 * t.abs()) + b * t)
                .collect::<Vec<_>>();
            pits.push((
                q.iter().copied().zip(fw.iter().copied()).map(|(w, b)| w - b * cfg.pick(0.0, 0.25)).collect::<Vec<_>>(),
                fw.clone(),
                sd.clone(),
                cfg.pick(0.23, 0.3),
                0.33,
            ));
        }
    }
    let fnfn = {
        let cfg = *cfg;
        let pits = pits.clone();
        move |p: V3| {
            let (x, y) = (p[0], p[1]);
            let r = x.hypot(y);
            let mut bare: f64 = 9.0;
            let mut h: f64 = 0.0;
            for (c, fw, sd, a, b) in pits.iter() {
                let (u, vv) = ((x - c[0]) * sd[0] + (y - c[1]) * sd[1], (x - c[0]) * fw[0] + (y - c[1]) * fw[1]);
                let e = ((u / a).powi(2) + (vv / b).powi(2)).sqrt();
                h = h - cfg.pick(0.4, 0.35) * ((1.15 - e) / cfg.pick(0.4, 0.6)).clamp(0.0, 1.0);
                if *a > 0.5 {
                    bare = bare.min(u.hypot(vv - 0.4));
                }
            }
            let rough = ((bare - 1.4) / 0.8).clamp(0.15, 1.0);
            let top = H + TURF + 0.08 * n1.at(x, y) + 0.13 * rough * n2.at(x, y) + h;
            let top = top - 0.55 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
            (0.75 * (p[2] - top)).max(r - r_top - 1.0)
        }
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.2)), 0.0)]
}

/// Clover: three-leaved sprigs in the turf and round flower heads on stems.
fn clover_ops(cfg: &Cfg, seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mut rng = Rng::new(seed);
    for (x, y, h) in [
        (3.2, 5.6, 1.1),
        (5.4, 6.4, 1.3),
        (4.4, 8.2, 0.9),
        (1.2, 8.0, 1.2),
        (7.6, 4.2, 1.0),
        (9.3, 2.2, 1.2),
        (-0.8, 5.9, 0.8),
        (-1.6, 9.4, 1.0),
        (6.4, 7.1, 0.8),
        (-3.6, -5.2, 0.8),
    ] {
        let p = at(x, y, TURF + 0.18 + 0.12 * h);
        let a0 = rng.uniform(0.0, 6.0);
        ops.push(add(Cone(at(x, y, -0.2), p - UP * 0.2, 0.55, 0.5), 0.1));
        for i in 0..3 {
            let a = a0 + i as f64 * 2.0 * PI / 3.0;
            let o = v(a.cos(), a.sin(), 0.0);
            for s in [-1.0, 1.0] {
                // heart-shaped leaflet from two lobes
                let b = a + s * 0.42;
                let q = p + v(b.cos(), b.sin(), 0.0) * 0.95;
                ops.push(add(Ellipsoid(q - UP * 0.1, v(0.78, 0.5, 0.4), rot(0.0, 0.0, b.to_degrees())), cfg.pick(0.05, 0.15)));
            }
            if !cfg.fdm {
                ops.push(sub(Cone(p + o * 0.3 + UP * 0.33, p + o * 1.6 + UP * 0.28, 0.1, 0.1), 0.04));
            }
        }
    }
    let r = cfg.pick(0.45, 0.58);
    for (x, y, h, lx) in
        [(4.2, 6.9, 4.0, 0.5), (6.6, 5.6, 3.1, 0.4), (2.2, 7.0, 3.0, -0.6), (8.9, 3.6, 2.8, 0.3), (-0.2, 9.0, 3.4, -0.4)]
    {
        let t = at(x + lx, y + 0.2, h);
        ops.push(add(
            Tube::new(&undead::spline(&[at(x, y, -0.2), at(x + 0.1 * lx, y, h * 0.5), t], 5), &vec![r; 11], false),
            0.12,
        ));
        ops.push(add(Ellipsoid(t, v(0.95, 0.95, 0.85), M3::ID), 0.1));
        let (nf, rf) = (cfg.choose(34, 16) as f64, cfg.pick(0.27, 0.42));
        for i in 0..nf as usize {
            // florets
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / nf;
            let n = v((1.0 - z * z).sqrt() * (2.4 * i as f64).cos(), (1.0 - z * z).sqrt() * (2.4 * i as f64).sin(), z);
            ops.push(add(Sphere(t + n * cfg.pick(0.8, 0.68) + UP * 0.03, rf), 0.05));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1760;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 23.0), cfg.vox(0.115));
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    arms(cfg, &mut st, &mut f);
    veil(cfg, &mut f)?;
    head(cfg, &mut st, &mut f)?;
    comb(cfg, &mut st, &mut f)?;
    smoker(cfg, &mut st, &mut f)?;
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m = f.to_solid()?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = ground(cfg, r_top, seed);
            all.extend(clover_ops(cfg, seed));
            all.extend(lid_ops(cfg));
            all.extend(hive_ops(cfg));
            all.extend(cub_ops(cfg));
            all
        },
        cfg.vox(0.115),
        0.6,
    );
    hive_bees(cfg, &mut g)?;
    bees_on(cfg, &mut g, &[(CUB.p(v(0.0, -0.4, 6.0)), CUB.r * v(0.15, -0.35, 1.0).unit(), CUB.r * v(0.3, -1.0, 0.0), 0.95)])?;
    g.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    g.fill_voids();
    let base = bevel_base(DIAM, cfg);
    let out = base.union(&g.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
