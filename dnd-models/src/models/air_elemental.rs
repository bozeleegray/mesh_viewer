//! Air Elemental (new monster, #661), Large, 50 mm base. A living whirlwind: a funnel of wind that
//! rises from a skirt of whirling dust, narrow at the ground and widening upward, leaning a little
//! forward and to its left. Seven wind bands spiral up its surface, twisting faster near the ground.
//! The open crown is hollowed into the calm eye of the storm. A face shows in the front of the funnel:
//! deep-set eye hollows under a heavy brow of wind and a wide howling mouth, with the bands parting
//! round it. Two gust arms curl out of the upper funnel, one reaching forward to its right, one
//! sweeping back to its left, each ending in a tight curl. Debris caught in the wind: pebbles, leaves
//! and a snapped branch carried round in the bands. Base: rocky ground with spiral dust ridges and
//! pebbles. Engraved HP 90 (SRD 5.1 Air Elemental).
//!
//! Detail pass (#61, Personal#679), as in the Python original: the sculpted face, the gust arms as flat
//! sheets of wind that fray into streaks, the spiralling crown lip, the shield and cart-wheel debris.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::elemental::{Vortex, ribbon_ease, ribbon_ops, rock, tube_ops};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, add, rod};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 61;
/// Height of the funnel above the ground plane (mm).
const TOP: f64 = 40.0;

/// An angle difference wrapped to [-pi, pi), as `np.angle(np.exp(1j * d))`.
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (rs, h, _) = base_dims(DIAM);
    let hs = cfg.vox(0.145); // (0.14 sat at 891k triangles, near the 900k cap)
    let g = h + 0.1;
    let z1 = g + TOP;

    // The closures capture only numbers, so they are Copy and can be handed to the funnel and kept here.
    let axis = move |zz: f64| {
        let t = ((zz - g) / TOP).clamp(0.0, 1.0);
        (1.6 * t * t, -1.4 * t * t) // lean forward and to its left
    };
    let radius = move |zz: f64| {
        let t = ((zz - g) / TOP).clamp(0.0, 1.0);
        2.6 + 10.2 * t.powf(1.55) + 4.2 * (-(zz - g) / 1.6).exp() // dust skirt at the foot
    };

    let (face_th, face_z) = (-PI / 2.0, g + 31.5);
    let amp_fn = move |th: f64, zz: f64| {
        // bands part round the face: flute depth fades out in a patch on the front
        let dth = wrap(th - face_th);
        let m = (-(dth / 0.7).powi(2) - ((zz - face_z) / 6.0).powi(2)).exp();
        let t = ((zz - g) / TOP).clamp(0.0, 1.0);
        (0.07 + 0.06 * t) * (1.0 - m)
    };
    let nz = Noise3::new(2.2, SEED);
    // streaky along the height
    let noise = move |p: V3| nz.at(v(p[0], p[1], p[2] * 0.45));
    let vort = Vortex {
        z: (g - 0.8, z1),
        radius,
        axis,
        lobes: 7.0,
        amp: amp_fn,
        twist: 0.16,
        noise,
        namp: 0.25,
        rmax: 15.5,
        lip: 0.6,
    };
    let mut ops = vec![add(vort, 0.0)];

    // rounded rim of the crown, closed under a spiralling, overhanging lip
    let (cx, cy) = axis(z1);
    let rtop = radius(z1);
    ops.push(add(Ellipsoid(v(cx, cy, z1 - 0.9), v(rtop - 0.6, rtop - 0.6, 1.3), M3::ID), 0.8));
    let mut lip: Vec<V3> = linspace(0.0, 1.0, 15)
        .map(|t| {
            let a = -0.6 + 2.15 * PI * t;
            let r = rtop - 0.3 + 1.6 * t;
            v(cx + r * a.cos(), cy + r * a.sin(), z1 - 1.6 + 2.2 * t)
        })
        .collect();
    let a = -0.6 + 2.15 * PI;
    let lip_end = lip[lip.len() - 1];
    let out = v(a.cos(), a.sin(), 0.0);
    let tang = v(-a.sin(), a.cos(), 0.0);
    lip.push(lip_end + tang * 1.8 + out * 1.4 + v(0.0, 0.0, 1.4));
    lip.push(lip_end + tang * 2.4 + out * 3.0 + v(0.0, 0.0, 3.0));
    // flat, overhanging lip
    ops.extend(ribbon_ease(cfg, &lip, (2.2, 0.9), (0.95, 0.5), UP, 5, 0.7, 0.7));
    // streaks peeling off the rim
    for a in [0.9_f64, 3.4] {
        let p0 = v(cx + (rtop + 0.3) * a.cos(), cy + (rtop + 0.3) * a.sin(), z1 - 0.6);
        let o = v(a.cos(), a.sin(), 0.0);
        let tg = v(-a.sin(), a.cos(), 0.0);
        let pts = [
            p0,
            p0 + o * 1.4 + tg * 1.6 + v(0.0, 0.0, 0.3),
            p0 + o * 2.4 + tg * 3.0 + v(0.0, 0.0, 0.1),
            p0 + o * 2.6 + tg * 4.0 + v(0.0, 0.0, -0.8),
        ];
        ops.extend(ribbon_ops(cfg, &pts, (1.4, 0.6), (0.7, 0.5), UP, 5, 0.5));
    }

    // ---- gust arms: flat ribbons of wind curling out to tight curls, fraying into streaks
    let arm_r: [V3; 7] = [
        v(-8.0, -5.0, g + 27.0),
        v(-14.0, -9.0, g + 29.5),
        v(-18.5, -10.0, g + 33.0),
        v(-20.0, -7.0, g + 36.5),
        v(-18.0, -5.0, g + 37.5),
        v(-16.6, -6.6, g + 35.6),
        v(-17.6, -8.0, g + 34.6),
    ];
    let arm_l: [V3; 7] = [
        v(8.5, 2.0, g + 25.0),
        v(14.0, 5.0, g + 24.0),
        v(18.5, 7.0, g + 26.5),
        v(20.0, 4.0, g + 30.0),
        v(18.0, 1.6, g + 30.4),
        v(16.8, 3.2, g + 28.6),
        v(17.9, 4.6, g + 28.2),
    ];
    for (arm, w0) in [(arm_r, 3.4), (arm_l, 3.2)] {
        // thickness across the plane of the curl
        let nrm = (arm[2] - arm[0]).cross(UP).unit();
        // a flat sheet of wind (it read as a uniform tube), thinning toward the curl
        ops.extend(ribbon_ease(cfg, &arm, (w0 * 1.15, 0.9), (cfg.pick(0.62, 0.7), 0.4), nrm, 6, 0.9, 1.1));
        // the sheet frays into flat streaks that peel off its edges and trail below and behind it
        for (j, (dw, dz, ln)) in [(1.0, -1.6, 1.0), (-1.1, -1.2, 1.0), (0.2, -2.6, 1.2), (0.6, 1.8, 0.8), (-0.5, -0.4, 1.3)]
            .into_iter()
            .enumerate()
        {
            let base_i = 1 + j % 3;
            let a0 = arm[base_i] * 0.97;
            let a1 = arm[base_i + 1] + nrm * dw + v(0.0, 0.0, dz);
            let a2 = a0 + (a1 - a0) * (1.0 + 0.45 * ln) + nrm * (dw * 0.8) + v(0.0, 0.0, dz * 0.6);
            ops.extend(ribbon_ease(cfg, &[a0, a1, a2], (1.0, 0.45), (cfg.pick(0.38, 0.5), 0.34), nrm, 8, 0.5, 0.8));
        }
    }

    // ---- brow and cheeks of the face
    let rf = radius(face_z);
    let front = v(axis(face_z).0, axis(face_z).1 - rf, face_z);
    let mut f = Field::from_ops(&ops, hs, 2.0);
    // face offsets, scaled up
    let fs = |o: V3| front + o * 1.2;
    // a shallow face plate recessed into the wind
    f.sub(Ellipsoid(fs(v(0.0, -0.9, -0.4)), v(5.0, 1.8, 5.6), M3::ID), 1.0);
    // brow: a frowning ridge dipping to a notch over the nose; cheekbones below the eyes
    let brow = [
        fs(v(-5.0, 1.4, 2.2)),
        fs(v(-2.6, 0.1, 3.3)),
        fs(v(-0.3, -0.2, 2.2)),
        fs(v(0.3, -0.2, 2.2)),
        fs(v(2.6, 0.1, 3.3)),
        fs(v(5.0, 1.4, 2.2)),
    ];
    f.apply_each(&tube_ops(&brow, 1.15, 0.9, 5, 0.6, 1.0));
    for sx in [-1.0, 1.0] {
        let cheek = [fs(v(sx * 1.2, 0.2, -1.0)), fs(v(sx * 3.2, 0.3, -0.8)), fs(v(sx * 4.8, 1.2, 0.2))];
        f.apply_each(&tube_ops(&cheek, 0.8, 0.6, 5, 0.5, 1.0));
    }
    // nose ridge
    f.add(Cone(fs(v(0.0, 0.2, 2.0)), fs(v(0.0, -0.6, -0.6)), 0.7, 0.9), 0.5);
    // eye of the storm: hollow the crown into a bowl
    f.sub(Ellipsoid(v(cx, cy, z1 + 2.4), v(rtop - 2.0, rtop - 2.0, 5.4), M3::ID), 0.8);
    // face: eye hollows, mouth
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(fs(v(sx * 2.3, 0.6, 1.0)), v(1.35, 2.8, 1.05), rot(0.0, sx * 14.0, 0.0)), 0.3);
    }
    let mc = fs(v(0.0, 0.2, -3.6));
    // howling mouth
    f.sub(Ellipsoid(mc, v(2.4, 3.2, 2.2), M3::ID), 0.4);
    // rolled lips
    let ring: Vec<f64> = linspace(0.0, TAU, 17).collect();
    for w in ring.windows(2) {
        let q0 = mc + v(2.55 * w[0].cos(), -1.0, 2.35 * w[0].sin());
        let q1 = mc + v(2.55 * w[1].cos(), -1.0, 2.35 * w[1].sin());
        f.add(rod(q0, q1, cfg.pick(0.5, 0.6)), 0.3);
    }
    // breath streaming out of the mouth in two flat ribbons that sweep down round the body
    for sx in [-1.0, 1.0] {
        let r0 = mc + v(sx * 1.0, -0.6, -1.4);
        let pts = [
            r0,
            r0 + v(sx * 1.2, -1.8, -1.6),
            r0 + v(sx * 3.2, -1.6, -4.0),
            r0 + v(sx * 5.4, 0.4, -6.4),
        ];
        f.apply_each(&ribbon_ease(cfg, &pts, (1.5, 0.6), (0.7, 0.5), v(0.0, -1.0, 0.4).unit(), 5, 0.5, 0.9));
    }

    // ---- debris carried round in the bands: pebbles, leaves, a snapped branch
    let mut rng = Rng::new(SEED);
    for i in 0u64..9 {
        let zz = g + 6.0 + i as f64 * 3.6;
        let th = 2.4 * i as f64 + rng.uniform(-0.3, 0.3);
        if wrap(th - face_th).abs() < 0.7 && (zz - face_z).abs() < 6.0 {
            continue;
        }
        let ax = axis(zz);
        let rr = radius(zz);
        let p = v(ax.0 + rr * th.cos(), ax.1 + rr * th.sin(), zz);
        if i % 3 == 0 {
            // leaf: flat ellipsoid lying along the band
            let tang = v(-th.sin(), th.cos(), 0.35).unit();
            let r_band = rot(0.0, 0.0, tang[1].atan2(tang[0]).to_degrees());
            f.add(Ellipsoid(p, v(1.5, cfg.pick(0.5, 0.6), 0.9), r_band * rot(25.0, 0.0, 0.0)), 0.2);
        } else {
            f.add(rock(p, v(0.9, 0.8, 0.7), M3::ID, SEED + i, 0.2, 0.8), 0.2);
        }
    }
    let th = 1.0_f64;
    let zz = g + 18.0;
    let ax = axis(zz);
    let rr = radius(zz);
    let p0 = v(ax.0 + rr * th.cos(), ax.1 + rr * th.sin(), zz);
    let tang = v(-th.sin(), th.cos(), 0.3).unit();
    // branch
    f.add(Cone(p0 - tang * 3.5, p0 + tang * 3.5, cfg.r_haft(0.6), cfg.r_haft(0.5)), 0.2);
    f.add(rod(p0 + tang * 1.2, p0 + tang * 1.2 + (tang + v(0.0, 0.0, 1.2)).unit() * 2.0, cfg.r_haft(0.45)), 0.1);

    // a point on the funnel at angle th and height zz, lifted off it by `lift`, with its outward direction
    let on_funnel = |th: f64, zz: f64, lift: f64| {
        let ax = axis(zz);
        let rr = radius(zz) + lift;
        let o = v(th.cos(), th.sin(), 0.0);
        (v(ax.0, ax.1, zz) + o * rr, o)
    };
    // a round shield caught in the wind, tilted against the funnel's left back
    let (sc, so) = on_funnel(2.5, g + 22.0, 0.3);
    let up = (UP + so * 0.25).unit();
    let s_r = M3([up.cross(so), up, so]) * rot(0.0, 0.0, 20.0);
    f.add(Ellipsoid(sc, v(2.9, 2.9, cfg.pick(0.6, 0.7)), s_r), 0.35);
    // boss
    f.add(Sphere(sc + so * 0.5, 0.95), 0.2);
    // rim
    for a0 in linspace(0.0, TAU, 19).take(18) {
        let q0 = sc + (s_r.0[0] * a0.cos() + s_r.0[1] * a0.sin()) * 2.8 + so * 0.25;
        let q1 = sc + (s_r.0[0] * (a0 + 0.36).cos() + s_r.0[1] * (a0 + 0.36).sin()) * 2.8 + so * 0.25;
        f.add(rod(q0, q1, cfg.pick(0.4, 0.5)), 0.1);
    }
    // a broken cart-wheel fragment on the right back: part of the rim, the hub and three spokes
    let (wc, wo) = on_funnel(-2.2, g + 12.5, 0.6);
    let wu = UP.cross(wo).unit();
    let wv = (wo.cross(wu) + wu * 0.4).unit();
    let wu = wv.cross(wo).unit();
    let rim: Vec<V3> = linspace(-0.6, 2.9, 9).map(|a| wc + (wu * a.cos() + wv * a.sin()) * 3.3).collect();
    for seg in rim.windows(2) {
        f.add(rod(seg[0], seg[1], cfg.r_haft(0.6)), 0.15);
    }
    f.add(Sphere(wc + wo * 0.2, 1.0), 0.25);
    for a in [-0.3_f64, 1.15, 2.6] {
        f.add(rod(wc, wc + (wu * a.cos() + wv * a.sin()) * 3.2, cfg.r_haft(0.45)), 0.15);
    }
    f.floor(h - 0.6);
    // inside the footprint
    f.within(rs - 0.3);
    let m_body = f.to_solid()?;

    // ---- ground: spiral dust ridges round the foot and scattered pebbles
    let mut gops = Vec::new();
    for j in 0..3 {
        let a0 = j as f64 * TAU / 3.0;
        let pts: Vec<V3> = linspace(0.0, 1.0, 6)
            .map(|t| {
                let a = a0 + 2.6 * t;
                let r = 6.5 + 14.0 * t;
                v(r * a.cos(), r * a.sin(), h + 0.15 - 0.2 * t)
            })
            .collect();
        gops.extend(tube_ops(&pts, 1.1, 0.55, 6, 0.3, 1.0));
    }
    for (x, y, rx, ry, rz) in [
        (-15.0, 12.0, 2.4, 2.0, 1.5),
        (16.0, -10.0, 1.9, 1.6, 1.3),
        (13.0, 15.5, 1.3, 1.1, 0.9),
        (-18.0, -6.0, 1.2, 1.0, 0.8),
        (-6.0, -19.0, 1.0, 0.9, 0.7),
    ] {
        let seed = ((x * 7.0 + y) as i64).unsigned_abs() + 3;
        gops.push(add(rock(v(x, y, h - 0.3), v(rx, ry, rz), M3::ID, seed, 0.6, 1.5), 0.3));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(h - 0.7);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_body]), &[])
}
