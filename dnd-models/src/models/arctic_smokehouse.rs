//! Smokehouse (2x1). Pieces: base, roof.
use crate::geom::v;
use crate::kits::arctic_village::{G, drift, lying_fish, plank_floor, snow_cap};
use crate::kits::desert::basket;
use crate::kits::snow::{icicles, snow_pass};
use crate::kits::swamp::{fish, hearth};
use crate::kits::village::{T, arange, bx, cyl, cyl_x, diff, hull, make_room, on_face, rod, sphere, union};
use crate::kits::village_masonry::log_walls;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::{door_leaf, gable_roof};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const H: f64 = G / 2.0;
const S_W: f64 = 28.0;
const S_D: f64 = 16.0;
const S_HW: f64 = 15.0;
const S_CX: f64 = -7.0;
const S_CY: f64 = 1.0;
/// hearth and smoke hole x (cabin-local)
const S_HX: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 198;
    let mut rng = Rng::new(seed as u64);
    let mut pieces = vec![("base", smoke_base(cfg, &mut rng)), ("roof", smoke_roof(cfg, &mut Rng::new((seed + 1) as u64)))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Meat haunch hanging by a cord from z_top: bone knuckle and shank over a tapering joint.
fn meat(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(20));
    let zk = z_top - 1.2;
    union(&[
        rod(v(x, y, z_top), v(x, y, zk), cfg.r_haft(0.35), 24),
        s.scale(0.7, 0.7, 0.7).translate(x, y, zk - 0.4),
        rod(v(x, y, zk - 0.4), v(x, y, zk - 1.8), cfg.pick(0.5, 0.6), 24),
        hull(&[s.scale(0.9, 0.8, 0.9).translate(x, y, zk - 1.9), s.scale(1.6, 1.3, 1.5).translate(x, y, zk - l + 0.2)]),
    ])
}

/// Chopping block by the woodpile with a hatchet stuck in its top and two split billets beside it.
fn s_block(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let zt = SNOW + 2.8;
    let mut parts = vec![cyl(x, y, SNOW - 0.3, 1.7, 3.1, cfg.seg(20))];
    parts.push(rod(v(x + 0.2, y, zt + 0.5), v(x - 1.8, y - 0.6, zt + 3.4), cfg.r_haft(0.45), cfg.seg(10)));
    let hb = cfg.pick(0.6, 1.0);
    parts.push(hull(&[
        bx(x - 0.4, x + 0.8, y - hb / 2.0, y + hb / 2.0, zt - 0.4, zt + 0.9),
        bx(x + 1.4, x + 1.6, y - hb / 2.0, y + hb / 2.0, zt - 0.8, zt + 1.3),
    ]));
    for (k, [dx, a]) in [[2.6, 20.0], [3.4, -35.0]].into_iter().enumerate() {
        let bil = &cyl_x(0.0, 0.8, 0.9, -1.6, 1.6, 12) ^ &bx(-2.0, 2.0, -1.0, 1.0, 0.1, 2.0);
        parts.push(bil.rotate(0.0, 0.0, a).translate(x + dx, y - 0.6 - k as f64 * 0.6, SNOW - 0.4));
    }
    union(&parts)
}

/// A pair of snowshoes leaning on a wall (face at y = y_wall, shoes on its +y side): oval frames with
/// a cross bar and a solid webbing panel.
fn snowshoes(cfg: &Cfg, x: f64, y_wall: f64) -> Manifold {
    let mut parts = Vec::new();
    let t = cfg.pick(0.7, 1.0);
    for (k, dx) in [-1.9, 1.9].into_iter().enumerate() {
        let fr = sphere(1.0, cfg.seg(24)).scale(1.7, t / 2.0 + 0.2, 4.2);
        let web = fr.scale(0.85, 1.0, 0.9);
        let shoe = union(&[&fr - &web.scale(1.0, 3.0, 1.0), web.scale(1.0, 0.7, 1.0)]);
        let shoe = &shoe ^ &bx(-3.0, 3.0, -2.0, 2.0, -4.4, 4.4);
        let shoe = shoe.rotate(-12.0, 0.0, 0.0).translate(x + dx, y_wall + 1.3 + 0.2 * k as f64, SNOW + 3.9);
        parts.push(shoe);
        // toe bar
        parts.push(bx(x + dx - 1.4, x + dx + 1.4, y_wall + 0.6, y_wall + 1.9, SNOW + 2.0, SNOW + 2.6));
    }
    union(&parts)
}

fn smoke_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d, hw) = (S_W, S_D, S_HW);
    let fz = 0.8;
    let walls = log_walls(cfg, w, d, hw, 1.3, 2.5, 1.6);
    let (du, dw, dh) = (-6.0, 6.0, 12.0);
    let cut = on_face(&bx(du - dw / 2.0, du + dw / 2.0, -4.0, T + 3.0, fz, dh), "front", w, d);
    let lintel = on_face(&cyl_x(-0.4, dh + 0.9, 1.1, du - dw / 2.0 - 1.5, du + dw / 2.0 + 1.5, cfg.seg(20)), "front", w, d);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            on_face(&bx(du + s * (dw / 2.0 + 0.5) - 0.6, du + s * (dw / 2.0 + 0.5) + 0.6, -1.3, 0.5, 0.0, dh), "front", w, d)
        })
        .collect::<Vec<_>>();
    let leaf = on_face(
        &door_leaf(cfg, du + dw / 2.0 + 1.2, du + dw / 2.0 + 1.2 + dw, fz, dh - 0.3).translate(0.0, -0.8, 0.0),
        "front",
        w,
        d,
    );
    let walls = diff(&union(&[vec![walls, lintel], jambs].concat()), &[cut]);
    let mut inner = vec![plank_floor(cfg, w, d, fz), hearth(cfg, S_HX, 0.0, 2.6, 7, false).translate(0.0, 0.0, fz)];
    let zp = hw - 4.5;
    let pr = cfg.r_haft(0.5);
    for py in [-3.0, 3.0] {
        inner.push(cyl_x(py, zp, pr, -w / 2.0 + 0.8, w / 2.0 - 0.8, cfg.seg(16)));
    }
    let ix = w / 2.0 - T;
    for (k, x) in arange(-ix + 1.6, ix - 1.0, 2.4).into_iter().enumerate() {
        for (j, py) in [-3.0, 3.0].into_iter().enumerate() {
            if (k + j) % 3 == 1 {
                inner.push(meat(cfg, x, py, zp, 4.4));
            } else {
                inner.push(fish(cfg, x, py, zp, 3.6, 0.0));
            }
        }
    }
    let hut = union(&[vec![walls, leaf], inner].concat()).translate(S_CX, S_CY, SNOW - 0.3);
    // firewood stack beside the hut, snow on top
    let stack = log_stack_x(cfg, 10.5, 23.5, -9.5, rng, 1.5, &[5, 4, 3]).translate(0.0, 0.0, SNOW - 0.4);
    let zs = SNOW - 0.4 + 1.5 + 2.0 * 2.2 + 1.5;
    let caps = vec![snow_cap(cfg, 17.0, -3.0, zs - 0.9, 5.6, 3.6, 1.1), drift(cfg, 17.0, 6.0, SNOW - 0.1, 4.5, 1.6, 1.4, 0.0)];
    let drifts = vec![
        drift(cfg, S_CX + 4.0, S_CY + S_D / 2.0 + 1.8, SNOW - 0.1, 6.0, 1.8, 2.0, 0.0),
        drift(cfg, S_CX - S_W / 2.0 - 1.2, S_CY + 3.0, SNOW - 0.1, 3.5, 1.4, 1.6, 90.0),
    ];
    let keep = union(&[
        bx(S_CX - S_W / 2.0 - 2.5, S_CX + S_W / 2.0 + 2.5, S_CY - S_D / 2.0 - 6.0, S_CY + S_D / 2.0 + 3.0, 0.0, 60.0),
        bx(9.0, 25.0, -11.0, 9.0, 0.0, 60.0),
    ]);
    let plate = snow_plate(cfg, G, rng, &keep, 2, 1, Some(H));
    // detail pass: a basket of fish by the door, a chopping block with a hatchet by the woodpile, snowshoes
    // leaning on the back wall
    let mut yard = vec![
        basket(cfg, S_CX - 11.6, S_CY - S_D / 2.0 - 3.0, SNOW - 0.2, 2.0, 2.0, false),
        lying_fish(cfg, S_CX - 12.0, S_CY - S_D / 2.0 - 3.0, SNOW + 1.6, 40.0, 3.4),
        lying_fish(cfg, S_CX - 11.2, S_CY - S_D / 2.0 - 2.7, SNOW + 1.9, -60.0, 3.2),
        s_block(cfg, 3.0, -10.6),
    ];
    // resin only: the frames and webbing are below the FDM minimum
    if !cfg.fdm {
        yard.push(snowshoes(cfg, -12.0, S_CY + S_D / 2.0));
    }
    &union(&[vec![plate, hut, stack], caps, drifts, yard].concat()) ^ &bx(-G, G, -H, H, 0.0, 200.0)
}

fn smoke_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d, hw) = (S_W, S_D, S_HW);
    let (roof, info) = gable_roof(cfg, w, d, hw, rng, 45.0, "shingle", 2.2, 1.6, 2.4, "plank", None, None, 3.0, None);
    let r_top = info.ridge_top;
    let tp = 1.0;
    let (hx, hy, c) = (2.4, 2.4, 1.2);
    let z_in = r_top - (hy + c) * tp - 0.5;
    let hole = bx(S_HX - hx, S_HX + hx, -hy, hy, hw - 6.0, r_top + 12.0);
    let curb = &bx(S_HX - hx - c, S_HX + hx + c, -hy - c, hy + c, z_in, r_top + 3.2)
        - &bx(S_HX - hx, S_HX + hx, -hy, hy, z_in - 1.0, r_top + 13.0);
    debug_assert!(z_in > r_top - T / 45f64.to_radians().cos() - (hy + c) * tp);
    let roof = union(&[diff(&roof, &[hole]), curb]);
    // snow-cover pass (#139): slopes, ridge and curb top
    let mut roof = snow_pass(cfg, &roof, rng);
    // gable_roof eave soffit height
    let sf = cfg.pick(0.9, 1.4);
    // soffit underside (oe = 2.2 at 45 degrees)
    let zs = hw - 2.2 + sf;
    let (ye, xe) = (d / 2.0 + 2.2 - 0.45, w / 2.0 + 1.6 - 1.0);
    for sg in [-1.0, 1.0] {
        roof = union(&[
            roof,
            icicles(cfg, v(-xe, sg * ye, zs), v(xe, sg * ye, zs), rng, 2.0, [1.0, 2.6], Some(hw - 3.0 + 0.3), 0.4, 0.75),
        ]);
    }
    roof.translate(S_CX, S_CY, SNOW - 0.3)
}

/// Firewood stack with logs along X, laid against a wall face at y_wall (stack toward +y).
fn log_stack_x(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, rng: &mut Rng, r: f64, rows: &[usize]) -> Manifold {
    let mut logs = Vec::new();
    for (row, &n) in rows.iter().enumerate() {
        let row = row as f64;
        let zc = r + row * (2.0 * r - 0.8);
        for k in 0..n {
            let yc = y_wall + r + row * (r - 0.1) + k as f64 * (2.0 * r - 0.3);
            let (xa, xb) = (x0 + rng.uniform(0.0, 1.0), x1 - rng.uniform(0.0, 1.0));
            let mut lg = cyl_x(yc, zc, r * rng.uniform(0.95, 1.0), xa, xb, cfg.seg(32));
            if !cfg.fdm {
                for xe in [xa, xb] {
                    let ring = &cyl_x(yc, zc, r * 0.55, xe - 0.25, xe + 0.25, 24)
                        - &cyl_x(yc, zc, r * 0.55 - 0.3, xe - 1.0, xe + 1.0, 24);
                    lg = &lg - &ring;
                }
            }
            logs.push(lg);
        }
    }
    &union(&logs) ^ &bx(-200.0, 200.0, -200.0, 200.0, 0.0, 100.0)
}
