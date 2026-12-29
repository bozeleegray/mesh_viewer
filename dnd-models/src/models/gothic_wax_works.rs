//! Haunted Gothic Town (#141), batch 5: Candle and Wax Works (#155), 2x2. Half-timbered shop with a bow window full of
//! candles, a wax hand and a wax head; inside two dipping racks, a vat of wax on its hearth and three figures in the
//! making: iron frame, blank body, lady with a candle. Beehives before the door.
//!
//! Units mm, Z up, front = -Y. Prints: base, roof.
use crate::geom::v;
use crate::kits::capital::{stool, table};
use crate::kits::gothic::{
    Roof, Wear, ZF, ZG, boarded, dead_ivy, doorway, fence, floor_joints, shut_shutters, shutter, storey, timber_skin,
    wet_plate, window,
};
use crate::kits::gothic_trades::{Specimen, Wax, candle, dipping_rack, specimen, wax_figure, wax_vat};
use crate::kits::mountain::face_xf;
use crate::kits::ruin_props::{barrel, plan, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cone, cyl, cyl_x, cyl_y, diff, hull, rod, sphere, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Walls [x0, x1, y0, y1], wall head.
const R: [f64; 4] = [-21.0, 21.0, -13.0, 21.5];
const ZH: f64 = 40.0;
/// Middle of the bow window, its ledge and the underside of its roof.
const XB: f64 = 9.0;
const ZL: f64 = 9.0;
const ZC: f64 = 28.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(155);
    let rng = &mut rng;
    let base = [
        wet_plate(cfg, G, G, rng, &[R, [1.6, 16.4, -19.0, R[2]]], &[[-10.0, -21.6, 2.6], [3.0, -22.6, 1.8]], 12),
        shop(cfg, rng),
        bow(cfg),
        workshop(cfg),
        sign(cfg),
        yard(cfg),
    ];
    let roof = Roof {
        r: R,
        z: ZH,
        pitch: 55.0,
        sag: 2.2,
        over: [1.8, 1.2],
        gable: "timber",
        window: Some(window(0.0, ZH + 5.0, 6.0, 12.0)),
        stack: Some([-9.0, 8.6, 5.6]),
        lost: &[[1.0, -8.0, 4.0, 5.0], [1.0, 3.0, 2.0, 4.0], [1.0, 9.0, 7.0, 4.6], [-1.0, -10.0, 5.0, 5.0], [-1.0, -2.0, 2.0, 4.4]],
    }
    .build(cfg, rng);
    filled(vec![("base", union(&base)), ("roof", roof)])
}

fn shop(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // the second opening leads into the bow
    let front = [doorway(-10.0, ZF, 11.0, 30.0), doorway(XB, ZL, 11.0, 18.0)];
    let left = [window(-8.0, 14.0, 5.6, 13.0), window(8.0, 14.0, 5.6, 13.0)];
    let right = [window(-7.4, 14.0, 5.6, 13.0), window(8.0, 14.0, 5.6, 13.0)];
    let rear = window(-8.0, 14.0, 5.6, 13.0);
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("right", right.to_vec()), ("back", vec![rear])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.4, z - 2.2], [u + 0.8, z - 3.0], [u + 2.6, z], [u + 1.0, z + 2.6], [u - 2.0, z + 2.0]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.4, z - 3.4], [u - 0.4, z - 6.4], [u + 1.0, z - 10.0]]);
    let wear = [
        ("front", vec![crack(-1.4, 38.0)]),
        ("left", vec![lath(0.4, 30.0), crack(12.6, 38.0)]),
        ("right", vec![lath(0.4, 9.0), crack(-12.6, 38.0)]),
        ("back", vec![lath(4.0, 31.0), crack(12.0, 38.0)]),
    ];
    let shell = storey(cfg, R, [1.4, ZH, ZF], &ops, &wear, "timber", &timber_skin(cfg, 1.5, ZH), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R[0], R[1], R[2], R[3]);
    union(&[
        diff(&shell, &[floor_joints(cfg, R, ZF)]),
        bx(-17.4, -2.6, -16.6, -12.8, 1.2, ZG + 0.5),
        on(shut_shutters(cfg, &left[0]), "left"),
        on(shutter(cfg, &left[1], 1.0, 12.0), "left"),
        on(boarded(cfg, &right[1], 3, rng), "right"),
        on(shutter(cfg, &right[0], -1.0, -9.0), "right"),
        on(boarded(cfg, &rear, 2, rng), "back"),
        on(dead_ivy(cfg, &[[14.0, 2.0], [12.6, 9.0], [14.4, 16.0], [12.8, 24.0], [14.0, 31.0]], rng), "back"),
        on(dead_ivy(cfg, &[[0.4, 2.0], [-1.0, 8.0], [0.8, 15.0], [-0.6, 22.0]], rng), "left"),
    ])
}

/// Outline of the bow, wider by `grow`; it runs 0.2 mm into the wall.
fn outline(grow: f64) -> [[f64; 2]; 4] {
    let (y0, y1) = (R[2] + 0.2, -19.0 - grow);
    [[XB - 7.4 - grow, y0], [XB - 4.4 - grow * 0.6, y1], [XB + 4.4 + grow * 0.6, y1], [XB + 7.4 + grow, y0]]
}

/// Bow window: paneled dado, posts and glazing bars, slated cap, and the display on its ledge.
fn bow(cfg: &Cfg) -> Manifold {
    let line = outline(-0.8);
    let post = |p: [f64; 2], r: f64| cyl(p[0], p[1], ZL - 0.5, r, ZC - ZL + 1.0, 8);
    let mut parts = vec![
        plan(&outline(0.0), 1.2, ZL - 0.6),
        plan(&outline(0.8), 1.2, 3.4),
        // the ledge rests on a cove
        hull(&[plan(&outline(0.0), ZL - 1.6, ZL - 1.5), plan(&outline(0.7), ZL - 0.8, ZL)]),
        hull(&[plan(&outline(0.0), ZC - 0.4, ZC), plan(&outline(1.0), ZC + 0.9, ZC + 1.7)]),
        hull(&[plan(&outline(1.0), ZC + 1.6, ZC + 1.7), bx(XB - 5.4, XB + 5.4, R[2] - 0.6, R[2] + 0.2, ZC + 7.0, ZC + 7.6)]),
    ];
    parts.extend(line.map(|p| post(p, 0.95)));
    let t = cfg.pick(0.5, 0.65);
    let mid = |a: [f64; 2], b: [f64; 2], f: f64| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
    for w in line.windows(2) {
        let n = if w[0][1] == w[1][1] { 3 } else { 2 };
        parts.extend((1..n).map(|k| post(mid(w[0], w[1], k as f64 / n as f64), t)));
        parts.extend([15.4, 21.8].map(|z| rod(v(w[0][0], w[0][1], z), v(w[1][0], w[1][1], z), t, 8)));
    }
    // sunk panels in the front of the dado, slates on the cap
    let g = cfg.pick(0.25, 0.35);
    let panels = [-2.2, 2.2].map(|d| {
        &bx(XB + d - 1.7, XB + d + 1.7, -19.4, -18.6, 4.2, 7.0) - &bx(XB + d - 1.7 + 2.0 * g, XB + d + 1.7 - 2.0 * g, -20.0, -18.0, 4.2 + 2.0 * g, 7.0 - 2.0 * g)
    });
    let shell = diff(&union(&parts), &panels);
    let head = union(&[
        cone(0.0, 0.0, -0.2, 1.5, 0.8, 1.2, 20),
        cyl(0.0, 0.0, 0.8, 0.75, 1.2, 16),
        sphere(1.0, 24).scale(1.45, 1.6, 1.9).translate(0.0, 0.0, 3.4),
        rod(v(0.0, -1.5, 3.6), v(0.0, -1.9, 3.0), 0.4, 8),
    ]);
    let y = -16.0;
    union(&[
        shell,
        head.translate(XB - 1.6, y, ZL),
        specimen(cfg, Specimen::Hand).scale(0.9, 0.9, 0.9).translate(XB + 2.0, y + 0.4, ZL),
        candle(cfg, XB - 4.4, y + 0.8, ZL, 1.0, 6.4),
        candle(cfg, XB + 4.6, y + 0.6, ZL, 1.1, 4.0),
        candle(cfg, XB + 0.4, y - 1.4, ZL, 0.8, 2.6),
        candle(cfg, XB - 3.4, y - 1.4, ZL, 0.8, 3.2),
    ])
}

fn workshop(cfg: &Cfg) -> Manifold {
    let figure = |state: Wax, y: f64, turn: f64| wax_figure(cfg, state).rotate(0.0, 0.0, turn).translate(14.4, y, ZF);
    // breast of the chimney behind the vat
    let (g, zt) = (cfg.pick(0.2, 0.32), ZH - 4.4);
    let joints: Vec<Manifold> = (0..7).map(|k| bx(-14.0, -4.0, 16.0, 17.3, 15.4 + 2.9 * k as f64 - g, 15.4 + 2.9 * k as f64 + g)).collect();
    let breast = diff(&bx(-13.0, -5.0, 16.9, 19.3, ZF - 0.3, zt), &joints);
    // moulds and bundles of candles on the table
    let (x, y, top) = (2.6, 1.6, ZF + 6.6);
    let mould = &bx(x - 4.2, x - 0.6, y - 1.4, y + 1.4, top - 0.2, top + 2.4)
        - &union(&[-3.3, -1.5].map(|d| cyl(x + d, y, top + 1.0, cfg.pick(0.55, 0.65), 3.0, 14)));
    let bundle = |z: f64, dx: f64| cyl_x(y, z, 0.62, x + 0.8 + dx, x + 4.6 + dx, 12);
    let mut parts = vec![
        wax_vat(cfg).translate(-9.0, 13.4, ZF),
        breast,
        dipping_rack(cfg, 13.0).translate(3.0, 14.6, ZF),
        dipping_rack(cfg, 12.0).rotate(0.0, 0.0, 90.0).translate(-15.0, 1.4, ZF),
        figure(Wax::Frame, 9.0, -90.0),
        figure(Wax::Blank, 0.8, -80.0),
        figure(Wax::Done, -6.2, -110.0),
        table(cfg, x, y, ZF, 11.0, 6.0, 6.6),
        mould,
        stool(cfg, 1.0, 7.8, ZF, 4.4),
        barrel(cfg, -5.0, 5.6, ZF - 0.2, 2.0, 4.6, false),
    ];
    for (dy, dz) in [(-1.2, 0.5), (0.0, 0.5), (1.2, 0.5), (-0.6, 1.5), (0.6, 1.5)] {
        parts.push(bundle(top + dz, 0.0).translate(0.0, dy, 0.0));
    }
    union(&parts)
}

/// Three candles on a hoop that hangs from a bracket between the door and the bow.
fn sign(cfg: &Cfg) -> Manifold {
    let (x, yw, z) = (-0.6, R[2], 37.4);
    let (r, y) = (cfg.pick(0.65, 0.8), yw - 5.0);
    let zh = 29.6;
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, yw - 1.0, yw + 0.3, 29.6, 39.0),
        cyl_y(x, z, r, y - 2.4, yw + 0.3, 14),
        sphere(r * 1.5, 16).translate(x, y - 2.4, z),
        rod(v(x, yw - 0.4, 31.0), v(x, y + 1.6, z), r, 14),
        torus(2.4, cfg.pick(0.65, 0.75), 10, 28).translate(x, y, zh),
        rod(v(x, y - 2.4, zh), v(x, y + 2.4, zh), r, 12),
        rod(v(x, y, zh), v(x, y, z), cfg.pick(0.5, 0.65), 12),
    ];
    parts.extend([90.0_f64, 210.0, 330.0].map(|a| candle(cfg, x + 2.4 * a.to_radians().cos(), y + 2.4 * a.to_radians().sin(), zh + 0.4, 0.75, 3.0)));
    union(&parts)
}

/// Two beehives of straw rope on a bench, a railing, crates of tallow.
fn yard(cfg: &Cfg) -> Manifold {
    let skep = |x: f64, y: f64| {
        let z0 = ZG + 3.0;
        let rows = [2.5, 2.6, 2.4, 2.0, 1.3];
        let mut m: Vec<Manifold> = rows
            .iter()
            .enumerate()
            .map(|(k, &r)| hull(&[torus(r - 0.65, 0.75, 10, 28).translate(0.0, 0.0, z0 + 0.6 + 1.05 * k as f64)]))
            .collect();
        m.push(sphere(0.8, 14).translate(0.0, 0.0, z0 + 6.0));
        diff(&union(&m), &[bx(-0.7, 0.7, -4.0, -1.6, z0 + 0.2, z0 + 1.5)]).translate(x, y, 0.0)
    };
    union(&[
        bx(-24.6, -12.8, -22.6, -17.2, ZG + 2.0, ZG + 3.1),
        bx(-24.0, -22.6, -22.0, -17.8, ZG - 0.3, ZG + 2.1),
        bx(-14.8, -13.4, -22.0, -17.8, ZG - 0.3, ZG + 2.1),
        skep(-21.7, -19.9),
        skep(-15.8, -19.9),
        fence(cfg, 6.6, 25.0, ZG, 8.0).translate(0.0, -24.2, 0.0),
        wooden_crate(cfg, 20.8, -18.2, ZG - 0.2, 10.0, 4.4),
        barrel(cfg, 23.1, -9.0, ZG - 0.2, 1.7, 5.0, false),
    ])
}
