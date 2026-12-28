//! Hide Tent (1x1). Pieces: base, cover.
use crate::geom::{V3, linspace, modulo, v};
use crate::kits::arctic_village::{ext_y, fur, snow_cap};
use crate::kits::desert::ring_lip;
use crate::kits::village::{at, bx, cone, cyl, cyl_x, flat_rod, make_room, revolve, revolve_part, rod, section, sphere, union};
use crate::kits::village_props::stitch_seam;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// cover outer radius at the hem
const RB: f64 = 10.3;
/// cone height to the apex (above the plate)
const HT: f64 = 25.0;
/// cover top (smoke hole ring)
const HTOP: f64 = 22.0;
/// locating ring lip inner radius
const LIP_RI: f64 = 7.3;
/// vertical hem band height (the cone starts above it)
const HS: f64 = 1.2;
/// cone slope (radius per mm of height)
const SL: f64 = RB / (HT - HS);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 192;
    let mut rng = Rng::new(seed);
    let plate = snow_plate(cfg, 12.7, &mut rng, &cyl(0.0, 0.0, 0.0, 12.0, 10.0, cfg.seg(64)), 2, 0, None);
    let hs = cfg.pick(0.8, 1.0);
    let mut parts = vec![plate, cyl(0.0, 0.0, SNOW - 0.1, 1.8, 0.5, cfg.seg(24))];
    for k in 0..6 {
        let a = ((60 * k) as f64 + 10.0).to_radians();
        parts.push(sphere(hs, cfg.seg(14)).scale(1.0, 1.0, 0.8).translate(2.7 * a.cos(), 2.7 * a.sin(), SNOW + 0.3));
    }
    parts.extend(tent_fittings(cfg));
    parts.extend([
        fur(cfg, -4.3, -0.4, 1.5, 4.3, SNOW, &mut rng),
        fur(cfg, 0.4, 4.3, 1.5, 4.3, SNOW, &mut rng),
        ring_lip(cfg, LIP_RI, SNOW, 0.0, None).translate(0.0, 0.0, 0.0),
        hem_stones(cfg, &mut rng),
    ]);
    let base = &union(&parts) ^ &bx(-12.7, 12.7, -12.7, 12.7, 0.0, 200.0);
    let mut pieces = vec![("base", base), ("cover", &cover(cfg) ^ &bx(-12.7, 12.7, -12.7, 12.7, 0.0, 200.0))];
    make_room(&mut pieces, "base", "cover", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Cover outer surface radius at height h above the plate.
fn ro(h: f64) -> f64 {
    if h < HS { RB } else { RB - SL * (h - HS) }
}

fn rc(h: f64, off: f64) -> f64 {
    ro(h) + off
}

fn az(a: f64, r: f64, z: f64) -> V3 {
    v(r * a.to_radians().cos(), r * a.to_radians().sin(), SNOW + z)
}

/// Revolved cover profile: vertical hem band, then the cone, horizontally offset by off, up to h1.
fn shell(cfg: &Cfg, off: f64, h1: f64, z0: f64) -> Manifold {
    let pts = vec![
        [0.0, SNOW + z0 - 0.1],
        [(RB + off).max(0.0), SNOW + z0 - 0.1],
        [(RB + off).max(0.0), SNOW + HS],
        [(ro(h1) + off).max(0.0), SNOW + h1],
        [0.0, SNOW + h1],
    ];
    let mut out: Vec<[f64; 2]> = Vec::new();
    for p in pts.iter().copied() {
        if out.is_empty() || (p[0] - out[out.len() - 1][0]).abs() > 1e-09 || (p[1] - out[out.len() - 1][1]).abs() > 1e-09 {
            out.push(p);
        }
    }
    revolve(&section(&out), cfg.seg(96))
}

fn wedge(u0: f64, u1: f64, z0: f64, z1: f64) -> Manifold {
    let pts = [
        vec![[0.0, 0.0]],
        (0..4)
            .map(|i| {
                [
                    30.0 * (u0 + (u1 - u0) * i as f64 / 3.0).to_radians().cos(),
                    30.0 * (u0 + (u1 - u0) * i as f64 / 3.0).to_radians().sin(),
                ]
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    Manifold::extrude(&section(&pts), z1 - z0).translate(0.0, 0.0, z0)
}

/// Triangular hide panel lying on the cone between azimuths a1..a2: bottom z_lo, free edge
/// sloping from z_hi at a1 to z_lo at a2 (stair-stepped slices, smoothed by the rolled edge).
fn flap(cfg: &Cfg, a1: f64, a2: f64, z_lo: f64, z_hi: f64, tf: f64) -> Manifold {
    let n = 12;
    let skin = &shell(cfg, tf - 0.2, HT - 1.0, 0.0) - &shell(cfg, -0.5, HT, 0.0);
    let mut parts = Vec::new();
    let mut edge = Vec::new();
    for i in 0..n {
        let (u0, u1) = (a1 + (a2 - a1) * i as f64 / n as f64, a1 + (a2 - a1) * (i + 1) as f64 / n as f64 + 0.4);
        let zt = z_lo + (z_hi - z_lo) * (1.0 - (i as f64 + 0.5) / n as f64);
        parts.push(&skin ^ &wedge(u0, u1, SNOW + z_lo, SNOW + zt));
    }
    for i in 0..n + 1 {
        let u = a1 + (a2 - a1) * i as f64 / n as f64;
        let zt = z_lo + (z_hi - z_lo) * (1.0 - i as f64 / n as f64);
        edge.push(az(u, rc(zt, tf * 0.5), zt));
    }
    let re = cfg.pick(0.8, 0.85);
    // roll the free edge, and hem the bottom and door-side edges
    edge.extend((0..=n).rev().map(|i| az(a1 + (a2 - a1) * i as f64 / n as f64, rc(z_lo, tf * 0.5), z_lo)));
    edge.extend(
        (0..7).map(|i| az(a1, rc(z_lo + (z_hi - z_lo) * i as f64 / 6.0, tf * 0.5), z_lo + (z_hi - z_lo) * i as f64 / 6.0)),
    );
    let mut line: Vec<V3> = Vec::new();
    for (i, &p) in edge.iter().enumerate() {
        if i == 0 || (p - edge[i - 1]).len() > 1e-6 {
            line.push(p);
        }
    }
    let edge = line;
    parts.extend(edge[..edge.len() - 1].iter().copied().zip(edge[1..].iter().copied()).map(|(p, q)| rod(p, q, re, cfg.seg(10))));
    parts.extend(edge.iter().copied().map(|p| at(&sphere(re, cfg.seg(10)), p)));
    union(&parts)
}

fn cover(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(1.2, 1.4);
    let mut cover = &shell(cfg, 0.0, HTOP, 0.0) - &shell(cfg, -1.08 * t, HTOP + 1.0, 0.0);
    if !cfg.fdm {
        cover = &cover - &cyl(0.0, 0.0, SNOW + HTOP - 2.0, 0.5, 3.0, cfg.seg(16));
    }
    // door: triangular opening at the front, 7 mm wide at the hem, apex at SP + 14
    let dw = 3.5;
    let tri = section(&[[-dw * 1.03, SNOW - 0.3], [dw * 1.03, SNOW - 0.3], [0.0, SNOW + 14.0 + 0.3]]);
    let cover = &cover - &ext_y(tri, -20.0, 0.0);
    let mut parts = vec![cover];
    // hide-panel seams along the generators, skipping the door sector
    let rs = cfg.pick(0.6, 1.0);
    for a in (0..360).step_by(45).filter(|&a| a != 270) {
        let (h0, h1) = (2.0, 20.0);
        let p0 = az(a as f64, rc(h0, 0.0), h0);
        let p1 = az(a as f64, rc(h1, 0.0), h1);
        let nrm = v((a as f64).to_radians().cos(), (a as f64).to_radians().sin(), SL);
        parts.push(stitch_seam(cfg, p0, p1, rs, 8, nrm));
    }
    let ring_pts = linspace(0.0, 360.0, 73).map(|a| az(a, rc(10.0, 0.0), 10.0)).collect::<Vec<_>>();
    parts.extend(
        linspace(0.0, 360.0, 73)
            .zip(ring_pts[..ring_pts.len() - 1].iter().copied())
            .zip(ring_pts[1..].iter().copied())
            .map(|((a, p), q)| flat_rod(cfg, p, q, rs, cfg.pick(0.35, 0.5), v(a.to_radians().cos(), a.to_radians().sin(), SL))),
    );
    // poles: eight straight rods just outside the cone, crossing above the top and splaying beyond
    let pr = cfg.pick(0.6, 0.8);
    let off = 0.4;
    for k in 0..8 {
        let a = 22.5 + 45.0 * k as f64;
        let p0 = az(a, ro(HS) + off + SL * HS, 0.0);
        // negative radius: the far side
        let p1 = az(a, ro(HS) + off - SL * (30.0 - HS), 30.0);
        parts.push(rod(p0, p1, pr, cfg.seg(12)));
    }
    let lr = 1.4;
    let ringm = revolve(&CrossSection::circle(cfg.pick(0.5, 0.6), cfg.seg(12) as i32).translate(lr, 0.0), cfg.seg(32));
    parts.push(ringm.translate(0.0, 0.0, SNOW + 24.3));
    // tied-back flap right of the door, its roll, and a tie cord from a toggle on the cover
    let tf = cfg.pick(1.0, 1.2);
    let (a1, a2) = (291.0, 332.0);
    parts.push(flap(cfg, a1, a2, 3.2, 13.0, tf));
    let zc = 7.0;
    let ta = a1 - 11.0;
    parts.push(rod(az(ta, rc(zc, -0.3), zc), az(ta, rc(zc, 1.6), zc), 0.8, cfg.seg(10)));
    let cr = cfg.pick(0.7, 0.8);
    let rcd = rc(zc, tf + cr * 0.6);
    let arc = a1 + 20.0 - ta;
    let tor = revolve_part(&CrossSection::circle(cr, cfg.seg(12) as i32).translate(rcd, 0.0), cfg.seg(48), arc);
    parts.push(tor.rotate(0.0, 0.0, ta).translate(0.0, 0.0, SNOW + zc));
    // snow patches on the windward (+Y) lower slope
    let beta = 1.0_f64.atan2(SL).to_degrees();
    for [az_, h, a_, b] in [[80.0, 4.0, 2.2, 1.5], [108.0, 7.0, 1.8, 1.3], [95.0, 11.0, 1.6, 1.2]] {
        let e = sphere(1.0, cfg.seg(16)).scale(a_, b, 0.5);
        parts.push(at(&e.rotate(0.0, beta, 0.0).rotate(0.0, 0.0, az_), az(az_, rc(h, 0.0), h)));
    }
    union(&parts)
}

fn hem_stones(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    let mut slots = Vec::new();
    for k in 0..8 {
        let c = 45.0 * k as f64;
        if (modulo(c - 270.0 + 180.0, 360.0) - 180.0).abs() < 40.0 {
            continue;
        }
        slots.extend(if [45.0, 90.0, 135.0].contains(&c) { vec![c - 8.0, c + 8.0] } else { vec![c] });
    }
    for a in &slots {
        let r = rng.uniform(1.3, 1.8);
        let mut rr = r;
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        while rr > 0.8 && ((RB + 0.25 + rr) * c).abs().max(((RB + 0.25 + rr) * s).abs()) + rr > 12.65 {
            rr -= 0.05;
        }
        let r_ = RB + 0.25 + rr;
        let z0 = SNOW - 0.15;
        let st = sphere(1.0, cfg.seg(16)).scale(rr, r, 0.6 * r).rotate(0.0, 0.0, *a).translate(r_ * c, r_ * s, z0);
        parts.extend([st, snow_cap(cfg, r_ * c, r_ * s, z0 + 0.6 * r - 0.1, rr * 0.6, r * 0.6, 0.45)]);
    }
    union(&parts)
}

/// A pot hung from a pole tripod over the hearth, a stack of firewood, a stone oil lamp and a
/// bowl beside it, all inside the ring lip and well under the cone (inner radius about 5 mm at
/// 10 mm up).
fn tent_fittings(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = Vec::new();
    let lr = cfg.r_haft(0.45);
    let apex = v(0.0, 0.0, SNOW + 10.0);
    for a in [30.0_f64, 150.0, 270.0] {
        let f = v(3.6 * a.to_radians().cos(), 3.6 * a.to_radians().sin(), SNOW - 0.1);
        out.push(rod(f, apex, lr, cfg.seg(10)));
    }
    out.push(rod(apex, v(0.0, 0.0, SNOW + 4.6), cfg.r_haft(0.35), cfg.seg(10)));
    let mut pot = cone(0.0, 0.0, SNOW + 2.0, 1.5, 1.3, 2.6, cfg.seg(24));
    // FDM: solid pot, lamp and bowl (their rims are sub-line)
    if !cfg.fdm {
        pot = &pot - &cyl(0.0, 0.0, SNOW + 3.8, 0.6, 2.0, cfg.seg(24));
    }
    let bw = cfg.pick(0.6, 0.9);
    // bail across the rim
    out.extend([pot, bx(-1.45, 1.45, -bw / 2.0, bw / 2.0, SNOW + 4.4, SNOW + 4.4 + bw)]);
    let sr = cfg.pick(0.5, 0.6);
    // firewood
    for [y, z] in [[-1.6, sr], [-0.6, sr], [-1.1, 2.5 * sr]] {
        out.push(cyl_x(y, SNOW + z - 0.05, sr, -6.0, -3.4, cfg.seg(12)));
    }
    let mut lamp = cone(4.6, -1.4, SNOW - 0.1, 1.3, 1.5, 0.9, cfg.seg(20));
    let mut bowl = cone(3.4, 3.2, SNOW - 0.1, 1.1, 1.4, 1.0, cfg.seg(20));
    if !cfg.fdm {
        lamp = &lamp - &cyl(4.6, -1.4, SNOW + 0.5, 0.6, 1.0, cfg.seg(20));
        bowl = &bowl - &cyl(3.4, 3.2, SNOW + 0.5, 0.55, 1.0, cfg.seg(20));
    }
    // lamp, bowl, wick
    out.extend([lamp, bowl, cyl(4.6, -0.95, SNOW + 0.4, cfg.pick(0.35, 0.45), 0.8, cfg.seg(10))]);
    out
}
