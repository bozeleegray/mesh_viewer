//! The chromatic and metallic dragons, from `detailed/young_dragon.py` and `wyrmling.py`: a dragon rearing up behind a boulder
//! with its forefeet on it, neck raised in an S-curve, jaws open, wings half spread. `young` is the 50 mm figure, `wyrmling`
//! the same dragon with thicker features at half the size. Its parts serve other figures: the wyvern, Níðhöggr, the caramel dragon.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::bones::bezier_tube;
use crate::kits::common::{arange, arclen, gradient, tube_chunks};
use crate::kits::dragon::{eyes, scale_pass, Trunk};
use crate::kits::dragon_heads::{head, Color};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{add, ops_bounds, Cone, Displace, Ellipsoid, Field, Op, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::sync::Arc;

/// The boulder: center over the base top, radii.
pub const ROCK: (V3, V3) = (v(0.6, -11.6, 3.6), v(8.6, 6.4, 6.6));

/// The line from the back of the head to the tail tip, its radii, arc lengths, tangents and the directions of the back.
pub struct Spine {
    pub p: Vec<V3>,
    pub r: Vec<f64>,
    pub s: Vec<f64>,
    pub t: Vec<V3>,
    pub back: Vec<V3>,
}

impl Spine {
    /// The spine along the points p. radii: at the arc lengths `knots`, never less than `least`; hint(p, s): roughly where
    /// the back faces at the point p, s along the line.
    pub fn along(p: Vec<V3>, knots: &[f64], radii: &[f64], more: f64, least: f64, hint: impl Fn(V3, f64) -> V3) -> Spine {
        let s = arclen(&p);
        let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
        let r = s.iter().map(|&s| (interp(s, knots, radii) + more).max(least)).collect();
        let back = p.iter().zip(&t).zip(&s).map(|((&p, &t), &s)| hint(p, s).perp(t)).collect();
        Spine { p, r, s, t, back }
    }
    pub fn trunk(&self) -> Trunk<'_> {
        Trunk { p: &self.p, r: &self.r, s: &self.s, t: &self.t, back: &self.back }
    }
    /// The trunk, neck and tail in short tubes.
    pub fn tubes(&self, k: f64) -> Vec<Op> {
        tube_chunks(&self.p, &self.r, 20, true).into_iter().map(|t| add(t, k)).collect()
    }
}

pub fn spine(cfg: &Cfg, h: f64) -> Spine {
    let line = [
        (0.0, -5.0, 31.2), (0.0, -3.3, 29.0), (0.0, -2.3, 26.2), (0.0, -2.5, 23.4), (0.0, -1.7, 20.2), (0.0, 0.7, 16.2), (0.0, 3.4, 12.0),
        (0.0, 6.6, 8.6), (0.0, 10.2, 5.2), (2.0, 14.0, 2.7), (6.8, 16.6, 1.6), (12.2, 14.8, 1.4), (15.6, 10.4, 1.6), (16.4, 5.6, 2.0),
    ];
    let p = spline(&line.map(|(x, y, z)| v(x, y, h + z)), 8);
    // knots: neck root, chest, belly, hips, tail root, tip
    let end = arclen(&p)[p.len() - 1];
    let knots = [0.0, 4.0, 8.0, 11.5, 16.0, 21.0, 25.0, 30.0, 40.0, end];
    let radii = [1.75, 2.05, 2.5, 3.6, 3.9, 3.5, 2.75, 2.05, 1.25, 0.5];
    Spine::along(p, &knots, &radii, cfg.pick(0.0, 0.12), cfg.r_haft(0.5), |p, _| {
        let w = ((p[1] - 6.0) / 6.0).clamp(0.0, 1.0); // neck and torso: up and back; tail on the ground: up
        v(0.0, 0.75, 0.66).unit() * (1.0 - w) + UP * w
    })
}

/// Hooked claw from a along d, curling toward down.
pub fn claw(cfg: &Cfg, a: V3, d: V3, down: V3, l: f64, r0: f64) -> Vec<Op> {
    bezier_tube(a, a + d * l * 0.6 + down * l * 0.05, a + d * l * 0.85 + down * l * 0.6, cfg.r_feature(r0), cfg.tip(0.1), 7, 0.05)
}

/// Digitigrade hind leg standing on the base.
pub fn hind_leg(cfg: &Cfg, sx: f64, h: f64, ops: &mut Vec<Op>, det: &mut Vec<Op>) {
    let z = |x: f64, y: f64, z: f64| v(sx * x, y, h + z);
    let ball = z(5.6, 1.6, 1.0);
    let joints = [z(3.1, 4.0, 11.0), z(5.4, -0.4, 7.4), z(5.4, 4.6, 3.4), ball];
    ops.push(add(Ellipsoid(z(4.0, 2.3, 9.3), v(2.3, 3.6, 2.7), rot(-40.0, 0.0, sx * -6.0)), 1.2)); // thigh
    ops.push(add(limb_swell(&joints, &[2.0, 1.3, 0.92, 0.85], 8, &[(0.34, 0.08), (0.67, 0.06)]), 0.6));
    ops.push(add(Ellipsoid(z(5.4, 2.0, 5.8), v(1.15, 1.7, 1.3), rot(-30.0, 0.0, 0.0)), 0.6)); // calf
    ops.push(add(Ellipsoid(z(5.6, 0.9, 0.85), v(1.25, 1.6, 0.75), M3::ID), 0.45)); // foot

    // three forward toes, splayed
    for a in [-28.0f64, 0.0, 28.0].map(f64::to_radians) {
        let d = v(sx * a.sin(), -a.cos(), 0.0);
        let t0 = ball + v(0.0, 0.0, -0.2) + d * 0.6;
        let t1 = t0 + d * 2.0 + v(0.0, 0.0, 0.15);
        let t2 = t1 + d * 1.2;
        let t2 = v(t2[0], t2[1], h + 0.15 + 0.45);
        ops.push(add(limb_swell(&[t0, t1, t2], &[0.62, 0.52, 0.45], 6, &[(0.5, 0.05)]), 0.3));
        det.extend(claw(cfg, t2 + d * 0.2, d, -UP, 1.5, 0.42));
    }
    // dew toe at the back of the foot
    let a = ball + v(0.0, 0.9, 0.3);
    let b = a + v(sx * -0.3, 1.1, -0.6);
    ops.push(add(Tube::new(&[a, b], &[0.5, 0.42], true), 0.25));
    det.extend(claw(cfg, b, v(sx * -0.2, 1.0, -0.2).unit(), -UP, 1.0, 0.36));
}

/// Height of the boulder's top at (x, y).
pub fn rock_z(x: f64, y: f64, h: f64) -> f64 {
    let (c, r) = ROCK;
    h + c[2] + r[2] * (1.0 - ((x - c[0]) / r[0]).powi(2) - ((y - c[1]) / r[1]).powi(2)).max(0.0).sqrt()
}

/// Forelimb reaching down to clutch the top of the boulder.
pub fn fore_leg(cfg: &Cfg, sx: f64, h: f64, ops: &mut Vec<Op>, det: &mut Vec<Op>) {
    let z = |x: f64, y: f64, z: f64| v(sx * x, y, h + z);
    let rock = |x: f64, y: f64| rock_z(x, y, h);
    ops.push(add(Ellipsoid(z(3.4, -1.9, 20.0), v(1.8, 2.2, 2.4), M3::ID), 1.2)); // shoulder
    ops.push(add(Ellipsoid(z(4.6, -3.0, 17.8), v(1.25, 1.35, 1.9), rot(0.0, sx * 25.0, 0.0)), 0.6)); // biceps
    ops.push(add(Ellipsoid(z(5.0, -4.9, 14.8), v(0.95, 1.4, 0.95), rot(50.0, 0.0, 0.0)), 0.5)); // forearm
    let x0 = sx * 4.3;
    let palm = v(x0, -9.0, rock(x0, -9.0) + 0.75);
    let joints = [z(3.3, -2.6, 20.0), z(5.5, -2.9, 15.8), z(4.3, -7.4, 12.9), palm];
    ops.push(add(limb_swell(&joints, &[1.5, 1.05, 0.8, 0.85], 8, &[(0.34, 0.06)]), 0.5));
    ops.push(add(Ellipsoid(palm, v(1.15, 1.3, 0.6), rot(-15.0, 0.0, 0.0)), 0.4));
    // three fingers curled over the front of the boulder
    for dx in [-0.85f64, 0.0, 0.85] {
        let x = x0 + dx * (1.0 + 0.25 * dx.abs());
        let pts = [-9.9, -11.4, -12.9, -14.3].map(|y| {
            let yy = y - 0.15 * (1.0 - dx.abs());
            v(x + dx * 0.25 * (-9.9 - y) / 4.4, yy, rock(x, yy) + 0.42)
        });
        let r = [0.5, 0.45, 0.42, 0.4].map(|r| r + cfg.pick(0.0, 0.1));
        ops.push(add(limb_swell(&pts, &r, 6, &[(1.0 / 3.0, 0.04), (2.0 / 3.0, 0.035)]), 0.15));
        let d = (pts[3] - pts[2]).unit();
        det.extend(claw(cfg, pts[3] + d * 0.25, d, v(0.0, -0.3, -1.0), 1.5, 0.38));
    }
    // thumb on the inner side, gripping the top
    let a = palm + v(-sx, -0.4, 0.1);
    let x = a[0] - sx * 0.9;
    let b = v(x, -10.8, rock(x, -10.8) + 0.4);
    ops.push(add(Tube::new(&[a, b], &[0.48, 0.4], true), 0.2));
    det.extend(claw(cfg, b, (b - a).unit(), -UP, 1.0, 0.34));
}

/// Where the joints of a wing are, x outward and z over the base top.
pub struct WingPose {
    pub shoulder: V3,
    pub elbow: V3,
    pub wrist: V3,
    /// Ends of the fingers, from the leading edge to the one nearest the body.
    pub tips: [V3; 4],
    /// Roughly where the back face of the skin looks; it billows to that side.
    pub hint: V3,
    /// The two joints of the thumb that carries the claw; None: a short thumb that points forward.
    pub thumb: Option<[V3; 2]>,
    /// Where the skin is fixed to the body behind the shoulder: at the flank and at the thigh.
    pub flank: [V3; 2],
}

/// Half spread, raised above the shoulders.
pub const RAISED: WingPose = WingPose {
    shoulder: v(2.3, 1.0, 21.4),
    elbow: v(7.2, 4.6, 24.4),
    wrist: v(11.6, 2.6, 30.2),
    tips: [v(14.4, 0.2, 40.2), v(19.4, 3.2, 35.6), v(20.6, 7.6, 27.8), v(17.0, 11.6, 19.6)],
    hint: v(0.0, 1.0, -0.25),
    thumb: None,
    flank: [v(2.6, 3.2, 17.0), v(3.0, 5.6, 12.6)],
};

/// One wing (sx = 1 left, -1 right), raised: the bones, then the skin.
pub fn wing(cfg: &Cfg, sx: f64, h: f64) -> Vec<Op> {
    wing_posed(cfg, sx, h, &RAISED)
}

pub fn wing_posed(cfg: &Cfg, sx: f64, h: f64, pose: &WingPose) -> Vec<Op> {
    let z = |x: f64, y: f64, z: f64| v(sx * x, y, h + z);
    let put = |q: V3| z(q[0], q[1], q[2]);
    let (sh, el, wr) = (put(pose.shoulder), put(pose.elbow), put(pose.wrist));
    let tips = pose.tips.map(put);
    let bend = [v(0.0, -0.6, 0.6), v(0.0, -0.4, 0.5), v(0.0, -0.2, 0.2), v(0.0, 0.0, -0.2)];
    let digit = |i: usize| {
        let (mid, tip) = ((wr + tips[i]) / 2.0 + bend[i], tips[i]);
        move |u: f64| wr * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + tip * (u * u)
    };
    let t_mem = cfg.pick(0.85, 1.1);
    let hint = v(sx * pose.hint[0], pose.hint[1], pose.hint[2]);
    let mut ops = vec![
        add(limb_swell(&[sh, el, wr], &[1.15, 0.86, cfg.r_haft(0.7)], 8, &[(0.5, 0.06), (0.97, 0.12)]), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.35, V3::splat(1.2), M3::ID), 0.6), // wing muscle
    ];
    // wing thumb: a short hooked claw on the wrist, pointing forward, or a longer one that grips what lies under it
    if let Some(joints) = pose.thumb {
        let [a, b] = joints.map(put);
        ops.push(add(Tube::new(&[wr, a, b], &[cfg.r_haft(0.62), 0.55, 0.48], true), 0.2));
        ops.extend(claw(cfg, b, (b - a).unit(), -UP, 1.5, 0.42));
    } else {
        let th = wr + v(sx * 0.2, -1.2, 0.6);
        ops.push(add(Tube::new(&[wr, th], &[0.5, 0.4], true), 0.15));
        ops.extend(claw(cfg, th, (th - wr).unit(), -UP, 1.1, 0.36));
    }
    for dg in [0, 1, 2, 3].map(digit) {
        // one seamless finger bone, swelling slightly at the knuckles
        let us: Vec<f64> = linspace(0.0, 1.0, 23).collect();
        let pts: Vec<V3> = us.iter().map(|&u| dg(u)).collect();
        let knuckles = |u: f64| [0.3, 0.62].iter().map(|k| 0.07 * (-((u - k) / 0.05).powi(2)).exp()).sum::<f64>();
        let rs: Vec<f64> = us.iter().map(|&u| cfg.pick(0.0, 0.08) + cfg.r_feature(0.6 - (0.6 - 0.32) * u + knuckles(u))).collect();
        ops.push(add(Tube::new(&pts, &rs, true), 0.06));
        ops.extend(claw(cfg, dg(1.0), (dg(1.0) - dg(0.95)).unit(), v(0.0, 1.0, -0.3), 0.8, 0.32)); // finger-tip talon
    }
    // skin: shoulder to wrist, three panels between the fingers, and from the last finger to the flank and thigh
    ops.extend(membrane(
        polyline(&[sh, wr]), polyline(&[sh, el, wr]),
        Panel { t: t_mem, nu: 12, nv: 5, scallop: 0.0, sag: 0.3, hint, closed: true, ..Default::default() },
    ));
    for (i, scallop, sag) in [(0, 0.14, 0.6), (1, 0.15, 0.7), (2, 0.15, 0.7)] {
        ops.extend(membrane(
            digit(i), digit(i + 1),
            Panel { t: t_mem, nu: 18, nv: 9, scallop, sag, hint, ..Default::default() },
        ));
    }
    let flank = polyline(&[sh, put(pose.flank[0]), put(pose.flank[1])]);
    ops.extend(membrane(
        polyline(&[sh, el, wr, tips[3]]), flank,
        Panel { t: t_mem, nu: 22, nv: 10, scallop: 0.12, sag: 0.8, hint, ..Default::default() },
    ));
    // fold creases: soft ridges radiating from the wrist, midway between the fingers (on the back face)
    let n = (tips[1] - wr).cross(tips[2] - wr);
    let n = if n.dot(hint) > 0.0 { n.unit() } else { -n.unit() };
    for i in 0..3 {
        let (a, b) = (digit(i), digit(i + 1));
        let crease: Vec<V3> = linspace(0.12, 0.7, 13).map(|u| (a(u) + b(u)) * 0.5 + n * (t_mem * 0.5 + 0.05)).collect();
        let rs: Vec<f64> = linspace(0.0, 1.0, 13).map(|u| cfg.r_feature(0.33 - 0.06 * u)).collect();
        ops.push(add(Tube::new(&crease, &rs, true), 0.25));
    }
    ops
}

/// Row of swept-back spines from the back of the head to the tail tip.
pub fn dorsal_spines(cfg: &Cfg, b: &Spine, t_fin: f64) -> Vec<Op> {
    let end = b.s[b.s.len() - 1];
    arange(1.0, end - 1.0, 1.15)
        .map(|at| {
            let i = b.s.partition_point(|&s| s < at);
            // low on the neck, tallest over the shoulders and hips, tapering along the tail
            let l = interp(at, &[0.0, 6.0, 12.0, 20.0, 28.0, 45.0, end], &[1.0, 1.5, 2.3, 2.1, 1.8, 1.0, 0.65]);
            let base = b.p[i] + b.back[i] * (b.r[i] - 0.35);
            let tip = base + b.back[i] * l + b.t[i] * l * 0.8;
            add(FlatCone::new(base, tip, 0.3 * l + 0.2, cfg.r_feature(0.1), t_fin, b.t[i]).rounded(0.3 * t_fin), 0.2)
        })
        .collect()
}

/// The blade at the tip of the tail, p, which runs along t.
pub fn tail_spade(cfg: &Cfg, p: V3, t: V3, t_fin: f64) -> Vec<Op> {
    let side = t.cross(UP).unit();
    let (a, c) = (p - t * 0.4, p + t * 1.7);
    let tip = c + t * 2.3;
    let blade = |a: V3, b: V3, ra: f64, rb: f64| FlatCone::new(a, b, ra, rb, t_fin + 0.2, side).rounded(0.35);
    let mut ops = vec![add(blade(a, c, 0.45, 1.65), 0.25), add(blade(c, tip, 1.65, cfg.r_feature(0.2)), 0.1)];
    // barbs at the back corners
    for sg in [-1.0, 1.0] {
        let b = c + side * sg * 1.2;
        ops.push(add(blade(b, b - t * 1.1 + side * sg * 0.5, 0.45, cfg.r_feature(0.15)), 0.1));
    }
    ops.push(add(Cone(a, tip - t * 0.4, cfg.r_haft(0.5), 0.35), 0.15)); // midrib
    ops
}

/// Weathered boulder in front of the dragon, with a few stones round its foot.
pub fn rocks(h: f64, seed: u64) -> Vec<Op> {
    let n = Arc::new([Noise3::new(2.0, seed), Noise3::new(0.6, seed + 1)]);
    let relief = move |p: V3| {
        let strata = 0.1 * (p[2] * 2.6 + 2.0 * n[0].at(v(p[0] * 0.6, p[1] * 0.6, p[2] * 0.3))).sin();
        0.38 * n[0].at(p) + 0.11 * n[1].at(p) + strata
    };
    let stone = |c: V3, rad: V3, turn: f64| Displace(Ellipsoid(c, rad, rot(0.0, 0.0, turn)), relief.clone(), 0.6);
    let mut ops = vec![add(stone(ROCK.0 + UP * h, ROCK.1, 8.0), 0.0)];
    for (x, y, rad, turn) in [
        (-7.6, -16.2, v(2.0, 1.5, 1.3), 30.0),
        (8.4, -15.4, v(1.6, 1.3, 1.1), 60.0),
        (-9.2, -8.6, v(1.3, 1.1, 0.9), 10.0),
        (9.6, -8.8, v(1.1, 0.9, 0.8), 0.0),
    ] {
        ops.push(add(stone(v(x, y, h + 0.2), rad, turn), 0.5));
    }
    ops
}

/// The dragon and its boulder without a base, and the height of its crown over the base top. coarser: voxel edge as a
/// multiple of the young dragon's; grow: every surface is moved outward by this much.
fn dragon(cfg: &Cfg, color: Color, seed: u64, coarser: f64, grow: f64) -> Result<(Manifold, f64)> {
    let (_, h, _) = base_dims(50.0);
    let t_fin = cfg.pick(0.7, 1.1);
    let b = spine(cfg, h);
    let mut ops: Vec<Op> = b.tubes(0.1); // trunk, neck and tail
    for (y, z, rad, pitch, k) in [
        (-2.0, 19.6, v(4.3, 3.6, 4.4), 22.0, 1.5), // chest
        (0.6, 15.6, v(3.8, 3.5, 4.0), 32.0, 1.5),  // belly
        (3.7, 11.6, v(3.5, 3.3, 3.2), 40.0, 1.2),  // hips
        (-3.6, 24.0, v(2.2, 2.2, 2.8), -5.0, 1.2), // throat
    ] {
        ops.push(add(Ellipsoid(v(0.0, y, h + z), rad, rot(pitch, 0.0, 0.0)), k));
    }
    let (hc, hr) = (v(0.0, -7.1, h + 33.6), rot(10.0, 0.0, 0.0));
    let skull = head(cfg, color, hc, hr, 28.0);
    let (marks, mut det) = (skull.marks, skull.det);
    ops.extend(skull.body);
    ops.push(add(limb(&[b.p[0], hc + hr * v(0.0, 1.4, -0.4)], &[b.r[0], 1.75], 4), 0.7));
    for sx in [-1.0, 1.0] {
        hind_leg(cfg, sx, h, &mut ops, &mut det);
        fore_leg(cfg, sx, h, &mut ops, &mut det);
    }
    let wings: Vec<Op> = [-1.0, 1.0].into_iter().flat_map(|sx| wing(cfg, sx, h)).collect();
    let rock = rocks(h, seed);
    let (lo, hi) = [&ops, &det, &wings, &rock].map(|o| ops_bounds(o)).into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let (lo, hi) = (lo - V3::splat(1.0), hi + V3::splat(1.0));
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(h - 1.0)), hi, cfg.vox(cfg.pick(0.13, 0.136)) * coarser);
    f.apply_ops(&ops);
    scale_pass(&mut f, &b.trunk(), &[(marks.mouth.0, marks.mouth.1, 0.9)], 0.6, seed);
    f.apply_ops(&rock);
    f.apply_each(&det);
    f.apply_each(&dorsal_spines(cfg, &b, t_fin));
    f.apply_each(&tail_spade(cfg, b.p[b.p.len() - 1], b.t[b.t.len() - 1], t_fin));
    f.apply_each(&wings);
    eyes(&mut f, &marks);
    f.floor(h - 0.6);
    if grow != 0.0 {
        f.map(|_, d| d - grow);
    }
    let top = f.surface_point(marks.top, UP, 4.0).ok_or("no crown")?;
    Ok((f.to_solid()?, top[2] - h))
}

/// A young dragon of this color on a 50 mm base.
pub fn young(cfg: &Cfg, color: Color, seed: u64) -> Result<Built> {
    let (body, top) = dragon(cfg, color, seed, 1.0, 0.0)?;
    figure(on_base(cfg, 50.0, Style::Rocky, seed, &[body])?, &[("head_top", top)])
}

/// A wyrmling of this color on a 25 mm base: the young dragon at half the size, grown by 0.32 mm on every surface, so its
/// skin, teeth and claws stay printable and it comes out chubbier and softer.
pub fn wyrmling(cfg: &Cfg, color: Color, seed: u64) -> Result<Built> {
    const SCALE: f64 = 0.5;
    let (body, top) = dragon(cfg, color, seed, 1.42, 0.32 / SCALE)?;
    let body = body.scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, base_dims(25.0).1 - SCALE * base_dims(50.0).1);
    figure(on_base(cfg, 25.0, Style::Rocky, seed, &[body])?, &[("head_top", top * SCALE)])
}
