//! Giant Wasp, Medium, 25 mm base: a dog-sized wasp crouched on its own nest, which has come down and split open. Wings
//! raised in a V, mandibles spread, the gaster arched over the back of the nest with the sting out. The nest lies on its
//! side with the torn mouth of the striped paper envelope to the front, so both combs show their cells: open ones, capped
//! ones, a grub looking out. A broken piece of comb and a fallen grub lie on the rocky ground. Base: rocky.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::insect::{hex_cell, knee, level_side, segment, Wing, WingShape};
use crate::kits::undead::{spline, taper};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 13;

/// Spacing of the comb cells: their walls are 0.72 mm thick (FDM 1.05).
fn cell(cfg: &Cfg) -> f64 {
    cfg.pick(1.7, 1.95)
}

/// Values at evenly spaced stations of 0..1, joined smoothly.
fn profile(t: f64, r: &[f64]) -> f64 {
    let x = t.clamp(0.0, 1.0) * (r.len() - 1) as f64;
    let i = (x as usize).min(r.len() - 2);
    let u = x - i as f64;
    let at = |k: i64| r[(i as i64 + k).clamp(0, r.len() as i64 - 1) as usize];
    let (m0, m1) = ((at(1) - at(-1)) / 2.0, (at(2) - at(0)) / 2.0);
    let (a, b) = (u * u, u * u * u);
    at(0) * (2.0 * b - 3.0 * a + 1.0) + m0 * (b - 2.0 * a + u) + at(1) * (3.0 * a - 2.0 * b) + m1 * (b - a)
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A round of comb: center, frame (cells open along its third axis), radius, half thickness.
fn comb(c: V3, fr: M3, r: f64, half: f64, broken: bool, cfg: &Cfg) -> impl Prim + 'static {
    let (space, hole, floor) = (cell(cfg), cfg.pick(0.49, 0.45), half - 0.75);
    let nz = Noise3::new(1.6, SEED + 9);
    // signed distance to the outline of the comb, negative inside
    let outline = move |x: f64, y: f64| {
        let side = x.hypot(y) - r - 0.35 * nz.at(v(x, y, 0.0));
        if broken { side.max(x * 0.8 + y * 0.6 - 1.9 - 0.7 * nz.at(v(y * 1.6, x * 1.6, 5.0))) } else { side }
    };
    let at = move |p: V3| {
        let q = fr.inv(p - c);
        let (side, slab) = (outline(q[0], q[1]), q[2].abs() - half);
        let d = side.max(slab).max((side + 0.25).max(0.0).hypot((slab + 0.25).max(0.0)) - 0.25);
        let ((j, i), h) = hex_cell(q[0], q[1], space);
        let mid = [(i as f64 + 0.5 * modulo(j as f64, 2.0)) * space, j as f64 * space * 0.75f64.sqrt()];
        if outline(mid[0], mid[1]) > -(hole + 0.36) {
            return d; // no cell so near the edge: its wall would be too thin
        }
        if (j * 7 + i * 5 + (i * j) % 3).rem_euclid(5) == 0 {
            return d.min(h.hypot(q[2] - half + 0.25) - 0.65); // capped with a silk dome
        }
        d.max(-(h - hole).max(floor - q[2]))
    };
    let e = fr.extent(v(r + 0.5, r + 0.5, half + 0.5));
    Func(at, c - e, c + e)
}

/// A fat grub along a curve: ringed body, small smooth head at the first point.
fn grub(o: &mut Vec<Op>, pts: &[V3], r: f64) {
    let line = spline(pts, 6);
    let n = line.len() - 1;
    let rs: Vec<f64> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            r * (0.72 + 0.28 * (PI * (0.15 + 0.7 * t)).sin()) * if i % 2 == 0 { 1.0 } else { 0.86 }
        })
        .collect();
    o.push(add(Tube::new(&line, &rs, false), 0.05));
    let d = (line[0] - line[1]).unit();
    o.push(add(Sphere(line[0] + d * r * 0.55, r * 0.6), 0.08));
}

fn nest(cfg: &Cfg, h: f64) -> Vec<Op> {
    let c = v(0.0, -0.2, h + 1.5);
    let fr = basis(v(-0.16, -0.9, 0.36), UP); // third axis: out of the torn mouth
    let radii = v(6.9, 5.5, 6.9);
    let shape = Ellipsoid(c, radii, fr);
    let (lo, hi) = shape.bbox();
    let nz = Noise3::new(2.0, SEED + 3);
    let fine = Noise3::new(0.7, SEED + 4);
    let (relief, ply) = (cfg.pick(0.2, 0.26), cfg.pick(1.15, 1.5)); // ply: one layer of the paper wall
    let envelope = move |p: V3| {
        let q = fr.inv(p - c);
        let phi = q[1].atan2(q[0]);
        // overlapping scallops of chewed paper, each row shifted by half a scallop
        let row = |k: f64| q[2] + 0.55 * (3.5 * phi + 0.5 * PI * k).sin().abs();
        let k = modulo((row(0.0) / 1.25).floor(), 2.0);
        let s = modulo(row(k), 1.25) / 1.25;
        let e = shape.at(p) + relief * (smooth(0.0, 0.75, s) - smooth(0.75, 1.0, s)) - 0.5 * relief + 0.04 * fine.at(p);
        let tear = |w: f64| 0.9 * nz.at(v(phi.cos() * 3.4 + w, phi.sin() * 3.4, w)) + 0.15 * (phi * 9.0 + w).sin();
        let outer = e.max(-e - ply).max(q[2] - 2.3 - tear(0.0));
        let inner = (e + ply - 0.25).max(-e - 2.0 * ply).max(q[2] - 3.3 - tear(7.0));
        let back = e.max(q[2] + 0.2);
        outer.min(inner).min(back)
    };
    let at = |x: f64, y: f64, z: f64| c + fr * v(x, y, z);
    let mut o = vec![add(Func(envelope, lo - V3::splat(0.4), hi + V3::splat(0.4)), 0.0)];
    o.push(add(comb(at(0.0, 0.0, 0.3), fr, 5.6, 0.95, false, cfg), 0.05));
    o.push(add(Cone(at(0.7, -0.4, 0.8), at(0.7, -0.4, 3.0), 0.9, 0.8), 0.2)); // pedicel between the combs
    o.push(add(Cone(at(-1.6, -1.6, 0.8), at(-1.6, -1.6, 3.0), 0.7, 0.7), 0.2));
    o.push(add(comb(at(-0.3, -0.9, 3.4), fr, 4.2, 0.9, false, cfg), 0.05));
    let g0 = at(-0.3 + cell(cfg) / 2.0, -0.9 + cell(cfg) * 0.75f64.sqrt(), 3.9);
    grub(&mut o, &[g0 + fr.0[2] * 1.1 - UP * 0.35, g0 + fr.0[2] * 0.7, g0 - fr.0[2] * 0.3], 0.62);
    o
}

/// Yellowjacket gaster along a curve in the plane x = 0: six plates, each lapping over the next, with a raised pale
/// band whose front edge has the notch and the two spots of the species.
fn gaster(line: Vec<V3>, cfg: &Cfg) -> impl Prim + 'static {
    const ENDS: [f64; 8] = [0.0, 0.19, 0.37, 0.54, 0.69, 0.82, 0.93, 1.001];
    let r = [0.55, 1.75, 2.4, 2.6, 2.55, 2.35, 2.0, 1.5, 0.95, 0.5];
    let total: f64 = line.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    let (lo, hi) = line.iter().fold((line[0], line[0]), |(l, h), &p| (l.min(p), h.max(p)));
    let (step, band) = (cfg.pick(0.24, 0.26), cfg.pick(0.17, 0.18));
    let at = move |p: V3| {
        let (mut best, mut run) = ((f64::INFINITY, 0.0, p, UP), 0.0);
        for w in line.windows(2) {
            let (d, l) = (w[1] - w[0], (w[1] - w[0]).len());
            let t = ((p - w[0]).dot(d) / (l * l)).clamp(0.0, 1.0);
            let q = p - (w[0] + d * t);
            if q.dot(q) < best.0 {
                best = (q.dot(q), run + l * t, q, d / l);
            }
            run += l;
        }
        let (_, s, q, tan) = best;
        let s = s / total;
        let up = v(1.0, 0.0, 0.0).cross(tan);
        let phi = q[0].atan2(q.dot(up)).abs(); // 0 on the back
        let i = (1..ENDS.len()).find(|&i| s < ENDS[i]).unwrap_or(ENDS.len() - 1);
        let t = (s - ENDS[i - 1]) / (ENDS[i] - ENDS[i - 1]);
        let fade = 1.0 - smooth(0.88, 1.0, s);
        let lap = step * (smooth(0.0, 0.75, t) - 0.6 - 0.9 * smooth(0.93, 1.0, t));
        let front = 0.42 + 0.3 * (-(phi / 0.28).powi(2)).exp() + 0.05 * (6.0 * phi).cos();
        let spot = 1.0 - smooth(0.16, 0.24, ((phi - 0.75) * 0.7).hypot((t - 0.52) * 0.8));
        let pale = smooth(front - 0.05, front + 0.05, t) * (1.0 - spot);
        q.len() - profile(s, &r) - fade * (lap + band * pale)
    };
    Func(at, lo - V3::splat(2.9), hi + V3::splat(2.9))
}

const FORE: [&[(f64, f64)]; 9] = [
    &[(0.02, 0.05), (0.35, 0.04), (0.66, 0.03), (0.86, 0.02)], // costa
    &[(0.04, 0.3), (0.3, 0.2), (0.62, 0.13)],                 // radius, to the stigma
    &[(0.66, 0.08), (0.78, 0.27), (0.92, 0.1)],               // marginal cell
    &[(0.3, 0.2), (0.42, 0.4), (0.6, 0.42), (0.78, 0.46), (0.95, 0.6)], // media
    &[(0.6, 0.42), (0.62, 0.13)],
    &[(0.78, 0.46), (0.78, 0.27)],
    &[(0.04, 0.55), (0.3, 0.62), (0.55, 0.72), (0.8, 0.86)], // cubitus
    &[(0.42, 0.4), (0.44, 0.67)],
    &[(0.68, 0.44), (0.7, 0.8)],
];
const HIND: [&[(f64, f64)]; 4] = [
    &[(0.02, 0.1), (0.4, 0.05), (0.85, 0.05)],
    &[(0.04, 0.45), (0.35, 0.4), (0.62, 0.42), (0.92, 0.55)],
    &[(0.35, 0.4), (0.4, 0.92)],
    &[(0.62, 0.42), (0.64, 0.05)],
];

fn wasp(cfg: &Cfg, h: f64, ground: &Field) -> (Vec<Op>, Vec<Op>) {
    let (rh, resin) = (|r| cfg.r_haft(r), !cfg.fdm);
    let zb = h + 8.9;
    let (mut o, mut fine) = (Vec::new(), Vec::new());
    let m = |s: f64, p: V3| v(p[0] * s, p[1], p[2]);

    // ---- thorax: collar, furred mesothorax, scutellum, metanotum, propodeum
    let fur = Arc::new((Noise3::new(0.3, SEED), Noise3::new(0.2, SEED + 1)));
    let pile = |p: Ellipsoid, amp: f64| {
        let (n, amp) = (fur.clone(), if resin { amp } else { 0.0 });
        Displace(p, move |q: V3| amp * (n.0.at(v(q[0], q[1] * 0.5, q[2])) + 0.6 * n.1.at(v(q[0], q[1] * 0.5, q[2]))), 0.2)
    };
    let e = |x: f64, y: f64, z: f64, a, b, c| Ellipsoid(v(x, y, zb + z), v(a, b, c), M3::ID);
    o.push(add(pile(e(0.0, -3.1, 0.0, 2.0, 2.0, 1.85), 0.08), 0.0));
    o.push(add(e(0.0, -3.3, 0.75, 1.65, 1.6, 1.3), 0.25)); // mesoscutum: smooth plate over the fur
    o.push(add(pile(e(0.0, -4.75, 0.0, 1.85, 0.75, 1.6), 0.09), 0.2)); // pronotal collar
    o.push(add(e(0.0, -1.55, 1.2, 1.15, 0.55, 0.62), 0.1)); // scutellum
    o.push(add(e(0.0, -0.95, 0.75, 1.05, 0.42, 0.6), 0.08)); // metanotum
    o.push(add(pile(e(0.0, -1.0, -0.2, 1.6, 1.15, 1.45), 0.06), 0.25)); // propodeum
    fine.push(sub(Cone(v(-1.4, -2.1, zb + 1.55), v(1.4, -2.1, zb + 1.55), 0.13, 0.13), 0.08));
    for s in [-1.0, 1.0] {
        fine.push(sub(Cone(v(s * 0.75, -4.6, zb + 1.75), v(s * 0.45, -2.3, zb + 1.98), 0.12, 0.12), 0.08)); // notauli
        o.push(add(Ellipsoid(v(s * 1.6, -3.7, zb + 1.15), v(0.6, 0.75, 0.45), rot(0.0, s * 35.0, 0.0)), 0.12)); // tegula
    }

    // ---- waist and gaster, arched up and curled down to the sting
    let line = spline(&[v(0.0, 0.7, zb + 0.1), v(0.0, 3.2, zb + 1.0), v(0.0, 6.0, zb + 0.2), v(0.0, 7.9, zb - 2.3), v(0.0, 7.7, zb - 5.0)], 16);
    let (tip, dir) = (line[line.len() - 1], (line[line.len() - 1] - line[line.len() - 2]).unit());
    o.push(add(segment(v(0.0, -0.5, zb - 0.3), v(0.0, 1.1, zb + 0.25), &[0.75, 0.58, 0.62, 0.85]), 0.15));
    o.push(add(gaster(line, cfg), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(segment(tip + v(s * 0.32, 0.0, 0.3), tip + v(s * 0.26, 0.0, 0.0) + dir * 0.7, &[0.42, 0.38, 0.34]), 0.08)); // sheath
    }
    let sting = spline(&[tip, tip + dir * 1.2, tip + dir * 2.1 + v(0.0, -0.5, 0.1)], 3);
    o.push(add(Tube::new(&sting, &linspace(rh(0.45), cfg.tip(0.16), sting.len()).collect::<Vec<_>>(), true), 0.1));

    // ---- head, face down and forward: x across, -y out of the face
    let (hc, hr) = (v(0.0, -6.75, zb + 0.25), rot(20.0, 0.0, 0.0));
    let hp = |x: f64, y: f64, z: f64| hc + hr * v(x, y, z);
    o.push(add(Cone(hp(0.0, 0.6, 0.0), v(0.0, -4.6, zb), 0.9, 1.1), 0.2));
    o.push(add(Ellipsoid(hc, v(2.0, 1.2, 1.8), hr), 0.1));
    o.push(add(Ellipsoid(hp(0.0, -0.55, 0.7), v(0.95, 0.75, 0.8), hr), 0.3)); // frons between the antennae
    o.push(add(Ellipsoid(hp(0.0, -1.0, -0.85), v(1.05, 0.55, 0.85), hr), 0.06)); // clypeus
    for s in [-1.0, 1.0] {
        let er = hr * rot(0.0, s * 12.0, s * -14.0);
        let ec = hp(s * 1.6, -0.3, 0.25);
        let facet = move |p: V3| {
            let q = er.inv(p - ec);
            if resin { 0.045 * ((q[2] * TAU / 0.44).sin() * ((q[1] + 0.3 * q[0]) * TAU / 0.44).sin()) } else { 0.0 }
        };
        o.push(add(Displace(Ellipsoid(ec, v(0.75, 1.05, 1.45), er), facet, 0.05), 0.03));
        o.push(sub(Sphere(hp(s * 0.95, -1.35, 0.55), 0.42), 0.08)); // notch of the kidney-shaped eye
        // mandibles: spread, hooked, toothed inside
        let jaw = spline(&[hp(s * 1.15, -0.65, -1.35), hp(s * 1.45, -1.5, -2.05), hp(s * cfg.pick(0.95, 1.2), -2.35, -2.5), hp(s * cfg.pick(0.22, 0.85), -2.7, -2.6)], 4);
        let rs: Vec<f64> = linspace(0.0, 1.0, jaw.len()).map(|t| profile(t, &[0.5, 0.62, 0.5, cfg.tip(0.2)])).collect();
        o.push(add(Tube::new(&jaw, &rs, true), 0.08));
        for i in [6, 8] {
            let q = jaw[i];
            o.push(add(Cone(q, q + hr * v(-s * 0.7, 0.25, -0.05), 0.34, cfg.tip(0.16)), 0.05));
        }
        // antennae: socket, long scape, elbow, ringed flagellum
        let (a0, a1) = (hp(s * 0.5, -1.15, 0.45), hp(s * 1.15, -2.2, 1.9));
        o.push(add(Sphere(a0, 0.55), 0.1));
        o.push(add(segment(a0, a1, &[rh(0.4), 0.48, 0.5]), 0.05));
        let fl = spline(&[a1, a1 + v(s * 1.2, -0.7, 1.0), a1 + v(s * 2.6, -1.2, 1.2), a1 + v(s * 3.9, -1.3, 0.6)], 7);
        let rs: Vec<f64> = (0..fl.len()).map(|i| if i % 2 == 0 { 0.52 } else { 0.45 }).collect();
        o.push(add(Tube::new(&fl, &rs, false), 0.03));
    }
    for (x, y, z) in [(0.0, -0.75, 1.62), (-0.42, -0.3, 1.78), (0.42, -0.3, 1.78)] {
        o.push(add(Sphere(hp(x, y, z), 0.27), 0.03)); // ocelli
    }

    // ---- legs: feet on the nest, found on the surface under each target
    for s in [-1.0, 1.0] {
        for (hip, foot, l1, l2, back) in [
            (v(1.0, -4.3, zb - 1.2), v(5.5, -4.1, 0.0), 3.4, 3.2, -0.35),
            (v(1.2, -3.0, zb - 1.3), v(6.7, -0.4, 0.0), 3.7, 3.5, 0.0),
            (v(1.1, -1.6, zb - 1.2), v(5.6, 4.6, 0.0), 4.2, 4.1, 0.35),
        ] {
            let land = |p: V3| ground.surface_point(m(s, v(p[0], p[1], h - 0.3)), UP, 12.0).map_or(h, |q| q[2]);
            let out = v(foot[0] - hip[0], foot[1] - hip[1], 0.0).unit();
            let toe = v(foot[0], foot[1], land(foot) + 0.3);
            let heel = foot - out * 1.9;
            let heel = v(heel[0], heel[1], (land(heel) + 0.75).max(toe[2] + 0.5));
            let coxa = hip + out * 0.75 - UP * 0.45;
            let troch = coxa + out * 0.55 + UP * 0.1;
            let kn = knee(troch, heel, l1, l2, UP + out * 0.45 + v(0.0, back, 0.0));
            let j = |p| m(s, p);
            o.push(add(segment(j(hip), j(coxa), &[0.85, 0.85, 0.65]), 0.2));
            o.push(add(segment(j(coxa), j(troch), &[0.6, 0.62]), 0.08));
            o.push(add(segment(j(troch), j(kn), &[0.52, 0.88, 0.98, 0.84, 0.62, 0.52]), 0.05));
            o.push(add(segment(j(kn), j(heel), &[0.48, 0.55, 0.55, 0.62, 0.68]), 0.03));
            let shin = (heel - kn).unit();
            for c in [-1.0, 1.0] {
                let spur = (shin + level_side(out) * (0.55 * c) - UP * 0.2).unit();
                o.push(add(Cone(j(heel), j(heel + spur * 1.05), cfg.r_feature(0.3), cfg.tip(0.14)), 0.05));
            }
            // tarsus: five short segments along the surface, two hooked claws
            let mid = v((heel[0] + toe[0]) / 2.0, (heel[1] + toe[1]) / 2.0, 0.0);
            let mid = mid + UP * ((heel[2] + toe[2]) / 2.0).max(land(mid) + 0.35);
            let tar = spline(&[heel, mid, toe], 5);
            let rs: Vec<f64> = (0..tar.len()).map(|i| if i % 2 == 0 { 0.52 } else { 0.45 }).collect();
            o.push(add(Tube::new(&tar.iter().map(|&p| j(p)).collect::<Vec<_>>(), &rs, false), 0.03));
            for c in [-1.0, 1.0] {
                let k1 = toe + out * 0.45 + level_side(out) * (0.45 * c) + UP * 0.05;
                let k2 = k1 + out * 0.35 + level_side(out) * (0.1 * c) - UP * 0.5;
                o.push(add(Tube::new(&[j(toe), j(k1), j(k2)], &[0.4, 0.32, cfg.tip(0.16)], true), 0.04));
            }
        }
    }

    // ---- wings: raised in a V and turned so that the broad side shows from the front, the side and behind
    let half = cfg.pick(0.38, 0.56);
    let vein = (cfg.pick(0.2, 0.32), cfg.pick(0.14, 0.18));
    for s in [-1.0, 1.0] {
        let nrm = v(-s * 0.5, -0.7, 0.5);
        let shape = WingShape { len: 11.2, width: 3.9, half, camber: 0.7, vein };
        let fore = Wing::new(v(s * 1.35, -3.6, zb + 1.35), v(s * 0.62, 0.3, 0.72), nrm, &shape, &FORE);
        let shape = WingShape { len: 8.2, width: 3.3, half, camber: 0.5, vein };
        let hind = Wing::new(v(s * 1.35, -2.4, zb + 1.0), v(s * 0.72, 0.62, 0.42), nrm + v(0.0, 0.1, 0.1), &shape, &HIND);
        let (q, fr) = (fore.point(0.67, 0.04), fore.frame());
        let stigma = Ellipsoid(q, v(0.95, 0.42, half + 0.24), fr);
        let costa: Vec<V3> = [0.0, 0.25, 0.5, 0.7].iter().map(|&u| fore.point(u, 0.05)).collect();
        // hamuli: the row of hooks that couples the hind wing to the fore wing
        let hooks: Vec<V3> = linspace(0.45, 0.8, 6).map(|u| hind.point(u, 0.03) + hind.frame().0[2] * (half * 0.9)).collect();
        o.push(add(taper(&costa, rh(0.52), rh(0.45)), 0.08));
        o.push(add(fore, 0.12));
        o.push(add(hind, 0.12));
        o.push(add(stigma, 0.05));
        o.extend(hooks.into_iter().filter(|_| resin).map(|p| add(Sphere(p, 0.24), 0.04)));
    }
    (o, fine)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (radius, h, _) = base_dims(DIAM);
    let mut g = nest(cfg, h);
    // a broken piece of comb and a fallen grub in front, stones behind
    let fr = basis(v(0.3, -0.45, 0.85), v(-0.4, 1.0, 0.0));
    g.push(add(comb(v(5.9, -6.7, h + 0.8), fr, 3.3, 0.85, true, cfg), 0.05));
    let q = v(-6.3, -7.4, h + 0.75);
    grub(&mut g, &[q + v(1.5, -0.7, 0.0), q + v(0.6, -1.1, 0.1), q + v(-0.7, -0.6, 0.1), q + v(-1.1, 0.7, 0.0)], 0.95);
    let nz = Arc::new(Noise3::new(1.5, SEED + 5));
    for (x, y, a, b, c, t) in [(7.4, 6.2, 2.4, 1.9, 2.0, 30.0), (-7.6, 6.6, 1.7, 1.4, 1.2, -40.0), (9.6, 2.4, 1.1, 0.9, 0.8, 10.0), (-9.9, -2.2, 1.1, 0.9, 0.7, 70.0), (0.6, 10.3, 1.0, 0.8, 0.6, 0.0)] {
        let nz = nz.clone();
        let rock = move |p: V3| 0.35 * nz.at(p) + 0.22 * nz.at(p * 1.9).abs();
        g.push(add(Displace(Ellipsoid(v(x, y, h), v(a, b, c), rot(0.0, 0.0, t)), rock, 0.5), 0.2));
    }
    let mut ground = Field::from_ops(&g, cfg.vox(0.098), 0.6);
    ground.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (radius - 0.5)));
    ground.fill_voids();

    let (mut body, fine) = wasp(cfg, h, &ground);
    body.extend(fine);
    let mut f = Field::from_ops(&body, cfg.vox(0.098), 0.6);
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.fill_voids();
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    Ok(base.union(&ground.to_solid()?).union(&f.to_solid()?).into())
}
