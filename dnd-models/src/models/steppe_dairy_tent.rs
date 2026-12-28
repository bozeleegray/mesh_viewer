//!
use crate::geom::v;
use crate::kits::desert::lip_gap;
use crate::kits::steppe::{cloud_scroll, frame, grass_plate, Frame, GP};
use crate::kits::steppe_camp::{
    bowl, bucket, felt_roof, felt_rug, hearth_ring, horses_clip, horses_lashing, horses_ring, horses_rope, loft, low_table,
    pot_tripod, roof_profile, tent, tether,
};
use crate::kits::village::{bx, cone, cyl, cyl_x, jar, linspace_open, make_room, rod, sphere, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(179);
    let hp = G;
    let (cx, cy) = (5.0, 5.0);
    let z = GP;
    let zt_ = z + 2.8;
    let inside = vec![
        hearth_ring(cfg, 0.0, 0.0, z, 2.6, &mut rng, 8),
        pot_tripod(cfg, 0.0, 0.0, z, 8.0, 2.0),
        milk_skin(cfg, -9.4, 1.0, z, 90.0),
        churn(cfg, 9.8, 3.4, z, 2.3, 8.4),
        ladle_rack(cfg, 13.0, z, 6.2),
        low_table(cfg, 0.0, 9.6, z, 9.0, 4.0, 2.8, 0.0),
        jar(cfg, -3.0, 9.8, zt_, 1.1, 3.4, false),
        jar(cfg, -0.4, 10.0, zt_, 0.9, 2.8, false),
        bowl(cfg, 2.0, 9.2, zt_, 1.0, 0.8),
        bowl(cfg, 3.4, 10.4, zt_, 0.8, 0.7),
        jar(cfg, 9.0, 9.0, z, 2.0, 6.4, false),
        jar(cfg, -9.0, 9.6, z, 1.9, 5.8, false),
        jar(cfg, -5.6, 12.2, z, 1.4, 4.4, false),
        bucket(cfg, 9.6, -2.6, z, 1.6, 3.0),
        stool(cfg, 10.2, -7.4, z, 1.7, 3.0),
        felt_rug(cfg, -4.0, 4.0, -12.6, -5.0, z, true),
    ];
    let (tent_, keep, ri, zt) = tent(cfg, cx, cy, &inside, 18.4, 33.5, 12.0, 30.2);
    let foal = tether(cfg, -12.0, 12.0, 0.0).rotate(0.0, 0.0, 90.0).translate(-20.4, 8.6, 0.0);
    let outside = vec![
        milking_stand(cfg, -15.6, -19.6, GP, &mut rng),
        stool(cfg, -13.6, -13.4, GP, 1.8, 3.0),
        bucket(cfg, -18.4, -13.6, GP, 1.6, 3.0),
        foal,
        jar(cfg, 19.4, -20.0, GP, 2.4, 7.0, true),
        jar(cfg, 15.0, -21.2, GP, 1.9, 5.4, false),
    ];
    let keep = union(&[
        keep,
        bx(-25.4, -7.6, -24.0, -10.6, -1.0, 40.0),
        bx(-22.6, -18.0, -5.0, 22.4, -1.0, 40.0),
        bx(12.6, 23.4, -24.0, -17.2, -1.0, 40.0),
    ]);
    let plate = grass_plate(
        cfg,
        hp,
        hp,
        &mut rng,
        &keep,
        14,
        3,
        &[[5.0, -19.4, 5.0, 2.6], [-17.2, -8.6, 3.4, 1.6]],
        &[[-16.4, 11.0, -11.6, 22.6]],
    );
    let base = horses_clip(&union(&[vec![plate, tent_], outside].concat()), hp, hp);
    let prof = roof_profile(ri, zt, 5.0, [52.0, 45.0], None);
    let (r, t, eave) = (ri + T, 2.0, 1.4);
    let (roof, _, _) = felt_roof(cfg, ri, r, zt, &prof, t, eave, 8, 20, 0, true);
    let mut adds: Vec<Manifold> = Vec::new();
    for k in 0..8 {
        let a = 45.0 * k as f64 + 22.5;
        // boards on four bays, scrolls on the other four
        if k % 2 != 0 {
            adds.push(
                roof_frame(cfg, &prof, r, t, eave, 9, a)
                    .on(&curd_board(cfg, 7.4, 9.0, &mut rng).rotate(-5.0, 0.0, 0.0).translate(0.0, 0.0, 0.2)),
            );
        } else {
            adds.push(cloud_scroll(cfg, &roof_frame(cfg, &prof, r, t, eave, 5, a), 6.0, None));
        }
    }
    let roof = union(&[vec![roof], adds].concat());
    let mut pieces = vec![("base", base), ("roof", horses_clip(&roof.translate(cx, cy, 0.0), hp, hp))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Leather milk skin hung in a frame by two ropes and a neck thong: a stitched, wide-bottomed hide bag with a cloud
/// scroll on its front (-Y before rotation), the paddle standing out of its neck.
fn milk_skin(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let (big_x, big_h) = (5.2, 17.0);
    let pr = cfg.r_haft(0.8);
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        parts.extend([
            cyl(sx * big_x, 0.0, z - 0.2, pr, big_h + 1.2, 14),
            bx(sx * big_x - 0.8, sx * big_x + 0.8, -2.8, 2.8, z - 0.1, z + 1.0),
            horses_lashing(cfg, sx * big_x, 0.0, z + big_h - 1.0, pr, 2),
        ]);
        // foot braces
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(sx * big_x, sy * 2.4, z + 0.6), v(sx * big_x, 0.0, z + 5.0), cfg.r_haft(0.5), 10));
        }
    }
    parts.push(cyl_x(1.6, z + big_h - 1.0, cfg.r_haft(0.7), -big_x - 1.4, big_x + 1.4, 14));
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(sx * big_x, 0.0, z + big_h - 1.0), v(sx * big_x, 1.6, z + big_h - 1.0), cfg.r_haft(0.7), 10));
    }
    let zb = z + 1.4;
    let bag = loft(
        cfg,
        &[
            [0.0, 1.6, 1.0],
            [0.7, 3.2, 1.9],
            [2.4, 3.8, 2.3],
            [5.0, 3.3, 2.0],
            [8.0, 2.0, 1.4],
            [9.4, 1.2, 1.1],
            [10.6, 1.6, 1.4],
            [11.0, 1.6, 1.4],
        ],
        40,
    );
    parts.push(bag.translate(0.0, 0.0, zb));
    // neck binding
    parts.push(cyl(0.0, 0.0, zb + 9.0, cfg.pick(1.5, 1.6), 0.8, 20));
    // block under the bag
    parts.push(cone(0.0, 0.0, z - 0.1, 1.5, 1.3, 1.8, 18));
    let sr = cfg.pick(0.4, 0.55);
    // side seams and hanging ropes from the shoulders
    for sx in [-1.0, 1.0] {
        let side = vec![[3.8, 2.4], [3.3, 5.0], [2.0, 8.0]];
        for ([a, h], [a2, h2]) in side.windows(2).map(|w| (w[0], w[1])) {
            parts.push(rod(v(sx * a, 0.0, zb + h), v(sx * a2, 0.0, zb + h2), sr + 0.1, 8));
        }
        parts.push(horses_rope(
            &[v(sx * 2.3, 0.0, zb + 7.4), v(sx * 3.0, 0.8, z + 12.6), v(sx * 3.4, 1.6, z + big_h - 1.0)],
            sr + 0.05,
            false,
        ));
        parts.push(horses_ring(pr + 0.2, sr, "x").translate(sx * 3.4, 1.6, z + big_h - 1.0));
    }
    parts.push(cloud_scroll(
        cfg,
        &frame(v(0.0, -2.12, zb + 3.4), v(1.0, 0.0, 0.0), v(0.0, 0.1, 1.0)),
        5.0,
        Some(cfg.pick(1.0, 0.7)),
    ));
    // paddle
    parts.extend([
        rod(v(0.0, 0.0, zb + 9.0), v(0.5, -2.2, z + 21.0), cfg.r_haft(0.6), 12),
        sphere(1.0, 14).translate(0.5, -2.2, z + 21.0),
    ]);
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Tall staved churn with three hoops, a lid and a dasher.
fn churn(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let sg = cfg.seg(36);
    let mut body = cone(x, y, z - 0.2, r, r * 0.72, h + 0.2, sg);
    if !cfg.fdm {
        body = &body
            - &union(
                &linspace_open(0.0, 2.0 * PI, 12)
                    .map(|a| {
                        rod(
                            v(x + r * a.cos(), y + r * a.sin(), z + 0.3),
                            v(x + 0.72 * r * a.cos(), y + 0.72 * r * a.sin(), z + h - 0.3),
                            0.16,
                            6,
                        )
                    })
                    .collect::<Vec<_>>(),
            );
    }
    let hb = cfg.pick(0.35, 0.5);
    let mut parts = vec![body];
    for f in [0.08, 0.45, 0.82] {
        let rr = r * (1.0 - 0.28 * f) + hb;
        parts.push(cyl(x, y, z + f * h, rr, cfg.pick(0.8, 1.2), sg));
    }
    parts.extend([
        cyl(x, y, z + h - 0.1, r * 0.72 + 0.35, 1.0, sg),
        cyl(x, y, z + h, 0.95, 1.7, 16),
        rod(v(x, y, z + h), v(x + 0.5, y - 0.3, z + h + 6.0), cfg.r_haft(0.55), 12),
        rod(v(x - 1.0, y - 0.3, z + h + 6.0), v(x + 2.0, y - 0.3, z + h + 6.0), cfg.r_haft(0.55), 10),
    ]);
    union(&parts)
}

/// Ladle hanging along -Z from the origin: a hooked handle and a round bowl opening to -Y.
fn ladle(cfg: &Cfg, l: f64, r: f64) -> Manifold {
    let hr = cfg.r_haft(0.4);
    let mut b = sphere(r, 18).scale(1.0, 0.85, 1.0);
    if !cfg.fdm {
        b = &b - &sphere(r * 0.62, 14).translate(0.0, -r * 0.75, 0.0);
    }
    union(&[rod(v(0.0, 0.0, 0.2), v(0.0, 0.0, -l), hr, 10), b.translate(0.0, -0.2, -l - r * 0.6)])
}

/// Rail between two posts at the back wall with four ladles and a strainer hanging from it.
fn ladle_rack(cfg: &Cfg, y: f64, z: f64, x: f64) -> Manifold {
    let pr = cfg.r_haft(0.7);
    let mut parts = vec![cyl_x(y, z + 17.0, cfg.r_haft(0.65), -x - 0.8, x + 0.8, 14)];
    for sx in [-1.0, 1.0] {
        parts.extend([cyl(sx * x, y, z - 0.2, pr, 18.6, 14), sphere(1.05, 12).translate(sx * x, y, z + 18.4)]);
    }
    let hk = cfg.pick(0.4, 0.55);
    for [xl, l] in [[-4.4, 5.2], [-1.8, 6.6], [0.8, 5.6]] {
        parts.extend([
            ladle(cfg, l, 1.15).translate(xl, y - 0.9, z + 16.6),
            horses_ring(0.95, hk, "x").translate(xl, y, z + 17.0),
        ]);
    }
    // skimmer: a flat perforated disc
    let mut s = cyl(0.0, 0.0, 0.0, 1.5, cfg.pick(0.8, 1.1), 24);
    if !cfg.fdm {
        s = &s
            - &union(
                &[[0.0, 0.0], [0.75, 0.0], [-0.75, 0.0], [0.0, 0.75], [0.0, -0.75]]
                    .into_iter()
                    .map(|[dx, dy]| cyl(dx, dy, -1.0, 0.25, 3.0, 8))
                    .collect::<Vec<_>>(),
            );
    }
    parts.extend([
        s.rotate(90.0, 0.0, 0.0).translate(3.6, y - 0.5, z + 9.6),
        rod(v(3.6, y - 0.9, z + 16.8), v(3.6, y - 0.9, z + 10.4), cfg.r_haft(0.4), 10),
        horses_ring(0.95, hk, "x").translate(3.6, y, z + 17.0),
    ]);
    union(&parts)
}

fn stool(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let lr = cfg.r_haft(0.5);
    let mut parts = vec![cyl(x, y, z + h - cfg.pick(0.9, 1.1), r, cfg.pick(0.9, 1.1), 24)];
    for a in [90.0_f64, 210.0, 330.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(rod(v(x + c * r * 0.6, y + s * r * 0.6, z + h - 0.4), v(x + c * r, y + s * r, z - 0.2), lr, 10));
    }
    union(&parts)
}

/// Milking stand along X: a planked platform on legs with a neck yoke and a feed box at the -X end.
fn milking_stand(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let (l, w, h) = (11.0, 6.4, 3.0);
    let bt = cfg.pick(1.0, 1.2);
    let mut top = bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, z + h - bt, z + h);
    if !cfg.fdm {
        top = &top
            - &union(
                &[-1.6, 0.0, 1.6]
                    .into_iter()
                    .map(|yy| bx(-l, l, yy - 0.15, yy + 0.15, z + h - 0.3, z + h + 1.0))
                    .collect::<Vec<_>>(),
            );
    }
    let mut parts = vec![top];
    for sx in [-1.0, 1.0] {
        parts.push(bx(
            sx * (l / 2.0 - 1.2) - 0.7,
            sx * (l / 2.0 - 1.2) + 0.7,
            -w / 2.0 + 0.3,
            w / 2.0 - 0.3,
            z - 0.2,
            z + h - 0.2,
        ));
    }
    let xp = -l / 2.0 + 0.8;
    // yoke: outer posts, inner neck bars, rails
    for sy in [-1.0, 1.0] {
        parts.extend([
            cyl(xp, sy * (w / 2.0 - 0.7), z - 0.2, 0.8, 12.6, 14),
            sphere(0.95, 12).translate(xp, sy * (w / 2.0 - 0.7), z + 12.4),
            cyl(xp, sy * 1.1, z + h - 0.2, cfg.r_haft(0.5), 8.4, 12),
        ]);
    }
    for zz in [z + h + 1.6, z + 11.0] {
        parts.push(bx(xp - 0.55, xp + 0.55, -w / 2.0 + 0.5, w / 2.0 - 0.5, zz - 0.55, zz + 0.55));
    }
    let fb = &bx(xp - 3.0, xp - 0.3, -2.4, 2.4, z - 0.2, z + 4.6)
        - &bx(xp - 3.0 + cfg.pick(0.7, 1.1), xp - 0.3 - cfg.pick(0.7, 1.1), -1.7, 1.7, z + 3.6, z + 6.0);
    parts.push(fb);
    for _ in 0..7 {
        parts.push(sphere(cfg.pick(0.45, 0.6), 8).translate(
            xp - 1.65 + rng.uniform(-0.4, 0.4),
            rng.uniform(-1.3, 1.3),
            z + 3.75,
        ));
    }
    // step
    parts.push(bx(l / 2.0 - 0.1, l / 2.0 + 1.8, -2.0, 2.0, z - 0.2, z + 1.5));
    union(&parts).translate(x, y, 0.0)
}

/// Frame on the outer face of a kit felt roof at profile point i and angle a (degrees): u level round
/// the roof, v up the slope. Repeats the shell offset of steppe_kit.felt_roof.
fn roof_frame(cfg: &Cfg, prof: &[[f64; 2]], big_r: f64, t: f64, eave: f64, i: i64, a: f64) -> Frame {
    let re = big_r + eave;
    let th0 = (prof[1][1] - prof[0][1]).atan2(prof[0][0] - prof[1][0]);
    let led = lip_gap(cfg) + 0.9;
    let t = t.max(th0.cos() * (1.0 + (re - prof[0][0] + led) * th0.tan()));
    let [[r0, z0], [r1, z1]] = [prof[i as usize], prof[(i + 1) as usize]];
    let d = vec![r1 - r0, z1 - z0].into_iter().map(|x| x / (r1 - r0).hypot(z1 - z0)).collect::<Vec<_>>();
    let (r, z) = (r0 - led + d[1] * t, z0 - d[0] * t);
    let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
    frame(v(c * r, s * r, z), v(-s, c, 0.0), v(c * d[0], s * d[0], d[1]))
}

/// Curd-drying board on the roof slope (local x level, y up the slope, z out): a planked tray let into
/// the felt, side and foot rims, rows of pressed curd cakes, and lashings to the ropes.
fn curd_board(cfg: &Cfg, w: f64, l: f64, rng: &mut Rng) -> Manifold {
    let (b0, b1) = (-1.7, cfg.pick(1.0, 1.1));
    let mut tray = bx(-w / 2.0, w / 2.0, -l / 2.0, l / 2.0, b0, b1);
    if !cfg.fdm {
        tray = &tray
            - &union(
                &[-w / 6.0, w / 6.0]
                    .into_iter()
                    .map(|xx| bx(xx - 0.14, xx + 0.14, -l, l, b1 - 0.3, b1 + 1.0))
                    .collect::<Vec<_>>(),
            );
    }
    let rw = cfg.pick(0.7, 1.1);
    let mut rims = vec![
        bx(-w / 2.0, w / 2.0, -l / 2.0, -l / 2.0 + rw, b0, b1 + 1.0),
        bx(-w / 2.0, w / 2.0, l / 2.0 - rw, l / 2.0, b0, b1 + 0.7),
    ];
    for sx in [-1.0, 1.0] {
        rims.push(bx(
            sx * (w / 2.0 - rw / 2.0) - rw / 2.0,
            sx * (w / 2.0 - rw / 2.0) + rw / 2.0,
            -l / 2.0,
            l / 2.0,
            b0,
            b1 + 0.7,
        ));
    }
    let mut parts = [vec![tray], rims].concat();
    let [nx, ny] = cfg.choose([3.0, 4.0], [2.0, 3.0]);
    let (px, py) = ((w - 2.0 * rw) / nx, (l - 2.0 * rw) / ny);
    for i in 0..nx as i64 {
        for j in 0..ny as i64 {
            let c = sphere(1.0, 14).scale(px * 0.41, py * 0.41, 0.95);
            parts.push(c.rotate(0.0, 0.0, rng.uniform(-8.0, 8.0)).translate(
                (i as f64 - (nx - 1.0) / 2.0) * px,
                (j as f64 - (ny - 1.0) / 2.0) * py,
                b1,
            ));
        }
    }
    let rr = cfg.pick(0.42, 0.55);
    // lashings up the slope
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(sx * (w / 2.0 - 0.8), l / 2.0 - 0.4, b1 + 0.2), v(sx * (w / 2.0 - 1.6), l / 2.0 + 3.6, -0.1), rr, 8));
        parts.push(sphere(rr * 1.7, 10).translate(sx * (w / 2.0 - 0.8), l / 2.0 - 0.4, b1 + 0.6));
    }
    union(&parts)
}
