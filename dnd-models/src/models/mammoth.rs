//! Mammoth (#1088), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old woolly bull that has
//! walked through a hunting party, trunk flung up to trumpet, one forefoot coming down through the hunters' sled and
//! their spears still standing in his coat.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common;
use crate::kits::common::arange;
use crate::kits::monster::num::{one_piece, sign};
use crate::kits::sculpt::{hull, ice_crystal};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Outward unit normals of field f at points P.
fn grad(f: &Field, p: V3) -> V3 {
    let e = 0.35;
    let g = M3::ID.0.map(|a| f.sample(p + a * e) - f.sample(p - a * e));
    let g = v(g[0], g[1], g[2]);
    g / (g.len() + 1e-9)
}

/// Points spread over the skin of f inside the box lo..hi, at least gap apart.
fn seeds(f: &Field, rng: &mut Rng, n: usize, lo: V3, hi: V3, gap: f64) -> Vec<V3> {
    let mut pp = f.near_surface(0.6 * f.h);
    pp.retain(|p| (0..3).all(|i| p[i] > lo[i] && p[i] < hi[i]));
    let mut keep: Vec<V3> = Vec::new();
    for i in rng.permutation(pp.len()).into_iter().take(n * 30) {
        if keep.iter().all(|&k| (k - pp[i]).dot(k - pp[i]) > gap * gap) {
            keep.push(pp[i]);
            if keep.len() >= n {
                break;
            }
        }
    }
    keep
}

/// Guard-hair locks from the skin points pp. lie(p): direction of the hair; length, r: of each lock.
///
/// Each lock is walked down the skin; it is pushed back out to its own height over the skin at every step, and once
/// the skin turns under it, it hangs.
#[allow(clippy::too_many_arguments)]
fn locks(
    cfg: &Cfg,
    f: &Field,
    pp: &[V3],
    lie: &impl Fn(V3) -> V3,
    length: &[f64],
    r: &[f64],
    rng: &mut Rng,
    floor: impl Fn(V3) -> f64,
) -> Vec<Op> {
    const STEPS: usize = 9;
    let tip = cfg.pick(0.35, 0.52);
    let mut ops = Vec::new();
    for ((&start, &length), &r) in pp.iter().zip(length).zip(r) {
        let mut path = vec![start - grad(f, start) * 0.35];
        let mut q = start;
        let bend = rng.normal3(0.0, 1.0) * 0.16;
        for i in 0..STEPS {
            let t = (i + 1) as f64 / STEPS as f64;
            let n = grad(f, q);
            let mut d = lie(q) + bend * (1.0 + t);
            if f.sample(q) < 1.2 && n[2] > -0.45 {
                d = d - n * d.dot(n);
            }
            q = q + d / (d.len() + 1e-9) * (length / STEPS as f64);
            let s = f.sample(q);
            let want = r * (0.15 + 0.75 * t);
            let n = grad(f, q);
            let fix = if s < want {
                want - s
            } else if s < 1.0 && n[2] > -0.3 {
                0.6 * (want - s)
            } else {
                0.0
            };
            q = q + n * fix;
            path.push(q);
        }
        let w = linspace(0.0, 1.0, STEPS + 1)
            .map(|t| (r * interp(t, &[0.0, 0.25, 0.6, 1.0], &[0.8, 1.0, 0.72, 0.2])).max(tip))
            .collect::<Vec<_>>();
        let n = path.iter().position(|&p| p[2] < floor(p)).unwrap_or(path.len()).max(3);
        ops.push(add(Tube::new(&path[..n], &w[w.len() - n..], true), 0.1));
    }
    ops
}

/// Fine hair over the locks: grooves drawn out along the vertical, fading on bare skin.
fn strands(cfg: &Cfg, f: &mut Field, seed: u64, quiet: &[(V3, V3, f64)]) {
    if cfg.fdm {
        return;
    }
    let (a, b) = (Noise3::with_size(1.0, seed, 96), Noise3::with_size(1.0, seed + 9, 96));
    f.ripple(0.7, |p| {
        let V3([x, y, z]) = p;
        let y = y - 0.25 * z;
        let d = 0.17 * (1.0 - a.at(v(x / 0.85, y / 0.85, z / 7.0)).abs() / 0.4).clamp(0.0, 1.0)
            + 0.03 * b.at(v(x / 0.5, y / 0.5, z / 5.0))
            - 0.06;
        d * (1.0 - 0.75 * common::capsule_weight(p, quiet))
    });
}

/// Returns (skin, details after the coat).
fn head(cfg: &Cfg, ll: &Local) -> (Vec<Op>, Vec<Op>) {
    let (mut mm, mut dd) = (Vec::new(), Vec::new());
    mm.push(add(ll.ell(v(0.0, 0.3, 0.6), v(4.3, 4.3, 4.6), M3::ID), 1.5)); // skull
    mm.push(add(ll.ell(v(0.0, 0.9, 4.6), v(3.0, 3.1, 3.4), M3::ID), 1.6)); // crown
    mm.push(add(ll.ell(v(0.0, -2.2, -1.8), v(3.1, 2.9, 4.2), rot(-10.0, 0.0, 0.0)), 1.4)); // face
    mm.push(add(ll.ell(v(0.0, 0.2, -4.2), v(2.3, 2.8, 2.2), M3::ID), 1.2)); // jaw
    mm.push(add(ll.cone(v(0.0, -1.2, -5.0), v(0.0, -3.2, -6.4), 1.3, 0.65), 0.6)); // lower lip
    for sg in [-1.0, 1.0] {
        mm.push(add(ll.ell(v(sg * 2.5, -3.1, 1.3), v(1.3, 1.2, 0.95), rot(0.0, sg * 14.0, 0.0)), 0.7)); // brow
        mm.push(add(ll.cone(v(sg * 1.9, -2.2, -2.6), v(sg * 2.7, -4.6, -5.2), 1.75, 1.55), 0.7)); // tusk sheath
        // ear: a small thick leaf lying back along the neck
        let rrr = rot(8.0, sg * 16.0, sg * 28.0);
        let e = v(sg * 5.0, 1.0, -0.2);
        dd.push(add(ll.ell(e, v(cfg.pick(0.8, 1.0), 2.1, 3.0), rrr), 0.35));
        dd.push(sub(
            ll.ell(e + v(sg * cfg.pick(0.9, 1.25), -0.3, 0.1), v(0.62, cfg.pick(1.25, 1.1), cfg.pick(2.1, 1.8)), rrr),
            0.25,
        ));
        let e = v(sg * 3.05, -3.0, 0.15);
        // out of the head, along the eye
        let (o, tg) = (v(sg * 0.75, -0.66, 0.0).unit(), v(sg * 0.66, 0.75, 0.0).unit());
        dd.push(add(ll.sphere(e, 1.0), 0.5));
        dd.push(add(ll.sphere(e + o * 0.42, 0.92), 0.0));
        dd.push(sub(ll.sphere(e + o * 1.4, 0.3), 0.04));
        for [zz, rr] in [[0.72, 0.3], [-0.72, 0.25]] {
            // upper and lower lid
            let qq = linspace(-1.5, 1.5, 11)
                .map(|b| ll.p(e + tg * 1.05 * b.sin() + o * (0.12 + 0.72 * b.cos()) + v(0.0, 0.0, zz * b.cos())))
                .collect::<Vec<_>>();
            dd.push(add(Tube::new(&qq, &vec![rr; qq.len()], false), 0.06));
        }
        let ww = spline(
            &[
                v(sg * 2.4, -3.6, -4.2),
                v(sg * 3.7, -5.9, -7.4),
                v(sg * 5.7, -8.2, -9.6),
                v(sg * 7.0, -10.6, -9.6),
                v(sg * 6.6, -12.2, -7.2),
                v(sg * 5.2, -12.4, -4.4),
            ],
            9,
        );
        let ridge = |t: f64| if t < 0.75 { 0.045 * (t * 95.0).sin() } else { 0.0 };
        let r = linspace(0.0, 1.0, ww.len()).map(|t| 1.22 * (1.0 - t.powf(2.2)) + cfg.pick(0.36, 0.54) * t.powf(2.2) + ridge(t));
        let r = r.collect::<Vec<_>>();
        for q in common::tube_chunks(&ww.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), &r, 12, true) {
            dd.push(add(q, 0.06));
        }
    }
    let tt = spline(
        &[
            v(0.0, -2.6, -1.0),
            v(0.0, -4.9, -3.8),
            v(0.2, -7.4, -5.0),
            v(0.6, -9.9, -3.0),
            v(0.7, -10.4, 1.0),
            v(0.4, -10.0, 4.6),
            v(0.1, -11.3, 7.4),
            v(0.0, -13.0, 8.3),
        ],
        24,
    );
    let r = linspace(0.0, 1.0, tt.len()).zip(common::arclen(&tt)).map(|(t, s)| {
        let r = interp(t, &[0.0, 0.2, 0.5, 0.9, 1.0], &[2.5, 2.1, 1.55, 1.02, 1.12]);
        r + 0.05 - 0.24 * (s * 2.0 * PI / cfg.pick(1.15, 1.5)).sin().clamp(0.0, 1.0).powi(4) * ((t - 0.12) / 0.1).clamp(0.0, 1.0)
    });
    let r = r.collect::<Vec<_>>();
    let pp = tt.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>();
    for q in common::tube_chunks(&pp, &r, 20, true) {
        dd.push(add(q, 0.12));
    }
    // nostrils and the two fingers of the tip
    let (e, d) = (pp[pp.len() - 1], (pp[pp.len() - 1] - pp[pp.len() - 6]).unit());
    let (u, vv, w) = frame(d, UP);
    let up = if vv[2] > 0.0 { vv } else { -vv };
    dd.push(add(Cone(e + up * 0.6, e + up * 0.85 + d * 1.6, 0.62, cfg.pick(0.42, 0.55)), 0.25));
    dd.push(add(Cone(e - up * 0.6, e - up * 0.7 + d * 1.2, 0.6, cfg.pick(0.42, 0.55)), 0.25));
    for sg in [-1.0, 1.0] {
        dd.push(sub(Ellipsoid(e + d * 1.15 + u * sg * 0.4, v(0.27, 0.36, 0.75), M3([u, vv, w])), 0.05));
    }
    (mm, dd)
}

/// Pillar leg through joints J with radii r; the last joint is the ankle over a broad nailed foot.
fn leg(jt: &[V3], r: &[f64], belly: impl Prim + 'static, yaw: f64) -> (Vec<Op>, Vec<Op>) {
    let mut mm = vec![add(belly, 1.6)];
    mm.extend((0..jt.len() - 1).map(|i| add(Cone(jt[i], jt[i + 1], r[i], r[i + 1]), 0.9)));
    let (f, q) = (jt[jt.len() - 1], r[r.len() - 1]);
    mm.push(add(Ellipsoid(f + v(0.0, 0.0, -0.55), v(q * 1.22, q * 1.25, 1.35), M3::ID), 0.6));
    let mut nn = Vec::new();
    for t in [-64.0, -32.0, 0.0, 32.0, 64.0] {
        let a = (t + yaw).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let (u, side, w) = frame(d, UP);
        nn.push(add(Ellipsoid(f + d * q * 1.12 + v(0.0, 0.0, -0.85), v(0.62, 0.55, 0.78), M3([u, side, w])), 0.1));
    }
    (mm, nn)
}

/// Hunter's spear standing in the hide at tip, shaft along d, lashed, snapped or with a butt.
fn spear(cfg: &Cfg, tip: V3, d: V3, ll: f64, broken: bool) -> Vec<Op> {
    let d = d.unit();
    let (u, side, w) = frame(d, UP);
    let e = tip + d * ll;
    let r = cfg.pick(0.48, 0.56);
    let mut ops = vec![add(Cone(tip - d * 1.6, e, r, r), 0.08)];
    for s in [0.9, 1.5, 2.1] {
        // sinew lashing
        ops.push(add(Cone(tip + d * s, tip + d * (s + 0.12), r + 0.2, r + 0.2), 0.04));
    }
    if broken {
        ops.push(add(Cone(e - d * 0.4, e + d * 1.0 + u * 0.3, r * 0.95, cfg.pick(0.32, 0.5)), 0.05));
        ops.push(sub(Ellipsoid(e + d * 0.7 - u * 0.75, v(0.6, 0.6, 1.0), M3([u, side, w])), 0.05));
    }
    ops
}

/// A small wooden sled snapped in two under the forefoot at c; the halves tip up on either side of it.
fn sled(cfg: &Cfg, c: V3, yaw: f64, hh: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let r = cfg.pick(0.5, 0.6);
    for (sg, tilt, twist, n) in [(1.0, 20.0, 8.0, 3), (-1.0, 15.0, -10.0, 2)] {
        let rr = rot(0.0, 0.0, yaw + twist) * rot(0.0, -sg * tilt, 0.0);
        let ll = Local { c: v(c[0], c[1], hh + 0.5), r: rr, s: 1.0 };
        let ln = if sg > 0.0 { 8.6 } else { 5.6 };
        for y in [-2.3, 2.3] {
            let mut ww = vec![v(sg * 0.8, y, 0.0), v(sg * ln * 0.5, y, 0.05), v(sg * ln * 0.85, y, 0.3)];
            if sg > 0.0 {
                // the curled front
                ww.push(v(ln + 0.9, y, 1.7));
                ww.push(v(ln + 0.5, y, 3.1));
            } else {
                ww.push(v(-ln, y, 0.4));
            }
            let qq = spline(&ww, 6).into_iter().map(|p| ll.p(p)).collect::<Vec<_>>();
            ops.push(add(Tube::new(&qq, &vec![r; qq.len()], false), 0.08));
            for i in 0..n {
                let x = sg * (2.6 + i as f64 * 2.2);
                if x.abs() < ln {
                    ops.push(add(ll.cone(v(x, y, 0.0), v(x, y, 1.25), 0.45, 0.45), 0.08));
                }
            }
        }
        for i in 0..n {
            let x = sg * (2.6 + i as f64 * 2.2);
            ops.push(add(
                ll.cuboid(
                    v(x, 0.25 * (-1.0_f64).powf(i as f64), 1.35),
                    v(0.85, 3.2, cfg.pick(0.38, 0.52)),
                    0.12,
                    rot(0.0, 0.0, 4.0 * (-1.0_f64).powf(i as f64)),
                ),
                0.04,
            ));
            for y in [-2.3, 2.3] {
                ops.push(add(ll.sphere(v(x, y, 1.72), cfg.pick(0.32, 0.42)), 0.04));
            }
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1088;
    let diam = 50.0;
    let (rrr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(0.16);
    let gg = 0.6; // snow level over the base top
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + gg + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 38.0), h);
    // body
    let (mut ops, mut nails) = (Vec::new(), Vec::new());
    ops.push(add(Ellipsoid(vv(0.0, 11.0, 14.6), v(5.7, 5.8, 6.4), M3::ID), 0.0)); // hips
    ops.push(add(Ellipsoid(vv(0.0, 5.0, 14.9), v(6.7, 8.6, 7.0), M3::ID), 2.0)); // barrel
    ops.push(add(Ellipsoid(vv(0.0, 0.2, 17.2), v(6.1, 6.0, 7.2), M3::ID), 2.0)); // shoulders
    ops.push(add(Ellipsoid(vv(0.0, 1.2, 21.6), v(3.7, 4.8, 3.9), M3::ID), 2.2)); // hump
    ops.push(add(Cone(vv(0.0, -1.0, 19.0), vv(0.3, -6.0, 20.0), 5.0, 3.9), 1.6)); // neck
    let sl = 2.0; // the sled lifts the left forefoot
    for (jt, r, belly, yaw) in [
        (
            vec![vv(4.0, -2.4, 13.0), vv(5.0, -4.8, 8.6), vv(5.3, -6.6, 5.0), vv(5.4, -7.4, sl + 1.7)],
            vec![3.1, 2.7, 2.2, 2.3],
            Ellipsoid(vv(4.0, -1.6, 14.0), v(2.6, 3.6, 5.0), rot(-14.0, 0.0, 0.0)),
            8.0,
        ),
        (
            vec![vv(-4.0, 0.2, 13.0), vv(-4.6, 0.6, 8.0), vv(-4.6, 1.6, 4.2), vv(-4.7, 1.6, 1.9)],
            vec![3.1, 2.7, 2.2, 2.35],
            Ellipsoid(vv(-4.0, 0.2, 14.0), v(2.6, 3.6, 5.0), rot(6.0, 0.0, 0.0)),
            -8.0,
        ),
        (
            vec![vv(3.4, 11.6, 12.4), vv(4.4, 11.0, 7.6), vv(4.4, 13.6, 4.2), vv(4.5, 13.4, 1.9)],
            vec![3.5, 2.8, 2.1, 2.25],
            Ellipsoid(vv(3.4, 11.4, 12.8), v(2.8, 4.2, 5.2), rot(8.0, 0.0, 0.0)),
            6.0,
        ),
        (
            vec![vv(-3.4, 9.8, 12.4), vv(-4.4, 7.6, 7.6), vv(-4.4, 9.0, 4.2), vv(-4.5, 8.4, 1.9)],
            vec![3.5, 2.8, 2.1, 2.25],
            Ellipsoid(vv(-3.4, 10.2, 12.8), v(2.8, 4.2, 5.2), rot(-8.0, 0.0, 0.0)),
            -6.0,
        ),
    ] {
        let (mm, nn) = leg(&jt, &r, belly, yaw);
        ops.extend(mm);
        nails.extend(nn);
    }
    let hr = rot(-10.0, 0.0, 0.0) * rot(0.0, 4.0, 10.0); // chin up, turned a little to its left
    let ll = Local { c: vv(0.3, -7.8, 21.0), r: hr, s: 1.0 };
    let (mm, hhh) = head(cfg, &ll);
    let tail = spline(&[vv(0.0, 15.6, 17.0), vv(0.4, 17.6, 15.6), vv(1.0, 18.4, 12.6), vv(1.6, 18.6, 9.6)], 6);
    ops.push(add(Tube::new(&tail, &linspace(1.1, 0.75, tail.len()).collect::<Vec<_>>(), false), 0.7));
    ops.extend(mm);
    f.apply_ops(&ops);
    let head_top = ll.p(v(0.0, 0.9, 8.3))[2] - hh;
    // coat: locks laid from a copy of the bare skin
    let lie = |p: V3| {
        let q = ll.r.inv(p - ll.c);
        if q.len() < 8.8 && p[1] < -4.0 {
            return ll.r * v(0.06 * q[0], 0.12, -1.0);
        }
        let back = if p[1] > -3.0 { ((p[2] - (hh + 18.0)) / 4.0).clamp(0.0, 1.0) } else { 0.0 };
        v(0.45 * back * sign(p[0]), 0.22 + 0.9 * back, -1.0)
    };
    // clear of the nails, and of the sled
    let hem = |z: f64| move |p: V3| hh + gg + z + if p[0] > 0.0 && p[1] < -2.5 { 2.0 } else { 0.0 };
    let ww = cfg.pick(1.0, 1.25);
    let mut sets = vec![
        (seeds(&f, &mut rng, 330, vv(-9.0, -5.0, 10.5), vv(9.0, 17.5, 27.0), 1.35 * ww), [4.0, 6.5], 0.72, hem(4.2)), // body
        (seeds(&f, &mut rng, 120, vv(-9.0, -5.0, 9.2), vv(9.0, 17.0, 14.0), 1.1 * ww), [5.0, 7.5], 0.75, hem(4.0)),   // skirt
        (seeds(&f, &mut rng, 150, vv(-9.0, -11.0, 4.6), vv(9.0, 18.0, 10.5), 1.2 * ww), [2.4, 4.0], 0.62, hem(2.7)),  // legs
    ];
    // head: crown, cheeks and throat
    let mut pp = seeds(&f, &mut rng, 260, vv(-6.5, -14.0, 14.0), vv(6.5, -4.0, 32.0), 1.05 * ww);
    pp.retain(|&p| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c);
        let bare = y < -1.7 && z < 3.2 && x.abs() < 4.4;
        let ear = x.abs() > 2.6 && (y - 1.0).abs() < 2.6 && z > -4.0 && z < 4.4;
        !bare && !ear
    });
    sets.push((pp, [2.6, 4.2], 0.55, hem(9.0)));
    let mut coat = Vec::new();
    for (mut pp, [l0, l1], r, fl) in sets {
        pp.retain(|&p| {
            let V3([x, y, z]) = ll.r.inv(p - ll.c); // keep the ears clear
            !(x.abs() > 2.6 && (y - 1.0).abs() < 2.4 && (z - 0.8).abs() < 3.6)
        });
        let long = rng.uniforms(l0, l1, pp.len());
        let thick = rng.uniforms(0.85, 1.15, pp.len()).into_iter().map(|q| r * ww * q).collect::<Vec<_>>();
        coat.extend(locks(cfg, &f, &pp, &lie, &long, &thick, &mut rng, fl));
    }
    let e = tail[tail.len() - 1];
    for i in 0..9 {
        // tail tuft
        let a = 2.0 * PI * i as f64 / 9.0;
        let o = v(a.cos(), a.sin(), 0.0);
        coat.push(add(
            Tube::new(
                &spline(
                    &[
                        tail[tail.len() - 4] + o * 0.3,
                        e + o * 0.75 - v(0.0, 0.0, 0.8),
                        e + o * 0.45 - v(0.0, 0.0, 2.6 + 0.6 * (i % 3) as f64),
                    ],
                    5,
                ),
                &(0..11).map(|i| interp(i as f64, &[0.0, 5.0, 10.0], &[0.35, 0.6, cfg.pick(0.34, 0.52)])).collect::<Vec<_>>(),
                true,
            ),
            0.08,
        ));
    }
    let spear_at =
        vec![(vv(1.6, 3.4, 20.5), v(0.62, 0.25, 0.75), 7.6, true), (vv(2.0, 9.6, 17.0), v(0.85, 0.45, 0.55), 5.6, true)];
    let mut shafts = Vec::new();
    for (o, d, ln, br) in spear_at.iter().copied() {
        let p = f.surface_point(o, d, 9.0).ok_or("no skin where the spear belongs")?;
        shafts.extend(spear(cfg, p, d, ln, br));
    }
    f.apply_ops(&coat);
    let quiet = vec![(ll.p(v(0.0, -3.0, 0.4)), ll.p(v(0.0, -4.6, -4.0)), 2.9)];
    strands(cfg, &mut f, seed, &quiet);
    nails.extend(hhh);
    nails.extend(shafts);
    f.apply_ops(&nails);
    // ground
    let mut gnd = Vec::new();
    gnd.extend(sled(cfg, vv(5.6, -7.2, 0.0), -28.0, hh + gg));
    let nz = Arc::new(Noise3::new(1.0, seed + 3));
    let crag = move |p: V3| 0.16 * nz.at(p * 0.8) + 0.05 * nz.at(p * 2.4);
    for [x, y, rr, zt] in [[-14.2, -6.5, 3.6, 3.4], [-17.4, -2.6, 2.4, 2.1], [13.4, 13.4, 3.0, 2.7], [-9.6, -16.6, 1.9, 1.7]] {
        let mut ns = vec![v(0.0, 0.0, 1.0) + rng.normal3(0.0, 1.0) * 0.2];
        let turn = rng.uniform(0.0, 1.0);
        ns.extend(arange(0.0, 6.2, 0.9).map(|a| v((a + turn).cos(), (a + turn).sin(), rng.uniform(0.1, 0.7))));
        let dists = std::iter::once(zt).chain((1..ns.len()).map(|_| rr * rng.uniform(0.85, 1.1))).collect::<Vec<_>>();
        gnd.push(add(Displace(hull(v(x, y, hh), &ns, &dists, rr * 2.0), crag.clone(), 0.25), 0.12));
    }
    for (i, [x, y, dx, dy, ln, r]) in [
        [-14.6, 8.4, -0.18, 0.05, 9.5, 1.6],
        [-16.8, 5.4, -0.32, -0.15, 6.5, 1.3],
        [-13.6, 11.8, -0.1, 0.35, 6.0, 1.25],
        [-17.4, 9.2, -0.45, 0.15, 4.8, 1.1],
    ]
    .into_iter()
    .enumerate()
    {
        gnd.push(add(ice_crystal(cfg, v(x, y, hh + 0.3), v(dx, dy, 1.0), ln, r, 0.4 + i as f64), 0.05));
    }
    let (a, b) = (vv(-13.6, -13.4, 1.2), vv(0.6, -17.6, 1.0)); // a dropped spear with a flint head
    let d = (b - a).unit();
    gnd.push(add(Cone(a, b, cfg.pick(0.5, 0.58), cfg.pick(0.5, 0.58)), 0.05));
    let s = d.cross(v(0.0, 0.0, 1.0));
    gnd.push(add(Ellipsoid(b + d * 1.5 + v(0.0, 0.0, 0.1), v(0.95, cfg.pick(0.5, 0.62), 2.1), M3([s, d.cross(s), d])), 0.05));
    for t in [0.4, 0.9, 1.4] {
        gnd.push(add(Cone(b - d * t, b - d * (t + 0.12), 0.72, 0.72), 0.04));
    }
    f.apply_ops(&gnd);
    let (n2, n3) = (Noise2::new(7.0, seed + 5), Noise2::new(2.2, seed + 6));
    let feet = [[-4.7, 1.6], [4.5, 13.4], [-4.5, 8.4]];
    let prints = [[-9.4, -10.6], [-1.6, -13.2], [12.6, 4.4], [11.0, -0.6]]; // hunters' boot prints, leaving in a hurry
    let snow = move |p: V3| {
        let mut vvv = 0.3 + 0.8 * n2.at(p[0], p[1]) + 0.15 * n3.at(p[0], p[1]);
        for [x, y] in feet {
            vvv = vvv + 0.35 * (-(((p[0] - x).hypot(p[1] - y) - 4.2) / 1.2).powi(2)).exp();
        }
        for [x, y, r, w] in [[-14.0, -5.0, 5.0, 0.7], [-15.0, 8.0, 5.0, 0.6], [13.0, 13.0, 5.0, 0.6], [13.0, -12.0, 4.0, 0.4]] {
            vvv = vvv + w * (-((p[0] - x).powi(2) + (p[1] - y).powi(2)) / (r * r)).exp();
        }
        let q = vvv.clamp(0.0, 1.0);
        let mut t = 0.45 + 1.15 * (1.0 - (1.0 - q).powi(2)).sqrt() * (1.0 + 0.12 * n3.at(p[0], p[1]));
        for (i, [x, y]) in prints.iter().enumerate() {
            let (c, s) = ((0.5 + 0.3 * i as f64).cos(), (0.5 + 0.3 * i as f64).sin());
            let (u, w) = ((p[0] - x) * c + (p[1] - y) * s, -(p[0] - x) * s + (p[1] - y) * c);
            t = t - 0.55 * ((1.0 - ((u / 0.8).powi(2) + (w / 1.5).powi(2)).sqrt()) / 0.35).clamp(0.0, 1.0);
        }
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        (p[2] - hh - t + 2.4 * ((r - r_top + 3.4) / 3.0).clamp(0.0, 1.0).powi(2)) * 0.8
    };
    f.add(Func(snow, v(-rrr, -rrr, hh - 0.8), v(rrr, rrr, hh + 2.6)), 0.4);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let man = f.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(one_piece(base.union(&man))?, &[("head_top", head_top)])
}
