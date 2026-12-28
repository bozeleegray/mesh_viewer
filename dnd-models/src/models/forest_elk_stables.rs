//! Elk Stables (3x2). Pieces: base, roof.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::{crafts_plate, shingle_frame, small_toadstool};
use crate::kits::village::{
    arange, bx, chain, cyl_x, cyl_y, diff, hull, make_room, prism, revolve, rod, sphere, union, CLEAR, G, T,
};
use crate::kits::village_organic::{bark_trunk, leaf_plate};
use crate::kits::village_walls::lip_frame;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(333);
    let (hx, hy) = (1.5 * G - 0.2, G - 0.2);
    let (w, dp, cy) = (66.0, 38.0, 3.0);
    let (x0, x1, y0, y1) = (-w / 2.0, w / 2.0, cy - dp / 2.0, cy + dp / 2.0);
    let z_w = PH + 34.0;
    // wall shell, stall arches, posts, ribs, windows
    let wall = &bx(x0, x1, y0, y1, PH - 0.3, z_w) - &bx(x0 + T, x1 - T, y0 + T, y1 - T, PH, z_w + 1.0);
    let mut arches: Vec<Manifold> = Vec::new();
    let mut frames: Vec<Manifold> = Vec::new();
    let (hw, z_sp) = (8.0, PH + 23.0);
    for u_ in [-21.0, 0.0, 21.0] {
        arches.push(union(&[
            bx(u_ - hw, u_ + hw, y0 - 1.0, y0 + T + 1.0, PH, z_sp),
            cyl_y(u_, z_sp, hw, y0 - 1.0, y0 + T + 1.0, cfg.seg(48)),
        ]));
        let fp = [
            vec![[u_ - hw - 1.0, PH + 0.2], [u_ - hw - 1.0, z_sp]],
            linspace(0.15, PI - 0.15, 11).map(|t| [u_ - (hw + 1.0) * t.cos(), z_sp + (hw + 1.0) * t.sin()]).collect::<Vec<_>>(),
            vec![[u_ + hw + 1.0, z_sp], [u_ + hw + 1.0, PH + 0.2]],
        ]
        .concat();
        frames.push(chain(&fp.iter().copied().map(|[a, b]| v(a, y0 - 0.3, b)).collect::<Vec<_>>(), &[1.1], cfg.seg(16)));
    }
    let z_win = PH + 21.0;
    let (mut win_cuts, mut win_parts) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let xw = sx * w / 2.0;
        win_cuts.push(cyl_x(cy, z_win, 3.2, xw - 4.0, xw + 4.0, cfg.seg(32)));
        let ring = &cyl_x(
            cy,
            z_win,
            4.4,
            if sx > 0.0 { xw - 0.8 } else { xw - 0.9 },
            if sx > 0.0 { xw + 0.9 } else { xw + 0.8 },
            cfg.seg(40),
        ) - &cyl_x(cy, z_win, 3.2, xw - 2.0, xw + 2.0, cfg.seg(32));
        let [a0, a1] = if sx > 0.0 { [xw - T + 0.2, xw + 0.5] } else { [xw - 0.5, xw + T - 0.2] };
        let mull = union(&[
            bx(a0, a1, cy - 0.5, cy + 0.5, z_win - 3.4, z_win + 3.4),
            bx(a0, a1, cy - 3.4, cy + 3.4, z_win - 0.5, z_win + 0.5),
        ]);
        win_parts.extend([ring, mull]);
    }
    let mut ribs: Vec<Manifold> = Vec::new();
    for (i, x) in arange(-27.0, 27.1, 6.0).into_iter().enumerate() {
        ribs.push(chain(
            &linspace(PH + 0.6, z_w - 1.5, 9).map(|z| v(x + 1.6 * (z * 0.18 + i as f64).sin(), y1 + 0.15, z)).collect::<Vec<_>>(),
            &[1.0],
            cfg.seg(16),
        ));
    }
    for sx in [-1.0, 1.0] {
        for (i, y) in arange(y0 + 5.0, y1 - 3.0, 6.0).into_iter().enumerate() {
            if (y - cy).abs() < 5.5 {
                continue;
            }
            ribs.push(chain(
                &linspace(PH + 0.6, z_w - 1.5, 9)
                    .map(|z| v(sx * (w / 2.0 + 0.15), y + 1.6 * (z * 0.18 + i as f64).sin(), z))
                    .collect::<Vec<_>>(),
                &[1.0],
                cfg.seg(16),
            ));
        }
    }
    let bands = [
        [y0 - 0.15, y1 + 0.15]
            .into_iter()
            .map(|yy| rod(v(x0, yy, z_w - 1.2), v(x1, yy, z_w - 1.2), 1.0, cfg.seg(24)))
            .collect::<Vec<_>>(),
        [x0 - 0.15, x1 + 0.15]
            .into_iter()
            .map(|xx| rod(v(xx, y0, z_w - 1.2), v(xx, y1, z_w - 1.2), 1.0, cfg.seg(24)))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let mut posts: Vec<Manifold> = Vec::new();
    for [px, py] in [[x0, y0], [x1, y0], [x0, y1], [x1, y1], [-10.5, y0], [10.5, y0]] {
        let rp = if px.abs() > 20.0 { 2.6 } else { 2.2 };
        posts.push(bark_trunk(
            cfg,
            px,
            py,
            PH - 0.3,
            z_w,
            &(|z: f64| rp + 0.8 * (-(z - PH) / 2.5).exp()),
            &mut rng,
            7,
            Some([PH + 1.0, z_w - 1.0]),
        ));
    }
    let walls = diff(&union(&[vec![wall], ribs, bands].concat()), &[arches, win_cuts].concat());
    let walls = union(&[vec![walls], frames, win_parts, posts].concat());
    // interior: branch-frame stall dividers, hay racks, straw, a saddle
    let (yi0, yi1) = (y0 + T, y1 - T);
    let mut dividers: Vec<Manifold> = Vec::new();
    for xd in [-10.5, 10.5] {
        for yp in [yi0 + 1.0, yi1 - 1.0, cy + 2.0] {
            dividers.push(chain(
                &linspace(PH - 0.2, PH + 19.0, 6).map(|z| v(xd + 0.3 * (z * 0.3 + yp).sin(), yp, z)).collect::<Vec<_>>(),
                &[1.15],
                cfg.seg(16),
            ));
        }
        for zr in [PH + 8.5, PH + 17.5] {
            let pts = linspace(yi0 + 0.6, yi1 - 0.6, 6)
                .map(|y| v(xd + rng.uniform(-0.35, 0.35), y, zr + rng.uniform(-0.5, 0.5)))
                .collect::<Vec<_>>();
            dividers.push(chain(&pts, &[0.9], cfg.seg(16)));
            for yp in [yi0 + 1.0, yi1 - 1.0, cy + 2.0] {
                dividers.push(sphere(1.45, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(xd, yp, zr));
            }
        }
        dividers.push(chain(
            &[v(xd, yi0 + 1.4, PH + 8.5), v(xd + 0.3, cy - 3.0, PH + 13.0), v(xd, cy + 1.6, PH + 17.3)],
            &[0.8],
            cfg.seg(12),
        ));
        dividers.push(chain(
            &[v(xd, yi0 + 1.4, PH + 17.3), v(xd - 0.3, cy - 3.0, PH + 13.0), v(xd, cy + 1.6, PH + 8.7)],
            &[0.8],
            cfg.seg(12),
        ));
    }
    let mut hay: Vec<Manifold> = Vec::new();
    for u_ in [-21.0, 0.0, 21.0] {
        let (yb, yf) = (yi1 + 0.1, yi1 - 4.7);
        let (zb, zt) = (PH + 12.5, PH + 23.0);
        hay.push(prism(&[[yb, zb], [yb, zt + 0.5], [yf, zt]], u_ - 6.0, u_ + 6.0));
        for _ in 0..22 {
            let px = u_ + rng.uniform(-5.6, 5.6);
            let py = rng.uniform(yf + 0.6, yb - 0.6);
            let a = rng.uniform(0.0, 2.0 * PI);
            let l = rng.uniform(1.8, 3.2);
            let p0 = [px, py, zt - 0.4];
            hay.push(rod(V3(p0), v(px + l * 0.5 * a.cos(), py + l * 0.4 * a.sin(), zt + l * 0.7), cfg.r_haft(0.4), cfg.seg(8)));
        }
        let rail_f = [[u_ - 6.6, yf - 0.4, zt + 0.1], [u_ + 6.6, yf - 0.4, zt + 0.1]];
        hay.push(rod(V3(rail_f[0]), V3(rail_f[1]), 0.8, cfg.seg(24)));
        hay.push(rod(v(u_ - 6.6, yb - 0.4, zb), v(u_ + 6.6, yb - 0.4, zb), 0.8, cfg.seg(24)));
        for xs in arange(u_ - 5.8, u_ + 5.9, 2.3) {
            hay.push(rod(v(xs, yb - 0.5, zb), v(xs, yf - 0.4, zt + 0.1), cfg.r_haft(0.5), cfg.seg(10)));
        }
        for xs in [u_ - 6.6, u_ + 6.6] {
            hay.push(rod(v(xs, yb, zt + 0.1), v(xs, yf - 0.4, zt + 0.1), 0.7, cfg.seg(24)));
        }
        for _ in 0..10 {
            let (sx_, sy) = (u_ + rng.uniform(-7.5, 7.5), rng.uniform(yi0 + 2.0, yi1 - 6.0));
            let a = rng.uniform(0.0, PI);
            let l = rng.uniform(1.4, 2.2);
            hay.push(rod(
                v(sx_ - l * a.cos(), sy - l * a.sin(), PH + 0.2),
                v(sx_ + l * a.cos(), sy + l * a.sin(), PH + 0.2),
                cfg.r_haft(0.45),
                cfg.seg(8),
            ));
        }
    }
    let saddle_in = saddle(cfg, -10.5, cy - 4.0, PH + 17.5 + 0.7, 90.0);
    // outside: hollow-log water trough (front left), fence rail with a saddle (front right)
    let ty = -21.2;
    let log = cyl_x(ty, PH + 2.8, 3.0, -31.0, -18.0, cfg.seg(32));
    let trough =
        diff(&log, &[&cyl_x(ty, PH + 2.8, 2.0, -30.0, -19.0, cfg.seg(32)) ^ &bx(-40.0, 0.0, -30.0, 0.0, PH + 2.0, PH + 10.0)]);
    // top cut below the cavity crown (PH + 4.8), so the trough is open, not lidded by a 0.2 mm skin (#508, #511)
    let trough = diff(&trough, &[bx(-40.0, 0.0, -30.0, 0.0, PH + 4.4, PH + 10.0)]);
    let water = &bx(-29.9, -19.1, ty - 1.9, ty + 1.9, PH + 2.0, PH + 3.6) ^ &cyl_x(ty, PH + 2.8, 2.05, -30.0, -19.0, cfg.seg(32));
    let chocks =
        [-29.0, -20.0].into_iter().map(|xc| bx(xc - 1.0, xc + 1.0, ty - 2.8, ty + 2.8, PH - 0.2, PH + 1.2)).collect::<Vec<_>>();
    let mut fence = [19.0, 33.0]
        .into_iter()
        .map(|xp| chain(&[v(xp, ty, PH - 0.2), v(xp + 0.2, ty, PH + 10.2)], &[1.2, 1.0], cfg.seg(16)))
        .collect::<Vec<_>>();
    fence.push(rod(v(17.8, ty, PH + 9.0), v(34.2, ty, PH + 9.0), 0.85, cfg.seg(24)));
    let saddle_out = saddle(cfg, 26.0, ty, PH + 9.0 + 0.7, 0.0);
    let shrooms = vec![
        small_toadstool(cfg, -35.4, 22.4, PH - 0.2, 2.2, 1.5),
        small_toadstool(cfg, 35.0, 23.0, PH - 0.2, 1.8, 1.3),
        small_toadstool(cfg, -14.0, -23.0, PH - 0.2, 1.6, 1.1),
    ];
    let plate = crafts_plate(
        cfg,
        hx,
        hy,
        &mut rng,
        &[],
        &[[x0 - 2.0, x1 + 2.0, y0 - 2.0, y1 + 2.0], [-32.0, -17.0, -25.0, -17.5], [17.0, 35.0, -25.0, -17.0]],
        24.0,
        14.0,
    );
    let base = union(&[vec![plate, walls, trough, water, saddle_in, saddle_out], dividers, hay, chocks, fence, shrooms].concat());
    let base = &base ^ &bx(-1.5 * G + 0.05, 1.5 * G - 0.05, -G + 0.05, G - 0.05, -1.0, 200.0);
    // roof: leaf-shingle gable, ridge pole, barge branches, lip, antlers on the left gable
    let og = 1.5;
    let (ye0, ye1) = (y0 - og, y1 + og);
    let (xe0, xe1) = (x0 - 1.0, x1 + 1.0);
    let hh = (ye1 - ye0) / 2.0;
    let z_e = z_w + 1.2;
    let z_r = z_e + hh;
    let outer = prism(&[[ye0, z_w], [ye1, z_w], [ye1, z_e], [cy, z_r], [ye0, z_e]], xe0, xe1);
    let lip_in = dp / 2.0 - T - CLEAR - 1.6;
    let hi = lip_in - 0.2;
    let inner = prism(
        &[[cy - hi, z_w - 0.01], [cy + hi, z_w - 0.01], [cy, z_w + hi]],
        -(w / 2.0 - T - CLEAR - 1.6) + 0.2,
        w / 2.0 - T - CLEAR - 1.6 - 0.2,
    );
    let lip = lip_frame(w, dp, z_w + 0.05, 2.55, T, 1.6, 0.0).translate(0.0, cy, 0.0);
    let mut leaves: Vec<Manifold> = Vec::new();
    let lt = cfg.pick(1.0, 1.2);
    for sgn in [-1.0, 1.0] {
        let e_y = cy + sgn * hh;
        let sdir = v(0.0, -sgn * hh, z_r - z_e);
        let (r, nn) = shingle_frame(sdir, [1.0, 0.0, 0.0], 12.0);
        for j in 0..11 {
            let t = 0.04 + j as f64 / 11.0 * 0.9;
            let n = ((xe1 - xe0) / 3.2) as i64;
            for i in 0..n + 1 {
                let x = xe0 + 0.8 + (i as f64 + 0.5 * modulo(j as f64, 2.0)) * (xe1 - xe0 - 1.6) / n as f64;
                if x > xe1 - 0.8 {
                    continue;
                }
                let p = v(x, e_y, z_e) + sdir * t + nn * 0.25;
                leaves.push(leaf_plate(cfg, r, p, 2.4, 1.5, lt));
            }
        }
    }
    let ridge = chain(
        &linspace(xe0 - 0.6, xe1 + 0.6, 12).map(|x| v(x, cy + 0.3 * (x * 0.4).sin(), z_r + 0.2)).collect::<Vec<_>>(),
        &[1.5],
        cfg.seg(20),
    );
    let mut barge: Vec<Manifold> = Vec::new();
    for xb in [xe0 - 0.2, xe1 + 0.2] {
        for sgn in [-1.0, 1.0] {
            barge.push(chain(
                &[v(xb, cy + sgn * hh, z_e - 0.2), v(xb, cy + sgn * hh * 0.5, z_e + hh * 0.5), v(xb, cy, z_r)],
                &[1.1],
                cfg.seg(16),
            ));
        }
    }
    let antl = antlers(cfg).translate(xe0 - 0.2, cy, z_w + 7.5);
    let roof = diff(&union(&[vec![outer, lip], leaves].concat()), &[inner]);
    let roof = union(&[vec![roof, ridge, antl], barge].concat());
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Riding saddle laid over a rail whose top is at (x, y, z) and which runs along yaw (degrees): seat,
/// raised pommel and cantle, skirt flaps hanging either side, straps and ring stirrups.
fn saddle(cfg: &Cfg, x: f64, y: f64, z: f64, yaw: f64) -> Manifold {
    let sg = cfg.seg(20);
    let ft = cfg.fdm_min(0.9, 1.1);
    let seat = sphere(1.0, sg).scale(4.4, 2.9, 1.3).translate(0.0, 0.0, 0.7);
    let pommel = sphere(1.0, sg).scale(1.2, 1.6, 1.5).translate(3.5, 0.0, 1.6);
    let cantle = sphere(1.0, sg).scale(1.0, 2.7, 1.5).translate(-3.7, 0.0, 1.6);
    let mut parts = vec![seat, pommel, cantle];
    for s in [-1.0, 1.0] {
        let top = bx(-3.4, 3.4, s * 2.4 - ft / 2.0, s * 2.4 + ft / 2.0, 0.2, 0.4);
        let bot = bx(-3.0, 3.0, s * 3.3 - ft / 2.0, s * 3.3 + ft / 2.0, -5.6, -5.4);
        parts.push(hull(&[top, bot]));
        let hr = cfg.r_haft(0.35);
        parts.push(rod(v(0.4, s * 3.0, -2.0), v(0.4, s * 3.9, -7.6), hr, cfg.seg(8)));
        let ring = revolve(&CrossSection::circle(cfg.pick(0.5, 0.55), cfg.seg(12) as i32).translate(1.5, 0.0), cfg.seg(20));
        parts.push(ring.rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, 0.0).translate(0.4, s * 3.95, -8.9));
    }
    union(&parts).rotate(0.0, 0.0, yaw).translate(x, y, z)
}

/// Elk antlers on a skull plate, built facing -X (mounted on the left gable): two beams sweeping up and
/// out with four tines each.
fn antlers(cfg: &Cfg) -> Manifold {
    let r = cfg.r_haft(0.6);
    let skull = sphere(1.0, cfg.seg(20)).scale(1.2, 2.6, 2.0);
    let mut parts = vec![skull];
    for s in [-1.0, 1.0] {
        let beam = vec![
            v(-0.6, s * 1.6, 0.8),
            v(-1.6, s * 4.8, 3.0),
            v(-2.0, s * 7.2, 7.0),
            v(-1.8, s * 8.4, 11.6),
            v(-1.4, s * 7.8, 15.0),
        ];
        parts.push(chain(&beam, &[0.95, 0.85, 0.75, 0.65, r], cfg.seg(12)));
        for (k, [dy, dz]) in [1, 2, 3, 3].into_iter().zip([[-1.6, 3.4], [-2.4, 3.6], [-2.8, 3.0], [1.4, 3.2]]) {
            let p = beam[k as usize];
            parts.push(chain(
                &[p, p + V3([-0.4, s * dy * 0.5, dz * 0.5]), p + V3([-0.9, s * dy, dz])],
                &[0.6, r, r],
                cfg.seg(10),
            ));
        }
    }
    union(&parts)
}
