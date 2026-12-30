//! Festival Ring (3x3). Pieces: base (ring, targets, judges' stand, drum, banners, feast table), awning.
//!
//! Detail pass (#2577): the champion has lost to a hedgehog. He lies on his back in the ring, hands up, his hat under his
//! head; the winner stands on his belly in the victor's belt and dances the eagle dance. Of its young, one beats the war
//! drum, one looks out of the prize cup and two cheer outside the rope.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{face, Mouth};
use crate::kits::place::Local;
use crate::kits::sculpt::{on, vine};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, GP};
use crate::kits::steppe_camp::{
    arrow, arrow_basket, banner_stand, bowl, ell, felt_rug, horses_clip, horses_ring, horses_rope, low_table, rope_coil, ZUP,
};
use crate::kits::village::{bx, cone, cyl, cyl_x, cyl_y, hull, jar, revolve, rod, section, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// judges' awning
const AW_CX: f64 = -21.2;
const AW_CY: f64 = 26.4;
const AW_HX: f64 = 14.6;
const AW_HY: f64 = 9.6;
const AW_ZE: f64 = 36.0;
const AW_VAL: f64 = 3.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(184);
    let h = 1.5 * G;
    let (cx, cy, big_r) = (0.0, -10.6, 26.0);
    let rr = cfg.pick(0.85, 1.0);
    // x, y, radius, center height
    let tg = vec![[5.6, 24.6, 4.4, 9.4], [18.4, 25.6, 5.0, 11.2], [31.2, 24.6, 4.4, 9.4]];
    let (drum, ban1, ban2, ban3, feast) = ([-31.0, -31.0], [31.6, -31.6], [-33.4, 6.0], [-1.6, 33.2], [32.6, 7.6]);
    let keep = &(&(&(&(&cyl(cx, cy, -1.0, big_r + 2.4, 60.0, cfg.seg(64))
        + &bx(AW_CX - 13.2, AW_CX + 13.2, AW_CY - 9.4, AW_CY + 9.4, -1.0, 60.0))
        + &union(
            &tg.iter()
                .copied()
                .map(|[x, y, r, _]| bx(x - r - 1.2, x + r + 1.2, y - 1.6, y + 11.6, -1.0, 60.0))
                .collect::<Vec<_>>(),
        ))
        + &union(&[drum, ban1, ban2, ban3].into_iter().map(|[x, y]| cyl(x, y, -1.0, 6.4, 60.0, 24)).collect::<Vec<_>>()))
        + &cyl(feast[0], feast[1], -1.0, 6.0, 60.0, 24))
        + &cyl(12.0, 19.6, -1.0, 3.2, 60.0, 24);
    // the sunk ring bed is cut here rather than by grass_plate, to add its markings and scuffs
    let plate = grass_plate(cfg, h, h, &mut rng, &keep, 26, 4, &[[AW_CX, 14.2, 6.0, 1.9]], &[[13.0, 34.6, 26.0, 36.2]]);
    let bed = GP - 0.3;
    let sg = cfg.seg(128);
    let mut cuts = vec![cyl(cx, cy, bed, big_r - 0.9, 2.0, sg)];
    let (gw, gd) = (cfg.pick(0.8, 1.1), cfg.pick(0.4, 0.5));
    // center ring
    cuts.push(&cyl(cx, cy, bed - gd, 7.0 + gw / 2.0, 2.0, 64) - &cyl(cx, cy, -1.0, 7.0 - gw / 2.0, 9.0, 64));
    // starting lines
    for sx in [-1.0, 1.0] {
        cuts.push(bx(cx + sx * 11.0 - gw / 2.0, cx + sx * 11.0 + gw / 2.0, cy - 5.0, cy + 5.0, bed - gd, 9.0));
    }
    // heel scuffs in the earth
    for _ in 0..26 {
        let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.36, 0.86) * big_r);
        let (x, y) = (cx + f * a.cos(), cy + f * a.sin());
        if ((x - cx).abs() - 11.0).abs() < 2.6 && (y - cy).abs() < 7.4 || f < 9.6 {
            continue;
        }
        cuts.push(sphere(1.0, 16).scale(rng.uniform(1.4, 2.2), 0.8, 0.45).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            x,
            y,
            bed + 0.05,
        ));
    }
    let plate = &plate - &union(&cuts);
    let cutm = union(&cuts[1..]);
    let mut adds: Vec<Manifold> = Vec::new();
    // clods, kept off the markings
    for _ in 0..90 {
        let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.05, 0.86).sqrt() * big_r);
        let p = sphere(cfg.pick(0.5, 0.65) * rng.uniform(1.0, 1.4), 10).scale(1.0, 1.0, 0.7).translate(
            cx + f * a.cos(),
            cy + f * a.sin(),
            bed,
        );
        if (&p ^ &cutm).is_empty() {
            adds.push(p);
        }
    }
    let mut parts = [vec![plate], adds, vec![twist_ring(cfg, cx, cy, GP - 0.05, big_r, rr)]].concat();
    // pegs hold the rope down
    for k in 0..12 {
        let a = (15.0 + 30.0 * k as f64).to_radians();
        let (px, py) = (cx + (big_r + 0.1) * a.cos(), cy + (big_r + 0.1) * a.sin());
        parts.extend([
            cyl(px, py, GP - 0.6, cfg.pick(0.75, 0.9), 2.6, 14),
            ell(cfg, v(px, py, GP + 2.1), v(1.15, 1.15, 0.75), 16),
        ]);
    }
    let shots = vec![
        vec![[0.5, 0.6, 0.6, 1.2], [-1.8, -1.2, -0.7, 0.8]],
        vec![[-0.7, 0.3, -0.5, 1.4], [2.3, 1.8, 0.8, 0.9], [0.9, -2.6, 0.6, 1.1]],
        vec![[-1.4, 1.6, -0.4, 1.0], [1.6, -0.8, 0.9, 0.9]],
    ];
    for ([x, y, r, zc], sh) in tg.iter().copied().zip(shots.iter()) {
        parts.push(target(cfg, x, y, GP + zc, r, sh));
    }
    parts.push(arrow_basket(cfg, 12.0, 19.6, GP, &mut rng));
    parts.extend([aw_poles(cfg).translate(AW_CX, AW_CY, 0.0), judges(cfg).translate(AW_CX, AW_CY, 0.0)]);
    parts.push(war_drum(cfg, drum[0], drum[1], GP, -40.0));
    parts.extend([sculpted(cfg, &bout(cfg, bed)), sculpted(cfg, &drummer(cfg, drum)), cup_guest(cfg)]);
    // the two outside the rope, between its pegs
    for (deg, hands) in [(-60.0, [[-3.0, -0.9, 7.0], [3.0, -0.9, 7.0]]), (-30.0, [[-3.3, -1.2, 5.4], [2.4, -1.2, 7.6]])] {
        let a = f64::to_radians(deg);
        let at = v(cx + (big_r + 2.2) * a.cos(), cy + (big_r + 2.2) * a.sin(), GP - 0.05);
        parts.push(sculpted(cfg, &hedgehog(cfg, &Local::new(at, rot(0.0, 0.0, deg - 90.0), 0.75), hands)));
    }
    parts.extend([
        banner_stand(cfg, ban1[0], ban1[1], GP, 34.0, 180.0, &mut rng),
        banner_stand(cfg, ban2[0], ban2[1], GP, 34.0, -90.0, &mut rng),
    ]);
    // feast table on a rug beside the ring
    let [fx, fy] = feast;
    parts.push(felt_rug(cfg, fx - 4.6, fx + 4.6, fy - 4.8, fy + 4.8, GP, false));
    let zf = GP + cfg.pick(0.6, 0.9);
    parts.push(low_table(cfg, fx + 0.6, fy, zf, 4.6, 7.0, 2.8, 0.0));
    let zt = zf + 2.8;
    parts.extend([
        ell(cfg, v(fx + 0.6, fy + 0.2, zt + 0.5), v(1.5, 1.2, 0.9), 24),
        cyl(fx + 0.6, fy + 0.2, zt - 0.1, 1.9, cfg.pick(0.6, 0.9), 24),
        bowl(cfg, fx + 1.2, fy - 2.4, zt, 0.9, 0.8),
        bowl(cfg, fx - 0.5, fy + 2.6, zt, 0.8, 0.8),
        jar(cfg, fx + 1.6, fy + 2.5, zt, 0.8, 2.4, false),
    ]);
    parts.push(jar(cfg, fx - 3.2, fy - 3.2, zf, 1.1, 3.6, false));
    parts.push(rope_coil(cfg, -2.0, 33.4, GP - 0.15, 1.8, 3));
    Ok(Built { pieces: vec![("base", horses_clip(&union(&parts), h, h)), ("awning", awning(cfg))], info: Vec::new() })
}

/// Twisted rope laid in a circle on the ground: a core torus wrapped in slanting strand turns.
fn twist_ring(cfg: &Cfg, cx: f64, cy: f64, z: f64, big_r: f64, r: f64) -> Manifold {
    let core = revolve(&CrossSection::circle(r * 0.85, 12 as i32).translate(big_r, 0.0), cfg.seg(128)).translate(cx, cy, z);
    let n = (2.0 * PI * big_r / (r * 2.1)) as i64;
    // one strand turn, along +X
    let s = sphere(1.0, 12).scale(r * 1.15, r * 0.62, r).rotate(0.0, 0.0, 32.0);
    let turns = (0..n)
        .map(|k| {
            s.rotate(0.0, 0.0, 360.0 * k as f64 / n as f64 + 90.0).translate(
                cx + big_r * (2.0 * PI * k as f64 / n as f64).cos(),
                cy + big_r * (2.0 * PI * k as f64 / n as f64).sin(),
                z + r * 0.12,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![core], turns].concat())
}

/// Coiled-straw archery target of radius R centerd at height zc, leaning back 10 degrees on a
/// three-legged stand and facing -Y: raised coil rings, a boss at the center and arrows
/// shots = [(u, v, side lean, rise)] sticking in it.
fn target(cfg: &Cfg, x: f64, y: f64, zc: f64, big_r: f64, shots: &[[f64; 4]]) -> Manifold {
    let dep = 2.6;
    let sg = cfg.seg(40);
    let mut parts = vec![cyl_y(0.0, 0.0, big_r, 0.0, dep, sg)];
    let (rw, rh) = (cfg.pick(0.7, 1.1), cfg.pick(0.35, 0.5));
    // raised rings
    for r in if cfg.fdm { vec![big_r, big_r * 0.68] } else { vec![big_r, big_r * 0.75, big_r * 0.5] } {
        parts.push(&cyl_y(0.0, 0.0, r, -rh, 0.1, sg) - &cyl_y(0.0, 0.0, r - rw, -2.0, 1.0, sg));
    }
    parts.push(ell(cfg, v(0.0, -0.1, 0.0), v(big_r * 0.22, 0.7, big_r * 0.22), 16));
    // binding straps over the rim
    for k in 0..4 {
        let a = 45.0 + 90.0 * k as f64;
        let bw = cfg.pick(0.6, 0.8);
        parts.push(bx(big_r - 1.2, big_r + cfg.pick(0.35, 0.45), -rh - 0.15, dep + 0.3, -bw, bw).rotate(0.0, a, 0.0));
    }
    for [u_, v_, du, dv] in shots.iter().copied() {
        parts.push(arrow(cfg, [u_ + du, -5.6, v_ + dv], [u_, 0.0, v_], 1.2));
    }
    // battens across the back
    for u_ in [-big_r * 0.4, big_r * 0.4] {
        parts.push(bx(u_ - 0.6, u_ + 0.6, dep - 0.1, dep + 0.7, -big_r * 0.88, big_r * 0.88));
    }
    let disc = union(&parts).rotate(-10.0, 0.0, 0.0).translate(x, y, zc);
    let lr = cfg.r_haft(0.6);
    let zt = zc + big_r + 2.2;
    let yb = y + dep + 0.5;
    let mut legs = [-1.0, 1.0]
        .into_iter()
        .map(|sx| rod(v(x + sx * (big_r * 0.95), y - 0.4, GP - 0.4), v(x + sx * 0.5, yb + 1.2, zt), lr, 12))
        .collect::<Vec<_>>();
    legs.push(rod(v(x, yb + 7.4, GP - 0.4), v(x, yb + 1.0, zt), lr, 12));
    // rope binding at the head
    legs.push(ell(cfg, v(x, yb + 1.1, zt - 0.5), v(1.3, 1.1, 0.9), 16));
    let zb = zc - big_r * 0.72;
    // ledge the straw rests on
    legs.push(cyl_x(y + 1.4, zb, lr, x - big_r * 0.95, x + big_r * 0.95, 12));
    union(&[vec![disc], legs].concat())
}

/// Hipped roof solid with 45-degree faces, eave half-sizes hx x hy at height ze, lowered by d.
fn hip(hx: f64, hy: f64, ze: f64, d: f64) -> Manifold {
    let rx = hx - hy;
    hull(&[bx(-hx, hx, -hy, hy, ze - d - 0.01, ze - d), bx(-rx, rx, -0.01, 0.01, ze + hy - d - 0.01, ze + hy - d)])
}

fn aw_t(cfg: &Cfg) -> f64 {
    cfg.pick(1.3, 1.5)
}

/// Four awning poles, their tops cut to the 45-degree underside of the awning, so it sits on them.
fn aw_poles(cfg: &Cfg) -> Manifold {
    let pr = cfg.pick(0.95, 1.1);
    let ins = cfg.pick(1.1, 1.3) + pr + cfg.pick(0.3, 0.4);
    let mut out: Vec<Manifold> = Vec::new();
    let seat = hip(AW_HX, AW_HY, AW_ZE, aw_t(cfg) * 2.0_f64.sqrt() + 0.05);
    let below = bx(-50.0, 50.0, -50.0, 50.0, -1.0, AW_ZE - aw_t(cfg) * 2.0_f64.sqrt() - 0.05);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * (AW_HX - ins), sy * (AW_HY - ins));
            let p = &cyl(x, y, GP - 0.4, pr, 40.0, 20) ^ &(&seat + &below);
            out.extend([p, cone(x, y, GP - 0.2, pr + 0.9, pr + 0.1, 1.0, 20)]);
            // painted bands
            for zz in [GP + 9.0, GP + 11.0, GP + 22.0] {
                out.push(cyl(x, y, zz, pr + cfg.pick(0.3, 0.45), cfg.pick(0.8, 1.2), 20));
            }
        }
    }
    union(&out)
}

/// Judges' stand under the awning (awning frame): a low plank dais with a rug, three seats (a
/// high-backed one in the middle), and a table with the prize cup and bowls.
fn judges(cfg: &Cfg) -> Manifold {
    let zd = GP + 1.6;
    let mut dais = bx(-10.6, 10.6, -5.2, 6.6, GP - 0.1, zd);
    if !cfg.fdm {
        dais = &dais
            - &union(
                &[-2.4, 0.4, 3.2]
                    .into_iter()
                    .map(|y| bx(-11.0, 11.0, y - 0.12, y + 0.12, zd - 0.25, zd + 1.0))
                    .collect::<Vec<_>>(),
            );
    }
    let mut parts = vec![dais];
    // scrolls on the dais front
    for x in [-7.2, 0.0, 7.2] {
        parts.push(cloud_scroll(cfg, &frame(v(x, -5.2, GP + 0.8), v(1.0, 0.0, 0.0), V3(ZUP)), 3.6, Some(cfg.pick(0.7, 0.5))));
    }
    parts.push(felt_rug(cfg, -9.6, 9.6, -4.6, 5.6, zd, false));
    let zf = zd + cfg.pick(0.6, 0.9);
    // side stools with cushions
    for x in [-6.4, 6.4] {
        parts.extend([
            bx(x - 2.2, x + 2.2, 1.6, 5.2, zf - 0.1, zf + 3.0),
            bx(x - 2.5, x + 2.5, 1.3, 5.5, zf + 2.6, zf + 3.6),
            ell(cfg, v(x, 3.4, zf + 3.7), v(2.1, 1.7, 0.8), 24),
        ]);
        parts.push(cloud_scroll(cfg, &frame(v(x, 1.6, zf + 1.4), v(1.0, 0.0, 0.0), V3(ZUP)), 3.4, Some(cfg.pick(0.7, 0.5))));
    }
    parts.extend([
        bx(-2.6, 2.6, 1.4, 6.4, zf - 0.1, zf + 3.8),
        ell(cfg, v(0.0, 3.4, zf + 3.9), v(2.3, 1.9, 0.8), 24),
        bx(-2.9, 2.9, 5.2, 6.5, zf - 0.1, zf + 11.0),
        cyl_y(0.0, zf + 11.0, 2.9, 5.2, 6.5, cfg.seg(32)),
    ]);
    parts.push(eagle_relief(cfg, &frame(v(0.0, 5.2, zf + 9.6), v(1.0, 0.0, 0.0), V3(ZUP)), 4.8, None));
    parts.push(eagle_relief(cfg, &frame(v(0.0, 6.5, zf + 8.6), v(-1.0, 0.0, 0.0), V3(ZUP)), 4.8, None));
    for sx in [-1.0, 1.0] {
        parts.push(bx(sx * 2.6 - 0.55, sx * 2.6 + 0.55, 1.6, 5.4, zf + 3.6, zf + 5.8));
    }
    parts.push(low_table(cfg, 0.0, -2.6, zf, 11.0, 3.4, 3.6, 0.0));
    let zt = zf + 3.6;
    let cup = vec![[0.0, -0.1], [1.0, -0.1], [1.0, 0.4], [0.55, 0.9], [0.55, 1.4], [1.35, 2.4], [1.4, 3.6], [0.0, 3.6]];
    parts.push(revolve(&section(&cup), 24).translate(0.0, -2.6, zt));
    for sx in [-1.0, 1.0] {
        parts.push(horses_ring(0.75, cfg.pick(0.36, 0.52), "y").translate(sx * 1.55, -2.6, zt + 2.6));
    }
    parts.extend([
        bowl(cfg, -3.4, -2.8, zt, 1.0, 0.8),
        bowl(cfg, -4.6, -1.7, zt, 0.75, 0.8),
        jar(cfg, 4.4, -2.2, zt, 0.9, 2.6, false),
    ]);
    union(&parts)
}

/// Barrel war drum on a four-legged stand: laced heads with rims, a zigzag of lacing and
/// a beater lying across the head; the drummer has the other one.
fn war_drum(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let sg = cfg.seg(48);
    let (r, h, zb) = (4.6, 7.4, z + 4.2);
    let prof = vec![[0.0, 0.0], [r * 0.86, 0.0], [r, h * 0.33], [r, h * 0.67], [r * 0.86, h], [0.0, h]];
    let mut parts = vec![revolve(&section(&prof), sg).translate(0.0, 0.0, zb)];
    let rr = cfg.pick(0.42, 0.55);
    // hoops holding the heads
    for zz in [zb + 0.6, zb + h - 0.6] {
        parts.push(cyl(0.0, 0.0, zz - cfg.pick(0.45, 0.6), r * 0.86 + 0.75, cfg.pick(0.9, 1.2), sg));
    }
    let n = cfg.choose(18, 12);
    let pts = (0..n)
        .map(|k| {
            v(
                (r + 0.1) * (2.0 * PI * k as f64 / n as f64).cos(),
                (r + 0.1) * (2.0 * PI * k as f64 / n as f64).sin(),
                zb + (if k % 2 != 0 { h * 0.33 } else { h * 0.67 }),
            )
        })
        .collect::<Vec<_>>();
    // lacing round the waist
    parts.push(horses_rope(&pts, rr, true));
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64;
        let [zz, ze] = if k % 2 != 0 { [zb + h * 0.33, zb + 0.6] } else { [zb + h * 0.67, zb + h - 0.6] };
        parts.push(rod(v((r + 0.1) * a.cos(), (r + 0.1) * a.sin(), zz), v(r * 0.9 * a.cos(), r * 0.9 * a.sin(), ze), rr, 8));
    }
    let lr = cfg.r_haft(cfg.pick(0.65, 0.75));
    // splayed legs and stretchers
    for k in 0..4 {
        let (a, b) = ((45.0 + 90.0 * k as f64).to_radians(), (135.0 + 90.0 * k as f64).to_radians());
        parts.push(rod(v(5.4 * a.cos(), 5.4 * a.sin(), z - 0.4), v(3.6 * a.cos(), 3.6 * a.sin(), zb + 1.0), lr, 12));
        parts.push(rod(v(4.7 * a.cos(), 4.7 * a.sin(), z + 1.9), v(4.7 * b.cos(), 4.7 * b.sin(), z + 1.9), lr * 0.85, 10));
    }
    let zt = zb + h;
    let br = cfg.pick(0.45, 0.6);
    let (p, q) = (v(-3.6, -1.3, zt + br * 0.6), v(2.0, -0.9, zt + br * 0.6));
    parts.extend([rod(p, q, br, 10), ell(cfg, q, v(1.1, 0.9, 0.85), 14)]);
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Hipped felt awning: a 45-degree shell with seam ropes down the hips and slopes, cloud scrolls and
/// an eagle on the slopes, a scalloped valance that drops round the poles, and two finials.
fn awning(cfg: &Cfg) -> Manifold {
    let (hx, hy, ze) = (AW_HX, AW_HY, AW_ZE);
    let (rx, zr) = (hx - hy, ze + hy);
    let d = aw_t(cfg) * 2.0_f64.sqrt();
    let mut parts = vec![hip(hx, hy, ze, 0.0)];
    let rr = cfg.pick(0.5, 0.65);
    let mut seams = vec![cyl_x(0.0, zr - 0.2, rr * 1.2, -rx, rx, 12)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            seams.extend([
                rod(v(sx * rx, 0.0, zr - 0.2), v(sx * hx, sy * hy, ze - 0.2), rr, 12),
                rod(v(sx * rx, 0.0, zr - 0.2), v(sx * rx, sy * hy, ze - 0.2), rr, 12),
            ]);
        }
    }
    parts.push(union(&seams));
    let q = 0.5_f64.sqrt();
    // motifs on the long slopes
    for sy in [-1.0, 1.0] {
        let u_ = if sy < 0.0 { [1.0, 0.0, 0.0] } else { [-1.0, 0.0, 0.0] };
        parts.push(eagle_relief(
            cfg,
            &frame(v(0.0, sy * hy * 0.58, zr - hy * 0.58 - 0.05), V3(u_), v(0.0, -sy * q, q)),
            7.6,
            None,
        ));
        for sx in [-1.0, 1.0] {
            parts.push(cloud_scroll(
                cfg,
                &frame(v(sx * (rx + 3.1), sy * hy * 0.78, zr - hy * 0.78 - 0.05), V3(u_), v(0.0, -sy * q, q)),
                4.6,
                Some(cfg.pick(0.9, 0.6)),
            ));
        }
    }
    // and on the hip ends
    for sx in [-1.0, 1.0] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(sx * (rx + hy * 0.66), 0.0, zr - hy * 0.66 - 0.05), v(0.0, sx, 0.0), v(-sx * q, 0.0, q)),
            6.4,
            Some(cfg.pick(1.0, 0.7)),
        ));
    }
    let vt = cfg.pick(1.1, 1.3);
    let val = bx(-hx, hx, -hy, hy, ze - AW_VAL, ze + 0.05);
    let (n_x, n_y) = (8, 5);
    let (px, py) = (2.0 * hx / n_x as f64, 2.0 * hy / n_y as f64);
    let mut cuts = (1..n_x).map(|k| cyl_y(-hx + px * k as f64, ze - AW_VAL, 1.15, -hy - 1.0, hy + 1.0, 24)).collect::<Vec<_>>();
    for k in 1..n_y {
        cuts.push(cyl_x(-hy + py * k as f64, ze - AW_VAL, 1.15, -hx - 1.0, hx + 1.0, 24));
    }
    parts.push(&val - &union(&cuts));
    // border band along the eave
    let hb = cfg.pick(0.3, 0.45);
    parts.push(bx(-hx - hb, hx + hb, -hy - hb, hy + hb, ze - 1.1, ze));
    let m = union(&parts);
    let void = &(&hip(hx, hy, ze, d) + &bx(-hx, hx, -hy, hy, ze - AW_VAL - 3.0, ze - d + 0.005))
        ^ &bx(-hx + vt, hx - vt, -hy + vt, hy - vt, 0.0, 99.0);
    let m = &m - &void;
    let mut fin: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        fin.extend([
            cyl(sx * rx, 0.0, zr - 1.2, 0.9, 2.6, 16),
            ell(cfg, v(sx * rx, 0.0, zr + 2.0), v(1.25, 1.25, 1.1), 20),
            cone(sx * rx, 0.0, zr + 2.6, cfg.pick(0.6, 0.7), cfg.pick(0.35, 0.5), 2.0, 12),
        ]);
        // corner tassels
        for sy in [-1.0, 1.0] {
            fin.push(ell(cfg, v(sx * (hx - 0.6), sy * (hy - 0.6), ze - AW_VAL), v(0.95, 0.95, 1.3), 14));
        }
    }
    let m = &m + &(&union(&fin) - &void);
    m.translate(AW_CX, AW_CY, 0.0)
}

// ---------------------------------------------------------------- the champion and the hedgehogs
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The champion on his back, head to the right, and the winner on his belly.
fn bout(cfg: &Cfg, bed: f64) -> Vec<Op> {
    // x toward his head, z above the earth; his left side is at -y, toward the front
    let c = v(1.0, 0.5, bed);
    let w = |x: f64, y: f64, z: f64| c + v(x, y, z);
    let ell = |q: V3, r: V3| Ellipsoid(q, r, M3::ID);
    let mut o = vec![
        // wrestler's jacket: back, flanks and sleeves; it leaves the chest bare
        add(ell(w(4.6, 0.0, 2.7), v(5.0, 5.15, 3.7)), 0.0),
        sub(Cuboid(w(4.6, 0.0, 6.0), v(6.0, 3.0, 3.2), 0.2, M3::ID), 0.1),
        // belly, chest, hips, neck
        add(ell(w(0.0, 0.0, 3.6), v(4.6, 4.6, 4.0)), 0.06),
        add(ell(w(5.2, 0.0, 2.9), v(3.8, 4.7, 3.2)), 0.06),
        add(ell(w(-4.2, 0.0, 2.6), v(2.6, 3.8, 2.9)), 0.4),
        add(Cone(w(8.0, 0.0, 2.6), w(11.2, 0.0, 3.6), 1.8, 1.55), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(ell(w(5.4, 1.9 * s, 5.3), v(1.9, 1.8, 0.85)), 0.25));
    }
    // cords drawn over the finished trunk: the tie of the jacket and the waistband
    let trunk = Field::from_ops(&o, cfg.vox(0.2), 0.8);
    let over = |x: f64, z: f64, deg: f64| -> Option<(V3, V3)> {
        let (sn, cs) = deg.to_radians().sin_cos();
        on(&trunk, w(x, 0.0, z), v(0.0, sn, cs), 9.0)
    };
    for (x, z, r) in [(2.8, 3.0, cfg.pick(0.32, 0.5)), (-3.4, 2.8, cfg.pick(0.5, 0.65))] {
        let line = linspace(-100.0, 100.0, 15).filter_map(|a| over(x, z, a)).map(|(p, _)| p).collect::<Vec<_>>();
        o.push(add(vine(&line, &[r; 3]), 0.05));
    }
    if let Some((p, n)) = over(2.8, 3.0, -35.0) {
        // the bow of the tie
        let r = cfg.pick(0.3, 0.5);
        o.push(add(Sphere(p + n * 0.2, 0.55), 0.05));
        for s in [-1.0, 1.0] {
            o.push(add(Ring(p + n * 0.15 + v(0.95 * s, 0.0, 0.0), n, 0.62, r), 0.05));
        }
    }

    // legs: the left one flat on the ground, the right knee drawn up. hip, knee, ankle, tip of the foot, turned-up toe
    let left = [w(-4.6, -2.2, 2.3), w(-10.5, -4.2, 2.1), w(-16.6, -6.0, 1.1), w(-17.0, -6.9, 5.1), w(-16.1, -7.1, 6.1)];
    let right = [w(-4.6, 2.2, 2.4), w(-9.0, 3.6, 6.8), w(-12.6, 4.2, 1.7), w(-15.6, 4.6, 0.95), w(-16.9, 4.7, 2.0)];
    for ([hip, knee, ankle, ball, toe], sole) in [(left, v(-1.0, -0.2, 0.0)), (right, v(0.0, 0.0, -1.0))] {
        let (d, shin) = ((knee - hip).unit(), (ankle - knee).unit());
        o.push(add(Cone(hip, knee, 2.35, 1.6), 0.35));
        o.push(add(Sphere(knee, 1.7), 0.2));
        o.push(add(Ring(hip.lerp(knee, 0.3), d, 2.1, cfg.pick(0.4, 0.55)), 0.06)); // leg of the briefs
        // boot: shaft with a rolled top, foot, sole
        o.push(add(Cone(knee, ankle, 1.35, 1.1), 0.1));
        let top = knee.lerp(ankle, 0.34);
        o.push(add(Cone(top, ankle, 1.7, 1.2), 0.05));
        o.push(add(Ring(top, shin, 1.55, cfg.pick(0.42, 0.55)), 0.05));
        o.push(add(Cone(ankle, ball, 1.2, 0.95), 0.25));
        o.push(add(Cone(ball, toe, 0.9, 0.5), 0.25));
        let m = basis(ball - ankle, sole);
        let mid = ankle.lerp(ball, 0.45) + m.0[1] * 0.95;
        o.push(add(Cuboid(mid, v(1.15, 0.35, 0.5 * (ball - ankle).len() + 0.95), 0.25, m), 0.05));
    }

    // arms: elbows on the ground, hands up, palms toward the winner
    let finger = cfg.r_feature(0.36);
    for s in [-1.0, 1.0] {
        let (shoulder, elbow, wrist) = (w(7.2, 4.2 * s, 2.2), w(5.8, 8.9 * s, 1.15), w(5.0, 9.2 * s, 6.0));
        o.push(add(Sphere(shoulder, 1.95), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.75, 1.3), 0.25));
        o.push(add(Cone(elbow, wrist, 1.3, 0.85), 0.12));
        o.push(add(Ring(wrist, (wrist - elbow).unit(), 0.8, cfg.pick(0.34, 0.5)), 0.05)); // cuff
        let (n, u) = (v(-0.48, -0.88 * s, 0.0).unit(), v(-0.88 * s, 0.48, 0.0).unit());
        let palm = wrist + v(0.0, 0.0, 1.35);
        o.push(add(Cone(wrist, palm, 0.68, 0.6), 0.1));
        o.push(add(Ellipsoid(palm, v(0.95, 0.52, 1.0), M3([u, n, UP])), 0.15));
        for a in cfg.choose(vec![-30.0, -10.0, 10.0, 30.0], vec![-34.0, 0.0, 34.0]) {
            let (sn, cs) = f64::to_radians(a).sin_cos();
            let dir = u * sn + UP * cs;
            o.push(add(Cone(palm + dir * 0.6, palm + dir * 2.4 - n * 0.25, finger, finger), 0.06));
        }
        // the thumbs point at his head
        o.push(add(Cone(palm, palm - u * (1.75 * s) + v(0.0, 0.0, 0.35), finger, finger), 0.08));
    }

    // the hat, squashed under the back of his head, its point and knob behind
    o.push(add(ell(w(12.9, 0.0, 1.0), v(3.3, 3.1, 1.6)), 0.05));
    o.push(add(Ring(w(12.9, 0.0, 0.7), UP, 2.9, 0.8), 0.15));
    o.push(add(Cone(w(15.2, 0.0, 1.2), w(18.0, 0.6, 0.9), 1.5, 0.6), 0.3));
    o.push(add(Sphere(w(18.6, 0.7, 0.8), 0.85), 0.06));
    // the head, raised toward the winner; its -y is the face
    let (sn, cs) = f64::to_radians(25.0).sin_cos();
    let h = Local::new(w(11.6, 0.0, 4.0), M3([v(0.0, -1.0, 0.0), v(sn, 0.0, -cs), v(cs, 0.0, sn)]), 1.0);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, -0.2), (0.7, 0.5), 0.0));
    o.push(add(h.ell([0.0, 0.45, 0.78], [2.0, 1.95, 1.95]), 0.04)); // cropped hair
    for s in [-1.0, 1.0] {
        let hair = cfg.pick(0.3, 0.5);
        o.push(add(h.tube(&[[0.15 * s, -2.4, -0.98], [1.0 * s, -2.1, -1.1], [1.75 * s, -1.75, -1.8]], &[hair, hair, 0.8 * hair]), 0.06));
        let brow = cfg.pick(0.26, 0.4);
        o.push(add(h.tube(&[[0.3 * s, -2.05, 1.0], [0.85 * s, -1.95, 0.82], [1.4 * s, -1.6, 0.5]], &[brow]), 0.08));
    }

    // the winner, turned a little toward his face, in the belt from the judges' table
    let k = Local::new(w(0.0, 0.0, 7.35), rot(0.0, 0.0, 20.0), 1.0);
    o.extend(hedgehog(cfg, &k, [[-3.9, -0.8, 5.5], [3.9, -0.8, 5.5]]));
    o.push(add(Ring(k.p(0.0, 0.2, 2.4), k.dir(0.0, 0.1, 1.0), 1.85, cfg.pick(0.38, 0.5)), 0.04));
    o.push(add(k.disc([0.0, -1.2, 2.4], [0.0, -2.15, 2.4], 1.0, 1.0, 0.12), 0.03));
    o.push(add(k.sphere([0.0, -2.1, 2.4], 0.45), 0.03));
    o
}

/// Hedgehog upright on its hind feet, in the frame h: feet at the origin, facing -Y, 8 units high; `hands`: the right and
/// the left forepaw.
fn hedgehog(cfg: &Cfg, h: &Local, hands: [[f64; 3]; 2]) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.2, 2.9], [1.9, 1.7, 2.7]), 0.0),
        add(h.sphere([0.0, -0.5, 6.0], 1.5), 0.3),
        add(h.cone([0.0, -1.4, 5.9], [0.0, -3.0, 6.2], 0.9, 0.42), 0.25),
        add(h.sphere([0.0, -3.2, 6.35], 0.48), 0.03),
    ];
    let limb = cfg.r_haft(0.5 * h.s);
    for (s, hand) in [-1.0, 1.0].into_iter().zip(hands) {
        o.push(add(h.ell([0.9 * s, -0.9, 0.35], [0.65, 1.15, 0.55]), 0.1));
        o.push(add(h.ell([1.3 * s, -0.55, 7.1], [0.6, 0.4, 0.6]), 0.08));
        o.push(add(h.sphere([0.62 * s, -1.75, 6.6], 0.3), 0.02));
        let (shoulder, paw) = (h.p(1.3 * s, -0.5, 4.3), h.at(V3(hand)));
        o.push(add(Cone(shoulder, paw, limb.max(0.65 * h.s), limb), 0.15));
        o.push(add(Sphere(paw, limb + 0.1), 0.08));
    }
    // coat of spines over the back and the crown; the face and the belly stay free
    let gap: f64 = cfg.pick(0.95, 1.5);
    let tip = cfg.tip(0.12);
    let root = (0.38 * h.s).max(0.28).max(tip);
    for (c, e, low) in [(v(0.0, 0.8, 3.4), v(2.1, 1.75, 3.0), -0.8), (v(0.0, 0.2, 6.3), v(1.65, 1.45, 1.5), -0.3)] {
        o.push(add(h.ell(c.0, e.0), 0.05));
        let mean = (e[0] * e[1] + e[1] * e[2] + e[2] * e[0]) / 3.0;
        let n = (4.0 * PI * mean / (gap * gap)).ceil();
        for i in 0..n as usize {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / n;
            let (sn, cs) = (2.399_963 * i as f64).sin_cos();
            let q = v((1.0 - z * z).sqrt() * cs, (1.0 - z * z).sqrt() * sn, z);
            if q[1] < -0.12 || z < low {
                continue;
            }
            let p = c + q.zip(e, |q, e| 0.9 * q * e);
            let d = (q.zip(e, |q, e| q / e).unit() + v(0.0, 0.2, 0.25)).unit();
            o.push(add(Cone(h.at(p), h.at(p + d * 1.5), root, tip), 0.03));
        }
    }
    o
}

/// The young one on the war drum, a beater raised in its right paw.
fn drummer(cfg: &Cfg, drum: [f64; 2]) -> Vec<Op> {
    // on the free half of the drumhead, beside the beater that lies there
    let h = Local::new(v(drum[0] + 0.76, drum[1] + 1.84, GP + 11.55), rot(0.0, 0.0, 25.0), 0.7);
    let hand = [-3.2, -1.0, 6.2];
    let mut o = hedgehog(cfg, &h, [hand, [3.4, -1.0, 5.0]]);
    let [x, y, z] = hand;
    let (a, b) = (h.p(x + 0.3, y + 0.1, z - 1.5), h.p(x - 1.4, y - 0.7, z + 5.0));
    let r = cfg.pick(0.45, 0.6);
    o.push(add(Cone(a, b, r, r), 0.05));
    o.push(add(Ellipsoid(b, v(0.9, 0.85, 1.1), basis(b - a, v(0.0, 1.0, 0.0))), 0.05));
    o
}

/// The one in the prize cup, head and forepaws over the rim.
fn cup_guest(cfg: &Cfg) -> Manifold {
    // rim of the cup on the judges' table
    let rim = GP + 1.6 + cfg.pick(0.6, 0.9) + 3.6 + 3.6;
    let s = 0.55;
    let h = Local::new(v(AW_CX, AW_CY - 2.6, rim - 4.6 * s), M3::ID, s);
    let m = sculpted(cfg, &hedgehog(cfg, &h, [[-1.7, -2.1, 4.8], [1.7, -2.1, 4.8]]));
    &m ^ &bx(AW_CX - 9.0, AW_CX + 9.0, AW_CY - 12.0, AW_CY + 6.0, rim - 0.4, rim + 9.0)
}
