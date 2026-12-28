use crate::geom::v;
use crate::kits::arctic_village::{icicle, snow_cap};
use crate::kits::desert::xprism;
use crate::kits::village::{arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, minmax, revolve, rod, section, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::CrossSection;

pub const G: f64 = 25.4;
pub const H: f64 = G / 2.0;
/// wall thickness
pub const TW: f64 = 2.4;
/// wall log radius and course pitch
pub const LP: f64 = 2.5;
/// wall log radius and course pitch
pub const LR: f64 = 1.3;
/// log ends run this far past the corners
pub const LX: f64 = 1.4;
/// wall half-depth (14 mm wall)
pub const WY: f64 = 7.0;
/// wall face top = start of the 45-degree corbel
pub const ZW: f64 = SNOW + 34.0;
/// walkway half-depth
pub const DY: f64 = H - 0.1;
/// corbel top
pub const ZC: f64 = ZW + (DY - WY);
/// walkway top
pub const ZD: f64 = ZC + 1.6;
/// parapet thickness and height
pub const PH: f64 = 7.0;
/// parapet thickness and height
pub const PT: f64 = 2.4;
/// crenel pitch (crenels centred on multiples of CP)
pub const CP: f64 = 12.7;
/// passage width and clear height (under the lintel)
pub const AW: f64 = 18.0;
/// passage width and clear height (under the lintel)
pub const AZ: f64 = SNOW + 30.0;
/// passage head springing (45-degree corbelled head above)
pub const CH: f64 = SNOW + 30.0;

/// Elongated snow drift (flattened half-ellipsoid) lying at z, long axis at yaw degrees.
pub fn drift(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, b: f64, h: f64, yaw: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(24)).scale(a, b, h).rotate(0.0, 0.0, yaw).translate(x, y, z);
    &e ^ &bx(x - a - b - 1.0, x + a + b + 1.0, y - a - b - 1.0, y + a + b + 1.0, z - 0.1, z + h + 1.0)
}

/// Horizontal round-log courses along X on the wall face at y_face (sgn = outward direction): log
/// axes 0.4 mm inside the face, so each log stands LR - 0.4 proud.
pub fn logs_x(cfg: &Cfg, x0: f64, x1: f64, y_face: f64, sgn: f64, z0: f64, z1: f64, offset: f64) -> Manifold {
    let (mut parts, mut z) = (Vec::new(), z0 + LR + offset);
    while z + LR <= z1 + 0.01 {
        parts.push(cyl_x(y_face - sgn * 0.4, z, LR, x0, x1, cfg.seg(20)));
        z += LP;
    }
    union(&parts)
}

pub fn logs_y(cfg: &Cfg, y0: f64, y1: f64, x_face: f64, sgn: f64, z0: f64, z1: f64, offset: f64) -> Manifold {
    let (mut parts, mut z) = (Vec::new(), z0 + LR + offset);
    while z + LR <= z1 + 0.01 {
        parts.push(cyl_y(x_face - sgn * 0.4, z, LR, y0, y1, cfg.seg(20)));
        z += LP;
    }
    union(&parts)
}

/// Resin only: shallow horizontal grooves on inner wall faces suggesting the log courses.
/// cuts_faces: list of (axis, coord, sgn, a0, a1) with axis 'x' (face normal along Y) or 'y'.
pub fn inner_log_lines(cfg: &Cfg, cuts_faces: &[(&'static str, f64, i64, f64, f64)], z0: f64, z1: f64) -> Vec<Manifold> {
    if cfg.fdm {
        return Vec::new();
    }
    let mut cuts = Vec::new();
    for z in arange(z0 + LP, z1 - 1.0, LP) {
        for (axis, c, sgn, a0, a1) in cuts_faces.iter().copied() {
            if axis == "x" {
                cuts.push(bx(a0, a1, c.min(c - sgn as f64 * 0.3), c.max(c - sgn as f64 * 0.3), z - 0.17, z + 0.17));
            } else {
                cuts.push(bx(c.min(c - sgn as f64 * 0.3), c.max(c - sgn as f64 * 0.3), a0, a1, z - 0.17, z + 0.17));
            }
        }
    }
    cuts
}

/// Low plank gable roof (ridge along X) with a flat underside at zt, eave thickness e and the given
/// rise, under a snow layer with rounded eave and verge edges and drift lumps; the ridge-pole ends
/// stand 0.7 mm out of both gables. cuts: locating grooves etc. cut from the roof slab first.
pub fn snow_roof(
    cfg: &Cfg,
    rx: f64,
    ry: f64,
    zt: f64,
    rise: f64,
    rng: &mut Rng,
    e: f64,
    cuts: &[Manifold],
    extra: &[Manifold],
) -> Manifold {
    let top = |y: f64| zt + e + rise * (1.0 - y.abs() / ry);
    let cs = section(&[[-ry, zt], [ry, zt], [ry, zt + e], [0.0, zt + e + rise], [-ry, zt + e]]);
    let roof = xprism(&cs, -rx, rx);
    let mut gr = cuts.to_vec();
    if !cfg.fdm {
        // plank ends on the eave fascias
        for x in arange(-rx + 2.4, rx - 0.5, 2.4) {
            for yf in [-ry, ry] {
                gr.push(bx(x - 0.17, x + 0.17, yf - 0.3, yf + 0.3, zt - 0.1, zt + e + 0.6));
            }
        }
        // gable-end boards
        for xf in [-rx, rx] {
            for y in arange(-ry + 2.4, ry - 0.5, 2.4) {
                gr.push(bx(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, zt - 0.1, zt + e + rise + 1.0));
            }
        }
    }
    let roof = diff(&roof, &gr);
    let s = cfg.fdm_min(0.9, 1.1);
    let (sy, sx) = (ry - 1.4, rx - 1.2);
    let zs = top(sy);
    let snow =
        xprism(&section(&[[-sy, zs - 0.4], [sy, zs - 0.4], [sy, zs + s], [0.0, zt + e + rise + s], [-sy, zs + s]]), -sx, sx);
    let mut parts = vec![roof, snow];
    let rr = s * 0.75;
    // rounded snow edge along both eaves
    for yo in [-sy, sy] {
        parts.push(rod(v(-sx, yo, zs + s - rr), v(sx, yo, zs + s - rr), rr, cfg.seg(20)));
    }
    // and down both verges
    for xo in [-sx, sx] {
        for yo in [-sy, sy] {
            parts.push(rod(v(xo, yo, zs + s - rr), v(xo, 0.0, zt + e + rise + s - rr), rr, cfg.seg(20)));
        }
        parts.push(sphere(rr, cfg.seg(20)).translate(xo, 0.0, zt + e + rise + s - rr));
    }
    parts.push(rod(
        v(-rx - 0.7, 0.0, zt + e + rise - 0.6),
        v(rx + 0.7, 0.0, zt + e + rise - 0.6),
        cfg.pick(0.9, 1.0),
        cfg.seg(24),
    ));
    let beta = rise.atan2(ry).to_degrees();
    let n = ((2.0 * sx / 4.5) as i64).max(4);
    // drift lumps on both slopes
    for i in 0..n {
        let x = -sx + 2.5 + (2.0 * sx - 5.0) * (i as f64 + rng.uniform(0.2, 0.8)) / n as f64;
        let yo = (if i % 2 != 0 { 1 } else { -1 }) as f64 * rng.uniform(1.5, sy - 2.2);
        let (a, b) = (rng.uniform(1.8, 2.8), rng.uniform(1.1, 1.4));
        let tilt = if yo > 0.0 { beta } else { -beta };
        parts.push(sphere(1.0, cfg.seg(32)).scale(a, b, 0.6).rotate(tilt, 0.0, 0.0).translate(x, yo, top(yo) + s - 0.2));
    }
    union(&[parts, extra.to_vec()].concat())
}

/// Solid wall body: 14 mm faces up to ZW, 45-degree corbels out to DY, slab to ZD.
pub fn wall_section(x0: f64, x1: f64) -> Manifold {
    let cs = section(&[[-WY, SNOW - 0.4], [WY, SNOW - 0.4], [WY, ZW], [DY, ZC], [DY, ZD], [-DY, ZD], [-DY, ZC], [-WY, ZW]]);
    xprism(&cs, x0, x1)
}

/// Ice-block course grooves on both wall faces (and course lines on the corbels): courses 4 mm,
/// head joints every 6.35 mm, staggered half a block on alternate courses (resin only), on a
/// pattern fixed to x = 0 so segments line up. Returns (cuts, proud glassy block faces).
pub fn block_cuts(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, gap: &[[f64; 2]]) -> (Vec<Manifold>, Vec<Manifold>) {
    let gw = cfg.pick(0.4, 0.7);
    let dep = cfg.pick(0.3, 0.45);
    let mut cuts = Vec::new();
    let mut glass = Vec::new();
    let zs = arange(SNOW + 4.0, ZW - 0.5, 4.0);
    for sgn in [-1.0, 1.0] {
        let yf = sgn * WY;
        let yy = [yf.min(yf - sgn * dep), yf.max(yf - sgn * dep)];
        for z in zs.iter().copied() {
            cuts.push(bx(x0 - 1.0, x1 + 1.0, yy[0], yy[1], z - gw / 2.0, z + gw / 2.0));
        }
        let zc = [vec![SNOW], zs.clone(), vec![ZW]].concat();
        for k in 0..zc.len() as i64 - 1 {
            let off = 3.175 * (k % 2) as f64;
            let xs = arange((((x0 - off) / 6.35).floor() as i64) as f64 * 6.35 + off, x1 + 0.01, 6.35);
            for x in xs.iter().copied() {
                if x0 + 0.3 < x && x < x1 - 0.3 && !gap.iter().copied().any(|[a, b]| a - 0.5 < x && x < b + 0.5) {
                    cuts.push(bx(x - gw / 2.0, x + gw / 2.0, yy[0], yy[1], zc[k as usize] + 0.1, zc[(k + 1) as usize] - 0.1));
                }
            }
            // glassy proud faces on a few blocks
            for x in xs.iter().copied() {
                let (xa, xb) = (x + 0.5, x + 6.35 - 0.5);
                if xb > x1 - 0.3 || xa < x0 + 0.3 || gap.iter().copied().any(|[a, b]| xa < b + 0.5 && xb > a - 0.5) {
                    continue;
                }
                if rng.unit() < 0.18 && !(cfg.fdm && k % 2 != 0) {
                    let (za, zb) = (zc[k as usize] + 0.5, zc[(k + 1) as usize] - 0.5);
                    if zb - za > 1.5 {
                        glass.push(bx(xa, xb, yf.min(yf + sgn * 0.25), yf.max(yf + sgn * 0.25), za, zb));
                    }
                }
            }
        }
    }
    // course lines on the corbel slopes
    if !cfg.fdm {
        for sgn in [-1.0, 1.0] {
            for f in [0.35, 0.7] {
                let y = sgn * (WY + f * (DY - WY));
                let z = ZW + f * (DY - WY);
                cuts.push(rod(v(x0 - 1.0, y, z), v(x1 + 1.0, y, z), gw * 0.6, cfg.seg(8)));
            }
        }
    }
    (cuts, glass)
}

/// Plank walkway (planks across the wall, seams every 2.54 mm from x = 0) and the crenellated
/// ice-block parapet on the outer side, merlons centered on CP/2 + k CP.
pub fn walkway(cfg: &Cfg, x0: f64, x1: f64) -> Manifold {
    let mut parts = Vec::new();
    let mut deck = bx(x0, x1, -DY + PT - 0.1, DY, ZD - 0.4, ZD + 0.4);
    if !cfg.fdm {
        let mut cuts = {
            let mut list = Vec::new();
            for x in arange(((x0 / 2.54).ceil() as i64) as f64 * 2.54, x1, 2.54) {
                if x0 + 0.4 < x && x < x1 - 0.4 {
                    list.push(bx(x - 0.17, x + 0.17, -DY + PT - 0.2, DY + 0.1, ZD - 0.05, ZD + 1.0));
                }
            }
            list
        };
        // plank butt lines
        cuts.extend([-1.5, 6.0].into_iter().map(|y| bx(x0 - 1.0, x1 + 1.0, y - 0.17, y + 0.17, ZD - 0.05, ZD + 1.0)));
        deck = diff(&deck, &cuts);
    }
    parts.push(deck);
    let zp = ZD + PH;
    let par = bx(x0, x1, -DY, -DY + PT, ZD - 0.4, zp);
    let cw = 5.0;
    let mut cren = ((x0 / CP).floor() as i64 - 1..(x1 / CP).ceil() as i64 + 2)
        .map(|k| bx(k as f64 * CP - cw / 2.0, k as f64 * CP + cw / 2.0, -DY - 1.0, -DY + PT + 1.0, zp - 3.0, zp + 1.0))
        .collect::<Vec<_>>();
    let gw = cfg.pick(0.4, 0.7);
    // block joints on the parapet faces
    if !cfg.fdm {
        for [yf, sg] in [[-DY, -1.0], [-DY + PT, 1.0]] {
            let yy = [yf.min(yf - sg * 0.3), yf.max(yf - sg * 0.3)];
            cren.push(bx(x0 - 1.0, x1 + 1.0, yy[0], yy[1], ZD + 2.0 - gw / 2.0, ZD + 2.0 + gw / 2.0));
            for k in (x0 / CP).floor() as i64 - 1..(x1 / CP).ceil() as i64 + 2 {
                let xm = k as f64 * CP + CP / 2.0;
                cren.push(bx(xm - gw / 2.0, xm + gw / 2.0, yy[0], yy[1], ZD + 2.0, zp - 0.4));
            }
        }
    }
    parts.push(diff(&par, &cren));
    // snow caps on the merlons
    for k in (x0 / CP).floor() as i64 - 1..(x1 / CP).ceil() as i64 + 2 {
        let xm = k as f64 * CP + CP / 2.0;
        if x0 + 1.5 < xm && xm < x1 - 1.5 {
            parts.push(
                &snow_cap(cfg, xm, -DY + PT / 2.0, zp - 0.1, (CP - cw) / 2.0 - 0.6, PT / 2.0 + 0.2, cfg.pick(0.7, 0.9))
                    ^ &bx(x0, x1, -DY - 0.3, -DY + PT + 0.3, zp - 1.0, zp + 3.0),
            );
        }
    }
    union(&parts)
}

pub fn wall_drifts(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, gap: &[[f64; 2]]) -> Vec<Manifold> {
    let mut parts = Vec::new();
    for sgn in [-1.0, 1.0] {
        let mut x = x0 + 4.0;
        while x < x1 - 4.0 {
            let a = rng.uniform(3.0, 5.0);
            let xc = x + a;
            if xc + a < x1 - 0.6 && !gap.iter().copied().any(|[g0, g1]| xc + a > g0 - 1.0 && xc - a < g1 + 1.0) {
                parts.push(
                    &drift(cfg, xc, sgn * (WY + 0.6), SNOW - 0.1, a, rng.uniform(1.6, 2.4), rng.uniform(1.2, 2.2), 0.0)
                        ^ &bx(x0, x1, -H + 0.3, H - 0.3, 0.0, 20.0),
                );
            }
            x += 2.0 * a + rng.uniform(2.0, 6.0);
        }
    }
    parts
}

/// Plank gate leaf standing open against the inner (+Y) face, hinged at the passage jamb.
pub fn gate_leaf(cfg: &Cfg, sx: f64) -> Manifold {
    let lt = cfg.pick(1.2, 1.4);
    let [xa, xb] = minmax(sx * AW / 2.0, sx * (AW / 2.0 + 9.6));
    let (z0, z1) = (SNOW - 0.2, AZ - 0.6);
    let leaf = bx(xa, xb, WY - 0.05, WY + lt, z0, z1);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        cuts = arange(xa + 2.4, xb - 0.5, 2.4)
            .into_iter()
            .map(|x| bx(x - 0.17, x + 0.17, WY + lt - 0.3, WY + lt + 0.1, z0 + 0.4, z1 - 0.4))
            .collect::<Vec<_>>();
    }
    let leaf = diff(&leaf, &cuts);
    let bw = cfg.fdm_min(1.4, 1.4);
    let bp = cfg.pick(0.6, 0.9);
    let mut parts = vec![leaf];
    // battens with iron straps
    for z in [z0 + 4.0, (z0 + z1) / 2.0, z1 - 5.0] {
        parts.push(bx(xa + 0.4, xb - 0.4, WY + lt - 0.05, WY + lt + bp, z, z + bw));
    }
    // ring handle
    let br = cfg.pick(0.55, 0.65);
    let ring = revolve(&CrossSection::circle(br, cfg.seg(12) as i32).translate(1.2, 0.0), cfg.seg(24));
    let ring = ring.rotate(90.0, 0.0, 0.0).translate((xa + xb) / 2.0 + sx * 2.5, WY + lt + bp + br - 0.1, (z0 + z1) / 2.0 - 1.4);
    parts.push(ring);
    union(&parts)
}

/// Timber jambs and lintel on the outer face of the passage.
pub fn gate_frame(cfg: &Cfg) -> Manifold {
    let jw = 1.6;
    let jd = cfg.pick(1.0, 1.2);
    let (y0, y1) = (-WY - jd, -WY + 0.3);
    let mut parts = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            bx(
                sx * AW / 2.0 - (if sx < 0.0 { jw } else { 0.0 }),
                sx * AW / 2.0 + (if sx > 0.0 { jw } else { 0.0 }),
                y0,
                y1,
                SNOW - 0.3,
                AZ + 1.6,
            )
        })
        .collect::<Vec<_>>();
    parts.push(bx(-AW / 2.0 - jw, AW / 2.0 + jw, y0, y1, AZ, AZ + 1.6));
    union(&parts)
}

/// Passage through the whole wall: vertical jambs to CH, then a 45-degree corbelled head to a
/// 6 mm flat top.
pub fn passage_cut() -> Manifold {
    let hw = AW / 2.0;
    let ht = 3.0;
    let cs = section(&[[-hw, SNOW - 1.0], [hw, SNOW - 1.0], [hw, CH], [ht, CH + hw - ht], [-ht, CH + hw - ht], [-hw, CH]]);
    // (x, z) section along Y
    let m = Manifold::extrude(&cs, 2.0 * H + 2.0).translate(0.0, 0.0, -H - 1.0);
    m.rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 0.0)
}

/// Stone lamp post flanking the gate: a squared post on a plinth carrying a shallow oil-lamp bowl with
/// a low flame and a snow cap on its rim.
pub fn lamp_post(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let parts = vec![
        bx(x - 1.8, x + 1.8, y - 1.8, y + 1.8, SNOW - 0.3, SNOW + 1.4),
        bx(x - 1.1, x + 1.1, y - 1.1, y + 1.1, SNOW + 1.3, SNOW + 11.0),
    ];
    let zb = SNOW + 10.9;
    let w = cfg.pick(0.8, 1.1);
    let bowl = &cone(x, y, zb, 1.4, 2.2, 1.4, 24) - &cone(x, y, zb + 0.7, 2.2 - w, 2.2 - w, 2.0, 24);
    let flame =
        hull(&[sphere(0.9, 12).translate(x, y, zb + 1.5), sphere(cfg.pick(0.25, 0.5), 8).translate(x + 0.2, y, zb + 3.4)]);
    let oil = cyl(x, y, zb + 0.65, 2.2 - w + 0.05, 0.5, 24);
    union(&[parts, vec![bowl, flame, oil]].concat())
}

/// Spear rack against the inner (+Y) wall face: two uprights, two cross rails and four bone-tipped
/// spears leaning in it.
pub fn spear_rack(cfg: &Cfg, x: f64, y_wall: f64) -> Manifold {
    let yr = y_wall + 1.4;
    let mut parts = Vec::new();
    for dx in [-3.0, 3.0] {
        parts.push(bx(x + dx - 0.6, x + dx + 0.6, y_wall - 0.2, yr + 0.6, SNOW - 0.3, SNOW + 10.0));
    }
    for z in [SNOW + 3.0, SNOW + 9.0] {
        parts.push(bx(x - 3.6, x + 3.6, yr - 0.4, yr + 0.6, z - 0.5, z + 0.5));
    }
    for (k, dx) in [-2.2, -0.8, 0.8, 2.2].into_iter().enumerate() {
        let foot = v(x + dx, yr + 0.9, SNOW - 0.1);
        let top = v(x + dx * 0.9, yr, SNOW + 17.0 - 0.6 * k as f64);
        parts.push(rod(foot, top, cfg.r_haft(0.45), 10));
        parts.push(hull(&[
            at(&sphere(0.5, 10), top),
            sphere(cfg.pick(0.2, 0.4), 8).translate(top[0], top[1] - 0.1, top[2] + 2.0),
        ]));
    }
    union(&parts)
}

pub fn ice_wall(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, gate: bool) -> Manifold {
    let gap = if gate { vec![[-AW / 2.0 - 1.6, AW / 2.0 + 1.6]] } else { Vec::new() };
    let keep = union(
        &[
            vec![bx(x0 - 1.0, x1 + 1.0, -WY - 0.5, WY + 0.5, 0.0, 60.0)],
            if gate { vec![bx(-AW / 2.0 - 12.0, AW / 2.0 + 12.0, -H - 1.0, H + 1.0, 0.0, 60.0)] } else { Vec::new() },
        ]
        .concat(),
    );
    let mut plate = snow_plate(cfg, (x1 - x0) / 2.0 + 0.15, rng, &keep, 2, 1, Some(H));
    let (cuts, mut glass) = block_cuts(cfg, x0, x1, rng, &gap);
    let mut body = wall_section(x0, x1);
    let mut parts = Vec::new();
    if gate {
        let pc = passage_cut();
        // sled ruts through the passage
        if !cfg.fdm {
            plate = diff(
                &plate,
                &[-1.0, 1.0]
                    .into_iter()
                    .map(|sx| bx(sx * 3.2 - 0.45, sx * 3.2 + 0.45, -H - 1.0, H + 1.0, SNOW - 0.3, SNOW + 1.0))
                    .collect::<Vec<_>>(),
            );
        }
        body = diff(&body, &[cuts.clone(), vec![pc.clone()]].concat());
        glass = glass.iter().map(|g| g - &pc).collect::<Vec<_>>();
        parts.extend([gate_frame(cfg), gate_leaf(cfg, -1.0), gate_leaf(cfg, 1.0)]);
        // detail pass: lamp posts flanking the gate, a spear rack inside, icicles under the outer corbel
        parts.extend([-1.0, 1.0].into_iter().map(|sx| lamp_post(cfg, sx * (AW / 2.0 + 4.6), -WY - 3.0)));
        parts.extend([spear_rack(cfg, 27.0, WY)]);
        if !cfg.fdm {
            let mut r5 = Rng::new(2045);
            for x in arange(x0 + 3.0, x1 - 2.0, 3.1) {
                if x.abs() < AW / 2.0 + 1.0 {
                    continue;
                }
                let yy = -WY - r5.uniform(1.0, 2.6);
                parts.push(icicle(cfg, x, yy, ZW + (-yy - WY) + 0.3, r5.uniform(1.6, 3.4)));
            }
        }
    } else {
        body = diff(&body, &cuts);
    }
    parts.extend([plate, body]);
    parts.extend(glass);
    parts.extend([walkway(cfg, x0, x1)]);
    parts.extend(wall_drifts(cfg, x0, x1, rng, &gap));
    &union(&parts) ^ &bx(x0, x1, -H, H, 0.0, 200.0)
}
