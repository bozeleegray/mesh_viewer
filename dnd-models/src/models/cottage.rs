//! `cottage` (2x2): timber-framed house with a thatched gable roof that lifts off, a stone chimney, flower troughs under
//! the windows, and a furnished room.
use crate::kits::capital::{bed, chest, hearth, houses_jar, shelf, stool, table};
use crate::kits::village::{FLOOR, T, bx, cone, cyl, union};
use crate::kits::village_base::{door, wide, win};
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Fireplace on the back wall between the windows, a bed in the back-left corner with a chest at
/// its foot, a table with two stools, a shelf of jars on the front wall, a water barrel by the door.
fn cottage_interior(cfg: &Cfg, w: f64, d: f64) -> Vec<Manifold> {
    // local: avoids an import cycle
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let z = FLOOR;
    let mut parts = vec![
        hearth(cfg, 0.0, iy, z, -1.0),
        bed(-ix, -ix + 8.0, 5.0, iy, z),
        chest(cfg, -ix + 0.6, -ix + 7.4, 1.0, 4.4, z, 3.4),
    ];
    parts.extend([table(cfg, -8.0, -9.0, z, 8.0, 5.0, 6.5), stool(cfg, -8.0, -14.0, z, 4.5), stool(cfg, -8.0, -4.0, z, 4.5)]);
    parts.push(shelf(-ix + 1.0, -5.0, -iy, z + 16.0, 2.0, -1.0));
    parts.extend(
        [-16.0, -12.6, -9.2, -6.6].into_iter().map(|x| houses_jar(cfg, x, -iy + 1.1, z + 17.0, 0.9, 2.2)).collect::<Vec<_>>(),
    );
    let rb = 2.0;
    let keg = cone(ix - 2.6, -iy + 2.8, z - 0.1, rb * 0.9, rb, 2.6, cfg.seg(24));
    let keg = union(&[keg.clone(), cone(ix - 2.6, -iy + 2.8, z + 2.49, rb, rb * 0.9, 2.6, cfg.seg(24))]);
    let keg = &keg - &cyl(ix - 2.6, -iy + 2.8, z + 4.5, rb * 0.9 - cfg.pick(0.6, 0.9), 1.0, cfg.seg(24));
    parts.push(keg);
    parts
}

/// Flower troughs under the sills of the back and right windows, each with a row of blossom
/// knobs (the cottage's bare walls were the plainest part of the set). The troughs overlap the
/// wall by 0.6 mm so they fuse to it, and stay inside the 50.8 mm footprint.
fn cottage_flowers(cfg: &Cfg, w: f64) -> Vec<Manifold> {
    let h = w / 2.0;
    let mut parts = Vec::new();
    // back wall: troughs under the two back windows
    for x in [-10.0, 10.0] {
        parts.push(bx(x - 5.0, x + 5.0, h - 0.6, h + 2.0, 12.4, 14.0 - 0.2));
        parts
            .extend([-3.2, 0.0, 3.2].into_iter().map(|dx| cyl(x + dx, h + 1.0, 13.8, 0.9, 1.4, cfg.seg(12))).collect::<Vec<_>>());
    }
    // right wall: one trough under the side window (u = 0, centered on y = 0)
    parts.push(bx(h - 0.6, h + 2.0, -5.0, 5.0, 12.4, 14.0 - 0.2));
    parts.extend([-3.2, 0.0, 3.2].into_iter().map(|dy| cyl(h + 1.0, dy, 13.8, 0.9, 1.4, cfg.seg(12))).collect::<Vec<_>>());
    parts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1);
    let d = wide(2.0);
    let w = wide(2.0);
    let hw = 36.0;
    let faces = [
        ("front", vec![door(6.0, 15.0, 31.0, "left", "door")]),
        ("right", vec![win(0.0, 14.0, 9.0, 11.0, "window", true)]),
        ("left", vec![win(0.0, 14.0, 9.0, 11.0, "window", true)]),
        ("back", vec![win(-10.0, 14.0, 8.0, 11.0, "window", true), win(10.0, 14.0, 8.0, 11.0, "window", true)]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "timber", &mut rng, 6.0, 0.0, T, FLOOR);
    let body = &body - &floorboards(w, d, FLOOR, T, 3.0);
    let body = union(&[vec![body.clone()], cottage_interior(cfg, w, d), cottage_flowers(cfg, w)].concat());
    let (roof, _) =
        gable_roof(cfg, w, d, hw, &mut rng, 50.0, "thatch", 2.6, 2.0, T, "timber", None, Some([12.0, 7.0, 6.0]), 3.0, None);
    Ok(Built { pieces: vec![("walls", body), ("roof", roof)], info: Vec::new() })
}
