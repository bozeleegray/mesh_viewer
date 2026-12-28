//! Court Herald (#1723), Medium NPC, 25 mm base: a half-elf herald sounding a guest's arrival on the long trumpet.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common;
use crate::kits::courtly::{cyl, hand, ring};
use crate::kits::human::Pchip;
use crate::kits::monster::loft::{Loft, cord, lock};
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const LIPS: V3 = v(1.887353814682204, -1.7990825408831062, 23.14219083138556);
/// the trumpet points along this
const AIM: V3 = v(0.5512970739807758, -0.4811319918377679, 0.6816036551035046);
/// across the hanging banner
const FLAT: V3 = v(-0.6575342465753424, -0.7534246575342466, 0.0);
/// tabard: depth in front and behind
const Z_T: [f64; 7] = [6.0, 9.0, 12.4, 15.0, 17.2, 18.8, 19.8];
static T_F: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(Z_T.to_vec(), vec![4.3, 3.7, 3.05, 3.35, 3.2, 2.35, 1.5]));
static T_B: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(Z_T.to_vec(), vec![4.6, 4.0, 3.35, 3.2, 3.2, 2.6, 1.8]));
const T_Y: f64 = 0.5;
/// half width of a panel
static T_W: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(Z_T.to_vec(), vec![4.0, 3.55, 3.1, 3.2, 3.2, 2.9, 2.3]));

/// Rotation matrix whose third column is w and whose second is as near to `hint` as it can be.
fn axes(w: V3, hint: V3) -> M3 {
    let w = w.unit();
    let vv = (hint - w * hint.dot(w)).unit();
    M3([vv.cross(w), vv, w])
}

fn local(c: V3, r: M3) -> Local {
    Local { c, r, s: 1.0 }
}

// ------------------------------------------------------------------ relief on cloth
/// Fleur-de-lis; at(x, z) gives the point on the cloth.
fn lily(cfg: &Cfg, f: &mut Field, at: &dyn Fn(f64, f64) -> V3, s: f64) {
    let (t, r) = (cfg.pick(0.26, 0.36), cfg.pick(0.3, 0.42));
    let rows: Vec<[f64; 6]> = [(-0.55, 0.3), (0.35, 0.62), (1.0, 0.45), (1.6, 0.16)]
        .into_iter()
        .map(|(z, w)| {
            let q = at(0.0, z * s);
            [q[0], q[1], q[2], t, w * s, w * s]
        })
        .collect();
    f.add(Loft::new(&rows, Some(v(1.0, 0.0, 0.0)), 12).blade(0.0), 0.04);
    let line = |x: f64, pts: &[(f64, f64)]| pts.iter().map(|&(u, z)| at(x * u * s, z * s)).collect::<Vec<_>>();
    for x in [-1.0, 1.0] {
        f.add(cord(&line(x, &[(0.22, -0.5), (0.55, 0.35), (1.05, 0.75), (1.35, 0.3)]), &[r * 0.9, r, r, r]), 0.04);
        f.add(cord(&line(x, &[(0.1, -0.6), (0.4, -1.05), (0.75, -1.2)]), &[r, r, r * 0.9]), 0.04);
    }
    f.add(cord(&[at(0.0, -0.6 * s), at(0.0, -1.5 * s)], &[r, r]), 0.04);
    f.add(cord(&[at(-0.75 * s, -0.58 * s), at(0.0, -0.58 * s), at(0.75 * s, -0.58 * s)], &[r; 3]), 0.03);
}

/// Castle tower with three merlons, a door and a wider foot; n(x) is which way is out.
fn tower(cfg: &Cfg, f: &mut Field, at: &dyn Fn(f64, f64) -> V3, n: &dyn Fn(f64) -> V3, s: f64) {
    let h = cfg.pick(0.3, 0.42);
    let mut block = |x: f64, z: f64, w: f64, t: f64| {
        let q = n(x);
        f.add(Cuboid(at(x * s, z * s), v(w * s, h, t * s), 0.06, M3([q.cross(UP), q, UP])), 0.03);
    };
    block(0.0, -0.2, 0.72, 1.05);
    block(0.0, -1.2, 1.0, 0.28);
    block(0.0, 0.75, 1.0, 0.28);
    for x in [-0.76, 0.0, 0.76] {
        block(x, 1.25, 0.24, 0.3);
    }
    let q = n(0.0);
    let r = cfg.pick(0.24, 0.26);
    f.sub(Cone(at(0.0, -1.0 * s) + q * h, at(0.0, -0.45 * s) + q * h, r, r), 0.03);
}

// ------------------------------------------------------------------ body
/// Outer face of the tabard; sg = -1 in front, 1 behind. Soft folds deepen toward the hem.
fn cloth_y(x: f64, z: f64, sg: f64) -> f64 {
    let zz = z.clamp(Z_T[0], Z_T[6]);
    let dep = (if sg < 0.0 { &T_F } else { &T_B }).at(zz);
    let fold = 0.24 * (2.35 * x + 0.5 * sg).cos() * ((11.5 - zz) / 5.0).clamp(0.0, 1.0);
    T_Y + sg * (dep * (1.0 - (x / 7.0).powi(2)).clamp(0.05, 1.0).sqrt() + fold)
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (hp, kn, an, yaw) in [
        (v(-1.5, 0.5, 11.4), v(-2.6, -1.3, 6.6), v(-3.1, -1.2, 1.5), -30.0),
        (v(1.6, 0.5, 11.4), v(1.9, 0.0, 6.5), v(1.8, 1.2, 1.5), 16.0),
    ] {
        f.add(cord(&[hp, (hp + kn) / 2.0 + v(0.0, -0.15, 0.0), kn], &[2.0, 1.72, 1.28]), 0.3);
        let ax = (an - kn).unit();
        f.add(cord(&[kn, kn + ax * 1.7 + v(0.0, 0.35, 0.0), an], &[1.25, 1.3, 0.86]), 0.2);
        f.add(Ellipsoid(kn + v(0.0, -0.55, 0.0), v(0.85, 0.75, 0.95), M3::ID), 0.35);
        let s = local(v(an[0], an[1], 0.25), rot(0.0, 0.0, yaw));
        f.add(s.ball(v(0.0, -1.2, 0.75), v(1.1, 2.0, 0.85)), 0.35); // soft shoe, drawn out to a point
        let point = [s.p(v(0.0, -2.2, 0.55)), s.p(v(0.0, -3.2, 0.6)), s.p(v(0.0, -3.9, 1.05))];
        f.add(cord(&point, &[0.75, 0.55, cfg.pick(0.38, 0.52)]), 0.25);
        f.add(s.ball(v(0.0, 0.3, 0.8), v(1.0, 1.1, 1.05)), 0.3);
        f.add(s.cuboid(v(0.0, -0.9, 0.05), v(1.05, 2.1, 0.25), 0.22, M3::ID), 0.08);
        let b = local(an + v(0.0, 0.0, 0.45), axes(ax, v(0.0, -1.0, 0.0)));
        f.add(ring(&b, 0.0, 0.95, 0.3, 0.0, 0.0, 1.0), 0.08); // turned-down top
        f.add(b.sphere(v(0.0, 1.2, 0.0), 0.36), 0.05);
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) {
    let body = [
        [0.0, 0.5, 9.8, 2.9, 2.4, 2.5],
        [0.0, 0.4, 12.4, 2.6, 2.3, 2.3],
        [0.0, 0.4, 15.0, 3.2, 2.8, 2.5],
        [0.0, 0.5, 17.2, 3.6, 2.7, 2.6],
        [0.0, 0.7, 18.7, 3.0, 1.9, 2.0],
        [0.0, 0.7, 19.9, 1.7, 1.5, 1.5],
    ];
    f.add(Loft::new(&body, Some(v(0.0, -1.0, 0.0)), 24).cap(0.3), 0.25);
    // doublet skirt under the open sides
    let skirt = [[0.0, 0.5, 8.6, 3.3, 2.7, 2.9], [0.0, 0.5, 11.6, 2.8, 2.4, 2.4]];
    f.add(Loft::new(&skirt, Some(v(0.0, -1.0, 0.0)), 8).cap(0.15), 0.2);
    let th = cfg.pick(1.1, 1.45);
    for sg in [-1.0, 1.0] {
        let panel = move |p: V3| {
            let d = sg * (p[1] - cloth_y(p[0], p[2], sg));
            let d = d.max(-d - th / (1.0 - (p[0] / 7.0).powi(2)).clamp(0.3, 1.0).sqrt()) * 0.85; // as thick at the slanting sides
            let d = smax(d, p[0].abs() - T_W.at(p[2].clamp(Z_T[0], Z_T[6])), 0.5);
            smax(smax(d, 6.0 - p[2], 0.2), p[2] - 19.4, 0.3)
        };
        let lo = v(-4.6, if sg < 0.0 { -5.4 } else { 0.4 }, 5.6);
        f.add(Func(panel, lo, v(4.6, if sg < 0.0 { 0.4 } else { 6.2 }, 19.8)), 0.08);
        let pp = |x: f64, z: f64| v(x, cloth_y(x, z, sg), z);
        let mut edge: Vec<V3> = linspace(18.6, 6.35, 12).map(|z| pp(-(T_W.at(z) - 0.25), z)).collect();
        edge.extend(linspace(-3.2, 3.2, 9).map(|x| pp(x, 6.3)));
        edge.extend(linspace(6.35, 18.6, 12).map(|z| pp(T_W.at(z) - 0.25, z)));
        f.add(cord(&edge, &vec![cfg.pick(0.34, 0.48); edge.len()]), 0.06); // braid round the edge
        let quarters: Vec<V3> = linspace(6.4, 17.6, 14).map(|z| pp(0.0, z)).collect();
        f.add(cord(&quarters, &[cfg.pick(0.22, 0.32); 14]), 0.05); // the quarters
        let cross: Vec<V3> = linspace(-2.9, 2.9, 11).map(|x| pp(x, 12.2)).collect();
        f.add(cord(&cross, &[cfg.pick(0.22, 0.32); 11]), 0.05);
        let out = |_: f64| v(0.0, sg, 0.0);
        for (cx, cz, towered, s) in
            [(-1.62, 15.2, false, 0.98), (1.62, 15.2, true, 1.05), (-1.8, 9.3, true, 1.12), (1.8, 9.3, false, 1.08)]
        {
            let cx = if sg > 0.0 { -cx } else { cx };
            let at = |x: f64, z: f64| pp(cx + x, cz + z);
            if towered {
                tower(cfg, f, &at, &out, s);
            } else {
                lily(cfg, f, &at, s);
            }
        }
    }
    // collar with a chain and badge of office
    let m = local(v(0.0, 0.65, 19.7), rot(8.0, 0.0, 0.0));
    f.add(ring(&m, 0.1, 1.75, 0.55, 0.0, 0.0, 1.0), 0.12);
    f.add(ring(&m, 0.85, 1.6, 0.42, 0.0, 0.0, 1.0), 0.08);
    // scroll case at the right hip, on a strap from under the tabard
    let (a, b) = (v(-4.3, -1.9, 8.2), v(-3.9, 1.9, 9.6));
    let k = local(a, axes(b - a, v(0.0, 0.0, 1.0)));
    let l = (b - a).len();
    f.add(cyl(&k, -1.0, l + 1.0, 0.92, 0.92, 0.12), 0.05);
    for z in [-0.6, 0.6, l - 0.4, l + 0.6] {
        f.add(ring(&k, z, 0.88, 0.26, 0.0, 0.0, 1.0), 0.04);
    }
    f.add(k.sphere(v(0.0, 0.0, -1.1), 0.62), 0.15);
    f.add(k.sphere(v(0.0, 0.0, l + 1.1), 0.62), 0.15);
    for z in [0.6, l - 0.4] {
        let p = k.p(v(0.0, 0.0, z));
        let strap = [p + v(0.0, 0.0, 0.6), p + v(0.5, 0.1, 1.9), v(-2.6, p[1] * 0.7, 11.8)];
        f.add(cord(&strap, &[cfg.pick(0.36, 0.52); 3]), 0.1);
    }
}

/// Fist round a bar through g along `axis`; returns the wrist.
fn grip(f: &mut Field, g: V3, axis: V3, fwd: V3, palm: V3, s: f64) -> V3 {
    let axis = axis.unit();
    let fw = (fwd - axis * fwd.dot(axis)).unit();
    let pn = axis.cross(fw);
    let pn = if pn.dot(palm) > 0.0 { pn } else { -pn };
    let c = g - fw * 0.5 - pn * 0.98;
    let wr = c - fw * 1.35;
    let thumb = if pn.cross(fw).dot(axis) > 0.0 { 1.0 } else { -1.0 };
    hand(f, wr, c, fw, pn, s, [25.0, 75.0, 75.0], 0.02, thumb, [45.0, 40.0]);
    wr
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let g = LIPS + AIM * 3.4;
    let wl = grip(f, g, AIM, v(-0.35, -0.25, 1.0), v(0.2, -0.5, 0.2), 0.62);
    let hr = v(-3.95, 0.0, 12.9);
    let wr = v(-4.95, 0.75, 13.35);
    hand(f, wr, hr, v(0.75, -0.6, -0.35), v(0.25, 0.7, -0.6), 0.62, [30.0, 70.0, 70.0], 0.02, 1.0, [35.0, 30.0]);
    for (sh, el, w) in [(v(3.3, 0.7, 18.2), v(6.6, -0.9, 19.0), wl), (v(-3.3, 0.7, 18.2), v(-7.3, 2.0, 15.6), wr)] {
        let (ax, up) = ((w - el).unit(), (el - sh).unit());
        f.add(Sphere(sh, 1.75), 0.5);
        f.add(Cone(sh, el, 1.5, 1.3), 0.3);
        let m = sh + (el - sh) * 0.52; // puffed and slashed upper sleeve
        let b = local(m, axes(up, v(0.0, 0.0, 1.0)));
        let (br, bc, depth) = (b.r, b.c, cfg.pick(0.2, 0.17));
        let puff = move |p: V3| {
            let q = br.inv(p - bc);
            let r = ((q[0] / 1.95).powi(2) + (q[1] / 1.95).powi(2) + (q[2] / 1.85).powi(2)).sqrt();
            (r - 1.0) * 1.6 + depth * (9.0 * q[1].atan2(q[0])).cos() * (1.2 - q[2].abs() / 1.6).clamp(0.0, 1.0)
        };
        f.add(Func(puff, m - V3::splat(2.4), m + V3::splat(2.4)), 0.15);
        f.add(ring(&local(m + up * 1.55, b.r), 0.0, 1.3, 0.32, 0.0, 0.0, 1.0), 0.06);
        f.add(Sphere(el, 1.32), 0.2);
        f.add(Cone(el, w - ax * 0.4, 1.3, 0.98), 0.2);
        let c = local(w, axes(ax, up));
        f.add(cyl(&c, -1.7, -0.35, 1.12, 1.4, 0.15), 0.06); // cuff
        f.add(ring(&c, -0.45, 1.25, 0.3, 0.0, 0.0, 1.0), 0.05);
        for z in [-2.2, -3.0] {
            f.add(c.sphere(v(0.0, -1.05, z), cfg.pick(0.3, 0.46)), 0.05);
        }
        let inn = (-up + ax).unit();
        let side = ax.cross(up).unit();
        for j in [-1.0, 1.0] {
            let p: Option<Vec<V3>> = [-0.9, -0.45, 0.0, 0.45, 0.9]
                .into_iter()
                .map(|e| f.surface_point(el - inn * 0.1 + ax * (0.9 + 0.5 * j), (inn + side * e).unit(), 3.0))
                .collect();
            if let Some(p) = p {
                f.sub(cord(&p, &[0.08, 0.16, 0.2, 0.16, 0.08]), 0.15);
            }
        }
    }
}

fn trumpet(cfg: &Cfg, f: &mut Field) {
    let k = local(LIPS, axes(AIM, v(0.0, 0.0, 1.0)));
    f.add(cyl(&k, -0.4, 0.5, 0.62, 0.8, 0.1), 0.05); // mouthpiece
    f.add(cyl(&k, 0.4, 1.3, 0.75, 0.45, 0.1), 0.05);
    let r = cfg.pick(0.5, 0.58);
    let tube = [0.8, 3.5, 6.0, 8.0].map(|z| k.p(v(0.0, 0.0, z)));
    f.add(cord(&tube, &[r, r, r * 1.05, r * 1.25]), 0.05);
    for z in [1.8, 8.3] {
        f.add(ring(&k, z, r, 0.32, 0.0, 0.0, 1.0), 0.05);
    }
    let z = [7.7, 8.7, 9.5, 10.2, 10.7];
    let p = Pchip::new(z.to_vec(), vec![r * 1.15, 0.85, 1.15, 1.6, 2.05]);
    let (kr, kc, wall) = (k.r, k.c, cfg.pick(0.66, 0.84));
    let bell = move |w: V3| {
        let q = kr.inv(w - kc);
        let (rr, pr) = (q[0].hypot(q[1]), p.at(q[2].clamp(z[0], z[4])));
        let d = smax((rr - pr) * 0.75, (z[0] - q[2]).max(q[2] - z[4]), 0.1);
        smax(d, -((rr - pr + wall) * 0.75).max(9.4 - q[2]), 0.35)
    };
    let c = k.p(v(0.0, 0.0, 9.5));
    f.add(Func(bell, c - V3::splat(3.0), c + V3::splat(3.0)), 0.05);
    f.add(ring(&k, 10.55, 1.95, cfg.pick(0.36, 0.5), 0.0, 0.0, 1.0), 0.08);
    // banner: hangs plumb from the tube, swallow-tailed, swinging a little
    let u = v(AIM[0], AIM[1], 0.0).unit();
    let slope = AIM[2] / AIM[0].hypot(AIM[1]);
    let o = k.p(v(0.0, 0.0, 5.0));
    let (w, drop, t) = (3.0, 8.2, cfg.pick(0.9, 1.25));
    let sway = |a: f64, h: f64| 0.4 * (1.25 * a + 0.35 * h).sin() * (h / 5.0).clamp(0.0, 1.0) + 0.03 * h;
    let sheet = move |q: V3| {
        let a = (q[0] - o[0]) * u[0] + (q[1] - o[1]) * u[1];
        let n = (q[0] - o[0]) * FLAT[0] + (q[1] - o[1]) * FLAT[1];
        let h = o[2] + a * slope - q[2]; // below the tube
        let d = ((n - sway(a, h)).abs() - t / 2.0) * 0.85;
        let d = smax(d, (a - w / 2.0).abs() - w / 2.0, 0.15);
        let tail = h - drop + 2.2 * (1.0 - (a - w / 2.0).abs() / (w / 2.0));
        smax(d, (tail * 0.65).max(0.1 - h), 0.15)
    };
    f.add(Func(sheet, o + v(-1.5, -4.6, -9.5), o + v(4.6, 1.6, 4.2)), 0.05);
    let at = |a: f64, h: f64, side: f64| o + u * a + v(0.0, 0.0, a * slope - h) + FLAT * (sway(a, h) + side * t / 2.0);
    for side in [-1.0, 1.0] {
        let mid = |x: f64, zz: f64| at(w / 2.0 + x, 3.5 - zz + 0.8 * x, side);
        let rows: Vec<[f64; 6]> = [(-0.5, 0.25), (0.3, 0.5), (0.85, 0.38), (1.35, 0.16)]
            .into_iter()
            .map(|(zz, q)| {
                let p = mid(0.0, zz);
                [p[0], p[1], p[2], cfg.pick(0.26, 0.36), q, q]
            })
            .collect();
        f.add(Loft::new(&rows, Some(u), 12).blade(0.0), 0.04);
        lily(cfg, f, &mid, 0.84);
        let mut e: Vec<V3> = [0.6, 3.0, 5.0, 7.6].map(|h| at(0.25, h, side)).to_vec();
        e.push(at(w / 2.0, 5.9, side));
        e.extend([7.6, 5.0, 3.0, 0.6].map(|h| at(w - 0.25, h, side)));
        let r = cfg.pick(0.28, 0.42);
        for s in e.windows(2) {
            f.add(Cone(s[0], s[1], r, r), 0.05);
        }
    }
    for a in [0.5, w - 0.5] {
        // ties
        let q = o + u * a + v(0.0, 0.0, a * slope);
        f.add(ring(&local(q, k.r), 0.0, r, 0.36, 0.0, 0.0, 1.0), 0.08);
    }
    for a in [0.2, w - 0.2] {
        // tassels
        let q = at(a, drop - 0.1, 0.0);
        f.add(Sphere(q, cfg.pick(0.42, 0.52)), 0.1);
        f.add(Cone(q, q - v(0.0, 0.0, 1.0), cfg.pick(0.36, 0.5), cfg.pick(0.5, 0.58)), 0.06);
    }
}

/// Returns the top of the cap.
fn head(cfg: &Cfg, f: &mut Field) -> f64 {
    let k = local(v(0.15, 0.0, 23.3), rot(0.0, 0.0, 44.0) * rot(-25.0, 0.0, 0.0));
    let e = |q: V3, radii: V3| k.ball(q, radii);
    let pts = |q: [V3; 3]| q.map(|q| k.p(q));
    f.add(Cone(v(0.0, 0.7, 19.0), k.p(v(0.0, 0.5, -1.6)), 1.35, 1.3), 0.3);
    f.add(e(v(0.0, 0.25, 0.5), v(1.95, 2.2, 2.3)), 0.35);
    f.add(e(v(0.0, -0.65, -1.2), v(1.45, 1.4, 1.4)), 0.45);
    f.add(e(v(0.0, -1.65, -2.15), v(0.62, 0.55, 0.5)), 0.35);
    for x in [-1.0, 1.0] {
        f.add(e(v(x * 1.1, -1.35, -1.0), v(0.78, 0.8, 0.8)), 0.45); // cheeks full of air
        f.sub(e(v(x * 0.82, -2.1, 0.42), v(0.55, 0.42, 0.34)), 0.12);
        f.add(k.sphere(v(x * 0.78, -1.68, 0.4), 0.42), 0.02);
        let brow = pts([v(x * 0.3, -2.1, 0.86), v(x * 0.85, -2.12, 1.18), v(x * 1.5, -1.6, 0.98)]);
        f.add(cord(&brow, &[0.2, 0.26, 0.18]), 0.08);
        let lid = pts([v(x * 0.4, -1.98, 0.6), v(x * 0.82, -2.02, 0.74), v(x * 1.3, -1.6, 0.55)]);
        f.add(cord(&lid, &[0.13, 0.16, 0.13]), 0.06);
        // pointed ear
        let tip = cfg.pick(0.3, 0.46);
        let rows: Vec<[f64; 6]> = [
            (v(x * 1.8, -0.1, -0.6), 0.34, 0.45),
            (v(x * 2.15, 0.15, 0.15), 0.38, 0.72),
            (v(x * 2.6, 0.65, 1.0), 0.36, 0.55),
            (v(x * 3.05, 1.2, 1.9), tip, tip),
        ]
        .into_iter()
        .map(|(p, t, w)| {
            let q = k.p(p);
            [q[0], q[1], q[2], t, w, w]
        })
        .collect();
        f.add(Loft::new(&rows, Some(k.r * v(0.0, 1.0, -0.4)), 12).blade(0.0), 0.1);
        f.sub(cord(&[k.p(v(x * 2.3, -0.35, 0.0)), k.p(v(x * 2.65, 0.15, 0.75))], &[0.22, 0.12]), 0.08);
    }
    f.add(k.cone(v(0.0, -2.0, 0.6), v(0.0, -2.65, -0.3), 0.26, 0.38), 0.14);
    f.add(e(v(0.0, -2.2, -0.42), v(0.52, 0.38, 0.25)), 0.1);
    f.add(e(v(0.0, -2.0, -1.2), v(0.7, 0.45, 0.42)), 0.12);
    // hair, swept back over the ears to the collar
    f.add(e(v(0.0, 0.7, 0.4), v(2.1, 2.05, 2.2)), 0.1);
    for (z, n, l) in [(-0.7, 8, 2.8), (0.5, 9, 3.4)] {
        for i in 0..n {
            let a = (-88.0 + 176.0 * i as f64 / (n as f64 - 1.0)).to_radians();
            let d = v(a.sin(), 0.35 + a.cos(), 0.0);
            let p = k.p(v(2.0 * a.sin(), 0.7 + 1.95 * a.cos(), z + 0.3 * a.sin().abs()));
            let d0 = k.r * v(0.5 * d[0], 0.6, -0.9).unit();
            let side = k.r * v(a.cos(), -a.sin(), 0.0);
            let bend = (k.r * v(0.35 * d[0], 0.55 * d[1], 0.0) + v(0.0, 0.0, -0.9)).unit();
            let wob = 0.1 * if i % 2 == 0 { 1.0 } else { -1.0 };
            f.add(lock(cfg, p, d0, l, 0.55, side, bend, 0.4, 11, wob), 0.1);
        }
    }
    // soft cap, pulled down to his right, with a badge and a long plume
    let m = local(k.p(v(0.0, 0.35, 1.45)), k.r * rot(-8.0, -9.0, 0.0));
    f.add(m.ball(v(-0.35, 0.15, 0.85), v(2.95, 2.95, 1.25)), 0.05);
    for i in 0..12 {
        let a = 2.0 * PI * i as f64 / 12.0;
        let seam = [(2.9, 0.75), (2.45, 1.65), (1.3, 2.1)].map(|(r, z)| m.p(v(-0.35 + r * a.cos(), 0.15 + r * a.sin(), z)));
        f.sub(cord(&seam, &[0.17, 0.15, 0.06]), 0.12);
    }
    f.add(m.sphere(v(-0.35, 0.15, 2.1), 0.45), 0.1);
    f.add(ring(&m, 0.1, 2.1, 0.45, 0.0, 0.0, 1.06), 0.05);
    let b = m.p(v(1.75, -1.75, 0.35));
    f.add(Sphere(b, 0.68), 0.05);
    let mut q = vec![b];
    q.extend([v(2.5, -0.6, 2.2), v(2.6, 1.3, 3.3), v(2.1, 3.5, 3.2), v(1.3, 5.2, 1.7), v(0.8, 5.6, 0.2)].map(|p| m.p(p)));
    let up = m.r * v(1.0, 0.0, 0.35);
    let rows: Vec<[f64; 6]> =
        q.iter().zip([0.45, 0.6, 0.75, 0.8, 0.7, 0.45]).map(|(p, w)| [p[0], p[1], p[2], cfg.pick(0.42, 0.56), w, w]).collect();
    let plume = Loft::new(&rows, Some(up), 22).blade(0.0);
    f.add(&plume, 0.06);
    f.add(cord(&q, &[cfg.pick(0.5, 0.62), 0.55, 0.55, 0.52, 0.5, 0.5]), 0.05);
    for t in linspace(0.12, 0.97, cfg.choose(12, 7)) {
        // vane: overlapping barbs, longest in the middle
        let (c, tt, u, ..) = plume.at_t(t);
        let l = 1.5 + 1.2 * (PI * t).sin();
        for sg in [-1.0, 1.0] {
            let d0 = (u * sg * 0.9 + tt * 0.55).unit();
            let bend = (tt + u * sg * 0.25 + v(0.0, 0.0, -0.35)).unit();
            f.add(lock(cfg, c - tt * 0.3, d0, l, cfg.pick(0.46, 0.7), tt - u * sg * 0.5, bend, 0.4, 11, 0.04), 0.08);
        }
    }
    m.p(v(-0.35, 0.15, 2.5))[2]
}

// ------------------------------------------------------------------ base
/// Square slabs laid cornerwise, every other one with an inlaid lozenge.
fn floor(f: &mut Field, r_top: f64, seed: u64) {
    let n1 = Noise2::new(1.1, seed);
    let q = 4.6;
    let slabs = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let (a, b) = ((x + y) / 2.0_f64.sqrt() + 2.3, (x - y) / 2.0_f64.sqrt() + 2.3);
        let (i, j) = ((a / q).floor(), (b / q).floor());
        let (u, vv) = ((a / q - i - 0.5).abs() * q, (b / q - j - 0.5).abs() * q);
        let e = ((q / 2.0 - u.max(vv) - 0.12) / 0.22).clamp(0.0, 1.0);
        let h = 0.05 + 0.36 * e;
        let loz = (u + vv - 1.55).abs();
        let inlay = if modulo(i + j, 2.0) == 0.0 { 0.24 * (1.0 - (loz - 0.1) / 0.16).clamp(0.0, 1.0) } else { 0.0 };
        let h = h - inlay + 0.02 * n1.at(x, y);
        let fade = ((r_top - 0.2 - x.hypot(y)) / 0.6).clamp(0.0, 1.0);
        (p[2] - (h * fade - 0.12)) * 0.8
    };
    f.add(Func(slabs, v(-r_top, -r_top, -0.6), v(r_top, r_top, 0.9)), 0.0);
}

/// Banner pole with a stepped foot, a crossbar and a long pennant.
fn pole(cfg: &Cfg, f: &mut Field) {
    let l = local(v(-6.9, 6.3, 0.0), rot(0.0, 0.0, -24.0));
    f.add(cyl(&l, 0.1, 1.0, 1.9, 1.8, 0.15), 0.0);
    f.add(cyl(&l, 0.9, 1.7, 1.35, 1.2, 0.15), 0.05);
    f.add(cyl(&l, 1.5, 25.0, 0.66, 0.66, 0.12), 0.15);
    f.add(ring(&l, 2.2, 0.66, 0.32, 0.0, 0.0, 1.0), 0.08);
    f.add(ring(&l, 23.4, 0.66, 0.36, 0.0, 0.0, 1.0), 0.08);
    f.add(l.sphere(v(0.0, 0.0, 25.3), 1.0), 0.08);
    f.add(l.cone(v(0.0, 0.0, 26.0), v(0.0, 0.0, 27.3), 0.6, cfg.pick(0.34, 0.52)), 0.1);
    f.add(l.cone(v(-2.6, -0.7, 22.3), v(2.6, -0.7, 22.3), 0.52, 0.52), 0.1);
    for x in [-1.0, 1.0] {
        f.add(l.sphere(v(x * 2.8, -0.7, 22.3), 0.72), 0.05);
    }
    let t = cfg.pick(0.9, 1.25);
    let y0 = |x: f64, z: f64| -0.95 - 0.28 * (2.1 * x + 0.25 * z).cos() * ((22.0 - z) / 6.0).clamp(0.0, 1.0);
    let (lr, lc) = (l.r, l.c);
    let sheet = move |p: V3| {
        let q = lr.inv(v(p[0] - lc[0], p[1] - lc[1], p[2]));
        let d = ((q[1] - y0(q[0], q[2])).abs() - t / 2.0) * 0.85;
        let w = if q[2] > 11.0 { 2.3 } else { 2.3 * ((q[2] - 5.6) / 5.4).clamp(0.0, 1.0) };
        smax(d, ((q[0].abs() - w) * 0.9).max(q[2] - 22.3), 0.15)
    };
    f.add(Func(sheet, l.c + v(-3.0, -3.0, 5.4), l.c + v(3.0, 2.4, 22.6)), 0.08);
    let p = |x: f64, z: f64| l.p(v(x, y0(x, z) - t / 2.0, z));
    let p2 = |x: f64, z: f64| l.p(v(x, y0(x, z) + t / 2.0, z));
    for face in [&p as &dyn Fn(f64, f64) -> V3, &p2] {
        let mut e: Vec<V3> = linspace(21.8, 11.2, 9).map(|z| face(-2.05, z)).collect();
        e.extend([face(-1.0, 8.6), face(0.0, 6.4), face(1.0, 8.6)]);
        e.extend(linspace(11.2, 21.8, 9).map(|z| face(2.05, z)));
        let r = cfg.pick(0.28, 0.42);
        for s in e.windows(2) {
            f.add(Cone(s[0], s[1], r, r), 0.05);
        }
    }
    let out = |_: f64| l.r * v(0.0, -1.0, 0.0);
    tower(cfg, f, &|x, z| p(x, 18.2 + z), &out, 1.25);
    lily(cfg, f, &|x, z| p(x, 13.0 + z), 1.2);
    f.add(Sphere(l.p(v(0.0, y0(0.0, 5.6), 5.7)), 0.65), 0.12);
    f.add(l.cone(v(0.0, y0(0.0, 5.6), 5.3), v(0.0, y0(0.0, 5.6), 4.0), cfg.pick(0.42, 0.5), 0.62), 0.05);
}

/// A rose thrown from the crowd, and two loose petals.
fn rose(cfg: &Cfg, f: &mut Field) {
    let a = v(-1.0, -9.0, 0.75);
    let b = v(-6.3, -7.0, 0.7);
    f.add(cord(&[a, (a + b) / 2.0 + v(-0.3, -0.5, 0.0), b], &[cfg.pick(0.38, 0.52); 3]), 0.05);
    let l = local(a + v(1.2, -0.05, 0.75), rot(0.0, 0.0, -15.0) * rot(0.0, 62.0, 0.0));
    f.add(l.ball(v(0.0, 0.0, -0.7), v(0.85, 0.85, 0.7)), 0.15);
    f.add(l.ball(v(0.0, 0.0, 0.4), v(1.0, 1.0, 1.1)), 0.1);
    for (ring, (n, r, z, s)) in [(5, 0.95, 0.35, 0.95), (3, 0.5, 0.85, 0.7)].into_iter().enumerate() {
        for i in 0..n {
            let q: f64 = 2.0 * PI * (i as f64 + 0.5 * ring as f64) / n as f64;
            let turn = rot(0.0, 0.0, q.to_degrees()) * rot(0.0, 20.0, 0.0);
            f.add(l.ell(v(r * q.cos(), r * q.sin(), z), v(0.42, s, 0.95), turn), 0.03);
        }
    }
    f.sub(l.cone(v(0.0, 0.0, 1.3), v(0.0, 0.0, 2.2), 0.24, 0.24), 0.08);
    let d = (b - a).unit();
    for (t, sg) in [(1.6, 1.0), (3.1, -1.0)] {
        let p = a + d * t + v(0.0, -0.2, 0.0);
        let q = (d * 0.5 + UP.cross(d) * sg).unit();
        let rows: Vec<[f64; 6]> = [(0.0, 0.4), (0.8, 0.8), (1.5, 0.65), (2.1, 0.3)]
            .into_iter()
            .map(|(u, w)| {
                let c = p + q * u + v(0.0, 0.0, 0.12 * u);
                [c[0], c[1], c[2], cfg.pick(0.36, 0.5), w, w]
            })
            .collect();
        f.add(Loft::new(&rows, Some(q.cross(UP)), 9).blade(0.0), 0.06);
    }
    for (x, y, r) in [(3.4, -8.6, 30.0), (5.0, -6.6, 110.0)] {
        f.add(Ellipsoid(v(x, y, 0.5), v(0.95, 0.65, 0.36), rot(12.0, 0.0, r)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1723;
    let (r_b, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_b, -r_b, -0.6), v(r_b, r_b, 32.5), cfg.vox(0.092));
    legs(cfg, &mut f);
    clothes(cfg, &mut f);
    arms(cfg, &mut f);
    let top = head(cfg, &mut f);
    // trumpet and base stand in a grid of their own, so that they cut nothing
    let mut g = f.like();
    floor(&mut g, r_top, seed);
    trumpet(cfg, &mut g);
    pole(cfg, &mut g);
    rose(cfg, &mut g);
    f.merge(&g);
    let grow = cfg.pick(0.02, 0.08);
    f.map(|_, d| d - grow);
    f.map(|p, d| d.max(-0.55 - p[2]));
    f.map(|p, d| {
        let rad = (p[0].powi(2) + p[1].powi(2)).sqrt();
        d.max(if p[2] < 0.4 { rad - (r_top - 0.15) } else { rad - (r_b - 0.15) })
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(0.0, 0.0, h));
    let m = if cfg.draft { common::largest(m) } else { common::one_piece(m, 0.1)? };
    figure(no_specks(&m.simplify(cfg.vox(0.004)), 60)?, &[("top", top)])
}
