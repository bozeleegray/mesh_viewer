//! Bone Naga, Large, 50 mm base (#1107): the skeleton of a great naga, raised to go on guarding a serpent
//! temple that has long since fallen in, rearing over its last intruder with its jaws gaping.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, rot, tangents, v};
use crate::kits::common::{arclen, grain};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::undead::{rf, tube_chunks};
use crate::kits::parts::{Slab, small_skull};
use crate::kits::prims::Disc;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Points on the coil part of the path.
const COIL: usize = 34;

fn ss(x: f64) -> f64 {
    let x = x.max(0.0).min(1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Control points of the column from the tail tip to the base of the skull (z above the base top); the first 34 are the coil.
fn body_path() -> Vec<V3> {
    let (turns, a0) = (1.52, (-128.0_f64).to_radians());
    let coil = linspace(0.0, 1.0, COIL).map(|t| {
        let a = a0 + 2.0 * PI * turns * t;
        let r = 19.6 - 9.6 * t.powf(1.25) + 0.5 * (2.3 * a).sin();
        v(r * a.cos(), r * a.sin(), 0.0)
    });
    let neck = [
        v(0.6, 9.6, 9.5),
        v(-2.4, 9.8, 14.0),
        v(-3.0, 8.4, 19.5),
        v(-1.8, 5.6, 25.0),
        v(-0.3, 2.8, 30.0),
        v(0.5, -0.4, 33.6),
        v(0.4, -4.4, 34.8),
    ];
    coil.chain(neck).collect()
}

/// One station of the spine: position, tangent (toward the head), dorsal and left vectors.
#[derive(Clone, Copy)]
struct Station {
    p: V3,
    t: V3,
    d: V3,
    x: V3,
}

/// The spine resampled at a fixed step of about 0.4 mm.
struct Column {
    len: f64,
    u_rear: f64,
    s: Vec<f64>,
    at: Vec<Station>,
}

/// Rib half width and depth (center of the hoop to the spine) at fraction u of the length; the rearing starts at ur.
fn size(ur: f64, u: f64) -> (f64, f64) {
    if u <= ur {
        let g = ss(u / ur / 0.72);
        return (0.75 + 2.35 * g, 0.62 + 1.6 * g);
    }
    let along = |ys: [f64; 6]| interp((u - ur) / (1.0 - ur), &[0.0, 0.25, 0.5, 0.68, 0.84, 1.0], &ys);
    (along([3.1, 2.6, 2.7, 5.2, 5.0, 2.2]), along([2.2, 2.0, 1.8, 1.1, 0.9, 0.9])) // widest in the hood
}

/// Radius of the vertebral bodies.
fn body_r(u: f64) -> f64 {
    interp(u, &[0.0, 0.12, 0.5, 0.75, 1.0], &[0.42, 0.62, 1.02, 1.0, 0.82])
}

impl Column {
    fn new(hh: f64) -> Column {
        // coil heights follow the rib depth, so find them from the arc length first
        let flat = body_path();
        let along = arclen(&flat);
        let total = along[along.len() - 1];
        let u_rear = along[COIL - 1] / total;
        let lift = |(p, s): (&V3, &f64)| {
            let u = s / total;
            let on_coil = u <= u_rear;
            let z = if on_coil { 1.72 * size(u_rear, u).1 + 0.25 + 1.1 * ss((u / u_rear - 0.9) / 0.1) } else { p[2] };
            v(p[0], p[1], hh + z)
        };
        let qq = spline(&flat.iter().zip(&along).map(lift).collect::<Vec<_>>(), 14);
        let ln = arclen(&qq);
        let len = ln[ln.len() - 1];
        let s = linspace(0.0, len, (len / 0.4) as usize + 1).collect::<Vec<_>>();
        let axes = [0, 1, 2].map(|j| qq.iter().map(|q| q[j]).collect::<Vec<_>>());
        let p = s.iter().map(|&a| V3([0, 1, 2].map(|j| interp(a, &ln, &axes[j])))).collect::<Vec<_>>();
        let t = tangents(&p);
        // dorsal side: up on the coil, swinging to the back of the neck as the column rears
        let dorsal = |(t, s): (&V3, &f64)| {
            let w = ss((s / len - u_rear + 0.02) / 0.1);
            (UP * (1.0 - w) + v(0.0, 0.75, 0.55) * w).perp(*t)
        };
        let mut d = t.iter().zip(&s).map(dorsal).collect::<Vec<_>>();
        for _ in 0..6 {
            // smooth the frame, so the ribs do not jump from one vertebra to the next
            let old = d.clone();
            for i in 1..d.len() - 1 {
                d[i] = (old[i - 1] + old[i] * 2.0 + old[i + 1]) / 4.0;
            }
        }
        let station = |i: usize| {
            let d = d[i].perp(t[i]);
            Station { p: p[i], t: t[i], d, x: d.cross(t[i]) }
        };
        let at = (0..s.len()).map(station).collect();
        Column { len, u_rear, s, at }
    }

    fn at(&self, s: f64) -> Station {
        let last = self.at.len() - 1;
        self.at[((s / self.len * last as f64).round_ties_even().max(0.0) as usize).min(last)]
    }
}

/// Centre line of one rib: a half-hoop from the vertebra out and round to the belly, raked toward the tail.
fn rib_curve(col: &Column, s: f64, sx: f64) -> (Vec<V3>, f64) {
    let u = s / col.len;
    let Station { p, t, d, x } = col.at(s);
    let (w, dep) = size(col.u_rear, u);
    let q = (u - col.u_rear) / (1.0 - col.u_rear);
    let hood = if q > 0.0 { ss((q - 0.52) / 0.12) * ss((1.0 - q) / 0.12) } else { 0.0 };
    let end = ((if q < 0.0 { 139.0 } else { 146.0 }) * (1.0 - hood) + 92.0 * hood).to_radians();
    let rake = 0.9 + 0.5 * hood;
    let mut pts = Vec::new();
    for th in linspace(0.12, end, 9) {
        let (lat, mut down) = (w * th.sin(), dep * (1.0 - th.cos()));
        down -= hood * 0.9 * (th * 0.5).sin(); // the hood ribs lift a little before they droop
        pts.push(p + x * sx * lat - d * down - t * rake * (th / end).powf(1.3));
    }
    (pts, hood)
}

/// Serpent skull at c in the frame M (local -Y forward, Z up), scale s. Returns (ops, cuts, late ops).
fn skull(cfg: &Cfg, c: V3, mm: M3, s: f64) -> (Vec<Op>, Vec<Op>, Vec<Op>, Local) {
    let ll = Local { c: c, r: mm, s: s };
    let m = |r: f64| rf(cfg, r) / s;
    let gape = 34.0_f64.to_radians();
    let (ca, sa) = (gape.cos(), gape.sin());
    let (mut ops, mut cut, mut late) = (Vec::new(), Vec::new(), Vec::new());
    ops.push(add(ll.ell(v(0.0, 1.7, 0.35), v(1.75, 1.95, 1.3), M3::ID), 0.0)); // braincase
    ops.push(add(ll.ell(v(0.0, -0.4, 0.5), v(1.5, 1.9, 0.85), M3::ID), 0.5)); // frontal shield between the orbits
    ops.push(add(ll.ell(v(0.0, -3.0, 0.1), v(1.15, 2.1, 0.72), M3::ID), 0.5)); // snout
    ops.push(add(ll.ell(v(0.0, -4.55, -0.05), v(0.95, 0.75, 0.62), M3::ID), 0.35)); // rostral tip
    ops.push(add(ll.cone(v(0.0, -4.2, 0.55), v(0.0, 2.6, 1.55), m(0.24), m(0.36)), 0.3)); // crest along the top
    for sx in [-1.0, 1.0] {
        ops.push(add(ll.cone(v(sx * 0.95, -2.7, 0.55), v(sx * 1.75, -0.1, 1.05), m(0.36), m(0.5)), 0.25)); // hooded brow
        ops.push(add(ll.cone(v(sx * 1.75, -0.1, 1.05), v(sx * 1.75, 1.7, 1.15), m(0.5), m(0.42)), 0.25));
        for (b, e, r) in [
            (v(1.65, 1.5, 1.2), v(2.35, 4.4, 2.5), 0.5),
            (v(0.85, 2.6, 1.35), v(1.15, 5.2, 2.6), 0.46),
            (v(1.75, 2.2, 0.3), v(2.7, 4.4, 0.75), 0.44),
        ] {
            // crown of backswept spurs
            let (b, e) = (v(sx * b[0], b[1], b[2]), v(sx * e[0], e[1], e[2]));
            let mid = (b + e) / 2.0 + v(0.0, 0.1, -0.28);
            let qq = linspace(0.0, 1.0, 8)
                .map(|t| b * (1.0 - t).powi(2) + mid * (2.0 * (1.0 - t) * t) + e * (t * t))
                .collect::<Vec<_>>();
            let tip = if !cfg.fdm { cfg.tip(0.12) / s } else { m(0.3) };
            ops.push(add(
                Tube::new(
                    &qq.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                    &(0..8).map(|i| s * (m(r) + (tip - m(r)) * (i as f64 / 7.0).powf(1.4))).collect::<Vec<_>>(),
                    false,
                ),
                0.15,
            ));
        }
        // maxilla: the tooth-bearing edge of the snout, and the cheek arch back to the jaw joint
        ops.push(add(ll.cone(v(sx * 0.8, -4.3, -0.45), v(sx * 1.35, -1.2, -0.5), m(0.34), m(0.4)), 0.2));
        ops.push(add(ll.cone(v(sx * 1.35, -1.2, -0.5), v(sx * 1.95, 1.7, -0.75), m(0.38), m(0.36)), 0.15));
        ops.push(add(ll.cone(v(sx * 1.6, 1.5, 0.5), v(sx * 2.05, 2.7, -1.35), m(0.46), m(0.46)), 0.2)); // quadrate
        ops.push(add(ll.cone(v(sx * 1.95, 1.7, -0.75), v(sx * 2.05, 2.7, -1.35), m(0.36), m(0.44)), 0.15));
        cut.push(sub(ll.ell(v(sx * 1.55, -0.85, 0.3), v(0.78, 0.95, 0.66), M3::ID), 0.12)); // orbit
        cut.push(sub(ll.ell(v(sx * 1.95, 1.0, 0.0), v(0.4, 0.75, 0.42), M3::ID), 0.15)); // temporal opening
        cut.push(sub(ll.ell(v(sx * 0.72, -4.45, 0.35), v(0.26, 0.42, 0.24), M3::ID), 0.08)); // nostril
        late.push(add(ll.sphere(v(sx * 0.92, -0.9, 0.3), m(0.4)), 0.05)); // the light in the orbit
    }
    // lower jaw, hinged at the quadrates and dropped open
    let hinge = v(0.0, 2.75, -1.5);
    let rj = M3([v(1.0, 0.0, 0.0), v(0.0, ca, sa), v(0.0, -sa, ca)]);
    let jt = |q: V3| hinge + rj * (q - hinge);
    for sx in [-1.0, 1.0] {
        let qq = [v(sx * 2.05, 2.9, -1.45), v(sx * 1.9, 1.0, -1.75), v(sx * 1.45, -1.6, -1.6), v(sx * 0.5, -4.1, -1.4)]
            .into_iter()
            .map(|q| ll.p(jt(q)))
            .collect::<Vec<_>>();
        let qs = spline(&qq, 6);
        ops.push(add(
            Tube::new(
                &qs,
                &linspace(0.0, 1.0, qs.len())
                    .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.44, 0.56, 0.46, 0.42]))
                    .map(|r| s * m(r))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.15,
        ));
        ops.push(add(ll.cone(jt(v(sx * 1.92, 1.2, -1.6)), jt(v(sx * 1.75, 0.5, -0.85)), m(0.38), m(0.28)), 0.15)); // coronoid process
    }
    ops.push(add(ll.ell(jt(v(0.0, -4.15, -1.4)), v(0.72, 0.45, 0.42), rj), 0.2)); // chin
    // teeth: a pair of long hooked fangs above, a shorter pair below, small back-curved ones along both jaws
    let tip = if !cfg.fdm { 0.08 } else { cfg.r_feature(0.0) };
    let mut fang = |b: V3, drop: f64, back: f64, r: f64| {
        let qq = [b, b + v(0.0, -0.12, drop * 0.4), b + v(0.0, back * 0.35, drop * 0.78), b + v(0.0, back, drop)];
        let qs = spline(&qq.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), 5);
        let nq = qs.len() - 1;
        let r0 = (r * s).max(cfg.r_feature(0.0) + 0.02);
        late.push(add(
            Tube::new(&qs, &(0..nq + 1).map(|i| r0 + (tip - r0) * (i as f64 / nq as f64).powf(1.8)).collect::<Vec<_>>(), false),
            0.08,
        ));
    };
    for sx in [-1.0, 1.0] {
        fang(v(sx * 0.82, -3.95, -0.6), -2.6, 0.75, 0.38);
        let q = jt(v(sx * 0.62, -3.75, -1.2));
        fang(q, 1.35, 0.1, 0.32);
        if !cfg.fdm {
            for i in 0..4 {
                let t = i as f64 / 3.0;
                fang(v(sx * (0.98 + 0.32 * t), -2.9 + 1.75 * t, -0.65), -0.85 + 0.15 * t, 0.3, 0.27);
                let q = jt(v(sx * (0.85 + 0.5 * t), -2.9 + 1.7 * t, -1.3));
                fang(q, 0.72, 0.3, 0.26);
            }
        } else {
            fang(v(sx * 1.15, -2.0, -0.6), -1.0, 0.3, 0.4);
        }
    }
    (ops, cut, late, ll)
}

/// Upright drum: center c, radius r, half height e, edges rounded by `ease`.
fn drum(c: V3, r: f64, e: f64, ease: f64) -> impl Prim {
    let disc = Disc(c, UP, r, e, ease);
    let half = v(r, r, e);
    Func(move |p: V3| disc.at(p), c - half, c + half)
}

/// Dressing: the dais with the urn, the broken stele with its serpent, candle stubs and a skull.
fn temple(cfg: &Cfg, hhh: f64, r_top: f64, seed: u64) -> Result<Manifold> {
    let n1 = Arc::new(Noise3::new(1.1, seed + 9));
    let mut gg = Vec::new();
    // stele behind the coil on the naga's left, snapped across the top
    let ms = rot(-5.0, 0.0, 24.0);
    let sc = v(16.4, 12.2, hhh + 5.6);
    let ss = |q: V3| sc + ms * q;
    gg.push(add(Displace(Cuboid(ss(v(0.0, 0.0, 0.0)), v(3.4, 1.15, 6.4), 0.35, ms), grain([(0.1, &n1)]), 0.12), 0.0));
    gg.push(add(Cuboid(ss(v(0.0, 0.0, -5.2)), v(4.0, 1.8, 0.9), 0.3, ms), 0.1)); // plinth
    gg.push(sub(Cuboid(ss(v(1.9, 0.0, 7.4)), v(3.6, 3.0, 2.0), 0.1, ms * rot(0.0, 32.0, 0.0)), 0.1)); // the break
    gg.push(sub(Cuboid(ss(v(-3.0, 0.0, 7.6)), v(2.4, 3.0, 1.4), 0.1, ms * rot(8.0, -22.0, 0.0)), 0.1));
    let mut qq = Vec::new();
    for a in linspace(0.0, 2.0 * PI * 1.6, 26) {
        // the serpent carved on its face: a coil and a raised head
        let r = 0.55 + 0.17 * a;
        qq.push(ss(v(r * (a + 0.6).cos(), -1.15, -1.3 + r * (a + 0.6).sin())));
    }
    qq.push(ss(v(1.9, -1.15, 1.6)));
    qq.push(ss(v(1.2, -1.15, 2.9)));
    qq.push(ss(v(0.1, -1.15, 3.3)));
    qq.push(ss(v(-1.0, -1.2, 2.8)));
    let line = spline(&qq.iter().step_by(2).chain(qq.last()).copied().collect::<Vec<_>>(), 4);
    let rs = linspace(cfg.r_feature(0.3), cfg.r_feature(0.36), line.len()).collect::<Vec<_>>();
    gg.push(add(Tube::new(&line, &rs, false), 0.08));
    gg.push(add(Ellipsoid(ss(v(-1.15, -1.25, 2.75)), v(0.75, 0.42, 0.48), ms), 0.08));
    // the piece broken off it, lying in front of the plinth
    let mr = rot(9.0, -14.0, 55.0);
    gg.push(add(Displace(Cuboid(v(20.4, 4.9, hhh + 0.75), v(1.9, 1.5, 0.95), 0.3, mr), grain([(0.1, &n1)]), 0.12), 0.0));
    // candle stubs melted onto the flags
    for [x, y, hh, rr] in [[9.6, -17.3, 3.0, 0.95], [12.0, -16.4, 1.9, 1.05]] {
        let b = v(x, y, hhh + 0.1);
        gg.push(add(Ellipsoid(b, v(rr * 1.9, rr * 1.7, 0.45), M3::ID), 0.1));
        gg.push(add(Cone(b, b + UP * hh, rr, rr * 0.92), 0.25));
        gg.push(sub(Sphere(b + UP * (hh + rr * 1.15), rr * 0.75), 0.1));
        gg.push(add(Cone(b + UP * hh, b + UP * (hh + rr + 0.35), cfg.r_feature(0.3), cfg.r_feature(0.24)), 0.08));
        for a in [0.4_f64, 2.3, 4.1] {
            // runs of wax
            let o = v(a.cos(), a.sin(), 0.0) * rr * 0.95;
            gg.push(add(Cone(b + o + UP * (hh * 0.85), b + o * 1.25 + UP * 0.2, cfg.r_feature(0.3), cfg.r_feature(0.36)), 0.12));
        }
    }
    // a skull of the last intruder, rolled up against the coil
    gg.extend(small_skull(cfg, v(-6.2, -21.0, hhh + 1.15), -22.0, -6.0, 10.0, 0.8, true, None));
    // inside the coil: a stepped round dais with the relic it guards, an urn with a serpent on the lid
    let dc = v(-0.4, -1.0, hhh);
    let pp = |x: f64, y: f64, z: f64| dc + v(x, y, z);
    gg.push(add(drum(pp(0.0, 0.0, 0.9), 5.7, 1.1, 0.25), 0.0));
    gg.push(add(drum(pp(0.0, 0.0, 2.6), 4.7, 1.1, 0.25), 0.05));
    gg.push(add(Ring(pp(0.0, 0.0, 3.3), UP.unit(), 4.65, cfg.r_feature(0.36)), 0.08));
    for a in linspace(0.0, 2.0 * PI, 14 + 1).take(14) {
        // carved arcade round the drum
        let o = v(a.cos(), a.sin(), 0.0);
        gg.push(sub(Ellipsoid((dc + o * 4.85) + UP * 2.35, v(0.62, 0.42, 0.55), basis(UP, o)), 0.08));
    }
    let u0 = pp(-1.2, 1.0, 3.6);
    let prof =
        vec![[0.0, 1.05], [0.35, 1.2], [0.8, 0.85], [1.6, 1.45], [2.8, 2.05], [3.9, 1.95], [4.8, 1.25], [5.2, 1.0], [5.6, 1.3]];
    let qp = spline(&prof.iter().copied().map(|[z, r]| v(0.0, z, r)).collect::<Vec<_>>(), 4);
    gg.push(add(
        Tube::new(&qp.iter().map(|q| u0 + UP * q[1]).collect::<Vec<_>>(), &qp.iter().map(|q| q[2]).collect::<Vec<_>>(), false),
        0.1,
    ));
    for [z, r] in [[3.35, 2.03], [5.55, 1.25]] {
        // raised bands
        gg.push(add(Ring(u0 + UP * z, UP.unit(), r, cfg.r_feature(0.3)), 0.06));
    }
    for a in [0.5_f64, 2.4, 3.9, 5.5] {
        // lugs on the shoulder
        gg.push(add(Sphere(u0 + UP * 4.25 + v(a.cos(), a.sin(), 0.0) * 1.8, cfg.r_feature(0.4)), 0.08));
    }
    let lid = u0 + UP * 5.9;
    gg.push(add(Ellipsoid(lid, v(1.35, 1.35, 0.6), M3::ID), 0.05));
    gg.push(add(
        Tube::new(
            &spline(
                &[
                    lid + v(0.75, 0.3, 0.45),
                    lid + v(-0.4, 0.85, 0.6),
                    lid + v(-0.75, -0.2, 0.75),
                    lid + v(0.1, -0.35, 1.1),
                    lid + v(0.2, 0.15, 1.8),
                    lid + v(0.05, -0.2, 2.4),
                    lid + v(0.0, -0.75, 2.45),
                ],
                5,
            ),
            &linspace(0.0, 1.0, 31)
                .map(|t| {
                    interp(
                        t,
                        &[0.0, 0.3, 0.8, 0.95, 1.0],
                        &[cfg.r_feature(0.3), cfg.r_feature(0.42), cfg.r_feature(0.38), cfg.r_feature(0.44), cfg.r_feature(0.32)],
                    )
                })
                .collect::<Vec<_>>(),
            false,
        ),
        0.06,
    ));
    gg.extend(small_skull(cfg, pp(2.1, -2.3, 4.7), 14.0, -4.0, 0.0, 0.74, true, None));
    for [x, y, hh, rr] in [[-2.7, -2.4, 2.4, 0.72], [2.9, 1.9, 3.1, 0.78]] {
        // candles burnt down on the dais
        let b = pp(x, y, 3.6);
        gg.push(add(Ellipsoid(b, v(rr * 1.6, rr * 1.5, 0.4), M3::ID), 0.08));
        gg.push(add(Cone(b, b + UP * hh, rr, rr * 0.9), 0.2));
        gg.push(add(Cone(b + UP * hh, b + UP * (hh + rr + 0.45), cfg.r_feature(0.3), cfg.r_feature(0.24)), 0.08));
    }
    let mut g = Field::from_ops(&gg, cfg.vox(0.12), 0.9);
    g.floor(hhh - 0.6);
    g.within(r_top - 0.35);
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1107;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.145, 0.152));
    let mut rng = Rng::new(seed);
    let col = Column::new(hh);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 43.0), h);
    // the column: a seamless core, then the vertebrae with their processes
    let core = col
        .s
        .iter()
        .copied()
        .map(|s| rf(cfg, body_r(s / col.len) * (0.6 + 0.12 * ss((s / col.len - col.u_rear) / 0.05))))
        .collect::<Vec<_>>();
    let spine = col.at.iter().map(|a| a.p).collect::<Vec<_>>();
    for tb in tube_chunks(&spine, &core, 14, false) {
        f.add(tb, 0.05);
    }
    let (mut sv, mut stations) = (1.2, Vec::new());
    while sv < col.len - 1.2 {
        stations.push(sv);
        sv += 1.55 + 0.8 * body_r(sv / col.len);
    }
    let t_fl = cfg.pick(0.62, 1.04);
    for &s in &stations {
        let u = s / col.len;
        let Station { p, t, d, x } = col.at(s);
        let r = body_r(u);
        let mm = M3([x, d, t]);
        f.add(Ellipsoid(p, v(r * 1.12, r * 0.95, r * 0.78), mm), 0.12); // vertebral body
        // the ball that fits the next one
        f.add(Ellipsoid(p + t * r * 0.72, v(r * 0.86, r * 0.8, rf(cfg, 0.3)), mm), 0.08);
        let hs = (0.55 + 0.95 * r) * (1.0 - 0.35 * ss((u - 0.86) / 0.1)); // neural spine, raked back
        if u > 0.1 {
            f.add(
                FlatCone::new(p + d * r * 0.5, p + d * (r + hs) - t * 0.55 * r, rf(cfg, 0.42 * r + 0.1), rf(cfg, 0.28), t_fl, t)
                    .rounded(0.2),
                0.12,
            );
        }
        for sx in [-1.0, 1.0] {
            // transverse processes: a short wing at the root of each rib
            f.add(
                Cone(
                    p + x * sx * r * 0.6 + d * 0.1,
                    p + x * sx * (r + 0.35) + d * 0.35 * r + t * 0.35,
                    rf(cfg, 0.34),
                    rf(cfg, 0.27),
                ),
                0.1,
            );
        }
    }
    // ribs
    let mut ribs: Vec<[Option<(Vec<V3>, f64)>; 2]> = vec![[None, None]; stations.len()]; // unbroken ones: line and hood
    for (j, s) in stations.iter().copied().enumerate() {
        let u = s / col.len;
        if u < 0.07 || s > col.len - 2.4 {
            continue;
        }
        let (w, _) = size(col.u_rear, u);
        for (side, sx) in [-1.0, 1.0].into_iter().enumerate() {
            let (mut pts, hood) = rib_curve(&col, s, sx);
            let broken = hood == 0.0 && rng.unit() < 0.05 && u > 0.2;
            if broken {
                pts.truncate(5);
            }
            let r0 = rf(cfg, 0.27 + 0.055 * w * (1.0 - 0.35 * hood));
            let r1 = rf(cfg, 0.25);
            let qq = spline(&pts, 3);
            let m = qq.len() - 1;
            f.add(
                Tube::new(
                    &qq,
                    &(0..m + 1)
                        .map(|i| {
                            r0 * (1.0 + 0.18 * (-((i as f64 / m as f64 - 0.12) / 0.1).powi(2)).exp())
                                + (r1 - r0) * (i as f64 / m as f64)
                        })
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.1,
            );
            if !broken {
                ribs[j][side] = Some((qq, hood));
            }
        }
    }
    // dried skin: webs between the hood ribs with torn edges, and scraps on the coil
    let t_sk = cfg.pick(0.62, 1.05);
    let web = |f: &mut Field, a: &[V3], b: &[V3], u0: f64, u1: f64, cut: f64| {
        // point at fraction q of a line
        let along = |line: &[V3], q: f64| {
            let x = q * (line.len() - 1) as f64;
            let i = (x as usize).min(line.len() - 2);
            line[i].lerp(line[i + 1], x - i as f64)
        };
        let (nn, kk) = (7, 2);
        let mut grid = Vec::new();
        for k in 0..kk + 1 {
            let vv = k as f64 / kk as f64;
            let e = u1 - cut * (PI * vv).sin();
            let mut row = Vec::new();
            for i in 0..nn + 1 {
                let q = u0 + (e - u0) * i as f64 / nn as f64;
                row.push(along(a, q) * (1.0 - vv) + along(b, q) * vv);
            }
            grid.push(row);
        }
        for k in 0..kk {
            for i in 0..nn {
                let (aa, bbb, ccc, diamm) = (grid[k][i], grid[k][i + 1], grid[k + 1][i + 1], grid[k + 1][i]);
                f.add(Slab([aa, bbb, ccc], t_sk), 0.05);
                f.add(Slab([aa, ccc, diamm], t_sk), 0.05);
            }
        }
    };
    for j in 0..stations.len() - 1 {
        for side in 0..2 {
            let [Some((a, ha)), Some((b, hb))] = [&ribs[j][side], &ribs[j + 1][side]] else { continue };
            if ha.min(*hb) > 0.25 {
                web(&mut f, a, b, 0.05, rng.uniform(0.74, 0.97), rng.uniform(0.08, 0.3));
            } else if (stations[j] / col.len) < col.u_rear && rng.unit() < 0.16 {
                web(&mut f, a, b, rng.uniform(0.0, 0.25), rng.uniform(0.5, 0.75), rng.uniform(0.1, 0.25));
            }
        }
    }
    // skull on the end of the neck
    let Station { p, t, .. } = col.at(col.len);
    let fwd = v(0.05, -1.0, -0.22).unit();
    let up = (UP - fwd * fwd[2]).unit();
    let mm = M3([(-fwd).cross(up), -fwd, up]);
    let sc = 1.28;
    let c = p + fwd * 2.9 * sc + up * 0.1;
    let (ops, cut, late, ll) = skull(cfg, c, mm, sc);
    f.apply_ops(&ops);
    f.add(Cone(p - t * 1.0, ll.p(v(0.0, 2.9, 0.0)), 1.0, 1.1), 0.3); // occipital joint
    f.apply_ops(&cut);
    f.apply_ops(&late);
    let head_top = ll.p(v(0.0, 1.7, 1.65))[2] - hh;
    // the binding collar on the neck and its broken chain
    let s_c = col.len * (col.u_rear + (1.0 - col.u_rear) * 0.4);
    let Station { p, t, d, x } = col.at(s_c);
    let (w, dep) = size(col.u_rear, s_c / col.len);
    let cc = p - d * dep * 0.72;
    let rc = w.max(dep) + 0.75;
    f.add(Ring(cc, t.unit(), rc, cfg.pick(0.62, 0.72)), 0.12);
    for sg in [-1.0, 1.0] {
        f.add(Ring(cc + t * sg * 0.55, t.unit(), rc + 0.05, rf(cfg, 0.32)), 0.06); // rolled edges
    }
    for a in linspace(0.0, 2.0 * PI, 8 + 1).take(8) {
        f.add(Sphere(cc + (x * a.cos() + d * a.sin()) * (rc + 0.55), rf(cfg, 0.36)), 0.05); // studs
    }
    let front = (-d).unit();
    let q = cc + front * (rc + 0.55);
    let (lr, lk) = (cfg.pick(0.34, 0.52), cfg.pick(0.72, 0.95));
    let dn = v(0.05, -0.12, -1.0).unit();
    for i in 0..4 {
        // chain links, alternately turned, the last one snapped open
        let nrm = if i % 2 == 0 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) };
        let cl = q + dn * (0.55 + 1.55 * lk * i as f64);
        f.add(Ring(cl, nrm.unit(), lk, lr), 0.03);
    }
    let fb = basis(front, UP);
    f.add(Ellipsoid(q - front * 0.1, v(0.7, 0.8, 0.4), fb), 0.1); // staple that holds the chain
    // clip to the base disc and keep the main body
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let m_fig = f.to_solid()?;
    let ground = temple(cfg, hh, r_top, seed)?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    // drop specks only: a real loose piece must fail the single-body check
    let parts = base.union(&ground).union(&m_fig).decompose();
    let m = Manifold::batch_union(&parts.into_iter().filter(|q| q.volume() > 0.3).collect::<Vec<_>>());
    figure(m, &[("head_top", head_top)])
}
