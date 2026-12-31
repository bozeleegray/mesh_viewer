//! Kayak Boathouse (3x1). Pieces: base, roof.
//!
//! Detail pass (#2790): the hunter practices in the hide boat, which still stands on its trestles. Harpoon in one hand, the
//! other over his eyes, he looks out for a walrus. It sits right behind him, holds the paddle and looks out as he does. Only
//! the puffin on the bow, which looks the other way, has noticed.
use crate::geom::{M3, UP, V3, basis, linspace, rot, v};
use crate::kits::arctic_walls::{G, H, LP, LX, TW, drift, inner_log_lines, logs_x, logs_y, snow_roof};
use crate::kits::desert::{lip, lip_gap, xprism};
use crate::kits::folk::{Clip, Local, Mouth, curve, face, grip, hoop, shoe, two_bone};
use crate::kits::village::{arange, at, bx, cyl, cylinder, diff, hull, rod, section, solid, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, add, smax, sub};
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
/// umiak keel height on the trestles
const KEEL: f64 = TZ + 0.9 - 0.3;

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
    parts.push(umiak(cfg).translate(0.0, UY, KEEL));
    parts.extend([hunter(cfg), walrus(cfg), walrus_paddle(cfg), puffin(cfg)].map(|ops| sculpted(cfg, &ops)));
    // snow drifts against the front ends of the end walls
    for sx in [-1.0, 1.0] {
        parts.push(drift(cfg, sx * (BX - 1.0), BYF - 0.4, SNOW - 0.1, 2.4, 1.2, cfg.pick(1.6, 1.6), 0.0));
    }
    &union(&parts) ^ &bx(-G * 1.5, G * 1.5, -H, H, 0.0, 200.0)
}

// ---------------------------------------------------------------- the crew of the umiak; its bow is at -X

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The hunter's frame: the middle of the front thwart, on its top. He faces the bow, his left side is the open front.
fn hunter_place() -> Local {
    Local::new(v(-12.0, UY, KEEL + UD - 1.6), rot(0.0, 0.0, -90.0), 1.0)
}

/// The walrus's frame, on the bottom of the boat amidships; it faces the bow too.
fn walrus_place() -> Local {
    Local::new(v(0.0, UY, KEEL + 1.0), rot(0.0, 0.0, -90.0), 1.0)
}

/// The puffin's frame, on the raised tip of the bow; it faces the crew.
fn puffin_place() -> Local {
    Local::new(v(1.2 - UL / 2.0, UY, KEEL + UD + 0.85), rot(0.0, 0.0, 90.0), 1.0)
}

/// Harpoon of the hunter, from its butt in the boat to its point, in his frame.
const HARPOON: [[f64; 3]; 2] = [[2.2, -3.2, -1.7], [3.9, -5.2, 15.5]];

/// Roll of fur along a line.
fn fur_roll(cfg: &Cfg, pts: &[V3]) -> Vec<Op> {
    let mut o = vec![add(curve(pts, &[cfg.pick(0.42, 0.5)]), 0.1)];
    o.extend(pts.iter().map(|&p| add(Sphere(p, cfg.pick(0.58, 0.66)), 0.1)));
    o
}

/// Sleeve of the hunter from the shoulder on side s to the wrist, with a fur cuff.
fn sleeve(cfg: &Cfg, k: &Local, s: f64, wrist: V3, pole: V3) -> Vec<Op> {
    let sh = k.p(2.0 * s, -0.4, 7.4);
    let (e, w) = two_bone(sh, wrist, 3.7, 3.6, pole);
    let d = (w - e).unit();
    let cuff = w - d * 0.7;
    vec![
        add(Cone(sh, e, 1.45, 1.25), 0.35),
        add(Cone(e, cuff, 1.25, 1.0), 0.2),
        add(hoop(cuff, d, 0.85, cfg.pick(0.42, 0.5)), 0.08),
        add(Cone(cuff, w, 0.65, 0.55), 0.1),
        // seams of the gutskin
        add(hoop(sh.lerp(e, 0.6), e - sh, 1.28, cfg.pick(0.2, 0.32)), 0.12),
        add(hoop(e.lerp(cuff, 0.4), d, 1.1, cfg.pick(0.2, 0.32)), 0.12),
    ]
}

/// The hunter on the front thwart in his parka, about 14 high as he sits.
fn hunter(cfg: &Cfg) -> Vec<Op> {
    let k = hunter_place();
    let welt = cfg.pick(0.2, 0.32);
    let mut o = vec![
        add(k.ell([0.0, 0.1, 1.5], [2.8, 2.6, 1.9]), 0.0),
        add(k.cone([0.0, 0.1, 2.0], [0.0, -0.3, 7.0], 2.35, 2.0), 0.4),
        add(k.cone([-1.9, -0.4, 7.3], [1.9, -0.4, 7.3], 1.35, 1.35), 0.5),
        add(k.cone([0.0, -0.3, 8.0], [0.0, -0.8, 10.4], 1.5, 1.6), 0.3),
        // belt
        add(hoop(k.p(0.0, 0.07, 2.6), k.dir(0.0, -0.08, 1.0), 2.3, cfg.pick(0.38, 0.48)), 0.1),
    ];
    // seams between the strips of gut
    for (z, r) in cfg.choose(vec![(3.9, 2.24), (5.1, 2.14), (6.2, 2.06)], vec![(4.2, 2.2), (5.8, 2.08)]) {
        o.push(add(hoop(k.p(0.0, 0.1 - 0.08 * (z - 2.0), z), k.dir(0.0, -0.08, 1.0), r, welt), 0.12));
    }
    // legs, knees up, boots on the bottom of the boat
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = (k.p(1.2 * s, -0.4, 1.4), k.p(1.45 * s, -3.9, 3.2), k.p(0.9 * s, -4.3, -1.45));
        o.push(add(Cone(hip, knee, 1.25, 1.1), 0.25));
        o.push(add(Cone(knee, ankle, 1.05, 0.8), 0.15));
        o.push(add(hoop(knee.lerp(ankle, 0.35), ankle - knee, 0.92, cfg.pick(0.36, 0.45)), 0.08));
        o.extend(shoe(ankle, k.dir(0.0, -1.0, 0.0), 0.8));
    }
    // hem, over the thighs in front
    let hem: Vec<V3> = linspace(0.0, 360.0, 25)
        .map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            k.p(2.75 * s, 0.1 - 2.75 * c, 0.75 + 3.0 * c.max(0.0).powi(2))
        })
        .collect();
    o.extend(fur_roll(cfg, &hem));

    // left hand round the harpoon
    let [butt, point] = HARPOON.map(|p| k.at(V3(p)));
    let (d, r) = ((point - butt).unit(), cfg.r_haft(0.45));
    o.push(add(Cone(butt, point - d * 3.0, r, r), 0.05));
    o.push(add(Cone(point - d * 3.4, point - d * 1.2, 0.62, 0.5), 0.05));
    for t in cfg.choose(vec![3.6, 3.1], vec![3.4]) {
        o.push(add(hoop(point - d * t, d, 0.52, cfg.pick(0.24, 0.36)), 0.04));
    }
    // head with its barb toward the bow
    let bow = k.dir(0.0, -1.0, 0.0).perp(d);
    o.push(add(Ellipsoid(point, v(cfg.pick(0.42, 0.52), 0.85, 1.9), basis(d, bow)), 0.08));
    o.push(add(Cone(point + bow * 0.4, point - d * 1.3 + bow * 1.05, 0.45, cfg.pick(0.32, 0.5)), 0.08));
    let c = butt.lerp(point, 0.45);
    let out = k.dir(1.0, 0.25, 0.0).perp(d);
    o.extend(grip(cfg, c, d, out, r - 0.05, 1.0, 1.0));
    o.extend(sleeve(cfg, &k, 1.0, c + out * 0.7 + k.dir(0.0, 1.0, -0.1) * 0.7, k.dir(1.0, 0.4, -1.0)));

    // head in its hood
    let l = Local::new(k.p(0.0, -1.1, 11.4), k.r * rot(-4.0, 0.0, 0.0), 1.0);
    o.extend(face(cfg, &l, Mouth::Shut, (0.0, 0.0), (0.4, 0.45), 0.0));
    let bag = crate::union![0.8; l.ell([0.0, 0.55, 0.35], [2.55, 2.4, 2.6]), l.sphere([0.0, 1.4, 1.9], 1.0), l.ell([0.0, 0.8, -1.8], [2.1, 1.8, 1.4])];
    let (lo, hi) = bag.bbox();
    let front = l.p(0.0, -0.9, 0.0);
    o.push(add(Func(move |p: V3| smax(bag.at(p), (front - p).dot(l.r.0[1]), 0.3), lo, hi), 0.12));
    let trim: Vec<V3> = linspace(0.0, 360.0, 21)
        .map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            l.p(2.2 * s, -0.9, 0.05 + 2.4 * c)
        })
        .collect();
    o.extend(fur_roll(cfg, &trim));

    // right hand over the eyes, its edge on the brow
    o.push(add(l.ell([-1.5, -2.5, 1.35], [0.95, 0.85, cfg.pick(0.4, 0.5)]), 0.1));
    for (y, x) in cfg.choose(vec![(-1.95, 0.75), (-2.45, 1.0), (-2.95, 0.9), (-3.4, 0.55)], vec![(-2.0, 0.8), (-2.75, 1.0), (-3.5, 0.6)]) {
        let f = cfg.pick(0.32, 0.5);
        o.push(add(l.cone([-1.4, 0.8 * y - 0.45, 1.4], [x, y, 1.35], f, f), 0.06));
    }
    let wrist = l.p(-2.5, -2.2, 1.0);
    o.push(add(Cone(wrist, l.p(-1.6, -2.45, 1.3), 0.55, 0.5), 0.15));
    o.extend(sleeve(cfg, &k, -1.0, wrist, k.dir(-0.7, -0.8, -0.2)));
    o
}

/// The walrus, about 18 high, its hind flippers over the rear thwart.
fn walrus(cfg: &Cfg) -> Vec<Op> {
    let k = walrus_place();
    let toe = cfg.pick(0.38, 0.5);
    let mut o = vec![
        add(k.ell([0.0, 1.0, 4.0], [4.5, 4.5, 3.8]), 0.0),
        add(k.cone([0.0, 0.2, 5.5], [0.0, -0.7, 11.2], 4.0, 3.1), 1.0),
        add(k.cone([0.0, -0.8, 11.5], [0.0, -2.0, 14.8], 3.0, 2.3), 0.8),
        add(k.cone([0.0, 3.0, 3.8], [0.0, 9.0, 3.3], 3.2, 1.5), 0.8),
    ];
    // hind flippers, spread
    for s in [-1.0, 1.0] {
        for (x, y) in [(0.7, 13.0), (1.6, 12.8), (2.4, 12.2)] {
            o.push(add(k.cone([0.5 * s, 9.2, 3.3], [x * s, y, 3.05], 0.8, 0.5), 0.15));
        }
    }
    // rolls of fat across the chest and the back of the neck
    for (z, r, y) in [(7.4, 3.72, -0.1), (9.3, 3.42, -0.4), (11.4, 3.08, -0.75)] {
        for turn in [0.0, 180.0] {
            let fold: Vec<[f64; 3]> = linspace(-62.0, 62.0, 9)
                .map(|a| {
                    let (s, c) = (a + turn).to_radians().sin_cos();
                    [r * s, y - r * c, z - 0.5 * a.to_radians().cos()]
                })
                .collect();
            let w = cfg.pick(0.22, 0.3);
            o.push(sub(k.tube(&fold, &[0.08, w, w, 0.08]), 0.25));
        }
    }

    let h = walrus_head();
    o.push(add(h.ell([0.0, 0.0, 0.0], [2.3, 2.5, 2.2]), 0.5));
    o.push(add(h.ell([0.0, -1.7, -1.6], [0.95, 0.95, 0.75]), 0.2)); // chin
    for s in [-1.0, 1.0] {
        // tusks, then the pads of the whiskers over their roots
        o.push(add(h.tube(&[[0.85 * s, -2.7, -1.2], [1.0 * s, -3.2, -3.0], [1.05 * s, -3.0, -4.8]], &[0.6, 0.52, cfg.pick(0.36, 0.5)]), 0.05));
        o.push(add(h.ell([0.9 * s, -2.2, -0.6], [1.2, 1.2, 1.1]), 0.12));
        o.push(add(h.sphere([1.15 * s, -1.75, 0.7], 0.46), 0.04));
        if !cfg.fdm {
            // lid, whisker roots
            o.push(sub(h.tube(&[[0.7 * s, -2.12, 0.95], [1.2 * s, -2.1, 1.12], [1.65 * s, -1.6, 0.95]], &[0.12]), 0.04));
            for (x, z) in [(0.5, -0.4), (0.95, -0.3), (1.4, -0.45), (0.55, -0.85), (1.05, -0.8), (1.5, -0.95)] {
                let y = -2.2 - 1.2 * (1.0 - f64::powi((x - 0.9) / 1.2, 2) - f64::powi((z + 0.6) / 1.1, 2)).max(0.0).sqrt();
                o.push(sub(h.sphere([x * s, y, z], 0.14), 0.02));
            }
            // bristles that hang from the pads
            for x in [0.3, 1.5, 1.85] {
                o.push(add(h.cone([x * s, -2.75, -1.1], [(x + 0.15) * s, -3.05, -2.2], 0.32, 0.3), 0.05));
            }
        }
    }
    o.push(add(h.ell([0.0, -2.95, 0.3], [0.72, 0.5, 0.45]), 0.12)); // nose
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(h.sphere([0.3 * s, -3.42, 0.35], 0.15), 0.03));
        }
    }

    // right fore flipper over the eyes, as the hunter does it
    let (sh, elbow, wrist) = (k.p(-2.7, -1.2, 10.9), k.p(-4.0, -3.0, 13.3), h.p(-2.5, -2.2, 1.6));
    o.push(add(Cone(sh, elbow, 1.6, 1.15), 0.5));
    o.push(add(Cone(elbow, wrist, 1.1, 0.75), 0.2));
    for (y, x) in [(-1.7, 0.9), (-2.4, 1.3), (-3.1, 0.9)] {
        o.push(add(Cone(wrist, h.p(x, y, 1.75), 0.65, toe + 0.05), 0.15));
    }
    // left one round the paddle
    let [_, hold, _] = paddle_line();
    let (sh, elbow) = (k.p(2.8, -1.0, 10.6), k.p(5.0, -0.9, 8.4));
    let palm = hold + k.dir(-0.3, 1.0, 0.0) * 0.75;
    o.push(add(Cone(sh, elbow, 1.6, 1.15), 0.5));
    o.push(add(Cone(elbow, palm, 1.1, 0.75), 0.2));
    for z in [-0.8, 0.0, 0.8] {
        let over = [palm, hold + k.dir(1.0, 0.1, 0.0) * 0.75 + UP * z, hold + k.dir(0.1, -1.0, 0.0) * 0.8 + UP * (1.1 * z)];
        o.push(add(curve(&over, &[0.62, 0.5, toe]), 0.12));
    }
    o
}

/// Head of the walrus, muzzle toward -y.
fn walrus_head() -> Local {
    let k = walrus_place();
    Local::new(k.p(0.0, -2.4, 15.4), k.r * rot(-4.0, 0.0, 0.0), 1.0)
}

/// The paddle of the walrus: top, hand, lower end. It leans on the gunwale and digs into the snow.
fn paddle_line() -> [V3; 3] {
    let (hold, low) = (v(-2.5, -9.3, 16.0), v(2.5, -11.2, SNOW - 0.3));
    [hold + (hold - low).unit() * 4.6, hold, low]
}

fn walrus_paddle(cfg: &Cfg) -> Vec<Op> {
    let [top, _, low] = paddle_line();
    let (d, r, t) = ((low - top).unit(), cfg.r_haft(0.5), cfg.pick(0.45, 0.55));
    // the blade lies flat to the front: there is no room for it across
    let m: M3 = basis(d, v(0.0, -1.0, 0.0));
    let c = low - d * 3.7;
    vec![
        add(Cone(top, low - d * 2.0, r, r), 0.0),
        add(Clip(Ellipsoid(c, v(1.8, 3.0, 4.0), m), Cuboid(c, v(2.0, t, 4.2), 0.1, m), 0.15), 0.15),
        add(Cone(top - m.0[0] * 1.2, top + m.0[0] * 1.2, r, r), 0.1),
    ]
}

/// The puffin, 7 high, leans out to see past the hunter.
fn puffin(cfg: &Cfg) -> Vec<Op> {
    let k = puffin_place();
    let thin = cfg.pick(0.32, 0.5);
    // the front is on its right
    let h = Local::new(k.p(-0.55, -0.45, 5.5), k.r * rot(0.0, -14.0, 0.0), 1.0);
    let mut o = vec![
        add(k.ell_r([-0.1, 0.1, 2.6], [1.5, 1.55, 2.1], rot(-12.0, -8.0, 0.0)), 0.0),
        add(k.cone([-0.3, -0.1, 3.8], [-0.5, -0.4, 5.2], 1.15, 1.0), 0.4),
        add(k.cone([0.0, 1.2, 1.6], [0.1, 2.3, 1.2], 0.7, thin + 0.1), 0.2), // tail
        add(h.ell([0.0, 0.0, 0.0], [1.2, 1.3, 1.2]), 0.2),
        // the high, narrow beak
        add(h.ell([0.0, -1.5, -0.2], [cfg.pick(0.42, 0.52), 1.35, 0.85]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.5 * s, 0.0, 1.2], [0.5 * s, 0.0, 0.2], 0.6, 0.48), 0.1));
        o.push(add(k.ell([0.5 * s, -0.2, 0.15], [0.5, 0.85, 0.36]), 0.06));
        // wings, a little away from the body in alarm
        let r = if s > 0.0 { 12.0 } else { -16.0 };
        o.push(add(k.ell_r([1.5 * s - 0.15, 0.4, 2.8], [cfg.pick(0.42, 0.52), 1.0, 1.7], rot(0.0, -r, 0.0)), 0.12));
        // pale cheek, wide eye
        o.push(add(h.ell([0.72 * s, -0.45, 0.05], [0.55, 0.65, 0.8]), 0.04));
        o.push(add(h.sphere([1.0 * s, -0.62, 0.3], cfg.pick(0.34, 0.45)), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.34 * s, -0.72, 0.32], 0.13), 0.02));
            // bands of the beak
            for y in [-1.65, -2.1] {
                o.push(sub(h.tube(&[[0.42 * s, y, 0.6], [0.5 * s, y - 0.15, -0.2], [0.42 * s, y, -0.95]], &[0.13]), 0.03));
            }
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// Each of the crew is one body that sits in the boat, inside its hull, and clear of the others, of the kayaks behind and
    /// of the roof. The paddle joins the walrus and stands in the snow.
    #[test]
    fn the_walrus_is_on_board() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let boat = umiak(cfg).translate(0.0, UY, KEEL);
            let [man, beast, oar, bird] = [hunter(cfg), walrus(cfg), walrus_paddle(cfg), puffin(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("hunter", &man), ("walrus", &beast), ("paddle", &oar), ("puffin", &bird)] {
                assert!(whole(m), "{name}, fdm {fdm}");
                let e = bounds(m);
                assert!(e[1] > 0.1 - H && e[4] < 3.2 && e[5] < BZT - 1.0, "{name} {e:?}, fdm {fdm}");
            }
            let full = boat.hull();
            for (name, m, touch) in [("hunter", &man, 1.0), ("walrus", &beast, 1.0), ("puffin", &bird, 0.05)] {
                assert!((m ^ &boat).volume() > touch, "{name} floats, fdm {fdm}");
                let out = (&(m ^ &bx(-50.0, 50.0, -H, H, 0.0, KEEL + UD - 0.6)) - &full).volume();
                assert!(out < 0.02, "{name} sticks {out} out of the hull, fdm {fdm}");
            }
            assert!((&beast ^ &oar).volume() > 0.5, "nobody holds the paddle, fdm {fdm}");
            let e = bounds(&oar);
            assert!(e[2] > 0.8 && e[2] < SNOW - 0.1, "{e:?}, fdm {fdm}");
            assert!((&man ^ &beast).is_empty() && (&man ^ &oar).is_empty() && (&man ^ &bird).is_empty(), "fdm {fdm}");
            assert!(bounds(&bird)[0] > 0.8 - BIX, "the puffin is in the wall, fdm {fdm}");
        }
    }
}
