//! Desert Oasis Town (#272): Nomad Pavilion Tent (#286, `desert_nomad_tent`, 2x2), built on the shared
//! desert kit (dnd-models/src/kits/desert.rs, #466).
//!
//! A large woven pavilion on a wind-rippled sand plate. Base piece: ten poles (four corners, four along
//! the long sides, two tall ridge poles), a hanging woven curtain wall down the back and the left side
//! (vertical folds, a hung rug and a fringe), the front and right side open. Inside: three overlapping
//! floor rugs, cushions round a low brass-tray table, a stack of folded rugs, a brazier and water jars.
//! Guy ropes run from pegs on the corner and side poles out to wooden stakes in the sand. Detail pass: a cooking
//! fire with a tripod and pot, a saddle stand with a camel saddle, a banded chest and a hung water skin.
//!
//! Cover piece: a hipped tent roof pitched at 45 degrees, a 1.2 mm (1.4 mm FDM) woven shell with
//! horizontal weave bands, raised seams down the slopes and along the hips and ridge, a scalloped
//! valance round the eaves and finial knobs at the ridge ends. Two 45-degree bosses under the ridge
//! take the ridge-pole tips, and the valance drops round the corner poles, so the cover locates on the
//! base. It prints in its assembled orientation: every underside is the 45-degree shell or a vertical
//! valance face, so it needs no supports.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{v, V3};
use crate::kits::desert::{brazier, cushion, low_table, pebbles, rug, rug_stack, wall_rug};
use crate::kits::village::{arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, jar, make_room, rod, sphere, union, G};
use crate::kits::village_terrain::sand_plate;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// eave half-sizes
const NT_HX: f64 = 20.5;
/// eave half-sizes
const NT_HY: f64 = 14.5;
/// eave line
const NT_ZE: f64 = 33.0;
/// sand plate top
const PH: f64 = 2.0;
/// ridge half-length
const NT_RX: f64 = 6.0;
/// ridge (45-degree pitch)
const NT_ZR: f64 = 47.5;
/// valance drop
const NT_VAL: f64 = 3.2;
/// tent center (y)
const NT_Y: f64 = 1.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(286);
    let base = nt_base(cfg, &mut rng);
    let (_, hy) = (NT_HX + 0.5, NT_HY + 0.5);
    let plate = sand_plate(
        cfg,
        -G + 0.2,
        G - 0.2,
        -G + 0.2,
        G - 0.2,
        &mut rng,
        &[],
        &[[-24.4, 24.4, -24.4, NT_Y - hy - 3.0], [-24.4, 24.4, NT_Y + hy + 1.0, 24.4]],
        2.4,
    );
    let peb =
        pebbles(cfg, &[[-24.0, 24.0, -24.0, NT_Y - hy - 2.5, PH], [-24.0, 24.0, NT_Y + hy + 1.0, 24.0, PH]], &mut rng, 12.0);
    let base = &union(&[plate, peb, base]) ^ &bx(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, -1.0, 200.0);
    let mut pieces = vec![("base", base), ("cover", nt_cover(cfg))];
    make_room(&mut pieces, "base", "cover", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn pole_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.9, 1.0)
}

/// Pole inset from the eave line: inside the valance with 0.3 mm (0.4 mm FDM) clearance.
fn pin(cfg: &Cfg) -> f64 {
    cfg.pick(1.0, 1.2) + pole_r(cfg) + cfg.pick(0.3, 0.4)
}

/// [(x, y, z_top)] in tent-local coordinates.
fn poles(cfg: &Cfg) -> Vec<[f64; 3]> {
    let i = pin(cfg);
    let mut ps = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push([sx * (NT_HX - i), sy * (NT_HY - i), NT_ZE - 0.05]);
            }
        }
        list
    };
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            ps.push([sx * 7.0, sy * (NT_HY - i), NT_ZE - 0.05]);
        }
    }
    ps
}

fn t(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 1.4)
}

fn ridge_poles(cfg: &Cfg) -> Vec<[f64; 3]> {
    let d = t(cfg) * 2.0_f64.sqrt();
    [-1.0, 1.0].into_iter().map(|sx| [sx * NT_RX, 0.0, NT_ZR - d - 2.6]).collect::<Vec<_>>()
}

/// Hanging woven curtain wall from the plate to z1, with rounded vertical folds on the outer
/// face, a hem band at the foot and a fringe-free top tucked under the eave.
fn curtain(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z1: f64, axis: &str, rng: &mut Rng) -> Manifold {
    let w = bx(x0, x1, y0, y1, PH - 0.3, z1);
    let mut folds: Vec<Manifold> = Vec::new();
    let rf = cfg.pick(0.7, 0.9);
    let hem: Manifold;
    if axis == "x" {
        let yo = if y1 > 0.0 { y1 } else { y0 };
        for u_ in arange(x0 + 2.0, x1 - 1.0, 3.4) {
            folds.push(cyl(u_ + rng.uniform(-0.3, 0.3), yo, PH - 0.3, rf, z1 - PH + 0.3 - 0.4, cfg.seg(16)));
        }
        hem = bx(x0, x1, if yo == y0 { y0 - 0.4 } else { y0 }, if yo == y1 { y1 + 0.4 } else { y1 }, PH - 0.3, PH + 1.8);
    } else {
        let xo = if x0 < 0.0 { x0 } else { x1 };
        for v_ in arange(y0 + 2.0, y1 - 1.0, 3.4) {
            folds.push(cyl(xo, v_ + rng.uniform(-0.3, 0.3), PH - 0.3, rf, z1 - PH + 0.3 - 0.4, cfg.seg(16)));
        }
        hem = bx(if xo == x0 { x0 - 0.4 } else { x0 }, if xo == x1 { x1 + 0.4 } else { x1 }, y0, y1, PH - 0.3, PH + 1.8);
    }
    union(&[vec![w, hem], folds].concat())
}

/// Wooden tent stake driven into the sand, leaning out, with a notched head.
fn stake(cfg: &Cfg, x: f64, y: f64, ang: f64) -> (Manifold, [f64; 3]) {
    let r = cfg.pick(0.6, 0.75);
    let a = ang.to_radians();
    let (dx, dy) = (a.cos(), a.sin());
    let top = [x + dx * 0.8, y + dy * 0.8, PH + 3.0];
    let s = rod(v(x, y, PH - 0.4), V3(top), r, cfg.seg(12));
    let head = at(&sphere(r * 1.25, cfg.seg(12)), V3(top));
    (union(&[s, head]), top)
}

/// Guy ropes from pegs on the outside of the corner and side poles to stakes in the sand.
fn guys(cfg: &Cfg, poles: &[[f64; 3]]) -> Vec<Manifold> {
    let rr = cfg.r_haft(0.45);
    let pr = pole_r(cfg);
    let mut out: Vec<Manifold> = Vec::new();
    let zp = NT_ZE - NT_VAL - 1.6;
    for [px, py, _] in poles.iter().copied() {
        let sx = if px > 0.0 { 1 } else { -1 };
        let sy = if py > 0.0 { 1 } else { -1 };
        let corner = px.abs() > NT_HX - pin(cfg) - 0.1;
        if py > 0.0 && !corner {
            // the back side poles have none (curtain wall)
            continue;
        }
        let dx: f64;
        let dy: f64;
        if corner {
            dx = sx as f64 * 0.62;
            dy = sy as f64 * 0.78;
        } else {
            dx = 0.0;
            dy = sy as f64 * 1.0;
        }
        let peg = sphere(pr * 0.9, cfg.seg(12)).translate(px + dx * pr, py + dy * pr, zp);
        let reach = if !corner { NT_VAL + 4.0 } else { 4.4 };
        let sxp = px + dx * (reach + 2.0);
        let syp = py + dy * (reach + 2.0) + (if corner { 0.0 } else { 0.0 });
        let sxp = sxp.min(23.6).max(-23.6);
        let syp = (-23.6 - NT_Y).max((23.6 - NT_Y).min(syp));
        let (stake_, top) = stake(cfg, sxp, syp, dy.atan2(dx).to_degrees());
        out.extend([
            peg,
            stake_,
            rod(v(px + dx * pr, py + dy * pr, zp), v(top[0] - dx * 0.4, top[1] - dy * 0.4, top[2] - 0.6), rr, cfg.seg(10)),
        ]);
    }
    out
}

/// Cooking fire in front of the tent: a ring of stones round a heap of embers and split logs, a
/// three-pole tripod lashed at the top and a pot hanging from it on a cord.
fn fire_pit(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..9 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.15, 0.15)) / 9.0;
        let r = rng.uniform(0.7, 0.9);
        parts.push(sphere(1.0, cfg.seg(12)).scale(r * 1.2, r, r * 0.7).rotate(0.0, 0.0, a.to_degrees()).translate(
            x + 2.5 * a.cos(),
            y + 2.5 * a.sin(),
            PH + 0.1,
        ));
    }
    parts.push(sphere(1.0, cfg.seg(16)).scale(1.9, 1.9, 0.6).translate(x, y, PH));
    for a in [20.0_f64, 140.0, 260.0] {
        let ar = a.to_radians();
        parts.push(rod(
            v(x + 1.6 * ar.cos(), y + 1.6 * ar.sin(), PH + 0.4),
            v(x - 0.3 * ar.cos(), y - 0.3 * ar.sin(), PH + 1.3),
            cfg.pick(0.45, 0.55),
            10,
        ));
    }
    let top = [x, y, PH + 9.0];
    for a in [90.0_f64, 210.0, 330.0] {
        let ar = a.to_radians();
        parts.push(rod(v(x + 3.6 * ar.cos(), y + 3.6 * ar.sin(), PH - 0.3), V3(top), cfg.r_haft(0.5), 10));
    }
    parts.push(at(&sphere(0.85, 12), V3(top)));
    let zp = PH + 3.4;
    let pot = &cone(x, y, zp, 1.1, 1.5, 1.8, cfg.seg(20)) - &cyl(x, y, zp + 1.2, 1.5 - cfg.pick(0.6, 0.9), 2.0, cfg.seg(20));
    parts.extend([
        pot,
        cyl(x, y, zp + 1.4, 1.65, cfg.pick(0.45, 0.8), cfg.seg(20)),
        rod(v(x, y, zp + 0.8), V3(top), cfg.r_haft(0.4), 8),
    ]);
    union(&parts)
}

/// Saddle stand on the open side: two A-frame trestles joined by a top rail, carrying a camel saddle
/// (padded seat over a blanket with a fringe edge, two tall carved horns at front and back).
fn saddle_rack(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let rl = cfg.r_haft(0.5);
    let zt = PH + 6.0;
    let mut parts: Vec<Manifold> = Vec::new();
    for dy in [-2.6, 2.6] {
        for dx in [-1.4, 1.4] {
            parts.push(rod(v(x + dx, y + dy, PH - 0.3), v(x, y + dy, zt), rl, 10));
        }
    }
    parts.push(rod(v(x, y - 3.2, zt), v(x, y + 3.2, zt), cfg.r_haft(0.6), 10));
    let bt = cfg.pick(0.8, 1.1);
    let blanket = hull(&[
        bx(x - 0.3, x + 0.3, y - 2.6, y + 2.6, zt + 0.5, zt + 0.5 + bt),
        bx(x - 2.4, x - 2.4 + bt, y - 2.6, y + 2.6, zt - 2.8, zt - 2.0),
        bx(x + 2.4 - bt, x + 2.4, y - 2.6, y + 2.6, zt - 2.8, zt - 2.0),
    ]);
    let seat = sphere(1.0, cfg.seg(20)).scale(1.6, 2.0, 0.8).translate(x, y, zt + 1.3);
    let horns = [-1.0, 1.0].into_iter().map(|s| cone(x, y + s * 1.9, zt + 0.8, 0.55, 0.45, 3.0, cfg.seg(12))).collect::<Vec<_>>();
    let knobs = [-1.0, 1.0].into_iter().map(|s| sphere(0.75, 12).translate(x, y + s * 1.9, zt + 3.9)).collect::<Vec<_>>();
    union(&[parts, vec![blanket, seat], horns, knobs].concat())
}

/// Low wooden chest with a rounded lid, two iron bands and a hasp.
fn chest(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (l, w, h) = (4.6, 2.8, 2.2);
    let body = bx(x - l / 2.0, x + l / 2.0, y - w / 2.0, y + w / 2.0, z - 0.1, z + h);
    let lid = &cyl_x(y, z + h - 0.4, w / 2.0, x - l / 2.0, x + l / 2.0, cfg.seg(24))
        ^ &bx(x - l, x + l, y - w, y + w, z + h - 0.1, z + h + 2.0);
    let bw = cfg.pick(0.6, 1.0);
    let bands = [x - 1.3, x + 1.3]
        .into_iter()
        .map(|xb| {
            union(&[
                bx(xb - bw / 2.0, xb + bw / 2.0, y - w / 2.0 - 0.25, y + w / 2.0 + 0.25, z + 0.2, z + h),
                &cyl_x(y, z + h - 0.4, w / 2.0 + 0.25, xb - bw / 2.0, xb + bw / 2.0, cfg.seg(24))
                    ^ &bx(xb - 1.0, xb + 1.0, y - w, y + w, z + h - 0.1, z + h + 2.0),
            ])
        })
        .collect::<Vec<_>>();
    let hasp = bx(x - 0.5, x + 0.5, y - w / 2.0 - 0.35, y - w / 2.0 + 0.05, z + h - 1.0, z + h + 0.5);
    union(&[vec![body, lid, hasp], bands].concat())
}

/// Goatskin water bag hung by a cord from a peg on the outer (-y) face of a pole.
fn water_skin(cfg: &Cfg, px: f64, py: f64, z: f64) -> Manifold {
    let pr = pole_r(cfg);
    let peg = rod(v(px, py - pr + 0.2, z), v(px, py - pr - 0.9, z + 0.3), cfg.r_haft(0.4), 8);
    let bag = sphere(1.0, cfg.seg(20)).scale(1.5, 1.0, 2.2).translate(px, py - pr - 1.0, z - 3.6);
    let neck = rod(v(px, py - pr - 1.0, z - 1.6), v(px, py - pr - 0.9, z + 0.2), cfg.pick(0.45, 0.55), 10);
    let legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(px + s * 1.0, py - pr - 1.0, z - 4.6), v(px + s * 1.7, py - pr - 1.0, z - 5.6), cfg.pick(0.4, 0.5), 8))
        .collect::<Vec<_>>();
    union(&[vec![peg, bag, neck], legs].concat())
}

fn nt_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pr = pole_r(cfg);
    let mut parts: Vec<Manifold> = Vec::new();
    let poles_ = poles(cfg);
    for [x, y, zt] in poles_.iter().copied() {
        parts.push(cyl(x, y, PH - 0.3, pr, zt - PH + 0.3, cfg.seg(16)));
        // sand heaped round the foot
        parts.push(cone(x, y, PH - 0.3, pr + 0.7, pr, 0.9, cfg.seg(16)));
    }
    for [x, y, zt] in ridge_poles(cfg) {
        parts.push(cyl(x, y, PH - 0.3, pr + 0.1, zt - PH + 0.3, cfg.seg(16)));
        // tip into the cover boss
        parts.push(cyl(x, y, zt - 0.01, cfg.pick(0.6, 0.7), 2.0, cfg.seg(12)));
        parts.push(cone(x, y, PH - 0.3, pr + 0.8, pr + 0.1, 0.9, cfg.seg(16)));
    }
    let zc = NT_ZE - 0.4;
    let ct = cfg.pick(1.2, 1.4);
    let yb = NT_HY - pin(cfg);
    let xl = -(NT_HX - pin(cfg));
    parts.push(curtain(cfg, xl, -xl, yb - ct / 2.0, yb + ct / 2.0, zc, "x", rng));
    parts.push(curtain(cfg, xl - ct / 2.0, xl + ct / 2.0, -yb, yb, zc, "y", rng));
    // inside: rugs, cushions, table, rug stack, brazier, jars, a hung rug on the back curtain
    let zf = PH;
    // middle rug to y 2.2: ending at y 2.0, its border groove face (y 1.0) was tangent to the ridge pole (#511)
    parts.extend([
        rug(cfg, -15.0, 2.0, -6.0, 9.0, zf),
        rug(cfg, -3.0, 15.0, -11.0, 2.2, zf + 0.05),
        rug(cfg, 2.0, 16.0, 3.0, 11.0, zf + 0.1),
    ]);
    let zr = zf + cfg.pick(0.6, 1.0);
    parts.extend([
        cushion(cfg, -12.0, 1.5, zr, 4.6, 7.0, 2.2, 0.0),
        cushion(cfg, -6.0, 6.8, zr, 6.0, 3.6, 2.0, 0.0),
        cushion(cfg, -6.5, -3.8, zr, 5.2, 3.4, 1.8, 15.0),
        cushion(cfg, -11.0, 7.6, zr, 3.0, 3.0, 1.6, 20.0),
    ]);
    parts.push(low_table(cfg, -6.0, 1.5, zr, 3.0, 3.2));
    parts.push(jar(cfg, -5.2, 1.0, zr + 3.2, 0.8, 1.8, true));
    parts.push(rug_stack(cfg, 10.0, 7.4, zf + 0.6, 7.0, 4.0, 3));
    parts.push(brazier(cfg, 7.0, -4.5, zf + 0.8));
    parts.extend([jar(cfg, -16.0, -10.5, zf, 1.6, 4.2, true), jar(cfg, -13.6, -11.5, zf, 1.3, 3.4, false)]);
    parts.push(wall_rug(cfg, -4.0, yb - ct / 2.0, PH + 12.0, 10.0, 12.0, -1.0));
    parts.extend(guys(cfg, &poles_));
    // detail pass: fire pit in front, saddle rack on the open side, a chest inside, a water skin on a pole
    let i = pin(cfg);
    parts.extend([
        fire_pit(cfg, 0.0, -20.2, rng),
        saddle_rack(cfg, 22.6, 0.5),
        chest(cfg, 15.0, -6.5, zf),
        water_skin(cfg, 7.0, -(NT_HY - i), PH + 18.0),
    ]);
    union(&parts).translate(0.0, NT_Y, 0.0)
}

/// Hipped tent solid with its 45-degree surface lowered by d.
fn tent_hull(d: f64) -> Manifold {
    hull(&[
        bx(-NT_HX, NT_HX, -NT_HY, NT_HY, NT_ZE - d - 0.01, NT_ZE - d),
        bx(-NT_RX - 0.01, NT_RX + 0.01, -0.01, 0.01, NT_ZR - d - 0.01, NT_ZR - d),
    ])
}

fn nt_cover(cfg: &Cfg) -> Manifold {
    let t_ = t(cfg);
    let d_ = t_ * 2.0_f64.sqrt();
    let outer = tent_hull(0.0);
    let shell = &outer - &tent_hull(d_);
    // weave bands: round cords laid round the slopes, half sunk (their exposed undersides meet the
    // 45-degree cover at 45 degrees, so they print without supports and leave no thin ledges)
    let rc = cfg.pick(0.45, 0.6);
    let mut bands: Vec<Manifold> = Vec::new();
    for z in arange(NT_ZE + 2.6, NT_ZR - 2.0, 2.6) {
        let e = z - NT_ZE;
        let (ax, ay) = (NT_HX - e - 0.1, NT_HY - e - 0.1);
        let cs = vec![[-ax, -ay, z], [ax, -ay, z], [ax, ay, z], [-ax, ay, z]];
        for (a, b) in cs.iter().copied().zip([cs[1..].to_vec(), cs[..1].to_vec()].concat()) {
            bands.push(rod(V3(a), V3(b), rc, cfg.seg(10)));
        }
        for c in cs.iter().copied() {
            bands.push(at(&sphere(rc, cfg.seg(10)), V3(c)));
        }
    }
    let shell = union(&[vec![shell], bands].concat());
    // seams: raised round ribs down the long slopes, along the hips and the ridge
    let rs = cfg.pick(0.55, 0.7);
    let sg = cfg.seg(12);
    let mut seams = vec![rod(v(-NT_RX, 0.0, NT_ZR - 0.15), v(NT_RX, 0.0, NT_ZR - 0.15), rs * 1.2, sg)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            seams.push(rod(v(sx * NT_RX, 0.0, NT_ZR - 0.15), v(sx * NT_HX, sy * NT_HY, NT_ZE - 0.15), rs, sg));
        }
    }
    for x in arange(-NT_RX + 3.0, NT_RX - 1.0, 3.0) {
        for sy in [-1.0, 1.0] {
            seams.push(rod(v(x, 0.0, NT_ZR - 0.15), v(x, sy * NT_HY, NT_ZE - 0.15), rs * 0.85, sg));
        }
    }
    // one seam down the middle of each end slope
    for sx in [-1.0, 1.0] {
        seams.push(rod(v(sx * NT_RX, 0.0, NT_ZR - 0.15), v(sx * NT_HX, 0.0, NT_ZE - 0.15), rs * 0.85, sg));
    }
    let seams = &union(&seams)
        ^ &hull(&[
            bx(-NT_HX, NT_HX, -NT_HY, NT_HY, NT_ZE - 0.01, NT_ZE),
            bx(-NT_RX, NT_RX, -0.01, 0.01, NT_ZR + 2.0, NT_ZR + 2.01),
            bx(-NT_HX - 2.0, NT_HX + 2.0, -NT_HY - 2.0, NT_HY + 2.0, NT_ZE + 0.6, NT_ZE + 0.61),
        ]);
    // scalloped valance round the eaves (vertical, so it prints without supports)
    let vt = cfg.pick(1.0, 1.2);
    let val = &bx(-NT_HX, NT_HX, -NT_HY, NT_HY, NT_ZE - NT_VAL, NT_ZE + 0.05)
        - &bx(-NT_HX + vt, NT_HX - vt, -NT_HY + vt, NT_HY - vt, NT_ZE - NT_VAL - 1.0, NT_ZE + 1.0);
    let mut sc: Vec<Manifold> = Vec::new();
    let rsc = 1.4;
    for u_ in arange(-NT_HX + 2.6, NT_HX - 1.0, 4.0) {
        sc.push(cyl_y(u_, NT_ZE - NT_VAL, rsc, -NT_HY - 1.0, NT_HY + 1.0, cfg.seg(24)));
    }
    for v_ in arange(-NT_HY + 2.5, NT_HY - 1.0, 4.0) {
        sc.push(cyl_x(v_, NT_ZE - NT_VAL, rsc, -NT_HX - 1.0, NT_HX + 1.0, cfg.seg(24)));
    }
    let val = diff(&val, &sc);
    // tassels at the corners of the valance
    let tas = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(sphere(cfg.pick(0.8, 1.0), cfg.seg(12)).translate(
                    sx * (NT_HX - 0.5),
                    sy * (NT_HY - 0.5),
                    NT_ZE - NT_VAL - 0.4,
                ));
            }
        }
        list
    };
    // finial knobs on the ridge-pole tips, standing through the ridge
    let mut fin: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        fin.extend([
            cyl(sx * NT_RX, 0.0, NT_ZR - 1.0, 0.9, 2.2, cfg.seg(16)),
            sphere(1.3, cfg.seg(16)).translate(sx * NT_RX, 0.0, NT_ZR + 2.2),
            cone(sx * NT_RX, 0.0, NT_ZR + 3.2, cfg.pick(0.5, 0.6), 0.3, 1.6, cfg.seg(12)),
        ]);
    }
    // 45-degree bosses under the ridge with sockets for the ridge-pole tips
    let (mut bosses, mut sockets) = (Vec::new(), Vec::new());
    for [x, y, zt] in ridge_poles(cfg) {
        let zu = NT_ZR - d_;
        let rb = 3.2;
        bosses.push(&cone(x, y, zu - rb, 0.01, rb, rb + 0.01, cfg.seg(24)) ^ &tent_hull(0.0));
        bosses.push(&cone(x, y, zt, 2.1, 2.1 + (zu - zt), zu - zt, cfg.seg(24)) ^ &tent_hull(0.0));
        sockets.push(cyl(x, y, zt - 0.5, cfg.pick(0.6, 0.7) + cfg.pick(0.15, 0.25), 2.0 + 0.5 + 0.3, cfg.seg(16)));
    }
    let cover = diff(&union(&[vec![shell, seams, val], tas, fin, bosses].concat()), &sockets);
    cover.translate(0.0, NT_Y, 0.0)
}
