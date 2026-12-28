//! Tomb Robber (#1756), Small NPC, 25 mm base: a goblin woman on tiptoe at an altar plinth, lifting a cat idol off its
//! plate with her left hand while the right lowers a bag of sand into its place, tongue between her teeth.
use crate::kits::monster;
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
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::goblin;
use crate::kits::human;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::prims::Diff;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const TURN: f64 = 35.0;
/// flagstone tops above the base top
const FLOOR: f64 = 0.4;
const PLINTH: V3 = v(0.0, -5.3, 3.6);
/// plinth top above FLOOR
const TOP: f64 = 7.75;
const PELVIS: V3 = v(0.0, 3.5, 11.2);
static T: LazyLock<Local> = LazyLock::new(|| Local { c: PELVIS, r: rot(27.0, 0.0, 0.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: at(0.1, -0.5, 15.2), r: rot(3.0, 0.0, 6.0), s: 1.08 });
const BAG_HAND: V3 = v(-1.15, -5.0, 14.45);
const IDOL_HAND: V3 = v(3.55, -4.3, 14.05);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    arms: Pair<(V3, V3, V3, V3)>,
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn trunk() -> impl Prim + 'static {
    Union(
        vec![
            Box::new(T.ball(v(0.0, 0.15, 0.0), v(1.85, 1.5, 1.25))),
            Box::new(T.ball(v(0.0, -0.15, 1.5), v(1.6, 1.4, 1.3))),
            Box::new(T.ball(v(0.0, -0.05, 3.0), v(1.9, 1.5, 1.6))),
            Box::new(T.ball(v(0.0, 0.35, 3.9), v(1.85, 1.25, 1.0))),
        ],
        0.6,
    )
}

/// Surface point and normal at torso height z, deg from the front toward her left.
fn on_trunk(f: &Field, z: f64, deg: f64, t_max: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.1, z)), T.r * v(a.sin(), -a.cos(), 0.0), t_max).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Local frame on a surface: y outward, z along the trunk.
fn surf(q: V3, n: V3) -> Local {
    let n = n.unit();
    let t = T.r.0[2].cross(n).unit();
    Local { c: q, r: M3([-t, n, (-t).cross(n)]), s: 1.0 }
}

/// Baggy breeches tied below the knee, bare shins with cloth wraps, long feet up on the toes.
fn legs(cfg: &Cfg, f: &mut Field) {
    for (hip, ankle, side, pole, fwd) in [
        (T.p(v(-0.85, 0.2, -0.75)), at(-1.5, 2.3, 2.6), -1.0, v(-0.45, -1.0, 0.1), (-0.12, -1)),
        (T.p(v(0.85, 0.2, -0.75)), at(1.75, 6.3, 2.7), 1.0, v(0.5, -1.0, 0.1), (0.3, -1)),
    ] {
        let (k, aa) = place::two_bone(hip, ankle, 3.6, 3.6, pole);
        let d = (aa - k).unit();
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, k, 1.4, 1.1)),
                    Box::new(Cone(k, k + d * 0.7, 1.1, 1.0)),
                    Box::new(Cone((hip + k) / 2.0 + UP * -0.25, k, 1.3, 1.05)),
                ],
                0.5,
            ),
            0.35,
        );
        let tie = k + d * 0.95;
        f.add(Ring(tie, d.unit(), 0.72, cfg.pick(0.26, 0.36)), 0.12);
        let b = d.cross(UP).unit();
        let out = b.cross(d).unit();
        for i in 0..cfg.choose(8, 0) {
            // gathers above the tie
            let a = i as f64 * PI / 4.0;
            let r = b * a.cos() + out * a.sin();
            f.sub(Cone(tie - d * 0.2 + r * 1.02, tie - d * 1.35 + r * 1.3, 0.16, 0.08), 0.16);
        }
        for (s0, tilt) in [(0.3, 0.3), (0.62, -0.25)] {
            // drag folds behind the knee and on the thigh
            let c = hip + (k - hip) * s0;
            let aa2 = linspace(-1.4, 1.4, 11).collect::<Vec<_>>();
            let u = (k - hip).unit();
            let m = u.cross(v(1.0, 0.0, 0.0)).unit();
            let w = u.cross(m);
            townsfolk::fold_path(
                f,
                &aa2.iter().copied().map(|a| c + u * tilt * a).collect::<Vec<_>>(),
                &aa2.iter().copied().map(|a| m * a.cos() + w * a.sin()).collect::<Vec<_>>(),
                0.3,
                0.2,
                0.2,
                true,
                0.0,
                2.2,
                1.6,
            );
        }
        let calf = k + d * 1.7 - out * 0.12;
        f.add(
            Union(vec![Box::new(Cone(k + d * 0.6, calf, 0.62, 0.74)), Box::new(Cone(calf, aa, 0.74, cfg.pick(0.5, 0.58)))], 0.3),
            0.08,
        );
        for (i, t) in linspace(0.62, 0.95, 4).enumerate() {
            let c = k + (aa - k) * t;
            f.add(
                Ring(c, (d + b * (if i % 2 != 0 { 0.28 } else { -0.2 })).unit(), 0.56 - 0.12 * (t - 0.6), cfg.pick(0.2, 0.3)),
                0.07,
            );
        }
        let (body, det) = goblin::foot_ops(cfg, aa, v(fwd.0, fwd.1 as f64, 0.0), H + FLOOR, side, 1.35, 1.12, -d);
        f.apply_ops(&{
            let mut all: Vec<Op> = body;
            all.extend(det);
            all
        });
        if cfg.fdm {
            let q = v(fwd.0, fwd.1 as f64, 0.0).unit();
            f.add(Cone(aa - UP * 0.2, v(aa[0] + q[0] * 1.8, aa[1] + q[1] * 1.8, H + FLOOR + 0.5), 0.6, 0.66), 0.3);
        }
    }
}

/// Shirt collar, open vest, rope, belt and tools. Laid on the trunk before the arms are added.
fn dress(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let body = trunk();
    let g = cfg.pick(0.34, 0.56);
    let vest = {
        let body = trunk();
        move |p: V3| {
            let d = body.at(p);
            let (dx, dy, dz) = (p[0] - T.c[0], p[1] - T.c[1], p[2] - T.c[2]);
            let [x, y, z]: [f64; 3] = std::array::from_fn(|i| T.r.0[i][0] * dx + T.r.0[i][1] * dy + T.r.0[i][2] * dz);
            let hem = 0.75 + 0.12 * (5.0 * x + 1.0).sin();
            let gap = if y < 0.0 { 0.5 + 0.14 * (z - 1.0).max(0.0) - x.abs() } else { -9.0 }; // open down the front
            smax(smax(d - g, hem - z, 0.12), gap * 0.9, 0.12)
        }
    };
    let (lo, hi) = body.bbox();
    f.add(Func(vest, lo - V3::splat(0.6), hi + V3::splat(0.6)), 0.03);
    if !cfg.fdm {
        // stitching along the front edges
        for sx in [-1.0, 1.0] {
            for z in common::arange(1.1, 3.9, 0.42) {
                let (q, n) = on_trunk(f, z, sx * (36.0 + 3.0 * z), 4.0)?;
                f.sub(surf(q, n).ball(v(0.0, 0.0, 0.0), v(0.2, 0.12, 0.07)), 0.03);
            }
        }
    }
    // belt and buckle
    let ring = {
        let mut list = Vec::new();
        for a in (0..360).step_by(15) {
            list.push(on_trunk(f, 0.35 - 0.12 * (a as f64).to_radians().cos(), a as f64, 4.0)?);
        }
        list
    };
    biped::strap(cfg, f, &ring, 0.72, cfg.pick(0.45, 0.55), 0.04, true, 0, 0.28);
    let (mut q, n) = on_trunk(f, 0.3, 0.0, 4.0)?;
    let l = surf(q, n);
    let buckle = l.cuboid(v(0.0, 0.05, 0.0), v(0.85, 0.3, 0.7), 0.12, M3::ID);
    if cfg.fdm {
        f.add(buckle, 0.03);
    } else {
        f.add(Diff(buckle, l.cuboid(v(0.0, 0.4, 0.0), v(0.42, 0.24, 0.3), 0.06, M3::ID), 0.03), 0.03);
    }
    // rope wound round the body: right shoulder to left hip
    let r = cfg.pick(0.33, 0.54);
    let nrm = v(-0.72, 0.0, 0.62).unit() * -1.0;
    let (e1, e2) = (nrm.cross(v(0.0, 1.0, 0.0)).unit(), v(0.0, 1.0, 0.0));
    for j in 0..2 {
        let c = v(0.05, 0.1, 2.75) + nrm * (j as f64 - (2.0 - 1.0) / 2.0) * r * 2.05;
        let mut pp: Vec<V3> = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 49) {
            q = f.surface_point(T.p(c), T.r * (e1 * a.cos() + e2 * a.sin()), 5.0).ok_or("no surface here")?;
            pp.push(q);
        }
        let pp = pp[..pp.len() - 1].to_vec();
        // taut: bridges the hollows
        let m = pp.len();
        let pp: Vec<V3> = (0..m).map(|i| (0..5).fold(V3::default(), |a, d| a + pp[(i + m + d - 2) % m]) / 5.0).collect();
        let cen = pp.iter().copied().fold(V3::default(), |a, b| a + b) / pp.len() as f64;
        let pp = {
            let mut all: Vec<V3> = pp.iter().copied().map(|p| p + (p - cen).unit() * r * 0.6).collect::<Vec<_>>();
            all.extend(vec![pp[0] + (pp[0] - cen).unit() * r * 0.6]);
            all
        };
        let mut rope = vec![add(Tube::new(&pp, &vec![r * cfg.pick(0.86, 1.0); pp.len()], false), 0.03)];
        if !cfg.fdm {
            rope.extend(parts::rope(&pp, r));
        }
        f.apply_ops(&rope);
    }
    Ok(())
}

/// Pouch on the right hip, grapnel on the left, pry bar through the belt behind.
fn tools(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let (q, n) = on_trunk(f, -0.15, -72.0, 4.0)?;
    let l = surf(q + n.unit() * 0.35, n);
    f.add(l.cuboid(v(0.0, 0.0, -0.45), v(0.85, 0.65, 0.85), 0.35, M3::ID), 0.05);
    f.add(l.cuboid(v(0.0, 0.2, 0.0), v(0.95, 0.62, 0.42), 0.22, M3::ID), 0.03);
    f.add(l.ball(v(0.0, 0.85, -0.3), v(0.26, 0.22, 0.26)), 0.03);
    // grapnel: shank, ring and three flukes, hung at the left hip
    let (q, n) = on_trunk(f, 0.1, 82.0, 4.0)?;
    let n = n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let gg = Local { c: q + n * 0.55 - UP * 0.3, r: M3([n.cross(UP), n, UP]), s: 1.0 };
    let r = cfg.pick(0.34, 0.55);
    f.add(gg.cone(v(0.0, 0.0, 0.6), v(0.0, 0.0, -1.9), r, r), 0.05);
    f.add(Ring(gg.p(v(0.0, 0.1, 0.75)), gg.r.0[0].unit(), 0.55, cfg.pick(0.33, 0.54)), 0.05);
    for a in [90.0_f64, 205.0, 335.0] {
        let t = a.to_radians();
        let d = v(t.cos(), t.sin(), 0.0);
        let qq = undead::spline(
            &[
                gg.p(v(0.0, 0.0, -1.6)),
                gg.p(d * 0.6 + v(0.0, 0.0, -2.2)),
                gg.p(d * 1.35 + v(0.0, 0.0, -1.8)),
                gg.p(d * 1.55 + v(0.0, 0.0, -0.95)),
            ],
            5,
        );
        f.add(Tube::new(&qq, &linspace(r, cfg.pick(0.34, 0.56), qq.len()).collect::<Vec<_>>(), false), 0.05);
    }
    // pry bar: a slightly flattened bar, a hooked claw above, a chisel end below
    let r = cfg.pick(0.42, 0.56);
    let (a, b) = (T.p(v(2.5, 1.75, -1.7)), T.p(v(-2.2, 2.05, 2.6)));
    let u = (b - a).unit();
    let o = u.cross(T.r.0[1]).cross(u).unit();
    let qq = undead::spline(&[a, (a + b) / 2.0, b, b + u * 0.75 + o * 0.25, b + u * 0.95 + o * 0.95, b + u * 0.45 + o * 1.55], 5);
    f.add(Tube::new(&qq, &vec![r; qq.len()], false), 0.04);
    f.add(Cuboid(a - u * 0.35, v(0.62, cfg.pick(0.34, 0.54), 0.8), 0.2, M3([o.cross(u), o, u])), 0.1);
    let e = b + u * 0.45 + o * 1.55;
    f.add(Cone(e, e - u * 0.3 + o * 0.2, cfg.pick(0.46, 0.6), cfg.pick(0.46, 0.6)), 0.08);
    let m = T.p(v(0.35, 1.75, 0.35));
    f.add(Cuboid(m, v(0.55, 0.75, 0.5), 0.25, T.r), 0.12); // belt loop
    Ok(())
}

/// Loose sleeves rolled above the elbow, sinewy forearms, bracers of cloth.
fn arms(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for (sx, hand, pole) in [(-1.0, BAG_HAND, v(-0.9, 0.3, -0.35)), (1.0, IDOL_HAND, v(0.95, 0.35, -0.5))] {
        let s = T.p(v(sx * 1.75, 0.1, 3.95));
        let wrist = hand + (if sx < 0.0 { v(-0.35, 0.95, 0.25) } else { v(0.1, 0.95, -0.25) });
        let (e, ww) = place::two_bone(s, wrist, 3.6, 3.7, pole);
        st.arms[sx] = (s, e, ww, hand);
        let (u, d) = ((e - s).unit(), (ww - e).unit());
        let cuff = s + u * 2.75;
        f.add(
            Union(
                vec![Box::new(Cone(s, cuff, 1.12, 0.92)), Box::new(Cone(s + u * 1.3 - UP * 0.2, cuff - UP * 0.15, 0.98, 0.95))],
                0.4,
            ),
            0.4,
        );
        f.add(Ring(cuff, u.unit(), 0.72, cfg.pick(0.34, 0.4)), 0.06); // rolled cuff
        let inn = u.cross(v(0.3, 0.2, 1.0)).unit();
        let w = u.cross(inn);
        for t in [0.9, 1.7] {
            let aa = linspace(-2.2, 1.6, 13).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| s + u * (t + 0.18 * (2.0 * a).sin())).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| inn * a.cos() + w * a.sin()).collect::<Vec<_>>(),
                0.27,
                0.18,
                0.16,
                true,
                0.0,
                2.2,
                1.6,
            );
        }
        let mid = e + d * 1.1;
        f.add(
            Union(
                vec![
                    Box::new(Cone(cuff - u * 0.3, e, 0.62, 0.6)),
                    Box::new(Cone(e, mid, 0.6, 0.72)),
                    Box::new(Cone(mid, ww, 0.72, cfg.pick(0.5, 0.6))),
                ],
                0.2,
            ),
            0.05,
        );
        f.add(Ellipsoid(e - (d - u).unit() * 0.35, v(0.36, 0.36, 0.36), M3::ID), 0.15);
        for i in 0..3 {
            f.add(
                Ring(
                    e + d * (2.15 + 0.42 * i as f64),
                    (d + UP * (if i % 2 != 0 { 0.25 } else { -0.2 })).unit(),
                    0.5,
                    cfg.pick(0.2, 0.28),
                ),
                0.08,
            );
        }
    }
}

/// Sandbag lowered onto the plate, held by its tied neck.
fn bag(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let (_s, _e, w, hand) = st.arms[-1.0];
    let c = v(hand[0], hand[1], H + FLOOR + TOP + 1.42);
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(c, v(1.62, 1.55, 1.25), M3::ID)),
                Box::new(Ellipsoid(c - UP * 0.45, v(1.78, 1.68, 0.95), M3::ID)),
                Box::new(Ellipsoid(c + v(0.5, -0.3, 0.1), v(1.2, 1.2, 1.0), M3::ID)),
                Box::new(Cone(c + UP * 0.6, hand - UP * 0.35, 1.05, 0.5)),
            ],
            0.45,
        ),
        0.02,
    );
    for i in 0..10 {
        // gathers running down from the neck
        let a = 2.0 * PI * (i as f64 + 0.3) / 10.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let aa = linspace(0.95, 0.1 + 0.25 * (i % 2) as f64, 7).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &aa.iter().copied().map(|t| c + UP * 1.35 * t).collect::<Vec<_>>(),
            &aa.iter().copied().map(|t| d + UP * 0.25 * t).collect::<Vec<_>>(),
            0.2,
            0.1,
            0.12,
            true,
            0.0,
            2.4,
            1.6,
        );
    }
    for i in 0..(if cfg.fdm { 0 } else { 8 }) {
        // stitched side seam
        let a = (-110.0 + 9.0 * (i as f64).sin()).to_radians();
        let z = -0.8 + 0.22 * i as f64;
        let q = f.surface_point(c + UP * z, v(a.cos(), a.sin(), 0.0), 2.6).ok_or("no surface here")?;
        f.add(Ellipsoid(q, v(0.26, 0.13, 0.09), M3::ID), 0.03);
    }
    f.add(Ring(hand - UP * 0.85, UP, 0.58, cfg.pick(0.24, 0.34)), 0.05); // cord
    for i in 0..6 {
        // ruffled mouth of the bag above the fist
        let a = 2.0 * PI * i as f64 / 6.0;
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(Cone(hand + UP * 0.5, hand + UP * (1.3 + 0.12 * (i % 2) as f64) + d * 0.72, 0.45, cfg.pick(0.36, 0.52)), 0.12);
    }
    f.sub(Ellipsoid(hand + UP * 1.7, v(0.5, 0.5, cfg.pick(0.5, 0.3)), M3::ID), 0.12);
    f.apply_ops(&goblin::grip_hand_ops(
        cfg,
        hand,
        UP,
        (w - hand).zip(v(1.0, 1.0, 0.2), |a, b| a * b).unit(),
        cfg.pick(0.52, 0.5),
        1.0,
        220.0,
    ));
    f.add(Cone(w, hand + (w - hand).unit() * 0.7, cfg.pick(0.5, 0.6), 0.6), 0.2);
    Ok(())
}

/// Cat idol on a round foot, resting on her palm with the fingers curled up round it.
fn idol(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (_s, _e, w, hand) = st.arms[1.0];
    let fwd = (hand - w).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let sd = UP.cross(fwd); // toward her left
    f.add(Ellipsoid(hand + UP * -0.05, v(0.95, 1.05, 0.5), M3([fwd.cross(UP), fwd, UP])), 0.2);
    f.add(Cone(w, hand - UP * 0.05 - fwd * 0.4, cfg.pick(0.52, 0.6), 0.6), 0.25);
    let c = hand + UP * 0.35;
    let l = Local { c, r: rot(0.0, 0.0, 14.0), s: cfg.pick(1.12, 1.25) };
    for (z0, z1, r) in [(0.0, 0.42, 1.12), (0.36, 0.72, 0.98)] {
        f.add(
            Func(
                |p: V3| {
                    smax(
                        (p[0] - c[0]).hypot(p[1] - c[1]) - r * 1.12,
                        (c[2] + z0 * 1.12 - p[2]).max(p[2] - c[2] - z1 * 1.12),
                        0.08,
                    )
                },
                c - V3::splat(1.5) + UP * 1.0,
                c + V3::splat(1.5),
            ),
            0.03,
        );
    }
    // seated cat: haunches, upright chest, straight forelegs, long neck, big ears, tail round the foot
    f.apply_ops(&[
        add(l.ball(v(0.0, 0.28, 1.25), v(0.86, 0.82, 0.8)), 0.04),
        add(l.cone(v(0.0, 0.12, 1.5), v(0.0, -0.12, 2.55), 0.7, 0.52), 0.3),
        add(l.cone(v(0.0, -0.12, 2.5), v(0.0, -0.14, 3.1), 0.42, 0.42), 0.2),
        add(l.ball(v(0.0, -0.2, 3.52), v(0.74, 0.7, 0.62)), 0.12),
        add(l.ball(v(0.0, -0.82, 3.34), v(0.34, 0.3, 0.24)), 0.12),
    ]);
    for sx in [-1.0, 1.0] {
        f.apply_ops(&[
            add(l.cone(v(sx * 0.33, -0.42, 2.2), v(sx * 0.33, -0.6, 0.85), cfg.pick(0.34, 0.46), cfg.pick(0.32, 0.46)), 0.08),
            add(l.ball(v(sx * 0.33, -0.75, 0.82), v(0.29, 0.34, 0.2)), 0.05),
            add(l.ball(v(sx * 0.66, 0.2, 1.2), v(0.36, 0.7, 0.62)), 0.08),
            add(l.cone(v(sx * 0.38, -0.12, 3.8), v(sx * 0.58, -0.08, cfg.pick(4.28, 4.25)), 0.48, cfg.pick(0.26, 0.38)), 0.08),
        ]);
        if !cfg.fdm {
            f.sub(l.ball(v(sx * 0.5, -0.5, 4.1), v(0.15, 0.17, 0.22)), 0.05);
            f.sub(l.ball(v(sx * 0.32, -0.85, 3.6), v(0.17, 0.14, 0.09)), 0.03);
        }
    }
    f.add(Ring(l.p(v(0.0, -0.13, 2.72)), (l.r * v(0.0, -0.15, 1.0).unit()).unit(), 0.52, cfg.pick(0.2, 0.26)), 0.04); // collar
    f.add(l.ball(v(0.0, -0.68, 2.45), v(0.24, 0.2, 0.28)), 0.05); // pendant
    let qq = undead::spline(
        &[(0.2, 1.0, 0.95), (0.85, 0.6, 0.9), (1.0, -0.1, 0.88), (0.7, -0.6, 0.86)]
            .into_iter()
            .map(|q| l.p(v(q.0, q.1, q.2)))
            .collect::<Vec<_>>(),
        5,
    );
    f.add(Tube::new(&qq, &vec![cfg.pick(0.3, 0.44); qq.len()], false), 0.05);
    let (angs, r) = (
        cfg.choose(vec![(-42.0, 1.0), (-12.0, 1.08), (18.0, 1.06), (47.0, 0.92)], vec![(-42.0, 1.0), (4.0, 1.08), (48.0, 0.98)]),
        cfg.pick(0.34, 0.56),
    );
    // fingers, then the thumb on the inner side
    for (a, ln) in angs.into_iter().chain([(128.0, 0.92)]) {
        let t = f64::to_radians(a);
        let d = fwd * t.cos() + sd * t.sin();
        let qq = undead::spline(
            &[hand + d * 0.45, hand + d * 1.35 + UP * 0.02, hand + d * 1.66 + UP * 0.62 * ln, hand + d * 1.42 + UP * 1.35 * ln],
            5,
        );
        let rr = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.34, 0.5, 0.67, 1.0], &[r * 1.1, r * 1.15, r, r * 1.08, r * cfg.pick(0.92, 1.0)]))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &rr, false), 0.07);
    }
}

/// Long ear swept out under the brim: a cupped leaf with a rolled rim, a notch in the left one, a ring in the right.
fn ear_ops(cfg: &Cfg, l: Local, sx: f64) -> Vec<Op> {
    let (a, tip) = (v(sx * 1.75, 0.25, -0.1), v(sx * 5.5, 1.75, 0.15));
    let e = (tip - a).unit();
    let n = (v(0.0, -1.0, 0.25) - e * v(0.0, -1.0, 0.25).dot(e)).unit();
    let s = n.cross(e);
    let s = if s[2] > 0.0 { s } else { -s };
    let ln = (tip - a).len();
    let t = cfg.pick(0.5, 0.62);
    let ww = |u: f64, vv: f64, w: f64| a + e * u * ln + s * vv + n * w;
    let hw = |u: f64| interp(u, &[0.0, 0.25, 0.5, 0.8, 1.0], &[0.7, 1.12, 0.92, 0.42, 0.12]);
    let m = M3([e, s, n]);
    let mut leaf: Vec<Box<dyn Prim>> = vec![
        Box::new(l.ell(ww(0.3, 0.0, 0.0), v(1.5, 1.0, t), m)),
        Box::new(l.ell(ww(0.5, 0.0, 0.0), v(1.45, 0.72, t), m)),
        Box::new(l.cone(ww(0.55, 0.0, 0.0), ww(1.0, 0.0, 0.0), 0.5, cfg.pick(0.34, 0.56))),
    ];
    for vv in [-1.0, 1.0] {
        let qq = linspace(0.02, 1.0, 14).map(|u| l.p(ww(u, vv * hw(u) * 0.92, 0.12))).collect::<Vec<_>>();
        leaf.push(Box::new(Tube::new(&qq, &linspace(cfg.pick(0.36, 0.58), cfg.pick(0.34, 0.56), 14).collect::<Vec<_>>(), false)));
    }
    let mut cuts: Vec<Box<dyn Prim>> = vec![Box::new(l.ell(ww(0.36, 0.0, 0.62), v(1.35, 0.58, cfg.pick(0.42, 0.2)), m))];
    if sx > 0.0 && !cfg.fdm {
        cuts.push(Box::new(l.sphere(ww(0.6, -hw(0.6) - 0.1, 0.0), 0.42)));
    }
    let mut ops = vec![add(l.ball(a, v(0.8, 0.7, 0.75)), 0.3), add(Diff(Union(leaf, 0.12), Union(cuts, 0.0), 0.1), 0.2)];
    if !cfg.fdm {
        ops.push(add(l.cone(ww(0.12, 0.1, 0.1), ww(0.55, 0.12, 0.12), 0.22, 0.15), 0.1));
    }
    if sx < 0.0 {
        ops.push(add(Ring(l.p(ww(0.42, -hw(0.42) - 0.28, 0.1)), (l.r * e).unit(), 0.56, cfg.pick(0.33, 0.54)), 0.03));
    }
    ops
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let l = *HEAD;
    f.add(Cone(T.p(v(0.0, -0.1, 4.5)), l.p(v(0.0, 0.5, -1.2)), 0.95, 0.9), 0.35); // neck
    let mut ops = vec![
        add(l.ball(v(0.0, 0.4, 0.4), v(2.0, 2.05, 1.75)), 0.1),
        add(l.ball(v(0.0, -0.75, -0.75), v(1.35, 1.25, 0.95)), 0.5),
        add(l.ball(v(0.0, -1.35, -1.5), v(0.62, 0.6, 0.42)), 0.4),
        add(l.ball(v(0.0, -0.45, 1.25), v(1.75, 1.45, 1.2)), 0.4),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ball(v(sx * 1.15, -1.1, -0.5), v(0.62, 0.6, 0.45)), 0.3));
        ops.push(sub(l.ball(v(sx * 0.86, -2.05, 0.15), v(0.72, 0.42, 0.66)), 0.2));
        ops.push(add(l.ball(v(sx * 0.86, -1.48, 0.15), v(0.66, 0.56, 0.64)), 0.03));
        ops.extend(ear_ops(cfg, l, sx));
    }
    f.apply_ops(&ops);
    for sx in [-1.0, 1.0] {
        if !cfg.fdm {
            f.sub(l.ball(v(sx * 0.78, -2.06, 0.02), v(0.2, 0.2, 0.23)), 0.03); // pupils, looking down at the plate
        }
        for (zm, zi, zo, r) in [(0.78, 0.3, 0.42, 0.18), (-0.5, -0.1, 0.0, 0.17)] {
            // lids
            let qq =
                undead::spline(&[l.p(v(sx * 0.28, -1.8, zi)), l.p(v(sx * 0.86, -1.86, zm)), l.p(v(sx * 1.5, -1.3, zo))], 5);
            f.add(Tube::new(&qq, &vec![cfg.pick(r, r + 0.14); qq.len()], false), 0.06);
        }
        let qq =
            undead::spline(&[l.p(v(sx * 0.35, -1.85, 1.15)), l.p(v(sx * 0.85, -1.72, 1.36)), l.p(v(sx * 1.5, -1.22, 1.1))], 5);
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.26, 0.36), cfg.pick(0.18, 0.3), qq.len()).collect::<Vec<_>>(), false), 0.08); // brows, raised
    }
    // long nose with a bump, drooping at the tip
    let qq = undead::spline(
        &[l.p(v(0.0, -1.6, 0.4)), l.p(v(0.0, -2.25, -0.05)), l.p(v(0.0, -2.95, -0.3)), l.p(v(0.03, -3.35, -0.72))],
        6,
    );
    f.add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len())
                .map(|t| interp(t, &[0.0, 0.35, 0.7, 1.0], &[0.28, 0.4, cfg.pick(0.44, 0.62), cfg.pick(0.34, 0.6)]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 0.36, -2.3, -0.42), v(0.27, 0.36, 0.24)), 0.12);
        if !cfg.fdm {
            f.sub(l.ball(v(sx * 0.34, -2.5, -0.62), v(0.1, 0.13, 0.09)), 0.03);
        }
    }
    f.add(l.sphere(v(-0.3, -2.85, -0.05), 0.17), 0.05); // wart
    // mouth pressed shut in concentration, crooked, with the tongue out at the left corner and two lower fangs
    let m = |x: f64, dy: f64, dz: f64| l.p(v(x, -1.98 + 0.42 * x * x + dy, -1.2 + 0.16 * x + dz));
    let xs = linspace(-1.0, 1.05, 9).collect::<Vec<_>>();
    f.sub(
        Tube::new(&xs.iter().copied().map(|x| m(x, 0.0, 0.0)).collect::<Vec<_>>(), &vec![cfg.pick(0.15, 0.12); 9], false),
        0.05,
    );
    f.add(
        Tube::new(
            &xs[1..xs.len() - 1].iter().copied().map(|x| m(x, 0.05, -0.26)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.19, 0.24); 7],
            false,
        ),
        0.1,
    );
    f.add(
        Tube::new(
            &xs[1..xs.len() - 1].iter().copied().map(|x| m(x, 0.08, 0.22)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.16, 0.22); 7],
            false,
        ),
        0.12,
    );
    let mut qq = undead::spline(&[m(0.62, 0.25, 0.0), m(0.68, -0.15, 0.0), m(0.76, -0.42, -0.24), m(0.82, -0.42, -0.58)], 5);
    f.add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len())
                .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.26, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.58)]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.04,
    );
    for (x, h) in (if !cfg.fdm { vec![(-0.62, 0.55)] } else { vec![] }).into_iter() {
        f.add(Cone(m(x, -0.06, -0.22), m(x, -0.16, h - 0.2), 0.19, 0.14), 0.03);
    }
    // hair: a fringe of locks from under the cap, the braid down her back
    let mut rng = Rng::new(1756);
    for a in linspace(-112.0, -62.0, 4).chain(linspace(62.0, 112.0, 4)).chain(linspace(140.0, 220.0, 6))
    {
        let t = a.to_radians();
        let d = v(t.sin(), -t.cos(), 0.0);
        let back = (modulo(a + 180.0, 360.0) - 180.0).abs() > 120.0;
        let ln = (if back { 1.7 } else { 1.1 }) + rng.uniform(-0.2, 0.3);
        if 75.0 < a.abs() && a.abs() < 115.0 {
            continue; // the ears
        }
        let p = v(0.0, 0.4, 0.8) + d.zip(v(1.85, 1.9, 0.0), |a, b| a * b);
        qq = undead::spline(&[l.p(p), l.p(p + d * 0.3 - UP * ln * 0.6), l.p(p + d * 0.15 - UP * ln * 1.25)], 4);
        f.add(Tube::new(&qq, &linspace(0.46, cfg.pick(0.34, 0.56), qq.len()).collect::<Vec<_>>(), false), cfg.pick(0.1, 0.3));
    }
    let b = undead::spline(
        &[
            l.p(v(0.2, 1.9, -0.3)),
            l.p(v(0.35, 2.9, -1.3)),
            l.p(v(0.75, 3.7, -2.7)),
            l.p(v(1.3, 4.5, -3.7)),
            l.p(v(1.9, 5.5, -4.0)),
        ],
        8,
    );
    let n = b.len();
    f.add(Tube::new(&b, &linspace(0.62, 0.48, n).collect::<Vec<_>>(), false), 0.25);
    for (_i, j) in (2..n - 4).step_by(3).enumerate() {
        let w = (b[j + 1] - b[j - 1]).unit();
        let s = w.cross(v(0.0, 0.5, 1.0)).unit();
        let o = s.cross(w);
        for vv in [-1.0, 1.0] {
            let ax = (w + s * -vv * 0.75).unit();
            f.add(
                Ellipsoid(
                    b[j] + s * vv * 0.3 + w * 0.2 * vv,
                    v(0.42, 0.5, 0.72) * (1.0 - 0.012 * j as f64) * cfg.pick(1.0, 1.1),
                    M3([o.cross(ax).unit(), o, ax]),
                ),
                0.05,
            );
        }
    }
    f.add(Ring(b[b.len() - 5], (b[b.len() - 1] - b[b.len() - 5]).unit(), 0.42, cfg.pick(0.24, 0.3)), 0.04);
    let w = (b[b.len() - 1] - b[b.len() - 4]).unit();
    for vv in [-0.4, 0.0, 0.4] {
        f.add(Cone(b[b.len() - 4], b[b.len() - 1] + w * 0.7 + v(vv, 0.0, -0.1 - vv * 0.3), 0.42, cfg.pick(0.34, 0.56)), 0.12);
    }
    cap(cfg, st, f, l)?;
    Ok(())
}

/// Oversized pith cap, tipped back.
fn cap(cfg: &Cfg, st: &mut State, f: &mut Field, l: Local) -> Result<()> {
    let k = Local { c: l.p(v(0.0, 0.75, 1.5)), r: l.r * rot(-24.0, 4.0, 0.0), s: 1.08 };
    let t = cfg.pick(0.4, 0.6);
    let loc = move |p: V3| k.r.inv(p - k.c) / k.s;
    let c = *cfg;
    let dome = move |p: V3| {
        let V3([x, y, z]) = loc(p);
        let rho = ((x / 2.35).powi(2) + (y / 2.6).powi(2) + (z.max(0.0) / 2.45).powi(2)).sqrt();
        let a = x.atan2(-y);
        let seam = c.pick(0.1, 0.0) * (1.0 - (3.0 * a).sin().abs() * x.hypot(y) / 3.0 / 0.13).clamp(0.0, 1.0);
        smax((rho - 1.0) * 2.35 - seam, -0.35 - z, 0.1) * 0.8
    };
    let brim = move |p: V3| {
        let V3([x, y, z]) = loc(p);
        let (a, r) = (x.atan2(-y), x.hypot(y));
        let inner = 1.0 / ((a.sin() / 2.25).powi(2) + (a.cos() / 2.5).powi(2)).sqrt();
        let w = 1.0 + 0.35 * (2.0 * a).cos() - 0.12 * a.cos(); // longer before and behind
        let u = ((r - inner) / w).clamp(-1.0, 1.3);
        let zc = 0.05 - 0.5 * u.max(0.0).powf(1.5) * (0.7 + 0.3 * (2.0 * a).cos()) + 0.08 * (5.0 * a + 1.0).sin() * u.max(0.0);
        smax(r - inner - w, (z - zc).abs() - t - 0.05 * ((u - 0.78) / 0.05).clamp(0.0, 1.0), 0.25) * 0.82
    };
    f.add(Func(brim, k.c - V3::splat(4.8), k.c + V3::splat(4.8)), 0.05);
    f.add(Func(dome, k.c - V3::splat(3.1), k.c + V3::splat(3.1)), 0.08);
    let aa = linspace(0.0, 2.0 * PI, 61).collect::<Vec<_>>();
    for (z, r) in (if !cfg.fdm { vec![(0.55_f64, 0.26), (0.9, 0.24)] } else { vec![(0.72, 0.42)] }).into_iter() {
        // puggaree: a wound band
        let q = (1.0 - (z / 2.45).powi(2)).sqrt();
        f.add(
            Tube::new(
                &aa.iter()
                    .copied()
                    .map(|a| k.p(v(2.37 * q * a.sin(), -2.62 * q * a.cos(), z + 0.1 * a.sin())))
                    .collect::<Vec<_>>(),
                &vec![r * 1.08; 61],
                false,
            ),
            0.06,
        );
    }
    f.add(k.ball(v(0.0, 0.0, 2.5), v(0.5, 0.5, 0.32)), 0.08);
    st.crown = k.p(v(0.0, 0.0, 2.82))[2] - H;
    // stitched patch on the right front, dart in the left side
    let d = v(-0.75, -0.75, 0.75).unit();
    let q = f.surface_point(k.c, k.r * d, 4.0).ok_or("no surface here")?;
    let n = human::grad(f, q);
    let m = M3([UP.cross(n).unit(), n.cross(UP.cross(n).unit()), n]);
    if !cfg.fdm {
        f.add(Cuboid(q, v(0.72, 0.62, 0.14), 0.1, m * rot(0.0, 0.0, 14.0)), 0.03);
        for i in 0..8 {
            let a = i as f64 * PI / 4.0 + 0.2;
            f.add(Ellipsoid(q + m * v(0.72 * a.cos(), 0.62 * a.sin(), 0.1), v(0.13, 0.13, 0.13), M3::ID), 0.02);
        }
    }
    let q = f.surface_point(k.c, k.r * v(0.7, 0.15, 0.8).unit(), 4.0).ok_or("no surface here")?;
    let u = v(0.8, 0.25, 0.75).unit();
    f.add(Cone(q - u * 0.5, q + u * 2.6, cfg.pick(0.33, 0.52), cfg.pick(0.33, 0.52)), 0.05);
    let s1 = u.cross(v(0.0, 1.0, 0.0)).unit();
    let s2 = u.cross(s1);
    for vv in [s1, -s1, s2, -s2] {
        f.add(
            Union(
                vec![
                    Box::new(Cone(q + u * 1.7, q + u * 1.75 + vv * 0.55, cfg.pick(0.34, 0.56), cfg.pick(0.34, 0.56))),
                    Box::new(Cone(q + u * 2.75, q + u * 2.85 + vv * 0.6, cfg.pick(0.34, 0.56), cfg.pick(0.34, 0.56))),
                    Box::new(Cone(q + u * 1.75 + vv * 0.55, q + u * 2.85 + vv * 0.6, cfg.pick(0.34, 0.56), cfg.pick(0.34, 0.56))),
                    Box::new(Cone(q + u * 1.7 + vv * 0.3, q + u * 2.8 + vv * 0.3, cfg.pick(0.34, 0.56), cfg.pick(0.34, 0.56))),
                ],
                0.05,
            ),
            0.04,
        );
    }
    Ok(())
}

/// Square temple flagstones, worn and uneven, with sand drifted over them.
fn floor_ops(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2, n3) = (Noise2::new(3.4, seed), Noise2::new(0.8, seed + 1), Noise2::new(4.6, seed + 2));
    let mut rng = Rng::new(seed);
    let lev = (0..16).map(|_| -> [f64; 16] { std::array::from_fn(|_| rng.uniform(-0.1, 0.1)) }).collect::<Vec<_>>();
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let row = ((p[1] + 1.0) / 3.9).floor();
            let x = p[0] / 4.6 + 0.5 * modulo(row, 2.0) + 0.2;
            let col = x.floor();
            let gap =
                ((x - col).min(col + 1.0 - x) * 4.6).min(((p[1] + 1.0) / 3.9 - row).min(row + 1.0 - (p[1] + 1.0) / 3.9) * 3.9);
            let e = (gap / 0.4).clamp(0.0, 1.0);
            let stone = FLOOR - 0.42 * (1.0 - e).powi(2)
                + (lev[modulo(row, 16.0) as usize][modulo(col, 16.0) as usize]
                    + 0.05 * n1.at(p[0], p[1])
                    + cfg.pick(0.05, 0.0) * n2.at(p[0], p[1]))
                    * e;
            // drifts: against the plinth, over the skull, in the jar's lee
            let mut drift = -0.35 + 0.35 * n3.at(p[0], p[1]);
            for (cx, cy, h, w) in [(7.0, -3.2, 1.0, 2.6_f64), (3.2, -7.6, 0.8, 1.9), (-6.6, 3.8, 0.75, 2.2), (4.0, 6.8, 0.5, 2.4)]
            {
                drift = drift + h * (-((p[0] - cx).powi(2) + (p[1] - cy).powi(2)) / w.powi(2)).exp();
            }
            let sand = FLOOR + drift + cfg.pick(0.06, 0.0) * (4.2 * (p[0] * 0.8 + p[1] * 0.6) + 2.0 * n1.at(p[0], p[1])).sin();
            let top = stone.max(sand);
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            let top = H + top - 0.7 * ((r - r_top + 1.3) / 1.1).clamp(0.0, 1.0).powi(2);
            (0.7 * (p[2] - top)).max(r - r_top - 1.0)
        }
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 2.0)), 0.0)]
}

/// Stepped altar plinth: battered shaft with a recessed panel and relief on each side, cavetto cornice, a slab with
/// the raised plate the idol stood on.
fn plinth_ops(cfg: &Cfg) -> Vec<Op> {
    let pp = Local { c: PLINTH, r: M3::ID, s: 1.0 };
    let zs = vec![0.0, 0.95, 0.96, 1.6, 1.61, 5.9, 6.3, 6.75, 6.76, TOP - 0.2, TOP - 0.19, TOP];
    let ws = vec![3.2, 3.2, 2.85, 2.85, 2.5, 2.3, 2.45, 2.95, 3.0, 3.0, 1.0, 1.0];
    let n = Noise3::new(1.1, 77);
    let shaft = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = ((p[0] - pp.c[0]).abs(), (p[1] - pp.c[1]).abs(), p[2] - pp.c[2]);
            let w = interp(z, &zs[..10], &ws[..10]);
            let d = smax(x - w, y - w, 0.18);
            smax(d * 0.75, (-0.6 - z).max(z - TOP + 0.22), 0.12) + cfg.pick(0.035, 0.0) * n.at(p)
        }
    };
    let mut ops = vec![add(Func(shaft, pp.p(v(-3.4, -3.4, -0.7)), pp.p(v(3.4, 3.4, TOP + 0.2))), 0.0)];
    ops.push(add(pp.cuboid(v(0.0, 0.0, TOP - 0.3), v(1.95, 1.95, 0.42), 0.12, M3::ID), 0.03)); // plate
    ops.push(sub(pp.sphere(v(3.15, -3.15, TOP), 0.75), 0.12)); // chipped corners
    ops.push(sub(pp.sphere(v(-3.4, -3.2, 1.0), 0.7), 0.12));
    let r = cfg.pick(0.2, 0.3);
    for (k, yaw) in [0.0, -90.0, 90.0].into_iter().enumerate() {
        // front, her right, her left
        let qq = Local { c: pp.c, r: rot(0.0, 0.0, yaw), s: 1.0 };
        let ss = |x: f64, z: f64, o: f64| qq.p(v(x, -(2.5 - 0.2 * (z - 1.6) / 4.3) + 0.24 - o, z));
        ops.push(sub(qq.cuboid(v(0.0, -2.55, 3.75), v(1.75, 0.36, 1.85), 0.1, M3::ID), 0.05));
        let mut lines: Vec<Vec<V3>>;
        if k == 0 {
            // an ankh between two reeds
            let lp = linspace(0.0, 2.0 * PI, 21).map(|a| ss(0.55 * a.sin(), 4.75 + 0.68 * a.cos(), 0.0)).collect::<Vec<_>>();
            lines = {
                let mut all: Vec<Vec<V3>> =
                    vec![lp, vec![ss(0.0, 4.1, 0.0), ss(0.0, 2.2, 0.0)], vec![ss(-0.8, 3.75, 0.0), ss(0.8, 3.75, 0.0)]];
                all.extend(
                    [-1.0, 1.0].into_iter().map(|s| vec![ss(s * 1.3, 2.2, 0.0), ss(s * 1.3, 5.2, 0.0)]).collect::<Vec<_>>(),
                );
                all
            };
        } else if k == 1 {
            // the watching eye
            let lid = linspace(-1.3, 1.3, 13).map(|x| ss(x, 4.2 + 0.75 * (x * 1.2).cos(), 0.0)).collect::<Vec<_>>();
            let low = linspace(-1.3, 1.3, 13).map(|x| ss(x, 4.45 - 0.68 * (x * 1.2).cos(), 0.0)).collect::<Vec<_>>();
            lines = vec![
                lid,
                low,
                vec![ss(-0.2, 3.7, 0.0), ss(-0.25, 2.2, 0.0)],
                vec![ss(0.2, 3.7, 0.0), ss(0.75, 2.5, 0.0), ss(1.2, 2.35, 0.0), ss(1.25, 2.85, 0.0)],
                vec![ss(-1.2, 5.3, 0.0), ss(0.0, 5.35, 0.0), ss(1.2, 5.25, 0.0)],
            ];
            ops.push(add(Ellipsoid(ss(0.0, 4.33, 0.0), v(0.42, 0.42, 0.42), M3::ID), 0.03));
        } else {
            lines = [2.3, 3.0]
                .into_iter()
                .map(|z| linspace(-1.35, 1.35, 19).map(|x| ss(x, z + 0.2 * (4.2 * x).sin(), 0.0)).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            if !cfg.fdm {
                lines.extend([0.0_f64, 45.0, 90.0, 135.0, 180.0].map(f64::to_radians).map(|a| {
                    vec![
                        ss(0.95 * a.cos(), 4.35 + 0.95 * a.sin(), 0.0),
                        ss(1.3 * a.cos(), 4.35 + 1.3 * a.sin(), 0.0),
                    ]
                }));
            }
            ops.push(add(Ellipsoid(ss(0.0, 4.35, 0.0), v(0.42, 0.72, 0.72), M3::ID), 0.03));
        }
        for ln in lines.iter() {
            ops.push(add(Tube::new(&ln, &vec![r * 1.15; ln.len()], false), 0.05));
        }
    }
    ops
}

/// Pressure plate: a slab proud of the floor in a clean joint, carved with a skull sign.
fn plate_ops() -> Vec<Op> {
    let c = at(-5.35, -3.35, FLOOR);
    let l = Local { c, r: M3::ID, s: 1.0 };
    let mut ops = vec![
        sub(l.cuboid(v(0.0, 0.0, 0.4), v(1.95, 1.95, 0.75), 0.05, M3::ID), 0.05),
        add(l.cuboid(v(0.0, 0.0, -0.2), v(1.62, 1.62, 0.72), 0.14, M3::ID), 0.0),
        sub(l.cuboid(v(0.0, 0.0, 0.6), v(1.28, 1.28, 0.2), 0.05, M3::ID), 0.05),
    ];
    ops.push(add(l.ball(v(0.0, 0.25, 0.36), v(1.0, 0.82, 0.38)), 0.05));
    ops.push(add(l.cuboid(v(0.0, -0.65, 0.36), v(0.52, 0.45, 0.32), 0.12, M3::ID), 0.12));
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.ball(v(sx * 0.42, 0.1, 0.75), v(0.27, 0.3, 0.36)), 0.04));
    }
    ops
}

/// Lit torch stood in a broken jar.
fn torch_ops(cfg: &Cfg) -> Vec<Op> {
    let c = at(-6.5, 3.3, FLOOR);
    let l = Local { c, r: rot(0.0, 0.0, 0.0), s: 1.0 };
    let zz = vec![0.0, 0.5, 1.3, 2.2, 2.7, 3.0];
    let rr = vec![0.95, 1.35, 1.65, 1.35, 1.0, 1.1];
    let jar = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let r = x.hypot(y);
            let a = y.atan2(x);
            let top = 2.75 - 0.75 * (a + 1.2).cos().clamp(0.0, 1.0) + 0.16 * (4.0 * a).sin();
            let band = cfg.pick(0.08, 0.0) * (1.0 - ((z - 1.35) / 0.3).powi(2)).clamp(0.0, 1.0);
            smax((r - interp(z, &zz, &rr) - band) * 0.8, (-0.6 - z).max(z - top), 0.1)
        }
    };
    let mut ops = vec![add(Func(jar, c - v(2.1, 2.1, 0.7), c + v(2.1, 2.1, 3.3)), 0.0)];
    ops.push(sub(l.ball(v(0.0, 0.0, 3.0), v(0.95, 0.95, 0.7)), 0.08));
    let (a, b) = (l.p(v(0.0, 0.0, 0.5)), l.p(v(-0.35, 0.3, 6.0)));
    let u = (b - a).unit();
    ops.push(add(Cone(a, b, cfg.pick(0.48, 0.56), cfg.pick(0.52, 0.6)), 0.05));
    for i in 0..4 {
        ops.push(add(
            Ring(b + u * (0.0 + 0.42 * i as f64), (u + v(0.2 * (-1.0_f64).powf(i as f64), 0.1, 0.0)).unit(), 0.55, 0.32),
            0.08,
        ));
    }
    ops.push(add(Cone(b, b + u * 1.4, 0.75, 0.8), 0.1));
    let t = b + u * 1.2;
    let hz = vec![-0.3, 0.0, 0.7, 1.5, 2.6, 3.7, 4.7, 5.3];
    let hr = vec![0.6, 0.85, 1.3, 1.42, 1.12, 0.74, cfg.pick(0.4, 0.55), cfg.pick(0.3, 0.52)];
    let flame = {
        let cfg = *cfg;
        move |p: V3| {
            let z = (p[2] - t[2]).clamp(hz[0], hz[hz.len() - 1]);
            let (x, y) = (
                p[0] - t[0] - 0.34 * (1.25 * z).sin() * (z / 2.0).clamp(0.0, 1.0),
                p[1] - t[1] - 0.22 * (1.1 * z + 1.5).sin() * (z / 2.0).clamp(0.0, 1.0),
            );
            let r0 = interp(z, &hz, &hr);
            let w = (1.5 * (y.atan2(x) - 0.75 * z)).cos(); // three tongues winding up the flame, with sharp valleys
            let d = x.hypot(y).hypot(p[2] - t[2] - z)
                - r0 * (1.0 - cfg.pick(0.42, 0.28) * ((r0 - 0.4) / 0.6).clamp(0.0, 1.0) * (1.0 - w.abs()).powf(1.5));
            0.62 * d
        }
    };
    ops.push(add(Func(flame, t - v(2.2, 2.2, 0.9), t + v(2.2, 2.2, 6.0)), 0.1));
    ops
}

/// Skull sunk to the cheekbones in the sand, tilted, looking up at the plinth.
fn skull_part(cfg: &Cfg) -> Vec<Op> {
    let rr = rot(0.0, 0.0, -20.0) * rot(-22.0, 12.0, 0.0);
    monster::undead::skull_ops(cfg, at(7.7, -3.0, 1.6), rr, cfg.pick(0.84, 0.9), 0.0, !cfg.fdm).0
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1756;
    let mut st = State::default();
    let (rr, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 22.5), cfg.vox(0.11));
    f.add(trunk(), 0.0);
    dress(cfg, &mut f)?;
    legs(cfg, &mut f);
    tools(cfg, &mut f)?;
    arms(cfg, &mut st, &mut f);
    f.add(Ring(T.p(v(0.0, -0.1, 4.75)), (T.r * v(0.0, -0.25, 1.0).unit()).unit(), 1.05, cfg.pick(0.42, 0.56)), 0.12); // neckerchief
    let q = T.p(v(0.1, -1.35, 4.3));
    f.add(Cone(q, q + v(0.35, -0.35, -0.75), cfg.pick(0.4, 0.6), cfg.pick(0.34, 0.62)), 0.1);
    f.add(Cone(q, q + v(-0.4, -0.3, -0.65), cfg.pick(0.4, 0.6), cfg.pick(0.34, 0.62)), 0.1);
    head(cfg, &mut st, &mut f)?;
    bag(cfg, &mut st, &mut f)?;
    idol(cfg, &mut st, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]));
    f.fill_voids();
    let m = f.to_solid()?;
    let gops = {
        let mut all: Vec<Op> = floor_ops(cfg, r_top, seed);
        all.extend(plate_ops());
        all.extend(plinth_ops(cfg));
        all.extend(torch_ops(cfg));
        all.extend(skull_part(cfg));
        all
    };
    let mut ground = Field::from_ops(&gops, cfg.vox(0.11), 0.6);
    ground.map(|p, d| d.max(H - 0.6 - p[2]));
    ground.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.2 { r_top - 0.2 } else { rr - 0.1 });
        d.max(rim)
    });
    ground.fill_voids();
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let out = base.union(&ground.to_solid()?.union(&m).rotate(0.0, 0.0, TURN));
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
