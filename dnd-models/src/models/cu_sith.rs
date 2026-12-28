//! Cù-sìth, Large, 50 mm base: the fairy hound of Scottish folklore, dark green and shaggy, as big as a young bull,
//! with paws as broad as a man's hand and a long tail coiled or plaited over its back. It hunts in silence and then bays
//! three times; whoever is not safe by the third is overtaken by terror. Nursing women it drives off to the fairy mound,
//! to give milk to the children there. Here it stands with its forepaws up on the lintel of the mound's door, head
//! thrown back, at the third bay; the milkmaid's pail and stool lie where she dropped them.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::black_shuck::paw;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord;
use crate::kits::monster::loft::curve3;
use crate::kits::monster::loft::lock;
use crate::kits::monster::loft::muscle;
use crate::kits::monster::loft::row;
use crate::kits::monster::num::arclen;
use crate::kits::monster::num::gradient;
use crate::kits::monster::num::interp3;
use crate::kits::monster::num::units;
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::smax;
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
/// top of the door's lintel above the base top
const LINTEL: f64 = 9.4;
/// y of the mound's drystone front at the door
const FRONT: f64 = -14.0;
/// y of the drystone front: it curves back into the mound on both sides of the door.
fn front(x: f64) -> f64 {
    FRONT + 0.045 * x.powi(2)
}

/// Moor as a height field above the base top, and the mound on it (its front is cut off by `front`).
#[derive(Clone)]
struct Land {
    rr: f64,
    n1: Noise2,
    n2: Noise2,
    n3: Noise2,
    level: Vec<(f64, f64, f64, f64)>,
    prints: Vec<(f64, f64, f64)>,
}

impl Land {
    fn new(r_top: f64, seed: u64) -> Land {
        Land {
            rr: r_top - 0.25,
            n1: Noise2::new(4.6, seed),
            n2: Noise2::new(1.4, seed + 1),
            n3: Noise2::new(0.55, seed + 2),
            level: vec![],
            prints: vec![],
        }
    }
    fn ground(&self, x: f64, y: f64) -> f64 {
        let mut h = 0.95 + 0.28 * self.n1.at(x, y) + 0.17 * self.n2.at(x, y) + 0.08 * self.n3.at(x, y);
        for &(px, py, yaw) in &self.prints {
            // broad tracks pressed into the peat
            let a = f64::to_radians(yaw);
            let (u, vv) = ((x - px) * a.cos() + (y - py) * a.sin(), (x - px) * a.sin() - (y - py) * a.cos());
            let mut d = (u / 1.35).hypot((vv + 0.5) / 1.05) - 1.0;
            for (k, l) in [(-1.5, 1.2), (-0.5, 1.9), (0.5, 1.9), (1.5, 1.2)] {
                d = d.min((((u - k * 1.05) / 0.62_f64).hypot((vv - l) / 0.85) - 1.0) * 0.8);
            }
            h = h - 0.8 * smoothstep(0.12, -0.35, d) + 0.24 * (-((d - 0.3) / 0.22).powi(2)).exp();
        }
        self.rim(h, x, y)
    }
    fn mound(&self, x: f64, y: f64) -> f64 {
        let a = 9.0 - 6.6 * smoothstep(-7.0, 9.0, y) - 2.4 * smoothstep(9.0, 21.0, y);
        let w = smoothstep(14.5, 6.4, x.abs());
        let mut h = 0.9 + a * w - 0.9 * w + 0.35 * self.n1.at(x, y) + 0.24 * self.n2.at(x, y) + 0.1 * self.n3.at(x, y);
        for &(px, py, pr, z) in &self.level {
            let t = smoothstep(pr + 3.5, pr - 0.3, (x - px).hypot(y - py));
            h = h * (1.0 - t) + z * t;
        }
        self.rim(h, x, y)
    }
    fn rim(&self, h: f64, x: f64, y: f64) -> f64 {
        let w = smoothstep(self.rr + 0.1, self.rr - 1.6, x.hypot(y)).powf(0.6);
        h * w - 0.15 * (1.0 - w)
    }
    fn at(&self, x: f64, y: f64) -> f64 {
        let g = self.ground(x, y);
        if y > front(x) { g.max(self.mound(x, y)) } else { g }
    }
}

/// Wolfhound's head in the frame L (x its left, -y toward the nose), jaws open in a bay.
fn head(cfg: &Cfg, f: &mut Field, ll: Local) {
    let p = |q: V3| ll.p(q);
    let up = ll.r.0[2];
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| {
        let q0 = p(v(0.0, y, z));
        [q0[0], q0[1], q0[2], w * ll.s, a * ll.s, b * ll.s]
    };
    f.add(
        Loft::new(
            &vec![
                row(2.2, -0.2, 1.9, 1.5, 1.9),
                row(0.0, 0.15, 2.4, 1.75, 2.1),
                row(-2.0, 0.2, 2.15, 1.5, 1.8),
                row(-3.6, -0.2, 1.6, 1.2, 1.25),
                row(-5.6, -0.4, 1.38, 1.05, 1.05),
                row(-7.6, -0.5, 1.35, 1.05, 1.0),
                row(-8.7, -0.55, 1.05, 0.9, 0.8),
            ],
            Some(up),
            18,
        ),
        0.7,
    );
    let jj = Local { c: p(v(0.0, -0.6, -1.5)), r: ll.r * rot(35.0, 0.0, 0.0), s: ll.s }; // jaw, about the corner of the mouth
    let jp = |y: f64, z: f64, w: f64, a: f64, b: f64| {
        let q0 = jj.p(v(0.0, y, z));
        [q0[0], q0[1], q0[2], w * ll.s, a * ll.s, b * ll.s]
    };
    f.add(
        Loft::new(
            &vec![
                jp(0.8, 0.0, 1.95, 0.9, 1.25),
                jp(-1.6, -0.3, 1.65, 0.6, 1.2),
                jp(-4.2, -0.4, 1.32, 0.55, 0.95),
                jp(-6.3, -0.4, 1.2, 0.55, 0.9),
                jp(-7.4, -0.3, 0.9, 0.5, 0.7),
            ],
            Some(up),
            16,
        ),
        0.5,
    );
    f.sub(jj.ball(v(0.0, -4.2, 0.42), v(0.8, 3.1, 0.48)), 0.15); // floor of the mouth
    f.sub(ll.ball(v(0.0, -4.8, -1.6), v(0.82, 3.0, 0.4)), 0.15); // palate
    f.sub(ll.cone(v(0.0, -1.6, -1.7), v(0.0, -4.0, -2.3), 0.8, 0.85), 0.3); // throat
    let tr = cfg.pick(0.23, 0.36);
    for sx in [-1.0, 1.0] {
        f.add(ll.ball(v(sx * 1.55, -0.9, -0.95), v(0.8, 1.7, 1.3)), 0.5); // jaw muscle
        f.add(ll.cone(v(sx * 2.0, -0.9, -0.1), v(sx * 1.35, -3.5, -0.4), 0.5, 0.36), 0.35); // cheekbone
        // lips, folded back off the teeth and joined behind them
        f.add(
            cord(
                &[
                    (sx * 1.5, -2.2, -2.3),
                    (sx * 1.55, -3.4, -1.55),
                    (sx * 1.42, -5.2, -1.25),
                    (sx * 1.32, -7.3, -1.25),
                    (sx * 0.8, -8.7, -1.1),
                ]
                .into_iter()
                .map(|(x, y, z)| p(v(x, y, z)))
                .collect::<Vec<_>>(),
                &[0.4, 0.42, 0.4, 0.42, 0.35],
            ),
            0.22,
        );
        f.add(
            cord(
                &{
                    let mut all: Vec<V3> = vec![p(v(sx * 1.5, -2.2, -2.3))];
                    all.extend(
                        [(sx * 1.45, -3.0, 0.1), (sx * 1.24, -5.0, 0.08), (sx * 1.02, -6.7, 0.08)]
                            .into_iter()
                            .map(|q| jj.p(v(q.0, q.1, q.2)))
                            .collect::<Vec<_>>(),
                    );
                    all
                },
                &[0.4, 0.35, 0.32, 0.3],
            ),
            0.2,
        );
        for (y, l, r) in [(-7.9, 1.75, 0.46), (-6.7, 0.7, 0.34), (-5.7, 0.8, 0.38), (-4.7, 0.95, 0.42), (-3.7, 0.75, 0.38)] {
            let x = if y > -7.5 { 1.05 } else { 0.92 };
            f.add(ll.cone(v(sx * x, y, -1.2), v(sx * (x + 0.05), y + 0.12 * l, -1.4 - l), r, tr), 0.05);
        }
        for (y, l, r) in [(-6.75, 1.6, 0.43), (-5.6, 0.7, 0.34), (-4.6, 0.8, 0.37), (-3.6, 0.7, 0.35)] {
            let x = if y > -6.3 { 0.98 } else { 0.8 };
            f.add(jj.cone(v(sx * x, y, 0.0), v(sx * (x + 0.05), y + 0.1, 0.2 + l), r, tr), 0.05);
        }
        for x in [0.2, 0.56] {
            f.add(ll.cone(v(sx * x, -8.5 + 0.4 * x, -1.1), v(sx * x, -8.55 + 0.4 * x, -1.75), 0.25, tr.max(0.2)), 0.04);
            f.add(jj.cone(v(sx * x * 0.85, -7.4 + 0.4 * x, 0.0), v(sx * x * 0.85, -7.4 + 0.4 * x, 0.6), 0.25, tr.max(0.2)), 0.04);
        }
        // eye: set deep, glaring down its nose, between heavy lids
        let e = v(sx * 1.3, -2.55, 0.72);
        let a = v(sx * 0.8, -1.0, 0.1).unit();
        f.sub(ll.ball(e + a * 0.45, v(0.8, 0.8, 0.62)), 0.3);
        f.add(ll.sphere(e + a * 0.05, 0.66), 0.0);
        f.sub(ll.sphere(e + a * 0.78, 0.2), 0.03);
        let (i, o) = (v(sx * 0.78, -3.35, 0.42), v(sx * 1.95, -1.9, 0.72));
        f.add(cord(&[p(i), p(e + a * 0.55 + v(0.0, 0.0, 0.42)), p(o)], &[0.22, 0.32, 0.22]), 0.12);
        f.add(cord(&[p(i), p(e + a * 0.52 - v(0.0, 0.0, 0.45)), p(o)], &[0.2, 0.25, 0.2]), 0.12);
        f.add(ll.cone(v(sx * 1.55, -1.3, 1.25), v(sx * 0.55, -3.3, 1.05), 0.46, 0.36), 0.5); // brow ridge
        for j in 0..3 {
            // wrinkles up the side of the muzzle
            let y = -4.6 - 0.95 * j as f64;
            f.sub(
                cord(
                    &[(0.25, 0.25, 0.72), (0.85, 0.0, 0.4), (1.3, 0.15, -0.1), (1.42, 0.5, -0.6)]
                        .into_iter()
                        .map(|(x, dy, z)| p(v(sx * x, y + dy, z)))
                        .collect::<Vec<_>>(),
                    &[0.1, 0.19, 0.19, 0.1],
                ),
                0.16,
            );
        }
        f.add(ll.ball(v(sx * 0.42, -8.95, 0.05), v(0.52, 0.58, 0.5)), 0.2);
        f.sub(ll.ell(v(sx * 0.52, -9.45, 0.02), v(0.28, 0.4, 0.25), rot(0.0, sx * 25.0, 0.0)), 0.06);
        // ears: folded back along the neck, the tips breaking over
        let b = v(sx * 1.75, 0.4, 1.2);
        let line = vec![b, b + v(sx * 0.75, 1.5, 0.75), b + v(sx * 1.15, 3.2, 0.8), b + v(sx * 1.35, 5.0, 0.2)];
        let th = cfg.pick(0.4, 0.58);
        let wd = ll.r * v(sx * 0.25, 0.35, -1.0).unit();
        f.add(
            Loft::new(
                &line
                    .iter()
                    .copied()
                    .zip([1.35, 1.75, 1.25, cfg.pick(0.35, 0.58)])
                    .map(|(q, w)| {
                        let q0 = p(q);
                        [q0[0], q0[1], q0[2], th, w, w]
                    })
                    .collect::<Vec<_>>(),
                Some(wd),
                16,
            )
            .blade(0.0),
            0.25,
        );
        let out = v(sx * 0.72, -0.3, 0.1);
        f.sub(
            Loft::new(
                &line[..3]
                    .iter()
                    .copied()
                    .zip([0.7, 1.1, 0.6])
                    .map(|(q, w)| {
                        let q0 = p(q + out);
                        [q0[0], q0[1], q0[2], 0.3, w, w]
                    })
                    .collect::<Vec<_>>(),
                Some(wd),
                12,
            )
            .blade(0.0),
            0.15,
        );
    }
    f.add(ll.ball(v(0.0, -8.9, 0.15), v(0.62, 0.6, 0.52)), 0.2);
    f.sub(ll.cone(v(0.0, -9.55, -0.1), v(0.0, -9.05, -1.1), 0.12, 0.12), 0.08); // philtrum
    f.sub(ll.cone(v(0.0, -0.6, 2.1), v(0.0, -3.4, 1.0), 0.18, 0.22), 0.4); // furrow between the brows
    // tongue: arched in the bay, its tip curling up over the lower teeth
    f.add(
        Loft::new(
            &[
                (v(0.0, -1.4, 0.1), 0.45, 0.65),
                (v(0.0, -3.4, 0.55), 0.36, 0.8),
                (v(0.05, -5.0, 1.1), 0.33, 0.85),
                (v(0.1, -6.3, 1.45), 0.33, 0.85),
                (v(0.15, -7.2, 2.1), 0.33, 0.62),
            ]
            .into_iter()
            .map(|(q, t, w)| {
                let q0 = jj.p(q);
                [q0[0], q0[1], q0[2], t, w, w]
            })
            .collect::<Vec<_>>(),
            Some(ll.r.0[0]),
            22,
        )
        .blade(0.0),
        0.06,
    );
}

/// Beard, moustache, brows, cheeks and forelock.
fn face_hair(cfg: &Cfg, g: &mut Field, l: Local, seed: u64) {
    let mut stst = Rng::new(seed);
    let jj = Local { c: l.p(v(0.0, -0.6, -1.5)), r: l.r * rot(35.0, 0.0, 0.0), s: l.s };
    let dd = |vv: V3| l.r * vv;
    let fw = cfg.pick(1.0, 1.12);
    let lk = |stst: &mut Rng, g: &mut Field, o: V3, d: V3, ln: f64, w: f64, side: V3, bend: V3, k: f64| {
        g.add(lock(cfg, o, d, ln * stst.uniform(0.88, 1.12), w * fw, side, bend, 0.34, 9, 0.1), k);
    };
    for sx in [-1.0, 1.0] {
        for j in 0..5 {
            // cheeks
            lk(
                &mut stst,
                g,
                l.p(v(sx * (2.1 - 0.1 * j as f64), 0.4, 0.8 - 0.8 * j as f64)),
                dd(v(sx * 0.6, 0.9, -0.3 - 0.1 * j as f64)),
                3.4,
                0.8,
                dd(v(0.0, 0.3, 1.0)),
                dd(v(sx * 0.15, 0.9, -0.7)),
                0.15,
            );
        }
        for j in 0..8 {
            // beard along the jaw, in two overlapping ranks
            let inin = j % 2;
            {
                let a4 = [2.3, 3.6][inin] * stst.uniform(0.8, 1.15);
                lk(
                    &mut stst,
                    g,
                    jj.p(v(sx * (0.95 - 0.5 * inin as f64), -1.7 - 0.72 * j as f64, -0.85 - 0.25 * inin as f64)),
                    jj.r * v(sx * (0.45 - 0.3 * inin as f64), 0.7, -0.9),
                    a4,
                    0.85,
                    jj.r * v(0.0, 1.0, 0.5),
                    dd(v(sx * 0.1, 0.9, -0.6)),
                    0.22,
                )
            };
        }
        for j in 0..2 {
            // moustache, swept back
            lk(
                &mut stst,
                g,
                l.p(v(sx * 1.25, -7.0 + 1.6 * j as f64, -0.75)),
                dd(v(sx * 0.7, 0.8, -0.3)),
                2.2,
                0.5,
                dd(v(0.0, 0.2, 1.0)),
                dd(v(sx * 0.1, 1.0, -0.35)),
                0.15,
            );
        }
        for j in 0..2 {
            // brows
            lk(
                &mut stst,
                g,
                l.p(v(sx * (0.75 + 0.6 * j as f64), -2.75 + 0.55 * j as f64, 1.35)),
                dd(v(sx * 0.45, 0.35, 0.8)),
                2.0,
                0.5,
                dd(v(1.0, 0.3 * sx, 0.0)),
                dd(v(sx * 0.4, 1.0, 0.0)),
                0.15,
            );
        }
    }
    lk(
        &mut stst,
        g,
        jj.p(v(0.0, -7.0, -0.8)),
        jj.r * v(0.0, -0.1, -1.0),
        3.2,
        0.7,
        dd(v(1.0, 0.0, 0.0)),
        dd(v(0.0, 0.75, -0.7)),
        0.15,
    );
    for x in [-0.95, 0.0, 0.95] {
        // forelock
        lk(
            &mut stst,
            g,
            l.p(v(x, -0.9, 1.6)),
            dd(v(0.12 * x, 0.6, 0.8)),
            3.4,
            0.75,
            dd(v(1.0, 0.0, 0.0)),
            dd(v(0.12 * x, 1.0, -0.1)),
            0.15,
        );
    }
}

/// Three-strand plait in a flat coil over the loins, tied off, with a loose tuft.
fn tail(cfg: &Cfg, f: &mut Field, vv: &dyn Fn(f64, f64, f64) -> V3) {
    let (cy, cz) = (12.6, 25.7);
    let mut pts = vec![(0.0, 10.6, 17.9), (0.0, 12.8, 18.4)];
    for a in linspace(-68.0, 370.0, 28) {
        let t = f64::to_radians(a);
        let r = 6.7 - 4.9 * (a + 68.0) / 438.0;
        pts.push((0.0, cy + r * t.cos(), cz + r * t.sin()));
    }
    let c = curve3(&pts.iter().map(|&(x, y, z)| vv(x, y, z)).collect::<Vec<_>>(), 260);
    let s = arclen(&c);
    let tt = units(&gradient(&c));
    let x = v(1.0, 0.0, 0.0);
    let nn = tt.iter().map(|t| t.cross(x)).collect::<Vec<_>>();
    let q = linspace(0.0, s[s.len() - 1], 72).collect::<Vec<_>>();
    let at = |aa: &[V3]| q.iter().map(|&w| interp3(w, &s, aa)).collect::<Vec<_>>();
    let (cc, nn) = (at(&c), at(&nn));
    let size =
        q.iter().map(|&w| interp(w / s[s.len() - 1], &[0.0, 0.15, 0.6, 1.0], &[0.98, 1.1, 0.95, 0.66])).collect::<Vec<_>>();
    let sub = cfg.choose(3, 1);
    // core: no gaps in the plait
    let core = (0..cc.len()).step_by(3).map(|k| row(cc[k], 0.62 * size[k], 0.62 * size[k], 0.62 * size[k])).collect::<Vec<_>>();
    f.add(Loft::new(&core, None, 60), 0.4);
    for i in 0..3 {
        let l = (0..72)
            .map(|k| {
                let ph = 2.0 * PI * (q[k] / 6.4 + i as f64 / 3.0);
                cc[k] + nn[k] * (1.2 * size[k] * ph.sin()) + x * (0.72 * size[k] * (2.0 * ph).sin())
            })
            .collect::<Vec<_>>();
        for j in 0..sub {
            let r = size.iter().map(|&z| z * if sub > 1 { 0.5 } else { 0.88 }).collect::<Vec<_>>();
            let kk = (0..72)
                .map(|k| {
                    let w = 2.0 * PI * (q[k] / 9.0 + j as f64 / 3.0);
                    let o = if sub > 1 { (nn[k] * w.cos() + x * w.sin()) * (0.42 * size[k]) } else { V3::splat(0.0) };
                    l[k] + o
                })
                .collect::<Vec<_>>();
            for a in (0..71).step_by(12) {
                // short lengths: each is evaluated in its own small box
                let b = 72.min(a + 13);
                let rows = (a..b).map(|k| row(kk[k], r[k], r[k], r[k])).collect::<Vec<_>>();
                f.add(Loft::new(&rows, None, 2 * (b - a)).cap(1.0), 0.04);
            }
        }
    }
    let (e, d) = (cc[cc.len() - 1], (cc[cc.len() - 1] - cc[cc.len() - 3]).unit());
    f.add(Ring(e, d, 0.95, cfg.pick(0.34, 0.5)), 0.08); // the tie
    f.add(Sphere(e, 0.9), 0.1);
    let n = d.cross(x);
    for i in 0..7 {
        let a = 2.0 * PI * i as f64 / 7.0;
        let o = x * a.cos() + n * a.sin();
        f.add(lock(cfg, e + o * 0.4, d + o * 0.45, 3.0, 0.62, d.cross(o), d + o * 0.35 - v(0.0, 0.0, 0.3), 0.34, 9, 0.1), 0.12);
    }
}

/// Drystone front with the open door of the mound.
fn door(cfg: &Cfg, f: &mut Field, vv: &dyn Fn(f64, f64, f64) -> V3, rng: &mut Rng, land: &Land) {
    let n = Noise3::new(1.7, 21);
    let n = Arc::new(n);
    let rough = move |p: V3| 0.14 * n.at(p) + 0.07 * n.at(p * 2.7);
    let mut z = 0.9;
    while z < 9.0 {
        let hz = rng.uniform(0.8, 1.05);
        for sx in [-1.0, 1.0] {
            let mut x = 3.9 + rng.uniform(0.0, 0.8);
            while x < 11.5 {
                let w = rng.uniform(0.95, 1.7);
                let cx = sx * (x + w);
                let yy = front(cx);
                if z + 1.5 * hz < land.mound(cx, yy + 0.8) + 0.5 {
                    let yaw = (0.09 * cx).atan().to_degrees();
                    let c = vv(cx, yy + 0.25 + rng.uniform(-0.15, 0.15), z + hz);
                    let turn = rot(0.0, rng.uniform(-4.0, 4.0), yaw);
                    f.add(Displace(Cuboid(c, v(w - 0.06, 1.15, hz - 0.05), 0.35, turn), rough.clone(), 0.25), 0.05);
                }
                x += 2.0 * w;
            }
        }
        z += 2.0 * hz;
    }
    f.sub(Cuboid(vv(0.0, FRONT + 0.6, 3.6), v(2.35, 4.4, 3.1), 0.3, M3::ID), 0.1); // the way in
    for sx in [-1.0, 1.0] {
        f.add(
            Displace(
                Cuboid(vv(sx * 3.25, FRONT + 0.1, 3.4), v(1.05, 1.5, 3.5), 0.35, rot(0.0, sx * 2.5, sx * 4.0)),
                rough.clone(),
                0.25,
            ),
            0.05,
        );
    }
    f.add(
        Displace(Cuboid(vv(0.0, FRONT + 0.45, 7.95), v(6.1, 1.9, LINTEL - 7.95), 0.35, rot(0.0, 0.8, 0.0)), rough.clone(), 0.25),
        0.05,
    );
    f.add(Displace(Cuboid(vv(0.0, FRONT - 1.2, 0.95), v(2.7, 1.1, 0.55), 0.25, M3::ID), rough, 0.25), 0.08); // threshold
    let (r, y) = (cfg.pick(0.2, 0.3), FRONT - 1.5);
    let zz = linspace(-5.3, 5.3, 13)
        .enumerate()
        .map(|(j, x)| vv(x, y, 7.55 + (if j % 2 != 0 { 0.5 } else { -0.4 })))
        .collect::<Vec<_>>();
    for (a, b) in zz.iter().copied().zip(zz[1..].iter().copied()) {
        // chevrons along the lintel
        f.sub(Cone(a, b, r, r), 0.05);
    }
}

/// Leaning standing stone with a triple spiral on the face toward the front.
fn stone(cfg: &Cfg, f: &mut Field, vv: &dyn Fn(f64, f64, f64) -> V3, land: &Land) {
    let (x, y) = (-16.4, 8.2);
    let m = rot(5.0, -7.0, -14.0);
    let c = vv(x, y, land.at(x, y) + 6.6);
    let n = Noise3::new(2.4, 8);
    let crag = move |p: V3| 0.38 * n.at(p) - 0.16 * n.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 1.6)).abs();
    let (pitch, wd) = (cfg.pick(0.62, 0.95), cfg.pick(0.15, 0.25));
    let face_of = move |pt: V3| {
        let q = m.inv(pt - c);
        let (a, b, w) = (q[0], q[1], q[2]);
        let hw = 3.0 - 0.07 * (w + 6.0) - 0.5 * smoothstep(4.0, 8.0, w);
        let body = smax(smax(a.abs() - hw, b.abs() - 1.55, 0.7), w - 7.6 + 0.35 * a, 0.8);
        let q = body + crag(pt);
        let mut rel: f64 = 0.0;
        let face = smoothstep(-0.7, -1.1, b);
        for (px, pz, s) in [(-1.12, 1.9, 1.0), (1.12, 1.9, 1.0), (0.0, 3.85, 1.0)] {
            let (r, t) = ((a - px).hypot(w - pz), (w - pz).atan2(a - px));
            let k = (modulo(r / pitch - s * t / (2.0 * PI), 1.0) - 0.5).abs() * pitch;
            rel = rel.max(smoothstep(wd + 0.08, wd - 0.06, k) * smoothstep(1.2, 1.05, r));
        }
        (q + 0.34 * rel * face) * 0.8
    };
    f.add(Func(face_of, c - v(4.8, 3.6, 8.2), c + v(4.8, 3.6, 9.2)), 0.3);
}

/// Staved milk pail on its side, its milk run out over the ground.
fn pail(cfg: &Cfg, f: &mut Field, vv: &dyn Fn(f64, f64, f64) -> V3, land: &Land) {
    let (x, y) = (14.2, -10.6);
    let ax = v(0.05, -1.0, -0.13).unit();
    let c = vv(x, y, land.at(x, y) + 2.35);
    let s = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let u = s.cross(ax);
    let wall = cfg.pick(0.72, 1.1);
    let fnfn = move |w: V3| {
        let d = w - c;
        let [t, p, q] = [ax, s, u].map(|a| (0..3).map(|i| d[i] * a[i]).sum::<f64>());
        let (r, th) = (p.hypot(q), q.atan2(p));
        let rr = 2.45 + 0.1 * t;
        let stave = (modulo(th * 14.0 / (2.0 * PI), 1.0) - 0.5).abs() * rr * 2.0 * PI / 14.0;
        let hoop = [-1.7, 1.5].into_iter().map(|b| smoothstep(0.42, 0.3, (t - b).abs())).sum::<f64>();
        let out = (r - rr - 0.24 * hoop + 0.16 * (-(stave / 0.13).powi(2)).exp() * (1.0 - hoop)).max(t.abs() - 2.9);
        smax(out, -(r - rr + wall).max(-t - 2.0), 0.1) * 0.9
    };
    f.add(Func(fnfn, c - V3::splat(4.4), c + V3::splat(4.4)), 0.08);
    let hr = cfg.pick(0.34, 0.55); // bail handle, dropped on the ground beside the mouth
    let m = c + ax * 2.4;
    let drop = vv(x - 1.0, y - 5.9, land.at(x - 1.0, y - 5.9) + 0.3);
    let bail = [m + s * 2.7, m + s * 3.0 + ax * 1.6 - u * 1.2, drop, m - s * 2.6 + ax * 1.4 - u * 1.5, m - s * 2.7 - u * 0.4];
    f.add(cord(&bail, &[hr; 5]), 0.08);
    for (dx, dy, a, b) in
        [(0.0, -3.0, 1.6, 1.5), (-0.7, -4.7, 2.3, 1.5), (-2.8, -5.6, 1.9, 1.1), (-4.6, -6.5, 1.1, 0.8), (0.9, -5.6, 1.4, 0.8_f64)]
    {
        let at = vv(x + dx, y + dy, land.at(x + dx, y + dy) + 0.0);
        f.add(Ellipsoid(at, v(a * 1.15, b * 1.15, 0.6), M3::ID), 0.35);
    }
    f.add(Ellipsoid(vv(x - 6.4, y - 6.7, land.at(x - 6.4, y - 6.7)), v(0.6, 0.5, 0.4), M3::ID), 0.1);
}

/// Three-legged milking stool, kicked over.
fn stool(cfg: &Cfg, f: &mut Field, vv: &dyn Fn(f64, f64, f64) -> V3, land: &Land) {
    let (x, y) = (-14.6, -9.4);
    let c = vv(x, y, land.at(x, y) + 2.1);
    let w = v(-0.55, -0.62, 0.36).unit();
    let s = w.cross(v(0.0, 0.0, 1.0)).unit();
    let m = M3([s, w.cross(s), w]);
    let n = Noise2::new(0.5, 4);
    let fnfn = move |p: V3| {
        let d = p - c;
        let [a, b, t]: [f64; 3] = std::array::from_fn(|i| m.0[i][0] * d[0] + m.0[i][1] * d[1] + m.0[i][2] * d[2]);
        let r = a.hypot(b);
        smax(r - 2.6, t.abs() - 0.55 - 0.05 * n.at(a * 2.0, b * 0.3), 0.2)
    };
    f.add(Func(fnfn, c - V3::splat(3.0), c + V3::splat(3.0)), 0.05);
    for i in 0..3 {
        let a = 2.0 * PI * i as f64 / 3.0 + 0.52;
        let o = v(a.cos(), a.sin(), 0.0);
        f.add(Cone(c + m * (o * 1.5 + v(0.0, 0.0, 0.3)), c + m * (o * 2.3 + v(0.0, 0.0, 4.2)), 0.5, cfg.pick(0.42, 0.55)), 0.12);
        f.add(Sphere(c + m * (o * 1.4 - v(0.0, 0.0, 0.45)), 0.42), 0.05); // the leg's end, through the seat
    }
}

/// A lock rooted on the surface of the field at o, lying along the flow of the coat.
#[derive(Clone, Copy)]
struct Tuft {
    lift: f64,
    k: f64,
    t: f64,
    droop: f64,
}

const TUFT: Tuft = Tuft { lift: 0.45, k: 0.16, t: 0.36, droop: 0.35 };

#[allow(clippy::too_many_arguments)]
fn tuft(cfg: &Cfg, f: &mut Field, rng: &mut Rng, mut o: V3, nrm: V3, flow: V3, l: f64, w: f64, how: Tuft) {
    let nrm = nrm.unit();
    for _ in 0..3 {
        // root it on the surface
        o = o - nrm * f.sample(o).clamp(-0.25, 1.0);
    }
    let flow = (flow - nrm * flow.dot(nrm)).unit();
    let d = (flow + nrm * how.lift + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit();
    let b = (flow - nrm * 0.12 + v(0.0, 0.0, -how.droop) + V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)))).unit();
    let l = l * rng.uniform(0.85, 1.15);
    let w = w * rng.uniform(0.85, 1.15);
    let wob = rng.uniform(0.05, 0.12) * rng.choice(&[-1.0, 1.0]);
    f.add(lock(cfg, o - nrm * 0.25, d, l, w, d.cross(nrm), b, how.t, 9, wob), how.k);
}

/// A point of a lofted part, the normal there and the direction of its line.
fn on(lf: &Loft, t: f64, ang: f64, sx: f64) -> (V3, V3, V3) {
    let a = lf.surf(t, ang, sx, 0.0);
    (a, (lf.surf(t, ang, sx, 0.5) - a).unit(), lf.at_t(t).1)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5309;
    let dd = DIAM;
    let (r, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let vv = move |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-r_top - 0.5, -24.9, h - 0.6), v(r_top + 0.5, 24.9, h + 49.0), cfg.vox(0.145));

    // barrel climbing from the croup to the withers; neck thrown up
    let at = |x: f64, y: f64, z: f64, w: f64, a: f64, b: f64| row(vv(x, y, z), w, a, b);
    let barrel = Loft::new(
        &[
            at(0.0, 13.8, 17.2, 1.9, 1.9, 2.3),
            at(0.0, 11.4, 18.8, 3.3, 2.7, 3.2),
            at(0.0, 7.4, 20.4, 3.2, 2.3, 3.1),
            at(0.0, 2.8, 21.9, 3.7, 2.8, 4.3),
            at(0.0, -1.8, 23.7, 4.5, 3.7, 5.6),
            at(0.0, -5.6, 25.4, 4.2, 4.3, 5.5),
            at(0.0, -8.4, 26.2, 3.1, 3.4, 4.2),
        ],
        Some(v(0.0, 0.0, 1.0)),
        36,
    );
    f.add(barrel.clone(), 0.0);
    let neck = Loft::new(
        &[
            at(0.0, -4.6, 26.6, 3.5, 3.4, 4.4),
            at(0.0, -7.4, 30.0, 3.2, 3.0, 3.6),
            at(0.1, -9.2, 33.4, 2.8, 2.6, 3.0),
            at(0.3, -10.2, 36.2, 2.4, 2.2, 2.4),
        ],
        Some(v(0.0, 0.9, 0.5)),
        26,
    );
    f.add(neck.clone(), 1.5);
    // legs
    let zt = LINTEL - 0.08;
    let q = |sx: f64, a: [(f64, f64, f64); 4]| a.map(|(x, y, z)| vv(sx * x, y, z));
    let fore = Pair([
        q(-1.0, [(3.0, -7.0, 23.2), (4.3, -4.0, 19.3), (4.1, -7.9, 13.8), (3.9, -10.8, zt)]),
        q(1.0, [(3.0, -7.6, 23.4), (4.3, -5.4, 19.4), (4.1, -9.6, 13.9), (4.1, -11.9, zt)]),
    ]);
    let zh = Pair([1.45, 2.5]);
    let hind = Pair([
        q(-1.0, [(2.7, 11.6, 18.2), (4.4, 8.4, 12.4), (4.2, 15.6, 8.0), (4.4, 15.0, zh[-1.0])]),
        q(1.0, [(2.7, 11.0, 18.2), (4.4, 5.8, 13.0), (4.2, 12.0, 8.9), (4.4, 10.0, zh[1.0])]),
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr, pa] = fore[sx];
        f.add(muscle(barrel.surf(0.80, 24.0, sx, -0.9), sh + v(sx * 0.5, 0.0, -0.6), 1.35, 2.5, 0.62), 0.7);
        f.add(muscle(sh + v(0.0, -1.0, 0.6), el, 1.6, 2.1, 0.75), 0.6);
        f.add(muscle(barrel.surf(0.66, 82.0, sx, -0.6), el + v(0.0, 0.8, 0.3), 1.2, 1.7, 0.6), 0.6);
        f.add(Sphere(el + v(0.0, 0.7, 0.2), 1.1), 0.4);
        f.add(Cone(el, wr, 1.5, 1.12), 0.5);
        f.add(muscle(el, el + (wr - el) * 0.75, 1.6, 1.8, 0.55), 0.4);
        f.add(Ellipsoid(wr, v(1.2, 1.2, 1.25), M3::ID), 0.3);
        paw(cfg, &mut f, wr, pa, sx * 5.0, 1.16);
        let [hp, st, ho, pa] = hind[sx];
        f.add(muscle(hp + v(0.0, 1.0, 1.0), st + v(0.0, 0.5, 0.2), 2.2, 3.3, 0.62), 0.9);
        f.add(muscle(hp + v(0.0, 2.0, 0.0), st + (ho - st) * 0.45 + v(0.0, 0.9, 0.5), 1.5, 1.7, 0.6), 0.7);
        f.add(Sphere(st, 1.5), 0.6);
        f.add(muscle(barrel.surf(0.40, 112.0, sx, -1.0), st + v(-sx * 0.8, 0.2, 0.5), 0.9, 1.5, 0.6), 1.0);
        f.add(Cone(st, ho, 1.55, 0.95), 0.5);
        f.add(muscle(st + v(sx * 0.2, 0.3, 0.1), st + (ho - st) * 0.65, 1.4, 1.7, 0.6), 0.5);
        f.add(Cone(ho + (st - ho) * 0.5 + v(0.0, 1.4, 0.9), ho + v(0.0, 0.85, 0.6), 0.5, 0.55), 0.3);
        f.add(Ellipsoid(ho, v(1.0, 1.2, 1.25), M3::ID), 0.25);
        let w = pa + v(0.0, 0.6, 2.2);
        f.add(Cone(ho, w, 1.02, 1.05), 0.3);
        paw(cfg, &mut f, w, pa, sx * 6.0, 1.1);
    }

    // short coat between the locks: fine streaks running back and down
    let (n1, n2) = (Noise3::new(0.62, seed), Noise3::new(1.7, seed + 5));
    let deep = cfg.pick(0.12, 0.08);
    f.ripple(0.5, |p| {
        let (al, ac) = (0.6 * p[1] - 0.8 * p[2], 0.8 * p[1] + 0.6 * p[2]);
        deep * n1.at(v(p[0], 0.22 * al, ac)) + 0.04 * n2.at(p)
    });

    // the coat
    let down = v(0.0, 0.0, -1.0);
    // lowest rows first, so that each row lies over the one below or behind it
    for t in linspace(0.24, 0.68, 11) {
        // belly fringe
        for sx in [-1.0, 1.0] {
            let (o, nr, tt) = on(&barrel, t + 0.012 * sx, 158.0, sx);
            tuft(cfg, &mut f, &mut rng, o, nr, -tt * 0.6 + down * 0.8, 3.4, 0.8, Tuft { droop: 0.9, ..TUFT });
        }
    }
    for sx in [-1.0, 1.0] {
        // breeches, thighs, hocks, forelegs
        let [hp, st, ho, _] = hind[sx];
        for i in (0..5).rev() {
            let fi = i as f64;
            for j in 0..3 {
                let fj = j as f64;
                let o = hp + (ho - hp) * (0.12 + 0.14 * fi) + v(sx * (1.9 - 0.75 * fj), 1.9 + 0.35 * fj - 0.1 * fi, 0.4);
                let nr = v(sx * (0.9 - 0.4 * fj), 0.8, 0.0);
                tuft(cfg, &mut f, &mut rng, o, nr, v(0.0, 0.45, -1.0), 3.5 - 0.2 * fi, 0.9, Tuft { lift: 0.4, ..TUFT });
            }
        }
        for i in (0..5).rev() {
            let fi = i as f64;
            for j in 0..4 {
                let fj = j as f64;
                let o =
                    hp + (st - hp) * (-0.1 + 0.24 * fi) + v(sx * 1.95, 2.0 - 1.35 * fj - 0.6 * (i % 2) as f64, 1.4 - 0.3 * fj);
                let nr = v(sx * 1.0, -0.1 * fj, 0.15);
                tuft(cfg, &mut f, &mut rng, o, nr, v(0.0, 0.7, -0.9), 3.0, 0.9, Tuft { lift: 0.28, ..TUFT });
            }
        }
        for i in 0..4 {
            let o = ho + (st - ho) * (0.02 + 0.18 * i as f64) + v(0.0, 0.8, 0.5);
            tuft(cfg, &mut f, &mut rng, o, v(sx * 0.2, 1.0, 0.1), down, 2.3, 0.65, TUFT);
        }
        let [sh, el, wr, _] = fore[sx];
        for i in (0..6).rev() {
            let fi = i as f64;
            for e in [-1.0, 1.0] {
                let o = el + (wr - el) * (0.17 * fi - 0.05) + v(e * 0.55, 1.1, 0.1);
                tuft(cfg, &mut f, &mut rng, o, v(e * 0.4, 1.0, -0.1), v(0.0, 0.35, -1.0), 3.1 - 0.25 * fi, 0.75, TUFT);
            }
        }
        for i in (0..3).rev() {
            for j in 0..3 {
                let fj = j as f64;
                let o = sh + (el - sh) * (0.1 + 0.32 * i as f64) + v(sx * 1.65, 1.4 - 1.3 * fj, 0.3);
                let nr = v(sx * 1.0, -0.15 * fj, 0.1);
                tuft(cfg, &mut f, &mut rng, o, nr, v(0.0, 0.5, -1.0), 3.1, 0.9, Tuft { lift: 0.3, ..TUFT });
            }
        }
    }
    for (i, t) in linspace(0.05, 0.62, 11).enumerate() {
        // saddle and flanks: hanging either side of a parting
        for sx in [-1.0, 1.0] {
            for ang in common::arange(if t < 0.36 { 106.0 } else { 118.0 }, 8.0, -19.0) {
                let ang = ang + (7 * (i % 2)) as f64;
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                let flow = -tt * 0.75 + down * (0.35 + 0.6 * ang.to_radians().sin());
                tuft(cfg, &mut f, &mut rng, o, nr, flow, 2.9, 0.82, Tuft { lift: 0.22, t: 0.32, ..TUFT });
            }
        }
    }
    for (t, a0, a1, n) in [(0.70, 175.0, 30.0, 7), (0.79, 175.0, 25.0, 8), (0.88, 175.0, 45.0, 7)] {
        // brisket and shoulders
        for sx in [-1.0, 1.0] {
            for ang in linspace(a0, a1, n) {
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                let o = o + nr * 0.3 * f64::from(ang < 110.0);
                tuft(cfg, &mut f, &mut rng, o, nr, -tt * 0.7 + down * 0.9, 3.7, 0.98, Tuft { lift: 0.42, ..TUFT });
            }
        }
    }
    for (i, t) in linspace(0.1, 0.95, 9).enumerate() {
        // ruff, longest under the throat
        for sx in [-1.0, 1.0] {
            for j in 0..8 {
                let ang = 12.0 + (j as f64 + 0.5 * (i % 2) as f64) * 158.0 / 8.0;
                let (o, nr, tt) = on(&neck, t, ang, sx);
                let l = 3.7 + 1.2 * f64::from(ang > 115.0);
                tuft(cfg, &mut f, &mut rng, o, nr, -tt + down * 0.25, l, 0.98, Tuft { lift: 0.5, ..TUFT });
            }
        }
    }
    for (i, z) in [21.6, 23.2, 24.8, 26.4, 28.0].into_iter().enumerate() {
        // bib over the point of the chest
        for x in linspace(-2.9, 2.9, 5) {
            let x = x + 0.6 * if i % 2 == 0 { 1.0 } else { -1.0 };
            if let Some(hit) = f.surface_point(vv(x, -5.0, z), v(0.0, -1.0, 0.0), 9.0) {
                let (nr, flow) = (v(0.18 * x, -1.0, 0.1), v(-0.06 * x, 0.1, -1.0));
                tuft(cfg, &mut f, &mut rng, hit, nr, flow, 3.9, 1.0, Tuft { lift: 0.4, ..TUFT });
            }
        }
    }
    for (lf, ts) in [(&barrel, linspace(0.42, 0.96, 10).collect::<Vec<_>>()), (&neck, linspace(0.12, 0.9, 7).collect())] {
        // hackles
        for t in ts {
            for (sx, ang) in [(1.0, 0.0), (1.0, 20.0), (-1.0, 20.0)] {
                let (o, nr, tt) = on(lf, f64::min(t + 0.02 * f64::from(ang > 0.0), 0.97), ang, sx);
                tuft(cfg, &mut f, &mut rng, o, nr, -tt, 3.3, 0.8, Tuft { lift: 0.95, droop: 0.0, ..TUFT });
            }
        }
    }
    tail(cfg, &mut f, &vv);

    // the mound and the moor
    let mut land = Land::new(r_top, seed);
    land.level = [-1.0, 1.0].map(|sx: f64| (sx * 4.4, hind[sx][3][1], 2.3, zh[sx] + 0.12)).to_vec();
    land.prints = vec![(-7.6, -18.4, 14.0), (17.6, 0.6, -150.0)];
    let (lo, hi) = (v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 10.6));
    let moor = land.clone();
    f.add(Func(move |p: V3| (p[2] - h - moor.ground(p[0], p[1])) * 0.8, lo, hi), 0.1);
    let moor = land.clone();
    f.add(Func(move |p: V3| smax((p[2] - h - moor.mound(p[0], p[1])) * 0.75, front(p[0]) + 0.6 - p[1], 0.3), lo, hi), 0.1);
    door(cfg, &mut f, &vv, &mut rng, &land);
    stone(cfg, &mut f, &vv, &land);
    pail(cfg, &mut f, &vv, &land);
    stool(cfg, &mut f, &vv, &land);
    for (x, y, s) in [
        (-12.2, 15.8, 1.6),
        (13.2, 14.4, 1.7),
        (16.6, 11.2, 1.0),
        (-20.2, 2.2, 1.2),
        (-19.2, 13.6, 0.9),
        (20.4, -3.4, 0.9),
        (-13.6, 0.8, 1.1),
        (10.8, 4.4, 1.1_f64),
    ] {
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        let nn = Noise3::new(1.3, (s * 10.0 + 40.0 + x) as u64);
        let rock = Cuboid(vv(x, y, land.at(x, y) + 0.25 * s), v(1.5 * s, 1.1 * s, 0.9 * s), 0.5 * s, m);
        f.add(Displace(rock, move |p: V3| 0.28 * nn.at(p), 0.3), 0.2);
    }
    // the fan of stems of a tuft, leaning inward near the rim
    let stem = |j: usize, m: usize, x: f64, y: f64| {
        let (q0, w) = (2.4 * j as f64 + x, ((j as f64 + 0.3) / m as f64).sqrt());
        let mut d = v(q0.cos(), q0.sin(), 0.0) * w;
        if x.hypot(y) > 18.0 {
            // near the rim: lean in
            let o = v(x, y, 0.0) / x.hypot(y);
            d = d - o * (0.85 * d.dot(o).max(0.0));
        }
        (q0, w, d)
    };
    for (x, y, s) in [
        (-9.6, 18.6, 1.0),
        (16.4, 7.0, 1.0),
        (-11.6, 6.4, 0.9),
        (9.8, 17.4, 1.0),
        (-20.8, -4.2, 0.9),
        (0.4, 21.2, 0.9),
        (11.4, -1.6, 0.9),
        (-12.0, -16.6, 0.85),
        (19.8, 5.2, 0.8),
        (-10.6, -4.6, 0.9_f64),
    ] {
        let c = vv(x, y, land.at(x, y) - 0.25); // heather: woody sprigs strung with bells
        let m = cfg.choose(9, 5);
        for j in 0..m {
            let (_, w, d) = stem(j, m, x, y);
            let l = s * rng.uniform(3.3, 4.8) * (1.1 - 0.3 * w);
            let p = [c + d * 0.6, c + d * (0.6 + 0.3 * l) + v(0.0, 0.0, 0.55 * l), c + d * (0.6 + 0.45 * l) + v(0.0, 0.0, l)];
            f.add(cord(&p, &[cfg.pick(0.34, 0.52); 3]), 0.08);
            for &t in cfg.choose::<&[f64]>(&[0.62, 0.74, 0.86, 0.98], &[0.75, 1.0]) {
                let a = 2.4 * t * 7.0 + j as f64;
                let e = if t > 0.5 { p[1] + (p[2] - p[1]) * (2.0 * t - 1.0) } else { p[0] + (p[1] - p[0]) * 2.0 * t };
                f.add(Sphere(e + v(a.cos(), a.sin(), 0.0) * 0.2, cfg.pick(0.4, 0.6)), 0.1);
            }
        }
    }

    // moor grass
    for (x, y, s) in [
        (8.6, -8.0, 1.0),
        (-8.2, -8.6, 1.0),
        (0.3, -6.2, 0.9),
        (7.4, -2.2, 0.9),
        (-7.4, 0.4, 0.9),
        (0.2, 3.0, 1.0),
        (9.0, 1.8, 0.9),
        (-10.4, -1.2, 0.9),
        (-0.6, 12.6, 0.9),
        (10.6, 9.4, 1.0),
        (-9.4, 11.0, 1.0),
        (9.0, -17.6, 0.8),
        (-3.2, -20.8, 0.8),
        (18.8, -7.4, 0.9),
        (4.8, 20.0, 0.9),
        (-16.0, -14.6, 0.9_f64),
    ] {
        let c = vv(x, y, land.at(x, y) - 0.25);
        let m = cfg.choose(9, 5);
        for j in 0..m {
            let (q0, w, d) = stem(j, m, x, y);
            let l = s * rng.uniform(2.4, 3.6) * (1.1 - 0.3 * w);
            let blade = lock(
                cfg,
                c + d * 0.7 * s,
                d * 0.3 + v(0.0, 0.0, 1.0),
                l,
                cfg.pick(0.42, 0.52),
                v(-q0.sin(), q0.cos(), 0.0),
                d * 1.3 + v(0.0, 0.0, 0.45),
                0.3,
                7,
                0.0,
            );
            f.add(blade, 0.08);
        }
    }

    // the face, on this grid and once more on a finer one
    let hl = Local { c: vv(0.4, -10.8, 37.4), r: rot(0.0, 0.0, 9.0) * rot(-34.0, 0.0, 0.0) * rot(0.0, 5.0, 0.0), s: 1.2 };
    let (lo, hi) = (v(-2.9, -10.6, -8.0), v(2.9, -0.6, 2.8)); // the box (head frame) taken from the fine grid
    let mut cor = Vec::new();
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            for z in [lo[2], hi[2]] {
                cor.push(hl.p(v(x, y, z)));
            }
        }
    }
    let (a, b) = cor.iter().fold((cor[0], cor[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let mut g = f.refined(a - V3::splat(0.4), b + V3::splat(0.4), cfg.vox(0.1));
    for q in [&mut f, &mut g] {
        head(cfg, q, hl);
        face_hair(cfg, q, hl, seed + 9);
    }
    let grow = cfg.pick(0.03, 0.05); // a little more body in the finest tips
    f.map(|_, dist| dist - grow);
    g.map(|_, dist| dist - grow);
    f.map(|pt, dist| dist.max((h - 0.55 - pt[2]).max(if pt[2] < h + 1.5 { pt[0].hypot(pt[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|pt, dist| dist.max(pt[0].hypot(pt[1]) - (r - 0.25)));
    f.fill_voids();
    g.fill_voids();
    let head_top = hl.p(v(0.0, -0.2, 1.9))[2] - h;
    let cube = |e: f64| {
        let size = (hi - lo) * hl.s + V3::splat(2.0 * e);
        let (m, c) = (hl.r, hl.p((lo + hi) / 2.0));
        Manifold::cube(size[0], size[1], size[2], true)
            .transform(&std::array::from_fn(|i| if i < 9 { m.0[i / 3][i % 3] } else { c[i - 9] }))
    };
    let mut m = f.to_solid()?.difference(&cube(-0.03)).union(&g.to_solid()?.intersection(&cube(0.0)));
    if !cfg.draft {
        // merge flat runs of voxel facets; from 0.006 up it pinches surfaces together
        m = m.simplify(0.004);
    }
    let m = no_specks(&bevel_base(dd, cfg).union(&m), 60)?;
    figure(common::largest(m), &[("head_top", head_top)])
}
