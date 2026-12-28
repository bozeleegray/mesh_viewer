//! ruin_necropolis
use crate::geom::{M3, V3, interp, v};
use crate::kits::infernal::bone;
use crate::kits::ruin::{
    Hole, PH, STOREY, course, crack, creeper, flags, gap, halfspace_cut, mound, paving_plate, rubble, sector, tuft, wall,
};
use crate::kits::ruin_props::{eye, fracture, inscription, jar, place, skull};
use crate::kits::village::{
    self, G, T, at, bounds, bx, cone, cyl, diff, field, hull, prism, revolve, rod, section, solid, sphere, union,
};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Func, add};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

/// plate half sizes
const NX: f64 = 1.5 * G;
/// plate half sizes
const NY: f64 = 0.5 * G;
/// width of a tomb
const TW: f64 = 23.6;
/// tomb floors
const ZF: f64 = PH + 1.0;
/// back faces
const YB: f64 = 12.0;
/// lip under the lift-off roof
const LIPR: f64 = 2.0;
/// its clearance to the wall core (inner stones stand 0.2 mm proud)
const FITR: f64 = 0.55;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 218;
    let mut rng = Rng::new(seed);
    let mut parts = vec![paving_plate(cfg, NX, NY, &mut rng, 6.4)];
    parts.extend([
        sealed_tomb(cfg, &mut rng).translate(-G, 0.0, 0.0),
        open_tomb(cfg, &mut rng),
        ruined_tomb(cfg, &mut rng).translate(G + 0.2, 0.0, 0.0),
    ]);
    // robbers' work in front of the left tomb: spoil under the hole, tools
    let x = -G;
    parts.push(rubble(
        cfg,
        &mound(x - 2.2, -6.6, 5.0, 3.8, 1.9),
        [x - 7.0, x + 3.4, -10.4, -5.0],
        &mut rng,
        cfg.choose(9, 5) as usize,
        [1.4, 2.2],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(spade(cfg, v(x + 6.4, -10.0, PH - 0.5), v(x + 7.4, -5.6, PH + 17.5), 3.4, 4.6));
    parts.push(pickaxe(cfg, v(x - 9.4, -10.2, PH - 0.4), v(x - 7.0, -5.9, PH + 13.4), 8.0));
    // crowbar left in the breach
    let cb = cfg.pick(0.6, 0.75);
    parts.extend([
        rod(v(x + 0.6, -10.8, PH + 0.6), v(x - 0.6, -2.4, ZF + 6.4), cb, 12),
        hull(&[sphere(cb, 12).translate(x + 0.6, -10.8, PH + 0.6), sphere(cb, 12).translate(x + 2.2, -11.4, PH + 0.5)]),
    ]);
    parts.extend([
        loot_sack(cfg, -14.0, -9.2, PH, &mut rng),
        storm_lantern(cfg, -8.7, -10.2, PH),
        rope_coil(cfg, -31.4, -10.5, PH + 0.1, cfg.pick(1.7, 1.9), 2),
    ]);
    parts.extend([
        shards(cfg, 11.8, -9.6, PH, &mut rng),
        &jar(cfg, 0.0, 0.0, 0.0, 1.5, 4.4, 0.0, &mut rng).rotate(84.0, 0.0, 40.0).translate(14.8, -8.4, PH + 1.1)
            ^ &bx(-40.0, 40.0, -13.0, 13.0, PH - 0.3, 20.0),
    ]);
    parts.extend([
        skull(34.0, -9.8, PH - 0.1, 1.8, 25.0),
        bone(cfg, v(30.6, -8.2, PH + 0.5), v(34.6, -6.6, PH + 0.6), 0.55),
        bone(cfg, v(16.4, -11.2, PH + 0.5), v(20.0, -9.6, PH + 0.6), 0.55),
        bone(cfg, v(9.6, -11.7, PH + 0.5), v(5.2, -11.0, PH + 0.5), 0.5),
    ]);
    parts.extend(
        [
            v(-37.0, -9.4, 2.6),
            v(-13.0, 10.6, 3.2),
            v(12.9, 10.4, 3.0),
            v(37.0, -11.4, 2.4),
            v(37.0, 6.0, 2.4),
            v(-13.0, 2.0, 2.4),
        ]
        .into_iter()
        .map(|V3([a, b, h])| tuft(cfg, a, b, PH, &mut rng, h, None)),
    );
    parts.extend([
        place(
            &creeper(
                cfg,
                &[[-4.6, PH], [-5.6, PH + 6.0], [-3.8, PH + 12.0], [-5.4, PH + 19.0], [-4.2, PH + 25.0]],
                &mut rng,
                None,
                None,
                1.7,
            ),
            "back",
            -G,
            YB,
        ),
        place(
            &creeper(cfg, &[[5.6, PH], [6.8, PH + 8.0], [5.0, PH + 14.0], [6.2, PH + 22.0]], &mut rng, None, None, 1.7),
            "back",
            0.0,
            YB,
        ),
    ]);
    Ok(Built {
        pieces: vec![
            ("tombs", &union(&parts) ^ &bx(-NX, NX, -NY, NY, 0.0, 90.0)),
            ("roof", &tomb_roof(cfg) ^ &bx(-NX, NX, -NY, NY, 0.0, 120.0)),
        ],
        info: Vec::new(),
    })
}

/// Left: tomb with pilasters, a stepped roof and a stone door that robbers broke at the foot.
fn sealed_tomb(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let (w, yf) = (TW / 2.0 - 0.5, -4.0);
    let n = cfg.choose(8, 7);
    let z1 = PH + n as f64 * c;
    let (d, ym) = (YB - yf, (YB + yf) / 2.0);
    let mut body = vec![bx(-w, w, yf, YB, PH - 0.5, z1)];
    let tex = |l: f64, q: i64, dr: bool, rng: &mut Rng| {
        ashlar_texture(cfg, l, PH, z1, rng, q, q > 0 && !cfg.fdm, dr, Some([c, c]), cfg.choose([5.4, 8.0], [7.6, 10.5]))
    };
    let front = diff(&tex(2.0 * w, 0, true, rng), &[bx(-cfg.pick(8.3, 20.0), cfg.pick(8.3, 20.0), -3.0, 3.0, 0.0, 28.6)]);
    body.extend([
        place(&front, "front", 0.0, yf),
        place(&tex(d, 1, true, rng), "left", -w, ym),
        place(&tex(d, 2, true, rng), "right", w, ym),
        place(&tex(2.0 * w, 1, true, rng), "back", 0.0, YB),
    ]);
    // frame of the door: pilasters, lintel with marks
    let zd = ZF + 23.0;
    body.extend(
        [-1, 1].into_iter().map(|q| bx(q as f64 * 7.3 - 1.4, q as f64 * 7.3 + 1.4, yf - 1.1, yf + 0.3, PH - 0.2, zd + 0.1)),
    );
    body.extend(
        [-1, 1].into_iter().map(|q| bx(q as f64 * 7.2 - 1.8, q as f64 * 7.2 + 1.8, yf - 1.5, yf + 0.3, PH - 0.2, PH + 1.8)),
    );
    let lin = hull(&[bx(-9.0, 9.0, yf - 1.1, yf + 0.3, zd, zd + 0.1), bx(-9.6, 9.6, yf - 1.6, yf + 0.3, zd + 0.5, z1 - 0.4)]);
    body.push(diff(&lin, &[inscription(cfg, -8.4, 8.4, zd + cfg.pick(0.9, 0.7), 1, rng, (z1 - 1.6 - zd).min(2.4), yf - 1.55)]));
    // sill
    body.push(bx(-9.8, 9.8, yf - 2.0, yf + 0.3, PH - 0.5, ZF));
    // roof: cornice, three steps, broken urn
    let (a, b) = (w + 1.0, d / 2.0 + 0.9);
    let mut hi = vec![hull(&[bx(-w, w, -d / 2.0, d / 2.0, z1 - 0.9, z1 - 0.8), bx(-a, a, -b, b, z1 + 0.1, z1 + 1.4)])];
    let mut z = z1 + 1.3;
    for k in 0..3 {
        let q = 2.4 + 2.5 * k as f64;
        hi.push(bx(-a + q, a - q, -b + q, b - q, z, z + 2.3));
        if !cfg.fdm {
            hi.push(bx(-a + q - 0.35, a - q + 0.35, -b + q - 0.35, b - q + 0.35, z + 1.5, z + 2.3));
        }
        z += 2.25;
    }
    let s = cfg.seg(32);
    let urn = diff(
        &union(&[
            cone(0.0, 0.0, z - 0.2, 1.7, 1.0, 1.0, s),
            cone(0.0, 0.0, z + 0.7, 1.0, 2.2, 2.4, s),
            cone(0.0, 0.0, z + 3.05, 2.2, 1.7, 1.6, s),
        ]),
        &[halfspace_cut(v(0.2, 0.0, z + 3.6), v(0.7, -0.4, 1.0), 20.0), cyl(0.0, 0.0, z + 2.6, cfg.pick(1.0, 0.6), 5.0, s)],
    );
    let hi = diff(&union(&hi), &[halfspace_cut(v(a - 0.4, -b, z1 + 1.4), v(1.0, -1.1, 1.3), 20.0)]);
    body.push(union(&[hi, urn]).translate(0.0, ym, 0.0));
    let m = union(&body);
    // chamber with a pyramid ceiling, and the hole in the door
    let ch = union(&[
        bx(-7.6, 7.6, yf + 2.6, YB - 2.4, ZF, 18.0),
        hull(&[bx(-7.6, 7.6, yf + 2.6, YB - 2.4, 17.9, 18.0), bx(-2.2, 2.2, yf + 7.6, YB - 7.0, 23.4, 23.5)]),
    ]);
    let recess = bx(-5.9, 5.9, yf - 3.0, yf + 0.7, ZF, zd);
    let hole = Manifold::extrude(
        &section(&[
            [-5.9, 0.0],
            [3.2, 0.0],
            [2.0, 3.0],
            [3.4, 5.6],
            [0.8, 7.2],
            [0.6, 10.2],
            [-2.0, 9.4],
            [-3.4, 12.6],
            [-5.9, 11.8],
        ]),
        8.0,
    )
    .rotate(90.0, 0.0, 0.0)
    .translate(0.0, yf + 4.0, ZF);
    let m = diff(&m, &[ch, recess, hole]);
    // door slab: two leaves with borders and a sign each, cracks running up from the hole
    let zz = zd - 6.4;
    let door = vec![
        &bx(-5.0, 5.0, yf + 0.45, yf + 0.9, 16.6, zd - 1.0) - &bx(-4.0, 4.0, yf, yf + 2.0, 17.6, zd - 2.0),
        eye(cfg, cfg.pick(2.5, 2.6), 0.5, false).translate(0.0, yf + 0.7, zz),
    ];
    let m = union(&[vec![m.clone()], door].concat());
    let mut cracks = vec![
        crack(cfg, &[[-2.4, ZF + 9.0], [-1.2, ZF + 14.0], [-3.0, ZF + 17.0], [-2.0, zd]], yf + 0.6, 0.7),
        crack(cfg, &[[2.6, ZF + 5.0], [4.4, ZF + 8.4], [3.6, ZF + 12.6], [5.6, ZF + 15.0]], yf + 0.6, 0.7),
    ];
    if !cfg.fdm {
        cracks.push(crack(cfg, &[[-w + 1.0, 27.0], [-w + 2.2, 22.0], [-w + 0.8, 16.0]], yf, 0.7));
    }
    let m = diff(&m, &cracks);
    // what lies behind the hole
    let m = union(&[
        m.clone(),
        skull(-2.6, yf + 5.4, ZF - 0.1, 1.7, -14.0),
        bone(cfg, v(-5.6, yf + 3.8, ZF + 0.5), v(-0.4, yf + 3.2, ZF + 0.6), 0.55),
        bone(cfg, v(0.0, yf + 6.0, ZF + 0.5), v(4.6, yf + 4.6, ZF + 0.5), 0.55),
    ]);
    m
}

/// Middle: tomb with an arched doorway 30 mm high; roof is a separate print. Sarcophagus along the back wall.
fn open_tomb(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n = (STOREY / c).round_ties_even() as i64;
    let (w, yf) = (TW / 2.0, -5.6);
    let (d, ym) = (YB - yf, (YB + yf) / 2.0);
    let door = Hole { u: 0.0, z0: ZF, w: 13.0, h: 30.4, arch: true, door: true };
    let front = wall(cfg, 2.0 * w, PH, n, rng, &[], &[door], 0, 2.4, 2.4, &[vec![[7.2, 37.9], [8.4, 33.0], [7.4, 29.0]]], false);
    let back = wall(
        cfg,
        2.0 * w,
        PH,
        n,
        rng,
        &[],
        &[],
        1,
        2.4,
        2.4,
        &[vec![[-4.0, 37.9], [-2.6, 31.0], [-4.6, 25.0], [-3.2, 19.0], [-5.0, 13.0]]],
        true,
    );
    let (left, right) =
        (wall(cfg, d, PH, n, rng, &[], &[], 2, 2.4, 2.4, &[], true), wall(cfg, d, PH, n, rng, &[], &[], 1, 2.4, 2.4, &[], true));
    let mut parts = vec![
        flags(cfg, -w + 1.0, w - 1.0, yf + 0.6, YB - 1.0, PH - 0.5, ZF, rng, 5.2, 0.12, 0.25, None),
        bx(-w + 1.0, w - 1.0, yf - 0.6, yf + 1.0, PH - 0.5, ZF),
    ];
    parts.extend([
        place(&front, "front", 0.0, yf),
        place(&back, "back", 0.0, YB),
        place(&left, "left", -w, ym),
        place(&right, "right", w, ym),
    ]);
    // engaged half-columns beside the door, with block capitals under the eaves
    for q in [-1.0_f64, 1.0] {
        let x = q * 9.9;
        parts.extend([
            bx((q * 8.1).min(q * w), (q * 8.1).max(q * w), yf - 0.6, yf + 0.3, PH - 0.2, 35.4),
            &cyl(x, yf, PH - 0.2, 1.3, 33.0, cfg.seg(32)) ^ &bx(-30.0, 30.0, -30.0, yf + 0.5, 0.0, 60.0),
            bx(x - 1.7, x + 1.7, yf - 1.7, yf + 0.3, PH - 0.2, PH + 1.8),
            hull(&[
                &cyl(x, yf, 33.4, 1.3, 0.1, 32) ^ &bx(-30.0, 30.0, -30.0, yf + 0.5, 0.0, 60.0),
                bx(x - 1.7, x + 1.7, yf - 1.7, yf + 0.3, 35.0, 36.4),
            ]),
        ]);
    }
    // sarcophagus
    let (sx, sy, sz, yc) = (7.6, 3.1, 6.4, YB - T - 3.5);
    let chest = union(&[
        bx(-sx - 0.6, sx + 0.6, yc - sy - 0.6, yc + sy + 0.6, ZF - 0.3, ZF + 1.1),
        bx(-sx, sx, yc - sy, yc + sy, ZF, ZF + sz),
    ]);
    let chest = diff(
        &chest,
        &[
            vec![bx(-sx + 1.2, sx - 1.2, yc - sy + 1.2, yc + sy - 1.2, ZF + 1.6, ZF + 9.0)],
            [-5.0, 5.0]
                .into_iter()
                .map(|x| bx(x - 1.6, x + 1.6, yc - sy - 1.0, yc - sy + 0.35, ZF + 2.0, ZF + sz - 0.9))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    parts.extend([chest, eye(cfg, 1.9, 0.5, false).translate(0.0, yc - sy, ZF + 3.8)]);
    parts.extend([
        skull(5.0, yc + 0.2, ZF + 2.4, 1.4, 20.0),
        bone(cfg, v(-5.4, yc - 0.7, ZF + 2.0), v(2.6, yc - 0.3, ZF + 2.1), 0.55),
        bone(cfg, v(-5.6, yc + 0.8, ZF + 2.0), v(0.6, yc + 0.5, ZF + 2.1), 0.55),
        bx(-sx + 1.0, 4.4, yc - 1.4, yc + 1.4, ZF + 1.2, ZF + 1.9),
    ]);
    // its lid: pushed off to the front left, one end on the floor
    let lid = hull(&[bx(-sx - 0.4, sx + 0.4, -sy - 0.4, sy + 0.4, 0.0, 1.1), bx(-sx + 1.2, sx - 1.2, -0.7, 0.7, 2.4, 2.5)]);
    let lid = diff(
        &lid,
        &[
            halfspace_cut(v(sx - 0.6, -sy, 0.6), v(1.0, -0.9, 0.3), 20.0),
            bx(1.2 - gap(cfg) / 2.0, 1.2 + gap(cfg) / 2.0, -9.0, 9.0, 0.6, 9.0).rotate(0.0, 0.0, 12.0),
        ],
    );
    parts.push(
        &lid.rotate(-34.0, 0.0, 0.0).rotate(0.0, 0.0, 9.0).translate(-0.6, yc - 3.2, ZF + sz - 1.9)
            ^ &bx(-w + 1.0, w - 1.0, yf + 2.0, YB, ZF - 0.3, 60.0),
    );
    // shelf with urns on the back wall
    let yi = YB - T + 0.1;
    parts.push(prism(&[[yi, 24.0], [yi - 4.0, 24.0], [yi - 4.0, 22.7], [yi - 0.2, 18.8], [yi, 18.8]], -8.4, 8.4));
    for [x, r, h, br] in [[-6.0, 1.4, 4.4, 0.0], [-2.2, 1.6, 3.6, 0.0], [2.4, 1.3, 4.6, 1.0], [6.2, 1.5, 4.0, 0.0]] {
        parts.push(jar(cfg, x, yi - 2.1, 24.0, r, h, br, rng));
    }
    // the bronze-bound door leaf, forced open to the street, its top broken off
    let leaf = bx(7.0, 8.7, yf - 6.2, yf + 0.2, PH - 0.3, 25.0);
    let leaf = diff(
        &leaf,
        &[
            fracture(v(7.8, yf - 3.0, 23.4), v(0.1, -0.5, 1.0), rng, 3, 0.3, 0.8),
            [PH + 2.4, PH + 11.0].into_iter().map(|z0| bx(6.0, 7.35, yf - 5.2, yf - 1.4, z0, z0 + 6.4)).collect::<Vec<_>>(),
            [PH + 2.4, PH + 11.0].into_iter().map(|z0| bx(8.35, 10.0, yf - 5.2, yf - 1.4, z0, z0 + 6.4)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    parts.push(leaf);
    union(&parts)
}

/// Gabled slab roof of the middle tomb: overlapping slabs on 45-degree slopes, gables with the god's eye, corner blocks,
/// hollow inside; a lip drops into the walls.
fn tomb_roof(cfg: &Cfg) -> Manifold {
    let (w, yf) = (TW / 2.0, -5.6);
    let z0 = PH + STOREY;
    // eaves, gable faces
    let (a, ya, yb) = (w + 1.0, yf - 1.8, YB + 0.7);
    // top of the cornice
    let zt = z0 + 2.0;
    let pr = |x: f64, y0: f64, y1: f64, b: f64| {
        Manifold::extrude(&section(&[[-x, 0.0], [x, 0.0], [x, b], [0.0, x + b], [-x, b]]), y1 - y0)
            .rotate(90.0, 0.0, 0.0)
            .translate(0.0, y1, 0.0)
    };
    let mut m = vec![
        bx(-w - 0.4, w + 0.4, yf - 1.2, YB + 0.1, z0, z0 + 1.0),
        bx(-a, a, ya, yb, z0 + cfg.pick(0.9, 0.0), zt),
        pr(a - 1.6, yf - 0.6, YB - 0.4, 0.0).translate(0.0, 0.0, zt - 0.05),
    ];
    // slabs: rows of wedges, each lapping over the one below
    let k = cfg.choose(4, 3);
    let l = (a - 0.2) * 2.0_f64.sqrt() / k as f64;
    let th = cfg.pick(1.0, 0.8);
    for q in [-1.0, 1.0] {
        for i in 0..k {
            let (s0, s1) = (i as f64 * l, (i + 1) as f64 * l + (if i < k - 1 { 0.6 } else { 0.0 }));
            // (a, b, e) -> y, z, x
            let row = prism(&[[s0, -0.8], [s1, -0.8], [s1, th * 0.35], [s0, th]], ya, yb);
            let ys = {
                let mut list = Vec::new();
                for f in if i % 2 != 0 { [0.34, 0.68].to_vec() } else { vec![0.5] } {
                    if !(cfg.fdm && i != 1) {
                        list.push(ya + (yb - ya) * f);
                    }
                }
                list
            };
            let row = diff(
                &row,
                &ys.iter()
                    .copied()
                    .map(|y| bx(y - gap(cfg) / 2.0, y + gap(cfg) / 2.0, s0 - 0.1, s0 + l, th - cfg.pick(0.75, 0.6), 3.0))
                    .collect::<Vec<_>>(),
            );
            // x = up the slope, y along the ridge
            let row = row.transform(&[0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
            let row = row.rotate(0.0, -45.0, 0.0).translate(-a + 0.9, 0.0, zt);
            m.push(if q < 0.0 { row.clone() } else { row.scale(-1.0, 1.0, 1.0) });
        }
    }
    let zr = zt + a - 0.9;
    m.push(bx(-1.3, 1.3, ya, yb, zr - 1.6, zr + 1.2));
    m.extend([-1.0, 1.0].into_iter().flat_map(|q| {
        [ya, yb - 3.4].into_iter().map(move |y0| bx(q * (a - 1.6) - 1.6, q * (a - 1.6) + 1.6, y0, y0 + 3.4, zt - 0.1, zt + 3.0))
    }));
    m.extend(
        [[-1.0, ya], [1.0, yb - 3.4], [-1.0, yb - 3.4]]
            .into_iter()
            .map(|[q, y0]| sphere(1.5, cfg.seg(24)).translate(q * (a - 1.6), y0 + 1.7, zt + 3.7)),
    );
    // raking cornice and sign on both gables
    for [y, r] in [[yf - 0.6, 0.0], [YB - 0.4, 180.0]] {
        let e = eye(cfg, 3.0, 0.7, !cfg.fdm).translate(0.0, 0.0, zt + cfg.pick(5.4, 4.4));
        m.push(e.rotate(0.0, 0.0, r).translate(0.0, y, 0.0));
    }
    let m = union(&m);
    let hollow = pr(a - 5.6, yf + 2.9, YB - 3.1, 1.0).translate(0.0, 0.0, z0 - 0.01);
    let (ix, y0, y1) = (w - T - FITR, yf + T + FITR, YB - T - FITR);
    let lip = &bx(-ix, ix, y0, y1, z0 - LIPR, z0 + 0.1) - &bx(-ix + 1.5, ix - 1.5, y0 + 1.5, y1 - 1.5, z0 - 9.0, z0 + 1.0);
    let m = union(&[diff(&m, &[hollow]), lip]);
    diff(
        &m,
        &[
            crack(cfg, &[[6.4, zt + 4.4], [5.4, zt + 2.6], [6.8, zt]], yf - 0.6, 0.7),
            &halfspace_cut(v(a - 0.6, ya, zt + 3.0), v(1.0, -1.0, 0.9), 20.0)
                ^ &bx(a - 4.0, a + 5.0, ya - 3.0, ya + 6.0, zt, zt + 20.0),
        ],
    )
}

/// Right: collapsed tomb. Its back wall of burial niches is laid open over a slope of rubble.
fn ruined_tomb(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n = (STOREY / c).round_ties_even() as i64;
    let top = PH + n as f64 * c;
    let (w, yf) = (TW / 2.0 - 0.4, -4.6);
    let (d, ym) = (YB - yf, (YB + yf) / 2.0);
    let back = wall(
        cfg,
        2.0 * w,
        PH,
        n,
        rng,
        &[[-12.0, PH + 19.0], [-7.0, PH + 26.0], [-1.0, PH + 31.0], [4.0, top], [12.0, top]],
        &[],
        1,
        2.4,
        2.4,
        &[vec![[3.0, 36.0], [1.6, 30.0], [3.4, 24.0], [1.8, 17.0], [3.0, 9.0]]],
        !cfg.fdm,
    );
    let left = wall(
        cfg,
        d,
        PH,
        n,
        rng,
        &[[-9.0, top], [-4.0, PH + 30.0], [0.0, PH + 24.0], [4.0, PH + 17.0], [9.0, PH + 14.0]],
        &[],
        2,
        2.4,
        2.4,
        &[],
        !cfg.fdm,
    );
    let right = wall(
        cfg,
        d,
        PH,
        n,
        rng,
        &[[-9.0, PH + 3.0], [-3.0, PH + 7.0], [3.0, PH + 11.0], [9.0, PH + 19.0]],
        &[],
        1,
        2.4,
        2.4,
        &[],
        !cfg.fdm,
    );
    let front = wall(
        cfg,
        2.0 * w,
        PH,
        n,
        rng,
        &[[-12.0, PH + 14.0], [-8.4, PH + 11.0], [-6.2, PH + 7.0], [-5.8, PH], [5.4, PH], [5.8, PH + 4.0], [12.0, PH + 4.0]],
        &[],
        0,
        2.4,
        2.4,
        &[],
        !cfg.fdm,
    );
    let mut parts = vec![
        flags(cfg, -w + 1.0, w - 1.0, yf + 0.6, YB - 1.0, PH - 0.5, ZF, rng, 5.2, 0.12, 0.25, None),
        place(&front, "front", 0.0, yf),
        place(&back, "back", 0.0, YB),
        place(&left, "left", -w, ym),
        place(&right, "right", w, ym),
    ];
    // niche block: two columns, three rows (the lowest behind the rubble), its broken top following the wall
    let (y0, y1) = (YB - T - 5.0, YB - T + 0.2);
    let ix = w - T + 0.1;
    let nb = bx(-ix, ix, y0, y1, ZF - 0.3, PH + 27.5);
    let (nw, rows) = (6.8, [[8.4, 6.4], [18.0, 6.4]]);
    let mut cuts = Vec::new();
    let mut fill = Vec::new();
    for [z, h] in rows {
        for x in [-4.3, 4.3] {
            let shape = vec![
                [x - nw / 2.0, z],
                [x + nw / 2.0, z],
                [x + nw / 2.0, z + h - 2.2],
                [x + nw / 2.0 - 2.6, z + h + 0.4],
                [x - nw / 2.0 + 2.6, z + h + 0.4],
                [x - nw / 2.0, z + h - 2.2],
            ];
            let fr = section(&shape);
            cuts.push(Manifold::extrude(&fr, 9.0).rotate(90.0, 0.0, 0.0).translate(0.0, y0 + 4.2, 0.0));
            fill.push(
                Manifold::extrude(&(&fr.offset(0.9, JoinType::Miter, 2.0, 0) - &fr), 0.8).rotate(90.0, 0.0, 0.0).translate(
                    0.0,
                    y0 + 0.3,
                    0.0,
                ),
            );
        }
    }
    cuts.push(bx(5.0, 20.0, y0 - 5.0, y1 + 1.0, PH + 25.4, 60.0));
    let g = gap(cfg) / 2.0;
    cuts.extend([6.8, 16.6].into_iter().map(|z| bx(-20.0, 20.0, y0 - 1.0, y0 + 0.35, z - g, z + g)));
    parts.push(union(&[vec![diff(&nb, &cuts)], fill].concat()));
    let s0 = 1.45;
    parts.extend([
        skull(-6.0, y0 + 2.0, 8.3, s0, 12.0),
        bone(cfg, v(-4.6, y0 + 1.4, 8.9), v(-1.4, y0 + 1.6, 9.0), 0.5),
        bone(cfg, v(-4.4, y0 + 2.8, 8.9), v(-1.6, y0 + 2.6, 9.0), 0.5),
        jar(cfg, 3.0, y0 + 2.0, 8.4, 1.4, 4.2, 0.0, rng),
        jar(cfg, 5.9, y0 + 2.2, 8.4, 1.3, 3.4, 1.0, rng),
        skull(5.9, y0 + 2.0, 17.9, s0, -16.0),
        skull(3.0, y0 + 2.0, 17.9, s0, 10.0),
    ]);
    // top left niche still closed by its slab
    let sl = bx(-4.3 - nw / 2.0 - 0.1, -4.3 + nw / 2.0 + 0.1, y0 - 0.1, y0 + 4.4, 17.8, 24.0);
    let sl =
        diff(&sl, &[bx(-9.0, 0.0, y0 - 1.0, y0 + 9.0, 23.0, 40.0), inscription(cfg, -7.2, -1.4, 18.8, 1, rng, 3.0, y0 - 0.1)]);
    parts.push(sl);
    // rubble from the roof, spilling through the front; the lintel and a roof slab on it
    parts.push(rubble(
        cfg,
        &|x: f64, y: f64| {
            4.4 * (1.0 - (x / 12.0).powi(2) * 0.55) * ((y + 13.5) / 9.0).clamp(0.0, 1.0) * ((9.0 - y) / 4.0).clamp(0.45, 1.0)
        },
        [-w + T - 0.2, w - T + 0.2, yf + 0.2, y0 + 0.4],
        rng,
        cfg.choose(20, 11) as usize,
        [1.8, 3.2],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &|x: f64, y: f64| 2.6 * (1.0 - ((x - 0.4) / 7.5).powi(2)) * (1.0 - ((y + 4.2) / 7.6).powi(2)),
        [-6.6, 7.4, -12.4, yf + 0.6],
        rng,
        cfg.choose(12, 7) as usize,
        [1.6, 2.6],
        2.0,
        &[],
        0.35,
        &[],
    ));
    let lint = diff(
        &bx(-7.6, 7.6, -1.5, 1.5, -1.6, 1.6),
        &[
            if cfg.fdm { Vec::new() } else { vec![inscription(cfg, -6.8, 6.8, -1.1, 1, rng, 2.2, -1.5)] },
            fracture(v(7.2, 0.0, 0.0), v(1.0, 0.1, 0.3), rng, 3, 0.35, 0.8),
        ]
        .concat(),
    );
    parts.push(lint.rotate(0.0, -24.0, 0.0).rotate(0.0, 0.0, 14.0).translate(1.4, -4.6, PH + 6.0));
    let slab = diff(
        &bx(-4.2, 4.2, -3.6, 3.6, -0.7, 0.8),
        &[fracture(v(3.6, 1.0, 0.0), v(1.0, 0.4, 0.0), rng, 3, 0.4, 0.8), vec![bx(-9.0, 9.0, -g, g, 0.4, 3.0)]].concat(),
    );
    parts.push(slab.rotate(26.0, 14.0, 30.0).translate(-4.0, 0.8, PH + 5.4));
    parts.extend([
        place(
            &creeper(
                cfg,
                &[[6.0, PH], [7.0, PH + 7.0], [5.2, PH + 13.0], [7.2, PH + 20.0], [6.0, PH + 27.0]],
                rng,
                None,
                None,
                1.7,
            ),
            "back",
            0.0,
            YB,
        ),
        tuft(cfg, w - 1.2, YB - 3.0, PH + 14.2, rng, 2.2, None),
    ]);
    union(&parts)
}

/// Spade with its blade down at foot, leaning to tip, D-less plain crutch handle.
fn spade(cfg: &Cfg, foot: V3, tip: V3, w: f64, l: f64) -> Manifold {
    let (foot, tip) = (foot, tip);
    let ax = (tip - foot) / (tip - foot).len();
    let mut side = ax.cross(v(0.0, 1.0, 0.0));
    side = side / side.len();
    let fwd = ax.cross(side);
    let t = cfg.pick(0.8, 1.2);
    let bl = hull(&[bx(-w / 2.0, w / 2.0, -t / 2.0, t / 2.0, 1.0, l), bx(-w / 4.0, w / 4.0, -t / 2.0, t / 2.0, 0.0, 0.1)]);
    let bl = union(&[
        bl.clone(),
        hull(&[bx(-w / 2.0, w / 2.0, -t / 2.0, t / 2.0, l - 0.4, l), bx(-0.7, 0.7, -0.7, 0.7, l + 1.0, l + 1.2)]),
    ]);
    let bl = village::place(&bl, M3([side, fwd, ax]), foot);
    let r = cfg.pick(0.55, 0.7);
    union(
        &[
            vec![bl, rod(foot + ax * (l - 0.5), tip, r, 12), rod(tip - side * 1.7, tip + side * 1.7, r, 12)],
            [-1.0, 1.0].into_iter().map(|q| at(&sphere(r * 1.15, 12), tip + side * q * 1.7)).collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Pickaxe standing on its haft end at foot, head at tip: a bowed two-pointed iron.
fn pickaxe(cfg: &Cfg, foot: V3, tip: V3, ang: f64) -> Manifold {
    let (foot, tip) = (foot, tip);
    let r = cfg.pick(0.55, 0.7);
    let a = ang.to_radians();
    let s = v(a.cos(), a.sin(), 0.0);
    let ax = (tip - foot) / (tip - foot).len();
    let mut out = vec![rod(foot, tip + ax * 1.0, r, 12)];
    let p = [-1.0, 1.0].into_iter().map(|q| tip + s * q * 1.0).collect::<Vec<_>>();
    let ball = |c: V3, rr: f64| at(&sphere(rr, 14), c);
    out.push(hull(&[ball(p[0], 0.95), ball(p[1], 0.95)]));
    for (q, c) in [-1.0, 1.0].into_iter().zip(p.iter().copied()) {
        out.push(hull(&[ball(c, 0.9), ball(c + s * q * 2.2 - ax * 0.6, 0.72)]));
        out.push(hull(&[ball(c + s * q * 2.2 - ax * 0.6, 0.72), ball(c + s * q * 4.0 - ax * 1.8, cfg.pick(0.42, 0.6))]));
    }
    union(&out)
}

/// Lantern standing on z: four-sided light in a frame, cap and carrying ring.
fn storm_lantern(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = 1.5;
    let m = union(&[
        bx(-s - 0.2, s + 0.2, -s - 0.2, s + 0.2, -0.2, 0.8),
        bx(-s, s, -s, s, 0.7, 4.0),
        hull(&[bx(-s - 0.3, s + 0.3, -s - 0.3, s + 0.3, 3.9, 4.4), bx(-0.6, 0.6, -0.6, 0.6, 5.6, 5.7)]),
    ]);
    let e = cfg.pick(0.6, 0.9);
    let pan = bx(-s + e, s - e, -s - 1.0, -s + cfg.pick(0.6, 0.4), 1.3, 3.5);
    let flame = hull(&[cyl(0.0, 0.0, 1.0, 0.7, 0.8, 12), cyl(0.0, 0.0, 3.2, 0.3, 0.2, 12)]);
    let (r, t) = (cfg.pick(1.1, 1.35), cfg.pick(0.4, 0.55));
    let ring = revolve(&CrossSection::circle(t, 12).translate(r, 0.0), 28).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 5.5 + r);
    union(&[diff(&m, &(0..4).map(|k| pan.rotate(0.0, 0.0, 90.0 * k as f64)).collect::<Vec<_>>()), flame, ring])
        .rotate(0.0, 0.0, 24.0)
        .translate(x, y, z)
}

/// Slumped cloth sack, open at the top, with coins and a cup in the mouth and more coins beside it.
fn loot_sack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let (zs, rs) = (vec![-0.3, 0.7, 2.0, 3.2, 3.9, 5.2], vec![2.5, 3.0, 2.8, 1.9, 1.5, 2.3]);
    let fold = cfg.pick(0.24, 0.14);
    let cloth = move |V3([gx, gy, gz]): V3| {
        let (gx, gy) = (gx - 0.07 * gz.powi(2) * 0.4, gy * 1.12);
        let th = gy.atan2(gx);
        let f = interp(gz, &[0.5, 3.0, 4.0], &[0.05, 0.14, fold]) * (8.0 * th + 0.7 * (2.0 * th).sin() + 0.4 * gz).cos();
        let d = ((gx.powi(2) + gy.powi(2)).sqrt() - interp(gz, &zs, &rs) - f) * 0.8;
        d.max(gz - 5.1).max(-gz - 0.2)
    };
    let m = solid(field(
        cfg,
        &[
            add(Func(cloth, v(-3.6, -3.6, -0.3), v(4.0, 3.6, 5.2)), 0.0),
            add(Ellipsoid(v(0.75, 0.0, 5.0), v(1.5, 1.4, 0.8), M3::ID), 0.0),
        ],
        0.2,
        0.8,
    ));
    let s = cfg.seg(24);
    let cup = union(&[cyl(0.0, 0.0, 0.0, cfg.pick(0.55, 0.8), 1.4, s), cone(0.0, 0.0, 1.3, cfg.pick(0.6, 0.8), 1.1, 1.1, s)])
        .rotate(18.0, 24.0, 0.0)
        .translate(0.5, 0.2, 5.0);
    let (cr, ch) = (cfg.pick(0.75, 0.95), cfg.pick(0.6, 0.8));
    let coins =
        [[1.4, -0.7, 5.2, 24.0, 20.0], [2.9, -1.6, -0.1, 8.0, 5.0], [2.2, -2.7, -0.1, -9.0, 4.0], [3.6, -0.2, -0.1, 5.0, -12.0]]
            .into_iter()
            .map(|[u, v_, w, a, b]| cyl(0.0, 0.0, 0.0, cr, ch, 16).rotate(a, b, 0.0).translate(u, v_, w))
            .collect::<Vec<_>>();
    let parts = [vec![m], if cfg.fdm { Vec::new() } else { vec![cup] }, coins].concat();
    union(&parts).rotate(0.0, 0.0, rng.uniform(-10.0, 10.0)).translate(x, y, z)
}

/// Broken urn: the lower half still standing, sherds beside it.
fn shards(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(28);
    let (r, q) = (1.9, cfg.pick(0.75, 1.1));
    let pot = diff(
        &union(&[cone(0.0, 0.0, -0.1, r * 0.6, r, 2.2, s), cone(0.0, 0.0, 2.0, r, r * 0.8, 1.6, s)]),
        &[
            vec![cone(0.0, 0.0, 0.9, r * 0.62 - cfg.pick(0.3, 0.6), r - q, 1.2, s), cyl(0.0, 0.0, 2.05, r - q, 4.0, s)],
            fracture(v(0.0, 0.0, 3.0), v(0.4, -0.5, 1.0), rng, 3, 0.45, 0.8),
        ]
        .concat(),
    );
    let mut sh = Vec::new();
    for V3([u, v_, a]) in [v(2.7, -0.7, 20.0), v(2.0, 1.4, 130.0), v(-0.6, -2.3, 250.0)] {
        let b = sector(cfg, 1.0, cfg.pick(1.8, 2.1), -45.0, 45.0, 0.0, 2.2).rotate(0.0, -72.0, 0.0).rotate(0.0, 0.0, a);
        sh.push(b.translate(u, v_, -bounds(&b)[2] - 0.2));
    }
    union(&[vec![pot], sh].concat()).translate(x, y, z)
}

fn rope_coil(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, n: i64) -> Manifold {
    let cr = cfg.pick(0.4, 0.55);
    union(
        &(0..n)
            .map(|i| {
                revolve(&CrossSection::circle(cr, 10).translate(r - i as f64 * 0.15, 0.0), 24).translate(
                    x,
                    y,
                    z + cr + i as f64 * cr * 1.6,
                )
            })
            .collect::<Vec<_>>(),
    )
}
