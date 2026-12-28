//! Forest Treetop Village (#314): Woodcarver's Workshop (#325, `forest_woodcarver`, 2x2).
//!
//! A living-tree workshop open to the front. Four barked corner trunks (the two front ones with buttress
//! roots) carry a plank back wall, a left wall with a round window (ring frame and cross mullion) and a low
//! right wall that leaves the bench in view; a wall-top ring beam and a front lintel carved with nine leaf
//! scrolls seat the roof. Inside, a plank floor, a tool rack on the back wall (four chisels, a mallet and a
//! saw hanging from a batten) between three carved panels (leaf, spiral, owl face), a workbench with a
//! half-carved figure, a mallet and curled shavings, a shaving pile on the floor and a chopping stump with a
//! hand axe. In the yard: a stack of three barked logs with end-grain rings and chocks, a carved sign post
//! with stacked knobs and an acorn finial, and toadstools on the moss plate. The leaf-shingled gable roof is a
//! separate piece that locates on the wall tops.
//!
//! Detail pass: a spring-pole lathe, a carved owl on the low wall and a sawhorse with a log being sawn.
//! Two printed pieces: workshop (plate, building and yard) and roof. Units mm, Z up, front = -Y.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::forest::{glade_plate, rock, toadstool, PH};
use crate::kits::village::{arange, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, place, rod, sphere, union, CLEAR, G, T};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf_spray};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const HW: f64 = 34.8;
const ZF: f64 = 2.8;
/// inner face of the back wall
const YB: f64 = 15.8;
const YC: f64 = 2.5;
const W: f64 = 42.4;
const DP: f64 = 34.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(325);
    let hx = G - 0.05;
    let clip = bx(-hx, hx, -hx, hx, -1.0, 200.0);
    let shop = workshop(cfg, &mut rng).translate(0.0, YC, 0.0);
    let yard_ = yard(cfg, &mut rng);
    let keep = vec![
        [-15.0, YC, 19.0],
        [0.0, YC, 19.0],
        [15.0, YC, 19.0],
        [10.0, -20.4, 10.0],
        [-18.0, -21.0, 4.5],
        [23.0, -10.5, 2.5],
        [22.8, -3.5, 2.5],
        [23.4, 7.0, 2.5],
        [22.6, -18.0, 2.5],
    ];
    let plate = glade_plate(cfg, &mut rng, &keep);
    let workshop_ = &union(&[plate, shop, yard_]) ^ &clip;
    let roof_ = &roof(cfg, &mut rng).translate(0.0, YC, 0.0) ^ &clip;
    Ok(Built { pieces: vec![("workshop", workshop_), ("roof", roof_)], info: Vec::new() })
}

fn panels(cfg: &Cfg) -> Manifold {
    let fw = cfg.pick(0.7, 1.0);
    let (z0, z1) = (ZF + 13.0, ZF + 23.0);
    let zc = (z0 + z1) / 2.0;
    let (ya, yb) = (14.8, 15.9);
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [-12.0, 0.0, 12.0] {
        parts.push(bx(x - 4.0, x + 4.0, ya, yb, z0, z1));
        parts.push(
            &bx(x - 4.0, x + 4.0, ya - 0.5, ya + 0.1, z0, z1)
                - &bx(x - 4.0 + fw, x + 4.0 - fw, ya - 1.0, ya + 1.0, z0 + fw, z1 - fw),
        );
    }
    let sg = cfg.seg(16);
    // leaf with midrib groove
    let leaf = sphere(1.0, sg).scale(2.6, 0.5, 1.4);
    let rib = bx(-2.4, 2.4, -0.5, -0.5 + cfg.pick(0.2, 0.2) + 0.05, -cfg.pick(0.15, 0.25), cfg.pick(0.15, 0.25));
    let leaf = (&leaf - &rib).rotate(0.0, 60.0, 0.0).translate(-12.0, ya, zc);
    parts.push(leaf);
    // spiral
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(0.0, 4.0 * PI, 14) {
        let r = 0.25 * a;
        pts.push(v(r * a.cos(), ya, zc + r * a.sin()));
    }
    parts.push(chain(&pts, &[cfg.r_haft(0.45)], cfg.seg(12)));
    // owl face
    for ex in [-1.6, 1.6] {
        parts.push(
            &cyl_y(12.0 + ex, zc + 1.2, 1.3, ya - 0.5, ya + 0.3, cfg.seg(24))
                - &cyl_y(12.0 + ex, zc + 1.2, 0.6, ya - 1.0, ya + 1.0, cfg.seg(24)),
        );
    }
    let top = bx(12.0 - 0.7, 12.0 + 0.7, ya - 0.5, ya + 0.3, zc - 0.5, zc + 0.1);
    let bot = bx(12.0 - 0.25, 12.0 + 0.25, ya - 0.5, ya + 0.3, zc - 2.4, zc - 2.0);
    parts.push(hull(&[top, bot]));
    union(&parts)
}

fn tools(cfg: &Cfg) -> Manifold {
    let y = 15.2;
    let zb = ZF + 26.0;
    let rb = cfg.r_haft(0.6);
    let mut parts = vec![rod(v(-16.0, y, zb), v(16.0, y, zb), rb, cfg.seg(16))];
    // batten brackets to the wall
    for x in [-16.0, 16.0] {
        parts.push(bx(x - 0.8, x + 0.8, y - 0.8, YB + 0.3, zb - 0.9, zb + 0.9));
    }
    for x in [-14.0, -11.0, -8.0, -5.0] {
        parts.push(cyl(x, y, zb - 3.6, 0.9, 3.6, cfg.seg(16)));
        parts.push(rod(v(x, y, zb - 3.4), v(x, y, zb - 7.4), cfg.r_haft(0.4), cfg.seg(12)));
    }
    parts.push(rod(v(3.0, y, zb), v(3.0, y, zb - 5.5), cfg.r_haft(0.45), cfg.seg(12)));
    parts.push(cyl_x(y, zb - 5.8, 1.5, 3.0 - 2.25, 3.0 + 2.25, cfg.seg(20)));
    let bt = cfg.pick(1.0, 1.2);
    let (bz0, bz1) = (zb - 3.4, zb - 0.4);
    parts.push(bx(9.0, 15.0, y - bt / 2.0, y + bt / 2.0, bz0, bz1));
    let hole = cfg.pick(1.2, 0.8);
    let frame = &bx(14.7, 17.2, y - bt / 2.0, y + bt / 2.0, bz0 - 0.2, bz0 + 2.3)
        - &bx(
            14.7 + (2.5 - hole) / 2.0,
            17.2 - (2.5 - hole) / 2.0,
            y - 2.0,
            y + 2.0,
            bz0 - 0.2 + (2.5 - hole) / 2.0,
            bz0 + 2.3 - (2.5 - hole) / 2.0,
        );
    parts.push(frame);
    parts.push(rod(v(10.5, YB + 0.3, bz1 - 0.6), v(10.5, y - 0.2, bz1 - 0.6), cfg.r_haft(0.5), cfg.seg(12)));
    union(&parts)
}

/// Shaving curl: six points along a half circle of radius r, arching up from z0.
fn curl(cfg: &Cfg, cx: f64, cy: f64, z0: f64, yaw: f64, rng: &mut Rng, r: f64) -> Manifold {
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(0.0, PI, 6) {
        let (x, z) = (r * a.cos(), r * a.sin() * rng.uniform(0.8, 1.1));
        pts.push(v(cx + x * yaw.cos(), cy + x * yaw.sin(), z0 + z));
    }
    chain(&pts, &[cfg.r_haft(0.35)], cfg.seg(12))
}

fn bench(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (zt0, zt1) = (ZF + 9.0, ZF + 10.5);
    let mut parts = vec![bx(-8.0, 10.0, 4.0, 9.0, zt0, zt1)];
    for x0 in [-7.2, 7.6] {
        for y0 in [4.8, 6.6] {
            parts.push(bx(x0, x0 + 1.6, y0, y0 + 1.6, ZF - 0.1, zt0 + 0.1));
        }
    }
    for y0 in [4.8, 6.6] {
        parts.push(bx(-7.2, 9.2, y0 + 0.2, y0 + 1.4, ZF + 3.0, ZF + 4.4));
    }
    // half-carved figure
    let mut fig = bx(-4.5, -1.5, 5.0, 8.0, zt1 - 0.1, zt1 + 5.0);
    for k in 0..3 {
        fig = &fig
            - &bx(
                -1.5 - 0.4,
                -1.0,
                5.0 + k as f64 * 1.0 + 0.1,
                5.0 + k as f64 * 1.0 + 0.9,
                zt1 + 0.8 + k as f64 * 1.2,
                zt1 + 1.8 + k as f64 * 1.2,
            )
            .rotate(0.0, 0.0, 0.0);
    }
    let head = sphere(1.6, cfg.seg(20)).translate(-3.0, 6.5, zt1 + 5.4);
    parts.extend([fig, head]);
    // lying mallet
    let zc = zt1 + 1.1;
    parts.extend([
        cyl_x(7.5, zc, 1.2, 3.5, 6.5, cfg.seg(20)),
        rod(v(5.0, 7.5, zc), v(5.0, 4.6, zc), cfg.r_haft(0.45), cfg.seg(12)),
    ]);
    for [cx, cy] in [[-0.5, 5.0], [1.5, 8.0], [7.8, 5.2], [8.3, 8.0], [-6.5, 8.0]] {
        parts.push({
            let yaw_a = rng.uniform(0.0, PI);
            curl(cfg, cx, cy, zt1 + 0.0, yaw_a, rng, 1.2)
        });
    }
    // shaving pile on the floor
    for _ in 0..12 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 3.2));
        parts.push({
            let yaw_a = rng.uniform(0.0, PI);
            curl(cfg, 2.0 + r * a.cos(), 6.5 + r * a.sin(), ZF + 0.0, yaw_a, rng, 1.2)
        });
    }
    union(&parts)
}

fn stump(cfg: &Cfg) -> Manifold {
    let (sx, sy) = (-13.0, -6.0);
    let zt = ZF + 6.0;
    let st = cone(sx, sy, ZF - 0.1, 3.2, 3.0, 6.1, cfg.seg(40));
    let w = cfg.pick(0.3, 0.6);
    let cuts = [2.1, 1.0]
        .into_iter()
        .map(|r| &cyl(sx, sy, zt - 0.3, r + w, 1.0, cfg.seg(40)) - &cyl(sx, sy, zt - 1.0, r, 3.0, cfg.seg(40)))
        .collect::<Vec<_>>();
    let st = diff(&st, &cuts);
    let handle = rod(v(sx, sy, ZF + 7.5), v(-9.5, -8.0, ZF + 12.0), cfg.r_haft(0.5), cfg.seg(12));
    let thick = bx(sx - 0.4, sx + 0.4, sy - 1.3, sy + 1.3, ZF + 7.0, ZF + 9.4);
    let edge = bx(sx + 0.7, sx + 0.7 + cfg.pick(0.6, 1.0), sy - 1.5, sy + 1.5, zt - 1.0, zt + 1.4);
    union(&[st, handle, hull(&[thick, edge])])
}

/// Spring-pole lathe along the low right wall: a bed of two rails on four legs, two poppets, a turned
/// workpiece with beads between them, a treadle on the floor, and a springy pole from the wall top whose
/// cord runs down round the workpiece to the treadle.
fn pole_lathe(cfg: &Cfg) -> Manifold {
    let rl = cfg.r_haft(0.55);
    let zb = ZF + 7.5;
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [13.6, 16.4] {
        parts.push(bx(x - 0.6, x + 0.6, -12.0, -1.0, zb - 1.2, zb));
        for y in [-11.2, -1.8] {
            parts.push(bx(x - 0.55, x + 0.55, y - 0.55, y + 0.55, ZF - 0.1, zb - 1.1));
        }
    }
    for y in [-10.0, -3.4] {
        parts.push(bx(13.2, 16.8, y - 0.8, y + 0.8, zb - 0.1, zb + 4.2));
    }
    let zc = zb + 3.0;
    let mut wp = vec![cyl_y(15.0, zc, 0.9, -9.3, -4.1, cfg.seg(16))];
    for y in [-8.2, -6.7, -5.2] {
        wp.push(sphere(1.0, cfg.seg(16)).scale(1.25, 0.6, 1.25).translate(15.0, y, zc));
    }
    parts.extend(wp);
    // treadle hinged at the floor, cord to the pole tip, the pole from the low wall top
    let tt = cfg.pick(0.8, 1.1);
    parts.push(hull(&[bx(10.4, 11.0, -7.2, -5.8, ZF - 0.1, ZF - 0.1 + tt), bx(15.4, 16.0, -7.2, -5.8, ZF + 1.4, ZF + 1.4 + tt)]));
    let tip = [15.6, -6.0, ZF + 21.0];
    parts.push(rod(v(19.2, 6.0, ZF + 10.9), V3(tip), cfg.r_haft(0.75), cfg.seg(12)));
    parts.push(rod(v(19.2, 6.0, ZF + 10.0), v(19.2, 6.0, ZF + 12.0), rl, cfg.seg(12)));
    let rc = cfg.pick(0.45, 0.6);
    parts.push(rod(V3(tip), v(15.6, -6.0, zc + 0.8), rc, cfg.seg(12)));
    parts.push(rod(v(15.6, -6.0, zc - 0.8), v(15.7, -6.5, ZF + 1.4 + tt), rc, cfg.seg(12)));
    union(&parts)
}

/// Finished carved owl standing on the low right wall top: a round body, a head with ear tufts, two
/// sunken eye discs, a beak and folded-wing grooves (resin).
fn owl(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(20)).scale(1.4, 1.2, 1.8).translate(x, y, z + 1.6);
    let head = sphere(1.25, cfg.seg(20)).translate(x, y - 0.1, z + 3.9);
    let tufts = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull(&[
                sphere(0.5, 10).translate(x + s * 0.7, y, z + 4.5),
                sphere(cfg.pick(0.2, 0.45), 8).translate(x + s * 1.1, y, z + 5.7),
            ])
        })
        .collect::<Vec<_>>();
    let beak = sphere(1.0, 10).scale(0.3, 0.4, 0.45).translate(x, y - 1.25, z + 3.6);
    let owl = union(&[vec![body, head, beak], tufts].concat());
    let mut cuts = [-1.0, 1.0].into_iter().map(|s| cyl_y(x + s * 0.5, z + 4.1, 0.42, y - 2.0, y - 0.95, 16)).collect::<Vec<_>>();
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            cuts.push(bx(x + s * 1.0 - 0.12, x + s * 1.0 + 0.12, y - 2.0, y - 0.2, z + 0.6, z + 2.6));
        }
    }
    diff(&owl, &cuts)
}

/// Sawhorse with a log across it and a bow saw standing in a half-made cut.
fn sawhorse(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let rl = cfg.r_haft(0.55);
    let zt = ZF + 5.0;
    let mut parts = vec![bx(x - 4.0, x + 4.0, y - 0.6, y + 0.6, zt - 0.6, zt + 0.6)];
    for xe in [x - 3.0, x + 3.0] {
        for s in [-1.0, 1.0] {
            parts.push(rod(v(xe, y, zt), v(xe + 0.4 * s, y + 2.0 * s, ZF - 0.2), rl, cfg.seg(10)));
        }
    }
    let lz = zt + 0.6 + 1.6;
    let log = cyl_x(y, lz, 1.7, x - 5.5, x + 5.5, cfg.seg(24));
    let log = &log - &bx(x + 1.6, x + 1.6 + cfg.pick(0.4, 0.8), y - 3.0, y + 3.0, lz - 0.4, lz + 3.0);
    parts.push(log);
    let bt = cfg.pick(0.6, 1.0);
    let sx = x + 1.6 + cfg.pick(0.2, 0.4);
    let blade = bx(sx - bt / 2.0, sx + bt / 2.0, y - 3.0, y + 3.0, lz - 0.3, lz + 0.5);
    let frame = vec![
        rod(v(sx, y - 3.0, lz), v(sx, y - 3.0, lz + 5.0), rl, cfg.seg(10)),
        rod(v(sx, y + 3.0, lz), v(sx, y + 3.0, lz + 5.0), rl, cfg.seg(10)),
        rod(v(sx, y - 3.0, lz + 5.0), v(sx, y + 3.0, lz + 5.0), cfg.r_haft(0.45), cfg.seg(10)),
        rod(v(sx, y, lz + 0.4), v(sx, y, lz + 5.0), cfg.r_haft(0.45), cfg.seg(10)),
    ];
    union(&[parts, vec![blade], frame].concat())
}

fn workshop(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z_post = |z: f64| 2.8 - 0.6 * (z - PH) / (HW - PH);
    let mut parts = vec![
        &bx(-20.0, 20.0, -16.6, 16.6, PH - 0.2, ZF)
            - &union(
                &arange(-15.0, 16.0, 3.0)
                    .into_iter()
                    .map(|y| bx(-20.5, 20.5, y - 0.15, y + 0.15, ZF - 0.3, ZF + 1.0))
                    .collect::<Vec<_>>(),
            ),
    ];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(bark_trunk(cfg, sx * 19.0, sy * 15.0, PH - 0.3, HW, &z_post, rng, 8, None));
        }
    }
    let roots_ = union(&[
        buttress_roots(cfg, -19.0, -15.0, 2.8, &[200.0, 245.0, 290.0], rng, 6.0, 4.0, 2.0),
        buttress_roots(cfg, 19.0, -15.0, 2.8, &[250.0, 295.0, 340.0], rng, 6.0, 4.0, 2.0),
    ]);
    parts.push(roots_);
    let (zg0, zg1) = (ZF + 0.5, HW - 3.5);
    // back wall
    let back = &bx(-19.0, 19.0, YB, 18.2, PH - 0.1, HW)
        - &union(
            &arange(-16.9, 17.0, 2.6)
                .into_iter()
                .map(|x| bx(x - 0.15, x + 0.15, YB - 0.35, YB + 0.05, zg0, zg1))
                .collect::<Vec<_>>(),
        );
    parts.push(back);
    // left wall with window
    let left = &bx(-20.4, -18.0, -15.0, 15.8, PH - 0.1, HW)
        - &union(
            &arange(-13.0, 15.0, 2.6).into_iter().map(|y| bx(-18.35, -17.95, y - 0.15, y + 0.15, zg0, zg1)).collect::<Vec<_>>(),
        );
    let hole = cyl_x(2.0, ZF + 18.0, 3.4, -25.0, -15.0, cfg.seg(40));
    let ring = &cyl_x(2.0, ZF + 18.0, 4.6, -21.6, -20.0, cfg.seg(40)) - &hole;
    let mw = cfg.pick(0.9, 1.2);
    let mull = vec![
        bx(-20.4, -18.0, 2.0 - mw / 2.0, 2.0 + mw / 2.0, ZF + 18.0 - 3.6, ZF + 18.0 + 3.6),
        bx(-20.4, -18.0, 2.0 - 3.6, 2.0 + 3.6, ZF + 18.0 - mw / 2.0, ZF + 18.0 + mw / 2.0),
    ];
    parts.push(union(&[vec![&left - &hole, ring], mull].concat()));
    parts.push(bx(18.0, 20.4, -15.0, 15.8, PH - 0.1, ZF + 11.0));
    // ring beams
    let zb = HW - 3.2;
    parts.extend([bx(-19.0, 19.0, YB, 18.2, zb, HW), bx(-20.4, -18.0, -17.0, 18.2, zb, HW), bx(18.0, 20.4, -17.0, 18.2, zb, HW)]);
    let lint = bx(-19.0, 19.0, -17.0, -14.6, zb, HW);
    let mut scr: Vec<Manifold> = Vec::new();
    for (k, x) in linspace(-16.0, 16.0, 9).enumerate() {
        let lf = sphere(1.0, cfg.seg(16)).scale(1.6, 0.5, 0.9).rotate(0.0, if k % 2 != 0 { 30.0 } else { -30.0 }, 0.0);
        scr.push(lf.translate(x, -16.9, HW - 1.6));
    }
    parts.push(union(&[vec![lint], scr].concat()));
    parts.extend([panels(cfg), tools(cfg), bench(cfg, rng), stump(cfg)]);
    // detail pass: spring-pole lathe, a carved owl on the low wall, a sawhorse with a log being sawn
    parts.extend([pole_lathe(cfg), owl(cfg, 19.2, -12.0, ZF + 11.0), sawhorse(cfg, 0.0, -9.0)]);
    union(&parts)
}

fn logs(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for [y, z] in [[-22.6, PH + 1.9], [-18.2, PH + 1.9], [-20.4, PH + 5.3]] {
        let lg = cyl_x(y, z, 2.2, 2.0, 18.0, cfg.seg(32));
        let rr = cfg.r_haft(0.4);
        for j in 0..6 {
            let a = 2.0 * PI * j as f64 / 6.0 + 0.4;
            let c = 2.2 + 0.35 - rr;
            out.push(rod(v(2.3, y + c * a.cos(), z + c * a.sin()), v(17.7, y + c * a.cos(), z + c * a.sin()), rr, cfg.seg(8)));
        }
        let w = cfg.pick(0.3, 0.5);
        let mut cuts: Vec<Manifold> = Vec::new();
        for [xe, d_] in [[2.0, 1.0], [18.0, -1.0]] {
            let xa = if d_ > 0.0 { xe - 1.0 } else { xe - 0.3 };
            let xb = if d_ > 0.0 { xe + 0.3 } else { xe + 1.0 };
            for r0 in [1.4, 0.6] {
                cuts.push(&cyl_x(y, z, r0 + w, xa, xb, cfg.seg(32)) - &cyl_x(y, z, r0, xa - 1.0, xb + 1.0, cfg.seg(32)));
            }
        }
        out.push(diff(&lg, &cuts));
    }
    union(&out)
}

fn yard(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![logs(cfg)];
    out.push(rock(cfg, 0.9, -22.6, PH - 0.3, 1.8, 1.8, 2.4, rng, 0.0));
    out.push(rock(cfg, 19.4, -18.2, PH - 0.3, 1.8, 1.8, 2.4, rng, 0.0));
    let (sx, sy) = (-18.0, -21.0);
    let sg = cfg.seg(32);
    out.push(cyl(sx, sy, PH - 0.3, 1.6, 20.3, sg));
    for dz in [6.0, 10.0, 14.0, 18.0] {
        out.push(sphere(1.9, cfg.seg(20)).translate(sx, sy, PH + dz));
    }
    out.push(sphere(2.2, cfg.seg(24)).scale(1.0, 1.0, 1.15).translate(sx, sy, PH + 22.0));
    out.push(cone(sx, sy, PH + 23.2, 2.3, 1.5, 1.6, sg));
    out.push(sphere(0.8, cfg.seg(12)).translate(sx, sy, PH + 25.0));
    for [x, y, h, rc] in [[23.0, -10.5, 2.2, 1.6], [22.8, -3.5, 1.6, 1.2], [23.4, 7.0, 2.0, 1.4], [22.6, -18.0, 1.5, 1.2]] {
        out.push(toadstool(cfg, x, y, PH - 0.2, h, rc));
    }
    union(&out)
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let tp = 1.0;
    let (roof, info) = gable_roof(cfg, W, DP, HW, rng, 45.0, "shingle", 2.6, 2.0, T, "plank", None, None, 3.0, None);
    let p = 45.0_f64.to_radians();
    let tv = T / p.cos();
    let ye = DP / 2.0 + 2.6;
    let r_top = info.ridge_top;
    let sl = ye / p.cos();
    let t = cfg.pick(0.6, 0.75);
    let base_leaf = sphere(1.0, cfg.seg(16)).scale(1.7, 2.4, t);
    let mut leaves: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let dir = v(0.0, -s * p.cos(), p.sin());
        let n = v(0.0, s * p.sin(), p.cos());
        let big_x = dir.cross(n);
        let big_a = M3([big_x, dir, n]);
        let o = v(0.0, s * ye, HW + (DP / 2.0 - ye) * tp + tv);
        for (k, a) in arange(0.5, sl - 1.5, 3.0).into_iter().enumerate() {
            let off = if k % 2 != 0 { 1.6 } else { 0.0 };
            for e in arange(-W / 2.0 - 1.5 + off, W / 2.0 + 1.5 + 1e-06, 3.2) {
                if e.abs() > W / 2.0 + 1.5 {
                    continue;
                }
                let c = o + dir * a + n * 0.45 + big_x * e;
                leaves.push(place(&base_leaf, big_a, c));
            }
        }
    }
    let xe = W / 2.0 + 2.0;
    let mut cap = vec![cyl_x(0.0, r_top + 1.2, cfg.r_haft(1.4), -xe, xe, cfg.seg(20))];
    for x in linspace(-18.0, 18.0, 6) {
        cap.push(leaf_spray(cfg, v(x, 0.0, r_top + 2.4), 90.0, rng, 4, 1.8));
    }
    let roof = union(&[vec![roof], leaves, cap].concat());
    let zb = HW - 3.2;
    let c = CLEAR;
    let cut = vec![
        bx(-19.0 - c, 19.0 + c, YB - c, 18.2 + c, zb - c, HW + c),
        bx(-20.4 - c, -16.0, -17.0 - c, 18.2 + c, zb - c, HW + c),
        bx(16.0, 20.4 + c, -17.0 - c, 18.2 + c, zb - c, HW + c),
        bx(-19.0 - c, 19.0 + c, -17.0 - c, -14.6 + c, zb - c, HW + c),
    ];
    diff(&roof, &cut)
}
