//! Kyokotsu, Medium, 25 mm base: the crazy bones of Japanese folklore (Toriyama Sekien), a skeletal ghost with wild
//! white hair and a tattered burial robe that hauls itself out of the old well its bones were thrown into. Bony hands
//! grip the stone curb under the well's gabled frame, windlass and pulley; the bucket dangles beside it. Base: rocky.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::undead::{even, finish, flat, relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4545;
    const X: V3 = v(1.0, 0.0, 0.0);
    let (_, h, r_top) = base_dims(DIAM);
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let nz = Arc::new(Noise3::new(0.8, SEED));
    let g = h + 0.2;
    let (rw, tw) = (4.6, g + 3.6); // outer radius and top of the well
    let well = |z: f64| v(0.0, 1.5, z); // on the well's axis
    let from_axis = |p: V3| p[0].hypot(p[1] - 1.5);
    let mut o = Vec::new();

    // stone well-curb: a ring of fitted blocks with a rim
    let curb = move |p: V3| {
        let r = from_axis(p);
        (r - rw).max(rw - 1.3 - r).max(p[2] - tw).max(g - 0.5 - p[2])
    };
    o.push(add(Func(curb, well(g - 0.6) - v(rw + 0.2, rw + 0.2, 0.0), well(tw + 0.1) + v(rw + 0.2, rw + 0.2, 0.0)), 0.05));
    for z in [g + 1.2, g + 2.4] {
        o.push(sub(Ring(well(z), UP, rw + 0.05, fp(0.12, 0.18)), 0.02)); // block courses
    }
    for j in 0..12 {
        let a = j as f64 * TAU / 12.0 + if j % 2 == 1 { 0.26 } else { 0.0 };
        let p = well(g + 1.8) + flat(a) * (rw + 0.05);
        o.push(sub(Cuboid(p, v(0.18, 0.18, 1.9), 0.02, rot(0.0, 0.0, a.to_degrees())), 0.02)); // vertical joints
    }
    o.push(add(Ring(well(tw), UP, rw - 0.65, 0.55), 0.1)); // rim
    let water = move |p: V3| (from_axis(p) - (rw - 1.2)).max(p[2] - (g + 1.6)).max(g - 0.5 - p[2]);
    o.push(add(Func(water, well(g - 0.6) - v(rw, rw, 0.0), well(g + 1.7) + v(rw, rw, 0.0)), 0.05)); // dark water plugs the shaft

    // wooden frame, windlass, pulley, rope and bucket
    for sx in [-1.0, 1.0] {
        o.push(add(Cuboid(well(g + 7.0) + v(sx * (rw + 0.1), 1.0, 0.0), v(fp(0.4, 0.5), fp(0.4, 0.5), 7.2), 0.05, M3::ID), 0.03)); // posts
    }
    let beam = v(0.0, 2.5, g + 13.8);
    o.push(add(Cuboid(beam, v(rw + 1.0, fp(0.45, 0.5), fp(0.4, 0.5)), 0.05, M3::ID), 0.03));
    for sy in [-1.0, 1.0] {
        let slope = Cuboid(beam + v(0.0, sy * 0.95, 1.0), v(rw + 1.4, 1.15, fp(0.3, 0.47)), 0.06, rot(sy * -38.0, 0.0, 0.0));
        o.push(add(slope, 0.05)); // small gabled roof
    }
    o.push(add(even(&[beam + v(-rw - 1.4, 0.0, 1.75), beam + v(rw + 1.4, 0.0, 1.75)], fp(0.3, 0.5)), 0.05)); // ridge pole
    for sx in [-1.0, 1.0] {
        o.push(add(Cuboid(beam + v(sx * (rw + 0.1), 0.0, 0.7), v(fp(0.3, 0.47), 0.3, 0.75), 0.05, M3::ID), 0.04)); // gable struts
    }
    let axle = v(0.0, 2.5, g + 11.0);
    o.push(add(even(&[axle - X * (rw + 0.6), axle + X * (rw + 0.6)], fp(0.3, 0.48)), 0.04)); // windlass axle
    o.push(add(even(&[axle - X * 1.5, axle + X * 1.5], 0.65), 0.06)); // drum
    if !cfg.fdm {
        for x in linspace(-1.3, 1.3, 7) {
            o.push(add(Ring(axle + X * x, X, 0.66, 0.16), 0.02)); // coils of rope on the drum
        }
    }
    let ce = axle + X * (rw + 0.6);
    o.push(add(even(&[ce, ce + v(0.0, -0.2, -1.4)], fp(0.28, 0.48)), 0.04)); // crank arm
    o.push(add(even(&[ce + v(0.0, -0.2, -1.4), ce + v(0.9, -0.2, -1.4)], fp(0.3, 0.48)), 0.04)); // crank handle
    let pw = beam + v(1.2, 0.0, -1.0);
    o.push(add(Ring(pw, v(0.0, 1.0, 0.0), 0.7, fp(0.28, 0.47)), 0.03)); // pulley wheel
    o.push(add(even(&[pw + v(0.0, -0.4, 0.0), pw + v(0.0, 0.4, 0.0)], fp(0.28, 0.47)), 0.02));
    o.push(add(even(&[beam + v(1.2, 0.0, -0.3), pw], fp(0.28, 0.47)), 0.02));
    let bk = pw + v(0.7, 0.0, -6.6);
    o.push(add(even(&[pw + X * 0.7, bk + UP], fp(0.28, 0.47)), 0.02)); // rope
    let bucket = move |p: V3| {
        let q = p - bk;
        (q[0].hypot(q[1]) - (0.85 + 0.1 * q[2])).max(q[2].abs() - 0.8)
    };
    o.push(add(Func(bucket, bk - V3::splat(1.3), bk + V3::splat(1.3)), 0.03));
    o.push(add(Ring(bk + UP * 0.3, UP, 0.92, fp(0.15, 0.3)), 0.02)); // its hoop

    // the skeletal ghost rising from the shaft
    let sp = v(-0.3, 0.9, g + 1.0);
    let column = spline(&[sp, sp + v(0.0, -0.4, 3.0), sp + v(0.0, -1.2, 6.0), sp + v(0.0, -1.8, 8.0)], 4);
    o.push(add(Tube::new(&column, &[1.4, 1.4, 1.35, 1.3, 1.25, 1.2, 1.1, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5], false), 0.4)); // robe out of the shaft
    let rc = sp + v(0.0, -1.3, 6.4);
    o.push(add(Ellipsoid(rc, v(1.5, 1.1, 1.6), rot(20.0, 0.0, 0.0)), 0.3)); // ribcage
    for j in 0..5 {
        let (z, w) = (0.9 - 0.45 * j as f64, 1.35 - 0.06 * j as f64);
        let rib = [v(-w, 0.1, z), v(-w * 0.7, -1.0, z - 0.2), v(0.0, -1.2, z - 0.35), v(w * 0.7, -1.0, z - 0.2), v(w, 0.1, z)];
        o.push(add(even(&spline(&rib.map(|p| rc + p), 2), fp(0.28, 0.47)), 0.05));
    }
    o.push(add(Cuboid(rc + v(0.0, -1.25, 0.1), v(fp(0.28, 0.47), fp(0.28, 0.47), 0.9), 0.05, M3::ID), 0.04)); // sternum
    for sx in [-1.0, 1.0] {
        o.push(add(even(&[rc + v(0.0, -1.0, 1.35), rc + v(sx * 1.4, -0.4, 1.55)], fp(0.28, 0.47)), 0.05)); // collarbones
    }
    // ragged robe draped from the shoulders, open in front (angles from the back, +Y)
    for j in 0..11 {
        let a = (-160.0 + 320.0 * j as f64 / 10.0f64).to_radians();
        if a.abs() > 130f64.to_radians() {
            continue;
        }
        let d = v(a.sin(), a.cos(), 0.0);
        let p = rc + d * 1.35 + v(0.0, 0.2, 1.2);
        o.push(add(Cone(p, p + d * 0.5 + v(0.0, 0.3, -3.2 - 0.6 * (j % 3) as f64), 0.6, rf(0.3)), 0.2));
    }
    // tattered cloth spilling over the well rim: (direction, length)
    for (a, l) in [(-110.0f64, 1.6), (-70.0, 2.2), (-30.0, 1.4), (25.0, 1.9), (70.0, 2.4), (115.0, 1.5), (160.0, 2.0), (-155.0, 1.8)] {
        let d = flat(a.to_radians());
        let q = [
            v(sp[0], sp[1], tw + 0.9) + d * 1.1,
            well(tw + 0.6) + d * (rw - 1.0),
            well(tw + 0.35) + d * (rw - 0.2),
            well(tw - 0.4) + d * (rw + 0.25),
            well(tw - 0.4 - l) + d * (rw + 0.3),
        ];
        o.push(add(taper(&spline(&q, 3), fp(0.55, 0.6), fp(0.3, 0.5)), 0.15));
    }
    // bony arms: humerus, paired radius and ulna, a knot of wrist bones, finger bones over the rim
    for sx in [-1.0, 1.0] {
        let sh = rc + v(sx * 1.5, -0.3, 1.3);
        let hd = v(sx * 2.6, -1.4, tw + 0.55);
        let el = (sh + hd) / 2.0 + v(sx * 0.9, -0.2, 0.9);
        o.push(add(taper(&[sh, el], fp(0.32, 0.5), fp(0.3, 0.48)), 0.08)); // humerus
        o.push(add(Sphere(sh, 0.42), 0.08));
        o.push(add(Sphere(el, 0.4), 0.05));
        if cfg.fdm {
            o.push(add(taper(&[el, hd], 0.5, 0.48), 0.08));
        } else {
            let pe = (hd - el).unit().cross(UP).unit();
            for s in [-1.0, 1.0] {
                let bone = [el + pe * (s * 0.12), (el + hd) / 2.0 + pe * (s * 0.24), hd + pe * (s * 0.12)];
                o.push(add(Tube::new(&bone, &[0.28, 0.27, 0.28], false), 0.04)); // radius and ulna
            }
        }
        for c in [v(0.15, 0.1, 0.05), v(-0.15, 0.05, 0.1), v(0.0, -0.15, -0.05), v(0.1, 0.2, -0.1)] {
            o.push(add(Sphere(hd + c, fp(0.2, 0.35)), 0.05)); // carpals
        }
        o.push(add(Ellipsoid(sh + v(0.0, 0.2, -0.5), v(0.6, 0.6, 0.9), M3::ID), 0.2)); // tattered sleeve
        for k in 0..4 {
            let a = (-35.0 + 23.0 * k as f64).to_radians();
            let d = v(a.sin() * 0.6 + sx * 0.1, -a.cos(), 0.0);
            let f = spline(&[hd, hd + d * 0.7 + UP * 0.1, hd + d - UP * 0.5], 2);
            o.push(add(even(&f, fp(0.28, 0.47)), 0.03)); // finger bones over the rim
            for i in [1, 3] {
                o.push(add(Sphere(f[i], fp(0.3, 0.5)), 0.02)); // knuckles
            }
        }
    }

    // skull, enlarged: cracked cranium, a jaw hanging dislocated, headband
    let sk = 1.2;
    let hc = rc + v(0.0, -0.95, 2.9);
    let on_skull = |x: f64, y: f64, z: f64| hc + v(x, y, z) * sk;
    let (n0, n1) = (rc + v(0.0, -0.4, 1.4), hc + v(0.0, 0.3, -0.9));
    o.push(add(even(&[n0, n1], fp(0.38, 0.5)), 0.1)); // neck vertebrae
    for t in [0.3, 0.65] {
        o.push(add(Sphere(n0 + (n1 - n0) * t, 0.45), 0.06));
    }
    o.push(add(Ellipsoid(hc, v(1.05, 1.2, 1.15) * sk, M3::ID), 0.2));
    o.push(add(Ellipsoid(on_skull(0.0, -0.6, -0.7), v(0.85, 0.6, 0.45), M3::ID), 0.2)); // upper jaw and cheekbones
    let jw = on_skull(0.25, -0.75, -1.45);
    let askew = rot(25.0, 14.0, 10.0);
    o.push(add(Ellipsoid(jw, v(0.72, 0.58, 0.3), askew), 0.08)); // jaw hanging open, knocked askew
    o.push(add(even(&[on_skull(0.8, -0.3, -0.7), jw + v(0.6, 0.15, 0.1)], fp(0.22, 0.48)), 0.05)); // one hinge still holding
    for sx in [-1.0, 1.0] {
        o.push(sub(Sphere(on_skull(sx * 0.45, -1.05, 0.0), 0.4 * sk), 0.06)); // deep sockets
    }
    o.push(sub(Cone(on_skull(0.0, -1.2, -0.25), on_skull(0.0, -1.1, -0.65), fp(0.2, 0.24), 0.14), 0.03)); // nasal hole
    for j in 0..6 {
        let c = on_skull(-0.45 + 0.18 * j as f64, -1.15, -0.95);
        o.push(add(Cuboid(c, v(fp(0.1, 0.15), fp(0.13, 0.17), 0.18), 0.03, M3::ID), 0.01)); // upper teeth
    }
    for j in 0..5 {
        let c = jw + v(-0.36 + 0.18 * j as f64, -0.38, 0.22);
        o.push(add(Cuboid(c, v(fp(0.1, 0.15), fp(0.12, 0.16), 0.15), 0.03, askew), 0.01)); // teeth in the hanging jaw
    }
    if !cfg.fdm {
        for (a, b) in [
            (v(0.3, -0.5, 1.05), v(0.75, 0.2, 1.2)),
            (v(0.75, 0.2, 1.2), v(1.05, 0.6, 0.6)),
            (v(-0.6, -0.2, 1.15), v(-0.2, 0.4, 1.35)),
        ] {
            o.push(sub(even(&[hc + a * sk, hc + b * sk], 0.07), 0.02)); // cracks
        }
    }
    let half = fp(0.3, 0.47);
    let band = move |p: V3| {
        let q = p - hc;
        ((q[1] + 1.2).abs() - half).max(q[0].abs() + 0.8 * (q[2] - 0.6) - 0.55).max(0.35 - q[2])
    };
    o.push(add(Func(band, hc - V3::splat(1.8), hc + V3::splat(1.8)), 0.06)); // hitai-kakushi

    // long white hair falling and tangling round the shoulders and over the rim, the rest streaming back
    let mut rng = Rng::new(SEED);
    let mut stray = || v(rng.normal(0.0, 0.25), rng.normal(0.0, 0.25), 0.0);
    for j in 0..13 {
        let a = (-130.0 + 260.0 * j as f64 / 12.0f64).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let p = hc + d * sk + v(0.0, 0.1, 0.6);
        let q = if a.abs() < 60f64.to_radians() {
            let l = 2.6 + 0.8 * (j * 5 % 4) as f64 / 3.0;
            let side = if j % 2 == 0 { 0.3 } else { -0.3 };
            spline(&[p, p + d * 0.6 + v(0.0, 0.9, 0.0) + stray(), p + d + v(0.0, l, -1.6) + stray(), p + d * 1.2 + v(side, l + 0.5, -3.2) + stray()], 3)
        } else {
            let q = well(tw + 0.55) + v(a.sin(), a.cos() * 0.4 - 0.6, 0.0) * (rw - 0.65);
            let mid = (p + q) / 2.0 + d * 0.9 - UP * 0.3;
            spline(&[p, p + d * 0.7 - UP * 1.2 + stray(), mid + stray(), q + stray() * 0.5, q + v(a.sin() * 0.9, 0.0, -1.0)], 3)
        };
        o.push(add(taper(&q, fp(0.42, 0.52), fp(0.32, 0.5)), 0.12));
    }

    // weeds round the well, moss on the curb stones
    for j in 0..9 {
        let a = j as f64 * TAU / 9.0 + 0.4;
        let b = well(g - 0.2) + flat(a) * (rw + 0.8);
        if b[0].hypot(b[1]) <= r_top - 0.8 {
            o.push(add(Cone(b, b + flat(a) * 0.4 + UP * (1.8 + 0.5 * (j % 3) as f64), fp(0.38, 0.5), rf(0.25)), 0.06));
        }
    }
    let mut rng = Rng::new(SEED + 7);
    for _ in 0..14 {
        let a = rng.uniform(0.0, TAU);
        let z = rng.choice(&[tw + 0.25, g + 0.6, g + 1.8, g + 3.0]);
        let (r, lie) = if z > tw { (rw - 0.6, 0.0) } else { (rw, 90.0) };
        let clump = Ellipsoid(well(z) + flat(a) * r, v(0.75, 0.75, 0.35), rot(0.0, lie, a.to_degrees()));
        o.push(add(Displace(clump, relief(&nz, 0.08, V3::splat(6.0)), 0.1), 0.15));
    }

    let solid = finish(cfg, DIAM, 19.0, 0.075, &o, Style::Rocky, SEED)?;
    Ok(Built { info: vec![("head_top", beam[2] + 2.0 - h)], ..solid.into() })
}
