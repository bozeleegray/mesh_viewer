//! Felt-Making Yard (#180, 2x2): fleece laid out on a reed mat with two beating sticks and a sprinkling jug; a felt
//! roll lashed round its pole, drag ropes run out to a toggle bar; a cauldron of dye over a fire with a felt half lifted
//! out, two cold dye pots; a stack of finished felts with a cloud scroll; a patterned felt drying on a frame. One piece.
use crate::geom::v;
use crate::kits::steppe::{drying_frame, dye_fire, dye_pot, felt_roll, felt_stack, fleece, grass_plate, reed_mat, wool_basket, GP};
use crate::kits::village::{bx, clip, jar, rod, sphere, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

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
    let base = clip(&plate.union(&work), hp, hp);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}
