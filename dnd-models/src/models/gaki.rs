//! Gaki, Medium, 25 mm base: the hungry ghost of Japanese Buddhist folklore, with skeletal limbs, a hugely swollen
//! belly, a tiny mouth and a needle-thin throat. It kneels in a graveyard over a toppled offering bowl, clawing at the
//! spilled rice with one hand and cramming it toward its mouth with the other, beside a weathered grave marker and a
//! burnt-out incense holder whose smoke curls up into a ghost-fire. Base: earth.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::undead::{even, finish, flat, relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 5454;
    let (_, h, _) = base_dims(DIAM);
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let nz = Arc::new(Noise3::new(0.5, SEED));
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    let skin = || relief(&nz, 0.03, V3::splat(1.5));
    let vr = fp(0.13, 0.2); // raised vein or tendon, half sunk
    let mut o = Vec::new();

    // kneeling legs: knees on the ground, shins back, bony feet
    let pel = v(0.0, 0.6, g + 3.4);
    for sx in [-1.0, 1.0] {
        let hip = pel + v(sx * 0.9, 0.0, -0.2);
        let kn = v(sx * 1.4, -1.6, g + 0.6);
        let an = v(sx * 1.3, 2.4, g + 0.55);
        o.push(add(taper(&[hip, kn], fp(0.55, 0.62), fp(0.38, 0.5)), 0.25)); // thin thigh
        o.push(add(Sphere(kn, 0.55), 0.15)); // knobbed knee
        o.push(add(Ellipsoid(kn + v(0.0, -0.45, 0.15), v(0.36, 0.22, 0.32), M3::ID), 0.08)); // kneecap
        for dx in [-0.22, 0.22] {
            o.push(add(Sphere(kn + v(dx * sx, 0.1, 0.25), 0.32), 0.08)); // condyles
        }
        o.push(add(taper(&[kn, an], fp(0.38, 0.5), fp(0.3, 0.47)), 0.2)); // shin along the ground
        if !cfg.fdm {
            o.push(add(taper(&[kn + v(0.0, 0.4, 0.38), an + v(0.0, -0.4, 0.25)], vr + 0.05, vr), 0.06)); // shin bone ridge
        }
        o.push(add(Sphere(an + v(sx * 0.22, 0.0, 0.05), 0.3), 0.08)); // ankle knob
        o.push(add(Ellipsoid(an + v(0.0, 0.9, 0.05), v(fp(0.45, 0.52), 1.0, fp(0.32, 0.52)), M3::ID), 0.15)); // foot, sole up
        if !cfg.fdm {
            for j in [0.0, 1.0, 2.0] {
                let (a, b) = (v(sx * (0.2 * j - 0.2), 0.3, 0.3), v(sx * (0.25 * j - 0.25), 1.6, 0.25));
                o.push(add(even(&[an + a, an + b], vr), 0.04)); // tendons on the foot
            }
        }
    }
    o.push(add(Displace(Ellipsoid(pel, v(1.5, 1.2, 1.0), M3::ID), skin(), 0.05), 0.4)); // bony hips
    for sx in [-1.0, 1.0] {
        o.push(add(Sphere(pel + v(sx * 1.25, -0.5, 0.45), 0.38), 0.2)); // hip bones jutting
    }
    let cloth = Ellipsoid(pel + v(0.0, -0.2, -0.3), v(1.6, 1.3, 0.6), M3::ID);
    o.push(add(Displace(cloth, relief(&nz, 0.08, V3::splat(2.0)), 0.09), 0.2)); // loincloth

    // distended belly, taut and veined; hollow ribbed chest; knobbed spine
    let belly = pel + v(0.0, -1.2, 1.6);
    let br = v(2.0, 2.0, 1.9);
    o.push(add(Ellipsoid(belly, br, M3::ID), 0.5));
    o.push(sub(Sphere(belly + v(0.0, -2.0, -0.1), 0.2), 0.05)); // navel
    let on_belly = |az: f64, el: f64| {
        let q = v(az.sin() * el.cos(), -az.cos() * el.cos(), el.sin());
        belly + q.zip(br, |a, b| a * b) - q.zip(br, |a, b| a / b).unit() * 0.04
    };
    for (az, el, daz, del) in [(0.25, -0.1, 0.7f64, 0.55), (-0.3, 0.05, -0.75, 0.45), (0.5, -0.35, 0.9, -0.1), (-0.55, -0.3, -0.85, 0.05)] {
        let pts: Vec<V3> = linspace(0.0, 1.0, 6).map(|t| on_belly(az + daz * t + 0.08 * (9.0 * t).sin(), el + del * t)).collect();
        o.push(add(even(&pts, vr), 0.04)); // vein
        let branch = on_belly(az + daz * 0.6 + 0.25 * daz.signum(), el + del * 0.6 - 0.3);
        o.push(add(even(&[pts[3], branch], vr), 0.04));
    }
    let ch = pel + v(0.0, -0.6, 4.2);
    o.push(add(Displace(Ellipsoid(ch, v(1.5, 1.1, 1.3), M3::ID), skin(), 0.05), 0.5)); // narrow chest
    for j in 0..5 {
        let z = 0.8 - 0.42 * j as f64;
        let rib = [v(-1.35, 0.2, z - 0.15), v(-0.6, -1.05, z), v(0.0, -0.95, z - 0.3), v(0.6, -1.05, z), v(1.35, 0.2, z - 0.15)];
        o.push(add(even(&spline(&rib.map(|p| ch + p), 2), fp(0.27, 0.42)), 0.06));
    }
    for sx in [-1.0, 1.0] {
        o.push(add(even(&[ch + v(sx * 0.2, -0.85, 1.25), ch + v(sx * 1.45, -0.3, 1.05)], fp(0.27, 0.42)), 0.06)); // collarbone
    }
    // spine knobs down the back, each half sunk: from behind, the first point of the body so far at that height
    let body = |p: V3| {
        o.iter().fold(1e3, |d, op| if op.cut { smax(d, -op.prim.at(p), op.k) } else { smin(d, op.prim.at(p), op.k) })
    };
    let knobs: Vec<V3> = (0..6)
        .filter_map(|j| linspace(3.0, -1.0, 401).map(|y| pel + v(0.0, y, 0.6 + 0.65 * j as f64)).find(|&p| body(p) < 0.0))
        .collect();
    o.extend(knobs.into_iter().map(|p| add(Sphere(p, fp(0.3, 0.46)), 0.1)));

    // needle-thin neck and a gaunt, skull-like head: pointed chin, hollow temples, skin stretched tight
    let hc = ch + v(0.0, -0.9, 3.0);
    o.push(add(Cone(ch + v(0.0, -0.3, 1.0), hc + v(0.0, 0.4, -1.2), fp(0.34, 0.5), fp(0.3, 0.48)), 0.15));
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            o.push(add(even(&[hc + v(sx * 0.22, 0.1, -1.4), ch + v(sx * 0.25, -0.75, 1.3)], 0.14), 0.05)); // neck tendons
        }
    }
    o.push(add(Ellipsoid(hc + v(0.0, 0.25, 0.35), v(1.55, 1.6, 1.5), M3::ID), 0.25)); // cranium
    o.push(add(Cone(hc + v(0.0, -0.55, -0.1), hc + v(0.0, -1.15, -1.75), 1.15, 0.32), 0.5)); // face tapering to the chin
    let fy = hc[1] - 1.55;
    let face = |x: f64, y: f64, z: f64| v(x, fy + y, hc[2] + z);
    o.push(add(Ellipsoid(face(0.0, 0.35, 0.65), v(1.25, 0.4, 0.32), M3::ID), 0.4)); // brow ridge
    for sx in [-1.0, 1.0] {
        o.push(sub(Ellipsoid(hc + v(sx * 1.45, -0.55, 0.3), v(0.42, 0.62, 0.55), M3::ID), 0.25)); // hollow temple
        o.push(sub(Ellipsoid(face(sx * 0.88, 0.65, -1.0), v(0.35, 0.35, 0.42), M3::ID), 0.2)); // sunken cheek
        let e = face(sx * 0.58, 0.12, 0.15);
        o.push(sub(Ellipsoid(e, v(0.46, fp(0.36, 0.3), 0.42), M3::ID), 0.2)); // deep socket
        o.push(add(Sphere(e + v(0.0, 0.2, -0.03), fp(0.3, 0.36)), 0.08)); // small staring eye
        o.push(add(Ellipsoid(face(sx * 0.98, 0.45, -0.45), v(0.38, 0.28, 0.3), M3::ID), 0.12)); // sharp cheekbone
        o.push(add(Ellipsoid(hc + v(sx * 1.58, 0.25, 0.0), v(fp(0.22, 0.45), 0.48, 0.65), M3::ID), 0.15)); // ear
    }
    o.push(add(Cone(face(0.0, 0.1, -0.05), face(0.0, -0.2, -0.5), fp(0.16, 0.4), fp(0.24, 0.45)), 0.1)); // nose
    let mc = face(0.0, 0.35, -1.08);
    o.push(add(Ring(mc, v(0.0, 1.0, 0.2).unit(), 0.22, fp(0.15, 0.22)), 0.05)); // puckered tiny mouth
    o.push(sub(Sphere(mc + v(0.0, -0.15, 0.0), 0.15), 0.02));

    // thin arms with knobbed joints and tendons: one clawing at the rice, one cramming it toward the mouth
    let bowl = v(1.2, -5.0, g + 0.6);
    let sh = ch + v(1.4, 0.0, 0.7);
    let el = sh + v(0.9, -1.0, -2.4);
    let hd = bowl + v(-0.6, 1.1, 0.5);
    let sh2 = ch + v(-1.4, 0.0, 0.7);
    let el2 = sh2 + v(-1.2, -1.6, -1.2);
    let hd2 = mc + v(-0.3, -0.9, -0.3);
    for (s, e, w) in [(sh, el, hd), (sh2, el2, hd2)] {
        o.push(add(taper(&[s, e], fp(0.4, 0.5), fp(0.3, 0.47)), 0.2)); // upper arm
        o.push(add(Sphere(e, 0.42), 0.1)); // knobbed elbow
        let fa = (w - e).unit();
        let sd = fa.cross(UP).unit();
        for &t in if cfg.fdm { &[0.0][..] } else { &[-0.12, 0.12] } {
            let bone = [e + sd * t, w + sd * (t * 0.8) - fa * 0.35];
            o.push(add(taper(&bone, fp(0.28, 0.52), fp(0.26, 0.5)), 0.12)); // forearm: two bones under the skin
        }
        o.push(add(Sphere(w - fa * 0.35, 0.3), 0.08)); // wrist knob
        o.push(add(even(&[e + fa * 0.5 + UP * 0.18, w - fa * 0.5 + UP * 0.16], vr), 0.04)); // tendon
    }
    for (w, fwd) in [(hd, v(0.2, -1.0, -0.6)), (hd2, v(0.6, 0.3, 0.5))] {
        o.push(add(Ellipsoid(w, v(0.4, 0.45, fp(0.28, 0.46)), M3::ID), 0.1));
        let side = fwd.cross(UP).unit();
        for j in 0..4 {
            let d = (fwd + side * ((j as f64 - 1.5) * 0.35)).unit();
            let fr = fp(0.2, 0.46);
            o.push(add(Tube::new(&[w + d * 0.3, w + d * 0.9, w + d * 1.4 - UP * 0.25], &[fr, fr, rf(0.16)], false), 0.04)); // finger
            o.push(add(Sphere(w + d * 0.32, fr + 0.06), 0.03)); // knuckles
            o.push(add(Sphere(w + d * 0.9, fr + 0.04), 0.03));
        }
    }
    o.push(add(Sphere(hd2 + v(0.4, 0.15, 0.25), 0.3), 0.05)); // a clump of rice in the fist

    // a lacquered offering bowl knocked on its side, rice spilling from it
    let ba = v(1.0, -0.15, 0.2).unit(); // the way its mouth faces: side-on to the front view
    let cb = bowl + UP * 0.75;
    let (bro, bt) = (1.45, fp(0.33, 0.48));
    let shell = move |p: V3| {
        let q = p - cb;
        ((q.len() - (bro - bt)).abs() - bt).max(q.dot(ba) - 0.35)
    };
    o.push(add(Func(shell, cb - V3::splat(2.0), cb + V3::splat(2.0)), 0.08));
    let rim = ((bro - bt).powi(2) - 0.35f64.powi(2)).max(0.0).sqrt();
    o.push(add(Ring(cb + ba * 0.35, ba, rim, bt + 0.06), 0.05)); // lacquered rim
    o.push(add(Ring(cb - ba * (bro - 0.15), ba, 0.6, fp(0.22, 0.32)), 0.1)); // foot ring
    let mouth = cb + ba * 0.2;
    let grain = v(0.36, 0.26, 0.26);
    let across = ba.cross(UP).unit();
    for _ in 0..22 {
        rng.unit(); // a draw the original does not use
        let mut q = mouth + ba * rng.uniform(-0.6, 0.4);
        q += across * rng.uniform(-0.8, 0.8);
        q.0[2] = q[2].min(cb[2] - 0.2 + rng.uniform(-0.3, 0.3));
        let tilt = rng.uniform(0.0, 90.0);
        o.push(add(Ellipsoid(q, grain, rot(tilt, 0.0, rng.uniform(0.0, 180.0))), 0.05)); // rice heaped in the mouth
    }
    let su = v(ba[0], ba[1], 0.0).unit();
    let sv = v(-su[1], su[0], 0.0);
    for _ in 0..46 {
        let dist = rng.uniform(0.6, 3.6);
        let spread = (0.4 + 0.35 * dist) * rng.uniform(-1.0, 1.0);
        let mut q = mouth + su * dist + sv * spread;
        q.0[2] = g + 0.06;
        o.push(add(Ellipsoid(q, grain, rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.05)); // grain on the ground
    }

    // grave marker with offerings
    let gm = v(-5.6, 4.4, g);
    let stone = Cuboid(gm + UP * 3.6, v(1.4, 1.0, 3.6), 0.2, M3::ID);
    o.push(add(Displace(stone, relief(&nz, 0.08, V3::splat(2.0)), 0.1), 0.2));
    o.push(add(Cone(gm + UP * 7.1, gm + UP * 7.9, 1.2, 0.5), 0.2));
    o.push(sub(Cuboid(gm + v(0.0, -1.0, 4.0), v(0.65, 0.18, 2.4), 0.08, M3::ID), 0.04)); // carved panel
    o.push(add(Cuboid(gm + v(0.0, -0.3, 0.5), v(2.0, 1.8, 0.5), 0.2, M3::ID), 0.2)); // plinth
    let cup = gm + v(1.1, -1.45, 1.0);
    o.push(add(Cone(cup, cup + UP * 0.55, 0.45, 0.62), 0.05)); // sake cup
    o.push(sub(Sphere(cup + UP * 0.95, fp(0.55, 0.5)), 0.03));
    let vase = gm + v(-1.1, -1.4, 1.0);
    o.push(add(Cone(vase, vase + UP * 1.3, 0.42, 0.32), 0.05)); // flower vase
    o.push(add(Ring(vase + UP * 1.3, UP, 0.38, fp(0.15, 0.25)), 0.03));
    for (j, d) in [v(-0.5, -0.3, 2.4), v(0.1, -0.5, 2.8), v(0.55, -0.2, 2.3)].into_iter().enumerate() {
        let tip = vase + d; // chrysanthemum
        o.push(add(Cone(vase + UP * 1.1, tip, fp(0.32, 0.47), fp(0.32, 0.47)), 0.03));
        o.push(add(Sphere(tip, 0.32), 0.05));
        for k in 0..8 {
            let a = k as f64 * PI / 4.0 + j as f64;
            let petal = v(0.3, fp(0.22, 0.28), fp(0.28, 0.32));
            o.push(add(Ellipsoid(tip + flat(a) * 0.3 + UP * 0.02, petal, rot(0.0, 0.0, a.to_degrees())), 0.04));
        }
    }

    // incense, its smoke curling up into a floating onibi ghost-fire
    let ic = v(-3.0, 0.8, g + 0.5);
    o.push(add(Cone(ic, ic + UP * 0.9, 0.9, 1.0), 0.1)); // holder
    for j in 0..3 {
        let j = j as f64;
        o.push(add(Cone(ic + v(-0.4 + 0.4 * j, 0.0, 0.9), ic + v(-0.45 + 0.4 * j, 0.05 * j, 1.8 - 0.3 * j), rf(0.2), rf(0.18)), 0.03)); // stubs
    }
    let oc = v(-3.4, -1.0, g + 7.2);
    let smoke = [ic + UP * 1.75, ic + v(0.5, -0.4, 3.2), ic + v(-0.4, -0.9, 4.6), oc + v(0.2, 0.3, -1.0)];
    o.push(add(even(&spline(&smoke, 4), fp(0.34, 0.47)), 0.1));
    o.push(add(Sphere(oc, 0.95), 0.2)); // body of the flame
    let tongue = [v(0.0, 0.0, 0.2), v(0.12, 0.05, 1.1), v(-0.2, 0.0, 2.05), v(0.3, -0.1, 3.0)].map(|p| oc + p);
    o.push(add(taper(&spline(&tongue, 5), 0.9, fp(0.22, 0.45)), 0.2)); // drawn out into one curling tip; side tongues read as fingers

    let top = (hc[2] + 1.85).max(oc[2] + 3.1) - h;
    let solid = finish(cfg, DIAM, 15.0, 0.07, &o, Style::Earth, SEED)?;
    Ok(Built { info: vec![("head_top", top)], ..solid.into() })
}
