//! Open fish market hall, 3x2. A flagged stone platform with ten square dressed-stone pillars
//! carries a timber wall plate with knee braces; all four sides are open between the pillars. In
//! the hall two long slate slabs on stone piers are laid with fish, crates of crushed ice with
//! fish on top stand by them, and wicker baskets of fish, a gutting barrel and a hanging steelyard
//! scale stand between the stalls. Two pieces: hall and a removable 45-degree slate gable roof with
//! two louvred vents on the ridge; the roof's lip drops inside the wall plate.
use crate::geom::{M3, v};
use crate::kits::coast::{SH, shingle_plate};
use crate::kits::swamp::{barrel, basket};
use crate::kits::village::{G, T, arange, bx, cyl, diff, hull, prism_on, rod, sphere, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 260;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (1.5 * G - 0.2, G - 0.2);
    let (w, d, hw) = (68.0, 42.0, 40.0);
    // platform top
    let p = SH + 1.4;
    // wall-plate underside
    let zb = hw - 5.0;
    let s = 4.4;
    let mut platform = bx(-w / 2.0 - 0.6, w / 2.0 + 0.6, -d / 2.0 - 0.6, d / 2.0 + 0.6, 0.0, p);
    let mut flags = Vec::new();
    for y in arange(-d / 2.0 + 4.6, d / 2.0 - 1.0, 4.6) {
        flags.push(bx(-w / 2.0, w / 2.0, y - 0.17, y + 0.17, p - 0.3, p + 1.0));
    }
    for (k, y) in arange(-d / 2.0 - 0.6, d / 2.0, 4.6).into_iter().enumerate() {
        for x in arange(-w / 2.0 + 2.0 + (k % 2) as f64 * 2.8, w / 2.0 - 1.0, 5.6) {
            flags.push(bx(x - 0.17, x + 0.17, y, y + 4.6, p - 0.3, p + 1.0));
        }
    }
    // FDM: plain platform, the 0.34 mm joints leave knife edges
    if !cfg.fdm {
        platform = diff(&platform, &flags);
    }
    // pillars, wall plate and knee braces
    let (px, py) = (w / 2.0 - s / 2.0, d / 2.0 - s / 2.0);
    let xs = [-px, -w / 6.0, w / 6.0, px];
    let pts = [
        xs.into_iter().flat_map(|x| [-1.0, 1.0].into_iter().map(move |sy| [x, sy * py])).collect::<Vec<_>>(),
        [-1.0, 1.0].into_iter().map(|sx| [sx * px, 0.0]).collect::<Vec<_>>(),
    ]
    .concat();
    let pillars = pts.iter().copied().map(|[x, y]| pillar(cfg, x, y, p, zb + 0.05, s)).collect::<Vec<_>>();
    let plate = &bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, zb, hw)
        - &bx(-w / 2.0 + T, w / 2.0 - T, -d / 2.0 + T, d / 2.0 - T, zb - 1.0, hw + 1.0);
    let plate = diff(
        &plate,
        &[&bx(-w, w, -d, d, (zb + hw) / 2.0 - 0.17, (zb + hw) / 2.0 + 0.17)
            - &bx(-w / 2.0 + 0.3, w / 2.0 - 0.3, -d / 2.0 + 0.3, d / 2.0 - 0.3, 0.0, hw + 2.0)],
    );
    let rb = cfg.pick(0.7, 0.8);
    let mut braces = Vec::new();
    for [x, y] in pts.iter().copied() {
        // mid pillars on the long sides: braces both ways
        if y.abs() > 0.1 && (x.abs() - px).abs() > 0.1 {
            let yy = (d / 2.0 - T / 2.0).copysign(y);
            for sx in [-1.0, 1.0] {
                braces.push(rod(
                    v(x + sx * (s / 2.0 - 0.3), yy, zb - 6.3),
                    v(x + sx * (s / 2.0 + 6.0), yy, zb + 0.3),
                    rb,
                    cfg.seg(12),
                ));
            }
        } else if y.abs() < 0.1 {
            // end mid pillars: braces along Y
            let xx = (w / 2.0 - T / 2.0).copysign(x);
            for sy in [-1.0, 1.0] {
                braces.push(rod(v(xx, sy * (s / 2.0 - 0.3), zb - 6.3), v(xx, sy * (s / 2.0 + 6.0), zb + 0.3), rb, cfg.seg(12)));
            }
        } else {
            // corners: one brace along each side
            let (sx, sy) = (if x > 0.0 { 1.0 } else { -1.0 }, if y > 0.0 { 1.0 } else { -1.0 });
            let yy = sy * (d / 2.0 - T / 2.0);
            let xx = sx * (w / 2.0 - T / 2.0);
            braces.push(rod(
                v(x - sx * (s / 2.0 - 0.3), yy, zb - 6.3),
                v(x - sx * (s / 2.0 + 6.0), yy, zb + 0.3),
                rb,
                cfg.seg(12),
            ));
            braces.push(rod(
                v(xx, y - sy * (s / 2.0 - 0.3), zb - 6.3),
                v(xx, y - sy * (s / 2.0 + 6.0), zb + 0.3),
                rb,
                cfg.seg(12),
            ));
        }
    }
    // stalls: two slate slabs with fish
    let mut stalls = vec![
        slab_table(cfg, -27.0, -3.0, -11.5, -4.5, p, 9.0, &mut rng, true),
        slab_table(cfg, 3.0, 27.0, 4.5, 11.5, p, 9.0, &mut rng, true),
    ];
    // ice crates: a pair with one on top by each slab, and singles
    stalls.extend([
        ice_crate(cfg, 6.0, -9.0, p, &mut rng, 7.0, 5.0, 3.6, 4.0, 2),
        ice_crate(cfg, 13.5, -9.0, p, &mut rng, 7.0, 5.0, 3.6, -3.0, 2),
        ice_crate(cfg, -7.0, 9.0, p, &mut rng, 7.0, 5.0, 3.6, -5.0, 2),
        ice_crate(cfg, -14.5, 9.0, p, &mut rng, 7.0, 5.0, 3.6, 3.0, 2),
    ]);
    stalls.push(ice_crate(cfg, 9.7, -9.0, p + 3.6, &mut rng, 7.0, 5.0, 3.6, 0.0, 3));
    // baskets of fish, a gutting barrel and the steelyard
    stalls.extend([
        basket(cfg, 22.0, -10.0, p - 0.1, 2.2, 2.8, 4.0, 3, Some(&mut rng)),
        basket(cfg, 27.0, -7.5, p - 0.1, 2.0, 2.6, 3.6, 2, Some(&mut rng)),
        basket(cfg, -22.0, 9.5, p - 0.1, 2.2, 2.8, 4.0, 3, Some(&mut rng)),
        basket(cfg, -27.0, 6.0, p - 0.1, 2.0, 2.6, 3.6, 2, Some(&mut rng)),
        barrel(cfg, -26.5, -15.5, p - 0.05, 2.4, 5.0),
        steelyard(cfg, -1.0, 0.0, p + 22.0, p),
    ]);
    let keep = bx(-w / 2.0 - 1.2, w / 2.0 + 1.2, -d / 2.0 - 1.2, d / 2.0 + 1.2, -1.0, 80.0);
    let ground = shingle_plate(cfg, hx, hy, &mut rng, &keep, Some(30));
    let hall = union(&[vec![ground, platform, plate], pillars, braces, stalls].concat());
    let (roof, info) =
        gable_roof(cfg, w, d, hw, &mut Rng::new((seed + 1) as u64), 45.0, "slate", 2.6, 1.6, 2.4, "plank", None, None, 3.0, None);
    let vents = [-14.0, 14.0].into_iter().map(|xv| ridge_louvre(xv, info.ridge_top, 8.0)).collect::<Vec<_>>();
    Ok(Built { pieces: vec![("hall", hall), ("roof", union(&[vec![roof], vents].concat()))], info: Vec::new() })
}

/// Whole fish lying flat on a surface at z, head toward +X before the yaw a: a rounded body
/// 1.2 mm deep tapering to a forked tail fin (0.7 mm resin, 1.0 mm FDM).
fn fish(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, l: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let t = cfg.pick(0.7, 1.0);
    let body = hull(&[
        s.scale(l * 0.3, l * 0.13, 0.6).translate(0.05 * l, 0.0, 0.6),
        s.scale(l * 0.1, l * 0.07, 0.45).translate(-l * 0.28, 0.0, 0.5),
    ]);
    let tail = hull(&[
        s.scale(0.35, 0.3, t / 2.0).translate(-l * 0.36, 0.0, t / 2.0),
        s.scale(0.35, 0.3, t / 2.0).translate(-l * 0.5, l * 0.13, t / 2.0),
        s.scale(0.35, 0.3, t / 2.0).translate(-l * 0.5, -l * 0.13, t / 2.0),
    ]);
    union(&[body, tail]).rotate(0.0, 0.0, a).translate(x, y, z - 0.1)
}

/// Open plank crate standing at z: a box with its cavity from 1 mm up, board seams and corner
/// battens. Returns (crate, cavity box in local coords) so the caller can fill it.
fn crate_open(cfg: &Cfg, sx: f64, sy: f64, h: f64) -> (Manifold, [f64; 4]) {
    let wt = cfg.pick(0.8, 1.2);
    let mut c = &bx(-sx / 2.0, sx / 2.0, -sy / 2.0, sy / 2.0, 0.0, h)
        - &bx(-sx / 2.0 + wt, sx / 2.0 - wt, -sy / 2.0 + wt, sy / 2.0 - wt, 1.0, h + 1.0);
    if !cfg.fdm {
        c = diff(
            &c,
            &[h / 3.0, 2.0 * h / 3.0]
                .into_iter()
                .map(|zz| {
                    &bx(-sx, sx, -sy, sy, zz - 0.15, zz + 0.15)
                        - &bx(-sx / 2.0 + 0.3, sx / 2.0 - 0.3, -sy / 2.0 + 0.3, sy / 2.0 - 0.3, -1.0, h + 1.0)
                })
                .collect::<Vec<_>>(),
        );
    }
    let bat = [-1.0, 1.0]
        .into_iter()
        .flat_map(|ex| {
            [-1.0, 1.0]
                .into_iter()
                .map(move |ey| bx(ex * sx / 2.0 - 0.6, ex * sx / 2.0 + 0.6, ey * sy / 2.0 - 0.6, ey * sy / 2.0 + 0.6, 0.0, h))
        })
        .collect::<Vec<_>>();
    (union(&[vec![c], bat].concat()), [-sx / 2.0 + wt, sx / 2.0 - wt, -sy / 2.0 + wt, sy / 2.0 - wt])
}

/// Crate of crushed ice standing at z: the open crate filled to near its rim with tumbled ice
/// lumps heaped a little above it, and `fish` fish laid on the ice.
fn ice_crate(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, sx: f64, sy: f64, h: f64, rot: f64, fish_: i64) -> Manifold {
    let (crate_, [x0, x1, y0, y1]) = crate_open(cfg, sx, sy, h);
    let mut fill = vec![bx(x0 - 0.05, x1 + 0.05, y0 - 0.05, y1 + 0.05, 0.9, h - 0.5)];
    let mut lumps = Vec::new();
    for _ in 0..((x1 - x0) * (y1 - y0) / 2.2) as i64 {
        let r = rng.uniform(0.6, 0.9);
        let [ax, ay, az] = [rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0)];
        lumps.push(bx(-r, r, -r, r, -r, r).rotate(ax, ay, az).translate(
            rng.uniform(x0 + 0.5, x1 - 0.5),
            rng.uniform(y0 + 0.5, y1 - 0.5),
            h - 0.6 + rng.uniform(-0.2, 0.3),
        ));
    }
    fill.push(&union(&lumps) ^ &bx(x0 - 0.05, x1 + 0.05, y0 - 0.05, y1 + 0.05, 0.0, h + 0.8));
    let mut parts = [vec![crate_], fill].concat();
    for k in 0..fish_ {
        parts.push(fish(
            cfg,
            x0 + (k + 1) as f64 * (x1 - x0) / (fish_ + 1) as f64,
            0.3 * (-1.0_f64).powf(k as f64),
            h + 0.1,
            90.0 + rng.uniform(-20.0, 20.0),
            (y1 - y0 + 0.6).min(5.0),
        ));
    }
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, z - 0.05)
}

/// Square dressed-stone pillar from z0 to z1: a base block, a jointed shaft and a capital whose
/// flare is 45 degrees, so it prints without support.
fn pillar(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, s: f64) -> Manifold {
    let base = bx(x - s / 2.0 - 0.5, x + s / 2.0 + 0.5, y - s / 2.0 - 0.5, y + s / 2.0 + 0.5, z0 - 0.1, z0 + 1.4);
    let shaft = bx(x - s / 2.0, x + s / 2.0, y - s / 2.0, y + s / 2.0, z0, z1 - 1.6);
    let joints = if !cfg.fdm {
        arange(z0 + 1.4 + 3.6, z1 - 3.0, 3.6)
            .into_iter()
            .map(|zz| {
                &bx(x - s, x + s, y - s, y + s, zz - 0.17, zz + 0.17)
                    - &bx(x - s / 2.0 + 0.3, x + s / 2.0 - 0.3, y - s / 2.0 + 0.3, y + s / 2.0 - 0.3, zz - 1.0, zz + 1.0)
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let cap = hull(&[
        bx(x - s / 2.0, x + s / 2.0, y - s / 2.0, y + s / 2.0, z1 - 1.8, z1 - 1.79),
        bx(x - s / 2.0 - 0.8, x + s / 2.0 + 0.8, y - s / 2.0 - 0.8, y + s / 2.0 + 0.8, z1 - 1.0, z1),
    ]);
    union(&[base, diff(&shaft, &joints), cap])
}

/// Stone fish slab at z: a 1.6 mm slate top on three solid stone piers, laid with fish across it.
fn slab_table(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64, rng: &mut Rng, fish_: bool) -> Manifold {
    let top = bx(x0, x1, y0, y1, z + h - 1.6, z + h);
    let piers = [x0 + 2.0, (x0 + x1) / 2.0, x1 - 2.0]
        .into_iter()
        .map(|x| bx(x - 1.0, x + 1.0, y0 + 1.0, y1 - 1.0, z - 0.1, z + h - 1.55))
        .collect::<Vec<_>>();
    let mut parts = [vec![top], piers].concat();
    if fish_ {
        let yc = (y0 + y1) / 2.0;
        let l = (y1 - y0 - 1.0).min(5.4);
        for (k, xf) in arange(x0 + 2.2, x1 - 1.8, 2.9).into_iter().enumerate() {
            parts.push(fish(
                cfg,
                xf,
                yc + 0.5 * (-1.0_f64).powf(k as f64),
                z + h,
                90.0 * (-1.0_f64).powf(k as f64) + rng.uniform(-12.0, 12.0),
                l,
            ));
        }
    }
    union(&parts)
}

/// Hanging steelyard scale on a post standing on z_floor: the post, an arm, a beam with a
/// counterweight and a pan on three cords.
fn steelyard(cfg: &Cfg, x: f64, y: f64, z_top: f64, z_floor: f64) -> Manifold {
    let rr = cfg.r_haft(0.45);
    let post = bx(x - 0.9, x + 0.9, y - 0.9, y + 0.9, z_floor - 0.1, z_top);
    let arm = bx(x - 0.6, x + 4.6, y - 0.6, y + 0.6, z_top - 1.4, z_top);
    let hang = rod(v(x + 4.0, y, z_top - 1.3), v(x + 4.0, y, z_top - 4.0), rr, cfg.seg(12));
    let beam = bx(x + 1.0, x + 8.5, y - 0.5, y + 0.5, z_top - 4.9, z_top - 3.9);
    let weight = cyl(x + 7.6, y, z_top - 7.2, 0.9, 2.4, cfg.seg(16));
    let wcord = rod(v(x + 7.6, y, z_top - 4.0), v(x + 7.6, y, z_top - 5.0), rr, cfg.seg(12));
    let pan_z = z_top - 12.0;
    let pan = cyl(x + 1.8, y, pan_z, 2.6, 0.8, cfg.seg(24));
    let cords = [0.0_f64, 2.1, 4.2]
        .into_iter()
        .map(|a| rod(v(x + 1.6, y, z_top - 4.6), v(x + 1.8 + 2.0 * a.cos(), y + 2.0 * a.sin(), pan_z + 0.6), rr, cfg.seg(10)))
        .collect::<Vec<_>>();
    union(&[vec![post, arm, hang, beam, weight, wcord, pan], cords].concat())
}

/// Louvred smoke vent astride the ridge at x = xv: a solid core whose long sides carry four
/// louvre slats each (45-degree undersides and tops, so the notches between them print without
/// support) under a small gabled cap with 45-degree soffits.
fn ridge_louvre(xv: f64, r_top: f64, l: f64) -> Manifold {
    let (cy, sp) = (2.6, 1.7);
    let (z0, zt) = (r_top - 1.2, r_top + 5.6);
    let mut parts = vec![bx(xv - l / 2.0, xv + l / 2.0, -cy, cy, r_top - 4.0, zt)];
    // (y, z, x) -> (x, y, z)
    let a = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]);
    for sy in [-1.0, 1.0] {
        for k in 0..4 {
            let zb = z0 + k as f64 * sp;
            let mut poly = vec![[cy - 0.1, zb], [cy + 1.1, zb + 1.2], [cy + 1.1, zb + 1.6], [cy - 0.1, zb + 2.8]];
            if sy < 0.0 {
                poly = poly.iter().rev().map(|[y, z]| [-y, *z]).collect();
            }
            parts.push(prism_on(&poly, xv - l / 2.0, xv + l / 2.0, a, v(0.0, 0.0, 0.0)));
        }
    }
    let cap = vec![[-4.4, zt], [-cy, zt - 1.8], [cy, zt - 1.8], [4.4, zt], [4.4, zt + 1.0], [0.0, zt + 3.6], [-4.4, zt + 1.0]];
    parts.push(prism_on(&cap, xv - l / 2.0 - 0.8, xv + l / 2.0 + 0.8, a, v(0.0, 0.0, 0.0)));
    union(&parts)
}
