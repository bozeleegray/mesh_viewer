//! Executioner (#1733), Medium NPC, 25 mm base: the headsman waiting on his scaffold, both fists on the axe.
use crate::noise::Noise3;
use crate::kits::arms;
use crate::kits::human::Pchip;
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::frame;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::ghoul;
use crate::kits::human;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::sculpt;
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
/// top of the scaffold boards above the base top
const PL: f64 = 0.55;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(-0.3, 2.0, 11.2), r: rot(4.0, 0.0, 4.0), s: 1.0 });
/// chin down, turned a little toward the block
const HEAD_R: M3 = M3([
    v(0.9679321346536808, 0.24133258602093888, -0.0697564737441253),
    v(-0.21836144102140168, 0.945556378012175, 0.24133258602093888),
    v(0.12420009573195039, -0.21836144102140168, 0.9679321346536808),
]);
const HEAD_C: V3 = v(-0.0708056672546423, 0.15592704209922492, 26.600281344451712);
const HS: f64 = 1.08;
static HL: LazyLock<Local> = LazyLock::new(|| Local { c: HEAD_C, r: HEAD_R, s: HS });
const TORSO: [[f64; 4]; 9] = [
    [-2.4, 2.6, 2.3, 0.1],
    [-0.6, 3.1, 2.55, 0.0],
    [1.2, 3.25, 2.8, -0.3],
    [3.0, 3.25, 2.8, -0.35],
    [5.0, 3.6, 2.55, -0.1],
    [6.8, 3.85, 2.4, 0.05],
    [8.2, 3.3, 2.0, 0.2],
    [9.3, 2.0, 1.7, 0.2],
    [10.2, 1.6, 1.5, 0.1],
];
const COWL: [[f64; 4]; 7] = [
    [5.0, 6.3, 3.2, 0.1],
    [6.2, 6.2, 3.15, 0.1],
    [7.4, 5.85, 3.0, 0.1],
    [8.4, 4.9, 2.7, 0.05],
    [9.4, 3.0, 2.3, -0.05],
    [10.6, 2.05, 2.1, -0.35],
    [11.6, 1.9, 2.0, -0.7],
];
const LEGS: Pair<(V3, V3, V3, M3)> = Pair([
    (
        v(-1.897075673541562, 1.9023069521054061, 14.200487189948033),
        v(-3.7, 0.2, 10.100000000000001),
        v(-4.0, 1.7, 5.8),
        M3([v(0.9135454576426009, -0.4067366430758002, 0.0), v(0.4067366430758002, 0.9135454576426009, 0.0), v(0.0, 0.0, 1.0)]),
    ),
    (
        v(1.2951292872898759, 2.125527668086607, 14.200487189948033),
        v(3.1, 0.4, 10.100000000000001),
        v(3.5, 2.3, 5.8),
        M3([v(0.8660254037844387, 0.49999999999999994, 0.0), v(-0.49999999999999994, 0.8660254037844387, 0.0), v(0.0, 0.0, 1.0)]),
    ),
]);
/// along the haft, toward the head
const AXD: V3 = v(0.019971062922954537, 0.049927657307386346, -0.9985531461477268);
const EYE: V3 = v(0.35, -5.3, 7.75);
const FIST: Pair<V3> = Pair([
    v(0.11833567009372736, -5.879160824765681, 19.33321649531363),
    v(0.17625175257029552, -5.734370618574261, 16.437412371485223),
]);
const BLOCK: V3 = v(7.0, -3.6, 3.75);
const BASKET: V3 = v(4.0, -9.1, 3.75);
/// the neck lies toward the basket
const BF: V3 = v(-0.4788521306805733, -0.8778955729143844, 0.0);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// The columns of a table of heights, each a smooth curve, held at the ends.
struct Profile([Pchip; 3], f64, f64);

impl Profile {
    fn new(rows: &[[f64; 4]]) -> Profile {
        let col = |i: usize| rows.iter().map(|r| r[i]).collect::<Vec<_>>();
        Profile([1, 2, 3].map(|i| Pchip::new(col(0), col(i))), rows[0][0], rows[rows.len() - 1][0])
    }
    fn at(&self, z: f64) -> (f64, f64, f64) {
        let z = z.clamp(self.1, self.2);
        (self.0[0].at(z), self.0[1].at(z), self.0[2].at(z))
    }
}

static TP: LazyLock<Profile> = LazyLock::new(|| Profile::new(&TORSO));
static CP: LazyLock<Profile> = LazyLock::new(|| Profile::new(&COWL));

/// Angle from the front, radius, and the radius of the ellipse at that angle.
fn polar(x: f64, y: f64, rx: f64, ry: f64) -> V3 {
    let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
    v(th, r, 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt())
}

fn torso_d(p: V3) -> f64 {
    let V3([x, y, z]) = T.r.inv(p - T.c);
    let (rx, ry, cy) = TP.at(z);
    let V3([_th, r, rc]) = polar(x, y - cy, rx, ry);
    smax(0.85 * (r - rc), (TORSO[0][0] - z).max(z - TORSO[TORSO.len() - 1][0]), 0.2)
}

fn cowl_d(cfg: &Cfg, p: V3) -> f64 {
    let V3([x, y, z]) = T.r.inv(p - T.c);
    let (rx, ry, cy) = CP.at(z);
    let V3([th, r, _]) = polar(x, y - cy, rx, ry);
    let rc = ((th.sin().abs() / rx).powf(2.7) + (th.cos().abs() / ry).powf(2.7)).powf(-1.0 / 2.7); // square enough to cover the shoulders
    let low = ((10.2 - z) / 3.2).clamp(0.0, 1.0);
    let rc = rc + low * (0.24 * (9.0 * th + 0.8 * (2.0 * th).sin()).sin() + 0.1 * (17.0 * th + 1.0).sin());
    // hem: a point on the breast, higher over the arms, ragged
    let hem = 6.6 - 1.5 * (-(th / 0.5).powi(2)).exp() - 1.3 * (-((th.abs() - PI) / 0.65).powi(2)).exp()
        + 0.2 * (9.0 * th + 2.0).sin()
        + cfg.pick(0.15, 0.0) * (23.0 * th).sin();
    smax(0.8 * (r - rc), (0.85 * (hem - z)).max(z - COWL[COWL.len() - 1][0]), cfg.pick(0.3, 0.55))
}

fn on_torso(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.0, z)), T.r * v(a.sin(), -a.cos(), 0.0), 5.5).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Baggy breeches tucked into tall, turned-down boots.
fn legs(cfg: &Cfg, f: &mut Field) {
    for (hip, knee, ankle, r) in LEGS.0.into_iter() {
        let l = Local { c: ankle, r, s: 1.08 };
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = -l.r.0[1];
        f.add(
            ghoul::seg(
                cfg,
                hip,
                knee,
                fr,
                &[[0.0, 2.1, 2.1, 0.0], [0.35, 2.0, 2.1, 0.12], [0.75, 1.75, 1.75, 0.05], [1.0, 1.6, 1.6, 0.0]],
                None,
            ),
            0.6,
        );
        f.add(
            ghoul::seg(
                cfg,
                knee,
                ankle,
                fr,
                &[
                    [0.0, 1.6, 1.6, 0.0],
                    [0.2, 1.72, 1.75, 0.0],
                    [0.42, 1.55, 1.55, -0.1],
                    [0.6, 1.3, 1.35, -0.1],
                    [1.0, 1.1, 1.15, 0.0],
                ],
                None,
            ),
            0.35,
        );
        let u = fr.cross(sh).unit();
        for (c, ax, t0, sg, rr) in [
            (knee, sh, 0.5, 1.0, 0.36),
            (knee, sh, 1.1, -1.0, 0.36),
            (knee, th, -0.8, 1.0, 0.34),
            (knee, th, -1.0, -1.0, 0.38),
            (knee, th, -2.1, -1.0, 0.34),
            (knee, th, -2.2, 1.0, 0.3),
        ] {
            let aa = linspace(-1.3, 1.3, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter()
                    .copied()
                    .map(|a| c + ax * (t0 + 0.32 * a * a * (if t0 > 0.0 { 1.0 } else { -1.0 }) + 0.15 * a))
                    .collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| fr * sg * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.55,
                0.22,
                true,
                0.0,
                3.2,
                1.6,
            );
        }
        let top = knee + sh * (ankle - knee).len() * 0.45;
        f.add(
            Union(
                vec![
                    Box::new(Cone(top + sh * 0.3, l.p(v(0.0, 0.05, -0.6)), 1.5, 1.2)),
                    Box::new(l.ball(v(0.0, -1.15, -1.1), v(1.15, 1.9, 0.95))),
                    Box::new(l.ball(v(0.0, -2.3, -1.2), v(1.15, 1.15, 0.8))),
                    Box::new(l.ball(v(0.0, 0.45, -1.15), v(1.03, 1.05, 0.95))),
                ],
                0.4,
            ),
            0.06,
        );
        f.add(sculpt::disc(top - sh * 0.35, top + sh * 0.85, 1.78, 1.98, 0.28), 0.05);
        let e = cfg.pick(0.28, 0.45);
        f.add(
            Union(
                [(-2.3, 1.22), (-1.8, 1.26), (-1.3, 1.22), (-0.8, 1.1), (-0.2, 1.04), (0.45, 1.08)]
                    .into_iter()
                    .map(|(y, q)| {
                        Box::new(sculpt::disc(l.p(v(0.0, y, -1.88 - e)), l.p(v(0.0, y, -1.88 + e)), q * 1.08, q * 1.08, 0.12))
                            as Box<dyn Prim>
                    })
                    .collect::<Vec<_>>(),
                0.15,
            ),
            0.05,
        );
        for (t0, sg, rr) in [(-0.7, 1.0, 0.3), (-1.35, 1.0, 0.26), (-1.1, -1.0, 0.26)] {
            let aa = linspace(-1.3, 1.3, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| ankle + sh * (t0 + 0.2 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| fr * sg * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                rr,
                rr * 0.6,
                0.18,
                true,
                0.0,
                2.8,
                1.6,
            );
        }
        // instep strap with a buckle
        f.add(
            Tube::new(
                &linspace(-1.5, 1.5, 11)
                    .map(|a| l.p(v(1.22 * a.sin(), -0.85 - 0.65 * a.cos(), -0.45 - 0.6 * a.sin().abs())))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.3, 0.4); 11],
                false,
            ),
            0.06,
        );
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                f.add(l.cuboid(v(s * 1.18, -0.95, -0.95), v(0.2, 0.42, 0.42), 0.12, M3::ID), 0.05);
            }
        }
    }
}

fn body(cfg: &Cfg, f: &mut Field) {
    let lo = T.p(v(0.0, 0.0, 4.0)) - V3::splat(8.5);
    f.add(Func(torso_d, lo, lo + V3::splat(17.0)), 0.4);
    let e = |c: V3, r: V3, rr: M3| Ellipsoid(T.p(c), r, T.r * rr);
    for s in [-1.0, 1.0] {
        f.add(e(v(s * 1.75, -1.75, 5.7), v(1.8, 0.95, 1.25), rot(6.0, -s * 10.0, 0.0)), 0.25); // pectorals
        f.add(e(v(s * 2.75, 0.8, 4.8), v(1.0, 1.5, 2.4), rot(0.0, -s * 12.0, 0.0)), 0.5); // lats
        f.add(e(v(s * 1.5, 1.95, 6.0), v(1.4, 0.7, 1.7), rot(0.0, s * 16.0, 0.0)), 0.35); // shoulder blades
        if !cfg.fdm {
            f.sub(e(v(s * 1.95, -2.75, 5.35), v(0.3, 0.2, 0.3), M3::ID), 0.08);
            f.add(e(v(s * 1.95, -2.62, 5.35), v(0.17, 0.17, 0.17), M3::ID), 0.05);
        }
    }
    f.sub(
        Tube::new(&[1.5, 3.5, 6.0].into_iter().map(|z| T.p(v(0.0, 2.6, z))).collect::<Vec<_>>(), &[0.35, 0.3, 0.25], false),
        0.35,
    ); // spine
    for (z, _w) in [(3.9, 2.3), (1.9, 2.4)] {
        // folds over and under the gut
        let aa = linspace(-0.95, 0.95, 13).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &aa.iter().copied().map(|a| T.p(v(0.0, 0.0, z + 0.25 * (2.0 * a).cos()))).collect::<Vec<_>>(),
            &aa.iter().copied().map(|a| T.r * v(a.sin(), -a.cos(), 0.0)).collect::<Vec<_>>(),
            0.26,
            0.14,
            0.2,
            true,
            0.0,
            5.0,
            1.6,
        );
    }
    if !cfg.fdm {
        // old lash scars across the back
        for (z0, z1, a0, a1) in [(2.4, 4.0, 150.0, 196.0), (3.4, 5.0, 160.0, 215.0), (4.4, 2.6, 150.0, 205.0)] {
            let tt = linspace(0.0, 1.0, 12).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &tt.iter().copied().map(|t| T.p(v(0.0, 0.0, z0 + (z1 - z0) * t))).collect::<Vec<_>>(),
                &tt.iter()
                    .copied()
                    .map(|t| T.r * v((a0 + (a1 - a0) * t).to_radians().sin(), -(a0 + (a1 - a0) * t).to_radians().cos(), 0.0))
                    .collect::<Vec<_>>(),
                0.17,
                0.1,
                0.08,
                false,
                -0.08,
                5.0,
                1.6,
            );
        }
    }
}

/// Leather apron hung from the belt: a sheet round the front, slit to one side, its hem worn into scallops.
fn apron_d(cfg: &Cfg, p: V3) -> f64 {
    let V3([x, y, z]) = T.r.inv(p - T.c);
    let dep = (1.4 - z).clamp(0.0, 12.0);
    let (rx, ry) = (3.35 + 0.13 * dep, 3.05 + 0.03 * dep);
    let V3([th, r, rc]) = polar(x, y + 0.2, rx, ry);
    let rip = (dep / 4.0).clamp(0.0, 1.0);
    let rc = rc + rip * (0.3 * (5.2 * th + 0.5).sin() + 0.12 * (11.0 * th).sin());
    let hem = -6.9 + 0.3 * (4.0 * th + 1.0).sin() + 0.18 * (13.0 * th).sin();
    let side = (th.abs() - 1.12 + 0.05 * (2.1 * z).sin()) * rc;
    // the sheet is solid to the legs near the belt, a free sheet below
    let t = cfg.pick(0.42, 0.75);
    let sheet = (r - rc - t).max(rc - t - 0.5 - r);
    let slit = 0.16 + 0.05 * (-z - 1.5).clamp(0.0, 6.0) - ((th - 0.42) * rc).abs();
    let d = smax(0.8 * sheet, (hem - z).max(z - 1.4).max(side), 0.18);
    if cfg.fdm {
        return d;
    }
    smax(d, if z < -1.5 { slit } else { slit - (z + 1.5) }, 0.1)
}

fn belt(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(
        Func(
            {
                let cfg = *cfg;
                move |p: V3| apron_d(&cfg, p)
            },
            T.p(v(0.0, -1.5, -2.8)) - V3::splat(6.5),
            T.p(v(0.0, -1.5, -2.8)) + V3::splat(6.5),
        ),
        0.06,
    );
    let ring = {
        let mut list = Vec::new();
        for a in linspace(0.0, 360.0, 41) {
            list.push(on_torso(f, a, 0.75)?);
        }
        list
    };
    let ring = ring.iter().copied().map(|(q, n)| (q + n * 0.02, (n - T.r.0[2] * n.dot(T.r.0[2])).unit())).collect::<Vec<_>>();
    biped::strap(cfg, f, &ring, 2.0, cfg.pick(0.5, 0.62), 0.06, false, 0, 0.28);
    for z in [-0.2, 1.7] {
        // rolled edges
        f.add(
            Tube::new(
                &ring.iter().copied().map(|(q, n)| q + n * 0.33 + T.r.0[2] * (z - 0.75)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.25, 0.42); ring.len()],
                false,
            ),
            cfg.pick(0.06, 0.15),
        );
    }
    for (i, (q, n)) in ring[..ring.len() - 1].iter().copied().enumerate() {
        if (2 < i && i < 38) && i % 2 == 0 {
            f.add(Sphere(q + n * 0.4, cfg.pick(0.34, 0.5)), 0.04);
        }
    }
    let (q, n) = ring[0];
    let b = Local { c: q + n * 0.35, r: M3([n.cross(T.r.0[2]).unit(), n, T.r.0[2]]), s: 1.0 };
    f.add(b.cuboid(v(0.0, 0.0, 0.0), v(1.35, cfg.pick(0.42, 0.55), 1.3), 0.22, M3::ID), 0.05);
    f.sub(b.cuboid(v(0.0, 0.6, 0.0), v(0.95, 0.4, 0.9), 0.15, M3::ID), 0.04);
    // a small skull on the buckle
    f.add(b.ball(v(0.0, 0.2, 0.18), v(0.62, cfg.pick(0.5, 0.55), 0.56)), 0.04);
    f.add(b.ball(v(0.0, 0.2, -0.42), v(0.36, cfg.pick(0.42, 0.5), 0.34)), 0.06);
    for s in [-1.0, 1.0] {
        f.sub(b.sphere(v(s * 0.26, 0.72, 0.12), cfg.pick(0.19, 0.2)), 0.03);
    }
    // whetstone in a loop on the right hip
    let (q, n) = on_torso(f, -88.0, 0.1)?;
    let k = Local { c: q + n * 0.1, r: place::frame((T.r * v(-0.1, -0.1, -1.0)).unit(), n), s: 1.0 };
    f.add(k.cuboid(v(0.0, 0.05, 1.0), v(0.72, 0.62, 2.2), 0.22, M3::ID), 0.06);
    f.sub(k.ball(v(0.0, 0.95, 1.9), v(1.2, 0.42, 1.0)), 0.1); // worn hollow
    f.add(k.cuboid(v(0.0, 0.05, -0.1), v(0.95, 0.85, cfg.pick(0.4, 0.5)), 0.2, M3::ID), 0.05);
    // purse on the left hip: his fee
    let (q, n) = on_torso(f, 78.0, -0.4)?;
    let p = Local { c: q + n * 0.35, r: place::frame(UP, n), s: 1.0 };
    f.add(
        Union(
            vec![
                Box::new(p.ball(v(0.0, 0.0, -1.3), v(1.0, 0.85, 1.05))),
                Box::new(p.cone(v(0.0, 0.0, -0.5), v(0.0, 0.0, 0.1), 0.6, 0.5)),
            ],
            0.3,
        ),
        0.08,
    );
    f.add(Ring(p.p(v(0.0, 0.0, -0.35)), UP, 0.55, cfg.pick(0.24, 0.32)), 0.05);
    f.add(p.ball(v(0.0, 0.0, 0.15), v(0.75, 0.6, 0.36)), 0.1);
    Ok(())
}

fn axe(cfg: &Cfg, f: &mut Field) {
    let rh = cfg.r_haft(0.55);
    let out = (v(-1.0, -0.12, 0.0) - AXD * v(-1.0, -0.12, 0.0).dot(AXD)).unit();
    let nrm = AXD.cross(out);
    let m = M3([out, nrm, AXD]);
    let butt = EYE - AXD * 13.9;
    f.add(Tube::new(&[butt, EYE + AXD * 2.0], &[rh, rh * 1.1], false), 0.03);
    // pommel: an iron ball on a collar
    f.add(sculpt::disc(butt + AXD * 0.5, butt + AXD * 0.05, 0.9, 0.95, 0.12), 0.04);
    f.add(Sphere(butt - AXD * 0.45, 0.85), 0.06);
    for t in common::arange(2.2, 6.6, cfg.pick(0.5, 0.85)) {
        // corded grip below the fists
        f.add(Ring(EYE - AXD * t, (AXD + out * 0.2).unit(), rh + 0.03, cfg.pick(0.19, 0.28)), 0.05);
    }
    f.add(Local { c: EYE, r: m, s: 1.0 }.cuboid(v(0.05, 0.0, 0.0), v(1.05, 0.95, 1.5), 0.3, M3::ID), 0.1);
    for z in [-1.5, 1.5] {
        f.add(
            Local { c: EYE + AXD * z, r: m, s: 1.0 }.cuboid(v(0.05, 0.0, 0.0), v(1.2, 1.1, cfg.pick(0.27, 0.42)), 0.14, M3::ID),
            0.05,
        );
    }
    f.add(Local { c: EYE - out * 1.5, r: m, s: 1.0 }.cuboid(v(0.0, 0.0, 0.0), v(0.7, 0.72, 0.95), 0.25, M3::ID), 0.1); // poll
    f.add(Local { c: EYE - out * 2.15, r: m, s: 1.0 }.cuboid(v(0.0, 0.0, 0.0), v(0.3, 0.9, 1.15), 0.18, M3::ID), 0.06);
    f.add(Cone(EYE + AXD * 1.5, at(EYE[0] - AXD[0], EYE[1], PL - 0.1), 0.62, 0.45), 0.1);
    // a broad headsman's blade, its beard reaching up the haft
    let edge = [[3.75, 4.3], [3.0, 5.35], [1.8, 6.1], [0.3, 6.5], [-1.4, 6.55], [-3.0, 6.2], [-4.5, 5.4], [-5.6, 4.2]];
    let prof = [&[[1.25, 0.4], [1.4, 1.7], [2.3, 2.9]], &edge[..], &[[-4.4, 3.5], [-3.0, 2.75], [-1.8, 1.75], [-1.25, 0.4]]].concat();
    let thick = (cfg.pick(1.5, 1.8), cfg.pick(1.05, 1.35), 3.4);
    f.add(arms::axe_blade(EYE, [AXD, out, nrm], &prof, thick, cfg.pick(0.6, 1.0), 0.22, 33), 0.12);
    for (a, b, r) in [(1.2, 6.25, 0.28), (-0.8, 6.6, 0.18), (-3.4, 6.05, 0.3)] {
        // nicks
        f.sub(Sphere(EYE + AXD * a + out * (b + 0.1), r), 0.03);
    }
    // a cross pierced through the cheek
    let c = EYE + out * 3.6 + AXD * -0.6;
    let w = cfg.pick(0.24, 0.3);
    let x = Local { c, r: m, s: 1.0 };
    f.sub(x.cuboid(v(0.0, 0.0, 0.1), v(w, 1.5, 1.05), 0.08, M3::ID), 0.03);
    f.sub(x.cuboid(v(0.0, 0.0, 0.35), v(0.72, 1.5, w), 0.08, M3::ID), 0.03);
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            let q = edge
                .iter()
                .copied()
                .map(|[a, b]| EYE + AXD * (a * 0.8 - 0.1) + out * (b - 1.15) + nrm * s * 0.55)
                .collect::<Vec<_>>();
            f.sub(Tube::new(&undead::spline(&q, 3), &vec![0.14; 3 * (q.len() - 1) + 1], false), 0.03);
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let rh = cfg.r_haft(0.55);
    for (s, pole) in [(-1.0, v(-1.0, 0.25, -0.35)), (1.0, v(1.0, 0.3, -0.5))] {
        let hand = FIST[s];
        let ss = T.p(v(s * 4.0, 0.15, 7.3));
        let (e, w) = place::two_bone(ss, hand + v(s * 0.9, 0.9, 0.0), 5.2, 4.9, pole);
        let (ua, fa) = ((e - ss).unit(), (w - e).unit());
        let inn = (fa - ua).unit();
        f.add(
            ghoul::seg(
                cfg,
                ss,
                e,
                inn,
                &[
                    [0.0, 1.45, 1.5, 0.0],
                    [0.28, 1.3, 1.4, 0.02],
                    [0.55, 1.2, 1.45, 0.12],
                    [0.82, 0.98, 1.05, 0.02],
                    [1.0, 0.98, 0.95, -0.05],
                ],
                None,
            ),
            0.45,
        );
        let lat = (v(s, 0.0, 0.5) - ua * v(s, 0.0, 0.5).dot(ua)).unit();
        f.add(Ellipsoid(ss + ua * 0.7 + lat * 0.4, v(1.45, 1.35, 1.95), basis(ua, lat)), 0.25); // deltoid
        f.add(Ellipsoid(ss + ua * 2.4 - inn * 0.6, v(0.85, 0.75, 1.6), basis(ua, inn)), 0.22); // triceps
        f.add(Ellipsoid(ss + ua * 2.95 + inn * 0.55, v(0.85, 0.8, 1.4), basis(ua, inn)), 0.18); // biceps
        f.add(
            ghoul::seg(
                cfg,
                e,
                w,
                inn,
                &[
                    [0.0, 0.98, 0.95, 0.0],
                    [0.25, 1.25, 1.15, 0.1],
                    [0.55, 1.02, 0.92, 0.03],
                    [0.85, 0.75, 0.7, 0.0],
                    [1.0, 0.75, 0.68, 0.0],
                ],
                None,
            ),
            0.3,
        );
        f.add(Ellipsoid(e - inn * 0.65, v(0.42, 0.34, 0.48), basis((ua + fa).unit(), inn)), 0.2);
        // leather bracer: rolled ends, laced along the outside
        let l = (w - e).len();
        f.add(
            ghoul::seg(
                cfg,
                e + fa * l * 0.4,
                e + fa * l * 0.9,
                inn,
                &[[0.0, 1.3, 1.2, 0.04], [0.5, 1.1, 1.02, 0.03], [1.0, 0.98, 0.92, 0.0]],
                None,
            ),
            0.05,
        );
        for (t, r) in [(0.4, 1.22), (0.9, 0.95)] {
            f.add(Ring(e + fa * l * t + inn * 0.03, fa.unit(), r, cfg.pick(0.25, 0.36)), 0.05);
        }
        if !cfg.fdm {
            let sd = fa.cross(lat);
            for i in 0..4 {
                let p0 = e + fa * l * (0.49 + 0.1 * i as f64);
                let ps = {
                    let mut list = Vec::new();
                    for g in [-1.0, 0.0, 1.0] {
                        list.push(f.surface_point(p0 + fa * 0.12 * g, lat + sd * 0.42 * g, 2.5).ok_or("no surface here")?);
                    }
                    list
                };
                if ps.iter().copied().all(|_p| true) {
                    f.add(Tube::new(&ps, &vec![0.17; 3], false), 0.04);
                }
            }
        }
        f.add(Cone(w, hand + (w - hand).unit() * 0.7, 0.72, 0.74), 0.15);
        f.apply_ops(&human::grip_ops(cfg, hand, -AXD, (w - hand).unit(), rh * 1.05, 1.32, 1.0, 245.0, true));
    }
    Ok(())
}

fn hood(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = *HL;
    f.add(
        Func(
            {
                let cfg = *cfg;
                move |p: V3| cowl_d(&cfg, p)
            },
            T.p(v(0.0, 0.0, 8.4)) - V3::splat(7.0),
            T.p(v(0.0, 0.0, 8.4)) + V3::splat(7.0),
        ),
        0.05,
    );
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, 0.15, 0.7), v(2.0, 2.3, 2.1))),
                Box::new(l.ball(v(0.0, -0.45, -0.95), v(1.65, 1.75, 1.95))),
                Box::new(l.cone(v(0.0, 0.2, -1.0), v(0.0, 0.6, -2.6), 1.75, 1.95)),
                Box::new(l.cone(v(0.0, 0.7, 2.2), v(0.1, 1.7, 2.9), 1.1, 0.5)),
            ],
            0.7,
        ),
        0.6,
    );
    f.add(l.ell(v(0.0, -2.15, -0.5), v(0.42, 0.5, 0.75), rot(-12.0, 0.0, 0.0)), 0.4); // nose under the cloth
    f.add(l.ball(v(0.0, -2.0, -2.0), v(0.75, 0.4, 0.5)), 0.4); // chin
    f.sub(l.ball(v(0.0, -2.35, -1.4), v(0.75, 0.25, 0.2)), 0.3); // cloth sucked in at the mouth
    for s in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &undead::spline(&[l.p(v(s * 0.2, -2.15, 0.62)), l.p(v(s * 0.85, -1.95, 0.95)), l.p(v(s * 1.5, -1.5, 1.0))], 4),
                &vec![0.3; 9],
                false,
            ),
            0.35,
        ); // brow under the cloth
        // eye hole: cut right through the cloth, its edge turned and stitched, the eye deep in the dark behind it
        let hole = rot(0.0, -s * 17.0, s * 20.0);
        let e = Local { c: l.p(v(s * 0.84, -2.0, 0.08)), r: HEAD_R * hole, s: HS };
        let rim = linspace(0.0, 2.0 * PI, 17).map(|a| e.p(v(0.74 * a.cos(), 0.0, 0.5 * a.sin()))).collect::<Vec<_>>();
        let rim = {
            let mut list = Vec::new();
            for q in rim.iter().copied() {
                list.push(
                    f.surface_point(q + HEAD_R * v(0.0, 1.2, 0.0), HEAD_R * v(0.0, -1.0, 0.0), 2.6).ok_or("no surface here")?,
                );
            }
            list
        };
        f.sub(e.ball(v(0.0, -0.1, 0.0), v(0.66, cfg.pick(1.0, 0.8), cfg.pick(0.42, 0.44))), 0.04);
        if !cfg.fdm {
            if rim.iter().copied().all(|_q| true) {
                f.add(Tube::new(&rim, &vec![0.18; 17], false), 0.08);
            }
            f.add(e.ball(v(-s * 0.06, 0.5, -0.02), v(0.4, 0.4, 0.4)), 0.02);
        }
        // creases: from the brow round the skull, from the jaw into the cowl
        for (z0, z1, r) in [(-0.1, 0.6, 0.24), (-1.0, -0.3, 0.26), (-1.9, -1.5, 0.28)] {
            let tt = linspace(0.0, 1.0, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &tt.iter().copied().map(|t| l.p(v(0.0, 0.0, z0 + (z1 - z0) * t))).collect::<Vec<_>>(),
                &tt.iter()
                    .copied()
                    .map(|t| HEAD_R * v(s * (1.05 + 1.7 * t).sin(), -(1.05 + 1.7 * t).cos(), 0.0))
                    .collect::<Vec<_>>(),
                r * 0.6,
                r,
                0.2,
                true,
                0.0,
                4.0,
                1.6,
            );
        }
    }
    // seam over the crown with stitches
    let ang = linspace(-0.1, 1.15, cfg.choose(9, 7)).collect::<Vec<_>>();
    let pp = {
        let mut list = Vec::new();
        for a in ang.iter().copied() {
            list.push(
                f.surface_point(l.p(v(0.0, 0.2, 0.7)), HEAD_R * v(0.0, -(a + 0.55).cos(), (a + 0.55).sin()), 5.0)
                    .ok_or("no surface here")?,
            );
        }
        list
    };
    let pp = pp.iter().copied().collect::<Vec<_>>();
    f.add(Tube::new(&pp, &vec![cfg.pick(0.2, 0.3); pp.len()], false), 0.1);
    if !cfg.fdm {
        for i in 1..pp.len() - 1 {
            f.add(Cone(pp[i] - HEAD_R.0[0] * 0.4, pp[i] + HEAD_R.0[0] * 0.4, 0.15, 0.15), 0.04);
        }
    }
    // cord round the neck, knotted at the side
    let n = (HEAD_R.0[2] + T.r.0[2]).unit();
    let c = (l.p(v(0.0, 0.25, -2.3)) + T.p(v(0.0, -0.1, 10.0))) / 2.0;
    let (u, vv, _) = frame(n, UP);
    let ring = {
        let mut list = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 33) {
            list.push(f.surface_point(c, u * a.cos() + vv * a.sin(), 4.0).ok_or("no surface here")?);
        }
        list
    };
    if ring.iter().copied().all(|_p| true) {
        f.add(Tube::new(&ring, &vec![cfg.pick(0.3, 0.42); ring.len()], false), 0.06);
    }
    st.crown = l.p(v(0.0, 0.5, 2.9))[2] - H;
    Ok(())
}

/// Boards running left to right, each with its own warp, grain, knots and a gap to the next.
fn planks(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(0.55, seed), Noise2::new(2.6, seed + 1));
    let mut rng = Rng::new(seed);
    let (pitch, a) = (3.35, 7.0_f64.to_radians());
    let off = rng.uniforms(-0.1, 0.1, 12);
    let ends = rng.uniforms(-6.0, 6.0, 12);
    let fnfn = {
        let cfg = *cfg;
        let ends = ends.clone();
        move |p: V3| {
            let (x, y) = (p[0] * a.cos() + p[1] * a.sin(), -p[0] * a.sin() + p[1] * a.cos() + 0.6);
            let j = (y / pitch).floor();
            let k = modulo(j + 6.0, 12.0);
            let vv = (y - (j + 0.5) * pitch).abs() / (pitch / 2.0);
            let ed = ((1.0 - vv) * pitch / 2.0).min((x - ends[k as usize]).abs());
            let gap = ((ed - 0.12) / 0.22)
                .clamp(0.0, 1.0)
                .max((((p[0] * p[0] + p[1] * p[1]).sqrt() - r_top + 1.1) / 0.4).clamp(0.0, 1.0)); // no slivers at the rim
            let grain = n1.at(x * 0.16 + 7.1 * k, y * 1.5 + 0.35 * n2.at(x, y)) * 0.13;
            let top = H + PL + off[k as usize] * 0.8 + cfg.choose(grain, grain * 0.7)
                - 0.05 * vv.powi(2)
                - cfg.pick(0.5, 0.35) * (1.0 - gap);
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            (0.75 * (p[2] - top - 0.0)).max(r - r_top + 0.35 + (p[2] - H - 0.2).clamp(0.0, 1.0) * 0.3)
        }
    };
    let mut ops = vec![add(Func(fnfn, at(-r_top, -r_top, -0.7), at(r_top, r_top, PL + 0.6)), 0.0)];
    for j in -4..4 {
        // nails either side of each butt joint
        let k = ((j + 6) % 12) as usize;
        for dx in [-0.75, 0.75] {
            for dy in [-0.8, 0.8] {
                let (x, y) = (ends[k] + dx, (j as f64 + 0.5) * pitch + dy - 0.6);
                let p = at(x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos(), PL - 0.04);
                if p[0].hypot(p[1]) < r_top - 0.9 {
                    ops.push(add(Sphere(p, cfg.pick(0.3, 0.42)), 0.03));
                }
            }
        }
    }
    ops
}

/// Section of trunk with the bark on, a hollow for the chin, old axe cuts and an iron hoop.
fn block_ops(cfg: &Cfg) -> Vec<Op> {
    let c = BLOCK;
    let (hgt, r0) = (5.6, 2.75);
    let n = Noise2::new(0.9, 5);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (th, r) = (y.atan2(x), (x * x + y * y).sqrt());
            let rr = r0 + 0.45 * (1.0 - z / 1.6).clamp(0.0, 1.0).powi(2) + 0.1 * (3.0 * th + 1.0).sin();
            let top = z - hgt - 0.05 * (r * 5.0).sin(); // growth rings
            let bark =
                cfg.pick(0.17, 0.12) * (8.0 * th + 0.9 * n.at(z * 0.7, th * 1.2)).sin().abs() + 0.08 * n.at(th * 3.0, z * 0.5);
            smax((r - rr + bark) * 0.8, top.max(-z - 0.6), 0.15)
        }
    };
    let mut ops = vec![
        add(Func(fnfn, c - v(3.5, 3.5, 0.6), c + v(3.5, 3.5, hgt + 0.2)), 0.0),
        add(Ring(c + UP * 1.75, UP, r0 + 0.05, cfg.pick(0.36, 0.45)), 0.05),
        sub(Ellipsoid(c + UP * (hgt + 0.55) + BF * 2.3, v(2.0, 1.55, 1.75), M3([BF, UP.cross(BF), UP])), 0.15),
    ];
    if cfg.fdm {
        return ops;
    }
    let side = UP.cross(BF);
    for (o, l, w, z) in [(0.0, 1.0, 0.2, -0.95), (-0.45, 0.8, -0.25, -0.75)] {
        // cuts in the hollow
        let p = c + BF * (1.3 + o) + UP * (hgt + z);
        ops.push(sub(Cone(p - side * l + BF * w, p + side * l - BF * w, 0.17, 0.17), 0.04));
    }
    for (a, l) in [(0.5_f64, 1.1), (1.3, 0.8)] {
        let p = c - BF * 0.4 + side * 1.7 * (if a < 1.0 { 1.0 } else { -1.0 }) + UP * (hgt + 0.1);
        let d = v((a * 2.0).cos(), (a * 2.0).sin(), 0.0);
        ops.push(sub(Cone(p - d * l, p + d * l, 0.2, 0.2), 0.04));
    }
    ops
}

fn basket_ops(cfg: &Cfg) -> Vec<Op> {
    let (c, h, r0, r1) = (BASKET, 2.9, 1.55, 2.0);
    let (nst, row) = (cfg.choose(9, 7) as f64, cfg.pick(0.62, 0.95));
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (th, r) = (y.atan2(x), (x * x + y * y).sqrt());
            let j = (z / row).floor();
            let weave = cfg.pick(0.16, 0.11) * (nst * th + PI * j).cos()
                + 0.13 * ((1.0 - (2.0 * (z / row - j) - 1.0).powi(2)).clamp(0.0, 1.0).sqrt() - 0.6);
            let rc = r0 + (r1 - r0) * (z / h).clamp(0.0, 1.0) - 0.1 + weave;
            ((r - rc) * 0.7).max((z - h).max(-z - 0.5))
        }
    };
    let mut ops = vec![
        add(Func(fnfn, c - v(2.5, 2.5, 0.5), c + v(2.5, 2.5, h)), 0.0),
        sub(
            sculpt::disc(
                c + UP * (h - cfg.pick(0.7, 0.3)),
                c + UP * (h + 1.5),
                r1 - cfg.pick(0.75, 1.0),
                r1 - cfg.pick(0.6, 0.85),
                0.1,
            ),
            0.05,
        ),
    ];
    let ring = linspace(0.0, 2.0 * PI, 33).map(|a| c + UP * h + v(a.cos(), a.sin(), 0.0) * (r1 - 0.08)).collect::<Vec<_>>();
    ops.push(add(Tube::new(&ring, &vec![cfg.pick(0.33, 0.55); 33], false), 0.05));
    if !cfg.fdm {
        ops.extend(parts::rope(&ring, 0.34));
    }
    let mut rng = Rng::new(8);
    for _i in 0..cfg.choose(20, 9) {
        // straw, some over the rim
        let (a, b) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.0 * PI));
        let p = c + UP * (h - cfg.pick(0.45, 0.25) + rng.uniform(0.0, 0.25)) + v(a.cos(), a.sin(), 0.0) * rng.uniform(0.0, 0.7);
        let d = v(b.cos(), b.sin(), rng.uniform(-0.1, 0.3));
        let w = cfg.pick(0.3, 0.5);
        ops.push(add(Cone(p - d * 0.7, p + d * 0.75, w, w), 0.06));
    }
    ops
}

/// Corner post of the scaffold with a ring, a chain and an open shackle.
fn post_ops(cfg: &Cfg) -> Vec<Op> {
    let l = Local { c: at(-7.4, 4.9, PL), r: rot(0.0, 0.0, 28.0), s: 1.0 };
    let post = l.cuboid(v(0.0, 0.0, 4.8), v(1.05, 1.05, 5.4), 0.18, M3::ID);
    let ops = [
        add(l.cuboid(v(0.0, 0.0, 0.35), v(1.45, 1.45, 0.6), 0.15, M3::ID), 0.06),
        add(l.cuboid(v(0.0, 0.0, 10.2), v(1.35, 1.35, cfg.pick(0.4, 0.6)), 0.15, M3::ID), 0.05),
        add(
            Union(
                vec![
                    Box::new(l.sphere(v(0.0, 0.0, 11.3), 1.0)),
                    Box::new(l.cone(v(0.0, 0.0, 10.4), v(0.0, 0.0, 11.0), 0.7, 0.7)),
                ],
                0.1,
            ),
            0.1,
        ),
    ];
    let n = Noise2::new(0.5, 77);
    let (lo, hi) = post.bbox();
    let grain = {
        move |p: V3| {
            let d = vec![p[0] - l.c[0], p[1] - l.c[1]];
            let (x, y) = (l.r.0[0][0] * d[0] + l.r.0[0][1] * d[1], l.r.0[1][0] * d[0] + l.r.0[1][1] * d[1]);
            post.at(p) + 0.12 * n.at((x + y) * 1.6, p[2] * 0.14)
        }
    };
    let mut out = {
        let mut all: Vec<Op> = vec![add(Func(grain, lo - V3::splat(0.1), hi + V3::splat(0.1)), 0.0)];
        all.extend(ops);
        all
    };
    // split down the front face, iron strap with nails
    out.push(sub(
        Tube::new(&[l.p(v(0.45, -1.15, 9.6)), l.p(v(0.3, -1.1, 7.6)), l.p(v(0.42, -1.15, 6.0))], &[0.25, 0.18, 0.1], false),
        0.05,
    ));
    out.push(add(l.cuboid(v(0.0, 0.0, 8.3), v(1.2, 1.2, 0.5), 0.12, M3::ID), 0.05));
    for q in [(0.6, -1.2, 8.3), (-0.6, -1.2, 8.3), (-1.2, 0.5, 8.3), (-1.2, -0.5, 8.3), (0.55, 1.2, 8.3), (-0.55, 1.2, 8.3)] {
        out.push(add(l.sphere(v(q.0, q.1, q.2), cfg.pick(0.28, 0.42)), 0.03));
    }
    // chain down the outer front face, resting against the wood
    let r = cfg.pick(0.3, 0.5);
    let r0 = cfg.pick(0.62, 0.85);
    let y = -1.05 - r * 0.55;
    let stst = cfg.pick(1.0, 1.35);
    let mut z: f64 = 7.35;
    let mut i: f64 = 0.0;
    while z > 3.9 {
        let nn = if modulo(i, 2.0) == 0.0 { v(0.0, 1.0, 0.0) } else { v(1.0, 0.35, 0.0) };
        out.push(add(Ring(l.p(v(0.0, y, z)), (l.r * nn.unit()).unit(), r0, r), 0.03));
        z -= stst;
        i += 1.0;
    }
    out.push(add(Ring(l.p(v(0.0, y - 0.05, z - 0.7)), (l.r * v(0.0, 1.0, 0.0)).unit(), 1.25, cfg.pick(0.38, 0.52)), 0.05)); // shackle
    out.push(add(l.cuboid(v(0.0, y, z - 1.95), v(0.5, 0.5, 0.42), 0.12, M3::ID), 0.05));
    out
}

fn noose_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(5.6, 6.3, PL + 0.35);
    let r = cfg.pick(0.42, 0.55);
    let q = linspace(-0.5, 3.6 * PI, 60)
        .map(|a| c + v((2.55 - 0.09 * a) * a.cos(), (2.2 - 0.08 * a) * a.sin(), 0.32 * a / PI * 0.95))
        .collect::<Vec<_>>();
    let e = q[q.len() - 1];
    let d = v(-0.98, 0.15, 0.0);
    let mut ops = vec![add(Tube::new(&q, &vec![r; q.len()], false), 0.05)];
    let l = vec![e, e + d * 0.6 + UP * 0.15, at(1.3, 7.4, PL + 0.75), at(0.2, 7.8, PL + 0.45)];
    let s = undead::spline(&l, 6);
    let loop_ =
        linspace(0.0, 2.0 * PI, 25).map(|a| at(-1.6 + 1.75 * a.cos(), 8.1 + 1.25 * a.sin(), PL + 0.35)).collect::<Vec<_>>();
    ops.push(add(Tube::new(&s, &vec![r; s.len()], false), 0.05));
    ops.push(add(Tube::new(&loop_, &vec![r; 25], false), 0.05));
    if !cfg.fdm {
        for p in [q, s, loop_] {
            ops.extend(parts::rope(&p, r));
        }
    }
    let (a, b) = (l[2], l[3]);
    for t in linspace(0.0, 1.0, cfg.choose(6, 4)) {
        // the coils of the knot
        ops.push(add(Ring(a + (b - a) * t, (b - a).unit(), r + 0.12, cfg.pick(0.27, 0.38)), 0.04));
    }
    ops
}

/// Raven on the back rim of the block, feet braced, beak open, throat hackles up.
fn raven_ops(cfg: &Cfg) -> Vec<Op> {
    let foot = BLOCK + UP * 5.6 - BF * 1.35;
    let face = v(-0.78, -0.62, 0.0).unit();
    let l = Local { c: foot, r: M3([(-face).cross(UP).unit(), -face, UP]), s: 1.12 };
    // beak: a heavy hooked upper half, a shorter lower, wide open
    // tail: a wedge
    let mut ops = vec![
        add(l.ell(v(0.0, 0.2, 1.75), v(1.0, 1.75, 1.0), rot(-28.0, 0.0, 0.0)), 0.0),
        add(l.cone(v(0.0, -0.8, 2.5), v(0.0, -1.35, 3.5), 0.8, 0.66), 0.35),
        add(l.ball(v(0.0, -1.5, 3.75), v(0.66, 0.82, 0.64)), 0.2),
        add(
            Tube::new(
                &[l.p(v(0.0, -2.0, 3.9)), l.p(v(0.0, -2.75, 4.2)), l.p(v(0.0, -3.35, 4.15))],
                &[0.42, cfg.pick(0.36, 0.5), cfg.r_feature(0.2)],
                false,
            ),
            0.08,
        ),
        add(l.cone(v(0.0, -1.95, 3.45), v(0.0, -2.75, 3.1), cfg.pick(0.36, 0.5), cfg.r_feature(0.2)), 0.08),
        add(l.cuboid(v(0.0, 2.35, 0.75), v(0.5, 1.15, cfg.pick(0.3, 0.46)), 0.2, rot(-24.0, 0.0, 0.0)), 0.2),
        add(l.cone(v(0.0, 2.0, 0.95), v(0.0, 3.65, 0.15), 0.42, cfg.pick(0.32, 0.48)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell(v(s * 0.85, 0.05, 1.95), v(0.45, 1.35, 0.85), rot(-28.0, 0.0, 0.0)), 0.1));
        for i in 0..cfg.choose(5, 3) {
            // folded flight feathers, crossing over the tail
            let q = i as f64 / cfg.choose(4, 2) as f64;
            let a = v(s * (1.05 - 0.1 * q), -0.3 + 0.25 * i as f64, 2.3 - 0.75 * q);
            let b = v(s * (0.55 + 0.1 * q), 2.9 - 0.75 * q, 0.95 - 0.35 * q);
            let m = (a + b) / 2.0 + v(s * 0.22, 0.0, 0.0);
            ops.push(add(
                Tube::new(&[l.p(a), l.p(m), l.p(b)], &[cfg.pick(0.3, 0.42), cfg.pick(0.32, 0.45), cfg.pick(0.3, 0.42)], false),
                cfg.pick(0.05, 0.12),
            ));
        }
        ops.push(add(l.sphere(v(s * 0.52, -1.75, 3.95), 0.17), 0.03));
        ops.push(add(l.cone(v(s * 0.5, 0.1, 1.0), v(s * 0.55, -0.1, 0.1), cfg.pick(0.42, 0.5), cfg.pick(0.32, 0.48)), 0.12));
        for a in (if !cfg.fdm { vec![-0.45_f64, 0.45] } else { vec![0.0] }).into_iter() {
            ops.push(add(
                l.cone(
                    v(s * 0.55, -0.1, 0.05),
                    v(s * 0.55 + 0.75 * a.sin(), -0.1 - 0.75 * a.cos(), 0.0),
                    cfg.pick(0.3, 0.45),
                    cfg.pick(0.3, 0.45),
                ),
                0.06,
            ));
        }
        ops.push(add(l.cone(v(s * 0.55, -0.1, 0.05), v(s * 0.55, 0.5, 0.0), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.06));
    }
    for i in 0..cfg.choose(5, 0) {
        // hackles
        let x = (i as f64 - 2.0) * 0.26;
        ops.push(add(l.cone(v(x, -1.45 + x.abs() * 0.4, 3.0), v(x * 1.5, -1.75 + x.abs() * 0.5, 2.25), 0.25, 0.3), 0.05));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1733;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(0.122);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 31.0), h);
    legs(cfg, &mut f);
    body(cfg, &mut f);
    belt(cfg, &mut f)?;
    hood(cfg, &mut st, &mut f)?;
    // a light grain on every surface so far
    let grain = Noise3::new(0.6, seed);
    let amp = cfg.pick(0.03, 0.015);
    f.map(|p, d| if d.abs() < 0.3 { d + amp * grain.at(p) } else { d });
    arms(cfg, &mut f)?;
    // the hood's hem lies over the shoulders: lay it on again after the arms
    f.add(
        Func(
            {
                let cfg = *cfg;
                move |p: V3| cowl_d(&cfg, p)
            },
            T.p(v(0.0, 0.0, 8.4)) - V3::splat(7.0),
            T.p(v(0.0, 0.0, 8.4)) + V3::splat(7.0),
        ),
        0.03,
    );
    axe(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let out = textured_base(DIAM, Style::Earth, seed, cfg)?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = planks(cfg, r_top, seed);
            all.extend(block_ops(cfg));
            all.extend(basket_ops(cfg));
            all.extend(post_ops(cfg));
            all.extend(noose_ops(cfg));
            all.extend(raven_ops(cfg));
            all
        },
        h,
        0.6,
    );
    g.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.05 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    g.fill_voids();
    let out = out.union(&g.to_solid()?).union(&f.to_solid()?);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
