//! Rice Farmer (#1814), Medium NPC, 25 mm base: an old woman straightening a sore back in the paddy, and the frog on her hat.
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
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::townsfolk;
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
/// water level above the base top
const WATER: f64 = 0.55;
const HS: f64 = 1.05;
const HEAD_C: V3 = v(-0.35, 0.65, 23.0);
const HEAD_R: M3 = M3([
    v(0.9649803447637393, 0.2405966221428671, 0.10452846326765347),
    v(-0.20169769154635686, 0.9352918326962995, -0.29077006193290933),
    v(-0.16772291269986167, 0.2595042448690188, 0.951066018450052),
]);
const FIST_BACK: V3 = v(-1.5, 2.45, 14.5);
const FIST_RICE: V3 = v(5.7, -3.7, 16.2);
const RICE_AX: V3 = v(0.21161673664254227, -0.17314096634389822, 0.9618942574661012);
const ROBE: [[f64; 5]; 9] = [
    [3.9, 3.75, 3.0, 0.0, 0.2],
    [6.5, 3.4, 2.9, 0.0, -0.4],
    [9.2, 3.1, 2.7, -0.05, -1.1],
    [11.0, 2.65, 2.2, -0.1, -1.0],
    [12.5, 2.65, 2.1, -0.2, -0.3],
    [14.4, 2.8, 2.05, -0.3, 0.75],
    [15.8, 2.5, 1.75, -0.4, 1.3],
    [16.9, 1.5, 1.4, -0.42, 1.35],
    [17.8, 1.05, 1.1, -0.42, 1.15],
];
const SHINS: ((f64, f64), (f64, f64)) = ((-2.15, 0.9), (2.0, -0.9));
static ROBE_C: LazyLock<Vec<Pchip>> = LazyLock::new(|| {
    [3, 4]
        .into_iter()
        .map(|i| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[i]).collect::<Vec<_>>()))
        .collect::<Vec<_>>()
});
const HR: f64 = 4.75;
const HH: f64 = 3.3;
const ROWS: [(f64, f64); 13] = [
    (-7.0, -6.0),
    (-4.0, -6.9),
    (-0.8, -7.4),
    (2.5, -7.7),
    (5.6, -6.7),
    (-8.6, -2.4),
    (-5.4, -3.0),
    (5.4, -3.2),
    (8.6, -2.6),
    (-8.7, 1.3),
    (-5.7, 1.0),
    (5.8, 0.8),
    (8.9, 1.0),
];
/// What later parts need to know of earlier ones.
struct State {
    crown: f64,
    hat: Local,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for ((x, y), hip, knee) in [SHINS.0, SHINS.1]
        .into_iter()
        .zip([at(-1.4, -0.4, 7.4), at(1.4, -0.7, 7.4)])
        .zip([at(-1.95, -0.9, 5.0), at(1.85, -2.1, 5.0)])
        .map(|((a, b), c)| (a, b, c))
    {
        let ankle = at(x, y, 0.4);
        let sh = (ankle - knee).unit();
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 1.75, 1.2)),
                    Box::new(Sphere(knee, 1.22)),
                    Box::new(Cone(knee, ankle, 1.05, 0.74)),
                    Box::new(Ellipsoid(knee + sh * 1.7 + v(0.0, 0.45, 0.0), v(1.05, 1.05, 1.6), place::frame(sh, UP))),
                ],
                0.4,
            ),
            0.3,
        );
        if !cfg.fdm {
            f.add(Ellipsoid(knee + v(0.0, -0.95, 0.05), v(0.62, 0.35, 0.6), M3::ID), 0.25);
        }
        for t in cfg.choose(vec![2.3, 2.95, 3.6], vec![2.5, 3.5]).into_iter() {
            // cloth wrapped round the shin
            f.add(
                Ring(
                    knee + sh * t + v(0.0, 0.14, 0.0),
                    (sh + v(0.18, 0.0, 0.0) * (if t < 3.0 { 1.0 } else { -1.0 })).unit(),
                    0.98 - 0.1 * (t - 2.0),
                    cfg.pick(0.32, 0.42),
                ),
                0.12,
            );
        }
    }
}

struct Robe {
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
}

impl Robe {
    fn new() -> Robe {
        let f_ = (1..5)
            .map(|i| Pchip::new(ROBE.iter().map(|r| r[0]).collect::<Vec<_>>(), ROBE.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Robe { f: f_, lo: at(-4.9, -4.9, 2.6), hi: at(4.9, 4.9, 18.2) }
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(ROBE[0][0], ROBE[ROBE.len() - 1][0]);
        let [rx, ry, cx, cy]: [f64; 4] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        let low = ((10.2 - z) / 3.5).clamp(0.0, 1.0);
        let rc = rc + near * low * (0.26 * (8.0 * th + 0.8 * (2.0 * th).sin()).cos() + 0.1 * (3.0 * th + 1.0).cos());
        let hem = 4.0 + 0.9 * (-((th - 0.5) / 0.5).powi(2)).exp() + 0.12 * (5.0 * th).sin();
        let rc = rc + 0.13 * (1.0 - (z - hem - 0.35).abs() / 0.3).clamp(0.0, 1.0) * near;
        let lap = if z < 10.2 { 0.32 - 0.03 * (10.2 - z) } else { 9.0 }; // front edge of the lapped skirt
        let rc = rc + near * 0.2 * ((lap - th) / 0.1).clamp(0.0, 1.0) * ((th + 0.9) / 0.9).clamp(0.0, 1.0) * f64::from(z < 10.2);
        smax(0.82 * (r - rc), (0.8 * (hem + H - p[2])).max(p[2] - H - ROBE[ROBE.len() - 1][0]), 0.25)
    }
}

fn on_robe(f: &Field, deg: f64, z: f64, dz: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(at(ROBE_C[0].at(z), ROBE_C[1].at(z), z), v(a.sin(), -a.cos(), dz), 4.4).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Robe::new(), 0.1);
    f.add(Ellipsoid(at(0.0, -1.8, 9.3), v(2.1, 1.9, 1.5), M3::ID), 0.6); // belly pushed forward
    for (a0, z0, a1, z1, r) in [
        (-70.0, 12.3, -15.0, 13.3, 0.3),
        (70.0, 12.2, 20.0, 13.6, 0.3),
        (-30.0, 9.9, 15.0, 8.2, 0.26),
        (120.0, 9.6, 165.0, 8.4, 0.28),
        (-110.0, 9.7, -160.0, 8.0, 0.28),
    ] {
        let tt = linspace(0.0, 1.0, 11).collect::<Vec<_>>();
        let aa = tt.iter().copied().map(|t| (a0 + (a1 - a0) * t).to_radians()).collect::<Vec<_>>();
        let zz = tt.iter().copied().map(|t| z0 + (z1 - z0) * t).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &zz.iter().copied().map(|z| at(ROBE_C[0].at(z), ROBE_C[1].at(z), z)).collect::<Vec<_>>(),
            &aa.iter().copied().map(|a| v(a.sin(), -a.cos(), 0.0)).collect::<Vec<_>>(),
            r,
            r * 0.5,
            0.2,
            true,
            0.0,
            4.4,
            1.6,
        );
    }
    // crossed collar, her left side over the right
    for (sg, a1) in [(-1.0, 20.0), (1.0, -26.0)] {
        let mut p: Vec<V3> = Vec::new();
        for (z, a) in linspace(17.0, 11.6, 10).zip(linspace(sg * 62.0, a1, 10)) {
            let (q, n) = on_robe(f, a, z, 0.0)?;
            p.push(q - n * 0.12);
        }
        let qq = undead::spline(&p, 4);
        f.add(Tube::new(&qq, &vec![cfg.pick(0.5, 0.62); qq.len()], false), 0.05);
    }
    // sash of three turns, knotted at the front, ends hanging
    for z in cfg.choose(vec![10.35, 10.95, 11.5], vec![10.4, 11.4]).into_iter() {
        let p = {
            let mut list = Vec::new();
            for a in linspace(0.0, 360.0, 49) {
                list.push(on_robe(f, a, z, 0.0)?.0);
            }
            list
        };
        f.add(Tube::new(&p, &vec![cfg.pick(0.42, 0.58); p.len()], false), 0.06);
    }
    let (q, n) = on_robe(f, 24.0, 10.9, 0.0)?;
    f.add(Ellipsoid(q + n * 0.15, v(0.85, 0.7, 0.75), M3::ID), 0.08);
    for (s, ln) in [(-1.0, 2.7), (1.0, 3.3)] {
        let (e, m) = on_robe(f, 24.0 + s * 9.0, 10.9 - ln, 0.0)?;
        let (mid, _) = on_robe(f, 24.0 + s * 7.0, 10.9 - ln * 0.5, 0.0)?;
        f.add(
            Tube::new(
                &undead::spline(&[q + n * 0.3, mid + n * 0.12, e + m * 0.05], 5),
                &linspace(0.42, 0.55, 11).map(|t| t + cfg.pick(0.0, 0.1)).collect::<Vec<_>>(),
                false,
            ),
            0.07,
        );
    }
    Ok(())
}

/// Sickle pushed through the back of the sash on her left: handle up, blade hanging behind her.
fn sickle(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let (q, n) = on_robe(f, 140.0, 9.7, 0.0)?;
    let u = UP.cross(n).unit();
    let up = (-UP + n * UP.dot(n) + u * 0.12).unit();
    let l = Local { c: q + n * 0.25, r: M3([n.cross(up).unit(), n, up]), s: 1.0 };
    f.add(l.cone(v(0.0, 0.1, -2.9), v(0.0, 0.0, 1.0), 0.5, 0.45), 0.06);
    f.add(l.sphere(v(0.0, 0.1, -3.0), 0.58), 0.08);
    f.add(Ring(l.p(v(0.0, 0.0, 0.85)), l.r.0[2].unit(), 0.42, 0.24), 0.04);
    let (r0, half) = (1.75, cfg.pick(0.34, 0.56));
    let blade = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = l.r.inv(p - l.c);
            let (x, z) = (x - r0 + 0.1, z - 1.3);
            let (a, r) = (z.atan2(-x), x.hypot(z));
            let t = (a / 2.5).clamp(0.0, 1.0);
            let w = cfg.pick(0.62, 0.72) * (1.0 - 0.55 * t.powi(2));
            smax(smax((r - r0).abs() - w, (y - 0.3).abs() - half, 0.12), (-a - 0.25).max(a - 2.5) * 1.6, 0.1) * 0.85
        }
    };
    f.add(Func(blade, l.c - V3::splat(5.6), l.c + V3::splat(5.6)), 0.04);
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for (sx, s, hand, l1, l2, pole, ax) in [
        (-1.0, at(-2.9, 1.2, 15.6), FIST_BACK, 4.0, 3.9, v(-1.0, 0.55, 0.0), v(0.45, 0.1, 1.0).unit()),
        (1.0, at(2.2, 1.05, 15.6), FIST_RICE, 4.1, 4.2, v(0.7, 0.8, -1.0), RICE_AX),
    ] {
        let (e, ww) = place::two_bone(s, hand, l1, l2, pole);
        let (d, b) = ((ww - e).unit(), (e - s).unit());
        let w = hand - d * 1.15;
        let inn = ((s - e).unit() + d).unit();
        f.add(Union(vec![Box::new(Sphere(s, 1.4)), Box::new(Cone(s, s + (e - s) * 0.9, 1.35, 1.45))], 0.3), 0.4);
        f.add(
            Union(
                vec![
                    Box::new(Cone(s + (e - s) * 0.6, e, 0.95, 0.88)),
                    Box::new(Cone(e, w, 0.9, 0.58)),
                    Box::new(Ellipsoid(e + d * 1.2, v(0.98, 0.95, 1.4), place::frame(d, UP))),
                ],
                0.25,
            ),
            0.12,
        );
        f.add(Cone(w, hand - d * 0.3, 0.6, 0.66), 0.15);
        f.add(Ring(s + (e - s) * 0.93, b.unit(), 1.2, cfg.pick(0.38, 0.5)), 0.1); // sleeve hem
        let u = b.cross(inn).unit();
        for (t0, r) in [(1.7, 0.3), (2.6, 0.28)] {
            for s0 in [-1.0, 1.0] {
                let aa = linspace(-0.2, 1.3, 9).collect::<Vec<_>>();
                townsfolk::fold_path(
                    f,
                    &aa.iter().copied().map(|a| s + b * (t0 + 0.5 * a)).collect::<Vec<_>>(),
                    &aa.iter().copied().map(|a| inn * a.cos() + u * s0 * a.sin()).collect::<Vec<_>>(),
                    r,
                    r * 0.5,
                    0.2,
                    true,
                    0.0,
                    2.6,
                    1.6,
                );
            }
        }
        f.apply_ops(&human::grip_ops(
            cfg,
            hand,
            ax,
            (w - hand).unit(),
            if sx < 0.0 { 0.5 } else { 0.72 },
            1.12,
            1.0,
            245.0,
            true,
        ));
        f.add(Cone(hand - ax * 0.8, hand + ax * 0.8, 0.55, 0.55), 0.1);
    }
}

/// One tier of straw hung from the shoulders, open at the front. Hollow underneath: the underside climbs toward the body.
struct Cape {
    zt: f64,
    zb: f64,
    gap: f64,
    rr: Pchip,
    n: f64,
    hem: Vec<f64>,
    dep: Vec<f64>,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Cape {
    fn new(cfg: &Cfg, zt: f64, zb: f64, r0: f64, r1: f64, gap: f64, seed: u64) -> Cape {
        let zt_ = zt;
        let zb_ = zb;
        let gap_ = gap;
        let rr_ = Pchip::new(vec![0.0, 0.25, 0.6, 1.0], vec![r0, r0 + 0.5 * (r1 - r0), r0 + 0.85 * (r1 - r0), r1]);
        let n_ = cfg.choose(34, 19) as f64;
        let mut rng = Rng::new(seed);
        let k = n_ + 1.0;
        let hem_ = rng.uniforms(-0.6, 0.6, k as usize);
        let dep_ = rng.uniforms(-0.12, 0.14, k as usize);
        Cape {
            zt: zt_,
            zb: zb_,
            gap: gap_,
            rr: rr_,
            n: n_,
            hem: hem_,
            dep: dep_,
            lo: at(-0.4 - r1 - 1.5, 1.25 - r1 - 1.5, zb - 1.3),
            hi: at(-0.4 + r1 + 1.5, 1.25 + r1 + 1.5, zt + 0.3),
            cfg: *cfg,
        }
    }
}

impl Prim for Cape {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = p[2] - H;
        let (x, y) = ((p[0] + 0.4) / 1.1, p[1] - 1.25);
        let (a, r) = (x.atan2(-y), x.hypot(y));
        let drop = ((self.zt - z) / (self.zt - self.zb)).clamp(0.0, 1.0);
        let rr = self.rr.at(drop);
        let u = (a / (2.0 * PI) + 0.5) * self.n + 0.3 * (1.4 * z + 3.0 * a).sin() * drop;
        let i = u.floor().clamp(0.0, self.n);
        let s = (PI * u).sin().abs();
        let d =
            0.7 * (r - rr - self.cfg.pick(0.34, 0.38) * (s.powf(0.7) - 0.6) * (0.35 + 0.65 * drop) - self.dep[i as usize] * drop);
        let inner = (rr - self.cfg.pick(0.95, 1.2) - r).max(0.0);
        let hem = self.zb + self.hem[i as usize] * self.cfg.pick(0.9, 0.5) + 0.4 * (1.0 - s) + 1.1 * inner - z;
        let front = (self.gap * (0.55 + 0.6 * drop) - a.abs()) * r.max(0.6);
        smax(smax(d, (0.65 * hem).max(z - self.zt), 0.12), 0.9 * front, 0.2)
    }
}

fn cape(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Cape::new(cfg, 16.7, 13.0, 1.7, 4.75, 0.72, 4), 0.05);
    f.add(Cape::new(cfg, 17.3, 14.9, 1.55, 4.3, 0.62, 9), 0.03);
    // plaited straw collar tied at the throat
    let r = cfg.pick(0.44, 0.6);
    let p = linspace(0.0, 2.0 * PI, 33)
        .map(|a| at(-0.42 + 1.75 * a.sin(), 1.3 - 1.65 * a.cos(), 17.05 - 0.75 * a.cos().powi(3) * f64::from(a.cos() > 0.0)))
        .collect::<Vec<_>>();
    f.add(Tube::new(&p, &vec![r; p.len()], false), 0.06);
    if !cfg.fdm {
        f.apply_ops(&parts::rope(&p, r));
    }
    let k = p[0];
    f.add(Sphere(k + v(0.0, -0.15, 0.0), 0.62), 0.08);
    for s in [-1.0, 1.0] {
        let (q, n) = on_robe(f, s * 13.0 + 2.0, 14.3, 0.0)?;
        f.add(
            Tube::new(
                &undead::spline(&[k + v(0.0, -0.2, 0.0), k + v(s * 0.45, -0.35, -0.8), q + n * 0.1], 5),
                &vec![r * 0.9; 11],
                false,
            ),
            0.06,
        );
    }
    Ok(())
}

fn head(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(-0.42, 1.2, 17.0), l.p(v(0.0, 0.4, -1.2)), 1.15, 1.1), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.95, 1.0, false);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.ball(v(0.0, -1.75, 0.75), v(1.25, 0.5, 0.6)), 0.25); // smooth brow over the scowl of the stock head
    f.sub(l.ball(v(0.0, -2.35, -1.5), v(0.42, 0.55, 0.36)), 0.08); // a long "oof"
    f.add(l.ball(v(0.0, -2.12, -1.95), v(0.5, 0.26, 0.2)), 0.1);
    for sx in [-1.0, 1.0] {
        // apple cheeks, brows raised in the middle
        f.add(l.ball(v(sx * 1.02, -1.62, -0.72), v(0.66, 0.56, 0.55)), 0.25);
        f.add(l.ball(v(sx * 1.0, -0.95, -1.6), v(0.6, 0.8, 0.6)), 0.3);
        if !fd {
            for i in 0..3 {
                // crow's feet
                f.sub(l.cone(v(sx * 1.36, -1.7, 0.08), v(sx * 1.75, -1.2, 0.36 - 0.32 * i as f64), 0.1, 0.07), 0.05);
            }
            let qq = undead::spline(
                &[l.p(v(sx * 0.42, -2.5, -0.85)), l.p(v(sx * 0.75, -2.3, -1.2)), l.p(v(sx * 0.78, -2.05, -1.8))],
                4,
            );
            f.sub(Tube::new(&qq, &vec![0.12; qq.len()], false), 0.08);
            f.sub(l.cone(v(sx * 0.1, -2.28, 1.02), v(sx * 0.8, -2.1, 0.98), 0.09, 0.09), 0.06);
        }
        let qq =
            undead::spline(&[l.p(v(sx * 0.24, -2.24, 0.78)), l.p(v(sx * 0.75, -2.16, 0.66)), l.p(v(sx * 1.3, -1.78, 0.3))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.22), cfg.r_feature(0.17), qq.len()).collect::<Vec<_>>(), false), 0.08);
    }
    // kerchief: over the skull and cheeks, knotted under the chin
    let k = Union(
        vec![Box::new(l.ball(v(0.0, 0.35, 0.55), v(2.25, 2.4, 2.15))), Box::new(l.ball(v(0.0, 0.35, -1.0), v(2.0, 1.95, 1.7)))],
        0.4,
    );
    let cut = l.ball(v(0.0, -2.6, -0.45), v(1.55, 1.9, 1.95));
    let (lo, hi) = k.bbox();
    let scarf = {
        move |p: V3| smax(k.at(p), -cut.at(p), 0.2)
    };
    f.add(Func(scarf, lo, hi), 0.05);
    let mut p: Vec<V3> = Vec::new();
    for t in linspace(-0.1 * PI, 1.1 * PI, 25) {
        // rolled edge
        let q = f
            .surface_point(l.p(v(1.68 * t.cos(), 0.4, -0.45 - 0.0 + 2.0 * t.sin())), l.r * v(0.0, -1.0, 0.0), 3.8)
            .ok_or("no surface here")?;
        p.push(q);
    }
    f.add(Tube::new(&p, &vec![cfg.r_feature(0.33); p.len()], false), 0.12);
    for sx in [-1.0, 1.0] {
        let qq = undead::spline(&[l.p(v(sx * 1.72, -0.75, -1.0)), l.p(v(sx * 1.3, -1.35, -2.0)), l.p(v(0.0, -1.75, -2.75))], 5);
        f.add(Tube::new(&qq, &linspace(0.42, 0.48, qq.len()).collect::<Vec<_>>(), false), 0.12);
        f.add(l.ell(v(sx * 0.75, -1.95, -3.0), v(0.78, cfg.pick(0.36, 0.52), 0.42), rot(0.0, sx * 28.0, 0.0)), 0.08);
    }
    f.add(l.sphere(v(0.0, -1.95, -2.75), 0.45), 0.06);
    Ok(())
}

/// Conical hat of split bamboo: hoops and radial staves over a hollow shell, pushed back on the head.
fn hat(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let k = Local { c: HEAD_C + HEAD_R * v(0.0, 0.5, 0.95) * HS, r: HEAD_R * rot(-9.0, 2.0, 0.0), s: 1.0 };
    st.hat = k;
    let t = cfg.pick(0.36, 0.55);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = k.r.inv(p - k.c);
            let (r, a) = (x.hypot(y), y.atan2(x));
            let zc = HH * (1.0 - (r * r + 0.12).sqrt() / HR) - 0.25 * (PI * (r / HR).clamp(0.0, 1.0)).sin();
            let mut relief: f64 = 0.0;
            if !cfg.fdm {
                relief = 0.1 * (28.0 * a).cos() * ((r - 1.7) / 1.2).clamp(0.0, 1.0)
                    + 0.06 * (14.0 * a).cos() * ((r - 0.5) / 0.6).clamp(0.0, 1.0) * ((2.6 - r) / 1.0).clamp(0.0, 1.0);
            }
            let up = (z - zc) * 0.8;
            smax((up - t - relief).max(-up - t), r - HR, 0.2) * 0.9
        }
    };
    f.add(Func(fnfn, k.c - V3::splat(5.6), k.c + V3::splat(5.6)), 0.08);
    f.add(k.cone(v(0.0, 0.0, 0.6), v(0.0, 0.0, HH - 0.7), 1.9, 0.7), 0.1); // padding ring and peak, solid
    f.add(Ring(k.c + k.r.0[2] * (HH * (1.0 - (HR - 0.15) / HR)), k.r.0[2].unit(), HR - 0.2, cfg.pick(0.42, 0.56)), 0.06);
    for r in cfg.choose(vec![1.35, 2.45, 3.55], vec![2.6]).into_iter() {
        let zc = HH * (1.0 - r / HR) - 0.25 * (PI * r / HR).sin();
        f.add(Ring(k.p(v(0.0, 0.0, zc + t * 1.1)), k.r.0[2].unit(), r, cfg.pick(0.22, 0.4)), 0.08);
    }
    let top = k.p(v(0.0, 0.0, HH + 0.05));
    f.add(Sphere(top, 0.52), 0.15);
    st.crown = top[2] + 0.52 - H;
}

/// Frog in a crouch, looking along -y and down. L: frame with the belly at z = 0.
fn frog_ops(cfg: &Cfg, l: Local) -> Vec<Op> {
    let e = cfg.pick(0.0, 0.14);
    let mut ops = vec![
        add(l.ell(v(0.0, 0.45, 0.8), v(0.98, 1.35, 0.78), rot(-14.0, 0.0, 0.0)), 0.1),
        add(l.ell(v(0.0, -0.75, 1.0), v(0.98, 0.95, 0.62), rot(10.0, 0.0, 0.0)), 0.25),
    ];
    if !cfg.fdm {
        let q = linspace(-1.35, 1.35, 13)
            .map(|a| l.p(v(0.98 * a.sin(), -0.72 - 0.97 * a.cos(), 0.86 + 0.1 * a.sin().abs())))
            .collect::<Vec<_>>();
        ops.push(sub(Tube::new(&q, &vec![0.12; 13], false), 0.05)); // wide mouth
    }
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 0.62, -0.62, 1.55), 0.43), 0.06));
        ops.push(add(l.cone(v(s * 0.75, 1.15, 0.7), v(s * 1.35, 0.05, 0.75), 0.6, 0.48), 0.12));
        ops.push(add(l.cone(v(s * 1.35, 0.05, 0.75), v(s * 1.3, 1.2, 0.2), 0.42, 0.34 + e), 0.06));
        ops.push(add(l.cone(v(s * 1.3, 1.2, 0.15), v(s * 1.75, 0.35, 0.05), 0.34 + e, 0.32 + e), 0.06));
        ops.push(add(l.cone(v(s * 0.75, -0.55, 0.65), v(s * 1.12, -0.7, 0.1), 0.38 + e, 0.32 + e), 0.1));
        if !cfg.fdm {
            ops.push(sub(l.cone(v(s * 0.92, -0.95, 1.6), v(s * 1.0, -0.5, 1.62), 0.1, 0.1), 0.03));
            for o in [-0.42_f64, 0.0, 0.42] {
                ops.push(add(l.cone(v(s * 1.12, -0.7, 0.08), v(s * 1.12 + o, -1.3 + 0.35 * o.abs(), 0.02), 0.27, 0.3), 0.05));
            }
            ops.push(add(l.sphere(v(s * 0.35, 0.5 + 0.3 * s, 1.5), 0.2), 0.08));
            ops.push(add(l.sphere(v(s * 0.55, 1.1 - 0.2 * s, 1.15), 0.2), 0.08)); // warts
        }
    }
    ops
}

fn hat_frog(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let a = 12.0_f64.to_radians(); // a little to her left of the middle of the brim
    let out = st.hat.r * v(a.sin(), -a.cos(), 0.0);
    let slope = (out * HR - st.hat.r.0[2] * HH).unit();
    let nrm = (st.hat.r.0[2] * HR + out * HH).unit();
    let r: f64 = 3.75;
    let q = st.hat.c + out * r + st.hat.r.0[2] * (HH * (1.0 - r / HR) - 0.1) + nrm * cfg.pick(0.35, 0.5);
    f.apply_ops(&frog_ops(cfg, Local { c: q, r: M3([(-slope).cross(nrm), -slope, nrm]), s: 1.12 }));
}

/// Flat leaf along the points P: an elliptical section, half-width w and half-thickness t at each point.
struct Leaf {
    p: Vec<V3>,
    w: Vec<f64>,
    t: f64,
    side: V3,
    lo: V3,
    hi: V3,
}

impl Leaf {
    fn new(p: &[V3], w: &[f64], t: f64, side: V3) -> Leaf {
        let p_ = p.to_vec();
        let w_ = w.to_vec();
        let t_ = t;
        let side_ = side;
        let m = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Leaf {
            w: w_,
            t: t_,
            side: side_,
            lo: p_.iter().copied().reduce(V3::min).expect("points") - V3::splat(m),
            hi: p_.iter().copied().reduce(V3::max).expect("points") + V3::splat(m),
            p: p_,
        }
    }
}

impl Prim for Leaf {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let mut best: f64 = 99.0;
        for (a, b, wa, wb) in self.p[..self.p.len() - 1]
            .iter()
            .copied()
            .zip(self.p[1..].iter().copied())
            .zip(self.w[..self.w.len() - 1].iter().copied())
            .zip(self.w[1..].iter().copied())
            .map(|(((a, b), c), d)| (a, b, c, d))
        {
            let ab = b - a;
            let u = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / ab.dot(ab)).clamp(0.0, 1.0);
            let q = v(p[0] - a[0] - ab[0] * u, p[1] - a[1] - ab[1] * u, p[2] - a[2] - ab[2] * u);
            let lat = q.0.into_iter().zip(self.side.0.into_iter()).map(|(c, k)| c * k).sum::<f64>();
            let r2 = q.0.into_iter().map(|c| c * c).sum::<f64>() - lat.powi(2);
            best = best.min((r2.max(0.0) + (lat * self.t / (wa + (wb - wa) * u)).powi(2)).sqrt() - self.t);
        }
        best
    }
}

/// One rice leaf from p along d, its tip falling over in the direction bend.
fn blade_ops(cfg: &Cfg, p: V3, d: V3, ln: f64, bend: V3, r0: f64) -> Op {
    let (d, bend) = (d.unit(), bend);
    let pp = undead::spline(
        &[p, p + d * ln * 0.55 + bend * 0.03 * ln, p + d * ln * 0.88 + bend * 0.14 * ln, p + d * ln * 1.05 + bend * 0.27 * ln],
        4,
    );
    let t = cfg.pick(0.32, 0.55);
    let w =
        linspace(0.0, 1.0, pp.len()).map(|w| interp(w, &[0.0, 0.4, 0.75, 1.0], &[r0, r0 * 1.6, r0 * 1.3, t])).collect::<Vec<_>>();
    let side = d.cross(bend + v(1.0, 0.3, 0.0) * 0.001);
    add(Leaf::new(&pp, &w, t, side.unit()), 0.05)
}

fn tuft_ops(cfg: &Cfg, x: f64, y: f64, h: f64, seed: u64, n: Option<usize>, z: Option<f64>) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let n = n.unwrap_or(cfg.choose(5, 3));
    let z = z.unwrap_or(WATER);
    let mut ops = vec![add(Cone(at(x, y, z - 0.7), at(x, y, z + 0.35), 0.6, 0.45), 0.1)];
    let a0 = rng.uniform(0.0, 6.28);
    for i in 0..n {
        let a = a0 + 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.3, 0.3);
        let o = v(a.cos(), a.sin(), 0.0);
        ops.push(blade_ops(
            cfg,
            at(x, y, z) + o * 0.2,
            UP + o * rng.uniform(0.18, 0.42),
            h * rng.uniform(0.85, 1.15),
            o,
            cfg.pick(0.34, 0.54),
        ));
    }
    ops
}

/// The bundle in her hand: leaves fanned above the fist, a straw tie, wet roots below.
fn seedlings(cfg: &Cfg, f: &mut Field) {
    let (ax, c) = (RICE_AX, FIST_RICE);
    let (u, vv, _) = frame(ax, UP);
    f.add(Tube::new(&[c - ax * 1.6, c, c + ax * 1.7], &[0.95, 0.72, 0.95], false), 0.08);
    let mut rng = Rng::new(1814);
    let n = cfg.choose(17, 8);
    let mut ops: Vec<Op> = Vec::new();
    for i in 0..n {
        let (a, q) = (2.4 * i as f64, ((i as f64 + 0.5) / n as f64).sqrt());
        let o = u * a.cos() + vv * a.sin();
        ops.push(blade_ops(
            cfg,
            c + ax * 1.1 + o * q * 0.6,
            ax + o * q * 0.36,
            rng.uniform(4.6, 5.8) - 0.9 * q,
            (o + v(0.2, 0.0, 0.0)).unit() * q,
            cfg.pick(0.36, 0.56),
        ));
    }
    let m = cfg.choose(9, 5);
    for i in 0..m {
        // roots
        let (a, q) = (2.4 * i as f64 + 1.0, ((i as f64 + 0.5) / m as f64).sqrt());
        let o = u * a.cos() + vv * a.sin();
        let p = c - ax * 1.3 + o * q * 0.6;
        ops.push(add(
            Tube::new(
                &undead::spline(&[p, p - ax * 0.9 + o * q * 0.35, p - ax * rng.uniform(1.4, 2.1) - UP * 0.2 + o * q * 0.3], 4),
                &linspace(cfg.pick(0.4, 0.55), cfg.r_feature(0.3), 9).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        ));
    }
    f.apply_ops(&ops);
    f.add(Ring(c + ax * 1.5, ax.unit(), 0.88, cfg.pick(0.28, 0.42)), 0.05);
}

/// Height of the mud ridge above the base top (negative far from it).
fn ridge_z(x: f64, y: f64) -> f64 {
    let s = y - 6.9 - 0.10 * x - 0.35 * (0.5 * x + 1.0).sin();
    2.3 / (1.0 + (-(s + 1.2) / 0.42).exp()) - 0.25
}

fn ground(cfg: &Cfg, r_top: f64) -> Vec<Op> {
    let (n1, n2, n3) = (Noise2::new(2.8, 14), Noise2::new(0.95, 15), Noise2::new(3.5, 16));
    let rings = {
        let mut all: Vec<V3> = [SHINS.0, SHINS.1].into_iter().map(|(x, y)| v(x, y, 1.0)).collect::<Vec<_>>();
        all.extend(ROWS.iter().copied().map(|(x, y)| v(x, y, 0.35)).collect::<Vec<_>>());
        all
    };
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y) = (p[0], p[1]);
            let r = x.hypot(y);
            let mut h = 0.05 * n3.at(x, y);
            for V3([cx, cy, s]) in rings.iter().copied() {
                let q = (x - cx).hypot(y - cy);
                h = h + 0.15 * s * (2.0 * PI * (q - 1.2 * s) / 1.25).cos() * (-q / (2.4 * s + 0.4)).exp();
            }
            let water = WATER + h;
            let mud = ridge_z(x, y) - 2.4 * ((r - r_top + 2.0) / 2.0).clamp(0.0, 1.0).powi(2)
                + 0.16 * n1.at(x, y)
                + cfg.pick(0.14, 0.07) * n2.at(x, y);
            let _top = H - smax(-water, -mud, 0.12);
            let top = if mud > water { H + mud } else { H + water };
            let top = top - 0.6 * ((r - r_top + 0.9) / 0.9).clamp(0.0, 1.0).powi(2);
            (0.6 * (p[2] - top)).max(r - r_top - 1.0)
        }
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 3.0)), 0.0)]
}

fn sandal_ops(cfg: &Cfg, x: f64, y: f64, yaw: f64) -> Vec<Op> {
    let z = ridge_z(x, y) + 0.1;
    let l = Local { c: at(x, y, z), r: rot(0.0, 0.0, yaw), s: 1.25 };
    let t = cfg.pick(0.36, 0.62);
    let mut ops = vec![add(
        Union(
            vec![Box::new(l.ball(v(0.0, -0.75, 0.0), v(0.92, 1.15, t))), Box::new(l.ball(v(0.0, 0.75, 0.0), v(0.8, 1.05, t)))],
            0.4,
        ),
        0.05,
    )];
    ops.push(add(l.cuboid(v(0.0, 0.0, -0.4), v(0.6, 1.4, 0.45), 0.1, M3::ID), 0.1));
    if !cfg.fdm {
        for yy in common::arange(-1.5, 1.6, 0.42) {
            ops.push(sub(l.cone(v(-1.2, yy, t + 0.06), v(1.2, yy, t + 0.06), 0.13, 0.13), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        ops.push(add(
            Tube::new(
                &undead::spline(
                    &[l.p(v(0.0, -1.1, t - 0.05)), l.p(v(s * 0.4, -0.6, t + 0.35)), l.p(v(s * 0.78, 0.35, t - 0.1))],
                    5,
                ),
                &vec![cfg.pick(0.3, 0.5); 11],
                false,
            ),
            0.06,
        ));
    }
    ops
}

fn dressing(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for (i, (x, y)) in ROWS.iter().copied().enumerate() {
        ops.extend(tuft_ops(cfg, x, y, 3.0, (100 + i) as u64, None, None));
    }
    ops.extend({
        let mut all: Vec<Op> = sandal_ops(cfg, 2.3, 8.3, 160.0);
        all.extend(sandal_ops(cfg, 5.0, 7.9, 178.0));
        all
    });
    let (bx, by) = (-3.4, 7.7);
    let z = ridge_z(bx, by);
    ops.extend(
        townsfolk::basket_ops(cfg, at(bx, by, z - 0.25), UP, v(1.0, 0.0, 0.0), 2.15, 1.7, 2.5, cfg.pick(0.55, 0.65), false).0,
    );
    ops.push(add(Cone(at(bx, by, z), at(bx, by, z + 1.6), 1.6, 1.7), 0.05));
    for (i, (dx, dy)) in [(-0.85, 0.2), (0.75, 0.5), (0.1, -0.8)].into_iter().enumerate() {
        ops.extend(tuft_ops(cfg, bx + dx, by + dy, 2.9, (200 + i) as u64, Some(cfg.choose(6, 3)), Some(z + 1.9)));
    }
    for (i, (x, y)) in [(-0.3, 9.6), (7.3, 6.4), (-7.1, 6.4)].into_iter().enumerate() {
        // grass on the ridge
        ops.extend(tuft_ops(cfg, x, y, 1.7, (300 + i) as u64, Some(cfg.choose(6, 4)), Some(ridge_z(x, y))));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1814;
    let mut st = State { crown: 0.0, hat: Local { c: v(0.0, 0.0, 0.0), r: M3::ID, s: 1.0 } };
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 25.5), cfg.vox(0.115));
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    arms(cfg, &mut f);
    sickle(cfg, &mut f)?;
    cape(cfg, &mut f)?;
    head(cfg, &mut f)?;
    hat(cfg, &mut st, &mut f);
    hat_frog(cfg, &mut st, &mut f);
    seedlings(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m = f.to_solid()?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = ground(cfg, r_top);
            all.extend(dressing(cfg));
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
    let out = bevel_base(DIAM, cfg).union(&g.to_solid()?.union(&m).simplify(cfg.vox(0.004)));
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
