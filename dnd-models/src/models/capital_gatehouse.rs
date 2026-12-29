//! Castle Gatehouse (#211), 3x2. The notes are in `dnd-minis/src/village/capital_walls.py`.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::capital::{ashlar_face, conical_roof, round_ashlar, wall_run, ZG};
use crate::kits::mountain::{crenel_cuts, crenellate, face_xf, flag_joints, BREAST, MERLON};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, cylinder, diff, hull, minmax, prism, prism_on, union, CLEAR};
use crate::kits::village_walls::planks;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const HX: f64 = 38.1;
const HY: f64 = 25.4;
const PW: f64 = 14.0;
const GX: f64 = 30.0;
const YF: f64 = -18.0;
const YB: f64 = 25.1;
const ZB: f64 = 58.0;
const ZS: f64 = 24.0;
/// (a, b, e) -> (x = a, y = -e, z = b): profile in XZ, extruded along y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
const SY: f64 = -12.0;
const PC_T: f64 = 1.6;
const PC_HW: f64 = 13.6;
const ZF: f64 = 61.0;
const PT: f64 = 1.8;
const MO: f64 = 3.4;
/// Round towers on the front corners (#49): center (x mirrored), radius, wall head, bore for the plug of the cone. Above
/// the lowest edge of the roof platform (ZB - 3.1) nothing stands proud of the shaft, so the platform lifts off past them.
const TX: f64 = 29.1;
const TY: f64 = -16.4;
const TR: f64 = 8.0;
const TZ: f64 = 82.0;
const TB: f64 = 5.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(211);
    Ok(Built {
        pieces: vec![
            ("gate", gate(cfg, &mut rng)),
            ("portcullis", portcullis(cfg)),
            ("drawbridge", drawbridge(cfg)),
            ("roof", roof(cfg, &mut rng)),
            ("spire_l", spire(cfg, TX)),
            ("spire_r", spire(cfg, -TX)),
        ],
        info: Vec::new(),
    })
}

/// Both towers grown by `r` to the height z1.
fn shafts(cfg: &Cfg, r: f64, z0: f64, z1: f64) -> [Manifold; 2] {
    [-TX, TX].map(|x| cyl(x, TY, z0, TR + r, z1 - z0, cfg.seg(96)))
}

/// Round ashlar tower on the front left corner: battered plinth, string course in line with the one of the front, blind
/// cross arrow loops on two stories below the platform and all round above it, a bore for the plug of its cone.
fn tower(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(49);
    let seg = cfg.seg(96);
    let shaft = diff(
        &cyl(0.0, 0.0, 0.0, TR, TZ, seg),
        &round_ashlar(cfg, 0.0, 0.0, TR, 6.0, TZ, &mut rng, cfg.pick(3.5, 5.0), cfg.pick(6.0, 9.0)),
    );
    let plinth = &cyl(0.0, 0.0, 0.0, TR + 0.6, 5.0, seg) + &cylinder(1.0, TR + 0.6, TR - 0.3, seg).translate(0.0, 0.0, 4.99);
    let string = &cylinder(0.9, TR - 0.3, TR + 0.6, seg).translate(0.0, 0.0, 42.6) + &cyl(0.0, 0.0, 43.49, TR + 0.6, 1.5, seg);
    // blind loops: [angle, foot]; -90 = front, 0 = outer side
    let mut loops = Vec::new();
    for z in [14.0, 29.0] {
        loops.extend([-90.0, -10.0].map(|a| [a, z]));
    }
    loops.extend([-90.0, 0.0, 90.0, 180.0].map(|a| [a, ZF + 7.0]));
    let w = cfg.pick(1.2, 1.5);
    let mut cuts: Vec<Manifold> = loops
        .into_iter()
        .map(|[a, z]| {
            let (r0, r1, zc) = (TR - 1.2, TR + 1.0, z + 5.0);
            let slit = bx(r0, r1, -w / 2.0, w / 2.0, z, z + 9.0);
            (&slit + &bx(r0, r1, -1.9, 1.9, zc - w / 2.0, zc + w / 2.0)).rotate(0.0, 0.0, a)
        })
        .collect();
    cuts.push(cyl(0.0, 0.0, TZ - 3.4, TB, 5.0, seg));
    diff(&union(&[shaft, plinth, string]), &cuts).translate(TX, TY, 0.0)
}

/// Slate cone of a tower; lifts off before the platform.
fn spire(cfg: &Cfg, x: f64) -> Manifold {
    conical_roof(cfg, x, TY, TR, TZ, 26.0, TB, 0.9, 3.0, cfg.pick(3.2, 4.0))
}

fn plate() -> Manifold {
    let base = hull(&[bx(-HX, HX, -HY, HY, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)]);
    let mut parts = vec![base];
    let w = PW + 2.0;
    let (sw, sl, g) = (2.9, 2.2, 0.45);
    let xs = arange(-w + 0.6, w - sw * 0.5, sw + g);
    let xs = xs.iter().copied().map(|x| x + ((w - (xs[xs.len() - 1] + sw)) / 2.0)).collect::<Vec<_>>();
    let mut row = 0;
    for y in arange(-HY + 0.9, HY - 0.9 - sl, sl + g) {
        let off = if i64::rem_euclid(row, 2) != 0 { (sw + g) / 2.0 } else { 0.0 };
        for x in xs.iter().copied() {
            let (xa, xb) = ((x + off - 0.3).max(-w + 0.5), (x + off + sw - 0.3).min(w - 0.5));
            if xb - xa > 1.2 {
                parts.push(hull(&[
                    bx(xa, xb, y, y + sl, ZG - 0.1, ZG + 0.15),
                    bx(xa + 0.2, xb - 0.2, y + 0.2, y + sl - 0.2, ZG + 0.38, ZG + 0.4),
                ]));
            }
        }
        row += 1;
    }
    union(&parts)
}

fn passage_region(cfg: &Cfg, grow: f64, y0: f64, y1: f64) -> Manifold {
    &bx(-PW - grow, PW + grow, y0, y1, ZG - 1.0, ZS) + &cyl_y(0.0, ZS, PW + grow, y0, y1, cfg.seg(128))
}

fn voussoir(cfg: &Cfg, y0: f64, y1: f64, key: bool) -> Manifold {
    let seg = cfg.seg(128);
    let ring = &(&cyl_y(0.0, ZS, PW + 4.0, y0, y1, seg) - &cyl_y(0.0, ZS, PW, y0 - 1.0, y1 + 1.0, seg))
        ^ &bx(-PW - 5.0, PW + 5.0, y0 - 1.0, y1 + 1.0, ZS, ZS + PW + 5.0);
    let gw = cfg.pick(0.35, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    for i in 1..13 {
        let a = 180.0 * i as f64 / 13.0;
        cuts.push(bx(PW - 0.5, PW + 5.0, y0 - 1.0, y1 + 1.0, -gw / 2.0, gw / 2.0).rotate(0.0, -a, 0.0).translate(0.0, 0.0, ZS));
    }
    let mut ring = diff(&ring, &cuts);
    if key {
        ring = union(&[ring, bx(-1.8, 1.8, y0 - 0.4, y1, ZS + PW - 0.5, ZS + PW + 5.0)]);
    }
    ring
}

fn xz_prism(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    prism_on(poly, -y1, -y0, XZ, V3::splat(0.0))
}

fn crest() -> Manifold {
    let mut pts = vec![[-4.5, 54.0], [4.5, 54.0], [4.5, 49.0]];
    for th in linspace(0.0, PI / 2.0, 9).collect::<Vec<_>>()[1..linspace(0.0, PI / 2.0, 9).collect::<Vec<_>>().len() - 1]
        .iter()
        .copied()
    {
        pts.push([4.5 * th.cos(), 49.0 - 3.5 * th.sin()]);
    }
    pts.push([0.0, 45.5]);
    for th in linspace(PI / 2.0, 0.0, 9).collect::<Vec<_>>()[1..linspace(PI / 2.0, 0.0, 9).collect::<Vec<_>>().len() - 1]
        .iter()
        .copied()
    {
        pts.push([-4.5 * th.cos(), 49.0 - 3.5 * th.sin()]);
    }
    pts.push([-4.5, 49.0]);
    let shield = xz_prism(&pts, YF - 0.6, YF + 0.01);
    let tw = xz_prism(&[[-2.3, 48.5], [2.3, 48.5], [2.3, 51.5], [-2.3, 51.5]], YF - 1.0, YF - 0.59);
    let tw = diff(
        &tw,
        &[-0.5, 0.5]
            .into_iter()
            .map(|c| xz_prism(&[[c - 0.4, 51.0], [c + 0.4, 51.0], [c + 0.4, 51.6], [c - 0.4, 51.6]], YF - 1.1, YF - 0.8))
            .collect::<Vec<_>>(),
    );
    union(&[shield, tw])
}

fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let parts = vec![plate()];
    let blk = bx(-GX, GX, YF, YB, ZG - 0.01, ZB);
    let blk = diff(&blk, &[&passage_region(cfg, 0.0, YF - 1.0, YB + 1.0) ^ &bx(-60.0, 60.0, -60.0, 60.0, ZG, 100.0)]);
    let mut tex: Vec<Manifold> = Vec::new();
    let stop = passage_region(cfg, 4.2, -2.0, 1.0);
    for (f, par) in [("front", 0), ("back", 1)] {
        let t = ashlar_face(cfg, 2.0 * GX, ZG, ZB - 4.0, rng, par, true);
        let t = diff(&t, &[stop.clone()]);
        tex.push(face_xf(&t, f, -GX, GX, YF, YB));
    }
    for f in ["left", "right"] {
        let t = ashlar_face(cfg, YB - YF, ZG, ZB - 4.0, rng, 0, false);
        tex.push(face_xf(&t, f, -GX, GX, YF, YB));
    }
    let vous = vec![voussoir(cfg, YF - 0.6, YF + 0.01, true), voussoir(cfg, YB - 0.01, YB + 0.3, false)];
    let sc = prism(&[[YF, 43.0], [YF, 45.0], [YF - 0.8, 45.0], [YF - 0.8, 43.8]], -GX, GX);
    let chev = arange(-GX + 2.0, GX - 1.5, 3.0)
        .into_iter()
        .map(|x| xz_prism(&[[x - 0.6, 45.1], [x + 0.6, 45.1], [x, 44.0]], YF - 0.9, YF - 0.5))
        .collect::<Vec<_>>();
    let sc = diff(&sc, &chev);
    let stubs = vec![
        wall_run(cfg, GX - 0.5, 37.95, 12.7, rng, [false, true], &[], true),
        wall_run(cfg, -37.95, -GX + 0.5, 12.7, rng, [true, false], &[], true),
    ];
    let mut hinge: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        // the outer end runs into the plinth of the tower
        let [hx0, hx1] = minmax(s * 15.8, s * 21.2);
        let hb = bx(hx0, hx1, -23.6, YF, ZG - 0.01, ZG + 4.0);
        let [nx0, nx1] = minmax(s * 15.0, s * 19.0);
        let hb = diff(
            &hb,
            &[
                cyl_x(-20.1, ZG + 1.5, 1.0 + CLEAR, nx0, nx1, cfg.seg(48)),
                bx(nx0, nx1, -20.1 - 1.0 - CLEAR, -20.1 + 1.0 + CLEAR, ZG + 1.5, ZG + 5.0),
            ],
        );
        hinge.push(hb);
    }
    let mut eyes: Vec<Manifold> = Vec::new();
    let ew = cfg.pick(0.7, 1.0);
    for x in [-17.0, 17.0] {
        eyes.push(&cyl_y(x, 47.0, 1.3, YF - 2.0, YF, cfg.seg(48)) - &cyl_y(x, 47.0, 1.3 - ew, YF - 3.0, YF + 1.0, cfg.seg(48)));
        eyes.push(bx(x - 1.5, x + 1.5, YF - 0.4, YF + 0.01, 45.5, 48.5));
    }
    let left = tower(cfg);
    let towers = vec![left.clone(), left.mirror([1.0, 0.0, 0.0])];
    let recess = diff(&bx(-GX + 4.0, GX - 4.0, YF + 4.0, YB - 4.0, ZB - 3.0, ZB + 1.0), &shafts(cfg, 0.0, 0.0, TZ));
    let m = union(&[parts, vec![blk], tex, vous, vec![sc, crest()], stubs, hinge, eyes, towers].concat());
    let m = diff(
        &m,
        &[
            bx(-PW + 0.1, PW - 0.1, SY - PC_T / 2.0 - CLEAR, SY + PC_T / 2.0 + CLEAR, ZG, ZB + 1.0),
            recess,
        ],
    );
    &m ^ &bx(-HX, HX, -HY, HY, -1.0, 200.0)
}

fn portcullis(cfg: &Cfg) -> Manifold {
    let bw = cfg.pick(1.2, 1.3);
    let (z0, zt) = (ZG + 0.05, ZB - 3.5);
    let (y0, y1) = (SY - PC_T / 2.0, SY + PC_T / 2.0);
    let xs = linspace(-PC_HW + bw / 2.0, PC_HW - bw / 2.0, 9).collect::<Vec<_>>();
    let zb = z0 + 2.4;
    let tip = cfg.pick(0.5, 0.5);
    let mut parts: Vec<Manifold> = Vec::new();
    for x in xs.iter().copied() {
        parts.push(bx(x - bw / 2.0, x + bw / 2.0, y0, y1, zb, zt - 1.0));
        parts.push(hull(&[
            bx(x - bw / 2.0, x + bw / 2.0, y0, y1, zb, zb + 0.01),
            bx(x - tip, x + tip, SY - tip, SY + tip, z0, z0 + 0.01),
        ]));
    }
    for z in arange(zb + 1.6, zt - 3.0, 4.2) {
        parts.push(bx(-PC_HW, PC_HW, y0 + 0.2, y1 - 0.2, z, z + bw));
    }
    parts.push(bx(-PC_HW, PC_HW, y0 - 0.2, y1 + 0.2, zt - 3.0, zt));
    for x in xs.iter().step_by(8).copied() {
        parts.push(bx(x - bw / 2.0 - 0.2, x + bw / 2.0 + 0.2, y0 - 0.35, y1 + 0.35, zt - 2.6, zt - 1.4));
    }
    union(&parts)
}

fn drawbridge(cfg: &Cfg) -> Manifold {
    let zb = ZG + 0.6;
    let zt = zb + 36.0;
    let (yb0, yb1) = (-21.0, -19.2);
    let pl = planks(-15.5, 15.5, zb, zt, yb0, yb1, true, 2.6, 0.3);
    let sp = cfg.pick(0.6, 1.0);
    let straps = [ZG + 5.0, ZG + 18.0, ZG + 31.0]
        .into_iter()
        .map(|z| bx(-15.5, 15.5, yb0 - sp, yb0 + 0.01, z, z + 1.4))
        .collect::<Vec<_>>();
    let pr = cfg.pick(1.0, 1.0);
    let pegs = vec![cyl_x(-20.1, ZG + 1.5, pr, 15.49, 18.8, cfg.seg(48)), cyl_x(-20.1, ZG + 1.5, pr, -18.8, -15.49, cfg.seg(48))];
    let ew = cfg.pick(0.7, 1.0);
    let eyes = [-13.5, 13.5]
        .into_iter()
        .map(|x| &cyl_y(x, zt + 1.0, 1.3, -20.6, -19.6, cfg.seg(48)) - &cyl_y(x, zt + 1.0, 1.3 - ew, -21.0, -19.0, cfg.seg(48)))
        .collect::<Vec<_>>();
    union(&[vec![pl], straps, pegs, eyes].concat())
}

/// Machicolation gallery in face-local coordinates: u along the face, face at y = 0, out = -y.
fn gallery(u0: f64, u1: f64, k: i64) -> Manifold {
    let n = ((u1 - u0 - 4.0) / 7.0).floor() as i64 + 1;
    let mid = (u0 + u1) / 2.0;
    let cs = (0..n).map(|i| mid + (i as f64 - (n as f64 - 1.0) / 2.0) * 7.0).collect::<Vec<_>>();
    let corb = cs
        .iter()
        .copied()
        .map(|c| {
            prism(&[[-0.3, ZB - 3.1], [-1.0, ZB - 3.1], [-MO, ZB - 3.1 + MO - 1.0], [-MO, ZF], [-0.3, ZF]], c - 1.2, c + 1.2)
        })
        .collect::<Vec<_>>();
    let par = bx(u0, u1, -MO, -MO + PT, ZB - 3.1, ZF + BREAST + MERLON);
    let par = diff(&par, &crenel_cuts(u0, u1, -MO, -MO + PT, ZF - 0.01, k, "x"));
    let arch = cs[..cs.len() - 1]
        .iter()
        .copied()
        .map(|c| {
            xz_prism(
                &[[c + 3.5 - 2.3, ZB - 3.2], [c + 3.5 + 2.3, ZB - 3.2], [c + 3.5, ZB - 3.1 + 2.3]],
                -MO - 0.5,
                -MO + PT + 0.5,
            )
        })
        .collect::<Vec<_>>();
    let par = diff(&par, &arch);
    union(&[corb, vec![par]].concat())
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let slab = bx(-GX - 0.3, GX + 0.3, YF - 0.3, YB, ZB, ZF);
    let plug = bx(-GX + 4.0 + CLEAR, GX - 4.0 - CLEAR, YF + 4.0 + CLEAR, YB - 4.0 - CLEAR, ZB - 2.7, ZB + 0.01);
    let hatch_skip = vec![bx(9.6, 16.4, 5.6, 14.4, 0.0, 200.0)];
    let slab = diff(&slab, &flag_joints(cfg, -GX + PT + 0.5, GX - PT - 0.5, YF + 0.5, YB - PT - 0.5, ZF, rng, 5.0, &hatch_skip));
    // the galleries run between and behind the towers; their ends are trimmed to the shafts below
    let front = gallery(-22.0, 22.0, 5).translate(0.0, YF, 0.0);
    let right = gallery(-9.2, YB, 4).rotate(0.0, 0.0, 90.0).translate(GX, 0.0, 0.0);
    let left = right.mirror([1.0, 0.0, 0.0]);
    let back = crenellate(-GX, GX, YB - PT, YB, ZF - 0.01, 7, "x");
    let posts =
        [-8.0, 8.0].into_iter().map(|x| bx(x - 1.2, x + 1.2, SY - 1.2, SY + 1.2, ZF - 0.01, ZF + 6.0)).collect::<Vec<_>>();
    let cz = ZF + 4.5;
    let drum = cyl_x(SY, cz, 1.6, -8.0, 8.0, cfg.seg(48));
    let rr = cfg.pick(0.6, 0.8);
    let crank = vec![cyl_x(SY, cz, rr, 7.0, 10.5, cfg.seg(48)), bx(10.0, 10.0 + 2.0 * rr, SY - rr, SY + rr, cz - 0.5, cz + 3.5)];
    let panel = bx(10.3, 15.7, 6.3, 13.7, ZF - 0.01, ZF + 0.4);
    let gv = cfg.pick(0.35, 0.5);
    let panel = diff(
        &panel,
        &[11.8, 14.2].into_iter().map(|x| bx(x - gv / 2.0, x + gv / 2.0, 6.0, 14.0, ZF + 0.1, ZF + 1.0)).collect::<Vec<_>>(),
    );
    let m = union(&[vec![slab, plug, front, right, left, back], posts, vec![drum], crank, vec![panel]].concat());
    diff(&m, &shafts(cfg, cfg.pick(0.4, 0.5), 0.0, 200.0))
}
