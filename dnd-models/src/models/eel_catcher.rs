//! Eel Catcher (#1795), Medium NPC, 25 mm base: a swamp villager losing the fight with his catch.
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
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::prims::Diff;
use crate::kits::sculpt;
use crate::kits::undead;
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
/// water level above the base top
const WATER: f64 = 0.45;
static T: LazyLock<Local> = LazyLock::new(|| Local { c: at(0.0, 1.3, 11.3), r: rot(-13.0, 5.0, -6.0), s: 1.0 });
/// turned to the eel, chin tucked in
const HEAD_R: M3 = M3([
    v(0.9671072580770909, -0.2232743032966611, -0.12186934340514748),
    v(0.21374566578158366, 0.9730516355936326, -0.08650609705762917),
    v(0.13789975248055633, 0.057611630387856744, 0.9887692138764507),
]);
const HEAD_C: V3 = v(1.1767164980351654, 3.283954418444573, 26.65326142024379);
const HS: f64 = 1.05;
const TORSO: [[f64; 4]; 8] = [
    [-2.2, 2.3, 2.0, 0.1],
    [-0.4, 2.8, 2.3, 0.1],
    [1.8, 2.65, 2.2, -0.05],
    [4.0, 2.7, 2.15, -0.05],
    [6.0, 3.0, 2.15, 0.0],
    [7.5, 2.95, 1.9, 0.1],
    [8.7, 1.95, 1.5, 0.15],
    [9.6, 1.3, 1.25, 0.1],
];
static BUCKET: LazyLock<Local> =
    LazyLock::new(|| Local { c: at(3.6, -7.3, 2.35 + WATER), r: place::frame(v(-0.97, 0.22, -0.1).unit(), UP), s: 1.0 });
const BUCKET_L: f64 = 4.7;
const LEGS: Pair<(V3, V3, V3, M3)> = Pair([
    (
        v(-1.468960444013595, 1.3865369198117878, 14.335177139228596),
        v(-2.9, -1.0, 10.4),
        v(-2.5, 2.4, 6.1),
        M3([v(0.9271838545667874, -0.374606593415912, 0.0), v(0.374606593415912, 0.9271838545667874, 0.0), v(0.0, 0.0, 1.0)]),
    ),
    (
        v(1.387707923603018, 0.8903415421257166, 14.127244494793889),
        v(3.1, -3.5, 13.8),
        v(3.4, -5.8, 9.9),
        M3([
            v(0.9727892058317135, 0.20677272882130043, 0.10452846326765347),
            v(-0.16893360853129546, 0.9417612261035846, -0.29077006193290933),
            v(-0.15856417289507505, 0.26519960713331736, 0.951066018450052),
        ]),
    ),
]);
const FIST: V3 = v(-8.9, -1.9, 24.2);
const FR: f64 = 9.7;
const SPILL: V3 = v(1.3197017558973911, -6.7828189549458, 5.764917706793545);
const FLOW: V3 = v(-0.9752315205891531, 0.2211865304429007, -0.0);
const STAKES: [(f64, f64); 7] = [(22.0, 6.6), (43.0, 8.0), (64.0, 7.0), (85.0, 8.7), (106.0, 7.4), (127.0, 8.3), (148.0, 6.9)];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
    arms: Pair<(V3, V3, V3, V3)>,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Torso in the frame T. grow offsets it; top(th) cuts it off above (the bib); folds: depth of the cloth folds.
struct Torso {
    g: f64,
    top: Option<fn(f64) -> f64>,
    k: f64,
    ph: f64,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Torso {
    fn new(cfg: &Cfg, grow: f64, top: Option<fn(f64) -> f64>, folds: f64, ph: f64) -> Torso {
        let f = (1..4).map(|i| Pchip::new(TORSO.iter().map(|r| r[0]).collect(), TORSO.iter().map(|r| r[i]).collect())).collect();
        Torso {
            g: grow,
            top,
            k: folds,
            ph,
            f,
            lo: T.p(v(0.0, 0.0, 3.7)) - V3::splat(7.4),
            hi: T.p(v(0.0, 0.0, 3.7)) + V3::splat(7.4),
            cfg: *cfg,
        }
    }
}

impl Prim for Torso {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let [x, y, z0] = T.r.inv(p - T.c).0;
        let z = z0.clamp(TORSO[0][0], TORSO[TORSO.len() - 1][0]);
        let [rx, ry, cy]: [f64; 3] = std::array::from_fn(|i| self.f[i].at(z));
        let y = y - cy;
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let mut rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let a = th + 0.16 * z + self.ph; // folds run round the body as he twists
        rc += self.k * ((5.0 * a).sin() + 0.55 * (8.0 * a - 0.5 * z).sin()) * ((8.5 - z) / 2.0).clamp(0.0, 1.0);
        // sagging creases at the small of the back and the belt
        rc += self.k * 0.9 * (2.9 * z + 1.3 * (2.0 * th + 0.5).sin()).sin() * (-((z - 1.8) / 1.7).powi(2)).exp();
        let mut hi = z0 - TORSO[TORSO.len() - 1][0];
        if let Some(top) = self.top {
            let zt = top(th);
            rc += self.cfg.pick(0.16, 0.12) * ((z0 - zt + 0.75) / 0.1).clamp(0.0, 1.0); // hemmed edge
            hi = z0 - zt;
        }
        smax(0.85 * (r - rc - self.g), (TORSO[0][0] - z0).max(hi), 0.2)
    }
}

/// Upper edge of the waders: high across the chest, low under the arms, middling at the back.
fn bib_top(th: f64) -> f64 {
    let c = th.cos();
    3.7 + 2.7 * ((c - 0.25) / 0.45).clamp(0.0, 1.0).powf(1.5) + 0.9 * (-c).clamp(0.0, 1.0)
}

/// Baggy oiled-canvas waders ending in heavy boots: the right foot in the water, the left on the bucket.
fn legs(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for (hip, knee, ankle, r) in LEGS.0 {
        let l = Local { c: ankle, r, s: 1.0 }; // boot frame: ankle at the origin, sole at z = -2.1, toe along -y
        let (th, sh) = ((knee - hip).unit(), (ankle - knee).unit());
        let fr = ((hip - knee).unit() + (ankle - knee).unit()).unit() * -1.0; // front of the knee
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 2.15, 1.62)),
                    Box::new(Ellipsoid(knee, V3::splat(1.62), M3::ID)),
                    Box::new(Cone(knee, ankle - sh * 0.4, 1.6, 1.42)),
                    Box::new(Ellipsoid(knee + sh * 1.9 - fr * 0.45, v(1.45, 1.45, 1.8), place::frame(sh, UP))),
                    Box::new(Ellipsoid(hip + th * 1.8 - fr * 0.4, v(1.95, 1.95, 2.4), place::frame(th, UP))),
                ],
                0.6,
            ),
            0.7,
        );
        f.add(
            Union(
                vec![
                    Box::new(Cone(l.p(v(0.0, 0.05, -0.9)), ankle - sh * 1.3, 1.2, 1.36)),
                    Box::new(l.ball(v(0.0, -1.15, -1.15), v(1.12, 1.9, 0.95))),
                    Box::new(l.ball(v(0.0, -2.3, -1.25), v(1.1, 1.15, 0.8))),
                    Box::new(l.ball(v(0.0, 0.45, -1.2), v(1.0, 1.05, 0.95))),
                ],
                0.4,
            ),
            0.12,
        );
        f.add(l.cuboid(v(0.0, -1.0, -1.88), v(1.16, 2.3, cfg.pick(0.26, 0.45)), 0.24, M3::ID), 0.05); // sole
        f.add(l.cuboid(v(0.0, 0.78, -2.0), v(1.0, 0.7, 0.42), 0.18, M3::ID), 0.05); // heel
        f.add(Ring(ankle - sh * 1.35, sh.unit(), 1.4, cfg.pick(0.3, 0.42)), 0.08); // bonded seam of boot and leg
        // creases: crossing behind and in front of the knee, sagging above the boot
        let u = fr.cross(sh).unit();
        for (c, ax, t0, sg, rr) in [
            (knee, sh, 0.7, -1.0, 0.42),
            (knee, sh, 1.7, -1.0, 0.36),
            (knee, th, -0.9, -1.0, 0.42),
            (knee, th, -2.0, -1.0, 0.34),
            (knee, th, -1.3, 1.0, 0.3),
            (knee, sh, 1.3, 1.0, 0.3),
            (ankle, sh, -2.1, 1.0, 0.34),
            (ankle, sh, -2.8, -1.0, 0.34),
        ] {
            let m = (fr * sg - ax * (fr * sg).dot(ax)).unit();
            let aa = linspace(-1.35, 1.35, 11).collect::<Vec<_>>();
            let rays: Vec<(V3, V3)> = aa
                .iter()
                .map(|&a| (c + ax * (t0 + 0.3 * a * a * (if t0 > 0.0 { 1.0 } else { -1.0 })), m * a.cos() + u * a.sin()))
                .collect();
            human::fold_path(f, &rays, rr, rr * 0.6, 0.22, true, 0.0, 3.2, 1.6);
        }
    }
    // patch sewn on the raised knee
    let (_, knee, _, _) = LEGS[1.0];
    let q = f.surface_point(knee, v(0.15, -0.8, 0.6), 3.0).ok_or("no surface here")?;
    let n = human::grad(f, q);
    if !cfg.fdm {
        let t = n.cross(UP).unit();
        let p = Local { c: q, r: M3([t, n, t.cross(n)]), s: 1.0 };
        f.add(p.cuboid(v(0.0, -0.05, 0.0), v(0.85, 0.24, 0.75), 0.1, M3::ID), 0.05);
        for i in 0..12 {
            let a = i as f64 * PI / 6.0;
            f.add(
                p.ball(
                    v((-0.8_f64).max(0.8_f64.min(1.1 * a.cos())), 0.17, (-0.7_f64).max(0.7_f64.min(1.0 * a.sin()))),
                    v(0.12, 0.12, 0.12),
                ),
                0.03,
            );
        }
    }
    Ok(())
}

fn on_torso(f: &Field, deg: f64, z: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(T.p(v(0.0, 0.0, z)), T.r * v(a.sin(), -a.cos(), 0.0), 4.5).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Torso::new(cfg, 0.0, None, 0.14, 0.0), 0.4);
    f.add(Torso::new(cfg, cfg.pick(0.34, 0.42), Some(bib_top), 0.13, 0.7), 0.1);
    // braces: over each shoulder from the bib to the back
    for sx in [-1.0, 1.0] {
        let rays = [
            (5.4, v(0.1 * sx, -1.0, 0.0)),
            (6.3, v(0.1 * sx, -1.0, 0.0)),
            (7.1, v(0.1 * sx, -1.0, 0.2)),
            (7.4, v(0.1 * sx, -0.7, 0.7)),
            (7.4, v(0.1 * sx, 0.0, 1.0)),
            (7.3, v(0.0, 0.7, 0.7)),
            (6.8, v(-0.1 * sx, 1.0, 0.1)),
            (5.6, v(-0.3 * sx, 1.0, 0.0)),
            (4.3, v(-0.45 * sx, 1.0, 0.0)),
        ]
        .into_iter()
        .map(|(z, d)| (T.p(v(sx * 1.5, 0.0, z)), T.r * d.unit()))
        .collect::<Vec<_>>();
        let mut pts: Vec<(V3, V3)> = Vec::new();
        for (o, d) in rays.iter().copied() {
            if let Some(q) = f.surface_point(o, d, 4.0) {
                pts.push((q, human::grad(f, q)));
            }
        }
        biped::strap(cfg, f, &pts, 0.95, cfg.pick(0.34, 0.5), 0.08, false, 0, 0.28);
        let (q, n) = pts[0];
        f.add(Ellipsoid(q + n * 0.22, v(0.52, 0.52, 0.3), place::frame(n, UP)), 0.04); // button
        if !cfg.fdm {
            f.sub(Sphere(q + n * 0.62, 0.2), 0.05);
        }
    }
    // rope belt with a knot, a sheathed knife on the left hip
    let pts = {
        let mut list = Vec::new();
        for a in linspace(0.0, 360.0, 37) {
            list.push(on_torso(f, a, 0.9 + 0.12 * a.to_radians().sin())?);
        }
        list
    };
    let ring = pts.iter().copied().map(|(q, n)| q + n * 0.1).collect::<Vec<_>>();
    let r = cfg.pick(0.4, 0.52);
    f.add(Tube::new(&ring, &vec![r; ring.len()], false), 0.05);
    if !cfg.fdm {
        f.apply_ops(&parts::rope(&ring, r));
    }
    let (q, n) = on_torso(f, 12.0, 0.9)?;
    f.add(Sphere(q + n * 0.15, 0.68), 0.1);
    for (dx, l) in [(-0.5, 1.9), (0.45, 1.5)] {
        let e = q + T.r * v(dx, -0.25, -l);
        f.add(
            Tube::new(&undead::spline(&[q + n * 0.2, (q + e) / 2.0 + n * 0.35, e + n * 0.1], 4), &vec![r * 0.95; 9], false),
            0.06,
        );
    }
    let (q, n) = on_torso(f, 82.0, 0.5)?;
    let k = Local { c: q + n * 0.35, r: place::frame((T.r * v(0.05, 0.4, -1.0)).unit(), n), s: 1.0 };
    f.add(k.cuboid(v(0.0, 0.0, 1.2), v(0.62, 0.42, 1.7), 0.3, M3::ID), 0.08);
    f.add(k.cone(v(0.0, 0.0, -0.8), v(0.0, 0.0, -2.4), 0.42, 0.5), 0.05);
    f.add(k.cuboid(v(0.0, 0.0, -0.65), v(0.7, 0.45, 0.25), 0.15, M3::ID), 0.05);
    // breast pocket on the bib
    let (q, n) = on_torso(f, -4.0, 4.1)?;
    let p = Local { c: q, r: M3([n.cross(T.r.0[2]).unit(), n, (T.r.0[2] - n * n.dot(T.r.0[2])).unit()]), s: 1.0 };
    f.add(p.cuboid(v(0.0, -0.05, 0.0), v(1.15, cfg.pick(0.24, 0.35), 0.95), 0.15, M3::ID), 0.05);
    f.add(p.cuboid(v(0.0, 0.0, 0.75), v(1.25, cfg.pick(0.36, 0.5), 0.32), 0.15, M3::ID), 0.05);
    // open shirt collar
    for sx in [-1.0, 1.0] {
        let qq = undead::spline(
            &[T.p(v(sx * 0.2, -1.8, 7.3)), T.p(v(sx * 1.2, -1.3, 8.6)), T.p(v(sx * 1.6, 0.3, 9.2)), T.p(v(0.0, 1.5, 9.4))],
            5,
        );
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.3, 0.42), 0.4, qq.len()).collect::<Vec<_>>(), false), 0.2);
    }
    Ok(())
}

/// Creases gathered on the inside of the elbow j.
fn sleeve_creases(f: &mut Field, a: V3, j: V3, b: V3) {
    let (d0, d1) = ((a - j).unit(), (b - j).unit());
    let (inn, u) = ((d0 + d1).unit(), d1.cross(d0 + d1).unit());
    for (ax, t, r) in [(d1, 0.6, 0.28), (d1, 1.4, 0.24), (d0, 0.6, 0.3), (d0, 1.5, 0.28), (d0, 2.5, 0.24)] {
        let m = (inn - ax * inn.dot(ax)).unit();
        let aa = linspace(-1.5, 1.5, 11).collect::<Vec<_>>();
        let rays: Vec<(V3, V3)> = aa.iter().map(|&q| (j + ax * (t + 0.25 * q * q), m * q.cos() + u * q.sin())).collect();
        human::fold_path(f, &rays, r, r * 0.7, 0.2, true, 0.0, 2.6, 1.6);
    }
}

fn arms(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for (sx, hand, pole) in [(-1.0, FIST, v(-0.35, 0.3, -1.0)), (1.0, at(10.0, 1.7, 22.3), v(0.25, 0.5, -1.0))] {
        let s = T.p(v(sx * 3.15, 0.1, 7.6));
        let (e, w) = place::two_bone(s, hand, 5.0, 4.8, pole);
        let d = (w - e).unit();
        let w = w - d * 1.15;
        st.arms[sx] = (s, e, w, hand);
        f.add(
            Union(
                vec![Box::new(Cone(s, e, 1.55, 1.15)), Box::new(Sphere(e, 1.15)), Box::new(Cone(e, e + d * 1.5, 1.15, 1.12))],
                0.4,
            ),
            0.55,
        );
        f.add(
            Union(
                vec![Box::new(Cone(e, w, 0.98, 0.62)), Box::new(Ellipsoid(e + d * 1.5, v(0.98, 0.98, 1.5), place::frame(d, UP)))],
                0.3,
            ),
            0.1,
        );
        f.add(Cone(w, hand - d * 0.35, 0.62, 0.66), 0.15);
        sleeve_creases(f, s, e, w);
        f.add(sculpt::disc(e + d * 0.9, e + d * 1.8, 1.32, 1.4, 0.3), 0.05); // rolled-up sleeve
        if !cfg.fdm {
            f.sub(Ring(e + d * 1.35, d.unit(), 1.42, 0.1), 0.06);
        }
    }
    // the empty hand, fingers spread
    let (_, _, w, hand) = st.arms[1.0];
    let fwd = ((hand - w).unit() + v(0.25, -0.1, 0.35)).unit();
    f.apply_ops(&figure::open_hand_ops(cfg, hand, fwd, v(0.1, -1.0, 0.1), cfg.pick(1.36, 1.25), 0.25, cfg.pick(0.7, 0.45)));
}

/// Eel slime: runs along the undersides of both arms, hanging in strings, and clots on the bib.
fn drips(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let mut rng = Rng::new(1795);
    let tip = cfg.pick(0.33, 0.5);
    for sx in [-1.0, 1.0] {
        let (s, ee, w, _) = st.arms[sx];
        for (a, b, ts) in [(s, ee, &[0.45, 0.72][..]), (ee, w, &[0.12, 0.5, 0.88][..])] {
            for &t in ts {
                let c = a + (b - a) * t;
                let Some(q) = f.surface_point(c, -UP, 3.4) else { continue };
                let ln = rng.uniform(0.7, 1.7);
                f.add(
                    Union(
                        vec![
                            Box::new(Ellipsoid(q + UP * 0.12, v(0.85, 0.6, 0.35), M3::ID)),
                            Box::new(Cone(q, q - UP * ln, tip + 0.12, tip)),
                            Box::new(Sphere(q - UP * ln, tip + 0.1)),
                        ],
                        0.25,
                    ),
                    0.25,
                );
            }
        }
    }
    for (deg, z, ln) in [(-38.0, 5.0, 1.8), (28.0, 5.4, 1.4), (-62.0, 3.2, 1.6)] {
        let (q, n) = on_torso(f, deg, z)?;
        let (e, m) = on_torso(f, deg + 3.0, z - ln)?;
        f.add(
            Union(
                vec![
                    Box::new(Ellipsoid(q, v(0.6, 0.6, 0.4), place::frame(n, UP))),
                    Box::new(Cone(q, e, 0.34, 0.26)),
                    Box::new(Sphere(e + m * 0.05, 0.42)),
                ],
                0.25,
            ),
            0.12,
        );
    }
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(T.p(v(0.0, 0.1, 8.8)), l.p(v(0.0, 0.4, -1.2)), 1.4, 1.3), 0.35);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.0, 1.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    // yelling: jaw dropped, a big open mouth
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, -1.7, -2.6), v(0.8, 0.6, 0.55))),
                Box::new(l.ball(v(0.0, -1.25, -2.2), v(1.2, 0.95, 0.75))),
            ],
            0.3,
        ),
        0.25,
    );
    f.add(l.ball(v(0.0, -2.05, -1.8), v(0.84, 0.36, 0.95)), 0.2);
    f.sub(l.ball(v(0.0, -2.5, -1.8), v(cfg.pick(0.68, 0.6), 0.85, cfg.pick(0.78, 0.62))), 0.08);
    f.add(l.ball(v(0.0, -2.72, -0.74), v(0.34, 0.32, 0.3)), 0.12); // bulbous nose
    for sx in [-1.0, 1.0] {
        // staring eyes, brows shot up
        f.add(l.ball(v(sx * 0.66, -1.96, 0.02), v(0.4, 0.3, 0.38)), 0.03);
        if !cfg.fdm {
            f.add(Ring(l.p(v(sx * 0.68, -2.0, 0.02)), (l.r * v(sx * 0.25, -1.0, 0.05).unit()).unit(), 0.42 * HS, 0.1), 0.05);
            f.sub(l.sphere(v(sx * 0.62, -2.3, 0.02), 0.13), 0.03); // pupil
        }
        let qq =
            undead::spline(&[l.p(v(sx * 0.3, -2.22, 1.08)), l.p(v(sx * 0.78, -2.15, 0.98)), l.p(v(sx * 1.32, -1.72, 0.45))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.28), cfg.r_feature(0.2), qq.len()).collect::<Vec<_>>(), false), 0.07);
    }
    if !cfg.fdm {
        f.add(l.ball(v(0.0, -1.8, -2.4), v(0.36, 0.4, 0.14)), 0.05); // tongue
        f.add(l.cuboid(v(0.0, -2.12, -1.27), v(0.42, 0.12, 0.13), 0.05, M3::ID), 0.03); // teeth
    }
    // scruffy beard: short pointed clumps along the jaw and chin, a moustache round the mouth
    let mut rng = Rng::new(7);
    for (row, (y, z, n, ln)) in [(0.0, 0.0, 13, 1.0), (0.12, 0.42, 12, 0.85)].into_iter().enumerate() {
        for i in 0..n {
            let a = (-100.0 + 200.0 * (i as f64 + 0.5 * row as f64) / (n as f64 - 1.0)).to_radians();
            if a.abs() < 0.4 + 0.35 * row as f64 {
                continue; // leave the mouth clear; the goatee below it follows
            }
            let p = v(1.36 * a.sin(), -0.35 - 1.55 * a.cos() + y, -1.45 - 1.05 * a.cos().powi(2) + z + 0.35 * a.sin().abs());
            let e = p + v(0.42 * a.sin(), -0.42 * a.cos(), -ln * rng.uniform(0.8, 1.2));
            f.add(
                Tube::new(
                    &undead::spline(&[l.p(p), l.p((p + e) / 2.0 + v(0.12 * a.sin(), -0.12, 0.0)), l.p(e)], 3),
                    &linspace(0.44, cfg.r_feature(0.2), 7).collect::<Vec<_>>(),
                    false,
                ),
                cfg.pick(0.08, 0.3),
            );
        }
    }
    for x in [-0.55_f64, 0.0, 0.55] {
        // goatee on the dropped chin
        f.add(
            Tube::new(
                &undead::spline(
                    &[l.p(v(x, -1.95, -2.75)), l.p(v(x * 1.05, -2.3, -3.15)), l.p(v(x * 0.8, -2.3, -3.85 + 0.6 * x.abs()))],
                    3,
                ),
                &linspace(0.46, cfg.r_feature(0.22), 7).collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.08, 0.3),
        );
    }
    for sx in [-1.0, 1.0] {
        let qq =
            undead::spline(&[l.p(v(sx * 0.12, -2.42, -1.02)), l.p(v(sx * 0.75, -2.2, -1.12)), l.p(v(sx * 1.2, -1.75, -1.75))], 4);
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.24, 0.3, cfg.r_feature(0.2)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    let angles = [-128.0, -106.0, -86.0, -70.0, 70.0, 86.0, 106.0, 128.0, 150.0, 172.0, 194.0, 216.0_f64];
    for (i, a) in angles.map(f64::to_radians).into_iter().enumerate() {
        // hair under the hat
        let d = v(a.sin(), -a.cos(), 0.0);
        let p = v(0.0, 0.3, 0.9) + d.zip(v(1.8, 2.1, 0.0), |a, b| a * b);
        let third = if i % 3 == 0 { 1.0 } else { 0.0 };
        let e = p + d * (0.35 + 0.25 * (i % 2) as f64) + v(0.0, 0.1, -1.9 - 0.4 * third);
        f.add(
            Tube::new(
                &undead::spline(&[l.p(p), l.p((p + e) / 2.0 + d * 0.25), l.p(e)], 4),
                &linspace(0.0, 1.0, 9).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.5, 0.46, cfg.r_feature(0.2)])).collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.1, 0.35),
        );
    }
    // slouch hat, knocked to the back of the head: wavy brim, band, dented crown
    let k = Local { c: l.p(v(0.0, 0.55, 1.15)), r: HEAD_R * rot(-24.0, 5.0, 0.0), s: HS };
    let t = cfg.pick(0.38, 0.58);
    let brim = {
        let cfg = *cfg;
        move |w: V3| {
            let [x, y, z] = (k.r.inv(w - k.c) / HS).0;
            let (a, r) = (x.atan2(-y), ((x / 0.95).powi(2) + (y / 1.05).powi(2)).sqrt());
            let q = ((r - 1.9) / 2.2).clamp(0.0, 1.3);
            let zc = q.powf(1.5) * (0.35 * (2.0 * a).cos() + 0.42 * (3.0 * a + 0.8).sin() - 0.25) + 0.05;
            let rim = 4.1 + 0.18 * (5.0 * a).sin() + 0.1 * (9.0 * a + 1.0).sin();
            let edge = cfg.pick(0.1, 0.0) * ((r - rim + 0.5) / 0.1).clamp(0.0, 1.0);
            smax(((z - zc).abs() - t - edge) * 0.8, r - rim, 0.2) * HS
        }
    };
    f.add(Func(brim, k.c - V3::splat(5.0), k.c + V3::splat(5.0)), 0.08);
    f.add(
        Union(
            vec![
                Box::new(k.cone(v(0.0, 0.0, 0.1), v(0.0, 0.1, 1.3), 1.98, 1.75)),
                Box::new(k.ball(v(0.0, 0.1, 1.5), v(1.78, 1.95, 1.35))),
            ],
            0.3,
        ),
        0.15,
    );
    f.sub(k.ball(v(0.1, -0.1, 3.15), v(0.55, 1.5, 0.75)), 0.5); // pinched crown
    f.sub(k.ball(v(1.75, -1.1, 2.3), v(0.6, 0.8, 0.7)), 0.45);
    f.add(Ring(k.p(v(0.0, 0.0, 0.62)), k.r.0[2].unit(), 2.0 * HS, cfg.pick(0.3, 0.4)), 0.14); // band
    st.crown = k.p(v(0.0, 0.1, 2.8))[2] - H;
}

/// An eel along the control points pts, tail first, snout last; dors: direction of the back at each control point;
/// radii: body radius at each. The dorsal fin runs from the tail to a third of the length behind the head.
fn eel_ops(cfg: &Cfg, pts: &[V3], dors: &[V3], radii: &[f64], s: f64, gape: f64, n: usize, tail_fin: bool) -> Vec<Op> {
    let q = undead::spline(pts, n);
    let u = linspace(0.0, 1.0, q.len()).collect::<Vec<_>>();
    let uc = linspace(0.0, 1.0, pts.len()).collect::<Vec<_>>();
    let body = Pchip::new(uc.clone(), radii.to_vec());
    let rs: Vec<f64> = u.iter().map(|&t| body.at(t)).collect();
    let column: [Vec<f64>; 3] = std::array::from_fn(|i| dors.iter().map(|d| d[i]).collect());
    let tn: Vec<V3> = common::gradient(&q).into_iter().map(V3::unit).collect();
    let d: Vec<V3> = u
        .iter()
        .zip(&tn)
        .map(|(&t, &tt)| {
            let d = V3(std::array::from_fn(|i| interp(t, &uc, &column[i])));
            let d = d - tt * d.dot(tt);
            d / (d.len() + 1e-9)
        })
        .collect();
    let mut ops = vec![add(Tube::new(&q, &rs, false), 0.05)];
    let m = (q.len() as f64 * 0.72) as usize;
    let fr = cfg.pick(0.31, 0.46);
    if tail_fin {
        ops.push(add(
            Tube::new(&(0..m).map(|i| q[i] + d[i] * (rs[i] * 0.98)).collect::<Vec<_>>(), &vec![fr; m], false),
            cfg.pick(0.2, 0.3),
        ));
    }
    // head: x to its left, y back, z along the snout
    let (z, y) = (tn[tn.len() - 1], d[d.len() - 1]);
    let l = Local { c: q[q.len() - 1], r: M3([y.cross(z), y, z]), s };
    let g = gape.to_radians();
    let up = Local { c: l.p(v(0.0, 0.0, 0.1)), r: l.r * rot(-g.to_degrees() * 0.45, 0.0, 0.0), s };
    let lo = Local { c: l.p(v(0.0, -0.2, 0.1)), r: l.r * rot(g.to_degrees() * 0.55, 0.0, 0.0), s };
    ops.push(add(l.ball(v(0.0, 0.0, -0.4), v(1.02, 1.0, 1.5)), 0.3));
    ops.push(add(
        Union(
            vec![
                Box::new(up.cone(v(0.0, 0.2, 0.3), v(0.0, 0.22, 2.15), 0.72, 0.46)),
                Box::new(up.ball(v(0.0, 0.2, 2.1), v(0.56, 0.4, 0.55))),
            ],
            0.2,
        ),
        0.25,
    ));
    ops.push(add(
        Union(
            vec![
                Box::new(lo.cone(v(0.0, -0.22, 0.2), v(0.0, -0.2, 1.75), 0.58, 0.42)),
                Box::new(lo.ball(v(0.0, -0.2, 1.75), v(0.5, 0.38, 0.5))),
            ],
            0.2,
        ),
        0.2,
    ));
    if gape != 0.0 {
        ops.push(sub(l.ball(v(0.0, -0.1, 1.55), v(0.42, 0.3, 1.15)), 0.12));
        if !cfg.fdm {
            for k in 0..4 {
                for sx in [-1.0, 1.0] {
                    ops.push(add(
                        up.cone(
                            v(sx * 0.33, -0.12, 0.95 + 0.36 * k as f64),
                            v(sx * 0.32, -0.38, 1.0 + 0.36 * k as f64),
                            0.13,
                            0.07,
                        ),
                        0.03,
                    ));
                }
            }
        }
    } else {
        for sx in [-1.0, 1.0] {
            ops.push(sub(
                Tube::new(
                    &[l.p(v(sx * 0.78, -0.05, 0.5)), l.p(v(sx * 0.66, -0.05, 1.3)), l.p(v(sx * 0.3, -0.05, 2.5))],
                    &vec![0.09; 3],
                    false,
                ),
                0.05,
            ));
        }
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(up.sphere(v(sx * 0.52, 0.52, 1.15), cfg.pick(0.28, 0.34)), 0.05));
        ops.push(add(up.sphere(v(sx * 0.25, 0.42, 2.5), 0.12), 0.05));
        // pectoral fin, swept back
        let root = l.p(v(sx * 0.85, -0.2, -1.5));
        ops.push(add(
            Ellipsoid(
                root + l.r * v(sx * 0.22, 0.0, -0.55) * s,
                v(cfg.pick(0.24, 0.45), 0.55, 0.95) * s,
                l.r * rot(0.0, sx * 160.0, 0.0),
            ),
            cfg.pick(0.1, 0.35),
        ));
        if !cfg.fdm {
            ops.push(sub(
                Tube::new(
                    &[l.p(v(sx * 0.75, 0.45, -1.0)), l.p(v(sx * 1.02, 0.0, -1.05)), l.p(v(sx * 0.8, -0.55, -0.95))],
                    &vec![0.14; 3],
                    false,
                ),
                0.1,
            ));
        }
    }
    ops
}

/// Tail across the shoulders, coils down the right arm, throat in his fist, head arched back at his face.
fn big_eel(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (ss, e, w, hand) = st.arms[-1.0];
    let (mut pts, mut dor, mut rad) = (vec![], vec![], vec![]);
    let put = |dor: &mut Vec<V3>, rad: &mut Vec<f64>, pts: &mut Vec<V3>, p: V3, d: V3, r: f64| {
        pts.push(p);
        dor.push(d.unit());
        rad.push(r);
    };
    let (b, up) = (T.r * v(0.0, 1.0, 0.0), T.r.0[2]);
    let r0 = cfg.r_haft(0.4);
    put(&mut dor, &mut rad, &mut pts, T.p(v(6.0, 3.4, 10.0)), up, r0);
    put(&mut dor, &mut rad, &mut pts, T.p(v(4.7, 3.3, 8.6)), up + b, 0.58);
    put(&mut dor, &mut rad, &mut pts, T.p(v(2.9, 2.6, 8.0)), up + b, 0.75);
    put(&mut dor, &mut rad, &mut pts, T.p(v(0.9, 2.3, 8.7)), up + b, 0.88);
    put(&mut dor, &mut rad, &mut pts, T.p(v(-1.3, 2.0, 9.2)), up + b, 0.96);
    // helix round the arm: centre line bent at the elbow, frame carried along it
    let cc = undead::spline(
        &[ss, ss + (e - ss) * 0.6, e + ((ss - e).unit() + (w - e).unit()).unit() * 0.15, e + (w - e) * 0.45, w],
        12,
    );
    let seg = common::arclen(&cc);
    let mut tn = (cc[1] - cc[0]).unit();
    let mut a = tn.cross((up + b * 0.2).cross(tn)).unit();
    let mut frames: Vec<(V3, V3)> = Vec::new();
    for i in 0..cc.len() {
        tn = (cc[(i + 1).min(cc.len() - 1)] - cc[i.saturating_sub(1)]).unit();
        a = (a - tn * a.dot(tn)).unit();
        frames.push((a, tn.cross(a)));
    }
    let (turns, n) = (2.3, 21);
    for q2 in linspace(0.1, 0.93, n) {
        let l = q2 * seg[seg.len() - 1];
        let i = seg.partition_point(|&a| a < l).clamp(1, cc.len() - 1);
        let c = V3(std::array::from_fn(|k| interp(l, &seg, &cc.iter().map(|r| r[k]).collect::<Vec<_>>())));
        let ang = 2.0 * PI * turns * (q2 - 0.1) / 0.83 + 0.25;
        let d = frames[i].0 * ang.cos() + frames[i].1 * ang.sin();
        let ra = interp(l / seg[seg.len() - 1], &[0.0, 0.5, 0.62, 1.0], &[1.5, 1.15, 1.15, 0.7]);
        put(&mut dor, &mut rad, &mut pts, c + d * (ra + 0.62), d, 1.0);
    }
    let ax = v(0.12, -0.35, 1.0).unit();
    let out = v(-1.0, -0.4, 0.0);
    put(&mut dor, &mut rad, &mut pts, hand - ax * 1.5, out, 0.98);
    put(&mut dor, &mut rad, &mut pts, hand, out, 0.95);
    put(&mut dor, &mut rad, &mut pts, hand + ax * 1.7, out, 0.98);
    let face = HEAD_C + HEAD_R * v(0.0, -2.0, 0.2);
    put(&mut dor, &mut rad, &mut pts, hand + at(0.6, -1.3, 3.9 - H), out + UP * 0.6, 1.02);
    put(&mut dor, &mut rad, &mut pts, hand + at(2.3, -0.9, 5.2 - H), UP + out * 0.3, 1.0);
    let h0 = hand + at(3.7, 0.15, 5.0 - H);
    put(&mut dor, &mut rad, &mut pts, h0, UP + (face - h0).unit() * 0.6, 0.98);
    f.apply_ops(&eel_ops(cfg, &pts, &dor, &rad, 1.08, 52.0, 6, true));
    f.apply_ops(&human::grip_ops(
        cfg,
        hand,
        ax,
        ((w - hand).unit() * 0.8 + v(-0.3, -0.5, 0.0)).unit(),
        0.95,
        1.1,
        1.0,
        245.0,
        true,
    ));
}

fn f_p(deg: f64, z: f64, r: f64) -> V3 {
    at(r * deg.to_radians().cos(), r * deg.to_radians().sin(), z)
}

/// Shallow water: a light chop with rings spreading from the boot, the bucket, the stakes' feet and the eels.
fn water_ops(r_top: f64, seed: u64) -> Vec<Op> {
    let n1 = Noise2::new(2.6, seed);
    let src =
        [(-2.7, 1.6, 0.17, 1.55), (SPILL[0] - 2.2, SPILL[1] - 0.4, 0.17, 1.45), (-7.4, -2.6, 0.12, 1.3), (6.8, 1.8, 0.12, 1.4)];
    let fnfn = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let mut h = 0.06 * n1.at(p[0], p[1]);
        for (x, y, a, w) in src {
            let q2 = ((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt();
            h = h + a * (2.0 * PI * q2 / w).cos() * (-q2 / 3.6).exp();
        }
        let (u, vv) = (
            (p[0] - SPILL[0]) * FLOW[0] + (p[1] - SPILL[1]) * FLOW[1],
            (p[0] - SPILL[0]) * FLOW[1] - (p[1] - SPILL[1]) * FLOW[0],
        );
        let wd = 1.5 + 0.38 * u.clamp(0.0, 9.0); // the spill fans out in streaks
        let h = h + 0.6
            * (-(vv / wd).powi(4)).exp()
            * ((u + 0.8) / 0.8).clamp(0.0, 1.0)
            * (-u.clamp(0.0, 20.0) / 3.2).exp()
            * (1.0 + 0.4 * (7.5 * vv / wd).cos());
        let top = H + WATER + h - 0.65 * ((r - r_top + 1.1) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - top)).max(r - r_top - 1.0)
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.3)), 0.0)]
}

/// Eel pen: cleft stakes with withies woven in and out between them, ends sticking out.
fn fence_ops(cfg: &Cfg, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut ops: Vec<Op> = Vec::new();
    for (i, (a, h)) in STAKES.into_iter().enumerate() {
        let lean = rng.uniforms(-0.35, 0.35, 2);
        let (b, t) = (f_p(a, -0.2, FR), f_p(a, h, FR) + v(lean[0], lean[1], 0.0));
        ops.push(add(Cone(b, t - UP * 0.7, 0.82, 0.7), 0.08));
        ops.push(if i != 3 {
            add(Cone(t - UP * 0.9, t + UP * 0.35, 0.66, cfg.pick(0.3, 0.5)), 0.1)
        } else {
            add(sculpt::disc(t - UP * 1.2, t, 0.74, 0.78, 0.1), 0.08)
        }); // the sawn one is the frog's seat
        if !cfg.fdm {
            for _ in 0..3 {
                // splits in the bark
                let w = rng.uniform(0.0, 2.0 * PI);
                let d = v(w.cos(), w.sin(), 0.0);
                let z0 = rng.uniform(0.5, h * 0.55);
                ops.push(sub(
                    Cone(b + (t - b) * z0 / h + d * 0.78, b + (t - b) * 0.9_f64.min(z0 / h + 0.35) + d * 0.74, 0.1, 0.1),
                    0.05,
                ));
            }
        }
    }
    let rw = cfg.pick(0.47, 0.6);
    for j in 0..5 {
        let z = 0.85 + 0.92 * j as f64;
        let aa =
            linspace(STAKES[0].0 - 9.0 + 3.0 * (j % 2) as f64, STAKES[6].0 + 8.0 - 4.0 * (j % 3) as f64, 90).collect::<Vec<_>>();
        let q2 = aa.iter().copied().map(|g| (g - STAKES[0].0) / 21.0).collect::<Vec<_>>();
        let pts = aa
            .iter()
            .copied()
            .zip(q2.iter().copied())
            .map(|(a, x)| {
                f_p(
                    a,
                    z + 0.12 * (1.3 * a / 10.0 + j as f64).sin()
                        + 0.25 * (j as f64 - 2.0) * (if j < 4 { 0.1 } else { 0.8 }) * (a / 14.0).sin(),
                    FR + 0.86 * (PI * (x + j as f64)).cos(),
                )
            })
            .collect::<Vec<_>>();
        ops.push(add(
            Tube::new(&pts, &linspace(rw + 0.06, rw - cfg.pick(0.05, 0.0), pts.len()).collect::<Vec<_>>(), false),
            cfg.pick(0.05, 0.12),
        ));
    }
    ops
}

/// A small frog squatting on the sawn stake, watching.
fn frog_ops(cfg: &Cfg, c: V3, yaw: f64) -> Vec<Op> {
    let l = Local { c, r: rot(0.0, 0.0, yaw), s: 1.0 };
    let t = cfg.pick(0.3, 0.5);
    let mut ops = vec![
        add(l.ell(v(0.0, 0.2, 0.75), v(0.85, 1.15, 0.7), rot(-32.0, 0.0, 0.0)), 0.1),
        add(l.ball(v(0.0, -0.65, 1.25), v(0.78, 0.72, 0.48)), 0.2),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 0.45, -0.6, 1.66), cfg.pick(0.3, 0.36)), 0.06));
        ops.push(add(l.ball(v(s * 0.85, 0.55, 0.45), v(0.42, 0.85, 0.48)), 0.1));
        ops.push(add(l.cone(v(s * 0.9, 0.0, 0.15), v(s * 1.05, -0.5, 0.1), t, t), 0.08));
        ops.push(add(l.cone(v(s * 0.5, -0.6, 0.8), v(s * 0.62, -0.85, 0.1), t, t), 0.08));
    }
    if !cfg.fdm {
        ops.push(sub(
            Tube::new(
                &linspace(-1.3, 1.3, 9).map(|a| l.p(v(0.78 * a.sin(), -0.65 - 0.74 * a.cos(), 1.2))).collect::<Vec<_>>(),
                &vec![0.08; 9],
                false,
            ),
            0.04,
        ));
    }
    ops
}

/// Coopered bucket on its side: staves, two hoops, ears and a rope handle, water pouring from the mouth.
fn bucket_ops(cfg: &Cfg) -> (Vec<Op>, V3, V3) {
    let (l, hl) = (*BUCKET, BUCKET_L / 2.0);
    let w = cfg.pick(0.6, 1.2);
    let wall = {
        let cfg = *cfg;
        move |p: V3| {
            let [x, y, z] = l.r.inv(p - l.c).0;
            let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
            let ro = 2.12 + 0.09 * z;
            let s = (modulo(a * 13.0 / (2.0 * PI), 1.0) - 0.5).abs(); // 0.5 at a joint
            let ro = ro - cfg.pick(0.16, 0.0) * ((s - 0.43) / 0.06).clamp(0.0, 1.0);
            let body = smax(r - ro, z.abs() - hl, 0.12);
            smax(body, -(r - (2.12 + 0.09 * z - w)).max(-hl + 0.8 - z), 0.1) * 0.9
        }
    };
    let mut ops = vec![add(Func(wall, l.c - V3::splat(3.6), l.c + V3::splat(3.6)), 0.0)];
    for z in [-1.45, 1.3] {
        ops.push(add(
            Diff(
                sculpt::disc(l.p(v(0.0, 0.0, z - 0.36)), l.p(v(0.0, 0.0, z + 0.36)), 2.32 + 0.09 * z, 2.32 + 0.09 * z, 0.1),
                sculpt::disc(l.p(v(0.0, 0.0, z - 1.0)), l.p(v(0.0, 0.0, z + 1.0)), 1.9 + 0.09 * z, 1.9 + 0.09 * z, 0.1),
                0.0,
            ),
            0.04,
        ));
    }
    // rope handle, fallen forward on the water
    let r = cfg.pick(0.4, 0.55);
    let e = l.p(v(0.0, 0.0, hl - 0.4));
    let side = l.r.0[2].cross(UP).unit();
    let side = if side[1] < 0.0 { side } else { -side };
    let (a0, b0) = (e + side * 2.25 + UP * 0.3, e + side * 1.2 - UP * 1.7);
    let flat = |q: V3, z: f64| at(q[0], q[1], z);
    let h1 = undead::spline(
        &[
            a0,
            a0 + side * 0.75 - UP * 0.9,
            flat(a0 + side * 0.9 - l.r.0[2] * 1.0, WATER + 0.3),
            flat(b0 + side * 1.0 - l.r.0[2] * 1.7, WATER + 0.15),
            flat(b0 - l.r.0[2] * 1.4, WATER),
        ],
        6,
    );
    ops.push(add(Tube::new(&h1, &vec![r; h1.len()], false), 0.06));
    ops.push(add(Sphere(a0, 0.62), 0.08));
    // the spill: a tongue of water sliding over the lip and fanning out
    let d = l.r.0[2].zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let s = UP.cross(d);
    for (o, ln) in [(-1.0, 1.8), (-0.35, 2.3), (0.35, 2.4), (1.0, 1.9)] {
        let p0 = l.p(v(0.0, 0.0, 0.2)) - UP * 1.15 + s * o;
        let q = undead::spline(
            &[
                p0,
                SPILL - UP * 1.25 + s * o * 1.05,
                SPILL + d * 1.2 - UP * 1.9 + s * o * 1.35,
                flat(SPILL + d * ln + s * o * 1.5, WATER - 0.35),
            ],
            5,
        );
        ops.push(add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len()).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.75, 0.65, 0.6])).collect::<Vec<_>>(),
                false,
            ),
            0.5,
        ));
    }
    for (k, (o, r1)) in [(3.2, 0.42), (4.6, 0.5), (4.0, 0.4)].into_iter().enumerate() {
        // splashes
        let q2 = SPILL + d * o + s * (k as f64 - 1.0) * 1.9;
        ops.push(add(Ellipsoid(at(q2[0], q2[1], WATER + 0.1), v(r1 + 0.1, r1 + 0.1, r1 + 0.15), M3::ID), 0.2));
    }
    (ops, d, s)
}

/// Wicker eel trap leaning on the fence: a bottle of woven osiers with a flared mouth and an inner funnel.
fn trap_ops(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (at(-8.6, 1.4, 0.5), at(-7.9, 5.6, 8.9));
    let ax = (b - a).unit();
    let ln = (b - a).len();
    let f = place::frame(ax, UP);
    let prof = Pchip::new(vec![0.0, 0.6, 2.8, 5.4, 7.3, 8.6, ln], vec![1.0, 1.55, 1.85, 1.6, 1.15, 1.5, 1.95]);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let [x, y, z] = f.inv(p - a).0;
            let (r, t) = ((x * x + y * y).sqrt(), y.atan2(x));
            let zz = z.clamp(0.0, ln);
            let w = (PI * zz / 0.62).cos().abs().powf(0.7) - 0.5; // weavers, passing over alternate ribs
            let row = (zz / 0.62 + 0.5).floor();
            let over = (8.0 * t + PI * row).cos();
            let g = cfg.pick(0.17, 0.0) * (w + 0.75 * over) + cfg.pick(0.0, 0.12) * (PI * 2.0 * zz / 1.7).cos();
            let body = smax((r - prof.at(zz) - g) * 0.72, (-z).max(z - ln), 0.15);
            let funnel = r - (cfg.pick(1.25, 0.95) - 0.45 * (ln - z)).clamp(0.2, 2.0); // entrance
            smax(body, -funnel.max(ln - cfg.pick(2.0, 0.9) - z) * 0.8, 0.12)
        }
    };
    let (lo, hi) = (a.min(b) - V3::splat(2.6), a.max(b) + V3::splat(2.6));
    let mut ops = vec![add(Func(fnfn, lo, hi), 0.0)];
    for (z, r) in [(0.6, 1.6), (7.3, 1.25), (ln - 0.15, 1.95)] {
        // bindings
        ops.push(add(Ring(a + ax * z, ax.unit(), r, cfg.pick(0.34, 0.48)), 0.05));
    }
    ops
}

/// Reedmace behind his left side: stems, brown heads and folded leaves.
fn reed_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let r = cfg.r_haft(0.45);
    for ((x, y), (dx, dy), h) in
        [((9.3, -0.6), (0.7, -0.2), 11.5), ((10.0, 1.0), (0.2, 0.4), 9.4), ((8.6, 0.7), (-0.2, 0.6), 7.6)]
    {
        let q = undead::spline(&[at(x, y, -0.2), at(x + dx * 0.3, y + dy * 0.3, h * 0.55), at(x + dx, y + dy, h)], 6);
        ops.push(add(Tube::new(&q, &vec![r + 0.08; q.len()], false), 0.08));
        let d = (q[q.len() - 1] - q[q.len() - 3]).unit();
        ops.push(add(Cone(q[q.len() - 1] - d * 2.4, q[q.len() - 1] - d * 0.6, 0.78, 0.74), 0.06));
        ops.push(add(Cone(q[q.len() - 1] - d * 0.4, q[q.len() - 1] + d * 0.5, r, cfg.r_feature(0.3)), 0.06));
    }
    for ((x, y), (dx, dy), h) in [((9.0, -0.9), (0.9, -1.7), 5.4), ((10.2, 0.2), (0.9, -0.6), 6.4), ((9.4, 1.4), (0.9, 1.3), 5.2)]
    {
        let q = undead::spline(
            &[
                at(x, y, -0.2),
                at(x + dx * 0.25, y + dy * 0.25, h * 0.6),
                at(x + dx * 0.7, y + dy * 0.7, h),
                at(x + dx, y + dy, h - 0.9),
            ],
            5,
        );
        ops.push(add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.62, 0.55, cfg.r_feature(0.35)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.1,
        ));
    }
    ops
}

/// Two eels leaving with the spill, one going over the fence.
fn loose_eels(cfg: &Cfg, d: V3, s: V3) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let w = WATER;
    let g = |q2: V3, z: f64| at(q2[0], q2[1], z);
    let m = SPILL;
    let aa = vec![
        m - d * 1.6 - UP * 0.5,
        m + d * 0.2 - UP * 0.35,
        g(m + d * 1.7 + s * 0.2, w + 0.95),
        g(m + d * 3.0 - s * 0.6, w + 0.35),
        g(m + d * 4.4 - s * 0.5, w + 0.6),
        g(m + d * 5.6 + s * 0.3, w + 0.45),
        g(m + d * 6.7 - s * 0.2, w + 0.85),
    ];
    ops.extend(eel_ops(cfg, &aa, &vec![UP; aa.len()], &[0.62, 0.7, 0.76, 0.76, 0.74, 0.72, 0.68], 0.76, 0.0, 8, true));
    let b = vec![
        at(-1.4, -9.8, w + 0.2),
        at(-2.9, -9.3, w + 0.5),
        at(-4.4, -9.2, w - 0.1),
        at(-6.3, -8.1, w + 0.55),
        at(-7.7, -6.4, w + 0.1),
        at(-8.6, -4.7, w + 0.35),
        at(-8.6, -3.2, w + 0.8),
    ];
    ops.extend(eel_ops(cfg, &b, &vec![UP; b.len()], &[0.45, 0.6, 0.7, 0.75, 0.74, 0.72, 0.68], 0.76, 0.0, 8, true));
    let a: f64 = 53.0;
    let ra = |r: f64, z: f64, da: f64| f_p(a + da, z, r);
    let c = vec![
        ra(6.0, w - 0.1, -26.0),
        ra(6.9, w + 0.45, -14.0),
        ra(7.7, 1.3, -3.0),
        ra(8.35, 3.4, 1.0),
        ra(9.0, 5.35, 1.0),
        ra(9.9, 5.95, 0.0),
        ra(10.75, 4.9, -1.0),
        ra(11.05, 3.4, -2.0),
    ];
    let out = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
    ops.extend(eel_ops(
        cfg,
        &c,
        &[UP, UP, UP - out, -out + UP * 0.3, UP - out * 0.6, UP, out + UP * 0.2, out],
        &[0.45, 0.6, 0.72, 0.78, 0.8, 0.78, 0.74, 0.7],
        0.76,
        0.0,
        8,
        true,
    ));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1795;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 29.5), cfg.vox(0.124));
    legs(cfg, &mut f)?;
    clothes(cfg, &mut f)?;
    arms(cfg, &mut st, &mut f);
    drips(cfg, &mut st, &mut f)?;
    head(cfg, &mut st, &mut f);
    big_eel(cfg, &mut st, &mut f);
    let noise = Noise3::new(0.9, seed);
    f.ripple(0.35, |p| {
        let w = (H + 18.5 - p[2]).clamp(0.0, 1.0) * f64::from(p[0] > -4.5);
        cfg.pick(0.045, 0.02) * w * noise.at(p)
    });
    f.floor(H - 0.6);
    f.fill_voids();
    let m = f.to_solid()?;
    let (bops, d, s) = bucket_ops(cfg);
    let gops = {
        let mut all: Vec<Op> = water_ops(r_top, seed);
        all.extend(fence_ops(cfg, seed));
        all.extend(trap_ops(cfg));
        all.extend(reed_ops(cfg));
        all.extend(bops);
        all.extend(loose_eels(cfg, d, s));
        all.extend(frog_ops(cfg, f_p(STAKES[3].0, STAKES[3].1 - 0.1, FR), -12.0));
        all
    };
    let mut ground = Field::from_ops(&gops, cfg.vox(0.124), 0.6);
    ground.floor(H - 0.6);
    ground.map(|p, dist| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        dist.max(rim)
    });
    ground.fill_voids();
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let out = common::largest(base.union(&ground.to_solid()?).union(&m));
    figure(out, &[("crown", st.crown)])
}
