//! Each-uisge, Large, 50 mm base: the water horse of Scottish Highland folklore. A rider who mounts it is stuck fast to
//! its hide. Here it surges out of a breaking wave toward the shingle, forequarters reared, with a mane of bladderwrack
//! and a torn plaid from its last rider still stuck to its flank.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::fiend::placed;
use crate::kits::horse::whole_horse;
use crate::kits::undead::relief;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 2611;
/// Degrees about X: negative lifts the forequarters.
const PITCH: f64 = -24.0;

/// Height of the sea: low at the shore line, rising to the back, with swell lines across.
fn sea_top(x: f64, y: f64, h: f64) -> f64 {
    let t = ((y + 9.0) / 24.0).clamp(0.0, 1.0);
    h + 1.3 + 7.4 * t * t * (3.0 - 2.0 * t) + 0.35 * (x * 0.55 + y * 0.9).sin() + 0.25 * (x * 1.3 - y * 0.4).sin()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (r, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let (s, y0) = (1.3, 1.0);
    // the horse's own ground, below the sea
    let g = h - 7.5;
    let (ops, dock, neck) = whole_horse(cfg, g, -1.0, 52.0, 1.2, s, y0);
    let hips = v(0.0, y0 + 8.0 * s, g + 15.0 * s);
    let m = rot(PITCH, 0.0, 0.0);
    let w = |q: V3| hips + m * (q - hips);
    let mut f = Field::from_ops(&placed(ops, 1.0, m, hips - m * hips, 0.0), cfg.vox(0.118), 5.0);
    // wet hide
    let hide = Noise3::new(0.5, SEED);
    f.ripple(0.5, |p| 0.03 * hide.at(p));
    let poll = w(neck.poll);
    // glinting eyes
    for e in neck.eyes.map(w) {
        f.add(Sphere(e + (e - poll) * 0.02, rf(0.46)), 0.06);
    }

    // the plaid: an offset shell of the hide over the left shoulder and flank, with a torn outline
    let pc = w(v(4.3 * s, y0 - 3.0 * s, g + 15.0 * s));
    let pr = m * rot(0.0, 0.0, 8.0);
    let region = Ellipsoid(pc, v(3.6, 6.0 * s, 3.6 * s), pr);
    let tear = Noise3::new(1.1, SEED + 4);
    let thick = fp(0.55, 0.75);
    // tartan sett: crossing grooves in the cloth's own frame (y along the body, z up)
    let (gw, gd) = (fp(0.16, 0.28), fp(0.16, 0.12));
    f.map(|p, d| {
        if d.abs() >= 1.2 || p[0] <= 1.0 {
            return d;
        }
        let rd = region.at(p) + 0.35 * tear.at(p);
        let cloth = (d - thick).max(rd);
        let l = pr.inv(p - pc);
        let groove = |off: f64, ax: usize| (modulo(l[ax] + off, 1.9) - 0.95).abs() - (0.95 - gw) > 0.0;
        let cut = [(0.0, 1), (0.0, 2), (0.62, 1), (0.62, 2)].into_iter().any(|(off, ax)| groove(off, ax));
        if cut && rd < -0.4 && cloth < 0.05 {
            d.min((d - (thick - gd)).max(rd))
        } else {
            d.min(cloth)
        }
    });
    let mut fops = Vec::new();
    // a torn strip hanging free from the lower edge, lying against the flank
    let a = w(v(4.6 * s, y0 - 1.2 * s, g + 12.4 * s));
    if let Some(tp) = f.surface_point(v(0.0, a[1], a[2]), v(1.0, 0.0, 0.0), 12.0) {
        let q = [tp + v(-0.2, 0.0, 0.0), tp + v(0.15, 0.6, -2.2), tp + v(0.35, 1.4, -4.4)];
        fops.push(add(Tube::new(&q, &[rf(0.62), rf(0.55), rf(0.45)], false), 0.25));
    }

    // bladderwrack mane: fronds streaming back off the crest, with pairs of air bladders
    let crest: Vec<V3> = neck.crest.iter().map(|&q| w(q)).collect();
    let rb = fp(0.42, 0.55);
    for (i, &c) in crest.iter().enumerate().skip(1) {
        let t = i as f64 / (crest.len() as f64 - 1.0);
        for sx in [-1.0, 1.0] {
            let ln = rng.uniform(4.6, 6.6) * (1.05 - 0.25 * t);
            let back = v(sx * 0.55, 1.0, -0.15 - 0.3 * t).unit();
            let p0 = c + v(sx * 0.4, 0.0, 0.2);
            let p1 = p0 + back * ln * 0.5 + v(0.0, 0.0, 0.6);
            let p2 = p0 + back * ln + v(sx * 0.8, 0.0, -1.4);
            fops.push(add(Tube::new(&[p0, p1, p2], &[0.62, 0.5, rf(0.38)], false), 0.25));
            for b in [p0 + (p1 - p0) * 0.9, p1 + (p2 - p1) * 0.6] {
                fops.push(add(Ellipsoid(b, v(rb * 1.25, rb * 1.6, rb * 1.1), M3::ID), 0.1));
            }
        }
    }
    // forelock
    let fl = [poll + v(0.0, -0.2, 0.6), poll + v(0.4, -1.6, 0.1), poll + v(0.6, -2.0, -1.8)];
    fops.push(add(Tube::new(&fl, &[0.62, 0.5, rf(0.38)], false), 0.2));
    fops.push(add(Ellipsoid(fl[1], v(rb * 1.2, rb * 1.5, rb * 1.1), M3::ID), 0.1));
    // kelp tail: ribbons trailing back into the wave
    let tr = w(dock);
    for j in 0..4 {
        let sp = (j as f64 - 1.5) * 0.8;
        let q = [tr, tr + v(sp, 2.2, 0.4), tr + v(sp * 1.5, 4.4, -0.4), tr + v(sp * 2.0, 6.6, -2.6)];
        fops.push(add(Tube::new(&q, &[0.9, 0.75, 0.6, 0.55], false), 0.3));
    }
    // clusters of barnacles, none on the plaid
    for _ in 0..16 {
        let sx = rng.choice(&[-1.0, 1.0]);
        let q = w(v(sx * 4.0 * s, y0 + rng.uniform(-7.5, 6.0) * s, g + rng.uniform(12.0, 18.0) * s));
        if sx > 0.0 && (q - pc).len() < 7.0 {
            continue;
        }
        let Some(tp) = f.surface_point(v(0.0, q[1], q[2]), v(sx, 0.0, 0.0), 12.0) else { continue };
        let nrm = v(sx, 0.0, 0.2);
        for _ in 0..rng.integers(2, 4) {
            let o = tp + v(0.0, rng.uniform(-0.9, 0.9), rng.uniform(-0.9, 0.9));
            let r = rng.uniform(0.45, 0.7);
            fops.push(add(Sphere(o + nrm * 0.1, r), 0.12));
            fops.push(sub(Sphere(o + nrm.unit() * (r + 0.05), r * 0.42), 0.05)); // its open top
        }
    }
    f.apply_each(&fops);
    f.floor(h - 0.6);
    f.within(r_top - 0.4);
    let head_top = (poll[2] + 1.2).max(crest[crest.len() - 1][2] + 1.0) - h;
    let horse = largest(f.to_solid()?);

    // the sea, which ends at a wavy shore line
    let wn = Arc::new(Noise3::new(0.9, SEED + 9));
    let water = relief(&wn, 0.2, V3::splat(1.0));
    let sea = move |p: V3| {
        let top = sea_top(p[0], p[1], h) + water(p);
        let shore = -(p[1] + 9.0 + 1.6 * (p[0] * 0.35).sin());
        ((p[2] - top) * 0.8).max(shore).max(h - 1.0 - p[2])
    };
    let mut gops = vec![add(Func(sea, v(-r, -12.0, h - 1.0), v(r, r, h + 8.0)), 0.0)];
    // breaking wave: an arc round behind the hindquarters, highest straight behind, its lip curling in over the croup
    let wc = v(0.0, hips[1] - 1.0, 0.0);
    for (j, deg) in linspace(18.0, 162.0, 13).enumerate() {
        let th = deg.to_radians();
        let (x, y) = (wc[0] + 11.5 * th.cos(), wc[1] + 11.5 * th.sin());
        let hgt = 3.4 + 2.6 * th.sin().powi(2);
        let zc = sea_top(x, y, h) + hgt - 1.6;
        let inward = v(wc[0] - x, wc[1] - y, 0.0).unit();
        let swell = Ellipsoid(v(x, y, zc), v(2.8, 2.8, hgt * 0.75), rot(0.0, 0.0, deg));
        gops.push(add(Displace(swell, relief(&wn, 0.25, V3::splat(1.7)), 0.3), 1.4));
        let top = v(x, y, zc + hgt * 0.6);
        let lip = top + inward * 2.0 + v(0.0, 0.0, 0.7);
        let curl = [top - inward * 0.6, lip, lip + inward + v(0.0, 0.0, -1.3)];
        gops.push(add(Tube::new(&curl, &[1.3, 0.95, rf(0.65)], false), 0.6));
        // foam curds on the crest
        if j % 2 == 0 {
            gops.push(add(Sphere(lip + UP * 0.5, 0.9), 0.4));
        }
    }
    // foam where the barrel and chest break the surface
    for _ in 0..26 {
        let sx = rng.choice(&[-1.0, 1.0]);
        let y = rng.uniform(-6.0, 9.0);
        let x = sx * rng.uniform(4.6, 7.4);
        let r = rng.uniform(0.7, 1.3);
        gops.push(add(Ellipsoid(v(x, y, sea_top(x, y, h) + 0.2), v(r * 1.3, r * 1.1, r * 0.7), M3::ID), 0.5));
    }
    // shingle and rocks on the shore
    for _ in 0..30 {
        let x = rng.uniform(-20.0, 20.0);
        let y = rng.uniform(-22.0, -10.0);
        if x * x + y * y > (r_top - 2.0).powi(2) {
            continue;
        }
        let r = rng.uniform(0.5, 1.1);
        let m = rot(0.0, 0.0, rng.uniform(0.0, 180.0));
        gops.push(add(Ellipsoid(v(x, y, h + 0.1), v(r * 1.3, r, r * 0.6), m), 0.2));
    }
    for (x, y, radii, seed) in [(-15.5, -12.5, v(3.0, 2.4, 2.4), 111), (16.0, -11.0, v(2.2, 1.9, 1.6), 115)] {
        let n = Noise3::new(1.5, seed);
        let crag = move |p: V3| 0.5 * n.at(p) - 0.2 * n.at(p * 1.8).abs();
        gops.push(add(Displace(Ellipsoid(v(x, y, h + 0.3), radii, M3::ID), crag, 0.6), 0.4));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.14), 0.8);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(largest(base.union(&ground.to_solid()?).union(&horse)), &[("head_top", head_top)])
}
