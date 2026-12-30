//! Shark Arena (#1578), 3x3. Pieces: arena, grille.
//!
//! A bowl of rock: three tiers of seats and four corner blocks round a floor of sand 51 mm across. The beast gate at the front has a
//! grille that lifts out of a slot. The box of the ruler stands at the rear under three sea fans.
use crate::geom::{v, UP, V3};
use crate::kits::fey::Round;
use crate::kits::forest::{lancet, lancet_prism};
use crate::kits::infernal::bone;
use crate::kits::reef_growth::*;
use crate::kits::ruin_props::skull;
use crate::kits::underdark::{ball, filled, lathe, polar, turn};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, diff, hull, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const H: f64 = 37.9;
/// Outline of the rock: half its size and squareness.
const ROCK: f64 = 36.4;
const N: f64 = 5.0;
/// Inner radius and height of each tier; the last one makes the blocks in the corners.
const TIERS: [[f64; 2]; 4] = [[25.8, 10.0], [29.4, 14.0], [33.0, 18.0], [37.4, 22.0]];
/// Gate house: y of its middle, half its sizes, its top.
const GATE_Y: f64 = -31.4;
const GATE: [f64; 2] = [15.6, 5.7];
const GATE_TOP: f64 = 49.0;
/// Opening of the gate.
const DOOR: [f64; 2] = [14.0, 42.0];
/// Box of the ruler: y of its middle, half its sizes, its floor.
const BOX_Y: f64 = 31.4;
const BOX: [f64; 2] = [12.6, 5.8];
const BOX_TOP: f64 = 24.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1578);
    let arena = arena(cfg, &mut rng);
    filled(vec![("arena", arena), ("grille", grille(cfg))])
}

fn arena(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let half = [ROCK, ROCK];
    // the bowl: each riser has the relief of brain coral
    let mut bowl = Vec::new();
    let mut low = 1.2;
    for (i, [r, z]) in TIERS.into_iter().enumerate() {
        bowl.push(brain_column(cfg, &Round { x: 0.0, y: 0.0, prof: vec![[low, r + 0.2], [z, r + 0.2]] }, low, z + 0.02, 0.45, 90 + i as u64));
        low = z;
    }
    bowl.push(cyl(0.0, 0.0, 22.0, 60.0, 30.0, 64));
    let rock = diff(&squarish_column(cfg, [0.0, 0.0], half, N, [1.0, 24.0], 0.5, 1578), &bowl);
    let mut out = vec![rock];
    // edges of the seats
    for [r, z] in &TIERS[..3] {
        out.push(at(&torus(r + 0.75, cfg.pick(0.6, 0.7), 14, cfg.seg(128)), v(0.0, 0.0, z - 0.1)));
    }
    let mut cuts = joints(cfg);
    out.push(gate(cfg, rng));
    out.push(ruler(cfg, rng));
    cuts.push(lancet_prism(DOOR[0], DOOR[1], 1.6, -42.0, -22.0));
    // slot for the grille
    cuts.push(bx(-7.9, 7.9, GATE_Y - 1.3, GATE_Y + 1.3, 24.0, GATE_TOP + 8.0));
    let stone = diff(&union(&out), &cuts);
    let mut all = vec![seabed(cfg, [H, H], &[], 1578), stone];
    all.extend(sand(cfg, rng));
    all.extend(outside(cfg, rng));
    all.extend(crowd(cfg, rng));
    &union(&all) ^ &bx(-H, H, -H, H, 0.0, 90.0)
}

/// Joints between the seats on each tier.
fn joints(cfg: &Cfg) -> Vec<Manifold> {
    let w = cfg.pick(0.22, 0.3);
    let mut out = Vec::new();
    for (i, [r, z]) in TIERS[..3].iter().enumerate() {
        let n = 20 + 2 * i;
        for k in 0..n {
            let a = 360.0 * (k as f64 + 0.5 * (i % 2) as f64) / n as f64;
            out.push(turn(&bx(-w, w, -r - 3.7, -r + 0.6, z - 0.4, z + 0.8), 0.0, 0.0, a));
        }
    }
    out
}

/// The gate house over the entrance of the beasts.
fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let on = |a: f64, z: f64| {
        let (p, n) = on_squarish([0.0, GATE_Y], GATE, 4.0, a, z);
        (p - n * 0.45, n)
    };
    let mut out = vec![squarish_column(cfg, [0.0, GATE_Y], GATE, 4.0, [1.0, GATE_TOP], 0.4, 95)];
    let r = cfg.pick(1.1, 1.25);
    for d in [-1.0, 1.0] {
        // frame of the opening, outside and inside
        let line: Vec<V3> = lancet(DOOR[0], DOOR[1], 1.6, 9)[1..]
            .iter()
            .chain(&[[-0.5 * DOOR[0], 1.6]])
            .map(|p| {
                let q = 2.0 * p[0] / DOOR[0];
                v(p[0] + 0.65 * r * q, GATE_Y + d * (GATE[1] - 0.2), p[1] + 0.7 * r * (1.0 - q.abs()))
            })
            .collect();
        out.push(chain(&line, &[r], cfg.seg(14)));
        // teeth of sharks round the head of the opening
        for p in lancet(DOOR[0] + 5.0, DOOR[1] + 2.6, 1.6, 6)[3..].iter().take(9) {
            let c = v(p[0], GATE_Y + d * (GATE[1] - 0.5), p[1]);
            let inward = v(-p[0], 0.0, 33.0 - p[1]).unit();
            out.push(chain(&[c, c + v(0.0, 0.9 * d, 0.0) + inward * 1.8], &[1.05, cfg.pick(0.45, 0.6)], 14));
        }
    }
    for (a, z) in [(80.0, 40.0), (-80.0, 40.0)] {
        out.push(climbing(cfg, &on, a, [1.6, z], 8.0, cfg.pick(1.1, 1.25), rng));
    }
    out.push(barnacles(cfg, &on, 62.0, 12.0, 4.5, 6, rng));
    out.push(barnacles(cfg, &on, -62.0, 26.0, 4.5, 6, rng));
    for d in [-1.0, 1.0] {
        // lamps toward the sand
        let (p, n) = (v(11.6 * d, GATE_Y + GATE[1] - 0.4, 28.0), v(0.0, 1.0, 0.0));
        out.push(pearl_lamp(cfg, p, n));
        // crest at both ends of the roof
        out.push(brain_ball(cfg, v(12.6 * d, GATE_Y, GATE_TOP), 2.6, 97));
        out.push(branch_coral(cfg, v(12.6 * d, GATE_Y, GATE_TOP + 1.6), v(0.15 * d, 0.0, 1.0), 7.5, 1.2, rng));
    }
    union(&out)
}

/// The grille: bars with points, held in the slot by a beam that lies on the roof of the gate house.
fn grille(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(18);
    let r = cfg.pick(0.8, 0.95);
    let y = GATE_Y;
    let (z0, z1) = (34.4, GATE_TOP + 1.2);
    let mut out = Vec::new();
    for k in -2..=2 {
        let x = 3.2 * f64::from(k);
        out.push(chain(&[v(x, y, z0 - 1.6), v(x, y, z0), v(x, y, z1)], &[cfg.pick(0.5, 0.65), r, r], s));
    }
    for z in [z0 + 1.4, z0 + 5.4] {
        out.push(cyl_x(y, z, r, -7.0, 7.0, s));
    }
    // the beam, with a ring to lift it
    out.push(bx(-9.0, 9.0, y - 1.7, y + 1.7, GATE_TOP, GATE_TOP + 2.4));
    for x in [-8.4, 8.4] {
        out.push(bx(x - 0.7, x + 0.7, y - 2.0, y + 2.0, GATE_TOP, GATE_TOP + 2.8));
    }
    out.push(at(&torus(1.8, cfg.pick(0.6, 0.7), 14, cfg.seg(32)).rotate(90.0, 0.0, 0.0), v(0.0, y, GATE_TOP + 3.8)));
    union(&out)
}

/// The box of the ruler: a block with a shell throne, a rail, and three sea fans that lean over it.
fn ruler(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = BOX_TOP;
    let front = BOX_Y - BOX[1];
    let mut out = vec![squarish_column(cfg, [0.0, BOX_Y], BOX, 5.0, [1.0, z], 0.4, 96)];
    // its face: a scallop between two tridents
    let face = v(0.0, -1.0, 0.0);
    out.push(scallop(cfg, v(0.0, front + 0.3, 15.0), face, 3.8, 0.0));
    for d in [-1.0, 1.0] {
        out.push(trident(cfg, v(8.0 * d, front + 0.1, 3.2), v(8.0 * d, front + 0.1, 22.4), v(1.0, 0.0, 0.0)));
        // the rail
        for x in [3.6, 5.9, 8.2, 10.4] {
            out.push(sponge(cfg, x * d, front + 1.7, z, 1.2, rng.uniform(3.2, 5.0)));
        }
        out.push(pearl_lamp(cfg, v(11.6 * d, front + 0.9, 17.0), face));
    }
    // the throne
    let [x, y] = [0.0, BOX_Y + 1.2];
    out.push(lathe(cfg, &[[0.0, -0.3], [2.7, -0.3], [2.1, 1.4], [2.9, 3.0], [2.9, 3.8], [0.0, 3.8]], x, y - 0.4, z, 32));
    out.push(scallop(cfg, v(x, y + 2.0, z + 6.6), face, 3.4, 0.0));
    out.push(hull(&[bx(-2.4, 2.4, y + 1.8, y + 2.6, z - 0.2, z), bx(-1.6, 1.6, y + 1.6, y + 2.2, z + 7.0, z + 7.2)]));
    // the fans
    for (x, h, lean, spin) in [(-8.2, 21.0, 14.0, 14.0), (8.2, 21.0, 14.0, -14.0), (0.0, 26.0, 11.0, 0.0)] {
        let o = V3::splat(0.0);
        let stem = chain(&[o, UP * (0.4 * h), UP * (0.75 * h)], &[1.7, 1.3, 0.9], cfg.seg(16));
        let fan = union(&[fan_coral(cfg, o, v(1.0, 0.0, 0.0), 0.72 * h, h, rng), stem]);
        out.push(at(&fan.rotate(lean, 0.0, spin), v(x, BOX_Y + 4.2, z - 0.2)));
    }
    union(&out)
}

/// Bones and broken weapons in the sand.
fn sand(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = Vec::new();
    out.push(skull(-14.0, 9.0, g - 0.2, 2.0, -30.0));
    out.push(skull(16.6, -7.0, g - 0.6, 1.9, 60.0));
    let b = |x: f64, y: f64, l: f64, a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        bone(cfg, v(x, y, g + 0.3), v(x + l * c, y + l * s, g + 0.5), cfg.pick(0.65, 0.75))
    };
    out.extend([b(-18.0, 4.0, 5.0, 40.0), b(-11.0, 13.0, 4.4, -20.0), b(12.0, -11.0, 5.0, 10.0), b(4.0, 17.0, 4.6, 150.0), b(-6.0, -17.0, 4.6, 70.0)]);
    // ribs that stand out of the sand on both sides of a backbone
    for k in 0..5 {
        let x = 9.0 + 2.4 * f64::from(k);
        let w = 3.8 - 0.35 * f64::from(k);
        out.push(ball(cfg, x, 11.6, g + 0.3, 1.0, [1.1, 1.0, 0.9], 14));
        for d in [-1.0, 1.0] {
            let line = [v(x, 11.6, g + 0.3), v(x, 11.6 + 0.8 * w * d, g + 0.6), v(x + 0.4, 11.6 + w * d, g + 2.6), v(x + 0.7, 11.6 + 0.75 * w * d, g + 4.6 - 0.3 * f64::from(k))];
            out.push(chain(&line, &[0.7, 0.75, 0.7, cfg.pick(0.5, 0.6)], cfg.seg(12)));
        }
    }
    // a trident that broke: its head stands in the sand, its shaft lies beside it
    let head = trident(cfg, v(0.0, 0.0, 0.0), v(0.0, 0.0, 16.0), v(1.0, 0.0, 0.0));
    let head = &head ^ &bx(-6.0, 6.0, -6.0, 6.0, 5.0, 20.0);
    out.push(at(&head.translate(0.0, 0.0, -16.0).rotate(158.0, 0.0, 25.0), v(-16.8, -9.0, g - 2.4)));
    let r = cfg.pick(0.8, 1.0);
    out.push(chain(&[v(-13.6, -13.4, g + 0.4), v(-5.6, -11.0, g + 0.4)], &[r], cfg.seg(14)));
    let whole = trident(cfg, v(-6.0, 3.0, 0.0), v(-6.0, 21.0, 0.0), v(1.0, 0.0, 0.0));
    let part = &whole ^ &bx(-12.0, 0.0, 9.6, 24.0, -3.0, 3.0);
    out.push(at(&part, v(0.0, 0.0, g + 0.4)));
    // a shield, and teeth that were lost
    out.push(scallop(cfg, v(18.4, 2.4, g), v(0.1, 0.0, 1.0), 2.2, 70.0));
    for _ in 0..cfg.choose(9, 6) {
        let (a, q) = (rng.uniform(0.0, 360.0), rng.uniform(6.0, 21.0));
        let [x, y] = polar(0.0, 0.0, q, a);
        out.push(chain(&[v(x, y, g + 0.1), v(x + 1.0, y + rng.uniform(-0.6, 0.6), g + 0.7)], &[0.8, 0.5], 12));
    }
    out
}

/// Coral on the outer face of the rock.
fn outside(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let on = |a: f64, z: f64| {
        let (p, n) = on_squarish([0.0, 0.0], [ROCK, ROCK], N, a, z);
        (p - n * 0.55, n)
    };
    let du = 1.45;
    let g = GROUND;
    let mut out = Vec::new();
    for (i, a) in [34.0, 56.0, 78.0, 102.0, 124.0, 147.0, 212.0, 236.0, 258.0, 281.0, 304.0, 326.0].into_iter().enumerate() {
        match i % 3 {
            0 => out.push(climbing(cfg, &on, a, [1.6, 16.5], du, cfg.pick(1.1, 1.25), rng)),
            1 => {
                out.push(barnacles(cfg, &on, a, 8.0 + rng.uniform(-2.0, 4.0), du, 7, rng));
                let (p, n) = on(a + 7.0, 13.0);
                out.push(starfish(cfg, p, n, 2.5, 20.0 * i as f64));
            }
            _ => {
                let (p, n) = on(a, 12.5);
                out.push(urchin(cfg, p - n * 0.3, n, 2.0));
                out.push(barnacles(cfg, &on, a + 5.0, 5.0, du, 5, rng));
            }
        }
    }
    // corners of the plate
    for [x, y] in [[35.4, 35.4], [-35.4, 35.4]] {
        out.push(branch_coral(cfg, v(x, y, g - 0.2), v(-0.1 * x / 35.0, -0.1, 1.0), 10.0, 1.3, rng));
    }
    for [x, y] in [[35.6, -35.6], [-35.6, -35.6]] {
        out.push(sea_grass(cfg, x, y, g, 7.0, 6, rng));
    }
    out
}

/// Growth on the corner blocks and cushions of sponge on the seats.
fn crowd(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (i, a) in [45.0, 135.0, 225.0, 315.0].into_iter().enumerate() {
        let [x, y] = polar(0.0, 0.0, 40.4, a);
        let z = TIERS[3][1];
        if i % 2 == 0 {
            out.push(sponges(cfg, x, y, z, 1.7, 7.0, 4, rng));
        } else {
            out.push(branch_coral(cfg, v(x, y, z - 0.3), UP, 9.0, 1.4, rng));
            out.push(ball(cfg, x, y, z, 1.9, [1.0, 1.0, 0.6], 16));
        }
    }
    for (a, i) in [(58.0, 0), (100.0, 1), (128.0, 0), (-66.0, 1), (-108.0, 0), (-140.0, 2), (76.0, 2), (-84.0, 2)] {
        let [r, z] = TIERS[i];
        let [x, y] = polar(0.0, 0.0, r + 2.1, a);
        let pad = hull(&[ball(cfg, -1.2, 0.0, 0.2, 1.1, [1.0, 1.0, 0.8], 16), ball(cfg, 1.2, 0.0, 0.2, 1.1, [1.0, 1.0, 0.8], 16)]);
        out.push(at(&pad.rotate(0.0, 0.0, a), v(x, y, z)));
    }
    for a in [150.0, 210.0] {
        let [x, y] = polar(0.0, 0.0, TIERS[1][0] + 1.9, a);
        out.push(anemone(cfg, x, y, TIERS[1][1], 1.5, rng));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}
