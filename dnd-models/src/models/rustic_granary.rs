//! Small clapboard grain store raised on four mushroom staddle stones on a packed-earth pad.
//! Two oak bearers rest on the stone caps and carry the floor. A ladder climbs to the single door
//! in the front wall (leaf swung open). Inside: a planked grain bin heaped with grain and a row of
//! tied sacks. Small vents under the eaves. Two pieces: the body (pad, staddles, granary) and the
//! removable 50-degree shingle roof, which carries a ridge finial at each end.
use crate::geom::v;
use crate::kits::rustic_village::door;
use crate::kits::village::{FLOOR, Opening, T, arange, bevel_plate, bx, cone, cyl, cyl_y, diff, rod, sphere, union};
use crate::kits::village_walls::{floorboards, gable_roof, planks, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 149;
    let mut rng = Rng::new(seed as u64);
    let (w, d) = (38.0, 31.0);
    // body pushed back so the ladder fits in front of it
    let yc = 3.5;
    let hw = 35.0;
    let pad_h = 1.6;
    // earth pad half-size
    let p = 24.0;
    // packed-earth pad: bevelled plate with pebbles and a worn path to the ladder foot
    let pad = bevel_plate(-p, p, -p, p, pad_h, 0.6);
    let mut peb = Vec::new();
    for _ in 0..26 {
        let (px, py) = (rng.uniform(-p + 2.5, p - 2.5), rng.uniform(-p + 2.5, p - 2.5));
        let r = rng.uniform(0.7, 1.3);
        peb.push(
            sphere(1.0, cfg.seg(16))
                .scale(r * rng.uniform(1.0, 1.6), r, r * 0.55)
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(px, py, pad_h - 0.15),
        );
    }
    // shallow ruts of a worn path (resin only: too fine for FDM)
    let mut path = Vec::new();
    if !cfg.fdm {
        for x in [-11.0, -5.0] {
            path.push(bx(x - 0.4, x + 0.4, -p + 1.0, yc - d / 2.0, pad_h - 0.3, pad_h + 1.0));
        }
    }
    let pad = diff(&union(&[vec![pad.clone()], peb].concat()), &path);
    // staddle stones and the two bearers on their caps
    let (sx, sy) = (w / 2.0 - 4.5, d / 2.0 - 3.5);
    let (mut stones, z_cap) = (Vec::new(), 0.0);
    for x in [-sx, sx] {
        for y in [-sy, sy] {
            let (st, _) = staddle(cfg, x, y + yc, pad_h, &mut rng);
            stones.push(st);
        }
    }
    let bh = 2.6;
    // underside of the granary floor slab
    let zf = z_cap + bh;
    let mut bearers = Vec::new();
    for y in [-sy, sy] {
        let mut b = bx(-w / 2.0 - 1.6, w / 2.0 + 1.6, y + yc - 1.7, y + yc + 1.7, z_cap - 0.1, zf + 0.1);
        // adze marks along the bearer faces
        if !cfg.fdm {
            b = diff(
                &b,
                &arange(-w / 2.0, w / 2.0, 4.3)
                    .into_iter()
                    .map(|x| bx(x, x + 0.4, y + yc - 2.5, y + yc + 2.5, z_cap + 0.8, zf - 0.8))
                    .collect::<Vec<_>>(),
            );
        }
        bearers.push(b);
    }
    // joist ends showing under the floor between the bearers, front and back
    let joists = [-w / 4.0, 0.0, w / 4.0]
        .into_iter()
        .map(|x| bx(x - 1.0, x + 1.0, -d / 2.0 + yc - 0.5, d / 2.0 + yc + 0.5, zf - 1.8, zf + 0.1))
        .collect::<Vec<_>>();
    // granary body: clapboard walls, door on the front, eave vents on every face
    let (du, dw) = (-8.0, 13.0);
    let vent = |u: f64| Opening { kind: "window", u, z0: 26.0, w: 6.0, h: 4.5, shutters: false, ..Default::default() };
    let faces = vec![
        ("front", vec![door(du, dw, 30.0, Some("right")), vent(11.0)]),
        ("back", vec![vent(-9.0), vent(9.0)]),
        ("left", vec![vent(0.0)]),
        ("right", vec![vent(0.0)]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "plank", &mut rng, 0.0, 0.0, 2.4, 2.0);
    let body = &body - &floorboards(w, d, FLOOR, 2.4, 3.0);
    // grain bin in the back-left corner: plank partitions and a heap of grain
    let (xi, yi) = (-w / 2.0 + T, d / 2.0 - T);
    // bin's open corner
    let (bx_, by) = (-3.0, d / 2.0 - T - 12.0);
    let pt = cfg.fdm_min(1.0, 1.2);
    let hb = 11.0;
    // corner post
    let bin = vec![
        planks(xi - 0.1, bx_, FLOOR - 0.1, FLOOR + hb, -pt / 2.0, pt / 2.0, false, 2.6, 0.3).translate(0.0, by, 0.0),
        planks(by, yi + 0.1, FLOOR - 0.1, FLOOR + hb, -pt / 2.0, pt / 2.0, false, 2.6, 0.3)
            .rotate(0.0, 0.0, 90.0)
            .translate(bx_, 0.0, 0.0),
        bx(bx_ - 1.0, bx_ + 1.0, by - 1.0, by + 1.0, FLOOR - 0.1, FLOOR + hb + 1.5),
    ];
    let heap_c = [(xi + bx_) / 2.0, (by + yi) / 2.0];
    let heap = sphere(1.0, cfg.seg(48)).scale((bx_ - xi) / 2.0 + 0.4, (yi - by) / 2.0 + 0.4, hb - 1.5).translate(
        heap_c[0],
        heap_c[1],
        FLOOR + 2.0,
    );
    let mut heap = &heap ^ &bx(xi - 0.05, bx_ - 0.05, by + 0.05, yi + 0.05, FLOOR - 0.1, FLOOR + 30.0);
    // grain texture: tiny dimples on the heap
    if !cfg.fdm {
        let mut dims = Vec::new();
        for _ in 0..40 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let (ex, ey) = ((bx_ - xi) / 2.0 * r * a.cos(), (yi - by) / 2.0 * r * a.sin());
            let ez = FLOOR + 2.0 + (hb - 1.5) * (1.0 - r * r).max(0.0).sqrt();
            dims.push(sphere(0.35, 12).translate(heap_c[0] + ex, heap_c[1] + ey, ez));
        }
        heap = diff(&heap, &dims);
    }
    // a scoop stuck in the heap
    let scoop = rod(
        v(heap_c[0] + 2.0, heap_c[1] - 2.0, FLOOR + hb - 2.0),
        v(heap_c[0] + 5.5, heap_c[1] - 5.5, FLOOR + hb + 4.0),
        cfg.r_haft(0.55),
        cfg.seg(24),
    );
    // sacks along the right wall and one by the door
    let mut rng_s = Rng::new((seed + 3) as u64);
    let mut sacks = [[w / 2.0 - T - 3.4, 8.0], [w / 2.0 - T - 3.4, 2.4], [w / 2.0 - T - 3.4, -3.2], [w / 2.0 - T - 8.8, 5.0]]
        .into_iter()
        .map(|[x, y]| grain_sack(cfg, x, y, FLOOR, &mut rng_s, 0.0))
        .collect::<Vec<_>>();
    sacks.push(grain_sack(cfg, w / 2.0 - T - 3.6, 5.2, FLOOR + 6.2, &mut rng_s, 8.0));
    let body = union(&[vec![body.clone(), heap, scoop], bin, sacks].concat()).translate(0.0, yc, zf);
    // ladder from the pad up to the door threshold
    let y_wall = yc - d / 2.0;
    let z_top = zf + FLOOR - 0.4;
    let yb0 = y_wall - 8.5;
    let rr = cfg.r_haft(0.65);
    let mut lad = Vec::new();
    for x in [du - 4.5, du + 4.5] {
        lad.push(rod(v(x, yb0, pad_h - 0.3), v(x, y_wall + 0.6, z_top), rr, cfg.seg(24)));
    }
    let nr = 5;
    for k in 1..nr + 1 {
        let f = k as f64 / (nr + 1) as f64;
        lad.push(rod(
            v(du - 4.5, yb0 + f * (y_wall - yb0), pad_h + f * (z_top - pad_h)),
            v(du + 4.5, yb0 + f * (y_wall - yb0), pad_h + f * (z_top - pad_h)),
            cfg.r_haft(0.5),
            cfg.seg(24),
        ));
    }
    // a sickle hung on a peg beside the door
    let (hx, hz) = (du - dw / 2.0 - 5.0, zf + 22.0);
    let peg = cyl_y(hx, hz, 0.6, y_wall - 2.2, y_wall + 0.3, 16);
    let blade = diff(
        &cyl_y(hx + 2.4, hz - 3.0, 3.0, y_wall - 1.5, y_wall - 0.5, cfg.seg(40)),
        &[
            cyl_y(hx + 3.2, hz - 3.6, 2.4, y_wall - 2.0, y_wall, cfg.seg(40)),
            bx(hx - 1.0, hx + 6.0, y_wall - 2.0, y_wall, hz - 7.0, hz - 3.0),
        ],
    );
    let handle = bx(hx - 0.7, hx + 0.7, y_wall - 1.6, y_wall - 0.2, hz - 7.5, hz - 0.5);
    let sickle = union(&[peg, blade, handle]);
    let walls_piece = union(&[vec![pad, body, sickle], stones, bearers, joists, lad].concat());
    // roof: shingles, plank gables, a carved finial at each gable apex
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "shingle", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let mut fin = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 + 0.4);
        let z = info.ridge_top - 0.5;
        fin.push(&cyl(x, 0.0, z, 0.9, 4.0, 16) + &sphere(1.3, 16).translate(x, 0.0, z + 4.4));
    }
    let roof = union(&[vec![roof.clone()], fin].concat()).translate(0.0, yc, zf);
    Ok(Built { pieces: vec![("walls", walls_piece), ("roof", roof)], info: Vec::new() })
}

/// Mushroom staddle stone: a tapered stone post with a round cap. The cap's underside flares at
/// 45 degrees (it prints without supports) and its rim overhangs the post so rats cannot climb past.
fn staddle(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> (Manifold, f64) {
    let hp = 7.4 + rng.uniform(-0.2, 0.2);
    let post = cone(x, y, z0 - 0.2, 2.7, 1.8, hp + 0.3, cfg.seg(20));
    let flare = cone(x, y, z0 + hp - 0.1, 1.8, 4.3, 2.5, cfg.seg(40));
    let cap = cyl(x, y, z0 + hp + 2.4, 4.3, 1.4, cfg.seg(40));
    let dome = cone(x, y, z0 + hp + 3.8, 4.3, 3.8, 0.5, cfg.seg(40));
    // chisel marks: shallow flats round the post
    let marks = if !cfg.fdm {
        rng.uniforms(0.0, 360.0, 3)
            .into_iter()
            .map(|a| bx(-0.3, 0.3, -3.0, 3.0, 0.6, hp - 0.6).translate(2.35, 0.0, 0.0).rotate(0.0, 0.0, a).translate(x, y, z0))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    (diff(&union(&[post, flare, cap, dome]), &marks), z0 + hp + 4.3)
}

/// Tied grain sack: a squat body, a gathered neck with a cord and a tuft above it.
fn grain_sack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, lean: f64) -> Manifold {
    let (sx, sy, sz) = (rng.uniform(2.6, 3.0), rng.uniform(2.2, 2.5), rng.uniform(3.4, 3.8));
    let body = sphere(1.0, cfg.seg(32)).scale(sx, sy, sz).translate(0.0, 0.0, sz - 0.6);
    let body = &body ^ &bx(-10.0, 10.0, -10.0, 10.0, 0.0, 20.0);
    let zt = 2.0 * sz - 1.2;
    let neck = cone(0.0, 0.0, zt - 0.5, 1.5, 1.0, 1.6, cfg.seg(24));
    let cord = cyl(0.0, 0.0, zt + 0.7, 1.25, cfg.fdm_min(0.6, 1.0), cfg.seg(24));
    let tuft = cone(0.0, 0.0, zt + 1.0, 1.0, 1.5, 1.0, cfg.seg(24));
    union(&[body, neck, cord, tuft]).rotate(lean, 0.0, rng.uniform(0.0, 360.0)).translate(x, y, z - 0.25)
}
