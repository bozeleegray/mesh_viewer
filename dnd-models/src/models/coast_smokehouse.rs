//! Fish smokehouse, 2x1. Whitewashed rubble walls with a door and no windows. Inside: a smolder
//! trench of oak chips on the floor and two tiers of tenter rods across the room, each hung with split
//! fish. Outside on the west end: a stacked log pile and a chopping block with an axe. Two pieces:
//! smokehouse and a removable 45-degree slate gable roof with two louvered smoke vents on the ridge.
use crate::kits::coast::{SH, chopping_block, hanging_fish, log_pile, ridge_louver, rubble_walls, shingle_plate};
use crate::kits::village::{FLOOR, G, Opening, T, arange, bx, cyl_y, sphere, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(261);
    let (w, d, hw) = (34.0, 20.0, 36.0);
    let cx = 6.0;
    let faces = [
        ("front", vec![Opening { kind: "door", u: -9.0, z0: FLOOR, w: 11.0, h: 31.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: 8.0, z0: 26.0, w: 5.0, h: 4.0, shutters: false, ..Opening::default() }]),
    ];
    let body = rubble_walls(cfg, w, d, hw, &faces, &mut rng, T, FLOOR);
    let iy = d / 2.0 - T;
    let f = FLOOR;
    let mut parts = vec![body];
    // smolder trench: low stone curb filled with chips and glowing lumps
    parts.push(&bx(-2.0, 13.0, -2.6, 2.6, f - 0.1, f + 1.6) - &bx(-1.0, 12.0, -1.6, 1.6, f + 0.8, f + 3.0));
    for _ in 0..cfg.choose(10, 6) {
        parts.push(sphere(1.0, cfg.seg(12)).scale(rng.uniform(0.8, 1.2), 0.8, 0.5).translate(
            rng.uniform(-0.2, 11.2),
            rng.uniform(-0.6, 0.6),
            f + 0.9,
        ));
    }
    // tenter rods across the room (along Y) at two heights, each hung with split fish
    let rr = cfg.pick(0.7, 0.8);
    for zr in [30.0, 21.0] {
        for xr in [-4.0, 3.0, 10.0, 15.5] {
            parts.push(cyl_y(xr, zr, rr, -iy - 0.6, iy + 0.6, cfg.seg(16)));
            for yf in arange(-iy + 1.6, iy - 1.0, 2.6) {
                parts.push(hanging_fish(cfg, xr, yf, zr + rr * 0.3, 5.4));
            }
        }
    }
    let house = union(&parts).translate(cx, 0.0, 0.0);
    // log pile against the west end and a chopping block
    let pile = log_pile(cfg, -23.5, -12.2, -9.0, 7.0, SH, 5, &mut rng);
    let block = chopping_block(cfg, -19.0, -9.8, SH);
    let yard = union(&[pile, block]);
    let keep =
        union(&[bx(cx - w / 2.0 - 1.0, cx + w / 2.0 + 1.0, -20.0, 20.0, -1.0, 80.0), bx(-24.5, -11.5, -12.5, 8.0, -1.0, 50.0)]);
    let plate = shingle_plate(cfg, 1.0 * G - 0.2, 0.5 * G - 0.2, &mut rng, &keep, Some(30));
    let (roof, info) =
        gable_roof(cfg, w, d, hw, &mut Rng::new(261 + 1), 45.0, "slate", 2.4, 2.0, T, "stone", None, None, 3.0, None);
    let r_top = info.ridge_top;
    let vents = [-8.0, 8.0].into_iter().map(|xv| ridge_louver(xv, r_top, 8.0)).collect::<Vec<_>>();
    let roof = union(&[vec![roof.clone()], vents].concat());
    Ok(Built {
        pieces: vec![("smokehouse", union(&[plate, house, yard])), ("roof", roof.translate(cx, 0.0, 0.0))],
        info: Vec::new(),
    })
}
