//! Camel Stable (3x2). Pieces: base (plate, stable walls and fittings, awning, corral, trough,
//! fodder), roof.
//!
//! Detail pass (#2717): a camel lies in the corral and eats its driver's turban. He pulls at the other end, heels in the sand,
//! with the last turn still on his head. The calf stands by with his left slipper in its mouth.
use crate::geom::{rot, v, M3, V3};
use crate::kits::desert::{
    bench, civic_vigas, door, heap, open_sack, pebbles, pointed_lattice, prism_yz, rbox, roof_lid, shell, trough, works_clip,
};
use crate::kits::folk::{face, two_bone, Local, Mouth};
use crate::kits::village::{arange, bx, cyl, cyl_x, diff, hull, jar, len2, rod, solid, sphere, sub2, union, G, T};
use crate::kits::village_terrain::sand_plate;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};

const CS_ZT: f64 = 42.0;
/// interior floor level
const ZF: f64 = 3.6;
/// stable center
const CS_CX: f64 = -18.8;
/// stable center
const CS_CY: f64 = 13.8;
const CS_HX: f64 = 17.0;
const CS_HY: f64 = 9.5;
const CS_R: f64 = 3.5;
/// sand plate top
const PH: f64 = 2.0;
const POSTS: [f64; 3] = [-31.0, -12.0, -6.4];
const POST_Y: f64 = -5.0;
/// corral fence line
const F_X0: f64 = 1.4;
/// corral fence line
const F_X1: f64 = 36.6;
/// corral fence line
const F_Y0: f64 = -23.4;
/// awning extent along the front wall
const AW_X: [f64; 2] = [-32.0, -5.6];
/// awning root (1 mm into the front wall)
const AW_YA: f64 = 5.3;
/// awning root (1 mm into the front wall)
const AW_ZA: f64 = 40.5;
/// awning front edge
const AW_YB: f64 = -6.0;
/// gate gap in the front fence
const GATE: [f64; 2] = [15.0, 23.0];
/// corral fence line
const F_Y1: f64 = 23.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(290);
    let zb = CS_ZT - 4.0;
    let faces = vec![
        (
            "front",
            vec![
                door(cfg, -3.0, ZF, 16.0, 32.0, 1.4),
                pointed_lattice(cfg, 10.2, ZF + 14.0, 4.0, 9.0, T),
                (None, civic_vigas(cfg, &[10.2], zb)),
            ],
        ),
        ("left", vec![(None, civic_vigas(cfg, &[-4.0, 0.0, 4.0], zb))]),
        ("right", vec![pointed_lattice(cfg, 0.0, ZF + 14.0, 4.5, 10.0, T), (None, civic_vigas(cfg, &[-4.0, 4.0], zb))]),
        ("back", vec![(None, civic_vigas(cfg, &[-12.0, -6.0, 0.0, 6.0, 12.0], zb))]),
    ];
    let shell_ = shell(cfg, CS_CX, CS_CY, CS_HX, CS_HY, CS_R, CS_ZT, &faces);
    let (fx, fy) = (1.5 * G - 0.2, G - 0.2);
    // corral contents: trough, fodder heap and bundles, a hitching post under the awning
    let mut yard = vec![
        trough(cfg, 25.0, 34.6, 15.0, 20.0, 4.0, &mut rng),
        heap(cfg, 9.6, 17.0, PH - 0.1, 4.0, 3.0),
        heap(cfg, 12.6, 19.6, PH - 0.1, 2.6, 2.0),
        bundle(cfg, 5.0, 12.6, 11.6, 1.6, PH),
        bundle(cfg, 6.0, 13.6, 8.0, 1.6, PH),
        bundle(cfg, 28.0, 35.0, -19.6, 1.6, PH),
    ];
    let (hx, hy) = (-26.0, -1.6);
    yard.extend([
        cyl(hx, hy, PH - 0.3, cfg.pick(0.9, 1.0), 9.3, cfg.seg(16)),
        rod(v(hx - 2.6, hy, PH + 7.6), v(hx + 2.6, hy, PH + 7.6), cfg.r_haft(0.55), cfg.seg(12)),
        sphere(1.2, cfg.seg(16)).translate(hx, hy, PH + 9.0),
    ]);
    // they draw no random numbers, so everything else stays as it was
    yard.extend([camel(cfg), driver(cfg), calf(cfg)].map(|o| sculpted(cfg, &o)));
    let keep = [POSTS.into_iter().map(|x| [x, POST_Y, 2.2]).collect::<Vec<_>>(), vec![[hx, hy, 3.6]]].concat();
    let plate = sand_plate(cfg, -fx, fx, -fy, fy, &mut rng, &keep, &[[-fx + 1.0, -1.4, -fy + 1.0, -8.0]], 2.4);
    let peb = pebbles(cfg, &[[F_X0 + 2.0, F_X1 - 2.0, F_Y0 + 3.0, 5.0, PH], [-fx + 1.0, -2.0, -7.0, 3.6, PH]], &mut rng, 22.0);
    let base = union(&[vec![plate, peb, shell_, awning(cfg), cs_interior(cfg, &mut rng), fence(cfg)], yard].concat());
    let (roof, z1) = roof_lid(cfg, CS_HX, CS_HY, CS_R, CS_ZT, false);
    // fodder bundles and a jar on the roof
    let lx = vec![
        bundle(cfg, -12.0, -4.0, 3.0, 1.6, z1),
        bundle(cfg, -11.0, -3.0, -0.6, 1.6, z1),
        bundle(cfg, -11.6, -3.6, 1.2, 1.6, z1 + 2.6),
        jar(cfg, 8.0, 2.0, z1 - 0.1, 1.8, 4.8, false),
    ];
    let roof = union(&[vec![roof], lx].concat()).translate(CS_CX, CS_CY, 0.0);
    Ok(Built { pieces: vec![("base", works_clip(&base, 3.0, 2.0)), ("roof", roof)], info: Vec::new() })
}

/// Tied fodder bundle lying on its side along X, two twine ties, slightly flared ends.
fn bundle(cfg: &Cfg, x0: f64, x1: f64, y: f64, r: f64, z: f64) -> Manifold {
    let zc = z + r - 0.3;
    let body = cyl_x(y, zc, r, x0 + 0.6, x1 - 0.6, cfg.seg(20));
    let (e, w) = (cfg.pick(0.7, 1.1), cfg.pick(0.4, 0.55));
    let ends = vec![cyl_x(y, zc, r + 0.3, x0, x0 + e, cfg.seg(20)), cyl_x(y, zc, r + 0.3, x1 - e, x1, cfg.seg(20))];
    let ties = [x0 + (x1 - x0) * 0.3, x0 + (x1 - x0) * 0.7]
        .into_iter()
        .map(|x| cyl_x(y, zc, r + 0.25, x - w, x + w, cfg.seg(20)))
        .collect::<Vec<_>>();
    union(&[vec![body], ends, ties].concat())
}

/// Palm-frond awning along the stable front: a 45-degree slab with palm-rib battens on top, a front
/// beam on three palm-trunk posts.
fn awning(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(1.2, 1.4);
    let tv = t * 2.0_f64.sqrt();
    let [x0, x1] = AW_X;
    let (ya, za, yb) = (AW_YA, AW_ZA, AW_YB);
    let zb = za - (ya - yb);
    let body = prism_yz(&[[ya, za], [yb, zb], [yb, zb - tv], [ya, za - tv]], x0, x1);
    let n = vec![-1.0, 1.0].into_iter().map(|x| x / 2.0_f64.sqrt()).collect::<Vec<_>>();
    let mut ribs: Vec<Manifold> = Vec::new();
    for x in arange(x0 + 1.6, x1 - 1.0, 3.3) {
        let p = 0.35;
        ribs.push(prism_yz(
            &[[ya, za - 0.1], [yb, zb - 0.1], [yb + n[0] * p, zb + n[1] * p], [ya + n[0] * p, za + n[1] * p]],
            x - 0.7,
            x + 0.7,
        ));
    }
    let z_under = za - tv - (ya - POST_Y);
    let zbeam = z_under - 1.0;
    let beam = cyl_x(POST_Y, zbeam, 1.2, x0 - 0.4, x1 + 0.4, cfg.seg(20));
    let posts = POSTS
        .into_iter()
        .map(|x| cyl(x, POST_Y, PH - 0.3, cfg.pick(1.1, 1.2), zbeam - PH + 0.3, cfg.seg(20)))
        .collect::<Vec<_>>();
    // 45-degree knee braces from the two outer posts to the beam
    let rb = cfg.r_haft(0.55);
    let braces = [[POSTS[0], 1.0], [POSTS[2], -1.0]]
        .into_iter()
        .map(|[x, s]| rod(v(x, POST_Y, zbeam - 4.0), v(x + s * 4.0, POST_Y, zbeam), rb, cfg.seg(12)))
        .collect::<Vec<_>>();
    union(&[vec![body], ribs, vec![beam], posts, braces].concat())
}

/// Straw bale with two twine grooves round it (resin) and a slightly eased top edge.
fn bale(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let b = hull(&[bx(x0, x1, y0, y1, z - 0.1, z + h - 0.5), bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, z + h - 0.01, z + h)]);
    if cfg.fdm {
        return b.clone();
    }
    let mut cuts: Vec<Manifold> = Vec::new();
    for t in [0.3, 0.7] {
        let x = x0 + (x1 - x0) * t;
        cuts.push(
            &bx(x - 0.2, x + 0.2, y0 - 1.0, y1 + 1.0, z + 0.5, z + h + 1.0)
                - &bx(x - 1.0, x + 1.0, y0 + 0.3, y1 - 0.3, z, z + h - 0.3),
        );
    }
    diff(&b, &cuts)
}

/// Stable: mud-brick manger full of fodder along the back wall, a low partition walling off the
/// tack corner (saddle on a bench), straw bales, fodder sacks and a water jar.
fn cs_interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (ix0, ix1) = (CS_CX - CS_HX + T, CS_CX + CS_HX - T);
    let (iy0, iy1) = (CS_CY - CS_HY + T, CS_CY + CS_HY - T);
    let mut parts: Vec<Manifold> = Vec::new();
    let (mx0, mx1, my0) = (ix0 - 0.2, -12.0, iy1 - 4.4);
    let mh = 7.5;
    let manger = rbox(cfg, mx0, mx1, my0, iy1 + 0.2, ZF - 0.1, ZF + mh, 1.0);
    let wt = cfg.pick(1.4, 1.6);
    let manger = &manger - &bx(mx0 + wt, mx1 - wt, my0 + wt, iy1 - 0.2, ZF + 3.0, ZF + mh + 1.0);
    parts.push(manger);
    parts.push(bx(mx0 + wt - 0.05, mx1 - wt + 0.05, my0 + wt - 0.05, iy1 - 0.15, ZF + 2.9, ZF + mh - 1.4));
    for x in arange(mx0 + wt + 1.8, mx1 - wt - 1.0, 3.0) {
        parts.push(heap(cfg, x + rng.uniform(-0.4, 0.4), (my0 + iy1) / 2.0, ZF + mh - 1.5, 1.7, rng.uniform(1.0, 1.8)));
    }
    // partition (rounded top) between the stalls and the tack corner, tied into the front wall
    let px = -11.4;
    let part = hull(&[
        bx(px, px + T, iy0 - 0.3, iy0 + 8.0, ZF - 0.1, ZF + 12.0),
        bx(px + 0.4, px + T - 0.4, iy0 - 0.3, iy0 + 7.6, ZF + 12.79, ZF + 12.8),
    ]);
    parts.push(part);
    // tack corner: saddle on a mud-brick bench, a coiled rope and a water jar
    let (bx0, bx1) = (px + T + 0.2, ix1 + 0.2);
    parts.push(bench(bx0, bx1, iy1 - 4.4, iy1 + 0.2, ZF, 5.0));
    let (sx, sy, sz) = ((bx0 + bx1) / 2.0, iy1 - 2.2, ZF + 5.0);
    let saddle = union(
        &[
            vec![hull(&[
                bx(sx - 2.4, sx + 2.4, sy - 1.6, sy + 1.6, sz - 0.1, sz + 1.0),
                bx(sx - 1.9, sx + 1.9, sy - 1.2, sy + 1.2, sz + 1.6, sz + 1.61),
            ])],
            [-1.0, 1.0]
                .into_iter()
                .map(|s| cyl(sx + s * 2.0, sy, sz + 0.5, cfg.pick(0.7, 0.8), 3.2, cfg.seg(16)))
                .collect::<Vec<_>>(),
            [-1.0, 1.0].into_iter().map(|s| sphere(1.1, cfg.seg(16)).translate(sx + s * 2.0, sy, sz + 3.7)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    parts.push(saddle);
    let rc = cfg.pick(0.6, 0.7);
    let coil = union(
        &(0..2)
            .map(|k| {
                &cyl(bx0 + 2.0, iy0 + 2.0, ZF + 0.9 * k as f64 - 0.1, 1.8, 0.9, cfg.seg(24))
                    - &cyl(bx0 + 2.0, iy0 + 2.0, ZF - 1.0, 1.8 - 2.0 * rc, 5.0, cfg.seg(24))
            })
            .collect::<Vec<_>>(),
    );
    parts.push(coil);
    parts.push(jar(cfg, ix1 - 1.6, iy0 + 1.8, ZF - 0.1, 1.7, 4.8, false));
    // straw bales stacked in the left front corner, fodder sacks by the manger end
    parts.push(bale(cfg, ix0 + 0.2, ix0 + 4.4, iy0 + 0.2, iy0 + 6.4, ZF, 3.6));
    parts.push(bale(cfg, ix0 + 0.4, ix0 + 4.2, iy0 + 0.6, iy0 + 6.0, ZF + 3.6, 3.4));
    parts.push(open_sack(cfg, -14.2, my0 - 2.4, ZF, 1.8, 3.4));
    union(&parts)
}

/// Corral fence of palm-trunk posts with two rails; a gate gap in the front with taller gate posts,
/// the left side open between the awning and the stable corner.
fn fence(cfg: &Cfg) -> Manifold {
    let rp = cfg.pick(1.0, 1.1);
    let rr = cfg.r_haft(0.55);
    let zr = [PH + 5.5, PH + 10.5];
    let zp = PH + 12.5;
    let runs = vec![
        [[F_X0, F_Y0], [GATE[0], F_Y0]],
        [[GATE[1], F_Y0], [F_X1, F_Y0]],
        [[F_X1, F_Y0], [F_X1, F_Y1]],
        [[F_X1, F_Y1], [F_X0, F_Y1]],
        [[F_X0, F_Y1], [F_X0, 7.0]],
        [[F_X0, -8.0], [F_X0, F_Y0]],
    ];
    let (mut posts, mut rails) = (Vec::new(), Vec::new());
    for [[ax, ay], [bx_, by]] in runs.iter().copied() {
        let l = (bx_ - ax).hypot(by - ay);
        let n = ((l / 6.6).ceil() as i64).max(1);
        let pts =
            (0..n + 1).map(|k| [ax + (bx_ - ax) * k as f64 / n as f64, ay + (by - ay) * k as f64 / n as f64]).collect::<Vec<_>>();
        for p in pts.iter().copied() {
            // runs share their corners
            if !posts.iter().any(|q: &[f64; 2]| len2(sub2(*q, p)) < 0.01) {
                posts.push(p);
            }
        }
        for z in zr {
            rails.push(rod(v(ax, ay, z), v(bx_, by, z), rr, cfg.seg(12)));
        }
    }
    let mut parts: Vec<Manifold> = Vec::new();
    for [x, y] in posts.iter().copied() {
        let tall = GATE.into_iter().any(|g| (x - g).abs() < 0.01) && (y - F_Y0).abs() < 0.01;
        let h = if tall { PH + 15.0 } else { zp };
        parts.push(cyl(x, y, PH - 0.3, rp, h - PH + 0.3, cfg.seg(16)));
        parts.push(sphere(rp, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, y, h));
    }
    // gate leaf swung open inside the corral against the front fence (two rails and three uprights)
    let gx = GATE[1];
    let lw = GATE[1] - GATE[0] - 0.6;
    let mut leaf = [PH + 3.0, PH + 9.0]
        .into_iter()
        .map(|z| rod(v(gx - 0.2, F_Y0 + 1.6, z), v(gx + lw, F_Y0 + 1.6, z), rr, cfg.seg(12)))
        .collect::<Vec<_>>();
    for d in [0.0, lw / 2.0, lw] {
        leaf.push(cyl(gx - 0.2 + d, F_Y0 + 1.6, PH - 0.3, cfg.r_haft(0.6), 9.9, cfg.seg(12)));
    }
    leaf.push(rod(v(gx, F_Y0 + 1.6, PH + 3.0), v(gx + lw / 2.0, F_Y0 + 1.6, PH + 9.0), rr, cfg.seg(12)));
    union(&[parts, rails, leaf].concat())
}

// ---------------------------------------------------------------- the turban
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The camel lies in the corral and faces the stable (-X); its left side is toward the front.
fn lying() -> Local {
    Local::new(v(26.5, -1.5, PH), rot(0.0, 0.0, -90.0), 1.0)
}

/// Its head, held high.
fn camel_head() -> Local {
    let k = lying();
    Local::new(k.p(0.0, -11.0, 13.6), k.r * rot(-8.0, 0.0, 0.0), 1.0)
}

/// Head of a camel, face toward -y: eyelids half shut, the lips pushed to one side.
fn camel_face(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.4, 1.9, 1.45]), 0.3),
        add(h.cone([0.0, -1.0, -0.1], [0.0, -3.6, -0.6], 1.2, 0.95), 0.3),
        add(h.ell([0.0, -4.0, -0.5], [1.1, 0.95, 0.75]), 0.15),
        add(h.ell([0.3, -3.8, -1.35], [0.9, 0.9, 0.5]), 0.08),
        add(h.ell([0.0, 0.5, 1.3], [0.85, 1.1, 0.7]), 0.15), // tuft
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([1.1 * s, -0.8, 0.5], cfg.pick(0.58, 0.65)), 0.06));
        o.push(add(h.vine(&[[1.0 * s, 0.9, 0.9], [1.6 * s, 1.3, 1.6], [1.8 * s, 1.5, 2.3]], &[0.5, 0.55, cfg.r_feature(0.35)]), 0.1));
        if !cfg.fdm {
            // the edge of the lid, across the middle of the eye
            o.push(sub(h.vine(&[[1.3 * s, -1.4, 0.45], [1.68 * s, -0.95, 0.5], [1.65 * s, -0.4, 0.45]], &[0.12; 3]), 0.02));
            o.push(sub(h.cone([0.3 * s, -4.95, -0.2], [0.65 * s, -4.75, 0.1], 0.14, 0.14), 0.03));
        }
    }
    o
}

/// The camel: legs folded under it, a saddle cloth behind the hump, its cheek full.
fn camel(cfg: &Cfg) -> Vec<Op> {
    let k = lying();
    let mut o = vec![
        add(k.ell([0.0, 0.0, 4.4], [3.3, 6.3, 3.7]), 0.0),
        add(k.ell([0.0, -3.6, 4.6], [2.8, 2.9, 3.5]), 0.5),
        add(k.ell([0.0, 3.8, 4.2], [2.9, 2.7, 3.5]), 0.5),
        // hump, a little to the side
        add(k.cone([0.0, 0.2, 7.0], [0.25, 0.7, 10.6], 2.6, 1.3), 0.7),
        add(k.vine(&[[0.0, 6.0, 5.4], [0.5, 7.0, 4.0], [0.9, 7.1, 2.4]], &[0.75, 0.55, 0.7]), 0.12),
        // neck in a bow
        add(k.vine(&[[0.0, -4.8, 5.2], [0.0, -7.8, 4.6], [0.0, -10.0, 6.6], [0.0, -10.7, 10.0], [0.0, -10.8, 13.0]], &[2.3, 1.75, 1.45, 1.3, 1.25]), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // fore leg: on its knee, the shin back
        o.push(add(k.cone([2.0 * s, -3.8, 3.6], [2.5 * s, -5.8, 1.1], 1.6, 1.05), 0.3));
        o.push(add(k.cone([2.5 * s, -5.8, 0.9], [2.9 * s, -2.2, 0.7], 1.0, 0.8), 0.1));
        o.push(add(k.ell([2.9 * s, -1.6, 0.5], [0.95, 1.2, 0.75]), 0.1));
        // hind leg
        o.push(add(k.ell([2.5 * s, 3.8, 2.9], [1.5, 2.8, 2.6]), 0.3));
        o.push(add(k.cone([3.2 * s, 5.6, 0.9], [3.3 * s, 2.4, 0.7], 0.95, 0.8), 0.1));
        o.push(add(k.ell([3.3 * s, 1.7, 0.5], [0.95, 1.2, 0.75]), 0.1));
    }
    // wool: on the hump, down the throat
    for (y, z) in [(-1.7, 9.0), (0.7, 12.0), (2.6, 9.4)] {
        o.push(add(k.cone([0.1, y, z - 0.6], [0.25, y + 0.5, z + 0.5], 0.8, cfg.r_feature(0.4)), 0.15));
    }
    for (y, z) in [(-9.3, 4.4), (-11.1, 5.8), (-12.0, 7.8), (-12.0, 9.8)] {
        o.push(add(k.cone([0.0, y, z], [0.0, y - 0.35, z - 1.5], 0.65, cfg.r_feature(0.4)), 0.12));
    }
    o.extend(camel_face(cfg, &camel_head()));
    if !cfg.fdm {
        // the seam of the lips above the cloth
        let h = camel_head();
        o.push(sub(h.vine(&[[-1.1, -3.2, -0.95], [-0.7, -4.6, -1.05], [0.7, -4.6, -1.05], [1.15, -3.2, -0.95]], &[0.12; 4]), 0.02));
    }
    o
}

/// The driver before it, facing it (+X): he leans back with all his weight and hangs on the cloth.
fn driver(cfg: &Cfg) -> Vec<Op> {
    // x to his left, which is +Y
    let k = Local::new(v(5.4, -1.5, PH), rot(0.0, 0.0, 90.0), 1.0);
    let thin = cfg.r_feature(0.34);
    let mut o = vec![
        // shirt down to the knees, sash, chest, neck
        add(k.ell([0.0, 3.9, 11.4], [2.6, 1.8, 2.1]), 0.0),
        add(k.cone([0.0, 3.7, 10.8], [0.0, 2.3, 6.8], 1.9, 2.0), 0.4),
        add(k.cone([0.0, 2.2, 6.6], [0.0, 1.2, 3.9], 2.1, 2.5), 0.4),
        add(Ring(k.p(0.0, 2.6, 7.8), k.dir(0.0, 0.33, 0.94), 1.85, cfg.pick(0.45, 0.55)), 0.05),
        add(k.cone([0.0, 4.1, 12.8], [0.0, 4.1, 14.8], 1.0, 0.95), 0.3),
    ];
    for s in [-1.0, 1.0] {
        let (hip, ankle) = (k.p(1.0 * s, 2.0, 6.2), k.p(1.5 * s, -2.0, 1.2));
        let (knee, _) = two_bone(hip, ankle, 3.7, 3.5, k.dir(0.2 * s, -0.7, 0.8));
        o.push(add(Cone(hip, knee, 1.45, 1.15), 0.3));
        o.push(add(Cone(knee, ankle, 0.95, 0.68), 0.15));
        // foot on its heel; the left one is bare
        o.push(add(k.sphere([1.5 * s, -2.0, 0.45], 0.8), 0.1));
        if s < 0.0 {
            o.push(add(k.vine(&[[-1.5, -2.0, 0.5], [-1.7, -3.7, 1.2], [-1.75, -4.4, 2.1]], &[0.8, 0.8, thin]), 0.1));
        } else {
            o.push(add(k.cone([1.5, -2.0, 0.5], [1.7, -3.5, 1.2], 0.62, 0.7), 0.1));
            for x in cfg.choose(vec![-0.55, -0.18, 0.18, 0.55], vec![-0.45, 0.45]) {
                o.push(add(k.cone([1.7 + x, -3.6, 1.3], [1.72 + 1.2 * x, -4.2, 1.7], thin, thin), 0.04));
            }
        }
    }

    // both fists on the cloth, one before the other
    let (near, far) = (k.p(-0.2, -1.6, 12.4), k.p(0.1, -3.2, 12.6));
    for (s, hand) in [(-1.0, far), (1.0, near)] {
        let shoulder = k.p(2.4 * s, 3.8, 12.4);
        let (elbow, wrist) = two_bone(shoulder, hand, 4.0, 3.9, k.dir(0.8 * s, 0.0, -1.0));
        o.push(add(Sphere(shoulder, 1.2), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.1, 1.0), 0.2));
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.35), 1.0, 1.15), 0.12));
        o.push(add(Cone(elbow, wrist, 0.75, 0.6), 0.1));
        o.push(add(Sphere(hand, 0.95), 0.12));
    }

    // the head thrown back, teeth clenched, a mustache; one turn of the cloth left on it
    let h = Local::new(k.p(0.0, 4.0, 16.3), k.r * rot(-10.0, 0.0, 0.0), 0.95);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, 0.0), (0.7, 0.6), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(h.vine(&[[0.1 * s, -2.25, -0.9], [0.9 * s, -2.05, -0.95], [1.6 * s, -1.6, -0.5]], &[0.4, 0.38, thin]), 0.05));
    }
    let r = cfg.pick(0.5, 0.6);
    let turn = [[0.4, 2.1, 0.2], [-1.6, 1.4, 0.7], [-2.0, -0.3, 1.2], [-0.8, -1.9, 1.5], [1.0, -1.8, 1.8], [2.0, -0.2, 1.9], [1.4, 1.5, 1.4], [-0.2, 2.2, 0.8]];
    o.push(add(h.vine(&turn, &[r]), 0.05));
    // the cloth: from the back of the head over his right shoulder to the fists, and on into the mouth of the camel, in folds
    let c = camel_head();
    let bite = c.p(0.2, -4.0, -1.0);
    let slack = [h.p(0.3, 2.1, 0.1), k.p(-1.9, 5.0, 14.0), k.p(-2.5, 3.2, 14.0), k.p(-1.4, 0.4, 12.9), near, far];
    let slack: Vec<[f64; 3]> = slack.iter().map(|p| p.0).collect();
    let world = Local::new(V3([0.0; 3]), M3::ID, 1.0);
    o.push(add(world.vine(&slack, &[r]), 0.05));
    for d in [-0.62, 0.0, 0.62] {
        let mid = far.lerp(bite, 0.5) + v(0.0, 0.3 * d, 1.3 * d - 0.2);
        o.push(add(world.vine(&[far.0, mid.0, (bite + v(0.0, 0.0, 0.5 * d)).0], &[r]), 0.1));
    }
    // what it has not swallowed yet hangs out at the side
    o.push(add(c.vine(&[[0.4, -3.9, -1.2], [1.5, -4.0, -1.7], [1.7, -3.9, -3.2], [1.4, -3.8, -4.8]], &[r, r, r + 0.1, r]), 0.05));
    o
}

/// The calf at the front of the corral, facing the same way as the camel, the slipper in its mouth.
fn calf(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(25.0, -13.4, PH), rot(0.0, 0.0, -90.0), 1.0);
    let shin = cfg.pick(0.52, 0.62);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 6.8], [1.6, 2.8, 1.7]), 0.0),
        add(k.cone([0.0, 0.2, 7.8], [0.1, 0.4, 9.1], 1.2, 0.75), 0.35),
        add(k.vine(&[[0.0, 2.5, 7.4], [0.2, 3.3, 6.6], [0.3, 3.4, 5.4]], &[0.5, 0.48, 0.5]), 0.1),
        add(k.vine(&[[0.0, -2.0, 7.0], [0.0, -3.7, 6.8], [0.0, -4.7, 8.2], [0.0, -4.9, 10.2]], &[1.2, 0.95, 0.85, 0.8]), 0.3),
    ];
    for s in [-1.0, 1.0] {
        let fore = [[0.8 * s, -1.8, 6.0], [0.9 * s, -1.9, 3.3], [0.95 * s, -1.8, 0.4]];
        let hind = [[0.85 * s, 1.8, 6.2], [0.95 * s, 1.2, 3.7], [1.0 * s, 2.1, 0.4]];
        for (leg, r) in [(fore, 0.85), (hind, 1.05)] {
            o.push(add(k.cone(leg[0], leg[1], r, shin + 0.1), 0.2));
            o.push(add(k.cone(leg[1], leg[2], shin + 0.1, shin), 0.08));
            let [x, y, _] = leg[2];
            o.push(add(k.ell([x, y - 0.2, 0.05], [0.75, 0.95, 0.6]), 0.08));
        }
    }
    let h = Local::new(k.p(0.0, -5.2, 10.8), k.r * rot(6.0, 0.0, 0.0), 0.72);
    o.extend(camel_face(cfg, &h));
    // slipper across the mouth, its point turned up
    o.push(add(h.ell([0.2, -4.7, -1.1], [2.6, 0.95, 0.75]), 0.05));
    o.push(add(h.vine(&[[-1.9, -4.7, -1.1], [-3.1, -4.7, -0.8], [-3.2, -4.7, 0.3]], &[0.8, 0.65, cfg.r_feature(0.36) / 0.72]), 0.1));
    if !cfg.fdm {
        o.push(sub(h.ell([1.3, -4.75, -0.3], [1.05, 0.6, 0.55]), 0.05));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each guest is one body that stands on the sand inside the corral; only the cloth joins the camel and its driver.
    #[test]
    fn the_turban_holds() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [camel, driver, calf] = [camel(cfg), driver(cfg), calf(cfg)].map(|o| sculpted(cfg, &o));
            let corral = union(&[
                fence(cfg),
                awning(cfg),
                bx(24.0, 35.6, 14.0, 21.0, PH, 8.0),   // trough
                bx(5.0, 13.6, 10.0, 22.0, PH, 8.0),    // fodder
                bx(28.0, 35.0, -21.2, -18.0, PH, 6.0), // bundle
            ]);
            for (name, m) in [("camel", &camel), ("driver", &driver), ("calf", &calf)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] < PH - 0.1 && b[2] > 0.4 && b[3] < F_X1 - 1.2, "{name} {b:?}, fdm {fdm}");
                assert!((m ^ &corral).is_empty(), "{name} in the fence or the fodder, fdm {fdm}");
            }
            let bite = &camel ^ &driver;
            assert!(!bite.is_empty() && bounds(&bite)[2] > PH + 7.0, "{:?}, fdm {fdm}", bounds(&bite));
            assert!((&calf ^ &camel).is_empty() && (&calf ^ &driver).is_empty(), "fdm {fdm}");
        }
    }
}
