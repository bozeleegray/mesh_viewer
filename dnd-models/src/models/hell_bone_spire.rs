//!
use crate::geom::{interp, linspace, modulo, v, M3, V3};
use crate::kits::infernal::{flags, hook, lava_plate, pol, ZG};
use crate::kits::underdark::ball;
use crate::kits::village::{
    bx, chain, cone, cyl, cyl_y, cylinder, diff, hull, hull_points, prism_on, rod, section, union, warped_column, CLEAR, G, T,
};
use crate::kits::village_props::skull;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// twist of the ribs, degrees per mm
const TW: f64 = 1.15;
/// spiral ribs
const NR: f64 = 8.0;
/// seams of the bone spire; floors lie FL above the first two
const S1: f64 = 34.4;
/// seams of the bone spire; floors lie FL above the first two
const S2: f64 = 64.4;
/// seams of the bone spire; floors lie FL above the first two
const S3: f64 = 92.0;
/// prism map: profile (x, z), extruded towards -Y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
const LIP: f64 = 1.6;
/// floor top above its seam
const FL: f64 = 3.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(233);
    // hatch sectors in the two upper floors
    let (h1, h2) = ([128.0, 190.0], [20.0, 82.0]);
    Ok(Built {
        pieces: vec![
            ("base", spire_base(cfg, &mut rng, h1)),
            ("middle", spire_mid(cfg, &mut rng, h1, h2)),
            ("top", spire_top(cfg, &mut rng, h2)),
            ("crown", spire_crown(cfg)),
        ],
        info: Vec::new(),
    })
}

/// Solid of the radius function fn(theta in degrees, z) from z0 to z1.
fn warped(cfg: &Cfg, fn_: &dyn Fn(f64, f64) -> f64, z0: f64, z1: f64, dz: Option<f64>, nt: Option<usize>) -> Manifold {
    let nz = ((z1 - z0) / dz.unwrap_or(cfg.vox(0.45))) as usize;
    warped_column(fn_, z0, z1, nz.max(3), nt.unwrap_or(cfg.seg(360)))
}

/// Distance from the nearest rib in rib spacings, -0.5 to 0.5. th in degrees.
fn rib_u(th: f64, z: f64) -> f64 {
    let u = (th - 90.0 - 22.5 - TW * (z - 17.0)) / (360.0 / NR);
    u - u.round_ties_even()
}

/// Outer radius of the flesh wall between the ribs.
fn spire_r(z: f64) -> f64 {
    if z < S3 {
        let levels = [0.0, ZG, 8.0, 18.0, S1, 48.0, S2, 80.0, S3];
        interp(z, &levels, &[21.0, 20.6, 18.9, 17.9, 17.4, 17.9, 16.5, 15.8, 16.3])
    } else {
        1.5 + 14.8 * ((127.6 - z) / 34.0).clamp(0.0, 1.0).powf(1.5)
    }
}

/// Outer surface: ribs with knuckled vertebrae, and strands of sinew that cross the flesh between them.
fn skin(cfg: &Cfg, th: f64, z: f64) -> f64 {
    let u = rib_u(th, z);
    let k = (spire_r(z) / 15.0).clamp(0.25, 1.1);
    let rib = 1.1 * (-(u.abs() / 0.15).powi(3)).exp();
    let n = cfg.pick(18.0, 14.0);
    let sin = (n * (th + 2.1 * z) / 2.0).to_radians().cos().abs();
    let sinew = cfg.pick(0.75, 0.55) * sin.powf(0.8) * ((u.abs() - 0.14) / 0.1).clamp(0.0, 1.0);
    spire_r(z) + k * (rib + sinew)
}

fn pol3(r: f64, deg: f64, z: f64) -> V3 {
    let a = deg.to_radians();
    v(r * a.cos(), r * a.sin(), z)
}

/// The eight ribs as strings of long bones: slim shafts between knuckled ends, half sunk in the tendon that `skin`
/// raises along the same helix. Cut flat at z0 and z1, so that they run on from piece to piece.
fn spiral_ribs(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    // one bone, joint to joint
    let l = 8.6;
    let mut m: Vec<Manifold> = Vec::new();
    for k in 0..NR as i64 {
        let zs = (((z0 - 3.0) / (l / 8.0)).floor() as i64..((z1 + 3.0) / (l / 8.0)).ceil() as i64 + 1)
            .filter(|&i| ZG - 0.9 < i as f64 * (l / 8.0) && i as f64 * (l / 8.0) < 97.0)
            .map(|i| i as f64 * (l / 8.0))
            .collect::<Vec<_>>();
        let p = zs
            .iter()
            .copied()
            .map(|z| pol3(spire_r(z) + 1.0, 90.0 + 22.5 + 45.0 * k as f64 + TW * (z - 17.0), z))
            .collect::<Vec<_>>();
        let mut rr: Vec<f64> = Vec::new();
        for z in zs.iter().copied() {
            // 0 at mid-shaft, 1 at the joint
            let j = (modulo(z / l + 0.31 * k as f64, 1.0) - 0.5).abs() * 2.0;
            rr.push(if j > 0.93 { 1.05 } else { 1.12 + 0.75 * ((j - 0.45) / 0.4).clamp(0.0, 1.0).powf(1.5) });
        }
        m.push(chain(&p, &rr, cfg.seg(14)));
    }
    &union(&m) ^ &bx(-40.0, 40.0, -40.0, 40.0, z0, z1)
}

/// Inner surface: the wall is T thick at its thinnest; low rib bows stand into the room.
fn bore(th: f64, z: f64) -> f64 {
    let u = (th + 40.0 + 0.9 * z) / 30.0;
    let u = u - u.round_ties_even();
    spire_r(z) - T - 0.6 * (-(u.abs() / 0.2).powi(3)).exp()
}

/// Half-widths of the mouth: wide jaws, pointed palate 30.6 mm above the floor.
fn mouth_outline() -> Vec<[f64; 2]> {
    let prof = vec![
        [ZG - 0.4, 5.4],
        [6.0, 6.0],
        [11.0, 6.2],
        [16.0, 6.0],
        [20.5, 5.4],
        [24.5, 4.4],
        [28.0, 3.0],
        [30.8, 1.4],
        [32.6, 0.0],
    ];
    let left = prof.iter().copied().map(|[z, w]| [-w, z]).collect::<Vec<_>>();
    [left.clone(), left[..left.len() - 1].iter().copied().rev().map(|[u, z]| [-u, z]).collect::<Vec<_>>()].concat()
}

fn sector(ri: f64, ro: f64, a0: f64, a1: f64, z0: f64, z1: f64) -> Manifold {
    let n = (((a1 - a0).abs() / 6.0) as i64 + 2).max(3) as usize;
    let p = [
        linspace(a0, a1, n).map(|a| pol(ro, a)).collect::<Vec<_>>(),
        linspace(a1, a0, n).map(|a| pol(ri, a)).collect::<Vec<_>>(),
    ]
    .concat();
    Manifold::extrude(&section(&p), z1 - z0).translate(0.0, 0.0, z0)
}

/// Ledge with a 45-degree underside inside the wall top z and the locating lip on it; the lip is left out over the
/// hatch (gap = (a0, a1)), which also keys how the next piece turns.
fn rd_lip(cfg: &Cfg, z: f64, gap: Option<[f64; 2]>) -> Manifold {
    let r = spire_r(z) - T;
    let led = &(&cyl(0.0, 0.0, z - LIP - 0.8, r + 0.8, LIP + 0.8, cfg.seg(96))
        - &cyl(0.0, 0.0, z - 9.0, r - LIP, 20.0, cfg.seg(96)))
        - &cylinder(LIP + 0.6, r + 0.6, r - LIP, cfg.seg(96)).translate(0.0, 0.0, z - LIP - 0.81);
    let lip = &cyl(0.0, 0.0, z - 0.01, r, 1.8, cfg.seg(96)) - &cyl(0.0, 0.0, z - 1.0, r - LIP, 9.0, cfg.seg(96));
    let m = &led + &lip;
    match gap {
        Some(gap) => &m - &sector(3.0, r + 0.02, gap[0] - 5.5, gap[1] + 5.5, z - 9.0, z + 9.0),
        None => m.clone(),
    }
}

/// Fleshy lips along an outline [(u, z)] laid on the front of the wall, with teeth at the given outline indices that
/// point at (0, z_c).
fn lipped(
    cfg: &Cfg,
    outline: &[[f64; 2]],
    r_lip: f64,
    ring_r: f64,
    z_c: &dyn Fn(f64) -> f64,
    teeth: &[[f64; 2]],
    tooth: f64,
) -> Manifold {
    let y_of = |u_: f64, z: f64| -((spire_r(z) + r_lip).powi(2) - u_ * u_).max(1.0).sqrt();
    let big_p = outline.iter().copied().map(|[u_, z]| v(u_, y_of(u_, z), z)).collect::<Vec<_>>();
    let mut m = vec![chain(&big_p, &[ring_r], 14)];
    for [k, ln] in teeth.iter().copied() {
        let p = big_p[k as i64 as usize];
        let mut d = v(-p[0], 0.0, z_c(p[2]) - p[2]);
        d = d / d.len();
        let q = p + d * (ring_r + ln * tooth) + V3([0.0, -0.3, 0.0]);
        m.push(hull(&[
            ball(cfg, (p + d * 0.4)[0], (p + d * 0.4)[1], (p + d * 0.4)[2], 1.05, [1.0, 1.0, 1.0], 12),
            ball(cfg, q[0], q[1], q[2], cfg.pick(0.3, 0.5), [1.0, 1.0, 1.0], 10),
        ]));
    }
    union(&m)
}

/// Winding stair of n solid steps against the wall, every tread a bone slab with a knuckled nose.
fn bone_stair(cfg: &Cfg, z0: f64, z1: f64, a0: f64, sweep: f64, n: i64, ri: f64, ro: f64) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let (a, b) = (a0 + sweep * k as f64 / n as f64, a0 + sweep * (k as f64 + 1.0) / n as f64);
        let zt = z0 + (z1 - z0) * (k as f64 + 1.0) / n as f64;
        m.extend([sector(ri + 0.5, ro, a, b + 0.6, z0 - 0.3, zt - 0.4), sector(ri, ro, a, b + 0.6, zt - cfg.pick(1.0, 1.2), zt)]);
        m.push(ball(cfg, pol(ri + 0.35, (a + b) / 2.0)[0], pol(ri + 0.35, (a + b) / 2.0)[1], zt - 0.8, 0.9, [1.0, 1.0, 1.0], 12));
    }
    union(&m)
}

fn spire_base(cfg: &Cfg, rng: &mut Rng, hatch: [f64; 2]) -> Manifold {
    let m = vec![warped(cfg, &(|th, z| skin(cfg, th, z)), ZG - 0.8, S1, None, None), spiral_ribs(cfg, ZG - 0.8, S1)];
    let m = diff(&union(&m), &[warped(cfg, &(|th, z| bore(th, z)), ZG, S1 + 1.0, None, None)]);
    let mo = mouth_outline();
    let door = prism_on(&mo.iter().copied().map(|[u_, z]| [u_, z.max(ZG)]).collect::<Vec<_>>(), 10.0, 30.0, XZ, V3::splat(0.0));
    let m = diff(&m, &[door]);
    let mut add = vec![rd_lip(cfg, S1, Some(hatch))];
    let ch = |z: f64| (z - 5.0).min(24.0);
    let teeth = [
        [[4.0, 0.55], [5.0, 0.8], [6.0, 1.0]].into_iter().map(|[k, ln]| [k, ln]).collect::<Vec<_>>(),
        [[4.0, 0.55], [5.0, 0.8], [6.0, 1.0]].into_iter().map(|[k, ln]| [16.0 - k, ln]).collect::<Vec<_>>(),
    ]
    .concat();
    let lips = lipped(cfg, &mo, 0.9, 1.55, &ch, &teeth, 2.4);
    add.push(lips);
    // lower jaw: tusks either side of the threshold and a tongue of steps
    for q in [-1.0, 1.0] {
        add.push(hook(
            cfg,
            &[v(q * 7.6, -20.6, ZG - 0.3), v(q * 8.8, -23.4, 6.0), v(q * 6.6, -22.4, 11.5)],
            1.5,
            cfg.pick(0.45, 0.6),
            9,
            14,
        ));
    }
    add.push(
        &hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for [a, y, z] in [
                    [5.0, -17.6, ZG - 0.2],
                    [4.6, -17.6, ZG + 0.4],
                    [4.4, -22.0, ZG + 0.4],
                    [2.6, -24.6, ZG + 0.3],
                    [4.6, -22.0, ZG - 0.2],
                    [2.8, -25.0, ZG - 0.2],
                ] {
                    list.push(v(q * a, y, z));
                }
            }
            list
        }) - &rod(v(0.0, -17.0, ZG + 0.75), v(0.0, -26.0, ZG + 0.6), 0.55, 10),
    );
    // roots: every rib runs out over the crust as a claw
    for k in 0..NR as i64 {
        let a = 90.0 + 22.5 + 45.0 * k as f64 + TW * (9.0 - 17.0);
        if (modulo(a + 90.0 + 180.0, 360.0) - 180.0).abs() < 26.0 {
            continue;
        }
        let lim = (25.6 / (a + 10.0).to_radians().cos().abs().max((a + 10.0).to_radians().sin().abs())).min(29.5) - 1.2;
        add.push(hook(
            cfg,
            &[pol3(19.0, a, 11.0), pol3(21.5, a + 2.0, 7.0), pol3(lim - 2.5, a + 8.0, 5.0), pol3(lim, a + 12.0, ZG - 0.2)],
            1.9,
            0.75,
            9,
            16,
        ));
        add.push(hook(
            cfg,
            &[pol3(20.4, a + 9.0, 5.0), pol3(22.5, a + 16.0, 4.0), pol3((lim - 1.0).min(26.0), a + 22.0, ZG)],
            1.1,
            0.6,
            7,
            12,
        ));
    }
    add.push(
        &bone_stair(cfg, ZG, S1 - 0.2, -62.0, 250.0, 15, 11.8, 17.0)
            ^ &warped(cfg, &(|_: f64, z: f64| spire_r(z) - 0.8), 0.0, S1 + 1.0, Some(2.0), None),
    );
    // floor: slabs like fused bone, a carved spiral, remains
    let fl = &flags(cfg, -11.5, 11.5, -11.5, 11.5, ZG, rng, 4.2, 0xb5c84f) ^ &cyl(0.0, 0.0, 0.0, 11.4, 50.0, 48);
    add.extend([
        skull(cfg, -9.0, -10.6, ZG + 1.4, 3.3, -40.0),
        chain(&[v(-12.6, -7.2, ZG + 0.5), v(-9.2, -6.2, ZG + 0.5)], &[0.6], 10),
    ]);
    let hp = G - 0.2;
    let keep = cyl(0.0, 0.0, 0.0, 20.4, 10.0, 64);
    let m = union(&[vec![lava_plate(cfg, hp, hp, rng, 5.4, &keep), m], add].concat());
    &diff(&m, &[fl]) ^ &bx(-hp, hp, -hp, hp, 0.0, 300.0)
}

fn rd_groove(cfg: &Cfg, z: f64, gap: [f64; 2]) -> Manifold {
    let r = spire_r(z) - T;
    let m = &cyl(0.0, 0.0, z - 1.0, r + CLEAR, 3.1, cfg.seg(96)) - &cyl(0.0, 0.0, z - 2.0, r - LIP - CLEAR, 9.0, cfg.seg(96));
    &m - &sector(3.0, 30.0, gap[0] - 4.0, gap[1] + 4.0, z - 9.0, z + 9.0)
}

/// Eye in the front wall: almond opening (half-width a, half-height b), fleshy lids with lashes of bone, and a
/// slit-pupilled ball held in the opening by four cords. Returns (cutter, solid).
fn eye(cfg: &Cfg, z: f64, a: f64, b: f64) -> [Manifold; 2] {
    let t = linspace(0.0, 2.0 * PI, 33).collect::<Vec<_>>()[..linspace(0.0, 2.0 * PI, 33).collect::<Vec<_>>().len() - 1].to_vec();
    let al = t.iter().copied().map(|q| [a * q.cos(), z + b * q.sin() * q.sin().abs().powf(0.35)]).collect::<Vec<_>>();
    let cut = prism_on(&al, 8.0, 30.0, XZ, V3::splat(0.0));
    let lids = lipped(cfg, &[al.clone(), al[..1].to_vec()].concat(), 0.7, 1.25, &(|_: f64| z), &[], 2.4);
    let r = 3.3;
    let yc = -spire_r(z) + 1.9;
    let ey = ball(cfg, 0.0, yc, z, r, [1.0, 1.0, 1.0], 48);
    let d_ = cfg.pick(0.45, 0.5);
    let slit = hull_points(
        &[
            [-1.0, 1.0].into_iter().map(|q| v(0.0, yc - r - 1.0, z + q * 2.1)).collect::<Vec<_>>(),
            [-1.0, 1.0].into_iter().map(|q| v(q * 0.65, yc - r - 1.0, z)).collect::<Vec<_>>(),
            [-1.0, 1.0].into_iter().map(|q| v(0.0, yc - r + d_ + 0.3, z + q * 1.7)).collect::<Vec<_>>(),
            [-1.0, 1.0].into_iter().map(|q| v(q * 0.6, yc - r + d_ + 0.3, z)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let iris = &(&cyl_y(0.0, z, 2.25, yc - 9.0, yc, 40) - &cyl_y(0.0, z, 1.75, yc - 10.0, yc + 1.0, 40))
        - &ball(cfg, 0.0, yc, z, r - 0.35, [1.0, 1.0, 1.0], 48);
    let ey = diff(&ey, &[slit, iris]);
    let cords = {
        let mut list = Vec::new();
        for q in [-1.0, 1.0] {
            for s in [-1.0, 1.0] {
                list.push(chain(
                    &[v(0.0, yc + 0.3, z), v(q * a * 0.62, yc - 0.1, z + s * b * 0.72)],
                    &[cfg.pick(0.75, 0.85)],
                    12,
                ));
            }
        }
        list
    };
    let mut lash: Vec<Manifold> = Vec::new();
    for q in [35.0_f64, 62.0, 90.0, 118.0, 145.0] {
        let qq = q.to_radians();
        let (u_, zz) = (a * qq.cos(), z + b * qq.sin().powf(1.35));
        let y = -((spire_r(zz) + 0.8).powi(2) - u_ * u_).sqrt();
        lash.push(hook(
            cfg,
            &[v(u_, y, zz + 0.6), v(u_ * 1.12, y - 2.0, zz + 2.4), v(u_ * 1.3, y - 1.8, zz + 4.8)],
            0.95,
            cfg.pick(0.4, 0.55),
            7,
            12,
        ));
    }
    [cut, union(&[vec![lids, ey], cords, lash].concat())]
}

/// Wrapped victim hanging head down from a thread at the top z: wound with silk, face pressing through.
fn cocoon(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64) -> Manifold {
    let prof = |t: f64| r * (PI * (0.06 + 0.88 * t).clamp(0.0, 1.0)).sin().clamp(0.0, 1.0).powf(0.6) * (0.82 + 0.28 * (1.0 - t));
    let fn_ = |th: f64, q: f64| {
        (prof((q + l) / l)
            + cfg.pick(0.2, 0.25) * (2.0 * PI * q / cfg.pick(1.5, 2.2) + th.to_radians()).sin()
            + 0.12 * (3.0 * th).to_radians().sin())
        .max(0.5)
    };
    let b = warped(cfg, &fn_, -l, 0.0, Some(0.3), Some(cfg.seg(64)));
    let out = y.atan2(x).to_degrees();
    let face = union(&[
        ball(cfg, 0.62 * r, 0.0, -0.76 * l, 0.55 * r, [1.0, 0.85, 1.15], 20),
        ball(cfg, 0.5 * r, 0.0, -0.42 * l, 0.62 * r, [1.0, 1.1, 1.2], 20),
    ]);
    let face = diff(
        &face,
        &[-1.0, 1.0]
            .into_iter()
            .map(|q| ball(cfg, 1.14 * r, q * 0.2 * r, -0.74 * l, 0.17 * r, [1.0, 1.0, 1.0], 10))
            .collect::<Vec<_>>(),
    );
    (&b + &face).rotate(0.0, 0.0, out).translate(x, y, z)
}

/// Round iron cage hanging from its top z: bowed bars, two hoops, a spiked floor and a skull inside.
fn cage(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64) -> Manifold {
    let br = cfg.pick(0.5, 0.65);
    let mut m = vec![
        cyl(x, y, z - l, r, 1.1, 32),
        cone(x, y, z - l - 1.4, 0.5, r * 0.8, 1.45, 24),
        cone(x, y, z - 1.6, r * 0.8, 0.8, 1.6, 32),
    ];
    for k in 0..6 {
        let a = 60 * k + 15;
        m.push(hook(
            cfg,
            &[
                V3([x, y, 0.0]) + pol3(r - 0.5, a as f64, z - l + 0.8),
                V3([x, y, 0.0]) + pol3(r + 0.5, a as f64, z - l / 2.0),
                V3([x, y, 0.0]) + pol3(r * 0.72, a as f64, z - 1.2),
            ],
            br,
            br,
            7,
            10,
        ));
    }
    let zh = z - 0.45 * l;
    m.push(&cyl(x, y, zh - 0.55, r + 0.35, 1.1, 32) - &cyl(x, y, zh - 2.0, r - 0.75, 4.0, 32));
    let out = y.atan2(x).to_degrees();
    m.extend([
        skull(cfg, x, y, z - l + 2.3, cfg.pick(3.0, 3.4), out + 90.0),
        chain(&[v(x - 1.4, y - 1.0, z - l + 1.3), v(x + 1.4, y + 1.0, z - l + 1.3)], &[0.6], 10),
    ]);
    union(&m)
}

/// Claw arm that grows out of the wall at height z over a plate corner and holds a cocoon or a cage.
fn gibbet(cfg: &Cfg, ang: f64, z: f64, kind: &str) -> Manifold {
    let r = spire_r(z);
    let [x, y] = pol(26.4, ang);
    let mut m = vec![
        hook(
            cfg,
            &[
                pol3(r - 1.0, ang, z - 7.0),
                pol3(r + 5.0, ang, z - 2.0),
                pol3(r + 6.0, ang, z + 4.0),
                pol3(27.6, ang, z + 2.0),
                pol3(28.4, ang, z - 2.4),
            ],
            1.8,
            cfg.pick(0.55, 0.65),
            14,
            14,
        ),
        hook(
            cfg,
            &[pol3(r + 3.0, ang, z - 1.4), pol3(r + 4.6, ang, z + 2.6), pol3(r + 2.0, ang, z + 6.4)],
            1.0,
            cfg.pick(0.45, 0.6),
            7,
            14,
        ),
    ];
    let zt = z - 2.6;
    m.push(cyl(x, y, zt - 0.6, cfg.pick(0.55, 0.65), z + 1.4 - zt, 12));
    m.push(if kind == "cocoon" { cocoon(cfg, x, y, zt, 13.5, 3.2) } else { cage(cfg, x, y, zt, 11.5, 3.3) });
    union(&m)
}

/// Living heart fused to the inner wall, with its vessels.
fn heart(cfg: &Cfg, ang: f64, z: f64, r_wall: f64) -> Manifold {
    let mut m = vec![hull(&[
        ball(cfg, -1.0, -1.0, 1.0, 1.9, [1.0, 1.0, 1.0], 18),
        ball(cfg, 1.1, -1.0, 1.2, 1.7, [1.0, 1.0, 1.0], 18),
        ball(cfg, 0.3, -0.9, -2.6, 0.9, [1.0, 1.0, 1.0], 14),
    ])];
    for p in [
        [[-1.0, -0.8, 2.0], [-2.6, 0.2, 5.4], [-1.6, 0.8, 9.0]],
        [[1.0, -0.8, 2.4], [2.4, 0.4, 5.0], [3.6, 0.9, 8.0]],
        [[-1.8, -0.4, 0.2], [-4.4, 0.6, 0.6], [-5.0, 1.0, -3.0]],
        [[1.6, -0.4, 0.0], [4.2, 0.6, -0.8], [4.6, 1.0, -4.0]],
    ] {
        m.push(hook(cfg, &p.map(V3), 0.9, 0.65, 7, 12));
    }
    union(&m).translate(0.0, r_wall, z).rotate(0.0, 0.0, ang - 90.0)
}

fn spire_mid(cfg: &Cfg, rng: &mut Rng, below: [f64; 2], hatch: [f64; 2]) -> Manifold {
    let zf = S1 + FL;
    let m = diff(
        &(&warped(cfg, &(|th, z| skin(cfg, th, z)), S1, S2, None, None) + &spiral_ribs(cfg, S1, S2)),
        &[
            warped(cfg, &(|th, z| bore(th, z)), zf, S2 + 1.0, None, None),
            rd_groove(cfg, S1, below),
            sector(10.9, spire_r(zf) - T - 0.1, below[0], below[1], S1 - 1.0, zf + 1.0),
        ],
    );
    let [cut, solid] = eye(cfg, 54.0, 7.4, 4.9);
    let fl = &(&flags(cfg, -15.0, 15.0, -15.0, 15.0, zf, rng, 4.4, 0x66e15ca50cc5) ^ &cyl(0.0, 0.0, 0.0, 14.6, 90.0, 48))
        - &sector(9.8, 17.0, below[0] - 5.0, below[1] + 5.0, 0.0, 90.0);
    let st = &bone_stair(cfg, zf, S2 - 0.2, 198.0, 242.0, 13, 10.6, 16.0)
        ^ &warped(cfg, &(|_: f64, z: f64| spire_r(z) - 0.8), S1, S2 + 1.0, Some(2.0), None);
    let m = diff(&m, &[cut.clone(), fl]);
    let m = union(
        &[
            vec![m, &st - &cut, solid, rd_lip(cfg, S2, Some(hatch))],
            [(-45.0, 57.0, "cage"), (-135.0, 60.0, "cocoon"), (45.0, 60.0, "cocoon"), (135.0, 56.0, "cage")]
                .into_iter()
                .map(|(a, z, k)| gibbet(cfg, a, z, k))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let m = union(&[m, heart(cfg, 103.0, zf + 11.0, spire_r(50.0) - T + 0.1)]);
    let hp = G - 0.2;
    &m ^ &bx(-hp, hp, -hp, hp, S1, 300.0)
}

/// Seat of long bones with a fan of rib spikes, back to the wall.
fn bone_throne(cfg: &Cfg, ang: f64, r: f64, z: f64) -> Manifold {
    let mut m = vec![
        bx(-2.6, 2.6, -2.0, 2.4, z - 0.2, z + 4.4),
        bx(-3.0, 3.0, -2.4, 2.4, z + 4.2, z + 5.4),
        bx(-2.8, 2.8, 1.2, 2.6, z + 4.2, z + 11.0),
    ];
    for k in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        m.push(hook(
            cfg,
            &[v(1.1 * k, 1.8, z + 10.0), v(1.6 * k, 1.8, z + 13.0), v(1.9 * k, 1.8, z + 16.0 - k.abs())],
            0.8,
            cfg.pick(0.45, 0.6),
            6,
            12,
        ));
    }
    for q in [-1.0, 1.0] {
        m.push(chain(&[v(q * 2.7, -1.9, z + 5.0), v(q * 2.9, -1.9, z + 7.6), v(q * 2.7, 1.6, z + 8.2)], &[0.75], 12));
    }
    for q in [-1.0, 1.0] {
        m.push(skull(cfg, q * 2.8, -2.0, z + 8.6, 2.6, 0.0));
    }
    union(&m).translate(0.0, r, 0.0).rotate(0.0, 0.0, ang - 90.0)
}

fn eggs(cfg: &Cfg, x: f64, y: f64, z: f64, n: i64, s: f64) -> Manifold {
    let mut m = vec![cone(x, y, z - 0.2, 3.9 * s, 3.0 * s, 1.0, 28)];
    for [a, b] in
        [vec![[0.0, 0.0]], (0..n - 1).map(|k| pol(2.1, 360.0 * k as f64 / (n as f64 - 1.0))).collect::<Vec<_>>()].concat()
    {
        m.push(ball(cfg, x + a * s, y + b * s, z + 1.9 * s, 1.45 * s, [1.0, 1.0, 1.45], 18));
    }
    for k in 0..8 {
        m.push(chain(
            &[
                V3([x, y, 0.0]) + pol3(3.6 * s, 45.0 * k as f64, z + 0.2),
                V3([x, y, 0.0]) + pol3(3.0 * s, 45.0 * k as f64 + 22.0, z + 1.8),
            ],
            &[cfg.pick(0.5, 0.6)],
            10,
        ));
    }
    union(&m)
}

fn spire_top(cfg: &Cfg, rng: &mut Rng, below: [f64; 2]) -> Manifold {
    let zf = S2 + FL;
    let m = diff(
        &(&warped(cfg, &(|th, z| skin(cfg, th, z)), S2, S3, None, None) + &spiral_ribs(cfg, S2, S3)),
        &[
            warped(cfg, &(|th, z| bore(th, z)), zf, S3 + 1.0, None, None),
            rd_groove(cfg, S2, below),
            sector(9.7, spire_r(zf) - T - 0.1, below[0], below[1], S2 - 1.0, zf + 1.0),
        ],
    );
    // lancets between the ribs, turning with them
    let w = 4.3;
    let mut cut: Vec<Manifold> = Vec::new();
    for k in 0..NR as i64 {
        let mut s: Vec<Manifold> = Vec::new();
        for (z, q) in linspace(73.0, 87.4, 8).zip([0.25, 0.8, 1.0, 1.0, 1.0, 0.9, 0.6, 0.12]) {
            let a = 90.0 + 45.0 * k as f64 + TW * (z - 17.0);
            s.push(bx(9.0, 22.0, -w * q / 2.0, w * q / 2.0, z - 0.05, z + 0.05).rotate(0.0, 0.0, a));
        }
        cut.push(union(&s.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>()));
    }
    let fl = &(&flags(cfg, -13.5, 13.5, -13.5, 13.5, zf, rng, 4.2, 0x11873f7e6) ^ &cyl(0.0, 0.0, 0.0, 13.4, 90.0, 48))
        - &sector(8.6, 17.0, below[0] - 5.0, below[1] + 5.0, 0.0, 90.0);
    let m = diff(&m, &[cut, vec![fl]].concat());
    // gristle rim round every lancet
    let mut fr: Vec<Manifold> = Vec::new();
    let (zq, wq) = (
        linspace(73.0, 87.4, 8).collect::<Vec<_>>(),
        vec![0.25, 0.8, 1.0, 1.0, 1.0, 0.9, 0.6, 0.12].into_iter().map(|x| x * w).map(|x| x / 2.0).collect::<Vec<_>>(),
    );
    for k in 0..NR as i64 {
        let side = |q: f64| {
            zq.iter()
                .copied()
                .zip(wq.iter().copied())
                .map(|(z, h)| {
                    pol3(
                        (spire_r(z) + 0.35).hypot(h),
                        90.0 + 45.0 * k as f64 + TW * (z - 17.0) + q * h.atan2(spire_r(z) + 0.35).to_degrees(),
                        z,
                    )
                })
                .collect::<Vec<_>>()
        };
        let o = [side(1.0), side(-1.0).iter().rev().cloned().collect::<Vec<_>>()].concat();
        fr.push(chain(&[o.clone(), o[..1].to_vec()].concat(), &[cfg.pick(0.95, 1.2)], cfg.seg(14)));
    }
    let mut m = union(
        &[
            vec![m],
            fr,
            vec![
                rd_lip(cfg, S3, None),
                bone_throne(cfg, 200.0, 10.4, zf),
                eggs(cfg, pol(9.2, 285.0)[0], pol(9.2, 285.0)[1], zf, 5, 0.85),
                skull(cfg, pol(10.6, 330.0)[0], pol(10.6, 330.0)[1], zf + 1.3, 3.0, 60.0),
            ],
        ]
        .concat(),
    );
    // a brow of small claws under the seam
    for k in 0..NR as i64 {
        let a = 90.0 + 45.0 * k as f64 + TW * (89.0 - 17.0);
        let r = spire_r(88.5);
        m = &m
            + &hook(
                cfg,
                &[pol3(r - 0.4, a, 87.6), pol3(r + 2.6, a, 88.0), pol3(r + 2.6, a, 91.6)],
                1.0,
                cfg.pick(0.45, 0.6),
                6,
                12,
            );
    }
    &m ^ &bx(-30.0, 30.0, -30.0, 30.0, S2, 300.0)
}

fn spire_crown(cfg: &Cfg) -> Manifold {
    let r = spire_r(S3) - T;
    let cav = union(&[
        cyl(0.0, 0.0, S3 - 1.0, r + CLEAR, 3.1, cfg.seg(96)),
        cylinder(r + CLEAR - 0.6, r + CLEAR - 0.6, 0.02, cfg.seg(96)).translate(0.0, 0.0, S3 + 2.09),
    ]);
    let m = warped(cfg, &(|th, z| skin(cfg, th, z)), S3, 119.5, None, None);
    let mut m = diff(&m, &[cav]);
    // rib claws spring from the ribs and close round the spike
    for k in 0..NR as i64 {
        let a = 90.0 + 22.5 + 45.0 * k as f64 + TW * (S3 + 1.5 - 17.0);
        let h = if k % 2 != 0 { 20.0 } else { 15.0 };
        m = &m
            + &hook(
                cfg,
                &[
                    pol3(r + 2.2, a, S3 + 2.0),
                    pol3(r + 8.0, a + 8.0, S3 + 8.0),
                    pol3(r + 3.0, a + 26.0, S3 + h),
                    pol3(r - 5.5, a + 36.0, S3 + h + 6.0),
                ],
                1.7,
                cfg.pick(0.5, 0.65),
                13,
                16,
            );
    }
    let m = &m
        + &hook(
            cfg,
            &[v(0.0, 0.0, 118.0), v(0.2, 0.0, 122.0), v(2.6, 0.0, 126.0), v(0.4, 0.8, 131.0)],
            2.6,
            cfg.pick(0.5, 0.65),
            8,
            16,
        );
    &m ^ &bx(-30.0, 30.0, -30.0, 30.0, S3, 300.0)
}
