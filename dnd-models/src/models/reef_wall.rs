//! Reef Wall Segments (#1575), 2x1 in two one-square modules: a straight and an outer corner of living reef with a ledge for the
//! defenders behind it. Every end has the same section and a socket in the ledge for a dog-bone clip, as the Whalebone Gate has;
//! one clip lies in place. Pieces: straight, corner, clip.
use crate::geom::{v, UP};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::underdark::filled;
use crate::kits::village::{bx, diff, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half a module.
const H: f64 = G / 2.0 - EDGE;
/// Corner tower: distance of its axis from the middle, radius.
const TOWER: [f64; 2] = [7.5, 4.5];

pub fn build(cfg: &Cfg) -> Result<Built> {
    filled(vec![
        ("straight", straight(cfg).translate(-G / 2.0, 0.0, 0.0)),
        ("corner", corner(cfg).translate(G / 2.0, 0.0, 0.0)),
        ("clip", clip(cfg, 0.0)),
    ])
}

/// What lives on both faces of a stretch, at the places (x, z) of starfish and barnacles outside and of a starfish inside.
fn life(cfg: &Cfg, reef: &Reef, star: [f64; 2], crust: [f64; 2], within: f64, rng: &mut Rng) -> Manifold {
    let on = |x: f64, z: f64| reef.on(x, z);
    let (p, n) = on(star[0], star[1]);
    let back = v(within, -4.0, 22.5);
    union(&[
        starfish(cfg, p, n, 2.4, 25.0),
        barnacles(cfg, &on, crust[0], crust[1], 1.0, 6, rng),
        starfish(cfg, back, v(0.0, 1.0, 0.0), 2.4, 50.0),
        scallop(cfg, v(within + 1.0, -1.6, LEDGE), UP, 1.4, 160.0),
    ])
}

fn straight(cfg: &Cfg) -> Manifold {
    let rng = &mut Rng::new(1575);
    let reef = Reef::new(cfg, -H, H, 15750);
    let ports = [-5.0, 5.0];
    let on = |x: f64, z: f64| reef.on(x, z);
    let m = union(&[
        seabed(cfg, [H, H], &[], 1575),
        reef.solid(cfg, &ports),
        reef.port_rings(cfg, &ports),
        reef.crest(cfg, rng),
        reef.foot(cfg, [99.0, 99.0], rng),
        climbing(cfg, &on, 0.0, [2.4, 26.0], 1.0, cfg.pick(1.1, 1.25), rng),
        life(cfg, &reef, [9.0, 11.0], [-7.6, 11.0], 0.0, rng),
        sponges(cfg, -8.4, -1.6, LEDGE, 1.3, 6.0, 3, rng),
    ]);
    let m = &m ^ &bx(-H, H, -H, H, 0.0, 60.0);
    diff(&m, &[joint(cfg, H, 0.0), joint(cfg, -H, 180.0)])
}

/// The wall arrives at the left end and leaves at the rear end. A round head of coral covers the mitre.
fn corner(cfg: &Cfg) -> Manifold {
    let rng = &mut Rng::new(15751);
    let (a, b) = (Reef::new(cfg, -H, 5.0, 15752), Reef::new(cfg, -5.0, H, 15754));
    let [c, r] = TOWER;
    let tower = Round { x: c, y: -c, prof: vec![[1.0, r], [12.0, r - 0.3], [26.0, r - 0.5], [31.0, r + 0.1], [33.0, r - 0.9]] };
    let on = |a: f64, z: f64| tower.on(a, z);
    let run = |reef: &Reef, port: f64, star: [f64; 2], crust: [f64; 2], free: [f64; 2], rng: &mut Rng| {
        union(&[
            reef.solid(cfg, &[port]),
            reef.port_rings(cfg, &[port]),
            reef.crest(cfg, rng),
            reef.foot(cfg, free, rng),
            life(cfg, reef, star, crust, port + 1.2, rng),
        ])
    };
    let front = run(&a, -4.6, [-9.0, 11.0], [-2.6, 12.0], [2.4, 9.0], rng);
    let right = run(&b, 4.6, [9.0, 24.5], [8.6, 10.0], [-9.0, -2.4], rng).rotate(0.0, 0.0, 90.0);
    let m = union(&[
        seabed(cfg, [H, H], &[], 1576),
        front,
        right,
        brain_column(cfg, &tower, 1.0, 33.0, 0.45, 5),
        climbing(cfg, &on, 45.0, [2.0, 30.0], 14.0, cfg.pick(1.0, 1.2), rng),
        urchin(cfg, v(c, -c, 32.6), UP, 3.0),
        sponges(cfg, 1.4, -1.6, LEDGE, 1.4, 7.0, 4, rng),
    ]);
    let m = &m ^ &bx(-H, H, -H, H, 0.0, 60.0);
    diff(&m, &[joint(cfg, -H, 180.0), joint(cfg, H, 0.0).rotate(0.0, 0.0, 90.0)])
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
