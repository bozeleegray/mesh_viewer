//! Colossal Stone Head (#140), 1x1, one piece of solid scenery: a carved head tilted back and to one side, sunk
//! to the chin in heaped soil with a clear soil line, cracked, mossy and overgrown, with offering bowls on a low
//! stone ledge before the chin.
use crate::geom::{M3, V3, rot, v};
use crate::kits::jungle::{Surface, bloom, jungle_plate, litter, moss, tuft, vine};
use crate::kits::underdark::{Area, PH, ball, filled, lathe, rock};
use crate::kits::village::{bx, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Func, Local, Op, Prim, add, sub};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 140;
    let mut rng = Rng::new(seed as u64);
    let h = 12.65;
    let yaw = 10.0;
    // tilted back, leaning right, turned a little
    let l = Local { c: v(-1.6, -0.7, PH - 2.0), r: rot(-15.0, 12.0, yaw), s: 1.0 };
    let (n1, n2) = (Noise3::new(1.6, (seed + 7) as u64), Noise3::new(0.7, (seed + 8) as u64));
    // lumpy soil, rougher than the stone
    let clod = move |p: V3| 0.42 * n1.at(p) + 0.22 * n2.at(p);
    // heaped round the back and sides
    // higher on the sunken right side
    // low lip under the chin
    let soil = vec![
        Displace(Ellipsoid(v(-0.6, 3.0, PH - 3.6), v(10.6, 9.0, 8.4), M3::ID), clod.clone(), 0.7),
        Displace(Ellipsoid(v(5.6, 0.4, PH - 1.6), v(5.2, 6.4, 4.6), M3::ID), clod.clone(), 0.7),
        Displace(Ellipsoid(v(-0.4, -4.4, PH - 1.8), v(9.4, 3.4, 3.3), M3::ID), clod.clone(), 0.7),
    ];
    let chin = l.p(v(0.0, -7.8, 1.8));
    let ry = rot(0.0, 0.0, yaw);
    let lc = v(chin[0] + 0.4, chin[1] - 3.1, PH + 0.25);
    // offering ledge, a flat-topped slab before the chin
    let ledge = Cuboid(lc, v(4.8, 1.8, 0.8), 0.35, ry);
    let face = colossal_face(cfg, &l, seed);
    // cracks, laid on a coarse probe of the head: one down the right of the forehead, over the band and the outer
    // brow to the cheek; one across the crown behind the plumes
    let ps = Surface::new(&rock(cfg, &face, 0.4));
    let mut cr = crack_ops(
        cfg,
        &ps.path(&[[4.4, 18.0], [4.0, 16.4], [5.0, 14.8], [4.6, 13.0], [5.6, 11.6], [6.8, 10.0], [6.6, 8.0]], Some(0.0), 0.7),
        &mut rng,
        0.08,
    );
    cr.extend(crack_ops(cfg, &ps.path(&[[-4.2, 9.0], [-2.6, 7.4], [-3.2, 5.6], [-1.8, 4.0]], None, 0.7), &mut rng, 0.08));
    let ops = [soil.into_iter().map(|p| add(p, 1.4)).collect::<Vec<_>>(), face, cr, vec![add(ledge, 0.3)]]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    // level ground under the ledge
    let fl = [Area::Rect([lc[0] - 6.0, lc[0] + 6.0, lc[1] - 3.0, lc[1] + 2.0])];
    let m = jungle_plate(cfg, 1.0, 1.0, seed, &fl, ops, 0.8, 0.2, &[], 0.22);
    let sf = Surface::new(&m);
    let mut ov = Vec::new();
    // offering bowls and flowers on the ledge
    let zt = lc[2] + 0.8;
    for V3([u, r, hb]) in [v(-2.9, 1.45, cfg.pick(1.2, 1.4)), v(0.0, 1.7, cfg.pick(1.4, 1.6)), v(2.9, 1.4, cfg.pick(1.1, 1.35))] {
        let V3([x, y, _]) = lc + ry * v(u, -0.2, 0.0);
        ov.push(offering_bowl(cfg, x, y, zt - 0.1, r, hb, &mut rng));
    }
    for u in [-1.45, 1.45] {
        let V3([x, y, _]) = lc + ry * v(u, 0.9, 0.0);
        ov.push(bloom(cfg, v(x, y, zt + 0.2), v(0.0, -0.3, 1.0), 1.3));
    }
    // moss on the crown and the band top, creeping up from the soil on the buried side; creepers up the left flap,
    // over the cap and up the right cheek
    ov.push(moss(
        cfg,
        &sf,
        &[[-2.4, 7.0], [3.6, 5.0], [-4.8, 2.6], [0.8, 9.6], [-6.6, 6.8]],
        &mut rng,
        None,
        [0.7, 1.05],
        6,
        1.3,
    ));
    ov.push(moss(cfg, &sf, &[[7.0, PH + 2.4], [5.0, PH + 4.6], [8.4, PH + 6.0]], &mut rng, Some(90.0), [0.7, 1.0], 5, 1.3));
    ov.extend([
        vine(
            cfg,
            &sf,
            &[[1.4, PH + 1.2], [-0.6, PH + 5.0], [0.8, PH + 9.0], [-0.4, PH + 13.0], [1.6, PH + 16.0], [4.6, PH + 18.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sf, &[[-7.6, 2.0], [-5.0, 4.6], [-3.6, 8.0], [-1.0, 9.8]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sf, &[[2.0, PH + 1.6], [4.2, PH + 6.0], [3.4, PH + 10.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(
            cfg,
            &sf,
            &[[-2.0, PH + 1.4], [1.0, PH + 6.0], [-1.4, PH + 10.0], [0.6, PH + 14.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
    ]);
    // leaf litter; pebbles at the soil line and two ground plants (FDM: too fine at this size)
    ov.push(litter(
        cfg,
        &sf,
        &[[-11.5, 11.5, -11.5, -9.0], [-11.5, -8.0, -9.0, 11.5], [8.0, 11.5, -9.0, 11.5]],
        cfg.choose(12, 8),
        &mut rng,
        [2.6, 3.8],
    ));
    if !cfg.fdm {
        for [x, y] in [[-6.8, -7.6], [7.0, -6.4], [-8.6, 2.4], [9.4, -2.0]] {
            if let Some((p, n)) = sf.down(&[[x, y]], 200.0)[0] {
                let p = p - n * 0.3;
                ov.push(ball(cfg, p[0], p[1], p[2], rng.uniform(0.75, 1.0), [1.2, 1.0, 0.8], 12));
            }
        }
        ov.extend([
            tuft(cfg, -8.6, -8.4, PH + 0.2, 3.2, &mut rng, 5, 54.0),
            tuft(cfg, 8.8, 8.6, PH + 0.2, 3.0, &mut rng, 5, 54.0),
        ]);
    }
    filled(vec![("head", &union(&[vec![m], ov].concat()) ^ &bx(-h, h, -h, h, 0.0, 200.0))])
}

/// SDF ops: a crack along surface hits H [(point, normal), ...]: a groove whose width wanders, with a narrower
/// deeper cut along its floor.
fn crack_ops(cfg: &Cfg, h: &[(V3, V3)], rng: &mut Rng, k: f64) -> Vec<Op> {
    let r = cfg.pick(0.34, 0.5);
    let mut ops = Vec::new();
    for ((a, na), (b, nb)) in h[..h.len() - 1].iter().copied().zip(h[1..].iter().copied()) {
        let (ra, rb) = (r * rng.uniform(0.8, 1.15), r * rng.uniform(0.8, 1.15));
        ops.push(sub(Cone(a - na * 0.12, b - nb * 0.12, ra, rb), k));
        ops.push(sub(Cone(a - na * 0.55, b - nb * 0.55, 0.22, 0.22), 0.0));
    }
    ops
}

/// Open offering bowl on a foot ring: a thick rim round a shallow hollow holding two fruits.
fn offering_bowl(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, rng: &mut Rng) -> Manifold {
    let w = cfg.pick(0.75, 1.35);
    let m = lathe(
        cfg,
        &[
            [0.0, -0.3],
            [r * 0.7, -0.3],
            [r * 0.72, 0.15],
            [r, h * 0.45],
            [r, h],
            [r - w, h],
            [r - w - 0.15, h * 0.72],
            [0.0, h * 0.62],
        ],
        x,
        y,
        z,
        24,
    );
    let q = (r * 0.3).max(cfg.pick(0.5, 0.65));
    let a = rng.uniform(0.0, 360.0);
    let m = union(
        &[
            vec![m.clone()],
            (0..2)
                .map(|i| {
                    ball(
                        cfg,
                        x + 0.32 * r * (a + (180 * i) as f64).to_radians().cos(),
                        y + 0.32 * r * (a + (180 * i) as f64).to_radians().sin(),
                        z + h * 0.62 + q * 0.45,
                        q,
                        [1.0, 1.0, 1.0],
                        12,
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    m
}

/// SDF disc: center c, axis a, radius r, half-length h along a, edges rounded by rr.
fn disc(c: V3, a: V3, r: f64, h: f64, rr: f64) -> impl Prim + 'static {
    let a = a.unit();
    let at = move |p: V3| {
        let d = p - c;
        let t = d.dot(a);
        let rad = (d.dot(d) - t * t).max(0.0).sqrt();
        let (qx, qy) = (rad - (r - rr), t.abs() - (h - rr));
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rr
    };
    Func(at, c - V3::splat(r + h), c + V3::splat(r + h))
}

/// Half-space of the head frame l: a point on its face and the outward normal, both in world coordinates.
fn half(l: &Local, q: V3, n: V3) -> (V3, V3) {
    (l.p(q), l.r * n.unit())
}

/// The part of a inside every half-space of `b`.
fn within(a: impl Prim + 'static, b: Vec<(V3, V3)>) -> impl Prim + 'static {
    let (lo, hi) = a.bbox();
    Func(move |p: V3| b.iter().fold(a.at(p), |d, &(q, n)| d.max((p - q).dot(n))), lo, hi)
}

/// SDF ops of a colossal carved head (original design) in the head frame l: neck base at the origin, face to
/// local -Y, about 19 mm wide over the ear spools and 24 mm from the neck to the plume tips. Broad face with full
/// cheeks, heavy-lidded almond eyes with drilled pupils, a broad nose, full lips with downturned corners; a close
/// cap over a studded brow band, a sun-flower medallion on the forehead, side flaps with ear spools and a fan of
/// five plumes, the left one broken off. Weathered all over; a chip broken out of the left flap's front edge.
fn colossal_face(cfg: &Cfg, l: &Local, seed: i64) -> Vec<Op> {
    let (n1, n2) = (Noise3::new(2.2, seed as u64), Noise3::new(0.9, (seed + 1) as u64));
    // weathering of the stone surface
    let wf = move |p: V3| 0.1 * n1.at(p) + 0.05 * n2.at(p);
    let worn = |prim: Box<dyn Prim>, k: f64| add(Displace(prim, wf.clone(), 0.25), k);
    let mut ops = Vec::new();
    // head mass: block of the lower face and jaw, rounder cranium, full cheeks, chin
    ops.push(worn(Box::new(l.cuboid(v(0.0, 0.4, 7.0), v(7.2, 6.4, 9.0), 3.4, M3::ID)), 0.6));
    ops.push(worn(Box::new(l.ball(v(0.0, 0.8, 11.0), v(7.4, 7.0, 7.6))), 1.5));
    for s in [-1.0, 1.0] {
        ops.push(worn(Box::new(l.ball(v(s * 3.9, -5.2, 6.6), v(2.6, 2.0, 2.5))), 1.4));
    }
    ops.push(worn(Box::new(l.ball(v(0.0, -6.2, 2.2), v(2.7, 1.6, 1.7))), 1.0));
    // brow band (a shell 0.9 proud, z 11.8 to 14.2) and close cap above it
    let (up, down) = (v(0.0, 0.0, 1.0), v(0.0, 0.0, -1.0));
    let band = l.ball(v(0.0, 0.8, 11.0), v(8.3, 7.9, 8.0));
    ops.push(add(within(band, vec![half(l, v(0.0, 0.0, 14.2), up), half(l, v(0.0, 0.0, 11.8), down)]), 0.0));
    let cap = l.ball(v(0.0, 0.8, 11.4), v(7.9, 7.5, 8.2));
    ops.push(worn(Box::new(within(cap, vec![half(l, v(0.0, 0.0, 14.0), down)])), 0.0));
    // studs along the band, either side of the medallion
    for s in [-1.0, 1.0] {
        for ph in [24.0_f64, 41.0, 58.0, 75.0, 92.0, 109.0] {
            let a = ph.to_radians();
            let q = v(s * 8.05 * a.sin(), 0.8 - 7.66 * a.cos(), 13.0);
            ops.push(add(l.cuboid(q, v(0.8, 0.5, 0.78), 0.3, rot(0.0, 0.0, s * ph)), 0.1));
        }
    }
    // medallion: raised rim, sunk field with four petals round a boss
    let front = l.r * v(0.0, -1.0, 0.0);
    ops.push(add(disc(l.p(v(0.0, -7.25, 13.5)), front, 2.4, 0.7, 0.3), 0.15));
    ops.push(sub(disc(l.p(v(0.0, -7.95, 13.5)), front, 2.4 - cfg.pick(0.75, 1.0), 0.38, 0.15), 0.0));
    ops.push(add(l.sphere(v(0.0, -7.55, 13.5), 0.75), 0.1));
    for t in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        ops.push(add(l.sphere(v(1.12 * t.cos(), -7.5, 13.5 + 1.12 * t.sin()), cfg.pick(0.42, 0.5)), 0.05));
    }
    // side flaps with ear spools; the right flap's lower front corner broken off
    for s in [-1.0, 1.0] {
        let side = l.r * v(s, 0.0, 0.0);
        ops.push(worn(Box::new(l.cuboid(v(s * 7.5, -1.2, 7.9), v(1.0, 3.4, 4.5), 0.7, M3::ID)), 0.4));
        ops.push(add(disc(l.p(v(s * 8.9, -1.0, 7.4)), side, 1.9, 0.6, 0.3), 0.2));
        ops.push(sub(disc(l.p(v(s * 9.5, -1.0, 7.4)), side, 0.8, 0.5, 0.15), 0.0));
    }
    let chip = l.cuboid(v(-9.0, -4.9, 8.8), v(1.5, 1.4, 1.3), 0.2, rot(20.0, 25.0, -30.0));
    ops.push(sub(Displace(chip, wf.clone(), 0.25), 0.0));
    // fan of five feather plumes on the crown, leaning back, each with a midrib; the outer left one snapped off
    for (k, (ps, h)) in [(-40.0, 4.0), (-20.0, 5.0), (0.0, 5.6), (20.0, 5.0), (40.0, 4.0)].into_iter().enumerate() {
        let rk = rot(-14.0, ps, 0.0);
        let at = |y: f64, z: f64| v(0.04 * ps, -0.2, 17.6) + rk * v(0.0, y, z);
        let plume = l.ell(at(0.0, h * 0.5 + 0.6), v(1.5, cfg.pick(0.75, 0.95), h * 0.5 + 0.9), rk);
        if k == 0 {
            let broken = half(l, at(0.0, 2.2), rk * v(0.35, 0.2, 1.0));
            ops.push(worn(Box::new(within(plume, vec![broken])), 0.3));
        } else {
            ops.push(worn(Box::new(plume), 0.3));
            ops.push(sub(l.cone(at(-0.95, 2.4), at(-0.9, h + 0.6), 0.3, 0.3), 0.0));
        }
    }
    // ribs over the cap, from the band to the crown
    for ps in [-157.5, -112.5, -67.5, -30.0, 30.0, 67.5, 112.5, 157.5] {
        let nrm = rot(0.0, 0.0, ps) * v(1.0, 0.0, 0.0);
        let mid = v(0.0, 0.8, 0.0);
        let cut = vec![half(l, v(0.0, 0.0, 14.0), down), half(l, mid + nrm * 0.45, nrm), half(l, mid - nrm * 0.45, -nrm)];
        ops.push(add(within(l.ball(v(0.0, 0.8, 11.4), v(8.25, 7.85, 8.5)), cut), 0.15));
    }
    // face: brows, almond eyes under heavy lids with drilled pupils, broad nose, full lips, mouth slit
    for s in [-1.0, 1.0] {
        ops.push(add(l.cone(v(s * 1.0, -6.9, 11.0), v(s * 5.4, -6.3, 10.6), 0.85, 0.85), 0.7));
        ops.push(sub(l.ball(v(s * 2.9, -7.0, 9.4), v(2.0, 1.3, 1.1)), 0.4));
        ops.push(add(l.ball(v(s * 2.9, -6.0, 9.3), v(1.75, 1.0, 0.9)), 0.15));
        ops.push(add(l.ball(v(s * 2.9, -6.4, 9.85), v(1.95, 1.05, 0.7)), 0.25));
        ops.push(sub(l.sphere(v(s * 2.9, -7.25, 9.12), 0.42), 0.08));
    }
    ops.push(add(l.cone(v(0.0, -6.8, 10.6), v(0.0, -8.6, 7.4), 0.85, 1.25), 0.8));
    ops.push(add(l.sphere(v(0.0, -8.7, 7.0), 1.2), 0.5));
    for s in [-1.0, 1.0] {
        ops.push(add(l.ball(v(s * 1.45, -7.6, 6.6), v(1.05, 1.0, 0.85)), 0.5));
    }
    // nostrils (not in FDM)
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            ops.push(sub(l.sphere(v(s * 0.8, -8.7, 6.2), 0.48), 0.1));
        }
    }
    ops.push(add(l.ball(v(0.0, -7.0, 4.85), v(3.3, 1.2, 0.8)), 0.5));
    ops.push(add(l.ball(v(0.0, -6.8, 3.6), v(2.9, 1.25, 0.8)), 0.5));
    for s in [-1.0, 1.0] {
        ops.push(sub(l.cuboid(v(s * 1.75, -8.2, 4.12), v(1.9, 1.2, 0.28), 0.2, rot(0.0, s * 7.0, 0.0)), 0.1));
    }
    ops
}
