//! Ice and Stone Watchtower (2x2). Pieces: base, stage, platform.
use crate::geom::v;
use crate::kits::arctic_village::{G, clip_plate, drift, face, fur, icicle, snow_cap};
use crate::kits::desert::{lip, lip_gap};
use crate::kits::mountain::fire_basket;
use crate::kits::swamp::{handrail, round_pile};
use crate::kits::village::{CLEAR, arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, minmax, rod, sphere, union};
use crate::kits::village_props::{PIN_H, SOCKET_EXTRA, ladder, pin_r, stilts_lashing};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::stone_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// stone stage outer half-size, wall
const WO: f64 = 14.0;
/// stone stage outer half-size, wall
const WT: f64 = 2.4;
const WI: f64 = WO - WT;
/// stone stage top
const ZS: f64 = SNOW + 34.0;
/// stage deck thickness
const DK: f64 = 3.0;
/// stage deck half-size
const DH2: f64 = 15.0;
/// stage post centres (+/-) and radius
const SPOST: f64 = 12.4;
/// stage post centres (+/-) and radius
const PRAD: f64 = 1.5;
/// platform underside (post tops)
const ZP: f64 = ZS + DK + 18.0;
/// platform half-size
const PHS: f64 = 19.0;
const HATCH: [f64; 4] = [-10.0, -4.0, 5.5, 11.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 201;
    let mut rng = Rng::new(seed);
    Ok(Built {
        pieces: vec![("base", tower_base(cfg, &mut rng)), ("stage", stage(cfg, &mut rng)), ("platform", platform(cfg, &mut rng))],
        info: Vec::new(),
    })
}

fn pt(cfg: &Cfg) -> f64 {
    cfg.pick(3.6, 4.0)
}

/// Detail pass (#1230): a plank sleeping pallet with a fur along the right wall, a spear rack on
/// the left wall (heads resin only), a signal horn hung on a peg over the firewood and a lantern
/// on the barrel. Clear of the door leaf and the doorway.
fn guardroom(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut parts = Vec::new();
    // pallet: plank top on two cross bearers, fur and a rolled blanket
    let (px0, px1, py0, py1) = (WI - 4.2, WI + 0.1, -10.4, 2.6);
    let pz = SNOW + 1.8;
    parts.push(bx(px0, px1, py0, py1, pz - cfg.pick(0.9, 1.1), pz));
    parts.extend([py0 + 1.2, py1 - 1.2].into_iter().map(|y| bx(px0 + 0.2, px1, y - 0.7, y + 0.7, SNOW - 0.1, pz - 0.2)));
    parts.push(fur(cfg, px0 + 0.3, px1 - 0.3, py0 + 0.4, py1 - 3.2, pz, rng));
    parts.push(cyl_x(py1 - 1.5, pz + 1.0, 1.1, px0 + 0.4, px1 - 0.4, cfg.seg(20)));
    // spear rack: two rails on brackets on the left wall, three spears standing in it
    let rr = cfg.r_haft(0.5);
    for z in [SNOW + 3.0, SNOW + 13.0] {
        parts.push(bx(-WI - 0.1, -WI + 1.6, -10.2, -2.6, z, z + cfg.pick(0.9, 1.2)));
    }
    for (k, y) in [-9.0, -6.4, -3.8].into_iter().enumerate() {
        parts.push(rod(v(-WI + 1.0, y, SNOW - 0.1), v(-WI + 0.9, y, SNOW + 22.0 + 0.6 * k as f64), rr, cfg.seg(24)));
        if !cfg.fdm {
            let zt = SNOW + 22.0 + 0.6 * k as f64;
            parts.push(hull(&[
                bx(-WI + 0.9 - 0.3, -WI + 0.9 + 0.3, y - 0.5, y + 0.5, zt - 0.2, zt),
                bx(-WI + 0.9 - 0.15, -WI + 0.9 + 0.15, y - 0.1, y + 0.1, zt + 2.4, zt + 2.41),
            ]));
        }
    }
    // signal horn on a peg over the firewood: a curved, tapering horn of short cones, a strap to the peg
    let (hz, hy) = (SNOW + 18.0, WI - 0.9);
    let pts = (0..6).map(|i| v(-8.0 + 1.6 * i as f64, hy, hz - 0.12 * i as f64 * i as f64 + 0.9 * i as f64)).collect::<Vec<_>>();
    let rads = vec![cfg.pick(1.1, 1.2), 0.95, 0.85, 0.75, cfg.pick(0.6, 0.65), cfg.pick(0.5, 0.6)];
    for (((a, b), r0), r1) in
        pts.iter().copied().zip(pts[1..].iter().copied()).zip(rads.iter().copied()).zip(rads[1..].iter().copied())
    {
        parts.push(hull(&[at(&sphere(r0, cfg.seg(16)), a), at(&sphere(r1, cfg.seg(16)), b)]));
    }
    // mouth rest on the wall
    parts.push(bx(-8.4 - 0.6, -8.4 + 0.6, hy - 0.4, WI + 0.3, hz - 0.6, hz + 0.6));
    // peg
    parts.push(cyl_y(-4.0, hz + 3.0, cfg.r_haft(0.4), hy - 0.8, WI + 0.3, 12));
    // strap
    parts.push(rod(v(-6.4, hy, hz + 1.2), v(-4.0, hy - 0.4, hz + 3.0), cfg.r_haft(0.3), cfg.seg(24)));
    // lantern on the barrel (top at SP + 5.9)
    let (lx, ly, lz) = (7.0, 7.0, SNOW + 5.85);
    parts.extend([
        cyl(lx, ly, lz - 0.05, 0.9, 0.5, cfg.seg(16)),
        cyl(lx, ly, lz + 0.4, 0.7, 1.6, cfg.seg(12)),
        cone(lx, ly, lz + 1.95, 0.95, 0.3, 0.7, cfg.seg(16)),
        cyl(lx, ly, lz + 2.6, cfg.pick(0.35, 0.5), 0.6, cfg.seg(12)),
    ]);
    parts
}

fn tower_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = bx(-WO - 5.0, WO + 5.0, -WO - 6.0, WO + 6.0, 0.0, 80.0);
    let plate = snow_plate(cfg, G, rng, &keep, 3, 2, None);
    let walls = bx(-WO, WO, -WO, WO, SNOW - 0.3, ZS);
    let foot = hull(&[
        bx(-WO - 0.9, WO + 0.9, -WO - 0.9, WO + 0.9, SNOW - 0.3, SNOW + 2.0),
        bx(-WO, WO, -WO, WO, SNOW + 2.9, SNOW + 3.0),
    ]);
    let tex = [("front", [0.0, -WO]), ("right", [WO, 0.0]), ("back", [0.0, WO]), ("left", [-WO, 0.0])]
        .into_iter()
        .enumerate()
        .map(|(k, (side, c))| {
            face(
                &stone_texture(2.0 * WO, SNOW + 3.0, ZS, rng, k as i64, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], true, 0.0),
                side,
                c,
            )
        })
        .collect::<Vec<_>>();
    let shell = union(&[vec![walls, foot], tex].concat());
    let sw = cfg.pick(1.6, 2.0);
    let cuts = vec![
        bx(-WI, WI, -WI, WI, SNOW, ZS + 1.0),
        bx(-5.0, 5.0, -WO - 2.0, -WI + 0.5, SNOW - 0.1, SNOW + 31.0),
        bx(-WO - 2.0, -WI + 1.0, -sw / 2.0, sw / 2.0, SNOW + 16.0, SNOW + 26.0),
        bx(WI - 1.0, WO + 2.0, -sw / 2.0, sw / 2.0, SNOW + 16.0, SNOW + 26.0),
        bx(-sw / 2.0, sw / 2.0, WI - 1.0, WO + 2.0, SNOW + 16.0, SNOW + 26.0),
    ];
    let shell = diff(&shell, &cuts);
    let mut parts = vec![plate, shell, lip(cfg, -WI, WI, -WI, WI, ZS, 0.0)];
    // door: stone jambs and lintel, icicles at the lintel ends, leaf swung in
    for i in 0..9 {
        let z0 = SNOW + 0.2 + i as f64 * 3.4;
        let w = if i % 2 == 0 { 2.8 } else { 1.8 };
        for s in [-1.0, 1.0] {
            let [x0, x1] = minmax(s * 5.0, s * (5.0 + w));
            parts.push(bx(x0, x1, -WO - 0.6, -WO + 0.5, z0, (z0 + 3.2).min(SNOW + 31.0)));
        }
    }
    parts.push(bx(-6.6, 6.6, -WO - 0.7, -WO + 0.5, SNOW + 31.0, SNOW + 33.4));
    parts.push(snow_cap(cfg, 0.0, -WO - 0.2, SNOW + 33.35, 6.2, 0.6, 0.4));
    for [x, l] in [[-6.3, 2.2], [-5.5, 1.6], [5.5, 2.6], [6.3, 1.8]] {
        parts.push(icicle(cfg, x, -WO - 0.1, SNOW + 31.1, l));
    }
    let (lx0, lx1) = (-5.3, -4.1);
    let mut leaf = bx(lx0, lx1, -WI - 0.5, -WI + 8.8, SNOW, SNOW + 30.6);
    if !cfg.fdm {
        leaf = diff(
            &leaf,
            &arange(-WI + 1.9, -WI + 8.5, 2.4)
                .into_iter()
                .map(|y| bx(lx1 - 0.3, lx1 + 0.1, y - 0.17, y + 0.17, SNOW + 0.5, SNOW + 30.1))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(leaf);
    for z in [SNOW + 5.0, SNOW + 24.0] {
        parts.push(bx(lx1 - 0.1, lx1 + cfg.fdm_min(0.6, 1.0), -WI + 0.5, -WI + 8.2, z, z + 1.4));
    }
    // interior: firewood stack and a hooped barrel
    let lr = 0.95;
    for [y, z] in [[WI - 1.0, SNOW + lr - 0.2], [WI - 2.7, SNOW + lr - 0.2], [WI - 1.85, SNOW + lr + 1.3]] {
        parts.push(rod(v(-9.5, y, z), v(-1.5, y, z), lr, cfg.seg(14)));
    }
    let (bx_, by) = (7.0, 7.0);
    parts.push(cyl(bx_, by, SNOW - 0.1, 2.4, 6.0, cfg.seg(32)));
    for z in [SNOW + 1.0, SNOW + 4.4] {
        parts.push(cyl(bx_, by, z, 2.4 + 0.3, 0.7, cfg.seg(32)));
    }
    // own generator: the rest keeps its sequence
    parts.extend(guardroom(cfg, &mut Rng::new(1230)));
    // drifts on the windward back and left walls, and at the foot corners
    let dr = vec![
        drift(cfg, 0.0, WO + 0.9, SNOW - 0.2, 14.0, 4.5, 5.5, 0.0),
        drift(cfg, -WO - 0.9, 3.0, SNOW - 0.2, 11.0, 4.0, 4.5, 90.0),
        drift(cfg, WO + 0.9, -WO - 0.9, SNOW - 0.2, 3.0, 2.2, 2.2, 45.0),
    ];
    parts.push(&diff(&union(&dr), &[bx(-WI, WI, -WI, WI, 0.0, 100.0)]) ^ &bx(-G + 0.7, G - 0.7, -G + 0.7, G - 0.7, 0.0, 100.0));
    clip_plate(&union(&parts))
}

fn stage(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z1 = ZS + DK;
    let deck = bx(-DH2, DH2, -DH2, DH2, ZS, z1);
    let mut cuts = vec![lip(cfg, -WI, WI, -WI, WI, ZS, lip_gap(cfg))];
    if !cfg.fdm {
        cuts.extend(
            arange(-DH2 + 2.5, DH2 - 0.5, 2.5)
                .into_iter()
                .map(|y| bx(-DH2 - 0.1, DH2 + 0.1, y - 0.17, y + 0.17, z1 - 0.3, z1 + 1.0)),
        );
        cuts.extend([-DH2, DH2].into_iter().flat_map(|xf| {
            arange(-DH2 + 2.5, DH2 - 0.5, 2.5)
                .into_iter()
                .map(move |y| bx(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, ZS + 0.4, z1 + 1.0))
        }));
    }
    let mut parts = vec![diff(&deck, &cuts)];
    let posts = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| [sx * SPOST, sy * SPOST]))
        .collect::<Vec<_>>();
    let br = cfg.r_haft(cfg.pick(0.75, 0.8));
    for [x, y] in posts.iter().copied() {
        parts.push(round_pile(cfg, x, y, z1 - 0.3, ZP, PRAD, rng, true));
        parts.push(stilts_lashing(cfg, x, y, z1 + 1.2, PRAD, 2));
        parts.push(stilts_lashing(cfg, x, y, ZP - 3.6, PRAD, 2));
        let (cx, cy) = (x - 1.4f64.copysign(x), y - 1.4f64.copysign(y));
        parts.push(snow_cap(cfg, cx, cy, z1 - 0.1, 1.8, 1.8, cfg.pick(0.7, 0.9)));
    }
    let (za, zb) = (z1 + 1.6, ZP - 3.0);
    for ([xa, ya], [xb, yb]) in [
        ([-SPOST, -SPOST], [SPOST, -SPOST]),
        ([SPOST, -SPOST], [SPOST, SPOST]),
        ([SPOST, SPOST], [-SPOST, SPOST]),
        ([-SPOST, SPOST], [-SPOST, -SPOST]),
    ] {
        parts.push(rod(v(xa, ya, za), v(xb, yb, zb), br, cfg.seg(12)));
        parts.push(rod(v(xa, ya, zb), v(xb, yb, za), br, cfg.seg(12)));
        parts.push(rod(v(xa, ya, ZP - 1.3), v(xb, yb, ZP - 1.3), cfg.pick(0.9, 1.0), cfg.seg(16)));
    }
    let hx = (HATCH[0] + HATCH[1]) / 2.0;
    parts.push(ladder(cfg, [hx, 3.0, z1], [hx, 10.8, ZP - 1.0], 4.0, 6, 0.65, 0.5, 0.5));
    union(&parts)
}

fn platform(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pt_ = pt(cfg);
    let z1 = ZP + pt_;
    let deck = bx(-PHS, PHS, -PHS, PHS, ZP, z1);
    let rs = pin_r(cfg) + CLEAR;
    let hs = PIN_H + SOCKET_EXTRA;
    let mut cuts = vec![bx(HATCH[0], HATCH[1], HATCH[2], HATCH[3], ZP - 1.0, z1 + 1.0)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * SPOST, sy * SPOST);
            cuts.push(cyl(x, y, ZP - 0.5, rs, hs + 0.5, cfg.seg(24)));
            cuts.push(cone(x, y, ZP + hs - 0.01, rs, 0.05, rs, cfg.seg(24)));
        }
    }
    if !cfg.fdm {
        cuts.extend(
            arange(-PHS + 2.5, PHS - 0.5, 2.5)
                .into_iter()
                .map(|y| bx(-PHS - 0.1, PHS + 0.1, y - 0.17, y + 0.17, z1 - 0.3, z1 + 1.0)),
        );
        cuts.extend([-PHS, PHS].into_iter().flat_map(|xf| {
            arange(-PHS + 2.5, PHS - 0.5, 2.5)
                .into_iter()
                .map(move |y| bx(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, ZP + 0.4, z1 + 1.0))
        }));
    }
    let mut parts = vec![diff(&deck, &cuts)];
    let r = PHS - 0.7;
    parts.push(handrail(cfg, &[[-r, -r], [r, -r], [r, r], [-r, r], [-r, -r]], z1, 8.0, 0.7, 0.55, 6.2, true));
    // hatch rim and the lid laid open beside it
    let [x0, _, y0, y1] = HATCH;
    let mut lid = bx(x0 - 6.2, x0 - 0.2, y0, y1, z1 - 0.1, z1 + cfg.pick(0.9, 1.1));
    if !cfg.fdm {
        lid = diff(
            &lid,
            &arange(x0 - 4.8, x0 - 0.5, 1.6)
                .into_iter()
                .map(|x| bx(x - 0.17, x + 0.17, y0 - 0.1, y1 + 0.1, z1 + 0.6, z1 + 2.0))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(lid);
    parts.push(bx(x0 - 0.6, x0 + 0.1, y0 + 1.0, y0 + 2.4, z1 - 0.1, z1 + 0.7));
    parts.push(bx(x0 - 0.6, x0 + 0.1, y1 - 2.4, y1 - 1.0, z1 - 0.1, z1 + 0.7));
    // stone hearth slab and fire basket
    let mut hs_ = bx(7.0, 17.0, 7.0, 17.0, z1 - 0.1, z1 + 1.2);
    if !cfg.fdm {
        hs_ = diff(&hs_, &[bx(11.8, 12.2, 6.9, 17.1, z1 + 0.8, z1 + 2.0), bx(6.9, 17.1, 11.8, 12.2, z1 + 0.8, z1 + 2.0)]);
    }
    parts.push(hs_);
    parts.push(fire_basket(cfg, 12.0, 12.0, z1 + 1.2, rng));
    // spare logs and snow along the back rail
    for [y, z] in [[15.5, z1 + 0.7], [13.9, z1 + 0.7], [14.7, z1 + 2.0]] {
        parts.push(rod(v(-1.0, y, z), v(5.0, y, z), 0.9, cfg.seg(14)));
    }
    parts.push(drift(cfg, -4.0, r - 0.6, z1 - 0.1, 9.0, 1.6, cfg.pick(0.9, 1.1), 0.0));
    parts.push(drift(cfg, -r + 0.6, -8.0, z1 - 0.1, 6.0, 1.5, cfg.pick(0.9, 1.1), 90.0));
    parts.push(snow_cap(cfg, 16.0, 8.0, z1 + 1.15, 1.0, 1.4, 0.5));
    union(&parts)
}
