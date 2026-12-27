//! Forest Treetop Village (#314): Library Tree (#328, `forest_library_tree`, 2x2).
//!
//! A giant hollow tree turned into a library. Base: moss plate and a flared bark trunk with a round-topped
//! front door in a raised living-wood frame under a carved plaque (an open-book relief), a hanging lantern
//! beside the door, a ground-floor bore lined with curved bookshelves full of books (every seventh book
//! leaning, gaps between runs), a reading nook with a window seat, cushion and a stack of books at the round
//! window, buttress roots, toadstools, rocks, and a crate with books; outside a spiral stair of ten treads on
//! 45-degree fins climbs the trunk with a rope rail to a landing at the upper door. Upper: separate print,
//! the second floor with a plank floor and a stepped lip that seats on the base along a 45-degree joint, an
//! upper door with a woven mat, two nook windows with seats and cushions (an open book on one), more
//! shelves and books and a wall-hugging interior stair. Crown: separate print, a plug and a 45-degree seat
//! under a domed canopy shingled with rows of leaves, a rounded knot with a curled sprout on top and two leafy
//! branch stubs, one with a hanging lantern. Pieces seat on one another along 45-degree cones, so they print in
//! assembled orientation without supports under the joints.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::{glade_plate, rock, small_toadstool};
use crate::kits::village::{arange, bx, ccw, chain, cone, cyl, cyl_y, diff, revolve_part, rod, section, sphere, union, CLEAR, G};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf, leaf_spray};
use crate::kits::village_props::walks_rope;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// trunk outer radius
const R_O: f64 = 17.5;
/// moss plate height (top surface)
const PH: f64 = 2.0;
/// trunk axis
const C: [f64; 2] = [0.0, 1.0];
/// upper floor top
const Z_UF: f64 = 40.0;
/// split between base and upper
const Z1: f64 = 38.0;
/// ground floor top
const Z_FL: f64 = 3.0;
/// bore radius (wall 2.4)
const R_I: f64 = 15.1;
/// split between upper and crown
const Z2: f64 = 76.0;
/// canopy eave radius
const R_EAVE: f64 = 24.5;
/// canopy apex
const Z_CAP: f64 = 106.0;
/// upper door sill (the 45-degree seat cone clears 40.0 only at r > 16.9)
const Z_SILL: f64 = 41.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(328);
    let fx = 2.0 * G / 2.0 - 0.05;
    let clip = bx(-fx, fx, -fx, fx, -1.0, 300.0);
    Ok(Built {
        pieces: vec![
            ("base", &base(cfg, &mut rng) ^ &clip),
            ("upper", &upper(cfg, &mut rng) ^ &clip),
            ("crown", &crown(cfg, &mut rng) ^ &clip),
        ],
        info: Vec::new(),
    })
}

/// Profile [(r, z), ...] revolved about the Z axis through the origin from angle a0 to a1 (degrees).
fn rev(cfg: &Cfg, prof: &[[f64; 2]], a0: f64, a1: f64) -> Manifold {
    let span = a1 - a0;
    let m = revolve_part(&section(&ccw(prof)), cfg.seg(96), span);
    if a0 != 0.0 {
        m.rotate(0.0, 0.0, a0)
    } else {
        m
    }
}

/// Ten treads of an outside spiral stair on 45-degree-ish fins, a landing at the upper door and the rope
/// rail. Returns (parts, tread center points).
fn stair(cfg: &Cfg) -> (Vec<Manifold>, Vec<[f64; 2]>) {
    let (mut parts, mut cents, mut posts) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..10 {
        let ac = modulo(330.0 + 20.0 * k as f64, 360.0);
        let zt = 5.0 + 3.5 * k as f64;
        parts.push(rev(cfg, &[[R_O - 0.3, zt - 2.0], [24.0, zt - 2.0], [24.0, zt], [R_O - 0.3, zt]], ac - 9.0, ac + 9.0));
        let mut br =
            rev(cfg, &[[R_O - 0.3, zt - 8.0], [24.0, zt - 2.0], [24.0, zt - 1.7], [R_O - 0.3, zt - 1.7]], ac - 2.5, ac + 2.5);
        if k == 0 {
            br = &br ^ &bx(-40.0, 40.0, -40.0, 40.0, PH - 0.3, 100.0);
        }
        parts.push(br);
        let rm = 0.5 * (R_O + 24.0);
        cents.push([C[0] + rm * ac.to_radians().cos(), C[1] + rm * ac.to_radians().sin()]);
        if k % 2 == 0 {
            posts.push([C[0] + 23.0 * ac.to_radians().cos(), C[1] + 23.0 * ac.to_radians().sin(), zt]);
        }
    }
    // landing at the upper door (angle 170): top = upper floor, bottom 2.4 below
    parts.push(rev(cfg, &[[R_O + 0.1, Z_UF - 2.4], [24.0, Z_UF - 2.4], [24.0, Z_UF], [R_O + 0.1, Z_UF]], 157.0, 183.0));
    for a in [170.0, 159.0, 181.0] {
        parts.push(rev(
            cfg,
            &[[R_O - 0.3, Z_UF - 2.4 - 7.0], [24.0, Z_UF - 2.4], [24.0, Z_UF - 2.1], [R_O - 0.3, Z_UF - 2.1]],
            a - 2.5,
            a + 2.5,
        ));
    }
    let stair = parts.iter().map(|p| p.translate(C[0], C[1], 0.0)).collect::<Vec<_>>();
    cents.push([C[0] + 20.8 * 170.0_f64.to_radians().cos(), C[1] + 20.8 * 170.0_f64.to_radians().sin()]);
    let pr = cfg.r_haft(0.6);
    let mut rail: Vec<Manifold> = Vec::new();
    for [x, y, z] in posts.iter().copied() {
        rail.push(cyl(x, y, z - 0.3, pr, 7.3, cfg.seg(16)));
        rail.push(sphere(pr * 1.15, cfg.seg(16)).translate(x, y, z + 7.0));
    }
    for (a, b) in posts.windows(2).map(|w| (w[0], w[1])) {
        rail.push(walks_rope(cfg, [a[0], a[1], a[2] + 7.0], [b[0], b[1], b[2] + 7.0], 0.8, cfg.r_haft(0.45), 2.5));
    }
    ([stair, rail].concat(), cents)
}

/// Trunk outer radius with its root flare.
fn r_out(z: f64) -> f64 {
    R_O + 4.5 * (-(z - PH) / 4.0).exp()
}

/// Part built on the front (-Y, 270 degrees) side, turned to angle ang about the trunk axis.
fn library_place(m: &Manifold, ang: f64) -> Manifold {
    m.rotate(0.0, 0.0, ang - 270.0).translate(C[0], C[1], 0.0)
}

/// Round-topped opening cutter run out along -Y from the axis.
fn arch_cut(cfg: &Cfg, w: f64, z0: f64, h: f64) -> Manifold {
    let r = w / 2.0;
    let zt = z0 + h - r;
    let l = R_O + 8.0;
    union(&[bx(-r, r, -l, 0.0, z0, zt), cyl_y(0.0, zt, r, -l, 0.0, cfg.seg(48))])
}

/// Flat land: the wall top beyond the last 1.2 mm of the 45-degree cone is cut level at z, so the outer
/// crest is a right angle instead of a 45-degree knife edge.
fn land_cut(cfg: &Cfg, z: f64) -> Manifold {
    cyl(C[0], C[1], z, R_O + 0.8, 10.0, cfg.seg(96))
}

/// Raised living-wood frame (12 points) following an arch outline, standing 1.6 mm outside the opening on
/// the wall surface (rho(z) = trunk radius). Front-side local frame.
fn arch_frame(cfg: &Cfg, w: f64, z0: f64, h: f64, z_b: f64, closed: bool, rho: &dyn Fn(f64) -> f64) -> Manifold {
    let hw = w / 2.0 + 1.6;
    let zc = z0 + h - w / 2.0;
    let mut loc = vec![[-hw, z_b], [-hw, (z_b + zc) / 2.0]];
    for a in linspace(180.0, 0.0, 8) {
        loc.push([hw * a.to_radians().cos(), zc + hw * a.to_radians().sin()]);
    }
    loc.extend([[hw, (z_b + zc) / 2.0], [hw, z_b]]);
    if closed {
        loc.push(loc[0]);
    }
    let mut pts: Vec<V3> = Vec::new();
    for [x, z] in loc.iter().copied() {
        let rr = rho(z) + 0.4;
        pts.push(v(x, -(rr * rr - x * x).sqrt(), z));
    }
    chain(&pts, &[cfg.r_haft(0.9)], cfg.seg(12))
}

/// Carved plaque over the door with an open-book relief.
fn plaque(cfg: &Cfg) -> Manifold {
    let yf = -(R_O + 1.2);
    let body = bx(-3.5, 3.5, yf, -(R_O - 1.0), 33.8, 37.4);
    let t = cfg.pick(0.6, 1.0);
    let pr = bx(0.0, 2.6, -t, 0.4, -1.5, 1.5).rotate(0.0, 0.0, -15.0);
    let pl = bx(-2.6, 0.0, -t, 0.4, -1.5, 1.5).rotate(0.0, 0.0, 15.0);
    let book = union(&[pr, pl]).translate(0.0, yf + 0.2, 35.6);
    union(&[body, book])
}

/// Lantern hung from a bracket rod leaving p0 = (x, y) along the horizontal direction d (ranger_lookout's).
fn lantern(cfg: &Cfg, p0: [f64; 2], d: [f64; 2], lz: f64, out: f64) -> Manifold {
    let (lx, ly) = (p0[0] + out * d[0], p0[1] + out * d[1]);
    let lr = 1.0;
    union(&[
        rod(v(p0[0], p0[1], lz), v(lx, ly, lz), cfg.r_haft(0.5), cfg.seg(24)),
        rod(v(lx, ly, lz), v(lx, ly, lz - 2.0), cfg.r_haft(0.4), cfg.seg(24)),
        cyl(lx, ly, lz - 5.6, lr, 3.6, cfg.seg(16)),
        cone(lx, ly, lz - 2.1, lr, 0.45, 0.9, cfg.seg(16)),
        cone(lx, ly, lz - 6.2, 0.45, lr, 0.65, cfg.seg(16)),
    ])
}

/// Angle ranges minus blocked ones; pieces narrower than min_w degrees are dropped.
fn free(ranges: &[[f64; 2]], blocked: &[[f64; 2]], min_w: f64) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = Vec::new();
    for [a, b] in ranges.iter().copied() {
        let mut segs = vec![[a, b]];
        for [c, d] in blocked.iter().copied() {
            let mut nxt: Vec<[f64; 2]> = Vec::new();
            for [s, e] in segs.iter().copied() {
                if d <= s || c >= e {
                    nxt.push([s, e]);
                    continue;
                }
                if c > s {
                    nxt.push([s, c]);
                }
                if d < e {
                    nxt.push([d, e]);
                }
            }
            segs = nxt;
        }
        for [s, e] in segs.iter().copied() {
            if e - s >= min_w {
                out.push([s, e]);
            }
        }
    }
    out
}

/// Curved shelf with a 45-degree underside, from angle a0 to a1.
fn shelf(cfg: &Cfg, z: f64, a0: f64, a1: f64) -> Manifold {
    rev(cfg, &[[R_I - 2.0, z], [R_I + 0.2, z - 2.2], [R_I + 0.2, z + 1.2], [R_I - 2.0, z + 1.2]], a0, a1)
}

/// Books standing on a shelf top between angles a0 and a1: walk the arc, a 1.5 mm gap every 6-9 books,
/// every 7th book leaning 12 degrees about its radial axis.
fn books(cfg: &Cfg, z_top: f64, a0: f64, a1: f64, rng: &mut Rng, ceiling: f64) -> Vec<Manifold> {
    let rr = R_I - 1.2;
    let wmin = cfg.pick(1.1, 1.2);
    let mut out: Vec<Manifold> = Vec::new();
    let mut a = a0 + 0.6;
    let mut run = rng.integers(6, 10);
    let mut cnt = 0.0;
    let mut idx = 0;
    loop {
        let w = rng.uniform(wmin, 1.7);
        let da = (w / rr).to_degrees();
        if a + da > a1 - 0.4 {
            break;
        }
        let h = rng.uniform(3.4, 4.6);
        let h = h.min(ceiling - z_top);
        if h >= 1.4 {
            let mut bk = bx(-0.9, 0.9, -w / 2.0, w / 2.0, -0.2, h);
            if i64::rem_euclid(idx, 7) == 6 {
                bk = bk.rotate(12.0, 0.0, 0.0);
            }
            out.push(bk.translate(rr, 0.0, z_top).rotate(0.0, 0.0, a + da / 2.0));
        }
        a += da;
        idx += 1;
        cnt += 1.0;
        if cnt >= run as f64 {
            a += (1.5 / rr).to_degrees();
            cnt = 0.0;
            run = rng.integers(6, 10);
        }
    }
    out
}

/// Shelves at heights zs over the angle ranges, with books on each; blocked_fn(z) -> blocked angle ranges.
fn shelving(
    cfg: &Cfg,
    zs: [f64; 4],
    ranges: &[[f64; 2]],
    ceiling: f64,
    rng: &mut Rng,
    blocked_fn: Option<&dyn Fn(f64) -> Vec<[f64; 2]>>,
) -> Vec<Manifold> {
    let mut parts: Vec<Manifold> = Vec::new();
    for z in zs {
        let rg = free(ranges, &blocked_fn.map_or(Vec::new(), |f| f(z)), if blocked_fn.is_none() { 10.0 } else { 8.0 });
        for [a0, a1] in rg.iter().copied() {
            parts.push(shelf(cfg, z, a0, a1));
            parts.extend(books(cfg, z + 1.2, a0, a1, rng, ceiling));
        }
    }
    parts
}

/// Part built with its radial axis along +X, turned to angle ang about the trunk axis.
fn library_at(m: &Manifold, ang: f64) -> Manifold {
    m.rotate(0.0, 0.0, ang).translate(C[0], C[1], 0.0)
}

/// Window seat (45-degree underside) with a cushion and, per kind, a stack of three books on the seat
/// end ('stack'), an open book on the cushion ('open') or nothing more ('plain').
fn nook(cfg: &Cfg, ang: f64, sill: f64, kind: &str) -> Manifold {
    let seat = rev(
        cfg,
        &[[R_I - 3.6, sill - 2.0], [R_I + 0.2, sill - 5.8], [R_I + 0.2, sill], [R_I - 3.6, sill]],
        ang - 14.0,
        ang + 14.0,
    );
    let cush = sphere(1.0, cfg.seg(24)).scale(1.6, 3.0, 0.8).translate(R_I - 1.8, 0.0, sill + 0.2);
    let mut parts = vec![seat];
    if kind == "stack" {
        parts.push(cush.rotate(0.0, 0.0, ang - 3.0));
        let tb = cfg.pick(0.9, 1.0);
        for (k, yaw) in [0.0, 9.0, -7.0].into_iter().enumerate() {
            let b = bx(-1.2, 1.2, -1.4, 1.4, 0.0, tb + 0.1).rotate(0.0, 0.0, yaw).translate(
                R_I - 2.2,
                0.0,
                sill - 0.1 + k as f64 * tb,
            );
            parts.push(b.rotate(0.0, 0.0, ang + 8.5));
        }
    } else if kind == "plain" {
        parts.push(cush.rotate(0.0, 0.0, ang));
    } else {
        parts.push(cush.rotate(0.0, 0.0, ang));
        let tp = cfg.pick(0.6, 1.0);
        let zb = sill + 0.9;
        let pg = vec![
            bx(-1.3, 1.3, 0.0, 2.4, 0.0, tp).rotate(-12.0, 0.0, 0.0),
            bx(-1.3, 1.3, -2.4, 0.0, 0.0, tp).rotate(12.0, 0.0, 0.0),
        ];
        for p in &pg {
            parts.push(p.translate(R_I - 1.8, 0.0, zb).rotate(0.0, 0.0, ang));
        }
    }
    library_at(&union(&parts), 0.0)
}

/// Seat solid at the joint zj: plug, then a 45-degree cone out to the bark (profile of the spec).
fn lip_solid(cfg: &Cfg, zj: f64, shift: f64, plug_r: f64, roof: &[[f64; 2]]) -> Manifold {
    let zc = zj - 0.2 + (R_O + 0.4 - R_I + CLEAR) - shift;
    let mut prof = vec![[0.0, zj - 3.0 - shift], [plug_r, zj - 3.0 - shift], [plug_r, zj - 0.2 - shift], [R_O + 0.4, zc]];
    prof.extend(roof.iter().copied());
    rev(cfg, &prof, 0.0, 360.0).translate(C[0], C[1], 0.0)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (stair_, cents) = stair(cfg);
    let toads = vec![[-22.0, 22.5, 2.4, 1.5], [22.0, 22.5, 3.0, 1.8], [22.5, -14.5, 2.0, 1.4], [-23.3, -9.0, 2.6, 1.6]];
    let rocks = vec![[21.5, -21.0, 3.2, 2.4, 2.6, 20.0], [-12.5, -23.0, 2.8, 2.0, 2.2, -15.0]];
    let crate_xy = [-18.0, -19.0];
    let mut keep = [
        vec![[C[0], C[1], 23.0]],
        cents.iter().copied().map(|[x, y]| [x, y, 4.5]).collect::<Vec<_>>(),
        toads.iter().copied().map(|[x, y, _, _]| [x, y, 2.6]).collect::<Vec<_>>(),
    ]
    .concat();
    for [x, y, rx, _, _, _] in rocks.iter().copied() {
        keep.push([x, y, rx + 1.0]);
    }
    keep.push([crate_xy[0], crate_xy[1], 5.0]);
    let plate = glade_plate(cfg, rng, &keep);
    // trunk with the bore and the door and window openings
    let trunk = bark_trunk(cfg, C[0], C[1], PH - 0.3, Z1 + 3.0, &(|z| r_out(z)), rng, 18, None);
    let bore = cyl(C[0], C[1], Z_FL, R_I, Z1 + 1.0 - Z_FL, cfg.seg(96));
    let door = library_place(&arch_cut(cfg, 13.0, Z_FL, 30.0), 270.0);
    let win = library_place(&arch_cut(cfg, 9.0, 13.0, 12.0), 215.0);
    let trunk = diff(&trunk, &[bore, door, win, land_cut(cfg, Z1 - 0.5 + 1.107 * 1.2)]);
    // door frame, plaque, lantern
    let frame = library_place(&arch_frame(cfg, 13.0, Z_FL, 30.0, Z_FL + 0.6, false, &(|z| r_out(z))), 270.0);
    let plaque_ = library_place(&plaque(cfg), 270.0);
    let d3 = [300.0_f64.to_radians().cos(), 300.0_f64.to_radians().sin()];
    let lant = lantern(cfg, [C[0] + (R_O - 0.5) * d3[0], C[1] + (R_O - 0.5) * d3[1]], d3, 30.0, 4.0);
    // ground-floor shelving, nook and stair
    let inside = shelving(cfg, [7.0, 15.0, 23.0, 31.0], &[[298.0, 360.0], [0.0, 197.0], [233.0, 242.0]], Z1 - 3.4, rng, None);
    let inside = inside.iter().map(|p| p.translate(C[0], C[1], 0.0)).collect::<Vec<_>>();
    let nook_ = nook(cfg, 215.0, 13.0, "stack");
    let roots_ = buttress_roots(cfg, C[0], C[1], 19.5, &[60.0, 110.0, 150.0, 200.0, 240.0], rng, 7.0, 4.0, 2.0);
    // dressing
    let shrooms = toads.iter().copied().map(|[x, y, h, rc]| small_toadstool(cfg, x, y, PH - 0.2, h, rc)).collect::<Vec<_>>();
    let stones =
        rocks.iter().copied().map(|[x, y, rx, ry, h, yw]| rock(cfg, x, y, PH - 0.3, rx, ry, h, rng, yw)).collect::<Vec<_>>();
    let [cx, cy] = crate_xy;
    let crate_ = bx(cx - 3.0, cx + 3.0, cy - 2.5, cy + 2.5, PH - 0.2, PH + 4.0);
    let grooves = {
        let mut list = Vec::new();
        for gx in [cx - 1.5, cx, cx + 1.5] {
            for sy in [cy - 2.5, cy + 2.5] {
                list.push(bx(
                    gx - 0.2,
                    gx + 0.2,
                    if sy < 0.0 { sy - 0.1 } else { sy - 0.3 },
                    if sy < 0.0 { sy + 0.3 } else { sy + 0.1 },
                    PH + 0.6,
                    PH + 3.6,
                ));
            }
        }
        list
    };
    let crate_ = diff(&crate_, &grooves);
    let tb = cfg.pick(0.9, 1.0);
    let cbooks = [0.0, 12.0, -9.0]
        .into_iter()
        .enumerate()
        .map(|(k, yw)| bx(-2.0, 2.0, -1.4, 1.4, 0.0, tb + 0.1).rotate(0.0, 0.0, yw).translate(cx, cy, PH + 3.9 + k as f64 * tb))
        .collect::<Vec<_>>();
    let base = union(
        &[vec![plate, trunk, frame, plaque_, lant, nook_, roots_, crate_], inside, stair_, shrooms, stones, cbooks].concat(),
    );
    let seat = lip_solid(cfg, Z1, CLEAR, R_I, &[[R_O + 0.8, Z1 + 3.04], [R_O + 0.8, Z1 + 6.0], [0.0, Z1 + 6.0]]);
    diff(&base, &[seat])
}

/// Canopy solid profile: plug, 45-degree cone out to the eave, quarter ellipse up to the apex.
fn canopy_prof(plug_r: f64, shift: f64) -> (Vec<[f64; 2]>, f64, f64) {
    let zc = Z2 - 0.2 + (R_EAVE - R_I + CLEAR);
    let mut prof = vec![[0.0, Z2 - 3.0 - shift], [plug_r, Z2 - 3.0 - shift], [plug_r, Z2 - 0.2 - shift], [R_EAVE, zc - shift]];
    let b = Z_CAP - zc;
    for k in 1..17 {
        let t = PI / 2.0 * k as f64 / 16.0;
        prof.push([if k < 16 { R_EAVE * t.cos() } else { 0.0 }, zc - shift + b * t.sin()]);
    }
    (prof, zc, b)
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let trunk = bark_trunk(cfg, C[0], C[1], Z1 - 0.5, Z2 + 3.0, &(|_: f64| R_O), rng, 18, Some([Z1 + 4.5, Z2 + 1.0]));
    let above = rev(
        cfg,
        &[
            [0.0, Z1 - 0.2],
            [R_I - CLEAR, Z1 - 0.2],
            [R_O + 2.0, Z1 - 0.2 + (R_O + 2.0 - R_I + CLEAR)],
            [R_O + 2.0, Z2 + 50.0],
            [0.0, Z2 + 50.0],
        ],
        0.0,
        360.0,
    )
    .translate(C[0], C[1], 0.0);
    let wall = &trunk ^ &above;
    let bore = cyl(C[0], C[1], Z_UF, R_I, Z2 + 1.0 - Z_UF, cfg.seg(96));
    let (prof, _, _) = canopy_prof(R_I, CLEAR);
    let canopy_cut = rev(cfg, &prof, 0.0, 360.0).translate(C[0], C[1], 0.0);
    let door = library_place(&arch_cut(cfg, 13.0, Z_SILL, 30.0), 170.0);
    let wins = [300.0, 60.0].into_iter().map(|a| library_place(&arch_cut(cfg, 9.0, 47.0, 12.0), a)).collect::<Vec<_>>();
    // floorboard grooves (0.3 deep) along X inside the bore
    let gw = cfg.pick(0.4, 0.6);
    let gr = arange(-R_I + 3.0, R_I - 1.5, 3.0)
        .into_iter()
        .map(|y| bx(-R_I, R_I, C[1] + y - gw / 2.0, C[1] + y + gw / 2.0, Z_UF - 0.3, Z_UF + 0.1))
        .collect::<Vec<_>>();
    let gr = &union(&gr) ^ &cyl(C[0], C[1], Z_UF - 1.0, R_I - 0.3, 2.0, cfg.seg(96));
    let wall = diff(&wall, &[vec![bore, canopy_cut, land_cut(cfg, Z2 - 0.5 + 1.0319 * 1.2), door], wins, vec![gr]].concat());
    let plug = cyl(C[0], C[1], Z1 - 3.0, R_I - CLEAR, 3.3, cfg.seg(96));
    let rho = |_: f64| R_O;
    let mut frames = vec![library_place(&arch_frame(cfg, 13.0, Z_SILL, 30.0, Z_SILL + 1.0, false, &rho), 170.0)];
    for a in [300.0, 60.0] {
        frames.push(library_place(&arch_frame(cfg, 9.0, 47.0, 12.0, 46.0, true, &rho), a));
    }
    // door mat just inside the door
    let tm = cfg.pick(0.6, 1.0);
    let mut mat = bx(-3.0, 3.0, -(R_I - 1.0), -(R_I - 5.0), Z_UF - 0.1, Z_UF + tm);
    if !cfg.fdm {
        let mut cuts = arange(-3.0 + 0.75, 3.0, 1.5)
            .into_iter()
            .map(|x| bx(x - 0.15, x + 0.15, -(R_I - 0.9), -(R_I - 5.1), Z_UF + tm - 0.25, Z_UF + tm + 0.1))
            .collect::<Vec<_>>();
        for y in [R_I - 3.0] {
            cuts.push(bx(-3.1, 3.1, -y - 0.15, -y + 0.15, Z_UF + tm - 0.25, Z_UF + tm + 0.1));
        }
        mat = diff(&mat, &cuts);
    }
    let mat = library_place(&mat, 170.0);
    // interior stair: eight small treads hugging the wall, 45-degree undersides
    let mut treads: Vec<Manifold> = Vec::new();
    let mut tops: Vec<[f64; 2]> = Vec::new();
    for k in 0..8 {
        let zt = Z_UF + 3.2 + 3.5 * k as f64;
        let a = 200.0 + 10.0 * k as f64;
        tops.push([a, zt]);
        treads.push(rev(
            cfg,
            &[[R_I - 3.2, zt - 1.4], [R_I + 0.2, zt - 1.4 - 3.4], [R_I + 0.2, zt], [R_I - 3.2, zt]],
            a - 6.0,
            a + 6.0,
        ));
    }
    let g = (1.0 / (R_I - 2.1)).to_degrees();
    let blocked = |z: f64| -> Vec<[f64; 2]> {
        tops.iter()
            .copied()
            .filter(|&[_, zt]| z - 2.2 < zt + 1.0 && z + 5.8 > zt - 5.8)
            .map(|[a, _]| [a - 6.0 - g, a + 6.0 + g])
            .collect::<Vec<_>>()
    };
    let shelves =
        shelving(cfg, [46.0, 54.0, 62.0, 70.0], &[[78.0, 144.0], [196.0, 282.0], [318.0, 402.0]], Z2 - 3.4, rng, Some(&blocked));
    let inside = [shelves, treads].concat().into_iter().map(|p| p.translate(C[0], C[1], 0.0)).collect::<Vec<_>>();
    let nooks = vec![nook(cfg, 300.0, 47.0, "plain"), nook(cfg, 60.0, 47.0, "open")];
    union(&[vec![wall, plug, mat], frames, inside, nooks].concat())
}

fn crown(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (prof, zc, b) = canopy_prof(R_I - CLEAR, 0.0);
    let canopy = rev(cfg, &prof, 0.0, 360.0).translate(C[0], C[1], 0.0);
    let plug = cyl(C[0], C[1], Z2 - 3.0, R_I - CLEAR, 3.1, cfg.seg(96));
    let mut parts = vec![canopy, plug];
    // leaf shingles: rows of leaves on the ellipse, tips pointing down-slope
    for j in 0..6 {
        let t = 0.4 + 0.16 * j as f64;
        let (rr, zz) = (R_EAVE * t.cos(), zc + b * t.sin());
        let phi = (b * t.cos()).atan2(R_EAVE * t.sin()).to_degrees();
        let nn = (b * t.cos()).hypot(R_EAVE * t.sin());
        let (nr, nz) = (b * t.cos() / nn, R_EAVE * t.sin() / nn);
        let (pr, pz) = (rr - 0.4 * nr, zz - 0.4 * nz);
        let n = (2.0 * PI * rr / 5.5).round_ties_even().max(6.0);
        for i in 0..n as i64 {
            let az = 360.0 * (i as f64 + (if j % 2 != 0 { 0.5 } else { 0.0 })) / n;
            let p = [C[0] + pr * az.to_radians().cos(), C[1] + pr * az.to_radians().sin(), pz];
            parts.push(leaf(cfg, V3(p), az, -phi + 8.0, rng.uniform(3.0, 3.6)));
        }
    }
    // top: knot and a curled sprout
    parts.push(sphere(3.0, cfg.seg(24)).translate(C[0], C[1], Z_CAP - 1.0));
    let sp = vec![
        v(C[0], C[1], Z_CAP + 0.5),
        v(C[0] + 0.6, C[1] + 0.2, Z_CAP + 3.5),
        v(C[0] + 2.0, C[1] + 0.6, Z_CAP + 5.5),
        v(C[0] + 3.6, C[1] + 0.4, Z_CAP + 6.5),
    ];
    parts.push(chain(&sp, &[cfg.r_haft(0.7)], cfg.seg(12)));
    parts.push(leaf_spray(cfg, sp[sp.len() - 1], 30.0, rng, 6, 1.9));
    // two leafy branch stubs, a lantern from the 30-degree one
    for a in [30.0_f64, 210.0] {
        let (ca, sa) = (a.to_radians().cos(), a.to_radians().sin());
        let p0 = [C[0] + 16.5 * ca, C[1] + 16.5 * sa, zc + 13.2];
        let p1 = [p0[0] + 6.55 * ca, p0[1] + 6.55 * sa, p0[2] + 4.59];
        parts.push(chain(&[V3(p0), V3(p1)], &[1.6, 1.0], cfg.seg(16)));
        parts.push(leaf_spray(cfg, v(p1[0], p1[1], p1[2] + 0.5), a, rng, 5, 1.9));
        if a == 30.0 {
            let f = 0.85;
            let ph = (0..3).map(|i| p0[i as usize] + f * (p1[i as usize] - p0[i as usize])).collect::<Vec<_>>();
            parts.push(lantern(cfg, [ph[0], ph[1]], [-sa, ca], ph[2], 3.5));
        }
    }
    union(&parts)
}
