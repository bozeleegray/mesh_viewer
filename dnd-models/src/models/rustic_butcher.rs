//! Half-timber butcher's shop on a fieldstone plinth under a steep, removable shingle roof. The street
//! front is a wide shop opening whose lower shutter is let down on chains as the cutting counter;
//! beside it an iron rail on braced brackets carries two hams and a dressed pig carcass on hooks.
//! Inside are a log chopping block with a cleaver stuck in it, a back bench with a ham and chops,
//! a salt barrel, a meat rail with a ham and sausages, a knife rack, an offal bucket and a crate. The door
//! is in the east end wall. Two pieces: walls and roof.
use crate::geom::{linspace, v};
use crate::kits::village::{
    FLOOR, Opening, T, arange, bx, cone, cyl, cyl_y, diff, hull, linspace_open, on_face, prism, rod, sphere, union,
};
use crate::kits::village_walls::{floor_flags, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 153;
    let mut rng = Rng::new(seed as u64);
    let (w, d) = (42.8, 34.0);
    // body set back: front wall at y = -13, leaving 12 mm for the counter
    let yc = 4.0;
    let hw = 36.0;
    let plinth = 6.0;
    let (sh_u, sh_w, sh_z, sh_h) = (-7.0, 22.0, 12.0, 14.0);
    let faces = vec![
        ("front", vec![Opening { kind: "window", u: sh_u, z0: sh_z, w: sh_w, h: sh_h, shutters: false, ..Default::default() }]),
        ("right", vec![Opening { kind: "door", u: 5.0, z0: FLOOR, w: 11.0, h: 31.0, leaf: "left", ..Default::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 8.0, h: 10.0, shutters: true, ..Default::default() }]),
        ("back", vec![Opening { kind: "window", u: 8.0, z0: 17.0, w: 8.0, h: 9.0, shutters: true, ..Default::default() }]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "timber", &mut rng, plinth, 0.0, 2.4, 2.0);
    let body = &body - &floor_flags(w, d, FLOOR, &mut rng, 2.4, 4.6);
    // the shop opening has no glazing bars: clear the window's mullion and transom
    let body = &body - &on_face(&bx(sh_u - sh_w / 2.0, sh_u + sh_w / 2.0, -0.1, T + 0.1, sh_z, sh_z + sh_h), "front", w, d);
    let mut front = vec![shutter_counter(cfg, sh_u - sh_w / 2.0 - 0.2, sh_u + sh_w / 2.0 + 0.2, sh_z, 8.5)];
    // goods on the counter: a ham lying on its side and a row of chops
    let mut rng_g = Rng::new((seed + 5) as u64);
    front.push(ham(cfg, sh_u - 5.5, -4.6, sh_z, &mut rng_g, true));
    for k in 0..3 {
        let cx = sh_u + 2.5 + k as f64 * 2.6;
        front.push(
            &hull(&[
                ell(cfg, cx, -4.4, sh_z + 0.25, 1.1, 1.5, 0.45, 20),
                ell(cfg, cx + 0.4, -6.0, sh_z + 0.25, 0.6, 0.6, 0.45, 12),
            ]) ^ &bx(-50.0, 50.0, -50.0, 50.0, sh_z, 50.0),
        );
    }
    // hook rail right of the opening, under the front eave, with two hams and the pig
    let zr = 31.0;
    let (ru0, ru1) = (6.4, 21.0);
    let yr = -3.4;
    front.push(rail(cfg, ru0, ru1, zr, yr));
    let pig_x = 14.0;
    front.push(hook(cfg, pig_x, yr, zr, zr - 1.4));
    front.push(rod(v(pig_x, yr, zr - 1.4), v(pig_x, -2.0, zr - 2.0), cfg.r_haft(0.35), cfg.seg(24)));
    front.push(pig(cfg, pig_x, -2.0, zr - 1.4));
    for hx in [8.9, 19.1] {
        front.push(hook(cfg, hx, yr, zr, zr - 1.4));
        front.push(rod(v(hx, yr, zr - 1.4), v(hx, -2.2, zr - 2.6), cfg.r_haft(0.35), cfg.seg(24)));
        front.push(ham(cfg, hx, -2.0, zr - 2.4, &mut rng_g, false));
    }
    let body = &body + &on_face(&union(&front), "front", w, d);
    // interior (centred coords): chopping block and cleaver behind the counter, back bench, salt barrel
    let iy0 = -d / 2.0 + T;
    let (bx_, by, br) = (-7.0, iy0 + 7.5, 4.3);
    let bz = FLOOR + 9.5;
    let mut inside = vec![block(cfg, bx_, by, br, FLOOR - 0.3, bz, &mut rng), cleaver(cfg, bx_ - 2.0, by, bz, 1.3, 18.0)];
    let tz = FLOOR + 10.0;
    let tt = cfg.fdm_min(1.2, 1.4);
    let (tx0, tx1, ty0, ty1) = (-6.0, 8.0, d / 2.0 - T - 6.0, d / 2.0 - T + 0.1);
    inside.push(bx(tx0, tx1, ty0, ty1, tz - tt, tz));
    inside.extend(
        [tx0 + 1.0, tx1 - 1.0].into_iter().map(|x| bx(x - 0.7, x + 0.7, ty0 + 0.3, ty0 + 1.7, FLOOR - 0.3, tz - tt + 0.05)),
    );
    // stretcher
    inside.push(bx(tx0 + 0.6, tx1 - 0.6, ty0 + 0.6, ty0 + 1.6, FLOOR + 2.5, FLOOR + 3.7));
    inside.push(ham(cfg, tx0 + 4.0, ty0 + 3.0, tz, &mut rng_g, true));
    // meat tray
    inside.push(bx(tx1 - 5.0, tx1 - 1.0, ty0 + 1.0, ty0 + 4.5, tz - 0.05, tz + cfg.fdm_min(0.6, 1.0)));
    let ix1 = -w / 2.0 + T;
    let (sx, sy, sr) = (ix1 + 3.6, d / 2.0 - T - 3.6, 3.0);
    let barrel = cyl(sx, sy, FLOOR - 0.3, sr, 8.0, cfg.seg(48));
    let hoops = [FLOOR + 1.0, FLOOR + 6.0]
        .into_iter()
        .map(|z| cyl(sx, sy, z, sr + 0.3, cfg.fdm_min(0.6, 1.0), cfg.seg(48)))
        .collect::<Vec<_>>();
    let barrel = diff(
        &union(&[vec![barrel.clone()], hoops].concat()),
        &[cyl(sx, sy, FLOOR + 6.9, sr - cfg.fdm_min(0.6, 1.0), 2.0, cfg.seg(48))],
    );
    let salt = cyl(sx, sy, FLOOR + 6.8, sr - 0.5, 0.6, cfg.seg(48));
    inside.extend([barrel, salt]);
    // meat rail on the west wall over the window, knife rack over the bench, offal bucket by the block,
    // a crate in the east-front corner (the door swing, x > 9 and y > -0.5, stays clear)
    inside.push(wall_rail_x(cfg, -w / 2.0 + T, -12.5, 6.0, FLOOR + 27.0, &mut rng_g, 3.2));
    inside.push(knife_board(cfg, tx0 + 1.0, tx0 + 8.0, d / 2.0 - T, tz + 7.0));
    inside.push(offal_bucket(cfg, bx_ + 7.5, by - 1.5, 1.9, 4.2));
    inside.push(wooden_crate(cfg, w / 2.0 - T - 7.0, w / 2.0 - T - 0.6, iy0 + 0.6, iy0 + 6.0, 5.0));
    let walls_piece = union(&[body, union(&inside)]).translate(0.0, yc, 0.0);
    // roof: steep wooden shingles over timber gables
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "shingle", 2.6, 2.0, 2.4, "timber", None, None, 3.0, None);
    Ok(Built { pieces: vec![("walls", walls_piece), ("roof", roof.translate(0.0, yc, 0.0))], info: Vec::new() })
}

fn ell(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, seg: i64) -> Manifold {
    sphere(1.0, cfg.seg(seg as usize)).scale(rx, ry, rz).translate(x, y, z)
}

/// Fold-down shutter (face-local, wall at y = 0, outside at -y): the lower shutter of the shop
/// opening, hinged at the sill and lowered flat to make a counter. Plank top, ledges underneath on
/// three 45-degree brackets, iron hinge straps at the wall edge, and a chain from each outer corner
/// up to the wall beside the opening's head.
fn shutter_counter(cfg: &Cfg, u0: f64, u1: f64, z0: f64, depth: f64) -> Manifold {
    let th = cfg.fdm_min(1.2, 1.4);
    let mut board = bx(u0, u1, -depth, 0.3, z0 - th, z0);
    let mut parts = Vec::new();
    // plank joints running out from the wall, as the shutter is planked upright
    if !cfg.fdm {
        board = diff(
            &board,
            &arange(u0 + 2.75, u1 - 1.0, 2.75)
                .into_iter()
                .map(|x| bx(x - 0.17, x + 0.17, -depth - 1.0, 0.0, z0 - 0.3, z0 + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    // ledges (the battens on the shutter's inner face, now underneath) and the brackets that carry them
    for x in [u0 + 1.6, (u0 + u1) / 2.0, u1 - 1.6] {
        parts.push(bx(x - 0.7, x + 0.7, -depth + 0.6, 0.3, z0 - th - 0.8, z0 - th + 0.05));
        parts.push(prism(
            &[[0.3, z0 - th - 0.75], [-depth + 1.2, z0 - th - 0.75], [0.3, z0 - th - depth + 0.4]],
            x - 0.6,
            x + 0.6,
        ));
    }
    // hinge straps on the top face, lapping onto the sill
    let hs = cfg.pick(0.3, 0.5);
    for x in [u0 + 3.0, u1 - 3.0] {
        parts.push(bx(x - 0.7, x + 0.7, -4.0, 0.3, z0 - 0.05, z0 + hs));
        // hinge knuckle at the wall edge
        parts.push(cyl(x, -0.2, z0 - 0.4, 0.9, 0.8 + hs, 16));
    }
    // chains: a rod from each outer corner to an eye on the wall, with link bumps along it
    let rc = cfg.r_haft(0.4);
    let zt = z0 + 13.0;
    for x in [u0 + 0.8, u1 - 0.8] {
        let (a, b) = (v(x, -depth + 0.8, z0 - 0.1), v(x, -0.2, zt));
        parts.push(rod(a, b, rc, cfg.seg(24)));
        if !cfg.fdm {
            for f in linspace(0.12, 0.88, 6) {
                let p = a + (b - a) * f;
                parts.push(ell(cfg, p[0], p[1], p[2], 0.55, 0.55, 0.55, 16));
            }
        }
        // wall plate with the eye
        parts.push(bx(x - 0.9, x + 0.9, -0.5, 0.3, zt - 1.2, zt + 1.2));
    }
    union(&[vec![board], parts].concat())
}

/// Ham (cured hind leg): a teardrop of meat with a rind band and the shank bone knuckle at the
/// narrow end. Hanging: bone up with its top at ztop; the fat end hangs below.
fn ham(cfg: &Cfg, x: f64, y: f64, ztop: f64, rng: &mut Rng, lying: bool) -> Manifold {
    let r = 2.1 * rng.uniform(0.95, 1.05);
    let l = 5.2;
    let meat = hull(&[ell(cfg, 0.0, 0.0, 0.0, r, r * 0.85, r * 1.05, 40), ell(cfg, 0.0, 0.0, l - 0.8, 0.85, 0.75, 0.85, 24)]);
    let bone = cyl(0.0, 0.0, l - 1.6, cfg.r_haft(0.45), 2.6, 16);
    let knob = ell(cfg, 0.0, 0.0, l + 1.0, 0.75, 0.7, 0.6, 16);
    let mut h = union(&[meat, bone, knob]);
    // string tie below the knuckle and a skin crease round the fat end
    if !cfg.fdm {
        h = &h + &cyl(0.0, 0.0, l - 0.9, 0.95, 0.45, 20);
        h = diff(&h, &[&cyl(0.0, 0.0, -0.5, r + 1.0, 0.3, 40) - &cyl(0.0, 0.0, -1.0, r - 0.3, 2.0, 40)]);
    }
    // on a table: rotate to lie along X, flattened face down
    if lying {
        h = &h.rotate(0.0, 90.0, 0.0) ^ &bx(-20.0, 20.0, -20.0, 20.0, -r * 0.8, 20.0);
        return h.translate(x, y, ztop + r * 0.8);
    }
    h.translate(x, y, ztop - l - 1.6)
}

/// Dressed pig carcass hung head-down by its hind legs from a gambrel stick (ztop = stick top):
/// split belly, trotters on the hind legs, front legs folded at the shoulders, head with ears and
/// snout. The back rests against the wall (the carcass is built with its back at y ~ 0).
fn pig(cfg: &Cfg, x: f64, y: f64, ztop: f64) -> Manifold {
    let rl = cfg.r_haft(0.55);
    let gz = ztop - 0.6;
    let gambrel = rod(v(x - 2.9, y, gz), v(x + 2.9, y, gz), cfg.r_haft(0.5), cfg.seg(24));
    // top of the haunches
    let zb_top = gz - 3.3;
    let rz = 6.2;
    let zc = zb_top - rz;
    let body = ell(cfg, x, y, zc, 3.0, 2.4, rz, 48);
    let haunch = [-1.0, 1.0].into_iter().map(|s| ell(cfg, x + s * 1.4, y, zb_top - 1.6, 1.7, 1.9, 2.0, 32)).collect::<Vec<_>>();
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + s * 1.6, y, zb_top - 1.0), v(x + s * 2.5, y, gz - 0.1), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    let trot = [-1.0, 1.0].into_iter().map(|s| ell(cfg, x + s * 2.6, y, gz + 0.1, 0.75, 0.7, 0.85, 16)).collect::<Vec<_>>();
    let shoulder_z = zc - rz + 2.2;
    let front = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + s * 2.0, y - 0.4, shoulder_z + 1.5), v(x + s * 2.6, y - 1.0, shoulder_z - 2.2), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    let ftrot =
        [-1.0, 1.0].into_iter().map(|s| ell(cfg, x + s * 2.6, y - 1.0, shoulder_z - 2.4, 0.7, 0.7, 0.8, 16)).collect::<Vec<_>>();
    let hz = zc - rz - 1.0;
    let head = hull(&[ell(cfg, x, y - 0.2, hz + 1.2, 2.1, 1.9, 1.6, 32), ell(cfg, x, y - 0.4, hz - 1.7, 1.1, 1.1, 1.0, 24)]);
    let snout = cyl(x, y - 0.4, hz - 2.9, 0.95, 0.6, 24);
    let ears = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull(&[
                ell(cfg, x + s * 1.7, y - 0.3, hz + 1.6, 0.4, 0.6, 0.4, 12),
                ell(cfg, x + s * 2.4, y - 0.9, hz + 0.1, 0.35, 0.55, 0.35, 12),
            ])
        })
        .collect::<Vec<_>>();
    let mut pig = union(&[vec![gambrel, body, head, snout], haunch, legs, trot, front, ftrot, ears].concat());
    if !cfg.fdm {
        // split belly
        let mut cuts = vec![bx(x - 0.2, x + 0.2, y - 3.0, y - 1.9, zc - rz + 2.6, zc + rz - 1.0)];
        // nostrils
        cuts.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(x + s * 0.35, hz - 2.9, 0.18, y - 2.0, y + 1.0, 12)));
        // eyes
        cuts.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(x + s * 1.0, hz + 0.3, 0.2, y - 3.0, y - 1.0, 12)));
        pig = diff(&pig, &cuts);
    }
    pig
}

/// Iron hook rail on two wall brackets (face-local), each with a 45-degree brace.
fn rail(cfg: &Cfg, u0: f64, u1: f64, z: f64, y: f64) -> Manifold {
    let rr = cfg.r_haft(0.5);
    let mut parts = vec![rod(v(u0, y, z), v(u1, y, z), rr, cfg.seg(24))];
    for x in [u0 + 0.6, u1 - 0.6] {
        // wall plate
        parts.push(bx(x - 1.0, x + 1.0, -0.5, 0.3, z - 4.6, z + 1.2));
        parts.push(rod(v(x, 0.0, z), v(x, y, z), rr, cfg.seg(24)));
        // brace
        parts.push(rod(v(x, -0.3, z - 3.8), v(x, y + 0.4, z - 0.4), rr, cfg.seg(24)));
    }
    union(&parts)
}

/// S-hook hanging from the rail down to z_end.
fn hook(cfg: &Cfg, x: f64, y: f64, z_rail: f64, z_end: f64) -> Manifold {
    let rh = cfg.r_haft(0.35);
    union(&[rod(v(x, y, z_rail + 0.3), v(x, y, z_end), rh, cfg.seg(24)), ell(cfg, x, y, z_end, rh * 1.6, rh * 1.6, rh * 1.6, 12)])
}

/// Butcher's block: a log round standing on end, with bark grooves round its side, growth rings and
/// a couple of chop marks on the top.
fn block(cfg: &Cfg, x: f64, y: f64, r: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let b = cyl(x, y, z0, r, z1 - z0, cfg.seg(64));
    if cfg.fdm {
        return b.clone();
    }
    let mut cuts = Vec::new();
    for a in linspace_open(0.0, 2.0 * PI, 22) {
        let a2 = a + rng.uniform(-0.08, 0.08);
        cuts.push(
            bx(-0.17, 0.17, -0.5, 0.5, z0 + 0.8, z1 - 0.7)
                .translate(r, 0.0, 0.0)
                .rotate(0.0, 0.0, a2.to_degrees())
                .translate(x, y, 0.0),
        );
    }
    for rr in [r * 0.35, r * 0.65] {
        cuts.push(&cyl(x, y, z1 - 0.25, rr + 0.15, 1.0, 48) - &cyl(x, y, z1 - 1.0, rr - 0.15, 3.0, 48));
    }
    for _ in 0..3 {
        let ang = rng.uniform(0.0, 180.0);
        cuts.push(bx(-r * 0.6, r * 0.6, -0.15, 0.15, -0.3, 0.3).rotate(0.0, 0.0, ang).translate(
            x + rng.uniform(-1.0, 1.0),
            y + rng.uniform(-1.0, 1.0),
            z1,
        ));
    }
    diff(&b, &cuts)
}

/// Cleaver stuck edge-down in a block top at z_top: broad blade with a hanging hole, riveted handle
/// rising from the back corner.
fn cleaver(cfg: &Cfg, x: f64, y: f64, z_top: f64, bury: f64, tilt: f64) -> Manifold {
    let bt = cfg.fdm_min(0.7, 1.0);
    let mut blade = bx(0.0, 4.6, -bt / 2.0, bt / 2.0, 0.0, 3.3);
    if true {
        blade = diff(&blade, &[cyl_y(3.9, 2.6, cfg.pick(0.4, 0.6), -1.0, 1.0, 16)]);
    }
    let rh = cfg.r_haft(0.55);
    let handle = rod(v(4.4, 0.0, 2.4), v(8.6, 0.0, 2.4), rh, cfg.seg(24));
    let ferrule = rod(v(4.4, 0.0, 2.4), v(5.2, 0.0, 2.4), rh + 0.2, cfg.seg(24));
    let cl = union(&[blade, handle, ferrule]).rotate(0.0, -tilt, 0.0);
    cl.translate(x, y, z_top - bury)
}

/// A string of sausage links hanging straight down from z_top: overlapping ellipsoids pinched at
/// each twist.
fn sausages(cfg: &Cfg, x: f64, y: f64, z_top: f64, n: i64, link: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.65);
    union(&(0..n).map(|k| ell(cfg, x, y, z_top - link * (k as f64 + 0.5), r, r, link * 0.62, 16)).collect::<Vec<_>>())
}

/// Iron meat rail along the west wall (inner face at x = xw, room at +x) on two braced brackets,
/// hung with a ham on an S-hook and two strings of sausages either side of the window.
fn wall_rail_x(cfg: &Cfg, xw: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, off: f64) -> Manifold {
    let rr = cfg.r_haft(0.5);
    let xr = xw + off;
    let mut parts = vec![rod(v(xr, y0, z), v(xr, y1, z), rr, cfg.seg(24))];
    for y in [y0 + 0.6, y1 - 0.6] {
        // wall plate
        parts.push(bx(xw - 0.3, xw + 0.5, y - 1.0, y + 1.0, z - 4.6, z + 1.2));
        parts.push(rod(v(xw, y, z), v(xr, y, z), rr, cfg.seg(24)));
        // brace
        parts.push(rod(v(xw + 0.3, y, z - 3.8), v(xr - 0.4, y, z - 0.4), rr, cfg.seg(24)));
    }
    let rh = cfg.r_haft(0.35);
    let hy = y0 + 2.8;
    parts.extend([
        rod(v(xr, hy, z + 0.3), v(xr, hy, z - 1.4), rh, cfg.seg(24)),
        rod(v(xr, hy, z - 1.4), v(xr + 1.2, hy, z - 2.6), rh, cfg.seg(24)),
        ham(cfg, xr + 1.2, hy, z - 2.4, rng, false),
    ]);
    for ys in [y1 - 2.6, y1 - 4.4] {
        parts.push(rod(v(xr, ys, z + 0.3), v(xr, ys, z - 0.9), rh, cfg.seg(24)));
        parts.push(sausages(cfg, xr, ys, z - 0.6, if ys == y1 - 2.6 { 5 } else { 4 }, 1.7));
    }
    union(&parts)
}

/// Knife rack on the back wall (inner face at y = yw, room at -y): a board with a slot strip and
/// four knife handles; the blades below the strip are resin only.
fn knife_board(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64) -> Manifold {
    let bt = cfg.pick(0.8, 1.2);
    let mut parts =
        vec![bx(x0, x1, yw - bt, yw + 0.3, z - 3.0, z + 1.0), bx(x0, x1, yw - bt - 1.0, yw - bt + 0.01, z - 0.6, z + 0.4)];
    let rh = cfg.r_haft(0.45);
    let xs = linspace(x0 + 1.4, x1 - 1.4, 4).collect::<Vec<_>>();
    for (k, x) in xs.iter().copied().enumerate() {
        let yk = yw - bt - 0.5;
        parts.push(rod(v(x, yk, z + 0.3), v(x, yk, z + 2.6 + 0.4 * (k % 2) as f64), rh, cfg.seg(24)));
        if !cfg.fdm {
            parts.push(bx(
                x - 0.45 - 0.2 * (k % 2) as f64,
                x + 0.45,
                yk - 0.3,
                yk + 0.3,
                z - 3.0 - 0.8 * (k % 2) as f64,
                z - 0.5,
            ));
        }
    }
    union(&parts)
}

/// Stave bucket beside the block, two hoops, a rope bail; open with a shallow fill of offal.
fn offal_bucket(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let wt = cfg.fdm_min(0.7, 1.1);
    let b = cone(x, y, FLOOR - 0.4, r, r + 0.5, h + 0.4, cfg.seg(40));
    let b = diff(&b, &[cone(x, y, FLOOR + 1.2, r - wt, r + 0.5 - wt, h, cfg.seg(40))]);
    // 0.5 mm proud; FDM: none
    let hoops = (if !cfg.fdm { vec![0.8, h - 1.6] } else { Vec::new() })
        .into_iter()
        .map(|z| cyl(x, y, FLOOR + z, r + 0.5 + 0.5 * z / h, cfg.fdm_min(0.6, 0.9), cfg.seg(40)))
        .collect::<Vec<_>>();
    // offal up to 1.3 mm below the rim
    let fill = cyl(x, y, FLOOR + 1.1, r + 0.1, h - 2.4, cfg.seg(40));
    let fill = &fill ^ &cyl(x, y, FLOOR, r + 0.5 - wt * 0.5, h, cfg.seg(40));
    let lumps = [[-0.6, 0.3], [0.7, -0.4]]
        .into_iter()
        .map(|[dx, dy]| ell(cfg, x + dx, y + dy, FLOOR + h - 1.3, 0.9, 0.7, 0.45, 12))
        .collect::<Vec<_>>();
    union(&[vec![b, fill], hoops, lumps].concat())
}

/// Plank crate with a loose lid board laid across it (plank joints resin only).
fn wooden_crate(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, h: f64) -> Manifold {
    let c = bx(x0, x1, y0, y1, FLOOR - 0.4, FLOOR + h);
    let lid =
        bx(x0 - 0.3, x1 + 0.3, (y0 + y1) / 2.0 - 1.6, (y0 + y1) / 2.0 + 1.6, FLOOR + h - 0.01, FLOOR + h + cfg.pick(0.7, 1.0));
    if cfg.fdm {
        return &c + &lid;
    }
    let joints = [FLOOR + h / 3.0, FLOOR + 2.0 * h / 3.0]
        .into_iter()
        .map(|z| {
            &bx(x0 - 0.1, x1 + 0.1, y0 - 0.1, y1 + 0.1, z - 0.15, z + 0.15)
                - &bx(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z - 1.0, z + 1.0)
        })
        .collect::<Vec<_>>();
    &diff(&c, &joints) + &lid
}
