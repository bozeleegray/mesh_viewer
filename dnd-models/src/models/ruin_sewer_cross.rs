//! ruin_sewer_cross
use crate::geom::{V3, v};
use crate::kits::infernal::bone;
use crate::kits::ruin::{gap, grid_ends, tuft};
use crate::kits::sewer::{H, HW, L, PIER, WALK, brick_wall, bricks, ground, pier, rat, sockets, spill};
use crate::kits::underdark::filled;
use crate::kits::village::{bx, diff, rod, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2261;
    let mut rng = Rng::new(seed);
    let ends = grid_ends("cross", L).into_iter().map(V3).collect::<Vec<_>>();
    // the front right pier has fallen: a lump of its brickwork lies on the walkway
    let mut m = vec![
        ground(cfg, &ends, &mut rng, None, H),
        pier(cfg, -1.0, 1.0, &[[-1.0, 34.0], [1.0, 32.0]], &mut rng),
        pier(cfg, 1.0, 1.0, &[[-1.0, 24.0], [1.0, 28.0]], &mut rng),
        pier(cfg, -1.0, -1.0, &[[-1.0, 18.0], [1.0, 14.0]], &mut rng),
        pier(cfg, 1.0, -1.0, &[[-1.0, 12.0], [1.0, 12.0]], &mut rng),
        planks(cfg, -15.6, 0.0, 4.0, &mut rng, 3, 3.6, 19.0, WALK),
        brick_wall(cfg, PIER, None, &mut rng, PIER, Some(8.0), 0.05)
            .translate(0.0, -PIER / 2.0, 0.0)
            .rotate(90.0, 0.0, 0.0)
            .translate(0.0, 4.0, PIER / 2.0)
            .rotate(6.0, 0.0, 38.0)
            .translate(14.6, -14.2, WALK - 0.5),
        bricks(cfg, &[[9.8, -18.0], [17.8, -10.6], [-10.4, 10.2], [-10.4, -17.2], [9.6, -9.8]], &mut rng, WALK),
        spill(cfg, -15.4, 15.2, 4.6, 4.6, 2.0, &mut rng, 7, H),
        rat(cfg, -13.2, -13.4, WALK, 25.0, 1.0),
        rat(cfg, -15.4, 1.5, WALK + 1.35, 75.0, 0.95),
        rat(cfg, 14.4, -14.2, WALK + 4.7, 215.0, 1.0),
        bone(cfg, v(-18.6, -11.2, WALK + 0.25), v(-15.4, -9.9, WALK + 0.25), 0.6),
        tuft(cfg, 19.4, 23.6, WALK, &mut rng, 2.4, None),
        tuft(cfg, -18.4, -18.8, WALK, &mut rng, 2.4, None),
    ];
    // iron mooring rings on the two high piers
    for [sx, y] in [[-1.0, H - PIER], [1.0, H - PIER]] {
        let x = sx * (H - PIER / 2.0);
        let r = cfg.pick(0.5, 0.65);
        let ring = torus(1.7, r, 12, 32).rotate(90.0, 0.0, 0.0);
        m.extend([ring.translate(x, y - 0.35, 18.0), rod(v(x, y + 0.6, 19.7), v(x, y - 0.7, 19.7), 0.75, 12)]);
    }
    filled(vec![("tile", &union(&m) - &sockets(cfg, &ends))])
}

/// Plank crossing: n boards along y over the channel, on two battens' worth of overlap at each kerb.
fn planks(cfg: &Cfg, x: f64, y: f64, ang: f64, rng: &mut Rng, n: i64, w: f64, ln: f64, z: f64) -> Manifold {
    let (mut out, th) = (Vec::new(), cfg.pick(1.2, 1.5));
    let g = gap(cfg);
    for k in 0..n {
        let u = (k as f64 - (n - 1) as f64 / 2.0) * (w - 0.1);
        let l2 = ln * rng.uniform(0.46, 0.52);
        let b = bx(u - w / 2.0 + g / 2.0, u + w / 2.0 - g / 2.0, -l2, l2, 0.0, th - rng.uniform(0.0, 0.15));
        let gr = if cfg.fdm { [Vec::new()[0], Vec::new()[1]] } else { [-0.7, 0.6] }
            .into_iter()
            .map(|o| bx(u + o - 0.15, u + o + 0.15, -l2 - 1.0, l2 + 1.0, th - 0.4, th + 1.0))
            .collect::<Vec<_>>();
        out.push(diff(&b, &gr));
    }
    let hb = HW + 1.5;
    out.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| bx(-n as f64 * w / 2.0 + 0.3, n as f64 * w / 2.0 - 0.3, s * hb - 0.9, s * hb + 0.9, 0.2, th + 0.8)),
    );
    union(&out).rotate(0.0, 0.0, ang).translate(x, y, z - 0.05)
}
