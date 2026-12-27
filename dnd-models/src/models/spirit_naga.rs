//! Spirit Naga, Large, 50 mm base: a great serpent with a cruel, human-like face, its body coiled in a spiral and its
//! forepart rearing high in a pronounced S-curve, the head striking forward, a fan of ribbed crest fins flared behind
//! the head, the mouth open to cast a spell, a necrotic orb floating at the tip of its tail.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::bones::{bezier_tube, bone};
use crate::kits::common::arclen;
use crate::kits::parts::{Panel, membrane, polyline, small_skull};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 7575;

fn cubic(c: &[V3], t: f64) -> V3 {
    c[0] * (1.0 - t).powi(3) + c[1] * (3.0 * (1.0 - t).powi(2) * t) + c[2] * (3.0 * (1.0 - t) * t * t) + c[3] * t.powi(3)
}

fn ss(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Overlapping scales as a displacement of the surface band round the body polyline: rows of 16 scales, alternate rows
/// offset by half a scale, each rising from its overlapped root to a curved free edge facing the tail. Smooth raised
/// chevron bands (rise) cross the back every 5.5 mm along the body, the scales flattened inside them. The relief fades on
/// thin parts and above l0.
fn scales(f: &mut Field, pts: &[V3], rads: &[f64], amp: f64, l0: f64, rise: f64) {
    let cum = arclen(pts);
    let (end, sl) = (cum[cum.len() - 1], 0.9);
    f.map(|p, field| {
        if field.abs() >= 0.6 {
            return field;
        }
        let (mut best, mut l, mut si, mut rad) = (f64::INFINITY, 0.0, 0, V3::splat(0.0));
        for i in 0..pts.len() - 1 {
            let seg = pts[i + 1] - pts[i];
            let t = ((p - pts[i]).dot(seg) / seg.dot(seg)).clamp(0.0, 1.0);
            let q = p - (pts[i] + seg * t);
            if q.len() < best {
                (best, l, si, rad) = (q.len(), cum[i] + t * seg.len(), i, q);
            }
        }
        let rr = interp(l, &cum, rads);
        let fade = ss((l - l0) / 1.0) * ss((end - 0.6 - l) / 0.6) * (rr / 1.6).clamp(0.0, 1.0);
        let w = ss((rr + 0.4 - best) / 0.3) * fade;
        let t = (pts[si + 1] - pts[si]).unit();
        let s = t.cross(UP);
        let s = s / s.len().max(1e-9);
        let th = rad.dot(s.cross(t)).atan2(rad.dot(s));
        let a = l / sl;
        let b = th / (2.0 * PI) * 16.0 + 0.5 * a.floor();
        let fb = b - b.floor() - 0.5;
        let saw = a + 1.1 * fb * fb;
        let saw = saw - saw.floor();
        let ph = (l + 0.8 * rr * th.cos().powi(2)) / 5.5; // chevrons pointing to the head along the spine
        let band = ss((0.8 - (ph - ph.round_ties_even()).abs() * 5.5) / 0.2);
        field + w * (amp * (0.45 - saw.powf(1.3)) * (1.0 - 0.75 * band) - rise * band)
    });
}

/// Centre line from the head down the reared S-neck to the coil, out along the spiral to the tail tip.
fn body_curve(zf: impl Fn(f64) -> f64) -> (Vec<V3>, Vec<f64>) {
    let neck = [v(0.0, -12.0, zf(28.0)), v(-1.5, 4.0, zf(25.5)), v(2.0, -15.0, zf(12.0)), v(0.0, -6.0, zf(3.2))];
    let mut pts = linspace(0.0, 1.0, 22).map(|t| cubic(&neck, t)).collect::<Vec<_>>();
    let mut rads = linspace(0.0, 1.0, 22).map(|t| 2.2 + 1.3 * t).collect::<Vec<_>>();
    let n = 80;
    for i in 1..(n + 1) {
        let u = i as f64 / n as f64;
        let th = (-90.0 - 500.0 * u).to_radians();
        let r = 6.0 + 13.0 * u;
        let rt = 3.3 * (1.0 - u) + 0.7 * u;
        let z = if u < 0.9 { zf(rt * 0.92) } else { zf(rt * 0.92 + (u - 0.9) * 40.0) }; // the tip lifts off the floor
        pts.push(v(r * th.cos(), r * th.sin(), z));
        rads.push(rt);
    }
    (pts, rads)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(0.14);
    let z = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let (pts, rads) = body_curve(z);
    let mut ops = Vec::new();
    for i in 0..(pts.len() - 1) {
        ops.push(add(Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), 0.4));
    }
    let tip = pts[pts.len() - 1];
    // the head: a serpent's skull with a human-like face, looking down and forward
    let hc = pts[0] + v(0.0, -0.6, 0.8);
    let rh = rot(-8.0, 0.0, 0.0);
    let sc = 1.12; // the head a little larger, to read at table distance
    let p = |q: V3| hc + rh * (q * sc);
    let e = |q: V3, rr: V3| Ellipsoid(p(q), rr * sc, rh);
    ops.push(add(e(v(0.0, 0.3, 0.3), v(2.0, 2.4, 2.1)), 0.6)); // cranium
    ops.push(add(e(v(0.0, -1.5, -0.6), v(1.5, 1.4, 1.6)), 0.6)); // face
    ops.push(add(e(v(0.0, -1.6, -2.2), v(0.8, 0.8, 0.7)), 0.4)); // pointed chin
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(40.0)), hh);
    f.apply_ops(&ops);
    // overlapping scales over the whole body, crossed by raised chevron bands (markings)
    scales(&mut f, &pts, &rads, cfg.pick(0.22, 0.3), 3.0, cfg.pick(0.2, 0.24));
    f.add(e(v(0.0, -2.5, 0.65), v(1.4, 0.4, 0.35)), 0.25); // high brow
    f.add(Cone(p(v(0.0, -2.6, 0.4)), p(v(0.0, -3.25, -0.65)), cfg.r_feature(0.36), cfg.r_feature(0.42)), 0.2); // long straight nose
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(p(v(sx * 0.65, -2.65, 0.05)), 0.4), 0.12); // deep sockets
        f.add(Sphere(p(v(sx * 0.65, -2.45, 0.02)), 0.36), 0.04); // eyes
        if !cfg.fdm {
            f.sub(Cone(p(v(sx * 0.65, -2.84, 0.24)), p(v(sx * 0.65, -2.84, -0.2)), 0.11, 0.11), 0.02); // slit pupils
        }
        f.apply_ops(&bezier_tube(
            p(v(sx * 0.36, -2.8, 0.3)),
            p(v(sx * 0.66, -2.86, 0.86)),
            p(v(sx * 1.12, -2.4, 0.6)),
            cfg.r_feature(0.2),
            cfg.r_feature(0.15),
            6,
            0.06,
        )); // arched brows, pinched low at the centre
        f.add(Sphere(p(v(sx * 0.24, -3.12, -0.62)), cfg.r_feature(0.22)), 0.08); // flared nostril wings
        f.add(e(v(sx * 1.05, -2.2, -0.45), v(0.5, 0.45, 0.35)), 0.2); // high cheekbones
        f.add(Cone(p(v(sx * 0.4, -2.75, -1.25)), p(v(sx * 0.36, -2.8, -1.95)), cfg.r_feature(0.22), cfg.tip(0.1)), 0.03); // fangs
    }
    f.sub(e(v(0.0, -2.7, -1.6), v(0.65, 0.45, 0.38)), 0.1); // open mouth
    f.sub(e(v(0.45, -2.95, -1.25), v(0.3, 0.3, 0.24)), 0.08); // the sneer: the upper lip drawn up on one side
    let fwd = rh * v(0.0, -1.0, 0.0);
    for (sx, dz) in [(1.0, 0.0), (-1.0, 0.15)] {
        // nasolabial folds cut into the cheeks, deeper on the sneering side
        let mut prev: Option<V3> = None;
        for (x, zz) in [(0.36, -0.5), (0.58, -0.78), (0.7, -1.08), (0.74, -1.38)] {
            let tp = f.surface_point(p(v(sx * x, -1.0, zz + dz)), fwd, 4.0);
            if let (Some(tp), Some(prev)) = (tp, prev) {
                f.sub(
                    Cone(prev, tp, cfg.pick(if sx > 0.0 { 0.15 } else { 0.12 }, 0.25), cfg.pick(if sx > 0.0 { 0.15 } else { 0.12 }, 0.25)),
                    0.04,
                );
            }
            prev = tp;
        }
    }
    f.apply_ops(&bezier_tube(
        p(v(0.0, -2.5, -1.7)),
        p(v(0.0, -3.5, -1.9)),
        p(v(0.0, -4.3, -1.6)),
        cfg.r_feature(0.24),
        cfg.r_feature(0.2),
        5,
        0.05,
    )); // tongue
    for sx in [-1.0, 1.0] {
        f.add(Cone(p(v(0.0, -4.3, -1.6)), p(v(sx * 0.35, -4.9, -1.4)), cfg.r_feature(0.2), cfg.tip(0.1)), 0.03); // fork
    }
    for j in 0..9 {
        // long hair hanging down the neck in clumped locks: a full core and three twisting strands
        let a = (-110.0 + 220.0 * j as f64 / 8.0).to_radians();
        let q0 = p(v(1.9 * a.sin(), 0.4 + 1.6 * a.cos() * 0.4, 1.2));
        let out = v(a.sin() * 0.6, 0.6, 0.0).unit();
        let lat = out.cross(v(0.0, 0.0, 1.0)).unit();
        let ln = rng.uniform(5.5, 8.0);
        let end = q0 + out * 1.3 + v(0.0, 0.6, -ln);
        f.apply_ops(&bezier_tube(
            q0,
            q0 + out * 1.9 + v(0.0, 0.0, -1.0),
            q0 + out * 1.5 + v(0.0, 0.6, -ln * 0.8),
            cfg.r_feature(0.7),
            cfg.r_feature(0.36),
            7,
            0.2,
        )); // the clump's body
        for s in [-1.0, 0.0, 1.0] {
            let o = lat * 0.42 * s;
            f.apply_ops(&bezier_tube(
                q0 + o * 0.6,
                q0 + out * 2.0 + o + v(0.0, 0.0, -1.2),
                end - o * 0.5 + out * 0.25 * s,
                cfg.r_feature(0.42),
                cfg.r_feature(0.26),
                7,
                0.1,
            ));
        }
    }
    // crest: a fan of ribbed fins round the back of the head, webbed between the ribs
    let mut ribs = Vec::new();
    for j in 0..7 {
        let a = (-75.0 + 150.0 * j as f64 / 6.0).to_radians();
        let b = p(v(1.6 * a.sin(), 1.0, 1.2 * a.cos() + 0.2));
        let dd = (rh * v(a.sin() * 0.9, 0.55, a.cos() * 0.9 + 0.25)).unit();
        let l = 5.2 - 1.6 * a.sin().abs();
        ribs.push((b, b + dd * l));
        f.add(Cone(b, b + dd * l, cfg.r_feature(0.45), cfg.r_feature(0.28)), 0.15);
        f.add(Cone(b + dd * (l - 0.2), b + dd * (l + 1.4), cfg.r_feature(0.28), cfg.tip(0.1)), 0.05); // fin spine
    }
    for ((a0, a1), (b0, b1)) in ribs[..ribs.len() - 1].iter().copied().zip(ribs[1..].iter().copied()) {
        let aa = polyline(&[a0, a0 + (a1 - a0) * 0.5, a1]);
        let bb = polyline(&[b0, b0 + (b1 - b0) * 0.5, b1]);
        f.apply_ops(&membrane(
            aa,
            bb,
            Panel { t: cfg.pick(0.66, 0.7), nu: 6, nv: 2, scallop: 0.25, sag: 0.3, hint: v(0.0, 1.0, 0.0), ..Default::default() },
        ));
        let (mb, mt) = ((a0 + b0) / 2.0, (a1 + b1) / 2.0);
        f.add(Cone(mb, mb + (mt - mb) * 0.8, cfg.r_feature(0.22), cfg.r_feature(0.16)), 0.05); // a minor ray
    }
    // belly scutes up the reared front, dorsal spines and diamond scale pits
    for i in 3..24 {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let belly = v(0.0, -1.0, 0.0) - tg * tg.dot(v(0.0, -1.0, 0.0));
        if belly.len() < 0.001 {
            continue;
        }
        let belly = belly.unit();
        let sd = tg.cross(belly).unit();
        for t in [0.0, 0.5] {
            let q = pts[i] + (pts[i + 1] - pts[i]) * t;
            let rr = rads[i] + (rads[i + 1] - rads[i]) * t;
            f.add(Ellipsoid(q + belly * rr * 0.86, v(rr * 0.74, 0.4, 0.56), M3([sd, belly, tg])), 0.04); // ventral scutes
        }
    }
    let up_ = v(0.0, 0.0, 1.0);
    for i in (4..(pts.len() - 6)).step_by(3) {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let sd = tg.cross(up_);
        let mut dors = if sd.len() > 0.001 { sd.cross(tg).unit() } else { v(0.0, 1.0, 0.0) };
        if i < 22 {
            dors = (dors * 0.2 + v(0.0, 1.0, 0.1)).unit();
        }
        let q = pts[i] + dors * rads[i] * 0.9;
        f.add(Cone(q, q + (dors - tg * 0.4).unit() * (rads[i] * 0.35).max(0.6), cfg.r_feature(0.42), cfg.tip(0.16)), 0.1);
    }
    // the necrotic orb held in the curl of the raised tail tip
    let oc = tip + v(0.0, 0.0, 1.9);
    f.add(Sphere(oc, 1.3), 0.3);
    f.add(Ring(oc, rng.normal3(0.0, 1.0).unit(), 1.6, cfg.r_feature(0.28)), 0.1);
    for j in 0..3 {
        // wisps of energy spiralling round the orb and trailing upward
        let a0 = 2.0 * PI * j as f64 / 3.0 + 0.5;
        let mut prev: Option<V3> = None;
        for (_, t) in linspace(0.0, 1.0, 13).enumerate() {
            let a = a0 + t * 230.0f64.to_radians();
            let rr_ = 1.15 + 0.9 * t;
            let q = oc + v(rr_ * a.cos(), rr_ * a.sin(), -0.7 + 2.6 * t.powf(1.3));
            if let Some(prev) = prev {
                f.add(Cone(prev, q, cfg.r_feature(0.36 - 0.18 * (t - 1.0 / 12.0)), cfg.r_feature(0.36 - 0.18 * t)), 0.08);
            }
            prev = Some(q);
        }
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(0.0, |q| q[2] - h);
    let m_fig = f.to_solid()?;
    // a cracked altar inside the coil, bones
    let ac = v(18.0, -6.4, z(1.5));
    let ra = rot(0.0, 0.0, -12.0);
    let aa_ = |u: f64, vv: f64, w: f64| ac + ra * v(u, vv, w);
    let mut gops = vec![
        add(Cuboid(ac, v(2.4, 1.5, 1.5), 0.3, ra), 0.0),
        add(Cuboid(aa_(0.0, 0.0, 1.65), v(2.7, 1.8, 0.3), 0.15, ra), 0.1),
        sub(Cone(aa_(-2.8, -0.6, 1.95), aa_(2.8, 0.7, 1.95), 0.22, 0.22), 0.04),
    ]; // the crack across the top
    let glyphs = [
        [((0.0, -0.6), (0.0, 0.6)), ((0.0, 0.6), (0.3, 0.3)), ((0.0, 0.2), (0.3, -0.1))],
        [((-0.3, -0.6), (0.0, 0.6)), ((0.0, 0.6), (0.3, -0.6)), ((-0.15, 0.0), (0.15, 0.0))],
        [((0.0, -0.6), (0.0, 0.6)), ((-0.3, 0.3), (0.3, -0.3)), ((-0.3, -0.3), (0.3, 0.3))],
        [((-0.3, 0.6), (0.3, 0.6)), ((0.3, 0.6), (-0.3, -0.6)), ((-0.3, -0.6), (0.3, -0.6))],
    ];
    let gr = cfg.pick(0.15, 0.3);
    for (gi, uc) in [-1.65, -0.55, 0.55, 1.65].into_iter().enumerate() {
        // carved runes across the front face
        for ((u0, v0), (u1, v1)) in glyphs[gi] {
            gops.push(sub(Cone(aa_(uc + u0, -1.52, v0), aa_(uc + u1, -1.52, v1), gr, gr), 0.03));
        }
    }
    gops.extend(bone(cfg, v(-3.0, 5.8, z(0.45)), v(0.4, 8.2, z(0.45)), 0.5, 0.8));
    gops.extend(bone(cfg, v(14.6, -13.0, z(0.45)), v(17.3, -11.6, z(0.45)), 0.45, 0.7));
    gops.extend(small_skull(cfg, aa_(0.6, 0.2, 3.05), -25.0, -5.0, 0.0, 0.7, false, None)); // on the altar
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.map(|p, d| d.max(h - 0.6 - p[2]));
    let base = textured_base(d, Style::Flagstone, SEED, cfg)?;
    let m = base.union(&ground.to_solid()?).union(&m_fig);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}
