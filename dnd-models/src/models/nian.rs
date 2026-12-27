//! Nian, Large, 50 mm base: the beast of Chinese mythology that comes out of its hiding place under the sea or in the
//! mountains once a year, at the beginning of the Chinese New Year, to feed on crops, livestock and villagers. It
//! resembles a flat-faced lion with prominent incisors, two long horns and many sharp teeth, and it fears loud noises,
//! fire and the colour red, so villagers hung red lanterns and set off firecrackers to drive it away. Here it stalks
//! into a village with a forepaw raised, head turned aside and jaws open, as a string of firecrackers bursts under
//! that paw and a red lantern lies at the roadside.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, rot, v};
use crate::kits::bones::bezier_tube;
use crate::kits::common::largest;
use crate::kits::fur::catmull;
use crate::kits::limbs::FlatCone;
use crate::kits::lion::{SCALE, stalking};
use crate::kits::parts::Drum;
use crate::kits::place::frame;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, FAR, Field, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1411;

/// No geometry: widens the field so that the horns, applied later, are not clipped.
struct Bounds(V3, V3);

impl Prim for Bounds {
    fn bbox(&self) -> (V3, V3) {
        (self.0, self.1)
    }
    fn at(&self, _: V3) -> f64 {
        FAR as f64
    }
}

fn bez(p0: V3, p1: V3, p2: V3, t: f64) -> V3 {
    p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)
}

/// The lion's snarling head with a short, flat face, buck incisors, many teeth and two long horns: the body's ops, then
/// those laid over the coat.
fn head(cfg: &Cfg, cc: V3, r: M3) -> (Vec<Op>, Vec<Op>) {
    let (s, jaw_open) = (1.0, 34.0);
    let p = |q: V3| cc + r * q * s;
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad * s, rr.map_or(r, |m| r * m));
    let (mut body, mut det, mut ears) = (Vec::new(), Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.25, 0.1), v(1.5, 1.55, 1.25), None), 0.0)); // rounded cranium
    body.push(add(e(v(0.0, 1.1, 0.55), v(0.4, 0.9, 0.45), None), 0.35 * s)); // sagittal crest
    body.push(add(e(v(0.0, -0.7, 0.45), v(1.15, 0.72, 0.68), None), 0.4 * s)); // forehead
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.25, -0.45, -0.35), v(0.76, 1.0, 0.74), None), 0.4 * s)); // broad cheeks
        body.push(add(e(v(sx * 0.72, -1.25, 0.6), v(0.52, 0.36, 0.26), Some(rot(0.0, -sx * 14.0, 0.0))), 0.2 * s)); // heavy brows
        body.push(add(e(v(sx * 0.56, -1.72, -0.5), v(0.55, 0.5, 0.47), None), 0.25 * s)); // whisker pads
    }
    body.push(add(e(v(0.0, -1.35, -0.2), v(0.96, 0.72, 0.7), None), 0.4 * s)); // short, broad muzzle
    body.push(add(e(v(0.0, -1.55, 0.14), v(0.56, 0.55, 0.38), None), 0.3 * s)); // nose bridge, pushed in
    body.push(sub(e(v(0.0, -1.45, -0.98), v(0.7, 1.0, 0.3), Some(rot(jaw_open * 0.45, 0.0, 0.0))), 0.1 * s)); // gape
    let piv = v(0.0, -0.2, -0.75);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let j = |q: V3| cc + r * (piv + rj0 * (q - piv)) * s;
    let rj = r * rj0;
    body.push(add(Ellipsoid(j(v(0.0, -1.05, -1.05)), v(0.84, 0.98, 0.4) * s, rj), 0.3 * s)); // lower jaw
    body.push(add(Ellipsoid(j(v(0.0, -1.65, -1.08)), v(0.55, 0.38, 0.34) * s, rj), 0.2 * s)); // broad chin
    body.push(add(Ellipsoid(j(v(0.0, -1.25, -0.86)), v(0.46, 0.85, 0.16) * s, rj), 0.08 * s)); // tongue
    // crisp details: a broad, flat nose
    det.push(add(e(v(0.0, -2.08, -0.06), v(0.46, 0.22, 0.26), None), 0.1 * s));
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(p(v(sx * 0.2, -2.28, -0.12)), 0.1 * s), 0.03 * s)); // nostrils
    }
    det.push(sub(Cone(p(v(0.0, -2.24, -0.3)), p(v(0.0, -2.1, -0.6)), 0.06 * s, 0.06 * s), 0.04 * s)); // philtrum
    if !cfg.fdm {
        for k in 0..3 {
            // snarl wrinkles across the short nose bridge
            let y = -1.25 - 0.2 * k as f64;
            det.push(sub(Cone(p(v(-0.46, y, 0.3 - 0.03 * k as f64)), p(v(0.46, y, 0.3 - 0.03 * k as f64)), 0.05 * s, 0.05 * s), 0.04 * s));
        }
    }
    for sx in [-1.0, 1.0] {
        let sl = rot(0.0, -sx * 12.0, 0.0);
        let ec = v(sx * 0.7, -1.22, 0.22);
        det.push(sub(e(v(ec[0], ec[1] - 0.08, ec[2]), v(0.46, 0.28, 0.28), Some(sl)), 0.08 * s)); // socket
        det.push(add(Sphere(p(ec), 0.33 * s), 0.03 * s)); // bulging eyeball
        det.push(add(e(v(ec[0], ec[1] - 0.15, ec[2] + 0.26), v(0.44, 0.22, 0.12), Some(sl)), 0.06 * s)); // glaring upper lid
        det.push(add(e(v(ec[0], ec[1] - 0.14, ec[2] - 0.24), v(0.38, 0.2, 0.09), Some(sl)), 0.05 * s)); // lower lid
        if !cfg.fdm {
            det.push(sub(
                Cone(p(v(ec[0], ec[1] - 0.34, ec[2] - 0.15)), p(v(ec[0], ec[1] - 0.34, ec[2] + 0.15)), 0.05 * s, 0.05 * s),
                0.02 * s,
            ));
        }
        // canines
        det.push(add(
            Cone(p(v(sx * 0.5, -1.88, -0.75)), p(v(sx * 0.48, -1.84, -1.6)), cfg.r_feature(0.21 * s), cfg.tip(0.07 * s)),
            0.05 * s,
        ));
        det.push(add(
            Cone(j(v(sx * 0.46, -1.62, -0.92)), j(v(sx * 0.45, -1.66, -0.28)), cfg.r_feature(0.19 * s), cfg.tip(0.07 * s)),
            0.05 * s,
        ));
        // lips drawn back from the teeth
        det.extend(bezier_tube(
            p(v(sx * 0.88, -0.85, -0.82)),
            p(v(sx * 0.8, -1.45, -0.84)),
            p(v(sx * 0.36, -2.02, -0.8)),
            0.17 * s,
            0.14 * s,
            6,
            0.06 * s,
        ));
        det.extend(bezier_tube(
            j(v(sx * 0.7, -0.8, -1.0)),
            j(v(sx * 0.64, -1.35, -0.98)),
            j(v(sx * 0.28, -1.78, -0.95)),
            0.16 * s,
            0.13 * s,
            6,
            0.06 * s,
        ));
        for k in 0..4 {
            // many sharp cheek teeth in both jaws
            let yk = -1.48 + 0.26 * k as f64;
            let xk = sx * (0.66 + 0.05 * k as f64);
            det.push(add(Cone(p(v(xk, yk, -0.78)), p(v(xk, yk, -1.12)), cfg.r_feature(0.13 * s), cfg.tip(0.06 * s)), 0.03 * s));
            det.push(add(
                Cone(j(v(xk * 0.9, yk + 0.1, -0.95)), j(v(xk * 0.9, yk + 0.1, -0.64)), cfg.r_feature(0.12 * s), cfg.tip(0.06 * s)),
                0.03 * s,
            ));
        }
    }
    // prominent incisors: four broad chisel blades in each jaw, the upper ones jutting below the lip
    for k in 0..4 {
        let x = -0.33 + 0.22 * k as f64;
        det.push(add(
            Cuboid(p(v(x, -2.0, -1.02)), v(cfg.r_feature(0.1 * s), cfg.r_feature(0.07 * s), 0.3 * s), 0.03 * s, r * rot(-12.0, 0.0, 0.0)),
            0.03 * s,
        ));
        det.push(add(
            Cuboid(
                j(v(x * 0.9, -1.74, -0.7)),
                v(cfg.r_feature(0.09 * s), cfg.r_feature(0.07 * s), 0.24 * s),
                0.03 * s,
                rj * rot(10.0, 0.0, 0.0),
            ),
            0.03 * s,
        ));
    }
    // ears: small, rounded, laid back
    let t = cfg.pick(0.6, 1.1);
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 1.05, 0.6, 0.85));
        let tip = p(v(sx * 1.65, 1.3, 1.4));
        let opening = r * v(sx * 0.6, -0.6, 0.45).unit();
        let side = opening.cross(tip - b0);
        ears.push(add(FlatCone::new(b0, tip, 0.62 * s, cfg.r_feature(0.32 * s), t, side).rounded(0.35 * t), 0.2 * s));
        let cut = opening * (t * 0.5 + 0.08);
        ears.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.42 * s, 0.15 * s, 0.5 * s, side),
            0.1 * s,
        ));
    }
    // two long horns from the brow, rising and sweeping back over the mane, ringed with growth ridges
    for sx in [-1.0, 1.0] {
        let (b0, b1, b2) = (p(v(sx * 0.62, -0.6, 0.92)), p(v(sx * 1.6, 0.1, 4.1)), p(v(sx * 2.6, 3.4, 5.0)));
        ears.extend(bezier_tube(b0, b1, b2, 0.5 * s, cfg.tip(0.13 * s), 18, 0.25 * s));
        body.push(add(Bounds(b0.min(b2) - V3::splat(0.6), b1.max(b2) + V3::splat(0.6)), 0.0));
        if !cfg.fdm {
            for tt in [0.12, 0.22, 0.32, 0.42, 0.52, 0.62] {
                let q = bez(b0, b1, b2, tt);
                let dq = (bez(b0, b1, b2, tt + 0.01) - q).unit();
                let rr = 0.5 * s + (cfg.tip(0.13 * s) - 0.5 * s) * tt;
                ears.push(sub(Ring(q, dq.unit(), rr + 0.02, 0.06), 0.03));
            }
        }
    }
    det.extend(ears);
    (body, det)
}

/// A firecracker's flash: a small core with spikes flying out in every upward direction.
fn burst(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, r: f64, n: usize, rng: &mut Rng) {
    ops.push(add(Sphere(c, r * 0.45), 0.0));
    for j in 0..n {
        let a = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.25, 0.25);
        let el = rng.uniform(-10.0, 70.0).to_radians();
        let d = v(a.cos() * el.cos(), a.sin() * el.cos(), el.sin());
        ops.push(add(
            Cone(c + d * r * 0.3, c + d * r * rng.uniform(0.85, 1.15), cfg.pick(0.32, 0.65), cfg.pick(cfg.r_feature(0.12), 0.52)),
            0.08,
        ));
    }
}

fn scene(cfg: &Cfg, seed: u64) -> Result<Manifold> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed + 11);
    let mut ops = Vec::new();
    // string of firecrackers: a cord with crackers on both sides, running up under the raised paw
    let (mut path, _) = catmull(&[v(-2.2, -21.6, 0.0), v(0.2, -18.6, 0.0), v(3.2, -16.4, 0.0), v(5.2, -13.4, 0.0), v(4.6, -10.6, 0.0)], 60);
    path.iter_mut().for_each(|p| p[2] = h + 0.35);
    for i in 0..(path.len() - 1) {
        ops.push(add(Cone(path[i], path[i + 1], cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.1));
    }
    let burst_at = [12usize, 59]; // indices along the path: one halfway, one at the end under the paw
    let mut k = 0;
    for i in (2..(path.len() - 2)).step_by(3) {
        let tng = (path[i + 1] - path[i - 1]).unit();
        let side = v(-tng[1], tng[0], 0.0) * (if k % 2 != 0 { 1.0 } else { -1.0 });
        k += 1;
        let ax = (side * 0.94 + tng * 0.34).unit();
        if burst_at.iter().any(|b| i.abs_diff(*b) < 3) {
            continue;
        }
        let a0 = path[i] + v(0.0, 0.0, 0.2);
        let a1 = a0 + ax * 2.4;
        ops.push(add(Drum::new(a0, a1, 0.58, 0.58), 0.12)); // paper tube
        ops.push(add(Cone(a1, a1 + ax * 0.5, cfg.r_feature(0.24), cfg.r_feature(0.18)), 0.05)); // fuse end
        if !cfg.fdm {
            for tt in [0.3, 0.7] {
                // paper bands
                ops.push(sub(Ring(a0 + ax * 2.4 * tt, ax.unit(), 0.6, 0.05), 0.02));
            }
        }
    }
    // bursts: split crackers and flashes of spikes
    for (bi, sc) in burst_at.into_iter().zip([0.75, 1.0]) {
        let q = path[bi];
        for sgn in [-1.0, 1.0] {
            // the cracker split open into two curled halves
            let dd = v(sgn * 0.8, rng.uniform(-0.4, 0.4), 0.0).unit();
            ops.push(add(Cone(q + dd * 0.5 + v(0.0, 0.0, 0.35), q + dd * 1.7 + v(0.0, 0.0, 0.6), 0.5, 0.42), 0.12));
        }
        burst(cfg, &mut ops, q + v(0.0, 0.0, 1.9 * sc), 2.3 * sc, if cfg.fdm { 8 } else { 11 }, &mut rng);
        ops.push(add(Cone(q + v(0.0, 0.0, 0.3), q + v(0.0, 0.0, 1.6 * sc), 0.7 * sc, 0.5 * sc), 0.2)); // flash stem
    }
    // torn paper shreds round the bursts
    for _ in 0..9 {
        let q = path[rng.integers(5, path.len() as i64 - 1) as usize] + v(rng.uniform(-3.0, 3.0), rng.uniform(-2.5, 2.5), 0.0);
        ops.push(add(
            Cuboid(
                q + v(0.0, 0.0, 0.15),
                v(rng.uniform(0.4, 0.7), rng.uniform(0.3, 0.5), cfg.pick(0.22, 0.5)),
                0.05,
                rot(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), rng.uniform(0.0, 180.0)),
            ),
            0.05,
        ));
    }
    // a red paper lantern lying on its side by the road, ribbed, with caps, a ring and a tassel
    let lc = v(16.0, -5.0, h + 2.25);
    let ax = v(0.5, 0.866, 0.0).unit();
    let lr = frame(ax, UP);
    let [uu, vv, _] = lr.0;
    ops.push(add(Ellipsoid(lc, v(2.45, 2.45, 2.6), lr), 0.0));
    for j in 0..10 {
        // ribs: thin plates through the axis, standing just proud of the paper
        let th = PI * j as f64 / 10.0;
        let rr = lr * rot(0.0, 0.0, th.to_degrees());
        ops.push(add(Ellipsoid(lc, v(2.56, 0.16, 2.66), rr), 0.05));
    }
    for e in [-1.0, 1.0] {
        // turned end caps
        ops.push(add(Drum::new(lc + ax * e * 2.2, lc + ax * e * 2.85, 1.35, 1.2), 0.15));
    }
    let top = lc + ax * 2.85;
    ops.push(add(Ring(top + ax * 0.55, uu.unit(), 0.75, cfg.pick(cfg.r_haft(0.28), 0.62)), 0.08)); // carrying ring
    let bot = lc - ax * 2.85;
    let tdir = (-ax + v(0.0, 0.0, -0.35)).unit();
    ops.push(add(Sphere(bot - ax * 0.25, 0.55), 0.1)); // tassel knob
    let mut tend = bot + tdir * 2.6;
    tend[2] = tend[2].max(h + 0.45);
    ops.push(add(Cone(bot - ax * 0.4, tend, 0.48, 0.75), 0.15)); // tassel, splayed on the ground
    if !cfg.fdm {
        for j in 0..6 {
            let a = 2.0 * PI * j as f64 / 6.0;
            let o = (uu * a.cos() + vv * a.sin()) * 0.55;
            ops.push(sub(Cone(bot - ax * 0.7 + o * 0.6, tend + o, 0.05, 0.05), 0.02));
        }
    }
    let mut gf = Field::from_ops(&ops, cfg.vox(0.09), 0.6);
    gf.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4)));
    gf.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (fig, head_top) = stalking(cfg, SEED, rot(-6.0, 0.0, -16.0), head)?;
    let m = textured_base(DIAM, Style::Rocky, SEED, cfg)?.union(&scene(&cfg.before_scaling(SCALE), SEED)?).union(&fig);
    Ok(Built { info: vec![("head_top", head_top)], ..largest(m).into() })
}
