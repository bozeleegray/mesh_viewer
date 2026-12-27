//! Counting House (#217), 2x2. The notes are in `dnd-minis/src/village/capital_civic.py`.
use crate::geom::{modulo, v};
use crate::kits::capital::{ashlar_face, bench, chest, cornice, faced_shell, fluted_column, plate, stool, table, xz_prism, ZG};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{
    arange, bx, cyl, cyl_x, cyl_y, diff, linspace_open, make_room, minmax, prism, rod, sphere, union, Opening, T,
};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// half width
const BX: f64 = 23.4;
/// front face of the banking hall
const BYW: f64 = -12.0;
/// podium (stylobate and hall floor) top
const BZS: f64 = 5.0;
/// wall and entablature top
const BHW: f64 = 40.0;
/// portico entablature front, back face
const BY1: f64 = 23.4;
const FACES: [&str; 4] = ["front", "right", "back", "left"];
/// portico entablature front, back face
const BY0: f64 = -24.0;
const COL_X: [f64; 4] = [-16.5, -5.5, 5.5, 16.5];
const COL_Y: f64 = -21.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(217);
    let mut pieces = vec![("base", bank_base(cfg, &mut rng)), ("roof", bank_roof(cfg, &mut rng))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Two extra iron bars in a window opening (face-local), beside the dressing's mullion.
fn barred(cfg: &Cfg, o: &Opening) -> Manifold {
    let bw = cfg.pick(0.7, 1.1);
    let (u_, z0, w, h) = (o.u, o.z0, o.w, o.h);
    union(
        &[u_ - w / 4.0 - 0.1, u_ + w / 4.0 + 0.1]
            .into_iter()
            .map(|x| bx(x - bw / 2.0, x + bw / 2.0, T / 2.0 - 0.5, T / 2.0 + 0.5, z0, z0 + h))
            .collect::<Vec<_>>(),
    )
}

/// Ledger case against the wall y = yw (case toward -y): carcass, shelves of thick bound
/// ledgers standing upright with the odd flat stack, a cornice board.
fn ledger_case(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64, h: f64, rng: &mut Rng, depth: f64, shelves: i64) -> Manifold {
    let ft = cfg.pick(0.8, 1.2);
    let ya = yw - depth;
    let case = bx(x0, x1, ya, yw + 0.01, z - 0.4, z + h);
    let pitch = (h - 1.2) / shelves as f64;
    let (mut cuts, mut books) = (Vec::new(), Vec::new());
    for k in 0..shelves {
        let zb = z + 0.6 + k as f64 * pitch;
        let zt = zb + pitch - ft;
        cuts.push(bx(x0 + ft, x1 - ft, ya - 0.5, yw - 0.6, zb, zt));
        let mut x = x0 + ft + 0.2;
        while x < x1 - ft - 1.4 {
            let w = if !cfg.fdm { rng.uniform(1.2, 1.8) } else { rng.uniform(1.6, 2.2) };
            // flat stack of three
            if rng.unit() < 0.15 && !cfg.fdm {
                books.push(bx(x, (x + 2.4).min(x1 - ft), ya + 0.3, yw - 0.7, zb - 0.01, zb + 1.8));
                x += 2.6;
                continue;
            }
            // FDM: up to the shelf
            let hh = if !cfg.fdm { (zt - zb) * rng.uniform(0.7, 0.92) } else { zt - zb + 0.01 };
            books.push(bx(x, (x + w - 0.2).min(x1 - ft), ya + 0.3, yw - 0.7, zb - 0.01, zb + hh));
            x += w;
        }
    }
    let cor = bx(x0 - 0.4, x1 + 0.4, ya - 0.5, yw + 0.01, z + h - 0.01, z + h + cfg.pick(0.8, 1.3));
    union(&[vec![diff(&case, &cuts), cor], books].concat())
}

/// Tied coin sack: a squat body, a gathered neck and a tie ring.
fn coin_sack(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let nr = cfg.pick(0.45, 0.6);
    let body = sphere(r, cfg.seg(24)).scale(1.0, 1.0, 0.85).translate(x, y, z + 0.8 * r);
    let neck = cyl(x, y, z + 1.4 * r, nr, 0.7 * r + 0.3, cfg.seg(12));
    let tie = cyl(x, y, z + 1.5 * r + 0.1, nr + 0.25, 0.4, cfg.seg(16));
    // FDM: no overhanging tie ring
    union(&[vec![body, neck], if cfg.fdm { Vec::new() } else { vec![tie] }].concat())
}

/// Pigeonhole rack against a wall at x = xw (rack toward -x): three rows of two niches, each
/// holding a small coin sack.
fn sack_rack(cfg: &Cfg, xw: f64, y0: f64, y1: f64, z: f64, h: f64, depth: f64) -> Manifold {
    let ft = cfg.pick(0.8, 1.2);
    let case = bx(xw - depth, xw + 0.01, y0, y1, z - 0.4, z + h);
    let (rows, cols) = (3, 1);
    let ph = (h - ft) / rows as f64;
    let pw = (y1 - y0 - ft) / cols as f64;
    let (mut cuts, mut sacks) = (Vec::new(), Vec::new());
    for i in 0..rows {
        for j in 0..cols {
            let (za, zb) = (z + ft + i as f64 * ph, z + (i as f64 + 1.0) * ph);
            let (ya, yb) = (y0 + ft + j as f64 * pw, y0 + (j as f64 + 1.0) * pw);
            cuts.push(bx(xw - depth - 1.0, xw - 0.6, ya, yb, za, zb));
            sacks.push(coin_sack(cfg, xw - depth / 2.0 - 0.3, (ya + yb) / 2.0, za - 0.1, ((yb - ya) / 2.0 - 0.2).min(0.8)));
        }
    }
    let cap = bx(xw - depth - 0.4, xw + 0.01, y0 - 0.4, y1 + 0.4, z + h - 0.01, z + h + cfg.pick(0.8, 1.3));
    union(&[vec![diff(&case, &cuts), cap], sacks].concat())
}

/// Strongroom in the back-left of the hall: thick walls, a round door frame and the round vault
/// door swung open on its hinge block (locking bolts round the rim, a spoked wheel), with coin
/// stacks, ingots, a chest, coin sacks and a pigeonhole rack of sacks inside.
fn vault(cfg: &Cfg) -> Manifold {
    // inner side wall face to the strongroom's own side wall
    let (x0, x1) = (-BX + T, 1.0);
    // strongroom front wall face, back wall face
    let (yf, yb) = (10.4, BY1 - T);
    let zt = BZS + 22.0;
    let tw = 3.0;
    // the open leaf clears the counter's back face (y = 0) by 0.8
    let (cx, cz, r) = (-9.0, BZS + 8.5, 4.5);
    let wall = union(&[bx(x0 - 0.01, x1, yf, yf + tw, BZS - 0.01, zt), bx(x1 - tw, x1, yf, yb + 0.01, BZS - 0.01, zt)]);
    let seg = cfg.seg(64);
    let frame = cyl_y(cx, cz, r + 1.8, yf - 0.8, yf + 0.01, seg);
    let wall = diff(&union(&[wall, frame]), &[cyl_y(cx, cz, r, yf - 2.0, yf + tw + 1.0, seg)]);
    let bolts = linspace_open(0.0, 2.0 * PI, 12)
        .map(|a| cyl_y(cx + (r + 1.0) * a.cos(), cz + (r + 1.0) * a.sin(), 0.7, yf - 1.2, yf - 0.79, cfg.seg(16)))
        .collect::<Vec<_>>();
    // the door: a disc r - 0.2 thick 2.0, swung 90 degrees open toward -y about a hinge at x = cx + r + 1.4
    let hx = cx + r + 1.4;
    let dt = 2.0;
    let dy = yf - 1.0 - (r - 0.2);
    let leaf = cyl_x(dy, cz, r - 0.2, hx - dt, hx, seg);
    let br = cfg.pick(0.55, 0.65);
    let lbolts = linspace_open(0.0, 2.0 * PI, 10)
        .filter(|&a| a.cos() > -0.6)
        .map(|a| {
            rod(
                v(hx - dt / 2.0, dy + (r - 0.6) * a.cos(), cz + (r - 0.6) * a.sin()),
                v(hx - dt / 2.0, dy + (r + 0.6) * a.cos(), cz + (r + 0.6) * a.sin()),
                br,
                cfg.seg(12),
            )
        })
        .collect::<Vec<_>>();
    let hinge = bx(hx - 0.2, hx + 1.4, yf - 1.6, yf + 0.01, cz - 4.0, cz + 4.0);
    let knuckles = [-3.5, 1.5].into_iter().map(|dz| cyl(hx + 0.6, yf - 1.6, cz + dz, 0.9, 2.0, cfg.seg(16))).collect::<Vec<_>>();
    let arm = bx(hx - 0.5, hx + 0.8, yf - 2.5, yf - 0.8, cz - 1.0, cz + 1.0);
    let (wr0, wr1) = (2.6, 2.6 - cfg.pick(0.7, 1.0));
    let ww = cfg.pick(0.7, 1.0);
    let wheel = &cyl_x(dy, cz, wr0, hx - dt - ww, hx - dt + 0.01, seg) - &cyl_x(dy, cz, wr1, hx - dt - 2.0, hx - dt + 0.5, seg);
    let spokes = [0.0, 60.0, 120.0]
        .into_iter()
        .map(|a| {
            bx(hx - dt - ww, hx - dt + 0.01, -ww / 2.0, ww / 2.0, -wr0 + 0.2, wr0 - 0.2)
                .rotate(a, 0.0, 0.0)
                .translate(0.0, dy, cz)
        })
        .collect::<Vec<_>>();
    let hub = cyl_x(dy, cz, 1.0, hx - dt - ww - 0.4, hx - dt + 0.01, cfg.seg(24));
    let mut inside: Vec<Manifold> = Vec::new();
    for (k, [x, y]) in [[-18.0, 15.0], [-15.5, 15.5], [-18.0, 18.5], [-15.5, 19.2], [-13.0, 19.5]].into_iter().enumerate() {
        inside.push(cyl(x, y, BZS - 0.01, 1.1, 1.6 + 0.7 * modulo(k as f64, 3.0), cfg.seg(24)));
    }
    for k in 0..3 {
        inside.push(if k < 2 {
            bx(-11.0, -7.0, 18.0 + k as f64 * 0.01, 20.0, BZS - 0.01 + k as f64 * 1.0, BZS + 1.0 + k as f64 * 1.0)
        } else {
            bx(-10.4, -7.6, 18.3, 19.7, BZS + 1.99, BZS + 2.9)
        });
    }
    inside.push(chest(cfg, -6.0, -1.0, yb - 3.6, yb, BZS, 3.6));
    for [x, y] in [[-10.5, 14.8], [-8.4, 15.1], [-9.6, 16.8]] {
        inside.push(coin_sack(cfg, x, y, BZS, 1.1));
    }
    inside.push(sack_rack(cfg, x1 - tw, yf + tw + 0.2, yb - 4.4, BZS, 13.0, 2.6));
    union(&[vec![wall, leaf, hinge, arm, wheel, hub], bolts, lbolts, knuckles, spokes, inside].concat())
}

fn bank_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![plate(cfg, 25.4, 25.4, rng, 4.0)];
    // podium under the portico, three front steps
    parts.push(bx(-BX, BX, -23.0, BYW + 0.01, ZG - 0.4, BZS));
    for k in 0..3 {
        parts.push(bx(-BX + 2.0, BX - 2.0, -23.0 - (3.0 - k as f64) * 0.75, -22.99, ZG - 0.4, ZG + (k as f64 + 1.0) * 1.0));
    }
    let slot = parts.len() - 4;
    parts[slot] = diff(&parts[slot], &flag_joints(cfg, -BX + 0.5, BX - 0.5, -22.5, BYW - 0.5, BZS, rng, 4.2, &[]));
    // banking hall
    let wo = |u_: f64, z0: f64| Opening { kind: "window", u: u_, z0: z0, w: 5.0, h: 13.0, ..Opening::default() };
    let ops = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: 0.0, z0: BZS, w: 9.0, h: 30.0, leaf: "both", ..Opening::default() },
                wo(-14.5, BZS + 10.0),
                wo(14.5, BZS + 10.0),
            ],
        ),
        ("right", vec![wo(-8.0, BZS + 10.0), wo(9.0, BZS + 10.0)]),
        ("left", vec![wo(8.0, BZS + 10.0), wo(-9.0, BZS + 10.0)]),
        ("back", vec![wo(10.0, BZS + 10.0)]),
    ];
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, BZS, BHW - 4.0, rng, i.rem_euclid(2), true);
    let hall = faced_shell(cfg, -BX, BX, BYW, BY1, ZG - 0.4, BHW, BZS, &ops, Some(&tex), rng, &FACES, "stone");
    let hall = diff(&hall, &flag_joints(cfg, -BX + T, BX - T, BYW + T, BY1 - T, BZS, rng, 3.2, &[]));
    // notches in the hall's front wall top for the roof's lip rails (they run the full roof depth)
    let hall = diff(
        &hall,
        &[-1.0, 1.0]
            .into_iter()
            .map(|s| {
                bx(
                    if s > 0.0 { s * (BX - T - 2.2) } else { -BX + T - 0.01 },
                    if s > 0.0 { BX - T + 0.01 } else { -(BX - T - 2.2) },
                    BYW - 1.0,
                    BYW + T + 1.0,
                    BHW - 3.4,
                    BHW + 1.0,
                )
            })
            .collect::<Vec<_>>(),
    );
    parts.push(hall);
    for &(f, ref fo) in &ops {
        for o in fo {
            if o.kind == "window" {
                parts.push(face_xf(&barred(cfg, o), f, -BX, BX, BYW, BY1));
            }
        }
    }
    // entablature ring over the portico: front architrave/frieze beam and two side beams
    let zb = BHW - 4.0;
    let mut ent = [
        vec![bx(-BX, BX, BY0, BY0 + T, zb, BHW)],
        [-1.0, 1.0]
            .into_iter()
            .map(|s| {
                bx(s * BX - (if s > 0.0 { T } else { 0.0 }), s * BX + (if s > 0.0 { 0.0 } else { T }), BY0, BYW + 0.01, zb, BHW)
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    let fx = |m: &Manifold| face_xf(m, "front", -BX, BX, BY0, BYW);
    let trig = cfg.pick(0.8, 1.0);
    let tp = cfg.pick(0.5, 1.0);
    // architrave fillet
    ent.push(fx(&bx(-BX, BX, -tp, 0.3, zb + 1.6, zb + 1.6 + cfg.pick(0.6, 1.0))));
    // frieze triglyphs
    for u_ in arange(-BX + 1.6, BX - 1.0, 3.6) {
        ent.push(fx(&bx(u_ - trig / 2.0 - 0.5, u_ + trig / 2.0 + 0.5, -tp - 0.1, 0.3, zb + 2.3, BHW - 0.3)));
    }
    parts.extend(ent);
    for x in COL_X {
        parts.push(fluted_column(cfg, x, COL_Y, BZS - 0.01, zb + 0.01, 1.5));
    }
    // antae at the hall front
    for s in [-1.0, 1.0] {
        parts.push(bx(
            s * BX - (if s > 0.0 { 3.0 } else { 0.0 }),
            s * BX + (if s > 0.0 { 0.0 } else { 3.0 }),
            BYW - 0.8,
            BYW + 0.01,
            BZS - 0.01,
            zb + 0.01,
        ));
    }
    for f in ["right", "back", "left"] {
        let l = if f == "back" { 2.0 * BX } else { BY1 - BYW };
        parts.push(face_xf(
            &cornice(
                -l / 2.0 - (if f == "back" { 1.0 } else { 0.0 }),
                l / 2.0 + (if f == "back" { 1.0 } else { 0.0 }),
                BHW,
                1.0,
                1.4,
            ),
            f,
            -BX,
            BX,
            BYW,
            BY1,
        ));
    }
    for s in [-1.0, 1.0] {
        parts.push(face_xf(
            &cornice(-(BYW - BY0) / 2.0, (BYW - BY0) / 2.0, BHW, 1.0, 1.4),
            if s > 0.0 { "right" } else { "left" },
            -BX,
            BX,
            BY0,
            BYW,
        ));
    }
    // banking hall fittings: teller counter with a grille, a clerk's desk, scales
    let (cy0, cy1) = (-2.4, 0.0);
    parts.push(bx(-BX + T - 0.01, 10.0, cy0, cy1, BZS - 0.01, BZS + 7.0));
    parts.push(bx(-BX + T - 0.01, 10.4, cy0 - 0.4, cy1 + 0.4, BZS + 7.0, BZS + 8.0));
    let gr = cfg.pick(0.4, 0.6);
    for x in arange(-19.0, 9.6, 2.2) {
        if (x + 9.0).abs() < 1.5 || (x - 1.0).abs() < 1.5 {
            // teller windows
            continue;
        }
        parts.push(cyl(x, (cy0 + cy1) / 2.0, BZS + 7.99, gr, 7.02, cfg.seg(12)));
    }
    parts.push(bx(-BX + T - 0.01, 10.4, cy0 + 0.2, cy1 - 0.2, BZS + 15.0, BZS + 16.2));
    parts.push(bx(9.0, 10.4, cy0 + 0.2, cy1 - 0.2, BZS + 7.99, BZS + 15.01));
    parts.push(table(cfg, 15.0, 13.0, BZS, 8.0, 5.0, 7.0));
    parts.push(stool(cfg, 15.0, 9.0, BZS, 4.5));
    // ledger
    parts.push(bx(12.0, 14.5, 12.0, 14.0, BZS + 6.99, BZS + 7.7));
    let sc = vec![
        cyl(-5.0, -1.2, BZS + 7.99, 0.6, 3.6, cfg.seg(16)),
        bx(-7.6, -2.4, -1.7, -0.7, BZS + 11.4, BZS + 12.2),
        cyl(-7.2, -1.2, BZS + 7.99, 1.2, 0.8, cfg.seg(24)),
        cyl(-2.8, -1.2, BZS + 7.99, 1.2, 0.8, cfg.seg(24)),
    ];
    parts.extend(sc);
    // raised panels on the counter's public face, teller stools, a strongbox, ledger cases, a bench
    for x in arange(-18.6, 9.0, 3.9) {
        parts.push(bx(x - 1.5, x + 1.5, cy0 - 0.4, cy0 + 0.01, BZS + 1.2, BZS + 6.0));
    }
    for x in [-9.0, 1.0] {
        parts.push(stool(cfg, x, 2.6, BZS, 4.5));
    }
    parts.push(chest(cfg, -20.0, -15.6, 5.0, 8.0, BZS, 3.2));
    parts.push(ledger_case(cfg, 3.0, 19.6, BY1 - T, BZS, 17.0, rng, 2.6, 4));
    parts.push(bench(cfg, 8.0, 18.0, BYW + T + 0.9, BZS, 3.6, 2.4));
    parts.push(vault(cfg));
    union(&parts)
}

/// Pediment relief on the front gable face (world y = yf, proud toward -y): a coin roundel
/// with a raised ring and a key, flanked by two laurel sprigs; a horizontal cornice on a cove.
fn tympanum(cfg: &Cfg, zb: f64, ztop: f64, yf: f64) -> Manifold {
    let seg = cfg.seg(64);
    let zc = zb + 8.0;
    let rim = cfg.pick(0.8, 1.0);
    let roundel = cyl_y(0.0, zc, 4.2, yf - 0.6, yf + 0.3, seg);
    let ring = &cyl_y(0.0, zc, 4.2, yf - 1.0, yf + 0.3, seg) - &cyl_y(0.0, zc, 4.2 - rim, yf - 2.0, yf + 1.0, seg);
    let kw = cfg.pick(0.8, 1.0);
    let bow = &cyl_y(-1.7, zc, 1.2, yf - 1.0, yf - 0.5, cfg.seg(32)) - &cyl_y(-1.7, zc, 1.2 - kw, yf - 2.0, yf, cfg.seg(32));
    let shaft = bx(-0.6, 2.6, yf - 1.0, yf - 0.5, zc - kw / 2.0, zc + kw / 2.0);
    let bits = [1.0, 2.0].into_iter().map(|x| bx(x, x + kw, yf - 1.0, yf - 0.5, zc - 1.6, zc)).collect::<Vec<_>>();
    let mut leaves: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for k in 0..5 {
            let x = s * (6.0 + k as f64 * 2.4);
            let z = zb + 4.0 + k as f64 * 0.4 * 0.0;
            let lf = sphere(1.0, cfg.seg(16)).scale(1.3, 0.5, 0.7).rotate(0.0, s * 30.0, 0.0).translate(x, yf - 0.2, z + 1.0);
            let lf2 = sphere(1.0, cfg.seg(16)).scale(1.3, 0.5, 0.7).rotate(0.0, -s * 30.0, 0.0).translate(x, yf - 0.2, z - 0.6);
            leaves.extend([lf, lf2]);
        }
        leaves.push(bx(
            (s * 5.0).min(s * 17.0),
            (s * 5.0).max(s * 17.0),
            yf - 0.6,
            yf + 0.3,
            zb + 4.0 - kw / 2.0,
            zb + 4.0 + kw / 2.0,
        ));
    }
    let leaves = leaves.iter().map(|l| l ^ &bx(-BX + 2.0, BX - 2.0, yf - 2.0, yf + 1.0, zb + 0.5, ztop)).collect::<Vec<_>>();
    let cor = union(&[
        bx(-BX, BX, yf - 1.0, yf + 0.3, zb, zb + 1.4),
        prism(&[[yf + 0.3, zb - 1.0], [yf + 0.3, zb + 0.01], [yf - 1.0, zb + 0.01]], -BX, BX),
    ]);
    union(&[vec![roundel, ring, bow, shaft, cor], bits, leaves].concat())
}

/// Rear gable dressing (outer face y = yb, proud toward +y): a horizontal cornice, raking
/// cornices tucked under the slab overhang, and a blind oculus with four keystones.
fn rear_gable(cfg: &Cfg, zb: f64, yb: f64) -> Vec<Manifold> {
    let out = cfg.pick(0.8, 1.0);
    let mut parts = vec![bx(-BX, BX, yb - 0.01, yb + out, zb, zb + 1.4)];
    let hh = 1.6;
    // slab underside over the gable face: z = zb + (BX - |x|)
    for s in [-1.0, 1.0] {
        let pts = vec![[s * BX, zb + 0.2], [0.0, zb + BX + 0.2], [0.0, zb + BX - hh], [s * (BX - hh), zb + 0.2]];
        parts.push(xz_prism(
            &(if s < 0.0 { pts.clone() } else { pts.iter().rev().cloned().collect::<Vec<_>>() }),
            yb - 0.01,
            yb + out,
        ));
    }
    let zc = zb + 9.0;
    let seg = cfg.seg(48);
    let (ro, rim) = (3.4, cfg.pick(0.9, 1.2));
    parts.push(&cyl_y(0.0, zc, ro, yb - 0.01, yb + out, seg) - &cyl_y(0.0, zc, ro - rim, yb - 1.0, yb + 2.0, seg));
    // sunk disc face
    parts.push(cyl_y(0.0, zc, ro - rim + 0.01, yb - 0.01, yb + 0.3, seg));
    for a in [0.0, 90.0, 180.0, 270.0] {
        let k = bx(-0.8, 0.8, yb - 0.01, yb + out + 0.3, ro - rim - 0.2, ro + 0.6).rotate(0.0, a, 0.0);
        parts.push(k.translate(0.0, 0.0, zc));
    }
    parts
}

fn bank_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (dep, wid) = (BY1 - BY0, 2.0 * BX);
    let (r, info) = gable_roof(cfg, dep, wid, BHW, rng, 45.0, "slate", 1.2, 1.0, T, "none", None, None, 3.0, None);
    let yc = (BY0 + BY1) / 2.0;
    let r = r.rotate(0.0, 0.0, 90.0).translate(0.0, yc, 0.0);
    let zr = info.ridge_under;
    let mut parts = vec![r, tympanum(cfg, BHW, zr, BY0)];
    // acroteria: a palmette block and ball at the front apex
    let rt = info.ridge_top;
    parts.push(bx(-1.4, 1.4, BY0 - 1.0, BY0 + 2.0, rt - 1.5, rt + 2.6));
    parts.push(sphere(1.6, cfg.seg(24)).translate(0.0, BY0 + 0.5, rt + 3.6));
    parts.extend(rear_gable(cfg, BHW, BY1));
    // rear apex block and ball
    parts.push(bx(-1.4, 1.4, BY1 - 2.0, BY1 + 1.0, rt - 1.5, rt + 2.6));
    parts.push(sphere(1.6, cfg.seg(24)).translate(0.0, BY1 - 0.5, rt + 3.6));
    // slab top at the eave edge
    let ze = BHW - 1.2 + T / 45.0_f64.to_radians().cos();
    // corner acroteria
    for s in [-1.0, 1.0] {
        for [y0, y1] in [[BY0 - 1.0, BY0 + 1.6], [BY1 - 1.6, BY1 + 1.0]] {
            let [xa, xb] = minmax(s * (BX - 1.6), s * (BX + 1.0));
            parts.push(bx(xa, xb, y0, y1, ze - 0.7, ze + 3.6));
            parts.push(sphere(1.1, cfg.seg(24)).translate(s * (BX - 0.3), (y0 + y1) / 2.0, ze + 4.4));
        }
    }
    union(&parts)
}
