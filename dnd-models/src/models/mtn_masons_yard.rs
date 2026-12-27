//! Mountain Stone Town (#167): Stonemason's Yard (`mtn_masons_yard`, #178).
//!
//! A quarry yard with a lifting crane, 2x2 squares. Two prints:
//!
//!     yard       - gravel yard plate carrying everything fixed: a timber jib crane (mast on a
//!                  cross-foot with raking struts, a boom pivoted at the mast foot, topping and hoist
//!                  ropes) lifting a dressed block in iron tongs off a sledge; the treadwheel that
//!                  winds it (two spoked rims joined by tread slats, on A-frame trestles, with a rope
//!                  drum on the axle); a stack of cut ashlar blocks with mason's marks and a block
//!                  being split with iron wedges; a half-dressed statue on a stone banker (carved
//!                  robed figure above, still rough quarry block below, chisel marks and chips); a
//!                  dry-stone lean-to tool shed in the back-west corner (bench with mallet, chisels
//!                  and square, frame saw, grindstone, water bucket); a rubble pile of broken stone
//!                  against a low dry-stone boundary wall
//!     shed_roof  - the lean-to's removable 45-degree mono-pitch slate roof, located by two sloped
//!                  rails inside the shed's side walls
//!
//! Frame: front = -Y, x along the front, z up. Everything stays inside the 50.8 mm footprint.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::mountain::{drystone_texture, gravel_plate, rune_band, stone, PLATE};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, hull_points, place, prism, prism_on, rod, sphere, union, CLEAR, T,
};
use crate::kits::village_walls::roof_rows;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// outer faces of the west and east side walls
const SX0: f64 = -23.9;
/// outer faces of the west and east side walls
const SX1: f64 = -5.0;
/// front of the side walls, outer face of the back wall
const SY0: f64 = 11.0;
/// front of the side walls, outer face of the back wall
const SY1: f64 = 23.9;
const WX: f64 = 17.6;
const WW: f64 = 7.6;
const WY: f64 = -0.5;
const MX: f64 = 5.4;
const MY: f64 = 3.0;
const BX: f64 = -4.6;
const BY: f64 = -8.6;
/// usable half-extent of the 2x2 footprint
const HALF: f64 = 24.8;
const WZ: f64 = 15.0;
const WR: f64 = 12.6;
const MZ: f64 = 43.0;
const TIPZ: f64 = 40.0;
/// roof underside at the shed front (y = SY0)
const HF: f64 = 31.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 178;
    let holes = vec![
        [SX0, SX1, SY0, SY1],
        [WX - WW / 2.0 - 7.0, WX + WW / 2.0 + 2.0, WY - 9.0, WY + 9.0],
        [MX - 7.0, MX + 7.0, MY - 7.0, MY + 7.0],
        [BX - 5.6, BX + 5.6, BY - 3.4, BY + 3.4],
        [2.0, HALF, -HALF, -HALF + 14.6],
        [-22.0, -11.0, -22.0, -11.0],
        [-6.0, HALF, HALF - 13.0, HALF],
    ];
    let plate = gravel_plate(cfg, &mut Rng::new((seed + 6) as u64), &holes);
    let (wheel, drum) = treadwheel(cfg);
    let (cr, tip) = crane(cfg, drum);
    let parts = vec![
        plate,
        wheel,
        cr,
        hoisted_block(cfg, tip),
        block_stack(cfg, &mut Rng::new((seed + 2) as u64)),
        statue(cfg, &mut Rng::new((seed + 3) as u64)),
        tool_shed(cfg, &mut Rng::new((seed + 4) as u64)),
        boundary_and_rubble(cfg, &mut Rng::new((seed + 5) as u64)),
    ];
    let mut yard = union(&parts);
    // rune band on the banker's front
    if !cfg.fdm {
        yard = diff(&yard, &[rune_band(cfg, -21.0, -11.8, PLATE + 0.6, PLATE + 3.4, -16.6 - 4.6, 2.6)]);
    }
    Ok(Built { pieces: vec![("yard", yard), ("shed_roof", shed_roof(cfg, seed + 1))], info: Vec::new() })
}

/// Two rims (annuli in YZ planes) joined by tread slats round the inside, six spokes per rim
/// to a hub, an axle on two A-frame trestles, and a rope drum on the west end of the axle.
fn treadwheel(cfg: &Cfg) -> (Manifold, [f64; 3]) {
    let seg = cfg.seg(96);
    // radial width of a rim
    let rw = cfg.fdm_min(1.4, 1.6);
    // rim thickness along X
    let rt = cfg.fdm_min(1.0, 1.2);
    let (xa, xb) = (WX - WW / 2.0, WX + WW / 2.0);
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [xa, xb - rt] {
        let ring = &cyl_x(WY, WZ, WR, x, x + rt, seg) - &cyl_x(WY, WZ, WR - rw, x - 1.0, x + rt + 1.0, seg);
        parts.push(ring);
        for k in 0..6 {
            let a = k * 60 + 15;
            let sp = bx(x, x + rt, -cfg.fdm_min(0.5, 0.6), cfg.fdm_min(0.5, 0.6), 0.0, WR - rw + 0.3).rotate(a as f64, 0.0, 0.0);
            parts.push(sp.translate(0.0, WY, WZ));
        }
    }
    // tread slats on the inside of the rims
    let st = cfg.fdm_min(0.8, 1.1);
    for k in 0..24 {
        let a = k * 15;
        let sl = bx(xa + 0.2, xb - 0.2, -0.7, 0.7, WR - rw - st, WR - rw + 0.2).rotate(a as f64, 0.0, 0.0);
        parts.push(sl.translate(0.0, WY, WZ));
    }
    // hub and axle
    parts.push(cyl_x(WY, WZ, 2.0, xa - 0.4, xb + 0.4, cfg.seg(40)));
    // trestle planes (west, east)
    let (tx0, tx1) = (xa - 2.4, xb + 1.0);
    // axle runs on west past the trestle to the drum
    let ax0 = tx0 - 4.2;
    parts.push(cyl_x(WY, WZ, cfg.pick(0.9, 1.0), ax0, tx1 + 1.6, cfg.seg(32)));
    // A-frame trestles: two raking legs, a cross bar and a sill on the plate
    let lt = 1.2;
    for x in [tx0, tx1] {
        for s in [-1.0, 1.0] {
            parts.push(rod(
                v(x + lt / 2.0, WY + s * 7.5, PLATE - 0.2),
                v(x + lt / 2.0, WY + s * 0.7, WZ + 1.6),
                cfg.pick(0.65, 0.7),
                16,
            ));
        }
        parts.push(bx(x, x + lt, WY - 8.6, WY + 8.6, PLATE - 0.2, PLATE + 1.0));
        parts.push(bx(x, x + lt, WY - 4.6, WY + 4.6, PLATE + 6.2, PLATE + 7.4));
        // bearing block
        parts.push(cyl_x(WY, WZ, 1.7, x - 0.2, x + lt + 0.2, cfg.seg(32)));
    }
    // rope drum with flanges; the hoist rope leaves its top
    let (dx0, dx1) = (ax0 + 0.2, tx0 - 0.6);
    parts.push(cyl_x(WY, WZ, 2.0, dx0, dx1, cfg.seg(40)));
    let fl = cfg.fdm_min(0.9, 1.3);
    for x in [dx0, dx1 - fl] {
        parts.push(cyl_x(WY, WZ, 2.9, x, x + fl, cfg.seg(40)));
    }
    // rope turns wound on the drum
    if !cfg.fdm {
        for x in arange(dx0 + 1.0, dx1 - 1.0, 0.75) {
            parts.push(cyl_x(WY, WZ, 2.25, x, x + 0.45, cfg.seg(40)));
        }
    }
    let drum = [(dx0 + dx1) / 2.0, WY, WZ + 2.2];
    (union(&parts), drum)
}

/// Rope radius, read at build time (the print target is set after import).
fn rope_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.45, 0.55)
}

/// Square mast on a cross-foot with four raking struts and a cap block carrying a sheave; a
/// boom pivoted at the mast foot, held up by a topping rope from the mast head; the hoist rope
/// runs from the drum up to the mast-head sheave, along to the boom tip and down to the tongs.
fn crane(cfg: &Cfg, drum: [f64; 3]) -> (Manifold, V3) {
    let mut out: Vec<Manifold> = Vec::new();
    // half-size of the mast
    let m = 1.0;
    out.push(bx(MX - m, MX + m, MY - m, MY + m, PLATE - 0.2, MZ));
    // cap block
    out.push(bx(MX - 1.6, MX + 1.6, MY - 1.6, MY + 1.6, MZ, MZ + 2.0));
    // sheave
    out.push(cyl_x(MY, MZ + 1.0, 1.4, MX - 0.4, MX + 0.4, cfg.seg(32)));
    // cross-foot: two beams on the plate, with four struts up to the mast
    let l = 7.0;
    out.push(bx(MX - l, MX + l, MY - 0.8, MY + 0.8, PLATE - 0.2, PLATE + 1.4));
    out.push(bx(MX - 0.8, MX + 0.8, MY - l, MY + l, PLATE - 0.2, PLATE + 1.4));
    for [dx, dy] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        out.push(rod(
            v(MX + dx * (l - 1.0), MY + dy * (l - 1.0), PLATE + 1.0),
            v(MX + dx * 0.6, MY + dy * 0.6, PLATE + 13.0),
            cfg.pick(0.6, 0.65),
            16,
        ));
    }
    // weight stones on the cross-foot arms
    let mut rng = Rng::new(1781);
    for [dx, dy] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0]] {
        out.push(sphere(1.0, cfg.seg(24)).scale(1.9, 1.6, 1.3).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            MX + dx * (l - 2.2),
            MY + dy * (l - 2.2),
            PLATE + 1.9,
        ));
    }
    // boom from a pivot at the mast foot to the tip over the block
    let p0 = v(MX - 1.2, MY - 1.2, PLATE + 4.0);
    let tip = v(BX, BY, TIPZ);
    out.push(rod(p0, tip, cfg.pick(0.85, 0.9), 20));
    // pivot pin block
    out.push(cyl_y(MX - 1.2, PLATE + 4.0, 1.2, MY - 2.4, MY + 0.2, cfg.seg(24)));
    // tip block (pulley)
    out.push(at(&sphere(1.3, 20), tip));
    // ropes: topping (mast head to tip), hoist (drum -> mast-head sheave -> tip -> tongs)
    let head = v(MX, MY, MZ + 1.0);
    out.push(rod(head, tip, rope_r(cfg), 12));
    out.push(rod(V3(drum), head + V3([0.0, 0.0, -1.4]), rope_r(cfg), 12));
    (union(&out), tip)
}

/// Dressed block with chamfered edges, a tooled draft margin round the top face and an
/// optional incised mason's mark on top (an original sign: 'arrow', 'tri', 'cross').
fn ashlar(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, mark: Option<&str>, draft: bool) -> Manifold {
    let c = ((x1 - x0) * 0.1).min((z1 - z0) * 0.1).min(0.45);
    let b = hull(&[bx(x0 + c, x1 - c, y0 + c, y1 - c, z0, z1), bx(x0, x1, y0, y1, z0 + c, z1 - c)]);
    if cfg.fdm {
        return b.clone();
    }
    let mut cuts: Vec<Manifold> = Vec::new();
    let (gw, dep) = (0.35, 0.3);
    if draft && x1 - x0 > 4.0 && y1 - y0 > 3.0 {
        let m = 0.9;
        cuts.push(
            &bx(x0 + m, x1 - m, y0 + m, y1 - m, z1 - dep, z1 + 1.0)
                - &bx(x0 + m + gw, x1 - m - gw, y0 + m + gw, y1 - m - gw, z1 - 2.0, z1 + 2.0),
        );
    }
    if let Some(mark) = mark {
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let big_l = (x1 - x0).min(y1 - y0) * 0.28;
        let seg = |a: f64, l: f64| {
            bx(-l / 2.0, l / 2.0, -gw / 2.0, gw / 2.0, z1 - dep, z1 + 1.0).rotate(0.0, 0.0, a).translate(cx, cy, 0.0)
        };
        if mark == "arrow" {
            cuts.extend([
                seg(0.0, 2.0 * big_l),
                seg(35.0, big_l).translate(big_l * 0.6, big_l * 0.3, 0.0),
                seg(-35.0, big_l).translate(big_l * 0.6, -big_l * 0.3, 0.0),
            ]);
        } else if mark == "tri" {
            for a in [0.0, 60.0, 120.0] {
                let v_ = f64::to_radians(a + 90.0);
                cuts.push(seg(a, 1.6 * big_l).translate(-0.45 * big_l * v_.cos(), -0.45 * big_l * v_.sin(), 0.0));
            }
        } else {
            cuts.extend([seg(45.0, 2.0 * big_l), seg(-45.0, 2.0 * big_l)]);
        }
    }
    diff(&b, &cuts)
}

/// Dressed block on a timber sledge, gripped by scissor tongs whose ring hangs on the rope.
fn hoisted_block(cfg: &Cfg, tip: V3) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let (bw, bd, bh) = (7.0, 5.4, 4.4);
    // sledge: two runners with upturned fronts and three cross bearers
    let sz = PLATE - 0.2;
    for s in [-1.0, 1.0] {
        let y = BY + s * 2.0;
        out.push(prism_on(
            &[
                [BX - 5.0, sz],
                [BX + 4.0, sz],
                [BX + 5.2, sz + 1.0],
                [BX + 5.2, sz + 2.2],
                [BX + 3.6, sz + 2.2],
                [BX + 3.6, sz + 1.2],
                [BX - 5.0, sz + 1.2],
            ],
            y - 0.6,
            y + 0.6,
            M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
            V3::splat(0.0),
        ));
    }
    for x in [BX - 3.6, BX, BX + 3.0] {
        out.push(bx(x - 0.7, x + 0.7, BY - 2.6, BY + 2.6, sz + 0.8, sz + 2.0));
    }
    let zb = sz + 2.0;
    out.push(ashlar(cfg, BX - bw / 2.0, BX + bw / 2.0, BY - bd / 2.0, BY + bd / 2.0, zb, zb + bh, Some("cross"), true));
    // tongs: two arms from a ring above the block down into dimples on its ends
    let ring_z = zb + bh + 6.0;
    let ring = v(BX, BY, ring_z);
    let rt = cfg.pick(0.5, 0.6);
    for s in [-1.0, 1.0] {
        let foot = v(BX + s * (bw / 2.0 + 0.3), BY, zb + bh * 0.55);
        let knee = v(BX + s * (bw / 2.0 + 1.0), BY, zb + bh + 1.2);
        out.push(rod(ring, knee, rt, 12));
        out.push(rod(knee, foot, rt, 12));
        out.push(at(&sphere(rt * 1.4, 12), knee));
        out.push(at(&sphere(rt * 1.3, 12), foot));
    }
    out.push(at(&sphere(1.0, 16), ring));
    out.push(rod(tip, ring + V3([0.0, 0.0, 0.6]), rope_r(cfg), 12));
    union(&out)
}

/// Stack of cut ashlar along the front, three courses, and a rough block beside it being split
/// along a line of iron wedges.
fn block_stack(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let mut z = PLATE - 0.2;
    let (y0, y1) = (-HALF + 0.8, -HALF + 6.6);
    let marks = vec![Some("arrow"), None, Some("tri"), None, Some("cross"), None];
    let mut k = 0;
    for (_, (xs, h)) in [(vec![3.0, 9.6, 16.2], 4.2), (vec![6.3, 12.9], 4.0), (vec![9.6], 3.8)].into_iter().enumerate() {
        for x in xs.iter().copied() {
            let w = 6.2 - rng.uniform(0.0, 0.4);
            let j = rng.uniform(-0.3, 0.3);
            out.push(ashlar(
                cfg,
                x + j,
                x + w + j,
                y0 + rng.uniform(0.0, 0.3),
                y1 - rng.uniform(0.0, 0.3),
                z,
                z + h + 0.01,
                marks[i64::rem_euclid(k, marks.len() as i64) as usize],
                true,
            ));
            k += 1;
        }
        z += h;
    }
    // rough block being split: hull of a jittered box, with a wedge line across the top
    let (rx0, rx1, ry0, ry1) = (13.4, 22.8, -HALF + 8.4, -HALF + 14.0);
    let mut pts: Vec<V3> = Vec::new();
    for x in [rx0, rx1] {
        for y in [ry0, ry1] {
            for zz in [PLATE - 0.2, PLATE + 5.0] {
                pts.push(v(
                    x + rng.uniform(-0.5, 0.5),
                    y + rng.uniform(-0.5, 0.5),
                    zz + (if zz > 2.0 { rng.uniform(-0.6, 0.6) } else { 0.0 }),
                ));
            }
        }
    }
    let rough = hull_points(&pts);
    let xm = (rx0 + rx1) / 2.0;
    let split = bx(xm - cfg.pick(0.25, 0.5), xm + cfg.pick(0.25, 0.5), ry0 - 1.0, ry1 + 1.0, PLATE + 3.6, PLATE + 8.0);
    let rough = &rough - &split;
    let mut wedges: Vec<Manifold> = Vec::new();
    for y in linspace(ry0 + 1.0, ry1 - 1.0, 3) {
        wedges.push(hull(&[
            bx(xm - 0.35, xm + 0.35, y - 0.6, y + 0.6, PLATE + 3.7, PLATE + 3.8),
            bx(xm - 0.8, xm + 0.8, y - 0.7, y + 0.7, PLATE + 6.1, PLATE + 6.6),
        ]));
    }
    // sledgehammer leaning on it
    out.push(rod(v(rx1 + 1.2, ry0 - 2.0, PLATE), v(rx1 - 0.2, ry1 - 0.6, PLATE + 11.0), cfg.r_haft(0.5), 12));
    out.push(bx(rx1 + 0.2, rx1 + 2.2, ry0 - 3.4, ry0 - 1.0, PLATE - 0.2, PLATE + 1.6));
    out.push(rough);
    out.extend(wedges);
    union(&out)
}

/// Broken stone: convex hull of jittered points, so the faces are flat and the edges sharp.
fn angular_stone(rng: &mut Rng, r: f64, flat: f64) -> Manifold {
    let rays: Vec<V3> = (0..9).map(|_| v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0)).unit()).collect();
    let pts: Vec<V3> = rays.iter().map(|&p| p * (rng.uniform(0.7, 1.0) * r)).map(|p| v(p[0], p[1], p[2] * flat)).collect();
    hull_points(&pts)
}

/// A stone banker (work block) with a half-dressed statue: the carved upper half of a robed
/// figure, hands folded on a hammer, rising from a still-rough quarry block covered in chisel
/// marks. Chips and a mallet lie at the foot.
fn statue(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (cx, cy) = (-16.4, -16.6);
    let mut out: Vec<Manifold> = Vec::new();
    let bz = PLATE + 4.0;
    out.push(ashlar(cfg, cx - 5.0, cx + 5.0, cy - 4.6, cy + 4.6, PLATE - 0.2, bz, None, false));
    // rough lower block: hull of jittered points, top uneven
    let mut pts: Vec<V3> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            pts.push(v(cx + sx * 3.4 + rng.uniform(-0.3, 0.3), cy + sy * 3.0 + rng.uniform(-0.3, 0.3), bz - 0.1));
            pts.push(v(
                cx + sx * 3.1 + rng.uniform(-0.4, 0.2),
                cy + sy * 2.7 + rng.uniform(-0.4, 0.2),
                bz + 9.0 + rng.uniform(-1.5, 0.8),
            ));
        }
    }
    pts.push(v(cx + 0.6, cy - 0.4, bz + 10.6));
    let mut rough = hull_points(&pts);
    // chisel marks: short diagonal grooves on the front and sides
    if !cfg.fdm {
        let mut marks: Vec<Manifold> = Vec::new();
        for i in 0..26 {
            let face = i % 3;
            let zc = bz + rng.uniform(1.0, 8.0);
            let u_ = rng.uniform(-2.4, 2.4);
            let g = bx(-0.9, 0.9, -0.3, 0.3, -0.18, 0.18).rotate(0.0, rng.choice(&[-35.0, 35.0]), 0.0);
            if face == 0 {
                marks.push(g.translate(cx + u_, cy - 3.0, zc));
            } else {
                let s = if face == 1 { 1 } else { -1 };
                marks.push(g.rotate(0.0, 0.0, 90.0).translate(cx + s as f64 * 3.3, cy + u_, zc));
            }
        }
        rough = diff(&rough, &marks);
    }
    out.push(rough);
    // carved figure: robe, shoulders, hooded head, folded arms over a hammer
    let fz = bz + 8.0;
    // robe
    out.push(cone(cx, cy, fz - 1.0, 2.9, 2.1, 7.6, cfg.seg(40)));
    // shoulders
    out.push(sphere(1.0, 24).scale(2.8, 1.8, 1.4).translate(cx, cy, fz + 6.6));
    // head
    out.push(sphere(1.45, 24).translate(cx, cy - 0.1, fz + 9.0));
    let hood = &sphere(1.85, 24).scale(1.0, 1.0, 1.15).translate(cx, cy + 0.4, fz + 9.3)
        - &bx(cx - 3.0, cx + 3.0, cy - 4.0, cy - 0.6, fz + 7.6, fz + 9.9);
    out.push(hood);
    // forearms
    for s in [-1.0, 1.0] {
        out.push(rod(v(cx + s * 2.2, cy - 0.2, fz + 6.0), v(cx + s * 0.5, cy - 1.9, fz + 3.6), 0.75, 16));
    }
    // hands
    out.push(sphere(0.9, 16).translate(cx, cy - 2.0, fz + 3.5));
    // hammer haft
    out.push(rod(v(cx, cy - 2.2, fz - 0.6), v(cx, cy - 2.2, fz + 5.0), cfg.r_haft(0.45), 12));
    // hammer head
    out.push(bx(cx - 1.4, cx + 1.4, cy - 2.9, cy - 1.5, fz + 4.4, fz + 5.8));
    // robe folds
    if !cfg.fdm {
        let folds = [-50.0, -20.0, 20.0, 50.0, 140.0, 220.0]
            .into_iter()
            .map(|a| {
                bx(-0.18, 0.18, -0.4, 0.4, 0.0, 6.0).rotate(0.0, 0.0, a).translate(
                    cx + 2.75 * (a - 90.0).to_radians().cos() * 0.92,
                    cy + 2.75 * (a - 90.0).to_radians().sin() * 0.92,
                    fz,
                )
            })
            .collect::<Vec<_>>();
        out[2] = diff(&out[2], &folds);
    }
    // chips round the banker, a mallet and a chisel on the banker top
    for _ in 0..14 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(5.6, 8.0);
        let (x, y) = (cx + r * a.cos(), cy + r * a.sin() * 0.9);
        if x.abs() > HALF - 1.2 || y.abs() > HALF - 1.2 {
            continue;
        }
        let ch = rng.uniform(cfg.choose([0.75, 1.05], [1.0, 1.3])[0], cfg.choose([0.75, 1.05], [1.0, 1.3])[1]);
        let mut chip = angular_stone(rng, ch, 0.75);
        // cut the hull's apex flat: a spike up to 1.0 mm tall can stand above the plate (#506)
        if cfg.fdm {
            chip = &chip ^ &bx(-5.0, 5.0, -5.0, 5.0, -5.0, 0.4 * ch);
        }
        out.push(chip.translate(x, y, PLATE + 0.1));
    }
    let (mx, my) = (cx + 3.4, cy - 3.6);
    out.push(cyl(mx, my, bz - 0.1, 1.1, 2.0, cfg.seg(24)).rotate(0.0, 0.0, 0.0));
    out.push(rod(v(mx, my, bz + 0.6), v(mx - 3.4, my + 0.6, bz + 0.6), cfg.r_haft(0.45), 12));
    out.push(rod(v(cx - 4.2, cy - 3.8, bz + 0.25), v(cx - 1.0, cy - 3.6, bz + 0.25), cfg.pick(0.4, 0.5), 12));
    union(&out)
}

/// Underside of the 45-degree lean-to roof.
fn z_u(y: f64) -> f64 {
    HF + (y - SY0)
}

/// Dry-stone lean-to: side walls with sloped tops on the roof line, the back wall running on
/// east as the low yard boundary wall, a timber lintel across the open front; inside, a bench
/// with tools, a frame saw, a grindstone and a bucket.
fn tool_shed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // inner faces
    let (wx0, wx1) = (SX0 + T, SX1 - T);
    // back wall inner face
    let yb = SY1 - T;
    let roofcut =
        prism(&[[SY0 - 5.0, z_u(SY0 - 5.0)], [SY1 + 5.0, z_u(SY1 + 5.0)], [SY1 + 5.0, 200.0], [SY0 - 5.0, 200.0]], -200.0, 200.0);
    // walls are level over the back wall (roof filler sits there)
    let zb = z_u(yb);
    let core =
        union(&[bx(SX0, wx0, SY0, SY1, 0.0, 100.0), bx(wx1, SX1, SY0, SY1, 0.0, 100.0), bx(SX0, SX1, yb, SY1, 0.0, 100.0)]);
    let core = &(&core - &roofcut) - &bx(SX0 - 5.0, SX1 + 5.0, yb, SY1 + 5.0, zb, 200.0);
    let mut tex: Vec<Manifold> = Vec::new();
    // west outer face (facing -X), east outer face, back outer face, and the side walls' front ends
    let d = SY1 - SY0;
    tex.push(
        drystone_texture(d, 0.0, z_u(SY1), rng, 0, true, 178, 9.0, 5.5, 0.5, [0.3, 0.7], [2.2, 4.4], [3.5, 9.0])
            .rotate(0.0, 0.0, -90.0)
            .translate(SX0, (SY0 + SY1) / 2.0, 0.0),
    );
    tex.push(
        drystone_texture(d, 0.0, z_u(SY1), rng, 1, true, 178, 9.0, 5.5, 0.5, [0.3, 0.7], [2.2, 4.4], [3.5, 9.0])
            .rotate(0.0, 0.0, 90.0)
            .translate(SX1, (SY0 + SY1) / 2.0, 0.0),
    );
    let tex =
        &(&union(&tex) - &roofcut.translate(0.0, 0.0, -1.0)) - &bx(SX0 - 5.0, SX1 + 5.0, yb - 0.5, SY1 + 5.0, zb - 1.0, 200.0);
    // back face: courses stop at a level line under the roof (a sloped clip would undercut them)
    let zb_top = zb - 1.0;
    let tex = &tex
        + &drystone_texture(SX1 - SX0, 0.0, zb_top, rng, 1, true, 178, 9.0, 5.5, 0.5, [0.3, 0.7], [2.2, 4.4], [3.5, 9.0])
            .rotate(0.0, 0.0, 180.0)
            .translate((SX0 + SX1) / 2.0, SY1, 0.0);
    let tex = &tex ^ &bx(-HALF, HALF, -HALF, HALF, PLATE - 0.3, 100.0);
    // timber lintel across the front, under the roof line, with a rune-cut stone kneeler each side
    let lint = bx(wx0 - 0.4, wx1 + 0.4, SY0, SY0 + 1.8, HF - 3.4, HF);
    let shed = union(&[core, tex, lint]);
    // floor: flagstones inside
    let mut flags: Vec<Manifold> = Vec::new();
    let mut y = SY0 + 0.3;
    while y < yb - 1.0 {
        let h = rng.uniform(3.4, 5.0).min(yb - y);
        let mut x = wx0 + 0.2;
        while x < wx1 - 1.0 {
            let w = rng.uniform(3.6, 6.0).min(wx1 - 0.2 - x);
            if w > 1.2 {
                flags.push(bx(x + 0.2, x + w - 0.2, y + 0.2, y + h - 0.2, PLATE - 0.3, PLATE + 0.35));
            }
            x += w;
        }
        y += h;
    }
    let shed = union(&[vec![shed], flags].concat());
    // bench along the back wall
    let bz = PLATE + 11.0;
    let (bx0, bx1) = (wx0 + 1.0, wx1 - 1.4);
    let mut items = vec![bx(bx0, bx1, yb - 4.6, yb + 0.1, bz, bz + 1.2)];
    for x in [bx0 + 0.4, bx1 - 1.6] {
        items.push(bx(x, x + 1.2, yb - 4.2, yb - 3.0, PLATE, bz));
        items.push(bx(x, x + 1.2, yb - 1.2, yb + 0.1, PLATE, bz));
    }
    // stretcher
    items.push(bx(bx0 + 0.4, bx1 - 0.4, yb - 4.2, yb - 3.0, PLATE + 2.0, PLATE + 3.0));
    let t = bz + 1.2;
    // mallet (round wooden head) lying on the bench, chisels, set square
    items.push(cyl_x(yb - 2.6, t + 1.3, 1.3, bx0 + 1.6, bx0 + 4.4, cfg.seg(24)));
    items.push(rod(v(bx0 + 4.2, yb - 2.6, t + 1.3), v(bx0 + 8.2, yb - 3.2, t + 0.5), cfg.r_haft(0.45), 12));
    for (_, x) in [bx0 + 9.4, bx0 + 10.8].into_iter().enumerate() {
        items.push(rod(v(x, yb - 4.0, t + 0.35), v(x + 0.6, yb - 0.8, t + 0.35), cfg.pick(0.35, 0.5), 10));
        items.push(cyl_y(x + 0.6, t + 0.5, 0.55, yb - 1.4, yb - 0.4, 12));
    }
    let sq = bx(bx1 - 4.4, bx1 - 0.6, yb - 4.2, yb - 3.3, t, t + cfg.fdm_min(0.6, 1.0));
    let sq = union(&[sq, bx(bx1 - 1.5, bx1 - 0.6, yb - 4.2, yb - 0.6, t, t + cfg.fdm_min(0.6, 1.0))]);
    items.push(sq);
    // tools hanging on pegs in the back wall above the bench: a pick and a mason's level (A-frame)
    let pz = bz + 9.0;
    for x in [bx0 + 3.0, bx0 + 9.0] {
        items.push(cyl_y(x, pz, 0.55, yb - 1.4, yb + 0.2, 12));
    }
    let px = bx0 + 3.0;
    // pick haft
    items.push(rod(v(px, yb - 0.9, pz + 0.3), v(px, yb - 0.9, pz - 5.6), cfg.r_haft(0.45), 12));
    let tip = cfg.pick(0.7, 1.1);
    items.push(hull(&[
        bx(px - 3.4, px - 3.4 + tip, yb - 1.4, yb - 0.4, pz - 6.2, pz - 6.2 + tip),
        bx(px - 0.7, px + 0.7, yb - 1.5, yb - 0.3, pz - 6.4, pz - 4.4),
        bx(px + 3.4 - tip, px + 3.4, yb - 1.4, yb - 0.4, pz - 6.2, pz - 6.2 + tip),
    ]));
    let lx = bx0 + 9.0;
    let lw = cfg.pick(0.6, 1.0);
    for s in [-1.0, 1.0] {
        items.push(rod(v(lx, yb - 0.9, pz + 0.2), v(lx + s * 2.6, yb - 0.9, pz - 6.0), lw / 2.0 + 0.05, 10));
    }
    items.push(bx(lx - 1.8, lx + 1.8, yb - 1.2, yb - 0.6, pz - 4.0, pz - 4.0 + lw));
    // plumb line
    items.push(rod(v(lx, yb - 0.75, pz - 0.2), v(lx, yb - 0.75, pz - 4.6), cfg.pick(0.3, 0.5), 8));
    // frame saw leaning on the east wall inside
    let sx = wx1 - 0.9;
    let fr = cfg.r_haft(0.45);
    let (a, b) = ([sx - 0.4, SY0 + 2.6, PLATE + 0.2], [sx, SY0 + 7.4, PLATE + 17.0]);
    let (c, d2) = ([sx - 0.4, SY0 + 7.6, PLATE + 0.2], [sx, SY0 + 12.0, PLATE + 17.0]);
    items.extend([
        rod(V3(a), V3(b), fr, 12),
        rod(V3(c), V3(d2), fr, 12),
        rod(v(sx - 0.2, SY0 + 5.0, PLATE + 8.4), v(sx - 0.2, SY0 + 9.8, PLATE + 8.4), fr, 12),
    ]);
    items.push(rod(v(sx - 0.1, SY0 + 4.6, PLATE + 15.0), v(sx - 0.1, SY0 + 11.6, PLATE + 15.0), fr, 12));
    // grindstone on a trough frame by the west wall, and a water bucket
    let (gx, gy) = (wx0 + 2.6, SY0 + 4.6);
    let tw = cfg.pick(1.0, 1.3);
    items.push(
        &bx(gx - 1.9, gx + 1.9, gy - 3.6, gy + 3.6, PLATE, PLATE + 2.6)
            - &bx(gx - 1.9 + tw, gx + 1.9 - tw, gy - 3.6 + tw, gy + 3.6 - tw, PLATE + 1.2, PLATE + 3.0),
    );
    items.push(cyl_x(gy, PLATE + 5.2, 3.6, gx - 0.7, gx + 0.7, cfg.seg(48)));
    items.push(cyl_x(gy, PLATE + 5.2, 0.6, gx - 2.2, gx + 2.2, 16));
    for s in [-1.0, 1.0] {
        items.push(bx(gx + s * 1.6 - 0.5, gx + s * 1.6 + 0.5, gy - 0.5, gy + 0.5, PLATE + 2.0, PLATE + 5.6));
    }
    // crank
    items.push(rod(v(gx + 2.2, gy, PLATE + 5.2), v(gx + 2.2, gy - 2.6, PLATE + 6.4), 0.5, 10));
    let (kx, ky) = (wx0 + 7.6, SY0 + 2.6);
    let bw = cfg.pick(0.9, 1.25);
    let bucket = &cone(kx, ky, PLATE, 1.8, 2.1, 3.2, cfg.seg(32))
        - &cone(kx, ky, PLATE + 0.9, 1.8 - bw + 0.15, 2.1 - bw, 3.0, cfg.seg(32));
    items.push(bucket);
    if !cfg.fdm {
        items.push(&cyl(kx, ky, PLATE + 0.8, 2.1, 0.6, cfg.seg(32)) - &cyl(kx, ky, PLATE, 1.7, 2.0, cfg.seg(32)));
    }
    union(&[vec![shed], items].concat())
}

/// Low dry-stone boundary wall from the shed along the back to the east corner, and a pile of
/// broken stone and spalls heaped against it.
fn boundary_and_rubble(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (SX1 - 0.5, HALF - 0.9);
    let yo = HALF - 0.9;
    let yb = yo - T;
    let wh = 8.0;
    let core = bx(x0, x1, yb, yo, 0.0, wh);
    let tex = union(&[
        drystone_texture(x1 - x0, 0.0, wh, rng, 0, false, 0, 9.0, 5.5, 0.5, [0.3, 0.7], [2.2, 4.4], [3.5, 9.0]).translate(
            (x0 + x1) / 2.0,
            yb,
            0.0,
        ),
        drystone_texture(x1 - x0, 0.0, wh, rng, 0, false, 0, 9.0, 5.5, 0.5, [0.3, 0.7], [2.2, 4.4], [3.5, 9.0])
            .rotate(0.0, 0.0, 180.0)
            .translate((x0 + x1) / 2.0, yo, 0.0),
        drystone_texture(T, 0.0, wh, rng, 0, false, 0, 9.0, 5.5, 0.5, [0.3, 0.6], [2.2, 4.4], [1.8, 2.4])
            .rotate(0.0, 0.0, 90.0)
            .translate(x1, (yb + yo) / 2.0, 0.0),
    ]);
    let tex = &tex ^ &bx(x0 - 0.5, HALF, -HALF, HALF, PLATE - 0.3, 50.0);
    let mut tops: Vec<Manifold> = Vec::new();
    let mut x = x0 + 0.3;
    // coping: stones set on edge along the top
    while x < x1 - 1.0 {
        let w = rng.uniform(1.6, 2.6).min(x1 - 0.2 - x);
        if w > 1.0 {
            tops.push(stone(x, x + w - 0.3, wh - 0.2, wh + rng.uniform(1.4, 2.2), 0.2, T - 0.2).translate(0.0, yb + 0.2, 0.0));
        }
        x += w;
    }
    let wall = union(&[vec![core, tex], tops].concat());
    // rubble pile
    let mut lumps: Vec<Manifold> = Vec::new();
    let (cx, cy) = (13.4, HALF - 6.4);
    let mound = |x: f64, y: f64| PLATE - 0.4 + 5.6 * (1.0 - ((x - cx) / 8.0).powi(2) - ((y - cy) / 4.2).powi(2)).max(0.0).sqrt();
    for _ in 0..46 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = rng.uniform(0.0, 1.0).powf(0.6) * 6.4;
        x = cx + rr * a.cos() * 1.4;
        let y = cy + rr * a.sin() * 0.7;
        let hz = (7.0 * (1.0 - rr / 7.0)).max(0.0) + PLATE;
        let r = rng.uniform(cfg.choose([1.3, 2.3], [1.7, 2.6])[0], cfg.choose([1.3, 2.3], [1.7, 2.6])[1]);
        lumps.push(angular_stone(rng, r, cfg.pick(0.7, 0.85)).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            x,
            y,
            hz.min(mound(x, y)) - r * 0.15,
        ));
    }
    lumps.push(sphere(1.0, 32).scale(8.0, 4.2, 5.6).translate(cx, cy, PLATE - 0.4));
    let heap = &union(&lumps) ^ &bx(-HALF + 0.2, HALF - 0.2, -HALF + 0.2, HALF - 0.2, PLATE - 0.3, 50.0);
    // a hand barrow (two poles under a plank bed) set down beside the pile
    let (hx, hy) = (3.4, HALF - 7.0);
    let mut barrow = vec![bx(hx - 2.2, hx + 2.2, hy - 3.0, hy + 3.0, PLATE + 1.0, PLATE + 1.0 + cfg.pick(0.9, 1.2))];
    for s in [-1.0, 1.0] {
        let xp = hx + s * 2.2;
        let pw = cfg.pick(1.0, 1.3);
        barrow.push(bx(xp.min(xp + s * pw), xp.max(xp + s * pw), hy - 5.6, hy + 5.6, PLATE + 1.0, PLATE + 1.0 + pw));
        for y in [hy - 2.4, hy + 2.4] {
            barrow.push(bx(hx + s * 1.6 - 0.5, hx + s * 1.6 + 0.5, y - 0.5, y + 0.5, PLATE - 0.2, PLATE + 1.2));
        }
    }
    barrow.push(angular_stone(rng, 1.6, 0.7).translate(hx, hy, PLATE + 1.0 + cfg.pick(0.9, 1.2) + 0.4));
    union(&[vec![wall, heap], barrow].concat())
}

/// Removable mono-pitch slate roof: a 45-degree slab over the shed with a blunt front eave and
/// slate rows, two sloped locating rails inside the side walls.
fn shed_roof(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let p = 45.0_f64.to_radians();
    let tv = T / p.cos();
    let oe = 2.4;
    // eave (front) and back edge
    let (ye0, ye1) = (SY0 - oe, SY1);
    let (xe0, xe1) = (SX0 - 0.0, SX1 + 1.2);
    let sf = cfg.pick(0.9, 1.4);
    let slab = prism(&[[ye0, z_u(ye0)], [ye1, z_u(ye1)], [ye1, z_u(ye1) + tv], [ye0, z_u(ye0) + tv]], xe0, xe1);
    let slab = &slab
        - &prism(&[[ye0 - 1.0, z_u(ye0) - 1.0], [ye0 + sf, z_u(ye0 + sf)], [ye0 - 1.0, z_u(ye0 + sf)]], xe0 - 1.0, xe1 + 1.0);
    // slate rows up the slope (slope-local: a up-slope, b normal, e along X)
    let dir = v(0.0, p.cos(), p.sin());
    let n = v(0.0, -p.sin(), p.cos());
    let big_x = dir.cross(n);
    let sl = (ye1 - ye0) / p.cos();
    let rows = roof_rows(cfg, xe1 - xe0, sl, "slate", &mut rng, None);
    let o = v((xe0 + xe1) / 2.0, ye0, z_u(ye0) + tv);
    let rows = &place(&rows, M3([dir, n, big_x]), o) ^ &bx(xe0, xe1, ye0, ye1, 0.0, 100.0);
    // capping stones along the top edge, over the back wall
    let cap = bx(xe0, xe1, ye1 - 2.4, ye1, z_u(ye1) + tv - 0.6, z_u(ye1) + tv + 1.6);
    let capj = if cfg.fdm {
        Vec::new()
    } else {
        arange(xe0 + 4.6, xe1 - 2.0, 4.8)
            .into_iter()
            .map(|x| bx(x - 0.2, x + 0.2, ye1 - 3.0, ye1 + 1.0, z_u(ye1) + tv, z_u(ye1) + tv + 2.0))
            .collect::<Vec<_>>()
    };
    let cap = diff(&cap, &capj);
    // locating rails, sloped, just inside the side walls, stopping short of lintel and back wall
    let mut rails: Vec<Manifold> = Vec::new();
    let (ra, rb) = (SY0 + 1.8 + CLEAR, SY1 - T - CLEAR);
    for x0 in [SX0 + T + CLEAR, SX1 - T - CLEAR - 1.6] {
        rails.push(prism(&[[ra, z_u(ra) - 3.0], [rb, z_u(rb) - 3.0], [rb, z_u(rb) + 0.2], [ra, z_u(ra) + 0.2]], x0, x0 + 1.6));
    }
    // weight stones holding the slates down against mountain winds, two rows across the slope
    let mut wst: Vec<Manifold> = Vec::new();
    for f in [0.35, 0.68] {
        let y = ye0 + f * (ye1 - ye0);
        for x in linspace(xe0 + 3.0, xe1 - 3.0, 4) {
            let r = rng.uniform(1.3, 1.6);
            let st = sphere(r, cfg.seg(20)).scale(rng.uniform(1.1, 1.4), 1.0, 0.75).rotate(-45.0, 0.0, rng.uniform(-30.0, 30.0));
            wst.push(st.translate(x + rng.uniform(-0.8, 0.8), y - 0.3, z_u(y) + tv + 0.3));
        }
    }
    // filler over the back wall, whose top is level: sits on it under the slab
    let fill = prism(
        &[
            [SY1 - T + CLEAR, z_u(SY1 - T)],
            [SY1, z_u(SY1 - T)],
            [SY1, z_u(SY1) + 0.1],
            [SY1 - T + CLEAR, z_u(SY1 - T + CLEAR) + 0.1],
        ],
        SX0,
        SX1,
    );
    union(&[vec![slab, rows, cap, fill], rails, wst].concat())
}
