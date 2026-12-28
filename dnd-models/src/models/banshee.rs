//! Banshee, Medium, 25 mm base: the ghost of an elf maiden, bound to the place of her grief among the beautiful things
//! she hoarded in life. She cannot bear a mirror, and has just found one.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, Pair, V3, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::human::Pchip;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::arclen;
use crate::kits::monster::num::{Cells, Cubic, interp3};
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Drape, SKEW, axes, lay};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -3.3, 20.3), r: rot(-6.0, 5.0, 6.0), s: 1.2 });
static CH: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -0.9, 15.9), r: rot(20.0, 3.0, -8.0), s: 1.0 });
static SH: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([CH.p(v(-2.0, 0.0, 1.3)), CH.p(v(2.0, 0.0, 1.3))]));
static EL: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-5.5, -1.2, 18.0), v(4.8, -2.6, 15.3)]));
static WR: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-3.9, -2.9, 21.3), v(5.0, -6.1, 16.8)]));
const GOWN: [[f64; 5]; 11] = [
    [0.0, 0.1, 13.6, 1.5, 0.08],
    [0.15, 1.0, 12.0, 1.95, 0.16],
    [0.6, 2.4, 9.9, 2.5, 0.36],
    [1.0, 3.4, 7.3, 2.6, 0.5],
    [0.7, 3.2, 4.8, 2.35, 0.52],
    [-0.4, 1.7, 2.9, 1.95, 0.42],
    [-2.1, -0.4, 1.7, 1.45, 0.3],
    [-4.4, -1.1, 1.1, 1.05, 0.2],
    [-6.2, 0.3, 0.8, 0.8, 0.1],
    [-5.9, 2.1, 0.6, 0.6, 0.05],
    [-4.6, 2.4, 0.5, 0.45, 0.0],
];
static WIND: LazyLock<V3> = LazyLock::new(|| v(0.28, 1.0, 0.42).unit());
/// Cloth wound along a curved spine, rows (x, y, z, radius, fold depth): n folds that turn round it by `twist` radians per mm.
#[derive(Clone)]
struct Swathe {
    cfg: Cfg,
    t: Vec<f64>,
    c: Vec<V3>,
    d: Vec<V3>,
    u: Vec<V3>,
    v: Vec<V3>,
    r: Vec<f64>,
    a: Vec<f64>,
    n: f64,
    twist: f64,
    seed: f64,
    near: Arc<Cells>,
}

impl Swathe {
    fn new(cfg: &Cfg, rows: &[[f64; 5]], n: f64, twist: f64, seed: f64) -> Swathe {
        let p = rows.iter().map(|q| v(q[0], q[1], q[2])).collect::<Vec<_>>();
        let s = arclen(&p);
        let t = linspace(0.0, s[s.len() - 1], 400).collect::<Vec<_>>();
        let spine = Cubic::new(&s, &p);
        let c = t.iter().map(|&t| spine.at(t)).collect::<Vec<_>>();
        let d = t.iter().map(|&t| spine.slope(t).unit()).collect::<Vec<_>>();
        let mut u = vec![d[0].cross(v(1.0, 0.0, 0.0)).unit()];
        for (i, &d) in d.iter().enumerate().skip(1) {
            // carried along without spin
            u.push((u[i - 1] - d * u[i - 1].dot(d)).unit());
        }
        let along = |k: usize| {
            let q = Pchip::new(s.clone(), rows.iter().map(|q| q[k]).collect());
            t.iter().map(|&t| q.at(t)).collect::<Vec<_>>()
        };
        let (r, a) = (along(3), along(4));
        let v = d.iter().zip(&u).map(|(d, &u)| d.cross(u)).collect();
        Swathe { cfg: *cfg, near: Arc::new(Cells::new(&c, 0.6)), t, c, d, u, v, r, a, n, twist, seed }
    }

    fn ridge(&self, a: f64, t: f64) -> f64 {
        let q = a + self.twist * t + 0.22 * (2.0 * a + self.seed).sin() + 0.1 * (0.8 * t + 3.0 * a).sin();
        let w = |k: f64, p: f64| 1.15 - 2.0 * ((0.5 * (k * q + p)).sin().powi(2) + self.cfg.pick(0.27, 0.3)).sqrt();
        0.75 * w(self.n, self.seed) + self.cfg.pick(0.14, 0.1) * w(2.0 * self.n - 1.0, 1.3 + 0.12 * t)
    }

    /// Point on the unfolded surface, t in 0..1 along the spine; deg 0 is one side, turning round the spine.
    fn on(&self, t: f64, deg: f64, lift: f64) -> V3 {
        let (i, a) = ((t * 399.0) as usize, deg.to_radians());
        self.c[i] + (self.u[i] * a.cos() + self.v[i] * a.sin()) * (self.r[i] + lift)
    }
}

impl Prim for Swathe {
    fn bbox(&self) -> (V3, V3) {
        let mut b = (V3::splat(f64::MAX), V3::splat(f64::MIN));
        for (i, &c) in self.c.iter().enumerate() {
            let m = V3::splat(self.r[i] + self.a[i]);
            b = (b.0.min(c - m), b.1.max(c + m));
        }
        b
    }

    fn at(&self, p: V3) -> f64 {
        let [(i, _)] = self.near.nearest(p);
        let q = p - self.c[i];
        let e = q.dot(self.d[i]); // between the samples, so that the folds have no steps
        let t = (self.t[i] + e).clamp(0.0, self.t[399]);
        let q = q - self.d[i] * (t - self.t[i]);
        let a = q.dot(self.v[i]).atan2(q.dot(self.u[i]));
        (q.len() - interp(t, &self.t, &self.r) - interp(t, &self.t, &self.a) * self.ridge(a, t)) * 0.72
    }
}

fn torso(cfg: &Cfg, f: &mut Field) {
    f.apply_ops(&vec![
        add(limb(&[v(0.0, 0.35, 13.3), CH.p(v(0.0, 0.1, -1.0)), CH.p(v(0.0, 0.0, 0.6))], &[1.35, 1.45, 1.6], 6), 0.0),
        add(CH.ell(v(0.0, 0.05, 0.2), v(1.9, 1.25, 1.7), M3::ID), 0.5),
        add(CH.ell(v(0.0, 0.25, 1.2), v(2.1, 0.95, 0.75), M3::ID), 0.4),
        add(CH.ell(v(-0.8, -1.0, 0.05), v(0.85, 0.7, 0.85), M3::ID), 0.35),
        add(CH.ell(v(0.8, -1.0, 0.05), v(0.85, 0.7, 0.85), M3::ID), 0.35),
    ]);
    let nk = HD.p(v(0.0, 0.55, -0.9));
    let mut ops = vec![add(limb(&[CH.p(v(0.0, 0.1, 1.2)), CH.p(v(0.0, -0.05, 2.4)), nk], &[0.95, 0.72, 0.8], 6), 0.35)];
    for s in [-1.0, 1.0] {
        // cords of the neck collar bones shoulder blades
        ops.push(add(limb(&[CH.p(v(s * 0.18, -0.95, 1.35)), HD.p(v(s * 0.75, 0.15, -0.75))], &[0.17, 0.2], 3), 0.12));
        ops.push(add(
            limb(
                &[CH.p(v(s * 0.25, -0.98, 1.38)), CH.p(v(s * 1.1, -0.85, 1.62)), CH.p(v(s * 1.95, -0.2, 1.65))],
                &[0.2, 0.2, 0.24],
                6,
            ),
            0.12,
        ));
        ops.push(add(limb(&[CH.p(v(s * 0.5, 1.05, 1.3)), CH.p(v(s * 1.25, 1.05, 0.5))], &[0.25, 0.3], 3), 0.25));
    }
    f.apply_ops(&ops);
    for i in 0..6 {
        // spine over the low back of the gown
        if let Some(p) = f.surface_point(CH.p(v(0.0, 0.0, 1.9 - 0.5 * i as f64)), CH.r * v(0.0, 1.0, 0.0), 4.0) {
            f.add(Sphere(p - CH.r * v(0.0, 0.1, 0.0), 0.24), 0.12);
        }
    }
    // bodice: gathers running from the girdle over the breast to the neckline
    for j in -13..14 {
        let a = j as f64 * PI / 13.5;
        let mut pts = Vec::new();
        for [z, w] in [[-2.5, 0.7], [-1.5, 0.75], [-0.5, 1.0], [if a.cos() > 0.0 { 0.45 } else { 0.1 }, 1.05]] {
            let d = CH.r * v(a.sin() * 1.15 * w, -a.cos(), 0.0).unit();
            if let Some(p) = f.surface_point(CH.p(v(0.0, 0.2, z)), d, 4.0) {
                pts.push(p);
            }
        }
        f.add(limb(&pts, &vec![cfg.pick(0.17, 0.24); 2], 5), 0.12);
    }
    let rim = linspace(0.0, 2.0 * PI, 25)
        .map(|a| {
            f.surface_point(
                CH.p(v(0.0, 0.1, 0.5 + 0.35 * a.sin().abs() - (if a.cos() < 0.0 { 0.45 } else { 0.0 }) * -a.cos())),
                CH.r * v(a.sin(), -a.cos(), 0.0),
                4.0,
            )
        })
        .collect::<Vec<_>>();
    f.add(limb(&rim.into_iter().flatten().collect::<Vec<_>>(), &vec![cfg.pick(0.27, 0.36); 2], 3), 0.06);
}

fn girdle(cfg: &Cfg, f: &mut Field, gown: &Swathe) -> Result<()> {
    for [z, _] in [[13.55, 0.0], [12.95, 0.12]] {
        let c = v(0.0, 0.35 + (13.5 - z) * 0.6, z);
        let pts = linspace(0.0, 2.0 * PI, 25)
            .map(|a| f.surface_point(c + v(0.0, 0.0, 0.0), v(a.sin(), -a.cos(), -0.25 * a.cos() * -1.0).unit(), 4.0))
            .collect::<Vec<_>>();
        f.add(limb(&pts.into_iter().flatten().collect::<Vec<_>>(), &vec![cfg.pick(0.3, 0.4); 2], 3), 0.05);
    }
    let j = f.surface_point(v(0.0, 0.4, 13.2), v(0.0, -1.0, 0.15), 4.0).ok_or("no skin where j belongs")?;
    f.add(Ellipsoid(j, v(0.62, 0.42, 0.75), M3::ID), 0.05);
    f.add(Ring(j + v(0.0, -0.22, 0.0), v(0.0, -1.0, 0.15).unit(), 0.58, cfg.pick(0.17, 0.27)), 0.04);
    let mut e = vec![j + v(0.0, 0.0, -0.5)]; // the hanging end, lying on the skirt
    for [t, dx] in [[0.1, 0.12], [0.18, 0.35], [0.27, 0.3], [0.36, -0.1]] {
        let c = gown.c[(t * 399.0) as usize];
        let d = v(dx, -1.0, 0.1).unit();
        e.push(f.surface_point(c, d, 5.0).ok_or("no skirt under the girdle")? + d * 0.12);
    }
    f.add(yokai::rod(cfg, &e, &[0.36, 0.36, 0.36, 0.4, 0.44], 14), 0.08);
    f.add(Ellipsoid(e[e.len() - 1], v(0.55, 0.55, 0.75), M3::ID), 0.08);
    Ok(())
}

/// Long, bony hand from the wrist w along d, palm toward pn: knuckles, two-jointed fingers and pointed nails.
fn hand(cfg: &Cfg, f: &mut Field, w: V3, d: V3, pn: V3, thumb: V3, fan: f64, curl: &[f64], ll: f64) {
    let d = d.unit();
    let pn = (pn - d * pn.dot(d)).unit();
    let sd = pn.cross(d);
    let sd = if sd.dot(thumb) > 0.0 { sd } else { -sd };
    let mm = M3([sd, d.cross(sd), d]);
    f.add(limb(&[w - d * 0.4, w + d * 0.5], &[0.46, 0.5], 2), 0.15);
    f.add(Ellipsoid(w + d * 0.85, v(0.85, 0.42, 1.0), mm), 0.2);
    for (i, (l, c)) in [0.95, 1.08, 1.0, 0.8].into_iter().zip(curl.iter().copied()).enumerate() {
        let g = (fan * (1.5 - i as f64)).to_radians();
        let o = d * g.cos() + sd * g.sin();
        let mut p = vec![
            w + d * 0.8 + sd * 0.35 * (1.5 - i as f64),
            w + d * (1.6 - 0.08 * (i as f64 - 1.0).abs()) + sd * 0.48 * (1.5 - i as f64) - pn * 0.12,
        ];
        for (k, s) in [0.95, 0.75, 0.75].into_iter().enumerate() {
            let a = (c * (k as f64 + 0.4)).to_radians();
            p.push(p[p.len() - 1] + (o * a.cos() + pn * a.sin()) * (ll * l * s));
        }
        f.add(
            limb(
                &p,
                &[
                    cfg.r_feature(0.3),
                    cfg.r_feature(0.33),
                    cfg.r_feature(0.31),
                    cfg.r_feature(0.31),
                    cfg.r_feature(cfg.pick(0.24, 0.4)),
                ],
                9,
            ),
            0.05,
        );
        for (z, r) in [(p[1], 0.4_f64), (p[2], 0.36), (p[3], 0.34)] {
            f.add(Sphere(z, r.max(cfg.r_feature(0.3) + 0.03)), 0.06);
        }
    }
    let p = vec![
        w + d * 0.3 + sd * 0.4,
        w + d * 0.9 + sd * 1.0 + pn * 0.2,
        w + d * 1.75 + sd * 1.55 + pn * 0.5,
        w + d * 2.6 + sd * 1.65 + pn * 0.85,
    ];
    f.add(limb(&p, &[0.4, 0.4, cfg.r_feature(0.33), cfg.r_feature(0.27)], 7), 0.1);
}

fn arm(cfg: &Cfg, f: &mut Field, s: f64) {
    let (sh, el, wr) = (SH[s], EL[s], WR[s]);
    let (u, vv) = ((el - sh).unit(), (wr - el).unit());
    f.apply_ops(&vec![
        add(Ellipsoid(sh, v(0.88, 0.88, 0.88), M3::ID), 0.4),
        add(limb(&[sh, (sh + el) / 2.0, el], &[0.8, 0.72, 0.56], 6), 0.35),
        add(Sphere(el, 0.66), 0.15),
        add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[0.6, 0.7, 0.45], 6), 0.15),
    ]);
    let mm = axes(vv, SKEW);
    for o in [-0.36, 0.36] {
        // the two bones of the forearm
        f.add(limb(&[el * 0.7 + wr * 0.3 + mm.0[0] * o, wr + mm.0[0] * o * 0.7], &[0.28, 0.24], 3), 0.1);
    }
    // torn cuff above the elbow, and the sleeve streaming from it
    let c = sh * 0.35 + el * 0.65;
    f.add(Ring(c, u.unit(), 0.72, cfg.pick(0.3, 0.42)), 0.08);
    f.add(Ring(c - u * 0.55, u.unit(), 0.72, cfg.pick(0.24, 0.36)), 0.12);
}

fn sleeves(cfg: &Cfg, f: &mut Field) {
    f.add(
        yokai::cloth(
            cfg,
            &[v(-3.1, -0.7, 17.4), v(-4.3, -0.6, 17.6), v(-5.2, -0.7, 17.7)],
            &[v(-3.6, 5.6, 14.2), v(-6.0, 5.6, 13.6), v(-8.0, 4.6, 14.6)],
            &Drape { wave: 0.5, n: 1.6, rag: 0.6, seed: 1.0, belly: 0.9, out: v(0.1, 0.3, 1.0), ..Drape::default() },
        ),
        0.12,
    );
    f.add(
        yokai::cloth(
            cfg,
            &[v(2.6, -1.3, 16.8), v(3.6, -1.8, 16.0), v(4.6, -2.3, 15.1)],
            &[v(5.0, 4.8, 14.6), v(7.2, 4.0, 12.6), v(8.8, 2.0, 11.4)],
            &Drape { wave: 0.5, n: 1.6, rag: 0.6, seed: 3.0, belly: 0.8, out: v(0.3, 0.2, 1.0), ..Drape::default() },
        ),
        0.12,
    );
}

/// Torn panels peeling off the skirt and streaming behind it.
fn panels(cfg: &Cfg, f: &mut Field, gown: &Swathe) {
    for (t0, t1, a0, a1, bot, sd) in [
        (0.16, 0.24, 60.0, 110.0, [v(-3.6, 8.6, 7.0), v(-1.2, 9.6, 6.0), v(0.8, 9.8, 6.6)], 0.5),
        (0.24, 0.3, 100.0, 170.0, [v(3.6, 9.4, 4.4), v(6.0, 8.2, 5.0), v(7.4, 6.4, 6.2)], 2.0),
        (0.34, 0.4, 30.0, 90.0, [v(-5.2, 7.2, 3.0), v(-3.6, 8.6, 2.4), v(-1.2, 9.6, 2.2)], 3.4),
        (0.2, 0.26, 170.0, 235.0, [v(6.4, 3.0, 5.0), v(6.8, 1.4, 5.8), v(6.2, -0.4, 7.2)], 4.4),
    ] {
        let top = [0.0, 0.5, 1.0].into_iter().map(|u| gown.on(t0 + (t1 - t0) * u, a0 + (a1 - a0) * u, -0.35)).collect::<Vec<_>>();
        f.add(
            yokai::cloth(
                cfg,
                &top,
                &bot,
                &Drape { wave: 0.55, n: 1.25, rag: 0.55, seed: sd, belly: 0.9, out: v(0.2, 0.3, 1.0).unit(), ..Drape::default() },
            ),
            0.2,
        );
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    let tt = |pts: &[V3], rs: &[f64], n: usize| {
        limb(
            &pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * ll.s).collect::<Vec<_>>(),
            n,
        )
    };
    // the dropped jaw
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.2, 0.55), v(1.25, 1.55, 1.35), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.45, -0.6), v(0.98, 1.0, 1.2), M3::ID), 0.45),
        add(tt(&[v(0.0, -0.55, -1.2), v(0.0, -0.95, -2.5)], &[0.75, 0.42], 3), 0.35),
    ];
    for s in [-1.0, 1.0] {
        // jaw bone cheek bones sockets brows bags
        ops.push(add(
            tt(&[v(s * 0.95, 0.1, -0.75), v(s * 0.78, -0.35, -1.7), v(s * 0.25, -1.0, -2.55)], &[0.3, 0.28, 0.32], 5),
            0.2,
        ));
        ops.push(add(ll.ell(v(s * 0.74, -0.95, -0.12), v(0.4, 0.34, 0.24), rot(0.0, s * 26.0, 0.0)), 0.35));
        ops.push(sub(ll.ell(v(s * 1.03, -0.95, -1.05), v(0.3, 0.42, 0.62), M3::ID), 0.35));
        ops.push(sub(ll.ell(v(s * 0.53, -1.28, 0.27), v(0.42, 0.72, 0.36), rot(0.0, s * 20.0, 0.0)), 0.12));
        ops.push(add(
            tt(&[v(s * 0.12, -1.32, 0.92), v(s * 0.55, -1.33, 0.72), v(s * 1.02, -0.95, 0.34)], &[0.15, 0.19, 0.12], 5),
            0.15,
        ));
        ops.push(add(
            tt(&[v(s * 0.24, -1.2, 0.02), v(s * 0.55, -1.22, -0.1), v(s * 0.9, -1.0, 0.06)], &[0.1, 0.13, 0.1], 5),
            0.12,
        ));
        ops.push(sub(
            tt(&[v(s * 0.32, -1.45, -0.2), v(s * 0.72, -1.28, -0.7), v(s * 0.78, -1.05, -1.5)], &[0.08, 0.1, 0.07], 5),
            0.12,
        ));
    }
    // lips and mouth
    ops.push(add(tt(&[v(0.0, -1.25, 0.6), v(0.0, -1.45, 0.2), v(0.0, -1.68, -0.16)], &[0.14, 0.14, 0.16], 5), 0.12));
    ops.push(add(ll.ell(v(0.0, -1.42, -0.22), v(0.27, 0.2, 0.12), M3::ID), 0.08));
    ops.push(add(ll.ell(v(0.0, -1.12, -1.3), v(0.7, 0.4, 1.06), M3::ID), 0.15));
    ops.push(sub(ll.ell(v(0.0, -1.5, -1.32), v(0.43, 1.0, 0.8), M3::ID), 0.08));
    f.apply_ops(&ops);
    if !cfg.fdm {
        for i in [-1.5, -0.5, 0.5, 1.5] {
            // upper teeth
            f.add(ll.ell(v(i * 0.19, -1.16 + 0.05 * i * i, -0.62), v(0.13, 0.18, 0.22), M3::ID), 0.02);
        }
    }
    f.add(ll.ell(v(0.0, -0.75, -1.72), v(0.26, 0.45, 0.2), M3::ID), 0.05); // tongue
}

fn ears(cfg: &Cfg, f: &mut Field) {
    let ll = *HD;
    for s in [-1.0, 1.0] {
        let (b, t) = (ll.p(v(s * 1.1, 0.0, 0.1)), ll.p(v(s * 2.75, 0.95, 1.35)));
        let out = (ll.r * v(s * 0.55, -1.0, 0.1)).unit();
        let side = out.cross(t - b);
        let th = cfg.pick(0.95, 1.3);
        f.add(FlatCone::new(b, t, 0.62, cfg.pick(0.2, 0.42), th, side).rounded(0.2), 0.12);
        f.sub(
            FlatCone::new(b + (t - b) * 0.2 + out * th * 0.6, b + (t - b) * 0.75 + out * th * 0.6, 0.32, 0.12, 0.34, side)
                .rounded(0.1),
            0.14,
        );
    }
}

/// Combed back off the brow, then torn away by the wail in waving locks that gather into tongues.
fn hair(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HD;
    f.add(ll.ell(v(0.0, 0.5, 0.75), v(1.38, 1.52, 1.35), M3::ID), 0.08);
    let mut roots = Vec::new(); // taken on the bare skull, before any lock is on it
    for (ring, (n, y0, z0)) in [(13, -0.85, 0.75), (11, 0.2, 0.6)].into_iter().enumerate() {
        for j in 0..n {
            let u = 2.0 * j as f64 / (n as f64 - 1.0) - 1.0;
            let a = u * (112.0 + 45.0 * ring as f64).to_radians();
            let d = ll.r * v(a.sin(), 0.0, a.cos());
            if let Some(p) = f.surface_point(ll.p(v(0.0, y0 + 0.8 * u.abs().powf(1.5), z0)), d, 2.2 * ll.s) {
                roots.push((j as f64, d, p));
            }
        }
    }
    let side = WIND.cross(v(0.0, 0.0, 1.0)).unit();
    let side = if side[0] > 0.0 { side } else { -side };
    let up = side.cross(*WIND);
    let up = if up[2] > 0.0 { up } else { -up };
    let c0 = ll.p(v(0.0, 1.2, 0.5));
    // nine tongues of hair: azimuth round the wind (0 = up), distance out, length, lift of the tip
    let tongues = [
        [0.0, 1.2, 8.0, 1.5],
        [42.0, 1.5, 7.0, 0.9],
        [-42.0, 1.5, 7.4, 1.3],
        [85.0, 1.6, 6.0, 0.2],
        [-85.0, 1.6, 6.6, 0.5],
        [130.0, 1.4, 5.4, -0.6],
        [-130.0, 1.4, 5.0, -0.2],
        [180.0, 1.2, 5.2, -0.9],
        [0.0, 0.1, 8.6, 0.5],
    ];
    f.add(
        limb(
            &[ll.p(v(0.0, 0.6, 0.6)), c0 + *WIND * 1.4, c0 + *WIND * 3.4 + up * 0.2, c0 + *WIND * 5.4 + up * 0.5],
            &[1.5, 1.55, 1.2, 0.4],
            6,
        ),
        0.4,
    );
    for (i, [az, out, ln, lift]) in tongues.iter().copied().enumerate() {
        let a = f64::to_radians(az);
        let o = side * a.sin() + up * a.cos();
        let ph: f64 = 1.9 * i as f64;
        let spine = |h: f64| {
            c0 + o * out * (0.75 + 0.55 * h)
                + *WIND * ln * h
                + up * lift * h * h
                + (side * (ph + 5.0 * h).sin() + up * (ph + 5.0 * h).cos()) * 0.55 * h
        };
        f.add(
            limb(
                &linspace(0.0, 1.0, 9).map(|h| spine(h)).collect::<Vec<_>>(),
                &[0.8, 0.82, 0.8, 0.74, 0.66, 0.56, 0.46, 0.36, cfg.pick(0.27, 0.45)],
                16,
            ),
            0.25,
        );
        let m = cfg.choose(6, 4);
        for j in 0..m {
            // strands wound round each tongue
            let b0 = 2.0 * PI * j as f64 / m as f64 + ph;
            let mut q = Vec::new();
            let top = rng.uniform(0.78, 0.98);
            for h in linspace(0.0, top, 9) {
                let b = b0 + 1.6 * h;
                let r = 0.68 * (1.0 - h).powf(0.7) + 0.12;
                q.push(spine(h) + (side * b.cos() + up * b.sin()) * r);
            }
            f.add(limb(&q, &[vec![cfg.pick(0.33, 0.45); 8], vec![cfg.pick(0.25, 0.45)]].concat(), 16), 0.06);
        }
    }
    // combed locks over the skull, from the brow, the temples and the nape into the mass
    for (j, d, p) in roots.iter().copied() {
        let w = side * d.dot(side) + up * d.dot(up);
        let q = vec![
            p - d * 0.45,
            p + *WIND * 0.9 + d * 0.22,
            p + *WIND * 1.9 + d * 0.3,
            c0 + w * 1.72 + *WIND * 1.8,
            c0 + w * 1.0 + *WIND * 3.8 + side * 0.3 * (2.0 * j).sin(),
        ];
        f.add(limb(&q, &[cfg.pick(0.27, 0.4), cfg.pick(0.36, 0.45), 0.42, 0.42, 0.3], 14), 0.09);
    }
}

/// Oval mirror on a stand, its glass burst by the wail.
fn mirror(cfg: &Cfg, f: &mut Field) {
    let mm = rot(-14.0, 0.0, 26.0);
    let ll = Local { c: lay(f, 6.6, -3.9, 0.0, 9.0).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 5.3), r: mm, s: 1.0 };
    let (a, b) = (2.35, 3.1);
    // foot
    f.add(
        Cuboid(
            ll.p(v(0.0, 0.75, -4.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 0.55),
            v(1.9, 1.1, 0.4),
            0.2,
            rot(0.0, 0.0, 26.0),
        ),
        0.1,
    );
    f.add(limb(&[ll.p(v(0.0, 0.9, -4.4)), ll.p(v(0.0, 0.55, -2.6)), ll.p(v(0.0, 0.45, 0.6))], &[0.75, 0.55, 0.45], 6), 0.2);
    let disc = move |p: V3| {
        let q = ll.inv(p);
        let r = ((q[0] / a).powi(2) + (q[2] / b).powi(2)).sqrt();
        ((r - 1.0) * a).max(q[1].abs() - cfg.pick(0.42, 0.6)) * 0.85
    };
    f.add(Func(disc, ll.c - V3::splat(3.8), ll.c + V3::splat(3.8)), 0.05);
    let (hit, fc) = (v(0.95, -0.7, 0.0), -cfg.pick(0.45, 0.62));
    let edge = |g: f64| v(a * g.to_radians().cos(), b * g.to_radians().sin(), 0.0); // points of the glass, z = 0
    let p3 = |q: V3| ll.p(v(q[0], fc, q[1]));
    let w = cfg.pick(0.13, 0.17);
    for (g, bend, fork) in [
        (345.0, 0.1, None),
        (42.0, -0.15, None),
        (88.0, 0.3, Some(66.0)),
        (124.0, -0.35, Some(148.0)),
        (186.0, 0.25, None),
        (262.0, -0.2, None),
        (305.0, 0.1, None),
    ] {
        // cracks from the blow
        let e = edge(g);
        let n = v(hit[1] - e[1], e[0] - hit[0], 0.0) / (e - hit).len();
        let m = hit * 0.5 + e * 0.5 + n * bend;
        f.sub(limb(&[p3(hit), p3(hit * 0.75 + e * 0.25 - n * bend * 0.6), p3(m), p3(e)], &vec![w; 2], 2), 0.02);
        if let Some(fork) = fork {
            f.sub(limb(&[p3(m), p3(m * 0.5 + edge(fork) * 0.5 + n * 0.15), p3(edge(fork))], &vec![w * 0.9; 2], 2), 0.02);
        }
    }
    let tri = [hit * 0.7 + edge(222.0) * 0.3, edge(204.0) * 0.84, edge(246.0) * 0.84]; // where a shard has fallen out
    let gone = move |p: V3| {
        let q = ll.inv(p);
        let mut d = (q[1] - fc).abs() - 0.24;
        let c = (tri[0] + tri[1] + tri[2]) / 3.0;
        for i in 0..3 {
            let u = tri[(i + 1) % 3] - tri[i];
            let n = v(-u[1], u[0], 0.0) / u.len();
            let n = if n.dot(tri[i] - c) > 0.0 { n } else { -n };
            d = d.max(n[0] * (q[0] - tri[i][0]) + n[1] * (q[2] - tri[i][1]));
        }
        d
    };
    f.sub(Func(gone, ll.c - V3::splat(3.8), ll.c + V3::splat(3.8)), 0.02);
    let ring = linspace(0.0, 2.0 * PI, 41).map(|t| ll.p(v(a * t.cos(), 0.0, b * t.sin()))).collect::<Vec<_>>();
    f.add(limb(&ring, &vec![cfg.pick(0.47, 0.58); 2], 2), 0.05);
    let n = cfg.choose(26, 18);
    for i in 0..n {
        // beaded frame
        let t = 2.0 * PI * i as f64 / n as f64;
        f.add(Sphere(ll.p(v((a + 0.12) * t.cos(), -0.3, (b + 0.12) * t.sin())), cfg.pick(0.27, 0.36)), 0.05);
    }
    for s in [-1.0, 1.0] {
        // scrolled crest and leaves at the foot of the frame
        f.add(
            limb(
                &[
                    ll.p(v(s * 0.1, 0.0, b + 0.3)),
                    ll.p(v(s * 0.75, 0.0, b + 1.1)),
                    ll.p(v(s * 1.5, 0.0, b + 0.75)),
                    ll.p(v(s * 1.35, 0.0, b + 0.15)),
                ],
                &[0.38, 0.36, cfg.pick(0.32, 0.5), cfg.pick(0.36, 0.5)],
                6,
            ),
            0.06,
        );
    }
    f.add(
        FlatCone::new(
            ll.p(v(0.0, 0.0, b + 0.2)),
            ll.p(v(0.0, 0.0, b + 1.7)),
            0.55,
            0.25,
            cfg.pick(0.7, 1.1),
            mm * v(1.0, 0.0, 0.0),
        )
        .rounded(0.2),
        0.08,
    );
}

/// Open jewel casket heaped with pearls, a rope of them hanging over the rim to the floor.
fn casket(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let mm = rot(0.0, 0.0, -28.0);
    let ll = Local { c: lay(f, -6.2, -6.6, 0.0, 9.0).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 1.15), r: mm, s: 1.0 };
    f.add(ll.cuboid(v(0.0, 0.0, 0.0), v(1.9, 1.25, 1.15), 0.15, M3::ID), 0.05);
    f.sub(ll.cuboid(v(0.0, 0.0, 1.0), v(1.9 - cfg.pick(0.55, 0.7), 1.25 - cfg.pick(0.55, 0.68), 0.55), 0.1, M3::ID), 0.04);
    for x in [-1.45, 0.0, 1.45] {
        // straps
        f.add(ll.cuboid(v(x, 0.0, -0.05), v(0.26, 1.42, 1.13), 0.1, M3::ID), 0.03);
    }
    f.add(ll.cuboid(v(0.0, -1.4, 0.35), v(0.36, 0.2, 0.4), 0.08, M3::ID), 0.03);
    let lid = Local { c: ll.p(v(0.0, 1.3, 2.15)), r: mm * rot(-72.0, 0.0, 0.0), s: 1.0 };
    let arch = move |p: V3| {
        let q = lid.inv(p);
        let r = (q[1].powi(2) + (q[2] + 0.5).powi(2)).sqrt();
        let band = if ((q[0].abs() - 0.725).abs() - 0.725).abs() < 0.26 { 0.13 } else { 0.0 };
        ((r - 1.3 - 0.5 * band).abs() - cfg.pick(0.42, 0.6) - 0.5 * band).max(-q[2] - 0.15).max(q[0].abs() - 1.9) * 0.8
    };
    f.add(Func(arch, lid.c - V3::splat(2.9), lid.c + V3::splat(2.9)), 0.05);
    f.add(ll.ell(v(0.0, 0.0, 0.55), v(1.35, 0.8, 0.6), M3::ID), 0.08);
    let rp = cfg.pick(0.32, 0.5);
    for _ in 0..cfg.choose(30, 12) {
        let (x, y) = (rng.uniform(-1.3, 1.3), rng.uniform(-0.7, 0.7));
        f.add(Sphere(ll.p(v(x, y, 0.62 + 0.5 * (1.0 - (x / 1.4).powi(2) - (y / 0.85).powi(2)).max(0.0).sqrt())), rp), 0.03);
    }
    // a rope of pearls over the rim and across the floor
    let path = Cubic::new(
        &linspace(0.0, 1.0, 6).collect::<Vec<_>>(),
        &[
            ll.p(v(0.7, -0.5, 1.25)),
            ll.p(v(0.95, -1.35, 1.4)),
            ll.p(v(1.15, -1.75, 0.0)),
            lay(f, -3.9, -8.7, 0.0, 9.0),
            lay(f, -1.9, -8.6, 0.0, 9.0),
            lay(f, -1.2, -7.0, 0.0, 9.0),
        ],
    );
    let pp = linspace(0.0, 1.0, 200).map(|t| path.at(t)).collect::<Vec<_>>();
    let s = arclen(&pp);
    for d in arange(0.0, s[s.len() - 1], rp * 1.55).collect::<Vec<_>>() {
        let mut q = interp3(d, &s, &pp);
        q[2] = if d > s[s.len() - 1] * 0.5 { q[2].max(0.1 + lay(f, q[0], q[1], 0.0, 0.9)[2]) } else { q[2] };
        f.add(Sphere(q, rp), 0.04);
    }
}

/// Small elven harp leaning behind her, strings snapped.
fn harp(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: v(-7.0, 5.6, 0.2), r: rot(6.0, 10.0, 34.0), s: 1.0 };
    let tt = |pts: &[V3], rs: &[f64], n: usize| limb(&pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), &rs, n);
    f.add(ll.ell(v(0.2, 0.0, 0.3), v(1.7, 1.0, 0.7), M3::ID), 0.1);
    // sound box
    f.add(tt(&[v(-1.0, 0.0, 0.5), v(-1.7, 0.0, 3.0), v(-1.9, 0.0, 5.6), v(-1.5, 0.0, 7.4)], &[0.85, 0.75, 0.62, 0.5], 6), 0.15);
    // pillar and scroll
    f.add(
        tt(
            &[
                v(1.2, 0.0, 0.5),
                v(2.3, 0.0, 2.6),
                v(2.5, 0.0, 5.2),
                v(1.9, 0.0, 7.6),
                v(2.4, 0.0, 8.6),
                v(3.0, 0.0, 8.3),
                v(2.9, 0.0, 7.75),
            ],
            &[0.6, 0.5, 0.48, 0.5, 0.45, cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.52)],
            9,
        ),
        0.12,
    );
    // neck
    f.add(tt(&[v(-1.5, 0.0, 7.3), v(-0.6, 0.0, 7.5), v(0.5, 0.0, 6.6), v(1.9, 0.0, 7.5)], &[0.5, 0.52, 0.55, 0.5], 6), 0.12);
    for i in 0..4 {
        // pegs
        f.add(
            Cone(
                ll.p(v(-0.9 + 0.65 * i as f64, -0.75, 7.4 - 0.28 * i as f64 + (if i == 3 { 0.1 } else { 0.0 }))),
                ll.p(v(-0.9 + 0.65 * i as f64, 0.3, 7.4 - 0.28 * i as f64)),
                cfg.pick(0.27, 0.42),
                cfg.pick(0.27, 0.42),
            ),
            0.04,
        );
    }
    if !cfg.fdm {
        for (_, [x0, z0, x1, z1]) in [[-1.5, 2.6, -0.2, 7.3], [-0.95, 1.0, 0.55, 6.6]].into_iter().enumerate() {
            // the strings that held
            f.add(tt(&[v(x0, 0.0, z0), v(x1, 0.0, z1)], &[0.31, 0.31], 2), 0.05);
        }
        // one that did not
        f.add(tt(&[v(-1.7, 0.0, 4.4), v(-0.9, -0.3, 5.0), v(-0.6, -0.8, 4.4), v(-1.0, -0.95, 3.8)], &[0.32; 2], 6), 0.05);
        f.add(tt(&[v(1.3, 0.0, 7.0), v(1.25, -0.3, 5.6), v(0.85, -0.8, 5.2), v(0.6, -0.6, 5.7)], &[0.32; 2], 6), 0.05);
    }
}

fn shards(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    for [x, y, a, s] in [
        [3.4, -7.6, 20.0, 1.0],
        [4.9, -8.8, 75.0, 0.8],
        [1.6, -5.9, 140.0, 0.75],
        [8.6, -6.6, 200.0, 0.7],
        [3.9, -5.6, 260.0, 0.6],
    ][..cfg.choose(5, 3)]
        .iter()
        .copied()
    {
        let c = lay(f, x, y, 0.05, 9.0);
        let d = rot(0.0, 0.0, a) * v(1.0, 0.0, 0.25);
        f.add(
            FlatCone::new(c - d * 0.7 * s, c + d * 1.3 * s, 0.75 * s, 0.25, 0.7, v(0.0, 0.0, 1.0).cross(d)).rounded(0.08),
            0.03,
        );
    }
}

/// Low banks of mist drawn into the wisp: flat, tapering scrolls of three strands each.
fn mist(f: &mut Field) {
    let pt = Pchip::new(vec![0.0, 0.25, 0.7, 1.0], vec![0.25, 0.85, 0.6, 0.35]);
    for q in [
        [[-1.4, -1.6], [0.4, -3.6], [3.0, -3.0], [3.6, -0.9], [2.2, -0.2], [1.8, -1.4]],
        [[-4.0, -2.0], [-7.0, -3.2], [-9.8, -1.4], [-9.6, 1.0], [-8.0, 1.2], [-7.9, 0.0]],
        [[0.0, 3.0], [-1.8, 5.8], [-0.6, 9.0], [2.4, 9.2], [3.0, 7.2], [1.6, 6.8]],
        [[1.6, 2.6], [5.0, 4.6], [8.8, 4.2], [9.4, 1.6], [7.6, 0.8], [7.0, 2.2]],
    ] {
        let c = Cubic::even(&q.map(|[x, y]| v(x, y, 0.0)));
        let t = linspace(0.0, 1.0, 26).collect::<Vec<_>>();
        for (o, h, u) in [(0.0, 0.3, 1.0), (0.62, 0.12, 0.86), (-0.62, 0.12, 0.8)] {
            let (pp, rs): (Vec<_>, Vec<_>) = t
                .iter()
                .filter(|&&t| t <= u)
                .map(|&t| {
                    let (d, r) = (c.slope(t), pt.at(t / u));
                    let n = v(-d[1], d[0], 0.0) / d.len();
                    (c.at(t) + n * (o * r * 1.5) + v(0.0, 0.0, 0.1 + h * r), r * 0.62)
                })
                .unzip();
            f.add(limb(&pp, &rs, 2), 0.18);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1313;
    let diam = 25.0;
    let rr = base_dims(25.0).0;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 27.5, 0.088);
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.0, 1.0), 0.0);
    mist(&mut f);
    mirror(cfg, &mut f);
    casket(cfg, &mut f, &mut rng);
    harp(cfg, &mut f);
    shards(cfg, &mut f, &mut rng);
    let mut g = yokai::new_field(cfg, diam, 27.5, 0.088);
    let gown = Swathe::new(cfg, &GOWN, 9.0, 0.16, 0.0);
    torso(cfg, &mut g);
    g.add(gown.clone(), 0.3);
    girdle(cfg, &mut g, &gown)?;
    panels(cfg, &mut g, &gown);
    for s in [-1.0, 1.0] {
        arm(cfg, &mut g, s);
    }
    sleeves(cfg, &mut g);
    head(cfg, &mut g);
    hair(cfg, &mut g, &mut rng);
    ears(cfg, &mut g);
    hand(cfg, &mut g, WR[-1.0], v(0.8, 0.38, 0.52), v(0.5, 0.1, -0.85), v(0.2, -1.0, 0.0), 17.0, &[30.0, 27.0, 27.0, 30.0], 0.98);
    hand(
        cfg,
        &mut g,
        WR[1.0],
        v(0.0, -0.75, 0.62),
        v(0.0, -0.7, -0.75),
        v(-1.0, 0.0, 0.0),
        19.0,
        &[26.0, 18.0, 20.0, 28.0],
        1.25,
    );
    f.merge(&g);
    f.map(|_, d| d - cfg.pick(0.025, 0.075));
    let head_top = HD.p(v(0.0, 0.4, 2.1))[2];
    figure(yokai::finish(cfg, &mut f, diam, 0.0)?, &[("head_top", head_top)])
}
