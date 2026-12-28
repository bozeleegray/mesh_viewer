//! Customs house, 2x2. An ashlar office raised on a 5 mm plinth above a flagged forecourt, entered
//! up two steps through a portico: two Tuscan columns carry an entablature and a pediment with the
//! customs seal in the tympanum, before a wide doorway. Barred windows on every face. On the
//! forecourt, seized goods: a stack of three crates on the west and a pyramid of three barrels on
//! the east. Inside: flagstones, a counter with balance
//! scales and a ledger, an iron-bound strongbox, a desk and a stool, and more seized crates. Two
//! pieces: house and a removable 40-degree slate gable roof with a stone chimney.
use crate::geom::{M3, v};
use crate::kits::coast::SH;
use crate::kits::swamp::crate_box;
use crate::kits::village::{G, Opening, T, arange, bevel_plate, bx, cone, cyl, cyl_x, diff, hull, on_face, prism_on, rod, union};
use crate::kits::village_base::barrel;
use crate::kits::village_walls::{floor_flags, gable_roof, opening_cut, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// raised floor of the customs house (two steps up from the forecourt)
const CH_FL: f64 = 5.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 265;
    let mut rng = Rng::new(seed as u64);
    let (w, d, hw) = (40.0, 28.0, 44.0);
    let dy = 5.0;
    // 9: world y of the front wall face
    let yf = dy - d / 2.0;
    let fl = CH_FL;
    let win =
        |u: f64, z0: f64, ww: f64, h: f64| Opening { kind: "window", u, z0, w: ww, h, shutters: false, ..Default::default() };
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: 0.0, z0: fl, w: 12.0, h: 30.0, ..Default::default() },
                win(-14.5, 18.0, 7.0, 11.0),
                win(14.5, 18.0, 7.0, 11.0),
            ],
        ),
        ("back", vec![win(-10.0, 18.0, 7.0, 11.0), win(10.0, 18.0, 7.0, 11.0)]),
        ("left", vec![win(0.0, 18.0, 7.0, 11.0)]),
        ("right", vec![win(0.0, 18.0, 7.0, 11.0)]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "stone", &mut rng, 0.0, 0.0, 2.4, fl);
    let bars = faces
        .iter()
        .flat_map(|(face, ops)| ops.iter().filter(|o| o.kind == "window").map(|o| on_face(&barred(cfg, *o, T), face, w, d)))
        .collect::<Vec<_>>();
    let body = &union(&[vec![body.clone()], bars].concat()) - &floor_flags(w, d, fl, &mut rng, 2.4, 5.0);
    let f = fl;
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let tt = cfg.fdm_min(1.2, 1.4);
    let mut inside = Vec::new();
    // counter across the west half, facing the door, with scales and a ledger
    let (cx0, cx1, cy0, cy1) = (-ix, -4.0, 0.0, 3.4);
    let ch = f + 10.0;
    inside.push(bx(cx0, cx1, cy0, cy1, f - 0.1, ch - 1.0));
    inside.push(hull(&[bx(cx0, cx1, cy0, cy1, ch - 1.8, ch - 1.0), bx(cx0, cx1 + 0.8, cy0 - 0.8, cy1, ch - 1.0, ch - 0.99)]));
    inside.push(bx(cx0, cx1 + 0.8, cy0 - 0.8, cy1, ch - 1.0, ch - 1.0 + tt));
    let zt = ch - 1.0 + tt;
    inside.push(scales(cfg, -12.0, 1.4, zt));
    // ledger
    inside.push(bx(-7.6, -5.0, 0.0, 2.8, zt - 0.1, zt + 0.6));
    // strongbox and desk behind the counter
    inside.push(strongbox(cfg, -ix + 5.0, iy - 3.0, f));
    // desk top
    inside.push(bx(-4.0, 6.0, iy - 5.0, iy, f + 8.0 - tt, f + 8.0));
    for x in [-4.0, 4.8] {
        inside.push(bx(x, x + 1.2, iy - 5.0, iy, f - 0.1, f + 8.0));
    }
    // papers
    inside.push(bx(-1.0, 2.6, iy - 4.0, iy - 1.0, f + 8.0 - 0.1, f + 8.6));
    // stool
    inside.push(cyl(1.0, iy - 8.0, f - 0.1, 2.0, 5.2, cfg.seg(24)));
    // seized crates in the east of the room
    inside.push(crate_box(cfg, ix - 4.0, iy - 4.0, f - 0.1, 6.0, 0.0));
    inside.push(crate_box(cfg, ix - 4.0, iy - 4.0, f - 0.1 + 5.1, 5.4, 12.0));
    inside.push(crate_box(cfg, ix - 4.0, iy - 11.0, f - 0.1, 5.6, -6.0));
    let house = union(&[vec![body], inside].concat()).translate(0.0, dy, 0.0);
    // portico: platform with two steps, columns, entablature and pediment with the seal
    // platform half-width, front edge
    let (px, py0) = (13.0, yf - 11.0);
    let plat = bx(-px, px, py0, yf + 0.3, 0.0, fl);
    let step = bx(-px - 1.5, px + 1.5, py0 - 2.5, yf + 0.3, 0.0, (fl + SH) / 2.0 + 0.25);
    let mut cuts = arange(-px + 4.33, px - 1.0, 4.33)
        .into_iter()
        .map(|x| bx(x - 0.17, x + 0.17, py0 - 0.2, yf, fl - 0.3, fl + 1.0))
        .collect::<Vec<_>>();
    cuts.push(bx(-px - 0.2, px + 0.2, yf - 5.5 - 0.17, yf - 5.5 + 0.17, fl - 0.3, fl + 1.0));
    let plat = diff(&union(&[plat.clone(), step]), &cuts);
    let z_e = 36.0;
    let ccy = yf - 7.5;
    let cols = [-1.0, 1.0].into_iter().map(|s| column(cfg, s * 9.5, ccy, fl, z_e)).collect::<Vec<_>>();
    // architrave and frieze
    let eb = bx(-px, px, py0 + 0.5, yf + 0.3, z_e, z_e + 3.4);
    // cornice, 45-degree under
    let cor = hull(&[
        bx(-px, px, py0 + 0.5, yf + 0.3, z_e + 3.39, z_e + 3.4),
        bx(-px - 0.8, px + 0.8, py0 - 0.3, yf + 0.3, z_e + 4.2, z_e + 4.2),
    ]);
    let mut cor = &cor + &bx(-px - 0.8, px + 0.8, py0 - 0.3, yf + 0.3, z_e + 4.2, z_e + 4.8);
    // pediment: stops short of the roof eave (2.6 mm overhang + clearance), so the roof seats freely
    let yb = yf - 3.2;
    let ph = 7.5;
    let zp = z_e + 4.8;
    let ped = prism_on(
        &[[-px - 0.8, zp], [px + 0.8, zp], [0.0, zp + ph]],
        py0 - 0.3,
        yb,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        v(0.0, 0.0, 0.0),
    );
    let tymp = prism_on(
        &[[-px + 1.6, zp + 0.8], [px - 1.6, zp + 0.8], [0.0, zp + ph - 1.6]],
        py0 - 1.0,
        py0 + 0.5,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        v(0.0, 0.0, 0.0),
    );
    let ped = diff(&ped, &[tymp]);
    // seal in the tympanum: relief on the recessed face (plane XZ)
    // built in plane YZ, turned to face -Y
    let seal = seal_relief(cfg, -0.4, 0.4, 0.0, 0.0);
    let seal = seal.rotate(0.0, 0.0, 90.0).translate(0.0, py0 + 0.5, zp + 2.8);
    // guttae / dentils under the cornice
    if !cfg.fdm {
        cor = diff(
            &cor,
            &arange(-px + 1.0, px, 1.6)
                .into_iter()
                .map(|x| bx(x - 0.4, x + 0.4, py0 - 0.4, py0 + 0.1, z_e + 3.5, z_e + 4.0))
                .collect::<Vec<_>>(),
        );
    }
    let portico = union(&[vec![plat], cols, vec![eb, cor, ped, seal]].concat());
    // forecourt plate with flag joints, and the seized goods
    let hx = G - 0.2;
    let plate = bevel_plate(-hx, hx, -hx, hx, SH, 0.6);
    let mut pj = Vec::new();
    for (k, y) in arange(-hx + 5.0, hx - 1.0, 5.0).into_iter().enumerate() {
        pj.push(bx(-hx, hx, y - 0.17, y + 0.17, SH - 0.3, SH + 1.0));
        for x in arange(-hx + 3.0 + (k % 2) as f64 * 3.0, hx - 1.0, 6.0) {
            pj.push(bx(x - 0.17, x + 0.17, y - 5.0, y, SH - 0.3, SH + 1.0));
        }
    }
    let plate = diff(&plate, &pj);
    // west: a stack of three crates; east: a pyramid of three barrels on their sides
    let goods = vec![
        crate_box(cfg, -20.0, -20.5, SH - 0.1, 6.6, 4.0),
        crate_box(cfg, -20.0, -13.8, SH - 0.1, 6.6, -3.0),
        crate_box(cfg, -20.0, -17.1, SH - 0.1 + 6.6 * 0.85, 6.0, 10.0),
        lying_barrel(cfg, 20.3, -21.5, SH, 3.2, 8.6, 0.0),
        lying_barrel(cfg, 20.3, -15.1, SH, 3.2, 8.6, 0.0),
        lying_barrel(cfg, 20.3, -18.3, SH + 5.0, 3.0, 8.0, 0.0),
    ];
    let goods = union(&goods);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        40.0,
        "slate",
        2.6,
        2.0,
        2.4,
        "stone",
        None,
        Some([w / 2.0 - T - 5.0, 4.0, 5.0]),
        3.0,
        None,
    );
    Ok(Built {
        pieces: vec![("house", union(&[plate, portico, house, goods])), ("roof", roof.translate(0.0, dy, 0.0))],
        info: Vec::new(),
    })
}

/// Customs seal: a raised ring with a crossed key and anchor shank inside (relief in plane YZ).
fn seal_relief(cfg: &Cfg, xa: f64, xb: f64, yc: f64, zc: f64) -> Manifold {
    let sw = cfg.pick(0.6, 1.0);
    let ring = &cyl_x(yc, zc, 2.0, xa, xb, cfg.seg(32)) - &cyl_x(yc, zc, 2.0 - sw, xa - 1.0, xb + 1.0, cfg.seg(32));
    let bar = bx(xa, xb, yc - sw / 2.0, yc + sw / 2.0, zc - 1.1, zc + 1.1);
    let cross = bx(xa, xb, yc - 0.9, yc + 0.9, zc + 0.2, zc + 0.2 + sw);
    union(&[ring, bar, cross])
}

/// Tuscan column from z0 to z1: square plinth, round base torus, plain shaft, capital flaring at
/// 45 degrees to a square abacus.
fn column(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let r = 1.9;
    let mut parts = vec![
        bx(x - 2.8, x + 2.8, y - 2.8, y + 2.8, z0 - 0.1, z0 + 0.9),
        cone(x, y, z0 + 0.8, 2.5, 2.0, 0.8, cfg.seg(32)),
        cyl(x, y, z0 + 1.0, r, z1 - z0 - 3.0, cfg.seg(32)),
        cone(x, y, z1 - 2.2, r, r + 1.2, 1.2, cfg.seg(32)),
        bx(x - 3.2, x + 3.2, y - 3.2, y + 3.2, z1 - 1.05, z1),
    ];
    // an astragal ring under the capital
    if !cfg.fdm {
        parts.push(cyl(x, y, z1 - 3.2, r + 0.35, 0.6, cfg.seg(32)));
    }
    union(&parts)
}

/// Two extra iron bars (with the dressing's mullion and transom they make a grille) in a window
/// opening dict, face-local, clipped to the opening.
fn barred(cfg: &Cfg, o: Opening, t: f64) -> Manifold {
    let mf = cfg.min_feature().max(1.0);
    let (u, w) = (o.u, o.w);
    let bars = [-w / 4.0 - 0.2, w / 4.0 + 0.2]
        .into_iter()
        .map(|du| bx(u + du - mf / 2.0, u + du + mf / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, o.z0, o.z0 + o.h))
        .collect::<Vec<_>>();
    &union(&bars) ^ &opening_cut(cfg, &o, t)
}

/// Balance scales on a counter top at z: foot, pillar, beam and two pans on rods.
fn scales(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let rr = cfg.fdm_min(0.45, 0.55);
    let zb = z + 5.0;
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.1, z + 0.9),
        rod(v(x, y, z + 0.8), v(x, y, zb + 0.4), rr, cfg.seg(12)),
        rod(v(x - 3.2, y, zb), v(x + 3.2, y, zb), rr, cfg.seg(12)),
    ];
    for s in [-1.0, 1.0] {
        parts.push(cyl(x + s * 3.2, y, z - 0.1, 1.4, 0.7, cfg.seg(24)));
        parts.push(rod(v(x + s * 3.2, y, z + 0.5), v(x + s * 3.2, y, zb + 0.1), rr, cfg.seg(12)));
    }
    union(&parts)
}

/// Iron-bound strongbox with a rounded lid, two bands and a hasp.
fn strongbox(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = bx(x - 4.0, x + 4.0, y - 2.5, y + 2.5, z - 0.1, z + 4.0);
    let lid = &cyl_x(y, z + 4.0, 2.5, x - 4.0, x + 4.0, cfg.seg(32)) ^ &bx(x - 5.0, x + 5.0, y - 3.0, y + 3.0, z + 3.99, z + 8.0);
    let mut parts = vec![body, lid];
    let bw = cfg.fdm_min(0.9, 1.1);
    for dx in [-2.6, 2.6] {
        parts.push(bx(x + dx - bw / 2.0, x + dx + bw / 2.0, y - 2.8, y + 2.8, z - 0.1, z + 4.0));
        parts.push(
            &cyl_x(y, z + 4.0, 2.8, x + dx - bw / 2.0, x + dx + bw / 2.0, cfg.seg(32))
                ^ &bx(x - 5.0, x + 5.0, y - 3.0, y + 3.0, z + 3.99, z + 8.0),
        );
    }
    parts.push(bx(x - 1.0, x + 1.0, y - 2.9, y - 2.3, z + 2.2, z + 4.6));
    union(&parts)
}

/// Barrel on its side, axis along X before `yaw`, sunk 0.3 mm into the surface at z.
fn lying_barrel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, yaw: f64) -> Manifold {
    barrel(cfg, 0.0, 0.0, -h / 2.0, r, h).rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, yaw).translate(x, y, z + r - 0.3)
}
