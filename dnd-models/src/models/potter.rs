//! Potter (#1696), Medium NPC, 25 mm base: a potter raising a tall jar on her kick wheel, one bare foot keeping the flywheel turning.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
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
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::undead;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::sdf::Cone;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
/// axis of the wheel
const WX: f64 = 0.0;
/// axis of the wheel
const WY: f64 = -5.0;
/// top of the wheel head
const HEAD_Z: f64 = 7.6;
const HS: f64 = 0.98;
const HEAD_C: V3 = v(-0.3, -0.5, 22.9);
const HEAD_R: M3 = M3([
    v(0.9871088799708131, -0.12120173039057425, 0.10452846326765347),
    v(0.08621086599637984, 0.9529010744393597, 0.29077006193290933),
    v(-0.1348471196092852, -0.2780102208240629, 0.951066018450052),
]);
/// height over the wheel head, radius
const JAR: [(f64, f64); 8] =
    [(0.0, 1.75), (0.5, 1.95), (2.0, 2.45), (3.8, 2.6), (5.4, 2.25), (6.6, 1.65), (7.5, 1.45), (8.3, 1.75)];
const HIP: Pair<V3> = Pair([v(-1.5, 4.4, 10.8), v(1.5, 4.4, 10.8)]);
/// left on the floor, right on the flywheel
const ANK: Pair<V3> = Pair([v(-3.7, -2.9, 6.6), v(6.2, -0.6, 4.45)]);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    knee: Pair<V3>,
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn dir(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z)
}

/// Pot turned on a vertical axis through c: rows (z, r), throwing rings of depth `ring`, hollow from the mouth down to `deep`.
struct Turned {
    ll: Local,
    r: Vec<(f64, f64)>,
    wall: f64,
    deep: f64,
    ring: f64,
    pitch: f64,
    t: Vec<f64>,
    v: Vec<f64>,
    lo: V3,
    hi: V3,
}

impl Turned {
    fn new(c: V3, rows: &[(f64, f64)], wall: f64, deep: f64, ring: f64, pitch: f64, tilt: Option<M3>) -> Turned {
        let r = rows.to_vec();
        let ll_ = Local { c, r: tilt.unwrap_or(M3::ID), s: 1.0 };
        let r_ = r.to_vec();
        let wall_ = wall;
        let deep_ = deep;
        let ring_ = ring;
        let pitch_ = pitch;
        let t_ = linspace(r[0].0, r[r.len() - 1].0, 80).collect::<Vec<_>>();

        let curve = Pchip::new(r.iter().map(|r| r.0).collect::<Vec<_>>(), r.iter().map(|r| r.1).collect::<Vec<_>>());
        let v_ = t_.iter().map(|&z| curve.at(z)).collect::<Vec<_>>();
        let m = r[r.len() - 1].0
            .max(r.iter().map(|r| r.1).collect::<Vec<_>>().iter().copied().fold(f64::NEG_INFINITY, f64::max))
            + 0.6;
        Turned {
            ll: ll_,
            r: r_,
            wall: wall_,
            deep: deep_,
            ring: ring_,
            pitch: pitch_,
            t: t_,
            v: v_,
            lo: c - V3::splat(m),
            hi: c + V3::splat(m),
        }
    }
}

impl Prim for Turned {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let d = [p[0], p[1], p[2]].into_iter().zip(self.ll.c.0.into_iter()).into_iter().map(|(a, c)| a - c).collect::<Vec<_>>();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|k| (0..3).map(|i| self.ll.r.0[k][i] * d[i]).sum::<f64>());
        let (r, top) = (x.hypot(y), self.r[self.r.len() - 1].0);
        let rc = interp(z, &self.t, &self.v);
        let out = smax(
            0.85 * (r - rc - self.ring * (2.0 * PI * (z / self.pitch + y.atan2(x) / (2.0 * PI))).sin()),
            (-z).max(z - top),
            0.2,
        );
        let inn = (0.85 * (r - rc + self.wall)).max(top - self.deep - z);
        smax(out, -inn, 0.12)
    }
}

fn wheel(cfg: &Cfg, f: &mut Field) {
    let e = cfg.pick(0.0, 0.12);
    f.add(sculpt::disc(at(WX, WY, 1.15), at(WX, WY, 2.45), 5.0, 5.0, 0.1), 0.03); // flywheel
    f.add(Ring(at(WX, WY, 1.8), UP, 4.95, 0.3), 0.1);
    f.add(sculpt::disc(at(WX, WY, 0.0), at(WX, WY, 1.3), 1.5, 1.0, 0.1), 0.3);
    f.add(sculpt::disc(at(WX, WY, 2.3), at(WX, WY, 3.1), 1.5, 1.1, 0.1), 0.2);
    f.add(sculpt::disc(at(WX, WY, 2.4), at(WX, WY, HEAD_Z - 0.4), 0.72 + e, 0.72 + e, 0.1), 0.15);
    f.add(sculpt::disc(at(WX, WY, HEAD_Z - 1.6), at(WX, WY, HEAD_Z - 0.6), 0.9, 1.9, 0.1), 0.15);
    f.add(sculpt::disc(at(WX, WY, HEAD_Z - 0.85), at(WX, WY, HEAD_Z), 3.5, 3.5, 0.1), 0.03);
    if !cfg.fdm {
        // boards of the flywheel, held by a batten and nails
        for x in [-3.0, -1.0, 1.0, 3.0] {
            f.sub(Cone(at(WX + x, WY - 5.0, 2.5), at(WX + x, WY + 5.0, 2.5), 0.13, 0.13), 0.03);
        }
    }
    for a in common::arange(0.0, 4.0, 1.0).map(|t| t * PI / 2.0 + 0.5) {
        let o = dir(a.cos(), a.sin(), 0.0);
        f.add(Cone(at(WX, WY, 2.45) + o * 1.2, at(WX, WY, 2.45) + o * 4.5, 0.42 + e, 0.42 + e), 0.1);
        f.add(Sphere(at(WX, WY, 2.7) + o * 3.9, 0.36 + e), 0.05);
    }
    let n = Noise3::new(0.9, 4); // slip on the wheel head
    f.add(
        Displace(sculpt::disc(at(WX, WY, HEAD_Z - 0.1), at(WX, WY, HEAD_Z + 0.3), 2.8, 2.3, 0.1), |p: V3| 0.3 * n.at(p), 0.3),
        0.1,
    );
    for (a, ln) in [(-1.9_f64, 1.7), (-0.9, 1.1), (0.4, 1.9), (3.6, 1.3)] {
        let o = dir(a.cos(), a.sin(), 0.0);
        let q = at(WX, WY, HEAD_Z);
        f.add(
            Tube::new(
                &[q + o * 2.5 + UP * 0.1, q + o * 3.45, q + o * 3.6 - UP * 0.6, q + o * 3.6 - UP * ln],
                &[0.5, 0.45, 0.4, 0.5 + e],
                false,
            ),
            0.12,
        );
    }
}

fn jar(cfg: &Cfg, f: &mut Field) {
    f.add(Turned::new(at(WX, WY, HEAD_Z), &JAR, 0.75 + cfg.pick(0.0, 0.2), 2.2, 0.055, 0.95, None), 0.05);
    f.add(Ring(at(WX, WY, HEAD_Z + 8.25), UP, 1.5, cfg.pick(0.36, 0.5)), 0.08);
}

fn legs(cfg: &Cfg, st: &mut State, f: &mut Field) -> Vec<Op> {
    let mut fr: Vec<Op> = Vec::new();
    for sx in [1.0, -1.0] {
        let (k, a) = place::two_bone(HIP[sx], ANK[sx], 6.3, 7.4, v(sx * 1.1, -0.45, 1.0));
        st.knee[sx] = k;
        let (s, t) = ((a - k).unit(), (k - HIP[sx]).unit());
        let cuff = k + s * 4.0;
        f.add(
            Union(
                vec![Box::new(Cone(HIP[sx], k, 1.75, 1.42)), Box::new(Sphere(k, 1.4)), Box::new(Cone(k, cuff, 1.35, 1.35))],
                0.4,
            ),
            0.4,
        );
        for (u, r) in [(0.45, 1.55), (0.75, 1.45)] {
            // folds of the trousers
            f.sub(Ring(HIP[sx] + (k - HIP[sx]) * u, (t + dir(0.2, 0.1, 0.35)).unit(), r + 0.12, 0.2), 0.25);
        }
        for u in [1.2, 2.5] {
            f.sub(Ring(k + s * u, (s + dir(0.25 * sx, 0.3, 0.0)).unit(), 1.5, 0.2), 0.25);
        }
        f.add(Ring(cuff, s.unit(), 1.02, 0.5), 0.12);
        f.add(
            Union(
                vec![
                    Box::new(Cone(cuff, a, 0.92, 0.58)),
                    Box::new(Ellipsoid(cuff + dir(0.0, 0.25, 0.0), v(0.95, 0.95, 1.3), M3::ID)),
                ],
                0.3,
            ),
            0.1,
        );
        let toward = if sx > 0.0 { v(0.25 * sx, -1.0, 0.0) } else { v(-0.1, -1.0, 0.0) };
        let (body, det) = human::bare_foot_ops(cfg, a, toward, a[2] - 1.0, 0.92, 1.0);
        f.apply_ops(&body);
        fr.extend(det);
    }
    fr
}

fn torso(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let tt = Union(
        vec![
            Box::new(Ellipsoid(at(0.0, 4.5, 8.6), v(3.0, 2.35, 2.0), M3::ID)),
            Box::new(Ellipsoid(at(0.0, 3.9, 11.2), v(2.35, 1.85, 2.4), rot(18.0, 0.0, 0.0))),
            Box::new(Ellipsoid(at(0.0, 2.6, 14.2), v(2.7, 1.95, 2.6), rot(24.0, 0.0, 0.0))),
            Box::new(Ellipsoid(at(0.0, 1.9, 16.2), v(2.75, 1.45, 1.25), rot(20.0, 0.0, 0.0))),
        ],
        1.0,
    );
    f.add(tt, 0.5);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(at(sx * 1.15, 1.35, 14.0), v(1.15, 0.85, 1.15), M3::ID), 0.7);
    }
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(at(0.0, 3.7, 10.9), v(2.55, 2.1, 1.5), rot(12.0, 0.0, 0.0))),
                Box::new(Ellipsoid(at(0.0, 3.0, 12.6), v(2.55, 1.95, 1.7), rot(22.0, 0.0, 0.0))),
            ],
            0.6,
        ),
        0.6,
    ); // tunic bloused over the belt
    for (x, z0, z1, lean) in [(-1.5, 15.0, 10.6, 0.5), (-0.5, 14.0, 10.2, 0.1), (0.6, 14.4, 10.2, -0.2), (1.6, 15.2, 10.6, -0.5)]
    {
        // folds down the back
        let pp = {
            let mut list = Vec::new();
            for t in linspace(0.0, 1.0, 6) {
                list.push(
                    f.surface_point(at(x + lean * t, 2.6, z0 + (z1 - z0) * t), dir(0.0, 1.0, 0.0), 5.0)
                        .ok_or("no surface here")?,
                );
            }
            list
        };
        f.sub(Tube::new(&pp.iter().copied().collect::<Vec<_>>(), &vec![0.24; 6], false), 0.35);
    }
    for sx in [-1.0, 1.0] {
        // folds from the armpits to the belt
        for (t, z1) in [(0.95_f64, 11.2), (1.45, 11.6), (2.0, 11.4)] {
            let pp = {
                let mut list = Vec::new();
                for z in linspace(14.2, z1, 5) {
                    list.push(
                        f.surface_point(at(0.0, 3.0 - 0.18 * (z - 11.0), z), dir(sx * t.sin(), -t.cos(), 0.0), 5.0)
                            .ok_or("no surface here")?,
                    );
                }
                list
            };
            f.sub(Tube::new(&pp.iter().copied().collect::<Vec<_>>(), &vec![0.22; 5], false), 0.3);
        }
    }
    let c = at(0.0, 1.15, 17.2); // rolled collar
    f.add(Union(vec![Box::new(Ring(c, dir(0.0, -0.42, 1.0).unit(), 1.42, 0.42))], 0.0), 0.2);
    // skirt of the tunic over the hips and the stool
    let n = cfg.pick(0.22, 0.14);
    let skirt = move |p: V3| {
        let (x, y) = (p[0], p[1] - 4.7);
        let th = x.atan2(y);
        let r = (x / 1.08).hypot(y);
        let z = p[2] - H;
        let rc =
            2.55 + 0.17 * (9.6 - z).clamp(0.0, 9.0) + n * (9.0 * th + (3.0 * th).sin()).cos() * ((9.5 - z) / 2.0).clamp(0.0, 1.0);
        smax(0.85 * (r - rc), (5.4 + 0.3 * (4.0 * th + 1.0).sin() - z).max(z - 10.0), 0.25)
    };
    f.add(Func(skirt, at(-4.6, 0.9, 4.8), at(4.6, 9.0, 10.1)), 0.35);
    Ok(())
}

/// Apron: a cloth slung from thigh to thigh, its bib over the chest.
fn apron(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let (a, b) = (st.knee[-1.0], st.knee[1.0]);
    let mut pp: Vec<Vec<V3>> = Vec::new();
    for u in linspace(0.0, 1.0, 6) {
        let (l, r) = (HIP[-1.0] + (a - HIP[-1.0]) * u * 0.92, HIP[1.0] + (b - HIP[1.0]) * u * 0.92);
        let (l, r) = (l + UP * 1.35, r + UP * 1.35);
        let sag = 0.5 + 1.2 * u;
        pp.push(linspace(0.0, 1.0, 9).map(|t| l + (r - l) * t - UP * sag * 4.0 * t * (1.0 - t)).collect::<Vec<_>>());
    }
    let w = cfg.pick(0.45, 0.58);
    for i in 0..5 {
        for s in [0.0, 0.25, 0.5, 0.75] {
            let q = pp[i].iter().zip(&pp[i + 1]).map(|(a, b)| *a * (1.0 - s) + *b * s).collect::<Vec<_>>();
            f.add(Tube::new(&q, &vec![w; 9], false), 0.3);
        }
    }
    f.add(Tube::new(&pp[5], &[w * 1.1; 9], false), 0.15);
    // hem hanging down between the knees
    for (k, q2) in pp[5].iter().copied().enumerate() {
        f.add(
            Tube::new(
                &[q2, q2 + dir(0.0, -0.1, -1.2), q2 + dir(0.0, 0.25, -2.0 - 0.4 * (2.4 * k as f64).sin())],
                &[w * 1.05, w * 1.15, w],
                false,
            ),
            0.35,
        );
    }
    // bib: a raised panel on the chest, straps over the shoulders
    f.map(|p, d| {
        let e = smax(
            p[0].abs() - (1.95 - 0.09 * (p[2] - H - 10.0)),
            ((p[1] - 0.3).abs() - 2.1).max(H + 10.0 - p[2]).max(p[2] - H - 15.3),
            0.15,
        );
        d.min(smax(d - cfg.pick(0.32, 0.4), e.max(-d - 1.5), 0.1))
    });
    for sx in [-1.0, 1.0] {
        let mut pp = {
            let mut list = Vec::new();
            for t in linspace(0.0, PI, 13) {
                list.push(f.surface_point(at(sx * 1.3, 2.3, 14.8), dir(0.0, -t.cos(), t.sin()), 4.5).ok_or("no surface here")?);
            }
            list
        };
        pp.extend(
            {
                let mut list = Vec::new();
                for i in 0..6 {
                    list.push(
                        f.surface_point(
                            at(sx * (1.3 - 0.2 * i as f64), 2.6 + 0.25 * i as f64, 14.2 - 0.7 * i as f64),
                            dir(0.0, 1.0, 0.0),
                            4.5,
                        )
                        .ok_or("no surface here")?,
                    );
                }
                list
            }
            .into_iter(),
        );
        let pp = pp.iter().copied().collect::<Vec<_>>();
        f.add(Tube::new(&pp, &vec![cfg.pick(0.36, 0.5); pp.len()], false), 0.12);
    }
    for sx in [-1.0, 1.0] {
        // apron strings, bow at the back
        let ss = {
            let mut list = Vec::new();
            for t in linspace(0.0, PI, 13) {
                list.push(f.surface_point(at(0.0, 3.9, 10.6), dir(t.sin() * sx, -t.cos(), 0.0), 5.0).ok_or("no surface here")?);
            }
            list
        };
        f.add(Tube::new(&ss, &vec![cfg.pick(0.36, 0.5); 13], false), 0.08);
    }
    let q2 = f.surface_point(at(0.0, 3.9, 10.6), dir(0.0, 1.0, 0.0), 6.0).ok_or("no surface here")?;
    f.add(Sphere(q2, 0.55), 0.05);
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &undead::spline(
                    &[q2, q2 + dir(sx * 1.2, 0.5, 0.6), q2 + dir(sx * 1.6, 0.4, -0.3), q2 + dir(sx * 0.3, 0.2, -0.1)],
                    4,
                ),
                &vec![cfg.pick(0.35, 0.5); 13],
                false,
            ),
            0.05,
        );
        f.add(
            Tube::new(
                &undead::spline(&[q2, q2 + dir(sx * 0.5, 0.45, -1.2), q2 + dir(sx * 0.8, 0.7, -2.6)], 5),
                &vec![cfg.pick(0.38, 0.52); 11],
                false,
            ),
            0.08,
        );
    }
    Ok(())
}

/// Flat hand laid on the clay: palm at c, fingers along fwd bending round the pot whose axis lies along inn.
fn hand(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, inn: V3, s: f64, _sx: f64) {
    let fw = fwd.unit();
    let n = (inn - fw * inn.dot(fw)).unit();
    let mut sd = n.cross(fw);
    if sd[2] < 0.0 {
        sd = -sd;
    }
    f.add(Ellipsoid(c, v(0.88 * s, 0.42 * s, 0.95 * s), M3([sd, n, fw])), 0.2);
    let (rf, nf) = (cfg.pick(0.3, 0.54), cfg.choose(4, 3) as f64);
    for i in 0..nf as usize {
        let x = (i as f64 / (nf - 1.0) - 0.5) * cfg.pick(1.5, 1.7) * s;
        let ln = s * (1.0 - 0.13 * (i as f64 - (nf - 1.0) / 2.0 - 0.2).abs());
        let a = c + sd * x + fw * 0.7 * s;
        let b = a + (fw + sd * x * 0.12 + n * 0.22).unit() * 0.8 * ln;
        let d = b + (fw + n * 0.75).unit() * 0.62 * ln;
        let e = d + (fw * 0.6 + n * 1.0).unit() * 0.45 * ln;
        f.add(Tube::new(&[a, b, d, e], &[rf * 1.12, rf * 1.05, rf, rf * 0.95], false), 0.05);
    }
    let t0 = c + sd * 0.7 * s - fw * 0.15;
    f.add(
        Tube::new(
            &[t0, t0 + sd * 0.65 * s + fw * 0.45 + n * 0.1, t0 + sd * 0.75 * s + fw * 1.05 + n * 0.45],
            &[0.4, 0.35, rf],
            false,
        ),
        0.1,
    );
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let n = Noise3::new(0.7, 12);
    for (sx, ss, _h, z) in [(1.0, at(3.0, 1.9, 16.1), 0.0, 11.9), (-1.0, at(-3.0, 1.9, 16.1), 0.0, 13.6)] {
        let r = interp(
            z - HEAD_Z,
            &JAR.iter().copied().map(|q| q.0).collect::<Vec<_>>(),
            &JAR.iter().copied().map(|q| q.1).collect::<Vec<_>>(),
        );
        let a = 20.0_f64.to_radians(); // angle of the palm on the jar, from the side toward her
        let o = dir(sx * a.cos(), a.sin(), 0.0);
        let palm = at(WX, WY, z) + o * (r + 0.42);
        let fwd = dir(sx * 0.3, -1.0, 0.12).unit();
        let wrist = palm + (o * 0.5 - fwd).unit() * 1.4;
        let (e, ww) = place::two_bone(ss, wrist, 4.6, 5.0, v(sx * 1.0, 0.25, -0.75));
        let (d, u) = ((ww - e).unit(), (e - ss).unit());
        let m = ss + u * 3.3;
        f.add(Union(vec![Box::new(Sphere(ss, 1.42)), Box::new(Cone(ss, m, 1.38, 1.28))], 0.3), 0.55); // sleeve, tied back above the elbow
        f.add(Union(vec![Box::new(Ellipsoid(m + u * 0.1 - UP * 0.45, v(1.25, 1.2, 0.95), M3::ID))], 0.0), 0.35);
        f.add(Ring(m + u * 0.75, u.unit(), 0.95, 0.42), 0.1);
        for t in [0.35, 0.78] {
            f.sub(Ring(ss + u * 3.3 * t, (u + d * 0.7).unit(), 1.5, 0.2), 0.3);
        }
        f.add(
            Union(
                vec![
                    Box::new(Cone(m, e, 0.92, 0.82)),
                    Box::new(Sphere(e, 0.84)),
                    Box::new(Ellipsoid(e + d * 1.5, v(0.88, 0.88, 1.6), place::frame(d, UP))),
                    Box::new(Cone(e, ww, 0.8, 0.56)),
                ],
                0.3,
            ),
            0.12,
        );
        f.add(Displace(Cone(e + d * 0.9, ww, 0.84, 0.66), |p: V3| 0.35 * n.at(p), 0.36), 0.08); // wet clay
        f.add(Cone(ww, palm, 0.58, 0.55), 0.2);
        hand(cfg, f, palm, fwd, -o, 1.0, sx);
    }
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) -> Result<()> {
    let ll = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.0, 1.6, 16.6), ll.p(v(0.0, 0.5, -1.2)), 1.05, 0.88), 0.35);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 0.84, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        f.add(ll.ball(v(sx * 1.05, -1.65, -0.75), v(0.5, 0.45, 0.5)), 0.25);
    }
    f.apply_ops(&det);
    f.add(ll.ball(v(0.0, -2.12, 0.45), v(0.8, 0.28, 0.3)), 0.25); // smooth brow
    for sx in [-1.0, 1.0] {
        // raised brows
        f.add(
            Tube::new(
                &[ll.p(v(sx * 0.32, -2.3, 0.66)), ll.p(v(sx * 0.8, -2.12, 0.78)), ll.p(v(sx * 1.35, -1.68, 0.45))],
                &vec![cfg.pick(0.18, 0.34); 3],
                false,
            ),
            0.08,
        );
        // hair at the temples
        f.add(
            Tube::new(
                &undead::spline(
                    &[
                        ll.p(v(sx * 0.5, -1.95, 1.25)),
                        ll.p(v(sx * 1.45, -1.25, 0.8)),
                        ll.p(v(sx * 1.82, -0.5, 0.0)),
                        ll.p(v(sx * 1.75, 0.2, -0.8)),
                    ],
                    5,
                ),
                &linspace(0.42, cfg.pick(0.42, 0.55), 16).collect::<Vec<_>>(),
                false,
            ),
            0.15,
        );
    }
    // headscarf: cloth over the skull, rolled band, knot and tails at the nape
    f.add(
        Union(
            vec![
                Box::new(ll.ball(v(0.0, 0.55, 0.55), v(2.15, 2.4, 2.12))),
                Box::new(ll.ball(v(0.0, 1.7, -0.2), v(1.6, 1.4, 1.6))),
            ],
            0.5,
        ),
        0.05,
    );
    let aa = linspace(0.0, 2.0 * PI, 41).collect::<Vec<_>>();
    let band =
        aa.iter().copied().map(|a| ll.p(v(2.12 * a.sin(), 0.42 - 2.3 * a.cos(), 0.42 + 0.95 * a.cos()))).collect::<Vec<_>>();
    f.add(Tube::new(&band, &vec![cfg.pick(0.36, 0.46); 41], false), 0.1);
    for t in [-0.9_f64, -0.45, 0.0, 0.45, 0.9] {
        // folds running back to the knot
        let qq = {
            let mut list = Vec::new();
            for b in linspace(0.45, -0.95, 7) {
                list.push(
                    f.surface_point(
                        ll.p(v(0.0, 0.6, 0.4)),
                        ll.r * dir(t.sin() * b.cos(), -b.sin(), t.cos() * b.cos() + 0.15),
                        4.0,
                    )
                    .ok_or("no surface here")?,
                );
            }
            list
        };
        f.sub(Tube::new(&qq.iter().copied().collect::<Vec<_>>(), &vec![0.17; 7], false), 0.18);
    }
    let k = ll.p(v(0.0, 2.95, -0.75));
    f.add(Sphere(k, 0.72), 0.12);
    for (sx, ln) in [(-1.0, 3.4), (1.0, 2.7)] {
        let pp =
            undead::spline(&[k, k + dir(sx * 0.7, 0.9, -0.7), k + dir(sx * 1.0, 0.9, -ln * 0.6), k + dir(sx * 1.3, 0.6, -ln)], 5);
        f.add(
            Tube::new(
                &pp,
                &linspace(0.0, 1.0, 16)
                    .map(|q| interp(q, &[0.0, 0.6, 1.0], &[0.45, 0.62, cfg.pick(0.4, 0.52)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    st.crown = ll.p(v(0.0, 0.4, 2.68))[2] - H;
    Ok(())
}

/// Cat looking out of a jar, chin and paws on the rim.
fn cat(cfg: &Cfg, f: &mut Field, c: V3) {
    let ll = Local { c, r: rot(-4.0, 0.0, 14.0), s: 1.22 };
    f.add(ll.ball(v(0.0, 0.0, 0.0), v(1.15, 1.0, 0.95)), 0.08);
    f.add(ll.ball(v(0.0, -0.85, -0.3), v(0.55, 0.45, 0.4)), 0.15);
    f.add(ll.cone(v(0.0, 0.3, -0.4), v(0.0, 0.6, -1.8), 0.95, 0.95), 0.2);
    for sx in [-1.0, 1.0] {
        f.add(ll.cone(v(sx * 0.68, 0.1, 0.6), v(sx * 0.82, 0.12, 1.05), 0.44, cfg.pick(0.27, 0.42)), 0.1);
        if !cfg.fdm {
            f.sub(ll.ball(v(sx * 0.76, -0.28, 0.85), v(0.17, 0.18, 0.26)), 0.05);
            f.sub(ll.cone(v(sx * 0.25, -1.0, 0.16), v(sx * 0.72, -0.8, 0.3), 0.1, 0.1), 0.03); // eyes shut to slits
            f.add(ll.sphere(v(0.0, -1.28, -0.16), 0.16), 0.05);
        }
        f.add(ll.cone(v(sx * 0.72, -0.8, -0.95), v(sx * 0.75, -1.5, -1.15), 0.42, 0.42), 0.1);
    }
}

fn stool(cfg: &Cfg, f: &mut Field) {
    f.add(sculpt::disc(at(0.0, 5.0, 4.9), at(0.0, 5.0, 6.1), 3.1, 3.1, 0.1), 0.05);
    let r = cfg.pick(0.55, 0.65);
    for a in [0.7_f64, 2.3, 3.9, 5.5] {
        let o = dir(a.cos(), a.sin(), 0.0);
        f.add(Cone(at(0.0, 5.0, 5.2) + o * 2.2, at(0.0, 5.0, 0.1) + o * 3.1, r, r), 0.08);
    }
    for (a, b) in [(0.7_f64, 2.3_f64), (3.9, 5.5)] {
        f.add(
            Cone(
                at(0.0, 5.0, 2.4) + dir(a.cos(), a.sin(), 0.0) * 2.7,
                at(0.0, 5.0, 2.4) + dir(b.cos(), b.sin(), 0.0) * 2.7,
                r * 0.85,
                r * 0.85,
            ),
            0.06,
        );
    }
}

fn shop(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(3.6, 14), Noise2::new(1.2, 3), Noise2::new(0.5, 9));
    let fnfn = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let top = 0.25 + 0.12 * n1.at(x, y) + 0.08 * n2.at(x, y) + 0.05 * n3.at(x, y);
        let top = top - 0.5 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    f.add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.2)), 0.0);
    let w = cfg.pick(0.75, 0.95);
    // drying board on her right with the jars
    let pp = Local { c: at(-7.9, 3.6, 0.65), r: rot(0.0, 0.0, -25.0), s: 1.0 };
    f.add(pp.cuboid(v(0.0, 0.1, 0.0), v(1.75, 4.6, 0.42), 0.1, M3::ID), 0.03);
    let big = vec![(0.0, 1.0), (0.3, 1.15), (1.6, 1.75), (2.9, 1.7), (3.8, 1.25), (4.6, 1.45)];
    let q = pp.p(v(0.0, -2.6, 0.35));
    f.add(Turned::new(q, &big, w * 0.8, 1.8, cfg.pick(0.05, 0.0), 1.1, None), 0.04);
    f.add(Ring(q + UP * 4.5, UP, 1.35, cfg.pick(0.3, 0.45)), 0.06);
    cat(cfg, f, q + UP * 6.0 + dir(0.05, -0.2, 0.0));
    let q = pp.p(v(0.0, 0.7, 0.35));
    f.add(
        Turned::new(
            q,
            &[(0.0, 0.85), (1.2, 1.5), (2.2, 1.25), (3.0, 0.75), (3.7, 1.0)],
            cfg.pick(0.68, 0.8),
            cfg.pick(0.6, 0.35),
            cfg.pick(0.05, 0.0),
            1.1,
            None,
        ),
        0.04,
    );
    for a in [-0.4_f64, 2.7] {
        // handles
        let o = pp.r * dir(a.cos(), a.sin(), 0.0);
        f.add(
            Tube::new(
                &undead::spline(&[q + o * 0.8 + UP * 3.1, q + o * 1.9 + UP * 2.9, q + o * 1.35 + UP * 1.6], 5),
                &vec![cfg.pick(0.33, 0.5); 11],
                false,
            ),
            0.06,
        );
    }
    let q = pp.p(v(0.0, 3.2, 0.35));
    f.add(
        Turned::new(
            q,
            &[(0.0, 0.8), (0.5, 1.2), (1.4, 1.5), (2.0, 1.5)],
            cfg.pick(0.72, 1.1),
            cfg.pick(1.1, 0.6),
            cfg.pick(0.05, 0.0),
            1.1,
            None,
        ),
        0.04,
    );
    // block of clay with the sponge and the wire cutter
    let c = at(8.1, 4.6, 0.1);
    let n4 = Noise3::new(1.5, 30);
    f.add(
        Displace(
            Union(
                vec![
                    Box::new(Ellipsoid(c + UP * 1.1, v(2.3, 2.6, 1.9), M3::ID)),
                    Box::new(Ellipsoid(c + dir(-0.5, 1.0, 2.2), v(1.4, 1.5, 1.1), M3::ID)),
                ],
                0.5,
            ),
            |p: V3| 0.3 * n4.at(p),
            0.3,
        ),
        0.15,
    );
    f.sub(
        Local { c: c + dir(0.2, -2.6, 2.4), r: rot(38.0, 0.0, 8.0), s: 1.0 }.cuboid(
            v(0.0, 0.0, 0.0),
            v(3.2, 1.3, 1.6),
            0.05,
            M3::ID,
        ),
        0.05,
    ); // slice cut off with the wire
    let p = c + dir(0.9, 0.5, 2.75);
    f.add(
        Displace(
            Ellipsoid(p, v(0.95, 0.8, 0.6), M3::ID),
            |pt: V3| cfg.pick(0.12, 0.0) * (8.0 * pt[0]).sin() * (8.0 * pt[1] + 1.0).sin() * (8.0 * pt[2]).sin(),
            0.15,
        ),
        0.05,
    );
    let r = cfg.pick(0.32, 0.5);
    let (a, b) = (at(7.2, 0.6, 0.55), at(9.6, -0.6, 0.55));
    f.add(Cone(a - dir(0.4, 0.7, 0.0), a + dir(0.4, 0.7, 0.0), 0.45, 0.45), 0.05);
    f.add(Cone(b - dir(0.1, 0.8, 0.0), b + dir(0.1, 0.8, 0.0), 0.45, 0.45), 0.05);
    f.add(Tube::new(&undead::spline(&[a, a + dir(0.8, -1.2, -0.05), a + dir(1.7, 0.6, -0.05), b], 6), &vec![r; 19], false), 0.08);
    // broken pot
    let q = at(6.7, -6.7, 0.9);
    f.add(
        Turned::new(
            q - UP * 0.7,
            &[(0.0, 1.0), (0.8, 1.55), (1.8, 1.7)],
            cfg.pick(0.75, 1.1),
            1.1,
            0.0,
            1.1,
            Some(rot(14.0, 10.0, 0.0)),
        ),
        0.05,
    );
    f.sub(
        Union(vec![Box::new(Sphere(q + dir(1.1, -1.3, 1.2), 0.9)), Box::new(Sphere(q + dir(0.2, -1.75, 1.3), 0.6))], 0.05),
        0.04,
    );
    for (x, y, a) in [(8.9, -4.3, 20.0), (4.2, -9.7, 75.0), (9.3, -5.7, 140.0)] {
        let ss = Local { c: at(x, y, 0.45), r: rot(14.0, 8.0, a), s: 1.0 };
        f.add(ss.cuboid(v(0.0, 0.0, 0.0), v(1.0, 0.62, cfg.pick(0.35, 0.5)), 0.12, M3::ID), 0.05);
    }
    for (x, y, a) in [(-6.6, -7.6, 0.5), (-8.9, -3.4, 2.2)] {
        // curled trimmings
        let t = linspace(0.0, 4.6, 14).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &t.iter()
                    .copied()
                    .map(|u| at(x, y, 0.45) + dir((u + a).cos(), (u + a).sin(), 0.0) * (0.5 + 0.17 * u))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.36, 0.52); 14],
                false,
            ),
            0.08,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1696;
    let mut st = State::default();
    let (rr, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-rr, -rr, -0.7), at(rr, rr, 26.0), cfg.vox(0.115));
    shop(cfg, &mut f, r_top);
    stool(cfg, &mut f);
    wheel(cfg, &mut f);
    jar(cfg, &mut f);
    torso(cfg, &mut f)?;
    let toes = legs(cfg, &mut st, &mut f);
    apron(cfg, &mut st, &mut f)?;
    f.apply_ops(&toes);
    arms(cfg, &mut f);
    head(cfg, &mut st, &mut f)?;
    figure(place::finish(cfg, f, DIAM)?, &[("crown", st.crown)])
}
