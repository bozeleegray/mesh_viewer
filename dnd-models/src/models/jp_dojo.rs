//! Japan-Inspired Village (#230): Training Hall (#247, `jp_dojo`, 3x2).
//!
//! A long timber-and-plaster martial training hall on a dressed-stone footing, under a removable tiled
//! hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof, #136). The front opens
//! through a wide doorway whose two sliding lattice panels stand slid aside, under a name board; a plank
//! veranda with a stone step runs along the front. Inside: a polished plank floor, a raised dais across
//! the back with an edge beam, a small wall shrine shelf, a hanging scroll, a drum on a stand and two
//! cushions; a rack of practice spears standing on the left wall, a wall rack of wooden practice swords
//! on three levels on the right wall, and a low bench. Outside: packed-earth yard, a training post
//! bound with rope and a water barrel. Two pieces: walls (with plate, veranda and interior) and roof.
//! Original design; not a copy of a specific building.
use crate::geom::v;
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cyl_y, diff, face_ops, linspace_open, minmax, on_face, prism, rod, sign, sphere, union, DRESS,
    FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture, shoji_panel};
use crate::kits::village_walls::{floorboards, shell};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// hall shell
const W: f64 = 58.0;
/// hall shell
const D: f64 = 32.0;
/// plate half sizes
const HX: f64 = 37.8;
/// plate half sizes
const HY: f64 = 25.1;
/// hall center (veranda and yard to the front)
const CX: f64 = 0.0;
/// hall center (veranda and yard to the front)
const CY: f64 = 3.0;
/// hall shell
const HW: f64 = 42.0;
/// front doorway width
const DW: f64 = 22.0;
/// dais depth at the back
const DAIS: f64 = 7.0;
/// dais height above the floor
const Z_DAIS: f64 = 2.6;
const OE: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    Ok(Built { pieces: vec![("walls", walls(cfg)), ("roof", roof(cfg))], info: Vec::new() })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.0, 1.6)
}

/// Face-local doorway screens (detail pass #563): four narrower lattice panels, two each side, slid
/// aside and stacked face to face on an inner and an outer track
/// so together they cover 6.6 mm of wall each side instead of 11.5 mm.
fn panels(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    let pw = DW / 4.0 + 0.5;
    let x0 = DW / 2.0 + 1.7;
    let inner = shoji_panel(cfg, x0, x0 + pw, z0, z1, pw + 2.0);
    // face to face
    let outer = shoji_panel(cfg, x0 - 0.6, x0 - 0.6 + pw, z0, z1, 0.5).translate(0.0, cfg.pick(-1.15, -1.45), 0.0);
    // shared sill
    let right = union(&[inner, outer, bx(x0 - 0.6, x0 + pw, cfg.pick(-2.4, -3.0), 0.05, z0, z0 + 1.0)]);
    let left = right.mirror([1.0, 0.0, 0.0]);
    union(&[left, right])
}

/// Face-local plank name board over the doorway with a raised frame and four raised marks.
fn name_board(cfg: &Cfg, z: f64) -> Manifold {
    let st = cfg.fdm_min(1.0, 1.2);
    let b = bx(-7.0, 7.0, -st - 0.6, -0.6 + 0.05, z, z + 4.2);
    let b = &b + &bx(-7.0, 7.0, -0.65, 0.05, z + 0.6, z + 3.6);
    let inset = bx(-6.2, 6.2, -st - 0.7, -st - 0.6 + cfg.pick(0.3, 0.45), z + 0.7, z + 3.5);
    let mut marks = (0..4)
        .map(|k| {
            bx(-5.0 + 2.8 * k as f64, -3.6 + 2.8 * k as f64, -st - 0.7, -st - 0.6 + cfg.pick(0.3, 0.45) + 0.05, z + 1.1, z + 3.1)
        })
        .collect::<Vec<_>>();
    // #563: no inset frame in FDM (its 0.8 mm border read thin)
    if cfg.fdm {
        marks = (0..4)
            .map(|k| bx(-5.0 + 2.8 * k as f64, -3.6 + 2.8 * k as f64, -st - 1.2, -st - 0.6 + 0.05, z + 1.1, z + 3.1))
            .collect::<Vec<_>>();
        return union(&[vec![b.clone()], marks.clone()].concat());
    }
    union(&[vec![&b - &inset], marks].concat())
}

/// Barrel drum on a low wooden stand with a stick resting on top.
fn drum(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|sx| bx(x + sx * 2.6 - 0.5, x + sx * 2.6 + 0.5, y - 2.2, y + 2.2, z0 - 0.1, z0 + 3.8))
        .collect::<Vec<_>>();
    let cradle = bx(x - 3.1, x + 3.1, y - 2.2, y + 2.2, z0 + 2.4, z0 + 3.4);
    let body = &cyl_y(x, z0 + 6.2, 3.0, y - 2.0, y + 2.0, cfg.seg(40)) + &cyl_y(x, z0 + 6.2, 3.3, y - 0.8, y + 0.8, cfg.seg(40));
    let heads =
        [y - 2.0, y + 2.0].into_iter().map(|yy| cyl_y(x, z0 + 6.2, 3.15, yy - 0.3, yy + 0.3, cfg.seg(40))).collect::<Vec<_>>();
    let studs = {
        let mut list = Vec::new();
        for yy in [y - 1.6, y + 1.6] {
            for a in linspace_open(0.0, 2.0 * PI, 10) {
                list.push(sphere(if !cfg.fdm { 0.4 } else { 0.55 }, 12).translate(
                    x + 3.15 * a.cos(),
                    yy,
                    z0 + 6.2 + 3.15 * a.sin(),
                ));
            }
        }
        list
    };
    let stick = rod(v(x - 2.0, y - 0.3, z0 + 9.6), v(x + 2.6, y + 0.4, z0 + 9.3), cfg.r_haft(0.45), cfg.seg(24));
    union(&[legs, vec![cradle, body, stick], heads, studs].concat())
}

/// Free-standing rack against the left wall (x = wall inner face): base board with sockets,
/// top rail on two posts, five practice spears standing in it.
fn spear_rack(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let xr = x + 2.0;
    let base = bx(x, x + 3.6, y0, y1, z0 - 0.1, z0 + 1.4);
    let posts = [y0 + 0.7, y1 - 0.7].into_iter().map(|y| bx(x, x + 1.4, y - 0.7, y + 0.7, z0, z0 + 25.0)).collect::<Vec<_>>();
    let rail = bx(x, x + 3.6, y0, y1, z0 + 21.0, z0 + 22.4);
    let rs = cfg.r_haft(0.5);
    let mut spears: Vec<Manifold> = Vec::new();
    let n = 5;
    for k in 0..n {
        let y = y0 + 2.2 + k as f64 * (y1 - y0 - 4.4) / (n as f64 - 1.0);
        spears.push(cyl(xr, y, z0 + 1.0, rs, 28.0, 12));
        // blunt wooden tip (FDM 0.65, #563)
        spears.push(cone(xr, y, z0 + 29.0, rs, if !cfg.fdm { 0.25 } else { 0.65 }, 2.6, 12));
        // binding
        spears.push(cyl(xr, y, z0 + 24.0, rs + cfg.pick(0.35, 0.3), 1.0, 12));
    }
    union(&[vec![base, rail], posts, spears].concat())
}

/// Wall rack on the right wall (x = wall inner face): two uprights with pegs on three levels,
/// a wooden practice sword (grip, guard, curved-back blade) lying across each pair of pegs.
fn sword_rack(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let ups = [y0 + 1.5, y1 - 1.5].into_iter().map(|y| bx(x - 1.4, x, y - 0.8, y + 0.8, z0 + 4.0, z0 + 26.0)).collect::<Vec<_>>();
    let mut parts = ups;
    let rs = cfg.r_haft(0.55);
    for (_, z) in [z0 + 8.0, z0 + 14.5, z0 + 21.0].into_iter().enumerate() {
        for y in [y0 + 1.5, y1 - 1.5] {
            // peg
            parts.push(bx(x - 3.2, x - 1.3, y - 0.5, y + 0.5, z - 1.4, z - 0.4));
            // peg lip
            parts.push(bx(x - 3.2, x - 2.4, y - 0.5, y + 0.5, z - 0.5, z + 0.6));
        }
        let xs = x - 2.2;
        // grip
        let (g0, g1) = (y0 - 0.5, y0 + 4.0);
        parts.push(cyl_y(xs, z, rs + 0.15, g0, g1, 16));
        // guard
        parts.push(cyl_y(xs, z, 1.3, g1, g1 + cfg.fdm_min(0.6, 1.0), 24));
        let blade = cyl_y(xs, z, rs, g1, y1 + 0.5, 16);
        let tip = sphere(rs, 16).translate(xs, y1 + 0.5, z);
        parts.extend([blade, tip]);
    }
    union(&parts)
}

/// Name plaques (#563) on the left wall over the dais: a molded board hung with a row of
/// narrow wooden tags, each with a raised name stroke, the last few hung a step lower.
fn plaques(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let st = cfg.fdm_min(0.6, 1.2);
    let board = bx(x - 0.05, x + st, y0, y1, z0 + 7.0, z0 + 8.4);
    let mut parts = vec![board];
    let n = cfg.choose(6, 5);
    let gp = 0.5;
    let tw = (y1 - y0 - gp * (n as f64 + 1.0)) / n as f64;
    for k in 0..n {
        let ya = y0 + gp + k as f64 * (tw + gp);
        let dz = if k >= n - 2 { 0.8 } else { 0.0 };
        let tag = bx(x - 0.05, x + st, ya, ya + tw, z0 + 0.6 - dz, z0 + 6.6 - dz);
        let stroke = bx(
            x + st - 0.05,
            x + st + cfg.pick(0.3, 0.45),
            ya + tw / 2.0 - 0.25,
            ya + tw / 2.0 + 0.25,
            z0 + 1.6 - dz,
            z0 + 5.6 - dz,
        );
        // FDM: no name strokes
        if cfg.fdm {
            parts.push(tag.clone());
        } else {
            parts.extend([tag, stroke]);
        }
    }
    union(&parts)
}

/// Straw archery target (#563): a bound straw boss (cylinder facing -X) with two ring grooves and
/// a center dot, on an A-frame stand of two splayed legs and a cross bar.
fn target(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let zc = z0 + 6.4;
    let r = 3.4;
    let mut boss = cyl_x(y, zc, r, x - 1.2, x + 1.2, cfg.seg(40));
    let g = cfg.pick(0.35, 0.6);
    for rr in if cfg.fdm { vec![2.0] } else { vec![1.3, 2.5] } {
        boss = &boss
            - &(&cyl_x(y, zc, rr + g / 2.0, x - 1.4, x - 0.9, cfg.seg(40))
                - &cyl_x(y, zc, rr - g / 2.0, x - 1.5, x - 0.8, cfg.seg(40)));
    }
    let dot = cyl_x(y, zc, 0.6, x - 1.5, x - 1.0, 16);
    let bh = cfg.pick(0.3, 0.55);
    let binds = (if !cfg.fdm { vec![x - 0.5, x + 0.5] } else { vec![x] })
        .into_iter()
        .map(|xx| cyl_x(y, zc, r + cfg.pick(0.25, 0.4), xx - bh, xx + bh, cfg.seg(40)))
        .collect::<Vec<_>>();
    let rl = cfg.r_haft(0.55);
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + 0.6, y + s * 3.6, z0 - 0.1), v(x + 0.6, y + s * 1.6, zc - 1.0), rl, 10))
        .collect::<Vec<_>>();
    let back = rod(v(x + 3.4, y, z0 - 0.1), v(x + 1.0, y, zc), rl, 10);
    let bar = cyl_y(x + 0.6, z0 + 2.4, rl, y - 3.0, y + 3.0, 10);
    let feet = [
        [-1.0, 1.0].into_iter().map(|s| cyl(x + 0.6, y + s * 3.6, z0 - 0.1, 0.9, 0.5, 12)).collect::<Vec<_>>(),
        vec![cyl(x + 3.4, y, z0 - 0.1, 0.9, 0.5, 12)],
    ]
    .concat();
    union(&[vec![boss, dot, back, bar], binds, legs, feet].concat())
}

/// Peg rail (#563) on the inner face of the front wall (y = inner face) with three pegs; a training
/// jacket hangs from the outer two (torso, sleeves falling straight, collar band) and a belt from the
/// middle one.
fn clothes_pegs(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64) -> Manifold {
    let st = cfg.fdm_min(1.0, 1.2);
    let mut parts = vec![bx(x0, x1, y - 0.05, y + st, z, z + 1.2)];
    let xs = [x0 + 1.8, (x0 + x1) / 2.0, x1 - 1.8];
    for xp in xs {
        parts.push(cyl_y(xp, z + 0.6, cfg.r_haft(0.5), y + st - 0.1, y + st + 1.8, 10));
    }
    let jt = cfg.fdm_min(0.8, 1.2);
    for xp in [xs[0], xs[2]] {
        // hanging flat against the wall
        let yb = y - 0.05;
        let torso = bx(xp - 1.4, xp + 1.4, yb, yb + jt, z - 7.5, z + 0.2);
        let sleeves = [-1.0, 1.0]
            .into_iter()
            .map(|sx| bx((xp + sx * 1.3).min(xp + sx * 2.5), (xp + sx * 1.3).max(xp + sx * 2.5), yb, yb + jt, z - 5.6, z - 0.4))
            .collect::<Vec<_>>();
        let collar = bx(xp - 0.3, xp + 0.3, yb + jt - 0.05, yb + jt + cfg.pick(0.3, 0.45), z - 3.2, z + 0.2);
        parts.extend([torso, collar]);
        parts.extend(sleeves);
    }
    let belt = bx(xs[1] - cfg.pick(0.45, 0.6), xs[1] + cfg.pick(0.45, 0.6), y - 0.05, y - 0.05 + jt, z - 9.0, z + 0.2);
    union(&[parts, vec![belt]].concat())
}

fn interior(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    let zf = FLOOR;
    let mut parts: Vec<Manifold> = Vec::new();
    // dais across the back: raised plank platform with an edge beam and a front step
    let yd = iy1 - DAIS;
    let dais = bx(ix0 - 0.1, ix1 + 0.1, yd, iy1 + 0.1, zf - 0.1, zf + Z_DAIS);
    let g = cfg.pick(0.3, 0.6);
    let dais = diff(
        &dais,
        &arange(ix0 + 3.0, ix1, 3.0)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, yd - 1.0, iy1 + 1.0, zf + Z_DAIS - 0.3, zf + Z_DAIS + 1.0))
            .collect::<Vec<_>>(),
    );
    let beam = bx(ix0 - 0.1, ix1 + 0.1, yd - 0.4, yd + cfg.fdm_min(1.0, 1.2), zf, zf + Z_DAIS + 0.3);
    let step = bx(-5.0, 5.0, yd - 2.4, yd, zf - 0.1, zf + Z_DAIS / 2.0);
    parts.extend([dais, beam, step]);
    let zd = zf + Z_DAIS;
    // wall shrine shelf on two brackets with a small gabled shrine, and a hanging scroll
    let sh = bx(-5.5, 5.5, iy1 - 3.6, iy1 + 0.1, zd + 20.0, zd + 21.0);
    let brk = [-4.0, 4.0]
        .into_iter()
        .map(|x| prism(&[[iy1 + 0.1, zd + 20.05], [iy1 - 3.0, zd + 20.05], [iy1 + 0.1, zd + 17.0]], x - 0.5, x + 0.5))
        .collect::<Vec<_>>();
    let shrine = bx(-2.0, 2.0, iy1 - 3.0, iy1 - 0.4, zd + 20.9, zd + 24.0);
    let sroof =
        prism(&[[iy1 - 3.6, zd + 24.0], [iy1 + 0.1, zd + 24.0], [iy1 + 0.1, zd + 26.2], [iy1 - 1.7, zd + 26.2]], -2.6, 2.6);
    let doors = bx(-1.2, 1.2, iy1 - 3.2, iy1 - 2.8, zd + 21.3, zd + 23.6);
    let st = cfg.fdm_min(0.6, 1.0);
    let scroll = bx(-14.0, -9.0, iy1 - st, iy1 + 0.1, zd + 4.0, zd + 18.0);
    let rr = cfg.fdm_min(0.6, 0.8);
    let rollers = [zd + 4.0, zd + 18.0].into_iter().map(|z| cyl_x(iy1 - rr, z, rr, -14.6, -8.4, cfg.seg(48))).collect::<Vec<_>>();
    let strokes = (0..4)
        .map(|k| bx(-12.0, -11.0, iy1 - st - 0.3, iy1 - st + 0.1, zd + 6.0 + 3.0 * k as f64, zd + 7.8 + 3.0 * k as f64))
        .collect::<Vec<_>>();
    parts.extend([sh, shrine, sroof, doors, scroll]);
    parts.extend(brk);
    parts.extend(rollers);
    parts.extend(strokes);
    parts.push(drum(cfg, 13.0, iy1 - 3.4, zd));
    for x in [-3.5, 3.5] {
        // cushions
        parts.push(bx(x - 2.0, x + 2.0, yd + 1.2, yd + 4.4, zd - 0.1, zd + 0.9));
    }
    // weapon racks
    parts.push(spear_rack(cfg, ix0, iy0 + 4.0, iy0 + 17.0, zf));
    parts.push(sword_rack(cfg, ix1, iy0 + 2.0, iy0 + 18.0, zf));
    // low bench along the front wall to the left of the doorway, with a folded towel
    let bench = bx(-22.0, -14.0, iy0 + 0.0, iy0 + 3.0, zf + 3.0, zf + 4.2);
    let blegs =
        [-21.0, -15.0].into_iter().map(|x| bx(x - 0.6, x + 0.6, iy0 + 0.2, iy0 + 2.8, zf - 0.1, zf + 3.1)).collect::<Vec<_>>();
    let towel = bx(-20.0, -17.0, iy0 + 0.5, iy0 + 2.5, zf + 4.1, zf + 5.0);
    parts.extend([bench, towel]);
    parts.extend(blegs);
    parts.extend([
        plaques(cfg, ix0, iy0 + 17.4, iy1 - 0.6, zd + 9.0),
        target(cfg, 17.5, yd - 4.5, zf),
        clothes_pegs(cfg, 13.5, 25.5, iy0, zf + 19.0),
    ]);
    union(&parts)
}

/// Round stone yard lantern (#563), after `jp_teahouse._lantern` but with 1 mm vertical lands on
/// the platform and the cap rim (the borrowed lantern's 0.6 mm platform and knife-edged cap measured
/// thin in FDM): footing, post, platform, firebox with four recessed light openings, cap, finial.
fn yard_lantern(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let base = cone(x, y, 0.0, 2.4, 2.0, 1.4, cfg.seg(48));
    let post = cyl(x, y, 1.3, 1.1, 5.2, cfg.seg(48));
    let plat = &cone(x, y, 6.3, 1.1, 2.4, 1.3, cfg.seg(48)) + &cyl(x, y, 7.55, 2.4, 1.0, cfg.seg(48));
    let fb = cyl(x, y, 8.5, 1.8, 3.2, cfg.seg(48));
    let [win, dep] = cfg.choose([0.8, 0.9], [1.0, 0.8]);
    let fb = diff(
        &fb,
        &[
            bx(x - win, x + win, y - 3.0, y - 1.8 + dep, 9.2, 11.0),
            bx(x - win, x + win, y + 1.8 - dep, y + 3.0, 9.2, 11.0),
            bx(x - 3.0, x - 1.8 + dep, y - win, y + win, 9.2, 11.0),
            bx(x + 1.8 - dep, x + 3.0, y - win, y + win, 9.2, 11.0),
        ],
    );
    let cap = &(&cone(x, y, 11.6, 1.8, 3.2, 1.2, cfg.seg(48)) + &cyl(x, y, 12.75, 3.2, 1.0, cfg.seg(48)))
        + &cone(x, y, 13.7, 3.2, 0.7, 1.8, cfg.seg(48));
    let fin = &sphere(0.9, cfg.seg(24)).translate(x, y, 15.9) + &cyl(x, y, 15.3, 0.6, 0.8, cfg.seg(48));
    union(&[base, post, plat, fb, cap, fin])
}

fn walls(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let za_ = za(cfg);
    // #563: raked gravel replaces the earth pits
    let plate = bx(-HX, HX, -HY, HY, 0.0, za_);
    // hall base: its floor top sits on the footing
    let zf0 = za_ + 2.0 - FLOOR;
    let footing = bx(-w / 2.0 - 0.7, w / 2.0 + 0.7, -d_ / 2.0 - 0.7, d_ / 2.0 + 0.7, 0.4, za_ + 2.0).translate(CX, CY, 0.0);
    let mut body = shell(w, d_, HW, T, FLOOR, 0.0);
    let door = bx(-DW / 2.0, DW / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5);
    let wins = vec![
        ("front", Vec::new()),
        ("back", vec![[-21.0, 7.0], [-11.5, 6.0], [11.5, 6.0], [21.0, 7.0]]),
        ("left", vec![[0.0, 10.0]]),
        ("right", vec![[0.0, 10.0]]),
    ];
    // high clerestory strip (#563): small lattice vents between the posts above the tie beam
    let clr = vec![
        ("front", Vec::new()),
        ("back", [-24.0, -14.5, 0.0, 14.5, 24.0].into_iter().map(|u_| [u_, 4.4]).collect::<Vec<_>>()),
        ("left", [-10.7, 0.0, 10.7].into_iter().map(|u_| [u_, 4.4]).collect::<Vec<_>>()),
        ("right", [-10.7, 0.0, 10.7].into_iter().map(|u_| [u_, 4.4]).collect::<Vec<_>>()),
    ];
    let (zc0, zc1) = (32.5, 36.5);
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let mut cuts = face_ops(&wins, face)
            .iter()
            .copied()
            .map(|[u_, ww]| bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, 22.0, 30.0))
            .collect::<Vec<_>>();
        for [u_, ww] in face_ops(&clr, face).iter().copied() {
            cuts.push(bx(u_ - ww / 2.0, u_ + ww / 2.0, -0.1, T + 0.1, zc0, zc1));
        }
        if face == "front" {
            cuts.push(door.clone());
        }
        for c in &cuts {
            body = &body - &on_face(c, face, w, d_);
        }
        adds.push(on_face(&plaster_timber_texture(cfg, l, FLOOR, HW, &cuts, 9.7, 0.6, true, 0.6), face, w, d_));
        for [u_, ww] in face_ops(&wins, face).iter().copied() {
            let fr = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -cfg.fdm_min(0.8, 1.2), 0.05, 21.0, 31.0)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, 22.0, 30.0);
            adds.extend([on_face(&lattice_screen(cfg, u_, 22.0, ww, 8.0, T), face, w, d_), on_face(&fr, face, w, d_)]);
        }
        for [u_, ww] in face_ops(&clr, face).iter().copied() {
            let fw = cfg.pick(0.8, 1.2);
            let fr = &bx(u_ - ww / 2.0 - fw, u_ + ww / 2.0 + fw, -cfg.fdm_min(0.6, 1.0), 0.05, zc0 - fw, zc1 + fw)
                - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, zc0, zc1);
            // FDM: a single 1.2 mm mullion (a lattice in a 4.4 mm vent leaves sub-line slivers)
            let vent = if cfg.fdm {
                bx(u_ - 0.6, u_ + 0.6, T * 0.3, T * 0.3 + 1.2, zc0 - 0.05, zc1 + 0.05)
            } else {
                lattice_screen(cfg, u_, zc0, ww, zc1 - zc0, T)
            };
            adds.extend([on_face(&vent, face, w, d_), on_face(&fr, face, w, d_)]);
        }
    }
    let bw = cfg.pick(1.6, 1.8);
    // heavy lintel
    let mut front = vec![bx(-DW / 2.0 - 1.2, DW / 2.0 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 33.0)];
    for s in [-1.0, 1.0] {
        front.push(bx(
            s * (DW / 2.0 + bw / 2.0) - bw / 2.0 - 0.2,
            s * (DW / 2.0 + bw / 2.0) + bw / 2.0 + 0.2,
            -0.9,
            T,
            FLOOR,
            FLOOR + 30.6,
        ));
    }
    front.extend([panels(cfg, FLOOR + 0.2, FLOOR + 30.4), name_board(cfg, FLOOR + 33.0)]);
    adds.push(on_face(&union(&front), "front", w, d_));
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, T, 2.6)]);
    let body = union(&[body, interior(cfg)]);
    let hall = body.translate(CX, CY, zf0);
    // veranda along the front on stone footings, with a stone step at the doorway (world coordinates)
    let zv = zf0 + FLOOR;
    let yfw = CY - d_ / 2.0;
    let vy0 = yfw - 6.0;
    let (x0w, x1w) = (CX - w / 2.0, CX + w / 2.0);
    let deck = bx(x0w, x1w, vy0, yfw + 0.1, 0.0, zv);
    let g = cfg.pick(0.34, 0.6);
    let deck = diff(
        &deck,
        &arange(x0w + 2.4, x1w - 0.5, 2.4)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, vy0 - 1.0, yfw, zv - 0.3, zv + 1.0))
            .collect::<Vec<_>>(),
    );
    let nosing = bx(x0w, x1w, vy0 - 0.5, vy0 + 1.2, zv - 1.4, zv);
    let step = bx(CX - 6.0, CX + 6.0, vy0 - 3.6, vy0 - 0.3, 0.0, za_ + 1.6);
    // yard: a training post bound with rope, a water barrel with a ladle
    let (px, py) = (-33.5, -20.5);
    let post = &cyl(px, py, 0.0, 1.6, 17.0, cfg.seg(24)) + &cyl(px, py, 0.0, 2.6, za_ + 0.8, cfg.seg(24));
    let mut binds =
        arange(6.0, 15.0, 1.6).into_iter().map(|z| cyl(px, py, z, 2.0, cfg.fdm_min(0.8, 1.0), cfg.seg(24))).collect::<Vec<_>>();
    let (bx_, by) = (33.6, -20.8);
    let barrel = &cyl(bx_, by, 0.0, 2.8, 7.0, cfg.seg(40)) - &cyl(bx_, by, 6.0, 2.0, 2.0, cfg.seg(32));
    let water = cyl(bx_, by, 5.9, 2.05, 0.4, cfg.seg(32));
    let hoops = [1.2, 5.4].into_iter().map(|z| cyl(bx_, by, z, 3.1, cfg.fdm_min(0.6, 1.0), cfg.seg(40))).collect::<Vec<_>>();
    let ladle = rod(v(bx_ - 1.0, by, 6.2), v(bx_ - 4.6, by - 1.2, 8.8), cfg.r_haft(0.45), cfg.seg(24));
    // #563: a second training post on the left, a stone lantern on the right, raked gravel in the yard
    let (px2, py2) = (-33.5, -6.0);
    let post2 = &cyl(px2, py2, 0.0, 1.4, 14.0, cfg.seg(24)) + &cyl(px2, py2, 0.0, 2.4, za_ + 0.8, cfg.seg(24));
    for z in arange(5.0, 12.5, 1.6) {
        binds.push(cyl(px2, py2, z, 1.8, cfg.fdm_min(0.8, 1.0), cfg.seg(24)));
    }
    let lantern = yard_lantern(cfg, 33.6, -7.0);
    let [gw, pitch, dep] = cfg.choose([0.4, 1.1, 0.3], [0.8, 2.6, 0.3]);
    let keep = vec![[px, py, 2.6], [bx_, by, 3.1], [px2, py2, 2.4], [33.6, -7.0, 2.4]];
    let mut clear = keep.iter().copied().map(|[x, y, r]| cyl(x, y, za_ - 1.0, r + 1.2, 2.0, 32)).collect::<Vec<_>>();
    // step
    clear.push(bx(CX - 7.0, CX + 7.0, vy0 - 4.4, HY, za_ - 1.0, za_ + 1.0));
    // gravel clear of the footing
    let xg = w / 2.0 + 1.4;
    // along X in front
    let mut furrows = arange(-HY + 1.8, vy0 - 0.6, pitch)
        .into_iter()
        .map(|y| bx(-HX + 1.6, HX - 1.6, y - gw / 2.0, y + gw / 2.0, za_ - dep, za_ + 0.1))
        .collect::<Vec<_>>();
    // along Y at the sides
    for sx in [-1.0, 1.0] {
        for x in arange(sx * xg, sx * (HX - 1.6), sx * pitch) {
            furrows.push(bx(x - gw / 2.0, x + gw / 2.0, vy0 - 0.6, HY - 1.6, za_ - dep, za_ + 0.1));
        }
    }
    let mut rings: Vec<Manifold> = Vec::new();
    for [x, y, r] in keep.iter().copied() {
        let rr = r + 0.6;
        rings.push(
            &cyl(x, y, za_ - dep, rr + gw / 2.0, dep + 0.2, 32) - &cyl(x, y, za_ - dep - 0.1, rr - gw / 2.0, dep + 0.4, 32),
        );
    }
    let plate_rake = diff(&union(&furrows), &clear);
    diff(
        &union(
            &[vec![plate, footing, hall, deck, nosing, step, post, post2, barrel, water, ladle, lantern], binds, hoops].concat(),
        ),
        &[vec![plate_rake], rings].concat(),
    )
}

fn roof(cfg: &Cfg) -> Manifold {
    let zt = za(cfg) + 2.0 - FLOOR + HW;
    let (roof, info) = hip_roof(cfg, W, D, zt, "tile", Some(8.0), OE, 0.5, 1.5, 1.6, 1.8, None, T, 3.0, Some(2.0), DRESS);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zg = outline[0][1];
    let tri = outline.iter().copied().map(|[y, z]| [sign(y) * (y.abs() - 1.0).max(0.0), z - 1.0]).collect::<Vec<_>>();
    let gw = cfg.pick(0.34, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xo = s * xg;
        let gp = prism(&tri, xo - 1.0, xo + 1.0);
        for y in arange(-b + 2.4, b - 1.0, 2.4) {
            let [gx0, gx1] = minmax(xo, xo - s * 0.3);
            cuts.push(&bx(gx0 - 0.01, gx1 + 0.01, y - gw / 2.0, y + gw / 2.0, zg - 1.0, zg + 40.0) ^ &gp);
        }
    }
    diff(&roof, &cuts).translate(CX, CY, 0.0)
}
