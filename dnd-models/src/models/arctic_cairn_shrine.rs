//! Cairn Shrine (2x2). Piece: base.
use crate::geom::{V3, v};
use crate::kits::arctic_shore::G;
use crate::kits::arctic_village::{drift, lying_fish, pot, snow_cap, stone_lamp};
use crate::kits::village::{at, bx, cyl, cyl_x, hull, rod, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 207;
    let mut rng = Rng::new(seed);
    let r = 19.6;
    let mut stones = Vec::new();
    let mut tops = Vec::new();
    for k in 0..7 {
        let a = (-58.0 + k as f64 * 296.0 / 6.0).to_radians();
        let (st, tp) = standing_stone(cfg, r * a.cos(), r * a.sin(), rng.uniform(11.0, 17.0), a.to_degrees() + 90.0, &mut rng);
        stones.push(st);
        tops.push(tp);
    }
    let mut parts = stones;
    parts.extend(tops.iter().copied().map(|V3([tx, ty, tz])| snow_cap(cfg, tx, ty, tz, 1.4, 1.1, 0.8)));
    // windward (+Y) drift at each foot
    for V3([tx, ty, _]) in tops.iter().copied() {
        parts.push(drift(cfg, tx, ty + 1.6, SNOW - 0.1, 2.6, 1.6, cfg.pick(1.1, 1.3), 0.0));
    }
    let (fx, fy) = (0.0, 5.0);
    parts.push(figure(cfg, fx, fy, &mut rng));
    parts.extend([stack_cairn(cfg, -10.5, 9.5, &mut rng, 4), stack_cairn(cfg, 10.5, 9.0, &mut rng, 3)]);
    // offering stone with a fish, a pot and a stone lamp
    let (ox, oy) = (0.0, -7.0);
    let slab = rough(cfg, ox, oy, SNOW - 0.4, 5.4, 3.8, 1.5, &mut rng, 0.15);
    let zt = SNOW + 2.4;
    parts.push(slab);
    // flat top of the slab
    parts.push(bx(ox - 4.4, ox + 4.4, oy - 2.8, oy + 2.8, SNOW, zt));
    parts.extend([
        lying_fish(cfg, ox - 1.8, oy + 0.9, zt - 0.05, 15.0, 4.2),
        pot(cfg, ox + 2.6, oy + 0.9, zt, 1.4, 2.0),
        stone_lamp(cfg, ox + 0.4, oy - 1.4, zt),
    ]);
    // detail pass: a whalebone rib arch across the open front of the circle, antlers laid before the figure
    parts.extend([rib_arch(cfg, -r - 0.6, 5.2, 16.0), antler_offering(cfg, 0.0, 0.6, 180.0)]);
    let keep = union(&[
        &cyl(0.0, 0.0, 0.0, r + 4.0, 40.0, cfg.seg(48)) - &cyl(0.0, 0.0, -1.0, r - 4.0, 42.0, cfg.seg(48)),
        bx(-9.0, 9.0, -12.0, 9.0, 0.0, 40.0),
        cyl(-10.5, 9.5, 0.0, 4.2, 40.0, cfg.seg(48)),
        cyl(10.5, 9.0, 0.0, 4.2, 40.0, cfg.seg(48)),
    ]);
    parts.insert(0, snow_plate(cfg, G, &mut rng, &keep, 4, 2, None));
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-G, G, -G, G, 0.0, 200.0))], info: Vec::new() })
}

/// Rough block from z0: hull of eight jittered corner spheres inside +/-hx, +/-hy, 0..2hz.
fn rough(cfg: &Cfg, cx: f64, cy: f64, z0: f64, hx: f64, hy: f64, hz: f64, rng: &mut Rng, j: f64) -> Manifold {
    let r = hx.min(hy).min(hz) * 0.55;
    let s = sphere(r, cfg.seg(16));
    let mut pts = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [0.0, 1.0] {
                let o = rng.uniforms(-j, j, 3);
                pts.push(s.translate(
                    cx + sx * (hx - r) + o[0],
                    cy + sy * (hy - r) + o[1],
                    z0 + r + sz * (2.0 * hz - 2.0 * r) + o[2] * 0.5,
                ));
            }
        }
    }
    hull(&pts)
}

/// Tall rough stone h mm high with a slight lean; returns (stone, top point).
fn standing_stone(cfg: &Cfg, x: f64, y: f64, h: f64, yaw: f64, rng: &mut Rng) -> (Manifold, V3) {
    let s = sphere(1.0, cfg.seg(20));
    let lean = rng.uniforms(-0.8, 0.8, 2);
    let (a, b) = (rng.uniform(2.0, 2.6), rng.uniform(1.4, 1.8));
    let mut secs = Vec::new();
    for [f, k] in [[0.0, 1.0], [0.45, 0.92], [0.85, 0.75]] {
        secs.push(s.scale(a * k, b * k, 1.4).translate(lean[0] * f, lean[1] * f, SNOW - 0.5 + 1.4 + f * (h - 2.8)));
    }
    secs.push(s.scale(a * 0.5, b * 0.55, 1.0).translate(lean[0], lean[1], SNOW + h - 1.5));
    let m = hull(&secs).rotate(0.0, 0.0, yaw).translate(x, y, 0.0);
    (m, v(x + lean[0], y + lean[1], SNOW + h - 0.9))
}

fn stack_cairn(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mut parts = Vec::new();
    let mut z = SNOW - 0.3;
    for k in 0..n {
        let r = 3.0 - 0.6 * k as f64;
        let hz = 0.8;
        parts.push(rough(cfg, x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), z, r, r * 0.85, hz, rng, 0.2));
        z += 2.0 * hz - 0.35;
    }
    parts.push(snow_cap(cfg, x, y, z - 0.2, 1.1, 1.0, 0.7));
    union(&parts)
}

/// Stacked-stone figure: two-stone legs, a hip slab, a torso stone, an arm slab and a head.
fn figure(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let z = SNOW - 0.3;
    let mut parts = Vec::new();
    for sx in [-1.0, 1.0] {
        parts.push(rough(cfg, x + sx * 2.5, y, z, 1.4, 1.5, 2.6, rng, 0.3));
        parts.push(rough(cfg, x + sx * 2.5, y, z + 4.9, 1.3, 1.4, 2.5, rng, 0.3));
    }
    let zh = z + 9.6;
    parts.push(rough(cfg, x, y, zh, 4.6, 1.9, 1.2, rng, 0.2));
    let zt = zh + 2.1;
    parts.push(rough(cfg, x, y, zt, 2.0, 1.6, 2.6, rng, 0.3));
    let za = zt + 4.8;
    parts.push(rough(cfg, x, y, za, 7.2, 1.5, 1.1, rng, 0.2));
    let zk = za + 1.9;
    parts.push(rough(cfg, x, y, zk, 1.6, 1.4, 1.8, rng, 0.3));
    parts.extend([
        snow_cap(cfg, x, y, zk + 3.3, 1.3, 1.1, 0.8),
        snow_cap(cfg, x - 5.6, y, za + 2.0, 1.4, 1.0, 0.6),
        snow_cap(cfg, x + 5.4, y, za + 2.0, 1.3, 1.0, 0.6),
        snow_cap(cfg, x + 3.6, y, zh + 2.2, 1.0, 1.0, 0.5),
    ]);
    union(&parts)
}

/// Whalebone arch over the approach: two great curved ribs set in the snow either side of the path,
/// leaning together to cross at the top, lashed there, each tapering toward its tip.
fn rib_arch(cfg: &Cfg, y: f64, half: f64, h: f64) -> Manifold {
    let mut parts = Vec::new();
    let n = 9;
    for s in [-1.0, 1.0] {
        let mut pts = Vec::new();
        let mut rs = Vec::new();
        for k in 0..n + 1 {
            let t = k as f64 / n as f64;
            let x = s * (half - (half + 0.9) * (1.0 - (t * PI / 2.0).cos()));
            let z = SNOW - 0.4 + h * (t * PI / 2.0).sin();
            pts.push(v(x, y + 0.3 * s * t, z));
            rs.push(cfg.pick(1.2, 1.3) - cfg.pick(0.5, 0.35) * t);
        }
        for ((a, ra), (b, rb)) in pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(rs[..rs.len() - 1].iter().copied())
            .zip(pts[1..].iter().copied().zip(rs[1..].iter().copied()))
        {
            parts.push(hull(&[at(&sphere(ra, 12), a), at(&sphere(rb, 12), b)]));
        }
        parts.push(snow_cap(cfg, s * half, y, SNOW - 0.1, 2.0, 1.6, 1.0));
    }
    // lashing where they cross
    parts.push(cyl_x(y, SNOW - 0.4 + h - 0.6, 1.1, -1.4, 1.4, 16));
    union(&parts)
}

/// A pair of antlers on their skull plate laid on the snow as an offering: two curving beams lying
/// flat, each with three tines rising from it.
fn antler_offering(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let r0 = cfg.pick(0.5, 0.6);
    let mut parts = vec![sphere(1.0, 14).scale(1.2, 0.9, 0.6).translate(0.0, 0.0, SNOW + 0.4)];
    for s in [-1.0, 1.0] {
        let pts = vec![
            v(s * 0.6, 0.3, SNOW + 0.6),
            v(s * 2.4, 1.2, SNOW + 0.6),
            v(s * 3.6, 2.8, SNOW + 0.6),
            v(s * 4.0, 4.6, SNOW + 0.6),
        ];
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            parts.push(hull(&[at(&sphere(r0, 10), a), at(&sphere(r0 * 0.9, 10), b)]));
        }
        for p in pts[1..].iter().copied() {
            parts.push(rod(p, v(p[0] + s * 0.3, p[1] - 0.6, p[2] + 2.2), cfg.pick(0.4, 0.5), 8));
        }
    }
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}
