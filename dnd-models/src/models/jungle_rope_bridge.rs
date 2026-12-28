//! Liana Bridge (#134), 3x1, one piece: a slat deck on twisted liana cables across a ravine between two carved
//! abutments, each with a stone guardian head on an anchor post.
use crate::geom::{V3, linspace, v};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{
    SIDES, Surface, course_joints, flags, jaguar_mask, leaf, liana, plant, rect_at, reeds, ripples, root, serpent_band,
    step_fret, stone_head, sun_disk, tier, tube, vine,
};
use crate::kits::underdark::{PH, filled, inset, rock};
use crate::kits::village::{G, arange, bx, diff, hull_points, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Func, add};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 134;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (1.5 * G - 0.2, 0.5 * G - 0.2);
    let (n1, n2, n3) = (Noise3::new(7.0, seed as u64), Noise3::new(2.6, (seed + 1) as u64), Noise3::new(1.2, (seed + 2) as u64));
    // water, bank, lower abutment top, deck level
    let (zw, zg, zl, zd) = (PH + 0.8, PH + 7.0, PH + 12.0, PH + 24.0);
    // ravine face of the lower abutment
    let xa = 21.6;
    let boulders = vec![[-3.6, -7.4, 2.6, 1.6], [4.2, 3.0, 2.1, 1.3], [-1.0, 8.6, 1.8, 1.1], [5.6, -9.6, 1.6, 0.9]];
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let z0 = 0.0 * gx;
        // the river bends a little
        let xc = 1.4 * (gy * 0.16 + 0.5).sin();
        let t = (((gx - xc).abs() - 7.0) / 14.5).clamp(0.0, 1.0);
        let sl = zw - 1.3
            + (zg - zw + 1.3) * t.powf(0.75)
            + 1.3 * n1.at(v(gx, gy, z0)) * (PI * t).sin()
            + 0.45 * n2.at(v(gx, gy, z0)) * t;
        let ld = ledges(sl + 0.5 * n2.at(v(gx, gy, z0 + 9.0)), 1.8);
        let k = ((PI * t).sin() * 1.4).clamp(0.0, 1.0);
        let mut land = sl * (1.0 - 0.6 * k) + ld * 0.6 * k + 0.15 * n3.at(v(gx, gy, z0));
        // boulders in the stream
        for [bx_, by, br, bh] in boulders.iter().copied() {
            let q = (1.0 - ((gx - bx_).powi(2) + (gy - by).powi(2)) / br.powi(2)).clamp(0.0, 1.0);
            land = land.max(zw - 0.6 + (bh + 0.3 * n3.at(v(gx, gy, z0))) * q.sqrt() - 0.6 * f64::from(q == 0.0));
        }
        let water = zw + ripples(gx, gy, &n2, 0.2);
        let h = land.max(water);
        let ed = (hx - gx.abs()).min(hy - gy.abs());
        ((gz - h) * 0.75).max(-ed)
    };
    let ground =
        &rock(cfg, &[add(Func(fn_, v(-hx, -hy, -1.0), v(hx, hy, zg + 3.5)), 0.0)], 0.3) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0);
    // abutments: a sloped-and-panelled lower step, then a coursed block carrying the deck
    let mut stone = Vec::new();
    let mut carve = Vec::new();
    for s in [-1.0, 1.0] {
        let r1 = if s > 0.0 { [xa, hx] } else { [-hx, -xa] };
        let lo =
            tier(cfg, [r1[0], r1[1], -hy, hy], PH + 1.0, zl, "mixed", &mut rng, &[], 0.4, &["front", "right", "back", "left"]);
        // how far the lower step's top is inset
        let a = 0.45 * 0.4 * (zl - PH - 1.0) - 0.9;
        let r = if s > 0.0 { [xa + a, hx - a, -hy + a, hy - a] } else { [-hx + a, -xa - a, -hy + a, hy - a] };
        let blk = bx(r[0], r[1], r[2], r[3], zl - 0.4, zd);
        let mut cut = SIDES
            .iter()
            .copied()
            .map(|q| on_side(&course_joints(cfg, side_len(q, r), zl, zd - 2.2, &mut rng, 4.0, 6.6, 0.35, 0.0), q, r))
            .collect::<Vec<_>>();
        cut.push({
            let p = inset(r, 0.4);
            flags(cfg, p[0], p[1], p[2], p[3], zd, &mut rng, 4.6, 0.4)
        });
        let cor = hull_points(
            &[[zd - 2.4, 0.0], [zd - 1.6, -0.8], [zd, -0.8]]
                .into_iter()
                .flat_map(|[z, e]| rect_at(inset(r, e), z))
                .collect::<Vec<_>>(),
        );
        stone.extend([lo, diff(&union(&[blk, cor]), &cut)]);
        // the face over the ravine
        let inner = if s > 0.0 { "left" } else { "right" };
        let l = side_len("front", r);
        carve.extend([on_side(&sun_disk(cfg, 0.0, zl + 6.0, 3.4, -1.1, 0.4, 16), inner, r)]);
        // FDM: plain faces and cornice (the masks and hooks are too fine)
        if !cfg.fdm {
            carve.extend(["front", "back"].into_iter().map(|q| {
                on_side(
                    &jaguar_mask(cfg, if q == "front" { -s * l * 0.18 } else { s * l * 0.18 }, zl + 5.2, 2.9, -1.2, 0.4),
                    q,
                    r,
                )
            }));
            carve.extend(["front", "back"].into_iter().flat_map(|q| {
                linspace(-l / 2.0 + 2.6, l / 2.0 - 2.6, 3).map(move |u| {
                    on_side(&step_fret(cfg, u, zd - 1.2, 1.2, -0.4, 0.4, if u > 0.0 { 1.0 } else { -1.0 }), q, inset(r, -0.8))
                })
            }));
        }
        carve.push(on_side(&serpent_band(cfg, -hy + a + 1.6, hy - a - 1.6, zl + 1.4, 2.0, -0.7, 0.4, 1.0), inner, r));
    }
    // ravine face of the upper block, where the deck leaves the stone
    let xb = xa + 0.45 * 0.4 * (zl - PH - 1.0) - 0.9;
    let base = union(&[vec![ground], stone, carve].concat());
    // deck: slats on two deck cables, sagging S between the abutments
    // sag, anchor post centres
    let (s_, xp) = (3.4, 34.4);
    let zb = |x: f64| zd - s_ * (1.0 - (x / xb).powi(2)).max(0.0);
    let dzb = |x: f64| if x.abs() < xb { 2.0 * s_ * x / xb.powi(2) } else { 0.0 };
    // slat thickness, width, half length
    let (ts, ws, ys) = (1.2, 2.0, 10.4);
    let mut slats = Vec::new();
    let mut wraps = Vec::new();
    let xs = arange(-31.0, 31.01, 2.6);
    for x in xs.iter().copied() {
        let k = 1.0_f64.hypot(dzb(x));
        let (t, nv) = ([1.0 / k, dzb(x) / k], [-dzb(x) / k, 1.0 / k]);
        let (ya, yb) = (-ys - rng.uniform(0.0, 0.5), ys + rng.uniform(0.0, 0.5));
        // slats lie a little askew
        let tw = rng.uniform(-0.25, 0.25);
        let at = |u: f64, w: f64| [x + t[0] * u + nv[0] * w, zb(x) + t[1] * u + nv[1] * w];
        let c = [at(-ws / 2.0, 0.0), at(-ws / 2.0, ts), at(ws / 2.0, 0.0), at(ws / 2.0, ts)];
        slats.push(hull_points(&c.map(|[cx, cz]| [v(cx - tw, ya, cz), v(cx + tw, yb, cz)]).concat()));
        // lashing over the cable
        for y in [-9.0, 9.0] {
            wraps.push(hull_points(&{
                let mut list = Vec::new();
                for q in [
                    at(-ws / 2.0 - 0.45, -1.6),
                    at(-ws / 2.0 - 0.45, ts + 0.45),
                    at(ws / 2.0 + 0.45, -1.6),
                    at(ws / 2.0 + 0.45, ts + 0.45),
                ] {
                    for w in [-0.5, 0.5] {
                        list.push(v(q[0], y + w, q[1]));
                    }
                }
                list
            }));
        }
    }
    let mut cab = Vec::new();
    for y in [-9.0, 9.0] {
        let xs_c = linspace(-31.0, 31.0, 41).collect::<Vec<_>>();
        let pts = [
            vec![v(xp * -1.0, y * 1.03, zd + 1.2), v(-32.0, y, zd + 0.2)],
            xs_c.iter().copied().map(|x| v(x, y, zb(x) - 0.55)).collect::<Vec<_>>(),
            vec![v(32.0, y, zd + 0.2), v(xp, y * 1.03, zd + 1.2)],
        ]
        .concat();
        cab.push(liana(cfg, &pts, 2, 3.6, 0.45, 8));
    }
    // anchor posts: one plain post and one head post on each abutment (heads on opposite corners, facing the bridge)
    let mut posts = Vec::new();
    let mut heads = Vec::new();
    for s in [-1.0, 1.0] {
        for q in [-1.0, 1.0] {
            let yc = q * 9.3;
            let pr = [s * xp - 2.0, s * xp + 2.0, yc - 1.9, yc + 1.9];
            let headed = q == -s;
            let top = zd + (if headed { 12.4 } else { 13.0 });
            let mut p = bx(pr[0], pr[1], pr[2], pr[3], zd - 0.5, top);
            // jointed shaft (plain in FDM)
            if !cfg.fdm {
                p = diff(
                    &p,
                    &SIDES
                        .iter()
                        .copied()
                        .flat_map(|f| {
                            [zd + 4.6, zd + 8.4].into_iter().map(move |z| on_side(&bx(-1.2, 1.2, -1.0, 0.3, z, z + 0.35), f, pr))
                        })
                        .collect::<Vec<_>>(),
                );
            }
            let bands = [zd + 1.2, zd + 11.0]
                .into_iter()
                .map(|z| {
                    let p = inset(pr, -0.45);
                    bx(p[0], p[1], p[2], p[3], z - 0.7, z + 0.7)
                })
                .collect::<Vec<_>>();
            if headed {
                let hd = stone_head(cfg, s * xp, q * 8.6, top - 0.3, 3.2, 90.0 * -s);
                heads.extend([
                    hd,
                    hull_points(
                        &[[top - 1.6, 0.0], [top - 0.4, 1.0], [top + 0.4, 1.0]]
                            .into_iter()
                            .flat_map(|[z, e]| {
                                [pr[0] - e, pr[1] + e]
                                    .into_iter()
                                    .flat_map(move |x| [pr[2] - e, pr[3] + e].into_iter().map(move |y| v(x, y, z)))
                            })
                            .collect::<Vec<_>>(),
                    ),
                ]);
            } else {
                let cap = hull_points(
                    &[[top - 0.1, 0.5], [top + 0.9, 0.5], [top + 2.6, -1.0]]
                        .into_iter()
                        .flat_map(|[z, e]| {
                            [pr[0] - e, pr[1] + e]
                                .into_iter()
                                .flat_map(move |x| [pr[2] - e, pr[3] + e].into_iter().map(move |y| v(x, y, z)))
                        })
                        .collect::<Vec<_>>(),
                );
                let fr = [("front", 1.0), ("back", -1.0), ("left", 1.0), ("right", -1.0)]
                    .into_iter()
                    .map(|(side, f)| on_side(&step_fret(cfg, 0.0, zd + 6.5, cfg.pick(1.0, 1.4), -0.5, 0.3, f), side, pr))
                    .collect::<Vec<_>>();
                posts.extend([cap]);
                posts.extend(fr);
            }
            posts.extend([p]);
            posts.extend(bands);
        }
    }
    // hand cables, and a zigzag net of thin lianas between each hand cable and the slat ends
    let (sh, zh) = (4.4, zd + 11.0);
    let zh_ = |x: f64| zh - sh * (1.0 - (x / 31.0).powi(2)).max(0.0);
    let mut rail = Vec::new();
    let mut net = Vec::new();
    let mut lv = Vec::new();
    let rn = cfg.pick(0.5, 0.6);
    for q in [-1.0, 1.0] {
        let y = q * 11.0;
        let xs_h = linspace(-31.0, 31.0, 41).collect::<Vec<_>>();
        rail.push(liana(
            cfg,
            &[
                vec![v(-xp, q * 9.3, zh), v(-32.6, q * 10.6, zh)],
                xs_h.iter().copied().map(|x| v(x, y, zh_(x))).collect::<Vec<_>>(),
                vec![v(32.6, q * 10.6, zh), v(xp, q * 9.3, zh)],
            ]
            .concat(),
            2,
            3.6,
            0.45,
            8,
        ));
        let zx = arange(-30.0, 30.01, 3.0);
        let pts = zx
            .iter()
            .copied()
            .enumerate()
            .map(|(i, x)| if i % 2 == 0 { v(x, q * 10.55, zb(x) + ts - 0.3) } else { v(x, q * 10.85, zh_(x) - 0.4) })
            .collect::<Vec<_>>();
        net.push(tube(cfg, &pts, &vec![rn; pts.len()], 8));
        for x in [-xb, xb] {
            net.push(tube(cfg, &[v(x, q * 10.55, zb(x) + ts - 0.3), v(x, q * 10.85, zh_(x) - 0.4)], &vec![rn; 2], 8));
        }
        // living lianas: leaves sprout along the hand cables
        for (j, x) in arange(-27.0, 28.0, cfg.pick(4.5, 9.0)).into_iter().enumerate() {
            let d = if j % 2 != 0 { 1.0 } else { -1.0 };
            let pz = zh_(x) + 0.5;
            lv.push(leaf(cfg, v(x, q * 11.4, pz), v(0.0, q * 0.5, 0.85), v(d, q * 0.15, -0.4), 2.8, 1.7));
            if j % 3 == 0 && !cfg.fdm {
                lv.push(leaf(
                    cfg,
                    v(x + 1.2 * d, q * 11.0, zh_(x + 1.2 * d) + 0.9),
                    v(0.0, 0.0, 1.0),
                    v(d, -q * 0.4, 0.2),
                    2.4,
                    1.5,
                ));
            }
        }
    }
    let m = union(&[vec![base.clone()], slats, wraps, cab, posts.clone(), heads, rail, net, lv].concat());
    // overgrowth: creepers on the abutments, roots over the step, plants on the ravine slopes, leaf litter
    let sf = Surface::new(&union(&[vec![base], posts].concat()));
    let mut ov = Vec::new();
    for s in [-1.0, 1.0] {
        // FDM: no creepers on the faces at the tile edge
        for ang in cfg.choose([0.0, 180.0], [Vec::new()[0], Vec::new()[1]]) {
            // face-local u is +x seen from the front, -x from the back
            let f = if ang == 0.0 { 1.0 } else { -1.0 };
            for [u0, ph] in [[s * 24.4, 0.0], [s * 34.4, 1.0]] {
                ov.push(vine(
                    cfg,
                    &sf,
                    &arange(zd - 2.8, zl + 0.4, -2.2)
                        .into_iter()
                        .map(|z| [f * (u0 + 0.8 * (z * 0.5 + ph).sin()), z])
                        .collect::<Vec<_>>(),
                    &mut rng,
                    Some(ang),
                    2,
                    3.0,
                    1.6,
                ));
            }
        }
        ov.push(root(
            cfg,
            &sf,
            &[[s * (xa - 0.4), -7.0], [s * (xa - 2.4), -6.0], [s * (xa - 5.0), -4.4], [s * (xa - 8.0), -2.6]],
            None,
            1.5,
            0.75,
            1.8,
            0.25,
        ));
        ov.push(root(
            cfg,
            &sf,
            &[[s * (xa - 0.4), 7.6], [s * (xa - 3.0), 8.2], [s * (xa - 6.4), 9.4]],
            None,
            1.3,
            0.7,
            1.8,
            0.25,
        ));
        for [x, y, kind, l] in cfg.choose(
            vec![
                [15.6, -6.6, 1.0, 4.0],
                [18.4, 2.4, 0.0, 3.6],
                [14.0, 8.8, 1.0, 3.4],
                [12.4, -1.6, 0.0, 3.0],
                [19.4, -10.2, 0.0, 3.4],
                [11.2, 5.4, 1.0, 3.0],
            ],
            Vec::new(),
        ) {
            // FDM: no plants on the ledged slopes
            if let Some(h) = sf.down(&[[s * x, -s * y]], 200.0)[0] {
                ov.push(plant(cfg, if cfg.fdm { 1.0 } else { kind }, h.0, l, &mut rng));
            }
        }
    }
    // reeds and broadleaf at the water's edge
    for y in cfg.choose(vec![-10.4_f64, -3.8, 4.6, 10.6], vec![-6.0, 7.0]) {
        for s in [-1.0, 1.0] {
            if let Some(h) = sf.down(&[[s * 8.6 + 1.2 * y.sin(), y]], 200.0)[0] {
                ov.push(reeds(cfg, h.0, 3.4, &mut rng, 6, 1.4, 70.0));
            }
        }
    }
    // FDM: no litter on the slopes (thin wedges)
    for _ in 0..cfg.choose(8, 0) {
        let (x, y) = (rng.choice(&[-1.0, 1.0]) * rng.uniform(9.5, 20.5), rng.uniform(-11.5, 11.5));
        if let Some(h) = sf.down(&[[x, y]], 200.0)[0].filter(|h| h.1[2] > 0.75 && zw + 0.6 < h.0[2] && h.0[2] < zg + 1.5) {
            let g = rng.uniform(2.4, 3.4);
            let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0);
            ov.push(leaf(cfg, h.0, h.1, d, g, g * 0.6));
        }
    }
    filled(vec![("bridge", &union(&[vec![m], ov].concat()) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0))])
}

/// Bedding ledges: mostly level, with a short riser every `step` mm of height.
fn ledges(z: f64, step: f64) -> f64 {
    let q = z / step;
    let f = q - q.floor();
    step * (q.floor() + ((f - 0.62) / 0.38).clamp(0.0, 1.0))
}
