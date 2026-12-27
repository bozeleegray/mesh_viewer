//! Mountain Stone Town (#167): Ancestral Tomb Entrance (`mtn_tomb`, #186).
//!
//! A rock-cut tomb front on a 2x2 footprint: a dressed, recessed facade in the mountain with a
//! carved door frame, a sunk-roundel frieze and a stepped cornice, two guardian statues in niches
//! either side of the door, a flagged passage with a sun-disc relief on its back wall, and a flagstone
//! path from the threshold to the front edge with a clay bowl and a candle stub. Two prints:
//!
//! ```text
//! tomb - gravel plate, rock face, facade, frame, frieze, niches, statues, passage and path
//! door - the loose sealed stone door that seats in the opening (hidden in the open preview)
//! ```
//!
//! Frame: front = -Y, x across the facade, z up. The dressed facade stands at y = 2.
use crate::geom::{rot, v, M3, V3};
use crate::kits::mountain::{band_cut, flags, gravel, post_carving, rune_band, statue, tool_marks};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, minmax, solid, union, CLEAR, G};
use crate::kits::village_terrain::crag;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};

/// ground top
const ZG: f64 = 3.0;
/// half-width of the facade recess (widened for the statue niches)
const XF: f64 = 19.0;
/// dressed facade plane
const YF: f64 = 2.0;
/// top of the vertical facade
const Z2: f64 = 46.0;
/// door opening
const DW: f64 = 14.0;
/// lintel seat
const ZF: f64 = 33.0;
/// statue center |x|
const SX: f64 = 14.8;
/// niche half-width
const NW: f64 = 3.8;
/// back of the passage
const YP: f64 = 14.0;
/// door opening
const DH: f64 = 30.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 186;
    let mut rng = Rng::new(seed as u64);
    let base = &ground_and_rock(cfg, seed) - &facade_cut();
    let mut skip = vec![[-DW / 2.0 - 3.6, DW / 2.0 + 3.6, ZG, ZF + 5.0], [-XF, XF, ZF + 6.5, Z2 + 1.0]];
    for s in [-1.0, 1.0] {
        skip.push([s * SX - NW, s * SX + NW, ZG, ZG + 28.0]);
    }
    let marks = tool_marks(cfg, -XF, XF, ZG, Z2, &mut rng, &skip).translate(0.0, YF, 0.0);
    let cuts = [
        vec![marks, bx(-DW / 2.0, DW / 2.0, -5.0, YP, ZG + 0.1, ZF)],
        [-1.0, 1.0].into_iter().map(|s| niche_cut(cfg, s * SX)).collect::<Vec<_>>(),
    ]
    .concat();
    let base = diff(&base, &cuts);
    let mut floor = bx(-DW / 2.0 - 0.3, DW / 2.0 + 0.3, YF - 1.0, YP + 0.5, ZG - 0.6, ZG + 0.1);
    if !cfg.fdm {
        floor = diff(&floor, &[flags(-DW / 2.0, DW / 2.0, YF + 0.5, YP - 1.0, ZG + 0.1, &mut rng, 4.0)]);
    }
    let parts = vec![base, floor, door_frame(cfg), frieze(cfg), guardians(cfg), sun_disc(cfg), path_and_offerings(cfg, &mut rng)];
    Ok(Built { pieces: vec![("tomb", union(&parts)), ("door", door(cfg))], info: Vec::new() })
}

/// Gravel plate and the rock face across the back half as one SDF mesh, clipped to the 2x2 footprint.
fn ground_and_rock(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let (crag_, grav) = (crag(seed), gravel(cfg, seed + 10));
    let a = 2.1;
    let e = G - 0.6;
    let top = 52.0;
    let mut ops = vec![
        add(Displace(Cuboid(v(0.0, 0.0, (ZG - 0.3) / 2.0), v(e + 1.0, e + 1.0, (ZG - 0.3) / 2.0), 0.0, M3::ID), grav, 0.5), 0.0),
        add(Cuboid(v(0.0, 0.0, 0.6), v(e + 1.0, e + 1.0, 0.6), 0.0, M3::ID), 0.0),
        add(Displace(Cuboid(v(0.0, 12.0, top / 2.0), v(e - 1.0, 11.0, top / 2.0), 2.0, M3::ID), crag_.clone(), a), 1.5),
    ];
    // skyline crags
    for k in 0..5 {
        let x = -16.0 + k as f64 * 8.0 + rng.uniform(-2.0, 2.0);
        ops.push(add(
            Displace(
                Ellipsoid(
                    v(x, rng.uniform(9.0, 13.0), top - 1.0),
                    v(rng.uniform(5.0, 6.5), rng.uniform(5.5, 7.5), rng.uniform(5.0, 8.0)),
                    rot(rng.uniform(-12.0, 12.0), rng.uniform(-15.0, 15.0), 0.0),
                ),
                crag_.clone(),
                a,
            ),
            2.0,
        ));
    }
    // rock shoulders either side of the facade
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Ellipsoid(v(sx * 19.0, 2.0, 16.0), v(6.0, 5.0, 17.0), M3::ID), crag_.clone(), a), 2.5));
    }
    for [c, r] in
        [[[-21.0, -3.0, 2.0], [2.8, 2.4, 3.0]], [[17.0, -5.0, 2.0], [2.4, 2.0, 2.6]], [[-9.0, -18.0, 1.8], [1.8, 1.6, 2.0]]]
    {
        ops.push(add(Displace(Ellipsoid(V3(c), V3(r), rot(0.0, 0.0, rng.uniform(-30.0, 30.0))), crag_.clone(), a), 1.0));
    }
    let m = solid(Field::from_ops(&ops, cfg.vox(0.3), 0.8));
    &m ^ &bx(-e, e, -e, e, 0.0, 200.0)
}

/// Recess: flat facade plane at YF, sloping back at 45 degrees above Z2 so the crag prints.
fn facade_cut() -> Manifold {
    hull(&[bx(-XF, XF, -30.0, YF, ZG - 0.2, Z2), bx(-XF - 0.01, XF + 0.01, -30.0, YF - 6.0, ZG - 0.2, Z2 + 6.0)])
}

fn niche_cut(cfg: &Cfg, x: f64) -> Manifold {
    union(&[
        bx(x - NW, x + NW, YF - 1.0, YF + 3.0, ZG + 1.8, ZG + 24.0),
        cyl_y(x, ZG + 24.0, NW, YF - 1.0, YF + 3.0, cfg.seg(48)),
    ])
}

/// Two carved posts, a carved lintel stone and a threshold slab.
fn door_frame(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let pw = 3.6;
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(s * DW / 2.0, s * (DW / 2.0 + pw));
        let mut post = bx(xa, xb, YF - 1.0, YF + 0.3, ZG, ZF);
        if cfg.fdm {
            post = diff(&post, &post_carving(cfg, xa, xb, ZG + 2.0, ZF - 0.5, YF - 1.0));
        } else {
            post = diff(&post, &[bx(xa + 0.6, xb - 0.6, YF - 2.0, YF - 1.0 + 0.4, ZG + 0.6, ZF - 0.6)]);
        }
        parts.push(post);
    }
    let (x0, x1) = (-DW / 2.0 - 5.2, DW / 2.0 + 5.2);
    let yl = YF - 2.1;
    let mut lint =
        hull(&[bx(x0, x1, YF - 1.5, YF + 0.3, ZF, ZF + 5.0), bx(x0 + 0.6, x1 - 0.6, yl, YF + 0.3, ZF + 0.6, ZF + 4.4)]);
    if cfg.fdm {
        lint = diff(
            &lint,
            &arange(x0 + 1.6, x1 - 2.6, 3.0)
                .into_iter()
                .map(|x| bx(x, x + 1.6, yl - 0.7, yl + 0.6, ZF + 1.4, ZF + 3.6))
                .collect::<Vec<_>>(),
        );
    } else {
        lint = diff(&lint, &[rune_band(cfg, x0 + 1.0, x1 - 1.0, ZF + 0.6, ZF + 4.4, yl, 2.8)]);
    }
    let thr = bx(-DW / 2.0 - pw, DW / 2.0 + pw, YF - 3.0, YF + 0.3, ZG - 0.3, ZG + 1.0);
    union(&[parts, vec![lint, thr]].concat())
}

/// Proud carved band above the lintel with five sunk roundels, and the stepped cornice over it.
fn frieze(cfg: &Cfg) -> Manifold {
    let (xa, xb) = (-XF + 0.5, XF - 0.5);
    let (z0, z1) = (ZF + 6.5, ZF + 12.5);
    let yfc = YF - 0.9;
    let slab = bx(xa, xb, yfc, YF + 0.3, z0, z1);
    let mut cuts: Vec<Manifold> = Vec::new();
    let xs = [-2.0, -1.0, 0.0, 1.0, 2.0].into_iter().map(|k| (xa + xb) / 2.0 + k * 7.4).collect::<Vec<_>>();
    let zc = (z0 + z1) / 2.0;
    let mut band = band_cut(cfg, xa, xb, z0, z1, yfc, 3.6);
    if cfg.fdm {
        cuts.push(band.clone());
    } else {
        band = diff(
            &band,
            &xs.iter().copied().map(|x| bx(x - 2.2, x + 2.2, yfc - 2.0, yfc + 1.0, z0 - 1.0, z1 + 1.0)).collect::<Vec<_>>(),
        );
        cuts.push(band);
        for x in xs.iter().copied() {
            cuts.push(&cyl_y(x, zc, 1.6, yfc - 1.0, yfc + 0.4, 40) - &cyl_y(x, zc, 1.6 - 0.45, yfc - 2.0, yfc + 1.0, 40));
        }
    }
    let slab = diff(&slab, &cuts);
    let corn =
        hull(&[bx(xa, xb, yfc, YF + 0.3, z1, z1 + 0.01), bx(-XF - 0.3, XF + 0.3, YF - 2.3, YF + 0.3, ZF + 13.9, ZF + 15.0)]);
    union(&[slab, corn])
}

fn guardians(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * SX;
        out.push(statue(cfg, x, YF + 3.0, ZG));
        out.push(bx(x - 3.8, x + 3.8, YF - 2.6, YF + 0.3, ZG - 0.3, ZG + 1.8));
    }
    union(&out)
}

/// Raised roundel on the passage back wall with a rim groove and (resin) eight rays.
fn sun_disc(cfg: &Cfg) -> Manifold {
    let zd = ZG + 18.0;
    let (y0, y1) = (YP - 0.8, YP + 0.3);
    let disc = cyl_y(0.0, zd, 4.0, y0, y1, cfg.seg(64));
    let mut cut = vec![
        &cyl_y(0.0, zd, 3.4, y0 - 1.0, y0 + 0.4, cfg.seg(64))
            - &cyl_y(0.0, zd, 3.4 - cfg.pick(0.45, 0.6), y0 - 2.0, y0 + 1.0, cfg.seg(64)),
    ];
    if !cfg.fdm {
        for k in 0..8 {
            let ray = bx(-0.28, 0.28, y0 - 1.0, y0 + 0.4, 1.3, 2.9).rotate(0.0, 45.0 * k as f64, 0.0);
            cut.push(ray.translate(0.0, 0.0, zd));
        }
    }
    let disc = diff(&disc, &cut);
    let boss = cyl_y(0.0, zd, 0.9, y0 - 0.3, y0 + 0.1, 24);
    union(&[disc, boss])
}

fn path_and_offerings(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = G - 0.6;
    let zt = ZG + cfg.pick(0.4, 0.9);
    let mut slab = bx(-8.0, 8.0, -e, YF - 2.5, ZG - 0.4, zt);
    if !cfg.fdm {
        slab = diff(&slab, &[flags(-8.0, 8.0, -e, YF - 3.0, zt, rng, 4.6)]);
    }
    let bowl = cone(-3.0, -8.0, zt - 0.1, 1.6, 1.7, 1.1, cfg.seg(32));
    let bowl = &bowl - &cone(-3.0, -8.0, zt + 0.4, 1.6 - cfg.fdm_min(0.6, 0.8), 1.7 - cfg.fdm_min(0.6, 0.8), 1.0, cfg.seg(32));
    let rc = cfg.fdm_min(0.6, 0.7);
    let candle = union(&[cyl(3.4, -6.5, zt - 0.1, 1.1, 0.5, cfg.seg(24)), cyl(3.4, -6.5, zt + 0.3, rc, 1.8, cfg.seg(20))]);
    union(&[slab, bowl, candle])
}

/// Sealed stone door, one body, seated in the opening with CLEAR each side.
fn door(cfg: &Cfg) -> Manifold {
    let hw = DW / 2.0 - CLEAR;
    let (yb, yt) = (YF - 0.6, YF + 1.8);
    let z0 = ZG + 1.1;
    let z1 = ZF - CLEAR;
    let h = z1 - z0;
    let ch = 0.6;
    let body = union(&[
        hull(&[bx(-hw + ch, hw - ch, yb + ch, yt - ch, z0, z0 + 0.01), bx(-hw, hw, yb, yt, z0 + ch, z0 + ch + 0.01)]),
        bx(-hw, hw, yb, yt, z0 + ch, z1),
    ]);
    let bw = 1.6;
    let border =
        &bx(-hw, hw, yb - 0.6, yb + 0.1, z0 + 0.6, z1) - &bx(-hw + bw, hw - bw, yb - 1.0, yb + 1.0, z0 + 0.6 + bw, z1 - bw);
    let zr = z0 + h * 0.72;
    let gw = cfg.fdm_min(0.45, 0.6);
    let groove =
        &cyl_y(0.0, zr, 3.6, yb - 1.0, yb + 0.4, cfg.seg(48)) - &cyl_y(0.0, zr, 3.6 - gw, yb - 2.0, yb + 1.0, cfg.seg(48));
    let la = 1.7;
    let loz = bx(-la / 2.0, la / 2.0, yb - 1.0, yb + 0.4, -la / 2.0, la / 2.0).rotate(0.0, 45.0, 0.0).translate(0.0, 0.0, zr);
    let body = diff(&(&body + &border), &[groove, loz]);
    let rw = cfg.fdm_min(0.6, 1.0);
    let mut pulls: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let (x, z) = (sx * 3.2, z0 + DH * 0.45);
        let ring = &cyl_y(x, z, 1.8, yb - 0.6, yb + 0.4, cfg.seg(32)) - &cyl_y(x, z, 1.8 - rw, yb - 2.0, yb + 2.0, cfg.seg(32));
        let boss = cyl_y(x, z + 1.8 - rw / 2.0, 1.0, yb - 0.6, yb + 0.4, cfg.seg(20));
        pulls.extend([ring, boss]);
    }
    let mut out = union(&[vec![body], pulls].concat());
    // small piece: refine flat faces so the mesh meets the triangle floor
    for l in [2.0, 1.4, 1.0, 0.7] {
        if out.num_tri() >= 3000 {
            break;
        }
        out = out.refine_to_length(l);
    }
    out
}
