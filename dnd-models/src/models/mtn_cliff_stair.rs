//! Mountain Stone Town (#167): Cliff Stair and Landing (`mtn_cliff_stair`, #182).
//!
//! A flight of steps cut into a rock face, 2x1 squares, one print laid along X:
//!
//!     stair - a gravel strip at the foot of a craggy cliff (one SDF: stratified rock from
//!             `mtn_mine._crag`, skyline crags, a rough rock spur under the flight, scree at the foot).
//!             Seven dressed treads climb left to right out of the spur to a flagged landing at the
//!             right end. Behind the flight the cliff is cut back to a flat dressed face that follows
//!             the stair line, with diagonal pick marks; above it the rough rock stands back. On the
//!             landing a round-headed bench niche is cut into the face under a carved chevron lintel
//!             band, with a stone bench (slab seat on two carved legs). An iron chain handrail runs on
//!             stanchions along the open edge of the flight and the landing; an iron lantern hangs on
//!             a bracket at the head of the stair; a carved waymarker stone stands at the foot.
//!
//! Modular joins: both end faces are flat at x = +-(G - 0.3). The rock-face profile shared with
//! other rock-face terrain pieces is: ground (gravel) top at ZG, a dressed face at y = YW, the backing
//! running to the back edge, the cliff crest at about ZT. The landing at ZL runs out of the right
//! end face so a ledge or cliff-top piece can continue it. Each end face carries two blind dowel
//! sockets (DOWEL_D x DOWEL_DEPTH) at y = YD, z = ZD_LO and ZD_HI, for 3 mm dowels or 3 x 3 mm
//! magnets, so neighboring pieces line up.
//!
//! Frame: front = -Y, x along the cliff, z up.
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::mountain::{gravel, rune_band};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, place, prism_on, revolve, rod, solid, sphere, union,
};
use crate::kits::village_terrain::{crag, rock_face_ops};
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// dressed rock face plane
const YW: f64 = 3.0;
/// ground (gravel) top
const ZG: f64 = 2.5;
/// end faces (flat, butt joins)
const EX: f64 = 25.1;
/// front / back edges
const EY: f64 = 12.3;
/// cliff crest
const ZT: f64 = 50.0;
/// treads below the landing
const N: i64 = 7;
/// foot of the first riser
const X0: f64 = -20.0;
/// riser height and tread run
const RUN: f64 = 3.3;
/// riser height and tread run
const RISE: f64 = 2.75;
/// landing top
const ZL: f64 = 24.5;
/// dressed band height above the stair line
const HB: f64 = 21.0;
/// front of the landing
const XL: f64 = 3.1;
/// prism: profile in XZ, extruded along Y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
/// bench niche
const NX1: f64 = 21.0;
/// bench niche
const NX0: f64 = 9.5;
/// niche straight height, depth into the face
const NDEP: f64 = 4.2;
/// niche straight height, depth into the face
const NH: f64 = 11.0;
/// stanchion line (open edge of the flight)
const YP: f64 = -6.6;
/// end-face dowel sockets
const ZD_LO: f64 = 7.0;
/// end-face dowel sockets
const ZD_HI: f64 = 19.0;
const DOWEL_DEPTH: f64 = 3.5;
/// end-face dowel sockets
const YD: f64 = 8.0;
const DOWEL_D: f64 = 3.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 182;
    let mut rng = Rng::new(seed as u64);
    let m = &(&rock(cfg, seed) + &(&backing() ^ &bx(-EX, EX, -EY, EY, 0.0, 200.0))) - &stair_cut();
    let m = diff(
        &m,
        &[niche_cut(cfg), tool_marks(cfg, &mut rng), tread_wear(cfg, &mut rng), landing_flags(cfg, &mut rng), lintel_band(cfg)],
    );
    let m = union(&[m, bench(cfg), handrail(cfg), lantern_bracket(cfg), waymarker(cfg)]);
    let m = &m - &dowel_sockets(cfg);
    Ok(Built { pieces: vec![("stair", &m ^ &bx(-EX, EX, -EY, EY, 0.0, 200.0))], info: Vec::new() })
}

/// (x0, x1, z_top) of tread i = 1..N, and of the landing for i = N + 1.
fn tread(i: f64) -> [f64; 3] {
    let x0 = X0 + (i - 1.0) * RUN;
    let x1 = if i <= N as f64 { x0 + RUN } else { EX + 5.0 };
    [x0, x1, ZG + i * RISE]
}

/// Ground strip, cliff backing, spur under the flight and scree as one SDF mesh.
fn rock(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let (crag_, grav) = (crag(seed), gravel(cfg, seed + 10));
    let a = 2.1;
    // rough face: noise brings it forward to ~YW
    let yb0 = YW + 2.0;
    let mut ops = vec![
        add(
            Displace(Cuboid(v(0.0, 0.0, (ZG - 0.3) / 2.0), v(EX + 1.0, EY + 1.0, (ZG - 0.3) / 2.0), 0.0, M3::ID), grav, 0.5),
            0.0,
        ),
        add(Cuboid(v(0.0, 0.0, 0.6), v(EX + 1.0, EY + 1.0, 0.6), 0.0, M3::ID), 0.0),
    ];
    // cliff and skyline crags
    ops.extend(rock_face_ops(EX + 1.0, yb0, EY + 1.0, ZT, crag_.clone(), &mut rng, 5, [8.5, 10.0]));
    // the spur the flight is cut from: one block per tread, standing a little above it, then the landing
    let yf = -9.0;
    for i in 1..N + 2 {
        let [x0, x1, z] = tread(i as f64);
        let x1 = x1.min(EX + 1.0);
        ops.push(add(
            Displace(
                Cuboid(
                    v((x0 + x1) / 2.0, (yf + YW + 1.0) / 2.0, (z + 1.5) / 2.0),
                    v((x1 - x0) / 2.0 + 0.6, (YW + 1.0 - yf) / 2.0, (z + 1.5) / 2.0),
                    0.8,
                    M3::ID,
                ),
                crag_.clone(),
                a,
            ),
            1.2,
        ));
    }
    // boulder at the foot of the spur, scree in front of the first treads
    ops.push(add(Displace(Ellipsoid(v(X0 - 1.0, -8.6, 1.8), v(2.6, 2.2, 2.6), rot(0.0, 0.0, 25.0)), crag_, a), 1.0));
    for _ in 0..6 {
        let c = [rng.uniform(-24.0, -12.0), rng.uniform(-11.5, -9.5), ZG - 0.4];
        ops.push(add(
            Ellipsoid(
                V3(c),
                v(rng.uniform(0.7, 1.3), rng.uniform(0.6, 1.0), rng.uniform(0.5, 0.8)),
                rot(0.0, 0.0, rng.uniform(0.0, 180.0)),
            ),
            0.4,
        ));
    }
    let m = solid(Field::from_ops(&ops, cfg.vox(0.3), 0.8));
    &m ^ &bx(-EX, EX, -EY, EY, 0.0, 200.0)
}

/// Plain block behind the dressed face: following the stair line up to HB above it, so the cut
/// leaves one clean face; its top edge is a straight raking line parallel to the flight (the rough
/// rock above stands back of it, leaving an upward-facing ledge).
fn backing() -> Manifold {
    let pts = vec![[-EX - 1.0, 0.0], [EX + 1.0, 0.0], [EX + 1.0, ZL + HB], [XL, ZL + HB], [X0, ZG + HB], [-EX - 1.0, ZG + HB]];
    prism_on(&pts, YW - 1.0, EY + 1.0, XZ, V3::splat(0.0))
}

/// Everything in front of the dressed face above each tread and the landing; at the foot of
/// the flight only the strip next to the face (the scree further out is kept).
fn stair_cut() -> Manifold {
    let mut cuts: Vec<Manifold> = Vec::new();
    for i in 1..N + 2 {
        let [x0, x1, z] = tread(i as f64);
        cuts.push(bx(x0, x1, -30.0, YW, z, 300.0));
    }
    cuts.push(bx(-EX - 5.0, X0, -4.0, YW, ZG + 0.6, 300.0));
    union(&cuts)
}

/// Round-headed bench niche cut into the dressed face on the landing.
fn niche_cut(cfg: &Cfg) -> Manifold {
    let r = (NX1 - NX0) / 2.0;
    let xc = (NX0 + NX1) / 2.0;
    &bx(NX0, NX1, YW - 3.0, YW + NDEP, ZL - 0.1, ZL + NH)
        + &(&cyl_y(xc, ZL + NH, r, YW - 3.0, YW + NDEP, cfg.seg(64))
            ^ &bx(NX0, NX1, YW - 3.0, YW + NDEP, ZL + NH, ZL + NH + r + 1.0))
}

/// Walking surface height at x (ground left of the flight).
fn stair_z(x: f64) -> f64 {
    if x < X0 {
        return ZG;
    }
    tread((N + 1).min(((x - X0) / RUN).floor() as i64 + 1) as f64)[2]
}

/// Diagonal pick marks on the dressed face, inside the band, clear of the niche (cutters).
fn tool_marks(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    if cfg.fdm {
        return Manifold::empty();
    }
    let mut cuts: Vec<Manifold> = Vec::new();
    for x in arange(-EX + 1.2, EX - 1.0, 2.2) {
        let zs = stair_z(x);
        let ztop = ZG + HB + (ZL - ZG) * ((x - X0) / (XL - X0)).max(0.0).min(1.0);
        for z in arange(zs + 1.6, ztop - 1.2, 2.6) {
            let (xx, zz) = (x + rng.uniform(-0.4, 0.4), z + rng.uniform(-0.4, 0.4));
            if (NX0 - 1.2 < xx && xx < NX1 + 1.2) && zz > ZL - 1.0 {
                continue;
            }
            // lantern bracket plate
            if (xx - 4.5).abs() < 2.2 && zz > ZL + 11.0 {
                continue;
            }
            let g = bx(-0.55, 0.55, -1.0, 0.12, -0.12, 0.12).rotate(0.0, rng.uniform(30.0, 50.0), 0.0);
            cuts.push(g.translate(xx, YW, zz));
        }
    }
    union(&cuts)
}

/// Shallow worn hollows in the middle of each tread (cutters, resin only).
fn tread_wear(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    if cfg.fdm {
        return Manifold::empty();
    }
    let mut out: Vec<Manifold> = Vec::new();
    for i in 1..N + 1 {
        let [x0, x1, z] = tread(i as f64);
        let s = sphere(1.0, cfg.seg(32)).scale(1.0, 2.6, 0.25);
        out.push(s.translate((x0 + x1) / 2.0 + rng.uniform(-0.2, 0.2), -2.2 + rng.uniform(-0.6, 0.6), z + 0.02));
    }
    union(&out)
}

/// Flagstone joints on the landing (cutters).
fn landing_flags(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gw = cfg.pick(0.35, 0.7);
    let mut cuts: Vec<Manifold> = Vec::new();
    let xs = [vec![XL + 0.4], arange(XL + 5.0, EX - 2.0, 5.2), vec![EX + 1.0]].concat();
    for (xa, xb) in xs.windows(2).map(|w| (w[0], w[1])) {
        cuts.push(bx(xb - gw / 2.0, xb + gw / 2.0, -30.0, YW - 0.2, ZL - 0.35, ZL + 0.1));
        let y = -3.5 + rng.uniform(-1.0, 1.0);
        cuts.push(bx(xa, xb, y - gw / 2.0, y + gw / 2.0, ZL - 0.35, ZL + 0.1));
    }
    union(&cuts[..cuts.len() - 1])
}

/// Carved band over the niche (cutters into the dressed face).
fn lintel_band(cfg: &Cfg) -> Manifold {
    let (z0, z1) = (ZL + NH + (NX1 - NX0) / 2.0 + 1.0, ZL + NH + (NX1 - NX0) / 2.0 + 4.2);
    if !cfg.fdm {
        return rune_band(cfg, NX0 - 1.0, NX1 + 1.0, z0, z1, YW, 2.8);
    }
    let gw = 0.7;
    let mut cuts = [z0 + 0.3, z1 - 0.3 - gw]
        .into_iter()
        .map(|z| bx(NX0 - 0.4, NX1 + 0.4, YW - 1.0, YW + 0.5, z, z + gw))
        .collect::<Vec<_>>();
    for x in arange(NX0, NX1 - 1.0, 2.4) {
        cuts.push(bx(x, x + 1.2, YW - 1.0, YW + 0.5, z0 + 1.2, z1 - 1.2));
    }
    union(&cuts)
}

/// Stone bench in the niche: a slab seat with a rounded front arris on two legs with 45-degree
/// corbelled tops and an incised lozenge on each leg front.
fn bench(cfg: &Cfg) -> Manifold {
    let yb = YW + NDEP + 0.1;
    let yf = YW - 2.2;
    let zs = ZL + 5.4;
    let seat = bx(NX0 + 0.6, NX1 - 0.6, yf, yb, zs, zs + 1.5);
    let seat = &seat + &cyl_x(yf + 0.6, zs + 0.9, 0.6, NX0 + 0.6, NX1 - 0.6, cfg.seg(20));
    let mut legs: Vec<Manifold> = Vec::new();
    for [xa, xb] in [[NX0 + 1.1, NX0 + 3.2], [NX1 - 3.2, NX1 - 1.1]] {
        let mut leg = bx(xa, xb, yf + 0.5, yb, ZL - 0.3, zs - 1.0);
        let cap =
            hull(&[bx(xa, xb, yf + 0.5, yb, zs - 1.01, zs - 1.0), bx(xa - 0.6, xb + 0.6, yf + 0.2, yb, zs + 0.01, zs + 0.02)]);
        // incised lozenge on the leg front
        if !cfg.fdm {
            let (xc, zc) = ((xa + xb) / 2.0, (ZL + zs - 1.0) / 2.0);
            let outer = bx(-0.7, 0.7, -1.0, 0.35, -0.7, 0.7).rotate(0.0, 45.0, 0.0).scale(1.0, 1.0, 1.5);
            let inner = bx(-0.4, 0.4, -2.0, 2.0, -0.4, 0.4).rotate(0.0, 45.0, 0.0).scale(1.0, 1.0, 1.5);
            leg = &leg - &(&outer - &inner).translate(xc, yf + 0.5, zc);
        }
        legs.extend([leg, cap]);
    }
    union(&[vec![seat], legs].concat())
}

/// Stadium chain link in the XY plane, long along X: center-line radius rc, straights 2s.
fn link(cfg: &Cfg, rw: f64, rc: f64, s: f64) -> Manifold {
    let tor = revolve(&CrossSection::circle(rw, cfg.seg(16) as i32).translate(rc, 0.0), cfg.seg(24));
    let ends = vec![
        (&tor ^ &bx(0.0, 9.0, -9.0, 9.0, -9.0, 9.0)).translate(s, 0.0, 0.0),
        (&tor ^ &bx(-9.0, 0.0, -9.0, 9.0, -9.0, 9.0)).translate(-s, 0.0, 0.0),
    ];
    let sides = [-rc, rc].into_iter().map(|y| cyl_x(y, 0.0, rw, -s - 0.01, s + 0.01, cfg.seg(16))).collect::<Vec<_>>();
    union(&[ends, sides].concat())
}

/// Hanging chain from a to b: alternate links turned 90 degrees, each touching its neighbors.
fn cliff_stair_chain(cfg: &Cfg, a: [f64; 3], b: [f64; 3], sag: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    let oval = link(cfg, cfg.pick(0.36, 0.5), cfg.pick(0.62, 0.85), cfg.pick(0.38, 0.5));
    let (_, rc, s) = (cfg.pick(0.36, 0.5), cfg.pick(0.62, 0.85), cfg.pick(0.38, 0.5));
    let pitch = 2.0 * (rc + s);
    let line: Vec<V3> = linspace(0.0, 1.0, 400).map(|u| a.lerp(b, u) - v(0.0, 0.0, 4.0 * sag * u * (1.0 - u))).collect();
    let mut len = vec![0.0];
    for w in line.windows(2) {
        len.push(len[len.len() - 1] + (w[1] - w[0]).len());
    }
    let total = len[len.len() - 1];
    let n = ((total / pitch).ceil() as usize).max(2);
    let xyz = [0, 1, 2].map(|q| line.iter().map(|p| p[q]).collect::<Vec<_>>());
    let links = (0..=n).map(|k| {
        let t = total.min(k as f64 * total / n as f64);
        let j = len.partition_point(|&l| l < t).min(line.len() - 2);
        let along = (line[j + 1] - line[j.max(1) - 1]).unit();
        let side = along.cross(v(0.0, 0.0, 1.0)).unit();
        let y = if k % 2 == 0 { side.cross(along) } else { side };
        let c = v(interp(t, &len, &xyz[0]), interp(t, &len, &xyz[1]), interp(t, &len, &xyz[2]));
        place(&oval, M3([along, y, along.cross(y)]), c)
    });
    union(&links.collect::<Vec<_>>())
}

/// Iron stanchions leaded into the treads along the open edge, with chain swags between them.
fn handrail(cfg: &Cfg) -> Manifold {
    let ps = cfg.pick(1.0, 1.3);
    let hp = 11.0;
    let xs =
        [[1.0, 3.0, 5.0, 7.0].into_iter().map(|i| (tread(i)[0] + tread(i)[1]) / 2.0).collect::<Vec<_>>(), vec![12.5, EX - 1.4]]
            .concat();
    let (mut out, mut tops) = (Vec::new(), Vec::new());
    for x in xs.iter().copied() {
        let z = stair_z(x);
        out.push(bx(x - ps / 2.0, x + ps / 2.0, YP - ps / 2.0, YP + ps / 2.0, z - 1.0, z + hp));
        // lead socket
        out.push(cyl(x, YP, z - 0.2, ps * 0.95, 0.6, cfg.seg(24)));
        // knop
        out.push(sphere(ps * 0.8, cfg.seg(24)).translate(x, YP, z + hp + 0.2));
        tops.push([x, YP, z + hp - 0.6]);
    }
    for (p, q) in tops.windows(2).map(|w| (w[0], w[1])) {
        out.push(cliff_stair_chain(cfg, p, q, 1.6));
    }
    union(&out)
}

/// Iron lantern on a wall bracket at the head of the stair.
fn lantern_bracket(cfg: &Cfg) -> Manifold {
    let (x, z) = (4.5, ZL + 16.0);
    let ra = cfg.r_haft(0.45);
    let plate = bx(x - 1.0, x + 1.0, YW - 0.5, YW + 0.3, z - 5.0, z + 1.2);
    let arm = rod(v(x, YW - 0.2, z), v(x, YW - 4.6, z), ra, 12);
    let strut = rod(v(x, YW - 0.2, z - 4.4), v(x, YW - 3.6, z), ra, 12);
    let curl = sphere(ra * 1.4, 16).translate(x, YW - 4.6, z);
    let yl = YW - 3.8;
    let hook = rod(v(x, yl, z), v(x, yl, z - 2.0), ra, 10);
    let mut body = cyl(x, yl, z - 5.5, 1.3, 3.0, cfg.seg(24));
    let roof = cone(x, yl, z - 2.5, 1.6, 0.6, 0.8, cfg.seg(24));
    let base = cyl(x, yl, z - 6.0, 1.5, 0.6, cfg.seg(24));
    if !cfg.fdm {
        body = &body
            - &union(&[
                bx(x - 2.0, x + 2.0, yl - 0.35, yl + 0.35, z - 5.1, z - 2.9),
                bx(x - 0.35, x + 0.35, yl - 2.0, yl + 2.0, z - 5.1, z - 2.9),
            ]);
        body = &body + &cyl(x, yl, z - 5.5, 0.8, 3.0, cfg.seg(16));
    }
    union(&[plate, arm, strut, curl, hook, body, roof, base])
}

/// Carved standing stone at the foot of the flight: tapered shaft, pyramid cap, chevron band.
fn waymarker(cfg: &Cfg) -> Manifold {
    let (xc, yc) = (-22.4, -8.0);
    let shaft =
        hull(&[bx(xc - 1.8, xc + 1.8, yc - 1.6, yc + 1.6, 0.0, 0.01), bx(xc - 1.5, xc + 1.5, yc - 1.35, yc + 1.35, 12.0, 12.01)]);
    let cap = hull(&[
        bx(xc - 1.5, xc + 1.5, yc - 1.35, yc + 1.35, 12.0, 12.01),
        bx(xc - 0.2, xc + 0.2, yc - 0.2, yc + 0.2, 13.6, 13.61),
    ]);
    let mut m = &shaft + &cap;
    let yface = yc - 1.42;
    if !cfg.fdm {
        m = &m - &rune_band(cfg, xc - 1.45, xc + 1.45, 7.0, 10.0, yface, 1.4);
    } else {
        m = &m
            - &union(
                &[7.2, 9.6].into_iter().map(|z| bx(xc - 2.0, xc + 2.0, yface - 1.0, yface + 0.5, z, z + 0.7)).collect::<Vec<_>>(),
            );
    }
    m
}

fn dowel_sockets(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for z in [ZD_LO, ZD_HI] {
            let (x0, x1) = (s * EX - s * DOWEL_DEPTH, s * EX + s * 2.0);
            out.push(cyl_x(YD, z, DOWEL_D / 2.0, x0.min(x1), x0.max(x1), cfg.seg(32)));
        }
    }
    union(&out)
}
