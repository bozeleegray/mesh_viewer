//! Royal Capital (#209): Grand Inn (`capital_grand_inn`, #229).
//!
//! A high-class coaching inn, 3x2 squares (76.2 x 50.8 mm), three prints:
//!
//!     ground - flagstone plate and the dressed-ashlar ground story (quoins), 64 x 35.6 mm, 38 mm to
//!              the wall top. A columned porch over the arched double door carries the balcony: two
//!              free-standing columns and two wall pilasters under a slab with a 45-degree cove, a
//!              turned-baluster balustrade with newel posts and ball finials, and two entrance steps.
//!              Large mullioned windows either side of the door; a carved signboard (a tankard in
//!              relief inside a molded border, both faces) on a scrolled iron bracket at the right
//!              corner. Inside, the common room: flagstones, a fireplace on the left wall, two long
//!              tables with benches and tankards, a bar counter with a foot rail and three casks on
//!              cradles behind it, and a straight stair along the back wall climbing to the upper floor.
//!     upper  - the removable upper floor: ashlar story on a floor slab with a locating lip, a French
//!              door onto the balcony under a carved crest board, mullioned windows, a molded string
//!              course and cornice. Inside, floorboards, a stairwell with a railing over the stair head,
//!              a partition between two guest rooms, a bed and chest in each, a writing table and stool.
//!     roof   - removable 45-degree slate gable roof with stone gables, three gabled dormers on the
//!              street slope and a chimney over the fireplace.
//!
//! Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::capital::{ashlar_face, bed, chest, cornice, cove, crest, dormer, plate, stool, table, ZG};
use crate::kits::mountain::face_xf;
use crate::kits::village::{
    arange, bounds, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, face_ops, hull, make_room, minmax, prism, prism_on, rod, sphere,
    union, Opening, FLOOR, T,
};
use crate::kits::village_arch::column;
use crate::kits::village_masonry::masonry_walls;
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HX: f64 = 38.1;
const HY: f64 = 25.4;
const XI0: f64 = -29.6;
const XI1: f64 = 29.6;
const YI0: f64 = -10.2;
const YI1: f64 = 20.6;
const X0: f64 = -32.0;
const X1: f64 = 32.0;
const YF: f64 = -12.6;
const YB: f64 = 23.0;
/// ground and upper story tops
const TZ1: f64 = 38.0;
const W: f64 = 64.0;
const DP: f64 = 35.6;
/// porch half width
const PX: f64 = 11.0;
/// porch / balcony front
const YP: f64 = -22.4;
/// ground and upper story tops
const TZ2: f64 = 66.0;
const YC: f64 = 5.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(229);
    let mut pieces = vec![("ground", ground(cfg, &mut rng)), ("upper", upper(cfg, &mut rng)), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "ground", "upper", 60.0, 80.0);
    make_room(&mut pieces, "upper", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn ground_ops() -> Vec<(&'static str, Vec<Opening>)> {
    vec![
        (
            "front",
            vec![
                Opening { kind: "arch_door", u: 0.0, z0: 2.0, w: 11.0, h: 31.0, shutters: true, leaf: "both", carve: false },
                Opening { kind: "window", u: -21.0, z0: 12.0, w: 9.0, h: 16.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 21.0, z0: 12.0, w: 9.0, h: 16.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -18.0, z0: 16.0, w: 6.0, h: 11.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "door", u: 20.0, z0: 2.0, w: 9.0, h: 30.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        ("left", vec![Opening { kind: "window", u: -6.0, z0: 16.0, w: 6.0, h: 11.0, shutters: true, leaf: "", carve: false }]),
        ("right", vec![Opening { kind: "window", u: -8.0, z0: 16.0, w: 6.0, h: 11.0, shutters: true, leaf: "", carve: false }]),
    ]
}

fn clear(o: &Opening) -> Manifold {
    let (u, z0, w, h) = (o.u, o.z0, o.w, o.h);
    bx(u - w / 2.0 - 2.6, u + w / 2.0 + 2.6, -2.0, 1.0, z0 - 1.4, z0 + h + 2.6)
}

/// Drop every whole stone touching a clear zone (keeps the FDM minimum; see capital_houses.drop).
fn drop(tex: &Manifold, clears: &[Manifold]) -> Manifold {
    let bbs = clears.iter().map(|c| bounds(c)).collect::<Vec<_>>();
    let mut keep: Vec<Manifold> = Vec::new();
    for p in tex.decompose() {
        let a = bounds(&p);
        if !bbs.iter().copied().any(|b| a[0] < b[3] && a[3] > b[0] && a[2] < b[5] && a[5] > b[2]) {
            keep.push(p);
        }
    }
    union(&keep)
}

fn ground_shell(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = &bx(X0, X1, YF, YB, ZG - 0.4, TZ1) - &bx(XI0, XI1, YI0, YI1, ZG, TZ1 + 1.0);
    let (mut texs, mut cuts, mut dress) = (Vec::new(), Vec::new(), Vec::new());
    for (i, f) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = if matches!(f, "front" | "back") { W } else { DP };
        let ops = face_ops(&ground_ops(), f).to_vec();
        let t = ashlar_face(cfg, l, ZG, TZ1 - 0.2, rng, (i % 2) as i64, true);
        let mut clears = ops.iter().map(|o| clear(o)).collect::<Vec<_>>();
        // pilasters behind the porch columns
        if f == "front" {
            for s in [-1.0, 1.0] {
                clears.push(bx(s * PX - 2.4, s * PX + 2.4, -2.0, 1.0, ZG - 1.0, TZ1 + 1.0));
            }
        }
        texs.push(face_xf(&drop(&t, &clears), f, X0, X1, YF, YB));
        for o in &ops {
            cuts.push(face_xf(&opening_cut(cfg, o, T), f, X0, X1, YF, YB));
            dress.push(face_xf(&opening_dress(cfg, o, "stone", T), f, X0, X1, YF, YB));
        }
    }
    union(&[vec![diff(&union(&[vec![s], texs].concat()), &cuts)], dress].concat())
}

/// Two columns and two wall pilasters carrying the balcony slab over the entrance; the slab has a
/// 45-degree cove on its front and sides, a balustrade of turned balusters between newel posts with
/// ball finials, and two entrance steps under it.
fn porch(cfg: &Cfg) -> Manifold {
    // slab underside
    let zs = TZ1 - 1.6;
    let mut parts: Vec<Manifold> = Vec::new();
    // steps
    parts.push(bx(-PX + 1.0, PX - 1.0, YP + 0.6, YF + 0.01, ZG - 0.4, ZG + 1.0));
    parts.push(bx(-PX + 2.4, PX - 2.4, YP + 3.2, YF + 0.01, ZG - 0.4, ZG + 2.0));
    // columns and pilasters (#599: the columns stop under an architrave beam)
    // architrave / soffit beam underside
    let za = zs - 1.8;
    for s in [-1.0, 1.0] {
        parts.push(column(cfg, s * (PX - 2.0), YP + 2.2, ZG + 0.99, za + 0.01, 1.3, 0.6));
        parts.push(bx(s * PX - 2.0, s * PX + 2.0, YF - 1.2, YF + 0.01, ZG - 0.4, zs + 0.01));
        parts.push(bx(s * PX - 2.4, s * PX + 2.4, YF - 1.6, YF + 0.01, ZG - 0.4, ZG + 1.4));
    }
    // slab with a 45-degree cove under its front and side edges
    let slab = bx(-PX, PX, YP, YF + 0.01, zs, TZ1);
    let cv = 1.4;
    let under =
        hull(&[bx(-PX, PX, YP, YF + 0.01, zs - 0.01, zs), bx(-PX + cv, PX - cv, YP + cv, YF + 0.01, zs - cv, zs - cv + 0.01)]);
    parts.extend([slab, under]);
    // coffered soffit (#599: the slab was flat underneath, a 22 x 10 mm bridge): an architrave over the
    // columns, beams front to back on the column lines and the center line and one cross beam, all
    // 1.8 mm deep, so the largest flat ceiling left is a 4.4 x 3.4 mm coffer; 45-degree haunches carry
    // the architrave off each column's inner face
    parts.push(bx(-PX + 0.6, PX - 0.6, YP + 1.0, YP + 3.4, za, zs + 0.01));
    let bw = cfg.pick(1.0, 1.2);
    let (yb0, yb1) = (YP + 3.39, YF + 0.01);
    for x in [-(PX - 2.0), -(PX - 2.0) / 3.0, (PX - 2.0) / 3.0, PX - 2.0] {
        parts.push(bx(x - bw / 2.0, x + bw / 2.0, yb0, yb1, za, zs + 0.01));
    }
    parts.push(bx(-PX + 0.6, PX - 0.6, (yb0 + yb1) / 2.0 - bw / 2.0, (yb0 + yb1) / 2.0 + bw / 2.0, za, zs + 0.01));
    for s in [-1.0, 1.0] {
        let xc = s * (PX - 2.0);
        let tri = vec![[xc - s * 1.2, za - 2.6], [xc - s * 1.2, za + 0.01], [xc - s * 3.8, za + 0.01]];
        parts.push(prism_on(
            &(if s < 0.0 { tri.clone() } else { tri.iter().rev().cloned().collect::<Vec<_>>() }),
            -(YP + 3.0),
            -(YP + 1.4),
            M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
            V3::splat(0.0),
        ));
    }
    // balustrade: front run and two side runs back to the wall
    let (zr0, zr1) = (TZ1 - 0.01, TZ1 + 6.0);
    let rail = cfg.pick(1.0, 1.2);
    let br = cfg.pick(0.5, 0.6);
    let yb = YP + 1.0;
    let runs = vec![[-PX + 1.0, PX - 1.0, yb, yb], [-PX + 1.0, -PX + 1.0, yb, YF - 0.4], [PX - 1.0, PX - 1.0, yb, YF - 0.4]];
    for [xa, xb, ya, yb2] in runs.iter().copied() {
        let l = (xb - xa).abs().max((yb2 - ya).abs());
        let n = ((l / 1.9) as i64).max(2);
        for k in 1..n {
            let f = k as f64 / n as f64;
            let (x, y) = (xa + (xb - xa) * f, ya + (yb2 - ya) * f);
            parts.push(cyl(x, y, zr0, br, zr1 - zr0 - rail + 0.02, cfg.seg(16)));
            parts.push(sphere(br + 0.3, cfg.seg(16)).translate(x, y, zr0 + 2.2));
        }
        parts.push(bx(xa.min(xb) - 0.7, xa.max(xb) + 0.7, ya.min(yb2) - 0.7, ya.max(yb2) + 0.7, zr1 - rail, zr1));
        parts.push(bx(xa.min(xb) - 0.6, xa.max(xb) + 0.6, ya.min(yb2) - 0.6, ya.max(yb2) + 0.6, zr0, zr0 + 0.8));
    }
    // newel posts with ball finials
    for x in [-PX + 1.0, PX - 1.0] {
        parts.push(bx(x - 1.1, x + 1.1, yb - 1.1, yb + 1.1, zr0, zr1 + 1.0));
        parts.push(sphere(1.2, cfg.seg(24)).translate(x, yb, zr1 + 2.0));
    }
    union(&parts)
}

/// Bar counter in the front-right corner with a top overhanging on a 45-degree cove, a raised
/// panel front and a foot rail; three casks on cradles behind it along the right wall.
fn counter(cfg: &Cfg) -> Manifold {
    // #599: along the front (was mid-room)
    let (x0, x1, y0, y1) = (12.0, XI1 + 0.01, YI0 + 4.6, YI0 + 7.6);
    let zt = ZG + 9.0;
    let mut parts = vec![bx(x0, x1, y0, y1, ZG - 0.01, zt - 1.0), bx(x0 - 0.8, x1, y0 - 0.8, y1 + 0.4, zt - 1.0, zt)];
    parts.push(hull(&[bx(x0, x1, y0, y1, zt - 1.8, zt - 1.79), bx(x0 - 0.8, x1, y0 - 0.8, y1, zt - 1.01, zt - 1.0)]));
    // raised panels on the room side
    for x in arange(x0 + 1.0, x1 - 2.5, 4.0) {
        parts.push(bx(x, x + 3.0, y1 - 0.01, y1 + 0.4, ZG + 1.6, zt - 2.8));
    }
    // foot rail
    parts.push(bx(x0 - 0.01, x1, y1 + 0.6, y1 + 1.6, ZG + 1.0, ZG + 2.0));
    parts.push(bx(x0 + 0.4, x0 + 1.4, y1 - 0.01, y1 + 1.6, ZG - 0.01, ZG + 2.0));
    // tankards on the bar
    for x in [15.0, 19.0, 23.5] {
        parts.push(cyl(x, y0 + 1.4, zt - 0.01, 0.9, 1.8, cfg.seg(16)));
    }
    // casks on cradles against the right wall behind the bar, axis along x
    for yc in [YI0 + 11.0, YI0 + 15.8] {
        let r = 2.4;
        let (xc0, xc1) = (XI1 - 7.0, XI1 - 0.6);
        let zc = ZG + 1.4 + r;
        let cask = &cyl_x(yc, zc, r, xc0, xc1, cfg.seg(32))
            + &cyl_x(yc, zc, r + 0.3, (xc0 + xc1) / 2.0 - 0.6, (xc0 + xc1) / 2.0 + 0.6, cfg.seg(32));
        let hoops = [xc0 + 0.8, xc1 - 1.6]
            .into_iter()
            .map(|x| cyl_x(yc, zc, r + 0.25, x, x + cfg.pick(0.6, 1.0), cfg.seg(32)))
            .collect::<Vec<_>>();
        let tap = cyl_x(yc, zc - 1.0, 0.5, xc0 - 1.2, xc0 + 0.1, cfg.seg(12));
        let cradle = [xc0 + 0.6, xc1 - 1.8]
            .into_iter()
            .map(|x| {
                prism(
                    &[[yc - r - 0.4, ZG - 0.01], [yc + r + 0.4, ZG - 0.01], [yc + 1.2, zc - 1.2], [yc - 1.2, zc - 1.2]],
                    x,
                    x + 1.2,
                )
            })
            .collect::<Vec<_>>();
        parts.extend([cask, tap]);
        parts.extend(hoops);
        parts.extend(cradle);
    }
    // a third cask standing on end in the back corner of the bar
    // behind the bar
    parts.push(cyl(XI1 - 3.2, YI0 + 2.4, ZG - 0.01, 2.0, 5.0, cfg.seg(32)));
    parts.push(cyl(XI1 - 3.2, YI0 + 2.4, ZG + 3.6, 2.25, cfg.pick(0.6, 1.0), cfg.seg(32)));
    union(&parts)
}

/// Straight stair along the back wall rising toward +x into the stairwell of the upper floor:
/// solid stepped stone under the treads (no overhangs) and a newel post at the foot.
fn stair(cfg: &Cfg) -> Manifold {
    let (y0, y1) = (YI1 - 6.0, YI1 + 0.01);
    let (xs, xe) = (-6.0, XI1 + 0.01);
    let n = 12;
    let rise = (TZ1 - ZG) / n as f64;
    let run = (xe - xs) / n as f64;
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let xa = xs + k as f64 * run;
        parts.push(bx(xa, xe, y0, y1, ZG - 0.01, ZG + (k as f64 + 1.0) * rise));
    }
    parts.push(bx(xs - 1.2, xs + 0.2, y0 - 0.2, y0 + 1.2, ZG - 0.01, ZG + rise + 7.0));
    parts.push(sphere(1.0, cfg.seg(16)).translate(xs - 0.5, y0 + 0.5, ZG + rise + 7.6));
    // handrail on the open side of the stair, from the newel to the top
    let hr = cfg.pick(0.55, 0.6);
    parts.push(rod(v(xs - 0.5, y0 + 0.5, ZG + rise + 7.0), v(xe - 4.0, y0 + 0.5, TZ1 - 0.6), hr, cfg.seg(12)));
    for k in (2..n - 1).step_by(3) {
        let x = xs + (k as f64 + 0.5) * run;
        parts.push(cyl(x, y0 + 0.5, ZG + (k as f64 + 1.0) * rise - 0.01, hr, 6.6, cfg.seg(12)));
    }
    union(&parts)
}

/// Fireplace on the left wall: a stone breast with an arched firebox, logs, a mantel on two
/// 45-degree corbels and a hearth stone.
fn fireplace(cfg: &Cfg) -> Manifold {
    // #599: back half of the left wall (was -2 to 8)
    let (y0, y1) = (4.0, 14.0);
    let (xa, xb) = (XI0 - 0.01, XI0 + 3.0);
    let zf = ZG;
    let body = bx(xa, xb, y0, y1, zf - 0.01, zf + 16.0);
    let fire = &bx(xa + 1.0, xb + 1.0, y0 + 2.0, y1 - 2.0, zf + 0.6, zf + 5.4)
        + &cylinder(xb - xa, 3.0, 3.0, cfg.seg(32)).rotate(0.0, 90.0, 0.0).translate(xa + 1.0, (y0 + y1) / 2.0, zf + 5.4);
    let body = diff(&body, &[fire]);
    let mantel = hull(&[
        bx(xb - 0.01, xb + 1.6, y0 - 0.8, y1 + 0.8, zf + 10.4, zf + 11.4),
        bx(xb - 0.01, xb, y0 - 0.8, y1 + 0.8, zf + 8.8, zf + 8.81),
    ]);
    let stone = bx(xb - 0.01, xb + 3.0, y0 + 0.6, y1 - 0.6, zf - 0.01, zf + 0.8);
    let logs = (0..2)
        .map(|i| cyl_y(xa + 2.2 + 1.1 * i as f64, zf + 1.4, 0.8, (y0 + y1) / 2.0 - 2.0, (y0 + y1) / 2.0 + 2.0, cfg.seg(16)))
        .collect::<Vec<_>>();
    union(&[vec![body, mantel, stone], logs].concat())
}

fn tables(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    // #599: further back, clear of the front wall
    for [x, y] in [[-14.0, 2.0], [3.0, 7.0]] {
        let (w, d) = (14.0, 4.0);
        parts.push(table(cfg, x, y, ZG, w, d, 6.6));
        for s in [-1.0, 1.0] {
            parts.push(bx(x - w / 2.0 + 0.6, x + w / 2.0 - 0.6, y + s * 3.6 - 0.9, y + s * 3.6 + 0.9, ZG - 0.01, ZG + 3.8));
        }
        for dx in [-4.0, 0.5, 4.0] {
            parts.push(cyl(x + dx, y + (if dx > 0.0 { 0.8 } else { -0.8 }), ZG + 6.59, 0.8, 1.6, cfg.seg(16)));
        }
    }
    // luggage by the door
    parts.push(chest(cfg, -4.0, 2.0, YI0 + 0.4, YI0 + 3.6, ZG, 3.4));
    union(&parts)
}

/// Bracket arm off a wall (face-local, reaching 7.2 mm out) with a sign board hung perpendicular
/// to the wall; `emblem(xa, xb, yc, zc)` returns the relief for one board face between xa and xb.
fn hanging_sign(cfg: &Cfg, u_: f64, z: f64, emblem: &dyn Fn(f64, f64, f64, f64) -> Manifold) -> Manifold {
    let rh = cfg.r_haft(0.5);
    let arm = bx(u_ - 0.6, u_ + 0.6, -7.2, 0.3, z - 0.6, z + 0.6);
    let brace = rod(v(u_, -0.2, z - 4.5), v(u_, -4.5, z - 0.3), rh, cfg.seg(24));
    let plate = bx(u_ - 1.6, u_ + 1.6, -0.6, 0.3, z - 5.5, z + 1.2);
    let hooks = [-6.2, -2.4].into_iter().map(|y| rod(v(u_, y, z - 0.5), v(u_, y, z - 2.4), rh, cfg.seg(24))).collect::<Vec<_>>();
    let board = bx(u_ - 0.6, u_ + 0.6, -6.9, -1.6, z - 8.6, z - 2.2);
    let rim =
        diff(&bx(u_ - 0.9, u_ + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), &[bx(u_ - 2.0, u_ + 2.0, -6.3, -2.2, z - 8.0, z - 2.8)]);
    let mut rel: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(u_ + s * 0.6, u_ + s * 1.0);
        rel.push(emblem(xa, xb, -4.25, z - 5.4));
    }
    union(&[vec![arm, brace, plate, board, rim], hooks, rel].concat())
}

/// Tankard emblem in relief on a sign face (plane YZ, relief between xa and xb): body with
/// hoops, a domed lid with a thumb-piece, a handle loop and a foam head.
fn tankard(cfg: &Cfg, xa: f64, xb: f64, yc: f64, zc: f64) -> Manifold {
    let mf = cfg.pick(0.7, 1.0);
    let body = bx(xa, xb, yc - 1.2, yc + 1.2, zc - 2.0, zc + 1.2);
    let hoops = [zc - 1.6, zc + 0.4]
        .into_iter()
        .map(|z| {
            bx(if xa < 0.0 { xa - 0.15 } else { xa }, if xa < 0.0 { xb + 0.15 } else { xb }, yc - 1.4, yc + 1.4, z, z + mf * 0.6)
        })
        .collect::<Vec<_>>();
    let lid = bx(xa, xb, yc - 1.5, yc + 1.5, zc + 1.2, zc + 1.2 + mf);
    let handle = &(&cyl_x(yc + 1.2, zc - 0.4, 1.2 + mf / 2.0, xa, xb, cfg.seg(24))
        - &cyl_x(yc + 1.2, zc - 0.4, 1.2 - mf / 2.0, xa - 1.0, xb + 1.0, cfg.seg(24)))
        ^ &bx(xa - 1.0, xb + 1.0, yc + 1.2, yc + 3.0, zc - 3.0, zc + 2.0);
    let foam =
        &cyl_x(yc - 0.4, zc + 1.2 + mf, 0.9, xa, xb, cfg.seg(16)) + &cyl_x(yc + 0.7, zc + 1.2 + mf, 0.7, xa, xb, cfg.seg(16));
    union(&[vec![body, lid, handle, foam], hoops].concat())
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate_ = plate(cfg, HX, HY, rng, 4.6);
    // keeps the interior flush with the plate
    let floor = bx(XI0, XI1, YI0, YI1, ZG - 0.4, ZG);
    let mut parts =
        vec![plate_, ground_shell(cfg, rng), floor, porch(cfg), counter(cfg), stair(cfg), fireplace(cfg), tables(cfg)];
    // carved signboard on a scrolled bracket at the right corner of the front
    // #599: 1.5x larger (the tankard read small; the board rim then measures 0.9 mm) and moved 1.5 mm toward the corner
    let (us, zsg, k) = (W / 2.0 - 3.0, TZ1 - 3.0, 1.5);
    let sign = hanging_sign(cfg, us, zsg, &(|xa, xb, yc, zc| tankard(cfg, xa, xb, yc, zc)));
    let scroll =
        &cyl_x(0.0, 0.0, 1.6, -0.6, 0.6, cfg.seg(24)) - &cyl_x(0.0, 0.0, 1.6 - cfg.pick(0.6, 0.9), -1.0, 1.0, cfg.seg(24));
    let sign = union(&[sign, scroll.translate(us, -5.0, zsg + 2.0)]);
    let sign = sign.translate(-us, 0.0, -zsg).scale(k, k, k).translate(us, 0.3 * (k - 1.0), zsg);
    parts.push(face_xf(&sign, "front", X0, X1, YF, YB));
    union(&parts)
}

/// Wardrobe standing on a plinth with a cornice; two doors with knobs on the face that looks along
/// `front` ('+x' or '-x'); door panel grooves resin only.
fn wardrobe(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64, front: &str) -> Manifold {
    let body = bx(x0, x1, y0, y1, z - 0.4, z + h);
    // FDM: cornice and plinth flush (a 0.3 mm ledge is a feather edge)
    let o = cfg.pick(0.3, 0.0);
    let top = bx(x0 - o, x1 + o, y0 - o, y1 + o, z + h - 0.01, z + h + 1.0);
    let plinth = bx(x0 - o, x1 + o, y0 - o, y1 + o, z - 0.4, z + 0.9);
    let [xf, sgn] = if front == "+x" { [x1, 1.0] } else { [x0, -1.0] };
    let knobs = [-0.7, 0.7]
        .into_iter()
        .map(|dy| sphere(0.45, cfg.seg(12)).translate(xf + sgn * 0.2, (y0 + y1) / 2.0 + dy, z + h * 0.5))
        .collect::<Vec<_>>();
    let mut cuts: Vec<Manifold> = Vec::new();
    if !cfg.fdm {
        let ym = (y0 + y1) / 2.0;
        for [ya, yb] in [[y0 + 0.8, ym - 0.4], [ym + 0.4, y1 - 0.8]] {
            cuts.push(
                &bx(xf - 0.25, xf + 0.25, ya, yb, z + 1.8, z + h - 1.2)
                    - &bx(xf - 1.0, xf + 1.0, ya + 0.3, yb - 0.3, z + 2.1, z + h - 1.5),
            );
        }
    }
    union(&[vec![diff(&body, &cuts), top, plinth], knobs].concat())
}

/// Rug sunk below the floorboard grooves, with a border groove on resin.
fn rug(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let rt = cfg.pick(0.5, 1.1);
    let rug = bx(x0, x1, y0, y1, z - 0.9, z + rt);
    if cfg.fdm {
        return rug.clone();
    }
    diff(
        &rug,
        &[&bx(x0 + 0.8, x1 - 0.8, y0 + 0.8, y1 - 0.8, z + rt - 0.25, z + 1.0)
            - &bx(x0 + 1.4, x1 - 1.4, y0 + 1.4, y1 - 1.4, z, z + 2.0)],
    )
}

/// Washstand: a top on four legs with a shelf, a basin and a jug on the top.
fn washstand(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let lg = cfg.pick(0.9, 1.2);
    let tt = cfg.pick(0.9, 1.1);
    let mut parts =
        vec![bx(x0, x1, y0, y1, z + h - tt, z + h), bx(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z + 1.4, z + 1.4 + tt)];
    for x in [x0 + lg / 2.0, x1 - lg / 2.0] {
        for y in [y0 + lg / 2.0, y1 - lg / 2.0] {
            parts.push(bx(x - lg / 2.0, x + lg / 2.0, y - lg / 2.0, y + lg / 2.0, z - 0.4, z + h - tt + 0.01));
        }
    }
    let (cx, cy) = ((x0 + x1) / 2.0 - 0.6, (y0 + y1) / 2.0);
    // the basin stays on the top
    let rb = ((x1 - x0) / 2.0 - 0.8).min(1.9);
    let mut basin = cone(cx, cy, z + h - 0.05, rb - 0.4, rb, 1.1, cfg.seg(32));
    // FDM: a solid basin (its 0.6 mm wall is under two lines)
    if !cfg.fdm {
        basin = diff(&basin, &[cone(cx, cy, z + h + 0.5, (rb - 1.0).max(0.3), rb - 0.6, 1.0, cfg.seg(32))]);
    }
    let jug = union(&[
        cone(x1 - 0.9, cy, z + h - 0.05, 0.6, 0.75, 1.6, cfg.seg(20)),
        cone(x1 - 0.9, cy, z + h + 1.5, 0.75, 0.55, 0.6, cfg.seg(20)),
    ]);
    union(&[parts, vec![basin, jug]].concat())
}

/// Upholstered armchair: a seat block on short legs, a back on the `back` side ('+y', '-y', '+x'
/// or '-x') and two arms.
fn armchair(cfg: &Cfg, x: f64, y: f64, z: f64, back: &str) -> Manifold {
    let s = 2.2;
    let lg = cfg.pick(0.9, 1.1);
    let mut parts = vec![bx(x - s, x + s, y - s, y + s, z + 1.6, z + 3.6)];
    for dx in [-s + 0.6, s - 0.6] {
        for dy in [-s + 0.6, s - 0.6] {
            parts.push(bx(x + dx - lg / 2.0, x + dx + lg / 2.0, y + dy - lg / 2.0, y + dy + lg / 2.0, z - 0.4, z + 1.61));
        }
    }
    let bt = cfg.pick(1.0, 1.2);
    if matches!(back, "+y" | "-y") {
        let yb = if back == "+y" { y + s - bt } else { y - s };
        parts.push(hull(&[
            bx(x - s, x + s, yb, yb + bt, z + 3.59, z + 7.0),
            bx(x - s + 0.6, x + s - 0.6, yb, yb + bt, z + 8.0, z + 8.01),
        ]));
        for xa in [x - s, x + s - bt] {
            parts.push(bx(xa, xa + bt, y - s, y + s, z + 3.59, z + 5.2));
        }
    } else {
        let xb = if back == "+x" { x + s - bt } else { x - s };
        parts.push(hull(&[
            bx(xb, xb + bt, y - s, y + s, z + 3.59, z + 7.0),
            bx(xb, xb + bt, y - s + 0.6, y + s - 0.6, z + 8.0, z + 8.01),
        ]));
        for ya in [y - s, y + s - bt] {
            parts.push(bx(x - s, x + s, ya, ya + bt, z + 3.59, z + 5.2));
        }
    }
    union(&parts)
}

/// Pedestal side table with a candlestick.
fn round_table(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    union(&[
        cyl(x, y, z + h - 0.9, r, 0.9, cfg.seg(32)),
        cyl(x, y, z - 0.4, cfg.pick(0.7, 0.9), h - 0.4, cfg.seg(16)),
        cyl(x, y, z - 0.4, 1.6, 0.9, cfg.seg(24)),
        cyl(x, y, z + h - 0.05, 0.7, 0.5, cfg.seg(16)),
        cyl(x, y, z + h + 0.4, cfg.pick(0.35, 0.55), 1.8, cfg.seg(12)),
    ])
}

/// Plain bench: a seat plank on two slab ends.
fn bench(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let st = cfg.pick(0.9, 1.1);
    let et = cfg.pick(0.9, 1.2);
    union(
        &[
            vec![bx(x0, x1, y0, y1, z + h - st, z + h)],
            [x0 + 0.8, x1 - 0.8 - et]
                .into_iter()
                .map(|x| bx(x, x + et, y0 + 0.3, y1 - 0.3, z - 0.4, z + h - st + 0.01))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Floor candle stand: a domed foot, a shaft, a drip pan and a candle.
fn candle_stand(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    union(&[
        cone(x, y, z - 0.4, 1.4, 0.8, 1.0, cfg.seg(24)),
        cyl(x, y, z - 0.4, cfg.pick(0.45, 0.6), h + 0.4, cfg.seg(12)),
        cyl(x, y, z + h - 0.05, 1.1, 0.5, cfg.seg(20)),
        cyl(x, y, z + h + 0.4, cfg.pick(0.4, 0.55), 1.8, cfg.seg(12)),
    ])
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = TZ2 - TZ1;
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: 0.0, z0: FLOOR, w: 8.0, h: 19.0, ..Opening::default() },
                Opening { kind: "window", u: -21.0, z0: 8.0, w: 6.0, h: 12.0, ..Opening::default() },
                Opening { kind: "window", u: 21.0, z0: 8.0, w: 6.0, h: 12.0, ..Opening::default() },
            ],
        ),
        (
            "back",
            [-18.0, 2.0]
                .into_iter()
                .map(|u_| Opening { kind: "window", u: u_, z0: 8.0, w: 6.0, h: 12.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 8.0, w: 6.0, h: 12.0, ..Opening::default() }]),
        ("right", vec![Opening { kind: "window", u: -6.0, z0: 8.0, w: 6.0, h: 12.0, ..Opening::default() }]),
    ];
    let w = masonry_walls(cfg, W, DP, h, &faces, rng, T, FLOOR, 0.0).translate(0.0, YC, TZ1);
    let zf = TZ1 + FLOOR;
    // stairwell over the stair head
    let well = bx(XI1 - 11.0, XI1 - 0.01, YI1 - 6.3, YI1 - 0.01, TZ1 - 1.0, zf + 0.01);
    let w = diff(&w, &[floorboards(W, DP, FLOOR, T, 3.0).translate(0.0, YC, TZ1), well]);
    let lip = lip_frame(W, DP, TZ1 + 0.01, 3.01, T, 1.6, 0.0).translate(0.0, YC, 0.0);
    let lip = diff(&lip, &[bx(XI1 - 11.5, XI1 + 1.0, YI1 - 7.0, YI1 + 1.0, TZ1 - 5.0, TZ1 + 1.0)]);
    let mut parts = vec![w, lip];
    // railing round the open side of the stairwell
    let pr = cfg.pick(0.6, 0.7);
    let yr = YI1 - 6.8;
    for x in linspace(XI1 - 11.0, XI1 - 1.0, 5) {
        parts.push(bx(x - pr, x + pr, yr - pr, yr + pr, zf - 0.01, zf + 6.0));
    }
    parts.push(bx(XI1 - 11.6, XI1, yr - 0.7, yr + 0.7, zf + 5.0, zf + 6.2));
    parts.push(bx(XI1 - 11.6 - pr, XI1 - 11.6 + 2.0 * pr, yr, YI1, zf - 0.01, zf + 6.2));
    // string course and cornice on all four faces
    for (f, l) in [("front", W), ("back", W), ("left", DP), ("right", DP)] {
        parts.push(face_xf(&cornice(-l / 2.0, l / 2.0, TZ2, 1.2, 1.4), f, X0, X1, YF, YB));
        let sc = &bx(-l / 2.0, l / 2.0, -0.8, 0.3, TZ1 + 1.6, TZ1 + 2.8) + &cove(-l / 2.0, l / 2.0, TZ1 + 1.6, 0.8);
        parts.push(face_xf(&sc, f, X0, X1, YF, YB));
    }
    // #599: architraves with pediments over the upper windows, and a carved rosette frieze under the cornice
    let af = cfg.pick(0.9, 1.2);
    for &(f, ref ops) in &faces {
        for o in ops {
            if o.kind != "window" {
                continue;
            }
            let (u_, z0, ww, hh) = (o.u, TZ1 + o.z0, o.w, o.h);
            let arch = &bx(u_ - ww / 2.0 - af, u_ + ww / 2.0 + af, -0.6, 0.3, z0 - 0.2, z0 + hh + af)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -1.0, 1.0, z0 - 1.0, z0 + hh);
            let ledge =
                bx(u_ - ww / 2.0 - af - 0.6, u_ + ww / 2.0 + af + 0.6, -1.1, 0.3, z0 + hh + af - 0.01, z0 + hh + af + 0.8);
            let ped = prism_on(
                &[
                    [u_ - ww / 2.0 - af - 0.4, z0 + hh + af + 0.79],
                    [u_ + ww / 2.0 + af + 0.4, z0 + hh + af + 0.79],
                    [u_, z0 + hh + af + 2.6],
                ],
                -0.9,
                0.3,
                M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
                V3::splat(0.0),
            );
            parts.push(face_xf(&union(&[arch, ledge, ped]), f, X0, X1, YF, YB));
        }
    }
    let (zf0, zf1) = (TZ2 - 3.2, TZ2 - 1.39);
    for (f, l) in [("front", W), ("back", W), ("left", DP), ("right", DP)] {
        let mut band = bx(-l / 2.0 + 1.0, l / 2.0 - 1.0, -0.5, 0.3, zf0, zf1);
        let mut ros: Vec<Manifold> = Vec::new();
        for u_ in arange(-l / 2.0 + 3.0, l / 2.0 - 2.5, 3.6) {
            // the crest board sits here
            if f == "front" && u_.abs() < 11.6 {
                continue;
            }
            ros.push(cyl_y(u_, (zf0 + zf1) / 2.0, cfg.pick(0.65, 0.8), -cfg.pick(0.9, 1.1), 0.0, cfg.seg(16)));
            if !cfg.fdm {
                ros.push(sphere(0.35, 10).translate(u_, -0.9, (zf0 + zf1) / 2.0));
            }
        }
        if f == "front" {
            band = diff(&band, &[bx(-11.6, 11.6, -2.0, 2.0, zf0 - 1.0, zf1 + 1.0)]);
        }
        parts.push(face_xf(&union(&[vec![band], ros].concat()), f, X0, X1, YF, YB));
    }
    // carved crest board over the balcony door
    let zb = TZ1 + FLOOR + 19.0 + 2.6;
    let board = bx(-6.0, 6.0, -0.8, 0.3, zb, zb + 3.6);
    let board = diff(&board, &[bx(-5.2, 5.2, -1.0, -0.4, zb + 0.6, zb + 3.0)]);
    parts.push(face_xf(&board, "front", X0, X1, YF, YB));
    parts.push(face_xf(&crest(cfg, -9.4, zb + 1.8, 0.32, 0.6), "front", X0, X1, YF, YB));
    parts.push(face_xf(&crest(cfg, 9.4, zb + 1.8, 0.32, 0.6), "front", X0, X1, YF, YB));
    parts.push(face_xf(&cyl_y(0.0, zb + 1.8, 1.0, -0.9, 0.0, cfg.seg(24)), "front", X0, X1, YF, YB));
    // partition between the two guest rooms, with a doorway
    let xp = -8.0;
    let part = bx(xp - 0.9, xp + 0.9, 4.0, YI1 + 0.01, zf - 0.01, TZ2 - 0.6);
    let part = diff(&part, &[bx(xp - 2.0, xp + 2.0, 5.0, 12.0, zf, zf + 20.0)]);
    parts.push(part);
    parts.push(bed(-27.0, -17.0, 6.0, YI1, zf));
    parts.push(chest(cfg, -15.0, -10.0, YI1 - 3.4, YI1, zf, 3.2));
    parts.push(bed(-4.0, 6.0, 6.0, YI1, zf));
    parts.push(chest(cfg, 8.0, 13.0, YI1 - 3.4, YI1, zf, 3.2));
    parts.push(table(cfg, -22.0, -6.0, zf, 7.0, 4.0, 6.4));
    parts.push(stool(cfg, -22.0, -1.0, zf, 4.5));
    // west room: wardrobe on the partition beside the doorway, rug at the bed foot, washstand on the
    // west wall in front of the side window; east room: washstand by the stairwell rail, rug, armchair
    // with a side table; landing: a bench under the front-east window and a candle stand
    parts.push(wardrobe(cfg, xp - 0.9 - 3.6, xp - 0.89, 12.4, 16.9, zf, 15.0, "-x"));
    parts.push(rug(cfg, -18.0, -10.0, -3.0, 4.6, zf));
    parts.push(washstand(cfg, XI0 + 0.01, XI0 + 3.4, -9.6, -5.2, zf, 6.0));
    parts.push(washstand(cfg, 13.6, 17.6, YI1 - 3.0, YI1 + 0.01, zf, 6.0));
    parts.push(rug(cfg, -3.0, 7.0, -4.0, 4.6, zf));
    parts.push(armchair(cfg, 12.0, -2.0, zf, "+x"));
    parts.push(round_table(cfg, 12.0, 3.6, zf, 2.6, 5.6));
    parts.push(bench(cfg, 15.0, 27.0, YI0 + 0.01, YI0 + 2.6, zf, 4.2));
    parts.push(candle_stand(cfg, -6.0, 1.0, zf, 10.0));
    union(&parts)
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // chimney over the fireplace (roof-local)
    let hx = XI0 + 1.5 - 0.0;
    // over the moved fireplace
    let (r, _) =
        gable_roof(cfg, W, DP, TZ2, rng, 45.0, "slate", 2.2, 2.0, T, "stone", None, Some([hx, 9.0 - YC, 5.0]), 3.0, None);
    let dorms = [-16.0, 0.0, 16.0].into_iter().map(|e| dormer(cfg, e, TZ2, DP / 2.0)).collect::<Vec<_>>();
    // #599: spire finials on the gable apexes and a scalloped cresting along the ridge
    // top of the ridge roll (the chimney is higher)
    let zr = bounds(&(&r ^ &bx(-1.0, 1.0, -0.3, 0.3, 0.0, 200.0)))[5];
    let mut fin: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * (W / 2.0 + 0.4);
        fin.extend([
            cyl(x, 0.0, zr - 1.6, 1.2, 1.8, cfg.seg(20)),
            sphere(1.1, cfg.seg(20)).translate(x, 0.0, zr + 0.9),
            cone(x, 0.0, zr + 1.6, 0.8, if !cfg.fdm { 0.15 } else { 0.4 }, 3.4, cfg.seg(20)),
        ]);
    }
    let ct = cfg.pick(0.8, 1.2);
    let mut crest = vec![bx(-W / 2.0 + 3.0, W / 2.0 - 3.0, -ct / 2.0, ct / 2.0, zr - 0.8, zr + 0.6)];
    for x in arange(-W / 2.0 + 4.0, W / 2.0 - 3.5, 2.4) {
        crest.push(cyl_y(x, zr + 0.6, 0.9, -ct / 2.0, ct / 2.0, cfg.seg(16)));
    }
    union(&[vec![r], dorms, fin, crest].concat()).translate(0.0, YC, 0.0)
}
