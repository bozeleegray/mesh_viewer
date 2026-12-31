//! Felt-Making Yard (#180, 2x2): fleece laid out on a reed mat with two beating sticks and a sprinkling jug; a felt
//! roll lashed round its pole, drag ropes run out to a toggle bar; a cauldron of dye over a fire with a felt half lifted
//! out, two cold dye pots; a stack of finished felts with a cloud scroll; a patterned felt drying on a frame. One piece.
//!
//! Detail pass (#2732): the sheep have turned the tables. The felter lies rolled up in his own felt, half his head shorn, the
//! shears just out of reach. A shorn ewe rolls him along, the shorn ram lies on the finished felts in his hat, and a lamb
//! sleeps in the fleece.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::folk::{face, Local, Mouth};
use crate::kits::sheep;
use crate::kits::steppe::{drying_frame, dye_fire, dye_pot, felt_roll, felt_stack, fleece, grass_plate, reed_mat, wool_basket, GP};
use crate::kits::village::{bx, clip, jar, rod, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(180);
    let (hp, z) = (G, GP);
    let zm = z + cfg.pick(1.05, 1.35); // top of the reeds
    let mut parts = vec![
        reed_mat(cfg, -22.4, 4.4, -22.6, -8.6, z),
        fleece(cfg, -21.2, -3.4, -21.4, -9.8, zm, &mut rng),
        felt_roll(cfg, -9.6, 7.6, z, 19.0, 4.3),
        drying_frame(cfg, -9.0, 19.8, z, 18.0, 15.5, &mut rng),
        dye_fire(cfg, 15.6, -13.4, z, 4.2, 6.2, &mut rng),
        dye_pot(cfg, 20.8, -1.8, z, 2.7, 4.6, false),
        dye_pot(cfg, 14.0, -0.9, z, 2.3, 3.8, false),
        felt_stack(cfg, 15.2, 14.6, z, 14.0, 11.0, &mut rng, 6, 0.0),
        wool_basket(cfg, -20.6, -4.0, z, &mut rng, 2.6, 3.4),
        jar(cfg, 1.2, -20.0, zm - 0.3, 1.5, 4.6, true),
    ];
    let br = cfg.r_haft(0.55);
    // willow beating sticks across the fleece
    for (p, q) in [((-17.4, -19.0), (-1.4, -13.2)), ((-15.2, -11.0), (0.6, -17.0))] {
        parts.push(rod(v(p.0, p.1, zm + 1.75), v(q.0, q.1, zm + 1.35), br, 10));
        parts.push(sphere(br * 1.45, 10).translate(q.0, q.1, zm + 1.35));
    }
    let work = union(&parts);
    let keep = work.union(&union(&[
        bx(-24.4, 5.4, -24.0, -7.4, -1.0, 40.0),
        bx(-22.6, 2.6, -4.8, 12.6, -1.0, 40.0),
        bx(8.4, 23.0, -20.4, -6.0, -1.0, 40.0),
        bx(-20.6, 3.2, 16.4, 23.0, -1.0, 40.0),
        bx(7.4, 23.0, 8.2, 21.0, -1.0, 40.0),
    ]));
    let trampled = [[7.4, -6.8, 3.0, 6.4], [6.4, 4.4, 4.0, 3.0]];
    let plate = grass_plate(cfg, hp, hp, &mut rng, &keep, 18, 4, &trampled, &[[4.8, 9.0, 4.8, 23.4]]);
    // they draw no random numbers, so everything else stays as it was
    let flock = [felter(cfg), shears(cfg), ewe(cfg), ram(cfg), lamb(cfg)].map(|o| sculpted(cfg, &o));
    let base = clip(&plate.union(&work).union(&union(&flock)), hp, hp);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

// ---------------------------------------------------------------- the revenge of the sheep
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The felter in the felt roll (axis along X at y 7.6, z 5.95; ends at x -19.1 and -0.1): head and left arm come out over the
/// pole on the right, the boots on the left. He lies on his belly.
fn felter(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        // shoulders and neck in the mouth of the roll
        add(Ellipsoid(v(-0.6, 7.6, 7.5), v(1.7, 3.2, 1.9), M3::ID), 0.0),
        add(Cone(v(-1.5, 7.6, 8.0), v(1.5, 7.5, 9.0), 1.45, 1.25), 0.3),
        add(Ring(v(0.5, 7.55, 8.65), v(0.95, 0.0, 0.3), 1.45, cfg.pick(0.4, 0.5)), 0.08),
        // the body in the roll ties both ends together
        add(Cone(v(-1.0, 7.6, 7.2), v(-18.5, 7.6, 7.2), 1.4, 1.4), 0.2),
    ];
    // boots with turned-up toes, soles to the left
    for s in [-1.0, 1.0] {
        let y = 7.6 + 2.05 * s;
        o.push(add(Cone(v(-17.5, 7.6 + 1.3 * s, 7.6), v(-20.6, y, 8.1), 1.2, 0.95), 0.2));
        o.push(add(Ring(v(-19.7, 7.6 + 1.85 * s, 7.95), v(1.0, -0.2 * s, -0.15), 1.05, cfg.pick(0.32, 0.45)), 0.05));
        o.push(add(Sphere(v(-21.3, y, 8.2), 0.98), 0.15));
        o.push(add(Cone(v(-21.5, y, 8.1), v(-21.8, y + 0.35 * s, 5.9), 0.88, 0.75), 0.15));
        o.push(add(Cone(v(-21.8, y + 0.35 * s, 5.9), v(-21.1, y + 0.45 * s, 4.9), 0.68, cfg.r_feature(0.38)), 0.12));
    }
    // left arm along the ground, the fingers after the shears
    let (elbow, wrist, palm) = (v(1.7, 10.5, 4.5), v(3.7, 9.5, 3.0), v(4.4, 9.1, 2.7));
    o.push(add(Cone(v(-0.6, 10.0, 6.6), elbow, 1.2, 1.05), 0.2));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.75), 1.05, 1.1), 0.15));
    o.push(add(Cone(elbow, wrist, 0.7, 0.62), 0.05));
    let (ahead, side) = (v(0.86, -0.51, 0.0), v(0.51, 0.86, 0.0));
    o.push(add(Ellipsoid(palm, v(0.95, 0.9, 0.6), M3([ahead, side, v(0.0, 0.0, 1.0)])), 0.2));
    let r = cfg.r_feature(0.3);
    for f in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.85, 0.0, 0.85]) {
        let knuckle = palm + ahead * 1.2 + side * (1.15 * f) + v(0.0, 0.0, 0.2);
        o.push(add(Cone(palm + ahead * 0.4 + side * (0.8 * f), knuckle, r, r), 0.08));
        o.push(add(Cone(knuckle, knuckle + ahead * 0.75 + side * (0.15 * f) - v(0.0, 0.0, 0.6), r, r), 0.05));
    }
    // the head: teeth clenched, eyes on the shears; the left half still has its curls, the right one is shorn
    let h = Local::new(v(1.9, 7.4, 10.0), rot(0.0, 0.0, 65.0) * rot(-10.0, 0.0, 0.0), 0.9);
    o.extend(face(cfg, &h, Mouth::Grit, (0.18, -0.08), (0.55, 0.5), 0.2));
    let curl = cfg.pick(0.55, 0.66);
    for (lean, turns) in [(20.0_f64, vec![0.0_f64, 90.0, 180.0]), (52.0, vec![15.0, 50.0, 85.0, 120.0, 155.0]), (82.0, vec![100.0, 130.0, 160.0])] {
        // lean: from the crown down; turn: 0 is the forehead, 90 the left side
        let (n, c) = lean.to_radians().sin_cos();
        for a in turns {
            let (sa, ca) = a.to_radians().sin_cos();
            o.push(add(h.sphere([0.3 + 1.6 * n * sa, 0.1 - 1.95 * n * ca, 0.35 + 1.95 * c], curl), 0.06));
        }
    }
    for s in [-1.0, 1.0] {
        let thin = cfg.r_feature(0.28);
        // moustache, and eyebrows that meet
        o.push(add(h.vine(&[[0.15 * s, -2.25, -0.82], [0.9 * s, -2.0, -0.85], [1.45 * s, -1.75, -2.0]], &[0.33, 0.33, thin]), 0.05));
        o.push(add(h.cone([0.25 * s, -2.0, 0.6], [1.2 * s, -1.5, 0.95], thin, thin), 0.06));
    }
    if !cfg.fdm {
        // tracks of the shears over the bare side
        for a in [28.0_f64, 52.0] {
            let track: Vec<[f64; 3]> = linspace(-40.0, 60.0, 6)
                .map(|b: f64| {
                    let (sb, cb) = b.to_radians().sin_cos();
                    let (sa, ca) = a.to_radians().sin_cos();
                    [-1.85 * sa * cb, 0.1 + 2.05 * sb, 0.35 + 2.05 * ca * cb]
                })
                .collect();
            o.push(sub(h.tube(&track, &[0.12]), 0.03));
        }
    }
    o
}

/// Spring shears open on the trampled ground, the bow toward the hand of the felter.
fn shears(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(8.7, 6.0, GP + 0.15), rot(0.0, 0.0, 12.0), 1.0);
    let bow = cfg.pick(0.48, 0.58);
    let mut o = vec![add(Ring(k.p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 0.95, bow), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.75 * s, -0.5, 0.0], [0.9 * s, -2.1, 0.0], bow, bow), 0.1));
        o.push(add(k.cone([0.95 * s, -2.1, 0.0], [0.75 * s, -5.0, 0.0], 0.68, cfg.r_feature(0.35)), 0.05));
    }
    o
}

/// The shorn ewe between the drag ropes, seen from behind: up on her hind legs, the forefeet on the roll, looking at the head
/// of the felter to see how he likes it.
fn ewe(cfg: &Cfg) -> Vec<Op> {
    // she faces the roll (+Y): its axis is at y -7.6, z 3.95 of this frame, its radius 4.3
    let k = Local::new(v(-12.2, 0.0, GP), rot(0.0, 0.0, 180.0), 1.0);
    let (rump, chest) = ([0.0, 1.0, 4.9], [0.0, -2.2, 8.9]);
    let mut o = vec![
        add(k.cone(rump, chest, 2.3, 2.1), 0.0),
        add(k.vine(&[[0.0, -2.4, 9.6], [-0.1, -3.0, 11.3], [-0.2, -3.4, 12.8]], &[1.7, 1.2, 1.1]), 0.4),
    ];
    let ahead = k.dir(0.0, -1.0, 0.0);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.25 * s, 1.2, 4.3], [1.25, 1.7, 1.9]), 0.3));
        o.extend(sheep::leg(cfg, [k.p(1.35 * s, 1.5, 3.8), k.p(1.4 * s, 2.3, 2.4), k.p(1.35 * s, 1.6, 0.45)], 0.95, ahead));
        o.extend(sheep::leg(cfg, [k.p(1.3 * s, -2.8, 8.8), k.p(1.4 * s, -5.0, 9.7), k.p(1.35 * s, -7.0, 8.55)], 0.95, ahead));
        // wool left round the fetlocks
        for a in [0.0_f64, 72.0, 144.0, 216.0, 288.0] {
            let (n, c) = a.to_radians().sin_cos();
            o.push(add(k.sphere([1.38 * s + 0.6 * n, 2.0 + 0.6 * c, 1.6], 0.55), 0.06));
        }
    }
    // the pompon of a tail
    for q in [[0.0, 3.5, 5.7], [0.6, 3.6, 5.2], [-0.6, 3.6, 5.2], [0.0, 3.9, 4.9], [0.4, 3.7, 6.1], [-0.4, 3.7, 6.1]] {
        o.push(add(k.sphere(q, 0.72), 0.08));
    }
    if !cfg.fdm {
        // tracks of the shears round the body
        let axis = k.dir(0.0, -3.2, 4.0);
        for t in [0.3, 0.5, 0.7, 0.9] {
            let c = k.at(V3(rump)).lerp(k.at(V3(chest)), t);
            o.push(sub(Ring(c, axis, 2.3 - 0.2 * t, 0.14), 0.04));
        }
    }
    let h = Local::new(k.p(-0.3, -3.6, 13.4), k.r * rot(0.0, 0.0, -75.0) * rot(8.0, 0.0, 0.0), 1.55);
    o.extend(sheep::head(cfg, &h, false));
    o
}

/// Top of the stack of felts; the ram sinks a little into the relief on it.
const THRONE: f64 = GP + 8.9;

/// The shorn ram on the stack, forelegs crossed, a ruff of wool round its neck and the felter's hat over one horn.
fn ram(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(16.2, 15.0, THRONE), rot(0.0, 0.0, -40.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.5, 2.5], [2.8, 4.5, 2.9]), 0.0),
        add(k.ell([0.0, -2.4, 3.0], [2.3, 2.2, 2.9]), 0.5),
        add(k.vine(&[[0.0, -2.8, 4.4], [0.0, -3.4, 6.4], [0.0, -3.7, 8.0]], &[1.8, 1.4, 1.25]), 0.4),
    ];
    let thick = cfg.pick(0.95, 1.05);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([2.1 * s, 2.7, 1.9], [1.3, 2.2, 2.1]), 0.3));
        o.extend(sheep::leg(cfg, [k.p(2.7 * s, 3.8, 0.7), k.p(3.1 * s, 2.0, 0.6), k.p(3.0 * s, 0.4, 0.5)], thick, k.dir(0.0, -1.0, 0.0)));
        // the right foreleg lies over the left one
        let z = if s < 0.0 { 1.55 } else { 0.5 };
        let leg = [k.p(1.5 * s, -2.8, 1.6), k.p(0.9 * s, -4.5, z + 0.2), k.p(-0.9 * s, -6.0, z)];
        o.extend(sheep::leg(cfg, leg, thick, k.dir(-0.6 * s, -1.0, 0.0)));
    }
    // left by the shears: the ruff, a tuft on the back and the tail
    for (n, q, ring) in [(9, [0.0, -3.0, 5.2], 1.75), (8, [0.0, -3.3, 6.3], 1.5)] {
        for j in 0..n {
            let (s, c) = (360.0 * (f64::from(j) + 0.5) / f64::from(n)).to_radians().sin_cos();
            o.push(add(k.sphere([q[0] + ring * s, q[1] - ring * c, q[2] + 0.35 * c], 0.85), 0.08));
        }
    }
    for q in [[-0.5, 0.9, 5.4], [0.5, 1.2, 5.4], [0.0, 1.9, 5.3], [0.0, 1.3, 5.8]] {
        o.push(add(k.sphere(q, 0.7), 0.06));
    }
    for q in [[0.0, 5.1, 3.0], [0.6, 5.2, 2.5], [-0.6, 5.2, 2.5], [0.0, 5.4, 2.1]] {
        o.push(add(k.sphere(q, 0.75), 0.08));
    }
    if !cfg.fdm {
        for y in [-0.6, 0.4, 2.6, 3.4] {
            let q = (1.0 - ((y - 0.5) / 4.5_f64).powi(2)).sqrt();
            let track: Vec<[f64; 3]> = linspace(-75.0, 75.0, 9)
                .map(|a: f64| {
                    let (s, c) = a.to_radians().sin_cos();
                    [2.8 * q * s, y, 2.5 + 2.9 * q * c]
                })
                .collect();
            o.push(sub(k.tube(&track, &[0.14]), 0.04));
        }
    }
    // it looks down its nose at the felter
    let h = Local::new(k.p(0.0, -3.9, 9.2), k.r * rot(0.0, 0.0, -12.0) * rot(6.0, 0.0, 0.0), 1.6);
    o.extend(sheep::head(cfg, &h, true));
    let point = cfg.r_feature(0.34) / h.s;
    for s in [-1.0, 1.0] {
        let horn: Vec<[f64; 3]> = linspace(90.0, 325.0, 7)
            .map(|a: f64| {
                let (n, c) = a.to_radians().sin_cos();
                [(0.5 + 1.1 * (a - 90.0) / 235.0) * s, 0.45 - 0.8 * c, 0.1 + 0.8 * n]
            })
            .collect();
        o.push(add(h.vine(&horn, &[0.36, 0.36, 0.34, 0.31, 0.28, 0.25, point]), 0.06));
    }
    // felt hat: broad brim turned up, a knob on top
    let hat = Local::new(h.p(0.0, 0.05, 1.05), h.r * rot(0.0, 14.0, 0.0), 1.0);
    o.extend([
        add(hat.ell([0.0, 0.0, 0.0], [1.9, 1.9, 1.2]), 0.05),
        add(Ring(hat.p(0.0, 0.0, 0.1), hat.dir(0.0, 0.0, 1.0), 1.85, cfg.pick(0.58, 0.66)), 0.05),
        add(hat.cone([0.0, 0.0, 0.8], [0.0, 0.1, 2.7], 1.35, 0.55), 0.2),
        add(hat.sphere([0.0, 0.1, 3.2], 0.68), 0.05),
    ]);
    o
}

/// The lamb, not shorn, asleep in the fleece with its chin on a beating stick.
fn lamb(cfg: &Cfg) -> Vec<Op> {
    let zm = GP + cfg.pick(1.05, 1.35);
    let mut o = Vec::new();
    sheep::fleece(&mut o, Ellipsoid(v(-17.9, -14.7, zm + 2.1), v(2.2, 3.0, 1.9), M3::ID), cfg.pick(0.75, 0.9), 0.1);
    let h = Local::new(v(-17.6, -17.7, zm + 2.95), rot(6.0, 0.0, 8.0), 1.1);
    o.extend(sheep::head(cfg, &h, true));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Everyone is one body inside the tile and touches what carries them; the shears stay out of reach.
    #[test]
    fn the_sheep_have_the_shears() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let zm = GP + cfg.pick(1.05, 1.35);
            let roll = felt_roll(cfg, -9.6, 7.6, GP, 19.0, 4.3);
            let stack = felt_stack(cfg, 15.2, 14.6, GP, 14.0, 11.0, &mut Rng::new(1), 6, 0.0);
            let wool = fleece(cfg, -21.2, -3.4, -21.4, -9.8, zm, &mut Rng::new(1));
            let frame = drying_frame(cfg, -9.0, 19.8, GP, 18.0, 15.5, &mut Rng::new(1));
            let [man, shears, ewe, ram, lamb] =
                [felter(cfg), shears(cfg), ewe(cfg), ram(cfg), lamb(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("felter", &man), ("shears", &shears), ("ewe", &ewe), ("ram", &ram), ("lamb", &lamb)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > 0.3 - G && b[1] > 0.3 - G && b[3] < G - 0.3 && b[4] < G - 0.3, "{name} {b:?}, fdm {fdm}");
            }
            for (name, m) in [("shears", &shears), ("ewe", &ewe)] {
                let b = bounds(m);
                assert!(b[2] < GP - 0.1 && b[2] > 0.5, "{name} {b:?}, fdm {fdm}");
            }
            for (name, a, b) in [("man in the roll", &man, &roll), ("ewe", &ewe, &roll), ("ram", &ram, &stack), ("lamb", &lamb, &wool)] {
                assert!(!(a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
            for (name, a, b) in [
                ("reach", &man, &shears),
                ("man and ewe", &man, &ewe),
                ("man and ram", &man, &ram),
                ("man and stack", &man, &stack),
                ("shears and stack", &shears, &stack),
                ("ewe and frame", &ewe, &frame),
                ("ram and shears", &ram, &shears),
            ] {
                assert!((a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
        }
    }
}
