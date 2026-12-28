//! Hezrou, Large, 50 mm base: the toad demon of the Abyss, whose stench drops a man before its claws do.
use crate::bases::{Style, base_dims, heightfield};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::limbs::{limb, limb_in};
use crate::kits::loft;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::kits::prims::Tri;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HR: LazyLock<M3> = LazyLock::new(|| rot(6.0, -5.0, 13.0));
const HC: V3 = v(0.0, -4.0, 25.2);
static UPPER: LazyLock<Local> = LazyLock::new(|| Local { c: HC, r: *HR * rot(-19.0, 0.0, 0.0), s: 1.0 });
static LOWER: LazyLock<Local> = LazyLock::new(|| Local { c: HC, r: *HR * rot(25.0, 0.0, 0.0), s: 1.0 });
static DW: LazyLock<Local> = LazyLock::new(|| Local { c: v(9.4, -14.4, 6.9), r: rot(-24.0, 6.0, 14.0), s: 1.06 });
const POOL: V3 = v(-11.0, 13.0, 8.6);
fn torso(f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 6.5, 8.5), v(8.4, 6.8, 6.4), M3::ID), 0.0);
    f.add(Ellipsoid(v(0.0, 1.6, 12.2), v(9.6, 8.6, 8.6), M3::ID), 2.0);
    f.add(Ellipsoid(v(0.0, -1.2, 8.6), v(8.6, 6.6, 5.4), M3::ID), 1.6); // the belly hangs between the knees
    f.add(Ellipsoid(v(0.0, 2.6, 20.6), v(9.3, 7.4, 7.0), M3::ID), 2.2);
    f.add(Ellipsoid(v(0.0, 6.4, 21.0), v(7.6, 5.8, 7.2), M3::ID), 2.0); // hump
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 8.2, 1.4, 22.8), v(4.3, 4.4, 4.2), M3::ID), 1.4); // shoulders
        f.add(Ellipsoid(v(s * 5.4, 7.6, 24.2), v(3.6, 3.2, 4.2), rot(20.0, s * 24.0, 0.0)), 1.0); // trapezius over the blades
        f.add(Ellipsoid(v(s * 6.6, 8.4, 18.0), v(3.2, 2.9, 5.0), rot(-8.0, s * -14.0, 0.0)), 1.0);
        f.add(Ellipsoid(v(s * 4.6, -4.4, 18.2), v(4.2, 2.6, 2.7), rot(0.0, s * 14.0, 0.0)), 0.9); // slack breast
    }
    // rolls of skin under the belly and at the flanks
    for [y, z, rx, r] in [[-5.9, 12.6, 7.4, 1.15], [-6.5, 9.4, 7.0, 1.25], [-5.4, 6.2, 6.0, 1.2]] {
        let pts = linspace(-1.35, 1.35, 9)
            .map(|t| v(rx * t.sin() * 1.12, y + 5.4 * (1.0 - t.cos()), z + 1.6 * (1.0 - t.cos())))
            .collect::<Vec<_>>();
        f.add(limb(&pts, &[0.6, r, r * 1.1, r, 0.6], 3), 0.9);
    }
    f.add(Cone(v(0.0, -2.0, 24.0), v(0.0, 2.0, 22.5), 6.2, 6.6), 1.8); // no neck
}

fn leg(cfg: &Cfg, f: &mut Field, s: f64, hip: V3, kn: V3, an: V3, toe: &[f64]) {
    f.add(Cone(hip, kn, 4.7, 2.9), 1.6);
    let m = (hip + kn) / 2.0;
    f.add(Ellipsoid(m + v(0.0, 0.0, 1.3), v(4.6, 3.0, 2.9), axes(kn - hip, SKEW) * rot(0.0, 90.0, 0.0)), 1.0); // thigh muscle
    f.add(Ellipsoid(m + v(0.0, 1.8, -1.6), v(4.4, 2.6, 2.4), axes(kn - hip, SKEW) * rot(0.0, 90.0, 0.0)), 1.0);
    f.add(Sphere(kn + v(s * 0.5, -0.4, 0.3), 2.5), 0.7);
    let d = (an - kn).unit();
    f.add(limb(&[kn, kn * 0.62 + an * 0.38 + v(s * 0.2, 0.9, 0.0), an], &[2.5, 2.75, 1.6], 7), 0.8);
    f.add(limb(&[kn + d * 1.0 + v(s * 0.6, -1.6, 0.0), an + v(s * 0.2, -0.8, 1.2)], &[0.95, 0.7], 5), 0.7); // shin
    f.add(Sphere(an + v(0.0, 0.9, -0.3), 1.45), 0.6); // heel
    let fw = v(toe[0], toe[1], 0.0).unit();
    let ball = v(an[0], an[1], 1.25) + fw * 4.4;
    f.add(Cone(an, ball, 1.7, 1.55), 0.7);
    let sd = v(-fw[1], fw[0], 0.0);
    f.add(Ellipsoid(ball, v(2.6, 1.7, 1.25), M3([sd, fw, v(0.0, 0.0, 1.0)])), 0.6);
    digits(
        cfg,
        f,
        ball + v(0.0, 0.0, -0.15),
        fw,
        sd,
        v(0.0, 0.0, 1.0),
        &[4.0, 5.2, 5.4, 4.4],
        &[-38.0, -13.0, 11.0, 35.0],
        0.98,
        0.35,
        1.5,
        0.0,
        0.62,
        0.8,
    );
}

/// Webbed fingers or toes fanned from the palm c. up: back of the hand; curl: how far the tips bend toward the palm.
fn digits(
    cfg: &Cfg,
    f: &mut Field,
    c: V3,
    fw: V3,
    sd: V3,
    up: V3,
    lens: &[f64],
    angs: &[f64],
    r: f64,
    arch: f64,
    claw: f64,
    curl: f64,
    spread: f64,
    web: f64,
) {
    let mut pp = Vec::new();
    for (ln, a) in lens.iter().copied().zip(angs.iter().copied()) {
        let t = a.to_radians();
        let d = fw * t.cos() + sd * t.sin();
        let b = c + sd * spread * 3.2 * t.sin() * 1.2 + fw * 0.7;
        let m = b + d * ln * 0.52 + up * arch * 1.6;
        let e = b + d * ln * (1.0 - 0.18 * curl) + up * (arch * 0.6 - curl * 0.42 * ln);
        pp.push([b, m, e]);
        f.add(
            limb(
                &[b, b * 0.5 + m * 0.5 + up * 0.12, m, m * 0.5 + e * 0.5 + up * 0.1, e],
                &[r * 1.05, r * 0.86, r * 1.05, r * 0.8, r * 0.88],
                3,
            ),
            0.35,
        );
        let q = (e - m).unit();
        f.add(Sphere(e, r * 0.95), 0.2);
        let g = (q - up * 0.45).unit();
        f.add(
            limb(
                &[e + up * 0.15, e + q * 0.55 * claw + up * 0.18, e + (q + g) * 0.55 * claw - up * 0.1],
                &[r * 0.74, r * 0.6, cfg.pick(0.27, 0.5)],
                5,
            ),
            0.07,
        );
    }
    let h = cfg.pick(0.36, 0.56);
    for ([b0, m0, e0], [b1, m1, e1]) in pp.windows(2).map(|w| (w[0], w[1])) {
        // skin between them, scooped at the edge
        let (k0, k1) = (m0 * (1.0 - web) + e0 * web, m1 * (1.0 - web) + e1 * web);
        let mid = (b0 + b1) * 0.1 + (k0 + k1) * 0.4 - up * 0.1;
        let c0 = (b0 + b1) / 2.0 - fw * 0.3;
        for (p, q) in [(c0, b0), (b0, k0), (c0, b1), (b1, k1)] {
            f.add(Tri(p, q, mid, h), 0.3);
        }
    }
}

fn arm(f: &mut Field, sh: V3, el: V3, wr: V3, bulge: V3) {
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[3.5, 2.9, 2.1], 8), 1.0);
    let m = sh * 0.45 + el * 0.55;
    f.add(Ellipsoid(m + bulge * 1.2, v(1.7, 1.7, 3.1), axes(el - sh, SKEW)), 0.8); // biceps
    f.add(Ellipsoid(m - bulge * 1.1, v(1.6, 1.7, 3.3), axes(el - sh, SKEW)), 0.8); // triceps
    f.add(Sphere(el - (sh + wr - el * 2.0).unit() * 0.7, 1.75), 0.6); // elbow
    f.add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[2.1, 2.55, 1.5], 8), 0.8);
    let mm = axes(wr - el, bulge);
    for o in [-0.8, 0.0, 0.8] {
        // tendons
        f.add(
            limb(
                &[el * 0.55 + wr * 0.45 + mm.0[0] * o * 1.5 - mm.0[1] * 1.4, wr + mm.0[0] * o * 0.9 - mm.0[1] * 0.95],
                &[0.75, 0.5],
                4,
            ),
            0.45,
        );
    }
}

fn limbs(cfg: &Cfg, f: &mut Field) {
    leg(cfg, f, -1.0, v(-5.6, 7.2, 8.6), v(-14.8, 1.4, 12.2), v(-13.4, 7.4, 3.0), &[-0.62, -1.0]);
    leg(cfg, f, 1.0, v(5.6, 7.2, 8.6), v(14.8, 0.8, 12.4), v(13.6, 7.0, 3.0), &[0.52, -1.0]);
    // right hand planted in the mud
    let (sh, el, wr) = (v(-9.2, 0.6, 22.6), v(-17.4, -5.6, 17.6), v(-11.4, -9.2, 5.4));
    arm(f, sh, el, wr, v(0.2, -1.0, 0.3).unit());
    let c = v(-10.7, -10.5, 2.5);
    f.add(Cone(wr, c, 1.6, 1.7), 0.6);
    let (fw, sd) = (v(-0.12, -1.0, -0.28).unit(), v(1.0, -0.12, 0.0).unit());
    let up = sd.cross(fw);
    f.add(Ellipsoid(c, v(2.5, 2.2, 1.35), M3([sd, fw, up])), 0.6);
    digits(cfg, f, c, fw, sd, up, &[4.5, 5.4, 5.4, 4.6], &[-50.0, -19.0, 13.0, 46.0], 1.02, 0.5, 1.8, 0.35, 0.62, 0.8);
    // left hand raised, claws spread
    let (sh, el, wr) = (v(9.2, 1.2, 23.0), v(17.6, 3.4, 25.2), v(16.8, -1.6, 32.6));
    arm(f, sh, el, wr, v(-0.1, -0.5, 0.9).unit());
    let c = v(16.2, -2.7, 35.0);
    f.add(Cone(wr, c, 1.6, 1.6), 0.6);
    let (fw, sd) = (v(-0.16, -0.42, 0.9).unit(), v(-1.0, 0.1, -0.13).unit());
    let sd = (sd - fw * sd.dot(fw)).unit();
    let mut up = sd.cross(fw);
    if up[1] < 0.0 {
        up = -up;
    }
    f.add(Ellipsoid(c, v(2.5, 2.3, 1.35), M3([sd, fw, up])), 0.6);
    digits(cfg, f, c, fw, sd, up, &[5.2, 6.6, 6.6, 5.4], &[-54.0, -20.0, 14.0, 48.0], 1.04, 0.35, 2.5, 0.45, 0.62, 0.8);
}

fn head_mass(f: &mut Field) {
    let (uu, ll) = (*UPPER, *LOWER);
    let (a, b) = (uu.ell(v(0.0, -1.6, 0.2), v(8.9, 10.2, 5.4), M3::ID), ll.ell(v(0.0, -1.4, 0.1), v(8.7, 9.8, 3.6), M3::ID));
    let ((a0, a1), (b0, b1)) = (a.bbox(), b.bbox());
    f.add(Func(|p: V3| smax(a.at(p), -uu.inv(p)[2], 0.7), a0, a1), 1.2);
    f.add(Func(|p: V3| smax(b.at(p), ll.inv(p)[2], 0.7), b0, b1), 1.0);
    f.add(uu.ell(v(0.0, -7.6, 2.3), v(4.4, 3.2, 1.9), M3::ID), 1.2); // snout
    f.add(ll.ell(v(0.0, -3.4, -4.2), v(6.4, 5.4, 4.3), M3::ID), 1.2); // throat sac
    for s in [-1.0, 1.0] {
        f.add(uu.sphere(v(s * 5.0, -2.9, 4.6), 2.55), 0.9); // eye turrets
        f.add(uu.ell(v(s * 6.4, 3.4, 3.4), v(2.5, 4.3, 2.1), rot(18.0, s * 12.0, s * 16.0)), 0.6); // poison gland
    }
}

/// Lumpy, granular skin and wrinkles, worked into the whole body before the hard parts go on.
fn hide(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (n1, n2, n3) = (Noise3::new(2.4, seed + 1), Noise3::new(0.95, seed + 2), Noise3::new(0.5, seed + 3));
    f.map(|p, d| {
        if d.abs() >= 0.9 {
            return d;
        }
        d - 0.2 * n1.at(p) - cfg.pick(0.12, 0.1) * n2.at(p).clamp(-0.2, 1.0) - cfg.pick(0.1, 0.0) * n3.at(p).clamp(0.0, 1.0)
    });
}

fn mouth(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (uu, ll) = (*UPPER, *LOWER);
    f.sub(uu.ell(v(0.0, -2.6, -0.3), v(7.1, 8.1, 2.7), M3::ID), 0.35);
    f.sub(ll.ell(v(0.0, -2.4, 0.3), v(7.0, 7.7, 2.1), M3::ID), 0.35);
    // the gullet, and the skin at the corners of the mouth
    f.sub(Ellipsoid(HC + *HR * v(0.0, 1.4, -0.9), v(4.4, 5.6, 2.5), *HR * rot(12.0, 0.0, 0.0)), 0.7);
    let g = [v(0.0, 4.6, -1.3), v(0.0, 7.5, -2.6), v(0.0, 10.0, -5.0)].into_iter().map(|q| HC + *HR * q).collect::<Vec<_>>();
    f.sub(limb(&g, &[2.7, 2.3, 1.5], 6), 0.4);
    for [y, r] in [[4.0, 3.3], [5.6, 2.75]] {
        // folds round the gullet
        f.add(Ring(HC + *HR * v(0.0, y, -1.2 - 0.3 * (y - 4.0)), (*HR * v(0.0, 1.0, -0.35).unit()).unit(), r, 0.55), 0.4);
    }
    for s in [-1.0, 1.0] {
        for [y, r] in [[-1.0, 0.95], [-2.7, 0.62]] {
            let (a, b) = (uu.p(v(s * 7.95, y, 0.5)), ll.p(v(s * 7.75, y, -0.4)));
            f.add(limb(&[a, (a + b) / 2.0 - *HR * v(s * 0.8, -0.9, 0.0), b], &[r, r * 0.8, r], 5), 0.35);
        }
    }
    for y in [-7.6_f64, -6.0, -4.4, -2.8] {
        // ribs of the palate
        let w = 5.6 * (1.0 - ((y + 2.6) / 8.1).powi(2)).max(0.0).sqrt();
        f.add(
            limb(
                &linspace(-1.0, 1.0, 7)
                    .map(|x| {
                        uu.p(v(
                            x * w,
                            y - 0.8 * (1.0 - x * x),
                            0.05 + 2.2 * (1.0 - x * x * 0.9).max(0.0).sqrt() * (1.0 - ((y + 2.6) / 8.1).powi(2)).max(0.05).sqrt(),
                        ))
                    })
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.36, 0.5); 2],
                3,
            ),
            0.2,
        );
    }
    // lips
    for (jt, w, l, y0, z, r) in [(uu, 8.35, 9.6, -1.6, 0.3, 0.8), (ll, 8.2, 9.2, -1.4, -0.25, 0.85)] {
        let pts = linspace(-1.55, 1.55, 15).map(|t| jt.p(v(w * t.sin(), y0 - l * t.cos(), z))).collect::<Vec<_>>();
        f.add(limb(&pts, &[r * 0.9, r, r * 1.1, r, r * 0.9], 3), 0.3);
    }
    let n = cfg.choose(19, 13);
    for (jt, w, l, y0, sg) in [(uu, 7.75, 9.0, -1.6, -1.0), (ll, 7.6, 8.6, -1.4, 1.0)] {
        for j in 0..n {
            let t = -1.3 + 2.6 * (j as f64 + (if sg < 0.0 { 0.0 } else { 0.5 })) / (n as f64 - 1.0) + rng.uniform(-0.03, 0.03);
            if t > 1.33 || (sg > 0.0 && (t - 0.12).abs() < 0.2) {
                // the tongue lies here
                continue;
            }
            let big = j % 5 == 2;
            let ln = if big { 2.7 } else { rng.uniform(1.1, 1.8) };
            let q = v(w * t.sin(), y0 - l * t.cos(), sg * -0.1);
            let o = v(-t.sin() * 0.22 + rng.uniform(-0.14, 0.14), t.cos() * 0.22 + rng.uniform(-0.1, 0.1), 0.0);
            let r = cfg.pick(0.52, 0.64) * (if big { 1.25 } else { 1.0 });
            f.add(
                limb(
                    &[jt.p(q), jt.p(q + v(0.0, 0.0, sg * ln * 0.55) + o * 0.1), jt.p(q + v(0.0, 0.0, sg * ln) + o * ln)],
                    &[r * 1.15, r * 0.85, cfg.pick(0.24, 0.5)],
                    4,
                ),
                0.08,
            );
        }
    }
    for x in [-4.6, -3.0, -1.5, 3.4, 4.9] {
        // veins on the floor of the mouth
        let q = [[2.0, 0.6], [-0.8, 0.85], [-3.6, 1.0], [-6.4, 0.8]]
            .into_iter()
            .map(|[y, w]| f.surface_point(ll.p(v(x * w, y, -3.4)), ll.r.0[2], 4.4))
            .collect::<Vec<_>>();
        let q = q.into_iter().flatten().collect::<Vec<_>>();
        if q.len() > 2 {
            f.add(limb(&q, &[0.6, cfg.pick(0.45, 0.55), 0.35], 4), 0.3);
        }
    }
    // slime between the jaws
    for t in [-0.95_f64, -0.5, 0.75] {
        let (a, b) = (uu.p(v(7.5 * t.sin(), -1.6 - 8.8 * t.cos(), 0.0)), ll.p(v(7.4 * t.sin(), -1.4 - 8.5 * t.cos(), 0.0)));
        f.add(
            limb(
                &[a, a * 0.5 + b * 0.5 - v(0.0, 0.0, 0.2), b],
                &[cfg.pick(0.55, 0.65), cfg.pick(0.31, 0.52), cfg.pick(0.55, 0.65)],
                6,
            ),
            0.15,
        );
    }
}

fn face(cfg: &Cfg, f: &mut Field) {
    let uu = *UPPER;
    for s in [-1.0, 1.0] {
        let e = v(s * 5.35, -3.7, 4.9);
        f.sub(uu.sphere(e + v(s * 0.3, -0.75, 0.1), 1.95), 0.3);
        f.add(uu.sphere(e, 1.95), 0.04);
        let look = v(s * 0.62, -1.0, 0.05).unit();
        let mm = uu.r * M3([look.cross(v(0.0, 0.0, 1.0)).unit(), look.cross(v(0.0, 0.0, 1.0)).unit().cross(look), look]);
        let c = uu.p(e);
        f.sub(Ellipsoid(c + mm.0[2] * 2.0, v(1.3, cfg.pick(0.42, 0.5), 0.6), mm), 0.06); // a toad's pupil lies flat
        for [up, z] in [[1.0, 1.5], [-1.0, 1.5]] {
            // lids
            let mut pts = Vec::new();
            for t in linspace(-1.0, 1.0, 9) {
                let mut p = v(2.15 * t, up * z * (1.0 - t * t).powf(0.5) + 0.0, 0.0);
                p[2] = if t.abs() < 1.0 { (2.2_f64.powi(2) - p[0].powi(2) - p[1].powi(2)).max(0.05).sqrt() } else { 0.4 };
                pts.push(c + mm * p);
            }
            f.add(limb(&pts, &[0.45, if up > 0.0 { 0.62 } else { 0.5 }, 0.45], 3), 0.15);
        }
        // brow: a bony ridge that runs back into a horn
        let pts = vec![
            uu.p(v(s * 2.2, -6.6, 4.3)),
            uu.p(v(s * 3.5, -5.7, 6.7)),
            uu.p(v(s * 5.8, -4.2, 7.7)),
            uu.p(v(s * 7.5, -1.9, 7.6)),
            uu.p(v(s * 8.6, 0.9, 8.4)),
        ];
        f.add(limb(&pts, &[0.7, 1.0, 1.15, 0.95, cfg.pick(0.38, 0.52)], 5), 0.35);
        f.add(
            limb(&[uu.p(v(s * 1.4, -9.4, 2.6)), uu.p(v(s * 2.3, -7.4, 3.8)), uu.p(v(s * 2.9, -5.2, 4.7))], &[0.5, 0.75, 0.6], 5),
            0.5,
        );
        // nostril
        f.add(Ring(uu.p(v(s * 1.75, -10.2, 2.9)), (uu.r * v(s * 0.5, -0.7, 0.75).unit()).unit(), 0.62, 0.32), 0.25);
        f.sub(uu.ell(v(s * 1.75, -10.3, 3.0), v(0.42, 0.7, 0.42), M3::ID), 0.1);
        // wrinkles at the corner of the mouth
        for i in 0..3 {
            let y = 0.6 + 1.25 * i as f64;
            let q = [1.6, 0.2, -1.4]
                .into_iter()
                .map(|z| f.surface_point(uu.p(v(s * 3.0, y, z)), uu.r * v(s * 1.0, 0.1, 0.0), 12.0))
                .collect::<Vec<_>>();
            let q = q.into_iter().flatten().collect::<Vec<_>>();
            if q.len() == 3 && !q.iter().any(|&p| uu.r.inv(p - uu.c)[0].abs() > 9.4) {
                f.add(limb(&q, &[0.4, 0.6, 0.4], 4), 0.3);
            }
        }
        // ear drum
        let q = f.surface_point(uu.p(v(s * 4.0, 0.6, 1.9)), uu.r * v(s, 0.0, 0.15), 9.0);
        if let Some(q) = q {
            let nn = uu.r * v(s, -0.05, 0.3).unit();
            f.add(Ring(q, nn.unit(), 1.1, 0.34), 0.2);
        }
        for y in [-0.2, 1.8, 3.8, 5.6] {
            // pores of the gland
            if let Some(q) = f.surface_point(uu.p(v(s * 6.2, y, 2.4)), uu.r * v(s * 0.35, 0.05, 1.0).unit(), 7.0) {
                f.sub(Sphere(q + uu.r * v(0.0, 0.0, 0.1), 0.34), 0.15);
            }
        }
    }
    // wrinkles across the throat sac
    for z in [-3.4, -5.0, -6.5] {
        let mut pts = Vec::new();
        for a in linspace(-1.0, 1.0, 7) {
            if let Some(q) = f.surface_point(LOWER.p(v(0.0, -2.0, z)), LOWER.r * v(a.sin(), -a.cos(), -0.1), 9.0) {
                pts.push(q);
            }
        }
        if pts.len() > 3 {
            f.add(limb(&pts, &[0.3, 0.5, 0.3], 3), 0.35);
        }
    }
}

/// Crest of plates down the spine, and rows of curved spines either side.
fn back(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ss = loft::curve(&[v(0.0, 3.0, 25.0), v(0.0, 4.5, 22.5), v(0.0, 4.6, 18.0), v(0.0, 4.4, 13.0), v(0.0, 4.6, 8.0)], 60);
    let dw = loft::curve(&[v(0.0, 0.35, 1.0), v(0.0, 0.8, 0.62), v(0.0, 1.0, 0.12), v(0.0, 1.0, -0.05), v(0.0, 1.0, -0.2)], 60);
    for (j, i) in (1..60).step_by(6).enumerate() {
        let d = dw[i].unit();
        let Some(q) = f.surface_point(ss[i], d, 12.0) else { continue };
        let h = [2.0, 2.7, 3.3, 3.5, 3.4, 3.1, 2.7, 2.3, 1.8, 1.4][j];
        let t = v(1.0, 0.0, 0.0).cross(d).unit();
        let t = if t[2] < 0.0 { t } else { -t }; // down the back
        let (a, b, c) = (q - d * 0.7 - t * 1.25, q - d * 0.7 + t * 1.35, q + d * h + t * 0.9);
        f.add(Tri(a, b, c, cfg.pick(0.44, 0.6)), 0.25);
        f.add(limb(&[a + d * 0.2, q + d * h * 0.55 - t * 0.1, c], &[0.7, 0.58, cfg.pick(0.4, 0.56)], 5), 0.2);
    }
    for s in [-1.0, 1.0] {
        for (row, V3([x, w, h0])) in [v(3.4, 0.36, 2.7), v(6.3, 0.85, 2.1)].into_iter().enumerate() {
            for i in (4 + 3 * row..56).step_by(8) {
                let d = (dw[i] + v(s * w, 0.0, 0.0)).unit();
                let Some(q) = f.surface_point(ss[i] + v(s * x * 0.6, 0.0, 0.0), d, 12.0) else { continue };
                let h = h0 * rng.uniform(0.75, 1.2) * (1.0 - 0.35 * i as f64 / 60.0);
                f.add(Sphere(q - d * 0.2, 1.0), 0.4);
                f.add(
                    limb(
                        &[q - d * 0.4, q + d * h * 0.55 + v(0.0, 0.0, 0.1), q + d * h + v(s * 0.1, 0.0, 0.5)],
                        &[0.78, 0.56, cfg.pick(0.27, 0.5)],
                        5,
                    ),
                    0.15,
                );
            }
        }
    }
    for (s, a, b) in [(-1.0, v(-9.2, 0.6, 22.6), v(-17.4, -5.6, 17.6)), (1.0, v(9.2, 1.2, 23.0), v(18.2, 3.4, 25.2))] {
        // and on the upper arms
        for t in [0.15, 0.5, 0.85] {
            let d = v(s * 0.45, 0.75, 0.75).unit();
            if let Some(q) = f.surface_point(a + (b - a) * t, d, 6.0) {
                f.add(
                    limb(&[q - d * 0.4, q + d * 1.0, q + d * 1.9 + v(0.0, 0.0, 0.35)], &[0.75, 0.52, cfg.pick(0.27, 0.5)], 5),
                    0.2,
                );
            }
        }
    }
}

fn warts(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let mut seg = vec![(v(0.0, 3.0, 9.0), v(0.0, 3.0, 21.0), 0.9), (UPPER.p(v(0.0, -5.0, 1.2)), UPPER.p(v(0.0, 3.0, 1.5)), 0.5)];
    for [a, b] in [
        [v(-9.2, 0.6, 22.6), v(-17.4, -5.6, 17.6)],
        [v(-17.4, -5.6, 17.6), v(-13.0, -11.6, 5.4)],
        [v(9.2, 1.2, 23.0), v(18.2, 3.4, 25.2)],
        [v(18.2, 3.4, 25.2), v(18.6, -1.6, 32.8)],
        [v(-5.6, 7.2, 8.6), v(-14.8, 1.4, 12.2)],
        [v(5.6, 7.2, 8.6), v(14.8, 0.8, 12.4)],
        [v(-14.8, 1.4, 12.2), v(-13.4, 7.4, 3.0)],
        [v(14.8, 0.8, 12.4), v(13.6, 7.0, 3.0)],
    ] {
        seg.push((a, b, 0.32));
    }
    let w = seg.iter().copied().map(|s| s.2).collect::<Vec<_>>();
    let mut done = Vec::new();
    for _ in 0..cfg.choose(520, 200) {
        let (a, b, _) = seg[rng.weighted(&w)];
        let d = rng.normal3(0.0, 1.0).unit();
        let o = a + (b - a) * rng.uniform(0.0, 1.0);
        if o == a {
            continue;
        }
        let Some(q) = f.surface_point(o, d, 11.0) else { continue };
        if q[2] < 2.0 {
            continue;
        }
        let vv = UPPER.r.inv(q - HC);
        if vv[1] < -1.0 && vv[2] < 1.6 && vv[0].abs() < 9.0 {
            // not in the mouth
            continue;
        }
        if [-1.0, 1.0].iter().any(|s| (q - UPPER.p(v(s * 5.35, -3.7, 4.9))).len() < 3.5) {
            continue;
        }
        let r = [cfg.pick(0.32, 0.5), 0.5, 0.75, 1.05][rng.weighted(&[0.4, 0.33, 0.19, 0.08])];
        if done.iter().copied().any(|(p, s)| (q - p).len() < 0.95 * (r + s)) {
            continue;
        }
        done.push((q, r));
        f.add(Sphere(q - d * r * 0.3, r), 0.22 * r + 0.06);
        if r > 0.7 && !cfg.fdm {
            f.sub(Sphere(q + d * r * 0.8, r * 0.42), 0.08);
        }
    }
}

/// Out over the lower lip, round the dwarf twice.
fn tongue(cfg: &Cfg, f: &mut Field) {
    let mut pts =
        vec![LOWER.p(v(0.4, -0.5, -0.2)), LOWER.p(v(0.9, -5.0, 0.2)), LOWER.p(v(1.3, -9.6, 1.15)), LOWER.p(v(1.7, -11.9, 0.6))];
    let q = pts[pts.len() - 1];
    let e = DW.p(v(-3.9, 2.4, 4.6));
    pts.push(q * 0.6 + e * 0.4 + v(-0.9, -0.8, -0.2));
    pts.push(e);
    let m = pts.len();
    for t in linspace(0.0, 1.0, 15) {
        let a = (168.0 + 560.0 * t).to_radians();
        pts.push(DW.p(v(3.45 * a.cos(), 3.0 * a.sin(), 3.3 - 2.5 * t)));
    }
    pts.push(DW.p(v(3.9, -2.6, 0.6)));
    pts.push(DW.p(v(4.9, -4.0, 1.4)));
    pts.push(DW.p(v(5.2, -4.4, 2.6)));
    let cc = loft::curve(&pts, 110);
    let rr = linspace(0.0, pts.len() as f64 - 1.0, 110)
        .map(|t| {
            interp(
                t,
                &[0.0, 2.0, 4.0, m as f64, m as f64 + 14.0, pts.len() as f64 - 1.0],
                &[2.0, 1.75, 1.15, 0.98, 0.9, cfg.pick(0.6, 0.7)],
            )
        })
        .collect::<Vec<_>>();
    f.add(limb(&cc, &rr, 1), 0.08);
    if !cfg.fdm {
        // papillae
        for i in (12..100).step_by(2) {
            let t = (cc[i + 1] - cc[i - 1]).unit();
            let o = t.cross(v(0.2, 0.3, 1.0)).unit();
            let u = o.cross(t);
            for mut a in [-0.7_f64, 0.1, 0.9] {
                a += if i % 4 == 0 { 0.4 } else { 0.0 };
                let n = if i < 45 { (o * a.sin() + u * a.cos()).unit() } else { (o * a.cos() + u * a.sin()).unit() };
                f.add(Sphere(cc[i] + n * rr[i] * 0.95, 0.24), 0.1);
            }
        }
    }
    f.sub(
        limb(
            &[cc[4] + LOWER.r * v(0.0, 0.0, 1.75), cc[12] + LOWER.r * v(0.0, 0.0, 1.75), cc[17] + LOWER.r * v(0.0, -0.4, 1.5)],
            &[0.3, 0.3, 0.2],
            6,
        ),
        0.25,
    );
}

fn dwarf(cfg: &Cfg, f: &mut Field) {
    let dw = *DW;
    let mail = move |p: V3| {
        // rows of rings, laid like bricks
        let V3([x, y, z]) = dw.inv(p);
        let a = y.atan2(x) * 2.9;
        let j = (z / 0.42).floor();
        -cfg.pick(0.13, 0.0) * (PI * (z / 0.42)).sin().abs() * (PI * (a / 0.55 + 0.5 * modulo(j, 2.0))).sin().abs().powf(0.6)
    };
    // trunk, and the skirt of the mail shirt
    f.add(dw.ell(v(0.0, 0.0, 0.3), v(2.7, 2.2, 1.9), M3::ID), 0.0);
    f.add(Displace(dw.ell(v(0.0, -0.15, 3.0), v(3.1, 2.65, 3.6), M3::ID), mail, 0.14), 0.4);
    f.add(Displace(dw.ell(v(0.0, 0.2, 5.1), v(3.45, 2.3, 1.9), M3::ID), mail, 0.14), 0.3);
    let skirt = move |p: V3| {
        let V3([x, y, z]) = dw.inv(p);
        let a = y.atan2(x);
        let r = ((x / 1.12).powi(2) + (y + 0.1).powi(2)).sqrt();
        let lo = -2.3 + 0.25 * (6.0 * a).sin().abs();
        let rad = 2.35 + 0.3 * (0.5 - z).clamp(0.0, 3.0) + 0.16 * (7.0 * a).sin();
        smax(smax(r - rad, lo - z, 0.2), z - 1.0, 0.4) * 0.8
    };
    f.add(
        Displace(Func(skirt, dw.p(v(0.0, 0.0, -0.6)) - V3::splat(4.4), dw.p(v(0.0, 0.0, -0.6)) + V3::splat(4.4)), mail, 0.14),
        0.15,
    );
    // legs: the right heel ploughs the mud, the left kicks
    for (s, kn, an, toe) in [
        (-1.0, v(-2.0, -3.2, -2.3), v(-2.3, -3.5, -6.1), v(0.1, -0.7, 0.95)),
        (1.0, v(2.4, -4.0, -0.7), v(2.9, -7.4, -2.6), v(0.25, -0.35, 1.0)),
    ] {
        f.add(limb_in(&dw, &[v(s * 1.4, -0.4, -1.2), kn], &[1.6, 1.3], 5, 0.0), 0.3);
        let (kn, an) = (kn, an);
        f.add(limb_in(&dw, &[kn, kn * 0.5 + an * 0.5, an], &[1.25, 1.2, 1.05], 5, 0.0), 0.25);
        f.add(limb_in(&dw, &[kn * 0.62 + an * 0.38, an], &[1.4, 1.2], 5, 0.0), 0.05); // boot
        let d = (an - kn).unit();
        f.add(Ring(dw.p(kn * 0.62 + an * 0.38), (dw.r * d).unit(), 1.36 * dw.s, cfg.pick(0.36, 0.42)), 0.08);
        let t = toe.unit();
        let d = (d - t * d.dot(t)).unit(); // square to the sole
        f.add(
            limb_in(&dw, &[an + d * 0.25 - t * 0.3, an + d * 0.35 + t * 1.3, an + d * 0.2 + t * 2.4], &[1.1, 1.05, 0.95], 4, 0.0),
            0.2,
        );
        let sole = M3([d.cross(t).unit(), t, d]);
        f.add(dw.cuboid(an + d * 1.2 + t * 1.0, v(1.05, 2.1, 0.32), 0.25, sole), 0.06);
        f.add(dw.cuboid(an + d * 1.45 - t * 0.55, v(0.98, 0.62, 0.4), 0.15, sole), 0.05);
        // strap
        f.add(
            limb_in(
                &dw,
                &[an - v(0.95 * s, 0.0, 0.0) + d * 0.1, an + t * 1.1 - d * 0.75, an + v(0.95 * s, 0.0, 0.0) + d * 0.1],
                &[0.32, 0.34, 0.32],
                4,
                0.0,
            ),
            0.06,
        );
    }
    // pauldrons and arms
    for s in [-1.0, 1.0] {
        f.add(dw.ell(v(s * 3.25, 0.1, 5.7), v(1.7, 1.75, 1.45), rot(0.0, s * 28.0, 0.0)), 0.08);
        f.add(dw.ell(v(s * 3.75, 0.1, 4.95), v(1.55, 1.65, 1.0), rot(0.0, s * 28.0, 0.0)), 0.05);
        f.add(dw.sphere(v(s * 3.5, -1.0, 6.3), cfg.pick(0.32, 0.42)), 0.05);
    }
    let nn = v(0.0, -2.35, 8.75); // nose
    for [sh, el, wr] in
        [[v(-3.5, -0.2, 5.0), v(-5.0, -3.2, 4.4), v(-1.75, -4.0, 7.35)], [v(3.5, 0.0, 5.2), v(6.3, -0.4, 5.6), v(7.3, -1.5, 8.3)]]
    {
        let (sh, el, wr) = (sh, el, wr);
        f.add(limb_in(&dw, &[sh, sh * 0.5 + el * 0.5, el], &[1.25, 1.2, 1.0], 5, 0.0), 0.2);
        f.add(limb_in(&dw, &[el, el * 0.5 + wr * 0.5, wr], &[1.0, 1.15, 0.8], 5, 0.0), 0.15);
        let vv = (wr - el).unit();
        for t in [0.35, 0.85] {
            f.add(
                Ring(
                    dw.p(el + (wr - el) * t),
                    (dw.r * vv).unit(),
                    (if t < 0.5 { 1.12 } else { 0.92 }) * dw.s,
                    cfg.pick(0.27, 0.36),
                ),
                0.08,
            );
        }
    }
    // the hand on his nose
    let h = v(-1.15, -3.75, 8.1);
    f.add(dw.ell(h, v(0.95, 0.75, 1.0), rot(0.0, 30.0, 20.0)), 0.25);
    f.add(
        limb_in(&dw, &[h + v(0.1, 0.1, 0.5), h + v(0.45, 0.0, 1.35), nn + v(-0.5, -0.65, 0.35)], &[0.46, 0.46, 0.42], 4, 0.0),
        0.05,
    );
    f.add(
        limb_in(&dw, &[h + v(0.35, -0.35, -0.1), h + v(1.35, -0.5, 0.1), nn + v(0.5, -0.75, -0.1)], &[0.5, 0.48, 0.42], 4, 0.0),
        0.05,
    );
    for (_, z) in [-0.1, -0.75].into_iter().enumerate() {
        // the rest curled
        f.add(
            limb_in(
                &dw,
                &[h + v(-0.55, -0.35, z + 0.4), h + v(0.0, -0.95, z + 0.25), h + v(0.6, -0.55, z)],
                &[0.44, 0.46, 0.4],
                4,
                0.0,
            ),
            0.05,
        );
    }
    hammer(cfg, f, &dw);
    dwarf_head(cfg, f, &dw);
}

fn hammer(cfg: &Cfg, f: &mut Field, dw: &Local) {
    let c = v(7.5, -1.8, 9.2);
    let d = v(0.28, -0.22, 1.0).unit();
    let hh = Local {
        c: dw.p(c),
        r: dw.r * M3([v(0.0, -1.0, 0.0).cross(d).unit(), d.cross(v(0.0, -1.0, 0.0).cross(d).unit()), d]),
        s: dw.s,
    };
    let r = cfg.pick(0.48, 0.58);
    f.add(hh.cone(v(0.0, 0.0, -3.0), v(0.0, 0.0, 6.6), r, r), 0.05);
    f.add(hh.sphere(v(0.0, 0.0, -3.1), 0.75), 0.1);
    if !cfg.fdm {
        for i in 0..5 {
            f.add(Ring(hh.p(v(0.0, 0.0, -2.4 + 0.5 * i as f64)), (hh.r * v(0.25, 0.0, 1.0).unit()).unit(), 0.5, 0.17), 0.04);
        }
    }
    // fist
    f.add(hh.ell(v(0.0, 0.1, 0.0), v(1.05, 1.0, 1.15), M3::ID), 0.1);
    for i in 0..4 {
        let z = 0.85 - 0.56 * i as f64;
        f.add(
            limb(&[hh.p(v(-0.85, 0.3, z)), hh.p(v(-0.55, -0.85, z)), hh.p(v(0.6, -0.8, z - 0.05))], &[0.42, 0.42, 0.36], 4),
            0.04,
        );
    }
    // head: a square face with a chiselled edge, and a beak
    for (x, e, rr) in [(0.0, v(0.95, 0.95, 1.1), 0.12), (-1.75, v(1.0, 0.8, 0.85), 0.1), (-2.75, v(0.5, 1.2, 1.25), 0.15)] {
        f.add(hh.cuboid(v(x, 0.0, 6.0), e, rr, M3::ID), 0.05);
    }
    f.add(
        limb(&[hh.p(v(0.6, 0.0, 6.0)), hh.p(v(2.1, 0.0, 5.9)), hh.p(v(3.5, 0.0, 5.1))], &[0.9, 0.7, cfg.pick(0.32, 0.5)], 5),
        0.08,
    );
    f.add(hh.cuboid(v(0.0, 0.0, 7.2), v(0.55, 0.55, 0.35), 0.1, M3::ID), 0.05);
    if !cfg.fdm {
        for y in [-0.95, 0.95] {
            // rune
            f.sub(hh.cuboid(v(0.0, y, 6.0), v(0.12, 0.2, 0.75), 0.02, M3::ID), 0.02);
            f.sub(hh.cuboid(v(0.2, y, 6.25), v(0.4, 0.2, 0.11), 0.02, rot(0.0, 40.0, 0.0)), 0.02);
        }
    }
}

fn dwarf_head(cfg: &Cfg, f: &mut Field, dw: &Local) {
    let gg = Local { c: dw.p(v(0.0, -0.25, 8.6)), r: dw.r * rot(14.0, 0.0, -6.0), s: dw.s };
    f.add(gg.ell(v(0.0, 0.2, 0.4), v(1.95, 2.0, 2.05), M3::ID), 0.2);
    f.add(gg.ell(v(0.0, -0.7, -0.6), v(1.6, 1.3, 1.2), M3::ID), 0.3);
    // screwed-up eyes under bushy brows, puffed cheeks
    for s in [-1.0, 1.0] {
        f.sub(gg.ell(v(s * 0.85, -1.8, 0.55), v(0.6, 0.45, 0.36), M3::ID), 0.2);
        f.add(
            limb_in(
                &gg,
                &[v(s * 0.3, -1.72, 0.45), v(s * 0.85, -1.72, 0.62), v(s * 1.4, -1.42, 0.42)],
                &[0.2, 0.3, 0.2],
                4,
                cfg.pick(0.0, 0.46),
            ),
            0.08,
        );
        if !cfg.fdm {
            f.add(
                limb_in(
                    &gg,
                    &[v(s * 0.3, -1.76, 0.32), v(s * 0.85, -1.82, 0.3), v(s * 1.4, -1.45, 0.3)],
                    &[0.16, 0.2, 0.16],
                    4,
                    cfg.pick(0.0, 0.46),
                ),
                0.05,
            );
        }
        f.add(
            limb_in(
                &gg,
                &[v(s * 0.2, -1.95, 0.85), v(s * 0.95, -1.98, 1.3), v(s * 1.75, -1.35, 1.2)],
                &[0.36, 0.48, 0.3],
                4,
                cfg.pick(0.0, 0.46),
            ),
            0.08,
        );
        f.add(gg.ell(v(s * 1.1, -1.35, -0.45), v(0.78, 0.68, 0.62), M3::ID), 0.2);
        f.add(gg.ell(v(s * 1.95, 0.25, 0.25), v(0.32, 0.6, 0.75), rot(0.0, s * 12.0, s * -18.0)), 0.08);
    }
    f.add(gg.ell(v(0.0, -1.95, 0.3), v(0.5, 0.8, 0.75), M3::ID), 0.15);
    // hair swept back into a braid, with a circlet
    for a in linspace(-80.0, 80.0, 11) {
        let t = a.to_radians();
        f.add(
            limb_in(
                &gg,
                &[
                    v(1.35 * t.sin(), -1.2 * t.cos(), 1.95),
                    v(1.75 * t.sin(), 0.6, 2.55 - 0.75 * t.sin().abs()),
                    v(1.45 * t.sin(), 2.0, 1.0),
                    v(0.7 * t.sin(), 2.2, -0.8),
                ],
                &[0.34, 0.52, 0.52, 0.45],
                5,
                cfg.pick(0.0, 0.46),
            ),
            0.07,
        );
    }
    f.add(gg.ell(v(0.0, 0.5, 0.9), v(1.85, 1.75, 1.7), M3::ID), 0.1);
    f.add(Ring(gg.p(v(0.0, 0.1, 1.45)), (gg.r * v(0.0, -0.12, 1.0).unit()).unit(), 1.98 * gg.s, cfg.pick(0.28, 0.4)), 0.05);
    for i in 0..6 {
        // braid
        f.add(gg.sphere(v(0.35 * (-1.0_f64).powf(i as f64), 2.55 + 0.12 * i as f64, -0.9 - 0.62 * i as f64), 0.62), 0.08);
    }
    // moustache and forked beard, flung over his chest
    for s in [-1.0, 1.0] {
        f.add(
            limb_in(
                &gg,
                &[v(s * 0.15, -2.2, -0.35), v(s * 1.0, -2.25, -0.75), v(s * 1.95, -1.75, -1.3), v(s * 2.5, -1.85, -1.2)],
                &[0.42, 0.52, 0.42, 0.26],
                5,
                cfg.pick(0.0, 0.46),
            ),
            0.07,
        );
        for (i, x) in [0.25, 0.75, 1.25, 1.65].into_iter().enumerate() {
            let tip = v(s * (1.0 + 0.12 * i as f64), -3.15 + 0.1 * i as f64, -3.6 + 0.12 * i as f64);
            f.add(
                limb_in(
                    &gg,
                    &[
                        v(s * x, -1.65 + (if x > 1.1 { 0.45 } else { 0.0 }), -0.9),
                        v(s * (x * 0.95 + 0.25), -2.5 + (if x > 1.1 { 0.3 } else { 0.0 }), -2.0),
                        tip,
                    ],
                    &[0.52, 0.62, 0.5],
                    5,
                    cfg.pick(0.0, 0.46),
                ),
                0.07,
            );
        }
        f.add(
            limb_in(
                &gg,
                &[v(s * 1.1, -3.05, -3.6), v(s * 1.25, -3.55, -4.6), v(s * 1.6, -4.2, -5.0)],
                &[0.66, 0.62, 0.3],
                5,
                cfg.pick(0.0, 0.46),
            ),
            0.08,
        );
        f.add(
            Ring(
                gg.p(v(s * 1.12, -3.12, -3.75)),
                (gg.r * v(0.1 * s, -0.45, -1.0).unit()).unit(),
                0.62 * gg.s,
                cfg.pick(0.27, 0.38),
            ),
            0.05,
        );
    }
    f.sub(gg.ell(v(0.0, -2.35, -1.15), v(0.5, 0.45, 0.24), M3::ID), 0.08); // gasp
}

fn bog(cfg: &Cfg, f: &mut Field, rr: f64, seed: u64) {
    let (n1, n2) = (Noise3::new(3.0, seed + 5), Noise3::new(1.1, seed + 6));
    let earth = heightfield(Style::Earth, seed);
    let heel = DW.p(v(-2.3, -3.6, -7.3));
    let V3([px, py, pr]) = POOL;
    let prints = vec![v(-14.5, 1.0, 5.6), v(15.0, 1.0, 5.6), v(-11.2, -12.8, 5.2)];
    let fn_ = move |p: V3| {
        let flat = v(p[0], p[1], 0.0);
        let mut h = 0.75 + 0.35 * n1.at(flat) + 0.14 * n2.at(flat) + 0.35 * earth(p[0], p[1]);
        for V3([cx, cy, r]) in prints.iter().copied() {
            // mud squeezed up round the feet and the hand
            let q = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
            h = h + 0.55 * (-((q - r) / 0.8).powi(2)).exp() * (0.7 + 0.5 * n2.at(v(p[0] + 9.0, p[1], 0.0)))
                - 0.25 * (1.0 - q / r).clamp(0.0, 1.0);
        }
        // furrow ploughed by the heel, from the edge of the base
        let t = p[1] - heel[1];
        let cx = heel[0] - 0.12 * t - 0.25 * (1.1 * t).sin();
        let q = (p[0] - cx).abs();
        let on = ((heel[1] + 1.4 - p[1]) / 1.2).clamp(0.0, 1.0);
        let h = h + on * (0.7 * (-((q - 1.85) / 0.6).powi(2)).exp() - 0.8 * (-(q / 1.1).powi(2)).exp());
        // the pool: ripples, and a scalloped bank
        let a = (p[1] - py).atan2(p[0] - px);
        let r = ((p[0] - px).powi(2) + ((p[1] - py) * 1.15).powi(2)).sqrt()
            / (1.0 + 0.07 * (3.0 * a + 1.0).sin() + 0.05 * (7.0 * a).sin());
        let w = 0.12 + cfg.pick(0.1, 0.08) * (3.3 * ((p[0] + 13.5).powi(2) + (p[1] - 11.5).powi(2)).sqrt()).sin();
        let m = ((r - pr + 0.5) / 0.8).clamp(0.0, 1.0);
        let m = m * m * (3.0 - 2.0 * m);
        let h = w * (1.0 - m) + (h + 0.55 * (-((r - pr - 0.6) / 0.8).powi(2)).exp()) * m;
        let q = ((rr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - h * q) * 0.7
    };
    f.add(Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 2.8)), 0.0);
}

/// Strings of eggs in the pool, and tadpoles that already have teeth.
fn spawn(cfg: &Cfg, f: &mut Field) {
    let pts = vec![
        v(-16.5, 15.0, 0.4),
        v(-13.0, 17.3, 0.5),
        v(-10.2, 15.8, 0.5),
        v(-12.4, 13.6, 0.5),
        v(-9.4, 11.6, 0.55),
        v(-6.4, 13.4, 0.5),
        v(-4.6, 16.4, 0.8),
        v(-1.6, 16.0, 1.4),
    ];
    let cc = loft::curve(&pts, 400);
    f.add(limb(&cc.iter().copied().step_by(20).collect::<Vec<_>>(), &[0.55, 0.55], 2), 0.12);
    let (mut s, mut last) = (0.0, -9.0);
    for i in 1..400 {
        s += (cc[i] - cc[i - 1]).len();
        if s - last > cfg.pick(1.12, 1.45) {
            last = s;
            f.add(Sphere(cc[i] + v(0.0, 0.0, 0.12), cfg.pick(0.66, 0.78)), 0.1);
            if !cfg.fdm {
                f.sub(Sphere(cc[i] + v(0.0, 0.0, 0.92), 0.26), 0.06);
            }
        }
    }
    for [x, y, deg, sc] in [[-16.4, 11.2, 150.0, 1.15], [-7.2, 8.7, 20.0, 0.95], [-8.6, 18.6, -75.0, 1.0]] {
        let ll = Local { c: v(x, y, 0.55), r: rot(0.0, 0.0, deg), s: sc };
        f.add(ll.ell(v(0.0, 0.0, 0.2), v(1.35, 1.7, 0.95), M3::ID), 0.1);
        f.add(
            limb(
                &[ll.p(v(0.0, 1.0, 0.1)), ll.p(v(0.5, 2.4, 0.0)), ll.p(v(-0.3, 3.6, 0.0)), ll.p(v(0.4, 4.7, 0.1))],
                &[0.8, 0.52, 0.45, 0.33],
                5,
            ),
            0.2,
        );
        f.add(Tri(ll.p(v(0.5, 2.0, 0.6)), ll.p(v(-0.2, 3.4, 0.95)), ll.p(v(0.4, 4.6, 0.2)), cfg.pick(0.3, 0.5)), 0.15);
        for ss in [-1.0, 1.0] {
            f.add(ll.sphere(v(ss * 0.85, -0.75, 0.75), cfg.pick(0.42, 0.5)), 0.05);
        }
        f.sub(ll.ell(v(0.0, -1.6, 0.15), v(0.85, 0.6, 0.32), M3::ID), 0.08);
        if !cfg.fdm {
            for xx in [-0.5, 0.0, 0.5] {
                f.add(ll.cone(v(xx, -1.35, 0.5), v(xx, -1.5, 0.08), 0.2, 0.14), 0.03);
            }
        }
    }
}

fn reeds(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (cx, cy, n) in [(3.6, 19.8, 7), (-20.3, 7.8, 4), (20.0, 9.6, 4)] {
        let g = lay(f, cx, cy, 0.0, 9.0);
        f.add(Ellipsoid(g + v(0.0, 0.0, 0.1), v(2.0, 1.7, 1.0), M3::ID), 0.5);
        for j in 0..n {
            let a = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.3, 0.3);
            let o = v(a.cos(), a.sin(), 0.0);
            let p = g + o * rng.uniform(0.4, 1.2);
            let ln = rng.uniform(5.0, 9.0) * (if n > 5 { 1.0 } else { 0.75 });
            let up = (o * 0.18 + v(0.0, 0.0, 1.0)).unit();
            let mut q = p + up * ln;
            if q[0].powi(2) + q[1].powi(2) > 22.5_f64.powi(2) {
                q = (q * (22.5 / q[0].hypot(q[1]))).with_z(q[2]);
            }
            if j % 3 == 0 {
                // bulrush
                f.add(yokai::rod(cfg, &[p - up * 0.5, (p + q) / 2.0 + o * 0.2, q], &[0.46, 0.42, 0.38], 5), 0.12);
                f.add(Cone(q - up * 2.0, q - up * 0.6, 0.78, 0.78), 0.06);
            } else {
                // snapped and hanging
                let e = q + o * 1.5 - v(0.0, 0.0, 2.6 + rng.uniform(0.0, 1.0));
                let e = (e * (22.8 / e[0].hypot(e[1])).min(1.0)).with_z(e[2]);
                f.add(yokai::rod(cfg, &[p - up * 0.5, (p + q) / 2.0, q], &[0.55, 0.5, 0.42], 5), 0.12);
                f.add(yokai::rod(cfg, &[q, q * 0.5 + e * 0.5 + v(0.0, 0.0, 0.3), e], &[0.44, 0.46, 0.33], 4), 0.05);
            }
        }
    }
}

/// His round shield, dropped and half trodden in: boss, rivets and a painted anvil in relief.
fn shield(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: v(-1.6, -17.6, 3.1), r: rot(38.0, 10.0, 8.0), s: 1.0 };
    let n = ll.r.0[2];
    let rr = 4.1;
    let board = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let r = (x * x + y * y).sqrt();
        let g = (modulo(x + 0.8, 1.6) - 0.8).abs();
        ((z + 0.03 * r * r).abs() - cfg.pick(0.55, 0.7) + (if z > 0.0 { 0.18 * (1.0 - g / 0.2).clamp(0.0, 1.0) } else { 0.0 }))
            .max(r - rr)
            * 0.85
    };
    f.add(Func(board, ll.c - V3::splat(4.6), ll.c + V3::splat(4.6)), 0.08);
    f.add(Ring(ll.p(v(0.0, 0.0, -0.45)), n.unit(), rr, cfg.pick(0.55, 0.66)), 0.06);
    f.add(ll.ell(v(0.0, 0.0, 0.3), v(1.35, 1.35, 1.1), M3::ID), 0.08);
    f.add(Ring(ll.p(v(0.0, 0.0, 0.45)), n.unit(), 1.45, 0.32), 0.06);
    for i in 0..8 {
        let a = 2.0 * PI * i as f64 / 8.0 + 0.2;
        f.add(ll.sphere(v(rr * a.cos(), rr * a.sin(), 0.1), cfg.pick(0.33, 0.42)), 0.05);
    }
    for i in 0..4 {
        // straps from the boss to the rim
        let a = 2.0 * PI * i as f64 / 4.0 + 0.6;
        f.add(ll.cuboid(v(2.7 * a.cos(), 2.7 * a.sin(), 0.33), v(1.2, 0.42, 0.28), 0.08, rot(0.0, 0.0, a.to_degrees())), 0.05);
    }
}

/// Dropped out of the air by the smell: on its back, feet up, tongue out.
fn crow(cfg: &Cfg, f: &mut Field) {
    let g = lay(f, 18.2, -10.4, 0.0, 9.0);
    let ll = Local { c: g + v(0.0, 0.0, 0.75), r: rot(0.0, 8.0, 128.0), s: 1.05 };
    f.add(ll.ell(v(0.0, 0.0, 0.35), v(1.35, 2.2, 1.2), M3::ID), 0.15);
    f.add(ll.sphere(v(0.2, -2.5, 0.2), 0.98), 0.25);
    f.add(
        limb(
            &[ll.p(v(0.3, -3.2, 0.3)), ll.p(v(0.6, -4.2, 0.35)), ll.p(v(0.8, -4.9, 0.0))],
            &[0.6, 0.45, cfg.pick(0.28, 0.46)],
            4,
        ),
        0.08,
    );
    f.add(Ring(ll.p(v(0.75, -2.75, 0.85)), (ll.r * v(0.5, -0.2, 1.0).unit()).unit(), 0.32, 0.17), 0.05);
    for s in [-1.0, 1.0] {
        // wings thrown open on the mud
        for i in 0..5 {
            let a = (12.0 + 26.0 * i as f64).to_radians();
            let b = ll.p(v(s * 1.0, -0.8 + 0.3 * i as f64, -0.3));
            let e = ll.p(v(s * (1.2 + 3.5 * a.cos() * (1.0 - 0.06 * i as f64)), -1.0 + 3.8 * a.sin(), 0.1 - 0.1 * i as f64));
            f.add(limb(&[b, (b + e) / 2.0 + v(0.0, 0.0, 0.15), e], &[0.55, 0.62, cfg.pick(0.4, 0.55)], 4), 0.07);
        }
        let (k, t) = (ll.p(v(s * 0.6, 1.0, 1.9)), ll.p(v(s * 0.75, 0.8, 3.1)));
        f.add(yokai::rod(cfg, &[ll.p(v(s * 0.6, 0.8, 0.8)), k, t], &[0.6, 0.4, 0.34], 4), 0.1);
        for [x, y] in [[-0.5, -0.5], [0.5, -0.5], [0.0, 0.7]] {
            f.add(
                yokai::rod(
                    cfg,
                    &[t, t + ll.r * v(x * 0.8, y * 0.8, 0.45), t + ll.r * v(x * 1.0, y * 1.0, 0.2)],
                    &[0.33, 0.33, 0.31],
                    3,
                ),
                0.05,
            );
        }
    }
    for x in [-0.5, 0.0, 0.5] {
        // tail
        f.add(limb(&[ll.p(v(x * 0.6, 1.8, 0.1)), ll.p(v(x * 1.9, 4.2, -0.35))], &[0.55, 0.55], 3), 0.06);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1366;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, 50.0, 45.0, 0.125);
    let rr = base_dims(50.0).2;
    torso(&mut f);
    head_mass(&mut f);
    limbs(cfg, &mut f);
    hide(cfg, &mut f, seed);
    mouth(cfg, &mut f, &mut rng);
    face(cfg, &mut f);
    warts(cfg, &mut f, &mut rng); // before the spines, or they would land on the tips
    back(cfg, &mut f, &mut rng);
    let head_top = f.surface_point(UPPER.p(v(5.2, -3.0, 4.6)), v(0.0, 0.0, 1.0), 8.0).ok_or("no surface at the eye")?[2];
    bog(cfg, &mut f, rr, seed);
    spawn(cfg, &mut f);
    reeds(cfg, &mut f, &mut rng);
    shield(cfg, &mut f);
    crow(cfg, &mut f);
    dwarf(cfg, &mut f);
    tongue(cfg, &mut f);
    figure(yokai::finish(cfg, &mut f, 50.0, 0.0)?, &[("head_top", head_top)])
}
