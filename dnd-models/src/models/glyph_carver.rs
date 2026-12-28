//! Glyph Carver (#1829), Medium NPC, 25 mm base: cheeks full, he blows the dust out of a finished sign, into the face of a lizard.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::bases::heightfield;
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
use crate::kits::monster::human::two_bone;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::pose::Sides;
use crate::kits::sculpt;
use crate::kits::undead;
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
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
static B: LazyLock<Local> = LazyLock::new(|| Local { c: at(3.6, 1.7, 0.0), r: rot(0.0, 0.0, -60.0), s: 1.0 });
static T: LazyLock<Local> = LazyLock::new(|| Local { c: B.p(v(0.0, 2.6, 5.6)), r: B.r * rot(18.0, 0.0, 0.0), s: 1.0 });
const HEAD_C: V3 = v(2.300961894323342, 0.9499999999999997, 18.9);
const HS: f64 = 1.12;
const HEAD_R: M3 = M3([
    v(0.24192189559966767, -0.9702957262759965, 0.0),
    v(0.9490924366591315, 0.23663532174578916, 0.20791169081775934),
    v(-0.20173582504328824, -0.05029839035996436, 0.9781476007338057),
]);
static S: LazyLock<Local> = LazyLock::new(|| Local { c: at(-6.2, 1.9, 0.0), r: rot(0.0, 0.0, 50.0), s: 1.0 });
/// slab: half width, half thickness, height
const SW: f64 = 3.75;
const ST: f64 = 1.3;
const SH: f64 = 16.2;
/// Joints in B; +1 is the near (left) side: that knee is on the ground, the other is up. Elbows and wrists are set by `arms`.
fn joints() -> Joints {
    let none = V3::splat(0.0);
    let dir = |x: f64, y: f64, z: f64| B.r * v(x, y, z);
    Joints {
        s: 1.0,
        hs: HS,
        rp: M3::ID,
        rc: M3::ID,
        rh: HEAD_R,
        pelvis: none,
        chest: none,
        neck: none,
        head: HEAD_C,
        crown: none,
        sh: Sides(T.p(v(-2.7, 0.0, 6.3)), T.p(v(2.7, 0.0, 6.3))),
        hip: Sides(B.p(v(-1.3, 2.6, 5.4)), B.p(v(1.3, 2.6, 5.4))),
        knee: Sides(B.p(v(-2.2, -2.9, 7.5)), B.p(v(2.0, -1.7, 1.45))),
        ankle: Sides(B.p(v(-2.2, -2.7, 1.4)), B.p(v(1.9, 4.1, 1.2))),
        toe: Sides(dir(0.0, -1.0, 1.0), dir(0.0, -1.0, -0.3)),
        elbow: Sides(none, none),
        wrist: Sides(none, none),
        hand: Sides(none, none),
    }
}
const STONE: V3 = v(3.908974596215562, -0.8351596988934309, 8.75);
const CHISEL: V3 = v(-1.5935244785437495, 0.8954482671904326, 12.5);
const CHISEL_AX: V3 = v(-0.08627301503417356, -0.3219752754296895, 0.9428090415820635);
type Glyph = (Vec<Vec<(f64, f64)>>, Vec<(f64, f64)>);

/// invented signs: (strokes, dots) in a unit square, x to the right and y up; None is the block still to be cut
fn glyphs() -> Vec<Option<Glyph>> {
    vec![
        // face in profile
        Some((
            vec![
                ring(0.1, 0.25, 0.36, 0.0, 360.0, 14),
                vec![(-0.95, 0.1), (-0.5, -0.1), (-0.85, -0.3)],
                vec![(-0.8, -0.55), (0.1, -0.5), (0.5, -0.25)],
                vec![(0.65, 0.8), (0.6, 0.1), (0.75, -0.8)],
            ],
            vec![(0.1, 0.25)],
        )),
        // bars and dots
        Some((
            vec![vec![(-0.8, -0.65), (0.8, -0.65)], vec![(-0.8, -0.1), (0.8, -0.1)]],
            vec![(-0.6, 0.5), (0.0, 0.5), (0.6, 0.5)],
        )),
        // wind
        Some((vec![spiral(0.0, 0.0, 0.85, 2.0, 0.6)], vec![])),
        // sun
        Some((
            vec![
                ring(0.0, 0.0, 0.36, 0.0, 360.0, 14),
                vec![(0.0, 0.5), (0.0, 0.9)],
                vec![(0.0, -0.5), (0.0, -0.9)],
                vec![(0.5, 0.0), (0.9, 0.0)],
                vec![(-0.5, 0.0), (-0.9, 0.0)],
            ],
            vec![(0.65, 0.65), (-0.65, 0.65), (0.65, -0.65), (-0.65, -0.65)],
        )),
        // steps
        Some((
            vec![vec![(-0.9, -0.7), (-0.35, -0.7), (-0.35, -0.2), (0.15, -0.2), (0.15, 0.3), (0.65, 0.3), (0.65, 0.8)]],
            vec![(-0.5, 0.45), (0.6, -0.5)],
        )),
        // snake
        Some((
            vec![
                vec![(-0.85, 0.65), (-0.3, 0.75), (0.1, 0.35), (-0.1, -0.1), (0.2, -0.5), (0.8, -0.45)],
                vec![(-0.85, 0.15), (-0.5, 0.3)],
            ],
            vec![(0.65, 0.4), (-0.55, -0.45)],
        )),
        // crossed bands
        Some((
            vec![vec![(-0.8, -0.8), (0.8, 0.8)], vec![(-0.8, 0.8), (0.8, -0.8)]],
            vec![(0.0, 0.65), (0.0, -0.65), (0.65, 0.0), (-0.65, 0.0)],
        )),
        // jaguar
        Some((
            vec![
                ring(-0.42, 0.35, 0.3, 0.0, 360.0, 14),
                ring(0.42, 0.35, 0.3, 0.0, 360.0, 14),
                vec![(-0.8, -0.35), (-0.4, -0.7), (0.0, -0.35), (0.4, -0.7), (0.8, -0.35)],
            ],
            vec![],
        )),
        // water
        Some((
            vec![ring(0.0, -0.1, 0.72, 200.0, 340.0, 14), ring(0.0, 0.35, 0.72, 200.0, 340.0, 14), vec![(0.0, 0.8), (0.0, 0.3)]],
            vec![(0.65, 0.65), (-0.65, 0.65)],
        )),
        None,
    ]
}

const COLS: [f64; 2] = [-1.5, 1.5];
const ROWS: [f64; 5] = [13.55, 11.0, 8.45, 5.9, 3.35];
const BW: f64 = 1.3;
const BH: f64 = 1.1;
/// column, row of the sign he is blowing at
const BLOWN: (usize, usize) = (0, 1);
const FACE: f64 = -1.3;
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn legs(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    f.apply_ops(&{
        let mut all: Vec<Op> = vec![add(T.ball(v(0.0, 0.0, 0.0), v(2.3, 1.8, 1.7)), 0.0)];
        all.extend(bandit::leg_ops(jt, 1.0, 0.94));
        all.extend(bandit::leg_ops(jt, -1.0, 0.94));
        all
    });
    for g in [-1.0, 1.0] {
        // buttocks
        f.add(B.ball(v(g * 1.0, 3.4, 5.0), v(1.3, 1.35, 1.4)), 0.4);
    }
    // near foot, sole up behind him
    f.add(
        Union(
            vec![
                Box::new(B.ball(v(1.9, 4.3, 1.15), v(0.8, 0.85, 0.85))),
                Box::new(B.cone(v(1.9, 4.3, 1.1), v(1.95, 5.9, 0.85), 0.68, 0.78)),
                Box::new(B.ball(v(1.95, 6.0, 0.85), v(0.95, 0.75, 0.6))),
            ],
            0.3,
        ),
        0.25,
    );
    // far foot flat
    f.add(
        Union(
            vec![
                Box::new(B.ball(v(-2.2, -2.3, 0.85), v(0.75, 0.85, 0.8))),
                Box::new(B.cone(v(-2.2, -2.9, 1.1), v(-2.3, -4.6, 0.75), 0.75, 0.55)),
                Box::new(B.ball(v(-2.3, -4.5, 0.7), v(0.95, 0.85, 0.55))),
            ],
            0.3,
        ),
        0.25,
    );
    for (i, x) in cfg.choose(vec![-0.75, -0.36, 0.0, 0.34, 0.68], vec![-0.6, 0.0, 0.6]).into_iter().enumerate() {
        let r = cfg.choose(vec![0.24, 0.26, 0.27, 0.28, 0.36], vec![0.42, 0.44, 0.5])[i];
        f.add(B.cone(v(-2.3 + x, -5.1, 0.62), v(-2.3 + x, -5.45 + 0.1 * (i as f64 - 3.0).abs(), 0.55), r, r), 0.05);
        f.add(B.cone(v(1.95 - x, 6.5, 0.7), v(1.95 - x, 6.85 - 0.1 * (i as f64 - 3.0).abs(), 0.62), r, r), 0.05);
    }
}

fn torso(cfg: &Cfg, f: &mut Field) {
    f.apply_ops(&[
        add(T.ball(v(0.0, 0.15, 2.0), v(1.85, 1.45, 2.0)), 0.6),
        add(T.ball(v(0.0, 0.05, 4.7), v(2.4, 1.65, 2.5)), 0.7),
        add(T.cone(v(-2.2, 0.1, 6.3), v(2.2, 0.1, 6.3), 1.0, 1.0), 0.6),
        add(T.ball(v(-1.05, -1.2, 5.3), v(1.15, 0.6, 0.85)), 0.3),
        add(T.ball(v(1.05, -1.2, 5.3), v(1.15, 0.6, 0.85)), 0.3),
        add(Cone(T.p(v(0.0, 0.1, 6.8)), HEAD_C + HEAD_R * v(0.0, 0.5, -1.0), 1.2, 1.1), 0.5),
    ]);
    if !cfg.fdm {
        f.sub(
            Tube::new(&[1.0, 2.5, 4.0].into_iter().map(|z| T.p(v(0.0, -1.75, z))).collect::<Vec<_>>(), &vec![0.14; 3], false),
            0.15,
        );
        for z in [1.5, 2.6] {
            f.sub(
                Tube::new(
                    &linspace(-0.9, 0.9, 7).map(|x| T.p(v(x, -1.55 + 0.2 * x * x, z))).collect::<Vec<_>>(),
                    &vec![0.13; 7],
                    false,
                ),
                0.15,
            );
        }
        f.sub(T.sphere(v(0.0, -1.4, 0.95), 0.2), 0.06);
    }
}

fn loincloth(cfg: &Cfg, f: &mut Field) {
    f.add(T.ball(v(0.0, 0.05, -0.2), v(2.5, 2.05, 1.45)), 0.2);
    f.add(B.ball(v(0.0, 3.1, 5.1), v(2.65, 2.05, 1.7)), 0.15); // cloth drawn round the seat
    let aa = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>();
    for (z, r) in [(1.15, 0.42), (0.55, 0.42)] {
        let mut p: Vec<V3> = Vec::new();
        for a in aa.iter().copied() {
            let q = f.surface_point(T.p(v(0.0, 0.1, z)), T.r * v(a.sin(), -a.cos(), 0.0), 3.2);
            let q = q.unwrap_or_else(|| p[p.len() - 1]);
            p.push(q);
        }
        f.add(Tube::new(&p, &vec![cfg.pick(r, r + 0.08); p.len()], false), 0.06);
    }
    // front and back flaps with a cut border and tassels
    for (a, b, w) in [(v(0.35, 0.35, 5.9), v(0.35, -1.7, 0.95), 1.0), (v(0.0, 4.25, 6.7), v(0.0, 5.2, 1.5), 1.5)] {
        let (u, vv, n) = frame(b - a, v(0.0, -1.0, 0.0)); // u across, v outward, n down the flap
        let ln = (b - a).len();
        let l = Local { c: B.p(a), r: B.r * M3([u, vv, n]), s: 1.0 };
        f.add(l.cuboid(v(0.0, 0.0, ln / 2.0), v(w, cfg.pick(0.36, 0.52), ln / 2.0), 0.25, M3::ID), 0.1);
        let s = if vv[1] * (if a[1] > 2.0 { 1.0 } else { -1.0 }) > 0.0 { 1.0 } else { -1.0 };
        let y = s * cfg.pick(0.36, 0.52);
        let gr = cfg.pick(0.13, 0.2);
        for z in [ln - 0.5, ln - 1.9] {
            f.sub(l.cone(v(-w, y, z), v(w, y, z), gr, gr), 0.03);
        }
        let zz = linspace(-w, w, cfg.choose(7, 5))
            .enumerate()
            .map(|(i, x)| l.p(v(x, y, ln - 1.2 + 0.4 * (-1.0_f64).powf(i as f64))))
            .collect::<Vec<_>>();
        f.sub(Tube::new(&zz, &vec![gr; zz.len()], false), 0.03);
        for x in linspace(-w + 0.3, w - 0.3, cfg.choose(4, 2)) {
            f.add(l.cone(v(x, 0.0, ln - 0.1), v(x, 0.0, ln + 0.45), cfg.pick(0.33, 0.5), cfg.pick(0.33, 0.5)), 0.05);
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field, jt: &mut Joints) {
    // near hand on the hammer stone, resting on the thigh
    let (ax, out) = ((B.r * v(-0.75, -0.75, -0.25)).unit(), (B.r * v(0.35, 0.15, 1.0)).unit());
    let [e, w] = two_bone(jt.sh[1.0], STONE + out * 1.0 + B.r * v(0.2, 0.95, 0.1), 4.2, 4.3, B.r * v(1.0, 0.9, -0.2));
    (jt.elbow[1.0], jt.wrist[1.0]) = (e, w);
    f.apply_ops(&bandit::arm_ops(jt, 1.0, 1.0, true));
    f.add(Ellipsoid(STONE, v(1.0, 1.0, 2.55), place::frame(ax, UP)), 0.04);
    f.add(Cone(w, STONE + out * 1.2, 0.5, 0.5), 0.2);
    f.apply_ops(&human::grip_ops(cfg, STONE, ax, out, 0.78, 1.12, 1.0, 245.0, true));
    // far hand with the chisel, wrist over the raised knee
    let out = (B.r * v(-0.45, 0.35, 0.75)).unit();
    let [e, w] = two_bone(jt.sh[-1.0], CHISEL + out * 0.8 + B.r * v(0.0, 0.8, 0.0), 4.2, 4.2, B.r * v(-1.0, 0.5, -0.3));
    (jt.elbow[-1.0], jt.wrist[-1.0]) = (e, w);
    f.apply_ops(&bandit::arm_ops(jt, -1.0, 1.0, true));
    f.add(Cone(w, CHISEL + out * 0.85, 0.5, 0.5), 0.2);
    let (a, b) = (CHISEL - CHISEL_AX * 3.1, CHISEL + CHISEL_AX * 2.1);
    f.add(Cone(a + CHISEL_AX * 0.9, b, cfg.pick(0.46, 0.56), cfg.pick(0.52, 0.6)), 0.05);
    let m = place::frame(CHISEL_AX, B.r * v(1.0, 0.0, 0.0));
    f.add(
        Union(
            vec![
                Box::new(Cuboid(a + CHISEL_AX * 0.9, v(0.36, 0.62, 0.9), 0.2, m)),
                Box::new(Ellipsoid(b, v(0.72, 0.72, 0.45), m)),
            ],
            0.1,
        ),
        0.08,
    );
    f.apply_ops(&human::grip_ops(cfg, CHISEL, CHISEL_AX, out, 0.46, 1.12, 1.0, 245.0, true));
    for g in [-1.0, 1.0] {
        // wristlets of beads
        let (e, w) = (jt.elbow[g], jt.wrist[g]);
        let d = (w - e).unit();
        for t in [0.72, 0.84] {
            f.add(Ring(e + (w - e) * t, d.unit(), 0.55, cfg.pick(0.32, 0.42)), 0.05);
        }
    }
}

/// > 0 on the cloth (mm above the hem).
fn hem(x: f64, y: f64, z: f64) -> f64 {
    let th = x.atan2(y + 0.3);
    (z - 2.5 + 1.15 * y + 0.16 * (7.0 * th).sin().abs()) * 0.72
}

/// Short cape: the shoulders grown by the cloth, cut by a plane that drops from the throat to the small of the back.
fn short_cape(cfg: &Cfg, jt: &Joints) -> impl Prim + 'static {
    let el = |g: f64| jt.sh[g] + (jt.elbow[g] - jt.sh[g]) * 0.42;
    let mut parts: Vec<Box<dyn Prim>> = vec![
        Box::new(T.ball(v(0.0, 0.2, 4.4), v(2.4, 1.75, 2.9))),
        Box::new(T.cone(v(-2.2, 0.15, 6.3), v(2.2, 0.15, 6.3), 1.05, 1.05)),
        Box::new(T.cone(v(0.0, 0.2, 6.6), v(0.0, 0.0, 7.9), 1.25, 1.1)),
    ];
    for g in [-1.0, 1.0] {
        parts.push(Box::new(Cone(jt.sh[g], el(g), 1.15, 1.2)));
    }
    let u = Union(parts, 0.8);
    let (lo, hi) = u.bbox();
    let g = cfg.pick(0.18, 0.26);
    let (c, r) = (T.c, T.r);
    let cloth = move |p: V3| {
        let q = r.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let e = hem(x, y, z);
        let th = x.atan2(y + 0.3);
        let fold = 0.14 * (11.0 * th).sin() * ((7.0 - z) / 2.5).clamp(0.0, 1.0) * ((e - 1.3) / 0.5).clamp(0.0, 1.0);
        let band = 0.24 * (-((e - 0.85) / g).powi(2)).exp();
        smax(u.at(p) - 0.42 + fold + band, (-e).max(z - 7.7), 0.15) * 0.9
    };
    Func(cloth, lo - V3::splat(0.8), hi + V3::splat(0.8))
}

fn cape(cfg: &Cfg, f: &mut Field, jt: &Joints) -> Result<()> {
    f.add(short_cape(cfg, jt), 0.05);
    // knot at the throat with two ends, and a collar roll
    let q = f.surface_point(T.p(v(0.0, 0.0, 6.2)), T.r * v(0.0, -1.0, 0.0), 4.0).ok_or("no surface here")?;
    f.add(Ellipsoid(q, v(0.75, 0.6, 0.55), T.r), 0.1);
    for g in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[q, q + T.r * v(g * 0.5, -0.25, -0.8), q + T.r * v(g * 0.8, -0.05, -1.7)],
                &[cfg.pick(0.36, 0.5), cfg.pick(0.42, 0.52), cfg.pick(0.46, 0.56)],
                false,
            ),
            0.08,
        );
    }
    let p = linspace(0.0, 2.0 * PI, 25)
        .map(|a| T.p(v(1.5 * a.sin(), 0.1 - 1.5 * a.cos(), 7.35 + 0.1 * a.cos() * -4.0)))
        .collect::<Vec<_>>();
    f.add(Tube::new(&p, &vec![cfg.pick(0.4, 0.5); 25], false), 0.12);
    Ok(())
}

fn head(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    let (body, det) = bandit::head_at(cfg, (HEAD_C, HEAD_R, HS), false, false, 0.95, 0.0, true);
    f.apply_ops(&body);
    f.apply_ops(&det);
    f.add(l.cone(v(0.0, -2.05, 0.75), v(0.0, -2.55, -0.55), 0.24, 0.3), 0.15); // high-bridged nose
    // cheeks blown up, lips pushed out into a ring
    f.add(l.ball(v(0.0, -1.85, -1.5), v(0.75, 0.6, 0.55)), 0.2);
    for g in [-1.0, 1.0] {
        f.add(l.ball(v(g * 1.12, -1.4, -1.2), v(0.8, 0.88, 0.82)), 0.12);
        f.add(l.ell(v(g * 0.62, -2.02, 0.5), v(0.55, 0.26, 0.17), rot(0.0, g * -14.0, 0.0)), 0.08); // brows up
    }
    let m = l.p(v(0.0, -2.6, -1.42));
    f.add(l.cone(v(0.0, -2.0, -1.42), v(0.0, -2.6, -1.42), 0.5, 0.38), 0.1);
    f.add(Ring(m, (HEAD_R * v(0.0, 1.0, 0.0)).unit(), 0.3, cfg.pick(0.23, 0.36)), 0.05);
    if !cfg.fdm {
        f.sub(l.cone(v(0.0, -3.0, -1.42), v(0.0, -2.35, -1.42), 0.17, 0.17), 0.04);
    }
    // hair drawn up from the brow to a bound topknot
    f.add(l.ball(v(0.0, 0.45, 0.62), v(1.98, 2.2, 1.98)), 0.08);
    f.add(l.ball(v(0.0, 0.95, -0.35), v(1.72, 1.75, 1.55)), 0.12); // drawn up from the nape as well
    let top = v(0.0, 0.95, 2.6);
    f.add(l.cone(v(0.0, 0.7, 1.9), top, 1.05, 0.72), 0.35);
    for i in 0..cfg.choose(22, 12) {
        let a = 2.0 * PI * i as f64 / cfg.choose(22, 12) as f64;
        let mut pp: Vec<V3> = Vec::new();
        for t in linspace(0.02, 1.0, 9) {
            let back = 0.0_f64.max(-a.cos());
            let c = v(0.0, 0.45 + 0.25 * t, 0.5 + 1.2 * t - 0.9 * back * (1.0 - t));
            let dir = HEAD_R * v(a.sin(), -a.cos(), 0.12 - 0.75 * back * (1.0 - t) + 1.3 * t).unit();
            if let Some(p) = f.surface_point(l.p(c), dir, 3.2) {
                pp.push(p);
            }
        }
        if pp.len() > 2 {
            f.sub(Tube::new(&pp, &vec![cfg.pick(0.12, 0.18); pp.len()], false), 0.05);
        }
    }
    let mut band: Vec<V3> = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 41) {
        // headband
        let p = f.surface_point(l.p(v(0.0, 0.4, 0.95)), HEAD_R * v(a.sin(), -a.cos(), 0.1 * a.cos()), 3.4);
        let p = match p {
            Some(p) => p - HEAD_R * v(a.sin(), -a.cos(), 0.0) * 0.16,
            None => band[band.len() - 1],
        };
        band.push(p);
    }
    f.add(Tube::new(&band, &vec![cfg.pick(0.31, 0.44); 41], false), 0.05);
    for y in [0.0, 0.45] {
        // its tails, tied behind
        let q = l.p(v(0.2, 2.45, 0.65));
        f.add(
            Tube::new(
                &[q, q + HEAD_R * v(0.5 - 2.0 * y, 0.35, -0.9), q + HEAD_R * v(0.75 - 3.0 * y, 0.05, -2.0)],
                &[0.42, cfg.pick(0.38, 0.5), cfg.pick(0.42, 0.52)],
                false,
            ),
            0.08,
        );
    }
    for dz in [0.0, 0.42] {
        f.add(Ring(l.p(top + v(0.0, 0.0, dz)), (HEAD_R * v(0.0, 0.1, 1.0)).unit(), 0.72, cfg.pick(0.3, 0.42)), 0.05);
    }
    for i in 0..cfg.choose(7, 4) {
        // the ends of the hair fall open like a palm
        let a = 2.0 * PI * i as f64 / cfg.choose(7, 4) as f64 + 0.4;
        let d = v(a.sin(), a.cos() + 0.25, 0.0);
        let qq = undead::spline(
            &[
                l.p(top + v(0.0, 0.0, 0.3)),
                l.p(top + d * 0.45 + v(0.0, 0.0, 1.25)),
                l.p(top + d * 1.15 + v(0.0, 0.0, 1.6)),
                l.p(top + d * 1.7 + v(0.0, 0.0, 0.95)),
            ],
            4,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|w| interp(w, &[0.0, 0.5, 1.0], &[0.55, cfg.pick(0.5, 0.6), cfg.pick(0.33, 0.5)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    // ear spools
    for g in [-1.0, 1.0] {
        let c = v(g * 1.75, 0.2, -1.15);
        f.add(sculpt::disc(l.p(c), l.p(c + v(g * 0.62, 0.0, 0.0)), 0.72, 0.82, 0.1), 0.06);
        f.sub(l.sphere(c + v(g * 0.85, 0.0, 0.0), 0.4), 0.05);
    }
}

fn ring(x: f64, y: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<(f64, f64)> {
    linspace(a0, a1, n).map(|a| (x + r * a.to_radians().cos(), y + r * a.to_radians().sin())).collect::<Vec<_>>()
}

fn spiral(x: f64, y: f64, r: f64, turns: f64, a0: f64) -> Vec<(f64, f64)> {
    linspace(0.0, 1.0, 26)
        .map(|t| {
            (
                x + r * (1.0 - 0.85 * t) * (a0 + turns * 2.0 * PI * t).cos(),
                y + r * (1.0 - 0.85 * t) * (a0 + turns * 2.0 * PI * t).sin(),
            )
        })
        .collect::<Vec<_>>()
}

fn glyph(cfg: &Cfg, f: &mut Field, x: f64, z: f64, g: &Glyph) {
    let r = cfg.pick(0.19, 0.25);
    let y = FACE - 0.02;
    let p = |u: f64, vv: f64| S.p(v(x + u * BW * 0.74, y, z + vv * BH * 0.72));
    let (strokes, dots) = g;
    for s in strokes.iter() {
        f.sub(Tube::new(&s.iter().copied().map(|q| p(q.0, q.1)).collect::<Vec<_>>(), &vec![r; s.len()], false), 0.03);
    }
    for &(u, vv) in dots {
        f.sub(Sphere(p(u, vv), cfg.pick(0.27, 0.32)), 0.03);
    }
}

fn slab(cfg: &Cfg, f: &mut Field) {
    let n = Noise3::new(1.1, 7);
    // face flat; sides and back roughly dressed, crown stepped at the corners
    let box_ = Union(
        vec![
            Box::new(S.cuboid(v(0.0, 0.0, SH / 2.0 - 0.3), v(SW, ST, SH / 2.0 + 0.3), 0.3, M3::ID)),
            Box::new(S.cuboid(v(0.0, 0.0, 1.0), v(SW + 0.35, ST + 0.35, 1.0), 0.3, M3::ID)),
        ],
        0.1,
    );
    let (lo, hi) = box_.bbox();
    let rough = {
        move |p: V3| {
            let ly = (p[0] - S.c[0]) * S.r.0[1][0] + (p[1] - S.c[1]) * S.r.0[1][1];
            let w = ((ly + ST - 0.5) / 0.5).clamp(0.0, 1.0);
            let pecks = 0.13 * (2.1 * p[2] + 1.3 * n.at(p)).sin().abs();
            (box_.at(p) + w * (0.16 * n.at(p) + pecks)) * 0.85
        }
    };
    f.add(Func(rough, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.1);
    for g in [-1.0, 1.0] {
        f.sub(S.cuboid(v(g * SW, 0.0, SH), v(0.75, 3.0, 0.6), 0.0, M3::ID), 0.05);
    }
    f.sub(S.cuboid(v(0.0, FACE, 8.45), v(SW - 0.6, 0.42, 6.55), 0.1, M3::ID), 0.05); // sunk field
    let blocks = {
        let mut list = Vec::new();
        for r in 0..5 {
            for c in 0..2 {
                list.push((c, r));
            }
        }
        list
    };
    for ((c, r), g) in blocks.iter().copied().zip(glyphs()) {
        let (x, z) = (COLS[c], ROWS[r]);
        f.add(S.cuboid(v(x, FACE + 0.45, z), v(BW, 0.45, BH), 0.32, M3::ID), 0.04);
        if let Some(g) = g {
            glyph(cfg, f, x, z, &g);
        } else {
            // still to be cut: a drawn frame and the first stroke
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)]
                .into_iter()
                .map(|(u, vv)| S.p(v(x + u * 0.85, FACE, z + vv * 0.7)))
                .collect::<Vec<_>>();
            f.sub(Tube::new(&q, &vec![cfg.pick(0.13, 0.22); 5], false), 0.03);
        }
    }
    // vine up the back
    let qq = undead::spline(
        &[
            (3.0, ST + 0.6, 0.2),
            (2.0, ST + 0.05, 3.0),
            (2.6, ST + 0.05, 6.0),
            (0.9, ST + 0.05, 8.5),
            (1.4, ST + 0.05, 11.5),
            (-0.6, ST + 0.05, 13.0),
        ]
        .into_iter()
        .map(|p| S.p(v(p.0, p.1, p.2)))
        .collect::<Vec<_>>(),
        6,
    );
    f.add(Tube::new(&qq, &linspace(cfg.pick(0.5, 0.6), cfg.pick(0.33, 0.5), qq.len()).collect::<Vec<_>>(), false), 0.08);
    for i in (3..qq.len()).step_by(3) {
        let g = if i / 3 % 2 != 0 { 1.0 } else { -1.0 };
        let d = S.r * v(g, 0.12, 0.45).unit();
        let w = S.r * v(0.0, 1.0, 0.0);
        let m = M3([w.cross(d), w, d]);
        let c = qq[i] + d * 0.95 + w * 0.12;
        f.add(Ellipsoid(c, v(0.68, cfg.pick(0.38, 0.52), 1.05), m), 0.06);
        if !cfg.fdm {
            f.sub(Cone(c - d * 0.8 + w * 0.42, c + d * 0.8 + w * 0.42, 0.13, 0.13), 0.04);
        }
    }
}

/// The breath lands on the sign and rolls away over the stone in curls, up toward the iguana.
fn dust(cfg: &Cfg, f: &mut Field) {
    let (x0, z0) = (COLS[BLOWN.0], ROWS[BLOWN.1]);
    let y = FACE + 0.05;
    let puffs = vec![v(-1.3, 0.75, 0.75), v(-1.75, -0.35, 0.65), v(-1.95, 1.4, 0.8), v(-1.75, 2.3, 0.7), v(-0.9, 2.3, 0.45)];
    f.add(
        Union(
            puffs
                .iter()
                .copied()
                .map(|V3([u, vv, r])| Box::new(S.ball(v(x0 + u, y, z0 + vv), v(r, 0.55, r))) as Box<dyn Prim>)
                .collect::<Vec<_>>(),
            0.3,
        ),
        0.12,
    );
    // scrolls, the way breath and speech are drawn on the slabs themselves
    for (u, vv, ln, r) in cfg
        .choose(
            vec![(-1.65, -0.35, 1.2, 0.72), (-1.85, 1.2, 1.5, 0.84), (-1.4, 2.55, 1.2, 0.68)],
            vec![(-1.75, -0.1, 1.5, 1.0), (-1.6, 2.1, 1.6, 1.05)],
        )
        .into_iter()
    {
        let a = linspace(0.0, cfg.pick(1.45, 1.15) * 2.0 * PI, 26).collect::<Vec<_>>();
        let t = a.iter().copied().map(|t| t / a[a.len() - 1]).collect::<Vec<_>>();
        let rr = t.iter().copied().map(|w| r * (1.0 - 0.72 * w)).collect::<Vec<_>>();
        let p = a
            .iter()
            .copied()
            .zip(rr.iter().copied())
            .zip(t.iter().copied())
            .map(|((a, b), c)| (a, b, c))
            .map(|(b, q, w)| S.p(v(x0 + u + q * (1.57 + b).cos(), y - 0.5 - 0.12 * w, z0 + vv + q * (1.57 + b).sin())))
            .collect::<Vec<_>>();
        let p = {
            let mut all: Vec<V3> =
                vec![S.p(v(x0 + u + ln, y - 0.2, z0 + vv - 0.35)), S.p(v(x0 + u + ln * 0.55, y - 0.4, z0 + vv + r * 0.55))];
            all.extend(p);
            all
        };
        let p = undead::spline(&p, 2);
        f.add(
            Tube::new(
                &p,
                &linspace(0.0, 1.0, p.len())
                    .map(|w| interp(w, &[0.0, 0.3, 1.0], &[cfg.pick(0.25, 0.45), cfg.pick(0.33, 0.45), cfg.pick(0.27, 0.42)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.05,
        );
    }
}

/// Stretched along the top of the slab, head hung over the edge, eyes shut against the dust.
fn iguana(cfg: &Cfg, f: &mut Field) {
    let t = SH;
    let qq = undead::spline(
        &[
            (2.6, 1.75, t - 5.6),
            (3.1, 1.75, t - 3.6),
            (2.5, 1.7, t - 1.4),
            (1.9, 1.0, t + 0.35),
            (0.9, 0.3, t + 0.75),
            (-0.5, 0.1, t + 0.85),
            (-1.7, -0.4, t + 0.75),
            (-2.3, -1.2, t + 0.5),
        ]
        .into_iter()
        .map(|p| S.p(v(p.0, p.1, p.2)))
        .collect::<Vec<_>>(),
        6,
    );
    let u = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &qq,
            &u.iter()
                .copied()
                .map(|w| interp(w, &[0.0, 0.35, 0.5, 0.7, 0.88, 1.0], &[cfg.pick(0.33, 0.5), 0.55, 0.85, 1.02, 0.8, 0.66]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.1,
    );
    let d = v(-0.35, -1.0, -0.38).unit();
    let m = S.r * place::frame(d, UP); // u across, v up, w along the snout
    let h = Local { c: S.p(v(-2.4, -1.6, t + 0.35)), r: m, s: 1.0 };
    f.add(
        Union(
            vec![
                Box::new(h.ball(v(0.0, 0.0, 0.0), v(0.78, 0.66, 0.85))),
                Box::new(h.ball(v(0.0, -0.1, 0.8), v(0.56, 0.45, 0.72))),
            ],
            0.2,
        ),
        0.12,
    );
    f.add(h.ball(v(0.0, -0.65, 0.05), v(cfg.pick(0.33, 0.5), 0.75, 0.6)), 0.1); // dewlap
    if !cfg.fdm {
        f.sub(
            Tube::new(
                &linspace(-0.75, 0.75, 13).map(|x| h.p(v(x, -0.2, 1.5 - 1.6 * x.abs().powf(1.5)))).collect::<Vec<_>>(),
                &vec![0.11; 13],
                false,
            ),
            0.03,
        );
    }
    for g in [-1.0, 1.0] {
        f.add(h.sphere(v(g * 0.5, 0.32, 0.28), cfg.pick(0.34, 0.42)), 0.05);
        if !cfg.fdm {
            f.sub(
                Tube::new(
                    &[(-1.0, 0.6), (0.0, -0.4), (1.0, 0.6)]
                        .into_iter()
                        .map(|(c, s)| h.p(v(g * 0.86, 0.3 + s * 0.16, 0.28 + 0.26 * c)))
                        .collect::<Vec<_>>(),
                    &vec![0.1; 3],
                    false,
                ),
                0.03,
            );
            f.sub(h.sphere(v(g * 0.2, 0.12, 1.45), 0.1), 0.03);
        }
    }
    for i in (qq.len() / 3..qq.len() - 1).step_by(cfg.choose(2, 4)) {
        // crest
        let w = interp(u[i], &[0.0, 0.35, 0.5, 0.7, 0.88, 1.0], &[0.33, 0.55, 0.85, 1.02, 0.8, 0.66]);
        let tan = (qq[i + 1] - qq[i - 1]).unit();
        let nrm = (UP + S.r * v(0.0, 0.5, 0.0) * (if u[i] < 0.55 { 1.0 } else { 0.0 }) - tan * UP.dot(tan)).unit();
        f.add(
            Cone(qq[i] + nrm * (w - 0.15), qq[i] + nrm * (w + cfg.pick(0.5, 0.4)), cfg.pick(0.36, 0.5), cfg.pick(0.24, 0.42)),
            0.05,
        );
    }
    for ((x, y), (kx, ky), V3([px, py, pz])) in [
        ((-1.2, -0.7), (-0.6, -1.55), v(-0.9, -1.45, t - 0.75)),
        ((-1.2, 0.5), (-1.5, 1.4), v(-1.8, 1.45, t - 0.75)),
        ((1.1, -0.4), (1.7, -1.45), v(1.3, -1.45, t - 0.8)),
        ((1.2, 0.9), (0.6, 1.7), v(0.4, 1.5, t - 0.9)),
    ] {
        let (a, k, p) = (S.p(v(x, y, t + 0.6)), S.p(v(kx, ky, t + 0.45)), S.p(v(px, py, pz)));
        f.add(Tube::new(&[a, k, p], &[0.5, cfg.pick(0.42, 0.52), cfg.pick(0.36, 0.5)], false), 0.08);
        for q in cfg.choose(vec![-0.4, 0.0, 0.4], vec![0.0]).into_iter() {
            f.add(Cone(p, p + S.r * v(q, 0.1 * (-py).signum(), -0.6), cfg.pick(0.3, 0.46), cfg.pick(0.3, 0.46)), 0.04);
        }
    }
}

fn floor(f: &mut Field) {
    let ground = heightfield(Style::Flagstone, 11);
    let d = move |p: V3| {
        let h = ground(p[0], p[1]);
        let fade = ((11.45 - p[0].hypot(p[1])) / 0.8).clamp(0.0, 1.0);
        (p[2] - H - ((h + 0.12) * fade - 0.12)) * 0.75
    };
    f.add(Func(d, at(-12.5, -12.5, -0.6), at(12.5, 12.5, 1.0)), 0.0);
}

/// numpy's `standard_gamma` for a shape above 1 (Marsaglia and Tsang).
fn gamma(rng: &mut Rng, shape: f64) -> f64 {
    let b = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * b).sqrt();
    loop {
        let (x, mut t) = loop {
            let x = rng.normal(0.0, 1.0);
            let t = 1.0 + c * x;
            if t > 0.0 {
                break (x, t);
            }
        };
        t = t * t * t;
        let u = rng.unit();
        if u < 1.0 - 0.0331 * (x * x) * (x * x) || u.ln() < 0.5 * x * x + b * (1.0 - t + t.ln()) {
            return b * t;
        }
    }
}

fn chips(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(5);
    for _ in 0..cfg.choose(26, 14) {
        let x = rng.uniform(-3.4, 3.6);
        let (ga, gb) = (gamma(&mut rng, 1.2), gamma(&mut rng, 2.2));
        let y = -ST - 0.7 - 2.6 * (ga / (ga + gb));
        let p = S.p(v(x, y, 0.35));
        if p[0].hypot(p[1]) > 10.6 {
            continue;
        }
        let r = rng.uniform(cfg.pick(0.35, 0.5), 0.75);
        let ry = r * rng.uniform(0.6, 1.0);
        let tilt = rng.uniforms(-35.0, 35.0, 2);
        let turn = rot(tilt[0], tilt[1], rng.uniform(0.0, 180.0));
        f.add(Cuboid(p, v(r, ry, cfg.pick(0.3, 0.45).max(r * 0.6)), 0.1, turn), 0.05);
    }
    f.add(S.ball(v(-0.8, -ST - 0.6, 0.2), v(2.6, 1.0, 0.75)), 0.4); // drift of dust at the foot
}

fn paint(cfg: &Cfg, f: &mut Field) {
    let c = at(0.6, -7.6, 0.1);
    for a in [90.0_f64, 210.0, 330.0] {
        // tripod pot with a painted band
        let e = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        f.add(Cone(c + e * 1.35 + UP * 0.35, c + e * 1.2 + UP * 1.2, cfg.pick(0.45, 0.55), 0.65), 0.1);
    }
    f.add(Ellipsoid(c + UP * 1.9, v(2.0, 2.0, 1.25), M3::ID), 0.1);
    f.add(sculpt::disc(c + UP * 2.5, c + UP * 3.3, 1.45, 1.75, 0.1), 0.1);
    f.add(Ring(c + UP * 3.25, UP, 1.62, cfg.pick(0.3, 0.42)), 0.05);
    f.sub(sculpt::disc(c + UP * 2.9, c + UP * 4.0, 1.25, 1.35, 0.1), 0.05);
    let p = linspace(0.0, 2.0 * PI, 17)
        .enumerate()
        .map(|(i, a)| c + UP * (1.95 + 0.28 * (-1.0_f64).powf(i as f64)) + v(a.sin(), a.cos(), 0.0) * 1.99)
        .collect::<Vec<_>>();
    f.sub(Tube::new(&p, &vec![cfg.pick(0.15, 0.22); 17], false), 0.04);
    let (a, b) = (c + v(0.3, 0.2, 2.7), c + v(2.0, 1.1, 5.9));
    f.add(Cone(a, b, cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.48)), 0.06);
    let d = (b - a).unit();
    f.add(
        Tube::new(
            &[b - d * 0.1, b + d * 0.6, b + d * 1.6],
            &[cfg.pick(0.42, 0.55), cfg.pick(0.52, 0.62), cfg.pick(0.27, 0.42)],
            false,
        ),
        0.05,
    );
    f.add(Ring(b, d.unit(), 0.36, cfg.pick(0.24, 0.36)), 0.04);
    for (x, y, r) in [(-2.6, -0.9, 0.55), (-2.4, 0.3, 0.4), (-3.1, -0.1, 0.35)] {
        // spilled drops
        f.add(Ellipsoid(c + v(x, y, 0.2), v(r, r, 0.38), M3::ID), 0.1);
    }
}

/// The one that went wrong: a small tablet snapped across its sign.
fn tablet(cfg: &Cfg, f: &mut Field) {
    for (g, c, r) in [(-1.0, at(6.0, -6.7, 0.75), rot(9.0, 4.0, 28.0)), (1.0, at(8.7, -5.0, 0.7), rot(-6.0, -7.0, 44.0))] {
        let l = Local { c, r, s: 1.0 };
        f.add(l.cuboid(v(0.0, 0.0, 0.0), v(1.35, 1.55, 0.5), 0.12, M3::ID), 0.05);
        let e = -g; // broken edge faces the other half
        for (i, y) in [-1.2, -0.4, 0.4, 1.2].into_iter().enumerate() {
            f.add(
                l.cuboid(
                    v(e * 1.25, y, -0.05),
                    v(0.2 + 0.25 * (i % 2) as f64, 0.4, 0.42),
                    0.08,
                    rot(0.0, 0.0, 14.0 * (-1.0_f64).powf(i as f64)),
                ),
                0.05,
            );
        }
        let arc = linspace(-1.35, 1.35, 11).map(|a| l.p(v(e * (1.45 - 0.95 * a.cos()), 0.95 * a.sin(), 0.5))).collect::<Vec<_>>();
        f.sub(Tube::new(&arc, &vec![cfg.pick(0.2, 0.27); 11], false), 0.03);
        f.sub(l.sphere(v(e * 0.95, 0.1 * g, 0.55), cfg.pick(0.28, 0.34)), 0.03);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (rr, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 23.0), cfg.vox(cfg.pick(0.115, 0.142)));
    let mut jt = joints();
    floor(&mut f);
    slab(cfg, &mut f);
    chips(cfg, &mut f);
    dust(cfg, &mut f);
    iguana(cfg, &mut f);
    legs(cfg, &mut f, &jt);
    torso(cfg, &mut f);
    loincloth(cfg, &mut f);
    arms(cfg, &mut f, &mut jt);
    cape(cfg, &mut f, &jt)?;
    head(cfg, &mut f);
    paint(cfg, &mut f);
    tablet(cfg, &mut f);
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
    let crown = HEAD_C + HEAD_R * v(0.0, 0.3, 2.6) * HS;
    figure(common::largest(out), &[("height", crown[2] - H)])
}
