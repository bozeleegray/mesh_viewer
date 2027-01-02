//! Winter King's Throne (#1587), 3x2: an open court. Bare branches rise on three sides and meet in a vault, black thorn closes the
//! back. The throne is of ice crystals with antlers. A frost star is cut into the ice of the floor. Three petitioners have waited
//! until they froze; the fourth in the queue is a snowman. One piece: court.
use crate::geom::{rot, v, UP, V3};
use crate::kits::arctic_village::{icicle, snow_cap};
use crate::kits::fey::{bramble, branch, frost_star, snow_on};
use crate::kits::folk::Local;
use crate::kits::underdark::{ball, crystal, crystals, filled, rock};
use crate::kits::village::{bx, chain, clean, cone, diff, hull, union};
use crate::kits::village_terrain::{snow_plate, SNOW};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const HALF: [f64; 2] = [37.9, 25.2];
/// Top of the ice.
const ICE: f64 = SNOW + 0.6;
/// Those who wait: x, y, the way they face (0: -Y).
const QUEUE: [[f64; 3]; 3] = [[-24.5, -9.5, 145.0], [24.5, -12.0, 212.0], [25.0, 5.5, 235.0]];
const SNOWMAN: [f64; 3] = [-25.0, 7.0, 120.0];
/// Radii of a limb of the vault at the ground and at its end.
const LIMB: [f64; 2] = [2.3, 1.1];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1587);
    let mut keep = vec![bx(-19.0, 19.0, -24.0, 12.0, 0.0, 9.0), bx(-15.0, 15.0, 8.0, 25.2, 0.0, 9.0)];
    keep.extend(QUEUE.iter().chain([&SNOWMAN]).map(|q| bx(q[0] - 5.0, q[0] + 5.0, q[1] - 5.0, q[1] + 5.0, 0.0, 9.0)));
    let keep = union(&keep);
    let mut parts = vec![snow_plate(cfg, HALF[0], &mut rng, &keep, 4, 0, Some(HALF[1])), floor(cfg), throne(cfg, &mut rng), vault(cfg, &mut rng)];
    for (k, &[x, y, turn]) in QUEUE.iter().enumerate() {
        let l = Local(v(x, y, SNOW), rot(0.0, 0.0, turn), 1.0);
        let (ops, snow) = petitioner(cfg, k, &l);
        parts.push(rock(cfg, &ops, 0.18));
        // frozen to the ground, with snow on the head
        parts.push(snow_cap(cfg, snow[0], snow[1], snow[2], 1.9, 1.9, 1.6));
        for s in [-1.0, 1.0] {
            let p = l.p(s * 3.6, 2.4 - 1.4 * s, 0.0);
            parts.push(crystals(cfg, p[0], p[1], SNOW, 6, 8.0 + 1.5 * s, &mut rng, 1.5, 3.0, 24.0));
        }
    }
    parts.push(snowman(cfg));
    // black thorn along the back, two canes that cross
    for (s, r) in [(1.0, 1.0), (-1.0, 0.85)] {
        let cane: Vec<V3> = (0..=10).map(|k| v(-33.0 + 6.6 * k as f64, 22.6, 7.0 + s * if k % 2 == 0 { 4.6 } else { -4.0 })).collect();
        parts.push(bramble(cfg, &cane, r, &mut rng, 3));
    }
    for x in [-34.6, 34.6] {
        let cane = [[-18.0, 2.4], [-13.0, 8.0], [-7.0, 9.6], [-1.0, 6.0], [6.0, 11.0], [13.0, 8.0], [20.0, 3.0]].map(|[y, z]| v(x, y, z));
        parts.push(bramble(cfg, &cane, 0.95, &mut rng, 3));
    }
    let court = &union(&parts) ^ &bx(-HALF[0], HALF[0], -HALF[1], HALF[1], 0.0, 90.0);
    // a twig that leaves the plate and comes back is cut off
    filled(vec![("court", clean(&court, 5.0))])
}

/// Sheet of ice before the throne: a large frost star between four small ones.
fn floor(cfg: &Cfg) -> Manifold {
    let slab = |g: f64, z0: f64, z1: f64| hull(&[bx(-17.0 - g, 17.0 + g, -18.0, 5.0, z0, z1), bx(-12.0, 12.0, -22.5 - g, 9.5, z0, z1)]);
    let mut stars = vec![frost_star(cfg, 0.0, -7.6, ICE, 12.4, 0.4)];
    for [x, y] in [[-13.0, -16.6], [13.0, -16.6], [-13.0, 1.4], [13.0, 1.4]] {
        stars.push(frost_star(cfg, x, y, ICE, 3.6, 0.4));
    }
    diff(&hull(&[slab(0.6, SNOW - 0.3, SNOW), slab(0.0, SNOW, ICE)]), &stars)
}

/// The throne on two steps: a seat of ice, crystals for its back and its arms, antlers that spread from it.
fn throne(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let step = |x: f64, y0: f64, z0: f64, z1: f64| hull(&[bx(-x, x, y0, 24.4, z0, z1 - 0.4), bx(-x + 0.4, x - 0.4, y0 + 0.4, 24.4, z0, z1)]);
    let mut out = vec![
        step(12.6, 8.2, SNOW - 0.3, 3.8),
        step(9.4, 10.6, 3.5, 5.4),
        hull(&[bx(-3.8, 3.8, 14.2, 20.0, 5.1, 5.2), bx(-4.8, 4.8, 13.0, 20.0, 9.4, 10.6)]),
        // the back, its middle crystal the tallest
        crystal(cfg, 0.0, 20.2, 4.6, 3.3, 32.0, 0.0, 0.0, 30.0),
    ];
    for s in [-1.0, 1.0] {
        for [x, r, h, tilt] in [[4.0, 2.7, 26.0, 5.0], [7.0, 2.2, 20.0, 9.0], [9.4, 1.7, 14.0, 14.0], [11.2, 1.3, 9.0, 20.0]] {
            out.push(crystal(cfg, s * x, 20.6, 4.6, r, h, tilt, 90.0 * s, 30.0));
        }
        // arms
        out.push(hull(&[bx(s * 5.6 - 0.9, s * 5.6 + 0.9, 13.4, 19.6, 5.1, 5.2), bx(s * 5.8 - 1.1, s * 5.8 + 1.1, 12.8, 19.6, 12.6, 13.6)]));
        out.push(crystal(cfg, s * 5.8, 13.8, 13.0, 1.1, 4.4, 8.0, 90.0 * s, 0.0));
        out.push(crystals(cfg, s * 10.6, 13.0, 3.8, 5, 6.5, rng, 1.2, 2.2, 22.0));
        out.extend(antler(cfg, s));
    }
    out.push(snow_cap(cfg, 0.0, 9.4, 3.7, 6.0, 1.0, 0.6));
    union(&out)
}

/// Antler that springs from the back of the throne on the side s and spreads outward and up, every tine rising.
fn antler(cfg: &Cfg, s: f64) -> Vec<Manifold> {
    let p = |x: f64, y: f64, z: f64| v(s * x, y, z);
    let beam = [p(2.6, 19.6, 25.0), p(8.2, 17.4, 29.6), p(13.4, 16.6, 35.6), p(14.6, 16.0, 42.6)];
    let tine = |a: V3, b: V3, c: V3, r: f64| chain(&[a, b, c], &[r, 0.85 * r, cfg.pick(0.4, 0.55)], cfg.seg(14));
    vec![
        branch(cfg, &beam, [1.7, cfg.pick(0.5, 0.6)], 0, 0.0, &mut Rng::new(1)),
        ball(cfg, s * 2.8, 19.4, 25.2, 2.1, [1.0; 3], 20),
        tine(p(5.4, 18.4, 27.0), p(5.8, 15.0, 30.0), p(5.4, 13.6, 34.5), 1.1),
        tine(p(8.2, 17.4, 29.6), p(8.4, 15.8, 34.0), p(7.4, 15.4, 39.0), 1.1),
        tine(p(11.4, 16.8, 32.8), p(16.0, 15.0, 36.0), p(18.4, 14.4, 40.6), 1.0),
        tine(p(13.8, 16.4, 38.0), p(11.6, 16.0, 41.6), p(10.8, 15.8, 45.4), 0.9),
    ]
}

/// Six trunks at the sides whose limbs meet over the court, tied by a ridge and by slanting limbs, with snow and icicles.
fn vault(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rows = [[-19.0, -13.0], [2.0, 1.0], [21.0, 19.0]];
    let mut out = Vec::new();
    for s in [-1.0, 1.0] {
        for [y, top] in rows {
            let p = |x: f64, t: f64, z: f64| v(s * x, y + (top - y) * t, z);
            let limb = [p(34.2, 0.0, SNOW - 0.3), p(34.8, 0.0, 14.0), p(31.8, 0.1, 27.0), p(22.6, 0.35, 40.0), p(11.0, 0.7, 50.0), p(0.0, 1.0, 58.0)];
            out.push(branch(cfg, &limb, LIMB, 7, 8.0, rng));
            // roots
            out.push(cone(s * 34.2, y, SNOW - 0.3, 3.4, 1.9, 3.0, cfg.seg(24)));
            for a in [0.5, 2.4, 4.4f64] {
                let q = v(s * 34.2 + 3.6 * a.cos(), y + 3.6 * a.sin(), SNOW);
                out.push(chain(&[v(s * 34.2, y, SNOW + 2.4), q], &[1.4, 0.7], cfg.seg(12)));
            }
            out.push(icicle(cfg, s * 22.6, y + (top - y) * 0.35, 39.4, 4.6));
            // snow where the limb is no longer steep
            for part in [13..=17, 19..=23] {
                out.push(snow_on(cfg, &limb, LIMB, part));
            }
        }
        // from the limbs in front and behind up to the one in the middle
        for [y0, y1] in [[-18.4, 0.6], [20.8, 2.4]] {
            let p = [v(s * 31.8, y0, 27.0), v(s * 27.0, y0 + (y1 - y0) * 0.45, 37.0), v(s * 11.6, y1, 49.6)];
            out.push(branch(cfg, &p, [1.3, 0.9], 3, 6.0, rng));
        }
    }
    out.push(branch(cfg, &[v(0.0, -13.0, 58.0), v(0.0, 1.0, 58.4), v(0.0, 19.0, 58.0)], [1.3, 1.3], 4, 6.0, rng));
    union(&out)
}

/// One who waits, frozen: 0 begs on his knees, 1 bows with his hat in his hands, 2 holds out a gift. Returns the parts and
/// where the snow lies on the head: 0.9 mm below the highest point of the hair.
fn petitioner(cfg: &Cfg, kind: usize, l: &Local) -> (Vec<Op>, V3) {
    let folds = |o: &mut Vec<Op>, n: usize, r0: f64, r1: f64, h: f64| {
        for k in 0..n {
            let (s, c) = (2.0 * std::f64::consts::PI * (k as f64 + 0.3) / n as f64).sin_cos();
            o.push(sub(l.tube(&[[r0 * c, r0 * s, 0.4], [0.5 * (r0 + r1) * 1.03 * c, 0.5 * (r0 + r1) * 1.03 * s, 0.5 * h], [r1 * c, r1 * s, h]], &[cfg.pick(0.4, 0.5), cfg.pick(0.35, 0.5), 0.2]), 0.3));
        }
    };
    // shoulders, neck and head lie over one point; the arms go from the shoulders over the elbows to the hands
    let (mut o, chest, head, arms): (Vec<Op>, [f64; 3], [f64; 3], [[f64; 3]; 2]) = match kind {
        0 => {
            let mut o = vec![add(l.ell([0.0, 1.8, 1.9], [3.9, 5.4, 2.9]), 0.2), add(l.cone([0.0, 0.2, 2.4], [0.0, -0.4, 9.6], 3.2, 2.6), 1.0)];
            o.push(add(l.ell([-1.3, 6.2, 1.0], [1.1, 1.6, 1.1]), 0.2));
            o.push(add(l.ell([1.3, 6.2, 1.0], [1.1, 1.6, 1.1]), 0.2));
            (o, [0.0, -0.5, 11.0], [0.0, -1.0, 16.0], [[4.1, -3.6, 11.6], [0.7, -5.4, 15.6]])
        }
        1 => {
            let mut o = vec![add(l.cone([0.0, 0.6, 0.2], [0.0, 0.4, 13.0], 4.1, 2.8), 0.2)];
            folds(&mut o, 9, 4.2, 2.9, 11.0);
            (o, [0.0, -1.4, 18.6], [0.0, -4.2, 22.6], [[4.4, -2.8, 14.4], [1.3, -5.6, 13.0]])
        }
        _ => {
            let mut o = vec![add(l.cone([0.0, 0.0, 0.2], [0.0, 0.2, 13.4], 4.0, 2.7), 0.2)];
            folds(&mut o, 9, 4.1, 2.8, 11.5);
            (o, [0.0, 0.0, 19.4], [0.0, -0.9, 24.6], [[4.3, -2.0, 15.0], [1.6, -6.0, 15.4]])
        }
    };
    let waist = if kind == 0 { [0.0, -0.3, 8.6] } else { [0.0, 0.3, 13.0] };
    o.push(add(l.cone(waist, chest, 2.5, 2.8), 0.8));
    o.push(add(l.tube(&[[-3.2, chest[1], chest[2] + 0.4], [0.0, chest[1] + 0.2, chest[2] + 1.0], [3.2, chest[1], chest[2] + 0.4]], &[1.4]), 0.6));
    o.push(add(l.cone([0.0, chest[1], chest[2] + 1.0], [head[0], head[1] + 0.3, head[2] - 1.2], 1.3, 1.1), 0.3));
    let h = Local(l.p(head[0], head[1], head[2]), l.r * rot([-22.0, 34.0, 4.0][kind], 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.85, 2.05, 2.4]), 0.25));
    o.push(add(h.ell([0.0, 0.75, 0.55], [2.15, 1.95, 2.35]), 0.2)); // hair
    o.push(add(h.cone([0.0, -1.85, 0.35], [0.0, -2.45, -0.35], 0.3, 0.42), 0.12));
    o.push(sub(h.ell([0.0, -2.1, -1.15], [0.6, 0.6, cfg.pick(0.35, 0.45)]), 0.08)); // an open mouth
    for s in [-1.0, 1.0] {
        o.push(sub(h.ell([s * 0.78, -1.9, 0.45], [0.45, 0.45, 0.36]), 0.1));
        let [elbow, hand] = arms;
        o.push(add(l.tube(&[[s * 3.3, chest[1], chest[2] + 0.2], [s * elbow[0], elbow[1], elbow[2]], [s * hand[0], hand[1], hand[2]]], &[1.45, 1.2, 0.9]), 0.4));
        o.push(add(l.sphere([s * hand[0], hand[1] - 0.4, hand[2]], 1.0), 0.2));
    }
    match kind {
        0 => o.push(add(l.ell([0.0, -5.8, 16.4], [0.95, 0.8, 1.5]), 0.2)), // folded hands
        1 => {
            // the hat, its crown down
            o.push(add(l.ell([0.0, -6.4, 13.2], [2.4, 1.7, cfg.pick(0.55, 0.7)]), 0.1));
            o.push(add(l.ell([0.0, -6.4, 12.2], [1.5, 1.2, 1.5]), 0.15));
        }
        _ => {
            o.push(add(l.cuboid([0.0, -7.0, 15.6], [2.1, 1.7, 1.6], 0.2), 0.08));
            o.push(add(l.cuboid([0.0, -7.0, 15.6], [cfg.pick(0.4, 0.55), 1.95, 1.85], 0.1), 0.05));
            o.push(add(l.ell([-0.75, -7.0, 17.6], [0.85, 0.5, 0.6]), 0.1));
            o.push(add(l.ell([0.75, -7.0, 17.6], [0.85, 0.5, 0.6]), 0.1));
        }
    }
    let up = [2.15, 1.95, 2.35].iter().enumerate().map(|(k, r)| (h.r.0[k][2] * r).powi(2)).sum::<f64>().sqrt();
    (o, h.p(0.0, 0.75, 0.55) + UP * (up - 0.9))
}

/// Snowman in the queue, 16 high, with a carrot for a nose and arms of twigs.
fn snowman(cfg: &Cfg) -> Manifold {
    let [x, y, turn] = SNOWMAN;
    let mut out = vec![
        ball(cfg, 0.0, 0.0, 3.2, 4.4, [1.0, 1.0, 0.92], 40),
        ball(cfg, 0.0, 0.0, 9.0, 3.3, [1.0, 1.0, 0.95], 36),
        ball(cfg, 0.0, -0.2, 13.6, 2.4, [1.0; 3], 32),
        chain(&[v(0.0, -2.0, 13.6), v(0.0, -5.0, 13.3)], &[0.75, cfg.pick(0.35, 0.5)], cfg.seg(12)),
        // an upturned nutshell for a hat
        cone(0.0, -0.1, 15.1, 2.3, 1.2, 1.7, cfg.seg(28)),
        cone(0.0, -0.1, cfg.pick(14.9, 14.5), 2.5, 2.5, cfg.pick(0.5, 1.0), cfg.seg(28)),
    ];
    let bead = cfg.pick(0.4, 0.55);
    out.extend([[0.85, -2.3, 14.4], [-0.85, -2.3, 14.4], [0.0, -3.2, 10.2], [0.0, -3.35, 8.4]].map(|[a, b, c]| ball(cfg, a, b, c, bead, [1.0; 3], 12)));
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.5, 0.6);
        let hand = v(s * 6.2, -1.8, 13.0);
        out.push(chain(&[v(s * 2.6, 0.0, 9.6), v(s * 4.8, -1.0, 10.6), hand], &[0.7, r], cfg.seg(12)));
        out.extend([[1.0, 0.2, 1.4], [-0.3, -0.8, 1.7]].map(|[a, b, c]| chain(&[hand, hand + v(s * a, b, c)], &[r, cfg.pick(0.4, 0.5)], cfg.seg(12))));
    }
    let m = &union(&out) ^ &bx(-9.0, 9.0, -9.0, 9.0, -0.3, 20.0);
    m.rotate(0.0, 0.0, turn).translate(x, y, SNOW)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn piece_is_whole() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// FDM: hardly any of the surface is thinner than 1 mm. What is left are the edges of grooves, feet and dents.
    #[test]
    fn small_parts_are_not_too_thin_for_fdm() {
        use super::*;
        let cfg = &Cfg { fdm: true, ..Cfg::default() };
        let check = |name: &str, m: &Manifold, most: f64| {
            let thin = crate::check::thin_share(cfg, m);
            println!("{name}: {thin:.4}");
            assert!(thin < most, "{name}: {thin}");
        };
        check("snowman", &snowman(cfg), 0.01);
    }
}
