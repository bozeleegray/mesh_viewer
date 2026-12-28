//! Turf Longhouse (3x2). Pieces: base, roof.
use crate::geom::{V3, v};
use crate::kits::arctic_village::{G, fur, icicle, platform, pot, snow_cap};
use crate::kits::desert::{kit_place, xprism};
use crate::kits::village::{
    CLEAR, add2, arange, bx, ccw, cone, cyl, cyl_x, cyl_y, diff, hull, len2, prism, rod, scale2, section, sphere, sub2, union,
};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::{planks, slope_xf, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// turf wall outer extents
const L_X1: f64 = 30.0;
/// turf wall outer extents
const L_Y: f64 = 15.5;
/// turf wall outer extents
const L_X0: f64 = -30.0;
/// turf wall thickness
const L_T: f64 = 3.2;
/// timber end wall outer and inner faces
const L_TO: f64 = -28.6;
/// timber end wall outer and inner faces
const L_TI: f64 = -26.2;
/// interior half-width
const L_IY: f64 = L_Y - L_T;
/// interior back face
const L_IX1: f64 = L_X1 - L_T;
/// stone footing top
const L_FT: f64 = SNOW + 4.0;
/// wall top
const L_ZW: f64 = SNOW + 34.0;
const L_P: f64 = 45.0_f64.to_radians();
/// roof slab thickness
const L_TS: f64 = 3.0;
/// eave overhang
const L_OE: f64 = 1.6;
/// roof half-length
const L_XE: f64 = 31.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 191;
    let mut rng = Rng::new(seed);
    let (hx, hy) = (1.5 * G, G);
    // built with the timber gable at -X, then mirrored so the door end faces +X (the side and 3/4 views)
    Ok(Built {
        pieces: vec![
            ("base", l_base(cfg, &mut rng).mirror([1.0, 0.0, 0.0])),
            ("roof", (&l_roof(cfg, &mut rng) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0)).mirror([1.0, 0.0, 0.0])),
        ],
        info: Vec::new(),
    })
}

/// Face-local turf coursing: horizontal strip joints and, in resin, a herringbone course every
/// fourth course (alternating lean; shallow, so the groove flanks stay a small share of the surface).
fn turf_cuts(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng) -> Vec<Manifold> {
    let V3([pitch, gw, d]) = cfg.choose(v(2.6, 0.5, 0.4), v(3.4, 0.9, 0.5));
    let mut cuts = Vec::new();
    for (k, z) in arange(z0, z1 - 1.0, pitch).into_iter().enumerate() {
        cuts.push(bx(-l / 2.0 - 1.0, l / 2.0 + 1.0, -1.0, d, z, z + gw));
        if cfg.fdm || k % 4 != 2 || z + pitch > z1 - 0.5 {
            continue;
        }
        let sgn = if k / 4 % 2 != 0 { 1.0 } else { -1.0 };
        // stop short of the strip joints
        let band = bx(-l / 2.0 + 1.0, l / 2.0 - 1.0, -1.0, 1.0, z + gw + 0.4, z + pitch - 0.4);
        let diag = union(
            &arange(-l / 2.0 + 1.0 + rng.uniform(0.0, 1.0), l / 2.0, 2.4)
                .into_iter()
                .map(|u| {
                    bx(-0.2, 0.2, -1.0, 0.22, -2.5, 2.5).rotate(0.0, sgn * 45.0, 0.0).translate(u, 0.0, z + (gw + pitch) / 2.0)
                })
                .collect::<Vec<_>>(),
        );
        cuts.push(&diag ^ &band);
    }
    cuts
}

fn l_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (hx, hy) = (1.5 * G, G);
    let keep = union(&[bx(L_X0 - 1.8, L_X1 + 1.8, -L_Y - 1.8, L_Y + 1.8, 0.0, 60.0), bx(-hx, L_X0, -9.0, 9.0, 0.0, 60.0)]);
    let plate = snow_plate(cfg, hx, rng, &keep, 4, 3, Some(hy));
    let fo = 0.8;
    let footing = bx(L_X0 - fo, L_X1 + fo, -L_Y - fo, L_Y + fo, SNOW - 0.1, L_FT);
    let mut st = Vec::new();
    for (side, c, l) in [
        ("-y", -L_Y - fo, 2.0 * (L_X1 + fo)),
        ("+y", L_Y + fo, 2.0 * (L_X1 + fo)),
        ("-x", L_X0 - fo, 2.0 * (L_Y + fo)),
        ("+x", L_X1 + fo, 2.0 * (L_Y + fo)),
    ] {
        st.push(kit_place(&stone_texture(l, SNOW, L_FT, rng, 0, [1.8, 2.2], [3.0, 5.0], 0.35, [0.15, 0.4], true, 0.0), side, c));
    }
    let turf = &bx(L_X0, L_X1, -L_Y, L_Y, SNOW - 0.1, L_ZW) - &bx(L_X0 - 1.0, L_IX1, -L_IY, L_IY, SNOW - 1.0, L_ZW + 1.0);
    let mut cuts = Vec::new();
    for (side, c, l) in [("-y", -L_Y, L_X1 - L_X0), ("+y", L_Y, L_X1 - L_X0), ("+x", L_X1, 2.0 * L_Y)] {
        cuts.extend(turf_cuts(cfg, l, L_FT, L_ZW, rng).into_iter().map(|m| kit_place(&m, side, c)));
    }
    let turf = diff(&turf, &cuts);
    // timber end wall: vertical planks, corner posts, wall plate
    let timber = bx(L_TO, L_TI, -L_IY - 0.01, L_IY + 0.01, SNOW - 0.1, L_ZW);
    let pg = arange(-L_IY + 2.6, L_IY - 1.0, 2.6)
        .into_iter()
        .map(|y| bx(L_TO - 0.1, L_TO + 0.3, y - 0.17, y + 0.17, SNOW, L_ZW))
        .collect::<Vec<_>>();
    let timber = diff(&timber, &pg);
    let mut trim = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(L_TO - 0.8, L_TO + 0.1, s * L_IY - 1.6 * f64::from(s > 0.0), s * L_IY + 1.6 * f64::from(s < 0.0), L_FT, L_ZW))
        .collect::<Vec<_>>();
    trim.push(bx(L_TO - 0.8, L_TO + 0.1, -L_IY, L_IY, L_ZW - 2.0, L_ZW));
    // door: frame posts and a wide lintel; blunt icicles under the lintel where wall stands behind them
    let (dw, dh) = (6.5, SNOW + 31.5);
    trim.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| bx(L_TO - 0.8, L_TO + 0.1, s * dw - 1.5 * f64::from(s < 0.0), s * dw + 1.5 * f64::from(s > 0.0), SNOW, dh)),
    );
    trim.push(bx(L_TO - 1.0, L_TO + 0.1, -11.0, 11.0, dh, dh + 2.0));
    for [y, lc] in [[-10.2, 3.6], [-9.0, 2.4], [9.1, 3.2], [10.3, 2.2]] {
        trim.push(icicle(cfg, L_TO - 0.5, y, dh + 0.2, lc));
    }
    let body = union(&[vec![footing], st, vec![turf, timber], trim].concat());
    let body = diff(&body, &[bx(L_X0 - 3.0, L_TI + 0.5, -dw, dw, SNOW, dh), bx(L_X0 - 3.0, L_TO, -dw, dw, SNOW, L_FT + 1.0)]);
    let sill = bx(L_X0 - fo + 0.2, L_TI, -dw, dw, SNOW - 0.1, SNOW + 0.6);
    // door leaf swung inward against the left jamb
    let lt = cfg.pick(1.2, 1.4);
    let leaf = planks(L_TI, L_TI + 12.0, SNOW + 0.2, SNOW + 30.8, -dw + 0.1, -dw + 0.1 + lt, true, 2.6, 0.3);
    let straps = [SNOW + 5.0, SNOW + 25.0]
        .into_iter()
        .map(|z| bx(L_TI + 0.4, L_TI + 11.4, -dw - 0.3, -dw + 0.6, z, z + cfg.fdm_min(0.9, 1.1)))
        .collect::<Vec<_>>();
    // interior: long hearth and fur-covered side benches
    let zb = SNOW + 4.0;
    let benches = vec![
        platform(-12.0, L_IX1 + 0.1, L_IY - 5.4, L_IY + 0.1, 4.0, &["y0"]),
        platform(-12.0, L_IX1 + 0.1, -L_IY - 0.1, -L_IY + 5.4, 4.0, &["y1"]),
    ];
    let hs = cfg.pick(0.9, 1.1);
    let mut kerb = Vec::new();
    for x in arange(-8.0, 10.1, 2.25) {
        for y in [-2.6, 2.6] {
            kerb.push(sphere(hs * rng.uniform(1.0, 1.2), cfg.seg(14)).scale(1.1, 1.0, 0.8).translate(x, y, SNOW + 0.3));
        }
    }
    for y in [-1.3, 0.0, 1.3] {
        for x in [-9.2, 11.2] {
            kerb.push(sphere(hs, cfg.seg(14)).scale(1.0, 1.0, 0.8).translate(x, y, SNOW + 0.3));
        }
    }
    let lr = cfg.pick(0.7, 0.75);
    let hearth = vec![
        bx(-8.0, 10.0, -1.8, 1.8, SNOW - 0.1, SNOW + 0.4),
        cyl_x(-0.6, SNOW + 0.4 + lr, lr, -3.0, 4.0, cfg.seg(12)),
        rod(v(-1.5, 0.9, SNOW + 0.4 + lr), v(3.5, -0.4, SNOW + 0.4 + lr), lr, cfg.seg(12)),
    ];
    let mut items = vec![
        fur(cfg, -6.0, 2.0, L_IY - 4.6, L_IY - 0.6, zb, rng),
        fur(cfg, 8.0, 16.0, L_IY - 4.8, L_IY - 0.8, zb, rng),
        fur(cfg, -4.0, 4.0, -L_IY + 0.6, -L_IY + 4.6, zb, rng),
        fur(cfg, 14.0, 22.0, -L_IY + 0.8, -L_IY + 4.8, zb, rng),
        pot(cfg, 20.0, 0.0, SNOW, 2.0, 2.6),
    ];
    items.extend(l_fittings(cfg));
    // snow: patches on the footing ledge and drifts against the walls
    let mut snow = [-18.0, -4.0, 12.0, 24.0]
        .into_iter()
        .flat_map(|x| [-1.0, 1.0].into_iter().map(move |s| snow_cap(cfg, x, s * (L_Y + 0.4), L_FT - 0.1, 2.6, 0.6, 0.5)))
        .collect::<Vec<_>>();
    snow.extend([-9.0, 6.0].into_iter().map(|y| snow_cap(cfg, L_X1 + 0.6, y, SNOW - 0.1, 2.4, 4.0, 2.6)));
    snow.extend(
        [[-20.0, 1.0], [16.0, -1.0], [4.0, 1.0]]
            .into_iter()
            .map(|[x, s]| snow_cap(cfg, x, s * (L_Y + 0.6), SNOW - 0.1, 4.5, 2.2, 2.2)),
    );
    // detail pass: a driftwood pile and a pelt frame along the -y wall, an upturned skin boat on trestles
    // along the +y wall, a chopping block with an axe by the door
    let mut r4 = Rng::new(191 + 13);
    let yard = vec![
        l_logpile(cfg, 2.0, 16.0, -L_Y - 0.6, &mut r4),
        l_pelt_frame(cfg, -16.0, -21.0),
        l_boat(cfg, 0.0, 20.8),
        l_chopping_block(cfg, -34.2, -13.0),
    ];
    let base = union(&[vec![plate, body, sill, leaf], straps, benches, kerb, hearth, items, snow, yard].concat());
    &base ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0)
}

/// Driftwood stacked against a long wall outside (wall face at y = y_wall, pile toward -y): three
/// rows of crooked logs between two stakes, with a snow cap on top.
fn l_logpile(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    let r = 1.0;
    for row in 0..3 {
        for k in 0..3 - row {
            let y = y_wall - r - k as f64 * 1.9 - row as f64 * 0.95;
            let z = SNOW - 0.45 + r + row as f64 * 1.65;
            let a = v(x0 + rng.uniform(-0.6, 0.4), y + rng.uniform(-0.2, 0.2), z);
            let b = v(x1 + rng.uniform(-0.4, 0.6), y + rng.uniform(-0.2, 0.2), z + rng.uniform(-0.2, 0.2));
            parts.push(rod(a, b, r * rng.uniform(0.85, 1.1), cfg.seg(12)));
        }
    }
    for x in [x0 - 0.6, x1 + 0.6] {
        parts.push(rod(v(x, y_wall - 3.0, SNOW - 0.3), v(x, y_wall - 3.2, SNOW + 6.4), cfg.r_haft(0.55), cfg.seg(10)));
    }
    parts.push(snow_cap(cfg, (x0 + x1) / 2.0, y_wall - 1.6, SNOW + 4.6, (x1 - x0) / 2.0, 1.4, 0.9));
    union(&parts)
}

/// Pelt stretched in a pole frame standing on the snow: two uprights, top and bottom bars and a
/// pelt panel (plane XZ) laced into the opening.
fn l_pelt_frame(cfg: &Cfg, xc: f64, y: f64) -> Manifold {
    let pr = cfg.r_haft(0.55);
    let mut parts = Vec::new();
    for x in [xc - 4.2, xc + 4.2] {
        parts.push(rod(v(x, y, SNOW - 0.3), v(x, y, SNOW + 13.0), pr, cfg.seg(10)));
    }
    for z in [SNOW + 2.4, SNOW + 12.0] {
        parts.push(rod(v(xc - 5.0, y, z), v(xc + 5.0, y, z), pr, cfg.seg(10)));
    }
    let t = cfg.pick(0.8, 1.1);
    let pelt = hull(
        &[
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [-1.0, 1.0]
                        .into_iter()
                        .map(move |sz| cyl_y(xc + sx * 2.2, SNOW + 7.2 + sz * 3.0, 0.8, y - t / 2.0, y + t / 2.0, 16))
                })
                .collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .map(|sx| cyl_y(xc + sx * 3.0, SNOW + 7.2, 0.6, y - t / 2.0, y + t / 2.0, 16))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    parts.push(pelt);
    let lr = cfg.r_haft(0.4);
    let zc = SNOW + 7.2;
    // lacing to the uprights
    for dz in [-2.4_f64, 0.0, 2.4] {
        let xe = 3.0 * (1.0 - (dz / 4.0).powi(2)).max(0.0).sqrt() - 0.3;
        for s in [-1.0, 1.0] {
            parts.push(rod(v(xc + s * xe, y, zc + dz), v(xc + s * 4.2, y, zc + dz), lr, cfg.seg(8)));
        }
    }
    // and to the bars
    for [zb, ze] in [[SNOW + 2.4, zc - 3.7], [SNOW + 12.0, zc + 3.7]] {
        parts.push(rod(v(xc, y, zb), v(xc, y, ze), lr, cfg.seg(8)));
    }
    union(&parts)
}

/// Small skin boat turned upside down on two trestles to keep it off the snow: a hull of an
/// ellipsoid half with gunwale rim and frame ribs (resin), on X-legged trestles, with snow on the keel.
fn l_boat(cfg: &Cfg, xc: f64, y: f64) -> Manifold {
    let (l, w) = (20.0, 6.0);
    let zt = SNOW + 4.6;
    let hull_ = &sphere(1.0, cfg.seg(40)).scale(l / 2.0, w / 2.0, 3.2).translate(xc, y, zt)
        ^ &bx(xc - l, xc + l, y - w, y + w, zt, zt + 5.0);
    let rim = &sphere(1.0, cfg.seg(40)).scale(l / 2.0 + 0.3, w / 2.0 + 0.3, 0.9).translate(xc, y, zt + 0.45)
        ^ &bx(xc - l, xc + l, y - w, y + w, zt, zt + 0.9);
    let mut parts = vec![hull_.clone(), rim];
    if !cfg.fdm {
        parts[0] = diff(
            &hull_,
            &arange(xc - 7.5, xc + 7.6, 2.5)
                .into_iter()
                .map(|x| {
                    &bx(x - 0.15, x + 0.15, y - w, y + w, zt + 0.6, zt + 5.0)
                        - &sphere(1.0, cfg.seg(40)).scale(l / 2.0 - 0.35, w / 2.0 - 0.35, 2.85).translate(xc, y, zt)
                })
                .collect::<Vec<_>>(),
        );
    }
    let lr = cfg.r_haft(0.55);
    for x in [xc - 5.5, xc + 5.5] {
        for s in [-1.0, 1.0] {
            parts.push(rod(v(x, y - s * 2.4, SNOW - 0.3), v(x, y + s * 1.6, zt + 0.2), lr, cfg.seg(10)));
        }
        parts.push(rod(v(x, y - 2.8, zt + 0.1), v(x, y + 2.8, zt + 0.1), lr, cfg.seg(10)));
    }
    parts.push(snow_cap(cfg, xc + 1.0, y, zt + 3.0, 5.5, 1.6, 0.7));
    union(&parts)
}

/// Chopping block by the door with an axe stuck in it.
fn l_chopping_block(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let blk = cyl(x, y, SNOW - 0.1, 1.9, 3.4, cfg.seg(20));
    let zt = SNOW + 3.3;
    let handle = rod(v(x + 0.2, y, zt + 0.6), v(x + 1.0, y + 2.6, zt + 4.0), cfg.r_haft(0.45), cfg.seg(10));
    let hb = cfg.pick(0.6, 1.0);
    let head = hull(&[
        bx(x - 0.4, x + 0.8, y - hb / 2.0, y + hb / 2.0, zt - 0.4, zt + 1.0),
        bx(x - 1.1, x - 0.9, y - hb / 2.0, y + hb / 2.0, zt - 0.9, zt + 1.4),
    ]);
    union(&[blk, handle, head])
}

/// Roof posts in pairs at the bench edges with tie beams (dried fish hanging from the middle
/// one), a cooking pot hung from a tripod over the hearth, and a warp-weighted loom against the
/// back wall.
fn l_fittings(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = Vec::new();
    let pr = cfg.pick(1.0, 1.1);
    let yp = L_IY - 5.6;
    // clear of the roof's locating lip
    let zt = L_ZW - 4.5;
    for x in [-8.0, 6.0, 20.0] {
        for s in [-1.0, 1.0] {
            out.push(cyl(x, s * yp, SNOW - 0.1, pr, zt - SNOW + 0.1, cfg.seg(16)));
        }
        out.push(cyl_y(x, zt - 0.9, cfg.pick(0.9, 1.0), -yp - pr, yp + pr, cfg.seg(16)));
    }
    let cr = cfg.r_haft(0.4);
    // dried fish on cords
    for [y, l] in [[-3.0, 5.0], [0.0, 6.0], [3.0, 4.6]] {
        let zf = zt - 1.8 - 2.0;
        out.push(rod(v(6.0, y, zt - 1.6), v(6.0, y, zf + 0.4), cr, cfg.seg(10)));
        out.push(sphere(1.0, cfg.seg(16)).scale(0.55, 0.9, l / 2.0).translate(6.0, y, zf - l / 2.0 + 0.6));
        let tt = cfg.pick(0.35, 0.6);
        // tail
        out.push(hull(&[
            bx(6.0 - tt, 6.0 + tt, y - 0.3, y + 0.3, zf - l + 0.9, zf - l + 1.0),
            bx(6.0 - tt, 6.0 + tt, y - 1.0, y + 1.0, zf - l - 0.4, zf - l - 0.2),
        ]));
    }
    // tripod over the hearth with a hung pot
    let lr = cfg.r_haft(0.5);
    let apex = v(1.0, 0.0, SNOW + 11.0);
    for a in [0.0_f64, 120.0, 240.0] {
        let (fx, fy) = (1.0 + 3.4 * a.to_radians().cos(), 3.4 * a.to_radians().sin());
        out.push(rod(v(fx, fy, SNOW - 0.1), apex, lr, cfg.seg(10)));
    }
    out.push(rod(apex, v(1.0, 0.0, SNOW + 5.6), cfg.r_haft(0.4), cfg.seg(10)));
    let pot = &cone(1.0, 0.0, SNOW + 2.4, 1.8, 1.5, 3.0, cfg.seg(24)) - &cyl(1.0, 0.0, SNOW + 4.4, 0.8, 2.0, cfg.seg(24));
    out.extend([pot, cyl(1.0, 0.0, SNOW + 5.3, 0.6, 0.4, cfg.seg(12))]);
    // warp-weighted loom leaning on the back wall: uprights, top beam, cloth panel, weights
    let xw = L_IX1;
    let ct = cfg.pick(0.8, 1.2);
    for s in [-1.0, 1.0] {
        out.push(rod(v(xw - 2.4, s * 4.4, SNOW - 0.1), v(xw - 0.5, s * 4.4, SNOW + 21.0), pr, cfg.seg(12)));
    }
    out.push(cyl_y(xw - 0.8, SNOW + 19.8, pr, -5.4, 5.4, cfg.seg(16)));
    let cloth = hull(&[
        bx(xw - 1.0 - ct, xw - 1.0, -3.4, 3.4, SNOW + 19.0, SNOW + 19.1),
        bx(xw - 1.9 - ct, xw - 1.9, -3.4, 3.4, SNOW + 8.0, SNOW + 8.1),
    ]);
    out.push(cloth);
    out.extend(
        arange(-3.0, 3.1, 1.5).into_iter().map(|y| sphere(0.8, cfg.seg(12)).translate(xw - 2.0 - ct / 2.0, y, SNOW + 7.3)),
    );
    // shed rod
    out.push(cyl_y(xw - 2.0 - ct / 2.0, SNOW + 8.0, if !cfg.fdm { 0.5 } else { 0.6 }, -3.6, 3.6, cfg.seg(12)));
    out
}

fn l_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let tp = L_P.tan();
    let tv = L_TS / L_P.cos();
    let ye = L_Y + L_OE;
    let z_u = |y: f64| L_ZW + (L_Y - y.abs()) * tp;
    let (r_und, r_top) = (z_u(0.0), z_u(0.0) + tv);
    let sf = cfg.pick(0.9, 1.4);
    let slab = prism(
        &[
            [-ye, z_u(ye) + sf],
            [-ye + sf / tp, z_u(ye) + sf],
            [0.0, r_und],
            [ye - sf / tp, z_u(ye) + sf],
            [ye, z_u(ye) + sf],
            [ye, z_u(ye) + tv],
            [0.0, r_top],
            [-ye, z_u(ye) + tv],
        ],
        -L_XE,
        L_XE,
    );
    let under_top =
        prism(&[[-ye, L_ZW - 4.0], [ye, L_ZW - 4.0], [ye, z_u(ye) + tv], [0.0, r_top], [-ye, z_u(ye) + tv]], -L_XE, L_XE);
    let tri = vec![[-L_Y, L_ZW], [L_Y, L_ZW], [0.0, r_und + 0.2]];
    let back = prism(&tri, L_IX1, L_X1);
    let back = diff(
        &back,
        &turf_cuts(cfg, 2.0 * L_Y, L_ZW + 0.6, r_und, rng).into_iter().map(|m| kit_place(&m, "+x", L_X1)).collect::<Vec<_>>(),
    );
    let front = prism(&tri, L_TO, L_TI);
    let pg = arange(-L_IY + 2.6, L_IY - 1.0, 2.6)
        .into_iter()
        .map(|y| bx(L_TO - 0.1, L_TO + 0.3, y - 0.17, y + 0.17, L_ZW - 0.1, r_und + 1.0))
        .collect::<Vec<_>>();
    let zc = L_ZW + 8.0;
    let vent = xprism(&section(&[[0.0, zc - 2.8], [2.8, zc], [0.0, zc + 2.8], [-2.8, zc]]), L_TO - 1.0, L_TI + 1.0);
    let vframe = xprism(&section(&[[0.0, zc - 4.2], [4.2, zc], [0.0, zc + 4.2], [-4.2, zc]]), L_TO - 0.8, L_TO + 0.1);
    let front = diff(&union(&[diff(&front, &pg), vframe]), &[vent]);
    let mut parts = vec![slab, back, front];
    // crossed bargeboards over the front end of the slab
    let bt = cfg.pick(1.2, 1.4);
    for s in [-1.0, 1.0] {
        let e = [s * ye, z_u(ye) + tv];
        let a = [0.0, r_top];
        let u = scale2(sub2(a, e), 1.0 / len2(sub2(a, e)));
        // outward (upward) normal of this slope
        let n = scale2([-u[1], u[0]], -s);
        let b = add2(a, scale2(u, 4.0));
        let poly = [add2(e, scale2(n, 0.6)), add2(b, scale2(n, 0.6)), sub2(b, scale2(n, 2.0)), sub2(e, scale2(n, 2.0))];
        parts.push(xprism(&section(&ccw(&poly)), -L_XE - 0.6, -L_XE - 0.6 + bt));
    }
    // sod and snow on each slope (slope-local: a up-slope from the eave, b out of the surface, e along the ridge)
    let sl = ye / L_P.cos();
    for s in [-1.0, 1.0] {
        let dir = v(0.0, -s * L_P.cos(), L_P.sin());
        let n_ = v(0.0, s * L_P.sin(), L_P.cos());
        let gx = dir.cross(n_);
        let o = v(0.0, s * ye, z_u(ye) + tv);
        // turf eave roll
        let mut loc = vec![cyl(1.6, 0.0, -L_XE, 1.4, 2.0 * L_XE, cfg.seg(20))];
        let a_s = 9.0 + rng.uniform(-0.5, 0.5);
        let sph = sphere(1.0, cfg.seg(16));
        for _ in 0..48 {
            let a_ = rng.uniform(3.0, a_s + 0.5);
            let e_ = rng.uniform(-L_XE + 2.5, L_XE - 2.5);
            loc.push(sph.scale(rng.uniform(1.4, 2.2), 0.7, rng.uniform(1.8, 3.2)).translate(a_, 0.0, e_));
        }
        loc.push(bx(a_s, sl + 3.0, -0.5, 1.4, -L_XE, L_XE));
        for e_ in arange(-L_XE + 2.0, L_XE - 1.0, 4.5) {
            let ra = rng.uniform(1.2, 3.2);
            let lobe = sph.scale(ra, 1.4, rng.uniform(2.4, 3.4)).translate(a_s + rng.uniform(-0.4, 0.4), 0.0, e_);
            loc.push(&lobe ^ &bx(-5.0, sl + 5.0, -0.5, 3.0, -L_XE, L_XE));
        }
        let m = slope_xf(&(&union(&loc) ^ &bx(0.0, sl + 5.0, -1.0, 4.0, -L_XE, L_XE)), o, gx, dir, n_);
        let big = 500.0;
        let half = if s > 0.0 { bx(-big, big, 0.0, big, -big, big) } else { bx(-big, big, -big, 0.0, -big, big) };
        parts.push(&(&m ^ &half) ^ &bx(-L_XE, L_XE, -ye - 1.0, ye + 1.0, L_ZW - 5.0, r_top + 5.0));
    }
    parts.push(cyl_x(0.0, r_top + 0.2, 2.6, -L_XE, L_XE, cfg.seg(32)));
    // smoke louvre on the ridge with a snow cap
    let lx = 8.0;
    let louv = bx(lx - 2.2, lx + 2.2, -2.2, 2.2, r_top - 1.0, r_top + 4.5);
    let louv = diff(
        &louv,
        &[r_top + 1.6, r_top + 3.0].into_iter().map(|z| bx(lx - 1.4, lx + 1.4, -3.0, 3.0, z, z + 0.5)).collect::<Vec<_>>(),
    );
    parts.extend([
        louv,
        bx(lx - 2.8, lx + 2.8, -2.8, 2.8, r_top + 4.5, r_top + 5.3),
        snow_cap(cfg, lx, 0.0, r_top + 5.2, 2.6, 2.6, 0.9),
    ]);
    // locating rails dropping inside the walls
    let (ix0, ix1, iy) = (L_TI + CLEAR, L_IX1 - CLEAR, L_IY - CLEAR);
    let rails = vec![
        bx(ix0, ix1, -iy, -iy + 1.6, L_ZW - 3.0, r_top),
        bx(ix0, ix1, iy - 1.6, iy, L_ZW - 3.0, r_top),
        bx(ix0, ix0 + 1.6, -iy, iy, L_ZW - 3.0, L_ZW + 0.2),
        bx(ix1 - 1.6, ix1, -iy, iy, L_ZW - 3.0, L_ZW + 0.2),
        bx(L_TI - 0.1, ix0 + 1.6, -iy, iy, L_ZW, L_ZW + 2.0),
        bx(ix1 - 1.6, L_IX1 + 0.1, -iy, iy, L_ZW, L_ZW + 2.0),
    ];
    parts.push(&union(&rails) ^ &under_top);
    union(&parts)
}
