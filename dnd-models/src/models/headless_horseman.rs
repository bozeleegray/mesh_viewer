//! Headless Horseman, Large, 50 mm base: the Hessian of Sleepy Hollow at the bridge, his black horse rearing where he may not cross,
//! the burning pumpkin drawn back to be thrown at whoever is on the other side.
use crate::bases::{Style, base_dims, heightfield};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{sign, smoothstep};
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Drape, SKEW, axes, lay, on};
use crate::kits::pose;
use crate::kits::steed::{Skin, neighing_head};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const GR: f64 = 1.5;
const WATER: f64 = 0.35;
const DECK: f64 = 2.0;
const PITCH: f64 = -40.0;
static R: LazyLock<M3> = LazyLock::new(|| rot(PITCH, 0.0, 0.0));
static HS: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 9.6, 18.2) - *R * v(0.0, 8.0, 17.0) * 1.06, r: *R, s: 1.06 });
/// Root, knee or hock, fetlock and sole of each leg, and whether it is a hind leg.
static LEGS: LazyLock<[([V3; 4], bool); 4]> = LazyLock::new(|| {
    [
        ([HS.p(v(3.0, 6.4, 14.4)), v(3.3, 11.0, 9.6), v(3.2, 8.4, 4.2), v(3.2, 7.4, GR + 0.1)], true),
        ([HS.p(v(-3.0, 6.4, 14.4)), v(-3.4, 8.2, 9.4), v(-3.3, 5.0, 4.4), v(-3.3, 3.8, GR + 0.1)], true),
        ([HS.p(v(2.8, -5.4, 14.8)), v(3.2, -10.6, 26.4), v(3.2, -11.8, 21.0), v(3.2, -10.2, 18.9)], false),
        ([HS.p(v(-2.8, -5.4, 14.8)), v(-3.0, -9.9, 21.6), v(-3.0, -14.6, 18.6), v(-3.0, -16.9, 17.3)], false),
    ]
});
const PELV: V3 = v(-0.1, 7.6, 29.4);
const WAIST: V3 = v(-0.3, 7.2, 33.0);
const CHEST: V3 = v(-0.8, 6.0, 37.0);
const NECK: V3 = v(-1.1, 5.0, 40.6);
const SH_R: V3 = v(-4.7, 7.2, 39.4);
const EL_R: V3 = v(-9.4, 9.2, 42.2);
const WR_R: V3 = v(-9.5, 5.6, 46.6);
const SH_L: V3 = v(2.8, 4.4, 38.6);
const EL_L: V3 = v(7.4, 5.4, 35.0);
const WR_L: V3 = v(11.0, 1.6, 34.4);
static PUMP: LazyLock<Local> = LazyLock::new(|| Local { c: v(-9.4, 3.4, 51.3), r: rot(6.0, 8.0, 10.0), s: 1.0 });
fn body(f: &mut Field) -> Skin {
    let (hh, up) = (*HS, *R * v(0.0, 0.0, 1.0));
    let row = |c: V3, a: f64, b: f64, d: V3| (hh.p(c), a * hh.s, b * hh.s, *R * d);
    let trunk = Skin::new(&[
        row(v(0.0, 12.8, 18.6), 2.3, 3.8, v(0.0, 0.0, 1.0)),
        row(v(0.0, 11.8, 18.7), 3.0, 4.4, v(0.0, 0.0, 1.0)),
        row(v(0.0, 9.4, 18.6), 4.0, 5.0, v(0.0, 0.0, 1.0)),
        row(v(0.0, 5.4, 18.8), 3.4, 4.0, v(0.0, 0.0, 1.0)),
        row(v(0.0, 1.2, 17.9), 3.9, 4.8, v(0.0, 0.0, 1.0)),
        row(v(0.0, -2.6, 17.7), 4.0, 5.6, v(0.0, 0.0, 1.0)),
        row(v(0.0, -5.6, 18.0), 3.5, 5.6, v(0.0, 0.0, 1.0)),
        row(v(0.0, -8.2, 18.0), 2.6, 4.4, v(0.0, 0.0, 1.0)),
        row(v(0.0, -9.8, 17.8), 1.4, 2.6, v(0.0, 0.0, 1.0)),
    ]);
    let w = |p: V3, a: f64, b: f64, d: V3| (p, a, b, d);
    let base = hh.p(v(0.0, -4.0, 18.6));
    let neck = Skin::new(&[
        w(base, 2.6, 5.0, up),
        w(v(0.2, -4.4, 30.4), 2.4, 4.7, v(0.0, 0.8, 0.6)),
        w(v(0.9, -6.6, 34.6), 2.0, 3.8, v(0.0, 1.0, 0.3)),
        w(v(1.9, -8.6, 38.4), 1.65, 2.9, v(0.0, 1.0, 0.5)),
        w(v(3.0, -10.6, 41.0), 1.5, 2.3, v(0.0, 0.8, 1.0)),
        w(v(4.0, -12.2, 41.6), 1.3, 1.7, v(0.0, 0.3, 1.0)),
    ]);
    let ee = |c: V3, r: V3, x: f64, y: f64, z: f64| hh.ell(c, r, rot(x, y, z));
    let mut ops =
        vec![add(trunk, 0.0), add(ee(v(0.0, -4.0, 22.4), v(1.3, 3.6, 1.6), 8.0, 0.0, 0.0), 1.2), add(neck.clone(), 1.6)];
    for x in [-1.0, 1.0] {
        ops.push(add(ee(v(x * 2.7, -4.6, 18.8), v(1.25, 2.1, 4.6), 24.0, 0.0, 0.0), 0.7));
        ops.push(add(ee(v(x * 3.0, -4.2, 15.6), v(1.45, 2.4, 2.2), 20.0, 0.0, 0.0), 0.6));
        ops.push(add(ee(v(x * 2.4, -7.6, 15.8), v(1.5, 1.9, 2.6), -20.0, 0.0, 0.0), 0.6));
        ops.push(add(ee(v(x * 1.25, -9.7, 16.2), v(1.25, 1.3, 2.5), -8.0, 0.0, x * 10.0), 0.35));
        ops.push(add(
            limb(
                &[[0.92, 0.75], [0.72, 0.65], [0.5, 0.6], [0.28, 0.5]]
                    .into_iter()
                    .map(|[t, w]| neck.on(t, x * (PI - w), -0.35))
                    .collect::<Vec<_>>(),
                &[0.5, 0.65, 0.8, 0.8],
                6,
            ),
            0.4,
        ));
        ops.push(add(ee(v(x * 2.6, 9.0, 20.7), v(1.5, 3.6, 2.4), 14.0, 0.0, 0.0), 1.0));
        ops.push(add(ee(v(x * 3.0, 5.6, 21.6), v(0.7, 1.2, 0.9), 0.0, 0.0, 0.0), 0.7));
        ops.push(add(ee(v(x * 3.0, 7.4, 16.2), v(1.6, 2.7, 4.4), -22.0, 0.0, 0.0), 1.2));
        ops.push(add(ee(v(x * 2.4, 11.2, 16.8), v(1.6, 2.4, 3.8), 14.0, 0.0, 0.0), 1.3));
        ops.push(sub(ee(v(x * 4.9, 4.0, 17.6), v(1.1, 1.1, 2.8), -20.0, 0.0, 0.0), 0.9));
        ops.push(sub(
            limb(&[v(x * 4.7, 9.6, 20.4), v(x * 4.6, 9.4, 16.6), v(x * 4.2, 8.6, 13.4)].map(|q| hh.p(q)), &[0.2, 0.42, 0.2], 5),
            0.6,
        ));
        for j in 0..7 {
            // ribs of a starved horse
            let y = -1.6 + j as f64 * 0.92;
            ops.push(add(
                limb(
                    &[
                        v(x * 3.0, y - 0.5, 21.0),
                        v(x * (4.0 - 0.05 * j as f64), y - 0.1, 18.4),
                        v(x * (3.7 - 0.08 * j as f64), y + 0.5, 15.2),
                    ]
                    .map(|q| hh.p(q)),
                    &[0.3, 0.4, 0.3],
                    6,
                ),
                0.3,
            ));
        }
        // vein under the belly
        ops.push(add(
            limb(
                &[v(x * 1.3, -7.6, 13.6), v(x * 2.2, -2.0, 12.7), v(x * 2.6, 2.4, 13.6)].map(|q| hh.p(q)),
                &[0.35, 0.45, 0.3],
                6,
            ),
            0.4,
        ));
    }
    f.apply_ops(&ops);
    neck
}

/// Leg through root, knee or hock, fetlock and sole centre; toe: the way the hoof points.
fn leg(cfg: &Cfg, f: &mut Field, pp: [V3; 4], hind: bool, r: [f64; 2], toe: V3) {
    let [a, k, t, h] = pp;
    let mm = |d: V3| {
        let (x, y, z) = frame(d, UP);
        M3([x, y, z])
    };
    let (d1, d2, d3) = ((k - a).unit(), (t - k).unit(), (h - t).unit());
    let perp = |d: V3| (toe - d * toe.dot(d)).unit();
    let (fr, tw) = (perp(d2), perp(d3));
    let hh = M3([tw.cross(d3).unit(), tw, d3]);
    let mut ops = vec![add(Cone(a, k, r[0], r[1]), 0.8)];
    if hind {
        ops.push(add(Ellipsoid(a + d1 * 2.0 + perp(d1) * 0.1, v(1.3, 1.8, 3.2), mm(d1)), 0.7));
        ops.push(add(Ellipsoid(k - fr * 0.35 - d2 * 0.3, v(0.82, 1.1, 1.2), mm(d2)), 0.3));
        ops.push(add(limb(&[k - fr * 0.8 - d2 * 0.5, k - fr * 0.55 - d1 * 3.6], &[0.5, 0.6], 3), 0.4));
    } else {
        ops.push(add(Ellipsoid(a + d1 * 2.2, v(1.3, 1.5, 3.0), mm(d1)), 0.7));
        ops.push(add(Ellipsoid(k, v(0.98, 1.0, 1.15), mm((d1 + d2).unit())), 0.25));
    }
    ops.push(add(Cone(k, t, 0.78, 0.66), 0.3));
    ops.push(add(limb(&[k + d2 * 0.9 - fr * 0.55, t - d2 * 0.3 - fr * 0.5], &[0.42, 0.42], 3), 0.12));
    ops.push(add(Ellipsoid(t - fr * 0.12, v(0.86, 0.95, 0.9), mm(d2)), 0.25));
    ops.push(add(Cone(t, h - d3 * 1.3, 0.7, 0.78), 0.25));
    ops.push(add(Ellipsoid(h - d3 * 1.35, v(1.05, 1.12, 0.36), hh), 0.1));
    ops.push(add(Cone(h - d3 * 1.2, h + d3 * 0.5 + tw * 0.35, 0.95, 1.34), 0.06));
    ops.push(sub(Cuboid(h + d3 * 2.0, v(3.0, 3.0, 2.0), 0.0, hh), 0.06));
    if !hind && !cfg.fdm {
        // frog and shoe of the lifted hoof
        ops.push(sub(Ellipsoid(h + tw * 0.25, v(0.72, 0.78, 0.35), hh), 0.05));
        ops.push(add(Cone(h - tw * 0.8 - d3 * 0.1, h + tw * 0.25 - d3 * 0.1, 0.34, 0.16), 0.05));
    }
    f.apply_ops(&ops);
    for b in linspace(-75.0, 75.0, cfg.choose(6, 4)).map(f64::to_radians).collect::<Vec<_>>() {
        // feathering behind the fetlock
        let o = -fr * b.cos() + v(1.0, 0.0, 0.0) * b.sin();
        let blow = if hind { v(0.0, 0.55, 0.0) } else { v(0.0, 0.6, -0.35) };
        f.add(
            limb(
                &[t + o * 0.5 - d2 * 0.8, t + o * 1.05 + d2 * 0.15, t + o * 1.35 + d2 * 0.8 + blow * 0.7],
                &[0.45, 0.46, cfg.pick(0.31, 0.5)],
                4,
            ),
            0.1,
        );
    }
}

/// Cloth or leather of thickness t laid on the horse inside the box lo..hi of horse space.
fn wrap(f: &mut Field, t: f64, lo: V3, hi: V3, k: f64) {
    let (c, e) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
    let b = HS.cuboid(c, e, 0.25, M3::ID);
    let (p, q) = b.bbox();
    f.map_box(p - V3::splat(0.4), q + V3::splat(0.4), |p, d| d.min(smax(d - t, b.at(p), k)));
}

fn tack(cfg: &Cfg, f: &mut Field) {
    let t = cfg.pick(0.32, 0.45);
    wrap(f, t, v(-6.0, 1.6, 12.0), v(6.0, 2.7, 26.0), 0.06); // girth
    wrap(f, t, v(-7.0, -2.4, 16.4), v(7.0, 6.6, 27.0), 0.06); // shabrack
    wrap(f, cfg.pick(0.22, 0.4), v(-7.0, -1.6, 17.2), v(7.0, 5.8, 27.0), 0.06); // its inner panel; the step is the braid
    for z in [17.4] {
        // breast strap
        wrap(f, t, v(-6.0, -13.0, z), v(6.0, -2.6, z + cfg.pick(0.95, 1.15)), 0.06);
    }
    f.add(HS.ell(v(0.0, -10.4, 17.9), v(0.85, 0.5, 0.85), M3::ID), 0.05);
    wrap(f, 0.5, v(-3.4, -1.2, 21.0), v(3.4, 5.2, 27.0), 0.06); // saddle
    f.add(HS.ell(v(0.0, 4.9, 23.4), v(2.5, 0.75, 1.7), rot(-18.0, 0.0, 0.0)), 0.35);
    f.add(HS.ell(v(0.0, -1.2, 23.6), v(1.4, 0.8, 1.6), rot(16.0, 0.0, 0.0)), 0.35);
    // cloak roll
    f.add(limb(&[HS.p(v(-2.2, 6.2, 23.2)), HS.p(v(0.0, 6.5, 24.0)), HS.p(v(2.2, 6.2, 23.2))], &[0.95, 1.0, 0.95], 5), 0.12);
}

/// The frame of the head and the rings of the bit.
fn head(cfg: &Cfg, f: &mut Field) -> (Local, [V3; 2]) {
    let poll = v(4.2, -12.3, 41.5);
    let (yaw, pitch) = (34.0_f64.to_radians(), (-32.0_f64).to_radians());
    let fy = v(yaw.sin() * pitch.cos(), -yaw.cos() * pitch.cos(), pitch.sin());
    let lx = fy.cross(v(0.0, 0.0, 1.0)).unit();
    let lx = if lx[0] > 0.0 { lx } else { -lx };
    let uz = lx.cross(fy);
    let rr = M3([lx, fy, if uz[2] > 0.0 { uz } else { -uz }]);
    let tt = Local { c: poll, r: rr, s: 1.04 };
    f.apply_ops(&neighing_head(cfg, &tt));
    let r = cfg.pick(0.31, 0.5);
    let band = |f: &mut Field, rays: &[(V3, V3)]| {
        let pp = rays.iter().copied().filter_map(|(o, d)| f.surface_point(o, d, 3.6)).collect::<Vec<_>>();
        f.add(limb(&pp, &[r, r], 2), 0.05);
    };
    band(
        f,
        &linspace(-150.0, 150.0, 25)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|b| (tt.p(v(0.0, 4.7, 0.1)), rr * v(b.sin(), 0.0, b.cos())))
            .collect::<Vec<_>>(),
    );
    band(
        f,
        &linspace(-112.0, 112.0, 21)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|b| (tt.p(v(0.0, 0.95, 0.0)), rr * v(b.sin(), 0.0, b.cos())))
            .collect::<Vec<_>>(),
    );
    let bits = [-1.0, 1.0].map(|x| {
        band(
            f,
            &linspace(0.95, 4.7, 10)
                .zip(linspace(-0.45, -0.2, 10))
                .map(|(y, z)| (tt.p(v(0.0, y, z)), rr.0[0] * x))
                .collect::<Vec<_>>(),
        );
        for [y, z] in [[0.95, -0.4], [4.7, -0.2]] {
            f.add(Sphere(on(f, tt.p(v(0.0, y, z)), rr.0[0] * x, 0.0, 3.6), cfg.pick(0.5, 0.62)), 0.05);
        }
        let c = tt.p(v(x * 0.95, 4.9, -1.25));
        f.add(Ring(c, rr.0[0].unit(), 0.8, r), 0.05);
        c
    });
    (tt, bits)
}

fn reins(cfg: &Cfg, f: &mut Field, bits: [V3; 2]) {
    let r = cfg.pick(0.34, 0.6);
    let end = HS.p(v(0.0, -2.6, 24.4));
    for (x, c) in [-1.0, 1.0].into_iter().zip(bits.iter().copied()) {
        let mut qq = Vec::new();
        for t in linspace(0.0, 1.0, 22) {
            let mut p = c * (1.0 - t) + end * t + v(x * 3.4 * (PI * t).sin().powf(0.8), 0.0, -2.4 * (PI * t).sin());
            for _ in 0..6 {
                // keep it on the hide
                let vv = f.sample(p);
                if vv > 0.2 || vv < -90.0 {
                    break;
                }
                let g = V3(M3::ID.0.map(|s| f.sample(p + s * 0.2) - f.sample(p - s * 0.2)));
                p = p + (g + v(x * 0.001, 0.0, 0.0)).unit() * (0.25 - vv);
            }
            qq.push(p);
        }
        f.add(limb(&qq, &[r, r], 2), 0.06);
    }
}

fn hair(cfg: &Cfg, f: &mut Field, neck: &Skin, tt: &Local, rng: &mut Rng) {
    let tip = cfg.pick(0.31, 0.52);
    let n = cfg.choose(17, 11);
    for j in 0..n {
        // mane, blown back off the crest
        let t = 0.16 + 0.8 * j as f64 / (n as f64 - 1.0);
        let (side, crest) = neck.sides(t);
        for x in cfg.choose(&[-0.5, 0.05, 0.6][..], &[-0.4, 0.45]).iter().copied() {
            let root = neck.on(t, x * 0.5, -0.25);
            let ll = (4.0 + 2.2 * (PI * t).sin()) * rng.uniform(0.8, 1.15);
            let d = (crest * 0.75 + v(x * 0.6 - 0.12, 0.9, 0.12) + rng.normal3(0.0, 0.09)).unit();
            let w = side * rng.uniform(-0.7, 0.7) + v(0.0, 0.0, rng.uniform(-0.3, 0.5));
            let pp = vec![
                root,
                root + d * ll * 0.35 + w * 0.3,
                root + d * ll * 0.7 - w * 0.5 + v(0.0, 0.3, -0.35),
                root + d * ll + w * 0.6 + v(0.0, 0.6, -0.5),
            ];
            f.add(limb(&pp, &[cfg.pick(0.72, 0.85), cfg.pick(0.78, 0.9), 0.6, tip], 5), 0.16);
        }
    }
    for x in [-0.6, 0.0, 0.6] {
        // forelock
        f.add(
            limb(
                &[
                    tt.p(v(x * 0.4, -0.2, 1.5)),
                    tt.p(v(x, 1.0, 1.9)),
                    tt.p(v(x * 1.5, 2.2, 1.55)),
                    tt.p(v(x * 1.7 + 0.2, 3.2, 1.5)),
                ],
                &[0.6, 0.55, 0.45, tip],
                5,
            ),
            0.12,
        );
    }
    // tail: sweeps up, back and down to the road
    let core = vec![
        HS.p(v(0.0, 12.6, 20.4)),
        v(0.3, 16.4, 17.8),
        v(0.9, 18.6, 14.0),
        v(0.7, 18.9, 9.0),
        v(-0.4, 18.2, 4.6),
        v(-0.8, 18.4, GR),
    ];
    f.add(limb(&core, &[1.05, 1.15, 1.5, 1.7, 1.5, 1.3], 6), 0.4);
    let n = cfg.choose(17, 11);
    for j in 0..n {
        let (a0, ph, e) = (2.0 * PI * j as f64 / n as f64, rng.uniform(0.0, 6.3), rng.uniform(0.75, 1.0));
        let mut pp = Vec::new();
        for (i, (c, q)) in core.iter().copied().zip([0.75, 1.15, 1.75, 2.0, 1.85, 2.3].into_iter()).enumerate() {
            let a = a0 + 0.35 * i as f64 + 0.3 * (ph + 1.7 * i as f64).sin();
            pp.push(c + v(a.cos() * 1.15, a.sin() * 0.8, 0.0) * q * (1.0 + 0.12 * (ph + 2.3 * i as f64).sin()));
        }
        if j % 3 == 0 {
            // some ends fly free
            pp = [&pp[..4], &[pp[4] + v(a0.cos() * 1.3, 0.5, 0.6)]].concat();
        } else {
            pp[5] = pp[5].with_z(GR + 0.2);
        }
        f.add(limb(&pp, &[0.55, 0.62, 0.6, 0.55, if j % 3 > 0 { tip * 1.2 * e } else { tip }], 6), 0.12);
    }
}

fn boot(cfg: &Cfg, f: &mut Field, s: f64) {
    let (hip, kn, an) = (PELV + v(s * 1.7, -0.2, -0.3), v(s * 6.0, 1.6, 27.2), v(s * 6.6, 4.4, 20.4));
    let d = (an - kn).unit();
    f.add(limb(&[hip, (hip + kn) / 2.0 + v(s * 0.4, 0.0, 0.5), kn], &[1.95, 1.75, 1.3], 7), 0.5);
    f.add(limb(&[kn + d * 0.2, kn + d * 3.0 + v(0.0, 0.25, 0.0), an], &[1.3, 1.2, 0.86], 6), 0.2);
    let mm = axes(d, SKEW);
    f.add(Cone(kn - d * 0.4, kn + d * 1.5, 1.62, 1.4), 0.08); // turned-over top
    f.sub(Ring(kn + d * 2.1, d.unit(), 1.5, 0.22), 0.12);
    let ff = v(s * 0.25, -1.0, 0.22).unit();
    f.add(limb(&[an + d * 0.5 - ff * 0.5, an + d * 0.95 + ff * 1.2, an + d * 1.0 + ff * 2.8], &[0.95, 0.86, 0.72], 5), 0.25);
    f.add(Cuboid(an + d * 1.55 - ff * 0.55, v(0.6, 0.6, 0.42), 0.1, M3([ff.cross(d).unit(), ff, d])), 0.08);
    for t in [0.55, 0.75] {
        f.sub(
            limb(
                &[kn + (an - kn) * t + mm.0[0] * 1.15 + v(0.0, -0.4, 0.0), kn + (an - kn) * t - mm.0[0] * 0.2 - ff * -1.1],
                &[0.16, 0.12],
                3,
            ),
            0.15,
        );
    }
    // stirrup, its leather and the spur
    let r = cfg.pick(0.34, 0.6);
    let c = an + d * 0.55 + ff * 1.7;
    f.add(Ring(c, ff.unit(), 1.2, r), 0.05);
    f.add(limb(&[c - d * 1.2, (c + kn) / 2.0 + ff * 0.8 - v(s * 0.9, 0.0, 0.0), HS.p(v(s * 3.7, 0.4, 20.4))], &[r, r], 6), 0.06);
    let h = an - ff * 0.9 + d * 0.3;
    f.add(limb(&[h + ff * 0.4, h - ff * 1.2 + v(0.0, 0.0, 0.1)], &[r, r], 2), 0.08);
    f.add(Ellipsoid(h - ff * 1.6 + v(0.0, 0.0, 0.1), v(0.32 + (if cfg.fdm { 0.2 } else { 0.0 }), 0.62, 0.62), M3::ID), 0.05);
}

/// Returns the top of the collar.
fn coat(cfg: &Cfg, f: &mut Field) -> V3 {
    let tw = rot(0.0, 0.0, -20.0); // chest wound up to the right
    let (bb, ll) = (tw * v(0.0, 1.0, 0.05), tw * v(1.0, 0.0, 0.0));
    f.add(
        Skin::new(&[
            (PELV, 2.8, 2.4, v(0.0, 1.0, 0.0)),
            (WAIST, 2.35, 2.0, v(0.0, 1.0, 0.0)),
            ((WAIST + CHEST) / 2.0, 2.8, 2.25, (bb + v(0.0, 1.0, 0.0)).unit()),
            (CHEST, 3.4, 2.45, bb),
            (CHEST * 0.4 + NECK * 0.6, 2.9, 1.9, bb),
            (NECK, 1.35, 1.3, bb),
        ]),
        0.5,
    );
    f.add(limb(&[SH_R, CHEST + v(0.0, 0.0, 2.3), SH_L], &[1.5, 1.7, 1.5], 5), 0.6);
    let up = (NECK - WAIST).unit();
    // frogging: rows of braid ending in knots, with buttons down the middle
    let r = cfg.pick(0.31, 0.45);
    let ax = |t: f64| WAIST + (NECK - WAIST) * t;
    for t in cfg.choose(&[0.1, 0.24, 0.38, 0.52, 0.66][..], &[0.14, 0.38, 0.62]).iter().copied() {
        let w = 0.55 + 0.35 * t;
        let pp = linspace(-1.0, 1.0, 9)
            .map(|q| on(f, ax(t) + up * 0.45 * q.abs(), -bb + ll * q * w * 1.5, 0.03, 5.0))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &[r, r], 3), 0.06);
        for p in [pp[0], pp[4], pp[pp.len() - 1]] {
            f.add(Sphere(p, r + 0.16), 0.05);
        }
    }
    // sash, with a knot and tails on the left hip
    let pp = linspace(0.0, 2.0 * PI, 25)
        .map(|a| on(f, WAIST + v(0.0, 0.0, -0.5), v(a.cos(), a.sin(), 0.0), 0.05, 5.0))
        .collect::<Vec<_>>();
    for z in [-0.35, 0.35] {
        f.add(limb(&pp.iter().copied().map(|p| p + v(0.0, 0.0, z)).collect::<Vec<_>>(), &[0.45, 0.45], 2), 0.12);
    }
    let k = on(f, WAIST + v(0.0, 0.0, -0.5), v(1.0, -0.5, 0.0), 0.1, 5.0);
    f.add(Sphere(k, 0.75), 0.1);
    for q in [0.0, 0.9] {
        f.add(
            limb(
                &[k, k + v(0.7, 0.7 + q, -1.6), k + v(1.4, 1.6 + 1.5 * q, -2.8), k + v(1.9, 3.0 + 1.8 * q, -3.6)],
                &[0.5, 0.6, 0.65, 0.5],
                5,
            ),
            0.08,
        );
    }
    // crossbelt over the back and chest
    let pp = linspace(0.0, 2.0 * PI, 29)
        .map(|a| on(f, ax(0.5) + up * 2.1 * a.sin(), -bb * a.cos() * 0.999 + ll * a.sin(), 0.0, 5.0))
        .collect::<Vec<_>>();
    f.add(limb(&pp, &[0.42, 0.42], 2), 0.12);
    // collar standing open round the stump
    let (c0, c1) = (NECK - up * 0.5, NECK + up * 2.6);
    let mm = axes(up, SKEW);
    let cfg = *cfg;
    let collar = move |p: V3| {
        let q = v(p[0] - c0[0], p[1] - c0[1], p[2] - c0[2]);
        let [x, y, z] = (mm.inv(q)).0;
        let fw = -(bb[0] * (p[0] - c0[0]) + bb[1] * (p[1] - c0[1])) / ((x * x + y * y).sqrt() + 1e-06); // 1 = in front
        let rr = 1.75 + 0.28 * z.clamp(0.0, 4.0);
        let top = cfg.pick(3.5, 3.2) - 1.7 * fw.clamp(0.0, 1.0).powi(2) + 0.25 * (-fw).clamp(0.0, 1.0);
        let gap = ((fw - 0.93) / 0.07).clamp(0.0, 1.0) * (z - 0.9).clamp(0.0, 1.0) * cfg.pick(1.2, 0.0);
        let th = cfg.pick(0.44, 0.7);
        smax(((x * x + y * y).sqrt() - rr).abs() - th + gap, (z - top).max(-z - 0.6), 0.12) * 0.85
    };
    f.add(Func(collar, c0 - V3::splat(5.0), c0 + V3::splat(5.0)), 0.12);
    let stump = move |p: V3| {
        // cut level
        let q = v(p[0] - NECK[0], p[1] - NECK[1], p[2] - NECK[2]);
        let [x, y, z] = (mm.inv(q)).0;
        smax((x * x + y * y).sqrt() - cfg.pick(1.15, 1.25), (z - 1.6).max(-z - 1.0), 0.12)
    };
    f.add(Func(stump, NECK - V3::splat(2.5), NECK + V3::splat(2.5)), 0.1);
    let s = NECK + up * 1.55;
    if !cfg.fdm {
        f.sub(Ring(s, up.unit(), 0.72, 0.2), 0.08);
    }
    f.add(Sphere(s + bb * 0.1, 0.46), 0.05); // neck bone
    c1
}

fn arms(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    for [sh, el, wr] in [[SH_R, EL_R, WR_R], [SH_L, EL_L, WR_L]] {
        f.add(limb(&[sh, (sh + el) / 2.0, el], &[1.7, 1.4, 1.22], 6), 0.45);
        f.add(limb(&[el, (el + wr) / 2.0, wr], &[1.22, 1.2, 0.95], 6), 0.25);
        let d = (wr - el).unit();
        let mm = axes(d, SKEW);
        for [t, w] in [[0.12, 0.4], [0.24, 2.4]] {
            // creases inside the elbow
            for [a, b] in [[el, wr], [el, sh]] {
                let c = a + (b - a) * t;
                let o = ((wr - el) / 2.0 + (sh - el) / 2.0).unit();
                let s = o.cross(d);
                f.sub(
                    limb(
                        &[-0.9_f64 + 0.1_f64 * w, 0.0, 0.9]
                            .into_iter()
                            .map(|q| c + (o * q.cos() + s * q.sin()) * 1.28)
                            .collect::<Vec<_>>(),
                        &[0.08, 0.2, 0.08],
                        4,
                    ),
                    0.18,
                );
            }
        }
        f.add(Cone(el + (wr - el) * 0.52, wr - d * 0.5, 1.4, 1.72), 0.06); // deep cuff
        if !cfg.fdm {
            // its open mouth
            f.sub(Cone(wr + d * 0.75, wr + d * 1.6, 1.1, 1.2), 0.06);
        }
        f.add(limb(&[el * 0.4 + wr * 0.6, wr + d * 0.8], &cfg.choose([0.9, 0.8], [1.0, 1.0]), 2), 0.1);
        for q in [-0.5, 0.5] {
            // cuff buttons
            f.add(Sphere(on(f, el + (wr - el) * 0.72, mm.0[0] + mm.0[1] * q, 0.0, 4.0), cfg.pick(0.32, 0.45)), 0.04);
        }
        let o = (sh - CHEST + v(0.0, 0.0, 1.0)).unit(); // epaulette with a fringe
        let c = sh + v(0.0, 0.0, 1.0);
        f.add(
            Ellipsoid(c, v(1.75, 1.5, cfg.pick(0.6, 0.75)), {
                let (x, y, z) = frame(o + v(0.0, 0.0, 2.0), UP);
                M3([x, y, z])
            }),
            0.08,
        );
        let vv = v(o[0], o[1], 0.0).unit();
        for a in linspace(-80.0, 80.0, cfg.choose(8, 5)).map(f64::to_radians).collect::<Vec<_>>() {
            let u = rot(0.0, 0.0, a.to_degrees()) * vv;
            f.add(
                limb(&[c + u * 1.3 + v(0.0, 0.0, 0.1), c + u * 1.85 - v(0.0, 0.0, 0.9)], &vec![cfg.pick(0.34, 0.5); 2], 2),
                0.05,
            );
        }
    }
    // right hand under the pumpkin, fingers spread up its sides
    let (p, r) = (PUMP.p(v(0.0, 0.0, -0.2)), 3.6);
    let d = (p - WR_R).unit();
    let palm = WR_R + d * 1.0;
    let mm = axes(d, v(1.0, 0.2, 0.0));
    f.add(Ellipsoid(palm, v(1.35, 1.25, 0.95), mm), 0.25);
    for a in [-150.0_f64, -115.0, -80.0, -45.0, 60.0] {
        let u = mm.0[0] * a.to_radians().cos() + mm.0[1] * a.to_radians().sin();
        f.add(
            limb(
                &[
                    vec![palm + u * 0.8],
                    [0.55_f64, 0.85, 1.1].into_iter().map(|q| p + (-d * q.cos() + u * q.sin()) * (r + 0.1)).collect::<Vec<_>>(),
                ]
                .concat(),
                &[0.52, 0.52, 0.48, cfg.pick(0.42, 0.52)],
                5,
            ),
            0.08,
        );
    }
}

fn sabre(cfg: &Cfg, f: &mut Field) {
    let hl = WR_L + (WR_L - EL_L).unit() * 1.1;
    let d0 = v(0.62, -0.42, 0.66).unit();
    f.apply_ops(&{
        let (a, b) = pose::fist(cfg, hl, d0, (WR_L - EL_L).unit(), 1.12);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    let side = d0.cross(v(0.0, 0.0, 1.0)).unit();
    let cv = d0.cross(side).unit(); // the blade curves this way
    let cv = if cv[2] < 0.0 { cv } else { -cv };
    let hilt = hl + d0 * 1.35;
    f.add(limb(&[hl - d0 * 1.7, hilt], &[0.52, 0.52], 2), 0.05);
    f.add(Sphere(hl - d0 * 1.8, 0.72), 0.08);
    f.add(Ellipsoid(hilt, v(1.35, 1.1, 0.42), M3([cv, side, d0])), 0.08);
    // knuckle bow
    f.add(
        limb(
            &[hilt + cv * 1.1, hl + cv * 1.75 + d0 * 0.4, hl + cv * 1.55 - d0 * 0.9, hl - d0 * 1.8],
            &vec![cfg.pick(0.34, 0.52); 2],
            5,
        ),
        0.08,
    );
    let (ll, hw, ht) = (14.5, 0.78, cfg.pick(0.36, 0.56));
    let cfg = *cfg;
    let blade = move |p: V3| {
        let q = v(p[0] - hilt[0], p[1] - hilt[1], p[2] - hilt[2]);
        let [a, b, c] = [d0, cv, side].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2]);
        let t = (a / ll).clamp(0.0, 1.0);
        let b = b + 1.9 * t * t - 0.0; // sabre curve, tip rising
        let w = hw * (1.0 - 0.25 * t);
        let lo = (b - w).max(-b - w + ((t - 0.86) / 0.14).clamp(0.0, 1.0) * cfg.pick(1.3, 0.6));
        let th = ht * (1.0 - cfg.pick(0.45, 0.2) * (b / w).clamp(0.0, 1.0)).clamp(0.3, 1.0)
            - (if t < 0.8 { cfg.pick(0.14, 0.0) * (-((b + 0.2) / 0.2).powi(2)).exp() } else { 0.0 });
        smax(smax(lo, c.abs() - th, 0.1), (a - ll).max(-a), 0.1) * 0.85
    };
    let e = hilt + d0 * ll;
    f.add(Func(blade, hilt.min(e) - V3::splat(3.0), hilt.max(e) + V3::splat(3.0)), 0.04);
}

/// Skirts of the coat over the croup, and the cape.
fn cloths(cfg: &Cfg, f: &mut Field) {
    let h = cfg.pick(0.4, 0.7);
    for s in [-1.0, 1.0] {
        f.add(
            yokai::cloth(
                cfg,
                &[v(s * 2.0, 5.6, 32.0), v(s * 2.9, 7.2, 31.8), v(s * 2.0, 9.4, 31.6)],
                &[v(s * 5.4, 7.6, 25.6), v(s * 7.0, 11.8, 24.4), v(s * 5.2, 17.4, 25.0)],
                &Drape {
                    wave: 0.55,
                    n: 2.0,
                    rag: 0.35,
                    seed: 1.0 + s,
                    belly: 0.9,
                    out: v(s, 0.0, 0.5),
                    size: 13.0,
                    half: Some(h),
                },
            ),
            0.2,
        );
    }
    f.add(
        yokai::cloth(
            cfg,
            &[v(-5.6, 7.8, 40.0), v(-3.2, 8.4, 40.6), v(-1.0, 7.4, 41.0), v(1.4, 6.6, 40.4), v(3.2, 5.6, 39.4)],
            &[v(-13.2, 17.4, 35.2), v(-7.0, 21.4, 31.4), v(-1.0, 22.6, 33.6), v(4.4, 21.8, 30.6), v(9.6, 19.0, 34.4)],
            &Drape { wave: 1.35, n: 2.0, rag: 0.75, seed: 0.6, belly: 1.6, out: v(0.0, 0.5, 1.0), size: 26.0, half: Some(h) },
        ),
        0.3,
    );
    f.add(limb(&[SH_R + v(0.4, 0.2, 1.1), CHEST + v(0.0, 1.9, 3.6), SH_L + v(-0.2, 0.8, 1.1)], &[0.75, 0.8, 0.75], 5), 0.2);
}

/// Ribbed pumpkin.
fn gourd(f: &mut Field, ll: Local, r: f64, seed: f64, k: f64) {
    let b = ll.sphere(v(0.0, 0.0, 0.0), r * 1.1);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let rho = (x * x + y * y).sqrt();
        let w = (5.0 * y.atan2(x) + seed).cos().abs();
        let prof = (rho.powi(2) + (z / 0.9 + 0.35 * r * (-(rho / (0.35 * r)).powi(2)).exp() * sign(z)).powi(2)).sqrt();
        (prof - r * (1.0 - 0.11 * (1.0 - (w * 1.9).clamp(0.0, 1.0).powf(0.6)) * (rho / r).clamp(0.0, 1.0))) * 0.75
    };
    let (lo, hi) = b.bbox();
    f.add(Func(fn_, lo, hi), k);
}

/// Convex polygon in the local x-z plane (counter-clockwise from the front), cut from y0 to y1.
fn prism(ll: &Local, poly: &[[f64; 2]], y0: f64, y1: f64) -> impl Prim {
    let sides = poly.iter().zip(poly.iter().cycle().skip(1)).map(|(&[x, z], b)| {
        let (dx, dz) = (b[0] - x, b[1] - z);
        let len = dx.hypot(dz);
        [x, z, dz / len, -dx / len]
    });
    let (ll, sides) = (*ll, sides.collect::<Vec<_>>());
    let lo = ll.p(v(0.0, (y0 + y1) / 2.0, 0.0)) - V3::splat(5.0);
    let cut = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        sides.iter().fold((y0 - y).max(y - y1), |d, [a, b, nx, nz]| d.max(nx * (x - a) + nz * (z - b)))
    };
    Func(cut, lo, lo + V3::splat(10.0))
}

fn face(cfg: &Cfg, f: &mut Field, ll: &Local, r: f64, depth: f64) {
    let s = r / 3.5;
    for x in [-1.0_f64, 1.0] {
        let mut eye = [[0.55, 0.35], [2.0, 0.6], [1.75, 1.75]].map(|[a, b]| [x * a * s, b * s]);
        if x < 0.0 {
            eye.reverse(); // so that it stays counter-clockwise
        }
        f.sub(prism(ll, &eye, -r - 1.0, -r + depth), 0.05);
    }
    f.sub(prism(ll, &[[-0.4 * s, -0.35 * s], [0.4 * s, -0.35 * s], [0.0, 0.35 * s]], -r - 1.0, -r + depth * 0.8), 0.05);
    // a sneering mouth: a strip of quads rising at the corners, with teeth left standing
    let xx = linspace(-2.15, 2.15, 9).map(|t| t * s).collect::<Vec<_>>();
    let lo = |x: f64| (cfg.pick(-2.0, -1.75) + 0.3 * (x / s).powi(2)) * s;
    let hi = |x: f64| (-0.85 + 0.17 * (x / s).powi(2) + (if x.abs() < 2.0 * s { 0.15 } else { -0.15 })) * s;
    for i in 0..8 {
        let (a, b) = (xx[i], xx[i + 1]);
        let tooth = !cfg.fdm && (i == 2 || i == 5);
        let up = i == 4 || i == cfg.choose(1, 3);
        let zl = |x: f64| lo(x) + (if tooth { 0.62 * s } else { 0.0 });
        let zh = |x: f64| hi(x) - (if up { 0.6 * s } else { 0.0 });
        f.sub(
            prism(ll, &[[a - 0.02, zl(a)], [b + 0.02, zl(b)], [b + 0.02, zh(b)], [a - 0.02, zh(a)]], -r - 1.0, -r + depth),
            0.03,
        );
    }
}

fn lantern(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    gourd(f, *PUMP, 3.9, 0.3, 0.1);
    face(cfg, f, &PUMP, 3.75, cfg.pick(1.9, 1.5));
    // lid blown off by the fire: a ring of ragged rind and flames streaming back
    let tip = cfg.pick(0.31, 0.52);
    let n = cfg.choose(13, 9);
    for j in 0..n {
        let a = 2.0 * PI * j as f64 / n as f64 + 0.2;
        let q = if j % 2 == 1 { 1.0 } else { 0.45 };
        let p = PUMP.p(v(a.cos() * 1.5 * q, a.sin() * 1.5 * q + 0.4, 2.7));
        let ll = (4.2 + 3.0 * (0.5 + 0.5 * a.sin()) + (if j % 2 == 0 { 1.6 } else { 0.0 })) * rng.uniform(0.85, 1.1);
        let o = v(a.cos() * 0.35, 0.55 + 0.25 * a.sin(), 0.8);
        let w = o.cross(v(0.3, 1.0, 0.1)).unit() * rng.uniform(0.5, 0.9) * (-1.0_f64).powf(j as f64);
        f.add(
            limb(
                &[p, p + o * ll * 0.3 + w * 0.7, p + o * ll * 0.62 - w * 0.6, p + o * ll * 0.98 + w * 0.5],
                &[1.0, cfg.pick(0.95, 1.05), 0.62, tip],
                6,
            ),
            0.25,
        );
    }
}

fn ground(f: &mut Field, rr: f64, seed: u64) {
    let (n1, n2) = (Noise2::new(5.0, seed), Noise2::new(1.7, seed + 1));
    let height = heightfield(Style::Earth, seed + 3);
    let fn_ = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let e = p[1] + 0.9 * n1.at(p[0], p[1]) + 0.004 * p[0] * p[0];
        let mut road = GR - 0.25 + 0.9 * height(p[0], p[1]);
        for s in [-1.0, 1.0] {
            // cart ruts
            road -= 0.35 * (-((p[0] - s * 6.6 - 0.5 * n1.at(p[1], p[1] * 0.0 + 3.0)) / 0.7).powi(2)).exp();
        }
        let mut wat = WATER + 0.16 * (2.1 * p[1] + 1.5 * n1.at(p[0], p[1]) + 0.5 * p[0]).sin() + 0.1 * n2.at(p[0], p[1]);
        for _ in 0..2 {
            // water parting round the bridge posts
            let d = (p[0].abs() - 9.6).hypot(p[1] + 14.5);
            wat += 0.06 * (2.0 * PI * d / 1.5).sin() * (-d / 3.5).exp();
        }
        let b = smoothstep(-6.2, -3.6, e);
        let h = wat * (1.0 - b) + road * b;
        let q = ((rr - 0.2 - r) / 1.0).clamp(0.0, 1.0);
        (p[2] - h * q.sqrt()) * 0.6
    };
    f.add(Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 2.8)), 0.0);
}

fn bridge(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // beams and shadow under the deck
    f.add(Cuboid(v(0.0, cfg.pick(-14.0, -14.4), 0.5), v(cfg.pick(8.8, 10.0), cfg.pick(10.4, 10.8), 0.95), 0.0, M3::ID), 0.0);
    let (mut n, mut y) = (0, -3.4);
    while y > -23.5 {
        let w = rng.uniform(0.95, 1.15);
        let (mut x0, x1) = (-9.6 + rng.uniform(-0.5, 0.4), 9.6 + rng.uniform(-0.4, 0.5));
        if n == 4 {
            x0 = -3.2; // a plank stove in
        }
        let c = v((x0 + x1) / 2.0, y - w, DECK - 0.45 + rng.uniform(-0.1, 0.08));
        let mm = rot(rng.uniform(-2.0, 2.0), rng.uniform(-0.5, 0.5), rng.uniform(-0.8, 0.8));
        f.add(Cuboid(c, v((x1 - x0) / 2.0, w - cfg.pick(0.1, 0.16), 0.5), 0.12, mm), 0.0);
        for _ in 0..cfg.choose(3, 0) {
            // grain
            let (q, u) = (rng.uniform(-0.6, 0.6), rng.uniform(-7.0, 5.0));
            f.sub(
                limb(
                    &[
                        c + mm * v(u, q, 0.52),
                        c + mm * v(u + 1.5, q + 0.12, 0.52),
                        c + mm * v(u + rng.uniform(2.5, 5.0), q, 0.52),
                    ],
                    &[0.05, 0.13, 0.05],
                    4,
                ),
                0.05,
            );
        }
        for x in [-8.3, 8.3] {
            if (x0 + 0.4) < x && x < x1 - 0.4 {
                f.add(Sphere(c + mm * v(x - c[0], 0.0, 0.45), cfg.pick(0.34, 0.5)), 0.03);
            }
        }
        y -= 2.0 * w;
        n += 1;
    }
    if !cfg.fdm {
        // splinter of the broken plank
        f.add(limb(&[v(-3.6, -12.8, 1.7), v(-2.6, -12.9, 2.6), v(-1.9, -13.1, 3.0)], &[0.55, 0.45, 0.31], 4), 0.1);
    }
    let beam = |f: &mut Field, a: V3, b: V3, hw: f64, ht: f64| {
        let mm = axes(b - a, v(0.0, 0.1, 1.0));
        let ll = (b - a).len();
        f.add(Cuboid((a + b) / 2.0, v(hw, ht, ll / 2.0), 0.12, mm), 0.05);
        for q in if hw > 0.7 && !cfg.fdm { &[-0.35, 0.3][..] } else { &[] } {
            for s in [-1.0, 1.0] {
                for e in [0, 1] {
                    let o = mm.0[e] * s * hw + mm.0[1 - e] * *q * hw;
                    f.sub(
                        limb(&[a + (b - a) * 0.12 + o, (a + b) / 2.0 + o * 1.03, a + (b - a) * 0.86 + o], &[0.05, 0.11, 0.05], 3),
                        0.05,
                    );
                }
            }
        }
    };
    let jag = |f: &mut Field, rng: &mut Rng, p: V3, d: V3, r: f64, m: usize| {
        // splintered end
        for j in 0..m {
            let o = axes(d, SKEW) * v((1.6 * j as f64).cos() * r * 0.55, (1.6 * j as f64).sin() * r * 0.55, 0.0);
            f.add(
                Cone(p + o - d.unit() * 0.6, p + o * 1.1 + d.unit() * rng.uniform(0.6, 1.7), r * 0.5, cfg.pick(0.3, 0.45)),
                0.05,
            );
        }
    };
    let pw = 0.85;
    for x in [-10.0, 10.0] {
        beam(f, v(x, -5.6, -0.3), v(x * 1.01, -5.6, 9.0), pw, pw);
        f.add(Cone(v(x * 1.01, -5.6, 8.9), v(x * 1.01, -5.6, 9.6), 1.05, 0.5), 0.08);
    }
    beam(f, v(-10.0, -14.0, -0.3), v(-10.1, -14.0, 8.4), pw, pw);
    f.add(Cone(v(-10.1, -14.0, 8.3), v(-10.1, -14.0, 9.0), 1.05, 0.5), 0.08);
    beam(f, v(-10.0, -20.6, -0.3), v(-10.0, -20.6, 7.6), pw, pw);
    beam(f, v(-10.1, -5.4, 7.6), v(-10.1, -20.6, 6.6), 0.55, 0.7);
    beam(f, v(-10.1, -5.4, 4.9), v(-10.1, -20.6, 4.3), 0.5, 0.6);
    // the other side is broken: a post snapped short, a stub of rail, the rail itself in the brook
    beam(f, v(10.0, -14.0, -0.3), v(10.5, -14.2, 4.0), pw, pw);
    jag(f, rng, v(10.5, -14.2, 4.0), v(0.1, 0.0, 1.0), pw, 4);
    beam(f, v(10.1, -5.4, 7.4), v(10.2, -9.0, 6.9), 0.55, 0.7);
    jag(f, rng, v(10.2, -9.0, 6.9), v(0.0, -1.0, -0.1), 0.62, 4);
    beam(f, v(12.6, -17.6, 0.2), v(18.6, -9.0, 1.1), 0.6, 0.7);
    jag(f, rng, v(12.6, -17.6, 0.2), v(-0.6, -0.8, 0.0), 0.62, 4);
}

/// On the planks: the schoolmaster's hat and the pumpkin that hit it.
fn relics(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let hh = Local { c: v(4.2, -15.0, DECK + 0.5), r: rot(-9.0, 12.0, 28.0), s: 1.0 };
    let t = cfg.pick(0.42, 0.6);
    let brim = move |p: V3| {
        let V3([x, y, z]) = hh.inv(p);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        smax(r - 3.7, (z - 0.035 * r * r * (2.0 * a + 0.5).cos() - 0.25).abs() - t, 0.25) * 0.8
    };
    f.add(Func(brim, hh.c - V3::splat(4.6), hh.c + V3::splat(4.6)), 0.1);
    f.add(hh.cone(v(0.0, 0.0, 0.6), v(0.1, 0.1, 2.3), 1.95, 1.6), 0.15);
    f.sub(hh.ell(v(0.1, 0.0, 4.1), v(1.2, 0.6, 0.7), M3::ID), 0.25);
    f.add(Ring(hh.p(v(0.0, 0.0, 1.0)), hh.r.0[2].unit(), 1.95, cfg.pick(0.3, 0.42)), 0.05);
    f.add(hh.cuboid(v(0.0, -2.15, 1.0), v(0.6, 0.28, 0.55), 0.08, M3::ID), 0.03);
    // smashed pumpkin: half a shell on its side, jagged round the break, with shards and pulp
    let pp = Local { c: v(-4.0, -17.4, DECK + 1.9), r: rot(-28.0, 14.0, 24.0), s: 1.0 };
    gourd(f, pp, 2.9, 0.8, 0.05);
    f.sub(pp.ell(v(0.0, 0.0, 1.7), v(cfg.pick(1.95, 1.4), cfg.pick(1.95, 1.4), 3.0), M3::ID), 0.08);
    let n = cfg.choose(7, 4);
    for j in 0..n {
        let a = 2.0 * PI * j as f64 / n as f64;
        f.sub(
            pp.cone(
                v(a.cos() * 1.2, a.sin() * 1.2, 0.95 + 0.5 * (j % 2) as f64),
                v(a.cos() * 4.0, a.sin() * 4.0, 1.4 + 0.5 * (j % 2) as f64),
                0.75,
                1.0,
            ),
            0.06,
        );
    }
    f.sub(pp.cuboid(v(0.0, 0.0, 3.6), v(4.0, 4.0, 2.2), 0.0, M3::ID), 0.05);
    for (x, y, a) in [(-0.4, -13.8, 20.0), (0.6, -18.8, 130.0), (-7.0, -13.0, 250.0), (1.4, -21.0, 60.0), (-7.2, -20.4, 310.0)] {
        let c = lay(f, x, y, 0.15, 9.0);
        f.add(Ellipsoid(c, v(1.15, 0.75, 0.42 + (if cfg.fdm { 0.1 } else { 0.0 })), rot(14.0, -10.0, a)), 0.05);
    }
    for _ in 0..cfg.choose(12, 5) {
        let (x, y) = (rng.uniform(-6.5, 1.0), rng.uniform(-21.0, -14.0));
        f.add(
            Ellipsoid(
                lay(f, x, y, 0.05, 9.0),
                if !cfg.fdm { v(0.42, 0.3, 0.32) } else { v(0.6, 0.55, 0.5) },
                rot(0.0, 0.0, rng.uniform(0.0, 180.0)),
            ),
            0.04,
        );
    }
}

fn churchyard(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ss = Local { c: v(-13.6, 11.6, GR - 0.6), r: rot(-9.0, -7.0, -14.0), s: 1.0 };
    f.add(ss.cuboid(v(0.0, 0.0, 4.6), v(3.3, 0.85, 4.6), 0.15, M3::ID), 0.1);
    f.add(Cone(ss.p(v(0.0, -0.0, 9.0)), ss.p(v(0.0, 0.0, 9.1)), 0.85, 0.85), 0.1);
    let arch = move |p: V3| {
        // tympanum with shoulders
        let V3([x, y, z]) = ss.inv(p);
        smax((x * x + (z - 9.1).powi(2)).sqrt() - 2.35, y.abs() - 0.85, 0.15)
    };
    f.add(Func(arch, ss.p(v(0.0, 0.0, 9.1)) - V3::splat(3.2), ss.p(v(0.0, 0.0, 9.1)) + V3::splat(3.2)), 0.12);
    let y = -0.85;
    f.add(ss.ell(v(0.0, y, 9.6), v(1.0, 0.55, 1.0), M3::ID), 0.06); // winged skull
    f.add(ss.cuboid(v(0.0, y, 8.7), v(0.55, 0.45, 0.5), 0.15, M3::ID), 0.12);
    for x in [-1.0_f64, 1.0] {
        f.sub(ss.ell(v(x * 0.42, y - 0.5, 9.6), v(0.27, 0.4, 0.3), M3::ID), 0.04);
        for j in 0..cfg.choose(4, 2) {
            let z = 8.9 - j as f64 * cfg.pick(0.55, 0.9);
            f.add(
                limb(
                    &[
                        ss.p(v(x * 0.7, y, 8.9 - 0.2 * j as f64)),
                        ss.p(v(x * (1.7 - 0.1 * j as f64), y - 0.05, z + 0.35)),
                        ss.p(v(x * (2.75 - 0.25 * j as f64), y, z - 0.35)),
                    ],
                    &[0.34, 0.42, cfg.pick(0.31, 0.5)],
                    4,
                ),
                0.05,
            );
        }
    }
    f.sub(ss.cuboid(v(0.0, y - 0.35, 8.95), v(0.13, 0.4, 0.14), 0.0, M3::ID), 0.03);
    for (j, w) in cfg.choose(&[2.3, 1.7, 2.1, 1.3][..], &[2.2, 1.6]).iter().copied().enumerate() {
        // epitaph
        let z = 5.9 - cfg.pick(1.05, 1.5) * j as f64;
        let mut x = -w;
        while x < w - 0.2 {
            let ll = rng.uniform(0.4, 1.0);
            f.sub(
                ss.cuboid(v((x + ll / 2.0).min(w), y, z), v(ll / 2.0, cfg.pick(0.2, 0.22), cfg.pick(0.16, 0.24)), 0.03, M3::ID),
                0.03,
            );
            x += ll + 0.32;
        }
    }
    f.sub(
        limb(
            &[ss.p(v(3.4, y - 0.1, 7.2)), ss.p(v(2.2, y - 0.05, 6.4)), ss.p(v(1.9, y - 0.1, 5.0)), ss.p(v(0.7, y - 0.05, 3.2))],
            &[0.32, 0.2, 0.16, 0.08],
            4,
        ),
        0.05,
    );
    f.sub(ss.sphere(v(3.5, -0.4, 8.6), 1.0), 0.12);
    f.add(Ellipsoid(ss.p(v(0.0, -0.8, 0.8)), v(4.6, 2.4, 0.9), M3::ID), 0.5);
    // pumpkins on the vine
    for [x, y, r, a] in [[14.4, 8.6, 2.7, 20.0], [17.6, 3.6, 1.9, 100.0], [11.4, 14.2, 1.7, 200.0]] {
        let ll = Local { c: v(x, y, GR + r * 0.72), r: rot(12.0, -8.0, a), s: 1.0 };
        gourd(f, ll, r, a, 0.1);
        f.add(
            limb(
                &[ll.p(v(0.0, 0.0, r * 0.55)), ll.p(v(0.1, 0.0, r * 0.95)), ll.p(v(0.7, 0.2, r * 1.2))],
                &[0.62, 0.45, cfg.pick(0.42, 0.55)],
                4,
            ),
            0.12,
        );
    }
    let vv = vec![[9.4, 17.0], [12.6, 11.6], [16.6, 11.0], [17.6, 6.6], [15.0, 4.4], [15.6, 0.6], [19.2, -0.6]];
    f.add(
        limb(
            &vv.iter().copied().map(|[x, y]| lay(f, x, y, 0.15, 3.4).with_z(GR + 0.35)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.4, 0.55); 2],
            8,
        ),
        0.1,
    );
    for (x, y, a) in [(9.0, 16.2, 0.0), (17.4, 9.6, 140.0), (14.0, 2.6, 60.0), (19.0, 1.2, 260.0), (13.4, 17.4, 200.0)] {
        // lobed leaves
        let c = lay(f, x, y, 0.35, 9.0);
        for q in [-55.0, 0.0, 55.0] {
            let u = rot(0.0, 0.0, a + q) * v(0.85, 0.0, 0.1);
            f.add(Ellipsoid(c + u, v(1.15, 0.75, cfg.pick(0.34, 0.52)), rot(0.0, -8.0, a + q)), 0.1);
        }
    }
    for _ in 0..cfg.choose(26, 9) {
        // fallen leaves on the road
        let (x, y) = (rng.uniform(-20.0, 12.0), rng.uniform(-2.5, 21.0));
        if x.hypot(y) > 21.5
            || (x + 13.6).hypot(y - 11.6) < 4.0
            || LEGS.iter().any(|(q, hind)| *hind && (x - q[3][0]).hypot(y - q[3][1]) < 1.9)
            || x.hypot(y - 18.4) < 3.2
        {
            continue;
        }
        let a = rng.uniform(0.0, 360.0);
        f.add(
            Ellipsoid(
                lay(f, x, y, 0.1, 3.4),
                v(1.0, 0.55, cfg.pick(0.32, 0.5)),
                rot(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), a),
            ),
            0.05,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1031;
    let diam = 50.0;
    let (rr, _, _) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 62.5, 0.1);
    let neck = body(&mut f);
    for ((pp, hind), toe) in LEGS.iter().zip([v(0.0, -1.0, 0.0), v(0.0, -1.0, 0.0), v(0.0, -0.8, -0.6), v(0.0, -0.45, 0.9)]) {
        leg(cfg, &mut f, *pp, *hind, if *hind { [1.7, 0.9] } else { [1.45, 0.92] }, toe);
    }
    tack(cfg, &mut f);
    let (tt, bits) = head(cfg, &mut f);
    reins(cfg, &mut f, bits);
    hair(cfg, &mut f, &neck, &tt, &mut rng);
    for s in [-1.0, 1.0] {
        boot(cfg, &mut f, s);
    }
    let top = coat(cfg, &mut f);
    cloths(cfg, &mut f);
    arms(cfg, &mut f, &mut rng);
    lantern(cfg, &mut f, &mut rng);
    sabre(cfg, &mut f);
    ground(&mut f, rr, seed);
    bridge(cfg, &mut f, &mut rng);
    relics(cfg, &mut f, &mut rng);
    churchyard(cfg, &mut f, &mut rng);
    let head_top = top[2] + 0.8;
    figure(yokai::finish(cfg, &mut f, diam, 0.012)?, &[("head_top", head_top)])
}
