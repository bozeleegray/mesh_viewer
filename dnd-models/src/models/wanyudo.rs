//! Wanyudo, Medium, 25 mm base: the burning wheel of Japanese folklore, an ox-cart wheel with the roaring head of a
//! damned lord at its hub. It rolls toward its left; flames stream back from the rim and the scalp, and the road is
//! scorched in its track. Base (earth): a rutted road.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::undead::{clip_to_base, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const AX: V3 = v(0.0, 1.0, 0.0);
/// Where the flames stream.
const BACK: V3 = v(1.0, 0.25, 0.35);

/// A flat, leaf-shaped tongue of fire along the path q, thin along Y: wide above its root, tapering to a point.
fn sheet(cfg: &Cfg, ops: &mut Vec<Op>, q: &[V3], w0: f64, k: f64) {
    let th = cfg.pick(0.36, 0.56);
    for i in 0..q.len() - 1 {
        let t = i as f64 / (q.len() - 2) as f64;
        let d = q[i + 1] - q[i];
        let tg = d.unit();
        let pw = (AX.cross(tg) + V3::splat(1e-6)).unit();
        let w = th.max(w0 * (1.0 - t).powf(0.75) * (0.75 + 0.25 * (PI * (t * 1.6).min(1.0)).sin()));
        let m = M3([pw, tg.cross(pw), tg]);
        ops.push(add(Ellipsoid((q[i] + q[i + 1]) / 2.0, v(w, th, d.len() * 0.75 + th), m), if i == 0 { k } else { 0.12 }));
    }
}

/// A flame tongue rising from root along out and swept back, with a smaller tongue forking off partway up.
fn flame(cfg: &Cfg, ops: &mut Vec<Op>, rng: &mut Rng, root: V3, out: V3, length: f64, r0: f64, fork: bool) {
    let (a, b) = (out.unit(), BACK.unit());
    let side = (a.cross(AX) + V3::splat(1e-6)).unit();
    let ph = rng.uniform(0.0, 6.0);
    let pts = [0.0, 0.35, 0.7, 1.0].map(|t: f64| {
        root + a * length * t * (1.0 - 0.3 * t) + b * length * 0.7 * t * t + side * (ph + 3.0 * t).sin() * 0.18 * length * t
    });
    let q = spline(&pts, 5);
    sheet(cfg, ops, &q, r0 * 1.45, 0.25);
    if fork {
        let i = q.len() / 3;
        let d = (q[i + 1] - q[i]).unit() + side * if rng.unit() > 0.5 { 0.7 } else { -0.7 };
        let tip = q[i] + d.unit() * length * 0.38 + b * length * 0.15;
        sheet(cfg, ops, &spline(&[q[i], (q[i] + tip) / 2.0 + b * 0.15, tip], 4), r0 * 0.85, 0.15);
    }
}

/// The head at the hub, facing the viewer, centered on hc.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, hc: V3) {
    let rf = |r| cfg.r_feature(r);
    ops.push(add(Ellipsoid(hc, v(3.1, 2.5, 3.5), M3::ID), 0.3)); // skull
    ops.push(add(Ellipsoid(hc + v(0.0, -0.7, -1.5), v(2.5, 2.0, 2.0), M3::ID), 0.6)); // jaw and cheeks
    let face = |x, y, z| hc + v(x, y - 2.5, z);
    ops.push(add(Ellipsoid(face(0.0, 0.2, 1.05), v(2.6, 0.7, 0.55), rot(-10.0, 0.0, 0.0)), 0.3)); // heavy brow
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(face(sx * 0.95, 0.15, 1.5), v(0.95, 0.4, 0.3), rot(0.0, sx * 28.0, 0.0)), 0.15)); // scowl knots
        let e = face(sx * 1.05, 0.3, 0.4);
        ops.push(sub(Ellipsoid(e, v(0.62, 0.45, 0.42), M3::ID), 0.12)); // socket
        ops.push(add(Sphere(e + v(0.0, -0.05, 0.0), 0.62), 0.04)); // bulging eye
        ops.push(sub(Sphere(e + v(sx * 0.05, -0.68, 0.05), rf(0.22)), 0.03)); // pupil
        ops.push(add(Ellipsoid(hc + v(sx * 3.0, -0.2, 0.0), v(0.4, 0.75, 1.0), M3::ID), 0.2)); // ear
        ops.push(add(Ellipsoid(face(sx * 1.6, 0.55, -0.6), v(0.85, 0.55, 0.65), M3::ID), 0.4)); // cheekbone
    }
    ops.push(add(Cone(face(0.0, 0.1, 0.6), face(0.0, -0.35, -0.45), 0.35, 0.6), 0.25)); // nose
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(face(sx * 0.45, -0.05, -0.55), 0.38), 0.15)); // nostril wings
    }
    let mc = face(0.0, -0.05, -1.95);
    ops.push(sub(Ellipsoid(mc, v(1.95, 1.0, 1.08), M3::ID), 0.15)); // wide, roaring mouth
    for row in [1.0, -1.0] {
        for x in linspace(-1.3, 1.3, 5) {
            let c = mc + v(x, 0.25, row * (0.78 - 0.12 * x.abs()));
            ops.push(add(Cuboid(c, v(cfg.pick(0.27, 0.3), 0.22, 0.25), 0.05, M3::ID), 0.03)); // teeth; the seven of the Python version were 0.3 mm wide
        }
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(mc + v(sx * 1.55, 0.2, 0.72), mc + v(sx * 1.45, 0.05, 0.05), rf(0.3), rf(0.12)), 0.03)); // fangs
    }
    ops.push(add(Ellipsoid(mc + v(0.0, 0.25, -1.3), v(1.9, 1.0, 0.7), M3::ID), 0.35)); // dropped jaw
    for (j, dz) in [(0.0, 1.85), (1.0, 2.5f64)] {
        // furrowed forehead: ridges with the furrows between
        let w = 1.6 - 0.2 * j;
        let pts: Vec<V3> = linspace(-w, w, 7)
            .map(|x| {
                let zz = 1.0 - (dz / 3.5).powi(2) - (x / 3.1).powi(2);
                hc + v(x, -2.5 * zz.max(0.02).sqrt() + 0.28, dz + 0.12 * (x * 1.8).cos())
            })
            .collect();
        ops.push(add(Tube::new(&pts, &[rf(0.22); 7], false), 0.12));
    }
    for x in linspace(-1.3, 1.3, 7) {
        // beard locks flicking back like flame
        let r = mc + v(x, -0.35, -1.0 - 0.25 * (1.0 - x.abs() / 1.3));
        let q = spline(&[r, r + v(0.1 * x, -0.25, -0.7), r + v(0.35 + 0.15 * x, 0.0, -1.3 + 0.2 * x.abs())], 3);
        ops.push(add(Tube::new(&q, &[0.38, 0.36, 0.33, 0.3, 0.29, 0.28, 0.28], false), 0.15));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2741;
    const RW: f64 = 7.2; // wheel radius to the middle of the felloe
    let (_, h, r_top) = base_dims(DIAM);
    let rf = |r| cfg.r_feature(r);
    let nz = Arc::new(Noise3::new(0.5, SEED));
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    let wc = v(-1.8, 0.0, g + RW + 0.95); // sunk a little into its rut
    let dir = |a: f64| v(a.cos(), 0.0, a.sin());
    let rim = |a: f64, r: f64, y: f64| wc + dir(a) * r + AX * y;
    let mut ops = Vec::new();

    // felloe: six segments with joints, an iron tyre, nail heads
    let grain = nz.clone();
    ops.push(add(Displace(Ring(wc, AX, RW, 0.95), move |p| 0.03 * grain.at(p), 0.08), 0.1));
    ops.push(add(Ring(wc, AX, RW + 0.75, 0.42), 0.15));
    for j in 0..6 {
        let a = j as f64 * PI / 3.0 + 0.2;
        ops.push(sub(Cuboid(rim(a, RW, 0.0), v(1.1, 1.3, 0.09), 0.0, rot(0.0, -a.to_degrees(), 0.0)), 0.03)); // joint
        for s in [-0.18, 0.18] {
            ops.push(add(Sphere(rim(a + s, RW + 1.05, 0.0), 0.28), 0.05));
        }
    }
    // twelve square spokes with turned collars at both ends, and a hub ring behind the head
    for j in 0..12 {
        let a = j as f64 * PI / 6.0 + 0.1;
        let (p0, p1) = (rim(a, 2.6, 0.6), rim(a, RW - 0.6, 0.0));
        let (d, l) = ((p1 - p0).unit(), (p1 - p0).len());
        let pin = AX.cross(d).unit();
        let sq = cfg.pick(0.4, 0.52);
        ops.push(add(Cuboid((p0 + p1) / 2.0, v(sq, sq, l / 2.0 - 0.9), 0.08, M3([pin, d.cross(pin), d])), 0.1));
        for (e, d) in [(p0 + d * 0.75, d), (p1 - d * 0.75, -d)] {
            ops.push(add(Sphere(e, 0.56), 0.08)); // bead
            ops.push(add(Cone(e - d * 0.75, e - d * 0.25, 0.5, 0.42), 0.08)); // neck into the hub or felloe
            ops.push(add(Cone(e + d * 0.3, e + d * 0.7, 0.48, 0.34), 0.08)); // taper into the square shaft
        }
    }
    ops.push(add(Ring(wc + AX * 0.9, AX, 3.0, 0.65), 0.3));
    ops.push(add(Cone(wc + AX * 0.5, wc + AX * 2.6, 1.3, 1.0), 0.3)); // axle stub behind
    let hc = wc - AX * 0.9;
    head(cfg, &mut ops, hc);

    // hair of fire: flat tongues from the scalp, merging at their roots
    for j in 0..9 {
        let out = dir((28.0 + 15.5 * j as f64).to_radians());
        let length = rng.uniform(2.6, 3.4);
        flame(cfg, &mut ops, &mut rng, hc + v(2.7 * out[0], 0.35, 2.97 * out[2]), out, length, 1.0, j % 2 == 0);
    }
    // a continuous sheet of fire round the back of the rim, behind the tyre, the tongues rising off it
    for j in 0..60 {
        let a = j as f64 * TAU / 60.0;
        if a.sin() >= -0.7 {
            let m = M3([dir(a), AX, v(-a.sin(), 0.0, a.cos())]);
            ops.push(add(Ellipsoid(rim(a, RW + 1.25, 0.65), v(1.15, cfg.pick(0.36, 0.56), 0.55), m), 0.15));
        }
    }
    let mut top = wc[2] + RW + 1.2;
    for j in 0..13 {
        let a = j as f64 * TAU / 13.0 + 0.15;
        let out = dir(a);
        if out[2] < -0.75 {
            continue; // no flames where the wheel meets the road
        }
        let root = rim(a, RW + 1.6, 0.65 + rng.uniform(-0.15, 0.15));
        let length = rng.uniform(3.2, 4.3) * if out[0] > 0.3 { 0.85 } else { 1.0 };
        flame(cfg, &mut ops, &mut rng, root, out + UP * 0.35, length, 1.0, true);
        top = top.max(root[2] + length * 1.1);
    }

    // the scorched track: a lumpy crust of char along the rut, embers, flames licking the ground
    let char = |amp: f64| {
        let nz = nz.clone();
        move |p: V3| amp * nz.at(p * 3.0)
    };
    for j in 0..7 {
        let i = j as f64;
        let c = v(wc[0] + 0.6 + 1.35 * i, 0.1 * (i * 2.3).sin(), h + cfg.pick(-0.05, 0.1));
        let e = Ellipsoid(c, v(1.05, cfg.pick(0.85 - 0.05 * i, 1.1), 0.42), M3::ID);
        ops.push(add(Displace(e, char(cfg.pick(0.12, 0.05)), 0.13), 0.3));
    }
    for _ in 0..10 {
        let x = wc[0] + rng.uniform(1.0, 10.0);
        let y = rng.choice(&[-1.0, 1.0]) * rng.uniform(1.1, 2.6);
        if x.hypot(y) < r_top - 1.0 {
            ops.push(add(Sphere(v(x, y, g - 0.05), rf(rng.uniform(0.3, 0.42))), 0.08));
        }
    }
    for (x, length) in [(2.4, 2.0), (4.4, 1.6), (6.4, 1.2)] {
        let root = v(wc[0] + x, rng.uniform(-0.5, 0.5), g + 0.1);
        flame(cfg, &mut ops, &mut rng, root, v(0.2, 0.0, 1.0), length, 0.6, true);
    }
    let heap = Cuboid(v(wc[0], 0.0, g + 0.2), v(1.5, 1.05, 0.5), 0.35, M3::ID);
    ops.push(add(Displace(heap, char(0.1), 0.1), 0.35)); // char heaped against the tyre

    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 23.5), cfg.vox(0.08));
    f.apply_ops(&ops);
    let on_road = |p: &Manifold| p.bounding_box().is_some_and(|b| b.min()[2] < h + 0.05); // embers
    let figure = clip_to_base(f, DIAM, |p| p.volume() > 1.0 || on_road(p))?;

    // the rut the burning wheel has cut through the road
    let rut: Vec<Op> = (0..21)
        .map(|i| wc[0] - 2.0 + 0.6 * i as f64)
        .filter(|x| x.abs() < r_top - 1.2)
        .map(|x| add(Ellipsoid(v(x, 0.0, h + cfg.pick(0.1, 0.25)), v(0.6, 1.05, 0.42), M3::ID), 0.3))
        .collect();
    let rut = Field::from_ops(&rut, cfg.vox(0.08), 0.5).to_solid()?;
    let solid = textured_base(DIAM, Style::Earth, SEED, cfg)?.difference(&rut).union(&figure);
    Ok(Built { info: vec![("head_top", top.min(g + 21.5) - h)], ..solid.into() })
}
