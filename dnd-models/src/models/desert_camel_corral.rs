//! Camel Stable (3x2). Pieces: base (plate, stable walls and fittings, awning, corral, trough,
//! fodder), roof.
use crate::geom::v;
use crate::kits::desert::{
    bench, civic_vigas, door, heap, open_sack, pebbles, pointed_lattice, prism_yz, rbox, roof_lid, shell, trough, works_clip,
};
use crate::kits::village::{arange, bx, cyl, cyl_x, diff, hull, jar, len2, rod, sphere, sub2, union, G, T};
use crate::kits::village_terrain::sand_plate;
use crate::rng::Rng;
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
