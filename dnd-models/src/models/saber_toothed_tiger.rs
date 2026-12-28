//! Saber-Toothed Tiger, Large, 50 mm base: a Smilodon that has climbed onto the skull of a mammoth and roars over it.
use crate::bases::{Style, base_dims, bevel_base};
use crate::geom::{M3, V3, basis, linspace, rot, v};
use crate::kits::fur::paw_ops;
use crate::kits::fur::{LockFur, fur_pass};
use crate::kits::human::Pchip;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::yokai::lay;
use crate::kits::monster::{nemean_lion, yokai};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(1.5, -11.9, 27.6), r: rot(-4.0, 5.0, 30.0), s: 1.0 });
const JAW: f64 = 64.0;
fn jaw(q: V3) -> V3 {
    let piv = v(0.0, 0.5, -1.5);
    piv + rot(JAW, 0.0, 0.0) * ((q) - piv)
}

/// Upper canine: a flat, lens-shaped blade swept back in an even curve down to a point.
fn saber(cfg: &Cfg, ll: &Local, sx: f64) -> impl Prim + 'static {
    let z = [-8.6, -7.6, -6.0, -4.0, -2.4, -1.0];
    let yc = Pchip::new(z.to_vec(), vec![-5.05, -5.72, -6.35, -6.65, -6.6, -6.35]);
    let w = Pchip::new(z.to_vec(), vec![cfg.pick(0.2, 0.5), 0.56, 0.82, 0.98, 1.02, 0.95]);
    let t = Pchip::new(z.to_vec(), vec![cfg.pick(0.2, 0.5), cfg.pick(0.38, 0.55), 0.55, 0.6, 0.62, 0.6]);
    let (o, m) = (ll.c, ll.r);
    let fn_ = move |p: V3| {
        let V3([x, y, q]) = m.inv(p - o);
        let c = q.clamp(z[0], z[5]);
        let (t, w) = (t.at(c), w.at(c));
        let (a, b, dz) = ((x - sx * (1.15 + 0.02 * (c + 1.0))) / t, (y - yc.at(c)) / w, q - c);
        let k0 = (a * a + b * b).sqrt();
        let k1 = ((a / t).powi(2) + (b / w).powi(2)).sqrt() + 1e-06;
        let e = if k0 < 0.2 { (k0 - 1.0) * t.min(w) } else { k0 * (k0 - 1.0) / k1 };
        (if dz.abs() > 0.0 { ((e + 0.2).max(0.0).powi(2) + dz * dz).sqrt() - 0.2 } else { e }) * 0.85
    };
    let (a, b) = (ll.p(v(sx * 1.15, -5.0, -9.0)), ll.p(v(sx * 1.15, -6.4, -0.8)));
    Func(fn_, a.min(b) - V3::splat(1.6), a.max(b) + V3::splat(1.6))
}

/// Head in millimetres in its own frame: -Y forward, x > 0 its left.
fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &*HD;
    let rj = rot(JAW, 0.0, 0.0);
    let jt = |c: V3, r: V3, rr: Option<M3>| ll.ell(jaw(c), r, rr.map_or(rj, |rr| rj * rr));
    let lim = |pts: &[V3], rs: &[f64], n: usize| limb(&pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), rs, n);
    let jl = |pts: &[V3], rs: &[f64], n: usize| limb(&pts.iter().copied().map(|p| ll.p(jaw(p))).collect::<Vec<_>>(), rs, n);
    let mut ops = vec![
        add(ll.ell(v(0.0, 1.2, 0.5), v(2.9, 3.6, 2.7), M3::ID), 0.0),
        add(ll.ell(v(0.0, 3.2, 2.3), v(0.9, 2.4, 1.1), M3::ID), 0.9),
        add(ll.ell(v(0.0, -1.7, 1.2), v(2.3, 2.3, 1.5), M3::ID), 0.9),
        add(ll.ell(v(0.0, -4.4, -0.05), v(1.9, 3.0, 1.5), M3::ID), 0.9),
        add(ll.ell(v(0.0, -4.7, 0.95), v(1.05, 2.9, 0.85), M3::ID), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        // cheek bone jaw muscle whisker pad brow
        ops.push(add(ll.ell(v(sx * 2.0, -0.7, -0.2), v(1.1, 2.6, 1.0), rot(0.0, 0.0, sx * 12.0)), 1.1));
        ops.push(add(ll.ell(v(sx * 2.3, 1.4, -1.0), v(1.45, 2.1, 2.2), M3::ID), 1.0));
        ops.push(add(ll.ell(v(sx * 1.15, -6.1, -0.6), v(1.2, 1.5, 1.2), M3::ID), 0.45));
        ops.push(add(
            lim(&[v(sx * 0.55, -3.7, 1.75), v(sx * 1.6, -3.1, 1.95), v(sx * 2.6, -1.8, 1.5)], &[0.42, 0.5, 0.35], 4),
            0.6,
        ));
    }
    // lower jaw
    ops.push(add(jl(&[v(0.0, 0.4, -2.2), v(0.0, -2.0, -2.9)], &[1.9, 1.3], 4), 0.8));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            jl(&[v(sx * 2.0, 0.6, -1.7), v(sx * 1.65, -2.2, -2.7), v(sx * 1.1, -5.2, -2.85)], &[1.35, 0.95, 0.85], 4),
            0.5,
        ));
    }
    ops.push(add(jt(v(0.0, -5.7, -2.9), v(1.35, 1.1, 1.15), None), 0.5));
    ops.push(add(jt(v(0.0, -3.2, -3.2), v(1.4, 2.7, 0.75), None), 0.4));
    f.apply_ops(&ops);
    fur_pass::<LockFur, _>(
        f,
        &[],
        &LockFur::new(cfg, Vec::new(), ll.r * v(0.0, 1.0, -0.25), 0.62, 1.7, 0.13, 71),
        &[
            (ll.p(v(0.0, -3.6, 0.0)), ll.p(v(0.0, -7.0, 0.0)), 2.3),
            (ll.p(jaw(v(0.0, -3.0, -2.4))), ll.p(jaw(v(0.0, -6.0, -2.4))), 1.7),
        ],
        0.5,
    );
    // mouth: hollow the roof and the floor, leaving the gums standing
    f.sub(ll.ell(v(0.0, -3.6, -2.05), v(1.25, 2.9, 0.95), M3::ID), 0.3);
    f.sub(jt(v(0.0, -3.1, -1.75), v(0.95, 2.6, 0.75), None), 0.3);
    f.sub(ll.ell(v(0.0, -1.8, -2.9), v(1.3, 1.5, 1.5), M3::ID), 0.4);
    for sx in [-1.0, 1.0] {
        // the cheek stretched from lip to lip
        f.add(
            lim(&[v(sx * 2.05, -1.9, -1.35), v(sx * 2.1, -1.05, -2.4), jaw(v(sx * 1.95, -1.6, -2.0))], &[0.42, 0.5, 0.42], 4),
            0.35,
        );
        // upper lip
        f.add(
            lim(
                &[
                    v(sx * 1.85, -2.0, -1.4),
                    v(sx * 1.65, -4.2, -1.4),
                    v(sx * 1.45, -6.0, -1.6),
                    v(sx * 0.6, -7.2, -1.35),
                    v(0.0, -7.35, -1.0),
                ],
                &[0.4, 0.42, 0.5, 0.42, 0.32],
                4,
            ),
            0.16,
        );
        f.add(
            jl(
                &[v(sx * 1.85, -1.8, -2.0), v(sx * 1.45, -3.6, -2.15), v(sx * 1.1, -5.6, -2.15), v(0.0, -6.5, -2.2)],
                &[0.38, 0.36, 0.38, 0.34],
                4,
            ),
            0.14,
        );
    }
    // tongue
    f.add(
        jl(&[v(0.0, 0.0, -2.3), v(0.0, -2.4, -2.0), v(0.0, -4.2, -1.7), v(0.0, -5.2, -1.15)], &[0.85, 0.85, 0.75, 0.5], 4),
        0.12,
    );
    if !cfg.fdm {
        f.sub(jl(&[v(0.0, -1.8, -1.1), v(0.0, -4.4, -0.95)], &[0.12, 0.12], 4), 0.2);
    }
    // nose
    f.add(ll.ell(v(0.0, -7.35, 0.35), v(0.85, 0.6, 0.55), M3::ID), 0.18);
    f.add(lim(&[v(-0.75, -7.3, 0.55), v(0.0, -7.55, 0.72), v(0.75, -7.3, 0.55)], &[0.25, 0.28, 0.25], 4), 0.12);
    for sx in [-1.0, 1.0] {
        f.sub(lim(&[v(sx * 0.32, -8.0, 0.3), v(sx * 0.78, -7.75, 0.18)], &[0.2, 0.15], 2), 0.06);
    }
    f.sub(lim(&[v(0.0, -8.05, 0.0), v(0.0, -7.75, -1.0)], &[0.1, 0.1], 2), 0.1);
    // wrinkles of the snarl, over the bridge and down beside the nose
    if !cfg.fdm {
        for i in 0..4 {
            let y = -3.9 - 0.62 * i as f64;
            let pts = linspace(-68.0, 68.0, 11)
                .map(f64::to_radians)
                .map(|a| {
                    f.surface_point(
                        ll.p(v(0.0, y + 0.5, 0.0)),
                        ll.r * v(a.sin(), -0.25 - 0.3 * a.sin().abs(), a.cos()).unit(),
                        4.0,
                    )
                })
                .collect::<Vec<_>>();
            f.sub(limb(&pts.into_iter().flatten().collect::<Vec<_>>(), &vec![0.13; 2], 2), 0.2);
        }
    }
    // eyes
    for sx in [-1.0, 1.0] {
        f.sub(ll.ell(v(sx * 1.62, -3.35, 1.05), v(0.95, 0.7, 0.62), rot(0.0, sx * -20.0, sx * 28.0)), 0.2);
        let e = v(sx * 1.5, -3.0, 1.0);
        f.add(ll.sphere(e, 0.7), 0.04);
        let (o, ii) = (v(sx * 2.25, -2.75, 1.25), v(sx * 0.8, -3.75, 0.75));
        f.add(lim(&[ii, v(sx * 1.5, -3.62, 1.55), o], &[0.2, 0.26, 0.22], 4), 0.08); // lids
        f.add(lim(&[ii, v(sx * 1.7, -3.6, 0.42), o], &[0.18, 0.2, 0.18], 4), 0.08);
        if !cfg.fdm {
            f.sub(ll.sphere(e + v(sx * 0.4, -1.0, 0.02).unit() * 0.76, 0.19), 0.03);
        }
    }
    // teeth
    for sx in [-1.0, 1.0] {
        f.add(saber(cfg, ll, sx), 0.05);
        f.add(ll.ell(v(sx * 1.18, -6.3, -1.55), v(0.85, 1.15, 0.75), M3::ID), 0.12); // gum
        f.add(jl(&[v(sx * 0.95, -5.75, -2.2), v(sx * 0.98, -5.95, -1.0)], &[cfg.r_feature(0.36), cfg.tip(0.13)], 2), 0.05);
        if cfg.fdm {
            // cheek teeth as one low ridge: single ones would print as balls
            f.add(lim(&[v(sx * 1.4, -4.7, -1.55), v(sx * 1.5, -3.0, -1.6)], &[0.5, 0.55], 2), 0.15);
            f.add(jl(&[v(sx * 1.3, -4.5, -1.9), v(sx * 1.35, -2.8, -1.85)], &[0.5, 0.5], 2), 0.15);
            continue;
        }
        f.add(lim(&[v(sx * 1.35, -4.5, -1.5), v(sx * 1.35, -4.4, -2.3)], &[cfg.r_feature(0.42), cfg.tip(0.16)], 2), 0.06);
        f.add(lim(&[v(sx * 1.5, -3.4, -1.5), v(sx * 1.5, -3.3, -2.35)], &[cfg.r_feature(0.5), cfg.tip(0.18)], 2), 0.06);
        for y in [-4.1, -3.1] {
            f.add(jl(&[v(sx * 1.32, y, -2.1), v(sx * 1.3, y, -1.35)], &[cfg.r_feature(0.38), cfg.tip(0.15)], 2), 0.05);
        }
    }
    if !cfg.fdm {
        for i in 0..4 {
            let x = (i as f64 - 1.5) * 0.34;
            f.add(lim(&[v(x, -7.15 + 0.35 * x * x, -1.35), v(x, -7.2 + 0.35 * x * x, -2.05)], &[0.24, 0.12], 2), 0.03);
            f.add(jl(&[v(x * 0.9, -6.35 + 0.3 * x * x, -2.2), v(x * 0.9, -6.4 + 0.3 * x * x, -1.65)], &[0.22, 0.12], 2), 0.03);
        }
        for sx in [-1.0, 1.0] {
            // whisker roots
            for r in 0..3 {
                for i in 0..4 - r % 2 {
                    if let Some(p) = f.surface_point(
                        ll.p(v(sx * 0.7, -5.9 + 0.5 * i as f64, -0.3)),
                        ll.r * v(sx, -0.45 + 0.28 * i as f64, 0.35 - 0.42 * r as f64).unit(),
                        3.0,
                    ) {
                        f.sub(Sphere(p, 0.13), 0.06);
                    }
                }
            }
        }
    } else {
        f.add(lim(&[v(-0.7, -6.9, -1.5), v(0.0, -7.15, -1.6), v(0.7, -6.9, -1.5)], &vec![0.5; 3], 4), 0.05);
    }
}

fn ears(cfg: &Cfg, f: &mut Field) {
    for sx in [-1.0, 1.0] {
        let (b, t) = (HD.p(v(sx * 2.1, 1.5, 1.9)), HD.p(v(sx * 3.3, 2.9, 2.9)));
        let op = HD.r * v(sx * 0.75, -0.55, 0.5).unit();
        let sd = op.cross(t - b);
        let th = cfg.pick(0.95, 1.25);
        f.add(FlatCone::new(b, t, 1.4, 1.1, th, sd).rounded(0.35), 0.3);
        f.sub(
            FlatCone::new(b + (t - b) * 0.3 + op * th * 0.62, b + (t - b) * 0.95 + op * th * 0.62, 0.9, 0.7, 0.7, sd)
                .rounded(0.3),
            0.12,
        );
    }
}

/// Locks from the cheeks and nape, swept back; roots are found on the bare surface first.
fn ruff(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let mut out = Vec::new();
    for i in 0..4 {
        let n = 15;
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64;
            let d = v(a.cos(), 0.0, a.sin());
            if i == 0 && (d[2] > 0.35 || d[2] < -0.75) {
                // leave brow, ears and the open mouth free
                continue;
            }
            if [1, 2].contains(&i) && d[2] > 0.2 && d[0].abs() > (if i == 1 { 0.0 } else { 0.35 }) {
                continue;
            }
            let o = HD.p(v(0.0, 1.5 + 1.25 * i as f64, -0.2 - 0.35 * i as f64));
            let Some(p) = f.surface_point(o, HD.r * d, 7.0) else { continue };
            let low = (-d[2]).max(0.0);
            let vv = HD.r * (v(0.0, 0.9, 0.0) + d * 0.26) + v(0.0, 0.1, -0.35 - 0.8 * low);
            out.push(nemean_lion::lock(
                cfg,
                p - HD.r * d * 0.4,
                vv,
                v(rng.uniform(-0.35, 0.35), 0.2, -0.45),
                (2.5 + 0.8 * low) * rng.uniform(0.85, 1.15),
                0.8 * rng.uniform(0.88, 1.1),
                None,
            ));
        }
    }
    for q in out.into_iter().rev() {
        f.add(q, 0.2);
    }
}

fn cat(cfg: &Cfg, base: &Field, rng: &mut Rng, seed: u64) -> Field {
    let g = |x: f64, y: f64| lay(base, x, y, 0.0, 16.0)[2] - 0.1;
    let mut f = Field::new(v(-13.0, -21.0, -0.4), v(14.0, 23.5, 36.0), cfg.vox(cfg.pick(0.13, 0.14)));
    let mut ops = vec![
        add(
            limb(
                &[
                    v(1.2, 12.6, 14.2),
                    v(0.9, 7.0, 16.0),
                    v(0.2, 1.0, 18.8),
                    v(0.0, -4.0, 21.8),
                    v(0.4, -7.4, 24.4),
                    HD.p(v(0.0, 2.2, 0.2)),
                ],
                &[3.3, 2.9, 3.6, 3.9, 3.5, 2.9],
                4,
            ),
            0.0,
        ),
        add(Ellipsoid(v(0.1, -1.4, 17.8), v(3.9, 5.7, 5.0), rot(-22.0, 0.0, 0.0)), 1.6),
        add(Ellipsoid(v(0.1, -6.6, 19.0), v(3.4, 2.9, 4.5), rot(-10.0, 0.0, 0.0)), 1.5),
        add(Ellipsoid(v(1.1, 11.6, 14.2), v(3.7, 3.6, 3.5), M3::ID), 1.4),
        add(Ellipsoid(v(0.7, -8.6, 22.6), v(2.9, 2.7, 3.2), rot(20.0, 0.0, 0.0)), 1.2),
    ];
    let (mut paws, mut limbs) = (Vec::new(), Vec::new());
    for (sx, wx, wy, a) in [(-1.0_f64, -2.9_f64, -10.2_f64, -14.0_f64), (1.0, 2.9, -8.0, 10.0)] {
        let z = g(wx, wy - 1.2).max(g(wx, wy + 0.6) - 0.5);
        let (sh, el) = (v(sx * 3.2, -5.6, 20.6), v(sx * 4.3, -3.4 + 0.35 * (wy + 7.6), 15.4 + 0.45));
        let (wr, pw) = (v(wx, wy + 0.9, z + 2.7), v(wx, wy, z + 1.2));
        let (vv, _) = ((wr - el).unit(), (el - sh).unit());
        let fw = vv.cross(v(0.0, -1.0, 0.0)).cross(vv).unit();
        // blade triceps
        ops.push(add(Ellipsoid(v(sx * 2.8, -3.2, 21.6), v(1.35, 2.7, 3.9), rot(-26.0, sx * 8.0, 0.0)), 0.9));
        ops.push(add(Ellipsoid(sh + v(sx * 0.3, -0.3, -1.6), v(1.95, 2.4, 3.1), rot(18.0, 0.0, 0.0)), 0.7));
        ops.push(add(Ellipsoid(v(sx * 3.7, -2.7, 18.2), v(1.7, 1.9, 3.1), rot(-26.0, 0.0, 0.0)), 0.5));
        ops.push(add(limb(&[sh, el], &[2.4, 1.85], 2), 0.6));
        ops.push(add(Sphere(el + v(0.0, 1.0, 0.2), 1.05), 0.6));
        ops.push(add(limb(&[el, el + (wr - el) * 0.4, wr], &[1.9, 1.95, 1.4], 3), 0.5));
        ops.push(add(Ellipsoid(el + vv * 1.9 + fw * 0.5 + v(sx * 0.35, 0.0, 0.0), v(1.35, 1.35, 2.5), basis(vv, fw)), 0.35));
        ops.push(add(Ellipsoid(el + vv * 2.1 - fw * 0.8, v(1.2, 1.05, 2.3), basis(vv, fw)), 0.35));
        ops.push(add(limb(&[wr, pw], &[1.45, 1.45], 2), 0.4));
        paws.push((v(wx, wy - 0.4, z - 0.1), v(a.to_radians().sin(), -1.0, 0.0).unit(), true, sx, 2.45));
        limbs.push((sh, el, 2.6));
        limbs.push((el, wr, 1.9));
    }
    for (sx, hp, st, hk, (wx, wy), a) in [
        (
            -1.0_f64,
            v(-1.6_f64, 11.6_f64, 14.0_f64),
            v(-3.9_f64, 7.2_f64, 8.7_f64),
            v(-3.8_f64, 13.0_f64, 5.0_f64),
            (-3.9_f64, 11.0_f64),
            -6.0_f64,
        ),
        (1.0, v(3.6, 12.0, 13.8), v(5.5, 11.4, 7.7), v(6.0, 17.4, 5.1), (6.1, 15.4), 16.0),
    ] {
        let z = g(wx, wy - 0.8);
        let pw = v(wx, wy, z + 1.1);
        let ss = (hk - st).unit();
        ops.push(add(Ellipsoid((hp + st) / 2.0 + v(sx * 0.2, 0.9, 0.8), v(2.1, 3.6, 4.5), rot(28.0, 0.0, 0.0)), 0.9));
        ops.push(add(limb(&[hp, st], &[2.9, 1.95], 2), 0.7));
        ops.push(add(Sphere(st + v(0.0, -0.4, 0.0), 1.4), 0.5));
        ops.push(add(limb(&[st, st + (hk - st) * 0.35, hk], &[1.9, 1.75, 1.0], 3), 0.5));
        ops.push(add(Ellipsoid(st + ss * 1.9 + v(sx * 0.3, 0.2, 0.7), v(1.2, 1.2, 2.2), basis(ss, v(0.0, 0.0, 1.0))), 0.4));
        ops.push(add(limb(&[st + (hk - st) * 0.4 + v(0.0, 1.2, 1.0), hk + v(0.0, 0.8, 0.4)], &[0.8, 0.62], 2), 0.4));
        ops.push(add(Sphere(hk + v(0.0, 0.6, 0.15), 1.05), 0.35));
        ops.push(add(limb(&[hk, pw], &[1.2, 1.2], 2), 0.4));
        paws.push((v(wx, wy, z - 0.15), v(a.to_radians().sin(), -1.0, 0.0).unit(), false, sx, 2.15));
        limbs.push((hp, st, 3.0));
        limbs.push((st, hk, 1.8));
    }
    let mut det = Vec::new();
    for (c, d, front, sx, s) in paws.iter().copied() {
        let (b, e) = paw_ops(cfg, c, d, v(0.0, 0.0, 1.0), s, front, sx, false, if front { 1.16 } else { 1.0 });
        ops.extend(b);
        let mm = M3([d.cross(v(0.0, 0.0, 1.0)), d, v(0.0, 0.0, 1.0)]);
        for (x, y) in [(-0.6, 0.45), (-0.21, 0.66), (0.21, 0.66), (0.6, 0.45)] {
            // arched toes
            ops.push(add(
                Ellipsoid(
                    c + mm * v(x * (if front { 1.16 } else { 1.0 }), y, 0.62) * s,
                    v(0.23, 0.55, 0.36) * s,
                    mm * rot(-20.0, 0.0, 0.0),
                ),
                0.12 * s,
            ));
        }
        det.extend(e);
    }
    let tail = vec![v(1.2, 14.6, 15.4), v(1.5, 17.2, 16.2), v(1.2, 19.0, 17.9), v(0.6, 19.6, 19.8)];
    ops.push(add(limb(&tail, &[1.7, 1.25, 1.05, 0.85], 5), 0.8));
    f.apply_ops(&ops);
    for sx in [-1.0, 1.0] {
        // ribs just showing behind the elbow
        for j in 0..4 {
            let pts = linspace(0.0, 1.0, 6)
                .map(|q| {
                    f.surface_point(
                        v(0.4, 4.6 - 1.75 * j as f64 - 1.6 * q, 18.6 + 0.5 * j as f64 - 4.0 * q),
                        v(sx, 0.0, -0.4 * q),
                        7.0,
                    )
                })
                .collect::<Vec<_>>();
            f.sub(
                limb(&pts.into_iter().flatten().map(|p| p + v(sx * 0.12, 0.0, 0.0)).collect::<Vec<_>>(), &vec![0.28; 2], 2),
                0.7,
            );
        }
    }
    let mut regions =
        vec![LockFur::new(cfg, vec![(v(1.0, 12.0, 15.0), v(0.0, -4.0, 20.0), 5.4)], v(0.0, 0.8, -0.6), 1.0, 2.7, 0.25, seed)];
    for (i, (a, b, r)) in limbs.into_iter().enumerate() {
        let (w, l, amp) = if r > 2.0 { (0.85, 2.3, 0.17) } else { (0.7, 1.7, 0.12) };
        regions.push(LockFur::new(cfg, vec![(a, b, r)], (b - a).unit() + v(0.0, 0.25, 0.0), w, l, amp, seed + 3 + i as u64));
    }
    let quiet: Vec<_> = paws.iter().map(|&(c, d, ..)| (c + v(0.0, 0.0, 0.6), c + d * 2.6 + v(0.0, 0.0, 0.5), 2.0)).collect();
    fur_pass(&mut f, &regions, &LockFur::new(cfg, Vec::new(), v(0.0, 0.5, -0.8), 0.8, 2.2, 0.15, seed + 2), &quiet, 0.6);
    f.apply_ops(&det);
    fringes(cfg, &mut f, &tail, rng);
    for j in 0..3 {
        // an old scar raked across its left flank
        let pts = linspace(0.0, 1.0, 6)
            .map(|q| {
                f.surface_point(v(0.5, 6.4 - 4.2 * q + 0.8 * j as f64, 17.4 - 3.0 * q + 0.95 * j as f64), v(1.0, 0.0, 0.0), 7.0)
            })
            .collect::<Vec<_>>();
        f.sub(limb(&pts.into_iter().flatten().collect::<Vec<_>>(), &[0.1, 0.3, 0.1], 2), 0.12);
    }
    f
}

fn fringes(cfg: &Cfg, f: &mut Field, tail: &[V3], rng: &mut Rng) {
    let tip = cfg.pick(0.36, 0.56);
    let lock = |p, d, bend, ln, r| nemean_lion::lock(cfg, p, d, bend, ln, r, Some(tip));
    let mut out = Vec::new();
    for (i, y) in linspace(3.5, -8.2, 11).enumerate() {
        // hackles
        for &sx in if i % 2 == 1 { &[-0.55, 0.55][..] } else { &[0.0, 1.1, -1.1] } {
            if let Some(p) = f.surface_point(v(0.3 + sx, y, 16.0 - 0.45 * y), v(0.12 * sx, 0.0, 1.0), 9.0) {
                out.push(lock(
                    p - v(0.0, 0.0, 0.35),
                    v(0.3 * sx, 0.95, 0.12 - 0.1 * sx.abs()),
                    v(0.1 * sx, 0.25, -0.25),
                    rng.uniform(2.3, 3.0),
                    0.82,
                ));
            }
        }
    }
    for (i, z) in linspace(15.0, 24.2, 7).enumerate() {
        // chest, the upper rows on top
        for x in linspace(-2.9, 2.9, 5).map(|t| t + (if i % 2 == 1 { 0.35 } else { -0.35 })).collect::<Vec<_>>() {
            if let Some(p) = f.surface_point(v(0.4 + 0.5 * x, -5.4, z), v(0.18 * x, -1.0, 0.0), 9.0) {
                out.push(lock(
                    p + v(0.0, 0.35, 0.0),
                    v(0.1 * x, -0.12, -1.0),
                    v(rng.uniform(-0.4, 0.4), 0.7, -0.2),
                    rng.uniform(2.4, 3.3),
                    0.78,
                ));
            }
        }
    }
    for y in linspace(-3.0, 8.0, 9) {
        // under the belly
        if let Some(p) = f.surface_point(v(0.4, y, 17.0), v(0.0, 0.0, -1.0), 9.0) {
            for sx in [-0.7, 0.7] {
                out.push(lock(p + v(sx, 0.0, 0.5), v(0.2 * sx, 0.55, -0.8), v(0.0, 0.5, 0.1), rng.uniform(1.4, 1.9), 0.6));
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for j in 0..5 {
            // elbow
            out.push(lock(
                v(sx * 4.2, -1.9 - 0.3 * j as f64, 16.4 - 0.75 * j as f64),
                v(sx * 0.12 * (j as f64 - 2.0), 0.75, -0.75),
                v(0.0, 0.2, -0.4),
                1.9,
                0.6,
            ));
        }
    }
    for q in out {
        f.add(q, 0.2);
    }
    let (te, td) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 2]).unit());
    for j in 0..14 {
        let a = 2.4 * j as f64;
        let o = v(a.cos(), a.sin(), 0.0);
        let c = tail[1] + (te - tail[1]) * (0.25 + 0.75 * j as f64 / 13.0);
        f.add(lock(c + o * 0.55, td + o * 0.22, td * 0.25 - o * 0.35, 1.7, 0.72), 0.25);
    }
}

/// Cutter for a snapped tusk: everything past c along d, with a stepped, splintered face.
fn snap(c: V3, d: V3, seed: u64) -> impl Prim {
    let mm = basis(d, v(0.0, 0.0, 1.0));
    let n = Noise3::new(0.8, seed);
    let fn_ = move |p: V3| {
        let V3([u, vv, w]) = mm.inv(p - c);
        let t = (2.5 * n.at(v(u, vv, 0.0))).round_ties_even() / 2.5;
        ((0.9 * t + 0.5 * vv + 0.3 * u - w) * 0.55).max((u * u + vv * vv).sqrt() - 2.2)
    };
    Func(fn_, c - V3::splat(3.2), c + V3::splat(3.2))
}

/// A split stone: a few planes round a centre.
fn rock(c: V3, s: f64, rng: &mut Rng) -> impl Prim {
    let mut pp = vec![(v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1.0).unit(), 0.75 * s)];
    let a0 = rng.uniform(0.0, 6.0);
    for j in 0..6 {
        let a = a0 + 2.0 * PI * j as f64 / 6.0 + rng.uniform(-0.3, 0.3);
        pp.push((v(a.cos(), a.sin(), rng.uniform(0.15, 0.8)).unit(), s * rng.uniform(0.7, 1.05)));
    }
    let fn_ = move |p: V3| {
        let d = pp.iter().map(|&(n, q)| n.dot(p - c) - q).fold(f64::MIN, f64::max);
        d.max(-(p[2] - c[2]) - s) * 0.95
    };
    Func(fn_, c - V3::splat(2.0 * s), c + V3::splat(2.0 * s))
}

fn mammoth(cfg: &Cfg, f: &mut Field, seed: u64) {
    let ll = Local { c: v(0.0, -1.0, 0.9), r: rot(0.0, 0.0, 0.0), s: 1.0 };
    let lim = |pts: &[V3], rs: &[f64], n: usize| limb(&pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), rs, n);
    let mut ops = vec![
        add(ll.ell(v(0.0, -6.6, 3.0), v(5.2, 4.8, 5.0), M3::ID), 0.0),
        add(ll.ell(v(0.0, -10.2, 3.9), v(3.7, 3.4, 3.8), rot(20.0, 0.0, 0.0)), 1.0),
    ];
    for sx in [-1.0, 1.0] {
        // twin domes tusk sheath cheek bone
        ops.push(add(ll.ell(v(sx * 1.8, -6.5, 5.7), v(2.9, 3.5, 2.6), M3::ID), 0.5));
        ops.push(add(
            lim(
                &[v(sx * 1.5, -9.8, 5.0), v(sx * 1.85, -12.6, 4.2), v(sx * 2.5, -14.8, 2.9), v(sx * 3.1, -16.1, 1.8)],
                &[2.3, 2.0, 1.85, 1.8],
                5,
            ),
            0.9,
        ));
        ops.push(add(
            lim(
                &[v(sx * 4.2, -11.4, 3.5), v(sx * 5.9, -9.2, 2.0), v(sx * 5.8, -6.2, 1.9), v(sx * 4.6, -4.2, 2.6)],
                &[0.8, 0.75, 0.75, 1.1],
                5,
            ),
            0.3,
        ));
    }
    // bone between them
    ops.push(add(lim(&[v(0.0, -11.4, 4.6), v(0.0, -13.6, 3.6), v(0.0, -15.4, 2.0)], &[1.9, 1.7, 1.5], 5), 0.8));
    f.apply_ops(&ops);
    for sx in [-1.0, 1.0] {
        f.sub(ll.ell(v(sx * 5.6, -6.8, 4.7), v(1.5, 2.2, 1.7), rot(0.0, 0.0, sx * -8.0)), 0.5); // temple
        f.sub(ll.ell(v(sx * 4.3, -11.0, 4.7), v(1.7, 1.5, 1.3), M3::ID), 0.2); // orbit
        f.add(lim(&[v(sx * 2.9, -12.6, 5.6), v(sx * 3.9, -11.3, 6.5), v(sx * 4.4, -9.5, 5.9)], &[0.45, 0.55, 0.45], 5), 0.3);
    }
    f.sub(ll.ell(v(0.0, -13.3, 6.3), v(2.3, 1.7, 0.95), rot(30.0, 0.0, 0.0)), 0.25); // nasal opening
    f.sub(lim(&[v(0.0, -13.6, 5.6), v(0.0, -15.6, 4.0), v(0.0, -17.6, 2.0)], &[0.4, 0.5, 0.6], 5), 0.7);
    f.sub(lim(&[v(0.0, -3.5, 8.6), v(0.0, -6.5, 8.6), v(0.0, -9.6, 8.1)], &vec![0.35; 2], 5), 0.5);
    for sx in [-1.0, 1.0] {
        // grooves down the sheaths
        for a in [-0.5_f64, 0.4, 1.3] {
            let pts = linspace(0.3, 0.95, 5)
                .map(|q| {
                    f.surface_point(
                        ll.p(v(sx * (1.5 + 1.5 * q), -10.2 - 5.6 * q, 5.0 - 2.9 * q)),
                        v(sx * a.sin(), -0.4, a.cos()),
                        4.0,
                    )
                })
                .collect::<Vec<_>>();
            f.sub(limb(&pts.into_iter().flatten().collect::<Vec<_>>(), &[0.13, 0.22, 0.13], 2), 0.2);
        }
    }
    for pts in [
        vec![[1.0, -9.8], [1.9, -8.4], [1.5, -7.0], [2.6, -5.6], [2.4, -4.0]],
        vec![[-4.6, -8.8], [-3.3, -8.0], [-3.6, -6.4], [-2.6, -5.2], [-2.9, -3.4]],
    ] {
        // cracks
        let pp =
            pts.iter().map(|[x, y]| f.surface_point(ll.p(v(x * 0.5, *y, 3.0)), v(x * 0.09, 0.0, 1.0), 9.0)).collect::<Vec<_>>();
        f.sub(limb(&pp.into_iter().flatten().collect::<Vec<_>>(), &[0.16, 0.26, 0.1], 2), 0.08);
    }
    // tusks out of their sockets: the left one whole, the right one snapped
    let r = vec![1.35, 1.4, 1.4, 1.35, 1.2, 0.95, cfg.pick(0.36, 0.58)];
    let tt = vec![
        v(3.2, -15.6, 3.8),
        v(5.6, -18.6, 2.2),
        v(10.4, -19.2, 2.2),
        v(15.6, -15.4, 3.9),
        v(18.2, -9.4, 7.4),
        v(17.6, -4.2, 11.8),
        v(15.0, -1.4, 15.6),
    ];
    let bb = vec![v(-3.2, -15.6, 3.8), v(-5.6, -18.4, 2.3), v(-8.6, -19.4, 2.6)];
    let mut g = f.like();
    g.add(limb(&tt, &r, 7), 0.0);
    g.add(limb(&bb, &[1.35, 1.4, 1.4], 5), 0.1);
    let d = (bb[bb.len() - 1] - bb[bb.len() - 2]).unit();
    g.sub(snap(bb[bb.len() - 1] + d * 0.3, d, seed), 0.05);
    let ff = vec![v(-12.8, -17.4, 1.3), v(-16.4, -13.4, 2.0), v(-18.6, -8.6, 2.1), v(-19.0, -4.4, 1.2)];
    g.add(limb(&ff, &[1.35, 1.3, 1.05, 0.42], 7), 0.1);
    g.sub(snap(ff[0] + (ff[0] - ff[1]).unit() * 0.1, ff[0] - ff[1], seed + 1), 0.05);
    if !cfg.fdm {
        // growth rings, close at the root and fading towards the tip
        for (pp, rr) in [(&tt, &r[..6]), (&ff, &[1.35, 1.3, 1.05])] {
            for i in 1..rr.len() - 1 {
                let (c, dd) = (pp[i], (pp[i + 1] - pp[i - 1]).unit());
                for j in [-1.2, -0.7, 0.6, 1.0] {
                    g.sub(Ring(c + dd * j, dd.unit(), rr[i] + 0.05, 0.1), 0.12);
                }
            }
        }
    }
    // weathered bone: fine pits and a shallow grain
    let (n1, n2) = (Noise3::new(1.5, seed + 4), Noise3::new(0.55, seed + 5));
    let grain = cfg.pick(0.14, 0.0);
    f.ripple(0.5, |p| 0.09 * n1.at(p) + grain * (n2.at(p) - 0.35).clamp(0.0, 1.0));
    f.merge(&g);
}

fn rib(f: &mut Field, pts: &[V3], r: f64) {
    f.add(limb(pts, &[r * 1.15, r, r * 0.95, r * 0.8], 6), 0.25);
}

fn ground(f: &mut Field, seed: u64) {
    let (rr, _, _) = base_dims(50.0);
    f.add(yokai::ground(rr, Style::Rocky, seed, 0.0, 1.0), 0.0);
    let n = Noise3::new(3.2, seed + 9);
    let drifts = vec![
        (v(-10.5, -8.0, -0.6), v(6.0, 7.0, 2.3), 20.0),
        (v(9.6, -7.0, -0.6), v(6.0, 6.4, 2.1), -25.0),
        (v(0.0, -1.0, -0.8), v(8.5, 4.2, 2.6), 5.0),
        (v(-13.5, 9.0, -0.6), v(6.5, 9.0, 2.3), 20.0),
        (v(14.0, 9.5, -0.7), v(6.0, 7.0, 1.9), -15.0),
        (v(1.0, 19.0, -0.7), v(9.0, 4.5, 1.8), 0.0),
        (v(0.5, -20.5, -0.6), v(5.5, 2.6, 1.7), 0.0),
    ];
    for (c, r, a) in drifts {
        f.add(Ellipsoid(c, r, rot(0.0, 0.0, a)), 1.2);
    }
    f.ripple(0.6, |p| 0.16 * n.at(p));
}

fn bones_and_rocks(cfg: &Cfg, f: &mut Field, rng: &mut Rng, _seed: u64) {
    // ribs on its right, standing out of the drift; two stubs on its left
    for (i, (y, h)) in [(1.2, 12.0), (5.8, 13.6), (10.4, 12.6), (14.6, 7.0)].into_iter().enumerate() {
        let x = -16.6 + 0.35 * i as f64 + 0.12 * (i as f64 - 1.0).max(0.0).powi(2) * 2.0;
        let mut pp =
            vec![v(x + 1.8, y, -0.4), v(x - 2.4, y + 0.3, h * 0.36), v(x - 1.9, y + 0.9, h * 0.72), v(x + 1.4, y + 1.6, h)];
        if i == 3 {
            pp = vec![v(x + 1.8, y, -0.4), v(x - 0.6, y + 0.2, h * 0.36), v(x - 0.9, y + 0.5, h * 0.7), v(x - 0.5, y + 0.8, h)];
        }
        rib(f, &pp, 0.88);
    }
    for (y, h) in [(2.2, 5.0), (6.6, 3.6)] {
        rib(f, &[v(14.4, y, -0.4), v(17.0, y + 0.3, h * 0.4), v(17.8, y + 0.5, h * 0.75), v(17.7, y + 0.8, h)], 0.88);
    }
    for i in 0..5 {
        // a run of the backbone breaking the snow behind it
        let a = 47.0 + 8.6 * i as f64;
        let (x, y, t) = (20.4 * a.to_radians().cos(), 20.4 * a.to_radians().sin(), [6.0, -4.0, 8.0, -7.0, 14.0][i]);
        let z = lay(f, x, y, 0.0, 6.0)[2];
        let ll = Local { c: v(x, y, z + 0.35 - 0.12 * (i as f64 - 2.0).abs()), r: rot(6.0, t, a), s: 1.0 };
        let th = cfg.pick(0.75, 1.15);
        let side = ll.r * v(0.0, 1.0, 0.0);
        f.add(ll.cuboid(v(0.0, -0.3, 0.0), v(1.45, 0.95, 1.2), 0.5, M3::ID), 0.1);
        f.sub(ll.ell(v(0.0, -1.35, 0.1), v(0.95, 0.35, 0.75), M3::ID), 0.15);
        f.add(FlatCone::new(ll.p(v(0.0, 0.2, 1.0)), ll.p(v(0.0, 1.2, 2.7)), 1.0, 0.7, th, side).rounded(0.25), 0.35);
        for sx in [-1.0, 1.0] {
            f.add(
                FlatCone::new(ll.p(v(sx * 1.0, 0.1, 0.5)), ll.p(v(sx * 2.3, 0.6, 0.45)), 0.75, 0.5, th, side).rounded(0.25),
                0.35,
            );
        }
    }
    for (x, y, s) in
        [(20.0, -1.4, 2.0), (17.2, 11.6, 1.7), (-11.6, 17.6, 1.7), (-11.8, -6.6, 1.3), (21.0, 3.2, 1.1), (-21.0, 2.0, 1.2)]
    {
        // rocks
        let z = lay(f, x, y, 0.0, 5.0)[2];
        f.add(rock(v(x, y, z), s, rng), 0.12);
    }
    for (x, y) in [(-1.9, 17.4), (-5.6, 19.4)] {
        // its own tracks
        let z = lay(f, x, y, 0.0, 5.0)[2];
        f.sub(Ellipsoid(v(x, y + 0.4, z + 0.1), v(1.0, 0.85, 0.5), M3::ID), 0.15);
        for j in 0..4 {
            f.sub(
                Ellipsoid(
                    v(x + (j as f64 - 1.5) * 0.75, y - 1.0 - (if [1, 2].contains(&j) { 0.3 } else { 0.0 }), z + 0.1),
                    v(0.36, 0.48, 0.45),
                    M3::ID,
                ),
                0.1,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 52;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let mut b = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 17.0), cfg.vox(cfg.pick(0.13, 0.14)));
    ground(&mut b, seed);
    let mut m = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 17.0), b.h);
    mammoth(cfg, &mut m, seed);
    b.merge(&m); // drifts bank against the bone with a crisp line
    bones_and_rocks(cfg, &mut b, &mut rng, seed);
    let mut f = cat(cfg, &b, &mut rng, seed);
    let mut h = Field::new(HD.c - V3::splat(11.0), HD.c + V3::splat(11.0), cfg.vox(cfg.pick(0.085, 0.1)));
    head(cfg, &mut h);
    h.add(limb(&[HD.p(v(0.0, 2.2, 0.2)), HD.p(v(0.0, 5.0, -1.2))], &[2.9, 3.1], 5), 0.8);
    ears(cfg, &mut h);
    ruff(cfg, &mut h, &mut rng);
    if cfg.fdm {
        b.map(|_, d| d - 0.05);
        f.map(|_, d| d - 0.06);
        h.map(|_, d| d - 0.04);
    }
    let top = f.surface_point(v(0.0, -4.0, 20.0), v(0.0, 0.0, 1.0), 10.0).ok_or("no withers")?[2];
    b.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.3), 0.7).max(-0.55 - p[2]));
    b.fill_voids();
    let cat = b.to_solid()?.union(&f.to_solid()?).union(&h.to_solid()?).translate(0.0, 0.0, hh);
    let m = largest(bevel_base(diam, cfg).union(&cat));
    figure(m.simplify(cfg.vox(0.006)), &[("top", top)])
}
