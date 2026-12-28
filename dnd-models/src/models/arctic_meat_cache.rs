//! Raised Meat Cache (1x1). Pieces: base, cache, roof.
use crate::geom::v;
use crate::kits::arctic_village::{H, TW, bundle, drift, snow_cap};
use crate::kits::desert::{lip, lip_gap, xprism};
use crate::kits::swamp::round_pile;
use crate::kits::village::{CLEAR, arange, at, bx, cone, cyl, diff, hull, rod, section, sphere, union};
use crate::kits::village_props::{PIN_H, SOCKET_EXTRA, ladder, pin_r, stilts_lashing};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// post positions (+/-)
const PY: f64 = 4.5;
/// post positions (+/-)
const PX: f64 = 5.5;
/// post radius
const PR: f64 = 1.4;
/// post tops = cache box underside
const ZP: f64 = SNOW + 15.0;
/// cache box half sizes (outer)
const BX: f64 = 8.0;
/// cache box half sizes (outer)
const BY: f64 = 7.0;
/// inner half sizes
const IX: f64 = BX - TW;
/// inner half sizes
const IY: f64 = BY - TW;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 194;
    let mut rng = Rng::new(seed);
    let base = cache_base(cfg, &mut rng);
    Ok(Built { pieces: vec![("base", base), ("cache", cache_box(cfg)), ("roof", cache_roof(cfg))], info: Vec::new() })
}

/// Cache floor thickness: holds the pin sockets and their 45-degree cone tops.
fn fb(cfg: &Cfg) -> f64 {
    cfg.pick(3.6, 4.0)
}

fn zt(cfg: &Cfg) -> f64 {
    // wall top
    ZP + fb(cfg) + 6.0
}

fn cache_box(cfg: &Cfg) -> Manifold {
    let fb_ = fb(cfg);
    let zt_ = zt(cfg);
    let zf = ZP + fb_;
    let outer = bx(-BX, BX, -BY, BY, ZP, zt_);
    let inner = bx(-IX, IX, -IY, IY, zf, zt_ + 1.0);
    let mut cuts = vec![inner];
    if !cfg.fdm {
        let g = 0.34;
        // vertical plank seams, front and back
        for x in arange(-BX + 2.6, BX - 0.5, 2.6) {
            for yf in [-BY, BY] {
                cuts.push(bx(x - g / 2.0, x + g / 2.0, yf - 0.3, yf + 0.3, ZP - 0.1, zt_ + 0.1));
            }
        }
        // and on the ends
        for y in arange(-BY + 2.6, BY - 0.5, 2.6) {
            for xf in [-BX, BX] {
                cuts.push(bx(xf - 0.3, xf + 0.3, y - g / 2.0, y + g / 2.0, ZP - 0.1, zt_ + 0.1));
            }
        }
    }
    let rs = pin_r(cfg) + CLEAR;
    let hs = PIN_H + SOCKET_EXTRA;
    for sx in [-PX, PX] {
        for sy in [-PY, PY] {
            cuts.push(cyl(sx, sy, ZP - 0.5, rs, hs + 0.5, cfg.seg(24)));
            cuts.push(cone(sx, sy, ZP + hs - 0.01, rs, 0.05, rs, cfg.seg(24)));
        }
    }
    let m = diff(&outer, &cuts);
    let mut adds = Vec::new();
    let cb = cfg.fdm_min(1.2, 1.2);
    // corner battens
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x0, y0) = (sx * BX, sy * BY);
            adds.push(bx(
                (x0 - sx * 0.4).min(x0 + sx * (cb - 0.4)),
                (x0 - sx * 0.4).max(x0 + sx * (cb - 0.4)),
                (y0 - sy * 0.4).min(y0 + sy * (cb - 0.4)),
                (y0 - sy * 0.4).max(y0 + sy * (cb - 0.4)),
                ZP,
                zt_,
            ));
        }
    }
    // closed plank hatch on the front: proud panel with horizontal seams, two hide hinges, a toggle latch
    let (hx, hz0, hz1) = (3.0, zf - 0.8, zf + 5.8);
    let dp = cfg.pick(0.6, 1.0);
    let mut panel = bx(-hx, hx, -BY - dp, -BY + 0.05, hz0, hz1);
    if !cfg.fdm {
        panel = diff(
            &panel,
            &arange(hz0 + 2.2, hz1 - 0.5, 2.2)
                .into_iter()
                .map(|z| bx(-hx - 0.1, hx + 0.1, -BY - dp - 0.1, -BY - dp + 0.3, z - 0.17, z + 0.17))
                .collect::<Vec<_>>(),
        );
    }
    adds.push(panel);
    let hh = cfg.fdm_min(1.0, 1.1);
    for z in [hz0 + 1.2, hz1 - 2.2] {
        adds.push(bx(-hx - 1.2, -hx + 1.6, -BY - dp - 0.3, -BY + 0.05, z, z + hh));
    }
    let lr = cfg.pick(0.45, 0.55);
    let zm = (hz0 + hz1) / 2.0;
    adds.push(rod(v(hx - 2.2, -BY - dp - lr + 0.1, zm), v(hx + 0.9, -BY - dp - lr + 0.1, zm), lr, cfg.seg(12)));
    adds.push(cyl(hx + 1.3, -BY - 0.6, zm - 0.6, cfg.pick(0.5, 0.6), 1.2, cfg.seg(12)).rotate(0.0, 0.0, 0.0));
    // latch keeper block
    adds.push(bx(hx + 0.9, hx + 1.7, -BY - 1.0, -BY + 0.05, zm - 0.7, zm + 0.7));
    // bundles inside
    adds.extend([
        bundle(cfg, -1.0, -2.2, zf, 3.9, 1.8, 1.6, 4.0, &[-0.5, 0.0, 0.5]),
        bundle(cfg, 0.6, 1.9, zf, 4.2, 2.0, 1.8, -6.0, &[-0.45, 0.1, 0.55]),
        bundle(cfg, 4.2, -2.4, zf, 1.3, 1.3, 1.3, 0.0, &[0.0]),
    ]);
    // lip on the wall top for the roof
    adds.push(lip(cfg, -IX, IX, -IY, IY, zt_, 0.0));
    union(&[vec![m], adds].concat())
}

fn roof_top(y: f64, zt: f64, e: f64, rise: f64) -> f64 {
    zt + e + rise * (1.0 - y.abs() / 8.6)
}

fn cache_roof(cfg: &Cfg) -> Manifold {
    let zt_ = zt(cfg);
    let (e, rise) = (2.0, 4.0);
    let (rx, ry) = (9.6, 8.6);
    let cs = section(&[[-ry, zt_], [ry, zt_], [ry, zt_ + e], [0.0, zt_ + e + rise], [-ry, zt_ + e]]);
    let roof = xprism(&cs, -rx, rx);
    let mut cuts = vec![lip(cfg, -IX, IX, -IY, IY, zt_, lip_gap(cfg))];
    if !cfg.fdm {
        // plank ends on the eave fascias
        for x in arange(-rx + 2.4, rx - 0.5, 2.4) {
            for yf in [-ry, ry] {
                cuts.push(bx(x - 0.17, x + 0.17, yf - 0.3, yf + 0.3, zt_ - 0.1, zt_ + e + 0.6));
            }
        }
        // gable-end boards
        for xf in [-rx, rx] {
            for y in arange(-ry + 2.4, ry - 0.5, 2.4) {
                cuts.push(bx(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, zt_ - 0.1, zt_ + e + rise + 1.0));
            }
        }
    }
    let roof = diff(&roof, &cuts);
    let s = cfg.fdm_min(0.9, 1.1);
    let sy = 7.2;
    let snow = xprism(
        &section(&[
            [-sy, roof_top(sy, zt_, e, rise) - 0.4],
            [sy, roof_top(sy, zt_, e, rise) - 0.4],
            [sy, roof_top(sy, zt_, e, rise) + s],
            [0.0, zt_ + e + rise + s],
            [-sy, roof_top(sy, zt_, e, rise) + s],
        ]),
        -8.4,
        8.4,
    );
    let mut lumps = Vec::new();
    let rr = s * 0.75;
    // rounded snow edge along both eaves
    for yo in [-sy, sy] {
        let zr = roof_top(sy, zt_, e, rise) + s - rr;
        lumps.push(rod(v(-8.4, yo, zr), v(8.4, yo, zr), rr, cfg.seg(20)));
    }
    // and down both verges
    for xo in [-8.4, 8.4] {
        lumps.push(rod(v(xo, -sy, roof_top(sy, zt_, e, rise) + s - rr), v(xo, 0.0, zt_ + e + rise + s - rr), rr, cfg.seg(20)));
        lumps.push(rod(v(xo, sy, roof_top(sy, zt_, e, rise) + s - rr), v(xo, 0.0, zt_ + e + rise + s - rr), rr, cfg.seg(20)));
        lumps.push(sphere(rr, cfg.seg(20)).translate(xo, 0.0, zt_ + e + rise + s - rr));
    }
    let beta = rise.atan2(ry).to_degrees();
    // ridge pole: its ends stand out of both gables under the snow
    lumps.push(rod(
        v(-rx - 0.8, 0.0, zt_ + e + rise - 0.6),
        v(rx + 0.8, 0.0, zt_ + e + rise - 0.6),
        cfg.pick(0.9, 1.0),
        cfg.seg(24),
    ));
    for [x, yo, a, b] in [
        [-5.5, -1.6, 2.4, 1.4],
        [-1.0, 1.8, 2.8, 1.3],
        [3.6, -1.2, 2.2, 1.2],
        [6.4, 2.2, 1.6, 1.1],
        [-6.8, 4.2, 1.8, 1.2],
        [-2.6, -4.6, 2.2, 1.3],
        [1.8, 5.0, 2.0, 1.1],
        [5.6, -4.8, 1.9, 1.2],
    ] {
        let zc = roof_top(yo, zt_, e, rise) + s - 0.2;
        let tilt = if yo > 0.0 { beta } else { -beta };
        lumps.push(sphere(1.0, cfg.seg(32)).scale(a, b, 0.6).rotate(tilt, 0.0, 0.0).translate(x, yo, zc));
    }
    union(&[vec![roof, snow], lumps].concat())
}

fn cache_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = union(
        &[
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| cyl(sx * PX, sy * PY, 0.0, PR + 2.8, 40.0, cfg.seg(32))))
                .collect::<Vec<_>>(),
            vec![bx(-4.0, 4.0, -12.5, -3.0, 0.0, 40.0)],
        ]
        .concat(),
    );
    let mut parts = vec![snow_plate(cfg, H, rng, &keep, 2, 1, None)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * PX, sy * PY);
            parts.push(round_pile(cfg, x, y, SNOW - 0.4, ZP, PR, rng, true));
            parts.push(stilts_lashing(cfg, x, y, ZP - 4.0, PR * 1.02, 2));
            // snow drift on the windward (+Y) side of each foot
            parts.push(drift(cfg, x, y + 0.6, SNOW - 0.1, 2.2, 1.6, cfg.pick(1.2, 1.3), 90.0));
            parts.push(snow_cap(cfg, x, y, SNOW - 0.1, PR + 1.0, PR + 1.0, 0.9));
        }
    }
    let br = cfg.r_haft(0.55);
    // side braces (one diagonal each side)
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(sx * PX, -PY, SNOW + 3.0), v(sx * PX, PY, ZP - 3.5), br, cfg.seg(12)));
    }
    parts.push(rod(v(-PX, PY, SNOW + 3.0), v(PX, PY, ZP - 3.5), br, cfg.seg(12)));
    let zc = ZP - 1.2;
    parts.push(rod(v(-PX - 0.5, -PY, zc), v(PX + 0.5, -PY, zc), 0.7, cfg.seg(16)));
    let p1 = v(0.0, -PY - 0.7 - 0.65 + 0.3, zc - 0.4);
    parts.push(ladder(cfg, [0.0, -11.2, SNOW + 0.1], p1.0, 5.0, 5, 0.65, 0.5, 0.8));
    parts.push(drift(cfg, 0.0, -11.4, SNOW - 0.1, 3.4, 1.2, 1.0, 0.0));
    // detail pass
    parts.extend([fox(cfg, -2.0, 2.4, 20.0), bone(cfg, 2.0, 8.2, 25.0)]);
    &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 200.0)
}

/// Arctic fox crouched in the snow under the cache, nose up toward it: a low body, a raised head with a
/// pointed snout and two ear points, folded legs as low lumps and a thick tail curled round its feet.
/// About 7 mm long, facing rot degrees from +X; one size up in FDM.
fn fox(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let sg = cfg.seg(18);
    let body = sphere(1.0, sg).scale(2.2, 1.15, 1.1).translate(0.0, 0.0, SNOW + 0.9);
    let chest = sphere(1.0, sg).scale(1.1, 1.0, 1.2).translate(1.7, 0.0, SNOW + 1.4);
    let head = sphere(1.0, sg).scale(0.95, 0.85, 0.8).translate(2.6, 0.0, SNOW + 2.7);
    let snout =
        hull(&[sphere(0.5, 10).translate(3.2, 0.0, SNOW + 2.8), sphere(cfg.pick(0.22, 0.4), 8).translate(4.0, 0.0, SNOW + 3.1)]);
    let ear_r = cfg.pick(0.22, 0.4);
    let ears = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull(&[sphere(0.4, 8).translate(2.4, s * 0.45, SNOW + 3.2), sphere(ear_r, 8).translate(2.3, s * 0.6, SNOW + 4.1)])
        })
        .collect::<Vec<_>>();
    let paws = [2.0, -1.4]
        .into_iter()
        .flat_map(|xx| {
            [-1.0, 1.0].into_iter().map(move |s| sphere(1.0, 10).scale(0.7, 0.45, 0.4).translate(xx, s * 0.8, SNOW + 0.3))
        })
        .collect::<Vec<_>>();
    let mut tail = Vec::new();
    let pts = vec![
        v(-2.0, 0.0, SNOW + 1.0),
        v(-2.9, 0.9, SNOW + 0.8),
        v(-2.4, 2.0, SNOW + 0.6),
        v(-0.8, 2.2, SNOW + 0.6),
        v(0.8, 1.7, SNOW + 0.6),
    ];
    let rs = vec![0.8, 0.9, 0.85, 0.7, 0.5];
    for ((a, ra), (b, rb)) in pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(rs[..rs.len() - 1].iter().copied())
        .zip(pts[1..].iter().copied().zip(rs[1..].iter().copied()))
    {
        tail.push(hull(&[at(&sphere(ra, 12), a), at(&sphere(rb, 12), b)]));
    }
    let k = cfg.pick(1.0, 1.2);
    let m = union(&[vec![body, chest, head, snout], ears, paws, tail].concat())
        .translate(0.0, 0.0, -SNOW)
        .scale(k, k, k)
        .translate(0.0, 0.0, SNOW - 0.15);
    m.rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}

/// Gnawed long bone lying in the snow: a shaft with knobbed ends.
fn bone(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let r = cfg.pick(0.45, 0.6);
    let mut parts = vec![rod(v(-1.9, 0.0, SNOW + r - 0.2), v(1.9, 0.0, SNOW + r - 0.2), r, 10)];
    for xe in [-2.0, 2.0] {
        for dy in [-0.45, 0.45] {
            parts.push(sphere(r + 0.2, 10).translate(xe, dy, SNOW + r - 0.1));
        }
    }
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}
