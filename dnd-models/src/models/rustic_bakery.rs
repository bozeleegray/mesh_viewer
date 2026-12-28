//! Half-timber bakehouse on a fieldstone plinth. A domed clay oven on a stone base is built out from
//! the back wall, with its own small stone chimney rising clear of the roof's back eave; the oven mouth
//! opens into the room over a stone apron. The street front has a serving hatch with shutters folded
//! open and a counter shelf (loaves on it) and a hanging sign with a loaf emblem. The door is in the
//! east end wall. Inside: a kneading table, flour sacks and bin, a bread rack, bread baskets, a peel and an
//! oven rake. Two pieces: walls (with the oven) and a removable thatched roof.
use crate::geom::{V3, v};
use crate::kits::village::{
    FLOOR, G, Opening, T, add2, arange, bx, cone, cyl, cyl_y, diff, hull, on_face, prism, revolve, rod, scale2, section, sphere,
    sub2, union,
};
use crate::kits::village_walls::{floor_flags, gable_roof, stone_texture, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 152;
    let mut rng = Rng::new(seed as u64);
    // 42.8 x 30; the oven takes the back of the footprint
    let (w, d) = (2.0 * G - 8.0, 30.0);
    // body centre: front at -17.5, back at +12.5 (world)
    let yc = -2.5;
    let hw = 36.0;
    let plinth = 6.0;
    let (hatch_u, hatch_w, hatch_z) = (-6.0, 14.0, 15.0);
    let faces = vec![
        (
            "front",
            vec![Opening { kind: "window", u: hatch_u, z0: hatch_z, w: hatch_w, h: 10.0, shutters: true, ..Default::default() }],
        ),
        ("right", vec![Opening { kind: "door", u: 4.0, z0: FLOOR, w: 11.0, h: 31.0, leaf: "left", ..Default::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 15.0, w: 8.0, h: 10.0, shutters: true, ..Default::default() }]),
        ("back", vec![Opening { kind: "window", u: -15.5, z0: 17.0, w: 6.0, h: 8.0, shutters: false, ..Default::default() }]),
    ];
    let mut body = walls(cfg, w, d, hw, &faces, "timber", &mut rng, plinth, 0.0, 2.4, 2.0);
    // always drawn: keeps the rng sequence
    let flags = floor_flags(w, d, FLOOR, &mut rng, 2.4, 4.6);
    // FDM: the 0.4 mm joints are below one extrusion line
    if !cfg.fdm {
        body = &body - &flags;
    }
    // a serving hatch has no glazing bars: clear the window's mullion and transom out of the opening
    let body = &body
        - &on_face(&bx(hatch_u - hatch_w / 2.0, hatch_u + hatch_w / 2.0, -0.1, T + 0.1, hatch_z, hatch_z + 10.0), "front", w, d);
    let body = &body + &on_face(&counter(hatch_u, hatch_w, hatch_z), "front", w, d);
    let mut rng_b = Rng::new((seed + 3) as u64);
    let loaves = vec![
        loaf(cfg, hatch_u - 4.0, -2.4, hatch_z, 5.2, 2.2, 1.5, true, 3),
        loaf(cfg, hatch_u + 1.5, -2.6, hatch_z, 4.6, 2.0, 1.4, true, 3),
        cob(cfg, hatch_u + 6.5, -2.4, hatch_z, 1.7, 1.5),
    ];
    let body = &body + &on_face(&union(&loaves), "front", w, d);
    let body = &body + &on_face(&bakers_sign(cfg, 15.0, 31.0), "front", w, d);
    // oven: stone base, clay dome with coursing, arched mouth into the room, chimney
    // back wall outer face (centred coords)
    let yb = d / 2.0;
    // base half-width, base back face
    let (ox, oy1) = (11.0, yb + 11.3);
    // oven floor / base top
    let zb = 8.0;
    let r = 10.0;
    let base = bx(-ox, ox, yb - 0.3, oy1, 0.0, zb);
    let mut tex = Vec::new();
    tex.push(
        stone_texture(2.0 * ox, 0.0, zb, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], true, 0.0)
            .rotate(0.0, 0.0, 180.0)
            .translate(0.0, oy1, 0.0),
    );
    let ly = oy1 - yb;
    tex.push(
        stone_texture(ly, 0.0, zb, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0)
            .rotate(0.0, 0.0, -90.0)
            .translate(-ox, yb + ly / 2.0, 0.0),
    );
    tex.push(
        stone_texture(ly, 0.0, zb, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.2, 0.45], false, 0.0)
            .rotate(0.0, 0.0, 90.0)
            .translate(ox, yb + ly / 2.0, 0.0),
    );
    // flat coping on the base
    let cap = bx(-ox - 0.5, ox + 0.5, yb - 0.3, oy1 + 0.5, zb - 0.01, zb + 0.9);
    let keep = bx(-50.0, 50.0, yb - 0.3, 50.0, zb, 50.0);
    let dome = &sphere(r, cfg.seg(96)).translate(0.0, yb, zb + 0.5) ^ &keep;
    // clay coursing: V grooves round the dome, cut along the surface normal so neither edge leaves a
    // feather lip (a horizontal slab cut leaves a thin wedge over each groove where the dome is flat)
    let (gw, gd) = (cfg.pick(0.5, 0.8), cfg.pick(0.3, 0.45));
    let mut grooves = Vec::new();
    // heights above the dome centre
    for zr in if !cfg.fdm { vec![2.5, 5.3, 7.7] } else { vec![2.5, 5.3] } {
        let a = (zr / r).asin();
        let (n, t) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
        let c = scale2(n, r);
        let prof = vec![
            add2(add2(c, scale2(scale2(t, gw), 1.0 / 2.0)), scale2(n, 1.0)),
            add2(sub2(c, scale2(scale2(t, gw), 1.0 / 2.0)), scale2(n, 1.0)),
            sub2(c, scale2(scale2(t, gw), 1.0 / 2.0)),
            sub2(c, scale2(n, gd)),
            add2(c, scale2(scale2(t, gw), 1.0 / 2.0)),
        ];
        // counter-clockwise
        let cs =
            section(&prof.iter().rev().copied().collect::<Vec<_>>().into_iter().map(|[px, py]| [px, py]).collect::<Vec<_>>());
        grooves.push(&revolve(&cs, cfg.seg(96)).translate(0.0, yb, zb + 0.5) ^ &bx(-50.0, 50.0, yb + 0.6, 50.0, -50.0, 50.0));
    }
    let dome = diff(&dome, &grooves);
    // chimney: square stone flue rising from the dome, clear of the back eave (eave at yb + 2.6)
    let (cx, cy, cw) = (-4.5, yb + 7.0, 4.2);
    let ctop = hw + 5.0;
    let chim = bx(cx - cw / 2.0, cx + cw / 2.0, cy - cw / 2.0, cy + cw / 2.0, zb + 2.0, ctop);
    // FDM: no 0.3 mm courses
    let ctex = (if !cfg.fdm { arange(zb + r * 0.9, ctop - 1.5, 2.4) } else { Vec::new() })
        .into_iter()
        .map(|z| {
            &bx(cx - cw / 2.0 - 0.1, cx + cw / 2.0 + 0.1, cy - cw / 2.0 - 0.1, cy + cw / 2.0 + 0.1, z, z + 0.3)
                - &bx(cx - cw / 2.0 + 0.3, cx + cw / 2.0 - 0.3, cy - cw / 2.0 + 0.3, cy + cw / 2.0 - 0.3, z - 1.0, z + 1.0)
        })
        .collect::<Vec<_>>();
    let chim = diff(&chim, &ctex);
    let ccap = bx(cx - cw / 2.0 - 0.6, cx + cw / 2.0 + 0.6, cy - cw / 2.0 - 0.6, cy + cw / 2.0 + 0.6, ctop, ctop + 1.2);
    let ccap = hull(&[bx(cx - cw / 2.0, cx + cw / 2.0, cy - cw / 2.0, cy + cw / 2.0, ctop - 0.6, ctop - 0.59), ccap.clone()]);
    let flue = bx(cx - 1.0, cx + 1.0, cy - 1.0, cy + 1.0, ctop - 4.0, ctop + 2.0);
    let oven = union(&[base, union(&tex), cap, dome, diff(&union(&[chim, ccap]), &[flue])]);
    let body = &body + &oven;
    // oven mouth: arched opening through the back wall into a hollow in the dome, over a stone apron
    let (mw, mh) = (7.0, 6.0);
    let mz = zb + 0.9;
    let mouth = &bx(-mw / 2.0, mw / 2.0, yb - T - 1.0, yb + 5.5, mz, mz + mh - mw / 2.0)
        + &cyl_y(0.0, mz + mh - mw / 2.0, mw / 2.0, yb - T - 1.0, yb + 5.5, 48);
    let body = &body - &mouth;
    let yi = yb - T;
    let apron = bx(-6.5, 6.5, yi - 4.0, yi + 0.1, FLOOR - 0.3, mz);
    let ap_tex =
        [-3.3, 0.0, 3.3].into_iter().map(|x| bx(x - 0.17, x + 0.17, yi - 4.1, yi, mz - 0.3, mz + 0.1)).collect::<Vec<_>>();
    // arch ring and jambs stand proud of the wall face
    let ad = cfg.pick(0.6, 1.0);
    let arch = &cyl_y(0.0, mz + mh - mw / 2.0, mw / 2.0 + 1.6, yi - ad, yi + 0.1, 48)
        - &cyl_y(0.0, mz + mh - mw / 2.0, mw / 2.0, yi - 1.0, yi + 1.0, 48);
    let arch = &arch - &bx(-20.0, 20.0, yi - 1.0, yi + 1.0, 0.0, mz + mh - mw / 2.0);
    let jambs = vec![
        bx(-mw / 2.0 - 1.6, -mw / 2.0, yi - ad, yi + 0.1, mz, mz + mh - mw / 2.0),
        bx(mw / 2.0, mw / 2.0 + 1.6, yi - ad, yi + 0.1, mz, mz + mh - mw / 2.0),
    ];
    let body = &(&body + &diff(&apron, &ap_tex)) + &union(&[vec![arch], jambs].concat());
    // firewood stack against the east side of the oven base
    let body = &body + &logs(cfg, ox - 0.3, yb + 1.5, oy1 - 0.5, &mut rng_b);
    // interior: kneading table, flour sacks, bread peel leaning by the oven
    let ix0 = -w / 2.0 + T;
    let tt = cfg.fdm_min(1.2, 1.4);
    let tz = FLOOR + 10.0;
    let (tx0, tx1, ty0, ty1) = (ix0 + 1.0, ix0 + 7.5, -9.0, 6.0);
    let mut table = vec![bx(tx0, tx1, ty0, ty1, tz - tt, tz)];
    table.extend([tx0 + 1.0, tx1 - 1.0].into_iter().flat_map(|x| {
        [ty0 + 1.0, ty1 - 1.0].into_iter().map(move |y| bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, FLOOR - 0.3, tz - tt + 0.05))
    }));
    let trough = diff(
        &bx(tx0 + 0.6, tx1 - 0.6, ty0 + 2.0, ty0 + 9.0, tz - 0.05, tz + 2.4),
        &[bx(
            tx0 + 0.6 + cfg.fdm_min(0.8, 1.1),
            tx1 - 0.6 - cfg.fdm_min(0.8, 1.1),
            ty0 + 2.0 + cfg.fdm_min(0.8, 1.1),
            ty0 + 9.0 - cfg.fdm_min(0.8, 1.1),
            tz + 0.8,
            tz + 3.0,
        )],
    );
    let dough = &sphere(1.0, 32).scale(1.8, 2.4, 1.0).translate((tx0 + tx1) / 2.0, ty0 + 5.5, tz + 0.8)
        ^ &bx(-50.0, 50.0, -50.0, 50.0, tz + 0.8, 50.0);
    let cobs = vec![cob(cfg, (tx0 + tx1) / 2.0, ty1 - 2.5, tz, 1.6, 1.4)];
    let mut sacks = Vec::new();
    for V3([sx, sy, h]) in [v(w / 2.0 - T - 3.2, -d / 2.0 + T + 3.2, 7.0), v(w / 2.0 - T - 3.0, -d / 2.0 + T + 9.6, 6.0)] {
        let sk = &sphere(1.0, 40).scale(2.8, 2.8, h / 2.0).translate(sx, sy, FLOOR + h / 2.0 - 0.6)
            ^ &bx(-50.0, 50.0, -50.0, 50.0, FLOOR - 0.3, 50.0);
        let neck = cone(sx, sy, FLOOR + h - 1.4, 1.2, 0.8, 2.4, 24);
        let tie = cyl(sx, sy, FLOOR + h - 0.4, 1.35, cfg.fdm_min(0.6, 1.0), 24);
        sacks.push(union(&[sk, neck, tie]));
    }
    // sacks sit on the right half, clear of the door swing (the door is in the right wall toward the back)
    let peel_x = 10.5;
    let rr = cfg.r_haft(0.5);
    let pt = cfg.fdm_min(0.8, 1.1);
    let handle = rod(v(peel_x, yi - 2.6, FLOOR - 0.2), v(peel_x, yi - 0.9, FLOOR + 20.0), rr, cfg.seg(24));
    let blade = prism(
        &[[yi - 0.9 - pt, FLOOR + 19.5], [yi - 0.9, FLOOR + 19.5], [yi - 0.2, FLOOR + 27.5], [yi - 0.2 - pt, FLOOR + 27.5]],
        peel_x - 2.6,
        peel_x + 2.6,
    );
    let blade = &blade + &bx(peel_x - 2.6, peel_x + 2.6, yi - 0.25, yi + 0.1, FLOOR + 26.0, FLOOR + 27.5);
    // bread rack west of the oven mouth, baskets along the front wall east of the hatch, a flour bin
    // beside the kneading table and an oven rake leaning beside the peel (the door swing stays clear)
    let kit = vec![
        bread_rack(cfg, -16.5, -6.6, yi),
        bread_basket(cfg, 4.5, -d / 2.0 + T + 2.8, 2.2, 3.0),
        bread_basket(cfg, 9.6, -d / 2.0 + T + 2.6, 1.9, 2.6),
        flour_bin(cfg, -8.0, -2.0, 5.0, 4.0, 5.0),
        oven_rake(cfg, 13.6, yi, rr),
    ];
    let inside = union(&[table, vec![trough, dough, handle, blade], cobs, sacks, kit].concat());
    let walls_piece = union(&[body, inside]).translate(0.0, yc, 0.0);
    // roof: steep thatch, timber gables
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 2.6, 2.0, 2.4, "timber", None, None, 3.0, None);
    Ok(Built { pieces: vec![("walls", walls_piece), ("roof", roof.translate(0.0, yc, 0.0))], info: Vec::new() })
}

/// Long loaf resting on z: a squashed half-ellipsoid with diagonal score cuts (resin only).
fn loaf(cfg: &Cfg, x: f64, y: f64, z: f64, length: f64, width: f64, height: f64, along_x: bool, scores: i64) -> Manifold {
    let [sx, sy] = if along_x { [length / 2.0, width / 2.0] } else { [width / 2.0, length / 2.0] };
    let b = sphere(1.0, cfg.seg(40)).scale(sx, sy, height).translate(x, y, z - 0.25);
    let b = &b ^ &bx(x - sx - 1.0, x + sx + 1.0, y - sy - 1.0, y + sy + 1.0, z, z + height + 1.0);
    if cfg.fdm || scores == 0 {
        return b.clone();
    }
    let mut cuts = Vec::new();
    for k in 0..scores {
        let f = (k as f64 + 0.5) / scores as f64 - 0.5;
        let c = bx(-0.17, 0.17, -width, width, -0.4, 0.4).rotate(0.0, 0.0, 35.0);
        let mut c = c.translate(f * length * 0.8, 0.0, height - 0.15);
        if !along_x {
            c = c.rotate(0.0, 0.0, 90.0);
        }
        cuts.push(c.translate(x, y, z));
    }
    diff(&b, &cuts)
}

/// Round loaf with a cross score on top.
fn cob(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let b = &sphere(1.0, cfg.seg(40)).scale(r, r, h).translate(x, y, z - 0.2)
        ^ &bx(x - r - 1.0, x + r + 1.0, y - r - 1.0, y + r + 1.0, z, z + h + 1.0);
    if cfg.fdm {
        return b.clone();
    }
    let g = cfg.pick(0.17, 0.3);
    diff(
        &b,
        &[bx(x - r, x + r, y - g, y + g, z + h - 0.35, z + h + 1.0), bx(x - g, x + g, y - r, y + r, z + h - 0.35, z + h + 1.0)],
    )
}

/// Bracket arm off the front wall (face-local, wall at y = 0, outside at -y) with a board hung
/// perpendicular to the wall and a loaf emblem in relief on both faces.
fn bakers_sign(cfg: &Cfg, x: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.5);
    let arm = bx(x - 0.6, x + 0.6, -7.2, 0.3, z - 0.6, z + 0.6);
    // curled arm tip
    let scroll = &cyl_y(x, z + 1.5, 1.3, -7.2, -6.0, 32) - &cyl_y(x, z + 1.5, cfg.pick(0.55, 0.3), -8.0, -5.0, 16);
    let brace = rod(v(x, -0.2, z - 4.5), v(x, -4.5, z - 0.3), rh, cfg.seg(24));
    let plate = bx(x - 1.6, x + 1.6, -0.6, 0.3, z - 5.5, z + 1.2);
    let hooks = [-6.2, -2.4].into_iter().map(|y| rod(v(x, y, z - 0.5), v(x, y, z - 2.4), rh, cfg.seg(24))).collect::<Vec<_>>();
    let board = bx(x - 0.6, x + 0.6, -6.9, -1.6, z - 8.6, z - 2.2);
    let rim = diff(&bx(x - 0.9, x + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), &[bx(x - 2.0, x + 2.0, -6.3, -2.2, z - 8.0, z - 2.8)]);
    let mut emblem = Vec::new();
    let rel = cfg.pick(0.45, 0.6);
    // loaf in relief on both faces: an elongated dome with three slashes
    for s in [-1.0, 1.0] {
        let xa = x + s * 0.6;
        let lo = sphere(1.0, cfg.seg(40)).scale(rel * 2.0, 1.9, 1.15).translate(xa, -4.25, z - 5.4);
        let mut lo =
            &lo ^ &(if s > 0.0 { bx(xa, xa + 2.0, -8.0, 0.0, z - 9.0, z) } else { bx(xa - 2.0, xa, -8.0, 0.0, z - 9.0, z) });
        if !cfg.fdm {
            for k in [-1.0, 0.0, 1.0] {
                let c = bx(-2.0, 2.0, -0.16, 0.16, -0.45, 0.45).rotate(50.0, 0.0, 0.0).translate(
                    xa + s * rel,
                    -4.25 + k * 0.95,
                    z - 5.3,
                );
                lo = &lo - &c;
            }
        }
        emblem.push(lo);
    }
    union(&[vec![arm, scroll, brace, plate, board, rim], hooks, emblem].concat())
}

/// Counter shelf under the serving hatch (face-local): a plank ledge 4.5 mm proud of the wall on a
/// 45-degree wedge, continuing through the wall as a narrow inner shelf, also on a 45-degree wedge.
fn counter(u: f64, w: f64, z0: f64) -> Manifold {
    let (x0, x1) = (u - w / 2.0 - 1.4, u + w / 2.0 + 1.4);
    let out = prism(&[[0.3, z0], [-4.5, z0], [-4.5, z0 - 1.2], [0.3, z0 - 6.0]], x0, x1);
    let inn = prism(&[[T - 0.1, z0], [T + 3.5, z0], [T + 3.5, z0 - 1.2], [T - 0.1, z0 - 4.8]], u - w / 2.0, u + w / 2.0);
    // fills the hatch opening's sill
    let deck = bx(u - w / 2.0, u + w / 2.0, -0.1, T + 0.1, z0 - 1.2, z0);
    let grooves =
        [-3.0, -1.5].into_iter().map(|y| bx(x0 - 1.0, x1 + 1.0, y - 0.17, y + 0.17, z0 - 0.3, z0 + 1.0)).collect::<Vec<_>>();
    diff(&union(&[out, inn, deck]), &grooves)
}

/// Firewood stack (logs along Y) against the oven plinth: 3-2-1 rows with end-grain rings.
fn logs(cfg: &Cfg, x0: f64, y0: f64, y1: f64, rng: &mut Rng) -> Manifold {
    let r = 1.6;
    let mut logs = Vec::new();
    for (row, n) in [(0.0, 3), (1.0, 2), (2.0, 1)] {
        let zc = 1.35 + row * (2.0 * r - 0.9);
        for k in 0..n {
            let xc = x0 + r + row * (r - 0.15) + k as f64 * (2.0 * r - 0.3);
            let (ya, yb) = (y0 + rng.uniform(0.0, 0.8), y1 - rng.uniform(0.0, 0.8));
            let mut lg = cyl_y(xc, zc, r * rng.uniform(0.97, 1.0), ya, yb, cfg.seg(32));
            // one growth ring on each end
            if !cfg.fdm {
                let ring =
                    &cyl_y(xc, zc, r * 0.55, ya - 1.0, ya + 0.25, 24) - &cyl_y(xc, zc, r * 0.55 - 0.3, ya - 2.0, ya + 1.0, 24);
                lg = &lg - &ring;
            }
            logs.push(lg);
        }
    }
    &union(&logs) ^ &bx(-100.0, 100.0, -100.0, 100.0, 0.0, 100.0)
}

/// Three-shelf bread rack against the back wall (inner face at y = yw, room at -y): two pairs of
/// posts, plank shelves let into the wall, long loaves and cobs on each shelf.
fn bread_rack(cfg: &Cfg, x0: f64, x1: f64, yw: f64) -> Manifold {
    let dp = 2.8;
    let pt = cfg.pick(1.0, 1.2);
    let bt = cfg.pick(0.8, 1.2);
    let ya = yw - dp;
    let mut parts = [x0 + pt / 2.0, x1 - pt / 2.0]
        .into_iter()
        .map(|x| bx(x - pt / 2.0, x + pt / 2.0, ya, ya + pt, FLOOR - 0.4, FLOOR + 18.6))
        .collect::<Vec<_>>();
    parts.extend(
        [x0 + pt / 2.0, x1 - pt / 2.0]
            .into_iter()
            .map(|x| bx(x - pt / 2.0, x + pt / 2.0, yw - pt, yw + 0.3, FLOOR - 0.4, FLOOR + 18.6)),
    );
    let mut loaves = Vec::new();
    for (k, zs) in [FLOOR + 3.0, FLOOR + 9.5, FLOOR + 16.0].into_iter().enumerate() {
        parts.push(bx(x0, x1, ya, yw + 0.3, zs - bt, zs));
        let mut x = x0 + 1.6;
        while x < x1 - 2.4 {
            if (k as i64 + x as i64) % 3 == 0 {
                loaves.push(cob(cfg, x + 0.8, ya + dp / 2.0, zs - 0.05, 1.1, 1.1));
                x += 2.6;
            } else {
                loaves.push(loaf(cfg, x + 0.9, ya + dp / 2.0, zs - 0.05, 3.6, 1.8, 1.2, false, 2));
                x += 2.3;
            }
        }
    }
    union(&[parts, loaves].concat())
}

/// Round wicker basket on the floor heaped with cobs: a solid body with weave grooves (resin only),
/// a proud rim and three cobs sitting in the top.
fn bread_basket(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let mut body = cone(x, y, FLOOR - 0.4, r, r + 0.4, h + 0.4, cfg.seg(40));
    // a 0.6 mm roll proud of the body top
    let rim = cyl(x, y, FLOOR + h - 0.9, r + 1.0, 0.9, cfg.seg(40));
    if !cfg.fdm {
        body = diff(
            &body,
            &arange(FLOOR + 0.8, FLOOR + h - 1.0, 1.0)
                .into_iter()
                .map(|z| {
                    &cyl(x, y, z, r + 1.0, 0.3, cfg.seg(40))
                        - &cyl(x, y, z - 0.5, r + 0.1 + 0.4 * (z - FLOOR) / h - 0.3, 1.3, cfg.seg(40))
                })
                .collect::<Vec<_>>(),
        );
    }
    let cobs = [0.3_f64, 2.4, 4.4]
        .into_iter()
        .map(|a| cob(cfg, x + 0.9 * r * a.cos(), y + 0.9 * r * a.sin() * 0.6, FLOOR + h - 0.4, 0.45 * r + 0.3, 0.5 * r + 0.3))
        .collect::<Vec<_>>();
    union(&[vec![body, rim], cobs].concat())
}

/// Lidded plank flour bin on two skids, with a strap across the lid and a scoop on top.
fn flour_bin(cfg: &Cfg, x: f64, y: f64, lx: f64, ly: f64, h: f64) -> Manifold {
    let bin = bx(x - lx / 2.0, x + lx / 2.0, y - ly / 2.0, y + ly / 2.0, FLOOR + 0.6, FLOOR + h);
    let skids = [y - ly / 2.0 + 0.9, y + ly / 2.0 - 0.9]
        .into_iter()
        .map(|yy| bx(x - lx / 2.0 + 0.3, x + lx / 2.0 - 0.3, yy - 0.6, yy + 0.6, FLOOR - 0.4, FLOOR + 0.7))
        .collect::<Vec<_>>();
    let lo = cfg.pick(0.4, 1.0);
    let lid = bx(
        x - lx / 2.0 - lo,
        x + lx / 2.0 + lo,
        y - ly / 2.0 - lo,
        y + ly / 2.0 + lo,
        FLOOR + h - 0.01,
        FLOOR + h + cfg.pick(0.8, 1.0),
    );
    let zl = FLOOR + h + cfg.pick(0.8, 1.0);
    let strap = bx(x - 0.6, x + 0.6, y - ly / 2.0 - 0.6, y + ly / 2.0 + 0.6, FLOOR + h - 1.2, zl + 0.2);
    let planks = (if !cfg.fdm { vec![FLOOR + 2.4, FLOOR + 4.2] } else { Vec::new() })
        .into_iter()
        .map(|z| {
            &bx(x - lx / 2.0 - 0.1, x + lx / 2.0 + 0.1, y - ly / 2.0 - 0.1, y + ly / 2.0 + 0.1, z - 0.15, z + 0.15)
                - &bx(x - lx / 2.0 + 0.3, x + lx / 2.0 - 0.3, y - ly / 2.0 + 0.3, y + ly / 2.0 - 0.3, z - 1.0, z + 1.0)
        })
        .collect::<Vec<_>>();
    let scoop = &cyl(x + lx / 4.0, y, zl - 0.2, 0.9, 1.0, 24)
        + &bx(x + lx / 4.0 - 0.4, x + lx / 4.0 + 0.4, y - 0.9 - 2.2, y - 0.6, zl - 0.2, zl + cfg.pick(0.6, 1.2));
    diff(&union(&[vec![bin, lid, strap, scoop], skids].concat()), &planks)
}

/// Oven rake (ash scraper) leaning on the back wall: a haft from the floor to a short cross blade
/// resting against the wall.
fn oven_rake(cfg: &Cfg, x: f64, yw: f64, rr: f64) -> Manifold {
    let handle = rod(v(x, yw - 2.4, FLOOR - 0.3), v(x, yw - 0.8, FLOOR + 22.0), rr, cfg.seg(24));
    let head = bx(x - 1.8, x + 1.8, yw - 1.0 - cfg.pick(0.8, 1.0), yw + 0.1, FLOOR + 21.0, FLOOR + 23.2);
    &handle + &head
}
