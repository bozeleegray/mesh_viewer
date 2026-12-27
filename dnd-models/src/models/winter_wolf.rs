//! Winter Wolf, Large, 50 mm base: a huge, shaggy, frost-white wolf of the frozen north stalking over a
//! snowfield, its breath a billowing cone of freezing mist pouring from its jaws and spreading over the snow,
//! icicles hanging thick from its ruff, jaw and belly, its eyes glowing ice, the snow around it crusted with
//! jagged ice and the bones of an earlier kill.
//!
//! Body: the Wolf (`wolf.build(body_only=True)`: its torso, legs, paws, tail, head, ears and its full
//! directional lock fur), with a longer, shaggier winter coat and a bigger ruff and mane (its `coat` and
//! `ruff` multipliers), built in the 25 mm frame and scaled x1.9 onto the 50 mm base, like the Androsphinx.
//! Eyes: the sockets deepened into the skull, with a bead of glowing ice set in each. The upper fangs are
//! enlarged. Frost: large icicles hanging off the ruff, bib, jaw and belly fur, with frost clumping the fur
//! tips. The freezing breath is a billowing cone of mist (a `Func` cone flaring as it falls, churned by noise,
//! wound with soft swirls and studded with frost crystals) pouring from the jaws onto the snow, where it
//! pools and throws out frost spears.
//!
//! Base: a layer of wind-crusted snow over the base, trodden with paw prints, with soft drifts, jagged ice
//! shards, frozen ribs and the skull of a kill.
//!
//! Engraved HP 75 (SRD 5.1 Winter Wolf).
//!
//! Conventions: millimetres, Z up, the wolf faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::bones::{bone, plain_skull, rib};
use crate::kits::common::largest;
use crate::kits::wolf;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Func, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1075;
/// The Wolf is built on a 25 mm base and scaled.
const SCALE: f64 = 1.9;
/// Radii of the cone of breath at the jaws and on the snow.
const BREATH: (f64, f64) = (1.0, 5.2);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let (_, h25, _) = base_dims(25.0);
    let mut rng = Rng::new(SEED);
    let rf = |r| cfg.r_feature(r);
    // shaggy winter coat, big mane
    let (body, top) = wolf::figure(cfg, 21, cfg.pick(1.45, 1.3), 1.3)?;
    let body = body.scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h - SCALE * h25);
    let s = wolf::skeleton(h25);
    let w = |p: V3| v(p[0] * SCALE, p[1] * SCALE, (p[2] - h25) * SCALE + h); // 25 mm frame -> 50 mm
                                                                             // a point of the Wolf's head, with the stretch of its muzzle
    let hp = |x: f64, y: f64, z: f64| w(s.head + s.head_r * v(x, y + 0.16 * (y + 1.5).min(0.0), z));
    let g = h25 + 0.15;
    // eye sockets, deepened into the skull
    let sockets = [-1.0, 1.0].map(|sx| add(Sphere(hp(sx * 0.3, -1.05, 0.32), 0.62), 0.0));
    let body = body.difference(&Field::from_ops(&sockets, cfg.vox(0.1), 0.4).to_solid()?);

    // the freezing breath: a billowing cone of mist pouring from the jaws, spreading across the snow where it lands
    let mouth = hp(0.0, -4.3, -1.25);
    let land = v(mouth[0] + 2.0, mouth[1] + 7.5, h + 0.4); // falling back under the jaws, clear of the rim
    let l = (land - mouth).len();
    let ax = (land - mouth) * (1.0 / l);
    let (r0, r1) = BREATH;
    let radius = move |u: f64| r0 + (r1 - r0) * u.powf(1.4); // billowing out as it falls
    let cone = move |p: V3| {
        let d = p - mouth;
        let t = d.dot(ax);
        let rad = (d.dot(d) - t * t).max(0.0).sqrt();
        ((rad - radius((t / l).clamp(0.0, 1.0))) * 0.95).max((-t - 0.6).max(t - l - 0.6))
    };
    let lo = mouth.min(land) - V3::splat(r1 + 1.5);
    let hi = mouth.max(land) + V3::splat(r1 + 1.5);
    let grow = V3::splat(2.5);
    let mut frost =
        Field::new((lo - grow).max(v(-r_top, -r_top, h - 0.7)), (hi + grow).min(v(r_top, r_top, h + 60.0)), cfg.vox(0.14));
    frost.apply_ops(&[
        add(Func(cone, lo, hi), 0.0),
        add(Ellipsoid(land + v(0.0, 0.0, 0.2), v(6.5, 5.5, 1.3), M3::ID), 1.4), // the mist pooling across the snow
    ]);
    let (nb, nb2) = (Noise3::new(2.6, SEED + 4), Noise3::new(1.1, SEED + 5));
    frost.map(|p, d| if d.abs() < 0.9 { d + 0.55 * nb.at(p) + 0.2 * nb2.at(p) } else { d }); // billows
    let sd = ax.cross(UP).unit();
    let su = ax.cross(sd);
    // swirls winding down round the cone
    for ph in [0.0, 2.1, 4.2] {
        let pts: Vec<V3> = linspace(0.05, 0.95, 16)
            .map(|u| {
                let a = ph + 2.0 * PI * 1.3 * u;
                mouth + ax * l * u + (sd * a.cos() + su * a.sin()) * radius(u) * 0.92
            })
            .collect();
        for q in pts.windows(2) {
            frost.add(Cone(q[0], q[1], 0.55, 0.55), 0.45);
        }
    }
    let mut crng = Rng::new(SEED + 6);
    // frost crystals: hexagonal spikes standing out of the mist
    for _ in 0..16 {
        let u = crng.uniform(0.15, 1.0);
        let a = crng.uniform(0.0, 2.0 * PI);
        let dv = sd * a.cos() + su * a.sin();
        let q = mouth + ax * l * u + dv * radius(u) * 0.9;
        let out = (dv + crng.normal3(0.0, 1.0) * 0.3).unit();
        frost.add(Cone(q, q + out * crng.uniform(1.2, 2.2), 0.5, rf(0.34)), 0.06);
    }
    // radial frost spears spreading over the snow from the landing pool
    for j in (0..12).map(f64::from) {
        let a = 2.0 * PI * j / 12.0 + crng.uniform(-0.15, 0.15);
        let q = land + v(5.0 * a.cos(), 4.2 * a.sin(), -0.2);
        frost.add(Cone(q, q + v(1.8 * a.cos(), 1.6 * a.sin(), 0.9), cfg.pick(0.55, 0.7), rf(0.34)), 0.1);
    }
    // icicles off the ruff, the bib, the belly fur and the jaw, with frost clumping the fur tips they hang from
    let mut anchors: Vec<V3> = Vec::new();
    let mut hang = |x: f64, y: f64, z: f64| anchors.push(w(v(x, y, g + z)));
    for (x, y, z) in [
        (-1.6, -4.6, 12.6),
        (1.6, -4.6, 12.6),
        (0.0, -5.2, 11.0),
        (0.6, -5.0, 11.6),
        (-0.6, -5.0, 11.6),
        (-1.4, -3.2, 13.0),
        (1.4, -3.2, 13.0),
        (-2.2, -4.0, 12.0),
        (2.2, -4.0, 12.0),
    ] {
        hang(x, y, z);
    }
    for sx in [-1.0, 1.0] {
        for y in [-2.2, -0.6, 1.0] {
            hang(sx * 0.7, y, 8.4);
        }
    }
    anchors.extend([-1.0, 1.0].map(|sx| hp(sx * 0.7, -2.6, -1.9)));
    for a in anchors {
        for _ in 0..4 {
            let q = a + v(crng.uniform(-1.0, 1.0), crng.uniform(-0.8, 0.8), crng.uniform(-1.0, -0.2));
            let len = crng.uniform(2.4, 4.4);
            frost.add(Sphere(q + v(0.0, 0.0, 0.9), 0.85), 0.2);
            frost.add(Cone(q + v(0.0, 0.0, 1.0), q - v(0.0, 0.0, len), 0.95, rf(0.36)), 0.12);
        }
    }
    // a bulging bead of ice in each eye, and the enlarged upper fangs
    for sx in [-1.0, 1.0] {
        frost.add(Sphere(hp(sx * 0.3, -1.12, 0.32), 0.46), 0.04);
        frost.add(Cone(hp(sx * 0.45, -4.1, -0.85), hp(sx * 0.42, -4.3, -2.1), 0.55, rf(0.32)), 0.06);
    }
    frost.map(|p, d| d.max(h - 0.3 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4)));

    // a layer of snow over the whole base, tapering into the rim, with drifts
    let snow = move |p: V3| p[2] - (h - 0.2 + 0.75 * ((r_top - 1.0 - p[0].hypot(p[1])) / 2.0).clamp(0.0, 1.0));
    let mut gops = vec![add(Func(snow, v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 1.2)), 0.0)];
    for (x, y, r) in [(-14.0, 10.0, 4.6), (15.0, 12.0, 4.0), (16.0, -10.0, 3.4), (-15.0, -12.0, 3.6)] {
        gops.push(add(Ellipsoid(v(x, y, h - 0.6), v(r * 1.4, r, 1.8), M3::ID), 0.8));
    }
    // jagged ice shards
    for _ in 0..4 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(12.0, 20.0));
        let c = v(r * a.cos(), r * a.sin(), h - 0.4);
        for _ in 0..3 {
            let d = v(rng.normal(0.0, 1.0) * 0.5, rng.normal(0.0, 1.0) * 0.5, 1.0).unit();
            let len = rng.uniform(2.4, 4.4);
            gops.push(add(Cone(c, c + d * len * 0.7, 0.9, 0.75), 0.1));
            gops.push(add(Cone(c + d * len * 0.7, c + d * len, 0.75, rf(0.34)), 0.05));
        }
    }
    // the bones of a kill
    for j in (0..4).map(f64::from) {
        let c = v(-12.0, 16.0, h + 0.2) + rot(0.0, 0.0, 20.0) * v(1.3 * j, 0.0, -1.4);
        gops.extend(rib(cfg, c, rot(90.0, 0.0, 20.0), 2.8, 0.2, 2.9, 0.5));
    }
    gops.extend(plain_skull(cfg, v(-18.0, 4.0, h + 1.4), rot(-10.0, 0.0, 60.0), 1.3, None));
    gops.extend(bone(cfg, v(6.0, 18.0, h + 0.5), v(11.0, 15.0, h + 0.5), 0.6, 1.0));
    // the wolf's paw prints: heel pad and four toes
    for (x, y, yaw) in [(5.5, 14.0, 10.0), (2.6, 17.5, 8.0), (6.8, 19.5, 12.0), (-6.0, 13.0, -5.0), (-8.2, 17.0, -8.0)] {
        let m = rot(0.0, 0.0, yaw);
        let c = v(x, y, h + 0.6);
        gops.push(sub(Ellipsoid(c, v(0.95, 1.15, 0.5), m), 0.1));
        for k in (0..4).map(f64::from) {
            let a = (-54.0 + 36.0 * k).to_radians();
            let toe = c + m * v(1.45 * a.sin(), -1.4 - 0.4 * a.cos(), 0.0);
            gops.push(sub(Ellipsoid(toe, v(0.42, 0.5, 0.45), m), 0.06));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    let ncr = Noise3::new(0.9, SEED + 10);
    ground.map(|p, d| {
        // wind crust: a fine rippled, pitted frost texture over the snow
        let d = if d.abs() < 0.4 {
            d + 0.08 * ncr.at(p) + 0.05 * (1.6 * p[0] + 0.7 * p[1] + 2.0 * ncr.at(v(p[0] * 0.3, p[1] * 0.3, p[2]))).sin()
        } else {
            d
        };
        d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4))
    });
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?; // under the snow
    let all = Manifold::batch_union(&[base, ground.to_solid()?, body, frost.to_solid()?]);
    // without the crumbs of frost that touch neither the wolf nor the ground
    Ok(Built { info: vec![("head_top", top.unwrap_or(0.0) * SCALE)], ..largest(all).into() })
}
