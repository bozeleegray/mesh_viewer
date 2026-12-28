//! Ice Fisher (#1701), Medium NPC, 25 mm base: an ice fisher braced against a fish far too big for her short rod.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::folk;
use crate::kits::human;
use crate::kits::human::Swept;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::sculpt;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const HOLE: [f64; 2] = [0.7, -7.2];
const HOLE_R: f64 = 3.0;
const HS: f64 = 0.98;
const HEAD_C: V3 = v(-0.3, 2.5, 23.599999999999998);
const HEAD_R: M3 = M3([
    v(0.9828867607227297, 0.13813572576990213, -0.12186934340514748),
    v(-0.12579585423920622, 0.9866161770594801, 0.10374932395329074),
    v(0.13456975385356007, -0.08664317878840136, 0.9871088799708131),
]);
/// Lower edge of the parka round the body.
fn parka_hem(t: f64) -> f64 {
    7.3 + 0.35 * (2.0 * t + 0.4).cos() - 0.5 * t.cos()
}
static PARKA: LazyLock<Swept> = LazyLock::new(|| {
    Swept::new(
        &vec![
            [6.6, 4.2, 3.7, 0.2, 1.0],
            [9.0, 3.8, 3.3, 0.1, 1.5],
            [11.2, 3.1, 2.65, 0.0, 2.4],
            [13.5, 3.05, 2.5, -0.15, 3.3],
            [15.6, 3.15, 2.35, -0.3, 3.9],
            [17.2, 2.6, 1.95, -0.35, 3.95],
            [18.6, 1.6, 1.5, -0.35, 3.7],
        ],
        Box::new(parka_hem),
        Box::new(move |th: f64, z: f64| {
            ((11.5 - z) / 5.0).clamp(0.0, 1.0) * (0.26 * (7.0 * th + 0.8 * (2.0 * th).sin()).cos() + 0.12 * (4.0 * th).cos())
        }),
        None,
        0.8,
        0.0,
        0.9,
    )
});
const BUTT: V3 = v(-2.3, -1.6, 14.8);
const FORE: V3 = v(0.0, -4.3, 17.8);
const ROD: [V3; 43] = [
    v(-3.9, 0.3, 12.8),
    v(-3.677551020408163, 0.03556851311953354, 13.076967930029156),
    v(-3.4632653061224485, -0.21953352769679296, 13.342274052478135),
    v(-3.251020408163265, -0.4723032069970845, 13.604664723032071),
    v(-3.0346938775510206, -0.7297376093294459, 13.872886297376093),
    v(-2.8081632653061224, -0.9988338192419822, 14.155685131195337),
    v(-2.565306122448979, -1.2865889212827986, 14.461807580174929),
    v(-2.3, -1.6, 14.8),
    v(-1.999416909620991, -1.9472303206997086, 15.176093294460644),
    v(-1.6647230320699709, -2.324781341107872, 15.584256559766764),
    v(-1.3107871720116617, -2.722157434402332, 16.015743440233237),
    v(-0.9524781341107871, -3.128862973760933, 16.461807580174927),
    v(-0.6046647230320699, -3.534402332361516, 16.91370262390671),
    v(-0.28221574344023304, -3.9282798833819244, 17.36268221574344),
    v(0.0, -4.3, 17.8),
    v(0.24431486880466471, -4.649562682215743, 18.24344023323615),
    v(0.46472303206997084, -4.986297376093294, 18.7067055393586),
    v(0.6638483965014577, -5.313702623906705, 19.174927113702623),
    v(0.8443148688046647, -5.635276967930028, 19.6332361516035),
    v(1.008746355685131, -5.9545189504373175, 20.0667638483965),
    v(1.1597667638483964, -6.274927113702624, 20.460641399416915),
    v(1.3, -6.6, 20.8),
    v(1.4285714285714286, -6.93469387755102, 21.097667638483966),
    v(1.5428571428571427, -7.277551020408163, 21.37113702623907),
    v(1.6428571428571428, -7.622448979591836, 21.612536443148688),
    v(1.7285714285714286, -7.963265306122448, 21.81399416909621),
    v(1.8000000000000003, -8.293877551020406, 21.967638483965015),
    v(1.8571428571428574, -8.608163265306121, 22.06559766763848),
    v(1.9, -8.9, 22.099999999999998),
    v(1.925072886297376, -9.175801749271137, 22.059475218658893),
    v(1.9311953352769677, -9.443148688046648, 21.947230320699706),
    v(1.921865889212828, -9.697667638483965, 21.77725947521866),
    v(1.9005830903790086, -9.934985422740525, 21.563556851311958),
    v(1.8708454810495623, -10.15072886297376, 21.320116618075804),
    v(1.8361516034985421, -10.340524781341108, 21.06093294460642),
    v(1.8, -10.5, 20.8),
    v(1.7586005830903788, -10.620116618075802, 20.52390670553936),
    v(1.7075801749271138, -10.701749271137027, 20.21574344023324),
    v(1.6495626822157434, -10.75539358600583, 19.88425655976676),
    v(1.5871720116618078, -10.791545189504372, 19.538192419825073),
    v(1.5230320699708455, -10.820699708454809, 19.186297376093297),
    v(1.4597667638483967, -10.8533527696793, 18.837317784256566),
    v(1.4, -10.9, 18.5),
];
const MOUTH: V3 = v(1.0, -8.5, 9.600000000000001);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

/// Fur trim: a soft roll through pts with tufts pointing along out[i], drooping by `down`.
fn fur(cfg: &Cfg, f: &mut Field, pts: &[V3], out: &[V3], r: f64, l: f64, seed: u64, down: f64, step: f64) {
    let fd = cfg.fdm;
    let r = r.max(cfg.pick(0.45, 0.62));
    let l = l * cfg.pick(1.0, 0.7);
    f.add(Tube::new(pts, &vec![r; pts.len()], false), 0.12);
    let mut rng = Rng::new(seed);
    let (p, oo) = (pts.to_vec(), out.to_vec());
    let s = common::arclen(&p);
    let n = 3.max((s[s.len() - 1] / cfg.pick(step * 1.1, step * 1.45)) as usize);
    for row in 0..(if fd { 1 } else { 2 }) {
        for i in 0..n {
            let t = (i as f64 + 0.5 * row as f64 + rng.uniform(-0.15, 0.15)) / n as f64 * s[s.len() - 1];
            let q = V3(std::array::from_fn(|k| interp(t, &s, &p.iter().map(|r| r[k]).collect::<Vec<_>>())));
            let o = v(
                (0..3).map(|k| interp(t, &s, &oo.iter().map(|r| r[k]).collect::<Vec<_>>())).collect::<Vec<_>>()[0],
                (0..3).map(|k| interp(t, &s, &oo.iter().map(|r| r[k]).collect::<Vec<_>>())).collect::<Vec<_>>()[1],
                (0..3).map(|k| interp(t, &s, &oo.iter().map(|r| r[k]).collect::<Vec<_>>())).collect::<Vec<_>>()[2],
            )
            .unit();
            let tan = (p[(s.partition_point(|&a| a < t) as f64).min(p.len() as f64 - 1.0) as usize]
                - p[(s.partition_point(|&a| a < t) as f64 - 1.0).max(0.0) as usize]
                + V3::splat(1e-06))
            .unit();
            let d = (o * (if row == 0 { 0.75 } else { 0.4 }) - UP * down * (if row == 0 { 1.2 } else { 1.9 })
                + tan * rng.uniform(-0.3, 0.3))
            .unit();
            let a = q + o * r * 0.3;
            let m = a + d * (r + l * 0.45);
            let e = m + (d - UP * 0.35 + tan * rng.uniform(-0.3, 0.3)).unit() * l * rng.uniform(0.3, 0.55);
            f.add(Tube::new(&[a, m, e], &cfg.choose(vec![0.52, 0.5, 0.3], vec![0.7, 0.68, 0.56]), false), cfg.pick(0.14, 0.3));
        }
    }
}

/// Fur cuff: a thick roll whose surface breaks into short overlapping clumps along the axis.
fn fluff(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, rr: f64, r: f64, seed: u64) {
    let (u, vv, w) = frame(axis, UP);
    let mut rng = Rng::new(seed);
    f.add(Ring(c, w.unit(), rr, r), 0.12);
    let n = cfg.choose(13, 8);
    for row in [0.0, 1.0] {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * row) / n as f64;
            let o = u * a.cos() + vv * a.sin();
            let q = c + o * (rr + r * 0.62) + w * (0.42 * row - 0.1) * r * 2.0;
            f.add(
                Cone(q - w * r * 0.7, q + w * r * rng.uniform(0.3, 0.75) + o * 0.08, cfg.pick(0.36, 0.52), cfg.pick(0.26, 0.5)),
                0.08,
            );
        }
    }
}

/// Closed circle of points round axis and their outward directions.
fn ring(c: V3, axis: V3, r: f64, n: usize, squash: f64) -> (Vec<V3>, Vec<V3>) {
    let (u, vv, _) = frame(axis, UP);
    let aa = linspace(0.0, 2.0 * PI, n + 1).collect::<Vec<_>>();
    let oo = aa.iter().copied().map(|a| u * a.cos() + vv * a.sin() * squash).collect::<Vec<_>>();
    (oo.iter().copied().map(|o| c + o * r).collect::<Vec<_>>(), oo)
}

/// Fish of length 8 along y of L (snout at y = -3.6, back up +z); bend curves the tail sideways.
fn fish_ops(cfg: &Cfg, l: Local, bend: f64, gape: bool, tail: bool) -> Vec<Op> {
    let fd = cfg.fdm;
    let rows = vec![
        v(-3.0, 0.55, 0.62),
        v(-2.0, 0.85, 1.12),
        v(-0.8, 0.98, 1.4),
        v(0.6, 0.85, 1.2),
        v(1.9, 0.55, 0.75),
        v(2.8, 0.36, 0.45),
    ];
    let cx = |y: f64| bend * (y + 0.5).max(0.0).powi(2) * 0.1;
    let at = |y: f64| {
        (
            interp(y, &rows.iter().map(|r| r[0]).collect::<Vec<_>>(), &rows.iter().map(|r| r[1]).collect::<Vec<_>>()),
            interp(y, &rows.iter().map(|r| r[0]).collect::<Vec<_>>(), &rows.iter().map(|r| r[2]).collect::<Vec<_>>()),
        )
    };
    let side =
        |s: f64, y: f64, z: f64, o: f64| l.p(v(cx(y) + s * at(y).0 * o * 0.03_f64.max(1.0 - (z / at(y).1).powi(2)).sqrt(), y, z));
    let mut ops =
        linspace(-2.9, 2.8, 11).map(|y| add(l.ball(v(cx(y), y, 0.0), v(at(y).0, 0.95, at(y).1)), 0.4)).collect::<Vec<_>>();
    let tk = cfg.pick(0.34, 0.5) / l.s;
    if tail {
        for z in [-1.15_f64, -0.6, 0.0, 0.6, 1.15] {
            ops.push(add(l.cone(v(cx(2.7), 2.7, z * 0.2), v(cx(4.1), 4.1 - 0.35 * (1.15 - z.abs()), z), tk, tk), 0.12));
        }
    }
    for i in 0..5 {
        // low dorsal fin
        let y = -1.2 + 0.5 * i as f64;
        ops.push(add(l.cone(v(cx(y), y, at(y).1 - 0.2), v(cx(y), y + 0.55, at(y).1 + 0.5 - 0.07 * i as f64), tk, tk), 0.12));
    }
    for s in [-1.0, 1.0] {
        ops.push(add(Sphere(side(s, -2.35, 0.38, 0.88), (0.36 * l.s).max(cfg.pick(0.0, 0.42))), 0.04));
        if !fd {
            ops.push(sub(Sphere(side(s, -2.4, 0.4, 1.32), 0.15 * l.s), 0.03));
        }
        let g = linspace(-0.85, 0.85, 7).map(|z| side(s, -1.45 + 0.4 * (1.0 - z * z), z, 1.03)).collect::<Vec<_>>();
        ops.push(sub(Tube::new(&g, &vec![cfg.pick(0.14, 0.18); 7], false), 0.05));
        if gape {
            ops.push(add(
                Tube::new(
                    &[side(s, -1.0, -0.4, 0.9), side(s, -0.3, -0.55, 1.3), side(s, 0.35, -0.75, 1.55)],
                    &(if !fd { vec![0.42, 0.4, 0.34] } else { vec![0.55; 3] }),
                    false,
                ),
                0.1,
            ));
        }
        for i in 0..(if fd { 0 } else { 6 }) {
            // rows of scales
            for j in 0..4 {
                let (y, z) = (-0.6 + 0.5 * i as f64 + 0.25 * (j % 2) as f64, 0.72 - 0.42 * j as f64);
                if z.abs() < 0.85 * at(y).1 {
                    ops.push(sub(
                        Tube::new(
                            &[-1.0_f64, 0.0, 1.0]
                                .into_iter()
                                .map(|q| side(s, y - 0.16 * q.abs(), z + 0.17 * q, 1.03))
                                .collect::<Vec<_>>(),
                            &vec![0.08 * l.s; 3],
                            false,
                        ),
                        0.03,
                    ));
                }
            }
        }
    }
    if gape {
        // jaws wide open round the line
        ops.push(add(l.ell(v(0.0, -2.95, 0.6), v(0.8, 0.95, 0.55), rot(-14.0, 0.0, 0.0)), 0.25));
        ops.push(add(l.ell(v(0.0, -2.95, -0.62), v(0.76, 1.1, 0.52), rot(16.0, 0.0, 0.0)), 0.25));
        ops.push(sub(
            Union(
                vec![
                    Box::new(l.cone(v(-2.0, -4.3, -0.03), v(2.0, -4.3, -0.03), 0.62, 0.62)),
                    Box::new(l.cone(v(-2.0, -3.5, -0.03), v(2.0, -3.5, -0.03), 0.4, 0.4)),
                    Box::new(l.cone(v(-2.0, -2.8, -0.03), v(2.0, -2.8, -0.03), 0.2, 0.2)),
                ],
                0.3,
            ),
            0.1,
        ));
    } else {
        for s in [-1.0, 1.0] {
            ops.push(sub(
                l.cone(v(s * 0.75, -2.95, -0.3), v(0.0, -3.75, -0.12), cfg.pick(0.12, 0.17), cfg.pick(0.12, 0.17)),
                0.03,
            ));
        }
    }
    ops
}

fn f_rod(cfg: &Cfg, f: &mut Field) {
    let n = ROD.len();
    f.add(Tube::new(&ROD, &linspace(cfg.pick(0.55, 0.66), cfg.pick(0.42, 0.55), n).collect::<Vec<_>>(), false), 0.05);
    f.add(Sphere(ROD[0], 0.8), 0.1);
    for i in [24.0, 30.0, 36.0, n as f64 - 1.0] {
        // line guides
        let t = (ROD[(i + 1.0).min(n as f64 - 1.0) as usize] - ROD[(i - 1.0) as usize]).unit();
        f.add(Ring(ROD[i as usize], t.unit(), cfg.pick(0.5, 0.52), cfg.pick(0.24, 0.32)), 0.05);
    }
    // reel: a wooden drum under the rod between the hands, wound with line
    let c = (BUTT + FORE) / 2.0 + v(0.75, -0.75, -0.95);
    let a = v(1.0, 0.6, -0.1).unit();
    for (s, r) in [(-0.75, 1.15), (0.75, 1.15)] {
        f.add(sculpt::disc(c + a * (s - 0.28), c + a * (s + 0.28), r, r, 0.1), 0.04);
    }
    f.add(Cone(c - a * 0.5, c + a * 0.5, 0.75, 0.75), 0.04);
    f.add(Cone(c + a * 0.9, c + a * 1.5 + v(0.0, 0.0, 0.0), 0.36, 0.36), 0.05);
    f.add(Cone(c + a * 1.35, c + a * 1.4 - UP * 0.8, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.05);
    f.add(Cone((BUTT + FORE) / 2.0, c, 0.45, 0.45), 0.1);
    // taut line
    let e = MOUTH + v(-0.35, 0.9, -2.3).unit() * 1.6;
    f.add(Cone(ROD[ROD.len() - 1], e, cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.06);
}

/// The fish coming up through the hole, mouth open, with the splash round it.
fn catch(cfg: &Cfg, f: &mut Field) {
    let ax = v(-0.35, 0.9, -2.3).unit(); // from snout to tail
    let back = v(0.25, 1.0, 0.3).unit();
    let back = (back - ax * back.dot(ax)).unit();
    let l = Local { c: MOUTH + ax * 4.6, r: M3([ax.cross(back), ax, back]), s: 1.38 };
    f.apply_ops(&fish_ops(cfg, l, 0.0, true, false));
    let mut rng = Rng::new(5);
    let n = cfg.choose(11, 7);
    for i in 0..n {
        // splash: curling tongues of water, some with a drop at the end
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let o = v(a.cos(), a.sin(), 0.0);
        let b = folk::at(HOLE[0], HOLE[1], 0.2) + o * 2.35;
        let h = rng.uniform(1.6, 3.1) * (if o[1] > 0.4 { 0.75 } else { 1.0 });
        let p =
            undead::spline(&[b - UP * 0.4, b + o * 0.1 + UP * h * 0.55, b + o * 0.75 + UP * h, b + o * 1.25 + UP * h * 0.93], 5);
        f.add(
            Tube::new(
                &p,
                &linspace(0.0, 1.0, 16)
                    .map(|t| interp(t, &[0.0, 0.5, 1.0], &cfg.choose(vec![0.75, 0.5, 0.3], vec![0.85, 0.62, 0.52])))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.3,
        );
        f.add(Sphere(p[p.len() - 1], rng.uniform(0.38, 0.5) + cfg.pick(0.0, 0.12)), 0.1);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (sx, ank, fwd, kd) in [
        (1.0, folk::at(3.6, -1.7, 1.2), v(0.35, -1.0, 0.0), v(0.35, -1.0, 0.1)),
        (-1.0, folk::at(-3.4, 1.2, 1.2), v(-0.55, -1.0, 0.0), v(-0.7, -1.0, 0.1)),
    ] {
        let hip = folk::at(1.5 * sx, 1.2, 9.4);
        let (k, a) = place::two_bone(hip, ank, 4.9, 4.7, kd);
        let s = (a - k).unit();
        let ff = fwd.unit();
        f.add(Union(vec![Box::new(Cone(hip, k, 1.75, 1.3)), Box::new(Cone(k, a, 1.25, 1.0))], 0.3), 0.3);
        let top = k + s * 1.7;
        f.add(
            Union(
                vec![
                    Box::new(Cone(top, a, 1.35, 1.15)),
                    Box::new(Ellipsoid(a - ff * 0.15 - UP * 0.2, v(1.2, 1.25, 1.15), M3::ID)),
                    Box::new(Cone(a + ff * 0.8 - UP * 0.25, a + ff * 2.3 - UP * 0.45, 1.1, 0.95)),
                ],
                0.4,
            ),
            0.12,
        );
        let side = ff.cross(UP);
        f.add(Union(vec![Box::new(Cuboid(a + ff * 1.0 - UP * 1.05, v(1.2, 2.5, 0.3), 0.28, M3([side, ff, UP])))], 0.1), 0.05);
        let (p, o) = ring(top, -s, 1.35, 20, 1.0);
        fur(cfg, f, &p, &o, 0.55, 0.95, (11.0 + sx) as u64, 0.7, 0.75);
        for t in [0.42, 0.72] {
            // thong round the boot, crossed
            let c = top + (a - top) * t;
            for q in [-0.35, 0.35] {
                f.add(Ring(c, (s + side * q).unit(), 1.27, cfg.pick(0.24, 0.36)), 0.05);
            }
        }
        if !cfg.fdm {
            // seam over the toe
            f.sub(
                Tube::new(
                    &[-0.7_f64, 0.0, 0.7]
                        .into_iter()
                        .map(|x| a + ff * 2.9 - UP * 0.1 + side * x + ff * (0.25 - 0.5 * x.abs()))
                        .collect::<Vec<_>>(),
                    &vec![0.1; 3],
                    false,
                ),
                0.05,
            );
        }
    }
}

fn parka(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(&*PARKA, 0.1);
    let aa = linspace(0.0, 360.0, 37).map(|t| t.to_radians()).collect::<Vec<_>>();
    let (mut p, mut o) = (vec![], vec![]);
    for a in aa.iter().copied() {
        let z = parka_hem(a) + 0.35;
        let d = v(a.sin(), -a.cos(), 0.0);
        let q = f.surface_point(PARKA.axis(z), d, 5.2).ok_or("no surface here")?;
        p.push(q);
        o.push(d);
    }
    fur(cfg, f, &p, &o, 0.6, 1.1, 3, 0.8, 0.75);
    // belt
    for z in [11.6] {
        let bb = linspace(0.0, 360.0, 41)
            .map(|a| PARKA.on(f, a, z, 4.5).0.ok_or_else(|| "no surface here".into()))
            .collect::<Result<Vec<_>>>()?;
        for dz in [-0.3, 0.3] {
            f.add(
                Tube::new(&bb.iter().copied().map(|b| b + UP * dz).collect::<Vec<_>>(), &vec![cfg.pick(0.42, 0.5); 41], false),
                0.2,
            );
        }
    }
    let (q, n) = PARKA.on(f, 0.0, 11.6, 6.5);
    let q = q.ok_or("no surface here")?;
    let m = place::frame(n, UP);
    f.add(Cuboid(q, v(0.95, 0.95, 0.35), 0.15, m), 0.04);
    if !cfg.fdm {
        f.sub(Cuboid(q + n * 0.3, v(0.5, 0.5, 0.3), 0.1, m), 0.03);
    }
    // woven band of triangles round the skirt of the parka and toggles down the front (resin)
    if !cfg.fdm {
        for i in 0..26 {
            let a0 = i as f64 * 360.0 / 26.0;
            let pts = [(a0, 9.0), (a0 + 6.9, 10.0), (a0 + 13.8, 9.0)]
                .into_iter()
                .map(|(a, z)| PARKA.on(f, a, z, 5.2).0.ok_or_else(|| "no surface here".into()))
                .collect::<Result<Vec<_>>>()?;
            f.sub(Tube::new(&pts, &vec![0.13; 3], false), 0.04);
        }
    }
    for z in [13.4, 15.2] {
        let (q, n) = PARKA.on(f, 2.0, z, 6.5);
        let q = q.ok_or("no surface here")?;
        f.add(
            Cone(q - v(0.75, 0.0, 0.0) + n * 0.15, q + v(0.75, 0.0, 0.0) + n * 0.15, cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)),
            0.05,
        );
    }
    // fish knife in a sheath on her right hip
    let (q, n) = PARKA.on(f, -72.0, 11.4, 6.5);
    let q = q.ok_or("no surface here")?;
    let t = n.cross(UP).unit();
    let e = q + n * 0.45;
    f.add(Cone(e + UP * 0.1, e - UP * 3.1 + t * 0.6, 0.72, 0.42), 0.08);
    f.add(Ring(e, UP, 0.62, cfg.pick(0.25, 0.32)), 0.05);
    f.add(Cone(e + UP * 0.3, e + UP * 2.0 - t * 0.35, 0.46, 0.52), 0.05);
    f.add(Sphere(e + UP * 2.1 - t * 0.35, 0.6), 0.08);
    Ok(())
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let (pd1, pd2) = ((ROD[10] - ROD[4]).unit(), (ROD[17] - ROD[11]).unit());
    let _up1 = (pd1.cross(v(0.0, 0.0, 1.0)) * -0.4 + v(0.0, 0.6, 0.35)).unit();
    for (sx, s, g, pd) in [(-1.0, folk::at(-3.0, 3.5, 16.4), BUTT, pd1), (1.0, folk::at(2.4, 3.4, 16.4), FORE, pd2)] {
        let vv = if sx < 0.0 { v(sx * 0.8, 0.75, 0.1) } else { v(0.85, 0.55, 0.15) };
        let vv = (vv - pd * vv.dot(pd)).unit();
        let w0 = g + vv * 1.35;
        let (e, w) = place::two_bone(s, w0, 4.5, 4.3, v(sx * 1.0, 0.75, -0.75));
        let d = (w - e).unit();
        f.add(
            Union(
                vec![
                    Box::new(Sphere(s, 1.75)),
                    Box::new(Cone(s, e, 1.6, 1.4)),
                    Box::new(Sphere(e, 1.45)),
                    Box::new(Cone(e, w - d * 0.6, 1.4, 1.2)),
                ],
                0.35,
            ),
            0.45,
        );
        for t in [0.35, 0.7] {
            f.sub(Ring(s + (e - s) * t, ((e - s).unit() + d * 0.35).unit(), 1.72, 0.24), 0.22);
        }
        fluff(cfg, f, w - d * 0.75, d, 0.95, 0.62, (21.0 + sx) as u64);
        if sx < 0.0 {
            // mitten closed round the rod
            f.add(
                Union(
                    vec![
                        Box::new(Cone(w - d * 0.4, g + vv * 0.75, 0.95, 1.05)),
                        Box::new(Ellipsoid(g + vv * 0.35, v(1.15, 1.2, 1.35), place::frame(pd, vv))),
                        Box::new(Ellipsoid(g - vv * 0.5, v(0.95, 0.85, 1.25), place::frame(pd, vv))),
                    ],
                    0.4,
                ),
                0.12,
            );
            let u = pd.cross(vv);
            f.add(
                Tube::new(
                    &[g + vv * 0.7 + pd * 0.9, g + u * 1.0 + pd * 1.35, g - vv * 0.5 + pd * 1.35 + u * 0.4],
                    &[0.62, 0.58, 0.55],
                    false,
                ),
                0.12,
            );
            f.add(Tube::new(&[g - u * 1.0 + pd * 1.35, g + pd * 1.5, g - vv * 0.4 + pd * 1.4], &[0.5, 0.55, 0.5], false), 0.12);
        } else {
            f.add(Cone(w - d * 0.6, g + vv * 0.9, 0.72, 0.62), 0.12);
            f.apply_ops(&human::grip_ops(cfg, g, pd, vv, 0.56, 1.08, 1.0, 245.0, true));
            // the pulled-off mitten swings from the cuff on its cord
            let a = w - d * 0.9 + v(1.0, 0.1, -0.5);
            let c = a + v(0.95, 0.5, -2.9);
            f.add(
                Tube::new(&undead::spline(&[a, a + v(0.5, 0.1, -0.7), c + UP * 1.0], 5), &vec![cfg.pick(0.36, 0.54); 11], false),
                0.08,
            );
            let r = rot(8.0, -14.0, 25.0);
            f.add(
                Union(
                    vec![
                        Box::new(Ellipsoid(c - UP * 1.2, v(1.0, 0.62, 1.5), r)),
                        Box::new(Cone(c + UP * 0.5, c - UP * 0.3, 0.72, 0.8)),
                        Box::new(Cone(c + r * v(-0.7, 0.0, -0.6), c + r * v(-1.45, 0.0, -1.5), 0.5, 0.46)),
                    ],
                    0.25,
                ),
                0.08,
            );
            fluff(cfg, f, c + UP * 0.3, -UP, 0.62, 0.5, 4);
        }
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let fd = cfg.fdm;
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(folk::at(-0.3, 3.6, 17.6), l.p(v(0.0, 0.2, -1.4)), 1.35, 1.1), 0.3);
    // hood: a deep shell, cut open in front
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, 0.75, 0.35), v(2.75, 2.75, 2.95))),
                Box::new(l.cone(v(0.0, 1.0, -0.9), v(0.0, 1.0, -2.6), 2.35, 2.0)),
                Box::new(l.ball(v(0.0, 2.9, 1.7), v(1.0, 1.1, 1.0))),
            ],
            0.6,
        ),
        0.35,
    );
    f.sub(
        Union(
            vec![
                Box::new(l.ball(v(0.0, -1.7, -0.1), v(1.95, 2.3, 2.3))),
                Box::new(l.cone(v(0.0, -3.4, -0.1), v(0.0, -1.0, -0.1), 2.0, 1.9)),
            ],
            0.3,
        ),
        0.15,
    );
    f.add(l.ball(v(0.0, -0.1, 0.3), v(1.85, 2.0, 2.1)), 0.1);
    f.add(l.ball(v(0.0, -0.75, -0.75), v(1.5, 1.35, 1.4)), 0.5);
    f.add(l.ball(v(0.0, -1.55, -1.75), v(0.6, 0.5, 0.45)), 0.4); // small chin
    for sx in [-1.0, 1.0] {
        f.sub(l.ball(v(sx * 0.72, -2.2, 0.02), v(0.5, 0.36, 0.42)), 0.2); // sockets
        f.add(l.ball(v(sx * 0.95, -1.55, -0.72), v(0.62, 0.55, 0.5)), 0.25); // cheeks pushed up by the grin
        f.add(l.ball(v(sx * 0.7, -1.78, 0.02), v(0.42, 0.32, 0.42)), 0.03); // wide open eyes
        if !fd {
            f.sub(l.sphere(v(sx * 0.66, -2.17, 0.0), 0.17), 0.02);
            f.add(
                Tube::new(
                    &linspace(-80.0, 80.0, 9)
                        .map(|t| t.to_radians())
                        .map(|a| l.p(v(sx * (0.7 + 0.47 * a.sin()), -1.95 + 0.12 * a.sin().abs() * 1.5, 0.03 + 0.44 * a.cos())))
                        .collect::<Vec<_>>(),
                    &vec![0.12; 9],
                    false,
                ),
                0.03,
            );
        }
        f.add(
            Tube::new(
                &[l.p(v(sx * 0.28, -2.02, 0.72)), l.p(v(sx * 0.75, -1.98, 0.95)), l.p(v(sx * 1.25, -1.62, 0.72))],
                &vec![cfg.pick(0.17, 0.32); 3],
                false,
            ),
            0.08,
        );
    }
    f.add(l.cone(v(0.0, -1.95, 0.0), v(0.0, -2.28, -0.5), 0.2, 0.3), 0.14);
    f.add(l.sphere(v(0.0, -2.33, -0.55), 0.3), 0.08);
    // shouting for joy: open mouth with the upper teeth
    f.add(l.ball(v(0.0, -1.7, -1.25), v(0.85, 0.42, 0.6)), 0.25);
    f.sub(
        Union(
            vec![
                Box::new(l.ball(v(0.0, -2.2, -1.25), v(0.66, 0.6, 0.2))),
                Box::new(l.ball(v(0.0, -2.2, -1.42), v(0.45, 0.6, 0.36))),
            ],
            0.15,
        ),
        0.06,
    );
    if !fd {
        f.add(l.cuboid(v(0.0, -1.82, -1.12), v(0.46, 0.12, 0.11), 0.05, M3::ID), 0.03);
        f.add(l.ball(v(0.0, -1.75, -1.62), v(0.3, 0.2, 0.13)), 0.04);
    }
    // fringe and two locks blown out of the hood
    let rr = cfg.choose((0.4, 0.28), (0.6, 0.5));
    for (x0, x1, z1) in cfg.choose(vec![(-0.9, -1.5, 0.35), (0.6, 1.45, 0.3)], vec![(-0.9, -1.4, 0.4)]).into_iter() {
        f.add(
            Tube::new(
                &undead::spline(&[l.p(v(x0 * 0.3, -1.7, 1.75)), l.p(v(x0, -1.95, 1.3)), l.p(v(x1, -1.65, z1))], 5),
                &linspace(rr.0, rr.1, 11).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
    for sx in [-1.0, 1.0] {
        // braids over the collar
        let p = undead::spline(
            &[
                l.p(v(sx * 1.55, -1.1, -1.0)),
                l.p(v(sx * 1.6, -1.65, -2.4)),
                l.p(v(sx * 1.5, -1.75, -3.7)),
                l.p(v(sx * 1.7, -1.6, -5.0)),
            ],
            5,
        );
        for i in 1..15 {
            let o = 0.17 * (-1.0_f64).powf(i as f64);
            f.add(Sphere(p[i] + v(o, 0.0, 0.0), cfg.pick(0.44, 0.6) - 0.008 * i as f64), 0.06);
        }
        f.add(Ring(p[p.len() - 2], (p[p.len() - 1] - p[p.len() - 3]).unit(), 0.36, cfg.pick(0.26, 0.32)), 0.04);
        f.add(Cone(p[p.len() - 1], p[p.len() - 1] - UP * 0.75, 0.42, cfg.pick(0.22, 0.5)), 0.06);
    }
    // slit goggles pushed up on the brow of the hood
    let g = |a: f64, z: f64, r: f64| l.p(v(r * a.sin(), 0.1 - (r + 0.05) * a.cos(), z - 0.35 * a.cos() * 0.0));
    let aa = linspace(-0.95, 0.95, 13).collect::<Vec<_>>();
    let zg: f64 = 1.62;
    for dz in [-0.26, 0.0, 0.26] {
        f.add(
            Tube::new(
                &aa.iter().copied().map(|a| g(a, zg + dz, 2.12)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.36, 0.45); 13],
                false,
            ),
            0.1,
        );
    }
    for sx in [-1.0, 1.0] {
        f.sub(
            Tube::new(
                &[0.2, 0.42, 0.64].into_iter().map(|a| g(sx * a, zg, 2.5)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.15, 0.2); 3],
                false,
            ),
            0.03,
        );
    }
    // ruff
    let n = cfg.choose(30, 17);
    let mut rng = Rng::new(9);
    let c = |a: f64, r: f64, y: f64| l.p(v(r * 1.0 * a.sin(), y, -0.1 + r * 1.14 * a.cos()));
    let aaaa = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>();
    f.add(
        Tube::new(&aaaa.iter().copied().map(|a| c(a, 2.35, -1.0)).collect::<Vec<_>>(), &vec![cfg.pick(0.7, 0.75); 41], false),
        0.15,
    );
    for (row, (r0, y0, r1, y1)) in [(2.35, -1.35, 3.15, -1.45), (2.5, -1.0, 3.4, -0.75), (2.5, -0.7, 3.2, -0.05)]
        .into_iter()
        .take(cfg.choose(3, 2))
        .enumerate()
    {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * row as f64) / n as f64 + rng.uniform(-0.05, 0.05);
            let b = a + rng.uniform(-0.09, 0.09);
            if fd && row == 0 && a.cos() < -0.45 {
                // keep the chin clear
                continue;
            }
            let r2 = r1 + rng.uniform(-0.2, 0.2) - 0.35 * 0.0_f64.max(-a.cos()).powi(2);
            f.add(
                Tube::new(
                    &[c(a, r0, y0), c(a, (r0 + r2) / 2.0, (y0 + y1) / 2.0 - 0.15), c(b, r2, y1)],
                    &cfg.choose(vec![0.5, 0.46, 0.27], vec![0.68, 0.64, 0.54]),
                    false,
                ),
                0.1,
            );
        }
    }
    st.crown = l.p(v(0.0, 0.0, 3.3))[2] - 3.2;
}

/// Ice auger left standing in the ice: a screw, a shaft with a crank, a knob on top.
fn auger(cfg: &Cfg, f: &mut Field) {
    let a = folk::at(-8.0, -3.9, 0.0);
    let ax = v(-0.03, 0.05, 1.0).unit();
    let p = |z: f64, o: V3| a + ax * z + v(o[0], o[1], o[2]);
    let r = cfg.pick(0.5, 0.62);
    f.add(Cone(p(-0.4, v(0.0, 0.0, 0.0)), p(8.6, v(0.0, 0.0, 0.0)), r, r), 0.05);
    let n = 60;
    let qq = (0..n + 1)
        .map(|i| p(0.1 + 4.6 * i as f64 / n as f64, v(1.0 * (i as f64 * 0.42).cos(), 1.0 * (i as f64 * 0.42).sin(), 0.0)))
        .collect::<Vec<_>>();
    f.add(Tube::new(&qq, &vec![cfg.pick(0.34, 0.42); n + 1], false), 0.05);
    f.add(
        Tube::new(
            &qq.iter()
                .copied()
                .enumerate()
                .map(|(i, q)| q * 0.45 + p(0.1 + 4.6 * i as f64 / n as f64, v(0.0, 0.0, 0.0)) * 0.55)
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.34, 0.45); n + 1],
            false,
        ),
        0.08,
    );
    f.add(sculpt::disc(p(4.9, v(0.0, 0.0, 0.0)), p(5.7, v(0.0, 0.0, 0.0)), 0.85, 0.85, 0.1), 0.05);
    let u = v(-0.35, 1.0, 0.0).unit();
    let b = p(8.6, v(0.0, 0.0, 0.0));
    let pp = vec![b, b + u * 2.1, b + u * 2.1 + ax * 3.1, b + ax * 3.1];
    f.add(
        Tube::new(
            &{
                let mut all: Vec<V3> = pp;
                all.extend(vec![b + ax * 4.9]);
                all
            },
            &vec![r; 5],
            false,
        ),
        0.08,
    );
    f.add(Cone(b + u * 2.1 + ax * 0.9, b + u * 2.1 + ax * 2.2, 0.82, 0.82), 0.05);
    f.add(Ellipsoid(b + ax * 5.3, v(1.15, 1.15, 0.8), M3::ID), 0.08);
}

/// Three-legged stool knocked over behind her.
fn stool(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: folk::at(4.6, 7.9, 3.0), r: rot(0.0, 0.0, 14.0) * rot(0.0, 84.0, 0.0) * rot(0.0, 0.0, 63.0), s: 1.0 };
    f.add(sculpt::disc(l.p(v(0.0, 0.0, -0.5)), l.p(v(0.0, 0.0, 0.5)), 2.5, 2.5, 0.25), 0.05);
    if !cfg.fdm {
        for r in [0.8, 1.5, 2.1] {
            f.sub(Ring(l.p(v(0.2, 0.0, 0.58)), l.r.0[2].unit(), r, 0.13), 0.04);
        }
    }
    for i in 0..3 {
        let t = 2.0 * PI * i as f64 / 3.0;
        let o = v(t.cos(), t.sin(), 0.0);
        f.add(l.cone(o * 1.5, o * 2.2 - v(0.0, 0.0, 4.9), 0.6, 0.55), 0.1);
    }
}

fn snow_and_ice(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(4.5, 71), Noise2::new(1.3, 72), Noise2::new(5.5, 77));
    let mut rng = Rng::new(12);
    let mut cracks: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
    for mut a in [0.35_f64, 1.5, 2.55, 3.6, 5.5] {
        // jagged cracks running out from the hole
        let (mut p, mut pts) =
            (HOLE.iter().copied().zip([a.cos(), a.sin()]).map(|(t, w)| t + 2.6 * w).collect::<Vec<_>>(), vec![]);
        pts.push(p.clone());
        for _ in 0..9 {
            a += rng.uniform(-0.45, 0.45);
            p = [p[0] + 2.0 * a.cos(), p[1] + 2.0 * a.sin()].to_vec();
            pts.push(p.clone());
        }
        cracks.extend(pts.windows(2).map(|w| (w[0].clone(), w[1].clone())));
        let q = pts[3].clone();
        let b = a + 0.9;
        cracks.push((q.clone(), q.iter().copied().zip([b.cos(), b.sin()]).map(|(t, w)| t + 3.2 * w).collect::<Vec<_>>()));
    }
    let top = {
        let cfg = *cfg;
        let cracks = cracks.clone();
        move |pt: V3| {
            let (x, y) = (pt[0], pt[1]);
            let r = x.hypot(y);
            let t = 0.95 + 0.05 * n2.at(x, y);
            let drift = (n3.at(x, y) * 1.4 + 0.35 * f64::from(y > -99.0) + 0.06 * y - 0.25).clamp(0.0, 1.0);
            let mut t = t + 0.75 * drift * drift * (3.0 - 2.0 * drift) + 0.08 * n1.at(x, y);
            for (a, b) in cracks.iter() {
                let ab = b.iter().copied().zip(a.iter().copied()).map(|(w, h)| w - h).collect::<Vec<_>>();
                let s = (((x - a[0]) * ab[0] + (y - a[1]) * ab[1]) / ab.iter().zip(&ab).map(|(a, b)| a * b).sum::<f64>())
                    .clamp(0.0, 1.0);
                let e = (x - a[0] - s * ab[0]).hypot(y - a[1] - s * ab[1]);
                t = t - cfg.pick(0.4, 0.35) * (1.0 - e / cfg.pick(0.28, 0.4)).clamp(0.0, 1.0);
            }
            let dh = (x - HOLE[0]).hypot(y - HOLE[1]);
            let ang = (y - HOLE[1]).atan2(x - HOLE[0]);
            let edge = HOLE_R + 0.22 * (5.0 * ang).sin() + 0.14 * (9.0 * ang + 1.0).sin();
            let water = 0.18 + 0.12 * (dh * 3.4).cos();
            let w = ((edge - dh) / 0.3).clamp(0.0, 1.0);
            let t = t * (1.0 - w) + water * w;
            let e = ((r_top - 0.2 - r) / 2.4).clamp(0.0, 1.0);
            let t = (if dh < HOLE_R + 0.6 { t.min(0.95) } else { t }) * (0.3 + 0.7 * e * (2.0 - e));
            (0.7 * (pt[2] - 3.2 - t)).max(r - r_top - 1.0)
        }
    };
    f.add(Func(top, folk::at(-r_top - 1.0, -r_top - 1.0, -0.7), folk::at(r_top + 1.0, r_top + 1.0, 2.6)), 0.0);
    for (a, tilt, s) in
        [(0.1_f64, 24.0, 1.1), (1.05, 18.0, 0.9), (2.1, 22.0, 1.0), (3.05, 26.0, 1.15), (4.2, 20.0, 0.85), (5.4, 24.0, 1.0)]
    {
        // slabs heaved up round the hole
        let c = folk::at(HOLE[0], HOLE[1], 1.05) + v(a.cos(), a.sin(), 0.0) * 3.35;
        let rr = rot(0.0, 0.0, a.to_degrees()) * rot(rng.uniform(-8.0, 8.0), -tilt, rng.uniform(-25.0, 25.0));
        f.add(Cuboid(c, v(0.75 * s, 1.15 * s, 0.42), 0.1, rr), 0.05);
    }
    // the morning's catch, frozen stiff in a stack
    for (c, rz, rx, b) in [
        (folk::at(8.7, -1.2, 1.6), 8.0, 0.0, 0.5),
        (folk::at(6.9, 2.6, 1.75), 52.0, 0.0, -0.6),
        (folk::at(8.2, 1.2, 2.85), -20.0, 8.0, 0.7),
    ] {
        let rr = rot(rx, 0.0, rz) * rot(0.0, 78.0, 0.0);
        f.apply_ops(&fish_ops(cfg, Local { c, r: rr, s: 0.92 }, b, false, true));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(folk::at(-r, -r, -0.7), folk::at(r, r, 26.0), cfg.vox(0.125));
    snow_and_ice(cfg, &mut f, r_top);
    catch(cfg, &mut f);
    stool(cfg, &mut f);
    auger(cfg, &mut f);
    legs(cfg, &mut f);
    parka(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f);
    f_rod(cfg, &mut f);
    f.map(|_p, d| d - cfg.pick(0.0, 0.03));
    figure(place::finish(cfg, f, DIAM)?, &[("crown", st.crown)])
}
