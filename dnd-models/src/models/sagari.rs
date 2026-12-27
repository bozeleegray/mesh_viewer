//! Sagari, Medium, 25 mm base: the hanging horse head of Kyushu folklore, the spirit of a horse that died by the
//! roadside. A gnarled enoki leans over a country path; from its long limb the head dangles by a twisted rope of its own
//! mane, mouth open in a scream. A waraji sandal, a snapped halter and a paper lantern lie on the path beside a stone
//! marker. Base: earth.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::undead::{even, finish, flat, relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 5353;
    let (_, h, _) = base_dims(DIAM);
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let nz = Arc::new(Noise3::new(0.8, SEED));
    let g = h + 0.2;
    let mut o = Vec::new();

    // gnarled enoki trunk leaning over the path, exposed roots
    let tb = v(6.0, 5.5, g - 0.4);
    let trunk = spline(&[tb, tb + v(-0.6, -0.4, 5.0), tb + v(-1.8, -1.2, 10.0), tb + v(-2.4, -1.6, 14.0)], 4);
    o.push(add(Displace(taper(&trunk, 2.1, 1.3), relief(&nz, 0.18, v(2.5, 2.5, 0.7)), 0.22), 0.3));
    for a in [-160.0f64, -100.0, -40.0, 20.0, 80.0, 140.0] {
        let d = flat(a.to_radians());
        let b = tb + UP * 1.6 + d * 1.6;
        let root = spline(&[b, b + d * 1.8 - UP * 1.2, b + d * 3.0 - UP * 1.8], 2);
        o.push(add(Tube::new(&root, &[0.85, 0.7, 0.55, 0.5, 0.45], false), 0.3));
    }
    // two spreading limbs: the long one reaches out over the path
    let (fork, top) = (trunk[trunk.len() - 4], trunk[trunk.len() - 1]);
    let l1 = spline(&[fork, fork + v(-3.0, -2.5, 1.5), fork + v(-7.0, -5.0, 1.8), fork + v(-9.5, -6.2, 0.8)], 4);
    o.push(add(taper(&l1, 1.1, 0.5), 0.3));
    let l2 = spline(&[top, top + v(1.0, 1.2, 2.0), top + v(2.2, 1.4, 3.6)], 3);
    o.push(add(taper(&l2, 1.0, 0.6), 0.3));
    let mut rng = Rng::new(SEED);
    for &p in l1.iter().skip(3).step_by(3).chain(l2.iter().skip(3).step_by(3)) {
        for _ in 0..2 {
            let dir = v(rng.normal(0.0, 0.8), rng.normal(0.0, 0.8), 1.0).unit();
            let end = p + dir * rng.uniform(1.4, 2.0);
            let mid = (p + end) / 2.0 + v(rng.normal(0.0, 0.2), rng.normal(0.0, 0.2), 0.0);
            o.push(add(taper(&spline(&[p, mid, end], 2), 0.42, fp(0.3, 0.47)), 0.1)); // twig
            for _ in 0..7 {
                let q = end + v(rng.normal(0.0, 0.45), rng.normal(0.0, 0.45), rng.normal(0.1, 0.3));
                let turn = rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(0.0, 180.0));
                o.push(add(Ellipsoid(q, v(fp(0.5, 0.62), fp(0.36, 0.52), fp(0.31, 0.48)), turn), 0.12)); // leaves
            }
        }
    }

    // the mane wound round the limb, and twisted into the rope the head swings from
    let hi = (l1.len() as f64 * 0.62) as usize;
    let hang = l1[hi];
    let dl = (l1[hi + 1] - l1[hi - 1]).unit();
    let u1 = dl.cross(UP).unit();
    let u2 = dl.cross(u1);
    let rl = 1.1 - 0.6 * hi as f64 / (l1.len() - 1) as f64 + 0.25;
    for st in 0..3 {
        let wound: Vec<V3> = linspace(0.0, 1.6, 14)
            .map(|t| {
                let a = st as f64 * 2.1 + t * TAU;
                hang + dl * (0.5 * t - 0.6) + (u1 * a.cos() + u2 * a.sin()) * rl
            })
            .collect();
        o.push(add(even(&wound, fp(0.3, 0.52)), 0.12));
    }
    let s = 1.3;
    let hc = hang + v(1.4, -0.5, -6.6); // caught mid-swing, off to one side
    let (r0, r1) = (hang - UP * rl, hc + v(-0.2, 0.6, 2.0));
    for st in 0..if cfg.fdm { 1 } else { 3 } {
        let strand: Vec<V3> = linspace(0.0, 1.0, 14)
            .map(|t| r0 + (r1 - r0) * t + v(0.3, 0.0, 0.0) * (PI * t).sin() + flat(st as f64 * 2.1 + t * 2.0 * TAU) * fp(0.28, 0.0))
            .collect();
        o.push(add(even(&strand, fp(0.3, 0.62)), 0.08));
    }
    for (p, l) in [(v(0.4, 0.2, -1.5), 1.8), (v(-0.3, -0.3, -2.6), 1.4), (v(0.2, -0.2, -3.8), 1.6)] {
        let p = hang + p;
        let loose = spline(&[p, p + v(-0.6, 0.4, -0.5), p + v(-l, 0.5, -0.9)], 2);
        o.push(add(taper(&loose, fp(0.3, 0.47), fp(0.29, 0.46)), 0.06)); // loose strands blowing back
    }

    // long skull, swung nose-down and rolled with the swing. at(a, u, w): forward, up, to its side, in head sizes
    let ax = v(0.45, -0.8, -0.55).unit();
    let up = ax.cross(v(0.25, 0.0, 1.0)).cross(ax).unit();
    let side = ax.cross(up).unit();
    let m = M3([side, ax, up]);
    let off = |a: f64, u: f64, w: f64| ax * (a * s) + up * (u * s) + side * (w * s);
    o.push(add(Ellipsoid(hc, v(1.15, 1.6, 1.25) * s, m), 0.3)); // cranium and jowls
    let mz = hc + off(2.6, 0.0, 0.0);
    o.push(add(taper(&[hc + off(0.6, 0.0, 0.0), mz], s, 0.7 * s), 0.5)); // long face
    o.push(add(Ellipsoid(mz + ax * 0.2 + up * 0.15, v(0.8, 0.6, 0.6) * s, m), 0.25)); // upper muzzle
    for w in [-1.0, 1.0] {
        o.push(add(Sphere(mz + off(0.65, 0.3, w * 0.38), 0.32 * s), 0.1)); // flared nostril wings
        o.push(sub(Ellipsoid(mz + off(0.85, 0.25, w * 0.38), v(0.18, 0.2, 0.25) * s, m), 0.03)); // nostrils
        let e = hc + off(0.3, 0.4, w * 0.95);
        o.push(add(Sphere(e, 0.32 * s), 0.04)); // rolling eyes
        o.push(sub(Sphere(e + side * (w * 0.18) + up * 0.2, fp(0.15, 0.18)), 0.02));
        o.push(add(Cone(hc + off(-0.6, 1.0, w * 0.6), hc + off(-1.8, 1.2, w * 0.9), fp(0.45, 0.5), rf(0.2)), 0.1)); // laid-back ears
        for (a0, a1) in [((0.4, 0.6), (1.4, 0.1)), ((-0.2, 0.2), (1.0, -0.4)), ((1.2, -0.2), (2.0, 0.3))] {
            let (v0, v1) = (hc + off(a0.0, a0.1, w * 0.92), hc + off(a1.0, a1.1, w * 0.82));
            let vein = spline(&[v0, (v0 + v1) / 2.0 + up * 0.15 + side * (w * 0.05), v1], 2);
            o.push(add(even(&vein, fp(0.22, 0.36)), 0.05)); // swollen veins
        }
    }
    let gape = 0.65f64; // the lower jaw thrown wide in a scream
    let jd = (ax * gape.cos() - up * gape.sin()).unit();
    let ju = side.cross(jd);
    let jm = M3([side, jd, ju]);
    let jw = hc + off(0.8, -0.75, 0.0);
    o.push(sub(Cuboid(mz - up * (0.55 * s) - ax * 0.1, v(0.55, 1.3, 0.32) * s, 0.05, m), 0.05)); // gaping mouth
    o.push(add(taper(&[jw, jw + jd * (2.4 * s)], 0.62 * s, 0.45 * s), 0.2)); // lower jaw
    o.push(add(Ellipsoid(jw + jd * (2.5 * s), v(0.55, 0.42, 0.32) * s, jm), 0.15)); // chin
    for w in [-1.0, 1.0] {
        let lip = [off(-0.6, -0.25, w * 0.6), off(0.3, -0.3, w * 0.55), off(0.75, -0.25, w * 0.2), off(0.8, -0.25, 0.0)];
        o.push(add(even(&spline(&lip.map(|p| mz + p), 2), fp(0.29, 0.46)), 0.08)); // curled-back lips
        let lb = jw + jd * (2.5 * s) + ju * (0.25 * s);
        let lip = [jw + (jd * 0.8 + side * (w * 0.55) + ju * 0.3) * s, lb + side * (w * 0.4 * s), lb];
        o.push(add(even(&spline(&lip, 2), fp(0.29, 0.46)), 0.08));
    }
    for j in 0..5 {
        let x = (j as f64 - 2.0) * 0.24;
        o.push(add(Cuboid(mz + off(0.55, -0.32, x), v(fp(0.13, 0.18), fp(0.16, 0.2), 0.17), 0.03, m), 0.01)); // teeth
        let c = jw + (jd * 2.1 + ju * 0.35 + side * (x * 0.8)) * s;
        o.push(add(Cuboid(c, v(fp(0.1, 0.15), fp(0.13, 0.16), 0.15), 0.03, jm), 0.01));
    }
    // ragged neck stump trailing tendrils of mane
    let nk = hc - off(1.3, 0.0, 0.0);
    for j in 0..7 {
        let a = j as f64 * TAU / 7.0;
        let d = side * a.cos() + up * a.sin();
        let p = nk + d * (0.8 * s);
        let q = spline(&[p, p - ax * 0.6 + d * 0.3 - UP * 0.4, p - ax * 0.8 + d * 0.4 + v(-0.4, 0.0, -1.6 - 0.3 * (j % 3) as f64)], 2);
        o.push(add(Tube::new(&q, &[fp(0.42, 0.5), fp(0.4, 0.5), fp(0.36, 0.48), fp(0.32, 0.47), rf(0.28)], false), 0.12));
    }
    for j in 0..5 {
        let p = hc + off(-0.9, 1.0, 0.0) + side * ((j as f64 - 2.0) * 0.35);
        let q = spline(&[p, p + up * 0.3 + ax * 0.6, p + ax * 1.2 + v(-0.3, 0.0, -0.8)], 2);
        o.push(add(Tube::new(&q, &[fp(0.36, 0.5), fp(0.34, 0.48), fp(0.32, 0.47), fp(0.3, 0.47), rf(0.28)], false), 0.1)); // forelock
    }

    // the path below: a dropped waraji sandal
    let ws = v(-3.0, -6.0, g + 0.2);
    let rw = rot(0.0, 0.0, 25.0);
    let on_sole = |x: f64, y: f64, z: f64| ws + rw * v(x, y, z);
    let strap = fp(0.29, 0.46);
    o.push(add(Ellipsoid(ws, v(0.95, 1.9, fp(0.38, 0.46)), rw), 0.05)); // woven straw sole
    if !cfg.fdm {
        for t in linspace(-1.4, 1.4, 8) {
            o.push(sub(Cuboid(on_sole(0.0, t, 0.38), v(0.9, 0.05, 0.06), 0.02, rw), 0.01)); // weave
        }
    }
    o.push(add(even(&spline(&[on_sole(-0.7, -0.6, 0.2), on_sole(0.0, -1.3, 0.55), on_sole(0.7, -0.6, 0.2)], 2), strap), 0.04)); // toe loop
    o.push(add(even(&spline(&[on_sole(-0.8, 0.6, 0.2), on_sole(-1.6, 1.4, 0.15), on_sole(-1.1, 2.4, 0.15)], 2), strap), 0.04)); // loose tie
    // a broken halter
    let hb = v(2.6, -7.6, g + 0.3);
    o.push(add(Ring(hb, v(0.15, 0.0, 1.0).unit(), 1.0, fp(0.3, 0.47)), 0.04)); // noseband
    let lead = [v(1.0, 0.0, 0.0), v(2.2, 0.9, 0.0), v(3.4, 0.2, 0.0), v(4.2, 1.0, 0.0)].map(|p| hb + p);
    o.push(add(even(&spline(&lead, 2), fp(0.3, 0.47)), 0.04)); // snapped lead
    o.push(add(Cuboid(hb + v(-1.0, 0.0, 0.05), v(0.25, 0.4, fp(0.25, 0.4)), 0.06, M3::ID), 0.03)); // buckle
    // a chochin lantern lying on its side
    let lc = v(-6.2, -1.6, g + 0.75);
    let ld = v(1.0, 0.4, 0.0).unit();
    o.push(add(even(&[lc - ld, lc + ld], 0.75), 0.08));
    for t in linspace(-0.7, 0.7, 5) {
        o.push(add(Ring(lc + ld * t, ld, 0.76, fp(0.1, 0.22)), 0.02)); // ribs
    }
    for w in [-1.0, 1.0] {
        o.push(add(even(&[lc + ld * w, lc + ld * (w * 1.25)], 0.55), 0.04)); // caps
    }
    o.push(add(Ring(lc + ld * 1.45 + UP * 0.2, ld.cross(UP).unit(), 0.4, fp(0.14, 0.3)), 0.04)); // handle
    // roadside stone marker
    let sm = v(-7.2, 3.5, g);
    o.push(add(Cuboid(sm + UP * 2.0, v(0.8, 0.6, 2.2), 0.3, M3::ID), 0.1));
    o.push(add(Cone(sm + UP * 4.0, sm + UP * 4.9, 0.95, 0.35), 0.1));

    let crown = l2.iter().map(|p| p[2]).fold(f64::MIN, f64::max) + 1.4 - h;
    let solid = finish(cfg, DIAM, 20.0, 0.08, &o, Style::Earth, SEED)?;
    Ok(Built { info: vec![("head_top", crown)], ..solid.into() })
}
