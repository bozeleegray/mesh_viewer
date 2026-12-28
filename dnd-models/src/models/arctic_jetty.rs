//! Frozen Harbor Jetty (3x1). Pieces: base, roof.
use crate::geom::{V3, v};
use crate::kits::arctic_shore::{G, H, JY0, JY1, ZS, ZT, bent, deck, ice};
use crate::kits::arctic_village::{drift, lying_fish, snow_cap, snow_roof};
use crate::kits::desert::basket;
use crate::kits::swamp::{bollard, dock_punt, fish};
use crate::kits::village::{T, arange, bx, cyl, cyl_y, diff, hull, rod, sphere, union};
use crate::kits::village_masonry::log_walls;
use crate::kits::village_props::ladder;
use crate::kits::village_terrain::SNOW;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const L3: f64 = 1.5 * G;
/// pile x on the 12.7 mm pitch (quarter-square offset)
const JPX: [f64; 4] = [-31.75, -19.05, -6.35, 6.35];
/// log crib under the shack
const CX0: f64 = 16.5;
/// log crib under the shack
const CX1: f64 = 36.0;
/// log crib under the shack
const CY0: f64 = -6.0;
/// log crib under the shack
const CY1: f64 = 10.5;
/// shack shell
const SW: f64 = 19.0;
/// shack shell
const SD: f64 = 14.0;
/// shack shell
const SHW: f64 = 33.5;
const SCX: f64 = 26.5;
const SCY: f64 = 2.5;
/// shack door width and height
const SDZ: f64 = 30.2;
/// shack door width and height
const SDW: f64 = 8.0;
/// fishing hole in the shack floor (x, y, half-size)
const HOLE: V3 = v(29.5, 4.4, 2.2);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 208;
    let mut rng = Rng::new(seed as u64);
    let keep = union(&[
        bx(-L3, L3, JY0 - 1.5, JY1 + 1.5, 0.0, 40.0),
        bx(CX0 - 2.0, L3, -H, H, 0.0, 40.0),
        bx(-33.0, -9.0, -H, -3.5, 0.0, 40.0),
    ]);
    let mut parts = vec![ice(cfg, L3, &mut rng, &keep)];
    parts.extend(JPX.into_iter().map(|x| bent(cfg, x, &mut rng)));
    parts.push(deck(cfg, -L3 + 0.15, CX0 + 0.6, &mut rng));
    parts.extend([crib(cfg), shack(cfg), frozen_boat(cfg, &mut rng)]);
    parts.push(ladder(cfg, [1.0, JY0 - 3.2, SNOW + 0.1], [1.0, JY0 - 0.3, ZT - 0.4], 3.6, 3, 0.65, 0.5, 1.2));
    parts.push(bollard(cfg, -35.2, JY0 + 1.6, ZT - 0.1, 1.3, 3.6));
    parts.push(coil(cfg, -27.0, JY1 - 2.4, ZT));
    parts.extend([
        drift(cfg, -12.0, JY1 - 1.0, ZT - 0.1, 3.4, 1.0, 0.8, 0.0),
        drift(cfg, CX0 + 1.2, CY1 - 1.4, ZT - 0.1, 1.0, 1.2, 0.7, 0.0),
    ]);
    for [x, y, a, b, yaw] in
        [[-6.0, -9.0, 3.6, 1.6, 10.0], [8.0, -9.5, 3.0, 1.4, -15.0], [-30.0, 10.2, 3.0, 1.2, 0.0], [-4.0, 10.0, 3.6, 1.3, 0.0]]
    {
        parts.push(drift(cfg, x, y, SNOW - 0.1, a, b, cfg.pick(0.8, 1.1), yaw));
    }
    let base = union(&parts);
    let V3([hx, hy, hs]) = HOLE;
    let base = diff(&base, &[bx(hx - hs, hx + hs, hy - hs, hy + hs, SNOW - 0.8, ZT + 1.0)]);
    let base = union(&[base, rod(v(hx, hy, ZT + 7.0), v(hx, hy, SNOW - 0.85), cfg.pick(0.35, 0.5), cfg.seg(10))]);
    let base = &base ^ &bx(-L3, L3, -H, H, 0.0, 200.0);
    let (roof, info) = snow_roof(cfg, SW, SD, SHW, &mut Rng::new((seed + 1) as u64), 40.0, 1.8, 1.4, 0.55);
    // stovepipe through the back slope: starts inside the slab, banded cap and a snow cap on top
    let (px, py, pr) = (4.0, 3.2, 1.3);
    let zu = SHW + (SD / 2.0 - py) * 40.0_f64.to_radians().tan();
    let ztop = info.ridge_top + 3.5;
    let pipe = vec![
        cyl(px, py, zu + 0.4, pr, ztop - zu - 0.4, cfg.seg(32)),
        cyl(px, py, ztop - 0.8, pr + 0.5, 0.8, cfg.seg(32)),
        cyl(px, py, ztop - 3.2, pr + 0.35, cfg.fdm_min(0.6, 1.0), cfg.seg(32)),
        snow_cap(cfg, px, py, ztop - 0.1, pr + 0.4, pr + 0.4, 0.9),
    ];
    let roof = union(&[vec![roof], pipe].concat());
    Ok(Built { pieces: vec![("base", base), ("roof", roof.translate(SCX, SCY, ZT))], info: Vec::new() })
}

fn coil(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let rr = cfg.pick(0.55, 0.6);
    let mut parts = Vec::new();
    for (k, r) in [2.2, 1.6].into_iter().enumerate() {
        parts.push(
            &cyl(x, y, z - 0.1 + k as f64 * (2.0 * rr - 0.2), r + rr, 2.0 * rr, cfg.seg(32))
                - &cyl(x, y, z - 1.0, r - rr, 5.0, cfg.seg(32)),
        );
    }
    union(&parts)
}

fn shack(cfg: &Cfg) -> Manifold {
    let (x0, x1, y0, y1) = (SCX - SW / 2.0, SCX + SW / 2.0, SCY - SD / 2.0, SCY + SD / 2.0);
    let zt = ZT + SHW;
    let shell = &bx(x0, x1, y0, y1, ZT - 0.1, zt) - &bx(x0 + T, x1 - T, y0 + T, y1 - T, ZT, zt + 1.0);
    // window
    let mut cuts = vec![
        bx(x0 - 1.0, x0 + T + 1.0, SCY - SDW / 2.0, SCY + SDW / 2.0, ZT, ZT + SDZ),
        bx(SCX - 2.4, SCX + 2.4, y0 - 1.0, y0 + T + 1.0, ZT + 16.0, ZT + 21.0),
    ];
    // vertical plank seams on the outer faces
    if !cfg.fdm {
        let g = 0.34;
        for x in arange(x0 + 2.6, x1 - 0.5, 2.6) {
            for yf in [y0, y1] {
                cuts.push(bx(x - g / 2.0, x + g / 2.0, yf - 0.3, yf + 0.3, ZT, zt + 0.1));
            }
        }
        for y in arange(y0 + 2.6, y1 - 0.5, 2.6) {
            for xf in [x0, x1] {
                cuts.push(bx(xf - 0.3, xf + 0.3, y - g / 2.0, y + g / 2.0, ZT, zt + 0.1));
            }
        }
    }
    let shell = diff(&shell, &cuts);
    let mut adds = Vec::new();
    let cb = cfg.fdm_min(1.2, 1.2);
    // corner battens
    for [sx, xc] in [[-1.0, x0], [1.0, x1]] {
        for [sy, yc] in [[-1.0, y0], [1.0, y1]] {
            adds.push(bx(
                (xc - sx * 0.4).min(xc + sx * (cb - 0.4)),
                (xc - sx * 0.4).max(xc + sx * (cb - 0.4)),
                (yc - sy * 0.4).min(yc + sy * (cb - 0.4)),
                (yc - sy * 0.4).max(yc + sy * (cb - 0.4)),
                ZT - 0.1,
                zt,
            ));
        }
    }
    // door frame and rolled hide curtain under the lintel
    for s in [-1.0, 1.0] {
        let yj = SCY + s * (SDW / 2.0 + 0.5);
        adds.push(bx(x0 - 0.9, x0 + 0.1, yj - 0.6, yj + 0.6, ZT - 0.1, ZT + SDZ + 1.4));
    }
    adds.push(cyl_y(x0 - 0.9, ZT + SDZ + 0.5, 1.0, SCY - SDW / 2.0 - 0.4, SCY + SDW / 2.0 + 0.4, cfg.seg(20)));
    // window sill with a snow cap
    adds.push(bx(SCX - 3.2, SCX + 3.2, y0 - 1.0, y0 + 0.1, ZT + 15.0, ZT + 16.0));
    adds.push(snow_cap(cfg, SCX, y0 - 0.5, ZT + 15.9, 3.0, 0.6, 0.5));
    // fish hung on pegs on the front wall
    let pr = cfg.r_haft(0.45);
    let th = cfg.pick(0.5, 0.6);
    for x in [x0 + 2.6, x0 + 5.0, x1 - 5.0, x1 - 2.6] {
        let zp = ZT + 26.0;
        adds.push(rod(v(x, y0 + 0.3, zp), v(x, y0 - 2.0, zp + 0.3), pr, cfg.seg(12)));
        adds.push(fish(cfg, x, y0 - th + 0.05, zp, 3.6, 0.0));
    }
    // interior: stool, net pile, basket of fish, jigging stick into the hole
    let V3([hx, hy, _]) = HOLE;
    adds.push(cyl(hx - 4.6, hy - 1.0, ZT - 0.1, 1.8, 4.0, cfg.seg(24)));
    let s = sphere(1.0, cfg.seg(16));
    adds.push(hull(&[
        s.scale(2.6, 1.8, 1.0).translate(x0 + T + 3.0, y1 - T - 2.2, ZT + 0.6),
        s.scale(1.6, 1.4, 1.0).translate(x0 + T + 3.6, y1 - T - 2.0, ZT + 1.8),
    ]));
    adds.push(basket(cfg, x1 - T - 2.6, y0 + T + 2.6, ZT - 0.1, 2.2, 2.2, false));
    adds.push(cyl(x1 - T - 2.6, y0 + T + 2.6, ZT, 2.2 - cfg.pick(0.6, 1.0) + 0.05, 1.2, cfg.seg(24)));
    adds.push(lying_fish(cfg, x1 - T - 2.6, y0 + T + 2.6, ZT + 1.1, 30.0, 3.6));
    let sr = cfg.r_haft(0.5);
    let butt = v(hx - 4.4, hy - 0.8, ZT + 4.0);
    let tip = v(hx, hy, ZT + 7.0);
    adds.push(rod(butt, tip, sr, cfg.seg(12)));
    adds.push(rod(tip, v(hx, hy, SNOW - 0.4), cfg.pick(0.35, 0.5), cfg.seg(10)));
    union(&[vec![shell], adds].concat())
}

fn crib(cfg: &Cfg) -> Manifold {
    let (w, d) = (CX1 - CX0, CY1 - CY0);
    let hw = ZS - (SNOW - 0.4);
    let crib = union(&[
        log_walls(cfg, w, d, hw, 1.3, 2.5, 0.8),
        bx(-w / 2.0 + 0.5, w / 2.0 - 0.5, -d / 2.0 + 0.5, d / 2.0 - 0.5, 0.0, hw),
    ]);
    let crib = crib.translate((CX0 + CX1) / 2.0, (CY0 + CY1) / 2.0, SNOW - 0.4);
    let mut plat = bx(CX0, CX1, CY0, CY1, ZS - 0.2, ZT);
    if !cfg.fdm {
        plat = diff(
            &plat,
            &arange(CX0 + 2.8, CX1 - 0.5, 2.8)
                .into_iter()
                .map(|x| bx(x - 0.17, x + 0.17, CY0 - 1.0, CY1 + 1.0, ZT - 0.3, ZT + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    union(&[crib, plat])
}

fn frozen_boat(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let boat = dock_punt(cfg, 0.0, 0.0, 0.0, 20.0, 6.4, 0.0).rotate(6.0, 0.0, 4.0).translate(-21.0, -8.3, SNOW - 1.3);
    let mut parts = vec![
        boat,
        drift(cfg, -24.0, -8.4, SNOW - 0.1, 3.0, 1.6, 1.2, 4.0),
        drift(cfg, -15.0, -7.9, SNOW - 0.1, 2.2, 1.4, 1.0, 4.0),
    ];
    // broken ice chunks round the hull
    for k in 0..9 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.3, 0.3)) / 9.0;
        let (x, y) = (-21.0 + 12.0 * a.cos(), -8.3 + 4.2 * a.sin());
        if y > -4.6 || y < -11.6 {
            continue;
        }
        let sz = rng.uniform(0.8, 1.2);
        let ch = bx(-sz, sz, -sz * 0.8, sz * 0.8, 0.0, sz * 1.1).rotate(rng.uniform(-14.0, 14.0), 0.0, rng.uniform(0.0, 90.0));
        parts.push(ch.translate(x, y, SNOW - 0.4));
    }
    union(&parts)
}
