//! `forge` (2x2): open-fronted smithy with a stone back wall, a hearth with a hood and a chimney, and a lean-to roof that
//! lifts off.
use crate::geom::{M3, v};
use crate::kits::village::{
    CLEAR, FLOOR, T, bx, cyl, cyl_x, diff, hull, make_room, place, prism, revolve_part, rod, sphere, union,
};
use crate::kits::village_base::{barrel, wide};
use crate::kits::village_props::anvil;
use crate::kits::village_walls::{floor_flags, roof_rows, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// Bellows beside the hearth (nozzle into its side), a grindstone on a frame with a crank and a
/// trough, a coal bin, and horseshoes hung on nails on the back wall.
fn smithy_kit(cfg: &Cfg, hx0: f64, hy0: f64, yb: f64, x0: f64, y0: f64) -> Vec<Manifold> {
    let mut parts = Vec::new();
    let bt = cfg.pick(0.8, 1.1);
    // bellows: a lower board on two legs, a leather body tapering to the nozzle, an upper board with a handle
    let (bx0, bx1, by0, by1) = (hx0 - 4.6, hx0 - 0.4, hy0 + 2.0, hy0 + 9.0);
    parts.push(bx(bx0, bx1, by0, by1, FLOOR + 3.0, FLOOR + 3.0 + bt));
    parts.extend(
        [bx0 + 0.9, bx1 - 0.9]
            .into_iter()
            .map(|x| bx(x - 0.6, x + 0.6, by0 + 0.6, by0 + 1.8, FLOOR - 0.1, FLOOR + 3.01))
            .collect::<Vec<_>>(),
    );
    parts.push(hull(&[
        bx(bx0 + 0.3, bx1 - 0.3, by0 + 1.0, by1, FLOOR + 3.0 + bt - 0.01, FLOOR + 3.0 + bt),
        bx(bx0 + 0.3, bx1 - 0.3, by0 + 1.0, by1, FLOOR + 5.6, FLOOR + 5.61),
        bx(bx0 + 1.4, bx1 - 1.4, by0 - 0.01, by0, FLOOR + 3.6, FLOOR + 4.8),
    ]));
    // board and handle
    parts.push(hull(&[
        bx(bx0, bx1, by0 + 1.0, by1, FLOOR + 5.6, FLOOR + 5.6 + bt),
        bx(bx0 + 1.0, bx1 - 1.0, by1 - 0.01, by1 + 2.0, FLOOR + 6.0, FLOOR + 6.0 + bt),
    ]));
    // nozzle
    parts.push(rod(v((bx0 + bx1) / 2.0, by0, FLOOR + 4.2), v(hx0 + 0.4, by0 - 0.4, FLOOR + 4.2), cfg.r_haft(0.55), cfg.seg(24)));
    // grindstone: wheel on an axle between two uprights over a trough, crank on one end
    let (gx, gy) = (x0 + 7.0, y0 + 9.0);
    let zc = FLOOR + 6.0;
    let ft = cfg.pick(1.0, 1.2);
    parts.push(cyl_x(gy, zc, 3.4, gx - 0.7, gx + 0.7, 32));
    parts.push(cyl_x(gy, zc, 0.6, gx - 3.0, gx + 3.6, 16));
    parts.extend(
        [gx - 2.4, gx + 2.4]
            .into_iter()
            .map(|x| bx(x - ft / 2.0, x + ft / 2.0, gy - 0.8, gy + 0.8, FLOOR - 0.1, zc + 0.4))
            .collect::<Vec<_>>(),
    );
    let trough = bx(gx - 2.0, gx + 2.0, gy - 2.6, gy + 2.6, FLOOR - 0.1, FLOOR + 2.0);
    let tw = cfg.pick(0.8, 1.3);
    let trough = diff(&trough, &[bx(gx - 2.0 + tw, gx + 2.0 - tw, gy - 2.6 + tw, gy + 2.6 - tw, FLOOR + 1.2, FLOOR + 3.0)]);
    let ca = cfg.pick(0.5, 0.7);
    // crank
    parts.extend([
        trough,
        bx(gx + 3.4, gx + 3.4 + ft, gy - ca, gy + ca, zc - 3.0, zc + 0.5),
        cyl_x(gy, zc - 3.0, cfg.pick(0.5, 0.7), gx + 3.4 + ft - 0.01, gx + 5.0, 12),
    ]);
    // coal bin by the front-right post
    let (cx, cy) = (13.0, y0 + 6.0);
    let wt = cfg.pick(0.8, 1.2);
    let bin_ = &bx(cx - 3.0, cx + 3.0, cy - 2.2, cy + 2.2, FLOOR - 0.1, FLOOR + 3.4)
        - &bx(cx - 3.0 + wt, cx + 3.0 - wt, cy - 2.2 + wt, cy + 2.2 - wt, FLOOR + 1.0, FLOOR + 4.0);
    parts.push(bin_);
    // coal heap on the bin floor
    parts.push(sphere(1.0, 16).scale(2.2, 1.4, 1.0).translate(cx, cy, FLOOR + 1.8));
    // horseshoes on nails, back wall left of the tool rack
    let rt = cfg.r_haft(0.5);
    // FDM: no horseshoes
    for [x, z] in if !cfg.fdm { vec![[-18.0, 20.0], [-15.0, 18.6], [-18.0, 15.0]] } else { vec![] } {
        let shoe = revolve_part(&CrossSection::circle(rt, 10 as i32).translate(1.1, 0.0), 20, 240.0)
            .rotate(0.0, 0.0, -30.0)
            .rotate(90.0, 0.0, 0.0);
        parts.push(shoe.translate(x, yb - rt + 0.15, z));
        // nail
        parts.push(bx(x - 0.3, x + 0.3, yb - 1.0, yb + 0.1, z + 0.8, z + 1.4));
    }
    parts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(4);
    let d = wide(2.0);
    let w = wide(2.0);
    let (x0, x1, y0, y1) = (-w / 2.0, w / 2.0, -d / 2.0, d / 2.0);
    // front beam top at its front face
    let zf = 33.0;
    // 45-degree roof underside
    let slope = |y: f64| zf + (y - y0);
    // always drawn: keeps the rng sequence
    let flags = floor_flags(w + 2.0 * T, d + 2.0 * T, FLOOR, &mut rng, T, 4.0);
    let mut floor = bx(x0, x1, y0, y1, 0.0, FLOOR);
    // FDM: the 0.4 mm joints are below one extrusion line
    if !cfg.fdm {
        floor = &floor - &flags;
    }
    let mut parts = vec![floor];
    // back wall (stone), sloped top
    // flat top; the roof rests on the inner edge of the back wall
    let zb = slope(y1 - T);
    let bw = bx(x0, x1, y1 - T, y1, 0.0, zb);
    // quoins are clipped at the wall ends: this wall has no return wall for them to wrap around
    let bw = &bw
        + &(&stone_texture(w, 0.0, zb, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], true, 0.0)
            .rotate(0.0, 0.0, 180.0)
            .translate(0.0, y1, 0.0)
            ^ &bx(x0, x1, y1 - T, y1 + 2.0, -1.0, zb + 1.0));
    // posts, front beam, knee braces
    let p = 3.0;
    let mut posts =
        [x0 + p / 2.0, x1 - p / 2.0].into_iter().map(|x| bx(x - p / 2.0, x + p / 2.0, y0, y0 + p, 0.0, zf)).collect::<Vec<_>>();
    posts.extend(
        [x0 + p / 2.0, x1 - p / 2.0]
            .into_iter()
            .map(|x| bx(x - p / 2.0, x + p / 2.0, y1 - T - p, y1 - T, 0.0, zb))
            .collect::<Vec<_>>(),
    );
    // the roof rests on its front top edge
    let beam = bx(x0, x1, y0, y0 + p, zf - 3.2, zf);
    let mut braces = Vec::new();
    // knee braces from the front posts up to the beam, 45 degrees, 1.6 mm square
    for s in [-1.0, 1.0] {
        let (xa, za) = (s * (w / 2.0 - p), zf - 10.0);
        let l = 7.0 * 2.0_f64.sqrt();
        let mut br = bx(0.0, l, y0 + 0.4, y0 + p - 0.4, -0.8, 0.8).rotate(0.0, -45.0, 0.0);
        if s > 0.0 {
            br = br.mirror([1.0, 0.0, 0.0]);
        }
        braces.push(br.translate(xa, 0.0, za));
    }
    let grain = [zf - 2.2, zf - 1.0].into_iter().map(|z| bx(x0, x1, y0 - 0.1, y0 + 0.15, z, z + 0.25)).collect::<Vec<_>>();
    // FDM: no 0.25 mm grain grooves
    let frame = diff(&union(&[vec![bw], posts, vec![beam], braces].concat()), &(if !cfg.fdm { grain } else { vec![] }));
    // clip everything above the roof plane
    let big = 300.0;
    parts.push(frame);
    // hearth with fire pit, coals, hood and chimney (rises through a hole in the roof)
    let (hx0, hx1, hy0) = (5.0, 19.0, 8.0);
    let hearth = &bx(hx0, hx1, hy0, y1 - T, 0.0, 10.0) - &bx(hx0 + 2.0, hx1 - 2.0, hy0 + 2.0, y1 - T - 1.0, 8.5, 11.0);
    let hearth = &hearth
        + &stone_texture(hx1 - hx0, 0.0, 10.0, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0).translate(
            (hx0 + hx1) / 2.0,
            hy0,
            0.0,
        );
    let coals = (0..18)
        .into_iter()
        .map(|_| {
            sphere(rng.uniform(0.5, 0.9), 12).translate(
                rng.uniform(hx0 + 2.6, hx1 - 2.6),
                rng.uniform(hy0 + 2.6, y1 - T - 1.6),
                8.6,
            )
        })
        .collect::<Vec<_>>();
    // FDM: 1 mm rim
    let hood = hull(&[
        bx(hx0, hx1, hy0, y1 - T, 20.0, 20.0 + cfg.pick(0.1, 1.0)),
        bx(hx0 + 3.0, hx1 - 3.0, hy0 + 4.0, y1 - T, 27.0, 27.1),
    ]);
    let hood_posts =
        [hx0 + 0.8, hx1 - 0.8].into_iter().map(|x| bx(x - 0.8, x + 0.8, hy0, hy0 + 1.6, 10.0, 20.05)).collect::<Vec<_>>();
    let (cx0, cx1, cy0) = (hx0 + 3.0, hx1 - 3.0, hy0 + 4.0);
    let ztop = slope(y1) + 12.0;
    let chim = &bx(cx0, cx1, cy0, y1, 27.0, ztop) - &bx(cx0 + 1.6, cx1 - 1.6, cy0 + 1.6, y1 - 1.6, ztop - 4.0, ztop + 1.0);
    let chim =
        &chim
            + &stone_texture(cx1 - cx0, 27.0, ztop, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0)
                .translate((cx0 + cx1) / 2.0, cy0, 0.0);
    parts.extend([hearth, hood]);
    parts.extend(coals.iter().cloned());
    parts.extend(hood_posts.iter().cloned());
    parts.extend([chim]);
    // anvil on a stump, quench barrel, tool rack
    // FDM: no growth-ring grooves
    let stump = diff(
        &cyl(-6.0, -2.0, FLOOR, 3.2, 6.5, cfg.seg(48)),
        &if !cfg.fdm { vec![1.0, 1.9, 2.8] } else { vec![] }
            .into_iter()
            .map(|r| {
                &cyl(-6.0, -2.0, FLOOR + 6.3, r, 0.3, cfg.seg(48)) - &cyl(-6.0, -2.0, FLOOR + 6.2, r - 0.25, 0.5, cfg.seg(48))
            })
            .collect::<Vec<_>>(),
    );
    parts.extend([stump, anvil(cfg, -6.0, -2.0, FLOOR + 6.5), barrel(cfg, -15.0, 12.0, FLOOR, 4.0, 10.0)]);
    let rh = cfg.r_haft(0.45);
    let rack = bx(-12.0, 0.0, y1 - T - 0.8, y1 - T, 22.0, 23.2);
    let tools = [-10.0, -7.0, -4.0, -1.0]
        .into_iter()
        .map(|x| rod(v(x, y1 - T - 0.6, 22.0), v(x, y1 - T - 0.6, 14.0), rh, cfg.seg(24)))
        .collect::<Vec<_>>();
    parts.extend([rack]);
    parts.extend(tools.iter().cloned());
    parts.extend(smithy_kit(cfg, hx0, hy0, y1 - T, x0, y0));
    let building = union(&parts);
    // lean-to roof: 2.4 mm slab on the 45-degree plane, eaves overhang, shingles, rail behind the front beam
    let tv = T / 45.0_f64.to_radians().cos();
    let (ye0, ye1) = (y0 - 2.6, y1 + 1.0);
    let xe = w / 2.0 + 2.0;
    let sf = 0.9;
    // the upper end face is perpendicular to the slope
    let k = T * 0.5_f64.sqrt();
    let slab = prism(
        &[
            [ye0, slope(ye0) + sf],
            [ye0 + sf, slope(ye0) + sf],
            [ye1, slope(ye1)],
            [ye1 - k, slope(ye1) + k],
            [ye0, slope(ye0) + tv],
        ],
        -xe,
        xe,
    );
    let dir = v(0.0, 45.0_f64.to_radians().cos(), 45.0_f64.to_radians().sin());
    let n = v(0.0, -45.0_f64.to_radians().sin(), 45.0_f64.to_radians().cos());
    let big_x = dir.cross(n);
    let rows = roof_rows(cfg, 2.0 * xe, (ye1 - ye0) / 45.0_f64.to_radians().cos() - T, "shingle", &mut rng, None);
    let rows = place(&rows, M3([dir, n, big_x]), v(0.0, ye0, slope(ye0) + tv));
    let rail = bx(x0 + p + 0.5, x1 - p - 0.5, y0 + p + CLEAR, y0 + p + CLEAR + 1.6, zf - 3.0, slope(y0 + p + 2.5) + 1.0);
    let rail = &rail
        ^ &prism(
            &[[y0 - 10.0, -10.0], [y1 + 10.0, -10.0], [y1 + 10.0, slope(y1 + 10.0) + tv], [y0 - 10.0, slope(y0 - 10.0) + tv]],
            -big,
            big,
        );
    let roof = &union(&[slab, rows, rail]) - &bx(cx0 - CLEAR, cx1 + CLEAR, cy0 - CLEAR, y1 + 5.0, 0.0, 200.0);
    let mut pieces = vec![("forge", building), ("roof", roof)];
    make_room(&mut pieces, "roof", "forge", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}
