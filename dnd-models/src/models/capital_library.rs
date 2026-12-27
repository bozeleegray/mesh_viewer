//! Royal Library (#218), 3x2. The notes are in `dnd-minis/src/village/capital_civic.py`.
use crate::geom::v;
use crate::kits::capital::{archivolt, ashlar_face, bookcase, cornice, dentils, faced_shell, plate, stool, table, FACES, ZG};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{
    arange, bx, ccw, cyl, cyl_x, cyl_y, diff, face_ops, hull, prism, revolve, rod, section, sphere, union, Opening, T,
};
use crate::kits::village_dome::dome_cap;
use crate::kits::village_walls::{gable_roof, opening_cut};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const WIN_W: f64 = 5.5;
/// wall top
const LHW: f64 = 44.0;
const LX: f64 = 36.6;
const LY0: f64 = -23.0;
const LY1: f64 = 23.0;
/// drum outer radius
const DR: f64 = 13.0;
/// drum wall
const DT: f64 = 2.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(218);
    let base = library_base(cfg, &mut rng);
    let (roof, zt) = library_roof(cfg, &mut rng);
    Ok(Built { pieces: vec![("base", base), ("roof", roof), ("dome", library_dome(cfg, zt))], info: Vec::new() })
}

/// Face-local wall lantern on a pilaster (face at y = -0.7): an iron arm on a 45-degree brace
/// and a lantern with a pyramid cap, let 0.2 mm into the pilaster; proud 2.3 mm at most.
fn bracket_lantern(cfg: &Cfg, u_: f64, zl: f64) -> Manifold {
    let at_ = cfg.pick(0.9, 1.1);
    let arm = bx(u_ - 0.5, u_ + 0.5, -2.0, -0.5, zl + 3.2, zl + 3.2 + at_);
    let brace = prism(&[[-0.5, zl + 1.6], [-0.5, zl + 3.21], [-2.0, zl + 3.21]], u_ - 0.4, u_ + 0.4);
    let mut lan = bx(u_ - 0.9, u_ + 0.9, -2.3, -0.5, zl, zl + 2.4);
    if !cfg.fdm {
        lan = diff(&lan, &[bx(u_ - 0.5, u_ + 0.5, -2.6, -2.0, zl + 0.4, zl + 2.0)]);
    }
    let cap = hull(&[
        bx(u_ - 1.1, u_ + 1.1, -2.3, -0.5, zl + 2.39, zl + cfg.pick(3.0, 3.3)),
        bx(u_ - 0.2, u_ + 0.2, -1.5, -1.1, zl + 3.6, zl + 3.61),
    ]);
    union(&[arm, brace, lan, cap])
}

fn reading_table(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64) -> Manifold {
    let mut parts = vec![table(cfg, x, y, z, w, d, 6.5)];
    // open book
    parts.push(bx(x - 3.0, x - 0.8, y - 1.0, y + 0.6, z + 6.49, z + 7.0));
    // stacked books
    parts.push(bx(x + 1.2, x + 3.2, y - 0.8, y + 1.0, z + 6.49, z + 7.6));
    // candle stick
    parts.push(cyl(x + 0.6, y + 1.2, z + 6.49, 0.6, 2.4, cfg.seg(16)));
    parts.extend([stool(cfg, x - 2.5, y - d / 2.0 - 1.8, z, 4.5), stool(cfg, x + 2.5, y - d / 2.0 - 1.8, z, 4.5)]);
    union(&parts)
}

/// Plan chest against the wall y = y_back (chest toward -y): shallow map drawers marked by
/// grooves, a molded top slab, two rolled maps lying on it.
fn plan_chest(cfg: &Cfg, x0: f64, x1: f64, y_back: f64, z: f64, h: f64, depth: f64) -> Manifold {
    let g = cfg.pick(0.35, 0.5);
    let ya = y_back - depth;
    let body = bx(x0, x1, ya, y_back + 0.01, z - 0.4, z + h);
    let mut cuts = arange(z + 1.6, z + h - 0.6, 1.6)
        .into_iter()
        .map(|zz| bx(x0 + 0.6, x1 - 0.6, ya - 1.0, ya + g, zz - g / 2.0, zz + g / 2.0))
        .collect::<Vec<_>>();
    // two drawer stacks
    cuts.push(bx((x0 + x1) / 2.0 - g / 2.0, (x0 + x1) / 2.0 + g / 2.0, ya - 1.0, ya + g, z + 0.8, z + h - 0.6));
    let top = bx(x0 - 0.4, x1 + 0.4, ya - 0.4, y_back + 0.01, z + h - 0.01, z + h + 1.0);
    let r = cfg.pick(0.7, 0.8);
    let maps = (0..2)
        .map(|k| {
            cyl_x(
                ya + 1.2 + k as f64 * 1.5,
                z + h + 1.0 + r - 0.1,
                r,
                x0 + 1.5 + k as f64 * 2.0,
                x0 + 9.0 + k as f64 * 2.0,
                cfg.seg(16),
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![diff(&body, &cuts), top], maps].concat())
}

/// Scroll rack against the wall y = y_back (rack toward -y): a carcass of square pigeonholes,
/// each holding three scroll ends (two side by side, one on top).
fn scroll_rack(cfg: &Cfg, x0: f64, x1: f64, y_back: f64, z: f64, h: f64, depth: f64) -> Manifold {
    let ft = cfg.pick(0.6, 1.0);
    let r = cfg.pick(0.5, 0.75);
    let ya = y_back - depth;
    let case = bx(x0, x1, ya, y_back + 0.01, z - 0.4, z + h);
    let nw = cfg.pick(2.4, 3.4);
    let cols = ((x1 - x0 - ft) / (nw + ft)).floor() as i64;
    let pw = (x1 - x0 - ft) / cols as f64;
    let rows = ((h - ft) / (nw + ft)).floor() as i64;
    let ph = (h - ft) / rows as f64;
    let (mut cuts, mut rolls) = (Vec::new(), Vec::new());
    for i in 0..rows {
        for j in 0..cols {
            let (xa, xb) = (x0 + ft + j as f64 * pw, x0 + (j as f64 + 1.0) * pw);
            let (za, zb) = (z + ft + i as f64 * ph, z + (i as f64 + 1.0) * ph);
            cuts.push(bx(xa, xb, ya - 1.0, y_back - 0.6, za, zb));
            let cx = (xa + xb) / 2.0;
            for [dx, dz] in [[-r - 0.05, r - 0.05], [r + 0.05, r - 0.05], [0.0, 2.6 * r]] {
                rolls.push(cyl_y(cx + dx, za + dz, r, ya + 0.2, y_back - 0.5, cfg.seg(12)));
            }
        }
    }
    union(&[vec![diff(&case, &cuts)], rolls].concat())
}

/// Library ladder leaning on a bookcase front (y = y_rest): two rails from the floor, foot
/// out toward -y, tops let into the case, round rungs every 2.4 mm.
fn library_ladder(cfg: &Cfg, x: f64, y_rest: f64, z: f64, ztop: f64, w: f64, foot: f64) -> Manifold {
    let rr = cfg.pick(0.45, 0.65);
    let rg = cfg.pick(0.35, 0.55);
    let (y0, y1) = (y_rest - foot, y_rest + 0.3);
    let rails = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + s * w / 2.0, y0, z - 0.3), v(x + s * w / 2.0, y1, ztop), rr, cfg.seg(12)))
        .collect::<Vec<_>>();
    let mut rungs: Vec<Manifold> = Vec::new();
    for zz in arange(z + 2.0, ztop - 1.0, 2.4) {
        let yy = y0 + (y1 - y0) * (zz - z + 0.3) / (ztop - z + 0.3);
        rungs.push(cyl_x(yy, zz, rg, x - w / 2.0, x + w / 2.0, cfg.seg(12)));
    }
    union(&[rails, rungs].concat())
}

/// Terrestrial globe on a turned stand: foot, post, cradle, a sphere (r 2.2) and, in resin,
/// a meridian ring.
fn globe(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let pr = cfg.pick(0.6, 0.8);
    let mut parts = vec![
        cyl(x, y, z - 0.01, 1.8, 0.6, cfg.seg(24)),
        cyl(x, y, z + 0.59, pr, 4.22, cfg.seg(16)),
        cyl(x, y, z + 4.8, 1.4, 0.6, cfg.seg(24)),
        sphere(2.2, cfg.seg(32)).translate(x, y, z + 7.4),
    ];
    if !cfg.fdm {
        parts.push(
            &cyl_y(x, z + 7.4, 3.0, y - 0.3, y + 0.3, cfg.seg(48)) - &cyl_y(x, z + 7.4, 2.4, y - 1.0, y + 1.0, cfg.seg(48)),
        );
    }
    union(&parts)
}

/// Reading lectern facing -y: foot, square post, a sloping desk with a lip and an open book.
fn lectern(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let pw = cfg.pick(1.0, 1.2);
    let lt = cfg.pick(0.6, 1.0);
    let parts = vec![
        bx(x - 1.6, x + 1.6, y - 1.0, y + 1.0, z - 0.4, z + 0.6),
        bx(x - pw / 2.0, x + pw / 2.0, y - pw / 2.0, y + pw / 2.0, z + 0.59, z + 7.1),
    ];
    let desk =
        prism(&[[y - 1.4, z + 7.0], [y + 1.4, z + 7.0], [y + 1.4, z + 8.6 + lt], [y - 1.4, z + 7.0 + lt]], x - 1.8, x + 1.8);
    let lip = bx(x - 1.8, x + 1.8, y - 1.6, y - 1.0, z + 6.6, z + 7.4 + lt);
    let book = prism(
        &[
            [y - 1.0, z + 7.0 + lt - 0.2],
            [y + 1.1, z + 8.5 + lt - 0.2],
            [y + 1.1, z + 8.5 + lt + 0.4],
            [y - 1.0, z + 7.0 + lt + 0.4],
        ],
        x - 1.5,
        x + 1.5,
    );
    union(&[vec![desk, lip, book], parts].concat())
}

fn library_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![plate(cfg, 38.1, 25.4, rng, 4.0)];
    let wa = |u_: f64| Opening { kind: "arch", u: u_, z0: ZG + 8.0, w: WIN_W, h: 26.0, ..Opening::default() };
    let ops = vec![
        (
            "front",
            vec![
                Opening { kind: "arch_door", u: 0.0, z0: ZG, w: 10.0, h: 31.0, leaf: "both", ..Opening::default() },
                wa(-13.5),
                wa(-24.0),
                wa(13.5),
                wa(24.0),
            ],
        ),
        ("back", [-24.0, -12.0, 0.0, 12.0, 24.0].into_iter().map(|u_| wa(u_)).collect::<Vec<_>>()),
        ("right", [-11.0, 11.0].into_iter().map(|u_| wa(u_)).collect::<Vec<_>>()),
        ("left", [-11.0, 11.0].into_iter().map(|u_| wa(u_)).collect::<Vec<_>>()),
    ];
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, ZG, LHW - 3.0, rng, i.rem_euclid(2), true);
    let hall = faced_shell(cfg, -LX, LX, LY0, LY1, ZG - 0.4, LHW, ZG, &ops, Some(&tex), rng, &FACES, "civic");
    parts.push(diff(&hall, &flag_joints(cfg, -LX + T, LX - T, LY0 + T, LY1 - T, ZG, rng, 4.0, &[])));
    for f in FACES {
        let l = if matches!(f, "front" | "back") { 2.0 * LX } else { LY1 - LY0 };
        let xf = |m: &Manifold, f: &str| face_xf(m, f, -LX, LX, LY0, LY1);
        parts.push(xf(&cornice(-l / 2.0 - 1.2, l / 2.0 + 1.2, LHW, 1.2, 1.5), f));
        // as the courthouse tower
        if !cfg.fdm {
            parts.push(xf(&dentils(cfg, -l / 2.0, l / 2.0, LHW - 1.5 - 1.2, 0.9, 1.1), f));
        }
        // plinth band
        parts.push(xf(&cornice(-l / 2.0 - 0.8, l / 2.0 + 0.8, ZG + 6.0, 0.8, 1.2), f));
        for o in face_ops(&ops, f) {
            parts.push(xf(&archivolt(cfg, o.u, o.z0 + o.h - o.w / 2.0, o.w, 1.1, true), f));
        }
    }
    // entrance: two pilasters and a tablet over the door
    let fx = |m: &Manifold| face_xf(m, "front", -LX, LX, LY0, LY1);
    for u_ in [-7.6, 7.6] {
        parts.push(fx(&bx(u_ - 1.3, u_ + 1.3, -0.7, 0.3, ZG + 6.0, LHW - 4.0)));
    }
    parts.push(fx(&(&bx(-5.5, 5.5, -0.8, 0.3, ZG + 34.0, ZG + 38.0) - &bx(-4.7, 4.7, -2.0, -0.4, ZG + 34.8, ZG + 37.2))));
    parts.push(fx(&union(
        &arange(-3.6, 4.0, 1.2)
            .into_iter()
            .map(|u_| bx(u_ - 0.4, u_ + 0.4, -0.7, -0.2, ZG + 35.4, ZG + 36.6))
            .collect::<Vec<_>>(),
    )));
    // bookcases along the walls between the windows
    let (yi0, yi1) = (LY0 + T, LY1 - T);
    let xi = LX - T;
    let z = ZG;
    for [x0, x1] in [[-xi, -27.5], [-20.5, -17.0], [-7.0, -5.0], [5.0, 7.0], [17.0, 20.5], [27.5, xi]] {
        if x1 - x0 > 3.0 {
            parts.push(bookcase(cfg, x0, x1, yi1, z, 20.0, 1.0, 2.6, 4, rng));
        }
    }
    for [x0, x1] in [[-xi, -27.5], [-20.5, -17.5], [17.5, 20.5], [27.5, xi]] {
        parts.push(bookcase(cfg, x0, x1, yi0, z, 20.0, -1.0, 2.6, 4, rng));
    }
    // freestanding cases, back to back, in two bays
    for xc in [-24.0, 24.0] {
        for s in [-1.0, 1.0] {
            parts.push(bookcase(cfg, xc - 4.5, xc + 4.5, 3.0 * 0.0 + 0.0, z, 16.0, s, 2.4, 4, rng));
        }
    }
    // reading tables and the round reading desk under the dome
    for [x, y] in [[-12.0, -12.0], [12.0, -12.0], [-12.0, 12.0], [12.0, 12.0]] {
        parts.push(reading_table(cfg, x, y, z, 9.0, 4.0));
    }
    // side walls between the windows: a plan chest of map drawers on the left, a scroll rack on the right
    parts.push(plan_chest(cfg, -7.4, 7.4, xi, z, 9.0, 3.2).rotate(0.0, 0.0, 90.0));
    parts.push(scroll_rack(cfg, -7.4, 7.4, xi, z, 20.0, 2.6).rotate(0.0, 0.0, -90.0));
    // on the back corner case
    parts.push(library_ladder(cfg, 30.6, yi1 - 2.6, z, 19.4, 2.0, 4.4));
    parts.push(globe(cfg, -30.0, -11.0, z));
    parts.push(lectern(cfg, 0.0, 17.0, z));
    for u_ in [-7.6, 7.6] {
        parts.push(fx(&bracket_lantern(cfg, u_, ZG + 22.0)));
    }
    let ring = &cyl(0.0, 0.0, z - 0.4, 6.0, 7.4, cfg.seg(64)) - &cyl(0.0, 0.0, z - 1.0, 3.6, 10.0, cfg.seg(64));
    let top = &cyl(0.0, 0.0, z + 6.9, 6.6, 0.9, cfg.seg(64)) - &cyl(0.0, 0.0, z + 6.0, 3.0, 3.0, cfg.seg(64));
    parts.extend([
        ring,
        top,
        cyl(0.0, 0.0, z - 0.4, 1.8, 9.0, cfg.seg(24)),
        bx(-5.0, -3.0, -1.0, 1.0, z + 7.79, z + 8.6),
        bx(3.4, 5.2, -0.8, 1.2, z + 7.79, z + 9.2),
    ]);
    parts.push(cyl(0.0, 0.0, z + 8.59, 0.8, 2.0, cfg.seg(16)));
    union(&parts)
}

fn library_roof(cfg: &Cfg, rng: &mut Rng) -> (Manifold, f64) {
    let d_ = LY1 - LY0;
    let gw = vec![Opening { kind: "round", u: 0.0, z0: LHW + 6.0, w: 5.0, h: 5.0, ..Opening::default() }];
    let (r, info) = gable_roof(cfg, 2.0 * LX, d_, LHW, rng, 45.0, "slate", 1.2, 0.6, T, "stone", Some(&gw), None, 3.0, None);
    let hw = d_ / 2.0;
    let above = prism(
        &[[-hw - 3.0, LHW - 3.0], [0.0, LHW + hw], [hw + 3.0, LHW - 3.0], [hw + 3.0, LHW + 200.0], [-hw - 3.0, LHW + 200.0]],
        -DR - 2.0,
        DR + 2.0,
    );
    // drum top
    let zt = info.ridge_top + 7.0;
    let seg = cfg.seg(96);
    let drum = &cyl(0.0, 0.0, LHW, DR, zt - LHW, seg) ^ &above;
    // drum windows: eight arched openings with sills, pilasters between, a cornice ring on a cove
    let zw = info.ridge_top - 1.0;
    let (aw, ah) = (3.4, 6.5);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for k in 0..8 {
        let a = 22.5 + 45.0 * k as f64;
        let c = opening_cut(cfg, &Opening { kind: "arch", u: 0.0, z0: zw, w: aw, h: ah, ..Opening::default() }, DT)
            .translate(0.0, -DR, 0.0)
            .rotate(0.0, 0.0, a);
        cuts.push(c);
        adds.push(bx(-aw / 2.0 - 0.5, aw / 2.0 + 0.5, -DR - 0.8, -DR + 0.6, zw - 0.8, zw).rotate(0.0, 0.0, a));
        adds.push(bx(-1.0, 1.0, -DR - 0.7, -DR + 0.6, zw - 3.0, zt - 1.6).rotate(0.0, 0.0, a + 22.5));
    }
    let band = revolve(
        &section(&ccw(&[[DR - 0.5, zt - 2.6], [DR, zt - 2.6], [DR + 1.0, zt - 1.6], [DR + 1.0, zt], [DR - 0.5, zt]])),
        seg,
    );
    let drum = diff(
        &union(&[vec![drum], adds, vec![band]].concat()),
        &[cuts, vec![cyl(0.0, 0.0, LHW - 10.0, DR - DT, 300.0, seg)]].concat(),
    );
    let roof = diff(&r, &[cyl(0.0, 0.0, LHW - 10.0, DR - DT, 300.0, seg)]);
    (union(&[roof, drum]), zt)
}

/// Removable dome on the drum, from the dome kit (#137): plug into the drum bore, 45-degree
/// foot flare, hemisphere with eight ribs, an open lantern with a cap, ball and spike.
fn library_dome(cfg: &Cfg, zt: f64) -> Manifold {
    dome_cap(cfg, 0.0, 0.0, zt, DR - DT, DR + 0.8, 8, 3.2, 6.0, 3.0)
}
