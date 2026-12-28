//! Weaver's cottage, 2x2. Half-timber walls on a fieldstone plinth, a door in the front wall right of a
//! wide mullioned workshop window (stone sill with drip chamfer, timber lintel, transom) that shows a floor
//! loom behind it; a cloth-bolt rack on the west wall and a worktable at the back. Outside by the door: three
//! wool bales and a spinning wheel with stool. Two pieces: cottage and a removable 50-degree shingle roof.
use crate::geom::v;
use crate::kits::rustic_village::{earth, ell};
use crate::kits::village::{FLOOR, Opening, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, rod, sphere, union};
use crate::kits::village_walls::{door_leaf, floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// body shifted back so the yard lies in front of it
const BODY_DY: f64 = 6.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 160;
    let mut rng = Rng::new(seed as u64);
    let (w, d, hw) = (42.0, 30.0, 34.0);
    let faces = vec![
        ("front", vec![Opening { kind: "door", u: 13.5, z0: FLOOR, w: 11.0, h: 31.0, ..Default::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 14.0, w: 7.0, h: 9.0, shutters: true, ..Default::default() }]),
        ("back", vec![Opening { kind: "window", u: -8.0, z0: 14.0, w: 7.0, h: 9.0, shutters: false, ..Default::default() }]),
    ];
    let body = &walls(cfg, w, d, hw, &faces, "timber", &mut rng, 5.0, 0.0, 2.4, 2.0) - &floorboards(w, d, FLOOR, 2.4, 3.0);
    let body = body.translate(0.0, BODY_DY, 0.0);
    // wide mullioned workshop window in the front wall
    let body = &body - &bx(-17.0, 5.0, -10.0, -6.0, 12.0, 24.0);
    let mw = cfg.fdm_min(0.9, 1.1);
    let sill = bx(-18.0, 6.0, -10.0, -8.3, 10.8, 12.0);
    let sill = &sill + &hull(&[bx(-18.0, 6.0, -10.0, -8.3, 10.8, 11.0), bx(-18.0, 6.0, -8.5, -8.3, 10.0, 10.01)]);
    let lintel = bx(-18.0, 6.0, -9.1, -8.3, 24.0, 25.6);
    let mut bars =
        [-12.6, -8.2, -3.8, 0.6].into_iter().map(|x| bx(x - mw / 2.0, x + mw / 2.0, -7.9, -6.7, 11.8, 24.2)).collect::<Vec<_>>();
    bars.push(bx(-17.2, 5.2, -7.9, -6.7, 20.0, 20.0 + mw));
    let window = union(
        &[
            vec![sill, lintel],
            bars,
            vec![door_leaf(cfg, 7.9, 19.1, FLOOR - 0.05, FLOOR + 31.0).translate(0.0, -BODY_DY + BODY_DY - 8.5 + 1.2, 0.0)],
        ]
        .concat(),
    );
    // base slab with the packed-earth yard
    let bales_hole = [16.0, 23.0, -22.5, -13.0];
    let wheel_hole = [2.5, 12.5, -23.5, -14.0];
    let tub_holes = vec![[-9.8, -2.2, -20.8, -13.2], [-15.0, -9.6, -23.0, -17.6], [-23.4, -20.6, -23.4, -11.5]];
    let base = bx(-24.4, 24.4, -24.4, 24.4, 0.0, FLOOR);
    let (cuts, adds) =
        earth(cfg, -23.4, 23.4, -23.4, -11.5, FLOOR, &mut rng, &[vec![bales_hole, wheel_hole], tub_holes].concat());
    let mut parts =
        [vec![diff(&base, &cuts)], adds, vec![body, window, loom(cfg), cloth_rack(cfg), worktable(cfg), wheel(cfg)]].concat();
    // detail pass: yarn swift and hank rail inside, dye tubs and a drying line on the yard
    parts.extend([
        swift(cfg),
        hank_rail(cfg),
        dye_tub(cfg, -6.0, -17.0, 3.4, 5.0, true),
        dye_tub(cfg, -12.3, -20.3, 2.4, 3.6, false),
        drying_line(cfg),
    ]);
    // wool bales: two side by side, the third across both on top
    let ba = bale(cfg, 16.0, 23.0, -22.5, -17.5, FLOOR - 0.1, FLOOR + 4.4, "x", &mut rng);
    let bb = bale(cfg, 16.3, 22.8, -17.6, -13.1, FLOOR - 0.1, FLOOR + 3.9, "x", &mut rng);
    let bc = bale(cfg, 17.5, 22.0, -20.3, -14.3, FLOOR + 4.3, FLOOR + 8.3, "y", &mut rng);
    parts.extend([ba, bb, bc]);
    let cottage = union(&parts);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        50.0,
        "shingle",
        2.6,
        2.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    let mut pieces = vec![("cottage", cottage), ("roof", roof.translate(0.0, BODY_DY, 0.0))];
    make_room(&mut pieces, "cottage", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Rounded box: hull of eight small spheres at the corners (a bale).
fn rbox(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, r: f64) -> Manifold {
    let sp = sphere(r, cfg.seg(16));
    hull(&{
        let mut list = Vec::new();
        for x in [x0 + r, x1 - r] {
            for y in [y0 + r, y1 - r] {
                for z in [z0 + r, z1 - r] {
                    list.push(sp.translate(x, y, z));
                }
            }
        }
        list
    })
}

/// Wool bale with two cord bands round its short axis (bands stand 0.3 mm proud) and, in resin,
/// random tufts poking out of the top face. axis: 'x' or 'y' = the long direction.
fn bale(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, axis: &'static str, rng: &mut Rng) -> Manifold {
    let b = rbox(cfg, x0, x1, y0, y1, z0, z1, 1.0);
    let bw = cfg.fdm_min(0.7, 1.0);
    let mut parts = vec![b];
    let l = if axis == "x" { x1 - x0 } else { y1 - y0 };
    for f in [0.25, 0.75] {
        let c = f * l - bw / 2.0;
        if axis == "x" {
            parts.push(bx(x0 + c, x0 + c + bw, y0 - 0.3, y1 + 0.3, z0 + 0.4, z1 + 0.3));
        } else {
            parts.push(bx(x0 - 0.3, x1 + 0.3, y0 + c, y0 + c + bw, z0 + 0.4, z1 + 0.3));
        }
    }
    if !cfg.fdm {
        for _ in 0..5 {
            parts.push(ell(cfg, rng.uniform(x0 + 1.5, x1 - 1.5), rng.uniform(y0 + 1.5, y1 - 1.5), z1 - 0.1, 0.5, 0.5, 0.45, 12));
        }
    }
    union(&parts)
}

/// Floor loom in world coordinates (frame x -16..2, y -4..6): four posts with side rails, breast
/// beam, warp beam, cloth beam with wound cloth, the warp sheet with its woven part, heddle harness,
/// reed in its swinging beater, two treadles and a shuttle on the cloth.
fn loom(cfg: &Cfg) -> Manifold {
    let f = FLOOR;
    let rh = cfg.r_haft(0.45);
    let mut parts = Vec::new();
    for x in [-16.0, 2.0] {
        for y in [-4.0, 6.0] {
            parts.push(bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, f - 0.1, f + 17.0));
        }
        for z in [1.0, 16.0] {
            parts.push(bx(x - 0.6, x + 0.6, -4.0, 6.0, f + z - 0.6, f + z + 0.6));
        }
    }
    // top ties so the frame is a box
    for y in [-4.0, 6.0] {
        parts.push(bx(-16.0, 2.0, y - 0.6, y + 0.6, f + 16.0 - 0.6, f + 16.0 + 0.6));
    }
    // breast beam
    parts.push(bx(-16.0, 2.0, -4.7, -3.3, f + 8.0, f + 9.4));
    let mut warp = cyl_x(6.0, f + 10.0, 1.2, -16.0, 2.0, cfg.seg(48));
    // wound warp bands
    if !cfg.fdm {
        for xb in [-12.0, -7.0, -2.0] {
            warp = &warp
                + &(&cyl_x(6.0, f + 10.0, 1.35, xb, xb + 0.6, cfg.seg(48))
                    - &cyl_x(6.0, f + 10.0, 1.0, xb - 1.0, xb + 2.0, cfg.seg(48)));
        }
    }
    parts.push(warp);
    // cloth beam
    parts.push(cyl_x(-3.6, f + 5.0, 1.4, -16.0, 2.0, cfg.seg(48)));
    // wound cloth
    parts.push(cyl_x(-3.6, f + 5.0, 1.9, -14.0, 0.0, cfg.seg(48)));
    // warp sheet from the breast beam to the warp beam
    let t = cfg.fdm_min(0.8, 1.1);
    let (za, zb) = (f + 9.4, f + 10.4);
    let mut sheet = hull(&[bx(-14.0, 0.0, -3.6, -3.0, za - t, za), bx(-14.0, 0.0, 4.4, 5.0, zb - t, zb)]);
    let zt = |y: f64| za + (zb - za) * (y + 3.3) / 8.3;
    if !cfg.fdm {
        let mut cuts = Vec::new();
        // warp threads along Y on the open part
        for x in arange(-13.0, -0.5, 1.0) {
            cuts.push(hull(&[
                bx(x - 0.15, x + 0.15, -0.3, -0.29, zt(-0.3) - 0.3, zt(-0.3) + 1.0),
                bx(x - 0.15, x + 0.15, 4.8, 4.81, zt(4.8) - 0.3, zt(4.8) + 1.0),
            ]));
        }
        // woven part: cross grooves along X
        for y in arange(-3.0, -0.4, 1.0) {
            cuts.push(bx(-13.7, -0.3, y - 0.15, y + 0.15, zt(y) - 0.3, zt(y) + 1.0));
        }
        sheet = diff(&sheet, &cuts);
    }
    parts.push(sheet);
    // heddle harness hung from the top rails; reed in the beater on pivot rods to the bottom rails
    let rb = cfg.pick(0.7, 0.8);
    for (y, zs, hung) in [(1.5, [12.0, 16.5], true), (-1.5, [10.2, 14.0], false)] {
        for z in zs {
            parts.push(cyl_x(y, f + z, rb, -15.0, 1.0, cfg.seg(24)));
        }
        for x in [-14.5, 0.5] {
            parts.push(rod(v(x, y, f + zs[0]), v(x, y, f + zs[1]), rb, cfg.seg(24)));
        }
        for [sx, xe] in [[-1.0, -15.0], [1.0, 1.0]] {
            let xr = if sx < 0.0 { -16.0 } else { 2.0 };
            if hung {
                parts.push(rod(v(xr, y, f + 16.0), v(xe, y, f + zs[1]), rh, cfg.seg(24)));
            } else {
                parts.push(rod(v(xr, y, f + 1.0), v(xe, y, f + zs[0]), rh, cfg.seg(24)));
            }
        }
    }
    // treadles
    for x in [-9.0, -5.0] {
        parts.push(bx(-0.6, 0.6, 0.0, 9.0, 0.0, cfg.fdm_min(0.8, 1.0)).rotate(6.0, 0.0, 0.0).translate(x, 0.0, f - 0.1));
        // tie up to the harness
        parts.push(rod(v(x, 4.0, f + 0.4), v(x, 1.5, f + 10.2), rh, cfg.seg(24)));
    }
    // shuttle
    parts.push(ell(cfg, -7.0, -2.8, f + 9.5, 2.0, cfg.pick(0.6, 1.0), if !cfg.fdm { 0.5 } else { 0.55 }, 16));
    union(&parts)
}

/// Two upright ladders against the west wall (inner face x = -18.6) with three levels of cross arms;
/// two bolts of cloth lie along Y on each level.
fn cloth_rack(cfg: &Cfg) -> Manifold {
    let f = FLOOR;
    let mut parts = Vec::new();
    for y in [9.5, 18.5] {
        for x in [-18.4, -14.6] {
            parts.push(bx(x - 0.6, x + 0.6, y - 0.6, y + 0.6, f - 0.1, f + 20.0));
        }
        for z in [6.0, 12.0, 18.0] {
            parts.push(bx(-18.4, -14.6, y - 0.6, y + 0.6, f + z - 0.6, f + z + 0.6));
        }
    }
    for z in [6.0, 12.0, 18.0] {
        for (j, x) in [-17.4, -15.4].into_iter().enumerate() {
            let r = if j == 0 { 1.9 } else { 1.5 };
            let cz = f + z + 0.6 + r - 0.1;
            let mut b = cyl_y(x, cz, r, 9.0, 19.0, cfg.seg(32));
            if !cfg.fdm {
                let mut cuts = Vec::new();
                // spiral hints near each end
                for y in [9.9, 18.1] {
                    cuts.push(
                        &cyl_y(x, cz, r + 1.0, y, y + 0.3, cfg.seg(48)) - &cyl_y(x, cz, r - 0.3, y - 1.0, y + 2.0, cfg.seg(48)),
                    );
                }
                // free edge
                cuts.push(bx(x - 0.15, x + 0.15, 9.8, 18.2, cz + r - 0.3, cz + r + 1.0));
                b = diff(&b, &cuts);
            }
            parts.push(b);
        }
    }
    union(&parts)
}

/// Worktable against the back wall: wool basket with skeins, shears and a folded cloth stack.
fn worktable(cfg: &Cfg) -> Manifold {
    let f = FLOOR;
    let tt = cfg.fdm_min(1.2, 1.4);
    let zt = f + 9.0;
    let mut parts = vec![bx(4.0, 17.6, 15.0, 19.3, zt - tt, zt)];
    for x in [4.0, 16.4] {
        for y in [15.0, 18.1] {
            parts.push(bx(x, x + 1.2, y, y + 1.2, f - 0.1, zt - tt + 0.05));
        }
    }
    let w = cfg.fdm_min(0.8, 1.1);
    let basket = &cyl(7.0, 17.0, zt - 0.05, 2.0, 1.65, cfg.seg(48))
        - &cyl(7.0, 17.0, zt + cfg.fdm_min(0.6, 0.8), 2.0 - w, 3.0, cfg.seg(48));
    parts.push(basket);
    for [dx, dy] in [[-0.5, -0.3], [0.5, 0.2], [0.0, 0.6]] {
        parts.push(ell(cfg, 7.0 + dx, 17.0 + dy, zt + 1.4, 0.8, if !cfg.fdm { 0.6 } else { 0.7 }, 0.7, 14));
    }
    let st = cfg.fdm_min(0.6, 1.0);
    let sw = cfg.fdm_min(0.8, 1.0);
    for a in [15.0, -15.0] {
        parts.push(bx(-2.0, 2.0, -sw / 2.0, sw / 2.0, 0.0, st).rotate(0.0, 0.0, a).translate(10.2, 17.0, zt - 0.05));
    }
    let ct = cfg.fdm_min(0.7, 1.0);
    for (k, [dx, dy]) in [[0.0, 0.0], [0.3, -0.2], [-0.2, 0.2]].into_iter().enumerate() {
        parts.push(bx(
            12.3 + dx,
            17.3 + dx,
            15.5 + dy,
            18.5 + dy,
            zt + k as f64 * (ct - 0.05) - 0.05,
            zt + (k + 1) as f64 * ct - k as f64 * 0.05,
        ));
    }
    union(&parts)
}

/// Spinning wheel on a slanted bench beside the door, with its treadle, a mother-of-all with bobbin, and a
/// stool.
fn wheel(cfg: &Cfg) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let rl = cfg.r_haft(0.6);
    let zb = 5.0;
    let mut parts = vec![bx(3.5, 11.5, -18.5, -15.5, zb, zb + 1.2)];
    for ([x0, y0], [x1, y1]) in [([4.6, -18.0], [3.6, -19.4]), ([10.4, -18.0], [11.4, -19.4]), ([7.5, -16.0], [7.5, -14.4])] {
        parts.push(rod(v(x0, y0, zb + 0.1), v(x1, y1, FLOOR - 0.2), rl, cfg.seg(24)));
    }
    let uw = cfg.fdm_min(1.0, 1.2);
    let (xc, yc, zc, r) = (7.5, -17.1, 11.6, 5.0);
    for y in [-18.2, -16.0] {
        parts.push(bx(xc - uw / 2.0, xc + uw / 2.0, y - uw / 2.0, y + uw / 2.0, zb + 1.1, 13.0));
    }
    let th = cfg.fdm_min(0.8, 1.1);
    let rimw = cfg.fdm_min(0.8, 1.1);
    parts.push(
        &cyl_y(xc, zc, r, yc - th / 2.0, yc + th / 2.0, cfg.seg(64)) - &cyl_y(xc, zc, r - rimw, yc - th, yc + th, cfg.seg(64)),
    );
    let sp = cfg.fdm_min(0.6, 1.0);
    for k in 0..8 {
        parts.push(
            bx(0.5, r - rimw + 0.2, -th / 2.0, th / 2.0, -sp / 2.0, sp / 2.0)
                .rotate(0.0, 45.0 * k as f64, 0.0)
                .translate(xc, yc, zc),
        );
    }
    parts.push(cyl_y(xc, zc, 1.0, yc - th / 2.0, yc + th / 2.0, 24));
    // axle
    parts.push(rod(v(xc, -18.5, zc), v(xc, -15.7, zc), cfg.r_haft(0.5), cfg.seg(24)));
    // mother-of-all with bobbin on a post at the -x end of the bench
    parts.push(bx(3.4, 4.6, yc - uw / 2.0, yc + uw / 2.0, zb + 1.1, 7.1));
    parts.push(bx(2.9, 4.9, yc - 0.6 - cfg.pick(0.0, 0.1), yc + 0.6 + cfg.pick(0.0, 0.1), 7.0, 7.0 + cfg.fdm_min(1.2, 1.2)));
    parts.push(cyl_x(yc, 7.6, 0.8, 0.7, 3.0, 24));
    // treadle on the ground, linked to the crank
    parts.push(bx(5.5, 9.5, -18.1, -16.1, FLOOR - 0.1, FLOOR + cfg.fdm_min(0.6, 1.0)));
    parts.push(rod(v(7.9, yc, FLOOR + 0.3), v(7.9, yc, zc - 0.5), rh, cfg.seg(24)));
    // stool
    let (sx, sy) = (5.0, -21.0);
    parts.push(cyl(sx, sy, 6.0, 2.4, 1.0, 32));
    for a in [90.0_f64, 210.0, 330.0] {
        let ar = a.to_radians();
        parts.push(rod(
            v(sx + 1.2 * ar.cos(), sy + 1.2 * ar.sin(), 6.1),
            v(sx + 2.9 * ar.cos(), sy + 2.9 * ar.sin(), FLOOR - 0.2),
            rl,
            cfg.seg(24),
        ));
    }
    union(&parts)
}

/// Umbrella yarn swift standing on the floor inside the door: a tripod foot, a turned post, two
/// crossed arms with upright pegs at their ends and a skein of yarn stretched round the pegs.
fn swift(cfg: &Cfg) -> Manifold {
    let f = FLOOR;
    let (xc, yc) = (11.5, 6.0);
    let rl = cfg.r_haft(0.6);
    let rp = cfg.r_haft(0.55);
    let zt = f + 12.0;
    // post
    let mut parts = vec![cyl(xc, yc, f + 1.2, 0.9, zt - f - 1.2, 24)];
    // turned collar
    parts.push(cyl(xc, yc, f + 5.0, 1.15, 0.8, 24));
    // tripod feet
    for a in [30.0_f64, 150.0, 270.0] {
        let ar = a.to_radians();
        parts.push(rod(v(xc, yc, f + 1.8), v(xc + 3.2 * ar.cos(), yc + 3.2 * ar.sin(), f - 0.1), rl, cfg.seg(24)));
    }
    let aw = cfg.fdm_min(0.8, 1.1);
    let r = 3.4;
    // crossed arms
    for a in [45.0, -45.0] {
        parts.push(bx(-r - 0.4, r + 0.4, -aw / 2.0, aw / 2.0, -aw / 2.0, aw / 2.0).rotate(0.0, 0.0, a).translate(xc, yc, zt));
    }
    let pegs = [45.0_f64, 135.0, 225.0, 315.0]
        .into_iter()
        .map(|a| [xc + r * a.to_radians().cos(), yc + r * a.to_radians().sin()])
        .collect::<Vec<_>>();
    for [x, y] in pegs.iter().copied() {
        parts.push(cyl(x, y, zt - 0.3, rp, 2.6, 16));
    }
    // hub
    parts.push(cyl(xc, yc, zt - 0.4, 1.2, 1.4, 24));
    // skein: a band round the four pegs, 1.2 mm deep
    let sw = cfg.fdm_min(0.7, 1.0);
    let band = &hull(&pegs.iter().copied().map(|[x, y]| cyl(x, y, zt + 0.6, rp + sw, 1.3, 16)).collect::<Vec<_>>())
        - &hull(&pegs.iter().copied().map(|[x, y]| cyl(x, y, zt, rp, 3.0, 16)).collect::<Vec<_>>());
    parts.push(band);
    union(&parts)
}

/// Peg rail on the east wall (inner face x = 18.6) with twisted hanks of yarn hanging from four pegs.
fn hank_rail(cfg: &Cfg) -> Manifold {
    let f = FLOOR;
    let zr = f + 20.0;
    let mut parts = vec![bx(17.4, 18.8, -1.0, 13.0, zr - 0.8, zr + 0.8)];
    let rp = cfg.r_haft(0.5);
    for (k, y) in [1.0, 4.5, 8.0, 11.5].into_iter().enumerate() {
        parts.push(rod(v(17.6, y, zr), v(15.9, y, zr + 0.6), rp, cfg.seg(24)));
        let l = 5.0 + 0.8 * (k % 2) as f64;
        let mut hank = ell(cfg, 16.9, y, zr - l / 2.0, 0.85, 1.0, l / 2.0 + 0.3, 20);
        // twist grooves
        if !cfg.fdm {
            let cuts = [-1.6, -0.5, 0.6, 1.7]
                .into_iter()
                .map(|dz| bx(15.5, 16.25, -0.15, 0.15, -0.8, 0.8).rotate(35.0, 0.0, 0.0).translate(0.0, y, zr - l / 2.0 + dz))
                .collect::<Vec<_>>();
            hank = diff(&hank, &cuts);
        }
        parts.push(hank);
        // loop over the peg
        parts.push(ell(cfg, 16.6, y, zr - 0.2, 0.9, 1.0, 0.9, 16));
    }
    union(&parts)
}

/// Coopered dye tub on the yard: stave grooves (resin), two hoops, dye standing 0.9 mm under the rim
/// and, if stick, a stirring stick leaning on the rim.
fn dye_tub(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64, stick: bool) -> Manifold {
    let f = FLOOR;
    let w = cfg.fdm_min(0.8, 1.1);
    let tub = cone(x, y, f - 0.1, r * 0.9, r, h + 0.1, 48);
    let mut tub = &tub - &cyl(x, y, f + h - 0.9, r - w, 2.0, 48);
    if !cfg.fdm {
        tub = diff(
            &tub,
            &(0..360)
                .step_by(24)
                .map(|a| bx(-0.12, 0.12, r - 0.25, r + 0.5, f + 0.3, f + h - 0.3).rotate(0.0, 0.0, a as f64).translate(x, y, 0.0))
                .collect::<Vec<_>>(),
        );
    }
    let mut parts = vec![tub];
    for f_ in [0.22, 0.75] {
        let z = f + f_ * h;
        let rr = r * (0.9 + 0.1 * f_);
        parts.push(&cyl(x, y, z - 0.4, rr + 0.3, 0.8, 48) - &cyl(x, y, z - 1.0, rr - 0.4, 2.0, 48));
    }
    // ripples on the dye
    if !cfg.fdm {
        parts.push(&cyl(x + 0.6, y, f + h - 0.95, r * 0.35, 0.2, 32) - &cyl(x + 0.6, y, f + h - 1.2, r * 0.35 - 0.35, 0.6, 32));
    }
    if stick {
        let rs = cfg.r_haft(0.5);
        parts.push(rod(v(x - r * 0.3, y + r * 0.2, f + h - 2.5), v(x + r + 1.6, y - r * 0.4, f + h + 3.5), rs, cfg.seg(24)));
    }
    union(&parts)
}

/// Drying line along the west edge of the yard: two posts with a line between them; three hanks of
/// dyed yarn and a length of cloth hang over it.
fn drying_line(cfg: &Cfg) -> Manifold {
    let f = FLOOR;
    let x = -22.0;
    let (ya, yb) = (-22.6, -12.6);
    let zl = f + 15.0;
    let rl = cfg.r_haft(0.45);
    let mut parts = Vec::new();
    for y in [ya, yb] {
        parts.push(bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, f - 0.1, zl + 1.2));
        // trodden earth collar
        parts.push(bx(x - 0.8, x + 0.8, y - 0.8, y + 0.8, f - 0.1, f + 1.0));
    }
    parts.push(rod(v(x, ya, zl), v(x, yb, zl), rl, cfg.seg(24)));
    let ct = cfg.fdm_min(0.8, 1.1);
    // cloth hung flat
    let cloth = bx(x - ct / 2.0, x + ct / 2.0, -21.4, -17.4, zl - 7.5, zl + 0.2);
    let mut cloth = &cloth + &ell(cfg, x, -19.4, zl, ct / 2.0 + 0.25, 2.0, 0.6, 16);
    // hem and a fold line
    if !cfg.fdm {
        // grooves on the yard face only
        let xg = x + ct / 2.0 - 0.3;
        cloth = diff(
            &cloth,
            &[bx(xg, x + 1.0, -21.5, -17.3, zl - 6.6, zl - 6.4), bx(xg, x + 1.0, -19.55, -19.25, zl - 6.3, zl - 0.8)],
        );
    }
    parts.push(cloth);
    for y in [-15.9, -14.0] {
        parts.push(ell(cfg, x, y, zl - 2.6, 0.75, 0.75, 2.8, 16));
        parts.push(ell(cfg, x, y, zl - 0.1, 0.8, 0.8, 0.7, 12));
    }
    union(&parts)
}
