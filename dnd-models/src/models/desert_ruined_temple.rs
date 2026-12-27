//! Desert Oasis Town (#272): Ruined Desert Temple (`desert_ruined_temple`, #291).
//!
//! A partly buried temple ruin, 2x2 squares (50.8 x 50.8 mm), one print (solid scenery):
//!
//!     ruin - wind-rippled sand plate. A sandstone platform (two front steps) carries the stumps of a
//!            columned hall: eight drum-jointed columns in two rows, some standing to their capitals with
//!            an architrave block still spanning one pair, the rest broken off at jagged, sloping
//!            fractures. At the back, a battered sandstone wall with a doorway under a cracked lintel,
//!            its broken top stepping down toward the left; either side of the door a recessed panel
//!            with an original carved relief (a sun disc borne on spread wings; a serpent coiled
//!            under a crescent) and a zig-zag frieze above. An obelisk with a pyramidion stands
//!            slightly askew on its plinth at the front right, carved down each face with a column of
//!            original signs (discs and triangles only in FDM). A toppled column lies in drums in the sand at the front left. Sand drifts
//!            bank against the wall and pour over the platform, burying column bases and the steps.
//!
//! Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
use crate::geom::{linspace, v, V3};
use crate::kits::capital::relief;
use crate::kits::desert::sand_base;
use crate::kits::mountain::face_xf;
use crate::kits::village::{arange, at, bx, cone, cyl, cylinder, diff, hull, linspace_open, relief_slab, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half size
const H: f64 = 25.4;
const PX0: f64 = -21.0;
const PX1: f64 = 21.0;
const PY0: f64 = -12.0;
const PY1: f64 = 21.0;
/// sand plate top
const PH: f64 = 2.0;
/// platform top
const ZP: f64 = 5.2;
/// back wall
const WY0: f64 = 15.0;
/// back wall
const WY1: f64 = 19.5;
const SIGNS: [&str; 5] = ["disc", "tri", "bar", "eye", "wave"];
/// column radius
const CR: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(291);
    let mut parts = vec![
        sand_base(cfg, H, &mut rng, 3.4),
        platform(cfg),
        back_wall(cfg, &mut rng),
        obelisk(cfg, 17.0, -18.0, &mut rng),
        fallen_column(cfg),
    ];
    // x, y and the height of the break (0: whole)
    let tops = vec![
        [-15.0, -5.0, 9.0],
        [-6.0, -5.0, 18.0],
        [6.0, -5.0, 6.0],
        [15.0, -5.0, 13.0],
        [-15.0, 6.0, 12.0],
        [-6.0, 6.0, 22.0],
        [6.0, 6.0, 0.0],
        [15.0, 6.0, 0.0],
    ];
    let zcap = ZP + 26.0;
    for [x, y, t] in tops.iter().copied() {
        parts.push(column(cfg, x, y, ZP, if t > 0.0 { ZP + t } else { zcap }, &mut rng, t > 0.0));
        if t > 0.0 {
            parts.extend(chips(x, y, ZP, &mut rng, 3, 3.6));
        }
    }
    // architrave still spanning the standing pair, with a carved band
    let ar = bx(4.0 - 1.0, 17.0 + 1.0, 6.0 - 2.6, 6.0 + 2.6, zcap + 2.59, zcap + 5.4);
    let ar = diff(&ar, &[bx(2.0, 19.0, 6.0 - 3.0, 6.0 - 2.2, zcap + 3.6, zcap + 3.6 + cfg.pick(0.4, 0.6))]);
    let ar = diff(&ar, &[halfspace_cut(v(3.0, 6.0, zcap + 4.0), v(-0.8, 0.0, 1.0), 80.0)]);
    parts.push(ar);
    // sand drifts
    parts.extend([
        drift(cfg, -20.0, 16.0, 13.0, 9.0, 8.5, 20.0),
        drift(cfg, -14.0, 4.0, 9.0, 7.0, 6.2, -10.0),
        drift(cfg, 19.0, 12.0, 8.0, 12.0, 6.0, 0.0),
        drift(cfg, 0.0, -16.0, 10.0, 4.0, 3.8, 0.0),
        drift(cfg, -6.0, -22.0, 12.0, 4.0, 3.0, 0.0),
        drift(cfg, 17.0, -18.0, 7.0, 6.0, 3.6, 0.0),
        drift(cfg, 6.0, WY0 - 2.0, 9.0, 3.5, 6.0, 0.0),
    ]);
    Ok(Built { pieces: vec![("ruin", union(&parts))], info: Vec::new() })
}

fn platform(cfg: &Cfg) -> Manifold {
    let top = bx(PX0, PX1, PY0, PY1, PH - 0.3, ZP);
    let steps = vec![bx(PX0 + 2.0, PX1 - 2.0, PY0 - 3.2, PY0 + 0.01, PH - 0.3, PH + 1.6)];
    let gw = cfg.pick(0.35, 0.55);
    // paving joints on the platform top, with a couple of cracked slabs
    let mut cuts: Vec<Manifold> = Vec::new();
    for x in arange(PX0 + 5.2, PX1 - 2.0, 5.2) {
        cuts.push(bx(x - gw / 2.0, x + gw / 2.0, PY0 - 1.0, PY1 + 1.0, ZP - 0.4, ZP + 1.0));
    }
    for y in arange(PY0 + 5.0, PY1 - 2.0, 5.0) {
        cuts.push(bx(PX0 - 1.0, PX1 + 1.0, y - gw / 2.0, y + gw / 2.0, ZP - 0.4, ZP + 1.0));
    }
    for [x, y, a] in [[-9.0, -8.0, 30.0], [11.0, 2.0, -50.0]] {
        cuts.push(bx(-2.4, 2.4, -gw / 2.0, gw / 2.0, ZP - 0.4, ZP + 1.0).rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    let m = diff(&union(&[vec![top], steps].concat()), &cuts);
    // a few chips knocked out of the platform edge
    let mut chips = [-16.0, 8.0].into_iter().map(|x| sphere(1.6, 12).translate(x, PY0, ZP)).collect::<Vec<_>>();
    chips.push(sphere(1.8, 12).translate(PX1, -3.0, ZP));
    diff(&m, &chips)
}

/// Big box covering the half-space above the plane through p with normal n.
fn halfspace_cut(p: V3, n: V3, size: f64) -> Manifold {
    let n = n / n.len();
    let ax = n[0].hypot(n[1]).atan2(n[2]).to_degrees();
    let az = n[1].atan2(n[0]).to_degrees();
    let b = bx(-size, size, -size, size, 0.0, 2.0 * size).rotate(0.0, ax, 0.0).rotate(0.0, 0.0, az);
    at(&b, p)
}

/// Sun disc borne on two spread wings with three feather steps each.
fn sun_wings(u_: f64, zc: f64, p: f64) -> Manifold {
    let disc =
        relief(&linspace_open(0.0, 2.0 * PI, 20).map(|t| [u_ + 2.0 * t.cos(), zc + 2.0 * t.sin()]).collect::<Vec<_>>(), p, 0.3);
    let mut wings: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for (k, [dz, l]) in [[0.8, 4.4], [-0.4, 3.9], [-1.6, 3.2]].into_iter().enumerate() {
            let mut poly = vec![
                [u_ + s * 1.6, zc + dz + 0.9],
                [u_ + s * l, zc + dz + 0.3 + 0.5 * (2.0 - k as f64)],
                [u_ + s * l, zc + dz - 0.2],
                [u_ + s * 1.6, zc + dz - 0.1],
            ];
            if s < 0.0 {
                poly = poly.iter().rev().cloned().collect::<Vec<_>>();
            }
            wings.push(relief(&poly, p * 0.8, 0.3));
        }
    }
    union(&[vec![disc], wings].concat())
}

/// Serpent coiled in an S under a crescent moon.
fn serpent(cfg: &Cfg, u_: f64, zc: f64, p: f64) -> Manifold {
    let w = cfg.pick(0.8, 1.1);
    let mut parts: Vec<Manifold> = Vec::new();
    let pts = linspace(0.0, 3.6, 18).map(|t| [u_ + 3.0 * (t * 2.2).sin(), zc - 3.2 + t * 1.4]).collect::<Vec<_>>();
    for ([xa, za], [xb, zb]) in pts.windows(2).map(|w| (w[0], w[1])) {
        let (dx, dz) = (xb - xa, zb - za);
        let l = dx.hypot(dz);
        let (nx, nz) = (-dz / l * w / 2.0, dx / l * w / 2.0);
        parts.push(relief(&[[xa - nx, za - nz], [xb - nx, zb - nz], [xb + nx, zb + nz], [xa + nx, za + nz]], p, 0.3));
    }
    let [hx, hz] = pts[pts.len() - 1];
    parts.push(relief(
        &linspace_open(0.0, 2.0 * PI, 12).map(|t| [hx + 0.9 * t.cos(), hz + 0.7 * t.sin()]).collect::<Vec<_>>(),
        p,
        0.3,
    ));
    let out = linspace(-0.3, PI + 0.3, 12).map(|t| [u_ + 2.4 * t.cos(), zc + 3.6 + 2.4 * t.sin()]).collect::<Vec<_>>();
    let inn = linspace(PI + 0.3, -0.3, 12).map(|t| [u_ + 1.6 * t.cos(), zc + 4.2 + 1.6 * t.sin()]).collect::<Vec<_>>();
    parts.push(relief(&[out, inn].concat(), p, 0.3));
    union(&parts)
}

/// Weathering cutters (#610): small pits and larger spalls knocked off arrises, as spheres centerd
/// on the given surface points. Resin only: in FDM both leave rims below two extrusion lines.
fn pits_spalls(cfg: &Cfg, pts_pits: &[[f64; 3]], pts_spalls: &[[f64; 3]], rng: &mut Rng, rs: f64) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    if !cfg.fdm {
        for p in pts_pits.iter().copied() {
            out.push(at(&sphere(rng.uniform(0.3, 0.5), 8), V3(p)));
        }
        // FDM: no spalls (their rims measured thin)
        for p in pts_spalls.iter().copied() {
            let r = rng.uniform(1.0, 1.6) * rs;
            out.push(at(&sphere(1.0, 10).scale(r, r * rng.uniform(0.7, 1.0), r * rng.uniform(0.6, 0.9)), V3(p)));
        }
    }
    out
}

/// Bundle of three reeds (#610): stems fanning up from a tied base, each ending in a leaf tuft.
fn reeds(cfg: &Cfg, u_: f64, z0: f64, p: f64) -> Manifold {
    let w = cfg.pick(0.7, 1.0);
    // tie
    let mut parts =
        vec![relief(&[[u_ - 1.6, z0 + 0.4], [u_ + 1.6, z0 + 0.4], [u_ + 1.2, z0 + 1.6], [u_ - 1.2, z0 + 1.6]], p, 0.3)];
    for (k, ang) in [-14.0, 0.0, 14.0].into_iter().enumerate() {
        let a = f64::to_radians(ang);
        let (bx_, bz) = (u_ + (k as f64 - 1.0) * 0.9, z0 + 1.2);
        let (tx, tz) = (bx_ + 7.0 * a.sin(), bz + 7.0 * a.cos());
        let (nx, nz) = (a.cos() * w / 2.0, -a.sin() * w / 2.0);
        parts.push(relief(&[[bx_ - nx, bz - nz], [tx - nx, tz - nz], [tx + nx, tz + nz], [bx_ + nx, bz + nz]], p, 0.3));
        let tuft =
            vec![[tx, tz - 0.4], [tx - 1.4 + 1.6 * a.sin(), tz + 1.6], [tx, tz + 2.4], [tx + 1.4 + 1.6 * a.sin(), tz + 1.6]];
        parts.push(relief(&tuft, p, 0.3));
    }
    union(&parts)
}

/// Battered sandstone wall with a doorway, a cracked lintel, carved panels and a zig-zag frieze;
/// its top is broken away, stepping down to the left.
fn back_wall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (-19.0, 19.0);
    let zt = ZP + 24.0;
    let wall = hull(&[bx(x0, x1, WY0, WY1, ZP - 0.5, ZP + 0.01), bx(x0 + 0.6, x1 - 0.6, WY0 + 1.0, WY1, zt - 0.01, zt)]);
    // broken top: stepped notches on the left, a sloping break on the right corner
    let brk = vec![
        bx(x0 - 1.0, -8.0, WY0 - 1.0, WY1 + 1.0, ZP + 15.0, zt + 1.0),
        bx(x0 - 1.0, -14.0, WY0 - 1.0, WY1 + 1.0, ZP + 10.0, zt + 1.0),
        halfspace_cut(v(x1, WY0, zt - 5.0), v(0.7, 0.0, 1.0), 80.0),
    ];
    let door = bx(-4.5, 4.5, WY0 - 1.0, WY1 + 1.0, ZP - 0.1, ZP + 17.0);
    let wall = diff(&wall, &[brk.clone(), vec![door]].concat());
    // lintel with a diagonal crack, jamb blocks
    let lt = bx(-6.5, 6.5, WY0 - 0.6, WY1, ZP + 17.0, ZP + 20.0);
    let lt =
        diff(&lt, &[bx(-0.3, 0.3, WY0 - 2.0, WY1 + 2.0, ZP + 16.0, ZP + 21.0).rotate(0.0, 25.0, 0.0).translate(1.0, 0.0, 0.0)]);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                s * 4.5 - (if s > 0.0 { 1.2 } else { 0.0 }),
                s * 4.5 + (if s < 0.0 { 1.2 } else { 0.0 }),
                WY0 - cfg.pick(0.5, 0.9),
                WY1,
                ZP - 0.1,
                ZP + 17.0,
            )
        })
        .collect::<Vec<_>>();
    // recessed panels with reliefs (face-local on the front face of the wall, x along the face)
    // #610: deeper-cut in resin (was 0.5 mm) and 1.15x larger figures
    let p = cfg.pick(0.6, 0.7);
    let zc = ZP + 9.5;
    // frames stay 0.6 mm inside the battered corners
    let pw = 5.2;
    let fp = cfg.pick(0.4, 0.8);
    // open through the battered face
    let pan = [-12.0, 12.0].into_iter().map(|u_| bx(u_ - pw, u_ + pw, -2.5, 0.6, zc - 7.0, zc + 7.0)).collect::<Vec<_>>();
    let fw = cfg.pick(1.0, 1.2);
    let frames = [-12.0, 12.0]
        .into_iter()
        .map(|u_| {
            &bx(u_ - pw - fw, u_ + pw + fw, -fp, 0.3, zc - 7.0 - fw, zc + 7.0 + fw)
                - &bx(u_ - pw, u_ + pw, -2.0, 1.0, zc - 7.0, zc + 7.0)
        })
        .collect::<Vec<_>>();
    let fx = |m: &Manifold| face_xf(m, "front", x0, x1, WY0, WY1);
    // panels sunk 0.9 mm (was 0.5)
    let wall = diff(&wall, &pan.iter().map(|pn| fx(&pn.translate(0.0, 0.9, 0.0))).collect::<Vec<_>>());
    let big = |m: &Manifold, u_: f64, z: f64| m.translate(-u_, 0.0, -z).scale(1.15, 1.0, 1.15).translate(u_, 0.0, z);
    let carved = vec![
        fx(&big(&sun_wings(-12.0, zc + 1.0, p), -12.0, zc + 1.0).translate(0.0, 1.4, 0.0)),
        fx(&big(&serpent(cfg, 12.0, zc, p), 12.0, zc).translate(0.0, 1.4, 0.0)),
    ];
    // zig-zag frieze above the right panel (the left one has broken away)
    let mut zz: Vec<Manifold> = Vec::new();
    // frieze keeps the original depth
    let pf = cfg.pick(0.5, 0.7);
    for u_ in arange(4.0, 16.0, 2.4) {
        // solid teeth: the open chevrons are too fine
        if cfg.fdm {
            zz.push(relief(&[[u_, ZP + 21.0], [u_ + 1.2, ZP + 23.0], [u_ + 2.4, ZP + 21.0]], pf, 1.5));
        } else {
            zz.push(relief(
                &[
                    [u_, ZP + 21.0],
                    [u_ + 1.2, ZP + 23.0],
                    [u_ + 2.4, ZP + 21.0],
                    [u_ + 1.6, ZP + 21.0],
                    [u_ + 1.2, ZP + 21.8],
                    [u_ + 0.8, ZP + 21.0],
                ],
                pf,
                1.5,
            ));
        }
    }
    // the frames, reliefs and frieze break away with the wall top
    let mut out = vec![diff(
        &union(
            &[
                vec![wall, lt],
                jambs,
                frames.iter().map(|f| fx(f)).collect::<Vec<_>>(),
                carved,
                vec![fx(&union(&zz).translate(0.0, 0.6, 0.0))],
            ]
            .concat(),
        ),
        &brk,
    )];
    // #610 weathering: pits over the front face, spalls off the jambs, corners and broken top
    let pp = (0..26).map(|_| [rng.uniform(x0 + 1.0, x1 - 1.0), WY0 + 0.05, rng.uniform(ZP + 1.0, ZP + 14.0)]).collect::<Vec<_>>();
    let pp = pp
        .iter()
        .copied()
        .filter(|&q| q[0].abs() > 6.0 && ![-12.0, 12.0].into_iter().any(|u_| (q[0] - u_).abs() < pw + 1.8))
        .map(|q| q)
        .collect::<Vec<_>>();
    let sp = vec![
        [x0 + 0.3, WY0 + 0.3, ZP + 1.2],
        [x1 - 0.3, WY0 + 0.3, ZP + 1.4],
        [-8.0, WY0 + 0.8, ZP + 15.0],
        [-14.0, WY0 + 0.9, ZP + 10.0],
    ];
    out[0] = diff(&out[0], &pits_spalls(cfg, &pp, &sp, rng, 1.0));
    // back face (#610): a recessed panel with a carved reed-bundle relief, pits and a spalled corner
    let fb = |m: &Manifold| face_xf(m, "back", x0, x1, WY0, WY1);
    // u = -12: behind the full-height right wing
    let bpan = bx(-16.0, -8.0, -2.5, 0.6, ZP + 3.0, ZP + 13.0);
    out[0] = diff(&out[0], &[fb(&bpan.translate(0.0, 0.9, 0.0))]);
    out.push(fb(&reeds(cfg, -12.0, ZP + 3.0, p).translate(0.0, 1.4, 0.0)));
    let bp = (0..14).map(|_| [rng.uniform(x0 + 1.0, x1 - 1.0), WY1 - 0.05, rng.uniform(ZP + 1.0, ZP + 9.0)]).collect::<Vec<_>>();
    let bp = bp.iter().copied().filter(|&q| q[0].abs() > 5.5 && !(6.5 < q[0] && q[0] < 17.5)).map(|q| q).collect::<Vec<_>>();
    out[0] = diff(&out[0], &pits_spalls(cfg, &bp, &[[x1 - 0.4, WY1 - 0.3, ZP + 3.0], [x0 + 0.4, WY1 - 0.3, ZP + 7.0]], rng, 1.0));
    // rubble heap behind the wall: tumbled blocks half-buried
    for [x, y, a, sz] in [[11.0, 21.9, 15.0, 1.0], [14.6, 21.4, -25.0, 0.8], [12.8, 22.6, 40.0, 0.7], [-10.5, 21.9, -10.0, 0.9]] {
        out.push(
            bx(-2.2 * sz, 2.2 * sz, -1.5 * sz, 1.5 * sz, -1.3 * sz, 1.3 * sz)
                .rotate(rng.uniform(-20.0, 20.0), rng.uniform(-15.0, 15.0), a)
                .translate(x, y, PH + 0.6),
        );
    }
    // fallen blocks at the wall foot
    for [x, y, a] in [[-13.0, WY0 - 3.0, 20.0], [-6.0, WY0 - 2.4, -12.0]] {
        out.push(bx(-2.4, 2.4, -1.5, 1.5, -1.4, 1.4).rotate(rng.uniform(-15.0, 15.0), 0.0, a).translate(x, y, ZP + 1.2));
    }
    union(&out)
}

fn ruin_sign(kind: &str, u: f64, zc: f64, p: f64) -> Manifold {
    let s = 0.9;
    if kind == "disc" {
        return relief(
            &linspace_open(0.0, 2.0 * PI, 12).map(|t| [u + s * t.cos(), zc + s * t.sin()]).collect::<Vec<_>>(),
            p,
            0.3,
        );
    }
    if kind == "tri" {
        return relief(&[[u - s, zc - s], [u + s, zc - s], [u, zc + s]], p, 0.3);
    }
    if kind == "bar" {
        return relief(&[[u - s, zc - 0.4], [u + s, zc - 0.4], [u + s, zc + 0.4], [u - s, zc + 0.4]], p, 0.3);
    }
    if kind == "eye" {
        return relief(
            &[[u - 1.1, zc], [u - 0.4, zc + 0.6], [u + 0.4, zc + 0.6], [u + 1.1, zc], [u + 0.4, zc - 0.6], [u - 0.4, zc - 0.6]],
            p,
            0.3,
        );
    }
    relief(
        &[
            [u - 1.0, zc - 0.5],
            [u - 0.3, zc + 0.6],
            [u + 0.3, zc - 0.2],
            [u + 1.0, zc + 0.6],
            [u + 1.0, zc + 0.0],
            [u + 0.3, zc - 0.9],
            [u - 0.3, zc - 0.1],
            [u - 1.0, zc - 1.2],
        ],
        p,
        0.3,
    )
}

fn obelisk(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let zb = PH - 0.3;
    let plinth = union(&[
        bx(x - 4.4, x + 4.4, y - 4.4, y + 4.4, zb, PH + 2.0),
        hull(&[
            bx(x - 4.4, x + 4.4, y - 4.4, y + 4.4, PH + 1.99, PH + 2.0),
            bx(x - 3.6, x + 3.6, y - 3.6, y + 3.6, PH + 2.8, PH + 2.81),
        ]),
    ]);
    let h = 26.0;
    let (a0, a1) = (2.4, 1.6);
    let shaft = hull(&[bx(-a0, a0, -a0, a0, 0.0, 0.01), bx(-a1, a1, -a1, a1, h - 0.01, h)]);
    let pyr = hull(&[bx(-a1, a1, -a1, a1, h - 0.01, h), bx(-0.05, 0.05, -0.05, 0.05, h + 2.4, h + 2.41)]);
    let p = cfg.pick(0.35, 0.55);
    let mut marks: Vec<Manifold> = Vec::new();
    for f in 0..4 {
        let mut col: Vec<Manifold> = Vec::new();
        for (k, z) in arange(4.0, h - 4.0, 3.1).into_iter().enumerate() {
            let a = a0 + (a1 - a0) * z / h;
            // the finer signs are resin-only
            let kinds = if cfg.fdm { &SIGNS[..2] } else { &SIGNS[..] };
            col.push(ruin_sign(kinds[((k as i64 + f) % kinds.len() as i64) as usize], 0.0, z, p).translate(0.0, -a, 0.0));
        }
        marks.push(union(&col).rotate(0.0, 0.0, 90.0 * f as f64));
    }
    let ob = union(&[vec![shaft, pyr], marks].concat());
    // #610 weathering: spalls off the shaft arrises and pits on its faces (local frame, before the tilt)
    let sp = [[1.0, 1.0, 3.0], [-1.0, 1.0, 11.0], [-1.0, -1.0, 18.5], [1.0, -1.0, 7.5], [1.0, 1.0, 22.0]]
        .into_iter()
        .map(|[sx, sy, z]| [sx * (a0 - (a0 - a1) * z / h), sy * (a0 - (a0 - a1) * z / h), z])
        .collect::<Vec<_>>();
    // no pits: the sign columns fill the faces
    let ob = diff(&ob, &pits_spalls(cfg, &[], &sp, rng, 0.7)).rotate(3.5, -2.0, 0.0).translate(x, y, PH + 2.6);
    union(&[plinth, ob])
}

fn fallen_column(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let seg = cfg.seg(32);
    let mut x = -19.0;
    for (k, l) in [4.0, 4.0, 3.6].into_iter().enumerate() {
        let d = cylinder(l, CR, CR, seg).rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, 8.0 * k as f64 - 6.0).translate(
            x,
            -19.0 + 0.6 * k as f64,
            PH + CR - 0.6,
        );
        out.push(d);
        x += l + 0.9;
    }
    let cap = bx(-2.8, 2.8, -2.8, 2.8, 0.0, 1.4).rotate(80.0, 0.0, 15.0).translate(x + 2.2, -17.5, PH + 2.0);
    union(&[out, vec![cap]].concat())
}

/// Drum-jointed column from z0 to top; broken ones end in two intersecting sloping fractures,
/// whole ones carry a flared capital and an abacus.
fn column(cfg: &Cfg, x: f64, y: f64, z0: f64, top: f64, rng: &mut Rng, broken: bool) -> Manifold {
    let seg = cfg.seg(32);
    let mut parts = vec![cyl(x, y, z0 - 0.01, CR + 0.8, 1.2, seg), cone(x, y, z0 + 1.19, CR + 0.4, CR, 0.6, seg)];
    let shaft = cyl(x, y, z0 + 1.0, CR, top - z0 - 1.0, seg);
    let gw = cfg.pick(0.3, 0.5);
    let joints = arange(z0 + 5.0, top - 1.5, 4.2)
        .into_iter()
        .map(|z| &cyl(x, y, z, CR + 1.0, gw, seg) - &cyl(x, y, z - 1.0, CR - 0.25, gw + 2.0, seg))
        .collect::<Vec<_>>();
    let mut shaft = diff(&shaft, &joints);
    // jagged break (#610): five facets at scattered tilts and heights and one scoop bitten out of
    // the rim, so the top is a ragged peak instead of two clean planes (notches cut with boxes
    // left sub-0.6 mm spikes between the facets)
    if broken {
        let a = rng.uniform(0.0, 2.0 * PI);
        let mut cuts: Vec<Manifold> = Vec::new();
        for k in 0..5 {
            let ak = a + k as f64 * 2.0 * PI / 5.0 + rng.uniform(-0.35, 0.35);
            // FDM: gentler facets, a blunter peak
            let sl = rng.uniform(0.3, 0.7) * cfg.pick(1.0, 0.7);
            cuts.push(halfspace_cut(v(x, y, top - rng.uniform(0.1, 1.2)), v(ak.cos() * sl, ak.sin() * sl, 1.0), 80.0));
        }
        let ab = a + PI + rng.uniform(-0.5, 0.5);
        if !cfg.fdm {
            cuts.push(sphere(1.2, 16).translate(x + (CR + 0.4) * ab.cos(), y + (CR + 0.4) * ab.sin(), top - 0.9));
        }
        shaft = diff(&shaft, &cuts);
    } else {
        parts.push(cone(x, y, top - 0.01, CR, CR + 1.0, 1.4, seg));
        parts.push(bx(x - CR - 1.2, x + CR + 1.2, y - CR - 1.2, y + CR + 1.2, top + 1.39, top + 2.6));
    }
    // weathering: pits over the shaft and a couple of spalls off the base torus
    let pp = rng
        .uniforms(0.0, 2.0 * PI, 8)
        .into_iter()
        .zip(rng.uniforms(z0 + 2.0, top - 2.0, 8))
        .map(|(t, z)| [x + CR * t.cos(), y + CR * t.sin(), z])
        .collect::<Vec<_>>();
    let sp = [rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.0 * PI)]
        .into_iter()
        .map(|t| [x + (CR + 0.8) * t.cos(), y + (CR + 0.8) * t.sin(), z0 + 1.2])
        .collect::<Vec<_>>();
    diff(&union(&[parts, vec![shaft]].concat()), &pits_spalls(cfg, &pp, &sp, rng, 1.0))
}

/// Fallen stone chips (#610): small angular hulls scattered round a point at height z.
fn chips(x: f64, y: f64, z: f64, rng: &mut Rng, n: i64, rmax: f64) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    for _ in 0..n {
        let (a, d) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(CR + 0.8, rmax + CR));
        let cxy = [x + d * a.cos(), y + d * a.sin()];
        let sz = rng.uniform(1.0, 1.4);
        // 6-segment: faceted
        let ch = sphere(1.0, 6).scale(sz, sz * rng.uniform(0.7, 0.9), sz * rng.uniform(0.55, 0.7));
        out.push(ch.rotate(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0)).translate(
            cxy[0],
            cxy[1],
            z - 0.1,
        ));
    }
    out
}

/// Wind-drifted sand (detail pass #610; was a smooth ellipsoid dome). A heightfield dune with the
/// wind along +Y (across the plate's ripple crests): a long windward slope rising to a sharp crest at
/// 0.6 of the length, then a steeper leeward slip face; the crest bows downwind toward the flanks;
/// ripples cross the windward slope, fading toward the crest and flanks. rx: half-width across the
/// wind, ry: half-length along it (before `rot`).
fn drift(cfg: &Cfg, cx: f64, cy: f64, rx: f64, ry: f64, h: f64, rot: f64) -> Manifold {
    let step = if cfg.draft { 0.6 } else { cfg.pick(0.3, 0.5) };
    let (amp, lam) = (cfg.pick(0.14, 0.28), cfg.pick(1.3, 2.3));
    let (s, c) = rot.to_radians().sin_cos();
    let r = rx.hypot(ry) * 1.25 + 1.0;
    let xs = arange((cx - r).max(-H + 0.7), (cx + r).min(H - 0.7) + 1e-6, step);
    let ys = arange((cy - r).max(-H + 0.7), (cy + r).min(H - 0.7) + 1e-6, step);
    relief_slab(&xs, &ys, PH - 0.8, |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let across = c * dx + s * dy;
        let sv = (across / rx).powi(2).min(1.0);
        let half = ry * (1.0 - sv).sqrt() + 1e-6;
        let hs = h * (1.0 - sv).powf(0.55);
        let u = -s * dx + c * dy - 0.35 * ry * sv; // the horns trail downwind
        let crest = 0.2 * half;
        let windward = ((u + half) / (crest + half)).clamp(0.0, 1.0);
        let leeward = ((u - crest) / (half - crest)).clamp(0.0, 1.0);
        let mut z = if u <= crest { hs * windward.powf(0.85) } else { hs * (1.0 - leeward).powf(1.25) };
        if u.abs() > half || sv >= 1.0 {
            z = 0.0;
        }
        if z > 2.0 * amp && u < crest {
            let wave = (2.0 * PI * u / lam + 0.7 * (across / 3.0).sin()).sin();
            z += amp * wave * (PI * windward).sin().powi(2) * (1.0 - sv);
        }
        PH - 0.4 + z.max(0.0)
    })
}
