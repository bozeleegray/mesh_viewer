//! `temple` (2x3): stone temple with arched windows, pews and an altar; the slate roof lifts off and carries a cupola.
use crate::kits::village::{FLOOR, Opening, T, bx, cyl, diff, hull, prism, revolve, section, sphere, union};
use crate::kits::village_base::wide;
use crate::kits::village_walls::{floor_flags, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Pew facing +y: a seat on two slab ends and a back board on the -y side.
fn pew(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, h: f64, d: f64) -> Manifold {
    let st = cfg.pick(0.9, 1.2);
    let bt = cfg.pick(0.8, 1.2);
    let seat = bx(x0, x1, y - d / 2.0, y + d / 2.0, z + h - st, z + h);
    let ends = [x0 + 0.4, x1 - 1.6]
        .into_iter()
        .map(|x| bx(x, x + cfg.pick(1.0, 1.2), y - d / 2.0, y + d / 2.0 - 0.2, z - 0.1, z + h - st + 0.01))
        .collect::<Vec<_>>();
    let back = bx(x0, x1, y - d / 2.0, y - d / 2.0 + bt, z + h - 0.01, z + h + 3.6);
    union(&[vec![seat, back], ends].concat())
}

/// Two banks of five pews with a center aisle, altar cloth with candlesticks and a book, two
/// floor candle stands, a lectern and an offering box by the door.
fn nave(cfg: &Cfg, w: f64, d: f64) -> Vec<Manifold> {
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let z = FLOOR;
    let mut parts = Vec::new();
    for y in [-20.0, -13.0, -6.0, 1.0, 8.0] {
        parts.extend([pew(cfg, -ix + 0.8, -4.0, y, z, 4.0, 2.4), pew(cfg, 4.0, ix - 0.8, y, z, 4.0, 2.4)]);
    }
    // altar top (z + 9) footprint
    let (ya, yb) = (iy - 7.6, iy - 0.4);
    let ct = cfg.pick(0.4, 0.8);
    // cloth and its fall
    parts.extend([
        bx(-5.0, 5.0, ya + 0.3, yb - 0.3, z + 8.99, z + 9.0 + ct),
        bx(-3.0, 3.0, ya - ct, ya + 0.31, z + 5.0, z + 9.0 + ct),
    ]);
    let cr = cfg.pick(0.45, 0.6);
    for x in [-4.0, 4.0] {
        parts.extend([
            cyl(x, yb - 2.0, z + 9.0 + ct - 0.01, 0.9, 0.5, 16),
            cyl(x, yb - 2.0, z + 9.4 + ct, cr, 2.4, 12),
            cyl(x, yb - 2.0, z + 11.7 + ct, 0.7, 0.4, 16),
            cyl(x, yb - 2.0, z + 12.0 + ct, cr, 1.6, 12),
        ]);
    }
    // open book
    parts.push(bx(-1.6, 1.6, ya + 1.0, ya + 3.2, z + 9.0 + ct - 0.01, z + 9.7 + ct));
    let sr = cfg.pick(0.5, 0.7);
    for x in [-9.0, 9.0] {
        let y = iy - 4.0;
        parts.extend([
            cyl(x, y, z - 0.1, 1.5, 0.6, 24),
            cyl(x, y, z + 0.5, 1.0, 0.6, 24),
            cyl(x, y, z + 1.09, sr, 10.0, 12),
            cyl(x, y, z + 10.5, 1.3, 0.6, 24),
            cyl(x, y, z + 11.09, cfg.pick(0.5, 0.7), 2.2, 12),
        ]);
    }
    let pw = cfg.pick(1.0, 1.2);
    let lt = cfg.pick(0.6, 1.0);
    let (lx, ly) = (8.5, iy - 13.0);
    parts.extend([
        bx(lx - 1.5, lx + 1.5, ly - 1.0, ly + 1.0, z - 0.1, z + 0.6),
        bx(lx - pw / 2.0, lx + pw / 2.0, ly - pw / 2.0, ly + pw / 2.0, z + 0.59, z + 8.1),
        prism(
            &[[ly - 1.4, z + 8.0], [ly + 1.4, z + 8.0], [ly + 1.4, z + 9.6 + lt], [ly - 1.4, z + 8.0 + lt]],
            lx - 1.8,
            lx + 1.8,
        ),
    ]);
    let ob = bx(12.0, 15.0, -iy + 1.0, -iy + 3.2, z - 0.1, z + 3.0);
    // coin slot
    let ob = diff(&ob, &[bx(13.0, 14.0, -iy + 1.8, -iy + 2.4, z + 2.6, z + 3.5)]);
    parts.push(ob);
    parts
}

fn cupola(cfg: &Cfg, cx: f64, cy: f64, z0: f64) -> Manifold {
    let s = 4.5;
    let plinth = bx(cx - s, cx + s, cy - s, cy + s, z0 - 5.0, z0 + 1.2);
    let posts = {
        let mut o = Vec::new();
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                o.push(bx(
                    cx + a * (s - 1.6) - 0.8,
                    cx + a * (s - 1.6) + 0.8,
                    cy + b * (s - 1.6) - 0.8,
                    cy + b * (s - 1.6) + 0.8,
                    z0 + 1.2,
                    z0 + 9.5,
                ));
            }
        }
        o
    };
    let cap = bx(cx - s, cx + s, cy - s, cy + s, z0 + 9.5, z0 + 10.5);
    let pyr = hull(&[
        bx(cx - s - 0.6, cx + s + 0.6, cy - s - 0.6, cy + s + 0.6, z0 + 10.5, z0 + 10.6),
        sphere(0.4, 12).translate(cx, cy, z0 + 10.5 + s + 0.6),
    ]);
    let finial = sphere(0.9, 16).translate(cx, cy, z0 + 10.5 + s + 1.4);
    let bell =
        revolve(&section(&[[0.0, 0.0], [2.3, 0.0], [2.1, 0.5], [1.5, 1.4], [1.3, 3.2], [0.9, 3.8], [0.0, 3.9]]), cfg.seg(48))
            .translate(cx, cy, z0 + 4.6);
    let hanger = cyl(cx, cy, z0 + 8.3, cfg.r_haft(0.5), 1.3, 16);
    let yoke = bx(cx - s + 1.0, cx + s - 1.0, cy - 0.6, cy + 0.6, z0 + 8.4, z0 + 9.5);
    union(&[vec![plinth, cap, pyr, finial, bell, hanger, yoke], posts].concat())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(5);
    let (w, d) = (wide(2.0), wide(3.0));
    let hw = 42.0;
    let lw = Opening { kind: "arch", z0: 16.0, w: 6.0, h: 15.0, ..Opening::default() };
    let faces = [
        ("front", vec![Opening { kind: "arch_door", u: 0.0, z0: FLOOR, w: 16.0, h: 36.0, leaf: "both", ..Opening::default() }]),
        ("right", [-20.0, 0.0, 20.0].into_iter().map(|u| Opening { u, ..lw }).collect::<Vec<_>>()),
        ("left", [-20.0, 0.0, 20.0].into_iter().map(|u| Opening { u, ..lw }).collect::<Vec<_>>()),
        ("back", vec![Opening { u: 0.0, z0: 18.0, w: 7.0, ..lw }]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "stone", &mut rng, 0.0, 0.0, T, FLOOR);
    let body = &body - &floor_flags(w, d, FLOOR, &mut rng, T, 5.0);
    let altar = &bx(-6.0, 6.0, d / 2.0 - T - 7.0, d / 2.0 - T - 1.0, FLOOR, FLOOR + 8.0)
        + &bx(-7.0, 7.0, d / 2.0 - T - 7.6, d / 2.0 - T - 0.4, FLOOR + 8.0, FLOOR + 9.0);
    let body = union(&[vec![&body + &altar], nave(cfg, w, d)].concat());
    let rw = Opening { kind: "round", u: 0.0, z0: hw + 4.0, w: 9.0, h: 9.0, ..Opening::default() };
    let (roof, info) = gable_roof(cfg, d, w, hw, &mut rng, 50.0, "slate", 2.6, 2.0, T, "stone", Some(&[rw]), None, 3.0, None);
    let roof = roof.rotate(0.0, 0.0, 90.0);
    let roof = &roof + &cupola(cfg, 0.0, -8.0, info.ridge_top);
    Ok(Built { pieces: vec![("walls", body), ("roof", roof)], info: Vec::new() })
}
