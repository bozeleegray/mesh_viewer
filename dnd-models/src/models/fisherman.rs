//! Fisherman, Medium NPC, 25 mm base: a weathered old fisherman standing on a harbour dock, his right hand on
//! a boat hook planted beside him, his left holding up the morning's catch by the gills, a clay pipe in the
//! corner of his mouth.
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
use crate::kits::prims::Diff;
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
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
/// plank tops above the base top
const DECK: f64 = 0.35;
const SMOCK: [[f64; 5]; 8] = [
    [6.6, 4.45, 3.8, 0.1, 0.55],
    [9.5, 3.95, 3.35, 0.05, 0.45],
    [12.6, 3.3, 2.75, 0.0, 0.4],
    [14.5, 3.5, 2.9, 0.0, 0.35],
    [17.5, 3.9, 3.15, 0.0, 0.25],
    [19.5, 3.75, 3.0, 0.0, 0.05],
    [21.2, 2.75, 2.4, 0.1, -0.3],
    [22.4, 1.8, 1.8, 0.12, -0.7],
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

/// Solid oilskin coat; `grow` offsets the surface (the belt is cut from a grown copy).
struct Smock {
    g: f64,
    ph: u64,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Smock {
    fn new(cfg: &Cfg, grow: f64, seed: u64) -> Smock {
        let g_ = grow;
        let ph_ = seed;
        let f_ = (1..5)
            .map(|i| Pchip::new(SMOCK.iter().map(|r| r[0]).collect::<Vec<_>>(), SMOCK.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Smock { g: g_, ph: ph_, f: f_, lo: at(-5.9, -5.0, 5.9), hi: at(5.9, 6.0, 22.8), cfg: *cfg }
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
        let low = ((12.6 - z) / 6.0).clamp(0.0, 1.0);
        let t = th + 0.1 * (2.0 * th + 0.4).sin();
        let w = (7.0 * t + self.ph as f64).sin() + 0.35 * (11.0 * t + 1.7).sin(); // broad, stiff oilskin folds
        let rc = rc + 0.34 * low.powf(0.7) * (if w > 0.0 { w } else { 0.8 * w });
        let rc = rc + self.cfg.pick(0.3, 0.0) * ((th + 0.08) / 0.08).clamp(0.0, 1.0) * (1.0 - (th - 0.2) / 0.7).clamp(0.0, 1.0); // lapped front
        let zb = SMOCK[0][0] + (0.15 * (3.0 * th + 0.5).sin() + 0.08 * (7.0 * th).sin()) * (r / 2.5 - 0.4).clamp(0.0, 1.0);
        let rc = rc + self.cfg.pick(0.14, 0.08) * ((zb + 0.7 - z) / 0.1).clamp(0.0, 1.0); // turned hem
        let side = 0.85 * (r - rc - self.g);
        let ends = (zb + H - p[2]).max(p[2] - H - SMOCK[SMOCK.len() - 1][0]);
        let k: f64 = 0.25;
        let h = (0.5 + 0.5 * (side - ends) / k).clamp(0.0, 1.0);
        ends * (1.0 - h) + side * h + k * h * (1.0 - h)
    }
}

fn axis_at(z: f64) -> V3 {
    at(
        interp(z, &SMOCK.iter().map(|r| r[0]).collect::<Vec<_>>(), &SMOCK.iter().map(|r| r[3]).collect::<Vec<_>>()),
        interp(z, &SMOCK.iter().map(|r| r[0]).collect::<Vec<_>>(), &SMOCK.iter().map(|r| r[4]).collect::<Vec<_>>()),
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

/// Breeches into thigh-high sea boots with rolled tops; he stands with his feet apart.
fn legs(cfg: &Cfg, f: &mut Field) {
    for (sx, hip, knee, ankle, yaw) in [
        (-1.0, at(-1.75, 0.6, 11.5), at(-2.3, -0.3, 7.0), at(-2.4, 0.3, 2.0), -14.0),
        (1.0, at(1.75, 0.6, 11.5), at(2.35, -0.6, 7.0), at(2.6, -0.4, 2.0), 16.0),
    ] {
        f.add(Union(vec![Box::new(Cone(hip, knee, 2.1, 1.65)), Box::new(Cone(knee, ankle + UP * 3.0, 1.65, 1.45))], 0.4), 0.2);
        let g = DECK - 0.05;
        let l = Local { c: v(ankle[0], ankle[1], H + g), r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(
            Union(
                vec![
                    Box::new(l.cone(v(0.0, 0.1, 1.3), v(0.0, 0.15, 5.6), 1.2, 1.5)),
                    Box::new(l.ball(v(0.0, -1.1, 0.95), v(1.12, 1.85, 0.95))),
                    Box::new(l.ball(v(0.0, -2.2, 0.8), v(1.05, 1.05, 0.78))),
                ],
                0.45,
            ),
            0.05,
        );
        f.add(l.cuboid(v(0.0, -1.15, 0.25), v(1.15, 2.15, 0.3), 0.28, M3::ID), 0.05); // sole
        f.add(l.cuboid(v(0.0, 0.95, 0.35), v(0.95, 0.55, 0.4), 0.2, M3::ID), 0.05); // heel
        let top = Local { c: l.p(v(0.0, 0.15, 0.0)), r: l.r * rot(-4.0 * sx, 3.0, 0.0), s: 1.0 };
        f.add(top.cone(v(0.0, 0.0, 5.4), v(0.0, 0.0, 6.5), 1.85, 1.95), 0.05); // rolled boot top
        f.add(Ring(top.p(v(0.0, 0.0, 6.5)), top.r.0[2].unit(), 1.85, cfg.pick(0.34, 0.42)), 0.05);
        for z in (if cfg.fdm { vec![] } else { vec![1.9, 2.6, 3.4] }).into_iter() {
            f.sub(l.cone(v(-1.4, -0.7 + 0.25 * (z - 1.9), z), v(1.4, -0.7 + 0.25 * (z - 1.9), z + 0.1), 0.12, 0.12), 0.12); // rubber creases
        }
    }
}

fn arms(st: &mut State, f: &mut Field) {
    for (sx, s, hand, pole) in [
        (-1.0, at(-3.6, 0.1, 19.4), at(-6.3, -3.5, 16.6), v(-0.6, 1.0, -0.6)),
        (1.0, at(3.6, 0.1, 19.4), at(6.3, -5.0, 18.6), v(0.8, 0.3, -1.0)),
    ] {
        let (e, w) = place::two_bone(s, hand, 5.0, 4.9, pole);
        let d = (w - e).unit();
        let w = w - d * 1.05;
        st.arms[sx] = (s, e, w, hand);
        let cuff = e + d * 2.0;
        f.add(
            Union(
                vec![
                    Box::new(Cone(s, e, 1.7, 1.2)),
                    Box::new(Cone(e, cuff, 1.2, 1.35)),
                    Box::new(Cone(e - UP * 0.35 + d * 0.5, cuff - UP * 0.3, 1.05, 1.2)),
                ],
                0.5,
            ),
            0.4,
        );
        let inn = ((s - e).unit() + d).unit();
        let u = d.cross(inn).unit();
        for (ax, t, r) in [(d, 0.7, 0.3), ((s - e).unit(), 0.7, 0.32), ((s - e).unit(), 1.6, 0.26)] {
            // stiff elbow creases
            let m = (inn - ax * inn.dot(ax)).unit();
            let aa = linspace(-1.4, 1.4, 11).collect::<Vec<_>>();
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
        f.add(Cone(cuff - d * 0.4, cuff + d * 0.2, 1.65, 1.75), 0.05); // turned-back cuff
        f.add(Cone(e + d * 1.5, w, 1.0, 0.7), 0.06); // bare, weathered forearm
        f.add(Cone(w, hand - d * 0.4, 0.7, 0.74), 0.15);
    }
}

/// Toggles, belt, gutting knife and the slung coil of line.
fn dress(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for z in [19.0, 17.1, 15.2, 10.9, 9.2] {
        let (q, n) = on_coat(f, z, 3.0)?;
        let l = tangent_frame(q + n * 0.08, n);
        f.add(l.cone(v(-0.55, 0.0, 0.0), v(0.55, 0.0, 0.0), cfg.pick(0.44, 0.5), cfg.pick(0.44, 0.5)), 0.04); // wooden toggle
    }
    let shell = Smock::new(cfg, cfg.pick(0.42, 0.52), 1.3 as u64);
    f.add(
        Func(|p: V3| shell.at(p).max((p[2] - H - 12.7 + 0.04 * p[0]).abs() - 0.6), at(-5.0, -4.0, 11.5), at(5.0, 5.0, 14.0)),
        0.05,
    );
    let (q, n) = on_coat(f, 12.7, 0.0)?;
    let l = tangent_frame(q, n.zip(v(1.0, 1.0, 0.0), |a, b| a * b));
    f.add(
        Diff(
            l.cuboid(v(0.0, 0.05, 0.0), v(0.95, 0.32, 0.9), 0.15, M3::ID),
            l.cuboid(v(0.0, 0.5, 0.0), v(0.55, cfg.pick(0.4, 0.25), 0.48), 0.08, M3::ID),
            0.03,
        ),
        0.04,
    );
    // gutting knife: a leather sheath at the right hip, a wooden handle with a brass bolster
    let (mut q, n) = on_coat(f, 11.6, -70.0)?;
    let n = n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let l = tangent_frame(q + n * 0.25, n);
    let k = Local { c: l.p(v(0.0, 0.2, 0.0)), r: l.r * rot(0.0, -18.0, 0.0), s: 1.0 };
    f.add(
        Union(
            vec![
                Box::new(k.cuboid(v(0.0, 0.0, -1.6), v(0.62, cfg.pick(0.42, 0.5), 1.7), 0.3, M3::ID)),
                Box::new(k.cone(v(0.0, 0.0, -3.3), v(0.0, 0.0, -3.8), 0.45, 0.2)),
            ],
            0.3,
        ),
        0.08,
    );
    f.add(k.cone(v(0.0, 0.0, 0.1), v(0.0, 0.0, 0.45), 0.6, 0.6), 0.04); // bolster
    f.add(k.cone(v(0.0, 0.0, 0.45), v(0.0, 0.0, 2.3), 0.5, 0.55), 0.04); // handle
    if !cfg.fdm {
        for z in [-0.6, -2.2] {
            f.sub(k.cone(v(-0.7, -0.52, z), v(0.7, -0.52, z), 0.1, 0.1), 0.03); // sheath stitching welts
        }
    }
    // coil of line: two turns in a tilted plane, right shoulder to left hip, laid on the coat
    let c = at(0.1, 0.25, 16.2);
    let nrm = v(0.8, 0.0, 0.62).unit();
    let e1 = nrm.cross(v(0.0, 1.0, 0.0)).unit();
    let e2 = nrm.cross(e1);
    let mut snap = f.like();
    snap.d = f.d.clone();
    for off in [-0.5, 0.55] {
        let mut loop_: Vec<f64> = Vec::new();
        for a in (0..60).map(|i| (2.0 * PI) * i as f64 / 60.0) {
            q = snap.surface_point(c + nrm * off, e1 * a.cos() + e2 * a.sin(), 10.0).ok_or("no surface here")?;
            loop_.push((q - c - nrm * off).len());
        }
        let r = loop_.clone();
        let known = { let mut q: Vec<f64> = r.iter().copied().filter(|a| !a.is_nan()).collect(); q.sort_by(f64::total_cmp); q };
        let mid = 0.5 * (known[(known.len() - 1) / 2] + known[known.len() / 2]);
        let r: Vec<f64> = r.iter().map(|a| if a.is_nan() { mid } else { *a }).collect();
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
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let hs: f64 = 1.06;
    let c = at(0.25, -1.3, 24.1);
    let rr = rot(-6.0, 0.0, 18.0); // chin a little up, turned toward the catch
    let j = Joints { hs: hs, head: c, rh: rr, ..Joints::default() };
    let l = Local { c, r: rr, s: hs };
    f.add(Cone(at(0.1, -0.4, 20.5), l.p(v(0.0, 0.4, -1.2)), 1.75, 1.5), 0.4); // neck
    let (body, det) = bandit::head_ops(cfg, &j, false, false, 1.0, 1.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.ball(v(0.0, -2.68, -0.8), v(0.32, 0.3, 0.3)), 0.12); // broad nose tip
    // beard: a close, full sailor's beard from ear to ear, under the jaw
    f.add(
        Union(
            {
                let mut all: Vec<Box<dyn Prim>> = vec![
                    Box::new(l.ball(v(0.0, -1.4, -2.15), v(1.5, 0.95, 0.75))),
                    Box::new(l.ball(v(0.0, -1.55, -2.7), v(1.05, 0.75, 0.75))),
                ];
                all.extend(
                    [-1.0, 1.0]
                        .into_iter()
                        .map(|sx| Box::new(l.ball(v(sx * 1.42, -0.6, -1.4), v(0.42, 0.75, 0.95))) as Box<dyn Prim>)
                        .collect::<Vec<_>>(),
                );
                all
            },
            0.45,
        ),
        0.12,
    );
    let mut rng = Rng::new(11);
    for (row, (z0, n, ln)) in [(-1.75, 9, 0.95), (-2.3, 8, 1.0), (-2.75, 5, 0.9)].into_iter().enumerate() {
        for a in linspace(-1.0, 1.0, n).map(|t| t * (72.0 - 14.0 * row as f64)) {
            let t = a.to_radians();
            let r = if row < 2 { 1.0 } else { 0.8 };
            let p = v(1.5 * r * t.sin(), -0.85 - 1.4 * r * t.cos(), z0 + 0.35 * t.sin().abs());
            if row == 0 && a.abs() < 22.0 {
                continue; // the mouth stays clear
            }
            let tip = p + v(-0.2 * t.sin() + rng.uniform(-0.12, 0.12), 0.2, -ln * rng.uniform(0.85, 1.1));
            f.add(
                Tube::new(
                    &undead::spline(&[l.p(p), l.p((p + tip) / 2.0 + v(0.08 * (3.0 * a).sin(), -0.12, 0.0)), l.p(tip)], 4),
                    &linspace(cfg.r_feature(0.36), cfg.r_feature(0.18), 9).collect::<Vec<_>>(),
                    false,
                ),
                cfg.pick(0.06, 0.25),
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // moustache and brows
        let qq =
            undead::spline(&[l.p(v(sx * 0.1, -2.55, -1.12)), l.p(v(sx * 0.6, -2.5, -1.28)), l.p(v(sx * 1.0, -2.2, -1.7))], 5);
        f.add(Tube::new(&qq, &linspace(0.3, cfg.r_feature(0.2), qq.len()).collect::<Vec<_>>(), false), 0.06);
        let qq =
            undead::spline(&[l.p(v(sx * 0.25, -2.32, 0.42)), l.p(v(sx * 0.7, -2.25, 0.58)), l.p(v(sx * 1.2, -1.85, 0.4))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.26), cfg.r_feature(0.2), qq.len()).collect::<Vec<_>>(), false), 0.08);
    }
    if cfg.fdm {
        // one mass behind the locks
        f.add(l.ball(v(0.0, 0.75, -0.6), v(1.95, 1.9, 1.9)), 0.3);
    }
    // clay pipe from the left corner of the mouth: a short stem and a bowl turned up
    let m0 = l.p(v(0.42, -2.3, -1.45));
    let m1 = l.p(v(1.05, -3.6, -1.85));
    f.add(Cone(m0, m1, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.05);
    let bowl = Local { c: m1, r: rr * rot(-8.0, 0.0, 0.0), s: hs };
    f.add(
        Union(
            vec![
                Box::new(bowl.cone(v(0.0, -0.1, -0.15), v(0.0, -0.25, 0.95), 0.45, 0.62)),
                Box::new(bowl.sphere(v(0.0, -0.05, -0.1), 0.45)),
            ],
            0.2,
        ),
        0.1,
    );
    if !cfg.fdm {
        // the bowl's wall would fall below the FDM minimum
        f.sub(bowl.cone(v(0.0, -0.25, 0.55), v(0.0, -0.25, 1.2), 0.24, 0.24), 0.05);
    }
    for a in linspace(-110.0, 110.0, 11) {
        // short grey hair below the hat, sides and back
        let t = a.to_radians();
        let d = v(t.sin(), t.cos(), 0.0);
        let p = v(0.0, 0.3, 0.6) + d.zip(v(1.75, 2.05, 0.0), |a, b| a * b);
        let e = p + d * 0.2 + v(rng.uniform(-0.15, 0.15), 0.1, -cfg.pick(1.8, 1.5) - rng.uniform(0.0, 0.4));
        f.add(
            Tube::new(
                &undead::spline(&[l.p(p), l.p((p + e) / 2.0 + d * 0.2), l.p(e)], 4),
                &linspace(0.0, 1.0, 9).map(|w| interp(w, &[0.0, 0.5, 1.0], &[0.5, 0.46, cfg.r_feature(0.2)])).collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.1, 0.35),
        );
    }
    // knitted scarf: two thick rolls round the neck, ribbed on resin
    for (z, r, t, tilt) in [(21.3, 2.05, 0.72, 0.28), (22.0, 1.78, 0.62, 0.18)] {
        let cc = at(0.15, -0.45 - (z - 21.3) * 0.3, z);
        let aa = linspace(0.0, 2.0 * PI, 48).collect::<Vec<_>>();
        let pts = aa.iter().copied().map(|a| cc + v(1.12 * r * a.sin(), -r * a.cos(), -tilt * r * a.cos())).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &pts,
                &aa.iter().copied().map(|w| t * (1.0 + cfg.pick(0.0, 0.08) * (16.0 * w).sin())).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
    sou_wester(cfg, st, f, l, rr);
}

/// Round crown; the brim short and turned up at the front, long and sloping down over the neck.
fn sou_wester(cfg: &Cfg, st: &mut State, f: &mut Field, l: Local, rr: M3) {
    let m = rr * rot(4.0, 0.0, 0.0);
    let c = l.p(v(0.0, 0.3, 1.05));
    let t = cfg.pick(0.5, 0.76);
    let brim = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| m.0[i][0] * dx + m.0[i][1] * dy + m.0[i][2] * dz);
        let (r, th) = ((x * x + y * y).sqrt(), x.atan2(-y));
        let back = 0.5 - 0.5 * th.cos(); // 0 at the front, 1 at the back
        let ro = 3.2 + 1.9 * back.powf(1.5) + 0.1 * (5.0 * th + 1.0).sin();
        let g = ((r - 2.2) / 2.6).clamp(0.0, 1.3);
        let lift = g * (0.55 * (1.0 - back).powi(2) - 2.1 * back.powf(1.3)) + 0.12 * g * (3.0 * th + 0.7).sin();
        let (q, ay) = (r - (ro - t), (z - lift).abs());
        0.8 * ((q.max(0.0).powi(2) + ay.powi(2)).sqrt() - t)
    };
    f.add(Func(brim, c - V3::splat(6.0), c + V3::splat(6.0)), 0.12);
    let k = Local { c, r: m, s: 1.0 };
    let crown = Union(
        vec![
            Box::new(k.cone(v(0.0, 0.05, 0.0), v(0.0, 0.15, 1.2), 2.4, 2.25)),
            Box::new(k.ball(v(0.0, 0.2, 1.3), v(2.2, 2.35, 1.35))),
        ],
        0.6,
    );
    f.add(crown, 0.1);
    if !cfg.fdm {
        for a in [0.0_f64, 90.0, 180.0, 270.0] {
            // crown panel seams
            let s = a.to_radians();
            let arc = linspace(0.05, 1.15, 7)
                .map(|u| k.p(v(2.15 * s.sin() * u.cos(), 0.2 + 2.3 * s.cos() * u.cos(), 1.3 + 1.3 * u.sin())))
                .collect::<Vec<_>>();
            f.sub(Tube::new(&arc, &vec![0.1; arc.len()], false), 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        // chin tie from the brim to under the jaw
        let qq =
            undead::spline(&[k.p(v(sx * 2.25, -0.2, -0.1)), l.p(v(sx * 1.85, -0.7, -1.6)), l.p(v(sx * 1.2, -1.2, -2.55))], 5);
        f.add(Tube::new(&qq, &vec![cfg.pick(0.3, 0.42); qq.len()], false), 0.08);
    }
    st.crown = k.p(v(0.0, 0.2, 2.65))[2] - H;
}

fn boat_hook(cfg: &Cfg, st: &mut State, f: &mut Field) -> V3 {
    let (_s, _e, w, hand) = st.arms[-1.0];
    let foot = at(-7.1, -2.6, DECK);
    let ax = (hand - foot).unit();
    let top = hand + ax * 8.6;
    let r = cfg.r_haft(0.5);
    f.add(Cone(foot, top, r * 1.08, r), 0.03);
    f.add(Cone(foot, foot + ax * 0.9, r + 0.22, r + 0.18), 0.05); // iron ferrule
    let fwd = (v(0.1, -1.0, 0.0) - ax * v(0.1, -1.0, 0.0).dot(ax)).unit();
    f.add(Cone(top - ax * 1.6, top + ax * 0.2, r + 0.18, r + 0.12), 0.06); // socket
    for t in [-1.6, -0.9] {
        f.add(Ring(top + ax * t, ax.unit(), r + 0.2, 0.18), 0.03);
    }
    let rs = cfg.pick(0.45, 0.58);
    f.add(Cone(top, top + ax * 2.4, rs, rf_tip(cfg)), 0.05); // spike
    let hook = undead::spline(
        &[
            top - ax * 0.6,
            top - ax * 0.1 + fwd * 1.0,
            top + ax * 0.9 + fwd * 1.55,
            top + ax * 1.7 + fwd * 1.0,
            top + ax * 1.55 + fwd * 0.45,
        ],
        6,
    );
    f.add(Tube::new(&hook, &linspace(rs, rf_tip(cfg), hook.len()).collect::<Vec<_>>(), false), 0.05);
    f.apply_ops(&human::grip_ops(cfg, hand, ax, (w - hand - ax * (w - hand).dot(ax)).unit(), r, 1.12, 1.0, 245.0, true));
    top + ax * 2.4
}

fn rf_tip(cfg: &Cfg) -> f64 {
    cfg.pick(0.42, 0.55)
}

/// A fish hung by the gills: the body falls along `down`, its flank faces `side`.
fn fish_ops(cfg: &Cfg, head_pt: V3, down: V3, side: V3, _length: f64, s: f64) -> Vec<Op> {
    let u = down.cross(side).unit(); // dorsal direction
    let b = M3([side.unit(), u, down.unit()]);
    let l = Local { c: head_pt, r: b, s };
    let tk = cfg.pick(0.58, 0.66); // half thickness of the flank
    let sections = vec![
        v(0.0, 0.45, 0.32),
        v(0.8, 0.95, 0.5),
        v(2.0, 1.2, tk),
        v(3.4, 1.1, tk),
        v(4.8, 0.75, tk * 0.85),
        v(5.9, 0.42, tk * 0.65),
    ];
    let mut ops: Vec<Op> = Vec::new();
    for (V3([z0, h0, w0]), V3([z1, h1, w1])) in sections.iter().copied().zip(sections[1..].iter().copied()) {
        ops.push(add(
            l.ball(v(0.0, 0.05, (z0 + z1) / 2.0), v(w0.max(w1), h0.max(h1), (z1 - z0) * 0.75)),
            if !ops.is_empty() { 0.35 } else { 0.0 },
        ));
    }
    ops.push(add(l.ball(v(0.0, 0.0, 0.25), v(0.42, 0.58, 0.55)), 0.3)); // snout
    let thin = cfg.pick(0.42, 0.5);
    for sg in [-1.0, 1.0] {
        ops.push(add(l.cuboid(v(0.0, sg * 0.55, 6.85), v(thin, 0.45, 1.05), 0.15, rot(sg * 28.0, 0.0, 0.0)), 0.18)); // tail lobes
        ops.push(add(l.sphere(v(sg * 0.42, 0.28, 0.75), 0.17), 0.03)); // eye
        ops.push(add(l.cuboid(v(sg * 0.48, -0.35, 2.0), v(thin * 0.7, 0.32, 0.6), 0.12, rot(-30.0, 0.0, sg * 10.0)), 0.12)); // pectoral fin
    }
    ops.push(add(l.cuboid(v(0.0, 1.15, 3.1), v(thin, 0.4, 1.35), 0.15, rot(-12.0, 0.0, 0.0)), 0.2)); // dorsal fin
    ops.push(add(l.cuboid(v(0.0, -1.0, 4.3), v(thin, 0.32, 0.8), 0.15, rot(12.0, 0.0, 0.0)), 0.2)); // anal fin
    ops.push(sub(l.cone(v(0.0, -0.45, 0.05), v(0.0, -0.2, 0.0), 0.16, 0.16), 0.03)); // gaping mouth
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            let gill =
                undead::spline(&[l.p(v(sg * 0.55, 0.65, 1.0)), l.p(v(sg * 0.68, 0.0, 1.35)), l.p(v(sg * 0.55, -0.65, 1.05))], 4);
            ops.push(sub(Tube::new(&gill, &vec![0.09; gill.len()], false), 0.03)); // gill cover
            let lat = linspace(1.6, 5.6, 9)
                .map(|z| l.p(v(sg * (0.95 * tk + 0.12 * (1.0 - (z - 3.4).abs() / 3.0)), 0.2 - 0.04 * z, z)))
                .collect::<Vec<_>>();
            ops.push(sub(Tube::new(&lat, &vec![0.07; lat.len()], false), 0.02)); // lateral line
            for z in common::arange(1.9, 5.4, 0.55) {
                // scale rows
                for yy in [-0.45, 0.65] {
                    ops.push(sub(l.ball(v(sg * 0.95 * tk + sg * 0.12, yy, z), v(0.1, 0.32, 0.08)), 0.02));
                }
            }
        }
    }
    ops
}

fn catch(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (_s, _e, w, hand) = st.arms[1.0];
    let d = (hand - w).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let side = UP.cross(d).unit();
    let down = v(0.05, -0.12, -1.0).unit();
    f.apply_ops(&fish_ops(cfg, hand + UP * 0.9 - d * 0.1, down, d, 7.6, 1.22));
    f.apply_ops(&human::grip_ops(cfg, hand, side, (UP * 0.6 - d * 0.8).unit(), cfg.r_haft(0.5), 1.12, 1.0, 245.0, true));
}

/// Planks running across the base, with grain, gaps, nail heads and a few worn knots.
fn dock_ops(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let (w, gap) = (3.9, 0.45);
    let mut ops: Vec<Op> = Vec::new();
    for (_i, y) in common::arange(-12.5, 12.6, w + gap).enumerate() {
        let tilt = rng.uniform(-1.2, 1.2);
        let l = Local { c: at(rng.uniform(-0.8, 0.8), y, DECK - 0.55), r: rot(tilt * 0.4, rng.uniform(-0.6, 0.6), 0.0), s: 1.0 };
        ops.push(add(l.cuboid(v(0.0, 0.0, 0.0), v(r_top + 2.0, w / 2.0, 0.55), 0.18, M3::ID), 0.0));
        if cfg.fdm {
            continue;
        }
        for k2 in 0..4 {
            // grain
            let yy = rng.uniform(-w / 2.0 + 0.5, w / 2.0 - 0.5);
            let x0 = rng.uniform(-13.0, 0.0);
            let pts = linspace(x0, x0 + rng.uniform(7.0, 14.0), 8)
                .map(|x| l.p(v(x, yy + 0.15 * (0.5 * x + k2 as f64).sin(), 0.55)))
                .collect::<Vec<_>>();
            ops.push(sub(Tube::new(&pts, &vec![0.09; pts.len()], false), 0.02));
        }
        if rng.unit() < 0.6 {
            ops.push(sub(l.ball(v(rng.uniform(-8.0, 8.0), rng.uniform(-1.0, 1.0), 0.6), v(0.6, 0.4, 0.18)), 0.1)); // worn knot
        }
    }
    for x in [-9.6, 9.6] {
        // a joist line of nails under each plank end
        for y in common::arange(-12.5, 12.6, w + gap) {
            if x * x + y * y < (r_top - 0.8).powi(2) {
                for dy in [-1.1, 1.1] {
                    ops.push(add(Ellipsoid(at(x, y + dy, DECK), v(0.34, 0.34, cfg.pick(0.2, 0.14)), M3::ID), 0.04));
                }
            }
        }
    }
    ops
}

/// A squat mooring bollard at the back right, a mooring rope wrapped round it and laid across the planks.
fn bollard_ops(cfg: &Cfg) -> (Vec<Op>, V3) {
    let c = at(-6.6, 6.4, DECK);
    let mut ops = vec![
        add(Cone(c - UP * 0.3, c + UP * 4.2, 1.85, 1.6), 0.0),
        add(Cone(c + UP * 4.2, c + UP * 4.8, 2.15, 2.15), 0.2),
        add(Ellipsoid(c + UP * 4.9, v(2.1, 2.1, 0.6), M3::ID), 0.2),
        add(Cone(c - UP * 0.1, c + UP * 0.6, 2.35, 2.1), 0.2),
    ]; // cast foot plate
    for a in (0..360).step_by(90) {
        let t = (a as f64 + 45.0).to_radians();
        ops.push(add(Ellipsoid(c + v(2.25 * t.cos(), 2.25 * t.sin(), 0.55), v(0.3, 0.3, 0.2), M3::ID), 0.04)); // bolt heads
    }
    let rr = cfg.pick(0.4, 0.45);
    for z in [2.0, 2.75] {
        // two wraps, then the line runs off across the deck
        let pts =
            linspace(0.0, 2.0 * PI, 40).map(|a| c + v(2.0 * a.cos(), 2.0 * a.sin(), z + 0.25 * a.sin())).collect::<Vec<_>>();
        ops.push(add(Tube::new(&pts, &vec![rr; pts.len()], false), 0.08));
        ops.extend(parts::rope(&pts, rr + 0.04));
    }
    let run =
        undead::spline(&[c + v(1.6, -1.2, 1.8), c + v(3.4, -2.6, 0.6), at(-2.0, 3.2, DECK + 0.32), at(1.5, 5.0, DECK + 0.32)], 6);
    ops.push(add(Tube::new(&run, &vec![rr; run.len()], false), 0.1));
    ops.extend(parts::rope(&run, rr + 0.04));
    (ops, c + UP * 5.45)
}

/// A flat coil of line on the planks: a spiral of four turns, the end leading off.
fn line_coil_ops(cfg: &Cfg, center: V3, _seed: u64) -> Vec<Op> {
    let rr = cfg.pick(0.38, 0.45);
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(0.0, 4.0 * 2.0 * PI, 160) {
        let r = 0.9 + 0.95 * rr * 2.0 * a / (2.0 * PI);
        pts.push(center + v(r * a.cos(), r * a.sin(), rr * 0.9));
    }
    pts.push(pts[pts.len() - 1] + v(1.0, -1.2, 0.0));
    let ops = vec![add(Tube::new(&pts, &vec![rr; pts.len()], false), 0.06)];
    {
        let mut all: Vec<Op> = ops;
        all.extend(parts::rope(&pts, rr + 0.03));
        all
    }
}

/// Herring gull on the bollard, head turned toward the catch.
fn gull_ops(cfg: &Cfg, foot: V3) -> Vec<Op> {
    let l = Local { c: foot, r: rot(0.0, 0.0, -128.0), s: 1.3 };
    let mut ops = vec![
        add(l.ell(v(0.0, 0.2, 1.5), v(0.95, 1.65, 0.95), rot(-14.0, 0.0, 0.0)), 0.0),
        add(l.ball(v(0.0, -1.05, 2.65), v(0.62, 0.72, 0.65)), 0.4),
        add(Cone(l.p(v(0.0, -1.55, 2.6)), l.p(v(0.0, -2.55, 2.45)), 0.3, cfg.r_feature(0.16)), 0.08),
        add(l.sphere(v(0.0, -2.45, 2.35), cfg.pick(0.17, 0.26)), 0.05),
        add(l.cuboid(v(0.0, 2.05, 1.15), v(0.5, 0.9, cfg.pick(0.3, 0.42)), cfg.pick(0.15, 0.2), rot(-12.0, 0.0, 0.0)), 0.15),
    ]; // hooked bill tip / gonys
    for s in [-1.0, 1.0] {
        ops.push(add(
            l.ell(v(s * 0.78, 0.55, 1.6), v(cfg.pick(0.32, 0.44), 1.85, 0.7), rot(-10.0, 0.0, s * 4.0)),
            cfg.pick(0.05, 0.3),
        ));
        ops.push(add(l.sphere(v(s * 0.5, -1.25, 2.85), 0.15), 0.03));
        ops.push(add(
            Cone(l.p(v(s * 0.4, 0.05, 0.9)), l.p(v(s * 0.42, -0.1, -0.05)), cfg.pick(0.3, 0.4), cfg.pick(0.3, 0.4)),
            0.1,
        ));
        ops.push(add(l.cuboid(v(s * 0.42, -0.45, 0.06), v(0.4, 0.55, 0.12), 0.1, M3::ID), 0.05)); // webbed foot
        if !cfg.fdm {
            for k2 in 0..3 {
                ops.push(sub(
                    Cone(
                        l.p(v(s * 1.1, 0.0 + 0.5 * k2 as f64, 1.85 - 0.1 * k2 as f64)),
                        l.p(v(s * 1.0, 1.0 + 0.5 * k2 as f64, 1.3 - 0.1 * k2 as f64)),
                        0.08,
                        0.08,
                    ),
                    0.03,
                )); // wing feather edges
            }
        }
    }
    ops
}

/// A lidded wicker creel set down on the planks, two tails sticking out from under the lid.
fn creel_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let l = Local { c, r: rot(0.0, 0.0, 25.0), s: 1.0 };
    let t = cfg.pick(0.4, 0.5);
    let mut ops = vec![add(l.cuboid(v(0.0, 0.0, 1.75), v(2.2, 1.45, 1.75), 0.6, M3::ID), 0.0)];
    ops.push(add(l.cuboid(v(0.0, -0.05, 3.65), v(2.35, 1.6, cfg.pick(0.34, 0.5)), 0.25, rot(6.0, 0.0, 0.0)), 0.08)); // lid, propped up a little
    if !cfg.fdm {
        for z in common::arange(0.45, 3.3, 0.42) {
            // weave courses
            for sy in [-1.0, 1.0] {
                ops.push(sub(l.cone(v(-2.3, sy * 1.47, z), v(2.3, sy * 1.47, z), 0.09, 0.09), 0.02));
            }
            for sx in [-1.0, 1.0] {
                ops.push(sub(l.cone(v(sx * 2.22, -1.5, z), v(sx * 2.22, 1.5, z), 0.09, 0.09), 0.02));
            }
        }
        for x in common::arange(-1.8, 1.9, 0.6) {
            // stakes
            for sy in [-1.0, 1.0] {
                ops.push(add(l.cone(v(x, sy * 1.43, 0.2), v(x, sy * 1.43, 3.3), 0.12, 0.12), 0.02));
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // strap lugs and the shoulder strap lying over the lid
        ops.push(add(l.cuboid(v(sx * 2.2, 0.0, 2.6), v(0.25, 0.45, 0.45), 0.12, M3::ID), 0.05));
    }
    let strap =
        undead::spline(&[l.p(v(-2.3, 0.0, 2.6)), l.p(v(-1.5, -0.6, 4.2)), l.p(v(0.6, -1.4, 4.15)), l.p(v(2.3, 0.0, 2.6))], 6);
    ops.push(add(Tube::new(&strap, &vec![t; strap.len()], false), 0.06));
    let thin = cfg.pick(0.42, 0.52);
    for (x, a) in [(-1.0, -14.0), (0.9, 18.0)] {
        // tails under the lid
        let tt = Local { c: l.p(v(x, 1.45, 3.35)), r: l.r * rot(70.0, a, 0.0), s: 1.0 };
        ops.push(add(tt.ball(v(0.0, 0.0, 0.2), v(thin * 1.5, 0.55, 0.8)), 0.1));
        for sg in [-1.0, 1.0] {
            ops.push(add(tt.cuboid(v(0.0, sg * 0.45, 1.15), v(thin, 0.4, 0.65), 0.12, rot(sg * 25.0, 0.0, 0.0)), 0.12));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2701;
    let mut st = State::default();
    let (rr, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 33.5), cfg.vox(0.107));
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
    f.add(Diff(Smock::new(cfg, 0.0, 1.3 as u64), flap, cfg.pick(0.25, 0.9)), 0.05);
    arms(&mut st, &mut f);
    dress(cfg, &mut f)?;
    head(cfg, &mut st, &mut f);
    boat_hook(cfg, &mut st, &mut f);
    catch(cfg, &mut st, &mut f);
    let noise = Noise3::new(0.9, seed);
    f.map(|p, d| {
        let band = d.abs() < 0.35;
        let w = (H + 20.5 - p[2]).clamp(0.0, 1.0) * f64::from(p[0].hypot(p[1]) < 5.8);
        if band { d + cfg.pick(0.05, 0.02) * w * noise.at(p) } else { d }
    });
    f.map(|p, d| d.max(H - 0.6 - p[2]));
    let m = f.to_solid()?;
    let (bops, perch) = bollard_ops(cfg);
    let mut gops = {
        let mut all: Vec<Op> = dock_ops(cfg, r_top, seed);
        all.extend(bops);
        all.extend(gull_ops(cfg, perch));
        all
    };
    gops.extend(creel_ops(cfg, at(5.6, -5.9, DECK - 0.3)));
    gops.extend(line_coil_ops(cfg, at(5.4, 5.6, DECK - 0.05), seed));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.map(|p, d| d.max(H - 0.6 - p[2]));
    ground.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2)));
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
