//!
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::steppe::{cloud_scroll, frame, grass_plate, GP};
use crate::kits::steppe_camp::{
    arrow, arrow_basket, bedroll, big_wheel, polyrod, quiver, sack, standard, wagons_chain, wagons_clip, wagons_rope,
};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, hull, minmax, revolve, rod, section, sphere, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(167);
    let (hx, hy) = (1.5 * G, G);
    // firing positions (25.4 mm bases)
    let fire = vec![[-14.6, 11.2], [14.6, 11.2]];
    let rf = 12.95;
    // left: two-wheeled cart with sacks and a water cask, shafts run under the middle cart
    let (c_l, a_l) = ([-25.6, -9.2], -18.0);
    let (m1, zf1, _, yw1) = cart(cfg, 15.0, 8.4, 5.0, &[0.0], &["wicker", "boss", "wicker"], 6.4, false);
    let z1 = zf1;
    let load1 = vec![
        sack(cfg, -5.4, 1.6, z1, 20.0, 1.0),
        sack(cfg, -5.0, -1.8, z1, -15.0, 1.0),
        sack(cfg, -4.6, 0.6, z1 + 1.3, 80.0, 0.9),
        cask(cfg, 3.2, 0.0, z1, 6.6, 2.2),
    ];
    let cart1 = union(&[vec![m1], load1].concat()).rotate(0.0, 0.0, a_l).translate(c_l[0], c_l[1], 0.0);
    // middle: four-wheeled cart with rolled felts, folded lattice walls and roof poles
    let (c_m, a_m) = ([0.0, -13.6], 0.0);
    let (m2, zf2, zax2, yw2) = cart(cfg, 20.0, 9.0, 5.0, &[-6.4, 6.4], &["boss", "wicker", "scroll", "wicker"], 11.0, false);
    let z2 = zf2;
    let load2 = vec![
        felt_bale(cfg, -6.0, 0.0, z2, 8.0, 1.9, 90.0),
        felt_bale(cfg, -2.4, 0.0, z2, 8.0, 1.9, 90.0),
        felt_bale(cfg, -4.1, 0.0, z2 + 3.2, 7.6, 1.8, 90.0),
        lattice_bundle(cfg, 4.6, 0.0, z2, 8.4, 7.6, 4, 0.0),
        lattice_bundle(cfg, 4.6, 0.0, z2 + 1.9, 8.4, 7.2, 4, 4.0),
        pole_bundle(cfg, -3.0, 13.4, 1.8, z2 + 3.4, 7),
    ];
    let cart2 = union(&[vec![m2], load2].concat()).translate(c_m[0], c_m[1], 0.0);
    // right: two-wheeled cart with a felt-covered load, shafts on a forked prop
    let (c_r, a_r) = ([24.4, -9.4], 18.0);
    let (m3, zf3, _, yw3) = cart(cfg, 14.0, 8.4, 5.0, &[0.0], &["scroll", "wicker", "boss"], 4.6, true);
    let z3 = zf3;
    let load3 = vec![covered_load(cfg, 12.4, 7.2, z3)];
    let cart3 = union(&[vec![m3], load3].concat()).rotate(0.0, 0.0, a_r).translate(c_r[0], c_r[1], 0.0);
    let mut parts = vec![cart1, cart2, cart3];
    // wheels chained (left to middle) and roped (middle to right) on the outer side
    let zax = zax2;
    let pa = xf([2.6, -yw1, zax + 1.0], a_l, c_l);
    let pb = xf([-6.4 - 2.6, -yw2, zax + 1.0], a_m, c_m);
    parts.push(wagons_chain(cfg, V3(pa), V3(pb), 1.6, 1.0));
    let pc = xf([6.4 + 2.6, -yw2, zax + 1.0], a_m, c_m);
    let pd = xf([-2.6, -yw3, zax + 1.0], a_r, c_r);
    parts.push(wagons_rope(cfg, pc, pd, 1.4));
    // arrows stuck in the shields and in the grass in front
    for (c_, a, xl) in [(c_l, a_l, -2.5), (c_m, a_m, -2.0), (c_m, a_m, 7.2), (c_r, a_r, 2.4)] {
        let yl = -(9.0 / 2.0 + 0.6 + 1.1);
        let hd = xf([xl, yl - 0.6, 15.6], a, c_);
        let tl = xf([xl + 1.2, yl - 4.4, 19.0], a, c_);
        parts.push(arrow(cfg, tl, hd, 0.8));
    }
    for [x, y, dx] in [[-31.0, -20.6, 1.0], [-8.0, -21.6, -1.0], [9.5, -21.6, 1.0], [31.5, -19.0, -1.0]] {
        parts.push(arrow(cfg, [x + dx * 3.6, y - 1.6, GP + 6.4], [x, y, GP + 0.6], 0.8));
    }
    // inside the arc: an arrow basket, a standard with an eagle banner, a quiver against the middle cart
    parts.push(arrow_basket(cfg, 0.0, -2.6, GP, &mut rng));
    parts.push(standard(cfg, 0.0, 21.4, GP, 38.0, &mut rng, Some([5.6, 10.0])));
    parts.push(quiver(cfg, -6.0, -5.2, GP - 0.3, 6.4, [-16.0, 0.0, 0.0], 0.0));
    let carts = union(&parts);
    let keep = &(&(&union(&fire.iter().copied().map(|[x, y]| cyl(x, y, -1.0, rf, 40.0, 64)).collect::<Vec<_>>())
        + &bx(-hx, hx, -hy, -2.0, -1.0, 40.0))
        + &cyl(0.0, 21.4, -1.0, 3.0, 50.0, 16))
        + &cyl(0.0, -2.6, -1.0, 3.0, 50.0, 16);
    let keep = &keep
        + &union(
            &[c_l, c_r]
                .into_iter()
                .map(|c| bx(c[0] - 13.0, c[0] + 13.0, c[1] - 11.0, c[1] + 11.0, -1.0, 40.0))
                .collect::<Vec<_>>(),
        );
    let mut plate = grass_plate(
        cfg,
        hx,
        hy,
        &mut rng,
        &keep,
        10,
        2,
        &[[0.0, 9.0, 2.6, 6.0]],
        &[[-37.0, -16.5, -37.0, 6.0], [37.0, -2.0, 37.0, 20.0]],
    );
    // firing positions: two flat 25.9 mm discs sunk 0.3 mm, ringed by a raised edge of trodden earth
    let rim = cfg.pick(0.8, 1.2);
    let mut pos: Vec<Manifold> = Vec::new();
    for [x, y] in fire.iter().copied() {
        plate = &plate - &cyl(x, y, GP - 0.3, rf, 1.0, cfg.seg(96));
        pos.push(&cyl(x, y, GP - 0.35, rf + rim, 0.6, cfg.seg(96)) - &cyl(x, y, GP - 1.0, rf, 3.0, cfg.seg(96)));
    }
    let base = wagons_clip(&union(&[vec![plate, carts], pos].concat()), hx, hy);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

/// Round shield, back face on y = 0 and front facing -Y, centerd on the origin: 'wicker' (coiled
/// rings round a boss, a bound rim), 'scroll' (hide with a rim and a painted cloud scroll) or 'boss'
/// (hide with a rim, an iron boss and four straps riveted across the face).
fn round_shield(cfg: &Cfg, r: f64, kind: &str) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let sg = cfg.seg(40);
    let mut parts = vec![cyl(0.0, 0.0, 0.0, r, t, sg)];
    if kind == "wicker" {
        let cr = cfg.pick(0.32, 0.5);
        let mut rr = r - cr * 1.2;
        while rr > 1.3 {
            parts.push(revolve(&CrossSection::circle(cr, 10 as i32).translate(rr, 0.0), sg).translate(0.0, 0.0, t - cr * 0.3));
            rr -= cr * 2.0;
        }
        parts.push(revolve(&CrossSection::circle(t * 0.5, 10 as i32).translate(r - t * 0.3, 0.0), sg).translate(
            0.0,
            0.0,
            t * 0.5,
        ));
        parts.push(sphere(1.05, 16).scale(1.0, 1.0, 0.65).translate(0.0, 0.0, t));
    } else {
        let rw = cfg.pick(0.7, 1.1);
        parts.push(&cyl(0.0, 0.0, t - 0.1, r, cfg.pick(0.4, 0.5), sg) - &cyl(0.0, 0.0, 0.0, r - rw, 5.0, sg));
        if kind == "scroll" {
            let fr = frame(v(0.0, 0.0, t), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
            parts.push(cloud_scroll(cfg, &fr, (r - rw) * 1.5, Some(cfg.pick(1.0, 0.7))));
        } else {
            let sw = cfg.pick(0.7, 1.1);
            for a in [45.0, 135.0] {
                parts.push(bx(-(r - rw * 0.5), r - rw * 0.5, -sw / 2.0, sw / 2.0, t - 0.1, t + 0.35).rotate(0.0, 0.0, a));
            }
            for k in 0..4 {
                let a = (45.0 + 90.0 * k as f64).to_radians();
                parts.push(sphere(cfg.pick(0.45, 0.6), 10).scale(1.0, 1.0, 0.7).translate(
                    (r - rw - 0.5) * a.cos(),
                    (r - rw - 0.5) * a.sin(),
                    t + 0.3,
                ));
            }
            parts.push(sphere(1.25, 20).scale(1.0, 1.0, 0.75).translate(0.0, 0.0, t + 0.2));
            parts.push(cyl(0.0, 0.0, t - 0.1, 1.6, 0.4, 24));
        }
    }
    union(&parts).rotate(90.0, 0.0, 0.0)
}

/// Cart along X (local), outer side -Y, centerd on the origin: plank bed L x W on axles at the X
/// offsets `axles`, wheels of radius r outside the bed, slatted side rails and tailboards, and on
/// the outer side a raised screen (posts, a mid rail and a top rail) with round shields of the given
/// kinds hung on it, overlapping. pole > 0 adds a drawbar (two axles) or a pair of shafts (one axle)
/// reaching that far past the +X end, down to the grass or (prop) onto a forked prop.
/// Returns (solid, height of the bed floor, height of the axle, offset of the wheel plane).
fn cart(
    cfg: &Cfg,
    l: f64,
    big_w: f64,
    r: f64,
    axles: &[f64],
    shields: &[&'static str],
    pole: f64,
    prop: bool,
) -> (Manifold, f64, f64, f64) {
    let w = cfg.pick(1.4, 1.6);
    let zw = GP - 0.4;
    let zax = zw + r;
    let ar = cfg.pick(0.6, 0.7);
    // clear of the wheel naves
    let zb = zax + 1.7;
    let bt = cfg.pick(1.0, 1.2);
    let zf = zb + bt;
    let hb = 3.0;
    let yw = big_w / 2.0 + 1.3 + w / 2.0;
    let pw = cfg.pick(0.8, 1.2);
    let zs = 20.4;
    let mut parts = vec![bx(-l / 2.0, l / 2.0, -big_w / 2.0, big_w / 2.0, zb, zf)];
    let cuts = arange(-big_w / 2.0 + 1.8, big_w / 2.0 - 1.0, 1.8)
        .into_iter()
        .map(|y| bx(-l / 2.0 - 1.0, l / 2.0 + 1.0, y - 0.15, y + 0.15, zf - 0.25, zf + 1.0))
        .collect::<Vec<_>>();
    parts[0] = &parts[0] - &union(&cuts);
    for xa in axles.iter().copied() {
        parts.push(bx(xa - 0.9, xa + 0.9, -big_w / 2.0 + 0.3, big_w / 2.0 - 0.3, zax - 0.2, zb + 0.1));
        parts.push(cyl_y(xa, zax, ar, -yw - w * 1.05, yw + w * 1.05, 12));
        for sy in [-1.0, 1.0] {
            parts.push(big_wheel(cfg, xa, sy * yw, zw, r, w, 8));
        }
    }
    for sy in [-1.0, 1.0] {
        let y = sy * (big_w / 2.0 - pw / 2.0);
        parts.push(bx(-l / 2.0, l / 2.0, y - pw / 2.0, y + pw / 2.0, zf + hb - pw, zf + hb));
        for xk in linspace(-l / 2.0 + pw / 2.0, l / 2.0 - pw / 2.0, ((l / 3.2) as i64).max(3) as usize) {
            parts.push(bx(xk - pw / 2.0, xk + pw / 2.0, y - pw / 2.0, y + pw / 2.0, zf - 0.1, zf + hb));
        }
    }
    for sx in [-1.0, 1.0] {
        let x = sx * (l / 2.0 - pw / 2.0);
        parts.push(bx(x - pw / 2.0, x + pw / 2.0, -big_w / 2.0, big_w / 2.0, zf - 0.1, zf + hb * 0.6));
    }
    // shield screen on the outer side
    let ys = -big_w / 2.0 - pw / 2.0;
    let xs = linspace(-l / 2.0 + pw / 2.0, l / 2.0 - pw / 2.0, shields.len() + 1).collect::<Vec<_>>();
    for xk in xs.iter().copied() {
        parts.push(bx(xk - pw / 2.0, xk + pw / 2.0, ys - pw / 2.0, ys + pw / 2.0, zb - 0.1, zs));
    }
    parts.push(bx(-l / 2.0, l / 2.0, ys - pw / 2.0, ys + pw / 2.0, zs - pw - 0.2, zs));
    parts.push(bx(-l / 2.0, l / 2.0, ys - pw / 2.0, ys + pw / 2.0, 14.6, 14.6 + pw));
    let rs = (l / shields.len() as f64 * 0.72).min(3.7);
    for (i, kind) in shields.iter().copied().enumerate() {
        let xc = (xs[i] + xs[i + 1]) / 2.0;
        let yo = ys - pw / 2.0 - (if i % 2 != 0 { 0.0 } else { 1.0 });
        let sh = round_shield(cfg, rs, kind).rotate(7.0, 0.0, 0.0).translate(xc, yo, zs - 1.0 - rs);
        let sw = cfg.pick(0.9, 1.2);
        let strap = bx(xc - sw / 2.0, xc + sw / 2.0, yo - 0.4, ys + pw / 2.0, zs - pw - 0.6, zs + cfg.pick(0.5, 0.7));
        parts.extend([sh, strap]);
    }
    if pole > 0.0 {
        if axles.len() > 1 {
            let rp = cfg.r_haft(cfg.pick(0.7, 0.8));
            parts.push(rod(v(axles[axles.len() - 1], 0.0, zax), v(l / 2.0 + pole, 0.0, GP + rp - 0.25), rp, 12));
        } else {
            let sr = cfg.r_haft(cfg.pick(0.55, 0.65));
            let ze = if prop { GP + 3.4 } else { GP + sr - 0.25 };
            for sy in [-1.0, 1.0] {
                parts.push(rod(
                    v(l / 2.0 - 1.0, sy * (big_w / 2.0 - 0.6), zb + 0.2),
                    v(l / 2.0 + pole, sy * (big_w / 2.0 - 1.4), ze),
                    sr,
                    10,
                ));
            }
            if prop {
                let xe = l / 2.0 + pole - 0.6;
                parts.push(cyl_y(xe, ze, sr, -(big_w / 2.0 - 1.0), big_w / 2.0 - 1.0, 10));
                for sy in [-1.0, 1.0] {
                    parts.push(rod(v(xe, sy * 0.8, ze), v(xe + 1.6, sy * 2.2, GP - 0.1), cfg.r_haft(0.5), 8));
                }
            }
        }
    }
    (union(&parts), zf, zax, yw)
}

/// Water cask lying along X on two chocks: bulged staves with stave grooves (resin) and hoops.
fn cask(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64) -> Manifold {
    let sg = cfg.seg(32);
    let prof = vec![[0.0, -l / 2.0], [r * 0.86, -l / 2.0], [r, -l / 4.0], [r, l / 4.0], [r * 0.86, l / 2.0], [0.0, l / 2.0]];
    let mut m = revolve(&section(&prof), sg);
    for zh in [-l / 2.0 + 0.7, -l / 4.0, l / 4.0, l / 2.0 - 0.7] {
        let rh = if zh.abs() <= l / 4.0 { r } else { r * 0.92 };
        let hw = cfg.pick(0.65, 1.05);
        m = &m + &cyl(0.0, 0.0, zh - hw / 2.0, rh + 0.25, hw, sg);
    }
    if !cfg.fdm {
        m = &m
            - &union(
                &(0..12)
                    .map(|k| {
                        bx(r - 0.25, r + 1.0, -0.15, 0.15, -l / 2.0 + 1.2, l / 2.0 - 1.2).rotate(
                            0.0,
                            0.0,
                            360.0 * k as f64 / 12.0,
                        )
                    })
                    .collect::<Vec<_>>(),
            );
    }
    let m = m.rotate(0.0, 90.0, 0.0).translate(x, y, z + r - 0.4);
    let chocks = [-1.0, 1.0]
        .into_iter()
        .map(|sx| bx(x + sx * l / 4.0 - 0.6, x + sx * l / 4.0 + 0.6, y - r * 0.8, y + r * 0.8, z - 0.1, z + 0.9))
        .collect::<Vec<_>>();
    let bung = cyl(x, y, z + 2.0 * r - 0.7, 0.55, 0.8, 12);
    union(&[vec![m, bung], chocks].concat())
}

/// Rolled felt bale bound with three cords, settled 0.4 mm into what it lies on (below the plank joints).
fn felt_bale(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64, ang: f64) -> Manifold {
    bedroll(cfg, x, y, z - 0.4, l, r, ang)
}

/// Folded tent lattice wall: a bundle of crossing laths lying flat, L long by H wide, two layers
/// clipped to a frame of edge laths, tied with two cords.
fn lattice_bundle(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, h: f64, n: i64, ang: f64) -> Manifold {
    let lr = cfg.pick(0.38, 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    let pitch = l / n as f64;
    for k in -n - 1..n + 2 {
        let x0 = -l / 2.0 + k as f64 * pitch;
        for [sgn, zz] in [[1.0, lr * 0.7], [-1.0, lr * 2.3]] {
            // part of the lath over the length
            let [e0, e1] = minmax((-l / 2.0 - x0) / (sgn * h), (l / 2.0 - x0) / (sgn * h));
            let (t0, t1) = (e0.max(0.0), e1.min(1.0));
            if t1 - t0 < 0.05 {
                continue;
            }
            parts.push(rod(
                v(x0 + sgn * h * t0, -h / 2.0 + h * t0, z + zz),
                v(x0 + sgn * h * t1, -h / 2.0 + h * t1, z + zz),
                lr,
                10,
            ));
        }
    }
    let ew = lr * 1.7;
    let zt = z + lr * 3.6;
    parts.extend([
        bx(-l / 2.0, l / 2.0, -h / 2.0 - 0.1, -h / 2.0 + ew, z - 0.1, zt),
        bx(-l / 2.0, l / 2.0, h / 2.0 - ew, h / 2.0 + 0.1, z - 0.1, zt),
        bx(-l / 2.0 - 0.1, -l / 2.0 + ew, -h / 2.0, h / 2.0, z - 0.1, zt),
        bx(l / 2.0 - ew, l / 2.0 + 0.1, -h / 2.0, h / 2.0, z - 0.1, zt),
    ]);
    let cr = cfg.pick(0.42, 0.55);
    for xb in [-l / 4.0, l / 4.0] {
        let ov = cfg.pick(0.35, 0.8);
        parts.push(bx(xb - cr, xb + cr, -h / 2.0 - ov, h / 2.0 + ov, z - 0.1, zt + 0.3));
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Bundle of tent roof poles along X, tied with two cords.
fn pole_bundle(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, n: i64) -> Manifold {
    let pr = cfg.pick(0.45, 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    let offs = [
        vec![[0.0, 0.0]],
        (0..n - 1)
            .map(|k| [(2.0 * PI * k as f64 / 6.0).cos() * pr * 2.0, (2.0 * PI * k as f64 / 6.0).sin() * pr * 2.0])
            .collect::<Vec<_>>(),
    ]
    .concat();
    for (i, [oy, oz]) in offs.iter().copied().enumerate() {
        let d = 0.6 * modulo(i as f64 * 37.0, 5.0) / 5.0;
        parts.push(cyl_x(y + oy, z + pr * 3.0 + oz, pr, x0 + d, x1 - d * 0.5, 10));
    }
    let cr = pr * 3.0 + cfg.pick(0.35, 0.5);
    for xb in [x0 + (x1 - x0) * 0.25, x0 + (x1 - x0) * 0.7] {
        let cw = cfg.pick(0.4, 0.55);
        parts.push(cyl_x(y, z + pr * 3.0, cr, xb - cw, xb + cw, 16));
    }
    union(&parts)
}

/// Load under a felt cover: a rounded hump with draped edges and seams, lashed with crossing ropes.
fn covered_load(cfg: &Cfg, l: f64, w: f64, z: f64) -> Manifold {
    let s = sphere(1.0, 24);
    let h = 4.6;
    let hump = hull(
        &[-1.0, 1.0]
            .into_iter()
            .map(|sx| s.scale(1.8, w / 2.0 - 0.4, h).translate(sx * (l / 2.0 - 2.2), 0.0, z))
            .collect::<Vec<_>>(),
    );
    let hump = &hump ^ &bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, z - 0.6, z + 20.0);
    let mut parts = vec![hump];
    let rr = cfg.pick(0.4, 0.6);
    // crossing lashings over the top
    for [x0, x1] in [[-l / 2.0 + 1.2, l / 2.0 - 1.2], [l / 2.0 - 1.2, -l / 2.0 + 1.2]] {
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 11) {
            let xx = x0 + (x1 - x0) * t;
            let yy = -w / 2.0 + 0.6 + (w - 1.2) * t;
            let zz = if yy.abs() < w / 2.0 - 0.4 {
                z + h * (1.0 - (yy / (w / 2.0 - 0.4)).powi(2)).max(0.0).sqrt() * 0.98
            } else {
                z + 0.5
            };
            pts.push(v(xx, yy, zz + rr * 0.3));
        }
        parts.push(polyrod(&pts, rr, 10));
    }
    // cords round the load
    for xb in [-l / 4.0, l / 4.0] {
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(-1.0, 1.0, 11) {
            let yy = t * (w / 2.0 - 0.45);
            pts.push(v(xb, yy, z + h * (1.0 - (yy / (w / 2.0 - 0.4)).powi(2)).max(0.0).sqrt() * 0.98 + rr * 0.3));
        }
        parts.push(polyrod(&pts, rr, 10));
    }
    // felt panel seams
    if !cfg.fdm {
        for xs in [-l / 6.0, l / 6.0 + 1.0] {
            parts[0] = &parts[0] - &bx(xs - 0.15, xs + 0.15, -w, w, z + 1.0, z + 20.0);
        }
    }
    union(&parts)
}

/// Point p (local) rotated by ang degrees about Z and moved to c = (x, y).
fn xf(p: [f64; 3], ang: f64, c: [f64; 2]) -> [f64; 3] {
    let a = ang.to_radians();
    let [x, y, z] = p;
    [c[0] + x * a.cos() - y * a.sin(), c[1] + x * a.sin() + y * a.cos(), z]
}
