//! Archery Range Lodge (3x1). Pieces: base, roof.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::{arrow, coil_target, grove_plate, lancet_prism, rock, toadstool};
use crate::kits::village::{arange, bx, chain, cone, cyl, cyl_x, cyl_y, diff, make_room, rod, union, G, T};
use crate::kits::village_organic::{bark_trunk, leaf, leaf_shingle};
use crate::kits::village_walls::{floorboards, gable_roof, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(321);
    let (hx, hy) = (1.5 * G - 0.2, 0.5 * G - 0.2);
    let (w, d_) = (44.0, 20.0);
    // lodge center x (left end)
    let cx = -37.9 + 0.9 + w / 2.0;
    // eave height
    let hw = PH + 34.0;
    // plank floor
    let zf = PH + 0.6;
    let sh = shell(w, d_, hw, T, zf, 0.0);
    // front arcade: three lancet openings between living posts
    let inner = w - 2.0 * T;
    let post = 3.4;
    let bay = (inner - 2.0 * post) / 3.0;
    let mut cuts: Vec<Manifold> = Vec::new();
    for k in 0..3 {
        let u_ = -inner / 2.0 + bay / 2.0 + k as f64 * (bay + post);
        cuts.push(lancet_prism(bay, 31.0, zf, -d_ / 2.0 - 1.0, -d_ / 2.0 + T + 0.5).translate(u_, 0.0, 0.0));
    }
    // shooting window in the right end wall, facing the range
    let win = lancet_prism(9.0, 14.0, zf + 13.0, -T - 0.5, 1.0).rotate(0.0, 0.0, 90.0).translate(w / 2.0, 0.0, 0.0);
    cuts.push(win);
    let sh = diff(&sh, &[cuts, vec![floorboards(w, d_, zf, T, 3.0)]].concat());
    // living-trunk posts: corners and the two arcade posts
    let mut posts: Vec<Manifold> = Vec::new();
    for [px, py, r] in [
        [-w / 2.0 + 0.6, -d_ / 2.0 + 0.6, 2.6],
        [w / 2.0 - 0.6, -d_ / 2.0 + 0.6, 2.6],
        [-w / 2.0 + 0.6, d_ / 2.0 - 0.6, 2.4],
        [w / 2.0 - 0.6, d_ / 2.0 - 0.6, 2.4],
    ] {
        posts.push(bark_trunk(cfg, px, py, PH - 0.2, hw, &(|z: f64| r + 0.9 * (-(z - PH) / 2.5).exp()), &mut rng, 7, None));
    }
    for k in 0..2 {
        let u_ = -inner / 2.0 + (k as f64 + 1.0) * bay + k as f64 * post + post / 2.0;
        posts.push(bark_trunk(
            cfg,
            u_,
            -d_ / 2.0 + 1.2,
            PH - 0.2,
            hw,
            &(|z: f64| 1.9 + 0.8 * (-(z - PH) / 2.5).exp()),
            &mut rng,
            6,
            None,
        ));
    }
    // front beam: a branch along the arcade head
    let beam = cyl_x(-d_ / 2.0 - 0.2, hw - 1.6, 1.7, -w / 2.0, w / 2.0, cfg.seg(16));
    // vertical log cladding on the back and left walls (half-round logs 0.9 proud), and right wall below the window
    let mut logs: Vec<Manifold> = Vec::new();
    for x in arange(-w / 2.0 + 3.2, w / 2.0 - 2.6, 2.6) {
        logs.push(cyl(x, d_ / 2.0 - 0.4, PH - 0.2, 1.3, hw - PH - 0.6 - rng.uniform(0.0, 1.2), cfg.seg(12)));
    }
    for y in arange(-d_ / 2.0 + 3.2, d_ / 2.0 - 2.6, 2.6) {
        logs.push(cyl(-w / 2.0 + 0.4, y, PH - 0.2, 1.3, hw - PH - 0.6 - rng.uniform(0.0, 1.2), cfg.seg(12)));
        let h_r = if y.abs() < 5.5 { zf + 12.6 - PH } else { hw - PH - 0.6 - rng.uniform(0.0, 1.2) };
        logs.push(cyl(w / 2.0 - 0.4, y, PH - 0.2, 1.3, h_r, cfg.seg(12)));
    }
    // bow racks: two rails on the back wall inside face carrying three bows; one rail on the left wall with two
    let yi = d_ / 2.0 - T;
    let mut racks = [zf + 6.0, zf + 22.0].into_iter().map(|z| bx(-17.0, 3.0, yi - 1.2, yi + 0.1, z, z + 1.2)).collect::<Vec<_>>();
    for x in [-17.0, 3.0] {
        racks.push(bx(x - 0.6, x + 0.6, yi - 1.2, yi + 0.1, zf - 0.1, zf + 23.2));
    }
    let bows = [-13.0, -7.0, -1.0].into_iter().map(|x| bow(cfg, x, yi - 1.2, zf + 4.0, 21.0, -1.0)).collect::<Vec<_>>();
    let xi = -w / 2.0 + T;
    for z in [zf + 7.0, zf + 22.0] {
        racks.push(bx(xi - 0.1, xi + 1.2, -5.0, 5.0, z, z + 1.2));
    }
    let side_bows = [-2.2, 2.6]
        .into_iter()
        .map(|yy| bow(cfg, 0.0, 0.0, zf + 5.0, 20.0, 1.0).rotate(0.0, 0.0, -90.0).translate(xi + 1.2, yy, 0.0))
        .collect::<Vec<_>>();
    // quiver barrel of arrows near the right wall, log bench under the bows
    let (qx, qy) = (12.0, 3.0);
    let barrel = union(
        &[
            vec![&cyl(qx, qy, zf - 0.1, 2.9, 7.0, cfg.seg(24)) - &cyl(qx, qy, zf + 5.5, 2.2, 3.0, cfg.seg(24))],
            [zf + 1.0, zf + 5.2].into_iter().map(|z| cyl(qx, qy, z, 3.1, 0.8, cfg.seg(24))).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let quiver = [[0.8, 0.0], [-0.6, 0.7], [-0.3, -0.8], [0.2, 0.3]]
        .into_iter()
        .map(|[dx, dy]| arrow(cfg, [qx + dx, qy + dy, zf + 5.0], [qx + dx * 2.2, qy + dy * 2.2, zf + 15.5]))
        .collect::<Vec<_>>();
    let bench = union(&[
        &cyl_x(4.0, zf + 5.2, 1.9, -12.0, 2.0, cfg.seg(16)) ^ &bx(-13.0, 3.0, -10.0, 10.0, zf + 4.6, 50.0),
        cyl(-10.0, 4.0, zf - 0.1, 1.5, 4.8, cfg.seg(12)),
        cyl(0.0, 4.0, zf - 0.1, 1.5, 4.8, cfg.seg(12)),
    ]);
    // fletcher's workbench by the shooting window, two quivers hung on pegs right of the bow rack
    let fletch = fletcher_bench(cfg, 8.0, 17.0, -6.4, -1.8, zf, 7.0);
    let hung = [6.6, 9.6].into_iter().map(|x| hung_quiver(cfg, x, yi, zf + 9.5, 7.0)).collect::<Vec<_>>();
    let lodge = union(&[vec![sh, beam], posts, logs, racks, bows, side_bows, vec![barrel, bench, fletch], quiver, hung].concat())
        .translate(cx, 0.0, 0.0);
    // range: path stones, coiled target, straw bale, toadstools
    let rx0 = cx + w / 2.0;
    let tg1 = coil_target(cfg, 28.5, -1.0, 180.0);
    let tg2 = bale_target(cfg, 20.0, 6.5, 180.0);
    let stones = [[rx0 + 3.0, -6.0, 15.0], [rx0 + 7.0, -8.5, -25.0]]
        .into_iter()
        .map(|[x, y, yaw]| rock(cfg, x, y, PH - 0.3, 1.8, 1.4, 0.9, &mut rng, yaw))
        .collect::<Vec<_>>();
    let mut shrooms = vec![toadstool(cfg, 35.5, 9.5, PH - 0.2, 1.9, 1.3), toadstool(cfg, 34.0, 10.6, PH - 0.2, 1.3, 0.9)];
    // range furniture: a log shooting line, a tally post, an arrow basket by the coiled target
    let ll = cyl_y(12.0, PH + 0.5, cfg.pick(0.9, 1.1), -7.0, 9.0, cfg.seg(16));
    shrooms.extend([ll, tally_post(cfg, 22.0, -10.3, 13.0), arrow_basket(cfg, 34.0, -8.0, 2.0, 3.6)]);
    let plate = grove_plate(
        cfg,
        hx,
        hy,
        &mut rng,
        &[
            vec![[28.5, 1.0, 9.0], [20.0, 8.0, 7.5], [35.0, 10.0, 2.5], [22.0, -10.3, 2.6], [34.0, -8.0, 3.0]],
            arange(-7.0, 9.5, 2.0).into_iter().map(|y| [12.0, y, 1.6]).collect::<Vec<_>>(),
            {
                let mut list = Vec::new();
                for x in arange(cx - w / 2.0 - 2.0, cx + w / 2.0 + 2.5, 2.0) {
                    for y in arange(-d_ / 2.0 - 2.0, d_ / 2.0 + 2.5, 2.0) {
                        list.push([x, y, 2.2]);
                    }
                }
                list
            },
        ]
        .concat(),
        14.0,
        10.0,
    );
    let base = &union(&[vec![plate, lodge, tg1, tg2], stones, shrooms].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 200.0);
    // roof: vkit gable roof (lip rails), leaf shingles over both slopes, branch ridge
    let (roof, info) = gable_roof(cfg, w, d_, hw, &mut rng, 45.0, "slate", 2.4, 0.9, T, "plank", None, None, 3.0, None);
    let big_p = 45.0_f64.to_radians();
    let tv = T / big_p.cos();
    let ye = d_ / 2.0 + 2.4;
    let xe = w / 2.0 + 0.9;
    let sl = ye / big_p.cos();
    let (l, wd, t) = (5.6, 3.6, cfg.pick(0.9, 1.3));
    let mut leaves: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        // down-slope
        let dn = v(0.0, s * big_p.cos(), -big_p.sin());
        let big_n = v(0.0, s * big_p.sin(), big_p.cos());
        let mut k = 0;
        // distance from the eave along the slope
        let mut a = sl - 1.0;
        // tips end at the eave
        while a > l * 0.8 {
            let ycl = s * (ye - a * big_p.cos());
            let zcl = hw + (d_ / 2.0 - ycl.abs()) * big_p.tan() + tv + 0.55;
            let off = 0.5 * modulo(k as f64, 2.0);
            let n = ((2.0 * xe - 1.0) / (wd * 0.85)) as i64;
            for j in 0..n + 1 {
                let x = -xe + 0.8 + (j as f64 + off) * (2.0 * xe - 1.6) / n as f64;
                if x.abs() > xe - 0.8 {
                    continue;
                }
                let p = v(x + rng.uniform(-0.2, 0.2), ycl, zcl) - big_n * 0.25;
                leaves.push(leaf_shingle(cfg, p, dn, big_n, l * rng.uniform(0.92, 1.08), wd, t, 8.0));
            }
            a -= 3.0;
            k += 1;
        }
    }
    let r_top = info.ridge_top;
    let ridge = cyl_x(0.0, r_top + 0.2, 2.2, -xe - 0.4, xe + 0.4, cfg.seg(20));
    let twigs = [[-14.0, 60.0], [-13.0, 250.0], [9.0, 120.0], [10.0, 300.0]]
        .into_iter()
        .map(|[x, yaw]| leaf(cfg, v(x, 0.0, r_top + 1.6), yaw, 30.0, 2.4))
        .collect::<Vec<_>>();
    let roof = &union(&[vec![roof, ridge], leaves, twigs].concat()) ^ &bx(-xe - 0.5, xe + 0.5, -ye - 0.5, ye + 0.5, 0.0, 200.0);
    let roof = &roof.translate(cx, 0.0, 0.0) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0);
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Unstrung-side view of a bow hung upright flat against a rack face at y_wall (the bow lies at
/// y_wall + sgn * r): the limb bows out towards +X in the wall plane, its tips recurve back, a thicker
/// leather-wrapped grip at mid-length, and the string runs straight between the tips.
fn bow(cfg: &Cfg, x: f64, y_wall: f64, z0: f64, length: f64, sgn: f64) -> Manifold {
    let rb = cfg.r_haft(cfg.pick(0.55, 0.7));
    let rs = cfg.r_haft(cfg.pick(0.35, 0.6));
    // sunk 0.25 mm into the rack rails
    let y = y_wall + sgn * (rb - 0.25);
    let mut pts: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 13) {
        let bulge = 2.8 * (PI * t).sin() - 0.6 * (2.0 * t - 1.0).abs().powi(6);
        pts.push(v(x + bulge, y, z0 + length * t));
    }
    let limb = chain(&pts, &[rb], cfg.seg(12));
    let grip = rod(v(x + 2.8, y, z0 + length / 2.0 - 1.6), v(x + 2.8, y, z0 + length / 2.0 + 1.6), rb * 1.5, cfg.seg(12));
    let string = rod(v(x - 0.6 + rs, y, z0 + 0.2), v(x - 0.6 + rs, y, z0 + length - 0.2), rs, cfg.seg(12));
    union(&[limb, grip, string])
}

/// Fletcher's workbench: a plank top on four legs, a bundle of shafts lying on it, a glue pot, a
/// fletching block with three finished arrows leaning on it.
fn fletcher_bench(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let lg = cfg.pick(1.0, 1.3);
    let top = bx(x0, x1, y0, y1, z + h - t, z + h);
    let legs = {
        let mut list = Vec::new();
        for xx in [x0 + 0.4, x1 - 0.4 - lg] {
            for yy in [y0 + 0.4, y1 - 0.4 - lg] {
                list.push(bx(xx, xx + lg, yy, yy + lg, z - 0.1, z + h - t + 0.01));
            }
        }
        list
    };
    let sr = cfg.pick(0.4, 0.55);
    let zt = z + h;
    let mut shafts = (0..4)
        .map(|k| cyl_x(y0 + 1.1 + k as f64 * 2.0 * sr * 0.95, zt + sr - 0.05, sr, x0 + 0.8, x0 + 6.8, cfg.seg(10)))
        .collect::<Vec<_>>();
    shafts.push(cyl_x(y0 + 1.1 + 1.5 * 2.0 * sr * 0.95, zt + 2.6 * sr, sr, x0 + 0.8, x0 + 6.8, cfg.seg(10)));
    let band = &cyl_x(y0 + 1.1 + 1.5 * 2.0 * sr * 0.95, zt + 1.5 * sr, 2.6 * sr, x0 + 3.4, x0 + 4.2, cfg.seg(16))
        ^ &bx(x0, x1, y0, y1, zt - 0.01, zt + 5.0);
    let pot =
        &cyl(x1 - 1.6, y1 - 1.4, zt - 0.01, 1.0, 1.4, cfg.seg(16)) - &cyl(x1 - 1.6, y1 - 1.4, zt + 0.9, 0.6, 1.0, cfg.seg(16));
    let blk = bx(x1 - 3.4, x1 - 1.4, y0 + 0.6, y0 + 2.0, zt - 0.01, zt + 1.6);
    union(&[vec![top, pot, blk, band], legs, shafts].concat())
}

/// Leather quiver hung from a peg on a wall face y = y_wall (toward -y): a tube let 0.3 mm into
/// the wall, a strap band, and three arrows standing out of its mouth.
fn hung_quiver(cfg: &Cfg, x: f64, y_wall: f64, z_top: f64, l: f64) -> Manifold {
    let r = 1.2;
    let y = y_wall - r + 0.3;
    let peg = bx(x - 0.5, x + 0.5, y_wall - 2.0, y_wall + 0.1, z_top + 0.4, z_top + 1.4);
    let tube = &cyl(x, y, z_top - l, r, l, cfg.seg(20)) - &cyl(x, y, z_top - 1.2, r - cfg.pick(0.5, 0.7), 2.0, cfg.seg(20));
    let band = &cyl(x, y, z_top - 2.2, r + 0.25, cfg.pick(0.6, 0.9), cfg.seg(20))
        ^ &bx(x - 3.0, x + 3.0, y_wall - 3.0, y_wall, -50.0, 200.0);
    // let into the solid below the mouth
    let arrows = [[0.0, -0.3], [-0.4, 0.2], [0.4, 0.2]]
        .into_iter()
        .map(|[dx, dy]| arrow(cfg, [x + dx * 0.5, y + dy * 0.5, z_top - 1.6], [x + dx, y + dy, z_top + 3.2]))
        .collect::<Vec<_>>();
    union(&[vec![peg, tube, band], arrows].concat())
}

/// Straw bale (12 x 5 x 9) on the ground with banding cords, straw grooves and a raised target disc
/// with rings on its face; two arrows.
fn bale_target(cfg: &Cfg, x: f64, y: f64, face_deg: f64) -> Manifold {
    let (bw, bd, bh) = (12.0, 5.0, 9.0);
    let bale = bx(-bw / 2.0, bw / 2.0, 0.0, bd, PH - 0.2, PH + bh);
    let gw = cfg.pick(0.35, 0.6);
    let cuts = arange(PH + 1.2, PH + bh - 0.5, cfg.pick(1.4, 2.2))
        .into_iter()
        .map(|z| bx(-bw, bw, -1.0, bd + 1.0, z - gw / 2.0, z + gw / 2.0))
        .collect::<Vec<_>>();
    let bale = diff(
        &bale,
        &cuts
            .iter()
            .map(|c| {
                c ^ &union(&[
                    bx(-bw, bw, -1.0, 0.35, -1.0, 40.0),
                    bx(-bw, bw, bd - 0.35, bd + 1.0, -1.0, 40.0),
                    bx(-bw, -bw / 2.0 + 0.35, -1.0, bd + 1.0, -1.0, 40.0),
                    bx(bw / 2.0 - 0.35, bw, -1.0, bd + 1.0, -1.0, 40.0),
                ])
            })
            .collect::<Vec<_>>(),
    );
    let cords =
        [-3.6, 3.6].into_iter().map(|sx| bx(sx - 0.6, sx + 0.6, -0.3, bd + 0.3, PH - 0.2, PH + bh + 0.3)).collect::<Vec<_>>();
    let zc = PH + bh / 2.0 + 0.3;
    let sg = cfg.seg(40);
    let disc = cyl_y(0.0, zc, 4.0, -0.6, 0.2, sg);
    let gr = cfg.pick(0.45, 0.8);
    let disc = diff(
        &disc,
        &cfg.choose(vec![1.4, 2.8], vec![2.4])
            .into_iter()
            .map(|r| &cyl_y(0.0, zc, r + gr / 2.0, -2.0, -0.2, sg) - &cyl_y(0.0, zc, r - gr / 2.0, -3.0, 1.0, sg))
            .collect::<Vec<_>>(),
    );
    let arrows =
        vec![arrow(cfg, [0.8, 1.6, zc + 0.6], [1.6, -6.0, zc + 1.6]), arrow(cfg, [-2.4, 1.6, zc - 1.2], [-3.6, -6.2, zc - 0.2])];
    let b = union(&[vec![bale, disc], cords, arrows].concat());
    b.rotate(0.0, 0.0, face_deg + 90.0).translate(x, y, 0.0)
}

/// Range tally post: a round post with a board on top facing -y, scored with tally notches.
fn tally_post(cfg: &Cfg, x: f64, y: f64, h: f64) -> Manifold {
    let pr = cfg.pick(0.8, 1.0);
    let post = cyl(x, y, PH - 0.2, pr, h, cfg.seg(16));
    let zb = PH + h - 4.5;
    let bt = cfg.pick(0.9, 1.2);
    let board = bx(x - 2.6, x + 2.6, y - pr - bt + 0.3, y - pr + 0.3, zb, zb + 3.6);
    let nw = cfg.pick(0.3, 0.45);
    // five-bar gate
    let board = diff(
        &board,
        &[
            arange(x - 1.8, x + 0.2, 0.8)
                .into_iter()
                .map(|xx| bx(xx - nw / 2.0, xx + nw / 2.0, y - pr - bt - 0.1, y - pr - bt + 0.35, zb + 0.6, zb + 3.0))
                .collect::<Vec<_>>(),
            vec![bx(x - 2.0, x + 0.6, y - pr - bt - 0.1, y - pr - bt + 0.35, zb + 1.6, zb + 1.6 + nw)],
        ]
        .concat(),
    );
    union(&[post, board])
}

/// Wicker arrow basket on the ground (woven rings, open top) with spent arrows standing in it.
fn arrow_basket(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let mut body = &cone(x, y, PH - 0.2, r * 0.85, r, h, cfg.seg(24))
        - &cone(x, y, PH + 0.6, r * 0.85 - cfg.pick(0.6, 0.9), r - cfg.pick(0.6, 0.9), h + 1.0, cfg.seg(24));
    let gw = cfg.pick(0.25, 0.4);
    if !cfg.fdm {
        body = diff(
            &body,
            &arange(PH + 0.6, PH + h - 0.4, 0.9)
                .into_iter()
                .map(|zz| {
                    &cyl(x, y, zz, r + 1.0, gw, cfg.seg(24))
                        - &cyl(x, y, zz - 1.0, r * 0.85 + (zz - PH) / h * r * 0.15 - 0.15, 3.0, cfg.seg(24))
                })
                .collect::<Vec<_>>(),
        );
    }
    // points let into the floor
    let arrows = [[0.5, 0.0], [-0.4, 0.4], [-0.2, -0.6], [0.3, 0.6]]
        .into_iter()
        .map(|[dx, dy]| arrow(cfg, [x + dx * 0.4, y + dy * 0.4, PH + 0.2], [x + dx, y + dy, PH + h + 4.5]))
        .collect::<Vec<_>>();
    union(&[vec![body], arrows].concat())
}
