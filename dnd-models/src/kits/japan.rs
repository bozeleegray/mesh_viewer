//! Parts shared by the Japan-Inspired Village.
use crate::geom::{interp, linspace, v, M3, V3};
use crate::kits::village::{
    arange, at, bevel_plate, bx, cone, cyl, cyl_x, cylinder, diff, hull, linspace_open, minmax, prism, prism_on, rod, sphere,
    union, G,
};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// plate top
pub const PH: f64 = 3.2;
/// top of the ground plate
pub const ZB: f64 = 1.6;
/// post center |x|
pub const PX: f64 = 15.0;
/// post radius at the foot / top
pub const PR0: f64 = 1.85;
/// lower-lintel bottom
pub const ZS: f64 = 36.5;
/// post radius at the foot / top
pub const PR1: f64 = 1.6;
/// tie-beam bottom
pub const ZN: f64 = 29.0;
/// upper-lintel half span
pub const KX: f64 = 24.1;
/// upper-lintel bottom at the center
pub const ZK: f64 = 38.7;
pub const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);

/// Packed-earth texture: shallow round pits scattered over a horizontal surface at height z.
pub fn pits(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, density: f64) -> Manifold {
    let [r0, r1] = cfg.choose([0.35, 0.6], [0.6, 0.85]);
    let dep = cfg.pick(0.3, 0.45);
    let n = ((x1 - x0) * (y1 - y0) * density / 4.0) as i64;
    let pts = (0..n).map(|_| [rng.uniform(x0 + 1.0, x1 - 1.0), rng.uniform(y0 + 1.0, y1 - 1.0)]).collect::<Vec<_>>();
    union(&pts.iter().copied().map(|[x, y]| cyl(x, y, z - dep, rng.uniform(r0, r1), dep + 1.0, 12)).collect::<Vec<_>>())
}

/// Weathered garden stone: hull of a few squashed spheres jittered about rx x ry x h, cut flat
/// at the bottom, sunk 0.4 mm into the surface it stands on.
pub fn rock(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng, yaw: f64) -> Manifold {
    let s = cfg.seg(16);
    let mut blobs: Vec<Manifold> = Vec::new();
    for _ in 0..6 {
        let (cx, cy) = (rng.uniform(-0.35, 0.35) * rx, rng.uniform(-0.35, 0.35) * ry);
        let cz = rng.uniform(0.25, 0.65) * h;
        blobs.push(
            sphere(1.0, s)
                .scale(rx * rng.uniform(0.55, 0.75), ry * rng.uniform(0.55, 0.75), h * rng.uniform(0.4, 0.55))
                .translate(cx, cy, cz),
        );
    }
    let r = &hull(&blobs) ^ &bx(-2.0 * rx, 2.0 * rx, -2.0 * ry, 2.0 * ry, 0.0, 2.0 * h);
    r.rotate(0.0, 0.0, yaw).translate(x, y, z - 0.4)
}

/// Face-local split curtain hanging from a rod just outside the wall face: `panels` cloth panels
/// separated by slits, each with a soft fold relief and a hem band; a round crest on the middle panel.
pub fn curtain(cfg: &Cfg, u0: f64, u1: f64, z_top: f64, drop: f64, panels: i64) -> Manifold {
    let th = cfg.fdm_min(0.6, 1.0);
    let y0 = -1.2 - th;
    let rod = cyl_x(-1.2 - th / 2.0, z_top + 0.4, cfg.r_haft(0.55), u0 - 1.2, u1 + 1.2, cfg.seg(48));
    let brackets = [u0 - 0.8, u1 + 0.8]
        .into_iter()
        .map(|u_| bx(u_ - 0.5, u_ + 0.5, -1.2 - th - 0.4, 0.05, z_top - 0.4, z_top + 1.2))
        .collect::<Vec<_>>();
    let slit = cfg.pick(0.5, 0.8);
    // a fold is a rib: 0.6 mm is below the FDM minimum (#1280)
    let fw = cfg.fdm_min(0.6, 1.1);
    let pw = (u1 - u0 - (panels as f64 - 1.0) * slit) / panels as f64;
    let mut parts = [vec![rod], brackets].concat();
    for i in 0..panels {
        let a = u0 + i as f64 * (pw + slit);
        let panel = bx(a, a + pw, y0, -1.2, z_top - drop, z_top + 0.5);
        let folds = linspace(a + 1.0, a + pw - 1.0, 3)
            .map(|x| bx(x - fw / 2.0, x + fw / 2.0, y0 - cfg.pick(0.25, 0.4), y0 + 0.05, z_top - drop + 1.4, z_top - 0.6))
            .collect::<Vec<_>>();
        let hem = bx(a, a + pw, y0 - cfg.pick(0.25, 0.4), y0 + 0.05, z_top - drop, z_top - drop + cfg.fdm_min(0.8, 1.1));
        parts.extend([panel, hem]);
        parts.extend(folds);
        if i == panels / 2 {
            let ring = cylinder(cfg.pick(0.3, 0.45), 1.8, 1.8, cfg.seg(32)).rotate(90.0, 0.0, 0.0);
            let hole = cylinder(2.0, 1.8 - cfg.pick(0.5, 0.8), 1.8 - cfg.pick(0.5, 0.8), cfg.seg(32)).rotate(90.0, 0.0, 0.0);
            parts.push((&ring - &hole.translate(0.0, 0.5, 0.0)).translate(a + pw / 2.0, y0 + 0.05, z_top - drop / 2.0 + 0.5));
        }
    }
    union(&parts)
}

/// Face-local plank door slid open along the outer wall face, with its rail above.
pub fn sliding_door(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64) -> Manifold {
    let y0 = cfg.pick(-1.0, -1.3);
    let panel = bx(x0, x1, y0, 0.05, z0, z1);
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(x0 + 2.4, x1 - 1.0, 2.4)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, y0 - 0.1, y0 + 0.3, z0 - 0.1, z1 + 0.1))
        .collect::<Vec<_>>();
    let battens = [z0 + 5.0, z1 - 6.0]
        .into_iter()
        .map(|z| bx(x0 + 0.5, x1 - 0.5, y0 - 0.5, y0 + 0.1, z, z + cfg.fdm_min(1.0, 1.2)))
        .collect::<Vec<_>>();
    let rail = bx(x0 - 14.0, x1 + 0.5, y0 - 0.6, 0.05, z1 + 0.3, z1 + 1.8);
    union(&[vec![diff(&panel, &grooves)], battens, vec![rail]].concat())
}

/// Hexagonal prism (or frustum to r2) with flats facing +-Y.
pub fn hexr(x: f64, y: f64, z: f64, r: f64, h: f64, r2: Option<f64>) -> Manifold {
    cylinder(
        h,
        r,
        match r2 {
            Some(r2) => r2,
            None => r,
        },
        6,
    )
    .translate(x, y, z)
}

/// Tall hexagonal pedestal lantern: foot, banded round column, flared platform, firebox with
/// open windows, hexagonal roof with upturned corner curls and a bud finial.
pub fn lantern_pedestal(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let mut z = PH - 0.2;
    let mut parts = vec![hexr(x, y, z, 3.8, 1.2, None), hexr(x, y, z + 1.2, 3.8, 1.0, Some(2.2))];
    z += 2.2;
    let col = cyl(x, y, z - 0.1, 1.5, 10.2, cfg.seg(24));
    let bands = [4.6, 5.6].into_iter().map(|h| cyl(x, y, z + h, 1.85, cfg.fdm_min(0.6, 1.0), cfg.seg(24))).collect::<Vec<_>>();
    parts.push(col);
    parts.extend(bands);
    z += 10.0;
    parts.extend([hexr(x, y, z, 2.0, 1.0, Some(3.4)), hexr(x, y, z + 1.0, 3.4, 0.8, None)]);
    z += 1.8;
    let fb = hexr(x, y, z, 2.8, 4.4, None);
    // resin: hollow light chamber with windows through the walls; FDM: solid box, windows recessed
    // 0.9 mm (the walls between openings would fall below two extrusion lines)
    let mut win = if cfg.fdm { Vec::new() } else { vec![cyl(x, y, z + 0.8, 1.3, 2.9, 20)] };
    let wy = if cfg.fdm { -(2.42 - 0.9) } else { -0.6 };
    let ww = cfg.pick(1.3, 1.4);
    // three rectangular openings
    for a in [0.0, 120.0, 240.0] {
        win.push(bx(-ww / 2.0, ww / 2.0, -4.0, wy, z + 0.9, z + 3.6).rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    // three round (sun) windows; FDM: 1.2 mm round recesses 0.6 mm deep (#550), leaving 0.8 mm lands
    let rw = cfg.pick(0.75, 0.6);
    let wr = if cfg.fdm { -(2.42 - 0.6) } else { wy };
    for a in [60.0, 180.0, 300.0] {
        let c = cylinder(3.2, rw, rw, 20).rotate(90.0, 0.0, 0.0).translate(0.0, wr, z + 2.3);
        win.push(c.rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    parts.push(diff(&fb, &win));
    z += 4.4;
    let et = cfg.pick(0.9, 1.3);
    let roof = union(&[hexr(x, y, z, 4.6, et, None), hexr(x, y, z + et, 4.6, 2.4, Some(0.9))]);
    let mut curls: Vec<Manifold> = Vec::new();
    for k in 0..6 {
        let a = (30.0 + 60.0 * k as f64).to_radians();
        let (cx, cy) = (x + 4.2 * a.cos(), y + 4.2 * a.sin());
        curls.push(sphere(0.65, 12).scale(1.0, 1.0, 1.3).translate(cx, cy, z + 0.9));
    }
    parts.push(roof);
    parts.extend(curls);
    z += 3.0;
    parts.extend([
        cyl(x, y, z - 0.2, 0.7, 0.8, 16),
        sphere(1.0, 20).scale(1.0, 1.0, 1.15).translate(x, y, z + 1.4),
        cone(x, y, z + 2.4, 0.45, 0.1, 0.9, 12),
    ]);
    union(&parts)
}

/// Clay-and-stone cooking stove with two pot holes and a firebox mouth on the front.
pub fn stove(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, h: f64) -> Manifold {
    let s = bx(x0, x1, y0, y1, z0 - 0.2, z0 + h);
    let cx = [0.28, 0.72].into_iter().map(|f| x0 + (x1 - x0) * f).collect::<Vec<_>>();
    let cy = (y0 + y1) / 2.0;
    let holes = cx.iter().copied().map(|x| cyl(x, cy, z0 + h - 1.6, 1.7, 3.0, 32)).collect::<Vec<_>>();
    let mouths = cx.iter().copied().map(|x| bx(x - 1.1, x + 1.1, y0 - 1.0, y0 + 1.5, z0 + 0.8, z0 + 2.8)).collect::<Vec<_>>();
    // pots sitting in the holes
    let pots = cx.iter().copied().map(|x| cyl(x, cy, z0 + h - 1.6, 1.5, 2.3, 32)).collect::<Vec<_>>();
    let rims = cx
        .iter()
        .copied()
        .map(|x| &cyl(x, cy, z0 + h + 0.5, 1.8, cfg.fdm_min(0.6, 1.0), 32) - &cyl(x, cy, z0 + h, cfg.pick(1.1, 0.6), 3.0, 24))
        .collect::<Vec<_>>();
    union(&[vec![diff(&s, &[holes, mouths].concat())], pots, rims].concat())
}

/// Beveled plate: raked gravel lines along X, a flagstone path through the gate along Y.
pub fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (fx, fy) = (G - 0.3, G / 2.0 - 0.3);
    let plate = bevel_plate(-fx, fx, -fy, fy, ZB, 0.6);
    let [gw, pitch, dep] = cfg.choose([0.4, 1.1, 0.3], [0.8, 2.6, 0.3]);
    let mut cuts: Vec<Manifold> = Vec::new();
    for y in arange(-fy + 2.0, fy - 1.6, pitch) {
        for [x0, x1] in [[-fx + 1.2, -6.4], [6.4, fx - 1.2]] {
            cuts.push(bx(x0, x1, y - gw / 2.0, y + gw / 2.0, ZB - dep, ZB + 0.1));
        }
    }
    // the straight rake stops short of the rings around the post footings
    let mut cuts = vec![diff(
        &union(&cuts),
        &[-1.0, 1.0].into_iter().map(|sx| cyl(sx * PX, 0.0, ZB - 1.0, 4.0 + pitch + 1.0, 2.0, 40)).collect::<Vec<_>>(),
    )];
    // raked rings around the two post footings
    for sx in [-1.0, 1.0] {
        for r in cfg.choose(vec![4.0, 4.0 + pitch], Vec::new()) {
            let ring = &cyl(sx * PX, 0.0, ZB - dep, r + gw / 2.0, dep + 0.2, 32)
                - &cyl(sx * PX, 0.0, ZB - dep - 0.1, r - gw / 2.0, dep + 0.4, 32);
            cuts.push(ring);
        }
    }
    let plate = diff(&plate, &cuts);
    // clear the groove pattern under the footing discs
    let plate = union(
        &[
            vec![plate],
            [-1.0, 1.0].into_iter().map(|sx| cyl(sx * PX, 0.0, ZB - dep - 0.05, 3.4, dep + 0.05, 32)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    // flagstones: irregular slabs slightly proud of the gravel
    let mut slabs: Vec<Manifold> = Vec::new();
    let [sp, gap] = cfg.choose([0.35, 0.45], [0.7, 0.8]);
    let mut y = -fy + 0.8;
    while y < fy - 2.0 {
        let h = rng.uniform(3.0, 4.6);
        let y1 = (y + h).min(fy - 0.8);
        let (xa, xb) = (rng.uniform(-5.6, -4.8), rng.uniform(4.8, 5.6));
        // split slab
        if rng.unit() < 0.5 && y1 - y > 3.2 {
            let xm = rng.uniform(-1.5, 1.5);
            slabs.extend([bx(xa, xm - gap / 2.0, y, y1, ZB - 0.2, ZB + sp), bx(xm + gap / 2.0, xb, y, y1, ZB - 0.2, ZB + sp)]);
        } else {
            slabs.push(bx(xa, xb, y, y1, ZB - 0.2, ZB + sp));
        }
        y = y1 + gap;
    }
    union(&[vec![plate], slabs].concat())
}

pub fn posts(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let x = sx * PX;
        let base = union(&[cyl(x, 0.0, ZB - 0.1, 3.2, 1.6, 40), cone(x, 0.0, ZB + 1.5, 3.2, 2.4, 0.9, 40)]);
        // metal sheath round the post foot, banded at top and bottom; a flared ring capital under the lintel
        let (q, rb) = (PR0 + cfg.pick(0.35, 0.45), cfg.pick(0.3, 0.45));
        let collar = union(&[
            cyl(x, 0.0, ZB + 2.3, q, 4.6, 40),
            cone(x, 0.0, ZB + 6.89, q, PR0 - 0.1, q - PR0 + 0.1, 40),
            cyl(x, 0.0, ZB + 2.3, q + rb, 1.0, 40),
            cone(x, 0.0, ZB + 3.29, q + rb, q, rb, 40),
            cone(x, 0.0, ZB + 5.7 - rb, q, q + rb, rb, 40),
            cyl(x, 0.0, ZB + 5.69, q + rb, 0.7, 40),
            cone(x, 0.0, ZB + 6.38, q + rb, q, rb, 40),
            cone(x, 0.0, ZS - 1.6, PR1 - 0.05, PR1 + 0.7, 0.75, 40),
            cyl(x, 0.0, ZS - 0.86, PR1 + 0.7, 1.0, 40),
        ]);
        let post = cone(x, 0.0, ZB + 2.2, PR0, PR1, ZS - ZB - 2.2 + 0.4, 40);
        parts.extend([base, collar, post]);
    }
    union(&parts)
}

/// Profile in the XZ plane extruded over y in [y0, y1].
pub fn xz(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    prism_on(poly, -y1, -y0, XZ, V3::splat(0.0))
}

pub fn ball(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, b: Option<f64>, c: Option<f64>, seg: usize) -> Manifold {
    sphere(1.0, cfg.seg(seg)).scale(a, b.unwrap_or(a), c.unwrap_or(a)).translate(x, y, z)
}

/// Solid through convex (y, z) sections at the stations xs (hulls between neighbors).
pub fn sweep(xs: &[f64], section: &dyn Fn(i64) -> Vec<[f64; 2]>) -> Manifold {
    let slabs = xs.iter().copied().enumerate().map(|(k, x)| prism(&section(k as i64), x - 0.01, x + 0.01)).collect::<Vec<_>>();
    union(&slabs.windows(2).map(|w| (&w[0], &w[1])).map(|(a, b)| hull(&[a.clone(), b.clone()])).collect::<Vec<_>>())
}

pub fn beams(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    // tie beam: passes through both posts, wedged outside each post
    let (nh, nd) = (2.0, cfg.pick(1.2, 1.4));
    parts.push(bx(-PX - 4.6, PX + 4.6, -nd, nd, ZN, ZN + nh));
    for sx in [-1.0, 1.0] {
        let xw = sx * (PX + PR1 + 0.7);
        let ww = cfg.pick(0.5, 0.7);
        parts.push(bx(xw - ww, xw + ww, -nd - 0.3, nd + 0.3, ZN - 0.6, ZN + nh + 0.6));
        // metal sleeve over the beam end
        let (e, pr) = (sx * (PX + 4.6), cfg.pick(0.3, 0.45));
        let [x0, x1] = minmax(e - sx * 1.3, e + sx * pr);
        parts.push(bx(x0, x1, -nd - pr, nd + pr, ZN - pr, ZN + nh + pr));
    }
    // lower lintel: straight, slightly beveled ends
    let sd = 1.5;
    // its top follows the upper lintel's swept underside so no thin air wedge opens between them
    let xt = linspace(KX - 2.0, -KX + 2.0, 24).collect::<Vec<_>>();
    let top = xt.iter().copied().map(|x| [x, ZK + 2.0 * (x.abs() / KX).powi(3) + 0.05]).collect::<Vec<_>>();
    let prof = [vec![[-KX + 2.6, ZS], [KX - 2.6, ZS]], top].concat();
    parts.push(xz(&prof, -sd, sd));
    // upper lintel: underside and top sweep up toward the ends, ends cut on a slant
    let n = 40;
    let xs = linspace(-KX, KX, n).collect::<Vec<_>>();
    let zb = xs.iter().copied().map(|x| ZK + 2.0 * (x.abs() / KX).powi(3)).collect::<Vec<_>>();
    let zt =
        xs.iter().copied().map(|x| ZK + 2.0 * (x.abs() / KX).powi(3) + 2.4 + 0.5 * (x.abs() / KX).powi(2)).collect::<Vec<_>>();
    let bot = xs.iter().copied().zip(zb.iter().copied()).map(|(x, z)| [x, z]).collect::<Vec<_>>();
    let top = xs.iter().copied().zip(zt.iter().copied()).map(|(x, z)| [x, z]).collect::<Vec<_>>();
    // slanted end cut: the top edge overhangs the underside by EO so the top corner stays obtuse
    // (a cut leaning the other way thinned it below 0.6 mm) and the bottom corner stays ~77 degrees
    let eo = 0.6;
    let prof = [
        bot,
        vec![[KX + eo, top[top.len() - 1][1]]],
        top.iter().rev().cloned().collect::<Vec<_>>()[1..top.iter().rev().cloned().collect::<Vec<_>>().len() - 1].to_vec(),
        vec![[-KX - eo, top[0][1]]],
    ]
    .concat();
    parts.push(xz(&prof, -2.0, 2.0));
    // sleeves on the two ends of the upper lintel, each with two studs per face
    let pr = cfg.pick(0.35, 0.5);
    for sx in [-1.0, 1.0] {
        let k = (0..n).filter(|&i| sx * xs[i] > KX - 3.4).map(|i| i as f64).collect::<Vec<_>>();
        let lo = k.iter().copied().map(|i| [xs[i as usize], zb[i as usize] - pr]).collect::<Vec<_>>();
        let hi = k.iter().copied().map(|i| [xs[i as usize], zt[i as usize]]).collect::<Vec<_>>();
        let poly: Vec<[f64; 2]>;
        if sx > 0.0 {
            poly = [lo.clone(), vec![[KX + eo + pr, hi[hi.len() - 1][1]]], hi.iter().rev().cloned().collect::<Vec<_>>()].concat();
        } else {
            poly = [lo, hi.iter().rev().cloned().collect::<Vec<_>>(), vec![[-KX - eo - pr, hi[0][1]]]].concat();
        }
        parts.push(xz(&poly, -2.0 - pr, 2.0 + pr));
        if !cfg.fdm {
            let xc = sx * (KX - 1.5);
            for sy in [-1.0, 1.0] {
                for j in [0.35, 1.25] {
                    parts.push(ball(cfg, xc, sy * (2.0 + pr), ZK + 1.6 + 1.3 * j, 0.5, Some(0.35), Some(0.5), 20));
                }
            }
        }
    }
    // roof board on the upper lintel: overhanging eaves with a 45-degree underside, two slopes and a ridge
    let xc =
        [vec![-KX - eo - 0.5], xs[1..xs.len() - 1].iter().copied().map(|x| x).collect::<Vec<_>>(), vec![KX + eo + 0.5]].concat();
    let zc_ = xc.iter().copied().map(|x| interp(x, &xs, &zt)).collect::<Vec<_>>();
    let (ye, eh) = (2.0 + cfg.pick(0.8, 1.0), cfg.pick(0.7, 1.0));
    let roof = |i: i64| -> Vec<[f64; 2]> {
        let z = zc_[i as usize];
        vec![
            [-2.0, z - 0.3],
            [2.0, z - 0.3],
            [ye, z - 0.3 + ye - 2.0],
            [ye, z - 0.3 + ye - 2.0 + eh],
            [0.8, z + 2.3],
            [-0.8, z + 2.3],
            [-ye, z - 0.3 + ye - 2.0 + eh],
            [-ye, z - 0.3 + ye - 2.0],
        ]
    };
    let ridge = |i: i64| -> Vec<[f64; 2]> {
        let z = zc_[i as usize];
        vec![[-0.8, z + 1.6], [0.8, z + 1.6], [0.8, z + 2.7], [0.4, z + 3.1], [-0.4, z + 3.1], [-0.8, z + 2.7]]
    };
    parts.extend([sweep(&xc, &roof), sweep(&xc, &ridge)]);
    // central strut with a framed name board
    parts.push(bx(-1.3, 1.3, -1.0, 1.0, ZN + nh - 0.1, ZS + 0.1));
    let (bw, bh) = (4.6, 5.0);
    let zc = (ZN + nh + ZS) / 2.0;
    let board = bx(-bw / 2.0, bw / 2.0, -1.6, -0.6, zc - bh / 2.0, zc + bh / 2.0);
    let frame_in = bx(
        -bw / 2.0 + cfg.pick(0.6, 1.0),
        bw / 2.0 - cfg.pick(0.6, 1.0),
        -1.7,
        -1.3,
        zc - bh / 2.0 + cfg.pick(0.6, 1.0),
        zc + bh / 2.0 - cfg.pick(0.6, 1.0),
    );
    let board = &board - &frame_in;
    // raised crest on the recessed panel (a ring around a boss, an abstract mark rather than lettering)
    let (cr, rw) = (1.7, cfg.pick(0.5, 0.7));
    let th = linspace_open(0.0, 2.0 * PI, 36).collect::<Vec<_>>();
    let outer = th.iter().copied().map(|t| [cr * t.cos(), zc + cr * t.sin()]).collect::<Vec<_>>();
    let inner = th.iter().copied().map(|t| [(cr - rw) * t.cos(), zc + (cr - rw) * t.sin()]).collect::<Vec<_>>();
    let boss = th.iter().copied().map(|t| [0.6 * t.cos(), zc + 0.6 * t.sin()]).collect::<Vec<_>>();
    let crest = diff(&xz(&outer, -1.5, -1.25), &[xz(&inner, -1.6, -1.1)]);
    let board = union(&[board, crest, xz(&boss, -1.5, -1.25)]);
    parts.push(board);
    // the board's own little roof, against the lintel, and two battens across its back
    parts.push(prism(
        &[
            [-0.7, zc + bh / 2.0 - 0.1],
            [-1.6, zc + bh / 2.0 - 0.1],
            [-2.5, zc + bh / 2.0 + 0.6],
            [-2.5, zc + bh / 2.0 + 1.3],
            [-1.4, zc + bh / 2.0 + 2.1],
            [-0.7, zc + bh / 2.0 + 2.1],
        ],
        -bw / 2.0 - 0.9,
        bw / 2.0 + 0.9,
    ));
    for q in [zc - 1.7, zc + 0.7] {
        parts.push(bx(-bw / 2.0 + 0.2, bw / 2.0 - 0.2, -0.7, 1.0 + cfg.pick(0.5, 0.8), q, q + 1.1));
    }
    union(&parts)
}

/// Moss cushions creeping over the plate round the footings and along the path's edge.
pub fn moss(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let mut spots = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for a in
                [rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.0 * PI)]
            {
                list.push([sx * PX + 3.6 * a.cos(), 3.6 * a.sin()]);
            }
        }
        list
    };
    for sx in [-1.0, 1.0] {
        for _ in 0..5 {
            spots.push([sx * rng.uniform(5.6, 6.6), rng.uniform(-10.0, 10.0)]);
        }
    }
    for sx in [-1.0, 1.0] {
        for _ in 0..4 {
            spots.push([sx * rng.uniform(17.8, 23.0), rng.uniform(-2.8, 2.6)]);
        }
    }
    for [x, y] in spots.iter().copied() {
        for _ in 0..3 {
            let q = rng.uniform(0.8, 1.5);
            out.push(ball(
                cfg,
                x + rng.uniform(-0.9, 0.9),
                y + rng.uniform(-0.9, 0.9),
                ZB - 0.1,
                q,
                Some(q * rng.uniform(0.8, 1.1)),
                Some(q * 0.55),
                14,
            ));
        }
    }
    &union(&out) ^ &bx(-G + 1.2, G - 1.2, -G / 2.0 + 1.2, G / 2.0 - 1.2, ZB - 0.3, ZB + 3.0)
}

/// Seated stone fox on a two-step plinth, turned a little toward the path (s = side, -1 / +1).
pub fn fox(cfg: &Cfg, x: f64, y: f64, s: f64) -> Manifold {
    let z = ZB + 4.6;
    let plinth = union(&[
        bx(-2.7, 2.7, -3.2, 3.2, ZB - 0.4, ZB + 1.0),
        bx(-2.0, 2.0, -2.5, 2.5, ZB + 0.9, z - 1.2),
        hull(&[bx(-2.0, 2.0, -2.5, 2.5, z - 1.5, z - 1.3), bx(-2.5, 2.5, -3.0, 3.0, z - cfg.pick(0.7, 0.9), z)]),
    ]);
    let zb = z - 0.2;
    let leg = cfg.pick(0.55, 0.75);
    // trunk
    // neck
    // muzzle
    let mut fox = vec![
        hull(&[
            ball(cfg, 0.0, 1.0, zb + 1.5, 1.6, Some(1.7), Some(1.6), 20),
            ball(cfg, 0.0, -0.5, zb + 4.2, 1.15, Some(1.1), Some(1.3), 20),
        ]),
        hull(&[ball(cfg, 0.0, -0.5, zb + 4.4, 1.0, None, None, 20), ball(cfg, 0.0, -0.9, zb + 6.3, 0.95, None, None, 20)]),
        ball(cfg, 0.0, -1.1, zb + 6.9, 1.35, Some(1.3), Some(1.15), 20),
        hull(&[
            ball(cfg, 0.0, -1.5, zb + 6.7, 0.85, None, None, 20),
            ball(cfg, 0.0, -3.0, zb + 6.3, cfg.pick(0.42, 0.6), None, None, 20),
        ]),
    ];
    for k in [-1.0, 1.0] {
        fox.push(hull(&[
            ball(cfg, k * 0.7, -1.3, zb + 3.8, leg + 0.15, None, None, 20),
            ball(cfg, k * 0.75, -1.8, zb + 0.3, leg, None, None, 20),
        ]));
        fox.push(ball(cfg, k * 0.75, -2.1, zb + 0.3, leg, Some(leg + 0.35), Some(0.5), 20));
        // haunch
        fox.push(ball(cfg, k * 1.25, 0.7, zb + 1.3, 0.9, Some(1.6), Some(1.4), 20));
        fox.push(ball(cfg, k * 1.35, -0.6, zb + 0.35, 0.6, Some(1.1), Some(0.55), 20));
        let e = cfg.pick(0.35, 0.5);
        // ear
        fox.push(hull(&[
            ball(cfg, k * 0.75, -0.8, zb + 7.5, 0.65, Some(0.5), Some(0.6), 20),
            ball(cfg, k * 1.05, -0.7, zb + 9.1, e, None, None, 20),
        ]));
    }
    // the brush: up behind the back, fat in the middle
    let t = vec![
        [0.0, 2.3, 0.7, 0.8],
        [0.1, 3.0, 2.2, 1.15],
        [0.2, 2.8, 4.0, 1.25],
        [0.2, 2.2, 5.6, 1.0],
        [0.1, 1.7, 7.0, cfg.pick(0.45, 0.6)],
    ];
    let b = t.iter().copied().map(|[a, c, d, q]| ball(cfg, a, c, zb + d, q, None, None, 20)).collect::<Vec<_>>();
    for (p, q) in b.windows(2).map(|w| (&w[0], &w[1])) {
        fox.push(hull(&[p.clone(), q.clone()]));
    }
    // no slot between brush and back
    fox.push(&bx(-0.8, 0.8, 0.4, 2.6, zb, zb + 5.6) ^ &hull(&[b, fox[..1].to_vec()].concat()));
    // votive bib tied round the neck
    let bib = hull(&[
        ball(cfg, 0.0, -1.35, zb + 5.2, 1.1, Some(0.6), Some(0.45), 20),
        ball(cfg, 0.0, -1.75, zb + 3.7, 0.7, Some(0.45), Some(0.4), 20),
    ]);
    union(&[plinth, union(&[fox, vec![bib]].concat()).rotate(0.0, 0.0, s * -18.0)]).translate(x, y, 0.0)
}

/// Stone lantern: hexagonal foot, waisted shaft, flared table, pierced-looking fire box, eaved cap and jewel.
pub fn lantern(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let hexa = |r0: f64, r1: f64, z0: f64, z1: f64| -> Manifold { cylinder(z1 - z0, r0, r1, 6).translate(x, y, z0) };
    let z = ZB;
    let sr = cfg.pick(0.95, 1.2);
    let mut parts = vec![
        hexa(3.0, 3.0, z - 0.4, z + 0.9),
        hexa(2.6, sr + 0.3, z + 0.89, z + 2.0),
        cyl(x, y, z + 1.8, sr, 7.0, 24),
        cyl(x, y, z + 4.6, sr + cfg.pick(0.3, 0.45), 1.0, 24),
        hexa(sr, 2.5, z + 7.4, z + 9.0),
        hexa(2.5, 2.5, z + 8.99, z + 9.9),
    ];
    let rf = cfg.pick(1.95, 2.25);
    let fire = hexa(rf, rf, z + 9.8, z + 13.2);
    let (ww, wd) = (cfg.pick(1.1, 1.3), cfg.pick(0.5, 0.4));
    let ap = rf * (PI / 6.0).cos();
    let wins = (0..6)
        .step_by(cfg.choose(1, 3))
        .map(|k| {
            bx(ap - wd, ap + 1.0, -ww / 2.0, ww / 2.0, z + 10.5, z + 12.5)
                .rotate(0.0, 0.0, 90.0 + 60.0 * k as f64)
                .translate(x, y, 0.0)
        })
        .collect::<Vec<_>>();
    parts.push(diff(&fire, &wins));
    parts.extend([
        hexa(rf, 3.1, z + 12.6, z + 13.75),
        hexa(3.1, 3.1, z + 13.74, z + 14.4),
        hexa(3.1, 0.9, z + 14.39, z + 16.0),
        cyl(x, y, z + 15.8, 0.95, 0.6, 24),
        ball(cfg, x, y, z + 17.0, 0.95, Some(0.95), Some(1.1), 20),
    ]);
    union(&parts)
}

/// Twisted rope slung between the posts below the tie beam, with zigzag streamers and tassels.
pub fn gate_rope(cfg: &Cfg) -> Manifold {
    let (x0, x1) = (-PX + PR0 - 0.3, PX - PR0 + 0.3);
    let (za, sag) = (ZN - 1.6, 2.4);
    // a shimenawa: two strands of straw twisted round each other, fattest in the middle and tapering
    // toward the posts (#50: the old helix of beads read as studs on a plain rope)
    let n = 120;
    let us = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let axis = us
        .iter()
        .copied()
        .map(|u_| v(x0 + u_ * (x1 - x0), -0.2, za - sag * (1.0 - (2.0 * u_ - 1.0).powi(2))))
        .collect::<Vec<_>>();
    let (r0, r1) = (cfg.pick(0.85, 1.0), cfg.pick(1.45, 1.6));
    let rs = us.iter().copied().map(|u_| r0 + (r1 - r0) * (1.0 - (2.0 * u_ - 1.0).powi(2))).collect::<Vec<_>>();
    let mut parts = axis[..axis.len() - 1]
        .iter()
        .step_by(4)
        .copied()
        .zip(axis[4..].iter().step_by(4).copied())
        .zip(rs[..rs.len() - 1].iter().step_by(4).copied())
        .zip(rs[4..].iter().step_by(4).copied())
        .map(|(((a, b), ra), rb)| rod(a, b, 0.5 * (ra + rb) * 0.55, 10))
        .collect::<Vec<_>>();
    for (q, big_r) in axis.iter().step_by(4).copied().zip(rs.iter().step_by(4).copied()) {
        parts.push(at(&sphere(big_r * 0.55, 10), q));
    }
    let turns = (x1 - x0) / cfg.pick(2.6, 4.2);
    for ph0 in [0.0, PI] {
        let (mut pts, mut rads) = (Vec::new(), Vec::new());
        for ((u_, c), big_r) in us.iter().copied().zip(axis.iter().copied()).zip(rs.iter().copied()) {
            let ph = ph0 + 2.0 * PI * turns * u_;
            pts.push(c + v(0.0, ph.cos(), ph.sin()) * big_r * cfg.pick(0.45, 0.38));
            rads.push((big_r * 0.6).max(cfg.pick(0.3, 0.7)));
        }
        for (((a, b), ra), rb) in pts[..pts.len() - 1]
            .iter()
            .step_by(2)
            .copied()
            .zip(pts[2..].iter().step_by(2).copied())
            .zip(rads[..rads.len() - 1].iter().step_by(2).copied())
            .zip(rads[2..].iter().step_by(2).copied())
        {
            parts.push(rod(a, b, 0.5 * (ra + rb), 10));
        }
        // a ball at every joint, so the chain of short cylinders reads as one smooth strand (no lips)
        for (q, r) in pts.iter().step_by(2).copied().zip(rads.iter().step_by(2).copied()) {
            parts.push(at(&sphere(r, 10), q));
        }
    }
    // wrap knots where the rope meets the posts
    for x in [x0 + 0.4, x1 - 0.4] {
        parts.push(cyl(x, -0.2, za - 1.2, r0 + 0.45, 2.4, 16));
    }
    // zigzag paper streamers hanging from the rope
    let th = cfg.fdm_min(0.6, 1.6);
    let w = cfg.pick(1.4, 1.8);
    for xc in [-7.5, -2.5, 2.5, 7.5] {
        let u_ = (xc - x0) / (x1 - x0);
        let big_r = r0 + (r1 - r0) * (1.0 - (2.0 * u_ - 1.0).powi(2));
        let zt = za - sag * (1.0 - (2.0 * u_ - 1.0).powi(2)) - big_r * 0.8 + 0.2;
        let (steps, sh) = (4, 2.1);
        let (mut poly_l, mut poly_r) = (Vec::new(), Vec::new());
        for k in 0..steps + 1 {
            let dx = if k != 0 {
                if k % 2 != 0 {
                    0.9
                } else {
                    -0.9
                }
            } else {
                0.0
            };
            let z = zt - k as f64 * sh;
            poly_l.push([xc + dx - w / 2.0, z]);
            poly_r.push([xc + dx + w / 2.0, z]);
        }
        // a short vertical drop at the tip, so its corners are square, not a thin acute wedge
        poly_l.push([poly_l[poly_l.len() - 1][0], poly_l[poly_l.len() - 1][1] - 0.9]);
        poly_r.push([poly_r[poly_r.len() - 1][0], poly_r[poly_r.len() - 1][1] - 0.9]);
        let poly = [poly_r, poly_l.iter().rev().cloned().collect::<Vec<_>>()].concat();
        parts.push(xz(&poly, -0.2 - th / 2.0, -0.2 + th / 2.0));
    }
    // straw tassels hanging between the streamers
    for xc in [-5.0, 0.0, 5.0] {
        let u_ = (xc - x0) / (x1 - x0);
        let zt = za - sag * (1.0 - (2.0 * u_ - 1.0).powi(2));
        // a straw tassel (fusa): bound tight under the rope, then flaring into loose straw
        let big_r = r0 + (r1 - r0) * (1.0 - (2.0 * u_ - 1.0).powi(2));
        let ztop = zt - big_r * 0.6;
        let mut tas = cone(xc, -0.2, ztop - 4.2, cfg.pick(1.05, 1.2), cfg.r_haft(0.55), 4.2, 16);
        // straw grooves down the flare
        if !cfg.fdm {
            let gr = (0..6)
                .map(|k| {
                    bx(-0.13, 0.13, 0.75, 1.4, ztop - 4.4, ztop - 1.0)
                        .rotate(0.0, 0.0, 60.0 * k as f64 + 15.0)
                        .translate(xc, -0.2, 0.0)
                })
                .collect::<Vec<_>>();
            tas = diff(&tas, &gr);
        }
        parts.push(tas);
        // binding (on FDM a 0.7 mm band is a thin lip)
        if !cfg.fdm {
            parts.push(cyl(xc, -0.2, ztop - 1.3, cfg.r_haft(0.55) + 0.3, 0.7, 16));
        }
    }
    union(&parts)
}

pub fn gate(cfg: &Cfg, seed: i64, rope_: bool) -> Vec<(&'static str, Manifold)> {
    let mut rng = Rng::new(seed as u64);
    let mut parts = vec![ground(cfg, &mut rng), posts(cfg), beams(cfg), moss(cfg, &mut rng)];
    for s in [-1.0, 1.0] {
        parts.extend([fox(cfg, s * 21.0, -7.6, s), lantern(cfg, s * 21.0, 8.0)]);
    }
    if rope_ {
        parts.push(gate_rope(cfg));
    }
    vec![("gate", union(&parts))]
}

/// Round stone garden lantern: footing, post, 45-degree platform, firebox with light openings,
/// 45-degree cap and finial.
pub fn teahouse_lantern(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let base = cone(x, y, 0.0, 2.4, 2.0, 1.4, cfg.seg(48));
    let post = cyl(x, y, 1.3, 1.1, 5.2, cfg.seg(48));
    let plat = &cone(x, y, 6.3, 1.1, 2.4, 1.3, cfg.seg(48)) + &cyl(x, y, 7.55, 2.4, 0.6, cfg.seg(48));
    let fb = cyl(x, y, 8.1, 1.8, 3.4, cfg.seg(48));
    let win = cfg.pick(0.8, 1.0);
    let fb = diff(&fb, &[bx(x - win, x + win, y - 3.0, y + 3.0, 8.9, 10.9), bx(x - 3.0, x + 3.0, y - win, y + win, 8.9, 10.9)]);
    // keeps the firebox one body
    let core = cyl(x, y, 8.0, 1.0, 3.6, cfg.seg(48));
    let cap = &cone(x, y, 11.4, 1.8, 3.2, 1.4, cfg.seg(48)) + &cone(x, y, 12.75, 3.2, 0.7, 2.2, cfg.seg(48));
    let fin = &sphere(0.9, cfg.seg(24)).translate(x, y, 15.2) + &cyl(x, y, 14.8, 0.6, 0.6, cfg.seg(48));
    union(&[base, post, plat, fb, core, cap, fin])
}

/// Cloud-pruned foliage pad: a flattened dome with a tufted top.
pub fn pad(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(24);
    let body = sphere(1.0, s).scale(rx, ry, h).translate(x, y, z);
    let body = &body ^ &bx(x - rx - 1.0, x + rx + 1.0, y - ry - 1.0, y + ry + 1.0, z - h * 0.35, z + h + 1.0);
    let mut tufts: Vec<Manifold> = Vec::new();
    let tr = cfg.pick(0.7, 1.0);
    for _ in 0..(rx * ry * 0.7) as i64 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8).sqrt());
        let (tx, ty) = (x + r * rx * a.cos(), y + r * ry * a.sin());
        let tz = z + h * (1.0 - r * r).max(0.0).sqrt() - 0.35;
        tufts.push(sphere(tr * rng.uniform(0.9, 1.3), 10).translate(tx, ty, tz));
    }
    union(&[vec![body], tufts].concat())
}

/// Face-local small pent roof (lean-to board roof) projecting from the wall face. The underside
/// runs back to the wall at 45 degrees, so it prints upright without supports.
pub fn pent(cfg: &Cfg, u0: f64, u1: f64, z_top: f64, out: f64, drop: f64) -> Manifold {
    let th = cfg.fdm_min(1.6, 1.8);
    let prof = vec![[0.05, z_top], [-out, z_top - drop], [-out, z_top - drop - th], [0.05, z_top - drop - th - out]];
    // profile in (y, z), extruded along x
    let slab = prism(&prof, u0, u1);
    let g = cfg.pick(0.34, 0.6);
    let k = drop / out;
    let grooves = arange(u0 + 1.8, u1 - 1.0, 1.8)
        .into_iter()
        .map(|x| rod(v(x, 0.0, z_top + 0.05), v(x, -out - 0.5, z_top - drop - 0.5 * k + 0.05), g / 2.0, 8))
        .collect::<Vec<_>>();
    diff(&slab, &grooves)
}

/// Rounded, slightly irregular stepping stone sitting on the ground.
pub fn stone(cfg: &Cfg, x: f64, y: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(28);
    let s = cylinder(h, 1.0, 1.0, seg).scale(rx, ry, 1.0);
    let s = s.rotate(0.0, 0.0, rng.uniform(0.0, 180.0));
    let bev = sphere(1.0, seg).scale(rx + 0.3, ry + 0.3, h * 1.6).rotate(0.0, 0.0, 0.0);
    (&s ^ &bev.translate(0.0, 0.0, -h * 0.35)).translate(x, y, 0.0)
}

/// Low stone water basin with a hollow, fed by a bamboo spout on a post.
pub fn basin(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let bowl = cone(x, y, 0.0, 3.2, 2.9, 4.0, cfg.seg(48));
    let hollow = cyl(x, y, 2.4, 1.9, 3.0, cfg.seg(48));
    // still water a little below the rim
    let water = cyl(x, y, 2.3, 1.95, 0.5, cfg.seg(48));
    let rb = cfg.r_haft(0.7);
    let post = cyl(x - 3.6, y + 3.0, 0.0, 0.9, 7.4, cfg.seg(48));
    let spout = rod(v(x - 3.8, y + 3.2, 6.8), v(x - 0.6, y + 0.5, 5.6), rb, cfg.seg(24));
    let ladle = &rod(v(x - 1.6, y - 2.6, 4.05), v(x + 1.6, y - 2.6, 4.05), cfg.r_haft(0.45), cfg.seg(24))
        + &cyl(x + 2.0, y - 2.6, 3.4, 0.9, 1.2, cfg.seg(48));
    union(&[diff(&bowl, &[hollow]), water, post, spout, ladle])
}
