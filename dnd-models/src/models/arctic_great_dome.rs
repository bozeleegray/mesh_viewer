//! Communal Snow Dome (3x3). Pieces: base, dome.
use crate::geom::v;
use crate::kits::arctic_village::{G, ext_y, fur, platform, pot, snow_cap, stone_lamp, vault_cs};
use crate::kits::desert::{course_grooves, dome_cavity, lip_gap, ring_lip};
use crate::kits::village::{arange, at, bx, cone, cyl, cyl_x, diff, hull, make_room, rod, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;
use std::f64::consts::PI;

const GX: f64 = 3.0;
const GY: f64 = 10.0;
const G_RO: f64 = 24.0;
const G_RI: f64 = 21.2;
const G_RD: f64 = G_RO + 1.0;
const G_ZS: f64 = SNOW + 8.0;
const G_CZ: f64 = 18.0;
/// porch dome centre
const VX: f64 = 3.0;
/// porch dome centre
const VY: f64 = -29.0;
const V_H: f64 = 12.0;
const V_R: f64 = 8.0;
/// tunnel outer / inner half-widths
const T_I: f64 = 4.0;
/// tunnel outer / inner half-widths
const T_O: f64 = 6.0;
const T_ZO: f64 = SNOW + 11.0 - T_O;
const T_ZI: f64 = SNOW + 8.6 - T_I;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 190;
    let mut rng = Rng::new(seed);
    let hp = 1.5 * G;
    let keep = union(&[
        cyl(GX, GY, 0.0, G_RD + 1.5, 40.0, cfg.seg(64)),
        cyl(VX, VY, 0.0, V_R + 1.5, 40.0, cfg.seg(48)),
        bx(GX - 8.0, GX + 8.0, VY, GY - 10.0, 0.0, 40.0),
        bx(-hp, VX, VY - 8.0, VY + 8.0, 0.0, 40.0),
    ]);
    let plate = snow_plate(cfg, hp, &mut rng, &keep, 6, 4, None);
    let sg = cfg.seg(128);
    let ring = &cyl(GX, GY, SNOW - 0.3, G_RO, G_ZS - SNOW + 0.3, sg) - &cyl(GX, GY, SNOW - 1.0, G_RI, G_ZS - SNOW + 3.0, sg);
    let ring = diff(
        &ring,
        &course_grooves(cfg, G_RO, SNOW - 0.6, G_ZS, &mut rng, 2.6)
            .into_iter()
            .map(|c| c.translate(GX, GY, 0.0))
            .collect::<Vec<_>>(),
    );
    // inner tunnel shell end, inside the ring wall
    let y_in = GY - G_RI - 0.4;
    let inner_t = &tunnel_shell(cfg, y_in - VY).translate(GX, y_in, 0.0) - &g_ell(cfg, G_RD + 0.4, G_CZ + 0.4);
    let outer_t = tunnel_shell(cfg, VX + hp - 13.0).rotate(0.0, 0.0, -90.0).translate(VX, VY, 0.0);
    let house = union(&[ring, inner_t, outer_t, porch(cfg)]);
    let ics = vault_cs(cfg, T_I, T_ZI, SNOW);
    let icut = ext_y(ics.clone(), VY, GY).translate(GX, 0.0, 0.0);
    let clip = &icut ^ &bx(-50.0, 50.0, -50.0, 50.0, 0.0, G_ZS - 1.4);
    let outside = &icut - &cyl(GX, GY, 0.0, G_RO, 40.0, sg);
    let ocut = ext_y(ics, -45.0, 0.0).rotate(0.0, 0.0, -90.0).translate(VX, VY, 0.0);
    let pcav = union(&[cyl(VX, VY, SNOW, 5.8, 3.01, cfg.seg(48)), cone(VX, VY, SNOW + 3.0, 5.8, 0.0, 5.8, cfg.seg(48))]);
    let house = diff(&house, &[clip, outside, ocut, pcav]);
    let lip = ring_lip(cfg, G_RI, G_ZS, 0.0, Some(sg as f64)).translate(GX, GY, 0.0);
    let mut drifts =
        [-1.0, 1.0].into_iter().map(|sy| snow_cap(cfg, VX - 22.0, VY + sy * 6.8, SNOW - 0.1, 2.6, 1.6, 1.4)).collect::<Vec<_>>();
    drifts.extend([-1.0, 1.0].into_iter().map(|sx| snow_cap(cfg, GX + sx * 6.9, VY + 9.5, SNOW - 0.1, 1.5, 2.2, 1.2)));
    let base = union(&[vec![plate, house, lip, g_interior(cfg, &mut rng)], drifts].concat());
    let base = &base ^ &bx(-hp, hp, -hp, hp, 0.0, 200.0);
    let mut pieces = vec![("base", base), ("dome", &g_dome(cfg) ^ &bx(-hp, hp, -hp, hp, 0.0, 200.0))];
    make_room(&mut pieces, "base", "dome", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn g_ell(cfg: &Cfg, ro: f64, cz: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(128)).scale(ro, ro, cz).translate(GX, GY, G_ZS);
    &e ^ &bx(GX - ro - 1.0, GX + ro + 1.0, GY - ro - 1.0, GY + ro + 1.0, G_ZS, G_ZS + cz + 1.0)
}

/// Snow-block vault from local y = -L (open end) to y = 0, with ring and arc block joints.
fn tunnel_shell(cfg: &Cfg, l: f64) -> Manifold {
    let ocs = vault_cs(cfg, T_O, T_ZO, SNOW - 0.3);
    let outer = ext_y(ocs.clone(), -l, 0.0);
    let (gw, d, rr) = (cfg.pick(0.5, 0.8), cfg.pick(0.35, 0.6), cfg.pick(0.3, 0.45));
    let mut cuts = Vec::new();
    for (k, y) in arange(-l + 3.0, -2.0, 3.0).into_iter().enumerate() {
        let shell = &ocs.offset(1.0, JoinType::Round, 2.0, 0) - &ocs.offset(-d, JoinType::Round, 2.0, 0);
        cuts.push(ext_y(shell, y, y + gw));
        for &a in if k % 2 == 0 { &[22.5_f64, 67.5, 112.5, 157.5][..] } else { &[45.0, 90.0, 135.0] } {
            let px = T_O * a.to_radians().cos();
            let pz = T_ZO + T_O * a.to_radians().sin();
            cuts.push(rod(v(px, y + gw, pz), v(px, y + 3.0, pz), rr, cfg.seg(8)));
        }
    }
    diff(&outer, &cuts)
}

/// Small solid snow dome over the tunnel junction, with horizontal course grooves.
fn porch(cfg: &Cfg) -> Manifold {
    let e = sphere(1.0, cfg.seg(64)).scale(V_R, V_R, V_H).translate(VX, VY, SNOW - 0.3);
    let e = &e ^ &bx(VX - V_R - 1.0, VX + V_R + 1.0, VY - V_R - 1.0, VY + V_R + 1.0, SNOW - 0.3, SNOW + V_H);
    let (gw, d) = (cfg.pick(0.5, 0.8), cfg.pick(0.35, 0.6));
    let inner = sphere(1.0, cfg.seg(64)).scale(V_R - d, V_R - d, V_H - d).translate(VX, VY, SNOW - 0.3);
    let cuts = arange(SNOW + 2.6, SNOW + V_H - 2.5, 2.6)
        .into_iter()
        .map(|z| &bx(VX - 20.0, VX + 20.0, VY - 20.0, VY + 20.0, z, z + gw) - &inner)
        .collect::<Vec<_>>();
    diff(&e, &cuts)
}

/// Snow-block lamp ledge standing out of the inner ring wall, with a 45-degree underside.
fn ledge(az: f64, z0: f64) -> Manifold {
    let top = bx(G_RI - 2.6, G_RI + 0.6, -2.6, 2.6, z0 - 0.7, z0);
    let foot = bx(G_RI + 0.1, G_RI + 0.6, -2.6, 2.6, z0 - 3.6, z0 - 3.5);
    hull(&[top, foot]).rotate(0.0, 0.0, az).translate(GX, GY, 0.0)
}

fn g_interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let clip = cyl(GX, GY, SNOW - 0.2, G_RI + 0.2, 20.0, cfg.seg(128));
    let zb = SNOW + 5.0;
    let sleep = &platform(GX - 30.0, GX + 30.0, GY + 1.0, GY + 30.0, 5.0, &["y0"]) ^ &clip;
    let zw = SNOW + 3.0;
    let work_l = &platform(GX - 30.0, GX - 7.0, GY - 30.0, GY - 5.0, 3.0, &["x1", "y1"]) ^ &clip;
    let work_r = &platform(GX + 7.0, GX + 30.0, GY - 30.0, GY - 5.0, 3.0, &["x0", "y1"]) ^ &clip;
    let mut parts = vec![
        sleep,
        work_l,
        work_r,
        fur(cfg, GX - 14.0, GX - 5.0, GY + 5.0, GY + 13.0, zb, rng),
        fur(cfg, GX - 3.5, GX + 5.5, GY + 6.0, GY + 14.0, zb, rng),
        fur(cfg, GX + 7.0, GX + 15.0, GY + 4.0, GY + 11.0, zb, rng),
        cyl_x(GY + 16.5, zb + 1.3, 1.4, GX - 8.0, GX + 8.0, cfg.seg(20)),
    ];
    // work platforms: a cooking pot, a scraped hide and a bowl
    parts.extend([
        pot(cfg, GX - 12.0, GY - 9.0, zw, 1.8, 2.3),
        fur(cfg, GX - 18.5, GX - 12.5, GY - 15.0, GY - 10.5, zw, rng),
        pot(cfg, GX + 13.0, GY - 8.5, zw, 1.6, 1.4),
        fur(cfg, GX + 10.5, GX + 17.0, GY - 15.5, GY - 11.0, zw, rng),
    ]);
    // five lamp ledges with stone lamps (none over the entrance)
    for az in [0.0_f64, 90.0, 180.0, 220.0, 320.0] {
        let z0 = SNOW + (if az == 90.0 { 7.0 } else { 6.4 });
        parts.push(ledge(az, z0));
        let r = G_RI - 1.3;
        parts.push(stone_lamp(cfg, GX + r * az.to_radians().cos(), GY + r * az.to_radians().sin(), z0));
    }
    union(&parts)
}

fn g_helix_cuts(cfg: &Cfg) -> Vec<Manifold> {
    let rr = cfg.pick(0.3, 0.55);
    let dep = cfg.pick(0.15, 0.25);
    let pitch = cfg.pick(2.6, 4.0);
    let rad = |h: f64| G_RD * (1.0 - (h / G_CZ).powi(2)).max(0.0).sqrt();
    let surf = |h: f64, t: f64| {
        let r = rad(h);
        let mut n = v(r / G_RD.powi(2) * t.cos(), r / G_RD.powi(2) * t.sin(), h / G_CZ.powi(2));
        n = n / n.len();
        v(GX + r * t.cos(), GY + r * t.sin(), G_ZS + h) + n * (rr - dep)
    };
    let (mut pts, mut t, dt) = (Vec::new(), 0.0, 2.0 * PI / 72.0);
    loop {
        let h = pitch * t / (2.0 * PI);
        if h >= G_CZ || rad(h) < 3.0 {
            break;
        }
        pts.push(surf(h, t));
        t += dt;
    }
    let mut cuts = pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(pts[1..].iter().copied())
        .map(|(a, b)| rod(a, b, rr, cfg.seg(8)))
        .collect::<Vec<_>>();
    cuts.extend(pts.iter().copied().map(|a| at(&sphere(rr, cfg.seg(8)), a)));
    if cfg.fdm {
        return cuts;
    }
    let mut k = 0;
    loop {
        let hk = pitch * k as f64;
        if hk + pitch >= G_CZ || rad(hk + pitch) < 7.0 {
            break;
        }
        let n = ((2.0 * PI * rad(hk + pitch / 2.0) / 5.5) as i64).max(3);
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (k % 2) as f64) / n as f64;
            cuts.push(rod(surf(hk + 0.35, a), surf(hk + pitch - 0.35, a), rr, cfg.seg(8)));
        }
        k += 1;
    }
    cuts
}

/// Recessed ice pane in a four-block frame on the dome at azimuth az (degrees) and height h.
fn g_skylight(cfg: &Cfg, dome: &Manifold, az: f64, h: f64) -> Manifold {
    let r = G_RD * (1.0 - (h / G_CZ).powi(2)).sqrt();
    let th = (h / G_CZ.powi(2)).atan2(r / G_RD.powi(2)).to_degrees();
    let put =
        |m: &Manifold| m.rotate(-th, 0.0, 0.0).translate(0.0, -r, G_ZS + h).rotate(0.0, 0.0, az + 90.0).translate(GX, GY, 0.0);
    let (pw, ph) = (6.5, 5.5);
    let tp = cfg.pick(1.2, 1.4);
    let pocket = bx(-pw / 2.0, pw / 2.0, -4.0, 0.8 + tp, -ph / 2.0, ph / 2.0);
    let pane = bx(-pw / 2.0 - 0.3, pw / 2.0 + 0.3, 0.8, 0.8 + tp + 0.4, -ph / 2.0 - 0.3, ph / 2.0 + 0.3);
    let bw = 1.5;
    let frame = vec![
        bx(-pw / 2.0 - bw, -pw / 2.0 + 0.01, -0.6, 2.6, -ph / 2.0 - bw, ph / 2.0 + bw),
        bx(pw / 2.0 - 0.01, pw / 2.0 + bw, -0.6, 2.6, -ph / 2.0 - bw, ph / 2.0 + bw),
        bx(-pw / 2.0, pw / 2.0, -0.6, 2.6, ph / 2.0 - 0.01, ph / 2.0 + bw),
        bx(-pw / 2.0, pw / 2.0, -0.6, 2.6, -ph / 2.0 - bw, -ph / 2.0 + 0.01),
    ];
    union(&[vec![diff(dome, &[put(&pocket)]), put(&pane)], frame.iter().map(put).collect::<Vec<_>>()].concat())
}

fn g_dome(cfg: &Cfg) -> Manifold {
    let outer = g_ell(cfg, G_RD, G_CZ);
    let cav = dome_cavity(cfg, GX, GY, G_ZS, G_CZ - 3.0);
    let groove = ring_lip(cfg, G_RI, G_ZS, lip_gap(cfg), Some(cfg.seg(128) as f64)).translate(GX, GY, 0.0);
    let d = diff(&outer, &[vec![cav, groove], g_helix_cuts(cfg)].concat());
    let d = g_skylight(cfg, &d, -90.0, 6.5);
    let d = g_skylight(cfg, &d, 35.0, 7.5);
    let key = &sphere(1.0, cfg.seg(128)).scale(G_RD + 0.3, G_RD + 0.3, G_CZ + 0.3).translate(GX, GY, G_ZS)
        ^ &cyl(GX, GY, G_ZS + G_CZ - 2.0, 6.5, 5.0, cfg.seg(48));
    union(&[d, key])
}
