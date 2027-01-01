//! Mountain Stone Town (#167): Rope Lift Station (#183), key `mtn_lift_station`.
//!
//! A dry-stone winch house at the top of a cliff cable lift on a 2x2 plate. A flagged loading
//! platform runs out to a rough rock lip (the drop). A big spoked rope wheel on a timber A-frame
//! gantry stands in front of the house; the rope runs from a winding drum inside, through the front
//! window slot, over the wheel groove and down to an iron hook that carries a wicker basket. Inside,
//! a band brake with a lever and counterweight on the drum, a peg rail with spare sheave blocks and a
//! rope coil on the back wall, and sacks waiting by the front wall.
//! Three prints: `base` (plate, platform, house, drum, gantry, wheel, rope, props), `roof`
//! (removable slab roof) and `basket` (separate wicker basket hanging on the hook).
//!
//! Detail pass (#2834): a yeti wants to ride down and is afraid of heights. He sits on the crate, one hand over his eyes,
//! and peeks between the fingers; the other hand is clamped to the mooring bollard, to which he has roped himself as well.
//! His carpetbag stands behind him. The conductor, a marmot in a peaked cap, leans out of the basket and beckons. A marmot
//! pup on the yeti's head has both arms in the air: for the pup the ride has already begun.
//!
//! Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{Local, curve, hoop, lock, marmot, marmot_arm, marmot_head, pelt, two_bone};
use crate::kits::mountain::{drystone_walls, plate_boulder, slate_roof};
use crate::kits::village::{
    arange, at, bevel_plate, bx, cyl, cyl_x, cyl_y, diff, hull, make_room, revolve, rod, solid, sphere, union, Opening, FLOOR, T,
};
use crate::kits::village_walls::floor_flags;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

const W: f64 = 30.0;
const DP: f64 = 24.0;
const HW: f64 = 36.0;
const XC: f64 = -8.0;
const YC: f64 = 11.0;
/// loading platform top
const ZP: f64 = 2.4;
/// rope wheel center
const YW: f64 = -10.0;
/// rope wheel center
const ZW: f64 = 26.0;
/// rope wheel outer radius
const RW: f64 = 11.0;
/// rope wheel center
const XW: f64 = -8.0;
/// trestle offset from the wheel plane (clear of the basket)
const XT: f64 = 7.0;
/// basket / hook axis
const BY: f64 = -19.5;
/// inner wall faces
const YB_IN: f64 = 20.6;
/// inner wall faces
const XL_IN: f64 = -20.6;
/// inner wall faces
const YF_IN: f64 = 1.4;
/// basket top
const BZT: f64 = 13.5;
/// basket / hook axis
const BX: f64 = -8.0;
/// the crate the yeti sits on: middle and height
const CRATE: [f64; 2] = [15.0, -14.0];
const CRATE_H: f64 = 5.0;
/// mooring bollard he holds on to
const BOLLARD: [f64; 2] = [18.0, -20.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 183;
    let mut rng = Rng::new(seed as u64);
    let body = drystone_walls(cfg, W, DP, HW, &faces(), &mut rng, seed + 11, T, FLOOR, "drystone");
    let house = body.translate(XC, YC, 0.0);
    let house = &house - &floor_flags(W, DP, FLOOR, &mut rng, T, 5.0).translate(XC, YC, 0.0);
    let base = union(&[
        ground(cfg, &mut Rng::new((seed + 2) as u64)),
        platform(&mut Rng::new((seed + 4) as u64)),
        house,
        drum(cfg),
        wheel(cfg),
        gantry(cfg),
        rope_and_hook(cfg),
        props(cfg),
        fittings(cfg),
        sculpted(cfg, &yeti(cfg)),
        sculpted(cfg, &pup(cfg)),
        sculpted(cfg, &carpetbag(cfg)),
    ]);
    let base = &base ^ &bx(-25.4, 25.4, -25.4, 25.4, 0.0, 200.0);
    let roof = slate_roof(cfg, W, DP, HW, seed, 45.0, None, 2.4, 2.0, Some(4.6), false, "slab").translate(XC, YC, 0.0);
    let mut pieces = vec![("base", base), ("roof", roof), ("basket", &basket(cfg) + &sculpted(cfg, &conductor(cfg)))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn faces() -> Vec<(&'static str, Vec<Opening>)> {
    vec![
        ("front", vec![Opening { kind: "window", u: 4.0, z0: 12.0, w: 8.0, h: 8.0, shutters: true, leaf: "", carve: false }]),
        ("right", vec![Opening { kind: "door", u: 0.0, z0: 2.0, w: 12.0, h: 30.0, shutters: true, leaf: "", carve: false }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 16.0, w: 6.0, h: 8.0, shutters: true, leaf: "", carve: false }]),
        ("back", vec![]),
    ]
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bevel_plate(-25.4, 25.4, -25.4, 25.4, FLOOR, 0.6);
    let mut parts = vec![plate];
    for _ in 0..90 {
        let (x, y) = (rng.uniform(-24.0, 24.0), rng.uniform(-24.0, 24.0));
        if (-24.0 < x && x < 8.0) && (-2.0 < y && y < 24.0) || y < -0.5 || y > 24.3 {
            if !(x > 8.0 && y > -0.5) {
                continue;
            }
        }
        let r = rng.uniform(0.5, 0.9);
        parts.push(sphere(r, 12).scale(1.2, 1.0, 0.6).translate(x, y, FLOOR - 0.1));
    }
    // rough rock lip: a row of irregular boulders along the cliff edge
    let mut rb = Rng::new(7);
    let mut x = -24.0;
    while x < 24.0 {
        let r = rb.uniform(1.5, 2.5);
        parts.push({
            let y_a = -23.6 + rb.uniform(-0.5, 0.4);
            plate_boulder(cfg, x, y_a, r, FLOOR, &mut rb)
        });
        x += r * 1.5;
    }
    union(&parts)
}

/// Flagstone loading platform in front of the house with grooved joints.
fn platform(rng: &mut Rng) -> Manifold {
    let (x0, x1, y0, y1) = (-23.0, 23.0, -23.0, -0.9);
    let slab = bx(x0, x1, y0, y1, FLOOR - 0.3, ZP);
    let mut g: Vec<Manifold> = Vec::new();
    for y in arange(y1 - 4.6, y0 + 2.0, -4.6) {
        g.push(bx(x0 - 1.0, x1 + 1.0, y - 0.2, y + 0.2, ZP - 0.4, ZP + 0.1));
    }
    let ys = [arange(y1, y0, -4.6), vec![y0]].concat();
    for (ya, yb) in ys[1..].iter().copied().zip(ys[..ys.len() - 1].iter().copied()) {
        let mut x = x0 + rng.uniform(2.0, 5.0);
        while x < x1 - 2.0 {
            g.push(bx(x - 0.2, x + 0.2, ya, yb, ZP - 0.4, ZP + 0.1));
            x += rng.uniform(4.0, 7.0);
        }
    }
    diff(&slab, &g)
}

fn drum(cfg: &Cfg) -> Manifold {
    let zc = FLOOR + 9.0;
    let (xa, xb) = (XC - 7.0, XC + 7.0);
    let d_ = cyl_x(YC, zc, 3.5, xa, xb, cfg.seg(40));
    let gw = cfg.pick(0.5, 0.8);
    let gd = 0.3;
    let mut cuts: Vec<Manifold> = Vec::new();
    for k in 0..5 {
        let x = xa + 1.6 + k as f64 * (xb - xa - 3.2) / 4.0;
        cuts.push(
            &cyl_x(YC, zc, 4.0, x - gw / 2.0, x + gw / 2.0, cfg.seg(40))
                - &cyl_x(YC, zc, 3.5 - gd, x - 1.0, x + 1.0, cfg.seg(40)),
        );
    }
    let d_ = diff(&d_, &cuts);
    let mut parts = vec![d_, cyl_x(YC, zc, 1.0, xa - 3.0, xb + 3.0, 20)];
    // bearing blocks 3 x 4 x 9
    for xe in [xa - 3.0, xb] {
        parts.push(bx(xe, xe + 3.0, YC - 2.0, YC + 2.0, FLOOR - 0.2, zc + 0.5));
    }
    // crank on the right end
    let xr = xb + 3.0;
    let rh = cfg.r_haft(0.6);
    parts.push(rod(v(xr, YC, zc), v(xr, YC, zc + 4.0), rh, 16));
    parts.push(rod(v(xr, YC, zc + 4.0), v(xr + 4.0, YC, zc + 4.0), rh, 16));
    union(&parts)
}

fn wheel(cfg: &Cfg) -> Manifold {
    let ri = cfg.pick(9.4, 9.0);
    let seg = cfg.seg(96);
    let ring = &cyl_x(YW, ZW, RW, XW - 1.5, XW + 1.5, seg) - &cyl_x(YW, ZW, ri, XW - 2.0, XW + 2.0, seg);
    // groove half width
    let gh = cfg.pick(0.5, 0.6);
    // plain square groove: the cone pair leaves a rim ridge joined by a zero-thickness line (#506, #511)
    let cut = &cyl_x(YW, ZW, RW + 1.0, XW - gh, XW + gh, seg) - &cyl_x(YW, ZW, RW - 0.8, XW - gh - 1.0, XW + gh + 1.0, seg);
    let ring = &ring - &cut;
    let rs = cfg.fdm_min(0.7, 1.0);
    let mut parts = vec![ring, cyl_x(YW, ZW, 2.0, XW - 2.0, XW + 2.0, 32), cyl_x(YW, ZW, 1.0, XW - XT - 1.5, XW + XT + 1.5, 24)];
    for k in 0..8 {
        let a = (45.0 * k as f64 + 22.5).to_radians();
        parts.push(rod(v(XW, YW, ZW), v(XW, YW + (ri + 0.4) * a.cos(), ZW + (ri + 0.4) * a.sin()), rs, 12));
    }
    union(&parts)
}

/// Square timber post between points a and b (hull of two small cubes).
fn post(a: [f64; 3], b: [f64; 3], s: f64) -> Manifold {
    let h = s / 2.0;
    hull(&[a, b].into_iter().map(|p| bx(p[0] - h, p[0] + h, p[1] - h, p[1] + h, p[2] - h, p[2] + h)).collect::<Vec<_>>())
}

fn gantry(cfg: &Cfg) -> Manifold {
    let s = cfg.pick(1.6, 1.8);
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let x = XW + sx * XT;
        let top = [x, YW, ZW];
        for yy in [YW - 7.0, YW + 7.0] {
            parts.push(post([x, yy, ZP + 0.1], top, s));
        }
        let zt_ = ZW - 12.0;
        let yl = YW - 7.0 + 7.0 * (zt_ - ZP) / (ZW - ZP);
        let yr = YW + 7.0 - 7.0 * (zt_ - ZP) / (ZW - ZP);
        parts.push(bx(x - s / 2.0, x + s / 2.0, yl, yr, zt_ - s / 2.0, zt_ + s / 2.0));
        // bearing block on the A-frame top
        parts.push(bx(x - 1.2, x + 1.2, YW - 2.0, YW + 2.0, ZW - 1.8, ZW + 1.8));
        // back stays to the house front wall top
        parts.push(post([x, YW, ZW + 0.5], [x - 0.0, -0.4, ZW + 3.5], s));
        parts.push(post([x, YW, ZW - 1.0], [x, -0.4, ZW - 6.0], s));
    }
    union(&parts)
}

fn rope_and_hook(cfg: &Cfg) -> Manifold {
    let rr = cfg.fdm_min(0.6, 0.8);
    let zd = FLOOR + 9.0;
    // drum to front slot
    let mut pts = vec![[XW, YC - 3.4, zd + 1.0], [XW, YC - 12.0 + 0.5, zd + 4.0]];
    let gr = RW - 0.4;
    // over the wheel groove
    for ang in (0..181).step_by(30) {
        let a = (ang as f64).to_radians();
        pts.push([XW, YW + gr * a.cos(), ZW + gr * a.sin()]);
    }
    pts.push([XW, YW - RW + 0.5, ZW - 4.0]);
    pts.push([XW, BY, FLOOR + 19.0]);
    let mut parts = (0..pts.len() - 1).map(|i| rod(V3(pts[i]), V3(pts[i + 1]), rr, 14)).collect::<Vec<_>>();
    for p in pts[1..pts.len() - 1].iter().copied() {
        parts.push(at(&sphere(rr, 12), V3(p)));
    }
    // iron hook: arm, shank and a cross bar that passes through the basket ring
    let hr = cfg.pick(0.37, 0.5);
    let xs = XW + cfg.pick(1.5, 1.8);
    let zb = FLOOR + 14.5;
    parts.push(rod(v(XW, BY, FLOOR + 19.0), v(xs, BY, FLOOR + 19.0), hr, 12));
    parts.push(rod(v(xs, BY, FLOOR + 19.0), v(xs, BY, zb), hr, 12));
    parts.push(rod(v(xs, BY, zb), v(XW - 0.6, BY, zb), hr, 12));
    parts.push(sphere(hr, 12).translate(XW - 0.6, BY, zb));
    union(&parts)
}

/// Torus about the Z axis at the origin.
fn lift_station_torus(big_r: f64, r: f64, seg: usize) -> Manifold {
    revolve(&CrossSection::circle(r, 12 as i32).translate(big_r, 0.0), seg)
}

fn props(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let rt = cfg.fdm_min(0.6, 0.8);
    // coiled ropes
    for [cx, cy] in [[3.6, -12.5], [9.0, -6.5]] {
        for k in 0..3 {
            parts.push(lift_station_torus(3.0, rt, 32).translate(cx, cy, ZP + rt - 0.1 + k as f64 * (2.0 * rt - 0.2)));
        }
    }
    // crate
    let [cx, cy] = CRATE;
    let crate_ = bx(cx - 2.5, cx + 2.5, cy - 2.5, cy + 2.5, ZP - 0.1, ZP + CRATE_H);
    let gw = cfg.pick(0.3, 0.45);
    let mut g: Vec<Manifold> = Vec::new();
    for z in [ZP + 1.5, ZP + 3.1, ZP + 4.5] {
        g.push(bx(cx - 3.0, cx + 3.0, cy - 2.5 - 0.1, cy - 2.5 + 0.25, z - gw / 2.0, z + gw / 2.0));
        g.push(bx(cx + 2.5 - 0.25, cx + 2.6, cy - 3.0, cy + 3.0, z - gw / 2.0, z + gw / 2.0));
    }
    parts.push(diff(&crate_, &g));
    // mooring bollard
    let [bx_, by] = BOLLARD;
    parts.push(cyl(bx_, by, ZP - 0.1, 1.6, 4.0, 24));
    parts.push(sphere(1.6, 24).scale(1.0, 1.0, 0.55).translate(bx_, by, ZP + 3.9));
    parts.push(cyl(bx_, by, ZP - 0.1, 2.1, 0.8, 24));
    union(&parts)
}

/// Spare pulley block hung on a peg on the wall y = yw (toward -y): a rounded shell with a
/// sheave showing at its mouth and a hook loop on top.
fn sheave_block(cfg: &Cfg, x: f64, yw: f64, z_top: f64) -> Manifold {
    let t = cfg.pick(1.6, 1.8);
    let shell = hull(&[
        bx(x - 1.2, x + 1.2, yw - t, yw + 0.01, z_top - 4.2, z_top - 3.6),
        bx(x - 1.5, x + 1.5, yw - t, yw + 0.01, z_top - 2.8, z_top - 1.4),
        bx(x - 0.9, x + 0.9, yw - t, yw + 0.01, z_top - 0.6, z_top - 0.59),
    ]);
    let sheave = cyl_y(x, z_top - 2.2, 1.0, yw - t - 0.3, yw - 0.3, cfg.seg(24));
    let hook = lift_station_torus(0.8, cfg.fdm_min(0.4, 0.55), 16).rotate(90.0, 0.0, 0.0).translate(x, yw - 0.6, z_top + 0.3);
    union(&[shell, sheave, hook])
}

/// Band brake and lever on the winding drum, a peg rail on the back wall with two spare sheave
/// blocks and a hung rope coil, and sacks waiting by the front wall.
fn fittings(cfg: &Cfg) -> Manifold {
    let zc = FLOOR + 9.0;
    let mut parts: Vec<Manifold> = Vec::new();
    // band brake: a strap round the drum near its left end, a pivot block on the floor and a lever
    let xb = XC - 5.6;
    let bt = cfg.fdm_min(0.55, 0.7);
    let band = lift_station_torus(3.5 + bt - 0.05, bt, 40).rotate(0.0, 90.0, 0.0).translate(xb, YC, zc);
    let piv = bx(xb - 1.0, xb + 1.0, YC + 3.4, YC + 5.4, FLOOR - 0.2, FLOOR + 2.4);
    let lr = cfg.r_haft(0.6);
    // band link to the pivot
    // lever, leaning back
    let lever = vec![
        rod(v(xb, YC + 3.6, zc - 1.2), v(xb, YC + 4.4, FLOOR + 1.6), lr, 12),
        rod(v(xb, YC + 4.4, FLOOR + 1.6), v(xb, YC + 7.6, FLOOR + 16.0), lr, 12),
    ];
    // counterweight block
    let weight = bx(xb - 1.1, xb + 1.1, YC + 6.8, YC + 8.6, FLOOR + 15.0, FLOOR + 17.4);
    parts.extend([band, piv, weight]);
    parts.extend(lever);
    // peg rail on the back wall with two sheave blocks and a coil of rope
    let zr = FLOOR + 22.0;
    parts.push(bx(XC - 12.0, XC + 2.0, YB_IN - cfg.pick(0.9, 1.2), YB_IN + 0.01, zr, zr + 1.2));
    for x in [XC - 9.5, XC - 5.5, XC - 0.5] {
        parts.push(bx(x - 0.4, x + 0.4, YB_IN - 2.2, YB_IN, zr + 0.2, zr + 1.0));
    }
    parts.extend([sheave_block(cfg, XC - 9.5, YB_IN, zr - 0.6), sheave_block(cfg, XC - 5.5, YB_IN, zr - 0.6)]);
    let rt = cfg.fdm_min(0.6, 0.8);
    parts.push(lift_station_torus(2.6, rt, 32).rotate(90.0, 0.0, 0.0).translate(XC - 0.5, YB_IN - rt + 0.1, zr - 1.6));
    parts.push(lift_station_torus(2.2, rt, 32).rotate(90.0, 0.0, 0.0).translate(XC - 0.5, YB_IN - 3.0 * rt + 0.4, zr - 2.0));
    // sacks waiting in the front-left corner
    for [x, y, z, r] in [
        [XL_IN + 2.6, YF_IN + 2.6, FLOOR - 0.1, 2.2],
        [XL_IN + 6.6, YF_IN + 2.3, FLOOR - 0.1, 2.0],
        [XL_IN + 4.4, YF_IN + 2.6, FLOOR + 2.6, 1.9],
    ] {
        parts.push(sphere(1.0, cfg.seg(24)).scale(r, r * 0.85, r * 0.7).translate(x, y, z + r * 0.62));
        parts.push(cyl(x, y, z + r * 1.1, r * 0.35, r * 0.5, cfg.seg(12)));
    }
    union(&parts)
}

fn basket(cfg: &Cfg) -> Manifold {
    let (ro, h) = (5.5, 7.0);
    let wall = cfg.pick(1.2, 1.4);
    let z0 = BZT - h;
    let seg = cfg.seg(48);
    let body = &cyl(BX, BY, z0, ro, h, seg) - &cyl(BX, BY, z0 + 1.2, ro - wall, h, seg);
    let dep = cfg.pick(0.3, 0.4);
    let mut cuts: Vec<Manifold> = Vec::new();
    let n = cfg.choose(14, 10);
    let rows = cfg.choose(6, 4);
    let span = h - 2.0;
    let rh = span / rows as f64;
    // keep ridges >= min feature
    let dh = rh - cfg.pick(0.65, 1.05);
    let dw = cfg.pick(1.3, 1.5);
    for row in 0..rows {
        let zc = z0 + 1.0 + rh * (row as f64 + 0.5);
        for i in 0..n {
            let a = 360.0 / n as f64 * (i as f64 + (if row % 2 != 0 { 0.5 } else { 0.0 }));
            let c = bx(ro - dep, ro + 1.0, -dw / 2.0, dw / 2.0, zc - dh / 2.0, zc + dh / 2.0);
            cuts.push(c.rotate(0.0, 0.0, a).translate(BX, BY, 0.0));
        }
    }
    let body = diff(&body, &cuts);
    let rt = cfg.fdm_min(0.6, 0.8);
    let mut parts = vec![body, lift_station_torus(ro - rt + 0.3, rt, seg).translate(BX, BY, BZT - rt + 0.2)];
    let rb = cfg.fdm_min(0.5, 0.7);
    let (rg, tg) = (cfg.pick(1.2, 1.5), cfg.pick(0.5, 0.6));
    let zr = FLOOR + 14.5;
    let ring = revolve(&CrossSection::circle(tg, 12 as i32).translate(rg, 0.0), 24).rotate(0.0, 90.0, 0.0).translate(BX, BY, zr);
    parts.push(ring);
    // bail rods
    for s in [-1.0, 1.0] {
        parts.push(rod(v(BX, BY + s * (ro - 0.3), BZT), v(BX, BY + s * rg, zr), rb, 12));
    }
    union(&parts)
}

// ---------------------------------------------------------------- the passenger and the conductor

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.11), 0.8))
}

/// The yeti's frame: z = 0 is the top of the crate. He looks toward the basket and the drop; the bollard is on his left.
fn yeti_place() -> Local {
    Local::new(v(CRATE[0], CRATE[1], ZP + CRATE_H), rot(0.0, 0.0, -53.0), 1.0)
}

/// The frame of his head, turned away from the drop.
fn yeti_head() -> Local {
    let k = yeti_place();
    Local::new(k.p(0.0, -2.2, 15.4), k.r * rot(4.0, 0.0, 20.0), 1.0)
}

/// Height of the rope round his middle, in his frame.
const BELT: f64 = 5.0;

/// The yeti, 19 mm tall from the crate to his crown.
fn yeti(cfg: &Cfg) -> Vec<Op> {
    let k = yeti_place();
    let h = yeti_head();
    let trunk = || {
        vec![
            add(k.ell([0.0, 0.6, 2.6], [5.0, 4.2, 3.4]), 0.0),
            add(k.ell([0.0, -0.3, 6.2], [4.4, 4.0, 4.4]), 1.0),
            add(k.ell([0.0, -0.2, 11.0], [4.9, 3.5, 3.7]), 1.2),
            add(k.cone([0.0, -0.6, 12.6], [0.0, -1.8, 15.0], 3.0, 2.6), 1.0),
        ]
    };
    let mut o = trunk();
    let mut fur = Vec::new();
    let size = (0.42, 2.0);

    // coat of the trunk, and the rope that lies on it
    let f = Field::from_ops(&trunk(), cfg.vox(0.14), 0.8);
    let axis = [[0.0, 0.4, 1.0], [0.0, 0.0, 6.0], [0.0, -0.2, 10.5], [0.0, -0.8, 13.6]].map(|q| k.at(V3(q)));
    let hang = |along: V3| move |_: V3, out: V3| (along * 0.5 - UP).perp(out);
    fur.extend(pelt(cfg, &f, &axis, 1.5, size, 2834, hang(-UP), |q| {
        let z = k.local(q)[2];
        z > 1.4 && (z - BELT).abs() > 0.8
    }));
    let r = cfg.pick(0.45, 0.55);
    let middle = k.p(0.0, 0.0, BELT);
    let on_coat = |deg: f64| {
        let d = k.dir(deg.to_radians().sin(), -deg.to_radians().cos(), 0.0);
        f.surface_point(middle, d, 7.0).expect("the rope lies on the trunk") + d * 0.3
    };
    let ring: Vec<V3> = linspace(0.0, 360.0, 25).map(on_coat).collect();
    let mut rope: Vec<Op> = ring.windows(2).map(|w| add(Cone(w[0], w[1], r, r), 0.03)).collect();
    // knot, its loose end, and the line down to two turns round the bollard
    let knot = on_coat(66.0);
    rope.push(add(Sphere(knot, 0.95), 0.08));
    rope.push(add(curve(&[knot, knot + k.dir(0.3, -1.0, -0.4) * 1.2, knot + k.dir(0.1, -0.9, -1.4) * 2.2], &[r]), 0.05));
    let post = k.local(v(BOLLARD[0], BOLLARD[1], ZP));
    let turn = 1.6 + 0.7 * r;
    let line = [k.local(knot), v(6.1, -2.6, 2.6), v(6.5, -3.1, -0.4), post + v(0.0, -turn, 1.7)].map(|q| k.at(q));
    rope.push(add(curve(&line, &[r]), 0.05));
    for z in [1.2, 1.2 + 1.8 * r] {
        rope.push(add(hoop(k.at(post + UP * z), UP, turn, r), 0.03));
    }

    for s in [-1.0, 1.0] {
        // knees together, toes in
        let [hip, knee, ankle] = [[2.5 * s, -1.4, 1.9], [2.6 * s, -5.0, 2.7], [2.2 * s, -5.0, -3.4]].map(|q| k.at(V3(q)));
        let limb = || vec![add(Cone(hip, knee, 2.5, 2.1), 0.7), add(Cone(knee, ankle, 2.05, 1.5), 0.6)];
        let f = Field::from_ops(&limb(), cfg.vox(0.14), 0.8);
        fur.extend(pelt(cfg, &f, &[knee, knee.lerp(ankle, 0.5), ankle], 1.4, (0.4, 1.6), 41, hang((ankle - knee).unit()), |q| k.local(q)[2] > -3.0));
        o.extend(limb());
        let foot = Local::new(k.p(2.1 * s, -5.4, -5.0), k.r * rot(0.0, 0.0, -16.0 * s), 1.0);
        o.push(add(foot.ell([0.0, -0.9, 0.75], [1.65, 2.5, 1.1]), 0.5));
        for (x, y) in [(-1.15, -2.7), (-0.4, -3.1), (0.4, -3.1), (1.15, -2.7)] {
            o.push(add(foot.sphere([x, y, 0.55], 0.62), 0.12));
        }
    }

    // left arm: out to the bollard, the hand clamped over its head
    let head = post[2] + 4.7;
    let (sh, wrist) = (k.p(4.3, -0.4, 12.2), k.at(v(post[0], post[1] + 0.3, head + 1.4)));
    let (elbow, wrist) = two_bone(sh, wrist, 6.0, 5.9, k.dir(1.0, 0.5, 0.2));
    arm(cfg, &mut o, &mut fur, [sh, elbow, wrist], &hang((wrist - elbow).unit()));
    o.push(add(k.ell([post[0], post[1], head + 0.4], [2.0, 1.85, 0.95]), 0.5));
    let rf = cfg.pick(0.52, 0.6);
    for a in [-108.0, -62.0, -16.0, 30.0, 150.0f64] {
        let (sn, cs) = a.to_radians().sin_cos();
        let q = |r: f64, z: f64| k.at(v(post[0] + r * cs, post[1] + r * sn, head + z));
        o.push(add(Cone(q(1.3, 0.5), q(2.0, -0.2), rf * 1.15, rf * 1.1), 0.15));
        o.push(add(Cone(q(2.0, -0.2), q(1.95, -1.9), rf * 1.1, rf), 0.08));
    }

    // right arm: the hand over his eyes
    let (sh, wrist) = (k.p(-4.3, -0.6, 12.2), h.p(-3.5, -3.9, -1.0));
    let (elbow, wrist) = two_bone(sh, wrist, 6.0, 5.6, k.dir(-0.7, -0.2, -1.0));
    arm(cfg, &mut o, &mut fur, [sh, elbow, wrist], &hang((elbow - wrist).unit()));

    o.extend(fur);
    o.extend(yeti_face(cfg, &h));
    // palm on the right cheek, two fingers over the brows, two under the eyes
    o.push(add(h.ell([-2.5, -3.8, 0.2], [1.35, 0.85, 1.6]), 0.3));
    for (a, b, c) in [
        ([-2.7, -3.9, 1.1], [-0.5, -4.1, 2.2], [1.7, -3.5, 2.6]),
        ([-2.5, -4.1, 0.6], [-0.4, -4.35, 1.4], [1.9, -3.75, 1.65]),
        ([-2.5, -4.1, -0.1], [-0.4, -4.45, -0.3], [1.8, -3.8, -0.4]),
        ([-2.6, -3.9, -0.7], [-1.7, -4.1, -1.0], [-0.7, -4.2, -1.1]),
    ] {
        o.push(add(h.cone(a, b, rf * 1.15, rf * 1.05), 0.06));
        o.push(add(h.cone(b, c, rf * 1.05, rf * 0.95), 0.04));
    }
    o.extend(rope);
    o
}

/// One of his arms from shoulder to wrist, and the hair on it.
fn arm(cfg: &Cfg, o: &mut Vec<Op>, fur: &mut Vec<Op>, [sh, elbow, wrist]: [V3; 3], flow: &impl Fn(V3, V3) -> V3) {
    let limb = || vec![add(Cone(sh, elbow, 2.3, 1.75), 0.9), add(Cone(elbow, wrist, 1.75, 1.25), 0.5)];
    let f = Field::from_ops(&limb(), cfg.vox(0.14), 0.8);
    for (a, b) in [(sh, elbow), (elbow, wrist)] {
        fur.extend(pelt(cfg, &f, &[a.lerp(b, 0.1), a.lerp(b, 0.5), a.lerp(b, 0.85)], 1.4, (0.4, 1.7), 77, flow, |_| true));
    }
    o.extend(limb());
}

/// Bare face in a ruff of hair: brows up in the middle, eyes wide open and turned to the drop, teeth chattering.
fn yeti_face(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.4, 0.3], [3.0, 3.0, 3.1]), 0.6),
        add(h.ell([0.0, 0.9, 2.4], [1.9, 2.1, 1.9]), 0.8),
        add(h.ell([0.0, -2.0, -0.2], [2.35, 1.3, 2.6]), 0.2),
        add(h.ell([0.0, -2.8, -1.6], [1.8, 1.15, 1.25]), 0.35),
        add(h.ell([0.0, -3.5, -0.45], [0.75, 0.55, 0.5]), 0.12),
        // mouth pulled wide, the rows of teeth in it
        sub(h.ell([0.0, -3.9, -1.85], [1.35, 0.6, 0.6]), 0.05),
        add(h.cuboid([0.0, -3.35, -1.85], [1.2, 0.35, 0.6], 0.1), 0.04),
    ];
    let chatter: Vec<[f64; 3]> = (0..7).map(|i| [-1.2 + 0.4 * i as f64, -3.72, if i % 2 == 0 { -1.72 } else { -1.98 }]).collect();
    o.push(sub(h.tube(&chatter, &[cfg.pick(0.13, 0.2)]), 0.02));
    let tip = cfg.pick(0.3, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([1.0 * s, -2.75, 0.62], 0.85), 0.05));
        // pupil, to his right and down
        o.push(sub(h.sphere([1.0 * s - 0.2, -3.6, 0.5], cfg.pick(0.28, 0.34)), 0.02));
        o.push(add(h.cone([0.45 * s, -3.0, 2.05], [2.0 * s, -2.4, 1.3], 0.5, 0.42), 0.1));
        o.push(add(h.ell([2.95 * s, 0.1, 0.3], [0.6, 0.55, 0.95]), 0.12));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.32 * s, -4.0, -0.55], 0.17), 0.03));
        }
        // whiskers down the cheeks
        for (x, y, z) in [(2.1, -1.7, 0.2), (2.0, -2.0, -1.2)] {
            o.extend(lock(cfg, h, &[[x * s, y, z], [(x + 0.7) * s, y - 0.2, z - 1.1], [(x + 0.6) * s, y - 0.1, z - 2.4]], [0.0, 1.0, 0.0], 0.55, 3, (0.42, tip), 0.12));
        }
    }
    // beard, and hair combed back over the crown
    for x in [-1.2, 0.0, 1.2] {
        o.extend(lock(cfg, h, &[[x, -2.6, -2.6], [x, -3.0, -3.7], [0.85 * x, -2.7, -4.9]], [1.0, 0.0, 0.0], 0.6, 3, (0.42, tip), 0.15));
        o.extend(lock(cfg, h, &[[0.8 * x, -1.9, 2.8], [1.4 * x, -0.4, 3.6 - 0.4 * x.abs()], [1.9 * x, 1.6, 2.6]], [1.0, 0.0, 0.0], 0.55, 3, (0.42, tip), 0.2));
    }
    o
}

/// The pup's frame, on the crown of the yeti.
fn pup_place() -> Local {
    let h = yeti_head();
    Local::new(h.p(0.0, 0.7, 3.7), h.r * rot(-4.0, 0.0, 0.0), 0.85)
}

/// The marmot pup, arms in the air, squealing.
fn pup(cfg: &Cfg) -> Vec<Op> {
    let k = pup_place();
    let back = rot(-14.0, 0.0, 0.0);
    let mut o = marmot(cfg, &k, &k, 0.0, back);
    let h = marmot_head(&k, back);
    o.push(sub(h.ell([0.0, -1.35, -0.72], [0.36, 0.5, 0.3]), 0.04));
    for s in [-1.0, 1.0] {
        o.extend(marmot_arm(cfg, &k, s, [1.75 * s, -0.5, 4.2], [2.1 * s, -0.6, 6.0]));
    }
    o
}

/// The conductor's frame, upright: on the mail sack in the basket, facing the yeti. Far enough from the hook for the ring
/// of the basket to slide off it.
fn conductor_place(cfg: &Cfg) -> Local {
    Local::new(v(BX + cfg.pick(2.6, 3.1), BY, BZT - 3.3), rot(0.0, 0.0, 78.0), 1.3)
}

/// The marmot in the basket: belly on the rim, one paw outside on the wicker, the other one beckoning.
fn conductor(cfg: &Cfg) -> Vec<Op> {
    let g = conductor_place(cfg);
    let k = Local::new(g.c, g.r * rot(25.0, 0.0, 0.0), g.s);
    let up = rot(-32.0, 0.0, 0.0);
    let mut o = marmot(cfg, &g, &k, 0.0, up);
    o.push(add(Local::new(g.c, M3::ID, 1.0).ell([-0.8, 0.0, -1.3], [3.3, 3.2, 1.9]), 0.1));
    let h = marmot_head(&k, up);
    // peaked cap
    o.push(add(h.disc([0.0, 0.1, 0.6], [0.0, 0.15, 1.5], 0.95, 1.15, 0.12), 0.03));
    o.push(add(h.ell([0.0, -1.0, 0.86], [0.85, 0.62, cfg.pick(0.26, 0.4)]), 0.05));
    o.push(add(h.sphere([0.0, -0.98, 1.2], cfg.pick(0.26, 0.4)), 0.03));
    o.extend(marmot_arm(cfg, &k, 1.0, [1.75, -0.9, 2.6], [1.4, -1.9, 1.9]));
    o.extend(marmot_arm(cfg, &k, -1.0, [-1.8, -1.2, 3.8], [-1.75, -1.7, 5.4]));
    o
}

/// The yeti's luggage, on the flagstones behind him.
fn carpetbag(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(20.6, -6.2, ZP), rot(0.0, 0.0, 24.0), 1.0);
    let r = cfg.pick(0.4, 0.52);
    let mut o = vec![
        add(k.cuboid([0.0, 0.0, 1.5], [2.7, 1.35, 1.7], 0.6), 0.0),
        add(k.cone([-2.1, 0.0, 3.2], [2.1, 0.0, 3.2], 0.62, 0.62), 0.3),
        add(k.sphere([0.0, -0.6, 3.3], 0.5), 0.05),
        add(k.tube(&[[-1.1, 0.0, 3.4], [-0.8, 0.0, 4.9], [0.8, 0.0, 4.9], [1.1, 0.0, 3.4]], &[r]), 0.08),
    ];
    for x in [-1.6, 1.6] {
        o.push(add(k.cuboid([x, 0.0, 1.45], [0.4, 1.6, 1.8], 0.15), 0.04));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    /// The yeti sits on the crate with both feet on the flagstones, holds the bollard and carries the pup.
    #[test]
    fn he_holds_on() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [yeti, pup, bag] = [yeti(cfg), pup(cfg), carpetbag(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("yeti", &yeti), ("pup", &pup), ("bag", &bag)] {
                assert!(whole(m), "{name} {:?}, fdm {fdm}", bounds(m));
                let e = bounds(m);
                assert!(e[3] < 25.4 && e[1] > -25.4 && e[4] < -3.0, "{name} leaves its place {e:?}, fdm {fdm}");
            }
            let flags = bx(-23.0, 23.0, -23.0, -0.9, FLOOR - 0.3, ZP);
            for s in [-1.0, 1.0] {
                let c = yeti_place().p(2.1 * s, -6.3, 0.0);
                assert!((&(&yeti ^ &flags) ^ &cyl(c[0], c[1], 0.0, 2.2, 5.0, 24)).volume() > 0.05, "foot {s}, fdm {fdm}");
            }
            assert!(bounds(&yeti)[2] > FLOOR, "feet through the flagstones, fdm {fdm}");
            let post = cyl(BOLLARD[0], BOLLARD[1], ZP + 2.6, 1.6, 2.2, 24);
            assert!((&yeti ^ &post).volume() > 0.3, "he has let go, fdm {fdm}");
            assert!((&yeti ^ &pup).volume() > 0.3, "the pup floats, fdm {fdm}");
            assert!((&pup ^ &yeti).volume() < 0.4 * pup.volume(), "the pup sinks in, fdm {fdm}");
            assert!((&bag ^ &yeti).is_empty() && !(&bag ^ &flags).is_empty(), "bag, fdm {fdm}");
            let scene = union(&[flags, props(cfg), yeti, pup, bag]);
            assert!(whole(&scene), "scene, fdm {fdm}");
        }
    }

    /// He peeks: nothing lies in front of his left eye.
    #[test]
    fn he_peeks() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let m = sculpted(cfg, &yeti(cfg));
            let h = yeti_head();
            let view = rod(h.p(1.0, -3.9, 0.62), h.p(1.0, -12.0, 0.62), 0.2, 12);
            assert!((&m ^ &view).is_empty(), "fdm {fdm}");
        }
    }

    /// The conductor is part of the basket and clear of the hook while the ring slides off it.
    #[test]
    fn the_basket_comes_off() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (conductor, wicker) = (sculpted(cfg, &conductor(cfg)), basket(cfg));
            assert!(whole(&conductor), "conductor {:?}, fdm {fdm}", bounds(&conductor));
            assert!(whole(&(&conductor + &wicker)), "basket, fdm {fdm}");
            assert!(bounds(&conductor)[2] > BZT - 7.0, "through the bottom, fdm {fdm}");
            let fixed = union(&[rope_and_hook(cfg), gantry(cfg), sculpted(cfg, &yeti(cfg))]);
            for i in 0..5 {
                let d = cfg.pick(1.5, 1.7) * i as f64 / 4.0;
                assert!((&conductor.translate(-d, 0.0, 0.0) ^ &fixed).is_empty(), "caught after {d}, fdm {fdm}");
            }
        }
    }
}
