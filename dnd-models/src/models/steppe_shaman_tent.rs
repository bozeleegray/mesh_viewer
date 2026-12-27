//!
use crate::geom::{linspace, v, V3};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, GP};
use crate::kits::steppe_camp::{
    band, bedroll, bowl, chest, felt_roof, felt_rug, offering_bowl, rock, roof_profile, spirit_clip, tent_wall,
};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cyl_y, cylinder, hull, make_room, revolve, rod, sphere, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(182);
    let hp = G;
    // tent center moved back to leave room at the door
    let cy = 2.6;
    let (r, hw, dw, dh) = (19.6, 33.5, 12.0, 30.2);
    let (ri, zt) = (r - T, GP + hw);
    let [wall, _] = tent_wall(cfg, r, hw, dw, dh, 6, &[0.22, 0.52, 0.82], true);
    let z = GP;
    let aim = |px: f64, py: f64| -> f64 {
        // yaw that turns a -Y front toward the tent center
        (-px).atan2(py).to_degrees()
    };
    // sunk: not tangent to the floor
    let mut inside = vec![
        smoke_altar(cfg, z, &mut rng),
        drum_stand(cfg, -8.6, 6.9, aim(-8.6, 6.9)),
        robe_post(cfg, 8.6, 6.9, aim(8.6, 6.9)),
        chest(cfg, 0.0, 13.0, z, 7.0, 3.4, 4.4, 0.0, "cloud"),
        offering_bowl(-1.6, 13.0, z + 4.85, 0.9, 0.7),
        offering_bowl(1.4, 13.2, z + 4.85, 0.8, 0.7),
        bedroll(cfg, -13.0, -4.0, z - 0.25, 7.0, 1.3, 90.0),
        felt_rug(cfg, -4.0, 4.0, -13.0, -4.6, z, true),
    ];
    for a in [65.0, 80.0, 100.0, 115.0, 205.0, 335.0] {
        inside.push(doll(cfg, a, ri, zt - 6.0));
    }
    let tent = union(&[vec![wall], inside].concat()).translate(0.0, cy, 0.0);
    let yp = cy - r - 4.4;
    let outside = vec![spirit_post(cfg, -10.4, yp, 20.0, &mut rng), spirit_post(cfg, 10.4, yp, 20.0, &mut rng)];
    let keep = union(&[
        cyl(0.0, cy, -1.0, r + 1.0, 60.0, cfg.seg(64)),
        bx(-dw / 2.0 - 2.5, dw / 2.0 + 2.5, -G, cy - r + 2.0, -1.0, 60.0),
        cyl(-10.4, yp, -1.0, 3.4, 60.0, 16),
        cyl(10.4, yp, -1.0, 3.4, 60.0, 16),
    ]);
    let plate = grass_plate(
        cfg,
        hp,
        hp,
        &mut rng,
        &keep,
        14,
        3,
        &[[0.0, -22.4, 5.4, 2.2], [-20.5, 19.5, 3.0, 3.0]],
        &[[17.0, -24.0, 24.0, -17.0], [-24.0, 12.0, -17.5, 24.0]],
    );
    let base = spirit_clip(&union(&[vec![plate, tent], outside].concat()), hp);
    let prof = roof_profile(ri, zt, 5.2, [56.0, 45.0], None);
    let (roof, _, _) = felt_roof(cfg, ri, r, zt, &prof, 2.0, 1.4, 8, 20, 6, true);
    let mut pieces = vec![("base", base), ("roof", spirit_clip(&roof.translate(0.0, cy, 0.0), hp))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Stone altar under the crown ring: a stepped block with a cloud scroll on each face, a censer with
/// embers, juniper bundles at the corners and a smoke column twisting up from the censer.
fn smoke_altar(cfg: &Cfg, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![
        bx(-3.2, 3.2, -3.2, 3.2, z - 0.1, z + 1.2),
        bx(-2.6, 2.6, -2.6, 2.6, z + 1.1, z + 4.4),
        bx(-3.0, 3.0, -3.0, 3.0, z + 4.3, z + 5.2),
    ];
    for [o, u_] in [[[0.0, -2.6], [1.0, 0.0]], [[2.6, 0.0], [0.0, 1.0]], [[0.0, 2.6], [-1.0, 0.0]], [[-2.6, 0.0], [0.0, -1.0]]] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(o[0], o[1], z + 2.75), v(u_[0], u_[1], 0.0), v(0.0, 0.0, 1.0)),
            4.0,
            Some(cfg.pick(1.0, 0.7)),
        ));
    }
    let zt = z + 5.2;
    parts.push(cyl(0.0, 0.0, zt - 0.1, 1.0, 0.5, 16));
    parts.push(bowl(cfg, 0.0, 0.0, zt + 0.35, 1.9, 1.4));
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0;
        parts.push(sphere(0.55, 10).translate(0.8 * a.cos(), 0.8 * a.sin(), zt + cfg.pick(1.2, 2.0)));
    }
    let br = cfg.pick(0.45, 0.55);
    // juniper bundles tied in the middle
    for [sx, sy] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let (p, q) = ([sx * 2.4, sy * 1.2, zt + br], [sx * 1.2, sy * 2.4, zt + br]);
        parts.extend([rod(V3(p), V3(q), br * 1.3, 10), cyl(sx * 1.8, sy * 1.8, zt, br * 1.6, br * 2.2, 10)]);
    }
    // smoke column: a hull chain of growing puffs winding up from the censer
    let mut pts: Vec<[f64; 4]> = Vec::new();
    let n = 14;
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let r = 0.9 + 1.3 * t;
        pts.push([(1.0 * t + 0.2) * (4.2 * t * PI).sin(), (1.0 * t + 0.2) * (4.2 * t * PI).cos(), zt + 1.4 + t * 21.0, r]);
    }
    let sp = sphere(1.0, cfg.seg(16));
    for ([x0, y0, z0, r0], [x1, y1, z1, r1]) in pts.windows(2).map(|w| (w[0], w[1])) {
        parts.push(hull(&[sp.scale(r0, r0, r0).translate(x0, y0, z0), sp.scale(r1, r1, r1).translate(x1, y1, z1)]));
    }
    // side puffs
    for i in [4, 8, 11] {
        let [x0, y0, z0, r0] = pts[i as usize];
        let a = rng.uniform(0.0, 2.0 * PI);
        parts.push(sp.scale(r0 * 0.7, r0 * 0.7, r0 * 0.7).translate(x0 + r0 * 0.8 * a.cos(), y0 + r0 * 0.8 * a.sin(), z0 + 0.4));
    }
    union(&parts)
}

/// Shaman's frame drum standing in a wooden stand: hide head on the front with a raised border and an
/// eagle, knobs round the frame, a cross grip behind; two uprights on feet hold it by pegs over a
/// cradle block, and the padded beater lies in front. Built facing -Y, turned by yaw.
fn drum_stand(cfg: &Cfg, x: f64, y: f64, yaw: f64) -> Manifold {
    let z = GP;
    let (r, d) = (5.0, 1.8);
    let zc = z + 7.0;
    let sg = cfg.seg(48);
    let fr = cfg.pick(0.7, 1.0);
    let ht = cfg.pick(0.6, 1.0);
    let mut parts = vec![
        &cyl_y(0.0, zc, r, -d / 2.0, d / 2.0, sg) - &cyl_y(0.0, zc, r - fr, -d, d, sg),
        cyl_y(0.0, zc, r - 0.2, -d / 2.0, -d / 2.0 + ht, sg),
    ];
    parts.push(eagle_relief(cfg, &frame(v(0.0, -d / 2.0, zc + 0.4), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)), 5.4, None));
    let ring = revolve(&CrossSection::circle(cfg.pick(0.3, 0.5), 10 as i32).translate(r - 1.1, 0.0), sg);
    parts.push(ring.rotate(90.0, 0.0, 0.0).translate(0.0, -d / 2.0, zc));
    for k in 0..10 {
        let a = 2.0 * PI * (k as f64 + 0.5) / 10.0;
        parts.push(sphere(0.5, 10).translate(r * a.cos(), 0.0, zc + r * a.sin()));
    }
    let gr = cfg.pick(0.4, 0.55);
    let ri = r - fr + 0.2;
    parts.extend([
        rod(v(-ri, 0.3, zc), v(ri, 0.3, zc), gr, 10),
        rod(v(0.0, 0.3, zc - ri), v(0.0, 0.3, zc + ri), gr, 10),
        sphere(gr * 2.0, 12).translate(0.0, 0.3, zc),
    ]);
    let ux = r + 0.8;
    for sx in [-1.0, 1.0] {
        parts.extend([
            bx(sx * ux - 0.6, sx * ux + 0.6, -0.6, 0.6, z - 0.1, zc + 1.8),
            sphere(0.85, 12).translate(sx * ux, 0.0, zc + 2.0),
            bx(sx * ux - 0.6, sx * ux + 0.6, -2.4, 2.4, z - 0.1, z + 0.9),
            cyl_x(0.0, zc, cfg.pick(0.5, 0.6), (sx * (r - 0.4)).min(sx * ux), (sx * (r - 0.4)).max(sx * ux), 12),
        ]);
    }
    parts.extend([bx(-ux, ux, -0.5, 0.5, z - 0.1, z + 1.1), bx(-1.2, 1.2, -0.7, 0.7, z + 1.0, zc - r + 0.4)]);
    let br = cfg.pick(0.45, 0.55);
    parts.extend([
        rod(v(-2.6, -3.4, z + br - 0.1), v(1.6, -4.2, z + br - 0.1), br, 10),
        sphere(1.0, 14).scale(1.1, 0.9, 0.75).translate(2.3, -4.35, z + 0.6),
    ]);
    union(&parts).rotate(0.0, 0.0, yaw).translate(x, y, 0.0)
}

/// Shaman's mirror robe on a post with the antlered headdress on top, facing -Y before yaw: a flared
/// robe to the floor with a belt, sleeves hanging along its sides, fringe strips at the hem, long
/// ribbons down the back and round mirrors with a boss front and back; on top a head form wearing a
/// round cap with a brim, a fringe veil over the face and two branching iron antlers.
fn robe_post(cfg: &Cfg, x: f64, y: f64, yaw: f64) -> Manifold {
    let z = GP;
    let pr = cfg.pick(0.8, 0.9);
    let mut parts = vec![cyl(0.0, 0.0, z - 0.1, pr, 19.4, 16), bx(-5.4, 5.4, -0.55, 0.55, z + 15.6, z + 16.6)];
    let (top, bot) = ([3.8, 1.2, 15.6, 16.1], [5.0, 2.4, -0.1, 0.4]);
    let robe_box = |g: f64| -> Manifold {
        hull(&[
            bx(-top[0] - g, top[0] + g, -top[1] - g, top[1] + g, z + top[2], z + top[3]),
            bx(-bot[0] - g, bot[0] + g, -bot[1] - g, bot[1] + g, z + bot[2], z + bot[3]),
        ])
    };
    // front face y and half-width at height h above the floor
    let yf = |h: f64| -> [f64; 2] {
        let f = (h - 0.4) / 15.2;
        [-2.4 + 1.2 * f, 5.0 - 1.2 * f]
    };
    parts.push(robe_box(0.0));
    // belt
    parts.push(&robe_box(0.35) ^ &bx(-9.0, 9.0, -9.0, 9.0, z + 7.6, z + 8.6));
    // collar
    parts.push(cyl(0.0, 0.0, z + 15.8, 1.8, 0.9, 16));
    // sleeves
    for sx in [-1.0, 1.0] {
        parts.extend([
            rod(v(sx * 4.4, 0.0, z + 15.9), v(sx * 4.9, -0.2, z + 8.4), 1.0, 14),
            sphere(1.15, 14).scale(1.0, 1.0, 0.6).translate(sx * 4.9, -0.2, z + 8.4),
        ]);
    }
    let (sw, st) = (cfg.pick(0.4, 0.5), cfg.pick(0.45, 0.55));
    let [y0, _] = yf(0.0);
    let [y4, _] = yf(4.0);
    // hem fringe, front
    for xk in linspace(-3.9, 3.9, 7) {
        parts.push(hull(&[
            bx(xk - sw, xk + sw, y0 - st, y0 + 0.3, z - 0.1, z + 0.3),
            bx(xk - sw, xk + sw, y4 - st, y4 + 0.3, z + 3.6, z + 4.0),
        ]));
    }
    let [y8, _] = yf(8.0);
    // back ribbons
    for xk in linspace(-3.4, 3.4, 6) {
        parts.push(hull(&[
            bx(xk - sw, xk + sw, -y0 - 0.3, -y0 + st, z - 0.1, z + 0.3),
            bx(xk - sw, xk + sw, -y8 - 0.3, -y8 + st, z + 7.4, z + 7.8),
        ]));
    }
    let mt = cfg.pick(0.45, 0.6);
    for [mx, mh, mr, side] in [
        [0.0, 12.0, 1.4, -1.0],
        [-2.3, 9.8, 0.9, -1.0],
        [2.3, 9.8, 0.9, -1.0],
        [-1.8, 5.4, 0.9, -1.0],
        [1.8, 5.4, 0.9, -1.0],
        [0.0, 12.0, 1.6, 1.0],
        [-2.2, 10.6, 0.9, 1.0],
        [2.2, 10.6, 0.9, 1.0],
    ] {
        // face y: negative in front, positive at the back
        let fy = yf(mh)[0] * -side;
        let y_out = fy + side * mt;
        parts.push(cyl_y(mx, z + mh, mr, (fy - side * 0.4).min(y_out), (fy - side * 0.4).max(y_out), 24));
        parts.push(sphere(cfg.pick(0.35, 0.5), 10).translate(mx, y_out, z + mh));
    }
    // headdress: head form, cap with brim, fringe veil and antlers
    let s = sphere(1.0, cfg.seg(20));
    let zh = z + 18.4;
    parts.extend([
        s.scale(1.5, 1.5, 1.7).translate(0.0, 0.0, zh),
        &s.scale(1.75, 1.75, 1.3).translate(0.0, 0.0, zh + 0.8) ^ &bx(-3.0, 3.0, -3.0, 3.0, zh + 0.5, zh + 3.0),
        cyl(0.0, 0.0, zh + 0.2, 1.9, 0.6, 24),
    ]);
    let (vw, vt) = (cfg.pick(0.32, 0.6), cfg.pick(0.6, 1.1));
    for a in linspace(-150.0, -30.0, 6) {
        let (c, sn) = (a.to_radians().cos(), a.to_radians().sin());
        let rr = 2.0;
        parts.push(bx(-vw, vw, -vt / 2.0, vt / 2.0, z + 16.4, zh + 0.5).rotate(0.0, 0.0, a + 90.0).translate(
            c * rr,
            sn * rr,
            0.0,
        ));
    }
    let ar = cfg.r_haft(0.45);
    for sx in [-1.0, 1.0] {
        let beam =
            vec![[sx * 0.8, 0.0, zh + 1.8], [sx * 2.2, 0.3, zh + 4.0], [sx * 3.2, 0.5, zh + 6.4], [sx * 3.6, 0.4, zh + 8.2]];
        for (p, q) in beam.windows(2).map(|w| (w[0], w[1])) {
            parts.push(rod(V3(p), V3(q), ar, 10));
        }
        for p in beam[1..].iter().copied() {
            parts.push(at(&sphere(ar, 10), V3(p)));
        }
        for p in beam[1..].iter().copied() {
            let q = [p[0] + sx * 0.3, p[1] - 0.9, p[2] + 1.6];
            parts.extend([rod(V3(p), V3(q), ar, 10), at(&sphere(ar, 10), V3(q))]);
        }
    }
    union(&parts).rotate(0.0, 0.0, yaw).translate(x, y, 0.0)
}

/// Felt spirit doll hung on the lattice at azimuth a_deg: cone body, head with a peaked hat, arms and
/// a cord to the lattice head band; its back reaches into the felt wall.
fn doll(cfg: &Cfg, a_deg: f64, ri: f64, zc: f64) -> Manifold {
    let rd = ri - 0.65;
    let br = cfg.pick(0.35, 0.5);
    let mut parts = vec![
        cone(0.0, 0.0, -1.8, 0.95, 0.55, 2.6, 16),
        sphere(0.7, 14).translate(0.0, 0.0, 1.4),
        cylinder(1.1, 0.75, cfg.pick(0.15, 0.4), 12).translate(0.0, 0.0, 1.9),
        cyl(0.0, 0.0, 1.75, 0.85, 0.35, 16),
    ];
    for sy in [-1.0, 1.0] {
        parts.push(rod(v(-0.1, sy * 0.5, 0.4), v(-0.3, sy * 1.3, -0.7), br, 8));
    }
    parts.push(rod(v(0.1, 0.0, 2.6), v(0.6, 0.0, 4.2), br, 8));
    let (c, s) = (a_deg.to_radians().cos(), a_deg.to_radians().sin());
    union(&parts).rotate(0.0, 0.0, a_deg).translate(rd * c, rd * s, zc)
}

/// Carved face on a post face at y = yf (facing -Y): brow ridge, wedge nose, cheek pads, a mouth bar
/// and, in resin, eye pits.
fn face(cfg: &Cfg, x: f64, yf: f64, zf: f64, s: f64) -> Manifold {
    // brow and mouth bar height
    let rh = cfg.pick(0.6, 1.0);
    let mut parts = vec![
        bx(x - 1.1 * s, x + 1.1 * s, yf - 0.45, yf + 0.3, zf + 0.9 * s, zf + 0.9 * s + rh),
        hull(&[
            bx(x - 0.25 * s, x + 0.25 * s, yf - 0.2, yf + 0.3, zf + 0.9 * s, zf + 1.0 * s),
            bx(x - 0.55 * s, x + 0.55 * s, yf - 0.85, yf + 0.3, zf - 0.6 * s, zf - 0.5 * s),
        ]),
        bx(x - 0.75 * s, x + 0.75 * s, yf - 0.4, yf + 0.3, zf - 1.0 * s - rh, zf - 1.0 * s),
    ];
    for sx in [-1.0, 1.0] {
        parts.push(sphere(1.0, 12).scale(0.45 * s, 0.35, 0.45 * s).translate(x + sx * 0.85 * s, yf, zf - 0.4 * s));
    }
    let mut m = union(&parts);
    if !cfg.fdm {
        m = &m
            - &union(
                &[-1.0, 1.0]
                    .into_iter()
                    .map(|sx| sphere(0.32 * s, 10).translate(x + sx * 0.55 * s, yf - 0.05, zf + 0.45 * s))
                    .collect::<Vec<_>>(),
            );
    }
    m
}

/// Carved eagle perched at z: upright body, head with a hooked beak toward -Y, wings raised in a V
/// (steeper than 45 degrees) with three primaries each, a tail resting on the perch.
fn eagle(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let wt = cfg.pick(0.8, 1.15);
    let mut parts = vec![
        s.scale(1.0, 1.0, 1.7).translate(x, y, z + 1.6),
        s.scale(0.75, 0.75, 0.75).translate(x, y - 0.3, z + 3.5),
        hull(&[s.scale(0.4, 0.4, 0.4).translate(x, y - 0.9, z + 3.6), s.scale(0.3, 0.3, 0.3).translate(x, y - 1.4, z + 3.1)]),
    ];
    for sx in [-1.0, 1.0] {
        let (root, tip) = ([x + sx * 0.6, y + 0.2, z + 2.5], [x + sx * 3.6, y + 0.5, z + 6.0]);
        parts.push(band(V3(root), V3(tip), 2.6, wt, v(0.0, -1.0, 0.0), 0.15));
        for (k, [dx, dz]) in [[0.9, 0.3], [0.6, 1.0], [0.1, 1.4]].into_iter().enumerate() {
            let q = [tip[0] + sx * dx, tip[1], tip[2] + dz];
            parts.push(band(
                v(x + sx * (2.6 + 0.3 * k as f64), y + 0.5, z + 4.6 + 0.4 * k as f64),
                V3(q),
                cfg.pick(0.9, 1.25),
                wt,
                v(0.0, -1.0, 0.0),
                0.15,
            ));
        }
    }
    parts.push(band(v(x, y + 0.6, z + 1.2), v(x, y + 1.6, z + 0.2), 1.8, wt, v(0.0, 1.0, 1.0), 0.15));
    union(&parts)
}

/// Carved spirit post facing -Y: octagonal post on a ring of stones, two carved faces between turned
/// bands, a ribbon tie with three ribbons laid down the post, and an eagle on a perch disc on top.
fn spirit_post(cfg: &Cfg, x: f64, y: f64, h: f64, rng: &mut Rng) -> Manifold {
    let z = GP;
    let pr = cfg.pick(1.3, 1.4);
    let ap = pr * 22.5_f64.to_radians().cos();
    let mut parts = vec![cylinder(h, pr, pr, 8).rotate(0.0, 0.0, 22.5).translate(x, y, z - 0.2)];
    let zt = z + h - 0.2;
    let (zf1, zf2) = (zt - 4.2, zt - 11.0);
    parts.extend([face(cfg, x, y - ap, zf1, 1.0), face(cfg, x, y - ap, zf2, 0.8)]);
    for zb in [zf1 + 2.3, zf1 - 2.4, zf2 - 2.1] {
        parts.push(cyl(x, y, zb, pr + 0.3, cfg.pick(0.7, 1.0), 16));
    }
    let zr = z + 7.4;
    parts.push(cyl(x, y, zr, pr + 0.3, cfg.pick(0.8, 1.0), 16));
    let (rw, rt) = (cfg.pick(0.9, 1.2), cfg.pick(0.6, 1.1));
    for (k, a) in [-130.0, -50.0, 60.0].into_iter().enumerate() {
        let (c, s) = (f64::to_radians(a).cos(), f64::to_radians(a).sin());
        let pts = (0..5)
            .map(|i| {
                [
                    x + c * (ap + 0.1) - s * 0.3 * (i as f64 * 1.3 + k as f64).sin(),
                    y + s * (ap + 0.1) + c * 0.3 * (i as f64 * 1.3 + k as f64).sin(),
                    zr + 0.2 - i as f64 * 1.1,
                ]
            })
            .collect::<Vec<_>>();
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(band(V3(p), V3(q), rw, rt, v(c, s, 0.0), 0.15));
        }
    }
    parts.extend([cyl(x, y, zt - 0.1, pr + 0.4, 0.8, 16), eagle(cfg, x, y, zt + 0.6)]);
    for k in 0..6 {
        let a = (60.0 * k as f64 + rng.uniform(0.0, 30.0)).to_radians();
        parts.push(rock(cfg, x + (pr + 0.7) * a.cos(), y + (pr + 0.7) * a.sin(), z + 0.2, 1.1, rng, 0.7, 0.3));
    }
    union(&parts)
}
