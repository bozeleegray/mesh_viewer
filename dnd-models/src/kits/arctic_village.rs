use crate::geom::v;
use crate::kits::village::{CLEAR, GableInfo, T, arange, bx, cone, cyl, cyl_x, diff, hull, prism, rod, sphere, union};
use crate::kits::village_props::{PIN_H, SOCKET_EXTRA, pin_r};
use crate::kits::village_terrain::SNOW;
use crate::kits::village_walls::{floorboards, gable_roof, slope_xf};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub const G: f64 = 25.4;
pub const H: f64 = G / 2.0;
/// box wall
pub const TW: f64 = 2.4;

/// Extrude an (x, z) cross-section along Y from y0 to y1.
pub fn ext_y(cs: CrossSection, y0: f64, y1: f64) -> Manifold {
    Manifold::extrude(&cs, y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

pub fn vault_cs(cfg: &Cfg, hw: f64, zc: f64, zb: f64) -> CrossSection {
    let box_ = CrossSection::square(2.0 * hw, zc - zb, false).translate(-hw, zb);
    &box_ + &CrossSection::circle(hw, cfg.seg(48) as i32).translate(0.0, zc)
}

/// Shallow stone oil lamp: a low disc with a cupped top.
pub fn stone_lamp(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(1.9, 2.2);
    let lamp = cyl(x, y, z - 0.1, r, 1.1, cfg.seg(24));
    &lamp - &cyl(x, y, z + 0.6, r - cfg.pick(0.7, 1.0), 1.0, cfg.seg(20))
}

pub fn pot(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    &cyl(x, y, z - 0.1, r, h, cfg.seg(32)) - &cyl(x, y, z + h - 0.7, r - cfg.pick(0.6, 0.9), 1.0, cfg.seg(24))
}

pub fn hearth_ring(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, n: i64, rng: &mut Rng) -> Manifold {
    let hs = cfg.pick(0.8, 1.0);
    let mut parts = vec![cyl(x, y, z - 0.1, r - 0.6, 0.5, cfg.seg(24))];
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64 + rng.uniform(-0.1, 0.1);
        parts.push(sphere(hs * rng.uniform(1.0, 1.25), cfg.seg(14)).scale(1.0, 1.0, 0.8).translate(
            x + r * a.cos(),
            y + r * a.sin(),
            z + 0.3,
        ));
    }
    union(&parts)
}

/// Raised snow platform with a 45-degree chamfer on the edges named in inset ('x0', 'x1', 'y0', 'y1').
pub fn platform(x0: f64, x1: f64, y0: f64, y1: f64, h: f64, inset: &[&'static str]) -> Manifold {
    let c = 1.4;
    let cut = |edge: &str| if inset.contains(&edge) { c } else { 0.0 };
    let top = bx(x0 + cut("x0"), x1 - cut("x1"), y0 + cut("y0"), y1 - cut("y1"), SNOW + h - 0.01, SNOW + h);
    hull(&[bx(x0, x1, y0, y1, SNOW - 0.1, SNOW + h - c), top])
}

pub fn icicle(cfg: &Cfg, x: f64, y: f64, ztop: f64, l: f64) -> Manifold {
    let (r0, r1) = (cfg.pick(0.75, 0.8), cfg.pick(0.35, 0.55));
    union(&[cone(x, y, ztop - l, r1, r0, l, cfg.seg(12)), sphere(r1, cfg.seg(10)).translate(x, y, ztop - l)])
}

/// Flattened half-ellipsoid of snow lying on a surface at height z.
pub fn snow_cap(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(20)).scale(rx, ry, h);
    &e.translate(x, y, z) ^ &bx(x - rx - 1.0, x + rx + 1.0, y - ry - 1.0, y + ry + 1.0, z - 0.2, z + h + 1.0)
}

/// Rumpled pelt lying on a surface at z: a 1.0 mm slab with irregular outline and shallow fold ridges.
pub fn fur(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> Manifold {
    let t = cfg.pick(1.0, 1.3);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hx, hy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let s = sphere(1.0, cfg.seg(12));
    let rc = 0.5;
    let k = rng.integers(6, 9);
    let mut pts = Vec::new();
    for i in 0..k {
        let a = 2.0 * PI * i as f64 / k as f64 + rng.uniform(-0.2, 0.2);
        let f = rng.uniform(0.75, 1.0);
        pts.push([cx + a.cos() * (hx - rc) * f, cy + a.sin() * (hy - rc) * f]);
    }
    let slab = hull(
        &pts.iter().copied().map(|[px, py]| s.scale(rc, rc, t / 2.0).translate(px, py, z + t / 2.0 - 0.1)).collect::<Vec<_>>(),
    );
    let mut parts = vec![slab];
    let tall =
        hull(&pts.iter().copied().map(|[px, py]| s.scale(rc, rc, t).translate(px, py, z + t / 2.0 - 0.1)).collect::<Vec<_>>());
    let rr = cfg.pick(0.4, 0.6);
    for _ in 0..rng.integers(3, 6) {
        let u = rng.uniform(-0.6, 0.6);
        let a = [cx + u * hx, cy - hy * 0.8];
        let b = [cx + u * hx + rng.uniform(-1.0, 1.0), cy + hy * 0.8];
        let ridge = &rod(v(a[0], a[1], z + t - 0.1), v(b[0], b[1], z + t - 0.1), rr, cfg.seg(10)) ^ &tall;
        parts.push(ridge);
    }
    union(&parts)
}

pub fn clip_plate(m: &Manifold) -> Manifold {
    m ^ &bx(-G, G, -G, G, 0.0, 200.0)
}

/// Place a front-face (-Y outward, face at y = 0) local texture on a wall face.
/// side: 'front' (y = c[1]), 'back', 'left' (x = c[0]), 'right'.
pub fn face(m: &Manifold, side: &'static str, c: [f64; 2]) -> Manifold {
    let rot = match side {
        "front" => 0.0,
        "back" => 180.0,
        "left" => -90.0,
        _ => 90.0,
    };
    m.rotate(0.0, 0.0, rot).translate(c[0], c[1], 0.0)
}

/// Floor slab inside a w x d shell from 0 to z1, with (resin) floorboard grooves.
pub fn plank_floor(cfg: &Cfg, w: f64, d: f64, z1: f64) -> Manifold {
    let f = bx(-w / 2.0 + T - 0.05, w / 2.0 - T + 0.05, -d / 2.0 + T - 0.05, d / 2.0 - T + 0.05, 0.0, z1);
    if cfg.fdm { f } else { diff(&f, &[floorboards(w, d, z1, 2.4, 3.0)]) }
}

/// vkit shingle gable roof (removable, lip rails) for a w x d shell of height hw, with a snow
/// blanket over the upper `cover` of both slopes (lobed lower edge) and a rounded ridge drift.
/// Returns (roof, info) with info from gable_roof.
pub fn snow_roof(
    cfg: &Cfg,
    w: f64,
    d: f64,
    hw: f64,
    rng: &mut Rng,
    pitch: f64,
    oe: f64,
    og: f64,
    cover: f64,
) -> (Manifold, GableInfo) {
    let (roof, info) = gable_roof(cfg, w, d, hw, rng, pitch, "shingle", oe, og, 2.4, "plank", None, None, 3.0, None);
    let p = pitch.to_radians();
    let tv = T / p.cos();
    let (ye, xe) = (d / 2.0 + oe, w / 2.0 + og);
    let z_e = hw - oe * p.tan() + tv;
    let r_top = info.ridge_top;
    let sl = ye / p.cos();
    let s = cfg.pick(1.6, 1.8);
    let sph = sphere(1.0, cfg.seg(16));
    let mut parts = vec![roof];
    for sg in [-1.0, 1.0] {
        let dir = v(0.0, -sg * p.cos(), p.sin());
        let n = v(0.0, sg * p.sin(), p.cos());
        let gx = dir.cross(n);
        let o = v(0.0, sg * ye, z_e);
        let a_s = sl * (1.0 - cover) + rng.uniform(-0.3, 0.3);
        let mut loc = vec![bx(a_s, sl + 3.0, -0.4, s, -xe + 0.3, xe - 0.3)];
        for e in arange(-xe + 1.8, xe - 1.0, 3.4) {
            let ra = rng.uniform(0.9, 2.0);
            loc.push(sph.scale(ra, s, rng.uniform(1.6, 2.3)).translate(a_s, 0.0, e));
        }
        let m = slope_xf(&(&union(&loc) ^ &bx(-5.0, sl + 5.0, -0.4, s + 0.05, -xe + 0.3, xe - 0.3)), o, gx, dir, n);
        let half =
            if sg > 0.0 { bx(-500.0, 500.0, 0.0, 500.0, -500.0, 500.0) } else { bx(-500.0, 500.0, -500.0, 0.0, -500.0, 500.0) };
        parts.push(&m ^ &half);
    }
    parts.push(cyl_x(0.0, r_top - 0.2, 2.3, -xe + 0.3, xe - 0.3, cfg.seg(32)));
    (union(&parts), info)
}

/// Lean-to roof slab with a flat underside at zb (prints flat on it) over x0..x1, y0..y1: tf thick
/// at the front (-Y) edge, the top rising at `slope` degrees toward the back. Plank seams run down
/// the slope (resin); pin sockets with 45-degree cone tops sit at pins (x, y); a snow blanket covers
/// the back `cover` of the depth with a lobed lower edge.
pub fn wedge_roof(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    zb: f64,
    tf: f64,
    slope: f64,
    pins: &[[f64; 2]],
    rng: &mut Rng,
    cover: f64,
) -> Manifold {
    let ts = slope.to_radians().tan();
    let ztop = |y: f64| zb + tf + (y - y0) * ts;
    let w = prism(&[[y0, zb], [y1, zb], [y1, ztop(y1)], [y0, ztop(y0)]], x0, x1);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        let top = &w - &w.translate(0.0, 0.0, -0.3);
        for x in arange(x0 + 2.6, x1 - 0.5, 2.6) {
            cuts.push(&bx(x - 0.17, x + 0.17, y0 - 1.0, y1 + 1.0, zb - 1.0, ztop(y1) + 1.0) ^ &top);
        }
    }
    let (rs, hs) = (pin_r(cfg) + CLEAR, PIN_H + SOCKET_EXTRA);
    for [px, py] in pins.iter().copied() {
        cuts.push(cyl(px, py, zb - 0.5, rs, hs + 0.5, cfg.seg(24)));
        cuts.push(cone(px, py, zb + hs - 0.01, rs, 0.05, rs, cfg.seg(24)));
    }
    let s = cfg.pick(1.4, 1.6);
    let ys = y1 - (y1 - y0) * cover;
    let zmax = ztop(y1) + s + 2.0;
    let snow = &(&w.translate(0.0, 0.0, s) - &w) ^ &bx(x0 + 0.4, x1 - 0.4, ys, y1 - 0.3, zb, zmax);
    let sph = sphere(1.0, cfg.seg(24));
    // lobes tilted to the slope, so each meets the roof surface square (no feathered edge)
    let mut lobes = arange(x0 + 2.0, x1 - 1.5, 3.4)
        .into_iter()
        .map(|x| sph.scale(rng.uniform(1.6, 2.4), rng.uniform(0.9, 2.0), s).rotate(slope, 0.0, 0.0).translate(x, ys, ztop(ys)))
        .collect::<Vec<_>>();
    // rounded drift along the back edge
    let yr = y1 - 1.6;
    lobes.push(cyl_x(yr, ztop(yr) + s - 1.2, 1.4, x0 + 0.4, x1 - 0.4, cfg.seg(32)));
    let lobes = &(&union(&lobes) - &w) ^ &bx(x0 + 0.4, x1 - 0.4, y0 + 0.3, y1 - 0.3, zb, zmax);
    union(&[diff(&w, &cuts), snow, lobes])
}

/// Fish lying on its side on a surface at z, head toward yaw (degrees), length about L: hull of
/// head, belly and tail-stem ellipsoids, a flat forked tail fin and (resin) a gill line.
pub fn lying_fish(cfg: &Cfg, x: f64, y: f64, z: f64, yaw: f64, l: f64) -> Manifold {
    let k = l / 6.0;
    let s = sphere(1.0, cfg.seg(20));
    let hz = cfg.pick(0.55, 0.6) * k;
    let body = hull(&[
        s.scale(1.2 * k, 0.75 * k, hz).translate(1.6 * k, 0.0, 0.0),
        s.scale(1.6 * k, 0.95 * k, hz.max(0.65 * k)),
        s.scale(0.6 * k, 0.35 * k, (0.35 * k).max(cfg.pick(0.35, 0.55))).translate(-1.9 * k, 0.0, 0.0),
    ]);
    let ft = cfg.pick(0.35, 0.55);
    let tip = s.scale(0.3, 0.3, ft);
    let fin =
        hull(&[tip.translate(-2.1 * k, 0.0, 0.0), tip.translate(-3.1 * k, 0.9 * k, 0.0), tip.translate(-3.1 * k, -0.9 * k, 0.0)]);
    let notch =
        hull(&[tip.scale(0.5, 0.5, 4.0).translate(-3.4 * k, 0.0, 0.0), tip.scale(0.5, 0.5, 4.0).translate(-2.7 * k, 0.0, 0.0)]);
    let fin = if !cfg.fdm { &fin - &notch } else { fin };
    let mut fish = union(&[body.translate(0.0, 0.0, hz.max(0.65 * k) - 0.2), fin.translate(0.0, 0.0, ft - 0.1)]);
    if !cfg.fdm {
        let gill = bx(0.85 * k - 0.15, 0.85 * k + 0.15, -2.0, 2.0, 0.65 * k + 0.35, 5.0);
        fish = &fish - &gill;
    }
    fish.rotate(0.0, 0.0, yaw).translate(x, y, z)
}

/// Elongated snow drift (flattened half-ellipsoid) lying at z, long axis at yaw degrees.
pub fn drift(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, b: f64, h: f64, yaw: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(24)).scale(a, b, h).rotate(0.0, 0.0, yaw).translate(x, y, z);
    &e ^ &bx(x - a - b - 1.0, x + a + b + 1.0, y - a - b - 1.0, y + a + b + 1.0, z - 0.1, z + h + 1.0)
}

/// Hide-wrapped bundle lying on a floor at z: ellipsoid with raised cord bindings at the given
/// fractions of its length.
pub fn bundle(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, b: f64, c: f64, yaw: f64, bands: &[f64]) -> Manifold {
    let s = sphere(1.0, cfg.seg(32));
    let e = s.scale(a, b, c).translate(0.0, 0.0, c * 0.75);
    let bw = cfg.pick(0.9, 1.1);
    let mut parts = vec![e];
    // cord bindings, 0.45 mm proud
    for f in bands.iter().copied() {
        let u = f * a;
        let k = (1.0 - (u / a).powi(2)).max(0.0).sqrt();
        parts.push(
            cyl_x(0.0, c * 0.75, k * b.min(c) + 0.45, u - bw / 2.0, u + bw / 2.0, cfg.seg(32))
                .scale(1.0, b / b.min(c), c / b.min(c))
                .translate(0.0, 0.0, c * 0.75 * (1.0 - c / b.min(c))),
        );
    }
    let m = &union(&parts) ^ &bx(-a - 2.0, a + 2.0, -b - 2.0, b + 2.0, 0.0, 2.0 * c + 2.0);
    m.rotate(0.0, 0.0, yaw).translate(x, y, z - 0.2)
}
