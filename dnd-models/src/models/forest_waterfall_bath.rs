//! Forest Treetop Village (#314): Waterfall Bathhouse (`forest_waterfall_bath`, #327).
//!
//! An open-air bath under a waterfall, 2x2 squares (50.8 x 50.8 mm), two prints:
//!
//!     bath - moss plate. Along the back a cliff of bedded, jointed rock blocks, textured on all four sides, with
//!            moss cushions, ferns, and leafy vines and roots hanging down it. A stream wells up behind its crest and
//!            drops in two steps on the right: from the lip to a ledge basin, round a boulder, and on into the
//!            pool, with foam at both plunges and rings spreading over the water inside a rim of rounded
//!            stones. Two drifts of steam rise from the pool. At the front left stands the changing
//!            pavilion: four living-wood posts with locating pins, a plank floor that runs on behind it as the
//!            bathing deck, a 12 mm doorway with a curtain drawn aside, a woven bamboo panel beside the door,
//!            a bench with folded towels, and a low bamboo screen with a towel over it on the pool side; on the
//!            deck a stool, a bucket and a ladle. A tall plank screen closes the left side; the front and the right
//!            side of the pool have only a low woven bamboo fence, so the fall is seen from the table edge.
//!     roof - the removable pavilion roof: a 45-degree hip roof clad in overlapping leaf-shaped shingles
//!            with raised midribs, rolls along the hips and the ridge, acorn finials and a fascia band. The
//!            sockets for the post pins are inside the roof's own thickness.
//!
//! Second detail pass (#51): new layout with the pavilion to one side and the fall in view, the cliff and the water
//! modelled as signed-distance fields instead of hulled ellipsoids.
//!
//! Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::forest::{grove_plate, PH};
use crate::kits::village::{arange, at, bx, chain, cone, cyl, diff, hull, revolve, rod, section, solid, sphere, union, CLEAR};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf_shingle};
use crate::kits::village_walls::planks;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// pavilion post grid
const PX0: f64 = -20.6;
/// pavilion post grid
const PX1: f64 = 0.4;
/// pavilion post grid
const PY0: f64 = -20.6;
/// pavilion post grid
const PY1: f64 = -7.0;
/// cx, cy, rx, ry
const POOL: [f64; 4] = [11.0, -6.6, 11.2, 11.4];
const H: f64 = 25.4;
/// rock and water stay just inside the plate edge
const E: f64 = 25.1;
/// water level on the ledge and at the lip
const ZL: f64 = 18.5;
/// center line of the fall
const XF: f64 = 11.0;
/// water level on the ledge and at the lip
const ZT: f64 = 36.0;
/// pool water surface
const ZW: f64 = 3.8;
/// deck and pavilion floor
const ZD: f64 = 3.0;
/// locating pin height
const PIN: f64 = 1.3;
/// eave / post-top height
const ZE: f64 = 37.0;
/// post radius
const PR: f64 = 1.8;
/// tall side screen (outer face at -SX)
const SX: f64 = 21.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    Ok(Built { pieces: vec![("bath", bath(cfg, 327)), ("roof", roof(cfg))], info: Vec::new() })
}

/// y of the water's front face at height z: a drop from the lip to the ledge, the ledge, and a drop to the pool.
fn fall_front(z: f64) -> f64 {
    let part = |t: f64| t.clamp(0.0, 1.0);
    let upper = 11.6 - 2.2 * part((ZT - z) / (ZT - ZL)).powf(0.6);
    let lower = 5.6 - 2.6 * part((ZL - z) / (ZL - PH)).powf(0.6);
    lower + (upper - lower) * part((z - ZL + 0.2) / 0.8)
}

/// The rock and the falling water as one field. Returns (solid, field).
fn cliff(cfg: &Cfg, rng: &mut Rng, seed: i64) -> (Manifold, Field) {
    use crate::sdf::Prim;
    /// Relief of bedded, jointed rock. Every bed is broken into blocks of its own by joints at random spacings along the
    /// face, each standing in or out by its own amount. The joints run straight into the rock: joints that slant behind the
    /// face leave thin lips and loose flakes.
    struct Strata {
        warp: Noise2,
        edges: Vec<f64>,
        /// middle and offset of the blocks of each bed
        blocks: Vec<Vec<(f64, f64)>>,
        w: f64,
    }
    impl Strata {
        fn new(cfg: &Cfg, rng: &mut Rng, seed: u64) -> Strata {
            let mut edges = vec![-4.0];
            while edges[edges.len() - 1] < 60.0 {
                edges.push(edges[edges.len() - 1] + rng.uniform(2.6, 5.6));
            }
            let mut blocks = Vec::new();
            for _ in 1..edges.len() {
                let mut at = Vec::new();
                for (a, b, face) in [(-34.0, 32.0, 0.0), (-34.0, 32.0, 1000.0), (-6.0, 34.0, 2000.0), (-6.0, 34.0, 3000.0)] {
                    let shift = face + rng.uniform(0.0, 5.0);
                    at.extend(arange(a, b, 6.2).into_iter().map(|t| t + shift));
                }
                at.iter_mut().for_each(|t| *t += rng.uniform(-2.5, 2.5));
                let (off, all) = (rng.uniforms(-1.0, 1.0, at.len()), rng.uniform(-0.35, 0.35));
                blocks.push(at.into_iter().zip(off.into_iter().map(|o| o + all)).collect());
            }
            Strata { warp: Noise2::new(17.0, seed), edges, blocks, w: cfg.pick(0.45, 0.6) }
        }
        /// Offset and crack depth in mm.
        fn at(&self, p: V3) -> (f64, f64) {
            let ([x, y, z], e) = (p.0, &self.edges);
            let zz = z + 1.3 * self.warp.at(x, y) + 0.035 * x;
            let bed = e.partition_point(|&t| t < zz).clamp(1, e.len() - 1) - 1;
            let dz = (zz - e[bed]).min(e[bed + 1] - zz); // distance to the bedding plane
                                                         // position along the nearest face: front, back (+1000), right (+2000) or left (+3000)
            let u = if E - x.abs() < (y - 8.5).min(E - y) {
                y + if x > 0.0 { 2000.0 } else { 3000.0 }
            } else if y < 16.5 {
                x
            } else {
                x + 1000.0
            };
            let (mut near, mut next, mut off) = (f64::MAX, f64::MAX, 0.0);
            for &(t, o) in &self.blocks[bed] {
                let d = (t - u).abs();
                if d < near {
                    (next, near, off) = (near, d, o);
                } else if d < next {
                    next = d;
                }
            }
            let open = |d: f64| (1.0 - d / self.w).clamp(0.0, 1.0);
            let crack = open(dz).max(0.85 * open(0.5 * (next - near)));
            // blocks and joints fade out at the corners, where two faces would cut a narrow block into a sliver
            let corner = (x.abs() - 22.8).hypot(y - 10.5).min((x.abs() - 22.8).hypot(y - 23.0));
            let keep = ((corner - 0.8) / 2.5).clamp(0.25, 1.0);
            (off * keep, 0.7 * crack * if dz < self.w { 1.0 } else { keep })
        }
    }
    let seed = seed as u64;
    let mut f = Field::new(v(-H - 1.0, 0.5, PH - 0.4), v(H + 1.0, H + 1.0, 50.0), cfg.vox(cfg.pick(0.27, 0.3)));
    let strata = Strata::new(cfg, rng, seed);
    let (grit, lumps) = (Noise3::new(1.7, seed + 1), Noise3::new(4.0, seed + 2));
    let (crest_l, crest_r) = (Noise2::new(6.0, seed + 3), Noise2::new(5.0, seed + 4));
    let (width, braid, drops) = (Noise2::new(5.0, seed + 5), Noise2::new(4.0, seed + 7), Noise3::new(1.0, seed + 6));
    // boulders beside and in the fall
    let boulders = [
        (v(XF - 5.6, 7.4, 18.6), v(2.6, 2.6, 2.3)),
        (v(XF + 5.7, 7.6, 17.6), v(2.4, 2.4, 2.7)),
        (v(XF - 5.0, 13.0, ZT + 0.2), v(1.9, 2.8, 1.8)),
        (v(XF + 5.0, 13.2, ZT), v(1.8, 2.6, 1.7)),
        (v(XF - 6.6, 5.6, 4.0), v(3.0, 2.6, 3.8)),
        (v(XF + 6.9, 6.0, 3.6), v(3.0, 2.6, 3.6)),
    ]
    .map(|(c, r)| Ellipsoid(c, r, M3::ID));
    let split = Ellipsoid(v(XF + 0.9, 5.0, ZL - 0.3), v(1.4, 1.6, 1.8), M3::ID); // the boulder that parts the lower fall
    let (amp, pitch) = (cfg.pick(0.28, 0.32), cfg.pick(1.15, 1.75));
    let part = |t: f64| t.clamp(0.0, 1.0);
    f.map(|p, _| {
        let [x, y, z] = p.0;
        let from_fall = (x - XF).abs();
        let (off, crack) = strata.at(p);
        let fine = 0.26 * grit.at(p) + 0.5 * lumps.at(p);
        // crest: high on the left, a saddle for the stream, a lower shoulder on the right; broken into steps
        let top = if x > XF {
            37.8 - 0.75 * (x - XF - 5.0).max(0.0) + 2.0 * crest_r.at(x, y)
        } else {
            41.5 - 0.12 * (x + 12.0).abs() + 2.2 * crest_l.at(x, y)
        };
        let top = top - 0.55 * (9.5 - y).max(0.0);
        // front face: battered, standing forward either side of the fall and back behind it
        let in_fall = part(1.0 - (from_fall - 3.6) / 1.6);
        let front = fall_front(z);
        let face = 8.6 + 0.10 * (z - PH) - 1.2 * (-((x - XF) / 9.0).powi(2)).exp() + 1.6 * part((-x - 8.0) / 14.0);
        let face = face * (1.0 - in_fall) + (front + 1.1) * in_fall;
        let ledge = (from_fall - 6.6 + 0.12 * (z - 10.0)).max(4.6 - y + 0.12 * (z - PH)).max(z - ZL + 0.9).max(y - 15.0);
        let mut rock = smax(face - y, y - (E - 0.9 - 0.07 * (z - PH)), 1.2);
        rock = smax(rock, x.abs() - (E - 0.9 - 0.06 * (z - PH)), 1.2);
        rock = smin(smax(rock, 0.8 * (z - top), 1.2), ledge, 0.8);
        for b in &boulders {
            rock = smin(rock, b.at(p), 0.3);
        }
        let calm = 1.0 - 0.75 * in_fall; // quieter blocks behind the water
        let edge = part((top - z - 0.8) / 2.5); // no overhanging flakes along the crest
        rock += (crack - 0.95 * off * edge - 1.25 * fine) * calm;
        // channel for the stream, open towards the lip and closed at the back
        let chan = (from_fall - 3.7).max(y - 20.0).max(ZT - 0.8 - z);
        rock = smax(rock, -chan, 0.5);
        // water: a sheet with streaks that braid down the face, the stream above and the ledge basin
        let half = 3.3 + 0.9 * part((ZT - z) / (ZT - PH)) + 0.5 * width.at(z, 0.0);
        let bent = x + 0.5 * (0.33 * z + 0.5).sin() * part((ZT - z) / 8.0);
        let grow = part((ZT - z) / 2.5);
        let mut streak = 0.45 * amp * (2.0 * PI * (bent + 0.5 * braid.at(x, z / 3.0)) / pitch).sin() * grow;
        streak += 1.5 * amp * drops.at(v(bent / (0.62 * pitch), 0.0, z / 5.5)) * grow;
        let level = if y > fall_front(ZT) - 0.4 { ZT } else { 100.0 } - 0.4 * (13.0 - y).clamp(0.0, 2.0);
        let level = level + 0.13 * (2.0 * PI * (y + 0.6 * x.cos()) / 2.0).sin();
        let sheet = smax((front - y) * 0.8 - 0.8 * streak, from_fall - half, 0.7);
        let sheet = smax(sheet, z - level, 0.7).max(y - 20.6);
        smin(smin(rock, sheet, 0.15), split.at(p) - 1.2 * fine, 0.3)
    });
    // foam at the two plunges
    let mut foam = Vec::new();
    for (zc, yc, wx) in [(ZL + 0.3, 7.9, 3.4), (ZW + 0.2, 2.9, 4.3)] {
        for _ in 0..20 {
            let r = rng.uniform(0.7, 1.3);
            let c = v(XF + rng.uniform(-wx, wx), yc + rng.uniform(-1.1, 1.0), zc + rng.uniform(-0.2, 0.7));
            foam.push(add(Ellipsoid(c, v(r, r, 0.85 * r), M3::ID), 0.15));
        }
    }
    f.apply_ops(&foam);
    // moss cushions on the crest and the ledges, each a clump of small bumps
    let mut moss = Vec::new();
    for (px, py, r) in [
        (-20.0, 13.0, 2.8),
        (-15.0, 18.0, 3.4),
        (-9.0, 12.0, 2.6),
        (-3.5, 17.0, 3.2),
        (2.0, 12.5, 2.2),
        (-22.0, 21.0, 2.4),
        (17.5, 13.0, 2.4),
        (21.0, 19.0, 2.8),
        (15.5, 21.0, 2.4),
        (XF - 5.6, 7.0, 1.6),
        (XF + 5.8, 7.4, 1.5),
    ] {
        let above = |x: f64, y: f64| f.surface_point(v(x, y, 12.0), v(0.0, 0.0, 1.0), 40.0);
        let Some(q) = above(px, py) else { continue };
        for _ in 0..(12.0 + 9.0 * r) as usize {
            let (a, t) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.0).sqrt());
            let (mx, my) = (px + r * t * a.cos(), py + 0.8 * r * t * a.sin());
            if mx.abs() > E - 1.8 || my > E - 1.8 {
                continue;
            }
            if let Some(s) = above(mx, my).filter(|s| (s[2] - q[2]).abs() < 1.8) {
                let br = rng.uniform(0.55, 0.9);
                moss.push(add(Ellipsoid(v(mx, my, s[2] + 0.5 * (1.0 - t)), v(br, br, 0.75 * br), M3::ID), 0.45));
            }
        }
    }
    f.apply_ops(&moss);
    f.map(|p, d| d.max(p[0].abs().max(p[1]) - E).max(PH - 0.3 - p[2]));
    f.fill_voids();
    let rock = f.to_solid().expect("the surface of the field is closed").simplify(0.012);
    (rock, f)
}

fn u(v_: V3) -> V3 {
    v_ / v_.len()
}

/// Fan of arching fronds from c between azimuths a0 and a1 (degrees): a midrib with pairs of leaflets
/// that shorten towards the tip (FDM: plain pointed blades).
fn fern(cfg: &Cfg, c: [f64; 3], a0: f64, a1: f64, n: i64, reach: f64, rise: f64) -> Manifold {
    let lt = cfg.pick(0.7, 1.5);
    let mut parts =
        vec![at(&sphere(0.9, cfg.seg(16)), V3(c)), cone(c[0], c[1], PH - 0.3, 1.5, 0.8, c[2] - PH + 0.3, cfg.seg(16))];
    let c = V3(c);
    for k in 0..n {
        let a = (a0 + (a1 - a0) * k as f64 / (n - 1).max(1) as f64).to_radians();
        let (d, w) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let spot = |t: f64| -> V3 { c + d * reach * t + v(0.0, 0.0, rise * (PI * 0.72 * t).sin()) };
        let m = 8;
        if cfg.fdm {
            for i in 0..m - 1 {
                let bl = [i as f64 / (m as f64 - 1.0), (i as f64 + 1.0) / (m as f64 - 1.0)]
                    .into_iter()
                    .map(|u_| {
                        at(
                            &sphere(1.0, cfg.seg(12))
                                .scale(0.5, (1.25 * (PI * (0.2 + 0.8 * u_)).sin()).max(0.55), lt / 2.0)
                                .rotate(0.0, 0.0, a.to_degrees()),
                            spot(u_),
                        )
                    })
                    .collect::<Vec<_>>();
                parts.push(hull(&bl));
            }
            continue;
        }
        parts.push(chain(&linspace(0.0, 1.0, m).map(|t| spot(t)).collect::<Vec<_>>(), &vec![0.38; m], cfg.seg(10)));
        for i in 1..m {
            let t = i as f64 / m as f64;
            let ln = 1.55 * (PI * (0.25 + 0.68 * t)).sin() + 0.15;
            for s in [-1.0, 1.0] {
                let e = u(w * s + d * 0.55 + v(0.0, 0.0, -0.12));
                let b0 = at(&sphere(0.36, cfg.seg(10)), spot(t));
                let b1 = at(&sphere(0.31, cfg.seg(10)), spot(t) + e * ln);
                parts.push(hull(&[b0, b1]));
            }
        }
    }
    union(&parts)
}

/// Leafy vines and bare roots hanging down the front and back of the cliff, following the rock, and ferns.
fn greenery(cfg: &Cfg, f: &Field, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    let lt = cfg.pick(0.75, 1.5);
    let mut strand = |x0: f64, z0: f64, l: f64, side: f64, r: f64, leaves: bool| {
        let (from, dy) = if side < 0.0 { (0.6, 1.0) } else { (H + 0.9, -1.0) };
        let ph = rng.uniform(0.0, 6.28);
        let mut run: Vec<V3> = Vec::new();
        for t in arange(0.0, l, 0.9) {
            let (x, z) = (x0 + 0.9 * (0.42 * t + ph).sin() + 0.05 * t, z0 - t);
            let mut inward = (0..200).map(|i| v(x, from + dy * 0.1 * i as f64, z));
            let Some(q) = inward.find(|&q| f.sample(q) < 0.0).filter(|_| z >= PH + 1.0) else { continue };
            // past a corner or an overhang: end here
            if run.last().is_some_and(|b| (q[1] - b[1]).abs() > 2.2) {
                break;
            }
            run.push(q + v(0.0, dy * 0.15 * r, 0.0));
        }
        if run.len() < 5 {
            return;
        }
        let rough = run.clone();
        for i in 1..run.len() - 1 {
            let mean = (rough[i - 1][1] + rough[i + 1][1]) / 2.0;
            run[i][1] = if side < 0.0 { rough[i][1].min(mean) } else { rough[i][1].max(mean) };
        }
        run.iter_mut().for_each(|p| p[1] = p[1].min(E - r));
        let rs: Vec<f64> = (0..run.len()).map(|i| r * (1.0 - 0.25 * i as f64 / run.len() as f64)).collect();
        parts.push(chain(&run, &rs, cfg.seg(10)));
        if !leaves {
            return;
        }
        for i in (1..run.len() - 1).step_by(2) {
            for s in [-1.0, 1.0] {
                let c = run[i] + v(s * 0.95, -0.1 * dy, -0.25);
                // not in the air past a corner
                if c[0].abs() < E - 1.2 && c[1] < E - lt / 2.0 && f.sample(c) < cfg.pick(0.35, 0.15) {
                    let leaf = sphere(1.0, cfg.seg(12)).scale(1.15, lt / 2.0, 0.68).rotate(0.0, s * 40.0, 0.0);
                    parts.push(at(&leaf, c));
                }
            }
        }
    };
    let (vine, root) = (cfg.pick(0.45, 0.75), cfg.pick(0.6, 0.85));
    for (x0, z0, l) in [(-19.5, 38.0, 15.0), (-13.0, 39.0, 22.0), (-6.5, 39.0, 17.0), (1.2, 38.0, 23.0), (18.8, 33.0, 14.0)] {
        strand(x0, z0, l, -1.0, vine, true);
    }
    for (x0, z0, l) in
        [(-18.0, 38.0, 18.0), (-9.0, 38.0, 25.0), (-1.0, 39.0, 13.0), (6.0, 38.0, 20.0), (13.5, 36.0, 14.0), (20.0, 32.0, 19.0)]
    {
        strand(x0, z0, l, 1.0, vine, true);
    }
    for (x0, z0, l) in [(-16.3, 39.0, 12.0), (-10.0, 39.0, 15.0), (3.6, 37.0, 9.0)] {
        strand(x0, z0, l, -1.0, root, false);
    }
    for (x0, z0, l) in [(-14.0, 38.0, 14.0), (2.5, 38.0, 16.0), (16.8, 34.0, 11.0)] {
        strand(x0, z0, l, 1.0, root, false);
    }
    union(&parts)
}

/// Water with rings spreading from the fall, a rim of rounded stones and two steps down into it.
fn pool(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [cx, cy, rx, ry] = POOL;
    let mut f =
        Field::new(v(cx - rx - 3.5, cy - ry - 3.5, PH - 0.4), v(H, cy + ry + 3.0, PH + 6.0), cfg.vox(cfg.pick(0.22, 0.28)));
    let (lam, amp) = (cfg.pick(1.9, 2.6), cfg.pick(0.17, 0.22));
    let chop = Noise2::new(2.6, 5);
    f.map(|p, _| {
        let [x, y, z] = p.0;
        let r = (x - XF).hypot(y - 3.2);
        let wave = amp * (2.0 * PI * (r - 0.25 * (0.8 * x).sin()) / lam).sin() * (-r / 14.0).exp() + 0.08 * chop.at(x, y);
        // the outline: < 1 inside a softly irregular oval
        let (u, w) = ((x - cx) / rx, (y - cy) / ry);
        let a = w.atan2(u);
        let edge = u.hypot(w) / (1.0 + 0.035 * (3.0 * a + 1.0).sin() + 0.02 * (5.0 * a).sin());
        (0.9 * (z - ZW - wave)).max((edge - 1.03) * rx)
    });
    let mut stones = Vec::new();
    let mut a: f64 = 0.0;
    while a < 2.0 * PI - 0.12 {
        let s = rng.uniform(1.5, 2.35);
        a += 0.88 * s / rx;
        let (px, py) = (cx + (rx + 0.45) * a.cos(), cy + (ry + 0.45) * a.sin());
        // no rim stones under the fall
        if !(py > 1.5 && (px - XF).abs() < 5.2) {
            let c = v(px, py, ZW - 0.2 + rng.uniform(-0.2, 0.35));
            let turn = rot(0.0, 0.0, a.to_degrees() + 90.0 + rng.uniform(-15.0, 15.0));
            stones.push(add(Ellipsoid(c, v(1.05, 0.85, 0.72) * s, turn), 0.12));
        }
        a += 0.88 * s / rx;
    }
    // steps from the deck into the water
    for (c, w) in [(v(1.9, -1.8, ZD + 0.1), 2.1), (v(4.6, -2.6, ZW + 0.05), 2.0)] {
        stones.push(add(Ellipsoid(c, v(w, w * 0.85, 0.75), M3::ID), 0.12));
    }
    f.apply_ops(&stones);
    let grain = Noise3::new(1.6, 77);
    f.map(|p, d| (d - 0.10 * grain.at(p)).max(p[0].abs() - E).max(PH - 0.3 - p[2]));
    f.fill_voids();
    solid(f).simplify(0.01)
}

/// Two drifts of steam: slender strands rising side by side from the water in the same slow wave, tapering
/// to a point at different heights.
fn steam(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let dx = cfg.pick(1.75, 2.3);
    let (ra, rb) = (cfg.pick(0.72, 0.9), cfg.pick(0.4, 0.62));
    for (x, y, hs, yaw) in [(5.0, -11.6, vec![5.6, 7.6], 12.0), (17.6, -9.6, vec![6.4, 9.4, 7.4], -14.0)] {
        let mut parts = vec![sphere(1.0, cfg.seg(24)).scale(0.5 * dx * hs.len() as f64 + 0.7, 1.5, 0.8)];
        for (i, h) in hs.iter().copied().enumerate() {
            let u_ = (i as f64 - (hs.len() as f64 - 1.0) / 2.0) * dx;
            let pts = linspace(0.0, h, 20)
                .map(|z| v(u_ + 0.6 * (2.0 * PI * z / 5.2).sin(), 0.15 * modulo(i as f64, 2.0), z))
                .collect::<Vec<_>>();
            parts.push(chain(
                &pts,
                &(0..20).map(|k| ra + (rb - ra) * (k as f64 / 19.0).powf(1.5)).collect::<Vec<_>>(),
                cfg.seg(14),
            ));
        }
        out.push(union(&parts).rotate(0.0, 0.0, yaw).translate(x, y, ZW - 0.1));
    }
    union(&out)
}

fn post(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, top: f64, r: f64, pin: bool, roots_: Option<&[f64]>) -> Manifold {
    let t = bark_trunk(cfg, x, y, PH - 0.3, top, &(|z: f64| r + 0.5 * (1.0 - (z - PH) / 6.0).max(0.0)), rng, 7, None);
    let turns: Vec<f64>;
    if let Some(roots_) = roots_ {
        turns = roots_.to_vec();
    } else {
        turns = (0..3).map(|k| rng.uniform(0.0, 360.0) + 120.0 * k as f64).collect::<Vec<_>>();
    }
    let mut parts = vec![t, buttress_roots(cfg, x, y, r, &turns, rng, PH + 3.0, 2.6, 2.0)];
    if pin {
        parts.push(cyl(x, y, top - 0.01, 0.9, PIN + 0.01, cfg.seg(16)));
    }
    union(&parts)
}

/// Plank screen along x (face toward -y), with a top rail.
fn screen_x(x0: f64, x1: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let t = 1.4;
    let p = planks(x0, x1, z0, z1, y - t / 2.0, y + t / 2.0, true, 2.4, 0.3);
    let rail = bx(x0, x1, y - t / 2.0 - 0.4, y + t / 2.0 + 0.4, z1 - 0.01, z1 + 1.2);
    union(&[p, rail])
}

/// Woven bamboo panel along x from 0 to L, centerd on y = 0: canes between two rails, each weaver passing
/// alternately before and behind the uprights. solid: a thin web closes the holes (FDM).
fn bamboo_panel(cfg: &Cfg, l: f64, z0: f64, z1: f64, solid: bool) -> Manifold {
    let r = cfg.pick(0.45, 0.7);
    let n = ((l / cfg.pick(1.9, 2.6)).round_ties_even() as i64).max(3);
    let xs = (0..n).map(|i| l * (i as f64 + 0.5) / n as f64).collect::<Vec<_>>();
    let mut parts = vec![bx(0.0, l, -0.75, 0.75, z0, z0 + 1.2), rod(v(0.0, 0.0, z1), v(l, 0.0, z1), 0.85, cfg.seg(16))];
    for x in xs.iter().copied() {
        parts.push(cyl(x, 0.0, z0, r, z1 - z0, cfg.seg(12)));
    }
    let zs = arange(z0 + 1.9, z1 - 1.0, cfg.pick(1.75, 2.3));
    for (j, z) in zs.iter().copied().enumerate() {
        let pts = [
            vec![v(0.0, 0.0, z)],
            xs.iter()
                .copied()
                .enumerate()
                .map(|(i, x)| v(x, (if (i + j) % 2 != 0 { 1.0 } else { -1.0 }) * 0.5, z))
                .collect::<Vec<_>>(),
            vec![v(l, 0.0, z)],
        ]
        .concat();
        parts.push(chain(&pts, &[r], cfg.seg(12)));
    }
    if solid {
        parts.push(bx(0.0, l, -0.6, 0.6, z0, z1));
    }
    union(&parts)
}

/// Doorway curtain drawn aside against the jamb at x (it hangs to the +x side), in folds, gathered by a cord.
fn curtain(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let zc = z0 + 0.48 * (z1 - z0);
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..3 {
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(z0, z1, 15) {
            let pinch = (-((z - zc) / 4.0).powi(2)).exp();
            let u_ = 0.4 + 0.8 * k as f64 * (1.0 - 0.6 * pinch) * (1.0 + 0.1 * (0.4 * z + k as f64).sin());
            pts.push(v(x + u_, y + (if k % 2 != 0 { 0.4 } else { -0.4 }) * (1.0 - 0.6 * pinch), z));
        }
        parts.push(chain(&pts, &[cfg.pick(0.62, 0.75)], cfg.seg(12)));
    }
    parts.push(sphere(1.0, cfg.seg(20)).scale(1.35, 1.3, 0.7).translate(x + 0.6, y, zc));
    union(&parts)
}

/// A towel folded over a rail along y at (x, zt), hanging against both faces of the screen below.
fn towel(cfg: &Cfg, y0: f64, y1: f64, x: f64, zt: f64, drop_out: f64, drop_in: f64) -> Manifold {
    let t = cfg.pick(0.75, 1.0);
    let (n, mut segs) = (9, Vec::new());
    for k in 0..n {
        let (ya, yb) = (y0 + (y1 - y0) * k as f64 / n as f64, y0 + (y1 - y0) * (k as f64 + 1.0) / n as f64 + 0.02);
        let w = 0.14 * (k as f64 * 2.1).sin();
        segs.extend([
            bx(x - 0.9 - t + w, x + 0.02, ya, yb, zt - drop_in, zt + 0.5),
            bx(x, x + 0.9 + t + w, ya, yb, zt - drop_out, zt + 0.5),
        ]);
        segs.push(&rod(v(x, ya, zt), v(x, yb, zt), 0.9 + t, cfg.seg(20)) ^ &bx(x - 3.0, x + 3.0, ya, yb, zt, zt + 4.0));
    }
    let bands = [0.8]
        .into_iter()
        .map(|z| {
            bx(
                x - 0.9 - t - 0.35,
                x + 0.9 + t + 0.35,
                y0,
                y1,
                zt - drop_in.min(drop_out) + z,
                zt - drop_in.min(drop_out) + z + cfg.pick(0.6, 0.9),
            )
        })
        .collect::<Vec<_>>();
    union(&[segs, bands].concat())
}

fn pavilion(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // roots kept out of the doorway and off the floor
    let mut parts =
        [(PX0, PY0, vec![150.0, 250.0]), (PX0, PY1, vec![180.0]), (PX1, PY0, vec![-62.0, 20.0]), (PX1, PY1, vec![60.0, -30.0])]
            .into_iter()
            .map(|(x, y, a)| post(cfg, x, y, rng, ZE, PR, true, Some(&a)))
            .collect::<Vec<_>>();
    // plank floor, running on behind the pavilion as the bathing deck up to the pool rim
    let gap = cfg.pick(0.35, 0.6);
    let y1 = 9.5;
    let deck = bx(PX0 - 0.6, PX1 + 1.0, PY0 + 0.6, y1, PH - 0.3, ZD);
    let [cx, cy, rx, ry] = POOL;
    let mut grooves = arange(PY0 + 2.8, y1 - 1.0, cfg.pick(2.2, 2.9))
        .into_iter()
        .map(|y| bx(-H, H, y - gap / 2.0, y + gap / 2.0, ZD - 0.4, ZD + 1.0))
        .collect::<Vec<_>>();
    // butt joints, staggered
    for (i, y) in arange(PY0 + 2.8, y1 - 1.0, cfg.pick(2.2, 2.9)).into_iter().enumerate() {
        let xj = [-14.0, -6.5, -10.5][i % 3];
        grooves.push(bx(xj - gap / 2.0, xj + gap / 2.0, y, y + cfg.pick(2.2, 2.9), ZD - 0.4, ZD + 1.0));
    }
    parts.push(diff(
        &deck,
        &[grooves, vec![cyl(0.0, 0.0, 0.0, 1.0, 9.0, cfg.seg(64)).scale(rx + 0.8, ry + 0.8, 1.0).translate(cx, cy, 0.0)]]
            .concat(),
    ));
    // tall plank screen on the left from the front post to the cliff, with a middle and an end post
    let scr = screen_x(-13.0, -PY0, 0.0, PH - 0.3, PH + 25.0).rotate(0.0, 0.0, -90.0).translate(-SX + 0.7, 0.0, 0.0);
    parts.extend([
        scr,
        post(cfg, PX0, 7.4, rng, PH + 27.5, PR, false, None),
        sphere(2.3, cfg.seg(24)).scale(1.0, 1.0, 0.75).translate(PX0, 7.4, PH + 27.8),
    ]);
    // front: a doorway 12 mm wide next to the right-hand post, a bamboo panel over planks beside it
    let dx = PX1 - PR - 14.6;
    let zs = ZD + 13.0;
    parts.push(screen_x(PX0, dx, PY0, PH - 0.3, zs));
    let pan = bamboo_panel(cfg, dx - PX0, zs + 0.6, ZE - 6.2, cfg.fdm).translate(PX0, PY0, 0.0);
    let jamb = bx(dx - 1.6, dx, PY0 - 0.9, PY0 + 0.9, PH - 0.3, ZE - 0.5);
    parts.extend([pan, jamb, curtain(cfg, dx - 1.45, PY0 - 1.05, PH - 0.2, ZE - 1.5)]);
    // beam frame at the eaves
    for y in [PY0, PY1] {
        parts.push(bx(PX0, PX1, y - 1.0, y + 1.0, ZE - 2.0, ZE));
    }
    for x in [PX0, PX1] {
        parts.push(bx(x - 1.0, x + 1.0, PY0, PY1, ZE - 2.0, ZE));
    }
    // 45-degree knee braces under the beams at the posts, clear of the doorway
    for (x, y, u_) in [
        (PX0, PY1, [1.0, 0.0]),
        (PX1, PY1, [-1.0, 0.0]),
        (PX0, PY1, [0.0, -1.0]),
        (PX1, PY1, [0.0, -1.0]),
        (PX1, PY0, [0.0, 1.0]),
        (PX0, PY0, [0.0, 1.0]),
    ] {
        let a = v(x + 1.0 * u_[0], y + 1.0 * u_[1], ZE - 6.0);
        parts.push(rod(a, a + v(5.0 * u_[0], 5.0 * u_[1], 5.0), 0.85, cfg.seg(14)));
    }
    // low bamboo screen on the pool side of the pavilion with a towel over it
    let zl = ZD + 9.5;
    parts.push(bamboo_panel(cfg, PY1 - PY0, ZD - 0.2, zl, cfg.fdm).rotate(0.0, 0.0, 90.0).translate(PX1, PY0, 0.0));
    parts.push(towel(cfg, -17.4, -12.6, PX1, zl, 6.4, 5.2));
    // bench along the left with folded towels
    let (bx0, bx1) = (PX0 + 1.0, PX0 + 5.0);
    parts.push(bx(bx0, bx1, PY0 + 3.0, PY1 - 2.4, ZD + 3.6, ZD + 4.6));
    for y in [PY0 + 4.2, -13.8, PY1 - 3.6] {
        parts.push(bx(bx0, bx1 - 0.4, y - 0.8, y + 0.8, ZD - 0.2, ZD + 3.61));
    }
    for i in 0..3 {
        parts.push(bx(
            bx0 + 0.7 + 0.1 * i as f64,
            bx1 - 0.5,
            -12.6 + 0.15 * i as f64,
            -10.4 - 0.1 * i as f64,
            ZD + 4.5 + 0.8 * i as f64,
            ZD + 5.15 + 0.8 * i as f64,
        ));
        parts.push(bx(bx0 + 1.0, bx1 - 0.8, -12.3, -10.7, ZD + 4.5, ZD + 5.3 + 0.8 * i as f64));
    }
    // stool, bucket and ladle on the deck
    let (sx, sy) = (-13.5, 2.2);
    parts.push(cyl(sx, sy, ZD + 2.6, 2.1, cfg.pick(0.9, 1.3), cfg.seg(32)));
    for a in [-1.0, 1.0] {
        parts.push(bx(sx + a - 0.6, sx + a + 0.6, sy - 1.5, sy + 1.5, ZD - 0.2, ZD + 2.7));
    }
    let (bx_, by, bi) = (-6.6, 1.0, cfg.pick(1.45, 1.15));
    let mut bucket = diff(&cone(bx_, by, ZD - 0.2, 1.9, 2.3, 4.2, cfg.seg(32)), &[cyl(bx_, by, ZD + 3.0, bi, 3.0, cfg.seg(32))]);
    // staves
    if !cfg.fdm {
        bucket = diff(
            &bucket,
            &(0..360)
                .step_by(30)
                .map(|a| bx(1.9, 3.0, -0.12, 0.12, ZD - 1.0, ZD + 5.0).rotate(0.0, 0.0, a as f64).translate(bx_, by, 0.0))
                .collect::<Vec<_>>(),
        );
    }
    let mut hoops = [[0.5, 2.2], [2.6, 2.42]]
        .into_iter()
        .map(|[z, r]| cyl(bx_, by, ZD + z, r, cfg.pick(0.6, 0.9), cfg.seg(32)))
        .collect::<Vec<_>>();
    hoops[1] = diff(&hoops[1], &[cyl(bx_, by, ZD, bi, 9.0, cfg.seg(32))]);
    parts.push(bucket);
    parts.extend(hoops);
    let (lx, ly) = (-10.2, -3.0);
    let ladle = diff(
        &cone(lx, ly, ZD - 0.2, cfg.pick(1.25, 1.75), cfg.pick(1.45, 1.9), 1.9, cfg.seg(24)),
        &[cyl(lx, ly, ZD + 1.0, 0.8, 2.0, cfg.seg(24))],
    );
    parts.extend([ladle, bx(lx + 0.9, lx + 6.2, ly - cfg.pick(0.4, 0.55), ly + cfg.pick(0.4, 0.55), ZD - 0.2, ZD + 1.0)]);
    // sandals side by side inside the doorway, a stone step in front of it
    for x in [-8.6, -6.4] {
        parts.push(cyl(0.0, 0.0, 0.0, 1.0, 0.75, cfg.seg(24)).scale(0.75, 1.5, 1.0).translate(x, -17.2, ZD - 0.05));
        parts.push(rod(v(x - 0.55, -17.5, ZD + 0.75), v(x + 0.55, -17.5, ZD + 0.75), cfg.pick(0.35, 0.5), cfg.seg(10)));
    }
    let step = hull(&[
        bx(dx + 1.4, PX1 - PR - 1.0, -24.6, PY0 + 0.7, PH - 0.3, PH + 0.5),
        bx(dx + 1.7, PX1 - PR - 1.3, -24.3, PY0 + 0.7, PH, PH + 0.8),
    ]);
    parts.push(step);
    // low bamboo fence round the front and the right side of the pool
    let (fx, fy) = (23.3, -21.6);
    let zf = PH + 8.0;
    parts.push(bamboo_panel(cfg, fx - PX1 - 0.5, PH - 0.3, zf, cfg.fdm).translate(PX1 + 0.5, fy, 0.0));
    parts.push(bamboo_panel(cfg, 6.8 - fy, PH - 0.3, zf, cfg.fdm).rotate(0.0, 0.0, 90.0).translate(fx, fy, 0.0));
    for [x, y] in [[fx, fy], [12.0, fy], [fx, -7.4], [fx, 6.0]] {
        parts.extend([
            cyl(x, y, PH - 0.3, 1.2, zf - PH + 1.9, cfg.seg(20)),
            sphere(1.35, cfg.seg(20)).scale(1.0, 1.0, 0.75).translate(x, y, zf + 1.6),
        ]);
    }
    union(&parts)
}

fn bath(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let keep = [
        {
            let mut list = Vec::new();
            for x in [PX0, PX1] {
                for y in [PY0, PY1] {
                    list.push([x, y, 3.0]);
                }
            }
            list
        },
        vec![[POOL[0], POOL[1], 13.5], [-6.0, -23.0, 5.5]],
    ]
    .concat();
    let plate = grove_plate(cfg, H, H, &mut rng, &keep, 40.0, 26.0);
    let (rock, f) = cliff(cfg, &mut rng, seed);
    let ferns = vec![
        fern(cfg, [-2.0, 6.2, ZD - 0.1], -170.0, -40.0, 5, 5.2, 3.6),
        fern(cfg, [-2.0, 6.6, ZD + 0.5], -135.0, -75.0, 2, 3.4, 5.4),
        fern(cfg, [-15.6, 7.2, ZD - 0.1], -165.0, -15.0, 5, 5.2, 3.6),
        fern(cfg, [-15.6, 7.6, ZD + 0.5], -115.0, -55.0, 2, 3.4, 5.4),
        fern(cfg, [20.4, 3.6, PH + 1.6], -185.0, -80.0, 4, 4.4, 3.4),
    ];
    let parts = [vec![plate, rock, greenery(cfg, &f, &mut rng), pool(cfg, &mut rng), steam(cfg), pavilion(cfg, &mut rng)], ferns]
        .concat();
    // roots trimmed at the plate edge
    let m = &union(&parts) ^ &bx(-H, H, -H, H, -1.0, 100.0);
    // drops flakes the crack pattern cut loose
    union(&m.decompose().into_iter().filter(|p| p.volume() > 5.0).map(|p| p).collect::<Vec<_>>())
}

/// Half profile (r, z) of an acorn standing on its cup.
fn acorn() -> CrossSection {
    section(&[
        [0.0, -1.2],
        [1.2, -1.0],
        [1.9, 0.0],
        [2.1, 0.9],
        [2.0, 1.5],
        [1.6, 1.6],
        [1.55, 2.4],
        [1.25, 3.3],
        [0.75, 4.0],
        [0.45, 4.6],
        [0.0, 4.8],
    ])
}

fn roof(cfg: &Cfg) -> Manifold {
    let ov = 4.0;
    let (x0, x1) = (PX0 - ov, PX1 + ov);
    let (y0, y1) = (PY0 - ov, PY1 + ov);
    let d_ = (y1 - y0) / 2.0;
    let (xc, yc) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let zb = ZE + 0.2;
    let outer = hull(&[bx(x0, x1, y0, y1, zb, zb + 0.01), bx(x0 + d_, x1 - d_, yc - 0.01, yc + 0.01, zb + d_, zb + d_ + 0.01)]);
    let th = 2.4;
    let inner = outer.translate(0.0, 0.0, -th);
    let shell = &(&outer - &inner) ^ &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, zb, zb + d_ + 1.0);
    // FDM: a deeper fascia backs the eave-row shingle tips (#612)
    let (fh, fi) = (cfg.pick(1.2, 2.0), cfg.pick(2.0, 2.8));
    let fas = &bx(x0, x1, y0, y1, zb, zb + fh) - &bx(x0 + fi, x1 - fi, y0 + fi, y1 - fi, zb - 1.0, zb + 3.0);
    let mut parts = vec![shell, fas];
    // leaf shingles in rows, bottom row first, on all four slopes
    let (l, wd) = (3.6, 2.6);
    // FDM: thick blunt-tipped shingles (#612: 1.0 mm rims were unprintable)
    let t = cfg.pick(0.7, 1.7);
    let s2 = 1.0 / 2.0_f64.sqrt();
    for face in 0..4 {
        let sg = if matches!(face, 0 | 2) { -1 } else { 1 };
        // h: height above the eave of the row's base line
        for (k, h) in linspace(0.4, d_ - 2.2, 5).enumerate() {
            let z = zb + h + 2.0;
            let half = (if face < 2 { (x1 - x0) / 2.0 } else { d_ }) - (h + 2.0);
            let n = (((2.0 * half - 0.6) / wd).round_ties_even() as i64).max(1);
            let mut us =
                arange(0.0, n as f64, 1.0).into_iter().map(|x| x - ((n as f64 - 1.0) / 2.0)).map(|x| x * wd).collect::<Vec<_>>();
            if k % 2 != 0 {
                us = if n as f64 * wd / 2.0 < half + 0.5 {
                    arange(0.0, n as f64 + 1.0, 1.0).into_iter().map(|x| x - (n as f64 / 2.0)).map(|x| x * wd).collect::<Vec<_>>()
                } else {
                    arange(0.0, n as f64 - 1.0, 1.0)
                        .into_iter()
                        .map(|x| x - ((n as f64 - 2.0) / 2.0))
                        .map(|x| x * wd)
                        .collect::<Vec<_>>()
                };
            }
            for u_ in us.iter().copied() {
                // front (-y) and back (+y) slopes
                if face < 2 {
                    parts.push(leaf_shingle(
                        cfg,
                        v(xc + u_, yc + sg as f64 * (d_ - h - 2.0), z + 0.15),
                        v(0.0, sg as f64 * s2, -s2),
                        v(0.0, sg as f64 * s2, s2),
                        l,
                        wd,
                        t,
                        8.0,
                    ));
                } else {
                    // hip ends (-x, +x)
                    parts.push(leaf_shingle(
                        cfg,
                        v(xc + sg as f64 * ((x1 - x0) / 2.0 - h - 2.0), yc + u_, z + 0.15),
                        v(sg as f64 * s2, 0.0, -s2),
                        v(sg as f64 * s2, 0.0, s2),
                        l,
                        wd,
                        t,
                        8.0,
                    ));
                }
            }
        }
    }
    // rolls along the hips and the ridge, bound with withies, and an acorn at each end of the ridge
    let zr = zb + d_ + 0.5;
    let ridge = rod(v(x0 + d_, yc, zr), v(x1 - d_, yc, zr), 1.35, cfg.seg(20));
    let mut trim = vec![ridge];
    for x in arange(x0 + d_ + 2.0, x1 - d_ - 1.0, 2.2) {
        trim.push(rod(v(x - 0.35, yc, zr), v(x + 0.35, yc, zr), 1.7, cfg.seg(20)));
    }
    for sx in [-1.0, 1.0] {
        let [xe, xr] = if sx < 0.0 { [x0, x0 + d_] } else { [x1, x1 - d_] };
        for sy in [-1.0, 1.0] {
            let a = v(xe - sx * 0.9, yc + sy * (d_ - 0.9), zb + 1.1);
            let b = v(xr, yc, zr - 0.3);
            trim.push(chain(&[a, b], &[cfg.pick(1.05, 1.5)], cfg.seg(16)));
            // the bindings would be thin steps
            if cfg.fdm {
                continue;
            }
            let e = (b - a) / (b - a).len();
            for q in [0.06, 0.3, 0.54, 0.78] {
                let c = a + (b - a) * q;
                trim.push(rod(c - e * 0.35, c + e * 0.35, cfg.pick(1.38, 1.6), cfg.seg(16)));
            }
        }
        let nut = revolve(&acorn(), cfg.seg(32));
        trim.push(nut.translate(xr, yc, zr + 0.6));
    }
    let body = &union(&[parts, trim].concat()) ^ &bx(-H, H, -H, H, zb, 80.0);
    // sockets for the post pins, inside the thickness of the roof corners
    let socks = {
        let mut list = Vec::new();
        for x in [PX0, PX1] {
            for y in [PY0, PY1] {
                list.push(&cyl(x, y, zb, 3.2, 6.0, cfg.seg(24)) ^ &outer);
            }
        }
        list
    };
    let holes = {
        let mut list = Vec::new();
        for x in [PX0, PX1] {
            for y in [PY0, PY1] {
                list.push(cyl(x, y, zb - 0.5, 0.9 + CLEAR, PIN + 0.1 + 0.3, cfg.seg(16)));
            }
        }
        list
    };
    diff(&union(&[vec![body], socks].concat()), &holes)
}
