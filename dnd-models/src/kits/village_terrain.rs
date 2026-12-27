//! Rock faces, moss and raked ground, from `village/vkit_terrain.py`.
use crate::geom::{rot, v, M3, V3};
use crate::kits::village::{bx, cyl, diff, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Op};
use crate::{Cfg, Manifold};
use std::sync::Arc;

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

/// Stratified rock displacement for `Displace` (use amplitude 2.1), biased outward so the rock only bulges
/// past its core and walls behind it keep their thickness: long horizontal beds, broad bulges, ridged cracks
/// and fine grain.
pub fn crag(seed: i64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let (n1, n2, n3, n4) = (
        Arc::new(Noise3::new(3.2, seed as u64)),
        Arc::new(Noise3::new(4.5, (seed + 1) as u64)),
        Arc::new(Noise3::new(0.9, (seed + 2) as u64)),
        Arc::new(Noise3::new(9.0, (seed + 3) as u64)),
    );
    let f = move |p: V3| {
        let [x, y, z] = p.0;
        let beds = -0.95 * (n1.at(v(x * 0.3, y * 0.3, z * 1.2)) + 1.0) / 2.0;
        let bulge = -0.95 * (n4.at(v(x, y, z * 0.7)) + 1.0) / 2.0;
        let cracks = 0.5 * n2.at(v(x, y * 0.6, z * 0.5)).abs();
        let grain = 0.14 * n3.at(p);
        beds + bulge + cracks + grain
    };
    f
}

/// SDF operations for a vertical rock face: a displaced block |x| <= hx from y_face (looking to -Y) to
/// y_back, h tall, with `crests` crags breaking the skyline, set back so they never overhang the face.
/// noise: crag(seed). crest_y: (min, max) of the crag centers. Clip the result to the footprint.
pub fn rock_face_ops(
    hx: f64,
    y_face: f64,
    y_back: f64,
    h: f64,
    noise: impl Fn(V3) -> f64 + Clone + Send + Sync + 'static,
    rng: &mut Rng,
    crests: i64,
    crest_y: [f64; 2],
) -> Vec<Op> {
    let a = 2.1;
    let [cy0, cy1] = crest_y;
    let mut ops = vec![add(
        Displace(
            Cuboid(v(0.0, (y_face + y_back) / 2.0, h / 2.0), v(hx, (y_back - y_face) / 2.0, h / 2.0), 2.0, M3::ID),
            noise.clone(),
            a,
        ),
        1.5,
    )];
    for k in 0..crests {
        let x = 10.0 * (k as f64 - (crests as f64 - 1.0) / 2.0) + rng.uniform(-2.0, 2.0);
        ops.push(add(
            Displace(
                Ellipsoid(
                    v(x, rng.uniform(cy0, cy1), h - 1.0),
                    v(rng.uniform(5.0, 6.5), 4.0, rng.uniform(4.5, 7.5)),
                    rot(rng.uniform(-12.0, 12.0), rng.uniform(-10.0, 10.0), 0.0),
                ),
                noise.clone(),
                a,
            ),
            2.0,
        ));
    }
    ops
}
