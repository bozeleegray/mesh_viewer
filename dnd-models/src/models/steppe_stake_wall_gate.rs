//! Steppe Nomad Camp (#162), batch 7: Stake Wall (#187), the gate, 2x1. Two posts with tasselled spear heads carry a
//! lintel with a painted board and a horse skull; the way through is 26 mm wide and 33 mm high. Both leaves, pole frames
//! with a hide laced over them, stand open against the ends of the bank. `barrier`, a log with crossed stakes, stands in
//! the way and lifts out. Pieces: gate, barrier.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::geom::v;
use crate::kits::steppe::{Frame, GP, cloud_scroll, eagle_relief, frame, hoof_print};
use crate::kits::steppe_camp::{defense_lashing, horse_skull, pole_head};
use crate::kits::steppe_stakes::{
    PITCH, RAILS, STAKE_JOINT_Y, STEP_Z, bank, bank_logs, hide, hide_top, low_stakes, outside, pointed, rail, sod, stake_sockets,
    stakes, step_prints,
};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl, cyl_x, diff, prism, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Gate posts: distance from the middle, line and radius.
const POST: [f64; 3] = [14.7, -2.0, 1.6];
/// Inner end of the two banks.
const BANK_X: f64 = 15.4;
/// Axis of the lintel.
const LINTEL_Z: f64 = 36.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1872);
    let [px, py, pr] = POST;
    let sg = cfg.seg(24);
    // the road through the gate
    let road = [[-12.6, 0.0], [12.6, 0.0], [12.6, 1.4], [12.0, GP], [-12.0, GP], [-12.6, 1.4]];
    let mut parts = vec![prism(&road, -G, G)];
    for s in [-1.0, 1.0] {
        let (x0, x1) = if s < 0.0 { (-G, -BANK_X) } else { (BANK_X, G) };
        let xs = [s * (G - 0.5 * PITCH), s * (G - 1.5 * PITCH)];
        parts.extend([bank(x0, x1), bank_logs(cfg, x0, x1, &[s * 20.4]), stakes(cfg, &xs, &mut rng)]);
        parts.push(low_stakes(cfg, &[s * 21.2], &mut rng));
        parts.extend(RAILS.map(|h| if s < 0.0 { rail(cfg, h, -G, -px) } else { rail(cfg, h, px, G) }));
        // the cut end of the bank, held by short logs
        parts.extend([-7.0, -4.9, 1.0, 3.1, 5.2, 7.3, 9.4].map(|y| cyl(s * 15.8, y, GP - 0.5, 1.05, STEP_Z - GP + 0.3, sg)));
        // post, its thin head and the tassel
        parts.extend([
            cyl(s * px, py, GP - 0.5, pr, LINTEL_Z + 3.0 - GP + 0.5, sg),
            cyl(s * px, py, LINTEL_Z + 2.5, 1.1, 8.0, sg),
            pole_head(cfg, s * px, py, LINTEL_Z + 10.4, &mut rng),
            defense_lashing(cfg, v(s * px, py, LINTEL_Z - 2.6), v(0.0, 0.0, 1.0), pr - 0.1, 3),
            leaf(cfg).scale(s, 1.0, 1.0).translate(s * 13.95, 0.0, 0.0),
        ]);
        let f = outside(s * 20.4, 18.8);
        let raised = Frame { o: f.o + f.n * hide_top(cfg), ..f };
        parts.extend([hide(cfg, &f, 7.4, 12.0), cloud_scroll(cfg, &raised, 4.6, None)]);
        parts.push(sod(cfg, &[[s * 23.4, -9.6], [s * 17.6, -10.0], [s * 19.2, -8.4]], &mut rng));
    }
    // lintel, the board on it and the skull
    parts.push(cyl_x(py, LINTEL_Z, 1.4, -17.4, 17.4, sg));
    for s in [-1.0, 1.0] {
        parts.push(defense_lashing(cfg, v(s * 12.4, py, LINTEL_Z), v(1.0, 0.0, 0.0), 1.3, 3));
    }
    let (y0, y1) = (py - 0.8, py + 0.8);
    parts.push(bx(-9.6, 9.6, y0, y1, LINTEL_Z, LINTEL_Z + 6.8));
    let bar = cfg.pick(0.7, 1.1);
    for (a, b) in [(y0 - 0.4, y0 + 0.2), (y1 - 0.2, y1 + 0.4)] {
        parts.push(diff(
            &bx(-9.6, 9.6, a, b, LINTEL_Z + 1.0, LINTEL_Z + 6.8),
            &[bx(-9.6 + bar, 9.6 - bar, a - 1.0, b + 1.0, LINTEL_Z, LINTEL_Z + 6.8 - bar)],
        ));
    }
    let up = v(0.0, 0.0, 1.0);
    for x in [-6.0, 6.0] {
        parts.push(cloud_scroll(cfg, &frame(v(x, y0, LINTEL_Z + 3.7), v(1.0, 0.0, 0.0), up), 4.6, None));
    }
    parts.push(eagle_relief(cfg, &frame(v(0.0, y1, LINTEL_Z + 3.7), v(-1.0, 0.0, 0.0), up), 6.4, None));
    parts.push(horse_skull(cfg, 0.0, y0 + 0.4, LINTEL_Z + 4.4, 7.0, -90.0, 62.0));
    let m = &union(&parts) ^ &bx(-G, G, -G / 2.0, G / 2.0, 0.0, 99.0);
    // two trails of hoof prints through the gate, and prints on the banks
    let mut cuts: Vec<Manifold> = (0..6)
        .flat_map(|i| {
            let y = -9.0 + 3.6 * i as f64;
            [hoof_print(-4.4 + 1.3 * (i % 2) as f64, y, 4.0, 0.35), hoof_print(4.6 - 1.3 * (i % 2) as f64, y - 1.2, 184.0, 0.35)]
        })
        .collect();
    cuts.push(step_prints(&[[-20.0, 0.6, 80.0], [21.0, 8.4, 95.0], [18.6, 1.2, 10.0]]));
    cuts.push(stake_sockets(cfg, &[[G, STAKE_JOINT_Y, 0.0], [-G, STAKE_JOINT_Y, 180.0]]));
    filled(vec![("gate", diff(&m, &cuts)), ("barrier", barrier(cfg))])
}

/// Open leaf in the plane x = 0, from the hinge at y = 0.3 to the back; -X is the side of the way through (left leaf: +X).
fn leaf(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let (ya, yb, z0, z1) = (0.3, 11.0, GP + 0.6, 30.0);
    let mut out = vec![rod(v(0.0, ya, z0), v(0.0, ya, z1), 0.85, s), rod(v(0.0, yb, z0), v(0.0, yb, z1), 0.85, s)];
    out.extend([4.4, 10.6, 20.4, 28.4].map(|z| rod(v(0.0, ya, z), v(0.0, yb, z), 0.75, s)));
    out.push(rod(v(0.0, ya, 4.4), v(0.0, yb, 10.6), 0.7, s));
    for (y, z) in [(ya, 10.6), (yb, 10.6), (ya, 28.4), (yb, 28.4)] {
        out.push(defense_lashing(cfg, v(0.0, y, z), v(0.0, 0.0, 1.0), 0.8, 2));
    }
    // hide laced into the frame, with an eagle toward the way through
    let t = cfg.pick(0.6, 0.75);
    out.push(bx(-t, t, ya, yb, 11.4, 27.6));
    let f = frame(v(-t, (ya + yb) / 2.0, 19.6), v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0));
    out.push(eagle_relief(cfg, &f, 7.4, None));
    // rope hinges round the gate post
    for z in [7.6, 24.4] {
        out.push(defense_lashing(cfg, v(POST[0] - 13.95, POST[1], z), v(0.0, 0.0, 1.0), POST[2] - 0.1, 3));
        out.push(rod(v(0.3, -1.4, z), v(0.0, ya, z), 0.75, s));
    }
    union(&out)
}

/// Log with four pairs of crossed stakes, standing on the road.
fn barrier(cfg: &Cfg) -> Manifold {
    let (yc, zc, r) = (3.4, GP + 8.6, 1.25);
    let mut out = vec![cyl_x(yc, zc, r, -11.8, 11.8, cfg.seg(24))];
    for (i, x) in [-8.7, -2.9, 2.9, 8.7].into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            let d = v(0.0, s * 0.6, 0.8);
            let c = v(x + s * 0.5, yc, zc);
            out.push(pointed(cfg, c - d * 12.0, c + d * if i % 2 == 0 { 11.4 } else { 10.2 }, 0.95));
        }
        out.push(defense_lashing(cfg, v(x - 2.0, yc, zc), v(1.0, 0.0, 0.0), r - 0.1, 2));
    }
    &union(&out) ^ &bx(-G, G, -G, G, GP + 0.01, 99.0)
}
