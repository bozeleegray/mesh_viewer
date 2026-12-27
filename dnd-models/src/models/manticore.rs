//! Manticore, Large, 50 mm base: a lion-bodied monster with great bat wings half spread and a long tail
//! arched high over its back, the tail ending in a club bristling with iron-hard spikes, cocked to fling
//! a volley; it stalks low across a rocky ledge, maned head lowered, jaws open in a snarl, left forepaw
//! lifted mid-step. Spent spikes stand in the ground around it, one through a broken shield.
//!
//! Built on the Lion (`lion.py`, itself on the Panther's body at Medium scale, scaled 1.9x onto a 50 mm
//! base): body, legs, paws, snarling feline head and layered mane are the Lion's. Added: two leathery bat
//! wings on the Imp kit (`imp._wing`: humerus, bowed forearm, clawed thumb, four finger bones, scalloped
//! hemmed membranes with tension ridges) rooted over the shoulder blades, and a tail that rises from the
//! rump in a high arc over the back, thickening to a club set with a crown of long spikes and a ring of
//! shorter ones.
//!
//! Base (rocky): the Lion's ledge with a boulder; spent tail spikes driven into the rock, a broken
//! shield pinned by one of them, grass tufts and pebbles.
//!
//! Engraved HP 68 (SRD 5.1 Manticore).
//!
//! Conventions: millimetres, Z up, the manticore faces -Y, x > 0 is its left side.
//!
//! Detail pass: the mane's lock ridges fade out over the shoulders (the Lion's mask stopped them at a hard
//! vertical edge); the tail thick at the root and tapering hard before the club; the wing roots moved
//! behind the shoulder blades, clear of the mane; the spent spikes flare to a broken, barbed butt (they
//! read as stakes). The face is kept a lion's.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::bezier_tube;
use crate::kits::fur::catmull;
use crate::kits::lion::{head_ops, skeleton};
use crate::kits::place::frame;
use crate::kits::wing::bat_wing;
use crate::kits::wolf::{foreleg_ops, hindleg_ops, paw_ops, seg_ell};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1468;
/// The figure is built on a 25 mm base and scaled.
const SCALE: f64 = 1.9;
/// The tail, rising from the rump in a high arc over the back.
const TAIL: [[f64; 3]; 7] =
    [[0.0, 7.2, 9.0], [0.1, 8.8, 10.2], [0.3, 9.8, 12.6], [0.4, 9.4, 15.0], [0.3, 7.6, 16.8], [0.2, 5.4, 17.4], [0.1, 3.6, 16.9]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, _) = base_dims(25.0);
    let (rh, rf) = (|r| cfg.r_haft(r), |r| cfg.r_feature(r));
    let g = h + 0.15;
    let s = skeleton(g);
    let fwd = v(0.0, -1.0, 0.0);
    let at = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let ell = |c: V3, r: V3, rx: f64, k: f64| add(Ellipsoid(c, r, rot(rx, 0.0, 0.0)), k);
    // torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    let mut ops = vec![
        ell(at(0.0, -1.0, 8.5), v(2.25, 3.6, 2.4), -3.0, 0.0), // ribcage
        ell(at(0.0, -3.6, 7.8), v(1.9, 1.7, 2.2), 0.0, 0.9),   // deep chest
        ell(at(0.0, -4.5, 8.4), v(1.4, 1.1, 1.5), 0.0, 0.6),   // point of the chest
        ell(at(0.0, 2.6, 8.9), v(1.75, 2.6, 1.75), 0.0, 0.9),  // slim loin
        ell(at(0.0, 5.6, 9.0), v(2.0, 2.0, 1.9), -8.0, 0.9),   // rump
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(at(sx * 1.4, -3.0, 9.4), v(0.8, 1.5, 1.8), rot(-30.0, sx * 10.0, 0.0)), 1.0)); // shoulder blade
        ops.push(ell(at(sx * 1.15, -2.9, 10.3), v(0.55, 1.1, 0.4), -20.0, 0.9)); // its tip, standing up in the stalk
        ops.push(ell(at(sx * 1.75, -3.3, 7.2), v(0.9, 1.3, 1.7), 20.0, 0.6)); // deltoid / triceps mass
        ops.push(ell(at(sx * 1.45, 5.2, 7.2), v(1.15, 2.4, 2.4), 22.0, 0.8)); // haunch
    }
    // neck, carried low and forward
    ops.push(add(Cone(at(0.0, -3.8, 9.2), at(0.25, -6.3, 8.4), 1.75, 1.35), 0.8));
    ops.push(ell(at(0.1, -5.0, 8.7), v(1.6, 1.6, 1.5), 0.0, 0.7));
    // legs
    for leg in [&s.right_fore, &s.left_fore] {
        ops.extend(foreleg_ops(cfg, leg));
        let (el, wr) = (leg[1], leg[2]);
        let f = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit();
        let f = if f[1] > 0.0 { -f } else { f };
        ops.push(add(seg_ell(el, wr, 0.3, v(1.0, 1.05, 1.5), f * 0.15, f), 0.4)); // big cat forearm
        ops.push(add(Cone(el, wr, 0.95, 0.72), 0.35)); // heavy wrist and lower forearm
    }
    for leg in [&s.left_hind, &s.right_hind] {
        ops.extend(hindleg_ops(cfg, leg));
        ops.push(add(seg_ell(leg[0], leg[1], 0.55, v(1.15, 1.3, 1.8), V3::splat(0.0), fwd), 0.6));
        // thick thigh
    }
    let mut det = Vec::new();
    let flat = |foot: V3| v(foot[0], foot[1] - 0.2, g - 0.1);
    let raised = s.left_fore[3] + v(0.0, 0.45, -0.35);
    for (b, d) in [
        paw_ops(cfg, flat(s.right_fore[3]), fwd, UP, 1.2, true, -1.0, false),
        paw_ops(cfg, flat(s.left_hind[3]), fwd, UP, 1.1, false, 1.0, false),
        paw_ops(cfg, flat(s.right_hind[3]), fwd, UP, 1.1, false, -1.0, false),
        paw_ops(cfg, raised, v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), 1.15, true, 1.0, true),
    ] {
        ops.extend(b);
        det.extend(d);
    }
    // tail: thick at the root, tapering hard, then swelling to the club
    let (tail, tu) = catmull(&TAIL.map(|q| at(q[0], q[1], q[2])), 200);
    let tr = |u: f64| rh(1.0 * (1.0 - u).powf(1.3) + 0.24 + 0.5 * (u - 0.84).max(0.0) / 0.16);
    for i in 0..tail.len() - 1 {
        ops.push(add(Cone(tail[i], tail[i + 1], tr(tu[i]), tr(tu[i + 1])), if i > 0 { 0.15 } else { 0.6 }));
    }
    let tip = tail[tail.len() - 1];
    ops.push(add(Sphere(tip, tr(1.0)), 0.1));
    let (hc, hr) = (s.head, s.head_r);
    let (hb, hd, he) = head_ops(cfg, hc, hr, 1.0, 30.0);
    ops.extend(hb);
    // mane: layered masses round the head and over the shoulders, hanging under the chest
    ops.push(add(Ellipsoid(hc + hr * v(0.0, 1.4, 0.1), v(2.9, 2.6, 2.7), hr), 0.8));
    ops.push(add(Ellipsoid(hc + hr * v(0.0, 2.6, -0.5), v(2.6, 2.4, 2.4), hr), 0.8));
    ops.push(ell(at(0.0, -4.0, 8.3), v(2.4, 2.4, 2.5), 0.0, 0.8));
    ops.push(ell(at(0.0, -3.2, 6.2), v(1.5, 2.6, 1.2), 0.0, 0.7)); // chest fringe
                                                                   // bat wings, half spread and raised, rooted behind the shoulder blades, clear of the mane
    let mut wings = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(ell(at(sx * 1.25, -1.0, 10.0), v(0.85, 1.1, 0.75), 0.0, 0.5)); // wing roots
        let (bones, mem) = bat_wing(cfg, sx, at(sx * 1.2, -1.0, 10.2), at(sx * 1.6, 1.8, 9.0), |_| 0.0);
        wings.extend(mem);
        wings.extend(bones);
    }
    let body_ops = ops.len();
    ops.extend(wings);
    let mut f = Field::from_ops(&ops, cfg.vox(cfg.pick(0.08, 0.09)), 1.4);
    // locks of the mane, fading out over the shoulders instead of stopping at an edge
    f.map(|p, d| {
        if d.abs() >= 0.6 || p[1] >= 1.0 || p[1] <= -7.0 || p[2] <= g + 5.0 {
            return d;
        }
        let (x, z) = (p[0] - hc[0], p[2] - (hc[2] + 0.3));
        let fade = ((0.8 - p[1]) / 2.6).clamp(0.0, 1.0).powf(1.5);
        d + 0.12 * (14.0 * z.atan2(x) + 0.8 * p[1]).sin() * (z.hypot(x) / 3.0).clamp(0.0, 1.0) * fade
    });
    // coat: short and sleek, fine streaks (resin) over a faint ripple
    let (n1, n2) = (Noise3::new(1.6, SEED), Noise3::new(0.45, SEED + 1));
    f.map(|p, d| {
        if d.abs() >= 0.5 {
            return d;
        }
        let ripple = cfg.pick(0.035, 0.05) * n1.at(p);
        let streaks = |p: V3| 0.008 * (26.0 * (p[0] * 0.55 + p[2] * 0.85) + 2.5 * n2.at(v(p[0], p[1] * 0.3, p[2]))).sin();
        d + ripple + if cfg.fdm { 0.0 } else { streaks(p) }
    });
    // the wings again over the coat, so the membranes stay smooth
    for o in det.iter().chain(&hd).chain(&he).chain(&ops[body_ops..]) {
        f.apply_op(o);
    }
    // tail club: a crown of long spikes pointing on along the tail and a ring of shorter ones
    let td = (tip - tail[tail.len() - 6]).unit();
    let m = frame(td, UP);
    f.add(Ellipsoid(tip - td * 0.3, V3::splat(1.0), M3::ID), 0.3);
    let mut rng = Rng::new(SEED + 3);
    for (back, n, len, tilt, turn) in [(0.0, 6, 2.0, 0.55f64, 0.0), (-0.75, 8, 1.3, 1.1, 0.4)] {
        for j in 0..n {
            let a = 2.0 * PI * f64::from(j) / f64::from(n) + turn;
            let d = (td * tilt.cos() + (m.0[0] * a.cos() + m.0[1] * a.sin()) * tilt.sin()).unit();
            let q = tip + td * back;
            f.add(Cone(q + d * 0.5, q + d * (0.8 + len * rng.uniform(0.85, 1.1)), rf(0.36), cfg.tip(0.1)), 0.1);
        }
    }
    f.add(Cone(tip + td * 0.6, tip + td * 2.6, rf(0.42), cfg.tip(0.1)), 0.1); // the leading spike
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    // top of the shoulder blades (wings and tail excluded)
    let top = f.surface_point(at(-1.25, -2.85, 9.0), UP, 4.0).map_or(0.0, |p| (p[2] - h) * SCALE);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    let fig = Manifold::batch_union(&[ground(cfg, h)?, f.to_solid()?]).scale(SCALE, SCALE, SCALE);
    let fig = fig.translate(0.0, 0.0, base_dims(DIAM).1 - SCALE * h);
    Ok(Built { info: vec![("head_top", top)], ..Manifold::batch_union(&[base, fig]).into() })
}

/// Rocky ledge: a boulder, a gnawed bone, grass tufts, pebbles, spent spikes and a broken shield.
fn ground(cfg: &Cfg, h: f64) -> Result<Manifold> {
    let (rh, rf) = (|r| cfg.r_haft(r), |r| cfg.r_feature(r));
    let mut ops = vec![
        add(Ellipsoid(v(-6.6, 6.2, h + 0.4), v(3.0, 2.2, 1.6), rot(0.0, 8.0, 30.0)), 0.2), // weathered boulder
        add(Ellipsoid(v(-8.2, 3.6, h + 0.2), v(1.6, 1.3, 1.1), rot(0.0, -10.0, 60.0)), 0.4),
        add(Ellipsoid(v(-5.0, 8.8, h + 0.1), v(1.3, 1.1, 0.8), rot(0.0, 0.0, 10.0)), 0.35),
        sub(Ellipsoid(v(-4.6, 4.8, h + 2.4), v(2.0, 2.0, 0.9), rot(0.0, 30.0, 30.0)), 0.2), // fractured face
        sub(Cone(v(-9.4, 5.0, h + 2.2), v(-5.0, 8.6, h + 1.6), 0.16, 0.16), 0.05),          // crack
    ];
    // gnawed bone
    let c = v(-6.2, -6.6, h + 0.1 + 0.45);
    let a = v(1.0, -0.5, 0.0).unit();
    ops.push(add(Cone(c - a * 1.8, c + a * 1.8, rh(0.36), rh(0.32)), 0.1));
    for e in [-1.0, 1.0] {
        for o in [-1.0, 1.0] {
            ops.push(add(Sphere(c + a * e * 1.9 + v(-a[1], a[0], 0.0) * o * 0.3, rh(0.42)), 0.15));
        }
    }
    let mut rng = Rng::new(SEED);
    for (cx, cy) in [(7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)] {
        for _ in 0..9 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p = v(cx + r * a.cos(), cy + r * a.sin(), h - 0.2);
            let lean = rng.uniform(20.0, 45.0).to_radians();
            let len = rng.uniform(1.1, 1.8);
            let d = v(a.cos() * lean.sin(), a.sin() * lean.sin(), lean.cos());
            let mid = p + v(0.0, 0.0, len * 0.55) + d * len * 0.15;
            ops.extend(bezier_tube(p, mid, p + d * len, rf(0.3), rf(0.2), 4, 0.05));
        }
    }
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)] {
        ops.push(add(Ellipsoid(v(x, y, h), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    // spent spikes, driven in tip-down, flaring to a broken butt with barbs raking back off it
    for (x, y, ax, ay) in [(7.0, -3.4, 0.35, -0.2), (8.4, 6.0, -0.2, 0.3), (-9.6, -3.6, -0.3, -0.25)] {
        let d = v(ax, ay, 1.0).unit();
        let p = v(x, y, h - 0.3);
        ops.push(add(Cone(p, p + d * 2.4, rf(0.36), rf(0.3)), 0.05));
        ops.push(add(Cone(p + d * 1.7, p + d * 2.55, rf(0.32), rf(0.6)), 0.08));
        let side = (d.cross(UP) + v(1e-6, 0.0, 0.0)).unit();
        for a in [0.0f64, 2.1, 4.2] {
            let out = side * a.cos() + d.cross(side) * a.sin();
            let b = p + d * 2.3 + out * 0.4;
            ops.push(add(Cone(b, b + out * 0.45 - d * 0.65, rf(0.26), cfg.tip(0.1)), 0.04));
        }
    }
    // broken shield pinned by a spike
    let c = v(5.0, 7.6, h + 0.35);
    ops.push(add(Ellipsoid(c, v(2.1, 1.9, 0.38), rot(8.0, -6.0, 20.0)), 0.0));
    ops.push(sub(Cone(c + v(2.4, -1.6, 0.0), c + v(0.4, 0.6, 0.0), 0.5, 0.5), 0.1)); // broken edge
    ops.push(add(Cone(c + v(-0.4, 0.2, -0.5), c + v(-0.2, 0.5, 2.2), rf(0.4), rf(0.34)), 0.1));
    let mut f = Field::from_ops(&ops, cfg.vox(0.08), 0.6);
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.to_solid()
}
