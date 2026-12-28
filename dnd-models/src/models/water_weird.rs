//! Water Weird, Large, 50 mm base: a serpent of living water rearing out of a sacred stone fountain, its
//! body a twisting column of rippling water that rises from the brimming basin, its head a blunt, eyeless
//! serpent's head of water with a gaping maw, spray fins streaming off its back, a second coil arching out
//! of the water, droplets and splashes flying from it.
use crate::bases::{Style, base_dims, on_base};
use crate::geom::{M3, V3, linspace, v};
use crate::kits::common::largest;
use crate::kits::fiend::cubic;
use crate::kits::parts;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// `parts.bezier_tube_ops`, blended into what it grows from with k but with nearly hard joints along
/// its length: a smooth union bulges where consecutive segments overlap, which beads a thin tube.
fn bezier_tube_ops(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64) -> Vec<Op> {
    let mut ops = parts::bezier_tube_ops(p0, p1, p2, r0, r1, n, k);
    for op in ops.iter_mut().skip(1) {
        op.k = op.k.min(0.03);
    }
    ops
}

/// `_path`: n points along a cubic Bezier curve.
fn path(c: &[V3], n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| cubic(c, t)).collect()
}

/// `_rz`: rotation about Z by `deg` degrees.
fn rz(deg: f64) -> M3 {
    let (s, c) = deg.to_radians().sin_cos();
    M3([v(c, s, 0.0), v(-s, c, 0.0), v(0.0, 0.0, 1.0)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1058;
    let (_, h, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.15);
    let z = |dz: f64| h + dz;
    let zaxis = v(0.0, 0.0, 1.0);
    let mut rng = Rng::new(SEED);
    let rf = |r: f64| cfg.r_feature(r);
    let pick = |a: f64, b: f64| cfg.pick(a, b);
    let w = z(4.2); // water surface in the basin
    let br = 15.0; // basin inner radius
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(46.0)), vox);

    // the basin: an octagonal stone rim, water level with it, a spill over one side
    f.add(Cone(v(0.0, 0.0, z(-2.0)), v(0.0, 0.0, z(-1.0)), br * 1.04, br * 1.04), 0.0); // the water body
    f.map(|p, d| d.max(p[2] - (w - 0.3))); // flat water surface
    for j in 0..8 {
        let a0 = 2.0 * PI * j as f64 / 8.0;
        let a1 = 2.0 * PI * (j + 1) as f64 / 8.0;
        let p0 = [br * 1.06 * a0.cos(), br * 1.06 * a0.sin()];
        let p1 = [br * 1.06 * a1.cos(), br * 1.06 * a1.sin()];
        let mid = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0];
        let c = v(mid[0], mid[1], z(2.3));
        let tg = v(p1[0] - p0[0], p1[1] - p0[1], 0.0).unit();
        let out = v(mid[0], mid[1], 0.0).unit();
        let rr = M3([tg, out, zaxis]);
        let len = (p1[0] - p0[0]).hypot(p1[1] - p0[1]) / 2.0 + 0.9;
        f.add(Cuboid(c, v(len, 1.5, 2.6), 0.3, rr), 0.2);
        f.sub(Cuboid(c + out * 1.5 + v(0.0, 0.0, -0.2), v(len - 2.0, 0.3, 1.4), 0.2, rr), 0.05); // carved panel
        let pc = c + out * 1.25 + v(0.0, 0.0, -0.2);
        let pts: Vec<V3> = linspace(0.6, 3.6 * PI / 1.4, 14)
            .map(|t| pc + tg * (0.3 * t * t.cos()) + v(0.0, 0.0, 0.3 * t * t.sin()))
            .collect();
        for q in pts.windows(2) {
            f.add(Cone(q[0], q[1], 0.32, 0.32), 0.06); // a carved wave scroll in the panel
        }
        for sg in [-1.0, 1.0] {
            // breaking-wave lines running out from it
            f.add(Cone(pc + tg * (sg * 1.6) + v(0.0, 0.0, -0.5), pc + tg * (sg * (len - 2.4)) + v(0.0, 0.0, 0.2), 0.28, 0.28), 0.06);
        }
        for _ in 0..2 {
            // wear: chips knocked out of the top edge
            let q = c + tg * rng.uniform(-len + 0.5, len - 0.5) + out * rng.uniform(-1.2, 1.2) + v(0.0, 0.0, 2.6);
            f.sub(Sphere(q, rng.uniform(0.5, 0.8)), 0.15);
        }
    }

    // ---- the rearing body
    let spine_c = [v(0.0, 2.0, w - 1.5), v(1.5, 3.0, z(20.0)), v(-6.0, 0.0, z(26.0)), v(-1.0, -9.0, z(34.0))];
    let spine = path(&spine_c, 44);
    let n = spine.len();
    let rr = |u: f64| 3.3 - 1.6 * u + 0.45 * (u * 9.0 + 0.6).sin() + 0.2 * (u * 23.0).sin(); // varied thickness
    for i in 0..n - 1 {
        f.add(Cone(spine[i], spine[i + 1], rr(i as f64 / (n - 1) as f64), rr((i + 1) as f64 / (n - 1) as f64)), 0.5);
    }
    // spiralling current lines: two helical ridges winding up the column, each with a groove beside it
    let cr = pick(0.38, 0.5);
    for ph in [0.0, PI] {
        let mut prev: Option<V3> = None;
        for u in linspace(0.03, 0.9, 150) {
            let c0 = cubic(&spine_c, u);
            let c1 = cubic(&spine_c, (u + 0.01).min(1.0));
            let tg = (c1 - c0).unit();
            let e1 = tg.cross(v(0.3, 0.2, 1.0)).unit();
            let e2 = tg.cross(e1);
            let a = ph + u * 4.2 * 2.0 * PI;
            let dv = e1 * a.cos() + e2 * a.sin();
            let q = c0 + dv * rr(u) * 0.9;
            if let Some(p) = prev {
                // a broad, smooth current swirling up the column
                f.add(Cone(p, q, cr * 1.35, cr * 1.35), if u < 0.04 { 0.35 } else { 0.04 });
            }
            prev = Some(q);
        }
    }
    for i in (8..n - 6).step_by(5) {
        // wave crests: curling lips rolling up the body
        let u = i as f64 / (n - 1) as f64;
        let tg = (spine[i + 1] - spine[i - 1]).unit();
        let e1 = tg.cross(v(0.3, 0.2, 1.0)).unit();
        let a = rng.uniform(0.0, 2.0 * PI);
        let dv = e1 * a.cos() + tg.cross(e1) * a.sin();
        let q0 = spine[i] + dv * rr(u) * 0.9;
        f.apply_ops(&bezier_tube_ops(q0, q0 + dv * 1.3 + tg * 0.6, q0 + dv * 1.2 + tg * 1.6, 0.6, 0.4, 6, 0.25));
    }
    // spray fins: curling wave crests down the back, each breaking forward over itself
    for i in (6..n - 5).step_by(3) {
        let tg = (spine[i + 1] - spine[i - 1]).unit();
        let side = tg.cross(v(0.0, -1.0, 0.3)).unit();
        let mut up = side.cross(tg).unit();
        if up[1] < 0.0 {
            up = -up;
        }
        let u = i as f64 / (n - 1) as f64;
        let r = rr(u);
        let base_ = spine[i] + up * r * 0.8;
        // detail: fins of uneven height, so the row reads as breaking waves, not as identical teeth
        let hgt = (2.4 + 1.4 * (PI * u).sin()) * (0.7 + 0.6 * (i as f64 * 1.3).sin().abs());
        let c1 = base_ + up * hgt * 0.6 - tg * 0.8;
        let c2 = base_ + up * hgt - tg * 0.3;
        let c3 = c2 + tg * 1.0 - up * 0.5; // the lip curling over
        f.add(Ellipsoid(base_ + up * hgt * 0.4 - tg * 0.4, v(pick(0.5, 0.9), 1.9, hgt * 0.55), M3([side, tg, up])), 0.5);
        f.apply_ops(&bezier_tube_ops(base_ - tg * 1.2, c1, c2, 0.6, 0.55, 6, 0.3));
        let d = (c3 - c2).unit();
        f.add(Ellipsoid((c2 + c3) / 2.0, v(pick(0.5, 0.7), 0.9, pick(0.45, 0.65)), M3([side, d, side.cross(d)])), 0.2);
    }

    // ---- the head: blunt serpent head, gaping maw, eye dimples, spray crest
    let hc = spine[n - 1];
    let hd = (spine[n - 1] - spine[n - 4]).unit();
    let fwd = (hd + v(0.0, -0.6, -0.4)).unit();
    let mut up = fwd.cross(zaxis).cross(fwd).unit();
    if up[2] < 0.0 {
        up = -up;
    }
    let side = fwd.cross(up).unit();
    let fh = M3([side, fwd, up]);
    // a point in the head's own frame (Fh @ q), and the same point in the world
    let loc = |q: [f64; 3]| side * q[0] + fwd * q[1] + up * q[2];
    let pp = |q: [f64; 3]| hc + loc(q);
    // detail: a larger head, so it reads as a serpent's head rather than a bill
    f.add(Ellipsoid(pp([0.0, 1.0, 0.2]), v(2.8, 3.8, 2.3), fh), 0.8);
    f.add(Ellipsoid(pp([0.0, 2.8, -1.6]), v(1.9, 2.4, 0.8), fh), 0.6); // lower jaw
    f.sub(Ellipsoid(pp([0.0, 3.6, -0.75]), v(1.7, 2.4, 0.55), fh), 0.3); // gaping maw
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp([sx * 1.6, 1.8, 1.1]), 0.55), 0.2);
        for j in 0..3 {
            let jf = j as f64;
            let q = pp([sx * (0.9 + 0.4 * jf), 3.2 - 0.7 * jf, -0.3]);
            f.add(Cone(q, q + loc([0.0, 0.2, -0.7]), 0.36, rf(0.3)), 0.05); // water fangs
        }
    }
    for j in 0..4 {
        // spray crest, curling back
        let jf = j as f64;
        let q = pp([0.0, 0.4 - 1.0 * jf, 1.8 - 0.1 * jf]);
        let s = 1.0 - 0.15 * jf;
        let tip = q + loc([0.0, -1.6, 1.6]) * s;
        f.apply_ops(&bezier_tube_ops(q, q + loc([0.0, -0.3, 1.2]) * s, tip, 0.6, pick(rf(0.34), 0.55), 5, 0.2));
    }
    // a curtain of water pouring off the jaw
    f.add(Ellipsoid(pp([0.0, 1.6, -2.3]) + v(0.0, 0.0, -1.2), v(1.6, 0.55, 1.6), fh), 0.6);
    for sx in [-1.0, 1.0] {
        // two strands falling from its edges
        let q0 = pp([sx * 1.2, 1.8, -2.4]);
        let l = 4.5 + rng.uniform(0.0, 1.0);
        f.apply_ops(&bezier_tube_ops(
            q0,
            q0 + v(0.0, 0.3, -l * 0.5),
            q0 + v(sx * 0.3, 0.5, -l),
            pick(0.55, 0.72),
            pick(0.4, 0.58),
            7,
            0.3,
        ));
    }
    for sx in [-1.0, 1.0] {
        // water sluicing back along the head
        f.add(Ellipsoid(pp([sx * 1.6, 0.2, 0.9]), v(0.45, 2.2, 0.5), fh), 0.4);
    }

    // ---- a second coil arching out of the pool and diving back in
    let rises = [[0.0, 2.0], [7.0, 8.0], [-6.0, 9.0]];
    let coil_c = [v(rises[1][0], rises[1][1], w - 1.5), v(10.0, 6.0, z(13.0)), v(-1.0, 13.0, z(14.0)), v(rises[2][0], rises[2][1], w - 1.5)];
    let coil = path(&coil_c, 30);
    let m = coil.len();
    for i in 0..m - 1 {
        let u = i as f64 / (m - 1) as f64;
        let r = 1.6 + 0.7 * (PI * u).sin();
        f.add(Cone(coil[i], coil[i + 1], r, r), 0.4);
    }
    let mut prev: Option<V3> = None;
    for i in 1..m - 1 {
        // a current line spiralling along the coil
        let u = i as f64 / (m - 1) as f64;
        let tg = (coil[i + 1] - coil[i - 1]).unit();
        let e1 = tg.cross(v(0.3, 0.2, 1.0)).unit();
        let a = u * 3.0 * 2.0 * PI;
        let q = coil[i] + (e1 * a.cos() + tg.cross(e1) * a.sin()) * ((1.6 + 0.7 * (PI * u).sin()) * 0.98);
        if let Some(p) = prev {
            f.add(Cone(p, q, cr, cr), 0.04);
        }
        prev = Some(q);
    }

    // ---- water texture
    let n1 = Noise3::new(1.8, SEED);
    f.map(|p, d| {
        if d.abs() < 0.7 && p[2] > w - 0.8 {
            let inside = p[0].hypot(p[1]) < br - 0.4;
            d + if inside { 0.12 * n1.at(v(p[0], p[1], p[2] * 0.5)) } else { 0.0 }
        } else {
            d
        }
    });

    // ---- splashes round where the body breaks the surface, ripple rings, flying droplets
    for (ci, c) in rises.iter().enumerate() {
        let r0 = if ci == 0 { 3.4 } else { 2.6 };
        f.add(Ring(v(c[0], c[1], w - 0.2), zaxis, r0 + 2.3, pick(0.4, 0.55)), 0.2); // outer ripple
        for k in 0..4 {
            // the crown's wall: a flaring sheet of water climbing round the body
            let kf = k as f64;
            f.add(Ring(v(c[0], c[1], w - 0.1 + 0.42 * kf), zaxis, r0 + 0.28 * kf, pick(0.45, 0.58)), 0.15);
        }
        let nsp = if ci == 0 { 12 } else { 9 };
        for j in 0..nsp {
            // its points, each flinging off a droplet
            let a = 2.0 * PI * j as f64 / nsp as f64 + rng.uniform(-0.1, 0.1);
            let dv = v(a.cos(), a.sin(), 0.0);
            let p0 = v(c[0], c[1], w + 1.3) + dv * (r0 + 0.85);
            let tip = p0 + dv * 0.7 + v(0.0, 0.0, rng.uniform(1.0, 1.7));
            f.add(Cone(p0, tip, pick(0.5, 0.65), pick(rf(0.34), 0.55)), 0.15);
            f.add(Sphere(tip + dv * 0.25 + v(0.0, 0.0, 0.35), pick(0.42, 0.6)), 0.12);
        }
    }
    // an overflow sheet spilling over the rim, down the basin's outer wall, into a puddle on the floor
    let sa = 250f64.to_radians();
    let so = v(sa.cos(), sa.sin(), 0.0);
    let st = v(0.0, 0.0, 1.0).cross(so);
    let fs = M3([st, so, zaxis]);
    let t_s = pick(0.4, 0.55);
    let sheet: Vec<V3> = [(br - 1.0, w - 0.2), (br + 0.6, w + 0.35), (br + 1.9, w + 0.05), (br + 2.25, w - 1.6), (br + 2.2, z(1.6)), (br + 3.0, z(0.25))]
        .iter()
        .map(|&(x, zz)| so * x + v(0.0, 0.0, zz))
        .collect();
    for i in 0..5 {
        let (q0, q1) = (sheet[i], sheet[i + 1]);
        let dz = (q1 - q0).unit();
        let nrm = dz.cross(st).unit();
        let wd = 2.6 - 0.25 * i as f64;
        f.add(Cuboid((q0 + q1) / 2.0, v(wd, t_s, (q1 - q0).len() * 0.5 + 0.25), t_s * 0.95, M3([st, nrm, dz])), 0.2);
        for sg in [-1.0, 1.0] {
            // rolled edges of the sheet
            f.add(Cone(q0 + st * (sg * wd), q1 + st * (sg * (wd - 0.25)), 0.45, 0.45), 0.15);
        }
    }
    for x in [-1.2, 0.0, 1.2] {
        // streaks running down the falling sheet
        f.add(Cone(sheet[2] + st * x + so * 0.35, sheet[4] + st * (x * 0.9) + so * 0.35, 0.28, 0.28), 0.1);
    }
    let mut pud = so * (br + 5.4) + v(0.0, 0.0, z(0.0));
    let rp = r_top - 4.2;
    let reach = pud[0].hypot(pud[1]);
    if reach > rp {
        pud[0] *= rp / reach;
        pud[1] *= rp / reach;
    }
    f.add(Ellipsoid(pud, v(4.0, 2.6, 0.45), fs), 0.5); // the puddle
    f.add(Ring(pud + v(0.0, 0.0, 0.2), zaxis, 1.6, 0.25), 0.1); // a ripple where the sheet lands
    // the fountain's broken spout: a stub of its column jutting from the water, snapped off
    let spc = [-6.5, -5.0];
    let at_spc = |zz: f64| v(spc[0], spc[1], zz);
    f.add(Cone(at_spc(w - 1.0), at_spc(w + 3.2), 1.6, 1.45), 0.3);
    f.add(Ring(at_spc(w + 1.2), zaxis, 1.55, 0.35), 0.08); // a moulded ring
    for j in 0..cfg.choose(4usize, 0usize) {
        // the jagged break (FDM: a clean snap)
        let a = 2.0 * PI * j as f64 / 4.0 + 0.4;
        let jf = j as f64;
        let c = v(spc[0] + 1.2 * a.cos(), spc[1] + 1.2 * a.sin(), w + 3.4 + 0.3 * jf);
        let rx = M3([v(1.0, 0.0, 0.0), v(0.0, 0.5f64.cos(), 0.5f64.sin()), v(0.0, -0.5f64.sin(), 0.5f64.cos())]);
        f.sub(Cuboid(c, v(1.2, 1.0, 0.8), 0.05, rz(a.to_degrees()) * rx), 0.05);
    }
    if !cfg.fdm {
        f.sub(Cone(at_spc(w + 1.5), at_spc(w + 4.0), 0.5, 0.5), 0.1); // its bore
    }
    f.add(Ellipsoid(v(spc[0] - 2.0, spc[1] + 1.8, w + 0.1), v(1.3, 0.8, 0.6), rz(30.0)), 0.2); // a fallen chunk in the water
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));

    let head_top = match f.surface_point(hc, zaxis, 8.0) {
        Some(tp) => tp[2] - h,
        None => hc[2] + 2.5 - h,
    };
    let fig = largest(f.to_solid()?);
    figure(on_base(cfg, DIAM, Style::Flagstone, SEED, &[fig])?, &[("head_top", head_top)])
}
