//! Sea Priest (#1743), triton, Medium NPC, 25 mm base: she pours the offering into the sea, and the tide rises at her side to
//! answer. The octopus at the foot of the rock has been to this service before: it holds up a cup of its own.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of the water over the base top.
const SEA: f64 = 0.5;
/// Height of the flat top of her rock, and its middle.
const ROCK: f64 = 1.5;
const MID: (f64, f64) = (0.2, 2.6);
/// The cup of the octopus: its bottom.
const CUP: V3 = v(0.25, -6.7, H + 4.3);

fn body() -> Body {
    Body::new(at(MID.0, MID.1 - 0.2, ROCK - 0.05), M3::ID, rot(7.0, 0.0, 0.0), rot(20.0, 0.0, -5.0), 0.93)
}
/// The bowl: z out of it, -y its lip, tipped forward.
fn bowl() -> Local {
    let t = body().trunk;
    Local(t.p(0.0, -5.0, 12.7), t.r * rot(40.0, 0.0, 0.0), 1.0)
}

/// Swell round the rock with rings of ripples where the cup's overflow falls.
fn water(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.2, 1743), Noise2::new(0.9, 1744));
    let deep = cfg.pick(0.14, 0.12);
    ground(base_dims(DIAM).2, 1.4, move |x, y| {
        let q = (x - CUP[0]).hypot(y - CUP[1] - 0.4);
        let ring = 0.17 * (4.4 * q).cos() * (-0.35 * q).exp();
        SEA + 0.18 * big.at(x, y) + deep * (2.1 * y + 1.4 * big.at(y, x)).sin() + 0.05 * small.at(x, y) + ring
    })
}

/// Acorn barnacle on a surface: a ring of plates round a hole.
fn barnacle(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let n = n.unit();
    let m = basis(n, UP + v(0.1, 0.2, 0.0));
    let mut o = vec![add(Cone(c - n * 0.4, c + n * (0.75 * r), r, 0.62 * r), 0.08)];
    if !cfg.fdm {
        for a in round(6, 0.3) {
            let e = m.0[0] * a.cos() + m.0[1] * a.sin();
            o.push(sub(rod(c + e * (1.02 * r) - n * 0.1, c + e * (0.62 * r) + n * r, 0.09), 0.03));
        }
    }
    o.push(sub(Cone(c + n * (0.2 * r), c + n * (1.3 * r), 0.2 * r, cfg.pick(0.42, 0.5) * r), 0.03));
    o
}

/// Her rock and three smaller ones, with barnacles and weed.
fn rocks(cfg: &Cfg) -> Vec<Op> {
    let big = v(5.7, 4.9, 1.9);
    let c = at(MID.0, MID.1, ROCK - big[2]);
    let mut o = vec![add(boulder(c, big, rot(0.0, 0.0, 12.0), 1743), 0.2)];
    for (x, y, r, turn, seed) in LEDGES {
        o.push(add(boulder(at(x, y, 0.0), v(r[0], r[1], r[2]), rot(0.0, 0.0, turn), seed), 0.2));
    }
    // on the faces of the rock toward the sea
    for (deg, h, r) in cfg.choose(
        vec![(-62.0, 0.5, 0.62), (-50.0, 0.72, 0.5), (-34.0, 0.55, 0.7), (-24.0, 0.8, 0.45), (-12.0, 0.5, 0.55), (20.0, 0.6, 0.65), (31.0, 0.78, 0.48), (48.0, 0.55, 0.6)],
        vec![(-50.0, 0.6, 0.8), (-28.0, 0.6, 0.85), (22.0, 0.6, 0.8)],
    ) {
        let (s, q) = f64::to_radians(deg).sin_cos();
        let flat = (1.0_f64 - h * h).sqrt();
        let e = v(s * flat, -q * flat, h);
        let p = c + e.zip(big, |a, b| 0.9 * a * b);
        o.extend(barnacle(cfg, p, e.zip(big, |a, b| a / b), r));
    }
    // bladder weed that hangs down from the edge
    for (x, y, lean) in [(-2.7, -1.3, -0.7), (3.0, -1.1, 0.8)] {
        let p = [at(x, y + 0.8, ROCK - 0.15), at(x, y - 0.1, ROCK - 0.1), at(x + 0.5 * lean, y - 0.9, 0.95), at(x + 1.3 * lean, y - 1.8, 0.65)];
        o.push(add(curve(&p, &[cfg.pick(0.36, 0.48)]), 0.1));
        for (i, q) in p.iter().enumerate().skip(1) {
            o.push(add(Sphere(*q + v(if i % 2 == 0 { 0.42 } else { -0.42 }, 0.0, 0.12), cfg.pick(0.36, 0.46)), 0.06));
        }
    }
    o
}

/// Where the candles stand: x, y, half sizes, turn, seed.
const LEDGES: [(f64, f64, [f64; 3], f64, u64); 3] =
    [(-7.4, 1.6, [2.5, 2.4, 2.0], 20.0, 51), (-6.4, -3.2, [2.1, 1.9, 1.3], -30.0, 52), (-6.0, 6.0, [2.3, 2.1, 1.6], 50.0, 53)];

/// Scallop shell, open upward: hinge toward +y of the frame, r wide.
fn scallop(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let mut o = vec![add(Clip(l.ell([0.0, 0.0, 0.0], [r, r, 0.62 * r]), l.cuboid([0.0, 0.0, -r], [2.0 * r, 2.0 * r, r], 0.02), 0.08), 0.05)];
    o.push(add(l.cuboid([0.0, 0.92 * r, -0.12 * r], [0.5 * r, 0.2 * r, 0.14 * r], 0.05), 0.08));
    for a in linspace(-75.0, 75.0, cfg.choose(7, 5)) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let rib = [[0.0, 0.9 * r, -0.12 * r], [0.55 * r * s, r * (0.35 - 0.5 * c), -0.6 * r], [1.0 * r * s, -1.0 * r * c, 0.0]];
        o.push(add(l.tube(&rib, &[cfg.pick(0.24, 0.36), cfg.pick(0.27, 0.42), cfg.pick(0.3, 0.45)]), 0.06));
    }
    o
}

/// Candles in shells on the ledges.
fn candles(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, e, _, _)) in LEDGES.into_iter().enumerate() {
        let tall = [2.6, 1.7, 3.2][i];
        let l = Local(at(x, y, e[2] + 0.62), rot(4.0, -6.0 + 5.0 * i as f64, 150.0 + 40.0 * i as f64), 1.0);
        o.extend(scallop(cfg, &l, 1.35));
        o.push(add(Cone(l.p(0.0, 0.0, -1.1), l.p(0.0, 0.0, -0.4), 0.9, 0.7), 0.12));
        let c = l.p(0.0, 0.0, -0.3);
        let top = c + UP * tall;
        o.push(add(Disc(c, top, 0.62, 0.12), 0.1));
        // wax that has run down
        for (k, a) in round(cfg.choose(5, 3), 0.8 * i as f64).enumerate() {
            let q = top + v(a.cos(), a.sin(), 0.0) * 0.55 - UP * 0.15;
            o.push(add(Cone(q, q - UP * (0.5 + 0.3 * (k % 3) as f64), cfg.pick(0.24, 0.34), cfg.pick(0.27, 0.38)), 0.06));
        }
        // flame, blown back a little by the wave
        o.push(add(curve(&[top - UP * 0.1, top + v(-0.05, 0.0, 0.6), top + v(-0.2, 0.05, 1.2), top + v(-0.45, 0.1, 1.9)], &[cfg.pick(0.3, 0.45), 0.42, 0.34, cfg.pick(0.2, 0.42)]), 0.06));
    }
    o
}

/// The wave: tongues of water side by side along the edge at her left, that rise, curl over and break into foam.
fn wave(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let step = 6.5;
    let (a0, a1) = (38.0, 160.0);
    let n = ((a1 - a0) / step) as usize;
    for i in 0..=n {
        let a = a0 + step * i as f64;
        let (s, c) = a.to_radians().sin_cos();
        let e = v(s, -c, 0.0);
        // highest a little behind her
        let t = ((a - a0) / (a1 - a0) - 0.56) / 0.56;
        let h = 2.4 + 8.2 * (1.0 - t * t).max(0.0) + if i % 2 == 0 { 0.25 } else { -0.2 };
        let curl = (h / 10.6).clamp(0.3, 1.0);
        let q = |r: f64, z: f64| at(0.0, 0.0, 0.0) + e * r + UP * z;
        let line = [q(9.3, -0.2), q(10.2, 0.35 * h), q(10.3, 0.7 * h), q(9.5, 0.95 * h), q(9.5 - 1.5 * curl, h), q(9.5 - 2.5 * curl, 0.86 * h), q(9.5 - 2.5 * curl, 0.7 * h)];
        let w = |x: f64| x * (0.55 + 0.45 * curl);
        o.push(add(curve(&line, &[1.35, w(1.1), w(0.95), w(0.85), w(0.74), w(0.6), cfg.pick(0.4, 0.5)]), 0.35));
        // foam on the lip and at the foot
        let lip = line[6];
        o.push(add(Sphere(lip, w(0.68)), 0.1));
        if i % 2 == 0 {
            o.push(add(Sphere(lip - e * 0.55 - UP * 0.3, cfg.pick(0.44, 0.5)), 0.1));
            o.push(add(Sphere(q(8.0, SEA + 0.1), 0.72), 0.2));
        } else {
            o.push(add(Sphere(q(7.5, SEA), 0.5), 0.15));
        }
        // groove between this tongue and the next, on the hollow side
        if !cfg.fdm {
            let (s, c) = (a + 0.5 * step).to_radians().sin_cos();
            let e = v(s, -c, 0.0);
            let q = |r: f64, z: f64| at(0.0, 0.0, 0.0) + e * r + UP * z;
            o.push(sub(curve(&[q(8.85, 0.25 * h + 0.6), q(9.25, 0.5 * h), q(9.0, 0.75 * h)], &[0.12, 0.18, 0.12]), 0.1));
        }
    }
    o
}

/// The octopus, its cup held up on two arms under the stream.
fn octopus(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-2.5, -7.6, SEA - 0.1), rot(0.0, 0.0, 28.0), 1.0);
    let end = cfg.pick(0.34, 0.48);
    let mut o = vec![
        add(l.ell_r([-0.35, 0.75, 2.0], [1.2, 1.35, 1.45], rot(-24.0, 0.0, 0.0)), 0.1), // the mantle, hung back
        add(l.ell([0.0, -0.2, 1.0], [1.15, 1.05, 0.95]), 0.35),
        add(l.tube(&[[0.8, -0.2, 1.0], [1.3, -0.4, 1.15], [1.6, -0.7, 1.3]], &[0.5, 0.46, 0.42]), 0.1), // siphon
        sub(l.sphere([1.75, -0.82, 1.38], cfg.pick(0.24, 0.28)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.68, -0.55, 1.75], 0.5), 0.12));
        // pupil: a bar; both look up at the bowl
        o.push(sub(l.cone([s * 0.68 - 0.18, -0.96, 1.98], [s * 0.68 + 0.18, -0.96, 1.98], cfg.pick(0.12, 0.17), cfg.pick(0.12, 0.17)), 0.03));
    }
    for p in [
        [[-0.6, 0.2, 0.7], [-1.9, 0.3, 0.55], [-3.0, -0.3, 0.45], [-3.1, -1.3, 0.5], [-2.3, -1.5, 0.75]],
        [[-0.6, -0.6, 0.7], [-1.4, -1.5, 0.5], [-1.5, -2.5, 0.45], [-0.7, -2.9, 0.5], [-0.3, -2.4, 0.8]],
        [[0.2, -0.8, 0.6], [0.5, -1.9, 0.5], [1.4, -2.3, 0.45], [2.3, -1.9, 0.5], [2.2, -1.2, 0.8]],
        [[-0.3, 0.7, 0.6], [-1.4, 1.7, 0.5], [-2.3, 1.9, 0.45], [-3.1, 1.5, 0.5], [-3.0, 0.9, 0.7]],
    ] {
        o.push(add(l.tube(&p, &[0.62, 0.54, 0.46, 0.4, end]), 0.12));
    }
    // the arms with the cup, one round its foot, one along its side
    let foot = CUP;
    let a = l.p(0.5, -0.5, 0.9);
    o.push(add(curve(&[a, mix(a, foot, 0.35) - UP * 0.35 + v(0.3, -0.2, 0.0), mix(a, foot, 0.8) - UP * 0.5, foot - UP * 0.1], &[0.66, 0.56, 0.5, 0.52]), 0.15));
    let b = l.p(0.3, 0.3, 1.1);
    let top = foot + v(-0.35, 0.95, 0.95);
    o.push(add(curve(&[b, mix(b, top, 0.5) + v(-0.1, 0.35, 0.45), top, foot + v(0.75, 0.95, 1.1), foot + v(1.25, 0.2, 1.15)], &[0.6, 0.5, 0.44, end]), 0.12));
    if !cfg.fdm {
        for t in [0.3, 0.45, 0.6, 0.75] {
            // suckers under the arm
            let q = mix(a, foot, t) - UP * 0.88 + v(0.22 - 0.2 * t, -0.2, 0.05);
            o.push(add(Sphere(q, 0.24), 0.05));
        }
    }
    // the cup, a shell with a wide mouth
    let k = Local(CUP + UP * 1.0, rot(-6.0, 4.0, 160.0), 1.0);
    o.extend(scallop(cfg, &k, 1.5));
    o.push(add(Cone(CUP - UP * 0.1, CUP + UP * 0.6, 0.55, 0.8), 0.1));
    o.push(add(k.ell([0.0, 0.0, 0.0], [1.2, 1.2, 0.3]), 0.1)); // already full
    o
}

/// The bowl and what runs from it into the cup.
fn offering(cfg: &Cfg) -> Vec<Op> {
    let l = bowl();
    let mut o = scallop(cfg, &l, 2.35);
    // the water stands to the lip on the low side
    o.push(sub(l.ell_r([0.0, 0.45, 0.3], [1.85, 1.75, 0.95], rot(-12.0, 0.0, 0.0)), 0.08));
    let lip = l.p(0.0, -2.2, 0.15);
    let end = CUP + UP * 1.0;
    let fall = [l.p(0.0, -1.2, 0.1), lip, v(0.5 * (lip[0] + end[0]), end[1] + 0.35, lip[2] - 1.3), v(end[0], end[1], mix(lip, end, 0.6)[2]), end];
    o.push(add(curve(&fall, &[0.75, 0.68, 0.56, 0.5, 0.56]), 0.12));
    // a second strand winds round the first
    let line = spline(&fall, 6);
    let n = line.len();
    let wound: Vec<V3> = (6..n)
        .map(|i| {
            let (s, c) = (0.62 * i as f64).sin_cos();
            line[i] + v(0.36 * c, 0.36 * s, 0.0)
        })
        .collect();
    o.push(add(curve(&wound, &[cfg.pick(0.32, 0.45)]), 0.08));
    // splash and overflow
    for a in round(cfg.choose(6, 4), 0.4) {
        let e = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[end + e * 0.4, end + e * 0.75 + UP * 0.45, end + e * 1.1 + UP * 0.6], &[0.36, cfg.pick(0.3, 0.44), cfg.pick(0.28, 0.44)]), 0.08));
    }
    let q = end + v(0.35, -1.45, 0.0);
    o.push(add(curve(&[end + v(0.2, -0.8, 0.1), q + UP * 0.05, q + v(0.05, -0.3, -1.3), v(q[0] + 0.05, q[1] - 0.35, H + SEA - 0.2)], &[0.42, 0.42, cfg.pick(0.36, 0.48)]), 0.08));
    o
}

fn skirt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.3 * ((9.0 - z) / 7.0).clamp(0.0, 1.0) * (9.0 * a + 0.6 * (2.0 * a).sin()).cos()
    }
    let rows = vec![[0.1, 4.0, 3.6, 0.0, 0.3], [3.0, 3.35, 2.95, 0.0, 0.2], [6.4, 2.75, 2.3, 0.0, 0.05], [9.0, 2.25, 1.85, 0.0, 0.0], [10.8, 1.95, 1.6, 0.0, -0.1]];
    Gown { rows, folds, frame: body().stand }
}

/// Curls of surf round the robe at the height z: the cloth runs down, turns outward and rolls up.
fn surf(cfg: &Cfg, g: &Cloth, z: f64, size: f64, n: usize, turn: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for i in 0..n {
        let a = turn + 360.0 * i as f64 / n as f64;
        let q = |da: f64, dz: f64, out: f64| g.on(a + da, (z + dz * size).max(0.12), out * size).0;
        let line = [q(-3.0, 2.0, 0.0), q(-1.0, 1.0, 0.2), q(0.0, 0.2, 0.75), q(2.0, 0.35, 1.3), q(3.0, 0.95, 1.25), q(2.0, 1.05, 0.8)];
        o.push(add(curve(&line, &[0.34 * size, 0.46 * size, 0.5 * size, 0.42 * size, cfg.pick(0.33, 0.46), cfg.pick(0.29, 0.44)]), 0.12));
    }
    o
}

/// Conch: turns of the shell that grow from the point (z = 2.2) to the mouth, knobs on the widest, a flared lip.
fn conch(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [0.95, 0.9, 0.9]), 0.05), add(l.cone([0.0, 0.0, -0.2], [0.1, 0.0, -1.9], 0.75, cfg.pick(0.3, 0.44)), 0.15)];
    for (z, r) in [(0.62, 0.8), (1.12, 0.58), (1.55, 0.38)] {
        o.push(add(l.ell([0.0, 0.0, z], [r, r, 0.4]), 0.04));
    }
    o.push(add(l.cone([0.0, 0.0, 1.5], [0.0, 0.0, 2.2], 0.32, cfg.pick(0.18, 0.4)), 0.05));
    for a in round(cfg.choose(7, 5), 0.3) {
        let (s, c) = a.sin_cos();
        o.push(add(l.cone([0.7 * s, 0.7 * c, 0.35], [1.2 * s, 1.2 * c, 0.6], 0.32, cfg.pick(0.2, 0.4)), 0.05));
    }
    o.push(add(l.ell_r([0.75, -0.4, -0.5], [0.42, 0.55, 1.15], rot(0.0, 12.0, 0.0)), 0.12));
    o.push(sub(l.ell_r([0.7, -1.0, -0.5], [0.3, 0.45, 0.8], rot(0.0, 12.0, 0.0)), 0.06));
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let (g, j) = (skirt(), b.jerkin(0.9, 0.12));
    let mut late = surf(cfg, &g, 0.35, 1.0, cfg.choose(15, 9), 0.0);
    late.extend(surf(cfg, &g, 4.4, 0.8, cfg.choose(12, 7), 11.0));
    // scales on the bodice, a girdle of rope with shells
    late.extend(scales(cfg, &j, (11.4, 14.4), (-100.0, 100.0), 11));
    for z in cfg.choose(vec![9.9, 10.5], vec![10.2]) {
        late.push(add(j.band(-180.0, 180.0, z, 0.12, cfg.pick(0.36, 0.5)), 0.06));
    }
    for (a, r) in [(0.0, 0.85), (-32.0, 0.62), (32.0, 0.62)] {
        let (p, n) = j.on(a, 10.1, 0.35);
        let m = basis(n * -1.0, UP);
        late.extend(scallop(cfg, &Local(p, m, 1.0), cfg.pick(r, r.max(0.75))));
    }
    // collar of pearls
    let k = cfg.choose(20, 13);
    for i in 0..k {
        let a = 360.0 * i as f64 / k as f64;
        late.push(add(Sphere(j.on(a, 16.1 - 0.5 * a.to_radians().cos().max(0.0), 0.12).0, cfg.pick(0.34, 0.46)), 0.05));
    }
    // the conch at her right hip
    let (p, n) = j.on(-78.0, 8.9, 0.55);
    let q = p - UP * 1.9 + n * 0.55;
    late.push(add(curve(&[p + UP * 1.1 - n * 0.4, p, q + UP * 0.4], &[cfg.pick(0.3, 0.44)]), 0.06));
    late.extend(conch(cfg, &Local(q, basis(v(-0.1, -0.35, -1.0), n * -1.0), 0.95)));
    let mut o = vec![add(g, 0.1), add(j, 0.35), b.neck(0.86)];
    o.extend(late);
    o
}

/// The staff across her back: a branch of coral in a sling.
fn staff(cfg: &Cfg) -> Vec<Op> {
    let t = body().trunk;
    let r = cfg.r_haft(0.5);
    let q = |k: f64| t.p(-3.7 + 7.2 * k, 2.55, 5.6 + 15.6 * k);
    let bend = |k: f64| q(k) + t.dir(0.9, 0.0, -0.42) * (0.16 * (17.0 * k).sin());
    let mut o = vec![add(curve(&linspace(0.0, 1.0, 9).map(bend).collect::<Vec<_>>(), &[r, r + 0.05, r + 0.1]), 0.08)];
    // where it lies on her back
    o.push(add(Cone(t.p(-0.35, 1.0, 12.6), q(0.46), 0.8, 0.72), 0.15));
    let j = body().jerkin(0.9, 0.12);
    let strap = j.line(&[(-160.0, 11.2), (-110.0, 11.0), (-70.0, 11.6), (-30.0, 12.9), (10.0, 14.2), (45.0, 15.2), (100.0, 15.9), (150.0, 14.6), (178.0, 13.2)], 0.16);
    o.push(add(curve(&strap, &[cfg.pick(0.34, 0.48)]), 0.06));
    // its crown
    let (top, up, side) = (bend(1.0), t.dir(0.36, 0.05, 1.0), t.dir(1.0, 0.0, -0.36));
    let p = |x: f64, y: f64, z: f64| top + side * x + t.dir(0.0, 1.0, 0.0) * y + up * z;
    let knob = cfg.pick(0.5, 0.58);
    for line in [
        vec![p(0.0, 0.0, -0.8), p(0.1, 0.0, 1.0), p(-0.15, 0.1, 2.6), p(0.05, 0.2, 4.2)],
        vec![p(0.0, 0.0, -0.4), p(0.9, -0.2, 0.7), p(1.35, -0.3, 1.9), p(1.3, -0.35, 3.0)],
        vec![p(0.0, 0.0, 0.0), p(-0.95, 0.2, 1.0), p(-1.45, 0.35, 2.2), p(-1.4, 0.4, 3.3)],
        vec![p(-0.1, 0.1, 2.2), p(0.45, 0.5, 2.9), p(0.7, 0.75, 3.7)],
        vec![p(1.2, -0.3, 1.5), p(1.95, -0.5, 2.1), p(2.25, -0.6, 2.7)],
        vec![p(-0.95, 0.2, 1.0), p(-1.8, -0.15, 1.3), p(-2.3, -0.3, 1.9)],
    ] {
        o.push(add(curve(&line, &[0.55, 0.48, cfg.pick(0.4, 0.5)]), 0.15));
        o.push(add(Sphere(line[line.len() - 1], knob), 0.12));
    }
    o
}

/// Fin of the frame l: rays from the root to the tips, and the skin between them.
fn fin(cfg: &Cfg, l: &Local, root: [f64; 3], tips: &[[f64; 3]]) -> Vec<Op> {
    let mut o = Vec::new();
    let point = |t: [f64; 3], k: f64| [0, 1, 2].map(|i| root[i] + (t[i] - root[i]) * k);
    for t in tips {
        o.push(add(l.cone(root, *t, cfg.pick(0.36, 0.46), cfg.pick(0.29, 0.45)), 0.06));
    }
    for w in tips.windows(2) {
        for k in linspace(0.12, 0.84, 8) {
            // the edge hangs in between the rays
            let (a, b) = (point(w[0], k), point(w[1], k));
            let m = point([0, 1, 2].map(|i| 0.5 * (w[0][i] + w[1][i])), 0.95 * k);
            o.push(add(l.tube(&[a, m, b], &[cfg.pick(0.27, 0.42)]), 0.1));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let face = Woman {
        look: (0.0, -0.16),
        brows: [0.1, 0.1],
        nose: (0.45, 0.25),
        broad: 0.96,
        mouth: [[-0.5, -1.95, -1.26], [-0.18, -2.12, -1.36], [0.18, -2.12, -1.36], [0.5, -1.95, -1.26]],
    };
    let mut o = woman(cfg, &l, &face);
    for s in [-1.0, 1.0] {
        o.extend(fin(cfg, &l, [s * 1.75, -0.1, -0.2], &[[s * 2.7, 0.6, 1.7], [s * 3.6, 1.3, 0.9], [s * 3.5, 1.5, -0.4], [s * 2.6, 1.1, -1.5]]));
        // gills on the neck
        if !cfg.fdm {
            for z in [-2.0, -2.4] {
                o.push(sub(l.tube(&[[s * 0.9, 0.0, z], [s * 0.95, 0.5, z - 0.05], [s * 0.7, 0.95, z]], &[0.1]), 0.04));
            }
        }
    }
    // circlet of shells: the largest over the brow
    let band = |a: f64, k: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [1.98 * k * s, 0.3 - 2.08 * k * c, z]
    };
    let line: Vec<[f64; 3]> = linspace(-180.0, 180.0, 25).map(|a| band(a, 1.0, 1.25)).collect();
    o.push(add(l.tube(&line, &[cfg.pick(0.34, 0.46)]), 0.06));
    for (a, r) in cfg.choose(vec![(0.0, 0.95), (-33.0, 0.7), (33.0, 0.7), (-64.0, 0.55), (64.0, 0.55)], vec![(0.0, 1.0), (-42.0, 0.8), (42.0, 0.8)]) {
        let (s, c) = f64::to_radians(a).sin_cos();
        // fans that stand up on the band
        let foot = band(a, 1.02, 1.3);
        for t in linspace(-60.0, 60.0, cfg.choose(5, 3)) {
            let (u, h) = f64::to_radians(t).sin_cos();
            let tip = [foot[0] + 0.85 * r * u * c, foot[1] + 0.85 * r * u * s, foot[2] + 0.2 + r * h];
            o.push(add(l.cone([foot[0], foot[1], foot[2] - 0.05], tip, cfg.pick(0.27, 0.42), cfg.pick(0.3, 0.45)), 0.06));
        }
    }
    // hair down her back, like water over a sill
    o.extend(fall(cfg, &l, [0.0, 2.1, -2.5], [0.25, 1.8, -6.2], 1.25));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let l = bowl();
    let robe: Sleeve = |c, j| wide_sleeve_on(c, j, 0.58, j[2] + (j[2] - j[1]).unit() * 0.4, 1.7, c.pick(0.55, 0.75));
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        // the hands hold the bowl from below at both sides
        let c = l.p(2.3 * s, 0.1, -0.8);
        let (f, p) = (l.dir(-0.45 * s, -1.0, -0.15), l.dir(-1.0 * s, 0.3, 0.75));
        let bend = [(12.0, 1.0), (14.0, 1.05), (16.0, 1.0), (20.0, 0.9)];
        o.extend(open_arm(cfg, s, b.shoulder(s), c, f, p, b.trunk.dir(1.0 * s, 0.35, -0.8), bend, 0.25, robe).0);
        o.push(add(Ellipsoid(mix(c, l.p(0.0, 0.0, -0.5), 0.22), v(0.7, 0.7, 0.7), M3::ID), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![water(cfg)];
    ops.extend(rocks(cfg));
    ops.extend(candles(cfg));
    ops.extend(wave(cfg));
    ops.extend(octopus(cfg));
    ops.extend(clothes(cfg));
    ops.extend(staff(cfg));
    ops.extend(head(cfg));
    ops.extend(offering(cfg));
    ops.extend(arms(cfg));
    // the sole of the skirt sits on the rock
    ops.push(add(Cone(body().stand.p(0.0, 0.2, 0.0), body().stand.p(0.0, 0.1, 3.0), 3.0, 2.6), 0.1));
    let crown = body().head.p(0.0, 0.05, 2.45)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
