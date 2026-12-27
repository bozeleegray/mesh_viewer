//! Medjed, Medium, 25 mm base: the obscure god of the Egyptian Book of the Dead (spell 17) "who shoots
//! with his eyes, yet is unseen". As the papyri draw him, he is a shroud with two great eyes, a knotted belt
//! below them and two human feet showing under the hem. His gaze has just struck the temple floor.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::human::bare_foot_ops;
use crate::kits::limbs::limb;
use crate::noise::Noise3;
use crate::sdf::{smax, Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const RD: f64 = 5.0; // dome radius
const ZC: f64 = 11.4; // dome center height above the base top
const HZ: f64 = 6.9; // dome half height
const ZB: f64 = 8.3; // belt height
const HEM: f64 = 2.9; // mean hem height

/// Azimuth: 0 at the front, positive toward its left.
fn az(x: f64, y: f64) -> f64 {
    x.atan2(-y)
}

/// Smooth body radius below the dome centre: drawn in at the belt, flaring to the hem.
fn core(z: f64) -> f64 {
    let skirt = 4.75 + 1.75 * ((ZB - z) / (ZB - HEM)).clamp(0.0, 1.2).powf(0.8);
    let chest = RD - 0.35 * ((ZC - z) / (ZC - ZB)).clamp(0.0, 1.0).powi(2);
    let w = (z - ZB + 0.5).clamp(0.0, 1.0);
    skirt * (1.0 - w) + chest * w
}

/// Outward relief of the cloth at azimuth a and height z.
fn folds(a: f64, z: f64, rad: f64) -> f64 {
    let aw = a + 0.13 * (3.0 * a + 1.0).sin() + 0.07 * (5.0 * a + 0.4 * z).sin();
    let low = ((ZB - z) / 2.4).clamp(0.0, 1.0);
    let ridge = (0.5 + 0.5 * (15.0 * aw + 0.18 * z).cos()).powf(1.5);
    let ridge2 = (0.5 + 0.5 * (8.0 * aw + 2.0).cos()).powi(2);
    let skirt = low * (0.62 * ridge + 0.32 * ridge2 - 0.3);
    // the face is kept clear
    let back = ((a.abs() - 0.95) / 0.9).clamp(0.0, 1.0);
    let hang = (0.5 + 0.5 * (11.0 * aw + 0.5 * (0.5 * z).sin()).cos()).powf(1.8);
    let rise = ((z - ZB) / 1.2).clamp(0.0, 1.0) * ((rad - 0.7) / 2.8).clamp(0.0, 1.0).powf(1.5);
    let up = rise * back * (0.62 * hang - 0.16);
    // small gathers above the belt
    let gather = 0.16 * (30.0 * a).cos() * (-((z - ZB - 0.9) / 0.7).powi(2)).exp();
    skirt + up + gather
}

/// The cloth over the figure, falling in folds to a wavy hem.
fn shroud(cfg: &Cfg, h: f64) -> impl Prim {
    let hem_r = cfg.pick(0.16, 0.2);
    let cloth = move |p: V3| {
        let z = p[2] - h;
        let (a, r) = (az(p[0], p[1]), p[0].hypot(p[1]));
        let body = if z > ZC {
            let k0 = (r / RD).hypot((z - ZC) / HZ) + 1e-6;
            let k1 = (r / RD.powi(2)).hypot((z - ZC) / HZ.powi(2)) + 1e-6;
            k0 * (k0 - 1.0) / k1
        } else {
            r - core(z)
        };
        let d = body - folds(a, z, r);
        let hem = HEM + 0.35 * (2.0 * a + 0.6).sin() + 0.16 * (7.0 * a).sin();
        // rolled, woven border
        let border = hem_r * (1.6 - ((z - hem - 0.8) / 0.55).abs()).clamp(0.0, 1.0);
        smax((d - border) * 0.75, hem - z, 0.35)
    };
    Func(cloth, v(-8.2, -8.2, h + 1.6), v(8.2, 8.2, h + ZC + HZ + 1.6))
}

/// Point on the shroud at azimuth a and height z (above the base top), and the outward normal.
fn surf(a: f64, z: f64) -> (V3, V3) {
    let d = v(a.sin(), -a.cos(), 0.0);
    if z <= ZC {
        return (d * (core(z) + folds(a, z, 99.0)) + UP * z, d);
    }
    let q = (z - ZC) / HZ;
    let r = RD * (1.0 - q * q).max(0.0).sqrt();
    (d * r + UP * z, (d * r / RD.powi(2) + UP * ((z - ZC) / HZ.powi(2))).unit())
}

/// One great painted eye: lids, bulging eyeball, drilled pupil, brow and wedjat marks. Local axes: out (away
/// from the nose), n (outward), up.
fn eye(cfg: &Cfg, f: &mut Field, sx: f64, h: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    // a point of the shroud's surface u outward and v up from the middle of the eye
    let on = |x: f64, y: f64, lift: f64| {
        let (p, n) = surf(sx * (0.45 + x / RD), 13.0 + y);
        p + UP * h + n * lift
    };
    let (c, n) = (on(0.0, 0.0, 0.0), surf(sx * 0.45, 13.0).1);
    let out = UP.cross(n).unit() * sx;
    let m = M3([out, n, n.cross(out) * sx]);
    // eyeball
    f.add(Ellipsoid(c - n * 0.25, v(1.75, 0.95, 1.15), m), 0.15);
    // iris
    f.add(Ellipsoid(c + n * 0.55, v(0.85, 0.3, 0.85), m), 0.05);
    // drilled pupil
    f.sub(Ellipsoid(c + n * 0.95, v(0.4, 0.55, 0.4), m), 0.04);
    let r = rf(fp(0.33, 0.5));
    let upper = [on(-1.95, -0.35, 0.1), on(-1.2, 0.75, 0.42), on(0.0, 1.25, 0.5), on(1.2, 0.8, 0.42), on(2.0, 0.0, 0.15)];
    let lower = [on(-1.95, -0.35, 0.1), on(-1.0, -0.95, 0.35), on(0.1, -1.15, 0.4), on(1.2, -0.75, 0.3), on(2.0, 0.0, 0.15)];
    f.add(limb(&upper, &[r, r * 1.25, r * 1.35, r * 1.2, r], 6), 0.08);
    f.add(limb(&lower, &[r, r, r, r, r], 6), 0.08);
    // cosmetic line
    f.add(limb(&[on(2.0, 0.0, 0.1), on(2.8, 0.05, 0.08), on(3.7, 0.2, 0.05)], &[r, r * 0.95, r * 0.8], 6), 0.06);
    // brow
    f.add(
        limb(
            &[on(-2.0, 1.45, 0.05), on(-0.8, 2.2, 0.1), on(0.8, 2.25, 0.1), on(2.3, 1.55, 0.05), on(3.3, 1.35, 0.0)],
            &[r * 0.9, r * 1.25, r * 1.25, r, r * 0.8],
            6,
        ),
        0.1,
    );
    // the tear
    f.add(limb(&[on(-0.35, -1.1, 0.1), on(-0.45, -1.9, 0.08), on(-0.3, -2.75, 0.02)], &[r * 1.1, r, r * 0.8], 6), 0.06);
    let curl = [
        on(0.5, -1.05, 0.1),
        on(1.2, -1.9, 0.08),
        on(2.2, -2.4, 0.06),
        on(2.95, -2.05, 0.06),
        on(2.75, -1.4, 0.06),
        on(2.2, -1.55, 0.06),
    ];
    // the curl
    f.add(limb(&curl, &[r, r * 0.95, r * 0.9, r * 0.9, r * 0.85, r * 0.95], 6), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1717;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.5), cfg.vox(0.08));
    f.add(shroud(cfg, h), 0.0);
    // hollow under the hem
    f.sub(Ellipsoid(v(0.0, 0.0, h + HEM - 1.0), v(4.6, 4.6, 2.2), M3::ID), 0.4);

    // feet
    for (sx, y) in [(-1.0, 1.0), (1.0, -1.7)] {
        let an = v(sx * 1.75, y, h + 1.35);
        f.add(Cone(an, v(sx * 1.7, y * 0.6, h + HEM + 2.4), 0.85, 1.15), 0.35);
        let (fb, fd) = bare_foot_ops(cfg, an, v(sx * 0.14, -1.0, 0.0), h - 0.05, 1.2, 1.0);
        f.apply_ops(&fb);
        f.apply_each(&fd);
    }

    // belt: a twisted cord

    let rr = linspace(0.0, TAU, 97).map(|a| surf(a, ZB).0).map(|p| p[0].hypot(p[1])).sum::<f64>() / 97.0 + 0.15;
    for ph in [0.0, PI] {
        let mut pts = Vec::new();
        for a in linspace(0.0, TAU, 145) {
            let w = 22.0 * a + ph;
            let r = rr + 0.24 * w.cos();
            pts.push(v(a.sin() * r, -a.cos() * r, h + ZB + 0.24 * w.sin()));
        }
        for i in (0..144).step_by(12) {
            f.add(limb(&pts[i..i + 13], &[rf(fp(0.36, 0.5)); 13], 1), 0.03);
        }
    }
    let kc = v(0.0, -rr - 0.35, h + ZB);
    f.add(Ellipsoid(kc, v(0.85, 0.65, 0.75), M3::ID), 0.1);
    for sx in [-1.0, 1.0] {
        let bow = [
            kc,
            kc + v(sx * 0.9, -0.15, 0.65),
            kc + v(sx * 1.75, 0.15, 0.35),
            kc + v(sx * 1.6, 0.15, -0.35),
            kc + v(sx * 0.4, 0.0, -0.15),
        ];
        f.add(limb(&bow, &[0.4, 0.42, 0.42, 0.4, 0.4], 6), 0.06);
        let e = kc + v(sx * 1.05, -1.15, -3.3);
        f.add(limb(&[kc, kc + v(sx * 0.45, -0.35, -1.4), e], &[0.42, 0.42, 0.42], 6), 0.12);
        f.add(Ring(e, UP, 0.32, rf(0.24)), 0.04);
        // tassel
        f.add(Cone(e, e + v(sx * 0.05, -0.1, -0.95), 0.45, 0.62), 0.05);
    }
    for sx in [-1.0, 1.0] {
        eye(cfg, &mut f, sx, h);
    }
    f.floor(h - 0.6);

    let m = largest(f.to_solid()?);

    // where the gaze struck: crater, cracks, flames; the burst jar
    let mut g = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, -3.0, h + 5.6), cfg.vox(0.08));
    let rock = Noise3::new(0.9, SEED);
    let cc = v(-3.9, -7.6, h);
    let crater = |p: V3| {
        let (x, y) = (p[0] - cc[0], p[1] - cc[1]);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let rim = 1.75 + 0.22 * (5.0 * a).sin() + 0.15 * (9.0 * a + 1.0).sin();
        let top = h + 0.15 + 0.75 * (-((r - rim) / 0.55).powi(2)).exp() + 0.12 * rock.at(p);
        let top = top - 0.35 * (1.0 - (3.5 * a + 0.8).sin().abs() / 0.18).clamp(0.0, 1.0) * (r / 1.5 - 0.6).clamp(0.0, 1.0);
        smax((p[2] - top) * 0.7, r - 3.0 - 0.3 * (4.0 * a).sin(), 0.3)
    };

    g.add(Func(&crater, cc - v(3.6, 3.6, 0.7), cc + v(3.6, 3.6, 1.6)), 0.0);
    for (dx, dy, ht, w, lean) in
        [(0.0, 0.2, 4.6, 1.15, 0.7), (0.9, -0.3, 3.0, 0.85, -0.6), (-0.9, -0.2, 3.4, 0.9, 0.6), (0.1, -0.95, 2.2, 0.7, -0.5)]
    {
        let b = cc + v(dx, dy, 0.1);
        g.add(
            limb(
                &[b, b + v(lean * 0.8, 0.0, ht * 0.35), b + v(-lean * 0.5, 0.0, ht * 0.7), b + v(lean * 0.6, 0.0, ht)],
                &[w, w * 0.8, w * 0.45, rf(fp(0.3, 0.5))],
                6,
            ),
            0.25,
        );
    }
    // the jar on its side, its belly burst
    let jc = v(5.2, -6.9, h + 1.35);
    let ax = v(0.75, 0.62, 0.12).unit();
    g.add(Ellipsoid(jc, v(2.05, 1.65, 1.65), M3([ax, UP.cross(ax).unit(), ax.cross(UP.cross(ax).unit())])), 0.0);
    let nk = jc + ax * 1.7;
    g.add(Cone(nk, nk + ax * 0.75, 0.8, 0.75), 0.2);
    g.add(Ring(nk + ax * 0.8, ax.unit(), 0.72, fp(0.32, 0.5)), 0.06);
    // the hole
    g.sub(Ellipsoid(jc + v(-0.75, -0.4, 1.0), v(1.05, 0.95, 1.1), M3::ID), 0.1);
    // moulded band
    g.add(Ring(jc + ax * 0.95, ax.unit(), 1.42, rf(0.2)), 0.05);
    // spilt oil
    g.add(Ellipsoid(v(2.7, -8.0, h + 0.1), v(2.1, 1.1, 0.34), M3::ID), 0.3);
    g.add(Ellipsoid(v(1.4, -8.8, h + 0.1), v(1.2, 0.8, 0.3), M3::ID), 0.4);
    for (x, y, rz, tl) in [(3.0, -6.1, 20.0, 18.0), (1.2, -7.2, 80.0, -14.0), (3.2, -9.1, -35.0, 12.0), (0.4, -9.9, 10.0, -10.0)]
    {
        // shards
        g.add(Cuboid(v(x, y, h + 0.45), v(0.62, 0.5, fp(0.3, 0.5)), 0.12, rot(tl, 10.0, rz)), 0.05);
    }
    g.floor(h - 0.6);
    g.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, g.to_solid()?, m]), &[("head_top", ZC + HZ)])
}
