//! Wyvern, Large, 50 mm base: a two-legged dragon kin rearing on a rocky ledge, its great wings (its
//! only forelimbs) half spread, one raised, the claw of the other hooked over the boulder, jaws open in a hiss, and its long tail arched high over its back
//! like a scorpion's, the venomous stinger poised forward over its head, a bead of venom at the point.
//! A broken lance is jammed into the boulder in front of it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arclen, largest};
use crate::kits::dragon::{eyes, head_with, horns, scale_pass, Trim};
use crate::kits::limbs::limb;
use crate::kits::true_dragon::{dorsal_spines, hind_leg, rock_z, rocks, wing, wing_posed, Spine, WingPose, RAISED};
use crate::kits::undead::spline;
use crate::sdf::{add, ops_bounds, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};

/// How far the head turns toward its left, to the viewer (degrees).
const HEAD_YAW: f64 = 22.0;
/// A wyvern's head is leaner than a dragon's: narrower, longer in the snout, flatter.
const HEAD: V3 = v(0.8, 1.18, 0.88);
/// Center of the tail's arc over the base top.
const ARC: V3 = v(0.0, 10.5, 19.0);

/// Spine from the back of the head over the hips and up into the arched tail.
fn arched_spine(cfg: &Cfg, h: f64) -> Spine {
    let zs = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let ctrl = [
        zs(0.0, -5.0, 31.2),
        zs(0.0, -3.3, 29.0),
        zs(0.0, -2.3, 26.2),
        zs(0.0, -2.5, 23.4),
        zs(0.0, -1.7, 20.2),
        zs(0.0, 0.7, 16.2),
        zs(0.0, 3.4, 12.0),
        zs(0.0, 6.6, 8.9),
        zs(0.0, 10.6, 7.4),
        zs(0.0, 14.6, 9.2),
        zs(0.0, 17.4, 13.6),
        zs(0.0, 18.2, 19.4),
        zs(0.0, 16.6, 25.4),
        zs(0.0, 13.0, 30.2),
        zs(0.0, 8.4, 33.6),
        zs(0.0, 4.0, 35.2),
    ];
    let p = spline(&ctrl, 8);

    let end = arclen(&p)[p.len() - 1];
    let knots = [0.0, 4.0, 8.0, 11.5, 16.0, 21.0, 25.0, 32.0, 44.0, end];
    let radii = [1.75, 2.05, 2.5, 3.6, 3.9, 3.4, 2.6, 1.9, 1.2, 0.75];
    // up and back on the neck and body; on the tail, away from the arc's center
    Spine::along(p, &knots, &radii, cfg.pick(0.0, 0.12), cfg.r_haft(0.5), |p, _| {
        let w = ((p[1] - 5.0) / 4.0).clamp(0.0, 1.0);
        v(0.0, 0.75, 0.66).unit() * (1.0 - w) + (p - ARC - UP * h).unit() * w
    })
}

/// The right wing as a forelimb: the arm reaches down past the chest, the thumb claw hooks over the boulder beside the
/// lance, and the fingers fold up, out and back from the wrist.
fn planted() -> WingPose {
    // joints of the thumb on the rock, which is given for x to the figure's left
    let on = |x: f64, y: f64| v(x, y, rock_z(-x, y, 0.0) + 0.3);
    WingPose {
        shoulder: v(2.3, 1.0, 21.4),
        elbow: v(6.05, -2.4, 15.6),
        wrist: v(6.0, -7.8, 8.9),
        tips: [v(10.6, -7.4, 19.1), v(13.6, -4.4, 15.5), v(15.4, 0.4, 11.9), v(13.0, 4.8, 8.3)],
        hint: v(-0.81, 0.47, 0.35),
        thumb: Some([on(5.9, -9.2), on(6.0, -10.6)]),
        flank: RAISED.flank,
    }
}

/// Swollen venom bulb, a long hooked barb curving down and forward, a bead of venom at the point.
fn stinger(cfg: &Cfg, b: &Spine) -> Vec<Op> {
    let rf = |r| cfg.r_feature(r);
    let end = b.p.len() - 1;
    let (p, t, d) = (b.p[end], b.t[end], b.back[end]);
    let bulb = p + t * 1.2;
    // the barb curls down (against the dorsal side) as it runs on
    let barb = |u: f64| bulb + (t * (u * 1.4).cos() - d * (u * 1.4).sin()) * (1.0 + 4.2 * u) - d * 0.3 * u;
    let pts: Vec<V3> = linspace(0.0, 1.0, 12).map(barb).collect();
    let rs: Vec<f64> = linspace(0.0, 1.0, 12).map(|u| rf(1.05 - 0.9 * u)).collect();
    vec![
        add(Ellipsoid(bulb, v(1.6, 2.0, 1.5), M3([t.cross(d), t, d])), 0.6),
        add(Tube::new(&pts, &rs, true), 0.25),
        // venom drop
        add(Sphere(pts[11] - d * 0.25, rf(0.34)), 0.08),
    ]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 110;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let b = arched_spine(cfg, h);
    let mut ops = b.tubes(0.1);
    for (y, z, rad, pitch, k) in [
        (-2.0, 19.6, v(4.0, 3.4, 4.2), 22.0, 1.5), // chest
        (0.6, 15.6, v(3.6, 3.4, 3.8), 32.0, 1.5),  // belly
        (3.7, 11.6, v(3.5, 3.3, 3.2), 40.0, 1.2),  // hips
        (-3.6, 24.0, v(2.2, 2.2, 2.8), -5.0, 1.2), // throat
    ] {
        ops.push(add(Ellipsoid(v(0.0, y, h + z), rad, rot(pitch, 0.0, 0.0)), k));
    }
    // a wyvern's head is plainer than a dragon's: no frill and no crest fins, only the horns and the cheek
    // spikes. The growth rings of the horns are shallow grooves: full discs would sever the tips of a turned head (#62)
    let (hc, hr) = (v(0.0, -7.1, h + 33.6), rot(10.0, 0.0, HEAD_YAW));
    let head = head_with(cfg, hc, hr, 34.0, Trim { fins: false, chin: false, rings: false, rays: false, shape: HEAD });
    let (marks, mut det) = (head.marks, head.det);
    ops.extend(head.body);
    if !cfg.fdm {
        for [b0, b1, b2] in horns(hc, hr, HEAD) {
            let at = |t: f64| b0 * (1.0 - t).powi(2) + b1 * (2.0 * (1.0 - t) * t) + b2 * (t * t);
            for t in [0.16, 0.28, 0.4, 0.52] {
                let r = 0.82 + (cfg.tip(0.14) - 0.82) * t;
                det.push(sub(Ring(at(t), (at(t + 0.01) - at(t)).unit(), r + 0.02, 0.1), 0.04));
            }
        }
    }
    ops.push(add(limb(&[b.p[0], hc + hr * v(0.0, 1.4, -0.4)], &[b.r[0], 1.75], 4), 0.7));
    for sx in [-1.0, 1.0] {
        hind_leg(cfg, sx, h, &mut ops, &mut det);
        // wing shoulders
        ops.push(add(Ellipsoid(v(sx * 2.9, -0.6, h + 21.0), v(1.9, 2.4, 2.4), M3::ID), 1.0));
    }
    let wings: Vec<Op> = wing_posed(cfg, -1.0, h, &planted()).into_iter().chain(wing(cfg, 1.0, h)).collect();
    let sting = stinger(cfg, &b);
    let bounds = [&ops, &det, &wings, &sting].map(|o| ops_bounds(o));
    let (lo, hi) = bounds.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let mut f =
        Field::new(v(lo[0] - 1.0, lo[1] - 1.0, (lo[2] - 1.0).max(h - 1.0)), hi + V3::splat(1.0), cfg.vox(fp(0.14, 0.142)));
    f.apply_ops(&ops);
    scale_pass(&mut f, &b.trunk(), &[(marks.mouth.0, marks.mouth.1, 0.9)], 0.6, SEED);
    f.apply_each(&det);
    f.apply_each(&dorsal_spines(cfg, &b, fp(0.7, 1.1)));
    f.apply_each(&sting);
    f.apply_each(&wings);
    eyes(&mut f, &marks);
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let body = largest(f.to_solid()?);
    let top = f.surface_point(marks.top, UP, 4.0).ok_or("no crown")?;

    // the boulder, and across its top a broken lance with a torn pennon: the butt half with its vamplate, and a splintered
    // break where the shaft gave way. They stand apart from the figure, so they get their own field
    let lc = v(1.0, -12.0, rock_z(1.0, -12.0, h) + 0.45);
    let la = v(1.0, -0.25, 0.0).unit();
    let brk = lc + la * 3.4;
    let rl = cfg.r_haft(0.55);
    // vamplate (the hand guard)
    // the butt end
    let mut lance = vec![
        add(Cone(lc - la * 4.2, brk, rl, rl * 0.95), 0.1),
        add(Cone(lc - la * 4.6, lc - la * 3.4, 1.0, 0.62), 0.05),
        add(Cone(lc - la * 6.2, lc - la * 4.6, rl * 1.05, rl), 0.05),
    ];
    let sd = UP.cross(la).unit();
    // splinters at the break
    for (j, (o, ln)) in [(0.0, 1.5), (0.6, 1.0), (-0.6, 1.2), (0.3, 0.7)].into_iter().enumerate() {
        let d1 = (la + sd * o * 0.35 + v(0.0, 0.0, 0.15 * (j % 2) as f64)).unit();
        let q0 = brk + sd * o * rl * 0.6;
        lance.push(add(Cone(q0, q0 + d1 * ln, fp(0.3, 0.45), fp(0.18, 0.4)), 0.04));
    }
    // the torn pennon, draped
    lance.extend([add(
        Cuboid(
            lc - la * 2.4 + v(0.0, 0.0, 0.55) + sd * 0.9,
            v(1.1, 0.9, fp(0.3, 0.55)),
            0.1,
            M3([la, sd, UP]) * rot(12.0, 0.0, 0.0),
        ),
        0.1,
    )]);

    let mut ground = rocks(h, SEED);
    ground.extend(lance);
    let (lo, hi) = ops_bounds(&ground);
    let lo = (lo - V3::splat(0.8)).max(v(-r_top, -r_top, h - 1.0));
    let mut g = Field::new(lo, hi + V3::splat(0.8), cfg.vox(0.12));
    g.apply_ops(&ground);
    g.floor(h - 0.6);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, g.to_solid()?, body]), &[("head_top", top[2] - h)])
}
