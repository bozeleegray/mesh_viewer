//! Parts shared by the Capital City.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::mountain::{arrow_loop, crenellate, face_xf, flag_joints};
use crate::kits::village::{
    arange, bounds, bx, ccw, cyl, cyl_x, cyl_y, cylinder, diff, face_ops, hull, linspace_open, minmax, prism, prism_on, revolve,
    section, sphere, union, Opening, CLEAR, T,
};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::kits::village_walls::{opening_cut, opening_dress, stone_texture};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

pub const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
/// plate top
pub const ZG: f64 = 2.0;
pub const FACES: [&str; 4] = ["front", "right", "back", "left"];
/// wall-walk top, shared by the curtain wall, wall tower and gatehouse
pub const Z_WALK: f64 = 40.0;
/// socket depth below the walk top
pub const SOCK_D: f64 = 3.0;
/// dog-bone bar width (socket, before clearance)
pub const SOCK_BAR: f64 = 2.4;
/// dog-bone end radius (socket, before clearance)
pub const SOCK_R: f64 = 2.2;
/// distance from the end face to a socket's round end
pub const SOCK_L: f64 = 4.0;

pub fn gap(cfg: &Cfg) -> f64 {
    cfg.pick(0.35, 0.6)
}

/// Dressed limestone: regular courses, stretchers staggered half a block course to course,
/// every stone proud of the face by the same small amount (so the face reads as ashlar, not
/// rubble). Face-local; spans x from -L/2 + x_margin to L/2 - x_margin.
pub fn ashlar(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, course: f64, length: [f64; 2], x_margin: f64) -> Manifold {
    let g = gap(cfg);
    let p = cfg.pick(0.3, 0.35);
    let (xa0, xb0) = (-l / 2.0 + x_margin, l / 2.0 - x_margin);
    let mut stones: Vec<Manifold> = Vec::new();
    let n = (((z1 - z0) / course).round_ties_even() as i64).max(1);
    let ch = (z1 - z0) / n as f64;
    for row in 0..n {
        let za = z0 + row as f64 * ch;
        let mut ln = rng.uniform(length[0], length[1]);
        let mut x = xa0 - (if row % 2 != 0 { ln / 2.0 } else { rng.uniform(0.0, ln * 0.3) });
        while x < xb0 {
            ln = rng.uniform(length[0], length[1]);
            let (a, b) = (x.max(xa0), (x + ln).min(xb0));
            if b - a > 1.4 {
                stones.push(bx(a + g / 2.0, b - g / 2.0, -p, 0.3, za + g / 2.0, za + ch - g / 2.0));
            }
            x += ln;
        }
    }
    union(&stones)
}

/// Face-local relief: polygon in (x, z) standing p proud of the face (y from -p to back).
pub fn relief(poly: &[[f64; 2]], p: f64, back: f64) -> Manifold {
    prism_on(poly, -back, p, XZ, V3::splat(0.0))
}

/// Carved royal crest of original design, face-local, centerd at (u, zc): a heater shield with
/// a raised border and a chevron, a five-point star in chief, and a three-tined crown with a band
/// and a ball on each tine standing on the shield's top edge. s scales it (1.0 = 8 x 13 mm).
pub fn crest(cfg: &Cfg, u_: f64, zc: f64, s: f64, p: f64) -> Manifold {
    let (w, h) = (8.0 * s, 9.0 * s);
    let zt = zc + h / 2.0 - 2.0 * s;
    let right = [
        vec![[u_ + w / 2.0, zt - h * 0.45]],
        (1..9)
            .map(|i| {
                [u_ + w / 2.0 * (i as f64 / 8.0 * PI / 2.0).cos(), zt - h * 0.45 - h * 0.55 * (i as f64 / 8.0 * PI / 2.0).sin()]
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    let left = right.iter().copied().rev().map(|[x, z]| [2.0 * u_ - x, z]).collect::<Vec<_>>()[1..].to_vec();
    let poly = [vec![[u_ - w / 2.0, zt], [u_ + w / 2.0, zt]], right, left].concat();
    let shield = relief(&poly, p * 0.6, 0.3);
    let bw = cfg.pick(0.7, 1.0);
    let zm = zt - h / 2.0;
    let f = 1.0 - 2.0 * bw / w;
    let inner = relief(
        &poly.iter().copied().map(|[x, z]| [u_ + (x - u_) * f, zm + (z - zm) * (1.0 - 2.0 * bw / h)]).collect::<Vec<_>>(),
        p + 0.5,
        0.3,
    );
    // raised border ring proud of the field
    let border = &relief(&poly, p, 0.3) - &inner;
    let cw = cfg.pick(0.9, 1.1);
    let zcv = zt - h * 0.55;
    let chev = &union(&[
        relief(
            &[
                [u_ - w * 0.4, zcv - h * 0.15],
                [u_, zcv + h * 0.12],
                [u_, zcv + h * 0.12 + cw],
                [u_ - w * 0.4, zcv - h * 0.15 + cw],
            ],
            p + 0.25,
            0.3,
        ),
        relief(
            &[
                [u_ + w * 0.4, zcv - h * 0.15],
                [u_ + w * 0.4, zcv - h * 0.15 + cw],
                [u_, zcv + h * 0.12 + cw],
                [u_, zcv + h * 0.12],
            ],
            p + 0.25,
            0.3,
        ),
    ]) ^ &relief(&poly, p + 1.0, 0.3);
    let (rs, ri) = (1.5 * s, 0.65 * s);
    let zs = zt - h * 0.2;
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for i in 0..10 {
        let a = PI / 2.0 + i as f64 * PI / 5.0;
        let rr = if i % 2 == 0 { rs } else { ri };
        pts.push([u_ + rr * a.cos(), zs + rr * a.sin()]);
    }
    let star = relief(&pts, p + 0.25, 0.3);
    // crown on the top edge
    let cb = 1.3 * s;
    let band = relief(
        &[[u_ - w * 0.38, zt - 0.2], [u_ + w * 0.38, zt - 0.2], [u_ + w * 0.38, zt + cb], [u_ - w * 0.38, zt + cb]],
        p + 0.2,
        0.3,
    );
    let mut tines: Vec<Manifold> = Vec::new();
    for (k, x) in [-w * 0.3, 0.0, w * 0.3].into_iter().enumerate() {
        let th = (if k == 1 { 2.6 } else { 2.0 }) * s;
        let tw = cfg.pick(0.9, 1.1) * s.max(1.0);
        tines.push(relief(&[[u_ + x - tw, zt + cb - 0.1], [u_ + x + tw, zt + cb - 0.1], [u_ + x, zt + cb + th]], p + 0.2, 0.3));
        tines.push(sphere(cfg.pick(0.55, 0.65) * s.max(1.0), 16).scale(1.0, 0.6, 1.0).translate(
            u_ + x,
            -p * 0.5,
            zt + cb + th + 0.2,
        ));
    }
    union(&[vec![shield, border, chev, star, band], tines].concat())
}

/// Hanging cloth banner, face-local: a rod on two brackets at z_top, the cloth hanging in two
/// soft vertical folds, a swallowtail hem and a small crest on it. Proud of the face by up to
/// p_face + 1.6.
pub fn banner(cfg: &Cfg, u_: f64, z_top: f64, w: f64, h: f64, p_face: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let y0 = -p_face - 0.25 - t;
    let mut folds: Vec<Manifold> = Vec::new();
    let n = 3;
    for i in 0..n {
        let a = u_ - w / 2.0 + i as f64 * w / n as f64;
        let b = a + w / n as f64;
        let depth = if i % 2 != 0 { 0.35 } else { 0.0 };
        folds.push(bx(a, b + 0.01, y0 - depth, -p_face + 0.3, z_top - h, z_top - 0.6));
    }
    let cloth = union(&folds);
    let notch =
        relief(&[[u_ - w * 0.28, z_top - h - 0.1], [u_ + w * 0.28, z_top - h - 0.1], [u_, z_top - h + w * 0.42]], 6.0, 2.0);
    let cloth = &cloth - &notch;
    let rod = bx(u_ - w / 2.0 - 1.0, u_ + w / 2.0 + 1.0, y0 - 0.6, y0 + 0.9, z_top - 0.6, z_top + 0.6);
    let knobs = [u_ - w / 2.0 - 1.2, u_ + w / 2.0 + 1.2]
        .into_iter()
        .map(|x| sphere(0.8, 16).translate(x, y0 + 0.15, z_top))
        .collect::<Vec<_>>();
    let br = [u_ - w / 2.0 + 0.6, u_ + w / 2.0 - 0.6]
        .into_iter()
        .map(|x| bx(x - 0.5, x + 0.5, y0 - 0.2, 0.3, z_top - 0.6, z_top + 0.4))
        .collect::<Vec<_>>();
    // a gallows bracket under each end of the rod (45 degrees, prints from the wall)
    let sw = cfg.pick(0.4, 0.5);
    let stays = [u_ - w / 2.0 + 0.6, u_ + w / 2.0 - 0.6]
        .into_iter()
        .map(|x| prism(&[[0.3, z_top - 2.2], [0.3, z_top - 0.5], [y0 - 0.2 + 0.0, z_top - 0.5]], x - sw, x + sw))
        .collect::<Vec<_>>();
    let emb = crest(cfg, u_, z_top - h * 0.42, (w / 13.0).min(0.62), 0.4).translate(0.0, y0 + p_face, 0.0);
    union(&[vec![cloth, rod, emb], knobs, br, stays].concat())
}

/// Polygon (x, z) extruded along y over [y0, y1].
pub fn xz_prism(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    prism_on(poly, -y1, -y0, XZ, V3::splat(0.0))
}

/// Face-local dressed ashlar (x along the face, proud toward -y), for mtn_gatehouse.face_xf.
pub fn ashlar_face(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, parity: i64, quoins: bool) -> Manifold {
    stone_texture(l, z0, z1, rng, parity, [3.4, 3.6], [6.0, 8.5], cfg.pick(0.3, 0.55), [0.15, 0.25], quoins, 0.0)
}

/// Remove from a stone texture every whole stone that touches a clear zone (by bounding box),
/// instead of clipping stones at its edge, which leaves slivers under the FDM minimum.
pub fn drop(tex: &Manifold, clears: &[Manifold]) -> Manifold {
    let clears = clears.iter().filter(|c| !c.is_empty()).map(|c| c.clone()).collect::<Vec<_>>();
    if !!clears.is_empty() || tex.is_empty() {
        return tex.clone();
    }
    let bbs = clears.iter().map(|c| bounds(c)).collect::<Vec<_>>();
    let parts = tex.decompose();
    // one connected skin (scored stucco): clip it
    if parts.len() == 1 {
        return diff(tex, &clears);
    }
    let mut keep: Vec<Manifold> = Vec::new();
    for p in &parts {
        let a = bounds(p);
        if !bbs.iter().copied().any(|b| a[0] < b[3] && a[3] > b[0] && a[1] < b[4] && a[4] > b[1] && a[2] < b[5] && a[5] > b[2]) {
            keep.push(p.clone());
        }
    }
    union(&keep)
}

/// Face-local molding under a projecting band: 45-degree cove from the face out to `out`.
pub fn cove(u0: f64, u1: f64, z: f64, out: f64) -> Manifold {
    prism(&[[0.3, z - out - 0.3], [0.3, z + 0.01], [-out, z + 0.01], [-out, z], [0.0, z - out]], u0, u1)
}

/// Cutters for ashlar on a round tower of radius r centerd at (cx, cy): a ring groove at every
/// course and staggered vertical joints, 0.25 mm deep. Subtract the returned list from the tower.
pub fn round_ashlar(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    r: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    course: f64,
    block: f64,
) -> Vec<Manifold> {
    let gw = cfg.pick(0.35, 0.6);
    let dep = 0.25;
    let seg = cfg.seg(96);
    let mut cuts: Vec<Manifold> = Vec::new();
    let zs = arange(z0 + course, z1 - 1.0, course);
    for z in zs.iter().copied() {
        cuts.push(&cyl(cx, cy, z - gw / 2.0, r + 1.0, gw, seg) - &cyl(cx, cy, z - gw / 2.0 - 1.0, r - dep, gw + 2.0, seg));
    }
    let n = ((2.0 * PI * r / block).round_ties_even() as i64).max(6);
    let edges = [vec![z0], zs, vec![z1]].concat();
    for (i, (za, zb)) in edges.windows(2).map(|w| (w[0], w[1])).enumerate() {
        let off = (if i % 2 != 0 { 0.5 } else { 0.0 }) + rng.uniform(-0.08, 0.08);
        for k in 0..n {
            let a = 360.0 * (k as f64 + off) / n as f64;
            cuts.push(bx(r - dep, r + 1.0, -gw / 2.0, gw / 2.0, za, zb).rotate(0.0, 0.0, a).translate(cx, cy, 0.0));
        }
    }
    cuts
}

pub fn plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, size: f64) -> Manifold {
    let p = hull(&[bx(-hx, hx, -hy, hy, 0.0, ZG - 0.6), bx(-hx + 0.6, hx - 0.6, -hy + 0.6, hy - 0.6, ZG - 0.01, ZG)]);
    diff(&p, &flag_joints(cfg, -hx + 1.0, hx - 1.0, -hy + 1.0, hy - 1.0, ZG, rng, size, &[]))
}

/// Face-local area the wall texture is removed from round an opening and its dressing.
pub fn clear(o: &Opening) -> Manifold {
    let (u, z0, w, h) = (o.u, o.z0, o.w, o.h);
    let g = if o.kind == "round" { 1.8 } else { 2.6 };
    bx(u - w / 2.0 - g, u + w / 2.0 + g, -2.0, 1.0, z0 - 1.4, z0 + h + g)
}

/// Wall shell x0..x1, y0..y1 from zb to zt, hollow from zin up (open top). ops: {face: [opening
/// dicts, z absolute]}; tex(L, i, rng) -> face-local texture, or None. Openings are cut through
/// the shell and its texture, then dressed (vkit.opening_dress).
pub fn faced_shell(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    zb: f64,
    zt: f64,
    zin: f64,
    ops: &[(&str, Vec<Opening>)],
    tex: Option<&dyn Fn(f64, i64, &mut Rng) -> Manifold>,
    rng: &mut Rng,
    faces: &[&'static str],
    style: &str,
) -> Manifold {
    let s = &bx(x0, x1, y0, y1, zb, zt) - &bx(x0 + T, x1 - T, y0 + T, y1 - T, zin, zt + 1.0);
    let (mut texs, mut cuts, mut dress) = (Vec::new(), Vec::new(), Vec::new());
    for (i, f) in faces.iter().copied().enumerate() {
        let l = if matches!(f, "front" | "back") { x1 - x0 } else { y1 - y0 };
        let fo = face_ops(&ops, f);
        if let Some(tex) = tex {
            texs.push(face_xf(
                &drop(&tex(l, i as i64, rng), &fo.iter().map(|o| clear(o)).collect::<Vec<_>>()),
                f,
                x0,
                x1,
                y0,
                y1,
            ));
        }
        for o in fo {
            cuts.push(face_xf(&opening_cut(cfg, o, T), f, x0, x1, y0, y1));
            dress.push(face_xf(&opening_dress(cfg, o, style, T), f, x0, x1, y0, y1));
        }
    }
    union(&[vec![diff(&union(&[vec![s], texs].concat()), &cuts)], dress].concat())
}

/// Free-standing column: square plinth, torus, fluted shaft, 45-degree echinus, abacus.
pub fn fluted_column(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64) -> Manifold {
    let seg = cfg.seg(48);
    let plinth = bx(x - 1.9, x + 1.9, y - 1.9, y + 1.9, z0 - 0.01, z0 + 0.8);
    let torus = hull(&[cyl(x, y, z0 + 0.79, r + 0.4, 0.4, seg), cyl(x, y, z0 + 1.5, r, 0.01, seg)]);
    let shaft = cyl(x, y, z0 + 1.0, r, z1 - z0 - 2.4, seg);
    let [fl, nf] = cfg.choose([0.28, 12.0], [0.4, 8.0]);
    let flutes = linspace_open(0.0, 2.0 * PI, nf as usize)
        .map(|a| cyl(x + (r + 0.1) * a.cos(), y + (r + 0.1) * a.sin(), z0 + 2.2, fl, z1 - z0 - 5.0, cfg.seg(12)))
        .collect::<Vec<_>>();
    let ech = hull(&[cyl(x, y, z1 - 2.0, r, 0.01, seg), cyl(x, y, z1 - 1.0, r + 0.9, 0.01, seg)]);
    let abacus = bx(x - r - 0.9, x + r + 0.9, y - r - 0.9, y + r + 0.9, z1 - 1.0, z1);
    // FDM: plain shaft
    union(&[plinth, torus, if cfg.fdm { shaft.clone() } else { diff(&shaft, &flutes) }, ech, abacus])
}

/// Face-local cornice: a band `h` tall `out` proud, over a 45-degree cove.
pub fn cornice(u0: f64, u1: f64, ztop: f64, out: f64, h: f64) -> Manifold {
    let band = bx(u0, u1, -out, 0.3, ztop - h, ztop);
    union(&[band, cove(u0, u1, ztop - h, out)])
}

pub fn table(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64) -> Manifold {
    let leg = cfg.pick(1.0, 1.2);
    let mut parts = vec![bx(x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0, z + h - 1.0, z + h)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (lx, ly) = (x + sx * (w / 2.0 - 0.9), y + sy * (d / 2.0 - 0.9));
            parts.push(bx(lx - leg / 2.0, lx + leg / 2.0, ly - leg / 2.0, ly + leg / 2.0, z - 0.4, z + h - 0.99));
        }
    }
    union(&parts)
}

pub fn stool(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    union(&[
        cyl(x, y, z + h - 1.0, 1.6, 1.0, cfg.seg(24)),
        cyl(x, y, z - 0.4, 0.9, h - 0.6, cfg.seg(16)),
        cyl(x, y, z - 0.4, 1.3, 1.4, cfg.seg(24)),
    ])
}

pub fn chest(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let lid = hull(&[bx(x0, x1, y0, y1, z + h - 0.01, z + h), bx(x0 + 0.6, x1 - 0.6, y0, y1, z + h + 0.8, z + h + 0.81)]);
    let band = cfg.pick(0.8, 1.0);
    let straps = [x0 + 1.4, x1 - 1.4]
        .into_iter()
        .map(|x| bx(x - band / 2.0, x + band / 2.0, y0 - 0.3, y1 + 0.3, z, z + h))
        .collect::<Vec<_>>();
    union(&[vec![bx(x0, x1, y0, y1, z - 0.4, z + h), lid], straps].concat())
}

pub fn bench(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, h: f64, d: f64) -> Manifold {
    let leg = cfg.pick(1.0, 1.2);
    let mut parts = vec![bx(x0, x1, y - d / 2.0, y + d / 2.0, z + h - cfg.pick(0.9, 1.3), z + h)];
    for x in [x0 + 0.8, x1 - 0.8 - leg] {
        parts.push(bx(x, x + leg, y - d / 2.0 + 0.2, y + d / 2.0 - 0.2, z - 0.4, z + h - 0.5));
    }
    union(&parts)
}

/// Heater-shield outline (x, z), top edge at z = 0, point at z = -h.
pub fn shield_poly(w: f64, h: f64, n: i64) -> Vec<[f64; 2]> {
    let mut pts = vec![[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0, -h * 0.42]];
    for k in 1..n {
        let t = k as f64 / n as f64;
        let a = t * PI / 2.0;
        pts.push([w / 2.0 * a.cos(), -h * 0.42 - h * 0.58 * a.sin()]);
    }
    pts.push([0.0, -h]);
    let mirrored = pts[3..pts.len() - 1].iter().copied().rev().map(|[x, z]| [-x, z]).collect::<Vec<_>>();
    pts.extend(mirrored);
    pts.push([-w / 2.0, -h * 0.42]);
    pts
}

/// Swallowtail banner hanging flat on a back wall (wall face y = yw, banner toward -y), with a
/// rod, a raised border and the coin emblem.
pub fn civic_banner(cfg: &Cfg, x: f64, yw: f64, ztop: f64, w: f64, h: f64) -> Manifold {
    let th = cfg.pick(0.8, 1.0);
    let cloth = xz_prism(
        &[[x - w / 2.0, ztop], [x + w / 2.0, ztop], [x + w / 2.0, ztop - h], [x, ztop - h + 2.2], [x - w / 2.0, ztop - h]],
        yw - th,
        yw + 0.01,
    );
    let rodp = bx(x - w / 2.0 - 0.8, x + w / 2.0 + 0.8, yw - th - 0.8, yw + 0.01, ztop - 0.2, ztop + 0.8);
    let coin = cyl_y(x, ztop - 3.6, 1.3, yw - th - 0.5, yw - th + 0.1, cfg.seg(32));
    union(&[cloth, rodp, coin])
}

/// Face-local clock dial: a raised disc with a rim, twelve hour marks, two hands and a boss.
pub fn clock_face(cfg: &Cfg, u_: f64, zc: f64, r: f64) -> Manifold {
    let seg = cfg.seg(64);
    let rim = cfg.pick(0.6, 1.0);
    let disc = cyl_y(u_, zc, r, -0.5, 0.3, seg);
    let ring = &cyl_y(u_, zc, r + rim, -cfg.pick(0.9, 1.3), 0.3, seg) - &cyl_y(u_, zc, r, -2.0, 1.0, seg);
    let mw = cfg.pick(0.6, 1.0);
    let mut marks: Vec<Manifold> = Vec::new();
    for k in 0..12 {
        let a = (30.0 * k as f64).to_radians();
        let l = if k % 3 != 0 { 1.2 } else { 1.6 };
        let m = bx(-mw / 2.0, mw / 2.0, -0.85, -0.4, r - l - 0.3, r - 0.3).rotate(0.0, a * 180.0 / PI, 0.0);
        marks.push(m.translate(u_, 0.0, zc));
    }
    let hw = cfg.pick(0.7, 1.0);
    let hour = bx(-hw / 2.0, hw / 2.0, -1.0, -0.4, 0.0, r * 0.55).rotate(0.0, -60.0, 0.0).translate(u_, 0.0, zc);
    let minute = bx(-hw / 2.0, hw / 2.0, -1.0, -0.4, 0.0, r * 0.85).rotate(0.0, 0.0, 0.0).translate(u_, 0.0, zc);
    let boss = cyl_y(u_, zc, 0.8, -1.3, -0.4, cfg.seg(24));
    union(&[vec![disc, ring, hour, minute, boss], marks].concat())
}

pub fn dentils(cfg: &Cfg, u0: f64, u1: f64, z: f64, out: f64, h: f64) -> Manifold {
    let w = cfg.pick(0.8, 1.2);
    let out = cfg.pick(out, 1.3);
    let h = cfg.pick(h, 1.4);
    let pitch = w + cfg.pick(0.9, 1.1);
    union(&arange(u0 + 0.6, u1 - w - 0.5, pitch).into_iter().map(|u_| bx(u_, u_ + w, -out, 0.3, z - h, z)).collect::<Vec<_>>())
}

/// Guildmaster's chair facing +x (facing=+1) or -x: seat, legs, tall back with a finial pair.
pub fn high_chair(cfg: &Cfg, x: f64, y: f64, z: f64, facing: f64) -> Manifold {
    let s = facing;
    let mut parts = vec![bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z + 3.6, z + 4.6)];
    let leg = cfg.pick(1.0, 1.2);
    for dx in [-1.4, 1.4] {
        for dy in [-1.4, 1.4] {
            parts.push(bx(x + dx - leg / 2.0, x + dx + leg / 2.0, y + dy - leg / 2.0, y + dy + leg / 2.0, z - 0.4, z + 3.61));
        }
    }
    let [xb0, xb1] = minmax(x - s * 2.0, x - s * 1.0);
    parts.push(bx(xb0, xb1, y - 2.0, y + 2.0, z + 4.59, z + 12.0));
    for dy in [-1.4, 1.4] {
        parts.push(sphere(0.8, cfg.seg(16)).translate((xb0 + xb1) / 2.0, y + dy, z + 12.4));
    }
    union(&parts)
}

/// Face-local molded ring round a semicircular arch head (springing line `top`, span w),
/// with a keystone at the crown.
pub fn archivolt(cfg: &Cfg, u_: f64, top: f64, w: f64, ring: f64, key: bool) -> Manifold {
    let r = w / 2.0;
    let ring = cfg.pick(ring, ring.max(1.0));
    let yp = cfg.pick(0.7, 1.1);
    let a = &cyl_y(u_, top, r + ring, -yp, 0.3, cfg.seg(64)) - &cyl_y(u_, top, r, -2.0, 1.0, cfg.seg(64));
    let a = &a - &bx(u_ - r - ring - 1.0, u_ + r + ring + 1.0, -2.0, 1.0, top - r - ring - 1.0, top);
    let mut parts = vec![a];
    if key {
        let kw = cfg.pick(0.9, 1.0);
        let kp = cfg.pick(1.0, 1.4);
        parts.push(hull(&[
            bx(u_ - kw, u_ + kw, -kp, 0.3, top + r - 0.2, top + r - 0.19),
            bx(u_ - kw - 0.5, u_ + kw + 0.5, -kp, 0.3, top + r + ring + 0.5, top + r + ring + 0.51),
        ]));
    }
    union(&parts)
}

/// Revolved bell hanging from ztop: crown, waist, flared lip.
pub fn bell(cfg: &Cfg, x: f64, y: f64, ztop: f64, r: f64, h: f64) -> Manifold {
    let lip = cfg.pick(0.4, 1.0);
    let prof = vec![
        [0.0, 0.0],
        [r * 0.5, 0.0],
        [r * 0.55, -h * 0.35],
        [r * 0.75, -h * 0.75],
        [r, -h],
        [r * 0.95, -h - lip],
        [0.0, -h - lip],
    ];
    let b = revolve(&section(&ccw(&prof)), cfg.seg(48)).translate(x, y, ztop);
    let crown = cyl(x, y, ztop - 0.01, 0.6, 1.2, cfg.seg(16));
    union(&[b, crown])
}

/// Open belfry (half width h2, from zb, bh tall): round arches on all four faces with
/// archivolts and sills, a bell on a headstock under a 45-degree pyramidal vault; then a slate
/// spire on a 45-degree eave flare with a ball and a weather vane. Centerd on the z axis.
pub fn belfry_spire(cfg: &Cfg, zb: f64, h2: f64, aw: f64, ah: f64, bh: f64, h: f64) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let t2 = 1.8;
    let zt = zb + bh;
    let bel = bx(-h2, h2, -h2, h2, zb - 0.01, zt);
    let hi = h2 - t2;
    let hollow = union(&[
        bx(-hi, hi, -hi, hi, zb + 0.6, zt - 1.6),
        hull(&[bx(-hi, hi, -hi, hi, zt - 1.61, zt - 1.6), bx(-0.01, 0.01, -0.01, 0.01, zt - 1.6 + hi, zt - 1.6 + hi + 0.01)]),
    ]);
    let cuts = FACES
        .into_iter()
        .map(|f| {
            face_xf(
                &opening_cut(cfg, &Opening { kind: "arch", u: 0.0, z0: zb + 1.0, w: aw, h: ah, ..Opening::default() }, t2),
                f,
                -h2,
                h2,
                -h2,
                h2,
            )
        })
        .collect::<Vec<_>>();
    let rings = FACES
        .into_iter()
        .map(|f| face_xf(&archivolt(cfg, 0.0, zb + 1.0 + ah - aw / 2.0, aw, 0.8, false), f, -h2, h2, -h2, h2))
        .collect::<Vec<_>>();
    let sills = FACES
        .into_iter()
        .map(|f| face_xf(&bx(-aw / 2.0 - 0.6, aw / 2.0 + 0.6, -0.8, 0.3, zb + cfg.pick(0.4, 0.0), zb + 1.0), f, -h2, h2, -h2, h2))
        .collect::<Vec<_>>();
    let belfry = diff(&bel, &[vec![hollow], cuts].concat());
    // headstock, ends in the vault
    let head = bx(-hi - 0.3, hi + 0.3, -0.6, 0.6, zt - 1.9, zt - 0.9);
    parts.extend([belfry, head, bell(cfg, 0.0, 0.0, zt - 1.89, 2.2, 4.0)]);
    parts.extend(rings);
    parts.extend(sills);
    // spire: 45-degree eave flare, fascia, pyramid with slate steps, ball and weather vane
    let ov = 1.0;
    let flare = hull(&[bx(-h2, h2, -h2, h2, zt - 0.01, zt), bx(-h2 - ov, h2 + ov, -h2 - ov, h2 + ov, zt + ov, zt + ov + 0.8)]);
    let zs = zt + ov + 0.8;
    let r = h2 + ov;
    let spire = hull(&[bx(-r, r, -r, r, zs - 0.01, zs), bx(-0.5, 0.5, -0.5, 0.5, zs + h, zs + h + 0.01)]);
    let step = cfg.pick(0.4, 0.5);
    let mut courses: Vec<Manifold> = Vec::new();
    for k in 1..6 {
        let z = zs + k as f64 * 2.4;
        let rr = r * (1.0 - (z - zs) / h);
        let rb = r * (1.0 - (z - 2.4 * 0.0 - zs) / h);
        courses.push(hull(&[
            bx(-rb, rb, -rb, rb, z - 0.01, z),
            bx(-rr - step, rr + step, -rr - step, rr + step, z + step, z + step + 0.01),
            bx(-rr, rr, -rr, rr, z + step + cfg.pick(0.6, 1.1), z + step + cfg.pick(0.61, 1.11)),
        ]));
    }
    let ball = sphere(1.1, cfg.seg(24)).translate(0.0, 0.0, zs + h + 0.6);
    let vr = cfg.pick(0.6, 0.7);
    let vtop = zs + h + 7.0;
    let vane_rod = cyl(0.0, 0.0, zs + h - 0.5, vr, vtop - (zs + h - 0.5), cfg.seg(16));
    let th = cfg.pick(0.8, 1.0);
    let arrow = union(&[
        bx(-3.5, 2.0, -th / 2.0, th / 2.0, vtop - 2.4, vtop - 1.4),
        prism_on(
            &[[2.0, vtop - 3.0], [4.0, vtop - 1.9], [2.0, vtop - 0.8]],
            -th / 2.0,
            th / 2.0,
            M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
            V3::splat(0.0),
        ),
        prism_on(
            &[[-3.5, vtop - 1.4], [-2.0, vtop - 1.4], [-3.0, vtop + 0.2], [-4.4, vtop + 0.2]],
            -th / 2.0,
            th / 2.0,
            M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
            V3::splat(0.0),
        ),
    ]);
    parts.extend([flare, spire, ball, vane_rod, arrow]);
    parts.extend(courses);
    union(&parts)
}

/// Wall shelf on a 45-degree cleat; the wall face is y = yw, the shelf runs away from it toward
/// -side*y (side=+1: wall behind at +y).
pub fn shelf(x0: f64, x1: f64, yw: f64, z: f64, depth: f64, side: f64) -> Manifold {
    let s = side;
    let poly =
        vec![[yw + 0.3 * s, z - depth], [yw + 0.3 * s, z + 1.0], [yw - depth * s, z + 1.0], [yw - depth * s, z], [yw, z - depth]];
    prism(&poly, x0, x1)
}

pub fn houses_jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    union(&[cyl(x, y, z - 0.01, r, h, cfg.seg(24)), cyl(x, y, z + h - 0.02, r * 0.6, 0.8, cfg.seg(16))])
}

/// Fireplace against a wall at y = yw (side=+1: wall behind at +y): breast, mantel, firebox.
pub fn hearth(cfg: &Cfg, x: f64, yw: f64, z: f64, side: f64) -> Manifold {
    let s = side;
    let [ya, yb] = minmax(yw + 0.3 * s, yw - 2.4 * s);
    let body = bx(x - 4.0, x + 4.0, ya, yb, z - 0.4, z + 9.0);
    let fire = bx(x - 2.4, x + 2.4, ya - 1.0, yb + 1.0, z - 0.3, z + 5.0);
    let fire = diff(
        &fire,
        &[bx(x - 3.0, x + 3.0, minmax(yw + 0.31 * s, yw - 1.0 * s)[0], minmax(yw + 0.31 * s, yw - 1.0 * s)[1], z - 1.0, z + 6.0)],
    );
    let [ma, mb] = minmax(yw + 0.3 * s, yw - 3.0 * s);
    let mantel = bx(x - 4.8, x + 4.8, ma, mb, z + 9.0, z + 10.0);
    let corb = [-4.2, 4.2]
        .into_iter()
        .map(|dx| prism(&[[yw, z + 9.0 - 0.6], [yw, z + 9.01], [yw - 0.6 * s, z + 9.01]], x + dx - 0.6, x + dx + 0.6))
        .collect::<Vec<_>>();
    let logs = vec![cyl_x(yw - 1.2 * s, z + 0.8, 0.6, x - 1.6, x + 1.6, cfg.seg(48))];
    union(&[vec![diff(&body, &[fire]), mantel], corb, logs].concat())
}

/// Bookcase against a wall at y = y_back (side=+1: wall behind at +y, case toward -y; -1 the
/// reverse): carcass, shelves, rows of books of varied height, a cornice board.
pub fn bookcase(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y_back: f64,
    z: f64,
    h: f64,
    side: f64,
    depth: f64,
    shelves: i64,
    rng: &mut Rng,
) -> Manifold {
    let s = side;
    let [ya, yb] = minmax(y_back + 0.01 * s, y_back - depth * s);
    let case = bx(x0, x1, ya, yb, z - 0.4, z + h);
    let pitch = (h - 1.2) / shelves as f64;
    let ft = cfg.pick(0.6, 1.0);
    // open (front) face
    let yo = if s > 0.0 { ya } else { yb };
    let (mut cuts, mut books) = (Vec::new(), Vec::new());
    for k in 0..shelves {
        let zb = z + 0.6 + k as f64 * pitch;
        let zt = zb + pitch - ft;
        cuts.push(bx(
            x0 + ft,
            x1 - ft,
            minmax(yo - 0.5 * s, yo + (depth - 0.6) * s)[0],
            minmax(yo - 0.5 * s, yo + (depth - 0.6) * s)[1],
            zb,
            zt,
        ));
        let mut x = x0 + ft;
        while x < x1 - ft - 0.6 {
            // resin: >= 0.65 mm after the gap
            let w = if !cfg.fdm { rng.uniform(0.8, 1.15) } else { rng.uniform(1.0, 1.4) };
            let mut hh = (zt - zb) * rng.uniform(0.6, 0.92);
            if cfg.fdm {
                // FDM: books run up to the shelf above (no free top edges)
                hh = zt - zb + 0.01;
            }
            let [yy0, yy1] = minmax(yo + 0.25 * s, yo + (depth - 0.4) * s);
            if rng.unit() < 0.9 {
                books.push(bx(x, (x + w - 0.15).min(x1 - ft), yy0, yy1, zb - 0.01, zb + hh));
            }
            x += w;
        }
    }
    let cor = bx(
        x0 - 0.4,
        x1 + 0.4,
        minmax(y_back, yo - 0.5 * s)[0],
        minmax(y_back, yo - 0.5 * s)[1],
        z + h - 0.01,
        z + h + cfg.pick(0.8, 1.3),
    );
    union(&[vec![diff(&case, &cuts), cor], books].concat())
}

/// Concentric ripple grooves on a water surface at z between radii r0 and r1, plus splash
/// rings at the (x, y, r) points in extra. Returns the cutter.
pub fn ripples(cfg: &Cfg, cx: f64, cy: f64, z: f64, r0: f64, r1: f64, pitch: Option<f64>, extra: &[[f64; 3]]) -> Manifold {
    let seg = cfg.seg(96);
    let gw = cfg.pick(0.4, 0.6);
    let pitch = pitch.unwrap_or(cfg.pick(1.4, 2.2));
    let mut cuts: Vec<Manifold> = Vec::new();
    let mut r = r0 + pitch * 0.6;
    while r < r1 - 0.6 {
        cuts.push(&cyl(cx, cy, z - 0.3, r + gw / 2.0, 1.0, seg) - &cyl(cx, cy, z - 1.0, r - gw / 2.0, 3.0, seg));
        r += pitch;
    }
    for [x, y, rr] in extra.iter().copied() {
        cuts.push(&cyl(x, y, z - 0.3, rr + gw / 2.0, 1.0, 32) - &cyl(x, y, z - 1.0, rr - gw / 2.0, 3.0, 32));
    }
    union(&cuts)
}

/// Box bed with a headboard at y1 and a pillow.
pub fn bed(x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let parts = vec![
        bx(x0, x1, y0, y1, z - 0.4, z + 3.0),
        bx(x0, x1, y1 - 1.2, y1, z - 0.4, z + 6.0),
        bx(x0 + 0.8, x1 - 0.8, y1 - 4.2, y1 - 1.2, z + 2.9, z + 3.9),
    ];
    let xm = (x0 + x1) / 2.0;
    let blanket = bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 4.6, z + 2.9, z + 3.5);
    union(&[parts, vec![blanket, bx(xm - 0.3, xm + 0.3, y0 - 0.01, y0 + 0.4, z, z + 3.0)]].concat())
}

/// Gabled dormer on the local -y slope of a 45-degree gable roof (ridge along local x) whose
/// shell is 2*half deep: front face at local y = -(half - 6), centerd on local x = e.
pub fn dormer(cfg: &Cfg, e: f64, hw: f64, half: f64) -> Manifold {
    let yf = -(half - 6.0);
    let keep = prism(&[[-half - 3.0, hw - 3.0], [0.0, hw + half], [0.0, hw + 80.0], [-half - 3.0, hw + 80.0]], -60.0, 60.0);
    let body = &bx(e - 4.0, e + 4.0, yf, -6.0, hw + 6.3, hw + 14.0) ^ &keep;
    let gable = xz_prism(&[[e - 4.6, hw + 13.9], [e + 4.6, hw + 13.9], [e, hw + 18.5]], yf - 0.6, -6.0);
    let m = cfg.pick(0.5, 0.5);
    let rec = bx(e - 2.2, e + 2.2, yf - 1.0, yf + 1.2, hw + 7.6, hw + 12.8);
    let bars = vec![
        bx(e - m, e + m, yf - 0.2, yf + 1.3, hw + 7.6, hw + 12.8),
        bx(e - 2.2, e + 2.2, yf - 0.2, yf + 1.3, hw + 10.2 - m, hw + 10.2 + m),
    ];
    let sill = bx(e - 3.0, e + 3.0, yf - 1.0, yf + 0.01, hw + 6.8, hw + 7.6);
    union(&[vec![diff(&union(&[body, gable]), &[rec])], bars, vec![sill]].concat())
}

/// Face-local engaged columns and a coved entablature round a square-headed door at u.
pub fn column_door(cfg: &Cfg, u_: f64, z0: f64, h: f64) -> Manifold {
    let cr = 1.2;
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = u_ + s * 7.4;
        parts.push(cyl(x, -1.1, z0 - 0.01, cr, h + 0.02, cfg.seg(24)));
        parts.push(bx(x - 1.7, x + 1.7, -2.6, 0.3, z0 - 0.01, z0 + 1.2));
        parts.push(hull(&[
            bx(x - 1.2, x + 1.2, -2.3, 0.1, z0 + h - 1.2, z0 + h - 1.19),
            bx(x - 1.8, x + 1.8, -2.6, 0.3, z0 + h - 0.01, z0 + h),
        ]));
    }
    let za = z0 + h;
    parts.push(prism(&[[0.3, za - 2.9], [0.3, za + 2.4], [-2.6, za + 2.4], [-2.6, za], [0.0, za - 2.6]], u_ - 9.4, u_ + 9.4));
    parts.push(prism(&[[0.3, za + 2.4], [-2.6, za + 2.4], [-1.4, za + 3.6], [0.3, za + 3.6]], u_ - 9.4, u_ + 9.4));
    union(&parts)
}

/// Face-local triangular pediment over a window lintel top zt.
pub fn pediment(u: f64, zt: f64, w: f64) -> Manifold {
    xz_prism(
        &[
            [u - w / 2.0, zt - 0.01],
            [u + w / 2.0, zt - 0.01],
            [u + w / 2.0, zt + 1.0],
            [u, zt + 1.0 + w * 0.28],
            [u - w / 2.0, zt + 1.0],
        ],
        -0.9,
        0.3,
    )
}

/// Face-local balconette under a window: slab on a 45-degree cove, turned balusters, rail.
pub fn balconette(cfg: &Cfg, u_: f64, zb: f64) -> Manifold {
    let br = cfg.pick(0.5, 0.55);
    let mut parts = vec![
        bx(u_ - 4.0, u_ + 4.0, -2.2, 0.3, zb - 1.0, zb),
        cove(u_ - 4.0, u_ + 4.0, zb - 1.0, 2.2),
        bx(u_ - 4.0, u_ + 4.0, -2.2, -1.1, zb + 4.0, zb + 5.0),
    ];
    for s in [-1.0, 1.0] {
        parts.push(bx(
            u_ + s * 4.0 - (if s > 0.0 { 1.0 } else { 0.0 }),
            u_ + s * 4.0 + (if s > 0.0 { 0.0 } else { 1.0 }),
            -2.2,
            0.3,
            zb - 0.01,
            zb + 5.0,
        ));
    }
    for x in linspace(u_ - 2.8, u_ + 2.8, 5) {
        parts.push(cyl(x, -1.65, zb - 0.01, br, 4.02, cfg.seg(24)));
        parts.push(sphere(br + 0.25, cfg.seg(16)).translate(x, -1.65, zb + 2.0));
    }
    union(&parts)
}

/// Joint grooves for a round tower: horizontal ring grooves every course and radial head
/// joints staggered half a block course to course.
pub fn round_ashlar_cuts(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    r: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    course: f64,
    block: f64,
    skip: &Manifold,
) -> Manifold {
    let g = gap(cfg);
    let dep = cfg.pick(0.35, 0.45);
    let n = (((z1 - z0) / course).round_ties_even() as i64).max(1);
    let ch = (z1 - z0) / n as f64;
    let mut cuts: Vec<Manifold> = Vec::new();
    let ring_out = r + 1.0;
    for i in 1..n {
        let z = z0 + i as f64 * ch;
        cuts.push(
            &cyl(cx, cy, z - g / 2.0, ring_out, g, cfg.seg(96)) - &cyl(cx, cy, z - g, r - dep, g * 2.0 + 0.01, cfg.seg(96)),
        );
    }
    let k = ((2.0 * PI * r / block) as i64).max(6);
    // FDM: course lines only
    for i in 0..if !cfg.fdm { n } else { 0 } {
        let za = z0 + i as f64 * ch;
        let off = (if i % 2 != 0 { 0.5 } else { 0.0 }) + rng.uniform(-0.08, 0.08);
        for j in 0..k {
            let a = 2.0 * PI * (j as f64 + off) / k as f64;
            let slab = bx(r - dep, r + 1.0, -g / 2.0, g / 2.0, za, za + ch).rotate(0.0, 0.0, a.to_degrees());
            cuts.push(slab.translate(cx, cy, 0.0));
        }
    }
    let c = union(&cuts);
    let c = &c - skip;
    c
}

/// Conical slate roof: stacked frustum tiers (each tier's butt stands proud of the one above)
/// with staggered vertical slate joints on resin, a lead cap and a spire finial with a ball.
/// Flat underside at z0.
pub fn slate_cone(cfg: &Cfg, cx: f64, cy: f64, mut z0: f64, r: f64, h: f64, row: f64, finial: bool) -> Manifold {
    let seg = cfg.seg(96);
    // square eave band: the cone never ends in a knife edge
    let eh = cfg.pick(0.9, 1.2);
    let eave = cyl(cx, cy, z0, r + 0.3, eh, seg);
    z0 += eh - 0.01;
    let mut tiers = vec![eave];
    let n = ((h * 0.82 / row) as i64).max(2);
    let hs = h * 0.82;
    for i in 0..n {
        let za = z0 + i as f64 * hs / n as f64;
        let zb = za + hs / n as f64 + 0.6;
        let ra = r * (1.0 - (za - z0) / h);
        let rb = r * (1.0 - (zb - z0) / h);
        let butt = cfg.pick(0.45, 0.55);
        // square butt edge: no knife-edged tier lips
        let bh = cfg.pick(0.8, 1.1);
        tiers.push(cyl(cx, cy, za, ra + butt, bh, seg));
        tiers.push(cylinder(zb - za - bh, ra + butt, rb, seg).translate(cx, cy, za + bh - 0.01));
    }
    let cone_ = cylinder(h, r, 0.0, seg).translate(cx, cy, z0);
    let mut m = union(&[vec![cone_], tiers].concat());
    if !cfg.fdm {
        let mut slits: Vec<Manifold> = Vec::new();
        for i in 0..n {
            let za = z0 + i as f64 * hs / n as f64;
            let ra = r * (1.0 - (za - z0) / h) + 0.6;
            let k = ((2.0 * PI * ra / 3.6) as i64).max(8);
            let off = 0.5 * modulo(i as f64, 2.0);
            for j in 0..k {
                let a = 360.0 * (j as f64 + off) / k as f64;
                let s = bx(ra - 0.6, ra + 1.0, -0.17, 0.17, za - 0.01, za + hs / n as f64 * 0.75).rotate(0.0, 0.0, a);
                slits.push(s.translate(cx, cy, 0.0));
            }
        }
        m = diff(&m, &slits);
    }
    // lead cap where the slates stop, then the spire
    let zc = z0 + hs;
    let rc = r * (1.0 - hs / h);
    let cap = cylinder(h - hs, rc + 0.3, 0.0, seg).translate(cx, cy, zc - 0.2);
    let mut parts = vec![m, cap];
    if finial {
        let rf = cfg.pick(0.55, 0.65);
        let top = z0 + h;
        parts.push(cyl(cx, cy, top - 1.0, rf, 5.5, 16));
        parts.push(sphere(cfg.pick(1.0, 1.2), 24).translate(cx, cy, top + 1.2));
        parts.push(cylinder(1.2, rf + 0.4, rf, 16).translate(cx, cy, top + 3.0));
        parts.push(cylinder(1.6, rf, 0.15, 16).translate(cx, cy, top + 4.2));
    }
    union(&parts)
}

/// Removable slate cone for a round tower of outer radius r_wall whose top (z_base) has an open
/// bore of radius r_bore. The eave underside flares out at 45 degrees from r_wall to r_wall + over,
/// so the roof prints upright without supports under the eaves; the cone rises h above the eave
/// line (over a fascia band) to a lead finial (collar, ball, spike). Slate courses every `rows` mm
/// along the slope start with a 45-degree step 0.4 mm proud of the course below (0.5 mm on FDM). A plug of radius r_bore - CLEAR, plug_h deep,
/// drops into the bore. Returns the roof in assembled position.
pub fn conical_roof(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    r_wall: f64,
    z_base: f64,
    h: f64,
    r_bore: f64,
    over: f64,
    plug_h: f64,
    rows: f64,
) -> Manifold {
    let seg = cfg.seg(96);
    let r = r_wall + over;
    let fascia = cfg.pick(1.2, 1.4);
    // eave line: 45-degree flare, then a fascia band
    let ze = z_base + over + fascia;
    let zt = ze + h;
    // the cone stops at this radius under the finial
    let r_t = 2.0;
    let slope = h.hypot(r);
    // course height
    let dz = rows * h / slope;
    let step = cfg.pick(0.4, 0.5);
    // cone surface radius at height z
    let rs = |z: f64| -> f64 { r * (1.0 - (z - ze) / h) };
    // revolved profile (radius, z): flare, fascia, then slate courses, each starting with a 45-degree
    // step out of the course below (no acute lips, no flat ledges), up to the truncated top
    let mut prof = vec![[0.0, z_base], [r_wall, z_base], [r, z_base + over], [r, ze]];
    let mut z = ze + dz;
    while z + dz < zt - r_t / r * h - 1.0 {
        prof.extend([[rs(z), z], [rs(z) + step, z + step]]);
        z += dz;
    }
    let zc = zt - r_t / r * h;
    prof.extend([[r_t, zc], [0.0, zc]]);
    let roof = revolve(&section(&prof), seg);
    let roof = roof.translate(cx, cy, 0.0);
    let plug = cyl(cx, cy, z_base - plug_h, r_bore - CLEAR, plug_h + 0.01, seg);
    // lead finial at the tip
    let fr = cfg.pick(0.6, 0.7);
    let collar = cylinder(2.0, r_t + 0.3, 1.3, cfg.seg(32)).translate(cx, cy, zc - 0.01);
    let ball = sphere(1.6, cfg.seg(32)).translate(cx, cy, zc + 3.0);
    let spike = cylinder(4.5, fr, fr, cfg.seg(24)).translate(cx, cy, zc + 4.0);
    union(&[roof, plug, collar, ball, spike])
}

/// Cutter for a half dog-bone socket in a wall-walk top at a segment end face x = x_end, the
/// socket running inward (side = +1 for an end at +x, -1 for an end at -x), centerd on y = yc.
/// Built by the shared connector kit (vkit_join.dogbone_socket, #141).
pub fn walk_socket(cfg: &Cfg, x_end: f64, side: f64, yc: f64, z_walk: f64) -> Manifold {
    dogbone_socket(cfg, [x_end, yc, if side > 0.0 { 0.0 } else { 180.0 }], z_walk, SOCK_D, SOCK_BAR, SOCK_R, SOCK_L)
}

/// Straight wall x0..x1, center line y = yc, from z = 0 to the walk Z_WALK (see module doc).
pub fn wall_run(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    yc: f64,
    rng: &mut Rng,
    sockets: [bool; 2],
    loops: &[f64],
    cornice: bool,
) -> Manifold {
    let l = x1 - x0;
    let body = bx(x0, x1, yc - 12.4, yc + 12.4, 0.0, Z_WALK);
    let plinth = hull(&[bx(x0, x1, yc - 12.6, yc + 12.6, 0.0, 4.0), bx(x0, x1, yc - 12.4, yc + 12.4, 4.2, 4.21)]);
    let front = ashlar_face(cfg, l, 4.2, Z_WALK, rng, 0, false);
    let back = ashlar_face(cfg, l, 4.2, Z_WALK, rng, 1, false);
    let (mut adds, mut cuts, mut clears) = (Vec::new(), Vec::new(), Vec::new());
    for u_ in loops.iter().copied() {
        let [fr, ct, cl] = arrow_loop(cfg, u_, 16.0, 9.0);
        adds.push(face_xf(&fr, "front", x0, x1, yc - 12.4, yc + 12.4));
        cuts.push(face_xf(&ct, "front", x0, x1, yc - 12.4, yc + 12.4));
        clears.push(cl);
    }
    let front = diff(&front, &clears);
    let tex = vec![face_xf(&front, "front", x0, x1, yc - 12.4, yc + 12.4), face_xf(&back, "back", x0, x1, yc - 12.4, yc + 12.4)];
    let k = (l / 9.0).round_ties_even().max(1.0);
    let par = crenellate(x0, x1, yc - 12.4, yc - 12.4 + 1.8, Z_WALK - 0.01, k as i64, "x");
    let cornice_m = prism(
        &[[yc - 12.4, Z_WALK - 2.25], [yc - 12.4, Z_WALK - 1.0], [yc - 12.65, Z_WALK - 1.0], [yc - 12.65, Z_WALK - 2.0]],
        x0,
        x1,
    );
    let m = union(&[vec![body, plinth], tex, adds, vec![par], if cornice { vec![cornice_m] } else { Vec::new() }].concat());
    cuts.extend(flag_joints(cfg, x0 + 0.5, x1 - 0.5, yc - 12.4 + 1.8, yc + 12.4 - 0.5, Z_WALK, rng, 5.0, &[]));
    if sockets[1] {
        cuts.push(walk_socket(cfg, x1, 1.0, yc + 1.0, Z_WALK));
    }
    if sockets[0] {
        cuts.push(walk_socket(cfg, x0, -1.0, yc + 1.0, Z_WALK));
    }
    diff(&m, &cuts)
}

/// Separate dog-bone clip lying flat with its bottom at z, centerd at (x, y), long axis along x
/// (vkit_join.dogbone_clip, #141). It fills two abutting walk_sockets and sits 0.2 mm below the walk.
pub fn dogbone(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    dogbone_clip(cfg, x, y, z, 0.0, SOCK_D, SOCK_BAR, SOCK_R, SOCK_L)
}
