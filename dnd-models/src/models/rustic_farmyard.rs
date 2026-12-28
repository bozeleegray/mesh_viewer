//! Farmyard, 2x1. West half a fieldstone pigsty with pig house, trough and pig; east half a legged
//! chicken coop with ramp, nest boxes and a wattle run. Two pieces: yard and lid (the coop roof).
use crate::geom::{M3, v};
use crate::kits::rustic_village::{earth, ell};
use crate::kits::village::{add2, arange, bx, cone, cyl, cylinder, diff, hull, prism_on, rod, scale2, sub2, union};
use crate::kits::village_walls::stone_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// packed-earth base slab
const BASE: f64 = 3.0;
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
const YZ: M3 = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 163;
    let mut rng = Rng::new(seed);
    let (x0, x1, y0, y1) = (-24.4, 24.4, -11.7, 11.7);
    let z0 = BASE;
    let wt = 2.4;
    let wh = 9.0;
    let base = bx(x0, x1, y0, y1, 0.0, z0);
    let (cuts, adds) = earth(cfg, x0 + 1.0, x1 - 1.0, y0 + 1.0, y1 - 1.0, z0, &mut rng, &[]);
    let mut parts = [vec![diff(&base, &cuts)], adds].concat();
    // pigsty walls
    let notch = bx(-17.0, -9.0, y0 - 1.0, y0 + 3.4, z0 + 5.0, z0 + 10.0);
    let front = diff(&bx(-24.4, -2.0, y0, y0 + wt, z0 - 0.2, z0 + wh), &[notch.clone()]);
    let back = bx(-24.4, -2.0, y1 - wt, y1, z0 - 0.2, z0 + wh);
    let west = bx(-24.4, -22.0, y0, y1, z0 - 0.2, z0 + wh);
    let east = bx(-4.4, -2.0, y0, y1, z0 - 0.2, z0 + wh);
    parts.extend([front.clone(), back.clone(), west, east]);
    // pig house
    let hz = z0 + 16.0;
    let hut = diff(
        &bx(-24.4, -12.0, -1.0, y1, z0 - 0.2, hz),
        &[bx(-22.0, -14.4, 1.4, y1 - wt, z0, z0 + 30.0), bx(-19.5, -15.0, -2.0, 2.0, z0, z0 + 8.0)],
    );
    let lintel = bx(-20.5, -14.0, -1.6, -0.6, z0 + 8.0, z0 + 9.4);
    let mut roof = prism_on(
        &[[-1.6, z0 + 15.6], [y1 + 0.8, z0 + 18.6], [y1 + 0.8, z0 + 20.6], [-1.6, z0 + 17.6]],
        -25.0,
        -11.4,
        YZ,
        v(0.0, 0.0, 0.0),
    );
    if !cfg.fdm {
        let ang = 3.0_f64.atan2(y1 + 0.8 + 1.6).to_degrees();
        let gr = arange(-24.2, -11.6, 2.6)
            .into_iter()
            .map(|xg| bx(xg - 0.17, xg + 0.17, 0.0, 14.6, -0.3, 1.0).rotate(ang, 0.0, 0.0).translate(0.0, -1.6, z0 + 17.6))
            .collect::<Vec<_>>();
        roof = diff(&roof, &gr);
    }
    parts.extend([hut, lintel, roof]);
    // stone texture on the sty walls
    let tex = |l: f64, zt: f64, rng: &mut Rng| {
        if cfg.fdm {
            return stone_texture(l, z0, zt, rng, 0, [3.6, 4.4], [5.0, 8.5], 0.5, [0.4, 0.6], false, 0.0);
        }
        return stone_texture(l, z0, zt, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], false, 0.0);
    };
    let door = bx(-19.5, -15.0, -3.0, 2.0, z0, z0 + 8.0);
    parts.push(diff(&tex(22.4, z0 + wh, &mut rng).translate(-13.2, y0, 0.0), &[notch]));
    parts.push(tex(12.4, hz, &mut rng).rotate(0.0, 0.0, 180.0).translate(-18.2, y1, 0.0));
    parts.push(tex(10.6, z0 + wh, &mut rng).rotate(0.0, 0.0, 180.0).translate(-7.3, y1, 0.0));
    parts.push(tex(10.7, z0 + wh, &mut rng).rotate(0.0, 0.0, -90.0).translate(x0, y0 + 5.35, 0.0));
    parts.push(tex(12.7, hz, &mut rng).rotate(0.0, 0.0, -90.0).translate(x0, 5.65, 0.0));
    parts.push(diff(&tex(10.0, hz, &mut rng).translate(-17.0, -1.0, 0.0), &[door]));
    parts.push(tex(23.4, z0 + wh, &mut rng).rotate(0.0, 0.0, 90.0).translate(-2.0, 0.0, 0.0));
    // trough in the notch, mud wallow, pig
    let trough = &bx(-16.6, -9.4, y0 + 0.2, y0 + 3.4, z0, z0 + 4.6)
        - &bx(
            -16.6 + cfg.fdm_min(0.8, 1.0),
            -9.4 - cfg.fdm_min(0.8, 1.0),
            y0 + 0.2 + cfg.fdm_min(0.8, 1.0),
            y0 + 3.4 - cfg.fdm_min(0.8, 1.0),
            z0 + 1.6,
            z0 + 5.0,
        );
    let slop = bx(
        -16.6 + cfg.fdm_min(0.8, 1.0),
        -9.4 - cfg.fdm_min(0.8, 1.0),
        y0 + 0.2 + cfg.fdm_min(0.8, 1.0),
        y0 + 3.4 - cfg.fdm_min(0.8, 1.0),
        z0 + 1.6,
        z0 + 2.8,
    );
    parts.extend([trough, slop, pig(cfg, z0)]);
    if !cfg.fdm {
        let wallow = (0..5)
            .map(|_| {
                ell(
                    cfg,
                    rng.uniform(-10.0, -5.0),
                    rng.uniform(-8.0, -2.0),
                    z0,
                    rng.uniform(1.4, 2.4),
                    rng.uniform(1.0, 1.8),
                    0.5,
                    16,
                )
            })
            .collect::<Vec<_>>();
        parts = [vec![diff(&parts[0], &wallow)], parts[1..].to_vec()].concat();
    }
    // coop on legs
    for [lx, ly] in [[6.0, -1.0], [6.0, 9.0], [18.0, -1.0], [18.0, 9.0]] {
        parts.push(rod(v(lx, ly, z0 - 0.3), v(lx, ly, z0 + 10.3), cfg.r_haft(0.9), cfg.seg(16)));
    }
    parts.push(bx(4.6, 19.4, -2.4, 10.4, z0 + 9.0, z0 + 10.4));
    let cw = cfg.fdm_min(1.4, 1.4);
    let cz1 = z0 + 20.0;
    let mut coop = diff(
        &bx(4.6, 19.4, -2.4, 10.4, z0 + 10.2, cz1),
        &[bx(4.6 + cw, 19.4 - cw, -2.4 + cw, 10.4 - cw, z0 + 10.4, cz1 + 1.0), bx(6.8, 9.2, -3.0, 0.0, z0 + 10.4, z0 + 13.6)],
    );
    if !cfg.fdm {
        let mut g = Vec::new();
        for xg in arange(5.2, 19.0, 2.0) {
            if !(6.4 < xg && xg < 9.6) {
                g.push(bx(xg - 0.15, xg + 0.15, -2.5, -2.1, z0 + 10.6, cz1 - 0.2));
            }
            g.push(bx(xg - 0.15, xg + 0.15, 10.0, 10.5, z0 + 10.6, cz1 - 0.2));
        }
        for yg in arange(-1.8, 10.0, 2.0) {
            g.push(bx(4.5, 4.9, yg - 0.15, yg + 0.15, z0 + 10.6, cz1 - 0.2));
            g.push(bx(19.1, 19.5, yg - 0.15, yg + 0.15, z0 + 10.6, cz1 - 0.2));
        }
        coop = diff(&coop, &g);
    }
    parts.push(coop);
    // ramp with cleats
    let pt = cfg.fdm_min(1.8, 2.0);
    let ramp = hull(&[bx(6.8, 9.2, -2.9, -2.3, z0 + 10.4 - pt, z0 + 10.4), bx(6.8, 9.2, -10.9, -10.3, z0 - 0.1, z0 - 0.1 + pt)]);
    parts.push(ramp);
    let phi = 10.4_f64.atan2(8.2).to_degrees();
    let a = [-2.6, z0 + 10.4 - pt / 2.0];
    let b = [-10.6, z0 + pt / 2.0 - 0.1];
    for t in [0.15, 0.4, 0.65, 0.9] {
        let p = add2(a, scale2(sub2(b, a), t));
        parts.push(
            bx(-1.2, 1.2, -cfg.fdm_min(0.3, 0.5), cfg.fdm_min(0.3, 0.5), -0.2, pt / 2.0 + 0.45)
                .rotate(phi, 0.0, 0.0)
                .translate(8.0, p[0], p[1]),
        );
    }
    // nest boxes on the east wall
    let nest = diff(
        &bx(19.2, 23.0, 0.0, 8.6, z0 + 11.0, z0 + 16.0),
        &[bx(
            19.4 + cfg.fdm_min(0.5, 1.0),
            23.0 - cfg.fdm_min(0.8, 1.0),
            cfg.fdm_min(0.6, 1.0),
            8.6 - cfg.fdm_min(0.6, 1.0),
            z0 + 12.2,
            z0 + 17.0,
        )],
    );
    parts.extend([nest, bx(19.2, 22.4, 2.4, 3.4, z0 + 12.0, z0 + 15.8), bx(19.2, 22.4, 5.2, 6.2, z0 + 12.0, z0 + 15.8)]);
    parts.push(prism_on(
        &[[19.2, z0 + 15.7], [23.0, z0 + 14.6], [23.0, z0 + 15.8], [19.2, z0 + 17.0]],
        -0.3,
        8.9,
        XZ,
        v(0.0, 0.0, 0.0),
    ));
    // wattle run, gate, hens
    let ys = y0 + 1.0;
    parts.extend(wattle(cfg, &[[0.0, ys], [10.0, ys]], z0));
    parts.extend(wattle(cfg, &[[14.0, ys], [23.4, ys], [23.4, -3.0]], z0));
    parts.extend(wattle(cfg, &[[0.0, ys], [0.0, y1 - 1.0]], z0));
    let gt = cfg.fdm_min(0.9, 1.1);
    parts.push(bx(0.0, 4.0, -gt / 2.0, gt / 2.0, -0.2, 6.0).rotate(0.0, 0.0, 60.0).translate(10.0, ys, z0));
    for [hx, hy] in [[13.0, -5.5], [17.0, -8.5], [4.0, -6.0]] {
        parts.push(hen(cfg, hx, hy, z0));
    }
    // detail pass: piglets, a rooster on the sty wall, a pitchfork by the pig house, run feed and water
    parts.extend([
        piglet(cfg, -8.0, 3.6, z0, 200.0),
        piglet(cfg, -6.4, 7.0, z0, 150.0),
        rooster(cfg, -3.2, -6.0, z0 + wh - 0.15, -90.0),
        pitchfork(cfg, -10.6, 0.0, z0),
    ]);
    parts.extend(run_kit(cfg, z0, &mut rng));
    // coop interior (seen with the lid off): two perch bars wall to wall and a straw floor
    let rp = cfg.r_haft(0.55);
    for [py, pz] in [[2.0, 14.0], [5.8, 16.0]] {
        parts.push(rod(v(5.8, py, z0 + pz), v(18.2, py, z0 + pz), rp, cfg.seg(12)));
    }
    if !cfg.fdm {
        for _ in 0..26 {
            parts.push(ell(
                cfg,
                rng.uniform(6.6, 17.4),
                rng.uniform(-0.4, 8.4),
                z0 + 10.4,
                rng.uniform(0.8, 1.4),
                rng.uniform(0.5, 0.7),
                0.4,
                8,
            ));
        }
    }
    let yard = union(&parts);
    // lid: gable roof over the coop with a locating lip and raised shingles
    let s2 = 0.5_f64.sqrt();
    let t_perp = 1.6;
    // outer eave corner height (clears the coop wall tops)
    let oz = cz1 + 1.2;
    let (o1, o2) = ([-3.6, oz], [11.4, oz]);
    let i1 = [-3.6 + t_perp * s2, oz - t_perp * s2];
    let i2 = [11.4 - t_perp * s2, oz - t_perp * s2];
    let apz = oz + 7.6;
    let ridge_z = apz;
    let lid = prism_on(&[o1, [4.0, apz], o2, i2, [4.0, apz - t_perp / s2], i1], 3.8, 20.2, YZ, v(0.0, 0.0, 0.0));
    let tri = vec![[-2.6, cz1], [10.6, cz1], [4.0, cz1 + 7.4]];
    let ends = vec![prism_on(&tri, 4.6, 5.6, YZ, v(0.0, 0.0, 0.0)), prism_on(&tri, 18.4, 19.4, YZ, v(0.0, 0.0, 0.0))];
    let lw = 1.2;
    let lip =
        &bx(6.3, 17.7, -0.7, 8.7, z0 + 18.0, z0 + 22.5) - &bx(6.3 + lw, 17.7 - lw, -0.7 + lw, 8.7 - lw, z0 + 17.0, z0 + 23.0);
    let lip = &(&lip + &bx(6.3, 17.7, -0.7, 8.7, cz1 - 0.5, cz1 + 2.2))
        - &bx(6.3 + lw, 17.7 - lw, -0.7 + lw, 8.7 - lw, z0 + 17.0, z0 + 23.0);
    let ps = cfg.fdm_min(0.4, 0.5);
    let mut sh = Vec::new();
    for k in 0..5 {
        let sd = 0.3 + 2.0 * k as f64;
        for xc in arange(4.6 + (if k % 2 != 0 { 0.6 } else { 0.0 }), 19.6, 1.2) {
            let one = hull(&[bx(-0.5, 0.5, 2.3, 2.4, -0.3, ps), cyl(0.0, 0.5, -0.3, 0.5, 0.3 + ps, cfg.seg(12))]);
            sh.push(one.rotate(45.0, 0.0, 0.0).translate(xc, o1[0] + s2 * sd, oz + s2 * sd));
        }
    }
    let front = union(&sh);
    let back = front.translate(-12.0, -4.0, 0.0).rotate(0.0, 0.0, 180.0).translate(12.0, 4.0, 0.0);
    let lid_parts =
        [vec![lid], ends, vec![lip, front, back, rod(v(3.8, 4.0, ridge_z), v(20.2, 4.0, ridge_z), 0.8, cfg.seg(16))]].concat();
    let lidm = union(&lid_parts);
    Ok(Built { pieces: vec![("yard", yard), ("lid", lidm)], info: Vec::new() })
}

/// A pig standing in the pen, facing -x: body, head, snout, two ears and four legs.
fn pig(cfg: &Cfg, z0: f64) -> Manifold {
    let rl = cfg.r_haft(0.6);
    let mut parts = vec![
        ell(cfg, -8.0, -4.0, z0 + 3.4, 4.2, 2.4, 2.4, 24),
        ell(cfg, -12.2, -4.0, z0 + 3.6, 1.8, 1.6, 1.6, 24),
        cylinder(1.2, 0.8, 0.8, cfg.seg(16)).rotate(0.0, 90.0, 0.0).translate(-14.2, -4.0, z0 + 3.3),
        ell(cfg, -11.6, -5.4, z0 + 5.0, 0.7, 0.7, 0.7, 12),
        ell(cfg, -11.6, -2.6, z0 + 5.0, 0.7, 0.7, 0.7, 12),
    ];
    for x in [-10.4, -5.8] {
        for y in [-5.0, -3.0] {
            parts.push(rod(v(x, y, z0 + 2.0), v(x, y, z0 - 0.2), rl, cfg.seg(24)));
        }
    }
    union(&parts)
}

/// Hen facing +x, standing on the base.
fn hen(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let zc = z0 + 0.9;
    union(&[
        ell(cfg, x, y, zc, 1.4, 1.0, 1.1, 16),
        ell(cfg, x + 1.2, y, zc + 1.0, 0.65, 0.65, 0.65, 12),
        ell(cfg, x - 1.5, y, zc + 0.7, 0.6, 0.5, 0.8, 12),
        ell(cfg, x + 1.3, y, zc + 1.7, 0.5, 0.5, 0.4, 8),
    ])
}

/// Wattle fence along a polyline of (x, y) points: stakes every ~3 mm with four withy courses
/// alternating +-0.5 mm across the line between successive stakes.
fn wattle(cfg: &Cfg, pts: &[[f64; 2]], z0: f64) -> Vec<Manifold> {
    let mut parts = Vec::new();
    let (rs, rw) = (cfg.r_haft(cfg.fdm_min(0.55, 0.65)), cfg.r_haft(cfg.fdm_min(0.5, 0.6)));
    for ([xa, ya], [xb, yb]) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        let l = (xb - xa).hypot(yb - ya);
        let n = ((l / 3.0).ceil() as i64 + 1).max(2);
        let d = scale2([xb - xa, yb - ya], 1.0 / l);
        let nrm = [-d[1], d[0]];
        let ps = (0..n).map(|i| add2([xa, ya], scale2(scale2(scale2(d, l), i as f64), 1.0 / (n - 1) as f64))).collect::<Vec<_>>();
        for p in ps.iter().copied() {
            parts.push(rod(v(p[0], p[1], z0 - 0.3), v(p[0], p[1], z0 + 7.6), rs, cfg.seg(12)));
        }
        for (c, zc) in [1.5, 3.0, 4.5, 6.0].into_iter().enumerate() {
            for i in 0..n - 1 {
                let s0 = if (i + c as i64) % 2 == 0 { 0.5 } else { -0.5 };
                let a = add2(ps[i as usize], scale2(nrm, s0));
                let b = sub2(ps[(i + 1) as usize], scale2(nrm, s0));
                parts.push(rod(v(a[0], a[1], z0 + zc), v(b[0], b[1], z0 + zc), rw, cfg.seg(10)));
            }
        }
    }
    parts
}

/// A piglet (body 4.4 mm long) facing +x before rotation by ang degrees about its own center: body,
/// head, snout disc, ears and four short legs.
fn piglet(cfg: &Cfg, x: f64, y: f64, z0: f64, ang: f64) -> Manifold {
    let rl = cfg.fdm_min(0.5, 0.65);
    let mut parts = vec![
        ell(cfg, 0.0, 0.0, 1.9, 2.2, 1.3, 1.3, 20),
        ell(cfg, 2.1, 0.0, 2.1, 1.0, 0.95, 0.95, 16),
        cylinder(0.7, cfg.fdm_min(0.5, 0.65), cfg.fdm_min(0.5, 0.65), cfg.seg(12))
            .rotate(0.0, 90.0, 0.0)
            .translate(2.8, 0.0, 1.9),
        ell(cfg, 1.8, -0.75, 2.95, cfg.fdm_min(0.45, 0.6), cfg.fdm_min(0.4, 0.6), cfg.fdm_min(0.45, 0.6), 10),
        ell(cfg, 1.8, 0.75, 2.95, cfg.fdm_min(0.45, 0.6), cfg.fdm_min(0.4, 0.6), cfg.fdm_min(0.45, 0.6), 10),
    ];
    for lx in [-1.2, 1.1] {
        for ly in [-0.6, 0.6] {
            parts.push(rod(v(lx, ly, 1.2), v(lx, ly, -0.2), rl, cfg.seg(24)));
        }
    }
    // tail nub (nostrils below)
    if !cfg.fdm {
        parts.push(ell(cfg, -2.2, 0.0, 2.5, 0.35, 0.3, 0.35, 8));
    }
    let mut m = union(&parts);
    if !cfg.fdm {
        m = diff(&m, &[-0.22, 0.22].into_iter().map(|s| ell(cfg, 3.5, s, 1.95, 0.14, 0.14, 0.18, 8)).collect::<Vec<_>>());
    }
    m.rotate(0.0, 0.0, ang).translate(x, y, z0)
}

/// A rooster standing on a wall top, facing +x before rotation: plump body, raised neck and head with a
/// tall serrated comb and wattle, a sickle-feather tail fan and two legs.
fn rooster(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let rl = cfg.fdm_min(0.45, 0.6);
    let tf = cfg.fdm_min(0.75, 1.25);
    // beak
    // wattle
    let mut parts = vec![
        ell(cfg, 0.0, 0.0, 2.0, 1.5, 0.95, 1.1, 16),
        ell(cfg, 1.1, 0.0, 3.0, 0.7, 0.65, 1.0, 14),
        ell(cfg, 1.5, 0.0, 4.0, 0.62, 0.58, 0.62, 12),
        hull(&[
            ell(cfg, 1.9, 0.0, 4.0, 0.3, 0.3, 0.3, 8),
            ell(cfg, 2.45, 0.0, 3.85, cfg.fdm_min(0.18, 0.45), cfg.fdm_min(0.18, 0.45), cfg.fdm_min(0.18, 0.45), 6),
        ]),
        ell(cfg, 1.85, 0.0, 3.4, 0.32, cfg.fdm_min(0.32, 0.55), 0.42, 8),
    ];
    // comb points
    for [cx, cz] in [[1.1, 4.6], [1.45, 4.75], [1.8, 4.6]] {
        parts.push(ell(cfg, cx, 0.0, cz, cfg.fdm_min(0.28, 0.5), tf / 2.0, 0.42, 8));
    }
    // tail sickles
    for a in [-25.0, 5.0, 35.0] {
        let fe = hull(&[
            bx(-0.3, 0.3, -tf / 2.0, tf / 2.0, 0.0, 0.3),
            ell(cfg, 0.0, 0.0, 2.6, 0.5, tf / 2.0, cfg.fdm_min(0.3, 0.55), 8),
        ]);
        parts.push(fe.rotate(0.0, -a - 20.0, 0.0).translate(-1.0, 0.0, 2.2));
    }
    for ly in [-0.4, 0.4] {
        parts.push(rod(v(0.1, ly, 1.2), v(0.3, ly, -0.2), rl, cfg.seg(24)));
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Pitchfork leaning against a wall face at -x of its foot: haft, cross piece and three tines.
fn pitchfork(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let rt = cfg.r_haft(0.4);
    let top = v(x - 3.6, y, z0 + 14.0);
    let mut parts = vec![rod(v(x, y, z0 + 4.4), top, rh, cfg.seg(24))];
    parts.push(rod(v(x + 0.3, y - 1.2, z0 + 4.3), v(x + 0.3, y + 1.2, z0 + 4.3), rh, cfg.seg(24)));
    for dy in [-1.1, 0.0, 1.1] {
        parts.push(rod(v(x + 0.3, y + dy, z0 + 4.3), v(x + 0.9, y + dy, z0 - 0.1), rt, cfg.seg(24)));
    }
    union(&parts)
}

/// In the coop run: a shallow water dish, a feed trough on two blocks and (resin) scattered grain.
fn run_kit(cfg: &Cfg, z0: f64, rng: &mut Rng) -> Vec<Manifold> {
    let w = cfg.fdm_min(0.8, 1.1);
    let mut parts = vec![&cone(20.0, -5.2, z0 - 0.1, 1.9, 2.1, 1.3, 32) - &cyl(20.0, -5.2, z0 + 0.5, 1.9 - w, 2.0, 32)];
    if !cfg.fdm {
        // water in the dish
        parts.push(cyl(20.0, -5.2, z0 + 0.5, 1.9 - w + 0.05, 0.4, 32));
    }
    let tr = &bx(1.8, 7.2, 3.0, 5.2, z0 + 1.0, z0 + 2.6) - &bx(1.8 + w, 7.2 - w, 3.0 + w, 5.2 - w, z0 + 1.6, z0 + 3.0);
    parts.extend([tr, bx(2.2, 3.2, 3.0, 5.2, z0 - 0.1, z0 + 1.05), bx(5.8, 6.8, 3.0, 5.2, z0 - 0.1, z0 + 1.05)]);
    if !cfg.fdm {
        // mash in the trough
        parts.push(bx(1.8 + w, 7.2 - w, 3.0 + w, 5.2 - w, z0 + 1.55, z0 + 2.1));
        for _ in 0..18 {
            parts.push(ell(cfg, rng.uniform(9.0, 19.0), rng.uniform(-9.0, -3.0), z0, 0.35, 0.32, 0.3, 6));
        }
    }
    parts
}
