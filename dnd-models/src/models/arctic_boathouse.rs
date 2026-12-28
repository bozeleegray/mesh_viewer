//! Kayak Boathouse (3x1). Pieces: base, roof.
use crate::geom::{V3, v};
use crate::kits::arctic_walls::{G, H, LP, LX, TW, drift, inner_log_lines, logs_x, logs_y, snow_roof};
use crate::kits::desert::{lip, lip_gap, xprism};
use crate::kits::village::{arange, at, bx, cyl, cylinder, diff, hull, rod, section, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// end-wall outer x, back-wall outer y, front ends of the end walls
const BYB: f64 = 11.0;
/// end-wall outer x, back-wall outer y, front ends of the end walls
const BX: f64 = 36.0;
/// end-wall outer x, back-wall outer y, front ends of the end walls
const BYF: f64 = -11.0;
/// inner faces (x = +/-33.6, y = 8.6)
const BIY: f64 = BYB - TW;
/// inner faces (x = +/-33.6, y = 8.6)
const BIX: f64 = BX - TW;
/// wall top = roof underside (31 mm clear inside)
const BZT: f64 = SNOW + 31.0;
/// kayak bracket tops (lower, upper)
const KZ: [f64; 2] = [SNOW + 14.0, SNOW + 23.0];
/// bracket x positions (+/-)
const KX: f64 = 9.0;
/// umiak centre line
const UY: f64 = -3.0;
/// umiak length, beam, depth
const UD: f64 = 5.2;
/// umiak length, beam, depth
const UW: f64 = 13.0;
/// umiak length, beam, depth
const UL: f64 = 56.0;
/// trestle bar centre height
const TZ: f64 = SNOW + 3.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 203;
    let mut rng = Rng::new(seed);
    let base = boathouse_base(cfg, &mut rng);
    let g = lip_gap(cfg);
    let groove = &lip(cfg, -BIX, BIX, BYF - 2.0, BIY, BZT, g) ^ &bx(-50.0, 50.0, BYF - 0.5, 50.0, 0.0, 100.0);
    let roof = snow_roof(cfg, G * 1.5 - 0.85, H - 0.2, BZT, 5.0, &mut rng, 2.0, &[groove], &[]);
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Kayak along X, keel at z = 0: an ellipsoid hull with upturned pointed ends, a recessed
/// cockpit with a raised coaming and two deck straps.
fn kayak(cfg: &Cfg, l: f64, w: f64, h: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(32));
    let tip = sphere(1.0, cfg.seg(16)).scale(0.7, 0.55, 0.65);
    let hull_ = hull(&[
        s.scale(l * 0.3, w / 2.0, h / 2.0).translate(0.0, 0.0, h / 2.0),
        tip.translate(l / 2.0 - 0.7, 0.0, h / 2.0 + 0.5),
        tip.translate(-l / 2.0 + 0.7, 0.0, h / 2.0 + 0.5),
    ]);
    let cw = cfg.pick(0.7, 1.1);
    let (ca, cb) = (2.6, 1.4);
    let pit = sphere(1.0, cfg.seg(32)).scale(ca, cb, 1.0).translate(0.0, 0.0, h);
    let coam = &cyl(0.0, 0.0, h - 0.6, 1.0, 1.1, cfg.seg(32)).scale(ca + cw, cb + cw, 1.0)
        - &cyl(0.0, 0.0, h - 1.0, 1.0, 2.0, cfg.seg(32)).scale(ca, cb, 1.0);
    let coam =
        &coam.translate(0.0, 0.0, 0.0) ^ &bx(-ca - cw - 1.0, ca + cw + 1.0, -cb - cw - 1.0, cb + cw + 1.0, h * 0.55, h + 0.5);
    let mut parts = vec![&hull_ - &pit, coam];
    let (sw, sp) = (cfg.pick(0.9, 1.1), cfg.pick(0.35, 0.45));
    let big = hull_.scale(1.0, (w / 2.0 + sp) / (w / 2.0), (h + sp) / h);
    // deck straps
    for x in [-9.0, 8.5] {
        parts.push(&big ^ &bx(x - sw / 2.0, x + sw / 2.0, -w, w, h * 0.6, h + 2.0));
    }
    union(&parts)
}

/// Kayak bracket on the back wall: a 45-degree triangular knee with a stop lip at its tip.
fn wall_bracket(cfg: &Cfg, x: f64, z: f64) -> Manifold {
    let bt = cfg.pick(1.2, 1.4);
    let tri = section(&[[BIY + 0.3, z - 6.3], [BIY + 0.3, z], [BIY - 6.0, z]]);
    let knee = xprism(&tri, x - bt / 2.0, x + bt / 2.0);
    let stop = bx(x - bt / 2.0, x + bt / 2.0, BIY - 6.0, BIY - 5.2, z - 0.5, z + 1.3);
    union(&[knee, stop])
}

/// Paddle lying flat against a wall: shaft p0-p1 and flat blades (normal along the wall normal,
/// taken as the axis in which p0 and p1 agree) at one or both ends.
fn paddle(cfg: &Cfg, p0: V3, p1: V3, double: bool) -> Manifold {
    let sr = cfg.r_haft(0.45);
    let bt = cfg.pick(0.8, 1.1);
    let d = (p1 - p0) / (p1 - p0).len();
    let nrm = if (p1[1] - p0[1]).abs() < 1e-06 { v(0.0, 1.0, 0.0) } else { v(1.0, 0.0, 0.0) };
    let side = d.cross(nrm);
    // flat blade of constant thickness
    let m = [side[0], side[1], side[2], d[0], d[1], d[2], nrm[0], nrm[1], nrm[2], 0.0, 0.0, 0.0];
    let blade = cylinder(bt, 1.0, 1.0, cfg.seg(24)).translate(0.0, 0.0, -bt / 2.0).scale(1.5, 3.6, 1.0).transform(&m);
    let mut parts = vec![rod(p0, p1, sr, cfg.seg(12)), at(&blade, p0 + d * 2.8)];
    if double {
        parts.push(at(&blade, p1 - d * 2.8));
    } else {
        // T grip
        parts.push(rod(p1 - d * 0.1, p1 + side * 1.2 - d * 0.6, sr, cfg.seg(12)));
    }
    union(&parts)
}

/// Open hide boat along X, keel at z = 0: flat-bottomed hull with straight flared sides (ruled
/// between elliptic outlines, so the shell keeps an even thickness), raised bow and stern, a
/// vertical-faced gunwale rail, inner ribs and three thwarts.
fn umiak(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(1.0, 1.4);
    let (bx_, by, tx, ty) = (UL * 0.36, UW * 0.28, UL * 0.46, UW / 2.0);
    // flare per mm of height
    let (sx, sy) = ((tx - bx_) / UD, (ty - by) / UD);
    let ell = |ax: f64, ay: f64, z: f64, h: f64| cyl(0.0, 0.0, z, 1.0, h, cfg.seg(64)).scale(ax, ay, 1.0);
    // i = 0: outer hull; i > 0: hull inset by i, run up past the gunwale to cut it open
    let hull_ = |i: f64| {
        let up = 3.0;
        if i == 0.0 {
            let end = sphere(1.0, cfg.seg(16)).scale(1.2, 1.1, 0.7);
            return hull(&[
                ell(bx_, by, 0.0, 0.01),
                ell(tx, ty, UD - 0.01, 0.01),
                end.translate(UL / 2.0 - 1.2, 0.0, UD + 0.4),
                end.translate(-UL / 2.0 + 1.2, 0.0, UD + 0.4),
            ]);
        }
        hull(&[ell(bx_ - i + sx * i, by - i + sy * i, i, 0.01), ell(tx - i + sx * up, ty - i + sy * up, UD + up, 0.01)])
    };
    let outer = hull_(0.0);
    let shell = &outer - &hull_(t);
    let rw = cfg.pick(0.8, 1.1);
    // gunwale rail bottom
    let zr = UD - 1.6;
    let rib_in = hull_(t + cfg.pick(0.5, 0.6));
    let ribs = arange(-UL * 0.36, UL * 0.36 + 0.1, 4.0)
        .into_iter()
        .map(|x| &(&bx(x - rw / 2.0, x + rw / 2.0, -UW, UW, 0.0, zr) ^ &outer) - &rib_in)
        .collect::<Vec<_>>();
    let th = cfg.pick(0.8, 1.1);
    let thwarts = [-12.0, 0.0, 12.0]
        .into_iter()
        .map(|x| &bx(x - 1.0, x + 1.0, -UW / 2.0, UW / 2.0, zr - th, zr) ^ &outer)
        .collect::<Vec<_>>();
    let k = 0.4;
    let rail = &(&ell(tx + k, ty + k, zr, 1.6) - &hull_(t)) ^ &bx(-UL * 0.42, UL * 0.42, -UW, UW, zr, UD);
    // flat gunwale; bow and stern stay raised
    let rim = bx(-UL * 0.42, UL * 0.42, -UW, UW, UD - 0.4, UD + 3.0);
    &union(&[vec![shell, rail], ribs, thwarts].concat()) - &rim
}

/// Low trestle across the boat: a round cross bar on two splayed leg pairs.
fn trestle(cfg: &Cfg, x: f64) -> Manifold {
    let br = 0.9;
    let lr = cfg.r_haft(0.55);
    let mut parts = vec![rod(v(x, UY - 6.0, TZ), v(x, UY + 6.0, TZ), br, cfg.seg(16))];
    for yy in [UY - 5.2, UY + 5.2] {
        for sx in [-1.0, 1.0] {
            parts.push(rod(v(x + sx * 2.0, yy, SNOW - 0.3), v(x, yy, TZ), lr, cfg.seg(12)));
        }
    }
    union(&parts)
}

fn boathouse_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let walls_keep = union(&[
        bx(-BX - LX, BX + LX, BIY - 0.2, H, 0.0, 50.0),
        bx(-BX - LX, -BIX + 0.2, -H, H, 0.0, 50.0),
        bx(BIX - 0.2, BX + LX, -H, H, 0.0, 50.0),
    ]);
    let keep = union(&[walls_keep, bx(-UL / 2.0 - 0.5, UL / 2.0 + 0.5, UY - 8.0, UY + 8.0, 0.0, 50.0)]);
    let mut parts = vec![snow_plate(cfg, G * 1.5, rng, &keep, 3, 0, Some(H))];
    let z0 = SNOW - 0.4;
    let wl = union(&[bx(-BX, BX, BIY, BYB, z0, BZT), bx(-BX, -BIX, BYF, BYB, z0, BZT), bx(BIX, BX, BYF, BYB, z0, BZT)]);
    let wl = diff(
        &wl,
        &inner_log_lines(cfg, &[("x", BIY, -1, -BIX, BIX), ("y", -BIX, 1, BYF, BIY), ("y", BIX, -1, BYF, BIY)], SNOW, BZT),
    );
    parts.push(wl);
    parts.push(logs_x(cfg, -BX - LX, BX + LX, BYB, 1.0, z0, BZT, 0.0));
    parts.push(logs_y(cfg, BYF - LX, BYB + LX, -BX, -1.0, z0, BZT, LP / 2.0));
    parts.push(logs_y(cfg, BYF - LX, BYB + LX, BX, 1.0, z0, BZT, LP / 2.0));
    // locating rails on the three wall tops (inner edge); the front of the ring is dropped
    parts.push(&lip(cfg, -BIX, BIX, BYF - 2.0, BIY, BZT, 0.0) ^ &bx(-BX, BX, BYF, BYB, 0.0, 100.0));
    // kayaks on brackets
    let kc = BIY - 2.95;
    for z in KZ {
        for x in [-KX, KX] {
            parts.push(wall_bracket(cfg, x, z));
        }
        parts.push(kayak(cfg, 48.0, 4.6, 3.2).translate(0.0, kc, z - 0.7));
    }
    // paddles on the back wall and the left end wall
    let py = BIY - cfg.pick(0.4, 0.55) + 0.1;
    parts.push(paddle(cfg, v(-29.8, py, SNOW + 2.5), v(-28.6, py, SNOW + 28.0), true));
    parts.push(paddle(cfg, v(29.8, py, SNOW + 2.5), v(28.6, py, SNOW + 28.0), true));
    let px = -BIX + cfg.pick(0.4, 0.55) - 0.1;
    parts.push(paddle(cfg, v(px, -8.5, SNOW + 2.5), v(px, 2.5, SNOW + 24.0), false));
    // umiak on two trestles
    parts.extend([trestle(cfg, -15.0), trestle(cfg, 15.0)]);
    parts.push(umiak(cfg).translate(0.0, UY, TZ + 0.9 - 0.3));
    // snow drifts against the front ends of the end walls
    for sx in [-1.0, 1.0] {
        parts.push(drift(cfg, sx * (BX - 1.0), BYF - 0.4, SNOW - 0.1, 2.4, 1.2, cfg.pick(1.6, 1.6), 0.0));
    }
    &union(&parts) ^ &bx(-G * 1.5, G * 1.5, -H, H, 0.0, 200.0)
}
