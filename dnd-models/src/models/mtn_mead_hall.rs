//! Mountain Stone Town (#167): Mead Hall (`mtn_mead_hall`, #177).
//!
//! A low, thick-walled stone feasting hall with carved timber beams, 3x2 squares. Two prints:
//!
//!     hall  - dry-stone rubble walls with big long-and-short corner quoins on a flagstone floor.
//!             The front has a wide double door in a heavy carved timber frame (posts and a lintel
//!             beam incised with a chevron band) with both plank leaves folded back against the wall,
//!             a worn threshold step outside. The roof's tie beams run through the long walls: outside,
//!             eight carved beam ends project under the eaves (a ringed neck, an eye on each cheek and
//!             a notched snout, the underside cut back at 45 degrees so they print without supports);
//!             inside, each beam stub rests on the wall at the same height. Three small high windows in
//!             the back wall, one in each end wall.
//!             Inside: a long stone-kerbed hearth down the middle of the floor with logs, embers and a
//!             cauldron on three stones; a long table with two benches along the back, two shorter
//!             tables with benches along the front either side of the door path, set with tankards and
//!             platters; a raised dais at the west end carrying a carved high seat; ale casks (two
//!             standing, one on a cradle with a spigot) at the east end; round shields hung on the walls.
//!             Detail pass: a boar roasting on a spit (forked posts, crank) over the west end of the hearth;
//!             a stag's antlers on a plaque over the door; two spears crossed behind a round shield hung
//!             on the front wall either side of the door.
//!     roof  - removable 45-degree stone-slab roof with a deep eave overhang that shades the beam
//!             ends, dry-stone gables, joined ridge stones, crossed barge boards at both gables that rise
//!             above the ridge in carved horns, and a small slab-capped smoke louvre over the hearth;
//!             it drops in on a locating lip
//!
//! Frame: front = -Y, x along the front, z up.
use crate::geom::{v, V3};
use crate::kits::mountain::{drystone_walls, rune_band, slate_roof, stone};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, make_room, minmax, on_face, prism, rod, sphere, union,
    Opening, FLOOR, T,
};
use crate::kits::village_walls::{door_leaf, floor_flags};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// double door opening
const DW: f64 = 20.0;
/// double door opening
const DH: f64 = 30.0;
/// 70.0 x 40.8 outer walls
const W: f64 = 70.0;
/// 70.0 x 40.8 outer walls
const D: f64 = 40.8;
/// wall height
const HW: f64 = 44.0;
/// door post width
const DP: f64 = 2.2;
/// beam positions along the long walls
const BEAM_U: [f64; 4] = [-24.5, -15.5, 15.5, 24.5];
/// top of the tie beams, under the eave soffit
const ZB: f64 = 38.4;
/// inner half-extents (32.6, 18.0)
const XI: f64 = 32.6;
/// inner half-extents (32.6, 18.0)
const YI: f64 = 18.0;
/// eave overhang (inside the 2-square footprint)
const OE: f64 = 4.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 177;
    let mut rng = Rng::new(seed as u64);
    let qseed = seed + 11;
    let door = Opening { kind: "door", u: 0.0, z0: FLOOR, w: DW, h: DH, ..Opening::default() };
    let faces = vec![
        ("front", vec![door]),
        (
            "back",
            [-20.0, 0.0, 20.0]
                .into_iter()
                .map(|u_| Opening { kind: "window", u: u_, z0: 20.0, w: 5.6, h: 8.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 24.0, w: 5.6, h: 7.5, ..Opening::default() }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 24.0, w: 5.6, h: 7.5, ..Opening::default() }]),
    ];
    let body = drystone_walls(cfg, W, D, HW, &faces, &mut rng, qseed, T, FLOOR, "drystone");
    let body = &body - &floor_flags(W, D, FLOOR, &mut rng, T, 5.0);
    let body = &body + &on_face(&door_frame(cfg), "front", W, D);
    let beams = union(&BEAM_U.into_iter().map(|u_| beam_end(cfg, u_)).collect::<Vec<_>>());
    let body = union(&[body, on_face(&beams, "front", W, D), on_face(&beams, "back", W, D)]);
    let deco = union(&[
        antlers(cfg, 0.0, FLOOR + DH + 3.0, 7.5),
        spears_and_shield(cfg, -27.0, FLOOR + 22.0),
        spears_and_shield(cfg, 27.0, FLOOR + 22.0),
    ]);
    let body = &body + &on_face(&deco, "front", W, D);
    let mut furn = vec![
        long_hearth(cfg, &mut Rng::new((seed + 3) as u64)),
        table_set(cfg, -22.0, 22.0, 7.4, 11.4, &mut Rng::new((seed + 4) as u64)),
        table_set(cfg, -24.0, -8.5, -11.4, -7.4, &mut Rng::new((seed + 5) as u64)),
        table_set(cfg, 8.5, 24.0, -11.4, -7.4, &mut Rng::new((seed + 6) as u64)),
        high_seat(cfg),
        roast_spit(cfg, -15.0, -3.0, FLOOR + 8.5),
        barrel(cfg, XI - 3.2, -YI + 3.4, 2.7, 8.0, None),
        barrel(cfg, XI - 3.4, -YI + 9.6, 2.4, 7.0, None),
        barrel(cfg, XI - 3.6, 7.0, 2.5, 7.6, Some("y")),
    ];
    let mut srng = Rng::new((seed + 8) as u64);
    for x in [-10.0, 10.0, -28.0] {
        furn.push(shield(cfg, YI, x, FLOOR + 22.0, &mut srng, -1.0));
    }
    for x in [-18.0, 18.0, -27.0, 27.0] {
        furn.push(shield(cfg, -YI, x, FLOOR + 21.0, &mut srng, 1.0));
    }
    let hall = union(&[vec![body], furn].concat());
    // removable stone-slab roof with a deep eave, crossed barge boards and a smoke louvre
    let roof = slate_roof(cfg, W, D, HW, seed, 45.0, None, OE, 2.0, Some(4.6), true, "slate");
    // underside of the slab
    let zu = |y: f64| HW + D / 2.0 - y.abs();
    let tv = T / 45.0_f64.to_radians().cos();
    let r_top = zu(0.0) + tv;
    let xe = W / 2.0 + 2.0;
    let ye = D / 2.0 + OE;
    let bt = cfg.fdm_min(1.2, 1.4);
    let mut extra: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let [xa, xb] = minmax(sx * xe, sx * (xe - bt));
        // board s follows the underside of slope s and runs on past the ridge as a horn
        for s in [-1.0, 1.0] {
            // horn tip
            let yt = -s * 6.5;
            let ya = s * (ye - 0.2);
            let l = |y: f64| HW + D / 2.0 - s * y;
            let prof = vec![[ya, l(ya) - 1.8], [ya, l(ya) + 0.6], [yt, l(yt) + 0.6], [yt, l(yt) - 1.8]];
            let mut board = prism(&prof, xa, xb);
            let knob = sphere(1.3, 20).scale(bt / 2.6 + 0.2, 1.0, 1.0).translate((xa + xb) / 2.0, yt + s * 0.4, l(yt) - 0.6);
            // a row of drilled dots along the outer face
            if !cfg.fdm {
                let mut dots: Vec<Manifold> = Vec::new();
                for k in 1..9 {
                    let y = ya - s * k as f64 * 2.8;
                    if s * y < 1.0 {
                        break;
                    }
                    dots.push(cyl_x(
                        y,
                        l(y) - 0.6,
                        0.35,
                        if sx > 0.0 { sx * xe - 0.35 } else { sx * xe - 1.0 },
                        if sx > 0.0 { sx * xe + 1.0 } else { sx * xe + 0.35 },
                        12,
                    ));
                }
                board = diff(&board, &dots);
            }
            extra.extend([board, knob]);
        }
    }
    // smoke louvre on the ridge over the hearth: a slab box with slots under a small gabled cap
    let (lx, ly) = (5.0, 3.0);
    let louv = bx(-lx, lx, -ly, ly, r_top - 2.0, r_top + 3.2);
    let louv = diff(
        &louv,
        &(0..4)
            .map(|k| bx(-lx + 1.4 + k as f64 * 2.4, -lx + 2.6 + k as f64 * 2.4, -ly - 1.0, ly + 1.0, r_top + 0.6, r_top + 2.4))
            .collect::<Vec<_>>(),
    );
    let cap = prism(&[[-ly - 1.2, r_top + 3.0], [ly + 1.2, r_top + 3.0], [0.0, r_top + 3.0 + ly + 1.2]], -lx - 0.8, lx + 0.8);
    extra.extend([louv, cap]);
    let roof = union(&[vec![roof], extra].concat());
    let mut pieces = vec![("hall", hall), ("roof", roof)];
    make_room(&mut pieces, "hall", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Heavy timber door frame in face-local coords: two posts and a lintel beam over the door,
/// the lintel carved with a chevron band and its ends cut back as small scrolls.
fn door_frame(cfg: &Cfg) -> Manifold {
    let yf = -1.8;
    let mut posts = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                s * DW / 2.0 + (if s > 0.0 { 0.0 } else { -DP }),
                s * DW / 2.0 + (if s > 0.0 { DP } else { 0.0 }),
                yf,
                0.6,
                FLOOR,
                FLOOR + DH,
            )
        })
        .collect::<Vec<_>>();
    let (zl0, zl1) = (FLOOR + DH, FLOOR + DH + 3.6);
    let xl = DW / 2.0 + DP + 2.4;
    let mut lint = prism(&[[0.6, zl0], [yf, zl0], [yf, zl1], [0.6, zl1]], -xl, xl);
    // scrolled ends: the bottom corners rounded off
    for s in [-1.0, 1.0] {
        lint = diff(
            &lint,
            &[bx(
                s * xl - 1.4 * (s > 0.0) as i64 as f64,
                s * xl + 1.4 * (s < 0.0) as i64 as f64,
                yf - 1.0,
                1.0,
                zl0 - 1.0,
                zl0 + 1.2,
            )],
        );
        lint = &lint + &cyl_y(s * (xl - 1.4), zl0 + 1.2, 1.2, yf, 0.6, 24);
    }
    if !cfg.fdm {
        lint = diff(&lint, &[rune_band(cfg, -xl + 1.8, xl - 1.8, zl0 + 0.1, zl1 - 0.1, yf, 2.8)]);
        // a groove down each post face
        lint = union(
            &[
                vec![lint],
                posts
                    .iter()
                    .zip([-DW / 2.0 - DP / 2.0, DW / 2.0 + DP / 2.0])
                    .map(|(p, c)| {
                        diff(
                            p,
                            &[&bx(-50.0, 50.0, yf - 1.0, yf + 0.35, FLOOR + 2.0, FLOOR + DH - 2.0)
                                ^ &bx(c - 0.17, c + 0.17, -5.0, 5.0, 0.0, 60.0)],
                        )
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
        posts = Vec::new();
    }
    let mut step = stone(-DW / 2.0 - 3.0, DW / 2.0 + 3.0, 0.0, FLOOR, 3.2, T);
    if !cfg.fdm {
        step = diff(&step, &[bx(-DW / 2.0 - 4.0, DW / 2.0 + 4.0, -1.8 - 0.17, -1.8 + 0.17, FLOOR - 0.3, FLOOR + 1.0)]);
    }
    let mut leaves: Vec<Manifold> = Vec::new();
    let lw = DW / 2.0;
    // both leaves folded back against the wall, clear of the posts
    for s in [-1.0, 1.0] {
        let xa = DW / 2.0 + DP + 0.4;
        if s > 0.0 {
            leaves.push(door_leaf(cfg, xa, xa + lw, FLOOR, FLOOR + DH));
        } else {
            leaves.push(door_leaf(cfg, -xa - lw, -xa, FLOOR, FLOOR + DH));
        }
    }
    union(&[posts, vec![lint, step], leaves].concat())
}

/// One tie beam in face-local coords (y < 0 outside): a carved end projecting 4.6 mm under the
/// eaves and a stub resting inside on the wall. Both undersides rise at 45 degrees to the wall face.
fn beam_end(cfg: &Cfg, u_: f64) -> Manifold {
    let bw = 2.8;
    let hb = 2.6;
    let p = 4.0;
    let (x0, x1) = (u_ - bw / 2.0, u_ + bw / 2.0);
    // outside: square top, a notched snout, 45-degree underside back to the wall
    let out = prism(
        &[[0.4, ZB], [-p, ZB], [-p, ZB - 1.1], [-p + 0.6, ZB - 1.4], [-p + 0.8, ZB - hb], [0.4, ZB - hb - (p - 0.8) - 0.4]],
        x0,
        x1,
    );
    // inside: stub with a 45-degree underside
    let stub = prism(&[[T - 0.4, ZB], [T + 2.6, ZB], [T + 2.6, ZB - hb], [T - 0.4, ZB - hb - 3.0]], x0, x1);
    let mut parts = vec![out.clone(), stub];
    if !cfg.fdm {
        let g = 0.35;
        // ringed neck: a groove round the top and both cheeks
        let ring = bx(x0 - 1.0, x1 + 1.0, -p + 1.6 - g / 2.0, -p + 1.6 + g / 2.0, ZB - 0.35, ZB + 1.0);
        let ring = &ring + &bx(x0 - 1.0, x0 + 0.35, -p + 1.6 - g / 2.0, -p + 1.6 + g / 2.0, ZB - hb, ZB + 1.0);
        let ring = &ring + &bx(x1 - 0.35, x1 + 1.0, -p + 1.6 - g / 2.0, -p + 1.6 + g / 2.0, ZB - hb, ZB + 1.0);
        // an eye on each cheek, a notch across the snout
        let eyes = &cyl_x(-p + 0.75, ZB - 0.9, 0.45, x0 - 1.0, x0 + 0.35, 16)
            + &cyl_x(-p + 0.75, ZB - 0.9, 0.45, x1 - 0.35, x1 + 1.0, 16);
        let notch = bx(x0 - 1.0, x1 + 1.0, -p - 1.0, -p + 0.35, ZB - 0.75 - g / 2.0, ZB - 0.75 + g / 2.0);
        parts[0] = diff(&out, &[ring, eyes, notch]);
    }
    union(&parts)
}

/// Detail pass: a stag's antlers mounted over the door on a carved wooden plaque (face-local frame:
/// u along the face, y < 0 outward), each beam curving out and up with three tines.
fn antlers(cfg: &Cfg, u_: f64, z: f64, span: f64) -> Manifold {
    let rr = cfg.pick(0.45, 0.6);
    let yo = -0.6;
    // plaque
    // skull boss
    let mut parts = vec![
        bx(u_ - 1.8, u_ + 1.8, -1.0, 0.2, z - 2.4, z + 1.2),
        sphere(1.0, cfg.seg(20)).scale(1.2, 0.9, 1.3).translate(u_, -1.2, z - 0.4),
    ];
    for sx in [-1.0, 1.0] {
        // tips stay under the eave
        let pts = vec![
            [u_ + sx * 0.8, yo - 0.8, z + 0.4],
            [u_ + sx * span * 0.45, yo - 1.4, z + 1.8],
            [u_ + sx * span * 0.8, yo - 1.2, z + 3.4],
            [u_ + sx * span, yo - 0.8, z + 5.2],
        ];
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(rod(V3(a), V3(b), rr, cfg.seg(24)));
        }
        for q in pts.iter().copied() {
            parts.push(at(&sphere(rr, 12), V3(q)));
        }
        // tines
        for (_, (t, du, dz)) in [(0, -0.8, 2.2), (1, -0.3, 2.4), (2, 0.5, 1.8)].into_iter().enumerate() {
            let a = V3(pts[t as usize]) + (V3(pts[(t + 1) as usize]) - V3(pts[t as usize])) * 0.55;
            parts.push(rod(a, a + v(sx * du, -0.4, dz), rr * 0.85, cfg.seg(24)));
        }
    }
    union(&parts)
}

/// Detail pass: two spears crossed behind a round shield, hung on the outside of the front wall
/// (face-local frame, y < 0 outward).
fn spears_and_shield(cfg: &Cfg, u_: f64, z: f64) -> Manifold {
    let rr = cfg.pick(0.45, 0.6);
    let ys = -rr * 0.7;
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let a = v(u_ - sx * 6.5, ys, z - 7.0);
        let b = v(u_ + sx * 6.5, ys, z + 7.5);
        parts.push(rod(a, b, rr, cfg.seg(24)));
        let d = (b - a) / (b - a).len();
        let head = cylinder(2.6, 0.95, 0.15, 4).scale(1.0, cfg.pick(0.5, 0.75), 1.0);
        let tilt = d[2].acos().to_degrees();
        parts.push(at(&head.rotate(0.0, tilt, d[1].atan2(d[0]).to_degrees()), b));
    }
    let th = cfg.fdm_min(0.8, 1.1);
    // the shield
    parts.push(cyl_y(u_, z, 4.0, ys - rr - th, ys, cfg.seg(40)));
    // boss
    parts.push(cyl_y(u_, z, 1.2, ys - rr - th - 0.8, ys - rr - th + 0.1, cfg.seg(24)));
    if !cfg.fdm {
        // rim
        parts.push(
            &cyl_y(u_, z, 4.0, ys - rr - th - 0.3, ys - rr - th + 0.1, cfg.seg(40))
                - &cyl_y(u_, z, 3.5, ys - rr - th - 1.0, ys, cfg.seg(40)),
        );
    }
    union(&parts)
}

/// Long hearth down the middle of the floor: a kerb of dressed stones round a bed of ash, logs
/// laid along it, embers, and a cauldron standing on three stones at the east end.
fn long_hearth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y0, y1) = (-17.0, 17.0, -3.6, 3.6);
    let kw = cfg.fdm_min(1.4, 1.6);
    let zk = FLOOR + 2.2;
    let mut kerb = diff(&bx(x0, x1, y0, y1, FLOOR - 0.3, zk), &[bx(x0 + kw, x1 - kw, y0 + kw, y1 - kw, FLOOR + 0.5, zk + 1.0)]);
    if !cfg.fdm {
        let mut joints = arange(x0 + 4.2, x1 - 2.0, 4.4)
            .into_iter()
            .map(|x| bx(x - 0.17, x + 0.17, y0 - 1.0, y1 + 1.0, FLOOR + 0.6, zk + 1.0))
            .collect::<Vec<_>>();
        for y in [0.0] {
            joints.push(bx(x0 - 1.0, x1 + 1.0, y - 0.17, y + 0.17, FLOOR + 0.6, zk + 1.0));
        }
        kerb = diff(&kerb, &joints.iter().map(|j| j - &bx(x0 + kw, x1 - kw, y0 + kw, y1 - kw, 0.0, 9.0)).collect::<Vec<_>>());
    }
    let mut out = vec![kerb];
    // logs along the hearth, embers between them
    for [xa, xb, yc, zc] in [[-14.5, -3.0, -1.0, 1.4], [-12.0, -1.5, 1.1, 1.3], [-8.0, 2.5, 0.0, 2.6], [1.0, 8.5, -0.8, 1.4]] {
        out.push(cyl_x(yc, FLOOR + 0.5 + zc - 0.6, 1.0, xa, xb, cfg.seg(24)));
    }
    for _ in 0..22 {
        let (x, y) = (rng.uniform(x0 + kw + 0.8, 9.0), rng.uniform(y0 + kw + 0.6, y1 - kw - 0.6));
        out.push(sphere(rng.uniform(0.5, 0.8), 10).translate(x, y, FLOOR + 0.6));
    }
    // cauldron on three stones
    let cx = 12.6;
    for a in [90.0_f64, 210.0, 330.0] {
        out.push(stone(-0.8, 0.8, FLOOR + 0.4, FLOOR + 2.0, 0.8, 0.8).translate(
            cx + 1.5 * a.to_radians().cos(),
            1.5 * a.to_radians().sin(),
            0.0,
        ));
    }
    let pot = cone(cx, 0.0, FLOOR + 1.9, 1.9, 2.5, 3.8, cfg.seg(40));
    let pot = diff(&pot, &[cyl(cx, 0.0, FLOOR + 3.4, 2.5 - cfg.pick(0.7, 1.1), 3.0, cfg.seg(40))]);
    let pot = &pot
        + &(&cyl(cx, 0.0, FLOOR + 5.3, 2.75, cfg.fdm_min(0.6, 1.1), cfg.seg(40))
            - &cyl(cx, 0.0, FLOOR + 5.0, 2.0, 2.0, cfg.seg(40)));
    out.push(pot);
    // stew
    out.push(cyl(cx, 0.0, FLOOR + 3.4, 1.9, 1.2, cfg.seg(40)));
    union(&out)
}

/// Trestle table with a bench along each long side; tankards and platters on the top.
fn table_set(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng) -> Manifold {
    let tt = cfg.fdm_min(1.2, 1.4);
    let tz = FLOOR + 9.5;
    let mut out = vec![bx(x0, x1, y0, y1, tz - tt, tz)];
    // trestle ends with a foot bar
    for x in [x0 + 1.6, x1 - 1.6] {
        out.push(bx(x - 0.7, x + 0.7, (y0 + y1) / 2.0 - 0.7, (y0 + y1) / 2.0 + 0.7, FLOOR - 0.3, tz - tt + 0.05));
        out.push(bx(x - 0.8, x + 0.8, y0 + 0.4, y1 - 0.4, FLOOR - 0.3, FLOOR + 1.0));
    }
    let bz = FLOOR + 5.5;
    for (side, on) in [(-1.0, true), (1.0, true)] {
        if !on {
            continue;
        }
        let [yb0, yb1] = if side < 0.0 { [y0 - 3.8, y0 - 1.4] } else { [y1 + 1.4, y1 + 3.8] };
        out.push(bx(x0 + 1.0, x1 - 1.0, yb0, yb1, bz - tt, bz));
        for x in [x0 + 2.4, x1 - 2.4] {
            out.push(bx(x - 0.6, x + 0.6, yb0 + 0.3, yb1 - 0.3, FLOOR - 0.3, bz - tt + 0.05));
        }
    }
    let n = ((x1 - x0) / 5.5).floor() as i64;
    for i in 0..n {
        let x = x0 + (i as f64 + 0.5) * (x1 - x0) / n as f64 + rng.uniform(-0.6, 0.6);
        for [_, yy] in [[-1.0, y0 + 1.1], [1.0, y1 - 1.1]] {
            // tankard with a handle
            if rng.unit() < 0.55 {
                let tk = cone(x, yy, tz - 0.05, 0.85, 0.75, 2.2, 20);
                let mut hd = cyl_x(yy, tz + 1.1, 0.75, x + 0.55, x + cfg.pick(1.15, 1.6), 16);
                if !cfg.fdm {
                    hd = &hd - &cyl_x(yy, tz + 1.1, 0.3, x, x + 2.0, 12);
                }
                out.extend([tk, hd]);
            } else {
                // platter with a loaf
                out.push(cone(x, yy, tz - 0.05, 1.5, 1.7, cfg.fdm_min(0.5, 1.1), 24));
                out.push(sphere(1.0, 16).scale(1.0, 0.8, 0.6).translate(x, yy, tz + 0.4));
            }
        }
    }
    union(&out)
}

/// Raised dais against the west wall with a carved high seat facing down the hall.
fn high_seat(cfg: &Cfg) -> Manifold {
    let xd = -XI + 7.0;
    let mut dais = bx(-XI - 0.1, xd, -9.0, 9.0, FLOOR - 0.3, FLOOR + 1.8);
    if !cfg.fdm {
        dais = diff(
            &dais,
            &[
                bx(xd - 0.6, xd + 1.0, -10.0, 10.0, FLOOR + 1.45, FLOOR + 1.9),
                bx(-XI, xd + 1.0, -0.17, 0.17, FLOOR + 1.45, FLOOR + 1.9),
            ],
        );
    }
    let mut out = vec![dais];
    let zs = FLOOR + 1.8;
    let (sx0, sx1) = (-XI + 0.8, -XI + 6.0);
    let seat = bx(sx0, sx1, -2.8, 2.8, zs + 4.6, zs + 5.8);
    let sw = cfg.fdm_min(0.6, 1.2);
    let sides = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(sx0, sx1, s * 2.8 - sw * (s < 0.0) as i64 as f64, s * 2.8 + sw * (s > 0.0) as i64 as f64, zs - 0.1, zs + 9.0))
        .collect::<Vec<_>>();
    // open into legs
    let sides = sides.iter().map(|p| diff(p, &[bx(sx0 + 1.0, sx1 - 1.0, -5.0, 5.0, zs - 0.5, zs + 3.6)])).collect::<Vec<_>>();
    let mut back = bx(sx0 - 0.1, sx0 + 1.2, -3.4, 3.4, zs - 0.1, zs + 18.0);
    if !cfg.fdm {
        back = diff(
            &back,
            &[rune_band(cfg, -3.0, 3.0, zs + 10.0, zs + 15.0, 0.0, 2.2).rotate(0.0, 0.0, 90.0).translate(sx0 + 1.2, 0.0, 0.0)],
        );
    }
    let posts = [-1.0, 1.0]
        .into_iter()
        .map(|s| &cyl(sx0 + 0.6, s * 3.4, zs - 0.1, 0.9, 19.0, 20) + &sphere(1.3, 20).translate(sx0 + 0.6, s * 3.4, zs + 19.6))
        .collect::<Vec<_>>();
    out.extend([seat, back]);
    out.extend(sides);
    out.extend(posts);
    // a fur draped over the seat
    out.push(hull(&[
        bx(sx0 + 1.2, sx1 + 0.3, -2.2, 2.2, zs + 5.7, zs + 5.8),
        bx(sx0 + 1.4, sx1 - 0.2, -1.9, 1.9, zs + 6.4, zs + 6.5),
    ]));
    union(&out)
}

/// Detail pass: a boar roasting on a spit over the west end of the long hearth: two forked posts
/// standing in the ash, the spit rod with a crank handle, and the carcass (body, haunches, head with
/// a snout and ears, trussed legs).
fn roast_spit(cfg: &Cfg, x0: f64, x1: f64, zs: f64) -> Manifold {
    let pr = cfg.pick(0.5, 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [x0, x1] {
        parts.push(rod(v(x, 0.0, FLOOR + 0.3), v(x, 0.0, zs - 0.6), pr, cfg.seg(24)));
        // the fork
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x, 0.0, zs - 0.9), v(x, sy * 0.9, zs + 0.7), pr * 0.85, cfg.seg(24)));
        }
    }
    // spit
    parts.push(rod(v(x0 - 1.4, 0.0, zs), v(x1 + 0.6, 0.0, zs), cfg.pick(0.35, 0.5), cfg.seg(24)));
    // crank
    parts.extend([
        rod(v(x0 - 1.4, 0.0, zs), v(x0 - 1.4, 0.0, zs - 2.2), cfg.pick(0.35, 0.5), cfg.seg(24)),
        rod(v(x0 - 1.4, 0.0, zs - 2.2), v(x0 - 2.6, 0.0, zs - 2.2), cfg.pick(0.35, 0.5), cfg.seg(24)),
    ]);
    let xc = (x0 + x1) / 2.0;
    let e = |c: [f64; 3], r: [f64; 3]| at(&sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]), V3(c));
    // body, haunch
    // head, snout
    parts.extend([
        e([xc, 0.0, zs], [3.6, 1.7, 1.6]),
        e([xc + 2.6, 0.0, zs - 0.1], [1.6, 1.6, 1.5]),
        e([xc - 3.4, 0.0, zs + 0.1], [1.4, 1.2, 1.2]),
        e([xc - 4.8, 0.0, zs - 0.1], [0.8, 0.65, 0.6]),
    ]);
    for sy in [-1.0, 1.0] {
        // ears
        parts.push(cylinder(0.9, 0.45, 0.12, 12).rotate(0.0, -20.0, 0.0).translate(xc - 3.0, sy * 0.6, zs + 1.0));
        for xx in [xc - 1.8, xc + 2.4] {
            // trussed legs
            parts.push(rod(
                v(xx, sy * 0.9, zs - 0.6),
                v(xx + 0.6 * (if xx > xc { 1.0 } else { -1.0 }), sy * 0.5, zs - 2.2),
                cfg.pick(0.35, 0.5),
                cfg.seg(24),
            ));
        }
    }
    union(&parts)
}

/// Standing cask with two hoops (rot=None) or one lying along Y on a cradle (rot='y').
fn barrel(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64, rot: Option<&str>) -> Manifold {
    let body = &cone(0.0, 0.0, 0.0, r, r + 0.3, h / 2.0, 40) + &cone(0.0, 0.0, h / 2.0, r + 0.3, r, h / 2.0, 40);
    let hoops = [h * 0.2, h * 0.8 - 0.3]
        .into_iter()
        .map(|z| cyl(0.0, 0.0, z - 0.3, r + 0.25, cfg.fdm_min(0.6, 1.0), 40))
        .collect::<Vec<_>>();
    let mut b = union(&[vec![body], hoops].concat());
    if rot == Some("y") {
        b = b.translate(0.0, 0.0, -h / 2.0).rotate(90.0, 0.0, 0.0);
        let spig = cyl_y(0.0, -r * 0.5, if !cfg.fdm { 0.45 } else { 0.55 }, -h / 2.0 - 1.2, -h / 2.0 + 0.2, 12);
        b = &b + &spig;
        let zc = FLOOR + 2.2 + r;
        let chocks = [-h / 4.0, h / 4.0]
            .into_iter()
            .map(|yc| {
                &bx(-r - 0.4, r + 0.4, yc - 0.7, yc + 0.7, FLOOR - 0.3, FLOOR + 2.4)
                    - &cyl_y(0.0, zc, r - 0.1, yc - 1.0, yc + 1.0, 32)
            })
            .collect::<Vec<_>>();
        return union(&[vec![b.translate(0.0, 0.0, zc)], chocks].concat()).translate(x, y, 0.0);
    }
    b.translate(x, y, FLOOR - 0.3)
}

/// Round shield hung flat on an inner wall face (inward = +1 hangs on the front wall facing +Y).
fn shield(cfg: &Cfg, face_y: f64, x: f64, z: f64, rng: &mut Rng, inward: f64) -> Manifold {
    let r = 3.0;
    let th = cfg.fdm_min(0.7, 1.0);
    let y0 = face_y - inward * 0.1;
    let disc = cyl_y(x, z, r, y0.min(y0 + inward * th), y0.max(y0 + inward * th), cfg.seg(40));
    let rim = &cyl_y(x, z, r, y0.min(y0 + inward * (th + 0.3)), y0.max(y0 + inward * (th + 0.3)), cfg.seg(40))
        - &cyl_y(x, z, r - cfg.pick(0.5, 1.1), y0 - 3.0, y0 + 3.0, cfg.seg(40));
    let boss = sphere(0.9, 20).scale(1.0, 0.7, 1.0).translate(x, y0 + inward * th, z);
    let mut parts = vec![disc, rim, boss];
    // painted-board division lines: two grooves crossing at the boss
    if !cfg.fdm {
        let a = rng.uniform(0.0, 90.0);
        for k in [0.0, 90.0] {
            let g = bx(-r + 0.5, r - 0.5, -0.2, 0.2, -0.17, 0.17).rotate(0.0, a + k, 0.0);
            parts[0] = &parts[0] - &g.translate(x, y0 + inward * th, z);
        }
    }
    union(&parts)
}
