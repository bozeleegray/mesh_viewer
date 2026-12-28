//! Stilt Hut: a wattle-walled hut on a plank platform carried by six log piles standing in a
//! water base. Piles are cross-braced and lashed; the platform (with the hut walls) is a separate
//! print that seats on locating pins on the pile tops; the reed-thatch roof lifts off. A pole ladder
//! climbs from the water to the porch, a punt is moored by the piles, and a mud bank with reeds,
//! cattails and lily pads fills the back corner. Pieces: base, hut, roof.
use crate::geom::v;
use crate::kits::swamp::{WATER, footing, handrail, lily_pad, log_x, punt, reeds, round_pile, water_plate, wattle_texture};
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, diff, on_face, rod, sphere, union};
use crate::kits::village_props::{cross_brace, ladder, plank_platform};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 294;
    let mut rng = Rng::new(seed as u64);
    // layout
    // platform size and centre y
    let (pw, pd, pcy) = (40.0, 36.0, 2.0);
    // platform underside (pile tops)
    let z_p = 16.0;
    // pile radius
    let pr = 2.0;
    let pile_xy = [-13.0, 17.0].into_iter().flat_map(|y| [-16.0, 0.0, 16.0].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // relative to pcy: rows -13, 2, 17
    let joists = [-15.0, 0.0, 15.0];
    // hut walls (outer) and centre y
    let (w, d, hcy) = (32.0, 25.0, 6.5);
    // tall enough that the lintel and rolled mat clear the eaves
    let hw = 40.0;
    // base: water, bank, piles, braces, ladder, punt
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([17.0, 19.0, 10.0, 7.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in [-13.0, 17.0] {
        braces.push(cross_brace(cfg, [-16.0, y], [0.0, y], 5.0, 12.5, pr, true));
        braces.push(cross_brace(cfg, [0.0, y], [16.0, y], 5.0, 12.5, pr, true));
    }
    for x in [-16.0, 16.0] {
        braces.push(cross_brace(cfg, [x, -13.0], [x, 17.0], 5.0, 12.5, pr, false));
    }
    // platform front edge
    let y_front = pcy - pd / 2.0;
    let lad_x = -6.0;
    let lad = ladder(cfg, [lad_x, y_front - 6.5, WATER - 0.5], [lad_x, y_front - 2.0, z_p + 4.6], 7.0, 6, 0.65, 0.5, 2.5);
    let boat = punt(cfg, 9.5, -21.0, WATER - 0.9, 18.0, 7.0, 4.0);
    let deco = vec![
        reeds(cfg, 18.0, 17.0, 9, &mut rng, WATER + 1.5, 3.0, [7.0, 12.0]),
        reeds(cfg, 8.0, 20.5, 6, &mut rng, WATER + 0.8, 3.0, [7.0, 12.0]),
        reeds(cfg, -19.5, -18.5, 7, &mut rng, 2.4, 3.0, [7.0, 12.0]),
        reeds(cfg, -20.0, 6.0, 5, &mut rng, 2.4, 3.0, [7.0, 12.0]),
        lily_pad(cfg, -12.0, -22.0, 2.4, &mut rng),
        lily_pad(cfg, -17.5, -6.5, 2.0, &mut rng),
        lily_pad(cfg, 4.0, 8.0, 2.6, &mut rng),
        lily_pad(cfg, -6.0, 21.5, 2.2, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad, boat], deco].concat()) ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // hut: platform, wattle walls, porch rail, interior
    let (plat, z_top) = plank_platform(cfg, pw, pd, z_p, &mut rng, &joists, &pile_xy, 3.0, 0.0, pcy);
    let frame = &bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, 0.0, hw)
        - &bx(-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T, -1.0, hw + 1.0);
    let (door_u, door_w, door_h) = (-6.0, 15.0, 31.0);
    // right face: u, z0, w, h
    let win = [0.0, 15.0, 8.0, 8.0];
    // keep texture and posts clear of the roof eaves
    let tex_top = hw - 2.0;
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    let door_cut = bx(door_u - door_w / 2.0, door_u + door_w / 2.0, -3.0, T + 3.0, -0.5, door_h);
    let win_cut = bx(win[0] - win[2] / 2.0, win[0] + win[2] / 2.0, -3.0, T + 3.0, win[1], win[1] + win[3]);
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        let tex = wattle_texture(cfg, l - 0.2, 0.0, tex_top, &mut rng, 5.0);
        let mut fc = Vec::new();
        if face == "front" {
            fc.push(door_cut.clone());
            // door posts, lintel log and a rolled reed mat over the doorway
            for s in [-1.0, 1.0] {
                adds.push(on_face(
                    &cyl(door_u + s * (door_w / 2.0 + 1.0), -0.5, 0.0, 1.1, door_h + 2.5, cfg.seg(20)),
                    face,
                    w,
                    d,
                ));
            }
            adds.push(on_face(
                &log_x(cfg, door_u - door_w / 2.0 - 2.5, door_u + door_w / 2.0 + 2.5, -0.6, door_h + 1.2, 1.2),
                face,
                w,
                d,
            ));
            let mut mat = cyl_x(-1.7, door_h + 3.0, 1.4, door_u - door_w / 2.0 - 0.5, door_u + door_w / 2.0 + 0.5, cfg.seg(24));
            if !cfg.fdm {
                mat = diff(
                    &mat,
                    &arange(door_u - door_w / 2.0 + 1.5, door_u + door_w / 2.0, 2.2)
                        .into_iter()
                        .map(|x| {
                            &cyl_x(-1.7, door_h + 3.0, 1.9, x - 0.17, x + 0.17, cfg.seg(24))
                                - &cyl_x(-1.7, door_h + 3.0, 1.15, x - 1.0, x + 1.0, cfg.seg(24))
                        })
                        .collect::<Vec<_>>(),
                );
            }
            let ties = [door_u - 3.5, door_u + 3.5]
                .into_iter()
                .map(|x| bx(x - 0.5, x + 0.5, -3.3, -0.1, door_h + 1.0, door_h + 5.2))
                .collect::<Vec<_>>();
            adds.push(on_face(&union(&[vec![mat], ties].concat()), face, w, d));
        }
        if face == "right" {
            fc.push(win_cut.clone());
            let [u, z0, ww, wh] = win;
            adds.push(on_face(&log_x(cfg, u - ww / 2.0 - 2.0, u + ww / 2.0 + 2.0, -0.6, z0 - 0.9, 0.9), face, w, d));
            adds.push(on_face(&log_x(cfg, u - ww / 2.0 - 2.0, u + ww / 2.0 + 2.0, -0.6, z0 + wh + 0.9, 0.9), face, w, d));
            let bars = vec![
                rod(v(u, T / 2.0, z0 - 0.5), v(u, T / 2.0, z0 + wh + 0.5), cfg.r_haft(0.5), cfg.seg(24)),
                rod(
                    v(u - ww / 2.0 - 0.5, T / 2.0, z0 + wh / 2.0),
                    v(u + ww / 2.0 + 0.5, T / 2.0, z0 + wh / 2.0),
                    cfg.r_haft(0.5),
                    cfg.seg(24),
                ),
            ];
            adds.push(on_face(&union(&bars), face, w, d));
        }
        adds.push(on_face(&diff(&tex, &fc), face, w, d));
        cuts.extend(fc.iter().map(|c| on_face(c, face, w, d)));
    }
    // corner posts
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            adds.push(cyl(sx * (w / 2.0 - 0.6), sy * (d / 2.0 - 0.6), 0.0, 1.9, tex_top, cfg.seg(24)));
        }
    }
    let walls = diff(&frame, &cuts);
    // interior: clay hearth with a stone ring and a pot, sleeping mat, a fish basket
    let (hx_, hy_) = (-6.0, 3.0);
    let mut hearth = vec![cyl(hx_, hy_, -0.1, 4.0, 0.7, cfg.seg(40))];
    for k in 0..8 {
        let a = 2.0 * PI * k as f64 / 8.0;
        hearth.push(sphere(1.0, cfg.seg(16)).scale(1.2, 0.9, 0.9).rotate(0.0, 0.0, a.to_degrees()).translate(
            hx_ + 3.6 * a.cos(),
            hy_ + 3.6 * a.sin(),
            0.7,
        ));
    }
    let pot = &sphere(2.2, cfg.seg(32)).translate(hx_, hy_, 2.6) ^ &bx(-50.0, 50.0, -50.0, 50.0, 0.5, 4.2);
    let pot =
        &union(&[pot, cyl(hx_, hy_, 4.0, 1.6, 0.8, cfg.seg(32))]) - &cyl(hx_, hy_, 3.0, cfg.pick(1.0, 0.6), 3.0, cfg.seg(24));
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut mat = bx(ix - 9.0, ix - 0.2, iy - 15.0, iy - 0.2, -0.1, 0.8);
    if !cfg.fdm {
        mat = diff(
            &mat,
            &arange(iy - 14.0, iy - 0.5, 1.6)
                .into_iter()
                .map(|y| bx(ix - 9.1, ix - 0.1, y - 0.17, y + 0.17, 0.5, 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let pillow = sphere(1.0, cfg.seg(24)).scale(3.4, 2.0, 1.2).translate(ix - 4.6, iy - 2.6, 0.9);
    // basket wall
    let bt = cfg.pick(0.9, 1.3);
    let basket = &cone(ix - 3.0, -iy + 3.2, -0.1, 2.0, 2.6, 5.0, cfg.seg(24))
        - &cone(ix - 3.0, -iy + 3.2, 1.0, 2.0 - bt, 2.6 - bt, 5.0, cfg.seg(24));
    let hut = union(&[vec![walls], adds, hearth, vec![pot, mat, pillow, basket]].concat()).translate(0.0, hcy, z_top);
    // porch handrail on the right side of the porch (the ladder lands on the left)
    let yw = hcy - d / 2.0;
    let rail = handrail(
        cfg,
        &[[w / 2.0 - 1.0, yw + 0.5], [w / 2.0 - 1.0, y_front + 0.9], [2.0, y_front + 0.9]],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    let hut = union(&[plat, hut, rail]);
    // roof: reed thatch, plank gables, steep pitch, deep eaves
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 52.0, "thatch", 3.4, 2.4, 2.4, "plank", None, None, 3.0, None);
    let roof = roof.translate(0.0, hcy, z_top);
    Ok(Built { pieces: vec![("base", base), ("hut", hut), ("roof", roof)], info: Vec::new() })
}
