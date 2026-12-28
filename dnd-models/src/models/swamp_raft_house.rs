//! Floating Raft House (2x2): a wattle cabin on a raft of nine lashed logs floating in a water
//! base. Two cross logs bind the raft at the bow and stern with rope lashings; a split-plank deck
//! covers the middle. At the stern a steering oar rests in a forked crutch post, its blade in the
//! water; a punting pole lies along the deck on two pegs. A mooring stake stands in the water with
//! a rope to the bow. The open front deck holds a sand-box cook fire with a pot, a barrel, a crate
//! and a rope coil. The cabin has a doorway with a rolled reed mat, barred windows and, inside, a
//! small hearth, a sleeping mat, a jar and a sack. The reed-thatch roof lifts off. Pieces: base
//! (water plate, raft and cabin in one print), roof.
use crate::geom::v;
use crate::kits::swamp::{
    WATER, barrel, coil, crate_box, hearth, jar, lily_pad, reed_mat, reeds, ridge_bands, sack, water_plate, wattle_house,
};
use crate::kits::village::{G, T, arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, make_room, rod, sphere, union};
use crate::kits::village_props::{stilts_lashing, walks_rope};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 307;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (G - 0.05, G - 0.05);
    let plate = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    // raft: nine logs along X
    // raft centre x
    let rcx = 2.5;
    let r_l = 38.0;
    let lr = 2.1;
    // log axis height
    let zl = WATER + 0.6;
    let log_top = zl + lr;
    let ys = (0..9).map(|k| (-4 + k) as f64 * (2.0 * lr - 0.15)).collect::<Vec<_>>();
    let mut logs = Vec::new();
    for y in ys.iter().copied() {
        let (e0, e1) = (rng.uniform(-1.2, 1.2), rng.uniform(-1.2, 1.2));
        logs.push(raft_log(cfg, rcx - r_l / 2.0 + e0, rcx + r_l / 2.0 + e1, y, zl, lr * rng.uniform(0.93, 1.03), &mut rng));
    }
    let (y_lo, y_hi) = (ys[0] - lr, ys[ys.len() - 1] + lr);
    // cross logs at bow (+X) and stern (-X), lashed to each log
    let cr = 1.5;
    let zc = log_top + cr - 0.6;
    let xs_c = [rcx - r_l / 2.0 + 2.6, rcx + r_l / 2.0 - 2.6];
    let mut cross = Vec::new();
    for xc in xs_c {
        cross.push(cyl_y(xc, zc, cr, y_lo + 0.6, y_hi - 0.6, cfg.seg(20)));
        for y in ys.iter().copied().step_by(2) {
            cross.push(cyl_y(xc, zc, cr + 0.45, y - 0.45, y + 0.45, cfg.seg(20)));
        }
    }
    // split-plank deck between the cross logs
    let (dx0, dx1) = (xs_c[0] + cr + 0.4, xs_c[1] - cr - 0.4);
    let (dy0, dy1) = (y_lo + 1.2, y_hi - 1.2);
    // deck top
    let z_d = log_top + 0.7;
    let mut deck = bx(dx0, dx1, dy0, dy1, log_top - 1.6, z_d);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &[
                arange(dy0 + 2.8, dy1 - 0.5, 2.8)
                    .into_iter()
                    .map(|y| bx(dx0 - 1.0, dx1 + 1.0, y - 0.17, y + 0.17, z_d - 0.3, z_d + 1.0))
                    .collect::<Vec<_>>(),
                {
                    let mut list = Vec::new();
                    for y0 in arange(dy0 + 0.17, dy1 - 0.5, 2.8) {
                        for x in [rng.uniform(dx0 + 6.0, dx1 - 6.0)] {
                            list.push(bx(x - 0.17, x + 0.17, y0, y0 + 2.8 - 0.34, z_d - 0.3, z_d + 1.0));
                        }
                    }
                    list
                },
            ]
            .concat(),
        );
    }
    // cabin
    let (w, d) = (22.0, 18.0);
    // cabin centre: x -2.5 .. 19.5, y -3 .. 15
    let (ccx, ccy) = (rcx + 6.0, 6.0);
    let hw = 37.0;
    let door = [-3.0, 12.0, 30.0];
    let windows = vec![("left", 0.0, 14.0, 7.0, 7.0), ("right", 0.0, 14.0, 7.0, 7.0), ("back", 4.0, 14.0, 7.0, 7.0)];
    let walls = wattle_house(cfg, w, d, hw, &mut rng, door, &windows, None, 1.9, true);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let inner = vec![
        hearth(cfg, ix - 4.0, iy - 4.0, 2.8, 8, true),
        reed_mat(cfg, -ix + 0.2, -ix + 6.0, -iy + 4.0, iy - 0.2),
        sphere(1.0, cfg.seg(24)).scale(2.2, 1.6, 1.0).translate(-ix + 3.1, iy - 2.2, 0.9),
        jar(cfg, ix - 2.0, -iy + 2.2, -0.1, 1.6, 4.5),
        sack(cfg, ix - 5.6, -iy + 2.4, -0.1, 1.7),
    ];
    let cabin = union(&[vec![walls], inner].concat()).translate(ccx, ccy, z_d);
    // stern: steering oar in a forked crutch post, blade in the water
    let (xs, ys_) = (xs_c[0], 0.0);
    // oar rests here
    let b = v(xs, ys_, zc + 8.5);
    // blade tip
    let c = v(-23.0, -1.8, WATER + 0.8);
    // handle end
    let h = b + (b - c) * 0.55;
    let orr = cfg.r_haft(0.6);
    let mut oar = vec![rod(c, h, orr, cfg.seg(24)), at(&sphere(orr * 1.3, cfg.seg(16)), h)];
    let u = (b - c) / (b - c).len();
    let el = u[2].asin().to_degrees();
    let yaw = u[1].atan2(u[0]).to_degrees();
    let bt = cfg.pick(0.8, 1.2);
    let blade = at(&bx(0.0, 7.0, -bt / 2.0, bt / 2.0, -1.7, 1.7).rotate(0.0, -el, yaw), c);
    oar.push(blade);
    let post_r = cfg.r_haft(0.9);
    oar.push(cyl(xs, ys_, zc, post_r, b[2] - orr - zc + 0.3, cfg.seg(20)));
    for s in [-1.0, 1.0] {
        oar.push(cyl(xs, ys_ + s * (orr + 0.55), b[2] - orr - 0.4, cfg.pick(0.5, 0.55), orr * 2.0 + 1.6, cfg.seg(12)));
    }
    oar.push(stilts_lashing(cfg, xs, ys_, zc + 2.5, post_r, 2));
    // punting pole lying along the deck on two pegs (south edge)
    let py = dy0 + 1.6;
    let pz = z_d + 0.8;
    let mut pole = vec![rod(v(dx0 + 0.5, py, pz), v(dx1 - 0.5, py + 0.4, pz), cfg.r_haft(0.6), cfg.seg(24))];
    for x in [dx0 + 4.0, dx1 - 6.0] {
        pole.push(bx(x - 0.6, x + 0.6, py - 1.6, py - 0.4, z_d - 0.1, z_d + 2.0));
    }
    // mooring stake in the water, rope to the bow cross log
    let st = [22.5, -21.5];
    let stake = vec![
        cone(st[0], st[1], 0.6, 1.0, 0.85, 17.0, cfg.seg(20)),
        stilts_lashing(cfg, st[0], st[1], 9.5, 1.0, 1),
        walks_rope(cfg, [st[0], st[1], 10.2], [xs_c[1], y_lo + 2.0, zc + cr * 0.6], 1.2, cfg.r_haft(0.4), 2.5),
    ];
    // front deck dressing
    let (fire_x, fire_y) = (12.0, -11.5);
    let sand = &bx(fire_x - 3.8, fire_x + 3.8, fire_y - 3.8, fire_y + 3.8, z_d - 0.1, z_d + 1.4)
        - &bx(fire_x - 3.0, fire_x + 3.0, fire_y - 3.0, fire_y + 3.0, z_d + 0.8, z_d + 3.0);
    let fire = vec![sand, hearth(cfg, fire_x, fire_y, 2.6, 7, true).translate(0.0, 0.0, z_d + 0.8)];
    let props = [
        vec![
            barrel(cfg, -6.0, -13.5, z_d - 0.1, 2.3, 5.6),
            crate_box(cfg, -0.5, -14.0, z_d - 0.1, 4.6, 12.0),
            coil(cfg, 4.5, -8.5, z_d, 3.2, 3),
        ],
        fire,
    ]
    .concat();
    let deco = vec![
        reeds(cfg, -22.0, 21.0, 7, &mut rng, 2.4, 1.5, [6.0, 10.0]),
        reeds(cfg, 22.5, 21.5, 6, &mut rng, 2.4, 1.2, [6.0, 9.0]),
        reeds(cfg, -22.0, -21.0, 5, &mut rng, 2.4, 1.2, [5.0, 8.0]),
        lily_pad(cfg, -20.5, 11.0, 2.0, &mut rng),
        lily_pad(cfg, -20.0, -12.0, 1.8, &mut rng),
        lily_pad(cfg, 14.0, -22.0, 1.8, &mut rng),
    ];
    // wake ripples hugging the raft sides
    let rh = cfg.fdm_min(0.25, 0.45);
    let rw = cfg.fdm_min(0.7, 1.1);
    let mut wake = Vec::new();
    for y in [y_lo - 1.8, y_hi + 1.8] {
        wake.push(cylinder(30.0, rw / 2.0, rw / 2.0, 12).rotate(0.0, 90.0, 0.0).scale(1.0, 1.0, rh / (rw / 2.0)).translate(
            rcx - 15.0,
            y,
            WATER - 0.05,
        ));
    }
    let base = &union(&[vec![plate], logs, cross, vec![deck, cabin], oar, pole, stake, props, deco, wake].concat())
        ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 3.0, 2.2, 2.4, "plank", None, None, 3.0, None);
    let roof = union(&[roof.clone(), ridge_bands(cfg, info.ridge_top, &[-8.0, -3.0, 3.0, 8.0], 3.4)]).translate(ccx, ccy, z_d);
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Raft log along X from x0 to x1, axis at height z, with sawn ends and (resin) ring cracks.
fn raft_log(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let log = cyl_x(y, z, r, x0, x1, cfg.seg(24));
    if cfg.fdm {
        return log.clone();
    }
    let mut cuts = Vec::new();
    for _ in 0..2 {
        let xc = rng.uniform(x0 + 3.0, x1 - 3.0);
        cuts.push(
            &cyl_x(y, z, r + 1.0, xc - 0.17, xc + 0.17, cfg.seg(24)) - &cyl_x(y, z, r - 0.3, xc - 1.0, xc + 1.0, cfg.seg(24)),
        );
    }
    diff(&log, &cuts)
}
