//! Kodama, Medium, 25 mm base: the tree spirits of Japanese folklore that live in old trees, especially
//! great cedars; to cut down a tree where a kodama lives brings a curse, and their answering calls are the
//! echoes heard in mountain forests. Shown as a little group of three pale, soft-bodied spirits with round
//! heads and hollow eyes and mouths, gathered on the stump of a felled cedar whose roots spread over the
//! forest floor: one sits on the cut top, swinging its legs over the edge, one stands on a root at the front
//! with its head tilted (the rattle of a kodama's head is part of the legend), and a small one peeks round
//! the side of the stump.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{mushroom, on_base};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

/// What tells one kodama from another: (width, height) of the body and (x, y, z) of the head as proportions, the eyes
/// (half width, half height, spacing, tilt in degrees) and the mouth (x, z, half width, half height).
struct Look {
    body: (f64, f64),
    head: V3,
    eyes: [f64; 4],
    mouth: [f64; 4],
}

const ROUND: Look =
    Look { body: (1.0, 1.0), head: v(1.0, 1.0, 1.0), eyes: [0.36, 0.41, 0.58, 0.0], mouth: [0.12, -0.6, 0.3, 0.35] };
const TALL: Look =
    Look { body: (0.82, 1.28), head: v(0.9, 0.95, 1.12), eyes: [0.3, 0.5, 0.54, 10.0], mouth: [0.05, -0.72, 0.2, 0.26] };
const WIDE: Look =
    Look { body: (1.3, 0.88), head: v(1.08, 1.02, 0.92), eyes: [0.4, 0.36, 0.66, -8.0], mouth: [0.0, -0.62, 0.44, 0.24] };

/// One kodama with its feet (or seat) at `foot`, scale s; head tilted `tilt` degrees about the facing axis, body turned `turn`
/// degrees about Z, arms raised by `arms` degrees; `skin` is its soft, faintly rippled surface. Returns the top of its head.
#[allow(clippy::too_many_arguments)]
fn kodama(
    cfg: &Cfg,
    f: &mut Field,
    foot: V3,
    s: f64,
    tilt: f64,
    turn: f64,
    sit: bool,
    arms: [f64; 2],
    look: &Look,
    skin: &[Noise3; 2],
) -> V3 {
    let rf = |r| cfg.r_feature(r);
    let (bw, bh) = look.body;
    let rz = rot(0.0, 0.0, turn);
    let p = |q: V3| foot + rz * (q * s);
    let soft = |q: V3| 0.05 * s * skin[0].at(q) + 0.016 * skin[1].at(q);
    // legs: standing stubs, or bent forward and down over an edge when sitting
    for sx in [-1.0, 1.0] {
        if sit {
            let leg = [p(v(sx * 0.6, 0.0, 0.55)), p(v(sx * 0.7, -1.0, 0.45)), p(v(sx * 0.75, -1.35, -0.6))];
            f.add(Displace(Tube::new(&leg, &[0.5 * s, 0.45 * s, 0.42 * s], false), soft, 0.1), 0.25);
            f.add(Displace(Ellipsoid(p(v(sx * 0.75, -1.5, -0.85)), v(0.42, 0.55, 0.32) * s, M3::ID), soft, 0.1), 0.2);
        } else {
            let leg = [p(v(sx * 0.55, 0.0, 0.3)), p(v(sx * 0.6, 0.0, 1.3))];
            f.add(Displace(Tube::new(&leg, &[0.48 * s, 0.5 * s], false), soft, 0.1), 0.25);
            f.add(Displace(Ellipsoid(p(v(sx * 0.6, -0.2, 0.3)), v(0.45, 0.62, 0.3) * s, M3::ID), soft, 0.1), 0.2);
        }
    }
    // soft pear body
    let bz = if sit { 1.2 } else { 1.0 + 1.2 * bh };
    f.add(Displace(Ellipsoid(p(v(0.0, 0.0, bz)), v(1.15 * bw, bw, 1.3 * bh) * s, M3::ID), soft, 0.1), 0.4);
    f.add(Displace(Ellipsoid(p(v(0.0, 0.0, bz + 1.1 * bh)), v(0.8 * bw, 0.75 * bw, 0.7 * bh) * s, M3::ID), soft, 0.1), 0.4);
    // stub arms
    for (sx, a) in [-1.0, 1.0].into_iter().zip(arms) {
        let root = v(sx * 0.85 * bw, 0.0, bz + 0.9 * bh);
        let (sin, cos) = a.to_radians().sin_cos();
        let hv = v(sx * (0.55 * bw + 0.3 * cos), -0.3, -1.1 * cos + 0.9 * sin);
        let (sh, hand) = (p(root), p(root + hv));
        let arm = [sh, (sh + hand) / 2.0 + rz * v(sx * 0.15, 0.0, 0.0) * s, hand];
        f.add(Displace(Tube::new(&arm, &[rf(0.36 * s), rf(0.31 * s), rf(0.29 * s)], false), soft, 0.1), 0.2);
        f.add(Displace(Sphere(hand, rf(0.38 * s)), soft, 0.1), 0.12);
        // three bulbous fingertips splayed off the end of the arm
        let hd = (rz * hv).unit();
        let side = (hd.cross(rz * v(0.0, -1.0, 0.0)) + V3::splat(1e-6)).unit();
        for kf in [-1.0, 0.0, 1.0] {
            f.add(Displace(Sphere(hand + (hd * 0.38 + side * kf * 0.26) * s, rf(0.2 * s)), soft, 0.1), 0.08);
        }
    }
    // big round head on a short neck, tilted
    let nk = p(v(0.0, 0.0, bz + 1.6 * bh));
    let rt = rz * rot(0.0, tilt, 0.0);
    let ha = v(1.65 * look.head[0], 1.5 * look.head[1], 1.5 * look.head[2]);
    let hc = nk + rt * (v(0.0, 0.0, ha[2]) * s);
    f.add(Displace(Cone(nk, hc - rt * v(0.0, 0.0, 0.8) * s, 0.55 * s, 0.7 * s), soft, 0.1), 0.3);
    f.add(Displace(Ellipsoid(hc, ha * s, rt), soft, 0.1), 0.3);
    // hollow eyes and mouth: three pits
    let fwd = rt * v(0.0, -1.0, 0.0);
    let ([ew, eh, ex, et], [mx, mz, mw, mh]) = (look.eyes, look.mouth);
    for (x, z, rw, rh, turned) in [(-ex, 0.18, ew, eh, -et), (ex, 0.18, ew, eh, et), (mx, mz, mw, mh, 0.0)] {
        let deep = (1.0 - (x / ha[0]).powi(2) - (z / ha[2]).powi(2)).max(0.05).sqrt();
        let c = hc + rt * (v(x, 0.0, z) * s) + fwd * (ha[1] * s * deep);
        f.sub(Ellipsoid(c, v(rw, 0.42, rh) * s, rt * rot(0.0, turned, 0.0)), 0.1 * s);
    }
    hc + rt * v(0.0, 0.0, ha[2] * s)
}

/// A flattened spray of scale-leaf fronds from p0 along d, branching `depth` times.
fn frond(cfg: &Cfg, f: &mut Field, p0: V3, d: V3, len: f64, w: f64, depth: usize) {
    let n = ((len / 0.45) as usize).max(2);
    let r = rot(0.0, 0.0, d[1].atan2(d[0]).to_degrees());
    let thin = cfg.pick(0.3, 0.5);
    // beads of overlapping scale leaves, alternating a little to each side
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let side = v(-d[1], d[0], 0.0) * if i % 2 == 0 { 0.08 } else { -0.08 };
        let radii = v(len / n as f64 * 1.05, (w * (1.0 - 0.45 * t)).max(thin), thin);
        f.add(Ellipsoid(p0 + d * len * t + side, radii, r), 0.1);
    }
    if depth > 0 {
        for (t, a) in [(0.3, 48.0), (0.5, -48.0), (0.7, 48.0)] {
            frond(cfg, f, p0 + d * len * t, rot(0.0, 0.0, a) * d, len * (0.55 - 0.25 * t), w * 0.8, depth - 1);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 6203;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 18.0), cfg.vox(0.07));
    let nz = Noise3::new(0.5, SEED);
    let g = h + 0.2;

    // the felled cedar stump
    let sc = v(1.4, 2.6, 0.0);
    // cut top
    let st = g + 7.2;
    let strand = Noise3::new(0.35, SEED + 7);
    // cedar: long vertical stringy strips, the noise stretched 6x along the trunk
    let bark = |p: V3| {
        let th = (p[1] - sc[1]).atan2(p[0] - sc[0]);
        let w = strand.at(v(p[0] * 1.0, p[1] * 1.0, p[2] * 0.16));
        let rib = (th * 22.0 + 2.2 * w).sin().abs();
        0.16 * rib.powf(0.5) - 0.1 + 0.035 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 0.4))
    };

    let root_bark = |p: V3| 0.08 * nz.at(p * 1.5);
    let trunk = Displace(Cone(v(sc[0], sc[1], g - 0.5), v(sc[0], sc[1], st + 2.0), 4.5, 3.9), &bark, 0.2);
    let (lo, hi) = trunk.bbox();
    // flat saw cut
    f.add(Func(|p: V3| trunk.at(p).max(p[2] - st), lo, hi), 0.3);
    let mut rng = Rng::new(SEED);
    let mut roots = Vec::new();
    // buttress roots
    for a in [-100.0, -40.0, 15.0, 70.0, 140.0, 200.0, 250.0] {
        let r = (a + rng.uniform(-8.0, 8.0)).to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        let l = rng.uniform(4.5, 7.0);
        let p0 = v(sc[0], sc[1], g + 2.8) + d * 3.4;
        let q = spline(&[p0, p0 + d * l * 0.4 + v(0.0, 0.0, -1.9), p0 + d * l + v(0.0, 0.0, -2.9)], 4);
        f.add(
            Displace(
                Tube::new(&q, &[1.3, 1.0, 0.85, 0.7, 0.55, 0.45, 0.38, 0.36, 0.34].map(|r: f64| r.max(fp(0.0, 0.62))), false),
                &root_bark,
                0.1,
            ),
            0.8,
        );
        roots.push(q);
    }
    // cut top: growth rings, an axe-cut lip and a split
    let top = v(sc[0], sc[1], st);
    for r in [0.8, 1.6, 2.4, 3.2] {
        f.sub(Ring(top + v(0.0, 0.0, 0.02), UP, r, 0.11), 0.03);
    }
    // the hinge: a strip of torn fibres left standing along the back of the cut where the tree fell
    let hd = v(1.0, -0.2, 0.0).unit();
    let hcen = top + v(-0.6, 2.5, 0.0);
    f.add(Ellipsoid(hcen + v(0.0, 0.0, 0.15), v(2.6, 0.55, 0.45), rot(0.0, 0.0, hd[1].atan2(hd[0]).to_degrees())), 0.25);
    for (j, t) in linspace(-2.3, 2.3, 11).enumerate() {
        let b0 = hcen + hd * t + v(0.0, 0.1 * ((j % 3) as f64 - 1.0), 0.1);
        let ht = 0.9 + 1.3 * (j as f64 * 1.7 + 0.4).sin().abs() * (1.0 - 0.6 * t.abs() / 2.3);
        let tip = b0 + v(0.12 * (j as f64 * 2.3).sin(), 0.35 + 0.15 * (j % 2) as f64, ht);
        f.add(Cone(b0, tip, fp(0.42, 0.6), rf(0.12)), 0.12);
    }
    // check crack
    f.sub(Cone(top + v(2.6, -2.6, 0.2), top + v(0.4, -0.2, 0.2), 0.16, 0.05), 0.03);
    // stringy bark strips peeling off the trunk near the cut and curling outward
    let tt = fp(0.3, 0.5);
    for (a, z0, l) in
        [(205, st - 4.6, 3.6), (250, st - 3.9, 2.9), (330, st - 5.0, 3.9), (35, st - 4.1, 3.2), (115, st - 4.4, 3.4)]
    {
        let r = (a as f64).to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        // trunk radius at z0
        let rr = 3.9 + (4.5 - 3.9) * (st + 2.0 - z0) / (st + 2.5 - g);
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            // the upper end lifts away from the trunk
            let out = if t < 0.5 { 0.0 } else { 1.25 * (t - 0.5).powf(1.5) };
            pts.push(v(sc[0], sc[1], z0) + d * (rr - 0.05 + out) + v(0.0, 0.0, l * t - 0.45 * out));
        }
        let tg_side = d.cross(UP);
        for (q0, q1) in pts[..pts.len() - 1].to_vec().iter().copied().zip(pts[1..].to_vec().iter().copied()) {
            let tg = (q1 - q0).unit();
            let nrm = tg_side.cross(tg).unit();
            let ms = M3([tg_side, nrm, tg]);
            f.add(Ellipsoid((q0 + q1) / 2.0, v(0.7, tt, (q1 - q0).len() * 0.6 + tt), ms), 0.1);
        }
    }

    // three kodama
    let seat = top + v(-0.6, -2.9, 0.15);
    let skin = [Noise3::new(0.9, SEED + 3), Noise3::new(0.6, SEED + 11)];
    let h1 = kodama(cfg, &mut f, seat, 1.05, 8.0, -10.0, true, [40.0, -10.0], &ROUND, &skin);
    // taller, thinner
    let h2 = kodama(cfg, &mut f, v(-3.8, -5.2, g + 0.15), 1.12, -22.0, 15.0, false, [-30.0, 60.0], &TALL, &skin);
    // chubby
    let h3 = kodama(cfg, &mut f, v(6.4, -1.2, g + 0.15), 0.78, 18.0, -35.0, false, [10.0, 50.0], &WIDE, &skin);
    // a fourth, tiny kodama perched on the front root
    let perch = roots[0][roots[0].len() / 3] + v(0.0, 0.0, 0.95);
    let tiny = Look { body: (1.1, 0.95), ..ROUND };
    let h4 = kodama(cfg, &mut f, perch, fp(0.55, 0.62), -12.0, 25.0, false, [60.0, 20.0], &tiny, &skin);
    let head_top = [h1, h2, h3, h4].iter().map(|q| q[2]).fold(f64::MIN, f64::max) - h;

    // moss, a shelf fungus, mushrooms and a cedar sprig
    let moss = |p: V3| fp(0.18, 0.09) * nz.at(p * 2.0);
    for (x, y, z, a, b, c) in [
        (sc[0] - 3.8, sc[1] + 1.0, g + 3.0, 1.2, 1.6, 0.6_f64),
        (sc[0] + 1.5, sc[1] - 3.9, g + 1.5, 1.4, 0.7, 0.9),
        (-1.0, -1.5, g + 0.1, 1.6, 1.2, 0.35),
        (4.0, -5.8, g + 0.1, 1.3, 1.0, 0.3),
    ] {
        f.add(Displace(Ellipsoid(v(x, y, z), v(a, b, c.max(fp(0.0, 0.6))), M3::ID), &moss, 0.2), 0.3);
    }
    let sf = v(sc[0] + 4.1, sc[1] + 1.0, g + 4.6);
    // shelf fungus: two brackets, each a wavy-edged shelf of lobes with stepped concentric growth zones on top
    let out = v(sf[0] - sc[0], sf[1] - sc[1], 0.0).unit();
    for (c0, sz) in [(sf, 1.0), (sf + v(-0.1, 0.4, -1.1), 0.75)] {
        let c0 = c0 - out * 0.4;
        for (layer, (scs, dz)) in [(1.0, 0.0), (0.72, 0.17), (0.45, 0.32)].into_iter().enumerate() {
            for la in [-50.0_f64, -20.0, 10.0, 40.0] {
                let r = out[1].atan2(out[0]) + la.to_radians();
                let ld = v(r.cos(), r.sin(), 0.0);
                let rad = (1.05 + 0.15 * (la * 0.11).sin()) * sz * scs;
                f.add(
                    Ellipsoid(
                        c0 + ld * rad * 0.9 + v(0.0, 0.0, dz * sz),
                        v(rad * 0.85, rad * 0.62, fp(0.3, 0.5) * (1.0 - 0.2 * layer as f64)),
                        rot(0.0, 0.0, r.to_degrees()),
                    ),
                    if layer != 0 { 0.05 } else { 0.15 },
                );
            }
        }
    }
    f.apply_ops(&mushroom(cfg, v(-6.8, 0.6, g), v(0.1, 0.0, 1.0), 1.3));
    f.apply_ops(&mushroom(cfg, v(-6.0, 1.6, g), v(-0.2, 0.1, 1.0), 0.9));
    f.apply_ops(&mushroom(cfg, v(3.0, -7.2, g), v(0.0, -0.2, 1.0), 1.0));
    // a fallen cedar sprig: flattened sprays of scale-leaf fronds, branching twice, lying on the ground
    frond(cfg, &mut f, v(-1.8, -8.2, g + 0.3), v(1.0, -0.12, 0.0).unit(), 4.8, 0.42, 2);
    figure(on_base(cfg, f, DIAM, Style::Earth, SEED)?, &[("head_top", head_top)])
}
