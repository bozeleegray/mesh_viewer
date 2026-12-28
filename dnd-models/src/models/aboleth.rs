//! Aboleth, Large, 50 mm base: an ancient, eel-bodied aberration heaving itself up out of a flooded ruin,
//! its blunt head reared high with a vertical row of three great eyes, four long tentacles lashing
//! forward and coiling on the stones, a ridged dorsal fin down its back and a finned tail curling through
//! the water behind it, slime streaming off it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::kits::{bones, fiend};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn path(c: &[V3], n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| fiend::cubic(c, t)).collect::<Vec<_>>()
}

fn tentacle(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, down: V3) {
    let n = pts.len() - 1;
    for i in 0..n {
        let (ra, rb) = (r0 + (r1 - r0) * i as f64 / n as f64, r0 + (r1 - r0) * (i as f64 + 1.0) / n as f64);
        f.add(Cone(pts[i], pts[i + 1], ra.max(cfg.r_feature(0.34)), rb.max(cfg.r_feature(0.34))), if i > 0 { 0.25 } else { 0.8 });
    }
    for i in (2..n - 1).step_by(2) {
        // sucker bumps on the underside
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let d = (down - tg * down.dot(tg)).unit();
        let r = r0 + (r1 - r0) * i as f64 / n as f64;
        if r > 0.45 {
            f.add(Sphere(pts[i] + d * r * 0.85, r * 0.38), 0.08);
        }
    }
}

/// Ray-finned fin: rays fanning from `base` along `dirs`, a membrane of even thickness between each
/// pair that stops short of the ray tips, so the edge is scalloped between them.
fn fin(cfg: &Cfg, f: &mut Field, base: V3, dirs: &[V3], lens: &[f64], nrm: V3, t: Option<f64>, ray_r: f64) {
    let t = t.map_or(cfg.pick(0.33, 0.52), |t| t);
    let nrm = nrm.unit();
    for (d, ll) in dirs.iter().copied().zip(lens.iter().copied()) {
        f.add(Cone(base, base + d * ll, cfg.r_feature(ray_r), cfg.r_feature(0.3)), 0.1);
    }
    for ((d0, l0), (d1, l1)) in
        dirs.iter().copied().zip(lens.iter().copied()).zip(dirs[1..].iter().copied().zip(lens[1..].iter().copied()))
    {
        let dm = (d0 + d1).unit();
        let lm = l0.min(l1) * 0.95;
        let gap = d0.dot(d1).clamp(-1.0, 1.0).acos();
        let x = nrm.cross(dm).unit();
        let mm = M3([x, nrm, dm]);
        for [a0, a1] in [[0.0, 0.5], [0.4, 0.78], [0.7, 0.97]] {
            // inner and outer panel, the outer one wider
            let w = (lm * a1 * (gap / 2.0).tan() * 1.05).max(0.5);
            f.add(Cuboid(base + dm * lm * (a0 + a1) / 2.0, v(w, t, lm * (a1 - a0) / 2.0 + 0.1), t * 0.95, mm), 0.08);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1135;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let at_z = move |z: f64| hhh + z;
    let mut rng = Rng::new(seed);
    // spine: reared head at the front, body arcing down into the pool, tail curling round behind
    let spine =
        path(&[v(0.0, -7.0, at_z(25.0)), v(0.0, -2.0, at_z(10.0)), v(2.0, 12.0, at_z(-1.0)), v(14.0, 12.0, at_z(1.5))], 40);
    let tail = path(&[spine[spine.len() - 1], v(19.0, 11.5, at_z(2.5)), v(20.0, 2.0, at_z(3.5)), v(16.0, -4.0, at_z(4.5))], 18);
    let body = [&spine[..], &tail[1..]].concat();
    let nb = body.len();
    let mut f = Field::new(v(-r_top, -r_top, hhh - 0.7), v(r_top, r_top, at_z(44.0)), h);
    let rad = |i: f64| {
        let u = i / (nb as f64 - 1.0);
        let neck = 1.0 - 0.16 * (-((i - 6.5) / 2.5).powi(2)).exp(); // a pinched neck behind the head
        (5.6 * (1.0 - u).powf(0.8) + 0.9 * u) * neck
    };
    for i in 0..nb - 1 {
        let (a, b) = (body[i], body[i + 1]);
        f.add(Cone(a, b, rad(i as f64), rad(i as f64 + 1.0)), 0.6);
    }
    let hc = body[0];
    let hd = (body[0] - body[3]).unit(); // head axis (up and forward)
    let fwd = v(0.0, -1.0, 0.25).unit();
    let up = if false { (hd.cross(fwd).cross(fwd) * -1.0).unit() } else { (hd - fwd * hd.dot(fwd)).unit() };
    let side = fwd.cross(up).unit();
    let fh = M3([side, -fwd, up]); // head frame: x side, -y forward... local -Y is forward
    let pp = |q: V3| hc + fh * q;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r, fh);
    f.add(ee(v(0.0, -1.2, 1.2), v(6.0, 5.8, 5.0)), 1.0); // blunt wide head
    f.add(ee(v(0.0, -3.9, 0.6), v(5.4, 2.3, 4.6)), 0.9); // flat, blunt fish-like front
    f.add(ee(v(0.0, -4.2, -1.4), v(4.9, 2.6, 3.0)), 1.0); // snout and drooping lip
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 4.2, -2.6, 2.9), v(1.6, 2.6, 1.1)), 0.8); // heavy brow ridge over each side
    }
    let tg6 = (body[7] - body[5]).unit();
    f.add(Ring(body[6] + tg6 * 0.3, tg6.unit(), rad(6.0) * 0.92, 0.75), 0.5); // gill collar: the head/neck fold
    // three great eyes stacked up the front of the head
    for (j, [z, r]) in [[3.6, 1.5], [0.6, 1.75], [-2.0, 1.35]].into_iter().enumerate() {
        let ec = pp(v(0.0, -5.5 + 0.2 * j as f64, z));
        f.sub(Sphere(ec, r * 1.15), 0.3);
        f.add(Sphere(ec + fh * v(0.0, 0.25, 0.0), r), 0.1);
        f.add(Ellipsoid(ec + fh * v(0.0, -0.2, r * 0.95), v(r * 1.4, 0.7, 0.45), fh), 0.3); // heavy lid
        f.sub(Sphere(ec + fh * v(0.0, -r * 0.92, 0.0), 0.35), 0.05); // pupil
    }
    // wide drooping mouth with tendrils, gill slits
    f.sub(ee(v(0.0, -5.8, -3.9), v(3.4, 1.4, 0.55)), 0.3);
    let nt = cfg.choose(9, 7);
    for j in 0..nt {
        // mouth tendrils: uneven lengths, curling
        let x = -3.0 + 6.0 * j as f64 / (nt as f64 - 1.0);
        let a = pp(v(x, -5.6 + 0.12 * x.abs(), -4.4));
        let ll = rng.uniform(1.6, 4.6);
        let sgn = if x >= 0.0 { 1 } else { -1 };
        let b1 = a + v(0.0, 0.0, -ll * 0.55) + fh * v(sgn as f64 * 0.3 * ll * 0.2, -0.2, 0.0);
        let b2 = a + v(0.0, 0.0, -ll) + fh * v(sgn as f64 * rng.uniform(0.3, 0.9), rng.uniform(-0.9, 0.4), 0.0);
        f.apply_ops(&bones::bezier_tube(a, b1, b2, cfg.pick(0.52, 0.65), cfg.pick(0.37, 0.55), 7, 0.12));
        let hk = b2 + fh * v(sgn as f64 * 0.55, -0.35, 0.55) * (ll / 3.0).min(1.0);
        f.add(Cone(b2, hk, cfg.pick(0.37, 0.55), cfg.pick(0.33, 0.52)), 0.06); // the curled tip
    }
    for sx in [-1.0, 1.0] {
        for j in 0..4 {
            let q = pp(v(sx * 4.4, 1.0 + 1.2 * j as f64, -0.5 - 0.2 * j as f64));
            f.sub(Ellipsoid(q, v(0.35, 0.35, 1.8), fh), cfg.pick(0.15, 0.35));
        }
    }
    // four tentacles from behind the head
    let root = |sx: f64, dz: f64| pp(v(sx * 4.6, 2.4, dz));
    for sx in [-1.0, 1.0] {
        // planted on the floor ahead, for support
        let a = root(sx, -2.6);
        let pts = path(&[a, a + v(sx * 6.0, -4.0, -4.0), v(sx * 11.0, -14.0, at_z(1.2)), v(sx * 6.5, -19.0, at_z(1.0))], 22);
        tentacle(cfg, &mut f, &pts, 1.7, 0.55, v(0.0, 0.0, -1.0));
        // raised and curling, each differently, the tips flattened into sucker paddles
        let a = root(sx, 1.8);
        let mut pts;
        if sx < 0.0 {
            pts = path(&[a, a + v(sx * 8.0, -1.0, 3.0), v(sx * 16.0, -11.0, at_z(26.0)), v(sx * 12.5, -15.5, at_z(20.0))], 22);
            pts.extend_from_slice(
                &path(
                    &[
                        pts[pts.len() - 1],
                        v(sx * 11.0, -17.5, at_z(17.0)),
                        v(sx * 13.5, -19.0, at_z(16.0)),
                        v(sx * 14.5, -17.0, at_z(18.5)),
                    ],
                    9,
                )[1..],
            );
        } else {
            pts = path(&[a, a + v(sx * 7.0, -2.0, 1.0), v(sx * 17.5, -10.0, at_z(19.0)), v(sx * 13.0, -17.0, at_z(13.0))], 22);
            pts.extend_from_slice(
                &path(
                    &[
                        pts[pts.len() - 1],
                        v(sx * 10.5, -19.5, at_z(10.5)),
                        v(sx * 8.0, -17.5, at_z(10.0)),
                        v(sx * 8.6, -15.5, at_z(12.0)),
                    ],
                    9,
                )[1..],
            );
        }
        tentacle(cfg, &mut f, &pts, 1.7, 0.45, v(0.0, 0.3, -1.0));
        let tg_e = (pts[pts.len() - 1] - pts[pts.len() - 3]).unit();
        let pd = tg_e.cross(v(sx * 1.0, 0.0, 0.0)).unit();
        let paddle_c = pts[pts.len() - 3] + tg_e * 0.2;
        let tpd = cfg.pick(0.45, 0.6);
        f.add(Cuboid(paddle_c, v(1.15, tpd, 1.7), tpd * 0.95, M3([pd.cross(tg_e).unit(), pd, tg_e])), 0.3); // flattened tip
        for j in 0..3 {
            // suckers on its face
            f.add(Sphere(paddle_c + tg_e * (j as f64 - 1.0) * 0.9 + pd * 0.45, cfg.r_feature(0.32)), 0.05);
        }
    }
    // skin: low noise with furrows
    let (n1, n2) = (Noise3::new(3.0, seed), Noise3::new(0.9, seed + 1));
    f.ripple(0.7, |p| 0.22 * n1.at(p) + 0.05 * n2.at(p).abs());
    // lateral line grooves down both flanks, belly plates (transverse folds) underneath
    for i in 8..nb - 4 {
        let tg = (body[(i + 1).min(nb - 1)] - body[i - 1]).unit();
        let nrm = tg.cross(v(0.0, 0.0, 1.0)).unit();
        let mut upn = nrm.cross(tg);
        if upn[2] < 0.0 {
            upn = -upn;
        }
        if i % 2 == 0 && i < nb - 6 {
            for sg in [-1.0, 1.0] {
                let q0 = body[i] + (nrm * sg * 0.95 + upn * 0.2) * rad(i as f64);
                let q1 = body[i + 2] + (nrm * sg * 0.95 + upn * 0.2) * rad(i as f64 + 2.0);
                f.sub(Cone(q0 + nrm * sg * 0.12, q1 + nrm * sg * 0.12, cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.2);
            }
        }
        if i % 2 == 0 && i < 17 {
            f.add(Ellipsoid(body[i] - upn * rad(i as f64) * 0.86, v(rad(i as f64) * 0.72, 0.55, 0.4), M3([nrm, upn, tg])), 0.3);
        }
    }
    // dorsal fin: spined rays down the back with a scalloped membrane between them
    let t_m = cfg.pick(0.33, 0.52);
    let mut rays = Vec::new();
    for i in (8..45).step_by(3) {
        let b = body[i];
        let tg = (body[i + 1] - body[i - 1]).unit();
        let nrm = tg.cross(v(0.0, 0.0, 1.0)).unit();
        let mut upn = nrm.cross(tg);
        if upn[2] < 0.0 {
            upn = -upn;
        }
        let hgt = 4.0 * (PI * (i as f64 - 6.0) / 40.0).sin() + 0.9;
        let d = (upn - tg * 0.45).unit();
        let r0 = b + upn * (rad(i as f64) - 0.4);
        rays.push((r0, d, hgt, nrm));
        f.add(Cone(r0, r0 + d * hgt, cfg.r_feature(0.42), cfg.r_feature(0.3)), 0.15);
    }
    for ((a0, d0, h0, _), (a1, d1, h1, _)) in rays.windows(2).map(|w| (w[0], w[1])) {
        let hm = h0.min(h1) * 0.92;
        let c = (a0 + a1) / 2.0 + (d0 + d1).unit() * hm * 0.5;
        let x = (a1 - a0).unit();
        let zz = (d0 + d1).unit();
        let zz = (zz - x * zz.dot(x)).unit();
        f.add(Cuboid(c, v((a1 - a0).len() * 0.5 + 0.15, t_m, hm * 0.5 + 0.3), t_m * 0.95, M3([x, zz.cross(x), zz])), 0.15);
    }
    // pectoral fins: rayed fans with scalloped edges
    let b = body[10];
    let tg = (body[11] - body[9]).unit();
    for sx in [-1.0, 1.0] {
        let sd = v(sx * 1.0, 0.0, 0.0);
        let bb = b + sd * rad(10.0) * 0.85 + v(0.0, 0.0, -1.0);
        let bk = (tg - sd * tg.dot(sd)).unit();
        let dirs = linspace(-5.0, 75.0, 6)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| (sd * a.cos() + bk * a.sin() + v(0.0, 0.0, -0.25)).unit())
            .collect::<Vec<_>>();
        fin(cfg, &mut f, bb, &dirs, &[5.4, 5.8, 5.6, 5.0, 4.4, 3.6], dirs[0].cross(dirs[dirs.len() - 1]), None, 0.38);
    }
    // forked, rayed tail fluke
    let (te, td) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 3]).unit());
    let sdd = td.cross(v(0.0, 0.0, 1.0)).unit();
    let mut upf = sdd.cross(td);
    if upf[2] < 0.0 {
        upf = -upf;
    }
    for (lobe, angs, lens) in
        [(1.0, vec![8.0, 22.0, 36.0, 48.0], vec![3.0, 4.2, 5.2, 5.6]), (-1.0, vec![8.0, 20.0, 32.0], vec![2.6, 3.4, 3.8])]
    {
        let dirs = angs
            .iter()
            .copied()
            .map(|a: f64| (td * a.to_radians().cos() + upf * lobe * a.to_radians().sin()).unit())
            .collect::<Vec<_>>();
        fin(cfg, &mut f, te - td * 0.6, &dirs, &lens, sdd, None, 0.38);
    }
    // slime drips under the jaw and the raised tentacles
    for _ in 0..10 {
        let o = pp(v(rng.uniform(-3.5, 3.5), rng.uniform(-5.0, 0.0), -2.0));
        if let Some(tp) = f.surface_point(o, v(0.0, 0.0, -1.0), 6.0) {
            let ln = rng.uniform(1.0, 2.6);
            f.add(Cone(tp + v(0.0, 0.0, 0.3), tp - v(0.0, 0.0, ln), 0.5, 0.4), 0.2);
            f.add(Sphere(tp - v(0.0, 0.0, ln), 0.55), 0.15);
        }
    }
    f.floor(hhh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 10.0);
    let head_top = tp.map_or(hc[2] + 5.0 - hhh, |tp| tp[2] - hhh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // drop specks left by the eye and gill cuts
    // flooded ruin: a pooled water surface with ripples, broken column drums, rubble, moss, slime trails
    let mut gops = Vec::new();
    let pc = [2.0, 3.0];
    let (r_pool, z_w) = (13.5, at_z(0.75));
    let pool =
        move |p: V3| (((p[0] - pc[0]).powi(2) + (p[1] - pc[1]).powi(2)).sqrt() - r_pool).max((p[2] - (z_w - 0.6)).abs() - 0.6);
    gops.push(add(Func(pool, v(pc[0] - r_pool, pc[1] - r_pool, at_z(-0.6)), v(pc[0] + r_pool, pc[1] + r_pool, z_w + 0.05)), 0.4));
    let rip_r = cfg.pick(0.28, 0.45);
    for r00 in [4.8, 7.2, 9.6, 12.0] {
        // ripples spreading from where the body breaks the surface
        gops.push(add(Ring(v(pc[0], pc[1], z_w - 0.05), UP, r00, rip_r), 0.15));
    }
    for c in [[6.5, -19.0], [-6.5, -19.0]] {
        // small rings where the planted tentacles dip in
        for r00 in [1.6, 2.6] {
            gops.push(add(Ring(v(c[0], c[1], at_z(0.1)), UP, r00, rip_r * 0.9), 0.1));
        }
    }
    let drums = [([-16.0, 6.0], 3.0, 3.2), ([-13.0, 13.0], 2.6, 1.6), ([10.0, -15.0], 2.8, 2.2)];
    for (c, r, hh) in drums.iter().copied() {
        let top = at_z(hh + 1.6);
        let drum =
            move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((at_z(-0.5) - p[2]).max(p[2] - top));
        gops.push(add(Func(drum, v(c[0] - r, c[1] - r, at_z(-0.5)), v(c[0] + r, c[1] + r, top)), 0.2));
        let a = rng.uniform(0.0, 2.0 * PI);
        // a broken-away top edge
        gops.push(sub(Ellipsoid(v(c[0] + r * a.cos(), c[1] + r * a.sin(), top + 0.3), v(r * 0.9, r * 0.9, 1.3), M3::ID), 0.3));
        for j in 0..10 {
            // flutes
            let a = 2.0 * PI * j as f64 / 10.0;
            gops.push(sub(
                Cone(
                    v(c[0] + r * a.cos(), c[1] + r * a.sin(), at_z(-0.5)),
                    v(c[0] + r * a.cos(), c[1] + r * a.sin(), at_z(hh + 0.5)),
                    0.3,
                    0.3,
                ),
                0.08,
            ));
        }
        for _ in 0..9 {
            // moss cushions round the drum's foot
            let a = rng.uniform(0.0, 2.0 * PI);
            let q = v(c[0] + (r + 0.3) * a.cos(), c[1] + (r + 0.3) * a.sin(), at_z(0.1));
            gops.push(add(Ellipsoid(q, v(rng.uniform(0.6, 1.0), rng.uniform(0.6, 1.0), 0.45), M3::ID), 0.25));
        }
    }
    for _ in 0..8 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(14.0, 21.0));
        gops.push(add(
            Ellipsoid(v(r * a.cos(), r * a.sin(), at_z(0.1)), v(rng.uniform(0.8, 1.6), rng.uniform(0.7, 1.3), 0.7), M3::ID),
            0.2,
        ));
    }
    for [p0, p1, p2] in [
        [[-9.0, -5.0], [-15.0, -9.0], [-18.0, -3.0]],
        [[12.0, -6.0], [17.0, -9.0], [19.0, -3.0]],
        [[-6.0, 15.0], [-2.0, 19.0], [3.0, 20.5]],
    ] {
        let [p0, p1, p2] = [p0, p1, p2].map(|q| v(q[0], q[1], at_z(0.15)));
        for t in linspace(0.0, 1.0, 14) {
            // glistening slime trails leading away from the pool
            let q = p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
            let w = 0.75 * (1.0 - 0.5 * t) + rng.uniform(-0.1, 0.1);
            gops.push(add(Ellipsoid(q, v(w, w, 0.35), M3::ID), 0.25));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hhh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m_fig);
    // drop sealed voids from the eye cuts
    figure(largest(out), &[("head_top", head_top)])
}
