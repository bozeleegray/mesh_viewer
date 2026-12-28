//! rustic_chapel
use crate::geom::v;
use crate::kits::village::{
    FLOOR, G, Opening, T, arange, bevel_plate, bx, cone, cyl, cyl_x, cyl_y, diff, hull, minmax, on_face, prism, revolve, rod,
    section, sphere, union,
};
use crate::kits::village_walls::{floor_flags, gable_roof, pointed_shape, roof_rows, slope_xf, stone_texture, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 157;
    let mut rng = Rng::new(seed as u64);
    // pad half sizes (24.6 x 37.3)
    let (px, py) = (2.0 * G / 2.0 - 0.8, 3.0 * G / 2.0 - 0.8);
    let pad_h = 1.6;
    let zb = pad_h - 0.2;
    // chapel body (x across, y along the nave)
    let (w, d) = (34.0, 50.0);
    // pushed to the back: churchyard and gate in front
    let yc = py - d / 2.0 - 3.3;
    let hw = 38.0;
    let plinth = 6.0;
    // pad, path, wall, gate
    let pad = bevel_plate(-px, px, -py, py, pad_h, 0.6);
    let mut peb = Vec::new();
    for _ in 0..36 {
        let (px_, py_) = (rng.uniform(-px + 2.0, px - 2.0), rng.uniform(-py + 2.0, py - 2.0));
        if px_.abs() < w / 2.0 + 1.5 && py_ > yc - d / 2.0 - 1.5 {
            continue;
        }
        // keep the path clear
        if px_.abs() < 5.5 {
            continue;
        }
        let r = rng.uniform(0.6, 1.1);
        peb.push(
            sphere(1.0, cfg.seg(16))
                .scale(r * rng.uniform(1.0, 1.5), r, r * 0.55)
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(px_, py_, pad_h - 0.15),
        );
    }
    let yfront = yc - d / 2.0;
    let mut flags = Vec::new();
    let mut y = -py + 0.6;
    // irregular flagstone path, two flags per course
    while y < yfront - 2.6 {
        let ln = rng.uniform(3.0, 4.2);
        let y1 = (y + ln).min(yfront - 2.6);
        let xm = rng.uniform(-1.2, 1.2);
        for [xa, xb] in [[-4.6, xm - 0.2], [xm + 0.2, 4.6]] {
            flags.push(bx(xa, xb, y + 0.2, y1 - 0.2, pad_h - 0.2, pad_h + 0.35 + rng.uniform(0.0, 0.15)));
        }
        y = y1;
    }
    let step = bx(-8.5, 8.5, yfront - 2.8, yfront + 0.2, pad_h - 0.2, zb + 1.3);
    let step = diff(
        &step,
        &if !cfg.fdm {
            [-3.0, 3.0]
                .into_iter()
                .map(|x| bx(x - 0.2, x + 0.2, yfront - 3.0, yfront + 1.0, zb + 0.9, zb + 2.0))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        },
    );
    // lychgate: centre line, post line, plate height
    let (yg, xg, zp) = (-py + 7.2, 10.2, pad_h + 31.0);
    let gate = lychgate(cfg, yg, xg, zp, pad_h, &mut rng);
    let yw = yg - 3.6;
    let cwall = union(&[
        churchyard_wall(cfg, xg + 1.0, px - 0.2, yw, 6.0, pad_h, &mut rng),
        churchyard_wall(cfg, -px + 0.2, -xg - 1.0, yw, 6.0, pad_h, &mut rng),
    ]);
    let mut stones = vec![
        headstone(cfg, -17.5, yfront - 6.5, pad_h, 5.0, 7.0, 1.6, 8.0),
        headstone(cfg, 18.0, yfront - 4.5, pad_h, 4.4, 6.2, 1.6, -6.0),
    ];
    // detail pass: a churchyard cross, a kerbed grave, a clipped yew, more headstones along the right side,
    // a bench against the left wall and a rain barrel at the back corner
    // centre of the strip beside the nave
    let xs = w / 2.0 + 3.6;
    stones.extend([
        stone_cross(-10.5, yfront - 4.0, pad_h),
        grave(cfg, 12.0, yfront - 9.0, pad_h, 4.0),
        yew(cfg, 20.0, yg + 2.4, pad_h, &mut Rng::new((seed + 9) as u64)),
        headstone(cfg, xs, yc - 12.0, pad_h, 4.0, 5.6, 1.6, 84.0),
        headstone(cfg, xs + 0.2, yc - 1.0, pad_h, 4.6, 6.6, 1.6, 95.0),
        headstone(cfg, xs - 0.2, yc + 10.0, pad_h, 3.8, 5.0, 1.6, 80.0),
        wall_bench(-(w / 2.0 + 1.5), yc - 14.0, yc - 4.0, pad_h),
        rain_barrel(cfg, -xs, yc + d / 2.0 - 3.0, pad_h),
    ]);
    // chapel body (body coords)
    // the frame's apex stays under the wall-top beam
    let (dw, dh) = (14.0, 33.0);
    let faces = vec![
        ("front", vec![Opening { kind: "pointed_door", u: 0.0, z0: FLOOR, w: dw, h: dh, ..Default::default() }]),
        ("left", vec![Opening { kind: "pointed", u: 0.0, z0: 15.0, w: 5.6, h: 17.0, ..Default::default() }]),
        ("right", vec![Opening { kind: "pointed", u: 0.0, z0: 15.0, w: 5.6, h: 17.0, ..Default::default() }]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "timber", &mut rng, plinth, 0.0, 2.4, 2.0);
    let body = &body - &floor_flags(w, d, FLOOR, &mut rng, 2.4, 4.2);
    let leaves = union(&[-1.0, 1.0].into_iter().map(|s| pointed_leaf(cfg, 0.0, FLOOR, dw, dh, s, 1.8)).collect::<Vec<_>>());
    let body = &body + &on_face(&leaves, "front", w, d);
    let (xi, yi) = (w / 2.0 - T, d / 2.0 - T);
    let mut inner = Vec::new();
    // chancel step across the back of the nave
    let ych = yi - 10.0;
    inner.push(bx(-xi - 0.1, xi + 0.1, ych, yi + 0.1, FLOOR - 0.1, FLOOR + 1.2));
    let zc = FLOOR + 1.2;
    // altar with a frontal cloth, two candlesticks
    let alt = bx(-6.0, 6.0, yi - 5.0, yi + 0.1, zc - 0.1, zc + 7.5);
    let top = hull(&[
        bx(-6.0, 6.0, yi - 5.0, yi + 0.1, zc + 7.49, zc + 7.5),
        bx(-6.6, 6.6, yi - 5.6, yi + 0.1, zc + 8.6 - cfg.pick(0.5, 1.1), zc + 8.6),
    ]);
    let cloth = bx(-4.0, 4.0, yi - 5.5, yi - 4.95, zc + 2.5, zc + 7.6);
    let cloth = &cloth + &prism(&[[yi - 5.6, zc + 7.6], [yi - 5.6, zc + 8.15], [yi - 5.0, zc + 8.15]], -4.0, 4.0);
    inner.extend([alt, top, cloth]);
    for x in [-4.2, 4.2] {
        inner.push(cyl(x, yi - 2.4, zc + 8.5, 1.0, 0.6, cfg.seg(24)));
        inner.push(cyl(x, yi - 2.4, zc + 9.0, cfg.r_haft(0.4), 2.2, 16));
        // candle
        inner.push(cyl(x, yi - 2.4, zc + 11.1, cfg.fdm_min(0.5, 0.6), 1.8, 16));
    }
    // lectern on the chancel step: post, foot, 45-degree desk
    let (lx, ly) = (-9.5, ych + 2.8);
    inner.push(bx(lx - 1.6, lx + 1.6, ly - 1.6, ly + 1.6, zc - 0.1, zc + 0.8));
    inner.push(bx(lx - 0.6, lx + 0.6, ly - 0.6, ly + 0.6, zc + 0.7, zc + 11.0));
    let dt = cfg.pick(1.4, 2.0);
    // desk ends square to the 45-degree slope: no acute edges
    let nd = dt / 2.0_f64.sqrt();
    let desk = prism(
        &[[ly - 2.6, zc + 13.6], [ly + 2.0, zc + 9.0], [ly + 2.0 + nd, zc + 9.0 + nd], [ly - 2.6 + nd, zc + 13.6 + nd]],
        lx - 2.2,
        lx + 2.2,
    );
    let under =
        prism(&[[ly - 0.6, zc + 10.0], [ly + 0.6, zc + 10.0], [ly + 0.6, zc + 11.6], [ly - 0.6, zc + 13.0]], lx - 0.6, lx + 0.6);
    let lip = bx(lx - 2.2, lx + 2.2, ly + 1.4, ly + 2.4, zc + 9.0, zc + 11.2);
    inner.extend([desk, under, lip]);
    // pews: four rows each side of the aisle, facing the altar (+Y)
    for yb in [-yi + 7.0, -yi + 13.0, -yi + 19.0, -yi + 25.0] {
        for s in [-1.0, 1.0] {
            // pew ends butt into the side wall
            let [xa, xb] = minmax(s * 2.8, s * (xi + 0.1));
            inner.push(pew(cfg, xa, xb, yb, FLOOR));
        }
    }
    let body = union(&[vec![body.clone()], inner].concat()).translate(0.0, yc, zb);
    let walls_piece = union(&[vec![pad, body, gate, cwall, step], peb, flags, stones].concat());
    // roof
    let mut rng_r = Rng::new((seed + 1) as u64);
    let rw = Opening { kind: "round", u: 0.0, z0: hw + 4.0, w: 7.5, h: 7.5, ..Default::default() };
    let (roof, info) =
        gable_roof(cfg, d, w, hw, &mut rng_r, 50.0, "shingle", 2.6, 2.0, 2.4, "plank", Some(&[rw]), None, 3.0, None);
    let roof = roof.rotate(0.0, 0.0, 90.0);
    let r_top = info.ridge_top;
    let tp = 50.0_f64.to_radians().tan();
    let roof = &(&roof + &bellcote(cfg, -d / 2.0 + 3.6, r_top, tp)) + &cross_finial(cfg, d / 2.0 - 1.2, r_top);
    let roof = roof.translate(0.0, yc, zb);
    Ok(Built { pieces: vec![("walls", walls_piece), ("roof", roof)], info: Vec::new() })
}

/// One leaf of a pointed double door, swung 180 degrees open flat against the outer wall face
/// (face-local, wall at y = 0). It is the mirror image of its half of the arch about the jamb.
fn pointed_leaf(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, side: f64, gap: f64) -> Manifold {
    let y0 = cfg.pick(-1.0, -1.3);
    let half = &pointed_shape(cfg, u, z0, w, h, y0, 0.05, 0.0, None)
        ^ &(if side < 0.0 { bx(u - w, u, -5.0, 5.0, 0.0, 200.0) } else { bx(u, u + w, -5.0, 5.0, 0.0, 200.0) });
    // hinge jamb
    let xj = u + side * w / 2.0;
    let leaf = half.translate(-xj, 0.0, 0.0).mirror([1.0, 0.0, 0.0]).translate(xj + side * gap, 0.0, 0.0);
    let [x0, x1] = minmax(xj + side * gap, xj + side * (gap + w / 2.0));
    let sp = cfg.pick(2.3, 2.6);
    let grooves = arange(x0 + sp, x1 - 0.5, sp)
        .into_iter()
        .map(|x| bx(x - 0.17, x + 0.17, y0 - 0.1, y0 + 0.3, z0 - 1.0, z0 + h + 1.0))
        .collect::<Vec<_>>();
    let leaf = diff(&leaf, &grooves);
    let sh = cfg.fdm_min(0.9, 1.1);
    let straps =
        [z0 + 4.0, z0 + h * 0.55].into_iter().map(|z| bx(x0 + 0.3, x1 - 0.3, y0 - 0.3, -0.6, z, z + sh)).collect::<Vec<_>>();
    let ring = cyl_y(if side < 0.0 { x1 - 1.4 } else { x0 + 1.4 }, z0 + h * 0.42, 0.7, y0 - 0.6, y0 + 0.1, 16);
    union(&[vec![leaf, ring], straps].concat())
}

/// Pew facing +Y: a back board from the floor up, with the seat on a 45-degree wedge so the
/// whole thing prints without supports, and shaped end boards.
fn pew(cfg: &Cfg, x0: f64, x1: f64, y_back: f64, z_floor: f64) -> Manifold {
    let bt = cfg.fdm_min(0.9, 1.2);
    let (seat_z, back_top, sd) = (z_floor + 5.0, z_floor + 9.5, 3.2);
    let back = bx(x0, x1, y_back, y_back + bt, z_floor - 0.1, back_top);
    let seat = bx(x0, x1, y_back + bt - 0.05, y_back + bt + sd, seat_z - 0.8, seat_z);
    let wedge = prism(
        &[[y_back + bt - 0.05, seat_z - 0.8 - sd], [y_back + bt - 0.05, seat_z - 0.8], [y_back + bt + sd, seat_z - 0.8]],
        x0,
        x1,
    );
    let mut ends = Vec::new();
    for xe in [x0, x1 - bt] {
        let e = bx(xe, xe + bt, y_back - 0.2, y_back + bt + sd, z_floor - 0.1, seat_z + 0.6);
        let e = &e + &bx(xe, xe + bt, y_back - 0.2, y_back + bt + 0.6, seat_z, back_top + 0.6);
        ends.push(e);
    }
    union(&[vec![back, seat, wedge], ends].concat())
}

fn headstone(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, h: f64, t: f64, rot: f64) -> Manifold {
    let t = cfg.fdm_min(t, 1.6);
    let mut slab = &bx(-w / 2.0, w / 2.0, -t / 2.0, t / 2.0, z - 0.4, z + h - w / 2.0)
        + &cyl_y(0.0, z + h - w / 2.0, w / 2.0, -t / 2.0, t / 2.0, cfg.seg(40));
    // a little incised cross on the face
    if !cfg.fdm {
        slab = diff(
            &slab,
            &[
                bx(-0.2, 0.2, -t / 2.0 - 0.1, -t / 2.0 + 0.3, z + h - 4.6, z + h - 1.2),
                bx(-1.0, 1.0, -t / 2.0 - 0.1, -t / 2.0 + 0.3, z + h - 2.6, z + h - 2.2),
            ],
        );
    }
    let foot = bx(-w / 2.0 - 0.5, w / 2.0 + 0.5, -t / 2.0 - 0.6, t / 2.0 + 0.6, z - 0.3, z + 0.7);
    union(&[slab, foot]).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}

/// Little gable roof, ridge along Y, eaves at x = +-xh, underside at 45 degrees from the eave
/// up to the apex (prints without supports), top surface parallel.
fn gable_cap(xh: f64, y0: f64, y1: f64, zc: f64, th: f64) -> Manifold {
    let poly = vec![[-xh, zc], [0.0, zc + xh], [xh, zc], [xh, zc + th], [0.0, zc + xh + th], [-xh, zc + th]];
    // profile drawn in (y, z) -> rotate so it lies in (x, z)
    prism(&poly, y0, y1).rotate(0.0, 0.0, 90.0)
}

/// Bellcote straddling the front end of the ridge: a base block shaped to the roof slopes and
/// sunk into the slab, two posts, a yoke with the bell, and a little shingled gable cap.
fn bellcote(cfg: &Cfg, yb: f64, r_top: f64, tp: f64) -> Manifold {
    // base half-width (across the ridge)
    let bh = 4.8;
    // top of the base, clear of the ridge roll
    let zb = r_top + 2.4;
    let prof = vec![[-bh, r_top - bh * tp - 0.9], [0.0, r_top - 0.9], [bh, r_top - bh * tp - 0.9], [bh, zb], [-bh, zb]];
    let base = prism(&prof, yb - 3.0, yb + 3.0).rotate(0.0, 0.0, 90.0);
    // plinth drip course
    let base = &base + &bx(-bh - 0.4, bh + 0.4, yb - 3.4, yb + 3.4, zb - 0.9, zb);
    // post centre and half-width
    let (xp, pw) = (3.7, 1.0);
    // post tops / eave line of the cap
    let zc = zb + 11.0;
    let posts =
        [-1.0, 1.0].into_iter().map(|s| bx(s * xp - pw, s * xp + pw, yb - 1.2, yb + 1.2, zb - 0.1, zc + 1.6)).collect::<Vec<_>>();
    let yoke = bx(-xp, xp, yb - 0.8, yb + 0.8, zc - 1.3, zc + 0.2);
    let cap = gable_cap(xp + pw + 0.8, yb - 2.4, yb + 2.4, zc, 2.2);
    let finial = sphere(0.9, cfg.seg(16)).translate(0.0, yb, zc + xp + pw + 0.8 + 2.2 + 0.4);
    let bell_prof = vec![[0.0, 0.0], [2.15, 0.0], [2.0, 0.5], [1.45, 1.4], [1.25, 3.2], [0.85, 3.8], [0.0, 3.9]];
    let zbell = zc - 1.3 - 1.1 - 3.9;
    let bell = revolve(&section(&bell_prof), cfg.seg(48)).translate(0.0, yb, zbell);
    let lip = cyl(0.0, yb, zbell, 2.3, 0.5, cfg.seg(48));
    let hanger = cyl(0.0, yb, zbell + 3.6, cfg.r_haft(0.55), 1.6, 16);
    union(&[vec![base, yoke, cap, finial, bell, lip, hanger], posts].concat())
}

fn cross_finial(cfg: &Cfg, yc: f64, r_top: f64) -> Manifold {
    let a = cfg.fdm_min(1.2, 1.3);
    let post = bx(-a / 2.0, a / 2.0, yc - a / 2.0, yc + a / 2.0, r_top - 1.5, r_top + 9.0);
    let bar = bx(-2.6, 2.6, yc - a / 2.0, yc + a / 2.0, r_top + 5.6, r_top + 5.6 + a);
    let foot = bx(-1.6, 1.6, yc - 1.6, yc + 1.6, r_top - 1.0, r_top + 2.6);
    union(&[post, bar, foot])
}

/// Covered gate over the path: four posts, side tie beams with a coffin-rest bench each side,
/// plates across the passage, and a 45-degree shingled gable roof with its ridge across the path.
fn lychgate(cfg: &Cfg, yg: f64, xg: f64, zp: f64, pad_h: f64, rng: &mut Rng) -> Manifold {
    // half-depth of the roof (along the path) at the eaves
    let hd = 6.4;
    // roof half-length (across the path)
    let xr = xg + 3.6;
    let pw = 1.2;
    // posts at yg +- yp
    let yp = 3.6;
    let mut parts = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * xg, yg + sy * yp);
            parts.push(bx(x - pw, x + pw, y - pw, y + pw, pad_h - 0.3, zp + hd - yp + 0.5));
            // pad stone
            parts.push(bx(x - pw - 0.5, x + pw + 0.5, y - pw - 0.5, y + pw + 0.5, pad_h - 0.3, pad_h + 1.6));
        }
        let x = sx * xg;
        // side tie beam and knee braces (45 degrees) under it
        parts.push(bx(x - pw + 0.2, x + pw - 0.2, yg - yp, yg + yp, zp - 2.2, zp));
        for sy in [-1.0, 1.0] {
            let y = yg + sy * yp;
            parts.push(rod(v(x, y - sy * pw * 0.5, zp - 5.2), v(x, y - sy * 4.0, zp - 1.6), cfg.r_haft(0.55), cfg.seg(24)));
        }
        // coffin-rest bench between the posts on the inside face (solid, so no overhang)
        let [xb0, xb1] = minmax(x - sx * pw, x - sx * (pw + 3.0));
        parts.push(bx(xb0, xb1, yg - yp, yg + yp, pad_h - 0.3, pad_h + 6.4));
        parts.push(bx(
            xb0 - 0.4 * f64::from(sx > 0.0),
            xb1 + 0.4 * f64::from(sx < 0.0),
            yg - yp,
            yg + yp,
            pad_h + 6.4,
            pad_h + 7.2,
        ));
    }
    // plates across the passage, on the post heads
    for sy in [-1.0, 1.0] {
        let y = yg + sy * yp;
        parts.push(bx(-xg - pw, xg + pw, y - pw, y + pw, zp, zp + hd - yp + 0.4));
    }
    // roof slab: 45-degree underside from each eave to the apex
    let tv = T * 2.0_f64.sqrt();
    // blunt eave: a short horizontal soffit instead of a knife edge
    let sf = cfg.pick(0.9, 1.4);
    let poly = vec![
        [yg - hd, zp + sf],
        [yg - hd + sf, zp + sf],
        [yg, zp + hd],
        [yg + hd - sf, zp + sf],
        [yg + hd, zp + sf],
        [yg + hd, zp + tv],
        [yg, zp + hd + tv],
        [yg - hd, zp + tv],
    ];
    let slab = prism(&poly, -xr, xr);
    parts.push(slab);
    let p = 45.0_f64.to_radians();
    let sl = hd / p.cos();
    for s in [-1.0, 1.0] {
        let dir = v(0.0, -s * p.cos(), p.sin());
        let n = v(0.0, s * p.sin(), p.cos());
        let gx = dir.cross(n);
        let o = v(0.0, yg + s * hd, zp + tv);
        let rows = roof_rows(cfg, 2.0 * xr, sl, "shingle", rng, None);
        let half =
            if s > 0.0 { bx(-500.0, 500.0, yg, 500.0, -500.0, 500.0) } else { bx(-500.0, 500.0, -500.0, yg, -500.0, 500.0) };
        // rows stop short of the eave: no feather edge
        parts.push(
            &(&slope_xf(&rows, o, gx, dir, n) ^ &bx(-xr, xr, yg - hd + 0.7, yg + hd - 0.7, zp - 3.0, zp + hd + tv + 3.0)) ^ &half,
        );
    }
    parts.push(cyl_x(yg, zp + hd + tv - 0.2, 1.6, -xr - 0.4, xr + 0.4, cfg.seg(32)));
    // closed gable truss over each side tie beam: a plank infill triangle up into the roof slab,
    // with a proud king post
    for sx in [-1.0, 1.0] {
        let xo = sx * xg;
        let tri = prism(
            &[
                [yg - yp - pw, zp - 0.1],
                [yg + yp + pw, zp - 0.1],
                [yg + yp + pw, zp + hd - yp - pw + 0.4],
                [yg, zp + hd + 0.4],
                [yg - yp - pw, zp + hd - yp - pw + 0.4],
            ],
            xo - 0.6,
            xo + 0.6,
        );
        let tri = diff(
            &tri,
            &if !cfg.fdm {
                [yg - 2.4, yg + 2.4]
                    .into_iter()
                    .map(|y| bx(xo - 1.0, xo + 1.0, y - 0.17, y + 0.17, zp + 0.4, zp + hd + 1.0))
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            },
        );
        let king =
            bx(xo - 0.6 - 0.5 * f64::from(sx < 0.0), xo + 0.6 + 0.5 * f64::from(sx > 0.0), yg - 0.8, yg + 0.8, zp - 0.1, zp + hd);
        parts.extend([tri, king]);
    }
    union(&parts)
}

fn churchyard_wall(cfg: &Cfg, x0: f64, x1: f64, yc: f64, h: f64, pad_h: f64, rng: &mut Rng) -> Manifold {
    let t = T;
    let wall = bx(x0, x1, yc - t / 2.0, yc + t / 2.0, pad_h - 0.3, pad_h + h);
    let ce = cfg.pick(0.6, 1.1);
    let cap = hull(&[
        bx(x0, x1, yc - t / 2.0 - 0.4, yc + t / 2.0 + 0.4, pad_h + h, pad_h + h + ce),
        bx(x0, x1, yc - 0.3, yc + 0.3, pad_h + h + ce + 1.0, pad_h + h + ce + 1.01),
    ]);
    let l = x1 - x0;
    let mut tex = Vec::new();
    // stone courses on both faces
    for s in [-1.0, 1.0] {
        let st = stone_texture(l, pad_h, pad_h + h, rng, 0, [2.2, 2.8], [2.6, 4.6], 0.35, [0.15, 0.4], false, 0.0);
        if s < 0.0 {
            tex.push(st.translate((x0 + x1) / 2.0, yc - t / 2.0, 0.0));
        } else {
            tex.push(st.rotate(0.0, 0.0, 180.0).translate((x0 + x1) / 2.0, yc + t / 2.0, 0.0));
        }
    }
    union(&[vec![wall, cap], tex].concat())
}

/// Churchyard cross: a plain stone cross with chamfered arms on a two-step base.
fn stone_cross(x: f64, y: f64, z: f64) -> Manifold {
    let parts = vec![
        bx(x - 2.6, x + 2.6, y - 2.6, y + 2.6, z - 0.3, z + 1.2),
        bx(x - 1.8, x + 1.8, y - 1.8, y + 1.8, z + 1.1, z + 2.4),
        bx(x - 0.8, x + 0.8, y - 0.8, y + 0.8, z + 2.3, z + 13.0),
        bx(x - 3.0, x + 3.0, y - 0.8, y + 0.8, z + 9.0, z + 10.6),
    ];
    union(&parts)
}

/// Kerbed grave: a low stone kerb round a mounded plot, a small cross-headed marker at its head.
fn grave(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64) -> Manifold {
    let (l, w) = (9.0, 4.4);
    let kw = cfg.fdm_min(0.8, 1.1);
    let kerb = &bx(-w / 2.0, w / 2.0, -l / 2.0, l / 2.0, z - 0.3, z + 1.1)
        - &bx(-w / 2.0 + kw, w / 2.0 - kw, -l / 2.0 + kw, l / 2.0 - kw, z, z + 2.0);
    let mound = &sphere(1.0, cfg.seg(24)).scale(w / 2.0 - kw + 0.05, l / 2.0 - kw + 0.05, 1.2).translate(0.0, 0.0, z)
        ^ &bx(-w / 2.0 + kw - 0.05, w / 2.0 - kw + 0.05, -l / 2.0 + kw - 0.05, l / 2.0 - kw + 0.05, z - 0.3, z + 2.0);
    let mk =
        vec![bx(-0.6, 0.6, l / 2.0 - 1.2, l / 2.0, z - 0.3, z + 5.0), bx(-1.8, 1.8, l / 2.0 - 1.2, l / 2.0, z + 3.2, z + 4.3)];
    union(&[vec![kerb, mound], mk].concat()).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}

/// Clipped yew bush: a squat trunk under a dome of clustered foliage lumps.
fn yew(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![cone(x, y, z - 0.3, 1.2, 0.9, 3.0, cfg.seg(16))];
    for _ in 0..14 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(0.0, 2.6);
        let zz = z + 3.5 + rng.uniform(0.0, 3.5) * (1.0 - r / 3.4);
        let q = rng.uniform(1.3, 1.9);
        parts.push(sphere(q, cfg.seg(16)).translate(x + r * a.cos(), y + r * a.sin(), zz));
    }
    union(&parts)
}

/// Plank bench against an outer wall: a seat on three plank legs.
fn wall_bench(x: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let mut parts = vec![bx(x - 1.6, x + 1.6, y0, y1, z + 3.6, z + 4.6)];
    for y in [y0 + 0.4, (y0 + y1) / 2.0, y1 - 1.2] {
        parts.push(bx(x - 1.4, x + 1.4, y, y + 0.8, z - 0.3, z + 3.7));
    }
    union(&parts)
}

/// Hooped rain barrel at a back corner, with water standing in it.
fn rain_barrel(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let w = cfg.fdm_min(0.7, 1.1);
    let b = &cone(x, y, z - 0.3, 2.1, 2.3, 5.4, cfg.seg(32)) - &cyl(x, y, z + 1.0, 2.3 - w, 6.0, cfg.seg(32));
    let hoops = [0.9, 4.0]
        .into_iter()
        .map(|hz| {
            &cyl(x, y, z + hz, 2.25 + hz * 0.035, cfg.fdm_min(0.4, 0.7), cfg.seg(32)) - &cyl(x, y, z, 2.3 - w, 8.0, cfg.seg(32))
        })
        .collect::<Vec<_>>();
    let water = cyl(x, y, z + 1.0, 2.3 - w + 0.05, 3.4, cfg.seg(32));
    union(&[vec![b, water], hoops].concat())
}
