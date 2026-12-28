//! Tanning yard with a work shed. Packed-earth slab (scuffs, pebbles) with a cobbled floor under the
//! shed. Along the front a row of four plank-rimmed tanning pits is sunk 3 mm into the slab, the liquor at
//! slightly different levels; a hide lies half-sunk in the second pit and a hooked plunging pole leans in
//! the third. The yard holds two hide stretching frames (posts, pegged rails, a laced hide in each) and a
//! drying pole on forked posts with a hide hung over it. At the back a lean-to shed on posts with knee
//! braces, its back wall boards on a fieldstone plinth, shelters a fleshing beam with a hide and a
//! two-handled fleshing knife, a stack of curled oak bark, a lime barrel and a pallet of finished leathers.
//! Two pieces: yard and roof (the removable 45-degree shingle lean-to).
use crate::geom::{V3, linspace, modulo, v};
use crate::kits::village::at;
use crate::kits::village::{
    CLEAR, G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, linspace_open, prism, rod, section, sign, sphere, union,
};
use crate::kits::village_base::barrel;
use crate::kits::village_walls::{clapboard_texture, roof_rows, slope_xf, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// packed-earth slab; deep enough to sink the vats 3 mm into it
const BASE: f64 = 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 155;
    // deferred: buildings imports this module at its end
    let mut rng = Rng::new(seed as u64);
    // the set's standard 4 mm inset each side
    let w = 2.0 * G - 8.0;
    let d = 3.0 * G - 8.0;
    let (x0, x1, y0, y1) = (-w / 2.0, w / 2.0, -d / 2.0, d / 2.0);
    let z0 = BASE;
    let big = 300.0;
    // shed geometry (back of the lot)
    // front posts of the shed
    let ys = 13.0;
    // front beam top
    let zf = z0 + 34.0;
    // 45-degree roof underside
    let slope = |y: f64| zf + (y - ys);
    // base, vats, earth and cobbles
    let base = bx(x0, x1, y0, y1, 0.0, z0);
    let (vy0, vy1) = (y0 + 3.0, y0 + 12.0);
    let gap = 1.9;
    let vw = (w - 3.4 - 3.0 * gap) / 4.0;
    let vxs = (0..4).map(|k| [x0 + 1.7 + k as f64 * (vw + gap), x0 + 1.7 + k as f64 * (vw + gap) + vw]).collect::<Vec<_>>();
    let (vcuts, vadds) = vats(cfg, &vxs, vy0, vy1, z0, 3.0, &mut rng);
    let holes = [
        vxs.iter().copied().map(|[a, b]| [a - 1.4, b + 1.4, vy0 - 1.4, vy1 + 1.4]).collect::<Vec<_>>(),
        vec![[x0, x1, ys - 1.0, y1]],
    ]
    .concat();
    let (ecuts, eadds) = earth(cfg, x0, x1, y0, y1, z0, &mut rng, &holes, 90);
    let base = diff(&base, &[vcuts, ecuts].concat());
    let mut parts = [vec![base], vadds, eadds].concat();
    if !cfg.fdm {
        parts.extend(cobbles(cfg, x0 + 0.4, x1 - 0.4, ys - 0.5, y1 - T - 0.2, z0, &mut rng));
    }
    // worn path of flat stepping stones from the front edge to the shed, between the frames
    for yy in arange(vy1 + 3.0, ys - 1.0, 4.2) {
        let xx = 4.5 + rng.uniform(-0.8, 0.8);
        parts.push(ell(cfg, xx, yy, z0 - 0.2, 1.9, 1.5, 0.55, 16));
    }
    // plunging pole leaning in the third pit, its top on the coping
    let [a3, b3] = vxs[2];
    parts.push(plunge_pole(cfg, v((a3 + b3) / 2.0 - 1.0, (vy0 + vy1) / 2.0, z0 - 2.6), v(b3 + 1.5, vy1 + 6.0, z0 + 0.4)));
    // a stone the pole rests on
    parts.push(bx(b3 + 0.5, b3 + 2.6, vy1 + 5.0, vy1 + 7.2, z0 - 0.05, z0 + 0.6));
    // hide frames and drying pole in the yard
    parts.push(drying_frame(cfg, x0 + 2.2, x0 + 19.0, -14.5, z0, 22.0, &mut rng, 0.0, [0.0, 0.0]));
    parts.push(
        drying_frame(cfg, -8.0, 9.0, 0.0, z0, 22.0, &mut Rng::new((seed + 7) as u64), -90.0, [0.5, 0.0])
            .translate(14.0, -2.0, 0.0),
    );
    parts.push(drying_pole(cfg, x0 + 2.0, x0 + 17.0, 4.0, z0, 15.0, &mut rng));
    // shed frame: back wall boards on a stone plinth, corner posts, front beam, end ties, knee braces
    let zb = slope(y1 - T);
    let plinth = z0 + 6.0;
    let bw = bx(x0, x1, y1 - T, y1, 0.0, zb);
    let tex = union(&[
        stone_texture(w, 0.0, plinth, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
        clapboard_texture(w, plinth, zb, &mut rng, 3.0),
    ]);
    let bw = &bw + &(&tex.rotate(0.0, 0.0, 180.0).translate(0.0, y1, 0.0) ^ &bx(x0, x1, y1 - T, y1 + 2.0, -1.0, zb + 1.0));
    let p = 3.0;
    let mut posts = [x0 + p / 2.0, x1 - p / 2.0]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, ys, ys + p, z0 - 0.1, zf))
        .collect::<Vec<_>>();
    posts
        .extend([x0 + p / 2.0, x1 - p / 2.0].into_iter().map(|x| bx(x - p / 2.0, x + p / 2.0, y1 - T - p, y1 - T, z0 - 0.1, zb)));
    let pads = [x0 + p / 2.0, x1 - p / 2.0]
        .into_iter()
        .map(|x| bx(x - p / 2.0 - 0.8, x + p / 2.0 + 0.8, ys - 0.8, ys + p + 0.8, z0 - 0.05, z0 + 1.0))
        .collect::<Vec<_>>();
    let beam = bx(x0, x1, ys, ys + p, zf - 3.2, zf);
    let ties = [x0 + p / 2.0, x1 - p / 2.0]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, ys, y1 - T, zf - 3.2, zf - 0.4))
        .collect::<Vec<_>>();
    let mut braces = Vec::new();
    let bl = 7.0 * 2.0_f64.sqrt();
    for s in [-1.0, 1.0] {
        let mut br = bx(0.0, bl, ys, ys + p, -0.8, 0.8).rotate(0.0, -45.0, 0.0);
        if s > 0.0 {
            br = br.mirror([1.0, 0.0, 0.0]);
        }
        braces.push(br.translate(s * (w / 2.0 - p), 0.0, zf - 10.0));
        for [ya, sy] in [[ys + p, 1.0], [y1 - T - p, -1.0]] {
            let bb =
                bx(0.0, bl, -0.8, 0.8, -0.8, 0.8).rotate(0.0, -45.0, 0.0).rotate(0.0, 0.0, if sy > 0.0 { 90.0 } else { -90.0 });
            braces.push(bb.translate(s * (w / 2.0 - p / 2.0), ya, zf - 10.0));
        }
    }
    let grain = if cfg.fdm {
        Vec::new()
    } else {
        [zf - 2.2, zf - 1.0].into_iter().map(|z| bx(x0, x1, ys - 0.1, ys + 0.15, z, z + 0.25)).collect::<Vec<_>>()
    };
    let frame = diff(&union(&[vec![bw], posts, pads, vec![beam], ties, braces].concat()), &grain);
    let under =
        prism(&[[ys - 10.0, -10.0], [y1 + 10.0, -10.0], [y1 + 10.0, slope(y1 + 10.0)], [ys - 10.0, slope(ys - 10.0)]], -big, big);
    parts.push(&frame ^ &under);
    // hide hooks on the back wall with a rolled hide hanging from one
    let iy1 = y1 - T;
    for x in [-14.0, -8.0] {
        parts.push(rod(v(x, iy1 + 0.2, z0 + 24.0), v(x, iy1 - 2.2, z0 + 25.2), cfg.r_haft(0.45), cfg.seg(24)));
    }
    let roll = cyl(-14.0, iy1 - 2.4, z0 + 9.0, cfg.pick(1.7, 1.9), 14.6, cfg.seg(20));
    parts.extend([roll, rod(v(-14.0, iy1 - 2.3, z0 + 23.4), v(-14.0, iy1 - 2.4, z0 + 25.0), cfg.r_haft(0.45), cfg.seg(24))]);
    // the roll stands on a board
    parts.push(bx(-14.0 - 2.4, -14.0 + 2.4, iy1 - 4.6, iy1 - 0.1, z0 - 0.05, z0 + 0.8));
    // shed contents
    parts.push(scraping_beam(cfg, x0 + 4.0, x0 + 24.0, ys + 7.0, z0, z0 + 11.0, &mut rng));
    let (stack, _) = bark_stack(cfg, 3.0, 18.4, ys + 9.5, iy1 - 0.3, z0, &mut rng);
    parts.push(stack);
    parts.push(barrel(cfg, 14.0, ys + 4.6, z0 - 0.05, 3.4, 9.0));
    parts.push(&leather_pile(cfg, -12.0, iy1 - 5.0, z0, &mut rng) - &bx(-big, big, iy1, big, -big, big));
    // detail pass: a handcart of bark between the pits and the left frame, raw hides on a pallet and a
    // carrying pole with two buckets in the front right of the yard
    let mut r3 = Rng::new((seed + 11) as u64);
    parts.extend([
        hand_cart(cfg, -8.0, vy1 + 4.6, z0, &mut r3),
        raw_hides(cfg, 10.0, vy1 + 5.0, z0, &mut r3),
        carry_pole(cfg, 18.2, vy1 + 2.6, vy1 + 9.0, z0),
    ]);
    let building = union(&parts);
    // roof: lean-to slab on the 45-degree plane, eaves overhang, shingle rows, locating rail
    let tv = T / 45.0_f64.to_radians().cos();
    let (ye0, ye1) = (ys - 2.6, y1 + 1.0);
    let xe = w / 2.0 + 2.0;
    let sf = 0.9;
    let k = T * 0.5_f64.sqrt();
    let slab = prism(
        &[
            [ye0, slope(ye0) + sf],
            [ye0 + sf, slope(ye0) + sf],
            [ye1, slope(ye1)],
            [ye1 - k, slope(ye1) + k],
            [ye0, slope(ye0) + tv],
        ],
        -xe,
        xe,
    );
    let dir = v(0.0, 45.0_f64.to_radians().cos(), 45.0_f64.to_radians().sin());
    let n = v(0.0, -45.0_f64.to_radians().sin(), 45.0_f64.to_radians().cos());
    let gx = dir.cross(n);
    let rows = roof_rows(
        cfg,
        2.0 * xe,
        (ye1 - ye0) / 45.0_f64.to_radians().cos() - T,
        "shingle",
        &mut Rng::new((seed + 1) as u64),
        None,
    );
    let rows = slope_xf(&rows, v(0.0, ye0, slope(ye0) + tv), gx, dir, n);
    let rail = bx(x0 + p + 0.5, x1 - p - 0.5, ys + p + CLEAR, ys + p + CLEAR + 1.6, zf - 3.0, slope(ys + p + 2.5) + 1.0);
    let rail = &rail
        ^ &prism(
            &[[ys - 10.0, -10.0], [y1 + 10.0, -10.0], [y1 + 10.0, slope(y1 + 10.0) + tv], [ys - 10.0, slope(ys - 10.0) + tv]],
            -big,
            big,
        );
    let rail = &rail
        - &union(
            &[x0 + p / 2.0, x1 - p / 2.0]
                .into_iter()
                .map(|x| bx(x - p / 2.0 - CLEAR, x + p / 2.0 + CLEAR, -big, big, -big, big))
                .collect::<Vec<_>>(),
        );
    let roof = union(&[slab, rows, rail]);
    Ok(Built { pieces: vec![("yard", building), ("roof", roof)], info: Vec::new() })
}

fn ell(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, seg: i64) -> Manifold {
    sphere(1.0, cfg.seg(seg as usize)).scale(rx, ry, rz).translate(x, y, z)
}

/// Packed-earth top: shallow scuffs and a scatter of pebbles (resin only).
fn earth(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z: f64,
    rng: &mut Rng,
    holes: &[[f64; 4]],
    n: i64,
) -> (Vec<Manifold>, Vec<Manifold>) {
    if cfg.fdm {
        return (Vec::new(), Vec::new());
    }
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    for _ in 0..n {
        let (x, y) = (rng.uniform(x0 + 1.0, x1 - 1.0), rng.uniform(y0 + 1.0, y1 - 1.0));
        if holes.iter().copied().any(|[a0, a1, b0, b1]| a0 - 1.0 < x && x < a1 + 1.0 && b0 - 1.0 < y && y < b1 + 1.0) {
            continue;
        }
        if rng.unit() < 0.6 {
            cuts.push(ell(cfg, x, y, z, rng.uniform(0.8, 1.8), rng.uniform(0.6, 1.4), 0.22, 16));
        } else {
            adds.push(ell(cfg, x, y, z - 0.1, rng.uniform(0.4, 0.75), rng.uniform(0.35, 0.6), 0.35, 12));
        }
    }
    (cuts, adds)
}

/// Cobbled floor under the shed: rows of rounded setts standing a little proud of the earth.
fn cobbles(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let step = cfg.pick(2.6, 3.2);
    for (j, y) in arange(y0 + step / 2.0, y1 - step / 2.0 + 0.01, step).into_iter().enumerate() {
        let off = (j % 2) as f64 * step / 2.0;
        for x in arange(x0 + step / 2.0 + off, x1 - step / 2.0 + 0.01, step) {
            let rx = step * 0.42 + rng.uniform(-0.15, 0.1);
            let ry = step * 0.4 + rng.uniform(-0.15, 0.1);
            out.push(ell(
                cfg,
                x + rng.uniform(-0.15, 0.15),
                y + rng.uniform(-0.15, 0.15),
                z - 0.2,
                rx,
                ry,
                cfg.pick(0.55, 0.7),
                16,
            ));
        }
    }
    out
}

/// Row of square tanning pits sunk into the slab. Returns (cuts, adds): the pit voids above the liquor
/// and the plank coping round each pit, the liquor surface ripples, a hide half-sunk in one pit and the
/// plunging pole leaning in another.
fn vats(cfg: &Cfg, xs: &[[f64; 2]], y0: f64, y1: f64, z0: f64, depth: f64, rng: &mut Rng) -> (Vec<Manifold>, Vec<Manifold>) {
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    let (rim_w, rim_h) = (cfg.fdm_min(1.0, 1.4), cfg.fdm_min(0.7, 1.0));
    for (k, [a, b]) in xs.iter().copied().enumerate() {
        // liquor level differs from pit to pit
        let lev = z0 - depth + [0.0, 0.6, -0.3, 0.3][k % 4];
        cuts.push(bx(a, b, y0, y1, lev, z0 + 1.0));
        // plank coping: four boards round the pit mouth, the long ones overlapping the short
        let mut cop = vec![
            bx(a - rim_w, b + rim_w, y0 - rim_w, y0, z0 - 0.05, z0 + rim_h),
            bx(a - rim_w, b + rim_w, y1, y1 + rim_w, z0 - 0.05, z0 + rim_h),
            bx(a - rim_w, a, y0, y1, z0 - 0.05, z0 + rim_h * 0.8),
            bx(b, b + rim_w, y0, y1, z0 - 0.05, z0 + rim_h * 0.8),
        ];
        // board joints and corner pegs
        if !cfg.fdm {
            cop = cop
                .iter()
                .map(|c| {
                    diff(
                        c,
                        &[bx(a + (b - a) * 0.5 - 0.15, a + (b - a) * 0.5 + 0.15, y0 - 2.0, y1 + 2.0, z0 + rim_h - 0.2, z0 + 2.0)],
                    )
                })
                .collect::<Vec<_>>();
            cop.extend([a - rim_w / 2.0, b + rim_w / 2.0].into_iter().flat_map(|x| {
                [y0 - rim_w / 2.0, y1 + rim_w / 2.0].into_iter().map(move |y| cyl(x, y, z0 + rim_h - 0.1, 0.35, 0.3, 12))
            }));
        }
        adds.extend(cop);
        // revetment boards on the pit walls above the liquor (vertical grooves)
        if !cfg.fdm {
            for x in arange(a + 1.8, b - 0.5, 1.8) {
                for y in [y0, y1] {
                    cuts.push(bx(x - 0.15, x + 0.15, y - 0.25, y + 0.25, lev, z0 + 1.0));
                }
            }
            for y in arange(y0 + 1.8, y1 - 0.5, 1.8) {
                for x in [a, b] {
                    cuts.push(bx(x - 0.25, x + 0.25, y - 0.15, y + 0.15, lev, z0 + 1.0));
                }
            }
        }
        // sluggish ripples / scum on the liquor
        if !cfg.fdm {
            for _ in 0..3 {
                adds.push(
                    &ell(
                        cfg,
                        rng.uniform(a + 1.5, b - 1.5),
                        rng.uniform(y0 + 1.5, y1 - 1.5),
                        lev,
                        rng.uniform(0.8, 1.5),
                        rng.uniform(0.6, 1.2),
                        0.18,
                        12,
                    ) ^ &bx(a, b, y0, y1, lev - 1.0, lev + 1.0),
                );
            }
        }
        // a hide being worked, one fold sticking up out of the liquor
        if k == 1 {
            let ht = cfg.fdm_min(0.8, 1.2);
            let (cx, cy) = ((a + b) / 2.0, (y0 + y1) / 2.0);
            let fold = prism(
                &[
                    [cy - 2.6, lev - 0.5],
                    [cy - 1.6, lev + 2.4],
                    [cy + 0.2, lev + 2.9],
                    [cy + 2.2, lev + 1.6],
                    [cy + 2.6, lev - 0.5],
                ],
                cx - 3.0,
                cx - 3.0 + ht,
            );
            let fold2 = prism(&[[cy - 2.0, lev - 0.5], [cy - 0.4, lev + 1.6], [cy + 1.8, lev - 0.5]], cx + 0.8, cx + 0.8 + ht);
            let flat = bx(a + 0.6, b - 0.6, cy - 2.6, cy + 2.6, lev - 0.3, lev + 0.25);
            adds.push(&union(&[fold, fold2, flat]) ^ &bx(a, b, y0, y1, lev - 1.0, z0 + 5.0));
        }
    }
    (cuts, adds)
}

/// Long tanner's pole with a hook at its lower end, leaning across a pit.
fn plunge_pole(cfg: &Cfg, p_bot: V3, p_top: V3) -> Manifold {
    let rh = cfg.r_haft(0.55);
    let pole = rod(p_bot, p_top, rh, cfg.seg(24));
    let mut d = p_top - p_bot;
    d = d / d.len();
    let hook_tip = p_bot + v(0.0, 0.0, 1.8) - d * 1.0;
    union(&[pole, rod(p_bot, hook_tip, rh, cfg.seg(24)), at(&sphere(rh, 12), p_bot)])
}

/// Outline (x, z) of a flayed hide stretched flat: an oval body with four leg flaps on the diagonals,
/// a neck at the top and a short tail at the bottom, and a slightly ragged edge.
fn hide_outline(cx: f64, cz: f64, rx: f64, rz: f64, rng: &mut Rng, n: i64) -> Vec<[f64; 2]> {
    let mut pts = Vec::new();
    for t in linspace_open(0.0, 2.0 * PI, n as usize) {
        let mut r = 1.0;
        for (ang, amp, wid) in
            [(45, 0.2, 16.0), (135, 0.2, 16.0), (225, 0.24, 15.0), (315, 0.24, 15.0), (90, 0.08, 20.0), (270, 0.1, 10.0)]
        {
            let da = modulo(t.to_degrees() - ang as f64 + 180.0, 360.0) - 180.0;
            r += amp * (-(da / wid).powi(2)).exp();
        }
        // waisting between the flaps
        for ang in [68, 112, 248, 292] {
            let da = modulo(t.to_degrees() - ang as f64 + 180.0, 360.0) - 180.0;
            r -= 0.06 * (-(da / 14.0).powi(2)).exp();
        }
        r *= 1.0 + rng.uniform(-0.015, 0.015);
        pts.push([cx + rx * r * t.cos() / 1.18, cz + rz * r * t.sin() / 1.18]);
    }
    pts
}

/// Polygon in the XZ plane, extruded through y in [y0, y1].
fn xz_plate(pts: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    Manifold::extrude(&section(pts), y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Upright hide stretching frame in the XZ plane: two posts dug into the yard, top and bottom rails
/// pegged through them, and a hide laced into the opening by cords running out to the frame.
/// yaw rotates the finished frame about the vertical axis through pivot (x, y).
fn drying_frame(cfg: &Cfg, xa: f64, xb: f64, y: f64, z0: f64, h: f64, rng: &mut Rng, yaw: f64, pivot: [f64; 2]) -> Manifold {
    let p = cfg.fdm_min(1.8, 2.0);
    let ht = cfg.fdm_min(0.8, 1.2);
    let rh = cfg.r_haft(0.42);
    let posts = [xa, xb]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, y - p / 2.0, y + p / 2.0, z0 - 0.5, z0 + h))
        .collect::<Vec<_>>();
    let (zt, zb) = (z0 + h - 2.2, z0 + 2.6);
    let rails = vec![
        bx(xa - 1.6, xb + 1.6, y - p / 2.0 + 0.2, y + p / 2.0 - 0.2, zt - 1.6, zt),
        bx(xa - 1.0, xb + 1.0, y - p / 2.0 + 0.2, y + p / 2.0 - 0.2, zb, zb + 1.6),
    ];
    let pegs = if cfg.fdm {
        Vec::new()
    } else {
        [xa, xb]
            .into_iter()
            .flat_map(|x| [zt - 0.8, zb + 0.8].into_iter().map(move |zz| cyl(x, y + p / 2.0 - 0.3, zz, 0.35, 0.6, 12)))
            .collect::<Vec<_>>()
    };
    // rammed-earth collars / chocks round each post foot
    let feet = [xa, xb]
        .into_iter()
        .map(|x| {
            prism(
                &[[y - 2.4, z0 - 0.05], [y + 2.4, z0 - 0.05], [y + p / 2.0, z0 + 2.4], [y - p / 2.0, z0 + 2.4]],
                x - p / 2.0,
                x + p / 2.0,
            )
        })
        .collect::<Vec<_>>();
    let (ix0, ix1, iz0, iz1) = (xa + p / 2.0, xb - p / 2.0, zb + 1.6, zt - 1.6);
    let (cx, cz) = ((ix0 + ix1) / 2.0, (iz0 + iz1) / 2.0);
    let (rx, rz) = ((ix1 - ix0) / 2.0 - 1.2, (iz1 - iz0) / 2.0 - 1.1);
    let pts = hide_outline(cx, cz, rx, rz, rng, 72);
    // keep the stretched hide inside the opening with a clear gap for the lacing
    let pts =
        pts.iter().copied().map(|[x, z]| [x.max(ix0 + 1.3).min(ix1 - 1.3), z.max(iz0 + 1.2).min(iz1 - 1.2)]).collect::<Vec<_>>();
    let mut hide = xz_plate(&pts, y - ht / 2.0, y + ht / 2.0);
    // backbone line and a few stretch creases on the flesh side
    if !cfg.fdm {
        hide = diff(
            &hide,
            &[
                vec![bx(cx - 0.15, cx + 0.15, y - ht / 2.0 - 0.1, y - ht / 2.0 + 0.2, cz - rz * 0.8, cz + rz * 0.8)],
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| {
                        [-2.5, 2.5].into_iter().map(move |dz| {
                            rod(
                                v(cx + s * 1.5, y - ht / 2.0, cz + dz),
                                v(cx + s * rx * 0.55, y - ht / 2.0, cz + dz + s * 0.0 + 1.2 * sign(dz)),
                                0.17,
                                8,
                            )
                            .translate(0.0, 0.05, 0.0)
                        })
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    // lacing: cords from holes round the hide edge out to the nearest frame member
    let mut laces = Vec::new();
    for i in (3..pts.len()).step_by(5) {
        let [x, z] = pts[i as usize];
        let (dl, dr, dbt, dtp) = (x - ix0, ix1 - x, z - iz0, iz1 - z);
        let m = dl.min(dr).min(dbt).min(dtp);
        let ins;
        let tgt;
        if m == dl {
            (tgt, ins) = ([ix0 - 0.6, z], [x + 0.8, z]);
        } else if m == dr {
            (tgt, ins) = ([ix1 + 0.6, z], [x - 0.8, z]);
        } else if m == dbt {
            (tgt, ins) = ([x, iz0 - 0.6], [x, z + 0.8]);
        } else {
            (tgt, ins) = ([x, iz1 + 0.6], [x, z - 0.8]);
        }
        laces.push(rod(v(ins[0], y, ins[1]), v(tgt[0], y, tgt[1]), rh, 10));
    }
    let mut fr = union(&[posts, rails, pegs, feet, vec![hide], laces].concat());
    if yaw != 0.0 {
        fr = fr.translate(-pivot[0], -pivot[1], 0.0).rotate(0.0, 0.0, yaw).translate(pivot[0], pivot[1], 0.0);
    }
    fr
}

/// Drying pole on two forked posts with a hide hung over it, hair side out, the flaps hanging down
/// either side with ragged leg ends.
fn drying_pole(cfg: &Cfg, xa: f64, xb: f64, y: f64, z0: f64, h: f64, rng: &mut Rng) -> Manifold {
    let rp = cfg.r_haft(1.0);
    let rr = cfg.r_haft(0.8);
    let ht = cfg.fdm_min(0.8, 1.2);
    let mut parts = Vec::new();
    for x in [xa, xb] {
        parts.push(cyl(x, y, z0 - 0.5, rp, h + 0.5, cfg.seg(20)));
        // the fork
        for s in [-1.0, 1.0] {
            parts.push(rod(v(x, y, z0 + h - 0.6), v(x, y + s * 1.6, z0 + h + 2.0), cfg.r_haft(0.6), cfg.seg(24)));
        }
        parts.push(ell(cfg, x, y, z0, 1.8, 1.8, 0.8, 16));
    }
    let zp = z0 + h + rr * 0.6;
    parts.push(cyl_x(y, zp, rr, xa - 2.0, xb + 2.0, cfg.seg(20)));
    // the hide: a shell over the pole and two flaps
    let (hx0, hx1) = (xa + 2.4, xb - 2.4);
    let shell = &cyl_x(y, zp, rr + ht, hx0, hx1, cfg.seg(28)) - &cyl_x(y, zp, rr - 0.05, hx0 - 1.0, hx1 + 1.0, cfg.seg(28));
    parts.push(&shell ^ &bx(hx0 - 1.0, hx1 + 1.0, y - 5.0, y + 5.0, zp, zp + 5.0));
    for s in [-1.0, 1.0] {
        let yy = y + s * (rr + ht / 2.0);
        let mut drop = vec![[hx0, zp + 0.6]];
        let n = 9;
        for i in 0..n + 1 {
            let f = i as f64 / n as f64;
            let xi = hx0 + (hx1 - hx0) * f;
            let dz = 9.0
                + 3.2 * (-((f - 0.18) / 0.1).powi(2)).exp()
                + 3.2 * (-((f - 0.82) / 0.1).powi(2)).exp()
                + rng.uniform(-0.4, 0.4);
            drop.push([xi, zp - dz]);
        }
        drop.push([hx1, zp + 0.6]);
        parts.push(xz_plate(&drop, yy - ht / 2.0, yy + ht / 2.0));
    }
    union(&parts)
}

/// Fleshing beam: a barked half-log sloping from the floor up to waist height, its raised end on a
/// pair of splayed legs, a hide thrown over the top end and a two-handled fleshing knife lying on it.
fn scraping_beam(cfg: &Cfg, x_lo: f64, x_hi: f64, y: f64, z0: f64, z_hi: f64, rng: &mut Rng) -> Manifold {
    let l = (x_hi - x_lo).hypot(z_hi - z0);
    let ang = (z_hi - z0).atan2(x_hi - x_lo).to_degrees();
    let r = 2.2;
    let ht = cfg.fdm_min(0.8, 1.2);
    // local frame: beam axis along +x from 0 to L at z = r (resting on z = 0)
    let mut beam = cyl_x(0.0, r, r, 0.0, l, cfg.seg(32));
    // bark ridges on the underside, worn smooth on top where the hides are worked
    if !cfg.fdm {
        for a in linspace(110.0, 250.0, 6) {
            let g = bx(0.8, l - 0.8, -0.17, 0.17, r - 0.3, r + 0.5)
                .rotate(a + rng.uniform(-5.0, 5.0), 0.0, 0.0)
                .translate(0.0, 0.0, r);
            beam = &beam - &g;
        }
    }
    let (hx0, hx1) = (l - 10.0, l - 1.5);
    let shell = &cyl_x(0.0, r, r + ht, hx0, hx1, cfg.seg(32)) - &cyl_x(0.0, r, r - 0.05, hx0 - 1.0, hx1 + 1.0, cfg.seg(32));
    let shell = &shell ^ &bx(hx0 - 1.0, hx1 + 1.0, -9.0, 9.0, r, r + 6.0);
    let mut flaps = Vec::new();
    for s in [-1.0, 1.0] {
        let yy = s * (r + ht / 2.0);
        let mut pts = vec![[hx0, r + 0.1]];
        for i in 0..8 {
            let f = i as f64 / 7.0;
            pts.push([hx0 + (hx1 - hx0) * f, r - 3.0 - 1.4 * (f * PI * 1.5).sin() - rng.uniform(0.0, 0.6)]);
        }
        pts.push([hx1, r + 0.1]);
        flaps.push(xz_plate(&pts, yy - ht / 2.0, yy + ht / 2.0));
    }
    // fleshing knife: curved blade across the beam with a handle at each end
    let kx = hx0 + 3.0;
    let bt = cfg.fdm_min(0.7, 1.1);
    let blade = &(&cyl_x(0.0, r, r + ht + 1.4, kx - bt / 2.0, kx + bt / 2.0, cfg.seg(32))
        - &cyl_x(0.0, r, r + ht - 0.15, kx - 1.0, kx + 1.0, cfg.seg(32)))
        ^ &bx(kx - 1.0, kx + 1.0, -9.0, 9.0, r + 0.4, r + 9.0);
    let rh = cfg.r_haft(0.5);
    let ka = 62.0_f64.to_radians();
    let mut hnd = Vec::new();
    for s in [-1.0, 1.0] {
        let py = s * (r + ht + 0.7) * ka.sin();
        let pz = r + (r + ht + 0.7) * ka.cos();
        hnd.push(rod(v(kx, py, pz), v(kx, py + s * 3.0, pz - 1.2), rh, cfg.seg(24)));
    }
    let piece = union(&[vec![beam, shell, blade], flaps, hnd].concat());
    let piece = piece.rotate(0.0, -ang, 0.0).translate(x_lo, y, z0 - 0.4);
    // splayed legs under the raised end, and a chock at the foot
    let ex = x_lo + (l - 2.5) * ang.to_radians().cos();
    let ez = z0 - 0.4 + (l - 2.5) * ang.to_radians().sin();
    let rl = cfg.r_haft(0.8);
    let mut legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(ex, y + s * 0.6, ez + 0.6), v(ex + 1.2, y + s * 3.4, z0 - 0.3), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    legs.push(rod(v(ex + 0.6, y - 2.6, z0 + 2.0), v(ex + 0.6, y + 2.6, z0 + 2.0), cfg.r_haft(0.5), cfg.seg(24)));
    let chock = bx(x_lo - 1.0, x_lo + 1.2, y - 2.0, y + 2.0, z0 - 0.05, z0 + 1.2);
    union(&[vec![piece, chock], legs].concat())
}

/// Stack of curled oak-bark slabs (for grinding into tan) laid along X in staggered courses, convex
/// side up, with a few loose pieces leaning on the front.
fn bark_stack(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, rng: &mut Rng) -> (Manifold, f64) {
    let mut out = Vec::new();
    let ro = cfg.pick(1.7, 1.9);
    let ri = ro - cfg.fdm_min(0.75, 1.2);
    let pitch = 2.0 * ro - 0.25;
    let mut z = z0 + 0.0;
    let ny = ((y1 - y0) / pitch).floor() as i64;
    for layer in 0..4 {
        let n = ny - layer / 2;
        let off = (layer % 2) as f64 * pitch / 2.0 + (layer / 2) as f64 * pitch / 2.0;
        for j in 0..n {
            let yc = y0 + ro + off + j as f64 * pitch;
            if yc + ro > y1 + 0.01 {
                break;
            }
            let a = x0 + rng.uniform(0.0, 1.6);
            let b = x1 - rng.uniform(0.0, 1.6);
            let sl = &cyl_x(yc, z, ro, a, b, cfg.seg(20)) - &cyl_x(yc, z - 0.05, ri, a - 1.0, b + 1.0, cfg.seg(20));
            let mut sl = &sl ^ &bx(a - 1.0, b + 1.0, yc - ro - 1.0, yc + ro + 1.0, z, z + ro + 1.0);
            // cracks across the bark
            if !cfg.fdm {
                sl = diff(
                    &sl,
                    &arange(a + rng.uniform(1.5, 3.0), b - 1.0, rng.uniform(2.5, 4.0))
                        .into_iter()
                        .map(|x| bx(x - 0.15, x + 0.15, yc - 3.0, yc + 3.0, z + ro - 0.35, z + ro + 1.0))
                        .collect::<Vec<_>>(),
                );
            }
            out.push(sl.clone());
        }
        // a flat layer of bark plates as the bed for the next course (ties the course together)
        out.push(bx(x0 + 0.6, x1 - 0.6, y0 + off * 0.5, y1 - 0.2, z + ro - 0.55, z + ro + cfg.fdm_min(0.45, 0.8)));
        z += ro + cfg.fdm_min(0.45, 0.8) - 0.1;
    }
    // bed of bark chips under the stack
    out.push(bx(x0 - 0.6, x1 + 0.6, y0 - 0.6, y1 + 0.2, z0 - 0.05, z0 + 0.5));
    // loose slabs leaning on the stack front
    for x in linspace(x0 + 3.0, x1 - 3.0, 3) {
        let sl = &cyl_x(0.0, 0.0, ro, -3.0, 3.0, cfg.seg(20)) - &cyl_x(0.0, -0.05, ri, -4.0, 4.0, cfg.seg(20));
        let sl = (&sl ^ &bx(-4.0, 4.0, -ro - 1.0, ro + 1.0, 0.0, ro + 1.0)).rotate(0.0, 0.0, 90.0).rotate(-62.0, 0.0, 0.0);
        out.push(sl.translate(x, y0 - 1.0, z0 + 2.8));
    }
    (union(&out), z)
}

/// Three finished, folded leathers on a low pallet.
fn leather_pile(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let mut pal = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(x - 4.4, x + 4.4, y + s * 2.6 - 0.7, y + s * 2.6 + 0.7, z0 - 0.05, z0 + 0.9))
        .collect::<Vec<_>>();
    pal.push(bx(x - 4.6, x + 4.6, y - 3.6, y + 3.6, z0 + 0.9, z0 + 0.9 + cfg.fdm_min(0.8, 1.1)));
    let mut z = z0 + 0.9 + cfg.fdm_min(0.8, 1.1);
    let mut out = pal;
    for _ in 0..3 {
        let h = 1.3;
        let (dx, dy) = (rng.uniform(-0.6, 0.6), rng.uniform(-0.5, 0.5));
        let mut sl = hull(&[
            bx(x - 3.9 + dx, x + 3.9 + dx, y - 3.0 + dy, y + 3.0 + dy, z - 0.05, z + 0.4),
            bx(x - 3.5 + dx, x + 3.5 + dx, y - 2.7 + dy, y + 2.7 + dy, z, z + h),
        ]);
        // fold line
        if !cfg.fdm {
            sl = diff(&sl, &[bx(x - 5.0, x + 5.0, y + dy - 0.15, y + dy + 0.15, z + h - 0.25, z + h + 1.0)]);
        }
        out.push(sl);
        z += h - 0.05;
    }
    union(&out)
}

/// Two-wheeled handcart loaded with curled bark slabs: a plank bed with low sides, spoked wheels on an
/// axle, shafts running out to the front and a prop leg.
fn hand_cart(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let w = cfg.fdm_min(0.8, 1.1);
    let zb = z0 + 3.6;
    let bed = &bx(x - 4.0, x + 4.0, y - 2.4, y + 2.4, zb, zb + 2.2)
        - &bx(x - 4.0 + w, x + 4.0 - w, y - 2.4 + w, y + 2.4 - w, zb + 0.8, zb + 3.0);
    let mut parts = vec![bed];
    for k in 0..6 {
        let a = rng.uniform(-20.0, 20.0);
        // solid curved bark segment
        let sl = &cyl_x(0.0, 0.0, 1.1, -2.2, 2.2, 16) ^ &bx(-3.0, 3.0, -2.0, 2.0, 0.2, 2.0);
        parts.push(sl.translate(0.0, 0.0, -0.2).rotate(0.0, 0.0, a).translate(
            x + rng.uniform(-1.6, 1.6),
            y + rng.uniform(-0.8, 0.8),
            zb + 0.75 + 0.55 * k as f64,
        ));
    }
    let r = 3.0;
    let tw = cfg.fdm_min(0.8, 1.1);
    let sp = cfg.r_haft(0.4);
    for sy in [-1.0, 1.0] {
        let yw = y + sy * (2.4 + tw / 2.0 + 0.1);
        let rim = &cyl_y(x, z0 + r - 0.2, r, yw - tw / 2.0, yw + tw / 2.0, cfg.seg(40))
            - &cyl_y(x, z0 + r - 0.2, r - cfg.fdm_min(0.7, 1.0), yw - 1.0, yw + 1.0, cfg.seg(40));
        parts.extend([rim, cyl_y(x, z0 + r - 0.2, 0.8, yw - tw / 2.0 - 0.2, yw + tw / 2.0 + 0.2, 16)]);
        for k in 0..6 {
            let a = (30.0 + (60 * k) as f64).to_radians();
            parts.push(rod(v(x, yw, z0 + r - 0.2), v(x + (r - 0.5) * a.cos(), yw, z0 + r - 0.2 + (r - 0.5) * a.sin()), sp, 8));
        }
    }
    parts.push(cyl_y(x, z0 + r - 0.2, cfg.r_haft(0.5), y - 3.6, y + 3.6, 12));
    let rh = cfg.r_haft(0.5);
    for sy in [-1.0, 1.0] {
        parts.push(rod(v(x - 3.6, y + sy * 1.8, zb + 0.3), v(x - 9.5, y + sy * 1.6, z0 + 1.0), rh, 10));
    }
    // prop leg
    parts.push(rod(v(x - 3.6, y, zb + 0.1), v(x - 3.9, y, z0 - 0.2), rh, 10));
    union(&parts)
}

/// Pallet of raw hides waiting for the pits: folded, slightly uneven hides stacked on a slatted pallet.
fn raw_hides(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![bx(x - 3.6, x + 3.6, y - 2.6, y + 2.6, z0 - 0.1, z0 + 1.0)];
    if !cfg.fdm {
        parts[0] = diff(
            &parts[0],
            &[y - 1.3, y, y + 1.3]
                .into_iter()
                .map(|yy| bx(x - 4.0, x + 4.0, yy - 0.2, yy + 0.2, z0 + 0.6, z0 + 1.2))
                .collect::<Vec<_>>(),
        );
    }
    let t = cfg.pick(0.8, 1.1);
    let mut z = z0 + 0.95;
    for _ in 0..4 {
        let (dx, dy, a) = (rng.uniform(-0.5, 0.5), rng.uniform(-0.4, 0.4), rng.uniform(-8.0, 8.0));
        let hide = hull(&[bx(-3.2, 3.2, -2.2, 2.2, 0.0, 0.01), bx(-3.0, 3.0, -2.0, 2.0, t, t + 0.01)]);
        // a rolled fold along one edge
        let lip = cyl_y(-3.0, t * 0.5, t * 0.5 + 0.15, -2.0, 2.0, 16);
        parts.push(union(&[hide, lip]).rotate(0.0, 0.0, a).translate(x + dx, y + dy, z));
        z += t - 0.05;
    }
    union(&parts)
}

/// Carrying pole resting across the rims of two lime-water buckets, with rope loops to the handles.
fn carry_pole(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let w = cfg.pick(0.6, 1.0);
    let mut parts = Vec::new();
    for y in [y0, y1] {
        let b = &cone(x, y, z0 - 0.1, 1.4, 1.7, 3.0, 24) - &cone(x, y, z0 + 0.8, 1.4 - w + 0.1, 1.7 - w, 3.0, 24);
        parts.extend([
            b,
            cyl(x, y, z0 + 0.8, 1.6 - w, 1.6, 24),
            &cyl(x, y, z0 + 2.0, 1.75, cfg.pick(0.4, 0.7), 24) - &cyl(x, y, z0, 1.7 - w, 4.0, 24),
        ]);
    }
    let zy = z0 + 3.3;
    parts.push(rod(v(x, y0 - 1.8, zy), v(x, y1 + 1.8, zy), cfg.r_haft(0.6), 12));
    for [y, s] in [[y0, -1.0], [y1, 1.0]] {
        for sx in [-1.0, 1.0] {
            parts.push(rod(v(x, y + s * 1.2, zy), v(x + sx * 1.3, y, z0 + 2.8), cfg.r_haft(0.4), 8));
        }
    }
    union(&parts)
}
