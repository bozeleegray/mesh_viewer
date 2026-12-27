//! Courthouse (#219), 3x2. The notes are in `dnd-minis/src/village/capital_civic.py`.
use crate::geom::linspace;
use crate::kits::capital::{
    ashlar_face, belfry_spire, bench, civic_banner, clock_face, cornice, dentils, faced_shell, fluted_column, high_chair, plate,
    shield_poly, table, xz_prism, ZG,
};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, hull, make_room, prism, sphere, union, Opening, CLEAR, T};
use crate::kits::village_walls::{gable_roof, opening_cut};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// portico half width
const PX: f64 = 15.0;
/// portico entablature front, hall front, back
const CYW: f64 = -12.0;
/// podium and courtroom floor
const CZS: f64 = 5.0;
/// portico entablature front, hall front, back
const CY1: f64 = 23.0;
/// tower back face (face-local u = 0)
const JUDGE_DOOR: Opening =
    Opening { kind: "door", u: 0.0, z0: 5.0, w: 5.0, h: 14.0, shutters: true, leaf: "left", carve: false };
/// hall walls and portico entablature top
const CHW: f64 = 40.0;
const CX: f64 = 36.6;
const FACES: [&str; 4] = ["front", "right", "back", "left"];
/// clock tower half width and front face (back face = CY1)
const TX: f64 = 7.0;
/// portico entablature front, hall front, back
const CY0: f64 = -24.0;
/// tower top
const TZ: f64 = 90.0;
/// clock tower half width and front face (back face = CY1)
const TY0: f64 = 9.0;
const TYC: f64 = 16.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(219);
    // drops texture crumbs by the tower windows
    let base =
        union(&court_base(cfg, &mut rng).decompose().into_iter().filter(|p| p.volume() > 5.0).map(|p| p).collect::<Vec<_>>());
    let mut pieces = vec![("base", base), ("roof", court_roof(cfg, &mut rng)), ("spire", court_spire(cfg))];
    make_room(&mut pieces, "roof", "base", 60.0, 2.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Street lamp: square foot, round post, a lantern box with a pyramid cap and a ball.
fn lamp_post(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let r = cfg.pick(0.7, 0.9);
    let foot = bx(x - 0.9, x + 0.9, y - 0.9, y + 0.9, z - 0.01, z + 1.4);
    let post = cyl(x, y, z + 1.39, r, h - 1.38, cfg.seg(16));
    let collar = cyl(x, y, z + h - 0.6, 1.0, 0.61, cfg.seg(16));
    let mut lan = bx(x - 1.2, x + 1.2, y - 1.2, y + 1.2, z + h, z + h + 2.8);
    // glazing panes
    if !cfg.fdm {
        lan = diff(
            &lan,
            &[
                bx(x - 0.7, x + 0.7, y - 2.0, y + 2.0, z + h + 0.5, z + h + 2.3),
                bx(x - 2.0, x + 2.0, y - 0.7, y + 0.7, z + h + 0.5, z + h + 2.3),
            ],
        );
        // the lamp inside
        lan = union(&[lan, bx(x - 0.8, x + 0.8, y - 0.8, y + 0.8, z + h + 0.3, z + h + 2.5)]);
    }
    let cap = hull(&[
        bx(x - 1.6, x + 1.6, y - 1.6, y + 1.6, z + h + 2.79, z + h + cfg.pick(3.2, 3.7)),
        bx(x - 0.3, x + 0.3, y - 0.3, y + 0.3, z + h + 4.4, z + h + 4.41),
    ]);
    let ball = sphere(0.6, cfg.seg(12)).translate(x, y, z + h + 4.8);
    union(&[foot, post, collar, lan, cap, ball])
}

/// Face-local royal arms over the judge's niche, the shield's top edge at ztop: a rimmed heater
/// shield with a sword palewise, a crown above.
fn court_arms(cfg: &Cfg, u_: f64, ztop: f64) -> Manifold {
    let (w, h) = (7.0, 8.0);
    let rim = cfg.pick(0.8, 1.0);
    let poly = shield_poly(w, h, 10).into_iter().map(|[x, z]| [u_ + x, ztop + z]).collect::<Vec<_>>();
    let inner = shield_poly(w, h, 10)
        .into_iter()
        .map(|[x, z]| [u_ + x * (1.0 - 2.0 * rim / w), ztop - rim + z * (1.0 - 1.8 * rim / h)])
        .collect::<Vec<_>>();
    let sh = &xz_prism(&poly, -1.0, 0.3) - &xz_prism(&inner, -2.0, -0.5);
    let bw = cfg.pick(0.8, 1.0);
    // blade
    // cross guard
    // grip
    let sword = union(&[
        bx(u_ - bw / 2.0, u_ + bw / 2.0, -0.95, -0.4, ztop - h + 1.6, ztop - 2.2),
        xz_prism(&[[u_ - bw / 2.0, ztop - h + 1.61], [u_ + bw / 2.0, ztop - h + 1.61], [u_, ztop - h + 0.9]], -0.95, -0.4),
        bx(u_ - 1.8, u_ + 1.8, -0.95, -0.4, ztop - 2.2, ztop - 2.2 + bw),
        bx(u_ - bw / 2.0, u_ + bw / 2.0, -0.95, -0.4, ztop - 2.21, ztop - rim + 0.01),
    ]);
    let sword = &sword ^ &xz_prism(&inner, -2.0, 0.0);
    let cb = cfg.pick(0.9, 1.1);
    let mut crown = vec![
        bx(u_ - 2.6, u_ + 2.6, -0.9, 0.3, ztop + 0.4, ztop + 0.4 + cb),
        bx(u_ - 2.0, u_ + 2.0, -0.6, 0.3, ztop - 0.01, ztop + 0.41),
    ];
    for du in [-2.0, 0.0, 2.0] {
        crown.push(xz_prism(
            &[[u_ + du - 0.8, ztop + 0.39 + cb], [u_ + du + 0.8, ztop + 0.39 + cb], [u_ + du, ztop + 2.4 + cb]],
            -0.9,
            0.3,
        ));
        if !cfg.fdm {
            crown.push(sphere(0.5, cfg.seg(12)).translate(u_ + du, -0.3, ztop + 2.4 + cb));
        }
    }
    union(&[vec![sh, sword], crown].concat())
}

/// Prisoner's dock: a paneled box open at the back, rail posts with ball finials.
fn dock(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64) -> Manifold {
    let t = cfg.pick(1.0, 1.2);
    let wall = &bx(x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0, z - 0.4, z + h)
        - &bx(x - w / 2.0 + t, x + w / 2.0 - t, y - d / 2.0 + t, y + d / 2.0 + 1.0, z - 1.0, z + h + 1.0);
    let panels = linspace(x - w / 2.0 + 1.8, x + w / 2.0 - 1.8, 3)
        .map(|xx| bx(xx - 1.2, xx + 1.2, y - d / 2.0 - 0.3, y - d / 2.0 + 0.01, z + 1.2, z + h - 1.4))
        .collect::<Vec<_>>();
    let rail = bx(x - w / 2.0 - 0.3, x + w / 2.0 + 0.3, y - d / 2.0 - 0.3, y - d / 2.0 + t + 0.3, z + h, z + h + 0.8);
    let pr = cfg.pick(0.5, 0.6);
    let mut posts: Vec<Manifold> = Vec::new();
    for xx in [x - w / 2.0 + t / 2.0, x + w / 2.0 - t / 2.0] {
        for yy in [y - d / 2.0 + t / 2.0, y + d / 2.0 - t / 2.0] {
            posts.push(cyl(xx, yy, z + h - 0.01, pr, 3.0, cfg.seg(16)));
            posts.push(sphere(0.8, cfg.seg(16)).translate(xx, yy, z + h + 3.2));
        }
    }
    union(&[vec![wall, rail], panels, posts].concat())
}

/// Courtroom bar: posts and a top rail across the room, with an opening between gap[0] and gap[1].
fn bar_rail(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, h: f64, pitch: f64, gap: [f64; 2]) -> Manifold {
    let pr = cfg.pick(0.45, 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    for [a, b] in [[x0, gap[0]], [gap[1], x1]] {
        parts.push(bx(a, b, y - 0.7, y + 0.7, z + h - 0.01, z + h + 0.9));
        parts.push(bx(a, b, y - 0.6, y + 0.6, z - 0.4, z + 0.6));
        for xx in arange(a + 0.8, b - 0.5, pitch) {
            parts.push(cyl(xx, y, z + 0.59, pr, h - 0.58, cfg.seg(12)));
        }
        for xx in if a != x0 && b != x1 {
            vec![a + 0.7, b - 0.7]
        } else {
            if a == x0 {
                vec![b - 0.7]
            } else {
                vec![a + 0.7]
            }
        } {
            parts.push(bx(xx - 0.7, xx + 0.7, y - 0.7, y + 0.7, z - 0.4, z + h + 1.6));
        }
    }
    union(&parts)
}

fn court_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![plate(cfg, 38.1, 25.4, rng, 4.0)];
    let pod = bx(-PX, PX, -23.0, CYW + 0.01, ZG - 0.4, CZS);
    parts.push(diff(&pod, &flag_joints(cfg, -PX + 0.5, PX - 0.5, -22.5, CYW - 0.5, CZS, rng, 4.2, &[])));
    for k in 0..3 {
        parts.push(bx(-PX + 2.0, PX - 2.0, -23.0 - (3.0 - k as f64) * 0.75, -22.99, ZG - 0.4, ZG + (k as f64 + 1.0) * 1.0));
    }
    let yc = (CYW + CY1) / 2.0;
    let wa = |u_: f64| Opening { kind: "arch", u: u_, z0: CZS + 10.0, w: 5.0, h: 17.0, ..Opening::default() };
    let ops = vec![
        (
            "front",
            vec![
                Opening { kind: "arch_door", u: 0.0, z0: CZS, w: 9.0, h: 30.0, leaf: "both", ..Opening::default() },
                wa(-25.0),
                wa(-31.5),
                wa(25.0),
                wa(31.5),
            ],
        ),
        ("right", vec![wa(-5.0 - yc), wa(15.0 - yc)]),
        ("left", vec![wa(yc + 5.0), wa(yc - 15.0)]),
        (
            "back",
            [[-29.0, -18.0, 18.0, 29.0].into_iter().map(|u_| wa(u_)).collect::<Vec<_>>(), vec![JUDGE_DOOR.clone()]].concat(),
        ),
    ];
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, CZS, CHW - 2.0, rng, i.rem_euclid(2), true);
    let hall = faced_shell(cfg, -CX, CX, CYW, CY1, ZG - 0.4, CHW, CZS, &ops, Some(&tex), rng, &FACES, "stone");
    let hall = diff(&hall, &flag_joints(cfg, -CX + T, CX - T, CYW + T, CY1 - T, CZS, rng, 4.0, &[]));
    parts.push(hall);
    for f in FACES {
        let l = if matches!(f, "front" | "back") { 2.0 * CX } else { CY1 - CYW };
        let mut cn = cornice(-l / 2.0 - 1.0, l / 2.0 + 1.0, CHW, 1.0, 1.4);
        if f == "front" {
            cn = diff(&cn, &[bx(-PX - 0.01, PX + 0.01, -3.0, 1.0, 0.0, 200.0)]);
        }
        if f == "back" {
            cn = diff(&cn, &[bx(-TX - 0.01, TX + 0.01, -3.0, 1.0, 0.0, 200.0)]);
        }
        parts.push(face_xf(&cn, f, -CX, CX, CYW, CY1));
    }
    // portico: columns and entablature ring
    let zb = CHW - 4.0;
    parts.push(bx(-PX, PX, CY0, CY0 + T, zb, CHW));
    for s in [-1.0, 1.0] {
        parts.push(bx(
            s * PX - (if s > 0.0 { T } else { 0.0 }),
            s * PX + (if s > 0.0 { 0.0 } else { T }),
            CY0,
            CYW + 0.01,
            zb,
            CHW,
        ));
    }
    let fx = |m: &Manifold| face_xf(m, "front", -PX, PX, CY0, CYW);
    let tp = cfg.pick(0.5, 1.0);
    parts.push(fx(&bx(-PX, PX, -tp, 0.3, zb + 1.6, zb + 1.6 + cfg.pick(0.6, 1.0))));
    let trig = cfg.pick(0.8, 1.0);
    // frieze triglyphs
    for u_ in [-13.0, -9.4, -5.8, 5.8, 9.4, 13.0] {
        parts.push(fx(&bx(u_ - trig / 2.0 - 0.5, u_ + trig / 2.0 + 0.5, -tp - 0.1, 0.3, zb + 2.3, CHW - 0.3)));
    }
    // central tablet
    let mut tab = fx(&bx(-4.4, 4.4, -tp - 0.3, 0.3, zb + 2.1, CHW - 0.2));
    // incised strokes
    if !cfg.fdm {
        tab = diff(
            &tab,
            &arange(-3.4, 3.5, 0.85)
                .into_iter()
                .map(|u_| fx(&bx(u_ - 0.2, u_ + 0.2, -tp - 0.6, -tp + 0.05, zb + 2.6, CHW - 0.7)))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(tab);
    for s_ in [-1.0, 1.0] {
        parts.push(lamp_post(cfg, s_ * 17.0, -23.6, ZG, 16.0));
    }
    for u_ in [-10.8, -3.6, 3.6, 10.8] {
        parts.push(fluted_column(cfg, u_, -21.0, CZS - 0.01, zb + 0.01, 1.5));
    }
    for s in [-1.0, 1.0] {
        parts.push(face_xf(
            &cornice(-(CYW - CY0) / 2.0, (CYW - CY0) / 2.0 + 1.0, CHW, 1.0, 1.4),
            if s > 0.0 { "right" } else { "left" },
            -PX,
            PX,
            CY0,
            CYW,
        ));
    }
    // clock tower: hollow shaft open at the top, judge's niche on the courtroom side
    let tops = vec![
        (
            "front",
            vec![
                Opening { kind: "arch_door", u: 0.0, z0: CZS, w: 10.0, h: 22.0, ..Opening::default() },
                Opening { kind: "arch", u: 0.0, z0: 62.0, w: 3.4, h: 8.0, ..Opening::default() },
            ],
        ),
        ("back", vec![Opening { kind: "arch", u: 0.0, z0: 62.0, w: 3.4, h: 8.0, ..Opening::default() }]),
        ("right", vec![Opening { kind: "arch", u: 0.0, z0: 62.0, w: 3.4, h: 8.0, ..Opening::default() }]),
        ("left", vec![Opening { kind: "arch", u: 0.0, z0: 62.0, w: 3.4, h: 8.0, ..Opening::default() }]),
    ];
    let ttex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, CHW + 1.0, TZ - 2.0, rng, i.rem_euclid(2), true);
    let tower = faced_shell(cfg, -TX, TX, TY0, CY1, ZG - 0.4, TZ, CZS, &tops, Some(&ttex), rng, &FACES, "stone");
    // judge's door
    let tower = diff(&tower, &[face_xf(&opening_cut(cfg, &JUDGE_DOOR, T), "back", -TX, TX, TY0, CY1)]);
    parts.push(tower);
    // its steps
    for k in 0..3 {
        parts.push(bx(-3.6, 3.6, CY1 - 0.01, CY1 + (3.0 - k as f64) * 0.75, ZG - 0.4, ZG + (k as f64 + 1.0) * 1.0));
    }
    // over the niche
    parts.push(face_xf(&court_arms(cfg, 0.0, CZS + 33.5), "front", -TX, TX, TY0, CY1));
    for x in [-11.5, 11.5] {
        parts.push(civic_banner(cfg, x, CY1 - T, CZS + 28.0, 5.0, 11.0));
    }
    for f in FACES {
        let xf = |m: &Manifold, f: &str| face_xf(m, f, -TX, TX, TY0, CY1);
        // string course
        parts.push(xf(&cornice(-TX - 0.8, TX + 0.8, 71.0, 0.8, cfg.pick(1.2, 1.6)), f));
        parts.push(xf(&clock_face(cfg, 0.0, 79.0, 4.4), f));
        // top cornice
        parts.push(xf(&cornice(-TX - 1.2, TX + 1.2, TZ, 1.2, 1.4), f));
        if !cfg.fdm {
            parts.push(xf(&dentils(cfg, -TX, TX, TZ - 1.4 - 1.2, 0.9, 1.1), f));
        }
    }
    // courtroom
    let z = CZS;
    // judge's dais
    parts.push(bx(-9.0, 9.0, 4.0, 15.0, z - 0.4, z + 2.0));
    // bench front
    parts.push(bx(-7.0, 7.0, 4.0, 5.4, z + 1.99, z + 8.5));
    // bench top
    parts.push(bx(-7.4, 7.4, 3.6, 6.2, z + 8.5, z + 9.4));
    parts.push(high_chair(cfg, 0.0, 0.0, 0.0, 1.0).rotate(0.0, 0.0, -90.0).translate(0.0, 9.0, z + 2.0));
    // bench top
    let zt = z + 9.4;
    let gh = cfg.pick(0.6, 0.8);
    // gavel on its block
    if !cfg.fdm {
        parts.extend([
            cyl(3.6, 4.6, zt - 0.01, 1.0, 0.5, cfg.seg(24)),
            cyl_x(4.6, zt + 0.5 + gh, gh, 2.6, 4.6, cfg.seg(16)),
            bx(3.6 - gh / 2.0, 3.6 + gh / 2.0, 4.6 - 2.6, 4.6, zt + 0.49, zt + 0.5 + gh),
        ]);
    }
    parts.extend([
        bx(-5.6, -3.0, 4.0, 5.8, zt - 0.01, zt + 1.2),
        bx(-5.3, -3.3, 4.2, 5.6, zt + 1.19, zt + 2.0),
        cyl(-1.6, 5.2, zt - 0.01, 0.9, 0.5, cfg.seg(24)),
        cyl(-1.6, 5.2, zt + 0.49, 0.5, 2.0, cfg.seg(16)),
    ]);
    // clerk's table
    parts.push(table(cfg, 0.0, 0.5, z, 9.0, 3.4, 6.0));
    // ledger, papers, inkwell
    parts.extend([
        bx(-3.6, -0.8, -0.6, 1.4, z + 5.99, z + 6.5),
        bx(2.0, 3.8, -0.5, 1.5, z + 5.99, z + 6.6),
        cyl(0.6, 1.4, z + 5.99, 0.7, 1.0, cfg.seg(16)),
    ]);
    parts.push(dock(cfg, -20.0, 3.0, z, 8.0, 6.0, 6.0));
    // witness stand
    parts.push(bx(11.0, 16.0, 2.0, 7.0, z - 0.4, z + 1.5));
    parts.push(dock(cfg, 13.5, 4.5, z + 1.5, 5.0, 5.0, 4.5));
    // jury box: stepped
    parts.push(bx(22.0, 34.2, 0.0, 17.0, z - 0.4, z + 1.5));
    parts.push(bx(29.0, 34.2, 0.0, 17.0, z + 1.49, z + 3.0));
    for [xx, zz] in [[25.5, z + 1.5], [31.5, z + 3.0]] {
        parts.push(union(&[
            bx(xx - 1.2, xx + 1.2, 1.0, 16.0, zz + 2.7, zz + 3.6 + cfg.pick(0.0, 0.4)),
            bx(xx - 1.0, xx + 1.0, 1.8, 15.2, zz - 0.01, zz + 2.71),
            bx(xx + 1.2 - 0.01, xx + cfg.pick(2.0, 2.4), 1.0, 16.0, zz + 2.7, zz + 7.0),
        ]));
    }
    // jury box front
    parts.push(bx(21.4, 22.6, 0.0, 17.0, z + 1.49, z + 6.0));
    parts.push(bar_rail(cfg, -CX + T - 0.01, CX - T + 0.01, -4.0, z, 5.0, 2.2, [-4.0, 4.0]));
    let bt = cfg.pick(0.8, 1.2);
    for [x0, x1] in [[-30.0, -8.0], [8.0, 30.0]] {
        parts.push(bench(cfg, x0, x1, -7.0, z, 3.6, 2.4));
        // backrest
        parts.push(bx(x0, x1, -8.2, -8.2 + bt, z + 3.59, z + 7.0));
    }
    union(&parts)
}

/// Pediment relief (front face y = yf, proud toward -y): the scales of justice - a post on a
/// stepped foot, a beam with ball ends, chains as slim triangles and two pans - between two
/// laurel sprigs.
fn scales_relief(cfg: &Cfg, zb: f64, yf: f64) -> Manifold {
    let kw = cfg.pick(0.8, 1.3);
    let (y0, y1) = (yf - cfg.pick(1.0, 1.3), yf - cfg.pick(0.4, 1.0));
    let zc = zb + 3.0;
    let mut parts = vec![
        bx(-2.2, 2.2, y0, yf + 0.3, zc - 1.0, zc),
        bx(-1.3, 1.3, y0, yf + 0.3, zc - 0.01, zc + 0.8),
        bx(-kw / 2.0, kw / 2.0, y0, yf + 0.3, zc + 0.79, zc + 9.0),
        bx(-6.0, 6.0, y0, yf + 0.3, zc + 7.6, zc + 7.6 + kw),
        cyl_y(0.0, zc + 9.4, 0.9, y0, yf + 0.3, cfg.seg(24)),
    ];
    for s in [-1.0, 1.0] {
        let x = s * 5.6;
        parts.push(cyl_y(x, zc + 7.6 + kw / 2.0, 0.8, y0, yf + 0.3, cfg.seg(16)));
        parts.push(xz_prism(
            &[
                [x, zc + 7.7],
                [x - 2.0, zc + 3.2],
                [x - 2.0 + kw, zc + 3.2],
                [x, zc + 7.7 - 1.6],
                [x + 2.0 - kw, zc + 3.2],
                [x + 2.0, zc + 3.2],
            ],
            y1 - 0.2,
            yf + 0.3,
        ));
        parts.push(xz_prism(&[[x - 2.6, zc + 3.3], [x + 2.6, zc + 3.3], [x + 1.6, zc + 1.8], [x - 1.6, zc + 1.8]], y0, yf + 0.3));
        for k in 0..3 {
            let xx = s * (9.5 + k as f64 * 1.9);
            let z = zb + 2.6 + k as f64 * 0.9;
            parts.push(sphere(1.0, cfg.seg(16)).scale(1.2, cfg.pick(0.5, 0.9), 0.65).rotate(0.0, s * 35.0, 0.0).translate(
                xx,
                yf - 0.2,
                z + 0.8,
            ));
        }
        parts.push(bx((s * 9.0).min(s * 14.0), (s * 9.0).max(s * 14.0), y1, yf + 0.3, zb + 2.0, zb + 2.0 + kw));
    }
    let cove = if !cfg.fdm {
        prism(&[[yf + 0.3, zb - 1.0], [yf + 0.3, zb + 0.01], [yf - 1.0, zb + 0.01]], -PX, PX)
    } else {
        bx(-PX, PX, yf - 0.6, yf + 0.3, zb - 1.2, zb + 0.01)
    };
    let cor = union(&[bx(-PX, PX, yf - 1.0, yf + 0.3, zb, zb + 1.4), cove]);
    union(&[parts, vec![cor]].concat())
}

fn court_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let d_ = CY1 - CYW;
    let yc = (CYW + CY1) / 2.0;
    let gw = vec![Opening { kind: "round", u: 0.0, z0: CHW + 6.0, w: 5.0, h: 5.0, ..Opening::default() }];
    let (r, _) = gable_roof(cfg, 2.0 * CX, d_, CHW, rng, 45.0, "slate", 1.2, 0.6, T, "stone", Some(&gw), None, 3.0, None);
    let r = r.translate(0.0, yc, 0.0);
    // portico roof: a gable roof with its ridge along y, pediment to the front, buried in the main roof
    let pdep = yc - CY0;
    let (pr, pinfo) = gable_roof(cfg, pdep, 2.0 * PX, CHW, rng, 45.0, "slate", 0.8, 0.8, T, "none", None, None, 3.0, None);
    let pr = pr.rotate(0.0, 0.0, 90.0).translate(0.0, (CY0 + yc) / 2.0, 0.0);
    let keep = union(&[
        bx(-50.0, 50.0, -50.0, CYW - 0.3, CHW - 5.0, 300.0),
        bx(-50.0, 50.0, CYW - 0.31, CYW + 0.01, CHW - 0.01, 300.0),
        prism(&[[CYW, CHW], [yc, CHW + d_ / 2.0], [yc + 1.0, CHW + d_ / 2.0], [yc + 1.0, 300.0], [CYW, 300.0]], -50.0, 50.0),
    ]);
    let pr = &pr ^ &keep;
    let mut parts = vec![r, pr, scales_relief(cfg, CHW, CY0)];
    let rt = pinfo.ridge_top;
    parts.push(bx(-1.4, 1.4, CY0 - 1.0, CY0 + 2.0, rt - 1.5, rt + 2.6));
    parts.push(sphere(1.6, cfg.seg(24)).translate(0.0, CY0 + 0.5, rt + 3.6));
    // a curb under the slab along the tower cut, so the cut does not leave a 45-degree knife edge
    let yt = TY0 - 0.3;
    // slab underside at the cut
    let zu = CHW + (CY1 - yt);
    parts.push(prism(&[[yt + 0.01, zu - 3.0], [yt + 0.01, zu + 2.0], [yt - 3.0, zu + 2.0], [yt - 3.0, zu]], -TX - 1.5, TX + 1.5));
    let roof = union(&parts);
    diff(&roof, &[bx(-TX - 0.3, TX + 0.3, yt, 60.0, CHW - 10.0, 300.0)])
}

/// Removable belfry and spire on the clock tower, with a plug into the tower's open top.
fn court_spire(cfg: &Cfg) -> Manifold {
    let hi = TX - T - CLEAR;
    let plug = bx(-hi, hi, TYC - hi, TYC + hi, TZ - 3.0, TZ + 0.01);
    let bs = belfry_spire(cfg, TZ, 6.0, 4.4, 9.0, 12.0, 18.0).translate(0.0, TYC, 0.0);
    union(&[bs, plug])
}
