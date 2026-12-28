//! Ropewalk, 4x1. A long, low tarred clapboard shed on a shingle strip, open along its front in four
//! wide bays, with a door in each gable end and small windows high in the back wall. At the west end
//! a great spinning wheel with a crank drives a whirl head of three hooks by a band; three strands
//! run the length of the walk over three stake heads (crossbars with pegs and braced arms) into a
//! laying top, and the laid rope runs on to a sledge weighted with stones by the east door. Along the
//! back wall: a hackling bench with a pinned hackle block and combed hemp, a tar kettle on a brick
//! hearth, and hanks of hemp yarn on two peg rails. Outside:
//! a hemp bale and a coil at the west end, two coils and a lobster pot at the east end. Pieces: shed
//! and two removable 40-degree tarred-shingle roof sections (west and east).
use crate::geom::{V3, v};
use crate::kits::coast::{SH, lobster_pot, shingle_plate};
use crate::kits::swamp::coil;
use crate::kits::village::{FLOOR, G, Opening, T, arange, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, rod, sphere, union};
use crate::kits::village_props::walks_rope;
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 266;
    let mut rng = Rng::new(seed as u64);
    let (w, d, hw) = (88.0, 19.0, 35.0);
    let f = FLOOR;
    let bay = |u: f64| Opening { kind: "door", u, z0: f, w: 15.0, h: 30.0, ..Default::default() };
    let hi = |u: f64| Opening { kind: "window", u, z0: 22.0, w: 7.0, h: 6.0, shutters: false, ..Default::default() };
    let faces = vec![
        ("front", vec![bay(-28.0), bay(-9.0), bay(9.0), bay(28.0)]),
        ("back", vec![hi(-30.0), hi(-10.0), hi(10.0), hi(30.0)]),
        ("left", vec![Opening { kind: "door", u: 0.0, z0: f, w: 11.0, h: 30.0, ..Default::default() }]),
        ("right", vec![Opening { kind: "door", u: 0.0, z0: f, w: 11.0, h: 30.0, ..Default::default() }]),
    ];
    let body = &walls(cfg, w, d, hw, &faces, "plank", &mut rng, 4.0, 0.0, 2.4, 2.0) - &floorboards(w, d, f, 2.4, 3.0);
    let ix = w / 2.0 - T;
    let (wheel, tips) = spinning_wheel(cfg, -ix + 8.6, f);
    let zs = f + 14.0;
    let stakes = vec![-6.0, 10.0, 24.0];
    let (xt, xs) = (28.0, ix - 5.4);
    let lay = top_and_sledge(cfg, xt, xs, f, zs);
    let mut parts =
        [vec![body, wheel, lay], stakes.iter().copied().map(|x| stake_head(cfg, x, f, zs - 0.35)).collect::<Vec<_>>()].concat();
    let rr = cfg.r_haft(0.45);
    for V3([tx, ty, tz]) in tips.iter().copied() {
        let pts = [
            vec![v(tx, ty, tz)],
            stakes.iter().copied().map(|x| v(x, ty, zs)).collect::<Vec<_>>(),
            vec![v(xt - 0.2, ty * 0.75, zs)],
        ]
        .concat();
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            let sag = if (a[0] - b[0]).abs() < 8.0 { 0.0 } else { 0.6 };
            parts.push(walks_rope(cfg, a.0, b.0, sag, rr, 3.0));
        }
    }
    // a coil of finished rope on the floor by the sledge
    parts.push(coil(cfg, ix - 12.5, 4.2, f - 0.1, 2.6, 3));
    // a hackling bench and a heap of combed hemp, a tar kettle on a brick hearth, hanks of yarn on the back wall
    let iy = d / 2.0 - T;
    parts.push(hackle_bench(cfg, -22.0, -14.0, iy, f, 5.0, 3.0));
    parts.push(tar_hearth(cfg, -10.0, iy - 2.6, f));
    for [x0, x1] in [[-4.0, 4.0], [16.0, 22.0]] {
        parts.push(hank_rail(cfg, x0, x1, iy, f + 17.0));
    }
    let shed = union(&parts);
    // outside at the ends
    let (hx, hy) = (2.0 * G - 0.2, 0.5 * G - 0.2);
    let yard = vec![
        bale(cfg, -hx + 0.8, -w / 2.0 - 1.2, -8.0, -1.0, SH - 0.1, 5.0),
        coil(cfg, -w / 2.0 - 3.6, 5.4, SH - 0.1, 2.6, 3),
        coil(cfg, w / 2.0 + 3.4, -6.8, SH - 0.1, 2.7, 3),
        coil(cfg, w / 2.0 + 3.4, -6.8, SH - 0.1 + 1.75, 2.1, 2),
        lobster_pot(cfg, 5.6, 4.2, 4.0).rotate(0.0, 0.0, 90.0).translate(w / 2.0 + 3.4, 6.6, SH - 0.1),
    ];
    let yard = union(&yard);
    let keep = union(&[
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -d / 2.0 - 1.2, d / 2.0 + 1.2, -1.0, 80.0),
        yard.clone(),
        bx(-hx, -w / 2.0, -9.0, 9.0, -1.0, 30.0),
        bx(w / 2.0, hx, -10.0, 10.0, -1.0, 30.0),
    ]);
    let plate = shingle_plate(cfg, hx, hy, &mut rng, &keep, None);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        40.0,
        "shingle",
        2.0,
        1.6,
        2.4,
        "plank",
        None,
        None,
        3.0,
        None,
    );
    let gap = 0.2;
    let big = 200.0;
    let roof_w = &roof ^ &bx(-big, -gap / 2.0, -big, big, -big, big);
    let roof_e = &roof ^ &bx(gap / 2.0, big, -big, big, -big, big);
    Ok(Built { pieces: vec![("shed", union(&[plate, shed, yard])), ("roof_w", roof_w), ("roof_e", roof_e)], info: Vec::new() })
}

/// Stake head along the walk: a post with a crossbar (45-degree braces under its arms) carrying
/// the strands, with pegs between the strands.
fn stake_head(cfg: &Cfg, x: f64, z0: f64, z_top: f64) -> Manifold {
    let pw = cfg.fdm_min(1.6, 1.6) / 2.0;
    let mut parts = vec![
        bx(x - pw, x + pw, -pw, pw, z0 - 0.1, z_top - 1.5),
        bx(x - 0.7, x + 0.7, -3.6, 3.6, z_top - 1.5, z_top),
        hull(&[
            bx(x - 0.7, x + 0.7, -pw, pw, z_top - 5.0, z_top - 4.99),
            bx(x - 0.7, x + 0.7, -3.4, 3.4, z_top - 1.5, z_top - 1.49),
        ]),
        bx(x - 1.6, x + 1.6, -1.6, 1.6, z0 - 0.1, z0 + 0.8),
    ];
    let pin = cfg.fdm_min(0.8, 1.0) / 2.0;
    for y in [-1.2, 1.2] {
        parts.push(bx(x - pin, x + pin, y - pin, y + pin, z_top - 0.1, z_top + 1.3));
    }
    union(&parts)
}

/// Great wheel turned by a crank: a spoked rim (axle along Y) between two uprights on a sole
/// frame, and the whirl head east of it - a board on two posts with three hooks pointing down the
/// walk. Returns (part, hook tips [(x, y, z)]).
fn spinning_wheel(cfg: &Cfg, xc: f64, f: f64) -> (Manifold, Vec<V3>) {
    let r = 7.4;
    let zc = f + r + 0.9;
    let rw = cfg.fdm_min(1.2, 1.4);
    let sg = cfg.seg(48);
    let mut rim = &cyl_y(xc, zc, r, -rw / 2.0, rw / 2.0, sg) - &cyl_y(xc, zc, r - rw, -1.0, 1.0, sg);
    // groove for the band
    if !cfg.fdm {
        rim = &rim - &(&cyl_y(xc, zc, r + 1.0, -0.2, 0.2, sg) - &cyl_y(xc, zc, r - 0.35, -1.0, 1.0, sg));
    }
    let sr = cfg.r_haft(0.5);
    let spokes = arange(0.0, 360.0, 45.0)
        .into_iter()
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| rod(v(xc, 0.0, zc), v(xc + (r - 0.5) * a.cos(), 0.0, zc + (r - 0.5) * a.sin()), sr, cfg.seg(12)))
        .collect::<Vec<_>>();
    let hub = cyl_y(xc, zc, 1.4, -1.4, 1.4, cfg.seg(24));
    let axle = cyl_y(xc, zc, if !cfg.fdm { 0.7 } else { 0.8 }, -3.6, 3.6, cfg.seg(16));
    let mut parts = [vec![rim, hub, axle], spokes].concat();
    let pw = cfg.fdm_min(1.2, 1.3) / 2.0;
    for y in [-2.4, 2.4] {
        parts.push(hull(&[
            bx(xc - 3.0, xc + 3.0, y - pw, y + pw, f - 0.1, f + 1.0),
            bx(xc - 0.8, xc + 0.8, y - pw, y + pw, zc + 0.8, zc + 1.6),
        ]));
    }
    // sole frame
    parts.push(bx(xc - 4.0, xc + 4.0, -3.0, 3.0, f - 0.1, f + 0.8));
    // crank on the -Y end of the axle
    parts.push(bx(xc - 0.5, xc + 0.5, -4.1, -3.3, zc - 0.5, zc + 3.4));
    parts.push(cyl_y(xc, zc + 3.0, if !cfg.fdm { 0.55 } else { 0.6 }, -6.2, -3.6, cfg.seg(12)));
    // whirl head
    let xh = xc + 10.0;
    let zh = f + 14.0;
    // head board
    parts.push(bx(xh - 0.8, xh + 0.8, -4.2, 4.2, zh - 2.4, zh + 2.4));
    for y in [-3.4, 3.4] {
        // posts
        parts.push(bx(xh - 0.8, xh + 0.8, y - 0.8, y + 0.8, f - 0.1, zh - 2.3));
        parts.push(hull(&[
            bx(xh - 2.4, xh + 2.4, y - 0.8, y + 0.8, f - 0.1, f + 0.6),
            bx(xh - 0.8, xh + 0.8, y - 0.8, y + 0.8, f + 2.2, f + 2.3),
        ]));
    }
    let mut tips = Vec::new();
    let hr = cfg.r_haft(0.45);
    for y in [-2.4, 0.0, 2.4] {
        // whirl spindle
        parts.push(rod(v(xh - 1.0, y, zh), v(xh + 2.6, y, zh), hr, cfg.seg(12)));
        // whirl pulley
        parts.push(cyl_x(y, zh, 1.0, xh + 0.7, xh + 1.5, cfg.seg(16)));
        // hook
        parts.push(rod(v(xh + 2.6, y, zh), v(xh + 2.6, y, zh + 1.1), hr, cfg.seg(12)));
        tips.push(v(xh + 2.6, y, zh));
    }
    // band from the wheel rim over the whirls
    let br = cfg.r_haft(0.45);
    parts.push(rod(v(xc + 0.6, 0.0, zc + r - 0.3), v(xh - 0.6, 0.0, zh + 1.9), br, cfg.seg(12)));
    parts.push(rod(v(xc + 0.6, 0.0, zc - r + 0.6), v(xh - 0.6, 0.0, zh - 1.9), br, cfg.seg(12)));
    (union(&parts), tips)
}

/// Laying top (a grooved cone along X with a downward handle) where the strands meet, the laid
/// rope running on to the hook of a weighted sledge. Returns (part, top entry points per strand).
fn top_and_sledge(cfg: &Cfg, xt: f64, xs: f64, f: f64, z: f64) -> Manifold {
    let sg = cfg.seg(32);
    let mut top = cylinder(4.2, 2.4, 1.1, sg).rotate(0.0, 90.0, 0.0).translate(xt, 0.0, z);
    if !cfg.fdm {
        top = diff(
            &top,
            &[0.0, 120.0, 240.0]
                .into_iter()
                .map(|a| bx(xt - 0.1, xt + 3.2, -0.22, 0.22, 0.6, 3.0).rotate(a, 0.0, 0.0).translate(0.0, 0.0, z))
                .collect::<Vec<_>>(),
        );
    }
    let handle = rod(v(xt + 1.4, 0.0, z - 1.6), v(xt + 1.0, 0.0, f - 0.1), cfg.r_haft(0.6), cfg.seg(12));
    let foot = bx(xt - 0.4, xt + 2.8, -1.4, 1.4, f - 0.1, f + 0.8);
    let lr = cfg.pick(0.75, 0.8);
    let rope = rod(v(xt + 3.8, 0.0, z), v(xs - 1.6, 0.0, z), lr, cfg.seg(16));
    // sledge: plank body on runners with stones for weight and a hook post
    let mut sl = vec![bx(xs - 4.0, xs + 4.0, -3.4, 3.4, f + 0.6, f + 2.2)];
    for y in [-2.8, 2.8] {
        sl.push(hull(&[
            bx(xs - 4.0, xs + 4.6, y - 0.6, y + 0.6, f - 0.1, f + 0.7),
            bx(xs - 4.0, xs + 5.4, y - 0.6, y + 0.6, f + 2.1, f + 2.2),
        ]));
    }
    let s = sphere(1.0, cfg.seg(16));
    for V3([sx, sy, sr]) in [v(1.6, -1.6, 1.4), v(2.0, 1.4, 1.2), v(0.0, 0.3, 1.1)] {
        sl.push(s.scale(sr * 1.2, sr, sr * 0.8).translate(xs + sx, sy, f + 2.4));
    }
    // hook post
    sl.push(bx(xs - 2.6, xs - 1.0, -0.8, 0.8, f + 2.1, z + 2.0));
    sl.push(rod(v(xs - 1.8, 0.0, z), v(xs - 1.0, 0.0, z), lr, cfg.seg(12)));
    union(&[vec![top, handle, foot, rope], sl].concat())
}

/// Hackling bench against the wall y = yw (toward -y): a plank bench on two slab ends with a
/// hackle block - a board set with rows of iron pins (a grooved block in FDM) - and a heap of combed
/// hemp at the other end.
fn hackle_bench(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64, h: f64, d: f64) -> Manifold {
    let st = cfg.pick(0.9, 1.2);
    let ya = yw - d;
    let seat = bx(x0, x1, ya, yw + 0.01, z + h - st, z + h);
    let ends = [x0 + 0.6, x1 - 1.9]
        .into_iter()
        .map(|x| bx(x, x + cfg.pick(1.0, 1.3), ya + 0.3, yw + 0.01, z - 0.1, z + h - st + 0.01))
        .collect::<Vec<_>>();
    let (bx0, bx1) = (x0 + 1.0, x0 + 4.0);
    let mut block = bx(bx0, bx1, ya + 0.4, yw - 0.4, z + h - 0.01, z + h + 1.0);
    let zt = z + h + 1.0;
    let pins;
    if cfg.fdm {
        block = diff(
            &block,
            &arange(bx0 + 0.7, bx1 - 0.4, 0.8)
                .into_iter()
                .map(|xx| bx(xx - 0.25, xx + 0.25, ya, yw, zt - 0.4, zt + 1.0))
                .collect::<Vec<_>>(),
        );
        pins = Vec::new();
    } else {
        pins = arange(bx0 + 0.5, bx1 - 0.3, 0.75)
            .into_iter()
            .flat_map(|xx| {
                arange(ya + 0.9, yw - 0.7, 0.75).into_iter().map(move |yy| cone(xx, yy, zt - 0.05, 0.3, 0.12, 1.6, cfg.seg(8)))
            })
            .collect::<Vec<_>>();
    }
    let heap = sphere(1.0, cfg.seg(20)).scale(2.2, 1.2, 0.9).translate(x1 - 3.0, yw - d / 2.0, z + h - 0.2);
    union(&[vec![seat, block, heap], ends, pins].concat())
}

/// Tar kettle on a low brick hearth: a block with a firebox mouth, embers, and a round kettle
/// with a dished tar surface.
fn tar_hearth(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let sg = cfg.seg(32);
    let hearth = bx(x - 2.6, x + 2.6, y - 2.6, y + 2.6, z - 0.1, z + 3.0);
    let hearth = diff(&hearth, &[bx(x - 1.2, x + 1.2, y - 3.0, y - 1.0, z + 0.4, z + 2.0)]);
    let embers =
        [-0.6, 0.6].into_iter().map(|dx| sphere(0.5, cfg.seg(12)).translate(x + dx, y - 1.6, z + 0.6)).collect::<Vec<_>>();
    let kettle = &cone(x, y, z + 2.99, 2.1, 2.3, 2.6, sg) - &cyl(x, y, z + 4.6, 1.6, 2.0, sg);
    let tar = cyl(x, y, z + 4.5, 1.65, 0.6, sg);
    let lip = &cyl(x, y, z + 5.39, 2.4, 0.4, sg) - &cyl(x, y, z + 5.0, 1.9, 2.0, sg);
    union(&[vec![hearth, kettle, tar, lip], embers].concat())
}

/// Peg rail on the wall y = yw (toward -y) with hanks of hemp yarn hanging from its pegs: each
/// hank a folded skein, narrow at the peg and full below, twisted at the bottom.
fn hank_rail(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64) -> Manifold {
    let rail = bx(x0, x1, yw - cfg.pick(0.9, 1.2), yw + 0.01, z, z + 1.2);
    let ht = cfg.pick(1.2, 1.5);
    let mut parts = vec![rail];
    for xc in arange(x0 + 1.5, x1 - 1.0, 2.6) {
        parts.push(bx(xc - 0.4, xc + 0.4, yw - 2.0, yw, z + 0.2, z + 1.0));
        parts.push(hull(&[
            bx(xc - 0.5, xc + 0.5, yw - ht, yw + 0.01, z + 0.2, z + 0.6),
            bx(xc - 1.0, xc + 1.0, yw - ht - 0.3, yw + 0.01, z - 5.0, z - 4.0),
            bx(xc - 0.4, xc + 0.4, yw - ht, yw + 0.01, z - 7.0, z - 6.9),
        ]));
    }
    union(&parts)
}

/// Straw bale with two twine grooves round it (resin) and a slightly eased top edge.
fn bale(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let b = hull(&[bx(x0, x1, y0, y1, z - 0.1, z + h - 0.5), bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, z + h - 0.01, z + h)]);
    if cfg.fdm {
        return b.clone();
    }
    let mut cuts = Vec::new();
    for t in [0.3, 0.7] {
        let x = x0 + (x1 - x0) * t;
        cuts.push(
            &bx(x - 0.2, x + 0.2, y0 - 1.0, y1 + 1.0, z + 0.5, z + h + 1.0)
                - &bx(x - 1.0, x + 1.0, y0 + 0.3, y1 - 0.3, z, z + h - 0.3),
        );
    }
    diff(&b, &cuts)
}
