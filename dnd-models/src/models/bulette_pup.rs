//! Bulette Pup, Medium, 25 mm base: a young land shark, half dug out of its burrow and very pleased with the boot it
//! found, forequarters down and rump up like a dog at play, the boot swinging from its jaws.
//!
//! Kept distinct from the Bulette (a carapace of worn scutes erupting from a field, seen only to the waist): the whole
//! pup is on show, with a pup's proportions: a head too big for it, large round eyes, thick short legs, paws it has yet
//! to grow into, a stub of a tail, and a crest that is still a low, soft sail.
//!
//! Body: a loft from the croup to the neck (`loft.Loft`, `muscle`). Armor: overlapping bands of plates (`_Plate`) from the
//! nape to the tail, each plate a rounded, keeled tile proud at its rear edge; between the bands the hide is pebbled.
//! Head: a blunt bullet snout with a plated brow, nostril slits, a row of peg teeth along each lip.
//! Paws: three broad digging claws on each foot.
//!
//! Base: turned earth, the mouth of the burrow behind it with thrown soil, clods and a half-buried bone.
//!
//! No SRD stat block, so the base carries the name only. The size (Medium) is as listed on aidedd.org for
//! the 2024 rules; it was not checked against the book.
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::bones::bone;
use crate::kits::common::{largest, Local};
use crate::kits::loft::{cord, muscle, Loft, Station};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Cuboid, Displace, Ellipsoid, Field, Prim};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// A keeled tile at c, curved over the body with radius rad: half width w, half length l, half thickness t.
struct Plate {
    c: V3,
    /// Across it, toward its rear, and out from the body.
    b: M3,
    w: f64,
    l: f64,
    t: f64,
    rad: f64,
}

impl Prim for Plate {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.w.hypot(self.l) + self.t + 0.4);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.b.inv(p - self.c);
        let z = z + x * x / (2.0 * self.rad);
        let edge = ((x.abs() / self.w).powi(3) + (y.abs() / self.l).powi(3) + 1e-9).cbrt() - 1.0;
        let th = self.t + 0.12 * (-(x / 0.28).powi(2)).exp() - 0.08 * (-y / self.l).clamp(0.0, 1.0);
        smax(edge * self.w.min(self.l), z.abs() - th, 0.14) * 0.9
    }
}

/// Broad digging paw, c the middle of the sole, with three heavy claws.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, yaw: f64, s: f64) {
    let a = yaw.to_radians();
    let (ff, ss) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
    let up = UP;
    f.add(Cone(wr, c + up * 0.75 * s, 1.0 * s, 1.1 * s), 0.4);
    f.add(Ellipsoid(c + up * 0.55 * s + ff * 0.2 * s, v(1.4 * s, 1.4 * s, 0.75 * s), rot(0.0, 0.0, yaw)), 0.35);
    let (rt, rc) = (cfg.pick(0.2, 0.52), cfg.pick(0.44, 0.56));
    for k in [-1.0, 0.0, 1.0] {
        let d = (ff + ss * 0.34 * k).unit();
        let r = c + ss * k * 0.85 * s + d * 0.9 * s;
        f.add(Ellipsoid(r + up * 0.62 * s, v(0.55 * s, 0.75 * s, 0.6 * s), rot(0.0, 0.0, yaw)), 0.15);
        let q = r + d * 0.5 * s + up * 0.62 * s;
        f.add(cord(&[q, q + d * 0.85 * s + up * 0.12 * s, q + d * 1.75 * s - up * 0.42 * s], &[rc * s, rc * 0.93 * s, rt]), 0.06);
    }
}

/// A soft leather boot held by the shaft: L is its frame, +z up the shaft and -y toward the toe.
fn boot(cfg: &Cfg, f: &mut Field, l: &Local) {
    let fp = |a, b| cfg.pick(a, b);
    f.add(l.cone(v(0.0, 0.0, 0.4), v(0.0, 0.1, 3.2), 0.95, 1.1), 0.0);
    f.add(l.ell(v(0.0, -0.2, 0.0), v(0.95, 1.2, 0.85), M3::ID), 0.3);
    f.add(l.ell(v(0.0, -1.5, -0.2), v(0.85, 1.4, 0.7), M3::ID), 0.35);
    f.sub(l.cone(v(0.0, 0.12, 2.2), v(0.0, 0.12, 4.0), fp(0.45, 0.35), fp(0.68, 0.45)), 0.05);
    f.add(l.cuboid(v(0.0, -1.1, -0.85), v(0.92, 1.75, fp(0.28, 0.46)), 0.2, M3::ID), 0.04); // sole
    f.add(l.cuboid(v(0.0, 0.65, -1.1), v(0.8, 0.55, fp(0.32, 0.5)), 0.1, M3::ID), 0.04); // heel

    // turned-down top, ankle strap
    for (z, r) in [(2.75, 1.16), (1.2, 1.02)] {
        f.add(
            cord(
                &linspace(0.0, 2.0 * PI, 15).map(|t| l.p(v(r * t.cos(), 0.08 + r * t.sin(), z))).collect::<Vec<_>>(),
                &vec![fp(0.26, 0.4); 15],
            ),
            0.05,
        );
    }
    f.add(l.cuboid(v(1.05, -0.3, 1.2), v(0.2, 0.36, 0.4), 0.08, M3::ID), 0.04); // buckle
    f.sub(l.cone(v(-1.2, -2.0, -0.55), v(1.2, -2.3, -0.55), 0.16, 0.16), 0.05); // the sole coming away
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3307;
    let dd = DIAM;
    let (r_b, hh, r_top) = base_dims(dd);
    let fp = |a, b| cfg.pick(a, b);
    let h = cfg.vox(0.094);
    let mut rng = Rng::new(SEED);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.6), v(r_b, r_b, hh + 19.0), h);
    let up = v(0.0, -0.3, 1.0).unit();
    let body = Loft::new(
        &[
            (vv(0.0, 8.4, 8.6), [1.7, 1.6, 1.7]),
            (vv(0.0, 6.6, 9.0), [3.1, 2.7, 2.9]),
            (vv(0.0, 3.6, 8.8), [3.8, 3.1, 3.4]),
            (vv(0.0, 0.4, 7.6), [4.0, 3.2, 3.4]),
            (vv(0.0, -2.6, 6.4), [3.7, 3.1, 3.0]),
            (vv(0.0, -5.0, 6.2), [3.0, 2.7, 2.6]),
        ],
        Some(up),
        34,
        0.6,
    );
    f.add(&body, 0.0);
    let tail = Loft::new(
        &[
            (vv(0.0, 7.4, 9.2), [1.7, 1.6, 1.6]),
            (vv(0.4, 9.2, 10.2), [1.15, 1.1, 1.1]),
            (vv(1.0, 10.2, 11.8), [0.75, 0.75, 0.75]),
            (vv(1.3, 10.3, 13.0), [0.42, 0.42, 0.42]),
        ],
        None,
        16,
        0.6,
    );
    f.add(&tail, 0.8);
    // legs: forelegs stretched out in front, hind legs braced under the rump
    let fore = [
        (1.0, [vv(2.9, -2.6, 5.2), vv(4.6, -1.4, 3.0), vv(4.9, -4.0, 1.7), vv(5.0, -5.4, 0.35)], 14.0),
        (-1.0, [vv(-2.9, -2.4, 5.2), vv(-4.7, -0.8, 3.0), vv(-5.3, -3.2, 1.7), vv(-5.6, -4.5, 0.35)], -20.0),
    ];
    let hind = [
        (1.0, [vv(2.5, 5.0, 7.6), vv(4.2, 3.2, 5.0), vv(4.0, 5.9, 2.9), vv(4.2, 5.0, 0.35)], 10.0),
        (-1.0, [vv(-2.5, 5.4, 7.6), vv(-4.2, 4.2, 5.0), vv(-4.0, 7.2, 2.9), vv(-4.3, 6.4, 0.35)], -14.0),
    ];
    for i in [1, 0] {
        let (_, [sh, el, wr, pa], yaw) = fore[i];
        f.add(muscle(sh + v(0.0, 0.2, 1.2), el, 1.5, 2.0, 0.7), 0.7);
        f.add(Cone(el, wr, 1.35, 1.15), 0.4);
        paw(cfg, &mut f, wr, pa, yaw, 1.05);
        let (_, [hp, st, ho, pa], yaw) = hind[i];
        f.add(muscle(hp + v(0.0, 0.4, 0.9), st, 1.75, 2.5, 0.72), 0.8);
        f.add(Cone(st, ho, 1.4, 1.0), 0.45);
        f.add(Cone(ho, pa + v(0.0, 0.0, 1.1), 1.0, 1.0), 0.3);
        paw(cfg, &mut f, pa + v(0.0, 0.2, 1.4), pa, yaw, 1.0);
    }
    // the big head, tipped to one side
    let k = Local { c: vv(0.5, -7.0, 8.0), r: rot(0.0, 0.0, 14.0) * rot(4.0, 0.0, 0.0) * rot(0.0, 13.0, 0.0), s: 1.0 };
    f.add(k.ell(v(0.0, 1.0, 0.3), v(3.0, 3.1, 2.7), M3::ID), 0.9);
    f.add(k.ell(v(0.0, -1.6, 0.35), v(2.35, 3.0, 1.75), M3::ID), 0.8); // upper jaw: a blunt bullet
    f.add(k.ell(v(0.0, -0.6, -1.75), v(2.15, 3.0, 0.95), M3::ID), 0.35); // lower jaw

    // pebbled hide, before the plates go on
    let (pebbles, lumps) = (Noise3::with_size(0.55, SEED, 64), Noise3::new(1.5, SEED + 1));
    f.map(|p, d| if (d as f32).abs() < 0.3 { d + fp(0.07, 0.05) * pebbles.at(p).abs() + 0.05 * lumps.at(p) } else { d });
    // mouth: a gape round the boot, open at the front and sides
    let gp = [-1.0, 1.0].into_iter().map(|sx| k.p(v(sx * 2.5, -0.6, -1.0))).collect::<Vec<_>>();
    for (a, b, r) in [
        (k.p(v(0.0, -0.8, -1.0)), k.p(v(0.0, -5.4, -1.05)), 0.62),
        (gp[0], k.p(v(-1.1, -4.6, -1.05)), 0.5),
        (gp[1], k.p(v(1.1, -4.6, -1.05)), 0.5),
    ] {
        f.sub(Cone(a, b, r * 0.8, r), 0.12);
    }
    f.sub(k.ell(v(0.0, -2.6, -1.0), v(2.6, 2.4, 0.55), M3::ID), 0.12);
    for sx in [-1.0, 1.0] {
        // peg teeth, upper and lower
        for i in 0..5 {
            let a = 0.35 + 0.31 * i as f64;
            let (x, y) = (sx * 2.0 * (a * 0.9).cos(), -1.6 - 2.45 * (a * 0.98).sin());
            f.add(k.cone(v(x, y, -0.35), v(x * 0.98, y, -0.98), fp(0.32, 0.5), fp(0.24, 0.46)), 0.05);
            if i % 2 == 0 {
                f.add(k.cone(v(x * 0.93, y + 0.35, -1.7), v(x * 0.93, y + 0.35, -1.05), fp(0.32, 0.5), fp(0.24, 0.46)), 0.05);
            }
        }
        // eyes: large, round and wide open under a plated brow
        f.sub(k.ell(v(sx * 2.05, -1.1, 1.05), v(0.85, 1.05, 1.0), M3::ID), 0.12);
        f.add(k.sphere(v(sx * 1.6, -1.1, 1.05), 0.98), 0.02);
        f.sub(k.sphere(v(sx * 2.48, -1.5, 1.15), 0.3), 0.03);
        f.add(
            cord(
                &[v(sx * 1.0, -2.0, 1.75), v(sx * 1.75, -1.55, 2.1), v(sx * 2.3, -0.5, 1.95), v(sx * 2.55, 0.5, 1.3)]
                    .into_iter()
                    .map(|q| k.p(q))
                    .collect::<Vec<_>>(),
                &[0.3, 0.42, 0.42, 0.3],
            ),
            0.12,
        );
        f.add(
            cord(
                &[v(sx * 1.4, -2.2, 0.45), v(sx * 2.15, -1.2, 0.1), v(sx * 2.6, -0.1, 0.45)]
                    .into_iter()
                    .map(|q| k.p(q))
                    .collect::<Vec<_>>(),
                &[0.28, 0.3, 0.28],
            ),
            0.15,
        );
        // nostril slit
        f.sub(k.ell(v(sx * 0.62, -4.15, 0.95), v(0.18, 0.5, 0.26), rot(-35.0, 0.0, sx * 25.0)), 0.05);
    }
    // plates
    let plate = |f: &mut Field, p: V3, n: V3, back: V3, w: f64, l: f64, rad: f64, lift: f64| {
        let n = n.unit();
        let a = (back - n * back.dot(n)).unit();
        let (a, n) = ((a * lift.cos() + n * lift.sin()).unit(), (n * lift.cos() - a * lift.sin()).unit());
        f.add(Plate { c: p + n * fp(0.1, 0.14) + a * l * 0.15, b: M3([a.cross(n), a, n]), w, l, t: fp(0.3, 0.42), rad }, 0.06);
    };
    // bands from the nape to the croup
    for t in linspace(0.9, 0.09, 10) {
        let Station { t: along, r, .. } = body.station(t);
        for j in (-4..=4).map(f64::from) {
            let ang = j * 27.0;
            let sx = if ang >= 0.0 { 1.0 } else { -1.0 };
            let (p, q) = (body.surf(t, ang.abs(), sx, 0.0), body.surf(t, ang.abs(), sx, 0.5));
            if ang.abs() > 100.0 {
                continue;
            }
            plate(&mut f, p, q - p, -along, 0.86 * (r[0] / 3.8) + 0.14, 1.0, 2.6, 0.2 + rng.uniform(-0.03, 0.05));
        }
    }
    // tail
    for t in linspace(0.12, 0.72, 4) {
        let q = tail.station(t);
        for a in [-1.3f64, -0.45, 0.45, 1.3] {
            let n = q.u * a.cos() + q.s * a.sin();
            plate(&mut f, q.c + n * q.r[0], n, q.t, 0.62 * (q.r[0] / 1.2) + 0.2, 0.75, 1.0, 0.2);
        }
    }
    // skull and snout
    for (x, y, z, w, l) in [
        (0.0, 2.9, 2.35, 1.1, 0.95),
        (-1.6, 2.6, 2.0, 0.95, 0.95),
        (1.6, 2.6, 2.0, 0.95, 0.95),
        (0.0, 1.3, 2.9, 1.15, 0.95),
        (-1.65, 1.1, 2.5, 0.95, 0.95),
        (1.65, 1.1, 2.5, 0.95, 0.95),
        (0.0, -0.4, 2.7, 1.05, 0.95),
        (0.0, -2.0, 2.0, 0.95, 0.9),
        (0.0, -3.3, 1.55, 0.8, 0.8),
    ] {
        let o = k.p(v(x * 0.4, y * 0.8, 0.0));
        if let Some(p) = f.surface_point(o, k.p(v(x, y, z)) - o, 4.5) {
            plate(&mut f, p, k.r * v(x * 0.45, y * 0.12, 1.0), k.r * v(0.0, 1.0, 0.0), w, l, 2.2, 0.16);
        }
    }
    // shoulder, thigh and shin plates
    for (legs, y) in [(fore, -0.6), (hind, 0.4)] {
        for (sx, [a, b, c, _], _) in legs {
            for j in (0..3).map(f64::from) {
                let o = a + (b - a) * (0.15 + 0.38 * j);
                let n = v(sx * 1.0, -0.1, 0.35).unit();
                if let Some(p) = f.surface_point(o, n, 4.0) {
                    plate(&mut f, p, n, b - a, 1.15 - 0.12 * j, 0.95, 1.8, 0.2);
                }
            }
            let (o, n) = (b + (c - b) * 0.6, v(sx * 0.5, y, 0.8).unit());
            if let Some(p) = f.surface_point(o, n, 3.0) {
                plate(&mut f, p, n, c - b, 0.85, 0.75, 1.3, 0.16);
            }
        }
    }
    // the crest: a low sail of joined, blunt spines behind the head
    let mut last: Option<(V3, V3)> = None;
    for (i, t) in linspace(0.84, 0.42, 8).enumerate() {
        let Station { t: tt, u: n, .. } = body.station(t);
        let p = body.surf(t, 0.0, 1.0, 0.0);
        let ht = 1.0 + 1.9 * (PI * (i as f64 + 0.8) / 8.6).sin();
        let top = p + n * ht - tt * ht * 0.45;
        f.add(Cone(p - n * 0.4, top, fp(0.46, 0.6), fp(0.34, 0.5)), 0.22);
        if let Some((pp, pt)) = last {
            f.add(Cone((p + pp) / 2.0 - n * 0.3, (p + pp) * 0.12 + (top + pt) * 0.38, fp(0.4, 0.55), fp(0.32, 0.5)), 0.3);
        }
        last = Some((p, top));
    }
    let head_top = k.p(v(0.0, 1.0, 3.0))[2] - hh;
    // the boot, gripped by its shaft
    let bb =
        Local { c: k.p(v(-2.3, -3.9, -1.2)), r: k.r * M3([v(0.0, 1.0, 0.0), UP, v(1.0, 0.0, 0.0)]) * rot(0.0, 6.0, 0.0), s: 1.0 };
    boot(cfg, &mut f, &bb);
    // ground: burrow mouth behind it, thrown soil, clods, a bone
    let n1 = Arc::new(Noise3::new(1.1, SEED + 5));
    let soil = {
        let n1 = n1.clone();
        move |p: V3| 0.28 * n1.at(p)
    };
    let mut g = Field::new(v(-r_b, -r_b, hh - 0.6), v(r_b, r_b, hh + 5.0), h);
    let bc = [-0.3, 7.6];
    for i in 0..22 {
        let a = 2.0 * PI * i as f64 / 22.0;
        let c = vv(bc[0] + 3.5 * a.cos(), bc[1] - 0.6 + 2.6 * a.sin(), 0.35);
        g.add(
            Displace(
                Ellipsoid(c, v(1.25, 0.95, 0.85 + if i % 3 == 0 { 0.35 } else { 0.0 }), rot(0.0, 0.0, a.to_degrees() + 90.0)),
                soil.clone(),
                0.3,
            ),
            0.4,
        );
    }
    // soil thrown out to both sides
    for _ in 0..30 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(4.5, 11.2));
        let (x, y) = (r * a.cos(), r * a.sin());
        let s = rng.uniform(0.35, 0.85);
        g.add(
            Displace(
                Cuboid(
                    vv(x, y, 0.25),
                    v(s * 1.1, s, s * 0.75),
                    0.15 * s,
                    rot(rng.uniform(-35.0, 35.0), rng.uniform(-35.0, 35.0), rng.uniform(0.0, 180.0)),
                ),
                soil.clone(),
                0.3,
            ),
            0.12,
        );
    }
    g.sub(Ellipsoid(vv(bc[0], bc[1] - 0.5, 0.9), v(2.5, 1.7, 1.45), M3::ID), 0.3);
    g.apply_ops(&bone(cfg, vv(6.8, -1.6, 0.5), vv(9.4, 1.4, 0.7), 0.42, 0.7));
    f.map(|p, d| {
        let d = if p[2] < hh + 5.0 + h { d.min(g.sample(p)) } else { d };
        let rim = p[0].hypot(p[1]) - if p[2] < hh + 0.4 { r_top - 0.2 } else { r_b - 0.1 };
        d.max(hh - 0.55 - p[2]).max(rim) - fp(0.02, 0.05)
    });
    f.fill_voids();
    let base = textured_base(dd, Style::Earth, SEED, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..largest(base.union(&f.to_solid()?)).into() })
}
