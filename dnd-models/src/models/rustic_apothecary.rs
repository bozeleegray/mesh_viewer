//! Healer's cottage, 2x2. Half-timber walls on a fieldstone plinth with a front door, shuttered side
//! windows and a stone-based three-sided bay window (bottles on two shelves) at the front; herb bundles dry on
//! poles under the front and west eaves; raised herb beds, stepping stones and a path in front; worktable,
//! cot and hearth with cauldron inside. Two pieces: cottage and a removable thatched roof.
use crate::geom::{linspace, v};
use crate::kits::rustic_village::{earth, ell};
use crate::kits::village::{
    FLOOR, Opening, arange, bx, ccw, cone, cyl, cylinder, diff, hull, prism, revolve, rod, section, sphere, union,
};
use crate::kits::village_walls::{floor_flags, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;
use std::f64::consts::PI;

const BAY_POLY: &[[f64; 2]] = &[[2.5, -8.9], [16.5, -8.9], [14.0, -14.0], [5.0, -14.0]];
/// door centre (keeps the open leaf in the footprint)
const DOOR_U: f64 = -6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 159;
    let mut rng = Rng::new(seed as u64);
    let (w, d, hw) = (40.0, 30.0, 36.0);
    let dy = 6.0;
    // earth base slab, textured in front of the house; herb beds and path left clear
    let slab = bx(-24.4, 24.4, -24.4, 24.4, 0.0, 2.0);
    let bed_l = [-23.0, -14.5, -23.5, -16.0];
    let bed_r = [-3.5, 23.0, -23.5, -16.0];
    let path = [-14.5, -3.5, -23.4, -9.0];
    let (cuts, adds) = earth(cfg, -23.4, 23.4, -23.4, -12.0, 2.0, &mut rng, &[bed_l, bed_r, path]);
    let slab = &diff(&slab, &cuts) + &union(&adds);
    // walls: door and bay on the front (bay opening cut below), shuttered side windows
    let faces = vec![
        ("front", vec![Opening { kind: "door", u: DOOR_U, z0: FLOOR, w: 11.0, h: 31.0, leaf: "left", ..Default::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 7.0, h: 9.0, shutters: true, ..Default::default() }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 7.0, h: 9.0, shutters: true, ..Default::default() }]),
        ("back", vec![Opening { kind: "window", u: 8.0, z0: 15.0, w: 7.0, h: 9.0, shutters: false, ..Default::default() }]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "timber", &mut rng, 6.0, 0.0, 2.4, 2.0).translate(0.0, dy, 0.0);
    // bay opening through the front wall
    let body = &body - &bx(3.0, 16.0, -10.0, -6.5, 13.0, 25.0);
    let shell = &union(&[slab, body]) - &floor_flags(w, d, FLOOR, &mut rng, 2.4, 4.6).translate(0.0, dy, 0.0);
    let mut parts = vec![shell, bay(cfg), dryers(cfg, &mut rng)];
    // front garden: raised beds and stepping stones along the path
    parts.push(bed(cfg, bed_l[0], bed_l[1], bed_l[2], bed_l[3], 3, 3, &mut rng));
    parts.push(bed(cfg, bed_r[0], bed_r[1], bed_r[2], bed_r[3], 2, 6, &mut rng));
    let rz = cfg.pick(0.5, 1.0);
    for [sx, sy] in [[-9.4, -21.3], [-8.6, -18.4], [-7.9, -15.6], [-7.2, -12.8], [-6.6, -10.4]] {
        parts.push(ell(cfg, sx, sy, 2.0, 2.0, 1.6, rz, 20));
    }
    // interior
    parts.extend([worktable(cfg), cot(cfg), hearth(cfg)]);
    // detail pass (#1755): a separate random stream, so the walls' textures keep their sequence
    let mut drng = Rng::new((seed + 7) as u64);
    parts.extend([
        drawer_chest(cfg, 14.4, 17.7, 0.5, 11.5, 8.6),
        wall_shelf(cfg, -3.6, 3.6, 18.6, FLOOR + 13.0),
        stool(cfg, 5.6, 11.6, 1.5, 4.5),
        washstand(cfg, 10.2, 12.0),
        rug(cfg, -6.5, 5.5, -2.0, 8.0),
        herb_basket(cfg, -7.2, 9.8, &mut drng),
    ]);
    let rp = cfg.r_haft(0.6);
    // drying pole across the room, ends in the walls
    parts.push(rod(v(-17.8, 4.0, 30.0), v(17.8, 4.0, 30.0), rp, cfg.seg(24)));
    parts.extend([-12.5, -7.5, -2.5, 2.5, 7.5].into_iter().map(|x| bundle(cfg, x, 4.0, 30.0 - rp * 0.5, &mut drng)));
    parts.extend([
        billet(-8.6, -4.2, 17.4, FLOOR + 0.9, 1.0, &mut drng),
        billet(-8.4, -4.0, 15.6, FLOOR + 0.9, 1.0, &mut drng),
        billet(-8.2, -4.4, 16.5, FLOOR + 2.4, 1.0, &mut drng),
    ]);
    parts.extend([water_butt(cfg, 22.1, -4.0, 2.2, 6.5, &mut drng), skep(cfg, 22.1, 15.8)]);
    let cottage = union(&parts);
    // removable thatch roof
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        52.0,
        "thatch",
        2.6,
        2.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("cottage", cottage), ("roof", roof.translate(0.0, dy, 0.0))], info: Vec::new() })
}

/// Extrude a plan polygon (x, y) from z0 to z1.
fn plan(poly: &[[f64; 2]], z0: f64, z1: f64) -> Manifold {
    Manifold::extrude(&section(&ccw(poly)), z1 - z0).translate(0.0, 0.0, z0)
}

/// Plan polygon moved inwards by d (mitred corners).
fn inset(poly: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let cs = section(&ccw(poly)).offset(-d, JoinType::Miter, 4.0, 0);
    cs.to_polygons().swap_remove(0)
}

/// Glass bottle standing on z: round body, narrow neck and a cork stopper.
fn bottle(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, stopper: bool) -> Manifold {
    let rn = cfg.pick(0.45, 0.6);
    let rs = cfg.pick(0.55, 0.7);
    let mut parts = vec![cyl(x, y, z - 0.05, r, h + 0.05, cfg.seg(32)), cyl(x, y, z + h - 0.05, rn, 1.05, 24)];
    if stopper {
        parts.push(cyl(x, y, z + h + 0.95, rs, cfg.pick(0.5, 1.0), 24));
    }
    union(&parts)
}

/// Square apothecary jar with a lid.
fn jar(x: f64, y: f64, z: f64) -> Manifold {
    union(&[bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.05, z + 2.6), bx(x - 1.1, x + 1.1, y - 1.1, y + 1.1, z + 2.55, z + 3.0)])
}

/// Move a face-local part (x along the edge p->q, y outwards, z up; origin at the edge midpoint) to the plan.
fn face_xf(m: &Manifold, p: [f64; 2], q: [f64; 2]) -> Manifold {
    let ang = (q[1] - p[1]).atan2(q[0] - p[0]).to_degrees();
    m.rotate(0.0, 0.0, ang).translate((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, 0.0)
}

/// Three-sided bay window on the ground: a stone base with joint grooves to z 13 (its top is the sill shelf),
/// a glazed frame to z 25 with mullions and a transom, bottles on the sill and on a second shelf at the transom
/// level, and a 45-degree lean-to roof up to the front wall. The glazed part is open to the room at the back.
fn bay(cfg: &Cfg) -> Manifold {
    let (zb, zt) = (13.0, 25.0);
    let mut base = plan(&BAY_POLY, 0.0, zb + 0.05);
    // resin-only horizontal joint grooves on the three outer faces
    if !cfg.fdm {
        let skin = &base - &plan(&inset(&BAY_POLY, 0.3), -1.0, zb + 1.0);
        let grooves =
            union(&arange(1.6, zb - 0.6, 3.2).into_iter().map(|z| bx(0.0, 20.0, -16.0, -6.0, z, z + 0.35)).collect::<Vec<_>>());
        base = &base - &(&grooves ^ &skin);
    }
    // glazed part: hollow frame, open at the back, ceiling under the roof
    let th = cfg.pick(1.2, 1.4);
    let outer = plan(&BAY_POLY, zb, zt);
    // inner front corners
    let mut ip = inset(&BAY_POLY, th);
    ip.sort_by(|p, q| p[1].total_cmp(&q[1]));
    let (fl, fr) = if ip[0][0] < ip[1][0] { (ip[0], ip[1]) } else { (ip[1], ip[0]) };
    // run the side line back to y = -7.5
    let ext = |c: [f64; 2], edge: [f64; 2]| [c[0] + edge[0] * (-7.5 - c[1]) / edge[1], -7.5];
    let zc = zt - cfg.pick(1.0, 1.2);
    let inner = plan(&[fl, fr, ext(fr, [2.5, 5.1]), ext(fl, [-2.5, 5.1])], zb, zc);
    let frame = &outer - &inner;
    // frame border around each pane
    let fb = cfg.pick(1.0, 1.2);
    let mw = cfg.fdm_min(0.8, 1.0);
    let mut cuts = Vec::new();
    let mut bars = Vec::new();
    let n = BAY_POLY.len();
    for i in [1, 2, 3] {
        let (p, q) = (BAY_POLY[i as usize], BAY_POLY[((i + 1) % n as i64) as usize]);
        let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        let hl = l / 2.0 - fb;
        cuts.push(face_xf(&bx(-hl, hl, -th - 0.5, 0.5, zb + fb, zt - fb), p, q));
        bars.push(face_xf(&bx(-mw / 2.0, mw / 2.0, -th - 0.1, -0.3, zb + fb - 0.1, zt - fb + 0.1), p, q));
        bars.push(face_xf(&bx(-hl - 0.1, hl + 0.1, -th - 0.1, -0.3, 19.0 - mw / 2.0, 19.0 + mw / 2.0), p, q));
    }
    let frame = &diff(&frame, &cuts) + &union(&bars);
    // second shelf at transom level (touches the glazing frame in front and the sides)
    let sh = cfg.fdm_min(0.6, 1.0);
    let shelf = bx(4.0, 15.0, -12.9, -9.0, 19.0 - sh, 19.0);
    // bottles on the sill and on the second shelf
    let mut items = Vec::new();
    let sill = vec![
        ("b", 6.3, -11.4, 1.0, 2.9),
        ("b", 8.0, -12.0, 0.8, 2.5),
        ("j", 9.9, -11.0, 0.0, 0.0),
        ("b", 11.7, -12.0, 1.1, 2.9),
        ("b", 13.2, -11.0, 0.9, 2.7),
        ("b", 7.4, -9.9, 1.3, 2.9),
        ("j", 12.0, cfg.pick(-9.9, -9.8), 0.0, 0.0),
        ("b", 10.0, -9.8, 0.9, 2.4),
        ("b", 5.9, -9.9, 0.8, 2.6),
    ];
    for (k, x, y, r, h) in sill.iter().copied() {
        items.push(if k == "j" { jar(x, y, zb) } else { bottle(cfg, x, y, zb, r, h, true) });
    }
    // FDM: the jar at y -9.8 and the 8.8 shelf bottle at y -11.5 clear what they only touched (bottle side / transom) (#507)
    for [x, y, r, h] in
        [[6.5, -11.0, 1.0, 3.0], [8.8, cfg.pick(-11.6, -11.5), 0.9, 2.6], [11.0, -11.0, 1.2, 3.2], [13.0, -11.4, 0.8, 2.8]]
    {
        items.push(bottle(cfg, x, y, 19.0, r, h, true));
    }
    // lean-to roof: hull of the plan outline at the glazed top and a strip against the wall at z 30
    let roof = hull(&[plan(&BAY_POLY, zt - 0.1, zt), bx(2.5, 16.5, -9.2, -8.9, 30.0, 30.01)]);
    union(&[vec![base, frame, shelf, roof], items].concat())
}

/// Herb bundle hung from a pole at height zt: cord, tied band and an inverted bunch with stem grooves.
fn bundle(cfg: &Cfg, x: f64, y: f64, zt: f64, rng: &mut Rng) -> Manifold {
    let s = rng.uniform(0.9, 1.15);
    let l = rng.uniform(3.5, 4.5);
    let zc = zt - 1.2;
    // FDM: 18 segments, so no cord edge runs along the line where the 1.0 mm cord meets the pole surface (#507)
    let cord = rod(v(x, y, zt), v(x, y, zt - 1.0), cfg.r_haft(0.45), if cfg.fdm { 18 } else { cfg.seg(24) });
    let band = cyl(x, y, zt - 1.5, 0.9, cfg.fdm_min(0.6, 1.0), 24);
    let small = ell(cfg, x, y, zc, 0.8, 0.8, 0.8, 16);
    let (rx, ry, rz) = (1.6 * s, 1.2 * s, 1.0 * s);
    let big = ell(cfg, x, y, zc - l, rx, ry, rz, 20);
    let mut bunch = hull(&[small, big]);
    if !cfg.fdm {
        let g = union(
            &[0.0, 120.0, 240.0].into_iter().map(|a| bx(0.82, 2.0, -0.1, 0.1, -3.0, 3.0).rotate(0.0, 0.0, a)).collect::<Vec<_>>(),
        )
        .scale(rx, ry, 1.0);
        bunch = &bunch - &g.translate(x, y, zc - l);
    }
    union(&[cord, band, bunch])
}

/// Iron L bracket: an arm from the wall under the pole and an upstand beyond it, 0.8 mm thick (1.0 FDM).
fn bracket(cfg: &Cfg, x: f64, y_wall: f64, y_pole: f64, zp: f64, rp: f64) -> Manifold {
    let bt = cfg.fdm_min(0.8, 1.0);
    let bw = cfg.fdm_min(1.0, 1.2);
    let sgn = if y_pole < y_wall { -1.0 } else { 1.0 };
    let y_out = y_pole + sgn * (rp + bt - 0.1);
    let arm = bx(x - bw / 2.0, x + bw / 2.0, y_wall.min(y_out), y_wall.max(y_out), zp - rp - bt + 0.1, zp - rp + 0.1);
    let up = bx(
        x - bw / 2.0,
        x + bw / 2.0,
        (y_pole + sgn * (rp - 0.1)).min(y_out),
        (y_pole + sgn * (rp - 0.1)).max(y_out),
        zp - rp - bt + 0.1,
        zp + 0.3,
    );
    union(&[arm, up])
}

/// Drying poles under the eaves: a long pole along the front wall and a short one on the west end wall,
/// each on iron brackets with hanging herb bundles.
fn dryers(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rp = cfg.r_haft(0.6);
    let zp = 32.6;
    let mut parts = Vec::new();
    let yp = -10.8;
    parts.push(rod(v(-19.0, yp, zp), v(19.0, yp, zp), rp, cfg.seg(24)));
    for x in [-17.0, 0.0, 17.0] {
        parts.push(bracket(cfg, x, -9.3, yp, zp, rp));
    }
    let (door_lo, door_hi) = (DOOR_U - 5.5, DOOR_U + 5.5);
    let xs = {
        let mut list = Vec::new();
        for x in linspace(-18.5, 18.5, 13) {
            if !(door_lo - 0.4 < x && x < door_hi + 0.4) {
                list.push(x);
            }
        }
        list
    };
    for x in xs[..9].iter().copied() {
        parts.push(bundle(cfg, x, yp, zp - rp * 0.5, rng));
    }
    // short pole on the west end wall (outer face x = -20), bundles over the clear stretch of wall
    let xe = -21.8;
    parts.push(rod(v(xe, 12.0, zp - 1.6), v(xe, 20.0, zp - 1.6), rp, cfg.seg(24)));
    for y in [12.5, 19.5] {
        parts.push(bracket_end(cfg, y, -20.3, xe, zp - 1.6, rp));
    }
    for y in [13.5, 16.0, 18.5] {
        parts.push(bundle(cfg, xe, y, zp - 1.6 - rp * 0.5, rng));
    }
    union(&parts)
}

/// Bracket for the west-end pole: the arm runs along -x from the wall to the pole.
fn bracket_end(cfg: &Cfg, y: f64, x_wall: f64, x_pole: f64, zp: f64, rp: f64) -> Manifold {
    let bt = cfg.fdm_min(0.8, 1.0);
    let bw = cfg.fdm_min(1.0, 1.6);
    let x_out = x_pole - (rp + bt - 0.1);
    let arm = bx(x_out, x_wall, y - bw / 2.0, y + bw / 2.0, zp - rp - bt + 0.1, zp - rp + 0.1);
    let up = bx(x_out, x_pole - (rp - 0.1), y - bw / 2.0, y + bw / 2.0, zp - rp - bt + 0.1, zp + 0.3);
    union(&[arm, up])
}

/// Herb plant rooted in soil at z: a mound of leaf blobs, an upright herb with leaf clusters, or a
/// flowering herb (upright with a flower on each tip).
fn plant(cfg: &Cfg, kind: f64, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    if kind == 0.0 {
        for _ in 0..rng.integers(3, 6) {
            let r = rng.uniform(0.9, 1.4);
            parts.push(ell(
                cfg,
                x + rng.uniform(-0.8, 0.8),
                y + rng.uniform(-0.6, 0.6),
                z - 0.2,
                r,
                r,
                rng.uniform(1.0, 1.8),
                16,
            ));
        }
        return union(&parts);
    }
    let n = rng.integers(3, 5);
    let a0 = rng.uniform(0.0, 6.28);
    for k in 0..n {
        let a = a0 + 2.0 * PI * k as f64 / n as f64;
        let sp = rng.uniform(0.5, 0.9);
        let h = rng.uniform(3.0, 5.0);
        let top = v(x + sp * a.cos(), y + sp * a.sin(), z + h);
        parts.push(rod(v(x + 0.15 * a.cos(), y + 0.15 * a.sin(), z - 0.2), top, cfg.r_haft(0.5), cfg.seg(24)));
        parts.push(ell(cfg, top[0], top[1], top[2], 0.8, 0.8, 0.7, 14));
        if kind == 2.0 {
            let rf = cfg.pick(0.6, 0.8);
            parts.push(sphere(rf, cfg.seg(16)).translate(top[0], top[1], top[2] + 0.6));
        }
    }
    union(&parts)
}

/// Raised herb bed: plank sides with a seam groove, corner posts, soil and plants.
fn bed(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rows: i64, per_row: i64, rng: &mut Rng) -> Manifold {
    let t = cfg.fdm_min(1.2, 1.4);
    let (z0, zt, zs) = (FLOOR, 6.5, 5.8);
    let mut planks = &bx(x0, x1, y0, y1, z0 - 0.1, zt) - &bx(x0 + t, x1 - t, y0 + t, y1 - t, z0 - 1.0, zt + 1.0);
    if !cfg.fdm {
        let seam = &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, 4.1, 4.4) - &bx(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, 3.0, 5.0);
        planks = &planks - &seam;
    }
    let posts = [[x0, 1.0], [x1, -1.0]]
        .into_iter()
        .flat_map(|[b0, s0]| {
            [[y0, 1.0], [y1, -1.0]].into_iter().map(move |[c0, s1]| {
                bx(b0.min(b0 + 1.4 * s0), b0.max(b0 + 1.4 * s0), c0.min(c0 + 1.4 * s1), c0.max(c0 + 1.4 * s1), z0 - 0.1, 7.3)
            })
        })
        .collect::<Vec<_>>();
    let soil = bx(x0 + t - 0.05, x1 - t + 0.05, y0 + t - 0.05, y1 - t + 0.05, z0 - 0.1, zs);
    let (cuts, adds) = earth(cfg, x0 + t, x1 - t, y0 + t, y1 - t, zs, rng, &[]);
    let soil = diff(&soil, &cuts);
    let mut plants = Vec::new();
    let mut k = 0;
    for r in 0..rows {
        let yy = y0 + t + (y1 - y0 - 2.0 * t) * (r as f64 + 0.5) / rows as f64;
        for c in 0..per_row {
            let xx = x0 + t + (x1 - x0 - 2.0 * t) * (c as f64 + 0.5) / per_row as f64;
            plants.push(plant(cfg, (k % 3) as f64, xx + rng.uniform(-0.2, 0.2), yy + rng.uniform(-0.2, 0.2), zs - 0.05, rng));
            k += 1;
        }
    }
    union(&[vec![planks, soil], adds, posts, plants].concat())
}

/// Worktable against the west inner wall with mortar and pestle, bottles and an open book.
fn worktable(cfg: &Cfg) -> Manifold {
    let tt = cfg.fdm_min(1.2, 1.4);
    let tz = FLOOR + 9.0;
    let (x0, x1, y0, y1) = (-17.7, -9.0, 3.0, 11.0);
    let mut parts = vec![bx(x0, x1, y0, y1, tz - tt, tz)];
    for x in [x0 + 0.4, x1 - 1.6] {
        for y in [y0 + 0.4, y1 - 1.6] {
            parts.push(bx(x, x + 1.2, y, y + 1.2, FLOOR - 0.2, tz - tt + 0.05));
        }
    }
    // mortar and pestle
    let (mx, my) = (-14.5, 9.2);
    let mr = cfg.pick(1.4, 1.8);
    let mortar = &cyl(mx, my, tz - 0.05, mr, 1.65, 32) - &cyl(mx, my, tz + 0.65, 0.8, 1.5, 32);
    parts.push(mortar);
    parts.push(rod(v(mx - 0.2, my, tz + 0.8), v(mx + 1.3, my + 0.6, tz + 4.0), cfg.fdm_min(0.45, 0.6), cfg.seg(24)));
    for [bx_, by, r, h] in [[-11.0, 9.0, 0.9, 3.0], [-12.5, 6.2, 1.1, 3.6], [-10.0, 6.0, 0.8, 2.6]] {
        parts.push(bottle(cfg, bx_, by, tz, r, h, true));
    }
    // open book: two thin pages tilted +-8 degrees about the spine
    let bt = cfg.fdm_min(0.6, 1.0);
    let (bx_, by) = (-15.3, 5.0);
    for s in [-1.0, 1.0] {
        let page = if s > 0.0 { bx(0.0, 2.4, -1.6, 1.6, 0.0, bt) } else { bx(-2.4, 0.0, -1.6, 1.6, 0.0, bt) };
        parts.push(page.rotate(0.0, -8.0 * s, 0.0).translate(bx_, by, tz - 0.05));
    }
    union(&parts)
}

/// Cot against the back wall: frame, mattress, headboard and pillow.
fn cot(cfg: &Cfg) -> Manifold {
    let f = cfg.fdm_min(0.2, 0.3);
    let z = FLOOR;
    let frame = bx(4.0, 17.6, 14.5, 18.7, z - 0.1, z + 4.0);
    let mat = bx(4.0 + f, 17.6 - f, 14.5 + f, 18.7 - f, z + 3.9, z + 5.2);
    let head = bx(cfg.pick(16.4, 16.0), 17.6, 14.5, 18.7, z + 3.9, z + 7.2);
    let pillow = &ell(cfg, 15.0, 16.6, z + 5.2, 1.8, 1.6, 0.9, 20) ^ &bx(10.0, 20.0, 10.0, 20.0, z + 5.1, z + 8.0);
    union(&[frame, mat, head, pillow])
}

/// Hearth ring with ash, and a cauldron on three stubby feet.
fn hearth(cfg: &Cfg) -> Manifold {
    let (hx, hy) = (-13.0, 16.0);
    let ring = &cyl(hx, hy, FLOOR - 0.2, cfg.pick(3.5, 3.7), 1.2, cfg.seg(48)) - &cyl(hx, hy, FLOOR + 0.3, 2.6, 2.0, cfg.seg(48));
    let ash = cyl(hx, hy, FLOOR - 0.2, 2.7, 0.5, cfg.seg(32));
    let wall = cfg.pick(0.7, 1.2);
    let zc = FLOOR + 3.4;
    let r = 2.2;
    let pot = &sphere(r, cfg.seg(40)).translate(hx, hy, zc) ^ &bx(hx - 5.0, hx + 5.0, hy - 5.0, hy + 5.0, zc - 3.0, zc + 0.9);
    let ri = r - wall;
    let hollow = &sphere(ri, cfg.seg(40)).translate(hx, hy, zc) + &cyl(hx, hy, zc, ri * 0.9, 3.0, cfg.seg(32));
    let pot = &pot - &hollow;
    let feet = [0.5_f64, 2.6, 4.7]
        .into_iter()
        .map(|a| {
            rod(
                v(hx + 1.3 * a.cos(), hy + 1.3 * a.sin(), zc - 1.6),
                v(hx + 1.5 * a.cos(), hy + 1.5 * a.sin(), FLOOR + 0.3),
                cfg.r_haft(0.5),
                cfg.seg(24),
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![ring, ash, pot], feet].concat())
}

/// Split firewood billet along X: a faceted (heptagonal) bar, turned at random about its axis.
fn billet(x0: f64, x1: f64, y: f64, zc: f64, r: f64, rng: &mut Rng) -> Manifold {
    cylinder(x1 - x0, r, r, 7).rotate(0.0, 0.0, rng.uniform(0.0, 51.0)).rotate(0.0, 90.0, 0.0).translate(x0, y, zc)
}

/// Square apothecary jar for the detail-pass shelves: as _jar, with a 1.0 mm lid on FDM (the 0.45 mm lid
/// overhang reads as a thin feature there).
fn lidded_jar(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let lh = cfg.pick(0.45, 1.0);
    union(&[
        bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.05, z + 2.6),
        bx(x - 1.1, x + 1.1, y - 1.1, y + 1.1, z + 2.55, z + 2.55 + lh),
    ])
}

/// Apothecary chest of small drawers against the east wall (front at x = x0, facing -x): a carcass, an
/// overhanging top, a 3 x 3 grid of drawer fronts (joints cut on resin) with knobs, and jars on top.
fn drawer_chest(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, h: f64) -> Manifold {
    let tt = cfg.fdm_min(0.8, 1.5);
    // FDM: flush top, an overhanging lip reads thin at its corners
    let ov = cfg.pick(0.4, 0.0);
    let parts =
        vec![bx(x0, x1, y0, y1, FLOOR - 0.2, FLOOR + h), bx(x0 - ov, x1, y0 - ov, y1 + ov, FLOOR + h - 0.05, FLOOR + h + tt)];
    let mut cuts = Vec::new();
    let (ny, nz) = (3, 3);
    let zb = FLOOR + 0.8;
    let (dy, dz) = ((y1 - y0 - 0.8) / ny as f64, (h - 1.4) / nz as f64);
    if !cfg.fdm {
        for i in 1..ny {
            let yy = y0 + 0.4 + i as f64 * dy;
            cuts.push(bx(x0 - 0.3, x0 + 0.3, yy - 0.175, yy + 0.175, zb, zb + nz as f64 * dz));
        }
        for k in 0..nz + 1 {
            let zz = zb + k as f64 * dz;
            cuts.push(bx(x0 - 0.3, x0 + 0.3, y0 + 0.4, y1 - 0.4, zz - 0.175, zz + 0.175));
        }
    }
    let kr = cfg.pick(0.45, 0.6);
    let knobs = (0..ny)
        .flat_map(|i| {
            (0..nz).map(move |k| ell(cfg, x0 - 0.2, y0 + 0.4 + (i as f64 + 0.5) * dy, zb + (k as f64 + 0.5) * dz, kr, kr, kr, 12))
        })
        .collect::<Vec<_>>();
    let zt = FLOOR + h + tt;
    let xm = (x0 + x1) / 2.0 - 0.2;
    let goods = vec![
        lidded_jar(cfg, xm, y0 + 1.8, zt),
        bottle(cfg, xm, (y0 + y1) / 2.0, zt, 0.8, 2.4, true),
        lidded_jar(cfg, xm, y1 - 1.8, zt),
        bottle(cfg, xm - 0.4, (y0 + y1) / 2.0 + 2.1, zt, 0.6, 1.8, false),
    ];
    union(&[vec![diff(&union(&parts), &cuts)], knobs, goods].concat())
}

/// Plank shelf on the back wall (inner face y_wall, room at -y) on two brackets, with two jars and two
/// bottles.
fn wall_shelf(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, z: f64) -> Manifold {
    let st = cfg.fdm_min(0.9, 1.4);
    let dp = 2.4;
    let mut parts = vec![bx(x0, x1, y_wall - dp, y_wall + 0.1, z - st, z)];
    parts.extend([x0 + 0.9, x1 - 0.9].into_iter().map(|x| {
        prism(
            &[[y_wall + 0.05, z - st + 0.05], [y_wall - dp + 0.4, z - st + 0.05], [y_wall + 0.05, z - 3.0]],
            x - cfg.fdm_min(0.4, 0.5),
            x + cfg.fdm_min(0.4, 0.5),
        )
    }));
    let ym = y_wall - dp / 2.0;
    parts.extend([
        lidded_jar(cfg, x0 + 1.4, ym, z),
        bottle(cfg, x0 + 3.6, ym, z, 0.8, 2.6, true),
        lidded_jar(cfg, x1 - 3.4, ym, z),
        bottle(cfg, x1 - 1.3, ym, z, 0.7, 2.0, true),
    ]);
    union(&parts)
}

/// Three-legged stool: a round seat on splayed legs.
fn stool(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let st = cfg.fdm_min(0.9, 1.2);
    let seat = cyl(x, y, FLOOR + h - st, r, st, 24);
    let legs = [0.3_f64, 2.4, 4.5]
        .into_iter()
        .map(|a| {
            rod(
                v(x + 0.8 * r * a.cos(), y + 0.8 * r * a.sin(), FLOOR + h - st + 0.2),
                v(x + 1.1 * r * a.cos(), y + 1.1 * r * a.sin(), FLOOR - 0.2),
                cfg.r_haft(0.5),
                cfg.seg(24),
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![seat], legs].concat())
}

/// Square washstand: a top on four legs with a low shelf, a basin (hollow on resin) and an ewer.
fn washstand(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let h = 7.0;
    let tt = cfg.fdm_min(0.9, 1.2);
    let a = 1.6;
    let mut parts = vec![
        bx(x - a, x + a, y - a, y + a, FLOOR + h - tt, FLOOR + h),
        bx(x - a + 0.4, x + a - 0.4, y - a + 0.4, y + a - 0.4, FLOOR + 1.6, FLOOR + 1.6 + tt),
    ];
    parts.extend([-1.0, 1.0].into_iter().flat_map(|sx| {
        [-1.0, 1.0].into_iter().map(move |sy| {
            bx(
                x + sx * (a - 0.5) - 0.5,
                x + sx * (a - 0.5) + 0.5,
                y + sy * (a - 0.5) - 0.5,
                y + sy * (a - 0.5) + 0.5,
                FLOOR - 0.2,
                FLOOR + h - tt + 0.05,
            )
        })
    }));
    let zt = FLOOR + h;
    // basin rim stays inside the top (half-width a = 1.6)
    let (bx_, by) = (x - 0.2, y - 0.2);
    let mut basin = cone(bx_, by, zt - 0.05, cfg.pick(1.2, 1.35), cfg.pick(1.35, 1.35), cfg.pick(0.9, 1.1), 32);
    if !cfg.fdm {
        basin = &basin - &cone(bx_, by, zt + 0.35, 0.7, 0.75, 1.0, 32);
    }
    let prof = vec![[0.0, 0.0], [0.6, 0.0], [0.75, 0.9], [0.45, 1.8], [0.55, 2.4], [0.0, 2.4]];
    let ewer = revolve(&section(&prof), cfg.seg(24)).translate(x + 0.9, y + 0.9, zt - 0.05);
    union(&[parts, vec![basin, ewer]].concat())
}

/// Woven rug on the floor: a slab sunk into the flag joints under it, with a border groove on resin.
fn rug(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let mut rug = bx(x0, x1, y0, y1, FLOOR - 0.5, FLOOR + cfg.pick(0.45, 0.8));
    if !cfg.fdm {
        let g = &bx(x0 + 0.9, x1 - 0.9, y0 + 0.9, y1 - 0.9, FLOOR + 0.25, FLOOR + 1.0)
            - &bx(x0 + 1.25, x1 - 1.25, y0 + 1.25, y1 - 1.25, FLOOR, FLOOR + 2.0);
        rug = &rug - &g;
    }
    rug
}

/// Low round basket heaped with cut herbs: a flared body with a rolled rim and a cluster of leafy lumps.
fn herb_basket(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let (r, h) = (1.8, 2.4);
    let body = cone(x, y, FLOOR - 0.2, r - 0.2, r, h + 0.2, 28);
    let rim = cyl(x, y, FLOOR + h - cfg.pick(0.8, 1.2), r + 0.35, cfg.pick(0.8, 1.2), 28);
    let heap = (0..6)
        .map(|_| {
            ell(
                cfg,
                x + rng.uniform(-0.7, 0.7),
                y + rng.uniform(-0.7, 0.7),
                FLOOR + h + rng.uniform(-0.1, 0.4),
                0.9,
                0.8,
                0.7,
                12,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![body, rim], heap].concat())
}

/// Water butt against a wall: a tapered coopered body with two hoops, stave joints that run out at the
/// rim (resin), and the water standing 0.6 mm below a 1.0 mm rim.
fn water_butt(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64, rng: &mut Rng) -> Manifold {
    let body = cone(x, y, 1.8, r - 0.2, r, h, cfg.seg(40));
    let zt = 1.8 + h;
    let wall = cfg.pick(1.0, 1.3);
    let mut body = &body - &cyl(x, y, zt - 0.6, r - wall, 1.0, cfg.seg(40));
    if !cfg.fdm {
        body = diff(
            &body,
            &(0..14)
                .map(|k| {
                    &bx(-0.12, 0.12, -r - 1.0, 0.0, 0.5, h + 1.0)
                        .rotate(0.0, 0.0, 360.0 * k as f64 / 14.0 + rng.uniform(-4.0, 4.0))
                        .translate(x, y, 1.8)
                        ^ &(&cyl(x, y, 1.0, r + 1.0, h + 2.0, 40) - &cyl(x, y, 0.0, r - 0.5, h + 4.0, 40))
                })
                .collect::<Vec<_>>(),
        );
    }
    let hb = cfg.fdm_min(0.7, 1.0);
    let hoops = [1.0, h - 1.8]
        .into_iter()
        .map(|zc| cyl(x, y, 1.8 + zc, r - 0.2 + 0.2 * zc / h + 0.3, hb, cfg.seg(40)))
        .collect::<Vec<_>>();
    union(&[vec![body], hoops].concat())
}

/// Straw bee skep on a plank stand: a dome of stacked coil rolls, a knob on top and an entrance notch
/// facing +x.
fn skep(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let st = cfg.fdm_min(1.0, 1.2);
    let zs = 2.0 + 3.6;
    let mut stand = vec![bx(x - 1.9, x + 1.9, y - 1.9, y + 1.9, zs - st, zs)];
    stand.extend([-1.0, 1.0].into_iter().flat_map(|sx| {
        [-1.0, 1.0].into_iter().map(move |sy| {
            bx(x + sx * 1.3 - 0.5, x + sx * 1.3 + 0.5, y + sy * 1.3 - 0.5, y + sy * 1.3 + 0.5, 1.8, zs - st + 0.05)
        })
    }));
    let mut coils = Vec::new();
    let mut z = zs + 0.45;
    for rk in [1.75, 1.7, 1.55, 1.3, 0.95, 0.55] {
        coils.push(ell(cfg, x, y, z, rk, rk, 0.55, 28));
        z += 0.75;
    }
    coils.push(cyl(x, y, zs - 0.05, 1.65, 0.5, 28));
    let knob = ell(cfg, x, y, z - 0.2, 0.45, 0.45, 0.45, 12);
    let skep = &union(&[coils, vec![knob]].concat()) - &bx(x + 0.8, x + 2.5, y - 0.6, y + 0.6, zs - 0.1, zs + 0.9);
    union(&[stand, vec![skep]].concat())
}
