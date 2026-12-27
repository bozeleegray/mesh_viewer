//! Joints between tiles, from `village/vkit_join.py`.
use crate::kits::village::{bx, cyl, hull, union};
use crate::{Cfg, Manifold};

/// Fit clearance per side for kit joints: 0.3 mm resin, 0.4 mm FDM.
pub fn join_clear(cfg: &Cfg) -> f64 {
    cfg.pick(0.3, 0.4)
}

/// Place a solid built for an end at the origin facing +X onto `end` = (x, y, ang).
pub fn join_at(m: &Manifold, end: [f64; 3]) -> Manifold {
    let [x, y, ang] = end;
    m.rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Cutter for a half dog-bone socket in a top face at height z_top, at `end`, running inward from
/// the end face. Two abutting ends with sockets take one `dogbone_clip`.
pub fn dogbone_socket(cfg: &Cfg, end: [f64; 3], z_top: f64, depth: f64, bar: f64, r: f64, reach: f64) -> Manifold {
    let c = join_clear(cfg);
    let bw = bar / 2.0 + c;
    let m = union(&[
        bx(-reach, 1.0, -bw, bw, z_top - depth, z_top + 1.0),
        cyl(-reach, 0.0, z_top - depth, r + c, depth + 1.0, cfg.seg(32)),
    ]);
    join_at(&m, end)
}

/// Separate dog-bone clip lying flat with its bottom at z, centerd at (x, y), long axis at ang
/// degrees. It sits 0.2 mm below the top of the sockets and has a 0.3 mm top-edge chamfer.
pub fn dogbone_clip(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, depth: f64, bar: f64, r: f64, reach: f64) -> Manifold {
    let t = depth - 0.2;
    let bw = bar / 2.0;
    // fine ends: the clip is a printed piece and needs the building triangle floor
    let seg = cfg.seg(192);
    let c = 0.3;
    let ends = [-reach, reach]
        .into_iter()
        .map(|xx| hull(&[cyl(xx, 0.0, z, r, t - c, seg), cyl(xx, 0.0, z + t - c, r - c, c, seg)]))
        .collect::<Vec<_>>();
    let clip = union(&[ends, vec![bx(-reach, reach, -bw, bw, z, z + t)]].concat());
    if ang != 0.0 {
        clip.rotate(0.0, 0.0, ang).translate(x, y, 0.0)
    } else {
        clip.translate(x, y, 0.0)
    }
}
