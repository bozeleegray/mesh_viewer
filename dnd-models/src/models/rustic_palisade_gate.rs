//! Rustic Town Palisade (#166, set #146): Palisade Gate (`rustic_palisade_gate`, 3x1).
//!
//! A gate in a log palisade, three squares wide. Two log towers carry removable plank walkways with log parapets
//! (`walk_w`, `walk_e`); a lintel of logs lies between them, and a double gate closes the passage: the west leaf
//! shut, the east leaf swung 80 degrees into the village. Ladders climb the inner faces. Detail pass: strap hinges
//! on the leaves, a horned skull on the lintel, two bracket torches and a drop bar with staples.
//! Frame: x across the gate, y along the road (front = -Y), z up.
use crate::geom::v;
use crate::kits::palisade::{drop_bar, leaf, log, skull, strip, torch, walk, wall_run, Log, Run, BASE};
use crate::kits::village::{arange, make_room, rod, union};
use crate::kits::carpenter::ell;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(166);
    let z0 = BASE;
    let mut parts: Vec<Manifold> = Vec::new();
    let ruts: Vec<Manifold> = if cfg.fdm {
        Vec::new()
    } else {
        [-3.5, 3.5].iter().map(|&x| ell(cfg, v(x, 0.0, BASE), v(1.0, 10.0, 0.4), 20)).collect()
    };
    parts.extend(strip(cfg, -37.6, 37.6, -11.7, 11.7, &mut rng, &ruts));

    // palisade wall either side
    let posts = |point: bool| Run { point, rails: false, ..Run::default() };
    parts.extend(wall_run(cfg, 'x', -36.0, -22.0, 0.0, z0 - 0.2, 30.2, &mut rng, Run::default()));
    parts.extend(wall_run(cfg, 'x', 22.0, 36.0, 0.0, z0 - 0.2, 30.2, &mut rng, Run::default()));

    for s in [-1.0, 1.0] {
        let (xa, xb) = if s > 0.0 { (10.0, 22.0) } else { (-22.0, -10.0) };
        let xc = (xa + xb) / 2.0;
        // corner posts (stop in the deck sockets) and cladding
        for px in [xa, xb] {
            for py in [-6.0, 6.0] {
                parts.push(log(cfg, px, py, z0 - 0.2, 37.2, 2.0, &mut rng, Log { point: false, vary: false, ..Log::default() }));
            }
        }
        for py in [-6.0, 6.0] {
            parts.extend(wall_run(cfg, 'x', xa, xb, py, z0 - 0.2, 36.2, &mut rng, posts(false)));
        }
        let xe = if s > 0.0 { xb } else { xa };
        parts.extend(wall_run(cfg, 'y', -6.0, 6.0, xe, z0 - 0.2, 36.2, &mut rng, posts(false)));

        // ladder on the inner face
        let rr = cfg.r_haft(0.6);
        let zt = BASE + 36.0;
        let yl = |z: f64| 7.2 + 1.8 * (z - BASE) / 36.0;
        let xs = [xc - 2.2, xc + 2.2];
        for x in xs {
            parts.push(rod(v(x, 7.2, BASE - 0.2), v(x, 9.0, zt), rr, cfg.seg(24)));
        }
        for z in arange(BASE + 3.0, zt, 3.0) {
            parts.push(rod(v(xs[0], yl(z), z), v(xs[1], yl(z), z), cfg.r_haft(0.5), cfg.seg(24)));
        }
    }

    // lintel logs between the gate-side posts
    for py in [-6.0, 6.0] {
        parts.push(rod(v(-10.0, py, BASE + 35.4), v(10.0, py, BASE + 35.4), 1.4, cfg.seg(24)));
    }

    // double gate: west leaf closed, east leaf swung 80 degrees into the village
    parts.push(leaf(cfg, -10.0, 0.0));
    parts.push(
        leaf(cfg, 0.0, 10.0)
            .translate(-10.0, 0.0, 0.0)
            .rotate(0.0, 0.0, -80.0)
            .translate(10.0, 0.0, 0.0),
    );

    // detail pass: horned skull on the front lintel, torches beside the gate, drop bar and staples
    parts.push(skull(cfg, 0.0, -7.2, BASE + 34.0));
    parts.push(torch(cfg, -12.6, -7.7, BASE + 20.0));
    parts.push(torch(cfg, 12.6, -7.7, BASE + 20.0));
    parts.push(drop_bar(cfg));
    let gate = union(&parts);
    let walk_w = walk(cfg, -22.0, -10.0, &mut rng);
    let walk_e = walk(cfg, 10.0, 22.0, &mut rng);

    let mut pieces = vec![("gate", gate), ("walk_w", walk_w), ("walk_e", walk_e)];
    make_room(&mut pieces, "walk_w", "gate", 60.0, 80.0);
    make_room(&mut pieces, "walk_e", "gate", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}
