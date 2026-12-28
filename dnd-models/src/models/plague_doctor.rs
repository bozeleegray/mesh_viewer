//! Plague Doctor (#2512), Medium NPC, 25 mm base: a beak-masked physician halted on a cobbled street, a
//! crook-topped staff planted in the right hand with a smoking censer slung from the crook, the left hand
//! holding a round-bellied flask of physic up to the light, the mask turned to look at it.
use std::sync::Arc;
use crate::kits::human::Pchip;
use crate::geom::UP;
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::human;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::prims::Diff;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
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
use crate::sdf::sub;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const COAT: [Row; 9] = [
    [0.7, 6.3, 5.7, 0.5, 0.9],
    [3.0, 5.5, 4.9, 0.4, 0.8],
    [7.0, 4.5, 3.9, 0.2, 0.5],
    [11.0, 3.55, 2.95, 0.0, 0.3],
    [13.0, 3.05, 2.45, -0.05, 0.25],
    [15.0, 3.3, 2.6, 0.0, 0.2],
    [18.0, 3.8, 2.7, 0.0, 0.1],
    [21.0, 3.6, 2.4, 0.0, 0.1],
    [23.0, 1.7, 1.7, 0.1, -0.2],
];
const CAPE: [Row; 6] = [
    [16.6, 5.0, 4.1, 0.1, 0.35],
    [18.5, 4.95, 3.75, 0.05, 0.25],
    [20.5, 4.55, 3.1, 0.0, 0.1],
    [21.6, 3.7, 2.6, 0.0, 0.0],
    [22.6, 2.4, 2.1, 0.05, -0.2],
    [23.6, 1.9, 1.9, 0.1, -0.35],
];
/// z, half-width, half-depth, center x and y of a cross-section.
type Row = [f64; 5];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
    arms: Pair<(V3, V3, V3, V3)>,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Solid garment round a centre line. prof: rows (z, half-width x, half-depth y, centre x, centre y),
/// ascending z. fold(z01) scales the fold depth, z01 running 1 at the hem to 0 at the top; hem_wave is
/// the rise and fall of the hem; trim the step of a turned hem; lap = (angle, step) laps the cloth over at that angle from the front.
struct Robe {
    p: Vec<Row>,
    curves: [Pchip; 4],
    amp: f64,
    nf: f64,
    ph: f64,
    lap: Option<(f64, f64)>,
    hw: f64,
    trim: f64,
    zf: f64,
    lo: V3,
    hi: V3,
}

impl Robe {
    fn new(
        prof: &[Row],
        amp: f64,
        nf: f64,
        phase: f64,
        z_fold: f64,
        hem_wave: f64,
        lap: Option<(f64, f64)>,
        trim: f64,
    ) -> Robe {
        let p_ = prof.to_vec();
        let amp_ = amp;
        let nf_ = nf;
        let ph_ = phase;
        let lap_ = lap;
        let hw_ = hem_wave;
        let trim_ = trim;
        let zf_ = z_fold;
        let q = &p_;
        let curves = [1, 2, 3, 4].map(|i| Pchip::new(q.iter().map(|r| r[0]).collect(), q.iter().map(|r| r[i]).collect()));
        let (z0, z1) = (q[0][0], q[q.len() - 1][0]);
        let (rx, ry) = (
            q.iter().map(|r| r[1]).fold(f64::NEG_INFINITY, f64::max) + amp * 2.0,
            q.iter().map(|r| r[2]).fold(f64::NEG_INFINITY, f64::max) + amp * 2.0,
        );
        Robe {
            curves,
            amp: amp_,
            nf: nf_,
            ph: ph_,
            lap: lap_,
            hw: hw_,
            trim: trim_,
            zf: zf_,
            lo: at(
                q.iter().map(|r| r[3]).fold(f64::INFINITY, f64::min) - rx,
                q.iter().map(|r| r[4]).fold(f64::INFINITY, f64::min) - ry,
                z0 - hem_wave - 0.3,
            ),
            hi: at(
                q.iter().map(|r| r[3]).fold(f64::NEG_INFINITY, f64::max) + rx,
                q.iter().map(|r| r[4]).fold(f64::NEG_INFINITY, f64::max) + ry,
                z1 + 0.3,
            ),
            p: p_,
        }
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(self.p[0][0], self.p[self.p.len() - 1][0]);
        let [rx, ry, cx, cy] = [0, 1, 2, 3].map(|i| self.curves[i].at(z));
        let (x, y) = (p[0] - cx, p[1] - cy);
        let th = x.atan2(-y);
        let r = (x * x + y * y).sqrt();
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let f = ((self.zf - z) / (self.zf - self.p[0][0]).max(1e-06)).clamp(0.0, 1.0);
        let t = th + 0.1 * (2.0 * th + 1.1).sin() + 0.12 * (3.0 * th + self.ph).sin() * f; // folds wander and vary in width
        let n = self.nf;
        let w = (n * t + self.ph).sin() + 0.55 * ((n - 4.0) * t + 2.1 + 1.2 * f).sin() + 0.3 * ((n + 5.0) * t + 4.0).sin();
        let w = if w > 0.0 { w } else { 1.25 * w }; // rounded crests, deeper valleys
        let mut rc = rc + self.amp * f.powf(0.8) * w;
        if let Some((a, stst)) = self.lap {
            rc = rc + stst * ((th - a) / 0.05).clamp(0.0, 1.0) * (1.0 - (th - a - 0.25) / 0.7).clamp(0.0, 1.0);
        }
        let zb = self.p[0][0] + self.hw * ((4.0 * th + self.ph).sin() + 0.5 * (9.0 * th + 1.0).sin());
        let rc = rc + self.trim * ((zb + 0.75 - z) / 0.1).clamp(0.0, 1.0); // turned hem
        let side = 0.85 * (r - rc);
        let ends = (zb + H - p[2]).max(p[2] - H - self.p[self.p.len() - 1][0]);
        let k: f64 = 0.25; // rounded hem edge
        let h = (0.5 + 0.5 * (side - ends) / k).clamp(0.0, 1.0);
        ends * (1.0 - h) + side * h + k * h * (1.0 - h)
    }
}

/// Centre of the coat at height z.
fn torso_frame(z: f64) -> V3 {
    let p = &COAT;
    at(
        interp(z, &p.iter().map(|r| r[0]).collect::<Vec<_>>(), &p.iter().map(|r| r[3]).collect::<Vec<_>>()),
        interp(z, &p.iter().map(|r| r[0]).collect::<Vec<_>>(), &p.iter().map(|r| r[4]).collect::<Vec<_>>()),
        z,
    )
}

/// Surface point of the coat at height z, deg from the front toward the figure's left.
fn ray(f: &Field, z: f64, deg: f64, t_max: f64) -> Result<V3> {
    let a = deg.to_radians();
    Ok(f.surface_point(torso_frame(z), v(a.sin(), -a.cos(), 0.0), t_max).ok_or("no surface here")?)
}

fn boot_ops(x: f64, y: f64, yaw: f64) -> Vec<Op> {
    let l = Local { c: at(x, y, 0.0), r: rot(0.0, 0.0, yaw), s: 1.0 };
    // sole
    // ankle crease
    vec![
        add(
            Union(
                vec![
                    Box::new(l.cone(v(0.0, 0.5, 1.2), v(0.0, 1.5, 6.0), 1.05, 1.3)),
                    Box::new(l.ball(v(0.0, -0.5, 1.0), v(1.0, 1.7, 0.95))),
                    Box::new(l.ball(v(0.0, -1.6, 0.75), v(0.9, 1.0, 0.7))),
                ],
                0.5,
            ),
            0.05,
        ),
        add(l.cuboid(v(0.0, -0.75, 0.28), v(0.98, 1.85, 0.3), 0.28, M3::ID), 0.05),
        sub(l.cone(v(-1.2, -0.35, 1.95), v(1.2, -0.35, 1.95), 0.13, 0.13), 0.12),
    ]
}

fn coat(cfg: &Cfg, f: &mut Field) {
    let back = cfg.pick(0.2, -3.2); // FDM: a shallower vent leaves no thin flaps
    let vent_d = move |p: V3| {
        let w = 2.3 * ((H + 9.0 - p[2]) / 8.0).clamp(0.0, 1.0).powf(0.8);
        (0.8 * ((p[0] - 0.35).abs() - w)).max((p[1] - back).max(p[2] - (H + 9.0)))
    };
    let vent = Func(vent_d, at(-3.0, -7.5, -0.5), at(3.6, 0.2, 9.0));
    f.add(
        Diff(Robe::new(&COAT, 0.34, 13.0, 0.6, 13.0, 0.22, Some((-0.1, 0.28)), cfg.pick(0.13, 0.08)), &vent, cfg.pick(0.3, 1.0)),
        0.0,
    );
    f.add(Diff(Cone(at(0.5, 1.6, 0.0), at(0.4, 1.4, 5.0), 3.9, 3.0), &vent, 0.2), 0.1); // footing under the hem
    if cfg.fdm {
        // the hem runs down to the cobbles instead of overhanging them
        let low = {
            let mut all: Vec<Row> = vec![[-0.4, 6.15, 5.55, 0.5, 0.9]];
            all.extend(COAT[1..4].iter().copied().map(|[z, a, b, x, y]| [z, a - 0.05, b - 0.05, x, y]).collect::<Vec<_>>());
            all
        };
        f.add(Diff(Robe::new(&low, 0.3, 13.0, 0.6, 13.0, 0.0, None, 0.0), &vent, 1.0), 0.1);
    }
    let mut boots = boot_ops(-1.05, -1.9, -14.0);
    boots.extend(boot_ops(1.75, -2.8, 16.0));
    if cfg.fdm {
        // toes only: the shins would leave thin slots against the shallower vent
        for o in boots.iter().filter(|o| !o.cut) {
            f.add(Inter(&o.prim, Plane(at(0.0, 0.0, 1.9), UP), 0.3), o.k);
        }
        return;
    }
    f.apply_ops(&boots);
}

/// Shoulder, elbow, wrist per side: right hand on the staff, left hand holding the flask up.
fn arms(cfg: &Cfg, st: &mut State, f: &mut Field) {
    for (sx, s, hand, pole) in [
        (-1.0, at(-3.5, 0.0, 20.4), at(-6.6, -4.4, 16.6), v(-1.0, 0.7, -0.7)),
        (1.0, at(3.5, 0.0, 20.4), at(5.6, -5.9, 20.6), v(0.9, 0.1, -1.0)),
    ] {
        let (e, w) = place::two_bone(s, hand, 5.0, 4.9, pole);
        let d = (w - e).unit();
        let w = w - d * 1.15;
        st.arms[sx] = (s, e, w, hand);
        let sag = v(0.0, 0.0, -1.0);
        let parts: Vec<Box<dyn Prim>> = vec![
            Box::new(Cone(s, e, 1.5, 1.15)),
            Box::new(Cone(e, w - d * 0.9, 1.15, 1.4)),
            Box::new(Cone(e + d * 1.2 + sag * 0.35, w - d * 1.0 + sag * 0.6, 0.9, 1.2)),
        ]; // the loose underside
        f.add(Union(parts, 0.5), 0.35);
        // creases crowding the inner elbow and running round the forearm
        let inn = ((s - e).unit() + d).unit();
        let u = d.cross(inn).unit();
        for (t, sw, r) in [(0.45, 0.9, 0.3), (1.25, 0.8, 0.27), (2.05, 0.65, 0.22)] {
            for (ax, o) in [(d, e), ((s - e).unit(), e)] {
                let c = o + ax * t;
                let m = (inn - ax * inn.dot(ax)).unit();
                let aa = linspace(-sw * 1.9, sw * 1.9, 11).collect::<Vec<_>>();
                townsfolk::fold_path(
                    f,
                    &aa.iter().copied().map(|a| c + ax * 0.3 * a * a).collect::<Vec<_>>(),
                    &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                    r * 1.1,
                    r * 0.9,
                    0.2,
                    true,
                    0.0,
                    2.6,
                    1.6,
                );
            }
        }
        f.add(Union(vec![Box::new(Cone(w - d * 1.0, w - d * 0.05, 1.5, 1.72))], 0.0), 0.05); // turned-back cuff
        f.sub(Ring(w - d * 1.0 - d * 1.45, d.unit(), 1.5, 0.12), 0.1);
        f.add(Cone(w - d * 0.3, w + d * 0.75, 1.02, 0.72), 0.1); // gauntlet wrist
        f.add(Ring(w + d * 1.0, d.unit(), 0.68, cfg.pick(0.14, 0.25)), 0.06);
    }
}

/// Shoulder cape draped over the shoulders and the tops of the arms, turned hem, standing collar.
fn cape(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let s = Pair([-1.0, 1.0].map(|sx: f64| st.arms[sx].0));
    let e = Pair([-1.0, 1.0].map(|sx: f64| st.arms[sx].1));
    let body = Robe::new(&CAPE, 0.3, 11.0, 2.0, 21.6, 0.28, None, cfg.pick(0.15, 0.08));
    let mut drape: Vec<Box<dyn Prim>> = Vec::new();
    for sx in [-1.0, 1.0] {
        // cloth lifted by each upper arm
        let (a, b) = (s[sx], s[sx] + (e[sx] - s[sx]) * 0.42);
        drape.push(Box::new(Cone(a + v(0.0, 0.0, 0.1), b, 1.6, 1.75)));
    }
    f.add(
        Union(
            {
                let mut all: Vec<Box<dyn Prim>> = vec![Box::new(body)];
                all.extend(drape);
                all
            },
            0.9,
        ),
        0.06,
    );
    // throat clasp and standing collar
    f.add(
        Diff(
            Inter(
                Cone(at(0.1, -0.2, 22.0), at(0.2, -0.5, 24.0), 2.05, 2.45),
                Plane(at(0.2, -0.5, 24.1), v(0.0, 0.25, 1.0).unit()),
                0.15,
            ),
            Cone(at(0.1, -3.4, 25.2), at(0.1, -2.9, 22.2), 1.2, 0.35),
            0.2,
        ),
        0.12,
    );
}

/// Buttons down the lap, belt, buckle, vials, pouch, satchel and its strap.
fn front(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for z in [15.4, 11.4, 10.0, 8.7] {
        let q = ray(f, z, -1.0, 10.0)?;
        let n = human::grad(f, q);
        f.add(Ellipsoid(q + n * 0.05, v(0.36, 0.36, 0.26), basis(n, v(0.0, 0.0, 1.0))), 0.03);
    }
    // strap (right shoulder to left hip) and belt: the coat's own surface grown outward inside a slab
    let shell = Arc::new(Robe::new(&COAT, 0.34, 13.0, 0.6, 13.0, 0.22, None, 0.0));
    let (t1, t2) = (cfg.pick(0.3, 0.4), cfg.pick(0.42, 0.55));
    let strap = {
        let shell = shell.clone();
        move |p: V3| {
            let q = (p[2] - H - 15.6 + 0.8 * p[0]).abs() / 1.28 - 0.5;
            (shell.at(p) - t1).max(q).max(H + 12.6 - p[2])
        }
    };
    let belt = {
        move |p: V3| (shell.at(p) - t2).max((p[2] - H - 12.95 + 0.06 * p[0]).abs() - 0.58)
    };
    f.add(Func(strap, at(-5.0, -4.5, 12.0), at(5.0, 4.5, 20.0)), 0.05);
    f.add(Func(belt, at(-5.0, -4.5, 12.0), at(5.0, 4.5, 14.0)), 0.05);
    let mut q = ray(f, 12.95, 0.0, 6.0)?;
    let mut n = human::grad(f, q).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let l = Local { c: q, r: M3([v(0.0, 0.0, 1.0).cross(n).unit(), n, v(0.0, 0.0, 1.0)]), s: 1.0 };
    f.add(
        Diff(
            l.cuboid(v(0.0, 0.08, 0.0), v(0.95, 0.3, 0.85), 0.15, M3::ID),
            l.cuboid(v(0.0, 0.5, 0.0), v(0.55, cfg.pick(0.42, 0.25), 0.46), 0.08, M3::ID),
            0.03,
        ),
        0.04,
    );
    if !cfg.fdm {
        f.add(l.cone(v(-0.05, 0.22, 0.0), v(0.85, 0.3, 0.0), 0.17, 0.17), 0.04); // tongue
    }
    let up = v(0.0, 0.0, 1.0);
    for a in [-30.0, -50.0, -70.0] {
        // stoppered vials in loops
        q = ray(f, 12.9, a, 6.0)?;
        n = human::grad(f, q).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let c = q + n * 0.35;
        f.add(
            Union(
                vec![
                    Box::new(Cone(c - up * 1.7, c - up * 0.2, 0.55, 0.55)),
                    Box::new(Cone(c, c + up * 0.75, cfg.pick(0.32, 0.52), cfg.pick(0.32, 0.52))),
                ],
                0.15,
            ),
            0.06,
        );
        f.add(Cone(c + up * 0.8, c + up * 1.05, cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56)), 0.03); // stopper
        f.add(Ring(c - up * 0.45, up.unit(), 0.55, cfg.pick(0.17, 0.25)), 0.04);
    }
    let q = ray(f, 11.3, -128.0, 9.0)?; // belt pouch, back right
    let n = human::grad(f, q).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let l = Local { c: q + n * 0.35, r: M3([up.cross(n).unit(), n, up]), s: 1.0 };
    f.add(l.cuboid(v(0.0, 0.0, 0.0), v(1.05, 0.75, 1.1), 0.4, M3::ID), 0.12);
    f.add(l.cuboid(v(0.0, 0.22, 0.5), v(1.15, 0.7, 0.72), 0.3, M3::ID), 0.03); // flap
    f.add(l.sphere(v(0.0, 0.92, 0.0), 0.26), 0.04);
    // satchel on the left hip
    let q = ray(f, 10.2, 78.0, 9.0)?;
    let n = human::grad(f, q).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let t = up.cross(n).unit();
    let l = Local { c: q + n * 0.55, r: M3([t, n, up]) * rot(4.0, 0.0, 0.0), s: 1.0 };
    f.add(l.cuboid(v(0.0, 0.0, 0.0), v(1.95, 0.95, 1.55), 0.4, M3::ID), 0.12);
    f.add(l.cuboid(v(0.0, 0.35, 0.62), v(2.08, 0.85, 1.08), 0.35, M3::ID), 0.03); // flap
    for x in [-1.05, 1.05] {
        f.add(l.cuboid(v(x, 1.12, 0.0), v(0.3, 0.22, 0.95), 0.12, M3::ID), 0.04); // flap straps
        f.add(l.cuboid(v(x, 1.25, -0.35), v(0.42, 0.25, 0.3), 0.1, M3::ID), 0.03); // buckles
    }
    f.add(l.cuboid(v(0.0, 1.15, 0.55), v(0.2, 0.25, 0.6), 0.1, M3::ID), 0.03); // physician's cross
    f.add(l.cuboid(v(0.0, 1.15, 0.65), v(0.5, 0.25, 0.2), 0.1, M3::ID), 0.03);
    f.add(
        Tube::new(
            &undead::spline(&[l.p(v(-0.6, -0.1, 1.5)), l.p(v(-0.35, -0.2, 2.3)), ray(f, 13.9, 70.0, 6.0)?], 6),
            &vec![0.42; 13],
            false,
        ),
        0.1,
    );
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> V3 {
    let c = at(0.25, -0.75, 25.4);
    let rr = rot(3.0, 0.0, 27.0); // +3: nose down; yaw toward the flask at the figure's left
    let l = Local { c, r: rr, s: 1.0 };
    f.add(Cone(at(0.1, -0.2, 22.5), c, 1.6, 1.6), 0.3);
    f.add(l.ball(v(0.0, 0.1, 0.0), v(1.95, 2.2, 2.35)), 0.3); // leather hood
    // beak: long, down-curved, with a ridge, lapped onto the face
    let qq = undead::spline(
        &[(0.0, -0.7, -0.25), (0.0, -2.3, -0.25), (0.0, -3.9, -0.6), (0.0, -5.3, -1.45), (0.0, -6.2, -2.55)]
            .into_iter()
            .map(|q| l.p(v(q.0, q.1, q.2)))
            .collect::<Vec<_>>(),
        8,
    );
    let s = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    let rs =
        s.iter().copied().map(|t| interp(t, &[0.0, 0.25, 0.5, 0.78, 1.0], &[1.65, 1.35, 0.95, 0.6, 0.33])).collect::<Vec<_>>();
    f.add(Tube::new(&qq, &rs, false), 0.25);
    let (side, upv) = (rr * v(1.0, 0.0, 0.0), rr * v(0.0, 0.0, 1.0));
    f.add(
        Tube::new(
            &qq[8..qq.len() - 2]
                .iter()
                .copied()
                .zip(rs[8..rs.len() - 2].iter().copied())
                .map(|(q, r)| q + upv * r * 0.88)
                .collect::<Vec<_>>(),
            &vec![0.2; qq[8..qq.len() - 2].to_vec().len()],
            false,
        ),
        0.15,
    ); // ridge
    for sg in [-1.0, 1.0] {
        let ln = qq
            .iter()
            .copied()
            .zip(rs.iter().copied())
            .map(|(q, r)| q + side * sg * r * 0.97 - upv * r * 0.25)
            .collect::<Vec<_>>();
        f.sub(Tube::new(&ln[8..ln.len() - 3], &vec![0.12; ln[8..ln.len() - 3].to_vec().len()], false), 0.04); // side seam
        if !cfg.fdm {
            for a in ln[9..ln.len() - 4].iter().copied().step_by(2) {
                f.add(Cone(a + upv * 0.24, a - upv * 0.24, 0.1, 0.1), 0.03); // stitches over it
            }
        }
        for i in [17, 20] {
            // breathing holes
            f.sub(Sphere(qq[i] + side * sg * rs[i] * 0.85 + upv * rs[i] * 0.45, 0.19), 0.04);
        }
        // rimmed glass eyes
        let d = rr * v(sg * 0.62, -0.8, 0.05).unit();
        let e = l.p(v(sg * 1.0, -1.45, 0.12));
        f.add(Cone(e - d * 0.4, e + d * 0.05, 0.8, 0.8), 0.15);
        f.sub(Sphere(e + d * 1.2, 0.72), 0.03);
        f.add(Ellipsoid(e + d * 0.32, v(0.56, 0.56, 0.36), basis(d, upv)), 0.02);
        f.add(Ring(e + d * 0.55, d.unit(), 0.74, cfg.r_feature(0.2)), 0.05);
        for a in (if !cfg.fdm { common::arange(0.0, 360.0, 60.0).collect::<Vec<_>>() } else { vec![] }).into_iter() {
            let (u, w) = (basis(d, upv).0[0], basis(d, upv).0[1]);
            f.add(Sphere(e + d * 0.72 + (u * a.to_radians().cos() + w * a.to_radians().sin()) * 0.78, 0.13), 0.03);
        }
    }
    // strap round the hood at eye level
    let band =
        Inter(l.ball(v(0.0, 0.1, 0.0), v(2.2, 2.45, 2.6)), l.cuboid(v(0.0, 1.4, 0.2), v(3.0, 2.3, 0.42), 0.05, M3::ID), 0.08);
    f.add(band, 0.05);
    f.add(l.cuboid(v(0.0, 2.5, 0.2), v(0.5, 0.25, 0.62), 0.15, M3::ID), 0.05);
    // hat
    let hm = rr * rot(-9.0, 4.0, 0.0);
    let hc = l.p(v(0.0, 0.3, 1.75));
    let t = cfg.pick(0.38, 0.56);
    let brim = move |p: V3| {
        let (dx, dy, dz) = (p[0] - hc[0], p[1] - hc[1], p[2] - hc[2]);
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| hm.0[i][0] * dx + hm.0[i][1] * dy + hm.0[i][2] * dz);
        let (r, th) = ((x * x + y * y).sqrt(), x.atan2(-y));
        let g = (r / 4.7).clamp(0.0, 1.2).powi(2);
        let lift = g * (0.3 * (2.0 * th + 0.3).cos() + 0.22 * (3.0 * th + 1.0).sin() + 0.12 * (5.0 * th).sin());
        let (ax, ay) = (r - (4.7 + 0.1 * (4.0 * th).sin() - t), (z - lift).abs());
        0.92 * ((ax.max(0.0).powi(2) + ay.powi(2)).sqrt() - t * (0.85 + 0.25 * ((r - 4.0) / 0.4).clamp(0.0, 1.0)))
    };
    f.add(Func(brim, hc - V3::splat(5.6), hc + V3::splat(5.6)), 0.12);
    let k = Local { c: hc, r: hm, s: 1.0 };
    let crown = Inter(
        Union(
            vec![
                Box::new(k.cone(v(0.0, 0.1, 0.2), v(0.0, 0.35, 2.4), 2.42, 2.0)),
                Box::new(k.ball(v(0.0, 0.4, 3.0), v(1.95, 1.95, 1.0))),
            ],
            0.4,
        ),
        Plane(k.p(v(0.0, 0.0, 3.75)), (hm * v(0.1, 0.12, 1.0).unit()).unit()),
        0.5,
    );
    f.add(crown, 0.12);
    f.sub(k.ball(v(0.1, 0.3, 4.15), v(1.1, 1.4, 0.55)), 0.4); // dented top
    st.crown = k.p(v(0.0, 0.3, 3.75))[2] - H;
    f.add(
        Inter(
            Cone(k.p(v(0.0, 0.1, 0.2)), k.p(v(0.0, 0.35, 2.4)), 2.42 + cfg.pick(0.22, 0.3), 2.22 + cfg.pick(0.05, 0.12)),
            k.cuboid(v(0.0, 0.0, 0.95), v(4.0, 4.0, 0.5), 0.05, M3::ID),
            0.06,
        ),
        0.04,
    ); // band
    let bq = k.p(v(0.0, -2.5, 0.95));
    f.add(k.cuboid(v(0.0, -2.55, 0.95), v(0.72, 0.32, 0.68), 0.12, M3::ID), 0.04);
    f.sub(k.cuboid(v(0.0, -2.95, 0.95), v(0.36, 0.25, 0.32), 0.05, M3::ID), 0.03);
    bq
}

fn staff(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let hand = at(-6.6, -4.4, 16.6);
    let r = cfg.r_haft(0.5);
    let (foot, top) = (at(-6.75, -4.2, 0.1), at(-6.5, -4.55, 25.2));
    let out = v(-0.35, -1.0, 0.0).unit();
    let up = v(0.0, 0.0, 1.0);
    let qq = undead::spline(
        &[
            foot,
            at(-6.8, -4.35, 6.0),
            at(-6.62, -4.3, 12.0),
            hand,
            at(-6.55, -4.5, 21.0),
            top,
            top + up * 1.5 + out * 0.55,
            top + up * 2.0 + out * 1.65,
            top + up * 1.2 + out * 2.55,
            top + up * 0.2 + out * 2.25,
        ],
        7,
    );
    f.add(
        Tube::new(
            &qq,
            &linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &[0.0, 0.6, 1.0], &[r * 1.08, r, r * 0.9])).collect::<Vec<_>>(),
            false,
        ),
        0.05,
    );
    for (z, w) in [(3.6, 0.22), (9.4, 0.2), (22.2, 0.18)] {
        // knots
        let i = (0..35).min_by(|&a, &b| (qq[a][2] - H - z).abs().total_cmp(&(qq[b][2] - H - z).abs())).expect("points");
        f.add(Ellipsoid(qq[i] + v(0.12, -0.12, 0.0), v(r + w, r + w, 0.6), M3::ID), 0.3);
    }
    f.add(Cone(foot, foot + up * 1.5, r + 0.2, r + 0.2), 0.03); // ferrule
    for z in [18.9, 19.35, 19.8] {
        f.add(Ring(at(-6.57, -4.45, z), up.unit(), r + 0.02, cfg.pick(0.18, 0.28)), 0.03); // binding
    }
    let ww = st.arms[-1.0].2;
    f.apply_ops(&human::grip_ops(
        cfg,
        hand,
        up,
        (ww - hand).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit(),
        r,
        1.12,
        1.0,
        245.0,
        false,
    ));
    // censer slung from the crook
    let hook = top + up * 0.2 + out * 2.25;
    let c = hook - up * 5.0;
    f.add(Ring(hook - up * 0.55, out.cross(up).unit(), 0.5, cfg.r_feature(0.24)), 0.05);
    let knot = hook - up * 1.2;
    f.add(Sphere(knot, 0.45), 0.1);
    f.add(Ellipsoid(c, v(1.5, 1.5, 1.05), M3::ID), 0.0); // bowl
    f.add(Ellipsoid(c - up * 1.25, v(0.85, 0.85, 0.4), M3::ID), 0.15); // foot
    f.add(Ring(c + up * 0.15, up.unit(), 1.48, cfg.r_feature(0.24)), 0.05); // rim
    f.add(Ellipsoid(c + up * 0.45, v(1.25, 1.25, 1.25), M3::ID), 0.05); // pierced lid
    f.add(Cone(c + up * 1.6, c + up * 2.1, 0.42, 0.34), 0.08);
    for i in 0..6 {
        let a = (60.0 * i as f64 + 30.0).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        f.sub(Cone(c + d * 1.15 + up * 0.75, c + d * 0.95 + up * 1.15, cfg.pick(0.22, 0.28), cfg.pick(0.22, 0.28)), 0.03);
    }
    for i in 0..3 {
        // chains
        let a = (120.0 * i as f64 + 90.0).to_radians();
        let p = c + v(a.cos(), a.sin(), 0.0) * 1.5 + up * 0.25;
        f.add(Cone(p, knot, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.05);
        for j in 1..6 {
            f.add(Ellipsoid(p + (knot - p) * j as f64 / 6.0, v(cfg.r_feature(0.34), cfg.r_feature(0.34), 0.3), M3::ID), 0.05);
        }
    }
    // smoke: billows rolling out of the lid, back past the staff and up, thinning to a curled wisp
    let mut rng = Rng::new(7);
    let path = undead::spline(
        &[
            c + up * 1.0 - out * 0.4,
            c + up * 1.9 - out * 1.5 + v(-0.5, 0.0, 0.0),
            at(-7.5, -3.6, 23.4),
            at(-7.0, -3.2, 25.4),
            at(-7.7, -3.1, 27.4),
            at(-7.5, -3.3, 28.7),
        ],
        4,
    );
    let n = path.len();
    let mut puffs: Vec<Box<dyn Prim>> = vec![Box::new(Tube::new(
        &path,
        &linspace(0.0, 1.0, n).map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.5, 0.7, 0.55, 0.4])).collect::<Vec<_>>(),
        false,
    ))];
    for (i, q) in path[2..path.len() - 2].iter().copied().enumerate() {
        let t = i as f64 / (n as f64 - 5.0);
        let a = 2.4 * i as f64; // golden-angle scatter, so the billows never line up in rows
        let rad = (0.88 - 0.42 * t) * rng.uniform(0.85, 1.12);
        puffs.push(Box::new(Sphere(q + v(a.cos(), a.sin(), 0.2) * rad * 0.5, rad)));
    }
    f.add(Union(puffs, 0.32), 0.12);
    let e = path[path.len() - 1];
    let curl = linspace(0.0, 4.4, 14)
        .map(|a| e + v(0.75 * (1.0 - a.cos()) * (1.0 - a / 9.0), 0.0, 0.75 * a.sin() * (1.0 - a / 12.0)))
        .collect::<Vec<_>>();
    f.add(Tube::new(&curl, &linspace(0.42, cfg.r_feature(0.3), 14).collect::<Vec<_>>(), false), 0.12);
}

/// Round-bellied flask held up by its neck, stoppered, with a label and bubbles in the glass.
fn flask(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (_s, _e, w, hand) = st.arms[1.0];
    let up = v(0.12, -0.1, 1.0).unit();
    let r: f64 = 0.5;
    f.add(Cone(hand - up * 1.6, hand + up * 1.25, r, r), 0.05);
    f.add(Ring(hand + up * 1.3, up.unit(), 0.5, 0.26), 0.05); // lip
    f.add(Cone(hand + up * 1.4, hand + up * 1.95, 0.42, 0.5), 0.03); // cork
    let c = hand - up * 3.15;
    f.add(Inter(Sphere(c, 1.85), Plane(c - up * 1.45, (-up).unit()), 0.15), 0.4);
    f.add(Inter(Inter(Sphere(c, 1.98), Plane(c - up * 1.5, (-up).unit()), 0.15), Plane(c + up * 0.35, up.unit()), 0.05), 0.02); // the liquid
    for (a, z, q) in [(-75.0_f64, -0.15, 0.24), (-105.0, -0.45, 0.3), (-140.0, -0.1, 0.24), (10.0, -0.3, 0.26)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), z);
        f.add(Sphere(c + d.unit() * 1.92, q), 0.05);
    }
    f.apply_ops(&human::grip_ops(
        cfg,
        hand,
        up,
        (w - hand).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit(),
        r,
        1.12,
        1.0,
        245.0,
        false,
    ));
}

/// Rat sitting up on its haunches, forepaws together, tail curling over the cobbles.
fn rat_ops(cfg: &Cfg, x: f64, y: f64, yaw: f64) -> Vec<Op> {
    let l = Local { c: at(x, y, 0.15), r: rot(0.0, 0.0, yaw), s: 1.0 };
    let rf = |x: f64| cfg.pick(cfg.r_feature(x), 0.56);
    let mut ops = vec![
        add(l.ball(v(0.0, 0.35, 1.05), v(1.05, 1.15, 1.15)), 0.0),
        add(l.cone(v(0.0, 0.2, 1.4), v(0.0, -0.35, 2.75), 0.85, 0.62), 0.35),
        add(l.ell(v(0.0, -0.75, 3.15), v(0.6, 0.85, 0.58), rot(-12.0, 0.0, 0.0)), 0.2),
        add(l.cone(v(0.0, -1.1, 3.2), v(0.0, -1.75, 3.28), 0.42, rf(0.28)), 0.15),
        add(l.sphere(v(0.0, -1.9 - rf(0.0) * 0.3, 3.32), cfg.pick(0.17, 0.4)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        // haunch
        // hind foot
        // forepaw
        // ear
        // eye
        ops.push(add(l.ball(v(s * 0.72, -0.05, 0.75), v(0.5, 0.85, 0.75)), 0.12));
        ops.push(add(l.cone(v(s * 0.7, -0.4, 0.28), v(s * 0.75, -1.25, 0.25), rf(0.32), rf(0.26)), 0.08));
        ops.push(add(l.cone(v(s * 0.6, -0.4, 2.2), v(s * 0.28, -1.15, 1.95), rf(0.28), rf(0.24)), 0.08));
        ops.push(add(l.ball(v(s * 0.55, -0.4, 3.72), v(0.45, cfg.pick(0.3, 0.5), 0.48)), 0.06));
        ops.push(sub(l.sphere(v(s * 0.57, -0.4 - cfg.pick(0.42, 0.66), 3.76), 0.24), 0.05));
        ops.push(add(l.sphere(v(s * 0.42, -1.12, 3.38), 0.17), 0.03));
    }
    let tail = undead::spline(
        &[(0.0, 1.2, 0.5), (-0.5, 1.9, 0.4), (-1.5, 1.9, 0.4), (-2.3, 1.1, 0.4), (-2.6, 0.1, 0.4)]
            .into_iter()
            .map(|q| l.p(v(q.0, q.1, q.2)))
            .collect::<Vec<_>>(),
        6,
    );
    ops.push(add(Tube::new(&tail, &linspace(rf(0.42), rf(0.28), tail.len()).collect::<Vec<_>>(), false), 0.1));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2512;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 33.0), cfg.vox(0.107));
    coat(cfg, &mut f);
    arms(cfg, &mut st, &mut f);
    cape(cfg, &mut st, &mut f);
    front(cfg, &mut f)?;
    head(cfg, &mut st, &mut f);
    staff(cfg, &mut st, &mut f);
    flask(cfg, &mut st, &mut f);
    // waxed cloth: a faint irregularity over the surface below the hat
    let noise = Noise3::new(1.1, seed);
    f.map(|p, d| {
        let band = d.abs() < 0.35;
        let w = ((H + 22.5 - p[2]) / 1.0).clamp(0.0, 1.0) * f64::from(p[0].hypot(p[1] + 0.0) < 6.6);
        if band { d + 0.045 * w * noise.at(p) } else { d }
    });
    f.map(|p, d| d.max(H - 0.6 - p[2]));
    let m = f.to_solid()?;
    let m = largest(m);
    let mut gops = rat_ops(cfg, 6.9, -6.3, -70.0);
    gops.extend(parts::small_skull(cfg, at(-2.2, -9.0, 0.95), -28.0, -8.0, 0.0, 0.62, false, None));
    gops.extend(townsfolk::herb_bundle_ops(cfg, at(3.6, -8.6, 0.5), v(-1.0, -0.35, 0.0), 0.85, 6, 3.0, seed, 0.45, true));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.map(|p, d| d.max(H - 0.6 - p[2]));
    ground.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2)));
    let base = textured_base(DIAM, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m), &[("crown", st.crown)])
}
