//! Gelatinous Cube (new monster), Large, 50 mm base. A ten-foot cube of transparent jelly sliding
//! down a dungeon corridor; on a solid print the transparency is told by what it has swallowed, which
//! shows where it breaks the faces.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::monster::num::{arange, mean, sign};
use crate::kits::monster::{goblin_boss, imp};
use crate::kits::arms;
use crate::kits::parts;
use crate::kits::place::Union;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Prim, RoundCone, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
/// Outward normals of the side faces.
const FACES: [(&str, [f64; 2]); 4] = [("front", [0.0, -1.0]), ("back", [0.0, 1.0]), ("left", [1.0, 0.0]), ("right", [-1.0, 0.0])];
const HALF: f64 = 16.5;

/// Wobbling jelly: displacement of the side faces only. A bulge peaks at the lower third and dies out
/// toward the corners; on it hang a few broad sag lobes per face, (face, u, z, su, sz, amp), each drawn out
/// above its centre and turned under more steeply below, as a slumping gel hangs.
struct Sag<'a> {
    z0: f64,
    a: f64,
    lobes: &'a [(&'static str, f64, f64, f64, f64, f64)],
    bulge: f64,
}

impl Sag<'_> {
    fn at(&self, p: V3) -> f64 {
        let a = self.a;
        let mut out = 0.0;
        for (name, [nx, ny]) in FACES {
            let s = p[0] * nx + p[1] * ny; // distance out along the face normal
            let u = p[0] * -ny + p[1] * nx; // along the face
            let on = ((s - 0.55 * a) / (0.35 * a)).clamp(0.0, 1.0);
            let on = on * on * (3.0 - 2.0 * on) * (1.0 - (u / (a + 1.5)).powi(4)).clamp(0.0, 1.0);
            let mut vv = self.bulge * (-((p[2] - self.z0 - 0.62 * a) / (0.62 * a)).powi(2)).exp();
            for (face, uc, zc, su, sz, amp) in self.lobes.iter().copied() {
                if face == name {
                    let dz = p[2] - self.z0 - zc;
                    vv = vv + amp * (-((u - uc) / su).powi(2) - (dz / (if dz > 0.0 { sz } else { 0.55 * sz })).powi(2)).exp();
                }
            }
            out = out + on * vv;
        }
        -out
    }
}

/// Raised meniscus: the jelly drawn up round an engulfed item, on an ellipse of half axes ru (across) and rv
/// (along up) about the axis through c: a low mound, then an uneven lip on it that hugs the item.
fn ring(f: &mut Field, c: V3, nrm: V3, ru: f64, rv: f64, up: V3, r: f64, k: f64, n: usize, lift: f64, mound: bool) {
    let nrm = nrm.unit();
    let vv = (up - nrm * up.dot(nrm)).unit();
    let u = vv.cross(nrm);
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    for t in (0..n).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / n as f64) {
        let w = 1.0 + 0.05 * (3.0 * t + ru).sin() + 0.03 * (5.0 * t + 2.0 * rv).sin();
        let q = f.surface_point(c - nrm * 5.0 + (u * ru * t.cos() + vv * rv * t.sin()) * w, nrm, 14.0);
        if let Some(q) = q {
            pts.push(q + nrm * lift);
            rs.push(r * (1.0 + 0.22 * (2.0 * t + 3.0 * ru).sin() + 0.12 * (3.0 * t).sin()));
        }
    }
    if pts.len() > 3 {
        if mound {
            let m = mean(&pts);
            f.add(Ellipsoid(m - nrm * 0.4, v(ru * 1.3, rv * 1.3, 0.9), M3([u, vv, nrm])), 2.0);
        }
        f.add(Tube::new(&[pts.clone(), (&pts[..1]).to_vec()].concat(), &[rs.clone(), (&rs[..1]).to_vec()].concat(), false), k);
    }
}

/// Jelly drawn up a blade or haft standing at p along ax: a concave flare, radius r0 where it leaves the
/// surface (normal nrm) falling off to r1 at height L. Its sections stay parallel to the surface, so a leaning
/// blade gets an even foot.
fn cusp(f: &mut Field, p0: V3, ax: V3, nrm: V3, r0: f64, r1: f64, l: f64, k: f64) {
    let nrm = nrm.unit();
    let ax = ax / ax.dot(nrm); // one unit of height along the normal
    let lam = 0.3 * l;
    let func_ = move |p: V3| {
        let (px, py, pz) = (p[0] - p0[0], p[1] - p0[1], p[2] - p0[2]);
        let z = px * nrm[0] + py * nrm[1] + pz * nrm[2];
        let zc = z.clamp(-1.2, l);
        let (qx, qy, qz) = (px - ax[0] * zc - nrm[0] * (z - zc), py - ax[1] * zc - nrm[1] * (z - zc), pz - ax[2] * zc - nrm[2] * (z - zc));
        let rad = (qx * qx + qy * qy + qz * qz).sqrt();
        let e = (r0 - r1) * (-(z + 0.3).max(0.0) / lam).exp();
        ((rad - r1 - e) / (1.0 + (e / lam).powi(2)).sqrt()).max((z - l).max(-1.2 - z))
    };
    let m = V3::splat(r0 + 1.6 * l + 1.2);
    f.add(Func(func_, p0 - m, p0 + m), k);
}

/// Point of the jelly surface on a side face at lateral u and height z, and the face normal.
fn on(f: &Field, face: &'static str, u: f64, z: f64, a: f64) -> (Option<V3>, V3) {
    let [nx, ny] = FACES.iter().find(|q| q.0 == face).unwrap().1;
    let nrm = v(nx, ny, 0.0);
    (f.surface_point(v(-ny * u, nx * u, z), nrm, a + 8.0), nrm)
}

/// One slime rivulet: a single smooth tapering tube from the rounded top edge down a face, thinning along its
/// run and swelling into a hanging drop.
fn drip(f: &mut Field, face: &'static str, u: f64, l: f64, r: f64, a: f64, ztop: f64, wander: f64, seed: u64) {
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, 70) {
        let (p, _) = on(f, face, u + wander * (2.6 * t + seed as f64).sin() * t, ztop - l * t, a);
        if let Some(p) = p {
            pts.push(p);
        }
    }
    for _ in 0..12 {
        // iron out voxel steps
        let q = pts.clone();
        for i in 1..q.len() - 1 {
            pts[i] = (q[i - 1] + q[i] * 2.0 + q[i + 1]) / 4.0;
        }
    }
    let pp = pts;
    let t = linspace(0.0, 1.0, pp.len()).collect::<Vec<_>>();
    let drop = t
        .iter()
        .map(|&a| a - 0.95)
        .map(|a| a * l)
        .map(|a| a / (1.9 * r))
        .map(|a| a.powi(2))
        .map(|a| -a)
        .map(|a| a.exp())
        .collect::<Vec<_>>();
    let rs = (t.iter().map(|&a| 1.0 - a).map(|a| a.powi(3)).map(|a| 1.25 * a).map(|a| a + 0.72).collect::<Vec<_>>())
        .iter()
        .zip(&drop.iter().map(|&a| 0.85 * a).collect::<Vec<_>>())
        .map(|(a, b)| a + b)
        .map(|a| r * a)
        .collect::<Vec<_>>();
    let sink = (t
        .iter()
        .map(|&a| a * l)
        .map(|a| a / 1.8)
        .map(|a| a.powi(2))
        .map(|a| -a)
        .map(|a| a.exp())
        .map(|a| 1.1 * a)
        .map(|a| 0.3 + a)
        .collect::<Vec<_>>())
    .iter()
    .zip(&drop.iter().map(|&a| 0.35 * a).collect::<Vec<_>>())
    .map(|(a, b)| a - b)
    .map(|a| r * a)
    .collect::<Vec<_>>(); // rises out of the edge, hangs clear at the drop
    let nrm = on(f, face, u, ztop - l, a).1;
    let pp = pp.iter().zip(&sink).map(|(&q, &a)| q - nrm * a).collect::<Vec<_>>();
    f.add(Tube::new(&pp, &rs, true), 0.35);
}

/// Slime sheet round the foot of the cube, (X, Y) -> thickness above the floor plane T: an irregular rounded
/// square, longer ahead (-Y), its edge standing up in a bead as surface tension holds it.
fn slime(t: f64, a: f64, seed: u64) -> impl Prim {
    let func_ = move |p: V3| {
        let th = p[1].atan2(p[0]);
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt() + 1e-06;
        let (c, s) = (th.cos().abs(), th.sin().abs());
        let sq = (a + 4.2) / (c.powi(5) + s.powi(5)).powf(0.2);
        let rm = sq.min(22.6);
        let rm = rm
            + 1.1 * (3.0 * th + 0.6).sin() * f64::from(rm < 21.5)
            + 0.6 * (7.0 * th + 1.9).sin()
            + 0.35 * (13.0 * th + seed as f64).sin();
        let rm = rm + 1.9 * (-((th + 1.95) / 0.16).powi(2)).exp() + 1.5 * (-((th + 1.15) / 0.13).powi(2)).exp(); // runs ahead
        let rm = rm.min(23.2);
        let w = ((9.6 - p[0].abs()) / 1.6).clamp(0.0, 1.0) * f64::from(p[1] > 0.0); // drawn back from the etched trail
        let rm = rm * (1.0 - w) + w * rm.min((a + 2.0) / s.max(0.5));
        let e = rm - r; // inside the edge
        let top = 0.42 + 0.42 * (-((e - 0.75) / 0.6).powi(2)).exp();
        let d = (p[2] - t - top).max(-e);
        let q = [(p[2] - t - top + 0.4).max(0.0), (0.4 - e).max(0.0)]; // rounded lip
        (d * 0.7).max((q[0] * q[0] + q[1] * q[1]).sqrt() - 0.4)
    };
    Func(func_, v(-23.6, -23.6, t - 1.4), v(23.6, 23.6, t + 1.2))
}

/// Channel eaten into the flagstones behind the cube (+Y), its floor pitted, its sides ragged.
fn etch(h: f64, a: f64, seed: u64) -> impl Prim {
    let n = Arc::new(Noise3::new(1.7, seed));
    let n2 = Arc::new(Noise3::new(4.5, seed + 1));
    let func_ = {
        let n = n.clone();
        let n2 = n2.clone();
        move |p: V3| {
            let zf = 0.0 + h;
            let w = 8.6
                + 1.3 * n2.at(v(p[0] * 0.0 + 3.0 * sign(p[0]), p[1], zf * 0.0))
                + 0.8 * n.at(v(p[0] * 0.0 + sign(p[0]), p[1], zf * 0.0));
            let floor = h - 0.62 + 0.18 * n.at(v(p[0], p[1], zf));
            (p[0].abs() - w + 0.6 * (h - p[2]))
                .max(floor - p[2])
                .max((a - 2.0 - p[1]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - 22.7 - 0.5 * n.at(v(p[0], p[1], zf))))
        }
    };
    Func(func_, v(-12.0, a - 2.0, h - 0.9), v(12.0, 26.0, h + 1.2))
}

/// Great helm: a flat-topped barrel along ax, a riveted cross of iron bands over its face (toward fwd), an eye
/// slit either side of the nasal and breaths punched below.
fn helmet(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, fwd: V3) {
    let ax = ax.unit();
    let fwd = (fwd - ax * fwd.dot(ax)).unit();
    let sd = ax.cross(fwd);
    let (r, hz) = (3.0, 3.1);
    f.add(imp::Cyl::new(c, ax, r, hz, 0.45), 0.0);
    f.add(RoundCone(c + ax * (hz - 1.4), c + ax * (hz + 0.1), r - 0.3, r - 1.4), 0.3); // crown
    let p = |t: f64, z: f64, o: f64| c + (sd * t.sin() + fwd * t.cos()) * (r + o) + ax * z;
    let bw = cfg.pick(0.5, 0.6);
    let arc = linspace(-1.9, 1.9, 25).collect::<Vec<_>>();
    for sz in [-1.0, 1.0] {
        // sights: a slit each side of the nasal
        f.sub(
            Tube::new(&linspace(0.3, 1.0, 7).map(|t| p(sz * t, 0.95, 0.15)).collect::<Vec<_>>(), &vec![cfg.pick(0.42, 0.5); 7], false),
            0.05,
        );
    }
    f.add(Tube::new(&arc.iter().copied().map(|t| p(t, 0.0, -0.12)).collect::<Vec<_>>(), &vec![bw; 25], false), 0.1); // cross bar below the sights
    f.add(Tube::new(&arc.iter().copied().map(|t| p(t, 1.95, -0.12)).collect::<Vec<_>>(), &vec![bw; 25], false), 0.1); // brow band
    f.add(Tube::new(&arc.iter().copied().map(|t| p(t, -hz + 0.35, -0.05)).collect::<Vec<_>>(), &vec![bw; 25], false), 0.1); // rolled lower edge
    f.add(Cone(p(0.0, -hz + 0.4, -0.12), p(0.0, hz - 0.5, -0.12), bw * 1.15, bw * 1.15), 0.1); // nasal
    for t in [0.42, 0.72, 1.02] {
        for z in [-0.95, -1.75] {
            for sz in [-1.0, 1.0] {
                f.sub(Sphere(p(sz * t, z, 0.1), cfg.pick(0.3, 0.36)), 0.04); // breaths
            }
        }
    }
}

/// Spine and ribs just under the skin of the right face (-X): vertebrae down a curve and five pairs of ribs
/// curving away from it, sunk so only their backs lift the jelly; the lowest two ribs break the surface.
fn ribcage(cfg: &Cfg, f: &mut Field, a: f64, zc: f64) {
    let yc = |z: f64| -4.5 + 0.9 * ((z - zc) * 0.25).sin();
    let mut prims: Vec<Box<dyn Prim>> = Vec::new();
    for z in arange(zc - 3.6, zc + 11.6, 1.45) {
        let (p, nrm) = on(f, "right", -yc(z), z, a);
        if let Some(p) = p {
            prims.push(Box::new(Ellipsoid(p - (nrm * 0.15), v(0.75, 0.95, 0.52), M3::ID)));
            prims.push(Box::new(Cone(p, p + (nrm * 0.2) + v(0.0, 0.0, -0.35), 0.4, 0.4)));
            // spinous process
        }
    }
    f.add(Union(prims, 0.0), 0.35);
    for i in 0..5 {
        let z0 = zc + 9.6 - 2.5 * i as f64;
        let w = [4.6, 6.0, 6.6, 6.4, 5.4][i];
        for sg in [-1.0, 1.0] {
            let (mut pts, mut rs) = (Vec::new(), Vec::new());
            for t in linspace(0.0, 1.0, 13) {
                let y = yc(z0) + sg * w * (t * 1.45).sin();
                let (p, nrm) = on(f, "right", -y, z0 + 0.7 * (PI * t).sin() - 2.7 * t * t, a);
                let Some(p) = p else {
                    continue;
                };
                let sink = if i < 3 { -0.12 + 0.55 * t.powi(3) } else { -0.3 };
                pts.push(p - (nrm * sink));
                rs.push(cfg.pick(0.5, 0.58) * (1.0 - 0.18 * t));
            }
            f.add(Tube::new(&pts, &rs, false), if i < 3 { 0.45 } else { 0.2 });
        }
    }
}

/// Dagger sunk to a third of its blade at p, hilt out along ax.
fn dagger(cfg: &Cfg, f: &mut Field, p: V3, ax: V3, flat: V3) {
    let ax = ax.unit();
    let wd = ax.cross(flat).unit();
    let nn = wd.cross(ax);
    let m = M3([wd, nn, ax]);
    f.add(Cuboid(p - ax * 0.6, v(0.85, cfg.pick(0.36, 0.55), 3.2), 0.18, m), 0.0);
    let g = p + ax * 2.5;
    f.add(
        Tube::new(
            &linspace(-1.9, 1.9, 9).map(|x| g + wd * x + ax * 0.1 * x * x).collect::<Vec<_>>(),
            &vec![cfg.pick(0.42, 0.55); 9],
            false,
        ),
        0.08,
    );
    f.add(Cone(g, g + ax * 2.6, 0.5, 0.55), 0.08);
    if !cfg.fdm {
        for t in [0.8, 1.3, 1.8, 2.3] {
            f.add(imp::Cyl::new(g + ax * t, ax, 0.66, 0.14, 0.12), 0.06);
        }
    }
    f.add(Sphere(g + ax * 3.0, 0.85), 0.12);
}

/// Dead torch: a wooden haft and a cloth-bound head with a charred, broken top.
fn torch(cfg: &Cfg, f: &mut Field, p: V3, ax: V3, seed: u64) {
    let ax = ax.unit();
    let u = ax.cross(v(0.3, 1.0, 0.0)).unit();
    let vv = ax.cross(u);
    f.add(Cone(p - ax * 4.0, p + ax * 3.4, 0.62, 0.72), 0.0);
    f.add(RoundCone(p + ax * 2.7, p + ax * 5.6, 0.95, 1.45), 0.25);
    for (z0, tl) in [(3.0, 0.25), (3.9, -0.22), (4.8, 0.2)] {
        // cloth turns
        let rr = 1.0 + (z0 - 2.7) * 0.16;
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 25).map(|t| p + ax * (z0 + tl * t.cos()) + (u * t.cos() + vv * t.sin()) * rr).collect::<Vec<_>>(),
                &vec![cfg.pick(0.34, 0.5); 25],
                false,
            ),
            0.12,
        );
    }
    let mut rng = Rng::new(seed);
    for t in (0..5).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / 5 as f64) {
        // charred stubs
        let q = p + ax * 5.9 + (u * t.cos() + vv * t.sin()) * 0.7;
        f.add(RoundCone(q, q + ax * rng.uniform(0.7, 1.5), 0.62, cfg.pick(0.35, 0.5)), 0.15);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 84;
    let d = DIAM;
    let (_, top, _) = base_dims(d);
    let h = cfg.vox(0.15);
    let a = HALF;
    let zc = top + a + 0.4;
    // ---- jelly body: rounded cube, slumped skirt onto the floor, then the sagging displacement of its faces
    let mut body = vec![
        add(Cuboid(v(0.0, 0.0, zc), v(a, a, a), 4.6, M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 0.0, zc + a - 2.2), v(a - 2.0, a - 2.0, 2.9), M3::ID), 2.5),
        add(Ellipsoid(v(0.0, 0.0, top + 0.3), v(a + 1.6, a + 1.6, 2.4), M3::ID), 3.2),
    ]; // a smooth, slightly domed top; meniscus skirt
    let ax = v(0.35, 0.25, 1.0).unit();
    let tip = v(7.0, -1.5, zc + a - 13.0);
    body.push(add(Sphere(tip + ax * 25.0, 0.3), 0.0)); // inside the grip: extends the grid over the hilt
    let mut f = Field::from_ops(&body, h, 7.5);
    let lobes = vec![
        ("front", -7.5, 24.0, 6.0, 7.5, 1.16),
        ("front", 5.0, 18.0, 6.5, 8.5, 1.47),
        ("front", 10.0, 7.5, 5.0, 5.5, 0.93),
        ("front", -9.5, 8.5, 5.5, 6.0, 0.85),
        ("back", 6.0, 23.0, 6.5, 7.0, 1.32),
        ("back", -6.5, 17.0, 6.0, 8.5, 1.4),
        ("back", 9.5, 9.0, 5.0, 5.5, 0.85),
        ("left", -8.0, 21.0, 6.0, 8.0, 1.4),
        ("left", 8.0, 24.0, 5.5, 6.5, 1.08),
        ("left", 9.0, 9.0, 5.5, 6.0, 1.01),
        ("right", 9.0, 22.0, 5.5, 7.5, 1.24),
        ("right", -8.5, 20.0, 5.0, 8.0, 1.24),
        ("right", 0.0, 7.0, 7.5, 5.5, 0.85),
    ];
    let sag = Sag { z0: top, a, lobes: &lobes, bulge: 1.1 };
    f.map(|p, d| d + sag.at(p));
    // ---- blisters: wide, low domes of trapped air, singly and in small clusters, and two burst craters on top
    for (face, u, z, r) in [
        ("front", -10.5, 23.5, 1.7),
        ("front", -8.3, 22.1, 1.1),
        ("front", -10.4, 20.9, 0.9),
        ("front", 9.6, 16.5, 1.8),
        ("left", -10.5, 26.0, 1.6),
        ("left", -8.2, 25.3, 1.0),
        ("left", -9.6, 23.6, 0.8),
        ("left", 10.5, 9.5, 1.9),
        ("back", 9.5, 25.5, 1.8),
        ("back", 11.3, 23.4, 1.0),
        ("back", 8.6, 23.0, 1.1),
        ("back", -11.0, 9.0, 1.6),
        ("right", -10.5, 27.0, 1.5),
        ("right", -11.6, 24.9, 0.9),
    ] {
        let (p0, nrm) = on(&f, face, u, top + z, a);
        if let Some(p0) = p0 {
            f.add(
                Ellipsoid(
                    p0 - (nrm * 0.1),
                    v(if !(nrm[0] != 0.0) { r } else { 0.42 * r }, if !(nrm[1] != 0.0) { r } else { 0.42 * r }, r),
                    M3::ID,
                ),
                0.5,
            );
        }
    }
    for (x, y, r) in [(-9.0, -8.5, 2.0), (-6.4, -10.2, 1.2), (-10.6, -5.9, 1.0), (10.5, 9.5, 1.7), (8.2, 11.4, 1.0), (1.0, 11.0, 1.3)] {
        let p0 = f.surface_point(v(x, y, zc), v(0.0, 0.0, 1.0), a + 6.0);
        if let Some(p0) = p0 {
            f.add(Ellipsoid(p0 - v(0.0, 0.0, 0.1), v(r, r, 0.42 * r), M3::ID), 0.5);
        }
    }
    for (x, y) in [(-1.5, -9.0), (3.0, 7.0)] {
        let p0 = f.surface_point(v(x, y, zc), v(0.0, 0.0, 1.0), a + 6.0);
        if let Some(p0) = p0 {
            ring(&mut f, p0, v(0.0, 0.0, 1.0), 1.35, 1.2, v(0.0, 1.0, 0.0), 0.42, 0.6, 32, 0.0, true);
            f.sub(Ellipsoid(p0 + v(0.0, 0.0, 0.25), v(1.05, 0.95, 0.8), M3::ID), 0.2);
        }
    }
    // ---- slime rivulets, one smooth tube each
    for (i, (face, u, l, r)) in [
        ("front", -13.0, 15.0, 0.75),
        ("front", -4.6, 7.5, 0.6),
        ("front", 3.0, 11.5, 0.85),
        ("front", 12.8, 20.0, 0.7),
        ("left", -13.2, 11.0, 0.7),
        ("left", -3.2, 6.5, 0.8),
        ("left", 12.8, 18.0, 0.75),
        ("back", -12.6, 17.0, 0.8),
        ("back", -7.0, 8.0, 0.6),
        ("back", 3.5, 12.5, 0.75),
        ("right", -13.0, 9.0, 0.65),
        ("right", 12.6, 14.0, 0.8),
    ]
    .into_iter()
    .enumerate()
    {
        drip(&mut f, face, u, l, r, a, zc + a - 1.3, 0.5, i as u64);
    }
    // ---- engulfed things, each half out of the jelly inside a raised meniscus
    let skz = zc - 6.0;
    let (p0, nrm) = on(&f, "front", -3.5, skz, a);
    let sk = p0.unwrap() + nrm * 0.6;
    ring(&mut f, sk, nrm, 3.7, 3.8, v(0.0, 0.0, 1.0), 0.55, 1.0, 32, 0.0, true);
    let (helm_p, helm_n) = on(&f, "back", -2.0, zc - 5.5, a); // u runs toward -X on the back face
    let helm_p = helm_p.unwrap();
    let helm_ax = ((helm_n * 0.3) + v(0.32, 0.0, 0.9)).unit();
    ring(&mut f, helm_p, helm_n, 3.3, 3.7, helm_ax, 0.55, 1.0, 32, 0.0, true);
    let (shp, shn) = on(&f, "left", 2.5, zc - 4.0, a);
    let shp = shp.unwrap();
    ring(&mut f, shp, shn, 4.8, 4.8, v(0.0, 0.0, 1.0), 0.55, 1.0, 32, 0.0, true);
    let (dgp, dgn) = on(&f, "left", -7.0, zc + 3.0, a);
    let dgp = dgp.unwrap();
    let dga = (dgn + v(0.0, -0.2, 0.85)).unit();
    cusp(&mut f, dgp, dga, dgn, 1.9, 0.8, 1.5, 0.8);
    let top_of = |f: &Field, x: f64, y: f64| f.surface_point(v(x, y, zc), v(0.0, 0.0, 1.0), a + 6.0);
    let (tcp, tca) = (top_of(&f, -7.5, 5.5).unwrap(), v(-0.45, 0.3, 1.0).unit());
    cusp(&mut f, tcp, tca, v(0.0, 0.0, 1.0), 2.8, 0.75, 2.4, 0.8);
    ribcage(cfg, &mut f, a, zc);
    // longsword driven in point first, a cone of jelly drawn up the blade
    let sp = tip + ax * 13.0;
    let q = top_of(&f, sp[0], sp[1]).unwrap();
    let sp = tip + ax * ((q[2] - tip[2]) / ax[2]);
    cusp(&mut f, sp, ax, v(0.0, 0.0, 1.0), 3.0, 0.75, 3.4, 0.8);
    arms::longsword(cfg, &mut f, tip, ax, v(1.0, -0.6, 0.0), 22.0, 3.6, None, None);
    f.apply_each(&parts::small_skull(cfg, sk, 14.0, -6.0, -12.0, 1.75, true, Some(seed)));
    helmet(cfg, &mut f, helm_p + helm_n * 0.1, helm_ax, helm_n + v(-0.25, 0.0, 0.0));
    let (sops, _, _) = goblin_boss::shield_ops(cfg, shp + shn * 0.95, v(1.0, -0.12, 0.2), v(0.0, 0.35, 1.0), 4.2);
    f.apply_each(&sops);
    dagger(cfg, &mut f, dgp, dga, v(0.0, 1.0, 0.3));
    torch(cfg, &mut f, tcp, tca, seed);
    // femur out of the right face, a collar of jelly round it
    let (b0, b1) = (v(-a + 3.0, 7.5, zc - 9.5), v(-a - 4.6, 4.5, zc - 6.5));
    let bp = f.surface_point(b0, b1 - b0, 8.0);
    if let Some(bp) = bp {
        cusp(&mut f, bp, (b1 - b0).unit(), v(-1.0, 0.0, 0.0), 2.3, 0.85, 1.6, 0.8);
    }
    f.apply_each(&parts::bone_ops(cfg, b0, b1, 0.8, 1.2));
    // coins stuck to the top and the faces
    let ct = cfg.pick(0.32, 0.55); // half thickness
    for (x, y, tx, ty) in [(-3.8, -4.6, 0.3, 0.1), (-5.6, -3.4, -0.1, 0.25), (10.5, -9.0, 0.1, -0.2), (-3.0, 12.6, 0.0, 0.3)] {
        let p0 = top_of(&f, x, y);
        if let Some(p0) = p0 {
            f.add(imp::Cyl::new(p0 + v(0.0, 0.0, 0.12), v(tx, ty, 1.0).unit(), 1.05, ct, 0.08), 0.12);
        }
    }
    for (face, u, z) in [("front", 8.0, zc - 10.0), ("front", 6.2, zc - 8.4), ("back", 9.0, zc - 11.0)] {
        let (p0, nrm) = on(&f, face, u, z, a);
        if let Some(p0) = p0 {
            f.add(imp::Cyl::new(p0 + (nrm * 0.12), (nrm + v(0.15, 0.0, 0.3)).unit(), 1.05, ct, 0.08), 0.12);
        }
    }
    f.map(|p, d| d.max(top - 0.8 - p[2]));
    let t = f.surface_point(v(-1.0, 2.0, zc), v(0.0, 0.0, 1.0), a + 6.0);
    let head_top = t.map(|t| t[2] - top);
    let m_body = f.to_solid()?;
    // ---- floor: a beaded slime sheet with a dissolving boot, slime strings in the etched trail, coins
    let tt = top + 0.15;
    let mut gops = vec![add(slime(tt, a, seed), 0.0)];
    let boot = v(7.2, -a - 3.6, tt + 0.75);
    let rb = rot(0.0, 0.0, 62.0);
    let pt = |q: V3| boot + rb * q;
    gops.push(add(Ellipsoid(pt(v(0.0, -1.5, 0.35)), v(1.15, 1.9, 0.95), rb), 0.0)); // vamp and toe
    gops.push(add(Ellipsoid(pt(v(0.0, 0.9, 0.45)), v(1.05, 1.15, 1.0), rb), 0.4)); // heel
    gops.push(add(RoundCone(pt(v(0.0, 0.8, 0.9)), pt(v(0.5, 1.5, 3.0)), 1.05, 1.2), 0.4)); // slumped shaft
    gops.push(add(imp::Cyl::new(pt(v(0.55, 1.55, 3.3)), (rb * v(0.2, 0.3, 1.0)).unit(), 1.45, 0.42, 0.25), 0.15)); // turned-down cuff
    gops.push(sub(RoundCone(pt(v(0.6, 1.6, 3.4)), pt(v(0.75, 1.75, 4.6)), 0.75, 0.9), 0.1)); // its mouth
    gops.push(add(Cuboid(pt(v(0.0, -0.7, -0.35)), v(1.2, 2.75, 0.32), 0.25, rb), 0.08)); // sole
    gops.push(sub(Sphere(pt(v(0.75, -2.6, 0.95)), 0.8), 0.25)); // dissolved toe
    for (x0, w) in [(-5.0, 1.0), (0.8, 1.4), (5.6, 0.9)] {
        // slime strings lying in the etched channel
        gops.push(add(
            Tube::new(
                &linspace(a + 1.0, 21.8, 12).map(|y| v(x0 + 0.7 * (0.9 * y + x0).sin(), y, top - 0.35)).collect::<Vec<_>>(),
                &linspace(w, 0.6, 12).collect::<Vec<_>>(),
                false,
            ),
            0.3,
        ));
    }
    for (x, y) in [(-10.6, -19.6), (-12.4, -18.6), (20.6, 7.0), (-21.0, -4.0)] {
        gops.push(add(imp::Cyl::new(v(x, y, tt + 0.75), v(0.12, 0.1, 1.0).unit(), 1.05, 0.55, 0.08), 0.15));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.14), 0.6);
    gf.map(|p, d| d.max(top - 0.8 - p[2]));
    let base = textured_base(d, Style::Flagstone, seed, cfg)?;
    let ef = Field::from_ops(&[add(etch(top, a, seed), 0.0)], cfg.vox(0.14), 0.3);
    let solid = base.difference(&ef.to_solid()?).union(&gf.to_solid()?).union(&m_body);
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("top", t)).into_iter().collect() })
}
