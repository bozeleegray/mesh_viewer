//! Shipwright's slipway, 4x2. A timber slipway on a gravel yard runs east into the harbor: a
//! level bed of sleepers and two ways, then an inclined ramp whose foot lies under the water at the
//! slip end. On the slip a hull is in frame on keel blocks: keel, raked sternpost, curved stem, ten
//! frames tied by ribbands, the lower strakes planked, and shores propping it from the yard. A
//! scaffold with a plank stage and ladder stands along its north side. In the north-west corner a
//! lean-to steam box shed (firebox, boiler, chimney, steam box on trestles); in the south-west a
//! stack of seasoning planks, a log pile and a saw horse with a log. A rowing boat is moored in the
//! water off the yard. One piece (solid scenery): slipway.
use crate::geom::{M3, V3, v};
use crate::kits::coast::{log_pile, pebbles, rowing_boat};
use crate::kits::swamp::{WATER, mooring_post, water_plate};
use crate::kits::village::{G, add2, arange, at, bx, cyl, cyl_y, diff, hull, prism, prism_on, rod, scale2, sphere, sub2, union};
use crate::kits::village_props::{ladder, pin, walks_rope};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const AXZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
/// yard ground height
const SW_GZ: f64 = 5.0;
/// east edge of the yard top; a beach slope runs down into the water beyond it
const SW_XB: f64 = 30.0;
const SL_Y0: f64 = -13.0;
const SL_Y1: f64 = 9.0;
const SL_YC: f64 = (SL_Y0 + SL_Y1) / 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 259;
    let mut rng = Rng::new(seed);
    let (gz, xb) = (SW_GZ, SW_XB);
    let (hx, hy) = (2.0 * G - 0.2, G - 0.2);
    let plate = water_plate(cfg, 4.0, 2.0, &mut rng, &[[33.0, -21.0, 1.5]], None, &[]);
    let yard = hull(&[bx(-hx, xb, -hy, hy, 0.0, gz), bx(-hx, xb + 5.0, -hy, hy, 0.0, WATER - 0.4)]);
    // slip: level bed of sleepers from x = -24 to the yard edge, then the ramp into the water
    let ztop = gz + 1.2;
    let bed = bx(-24.0, xb, SL_Y0, SL_Y1, gz - 0.1, ztop);
    let sleepers = arange(-21.0, xb - 0.5, 3.2)
        .into_iter()
        .map(|x| bx(x - 0.17, x + 0.17, SL_Y0 - 1.0, SL_Y1 + 1.0, ztop - 0.3, ztop + 1.0))
        .collect::<Vec<_>>();
    let bed = diff(&bed, &sleepers);
    let ramp = prism_on(&[[xb - 0.5, 0.0], [hx, 0.0], [hx, 1.4], [xb - 0.5, ztop]], SL_Y0, SL_Y1, AXZ, v(0.0, 0.0, 0.0));
    let mut ways = Vec::new();
    for yw in [SL_YC - 5.5, SL_YC + 5.5] {
        ways.push(bx(-24.0, xb, yw - 1.0, yw + 1.0, ztop - 0.1, ztop + 0.8));
        ways.push(prism_on(
            &[[xb - 0.5, ztop - 0.1], [hx, 1.3], [hx, 2.1], [xb - 0.5, ztop + 0.8]],
            yw - 1.0,
            yw + 1.0,
            AXZ,
            v(0.0, 0.0, 0.0),
        ));
    }
    // keel underside: on the keel blocks that bridge the two ways
    let zk = gz + 5.0;
    let hull_ = hull_frame(cfg, zk);
    let scaffold_ = scaffold(cfg, &mut rng);
    let shed = steam_shed(cfg, &mut rng);
    let stack = plank_stack(cfg, -48.0, -31.0, -23.5, -16.0, gz, 4);
    let logs = log_pile(cfg, -48.0, -37.0, -12.5, -5.5, gz, 3, &mut rng);
    let horse = sawhorse(cfg, -31.0, -8.0, gz);
    // moored rowing boat off the yard, roped to a post at the foot of the beach
    let boat = rowing_boat(cfg, 14.0, 6.0, 3.4, true).translate(43.0, -19.5, WATER - 0.8);
    let post = mooring_post(cfg, 33.0, -21.0, gz + 5.0);
    let rope = walks_rope(cfg, [33.0, -19.9, gz + 3.0], [36.6, -19.5, WATER - 0.8 + 3.4 + 0.1], 0.8, cfg.r_haft(0.45), 2.5);
    let keep = union(
        &[
            vec![
                bx(-25.0, xb + 6.0, SL_Y0 - 1.0, SL_Y1 + 1.0, -1.0, 80.0),
                bx(-21.0, 19.5, 10.5, 22.5, -1.0, 80.0),
                bx(-50.6, -25.5, 4.0, 25.2, -1.0, 80.0),
                bx(-49.0, -29.5, -24.5, -3.5, -1.0, 80.0),
                bx(-36.0, -25.5, -16.0, -1.0, -1.0, 80.0),
            ],
            [[-7.4, -18.0], [3.4, -18.0], [14.2, -18.0]]
                .into_iter()
                .map(|[x, fy]| bx(x - 2.0, x + 2.0, fy - 2.0, fy + 2.0, -1.0, 80.0))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let peb = pebbles(cfg, -hx, xb - 0.5, -hy, hy, gz, &mut rng, &keep, 70);
    let slip =
        union(&[vec![plate, yard, bed, ramp, hull_, scaffold_, shed, stack, logs, horse, boat, post, rope, peb], ways].concat());
    Ok(Built { pieces: vec![("slipway", slip)], info: Vec::new() })
}

/// Points (y offset, z) of half a hull frame at station x, from the keel to the sheer.
fn frame_pts(x: f64, zk: f64, xm: f64, hl: f64) -> Vec<[f64; 2]> {
    let f = (x - xm) / hl;
    let b = 9.0 * (1.0 - f * f).max(0.15).sqrt();
    let h = 13.0 + 2.5 * f * f;
    let mut pts = Vec::new();
    for k in 0..7 {
        let a = k as f64 / 6.0 * PI / 2.0;
        pts.push([b * a.sin(), zk + 2.0 + h * (1.0 - a.cos())]);
    }
    pts.push([b * 0.96, zk + 2.0 + h + 2.4]);
    pts
}

/// The hull on the slip: keel, raked sternpost, curved stem, ten frames, two ribbands a side and
/// the garboard and next strakes planked.
fn hull_frame(cfg: &Cfg, zk: f64) -> Manifold {
    let gz = SW_GZ;
    let yc = SL_YC;
    let (kx0, kx1) = (-14.0, 24.0);
    // keel
    let mut parts = vec![bx(kx0, kx1, yc - 0.9, yc + 0.9, zk, zk + 2.4)];
    let rs = cfg.r_haft(0.9);
    // sternpost
    parts.push(rod(v(kx0 + 0.6, yc, zk + 0.5), v(kx0 - 2.6, yc, zk + 19.0), rs, cfg.seg(16)));
    let mut stem = Vec::new();
    for k in 0..7 {
        let t = k as f64 / 6.0 * PI / 2.0;
        stem.push(v(kx1 - 0.6 + 6.5 * t.sin(), yc, zk + 1.2 + 19.0 * (1.0 - t.cos())));
    }
    for (a, b) in stem[..stem.len() - 1].iter().copied().zip(stem[1..].iter().copied()) {
        parts.push(rod(a, b, rs, cfg.seg(16)));
        parts.push(at(&sphere(rs, cfg.seg(16)), b));
    }
    let rr = cfg.pick(0.6, 0.7);
    let stations = arange(-11.0, 22.5, 3.6).into_iter().collect::<Vec<_>>();
    let mut frames = Vec::new();
    for x in stations.iter().copied() {
        let pts = frame_pts(x, zk, 5.0, 22.0);
        let mut side = Vec::new();
        for sy in [-1, 1] {
            let p = pts.iter().copied().map(|[yy, zz]| v(x, yc + sy as f64 * yy, zz)).collect::<Vec<_>>();
            side.push(p.clone());
            for (a, b) in p[..p.len() - 1].iter().copied().zip(p[1..].iter().copied()) {
                parts.push(rod(a, b, rr, cfg.seg(12)));
            }
            for p_ in p[1..p.len() - 1].iter().copied() {
                parts.push(at(&sphere(rr, cfg.seg(12)), p_));
            }
        }
        frames.push(side);
    }
    // ribbands: battens along each side through the frames
    let rb = cfg.r_haft(0.55);
    for si in [0, 1] {
        for k in [4, 6] {
            let pts = frames.iter().map(|f| f[si as usize][k as usize]).collect::<Vec<_>>();
            for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                parts.push(rod(a, b, rb, cfg.seg(12)));
            }
            let a0 = pts[0];
            parts.push(rod(a0, v(a0[0] - 2.5, a0[1], a0[2]), rb, cfg.seg(12)));
        }
    }
    // planking: garboard and next strake both sides, a third strake on the near (south) side aft
    let pr = cfg.pick(0.45, 0.6);
    let sp = sphere(pr, cfg.seg(10));
    for si in [0, 1] {
        for k in 0..(if si == 0 { 3 } else { 2 }) {
            let n = if k < 2 { frames.len() } else { 6 };
            for i in 0..n as i64 - 1 {
                let q = vec![
                    frames[i as usize][si as usize][k as usize],
                    frames[i as usize][si as usize][(k + 1) as usize],
                    frames[(i + 1) as usize][si as usize][k as usize],
                    frames[(i + 1) as usize][si as usize][(k + 1) as usize],
                ];
                parts.push(hull(&q.iter().copied().map(|p_| at(&sp, p_)).collect::<Vec<_>>()));
            }
        }
    }
    // shores: props from the yard to the frames
    let rsh = cfg.r_haft(0.6);
    for (x, sy, fy) in [(-7.4, -1, -18.0), (3.4, -1, -18.0), (14.2, -1, -18.0), (-3.8, 1, 11.0), (10.6, 1, 11.0)] {
        let i = (0..stations.len()).min_by(|&a, &b| (stations[a] - x).abs().total_cmp(&(stations[b] - x).abs())).unwrap_or(0);
        let p_ = frames[i][(if sy < 0 { 0 } else { 1 }) as usize][4];
        let foot = v(p_[0], fy, gz - 0.2);
        parts.push(rod(foot, p_, rsh, cfg.seg(12)));
        parts.push(bx(p_[0] - 1.4, p_[0] + 1.4, fy - 1.4, fy + 1.4, gz - 0.1, gz + 0.7));
    }
    // keel blocks: two crossed timbers and a wedge under the keel at each station
    for x in [-12.0, -5.0, 2.0, 9.0, 16.0, 22.0] {
        let z0 = gz + 1.9;
        parts.push(bx(x - 1.5, x + 1.5, yc - 6.6, yc + 6.6, z0, z0 + 1.6));
        parts.push(bx(x - 3.0, x + 3.0, yc - 1.4, yc + 1.4, z0 + 1.5, zk + 0.05));
    }
    union(&parts)
}

/// Scaffold along the north side of the hull: two rows of squared posts, a plank stage on
/// ledgers, a guard rail, diagonal braces and a ladder up the west end.
fn scaffold(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gz = SW_GZ;
    let zs = gz + 13.0;
    let s = cfg.pick(1.6, 1.8);
    let xs = v(-12.0, 2.0, 16.0);
    let mut parts = Vec::new();
    for y in [13.0, 20.0] {
        for x in xs.0 {
            parts.push(square_stilt(cfg, x, y, gz - 0.2, gz + 23.0, s, rng, false, 0.0));
        }
        // ledger
        parts.push(bx(-13.5, 17.5, y - 0.9, y + 0.9, zs - 1.6, zs));
    }
    let stage = bx(-13.5, 17.5, 12.0, 21.0, zs - 0.05, zs + 1.2);
    let mut seams = arange(12.0 + 2.2, 21.0 - 0.5, 2.2)
        .into_iter()
        .map(|y| bx(-14.0, 18.0, y - 0.17, y + 0.17, zs + 0.9, zs + 2.0))
        .collect::<Vec<_>>();
    seams.extend(
        [v(-4.0, 12.0, 16.4), v(9.5, 16.4, 21.0)]
            .into_iter()
            .map(|V3([x, y0, y1])| bx(x - 0.17, x + 0.17, y0, y1, zs + 0.9, zs + 2.0)),
    );
    parts.push(diff(&stage, &seams));
    let rr = cfg.r_haft(0.55);
    // guard rails
    for z in [zs + 5.0, gz + 22.5] {
        parts.push(rod(v(-12.0, 20.0 + s / 2.0 + rr - 0.1, z), v(16.0, 20.0 + s / 2.0 + rr - 0.1, z), rr, cfg.seg(12)));
    }
    // braces
    for [xa, xb] in [[-12.0, 2.0], [2.0, 16.0]] {
        parts.push(rod(v(xa, 20.0 + s / 2.0 + rr - 0.1, gz + 1.0), v(xb, 20.0 + s / 2.0 + rr - 0.1, zs - 2.0), rr, cfg.seg(12)));
    }
    parts.push(ladder(cfg, [-18.5, 16.5, gz - 0.2], [-13.8, 16.5, zs + 1.2], 4.4, 5, 0.65, 0.5, 2.5));
    union(&parts)
}

/// Lean-to shed in the north-west corner: plank back wall, two front posts and a 45-degree
/// shingled lean-to roof over a long steam box on trestles, fed by a pipe from a boiler on a
/// stone firebox whose chimney rises through the roof.
fn steam_shed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gz = SW_GZ;
    let (x0, x1) = (-50.0, -26.5);
    let mut parts = Vec::new();
    let back = bx(x0 + 0.5, x1 - 0.5, 23.0, 24.8, gz - 0.1, gz + 30.0);
    let grooves = arange(x0 + 2.8, x1 - 1.0, 2.6)
        .into_iter()
        .map(|x| bx(x - 0.17, x + 0.17, 22.7, 23.3, gz, gz + 30.1))
        .collect::<Vec<_>>();
    parts.push(diff(&back, &grooves));
    let zf = gz + 16.4;
    let yf = 10.5;
    let tv = 1.8 / 45.0_f64.to_radians().cos();
    let run = 24.8 - yf;
    let roof = prism(&[[yf, zf], [24.8, zf + run], [24.8, zf + run + tv], [yf, zf + tv]], x0, x1);
    let mut grooves = Vec::new();
    let d = scale2([1.0, 1.0], 1.0 / 2.0_f64.sqrt());
    let n = scale2([-1.0, 1.0], 1.0 / 2.0_f64.sqrt());
    let e0 = [yf, zf + tv];
    for s in arange(2.0, run * 2.0_f64.sqrt() - 1.5, 2.4) {
        let p = add2(e0, scale2(d, s));
        let q = vec![
            sub2(sub2(p, scale2(d, 0.17)), scale2(n, 0.3)),
            sub2(add2(p, scale2(d, 0.17)), scale2(n, 0.3)),
            add2(add2(p, scale2(d, 0.17)), n),
            add2(sub2(p, scale2(d, 0.17)), n),
        ];
        grooves.push(prism(&q.iter().copied().map(|v_| v_).collect::<Vec<_>>(), x0 - 1.0, x1 + 1.0));
    }
    parts.push(diff(&roof, &grooves));
    let ps = cfg.pick(1.6, 1.8);
    for x in [x0 + 1.5, x1 - 1.5] {
        parts.push(square_stilt(cfg, x, 12.0, gz - 0.2, zf + 1.5 + 0.6, ps, rng, false, 0.0));
    }
    // firebox (stone), boiler and chimney
    let fb = bx(-49.0, -43.5, 14.5, 21.5, gz - 0.1, gz + 6.0);
    let mouth =
        union(&[bx(-47.4, -45.1, 14.0, 17.5, gz - 0.2, gz + 2.6), cyl_y(-46.25, gz + 2.6, 1.15, 14.0, 17.5, cfg.seg(24))]);
    let joints = [gz + 2.0, gz + 4.0]
        .into_iter()
        .map(|z| &bx(-49.5, -43.0, 14.2, 22.0, z - 0.17, z + 0.17) - &bx(-48.7, -43.8, 14.8, 21.2, 0.0, 20.0))
        .collect::<Vec<_>>();
    parts.push(diff(&fb, &[vec![mouth], joints].concat()));
    for _ in 0..4 {
        parts.push(sphere(1.0, cfg.seg(12)).scale(0.9, 0.7, 0.5).translate(
            -46.25 + rng.uniform(-0.7, 0.7),
            16.8 + rng.uniform(-0.5, 0.8),
            gz + 0.2,
        ));
    }
    // boiler
    parts.push(cyl(-46.25, 18.0, gz + 5.9, 2.8, 6.2, cfg.seg(32)));
    parts.push(sphere(2.8, cfg.seg(32)).scale(1.0, 1.0, 0.45).translate(-46.25, 18.0, gz + 12.0));
    for z in [gz + 7.6, gz + 10.4] {
        parts.push(cyl(-46.25, 18.0, z, 3.15, cfg.fdm_min(0.8, 1.0), cfg.seg(32)));
    }
    let zc_top = zf + (18.0 - yf) + tv + 4.0;
    // chimney
    parts.push(cyl(-46.25, 18.0, gz + 12.5, 1.1, zc_top - gz - 12.5, cfg.seg(20)));
    parts.push(cyl(-46.25, 18.0, zc_top - 0.1, 1.8, 1.2, cfg.seg(20)));
    // steam box on two trestles, with a door at the east end and a pipe from the boiler
    let sb = bx(-41.5, -29.0, 14.5, 19.5, gz + 6.5, gz + 11.0);
    let sg = [gz + 8.0, gz + 9.5].into_iter().map(|z| bx(-42.0, -28.5, 14.2, 14.8, z - 0.17, z + 0.17)).collect::<Vec<_>>();
    parts.push(diff(&sb, &sg));
    for x in [-40.0, -33.0] {
        // iron bands
        parts.push(bx(x - 0.5, x + 0.5, 14.3, 19.7, gz + 6.4, gz + 11.2));
    }
    let door = bx(-29.1, -28.0, 14.9, 19.1, gz + 6.9, gz + 10.6);
    let hinges =
        [gz + 7.4, gz + 9.6].into_iter().map(|z| bx(-28.3, -27.7, 14.7, 19.3, z, z + cfg.fdm_min(0.7, 1.0))).collect::<Vec<_>>();
    parts.extend([door]);
    parts.extend(hinges);
    let rp = cfg.r_haft(0.6);
    parts.push(rod(v(-44.0, 18.0, gz + 10.4), v(-41.4, 17.0, gz + 9.0), rp, cfg.seg(12)));
    let rl = cfg.r_haft(0.7);
    for x in [-39.0, -31.5] {
        parts.push(rod(v(x, 13.6, gz - 0.2), v(x, 15.6, gz + 6.6), rl, cfg.seg(12)));
        parts.push(rod(v(x, 20.4, gz - 0.2), v(x, 18.4, gz + 6.6), rl, cfg.seg(12)));
        parts.push(rod(v(x, 14.4, gz + 3.0), v(x, 19.6, gz + 3.0), rl, cfg.seg(12)));
    }
    union(&parts)
}

/// Sawn planks stacked to season: bearers on the ground, then layers of planks along X spaced
/// by stickers across them.
fn plank_stack(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, layers: i64) -> Manifold {
    let pw = 1.6;
    let gap = cfg.pick(0.5, 0.8);
    let n = ((y1 - y0 + gap) / (pw + gap)).floor() as i64;
    let xs = v(x0 + 1.5, (x0 + x1) / 2.0, x1 - 1.5);
    let mut parts = xs.0.into_iter().map(|x| bx(x - 0.7, x + 0.7, y0 - 0.3, y1 + 0.3, z - 0.1, z + 1.2)).collect::<Vec<_>>();
    let mut zz = z + 1.2;
    for k in 0..layers {
        for i in 0..n {
            let ya = y0 + i as f64 * (pw + gap);
            parts.push(bx(
                x0 + (if (i + k) % 2 != 0 { 0.4 } else { 0.0 }),
                x1 - (if (i + k) % 2 != 0 { 0.0 } else { 0.6 }),
                ya,
                ya + pw,
                zz - 0.05,
                zz + 1.0,
            ));
        }
        zz += 1.0;
        if k < layers - 1 {
            parts.extend(xs.0.into_iter().map(|x| bx(x - 0.5, x + 0.5, y0 - 0.2, y1 + 0.2, zz - 0.05, zz + 0.8)));
            zz += 0.8;
        }
    }
    union(&parts)
}

/// Saw horse with a log across it and a frame saw resting in the cut.
fn sawhorse(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let rl = cfg.r_haft(0.6);
    let mut parts = vec![bx(x - 4.0, x + 4.0, y - 0.7, y + 0.7, z + 5.0, z + 6.2)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x + sx * 3.0, y + sy * 2.2, z - 0.1), v(x + sx * 2.6, y, z + 5.2), rl, cfg.seg(12)));
        }
    }
    let log = cyl_y(x + 1.0, z + 6.2 + 1.5 - 0.15, 1.5, y - 7.0, y + 5.0, cfg.seg(24));
    let cut = bx(x + 0.5, x + 1.5, y - 4.0 - 0.17, y - 4.0 + 0.17, z + 7.2, z + 10.0);
    parts.push(diff(&log, &[cut]));
    union(&parts)
}

/// Squared timber stilt of side s from z0 to z1, with chamfered vertical edges and (resin) adze
/// marks. rot: rotation about Z in degrees. pin: locating pin on the top.
fn square_stilt(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, s: f64, rng: &mut Rng, pin_: bool, rot: f64) -> Manifold {
    let sq = bx(-s / 2.0, s / 2.0, -s / 2.0, s / 2.0, z0, z1);
    let h = s / 2.0 * 2.0_f64.sqrt() - 0.45;
    let sq = &sq ^ &bx(-h, h, -h, h, z0 - 1.0, z1 + 1.0).rotate(0.0, 0.0, 45.0);
    let mut marks = Vec::new();
    if !cfg.fdm {
        for _ in 0..5 {
            let z = rng.uniform(z0 + 2.0, z1 - 2.0);
            let side = rng.integers(0, 4);
            marks.push(bx(s / 2.0 - 0.2, s / 2.0 + 1.0, -s / 2.0 + 0.5, s / 2.0 - 0.5, z, z + 1.2).rotate(
                0.0,
                0.0,
                90.0 * side as f64,
            ));
        }
    }
    let out = diff(&sq, &marks).rotate(0.0, 0.0, rot).translate(x, y, 0.0);
    if pin_ { union(&[out.clone(), pin(cfg, x, y, z1)]) } else { out }
}
