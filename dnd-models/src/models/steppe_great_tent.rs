//!
use crate::geom::{linspace, v, V3};
use crate::kits::desert::{cushion, lip_gap};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, GP};
use crate::kits::steppe_camp::{
    bowl, cart2, felt_roof, felt_rug, low_table, roof_profile, round_rug, standard, tent_wall, tents_clip,
};
use crate::kits::village::{bx, cone, cyl, cylinder, hull, make_room, revolve, rod, section, sphere, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(165);
    let hp = 1.5 * G;
    let (r, hw, dw, dh) = (34.0, 34.0, 15.0, 31.0);
    let (ri, zt) = (r - T, GP + hw);
    let [wall, _] = tent_wall(cfg, r, hw, dw, dh, 10, &[0.2, 0.5, 0.8], true);
    let keep = &(&(&cyl(0.0, 0.0, -1.0, r + 1.0, 80.0, cfg.seg(64))
        + &bx(-dw / 2.0 - 2.5, dw / 2.0 + 2.5, -r - 2.2, 0.0, -1.0, 80.0))
        + &bx(-38.1, -20.0, 18.0, 38.1, -1.0, 80.0))
        + &cyl(30.5, -30.5, -1.0, 3.0, 80.0, 24);
    let plate = grass_plate(
        cfg,
        hp,
        hp,
        &mut rng,
        &keep,
        18,
        4,
        &[[-29.0, -29.0, 5.0, 4.0], [0.0, -36.5, 7.0, 1.2], [30.5, -30.5, 3.0, 3.0]],
        &[[-36.0, -21.0, -21.0, -36.0], [26.0, 36.0, 36.0, 26.0]],
    );
    let z = GP;
    let load = union(&{
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(sphere(1.0, 16).scale(2.0, 1.4, 1.3).translate(sx * 1.3, sy * 1.8, 1.0));
            }
        }
        list
    });
    let outside =
        vec![cart2(cfg, -30.4, 26.2, z, -45.0, 8.0, 5.0, 3.0, 5.6, &load), standard(cfg, 30.5, -30.5, z, 22.0, &mut rng, None)];
    let banner_l = standard(cfg, -12.6, 24.0, z, 32.0, &mut rng, Some([5.6, 10.0]));
    let banner_r = banner_l.mirror([1.0, 0.0, 0.0]);
    let inside = vec![
        throne(cfg, z),
        banner_l,
        banner_r,
        feast_table(cfg, -20.5, -1.0, z),
        feast_table(cfg, 20.5, -1.0, z),
        guard_rack(cfg, -19.0, -21.5, z, 141.0),
        felt_rug(cfg, -4.2, 4.2, -30.0, 16.6, z, true),
        round_rug(cfg, 0.0, 0.0, z + 0.6, 6.0),
        brazier(cfg, 0.0, 0.0, z + 1.1, &mut rng),
    ];
    // four carved posts holding the upper tier, ending under the drum
    let prof = roof_profile(ri, zt, 2.2, [52.0, 45.0], Some([17.6, 11.0]));
    let iv = prof.windows(2).position(|w| (w[0][0] - w[1][0]).abs() < 1e-9).unwrap();
    let (z1, z2) = (prof[iv][1], prof[iv + 1][1]);
    let posts = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(carved_post(sx * 9.4, sy * 9.4, z, z1 - 0.6));
            }
        }
        list
    };
    let base = tents_clip(&union(&[vec![plate, wall], outside, inside, posts].concat()), hp);
    let t = 2.2;
    let (roof, crown_z, cav) = felt_roof(cfg, ri, r, zt, &prof, t, 1.6, 8, 16, 8, false);
    // felt_roof moves the profile in by this ledge
    let r1 = prof[iv][0] - (lip_gap(cfg) + 0.9);
    let e = 1.8;
    let eave = vec![[r1 + 0.3, z2 - 1.2 - e], [r1 + t + e, z2 - 1.2], [r1 + t + e, z2 + 0.4], [r1 + 0.3, z2 + 0.4 + t + e - 0.3]];
    let roof = &roof + &revolve(&section(&eave), cfg.seg(128));
    let mut wins: Vec<Manifold> = Vec::new();
    let (za, zb) = (z1 + 3.4, z2 - 3.4);
    for k in 0..8 {
        let a = 22.5 + 45.0 * k as f64;
        let cs = section(&[[-1.2, za], [1.2, za], [1.2, zb - 1.2], [0.0, zb], [-1.2, zb - 1.2]]);
        let w =
            Manifold::extrude(&cs, t + 1.8).rotate(90.0, 0.0, 0.0).translate(0.0, r1 + t + 0.3, 0.0).rotate(0.0, 0.0, a - 90.0);
        wins.push(w);
    }
    let roof = &(&roof - &union(&wins)) + &decorated_crown(cfg, crown_z, &cav);
    let mut pieces = vec![("base", base), ("roof", tents_clip(&roof, hp))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Stepped dais with the throne: seat, arms, a tall back with an eagle and a cushion.
fn throne(cfg: &Cfg, z: f64) -> Manifold {
    let mut parts = vec![bx(-11.0, 11.0, 17.0, 28.4, z - 0.1, z + 2.0), bx(-7.6, 7.6, 20.2, 28.4, z + 1.9, z + 4.0)];
    for x in [-6.4, 6.4] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(x, 17.0, z + 1.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
            5.0,
            Some(cfg.pick(1.0, 0.7)),
        ));
    }
    let zs = z + 4.0;
    parts.extend([bx(-4.2, 4.2, 22.0, 27.0, zs - 0.1, zs + 3.4), bx(-4.8, 4.8, 27.0, 28.4, zs - 0.1, zs + 12.0)]);
    let tip = hull(&[bx(-4.8, 4.8, 27.0, 28.4, zs + 11.9, zs + 12.0), bx(-1.6, 1.6, 27.0, 28.4, zs + 14.6, zs + 14.7)]);
    parts.push(tip);
    parts.push(sphere(1.0, 16).translate(0.0, 27.7, zs + 15.3));
    for sx in [-1.0, 1.0] {
        parts.push(bx(sx * 3.6 - 0.7, sx * 3.6 + 0.7, 22.0, 27.0, zs + 3.3, zs + 6.0));
        parts.push(cyl(sx * 3.6, 22.3, zs + 5.4, 0.9, 1.0, 16));
    }
    parts.push(eagle_relief(cfg, &frame(v(0.0, 27.0, zs + 8.4), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)), 8.0, None));
    parts.push(cushion(cfg, 0.0, 24.4, zs + 3.4, 7.0, 4.4, 1.4, 0.0));
    union(&parts)
}

/// Long low table along Y with platters, bowls, a roast and a jug, and cushions on its inner side.
fn feast_table(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (l, w) = (15.0, 5.0);
    let mut parts = vec![low_table(cfg, x, y, z, w, l, 3.0, 0.0)];
    let zt = z + 3.0;
    for (k, yy) in linspace(y - l / 2.0 + 1.8, y + l / 2.0 - 1.8, 5).enumerate() {
        if k == 2 {
            parts.push(cyl(x, yy, zt - 0.1, 1.9, 0.4, 24));
            let roast = hull(&[
                sphere(1.0, 14).scale(1.0, 1.5, 0.8).translate(x, yy, zt + 0.7),
                sphere(0.7, 12).translate(x, yy + 1.0, zt + 0.9),
            ]);
            parts.push(roast);
        } else if k % 2 != 0 {
            parts.push(bowl(cfg, x, yy, zt, 1.1, 0.9));
        } else {
            // jug
            parts.push(cone(x + 0.8 * (if x < 0.0 { 1.0 } else { -1.0 }), yy, zt - 0.1, 0.8, 0.55, 2.2, 16));
            parts.push(bowl(cfg, x - 0.9 * (if x < 0.0 { 1.0 } else { -1.0 }), yy, zt, 0.8, 0.7));
        }
    }
    let sx = if x < 0.0 { 1 } else { -1 };
    for yy in linspace(y - l / 2.0 + 2.2, y + l / 2.0 - 2.2, 3) {
        parts.push(cushion(cfg, x + sx as f64 * 5.0, yy, z, 3.4, 4.2, 1.5, 0.0));
    }
    union(&parts)
}

/// Weapon rack: two posts and two rails, three spears leaning in it and two round shields at its foot;
/// its front faces -Y before rotation by ang.
fn guard_rack(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let pr = cfg.r_haft(0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        parts.extend([
            bx(sx * 3.4 - 0.6, sx * 3.4 + 0.6, -0.6, 0.6, z - 0.1, z + 11.0),
            bx(sx * 3.4 - 1.2, sx * 3.4 + 1.2, -1.4, 1.4, z - 0.1, z + 0.8),
        ]);
    }
    for zr in [z + 4.2, z + 9.6] {
        parts.push(bx(-4.0, 4.0, -0.5, 0.5, zr - 0.5, zr + 0.5));
    }
    for xs in [-2.0, 0.0, 2.0] {
        let (foot, top) = ([xs + 0.3, -1.6, z - 0.1], [xs, 0.2, z + 15.0]);
        parts.push(rod(V3(foot), V3(top), pr, 10));
        parts.push(cylinder(2.6, cfg.pick(0.7, 0.8), cfg.pick(0.0, 0.5), 4).translate(xs, 0.31, z + 14.9));
    }
    let st = cfg.pick(0.8, 1.1);
    for xs in [-2.0, 2.0] {
        let sh = &cyl(0.0, 0.0, 0.0, 2.3, st, 28) + &cyl(0.0, 0.0, st - 0.1, 0.8, 0.6, 16);
        let sh = sh.rotate(90.0 - 14.0, 0.0, 0.0).translate(xs, -1.9, z + 2.4);
        parts.push(sh);
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

fn brazier(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let lr = cfg.r_haft(0.55);
    for k in 0..3 {
        let a = (90.0 + 120.0 * k as f64).to_radians();
        parts.push(rod(
            v(x + 2.6 * a.cos(), y + 2.6 * a.sin(), z - 0.1),
            v(x + 1.6 * a.cos(), y + 1.6 * a.sin(), z + 3.4),
            lr,
            10,
        ));
    }
    let b = &cone(x, y, z + 3.0, 1.6, 3.0, 2.0, 28) - &cyl(x, y, z + 4.2, cfg.pick(2.4, 1.8), 2.0, 28);
    parts.push(b);
    for _ in 0..6 {
        let [ex, ey] = [rng.uniform(-1.4, 1.4), rng.uniform(-1.4, 1.4)];
        parts.push(sphere(0.7, 10).translate(x + ex, y + ey, z + 4.2));
    }
    union(&parts)
}

/// Carved post: square plinth, twisted fluted shaft between turned bands, 45-degree flared capital.
fn carved_post(x: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let mut parts = vec![bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z0 - 0.1, z0 + 1.4)];
    let star = section(
        &(0..16)
            .map(|k| {
                [
                    (PI * k as f64 / 8.0).cos() * (if k % 2 == 0 { 1.45 } else { 1.15 }),
                    (PI * k as f64 / 8.0).sin() * (if k % 2 == 0 { 1.45 } else { 1.15 }),
                ]
            })
            .collect::<Vec<_>>(),
    );
    let (zs, ze) = (z0 + 3.0, z1 - 4.0);
    parts.push(Manifold::extrude_with_options(&star, ze - zs, 40 as i32, 540.0, 1.0, 1.0).translate(x, y, zs));
    parts.push(cyl(x, y, z0 + 1.3, 1.3, 1.8, 20));
    for zb in [z0 + 2.2, zs - 0.3, (zs + ze) / 2.0 - 0.6, ze - 0.3] {
        parts.push(cyl(x, y, zb, 1.75, 0.9, 20));
    }
    parts.push(cyl(x, y, ze, 1.3, 1.2, 20));
    parts.push(cone(x, y, ze + 1.1, 1.4, 2.8, 1.4, 20));
    parts.push(cyl(x, y, ze + 2.5, 2.8, z1 - ze - 2.5, 20));
    union(&parts)
}

/// Crown drum with lotus petals, a bead ring, an onion knob and a spire, trimmed by the roof cavity.
fn decorated_crown(cfg: &Cfg, crown_z: f64, cav: &Manifold) -> Manifold {
    let mut parts = vec![cyl(0.0, 0.0, crown_z - 9.0, 5.4, 10.4, 48)];
    for k in 0..10 {
        let a = 2.0 * PI * k as f64 / 10.0;
        let pet = sphere(1.0, 14).scale(1.0, 1.6, 0.5).rotate(62.0, 0.0, 0.0).rotate(0.0, 0.0, a.to_degrees() - 90.0);
        parts.push(pet.translate(5.2 * a.cos(), 5.2 * a.sin(), crown_z + 0.8));
    }
    let br = cfg.pick(0.45, 0.6);
    parts.push(revolve(&CrossSection::circle(br, 10 as i32).translate(5.5, 0.0), 48).translate(0.0, 0.0, crown_z + 1.4));
    let s = sphere(1.0, 32);
    let knob = hull(&[s.scale(3.2, 3.2, 2.2).translate(0.0, 0.0, crown_z + 3.4), cyl(0.0, 0.0, crown_z + 5.6, 0.7, 2.6, 16)]);
    parts.extend([
        cyl(0.0, 0.0, crown_z + 1.0, 3.0, 1.4, 32),
        knob,
        cyl(0.0, 0.0, crown_z + 8.0, 1.1, 0.8, 16),
        cylinder(4.0, 0.8, 0.25, 12).translate(0.0, 0.0, crown_z + 8.7),
        sphere(0.9, 14).translate(0.0, 0.0, crown_z + 9.4),
    ]);
    &union(&parts) - cav
}
