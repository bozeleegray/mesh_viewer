//! Mountain Stone Town (#167): Stone Arch Bridge (`mtn_stone_bridge`, #173).
//!
//! A single-arch dressed-stone bridge over a chasm, 3x1 squares, laid along X. One print:
//!
//!     bridge - two craggy rock outcrops (one under each end, falling steeply into the chasm) carrying
//!              ashlar end abutments; a segmental arch of radial voussoirs with a proud, carved
//!              keystone springs from them, its soffit jointed in staggered barrel courses. Ashlar
//!              spandrels rise to a projecting string course carved with a chevron band; above it a
//!              flagstone deck runs between two parapets with weep holes at deck level, capped with
//!              jointed, weathered coping, and ends in four terminal piers with pyramid caps.
//!
//! The deck is flat and level with the top of the outcrops' cliff edges in a chasm layout, so it butts
//! against rock-face or cliff-top pieces at each end. Frame: front = -Y, x along the bridge, z up.
//! Everything stays inside the 76.2 x 25.4 mm footprint.
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::mountain::rune_band;
use crate::kits::village::{arange, bx, cyl_y, diff, hull, prism_on, solid, union, G};
use crate::kits::village_terrain::crag;
use crate::kits::village_walls::stone_texture;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Field, Op};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// masonry end faces (quoins stand 0.5 proud of them)
const XE: f64 = 37.4;
/// spandrel / parapet outer faces
const WY: f64 = 11.6;
/// bottom of the masonry (bedded into the rock)
const ZB: f64 = 3.0;
/// deck top
const ZD: f64 = 30.0;
/// arch center (below the springing: a segmental arch)
const ZC: f64 = 6.01;
const R: f64 = 16.49;
/// abutment inner faces and springing line
const ZS: f64 = 10.0;
/// abutment inner faces and springing line
const XS: f64 = 16.0;
/// voussoir ring depth
const VD: f64 = 4.2;
/// springing angle above the arch center's horizontal
const PHI: f64 = 0.244390341383;
/// prism: profile in XZ, extruded along Y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
/// prism: profile in YZ, extruded along X
const YZ: M3 = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]);
/// terminal pier length along X
const PX: f64 = 5.0;
/// parapet inner faces: 19.2 mm clear deck between them
const PY: f64 = 9.6;
/// parapet top (coping sits on it)
const ZP: f64 = 41.0;
/// footprint half-width
const EY: f64 = 12.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 173;
    let mut rng = Rng::new(seed as u64);
    // masonry core: abutments and spandrels in one block, the arch opening cut through it
    let core = bx(-XE, XE, -WY, WY, ZB, ZD);
    // ashlar on both long faces and both end faces, kept clear of the voussoir ring
    let ring_clear = &arch_void(cfg, VD + 0.35, 20.0) + &bx(-2.6, 2.6, -30.0, 30.0, ZC + R, ZC + R + VD + 2.2);
    let mut tex: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let t = stone_texture(
            2.0 * XE,
            ZB,
            ZD - 2.6,
            &mut rng,
            i64::from(s > 0.0),
            [3.0, 3.8],
            [4.0, 7.5],
            cfg.pick(0.35, 0.7),
            [0.15, 0.4],
            !cfg.fdm,
            0.0,
        );
        let t = if s < 0.0 { t.translate(0.0, -WY, 0.0) } else { t.rotate(0.0, 0.0, 180.0).translate(0.0, WY, 0.0) };
        tex.push(diff(&t, &[ring_clear.clone()]));
        let e = stone_texture(
            2.0 * WY,
            ZB,
            ZD - 2.6,
            &mut rng,
            i64::from(s > 0.0),
            [3.0, 3.8],
            [4.0, 7.5],
            cfg.pick(0.35, 0.7),
            [0.15, 0.4],
            false,
            0.0,
        );
        let e = if s < 0.0 {
            e.rotate(0.0, 0.0, -90.0).translate(-XE, 0.0, 0.0)
        } else {
            e.rotate(0.0, 0.0, 90.0).translate(XE, 0.0, 0.0)
        };
        tex.push(e);
    }
    let (ring, key_cuts, joints) = voussoirs(cfg, &mut Rng::new((seed + 1) as u64));
    let masonry = diff(&union(&[vec![core], tex].concat()), &[arch_void(cfg, 0.0, 20.0)]);
    let mut masonry = union(&[masonry, ring]);
    // soffit joints read only on resin; on FDM they leave slivers between grooves
    if !cfg.fdm {
        masonry = diff(&masonry, &[soffit_joints(cfg, &joints, &mut Rng::new((seed + 2) as u64)), key_cuts].concat());
    }
    // deck level: string course, parapets, coping, terminal piers
    let (sc, sc_cuts) = string_course(cfg, &mut Rng::new((seed + 3) as u64));
    let par = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(-XE + PX - 0.1, XE - PX + 0.1, if s > 0.0 { s * PY } else { -WY }, if s > 0.0 { WY } else { -PY }, ZD - 0.5, ZP)
        })
        .collect::<Vec<_>>();
    let cop = [-1.0, 1.0].into_iter().map(|s| coping(s)).collect::<Vec<_>>();
    let mut cop_cuts: Vec<Manifold> = Vec::new();
    if !cfg.fdm {
        let mut crng = Rng::new((seed + 4) as u64);
        let mut x = -XE + PX + crng.uniform(4.0, 6.0);
        while x < XE - PX - 3.0 {
            for s in [-1.0, 1.0] {
                cop_cuts.push(bx(x - 0.2, x + 0.2, s * (PY + WY) / 2.0 - 2.0, s * (PY + WY) / 2.0 + 2.0, ZP + 0.6, ZP + 4.0));
            }
            x += crng.uniform(6.0, 8.0);
        }
    }
    let piers = {
        let mut list = Vec::new();
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                list.push(terminal_pier(
                    cfg,
                    sx as f64,
                    sy as f64,
                    &mut Rng::new((seed + 10 + 2 * i64::from(sx > 0) + i64::from(sy > 0)) as u64),
                ));
            }
        }
        list
    };
    let upper = union(
        &[vec![sc], par, parapet_faces(cfg, &mut Rng::new((seed + 5) as u64)), vec![diff(&union(&cop), &cop_cuts)], piers]
            .concat(),
    );
    let bridge = union(&[masonry, upper]);
    let bridge = diff(&bridge, &[sc_cuts, deck_joints(cfg, &mut Rng::new((seed + 6) as u64)), weep_holes(cfg)].concat());
    // rock outcrops under both ends
    let bridge = union(&[bridge, rock(cfg, seed + 7)]);
    Ok(Built { pieces: vec![("bridge", bridge)], info: Vec::new() })
}

/// The opening under the arch: the segmental intrados above the springing and the straight
/// abutment faces below it, grown outward by r_grow (radially and sideways).
fn arch_void(cfg: &Cfg, r_grow: f64, y: f64) -> Manifold {
    let up = &cyl_y(0.0, ZC, R + r_grow, -y, y, cfg.seg(160)) ^ &bx(-60.0, 60.0, -y, y, ZS, 80.0);
    let low = bx(-XS - r_grow, XS + r_grow, -y, y, -5.0, ZS + 0.01);
    &up + &low
}

/// Arch segment between angles a0..a1 (radians, from +X) and radii r0..r1, extruded y0..y1.
fn wedge(a0: f64, a1: f64, r0: f64, r1: f64, y0: f64, y1: f64) -> Manifold {
    let n = (((a1 - a0).to_degrees() / 3.0) as i64 + 1).max(2) as usize;
    let outer = linspace(a0, a1, n).map(|a| [r1 * a.cos(), ZC + r1 * a.sin()]).collect::<Vec<_>>();
    let inner = linspace(a1, a0, n).map(|a| [r0 * a.cos(), ZC + r0 * a.sin()]).collect::<Vec<_>>();
    prism_on(&[outer, inner].concat(), y0, y1, XZ, V3::splat(0.0))
}

/// Radial voussoirs proud of both faces, an odd number so a keystone sits at the crown; the
/// keystone is taller (it rises into the spandrel) and stands further out, with a carved lozenge.
/// Returns (ring stones, keystone carving cutters, joint angles).
fn voussoirs(cfg: &Cfg, rng: &mut Rng) -> (Manifold, Vec<Manifold>, Vec<f64>) {
    let span = PI - 2.0 * PHI;
    let n = 13;
    let da = span / n as f64;
    // joint width at the intrados (radians)
    let gap = 0.42 / R;
    let (mut stones, mut cuts) = (Vec::new(), Vec::new());
    let joints = (1..n).map(|k| PHI + k as f64 * da).collect::<Vec<_>>();
    for k in 0..n {
        let (a0, a1) = (PHI + k as f64 * da, PHI + (k as f64 + 1.0) * da);
        let key = k == n / 2;
        let r1 = R + VD + (if key { 1.6 } else { rng.uniform(-0.25, 0.25) });
        let p = if key { 1.0 } else { rng.uniform(0.55, 0.75) };
        for s in [-1.0, 1.0] {
            let [y0, y1] = if s < 0.0 { [-WY - p, -WY + 0.3] } else { [WY - 0.3, WY + p] };
            // beveled face: the outermost 0.3 mm stepped in round the edges
            let face = wedge(
                a0 + gap / 2.0 + 0.25 / R,
                a1 - gap / 2.0 - 0.25 / R,
                R + 0.25,
                r1 - 0.25,
                (if s < 0.0 { [y0, y0 + 0.3] } else { [y1 - 0.3, y1] })[0],
                (if s < 0.0 { [y0, y0 + 0.3] } else { [y1 - 0.3, y1] })[1],
            );
            let body = wedge(
                a0 + gap / 2.0,
                a1 - gap / 2.0,
                R - 0.01,
                r1,
                (if s < 0.0 { [y0 + 0.3, y1] } else { [y0, y1 - 0.3] })[0],
                (if s < 0.0 { [y0 + 0.3, y1] } else { [y0, y1 - 0.3] })[1],
            );
            stones.push(&body + &face);
            // incised lozenge on the keystone face
            if key && !cfg.fdm {
                let zc = ZC + R + (VD + 1.6) / 2.0;
                let (g, dep) = (0.4, 0.35);
                let yf = if s < 0.0 { y0 } else { y1 };
                let [ya, yb] = if s < 0.0 { [yf - 0.5, yf + dep] } else { [yf - dep, yf + 0.5] };
                let sq = |h: f64| bx(-h, h, ya, yb, -h, h);
                cuts.push((&sq(1.5) - &sq(1.5 - g)).rotate(0.0, 45.0, 0.0).translate(0.0, 0.0, zc));
            }
        }
    }
    (union(&stones), cuts, joints)
}

/// Cutters for the soffit (the underside of the arch barrel): radial joints running through
/// the barrel at each voussoir joint, and staggered circumferential joints between them so the
/// barrel reads as coursed stones.
fn soffit_joints(cfg: &Cfg, joints: &[f64], rng: &mut Rng) -> Vec<Manifold> {
    let (g, dep) = (cfg.pick(0.4, 0.8), cfg.pick(0.35, 0.5));
    let mut cuts: Vec<Manifold> = Vec::new();
    for a in joints.iter().copied() {
        let c = bx(R - 1.0, R + dep, -WY + 0.6, WY - 0.6, -g / 2.0, g / 2.0).rotate(0.0, -a.to_degrees(), 0.0);
        cuts.push(c.translate(0.0, 0.0, ZC));
    }
    let edges = [vec![PHI], joints.to_vec(), vec![PI - PHI]].concat();
    for k in 0..edges.len() - 1 {
        let (a0, a1) = (edges[k] + 0.02, edges[k + 1] - 0.02);
        let off = rng.uniform(0.0, 2.0) + modulo(k as f64, 2.0) * 2.6;
        for y in arange(-WY + 3.0 + off, WY - 2.0, 5.2) {
            cuts.push(wedge(a0, a1, R - 1.0, R + dep, y - g / 2.0, y + g / 2.0));
        }
    }
    cuts
}

/// Projecting band on both faces just under the deck, 45-degree weathered underside, its face
/// carved with the chevron band (resin) and jointed into blocks.
fn string_course(cfg: &Cfg, rng: &mut Rng) -> (Manifold, Vec<Manifold>) {
    let (z0, z1) = (ZD - 2.6, ZD - 0.2);
    let out = 0.7;
    let (mut parts, mut cuts) = (Vec::new(), Vec::new());
    for s in [-1.0, 1.0] {
        let prof = vec![[s * (WY - 0.3), z0 - out], [s * (WY + out), z0], [s * (WY + out), z1], [s * (WY - 0.3), z1]];
        parts.push(prism_on(&prof, -XE, XE, YZ, V3::splat(0.0)));
        if !cfg.fdm {
            let rb = rune_band(cfg, -XE + 6.5, XE - 6.5, z0 + 0.05, z1 - 0.05, 0.0, 2.8);
            let rb = if s < 0.0 {
                rb.translate(0.0, -(WY + out), 0.0)
            } else {
                rb.rotate(0.0, 0.0, 180.0).translate(0.0, WY + out, 0.0)
            };
            cuts.push(rb);
        }
        let mut x = -XE + rng.uniform(5.0, 8.0);
        while x < XE - 4.0 && !cfg.fdm {
            cuts.push(bx(x - 0.2, x + 0.2, s * (WY + out) - 0.45, s * (WY + out) + 0.45, z0 - out - 1.0, z1 + 0.1));
            x += rng.uniform(7.0, 10.0);
        }
    }
    (union(&parts), cuts)
}

/// Weathered coping along one parapet: overhangs both faces on 45-degree undersides, its top
/// falling either way from a central arris.
fn coping(s: f64) -> Manifold {
    let ym = s * (PY + WY) / 2.0;
    let (a, b) = (s * PY, s * WY);
    let o = 0.45 * s;
    let prof =
        vec![[a, ZP - 0.45], [b, ZP - 0.45], [b + o, ZP], [b + o, ZP + 1.4], [ym, ZP + 2.3], [a - o, ZP + 1.4], [a - o, ZP]];
    prism_on(&prof, -XE + PX, XE - PX, YZ, V3::splat(0.0))
}

/// Square terminal pier at one corner of the deck: plinth course, a shaft with a carved band
/// on the face toward the deck, a projecting cap course and a low pyramid cap.
fn terminal_pier(cfg: &Cfg, sx: f64, sy: f64, rng: &mut Rng) -> Manifold {
    let [x0, x1] = if sx > 0.0 { [XE - PX, XE] } else { [-XE, -XE + PX] };
    let [y0, y1] = if sy > 0.0 { [PY - 0.8, WY + 0.3] } else { [-WY - 0.3, -PY + 0.8] };
    let zt = ZP + 3.4;
    let shaft = bx(x0, x1, y0, y1, ZD - 2.6, zt);
    let o = 0.4;
    let capc = hull(&[
        bx(x0 + 0.2, x1 - 0.2, y0 + 0.2, y1 - 0.2, zt - 0.4, zt - 0.39),
        bx(
            x0 - (if sx < 0.0 { o } else { 0.0 }),
            x1 + (if sx > 0.0 { o } else { 0.0 }),
            y0 - (if sy < 0.0 { o } else { 0.0 }),
            y1 + (if sy > 0.0 { o } else { 0.0 }),
            zt + 0.4,
            zt + 1.4,
        ),
    ]);
    let pyr = hull(&[
        bx(x0, x1, y0, y1, zt + 1.39, zt + 1.4),
        bx((x0 + x1) / 2.0 - 0.5, (x0 + x1) / 2.0 + 0.5, (y0 + y1) / 2.0 - 0.5, (y0 + y1) / 2.0 + 0.5, zt + 4.0, zt + 4.01),
    ]);
    let plinth = hull(&[
        bx(x0, x1, y0 - 0.4 * (sy > 0.0) as i64 as f64, y1 + 0.4 * (sy < 0.0) as i64 as f64, ZD, ZD + 2.0),
        bx(x0, x1, y0, y1, ZD + 2.4, ZD + 2.41),
    ]);
    let mut pier = union(&[shaft, capc, pyr, plinth]);
    // chevron band across the shaft's deck-facing face, and a joint line splitting the shaft
    if !cfg.fdm {
        let xc = (x0 + x1) / 2.0;
        let rb = rune_band(cfg, -PX / 2.0 + 0.1, PX / 2.0 - 0.1, ZD + 6.0, ZD + 9.0, 0.0, 2.2);
        let yf = if sy > 0.0 { y0 } else { y1 };
        let rb = if sy > 0.0 { rb.translate(xc, yf, 0.0) } else { rb.rotate(0.0, 0.0, 180.0).translate(xc, yf, 0.0) };
        let jz = ZD + rng.uniform(4.0, 5.0);
        let j2 = ZD + rng.uniform(11.5, 12.5);
        let joints = [jz, j2]
            .into_iter()
            .map(|z| {
                &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, z - 0.2, z + 0.2)
                    - &bx(x0 + 0.35, x1 - 0.35, y0 + 0.35, y1 - 0.35, 0.0, 80.0)
            })
            .collect::<Vec<_>>();
        pier = diff(&pier, &[vec![rb], joints].concat());
    }
    pier
}

/// Ashlar on the four parapet faces (outer faces continue the spandrel stonework).
fn parapet_faces(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let l = 2.0 * (XE - PX);
    let mut out: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for inner in [false, true] {
            let t = stone_texture(
                l,
                ZD,
                ZP - 0.45,
                rng,
                i64::from(inner),
                [3.0, 3.8],
                [4.0, 7.5],
                cfg.pick(0.35, 0.7),
                [0.12, 0.3],
                false,
                0.0,
            );
            // facing -Y
            if (s < 0.0) != inner {
                let y = if s < 0.0 { -WY } else { PY };
                out.push(t.translate(0.0, y, 0.0));
            } else {
                let y = if s > 0.0 { WY } else { -PY };
                out.push(t.rotate(0.0, 0.0, 180.0).translate(0.0, y, 0.0));
            }
        }
    }
    out
}

/// Flagstone joints cut into the deck between the parapets: courses across the bridge with
/// staggered splits, so the flags vary in size.
fn deck_joints(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (g, dep) = (cfg.pick(0.4, 0.8), cfg.pick(0.35, 0.5));
    let mut cuts: Vec<Manifold> = Vec::new();
    let mut x = -XE;
    while x < XE - 2.0 {
        let w = rng.uniform(3.8, 5.6);
        let xb = (x + w).min(XE);
        if x > -XE {
            cuts.push(bx(x - g / 2.0, x + g / 2.0, -PY - 0.1, PY + 0.1, ZD - dep, ZD + 1.0));
        }
        let mut y = -PY + rng.uniform(3.5, 8.5);
        // FDM: whole-width flags only
        while y < PY - 3.0 && !cfg.fdm {
            cuts.push(bx(x, xb, y - g / 2.0, y + g / 2.0, ZD - dep, ZD + 1.0));
            y += rng.uniform(5.0, 9.0);
        }
        x = xb;
    }
    cuts
}

/// Small drain openings through the foot of both parapets either side of the crown.
fn weep_holes(cfg: &Cfg) -> Vec<Manifold> {
    let (w, h) = (cfg.pick(1.6, 2.0), cfg.pick(1.2, 1.6));
    {
        let mut list = Vec::new();
        for x in [-12.0, 12.0] {
            for s in [-1.0, 1.0] {
                list.push(if s > 0.0 {
                    bx(x - w / 2.0, x + w / 2.0, s * (PY - 0.5), s * (WY + 0.5), ZD - 0.01, ZD + h)
                } else {
                    bx(x - w / 2.0, x + w / 2.0, -WY - 0.5, -PY + 0.5, ZD - 0.01, ZD + h)
                });
            }
        }
        list
    }
}

/// Two craggy outcrops, one under each end: a low ledge running into the chasm under the
/// springing, a higher shoulder further out and a crag rising against the end face, with a few
/// boulders at their feet. One SDF mesh, clipped to the footprint.
fn rock(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let crag_ = crag(seed);
    let a = 2.0;
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        ops.push(add(Displace(Cuboid(v(s * 27.0, 0.0, 3.0), v(11.5, 11.2, 3.0), 1.5, M3::ID), crag_.clone(), a), 2.0));
        ops.push(add(Displace(Cuboid(v(s * 31.0, 0.0, 7.0), v(7.5, 10.8, 7.0), 2.5, M3::ID), crag_.clone(), a), 2.5));
        ops.push(add(
            Displace(
                Ellipsoid(v(s * 35.5, rng.uniform(-2.0, 2.0), 11.0), v(5.0, 12.5, 11.0), rot(0.0, s * 10.0, 0.0)),
                crag_.clone(),
                a,
            ),
            2.5,
        ));
        // crag lumps along both faces and the chasm edge, at varied heights
        for _ in 0..7 {
            let x = s * rng.uniform(16.5, 36.0);
            let sy = rng.choice(&[-1.0, 1.0]);
            let zc = rng.uniform(3.0, 4.0 + 10.0 * (x.abs() - 16.0) / 20.0);
            let c = [x, sy * rng.uniform(8.5, 10.5), zc];
            ops.push(add(
                Displace(
                    Ellipsoid(
                        V3(c),
                        v(rng.uniform(3.0, 4.5), rng.uniform(2.5, 3.5), rng.uniform(3.0, 5.0)),
                        rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0)),
                    ),
                    crag_.clone(),
                    a,
                ),
                1.5,
            ));
        }
        // a fallen boulder at the foot of each chasm face
        for sy in [-1.0, 1.0] {
            let c = [s * rng.uniform(15.0, 17.5), sy * rng.uniform(6.0, 9.5), 1.8];
            ops.push(add(
                Displace(Ellipsoid(V3(c), v(2.4, 2.2, 2.2), rot(0.0, 0.0, rng.uniform(-30.0, 30.0))), crag_.clone(), a),
                1.0,
            ));
        }
    }
    let m = solid(Field::from_ops(&ops, cfg.vox(0.3), 0.8));
    let m = &m ^ &bx(-1.5 * G + 0.05, 1.5 * G - 0.05, -EY + 0.05, EY - 0.05, 0.0, ZD - 3.0);
    // keep the springing clear
    &m - &(&arch_void(cfg, 0.0, 20.0) ^ &bx(-60.0, 60.0, -30.0, 30.0, ZS - 1.0, 80.0))
}
