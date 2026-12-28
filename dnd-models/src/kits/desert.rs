//! Parts shared by the Desert City.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::lantern;
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, jar, minmax, on_face, place, prism, revolve, rod, section,
    sphere, union, Opening, CLEAR, CYC, FLOOR, G, T,
};
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, opening_dress, pointed_shape};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

/// roof slab thickness
pub const FR: f64 = 3.0;
/// parapet thickness
pub const PT: f64 = 1.6;
/// sand plate top
pub const PH: f64 = 2.0;
/// floor slab thickness above the plate
pub const FL: f64 = 1.6;
/// roof slab thickness
pub const CIVIC_FR: f64 = 2.6;
/// sand plate thickness (deck-system name); building floors sit on it
pub const PZ: f64 = 2.0;
/// deck slab thickness
pub const DECK: f64 = 2.4;

/// Rounded rectangle cross-section centerd on the origin.
pub fn rrect(cfg: &Cfg, hx: f64, hy: f64, r: f64) -> CrossSection {
    let r = r.min(hx - 0.1).min(hy - 0.1);
    CrossSection::square(2.0 * (hx - r), 2.0 * (hy - r), true).offset(r, JoinType::Round, 2.0, cfg.seg(32) as i32)
}

/// Box with rounded vertical edges.
pub fn rbox(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, r: f64) -> Manifold {
    let cs = rrect(cfg, (x1 - x0) / 2.0, (y1 - y0) / 2.0, r);
    Manifold::extrude(&cs, z1 - z0).translate((x0 + x1) / 2.0, (y0 + y1) / 2.0, z0)
}

pub fn arch(u: f64, z0: f64, w: f64, h: f64) -> Opening {
    Opening { kind: "pointed_door", u: u, z0: z0, w: w, h: h, ..Opening::default() }
}

/// Face-local lattice screen window: (cut, add). Square grid of bars set mid-wall, raised frame.
pub fn lattice(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, t: f64) -> [Manifold; 2] {
    let (bw, pitch) = (cfg.pick(0.8, 1.1), cfg.pick(2.0, 2.6));
    let cut = bx(u_ - w / 2.0, u_ + w / 2.0, -3.0, t + 3.0, z0, z0 + h);
    let mut bars: Vec<Manifold> = Vec::new();
    for x in arange(u_ - w / 2.0 + pitch, u_ + w / 2.0 - 0.5, pitch) {
        bars.push(bx(x - bw / 2.0, x + bw / 2.0, t / 2.0 - 0.6, t / 2.0 + 0.6, z0, z0 + h));
    }
    for z in arange(z0 + pitch, z0 + h - 0.5, pitch) {
        bars.push(bx(u_ - w / 2.0, u_ + w / 2.0, t / 2.0 - 0.6, t / 2.0 + 0.6, z - bw / 2.0, z + bw / 2.0));
    }
    let frame = &bx(u_ - w / 2.0 - 1.2, u_ + w / 2.0 + 1.2, -0.6, 0.3, z0 - 1.2, z0 + h + 1.2)
        - &bx(u_ - w / 2.0, u_ + w / 2.0, -1.0, 1.0, z0, z0 + h);
    let sill = bx(u_ - w / 2.0 - 1.6, u_ + w / 2.0 + 1.6, -1.1, 0.3, z0 - 1.6, z0 - 0.6);
    [cut.clone(), union(&[&union(&bars) ^ &cut, frame, sill])]
}

/// Face-local palm-trunk beam ends: cylinders through the wall, protruding, with a ring groove.
pub fn vigas(cfg: &Cfg, us: &[f64], z: f64, protrude: f64, t: f64, r: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for u_ in us.iter().copied() {
        let b = cyl_y(u_, z, r, -protrude, t - 0.3, cfg.seg(20));
        let ring = &cyl_y(u_, z, r + 0.5, -protrude + 0.6, -protrude + 1.0, cfg.seg(20))
            - &cyl_y(u_, z, r - 0.25, -5.0, 5.0, cfg.seg(20));
        out.push(if protrude > 1.6 { &b - &ring } else { b });
    }
    union(&out)
}

/// Iron bracket from a wall face at yface toward sgn * y with a hanging lantern and a 45-degree strut.
pub fn wall_lamp(cfg: &Cfg, x: f64, yface: f64, z: f64, sgn: f64, reach: f64) -> Manifold {
    let rr = cfg.r_haft(0.5);
    let tip = [x, yface + sgn * reach, z];
    let mut parts = vec![
        rod(v(x, yface - sgn * 0.4, z), V3(tip), rr, cfg.seg(12)),
        rod(v(x, yface - sgn * 0.4, z - reach + 0.6), v(x, yface + sgn * (reach - 0.6), z), rr, cfg.seg(12)),
        at(&sphere(rr + 0.15, cfg.seg(12)), V3(tip)),
    ];
    parts.push(lantern(cfg, tip[0], tip[1], z + 0.1, 1.1, 3.2, 1.6));
    union(&parts)
}

/// Wall shelf with a 45-degree underside, proud of the wall face at yface toward sgn * y.
pub fn shelf(x0: f64, x1: f64, yface: f64, z: f64, sgn: f64, d: f64) -> Manifold {
    let y_out = yface + sgn * d;
    let poly = vec![[yface - sgn * 0.3, z - d], [yface - sgn * 0.3, z + 0.9], [y_out, z + 0.9], [y_out, z], [yface, z - d]];
    prism(&poly, x0, x1)
}

/// Rug hung on a wall whose inner face is at yface (proud toward sgn * y): border, central lozenge
/// and a fringe below.
pub fn wall_rug(cfg: &Cfg, x: f64, yface: f64, z0: f64, w: f64, h: f64, sgn: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let [ya, yb] = minmax(yface + 0.2 * -sgn, yface + sgn * t);
    let body = bx(x - w / 2.0, x + w / 2.0, ya, yb, z0, z0 + h);
    let [yc, yd] = minmax(yface + sgn * t - 0.1 * sgn, yface + sgn * (t + 0.4));
    let border = &bx(x - w / 2.0, x + w / 2.0, yc, yd, z0, z0 + h)
        - &bx(x - w / 2.0 + 1.2, x + w / 2.0 - 1.2, yc - 1.0, yd + 1.0, z0 + 1.2, z0 + h - 1.2);
    let lz = w.min(h) * 0.28;
    let loz = &bx(-lz, lz, -0.5, 0.5, -lz, lz).rotate(0.0, 45.0, 0.0).translate(x, (yc + yd) / 2.0, z0 + h / 2.0)
        ^ &bx(x - w, x + w, yc, yd, z0, z0 + h);
    let (fw, fp) = (cfg.pick(0.7, 1.0), cfg.pick(1.6, 2.2));
    let fringe = arange(x - w / 2.0 + 0.8, x + w / 2.0 - 0.4, fp)
        .into_iter()
        .map(|u_| bx(u_ - fw / 2.0, u_ + fw / 2.0, ya, yb, z0 - 1.6, z0 + 0.1))
        .collect::<Vec<_>>();
    union(&[vec![body, border, loz], fringe].concat())
}

pub fn rug_stack(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64, n: i64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let (ww, dd) = (w - 0.5 * k as f64, d - 0.3 * k as f64);
        let b = bx(x - ww / 2.0, x + ww / 2.0, y - dd / 2.0, y + dd / 2.0, z + k as f64 * 1.1, z + k as f64 * 1.1 + 1.1);
        let stripe = bx(
            x - ww / 2.0 - 1.0,
            x + ww / 2.0 + 1.0,
            y - dd / 2.0 - 0.3,
            y - dd / 2.0 + 0.25,
            z + k as f64 * 1.1 + 0.45,
            z + k as f64 * 1.1 + 0.7,
        );
        out.push(if !cfg.fdm { &b - &stripe } else { b });
    }
    union(&out)
}

pub fn rug_roll(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let c = cyl(x, y, z, r, h, cfg.seg(24));
    let spiral = &cyl(x, y, z + h - 0.3, r - 0.4, 0.6, cfg.seg(24))
        - &cyl(x, y, z + h - 1.0, r - 0.4 - cfg.pick(0.35, 0.5), 2.0, cfg.seg(24));
    diff(&c, &[spiral])
}

/// Rounded heap of spice or grain.
pub fn heap(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, hh: f64) -> Manifold {
    &sphere(r, cfg.seg(24)).scale(1.0, 1.0, hh / r).translate(x, y, z) ^ &bx(x - r, x + r, y - r, y + r, z, z + hh + 1.0)
}

pub fn basket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, fill: bool) -> Manifold {
    let wl = cfg.pick(0.6, 1.0);
    let (r, h) = (r.max(wl + 0.9), h.max(wl + 0.9));
    let b = &cyl(x, y, z, r, h, cfg.seg(32)) - &cyl(x, y, z + wl, r - wl, h, cfg.seg(32));
    let rim = &cyl(x, y, z + h - 0.5, r + 0.25, 0.5, cfg.seg(32)) - &cyl(x, y, z, r - wl, h + 1.0, cfg.seg(32));
    // the 0.25 mm rim roll is below the FDM minimum
    let mut parts = if cfg.fdm { vec![b.clone()] } else { vec![b, rim] };
    if fill {
        parts.push(union(&[
            cyl(x, y, z + wl - 0.05, r - wl + 0.05, h - wl - 0.3, cfg.seg(32)),
            heap(cfg, x, y, z + h - 0.4, r - wl + 0.1, r * 0.55),
        ]));
    }
    union(&parts)
}

pub fn open_sack(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let body = &sphere(1.0, cfg.seg(24)).scale(r, r, h * 0.55).translate(x, y, z + h * 0.45)
        ^ &bx(x - r - 1.0, x + r + 1.0, y - r - 1.0, y + r + 1.0, z, z + h);
    let roll = cyl(x, y, z + h - 0.9, r * 0.8 + 0.4, 0.9, cfg.seg(24));
    union(&[body, roll, heap(cfg, x, y, z + h - 0.1, r * 0.8, 1.0)])
}

/// Lip width and height (vertical-sided lip; 0.8 mm resin, 1.0 mm FDM wide).
pub fn lip_dims(cfg: &Cfg) -> [f64; 2] {
    cfg.choose([0.8, 0.6], [1.0, 0.6])
}

/// Locating lip on a wall-ring top round the inner rectangle (inner face flush with it, vertical
/// sides). grow > 0 gives the matching groove for a lid underside: clearance grow all round and a
/// 45-degree peaked roof, so the lid prints flat on its underside without supports.
pub fn lip(cfg: &Cfg, ix0: f64, ix1: f64, iy0: f64, iy1: f64, z: f64, grow: f64) -> Manifold {
    let [lw, lh] = lip_dims(cfg);
    if grow <= 0.0 {
        return &bx(ix0 - lw, ix1 + lw, iy0 - lw, iy1 + lw, z - 0.3, z + lh) - &bx(ix0, ix1, iy0, iy1, z - 1.0, z + lh + 1.0);
    }
    let g = grow;
    let za = z + lh + g;
    // outer and inner extents of the groove beyond the inner rectangle
    let (o, i) = (lw + g, -g);
    let h = (o - i) / 2.0;
    let walls = &bx(ix0 - o, ix1 + o, iy0 - o, iy1 + o, z - 1.0, za) - &bx(ix0 - i, ix1 + i, iy0 - i, iy1 + i, z - 2.0, za + 1.0);
    let outer = hull(&[
        bx(ix0 - o, ix1 + o, iy0 - o, iy1 + o, za - 0.01, za),
        bx(ix0 - o + h, ix1 + o - h, iy0 - o + h, iy1 + o - h, za + h - 0.01, za + h),
    ]);
    let inner = hull(&[
        bx(ix0 - i, ix1 + i, iy0 - i, iy1 + i, za - 0.02, za - 0.01),
        bx(ix0 - i + h, ix1 + i - h, iy0 - i + h, iy1 + i - h, za + h, za + h + 0.01),
    ]);
    let roof = &outer - &hull(&[inner, bx(ix0 - i, ix1 + i, iy0 - i, iy1 + i, za - 0.02, za + h + 0.01)]);
    &walls + &roof
}

pub fn lip_gap(cfg: &Cfg) -> f64 {
    cfg.pick(0.3, 0.45)
}

/// Flat roof slab from z to z + FR with the lip groove for the inner rectangle in its underside.
pub fn lid_slab(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, inner: [f64; 4], r: f64) -> Manifold {
    let s = rbox(cfg, x0, x1, y0, y1, z, z + FR, r);
    &s - &lip(cfg, inner[0], inner[1], inner[2], inner[3], z, lip_gap(cfg))
}

/// Extrude a (y, z) cross-section along X from x0 to x1.
pub fn xprism(cs: &CrossSection, x0: f64, x1: f64) -> Manifold {
    let m = Manifold::extrude(cs, x1 - x0).translate(0.0, 0.0, x0);
    place(&m, CYC, V3::splat(0.0))
}

/// Parapet along the chosen edges of the lid outline, top at z + h, with rounded-edge crenels.
pub fn parapet(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, faces: &[&'static str], h: f64, r: f64) -> Manifold {
    let clipper = rbox(cfg, x0, x1, y0, y1, z - 0.1, z + h + 1.0, r);
    // thicker merlons in FDM
    let pt = cfg.pick(PT, 2.0);
    let mut walls: Vec<Manifold> = Vec::new();
    if faces.contains(&"front") {
        walls.push(bx(x0, x1, y0, y0 + pt, z - 0.1, z + h));
    }
    if faces.contains(&"back") {
        walls.push(bx(x0, x1, y1 - pt, y1, z - 0.1, z + h));
    }
    if faces.contains(&"left") {
        walls.push(bx(x0, x0 + pt, y0, y1, z - 0.1, z + h));
    }
    if faces.contains(&"right") {
        walls.push(bx(x1 - pt, x1, y0, y1, z - 0.1, z + h));
    }
    let p = &union(&walls) ^ &clipper;
    let (cw, pitch, dep) = (2.2, 5.2, 1.2);
    let mut cuts: Vec<Manifold> = Vec::new();
    for x in arange(x0 + 4.0, x1 - 3.5, pitch) {
        cuts.push(bx(x - cw / 2.0, x + cw / 2.0, y0 - 1.0, y1 + 1.0, z + h - dep, z + h + 1.0));
    }
    for y in arange(y0 + 4.0, y1 - 3.5, pitch) {
        cuts.push(bx(x0 - 1.0, x1 + 1.0, y - cw / 2.0, y + cw / 2.0, z + h - dep, z + h + 1.0));
    }
    let p = diff(&p, &cuts);
    p
}

/// Small solid dome on a drum, with a ring molding and a finial.
pub fn dome(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, drum: f64) -> Manifold {
    let sg = cfg.seg(48);
    let mut d = union(&[
        cyl(x, y, z - 0.1, r, drum + 0.1, sg),
        &sphere(r, sg).translate(x, y, z + drum)
            ^ &bx(x - r - 1.0, x + r + 1.0, y - r - 1.0, y + r + 1.0, z + drum, z + drum + r + 1.0),
    ]);
    // ring molding at the springing (a 0.5 mm flange is below the FDM minimum)
    if !cfg.fdm {
        d = union(&[d, cone(x, y, z + drum - 0.6, r + 0.5, r + 0.5, 0.6, sg), cone(x, y, z + drum, r + 0.5, r, 0.5, sg)]);
    }
    let zt = z + drum + r;
    let d = union(&[
        d,
        cyl(x, y, zt - 0.4, cfg.pick(0.5, 0.6), 2.6, cfg.seg(16)),
        sphere(cfg.pick(0.8, 0.9), cfg.seg(16)).translate(x, y, zt + 1.4),
        sphere(cfg.pick(0.6, 0.7), cfg.seg(16)).translate(x, y, zt + 2.6),
    ]);
    d
}

/// Canale: half-round drain spout leaving a parapet foot, pointing along angle ang (deg).
pub fn spout(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, l: f64) -> Manifold {
    let r = cfg.pick(1.2, 1.45);
    let body = &cyl_x(0.0, 0.0, r, -1.0, l, cfg.seg(20)) ^ &bx(-2.0, l + 1.0, -2.0, 2.0, -r, 0.2);
    let trough = cyl_x(0.0, 0.2, 0.5, -0.4, l + 1.0, cfg.seg(16));
    diff(&body, &[trough]).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Roof hatch: raised frame round a blind plank-lined well, lid lying open beside it.
pub fn hatch(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d_: f64) -> Manifold {
    let fw = cfg.pick(1.2, 1.6);
    let fr = bx(x - w / 2.0 - fw, x + w / 2.0 + fw, y - d_ / 2.0 - fw, y + d_ / 2.0 + fw, z - 0.1, z + 1.2);
    let fr = &fr - &bx(x - w / 2.0, x + w / 2.0, y - d_ / 2.0, y + d_ / 2.0, z - 1.0, z + 2.0);
    let lt = cfg.pick(1.2, 1.7);
    let leaf = bx(x + w / 2.0 + 1.6, x + w / 2.0 + 1.6 + w, y - d_ / 2.0, y + d_ / 2.0, z - 0.1, z + lt);
    let gw = cfg.pick(0.15, 0.25);
    let grooves = [1.0, 2.0, 3.0]
        .into_iter()
        .map(|k| {
            bx(
                x + w / 2.0 + 1.6 + k * w / 4.0 - gw,
                x + w / 2.0 + 1.6 + k * w / 4.0 + gw,
                y - d_ / 2.0 - 1.0,
                y + d_ / 2.0 + 1.0,
                z + lt - 0.3,
                z + lt + 1.0,
            )
        })
        .collect::<Vec<_>>();
    let ring = &cyl(x + w / 2.0 + 2.6, y, z + lt - 0.1, cfg.pick(0.9, 1.3), 0.6, cfg.seg(16))
        - &cyl(x + w / 2.0 + 2.6, y, z, 0.45, 3.0, cfg.seg(16));
    // plank grooves and pull ring are below the FDM minimum
    if cfg.fdm {
        return union(&[fr.clone(), leaf.clone()]);
    }
    union(&[fr, diff(&leaf, &grooves), ring])
}

pub fn prism_yz(poly: &[[f64; 2]], x0: f64, x1: f64) -> Manifold {
    prism(poly, x0, x1)
}

/// Pointed arched opening with a raised plaster frame band. Face-local (cut, add).
pub fn door(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, band: f64) -> (Option<Manifold>, Manifold) {
    let proud = cfg.pick(0.8, 1.1);
    let cut = pointed_shape(cfg, u, z0, w, h, -3.0, T + 3.0, 0.0, None);
    let frame = &pointed_shape(cfg, u, z0, w, h, -proud, 0.2, band, None)
        - &pointed_shape(cfg, u, z0 - 1.0, w, h + 1.0, -2.0, 1.0, 0.0, None);
    (Some(cut), frame)
}

/// Palm-trunk beam ends (kit vigas, r 1.2 mm); FDM protrusion 1.6 mm, so no sub-millimeter end ring.
pub fn civic_vigas(cfg: &Cfg, us: &[f64], z: f64) -> Manifold {
    vigas(cfg, us, z, cfg.pick(1.8, 1.6), T, 1.2)
}

/// Face-local pointed window with a diagonal lattice screen set 0.5 mm behind the wall face, a
/// raised frame and a 45-degree sill. Returns (cut, add).
pub fn pointed_lattice(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, t: f64) -> (Option<Manifold>, Manifold) {
    let cut = pointed_shape(cfg, u_, z0, w, h, -3.0, t + 3.0, 0.0, None);
    let bw = cfg.pick(0.8, 1.1);
    let sp = cfg.pick(2.6, 3.4);
    let zc = z0 + h / 2.0;
    let mut bars: Vec<Manifold> = Vec::new();
    for k in arange(-h, h + 0.1, sp) {
        for ang in [45.0, -45.0] {
            bars.push(bx(-h, h, 0.5, 1.9, -bw / 2.0, bw / 2.0).rotate(0.0, ang, 0.0).translate(u_ + k, 0.0, zc));
        }
    }
    let screen = &union(&bars) ^ &pointed_shape(cfg, u_, z0, w, h, 0.5, 1.9, 0.1, None);
    let sill = hull(&[
        bx(u_ - w / 2.0 - 1.0, u_ + w / 2.0 + 1.0, -1.2, 0.2, z0 - 1.2, z0),
        bx(u_ - w / 2.0 - 1.0, u_ + w / 2.0 + 1.0, -0.01, 0.2, z0 - 2.4, z0 - 2.39),
    ]);
    let frame = &pointed_shape(cfg, u_, z0, w, h, -cfg.pick(0.6, 1.1), 0.2, cfg.pick(1.0, 1.2), None)
        - &pointed_shape(cfg, u_, z0 - 1.0, w, h + 1.0, -2.0, 1.0, 0.0, None);
    (Some(cut), union(&[screen, sill, frame]))
}

/// Rounded box centerd on the origin, half-size hx x hy and corner radius r, offset by d all round
/// (concentric corners).
pub fn crbox(cfg: &Cfg, hx: f64, hy: f64, r: f64, z0: f64, z1: f64, d: f64) -> Manifold {
    let (hx, hy, r) = (hx + d, hy + d, r + d);
    let r = r.min(hx - 0.05).min(hy - 0.05).max(0.3);
    Manifold::extrude(&rrect(cfg, hx, hy, r), z1 - z0).translate(0.0, 0.0, z0)
}

/// Mud-brick coursing over the outer face of a rounded shell (crbox hx, hy, r): horizontal grooves
/// every 3.2 mm and, on resin, staggered head joints on the straight runs. Returns cuts.
pub fn coursing_cuts(cfg: &Cfg, hx: f64, hy: f64, r: f64, z0: f64, z1: f64) -> Vec<Manifold> {
    let (gw, gd) = (cfg.pick(0.4, 0.6), cfg.pick(0.3, 0.45));
    let mut cuts: Vec<Manifold> = Vec::new();
    let zs = arange(z0 + 3.2, z1 - 1.5, 3.2);
    for (k, z) in zs.iter().copied().enumerate() {
        cuts.push(&crbox(cfg, hx, hy, r, z, z + gw, 1.0) - &crbox(cfg, hx, hy, r, z - 1.0, z + gw + 1.0, -gd));
        // head joints only on resin: on FDM they leave sub-millimeter lands
        if cfg.fdm {
            continue;
        }
        let zb = if k != 0 { z - 3.2 + gw } else { z0 + 0.6 };
        let off = 3.0 * modulo(k as f64, 2.0);
        for sx in [-1.0, 1.0] {
            for u in arange(-hx + r + 1.0 + off, hx - r - 1.0, 6.0) {
                cuts.push(bx(u - gw / 2.0, u + gw / 2.0, sx * hy - gd, sx * hy + gd, zb, z));
            }
            for v_ in arange(-hy + r + 1.0 + off, hy - r - 1.0, 6.0) {
                cuts.push(bx(sx * hx - gd, sx * hx + gd, v_ - gw / 2.0, v_ + gw / 2.0, zb, z));
            }
        }
    }
    cuts
}

/// Mud-brick shell, outer half-size hx x hy, corner radius r, floor slab PH..PH+FL, walls to zt.
/// faces: {face: [(cut, adds)]} with cut / adds in face-local coordinates (vkit.on_face).
pub fn adobe(cfg: &Cfg, hx: f64, hy: f64, r: f64, zt: f64, faces: &[(&str, Vec<(Option<Manifold>, Manifold)>)]) -> Manifold {
    let s = &crbox(cfg, hx, hy, r, 0.0, zt, 0.0) - &crbox(cfg, hx - T, hy - T, r - T, PH + FL, zt + 1.0, 0.0);
    let s = diff(&s, &coursing_cuts(cfg, hx, hy, r, PH, zt));
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for &(face, ref ops) in faces {
        for &(ref c, ref a) in ops {
            if let Some(c) = c {
                cuts.push(on_face(c, face, 2.0 * hx, 2.0 * hy));
            }
            adds.push(on_face(a, face, 2.0 * hx, 2.0 * hy));
        }
    }
    union(&[vec![diff(&s, &cuts)], adds].concat())
}

/// Ripple rings for a water surface at z inside the given rectangle (raised round-topped rings).
pub fn water(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, n: i64) -> Manifold {
    let rw = cfg.pick(0.7, 1.1);
    let mut out: Vec<Manifold> = Vec::new();
    let (cx, cy) = ((x0 + x1) / 2.0 + rng.uniform(-1.0, 1.0), (y0 + y1) / 2.0 + rng.uniform(-1.0, 1.0));
    let clip = bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, z - 1.0, z + 1.0);
    for k in 0..n {
        let rr = 1.4 + 2.2 * k as f64;
        out.push(
            &(&cyl(cx, cy, z - 0.1, rr + rw / 2.0, 0.35, cfg.seg(48)) - &cyl(cx, cy, z - 1.0, rr - rw / 2.0, 3.0, cfg.seg(48)))
                ^ &clip,
        );
    }
    union(&out)
}

/// Mud-brick bench (mastaba) with a rounded front edge.
pub fn bench(x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let b = hull(&[bx(x0, x1, y0, y1, z - 0.1, z + h - 0.8), bx(x0 + 0.5, x1 - 0.5, y0 + 0.5, y1 - 0.5, z + h - 0.01, z + h)]);
    b
}

/// Lip on the wall line of an interior rounded rectangle (hx, hy, r): its inner face continues the
/// interior wall face, its outer flank slopes at 45 degrees from offset w at z to w - h at z + h.
/// grow offsets it outward all round (the matching groove in a lid underside); below extends it under z
/// along the same flank.
pub fn rring_lip(cfg: &Cfg, hx: f64, hy: f64, r: f64, z: f64, w: f64, h: f64, grow: f64, below: f64) -> Manifold {
    let hh = h + grow;
    let lo = crbox(cfg, hx, hy, r, z - below, z - below + 0.001, w + grow + below);
    let hi = crbox(cfg, hx, hy, r, z + hh - 0.001, z + hh, w - h);
    &hull(&[lo, hi]) - &crbox(cfg, hx, hy, r, z - below - 1.0, z + hh + 1.0, -grow)
}

/// Flat walkable roof lid on an adobe shell: slab zt..zt+FR with a groove matching the wall-top lip,
/// rounded parapet (or stepped merlons on the straight runs) and two side rain spouts.
pub fn roof_lid(cfg: &Cfg, hx: f64, hy: f64, r: f64, zt: f64, merlons: bool) -> (Manifold, f64) {
    let (hi_x, hi_y, ri) = (hx - T, hy - T, r - T);
    let z1 = zt + CIVIC_FR;
    let slab = crbox(cfg, hx, hy, r, zt, z1, 0.0);
    let par = &crbox(cfg, hx, hy, r, z1 - 0.01, z1 + 2.6, 0.0) - &crbox(cfg, hx - PT, hy - PT, r - PT, z1 - 1.0, z1 + 4.0, 0.0);
    // half-round coping on the parapet: a 45-degree chamfer on the inner top edge
    let cham = hull(&[
        crbox(cfg, hx - PT, hy - PT, r - PT, z1 + 2.0, z1 + 2.01, 0.0),
        crbox(cfg, hx - PT + 0.6, hy - PT + 0.6, r - PT + 0.6, z1 + 2.6, z1 + 2.61, 0.0),
    ]);
    let par = if !cfg.fdm { diff(&par, &[cham]) } else { par };
    let mut adds = vec![par];
    if merlons {
        let (mw, mh) = (2.6, 2.4);
        for u_ in arange(-hx + r + 2.0, hx - r - 1.0, 5.2) {
            for sy in [-1.0, 1.0] {
                adds.push(hull(&[
                    bx(
                        u_,
                        u_ + mw,
                        sy * hy - (if sy > 0.0 { PT } else { 0.0 }),
                        sy * hy + (if sy > 0.0 { 0.0 } else { PT }),
                        z1 + 2.5,
                        z1 + 2.5 + mh - 0.9,
                    ),
                    bx(
                        u_ + 0.6,
                        u_ + mw - 0.6,
                        sy * hy - (if sy > 0.0 { PT } else { 0.0 }),
                        sy * hy + (if sy > 0.0 { 0.0 } else { PT }),
                        z1 + 2.5 + mh - 0.01,
                        z1 + 2.5 + mh,
                    ),
                ]));
            }
        }
        for v_ in arange(-hy + r + 2.0, hy - r - 1.0, 5.2) {
            for sx in [-1.0, 1.0] {
                adds.push(hull(&[
                    bx(
                        sx * hx - (if sx > 0.0 { PT } else { 0.0 }),
                        sx * hx + (if sx > 0.0 { 0.0 } else { PT }),
                        v_,
                        v_ + mw,
                        z1 + 2.5,
                        z1 + 2.5 + mh - 0.9,
                    ),
                    bx(
                        sx * hx - (if sx > 0.0 { PT } else { 0.0 }),
                        sx * hx + (if sx > 0.0 { 0.0 } else { PT }),
                        v_ + 0.6,
                        v_ + mw - 0.6,
                        z1 + 2.5 + mh - 0.01,
                        z1 + 2.5 + mh,
                    ),
                ]));
            }
        }
    }
    let (mut spouts, mut notches) = (Vec::new(), Vec::new());
    // rain spouts: open channels on a 45-degree bracket, through a notch in the parapet
    for sx in [-1.0, 1.0] {
        let [xa, xb] = minmax(sx * (hx - 0.5), sx * (hx + 2.0));
        // FDM: wider spout, so the channel sides stay at least 1 mm
        let sw = cfg.pick(1.0, 1.5);
        let sp =
            hull(&[bx(xa, xb, -sw, sw, z1 + 0.2, z1 + 1.6), bx(sx * hx - 0.01, sx * hx + 0.01, -sw, sw, z1 - 2.6, z1 - 2.59)]);
        let [ca, cb] = minmax(sx * (hx - PT - 0.5), sx * (hx + 2.5));
        let ch = bx(ca, cb, -0.45, 0.45, z1 + 0.9, z1 + 3.0);
        spouts.push(diff(&sp, &[ch.clone()]));
        notches.push(ch);
    }
    adds[0] = diff(&adds[0], &notches);
    adds.extend(spouts);
    let lid = union(&[vec![slab], adds].concat());
    (diff(&lid, &[rring_lip(cfg, hi_x, hi_y, ri, zt, 1.2, 0.5, CLEAR, 0.6)]), z1)
}

/// Stacked dome finial: collar, ball, shaft, small ball and spike (scale s).
pub fn finial(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64) -> Manifold {
    let sg = cfg.seg(20);
    let parts = vec![
        cone(x, y, z - 0.5, 1.4 * s, 0.9 * s, 1.4 * s, sg),
        sphere(1.3 * s, sg).translate(x, y, z + 1.6 * s),
        cyl(x, y, z + 2.4 * s, cfg.r_haft(0.5 * s), 2.6 * s, sg),
        sphere(cfg.pick(0.85, 0.95) * s, sg).translate(x, y, z + 5.0 * s),
        cone(x, y, z + 5.6 * s, cfg.pick(0.55, 0.7), 0.3, 2.2 * s, sg),
    ];
    union(&parts)
}

/// Drum (radius R, height drum) with a 45-degree molding, dome (radius R, height R*k) and a finial
/// of scale fin. niches > 0 cuts that many blind pointed arches 0.6 mm into the drum.
/// Returns (dome, z_top).
pub fn drum_dome(cfg: &Cfg, x: f64, y: f64, zb: f64, r: f64, drum: f64, k: f64, niches: i64, fin: f64) -> (Manifold, f64) {
    let sg = cfg.seg(96);
    let zd = zb + drum;
    let body = cyl(x, y, zb - 0.01, r, drum + 0.02, sg);
    let mould = union(&[cone(x, y, zd - 1.4, r, r + 0.8, 0.8, sg), cyl(x, y, zd - 0.6, r + 0.8, 0.8, sg)]);
    let cap =
        (&sphere(r, sg).scale(1.0, 1.0, k) ^ &bx(-r - 1.0, r + 1.0, -r - 1.0, r + 1.0, 0.0, r * k + 1.0)).translate(x, y, zd);
    let mut m = union(&[body, mould, cap]);
    if niches != 0 && drum > 4.0 {
        let mut cuts: Vec<Manifold> = Vec::new();
        for j in 0..niches {
            let a = 360.0 * j as f64 / niches as f64;
            let n = pointed_shape(cfg, 0.0, zb + 1.0, 2.6, drum - 3.0, -1.0, 0.6, 0.0, None)
                .translate(0.0, -r, 0.0)
                .rotate(0.0, 0.0, a);
            cuts.push(n.translate(x, y, 0.0));
        }
        m = diff(&m, &cuts);
    }
    let zt = zd + r * k;
    (union(&[m, finial(cfg, x, y, zt - 0.4, fin)]), zt)
}

/// 45-degree conical cavity (base radius r at z) hollowing a dome lid from below.
pub fn dome_cavity(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    cone(x, y, z - 0.01, r, 0.0, r, cfg.seg(64))
}

pub fn star_cs(ro: f64, ri: f64, n: i64, rot: f64) -> CrossSection {
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for k in 0..2 * n {
        let a = rot + PI * k as f64 / n as f64 + PI / 2.0;
        let rr = if k % 2 == 0 { ro } else { ri };
        pts.push([rr * a.cos(), rr * a.sin()]);
    }
    section(&pts)
}

/// n star-shaped skylight shafts cut radially from the dome center (x, y, zc) outward at polar
/// degrees from vertical, so the shaft walls stand square to the dome surface. Returns cuts.
pub fn star_skylights(x: f64, y: f64, zc: f64, polar: f64, ro: f64, n: i64, l: f64, rot: f64) -> Vec<Manifold> {
    let mut cuts: Vec<Manifold> = Vec::new();
    for j in 0..n {
        let az = rot.to_degrees() + 360.0 * j as f64 / n as f64;
        cuts.push(Manifold::extrude(&star_cs(ro, ro * 0.45, 5, 0.0), l).rotate(0.0, polar, az).translate(x, y, zc));
    }
    cuts
}

/// Stone water trough with water 1.3 mm below the rim, ripples and a worn lip.
pub fn trough(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, h: f64, rng: &mut Rng) -> Manifold {
    let wt = cfg.pick(1.4, 1.6);
    let t =
        hull(&[bx(x0, x1, y0, y1, PH - 0.1, PH + h - 0.5), bx(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, PH + h - 0.01, PH + h)]);
    let t = &t - &bx(x0 + wt, x1 - wt, y0 + wt, y1 - wt, PH + 1.0, PH + h + 1.0);
    let zw = PH + h - 1.3;
    let water_ = bx(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, PH + 0.9, zw);
    union(&[t, water_, water(cfg, x0 + wt, x1 - wt, y0 + wt, y1 - wt, zw, rng, 2)])
}

/// Straight courtyard wall (box) with pointed arched openings (u positions along the wall) and
/// rounded merlons on top; mud-brick coursing on both faces.
pub fn arcade_wall(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    ztop: f64,
    arches: &[[f64; 3]],
    axis: &str,
    skip: &[[f64; 2]],
) -> Manifold {
    let w = bx(x0, x1, y0, y1, 0.0, ztop);
    let mut cuts: Vec<Manifold> = Vec::new();
    let (gw, gd) = (cfg.pick(0.4, 0.6), cfg.pick(0.3, 0.45));
    for z in arange(PH + 3.2, ztop - 1.0, 3.2) {
        if axis == "x" {
            cuts.extend([
                bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y0 + gd, z, z + gw),
                bx(x0 - 1.0, x1 + 1.0, y1 - gd, y1 + 1.0, z, z + gw),
            ]);
        } else {
            cuts.extend([
                bx(x0 - 1.0, x0 + gd, y0 - 1.0, y1 + 1.0, z, z + gw),
                bx(x1 - gd, x1 + 1.0, y0 - 1.0, y1 + 1.0, z, z + gw),
            ]);
        }
    }
    let mut adds: Vec<Manifold> = Vec::new();
    for [u_, aw, ah] in arches.iter().copied() {
        let c: Manifold;
        let band: Manifold;
        if axis == "x" {
            c = pointed_shape(cfg, u_, PH + 0.6, aw, ah, y0 - 2.0, y1 + 2.0, 0.0, None);
            let pr = cfg.pick(0.6, 1.1);
            band = &pointed_shape(cfg, u_, PH + 0.6, aw, ah, y0 - pr, y1 + pr, cfg.pick(1.0, 1.2), None)
                - &pointed_shape(cfg, u_, PH, aw, ah + 1.0, y0 - 3.0, y1 + 3.0, 0.0, None);
        } else {
            c = pointed_shape(cfg, 0.0, PH + 0.6, aw, ah, -x1 - 2.0, -x0 + 2.0, 0.0, None)
                .rotate(0.0, 0.0, 90.0)
                .translate(0.0, u_, 0.0);
            let pr = cfg.pick(0.6, 1.1);
            band = (&pointed_shape(cfg, 0.0, PH + 0.6, aw, ah, -x1 - pr, -x0 + pr, cfg.pick(1.0, 1.2), None)
                - &pointed_shape(cfg, 0.0, PH, aw, ah + 1.0, -x1 - 3.0, -x0 + 3.0, 0.0, None))
                .rotate(0.0, 0.0, 90.0)
                .translate(0.0, u_, 0.0);
        }
        cuts.push(c);
        adds.push(band);
    }
    let w = diff(&w, &cuts);
    // rounded merlons
    let l = if axis == "x" { x1 - x0 } else { y1 - y0 };
    let n = (l / 4.4).floor() as i64;
    for j in 0..n {
        let f = (j as f64 + 0.5) / n as f64;
        if axis == "x" {
            let u_ = x0 + f * (x1 - x0);
            if skip.iter().copied().any(|[a, b]| a <= u_ && u_ <= b) {
                continue;
            }
            adds.push(union(&[
                bx(u_ - 1.3, u_ + 1.3, y0, y1, ztop - 0.01, ztop + 1.6),
                cyl_y(u_, ztop + 1.6, 1.3, y0, y1, cfg.seg(16)),
            ]));
        } else {
            let v_ = y0 + f * (y1 - y0);
            adds.push(union(&[
                bx(x0, x1, v_ - 1.3, v_ + 1.3, ztop - 0.01, ztop + 1.6),
                cyl_x(v_, ztop + 1.6, 1.3, x0, x1, cfg.seg(16)),
            ]));
        }
    }
    union(&[vec![w], adds].concat())
}

/// Square tower body with rounded vertical edges, tapering from half-size h0 (corner radius r0) at
/// z0 to h1 (corner radius r1) at z1.
pub fn frustum_rr(cfg: &Cfg, h0: f64, h1: f64, r0: f64, r1: f64, z0: f64, z1: f64) -> Manifold {
    hull(&[rbox(cfg, -h0, h0, -h0, h0, z0, z0 + 0.01, r0), rbox(cfg, -h1, h1, -h1, h1, z1 - 0.01, z1, r1)])
}

/// Place a face-local part (u along the face, y = 0 on the surface and positive into the wall, z up)
/// on a battered face that leans inwards by `slope` mm per mm of height and lies h0 from the tower
/// axis at z0. turn: degrees about Z from the front face (-Y): 90 right, 180 back, 270 left.
pub fn batter_xf(m: &Manifold, h0: f64, slope: f64, z0: f64, turn: f64) -> Manifold {
    let a = slope.atan();
    m.rotate(-a.to_degrees(), 0.0, 0.0).translate(0.0, -h0 - z0 * a.sin(), 0.0).rotate(0.0, 0.0, turn)
}

/// Three-legged brass brazier with a coal heap.
pub fn brazier(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let bowl = &cone(x, y, z + 2.2, 1.2, 2.2, 1.4, cfg.seg(24)) - &cone(x, y, z + 2.9, 1.0, 1.7, 1.0, cfg.seg(24));
    let coals = sphere(1.6, cfg.seg(16)).scale(1.0, 1.0, 0.5).translate(x, y, z + 3.0);
    let legs = [0.3_f64, 0.3 + 2.094, 0.3 + 4.189]
        .into_iter()
        .map(|a| {
            rod(
                v(x + 1.0 * a.cos(), y + 1.0 * a.sin(), z + 2.4),
                v(x + 1.9 * a.cos(), y + 1.9 * a.sin(), z - 0.1),
                cfg.r_haft(0.45),
                10,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![bowl, coals], legs].concat())
}

/// Irregular flagstone path: slabs 0.4 mm proud of the packed earth with 0.5 mm joints.
pub fn flagstones(x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, size: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let mut y = y0;
    while y < y1 - 1.0 {
        let h = rng.uniform(size * 0.8, size * 1.2).min(y1 - y);
        let mut x = x0 + rng.uniform(-1.5, 0.0);
        while x < x1 - 1.0 {
            let w = rng.uniform(size * 0.8, size * 1.4);
            let (xa, xb) = (x.max(x0), (x + w).min(x1));
            if xb - xa > 1.5 && h > 1.5 {
                out.push(hull(&[
                    bx(xa + 0.25, xb - 0.25, y + 0.25, y + h - 0.25, z - 0.2, z + 0.2),
                    bx(xa + 0.5, xb - 0.5, y + 0.5, y + h - 0.5, z + 0.39, z + 0.4),
                ]));
            }
            x += w;
        }
        y += h;
    }
    union(&out)
}

pub fn cs_rect(x0: f64, x1: f64, y0: f64, y1: f64) -> CrossSection {
    CrossSection::square(x1 - x0, y1 - y0, false).translate(x0, y0)
}

pub fn cs_rrect(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, r: f64) -> CrossSection {
    cs_rect(x0 + r, x1 - r, y0 + r, y1 - r).offset(r, JoinType::Round, 2.0, cfg.seg(48) as i32)
}

pub fn ext(cs: &CrossSection, z0: f64, z1: f64) -> Manifold {
    Manifold::extrude(cs, z1 - z0).translate(0.0, 0.0, z0)
}

/// Extrude a wall plan: outer CrossSection minus room/courtyard holes, up to the parapet top with
/// a softened (stepped-in) cap; `low` are extra wall CrossSections that stop at z_low (partitions
/// under a deck). Includes the floor slab over the whole outer outline.
pub fn plan_walls(outer: &CrossSection, holes: &[CrossSection], z_par: f64, low: &[CrossSection], z_low: f64) -> Manifold {
    let mut band = outer.clone();
    for h in holes {
        band = &band - h;
    }
    let mut parts = vec![
        ext(&band, PZ - 0.1, z_par - 0.8),
        ext(&band.offset(-0.4, JoinType::Round, 2.0, 0), z_par - 0.81, z_par),
        ext(outer, PZ - 0.1, PZ + FLOOR),
    ];
    for cs in low {
        parts.push(ext(cs, PZ - 0.1, z_low));
    }
    union(&parts)
}

/// Deck ledge round the inside of a convex room outline: flush with the walls at its foot,
/// `width` wide at its top (z_top), on a 45-degree underside.
pub fn ledge(cfg: &Cfg, room: &CrossSection, z_top: f64, width: f64) -> Manifold {
    // a vertical band under the top, so the ledge edge is not a knife edge (#1410)
    let band = cfg.pick(0.6, 1.0);
    let zt = z_top - band;
    let ring = ext(room, zt - width, z_top);
    let core = hull(&[
        ext(&room.offset(0.05, JoinType::Round, 2.0, 0), zt - width - 0.02, zt - width),
        ext(&room.offset(-width, JoinType::Round, 2.0, 0), zt - 0.01, zt + 0.01),
    ]);
    let core = &core + &ext(&room.offset(-width, JoinType::Round, 2.0, 0), zt - 0.01, z_top + 0.01);
    &ring - &core
}

/// Palm-log lintel half sunk in the wall over an opening (face-local), z = log axis.
pub fn palm_lintel(u: f64, z: f64, w: f64) -> Manifold {
    cyl_x(-0.5, z, 1.5, u - w / 2.0 - 3.0, u + w / 2.0 + 3.0, 12)
}

/// Rolled reed door mat hung under the lintel (face-local), with two cord ties.
pub fn mat_roll(u_: f64, z: f64, w: f64) -> Manifold {
    let r = 1.3;
    let mut parts = vec![cyl_x(-r + 0.2, z, r, u_ - w / 2.0 - 0.6, u_ + w / 2.0 + 0.6, 16)];
    for s in [-1.0, 1.0] {
        let x = u_ + s * w * 0.3;
        parts.push(cyl_x(-r + 0.2, z, r + 0.3, x - 0.5, x + 0.5, 16));
        parts.push(bx(x - 0.5, x + 0.5, -0.4, 0.3, z, z + 2.6));
    }
    union(&parts)
}

/// Rectangular doorway: returns (cut, dressing) - palm-log lintel, hanging mat roll, sill.
pub fn adobe_door(cfg: &Cfg, u_: f64, w: f64, h: f64, z0: f64) -> [Manifold; 2] {
    let o = Opening { kind: "door", u: u_, z0: z0, w: w, h: h, ..Opening::default() };
    let top = z0 + h;
    let dress = union(&[
        palm_lintel(u_, top + 4.1, w),
        mat_roll(u_, top + 1.4, w),
        bx(u_ - w / 2.0 - 1.0, u_ + w / 2.0 + 1.0, -1.6, 1.0, PZ - 0.1, z0),
    ]);
    [opening_cut(cfg, &o, T), dress]
}

pub fn pointed_window(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64) -> [Manifold; 2] {
    let o = Opening { kind: "pointed", u: u, z0: z0, w: w, h: h, ..Opening::default() };
    [opening_cut(cfg, &o, T), opening_dress(cfg, &o, "adobe", T)]
}

/// Palm-trunk beam end standing out of the wall (face-local), cut square with a check in it.
pub fn viga(cfg: &Cfg, u: f64, z: f64, rng: &mut Rng, out: f64) -> Manifold {
    let r = rng.uniform(1.15, 1.4);
    let mut m = cyl_y(u, z, r, -out, 1.0, 10);
    if !cfg.fdm {
        m = &m - &bx(u - 0.15, u + 0.15, -out - 0.1, -out + 0.4, z - r * 0.7, z + r);
    }
    m
}

/// Patch where the render has fallen away: an elliptical recess `depth` deep, with the mud
/// bricks behind it 0.15 mm below the render face and 0.35 mm joints 0.65 mm deep. Returns (cut, bricks).
pub fn brick_patch(cfg: &Cfg, u_: f64, zc: f64, a: f64, b: f64, rng: &mut Rng, depth: f64) -> [Manifold; 2] {
    let ell = cylinder(depth + 1.0, 1.0, 1.0, cfg.seg(40)).rotate(-90.0, 0.0, 0.0).scale(a, 1.0, b);
    let ell = ell.translate(u_, -1.0, zc);
    let (course, g) = (2.1, 0.35);
    let mut out: Vec<Manifold> = Vec::new();
    for (k, z) in arange(zc - b - rng.uniform(0.0, course), zc + b, course).into_iter().enumerate() {
        let mut x = u_ - a - modulo(k as f64, 2.0) * 2.2;
        while x < u_ + a {
            out.push(bx(x + g / 2.0, x + 4.4 - g / 2.0, 0.15, depth + 0.3, z + g / 2.0, z + course - g / 2.0));
            x += 4.4;
        }
    }
    [ell.clone(), &union(&out) ^ &ell]
}

/// n render patches on a face of straight length L centerd at face coordinate du, kept clear of
/// (u0, u1) spans in avoid (given relative to that center).
pub fn patches(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    n: f64,
    avoid: &[[f64; 2]],
    du: f64,
) -> Vec<(&'static str, Manifold)> {
    let mut out: Vec<(&'static str, Manifold)> = Vec::new();
    let mut tries = 0.0;
    while (out.len() as f64) < 2.0 * n && tries < 60.0 {
        tries += 1.0;
        let (a, b) = (rng.uniform(3.0, 5.5).min(l / 2.0 - 1.5), rng.uniform(2.2, 4.0).min((z1 - z0) / 2.0 - 0.5));
        if a < 2.0 || b < 1.5 {
            break;
        }
        let u = rng.uniform(-l / 2.0 + a + 1.0, l / 2.0 - a - 1.0);
        let zc = rng.uniform(z0 + b, z1 - b);
        if avoid.iter().copied().any(|[s0, s1]| u + a > s0 && u - a < s1) {
            continue;
        }
        let [c, bk] = brick_patch(cfg, u, zc, a, b, rng, 0.8);
        out.extend([("cut", c), ("add", bk)]);
    }
    out.iter().map(|&(k, ref m)| (k, m.translate(du, 0.0, 0.0))).collect::<Vec<_>>()
}

/// Face-local (x along the face, y into the wall from its outer surface at y = 0, z up) to world,
/// for a wall whose outer surface faces `side` ('-y', '+y', '-x', '+x') and lies at coordinate c.
/// World position along the face: x = u ('-y'), x = -u ('+y'), y = -u ('-x'), y = u ('+x').
pub fn kit_place(m: &Manifold, side: &str, c: f64) -> Manifold {
    if side == "-y" {
        return m.translate(0.0, c, 0.0);
    }
    if side == "+y" {
        return m.rotate(0.0, 0.0, 180.0).translate(0.0, c, 0.0);
    }
    if side == "-x" {
        return m.rotate(0.0, 0.0, -90.0).translate(c, 0.0, 0.0);
    }
    if side == "+x" {
        return m.rotate(0.0, 0.0, 90.0).translate(c, 0.0, 0.0);
    }
    panic!("{side}");
}

/// Apply face-local items to a wall face. items: list of ('cut'|'add', Manifold). Returns (cuts, adds).
pub fn face_dress(side: &str, c: f64, items: &[(&'static str, Manifold)]) -> [Vec<Manifold>; 2] {
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for &(kind, ref m) in items {
        if kind == "cut" {
            cuts.push(kit_place(m, side, c));
        } else {
            adds.push(kit_place(m, side, c));
        }
    }
    [cuts, adds]
}

/// Roof drain spout: a palm-log half pipe out of the parapet foot (face-local).
pub fn canale(u: f64, z: f64) -> Manifold {
    let pipe = cyl_y(u, z, 1.5, -2.8, 1.2, 12);
    &(&pipe - &cyl_y(u, z + 0.9, 0.9, -4.0, 2.0, 12)) - &bx(u - 2.0, u + 2.0, -4.0, 2.0, z + 0.9, z + 3.0)
}

/// Floor rug: a low mat with a grooved border and a central lozenge.
pub fn rug(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let th = cfg.pick(0.6, 1.0);
    let m = bx(x0, x1, y0, y1, z - 0.1, z + th);
    let g = 0.35;
    let m = &m
        - &(&bx(x0 + 1.0, x1 - 1.0, y0 + 1.0, y1 - 1.0, z + th - 0.3, z + th + 1.0)
            - &bx(x0 + 1.0 + g, x1 - 1.0 - g, y0 + 1.0 + g, y1 - 1.0 - g, z, z + th + 2.0));
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let lz = cylinder(0.3, 1.0, 1.0, 4).scale((x1 - x0).min(y1 - y0) * 0.25, (x1 - x0).min(y1 - y0) * 0.25, 1.0);
    &m - &lz.translate(cx, cy, z + th - 0.3)
}

pub fn cushion(cfg: &Cfg, x: f64, y: f64, z: f64, sx: f64, sy: f64, h: f64, rot: f64) -> Manifold {
    let c = hull(&{
        let mut list = Vec::new();
        for dx in [-sx / 2.0 + h / 2.0, sx / 2.0 - h / 2.0] {
            for dy in [-sy / 2.0 + h / 2.0, sy / 2.0 - h / 2.0] {
                list.push(sphere(1.0, cfg.seg(16)).scale(h / 2.0, h / 2.0, h / 2.0).translate(dx, dy, h / 2.0));
            }
        }
        list
    });
    c.rotate(0.0, 0.0, rot).translate(x, y, z - 0.15)
}

/// Ring of hearth stones round an ash bed with a cooking pot.
pub fn hearth(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let mut parts = vec![cyl(x, y, z - 0.1, r - 0.4, 0.5, 24)];
    let n = 9;
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64;
        let s = sphere(1.0, 12).scale(1.1, 0.9, 0.8);
        parts.push(s.rotate(0.0, 0.0, a.to_degrees()).translate(x + r * a.cos(), y + r * a.sin(), z + 0.3));
    }
    parts.push(jar(cfg, x, y, z + 0.2, 1.6, 3.0, false));
    union(&parts)
}

/// Hand quern: lower and upper millstone with a peg handle.
pub fn quern(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    union(&[
        cyl(x, y, z - 0.1, 2.4, 1.3, 24),
        cyl(x, y, z + 1.2, 2.2, 1.2, 24),
        rod(v(x + 1.3, y, z + 2.3), v(x + 1.3, y, z + 4.0), cfg.r_haft(0.5), 10),
    ])
}

/// Roof hatch: a raised palm-wood frame round a plank lid (the grip for lifting the deck).
pub fn deck_hatch(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d_: f64) -> Manifold {
    let (fw, fh) = (1.4, 2.2);
    let frame = &bx(x - w / 2.0 - fw, x + w / 2.0 + fw, y - d_ / 2.0 - fw, y + d_ / 2.0 + fw, z - 0.1, z + fh)
        - &bx(x - w / 2.0, x + w / 2.0, y - d_ / 2.0, y + d_ / 2.0, z, z + fh + 1.0);
    let lid = bx(x - w / 2.0 + 0.1, x + w / 2.0 - 0.1, y - d_ / 2.0 + 0.1, y + d_ / 2.0 - 0.1, z - 0.1, z + 0.9);
    let lid = diff(
        &lid,
        &arange(x - w / 2.0 + 2.2, x + w / 2.0 - 1.0, 2.2)
            .into_iter()
            .map(|xx| bx(xx - 0.17, xx + 0.17, y - d_ / 2.0, y + d_ / 2.0, z + 0.6, z + 1.0))
            .collect::<Vec<_>>(),
    );
    let ring = rod(v(x - 1.2, y, z + 0.9), v(x + 1.2, y, z + 0.9), cfg.r_haft(0.5), 10);
    union(&[frame, lid, ring])
}

/// Palm-leaf mat with dates spread to dry.
pub fn dates_mat(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, w: f64, d_: f64) -> Manifold {
    let th = cfg.pick(0.6, 1.0);
    let m = bx(x - w / 2.0, x + w / 2.0, y - d_ / 2.0, y + d_ / 2.0, z - 0.1, z + th);
    let [gw, gp] = cfg.choose([0.15, 1.2], [0.3, 2.2]);
    let m = diff(
        &m,
        &arange(y - d_ / 2.0 + gp, y + d_ / 2.0 - 0.5, gp)
            .into_iter()
            .map(|yy| bx(x - w / 2.0 - 1.0, x + w / 2.0 + 1.0, yy - gw, yy + gw, z + th - 0.25, z + th + 1.0))
            .collect::<Vec<_>>(),
    );
    let mut fr: Vec<Manifold> = Vec::new();
    for _ in 0..(w * d_ / 3.0) as i64 {
        fr.push(
            sphere(1.0, 10)
                .scale(cfg.pick(0.75, 0.95), cfg.pick(0.5, 0.7), cfg.pick(0.45, 0.6))
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(
                    x + rng.uniform(-w / 2.0 + 1.0, w / 2.0 - 1.0),
                    y + rng.uniform(-d_ / 2.0 + 1.0, d_ / 2.0 - 1.0),
                    z + th + 0.1,
                ),
        );
    }
    union(&[vec![m], fr].concat())
}

/// Removable roof deck: the region shrunk by the fit clearance, DECK thick, its top at z_top.
pub fn deck(region: &CrossSection, z_top: f64, extras: &[Manifold]) -> Manifold {
    let m = ext(&region.offset(-CLEAR, JoinType::Round, 2.0, 0), z_top - DECK, z_top);
    union(&[vec![m], extras.to_vec()].concat())
}

/// Square sand plate of half-size `half` with wind ripples across X over the whole plate (homes).
pub fn sand_base(cfg: &Cfg, half: f64, rng: &mut Rng, pitch: f64) -> Manifold {
    let lim = half - 1.6;
    sand_plate(cfg, -half, half, -half, half, rng, &[], &[[-lim, lim, -lim, lim]], pitch)
}

/// Scattered flattened pebbles over (x0, x1, y0, y1, z) zones.
pub fn pebbles(cfg: &Cfg, zones: &[[f64; 5]], rng: &mut Rng, n: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let tot = zones.iter().copied().map(|z| (z[1] - z[0]) * (z[3] - z[2])).sum::<f64>();
    for [x0, x1, y0, y1, zg] in zones.iter().copied() {
        for _ in 0..(n * (x1 - x0) * (y1 - y0) / tot) as i64 {
            let r = rng.uniform(cfg.pick(0.55, 0.8), cfg.pick(1.0, 1.3));
            let st = sphere(1.0, 10).scale(r * rng.uniform(0.8, 1.3), r, r * rng.uniform(0.45, 0.6));
            out.push(st.rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(rng.uniform(x0, x1), rng.uniform(y0, y1), zg - 0.15));
        }
    }
    union(&out)
}

pub fn pointed_arch(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64) -> [Manifold; 2] {
    let o = Opening { kind: "pointed_door", u: u, z0: z0, w: w, h: h, ..Opening::default() };
    [opening_cut(cfg, &o, T), opening_dress(cfg, &o, "adobe", T)]
}

/// Face coordinate u for a world position along a face (inverse of place()).
pub fn fu(side: &str, world: f64) -> f64 {
    match side {
        "-y" => world,
        "+y" => -world,
        "-x" => -world,
        "+x" => world,
        _ => unreachable!(),
    }
}

/// Wooden lattice screen (diagonal grid) in a rectangular window. With oriel=True it stands in a
/// projecting box 2.6 mm proud of the wall on a 45-degree corbel. Returns (cut, dressing).
pub fn lattice_window(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, oriel: bool) -> [Manifold; 2] {
    let cut = bx(u_ - w / 2.0, u_ + w / 2.0, -3.0, T + 3.0, z0, z0 + h);
    let (bw, pitch) = (cfg.fdm_min(0.7, 1.1), cfg.pick(2.4, 3.2));
    let yf = if oriel { -2.6 } else { 0.6 };
    let dep = cfg.pick(0.9, 1.3);
    let mut bars: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for c in arange(-w - h, w + h, pitch) {
            bars.push(bx(-0.5 * bw, 0.5 * bw, yf, yf + dep, -2.0 * (w + h), 2.0 * (w + h)).rotate(0.0, s * 45.0, 0.0).translate(
                u_ + c,
                0.0,
                z0 + h / 2.0,
            ));
        }
    }
    let grid = &union(&bars) ^ &bx(u_ - w / 2.0, u_ + w / 2.0, yf - 1.0, yf + dep + 1.0, z0, z0 + h);
    let mut parts = vec![grid];
    let fw = 1.2;
    if oriel {
        let y0 = yf - 0.3;
        let frame = &bx(u_ - w / 2.0 - fw, u_ + w / 2.0 + fw, y0, 0.5, z0 - fw, z0 + h + fw)
            - &bx(u_ - w / 2.0, u_ + w / 2.0, y0 - 1.0, 1.0, z0, z0 + h);
        let floor = bx(u_ - w / 2.0 - fw, u_ + w / 2.0 + fw, y0, 0.5, z0 - fw, z0);
        let corbel = hull(&[
            bx(u_ - w / 2.0 - fw, u_ + w / 2.0 + fw, y0, 0.5, z0 - fw - 0.01, z0 - fw),
            bx(u_ - w / 2.0 - fw, u_ + w / 2.0 + fw, -0.01, 0.5, z0 - fw - (0.5 - y0), z0 - fw),
        ]);
        let cap = hull(&[
            bx(u_ - w / 2.0 - fw - 0.6, u_ + w / 2.0 + fw + 0.6, y0 - 0.6, 0.5, z0 + h + fw, z0 + h + fw + 0.8),
            bx(u_ - w / 2.0 - fw, u_ + w / 2.0 + fw, y0 + 0.4, 0.5, z0 + h + fw + 1.8, z0 + h + fw + 1.81),
        ]);
        parts.extend([frame, floor, corbel, cap]);
    } else {
        parts.push(
            &bx(u_ - w / 2.0 - fw, u_ + w / 2.0 + fw, -0.6, 0.4, z0 - fw, z0 + h + fw)
                - &bx(u_ - w / 2.0, u_ + w / 2.0, -1.0, 1.0, z0, z0 + h),
        );
    }
    [cut, union(&parts)]
}

pub fn viga_row(
    cfg: &Cfg,
    u0: f64,
    u1: f64,
    z: f64,
    rng: &mut Rng,
    pitch: f64,
    skip: &[[f64; 2]],
) -> Vec<(&'static str, Manifold)> {
    arange(u0, u1 + 0.01, pitch)
        .into_iter()
        .filter(|&u| !skip.iter().copied().any(|[a, b]| a < u && u < b))
        .map(|u| ("add", viga(cfg, u, z, rng, 2.6)))
        .collect::<Vec<_>>()
}

/// spec: list of (side, c, items). Returns (cuts, adds) in world coordinates.
pub fn dress_faces(spec: &[(&'static str, f64, Vec<(&'static str, Manifold)>)]) -> [Vec<Manifold>; 2] {
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for &(side, c, ref items) in spec {
        let [c_, a] = face_dress(side, c, items);
        cuts.extend(c_);
        adds.extend(a);
    }
    [cuts, adds]
}

/// Date palm: a slightly leaning trunk of stacked leaf-base rings, a crown of arching fronds
/// (flat midrib ribbons with paired leaflets) and two hanging clusters of dates. lip: how far each trunk ring
/// steps out over the next.
pub fn date_palm(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, rng: &mut Rng, n: i64, l: f64, lip: f64) -> Manifold {
    let seg = cfg.seg(20);
    let lean = v(rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), 0.0) * 0.06;
    let mut parts: Vec<Manifold> = Vec::new();
    let mut zc = z;
    while zc < z + h {
        let f = (zc - z) / h;
        let (cx, cy) = (x + lean[0] * (zc - z), y + lean[1] * (zc - z));
        let r0 = 2.2 - 0.5 * f;
        parts.push(cone(cx, cy, zc, r0, r0 - lip, 1.5, seg));
        zc += 1.3;
    }
    let top = v(x + lean[0] * h, y + lean[1] * h, z + h);
    parts.push(at(&sphere(2.2, seg).scale(1.0, 1.0, 0.9), top));
    let th = cfg.pick(1.0, 1.4);
    let e = sphere(1.0, 10);
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.2, 0.2);
        let rise = rng.uniform(2.5, 4.5);
        let (ca, sa) = (a.cos(), a.sin());
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            let rr = l * t;
            pts.push(top + v(ca * rr, sa * rr, rise * (PI * t * 0.7).sin() - 7.0 * t * t));
        }
        for (j, (p, q)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let (w0, w1) =
                ((1.2 - 0.15 * j as f64).max(cfg.pick(0.45, 0.6)), (1.2 - 0.15 * (j as f64 + 1.0)).max(cfg.pick(0.45, 0.6)));
            parts.push(hull(&[at(&e.scale(w0, w0, th / 2.0), p), at(&e.scale(w1, w1, th / 2.0), q)]));
            // paired leaflets angled forward and down
            if j >= 1 {
                let m = (p + q) / 2.0;
                for s in [-1.0, 1.0] {
                    let tip = m + v(ca * 1.2 - s * sa * 2.8, sa * 1.2 + s * ca * 2.8, -1.4);
                    let [lw0, lw1] = cfg.choose([0.7, 0.45], [0.85, 0.65]);
                    parts.push(hull(&[at(&e.scale(lw0, lw0, th / 2.0), m), at(&e.scale(lw1, lw1, th / 2.0), tip)]));
                }
            }
        }
    }
    for i in 0..2 {
        let a = 2.0 * PI * (i as f64 + 0.25) / 2.0;
        let c = top + v(a.cos() * 2.2, a.sin() * 2.2, -2.8);
        let mut cl = vec![rod(top - v(0.0, 0.0, 0.8), c, cfg.r_haft(0.5), 10)];
        for _ in 0..7 {
            cl.push(at(&sphere(0.75, 10), c + v(rng.uniform(-0.9, 0.9), rng.uniform(-0.9, 0.9), 1.3 * rng.uniform(-0.9, 0.9))));
        }
        parts.push(&hull(&cl[1..]) + &cl[0]);
    }
    union(&parts)
}

/// Round low brass-tray table on a turned stand.
pub fn low_table(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    union(&[
        cone(x, y, z - 0.5, r * 0.45, r * 0.3, h - 0.4, 20),
        cyl(x, y, z + h - 0.9, r, 0.9, cfg.seg(32)),
        &cyl(x, y, z + h - 0.1, r - 0.2, 0.4, cfg.seg(32)) - &cyl(x, y, z + h, r - 0.8, 1.0, cfg.seg(32)),
    ])
}

/// Small palm in a clay pot (fronds are short flat blades).
pub fn potted_palm(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let pot = &jar(cfg, x, y, z, 2.0, 4.2, false) + &cyl(x, y, z + 3.0, 1.3, 0.8, 20);
    let mut blades: Vec<Manifold> = Vec::new();
    let th = cfg.pick(0.9, 1.3);
    for k in 0..6 {
        let a = (60.0 * k as f64 + rng.uniform(-10.0, 10.0)).to_radians();
        let p0 = v(x, y, z + 3.6);
        let p1 = p0 + v(a.cos() * 2.6, a.sin() * 2.6, 3.0);
        let p2 = p1 + v(a.cos() * 2.4, a.sin() * 2.4, -0.6);
        let e = sphere(1.0, 10);
        for (q0, q1, w0, w1) in [(p0, p1, 0.6, 1.0), (p1, p2, 1.0, 0.5)] {
            blades.push(hull(&[at(&e.scale(w0, w0, th / 2.0), q0), at(&e.scale(w1, w1, th / 2.0), q1)]));
        }
    }
    union(&[vec![pot], blades].concat())
}

pub fn corners(z: f64, a: f64, b: f64) -> Vec<[f64; 5]> {
    let mut list = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            list.push([
                if sx > 0.0 { sx * a } else { -b },
                if sx > 0.0 { sx * b } else { -a },
                if sy > 0.0 { sy * a } else { -b },
                if sy > 0.0 { sy * b } else { -a },
                z,
            ]);
        }
    }
    list
}

/// Round counterpart of lip(): a vertical-sided locating ring on a round wall top, its inner face
/// flush with the inner wall radius ri. grow > 0 gives the matching groove for the lid underside
/// (clearance grow all round, 45-degree peaked roof), so the lid prints flat without supports.
pub fn ring_lip(cfg: &Cfg, ri: f64, z: f64, grow: f64, seg: Option<f64>) -> Manifold {
    let [lw, lh] = lip_dims(cfg);
    let sg = seg.unwrap_or(cfg.seg(96) as f64);
    if grow <= 0.0 {
        return &cyl(0.0, 0.0, z - 0.3, ri + lw, lh + 0.3, sg as usize) - &cyl(0.0, 0.0, z - 1.0, ri, lh + 2.0, sg as usize);
    }
    let (a, b) = (ri - grow, ri + lw + grow);
    let za = z + lh + grow;
    let prof = vec![[a, z - 1.0], [b, z - 1.0], [b, za], [(a + b) / 2.0, za + (b - a) / 2.0], [a, za]];
    revolve(&section(&prof), sg as usize)
}

/// Brick course grooves round a drum of radius r with staggered head joints.
pub fn course_grooves(cfg: &Cfg, r: f64, z0: f64, z1: f64, rng: &mut Rng, pitch: f64) -> Vec<Manifold> {
    let gw = cfg.pick(0.6, 1.0);
    let d = cfg.pick(0.3, 0.4);
    let sg = cfg.seg(128);
    let mut cuts: Vec<Manifold> = Vec::new();
    for (k, z) in arange(z0 + pitch, z1 - 1.0, pitch).into_iter().enumerate() {
        cuts.push(&cyl(0.0, 0.0, z, r + 1.0, gw, sg) - &cyl(0.0, 0.0, z - 1.0, r - d, gw + 2.0, sg));
        // FDM: course lines only (head joints leave sub-1 mm corners)
        let n = if cfg.fdm { 0 } else { 26 };
        let off = rng.uniform(0.0, 360.0 / n.max(1) as f64);
        for j in 0..n {
            if rng.unit() < 0.25 {
                continue;
            }
            let a = off + 360.0 * (j as f64 + 0.5 * modulo(k as f64, 2.0)) / n as f64;
            cuts.push(bx(r - d, r + 1.0, -gw / 2.0, gw / 2.0, z - pitch + gw, z).rotate(0.0, 0.0, a));
        }
    }
    cuts
}

/// _adobe shell and its wall-top lip, moved to (cx, cy).
pub fn shell(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    hx: f64,
    hy: f64,
    r: f64,
    zt: f64,
    faces: &[(&str, Vec<(Option<Manifold>, Manifold)>)],
) -> Manifold {
    let s = adobe(cfg, hx, hy, r, zt, faces);
    let lip = rring_lip(cfg, hx - T, hy - T, r - T, zt, 1.2, 0.5, 0.0, 0.0);
    union(&[s, lip]).translate(cx, cy, 0.0)
}

pub fn works_clip(m: &Manifold, nx: f64, ny: f64) -> Manifold {
    let (fx, fy) = (nx * G / 2.0 - 0.05, ny * G / 2.0 - 0.05);
    m ^ &bx(-fx, fx, -fy, fy, -1.0, 200.0)
}
