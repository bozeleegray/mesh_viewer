//! Japan-Inspired Village (#230): Thatched Farmhouse (#231, `jp_farmhouse`, 3x2).
//!
//! Large farmhouse under a very steep, thick thatched hip-and-gable roof built with the curved roof kit
//! (village_hip::hip_roof, #136). Timber post-and-beam walls with plaster panels on a stone footing, latticed
//! windows and a sliding plank door. Inside, an earth-floor work area (stone cooking stove, water jar) and
//! a raised wooden floor with a sunken hearth (kettle on a trivet over the ash). A raised plank veranda runs
//! along the front. Two pieces: walls (with base, interior and veranda) and the removable roof; latticed
//! smoke vents are set in both gable triangles. Original design; not a copy of a specific building.
use crate::geom::v;
use crate::kits::japan::{pits, sliding_door, stove};
use crate::kits::village::{
    arange, bx, cone, cyl, diff, hull, minmax, on_face, prism, rod, sign, sphere, union, Opening, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::lattice_screen;
use crate::kits::village_walls::{stone_texture, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// wall shell; the roof adds a 5 mm eave all round
const W: f64 = 64.0;
/// wall shell; the roof adds a 5 mm eave all round
const D: f64 = 34.0;
/// wall shell; the roof adds a 5 mm eave all round
const HW: f64 = 36.0;
/// earth floor (doma) to the left, raised floor to the right
const X_SPLIT: f64 = -8.0;
const Z_RAISED: f64 = 7.0;
const OE: f64 = 5.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(231);
    let (w, d_, hw) = (W, D, HW);
    // doma door: center (face-local u), width
    let (dz, dw) = (-18.0, 13.0);
    let win = Opening { kind: "window", z0: 15.0, w: 9.0, h: 10.0, shutters: false, ..Opening::default() };
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: dz, z0: FLOOR, w: dw, h: 31.0, ..Opening::default() },
                Opening { u: 6.0, ..win.clone() },
                Opening { u: 21.0, ..win.clone() },
            ],
        ),
        ("back", vec![Opening { u: -14.0, ..win.clone() }, Opening { u: 12.0, ..win.clone() }]),
        ("left", vec![Opening { u: 0.0, ..win.clone() }]),
        ("right", vec![Opening { u: 0.0, ..win }]),
    ];
    let mut body = walls(cfg, w, d_, hw, &faces, "timber", &mut rng, 4.0, 0.0, T, FLOOR);
    // latticed windows: clear the default glazing bars, fill the opening with a lattice screen
    for &(face, ref ops) in &faces {
        for o in ops {
            if o.kind != "window" {
                continue;
            }
            body = &body - &on_face(&bx(o.u - o.w / 2.0, o.u + o.w / 2.0, -0.1, T + 0.1, o.z0, o.z0 + o.h), face, w, d_);
            body = &body + &on_face(&lattice_screen(cfg, o.u, o.z0, o.w, o.h, T), face, w, d_);
        }
    }
    let body = &body
        + &on_face(&sliding_door(cfg, dz + dw / 2.0 + 0.3, dz + dw / 2.0 + 0.3 + dw, FLOOR + 0.2, FLOOR + 30.2), "front", w, d_);
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    // earth-floor work area (doma): packed earth, stove against the back wall, water jar, step up
    let body = &body - &pits(cfg, ix0, X_SPLIT - 2.6, iy0, iy1, FLOOR, &mut rng, 0.35);
    let stove_ = stove(cfg, ix0 + 1.0, ix0 + 11.0, iy1 - 5.5, iy1 + 0.1, FLOOR, 6.0);
    let jar = cone(ix0 + 3.2, iy0 + 3.5, FLOOR - 0.2, 2.4, 2.0, 5.0, 40);
    let jar = diff(
        &(&jar + &cyl(ix0 + 3.2, iy0 + 3.5, FLOOR + 4.6, 2.3, cfg.fdm_min(0.8, 1.0), 40)),
        &[cyl(ix0 + 3.2, iy0 + 3.5, FLOOR + 2.5, cfg.pick(1.5, 0.9), 5.0, 32)],
    );
    let step = bx(X_SPLIT - 2.6, X_SPLIT + 0.1, -6.0, 6.0, FLOOR - 0.2, FLOOR + 2.4);
    // raised wooden floor with a sunken hearth
    let floor = bx(X_SPLIT, ix1 + 0.1, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, Z_RAISED);
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(iy0 + 3.0, iy1 - 0.5, 3.0)
        .into_iter()
        .map(|y| bx(X_SPLIT - 1.0, ix1, y - g / 2.0, y + g / 2.0, Z_RAISED - 0.3, Z_RAISED + 1.0))
        .collect::<Vec<_>>();
    let [hcut, hearth_] = hearth(cfg, 12.0, 0.0);
    let floor = diff(&floor, &[grooves, vec![hcut]].concat());
    // edge beam
    let edge = bx(X_SPLIT - 0.6, X_SPLIT + 0.4, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, Z_RAISED + 0.3);
    let body = union(&[body, stove_, jar, step, floor, edge, hearth_]);
    // detail pass: chest, bedding and a low table on the raised floor; rice bales and a mortar in the doma
    let body = union(&[
        body,
        chest(cfg, 20.0, 28.6, iy1 - 4.2, iy1 + 0.1, Z_RAISED, 8.0),
        bedding(24.0, iy0 + 3.4, Z_RAISED),
        low_table(cfg, 1.0, 7.0, Z_RAISED),
        rice_bale(ix0 + 2.6, 4.2, FLOOR - 0.1, 6.0, 1.9),
        rice_bale(ix0 + 6.7, 4.2, FLOOR - 0.1, 6.0, 1.9),
        rice_bale(ix0 + 4.65, 4.2, FLOOR + 3.3, 6.0, 1.9),
        mortar(cfg, -15.0, -6.5, FLOOR),
    ]);
    // veranda along the front (raised plank deck on a stone footing) and step stones
    let (vx0, vx1) = (-6.0, w / 2.0);
    let (vy0, vy1) = (-d_ / 2.0 - 6.5, -d_ / 2.0 + 0.1);
    let deck = bx(vx0, vx1, vy0, vy1, 0.0, Z_RAISED);
    let dg = arange(vy0 + 2.2, vy1 - 0.5, 2.2)
        .into_iter()
        .map(|y| bx(vx0 - 1.0, vx1 + 1.0, y - g / 2.0, y + g / 2.0, Z_RAISED - 0.3, Z_RAISED + 1.0))
        .collect::<Vec<_>>();
    let deck = diff(&deck, &dg);
    let foot = stone_texture(vx1 - vx0, 0.0, 3.0, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.25, 0.5], false, 0.0).translate(
        (vx0 + vx1) / 2.0,
        vy0,
        0.0,
    );
    let nosing = bx(vx0, vx1, vy0 - 0.5, vy0 + 1.2, Z_RAISED - 1.4, Z_RAISED);
    let ends = vec![stone_texture(vy1 - vy0, 0.0, 3.0, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.25, 0.5], false, 0.0)
        .rotate(0.0, 0.0, -90.0)
        .translate(vx0, (vy0 + vy1) / 2.0, 0.0)];
    let stones =
        vec![bx(8.0, 16.0, -25.0, vy0 + 0.1, 0.0, 3.5), bx(dz - 6.0, dz + 6.0, -21.5, -d_ / 2.0 + 0.1, 0.0, FLOOR - 0.2)];
    // ground: packed-earth apron over the footprint
    // FDM: pits leave >= 1.1 mm under them
    let za = cfg.pick(1.0, 1.6);
    let apron = bx(-37.6, 37.6, -24.9, 24.9, 0.0, za);
    let apron = diff(
        &apron,
        &[&pits(cfg, -37.6, 37.6, -24.9, 24.9, za, &mut rng, 0.2) - &bx(-w / 2.0, w / 2.0, -d_ / 2.0 - 6.6, d_ / 2.0, -1.0, 5.0)],
    );
    let walls_piece =
        union(&[vec![body, deck, foot, nosing], ends, stones, vec![apron, firewood(-24.0, -4.0, d_ / 2.0 + 0.1, za)]].concat());
    // roof: steep thick thatch, hip-and-gable, raised ridge ends, latticed smoke vents in the gables
    let (roof, info) = hip_roof(cfg, w, d_, hw, "thatch", Some(10.0), OE, 0.6, 2.1, 1.5, 0.0, None, T, 3.0, Some(3.0), DRESS);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zg = outline[0][1];
    let prof = info.profile;
    let z0 = info.eave_z + info.fascia;
    // vent half-width
    let vh = 4.5;
    let v_top = b - (vh + 1.6);
    let (zv0, zv1) = (zg + 2.5, z0 + prof.f(v_top) - 1.0);
    let rc = cfg.pick(1.0, 1.2);
    let bw = cfg.fdm_min(0.7, 1.1);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    let gw = cfg.pick(0.34, 0.6);
    // gable outline shrunk by 1 mm: board grooves stay inside the gable face
    let tri = outline.iter().copied().map(|[y, z]| [sign(y) * (y.abs() - 1.0).max(0.0), z - 1.0]).collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        let xo = s * xg;
        let [xa, xb] = minmax(xo, xo - s * rc);
        cuts.push(bx(xa, xb + 0.01 * s, -vh, vh, zv0, zv1));
        for y in arange(-vh + 1.5, vh - 0.7, 1.5) {
            adds.push(bx(xa, xb, y - bw / 2.0, y + bw / 2.0, zv0 - 0.1, zv1 + 0.1));
        }
        let [fx0, fx1] = minmax(xo - s * 0.1, xo + s * 0.6);
        let frame = &bx(fx0, fx1, -vh - 1.0, vh + 1.0, zv0 - 1.0, zv1 + 1.0) - &bx(fx0 - 1.0, fx1 + 1.0, -vh, vh, zv0, zv1);
        adds.push(frame);
        let gp = prism(&tri, xo - 1.0, xo + 1.0);
        for y in arange(-b + 2.6, b - 1.0, 2.6) {
            if y.abs() < vh + 1.4 {
                continue;
            }
            let [gx0, gx1] = minmax(xo, xo - s * 0.3);
            cuts.push(&bx(gx0 - 0.01, gx1 + 0.01, y - gw / 2.0, y + gw / 2.0, zg - 1.0, zv1 + 30.0) ^ &gp);
        }
    }
    let roof = union(&[vec![diff(&roof, &cuts)], adds].concat());
    Ok(Built { pieces: vec![("walls", walls_piece), ("roof", roof)], info: Vec::new() })
}

/// Sunken hearth in the raised floor: a square pit with a wooden frame, ash bed, crossed firewood
/// and an iron kettle on a three-legged trivet. Returns (cut, add).
fn hearth(cfg: &Cfg, cx: f64, cy: f64) -> [Manifold; 2] {
    let a = 5.0;
    let zb = Z_RAISED - 3.0;
    let cut = bx(cx - a, cx + a, cy - a, cy + a, zb, Z_RAISED + 1.0);
    let fw = cfg.fdm_min(1.0, 1.2);
    let frame = &bx(cx - a - fw, cx + a + fw, cy - a - fw, cy + a + fw, Z_RAISED - 0.5, Z_RAISED + 0.4)
        - &bx(cx - a, cx + a, cy - a, cy + a, zb, Z_RAISED + 2.0);
    let ash = &sphere(1.0, 48).scale(a * 0.8, a * 0.8, 1.0).translate(cx, cy, zb)
        ^ &bx(cx - a, cx + a, cy - a, cy + a, zb - 0.1, zb + 2.0);
    let rr = cfg.r_haft(0.55);
    let logs = vec![
        rod(v(cx - 3.2, cy - 2.0, zb + 0.7), v(cx + 3.2, cy + 2.0, zb + 0.9), rr, cfg.seg(24)),
        rod(v(cx - 3.0, cy + 2.2, zb + 0.9), v(cx + 3.0, cy - 2.2, zb + 0.7), rr, cfg.seg(24)),
    ];
    let zt = zb + 3.6;
    let legs = [90.0_f64, 210.0, 330.0]
        .into_iter()
        .map(|x| x.to_radians())
        .map(|t| {
            rod(
                v(cx + 2.6 * t.cos(), cy + 2.6 * t.sin(), zb + 0.2),
                v(cx + 1.6 * t.cos(), cy + 1.6 * t.sin(), zt),
                rr,
                cfg.seg(24),
            )
        })
        .collect::<Vec<_>>();
    let ring = &cyl(cx, cy, zt - 0.6, 2.1, cfg.fdm_min(0.6, 1.0), 32) - &cyl(cx, cy, zt - 1.0, cfg.pick(1.2, 0.9), 3.0, 24);
    let kettle = &sphere(1.0, 48).scale(2.4, 2.4, 1.9).translate(cx, cy, zt + 1.0)
        ^ &bx(cx - 3.0, cx + 3.0, cy - 3.0, cy + 3.0, zt - 0.3, zt + 4.0);
    let lid = &cyl(cx, cy, zt + 2.6, 1.3, 0.6, 32) + &cyl(cx, cy, zt + 3.1, 0.6, 0.8, 16);
    let spout = rod(v(cx + 1.8, cy, zt + 1.2), v(cx + 3.4, cy, zt + 2.3), cfg.r_haft(0.5), cfg.seg(24));
    [cut, union(&[vec![frame, ash, ring, kettle, lid, spout], logs, legs].concat())]
}

/// Wooden drawer chest against a wall: stacked drawers (grooved fronts on resin), drawer pulls and
/// iron corner plates, on a plinth.
fn chest(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, h: f64) -> Manifold {
    let mut parts = vec![bx(x0, x1, y0, y1, z0 - 0.1, z0 + h)];
    let n = 3;
    let dh = (h - 0.6) / n as f64;
    // drawers face -y
    let ry = y0;
    if !cfg.fdm {
        parts = vec![diff(
            &parts[0],
            &[
                (1..n)
                    .map(|k| {
                        bx(
                            x0 + 0.3,
                            x1 - 0.3,
                            ry - 0.1,
                            ry + 0.25,
                            z0 + 0.6 + k as f64 * dh - 0.12,
                            z0 + 0.6 + k as f64 * dh + 0.12,
                        )
                    })
                    .collect::<Vec<_>>(),
                vec![bx((x0 + x1) / 2.0 - 0.12, (x0 + x1) / 2.0 + 0.12, ry - 0.1, ry + 0.25, z0 + 0.6, z0 + 0.6 + dh)],
            ]
            .concat(),
        )];
    }
    let pr = cfg.pick(0.35, 0.5);
    for k in 0..n {
        let zc = z0 + 0.6 + (k as f64 + 0.5) * dh;
        for xc in [(x0 * 3.0 + x1) / 4.0, (x0 + 3.0 * x1) / 4.0] {
            parts.push(sphere(pr, 10).translate(xc, ry - 0.05, zc));
        }
    }
    let cp = cfg.fdm_min(0.3, 0.5);
    for xc in [x0, x1] {
        parts.push(bx(xc - 0.6, xc + 0.6, ry - cp, ry + 0.6, z0 + h - 1.4, z0 + h + 0.05));
    }
    union(&parts)
}

/// Rolled futon and a folded quilt stacked on it, lying along X.
fn bedding(x: f64, y: f64, z: f64) -> Manifold {
    let roll = rod(v(x - 3.2, y, z + 1.4), v(x + 3.2, y, z + 1.4), 1.5, 24);
    let ends = [-1.0, 1.0]
        .into_iter()
        .map(|s| sphere(1.0, 20).scale(0.4, 1.5, 1.5).translate(x + s * 3.2, y, z + 1.4))
        .collect::<Vec<_>>();
    let quilt = bx(x - 2.8, x + 2.8, y - 1.6, y + 1.6, z + 2.6, z + 3.8);
    let tie = bx(x - 0.35, x + 0.35, y - 1.65, y + 1.65, z + 0.2, z + 2.8);
    union(&[vec![roll, quilt, tie], ends].concat())
}

/// Low table with four cushions round it, a teapot and two cups.
fn low_table(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let lr = cfg.fdm_min(0.4, 0.5);
    let mut parts = vec![bx(x - 3.0, x + 3.0, y - 2.0, y + 2.0, z + 3.2 - cfg.fdm_min(0.8, 1.0), z + 3.2)];
    for dx in [-2.5, 2.5] {
        for dy in [-1.5, 1.5] {
            parts.push(bx(x + dx - lr, x + dx + lr, y + dy - lr, y + dy + lr, z - 0.1, z + 2.5));
        }
    }
    for [cx, cy] in [[x - 4.8, y], [x + 4.8, y], [x, y + 3.8]] {
        parts.push(hull(&{
            let mut list = Vec::new();
            for a in [-1.4, 1.4] {
                for b in [-1.4, 1.4] {
                    list.push(sphere(0.5, 12).translate(cx + a, cy + b, z + 0.45));
                }
            }
            list
        }));
    }
    parts.push(sphere(1.0, 16).scale(1.0, 1.0, 0.8).translate(x - 0.6, y, z + 3.9));
    parts.push(rod(v(x + 0.2, y, z + 3.9), v(x + 1.0, y, z + 4.5), cfg.r_haft(0.4), 8));
    for cx in [x + 1.6, x - 2.2] {
        parts.push(cyl(cx, y - 1.0, z + 3.15, 0.55, 0.9, 12));
    }
    union(&parts)
}

/// Straw rice bale lying along Y: a barrel of straw with three rope bands and flat ends.
fn rice_bale(x: f64, y: f64, z: f64, l: f64, r: f64) -> Manifold {
    let b = rod(v(x, y - l / 2.0, z + r), v(x, y + l / 2.0, z + r), r, 24);
    let bands = [y - l / 3.0, y, y + l / 3.0]
        .into_iter()
        .map(|yy| rod(v(x, yy - 0.3, z + r), v(x, yy + 0.3, z + r), r + 0.3, 24))
        .collect::<Vec<_>>();
    union(&[vec![b], bands].concat())
}

/// Wooden rice mortar (a waisted log) with a long pestle leaning in it.
fn mortar(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let m = union(&[cone(x, y, z - 0.1, 2.4, 2.0, 2.0, 32), cone(x, y, z + 1.9, 2.0, 2.5, 2.2, 32)]);
    let m = &m - &cone(x, y, z + 2.8, 1.5, 1.7, 3.0, 32);
    let pestle = rod(v(x, y, z + 2.9), v(x + 3.0, y + 1.6, z + 14.0), cfg.r_haft(0.6), 12);
    union(&[m, pestle])
}

/// Split firewood stacked against the back wall outside, under the eaves: three rows along X.
fn firewood(x0: f64, x1: f64, y0: f64, z0: f64) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let r = 0.85;
    for row in 0..3 {
        for (_, y) in arange(y0 + r, y0 + 4.2, 1.6).into_iter().enumerate() {
            parts.push(rod(v(x0, y, z0 + r + row as f64 * 1.5), v(x1, y, z0 + r + row as f64 * 1.5), r, 10));
        }
    }
    for x in [x0 + 0.2, x1 - 0.2] {
        parts.push(bx(x - 0.5, x + 0.5, y0, y0 + 4.4, z0 - 0.1, z0 + 5.2));
    }
    union(&parts)
}
