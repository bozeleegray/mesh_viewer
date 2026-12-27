//! Royal Capital (#209): City Jail (`capital_jail`, #228).
//!
//! A stone gaol, 2x2 squares, two prints:
//!
//!     jail  - flagstone plate with a cobbled apron in front; dressed-stone walls (46 x 38 mm, 34 mm
//!             high) with an arched, iron-bound entrance (strapped and studded plank leaf standing open,
//!             the royal crest on a plaque over the arch, a lantern on a bracket),
//!             barred windows (three bars and a cross bar in a stone frame) to the guard room and to
//!             both cells. Inside: a guard room along the front with a desk, a stool, a key ring on a
//!             wall hook and a bench; two cells along the back behind an iron grille, split by a stone
//!             wall, each with a barred door (the left one standing open into the guard room, the right
//!             one shut with a lock box), a straw pallet, a bucket and wall shackles.
//!     roof  - removable slate gable roof with stone gables on a locating lip.
//!
//! Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
use crate::geom::{linspace, v};
use crate::kits::capital::crest;
use crate::kits::mountain::flag_joints;
use crate::kits::village::{
    arange, bounds, bx, cyl, cyl_x, cyl_y, cylinder, diff, hull, make_room, minmax, on_face, prism, rod, sphere, union, Opening,
    FLOOR, T,
};
use crate::kits::village_masonry::masonry_walls;
use crate::kits::village_walls::{floor_flags, gable_roof};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const W: f64 = 46.0;
const DP: f64 = 38.0;
const HW: f64 = 34.0;
/// building center offset toward the back
const DY: f64 = 2.0;
const H: f64 = 25.4;
const ZG: f64 = 2.0;
/// cell grille line
const YC: f64 = 1.0;
/// inner y range (-14.6 .. 18.6)
const Y1: f64 = 18.6;
/// inner half-width (20.6)
const XI: f64 = 20.6;
/// inner y range (-14.6 .. 18.6)
const Y0: f64 = -14.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 228;
    let mut rng = Rng::new(seed as u64);
    let door = Opening { kind: "arch_door", u: 0.0, z0: FLOOR, w: 12.0, h: 31.0, leaf: "left", ..Opening::default() };
    let win_f = [-15.0, 15.0]
        .into_iter()
        .map(|u_| Opening { kind: "window", u: u_, z0: 16.0, w: 5.0, h: 7.0, ..Opening::default() })
        .collect::<Vec<_>>();
    let win_b = [-11.0, 11.0]
        .into_iter()
        .map(|u_| Opening { kind: "window", u: u_, z0: 20.0, w: 4.6, h: 5.4, ..Opening::default() })
        .collect::<Vec<_>>();
    let win_l = vec![Opening { kind: "window", u: -9.0, z0: 20.0, w: 4.6, h: 5.4, ..Opening::default() }];
    let win_r = vec![Opening { kind: "window", u: 9.0, z0: 20.0, w: 4.6, h: 5.4, ..Opening::default() }];
    let faces = vec![
        ("front", [vec![door], win_f.clone()].concat()),
        ("back", win_b.clone()),
        ("left", win_l.clone()),
        ("right", win_r.clone()),
    ];
    let body = masonry_walls(cfg, W, DP, HW, &faces, &mut rng, T, FLOOR, 0.0).translate(0.0, DY, 0.0);
    let plate = hull(&[bx(-H, H, -H, H, 0.0, ZG - 0.6), bx(-H + 0.6, H - 0.6, -H + 0.6, H - 0.6, ZG - 0.01, ZG)]);
    let plate = diff(
        &plate,
        &flag_joints(
            cfg,
            -H + 0.8,
            H - 0.8,
            -H + 0.8,
            H - 0.8,
            ZG,
            &mut rng,
            5.0,
            &[bx(-W / 2.0 - 0.3, W / 2.0 + 0.3, -DP / 2.0 + DY - 0.3, H, -1.0, 10.0)],
        ),
    );
    let shell = diff(&union(&[plate, body]), &[floor_flags(W, DP, FLOOR, &mut rng, T, 4.6).translate(0.0, DY, 0.0)]);
    let mut parts = vec![shell];
    for (f, ops) in [("front", win_f), ("back", win_b), ("left", win_l), ("right", win_r)] {
        for o in &ops {
            parts.push(barred(cfg, o, f));
        }
    }
    // cell partition wall
    parts.push(bx(-1.2, 1.2, YC, Y1 + 0.01, FLOOR - 0.01, HW));
    parts.push(grille(cfg));
    parts.extend([
        cell_furniture(cfg, -1.0),
        cell_furniture(cfg, 1.0),
        guard_room(cfg),
        weapon_rack(cfg),
        brazier(cfg, -7.0, -8.0),
    ]);
    let marks = [-1.0, 1.0].into_iter().map(|s| cell_marks(cfg, s)).collect::<Vec<_>>();
    for [_, ad] in &marks {
        for a in ad {
            parts.push(a.clone());
        }
    }
    // entrance: studs on the open leaf, crest plaque over the arch, lantern on a bracket
    let yf = -DP / 2.0 + DY;
    // the kit hangs the open leaf left of the opening
    let lx0 = -6.0 - 2.4 - 12.0;
    for x in arange(lx0 + 1.6, lx0 + 12.0 - 1.0, 2.4) {
        for z in [FLOOR + 9.5, FLOOR + 17.0] {
            parts.push(sphere(0.45, 12).translate(x, yf - cfg.pick(1.0, 1.3) - 0.4, z));
        }
    }
    let plaque = bx(-4.0, 4.0, yf - 0.6, yf + 0.3, HW - 1.0 - 9.0, HW - 1.0);
    parts.push(plaque);
    parts.push(crest(cfg, 0.0, HW - 5.6, 0.6, 0.6).translate(0.0, yf - 0.6, 0.0));
    let bx_ = 9.6;
    parts.push(bx(bx_ - 0.5, bx_ + 0.5, yf - 3.0, yf + 0.3, 27.0, 27.9));
    parts.push(hull(&[
        bx(bx_ - 0.5, bx_ + 0.5, yf - 0.01, yf + 0.3, 24.5, 24.6),
        bx(bx_ - 0.5, bx_ + 0.5, yf - 2.6, yf + 0.3, 26.99, 27.0),
    ]));
    let mut lan = union(&[
        bx(bx_ - 1.0, bx_ + 1.0, yf - 3.8, yf - 1.8, 23.0, 25.8),
        cylinder(1.0, 1.2, 0.3, 16).translate(bx_, yf - 2.8, 25.79),
        cyl(bx_, yf - 2.8, 26.7, 0.4, 0.4, 12),
    ]);
    if !cfg.fdm {
        lan = diff(&lan, &[bx(bx_ - 0.55, bx_ + 0.55, yf - 4.0, yf - 3.5, 23.6, 25.2)]);
    }
    parts.push(lan);
    parts.extend([stocks(cfg, 14.0, -21.6), notice_board(cfg, -21.0, -22.4)]);
    let m = diff(&union(&parts), &{
        let mut list = Vec::new();
        for [cu, _] in &marks {
            for c in cu {
                list.push(c.clone());
            }
        }
        list
    });
    let (roof, _) =
        gable_roof(cfg, W, DP, HW, &mut Rng::new((seed + 1) as u64), 40.0, "slate", 2.6, 2.0, T, "stone", None, None, 3.0, None);
    // #1036: a louvred smoke vent astride the ridge, over the guard room's brazier
    let zr = bounds(&(&roof ^ &bx(-1.0, 1.0, -0.3, 0.3, 0.0, 200.0)))[5];
    let vx = -7.0;
    let vent = bx(vx - 2.4, vx + 2.4, -1.8, 1.8, zr - 2.5, zr + 3.0);
    let lv = cfg.pick(0.5, 0.8);
    let vent = diff(&vent, &{
        let mut list = Vec::new();
        for sy in [-1.0, 1.0] {
            for z in [zr + 0.6, zr + 1.8] {
                list.push(bx(vx - 1.8, vx + 1.8, sy * 1.8 - 0.6, sy * 1.8 + 0.6, z, z + lv));
            }
        }
        list
    });
    let cap = prism(&[[-2.6, zr + 2.99], [2.6, zr + 2.99], [0.0, zr + 5.0]], vx - 2.8, vx + 2.8);
    let roof = union(&[roof, vent, cap]);
    let mut pieces = vec![("jail", m), ("roof", roof.translate(0.0, DY, 0.0))];
    make_room(&mut pieces, "jail", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Two extra vertical bars in a window opening (the kit dresses it with one bar and a cross
/// bar), face-local, mapped onto the face.
fn barred(cfg: &Cfg, o: &Opening, face: &str) -> Manifold {
    let (u_, z0, w, h) = (o.u, o.z0, o.w, o.h);
    let b = cfg.pick(0.45, 0.55);
    let m = union(
        &[u_ - w / 4.0, u_ + w / 4.0]
            .into_iter()
            .map(|x| bx(x - b, x + b, T / 2.0 - b, T / 2.0 + b, z0 - 0.01, z0 + h + 0.01))
            .collect::<Vec<_>>(),
    );
    on_face(&m, face, W, DP).translate(0.0, DY, 0.0)
}

fn br(cfg: &Cfg) -> f64 {
    // bar radius (read at build time: the print mode is set after import)
    cfg.pick(0.45, 0.6)
}

/// A run of vertical round bars along x at y, from z0 to z1.
fn bars_x(cfg: &Cfg, x0: f64, x1: f64, y: f64, z0: f64, z1: f64, pitch: f64) -> Manifold {
    let n = (((x1 - x0) / pitch) as i64).max(1) as usize;
    let xs = linspace(x0 + (x1 - x0) / (n as f64 + 1.0), x1 - (x1 - x0) / (n as f64 + 1.0), n).collect::<Vec<_>>();
    union(&xs.iter().copied().map(|x| cyl(x, y, z0 - 0.01, br(cfg), z1 - z0 + 0.02, 16)).collect::<Vec<_>>())
}

/// Iron grille closing both cells along y = YC, with a door in each cell.
fn grille(cfg: &Cfg) -> Manifold {
    let rt = cfg.pick(0.9, 1.2);
    let zt = 28.0;
    // top rail into the walls
    // bottom rail
    let mut parts = vec![
        bx(-XI - 0.01, XI + 0.01, YC - rt / 2.0, YC + rt / 2.0, zt, zt + 1.6),
        bx(-XI - 0.01, XI + 0.01, YC - rt / 2.0, YC + rt / 2.0, FLOOR - 0.01, FLOOR + 1.2),
    ];
    // above the top rail the cell fronts are stone up to the wall top (a lintel wall)
    parts.push(bx(-XI - 0.01, XI + 0.01, YC - 1.2, YC + 1.2, zt + 1.6, HW));
    let mut doors: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        // door opening in each cell front
        let [dx0, dx1] = minmax(s * 6.0, s * 14.0);
        // fixed bars either side of the door
        for [a, b] in [[(s * 1.2).min(s * XI), (s * 1.2).max(s * XI)]] {
            for [c, d] in [[a, dx0], [dx1, b]] {
                if d - c > 1.5 {
                    parts.push(bars_x(cfg, c, d, YC, FLOOR + 1.2, zt, 2.2));
                }
            }
        }
        // door frame posts
        for x in [dx0, dx1] {
            parts.push(bx(x - rt / 2.0, x + rt / 2.0, YC - rt / 2.0, YC + rt / 2.0, FLOOR - 0.01, zt + 0.01));
        }
        // open door: a barred leaf hinged at dx1, swung 90 degrees into the guard room
        if s < 0.0 {
            let hx = dx1 - rt;
            let lw = dx1 - dx0 - rt - 0.3;
            let mut leaf = vec![
                bx(hx - rt / 2.0, hx + rt / 2.0, YC - lw, YC - 0.4, FLOOR + 0.3, FLOOR + 1.3),
                bx(hx - rt / 2.0, hx + rt / 2.0, YC - lw, YC - 0.4, 24.0, 25.0),
                bx(hx - rt / 2.0, hx + rt / 2.0, YC - lw - rt / 2.0, YC - lw + rt / 2.0, FLOOR + 0.3, 25.0),
                bx(hx - rt / 2.0, hx + rt / 2.0, YC - 0.4 - rt, YC - 0.4, FLOOR + 0.3, 25.0),
            ];
            for y in linspace(YC - lw + 1.6, YC - 1.6, 3) {
                leaf.push(cyl(hx, y, FLOOR + 1.29, br(cfg), 22.72, 16));
            }
            doors.push(union(&leaf));
        } else {
            // closed door: bars in a frame with cross bands and a lock box
            let leaf = vec![
                bars_x(cfg, dx0, dx1, YC, FLOOR + 1.2, 25.0, 2.2),
                bx(dx0, dx1, YC - rt / 2.0, YC + rt / 2.0, 24.0, 25.0),
                bx(dx0, dx1, YC - rt / 2.0, YC + rt / 2.0, 13.0, 14.0),
                bx(dx0 + 0.6, dx0 + 2.6, YC - 1.2, YC + rt / 2.0, 12.2, 15.0),
            ];
            doors.push(union(&leaf));
        }
    }
    union(&[parts, doors].concat())
}

/// Straw pallet, bucket and wall shackles in one cell (s = -1 left, +1 right).
fn cell_furniture(cfg: &Cfg, s: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    // straw pallet against the back wall
    let [px0, px1] = minmax(s * 3.0, s * 15.5);
    let mut pal = bx(px0, px1, Y1 - 7.0, Y1 + 0.01, FLOOR - 0.01, FLOOR + 1.4);
    let gw = cfg.pick(0.3, 0.5);
    if !cfg.fdm {
        pal = diff(
            &pal,
            &arange(Y1 - 6.2, Y1 - 0.4, 1.3)
                .into_iter()
                .map(|y| bx(px0 - 1.0, px1 + 1.0, y - gw / 2.0, y + gw / 2.0, FLOOR + 1.0, FLOOR + 2.0))
                .collect::<Vec<_>>(),
        );
    }
    out.push(pal);
    // bucket by the grille
    let (bx_, by) = (s * 17.0, YC + 4.0);
    let b = &cyl(bx_, by, FLOOR - 0.01, 1.6, 3.2, 24) - &cyl(bx_, by, FLOOR + 1.2, 1.6 - cfg.pick(0.6, 1.0), 5.0, 24);
    out.push(union(&[b, &cyl(bx_, by, FLOOR + 2.2, 1.85, 0.6, 24) - &cyl(bx_, by, FLOOR, 1.6 - 0.05, 5.0, 24)]));
    // shackles: two wall plates with a chain of rings and an open cuff on the side wall
    let xo = s * XI;
    for yy in [Y1 - 11.0, Y1 - 15.0] {
        out.push(bx(minmax(xo, xo - s * 0.8)[0], minmax(xo, xo - s * 0.8)[1], yy - 1.0, yy + 1.0, 18.0, 20.0));
        for k in 0..3 {
            let z = 17.2 - k as f64 * 1.5;
            let ring = &cyl_x(yy, z, 0.8, minmax(xo - s * 0.4, xo - s * 1.4)[0], minmax(xo - s * 0.4, xo - s * 1.4)[1], 16)
                - &cyl_x(
                    yy,
                    z,
                    0.8 - cfg.pick(0.45, 0.6),
                    minmax(xo - s * 0.2, xo - s * 1.6)[0],
                    minmax(xo - s * 0.2, xo - s * 1.6)[1],
                    16,
                );
            out.push(ring);
        }
        out.push(bx(
            minmax(xo - s * 0.2, xo - s * 1.4)[0],
            minmax(xo - s * 0.2, xo - s * 1.4)[1],
            yy - 0.4,
            yy + 0.4,
            13.6,
            18.0,
        ));
    }
    union(&out)
}

fn guard_room(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    // desk against the right wall
    let (dx0, dx1) = (XI - 6.0, XI + 0.01);
    out.push(bx(dx0, dx1, Y0 + 4.0, Y0 + 12.0, FLOOR + 6.0, FLOOR + 7.0));
    out.push(hull(&[
        bx(dx0 + 0.8, dx1, Y0 + 4.8, Y0 + 11.2, FLOOR + 5.99, FLOOR + 6.0),
        bx(dx0 + 1.8, dx1, Y0 + 5.8, Y0 + 10.2, FLOOR - 0.01, FLOOR),
    ]));
    // ledger
    out.push(bx(dx0 + 0.6, dx0 + 3.2, Y0 + 5.0, Y0 + 7.0, FLOOR + 6.99, FLOOR + 7.3));
    // stool
    out.push(cyl(dx0 - 3.0, Y0 + 8.0, FLOOR - 0.01, 1.4, 4.0, 24));
    // key ring on a wall hook (left wall)
    let kx = -XI;
    out.push(bx(kx - 0.01, kx + 0.9, -4.4, -3.6, 20.0, 21.0));
    out.push(&cyl_x(-4.0, 18.6, 1.2, kx, kx + 0.7, 24) - &cyl_x(-4.0, 18.6, 1.2 - cfg.pick(0.5, 0.6), kx - 1.0, kx + 2.0, 24));
    for (_, [dz, dy]) in [[-1.6, -1.0], [-2.0, 0.2], [-1.5, 1.2]].into_iter().enumerate() {
        out.push(bx(kx, kx + 0.7, -4.0 + dy - 0.35, -4.0 + dy + 0.35, 18.6 + dz - 2.6, 18.6 + dz));
    }
    // bench along the left wall
    out.push(bx(-XI - 0.01, -XI + 3.2, Y0 + 1.0, Y0 + 11.0, FLOOR - 0.01, FLOOR + 4.0));
    union(&out)
}

/// #1036: a spear rack on the guard room's left wall over the bench: a back board, a rest rail and
/// three spears with leaf heads leaning in it.
fn weapon_rack(cfg: &Cfg) -> Manifold {
    let x = -XI;
    let mut parts = vec![
        bx(x - 0.01, x + 0.8, Y0 + 2.0, Y0 + 10.0, FLOOR + 9.0, FLOOR + 22.0),
        bx(x - 0.01, x + 2.0, Y0 + 2.0, Y0 + 10.0, FLOOR + 17.0, FLOOR + 17.0 + cfg.pick(0.8, 1.2)),
    ];
    let rs = cfg.pick(0.4, 0.55);
    for y in [Y0 + 3.6, Y0 + 6.0, Y0 + 8.4] {
        parts.push(rod(v(x + 1.6, y, FLOOR + 4.0), v(x + 1.2, y, FLOOR + 24.0), rs, 8));
        // FDM: blunt butt-end caps instead of leaf heads
        if cfg.fdm {
            parts.push(sphere(0.8, 10).translate(x + 1.2, y, FLOOR + 24.0));
            continue;
        }
        parts.push(hull(&[
            sphere(rs, 8).translate(x + 1.2, y, FLOOR + 24.0),
            sphere(0.2, 6).scale(1.0, cfg.pick(2.6, 2.6), 1.0).translate(x + 1.15, y, FLOOR + 25.4),
            sphere(0.2, 6).translate(x + 1.1, y, FLOOR + 27.2),
        ]));
    }
    union(&parts)
}

/// #1036: an iron brazier on three legs with a heap of coals, warming the guard room.
fn brazier(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let parts = [90.0_f64, 210.0, 330.0]
        .map(f64::to_radians)
        .into_iter()
        .map(|a| {
            rod(
                v(x + 1.6 * a.cos(), y + 1.6 * a.sin(), FLOOR - 0.01),
                v(x + 1.0 * a.cos(), y + 1.0 * a.sin(), FLOOR + 3.4),
                cfg.pick(0.35, 0.65),
                8,
            )
        })
        .collect::<Vec<_>>();
    let bowl = &cylinder(1.6, 0.9, 2.0, 24).translate(x, y, FLOOR + 3.3)
        - &cylinder(1.6, 0.5, cfg.pick(1.6, 1.0), 24).translate(x, y, FLOOR + cfg.pick(3.7, 4.3));
    let coals = [[0.0, 0.0], [0.7, 0.3], [-0.6, 0.4], [0.2, -0.7]]
        .into_iter()
        .map(|[dx, dy]| sphere(0.5, 8).translate(x + dx, y + dy, FLOOR + 4.7))
        .collect::<Vec<_>>();
    union(&[parts, vec![bowl], coals].concat())
}

/// #1036: cell details, resin only: tally marks scratched into the side wall (groups of four with a
/// slash) and an iron drain grate in the floor.
fn cell_marks(cfg: &Cfg, s: f64) -> [Vec<Manifold>; 2] {
    if cfg.fdm {
        return [Vec::new(), Vec::new()];
    }
    let xo = s * XI;
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for g in 0..3 {
        let y0 = Y1 - 3.0 - g as f64 * 2.6;
        for k in 0..4 {
            cuts.push(bx(
                minmax(xo - s * 0.25, xo + s * 0.2)[0],
                minmax(xo - s * 0.25, xo + s * 0.2)[1],
                y0 - k as f64 * 0.45 - 0.12,
                y0 - k as f64 * 0.45 + 0.12,
                10.0,
                12.2,
            ));
        }
        // slash
        cuts.push(bx(
            minmax(xo - s * 0.25, xo + s * 0.2)[0],
            minmax(xo - s * 0.25, xo + s * 0.2)[1],
            y0 - 1.8,
            y0 + 0.2,
            11.0,
            11.25,
        ));
    }
    let (gx, gy) = (s * 9.0, YC + 8.0);
    adds.push(
        &bx(gx - 1.4, gx + 1.4, gy - 1.4, gy + 1.4, FLOOR - 0.01, FLOOR + 0.3)
            - &union(
                &[-0.6, 0.0, 0.6]
                    .into_iter()
                    .map(|d| bx(gx - 1.0, gx + 1.0, gy + d - 0.15, gy + d + 0.15, FLOOR - 1.0, FLOOR + 1.0))
                    .collect::<Vec<_>>(),
            ),
    );
    [cuts, adds]
}

/// #1036: stocks on the apron: two posts, a lower and an upper board meeting on a joint with a
/// head hole and two wrist holes cut through, and a footing stone.
fn stocks(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let bt = cfg.pick(1.0, 1.3);
    let mut parts = vec![bx(x - 4.6, x + 4.6, y - 1.6, y + 1.6, ZG - 0.4, ZG + 0.5)];
    for sx in [-1.0, 1.0] {
        parts.push(bx(x + sx * 3.8 - 0.65, x + sx * 3.8 + 0.65, y - 0.65, y + 0.65, ZG + 0.4, ZG + 10.0));
        parts.push(sphere(0.8, 12).translate(x + sx * 3.8, y, ZG + 10.4));
    }
    let zj = ZG + 6.6;
    let boards = union(&[
        bx(x - 3.8, x + 3.8, y - bt / 2.0, y + bt / 2.0, zj - 1.6, zj),
        bx(x - 3.8, x + 3.8, y - bt / 2.0, y + bt / 2.0, zj + 0.15, zj + 1.9),
    ]);
    let holes = [
        vec![cyl_y(x, zj + 0.07, 1.0, y - 2.0, y + 2.0, 20)],
        [-1.0, 1.0].into_iter().map(|sx| cyl_y(x + sx * 2.2, zj + 0.07, 0.6, y - 2.0, y + 2.0, 16)).collect::<Vec<_>>(),
    ]
    .concat();
    parts.push(diff(&boards, &holes));
    union(&parts)
}

fn prism_roof(cfg: &Cfg, x: f64, y: f64, z: f64, hw: f64, d: f64) -> Manifold {
    // FDM: a vertical fascia under each eave (sharp eaves read thin)
    let f = cfg.pick(0.0, 0.8);
    prism(&[[y - d, z - 0.01], [y + d, z - 0.01], [y + d, z + f], [y, z + 1.4 + f], [y - d, z + f]], x - hw, x + hw)
}

/// #1036: a notice board on a post with three pinned bills (proud sheets) and a small roof.
fn notice_board(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let bt = cfg.pick(0.8, 1.2);
    let mut parts =
        vec![cyl(x, y, ZG - 0.4, 0.7, 13.0, 16), bx(x - 3.6, x + 3.6, y - bt / 2.0, y + bt / 2.0, ZG + 7.0, ZG + 11.6)];
    let sp = cfg.pick(0.3, 0.5);
    // bills: resin
    for [bx_, bz, w, h] in
        if cfg.fdm { Vec::new() } else { vec![[-1.9, ZG + 8.8, 2.4, 2.8], [1.4, ZG + 9.2, 2.6, 2.0], [0.9, ZG + 7.5, 1.8, 1.1]] }
    {
        parts.push(bx(
            x + bx_ - w / 2.0,
            x + bx_ + w / 2.0,
            y - bt / 2.0 - sp,
            y - bt / 2.0 + 0.05,
            bz - h / 2.0 + 1.0,
            bz + h / 2.0 + 1.0,
        ));
    }
    parts.push(prism_roof(cfg, x, y, ZG + 11.6, 4.3, 1.6));
    union(&parts)
}
