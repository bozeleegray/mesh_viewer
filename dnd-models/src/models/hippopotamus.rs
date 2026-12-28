//! Hippopotamus (#1088), Large, 50 mm base: a river bull that has just gone through a fishing canoe and is telling
//! the rest of the crew, jaws thrown wide, whose stretch of water this is.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::one_piece;
use crate::kits::common::{arange, grain};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Op, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const WATER: f64 = 1.0;

/// Rays from c in the plane (u, w) over an arc in degrees, c swaying along the normal by wob = (amount, phase).
struct Ray {
    c: V3,
    u: V3,
    w: V3,
    arc: (f64, f64),
    n: usize,
    wob: (f64, f64),
}

/// Points on the skin where the rays leave it.
fn ring(f: &Field, q: &Ray) -> Vec<V3> {
    let normal = q.u.cross(q.w);
    let hit = |a: f64| f.surface_point(q.c + normal * q.wob.0 * (3.1 * a + q.wob.1).sin(), q.u * a.cos() + q.w * a.sin(), 16.0);
    linspace(q.arc.0, q.arc.1, q.n).filter_map(|a| hit(a.to_radians())).collect()
}

/// Swelling of a crease or a roll along its length.
fn swell(n: usize) -> impl Iterator<Item = f64> {
    linspace(0.02, 0.98, n).map(|t| (PI * t).sin().powf(0.5))
}

fn crease(f: &mut Field, pts: &[V3], w: f64) {
    f.sub(Tube::new(pts, &swell(pts.len()).map(|e| w * e).collect::<Vec<_>>(), false), 0.3);
}

/// A roll of hide with a crease along its front edge; the crease is laid on the skin after the roll is there.
fn fold(f: &mut Field, w: f64, lip: f64, ray: &Ray) {
    let pts: Vec<V3> = ring(f, ray).into_iter().map(|p| p + v(0.0, 1.4 * lip, 0.0) - (p - ray.c).unit() * (0.55 * lip)).collect();
    let rs: Vec<f64> = swell(pts.len()).map(|e| (lip * 0.95 * e).max(0.1)).collect();
    f.add(Tube::new(&pts, &rs, false), 1.9);
    let front = ring(f, ray);
    crease(f, &front, w);
}
/// Pillar leg through joints J with radii r, ending in a broad foot with four nailed toes.
fn leg(ops: &mut Vec<Op>, late: &mut Vec<Op>, jt: [V3; 3], r: [f64; 3], yaw: f64) {
    for i in 0..jt.len() - 1 {
        ops.push(add(Cone(jt[i], jt[i + 1], r[i], r[i + 1]), 1.3));
    }
    let (f, q) = (jt[jt.len() - 1], r[r.len() - 1]);
    ops.push(add(Ellipsoid(f + v(0.0, 0.0, -0.7), v(q * 1.12, q * 1.18, 1.3), M3::ID), 0.6));
    for t in [-60.0, -20.0, 20.0, 60.0] {
        let a = (t + yaw).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let c = f + d * q * 1.05 + v(0.0, 0.0, -0.75);
        late.push(add(Ellipsoid(c, v(0.95, 0.95, 0.95), M3::ID), 0.35));
        let (e1, e2, e3) = frame(d, UP);
        late.push(add(Ellipsoid(c + d * 0.7 + v(0.0, 0.0, -0.05), v(0.62, 0.5, 0.62), M3([e1, e2, e3])), 0.05));
    }
}

/// Skull and upper jaw in frame U, lower jaw in frame J; both have their origin at the jaw hinge.
fn head(cfg: &Cfg, uu: &Local, jt: &Local) -> [Vec<Op>; 2] {
    let (mut mass, mut mouth) = (Vec::new(), Vec::new());
    // skull and upper jaw
    mass.push(add(uu.ell(v(0.0, 0.4, 2.6), v(4.5, 4.4, 3.6), M3::ID), 1.6));
    mass.push(add(uu.cone(v(0.0, -1.5, 3.0), v(0.0, -9.0, 2.9), 3.3, 2.7), 1.2));
    mass.push(add(uu.ell(v(0.0, -11.0, 2.7), v(4.7, 3.1, 2.5), M3::ID), 1.3));
    for s in [-1.0, 1.0] {
        mass.push(add(uu.ell(v(s * 3.1, -11.2, 1.9), v(2.3, 2.6, 2.1), M3::ID), 0.7)); // lip lobes over the tusks
        mass.push(add(uu.cone(v(s * 3.0, -0.5, 1.6), v(s * 2.6, -8.0, 1.7), 1.9, 1.7), 0.9)); // cheek line
        mass.push(add(uu.ell(v(s * 2.8, -2.0, 5.3), v(1.5, 1.8, 1.5), M3::ID), 0.7)); // eye knob
        mass.push(add(uu.ell(v(s * 1.9, -12.0, 4.6), v(1.25, 1.5, 0.9), rot(12.0, 0.0, s * 18.0)), 0.5)); // nostril mound
    }
    // lower jaw
    mass.push(add(jt.ell(v(0.0, -10.3, -2.0), v(4.7, 3.2, 2.0), M3::ID), 1.2));
    mass.push(add(jt.ell(v(0.0, -4.5, -2.3), v(3.9, 6.0, 1.9), M3::ID), 1.2));
    for s in [-1.0, 1.0] {
        mass.push(add(jt.cone(v(s * 2.9, 0.3, -1.4), v(s * 3.3, -9.0, -1.7), 2.1, 1.7), 0.8));
        mass.push(add(jt.ell(v(s * 3.5, -10.3, -1.3), v(1.7, 1.9, 1.7), M3::ID), 0.6)); // tusk socket
        // cheek stretched between the jaws, in folds
        for [y0, r] in [[-1.4, 1.6], [-3.0, 1.0]] {
            mass.push(add(
                Tube::new(
                    &spline(
                        &[
                            uu.p(v(s * 3.1, y0 - 0.4, 1.2)),
                            (uu.p(v(s * 3.2, y0 + 0.5, 0.0)) + jt.p(v(s * 3.2, y0 + 0.5, 0.0))) / 2.0,
                            jt.p(v(s * 3.1, y0 - 0.4, -1.2)),
                        ],
                        6,
                    ),
                    &vec![r; 13],
                    false,
                ),
                0.8,
            ));
        }
    }
    // mouth
    mouth.push(sub(uu.ell(v(0.0, -6.6, 0.0), v(2.5, 6.4, 1.3), M3::ID), 0.4)); // palate vault
    mouth.push(sub(jt.ell(v(0.0, -6.6, -0.3), v(2.6, 6.2, 1.2), M3::ID), 0.4));
    for y in arange(-10.6, -3.5, 1.25).collect::<Vec<_>>() {
        // palate ridges
        mouth.push(add(uu.cone(v(-1.9, y + 0.35, 1.02), v(0.0, y, 1.35), 0.33, 0.33), 0.15));
        mouth.push(add(uu.cone(v(1.9, y + 0.35, 1.02), v(0.0, y, 1.35), 0.33, 0.33), 0.15));
    }
    mouth.push(add(jt.ell(v(0.0, -4.6, -1.0), v(1.75, 5.0, 0.95), rot(4.0, 0.0, 0.0)), 0.25)); // tongue
    mouth.push(sub(jt.cone(v(0.0, -8.6, -0.1), v(0.0, -2.5, 0.25), 0.22, 0.22), 0.2));
    for s in [-1.0, 1.0] {
        for i in 0..4 {
            // cheek teeth: low square crowns with two cusps each
            let y = -3.6 - 1.45 * i as f64;
            for (ff, x, z) in [(uu, 2.75, -1.0), (jt, 2.85, 1.0)] {
                mouth.push(add(ff.cuboid(v(s * x, y, 0.2 * z), v(0.6, 0.66, 0.65), 0.25, M3::ID), 0.06));
                for g in [-1.0, 1.0] {
                    mouth.push(add(ff.sphere(v(s * x, y + g * 0.32, 0.72 * z), 0.33), 0.12));
                }
            }
        }
        // lower canines: long, curved out, then up and back
        let tt = spline(
            &[v(s * 3.5, -10.4, -0.8), v(s * 3.95, -11.0, 1.2), v(s * 4.1, -10.9, 3.2), v(s * 3.8, -10.1, 5.0)]
                .into_iter()
                .map(|p| jt.p(p))
                .collect::<Vec<_>>(),
            8,
        );
        mouth.push(add(
            Tube::new(
                &tt,
                &linspace(0.0, 1.0, tt.len())
                    .map(|t| interp(t, &[0.0, 0.5, 1.0], &[1.05, 0.9, cfg.pick(0.38, 0.55)]))
                    .collect::<Vec<_>>(),
                true,
            ),
            0.12,
        ));
        // lower incisors, thrust forward
        mouth.push(add(jt.cone(v(s * 1.15, -11.6, -0.9), v(s * 1.25, -14.6, 0.5), 0.72, cfg.pick(0.42, 0.55)), 0.12));
        mouth.push(add(uu.cone(v(s * 3.2, -11.6, 0.6), v(s * 3.3, -11.9, -1.5), 0.85, cfg.pick(0.42, 0.55)), 0.12)); // upper canines
        mouth.push(add(uu.cone(v(s * 1.2, -12.2, 0.9), v(s * 1.2, -12.8, -0.8), 0.62, cfg.pick(0.4, 0.52)), 0.12));
        // nostril slit, eye, ear
        mouth.push(sub(uu.ell(v(s * 1.95, -12.2, 5.35), v(0.36, 0.95, 0.6), rot(12.0, 0.0, s * 32.0)), 0.12));
        let o = v(s * 0.88, -0.42, 0.25).unit();
        let e = v(s * 3.3, -2.4, 5.5);
        mouth.push(add(uu.sphere(e + o * 0.35, 0.92), 0.05));
        mouth.push(sub(uu.sphere(e + o * 1.33, 0.26), 0.04));
        let tg = v(0.0, 0.0, 1.0).cross(o).unit();
        let up = o.cross(tg);
        for [g, rr] in [[1.0, 0.36], [-1.0, 0.3]] {
            // lids
            let qq = linspace(-1.5, 1.5, 11)
                .map(|b| uu.p(e + tg * 1.1 * b.sin() + o * (0.05 + 0.85 * b.cos()) + up * g * 0.72 * b.cos()))
                .collect::<Vec<_>>();
            mouth.push(add(Tube::new(&qq, &vec![rr; 11], false), 0.08));
        }
        mouth.push(add(uu.cone(v(s * 2.9, 1.7, 5.0), v(s * 3.5, 1.9, 6.4), 0.8, 0.7), 0.4)); // ear stalk
        let rrr = rot(-8.0, s * 24.0, s * 30.0);
        mouth.push(add(uu.ell(v(s * 3.8, 1.9, 7.2), v(1.15, cfg.pick(0.62, 0.75), 1.35), rrr), 0.25));
        mouth.push(sub(uu.ell(v(s * 3.8, 1.9, 7.25) + rrr * v(0.0, -0.75, 0.0), v(0.62, 0.5, 0.82), rrr), 0.12));
    }
    [mass, mouth]
}

/// Dugout snapped across the left forefoot: two half hulls tipped up, with splintered ends.
fn canoe(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let cfg = *cfg;
    let nz = Arc::new(Noise3::new(0.8, 41));
    let mut out = Vec::new();
    for (c, yaw, pitch, ln) in [([3.2, -14.6], 186.0, 13.0, 15.5), ([8.4, -10.6], 32.0, 17.0, 10.5)] {
        let ll =
            Local { c: v(c[0], c[1], hh + 1.9), r: rot(0.0, 0.0, yaw) * rot(0.0, -pitch, 0.0) * rot(12.0, 0.0, 0.0), s: 1.0 };
        let t = cfg.pick(0.85, 1.3);
        let (nz, c, m) = (nz.clone(), ll.c, ll.r);
        let hull = move |p: V3| {
            let V3([x, y, z]) = m.inv(p - c);
            let u = (x / ln).clamp(0.0, 1.0);
            let w = 3.0 * (1.0 - u.powf(2.6)).clamp(0.0, 1.0).sqrt() + 0.05;
            let k = y.hypot(z * 1.1);
            let shell = (k - w).max((w - t - k).min(ln - 2.6 - x)); // solid prow
            let rim = z - u.powi(3) * 0.9; // sheer rises toward the prow
            let splint = 0.5 + (y * 2.3 + z * 1.7).sin().abs() * 1.0 + (y * 5.1 - z * 1.1).sin().abs() * 0.8 - x;
            let grain = if !cfg.fdm { 0.09 * (5.5 * z.atan2(y) * 2.0 + 0.7 * nz.at(p)).sin() } else { 0.0 };
            let r = cfg.pick(0.05, 0.8); // rounded rim and blunter splinters on FDM
            smax(smax(shell + grain, rim.max(x - ln), r), splint * cfg.pick(1.0, 0.7), r) * 0.75
        };
        let corners = [0.0, ln]
            .into_iter()
            .flat_map(|x| [-3.1, 3.1].map(|y| [-3.0, 1.0].map(|z| ll.p(v(x, y, z)))).into_iter().flatten())
            .collect::<Vec<_>>();
        let (lo, hi) = corners.iter().fold((corners[0], corners[0]), |(a, b), &p| (a.min(p), b.max(p)));
        out.push(add(Func(hull, lo, hi), 0.06));
        if ln > 12.0 {
            // thwart
            let x = 0.42;
            out.push(add(ll.cone(v(ln * x, -2.4, -0.45), v(ln * x, 2.4, -0.45), 0.55, 0.55), 0.1));
        }
    }
    out
}

fn terrapin(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut o = vec![
        add(ll.ell(v(0.0, 0.0, 0.5), v(2.0, 2.4, 1.35), M3::ID), 0.1),
        add(ll.ell(v(0.0, 0.0, 0.1), v(2.35, 2.75, 0.55), M3::ID), 0.15),
    ];
    for y in [-1.2, 0.1, 1.4] {
        // shell seams
        o.push(sub(ll.cone(v(-1.7, y - 0.6, 1.35), v(0.0, y - 0.6, 1.88), 0.13, 0.13), 0.06));
        o.push(sub(ll.cone(v(1.7, y - 0.6, 1.35), v(0.0, y - 0.6, 1.88), 0.13, 0.13), 0.06));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(
            Tube::new(
                &[v(s * 0.8, -1.9, 1.3), v(s * 0.95, 0.0, 1.75), v(s * 0.8, 1.9, 1.3)]
                    .into_iter()
                    .map(|p| ll.p(p))
                    .collect::<Vec<_>>(),
                &vec![0.13; 3],
                false,
            ),
            0.06,
        ));
        o.push(add(ll.cone(v(s * 1.5, -1.5, 0.1), v(s * 2.6, -2.5, -0.4), 0.55, cfg.pick(0.42, 0.52)), 0.15));
        o.push(add(ll.cone(v(s * 1.5, 1.6, 0.1), v(s * 2.5, 2.7, -0.4), 0.55, cfg.pick(0.42, 0.52)), 0.15));
    }
    o.push(add(ll.cone(v(0.0, -2.0, 0.4), v(0.2, -3.3, 1.2), 0.6, 0.55), 0.15));
    o.push(add(ll.ell(v(0.25, -3.7, 1.4), v(0.7, 0.95, 0.65), M3::ID), 0.12));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1088;
    let diam = 50.0;
    let (rr, hhh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, hhh - 0.8), v(r_top, r_top, hhh + 33.0), cfg.vox(0.155));
    let vv = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    // body
    let (mut ops, mut late) = (Vec::new(), Vec::new());
    ops.push(add(Ellipsoid(vv(0.0, 13.0, 11.6), v(7.0, 6.6, 6.9), M3::ID), 0.0)); // rump
    ops.push(add(Ellipsoid(vv(0.0, 6.4, 10.9), v(8.2, 9.6, 7.7), M3::ID), 2.0)); // barrel
    ops.push(add(Ellipsoid(vv(0.0, -0.6, 12.6), v(7.0, 6.6, 7.2), M3::ID), 2.0)); // shoulders
    ops.push(add(Cone(vv(0.0, -1.6, 13.4), vv(0.4, -6.6, 15.2), 6.2, 5.0), 1.6)); // neck
    ops.push(add(Ellipsoid(vv(0.3, -5.8, 11.6), v(4.3, 3.6, 3.6), M3::ID), 1.4)); // throat
    for (jt, r, yaw) in [
        ([vv(4.4, -2.0, 9.6), vv(5.8, -5.4, 6.2), vv(6.2, -8.2, 3.7)], [3.6, 2.9, 2.35], 12.0),
        ([vv(-4.4, 0.2, 9.0), vv(-5.6, 0.6, 5.2), vv(-5.8, 1.6, 2.0)], [3.6, 2.9, 2.4], -10.0),
        ([vv(4.0, 14.0, 9.4), vv(5.4, 14.6, 5.6), vv(5.5, 16.2, 2.0)], [4.2, 3.0, 2.35], 8.0),
        ([vv(-4.0, 11.6, 9.4), vv(-5.6, 9.2, 5.6), vv(-5.7, 9.6, 2.0)], [4.2, 3.0, 2.35], -8.0),
    ] {
        leg(&mut ops, &mut late, jt, r, yaw);
    }
    ops.push(add(Ellipsoid(vv(5.0, 13.0, 10.0), v(3.4, 4.6, 5.0), M3::ID), 1.6)); // haunches
    ops.push(add(Ellipsoid(vv(-5.0, 12.0, 10.0), v(3.4, 4.6, 5.0), M3::ID), 1.6));
    let hinge = vv(0.4, -7.6, 14.8);
    let turn = rot(0.0, 0.0, 9.0) * rot(0.0, 5.0, 0.0);
    let (uu, jt) =
        (Local { c: hinge, r: turn * rot(-38.0, 0.0, 0.0), s: 1.0 }, Local { c: hinge, r: turn * rot(27.0, 0.0, 0.0), s: 1.0 });
    let [mm, mouth] = head(cfg, &uu, &jt);
    ops.extend(mm);
    let tail = spline(&[vv(0.0, 18.6, 14.0), vv(0.4, 20.0, 12.4), vv(0.9, 20.5, 9.8)], 6);
    ops.push(add(Tube::new(&tail, &linspace(1.3, 0.75, tail.len()).collect::<Vec<_>>(), false), 0.7));
    f.apply_ops(&ops);
    let head_top = uu.p(v(0.0, 0.0, 6.0))[2] - hhh;
    // hide: folds, creases, scars
    let (ex, ez) = (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    for [y, z, tl, a0, a1, lip] in [
        [-2.7, 13.6, 0.35, 2.0, 178.0, 0.8],
        [-0.4, 13.4, 0.25, 14.0, 166.0, 0.65],
        [-5.6, 14.0, 0.45, -140.0, -40.0, 0.8],
        [-4.2, 13.4, 0.5, -132.0, -48.0, 0.8],
    ] {
        fold(
            &mut f,
            0.36,
            lip,
            &Ray { c: vv(0.2, y, z), u: ex, w: (ez + v(0.0, tl, 0.0)).unit(), arc: (a0, a1), n: 40, wob: (0.3, y) },
        );
    }
    for s in [-1.0, 1.0] {
        // sagging creases on flank, rump and behind the elbow
        for [y, a0, a1, w] in
            [[3.4, -46.0, 22.0, 0.3], [5.0, -60.0, -14.0, 0.24], [8.6, -40.0, 26.0, 0.28], [16.6, -24.0, 36.0, 0.26]]
        {
            fold(&mut f, w, 0.6, &Ray { c: vv(0.0, y, 11.5), u: ex * s, w: ez, arc: (a0, a1), n: 30, wob: (0.55, y * s) });
        }
    }
    let legs = [
        v(5.6, -5.0, 6.6),
        v(6.1, -7.4, 4.9),
        v(-5.5, 0.6, 5.6),
        v(-5.7, 1.2, 3.8),
        v(5.3, 14.6, 5.9),
        v(5.5, 15.6, 4.0),
        v(-5.5, 9.3, 5.9),
        v(-5.6, 9.5, 4.0),
    ];
    for (i, V3([x, y, z])) in legs.iter().copied().enumerate() {
        // wrinkles at the bends of the legs, on the outer half
        let s = x.signum();
        let mut pp = Vec::new();
        for a in linspace(-120.0, 120.0, 20).map(f64::to_radians).collect::<Vec<_>>() {
            let d = v(s * a.cos(), a.sin(), 0.12 * (2.0 * a + i as f64).sin());
            let mut p = vv(x, y, z) + d;
            for _ in 0..60 {
                let g = f.sample(p);
                if g > -0.02 {
                    break;
                }
                p = p + d.unit() * (-g * 0.8).max(0.04);
            }
            pp.push(p);
        }
        crease(&mut f, &pp, 0.26);
    }
    for [s, y, z, dy, dz] in [
        [1.0, 5.8, 15.2, 4.2, -2.0],
        [1.0, 6.6, 16.2, 3.6, -1.7],
        [1.0, 5.0, 14.0, 3.4, -1.6],
        [-1.0, 7.6, 14.6, -3.8, -2.6],
        [-1.0, 9.0, 14.4, -3.6, -2.5],
        [-1.0, 1.0, 16.0, 2.0, -3.0],
    ] {
        let pp = linspace(0.0, 1.0, 9)
            .map(|t| f.surface_point(vv(0.0, y + dy * t, z + dz * t), v(s, 0.0, 0.15), 14.0))
            .collect::<Vec<_>>();
        crease(&mut f, &pp.into_iter().flatten().collect::<Vec<_>>(), 0.3); // tusk scars
    }
    if !cfg.fdm {
        // fine cracked grain of the hide
        let (a, b) = (Noise3::with_size(0.75, seed, 96), Noise3::with_size(1.1, seed + 9, 64));
        f.ripple(0.6, |p| 0.06 * (1.0 - a.at(v(p[0], p[1] * 0.8, p[2])).abs() / 0.2).clamp(0.0, 1.0) + 0.035 * b.at(p));
    }
    late.extend(mouth);
    f.apply_ops(&late);
    // whisker pits on the muzzle
    let mut dots = Vec::new();
    for s in [-1.0, 1.0] {
        for [x, z] in [[1.0, 2.6], [2.1, 3.1], [3.3, 2.9], [1.6, 1.7], [2.8, 1.8], [4.0, 1.8]] {
            if let Some(p) =
                f.surface_point(uu.p(v(s * x * 0.7, -10.5, 2.4)), uu.r * v(s * x * 0.22, -1.0, (z - 2.4) * 0.35).unit(), 8.0)
            {
                dots.push(sub(Sphere(p, cfg.pick(0.24, 0.32)), 0.1)); // whisker pits
            }
        }
    }
    // tail paddle with its fringe
    let e = tail[tail.len() - 1];
    dots.push(add(Ellipsoid(e + v(0.0, 0.0, -0.4), v(1.15, cfg.pick(0.6, 0.7), 1.5), M3::ID), 0.3));
    for i in [-1.0_f64, 0.0, 1.0] {
        dots.push(add(
            Cone(e + v(i * 0.6, 0.0, -1.2), e + v(i * 0.55, 0.1, -2.6 + 0.4 * i.abs()), 0.5, cfg.pick(0.36, 0.5)),
            0.2,
        ));
    }
    // terrapin on the back
    let p = f.surface_point(vv(-1.0, 7.6, 12.0), v(0.0, 0.0, 1.0), 14.0).ok_or("no skin under the terrapin")?;
    dots.extend(terrapin(cfg, &Local { c: p + v(0.0, 0.0, 0.05), r: rot(3.0, -7.0, 38.0), s: 1.0 }));
    f.apply_ops(&dots);
    // canoe, paddle
    let mut gnd = canoe(cfg, hhh);
    let (a, b) = (vv(-17.6, -9.6, 1.5), vv(-9.6, -4.2, 1.6));
    let d = (b - a).unit();
    let s = d.cross(ez);
    gnd.push(add(Cone(a, b, cfg.pick(0.5, 0.58), cfg.pick(0.5, 0.58)), 0.05));
    gnd.push(add(Cone(b - s * 0.9, b + s * 0.9, 0.55, 0.55), 0.1));
    let bl = M3([s, d, ez]);
    gnd.push(add(Ellipsoid(a - d * 0.4, v(1.5, 2.8, 0.55), bl), 0.15));
    // mud bank, stones, bulrushes
    let nz = Arc::new(Noise3::new(1.6, seed + 3));
    let rough = grain([(0.22, &nz)]);
    gnd.push(add(Displace(Ellipsoid(vv(-14.2, 10.8, 0.2), v(4.6, 6.6, 2.4), rot(0.0, 0.0, 32.0)), rough.clone(), 0.3), 0.5));
    for (x, y, r) in
        [(-18.6, 3.6, 1.7), (-12.0, 17.0, 1.9), (15.0, 13.4, 2.2), (17.6, 9.8, 1.4), (-19.6, -4.4, 1.1), (13.2, 17.0, 1.3)]
    {
        gnd.push(add(
            Displace(Ellipsoid(vv(x, y, 0.8), v(r * 1.15, r, r * 0.75), rot(5.0, 8.0, 47.0 * x)), rough.clone(), 0.3),
            0.2,
        ));
    }
    let rush = cfg.pick(0.46, 0.58);
    for [x, y, lx, ly, h, head] in [
        [-14.8, 9.4, -1.6, -1.2, 15.5, 1.0],
        [-16.6, 11.0, -1.4, 0.8, 12.0, 1.0],
        [-13.8, 13.0, 0.8, 2.0, 17.0, 1.0],
        [-15.6, 12.6, -1.6, 2.6, 9.0, 0.0],
        [-17.4, 8.2, -1.8, -2.4, 8.0, 0.0],
        [-13.2, 11.2, 1.0, -1.0, 9.5, 0.0],
        [-15.0, 15.0, -2.2, 1.6, 10.5, 0.0],
        [-17.6, 12.6, -1.8, 1.0, 7.0, 0.0],
    ] {
        let qq = spline(&[vv(x, y, 1.4), vv(x + lx * 0.25, y + ly * 0.25, h * 0.55), vv(x + lx, y + ly, h)], 7);
        let w = if head != 0.0 {
            vec![rush; qq.len()]
        } else {
            linspace(0.0, 1.0, qq.len())
                .map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.6, 0.72, cfg.pick(0.34, 0.5)]))
                .collect::<Vec<_>>()
        };
        gnd.push(add(Tube::new(&qq, &w, false), 0.15));
        if head != 0.0 {
            let (e, d) = (qq[qq.len() - 1], (qq[qq.len() - 1] - qq[qq.len() - 3]).unit());
            gnd.push(add(Cone(e - d * 2.6, e + d * 0.2, 0.95, 0.95), 0.08));
            gnd.push(add(Cone(e, e + d * 2.0, cfg.pick(0.42, 0.52), cfg.pick(0.34, 0.5)), 0.08));
        }
    }
    // lily pads and a flower
    for [x, y, r, a] in [
        [16.0_f64, 2.6_f64, 2.6_f64, 0.4_f64],
        [18.4, -1.8, 1.9, 2.0],
        [12.8, -0.2, 1.7, 3.6],
        [0.5, 20.2, 2.0, 5.0],
        [-13.4, -15.0, 1.9, 1.0],
    ] {
        let c = vv(x, y, WATER + 0.35);
        gnd.push(add(Ellipsoid(c, v(r, r, 0.42), M3::ID), 0.05));
        let n = v(a.cos(), a.sin(), 0.0);
        gnd.push(sub(Cone(c + n * 0.5 + ez * 0.35, c + n * (r + 0.5) + ez * 0.35, 0.18, 0.6), 0.05));
        for j in 1..6 {
            let q = a + j as f64 * PI / 3.0;
            gnd.push(sub(Cone(c + ez * 0.55, c + v(q.cos(), q.sin(), 0.0) * r * 0.85 + ez * 0.42, 0.16, 0.16), 0.05));
        }
    }
    let c = vv(16.0, 2.6, WATER + 0.8);
    for (k, (n, tilt, ln)) in [(7, 0.95_f64, 1.9), (5, 0.45, 1.8)].into_iter().enumerate() {
        for j in 0..n {
            let q = 2.0 * PI * (j as f64 + 0.5 * k as f64) / n as f64;
            let d = v(q.cos() * tilt.sin(), q.sin() * tilt.sin(), tilt.cos());
            gnd.push(add(Cone(c, c + d * ln, 0.55, cfg.pick(0.34, 0.5)), 0.05));
        }
    }
    // splash: ragged crowns of water thrown up round the striding feet
    for (x, y, r, n, hh) in [(-5.8_f64, 1.6_f64, 3.6_f64, 15, 2.0_f64), (6.0, -9.4, 3.9, 15, 2.2), (5.5, 16.0, 3.5, 13, 1.3)] {
        for j in 0..n {
            let q = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.2, 0.2);
            let o = v(q.cos(), q.sin(), 0.0);
            if (o[0] * x) < -0.5 * x.abs() {
                continue;
            }
            let g = hh * rng.uniform(0.55, 1.2);
            let qq = spline(
                &[vv(x, y, WATER - 0.4) + o * r, vv(x, y, WATER + g * 0.6) + o * (r + 0.25), vv(x, y, WATER + g) + o * (r + 1.0)],
                5,
            );
            gnd.push(add(Tube::new(&qq, &linspace(0.8, cfg.pick(0.34, 0.5), qq.len()).collect::<Vec<_>>(), true), 0.6));
        }
    }
    f.apply_ops(&gnd);
    // water
    let (n2, n3) = (Noise2::new(5.0, seed + 5), Noise2::new(1.8, seed + 6));
    let feet = [v(6.0, -9.4, 3.4), v(-5.8, 1.6, 2.9), v(5.5, 16.0, 2.9), v(-5.7, 9.4, 2.9)];
    let water = move |p: V3| {
        let mut t = WATER + 0.16 * n2.at(p[0], p[1]) + 0.05 * n3.at(p[0], p[1]);
        for V3([x, y, r]) in feet.iter().copied() {
            let q = (p[0] - x).hypot(p[1] - y) - r;
            t = t + 0.34 * (2.0 * PI * q / 2.1).cos() * (-q.abs() / 3.6).exp();
        }
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        (p[2] - hhh - t + 1.6 * ((r - r_top + 2.0) / 2.0).clamp(0.0, 1.0).powi(2)) * 0.85
    };
    f.add(Func(water, v(-rr, -rr, hhh - 0.8), v(rr, rr, hhh + 2.4)), 0.35);
    if cfg.fdm {
        f.map(|_, d| d - 0.1);
    }
    f.floor(hhh - 0.6);
    f.within(r_top - 0.2);
    f.fill_voids();
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(one_piece(base.union(&f.to_solid()?), 0.5)?, &[("head_top", head_top)])
}
