//! Shaman's Lodge (2x2). Pieces: base, dome.
use crate::geom::{V3, linspace, v};
use crate::kits::arctic_village::{G, clip_plate, drift, fur, hearth_ring, pot, snow_cap, stone_lamp};
use crate::kits::desert::{lip_gap, ring_lip};
use crate::kits::village::{bx, cone, cyl, cyl_y, diff, flat_rod, hull, len2, minmax, rod, scale2, section, sphere, union};
use crate::kits::village_props::{stilts_lashing, stitch_seam};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

const L_RO: f64 = 17.5;
const L_RI: f64 = 15.1;
const L_ZW: f64 = SNOW + 33.0;
const L_FZ: f64 = SNOW + 0.4;
/// dome radius at the rim and rise
const L_HD: f64 = 15.0;
/// dome radius at the rim and rise
const L_RD: f64 = 19.5;
/// cavity cone height (45-degree ceiling)
const L_C: f64 = 12.5;
/// door half-width
const L_DW: f64 = 5.5;
/// carved poles
const L_PX: f64 = 9.0;
/// carved poles
const L_PY: f64 = -(L_RO + 3.2);
/// cross bar
const L_ZB: f64 = SNOW + 36.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 202;
    let mut rng = Rng::new(seed);
    Ok(Built { pieces: vec![("base", l_base(cfg, &mut rng)), ("dome", clip_plate(&l_dome(cfg)))], info: Vec::new() })
}

fn l_wall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(96);
    let wall = &cyl(0.0, 0.0, SNOW - 0.3, L_RO, L_ZW - SNOW + 0.3, s) - &cyl(0.0, 0.0, SNOW, L_RI, 60.0, s);
    let mut cuts = vec![bx(-L_DW, L_DW, -L_RO - 3.0, -L_RI + 1.5, L_FZ - 0.5, SNOW + 31.0)];
    if !cfg.fdm {
        let mut z = SNOW + 3.6;
        while z < L_ZW - 1.5 {
            cuts.push(&cyl(0.0, 0.0, z - 0.17, L_RO + 1.0, 0.34, s) - &cyl(0.0, 0.0, z - 1.0, L_RO - 0.3, 3.0, s));
            let mut a = rng.uniform(0.0, 20.0);
            while a < 360.0 {
                cuts.push(
                    bx(L_RO - 0.3, L_RO + 1.0, -0.17, 0.17, z + 0.17, (z + 2.8).min(L_ZW - 0.6) - 0.17).rotate(0.0, 0.0, a),
                );
                a += rng.uniform(13.0, 19.0);
            }
            z += 2.8;
        }
    }
    let wall = diff(&wall, &cuts);
    let mut parts = vec![wall];
    let n = 30;
    // stone footing course
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        if (a.to_degrees() - 270.0).abs() < 22.0 {
            continue;
        }
        let r = L_RO + 0.2;
        parts.push(
            sphere(1.0, cfg.seg(16))
                .scale(rng.uniform(1.5, 2.0), 1.4, rng.uniform(1.1, 1.5))
                .rotate(0.0, 0.0, a.to_degrees() + 90.0)
                .translate(r * a.cos(), r * a.sin(), SNOW + 0.6),
        );
    }
    // door frame: two posts and a lintel, hide flap tied back on the left
    for s_ in [-1.0, 1.0] {
        let [x0, x1] = minmax(s_ * L_DW, s_ * (L_DW + 1.4));
        parts.push(bx(x0, x1, -L_RO - 0.8, -L_RI + 0.6, SNOW - 0.1, SNOW + 32.6));
    }
    parts.push(bx(-L_DW - 1.4, L_DW + 1.4, -L_RO - 1.0, -L_RI + 0.6, SNOW + 31.0, SNOW + 32.6));
    let flap = sphere(1.0, cfg.seg(32)).scale(1.3, 1.0, 14.0).translate(-L_DW + 0.9, -L_RO + 0.4, SNOW + 16.0);
    parts.push(&flap ^ &bx(-30.0, 30.0, -30.0, 30.0, L_FZ, SNOW + 31.0));
    let band = sphere(1.0, cfg.seg(32)).scale(1.7, 1.4, 14.0).translate(-L_DW + 0.9, -L_RO + 0.4, SNOW + 16.0);
    parts.push(&band ^ &bx(-30.0, 30.0, -30.0, 30.0, SNOW + 17.0, SNOW + 17.0 + cfg.fdm_min(0.8, 1.1)));
    union(&parts)
}

fn l_interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![cyl(0.0, 0.0, SNOW - 0.1, L_RI + 0.1, L_FZ - SNOW + 0.1, cfg.seg(96))];
    parts.push(hearth_ring(cfg, 0.0, 1.0, L_FZ, 3.4, 8, rng));
    parts.push(fur(cfg, -11.0, -3.0, 6.0, 11.5, L_FZ, rng));
    parts.push(fur(cfg, 3.0, 10.5, 6.5, 11.5, L_FZ, rng));
    parts.push(fur(cfg, -12.0, -5.0, -6.5, -1.0, L_FZ, rng));
    // frame drum lying on the fur, beater beside it
    let (dx, dy, dz) = (-8.5, -3.8, L_FZ + cfg.pick(1.0, 1.3) - 0.1);
    let drum = &cyl(dx, dy, dz, 3.0, 1.6, cfg.seg(48)) - &cyl(dx, dy, dz + 0.9, 3.0 - cfg.fdm_min(0.6, 1.0), 2.0, cfg.seg(48));
    parts.push(drum);
    let br = cfg.r_haft(0.45);
    parts.push(rod(v(-4.8, -6.0, L_FZ + br - 0.15), v(-2.0, -8.4, L_FZ + br - 0.15), br, cfg.seg(12)));
    parts.push(sphere(0.9, cfg.seg(16)).translate(-1.8, -8.6, L_FZ + 0.75));
    parts.extend([stone_lamp(cfg, 9.0, 3.5, L_FZ), stone_lamp(cfg, -2.0, 12.5, L_FZ), pot(cfg, 4.6, -2.0, L_FZ, 1.6, 2.0)]);
    parts.extend(l_wall_fittings(cfg));
    union(&parts)
}

/// Turn a part built against the back wall (polar angle 90 degrees) to polar angle a.
fn at(m: &Manifold, a: f64) -> Manifold {
    m.rotate(0.0, 0.0, a - 90.0)
}

/// Painted hide on a hoop on the back wall, a spirit staff leaning on the wall, herb bundles on
/// pegs and a lidded medicine chest. Flat wall pieces sit on a chord of the round wall, thick enough
/// to stay let in at their center.
fn l_wall_fittings(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = Vec::new();
    let yw = L_RI;
    // painted hide on a hoop (back wall, polar angle 90)
    let zc = SNOW + 17.0;
    let hr = 4.2;
    let ht = cfg.pick(1.2, 1.4);
    let hide = cyl_y(0.0, zc, hr, yw - ht - 0.4, yw + 0.3, cfg.seg(40));
    let hoop = &cyl_y(0.0, zc, hr + 0.5, yw - ht - 0.8, yw + 0.3, cfg.seg(40))
        - &cyl_y(0.0, zc, hr - cfg.pick(0.2, 0.7), yw - 5.0, yw + 1.0, cfg.seg(40));
    let mut parts = vec![hide, hoop];
    // raised sun and crescent on the hide
    if !cfg.fdm {
        let yf = yw - ht - 0.4;
        parts.push(cyl_y(0.0, zc + 1.0, 1.3, yf - 0.4, yf + 0.01, cfg.seg(24)));
        parts.extend(
            (0..360)
                .step_by(45)
                .map(|a| bx(-0.25, 0.25, yf - 0.4, yf + 0.01, 1.6, 2.6).rotate(0.0, a as f64, 0.0).translate(0.0, 0.0, zc + 1.0)),
        );
        let cres = &cyl_y(0.0, zc - 2.0, 1.6, yf - 0.4, yf + 0.01, cfg.seg(24))
            - &cyl_y(0.5, zc - 1.6, 1.4, yf - 1.0, yf + 1.0, cfg.seg(24));
        parts.push(cres);
    }
    out.push(union(&parts));
    // spirit staff leaning on the wall at polar angle 200, a disc and three feathers at its head
    let sr = cfg.r_haft(0.6);
    let foot = v(0.0, yw - 2.8, L_FZ - 0.1);
    let head = v(0.0, yw - 0.5, SNOW + 25.0);
    let mut staff = vec![rod(foot, head, sr, cfg.seg(12)), cyl_y(0.0, SNOW + 26.2, 1.4, yw - 1.4, yw - 0.4, cfg.seg(24))];
    let ft = 0.6;
    // FDM: no feathers (audited fragile)
    let feathers: &[f64] = if cfg.fdm { &[] } else { &[-1.0, 0.0, 1.0] };
    for (k, &dx) in feathers.iter().enumerate() {
        staff.push(hull(&[
            bx(dx * 0.5 - ft / 2.0, dx * 0.5 + ft / 2.0, yw - 1.2, yw - 0.6, SNOW + 24.0, SNOW + 24.1),
            bx(
                dx * 1.6 - ft / 2.0,
                dx * 1.6 + ft / 2.0,
                yw - 1.4,
                yw - 0.8,
                SNOW + 20.4 + 0.3 * k as f64,
                SNOW + 21.0 + 0.3 * k as f64,
            ),
        ]));
    }
    out.push(at(&union(&staff), 200.0));
    // herb bundles on pegs (polar angle 35)
    let mut hb = Vec::new();
    for dx in [-2.2, 0.0, 2.2] {
        let pw = cfg.pick(0.4, 0.6);
        hb.push(bx(dx - pw, dx + pw, yw - 2.0, yw + 0.3, SNOW + 21.0, SNOW + 21.0 + 2.0 * pw));
        hb.push(hull(&[
            bx(dx - pw, dx + pw, yw - 1.6 - cfg.pick(0.0, 0.3), yw - 0.8, SNOW + 21.0, SNOW + 21.1),
            bx(dx - 0.9, dx + 0.9, yw - 2.0, yw + 0.3, SNOW + 15.6, SNOW + 16.4),
        ]));
    }
    out.push(at(&union(&hb), 35.0));
    // lidded medicine chest by the wall (polar angle -15)
    let ch = union(&[
        bx(-2.2, 2.2, yw - 4.6, yw - 1.4, L_FZ - 0.1, L_FZ + 2.8),
        hull(&[
            bx(-2.3, 2.3, yw - 4.7, yw - 1.3, L_FZ + 2.79, L_FZ + 2.8),
            bx(-2.0, 2.0, yw - 4.2, yw - 1.8, L_FZ + 3.6, L_FZ + 3.61),
        ]),
    ]);
    out.push(at(&ch, -15.0));
    out
}

fn crescent(cfg: &Cfg) -> CrossSection {
    let o = CrossSection::circle(3.2, cfg.seg(48) as i32);
    let i = CrossSection::circle(2.7, cfg.seg(48) as i32).translate(0.0, 1.5);
    let rr = cfg.pick(0.4, 0.55);
    (&o - &i).offset(-rr, JoinType::Round, 2.0, cfg.seg(24) as i32).offset(rr, JoinType::Round, 2.0, cfg.seg(24) as i32)
}

fn pole_shaft(cfg: &Cfg, x: f64, y: f64, top: f64) -> Manifold {
    cone(x, y, SNOW - 0.3, 1.9, 1.6, top - SNOW + 0.3, cfg.seg(32))
}

fn band(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    hull(&[cyl(x, y, z, r, 0.01, cfg.seg(32)), cyl(x, y, z + 0.5, r + 0.5, 0.6, cfg.seg(32))])
}

/// Crescent pole: banded foot, three stacked lozenges, a face disc, a collar, a crescent top.
fn pole_a(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let top = SNOW + 38.5;
    let mut parts = vec![pole_shaft(cfg, x, y, top), band(cfg, x, y, SNOW + 3.5, 1.85), band(cfg, x, y, SNOW + 5.2, 1.85)];
    let sp = sphere(0.4, cfg.seg(12));
    for zc in [SNOW + 10.0, SNOW + 16.0, SNOW + 22.0] {
        let pts =
            vec![v(0.0, 0.0, 2.6), v(0.0, 0.0, -2.6), v(2.6, 0.0, 0.0), v(-2.6, 0.0, 0.0), v(0.0, 2.6, 0.0), v(0.0, -2.6, 0.0)];
        parts.push(hull(&pts.iter().copied().map(|V3([px, py, pz])| sp.translate(x + px, y + py, zc + pz)).collect::<Vec<_>>()));
    }
    let zf = SNOW + 28.5;
    let t = cfg.pick(1.8, 2.0);
    let disc = cyl_y(x, zf, 3.0, y - t / 2.0 - 0.4, y + t / 2.0, cfg.seg(40));
    let mut cuts = [-1.0, 1.0]
        .into_iter()
        .map(|sx| cyl_y(x + sx * 1.1, zf + 0.6, cfg.pick(0.55, 0.7), y - t / 2.0 - 0.6, y - t / 2.0 - 0.4 + 0.45, cfg.seg(16)))
        .collect::<Vec<_>>();
    cuts.push(bx(x - 1.1, x + 1.1, y - t / 2.0 - 0.6, y - t / 2.0 - 0.4 + 0.45, zf - 1.5, zf - 1.5 + cfg.pick(0.5, 0.7)));
    parts.push(diff(&disc, &cuts));
    parts.push(band(cfg, x, y, SNOW + 34.0, 1.65));
    let c = Manifold::extrude(&crescent(cfg), cfg.pick(1.6, 1.8))
        .translate(0.0, 0.0, -cfg.pick(1.6, 1.8) / 2.0)
        .rotate(90.0, 0.0, 0.0);
    parts.push(c.translate(x, y, top + 2.0));
    union(&parts)
}

/// Sun pole: spiral rib, two wing boards rising at 45 degrees, a rayed sun disc on top.
fn pole_b(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let top = SNOW + 38.5;
    let mut parts = vec![pole_shaft(cfg, x, y, top), band(cfg, x, y, SNOW + 2.4, 1.85)];
    let rr = cfg.pick(0.45, 0.55);
    let mut pts = Vec::new();
    let n = 40;
    for k in 0..n + 1 {
        let f = k as f64 / n as f64;
        let a = 2.0 * PI * 2.5 * f;
        let z = SNOW + 3.5 + 18.0 * f;
        let r = 1.9 - 0.3 * (z - SNOW) / 38.8;
        pts.push(v(x + r * a.cos(), y + r * a.sin(), z));
    }
    for (p, q) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        parts.push(rod(p, q, rr, cfg.seg(10)));
    }
    let t = cfg.pick(1.0, 1.3);
    let wing = section(&[[0.0, 0.0], [4.6, 4.6], [4.6, 6.2], [0.0, 2.4]]);
    for s in [-1.0, 1.0] {
        let mut w = Manifold::extrude(&wing, t).translate(0.0, 0.0, -t / 2.0).rotate(90.0, 0.0, 0.0);
        if s < 0.0 {
            w = w.mirror([1.0, 0.0, 0.0]);
        }
        if !cfg.fdm {
            let grooves =
                [1.6, 2.8, 4.0].map(|u| bx(s * u - 0.17, s * u + 0.17, -t / 2.0 - 0.1, -t / 2.0 + 0.3, u + 0.8, u + 3.0));
            w = diff(&w, &grooves);
        }
        parts.push(w.translate(x, y, SNOW + 25.0));
    }
    parts.push(band(cfg, x, y, SNOW + 33.0, 1.65));
    let zs = top + 2.0;
    let td = cfg.pick(1.6, 1.8);
    let mut disc = cyl_y(x, zs, 2.6, y - td / 2.0, y + td / 2.0, cfg.seg(48));
    if !cfg.fdm {
        disc = diff(
            &disc,
            &[&cyl_y(x, zs, 1.9, y - td / 2.0 - 0.1, y - td / 2.0 + 0.3, cfg.seg(40))
                - &cyl_y(x, zs, 1.5, y - 1.0, y + 1.0, cfg.seg(40))],
        );
    }
    parts.push(disc);
    parts.push(cyl_y(x, zs, 1.0, y - td / 2.0 - 0.4, y + td / 2.0, cfg.seg(24)));
    let tr = cfg.pick(0.7, 0.8);
    for k in 0..5 {
        let a = (10.0 + (40 * k) as f64).to_radians();
        let (cx, cz) = (a.cos(), a.sin());
        let ray = section(&[[-tr, 0.0], [tr, 0.0], [0.0, 2.0]]);
        let r_ = Manifold::extrude(&ray, td * 0.8).translate(0.0, 0.0, -td * 0.4).rotate(90.0, 0.0, 0.0);
        let r_ = r_.rotate(0.0, -(a.to_degrees() - 90.0), 0.0).translate(x + 2.3 * cx, y, zs + 2.3 * cz);
        parts.push(r_);
    }
    union(&parts)
}

fn bone(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = sphere(cfg.pick(0.5, 0.6), cfg.seg(12));
    let k = cfg.pick(0.35, 0.5);
    let shaft = rod(v(x - 1.1, y, z), v(x + 1.1, y, z), k, cfg.seg(10));
    let knobs = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                list.push(s.translate(x + sx * 1.2, y, z + sz * 0.3));
            }
        }
        list
    };
    union(&[vec![shaft], knobs].concat())
}

fn feather(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64) -> Manifold {
    let t = cfg.pick(0.6, 1.0);
    let vane = sphere(1.0, cfg.seg(20)).scale(0.75, t / 2.0, l / 2.0).translate(x, y, z - l / 2.0);
    let quill = rod(v(x, y - t / 2.0, z + 0.2), v(x, y - t / 2.0, z - l + 0.4), cfg.pick(0.3, 0.45), cfg.seg(10));
    union(&[vane, quill])
}

fn charms(cfg: &Cfg) -> Manifold {
    let mut parts = Vec::new();
    let cr = cfg.pick(0.35, 0.5);
    let sp = sphere(cfg.pick(0.55, 0.65), cfg.seg(12));
    for (i, x) in [-5.6, -3.0, -0.4, 2.2, 4.8].into_iter().enumerate() {
        let l = [3.0, 1.8, 2.6, 1.6, 2.8][i];
        let z1 = L_ZB - l;
        parts.push(rod(v(x, L_PY, L_ZB), v(x, L_PY, z1), cr, cfg.seg(10)));
        parts.push(sp.translate(x, L_PY, z1 + 0.9));
        if i % 2 == 0 {
            parts.push(bone(cfg, x, L_PY, z1 - 0.3));
        } else {
            parts.push(feather(cfg, x, L_PY, z1 + 0.2, 3.4));
        }
    }
    union(&parts)
}

fn l_poles(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![pole_a(cfg, -L_PX, L_PY), pole_b(cfg, L_PX, L_PY)];
    parts.push(rod(v(-L_PX, L_PY, L_ZB), v(L_PX, L_PY, L_ZB), cfg.pick(0.8, 0.9), cfg.seg(16)));
    for x in [-L_PX, L_PX] {
        parts.push(stilts_lashing(cfg, x, L_PY, L_ZB - 1.0, 1.65, 2));
        // packing stones and snow at the foot
        for k in 0..4 {
            let a = ((45 + 90 * k) as f64 + rng.uniform(-15.0, 15.0)).to_radians();
            parts.push(sphere(1.0, cfg.seg(14)).scale(1.2, 1.0, 0.8).translate(
                x + 2.2 * a.cos(),
                L_PY + 2.2 * a.sin(),
                SNOW + 0.3,
            ));
        }
        parts.push(snow_cap(cfg, x + 0.8, L_PY + 1.0, SNOW - 0.1, 2.6, 1.8, 1.3));
    }
    parts.push(charms(cfg));
    union(&parts)
}

fn l_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = union(&[cyl(0.0, 0.0, 0.0, L_RO + 5.0, 80.0, cfg.seg(64)), bx(-14.0, 14.0, -G, -12.0, 0.0, 80.0)]);
    let plate = snow_plate(cfg, G, rng, &keep, 3, 2, None);
    let mut dr = Vec::new();
    for V3([ad, a, h]) in [v(25.0, 9.0, 4.5), v(70.0, 11.0, 7.0), v(115.0, 11.0, 7.5), v(160.0, 9.0, 5.5), v(340.0, 6.0, 3.0)] {
        let t = ad.to_radians();
        dr.push(drift(cfg, (L_RO + 0.8) * t.cos(), (L_RO + 0.8) * t.sin(), SNOW - 0.2, a, 5.5, h, ad + 90.0));
    }
    let drifts = &diff(&union(&dr), &[cyl(0.0, 0.0, 0.0, L_RI, 100.0, cfg.seg(64))])
        ^ &bx(-G + 0.7, G - 0.7, -G + 0.7, G - 0.7, 0.0, 100.0);
    let base =
        union(&[plate, l_wall(cfg, rng), drifts, l_interior(cfg, rng), l_poles(cfg, rng), ring_lip(cfg, L_RI, L_ZW, 0.0, None)]);
    clip_plate(&base)
}

/// Point and unit normal on the dome's outer ellipsoid at polar t (0 = rim) and azimuth phi.
fn ell_pt(t: f64, phi: f64, off: f64) -> (V3, V3) {
    let (r, z) = (L_RD * t.cos(), L_HD * t.sin());
    let n = [t.cos() / L_RD, t.sin() / L_HD];
    let n = scale2(n, 1.0 / len2(n));
    let p = v((r + n[0] * off) * phi.cos(), (r + n[0] * off) * phi.sin(), L_ZW + z + n[1] * off);
    let nn = v(n[0] * phi.cos(), n[0] * phi.sin(), n[1]);
    (p, nn)
}

fn l_dome(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(96);
    let outer =
        &sphere(1.0, s).scale(L_RD, L_RD, L_HD).translate(0.0, 0.0, L_ZW) ^ &bx(-30.0, 30.0, -30.0, 30.0, L_ZW, L_ZW + 30.0);
    let mut parts = vec![outer];
    let hem = &cyl(0.0, 0.0, L_ZW, L_RD + 0.5, 1.4, s) - &cyl(0.0, 0.0, L_ZW - 1.0, L_RD - 1.5, 4.0, s);
    parts.push(hem);
    // stitched seams down eight meridians
    let sr = cfg.pick(0.5, 0.6);
    let ts = linspace(0.12, 1.3, 8).collect::<Vec<_>>();
    for k in 0..8 {
        let phi = 2.0 * PI * (k as f64 + 0.5) / 8.0;
        for (ta, tb) in ts[..ts.len() - 1].iter().copied().zip(ts[1..].iter().copied()) {
            let (pa, na) = ell_pt(ta, phi, 0.15);
            let (pb, nb) = ell_pt(tb, phi, 0.15);
            parts.push(stitch_seam(cfg, pa, pb, sr, 2, (na + nb) / 2.0));
        }
    }
    // two binding ropes
    let rr = cfg.pick(0.45, 0.55);
    for tr in [0.35, 0.8] {
        let n = 48;
        let pts = (0..n + 1).map(|i| ell_pt(tr, 2.0 * PI * i as f64 / n as f64, 0.1).0).collect::<Vec<_>>();
        parts.extend(pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()).map(|(p, q)| rod(p, q, rr, cfg.seg(10))));
    }
    // smoke-hole collar and frame-pole ends
    let ztop = L_ZW + L_HD;
    let hole_r = 2.2;
    parts.push(cyl(0.0, 0.0, ztop - 1.2, 3.4, 1.8, cfg.seg(48)));
    let pr = cfg.pick(0.6, 0.65);
    for k in 0..4 {
        let a = (45.0 + (90 * k) as f64).to_radians();
        parts.push(rod(
            v(2.0 * a.cos(), 2.0 * a.sin(), ztop - 3.5),
            v(3.4 * a.cos(), 3.4 * a.sin(), ztop + 3.0),
            pr,
            cfg.seg(12),
        ));
    }
    // snow blanket on the crown and windward (back) side, with lumps on its edge
    let snow = sphere(1.0, s).scale(L_RD + 1.0, L_RD + 1.0, L_HD + 1.0).translate(0.0, 0.0, L_ZW);
    // cut by vertical and horizontal planes, which meet the shell squarely (no feathered edge)
    let half = bx(-60.0, 60.0, -3.0, 60.0, L_ZW + 4.0, L_ZW + 60.0).rotate(0.0, 0.0, 12.0);
    parts.push(diff(&(&snow ^ &half), &[cyl(0.0, 0.0, L_ZW, 4.4, 40.0, cfg.seg(48))]));
    for [phi_d, t] in
        [[60.0, 0.55], [90.0, 0.3], [120.0, 0.55], [30.0, 0.95], [150.0, 0.95], [90.0, 0.75], [0.0, 1.2], [180.0, 1.2]]
    {
        let (p, nrm) = ell_pt(t, phi_d.to_radians(), 0.7);
        let tang = v(-phi_d.to_radians().sin(), phi_d.to_radians().cos(), 0.0);
        parts.push(flat_rod(cfg, p - tang * 1.8, p + tang * 1.8, 1.4, cfg.pick(0.6, 0.7), nrm));
    }
    let cavity = cone(0.0, 0.0, L_ZW - 1.0, L_C + 1.0, 0.0, L_C + 1.0, s);
    let hole = cyl(0.0, 0.0, L_ZW + L_C - 3.0, hole_r, 30.0, cfg.seg(32));
    let dome = diff(&union(&parts), &[cavity, hole, ring_lip(cfg, L_RI, L_ZW, lip_gap(cfg), None)]);
    &dome ^ &bx(-30.0, 30.0, -30.0, 30.0, L_ZW, 200.0)
}
