//! Kuo-toa, Medium, 25 mm base: a fish-folk zealot with the god it has made. The god is a driftwood post with an
//! upturned cooking pot for a head, scallop shells for eyes and crab claws for arms; the kuo-toa lays a webbed hand on
//! its crown and keeps the other on a barbed bone spear. Candles, coins and a fish lie before the idol. Base: wet rock.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::kuo_toa::{self as kit, scallop, taper, Stance};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::flat;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1062;
/// Where the kuo-toa stands.
const BODY: V3 = v(-2.7, 0.9, 0.0);
/// Foot of the idol's post.
const IDOL: V3 = v(5.6, -0.9, 0.0);
/// Spear: butt and tip.
const SPEAR: (V3, V3) = (v(-8.6, -4.0, -0.4), v(-7.5, -2.2, 26.6));

/// Barbed bone spear, planted upright.
fn spear(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = SPEAR;
    let d = (b - a).unit();
    let at = |t: f64| a + d * t;
    let l = (b - a).len();
    let side = v(1.0, -0.25, 0.0).unit();
    let r = cfg.r_haft(0.55);
    let pts: Vec<V3> = (0..=10).map(|i| at((l - 5.0) * i as f64 / 10.0) + side * (0.09 * (i as f64 * 2.1).sin())).collect();
    let mut ops = vec![add(Tube::new(&pts, &vec![r; 11], true), 0.0)];
    let t = cfg.pick(0.85, 1.1);
    ops.push(add(FlatCone::new(at(l - 5.4), at(l - 3.0), 0.55, 0.95, t, side), 0.1));
    ops.push(add(FlatCone::new(at(l - 3.0), at(l), 0.95, cfg.pick(0.32, 0.5), t, side), 0.1));
    for (h, s) in [(2.9, 1.0), (4.1, 1.0), (3.4, -1.0), (4.6, -1.0)] {
        let c = at(l - h) + side * (s * 0.6);
        ops.push(add(Cone(c, c + side * (s * 1.05) - d * 0.95, 0.56, cfg.pick(0.32, 0.56)), 0.08)); // barb
    }
    for i in 0..4 {
        ops.push(add(Ring(at(l - 6.6 + 0.48 * i as f64), d, r + 0.08, cfg.pick(0.29, 0.4)), 0.04)); // lashing
    }
    // a scallop and a fish skull hang from it
    for (h, x, len) in [(6.7, 1.15, 1.0), (6.6, -1.1, 1.9)] {
        let c = at(l - h) + side * x;
        ops.push(add(Tube::new(&[at(l - h), c, c - UP * len], &[cfg.pick(0.3, 0.6); 3], true), 0.05));
        ops.push(add(Ellipsoid(c - UP * (len + 0.5), v(0.72, 0.42, 0.85), M3::ID), 0.08));
    }
    ops
}

/// The god.
fn idol(cfg: &Cfg) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| IDOL + v(x, y, z);
    let grain = Noise3::new(1.0, SEED + 1);
    let post = move |p: V3| {
        let (x, y) = (p[0] - IDOL[0], p[1] - IDOL[1]);
        let a = y.atan2(x);
        let g = grain.at(v(a.cos() * 2.2, a.sin() * 2.2, p[2] * 0.2));
        (x.hypot(y) - 1.35 + 0.03 * p[2] - 0.14 * g - 0.1 * (8.0 * a + 2.5 * g).sin()).max(p[2] - 9.0)
    };
    let mut ops = vec![add(Func(post, at(-1.8, -1.8, -0.4), at(1.8, 1.8, 9.0)), 0.0)];
    // cairn round its foot
    let mut rng = Rng::new(SEED + 2);
    for i in 0..9 {
        let a = TAU * i as f64 / 9.0 + rng.uniform(-0.12, 0.12);
        let r = rng.uniform(0.75, 1.1);
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(IDOL + flat(a) * 1.95 + UP * 0.45, v(r, r * 0.8, r * 0.72), 0.4 * r, m), 0.08));
    }
    // arms: a crooked branch lashed across, crab claws at its ends
    let y = -1.05;
    let arm = [at(-2.5, y - 0.1, 6.3), at(-1.0, y, 5.35), at(1.0, y, 5.45), at(2.9, y - 0.2, 6.7)];
    ops.push(add(taper(&arm, 0.55, 0.55), 0.05));
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(at(-0.85, y - 0.42, 5.4 - 0.8 * s), at(0.85, y - 0.42, 5.4 + 0.8 * s), 0.33, 0.33), 0.05));
        let c = if s < 0.0 { arm[0] } else { arm[3] };
        ops.push(add(Ellipsoid(c + v(s * 0.15, 0.0, 0.65), v(0.85, 0.62, 1.1), rot(0.0, s * 12.0, 0.0)), 0.12));
        ops.push(add(taper(&[c + v(s * 0.6, 0.0, 1.2), c + v(s * 0.95, -0.1, 2.1), c + v(s * 0.5, -0.15, 2.85)], 0.56, cfg.tip(0.32)), 0.1));
        ops.push(add(taper(&[c + v(-s * 0.35, 0.0, 1.3), c + v(-s * 0.55, -0.1, 2.0), c + v(-s * 0.2, -0.15, 2.5)], 0.46, cfg.tip(0.32)), 0.08));
    }
    // kelp skirt
    for i in 0..cfg.pick(11.0, 8.0) as usize {
        let a = TAU * i as f64 / cfg.pick(11.0, 8.0) + 0.2;
        let (o, l) = (flat(a), rng.uniform(2.2, 3.1));
        let s = flat(a + PI / 2.0) * 0.3;
        let b = IDOL + UP * 4.3;
        ops.push(add(taper(&[b + o * 1.2, b + o * 1.55 + s - UP * (l * 0.4), b + o * 1.6 - s - UP * (l * 0.75), b + o * 1.85 + s - UP * l], 0.46, cfg.pick(0.34, 0.52)), 0.06));
    }
    ops.push(add(Ring(IDOL + UP * 4.35, UP, 1.32, 0.38), 0.06));
    // the head: a dented cooking pot, upside down, its rim at the chin
    let brim = cfg.pick(7.7, 8.2);
    let pot = move |p: V3| {
        let q = p - IDOL;
        let r = q[0].hypot(q[1]);
        let bulge = 2.5 * (1.0 - ((q[2] - 9.2) / 2.75).powi(2)).max(0.05).sqrt();
        let prof = bulge.max(2.65 - 2.0 * (q[2] - brim).max(0.0));
        let dent = 0.35 * (1.0 - (q - v(1.7, -1.3, 10.6)).len() / 1.3).max(0.0);
        ((r - prof) * 0.8 + dent).max(q[2] - 11.45).max(7.2 - q[2])
    };
    ops.push(add(Func(pot, at(-2.8, -2.8, 7.1), at(2.8, 2.8, 11.6)), 0.0));
    let hollow = move |p: V3| {
        let r = (p[0] - IDOL[0]).hypot(p[1] - IDOL[1]);
        (r - 1.95).max(1.3 - r).max(p[2] - 7.75)
    };
    if !cfg.fdm {
        ops.push(sub(Func(hollow, at(-2.0, -2.0, 6.9), at(2.0, 2.0, 7.8)), 0.08)); // under the rim
    }
    for s in [-1.0, 1.0] {
        let m = basis(v(s * 0.42, -1.0, 0.1), UP);
        ops.push(scallop(cfg, at(s * 1.1, -2.3, 9.5), m, 0.95)); // eyes
        ops.push(add(Sphere(at(s * 1.25, -2.75, 9.55), 0.45), 0.04)); // pearls in them
        ops.push(add(Ring(at(s * 2.6, 0.0, 9.4), v(0.0, 1.0, 0.0), 0.72, cfg.pick(0.32, 0.46)), 0.08)); // pot lugs
    }
    // a grin scratched into the soot
    let grin: Vec<V3> = (0..=8).map(|i| { let a = -0.62 + 1.24 * i as f64 / 8.0; at(2.42 * a.sin(), -2.42 * a.cos(), 8.32 + 0.9 * a * a) }).collect();
    ops.push(sub(Tube::new(&grin, &[0.23; 9], true), 0.05));
    if !cfg.fdm {
        for g in &grin[1..8] {
            ops.push(sub(Cone(*g - UP * 0.32, *g + UP * 0.32, 0.12, 0.12), 0.03));
        }
    }
    ops
}

/// Offerings and rubble.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(SEED + 3);
    let mut ops = Vec::new();
    // a fish on a flat stone before the idol
    let c = v(4.6, -6.6, 0.0);
    let m = rot(0.0, 0.0, 14.0);
    ops.push(add(Cuboid(c + UP * 0.35, v(2.7, 1.45, 0.45), 0.25, m), 0.1));
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    ops.push(add(Ellipsoid(p(-0.3, 0.0, 1.05), v(1.75, 0.78, 0.55), m), 0.05));
    ops.push(add(FlatCone::new(p(1.1, 0.0, 1.05), p(2.2, 0.0, 1.1), 0.3, 0.85, cfg.pick(0.75, 1.0), m.0[1]), 0.12));
    ops.push(sub(Sphere(p(-1.35, -0.12, 1.55), 0.18), 0.04));
    ops.push(sub(Tube::new(&[p(-0.85, 0.55, 1.45), p(-0.7, 0.0, 1.72), p(-0.85, -0.55, 1.45)], &[0.13; 3], true), 0.04));
    ops.push(add(Cone(p(-0.4, 0.6, 1.1), p(0.5, 0.95, 1.1), 0.36, 0.3), 0.1)); // back fin
    // candles, guttering
    for (x, y, h) in [(8.6, -4.5, 2.5), (9.3, -2.9, 1.7), (1.0, -6.2, 2.0)] {
        let b = v(x, y, 0.0);
        ops.push(add(Ellipsoid(b + UP * 0.1, v(1.05, 1.0, 0.45), M3::ID), 0.1)); // melted wax
        ops.push(add(Cone(b, b + UP * h, 0.7, 0.62), 0.15));
        for i in 0..cfg.pick(4.0, 0.0) as usize {
            let o = flat(TAU * i as f64 / 4.0 + x) * 0.62;
            ops.push(add(Cone(b + o + UP * (h * 0.92), b + o * 1.08 + UP * (h * rng.uniform(0.3, 0.65)), 0.2, 0.26), 0.06)); // drips
        }
        ops.push(add(taper(&[b + UP * (h + 0.4), b + UP * (h + 0.95), b + v(0.12, 0.0, h + 1.8)], 0.46, cfg.pick(0.3, 0.53)), 0.08)); // flame
    }
    // coins
    for (x, y, t) in [(1.4, -8.6, 6.0), (2.3, -9.3, -8.0), (8.2, -6.9, 10.0), (-0.4, -8.4, 0.0)] {
        let m = rot(t, -t, 0.0);
        let c = v(x, y, 0.42);
        let coin = move |p: V3| {
            let q = m.inv(p - c);
            let r = q[0].hypot(q[1]);
            (r - 0.85).max(q[2] - if r < 0.45 { 0.14 } else { 0.26 }).max(-q[2] - 0.6)
        };
        ops.push(add(Func(coin, c - V3::splat(1.0), c + V3::splat(1.0)), 0.03));
    }
    // stones and barnacles
    for (x, y, r) in [(2.6, 5.6, 1.5), (4.6, 6.4, 1.0), (1.0, 7.3, 0.8), (7.6, 3.6, 0.9), (-8.6, 3.9, 1.1), (-9.3, 2.2, 0.7), (-4.7, -8.6, 0.8), (8.8, 1.6, 0.6)] {
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(v(x, y, 0.3 * r), v(r, r * 0.8, r * 0.75), 0.4 * r, m), 0.15));
    }
    for (x, y, z, r) in [(2.2, 5.2, 1.3, 0.6), (3.3, 5.7, 1.2, 0.5), (1.9, 6.3, 1.1, 0.45), (-8.4, 3.8, 1.0, 0.5), (4.7, 6.2, 0.95, 0.45)] {
        let c = v(x, y, z);
        ops.push(add(Cone(c - UP * 0.4, c + UP * 0.35, r * 1.3, r * 0.75), 0.06));
        if cfg.fdm {
            continue; // solid cones
        }
        ops.push(sub(Sphere(c + UP * (0.45 + r * 0.7), r * 0.72), 0.04));
    }
    // starfish
    let c = v(-1.6, -6.9, 0.45);
    for i in 0..5 {
        let d = flat(TAU * i as f64 / 5.0 + 0.4);
        ops.push(add(Cone(c + UP * 0.1, c + d * 1.45 - UP * 0.08, cfg.pick(0.5, 0.6), cfg.pick(0.33, 0.56)), 0.15));
    }
    ops
}

/// The kuo-toa itself, a hand on the spear and one on the crown of the idol.
fn body(cfg: &Cfg) -> Vec<Op> {
    let (sa, sb) = SPEAR;
    let grip = sa + (sb - sa) * 0.44;
    let crown = IDOL + v(-0.4, 0.45, 11.75);
    let st = Stance {
        o: BODY,
        lean: V3::splat(0.0),
        feet: [(v(-3.1, 0.2, 1.3), -22.0), (v(2.5, 1.0, 1.3), 14.0)],
        arms: [
            [v(-2.6, 0.1, 13.2), v(-4.7, 0.9, 10.2), grip + v(0.75, 0.95, -0.15) - BODY],
            [v(2.6, 0.1, 13.2), v(4.7, 0.5, 11.0), crown + v(-0.75, 0.25, 0.35) - BODY],
        ],
        head: (v(0.35, -1.9, 17.6), rot(4.0, 0.0, 20.0)),
    };
    let (mut ops, marks) = kit::body(cfg, &st);
    ops.extend(kit::grip(cfg, grip, (sb - sa).unit(), v(0.6, 0.8, 0.0), 1.0));
    ops.extend(kit::splayed(cfg, crown, M3::ID)); // fingers spread down over the pot
    ops.extend(kit::dress(cfg, &st, &marks));
    ops.extend(kit::head_and_crest(cfg, &st, &marks, kit::CREST));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut ops = ground(cfg);
    ops.extend(idol(cfg));
    ops.extend(spear(cfg));
    ops.extend(body(cfg));
    let mut f = Field::from_ops(&ops, cfg.vox(0.1), 0.6);
    f.map(|p, d| d.max(-0.6 - p[2]).max(if p[2] < 3.0 { p[0].hypot(p[1]) - r_top } else { -9.0 }));
    f.fill_voids();
    let s = f.to_solid()?;
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?.translate(0.0, 0.0, -h);
    let mut parts = Manifold::batch_union(&[base, s]).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 0.5 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
    }
    Ok(parts.swap_remove(0).translate(0.0, 0.0, h).into())
}
