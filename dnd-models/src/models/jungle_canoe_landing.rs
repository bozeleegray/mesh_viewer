//! River Canoe Landing (#135), 3x1, one piece: a river along the left end, a muddy bank rising to the forest floor,
//! a pole jetty with a dugout moored beside it, a second dugout hauled out on rollers, fish traps and two nets drying.
use crate::geom::{V3, interp, linspace, v};
use crate::kits::jungle::{Surface, jar, leaf, plant, reeds, ripples, sag, tube};
use crate::kits::underdark::{PH, ball, filled, lathe, rock};
use crate::kits::village::{G, arange, bx, cyl, cyl_x, cyl_y, diff, hull_points, rod, union};
use crate::kits::village_props::rope_coil;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Func, add};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 135;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (1.5 * G - 0.2, 0.5 * G - 0.2);
    let (n1, n2, n3) = (Noise3::new(6.0, seed as u64), Noise3::new(2.2, (seed + 1) as u64), Noise3::new(0.9, (seed + 2) as u64));
    // water, forest floor, jetty deck
    let (zw, zb, zj) = (PH + 1.0, PH + 4.6, PH + 5.6);
    // shore line
    let xsh = |gy: f64| -4.0 - 0.28 * gy;
    let path = [[1.6_f64, 5.4], [4.2, 3.2], [6.6, 1.4], [9.4, -0.2], [12.0, -1.4]];
    let mut prints = Vec::new();
    // bare footprints from the jetty to the canoe
    for (i, ([ax, ay], [bx_, by])) in path[..path.len() - 1].iter().copied().zip(path[1..].iter().copied()).enumerate() {
        let a = (by - ay).atan2(bx_ - ax);
        let q = 0.9 * (if i % 2 != 0 { 1 } else { -1 }) as f64;
        prints.push(v(ax - q * a.sin(), ay + q * a.cos(), a));
    }
    let puddles = ([7.2, 5.8, 2.6, 1.6], [3.0, -8.6, 2.0, 1.3]);
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let z0 = 0.0 * gx;
        let sx = gx - xsh(gy) - 1.6 * n1.at(v(z0, gy, z0));
        let t = ((sx + 3.0) / 17.0).clamp(0.0, 1.0);
        let land = zw - 0.9 + (zb - zw + 0.9) * t * t * (3.0 - 2.0 * t);
        let mud = (1.0 - (sx - 7.0) / 5.0).clamp(0.0, 1.0);
        let land = land
            + (0.12 + 0.5 * (1.0 - mud)) * (n1.at(v(gx, gy, z0)) + 0.5 * n2.at(v(gx, gy, z0)))
            + 0.1 * mud * n3.at(v(gx, gy, z0));
        // drag rut
        let mut land =
            land - 0.55 * (-((gy + 5.8) / 1.5).powi(2)).exp() * (sx / 2.0).clamp(0.0, 1.0) * ((9.0 - gx) / 2.0).clamp(0.0, 1.0);
        for V3([px, py, a]) in prints.iter().copied() {
            let u = (gx - px) * a.cos() + (gy - py) * a.sin();
            let v_ = -(gx - px) * a.sin() + (gy - py) * a.cos();
            land = land - 0.3 * (1.0 - (u / 1.1).powi(2) - (v_ / 0.55).powi(2)).clamp(0.0, 1.0).sqrt();
        }
        for [px, py, rx, ry] in [puddles.0, puddles.1] {
            let q = ((gx - px) / rx).powi(2) + ((gy - py) / ry).powi(2);
            land = land - 0.5 * ((1.0 - q) / 0.25).clamp(0.0, 1.0);
        }
        let water = zw + ripples(gx, gy, &n2, 0.18);
        let h = land.max(water);
        let ed = (hx - gx.abs()).min(hy - gy.abs());
        ((gz - h) * 0.75).max(-ed)
    };
    let ground =
        &rock(cfg, &[add(Func(fn_, v(-hx, -hy, -1.0), v(hx, hy, zb + 2.5)), 0.0)], 0.3) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0);
    let gs = Surface::new(&ground);
    let gz_ = |x: f64, y: f64| gs.down(&[[x, y]], 200.0)[0].expect("open ground").0[2];
    let mut out = vec![ground];
    // pole jetty: deck poles across two stringers on piles; the land end rests on the bank, a log step below it
    let (jy0, jy1) = (-2.6, 11.6);
    let rp = cfg.pick(0.8, 0.85);
    for x in arange(-35.8, 0.5, 1.7) {
        out.push(cyl_y(x, zj - rp, rp, jy0 - rng.uniform(0.0, 0.4), jy1 + rng.uniform(0.0, 0.4), 14));
    }
    let zs = zj - 2.6;
    for y in [-1.4, 10.4] {
        out.push(cyl_x(y, zs, 1.1, -36.6, 2.4, 20));
        for x in [-35.4, -25.4, -15.4, -5.6] {
            let top = if x < -30.0 { zj + 3.4 } else { zj - 1.0 };
            out.extend([cyl(x, y, 0.5, 1.15, top - 0.5, 16), cyl(x, y, zs - 0.7, 1.5, 1.4, 16)]);
            if x < -30.0 {
                out.extend([ball(cfg, x, y, top, 1.15, [1.0, 1.0, 0.6], 16), cyl(x, y, zj + 1.4, 1.5, 1.2, 16)]);
            }
        }
    }
    out.push(cyl_y(3.8, gz_(3.8, 4.5) + 0.7, 1.4, 0.6, 8.4, 18));
    // dugout moored beside the jetty, paddles inside
    let wt = cfg.pick(1.1, 1.5);
    let za = zw - 1.3;
    out.push(dugout(cfg, 31.0, 6.6, 3.6).translate(-20.8, -8.2, za));
    out.extend([
        paddle(cfg, v(-31.0, -8.6, za + wt + 0.5), v(-15.0, -7.6, za + wt + 0.5), v(0.0, 0.0, 1.0), 2.4),
        paddle(cfg, v(-11.0, -7.4, za + wt + 0.9), v(-24.0, -8.8, za + wt + 1.2), v(0.0, 0.3, 1.0), 2.4),
    ]);
    out.push(tube(cfg, &sag(v(-36.0, -8.2, za + 4.2), v(-35.4, -1.4, zj + 2.2), 1.6, 6), &vec![cfg.pick(0.5, 0.6); 7], 8));
    // second dugout hauled out onto two log rollers
    let (g1, g2) = (gz_(13.6, -5.8), gz_(30.4, -5.8));
    out.extend([[13.6, g1], [30.4, g2]].into_iter().map(|[x, g]| cyl_y(x, g + 0.6, 1.2, -9.8, -1.8, 18)));
    let tilt = (g2 - g1).atan2(16.8).to_degrees();
    out.push(dugout(cfg, 29.0, 6.4, 3.5).rotate(0.0, -tilt, 0.0).translate(22.0, -5.8, (g1 + g2) / 2.0 + 1.4));
    let zc = (g1 + g2) / 2.0 + 1.4 + wt + 0.5;
    out.push(paddle(cfg, v(15.0, -6.6, zc + 0.3), v(29.0, -5.0, zc + 0.9), v(0.0, 0.0, 1.0), 2.4));
    // fish traps: two standing on the jetty, one lying on the mud
    out.extend([
        fish_trap(cfg, 8.4, 2.6).translate(-31.0, 7.4, zj - 0.25),
        fish_trap(cfg, 6.8, 2.1).translate(-26.8, 9.4, zj - 0.25),
    ]);
    out.push(fish_trap(cfg, 8.0, 2.4).rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, 12.0).translate(
        12.0,
        3.2,
        gz_(12.0, 3.2).min(gz_(19.0, 4.6)) + 2.4 * 0.62,
    ));
    out.extend([jar(cfg, -33.4, 1.6, zj - 0.2, 1.8, 4.6), rope_coil(cfg, -21.4, 8.4, zj - 0.2, 2.6, 3)]);
    // drying frame: three posts, a cross pole and two nets
    let zt = PH + 21.4;
    for x in [6.4, 20.8, 35.2] {
        out.extend([
            cyl(x, 10.2, gz_(x, 10.2) - 1.0, 0.95, zt - gz_(x, 10.2) + 2.2, 16),
            ball(cfg, x, 10.2, zt + 1.2, 1.0, [1.0, 1.0, 1.0], 14),
            cyl(x, 10.2, zt - 1.2, 1.3, 2.4, 16),
        ]);
    }
    out.push(cyl_x(10.2, zt, 0.8, 5.0, 36.6, 16));
    out.extend([
        net(cfg, 7.8, 19.4, 10.2, zt - 0.5, PH + 9.6, 2.2, 2.6),
        net(cfg, 22.2, 33.8, 10.2, zt - 0.5, PH + 10.4, 1.8, 2.6),
    ]);
    out.push(paddle(cfg, v(35.2, 9.0, PH + 15.6), v(36.0, 4.2, gz_(36.0, 4.2) + 0.2), v(1.0, 0.0, 0.0), 2.4));
    let m = union(&out);
    // plants: reeds at the shore, ferns and broadleaf on the forest floor, leaf litter
    let sf = Surface::new(&m);
    let mut ov = Vec::new();
    for V3([x, y, l]) in [v(-0.4, -11.2, 3.6), v(0.6, -10.2, 3.0), v(-2.0, -3.8, 3.2), v(-6.2, 12.0, 3.0)] {
        if let Some(h) = sf.down(&[[x, y]], 200.0)[0] {
            ov.push(reeds(cfg, h.0, l, &mut rng, 7, 0.9, 74.0));
        }
    }
    for [x, y, kind, l] in [
        [4.8, 10.8, 1.0, 3.6],
        [36.2, 1.8, 0.0, 3.6],
        [28.0, 5.4, 1.0, 3.4],
        [13.4, 9.0, 0.0, 3.0],
        [36.4, -11.4, 1.0, 3.0],
        [24.0, 1.2, 0.0, 2.8],
    ] {
        if let Some(h) = sf.down(&[[x, y]], 200.0)[0] {
            ov.push(plant(cfg, kind, h.0, l, &mut rng));
        }
    }
    for _ in 0..30 {
        let (x, y) = (rng.uniform(9.0, 37.0), rng.uniform(-12.0, 12.0));
        if let Some(h) = sf.down(&[[x, y]], 200.0)[0].filter(|h| h.1[2] > 0.8 && zb - 0.8 < h.0[2] && h.0[2] < zb + 1.2) {
            let g = rng.uniform(2.4, 3.4);
            let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0);
            ov.push(leaf(cfg, h.0, h.1, d, g, g * 0.6));
        }
    }
    filled(vec![("landing", &union(&[vec![m], ov].concat()) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0))])
}

/// Dugout canoe along X with its keel at z = 0: a log hollowed to a thin wall, with solid raised ends ending in a
/// prow knob, and a low thwart left standing amidships.
fn dugout(cfg: &Cfg, l: f64, w: f64, h: f64) -> Manifold {
    let wt = cfg.pick(1.1, 1.5);
    let t = vec![-1.0, -0.9, -0.7, -0.35, 0.0, 0.35, 0.7, 0.9, 1.0];
    let wf = vec![0.3, 0.62, 0.88, 0.98, 1.0, 0.98, 0.88, 0.62, 0.3];
    let zb = vec![1.3, 0.55, 0.15, 0.0, 0.0, 0.0, 0.15, 0.55, 1.3];
    let zt = vec![0.7, 0.35, 0.1, 0.0, 0.0, 0.0, 0.1, 0.35, 0.7].iter().map(|q| q + h).collect::<Vec<_>>();
    let sec = |x: f64, w_: f64, zb_: f64, zt_: f64, k: i64| {
        let zm = zb_ + (zt_ - zb_) * 0.5;
        let pts = linspace(-PI / 2.0, PI / 2.0, (k + 1) as usize)
            .map(|th| v(x, w_ * th.sin(), zm - (zm - zb_) * th.cos()))
            .collect::<Vec<_>>();
        [pts, vec![v(x, -w_, zt_), v(x, w_, zt_)]].concat()
    };
    let row = |i: usize| sec(t[i] * l / 2.0, wf[i] * w / 2.0, zb[i], zt[i], 10);
    let s = (0..t.len()).map(row).collect::<Vec<_>>();
    let out = union(&s.windows(2).map(|p| hull_points(&p.concat())).collect::<Vec<_>>());
    let mut cut = Vec::new();
    for side in [-1.0, 1.0] {
        let ti = v(0.08, 0.35, 0.7) * side;
        let i =
            ti.0.into_iter()
                .map(|t_| sec(t_ * l / 2.0, interp(t_, &t, &wf) * w / 2.0 - wt, interp(t_, &t, &zb) + wt, h + 3.0, 10))
                .collect::<Vec<_>>();
        cut.extend(i[..i.len() - 1].iter().zip(&i[1..]).map(|(a, b)| hull_points(&[a.to_vec(), b.to_vec()].concat())));
    }
    // the thwart stands 1 mm low
    cut.push(bx(-0.1 * l / 2.0, 0.1 * l / 2.0, -w, w, h - 1.0, h + 3.0));
    let knob = [-1.0, 1.0]
        .into_iter()
        .map(|q| ball(cfg, q * l / 2.0 * 0.95, 0.0, h + 0.75, cfg.pick(0.9, 1.0), [1.3, 1.0, 1.0], 14))
        .collect::<Vec<_>>();
    union(&[vec![diff(&out, &cut)], knob].concat())
}

/// Paddle from the grip end a to the blade tip b; the leaf-shaped blade lies in the plane with normal n.
fn paddle(cfg: &Cfg, a: V3, b: V3, n: V3, wb: f64) -> Manifold {
    let l = (b - a).len();
    let d = (b - a) / l;
    let mut n = n - d * n.dot(d);
    n = n / n.len();
    let w = d.cross(n);
    let lb = 0.38 * l;
    let t = cfg.pick(0.7, 1.1);
    let r = cfg.r_haft(0.5);
    let mut out = vec![rod(a, b - d * lb * 0.8, r, 12), rod(a - w * 1.1, a + w * 1.1, r, 12)];
    out.push(hull_points(
        &[[0.0, 0.3], [0.18, 0.85], [0.55, 1.0], [0.85, 0.7], [1.0, 0.12]]
            .into_iter()
            .flat_map(|[u, v_]| {
                [-1.0, 1.0].into_iter().flat_map(move |q| {
                    [-1.0, 1.0].into_iter().map(move |e| b - d * lb * (1.0 - u) + w * q * v_ * wb / 2.0 + n * e * t / 2.0)
                })
            })
            .collect::<Vec<_>>(),
    ));
    union(&out)
}

/// Funnel fish trap, mouth at z = 0 and the closed tip up along +Z: woven ribs and hoops, a funnel into the mouth.
fn fish_trap(cfg: &Cfg, l: f64, r: f64) -> Manifold {
    let w = cfg.pick(0.9, 1.3);
    let prof = vec![[0.0, 0.0], [r, 0.0], [r, 0.6], [r * 0.95, l * 0.3], [r * 0.6, l * 0.75], [0.8, l], [0.0, l]];
    let rz = |z: f64| {
        interp(
            z,
            &prof[1..].iter().copied().map(|p| p[1]).collect::<Vec<_>>(),
            &prof[1..].iter().copied().map(|p| p[0]).collect::<Vec<_>>(),
        )
    };
    let mut m = vec![lathe(cfg, &prof, 0.0, 0.0, 0.0, 28)];
    m.extend([0.45, l * 0.42, l * 0.8].into_iter().map(|z| {
        lathe(
            cfg,
            &[[rz(z) - 0.6, z - 0.45], [rz(z) + 0.35, z - 0.3], [rz(z) + 0.35, z + 0.3], [rz(z) - 0.6, z + 0.45]],
            0.0,
            0.0,
            0.0,
            28,
        )
    }));
    let rw = cfg.pick(0.6, 1.0);
    for k in 0..9 {
        let a = 2.0 * PI * k as f64 / 9.0;
        let (c, s) = (a.cos(), a.sin());
        let zs = [0.6, l * 0.3, l * 0.6, l * 0.88];
        for (z0, z1) in zs[..3].iter().copied().zip(zs[1..].iter().copied()) {
            m.push(hull_points(&{
                let mut list = Vec::new();
                for z in [z0, z1] {
                    for e in [-0.4, 0.28] {
                        for q in [-rw / 2.0, rw / 2.0] {
                            list.push(v((rz(z) + e) * c - q * s, (rz(z) + e) * s + q * c, z));
                        }
                    }
                }
                list
            }));
        }
    }
    m.push(ball(cfg, 0.0, 0.0, l, cfg.pick(0.8, 1.0), [1.0, 1.0, 1.0], 12));
    diff(
        &union(&m),
        &[lathe(cfg, &[[0.0, -0.1], [r - w, -0.1], [cfg.pick(0.8, 1.0), l * 0.45], [0.0, l * 0.45]], 0.0, 0.0, 0.0, 28)],
    )
}

/// Fishing net hung to dry in the plane y between x0 and x1, from ztop down to a bottom cord that dips to zlo in the
/// middle: a diamond mesh of strands at 45 degrees (prints without supports), border cords and floats.
fn net(cfg: &Cfg, x0: f64, x1: f64, y: f64, ztop: f64, zlo: f64, sagz: f64, sp: f64) -> Manifold {
    let rn = cfg.pick(0.42, 0.55);
    let (xc, hw) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
    let zb = |x: f64| zlo + sagz * ((x - xc) / hw).powi(2);
    let gx = linspace(x0, x1, 13).collect::<Vec<_>>();
    let region = hull_points(&{
        let mut list = Vec::new();
        for x in gx.iter().copied() {
            for q in [-1.0, 1.0] {
                for z in [zb(x), ztop] {
                    list.push(v(x, y + q, z));
                }
            }
        }
        list
    });
    let h = ztop - zlo + 2.0;
    let mut rods = arange(x0 - h - sp, x1 + sp, sp * 2.0_f64.sqrt())
        .into_iter()
        .map(|c| rod(v(c, y, zlo - 1.0), v(c + h, y, zlo - 1.0 + h), rn, 8))
        .collect::<Vec<_>>();
    rods.extend(
        arange(x0 - sp, x1 + h + sp, sp * 2.0_f64.sqrt())
            .iter()
            .map(|q| q + 0.9)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|c| rod(v(c, y, zlo - 1.0), v(c - h, y, zlo - 1.0 + h), rn, 8)),
    );
    let mut out = vec![&union(&rods) ^ &region];
    out.push(tube(cfg, &gx.iter().copied().map(|x| v(x, y, zb(x))).collect::<Vec<_>>(), &vec![rn * 1.25; gx.len()], 8));
    out.extend([x0, x1].into_iter().map(|x| tube(cfg, &[v(x, y, zb(x)), v(x, y, ztop)], &vec![rn * 1.25; 2], 8)));
    out.push(tube(cfg, &[v(x0, y, ztop), v(x1, y, ztop)], &vec![rn * 1.25; 2], 8));
    // floats
    out.extend(
        arange(x0 + 1.6, x1 - 1.0, 3.2)
            .into_iter()
            .map(|x| ball(cfg, x, y, zb(x) - 0.2, cfg.pick(0.7, 0.8), [1.4, 1.0, 0.9], 12)),
    );
    union(&out)
}
