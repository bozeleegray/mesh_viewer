//! Royal Capital (#209): Academy Mage Tower (`capital_mage_tower`, #223).
//!
//! The tall tower of the mage academy, 2x2 squares, four prints:
//!
//!     tower        - flagstone plate; a round ashlar tower (r 14 mm, 70 mm) on a battered plinth with
//!                    a 10 x 30 mm arched door, arrow-slit windows, and two balconies (z 38 and 54):
//!                    45-degree corbelled rings with a coping rail on round balusters, each reached by
//!                    an arched door. Inside, a 45-degree corbelled ledge at 38 mm carries the
//!                    removable floor; a locating ring on the wall top takes the observatory.
//!     floor        - removable upper floor resting on the ledge (flagstones, a trap door).
//!     observatory  - the top room: a ring wall with four tall arched windows, a floor, a brass
//!                    telescope on a tripod and a star-chart table; a locating ring for the spire.
//!     spire        - removable slender slate spire with a 45-degree cavity, topped by an
//!                    octahedral crystal finial on a collar.
//!
//! Frame: centerd on the plate, z up; everything inside 50.8 x 50.8 mm.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::capital::{round_ashlar_cuts, slate_cone};
use crate::kits::mountain::flag_joints;
use crate::kits::village::{
    arange, at, bx, cyl, cyl_y, cylinder, diff, hull, linspace_open, minmax, prism, prism_on, rod, section, sphere, union, CLEAR,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const G: f64 = 25.4;
const ZG: f64 = 2.0;
const R: f64 = 14.0;
/// tower top
const ZT: f64 = 70.0;
/// balcony floor levels (above the 30 mm front door)
const BAL: [f64; 2] = [38.0, 54.0];
const RI: f64 = 11.6;
/// width of the locating ring on the tower top
const LIP: f64 = 1.2;
/// upper floor top (the lower balcony door opens onto it)
const ZF: f64 = 38.0;
/// observatory top
const ZO: f64 = 86.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 223;
    let mut rng = Rng::new(seed as u64);
    Ok(Built {
        pieces: vec![
            ("tower", tower(cfg, &mut rng)),
            ("floor", floor_piece(cfg, &mut Rng::new((seed + 1) as u64))),
            ("observatory", observatory(cfg)),
            ("spire", spire(cfg)),
        ],
        info: Vec::new(),
    })
}

/// Corbelled balcony ring at floor level z: a 45-degree corbel, the slab, balusters and a rail.
fn balcony(cfg: &Cfg, z: f64, seg: usize, skip: &[f64]) -> Manifold {
    let ro = R + 3.6;
    let corb = cylinder(3.6, R - 0.01, ro, seg).translate(0.0, 0.0, z - 3.6 - 1.2);
    let slab = cyl(0.0, 0.0, z - 1.2, ro, 1.2, seg);
    let br = cfg.pick(0.45, 0.6);
    let n = 28;
    let posts = linspace_open(0.0, 2.0 * PI, n)
        .map(|a| cyl((ro - 0.8) * a.cos(), (ro - 0.8) * a.sin(), z - 0.01, br, 4.6, 12))
        .collect::<Vec<_>>();
    let rail = &cyl(0.0, 0.0, z + 4.5, ro, cfg.pick(0.8, 1.1), seg) - &cyl(0.0, 0.0, z + 3.0, ro - 1.6, 5.0, seg);
    // #1011: stepped brackets under the corbel ring every 30 degrees (clear of the doors and slits),
    // and crystal orbs on four newels of the rail
    let mut brk: Vec<Manifold> = Vec::new();
    let prof = vec![[R - 0.5, z - 9.0], [R - 0.5, z - 4.0], [R + 3.2, z - 1.25], [R + 3.2, z - 3.8], [R + 1.2, z - 9.0]];
    for ang in (0..360).step_by(30) {
        if skip.iter().copied().any(|a| (modulo(ang as f64 - a + 180.0, 360.0) - 180.0).abs() < 22.0) {
            continue;
        }
        brk.push(prism(&prof, -0.75, 0.75).rotate(0.0, 0.0, ang as f64 - 90.0));
    }
    let mut orbs: Vec<Manifold> = Vec::new();
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        let (x, y) = ((ro - 0.8) * a.cos(), (ro - 0.8) * a.sin());
        orbs.extend([cyl(x, y, z + 5.2, 0.8, 0.5, 16), sphere(1.0, 16).translate(x, y, z + 6.5)]);
    }
    // the rings are solid discs: keep the inside of the tower open (#1649)
    let room = cyl(0.0, 0.0, z - 10.0, RI, 20.0, seg);
    diff(&union(&[vec![corb, slab, rail], posts, brk, orbs].concat()), &[room])
}

/// Radial arched opening cutter through a round wall between r_in and r_out, facing angle
/// ang. The jambs follow radial lines (width scales with radius), so they meet both wall faces
/// square instead of in a knife edge.
fn arched(ang: f64, z0: f64, w: f64, h: f64, r_in: f64, r_out: f64) -> Manifold {
    let rm = (r_in + r_out) / 2.0;
    let mut sl: Vec<Manifold> = Vec::new();
    for r in [r_in - 1.0, r_out + 2.0] {
        let k = r / rm;
        let ww = w * k;
        let zs = z0 + h - w / 2.0;
        sl.push(&bx(-ww / 2.0, ww / 2.0, r - 0.005, r + 0.005, z0, zs) + &cyl_y(0.0, zs, ww / 2.0, r - 0.005, r + 0.005, 48));
    }
    hull(&sl).rotate(0.0, 0.0, ang - 90.0)
}

/// #1011: dressed surround on the front door: nine voussoirs with a proud keystone round the arch
/// head and alternating long and short jamb blocks; rooted 2.6 mm deep so they meet the curved wall.
fn door_surround(cfg: &Cfg) -> Manifold {
    let zs = ZG + 30.0 - 5.0;
    let g = cfg.pick(0.3, 0.55);
    // (the front door cut runs to R + 4, so the surround is added after it and keeps the opening clear)
    // rooted well past the curved wall at the jamb ends
    let (y0, y1) = (-R - 0.6, -R + 3.2);
    let ring = &(&cyl_y(0.0, zs, 6.6, y0, y1, 64) - &cyl_y(0.0, zs, 5.0, y0 - 1.0, y1 + 1.0, 64))
        ^ &bx(-8.0, 8.0, y0 - 1.0, y1 + 1.0, zs, zs + 8.0);
    let mut cuts: Vec<Manifold> = Vec::new();
    for k in 1..9 {
        let a = PI * k as f64 / 9.0;
        cuts.push(
            bx(-g / 2.0, g / 2.0, y0 - 1.0, y0 + 0.4, 4.6, 7.0).rotate(0.0, a.to_degrees() - 90.0, 0.0).translate(0.0, 0.0, zs),
        );
    }
    let ring = diff(&ring, &cuts);
    let key = prism_on(
        &[[-0.9, zs + 4.9], [0.9, zs + 4.9], [1.3, zs + 7.0], [-1.3, zs + 7.0]],
        -y1,
        -(y0 - 0.4),
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
        V3::splat(0.0),
    );
    let mut jambs: Vec<Manifold> = Vec::new();
    for (j, z) in arange(ZG, zs - 0.5, 3.0).into_iter().enumerate() {
        let wd = if j % 2 != 0 { 7.2 } else { 6.4 };
        for sx in [-1.0, 1.0] {
            let [x0, x1] = minmax(sx * 5.0, sx * wd);
            jambs.push(bx(x0, x1, y0, y1, z + g / 2.0, (z + 3.0 - g / 2.0).min(zs)));
        }
    }
    union(&[vec![ring, key], jambs].concat())
}

/// #1011: a studded plank door leaf standing open inward, hinged at the left jamb (clear of the stair).
fn door_leaf(cfg: &Cfg) -> Manifold {
    let lt = cfg.pick(1.1, 1.3);
    let mut leaf = bx(0.0, 9.6, 0.0, lt, ZG + 0.1, ZG + 24.0);
    let g = cfg.pick(0.3, 0.55);
    if !cfg.fdm {
        leaf = diff(
            &leaf,
            &arange(1.9, 9.0, 1.9)
                .into_iter()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, -0.1, 0.25, ZG + 0.3, ZG + 23.8))
                .collect::<Vec<_>>(),
        );
        leaf = union(
            &[vec![leaf], {
                let mut list = Vec::new();
                for x in [1.0, 4.8, 8.6] {
                    for z in [ZG + 4.0, ZG + 12.0, ZG + 20.0] {
                        list.push(sphere(0.3, 8).translate(x, -0.05, z));
                    }
                }
                list
            }]
            .concat(),
        );
    }
    let strap =
        [ZG + 5.0, ZG + 19.0].into_iter().map(|z| bx(0.0, 9.0, -0.3, 0.05, z, z + cfg.pick(0.7, 1.0))).collect::<Vec<_>>();
    // opened square into the room
    let lf = union(&[vec![leaf], strap].concat()).rotate(0.0, 0.0, 90.0);
    lf.translate(-4.7 + lt, -RI - 0.6, 0.0)
}

/// #1011: a carved rune band round the tower above the plinth: a proud ring carrying glyph
/// marks (strokes, ticks and lozenges in a repeating set; FDM: notches cut into the band).
fn rune_band(cfg: &Cfg, seg: usize) -> Manifold {
    let (z0, z1) = (ZG + 6.4, ZG + 8.8);
    let band = &cyl(0.0, 0.0, z0, R + 0.6, z1 - z0, seg) - &cyl(0.0, 0.0, z0 - 1.0, R - 0.5, 5.0, seg);
    let mut marks: Vec<Manifold> = Vec::new();
    for k in 0..40 {
        let a = 360.0 * k as f64 / 40.0;
        // clear of the door surround
        if (modulo(a + 90.0 + 180.0, 360.0) - 180.0).abs() < 24.0 {
            continue;
        }
        let kind = k % 4;
        let mk: Manifold;
        if kind == 0 {
            mk = bx(R + 0.5, R + 1.0, -0.3, 0.3, z0 + 0.4, z1 - 0.4);
        } else if kind == 1 {
            mk = bx(R + 0.5, R + 1.0, -0.8, 0.8, (z0 + z1) / 2.0 - 0.3, (z0 + z1) / 2.0 + 0.3);
        } else if kind == 2 {
            // lozenge
            mk = hull(&[
                bx(R + 0.5, R + 1.0, -0.01, 0.01, z0 + 0.4, z1 - 0.4),
                bx(R + 0.5, R + 1.0, -0.7, 0.7, (z0 + z1) / 2.0 - 0.01, (z0 + z1) / 2.0 + 0.01),
            ]);
        } else {
            mk = bx(R + 0.5, R + 1.0, -0.3, 0.3, z0 + 0.4, (z0 + z1) / 2.0 + 0.2);
        }
        marks.push(mk.rotate(0.0, 0.0, a));
    }
    // FDM: notches cut into the band instead
    if cfg.fdm {
        let notches = (0..20)
            .filter(|&k| (modulo(18.0 * k as f64 + 90.0 + 180.0, 360.0) - 180.0).abs() >= 24.0)
            .map(|k| bx(R + 0.2, R + 1.0, -0.5, 0.5, z0 + 0.5, z1 - 0.5).rotate(0.0, 0.0, 18.0 * k as f64))
            .collect::<Vec<_>>();
        return diff(&band, &notches);
    }
    union(&[vec![band], marks].concat())
}

/// #1011: a summoning circle inlaid in the flagstones before the door: two rings, a hexagram and
/// six dots (raised 0.25 mm; FDM 0.4 mm with wider lines).
fn rune_circle(cfg: &Cfg) -> Manifold {
    let (cx, cy) = (0.0, -20.0);
    let [lw, lh] = cfg.choose([0.6, 0.4], [1.0, 0.5]);
    let mut parts: Vec<Manifold> = Vec::new();
    for r in [4.6, 3.4] {
        parts.push(&cyl(cx, cy, ZG - 0.1, r + lw / 2.0, lh + 0.1, 64) - &cyl(cx, cy, ZG - 0.5, r - lw / 2.0, 1.0, 64));
    }
    let pts = (0..6)
        .map(|k| [cx + 3.4 * (90.0 + 60.0 * k as f64).to_radians().cos(), cy + 3.4 * (90.0 + 60.0 * k as f64).to_radians().sin()])
        .collect::<Vec<_>>();
    for i0 in [0.0, 1.0] {
        let tri = pts[i0 as usize..].iter().step_by(2).copied().collect::<Vec<_>>();
        for ([xa, ya], [xb, yb]) in tri.iter().copied().zip([tri[1..].to_vec(), tri[..1].to_vec()].concat()) {
            let l = (xb - xa).hypot(yb - ya);
            let ang = (yb - ya).atan2(xb - xa).to_degrees();
            parts.push(bx(0.0, l, -lw / 2.0, lw / 2.0, ZG - 0.1, ZG + lh).rotate(0.0, 0.0, ang).translate(xa, ya, 0.0));
        }
    }
    for k in 0..6 {
        let a = (60.0 * k as f64).to_radians();
        parts.push(cyl(cx + 4.0 * a.cos(), cy + 4.0 * a.sin(), ZG - 0.1, cfg.pick(0.35, 0.5), lh + 0.1, 12));
    }
    union(&parts)
}

/// #1011: a winding stone stair round the inside wall, from just right of the door (-60 degrees)
/// counter-clockwise through 270 degrees to the floor's hatch at 210 degrees, 16 solid steps (each
/// a sector standing on the floor, so nothing overhangs); it passes the door only above its head.
fn stair() -> Manifold {
    let n = 16;
    let (a0, sweep) = (-60.0, 270.0);
    let top = ZF - 2.6;
    let rise = (top - ZG) / n as f64;
    let da = sweep / n as f64;
    let ri = 5.4;
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let aa = (a0 + k as f64 * da).to_radians();
        let ab = (a0 + (k as f64 + 1.0) * da + 0.5).to_radians();
        let mut poly = vec![[ri * aa.cos(), ri * aa.sin()]];
        for t in linspace(aa, ab, 6) {
            poly.push([(RI + 0.2) * t.cos(), (RI + 0.2) * t.sin()]);
        }
        poly.push([ri * ab.cos(), ri * ab.sin()]);
        parts.push(Manifold::extrude(&section(&poly), ZG + (k as f64 + 1.0) * rise - (ZG - 0.01)).translate(0.0, 0.0, ZG - 0.01));
    }
    union(&parts)
}

fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(128);
    let plate = hull(&[bx(-G, G, -G, G, 0.0, ZG - 0.6), bx(-G + 0.6, G - 0.6, -G + 0.6, G - 0.6, ZG - 0.01, ZG)]);
    let plate = diff(
        &plate,
        &flag_joints(cfg, -G + 0.8, G - 0.8, -G + 0.8, G - 0.8, ZG, rng, 5.6, &[cyl(0.0, 0.0, -1.0, R + 2.0, 10.0, seg)]),
    );
    let body = cyl(0.0, 0.0, 0.0, R, ZT, seg);
    let plinth = cylinder(5.0, R + 1.4, R, seg).translate(0.0, 0.0, ZG - 0.6);
    let band = &cyl(0.0, 0.0, ZT - 2.0, R + 0.8, 2.0, seg) + &cylinder(0.8, R, R + 0.8, seg).translate(0.0, 0.0, ZT - 2.8);
    let m = union(&[body, plinth, band]);
    let skip = union(
        &[
            BAL.into_iter().map(|z| cyl(0.0, 0.0, z - 5.0, R + 5.0, 11.0, seg)).collect::<Vec<_>>(),
            vec![cyl(0.0, 0.0, ZT - 3.0, R + 5.0, 4.0, seg)],
        ]
        .concat(),
    );
    let m = diff(
        &m,
        &[round_ashlar_cuts(cfg, 0.0, 0.0, R, ZG + 6.0, ZT - 2.8, rng, 3.4, 6.0, &skip), cyl(0.0, 0.0, ZG, RI, ZT + 5.0, seg)],
    );
    let m = union(&[m, balcony(cfg, BAL[0], seg, &[-90.0, 0.0, 180.0]), balcony(cfg, BAL[1], seg, &[-30.0, 90.0])]);
    // front door
    let mut cuts = vec![arched(-90.0, ZG, 10.0, 30.0, RI, R + 4.0)];
    // balcony doors: the cutter runs 2 mm past r_out, so r_out = R - 1.6 stops it 0.4 mm outside the wall
    // (#1011: with R + 0.5 it clipped the slab and the baluster bases beside each door into slivers)
    cuts.extend([arched(90.0, BAL[0], 8.0, 14.0, RI, R - 1.6), arched(-90.0, BAL[1], 8.0, 12.0, RI, R - 1.6)]);
    let w = cfg.pick(1.4, 1.6);
    for [ang, z] in [[0.0, 14.0], [180.0, 14.0], [0.0, 26.0], [180.0, 26.0], [90.0, 60.0], [-30.0, 46.0]] {
        cuts.push(bx(RI - 1.0, R + 2.0, -w / 2.0, w / 2.0, z, z + 7.0).rotate(0.0, 0.0, ang));
    }
    // locating ring for the observatory, on the wall top: inside the bore it would close the way in for the floor (#1653)
    let m = union(&[diff(&m, &cuts), &cyl(0.0, 0.0, ZT - 0.01, RI + LIP, 2.01, seg) - &cyl(0.0, 0.0, ZT - 1.0, RI, 5.0, seg)]);
    // floor ledge with a 45-degree underside and a square nose
    let lw = 1.8;
    let zl = ZF - 2.4;
    let ledge = &(&cyl(0.0, 0.0, zl - lw - 0.8, RI + 0.5, lw + 0.8, seg) - &cyl(0.0, 0.0, zl - 5.0, RI - lw, 10.0, seg))
        - &cylinder(lw, RI, RI - lw, seg).translate(0.0, 0.0, zl - lw - 0.8 - 0.001);
    let mut m = union(&[plate, m, ledge]);
    if !cfg.fdm {
        m = diff(&m, &flag_joints(cfg, -RI, RI, -RI, RI, ZG, rng, 4.6, &[]));
    }
    union(&[m, door_surround(cfg), door_leaf(cfg), rune_band(cfg, seg), rune_circle(cfg), stair()])
}

fn floor_piece(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(512);
    let mut f = &cyl(0.0, 0.0, ZF - 2.4, RI - CLEAR, 2.0, seg)
        + &cylinder(0.4, RI - CLEAR, RI - CLEAR - 0.4, seg).translate(0.0, 0.0, ZF - 0.401);
    // #1011: over the stair head
    let (hx, hy) = (6.4 * 200.0_f64.to_radians().cos(), 6.4 * 200.0_f64.to_radians().sin());
    if !cfg.fdm {
        f = diff(
            &f,
            &flag_joints(cfg, -RI, RI, -RI, RI, ZF, rng, 4.6, &[bx(hx - 3.4, hx + 3.4, hy - 3.4, hy + 3.4, 0.0, 200.0)]),
        );
    }
    let hatch = bx(hx - 3.0, hx + 3.0, hy - 3.0, hy + 3.0, ZF - 0.01, ZF + 0.45);
    // #1011: an alchemy bench with flasks and a bookcase against the wall on the far side
    let tz = ZF;
    let bench = union(
        &[
            vec![bx(1.0, 7.0, 2.0, 5.0, tz + 5.8 - cfg.pick(0.8, 1.2), tz + 5.8)],
            [1.6, 6.4].into_iter().map(|x| bx(x - 0.5, x + 0.5, 2.3, 4.7, tz - 0.01, tz + 5.01)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let flasks = [2.4, 4.4]
        .into_iter()
        .map(|x| {
            union(&[
                cyl(x, 3.5, tz + 5.79, 0.8, 1.0, 16),
                sphere(0.9, 16).translate(x, 3.5, tz + 7.2),
                cyl(x, 3.5, tz + 7.9, cfg.pick(0.45, 0.6), 1.0, 12),
            ])
        })
        .collect::<Vec<_>>();
    let book = bx(-3.5, 3.5, RI - 3.0 - CLEAR, RI - 1.6 - CLEAR, tz - 0.01, tz + 12.0).rotate(0.0, 0.0, 120.0);
    let shelves = [0.0, 4.0, 8.0, 10.8]
        .into_iter()
        .map(|z| bx(-3.5, 3.5, RI - 4.4 - CLEAR, RI - 3.0 - CLEAR, tz + z, tz + z + cfg.pick(0.9, 1.2)).rotate(0.0, 0.0, 120.0))
        .collect::<Vec<_>>();
    let sides = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            bx(sx * 3.5 - 0.6, sx * 3.5 + 0.6, RI - 4.4 - CLEAR, RI - 1.6 - CLEAR, tz - 0.01, tz + 12.0).rotate(0.0, 0.0, 120.0)
        })
        .collect::<Vec<_>>();
    union(&[vec![f, hatch, cyl(hx + 1.8, hy, ZF + 0.44, 0.7, 0.45, 16), bench, book], flasks, shelves, sides].concat())
}

fn observatory(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(128);
    // observatory floor top
    let zf = ZT + 3.4;
    let ring = &cyl(0.0, 0.0, ZT, R + 0.4, ZO - ZT, seg) - &cyl(0.0, 0.0, zf, RI, 30.0, seg);
    // over the tower's ring
    let groove = &cyl(0.0, 0.0, ZT - 1.0, RI + LIP + CLEAR, 1.0 + 2.3, seg) - &cyl(0.0, 0.0, ZT - 2.0, RI - CLEAR, 6.0, seg);
    let m = &ring - &groove;
    let band = &cyl(0.0, 0.0, ZO - 1.6, R + 1.0, 1.6, seg) + &cylinder(1.0, R + 0.4, R + 1.0, seg).translate(0.0, 0.0, ZO - 2.6);
    let lip = &cyl(0.0, 0.0, ZO - 0.01, RI, 2.0, seg) - &cyl(0.0, 0.0, ZO - 1.0, RI - cfg.pick(1.6, 2.0), 5.0, seg);
    let m = union(&[m, band, lip]);
    let mut m = diff(
        &m,
        &[45.0, 135.0, 225.0, 315.0].into_iter().map(|a| arched(a, zf + 0.6, 6.0, 10.5, RI, R + 2.0)).collect::<Vec<_>>(),
    );
    // #1011: a mullion and a projecting sill in each window
    let mw = cfg.pick(0.8, 1.3);
    for a in [45.0, 135.0, 225.0, 315.0] {
        m = union(&[
            m.clone(),
            bx(RI - 0.2, R + 0.6, -mw / 2.0, mw / 2.0, zf + 0.5, zf + 10.0).rotate(0.0, 0.0, a),
            &bx(R + 0.2, R + 1.2, -3.6, 3.6, zf + 0.7 - cfg.pick(0.7, 1.2), zf + 0.7).rotate(0.0, 0.0, a)
                + &bx(RI, R + 0.4, -3.6, 3.6, zf, zf + 0.61).rotate(0.0, 0.0, a),
        ]);
    }
    // telescope on a tripod, aimed out through a window; star-chart table
    let tz = zf;
    let th = [2.5, -2.5, tz + 7.0];
    let legs = [0.0_f64, 120.0, 240.0]
        .map(f64::to_radians)
        .into_iter()
        .map(|a| rod(v(2.5 + 2.2 * a.cos(), -2.5 + 2.2 * a.sin(), tz), V3(th), cfg.pick(0.35, 0.5), 12))
        .collect::<Vec<_>>();
    let tube = rod(v(0.5, -0.5, tz + 5.8), v(6.2, -6.2, tz + 9.6), cfg.pick(0.7, 0.8), 24);
    let eye = rod(v(0.5, -0.5, tz + 5.8), v(-0.4, 0.4, tz + 5.2), cfg.pick(0.45, 0.55), 16);
    let table = union(&[
        bx(-7.0, -2.0, 2.0, 6.0, tz + 5.0, tz + 5.8),
        hull(&[bx(-6.4, -2.6, 2.6, 5.4, tz + 4.99, tz + 5.0), bx(-5.4, -3.6, 3.4, 4.6, tz - 0.01, tz)]),
    ]);
    union(&[vec![m, tube, eye, table, at(&sphere(0.8, 16), V3(th))], legs].concat())
}

fn spire(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(128);
    let h = 34.0;
    let cone_ = slate_cone(cfg, 0.0, 0.0, ZO, R + 1.6, h, 3.2, false);
    let cav = &cyl(0.0, 0.0, ZO - 1.0, RI + CLEAR, 1.0 + 2.2, seg)
        + &cylinder(RI + CLEAR, RI + CLEAR, 0.0, seg).translate(0.0, 0.0, ZO + 2.2 - 0.01);
    let m = &cone_ - &cav;
    let top = ZO + cfg.pick(0.9, 1.2) + h;
    // square rim, not a knife edge (#1410)
    let collar = &(&cyl(0.0, 0.0, top - 2.5, 1.0, 2.0, 24) + &cylinder(0.5, 1.0, 1.5, 24).translate(0.0, 0.0, top - 0.6))
        + &cyl(0.0, 0.0, top - 0.11, 1.5, 0.6, 24);
    let cr = 2.0;
    let crystal = hull(&[
        cyl(0.0, 0.0, top + 0.2, 0.7, 0.01, 6),
        cyl(0.0, 0.0, top + 0.2 + 2.6, cr, 0.01, 6),
        cyl(0.0, 0.0, top + 0.2 + 7.0, 0.6, 0.01, 6),
    ]);
    union(&[m, collar, crystal])
}
