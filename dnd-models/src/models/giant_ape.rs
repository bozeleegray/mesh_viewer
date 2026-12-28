//! Giant Ape (#1086), Huge, on the 50 mm Large base: an old silverback that rules a drowned jungle temple. It has torn a
//! column off its stump and swings it overhead, roaring, while the other fist comes down on the stone face of the temple's god.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::common::one_piece;
use crate::kits::fur::{LockFur, fur_pass};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Clenched hand. a: wrist to knuckles, b: back of the hand; the fingers fold towards -b. Returns the grip axis point.
fn fist(o: &mut Vec<Op>, wrist: V3, a: V3, b: V3, s: f64) -> (V3, M3) {
    let a = a.unit();
    let b = (b - a * b.dot(a)).unit();
    let c = a.cross(b);
    let mm = M3([c, a, b]);
    let pp = |x: f64, y: f64, z: f64| wrist + mm * (v(x, y, z) * s);
    o.push(add(Ellipsoid(pp(0.0, 1.7, 0.0), v(2.6, 2.4, 1.45) * s, mm), 0.8));
    for i in 0..4 {
        let x = (i as f64 - 1.5) * 1.35;
        let ln = [0.92, 1.05, 1.0, 0.85][i];
        let kn = pp(x, 3.3 + 0.35 * ln, 0.35);
        let j1 = pp(x * 0.98, 4.6 * ln, -1.5);
        let j2 = pp(x * 0.95, 3.2, -3.3);
        let j3 = pp(x * 0.9, 1.7, -2.9);
        o.push(add(
            Tube::new(&[kn, j1, j2, j3], &vec![0.95, 0.88, 0.8, 0.72].into_iter().map(|q| q * s).collect::<Vec<_>>(), false),
            0.22,
        ));
        o.push(add(Sphere(kn, 1.02 * s), 0.3));
        o.push(add(Sphere(j1, 0.95 * s), 0.2));
    }
    (pp(0.0, 2.9, -1.7), mm)
}

fn thumb(o: &mut Vec<Op>, wrist: V3, mm: M3, s: f64, sx: f64) {
    let pp = |x: f64, y: f64, z: f64| wrist + mm * (v(x, y, z) * s);
    o.push(add(
        Tube::new(
            &[pp(sx * 2.0, 0.6, -0.5), pp(sx * 3.1, 1.9, -1.9), pp(sx * 2.5, 2.9, -3.5), pp(sx * 1.2, 3.0, -4.3)],
            &vec![1.1, 0.95, 0.85, 0.75].into_iter().map(|q| q * s).collect::<Vec<_>>(),
            false,
        ),
        0.35,
    ));
}

/// Grasping foot: broad sole, four toes and a big toe set off to the inside. yaw 0 points to -Y.
fn foot(o: &mut Vec<Op>, an: V3, yaw: f64, s: f64) {
    let mm = rot(0.0, 0.0, yaw);
    let inn = -an[0].signum();
    let pp = |x: f64, y: f64, z: f64| v(an[0], an[1], 0.0) + UP * an[2] + mm * (v(x, y, z) * s);
    o.push(add(Ellipsoid(pp(0.0, 1.3, -0.9), v(1.9, 2.0, 1.6) * s, mm), 0.8));
    o.push(add(Ellipsoid(pp(0.0, -2.0, -1.2), v(2.4, 3.0, 1.25) * s, mm), 0.9));
    for i in 0..4 {
        let x = -inn * (-0.9 + 1.15 * i as f64);
        o.push(add(
            Tube::new(
                &[pp(x, -3.6, -1.0), pp(x * 1.1, -5.3 + 0.35 * i as f64, -0.75), pp(x * 1.15, -6.3 + 0.45 * i as f64, -1.7)],
                &[0.85, 0.82, 0.7].map(|r| r * s),
                false,
            ),
            0.25,
        ));
    }
    o.push(add(
        Tube::new(
            &[pp(inn * 1.5, -0.7, -1.1), pp(inn * 3.2, -2.4, -0.9), pp(inn * 3.7, -4.2, -1.6)],
            &[1.15, 1.0, 0.85].map(|r| r * s),
            false,
        ),
        0.4,
    ));
}

/// Hanging lock of hair from p along d, bending down.
fn lock(cfg: &Cfg, o: &mut Vec<Op>, p: V3, d: V3, ln: f64, r: f64, rng: &mut Rng, sag: f64) {
    let d = d.unit();
    let q = vec![p - d * 0.5, p + d * ln * 0.45, p + d * ln * 0.75 - UP * sag * ln * 0.35 + rng.normal3(0.0, 0.12)];
    let sp = spline(&q, 4);
    o.push(add(Tube::new(&sp, &linspace(r, cfg.pick(0.36, 0.55), sp.len()).collect::<Vec<_>>(), false), 0.35));
}

/// Fluted shaft from a to b with rough broken end(s).
fn column(o: &mut Vec<Op>, a: V3, b: V3, r: f64, seed: u64, stub: bool) -> [V3; 3] {
    let ax = (b - a).unit();
    let (u, vv, _) = frame(ax, UP);
    let ln = (b - a).len();
    let nz = Arc::new(Noise3::new(1.5, seed));
    let nf = 12.0;
    let fn_ = move |p: V3| {
        let d = p - a;
        let [x, y, w] = [u, vv, ax].map(|e| e.dot(d));
        let ang = y.atan2(x);
        let rr = x.hypot(y);
        let n = nz.at(p);
        let side = rr - r + 0.32 * (ang * nf / 2.0).cos().abs().powi(3) + 0.12 * n.max(0.0);
        let jag = 1.3 * (2.0 * ang + seed as f64).sin() * (rr / r) + 0.9 * n;
        side.max((-w + (if stub { 0.0 } else { jag })).max(w - ln + (if stub { jag } else { 0.0 }))) * 0.8
    };
    let e = r + 2.5;
    o.push(add(Func(fn_, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e)), 0.0));
    [u, vv, ax]
}

fn fern(cfg: &Cfg, o: &mut Vec<Op>, x: f64, y: f64, z: f64, ln: f64, rng: &mut Rng, n: usize) {
    let a0 = rng.uniform(0.0, 6.28);
    for i in 0..n {
        let a = a0 + 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.2, 0.2);
        let d = v(a.cos(), a.sin(), 0.0);
        let ll = ln * rng.uniform(0.8, 1.1);
        let sp = spline(
            &[v(x, y, z - 0.3), v(x, y, z) + d * ll * 0.4 + UP * ll * 0.55, v(x, y, z) + d * ll * 0.95 + UP * ll * 0.35],
            6,
        );
        let s = d.cross(UP);
        o.push(add(Tube::new(&sp, &vec![cfg.pick(0.5, 0.65); sp.len()], false), 0.12));
        for j in 3..sp.len() {
            let w = 1.35 * (PI * (0.25 + 0.65 * j as f64 / sp.len() as f64)).sin();
            for sd in [-1.0, 1.0] {
                o.push(add(
                    Cone(sp[j], sp[j] + s * sd * w + d * 0.35 - UP * 0.15, cfg.pick(0.42, 0.6), cfg.pick(0.34, 0.55)),
                    0.12,
                ));
            }
        }
    }
}

/// Toppled stone face: a block with a carved mask, lying back.
fn god_face(o: &mut Vec<Op>, c: V3, mm: M3, s: f64) {
    let ll = Local { c: c, r: mm, s: s };
    let nz = Arc::new(Noise3::new(1.2, 77));
    o.push(add(Displace(ll.cuboid(v(0.0, 0.0, 0.0), v(4.6, 3.0, 5.2), 0.9, M3::ID), grain([(0.12, &nz)]), 0.15), 0.1));
    let f = -3.0; // front plane
    for sx in [-1.0, 1.0] {
        o.push(add(ll.cuboid(v(sx * 1.9, f - 0.1, 2.35), v(1.5, 0.75, 0.42), 0.3, rot(0.0, -sx * 14.0, 0.0)), 0.15));
        o.push(sub(ll.ell(v(sx * 1.9, f - 0.2, 1.1), v(1.25, 0.9, 0.75), M3::ID), 0.1));
        o.push(add(ll.sphere(v(sx * 1.9, f + 0.45, 1.1), 0.78), 0.05));
        o.push(add(ll.cuboid(v(sx * 4.5, f + 1.6, 0.4), v(0.75, 1.1, 2.2), 0.35, M3::ID), 0.1)); // ear ornaments
        o.push(sub(ll.sphere(v(sx * 5.2, f + 1.6, -0.6), 0.45), 0.05));
    }
    o.push(add(ll.cone(v(0.0, f, 2.2), v(0.0, f - 0.55, -0.4), 0.6, 1.0), 0.15));
    o.push(sub(ll.cuboid(v(0.0, f - 0.3, -2.4), v(2.6, 1.0, 1.0), 0.5, M3::ID), 0.08));
    for i in 0..4 {
        o.push(add(ll.cuboid(v((i as f64 - 1.5) * 1.15, f + 0.35, -2.0), v(0.5, 0.6, 0.62), 0.12, M3::ID), 0.04));
    }
    for x in [-3.2_f64, -1.6, 0.0, 1.6, 3.2] {
        // headdress
        o.push(add(ll.cuboid(v(x, f + 1.2, 5.5), v(0.66, 1.6, 0.9 + 0.35 * (3.2 - x.abs()) / 1.6), 0.25, M3::ID), 0.08));
    }
    // cracks running from the blow at the top
    for pts in [
        &[v(0.8, 0.0, 6.0), v(0.4, 0.0, 3.4), v(1.3, 0.0, 1.8), v(0.5, 0.0, -0.6), v(1.2, 0.0, -5.4)][..],
        &[v(0.4, 0.0, 3.4), v(-1.6, 0.0, 3.2), v(-3.0, 0.0, 0.6), v(-4.8, 0.0, 0.0)],
    ] {
        o.push(sub(
            Tube::new(
                &pts.iter().map(|&V3([x, _, z])| ll.p(v(x, f - 0.1, z))).collect::<Vec<_>>(),
                &[0.42, 0.4, 0.36, 0.32, 0.28][..pts.len()],
                false,
            ),
            0.05,
        ));
    }
}

/// Roaring gorilla head; local frame: -y forward, z up. Returns (Local, quiet capsules).
fn head(cfg: &Cfg, o: &mut Vec<Op>, c: V3, mm: M3, s: f64) -> (Local, Vec<(V3, V3, f64)>) {
    let ll = Local { c: c, r: mm, s: s };
    let jt = rot(44.0, 0.0, 0.0); // jaw drop
    let hj = v(0.0, 0.5, -1.9);
    let j = |x: f64, y: f64, z: f64| hj + jt * (v(x, y, z) - hj);
    o.push(add(ll.ell(v(0.0, 0.6, 0.6), v(3.5, 3.9, 3.5), M3::ID), 1.0));
    o.push(add(ll.cone(v(0.0, 0.2, 2.8), v(0.0, 3.0, 3.7), 1.9, 2.1), 1.2)); // crest
    for sx in [-1.0, 1.0] {
        o.push(add(ll.ell(v(sx * 2.7, 0.3, 0.0), v(1.4, 2.4, 2.6), M3::ID), 0.8)); // chewing muscle
        o.push(add(ll.ell(v(sx * 2.2, -2.3, -0.4), v(1.3, 1.3, 1.0), M3::ID), 0.5)); // cheekbone
    }
    // upper jaw
    o.push(add(ll.ell(v(0.0, -3.0, -1.0), v(2.65, 2.5, 1.55), M3::ID), 0.7));
    o.push(add(ll.ell(v(0.0, -4.0, -1.35), v(2.2, 1.7, 1.1), M3::ID), 0.5));
    // lower jaw
    o.push(add(
        Tube::new(
            &[
                ll.p(v(-2.6, 0.6, -2.2)),
                ll.p(j(-2.2, -2.2, -3.1)),
                ll.p(j(-1.4, -4.4, -3.2)),
                ll.p(j(0.0, -5.0, -3.2)),
                ll.p(j(1.4, -4.4, -3.2)),
                ll.p(j(2.2, -2.2, -3.1)),
                ll.p(v(2.6, 0.6, -2.2)),
            ],
            &vec![1.3, 1.15, 1.05, 1.1, 1.05, 1.15, 1.3].into_iter().map(|q| q * s).collect::<Vec<_>>(),
            false,
        ),
        0.6,
    ));
    o.push(add(ll.ell(j(0.0, -2.6, -3.6), v(2.2, 2.6, 0.95), jt), 0.6)); // floor of the mouth
    for sx in [-1.0, 1.0] {
        // stretched cheeks close the corners of the mouth
        o.push(add(
            Tube::new(
                &[ll.p(v(sx * 2.35, -1.9, -1.4)), ll.p(v(sx * 2.45, -1.5, -2.6)), ll.p(j(sx * 2.2, -2.0, -2.8))],
                &[1.0, 0.9, 1.0].map(|r| r * s),
                false,
            ),
            0.6,
        ));
    }
    // mouth cavity
    let mid = rot(22.0, 0.0, 0.0);
    o.push(sub(ll.ell(v(0.0, -3.6, -3.0), v(1.75, 3.3, 1.45), mid), 0.3));
    // brow, eyes
    o.push(add(
        Tube::new(
            &[
                v(-3.1, -1.5, 0.9),
                v(-1.9, -3.1, 1.55),
                v(-0.7, -3.45, 1.35),
                v(0.7, -3.45, 1.35),
                v(1.9, -3.1, 1.55),
                v(3.1, -1.5, 0.9),
            ]
            .into_iter()
            .map(|p| ll.p(p))
            .collect::<Vec<_>>(),
            &vec![0.8, 1.05, 0.9, 0.9, 1.05, 0.8].into_iter().map(|q| q * s).collect::<Vec<_>>(),
            false,
        ),
        0.45,
    ));
    for sx in [-1.0, 1.0] {
        o.push(sub(ll.ell(v(sx * 1.45, -3.35, 0.35), v(0.85, 0.8, 0.55), M3::ID), 0.2));
        o.push(add(ll.sphere(v(sx * 1.42, -2.75, 0.33), 0.66), 0.05));
        o.push(sub(ll.sphere(v(sx * 1.36, -3.45, 0.3), 0.2), 0.03));
        o.push(add(
            Tube::new(
                &[v(0.7, -3.3, -0.2), v(1.45, -3.5, -0.42), v(2.2, -3.0, -0.2)]
                    .into_iter()
                    .map(|V3([x, y, z])| ll.p(v(sx * x, y, z)))
                    .collect::<Vec<_>>(),
                &[0.3, 0.38, 0.3].map(|r| r * s),
                false,
            ),
            0.15,
        ));
        // ear
        o.push(add(ll.ell(v(sx * 3.9, 0.9, 0.9), v(0.55, 1.0, 1.15), rot(0.0, 0.0, sx * 25.0)), 0.25));
        o.push(sub(ll.ell(v(sx * 4.5, 0.6, 0.95), v(0.4, 0.5, 0.65), M3::ID), 0.12));
    }
    // nose: two broad flared wings
    for sx in [-1.0, 1.0] {
        o.push(add(
            Tube::new(
                &[v(0.25, -4.3, 0.3), v(1.15, -4.75, 0.1), v(1.6, -4.85, -0.6), v(0.9, -5.3, -1.05)]
                    .into_iter()
                    .map(|V3([x, y, z])| ll.p(v(sx * x, y, z)))
                    .collect::<Vec<_>>(),
                &vec![0.55, 0.62, 0.62, 0.45].into_iter().map(|q| q * s).collect::<Vec<_>>(),
                false,
            ),
            0.25,
        ));
        o.push(sub(ll.ell(v(sx * 0.72, -5.45, -0.55), v(0.48, 0.9, 0.38), rot(0.0, sx * 20.0, 0.0)), 0.12));
        for k in 0..3 {
            // snarl wrinkles
            o.push(sub(
                Tube::new(
                    &[
                        v(1.9 + 0.3 * k as f64, -4.6 + 0.4 * k as f64, -0.6 + 0.1 * k as f64),
                        v(2.15 + 0.32 * k as f64, -4.4 + 0.45 * k as f64, -1.7),
                    ]
                    .into_iter()
                    .map(|V3([x, y, z])| ll.p(v(sx * x, y, z)))
                    .collect::<Vec<_>>(),
                    &vec![0.16 * s; 2],
                    false,
                ),
                0.12,
            ));
        }
    }
    // lips
    o.push(add(
        Tube::new(
            &[
                v(-2.5, -2.4, -2.3),
                v(-2.1, -4.3, -2.0),
                v(-1.1, -5.45, -1.75),
                v(0.0, -5.75, -1.65),
                v(1.1, -5.45, -1.75),
                v(2.1, -4.3, -2.0),
                v(2.5, -2.4, -2.3),
            ]
            .into_iter()
            .map(|p| ll.p(p))
            .collect::<Vec<_>>(),
            &vec![0.35, 0.42, 0.5, 0.55, 0.5, 0.42, 0.35].into_iter().map(|q| q * s).collect::<Vec<_>>(),
            false,
        ),
        0.6,
    ));
    // teeth
    let r = cfg.pick(0.4, 0.46);
    for i in 0..6 {
        let x = (i as f64 - 2.5) * 0.52;
        let y = -5.35 + 0.22 * x * x;
        if x.abs() < 1.2 {
            o.push(add(ll.cone(v(x, y, -1.8), v(x, y - 0.05, -2.65), r, r * 0.8), 0.05));
            let q = j(x, y + 0.15, -2.4);
            o.push(add(ll.cone(q, q + jt * v(0.0, 0.0, 0.75), r, r * 0.8), 0.05));
        }
    }
    for sx in [-1.0, 1.0] {
        o.push(add(
            Tube::new(
                &[ll.p(v(sx * 1.75, -4.55, -1.8)), ll.p(v(sx * 1.82, -4.85, -2.6)), ll.p(v(sx * 1.78, -4.75, -3.35))],
                &[0.62, 0.52, cfg.pick(0.3, 0.42)].map(|r| r * s),
                false,
            ),
            0.06,
        ));
        let q = j(sx * 1.3, -4.95, -2.5);
        o.push(add(
            Tube::new(
                &[ll.p(q), ll.p(q + jt * v(0.0, -0.1, 0.8)), ll.p(q + jt * v(0.0, 0.05, 1.45))],
                &[0.6, 0.5, cfg.pick(0.3, 0.42)].map(|r| r * s),
                false,
            ),
            0.06,
        ));
        for k in 0..3 {
            let q = j(sx * 1.75, -3.7 + 0.85 * k as f64, -2.5);
            o.push(add(ll.sphere(q, 0.5), 0.06));
            o.push(add(ll.sphere(v(sx * 1.85, -3.5 + 0.85 * k as f64, -2.0), 0.5), 0.06));
        }
    }
    let tg = vec![j(0.0, -0.8, -2.9), j(0.0, -2.4, -2.45), j(0.0, -3.7, -2.55)];
    o.push(add(
        Tube::new(&tg.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), &[0.9, 0.95, 0.7].map(|r| r * s), false),
        0.2,
    ));
    let mut q = vec![
        (ll.p(v(0.0, -2.0, -0.2)), ll.p(v(0.0, -4.6, -1.0)), 3.1 * s),
        (ll.p(j(0.0, -2.0, -3.2)), ll.p(j(0.0, -4.8, -3.2)), 2.4 * s),
    ];
    q.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|sx| (ll.p(v(sx * 0.5, -2.9, 1.3)), ll.p(v(sx * 3.0, -1.7, 0.9)), 1.5 * s))
            .collect::<Vec<_>>(),
    );
    q.extend(
        [-1.0, 1.0].into_iter().map(|sx| (ll.p(v(sx * 3.9, 0.7, 0.9)), ll.p(v(sx * 4.3, 0.7, 0.9)), 1.2 * s)).collect::<Vec<_>>(),
    );
    (ll, q)
}

/// Round slab with softened edges, centre c, half height h.
fn disc(p: V3, c: V3, ax: V3, r: f64, h: f64) -> f64 {
    let d = p - c;
    let w = d.dot(ax);
    let rr = (d[0].powi(2) + d[1].powi(2) + d[2].powi(2) - w.powi(2)).max(0.0).sqrt();
    let (a, b) = (rr - (r - 0.25), w.abs() - (h - 0.25));
    a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.25
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1086;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let ww = r_top + 0.5;
    let mut f = Field::new(v(-ww, -ww, hhh - 0.7), v(ww, ww, hhh + 56.0), cfg.vox(0.2));
    let mut o = Vec::new();
    // trunk
    o.push(add(Ellipsoid(vv(0.0, 6.5, 12.5), v(7.0, 6.2, 6.0), rot(20.0, 0.0, 0.0)), 0.0));
    o.push(add(Ellipsoid(vv(0.0, 3.2, 17.0), v(7.8, 6.8, 7.6), rot(25.0, 0.0, 0.0)), 2.0));
    o.push(add(Ellipsoid(vv(0.0, 0.4, 22.6), v(9.2, 6.6, 7.0), rot(25.0, 0.0, 0.0)), 2.5));
    o.push(add(Cone(vv(-6.0, 1.6, 27.0), vv(6.5, 1.0, 26.2), 4.4, 4.4), 2.0)); // yoke of the shoulders
    o.push(add(Cone(vv(0.0, 1.8, 27.0), vv(0.0, -3.2, 30.0), 5.0, 4.2), 2.0)); // neck
    for sx in [-1.0, 1.0] {
        o.push(add(Ellipsoid(vv(sx * 4.0, -4.6, 23.0), v(4.4, 2.3, 3.4), rot(18.0, 0.0, -sx * 16.0)), 0.6)); // pectorals
        for k in 0..3 {
            // belly muscles
            o.push(add(Ellipsoid(vv(sx * 2.0, -4.2 + 0.75 * k as f64, 18.6 - 2.7 * k as f64), v(2.0, 1.4, 1.4), M3::ID), 0.7));
        }
        o.push(add(Ellipsoid(vv(sx * 6.8, 3.8, 21.0), v(3.0, 4.2, 6.6), rot(20.0, 0.0, 0.0)), 1.5)); // broad back muscle
    }
    // legs
    let kn = Pair([vv(-10.2, -0.4, 9.6), vv(9.6, 1.2, 9.2)]);
    let an = Pair([vv(-9.6, 1.8, 2.8), vv(9.4, 4.0, 2.8)]);
    for sx in [-1.0, 1.0] {
        let hip = vv(sx * 4.6, 6.2, 11.8);
        o.push(add(Tube::new(&[hip, (hip + kn[sx]) / 2.0 + UP * 0.8, kn[sx]], &[5.0, 4.7, 3.3], false), 1.8));
        o.push(add(Tube::new(&[kn[sx], (kn[sx] + an[sx]) / 2.0 + v(0.0, 0.9, 0.3), an[sx]], &[3.2, 3.1, 2.2], false), 1.0));
        foot(&mut o, an[sx], if sx > 0.0 { 20.0 } else { -14.0 }, 1.12);
    }
    // arms: joints
    let sh = Pair([vv(-9.6, 0.8, 27.4), vv(10.0, 0.0, 25.6)]);
    let el = Pair([vv(-17.2, 2.0, 32.0), vv(15.6, -1.5, 16.6)]);
    let wr = Pair([vv(-13.6, -1.8, 41.0), vv(12.2, -10.0, 13.2)]);
    for sx in [-1.0, 1.0] {
        let (a, b, c) = (sh[sx], el[sx], wr[sx]);
        let d1 = (b - a).unit();
        let (u1, v1, w1) = frame(d1, UP);
        let along = M3([w1, v1, u1]);
        o.push(add(Ellipsoid(a + d1 * 0.8, v(5.2, 4.7, 4.7), along), 1.6)); // deltoid
        o.push(add(Tube::new(&[a, (a + b) / 2.0, b], &[4.1, 3.7, 3.0], false), 1.2));
        let bend = (c - b - d1 * (c - b).dot(d1)).unit();
        o.push(add(Ellipsoid(a + (b - a) * 0.56 + bend * 1.3, v(4.0, 2.5, 2.5), along), 0.9)); // biceps
        o.push(add(Ellipsoid(a + (b - a) * 0.5 - bend * 1.4, v(4.4, 2.4, 2.4), along), 0.9)); // triceps
        o.push(add(Tube::new(&[b, b + (c - b) * 0.35, c], &[3.0, 3.6, 2.25], false), 1.0));
    }
    // head
    let hc = vv(0.6, -6.6, 31.0);
    let mh = rot(-10.0, 0.0, 10.0);
    let hs = 1.12;
    let (hl, mut quiet) = head(cfg, &mut o, hc, mh, hs);
    // hands
    let gdir = v(1.0, -0.12, 0.2).unit(); // axis of the column in the fist
    let ha = v(0.12, -0.25, 1.0).unit();
    let ha = (ha - gdir * ha.dot(gdir)).unit();
    let hb = gdir.cross(ha);
    let hb = if hb[1] > 0.0 { hb } else { -hb }; // back of the hand to the rear, palm to the front
    let mut ho = Vec::new();
    let (grip, mr) = fist(&mut ho, wr[-1.0] + ha * 0.4, ha, hb, 1.25);
    thumb(&mut ho, wr[-1.0] + ha * 0.4, mr, 1.25, if mr.0[0].dot(gdir) > 0.0 { 1.0 } else { -1.0 });
    let mut fl = Vec::new();
    let (_, ml) = fist(&mut fl, wr[1.0], v(-0.08, -0.35, -1.0), v(0.15, -1.0, 0.3), 1.3);
    thumb(&mut fl, wr[1.0], ml, 1.3, if ml.0[0][0] < 0.0 { 1.0 } else { -1.0 });
    // hair: fringes
    for sx in [-1.0, 1.0] {
        let (a, b, c) = (sh[sx], el[sx], wr[sx]);
        for (p0, p1, n, r0, l0) in [(a, b, 9, 3.4, 2.6), (b, c, 15, 3.0, 3.4)] {
            let ax = (p1 - p0).unit();
            for i in 0..n {
                let t = (i as f64 + 0.5) / n as f64;
                let t = 0.12 + 0.7 * t;
                let p = p0 + (p1 - p0) * t;
                let side = ax.cross(UP);
                let side = if side.len() > 0.2 { side.unit() } else { v(1.0, 0.0, 0.0) };
                let down = (-UP + ax * ax.dot(UP) + V3::splat(1e-06)).unit();
                let ann = rng.uniform(-1.0, 1.0);
                let d = (down * ann.cos() + side * ann.sin()).unit();
                lock(
                    cfg,
                    &mut o,
                    p + d * r0 * 0.75,
                    d * 0.5 - ax * 0.3 * ax[2].signum() - UP * 0.8,
                    l0 * rng.uniform(0.8, 1.25),
                    rng.uniform(0.75, 1.05),
                    &mut rng,
                    0.5,
                );
            }
        }
        for _ in 0..6 {
            // tuft behind the elbow
            let d = (b - (a + c) / 2.0).unit() + rng.normal3(0.0, 0.3);
            lock(cfg, &mut o, b + d.unit() * 2.1, d - UP * 0.6, rng.uniform(2.8, 3.8), 0.95, &mut rng, 0.5);
        }
    }
    for (z, n, k) in [(9.6, 15, 0.9), (11.6, 14, 1.0), (14.0, 12, 1.03)] {
        // ragged skirt round the hips
        for i in 0..n {
            let a = (-25.0 + 230.0 * (i as f64 + rng.uniform(0.2, 0.8)) / n as f64).to_radians();
            let p = vv(6.9 * k * a.cos(), 6.3 + 5.6 * k * a.sin(), z + rng.uniform(-0.6, 0.6));
            let tw = rng.uniform(-0.45, 0.45);
            lock(
                cfg,
                &mut o,
                p,
                v((a + tw).cos() * 0.35, (a + tw).sin() * 0.35, -1.0),
                rng.uniform(1.8, 3.6),
                rng.uniform(1.0, 1.45),
                &mut rng,
                0.3,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // ruff under the ears
        for k in 0..4 {
            let p = hl.p(v(sx * (3.4 - 0.2 * k as f64), 0.4 + 0.5 * k as f64, -1.2 - 0.6 * k as f64));
            lock(cfg, &mut o, p, v(sx * 0.7, 0.5, -1.0), rng.uniform(2.2, 3.2), 0.9, &mut rng, 0.5);
        }
    }
    f.apply_ops(&o);
    // coat
    let reg = |caps: Vec<(V3, V3, f64)>, flow: V3, (w, ln, amp): (f64, f64, f64), sd: i32| {
        let sd = seed + sd as u64;
        LockFur::plain(&caps, flow.unit(), w * cfg.pick(1.0, 1.3), ln, amp * cfg.pick(1.0, 0.75), sd).strands(cfg, sd, 0.8, 0.42)
    };
    let coat = (1.5, 4.2, 0.8);
    let mut regs = vec![
        reg(vec![(vv(0.0, 4.0, 26.0), vv(0.0, 9.0, 17.0), 9.5)], v(0.0, 0.55, -1.0), coat, 1),
        reg(vec![(vv(0.0, 8.0, 15.0), vv(0.0, 8.0, 9.0), 8.5)], v(0.0, 0.15, -1.0), coat, 2),
        reg(vec![(hl.p(v(0.0, -0.5, 3.4)), hl.p(v(0.0, 3.5, 3.0)), 4.4)], mh * v(0.0, 1.0, 0.1), (1.1, 2.8, 0.5), 3),
    ];
    for sx in [-1.0, 1.0] {
        for (i, (p, q, r)) in (0..).zip([
            (sh[sx], el[sx], 5.4),
            (el[sx], wr[sx], 4.4),
            (vv(sx * 5.0, 6.0, 12.0), kn[sx], 5.4),
            (kn[sx], an[sx], 3.6),
        ]) {
            // hair hangs down the raised forearm
            let fll = if !(sx < 0.0 && i == 1) { (q - p).unit() } else { (p - q).unit() };
            regs.push(reg(vec![(p, q, r)], fll, coat, 10 * i + sx as i32 + 5));
        }
        quiet.push((vv(sx * 3.8, -5.6, 23.4), vv(sx * 3.4, -5.8, 22.6), 3.4));
        quiet.push((an[sx] - UP * 1.2, an[sx] + v(0.0, -7.0, -1.2), 3.4));
        quiet.push((wr[sx], wr[sx] + (wr[sx] - el[sx]).unit() * 3.0, 2.4));
    }
    quiet.push((vv(0.0, -5.5, 19.0), vv(0.0, -3.6, 14.0), 2.6));
    fur_pass(&mut f, &regs, &reg(Vec::new(), v(0.0, 0.2, -1.0), coat, 99), &quiet, 1.3);
    // hands, column
    let mut o = Vec::new();
    o.extend(fl);
    let (ca, cb) = (grip - gdir * 7.5, grip + gdir * 20.5);
    let cr = 2.75;
    column(&mut o, ca, cb, cr, 5, false);
    let (u, vvv, _) = frame(gdir, UP);
    let mc = M3([u, vvv, gdir]);
    for (t, rrr, hh) in [(17.2, cr + 0.55, 0.45), (18.8, cr + 0.9, 0.8)] {
        // capital
        let a = cb - gdir * (20.5 - t);
        o.push(add(Func(move |p: V3| disc(p, a, gdir, rrr, hh), a - V3::splat(5.0), a + V3::splat(5.0)), 0.15));
    }
    o.push(add(Cuboid(cb + gdir * 0.2, v(4.1, 4.1, 1.25), 0.35, mc), 0.1));
    for i in 0..8 {
        // carved leaves on the capital
        let t = 2.0 * PI * i as f64 / 8.0;
        let d = u * t.cos() + vvv * t.sin();
        o.push(add(
            Tube::new(
                &[cb - gdir * 3.0 + d * 2.9, cb - gdir * 1.9 + d * 3.6, cb - gdir * 1.2 + d * 4.0],
                &[0.6, 0.75, 0.6],
                false,
            ),
            0.15,
        ));
    }
    o.extend(ho);
    f.apply_ops(&o);
    // ground
    let mut o = Vec::new();
    let fc = vv(12.2, -13.2, 3.2);
    god_face(&mut o, fc, rot(-38.0, 6.0, 16.0), 0.98);
    let nz = Arc::new(Noise3::new(1.4, seed + 4));
    let rough = grain([(0.14, &nz)]);
    let st = vv(-14.0, 13.0, 0.0); // stump of the column on its plinth
    o.push(add(Displace(Cuboid(st + UP * 0.5, v(4.6, 4.6, 1.3), 0.3, rot(0.0, 0.0, 20.0)), rough.clone(), 0.15), 0.1));
    column(&mut o, st + UP * 1.0, st + UP * 7.0, 2.9, 8, true);
    o.push(add(Func(move |p: V3| disc(p, st + UP * 2.2, UP, 3.7, 0.6), st - V3::splat(5.0), st + V3::splat(8.0)), 0.1));
    for (x, y, z, e, rr) in [
        (4.0, 17.5, 0.9, v(3.2, 2.2, 1.7), v(8.0, -10.0, 25.0)),
        (15.6, 11.5, 0.6, v(2.6, 2.0, 1.5), v(-12.0, 8.0, -30.0)),
        (-15.5, -9.5, 0.6, v(2.7, 1.9, 1.5), v(10.0, 12.0, 40.0)),
        (-6.0, -18.5, 0.3, v(1.8, 1.4, 1.0), v(14.0, 5.0, -20.0)),
        (0.5, -15.0, 0.2, v(1.2, 1.0, 0.8), v(20.0, 25.0, 10.0)),
        (20.0, 1.0, 0.3, v(1.5, 1.6, 1.0), v(5.0, 20.0, 15.0)),
        (9.0, 18.5, 0.2, v(1.4, 1.2, 0.9), v(25.0, 0.0, 50.0)),
        (3.0, -20.0, 0.1, v(0.9, 0.8, 0.7), v(30.0, 20.0, 50.0)),
    ] {
        o.push(add(Displace(Cuboid(vv(x, y, z), e, 0.25, rot(rr[0], rr[1], rr[2])), rough.clone(), 0.15), 0.1));
    }
    // creeper round the stump
    let t = linspace(0.0, 1.0, 26).collect::<Vec<_>>();
    o.push(add(
        Tube::new(
            &t.iter()
                .copied()
                .map(|k| st + v(3.05 * (7.5 * k + 3.2).cos(), 3.05 * (7.5 * k + 3.2).sin(), 2.2 + 4.0 * k))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.45, 0.6); 26],
            false,
        ),
        0.15,
    ));
    for k in t.iter().skip(1).step_by(3) {
        let a = 7.5 * k + 3.2;
        let p = st + v(3.4 * a.cos(), 3.4 * a.sin(), 2.2 + 4.0 * k);
        o.push(add(Ellipsoid(p, v(0.75, 0.75, 0.6), M3::ID), 0.15));
    }
    for (x, y, ln) in [(-19.0, 3.5, 4.2), (17.5, 6.0, 3.8), (-1.5, 20.5, 3.6), (-11.0, -16.5, 3.6)] {
        fern(cfg, &mut o, x, y, hhh, ln, &mut rng, 6);
    }
    f.apply_ops(&o);
    f.floor(hhh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let head_top = hl.p(v(0.0, 2.0, 5.6))[2] - hhh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(one_piece(base.union(&f.to_solid()?), 0.05)?, &[("head_top", head_top)])
}
