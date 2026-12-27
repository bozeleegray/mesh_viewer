//! Desert Oasis Town (#272): Governor's Palace (`desert_palace`, #289).
//!
//! The governor's palace behind its garden, 4x3 squares (101.6 x 76.2 mm), two prints:
//!
//!     base - sand plate. At the back, the audience hall: a rounded mud-brick shell (38 x 26 mm, 36 mm,
//!            coursed) with a 12 x 31 mm pointed doorway in a raised plaster frame, pointed lattice
//!            windows in the side walls, palm-trunk beam ends under the roof line and the lid's locating
//!            lip on the wall top. Inside: a dais with two steps, the governor's high-backed seat with a
//!            cushion under a pointed canopy back, two braziers on the dais, rugs and floor cushions for
//!            petitioners. Either side of the hall a round tower with coursed walls, a balcony on a
//!            45-degree corbel with a turned-post railing, a pointed door onto it, a crenellated top and
//!            a small dome. In front, the arcaded garden: a pointed arcade along each side and across
//!            the front, its middle bay a tall gateway; an eight-pointed star fountain with rippled
//!            water, a pedestal bowl and a jet, four water channels running out from it along the axes,
//!            a date palm in each quarter bed with low shrubs, and a flagstone terrace before the hall.
//!     roof - the removable audience-hall roof: a flat walkable lid with parapet, rain spouts and the
//!            groove that seats on the wall-top lip, carrying the great dome on a drum with blind niches
//!            and a finial (hollowed from below by a 45-degree cavity).
//!
//! Detail pass (#52, Personal#614): a pishtaq frame round the hall doorway rising above the roof line,
//! with a recessed inscription band; battered tower bases; lattice screens in the balcony doors; wall
//! rugs and lamps in the hall.
//!
//! Detail pass 2 (#52): the side arcades become covered walks (a second arcade on the garden side under a flat roof coved at
//! 45 degrees); the gateway gains corner colonettes, an inscription band, spandrel rosettes and a merloned crest; the great
//! dome is ribbed; diamond tile bands on the towers and round the hall; three blind lattice arches in the hall's bare back
//! wall; a star-and-cross tiled hall floor; the channels end in round pools and coped ends; kerbed beds with flowering
//! bushes in place of plain balls; behind the towers a servants' yard with jars, a mat of drying dates and a resting camel.
//! The towers stay solid: their upper room would be 7 mm wide, too small for any figure's base.
//!
//! Frame: front = -Y, z up; everything inside 101.6 x 76.2 mm.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::capital::ripples;
use crate::kits::desert::{
    adobe, arcade_wall, basket, civic_vigas, cushion, date_palm, dates_mat, dome, dome_cavity, door, drum_dome, flagstones,
    pointed_lattice, potted_palm, roof_lid, rring_lip, rug, wall_lamp, wall_rug, PH,
};
use crate::kits::japan::ball;
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, cylinder, diff, hull, jar, minmax, prism_on, sphere, union, T};
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// towers
const TW: [[f64; 2]; 2] = [[-31.0, 6.0], [31.0, 6.0]];
const TR: f64 = 5.5;
const HX: f64 = 50.8;
const HY: f64 = 38.1;
const ZFL: f64 = 3.6;
const H_ZT: f64 = 38.0;
const H_HX: f64 = 19.0;
const H_HY: f64 = 13.0;
const H_R: f64 = 4.0;
/// audience hall center
const HC: [f64; 2] = [0.0, 19.0];
const TZ: f64 = 56.0;
/// garden wall top = roof of the walks
const ZG: f64 = 19.6;
/// garden
const GY0: f64 = -36.3;
/// garden
const GY1: f64 = 2.0;
/// garden-side arcade of the covered walks (|x|)
const CW0: f64 = 37.0;
/// garden-side arcade of the covered walks (|x|)
const CW1: f64 = 38.8;
/// (a, b, e) -> (a, -e, b): an XZ profile extruded along Y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
/// fountain center
const FC: [f64; 2] = [0.0, -16.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(289);
    let keep = TW.into_iter().map(|t| [t[0], t[1], TR + 2.0]).collect::<Vec<_>>();
    let plate = sand_plate(
        cfg,
        -HX,
        HX,
        -HY,
        HY,
        &mut rng,
        &keep,
        &[[-HX + 1.6, -22.0, 14.0, HY - 1.6], [22.0, HX - 1.6, 14.0, HY - 1.6]],
        2.4,
    );
    let base = union(
        &[
            vec![plate, hall(cfg)],
            TW.into_iter().map(|[x, y]| tower(cfg, x, y)).collect::<Vec<_>>(),
            vec![garden(cfg, &mut rng), yard(cfg, &mut rng)],
        ]
        .concat(),
    );
    Ok(Built { pieces: vec![("base", base), ("roof", hall_roof(cfg))], info: Vec::new() })
}

/// Face-local raised frame (pishtaq) round the hall's doorway, matching the gateway, with a carved
/// inscription band across its head: a recessed panel carrying a running line of raised strokes,
/// dots and loops (an invented script).
fn pishtaq(cfg: &Cfg, zf: f64) -> Manifold {
    // (the slab above the wall top stays >= 0.8 mm / 1.2 mm behind the panel)
    let pr = cfg.pick(1.6, 2.0);
    // the frame rises 3.5 mm above the wall top, as a pishtaq stands above its roof line; above the
    // wall top it stands 0.3 mm off the face so the roof lid still drops straight into place
    let z1 = H_ZT + 3.5;
    let outer = union(&[bx(-10.0, 10.0, -pr, 0.2, zf - 0.01, H_ZT), bx(-10.0, 10.0, -pr, -0.3, H_ZT - 0.01, z1)]);
    let frame = &outer - &bx(-8.0, 8.0, -pr - 1.0, 1.0, zf - 1.0, zf + 32.6);
    let (zb0, zb1) = (zf + cfg.pick(32.9, 34.0), z1 - cfg.pick(0.5, 1.0));
    let panel = bx(-9.2, 9.2, -pr - 1.0, -pr + cfg.pick(0.5, 0.5), zb0, zb1);
    let frame = &frame - &panel;
    let mut rng = Rng::new(458);
    let sw = cfg.pick(0.6, 1.0);
    let mut marks: Vec<Manifold> = Vec::new();
    let mut u_ = -8.6;
    // FDM: a plain recessed band
    while u_ < 8.2 && !cfg.fdm {
        let k = rng.integers(0, 3);
        let h = zb1 - zb0 - 0.4;
        // an upright stroke
        if k == 0 {
            marks.push(bx(u_, u_ + sw, -pr + 0.1, -pr + 0.6, zb0 + 0.2, zb0 + 0.2 + h));
            u_ += sw + 0.5;
        } else {
            // a low stroke with a dot above
            if k == 1 {
                marks.push(bx(u_, u_ + 1.6, -pr + 0.1, -pr + 0.6, zb0 + 0.2, zb0 + 0.2 + sw));
                if h > 2.0 * sw + 0.3 {
                    marks.push(bx(u_ + 0.5, u_ + 0.5 + sw, -pr + 0.1, -pr + 0.6, zb1 - 0.2 - sw, zb1 - 0.2));
                }
                u_ += 2.1;
            } else {
                // a loop: a little ring
                let r = (h / 2.0).min(0.9);
                let ring = &cylinder(0.5, r, r, cfg.seg(16)).rotate(90.0, 0.0, 0.0)
                    - &cylinder(0.6, (r - sw).max(0.05), (r - sw).max(0.05), cfg.seg(16))
                        .rotate(90.0, 0.0, 0.0)
                        .translate(0.0, 0.05, 0.0);
                marks.push(if r - sw > 0.1 {
                    ring.translate(u_ + r, -pr + 0.6, zb0 + 0.2 + r)
                } else {
                    bx(u_, u_ + sw, -pr + 0.1, -pr + 0.6, zb0 + 0.2, zb0 + 0.2 + h)
                });
                u_ += 2.0 * r + 0.6;
            }
        }
    }
    union(&[vec![frame], marks].concat())
}

/// Face-local raised diamond tile (half-diagonal a) standing pr proud, its flanks sloped so it needs no support.
fn diamond(u: f64, z: f64, a: f64, pr: f64) -> Manifold {
    let m = cylinder(pr + 0.4, a * 1.25, a * 0.8, 4).rotate(90.0, 0.0, 0.0);
    m.translate(u, 0.4, z)
}

/// Face-local row of diamond tiles between two fillets.
fn tile_row(cfg: &Cfg, u0: f64, u1: f64, z: f64, a: f64) -> Manifold {
    let pr = cfg.pick(0.6, 0.8);
    let n = ((u1 - u0) / (2.7 * a)).floor() as i64 as usize;
    let us = linspace(u0 + 1.4 * a, u1 - 1.4 * a, n).collect::<Vec<_>>();
    union(&us.iter().copied().map(|u_| diamond(u_, z, a, pr)).collect::<Vec<_>>())
}

/// Face-local blind pointed niche, 1 mm deep, with a lattice in relief on its back, a frame and a sloped sill.
fn blind_arch(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64) -> (Option<Manifold>, Manifold) {
    let dp = 1.0;
    let (bw, sp) = (cfg.pick(0.7, 1.1), cfg.pick(2.4, 3.4));
    let bars = {
        let mut list = Vec::new();
        for k in arange(-h, h + 0.1, sp) {
            for a in [45.0, -45.0] {
                list.push(bx(-h, h, dp - cfg.pick(0.6, 0.7), dp + 0.2, -bw / 2.0, bw / 2.0).rotate(0.0, a, 0.0).translate(
                    u_ + k,
                    0.0,
                    z0 + h / 2.0,
                ));
            }
        }
        list
    };
    let frame = &pointed_shape(cfg, u_, z0, w, h, -cfg.pick(0.7, 1.1), 0.2, 1.2, None)
        - &pointed_shape(cfg, u_, z0 - 1.0, w, h + 1.0, -2.0, 1.0, 0.0, None);
    let sill = hull(&[
        bx(u_ - w / 2.0 - 1.6, u_ + w / 2.0 + 1.6, -1.3, 0.2, z0 - 1.2, z0),
        bx(u_ - w / 2.0 - 1.6, u_ + w / 2.0 + 1.6, 0.0, 0.2, z0 - 2.6, z0 - 2.5),
    ]);
    (
        Some(pointed_shape(cfg, u_, z0, w, h, -1.0, dp, 0.0, None)),
        union(&[&union(&bars) ^ &pointed_shape(cfg, u_, z0, w, h, -0.5, dp + 0.2, 0.1, None), frame, sill]),
    )
}

fn hall(cfg: &Cfg) -> Manifold {
    let zf = ZFL;
    let zb = H_ZT - 4.0;
    let mut front =
        vec![door(cfg, 0.0, zf, 12.0, 31.0, 1.4), (None, civic_vigas(cfg, &[-14.8, 15.2], zb)), (None, pishtaq(cfg, zf))];
    let mut side =
        vec![pointed_lattice(cfg, 0.0, zf + 12.0, 6.0, 12.0, T), (None, civic_vigas(cfg, &[-8.8, -2.8, 3.2, 9.2], zb))];
    let mut back = vec![(None, civic_vigas(cfg, &[-14.8, -8.8, -2.8, 3.2, 9.2, 15.2], zb))];
    // bands of diamond tiles above the beam ends, and three blind lattice arches in the bare back wall
    let zd = H_ZT - 1.55;
    for [a, b] in [[-15.0, -10.6], [10.6, 15.0]] {
        front.push((None, tile_row(cfg, a, b, zd, 0.95)));
    }
    side.push((None, tile_row(cfg, -9.0, 9.0, zd, 0.95)));
    back.push((None, tile_row(cfg, -15.0, 15.0, zd, 0.95)));
    for [u_, h] in [[-9.8, 17.0], [0.0, 20.0], [9.8, 17.0]] {
        back.push(blind_arch(cfg, u_, zf + 6.0, 6.0, h));
    }
    let mut shell =
        adobe(cfg, H_HX, H_HY, H_R, H_ZT, &vec![("front", front), ("left", side.clone()), ("right", side), ("back", back)]);
    let lip = rring_lip(cfg, H_HX - T, H_HY - T, H_R - T, H_ZT, 1.2, 0.5, 0.0, 0.0);
    let yi1 = H_HY - T;
    // floor of eight-pointed star tiles: the outlines of two squares, one turned by 45 degrees, on a 7 mm grid
    if !cfg.fdm {
        let (g, q) = (0.17, 2.55);
        let sq = &bx(-q - g, q + g, -q - g, q + g, zf - 0.3, zf + 1.0) - &bx(-q + g, q - g, -q + g, q - g, zf - 1.0, zf + 2.0);
        let star8 = union(&[sq.clone(), sq.rotate(0.0, 0.0, 45.0)]);
        let stars = {
            let mut list = Vec::new();
            for x in arange(-14.4, 14.5, 7.2) {
                for y in [-7.0, 0.2, 7.4] {
                    list.push(star8.translate(x, y, 0.0));
                }
            }
            list
        };
        shell = diff(
            &shell,
            &[&union(&stars) ^ &bx(-H_HX + T + 0.6, H_HX - T - 0.6, -H_HY + T + 0.6, yi1 - 0.6, zf - 1.0, zf + 3.0)],
        );
    }
    let mut parts = vec![shell, lip];
    // dais with two steps across the back
    parts.push(bx(-10.0, 10.0, yi1 - 8.0, yi1 + 0.01, zf - 0.01, zf + 2.4));
    parts.push(bx(-7.0, 7.0, yi1 - 9.6, yi1 - 7.99, zf - 0.01, zf + 1.2));
    let zd = zf + 2.4;
    // the seat: block seat, a high back with a pointed top, a cushion and arm blocks
    let seat = bx(-2.6, 2.6, yi1 - 5.0, yi1 - 1.4, zd - 0.01, zd + 3.6);
    let backrest = pointed_shape(cfg, 0.0, zd + 3.5, 6.4, 13.0, -1.4, 0.0, 0.0, None).rotate(0.0, 0.0, 180.0).translate(
        0.0,
        yi1 - 0.01,
        0.0,
    );
    let backrest = union(&[backrest, bx(-3.2, 3.2, yi1 - 1.4, yi1 + 0.01, zd - 0.01, zd + 3.6)]);
    let arms = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(s * 2.6 - 0.6, s * 2.6 + 0.6, yi1 - 5.0, yi1 - 1.4, zd + 3.59, zd + 5.4))
        .collect::<Vec<_>>();
    let cush = sphere(1.0, cfg.seg(16)).scale(2.2, 1.7, 0.6).translate(0.0, yi1 - 3.2, zd + 3.8);
    parts.extend([seat, backrest, cush]);
    parts.extend(arms);
    // braziers: a bowl on a short stem at each front corner of the dais, with coals
    for s in [-1.0, 1.0] {
        let (x, y) = (s * 8.0, yi1 - 6.4);
        parts.push(cyl(x, y, zd - 0.01, 0.8, 3.2, cfg.seg(16)));
        parts.push(cone(x, y, zd + 3.0, 1.0, 2.0, 1.6, cfg.seg(24)));
        parts.push(sphere(1.6, cfg.seg(16)).scale(1.0, 1.0, 0.5).translate(x, y, zd + 4.6));
    }
    // wall rugs flanking the seat and either side of the door, and wall lamps on the back wall
    let yo = -H_HY + T;
    // (FDM: the kit rug's 0.4 mm border reads as a thin wall)
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            parts.push(wall_rug(cfg, s * 8.6, yi1, zf + 9.0, 5.0, 8.0, -1.0));
        }
        for s in [-1.0, 1.0] {
            parts.push(wall_rug(cfg, s * 12.6, yo, zf + 8.0, 4.6, 7.4, 1.0));
        }
    }
    for s in [-1.0, 1.0] {
        parts.push(wall_lamp(cfg, s * 13.6, yi1, zf + 15.0, -1.0, 3.4));
    }
    // rugs and floor cushions for petitioners
    parts.push(rug(cfg, -5.0, 5.0, -H_HY + T + 2.0, yi1 - 10.5, zf));
    for s in [-1.0, 1.0] {
        parts.push(rug(cfg, s * 10.5 - 3.5, s * 10.5 + 3.5, -6.0, 4.0, zf));
        for y in [-3.0, 1.5] {
            parts.push(cushion(cfg, s * 10.5, y, zf + 0.3, 4.0, 3.0, 1.6, 0.0));
        }
    }
    union(&parts).translate(HC[0], HC[1], 0.0)
}

fn tower(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let sg = cfg.seg(64);
    // a battered lower story: the wall leans in from TR + 1.1 at the ground to TR at the first string course
    let zbat = PH + 8.0;
    let rs = |z: f64| TR + 1.1 * (1.0 - z / zbat).max(0.0);
    let body = &cone(x, y, 0.0, TR + 1.1, TR, zbat, sg) + &cyl(x, y, zbat - 0.01, TR, TZ - zbat, sg);
    let gw = cfg.pick(0.4, 0.6);
    let gd = cfg.pick(0.3, 0.45);
    // FDM: no courses on the batter (the sloped lip went thin)
    let cuts = arange(PH + 3.2, TZ - 2.0, 3.2)
        .into_iter()
        .filter(|&z| z >= zbat || !cfg.fdm)
        .map(|z| &cyl(x, y, z, rs(z) + 1.0, gw, sg) - &cyl(x, y, z - 1.0, rs(z + gw) - gd, gw + 2.0, sg))
        .collect::<Vec<_>>();
    let body = diff(&body, &cuts);
    // arrow-slit windows on the three non-garden sides, two stories
    let sw = cfg.pick(0.8, 1.2);
    let slits = {
        let mut list = Vec::new();
        for a in [90.0, 180.0, 270.0] {
            for z0 in [PH + 12.0, PH + 24.0] {
                list.push(bx(-sw / 2.0, sw / 2.0, -TR - 1.0, -TR + 1.4, z0, z0 + 5.0).rotate(0.0, 0.0, a).translate(x, y, 0.0));
            }
        }
        list
    };
    let body = diff(&body, &slits);
    // string courses: projecting bands above and below the balcony story
    let body = union(
        &[vec![body], [PH + 8.0, PH + 31.0].into_iter().map(|z| cyl(x, y, z, TR + 0.5, 0.9, sg)).collect::<Vec<_>>()].concat(),
    );
    // diamond tile bands below the corbel and under the parapet
    let pr = cfg.pick(0.6, 0.8);
    let body = union(
        &[
            vec![body],
            {
                let mut list = Vec::new();
                for z in [PH + 33.6, TZ - 2.6] {
                    for k in 0..10 {
                        list.push(
                            diamond(0.0, z, 1.25, pr)
                                .translate(0.0, -TR, 0.0)
                                .rotate(0.0, 0.0, 360.0 * k as f64 / 10.0)
                                .translate(x, y, 0.0),
                        );
                    }
                }
                list
            },
            vec![cyl(x, y, TZ - 5.3, TR + 0.5, 0.9, sg)],
        ]
        .concat(),
    );
    // balcony on the garden side at z 40: a 45-degree corbel, a slab and a turned-post railing
    let zb = PH + 38.0;
    let rb = TR + 2.8;
    // garden (-y) half
    let sector = bx(x - rb - 1.0, x + rb + 1.0, y - rb - 1.0, y + 0.01, zb - 4.0, zb + 8.0);
    let corbel = &cone(x, y, zb - 2.8, TR, rb, 2.8, sg) ^ &sector;
    let slab = &cyl(x, y, zb - 0.01, rb, 1.0, sg) ^ &sector;
    let rail_h = 4.2;
    let pr = cfg.pick(0.5, 0.6);
    let mut posts: Vec<Manifold> = Vec::new();
    for k in 0..9 {
        let a = PI + PI * k as f64 / 8.0;
        let (px, py) = (x + (rb - 0.7) * a.cos(), y + (rb - 0.7) * a.sin());
        posts.push(cyl(px, py, zb + 0.99, pr, rail_h - 0.98, cfg.seg(12)));
        posts.push(sphere(pr + 0.25, cfg.seg(12)).translate(px, py, zb + 2.4));
    }
    let rail =
        &(&cyl(x, y, zb + rail_h, rb - 0.1, cfg.pick(0.8, 1.1), sg) - &cyl(x, y, zb + rail_h - 1.0, rb - 1.3, 3.0, sg)) ^ &sector;
    // the balcony door, closed by a lattice screen
    let (dcut, dadd) = pointed_lattice(cfg, 0.0, zb + 1.0, 3.4, 9.0, T);
    let door = dcut.unwrap().translate(x, y - TR, 0.0);
    let door_screen = dadd.translate(x, y - TR, 0.0);
    // top: crenellated parapet ring and a small dome
    let zt = TZ;
    let par = &cyl(x, y, zt - 0.01, TR + 0.6, 2.4, sg) - &cyl(x, y, zt - 1.0, TR - 1.0, 5.0, sg);
    let merl = (0..8)
        .map(|k| bx(-1.2, 1.2, -TR - 0.7, -TR + 1.1, zt + 2.39, zt + 4.2).rotate(0.0, 0.0, 45.0 * k as f64).translate(x, y, 0.0))
        .collect::<Vec<_>>();
    let top = dome(cfg, x, y, zt - 0.4, TR - 1.6, 1.2);
    union(&[vec![diff(&body, &[door]), door_screen, corbel, slab, rail, par, top], posts, merl].concat())
}

/// Covered walk behind the side arcade (s = side): a second arcade on the garden side and a flat roof whose
/// underside is coved at 45 degrees from both walls, so it prints without supports.
fn covered_walk(cfg: &Cfg, s: f64, rng: &mut Rng) -> Manifold {
    let arches = arange(GY0 + 5.5, GY1 - 3.0, 7.2).into_iter().map(|v_| [v_, 5.0, 11.0]).collect::<Vec<_>>();
    let [x0, x1] = minmax(s * CW0, s * CW1);
    let inner = arcade_wall(cfg, x0, x1, GY0 + 1.0, GY1, ZG, &arches, "y", &[[-99.0, 99.0]]);
    let xo = HX - 1.8 - T;
    let (xm, zc) = ((CW1 + xo) / 2.0, ZG - 5.0);
    let zp = zc + (xo - CW1) / 2.0;
    let prof = vec![[CW1 - 0.7, zc - 0.7], [CW1, zc], [xm, zp], [xo, zc], [xo + 0.7, zc - 0.7], [xo + 0.7, ZG], [CW1 - 0.7, ZG]];
    let roof = prism_on(&prof.iter().copied().map(|[a, b]| [s * a, b]).collect::<Vec<_>>(), -GY1, -GY0 - 1.0, XZ, V3::splat(0.0));
    // a cornice with a row of diamond tiles on the garden face; paving on the roof
    let q = cfg.pick(0.7, 1.0);
    let corn = prism_on(
        &[
            [s * (CW0 + 0.1), ZG - 0.9],
            [s * (CW0 - q), ZG - 0.9 + q],
            [s * (CW0 - q), ZG + 0.9],
            [s * CW1, ZG + 0.9],
            [s * CW1, ZG - 0.2],
            [s * (CW0 + 0.1), ZG - 0.2],
        ],
        -GY1,
        -GY0 - 1.0,
        XZ,
        V3::splat(0.0),
    );
    let row = tile_row(cfg, -GY1 + 1.0, -GY0 - 3.0, ZG - 2.6, 1.0);
    let row = if s > 0.0 { row.rotate(0.0, 0.0, -90.0) } else { row.rotate(0.0, 0.0, 90.0).mirror([0.0, 1.0, 0.0]) };
    let pave = flagstones(
        minmax(s * (CW1 + 0.4), s * (xo - 0.4))[0],
        minmax(s * (CW1 + 0.4), s * (xo - 0.4))[1],
        GY0 + T + 0.6,
        GY1 - 0.6,
        ZG,
        rng,
        4.2,
    );
    union(&[inner, roof, corn, pave, row.translate(s * CW0, 0.0, 0.0)])
}

/// Raised strokes, dots and loops of an invented script standing 0.5 mm off the face y (resin only).
fn script(u0: f64, u1: f64, zb0: f64, zb1: f64, y: f64, rng: &mut Rng) -> Vec<Manifold> {
    let (sw, h, mut u, mut marks) = (0.6, zb1 - zb0, u0, Vec::new());
    while u < u1 - 1.0 {
        let k = rng.integers(0, 3);
        if k == 0 {
            marks.push(bx(u, u + sw, y - 0.5, y + 0.2, zb0, zb1));
            u += sw + 0.6;
        } else if k == 1 {
            marks
                .extend([bx(u, u + 1.6, y - 0.5, y + 0.2, zb0, zb0 + sw), bx(u + 0.5, u + 1.1, y - 0.5, y + 0.2, zb1 - sw, zb1)]);
            u += 2.2;
        } else {
            let q = (h / 2.0).min(1.1);
            let ring = &cylinder(0.7, q, q, 20) - &cylinder(3.0, q - sw, q - sw, 20).translate(0.0, 0.0, -1.0);
            marks.push(ring.rotate(90.0, 0.0, 0.0).translate(u + q, y + 0.2, zb0 + q));
            u += 2.0 * q + 0.6;
        }
    }
    marks
}

fn star(cx: f64, cy: f64, r: f64, z0: f64, z1: f64) -> Manifold {
    let sq = bx(-r * 0.72, r * 0.72, -r * 0.72, r * 0.72, z0, z1);
    union(&[sq.clone(), sq.rotate(0.0, 0.0, 45.0)]).translate(cx, cy, 0.0)
}

fn fountain(cfg: &Cfg) -> Manifold {
    let [cx, cy] = FC;
    let zr = PH + 2.6;
    let zw = PH + 1.8;
    let basin = diff(&star(cx, cy, 9.0, PH - 0.3, zr), &[star(cx, cy, 7.6, zw, zr + 1.0)]);
    let basin = diff(&basin, &[ripples(cfg, cx, cy, zw, 2.0, 6.4, None, &[])]);
    let seg = cfg.seg(48);
    let ped = union(&[cyl(cx, cy, zw - 0.01, 1.3, 5.6, seg), cyl(cx, cy, zw - 0.01, 2.0, 0.9, seg)]);
    let zl = zw + 7.6;
    let bowl = cylinder(2.4, 1.3, 3.6, seg).translate(cx, cy, zl - 3.4);
    let bowl = &union(&[bowl, cyl(cx, cy, zl - 1.0, 3.9, 1.0, seg)]) - &cyl(cx, cy, zl - 0.7, cfg.pick(2.9, 2.6), 5.0, seg);
    let jet = union(&[cyl(cx, cy, zl - 1.0, 0.8, 3.0, cfg.seg(24)), sphere(1.2, cfg.seg(24)).translate(cx, cy, zl + 2.2)]);
    // four channels along the axes, water below their copings
    let mut ch: Vec<Manifold> = Vec::new();
    let cw = 1.6;
    let ends =
        [[cx, cy - 9.0, cx, GY0 + 3.5], [cx, cy + 9.0, cx, GY1 - 4.0], [cx - 9.0, cy, -32.0, cy], [cx + 9.0, cy, 32.0, cy]];
    for [xa, ya, xb, yb] in ends {
        let [mut x0, mut x1] = minmax(xa, xb);
        let [mut y0, mut y1] = minmax(ya, yb);
        if x0 == x1 {
            [x0, x1] = [x0 - cw - 1.0, x1 + cw + 1.0];
        } else {
            [y0, y1] = [y0 - cw - 1.0, y1 + cw + 1.0];
        }
        // raised coping (#614)
        let outer = bx(x0, x1, y0, y1, PH - 0.3, PH + 2.2);
        let inner = bx(
            if x1 - x0 < 6.0 { x0 + 1.0 } else { x0 - 1.0 },
            if x1 - x0 < 6.0 { x1 - 1.0 } else { x1 + 1.0 },
            if y1 - y0 < 6.0 { y0 + 1.0 } else { y0 - 1.0 },
            if y1 - y0 < 6.0 { y1 - 1.0 } else { y1 + 1.0 },
            PH + 1.0,
            PH + 3.0,
        );
        ch.push(&diff(&outer, &[inner]) - &star(cx, cy, 8.0, PH - 1.0, PH + 5.0));
    }
    // coped ends for the two short channels, round pools at the ends of the long ones, before the covered walks
    for yy in [GY0 + 4.0, GY1 - 4.5] {
        ch.push(bx(cx - 2.6, cx + 2.6, yy - 0.5, yy + 0.5, PH - 0.3, PH + 2.2));
    }
    for s in [-1.0, 1.0] {
        let x = cx + s * 32.2;
        ch = ch.iter().map(|c| diff(c, &[cyl(x, cy, PH - 1.0, 2.9, 5.0, 40)])).collect::<Vec<_>>();
        let pool = &cyl(x, cy, PH - 0.3, 3.9, 2.5, 40) - &cyl(x, cy, PH + 1.0, 2.8, 3.0, 40);
        let pool =
            diff(&pool, &[bx(minmax(x - s * 5.0, x)[0], minmax(x - s * 5.0, x)[1], cy - 1.6, cy + 1.6, PH + 1.0, PH + 4.0)]);
        ch.extend([pool, &cyl(x, cy, PH + 0.9, cfg.pick(1.6, 1.7), 0.4, 32) - &cyl(x, cy, PH, cfg.pick(0.9, 0.6), 3.0, 32)]);
    }
    // tile banding: a thin raised band round the basin rim
    let band = diff(&star(cx, cy, 9.0, zr - 0.01, zr + 0.5), &[star(cx, cy, cfg.pick(8.0, 7.6), zr - 1.0, zr + 1.0)]);
    union(&[vec![basin, ped, bowl, jet, band], ch].concat())
}

/// Four planted beds with a tiled kerb, each with rounded bushes in flower (clumps of small balls set with buds).
fn beds(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let (kw, kh) = (cfg.pick(0.9, 1.2), 1.0);
    for sx in [-1.0, 1.0] {
        for [y0, y1] in [[-31.6, -21.2], [-10.8, -2.6]] {
            let [x0, x1] = minmax(sx * 12.6, sx * 34.6);
            let soil = bx(x0, x1, y0, y1, PH - 0.3, PH + 0.4);
            out.push(union(&[
                soil,
                &bx(x0, x1, y0, y1, PH - 0.3, PH + kh) - &bx(x0 + kw, x1 - kw, y0 + kw, y1 - kw, PH - 1.0, PH + 3.0),
            ]));
            for f in [0.12, 0.32, 0.72, 0.9] {
                let (bx_, by) = (x0 + f * (x1 - x0), rng.uniform(y0 + 2.6, y1 - 2.6));
                let q = rng.uniform(1.5, 1.95);
                out.push(ball(cfg, bx_, by, PH + 1.0, q, Some(q), Some(q * 0.95), 20));
                for _ in 0..9 {
                    let (a, e) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.3));
                    let v_ = v(a.cos() * e.cos(), a.sin() * e.cos(), e.sin());
                    let c = v(bx_, by, PH + 1.1) + v_ * q * 0.85;
                    out.push(ball(cfg, c[0], c[1], c[2], rng.uniform(0.75, 1.05), None, None, 14));
                    if !cfg.fdm && rng.unit() < 0.5 {
                        out.push(ball(cfg, (c + v_ * 0.9)[0], (c + v_ * 0.9)[1], (c + v_ * 0.9)[2], 0.4, None, None, 10));
                    }
                }
            }
        }
    }
    union(&out)
}

fn garden(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let zt = ZG;
    // side arcades and the front arcade with the gateway in the middle
    let side_arches = arange(GY0 + 5.5, GY1 - 3.0, 7.2).into_iter().map(|v_| [v_, 5.0, 11.0]).collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        let [x0, x1] = minmax(s * (HX - 1.8), s * (HX - 1.8 - T));
        parts.push(arcade_wall(cfg, x0, x1, GY0, GY1, zt, &side_arches, "y", &[]));
    }
    let front_arches = [
        [-42.0, -34.0, -26.0, -18.0, 18.0, 26.0, 34.0, 42.0].into_iter().map(|u_| [u_, 5.0, 11.0]).collect::<Vec<_>>(),
        vec![[0.0, 11.0, 30.0]],
    ]
    .concat();
    parts.push(arcade_wall(cfg, -HX + 1.8, HX - 1.8, GY0, GY0 + T, zt, &front_arches, "x", &[[-8.0, 8.0]]));
    for s in [-1.0, 1.0] {
        parts.push(covered_walk(cfg, s, rng));
    }
    // gateway: a raised pishtaq frame round the tall arch, colonettes on its corners, an inscription band over the
    // arch, a rosette in each spandrel and a crest of merlons
    let (ya, yb, zg) = (GY0 - 0.6, GY0 + T + 0.8, PH + 41.0);
    let gate = bx(-8.0, 8.0, ya, yb, 0.0, zg);
    let gate = diff(
        &gate,
        &[
            pointed_shape(cfg, 0.0, PH + 0.6, 11.0, 30.0, ya - 3.0, yb + 3.0, 0.0, None),
            pointed_shape(cfg, 0.0, PH + 0.6, 12.6, 31.4, ya - 3.0, ya + 0.4, 0.0, None),
            pointed_shape(cfg, 0.0, PH + 0.6, 12.6, 31.4, yb - 0.4, yb + 3.0, 0.0, None),
            bx(-6.8, 6.8, ya - 1.0, ya + 0.6, PH + 34.4, PH + 38.6),
            bx(-6.8, 6.8, yb - 0.6, yb + 1.0, PH + 34.4, PH + 38.6),
        ],
    );
    parts.push(gate);
    if !cfg.fdm {
        parts.extend(script(-6.4, 6.6, PH + 35.0, PH + 38.0, ya + 0.6, rng));
        for m in script(-6.4, 6.6, PH + 35.0, PH + 38.0, -yb + 0.6, rng) {
            parts.push(m.rotate(0.0, 0.0, 180.0));
        }
    } else {
        parts.extend([
            tile_row(cfg, -6.4, 6.4, PH + 36.5, 1.2).translate(0.0, ya + 0.6, 0.0),
            tile_row(cfg, -6.4, 6.4, PH + 36.5, 1.2).rotate(0.0, 0.0, 180.0).translate(0.0, yb - 0.6, 0.0),
        ]);
    }
    let sg = cfg.seg(24);
    for u_ in [-1.0, 1.0] {
        for y in [ya + 0.4, yb - 0.4] {
            let cr = cfg.pick(0.9, 1.0);
            parts.extend([cyl(u_ * 7.6, y, PH - 0.2, cr, zg - PH + 0.2, sg), cyl(u_ * 7.6, y, PH - 0.2, cr + 0.5, 1.6, sg)]);
            for z in [PH + 18.0, zg - 1.3] {
                parts.push(&cone(u_ * 7.6, y, z, cr, cr + 0.5, 0.6, sg) + &cyl(u_ * 7.6, y, z + 0.59, cr + 0.5, 0.7, sg));
            }
        }
        for [y, d_] in [[ya, 1.0], [yb, -1.0]] {
            let ros = union(&[diamond(0.0, 0.0, 1.3, 0.6), diamond(0.0, 0.0, 1.3, 0.6).rotate(0.0, 45.0, 0.0)]);
            parts.push((if d_ > 0.0 { ros.clone() } else { ros.rotate(0.0, 0.0, 180.0) }).translate(u_ * 5.3, y, PH + 30.4));
        }
    }
    for u_ in [-6.4, -2.15, 2.15, 6.4] {
        parts.push(union(&[bx(u_ - 1.4, u_ + 1.4, ya, yb, zg - 0.1, zg + 1.6), cyl_y(u_, zg + 1.6, 1.4, ya, yb, sg)]));
    }
    parts.push(fountain(cfg));
    // palms and shrubs in the four quarter beds
    for sx in [-1.0, 1.0] {
        for [_, yy] in [[-1.0, -25.0], [1.0, -6.0]] {
            parts.push(date_palm(cfg, sx * 24.0, yy, PH - 0.2, 30.0, rng, cfg.choose(9, 6), 9.0, cfg.pick(0.35, 0.15)));
        }
    }
    parts.push(beds(cfg, rng));
    // flagstone terrace before the hall
    parts.push(flagstones(-18.0, 18.0, GY1 - 1.0, HC[1] - H_HY + 0.5, PH, rng, 4.2));
    union(&parts)
}

/// Dromedary resting with its legs folded, a saddle rug and a pack on its back, head up.
fn camel(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let z = PH - 0.2;
    let b = vec![
        ball(cfg, -4.2, 0.0, z + 3.0, 2.9, Some(2.7), Some(2.9), 20),
        ball(cfg, 0.0, 0.0, z + 3.4, 3.2, Some(3.0), Some(3.3), 20),
        ball(cfg, 4.0, 0.0, z + 3.3, 2.6, Some(2.4), Some(2.9), 20),
    ];
    let mut parts = vec![hull(&b[..2]), hull(&b[1..])];
    // hump
    parts.push(hull(&[
        ball(cfg, -0.6, 0.0, z + 5.6, 2.6, Some(1.9), Some(1.0), 20),
        ball(cfg, -0.4, 0.0, z + 8.4, 0.9, None, None, 20),
    ]));
    let neck = vec![
        ball(cfg, 5.4, 0.0, z + 3.6, 1.7, None, None, 20),
        ball(cfg, 7.6, 0.0, z + 3.9, 1.35, None, None, 20),
        ball(cfg, 8.9, 0.0, z + 6.0, 1.1, None, None, 20),
        ball(cfg, 8.8, 0.0, z + 9.0, 0.95, None, None, 20),
        ball(cfg, 9.0, 0.0, z + 10.6, 1.05, None, None, 20),
    ];
    for (p, q) in neck.windows(2).map(|w| (&w[0], &w[1])) {
        parts.push(hull(&[p.clone(), q.clone()]));
    }
    parts.push(hull(&[
        ball(cfg, 9.2, 0.0, z + 10.9, 1.15, Some(1.0), Some(1.0), 20),
        ball(cfg, 11.6, 0.0, z + 10.4, 0.8, Some(0.7), Some(0.75), 20),
    ]));
    for k in [-1.0, 1.0] {
        parts.push(ball(cfg, 8.6, k * 0.85, z + 11.8, cfg.pick(0.45, 0.6), Some(0.45), Some(0.75), 12));
    }
    let lr = cfg.pick(0.7, 0.85);
    for k in [-1.0, 1.0] {
        // folded legs, knees forward
        for [xa, xb] in [[4.6, 7.2], [-5.4, -1.6]] {
            parts.push(hull(&[
                ball(cfg, xa, k * 2.0, z + 2.0, 1.4, None, None, 20),
                ball(cfg, xb, k * 2.6, z + 0.8, lr + 0.1, None, None, 20),
            ]));
            parts.push(hull(&[
                ball(cfg, xb, k * 2.6, z + 0.8, lr + 0.1, None, None, 20),
                ball(cfg, xb - 3.4, k * 2.9, z + 0.6, lr, None, None, 20),
            ]));
        }
        // packs
        parts.push(hull(&[
            ball(cfg, -1.6, k * 3.4, z + 4.4, 1.5, Some(1.1), Some(1.7), 20),
            ball(cfg, 1.6, k * 3.3, z + 4.4, 1.5, Some(1.1), Some(1.7), 20),
        ]));
        // strap
        parts.push(
            &bx(-0.5, 0.5, minmax(k * 2.0, k * 4.85)[0], minmax(k * 2.0, k * 4.85)[1], z + 2.6, z + 6.2)
                ^ &hull(&[
                    ball(cfg, -1.6, k * 3.6, z + 4.4, 1.6, Some(1.2), Some(1.9), 20),
                    ball(cfg, 1.6, k * 3.6, z + 4.4, 1.6, Some(1.2), Some(1.9), 20),
                ]),
        );
    }
    let tail = vec![
        ball(cfg, -6.6, 0.0, z + 3.8, 0.7, None, None, 20),
        ball(cfg, -7.4, 0.5, z + 1.6, cfg.pick(0.55, 0.7), None, None, 20),
        ball(cfg, -7.6, 0.8, z + 0.4, 0.75, None, None, 20),
    ];
    for (p, q) in tail.windows(2).map(|w| (&w[0], &w[1])) {
        parts.push(hull(&[p.clone(), q.clone()]));
    }
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}

/// Servants' yard behind the towers: storage jars, baskets, dates drying on a mat, a potted palm, the camel.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = [[-46.0, 33.0, 2.6, 6.4], [-40.4, 34.0, 2.3, 5.6], [-46.4, 27.0, 2.2, 5.4], [-41.2, 29.0, 1.9, 4.6]]
        .into_iter()
        .map(|[x, y, q, h]| jar(cfg, x, y, PH, q, h, false))
        .collect::<Vec<_>>();
    parts.extend([basket(cfg, -35.0, 34.0, PH - 0.1, 2.2, 2.0, true), dates_mat(cfg, -33.0, 23.5, PH, rng, 11.0, 7.0)]);
    for s in [-1.0, 1.0] {
        parts.push(potted_palm(cfg, s * 25.0, 31.6, PH - 0.1, rng));
    }
    parts.extend([camel(cfg, 38.0, 24.0, 118.0), basket(cfg, 44.6, 34.4, PH - 0.1, 2.0, 1.9, true)]);
    union(&parts)
}

fn hall_roof(cfg: &Cfg) -> Manifold {
    let (lid, z1) = roof_lid(cfg, H_HX, H_HY, H_R, H_ZT, false);
    let (big, _) = drum_dome(cfg, 0.0, 0.0, z1, 10.0, 7.0, 1.0, 8, 1.0);
    // gadroons: raised ribs up the dome, gathered under a collar at the finial
    let (zd, r, n) = (z1 + 7.0, 10.0, 16);
    let rr = cfg.pick(0.6, 0.8);
    let mut ribs: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64;
        let pts = linspace(0.04, 1.25, 9)
            .map(|t| {
                ball(
                    cfg,
                    (r + 0.05) * t.cos() * a.cos(),
                    (r + 0.05) * t.cos() * a.sin(),
                    zd + (r + 0.05) * t.sin(),
                    rr * (1.0 - 0.35 * t / 1.25),
                    None,
                    None,
                    12,
                )
            })
            .collect::<Vec<_>>();
        for (p, q) in pts.windows(2).map(|w| (&w[0], &w[1])) {
            ribs.push(hull(&[p.clone(), q.clone()]));
        }
    }
    ribs.push(cone(0.0, 0.0, zd + r * 1.2_f64.sin() - 0.3, 3.9, 2.7, 1.2, cfg.seg(48)));
    let big = union(&[vec![big], ribs].concat());
    let roof = diff(&union(&[lid, big]), &[dome_cavity(cfg, 0.0, 0.0, H_ZT, 8.0)]);
    roof.translate(HC[0], HC[1], 0.0)
}
