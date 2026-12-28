//! Camp Cook (#1850), Medium NPC, 25 mm base: a half-orc defending his pot with a ladle.
use crate::figure;
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const HEAD_C: V3 = v(-0.25, -0.35, 21.9);
const HS: f64 = 1.12;
const HEAD_R: M3 = M3([
    v(0.9100691413693562, -0.40518888735174685, 0.08715574274765817),
    v(0.38129439035485285, 0.9009526493636606, 0.2071205240639421),
    v(-0.16244613202893968, -0.15526200169795018, 0.9744254538021788),
]);
const POT: V3 = v(4.9, -3.7, 8.9);
const POT_R: f64 = 3.5;
/// rim above the pot centre
const RIM: f64 = 3.25;
const LADLE_HAND: V3 = v(-6.9, -0.6, 21.599999999999998);
const LD: V3 = v(-0.09585300518739416, 0.26838841452470363, 0.9585300518739416);
const POT_HAND: V3 = v(8.35, -4.9, 11.600000000000001);
const DOG: V3 = v(-5.6, -6.3, 3.4000000000000004);
const ROWS: [[f64; 5]; 9] = [
    [5.4, 2.7, 2.3, -1.0, 2.3],
    [6.4, 3.3, 2.8, -1.0, 2.2],
    [7.6, 3.75, 3.35, -1.0, 1.95],
    [9.5, 4.2, 4.25, -0.9, 1.35],
    [11.3, 4.0, 3.9, -0.6, 1.3],
    [13.0, 3.65, 3.0, -0.35, 1.4],
    [14.8, 3.3, 2.3, -0.05, 1.35],
    [16.0, 2.2, 1.7, 0.0, 1.1],
    [16.8, 1.2, 1.2, 0.0, 0.9],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[4]).collect::<Vec<_>>()));
const SH: Pair<V3> = Pair([v(-3.6, 1.2, 18.2), v(3.5, 0.75, 17.8)]);
const VEST_LOW: f64 = 8.3;
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Half-angle of the open front of the vest at height z: tight on the shoulders, pushed wide by the belly.
fn vest_edge(z: f64) -> f64 {
    interp(z, &[7.8, 10.0, 12.5, 15.0, 16.4], &[1.12, 1.02, 0.72, 0.42, 0.3])
}

struct Body {
    lo: V3,
    hi: V3,
}

impl Body {
    fn new() -> Body {
        Body { lo: at(-6.2, -4.2, 5.0), hi: at(4.8, 7.0, 17.2) }
    }
}

impl Prim for Body {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(ROWS[0][0], ROWS[ROWS.len() - 1][0]);
        let (rx, ry) = (RX.at(z), RY.at(z));
        let (x, y) = (p[0] - CX.at(z), p[1] - CY.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        let a = th.abs();
        // vest: a raised layer with drape folds fanning from the shoulders
        let on = ((a - vest_edge(z)) * 3.2 / 0.35).clamp(0.0, 1.0)
            * ((z - VEST_LOW) / 0.3).clamp(0.0, 1.0)
            * ((16.3 - z) / 0.6).clamp(0.0, 1.0);
        let rc = rc + near * on * (0.42 + 0.13 * (9.0 * th + 0.35 * z).cos() * ((14.5 - z) / 4.0).clamp(0.0, 1.0));
        // chest muscles and the crease over the belly on the bare front
        let bare = near * (1.1 - a / 0.8).clamp(0.0, 1.0);
        let rc = rc - bare * 0.32 * (-((z - 12.7 + 0.9 * (2.6 * th).cos()) / 0.3).powi(2)).exp();
        let rc = rc - bare * 0.2 * (-(th / 0.07).powi(2)).exp() * ((z - 12.6) / 0.6).clamp(0.0, 1.0);
        smax(0.82 * (r - rc), (ROWS[0][0] + H - p[2]).max(p[2] - H - ROWS[ROWS.len() - 1][0]), 0.5)
    }
}

fn on_body(f: &Field, th: f64, z: f64) -> Result<(V3, V3)> {
    let n = v(th.sin(), -th.cos(), 0.0);
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), n, 6.0).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Point and normal on the outside of the sash, whatever trim hangs over it.
fn on_row(th: f64, z: f64) -> (V3, V3) {
    let n = v(th.sin(), -th.cos(), 0.0);
    let (a, b) = (RX.at(z), RY.at(z));
    let rc = 1.0 / ((n[0] / a).powi(2) + (n[1] / b).powi(2)).sqrt() + 0.45;
    (at(CX.at(z), CY.at(z), z) + n * rc, v(n[0] / a.powi(2), n[1] / b.powi(2), 0.0).unit())
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (sx, hip, knee, ankle, fwd) in [
        (-1.0, at(-2.6, 2.2, 6.6), at(-3.9, 0.6, 4.5), at(-4.1, 1.3, 1.75), (-0.55, -1.0)),
        (1.0, at(0.7, 2.6, 6.6), at(1.6, 1.8, 4.5), at(1.6, 3.2, 1.75), (0.3, -1.0)),
    ] {
        f.add(Union(vec![Box::new(Cone(hip, knee, 2.0, 1.65)), Box::new(Cone(knee, ankle + UP * 1.1, 1.65, 1.35))], 0.5), 0.5);
        let d = (ankle + UP * 1.1 - knee).unit();
        for (t, r) in [(0.35, 1.62), (0.75, 1.5)] {
            // trouser folds above the boot
            let c = knee + (ankle + UP * 1.1 - knee) * t;
            f.sub(Ring(c, (d + v(0.25 * sx, 0.3, 0.0)).unit(), r + 0.12, cfg.pick(0.2, 0.16)), 0.2);
        }
        let (body, det) = figure::boot_ops(ankle, [fwd.0, fwd.1], 1.02, H + 0.15);
        f.apply_ops(&body);
        f.apply_ops(&det);
        let fw = v(fwd.0, fwd.1, 0.0).unit();
        let tip = v(ankle[0] + fw[0] * 3.0, ankle[1] + fw[1] * 3.0, H + 0.9); // turned-up steppe toe
        f.add(
            Tube::new(
                &[tip - fw * 0.5, tip + fw * 0.25 + UP * 0.15, tip + fw * 0.45 + UP * 0.75],
                &[0.7, 0.55, cfg.pick(0.4, 0.52)],
                false,
            ),
            0.25,
        );
    }
}

/// Shaggy locks along a line of points P with outward normals N, combed down.
fn tufts(cfg: &Cfg, o: &mut Vec<Op>, p: &[V3], nn: &[V3], size: f64, seed: u64, k: f64) {
    let mut rng = Rng::new(seed);
    for (_i, (q, n)) in p.iter().copied().zip(nn.iter().copied()).enumerate() {
        let d = (n * 0.55 - UP * 0.7 + rng.normal3(0.0, 1.0) * 0.25).unit();
        let r = cfg.pick(0.42, 0.6) * size;
        o.push(add(
            Tube::new(
                &[q - n * 0.1, q + n * 0.28 * size + d * 0.3 * size, q + n * 0.2 * size + d * 1.0 * size],
                &[r, r, cfg.pick(0.32, 0.56) * size],
                false,
            ),
            k,
        ));
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Body::new(), 0.5);
    let fat = cfg.pick(0.0, 0.1);
    // navel, and hair on the chest
    let (mut q, mut n) = on_body(f, 0.0, 9.0)?;
    f.sub(Ellipsoid(q + n * 0.12, v(0.38, 0.38, 0.55), place::frame(n, UP)), 0.22);
    if !cfg.fdm {
        for (th, z) in [(-0.22, 14.0), (0.0, 13.7), (0.2, 14.0), (-0.1, 14.5), (0.12, 14.5), (0.0, 13.0)] {
            (q, n) = on_body(f, th, z)?;
            f.add(
                Tube::new(
                    &[q, q + n * 0.12 - UP * 0.3 + v(-th * 0.6, 0.0, 0.0), q - UP * 0.65 + v(-th, 0.0, 0.0)],
                    &[0.2, 0.2, 0.12],
                    false,
                ),
                0.06,
            );
        }
    }
    // apron hanging from the sash between the legs, blown toward the pot
    let t = cfg.pick(0.38, 0.55);
    let apron = move |p: V3| {
        let z = p[2] - H;
        let u = ((7.6 - z) / 5.2).clamp(0.0, 1.0);
        let x = p[0] + 1.0 - 0.5 * u;
        let w = 2.3 + 0.5 * u;
        let ys = -1.35 - 0.35 * (PI * u).sin() + 0.07 * x * x + 0.28 * u * (2.7 * x + 0.6).cos();
        let bot = 2.45 + 0.25 * (1.7 * x).sin();
        smax(smax(((p[1] - ys).abs() - t) * 0.85, x.abs() - w, 0.25), (bot - z).max(z - 7.9), 0.25)
    };
    f.add(Func(apron, at(-5.0, -3.2, 2.0), at(3.0, 0.8, 8.0)), 0.15);
    // sash slung under the belly
    let ths = linspace(0.0, 2.0 * PI, 57).collect::<Vec<_>>();
    let ring = {
        let mut list = Vec::new();
        for th in ths.iter().copied() {
            list.push(on_body(f, th, 7.35 + 0.35 * (1.0 - th.cos()) * 0.5)?);
        }
        list
    };
    for (dz, r) in [(-0.5, 0.42), (0.0, 0.5), (0.5, 0.42)] {
        f.add(
            Tube::new(
                &ring
                    .iter()
                    .copied()
                    .zip(ths.iter().copied())
                    .map(|((q, _), th)| q + UP * (dz + 0.13 * (3.0 * th + 4.0 * dz).sin()))
                    .collect::<Vec<_>>(),
                &vec![r + fat; ring.len()],
                false,
            ),
            0.08,
        );
    }
    let (q, n) = on_body(f, 0.42, 7.3)?;
    f.add(Ellipsoid(q + n * 0.3, v(0.85, 0.7, 0.75), M3::ID), 0.12); // knot
    for (a, ln) in [(-0.45, 2.7), (0.35, 2.2)] {
        let p = q + n * 0.45;
        let tt = undead::spline(&[p, p + v(a * 0.8, -0.35, -0.9), p + v(a * 1.3, -0.1, -ln)], 5);
        for o in [-0.22, 0.22] {
            f.add(
                Tube::new(
                    &tt.iter().copied().map(|c| c + v(o, 0.0, 0.0)).collect::<Vec<_>>(),
                    &linspace(0.36, cfg.pick(0.42, 0.5), tt.len()).collect::<Vec<_>>(),
                    false,
                ),
                0.1,
            );
        }
    }
    // shaggy trim: down both front edges, round the hem and the armholes
    let mut rec = Vec::<Op>::new();
    let step = cfg.pick(0.62, 0.95);
    for sg in [-1.0, 1.0] {
        let pts = {
            let mut list = Vec::new();
            for z in common::arange(VEST_LOW + 0.2, 15.4, step) {
                list.push(on_body(f, sg * (vest_edge(z) + 0.05), z)?);
            }
            list
        };
        tufts(
            cfg,
            &mut rec,
            &pts.iter().copied().map(|p| p.0).collect::<Vec<_>>(),
            &pts.iter().copied().map(|p| (p.1 - v(sg * 0.5, 0.0, 0.0)).unit()).collect::<Vec<_>>(),
            0.95,
            (5.0 + sg) as u64,
            0.06,
        );
    }
    let n_h = cfg.choose(30, 19);
    let pts = {
        let mut list = Vec::new();
        for th in linspace(1.15, 2.0 * PI - 1.15, n_h) {
            list.push(on_body(f, th, VEST_LOW + 0.35)?);
        }
        list
    };
    tufts(
        cfg,
        &mut rec,
        &pts.iter().copied().map(|p| p.0).collect::<Vec<_>>(),
        &pts.iter().copied().map(|p| p.1).collect::<Vec<_>>(),
        1.05,
        9,
        0.06,
    );
    f.apply_ops(&rec);
    Ok(())
}

/// Cleaver through the sash on his right hip, handle up.
fn cleaver(cfg: &Cfg, f: &mut Field) {
    let (q, n) = on_row(-1.22, 7.4);
    let d = (UP * 1.0 + v(0.0, 0.42, 0.0)).unit();
    let n = (n - d * n.dot(d) + v(0.0, -0.1, 0.0)).unit();
    let l = Local { c: q + n * 0.75, r: M3([n.cross(d) * 1.0, n, d]), s: 1.0 };
    let t = cfg.pick(0.34, 0.62);
    f.add(l.cuboid(v(0.35, 0.0, -2.0), v(1.35, t, 1.75), 0.14, M3::ID), 0.06);
    if !cfg.fdm {
        f.sub(l.cone(v(1.0, -1.0, -3.0), v(1.0, 1.5, -3.0), 0.34, 0.34), 0.04); // hanging hole
        f.sub(l.cuboid(v(-0.75, t + 0.12, -2.0), v(0.3, 0.22, 1.9), 0.05, rot(0.0, 0.0, 14.0)), 0.04); // ground edge
    }
    f.add(l.cone(v(0.2, 0.0, -0.3), v(0.0, 0.0, 3.1), 0.5, 0.56), 0.08);
    f.add(l.sphere(v(0.0, 0.0, 3.2), 0.68), 0.1);
    for z in [0.9, 1.9] {
        f.add(l.sphere(v(0.08, 0.45, z), cfg.pick(0.25, 0.32)), 0.04);
    }
}

/// Salt pouch at the back of the sash, drawn shut.
fn pouch(cfg: &Cfg, f: &mut Field) {
    let (q, n) = on_row(-2.35, 7.2);
    let c = q + n * 0.75 - UP * 1.2;
    f.add(
        Union(
            vec![Box::new(Ellipsoid(c, v(1.2, 1.1, 1.25), M3::ID)), Box::new(Cone(c + UP * 0.7, c + UP * 1.5, 0.7, 0.55))],
            0.3,
        ),
        0.1,
    );
    f.add(Ring(c + UP * 1.2, UP, 0.58, cfg.pick(0.24, 0.34)), 0.05);
    for i in 0..5 {
        // gathers
        let a = 2.0 * PI * i as f64 / 5.0 + 0.3;
        let e = v(a.cos(), a.sin(), 0.0);
        f.sub(Cone(c + e * 0.75 + UP * 0.95, c + e * 1.25 + UP * 0.1, cfg.pick(0.14, 0.12), 0.05), 0.1);
        f.add(Sphere(c + e * 0.5 + UP * 1.75, 0.42), 0.1);
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let mut j = Joints { s: 1.22, ..Joints::default() };
    let vv = (v(-0.6, 0.35, 0.1) - LD * v(-0.6, 0.35, 0.1).dot(LD)).unit();
    let tgt = Pair([LADLE_HAND + vv * 0.7 - LD * 0.4, POT_HAND]);
    for (sx, l1, l2, pole) in [(-1.0, 4.0, 4.0, v(-0.8, -0.1, -1.0)), (1.0, 4.7, 4.9, v(1.0, 0.7, 0.0))] {
        let (ee, ww) = place::two_bone(SH[sx], tgt[sx], l1, l2, pole);
        let d = (ww - ee).unit();
        let (new0, new1, new2) = (SH[sx], ee, ww - d * 0.9);
        j.sh[sx] = new0;
        j.elbow[sx] = new1;
        j.wrist[sx] = new2;
        f.add(Sphere(SH[sx] + v(-sx * 0.5, 0.0, 0.1), 1.65), 0.7);
        f.apply_ops(&bandit::arm_ops(&j, sx, 1.0, true));
        // fur round the armhole
        let e = (ee - SH[sx]).unit();
        let (u, w, _) = frame(e, UP);
        let m = cfg.choose(15, 10);
        let mut rec = Vec::<Op>::new();
        let (mut p, mut n) = (vec![], vec![]);
        for a in (0..m).map(|i| (2.0 * PI) * i as f64 / m as f64) {
            let r = u * a.cos() + w * a.sin();
            let q = f.surface_point(SH[sx] + e * 0.35, r, 2.6);
            if let Some(q) = q {
                p.push(q);
                n.push((r + e * 0.5).unit());
            }
        }
        tufts(cfg, &mut rec, &p, &n, 0.95, (20.0 + sx) as u64, 0.06);
        f.apply_ops(&rec);
        // leather bracer with two straps
        let (a, b) = (ee + (ww - ee) * 0.46, ee + (ww - ee) * 0.74);
        f.add(Cone(a, b, 1.05, 0.88), 0.05);
        for (q, r) in [(a, 1.02), (b, 0.86)] {
            f.add(Ring(q, d.unit(), r, cfg.pick(0.24, 0.32)), 0.05);
        }
        if sx > 0.0 {
            // palm on the side of the pot, fingers forward
            let inward = (POT + UP * 1.8 - POT_HAND).unit();
            f.apply_ops(&figure::open_hand_ops(
                cfg,
                ww + d * 0.35,
                (d + v(-0.55, -0.5, 0.15)).unit(),
                inward,
                cfg.pick(1.6, 1.45),
                0.5,
                0.25,
            ));
        }
    }
    f.apply_ops(&human::grip_ops(cfg, LADLE_HAND, LD, vv, cfg.pick(0.5, 0.55), 1.28, 1.0, 245.0, true));
}

fn ladle(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.48, 0.58);
    let p = |t: f64| LADLE_HAND + LD * t;
    f.add(Cone(p(-2.7), p(4.6), r, r), 0.04);
    f.add(Ring(p(-3.1), (LD.cross(UP) + v(0.2, 0.0, 0.0)).unit(), 0.62, cfg.pick(0.32, 0.45)), 0.08); // hanging loop
    // bowl: a cup, opening up and toward the dog
    let c = p(5.0) + v(0.9, -1.0, 0.75);
    let ax = v(-0.12, -0.22, 1.0).unit();
    f.add(Tube::new(&undead::spline(&[p(4.3), p(5.2), c + v(0.55, 1.15, 0.35)], 4), &vec![r; 9], false), 0.1);
    let (rr, t) = (1.85, cfg.pick(0.4, 0.55));
    let bowl = move |q: V3| {
        let (x, y, z) = (q[0] - c[0], q[1] - c[1], q[2] - c[2]);
        let h = x * ax[0] + y * ax[1] + z * ax[2];
        let rr2 = (x * x + y * y + z * z).sqrt();
        smax((rr2 - rr).max(-(rr2 - rr + 2.0 * t) * 1.0), h - 0.45, 0.12)
    };
    f.add(Func(bowl, c - V3::splat(rr) - V3::splat(0.2), c + V3::splat(rr) + V3::splat(0.2)), 0.05);
    f.add(Ellipsoid(c + ax * 0.0, v(rr - 0.3, rr - 0.3, 0.45), place::frame(ax, UP)), 0.08); // stew
    f.add(Sphere(c + ax * 0.4 + v(-0.45, 0.2, 0.0), 0.6), 0.06);
    f.add(Sphere(c + ax * 0.35 + v(0.6, -0.35, 0.0), 0.5), 0.06);
    let e = v(-0.8, -0.6, 0.0).unit(); // stew slopping over the lip
    let q = c + ax * 0.45 + e * (rr - 0.35);
    f.add(
        Tube::new(
            &undead::spline(&[q - e * 0.6, q + e * 0.35, q + e * 0.45 - UP * 0.9, q + e * 0.1 - UP * 2.0, q - UP * 2.7], 4),
            &linspace(0.0, 1.0, 17)
                .map(|w| interp(w, &[0.0, 0.5, 0.8, 1.0], &[0.6, cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.56), 0.6]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
}

fn head(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.0, 0.95, 15.6), l.p(v(0.0, 0.4, -1.3)), 1.75, 1.6), 0.6);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.45, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // jowls
        f.add(l.ball(v(sx * 1.15, -1.05, -1.9), v(0.72, 0.85, 0.85)), 0.35);
    }
    f.add(l.ball(v(0.0, -1.8, -2.75), v(1.2, 0.85, 0.65)), 0.35); // dropped, jutting jaw
    f.apply_ops(&det.into_iter().filter(|o| !(o.prim.bbox().1[2] < l.p(v(0.0, -2.2, -1.2))[2])).collect::<Vec<_>>());
    f.add(l.ball(v(0.0, -2.35, -0.72), v(0.72, 0.5, 0.42)), 0.15); // broad flat nose
    for sx in [-1.0, 1.0] {
        f.add(l.sphere(v(sx * 0.52, -2.35, -0.8), 0.34), 0.1);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.27, -2.75, -0.98), 0.15), 0.05);
        }
        // brows knitted low over the eyes
        let qq = vec![l.p(v(sx * 0.3, -2.3, 0.42)), l.p(v(sx * 0.85, -2.2, 0.72)), l.p(v(sx * 1.4, -1.65, 0.85))];
        f.add(Tube::new(&qq, &[cfg.pick(0.3, 0.55), cfg.pick(0.33, 0.58), cfg.pick(0.3, 0.55)], false), 0.08);
        f.sub(l.ell(v(sx * 0.72, -2.2, 0.08), v(0.52, 0.36, 0.32), rot(0.0, -sx * 14.0, 0.0)), 0.08); // glaring eye
        f.add(l.sphere(v(sx * 0.7, -1.82, 0.04), 0.4), 0.03);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.62 - 0.05, -2.24, 0.0), 0.13), 0.03);
        }
        // ears: long, pointed, one torn, one with a ring
        let tip = v(sx * 3.25, 1.0, 0.55);
        f.add(l.cone(v(sx * 1.6, 0.25, -0.45), tip, 0.72, cfg.r_feature(0.3)), 0.2);
        if !cfg.fdm {
            f.sub(l.cone(v(sx * 1.95, -0.4, -0.35), v(sx * 2.75, 0.3, 0.2), 0.3, 0.14), 0.12);
        }
    }
    f.add(Ring(l.p(v(2.05, 0.35, -1.45)), (HEAD_R * v(0.3, 1.0, 0.0)).unit(), cfg.pick(0.5, 0.6), cfg.pick(0.3, 0.54)), 0.05);
    // bellowing mouth
    f.sub(l.ell(v(0.0, -2.45, -1.95), v(1.0, 1.35, cfg.pick(0.78, 0.6)), rot(0.0, 3.0, 0.0)), 0.12);
    if !cfg.fdm {
        f.add(
            Tube::new(
                &linspace(-0.7, 0.7, 9).map(|x| l.p(v(x, -2.0 + 0.42 * x * x, -1.32))).collect::<Vec<_>>(),
                &vec![0.24; 9],
                false,
            ),
            0.04,
        ); // upper teeth
        f.add(l.ball(v(0.0, -1.55, -2.5), v(0.52, 0.8, 0.3)), 0.08); // tongue
    }
    f.add(
        Tube::new(
            &linspace(-1.0, 1.0, 9).map(|x| l.p(v(x, -2.5 + 0.42 * x * x, -2.72 + 0.16 * x * x))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.6); 9],
            false,
        ),
        0.12,
    ); // lower lip
    for sx in [-1.0, 1.0] {
        // tusks
        let qq = vec![l.p(v(sx * 0.85, -2.15, -2.6)), l.p(v(sx * 1.08, -2.4, -2.0)), l.p(v(sx * 1.15, -2.4, -1.25))];
        f.add(Tube::new(&qq, &[cfg.pick(0.38, 0.5), cfg.pick(0.36, 0.52), cfg.pick(0.2, 0.5)], false), 0.05);
    }
    // goatee plaited into a short tail
    for i in 0..cfg.choose(3, 2) {
        f.add(
            l.sphere(
                v(0.12 * (-1.0_f64).powf(i as f64), -2.25 - 0.08 * i as f64, -3.45 - 0.5 * i as f64),
                cfg.pick(0.5, 0.62) - 0.06 * i as f64,
            ),
            cfg.pick(0.08, 0.2),
        );
    }
    // bandanna: a cloth shell above a tilted band, with creases running to the knot
    let nb = v(0.0, 0.34, 1.0).unit();
    let cloth = move |p: V3| {
        let V3([x, y, z]) = V3(l.r.inv(p - l.c).0.map(|q| q / HS));
        let (a, b, c) = (2.0, 2.4, 2.32);
        let (yy, zz) = (y - 0.3, z - 0.22);
        let k = ((x / a).powi(2) + (yy / b).powi(2) + (zz / c).powi(2)).sqrt();
        let d = (k - 1.0) * 2.1;
        let fold = (9.0 * x.atan2(3.4 - y)).sin() * ((y + 1.2) / 2.0).clamp(0.0, 1.0);
        smax((d - 0.08 * fold) * HS * 0.9, (0.72 - (nb[1] * y + nb[2] * z)) * HS, 0.1)
    };
    f.add(Func(cloth, HEAD_C - V3::splat(3.2), HEAD_C + V3::splat(3.2)), 0.05);
    let mut bb: Vec<V3> = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 41) {
        let (x, y) = (2.0 * a.sin(), 0.3 - 2.36 * a.cos());
        bb.push(l.p(v(x, y, (0.78 - nb[1] * y) / nb[2])));
    }
    for dz in [-0.17, 0.2] {
        f.add(
            Tube::new(
                &bb.iter().copied().map(|b| b + HEAD_R.0[2] * dz).collect::<Vec<_>>(),
                &vec![cfg.pick(0.31, 0.4); bb.len()],
                false,
            ),
            0.06,
        );
    }
    let kk = l.p(v(0.1, 2.75, -0.1));
    f.add(l.ball(v(0.1, 2.75, -0.1), v(0.72, 0.6, 0.55)), 0.12);
    for (_s, end) in [(-1.0, v(-1.7, 2.6, -1.0)), (1.0, v(1.2, 2.5, -1.9))] {
        // tails flying as he whips round
        let t = undead::spline(&[kk, kk + end * 0.45 + UP * 0.55, kk + end], 6);
        let w = linspace(0.3, 0.95, t.len()).collect::<Vec<_>>();
        for o in [-1.0, -0.33, 0.33, 1.0] {
            f.add(
                Tube::new(
                    &t.iter().copied().zip(w.iter().copied()).map(|(c, wi)| c + UP * 0.9 * o * wi * 0.75).collect::<Vec<_>>(),
                    &vec![cfg.pick(0.34, 0.5); t.len()],
                    false,
                ),
                0.12,
            );
        }
    }
}

fn pot(cfg: &Cfg, f: &mut Field) {
    let c = POT;
    let z0 = -POT_R;
    let prof =
        Pchip::new(vec![z0, z0 + 0.35, -2.2, -0.6, 1.0, 2.2, RIM - 0.45, RIM], vec![0.9, 1.7, 2.95, 3.5, 3.4, 2.9, 2.75, 3.05]);
    let inner = cfg.pick(0.6, 1.0);
    let shell = {
        let cfg = *cfg;
        let prof = prof.clone();
        move |p: V3| {
            let z = p[2] - c[2];
            let r = (p[0] - c[0]).hypot(p[1] - c[1]);
            let d = smax((r - prof.at(z.clamp(z0, RIM))) * 0.8, (z - RIM).max(z0 - z), 0.2);
            smax(d, -(r - (2.85 - inner)).max(RIM - cfg.pick(0.85, 0.5) - z), 0.12) // filled with stew to below the rim
        }
    };
    f.add(Func(shell, c + v(-3.6, -3.6, z0), c + v(3.6, 3.6, RIM)), 0.08);
    f.add(Ring(c + UP * (RIM - 0.05), UP, 2.9, cfg.pick(0.36, 0.45)), 0.06);
    f.add(Ring(c + UP * 1.05, UP, 3.33, cfg.pick(0.24, 0.32)), 0.1); // casting ridge
    // ring handle on the front
    for a in [-2.0_f64] {
        let e = v(a.cos(), a.sin(), 0.0);
        let q = c + e * 3.15 + UP * 1.75;
        f.add(Cone(q - e * 0.3, q + e * 0.35, 0.5, 0.5), 0.1);
        f.add(Ring(q + e * 0.45 - UP * 0.85, e.unit(), 0.85, cfg.pick(0.3, 0.5)), 0.06);
    }
    // stew: ripples, bubbles, lumps and a shank bone
    let top = c + UP * (RIM - cfg.pick(0.8, 0.5));
    let mut rng = Rng::new(1850);
    for i in 0..cfg.choose(17, 9) {
        let (r, a) = (2.0 * ((i as f64 + 0.5) / 17.0).sqrt(), 2.4 * i as f64);
        let b = rng.uniform(0.35, 0.62) + cfg.pick(0.0, 0.25);
        f.add(Sphere(top + v(r * a.cos(), r * a.sin(), 0.0), b), 0.08);
    }
    f.apply_ops(&bone(cfg, top + v(-0.9, -0.6, -0.4), top + v(-1.7, -1.0, 2.5), 0.5, 0.05));
    for (a, ln, w) in [(-1.3_f64, 2.5, 0.62), (-1.02, 1.3, 0.5), (-2.75, 1.7, 0.6), (-0.6, 1.8, 0.5)] {
        // boiled over: flat runs widening from the rim
        let e = v(a.cos(), a.sin(), 0.0);
        f.add(Ellipsoid(c + e * 2.95 + UP * (RIM + 0.05), v(0.62, w * 1.7, 0.5), M3([e, UP.cross(e), UP])), 0.15);
        let qq = linspace(RIM - 0.3, RIM - 0.4 - ln, 7).map(|z| c + e * (prof.at(z) + 0.02) + UP * z).collect::<Vec<_>>();
        f.add(
            Tube::new(&qq, &[1.0, 0.85, 0.72, 0.66, 0.68, 0.78, 0.86].into_iter().map(|t| w * t).collect::<Vec<_>>(), false),
            0.3,
        );
    }
}

/// Long bone: shaft with two knuckles at each end.
fn bone(cfg: &Cfg, a: V3, b: V3, r: f64, k: f64) -> Vec<Op> {
    let (_, vv, w) = frame(b - a, UP);
    let mut ops = vec![add(Tube::new(&[a, (a + b) / 2.0, b], &[r, cfg.pick(r * 0.82, r), r], false), k)];
    for (q, s) in [(a, -1.0), (b, 1.0)] {
        for e in [-1.0, 1.0] {
            ops.push(add(Sphere(q + vv * e * r * 0.85 + w * s * r * 0.25, r * 1.18), 0.1));
        }
    }
    ops
}

fn ground_ops(cfg: &Cfg, r_top: f64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(2.6, 31), Noise2::new(0.75, 32));
    let fnfn = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let top = 0.22 + 0.13 * n1.at(x, y) + 0.07 * n2.at(x, y);
        let ash = (x - POT[0]).hypot(y - POT[1]);
        let top = top - 0.2 * ((4.6 - ash) / 1.0).clamp(0.0, 1.0) + 0.2 * (-((ash - 4.7) / 0.5).powi(2)).exp();
        let top = top - 0.5 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2);
        (0.7 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    let mut ops = Vec::<Op>::new();
    ops.push(add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.0)), 0.0));
    let mut rng = Rng::new(7);
    for (x, y) in
        [(-9.6, 2.6), (-8.4, 5.6), (-5.6, 8.6), (-1.4, 9.9), (2.2, 9.6), (9.8, 2.6), (-10.3, -1.4), (-2.2, 6.9), (10.3, 0.2)]
    {
        // grass
        for i in 0..cfg.choose(6, 4) {
            let a = 2.0 * PI * i as f64 / cfg.choose(6, 4) as f64 + rng.uniform(-0.4, 0.4);
            let e = v(a.cos(), a.sin(), 0.0);
            let h = rng.uniform(1.3, 2.4);
            let q = at(x, y, 0.0) + e * 0.3;
            ops.push(add(
                Tube::new(
                    &[q, q + e * 0.3 + UP * h * 0.6, q + e * 0.85 + UP * h],
                    &[cfg.pick(0.48, 0.6), cfg.pick(0.44, 0.58), cfg.pick(0.36, 0.55)],
                    false,
                ),
                0.08,
            ));
        }
    }
    for (x, y, s) in
        [(-1.6, -4.3, 0.45), (-8.8, -3.4, 0.6), (3.7, 1.0, 0.5), (-6.4, 4.4, 0.65), (-0.8, 5.2, 0.45), (9.3, -5.9 + 4.2, 0.5)]
    {
        ops.push(add(Ellipsoid(at(x, y, 0.25), v(s * 1.2, s, s * 0.8), rot(0.0, 0.0, 40.0 * x)), 0.08));
    }
    ops
}

fn hearth_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::<Op>::new();
    let c = at(POT[0], POT[1], 0.0);
    for (i, a) in [0.35_f64, 2.5, 4.35].into_iter().enumerate() {
        // three stones under the pot
        let e = v(a.cos(), a.sin(), 0.0);
        let l = Local { c: c + e * 2.75 + UP * 1.4, r: rot(6.0 * i as f64 - 6.0, 5.0, a.to_degrees() + 12.0 * i as f64), s: 1.0 };
        let _n3 = Noise2::new(1.1, (40 + i) as u64);
        let q = l.cuboid(v(0.0, 0.0, 0.0), v(1.15, 1.35, 1.85), 0.55, M3::ID);
        ops.push(add(q, 0.05));
        ops.push(add(l.ball(v(0.35, 0.2, 0.1), v(1.2, 1.3, 1.5)), 0.25));
        if !cfg.fdm {
            ops.push(sub(l.cone(v(1.6, -0.9, 0.9), v(1.45, 0.9, -0.5), 0.14, 0.14), 0.1));
        }
    }
    for (a, ln) in [(-0.85_f64, 5.0), (1.45, 4.0), (3.5, 4.7), (-2.75 + 1.2, 4.9)] {
        // logs pushed in from outside
        let e = v(a.cos(), a.sin(), 0.0);
        let (p, q) = (c + e * 0.3 + UP * 1.0, c + e * ln + UP * 0.75);
        ops.push(add(Cone(p, q, 0.62, 0.72), 0.05));
        if !cfg.fdm {
            ops.push(sub(Ring(q + e * 0.68, e.unit(), 0.32, 0.1), 0.05));
        }
    }
    let mut rng = Rng::new(12);
    for i in 0..cfg.choose(13, 9) {
        // flames licking up the pot
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / cfg.choose(13, 9) as f64;
        let e = v(a.cos(), a.sin(), 0.0);
        let s = v(-e[1], e[0], 0.0);
        let (r, h) = (rng.uniform(1.4, 2.1), rng.uniform(2.9, 4.0));
        let q = c + e * r + UP * 0.5;
        ops.push(add(
            Tube::new(
                &undead::spline(
                    &[
                        q,
                        q + e * 0.35 + UP * h * 0.4 + s * 0.35,
                        q + e * 0.75 + UP * h * 0.75 - s * 0.2,
                        q + e * 1.3 + UP * h + s * 0.2,
                    ],
                    3,
                ),
                &linspace(0.0, 1.0, 10)
                    .map(|t| interp(t, &[0.0, 0.35, 1.0], &[0.7, 0.75, cfg.pick(0.28, 0.5)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.12,
        ));
    }
    for i in 0..10 {
        // embers
        let (a, r) = (2.4 * i as f64, rng.uniform(1.0, 3.6));
        ops.push(add(Sphere(c + v(r * a.cos(), r * a.sin(), 0.25), rng.uniform(0.35, 0.6)), 0.06));
    }
    ops
}

/// Ram's skull, picked clean, with curled horns; two gnawed bones.
fn skull_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::<Op>::new();
    let l = Local { c: at(-0.2, -9.0, 1.2), r: rot(-4.0, 4.0, 18.0), s: 0.92 };
    ops.push(add(l.ball(v(0.0, 0.6, 0.35), v(1.15, 1.25, 1.0)), 0.0));
    ops.push(add(l.cone(v(0.0, 0.0, 0.1), v(0.0, -2.0, -0.5), 0.92, 0.55), 0.3));
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.ball(v(sx * 0.78, -0.35, 0.45), v(0.42, 0.45, 0.42)), 0.08));
        if !cfg.fdm {
            ops.push(sub(l.cone(v(sx * 0.18, -2.35, -0.1), v(sx * 0.22, -1.7, 0.2), 0.16, 0.16), 0.05));
        }
        let mut pp: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 15) {
            let a = 0.6 + 5.0 * t;
            let r = 1.25 - 0.45 * t;
            pp.push(l.p(v(sx * (0.75 + 1.15 * t), 1.0 + r * a.sin() * 0.9 - 0.4, 0.35 + r * a.cos() * 0.9)));
        }
        let rr = linspace(0.62, cfg.pick(0.34, 0.5), 15).collect::<Vec<_>>();
        ops.push(add(Tube::new(&pp, &rr, false), 0.08));
        if !cfg.fdm {
            for (p, r, q) in pp[1..pp.len() - 1]
                .iter()
                .copied()
                .step_by(2)
                .zip(rr[1..rr.len() - 1].iter().copied().step_by(2))
                .zip(pp[2..].iter().copied().step_by(2))
                .map(|((a, b), c)| (a, b, c))
            {
                ops.push(add(Ring(p, (q - p).unit(), r * 0.92, 0.17), 0.05));
            }
        }
    }
    ops.extend(bone(cfg, at(-9.4, -4.6, 0.6), at(-10.1, -1.6 - 0.6, 0.6), 0.45, 0.05));
    ops.extend(bone(cfg, at(2.6, -9.9, 0.65), at(4.9, -9.6, 0.65), 0.48, 0.05));
    ops
}

/// Scruffy camp dog sitting up, nose toward the ladle, one paw lifted.
fn dog_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::<Op>::new();
    let l = Local { c: DOG, r: rot(0.0, 0.0, 14.0), s: 1.06 }; // local +x is forward
    let lt = cfg.pick(0.44, 0.55);
    ops.push(add(l.ball(v(-1.3, 0.0, 1.35), v(1.45, 1.35, 1.3)), 0.0));
    ops.push(add(l.cone(v(-1.0, 0.0, 1.8), v(0.55, 0.0, 3.3), 1.3, 1.2), 0.5));
    ops.push(add(l.ball(v(0.75, 0.0, 3.1), v(0.95, 1.05, 1.25)), 0.4));
    ops.push(add(l.cone(v(0.6, 0.0, 3.9), v(1.05, 0.0, 5.2), 0.95, 0.75), 0.4));
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell(v(-0.75, s * 1.05, 1.15), v(1.25, 0.62, 1.05), rot(0.0, -20.0, 0.0)), 0.2)); // thigh
        ops.push(add(l.cone(v(-1.3, s * 1.2, 0.4), v(0.65, s * 1.3, 0.38), 0.42, 0.45), 0.15));
        ops.push(add(l.ball(v(0.8, s * 1.3, 0.36), v(0.6, 0.48, 0.4)), 0.12));
    }
    ops.push(add(
        Tube::new(
            &[(0.75, 0.6, 2.8), (1.05, 0.6, 1.5), (1.15, 0.6, 0.4)]
                .into_iter()
                .map(|p| l.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[0.62, lt, lt],
            false,
        ),
        0.2,
    ));
    ops.push(add(l.ball(v(1.4, 0.6, 0.35), v(0.62, 0.48, 0.4)), 0.12));
    ops.push(add(
        Tube::new(
            &[(0.8, -0.65, 2.8), (1.75, -0.7, 2.35), (2.2, -0.7, 2.95)]
                .into_iter()
                .map(|p| l.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[0.62, cfg.pick(lt, 0.6), cfg.pick(lt, 0.6)],
            false,
        ),
        0.2,
    )); // lifted paw
    ops.push(add(l.ball(v(2.35, -0.7, 3.15), v(0.48, 0.48, 0.5)), 0.12));
    ops.push(add(
        Tube::new(
            &[(-2.3, 0.0, 0.9), (-3.1, 0.3, 0.85), (-3.6, 0.7, 1.7), (-3.4, 0.9, 2.7)]
                .into_iter()
                .map(|p| l.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[0.6, 0.62, 0.68, lt],
            false,
        ),
        0.2,
    )); // tail
    // head thrown back
    let m = Local { c: l.p(v(1.2, 0.0, 5.6)), r: l.r * rot(0.0, -26.0, -22.0), s: 1.28 };
    ops.push(add(m.ball(v(0.0, 0.0, 0.0), v(1.12, 1.0, 0.98)), 0.25));
    ops.push(add(m.cone(v(0.5, 0.0, -0.12), v(1.75, 0.0, -0.1), 0.72, 0.52), 0.2));
    ops.push(add(m.cone(v(0.3, 0.0, -0.6), v(1.35, 0.0, -1.05), 0.5, 0.36), 0.12)); // open jaw
    ops.push(add(m.sphere(v(2.15, 0.0, 0.2), 0.34), 0.06));
    ops.push(add(
        Tube::new(
            &[(0.8, 0.0, -0.65), (1.65, -0.1, -0.85), (1.95, -0.25, -1.45)]
                .into_iter()
                .map(|p| m.p(v(p.0, p.1, p.2)))
                .collect::<Vec<_>>(),
            &[0.4, 0.42, 0.46],
            false,
        ),
        0.06,
    )); // tongue
    for s in [-1.0, 1.0] {
        ops.push(sub(m.sphere(v(0.88, s * 0.52, 0.38), 0.27), 0.08));
        ops.push(add(m.sphere(v(0.76, s * 0.5, 0.36), 0.26), 0.02));
        ops.push(add(m.cone(v(0.65, s * 0.45, 0.78), v(0.95, s * 0.75, 0.62), cfg.pick(0.22, 0.36), cfg.pick(0.22, 0.36)), 0.1)); // pleading brow
        let ear = vec![v(-0.25, s * 0.7, 0.65), v(-0.5, s * 1.25, 0.6), v(-0.65, s * 1.4, -0.15), v(-0.5, s * 1.35, -0.85)];
        ops.push(add(
            Tube::new(
                &ear.iter().copied().map(|p| m.p(p)).collect::<Vec<_>>(),
                &[cfg.pick(0.42, 0.5), cfg.pick(0.46, 0.52), 0.52, cfg.pick(0.36, 0.46)],
                false,
            ),
            0.15,
        ));
    }
    // scruff
    let mut rng = Rng::new(3);
    let n = cfg.choose(46, 20);
    for _i in 0..n {
        let (t, a) = (rng.uniform(0.0, 1.0), rng.uniform(-2.3, 2.3));
        let spine = v(
            interp(t, &[0.0, 0.45, 0.75, 1.0], &[-1.6, -0.2, 0.55, 0.85]),
            interp(t, &[0.0, 0.45, 0.75, 1.0], &[0.0, 0.0, 0.0, 0.0]),
            interp(t, &[0.0, 0.45, 0.75, 1.0], &[1.7, 2.6, 3.5, 4.9]),
        );
        let rad = interp(t, &[0.0, 0.45, 0.75, 1.0], &[1.2, 1.22, 1.08, 0.82]);
        let back = v(-0.75, 0.0, 0.65);
        let o = back * a.cos() + v(0.0, 1.0, 0.0) * a.sin();
        let q = spine + o * rad * 0.92;
        let d = v(-0.35, 0.0, -0.95) + rng.normal3(0.0, 1.0) * 0.2;
        ops.push(add(
            Tube::new(
                &[l.p(q), l.p(q + o * 0.22 + d * 0.35), l.p(q + o * 0.18 + d * 0.95)],
                &[cfg.pick(0.34, 0.5), cfg.pick(0.32, 0.5), cfg.pick(0.17, 0.42)],
                false,
            ),
            0.07,
        ));
    }
    ops.push(add(Ring(l.p(v(0.85, 0.0, 4.55)), (l.r * v(0.35, 0.0, 1.0).unit()).unit(), 0.92, cfg.pick(0.3, 0.36)), 0.06)); // rope collar
    ops
}

/// Chopping block behind him: a joint of mutton, an onion and knife scars.
fn block_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::<Op>::new();
    let c = at(6.6, 5.6, 0.0);
    let (rr, h) = (2.75, 3.3);
    let log = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (th, r) = (y.atan2(x), x.hypot(y));
            let bark = cfg.pick(0.13, 0.05) * (17.0 * th + 1.2 * (1.5 * z).sin()).sin() + 0.1 * (3.0 * th).sin();
            let flare = 0.45 * (1.0 - z / 1.4).clamp(0.0, 1.0).powi(2);
            let rings = 0.07 * (2.0 * PI * r / 0.8).cos() * ((rr - 0.5 - r) / 0.3).clamp(0.0, 1.0) * cfg.choose(1, 0) as f64;
            smax((r - rr - bark - flare) * 0.8, (z - h - rings).max(-0.4 - z), 0.15)
        }
    };
    ops.push(add(Func(log, c + v(-3.5, -3.5, -0.4), c + v(3.5, 3.5, h + 0.15)), 0.0));
    for (a, b) in [((-1.8, -1.2), (-0.2, -1.9)), ((-2.0, 0.2), (-1.0, -1.2))] {
        ops.push(sub(
            Cone(c + v(a.0, a.1, h + 0.05), c + v(b.0, b.1, h + 0.05), cfg.pick(0.15, 0.12), cfg.pick(0.15, 0.12)),
            0.03,
        ));
    }
    let t = c + UP * h;
    ops.push(add(
        Union(
            vec![
                Box::new(Ellipsoid(t + v(0.75, 0.5, 1.0), v(1.55, 1.2, 1.15), rot(0.0, 12.0, 25.0))),
                Box::new(Cone(t + v(-0.2, 0.0, 0.95), t + v(-1.5, -0.6, 0.85), 0.85, 0.5)),
            ],
            0.4,
        ),
        0.06,
    )); // leg of mutton
    ops.push(sub(Ring(t + v(1.95, 1.05, 0.9), v(0.9, 0.42, -0.1).unit(), 0.62, 0.13), 0.08)); // cut face: fat round the lean
    ops.extend(bone(cfg, t + v(-1.3, -0.5, 0.85), t + v(-2.7, -1.15, 0.8), cfg.pick(0.4, 0.58), 0.05));
    let q = t + v(0.7, -1.55, 0.65); // onion
    ops.push(add(Ellipsoid(q, v(0.8, 0.8, 0.72), M3::ID), 0.05));
    ops.push(add(
        Tube::new(
            &[q + UP * 0.5, q + v(0.05, 0.0, 1.0), q + v(0.25, -0.1, 1.45)],
            &[cfg.pick(0.42, 0.6), cfg.pick(0.32, 0.58), cfg.pick(0.3, 0.55)],
            false,
        ),
        0.15,
    ));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1850;
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 28.5), cfg.vox(cfg.pick(0.115, 0.12)));
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    cleaver(cfg, &mut f);
    pouch(cfg, &mut f);
    arms(cfg, &mut f);
    head(cfg, &mut f);
    ladle(cfg, &mut f);
    pot(cfg, &mut f);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r + 0.1));
    f.fill_voids();
    let m = f.to_solid()?;
    let mut g = Field::from_ops(
        &{
            let mut all: Vec<Op> = ground_ops(cfg, r_top);
            all.extend(hearth_ops(cfg));
            all.extend(skull_ops(cfg));
            all.extend(dog_ops(cfg));
            all.extend(block_ops(cfg));
            all
        },
        cfg.vox(cfg.pick(0.115, 0.12)),
        0.63,
    );
    g.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.0 { r_top - 0.1 } else { r - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    g.fill_voids();
    let out = bevel_base(DIAM, cfg).union(&g.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", (HEAD_C + HEAD_R * v(0.0, 0.3, 2.54) * HS)[2] - H)])
}
