//! Goristro, Huge, on the 50 mm Large base like the other Huge figures (#1134): the living siege engine of the Abyss
//! coming through the breach it has just made in a castle wall, knuckles on the broken rampart, right fist up for the next blow.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, interp, linspace, rot, v};
use crate::kits::arthro::spike;
use crate::kits::common::arange;
use crate::kits::fiend;
use crate::kits::fur::{Cap, Coat, LockFur, fur_pass};
use crate::kits::ghoul;
use crate::kits::monster::arms::Plate;
use crate::kits::monster::biped::grad;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Where the body bends, and the top of the hump.
struct Joints {
    pelvis: V3,
    chest: V3,
    hump: V3,
    neck: V3,
    head: V3,
    sh: Pair<V3>,
}

/// Fur-free region for the rest of the hide.
struct Bare;

impl Coat for Bare {
    fn caps(&self) -> &[Cap] {
        &[]
    }
    fn value(&self, _: V3) -> f64 {
        0.0
    }
}

/// Massive arm: deltoid, biceps, triceps and a forearm thicker than the upper arm.
fn arm(ops: &mut Vec<Op>, sh: V3, el: V3, wr: V3) {
    ops.push(add(Cone(sh, el, 3.5, 2.7), 0.7));
    ops.push(add(Cone(el, wr, 2.9, 2.2), 0.6));
    let (ax, fa) = ((el - sh).unit(), (wr - el).unit());
    let bend = (fa - ax * fa.dot(ax)).unit();
    let side = ax.cross(bend);
    let (ll, ff) = (el - sh, wr - el);
    fiend::muscle(ops, sh - ax * 2.6, sh + ll * 0.55, 4.3, 4.2, 0.7, 1.12, v(0.0, -1.0, 0.0));
    for s2 in [-1.0, 1.0] {
        // two heads each of biceps and triceps
        fiend::muscle(
            ops,
            sh + ll * 0.28 + bend * 1.6 + side * s2 * 0.95,
            sh + ll * 0.95 + bend * 1.1 + side * s2 * 0.6,
            1.6,
            1.9,
            0.35,
            1.12,
            v(0.0, -1.0, 0.0),
        );
        fiend::muscle(
            ops,
            sh + ll * 0.12 - bend * 1.5 + side * s2 * 1.2,
            sh + ll * 0.86 - bend * 1.4 + side * s2 * 0.8,
            1.9,
            1.9,
            0.4,
            1.12,
            v(0.0, -1.0, 0.0),
        );
        fiend::muscle(
            ops,
            el - fa * 0.6 + side * s2 * 1.4,
            el + ff * 0.72 + side * s2 * 0.9,
            2.2,
            2.5,
            0.45,
            1.12,
            v(0.0, -1.0, 0.0),
        );
    }
    ops.push(add(Sphere(el - bend * 1.4 + ax * 0.4, 1.7), 0.5));
}

/// Clenched fist centred at c: fwd along the forearm, back = back of the hand, thumb = +1 or -1 side.
fn fist(ops: &mut Vec<Op>, c: V3, fwd: V3, back: V3, s: f64, thumb: f64) {
    let mm = basis(fwd, back); // columns: side, back, fwd
    let pp = |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    ops.push(add(Cuboid(pp(0.0, 0.05, -0.05), v(1.38, 0.78, 1.0) * s, 0.55 * s, mm), 0.5));
    ops.push(add(Ellipsoid(pp(0.0, 0.2, -0.7), v(1.15, 0.8, 1.0) * s, mm), 0.5));
    // closes the hollow of the curled fingers
    ops.push(add(Cuboid(pp(0.0, -0.2, 0.75), v(1.3, 0.6, 0.6) * s, 0.3 * s, mm), 0.1));
    for i in 0..4 {
        let (x, r) = ((i as f64 - 1.5) * 0.74, 0.43 - 0.03 * (i as f64 - 1.6).abs());
        ops.push(add(Sphere(pp(x, 0.62, 0.72), 0.5 * s), 0.12));
        fiend::path(
            ops,
            &[pp(x, 0.62, 0.72), pp(x, 0.42, 1.34), pp(x, -0.38, 1.42), pp(x, -0.92, 0.92), pp(x, -0.82, 0.3)],
            &[r * s, r * s * 1.05, r * s, r * s * 0.95, r * s * 0.8],
            0.06,
            4,
        );
    }
    fiend::path(
        ops,
        &[pp(thumb * 1.35, 0.1, -0.5), pp(thumb * 1.6, -0.6, 0.25), pp(thumb * 1.0, -1.2, 0.85), pp(thumb * 0.2, -1.3, 0.95)],
        &[0.5 * s, 0.5 * s, 0.44 * s, 0.36 * s],
        0.15,
        5,
    );
}

/// Torso leaning forward, with a hump over the shoulders and a sagging, ridged belly.
fn body(ops: &mut Vec<Op>, jt: &Joints) {
    let (ch, pv, hp, nk, hd) = (jt.chest, jt.pelvis, jt.hump, jt.neck, jt.head);
    let rt = rot(34.0, 0.0, 0.0);
    let add_ = |ops: &mut Vec<Op>, c: V3, r: V3, k: f64, rr: M3| ops.push(add(Ellipsoid(c, r, rr), k));
    add_(ops, ch, v(8.4, 6.6, 7.6), 0.0, rt);
    ops.push(add(Cone(ch + v(0.0, 1.6, -3.0), pv, 6.0, 5.0), 1.8));
    add_(ops, pv, v(6.2, 4.7, 4.4), 1.4, rt);
    add_(ops, hp, v(7.6, 5.6, 4.6), 2.2, rot(20.0, 0.0, 0.0));
    ops.push(add(Cone(hp + v(0.0, -2.5, -1.5), hd, 4.7, 3.4), 1.6));
    ops.push(add(Cone(nk, hd + v(0.0, 1.2, -1.2), 4.4, 2.9), 1.4));
    for sg in [-1.0, 1.0] {
        add_(ops, ch + v(sg * 3.7, -5.4, -0.2), v(4.3, 2.3, 3.4), 0.4, rot(30.0, sg * 8.0, sg * 20.0)); // pectorals
        add_(ops, ch + v(sg * 6.6, 2.0, -2.0), v(2.6, 4.2, 6.6), 1.4, rot(28.0, sg * 10.0, 0.0)); // lats
        ops.push(add(Cone(hp + v(sg * 2.5, -1.2, 0.6), jt.sh[sg] + v(-sg * 0.6, 0.0, 1.4), 3.6, 3.2), 1.6)); // trapezius
        add_(ops, ch + v(sg * 3.4, 6.0, 0.2), v(3.0, 2.0, 4.6), 0.9, rt); // shoulder blades
        for i in 0..3 {
            // belly blocks
            add_(
                ops,
                pv + v(sg * 1.7, -4.7 - 0.75 * i as f64, 1.0 + 2.4 * i as f64),
                v(1.8, 1.2, 1.35),
                0.25,
                rot(24.0, 0.0, sg * 12.0),
            );
        }
        for i in 0..4 {
            // ribs showing between chest and hip
            add_(
                ops,
                ch + v(sg * (6.7 - 0.25 * i as f64), -2.3 + 0.9 * i as f64, -3.0 - 1.15 * i as f64),
                v(1.3, 2.4, 0.62),
                0.3,
                rot(-24.0, sg * 24.0, sg * 26.0),
            );
        }
    }
}

/// Bellowing bull head at C facing a. Shape goes into ops, crisp parts into det. Returns the local frame function.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Op>, cc: V3, a: V3, s: f64) -> (impl Fn(f64, f64, f64) -> V3 + Copy, M3) {
    let uu = (UP - a * UP.dot(a)).unit();
    let ss = uu.cross(-a); // its left
    let rr = M3([ss, a, uu]);
    let qq = move |x: f64, y: f64, z: f64| cc + (ss * x + a * y + uu * z) * s;
    let ee = |c: V3, r: V3, mm: M3| Ellipsoid(c, r * s, mm);
    ops.push(add(ee(qq(0.0, 0.0, 0.3), v(2.25, 2.4, 2.2), rr), 0.8));
    ops.push(add(ee(qq(0.0, 0.3, 1.75), v(2.0, 1.3, 0.95), rr), 0.5)); // poll
    ops.push(add(Cone(qq(0.0, 1.0, 0.45), qq(0.0, 4.0, -0.25), 1.75 * s, 1.18 * s), 0.6)); // broad nasal bridge
    ops.push(add(ee(qq(0.0, 4.65, -0.4), v(1.62, 0.95, 1.05), rr), 0.4)); // nose pad
    let jr = rr * rot(-27.0, 0.0, 0.0);
    let kk = |x: f64, y: f64, z: f64| qq(0.0, 0.4, -1.35) + jr * v(x, y, z) * s;
    ops.push(add(ee(kk(0.0, 1.9, -0.6), v(1.5, 2.6, 0.85), jr), 0.5));
    ops.push(add(ee(kk(0.0, 4.0, -0.65), v(1.12, 0.8, 0.72), jr), 0.35));
    ops.push(sub(ee(qq(0.0, 3.2, -1.75), v(1.12, 2.5, 0.72), rr * rot(-15.0, 0.0, 0.0)), 0.25)); // mouth
    fiend::path(
        det,
        &[kk(0.0, 0.6, 0.0), kk(0.0, 2.0, 0.3), kk(0.1, 3.3, 0.42), kk(0.15, 4.2, 0.55)],
        &[0.75 * s, 0.75 * s, 0.68 * s, 0.45 * s],
        0.2,
        5,
    );
    for sg in [-1.0, 1.0] {
        ops.push(add(ee(qq(sg * 1.55, 0.9, -0.9), v(0.95, 1.6, 1.25), rr), 0.5)); // jowl
        ops.push(add(Cone(qq(sg * 0.55, 2.35, 1.25), qq(sg * 2.05, 0.75, 1.5), 0.62 * s, 0.72 * s), 0.25)); // brow
        ops.push(add(Cone(qq(sg * 1.85, 0.7, -0.05), qq(sg * 1.35, 2.9, -0.35), 0.5 * s, 0.38 * s), 0.3)); // cheekbone
        let me = rr * rot(0.0, -sg * 18.0, -sg * 40.0);
        ops.push(sub(ee(qq(sg * 1.62, 1.75, 0.68), v(0.8, 0.62, 0.46), me), 0.12));
        ops.push(add(ee(qq(sg * 1.42, 1.5, 0.66), v(0.62, 0.5, 0.4), me), 0.0));
        ops.push(sub(ee(qq(sg * 0.78, 5.35, -0.2), v(0.48, 0.55, 0.4), rr * rot(0.0, sg * 25.0, 0.0)), 0.15)); // nostril
        ops.push(add(
            Tube::new(
                &[qq(sg * 0.35, 5.35, 0.12), qq(sg * 0.85, 5.3, 0.38), qq(sg * 1.35, 4.95, 0.1)],
                &[0.22 * s, 0.27 * s, 0.24 * s],
                false,
            ),
            0.12,
        ));
        for i in 0..3 {
            // wrinkles up the snarling muzzle
            ops.push(sub(
                Tube::new(
                    &[
                        qq(sg * 0.35, 3.6 - 0.62 * i as f64, 1.2),
                        qq(sg * 0.95, 3.4 - 0.62 * i as f64, 0.75),
                        qq(sg * 1.4, 3.0 - 0.62 * i as f64, 0.0),
                    ],
                    &vec![0.13 * s; 3],
                    false,
                ),
                0.12,
            ));
        }
        for (y, x, ln) in [(4.55, 0.42, 0.75), (4.2, 1.0, 1.0), (3.4, 1.12, 0.75), (2.6, 1.15, 0.7)] {
            // upper teeth
            det.push(add(Cone(qq(sg * x, y, -1.0), qq(sg * x, y, -1.15 - ln), 0.34 * s, cfg.pick(0.24, 0.36) * s), 0.06));
        }
        for (y, x, ln) in [(4.35, 0.38, 0.65), (2.7, 1.1, 0.7), (1.9, 1.15, 0.65)] {
            // lower teeth
            det.push(add(Cone(kk(sg * x, y, -0.2), kk(sg * x, y, 0.1 + ln), 0.34 * s, cfg.pick(0.24, 0.36) * s), 0.06));
        }
        for c in spike(kk(sg * 1.02, 3.75, -0.3), jr * v(sg * 0.42, 0.1, 1.0), 2.5 * s, 0.46 * s, cfg.pick(0.32, 0.54), -a * 0.12)
        {
            det.push(add(c, 0.1));
        }
        // ear, slung under the horn, with a ring
        let ed = (ss * sg * 1.0 - a * 0.35 - uu * 0.42).unit();
        let en = (a + ed * -a.dot(ed)).unit();
        let ec = qq(sg * 2.0, -0.35, 0.75);
        let me = M3([en.cross(ed), en, ed]);
        det.push(add(Ellipsoid(ec + ed * 1.9 * s, v(0.85, cfg.pick(0.42, 0.5), 1.75) * s, me), 0.2));
        det.push(sub(Ellipsoid(ec + ed * 2.0 * s + en * 0.5 * s, v(0.48, 0.34, 1.2) * s, me), 0.1));
        det.push(add(
            Ring(ec + ed * 3.35 * s - uu * 0.5 * s, ed.cross(uu).unit(), cfg.pick(0.95, 1.15), cfg.pick(0.33, 0.52)),
            0.04,
        ));
        // horn
        let hh = spline(
            &[
                qq(sg * 1.5, -0.1, 1.65),
                qq(sg * 3.4, -0.5, 2.2),
                qq(sg * 5.4, 0.2, 2.2),
                qq(sg * 6.6, 2.1, 2.3),
                qq(sg * 6.3, 4.4, 3.3),
                qq(sg * 5.4, 5.9, 4.7),
            ],
            9,
        );
        let t = linspace(0.0, 1.0, hh.len()).collect::<Vec<_>>();
        let r: Vec<f64> = t
            .iter()
            .map(|&t| interp(t, &[0.0, 0.35, 0.75, 1.0], &[1.36 * s, 1.18 * s, 0.68 * s, cfg.pick(0.36, 0.55)]))
            .collect();
        det.push(add(
            Tube::new(
                &hh,
                &t.iter()
                    .zip(&r)
                    .map(|(&tt, r)| r + (if tt < 0.62 { 0.12 * (tt * 2.0 * PI * 17.0).cos() } else { 0.0 }))
                    .collect::<Vec<_>>(),
                true,
            ),
            0.25,
        ));
        for u in [0.3, 0.5] {
            // gold bands
            let i = (u * (hh.len() as f64 - 1.0)) as usize;
            let d = (hh[i + 1] - hh[i - 1]).unit();
            det.push(add(Cone(hh[i] - d * 0.55, hh[i] + d * 0.55, r[i] + 0.22, r[i] + 0.22), 0.0));
            for e in [-1.0, 1.0] {
                det.push(add(Ring(hh[i] + d * e * (0.55 + r[i] * 0.55), d.unit(), r[i] + 0.12, cfg.pick(0.33, 0.45)), 0.05));
            }
        }
    }
    det.push(add(Ring(qq(0.0, 5.3, -1.0), ss.unit(), 0.82 * s, cfg.pick(0.24, 0.34) * s), 0.06)); // nose ring
    (qq, rr)
}

/// Cloven hoof with its sole at ft: two smooth wedge-shaped toes, steep in front, with a coronet.
fn cloven(ops: &mut Vec<Op>, ft: V3, sg: f64) {
    for s2 in [-1.0, 1.0] {
        let ry = rot(0.0, 0.0, s2 * 8.0 + sg * 12.0);
        let c = ft + ry * v(s2 * 1.5, -0.6, 0.0);
        let toe = move |p: V3| {
            let (dx, dy, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (x, y) = (dx * ry.0[0][0] + dy * ry.0[0][1], dx * ry.0[1][0] + dy * ry.0[1][1]);
            let t = (z / 3.8).clamp(0.0, 1.0);
            let x = x + s2 * 0.25 * (-y / 3.0).clamp(0.0, 1.0); // toes converge at the tip
            let w = (1.55 - 0.22 * t) * (1.0 + 0.16 * (y + 0.4)).clamp(0.55, 1.1); // pointed in front
            let e = ((x / w).powi(2) + ((y - 1.15 * t) / (3.1 - 1.2 * t)).powi(2)).sqrt();
            let coronet = -0.16 * (-((z - 3.5) / 0.35).powi(2)).exp();
            smax((e - 1.0) * 1.2 + coronet, (z - 3.9).max(-1.0 - z), 0.35) * 0.8
        };
        ops.push(add(Func(toe, c - v(3.6, 3.6, 1.2), c + v(3.6, 3.6, 4.2)), 0.1));
    }
}

/// Ballista bolt sunk at tip, its shaft running out along d for L, with three vanes.
fn bolt(cfg: &Cfg, ops: &mut Vec<Op>, tip: V3, d: V3, ll: f64) {
    let d = d.unit();
    ops.push(add(Cone(tip - d * 2.0, tip + d * ll, cfg.pick(0.55, 0.72), cfg.pick(0.55, 0.72)), 0.12));
    let (u, vv, _) = frame(d, UP);
    for i in 0..3 {
        let a = 2.0 * PI * i as f64 / 3.0 + 0.4;
        let w = u * a.cos() + vv * a.sin();
        ops.push(add(
            Plate::new(
                tip + d * (ll - 4.2),
                d,
                w,
                &[[0.0, 0.0], [0.9, 1.7], [3.6, 1.9], [3.2, 0.0]],
                cfg.pick(0.7, 1.15),
                None,
                0.0,
                None,
                0.1,
            ),
            0.06,
        ));
    }
    ops.push(add(Ring(tip + d * (ll - 4.6), d.unit(), cfg.pick(0.58, 0.75), cfg.pick(0.25, 0.36)), 0.05));
}

/// Coursed masonry wall from x0 to x1; height(x) in mm decides where the courses have broken away.
fn rampart(
    ops: &mut Vec<Op>,
    blocks: &mut Vec<(V3, V3, M3)>,
    core: &mut Vec<Op>,
    x0: f64,
    x1: f64,
    y: f64,
    yaw: f64,
    height: impl Fn(f64) -> f64,
    hh: f64,
    rng: &mut Rng,
) {
    let r0 = rot(0.0, 0.0, yaw);
    let o = v((x0 + x1) / 2.0, y, hh);
    let (ch, half) = (2.3, (x1 - x0) / 2.0);
    for c in 0..7 {
        let z = ch * (c as f64 + 0.5);
        for face in [-1.0, 1.0] {
            let mut x = -half - (if (c + usize::from(face > 0.0)) % 2 == 1 { 2.3 } else { 0.0 });
            while x < half - 0.5 {
                let ll = rng.uniform(4.2, 5.4);
                let (a, b) = (x.max(-half), (x + ll).min(half));
                x += ll;
                if (b - a) < 1.4 || z > height(o[0] + (a + b) / 2.0) {
                    continue;
                }
                let rb = r0 * {
                    let r = V3(std::array::from_fn(|_| rng.uniform(-1.6, 1.6)));
                    rot(r[0], r[1], r[2])
                };
                let p = o + r0 * v((a + b) / 2.0, face * 1.45 + rng.uniform(-0.12, 0.12), z);
                let e = v((b - a) / 2.0 - 0.12, 1.55, ch / 2.0 - 0.08);
                ops.push(add(Cuboid(p, e, 0.3, rb), 0.0));
                blocks.push((p, e, rb));
            }
        }
        for x in arange(-half + 1.2, half - 0.6, 1.0).collect::<Vec<_>>() {
            // rubble core and mortar, set back from the faces
            if z <= height(o[0] + x) {
                ops.push(add(Cuboid(o + r0 * v(x, 0.0, z), v(1.1, 2.55, ch / 2.0 + 0.1), 0.2, r0), 0.0));
                core.push(add(Cuboid(o + r0 * v(x, 0.0, z), v(0.95, 2.3, ch / 2.0 - 0.25), 0.2, r0), 0.0));
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1134;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let jt = Joints {
        pelvis: vv(0.0, 7.4, 17.4),
        chest: vv(0.0, 1.6, 25.0),
        hump: vv(0.0, 2.2, 31.4),
        neck: vv(0.2, -3.0, 26.0),
        head: vv(0.4, -8.2, 27.6),
        sh: Pair([vv(-9.8, 0.4, 31.2), vv(9.8, -0.4, 28.6)]),
    };
    let el = Pair([vv(-17.0, 3.4, 34.0), vv(16.0, 1.6, 20.6)]);
    let wr = Pair([vv(-16.2, -1.4, 42.4), vv(13.8, -7.4, 14.6)]);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 53.0), cfg.vox(0.18));
    // body
    let mut ops = Vec::new();
    body(&mut ops, &jt);
    for sg in [-1.0, 1.0] {
        arm(&mut ops, jt.sh[sg], el[sg], wr[sg]);
    }
    let hock = Pair([vv(-8.4, 9.8, 7.6), vv(7.6, 14.0, 8.0)]);
    let feet = Pair([vv(-8.6, 5.6, 0.9), vv(8.0, 11.2, 0.9)]);
    let knee = Pair([vv(-8.8, 0.8, 12.4), vv(8.4, 5.4, 11.8)]);
    for sg in [-1.0, 1.0] {
        fiend::goat_leg(&mut ops, vv(sg * 4.0, 7.0, 16.8), knee[sg], hock[sg], feet[sg], sg);
        fiend::muscle(&mut ops, vv(sg * 4.6, 6.6, 18.0), knee[sg] + v(0.0, 0.6, 0.8), 3.3, 3.6, 0.7, 1.12, v(0.0, -1.0, 0.0)); // heavier thighs and shins
        ops.push(add(Cone(hock[sg], feet[sg] + v(0.0, 0.4, 2.4), 2.0, 2.0), 0.4));
    }
    let (f_r, f_l) = (2.35, 2.35);
    let fd = Pair([v(0.1, -0.35, 1.0).unit(), v(-0.05, -0.42, -1.0).unit()]);
    let fc = Pair([-1.0, 1.0].map(|sg| wr[sg] + fd[sg] * 3.2));
    fist(&mut ops, fc[-1.0], fd[-1.0], v(-0.25, 1.0, 0.25), f_r, 1.0);
    fist(&mut ops, fc[1.0], fd[1.0], v(0.35, -1.0, 0.35), f_l, -1.0);
    let tail = fiend::path(
        &mut ops,
        &[
            vv(0.0, 11.4, 18.6),
            vv(-0.4, 15.4, 16.6),
            vv(-1.8, 18.2, 11.4),
            vv(-4.4, 19.0, 6.4),
            vv(-8.2, 18.0, 3.6),
            vv(-11.6, 15.6, 2.9),
        ],
        &[1.9, 1.4, 1.1, 1.0, 0.95, 0.95],
        0.6,
        8,
    );
    let aim = v(-0.12, -0.97, -0.2).unit();
    let mut det = Vec::new();
    let (qq, rh) = head(cfg, &mut ops, &mut det, jt.head, aim, 1.5);
    f.apply_ops(&ops);
    // hide, scars, then the coat
    let (n_a, n_b) = (Noise3::new(4.0, seed), Noise3::new(0.9, seed + 1));
    f.ripple(0.9, |p| 0.16 * n_a.at(p) + cfg.pick(0.06, 0.03) * n_b.at(p));
    let scar = |f: &mut Field, o: V3, d: V3, side: V3, ln: f64, n: usize, r: f64| {
        let d = d.unit();
        let side = (side - d * side.dot(d)).unit();
        let across = d.cross(side);
        for i in 0..n {
            let mut pts = Vec::new();
            for t in linspace(-0.5, 0.5, 9) {
                if let Some(q) = f.surface_point(
                    o + side * t * ln + across * ((i as f64 - (n as f64 - 1.0) / 2.0) * 1.5 + 0.8 * t * t),
                    d,
                    14.0,
                ) {
                    pts.push(q);
                }
            }
            if pts.len() > 3 && pts.windows(2).all(|w| (w[1] - w[0]).len() < 2.5) {
                let w = linspace(0.3, PI - 0.3, pts.len()).map(|tt| r * (0.45 + 0.55 * tt.sin())).collect::<Vec<_>>();
                f.sub(Tube::new(&pts, &w, false), 0.18);
            }
        }
    };
    scar(&mut f, jt.chest + v(4.2, -2.0, -1.0), v(0.25, -1.0, -0.1), v(1.0, 0.0, 0.8), 6.0, 3, 0.27);
    scar(&mut f, jt.pelvis + v(-2.0, -1.0, 4.0), v(-0.35, -1.0, 0.0), v(1.0, 0.0, -1.0), 5.0, 2, 0.27);
    scar(&mut f, jt.sh[1.0] + (el[1.0] - jt.sh[1.0]) * 0.35, v(0.8, -0.8, 0.3), v(0.0, 0.3, -1.0), 5.0, 3, 0.27);
    scar(&mut f, vv(-6.6, 4.0, 15.0), v(-0.6, -1.0, 0.1), v(0.5, 0.0, 1.0), 4.6, 2, 0.27);
    let (_, hp, nk) = (jt.chest, jt.hump, jt.neck);
    let (ww, lnn, am) = (1.35, 3.4, 0.62);
    let mut regs = vec![
        LockFur::new(
            cfg,
            vec![(hp + v(-3.5, 0.5, 0.0), hp + v(3.5, 0.5, 0.0), 6.0)],
            v(0.0, 0.75, -0.8).unit(),
            ww,
            lnn,
            am,
            seed,
        ),
        LockFur::new(
            cfg,
            vec![(hp + v(0.0, 3.5, -3.0), jt.pelvis + v(0.0, 3.5, 2.0), 5.0)],
            v(0.0, 0.15, -1.0).unit(),
            ww,
            lnn,
            am,
            seed + 1,
        ),
        LockFur::new(
            cfg,
            vec![(hp + v(0.0, -3.0, -1.0), jt.head + v(0.0, 2.6, 0.4), 4.6)],
            v(0.0, 0.3, -1.0).unit(),
            ww,
            lnn,
            am,
            seed + 2,
        ),
    ];
    for (i, sg) in [-1.0, 1.0].into_iter().enumerate() {
        let fa = (wr[sg] - el[sg]).unit();
        regs.push(LockFur::new(
            cfg,
            vec![(jt.sh[sg] + v(0.0, 0.0, 1.0), jt.sh[sg] + (el[sg] - jt.sh[sg]) * 0.2, 3.9)],
            v(sg * 0.8, 0.1, -0.7).unit(),
            ww,
            lnn,
            am,
            seed + 3 + i as u64,
        ));
        regs.push(LockFur::new(
            cfg,
            vec![(el[sg], el[sg] + (wr[sg] - el[sg]) * 0.62, 3.6)],
            if sg > 0.0 { fa } else { -fa * 0.6 - UP * 0.5 },
            1.2,
            3.0,
            0.55,
            seed + 5 + i as u64,
        ));
        regs.push(LockFur::new(
            cfg,
            vec![(knee[sg] + (hock[sg] - knee[sg]) * 0.35, hock[sg], 2.9), (hock[sg], feet[sg] + v(0.0, 0.0, 3.4), 2.6)],
            v(0.0, 0.25, -1.0).unit(),
            1.1,
            2.8,
            0.5,
            seed + 7 + i as u64,
        ));
        regs.push(LockFur::new(
            cfg,
            vec![(vv(sg * 5.5, 8.6, 16.5), knee[sg] + v(0.0, 2.5, 1.5), 3.4)],
            v(0.0, 0.3, -1.0).unit(),
            1.2,
            3.0,
            0.5,
            seed + 9 + i as u64,
        ));
    }
    fur_pass(&mut f, &regs, &Bare, &[(qq(0.0, 0.8, 0.0), qq(0.0, 5.0, -1.0), 4.0)], 1.0);
    // free locks: mane round the neck, chest ruff, elbows, fetlocks, tail tuft, forelock
    let nz = Noise3::new(0.55, seed + 11);
    let lock = |f: &Field, opss: &mut Vec<Op>, p: V3, d: V3, mut fall: V3, ln: f64, w: f64| {
        let n = grad(f, p);
        if fall.dot(n) < 0.12 {
            fall = (fall - n * (fall.dot(n) - 0.12)).unit();
        }
        let q = spline(
            &[p - d * 0.7 - fall * 0.4, p - d * 0.05 + fall * ln * 0.35, p + d * 0.15 + fall * ln * 0.7, p + d * 0.1 + fall * ln],
            3,
        );
        let r = linspace(0.0, 1.0, q.len())
            .map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.8 * w, w, cfg.pick(0.32, 0.54)]))
            .collect::<Vec<_>>();
        opss.push(add(Displace(Tube::new(&q, &r, true), {
 let nz = nz.clone();
 move |p: V3| 0.09 * nz.at(v(p[0], p[1], p[2] * 0.3))
 }, 0.12), 0.25));
    };
    let mut lk = Vec::new();
    let neck_ax = (jt.head - nk).unit();
    for (ring, (t, nn, ln0)) in [(0.62, 17, 3.4), (0.25, 19, 4.2), (-0.15, 19, 4.6)].into_iter().enumerate() {
        let c = nk + v(0.0, 1.0, 1.0) + (jt.head - nk) * t;
        let (u, vvv, _) = frame(neck_ax, UP);
        for j in 0..nn {
            let a = 2.0 * PI * (j as f64 + 0.5 * (ring % 2) as f64) / nn as f64;
            let d = u * a.cos() + vvv * a.sin();
            if let Some(q) = f.surface_point(c, d, 10.0) {
                let low = (-d[2]).max(0.0);
                lock(
                    &f,
                    &mut lk,
                    q,
                    d,
                    (-neck_ax * 0.8 * (1.0 - low) - UP * (0.5 + 0.6 * low) + d * 0.18).unit(),
                    ln0 * rng.uniform(0.85, 1.15) + 1.0 * low,
                    0.95,
                );
            }
        }
    }
    for row in 0..3 {
        // crest over the hump
        for x in linspace(-1.0, 1.0, 7 - row) {
            if let Some(q) =
                f.surface_point(hp + v(x * 5.4, -1.5 + 2.6 * row as f64, 0.0), v(0.25 * x, 0.12 * row as f64, 1.0), 9.0)
            {
                lock(
                    &f,
                    &mut lk,
                    q,
                    v(0.25 * x, 0.0, 1.0).unit(),
                    v(0.3 * x, 1.0, 0.05 - 0.2 * row as f64).unit(),
                    rng.uniform(3.4, 4.6),
                    1.0,
                );
            }
        }
    }
    for sg in [-1.0, 1.0] {
        let fa = (wr[sg] - el[sg]).unit();
        let e1 = fa.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = fa.cross(e1);
        for (t, nn) in [(0.06, 9), (0.34, 10)] {
            for j in 0..nn {
                let a = 2.0 * PI * (j as f64 + t) / nn as f64;
                let d = e1 * a.cos() + e2 * a.sin();
                if let Some(q) = f.surface_point(el[sg] + (wr[sg] - el[sg]) * t, d, 5.5) {
                    let fl = ((if sg > 0.0 { fa } else { -fa * 0.8 }) + v(0.0, 0.0, -0.35) + d * 0.2).unit();
                    lock(&f, &mut lk, q, d, fl, rng.uniform(2.4, 3.3), 0.75);
                }
            }
        }
        let c = feet[sg] + v(0.0, 0.5, 4.3);
        for j in 0..15 {
            // fetlocks over the hooves
            let a = 2.0 * PI * j as f64 / 15.0;
            let d = v(a.cos(), a.sin(), 0.0);
            lock(&f, &mut lk, c + d * 2.1, d, (d * 0.55 - UP).unit(), rng.uniform(2.2, 3.0), 0.8);
        }
    }
    let dt = (tail[tail.len() - 1] - tail[tail.len() - 3]).unit();
    let sd = dt.cross(UP).unit();
    for (ring, (nn, back, ln, out)) in [(9, 1.2, 3.4, 0.3), (7, 0.2, 4.4, 0.16), (1, 0.0, 5.2, 0.0)].into_iter().enumerate() {
        // brush at the tip, curling forward
        for j in 0..nn {
            let a = 2.0 * PI * (j as f64 + 0.5 * ring as f64) / nn as f64;
            let d = sd * a.cos() + UP * a.sin();
            let p0 = tail[tail.len() - 1] - dt * back + d * (if nn > 1 { 0.7 } else { 0.0 });
            let q = spline(
                &[
                    p0 - dt * 0.5,
                    p0 + dt * ln * 0.35 + d * out * 2.4,
                    p0 + dt * ln * 0.7 + d * out * 2.0 - v(0.0, 0.35, 0.0),
                    p0 + dt * ln - d * 0.25 - v(0.0, 1.1, 0.0),
                ],
                3,
            );
            lk.push(add(
                Tube::new(
                    &q,
                    &linspace(0.0, 1.0, q.len())
                        .map(|t| interp(t, &[0.0, 0.45, 1.0], &[0.8, 0.95, cfg.pick(0.34, 0.54)]))
                        .collect::<Vec<_>>(),
                    true,
                ),
                0.12,
            ));
        }
    }
    for x in linspace(-1.0, 1.0, 7) {
        // forelock
        lock(
            &f,
            &mut lk,
            qq(x * 1.1, 0.7 - 0.3 * x.abs(), 2.25),
            rh.0[2],
            (aim * 0.9 - UP * 0.25 + rh.0[0] * x * 0.5).unit(),
            rng.uniform(2.2, 3.0),
            0.68,
        );
    }
    f.apply_ops(&lk);
    for sg in [-1.0, 1.0] {
        cloven(&mut det, feet[sg] - v(0.0, 0.0, 0.8), sg);
    }
    f.apply_ops(&det);
    // armbands with studs; the loincloth under a belt
    let mut ops = Vec::new();
    for sg in [-1.0, 1.0] {
        let fa = (wr[sg] - el[sg]).unit();
        let c = wr[sg] - fa * 0.6;
        let e1 = fa.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = fa.cross(e1);
        ops.push(add(Cone(c - fa * 0.7, c + fa * 0.7, 2.95, 2.95), 0.0));
        for e in [-1.0, 1.0] {
            ops.push(add(Ring(c + fa * e * 2.1, fa.unit(), 2.72, 0.5), 0.08));
        }
        for j in 0..10 {
            let a = 2.0 * PI * j as f64 / 10.0;
            let d = e1 * a.cos() + e2 * a.sin();
            ops.extend(
                spike(c + d * 2.6, d, 1.35, 0.6, cfg.pick(0.36, 0.54), V3::default())
                    .into_iter()
                    .map(|p| add(p, 0.06))
                    .collect::<Vec<_>>(),
            );
        }
    }
    f.apply_ops(&ops);
    let bc = jt.pelvis + v(0.0, -0.2, 1.4);
    let tilt = rot(14.0, 0.0, 0.0);
    let mut ring: Vec<V3> = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 49) {
        let d = tilt * v(a.sin(), -a.cos(), 0.0);
        let ts: Vec<f64> = arange(0.0, 9.5, f.h * 0.5).collect();
        let skin = |t: f64| f.sample(bc + d * t);
        if let Some(w) = ts.windows(2).find(|w| skin(w[0]) < 0.0 && skin(w[1]) >= 0.0) {
            ring.push(bc + d * w[0]);
        }
    }
    let nearest = |key: &dyn Fn(V3) -> f64| ring.iter().copied().min_by(|a, b| key(*a).total_cmp(&key(*b))).expect("waist");
    let mut ops = Vec::new();
    for (y, wd, ln) in [(-1.0, 3.1, 10.0), (1.0, 3.4, 8.6)] {
        let d = v(0.0, y, 0.0);
        let q = nearest(&|p| p[0].abs() * 3.0 - y * p[1]);
        ops.push(add(
            ghoul::flap(
                q - d * 0.2,
                d.cross(UP),
                d,
                (ln, wd, wd * 1.15),
                cfg.pick(1.15, 1.4),
                (0.3, 3.0),
                seed.strict_add_signed(y as i64),
                ghoul::Hang { lean: 0.1, jag: cfg.pick(0.45, 0.25), ..Default::default() },
            ),
            0.25,
        ));
    }
    for dz in [-0.75, 0.0, 0.75] {
        ops.push(add(
            Tube::new(
                &ring.iter().copied().map(|p| p + UP * dz).collect::<Vec<_>>(),
                &vec![if dz == 0.0 { 0.85 } else { 0.7 }; ring.len()],
                false,
            ),
            0.1,
        ));
    }
    let bp = nearest(&|p| p[1] + 2.0 * p[0].abs()) + v(0.0, -0.6, 0.0);
    ops.push(add(Cone(bp, bp + v(0.0, -0.6, 0.0), 1.9, 1.8), 0.08));
    ops.push(add(Ring(bp + v(0.0, -2.0, 0.0), v(0.0, 1.0, 0.0).unit(), 1.35, 0.34), 0.06));
    ops.push(add(Sphere(bp + v(0.0, -2.1, 0.0), 0.85), 0.08));
    for sg in [-1.0, 1.0] {
        ops.extend(
            spike(bp + v(sg * 1.2, -0.8, 0.9), v(sg, -0.15, 0.7), 2.6, 0.7, cfg.pick(0.34, 0.54), v(-sg * 0.3, 0.0, 0.3))
                .into_iter()
                .map(|c| add(c, 0.1))
                .collect::<Vec<_>>(),
        );
    }
    f.apply_ops(&ops);
    // ballista bolts
    let mut ops = Vec::new();
    for (o, d, ll) in [
        (hp + v(-3.4, 1.5, 0.0), v(-0.35, 0.55, 1.0), 10.0),
        (hp + v(3.8, 2.0, -1.0), v(0.45, 0.95, 0.75), 9.0),
        (jt.sh[1.0] + v(0.0, 0.0, 0.0), v(0.55, 0.1, 1.0), 9.0),
    ] {
        let d = d.unit();
        let q = f.surface_point(o, d, 12.0).ok_or("no skin where q belongs")?;
        bolt(cfg, &mut ops, q, d, ll);
    }
    f.apply_ops(&ops);
    // the breach
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 18.0), cfg.vox(0.18));
    let (mut ops, mut blocks, mut core) = (Vec::new(), Vec::new(), Vec::new());
    let knuckle = fc[1.0][2] - hh - 1.6 * f_l; // height of the wall under the planted fist
    rampart(
        &mut ops,
        &mut blocks,
        &mut core,
        4.8,
        20.6,
        -11.4,
        6.0,
        |x: f64| if x > 9.6 { knuckle + 0.6 } else { if x > 7.4 { 4.8 } else { 2.4 } },
        hh,
        &mut rng,
    );
    rampart(
        &mut ops,
        &mut blocks,
        &mut core,
        -20.6,
        -8.6,
        -11.2,
        -5.0,
        |x: f64| if x < -16.5 { 7.4 } else { if x < -13.0 { 5.2 } else { 2.6 } },
        hh,
        &mut rng,
    );
    for [c, e, r] in [
        [v(-3.6, -16.2, 1.2), v(2.5, 1.5, 1.2), v(12.0, -8.0, 34.0)],
        [v(2.6, -9.0, 1.1), v(2.2, 1.5, 1.15), v(-10.0, 12.0, -20.0)],
        [v(-4.6, -9.6, 0.9), v(1.7, 1.3, 1.0), v(6.0, 14.0, 62.0)],
        [v(14.6, 2.2, 1.1), v(2.3, 1.5, 1.15), v(14.0, 6.0, 50.0)],
        [v(-16.8, 1.6, 1.0), v(2.0, 1.4, 1.1), v(-10.0, 10.0, 15.0)],
        [v(17.6, 10.0, 0.7), v(1.4, 1.2, 0.9), v(10.0, 20.0, 80.0)],
        [v(5.6, -18.8, 0.8), v(1.5, 1.2, 0.9), v(16.0, 6.0, 10.0)],
        [v(1.4, -13.6, 0.6), v(1.2, 0.9, 0.8), v(5.0, 22.0, 70.0)],
    ] {
        let rb = rot(r[0], r[1], r[2]);
        ops.push(add(Cuboid(vv(c[0], c[1], c[2]), e, 0.3, rb), 0.0));
        blocks.push((vv(c[0], c[1], c[2]), e, rb));
    }
    g.apply_ops(&ops);
    for (c, e, rb) in blocks.iter().copied() {
        // chipped corners and edges
        for _ in 0..3 {
            let mut sg = V3(std::array::from_fn(|_| rng.choice(&[-1.0, 1.0])));
            let i = rng.integers(0, 3) as usize;
            sg.0[i] = rng.uniform(-0.8, 0.8);
            g.sub(
                Ellipsoid(c + rb * sg.zip(e, |a, b| a * b), V3(std::array::from_fn(|_| rng.uniform(0.35, 0.85))), {
                    let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                    rot(r[0], r[1], r[2])
                }),
                0.12,
            );
        }
    }
    g.apply_ops(&core); // no chip may cut through the wall
    // crushed helmet and split shield of the garrison
    let hc = vv(-9.8, -17.0, 1.3);
    let mh = rot(20.0, -28.0, 30.0);
    let mut ops = vec![
        add(Ellipsoid(hc, v(1.75, 2.0, 1.75), mh), 0.0),
        add(Ring(hc - mh.0[2] * 0.5, mh.0[2].unit(), 1.95, cfg.pick(0.35, 0.5)), 0.1),
        sub(Ellipsoid(hc + mh * v(0.9, 0.2, 1.7), v(1.0, 0.9, 0.7), mh), 0.15),
        add(Cone(hc + mh * v(0.0, -1.9, 0.9), hc + mh * v(0.0, -2.15, -1.2), cfg.pick(0.35, 0.5), cfg.pick(0.35, 0.5)), 0.1),
    ];
    let (sc, ms) = (vv(12.6, -17.4, 1.6), rot(38.0, 0.0, 20.0));
    let pts = [[-2.3, 2.6], [2.3, 2.6], [2.4, 0.4], [1.5, -1.7], [0.0, -3.2], [-1.5, -1.7], [-2.4, 0.4]];
    ops.push(add(Plate::new(sc, ms.0[0], ms.0[1], &pts, cfg.pick(0.95, 1.3), None, 0.0, None, 0.12), 0.0));
    ops.push(add(Sphere(sc + ms.0[2] * 0.35, 0.85), 0.1));
    ops.extend(
        (0..7)
            .map(|i| (pts[i], pts[(i + 1) % 7]))
            .map(|(p, q)| {
                add(
                    Cone(sc + ms * v(p[0], p[1], 0.35), sc + ms * v(q[0], q[1], 0.35), cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)),
                    0.05,
                )
            })
            .collect::<Vec<_>>(),
    );
    if !cfg.fdm {
        ops.push(sub(
            Tube::new(
                &[sc + ms * v(-0.3, 2.9, 0.6), sc + ms * v(0.4, 1.9, 0.5), sc + ms * v(0.1, 1.1, 0.5)],
                &[0.4, 0.3, 0.15],
                false,
            ),
            0.05,
        ));
    }
    g.apply_ops(&ops);
    for _ in 0..26 {
        // rubble
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(5.0, 21.5));
        let q = rng.uniform(0.5, 1.0);
        g.add(
            Cuboid(
                vv(rr * a.cos(), if rr < 18.0 { rr * a.sin() - 2.0 } else { rr * a.sin() }, 0.5),
                v(q, q * 0.8, q * 0.8),
                0.2,
                {
                    let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                    rot(r[0], r[1], r[2])
                },
            ),
            0.05,
        );
    }
    g.ripple(0.7, |p| 0.09 * n_b.at(p));
    // same origin and voxel: merge the wall into the figure
    let (nz, low) = (f.n[2], g.n[2]);
    for (a, b) in f.d.chunks_mut(nz).zip(g.d.chunks(low)) {
        a.iter_mut().zip(b).for_each(|(a, b)| *a = a.min(*b));
    }
    // clip to the base, which is solid here: closes the gaps under the masonry while the voids are filled
    let was = f.d.clone();
    let (lo, h, ny) = (f.lo, f.h, f.n[1]);
    let under = |p: V3| p[2] < hh + 0.1 && p[0].hypot(p[1]) < r_top - 0.3;
    f.map(|p, d| if under(p) { d.min(-h) } else { d });
    f.fill_voids();
    // keep the packing only where masonry or a hoof hides it
    let (k0, k1) = (((hh + 0.1 - lo[2]) / h).ceil() as usize, ((hh + 2.5 - lo[2]) / h) as usize);
    for (i, (col, was)) in f.d.chunks_mut(nz).zip(was.chunks(nz)).enumerate() {
        if col[k0..k1].iter().any(|d| *d < 0.0) {
            continue;
        }
        for k in 0..nz {
            if under(lo + v((i / ny) as f64, (i % ny) as f64, k as f64) * h) {
                col[k] = was[k];
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = hp[2] + 4.6 - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let all = base.union(&f.to_solid()?);
    // only crumbs cut off by the rim may be dropped
    if all.decompose().iter().filter(|q| q.volume() > 0.5).count() > 1 {
        return Err("detached piece".into());
    }
    figure(largest(all), &[("head_top", head_top)])
}
