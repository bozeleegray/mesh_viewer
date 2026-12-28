//! Gravedigger (#2667), Medium NPC, 25 mm base: a stooped old sexton halted beside a fresh grave at night,
//! his right hand on a spade driven into the turned earth, his left holding up a lit lantern, his head turned
//! to look along its light.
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
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::prims::Diff;
use crate::kits::prims::Inter;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const COAT: [[f64; 5]; 8] = [
    [6.9, 4.55, 3.9, 0.1, 0.8],
    [9.5, 4.0, 3.45, 0.05, 0.7],
    [12.6, 3.3, 2.75, 0.0, 0.6],
    [14.5, 3.5, 2.85, 0.0, 0.5],
    [17.5, 3.85, 3.1, 0.0, 0.3],
    [19.5, 3.7, 2.95, 0.0, 0.0],
    [21.2, 2.7, 2.4, 0.1, -0.6],
    [22.4, 1.8, 1.8, 0.15, -1.2],
];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    arms: Pair<(V3, V3, V3, V3)>,
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Solid coat; `grow` offsets the surface (belts and patches are cut from a grown copy).
struct Coat {
    g: f64,
    ph: f64,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Coat {
    fn new(cfg: &Cfg, grow: f64, seed: f64) -> Coat {
        let f_ = (1..5)
            .map(|i| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Coat { g: grow, ph: seed, f: f_, lo: at(-5.9, -5.0, 6.2), hi: at(5.9, 6.0, 22.8), cfg: *cfg }
    }
}

impl Prim for Coat {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(COAT[0][0], COAT[COAT.len() - 1][0]);
        let [rx, ry, cx, cy]: [f64; 4] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((12.6 - z) / 5.7).clamp(0.0, 1.0);
        let t = th + 0.12 * (2.0 * th + 1.0).sin() + 0.1 * (3.0 * th + self.ph).sin() * low;
        let w = (10.0 * t + self.ph).sin() + 0.5 * (7.0 * t + 2.0 + low).sin() + 0.25 * (15.0 * t + 4.0).sin();
        let rc = rc + 0.36 * low.powf(0.8) * (if w > 0.0 { w } else { 1.2 * w });
        let rc = rc + self.cfg.pick(0.3, 0.0) * ((th + 0.08) / 0.08).clamp(0.0, 1.0) * (1.0 - (th - 0.2) / 0.7).clamp(0.0, 1.0); // lapped front
        let zb = COAT[0][0] + (0.22 * (4.0 * th + 0.5).sin() + 0.12 * (9.0 * th).sin()) * (r / 2.5 - 0.4).clamp(0.0, 1.0); // flat at the axis
        let rc = rc + self.cfg.pick(0.14, 0.08) * ((zb + 0.7 - z) / 0.1).clamp(0.0, 1.0); // turned hem
        let side = 0.85 * (r - rc - self.g);
        let ends = (zb + H - p[2]).max(p[2] - H - COAT[COAT.len() - 1][0]);
        let k: f64 = 0.25;
        let h = (0.5 + 0.5 * (side - ends) / k).clamp(0.0, 1.0);
        ends * (1.0 - h) + side * h + k * h * (1.0 - h)
    }
}

fn axis_at(z: f64) -> V3 {
    at(
        interp(z, &COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), &COAT.iter().map(|r| r[3]).collect::<Vec<_>>()),
        interp(z, &COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), &COAT.iter().map(|r| r[4]).collect::<Vec<_>>()),
        z,
    )
}

/// Surface point and outward normal at height z, deg from the front toward his left.
fn on_coat(f: &Field, z: f64, deg: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(axis_at(z), v(a.sin(), -a.cos(), 0.0), 9.0).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Local frame on a surface: x along it, y outward, z up.
fn tangent_frame(q: V3, n: V3) -> Local {
    let n = n.unit();
    let t = UP.cross(n).unit();
    Local { c: q, r: M3([-t, n, (-t).cross(n)]), s: 1.0 }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (_sx, hip, knee, ankle, yaw) in [
        (-1.0, at(-1.75, 0.8, 11.5), at(-2.35, -0.7, 7.0), at(-2.3, 0.5, 2.0), -16.0),
        (1.0, at(1.75, 0.8, 11.5), at(2.4, -1.2, 7.0), at(2.6, -1.1, 2.0), 20.0),
    ] {
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, knee, 2.1, 1.6)),
                    Box::new(Cone(knee, ankle + UP * 3.0, 1.6, 1.4)),
                    Box::new(Ellipsoid(knee + v(0.0, 0.1, -1.0), v(1.65, 1.6, 0.9), M3::ID)),
                ],
                0.4,
            ),
            0.2,
        ); // breeches bagging over the boot
        let l = Local { c: v(ankle[0], ankle[1], H), r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(
            Union(
                vec![
                    Box::new(l.cone(v(0.0, 0.1, 1.3), v(0.0, 0.15, 4.4), 1.12, 1.35)),
                    Box::new(l.ball(v(0.0, -1.1, 0.95), v(1.08, 1.8, 0.95))),
                    Box::new(l.ball(v(0.0, -2.2, 0.8), v(1.02, 1.05, 0.78))),
                ],
                0.45,
            ),
            0.05,
        );
        f.add(l.cuboid(v(0.0, -1.15, 0.25), v(1.12, 2.1, 0.3), 0.28, M3::ID), 0.05); // sole
        f.add(l.cone(v(0.0, 0.12, 4.0), v(0.0, 0.15, 4.75), 1.62, 1.75), 0.04); // turned-down cuff
        for z in (if cfg.fdm { vec![] } else { vec![1.75, 2.35] }).into_iter() {
            f.sub(l.cone(v(-1.3, -0.75 + 0.2 * (z - 1.75), z), v(1.3, -0.75 + 0.2 * (z - 1.75), z), 0.12, 0.12), 0.12); // ankle creases
        }
    }
}

fn arms(st: &mut State, f: &mut Field) {
    for (sx, s, hand, pole) in [
        (-1.0, at(-3.55, 0.0, 19.3), at(-6.7, -4.7, 14.6), v(-1.0, 0.8, -0.5)),
        (1.0, at(3.55, 0.0, 19.3), at(5.7, -6.1, 20.0), v(0.8, 0.2, -1.0)),
    ] {
        let (e, w) = place::two_bone(s, hand, 5.0, 4.9, pole);
        let d = (w - e).unit();
        let w = w - d * 1.05;
        st.arms[sx] = (s, e, w, hand);
        let cuff = e + d * 2.0;
        f.add(
            Union(
                vec![
                    Box::new(Cone(s, e, 1.65, 1.15)),
                    Box::new(Cone(e, cuff, 1.15, 1.3)),
                    Box::new(Cone(e - UP * 0.35 + d * 0.5, cuff - UP * 0.3, 1.0, 1.15)),
                ],
                0.5,
            ),
            0.4,
        );
        let inn = ((s - e).unit() + d).unit();
        let u = d.cross(inn).unit();
        for (ax, t, r) in
            [(d, 0.6, 0.3), (d, 1.2, 0.24), ((s - e).unit(), 0.6, 0.32), ((s - e).unit(), 1.4, 0.28), ((s - e).unit(), 2.2, 0.22)]
        {
            let m = (inn - ax * inn.dot(ax)).unit();
            let aa = linspace(-1.5, 1.5, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| e + ax * (t + 0.25 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                r,
                r * 0.8,
                0.2,
                true,
                0.0,
                2.8,
                1.6,
            );
        }
        f.add(Cone(cuff - d * 0.35, cuff + d * 0.15, 1.6, 1.7), 0.05); // turned-back cuff
        f.add(Cone(e + d * 1.5, w, 0.98, 0.68), 0.06); // bare forearm
        f.add(Cone(w, hand - d * 0.4, 0.68, 0.72), 0.15);
    }
}

/// Buttons, belt, patch, pocket flap, keys and the slung rope.
fn dress(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for z in [19.0, 17.3, 15.6, 10.9, 9.4] {
        let (q, n) = on_coat(f, z, 3.0)?;
        f.add(Ellipsoid(q + n * 0.05, v(0.38, 0.38, 0.28), basis(n, UP)), 0.03);
    }
    let shell = Coat::new(cfg, cfg.pick(0.42, 0.52), 0.7);
    f.add(
        Func(|p: V3| shell.at(p).max((p[2] - H - 12.7 + 0.05 * p[0]).abs() - 0.62), at(-5.0, -4.0, 11.5), at(5.0, 5.0, 14.0)),
        0.05,
    );
    let (q, n) = on_coat(f, 12.7, 0.0)?;
    let l = tangent_frame(q, n.zip(v(1.0, 1.0, 0.0), |a, b| a * b));
    f.add(
        Diff(
            l.cuboid(v(0.0, 0.05, 0.0), v(1.0, 0.32, 0.92), 0.15, M3::ID),
            l.cuboid(v(0.0, 0.5, 0.0), v(0.58, cfg.pick(0.4, 0.25), 0.5), 0.08, M3::ID),
            0.03,
        ),
        0.04,
    );
    // patch on the right breast skirt, pocket flap on the left
    let (q, n) = on_coat(f, 9.6, -48.0)?;
    let l = tangent_frame(q, n);
    f.add(l.cuboid(v(0.0, 0.0, 0.0), v(1.05, cfg.pick(0.28, 0.45), 1.15), 0.12, rot(0.0, 9.0, 0.0)), cfg.pick(0.05, 0.3));
    if !cfg.fdm {
        for i in -1..2 {
            for sg in [-1.0, 1.0] {
                f.add(l.cone(v(i as f64 * 0.65, 0.22, sg * 0.95), v(i as f64 * 0.65, 0.16, sg * 1.4), 0.12, 0.12), 0.03);
                f.add(l.cone(v(sg * 0.85, 0.22, i as f64 * 0.65), v(sg * 1.3, 0.12, i as f64 * 0.65), 0.12, 0.12), 0.03);
            }
        }
    }
    let (q, n) = on_coat(f, 10.4, 40.0)?;
    f.add(tangent_frame(q, n).cuboid(v(0.0, 0.0, 0.0), v(1.3, 0.35, 0.6), 0.18, M3::ID), 0.05);
    // rope: two turns in a tilted plane, right shoulder to left hip, laid on the coat
    let c = at(0.1, 0.35, 16.2);
    let nrm = v(0.8, 0.0, 0.62).unit(); // plane normal: the loop climbs toward his right (-x)
    let e1 = nrm.cross(v(0.0, 1.0, 0.0)).unit();
    let e2 = nrm.cross(e1);
    let mut snap = f.like();
    snap.d = f.d.clone();
    for off in [-0.5, 0.55] {
        let mut loop_: Vec<f64> = Vec::new();
        for a in (0..60).map(|i| (2.0 * PI) * i as f64 / 60.0) {
            let q = snap.surface_point(c + nrm * off, e1 * a.cos() + e2 * a.sin(), 10.0).ok_or("no surface here")?;
            loop_.push((q - c - nrm * off).len());
        }
        let r = loop_.clone();
        let known = {
            let mut q: Vec<f64> = r.iter().copied().filter(|a| !a.is_nan()).collect();
            q.sort_by(f64::total_cmp);
            q
        };
        let mid = 0.5 * (known[(known.len() - 1) / 2] + known[known.len() / 2]);
        let r: Vec<f64> = r.iter().map(|a| if a.is_nan() { mid } else { *a }).collect();
        // a taut rope bridges hollows: smooth the radii, never below the cloth
        let sm = (0..60).map(|i| (57..64).map(|j| r[(i + j) % 60]).sum::<f64>() / 7.0).collect::<Vec<_>>();
        let r = sm.iter().copied().zip(r.iter().copied()).map(|(b, h)| b.max(h - 0.1) + 0.22).collect::<Vec<_>>();
        let pts = linspace(0.0, 2.0 * PI, 61)
            .zip(
                {
                    let mut all: Vec<f64> = r.clone();
                    all.push(r[0]);
                    all
                }
                .into_iter(),
            )
            .map(|(a, ri)| c + nrm * off + (e1 * a.cos() + e2 * a.sin()) * ri)
            .collect::<Vec<_>>();
        f.add(Tube::new(&pts, &vec![cfg.pick(0.3, 0.45); pts.len()], false), 0.08);
        f.apply_ops(&parts::rope(&pts, cfg.pick(0.36, 0.42)));
    }
    // keys on the right hip
    let (q, n) = on_coat(f, 12.0, -82.0)?;
    let n = n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let l = tangent_frame(q + n * 0.3, n);
    let rk = cfg.pick(0.3, 0.52);
    f.add(Ring(l.p(v(0.0, 0.15, -0.6)), n.unit(), 0.95, rk), 0.05);
    for (x, a) in [(-0.75, 14.0), (0.55, -10.0)] {
        let k = Local { c: l.p(v(x * 0.6, 0.35, -1.4)), r: l.r * rot(0.0, a, 0.0), s: 1.0 };
        f.add(k.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, -2.6), cfg.pick(0.32, 0.52), cfg.pick(0.32, 0.52)), 0.04);
        f.add(k.cuboid(v(0.45, 0.0, -2.4), v(0.5, cfg.pick(0.3, 0.56), cfg.pick(0.36, 0.56)), cfg.pick(0.1, 0.4), M3::ID), 0.04);
    }
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let hs: f64 = 1.06;
    let c = at(0.35, -2.0, 24.0);
    let rr = rot(4.0, 0.0, 24.0); // chin down a little, turned toward the lantern
    let j = Joints { hs: hs, head: c, rh: rr, ..Joints::default() };
    let l = Local { c, r: rr, s: hs };
    f.add(Cone(at(0.1, -0.7, 20.5), l.p(v(0.0, 0.4, -1.2)), 1.7, 1.45), 0.4); // neck
    let (body, det) = bandit::head_ops(cfg, &j, false, false, 1.0, 1.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.ball(v(0.0, -2.72, -0.78), v(0.36, 0.34, 0.33)), 0.12); // drinker's nose
    // beard: a full mass from ear to ear with overlapping tapering locks
    f.add(
        Union(
            {
                let mut all: Vec<Box<dyn Prim>> = vec![
                    Box::new(l.ball(v(0.0, -1.45, -2.25), v(1.45, 0.95, 0.8))),
                    Box::new(l.ball(v(0.0, -1.6, -3.0), v(0.95, 0.75, 1.0))),
                ];
                all.extend(
                    [-1.0, 1.0]
                        .into_iter()
                        .map(|sx| Box::new(l.ball(v(sx * 1.4, -0.65, -1.45), v(0.42, 0.75, 1.0))) as Box<dyn Prim>)
                        .collect::<Vec<_>>(),
                );
                all
            },
            0.45,
        ),
        0.12,
    );
    let mut rng = Rng::new(3);
    for (row, (z0, n, ln)) in [(-1.75, 9, 1.25), (-2.3, 8, 1.5), (-2.8, 5, 1.5)].into_iter().enumerate() {
        for a in linspace(-1.0, 1.0, n).map(|t| t * (72.0 - 14.0 * row as f64)) {
            let t = a.to_radians();
            let r = if row < 2 { 1.0 } else { 0.8 };
            let p = v(1.5 * r * t.sin(), -0.85 - 1.4 * r * t.cos(), z0 + 0.35 * t.sin().abs());
            if row == 0 && a.abs() < 22.0 {
                continue; // the mouth stays clear
            }
            let tip = p + v(-0.25 * t.sin() + rng.uniform(-0.15, 0.15), 0.25, -ln * rng.uniform(0.85, 1.1));
            f.add(
                Tube::new(
                    &undead::spline(&[l.p(p), l.p((p + tip) / 2.0 + v(0.1 * (3.0 * a).sin(), -0.14, 0.0)), l.p(tip)], 4),
                    &linspace(cfg.r_feature(0.36), cfg.r_feature(0.17), 9).collect::<Vec<_>>(),
                    false,
                ),
                cfg.pick(0.06, 0.25),
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // moustache and brows
        let qq =
            undead::spline(&[l.p(v(sx * 0.1, -2.55, -1.12)), l.p(v(sx * 0.6, -2.5, -1.3)), l.p(v(sx * 1.05, -2.15, -1.85))], 5);
        f.add(Tube::new(&qq, &linspace(0.3, cfg.r_feature(0.2), qq.len()).collect::<Vec<_>>(), false), 0.06);
        let qq =
            undead::spline(&[l.p(v(sx * 0.25, -2.32, 0.42)), l.p(v(sx * 0.7, -2.25, 0.56)), l.p(v(sx * 1.2, -1.85, 0.38))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.26), cfg.r_feature(0.2), qq.len()).collect::<Vec<_>>(), false), 0.08);
    }
    if cfg.fdm {
        // one mass behind the locks
        f.add(l.ball(v(0.0, 0.75, -0.6), v(1.95, 1.9, 1.9)), 0.3);
    }
    for a in linspace(-115.0, 115.0, 13) {
        // lank hair under the hat, sides and back
        let t = a.to_radians();
        let d = v(t.sin(), t.cos(), 0.0);
        let p = v(0.0, 0.3, 0.7) + d.zip(v(1.75, 2.05, 0.0), |a, b| a * b);
        let e = p
            + d * 0.25
            + v(rng.uniform(-0.2, 0.2), 0.1, -cfg.pick(2.7, 2.1) - rng.uniform(0.0, 0.7) + 0.9 * f64::from(a.abs() > 90.0));
        f.add(
            Tube::new(
                &undead::spline(&[l.p(p), l.p((p + e) / 2.0 + d * 0.22), l.p(e)], 4),
                &linspace(0.0, 1.0, 9).map(|w| interp(w, &[0.0, 0.5, 1.0], &[0.5, 0.46, cfg.r_feature(0.2)])).collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.1, 0.35),
        );
    }
    // scarf: two rolls round the neck and an end over the shoulder blade
    for (z, r, t, tilt) in [(21.35, 2.05, 0.68, 0.32), (22.05, 1.75, 0.6, 0.2)] {
        let cc = at(0.15, -0.75 - (z - 21.35) * 0.35, z);
        let aa = linspace(0.0, 2.0 * PI, 40).collect::<Vec<_>>();
        let pts = aa
            .iter()
            .copied()
            .map(|a| cc + v(1.12 * r * a.sin(), -r * a.cos(), -tilt * r * a.cos() + 0.12 * (3.0 * a).sin()))
            .collect::<Vec<_>>();
        f.add(Tube::new(&pts, &aa.iter().copied().map(|w| t * (1.0 + 0.1 * (5.0 * w).sin())).collect::<Vec<_>>(), false), 0.12);
    }
    let zs = linspace(21.2, 17.7, 12).collect::<Vec<_>>();
    let aa = zs.iter().copied().map(|w| 150.0 + 1.8 * (21.2 - w) + 2.0 * (1.3 * w).sin()).collect::<Vec<_>>();
    let pts = {
        let mut list = Vec::new();
        for (z, a) in zs.iter().copied().zip(aa.iter().copied()) {
            list.push(on_coat(f, z, a)?);
        }
        list
    };
    let mut tail: Vec<Box<dyn Prim>> = Vec::new();
    let mut last = (V3::default(), M3::ID);
    for (i, (q, mut n)) in pts.iter().copied().enumerate() {
        // flat cloth strip following the back, widening to a fringe
        let t = pts[(i + 1).min(11)].0 - pts[i.saturating_sub(1)].0;
        let w = t.unit();
        n = (n - w * n.dot(w)).unit();
        let b = M3([n.cross(w), n, w]);
        tail.push(Box::new(Ellipsoid(q + n * 0.12, v(0.85 + 0.03 * i as f64, 0.5, 0.75), b)));
        last = (q, b);
    }
    f.add(Union(tail, 0.35), 0.1);
    let (q, b) = last;
    for x in [-0.75, 0.0, 0.75] {
        f.add(Ellipsoid(q + b * v(x, 0.12, 0.75), v(0.33, 0.45, 0.75), b), 0.06);
    }
    hat(cfg, st, f, l, rr);
    Ok(())
}

fn hat(cfg: &Cfg, st: &mut State, f: &mut Field, l: Local, rr: M3) {
    let m = rr * rot(-11.0, 5.0, 0.0); // pushed back off the brow
    let c = l.p(v(0.0, 0.25, 1.15));
    let t = cfg.pick(0.4, 0.56);
    let brim = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| m.0[i][0] * dx + m.0[i][1] * dy + m.0[i][2] * dz);
        let (r, th) = ((x * x + y * y).sqrt(), x.atan2(-y));
        let g = (r / 4.2).clamp(0.0, 1.2).powi(2);
        let lift = g
            * (-0.55 + 0.75 * th.cos() - 0.35 * (2.0 * th).cos() + 0.2 * (3.0 * th + 0.6).sin() + 0.12 * (5.0 * th + 2.0).sin());
        let (q, ay) = (r - (4.15 + 0.14 * (4.0 * th + 1.0).sin() - t), (z - lift).abs());
        0.85 * ((q.max(0.0).powi(2) + ay.powi(2)).sqrt() - t)
    };
    f.add(Func(brim, c - V3::splat(5.2), c + V3::splat(5.2)), 0.12);
    let k = Local { c, r: m, s: 1.0 };
    let crown = Union(
        vec![
            Box::new(k.cone(v(0.0, 0.05, 0.1), v(0.1, 0.35, 1.5), 2.45, 2.05)),
            Box::new(k.ball(v(0.15, 0.55, 2.4), v(1.95, 2.05, 1.25))),
        ],
        0.5,
    );
    f.add(crown, 0.1);
    f.sub(k.ball(v(0.15, 0.2, 3.85), v(0.75, 1.7, 0.75)), 0.5); // creased crown
    for sx in [-1.0, 1.0] {
        f.sub(k.ball(v(0.1 + sx * 1.75, -1.25, 2.75), v(0.55, 0.7, 0.7)), 0.45); // pinched front
    }
    st.crown = k.p(v(0.15, 0.55, 3.6))[2] - H;
    let grown = Union(vec![Box::new(k.cone(v(0.0, 0.05, 0.1), v(0.1, 0.35, 1.5), 2.45 + 0.26, 2.05 + 0.26))], 0.0);
    f.add(Inter(grown, k.cuboid(v(0.0, 0.0, 0.75), v(4.0, 4.0, 0.45), 0.08, M3::ID), 0.06), 0.05); // band
}

fn spade(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (_s, _e, w, hand) = st.arms[-1.0];
    let foot = at(-7.0, -5.0, 4.4);
    let ax = (hand - foot).unit();
    let top = hand + ax * 2.9;
    let r = cfg.r_haft(0.5);
    f.add(Cone(foot - ax * 0.5, top, r * 1.06, r), 0.03);
    let side = v(0.12, -1.0, 0.0).cross(ax).unit();
    f.add(Cone(top - side * 1.45, top + side * 1.45, 0.56, 0.56), 0.1); // T-handle
    f.add(Cone(top - ax * 0.9, top - ax * 0.1, r + 0.08, r + 0.25), 0.1);
    let nrm = ax.cross(side);
    let b = Local { c: foot, r: M3([side, nrm, ax]), s: 1.0 };
    let t = cfg.pick(0.42, 0.56);
    let blade = move |p: V3| {
        let (dx, dy, dz) = (p[0] - foot[0], p[1] - foot[1], p[2] - foot[2]);
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| b.r.0[i][0] * dx + b.r.0[i][1] * dy + b.r.0[i][2] * dz);
        let (qx, qz) = (x.abs() - (1.95 + 0.04 * z - 0.3), (z + 2.3).abs() - (2.5 - 0.3));
        let q = (qx.max(0.0).powi(2) + qz.max(0.0).powi(2)).sqrt() + qx.max(qz).min(0.0) - 0.3;
        0.9 * q.max((y - 0.12 * x * x).abs() - t)
    };
    f.add(Func(blade, foot - v(3.2, 2.2, 5.5), foot + v(3.2, 2.2, 1.2)), 0.04);
    for sg in [-1.0, 1.0] {
        // foot treads
        f.add(b.cone(v(sg * 0.7, 0.1, 0.2), v(sg * 1.85, 0.4, 0.2), 0.52, 0.52), 0.05);
    }
    f.add(b.cone(v(0.0, 0.0, -2.3), v(0.0, 0.0, 1.6), cfg.pick(0.42, 0.55), 0.78), 0.12); // socket and strap
    f.add(Ring(b.p(v(0.0, 0.0, 1.7)), ax.unit(), 0.62, 0.27), 0.04);
    f.apply_ops(&human::grip_ops(cfg, hand, ax, (w - hand - ax * (w - hand).dot(ax)).unit(), r, 1.12, 1.0, 245.0, true));
}

fn lantern(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (_s, _e, w, hand) = st.arms[1.0];
    let d = hand - w;
    let d = d.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let a = UP.cross(d); // bail axis across the hand
    let r = cfg.r_haft(0.46);
    let c = hand - UP * 5.3;
    let l = Local { c, r: M3([a, UP.cross(a), UP]), s: 1.0 };
    let bail = undead::spline(
        &[
            (-1.35, 0.0, 2.0),
            (-1.75, 0.0, 3.6),
            (-1.45, 0.0, 5.05),
            (0.0, 0.0, 5.3),
            (1.45, 0.0, 5.05),
            (1.75, 0.0, 3.6),
            (1.35, 0.0, 2.0),
        ]
        .into_iter()
        .map(|q| l.p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>(),
        6,
    );
    f.add(Tube::new(&bail, &vec![r; bail.len()], false), 0.05);
    f.add(l.cuboid(v(0.0, 0.0, -2.15), v(1.6, 1.6, 0.36), 0.14, M3::ID), 0.0); // foot plate
    f.add(l.cuboid(v(0.0, 0.0, -1.7), v(1.35, 1.35, 0.3), 0.12, M3::ID), 0.05);
    f.add(l.cuboid(v(0.0, 0.0, 0.0), v(1.0, 1.0, 1.9), 0.1, M3::ID), 0.03); // glazing core
    let p = cfg.pick(0.34, 0.54);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.add(l.cone(v(sx * 1.12, sy * 1.12, -1.8), v(sx * 1.12, sy * 1.12, 1.6), p, p), 0.04); // corner posts
        }
    }
    f.add(l.cuboid(v(0.0, 0.0, 1.6), v(1.6, 1.6, 0.34), 0.14, M3::ID), 0.04);
    for i in 0..4 {
        // flame in relief behind each pane, with a guard bar on resin
        let m = Local { c, r: l.r * rot(0.0, 0.0, 90.0 * i as f64), s: 1.0 };
        let fl = undead::spline(
            &[(0.0, -1.0, -1.1), (0.1, -1.02, -0.4), (-0.06, -1.0, 0.3), (0.08, -0.98, 0.95)]
                .into_iter()
                .map(|q| m.p(v(q.0, q.1, q.2)))
                .collect::<Vec<_>>(),
            4,
        );
        f.add(
            Tube::new(
                &fl,
                &linspace(0.0, 1.0, fl.len())
                    .map(|t| interp(t, &[0.0, 0.3, 0.65, 1.0], &[0.3, 0.46, 0.34, 0.2]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.05,
        );
    }
    let roof: Vec<Box<dyn Prim>> = vec![
        Box::new(l.cone(v(0.0, 0.0, 1.55), v(0.0, 0.0, 2.7), 1.35, 0.7)),
        Box::new(l.cone(v(0.0, 0.0, 2.7), v(0.0, 0.0, 3.1), 0.62, 0.6)),
    ];
    f.add(Union(roof, 0.12), 0.06);
    f.add(Ring(l.p(v(0.0, 0.0, 2.75)), UP, 0.68, cfg.pick(0.24, 0.32)), 0.05);
    f.apply_ops(&human::grip_ops(cfg, hand, a, (UP * 0.8 - d * 0.6).unit(), r, 1.12, 1.0, 245.0, true));
}

/// Freshly turned earth: a low ridge with clods that spill from it.
fn mound_ops(seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let ridge = || {
        Union(
            vec![
                Box::new(Ellipsoid(at(-6.9, -4.9, -0.1), v(3.6, 2.5, 1.55), rot(0.0, 0.0, -50.0))),
                Box::new(Ellipsoid(at(-8.0, -2.0, -0.1), v(2.1, 2.7, 1.2), M3::ID)),
                Box::new(Ellipsoid(at(-4.7, -7.4, -0.1), v(2.6, 2.0, 1.1), M3::ID)),
            ],
            0.6,
        )
    };
    let ns = Noise3::new(1.1, seed);
    let mut ops = vec![add(Displace(ridge(), move |p: V3| 0.3 * ns.at(p), 0.35), 0.0)];
    for _ in 0..46 {
        let c = [(-6.9, -4.9), (-8.3, -2.2), (-4.7, -7.4)][rng.integers(0, 3) as usize];
        let q = [c.0 + rng.normal(0.0, 1.45), c.1 + rng.normal(0.0, 1.45)];
        if q[0].hypot(q[1]) > 10.6 || (q[0] + 2.4).abs() < 1.9 && q[1] > -4.4 {
            continue;
        }
        let s = rng.uniform(0.42, 0.85);
        let z = -ridge().at(v(q[0], q[1], H + 0.3)); // higher inside the ridge
        ops.push(add(
            Ellipsoid(at(q[0], q[1], z.clamp(0.1, 1.15)), v(s, s * rng.uniform(0.7, 1.0), s * 0.75), {
                let a = rng.uniforms(0.0, 90.0, 3);
                rot(a[0], a[1], a[2])
            }),
            0.12,
        ));
    }
    ops
}

fn headstone_ops(cfg: &Cfg) -> (Vec<Op>, V3) {
    let l = Local { c: at(4.9, 7.4, 0.0), r: rot(-5.0, 7.0, -14.0), s: 1.0 };
    let (w, t, h) = (2.65, 0.85, 7.0);
    let slab = Union(vec![Box::new(l.cuboid(v(0.0, 0.0, h / 2.0 - 1.0), v(w, t, h / 2.0 + 0.6), 0.2, M3::ID))], 0.0);
    let arch = move |p: V3| {
        let (dx, dy, dz) = (p[0] - l.c[0], p[1] - l.c[1], p[2] - l.c[2]);
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| l.r.0[i][0] * dx + l.r.0[i][1] * dy + l.r.0[i][2] * dz);
        ((x * x + (z - 5.9).powi(2)).sqrt() - w).max(y.abs() - t)
    };
    let mut ops = vec![
        add(slab, 0.0),
        add(Func(arch, l.p(v(0.0, 0.0, 5.9)) - V3::splat(3.4), l.p(v(0.0, 0.0, 5.9)) + V3::splat(3.4)), 0.05),
        add(l.cuboid(v(0.0, 0.0, 0.2), v(w + 0.45, t + 0.5, 0.75), 0.2, M3::ID), 0.05),
    ];
    let g: f64 = 0.24;
    let y = -t;
    ops.push(sub(l.cone(v(0.0, y, 4.7), v(0.0, y, 7.4), g, g), 0.05));
    ops.push(sub(l.cone(v(-0.85, y, 6.5), v(0.85, y, 6.5), g, g), 0.05)); // cross
    for (z, a, b) in [(3.75, -1.6, 1.6), (2.85, -1.2, 1.35), (1.95, -1.5, 0.6)] {
        // worn lettering
        let mut x = a;
        while x < b {
            ops.push(sub(l.cone(v(x, y, z), v((x + 0.55).min(b), y, z + 0.03), 0.17, 0.17), 0.05));
            x += 0.95;
        }
    }
    let crack = [(2.7, y, 5.6), (1.9, y, 5.0), (2.0, y, 4.3), (1.45, y, 3.6)]
        .into_iter()
        .map(|q| l.p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>();
    ops.push(sub(Tube::new(&crack, &[0.2, 0.17, 0.15, 0.1], false), 0.04));
    ops.push(sub(l.ball(v(-2.7, 0.0, 7.4), v(0.75, 1.5, 0.7)), cfg.pick(0.1, 0.6))); // broken shoulder
    (ops, l.p(v(0.2, 0.0, 5.9 + w)))
}

/// Raven perched on the stone, looking across at the lantern.
fn raven_ops(cfg: &Cfg, foot: V3) -> Vec<Op> {
    let l = Local { c: foot, r: rot(0.0, 0.0, 32.0), s: 1.05 };
    let mut ops = vec![
        add(l.ell(v(0.0, 0.15, 1.35), v(0.85, 1.4, 0.9), rot(-32.0, 0.0, 0.0)), 0.0),
        add(l.ball(v(0.0, -0.95, 2.6), v(0.62, 0.72, 0.62)), 0.35),
        add(l.cone(v(0.0, -1.45, 2.6), v(0.0, -2.3, 2.42), 0.34, cfg.r_feature(0.18) / 1.05), 0.08),
        add(l.cuboid(v(0.0, 2.0, 0.55), v(0.55, 1.1, cfg.pick(0.32, 0.7)), cfg.pick(0.2, 0.55), rot(-28.0, 0.0, 0.0)), 0.15),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell(v(s * 0.72, 0.45, 1.35), v(0.34, 1.55, 0.68), rot(-34.0, 0.0, s * 5.0)), cfg.pick(0.05, 0.3)));
        ops.push(add(l.sphere(v(s * 0.52, -1.2, 2.75), 0.17), 0.03));
        ops.push(add(l.cone(v(s * 0.42, -0.1, 0.9), v(s * 0.45, -0.2, -0.15), cfg.pick(0.34, 0.54), cfg.pick(0.34, 0.54)), 0.1));
        if !cfg.fdm {
            ops.push(sub(l.cone(v(s * 1.06, 0.2, 1.5), v(s * 0.92, 1.4, 0.75), 0.1, 0.1), 0.05)); // wing feathers
        }
    }
    ops
}

fn grass_ops(cfg: &Cfg, x: f64, y: f64, seed: u64, n: usize) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut ops: Vec<Op> = Vec::new();
    for _ in 0..n {
        let (a, h) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(1.3, 2.3));
        let d = v(a.cos(), a.sin(), 0.0);
        let p = at(x, y, -0.1) + d * 0.3;
        ops.push(add(
            Tube::new(
                &undead::spline(&[p, p + d * 0.25 + UP * h * 0.6, p + d * 0.85 + UP * h], 4),
                &linspace(0.42, cfg.r_feature(0.2), 9).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2667;
    let mut st = State::default();
    let (rr, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 30.0), cfg.vox(0.107));
    legs(cfg, &mut f);
    let flap = Func(
        {
            let cfg = *cfg;
            move |p: V3| {
                (0.8 * ((p[0] - 0.3).abs() - 1.0 * ((H + 10.2 - p[2]) / 3.4).clamp(0.0, 1.0)))
                    .max((p[1] + cfg.pick(1.3, 2.3)).max(p[2] - H - 10.2))
            }
        },
        at(-1.6, -6.0, 5.5),
        at(2.2, -1.0, 10.4),
    );
    f.add(Diff(Coat::new(cfg, 0.0, 0.7), flap, cfg.pick(0.25, 0.9)), 0.05);
    arms(&mut st, &mut f);
    dress(cfg, &mut f)?;
    head(cfg, &mut st, &mut f)?;
    spade(cfg, &mut st, &mut f);
    lantern(cfg, &mut st, &mut f);
    let noise = Noise3::new(1.0, seed);
    f.map(|p, d| {
        let band = d.abs() < 0.35;
        let w = (H + 20.5 - p[2]).clamp(0.0, 1.0) * f64::from(p[0].hypot(p[1]) < 5.8);
        if band { d + cfg.pick(0.05, 0.025) * w * noise.at(p) } else { d }
    });
    f.map(|p, d| d.max(H - 0.6 - p[2]));
    let m = f.to_solid()?;
    let (stone, perch) = headstone_ops(cfg);
    let mut gops = {
        let mut all: Vec<Op> = mound_ops(seed);
        all.extend(stone);
        all.extend(raven_ops(cfg, perch));
        all
    };
    gops.extend(parts::small_skull(cfg, at(2.6, -8.4, 0.95), 20.0, -8.0, 0.0, 0.62, false, None));
    gops.extend(parts::bone_ops(cfg, at(5.3, -8.0, 0.35), at(8.0, -5.4, 0.45), 0.42, 0.72));
    gops.extend({
        let mut all: Vec<Op> = grass_ops(cfg, 8.6, 5.4, 1, 6);
        all.extend(grass_ops(cfg, 1.2, 8.7, 2, 6));
        all.extend(grass_ops(cfg, -7.2, 5.6, 3, 6));
        all
    });
    let mut ground = Field::from_ops(&gops, cfg.vox(0.085), 0.6);
    ground.map(|p, d| d.max(H - 0.6 - p[2]));
    ground.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2)));
    let base = textured_base(DIAM, Style::Earth, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
