//! Giant Poisonous Snake, Medium, 25 mm base: a rattlesnake piled up in two coils on desert sand, its neck drawn back
//! in an S and its jaws wide open to strike, the rattle raised beside it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::limbs::limb;
use crate::kits::monster::vrock::scaled;
use crate::kits::snake;
use crate::kits::spine::{Place, Spine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const CX: f64 = 1.0;
const CY: f64 = 1.3;
const HEAD: f64 = 1.27; // the head, enlarged from `kits::snake::head`

/// The center line: tail up on the left, one turn on the ground, a second piled on it, then the neck drawn back in an S.
fn coils(hh: f64) -> Spine {
    let mut path = vec![
        (v(8.9, -4.8, 7.4), v(1.0, 0.0, 0.0)),
        (v(9.3, -4.2, 5.6), v(1.0, 0.0, 0.0)),
        (v(9.0, -3.0, 3.6), v(0.9, 0.0, 0.4)),
        (v(8.2, -0.9, 2.1), v(0.4, 0.0, 1.0)),
    ];
    for a in arange(18.0, 800.0, 24.0) {
        let q = ss(300.0, 400.0, a); // climbs onto the first turn
        let r = 6.7 - 2.7 * q - 0.5 * ss(620.0, 790.0, a);
        let z = 1.6 + 2.55 * q + 0.9 * ss(690.0, 800.0, a);
        let (s, c) = a.to_radians().sin_cos();
        path.push((v(CX + r * c, CY + r * s, z), v(0.35 * c, 0.35 * s, 1.0)));
    }
    path.extend([
        (v(CX - 1.6, CY + 2.9, 7.4), v(0.0, 0.9, 0.4)),
        (v(CX - 1.5, CY + 2.5, 9.6), v(0.0, 1.0, 0.0)),
        (v(CX + 0.2, CY + 2.9, 12.0), v(0.0, 1.0, 0.1)),
        (v(CX + 0.3, CY + 1.9, 14.3), v(0.0, 0.8, 0.7)),
        (v(CX - 0.5, CY - 0.4, 15.4), v(0.0, 0.2, 1.0)),
        (v(CX - 1.0, CY - 2.4, 15.4), UP),
    ]);
    Spine::new(&path.iter().map(|&(p, u)| (p + UP * hh, u)).collect::<Vec<_>>(), 16, 0.1)
}

/// Trunk and scales in one step.
fn body(cfg: &Cfg, f: &mut Field, sp: &Spine) {
    let l = sp.len;
    // slim tail, heavy body, slender neck that widens into the head
    let radius = |s: f64| 0.62 + 1.06 * ss(0.0, 24.0, s) - 0.62 * ss(l - 24.0, l - 5.0, s) + 0.12 * ss(l - 3.0, l, s);
    let (ps, na) = (cfg.pick(1.02, 1.3), cfg.pick(13.0, 10.0));
    let relief = |s: f64, phi: f64, r: f64| {
        // dorsal scales: keeled diamonds on an offset lattice, their free edges towards the tail
        let (u, w) = (s / ps, phi / (2.0 * PI) * na);
        let (mut best, mut second) = (9.0, 9.0);
        let (mut lip, mut keel, mut cr, mut cc) = (0.0, 0.0, 0.0, 0.0);
        for dr in [-1.0, 0.0, 1.0, 2.0] {
            let row = u.floor() + dr;
            let off = 0.5 * modulo(row, 2.0);
            let col = (w - off).round_ties_even();
            for dc in [-1.0, 0.0, 1.0] {
                let (du, dv) = (u - row - 0.5, w - (col + dc + off));
                let e = du.abs() * 0.96 + dv.abs();
                if e < best {
                    second = best;
                    (best, lip, keel, cr, cc) = (e, -du, dv.abs(), row, col + dc + off);
                } else {
                    second = f64::min(second, e);
                }
            }
        }
        let gap = ((second - best) / 0.4).clamp(0.0, 1.0);
        let amp = 0.115 * (r / 1.3).clamp(0.55, 1.0);
        let rib = 0.055 * (1.0 - keel / 0.17).clamp(0.0, 1.0) * gap;
        let dorsal = amp * (0.5 - gap.powf(0.6)) - 0.08 * (r / 1.5).clamp(0.4, 1.0) * lip - rib;
        // raised diamond blotches down the back, scale by scale (so they follow the scale edges)
        let (sc, pc) = ((cr + 0.5) * ps, cc / na * 2.0 * PI);
        let blotch = (modulo(sc / (ps * 6.0), 1.0) - 0.5).abs() * 2.0 + (modulo(pc + PI, 2.0 * PI) - PI).abs() / 1.25;
        let dorsal = dorsal - if blotch < 0.95 { 0.1 * gap.sqrt() } else { 0.0 };
        let ph = modulo(s / cfg.pick(0.85, 1.1), 1.0); // belly scutes
        let scute = 0.13 * (ph - 0.5) + 0.04 + if ph < 0.12 { 0.13 * (0.12 - ph) / 0.12 } else { 0.0 };
        let wb = ss(2.05, 2.25, phi.abs());
        (dorsal * (1.0 - wb) + scute * wb) * ss(0.6, 2.0, s) * (1.0 - ss(l - 1.4, l - 0.3, s))
    };
    sp.lay(f, 2.6 + 8.0 * f.h, |q: Place| {
        let phi = q.side.atan2(q.up);
        let r = radius(q.s);
        // section: a little wider than tall, with a low ridge along the back
        let d = (q.side / 1.05).hypot(q.up / 0.97) - r - 0.07 * (-(phi / 0.3).powi(2)).exp();
        let d = if d.abs() < 0.6 { d + relief(q.s, phi, r) } else { d };
        d.max(q.past) * 0.92
    });
}
fn ss(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn snake_head(cfg: &Cfg, f: &mut Field, sp: &Spine, gape: f64, seed: u64) {
    let end = sp.p[sp.p.len() - 1];
    let fwd = v(-0.16, -1.0, -0.16).unit();
    let up = (UP - fwd * fwd[2]).unit();
    let side = up.cross(fwd);
    let c = end + fwd * 1.15;
    let fine = Arc::new(Noise3::new(0.5, seed + 2));
    let snake::Head { body, detail, ru, rl, .. } = snake::head(cfg, v(0.0, 0.0, 0.0), fwd, up, side, gape);
    let uq = |q: V3| c + ru * q * HEAD;
    let lw = |q: V3| c + rl * q * HEAD;
    let (uu, lu, lf) = (ru.0[1], rl.0[1], rl.0[2]);
    let mut skin = vec![add(Sphere(end + fwd * 0.2, 1.15), 0.35)];
    for (i, o) in scaled(body, c, HEAD).into_iter().enumerate() {
        let k = if i == 0 { (o.k / HEAD).max(0.45) } else { o.k };
        let prim = if o.cut { o.prim } else { Box::new(Displace(o.prim, grain([(0.04, &fine)]), 0.05)) };
        skin.push(Op { prim, k, ..o });
    }
    f.apply_ops(&skin);
    f.apply_ops(&scaled(detail, c, HEAD));
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // brow horns, heavy cheeks
        ops.push(add(
            limb(&[uq(v(sx * 0.75, 0.62, 0.7)), uq(v(sx * 0.98, 0.82, 1.3)), uq(v(sx * 0.92, 0.72, 1.95))], &[0.2, 0.3, 0.2], 5),
            0.08,
        ));
        ops.push(add(Ellipsoid(uq(v(sx * 1.18, -0.02, 0.0)), v(0.62, 0.62, 1.05), ru), 0.35));
    }
    for (j, b) in linspace(-1.2, 2.4, 9).enumerate() {
        // crown and temple scales
        let n = if j < 5 { 7 } else { 3 };
        for a in linspace(-1.0, 1.0, n)
            .map(|t| t * (if j < 5 { 1.25 } else { 0.42 }) + (if j % 2 == 1 { 0.12 } else { 0.0 }))
            .collect::<Vec<_>>()
        {
            if let Some(q) = f.surface_point(uq(v(a * 0.6, 0.0, b)), (uu + side * a * 0.55).unit(), 2.5) {
                ops.push(add(Ellipsoid(q - uu * 0.05, v(0.21, 0.15, 0.27) * cfg.pick(1.0, 1.4), ru), 0.05));
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // lip scales
        for zz in linspace(0.2, 3.0, 7) {
            if let Some(q) = f.surface_point(uq(v(0.0, -0.12, zz)), side * sx, 2.5) {
                ops.push(add(Ellipsoid(q - side * sx * 0.06, v(0.13, 0.2, 0.23), ru), 0.05));
            }
        }
    }
    let rt = cfg.pick(0.3, 0.54); // tongue

    let (a, m) = (lw(v(0.0, -0.05, 1.6)), lw(v(0.0, 0.3, 4.0)));
    ops.push(add(limb(&[a, (a + m) / 2.0 + lu * 0.18, m], &[rt * 1.25, rt * 1.1, rt], 5), 0.08));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[m, m + lf * 0.7 + side * sx * 0.2 + lu * 0.2, m + lf * 1.35 + side * sx * 0.62 + lu * 0.65],
                &[rt, rt, rt * 0.9],
                3,
            ),
            0.05,
        ));
    }
    f.apply_ops(&ops);
}

/// Rattle: seven interlocking rings, each with a waist and a flattened, lobed section, shrinking to a button.
fn rattle_up(cfg: &Cfg, f: &mut Field, sp: &Spine) {
    let (ax, up) = (-sp.t[0], sp.u[0]);
    let side = up.cross(ax);
    let rr = M3([side, up, ax]);
    let mut ops = Vec::new();
    let mut p = sp.p[0] - ax * 0.35;
    for i in 0..7 {
        let w = 1.12 * (1.0 - 0.075 * i as f64);
        ops.push(add(Ellipsoid(p + ax * 0.42, v(w * 0.98, w * 0.66, 0.44), rr), if i > 0 { 0.1 } else { 0.25 }));
        ops.push(add(Cone(p, p + ax * 0.9, w * 0.56, w * 0.56), 0.05));
        if !cfg.fdm {
            for sg in [-1.0, 1.0] {
                ops.push(sub(Ellipsoid(p + ax * 0.42 + up * sg * w * 0.7, v(0.1, 0.13, 0.5), rr), 0.06));
            }
        }
        p = p + ax * 0.74;
    }
    ops.push(add(Ellipsoid(p + ax * 0.2, v(0.5, 0.42, 0.42), rr), 0.12));
    f.apply_ops(&ops);
}

fn desert(hh: f64, r_top: f64, seed: u64) -> impl Prim {
    let (nz, fine) = (Noise3::new(3.0, seed + 5), Arc::new(Noise3::new(0.5, seed + 6)));
    let fn_ = move |p: V3| {
        let n = nz.at(v(p[0], p[1], p[2] * 0.0));
        let ph = 3.0 * (0.8 * p[0] + 0.6 * p[1] + 1.5 * n);
        let h = 0.5 + 0.2 * n + 0.09 * (ph + 0.4 * ph.sin()).sin() + 0.02 * fine.at(v(p[0], p[1], p[2] * 0.0));
        // the sand is pushed up round the coils
        let rr = ((p[0] - CX).powi(2) + (p[1] - CY).powi(2)).sqrt();
        let h = h + 0.35 * (-((rr - 8.5) / 0.7).powi(2)).exp();
        (p[2] - hh - h * ((r_top - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.1).clamp(0.0, 1.0).powf(0.6)) * 0.75
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.5), v(r_top, r_top, hh + 1.6))
}

/// Prickly pear: flat pads budding off one another, spine tufts in rows, fruit along the top edge.
fn cactus(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Op>, c: V3) {
    let pads = vec![
        (v(0.0, 0.0, 1.5), 0.0, 0.0, 1.55, 1.9),
        (v(-1.15, 0.15, 3.9), 34.0, 10.0, 1.15, 1.45),
        (v(1.0, -0.15, 4.2), -24.0, -8.0, 1.25, 1.55),
        (v(1.35, -0.4, 6.5), 10.0, -12.0, 0.85, 1.1),
    ];
    let th = cfg.pick(0.5, 0.66);
    for (i, (q, roll, pit, w, h)) in pads.iter().copied().enumerate() {
        let mm = rot(0.0, 0.0, 38.0) * rot(pit, roll * -1.0, 0.0);
        let o = c + rot(0.0, 0.0, 38.0) * q;
        ops.push(add(Ellipsoid(o, v(w, th, h), mm), 0.18));
        for x in arange(-0.8, 0.9, cfg.pick(0.4, 0.8)).collect::<Vec<_>>() {
            for (k, z) in arange(-0.75, 0.9, cfg.pick(0.35, 0.75)).collect::<Vec<_>>().into_iter().enumerate() {
                let xx = x + (if k % 2 == 1 { 0.2 } else { 0.0 });
                let g = 1.0 - xx * xx - z * z;
                if g < 0.12 {
                    continue;
                }
                for sg in [-1.0, 1.0] {
                    det.push(add(Sphere(o + mm * v(xx * w, sg * (th * g.sqrt() + 0.02), z * h), cfg.pick(0.14, 0.42)), 0.04));
                }
            }
        }
        if i > 0 {
            for x in [-0.5_f64, 0.05, 0.55] {
                let z = (1.0 - x * x).sqrt();
                let b = o + mm * v(x * w, 0.0, z * h);
                det.push(add(Ellipsoid(b + mm * v(x * 0.3, 0.0, 0.18), v(0.32, 0.32, 0.44) * cfg.pick(1.0, 1.35), mm), 0.06));
            }
        }
    }
}

/// A traveller's boot, lying on its side, with a turned-down cuff, a strap and a heel.
fn boot(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, yaw: f64) {
    let mm = rot(0.0, 0.0, yaw) * rot(0.0, 72.0, 0.0);
    let ww = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    ops.push(add(limb(&[ww(0.0, 0.0, 3.6), ww(0.0, 0.05, 1.9), ww(0.0, 0.0, 0.5)], &[1.0, 0.86, 0.84], 5), 0.0));
    ops.push(add(Ellipsoid(ww(0.0, -1.0, 0.05), v(0.8, 1.35, 0.62), mm), 0.35));
    ops.push(add(Ellipsoid(ww(0.0, -1.85, -0.05), v(0.78, 0.8, 0.5), mm), 0.2));
    ops.push(add(Cuboid(ww(0.0, -1.0, -0.6), v(0.8, 1.75, 0.2), 0.18, mm), 0.04)); // sole
    ops.push(add(Cuboid(ww(0.0, 0.45, -0.85), v(0.68, 0.45, 0.36), 0.12, mm), 0.04)); // heel
    ops.push(add(Ring(ww(0.0, 0.0, 3.5), mm.0[2].unit(), 0.92, 0.32), 0.08)); // cuff
    ops.push(sub(Cone(ww(0.0, 0.0, 3.0), ww(0.0, 0.0, 5.0), 0.55, 0.62), 0.05));
    ops.push(add(Ring(ww(0.0, 0.0, 1.2), (mm * v(0.0, 0.35, 1.0).unit()).unit(), 0.84, cfg.pick(0.18, 0.4)), 0.04)); // strap
    ops.push(add(Cuboid(ww(0.85, -0.1, 1.2), v(0.2, 0.32, 0.32), 0.08, mm), 0.03)); // buckle
    for z in [2.0, 2.5] {
        // creases
        ops.push(sub(Ring(ww(0.0, 0.0, z), (mm * v(0.15, 0.3, 1.0).unit()).unit(), 1.0, 0.13), 0.1));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 47;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 19.5), cfg.vox(0.094));
    let sp = coils(hh);
    body(cfg, &mut f, &sp);
    rattle_up(cfg, &mut f, &sp);
    snake_head(cfg, &mut f, &sp, 78.0, seed);
    let _rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.push(add(desert(hh, r_top, seed), 0.06));
    let (rough, fine) = (Arc::new(Noise3::new(1.5, seed + 1)), Arc::new(Noise3::new(0.45, seed + 2)));
    let strata = move |p: V3| 0.22 * rough.at(p) + 0.1 * (5.5 * p[2] + 1.5 * rough.at(p)).sin() + 0.04 * fine.at(p);
    for (x, y, e, a) in [
        (-7.8, 4.2, v(1.6, 1.3, 1.5), v(12.0, -8.0, 60.0)),
        (-6.0, 7.2, v(1.4, 1.0, 0.9), v(-8.0, 10.0, 45.0)),
        (7.0, 7.3, v(1.2, 0.8, 0.9), v(6.0, 14.0, -45.0)),
    ] {
        ops.push(add(Displace(Cuboid(v(x, y, hh + 0.7), e, 0.3, rot(a[0], a[1], a[2])), strata.clone(), 0.4), 0.08));
    }
    cactus(cfg, &mut ops, &mut det, v(-7.9, -3.4, hh + 0.1));
    boot(cfg, &mut ops, v(1.8, -8.9, hh + 1.25), 78.0);
    for (x, y, q) in [(-4.6, -8.3, 0.7), (-3.4, -9.3, 0.45), (7.0, -7.0, 0.6), (-9.8, 0.6, 0.5)] {
        ops.push(add(Ellipsoid(v(x, y, hh + 0.55), v(q * 1.25, q, q * 0.8), rot(0.0, 0.0, x * 25.0)), 0.06));
    }
    ops.extend(det);
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.04, 0.07)); // grow thin edges over the minimum feature
    f.floor(hh - 0.5);
    f.map(|p, d| if p[2] < hh + 1.0 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let top = out.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    figure(out, &[("fig_top", top)])
}
