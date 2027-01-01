//! Great Khan (#1843), Medium NPC, 25 mm base: he leans toward an envoy and listens, one hand on the saber. The other has
//! forgotten the cup, which runs over; and he could not rise if he wanted to, because the cat has gone to sleep on his boot.
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::arctic::{circle, coat, fur};
use crate::kits::folk::{self, *};
use crate::kits::steppe_folk::{boot_leg, closing, drip, sleeve, turf, TURF};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.5, 4.2);
/// Bones of the leg.
const LEG: (f64, f64) = (4.35, 4.2);
/// Height of the seat over the base top.
const SEAT: f64 = 5.6;

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, bent forward.
fn trunk() -> Local {
    Local(at(0.0, 3.0, 7.2), rot(20.0, 0.0, 0.0), 1.0)
}
/// Head: raised again, turned a little to his right and tilted.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.5, 10.9), rot(0.0, 0.0, -12.0) * rot(7.0, 5.0, 0.0), 1.04)
}
/// Hip, ankle and direction of the foot and of the knee: the right foot on the stool, the left one on the ground.
fn legs() -> [[V3; 4]; 2] {
    [
        [at(-1.5, 1.9, 7.1), at(-3.2, -2.4, 4.9), v(-0.3, -1.0, 0.0), v(-0.4, -0.7, 1.0)],
        [at(1.4, 1.9, 7.1), at(2.4, -3.3, TURF + 1.28), v(0.15, -1.0, 0.0), v(0.2, -1.0, 0.6)],
    ]
}
/// Hand on the saber.
const HILT: [f64; 3] = [6.0, -1.9, 10.2];
/// The cup: its middle, held in the right hand, and its axis.
fn cup_line() -> (V3, V3) {
    (at(-3.0, -4.6, 13.4), v(0.25, -0.35, 1.0).unit())
}

// ---------------------------------------------------------------- throne

/// Head of a horse on the post of the throne, looking along -y of the frame.
fn finial(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(union![0.4; l.cone([0.0, 0.25, -0.6], [0.0, -0.1, 1.2], 0.85, 0.68), l.cone([0.0, -0.1, 1.3], [0.0, -1.75, 0.45], 0.72, 0.5)], 0.12),
        // mane
        add(l.tube(&[[0.0, 0.95, -0.5], [0.0, 0.75, 0.9], [0.0, 0.1, 1.95]], &[cfg.pick(0.32, 0.46)]), 0.08),
    ];
    for s in SIDES {
        o.push(add(l.cone([s * 0.38, 0.05, 1.7], [s * 0.5, 0.1, 2.45], 0.32, cfg.pick(0.25, 0.46)), 0.06));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.68, -0.65, 1.2], 0.17), 0.03));
        }
    }
    o
}

/// Pair of scrolls like ram's horns: middle, the direction across, half width; they lie on a face whose outside is `n`.
fn scrolls(cfg: &Cfg, c: V3, side: V3, n: V3, w: f64) -> Vec<Op> {
    let up = n.cross(side).unit();
    let up = if up[2] < 0.0 { -up } else { up };
    SIDES
        .iter()
        .map(|s| {
            let line: Vec<V3> = linspace(0.0, 1.0, 14)
                .map(|t| {
                    let (a, r) = (5.0 * t, 0.5 * w * (1.0 - 0.62 * t));
                    c + n * 0.02 + side * (s * (0.52 * w - r * a.cos())) + up * (r * a.sin())
                })
                .collect();
            add(curve(&line, &[cfg.pick(0.25, 0.38)]), 0.05)
        })
        .collect()
}

fn throne(cfg: &Cfg) -> Vec<Op> {
    let b = |x: f64, y: f64, z: f64| at(x, y, z);
    let mut o = vec![
        add(Cuboid(b(0.0, 3.6, 0.55), v(5.2, 4.4, 0.75), 0.15, M3::ID), 0.05),
        add(Cuboid(b(0.0, 3.6, 0.5 * SEAT), v(4.3, 3.5, 0.5 * SEAT), 0.15, M3::ID), 0.05),
        // edge of the seat and the cushion
        add(Cuboid(b(0.0, 3.5, SEAT - 0.35), v(4.65, 3.8, cfg.fdm_min(0.4, 0.5)), 0.2, M3::ID), 0.06),
        add(Cuboid(b(0.0, 3.3, SEAT + 0.25), v(3.9, 3.1, 0.5), 0.42, M3::ID), 0.06),
        // back
        add(Cuboid(b(0.0, 6.7, 9.6), v(4.0, 0.55, 5.2), 0.15, M3::ID), 0.05),
    ];
    // top rail rises to the middle
    let rail: Vec<V3> = linspace(-1.0, 1.0, 15).map(|t| b(4.2 * t, 6.7, 14.3 + 2.0 * (1.0 - smoothstep(0.0, 0.9, t.abs())))).collect();
    o.push(add(curve(&rail, &[0.72]), 0.1));
    o.push(add(union![0.3; Cuboid(b(0.0, 6.7, 14.8), v(1.6, 0.5, 1.2), 0.3, M3::ID), Cuboid(b(0.0, 6.7, 14.4), v(2.8, 0.5, 0.7), 0.3, M3::ID)], 0.1));
    for s in SIDES {
        o.push(add(Cone(b(4.2 * s, 6.7, 0.8), b(4.2 * s, 6.7, 15.0), 0.85, 0.75), 0.06));
        for z in [7.0, 11.0, 14.6] {
            o.push(add(hoop(b(4.2 * s, 6.7, z), UP, 0.82, cfg.pick(0.28, 0.4)), 0.05));
        }
        o.extend(finial(cfg, &Local(b(4.2 * s, 6.7, 15.9), rot(0.0, 0.0, 24.0 * s), 1.0)));
        // sides of the seat
        o.extend(scrolls(cfg, b(4.3 * s, 3.6, 3.1), v(0.0, 1.0, 0.0), v(s, 0.0, 0.0), 2.6));
    }
    // back of the back: a large pair of scrolls and a sun
    let n = v(0.0, 1.0, 0.0);
    o.extend(scrolls(cfg, b(0.0, 7.25, 7.6), v(1.0, 0.0, 0.0), n, 3.0));
    let sun = b(0.0, 7.2, 12.0);
    o.push(add(folk::Disc(sun - n * 0.3, sun + n * 0.25, 1.25, 0.1), 0.05));
    for a in round(cfg.choose(10, 6), 0.0) {
        let e = v(a.cos(), 0.0, a.sin());
        o.push(add(Cone(sun + e * 1.4, sun + e * 1.95, cfg.pick(0.28, 0.38), cfg.pick(0.2, 0.36)), 0.05));
    }
    // panels in front
    for x in [-2.9, 2.9] {
        o.extend(scrolls(cfg, b(x, 0.1, 3.0), v(1.0, 0.0, 0.0), n * -1.0, 1.2));
    }
    // stool under the right foot, with a round cushion
    let c = b(-3.4, -3.3, 0.0);
    o.push(add(folk::Disc(c, c + UP * 2.8, 1.7, 0.2), 0.05));
    o.push(add(Ellipsoid(c + UP * 2.95, v(2.05, 2.05, 0.75), M3::ID), 0.06));
    o.push(add(hoop(c + UP * 1.0, UP, 1.68, cfg.pick(0.28, 0.4)), 0.05));
    o.push(add(hoop(c + UP * 2.0, UP, 1.68, cfg.pick(0.28, 0.4)), 0.05));
    o
}

/// Hide of a snow leopard before the throne: head, paws, tail and the rosettes.
fn hide(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-1.9, -4.6, TURF), rot(0.0, 0.0, -34.0), 0.92);
    let mut o = vec![add(union![1.0; l.ell([0.0, 0.3, 0.05], [2.7, 3.6, 0.55]), l.ell([0.0, -2.6, 0.05], [2.3, 1.7, 0.6]), l.ell([0.0, 3.0, 0.05], [2.4, 1.6, 0.55])], 0.1)];
    for s in SIDES {
        o.push(add(union![0.4; l.cone([s * 1.6, -2.4, 0.1], [s * 4.0, -3.7, 0.1], 0.85, 0.62), l.ell([s * 4.3, -3.9, 0.15], [0.85, 0.75, 0.55])], 0.3));
        o.push(add(l.cone([s * 1.6, 3.2, 0.1], [s * 3.4, 4.6, 0.1], 0.9, 0.7), 0.3));
    }
    // the head, chin on the ground
    let h = Local(l.p(0.0, -4.9, 0.85), l.r * rot(4.0, 0.0, 0.0), 0.95);
    o.push(add(union![0.35; h.ell([0.0, 0.0, 0.0], [1.4, 1.3, 1.05]), h.ell([0.0, -1.05, -0.3], [0.8, 0.65, 0.6])], 0.25));
    o.push(add(h.sphere([0.0, -1.65, -0.05], cfg.pick(0.24, 0.34)), 0.05));
    for s in SIDES {
        o.push(add(h.ell([s * 1.0, 0.45, 0.85], [0.5, cfg.pick(0.32, 0.42), 0.5]), 0.08));
        if !cfg.fdm {
            o.push(sub(h.tube(&[[s * 0.35, -1.0, 0.3], [s * 0.7, -0.98, 0.32], [s * 1.0, -0.72, 0.45]], &[0.11]), 0.03));
            o.push(sub(h.tube(&[[0.0, -1.66, -0.35], [s * 0.35, -1.6, -0.5], [s * 0.68, -1.3, -0.42]], &[0.09]), 0.03));
        }
    }
    if !cfg.fdm {
        for (x, y) in [(0.0, -2.9), (1.4, -1.9), (-1.4, -2.1), (0.1, -1.2), (1.7, -0.2), (-1.7, -0.4), (0.0, 0.7), (1.5, 1.6), (-1.5, 1.4), (0.1, 2.5), (1.3, 3.2), (-1.3, 3.2)] {
            // rosette: a broken ring
            let q = 1.0f64 - (x / 2.9f64).powi(2) - (y / 4.6f64).powi(2);
            let z = 0.05 + 0.56 * q.max(0.0).sqrt();
            for a0 in [0.0, 2.1, 4.2] {
                let arc: Vec<[f64; 3]> = linspace(a0, a0 + 1.4, 5).map(|a| [x + 0.45 * a.cos(), y + 0.45 * a.sin(), z]).collect();
                o.push(sub(l.tube(&arc, &[0.13]), 0.05));
            }
        }
    }
    o
}

/// Horsetail standard behind the throne.
fn standard(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (at(-8.0, 5.6, 0.0), at(-7.8, 5.5, 26.0));
    let r = cfg.r_haft(0.55);
    let d = (b - a).unit();
    let c = mix(a, b, 0.88);
    let mut o = vec![
        add(Cone(a, b, r + 0.1, r), 0.06),
        add(boulder(a + UP * 0.8, v(1.5, 1.45, 1.1), rot(0.0, 0.0, 20.0), 1843), 0.1),
        // round plate the tails hang from
        add(folk::Disc(c - d * 0.3, c + d * 0.3, 1.5, 0.15), 0.05),
        add(Sphere(c + d * 0.7, 0.85), 0.1),
        // flame on top
        add(union![0.2; Cone(b, b + UP * 1.2, 0.6, 0.5), Cone(b + UP * 1.2, b + UP * 2.9, 0.62, cfg.pick(0.27, 0.48))], 0.08),
    ];
    for s in SIDES {
        o.push(add(curve(&[b + UP * 0.2, b + v(s * 1.1, 0.0, 0.7), b + v(s * 1.05, 0.0, 2.1)], &[0.45, 0.42, cfg.pick(0.27, 0.48)]), 0.06));
    }
    for (i, a) in round(cfg.choose(9, 6), 0.2).enumerate() {
        let e = v(a.cos(), a.sin(), 0.0);
        let len = 7.2 + 0.7 * (i % 3) as f64;
        let wave = e.cross(UP) * 0.35;
        o.push(add(curve(&[c + e * 1.15, c + e * 1.6 - UP * 1.2, c + e * 1.45 - UP * (0.55 * len) + wave, c + e * 0.95 - UP * len - wave], &[0.5, 0.68, 0.62, cfg.pick(0.32, 0.5)]), 0.08));
        if !cfg.fdm {
            o.push(sub(curve(&[c + e * 2.25 - UP * 1.3, c + e * 2.05 - UP * (0.55 * len) + wave, c + e * 1.4 - UP * (0.92 * len) - wave], &[0.12]), 0.05));
        }
    }
    o
}

// ---------------------------------------------------------------- the khan

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = Vec::new();
    for [hip, foot, fwd, pole] in legs() {
        o.extend(boot_leg(cfg, hip, foot, fwd, pole, LEG));
    }
    let c = coat(t, -1.7, 0.5, 0.1);
    let mut trim = closing(cfg, &c, -1.2);
    // brocade: a lattice of ridges with a knot in each field
    let r = cfg.pick(0.16, 0.3);
    if !cfg.fdm {
        for i in 0..12 {
            for s in SIDES {
                let a = 30.0 * i as f64;
                let line: Vec<(f64, f64)> = linspace(0.0, 1.0, 7).map(|u| (a + s * 60.0 * u, 2.5 + 4.4 * u)).collect();
                trim.push(add(curve(&c.line(&line, 0.02), &[r]), 0.05));
            }
        }
        for (k, z) in [(0.0, 3.6), (0.5, 4.7), (0.0, 5.8)] {
            for i in 0..12 {
                trim.push(add(Sphere(c.on(30.0 * (i as f64 + k) + 15.0, z, 0.0).0, 0.26), 0.05));
            }
        }
    } else {
        for i in 0..8 {
            trim.push(add(Sphere(c.on(45.0 * i as f64 + 20.0, 4.3, 0.0).0, 0.5), 0.08));
        }
    }
    // wide belt with plaques and a round buckle
    for z in cfg.choose(vec![0.2, 0.85, 1.5, 2.05], vec![0.3, 1.1, 1.9]) {
        trim.push(add(c.band(-180.0, 180.0, z, 0.1, cfg.pick(0.48, 0.58)), 0.12));
    }
    for i in 0..10 {
        let (p, n) = c.on(36.0 * i as f64, 1.15, 0.5);
        if i == 0 {
            trim.push(add(folk::Disc(p - n * 0.5, p + n * 0.35, 1.15, 0.12), 0.05));
            trim.push(add(hoop(p + n * 0.32, n, 0.72, cfg.pick(0.27, 0.36)), 0.05));
        } else {
            trim.push(add(Cuboid(p, v(0.62, 0.62, 0.36), 0.12, basis(n, t.dir(0.0, 0.0, 1.0))), 0.05));
        }
    }
    // skirts of the coat over the thighs, with the trim at the edge, and the fold between the knees
    for [hip, foot, _, pole] in legs() {
        let (k, _) = two_bone(hip, foot, LEG.0, LEG.1, pole);
        let e = mix(hip, k, 0.86);
        let d = (k - hip).unit();
        trim.push(add(Cone(hip, e, 2.15, 1.75), 0.35));
        trim.push(add(hoop(e + d * 0.6, d, 1.62, cfg.pick(0.36, 0.48)), 0.12));
        for u in [0.35, 0.62] {
            trim.push(sub(hoop(mix(hip, k, u) + UP * 0.35, (d + UP * 0.35).unit(), 2.05 - 0.35 * u, 0.17), 0.2));
        }
    }
    let p = [at(-0.6, 0.6, 6.9), at(-0.5, -0.6, 6.4), at(-0.4, -0.95, 4.6), at(-0.5, -0.75, 2.6)];
    trim.push(add(union![0.5; curve(&p, &[1.3, 1.1, 0.85, 0.75]), curve(&p.map(|q| q + v(1.2, 0.05, 0.1)), &[1.2, 1.0, 0.8, 0.7])], 0.3));
    trim.push(add(Cone(p[3] + v(-0.6, -0.1, -0.35), p[3] + v(1.7, -0.05, -0.25), cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.12));

    o.push(add(Cone(t.p(0.0, 0.2, 8.0), l.p(0.0, 0.5, -1.2), 1.5, 1.4), 0.4));
    o.push(add(t.cone([-2.6, 0.1, 6.9], [2.6, 0.1, 6.9], 1.55, 1.55), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    // collar of fur
    let (p, x) = circle(t.p(0.0, -0.05, 8.35), t.r, 1.95, 1.8);
    o.extend(fur(cfg, &p, &x, 0.6, 0.7, UP * -0.5, 1843));
    o
}

/// Saber in its scabbard, upright on its tip.
fn saber(cfg: &Cfg) -> Vec<Op> {
    let q = |x: f64, y: f64, z: f64| at(HILT[0] + x, HILT[1] + y, z);
    let z = HILT[2];
    let mut o = Vec::new();
    // scabbard: flat, curved backward
    let line = spline(&[q(0.0, 0.0, z - 1.7), q(0.0, 0.05, 6.0), q(0.05, 0.45, 3.0), q(0.1, 1.3, 0.4)], 6);
    for w in line.windows(2) {
        let d = w[1] - w[0];
        o.push(add(Ellipsoid(mix(w[0], w[1], 0.5), v(cfg.pick(0.5, 0.6), 0.9, 0.5 * d.len() + 0.75), basis(d, v(0.0, 1.0, 0.0))), 0.2));
    }
    let n = line.len();
    for i in [0, n / 3, 2 * n / 3, n - 2] {
        // mounts
        let d = line[i + 1] - line[i];
        o.push(add(Ellipsoid(line[i], v(cfg.pick(0.68, 0.78), 1.1, 0.5), basis(d, v(0.0, 1.0, 0.0))), 0.06));
    }
    // guard, grip, pommel bent forward
    let g = q(0.0, 0.0, z - 1.35);
    o.push(add(Cone(g - v(0.0, 1.55, 0.0), g + v(0.0, 1.55, 0.0), cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.06));
    for s in SIDES {
        o.push(add(Sphere(g + v(0.0, 1.6 * s, 0.0), 0.5), 0.05));
    }
    o.push(add(Cone(g, q(0.0, 0.0, z + 1.3), 0.5, 0.5), 0.05));
    o.push(add(Cone(q(0.0, 0.0, z + 1.3), q(0.0, -0.55, z + 1.95), 0.55, 0.62), 0.1));
    // tassel
    let p = q(0.0, -0.8, z + 1.8);
    o.push(add(curve(&[p, p + v(0.15, -0.7, -0.5), p + v(0.2, -0.85, -2.0)], &[cfg.pick(0.29, 0.46)]), 0.05));
    o.push(add(Cone(p + v(0.2, -0.85, -2.0), p + v(0.2, -0.8, -3.2), 0.4, 0.52), 0.05));
    o
}

/// The cup and what runs out of it.
fn cup(cfg: &Cfg) -> Vec<Op> {
    let (c, a) = cup_line();
    let low = (UP * -1.0).perp(a).unit(); // where the rim is lowest
    let rim = c + a * 1.25;
    vec![
        add(folk::Disc(c - a * 1.2, c + a * 1.25, 0.95, 0.2), 0.05),
        add(hoop(rim - a * 0.05, a, 0.92, cfg.pick(0.3, 0.42)), 0.05),
        sub(Sphere(rim + a * 0.75, 1.05), 0.05),
        add(Cone(rim + low * 0.5 - a * 0.1, rim + low * 1.15 - UP * 0.1, cfg.pick(0.36, 0.46), cfg.pick(0.32, 0.45)), 0.1),
    ]
    .into_iter()
    .chain(drip(cfg, rim + low * 1.15 - UP * 0.1, 1.9))
    .collect()
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let h = at(HILT[0], HILT[1], HILT[2]);
    let mut o = sleeve(cfg, 1.0, t.p(3.0, 0.1, 6.8), h, UP, 0.5, v(1.0, 0.6, -0.3), ARM);
    // ring on the hand that lies on the saber: outward is +x
    let ring = h + v(0.5 + 0.86, -0.35, 0.3);
    o.push(add(Sphere(ring, cfg.pick(0.38, 0.5)), 0.06));
    let (c, a) = cup_line();
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.8), c - a * 0.1, a * -1.0, 0.92, v(-0.4, -0.1, -1.0), ARM));
    o
}

/// Lips pushed forward, one brow up; drooping mustache, plaited chin beard, helmet with a rim of fur and a plume.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![add(l.ell([0.0, 0.75, -0.2], [1.92, 1.6, 1.9]), 0.2)];
    o.extend(face(cfg, &l, Mouth::Purse, (0.12, 0.05), (0.42, 0.44), 0.2));
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.12, -2.3, -0.95], [s * 0.7, -2.22, -1.05], [s * 1.12, -1.95, -1.7], [s * 1.2, -1.95, -2.9]], &[thin(0.27, 0.36), thin(0.3, 0.42), thin(0.27, 0.45), thin(0.27, 0.45)]), 0.05));
        let up = if s > 0.0 { 0.24 } else { 0.0 };
        o.push(add(l.tube(&[[s * 0.28, -2.12, 0.46 + 0.5 * up], [s * 0.8, -2.04, 0.66 + up], [s * 1.42, -1.6, 0.55 + 0.6 * up]], &[thin(0.2, 0.3), thin(0.24, 0.32), thin(0.15, 0.28)]), 0.07));
        // ear flaps of felt, tied back
        o.push(add(l.ell_r([s * 2.0, 0.75, -0.65], [cfg.pick(0.38, 0.5), 0.95, 1.5], rot(-18.0, 0.0, 0.0)), 0.1));
        o.push(add(l.sphere([s * 2.35, 0.95, -0.9], cfg.pick(0.32, 0.45)), 0.05));
    }
    // chin beard in one plait
    let beard = [l.p(0.0, -1.85, -2.0), l.p(0.0, -2.3, -2.9), l.p(0.0, -2.45, -3.9), l.p(0.05, -2.4, -5.0)];
    o.push(add(l.ell([0.0, -1.7, -2.05], [0.8, 0.6, 0.55]), 0.15));
    o.extend(plait(cfg, &beard, l.dir(0.0, -1.0, 0.0), 0.72));

    // helmet: a dome of eight plates that runs up to a point
    o.push(add(union![0.5; l.ell([0.0, 0.2, 1.1], [2.1, 2.3, 2.0]), l.cone([0.0, 0.2, 2.5], [0.0, 0.2, 4.1], 1.15, 0.5)], 0.05));
    for a in round(8, 0.39) {
        let (s, c) = a.sin_cos();
        let rib: Vec<[f64; 3]> = linspace(0.35, 1.4, 7).map(|u: f64| [2.12 * s * u.sin(), 0.2 - 2.32 * c * u.sin(), 1.1 + 2.02 * u.cos()]).collect();
        o.push(add(l.tube(&rib, &[thin(0.24, 0.36)]), 0.06));
    }
    o.push(add(hoop(l.p(0.0, 0.2, 3.35), l.dir(0.0, 0.0, 1.0), 0.88, thin(0.3, 0.42)), 0.06));
    o.push(add(l.cone([0.0, 0.2, 4.0], [0.0, 0.2, 5.9], 0.5, thin(0.3, 0.48)), 0.06));
    o.push(add(l.sphere([0.0, 0.2, 4.7], 0.62), 0.08));
    // plume of horsehair falls back from the point
    for a in round(cfg.choose(6, 4), 0.0) {
        let (s, c) = a.sin_cos();
        o.push(add(l.tube(&[[0.2 * s, 0.35 + 0.15 * c, 4.7], [0.6 * s, 1.25 + 0.4 * c, 5.2], [0.85 * s, 2.3 + 0.35 * c, 4.3], [0.8 * s, 2.9 + 0.2 * c, 2.7]], &[0.36, 0.45, 0.42, thin(0.28, 0.48)]), 0.08));
    }
    let (p, x) = circle(l.p(0.0, 0.2, 1.05), l.r, 2.2, 2.4);
    o.extend(fur(cfg, &p, &x, 0.62, 0.8, UP * 0.15, 1206));
    // plate on the brow
    o.push(add(l.ell([0.0, -2.35, 2.15], [0.62, 0.45, 0.85]), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = turf(cfg, DIAM, 1843, &[(9.6, 1.2), (7.2, 7.4), (0.6, -10.4), (-9.8, 0.4)]);
    ops.extend(throne(cfg));
    ops.extend(hide(cfg));
    ops.extend(standard(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(saber(cfg));
    ops.extend(cup(cfg));
    ops.extend(arms(cfg));
    // the cat, curled round the toe of his left boot
    ops.extend(sleeping_cat(cfg, &Local(at(5.0, -6.3, TURF), rot(0.0, 0.0, 6.0), 0.8)));
    let crown = head_frame().p(0.0, 0.2, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
