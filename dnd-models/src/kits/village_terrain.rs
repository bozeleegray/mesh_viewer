//! Rock faces, moss and raked ground, from `village/vkit_terrain.py`.
use crate::kits::village::{bx, cyl, diff, union};
use crate::{Cfg, Manifold};

/// (groove width, pitch, depth) of rake lines for the current print target.
pub fn rake_spec(cfg: &Cfg) -> [f64; 3] {
    cfg.choose([0.4, 1.1, 0.3], [0.8, 2.6, 0.3])
}

/// Grooves of raked gravel in a surface at height z: straight lines along X from x0 to x1 at the heights
/// ys, broken round the keep discs [(x, y, r)], with `rings` rings raked round each disc. clear: solids the
/// straight lines also stop at. Returns solids to subtract.
pub fn rake_cuts(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    ys: &[f64],
    z: f64,
    keep: &[[f64; 3]],
    clear: &[Manifold],
    rings: i64,
) -> Vec<Manifold> {
    let [gw, pitch, dep] = rake_spec(cfg);
    let lines = ys.iter().copied().map(|y| bx(x0, x1, y - gw / 2.0, y + gw / 2.0, z - dep, z + 0.1)).collect::<Vec<_>>();
    let stops = [
        keep.iter().copied().map(|[x, y, r]| cyl(x, y, z - 1.0, r + pitch * (rings as f64 - 0.4), 2.0, 40)).collect::<Vec<_>>(),
        clear.to_vec(),
    ]
    .concat();
    let mut cuts = vec![diff(&union(&lines), &stops)];
    for [x, y, r] in keep.iter().copied() {
        for k in 0..rings {
            let rr = r + 0.6 + k as f64 * pitch;
            cuts.push(
                &cyl(x, y, z - dep, rr + gw / 2.0, dep + 0.2, 40) - &cyl(x, y, z - dep - 0.1, rr - gw / 2.0, dep + 0.4, 40),
            );
        }
    }
    cuts
}
