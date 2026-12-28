//! Whalebone Hut (2x2). Pieces: base, cover.
use crate::geom::{V3, linspace, v};
use crate::kits::arctic_village::{G, ext_y, fur, hearth_ring, snow_cap, stone_lamp};
use crate::kits::desert::{lip_dims, lip_gap, xprism};
use crate::kits::village::{add2, at, bx, cone, cyl, cyl_x, diff, len2, revolve_part, rod, scale2, section, sphere, sub2, union};
use crate::kits::village_props::stitch_seam;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

/// interior half-width
const B_WI: f64 = 12.6;
/// interior front face; apse centre
const B_YF: f64 = -12.0;
/// interior front face; apse centre
const B_YB: f64 = 6.0;
/// stone base top
const B_ZB: f64 = SNOW + 5.0;
/// vault apex above the base top
const B_HT: f64 = 31.0;
/// hide thickness
const B_TC: f64 = 2.4;
const B_WO: f64 = B_WI + B_TC;
/// pointed-arch arc centre offset
const B_C: f64 = (B_HT * B_HT - B_WO * B_WO) / (2.0 * B_WO);
const B_R: f64 = B_WO + B_C;
/// doorway half-width
const B_DW: f64 = 7.0;
/// jawbone arch plane
const B_JY: f64 = -18.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 193;
    let mut rng = Rng::new(seed);
    Ok(Built {
        pieces: vec![("base", b_base(cfg, &mut rng)), ("cover", &b_cover(cfg) ^ &bx(-G, G, -G, G, 0.0, 200.0))],
        info: Vec::new(),
    })
}

fn b_plan(cfg: &Cfg) -> CrossSection {
    &CrossSection::square(2.0 * B_WI, B_YB - B_YF, false).translate(-B_WI, B_YF)
        + &CrossSection::circle(B_WI, cfg.seg(96) as i32).translate(0.0, B_YB)
}

fn ext_z(cs: CrossSection, z0: f64, z1: f64) -> Manifold {
    Manifold::extrude(&cs, z1 - z0).translate(0.0, 0.0, z0)
}

/// Pointed-arch vault section (x, z) offset by off from the outer hide surface, from z = B_ZB - 1 up.
fn arch_cs(cfg: &Cfg, off: f64) -> CrossSection {
    let r = B_R + off;
    let disc = CrossSection::circle(r, cfg.seg(256) as i32);
    let a = &disc.translate(B_C, B_ZB) ^ &disc.translate(-B_C, B_ZB);
    &a ^ &CrossSection::square(80.0, 80.0, false).translate(-40.0, B_ZB - 1.0)
}

fn cavity_cs(cfg: &Cfg) -> CrossSection {
    let zi = B_ZB + ((B_R - B_TC).powi(2) - B_C.powi(2)).sqrt();
    let tri = section(&[[-60.0, zi - 60.0], [60.0, zi - 60.0], [0.0, zi]]);
    &arch_cs(cfg, -B_TC) ^ &tri
}

fn half(cs: CrossSection) -> CrossSection {
    &cs ^ &CrossSection::square(80.0, 80.0, false).translate(0.0, -10.0)
}

/// Straight vault from y0 to the apse center plus the half-revolved apse behind it.
fn vault(cfg: &Cfg, cs: CrossSection, y0: f64) -> Manifold {
    union(&[ext_y(cs.clone(), y0, B_YB + 0.01), revolve_part(&half(cs), cfg.seg(128), 180.0).translate(0.0, B_YB, 0.0)])
}

fn door_cs() -> CrossSection {
    let (zs, za) = (SNOW + 24.0, SNOW + 32.0);
    let w = B_DW;
    section(&[[-w, SNOW - 1.0], [w, SNOW - 1.0], [w, zs], [0.0, za], [-w, zs]])
}

/// Point and outward normal (x, z) on the outer vault surface at height z, side -1 left / +1 right.
fn b_surf(z: f64, side: f64) -> V3 {
    let h = z - B_ZB;
    let x = side * ((B_R.powi(2) - h.powi(2)).sqrt() - B_C);
    let (nx, nz) = (x + side * B_C, h);
    let n = nx.hypot(nz);
    v(x, nx / n, nz / n)
}

fn b_cover(cfg: &Cfg) -> Manifold {
    let yf = B_YF - B_TC;
    let shell = diff(&vault(cfg, arch_cs(cfg, 0.0), yf), &[vault(cfg, cavity_cs(cfg), B_YF)]);
    let shell = &shell ^ &bx(-40.0, 40.0, -40.0, 40.0, B_ZB, 80.0);
    let plan = b_plan(cfg);
    let hem = ext_z(&plan.offset(3.6, JoinType::Round, 2.0, cfg.seg(64) as i32) - &plan, B_ZB, B_ZB + 2.5);
    let hem = &hem ^ &bx(-40.0, 40.0, yf - 1.2, 40.0, 0.0, 80.0);
    let [lw, lh] = lip_dims(cfg);
    let g = lip_gap(cfg);
    let za = B_ZB + lh + g;
    let mut grv = vec![ext_z(
        &plan.offset(lw + g, JoinType::Round, 2.0, cfg.seg(64) as i32)
            - &plan.offset(-g, JoinType::Round, 2.0, cfg.seg(64) as i32),
        B_ZB - 1.0,
        za,
    )];
    let (mut k, s) = (1.0, 0.2);
    while lw + g - k * s > 0.05 {
        let band = &plan.offset(lw + g - k * s, JoinType::Round, 2.0, cfg.seg(64) as i32)
            - &plan.offset(-g, JoinType::Round, 2.0, cfg.seg(64) as i32);
        grv.push(ext_z(band, za + (k - 1.0) * s - 0.01, za + k * s));
        k += 1.0;
    }
    let mut parts = vec![diff(&union(&[shell, hem]), &grv)];
    // whale ribs standing proud of the hide: three across the vault, three radial on the apse
    let rib = &arch_cs(cfg, cfg.pick(1.2, 1.4)) - &arch_cs(cfg, -0.5);
    // blunt the pointed tip
    let rib = &rib ^ &CrossSection::square(80.0, B_HT + 0.9, false).translate(-40.0, B_ZB);
    let rt = 1.0;
    for y in [yf + rt, -4.0, 2.5] {
        parts.push(ext_y(rib.clone(), y - rt, y + rt));
    }
    for az in [40.0_f64, 90.0, 140.0] {
        parts.push(ext_y(half(rib.clone()), -rt, rt).rotate(0.0, 0.0, az).translate(0.0, B_YB, 0.0));
    }
    // rib feet: knuckled bone ends on the hem
    for [x, y] in [[-1.0, yf + rt], [1.0, yf + rt], [-1.0, -4.0], [1.0, -4.0], [-1.0, 2.5], [1.0, 2.5]] {
        parts.push(sphere(1.6, cfg.seg(16)).scale(1.0, 0.9, 1.1).translate(x * (B_WO + 0.5), y, B_ZB + 1.8));
    }
    for az in [40.0_f64, 90.0, 140.0] {
        let a = az.to_radians();
        parts.push(sphere(1.6, cfg.seg(16)).scale(1.0, 0.9, 1.1).translate(
            (B_WO + 0.5) * a.cos(),
            B_YB + (B_WO + 0.5) * a.sin(),
            B_ZB + 1.8,
        ));
    }
    // stitched hide seams at two heights between the ribs
    let rs = cfg.pick(0.6, 1.0);
    for z in [B_ZB + 9.0, B_ZB + 19.0] {
        for side in [-1.0, 1.0] {
            let V3([x, nx, nz]) = b_surf(z, side);
            for (y0, y1) in [(yf + 2.0 * rt + 0.6, -4.0 - rt - 0.6), (-4.0 + rt + 0.6, 2.5 - rt - 0.6), (2.5 + rt + 0.6, B_YB)] {
                parts.push(stitch_seam(cfg, v(x, y0, z), v(x, y1, z), rs, (((y1 - y0) / 1.6) as i64).max(2), v(nx, 0.0, nz)));
            }
        }
        let V3([x, nx, nz]) = b_surf(z, 1.0);
        let r = x;
        for [a0, a1] in [[0.0_f64, 40.0_f64], [40.0, 90.0], [90.0, 140.0], [140.0, 180.0]] {
            let ts = linspace(a0, a1, 4).collect::<Vec<_>>();
            for (mut t0, mut t1) in ts[..3].iter().copied().zip(ts[1..].iter().copied()) {
                if t0 == a0 && a0 > 0.0 {
                    t0 += 4.0;
                }
                if t1 == a1 && a1 < 180.0 {
                    t1 -= 4.0;
                }
                let p0 = v(r * t0.to_radians().cos(), B_YB + r * t0.to_radians().sin(), z);
                let p1 = v(r * t1.to_radians().cos(), B_YB + r * t1.to_radians().sin(), z);
                let tm = ((t0 + t1) / 2.0).to_radians();
                parts.push(stitch_seam(cfg, p0, p1, rs, 3, v(nx * tm.cos(), nx * tm.sin(), nz)));
            }
        }
    }
    // snow lying along the ridge between the ribs
    let zt = B_ZB + B_HT;
    for (y0, y1) in [(-11.0, -5.4), (-2.6, 1.2)] {
        parts.push(sphere(1.0, cfg.seg(20)).scale(2.2, (y1 - y0) / 2.0, 1.4).translate(0.0, (y0 + y1) / 2.0, zt - 0.6));
    }
    let body = union(&parts);
    diff(&body, &[ext_y(door_cs(), yf - 3.0, B_YF + 0.5)])
}

/// Lumpy stones over the outer face of the base wall, in two courses.
fn rubble(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let out = b_plan(cfg).offset(3.2, JoinType::Round, 2.0, cfg.seg(64) as i32);
    let poly = out.to_polygons().swap_remove(0);
    let next = |i: usize| poly[(i + 1) % poly.len()];
    let seglen = (0..poly.len()).map(|i| len2(sub2(next(i), poly[i]))).collect::<Vec<_>>();
    let mut cum = vec![0.0];
    for l in &seglen {
        cum.push(cum[cum.len() - 1] + l);
    }

    let mut stones = Vec::new();
    for (k, z) in [SNOW + 1.3, SNOW + 3.7].into_iter().enumerate() {
        let mut s = rng.uniform(0.0, 2.0) + 1.8 * (k % 2) as f64;
        while s < cum[cum.len() - 1] {
            let i = cum.partition_point(|&c| c < s).saturating_sub(1).min(poly.len() - 1);
            let t = (s - cum[i]) / seglen[i].max(1e-9);
            let d = sub2(next(i), poly[i]);
            let p = add2(poly[i], scale2(d, t));
            if p[0].abs() > B_DW + 1.0 || p[1] > B_YF {
                let ang = d[1].atan2(d[0]).to_degrees();
                let r = rng.uniform(1.5, 2.0);
                stones
                    .push(sphere(1.0, cfg.seg(14)).scale(r * 1.1, 0.9, r * 0.62).rotate(0.0, 0.0, ang).translate(p[0], p[1], z));
            }
            s += rng.uniform(3.3, 4.2);
        }
    }
    stones
}

fn jaw_arch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (xf, zt) = (9.5_f64, SNOW + 37.0);
    let rj = (xf.powi(2) + (zt - SNOW).powi(2)) / (2.0 * xf);
    let th1 = ((zt - SNOW) / rj).asin().to_degrees() + 2.8;
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        let mut pts = Vec::new();
        for t in linspace(0.0, th1, 26) {
            let a = t.to_radians();
            pts.push(v(s * (xf - rj + rj * a.cos()), B_JY, SNOW - 0.2 + rj * a.sin()));
        }
        let radii = linspace(1.8, cfg.pick(0.95, 1.0), pts.len()).collect::<Vec<_>>();
        for ((p, q), r) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()).zip(radii.iter().copied()) {
            parts.push(rod(p, q, r, cfg.seg(16)));
            parts.push(at(&sphere(r, cfg.seg(16)), q));
        }
        parts.push(sphere(2.1, cfg.seg(16)).scale(1.0, 0.8, 1.0).translate(s * xf, B_JY, SNOW + 0.8));
        for k in 0..3 {
            let a = ((120 * k + 30) as f64 + rng.uniform(-15.0, 15.0)).to_radians();
            let rr = rng.uniform(1.4, 1.9);
            let (bx_, by) = (s * xf + 3.0 * a.cos(), B_JY + 2.6 * a.sin());
            parts.push(sphere(rr, cfg.seg(16)).scale(1.0, 1.0, 0.65).translate(bx_, by, SNOW + 0.2));
            parts.push(snow_cap(cfg, bx_, by, SNOW + 0.2 + 0.6 * rr, rr * 0.6, rr * 0.6, 0.45));
        }
    }
    let lr = cfg.pick(1.4, 1.5);
    parts.push(cyl(0.0, B_JY, zt - 2.6, lr, 3.4, cfg.seg(20)));
    parts.push(cyl(0.0, B_JY, zt - 1.6, lr + 0.4, 0.8, cfg.seg(20)));
    union(&parts)
}

fn b_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let hp = G;
    let keep = union(&[
        ext_z(b_plan(cfg).offset(5.5, JoinType::Round, 2.0, cfg.seg(48) as i32), 0.0, 60.0),
        bx(-12.5, 12.5, -hp, B_YF, 0.0, 60.0),
    ]);
    let plate = snow_plate(cfg, hp, rng, &keep, 3, 1, None);
    let plan = b_plan(cfg);
    let wall = ext_z(&plan.offset(3.2, JoinType::Round, 2.0, cfg.seg(64) as i32) - &plan, SNOW - 0.3, B_ZB);
    let [lw, lh] = lip_dims(cfg);
    let lip = ext_z(&plan.offset(lw, JoinType::Round, 2.0, cfg.seg(64) as i32) - &plan, B_ZB - 0.3, B_ZB + lh);
    let gap = bx(-B_DW, B_DW, B_YF - 10.0, B_YF + 0.5, SNOW, B_ZB + 3.0);
    let body = diff(&union(&[vec![wall, lip], rubble(cfg, rng)].concat()), &[gap]);
    let zb = SNOW + 4.0;
    let plat = xprism(
        &section(&[
            [B_YB - 3.0, SNOW - 0.1],
            [B_YB + 20.0, SNOW - 0.1],
            [B_YB + 20.0, zb],
            [B_YB - 1.0, zb],
            [B_YB - 3.0, zb - 2.0],
        ]),
        -20.0,
        20.0,
    );
    let plat = &plat ^ &cyl(0.0, B_YB, SNOW - 0.2, B_WI + 0.2, 6.0, cfg.seg(96));
    let mut items = vec![
        plat,
        fur(cfg, -8.0, -0.5, B_YB + 1.0, B_YB + 8.5, zb, rng),
        fur(cfg, 1.0, 8.5, B_YB + 0.5, B_YB + 7.5, zb, rng),
        cyl_x(B_YB + 10.0, zb + 1.2, 1.3, -4.5, 4.5, cfg.seg(20)),
        hearth_ring(cfg, 0.0, -2.0, SNOW, 3.0, 7, rng),
    ];
    // stone lamp on a flat stone, and a whale-vertebra stool
    items.extend([bx(-9.5, -6.5, -8.5, -5.5, SNOW - 0.1, SNOW + 1.2), stone_lamp(cfg, -8.0, -7.0, SNOW + 1.2)]);
    let (vx, vy) = (7.5, -6.5);
    let vert = &cyl(vx, vy, SNOW - 0.1, 2.5, 2.4, cfg.seg(32)) - &cone(vx, vy, SNOW + 2.0, 1.6, 2.2, 1.0, cfg.seg(24));
    let vert = union(&[
        vert,
        bx(vx - 4.2, vx + 4.2, vy - 0.7, vy + 0.7, SNOW - 0.1, SNOW + 1.4),
        bx(vx - 0.7, vx + 0.7, vy, vy + 4.0, SNOW - 0.1, SNOW + 1.6),
    ]);
    items.push(vert);
    let snow = [[-17.5, 4.0], [16.5, -6.0], [9.0, 21.0]]
        .into_iter()
        .map(|[x, y]| snow_cap(cfg, x, y, SNOW - 0.1, 2.8, 2.0, 1.6))
        .collect::<Vec<_>>();
    let base = union(&[vec![plate, body, jaw_arch(cfg, rng)], items, snow].concat());
    &base ^ &bx(-hp, hp, -hp, hp, 0.0, 200.0)
}
