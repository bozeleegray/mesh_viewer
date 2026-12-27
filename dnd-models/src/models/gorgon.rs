//! Gorgon, Large, 50 mm base: a great bull clad in overlapping plates of iron, head lowered and horns forward,
//! snorting a rolling cloud of petrifying vapour from its nostrils across the ground in front of it, where a fleeing
//! goat has already turned to stone mid-leap.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::bull::{bull_head, cloven_hoof, on_bull_head, oval_horn};
use crate::kits::common::gradient;
use crate::kits::fur::{catmull, frame_at};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 1114;

const CTRL: [V3; 6] =
    [v(0.0, -10.5, 19.0), v(0.0, -7.0, 21.5), v(0.0, -2.5, 22.0), v(0.0, 2.5, 20.5), v(0.0, 7.5, 19.5), v(0.0, 10.0, 18.5)];

fn profile(u: f64) -> (f64, f64) {
    let k = [(0.0, 3.0, 3.4), (0.18, 5.6, 6.2), (0.38, 6.2, 6.6), (0.62, 5.4, 5.6), (0.85, 5.0, 5.2), (1.0, 3.6, 3.6)];
    let us = k.map(|q| q.0);
    (interp(u, &us, &k.map(|q| q.1)), interp(u, &us, &k.map(|q| q.2)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(0.13);
    let z = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let (pts, u) = catmull(&CTRL.map(|p| p + v(0.0, 0.0, h)), 220);
    let tang = gradient(&pts);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    for i in (0..pts.len()).step_by(2) {
        let (w, hh_) = profile(u[i]);
        let rm = frame_at(tang[i]);
        ops.push(add(Ellipsoid(pts[i] - rm.0[2] * 0.6 * hh_, v(w, tang[i].len() * 1.8 + 0.3, hh_), rm), 1.0));
    }
    ops.push(add(Ellipsoid(v(0.0, -4.0, z(22.5)), v(5.0, 5.0, 3.6), M3::ID), 1.6)); // the hump
    ops.push(add(Ellipsoid(v(0.0, -8.0, z(12.0)), v(3.4, 3.6, 4.0), M3::ID), 1.4)); // dewlap and brisket
    // legs: four, straight-ish, on cloven hooves
    let leg = |fore: bool, sx: f64, a: V3, b: V3, c: V3| (fore, sx, a + v(0.0, 0.0, h), b + v(0.0, 0.0, h), c + v(0.0, 0.0, h));
    let legs = [
        leg(true, 1.0, v(3.4, -6.2, 14.0), v(3.8, -7.6, 8.0), v(3.9, -8.6, 4.6)),
        leg(true, -1.0, v(-3.4, -6.2, 14.0), v(-3.6, -5.0, 8.0), v(-3.7, -4.0, 4.6)),
        leg(false, 1.0, v(3.6, 7.2, 15.0), v(3.8, 5.4, 9.0), v(3.9, 8.0, 4.6)),
        leg(false, -1.0, v(-3.6, 7.2, 15.0), v(-3.8, 6.2, 9.0), v(-3.9, 9.6, 4.6)),
    ];
    for (fore, sx, a, b, c) in legs {
        ops.push(add(Cone(a, b, 3.0, 2.0), 1.2));
        ops.push(add(Cone(b, c, 2.0, 1.6), 0.6));
        let ax = (b - a).unit();
        ops.push(add(
            Ellipsoid(a + (b - a) * 0.3 + v(sx * 0.5, 0.0, 0.0), v(2.9, 2.6, 3.6), rot(ax[1].atan2(-ax[2]).to_degrees(), 0.0, 0.0)),
            1.0,
        )); // forearm / gaskin muscle
        ops.push(add(Sphere(b + v(0.0, if fore { -0.35 } else { 0.45 }, 0.0), 2.15), 0.4)); // knee / hock joint
        ops.push(add(Sphere(c + v(0.0, 0.0, 0.9), 1.85), 0.4)); // fetlock
        let (ho, hd) = cloven_hoof(cfg, c, v(0.0, -1.0, 0.0), h + 0.1, 1.0);
        ops.extend(ho);
        det.extend(hd);
    }
    // head: the Minotaur's bull head, lowered, horns forward
    let hc = v(0.6, -15.0, z(14.0));
    let h_r = rot(38.0, 0.0, 0.0) * rot(0.0, 0.0, -12.0);
    let hs = 1.5;
    let (hb, mut hdd) = bull_head(cfg, hc, h_r, hs, 10.0);
    // this bull's horns are heavier than the minotaur's
    let pp = |q: V3| on_bull_head(hc, h_r, hs, q);
    let mut horns = Vec::new();
    for sx in [-1.0, 1.0] {
        // heavy horns sweeping out from the poll, then curving hard forward and up, like a charging bull's
        let (h0, h1, h2) = (pp(v(sx * 1.6, -0.4, 1.9)), pp(v(sx * 5.6, -0.2, 2.8)), pp(v(sx * 4.6, -6.2, 4.4)));
        hdd.extend(oval_horn(cfg, h0, h1, h2, 1.75 * hs, h_r * v(0.0, 0.0, 1.0), 0.75, 28));
        horns.push((h0, h1, h2));
        hdd.push(add(Ellipsoid(pp(v(sx * 1.45, -5.1, -0.75)), v(0.8, 0.85, 0.78) * hs, h_r), 0.3)); // flared nostril wing
        hdd.push(sub(Ellipsoid(pp(v(sx * 1.05, -5.6, -1.0)), v(0.36, 0.5, 0.42) * hs, h_r), 0.12)); // deep nostril
    }
    // an iron shaffron riveted over the brow, between the horns
    hdd.push(add(Cuboid(pp(v(0.0, -1.6, 1.75)), v(1.5, 2.0, cfg.pick(0.35, 0.5)) * hs, 0.25, h_r * rot(-12.0, 0.0, 0.0)), 0.2));
    for j in 0..4 {
        hdd.push(add(Sphere(pp(v(-1.6 + 1.07 * j as f64, -0.2, 2.35)), cfg.r_feature(0.3)), 0.05));
    }
    ops.extend(hb);
    det.extend(hdd);
    ops.push(add(Cone(pts[0] + v(0.0, 0.0, -2.0), hc + h_r * v(0.0, 2.0, 0.0) * 1.5, 3.4, 2.8), 1.4)); // neck
    // tail with a tuft
    let t0 = v(0.0, 11.0, z(19.0));
    let tail = [t0, v(0.5, 13.0, z(15.0)), v(1.2, 13.4, z(9.0)), v(1.6, 12.8, z(5.5))];
    let tr = [1.5, 1.15, 0.9, 0.75]; // a heavy root tapering down, not a stick
    for (ii, (a, b)) in (tail[..tail.len() - 1].iter().copied().zip(tail[1..].iter().copied())).enumerate() {
        ops.push(add(Cone(a, b, tr[ii], tr[ii + 1]), 0.5));
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(34.0)), hh); // the whole base: plates and vapour reach past the body
    f.apply_ops(&ops);
    f.apply_ops(&det);
    for i in 0..9 {
        // tail tuft
        let a = 2.0 * PI * i as f64 / 9.0;
        let dd = v(a.cos() * 0.5, a.sin() * 0.5, -1.0).unit();
        f.add(
            Cone(tail[tail.len() - 1] + dd * 0.3, tail[tail.len() - 1] + dd * rng.uniform(2.0, 3.0), cfg.r_feature(0.55), cfg.tip(0.12)),
            0.25,
        );
    }
    // horn rings
    for &(h0, h1, h2) in &horns {
        for t in [0.1f64, 0.2, 0.3, 0.4] {
            let c = h0 * (1.0 - t).powi(2) + h1 * (2.0 * (1.0 - t) * t) + h2 * (t * t);
            let tg = ((h1 - h0) * (2.0 * (1.0 - t)) + (h2 - h1) * (2.0 * t)).unit();
            f.sub(Ring(c, tg.unit(), 1.75 * 1.5 * (1.0 - t).powf(1.15) * 0.9 + 0.08, 0.18), 0.05);
        }
    }
    // iron plates: rows of bevelled slabs over the body, each riveted along its upper edge
    let mut plates = Vec::new();
    for i in ((0.06 * pts.len() as f64) as usize..(0.97 * pts.len() as f64) as usize).step_by(9) {
        let rm = frame_at(tang[i]);
        let (_, hh_) = profile(u[i]);
        for j in 0..6 {
            let a = (-80.0 + 32.0 * j as f64 + (if i / 9 % 2 != 0 { 16.0 } else { 0.0 })).to_radians();
            let dd = (rm.0[2] * a.cos() + rm.0[0] * a.sin()).unit();
            if let Some(p) = f.surface_point(pts[i] - rm.0[2] * 0.6 * hh_, dd, 14.0) {
                plates.push((p, dd, rm.0[1]));
            }
        }
    }
    for (fore, sx, a, b, _) in legs {
        // plates on the upper legs
        for t in [0.3, 0.65] {
            let q = a + (b - a) * t;
            let dd = v(sx, if fore { -0.3 } else { 0.3 }, 0.2).unit();
            if let Some(p) = f.surface_point(q, dd, 6.0) {
                plates.push((p, dd, (b - a).unit()));
            }
        }
    }
    let tplate = cfg.pick(0.7, 1.0);
    for &(p, dd, along) in &plates {
        let sd = dd.cross(along).unit();
        let up_ = sd.cross(dd).unit(); // in-plane, toward the head / up the limb
        let sc = rng.uniform(0.85, 1.2); // varied sizes
        // shingled like scale armour: each plate tipped so its trailing edge lifts and overlaps the next row
        let m = M3([sd, up_, dd]) * rot(-10.0, rng.uniform(-6.0, 6.0), 0.0);
        let c = p + dd * 0.05 + m * v(rng.uniform(-0.3, 0.3), 0.0, 0.0);
        f.add(Cuboid(c, v(2.3 * sc, 2.1 * sc, tplate * 0.5), 0.3, m), 0.12);
        for j in 0..3 {
            f.add(Sphere(c + m * v((-1.2 + 1.2 * j as f64) * sc, 1.25 * sc, tplate * 0.5), cfg.r_feature(0.3)), 0.05); // rivets
        }
    }
    // neck plates: overlapping bands of iron down the top and sides of the neck
    let (n0, n1) = (pts[0] + v(0.0, 0.0, -1.0), hc + h_r * v(0.0, 2.6, 0.6) * 1.5);
    for t in linspace(0.12, 0.85, 4) {
        let q = n0 + (n1 - n0) * t;
        let ax = (n1 - n0).unit();
        for a in [-70.0f64, -25.0, 25.0, 70.0].map(f64::to_radians) {
            let d0 = (v(0.0, 0.0, 1.0) - ax * ax[2]).unit();
            let dd_ = (d0 * a.cos() + ax.cross(d0).unit() * a.sin()).unit();
            if let Some(pp_) = f.surface_point(q, dd_, 6.0) {
                let sd = dd_.cross(ax).unit();
                let m = M3([sd, sd.cross(dd_).unit(), dd_]) * rot(-10.0, 0.0, 0.0);
                f.add(Cuboid(pp_ + dd_ * 0.05, v(1.9, 1.8, tplate * 0.5), 0.3, m), 0.12);
                f.add(Sphere(pp_ + dd_ * (0.05 + tplate * 0.5) + m * v(0.0, 1.05, 0.0), cfg.r_feature(0.3)), 0.05);
            }
        }
    }
    // greaves: iron sheaths over the front of each lower leg, with rolled rims and rivets
    for (_, _, _, b, c) in legs {
        let ax = (c - b).unit();
        let fwd = (v(0.0, -1.0, 0.0) - ax * -ax[1]).unit();
        for t in linspace(0.18, 0.78, 4) {
            let q = b + (c - b) * t;
            if let Some(pp_) = f.surface_point(q, fwd, 4.0) {
                let sd = fwd.cross(ax).unit();
                let m = M3([sd, -ax, fwd]);
                f.add(Cuboid(pp_ - fwd * 0.2, v(1.7, 0.95, tplate * 0.5 + 0.2), 0.3, m), 0.25);
            }
        }
        for (t, rr) in [(0.12, 2.05), (0.84, 1.75)] {
            // rolled rims
            f.add(Ring(b + (c - b) * t, ax.unit(), rr, cfg.pick(0.3, 0.5)), 0.15);
        }
        for t in [0.3, 0.55] {
            if let Some(pp_) = f.surface_point(b + (c - b) * t, fwd, 4.0) {
                f.add(Sphere(pp_, cfg.r_feature(0.32)), 0.05);
            }
        }
    }
    // heavy plated crest over the hump
    for kk in 0..6 {
        let q = v(0.0, -7.0 + 1.8 * kk as f64, z(26.4 - 0.25 * (kk as f64 - 2.0).abs()));
        if let Some(p) = f.surface_point(q - v(0.0, 0.0, 4.0), v(0.0, 0.0, 1.0), 10.0) {
            f.add(Cuboid(p + v(0.0, 0.0, 0.8), v(0.7, 1.0, 1.4), 0.25, rot(-12.0, 0.0, 0.0)), 0.3);
        }
    }
    // the petrifying vapour: jets from the nostrils swelling into a cloud rolling over the ground
    let nose = pp(v(0.0, -6.1, -1.0));
    let cloud_c = v(0.0, -16.8, z(3.0));
    for sx in [-1.0, 1.0] {
        let n0 = nose + h_r * v(sx * 0.8, -0.5, -0.4) * 1.5;
        for t in linspace(0.0, 1.0, 6) {
            let q = n0 + (cloud_c + v(sx * 1.5, 3.0, 2.0) - n0) * t;
            f.add(Sphere(q + rng.normal3(0.0, 0.15), 0.55 + 1.0 * t), 0.4);
        }
    }
    let n_v = Arc::new(Noise3::new(1.0, SEED + 7));
    for _ in 0..15 {
        // a lighter cloud, rolling forward and to the right, so the stone goat stands clear at its edge
        let mut q = cloud_c + v(rng.uniform(-3.0, 6.0), rng.uniform(-2.6, 3.0), rng.uniform(-1.6, 2.2));
        q[2] = q[2].max(z(1.2));
        let r = rng.uniform(1.3, 2.4);
        f.add(Displace(Sphere(q, r), |p: V3| 0.2 * n_v.at(p), 0.25), 0.6);
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let m_fig = f.to_solid()?;
    let head_top = m_fig.bounding_box().map_or(0.0, |b| b.max()[2]) - h; // top of the crest
    // the petrified goat mid-leap inside the cloud, and rubble
    let n_s = Noise3::new(0.6, SEED + 9);
    let n_s = Arc::new(n_s);
    let stone = || {
        let n = n_s.clone();
        move |p: V3| 0.06 * n.at(p)
    };
    let gc = v(-11.0, -14.5, z(5.2));
    let g_r = rot(-18.0, 0.0, 150.0); // leaping away to the front-left
    let g = |q: V3| gc + g_r * q;
    let mut gops = vec![
        add(Displace(Ellipsoid(g(v(0.0, 0.0, 0.0)), v(1.6, 3.0, 1.7), g_r), stone(), 0.1), 0.0),
        add(Displace(Ellipsoid(g(v(0.0, -3.0, 1.4)), v(0.8, 1.3, 0.9), g_r * rot(30.0, 0.0, 0.0)), stone(), 0.1), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        gops.push(add(Cone(g(v(sx * 0.4, -3.4, 2.1)), g(v(sx * 0.8, -2.0, 3.6)), cfg.r_feature(0.3), cfg.tip(0.12)), 0.1)); // horns
        gops.push(add(Cone(g(v(sx * 0.8, -1.8, -0.6)), g(v(sx * 0.9, -3.6, 0.6)), 0.45, 0.35), 0.2)); // forelegs tucked
        let hk = g(v(sx * 0.8, 1.8, -0.8));
        gops.push(add(Cone(hk, v(hk[0] + 0.4 * sx, hk[1] + 1.0, z(0.3)), 0.5, 0.42), 0.2)); // hind legs pushing off
    }
    gops.push(sub(Cone(g(v(-2.0, 0.4, 1.5)), g(v(2.0, -0.4, -1.5)), 0.14, 0.14), 0.03)); // a crack across the stone
    for (c, r) in [((14.0, -12.0), 1.2), ((-16.0, 6.0), 1.0), ((12.0, 14.0), 0.9), ((-12.0, 15.0), 1.1)] {
        gops.push(add(
            Displace(Ellipsoid(v(c.0, c.1, z(0.3)), v(r * 1.3, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), stone(), 0.1),
            0.2,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.09), 0.6);
    ground.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(d, Style::Rocky, SEED, cfg)?;
    let m = base.union(&ground.to_solid()?).union(&m_fig);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}
