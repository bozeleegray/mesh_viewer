//! Revel Ring (#1588), 3x3: a fairy ring whose dancers cannot stop. Toadstools of four sizes round a dance floor 52 mm wide, worn
//! down by footprints that go round and round. On a stump a mouse plays the harp and a frog beats the drums. Outside lie a heap of
//! worn-out shoes and the skeleton of a guest who danced too long and still has them on. One piece: ring.
use crate::geom::{linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::fey::*;
use crate::kits::folk::{hoop, mouse, Local};
use crate::kits::forest_folk::frog;
use crate::kits::lumberwoods::stump;
use crate::kits::underdark::{filled, polar, rock, toadstool};
use crate::kits::village::{bx, chain, cyl, cylinder, diff, hull, place, union};
use crate::kits::village_props::skull;
use crate::rng::Rng;
use crate::sdf::{add, Op};
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 37.9;
/// Radius of the dance floor, and how far it is worn down.
const FLOOR: f64 = 26.0;
const WORN: f64 = 0.4;
/// Radius of the ring through the stems of the toadstools.
const RING: f64 = 32.0;
/// The four sizes: height of the stem and radius of the cap.
const SIZES: [[f64; 2]; 4] = [[2.8, 2.0], [6.0, 3.0], [11.0, 4.2], [18.0, 5.6]];
/// One quarter of the ring: angle and size.
const QUARTER: [[f64; 2]; 7] = [[5.0, 1.0], [18.5, 2.0], [30.0, 0.0], [45.0, 3.0], [61.0, 1.0], [70.5, 0.0], [82.0, 2.0]];
/// Stump of the musicians: its middle, radius and height.
const STUMP: [f64; 4] = [0.0, 32.0, 5.3, 7.0];

/// Toadstools of the ring: [angle, size]. There is a way in at the front, and the stump stands at the back.
fn ring() -> impl Iterator<Item = [f64; 2]> {
    let all = (0..4).flat_map(|k| QUARTER.map(|[a, s]| [a + 90.0 * k as f64, s]));
    all.filter(|&[a, _]| (10.0..350.0).contains(&a) && !(165.0..191.0).contains(&a))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1588);
    let mut parts = vec![ground(cfg, &mut rng), band(cfg)];
    for [a, s] in ring() {
        let [h, r] = SIZES[s as usize];
        let [x, y] = polar(0.0, 0.0, RING, a);
        let h = h * rng.uniform(0.92, 1.08);
        parts.push(toadstool(cfg, x, y, GROUND, h, r, None, Some(&mut rng), 40));
    }
    parts.extend(shoes(cfg));
    parts.extend(guest(cfg));
    for [x, y, h, r] in [[-32.0, 32.0, 19.0, 4.6], [32.4, 32.4, 14.0, 4.2]] {
        parts.push(flower(cfg, x, y, GROUND, h, r, [0.0, -0.8], &mut rng));
    }
    let m = &union(&parts) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0);
    filled(vec![("ring", m)])
}

/// Meadow with the bare floor in it: a rut along its rim and the prints of two dancers in circles.
fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut keep = vec![[0.0, 0.0, FLOOR + 0.6], [STUMP[0], STUMP[1], 7.4], [31.4, -30.6, 7.0], [-31.6, -31.6, 6.4], [-32.0, 32.0, 3.0], [32.4, 32.4, 3.0]];
    keep.extend(ring().map(|[a, s]| {
        let [x, y] = polar(0.0, 0.0, RING, a);
        [x, y, 0.55 * SIZES[s as usize][1] + 0.6]
    }));
    let plate = meadow(cfg, 3.0, 3.0, rng, &keep, &[], 14);
    let z = GROUND - WORN;
    let worn = cylinder(3.0, FLOOR - 0.4, FLOOR + 2.6, cfg.seg(128)).translate(0.0, 0.0, z);
    let rut = &cyl(0.0, 0.0, z - 0.3, 24.6, 1.0, cfg.seg(128)) - &cyl(0.0, 0.0, z - 1.0, 24.6 - cfg.pick(0.6, 0.9), 3.0, cfg.seg(128));
    // a print: sole and heel, its toe toward +X
    let print = union(&[
        cylinder(2.0, 1.0, 1.0, 20).scale(1.5, 0.85, 1.0).translate(0.7, 0.0, z - 0.35),
        cylinder(2.0, 0.65, 0.65, 16).translate(-1.6, 0.0, z - 0.35),
    ]);
    let mut cuts = vec![worn, rut];
    for (r, step, way) in [(20.6, 14.0, 1.0), (14.2, 20.0, -1.0), (8.0, 34.0, 1.0)] {
        for (i, a) in arange(0.0, 359.0 - 0.5 * step, step).enumerate() {
            // left and right in turn, now and then a turn on the heel
            let side = if i % 2 == 0 { 0.95 } else { -0.95 };
            let [x, y] = polar(0.0, 0.0, r + side, a);
            let turn = a + if way > 0.0 { 0.0 } else { 180.0 } + if i % 5 == 4 { 70.0 } else { 9.0 * side };
            cuts.push(print.rotate(0.0, 0.0, turn).translate(x, y, 0.0));
        }
    }
    diff(&plate, &cuts)
}

/// The stump with its musicians.
fn band(cfg: &Cfg) -> Manifold {
    let [x, y, r, h] = STUMP;
    let top = GROUND + h;
    let player = Local(v(x - 2.6, y + 1.9, top - 0.1), rot(0.0, 0.0, 12.0), 1.15);
    let harpist = Local(v(x + 3.0, y + 2.6, top - 0.1), rot(0.0, 0.0, -14.0), 1.3);
    let stick = cfg.pick(0.35, 0.5);
    let mut out = vec![
        rock(cfg, &[stump(cfg, v(x, y, GROUND - 0.3), r, h + 0.3, 1588)], 0.2),
        rock(cfg, &frog(cfg, &player), 0.14),
        rock(cfg, &mouse(cfg, &harpist, &[[0.2, 0.7, 0.3], [1.0, 1.3, 0.25], [0.4, 1.9, 0.25], [-0.8, 1.6, 0.3]]), 0.13),
        drum(cfg, x - 2.9, y - 2.0, top, 1.6, 2.3),
        drum(cfg, x - 0.3, y - 3.3, top, 1.0, 1.6),
        // the pillar in front, the sound box at the mouse
        harp(cfg, 7.4).rotate(0.0, 0.0, -100.0).translate(x + 2.4, y - 0.6, top),
    ];
    // drumsticks between the forefeet and the drums
    for [a, b] in [[v(-3.5, 0.4, 0.9), v(-2.9, -1.9, 2.3)], [v(-1.7, 0.4, 0.9), v(-0.4, -2.9, 1.6)]] {
        let o = v(x, y, top);
        out.push(chain(&[o + a, o + a.lerp(b, 0.5) + v(0.0, 0.0, 1.0), o + b], &[stick], 10));
    }
    union(&out)
}

/// A heap of worn-out shoes at the front left, a pair at the way in.
fn shoes(cfg: &Cfg) -> Vec<Manifold> {
    let shoe = dancing_shoe(cfg);
    let mut out: Vec<Manifold> = [[-31.8, -31.4, 0.0, 20.0], [-34.4, -29.8, 0.0, 65.0], [-29.0, -33.4, 0.0, -35.0], [-3.6, -33.6, 0.0, 8.0], [-0.9, -33.2, 0.0, -14.0]]
        .map(|[x, y, z, a]| shoe.rotate(0.0, 0.0, a).translate(x, y, GROUND + z))
        .to_vec();
    // two lie on the others, one of them on its side
    out.push(shoe.rotate(12.0, 0.0, 110.0).translate(-31.4, -31.8, GROUND + 1.7));
    out.push(shoe.rotate(0.0, 78.0, -50.0).translate(-33.0, -30.6, GROUND + 1.6));
    // the heap lies on trodden earth
    out.push(cylinder(1.0, 5.2, 3.6, cfg.seg(32)).translate(-31.8, -31.4, GROUND - 0.2));
    out
}

/// Skeleton that has sat down in the front right corner, its legs stretched out, one arm still raised in time.
fn guest(cfg: &Cfg) -> Vec<Manifold> {
    let l = Local(v(31.2, -28.0, GROUND), rot(0.0, 0.0, 14.0), 0.95);
    let r = cfg.pick(0.5, 0.62);
    let mut o: Vec<Op> = vec![
        // pelvis, spine, breastbone, collarbones
        add(l.ell([0.0, 0.3, 1.2], [1.9, 1.1, 1.2]), 0.1),
        add(l.tube(&[[0.0, 0.7, 1.4], [0.0, 1.0, 4.4], [0.0, 0.7, 7.6], [0.0, 0.2, 10.4]], &[0.75, 0.7, 0.7, 0.75]), 0.2),
        add(l.tube(&[[0.0, -1.3, 4.9], [0.0, -1.5, 8.0]], &[0.6]), 0.1),
        add(l.tube(&[[-2.7, 0.2, 8.6], [0.0, -1.0, 8.4], [2.7, 0.2, 8.6]], &[r]), 0.1),
    ];
    for (i, z) in linspace(4.6, 7.9, 4).enumerate() {
        let q = [1.75, 2.0, 1.95, 1.6][i];
        o.push(add(hoop(l.p(0.0, 0.9 - q, z), l.dir(0.0, 0.22, 1.0), 0.95 * q, cfg.pick(0.36, 0.5)), 0.08));
    }
    let limbs: [&[[f64; 3]]; 4] = [
        // a leg drawn up and one stretched out, the arm that props him, and the one that beats time
        &[[-1.3, 0.0, 1.3], [-2.6, -4.0, 5.4], [-2.3, -6.4, 1.3]],
        &[[1.3, 0.0, 1.3], [2.4, -4.0, 2.0], [2.9, -7.2, 1.3]],
        &[[-2.7, 0.2, 8.5], [-4.1, 1.0, 4.8], [-4.4, 0.4, 0.5]],
        &[[2.7, 0.2, 8.5], [4.5, -0.8, 6.6], [4.6, -2.2, 10.6]],
    ];
    for (i, p) in limbs.iter().enumerate() {
        for w in p.windows(2) {
            let [a, b] = [w[0], w[1]];
            let mid: [f64; 3] = std::array::from_fn(|k| 0.5 * (a[k] + b[k]));
            o.push(add(l.tube(&[a, mid, b], &[r + 0.15, r, r + 0.15]), 0.1));
            o.push(add(l.sphere(b, 0.78), 0.15));
        }
        if i > 1 {
            // hand
            let h = p[2];
            let way = if i == 2 { [0.0, -1.0, -0.1] } else { [0.0, -0.2, 1.0] };
            for x in cfg.choose(vec![-0.75, 0.0, 0.75], vec![-0.7, 0.7]) {
                let tip: [f64; 3] = [h[0] + 1.5 * x, h[1] + 2.0 * way[1], h[2] + 2.0 * way[2]];
                o.push(add(l.cone(h, tip, cfg.pick(0.5, 0.55), cfg.pick(0.36, 0.55)), 0.08));
            }
        }
    }
    let head = l.p(0.3, -0.5, 11.8);
    let mut out = vec![rock(cfg, &o, 0.13), skull(cfg, head[0], head[1], head[2], 4.2, 22.0)];
    // the shoes are still on: their mouths take the shins
    for [x, y] in [[-2.3, -6.9], [2.9, -7.7]] {
        let q = l.p(x, y, 0.0);
        out.push(dancing_shoe(cfg).scale(0.9, 0.9, 0.9).rotate(0.0, 0.0, 14.0).translate(q[0], q[1], GROUND));
    }
    // a cup that rolled out of his hand
    let c = l.p(-4.6, -3.4, 0.9);
    let rim = cfg.pick(1.3, 1.5);
    let cup = hull(&[cylinder(0.1, 0.9, 0.9, 20), cylinder(0.1, rim, rim, 20).translate(0.0, 0.0, 2.2)]);
    // it is empty: hollow on resin, a dent on FDM
    let (wall, deep) = (cfg.pick(0.5, 1.0), cfg.pick(1.6, 0.5));
    let cup = &cup - &cylinder(deep + 0.1, 0.7 * (rim - wall), rim - wall, 20).translate(0.0, 0.0, 2.3 - deep);
    out.push(place(&cup, rot(90.0, 0.0, 40.0), c + v(0.0, 0.0, 0.2)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn piece_is_whole() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The dance floor stays free for 50 mm, the caps stay on the plate, and neighbors do not touch.
    #[test]
    fn the_ring_fits() {
        let all: Vec<[f64; 2]> = ring().map(|[a, s]| [a, SIZES[s as usize][1]]).collect();
        for [a, r] in &all {
            assert!(RING - r > 25.0 && RING + r < LIM, "{a}");
        }
        for w in all.windows(2) {
            let gap = 2.0 * RING * (0.5 * (w[1][0] - w[0][0])).to_radians().sin() - w[0][1] - w[1][1];
            assert!(gap > -0.4, "{w:?}: {gap}");
        }
        assert!(STUMP[1] - STUMP[2] > 25.0 && STUMP[1] + STUMP[2] < LIM);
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
        let guest = guest(cfg);
        check("bones", &guest[0], 0.01);
        check("shoe", &guest[2], 0.12);
        check("cup", &guest[4], 0.12);
    }
}
