//! Death Tyrant, Large, 50 mm base: what is left of a beholder that dreamed itself past death, a huge fleshless
//! one-eyed skull drifting over a broken crypt while the dead claw their way up to serve it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, tangents, v};
use crate::kits::bones;
use crate::kits::monster::undead::skull_ops;
use crate::kits::skeleton::{arm_ops, ribcage_ops, shoulder, spine_ops, thorax_spine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

const RAD: V3 = v(11.2, 10.6, 9.4);
const CC: V3 = v(0.0, 0.8, 1.0);
const EYE: V3 = v(0.0, -8.3, 1.4);
const HINGE: V3 = v(0.0, 2.0, -4.6);
/// Unit direction from degrees: az from the front (-Y) toward its left (+X), el up.
fn dir(az: f64, el: f64) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin())
}

/// Round cones through pts with radii rs.
fn chain(pts: &[V3], rs: &[f64], k: f64) -> Vec<Op> {
    pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(pts[1..].iter().copied())
        .zip(rs[..rs.len() - 1].iter().copied())
        .zip(rs[1..].iter().copied())
        .map(|(((a, b), ra), rb)| add(Cone(a, b, ra, rb), k))
        .collect::<Vec<_>>()
}

fn curve(p0: V3, p1: V3, p2: V3, n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * t * (1.0 - t)) + p2 * (t * t)).collect()
}

/// Lick of flame: swells near its root and tapers to a point.
fn flame(cfg: &Cfg, p0: V3, p1: V3, p2: V3, r: f64) -> Vec<Op> {
    let q = curve(p0, p1, p2, 36);
    let tip = cfg.pick(0.22, 0.5);
    chain(&q, &linspace(0.0, 1.0, 36).map(|w| tip.max(r * (1.0 - w).powf(0.8) * (0.8 + 0.9 * w))).collect::<Vec<_>>(), 0.02)
}

/// Bone of the skull and jaw; and a function taking closed-jaw points to the open jaw.
fn skull(ll: &Local, jaw: f64) -> (Vec<Op>, impl Fn(V3) -> V3) {
    let mut ops = Vec::new();
    let rj = rot(jaw, 0.0, 0.0);
    let jt = move |q: V3| HINGE + rj * (q - HINGE);
    ops.push(add(ll.ell(CC, RAD, M3::ID), 0.0)); // cranium
    ops.push(add(ll.ell(v(0.0, 6.2, -2.6), v(7.4, 4.8, 4.6), M3::ID), 2.0)); // occiput
    ops.push(add(ll.ell(v(0.0, 1.6, -5.6), v(6.6, 6.4, 2.6), M3::ID), 1.6)); // skull base
    ops.push(add(ll.ell(v(0.0, -6.0, -4.6), v(6.7, 5.0, 3.3), M3::ID), 1.4)); // maxilla
    for sx in [-1.0, 1.0] {
        ops.push(add(ll.ell(v(sx * 5.0, 3.0, 5.0), v(5.2, 6.0, 5.0), M3::ID), 2.0)); // parietal boss
        ops.push(sub(ll.ell(v(sx * 11.6, -3.4, -0.6), v(2.7, 4.6, 4.0), M3::ID), 1.2)); // hollow temple
        ops.push(add(ll.cone(v(sx * 7.0, -7.4, 4.6), v(sx * 7.0, -7.3, -1.6), 1.15, 1.25), 1.0)); // outer rim of the socket
        ops.push(add(ll.ell(v(sx * 6.6, -7.4, -3.0), v(2.5, 1.9, 1.6), M3::ID), 0.9)); // cheekbone
        // zygomatic arch
        ops.extend(chain(
            &[v(sx * 7.6, -6.6, -3.0), v(sx * 10.9, -3.6, -3.2), v(sx * 11.7, 0.0, -3.0), v(sx * 9.6, 3.0, -2.6)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[1.1, 0.85, 0.8, 1.1],
            0.5,
        ));
    }
    // lower rim of the socket
    ops.extend(chain(
        &linspace(-1.1, 1.1, 9).map(|a| ll.p(v(5.0 * a.sin(), -9.9 + 1.2 * a * a, 1.0 - 4.9 * a.cos()))).collect::<Vec<_>>(),
        &vec![0.9; 9],
        1.3,
    ));
    ops.push(sub(ll.ell(v(0.0, -10.6, 1.4), v(5.0, 6.0, 4.4), M3::ID), 0.35)); // the great socket
    for sx in [-1.0, 1.0] {
        // scowling brow, overhanging the socket
        for (y, z, rr) in [(0.0, 0.0, 1.0), (1.5, 1.3, 1.15)] {
            ops.extend(chain(
                &[v(0.0, -10.3, 3.9), v(2.4, -10.5, 4.7), v(4.9, -9.6, 6.0), v(7.4, -7.4, 6.6)]
                    .into_iter()
                    .map(|V3([x, a, b])| ll.p(v(sx * x, a + y, b + z)))
                    .collect::<Vec<_>>(),
                &[1.1 * rr, 1.5 * rr, 1.4 * rr, 0.9 * rr],
                1.0,
            ));
        }
    }
    // upper tooth line
    ops.extend(chain(&arc(6.0, -4.4, -7.0, 78.0, 13).into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(), &vec![1.0; 13], 1.3));
    ops.push(sub(ll.ell(v(0.0, -4.2, -8.4), v(4.7, 5.0, 2.6), M3::ID), 0.6)); // palate
    for sx in [-1.0, 1.0] {
        ops.push(sub(ll.cone(v(sx * 0.6, -11.6, -4.5), v(sx * 1.5, -11.2, -6.0), 0.5, 0.85), 0.12)); // nostril slits
        ops.push(sub(ll.ell(v(sx * 5.6, -9.2, -5.4), v(1.4, 1.6, 1.1), M3::ID), 0.7)); // hollow under the cheekbone
    }
    // jaw: a deep horseshoe with a chin boss, and a broad ramus up to the hinge
    let path = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [v(0.0, -9.6, -10.4), v(3.6, -8.8, -10.3), v(6.6, -5.9, -10.0), v(8.4, -1.6, -9.2)]
                .into_iter()
                .map(move |V3([x, y, z])| v(sx * x, y, z))
        })
        .collect::<Vec<_>>();
    for q in path.chunks(4) {
        ops.extend(chain(&q.iter().copied().map(|p| ll.p(jt(p))).collect::<Vec<_>>(), &[1.5, 1.5, 1.5, 1.4], 0.9));
        ops.extend(chain(
            &q.iter().copied().map(|p| ll.p(jt(p + v(0.0, 0.2, 1.3)))).collect::<Vec<_>>(),
            &[1.05, 1.1, 1.2, 1.2],
            0.9,
        ));
    }
    ops.push(add(ll.ell(jt(v(0.0, -10.2, -11.0)), v(2.3, 1.2, 1.3), rj), 0.7));
    for sx in [-1.0, 1.0] {
        for (y0, y1, z1) in [(-2.6, -0.4, -4.6), (-0.8, 1.0, -4.0), (0.8, 2.4, -4.0)] {
            ops.push(add(ll.cone(jt(v(sx * 8.3, y0, -8.8)), jt(v(sx * 9.2, y1, z1)), 1.1, 0.95), 0.7));
        }
        ops.push(add(ll.sphere(v(sx * 9.0, 2.2, -4.0), 1.5), 0.7)); // hinge knuckle
    }
    (ops, jt)
}

fn arc(rad: f64, yc: f64, z: f64, half: f64, n: usize) -> Vec<V3> {
    linspace(-half, half, n).map(f64::to_radians).map(|a| v(rad * a.sin(), yc - rad * 0.95 * a.cos(), z)).collect::<Vec<_>>()
}

/// Two rows of uneven curved fangs.
fn teeth(cfg: &Cfg, ll: &Local, jt: impl Fn(V3) -> V3, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let tip = cfg.pick(0.18, 0.5);
    for (up, n, half, rad, yc, z) in [(true, 11, 72.0, 6.0, -4.4, -7.8), (false, 10, 66.0, 6.0, -3.5, -8.7)] {
        for (i, q) in arc(rad, yc, z, half, n).into_iter().enumerate() {
            let w = (2.0 * i as f64 / (n - 1) as f64 - 1.0).abs();
            let big = if up { [2, n - 3].contains(&i) } else { [1, n - 2].contains(&i) };
            let ln = (if big { 3.7 } else { 2.5 - 0.7 * w }) * rng.uniform(0.85, 1.12);
            let r = (if big { 0.92 } else { 0.74 }) * rng.uniform(0.93, 1.07);
            let out = v(q[0], q[1] - yc, 0.0).unit();
            let s = if up { -1.0 } else { 1.0 };
            let side = v(rng.uniform(-0.25, 0.25), 0.0, 0.0);
            let p = [
                q - v(0.0, 0.0, s * 0.7),
                q + out * 0.45 + side * 0.5 + v(0.0, 0.0, s * ln * 0.5),
                q + out * 0.1 + side + v(0.0, 0.0, s * ln),
            ];
            let p = p.map(|vv| ll.p(if up { vv } else { jt(vv) }));
            ops.extend(chain(&p, &[r, r * 0.8, tip], 0.08));
        }
    }
    ops
}

/// Crack or zigzag suture on the cranium along directions from its centre (skull frame).
fn groove(f: &Field, ll: &Local, dirs: &[V3], r: f64, zig: f64, n: usize) -> Vec<Op> {
    let o = ll.p(CC);
    let d = dirs.iter().copied().map(|vv| vv.unit()).collect::<Vec<_>>();
    let line = |s: f64| d[s as usize].lerp(d[(s as usize + 1).min(d.len() - 1)], s.fract());
    let q = linspace(0.0, d.len() as f64 - 1.0, n).map(line).collect::<Vec<_>>();
    let tg = tangents(&q);
    let mut pts = Vec::new();
    for (i, (vv, t)) in q.iter().copied().zip(tg.iter().copied()).enumerate() {
        let vv = (vv + vv.cross(t).unit() * zig * (if i % 2 == 0 { 1.0 } else { -1.0 })).unit();
        if let Some(p) = f.surface_point(o, ll.r * vv, 40.0) {
            pts.push(p);
        }
    }
    pts.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| sub(Cone(a, b, r, r), 0.05)).collect::<Vec<_>>()
}

/// Orb with a raised iris ring and a cut slit pupil. Returns (add ops, cuts).
fn burning_eye(cfg: &Cfg, c: V3, look: V3, r: f64, up: V3, flames: Vec<Op>) -> (Vec<Op>, Vec<Op>) {
    let look = look.unit();
    let (u, vv, _) = frame(look, up);
    let mut ops = vec![add(Sphere(c, r), 0.05)];
    let ca = 0.62_f64;
    let ring = linspace(0.0, 2.0 * PI, 25)
        .map(|a| c + look * r * (1.0 - ca.powi(2)).sqrt() + (u * a.cos() + vv * a.sin()) * r * ca)
        .collect::<Vec<_>>();
    let rr = cfg.pick(0.16, 0.3).max(r * 0.085);
    ops.extend(chain(&ring, &vec![rr; 25], 0.05));
    ops.extend(flames);
    let e = r * 0.42;
    let b = r * 0.93;
    let q = linspace(-1.0, 1.0, 7).map(|t| c + look * (b * b - (e * t).powi(2)).sqrt() + vv * e * t).collect::<Vec<_>>();
    let w = cfg.pick(0.17, 0.3).max(r * 0.15);
    let slit = q[..q.len() - 1]
        .iter()
        .copied()
        .zip(q[1..].iter().copied())
        .zip([0.4, 0.8, 1.0, 1.1, 1.0, 0.8])
        .zip([0.8, 1.0, 1.1, 1.0, 0.8, 0.4])
        .map(|(((p, s), m), m2)| sub(Cone(p, s, w * m, w * m2), 0.03))
        .collect::<Vec<_>>();
    (ops, slit)
}

/// Chain of vertebrae from root, leaving along n0, to a bone cup at end that holds a burning eye.
fn stalk(cfg: &Cfg, root: V3, n0: V3, end: V3, look: V3, rng: &mut Rng) -> Vec<Op> {
    let ln = (end - root).len();
    let qq = curve(root - n0 * 0.6, root + n0 * ln * 0.6, end, 60);
    let mut s = vec![0.0];
    for w in qq.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let total = s[s.len() - 1];
    let at = |x: f64| V3([0, 1, 2].map(|j| interp(x, &s, &qq.iter().map(|p| p[j]).collect::<Vec<_>>())));
    let n = (total / 1.5) as usize;
    let mut ops = vec![add(Cone(root - n0 * 0.8, root + n0 * 0.5, 2.0, 1.35), 0.6)];
    ops.extend(chain(
        &qq.iter().step_by(4).chain(qq.last()).copied().collect::<Vec<_>>(),
        &linspace(0.72, cfg.pick(0.5, 0.58), 16).collect::<Vec<_>>(),
        0.05,
    ));
    let ref_ = v(0.0, 1.0, 0.25);
    for i in 1..n {
        let w = i as f64 / n as f64;
        let p = at(w * total);
        let t = (at((w + 0.02).min(1.0) * total) - p).unit();
        let back = (ref_ - t * ref_.dot(t)).unit();
        let lat = t.cross(back);
        let r = 1.15 - 0.38 * w;
        ops.push(add(Ellipsoid(p, v(r, r * 0.9, 0.52), M3([lat, back, t])), 0.1));
        ops.push(add(Cone(p + back * r * 0.5, p + back * (r + 0.75) - t * 0.35, cfg.r_feature(0.36), cfg.r_feature(0.27)), 0.1));
        for sx in [-1.0, 1.0] {
            ops.push(add(Cone(p + lat * sx * r * 0.5, p + lat * sx * (r + 0.5), cfg.r_feature(0.34), cfg.r_feature(0.27)), 0.1));
        }
    }
    // cup: a bony ring round the eye with a brow spur
    let look = look.unit();
    let re = 1.3;
    let c = end + (qq[qq.len() - 1] - qq[qq.len() - 3]).unit() * 0.9;
    ops.push(add(Sphere(c - look * 0.35, re + 0.62), 0.3));
    let (mut u, mut vv, _) = frame(look, v(0.0, 0.0, 1.0));
    if vv[2] < 0.0 {
        (u, vv) = (-u, -vv);
    }
    let cut = vec![sub(Sphere(c + look * 1.5, re + 0.35), 0.08)];
    let mut fl = Vec::new();
    let sw = rng.uniform(-0.5, 0.5); // plume streaming up and back from the cup
    for (a, l, w) in [(0.0_f64, 4.4_f64, 1.05_f64), (0.75, 2.7, 0.8), (-0.75, 2.2, 0.8)] {
        let d = (vv * a.cos() + u * a.sin() - look * 0.5).unit();
        let o = c - look * 0.6 + d * 0.8;
        fl.extend(flame(
            cfg,
            o,
            o + d * l * 0.55 - look * 0.3 * l + u * sw,
            o + vv * l * 0.95 - look * 0.4 * l - u * sw * 2.2 + u * a.sin() * 0.3,
            w,
        ));
    }
    let (e, ec) = burning_eye(cfg, c + look * 0.3, look, re, v(0.0, 0.0, 1.0), fl);
    [ops, cut, e, ec].into_iter().flatten().collect::<Vec<_>>()
}

/// Clawing skeletal hand at wrist w, reaching along d, palm facing palm_n.
fn hand(cfg: &Cfg, w: V3, d: V3, palm_n: V3, s: f64, curl: f64) -> Vec<Op> {
    let d = d.unit();
    let pn = (palm_n - d * palm_n.dot(d)).unit();
    let lat = d.cross(pn);
    let r = cfg.pick(0.36, 0.52) * s;
    let mut ops = vec![add(Ellipsoid(w + d * 0.8 * s, v(1.15 * s, 0.5 * s, 1.1 * s), M3([lat, -pn, d])), 0.2)];
    for [x, ln] in [[-1.0, 2.2], [-0.33, 2.7], [0.35, 2.6], [1.0, 2.0]] {
        let a = w + (d * 1.4 + lat * x * 0.85) * s;
        let b = a + (d * ln * 0.5 + lat * x * 0.42 - pn * 0.1) * s;
        let c = b + (d * ln * 0.4 + lat * x * 0.12 + pn * curl * 0.9) * s;
        let e = c + (d * 0.25 + pn * curl * 1.6) * s;
        ops.extend(chain(&[a, b, c, e], &[r, r * 1.05, r, cfg.pick(0.24, 0.48) * s], 0.06));
        ops.push(add(Sphere(b, r * 1.25), 0.06));
    }
    let a = w + (d * 0.5 + lat * 1.0) * s;
    ops.extend(chain(
        &[a, a + (lat * 0.9 + d * 0.6 + pn * 0.4) * s, a + (lat * 1.1 + d * 1.5 + pn * 1.1) * s],
        &[r, r, r * 0.8],
        0.06,
    ));
    ops
}

/// Upright disc (axis local Y) of radius r and half thickness hy at local height z0.
fn disc(tt: &Local, p: V3, z0: f64, r: f64, hy: f64) -> f64 {
    let V3([x, y, z]) = tt.r.inv(p - tt.c);
    ((x * x + (z - z0).powi(2)).sqrt() - r).max(y.abs() - hy)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1119;
    let diam = 50.0;
    let (rr, hhh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let oo = v(0.0, 1.5, hhh + 24.6);
    let mm = rot(5.0, 0.0, 10.0); // glaring a little down and to its left
    let ll = Local { c: oo, r: mm, s: 1.0 };
    // skull
    let (ops, jt) = skull(&ll, 28.0);
    let mut f = Field::from_ops(&ops, cfg.vox(cfg.pick(0.158, 0.165)), 1.5);
    // weathered bone
    let (fine, broad) = (Noise3::new(1.3, seed), Noise3::new(4.0, seed + 1));
    f.ripple(3.0, |p| fine.at(p) * 0.05 + broad.at(p) * 0.12);
    let cr = cfg.pick(0.2, 0.32);
    // sagittal suture
    let mut cuts_ = groove(&f, &ll, &[v(0.0, -0.72, 0.95), v(0.0, 0.0, 1.0), v(0.0, 0.8, 0.75)], cr, 0.035, 34);
    // coronal
    cuts_.extend(groove(
        &f,
        &ll,
        &[v(-1.0, -0.25, 0.2), v(-0.6, -0.42, 0.9), v(0.0, -0.4, 1.0), v(0.6, -0.42, 0.9), v(1.0, -0.25, 0.2)],
        cr,
        0.035,
        48,
    ));
    // lambdoid
    cuts_.extend(groove(
        &f,
        &ll,
        &[v(-1.0, 0.55, -0.1), v(-0.5, 0.85, 0.5), v(0.0, 0.8, 0.75), v(0.5, 0.85, 0.5), v(1.0, 0.55, -0.1)],
        cr,
        0.035,
        42,
    ));
    for path in [
        vec![
            v(0.35, -0.75, 0.75),
            v(0.5, -0.5, 0.72),
            v(0.45, -0.3, 0.85),
            v(0.75, -0.1, 0.7),
            v(0.8, 0.2, 0.55),
            v(0.75, 0.45, 0.4),
        ],
        vec![v(0.75, -0.1, 0.7), v(0.95, -0.1, 0.45), v(0.98, 0.1, 0.2)],
        vec![v(-0.6, -0.65, 0.5), v(-0.7, -0.35, 0.65), v(-0.9, -0.15, 0.5), v(-0.95, 0.15, 0.55), v(-0.85, 0.4, 0.35)],
        vec![v(-0.3, 0.95, 0.2), v(-0.15, 1.0, 0.0), v(-0.25, 1.0, -0.2), v(-0.1, 1.0, -0.4)],
    ] {
        cuts_.extend(groove(&f, &ll, &path, cfg.pick(0.26, 0.36), 0.02, 12));
    }
    f.apply_ops(&cuts_);
    f.apply_ops(&teeth(cfg, &ll, jt, &mut rng));
    // hole broken through the dome
    let hd = mm * v(0.72, 0.62, 0.42).unit();
    let hp = f.surface_point(ll.p(CC), hd, 40.0).ok_or("no skin where hp belongs")?;
    let (hu, hv, _) = frame(hd, UP);
    let poly =
        vec![[2.3, 0.4], [1.2, 1.9], [0.1, 1.3], [-1.0, 2.1], [-2.2, 0.5], [-1.3, -0.4], [-1.6, -1.7], [0.4, -1.3], [1.5, -1.9]];
    let wedges = (0..poly.len()).map(|i| {
        let mut pts = Vec::new();
        for [x, y] in [[0.0, 0.0], poly[i], poly[(i + 1) % poly.len()]] {
            for [z, m] in [[-3.2, 0.95], [2.0, 1.1]] {
                pts.push((hp + hd * z + (hu * x + hv * y) * m).0);
            }
        }
        Manifold::hull_pts(&pts)
    });
    let hole = Manifold::batch_union(&wedges.collect::<Vec<_>>());
    // central eye and its flames
    let eye = ll.p(EYE);
    let look = mm * v(0.05, -1.0, -0.12).unit();
    let mut fl = Vec::new();
    for [x, z, l, b, sw] in
        [[-2.3, 1.0, 5.6, 1.25, -1.6], [-0.6, 2.2, 8.4, 1.7, 1.6], [1.1, 2.2, 6.0, 1.45, 2.2], [2.5, 0.8, 7.6, 1.3, 2.6]]
    {
        let a = EYE + v(x, -0.6, z); // broad tongues of fire, rooted together, curling
        fl.extend(flame(cfg, ll.p(a), ll.p(a + v(x * 0.9 - sw, -4.4, l * 0.5)), ll.p(a + v(x * 0.5 + sw, -1.9, l)), b));
    }
    let (e, ec) = burning_eye(cfg, eye, look, 3.2, mm * v(0.0, 0.0, 1.0), fl);
    let big = Field::from_ops(
        &[e, vec![add(Sphere(eye + mm * v(0.0, 2.6, 0.0), 2.4), 0.5)], ec].into_iter().flatten().collect::<Vec<_>>(),
        cfg.vox(0.135),
        0.6,
    );
    // ten eyestalks: root azimuth and elevation, tip offset from the root (skull frame), look direction
    let spec = vec![
        (-34.0, 50.0, v(-3.5, -5.5, 6.5), [-15.0, -5.0]),
        (30.0, 52.0, v(2.5, -5.5, 8.0), [10.0, -10.0]),
        (-2.0, 72.0, v(-1.0, -3.0, 11.5), [-5.0, 0.0]),
        (-72.0, 40.0, v(-7.0, -3.5, 5.5), [-50.0, 0.0]),
        (70.0, 42.0, v(7.0, -3.5, 6.5), [45.0, -5.0]),
        (-104.0, 60.0, v(-6.5, 1.5, 9.5), [-80.0, 5.0]),
        (104.0, 60.0, v(5.5, 1.0, 10.5), [75.0, 10.0]),
        (-140.0, 44.0, v(-5.0, 5.5, 6.0), [-135.0, 0.0]),
        (142.0, 66.0, v(2.5, 4.5, 10.0), [150.0, 5.0]),
        (178.0, 44.0, v(0.5, 6.0, 6.5), [175.0, 0.0]),
    ];
    let mut sops = Vec::new();
    for (az, el, off, [la, le]) in spec.iter().copied() {
        let d = mm * dir(az, el);
        let root = f.surface_point(ll.p(CC), d, 40.0).ok_or("no skin where root belongs")?;
        sops.extend(stalk(cfg, root, (d + v(0.0, 0.0, 0.25)).unit(), root + mm * off, mm * dir(la, le), &mut rng));
    }
    let mut stalks = Field::from_ops(&sops, cfg.vox(cfg.pick(0.168, 0.182)), 0.6);
    // column of grave mist with wailing faces
    let bot = v(1.2, 3.8, hhh - 0.5);
    let top = ll.p(v(0.0, 3.6, -5.6));
    let zl = top[2] - bot[2];
    let axis = move |t: f64| {
        [bot[0] + (top[0] - bot[0]) * t + 1.1 * (2.0 * PI * t).sin(), bot[1] + (top[1] - bot[1]) * t + 0.9 * (PI * t).sin()]
    };
    let rad = move |t: f64| 2.7 + 3.2 * (1.0 - t).powf(3.5) + 1.5 * t.powi(3);
    let column = move |p: V3| {
        let t = ((p[2] - bot[2]) / zl).clamp(0.0, 1.0);
        let [ax, ay] = axis(t);
        let (dx, dy) = (p[0] - ax, p[1] - ay);
        let th = dy.atan2(dx);
        let rel = (2.0 * th - 6.0 * t + 0.5 * (6.0 * t).sin()).sin().abs().powf(1.3) + 0.35 * (7.0 * th - 13.0 * t).sin();
        (((dx * dx + dy * dy).sqrt() - rad(t) - 0.62 * rel + 0.3) * 0.75).max((bot[2] - p[2]).max(p[2] - top[2]))
    };
    let mut mops = vec![add(Func(column, v(-8.0, -5.0, bot[2]), v(10.0, 13.0, top[2])), 0.0)];
    for [a0, t0, t1, turn] in [[0.2, 0.03, 0.75, 4.6], [2.3, 0.05, 0.9, 5.0], [4.3, 0.02, 0.6, 4.2]] {
        // winding streamers
        let n = 28;
        let (mut pts, mut rs) = (Vec::new(), Vec::new());
        for w in linspace(0.0, 1.0, n) {
            let t = t0 + (t1 - t0) * w;
            let [ax, ay] = axis(t);
            let (r, a) = (rad(t) + 0.25 + 1.5 * (w - 0.7).max(0.0), a0 + turn * w);
            pts.push(v(ax + r * a.cos(), ay + r * a.sin(), bot[2] + zl * t));
            rs.push(cfg.pick(0.35, 0.52).max(0.85 - 0.5 * w));
        }
        mops.extend(chain(&pts, &rs, 0.4));
    }
    for [t, az] in [[0.36, -22.0], [0.6, 95.0], [0.45, 205.0]] {
        // wailing faces
        let d = dir(az, 0.0);
        let [ax, ay] = axis(t);
        let c = v(ax, ay, bot[2] + zl * t) + d * (rad(t) + 0.1);
        let ff = Local { c: c, r: M3([(-d).cross(v(0.0, 0.0, 1.0)), -d, v(0.0, 0.0, 1.0)]), s: 1.0 };
        mops.push(add(ff.ell(v(0.0, 0.2, 0.5), v(1.65, 1.5, 1.8), M3::ID), 0.6));
        mops.push(add(ff.ell(v(0.0, -0.1, -1.4), v(1.15, 1.2, 1.5), M3::ID), 0.6));
        mops.push(add(ff.cone(v(-1.0, -1.15, 1.0), v(1.0, -1.15, 1.0), 0.45, 0.45), 0.3));
        mops.push(add(ff.cone(v(0.0, -1.35, 0.8), v(0.0, -1.5, 0.0), 0.3, 0.3), 0.2));
        for sx in [-1.0, 1.0] {
            mops.push(sub(ff.ell(v(sx * 0.72, -1.45, 0.35), v(0.42, 0.7, 0.5), rot(0.0, sx * 25.0, 0.0)), 0.08));
        }
        mops.push(sub(ff.ell(v(0.0, -1.35, -1.5), v(0.58, 0.8, 0.95), M3::ID), 0.1));
    }
    let mut mist = Field::from_ops(&mops, cfg.vox(0.185), 0.6);
    // crypt floor
    let mut g = Vec::new();
    let gz = hhh + 0.1;
    let slab = |x: f64, y: f64, ex: f64, ey: f64, yaw: f64, ty: f64, z: f64| {
        add(Cuboid(v(x, y, gz + z), v(ex, ey, 0.75), 0.18, rot(0.0, 0.0, yaw) * rot(0.0, ty, 0.0)), 0.0)
    };
    // the rising skeleton, bursting out waist-deep at the front left
    let sc = v(-10.8, -9.8, hhh + 3.2);
    let sr = rot(0.0, 0.0, 32.0) * rot(18.0, 0.0, 0.0); // leaning forward, face to the front
    for (i, a) in linspace(0.0, 2.0 * PI, 9).take(8).enumerate() {
        // slabs heaved up round it
        if i == 6 {
            continue;
        }
        g.push(slab(
            sc[0] + 4.6 * a.cos(),
            sc[1] + 4.6 * a.sin(),
            1.7 + 0.3 * (i % 2) as f64,
            1.5,
            a.to_degrees() + rng.uniform(-14.0, 14.0),
            -rng.uniform(18.0, 34.0),
            0.45,
        ));
    }
    g.push(add(Ellipsoid(v(sc[0], sc[1], hhh + 0.1), v(4.2, 4.2, 1.3), M3::ID), 0.4)); // churned earth
    let mut bone = ribcage_ops(cfg, sc, sr, 0.98, cfg.pick(0.36, 0.52), 0.0);
    let neck = Local { c: sc, r: sr, s: 0.98 }.p(v(0.0, 0.6, 4.4));
    let back = [thorax_spine(sc, sr, 0.98).as_slice(), &[neck]].concat();
    bone.extend(spine_ops(cfg, &back, sr * v(0.0, 1.0, 0.0), 0.75, 0.55, 0.62));
    let kr = rot(0.0, 0.0, 25.0) * rot(-22.0, 0.0, 0.0); // face thrown up toward the tyrant
    bone.extend(skull_ops(cfg, neck + v(0.0, -0.6, 1.9), kr, 1.08, 20.0, true).0);
    let (s0, s1) = (shoulder(sc, sr, 0.98, -1.0), shoulder(sc, sr, 0.98, 1.0));
    let w0 = v(sc[0] - 4.6, sc[1] - 2.9, hhh + 2.4); // right hand braced on a slab
    bone.extend(arm_ops(cfg, s0, (s0 + w0) / 2.0 + v(-1.7, 0.8, 0.9), w0, sr * v(-1.0, 0.0, 0.0), 0.52));
    bone.extend(hand(cfg, w0, v(-0.25, -1.0, -0.45), v(0.0, 0.0, -1.0), 0.95, 0.35));
    let e1 = s1 + v(2.6, -1.6, 0.6); // left arm flung up
    let w1 = e1 + v(0.9, -0.9, 4.0);
    bone.extend(arm_ops(cfg, s1, e1, w1, sr * v(1.0, 0.0, 0.0), 0.52));
    bone.extend(hand(cfg, w1, v(0.15, -0.2, 1.0), v(0.1, -1.0, 0.0), 0.95, 0.5));
    // two more hands clawing up
    for ([x, y], lean, pn, hh) in
        [([13.6, -9.4], v(-0.12, -0.2, 1.0), v(-0.5, -1.0, 0.0), 4.6), ([-14.2, 9.0], v(0.1, 0.15, 1.0), v(0.4, 1.0, 0.0), 4.0)]
    {
        let (a, d) = (v(x, y, hhh - 0.2), lean.unit());
        let w = a + d * hh;
        let lat = d.cross(pn).unit();
        for sx in [-1.0, 1.0] {
            bone.extend(vec![add(
                Cone(a + lat * sx * 0.62, w + lat * sx * 0.42, cfg.pick(0.46, 0.56), cfg.pick(0.42, 0.52)),
                0.1,
            )]);
        }
        bone.extend([vec![add(Sphere(w, 0.75), 0.2)], hand(cfg, w, d, pn, 1.15, 0.55)].into_iter().flatten().collect::<Vec<_>>());
        g.push(add(Ellipsoid(v(x, y, hhh), v(2.7, 2.6, 1.1), M3::ID), 0.3));
        for i in 0..5 {
            let q = 2.0 * PI * i as f64 / 5.0 + 0.4;
            g.push(slab(x + 2.7 * q.cos(), y + 2.7 * q.sin(), 1.15, 1.0, q.to_degrees(), -rng.uniform(18.0, 36.0), 0.25));
        }
    }
    // leaning headstone with a carved eye
    let tt = Local { c: v(13.2, 9.2, hhh), r: rot(0.0, 0.0, 38.0) * rot(-9.0, 7.0, 0.0), s: 1.0 };
    g.push(add(tt.cuboid(v(0.0, 0.0, 0.5), v(4.1, 1.9, 1.0), 0.2, M3::ID), 0.0));
    g.push(add(tt.cuboid(v(0.0, 0.0, 4.2), v(3.2, 0.95, 3.6), 0.2, M3::ID), 0.05));
    g.push(add(
        Func(
            move |p: V3| disc(&tt, p, 7.6, 3.2, 0.95),
            tt.p(v(0.0, 0.0, 7.6)) - V3::splat(5.0),
            tt.p(v(0.0, 0.0, 7.6)) + V3::splat(5.0),
        ),
        0.05,
    ));
    for sy in [-1.0, 1.0] {
        let y = sy * 0.95;
        let arc = |s: f64| {
            linspace(-2.2, 2.2, 9).map(|x| tt.p(v(x, y, 7.2 + s * 1.25 * (1.0 - (x / 2.2).powi(2))))).collect::<Vec<_>>()
        };
        let cw = cfg.pick(0.2, 0.32);
        for s in [-1.0, 1.0] {
            let q = arc(s);
            g.extend(q.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| sub(Cone(a, b, cw, cw), 0.03)).collect::<Vec<_>>());
        }
        g.push(sub(tt.sphere(v(0.0, y, 7.2), cfg.pick(0.55, 0.6)), 0.03));
        for [z, w] in [[4.9, 2.1], [3.8, 1.7], [2.7, 2.0]] {
            g.push(sub(tt.cone(v(-w, y, z), v(w, y, z), cw, cw), 0.03));
        }
    }
    g.push(sub(tt.cone(v(3.4, -1.4, 6.2), v(1.6, -1.2, 4.6), cfg.pick(0.24, 0.34), cfg.pick(0.24, 0.34)), 0.03));
    g.push(sub(tt.cuboid(v(-3.4, 0.0, 10.3), v(1.5, 2.0, 1.0), 0.1, rot(0.0, 35.0, 0.0)), 0.05));
    // skull, bones, rubble and creeping mist
    bone.extend(skull_ops(cfg, v(6.2, -15.6, hhh + 1.75), rot(0.0, 0.0, 28.0) * rot(-14.0, 10.0, 0.0), 0.95, 0.0, true).0);
    bone.extend(
        [
            bones::bone(cfg, v(1.0, -18.6, hhh + 0.6), v(-4.0, -16.4, hhh + 0.6), 0.5, 0.85),
            bones::bone(cfg, v(17.8, -1.6, hhh + 0.6), v(18.6, 3.6, hhh + 0.6), 0.5, 0.85),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>(),
    );
    bone.extend(bones::bone(cfg, v(-3.0, 18.4, hhh + 0.6), v(2.6, 17.4, hhh + 0.6), 0.5, 0.85));
    for _ in 0..26 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(12.0, r_top - 1.4));
        let s = rng.uniform(0.5, 0.95);
        g.push(add(
            Cuboid(
                v(r * a.cos(), r * a.sin(), hhh + 0.25),
                v(s, s * 0.8, s * 0.7),
                0.15,
                rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 90.0)),
            ),
            0.05,
        ));
    }
    for (a, l, tw) in
        [(0.1_f64, 9.5_f64, 0.9_f64), (1.5, 9.0, -0.8), (2.7, 10.5, 0.7), (3.9, 7.0, -0.7), (4.9, 11.0, 0.8), (5.6, 10.0, 0.6)]
    {
        // mist along the floor
        let p0 = v(bot[0] + 3.0 * a.cos(), bot[1] + 3.0 * a.sin(), hhh + 0.6);
        let p2 = p0 + v((a + tw).cos(), (a + tw).sin(), 0.0) * l;
        g.extend(bones::bezier_tube(p0, p0 + v(a.cos(), a.sin(), 0.0) * l * 0.6, p2, 1.5, cfg.pick(0.5, 0.6), 14, 0.5));
    }
    let mut ground = Field::from_ops(&g, cfg.vox(0.195), 0.5);
    let mut bones = Field::from_ops(&bone, cfg.vox(cfg.pick(0.137, 0.145)), 0.5);
    for (part, lim) in [(&mut ground, r_top), (&mut bones, r_top), (&mut mist, r_top), (&mut stalks, rr)] {
        // inside the base disc, nothing below its top
        part.floor(hhh - 0.8);
        part.within(lim - 0.2);
    }
    let head_top = f.surface_point(ll.p(CC), UP, 40.0).ok_or("no skull top")?[2] - hhh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let parts = vec![
        base,
        ground.to_solid()?,
        bones.to_solid()?,
        mist.to_solid()?,
        f.to_solid()?.difference(&hole),
        big.to_solid()?,
        stalks.to_solid()?,
    ];
    figure(Manifold::batch_union(&parts), &[("head_top", head_top)])
}
