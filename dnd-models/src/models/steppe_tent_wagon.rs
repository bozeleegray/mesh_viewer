//!
use crate::geom::{modulo, v, V3};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, GP};
use crate::kits::steppe_camp::{
    bedroll, big_wheel, chest, felt_roof, felt_rug, polyrod, roof_profile, rope_coil, saddle_blanket, standard, tent_wall,
    wagons_clip, wagons_rope,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, hull, revolve, rod, sphere, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(166);
    let (hx, hy) = (1.5 * G, G);
    let (r, hw, dw, dh) = (19.0, 33.8, 12.0, 30.2);
    let ri = r - T;
    // tent center on X
    let xc = 1.5;
    // wheel radius
    let wr = 8.5;
    // wheel bottom (sits in a 0.3 mm rut)
    let zw = GP - 0.4;
    let zax = zw + wr;
    // deck top
    let zd = 14.0;
    let dz = zd - GP;
    // front and rear axles
    let (xa0, xa1) = (xc - 12.5, xc + 12.5);
    let yw = 22.3;
    // deck
    let (x0d, x1d, yd) = (-21.0, 26.5, 20.0);
    let ww = cfg.pick(1.6, 1.8);
    // tent frame (door at -Y, floor at GP) -> wagon (door at +X, floor at zd)
    let place = |m: &Manifold| -> Manifold { m.translate(0.0, 0.0, dz).rotate(0.0, 0.0, 90.0).translate(xc, 0.0, 0.0) };
    // tent wall and its contents (tent frame)
    let [wall, _] = tent_wall(cfg, r, hw, dw, dh, 6, &[0.22, 0.52, 0.82], true);
    let z = GP;
    let inside = vec![
        chest(cfg, 0.0, 12.4, z, 8.0, 3.6, 4.6, 0.0, "horse"),
        bedroll(cfg, -12.0, 5.0, z - 0.25, 7.0, 1.3, 62.0),
        bedroll(cfg, 12.0, 5.0, z - 0.25, 7.0, 1.3, -62.0),
        felt_rug(cfg, -6.5, 6.5, -9.0, 8.0, z, true),
        saddle_blanket(cfg, -11.2, -6.5, z, 4.6, 3.6, -35.0),
        rope_coil(cfg, 11.4, -6.8, z - 0.15, 1.4, 3),
    ];
    let tent = place(&union(&[vec![wall], inside].concat()));
    // deck: planks with joints, carved side boards, a dashboard at the front, a railed porch at the rear
    let bt = 1.6;
    let deck = bx(x0d, x1d, -yd, yd, zd - bt, zd);
    let mut cuts = arange(-yd + 3.3, yd - 1.0, 3.3)
        .into_iter()
        .map(|y| bx(x0d - 1.0, x1d + 1.0, y - 0.15, y + 0.15, zd - 0.25, zd + 1.0))
        .collect::<Vec<_>>();
    // staggered butt joints
    for (i, y) in arange(-yd, yd, 3.3).into_iter().enumerate() {
        let xj = x0d + 9.0 + modulo(i as f64, 3.0) * 5.5;
        cuts.push(bx(xj - 0.15, xj + 0.15, y + 0.15, y + 3.15, zd - 0.25, zd + 1.0));
    }
    // no joints under the tent
    let deck = &deck - &(&union(&cuts) - &cyl(xc, 0.0, zd - 2.0, r + 0.8, 4.0, cfg.seg(96)));
    let mut parts = vec![deck];
    let fb = cfg.pick(0.9, 1.1);
    // side boards with a cloud scroll between the wheels
    for sy in [-1.0, 1.0] {
        parts.push(bx(x0d, x1d, (sy * yd).min(sy * (yd + fb)), (sy * yd).max(sy * (yd + fb)), zd - 3.4, zd + 0.2));
        let yo = sy * (yd + fb);
        parts.push(cloud_scroll(
            cfg,
            &frame(v(xc, yo, zd - 1.4), if sy > 0.0 { v(-sy, 0.0, 0.0) } else { v(1.0, 0.0, 0.0) }, v(0.0, 0.0, 1.0)),
            6.2,
            Some(cfg.pick(1.0, 0.7)),
        ));
        // iron corner straps
        for xr in [x0d + 1.6, x1d - 1.6] {
            parts.push(bx(xr - 0.6, xr + 0.6, yo.min(yo + sy * 0.3), yo.max(yo + sy * 0.3), zd - 3.0, zd + 0.2));
        }
    }
    // front dashboard with an eagle, rear fascia with scrolls
    parts.push(bx(x0d - fb, x0d + 0.4, -yd - fb, yd + fb, zd - 3.0, zd + 4.4));
    parts.push(eagle_relief(cfg, &frame(v(x0d - fb, 0.0, zd + 0.8), v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0)), 11.0, None));
    for sy in [-1.0, 1.0] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(x0d - fb, sy * 13.0, zd + 0.8), v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0)),
            6.0,
            Some(cfg.pick(1.0, 0.7)),
        ));
    }
    parts.push(bx(x1d - 0.4, x1d + fb, -yd - fb, yd + fb, zd - 3.0, zd + 0.2));
    for sy in [-1.0, 1.0] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(x1d + fb, sy * 13.5, zd - 1.4), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)),
            6.0,
            Some(cfg.pick(1.0, 0.7)),
        ));
    }
    // porch rails: two turned posts each side with a top rail running into the tent wall
    let pr = cfg.r_haft(cfg.pick(0.6, 0.7));
    for sy in [-1.0, 1.0] {
        let yy = sy * (yd - 1.0);
        for xp in [x1d - 0.9, x1d - 4.6] {
            parts.extend([cyl(xp, yy, zd - 0.1, pr, 7.0, 12), sphere(pr * 1.5, 12).translate(xp, yy, zd + 7.2)]);
        }
        let rt = cfg.pick(1.0, 1.2);
        parts.push(bx(xc + 14.0, x1d - 0.4, yy - 0.5, yy + 0.5, zd + 6.6 - rt, zd + 6.6));
        parts.push(bx(x1d - 5.2, x1d - 0.4, yy - 0.5, yy + 0.5, zd + 2.6, zd + 2.6 + rt));
    }
    // undercarriage: sills, bolsters, axles, wheels
    for sy in [-1.0, 1.0] {
        parts.push(bx(x0d + 1.0, x1d - 1.0, sy * 12.0 - 1.0, sy * 12.0 + 1.0, zd - bt - 1.6, zd - bt + 0.1));
    }
    let ar = cfg.pick(0.9, 1.0);
    for xa in [xa0, xa1] {
        parts.push(bx(xa - 1.2, xa + 1.2, -yd + 1.0, yd - 1.0, zax - 0.3, zd - bt + 0.1));
        parts.push(cyl_y(xa, zax, ar, -yw - ww * 1.1, yw + ww * 1.1, 16));
        for sy in [-1.0, 1.0] {
            parts.push(big_wheel(cfg, xa, sy * yw, zw, wr, ww, 10));
        }
    }
    // tar bucket hanging from the rear axle
    parts.extend([
        cone(xa1 + 2.2, 6.0, zax - 5.4, 1.1, 1.3, 2.4, 20),
        rod(v(xa1 + 2.2, 6.0, zax - 3.0), v(xa1 + 0.4, 6.0, zax), cfg.pick(0.3, 0.45), 8),
    ]);
    // drawbar with hounds, resting on two ox yokes
    let rd = cfg.r_haft(cfg.pick(0.85, 1.0));
    let (xt, zt) = (-35.6, GP + 4.6);
    let p_root = [xa0 + 1.0, 0.0, zax];
    parts.push(rod(V3(p_root), v(xt, 0.0, zt), rd, 14));
    let rw = cfg.pick(0.35, 0.5);
    parts.push(revolve(&CrossSection::circle(rw, 8 as i32).translate(rd + rw * 0.4, 0.0), 20).rotate(0.0, 90.0, 0.0).translate(
        xt + 0.6,
        0.0,
        zt,
    ));
    let zdb = |x: f64| -> f64 { zt + (zax - zt) * (x - xt) / (p_root[0] - xt) };
    for sy in [-1.0, 1.0] {
        parts.push(rod(v(xa0 + 0.5, sy * 9.0, zax), v(xa0 - 9.0, 0.0, zdb(xa0 - 9.0)), cfg.r_haft(cfg.pick(0.6, 0.7)), 12));
    }
    for xy in [-33.8, -25.0] {
        parts.push(ox_yoke(cfg, xy, zdb(xy), 13.0, 7.0));
    }
    // rear steps: two stringers and four treads down to the grass, with a hand rope
    let sw = 5.6;
    let tt = cfg.pick(0.9, 1.1);
    let run = 1.9;
    for sy in [-1.0, 1.0] {
        let y = sy * sw;
        parts.push(hull(&[
            bx(x1d - 0.4, x1d + 0.6, y - 0.55, y + 0.55, zd - 3.0, zd + 0.3),
            bx(x1d + 4.0 * run - 0.2, x1d + 4.0 * run + 0.9, y - 0.55, y + 0.55, GP - 0.1, GP + 1.6),
        ]));
    }
    for k in 1..5 {
        let zk = zd - 2.4 * k as f64;
        parts.push(bx(x1d + (k as f64 - 1.0) * run - 0.3, x1d + k as f64 * run + 0.3, -sw + 0.3, sw - 0.3, zk - tt, zk));
    }
    parts.push(wagons_rope(cfg, [x1d - 0.9, -(yd - 1.0), zd + 7.0], [x1d + 4.0 * run + 0.4, -sw - 0.9, GP + 2.6], 1.6));
    parts.push(cyl(x1d + 4.0 * run + 0.4, -sw - 0.9, GP - 0.2, cfg.r_haft(0.55), 3.0, 10));
    // standard at the front corner of the deck
    parts.push(standard(cfg, x0d + 1.2, -(yd - 1.4), zd, 30.0, &mut rng, None));
    let wagon = union(&parts);
    // grass plate with wheel ruts behind the wagon and ox tracks ahead
    let ruts = union(
        &[-1.0, 1.0]
            .into_iter()
            .map(|sy| bx(xa0, hx + 1.0, sy * yw - 1.0, sy * yw + 1.0, GP - 0.3, GP + 1.0))
            .collect::<Vec<_>>(),
    );
    let keep = &(&(&bx(x0d - 2.0, x1d + 9.0, -yw - 2.5, yw + 2.5, -1.0, 80.0) + &bx(-38.0, x0d, -15.5, 15.5, -1.0, 40.0))
        + &ruts)
        + &cyl(x1d + 4.0 * run + 0.4, -sw - 0.9, -1.0, 2.0, 10.0, 16);
    let plate = grass_plate(
        cfg,
        hx,
        hy,
        &mut rng,
        &keep,
        16,
        3,
        &[[-30.0, 19.5, 4.5, 3.0], [33.0, 0.0, 3.0, 6.0]],
        &[[-37.0, -20.5, -26.0, -18.0], [-36.5, 20.8, -27.0, 18.5]],
    );
    let plate = &plate - &ruts;
    let base = wagons_clip(&union(&[plate, wagon, tent]), hx, hy);
    let zt_l = GP + hw;
    let prof = roof_profile(ri, zt_l, 4.6, [55.0, 45.0], None);
    let (roof, _, _) = felt_roof(cfg, ri, r, zt_l, &prof, 2.0, 1.4, 8, 20, 6, true);
    Ok(Built { pieces: vec![("base", base), ("roof", wagons_clip(&place(&roof), hx, hy))], info: Vec::new() })
}

/// Ox yoke across Y over a drawbar whose axis is at height zdb: a shaped beam (upturned tips, a
/// hump at the middle, wide over the necks), two U-shaped bows at y = +-neck reaching down to the
/// grass, keys through the bow ends and an iron ring round the drawbar under the hump.
fn ox_yoke(cfg: &Cfg, x: f64, zdb: f64, span: f64, neck: f64) -> Manifold {
    let rd = cfg.r_haft(cfg.pick(0.85, 1.0));
    let wr = cfg.pick(0.38, 0.5);
    let rr = rd + 0.35 + wr;
    let zr = zdb + rr + wr + 0.75;
    let ys = vec![-span, -neck - 3.0, -neck, -neck + 3.0, 0.0, neck - 3.0, neck, neck + 3.0, span];
    let dz = vec![0.9, 0.15, 0.0, 0.2, 0.45, 0.2, 0.0, 0.15, 0.9];
    let rr_b = vec![0.65, 0.95, 1.1, 1.0, 1.15, 1.0, 1.1, 0.95, 0.65];
    let s = sphere(1.0, 16);
    let el = ys
        .iter()
        .copied()
        .zip(dz.iter().copied())
        .zip(rr_b.iter().copied())
        .map(|((y, d), r)| s.scale(r * 1.0, r * 1.1, r * 0.9).translate(x, y, zr + d))
        .collect::<Vec<_>>();
    let mut parts = el.windows(2).map(|w| (&w[0], &w[1])).map(|(a, b)| hull(&[a.clone(), b.clone()])).collect::<Vec<_>>();
    // knob tips
    for sy in [-1.0, 1.0] {
        parts.push(sphere(0.75, 12).translate(x, sy * (span + 0.3), zr + 1.2));
    }
    let br = cfg.r_haft(cfg.pick(0.5, 0.6));
    let bw = 2.4;
    let zc = GP - 0.15 + br + bw;
    let kr = cfg.pick(0.3, 0.58);
    for c in [-neck, neck] {
        let mut pts = vec![v(x, c - bw, zr + 1.6), v(x, c - bw, zc)];
        for i in 1..12 {
            let t = PI + PI * i as f64 / 12.0;
            pts.push(v(x, c + bw * t.cos(), zc + bw * t.sin()));
        }
        pts.extend([v(x, c + bw, zc), v(x, c + bw, zr + 1.6)]);
        parts.push(polyrod(&pts, br, 10));
        // bow keys above the beam
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x - 1.0, c + sy * bw, zr + 1.25), v(x + 1.0, c + sy * bw, zr + 1.25), kr, 8));
        }
    }
    let ring = revolve(&CrossSection::circle(wr, 10 as i32).translate(rr, 0.0), 24).rotate(0.0, 90.0, 0.0);
    parts.push(ring.translate(x, 0.0, zdb));
    // staple from the ring to the beam
    parts.push(bx(x - 0.45, x + 0.45, -0.5, 0.5, zdb + rr - 0.2, zr));
    union(&parts)
}
