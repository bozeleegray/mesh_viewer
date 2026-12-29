//! Lava Pool and Vents (#250), 2x2. The notes are in `dnd-minis/src/village/hell_terrain.py`. Detail pass (#2464): an imp
//! sells cold water to the hands in the lava. It takes a coin from one and pours for the other, just past its fingers; a
//! salamander drinks from the tap of the keg for nothing.
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::goblin::{foot_ops, grip_hand_ops, head, Mood, Trunk};
use crate::kits::infernal::{crust_tile, extrude, flame, horned_skull, lay, rect, steam, LAVA, PH};
use crate::kits::place::Local;
use crate::kits::sculpt::vine;
use crate::kits::underdark::{ball, lathe, polar};
use crate::kits::village::{at, bx, ccw, cone, diff, hull, hull_points, section, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

/// Middle of the column the imp stands on and of the one its water lands on: two places in the lattice of the small
/// basalt cluster, with the height of their tops.
const PERCH: V3 = v(12.6, -4.208, 6.0);
const SPILL: V3 = v(3.6, -9.404, 3.0);
/// Radius of the basalt columns.
const COL_R: f64 = 3.0;
/// The hand that pays, and how much farther than the other one it reaches out of the lava.
const PAYER: [f64; 2] = [17.9, 0.6];
const PAYER_UP: f64 = 2.6;
/// The coin, in the frame of that hand.
const COIN: V3 = v(-2.5, -1.9, 8.1);
/// Bottom and mouth of the jug.
const JUG: [V3; 2] = [v(8.2, -7.9, 15.6), v(5.2, -8.7, 13.8)];
/// Middle of the keg, which lies along Y on the small cluster, and the end of its tap.
const KEG: V3 = v(14.4, -14.0, 8.9);
const TAP: V3 = v(14.4, -17.8, 7.5);
const UP: V3 = v(0.0, 0.0, 1.0);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(250);
    let room = rect(-24.6, 24.6, -24.6, 24.6);
    let (a, b) = ([-10.6, 10.0], [12.6, -14.6]);
    let (f, s) = ([15.0, 14.6], [-15.2, -15.0]);
    let tile = crust_tile(
        cfg,
        2,
        2,
        &mut rng,
        &[[3.4, -3.4, 5.0], [-3.6, -14.0, 4.4], [17.4, 0.6, 3.4]],
        &[[15.0, 15.0, 11.0, 1.0], [-15.0, -15.0, 11.0, 1.0]],
        &[
            [-1.4, -8.6, 3.0, 25.0, 34.0],
            [8.6, 3.6, 3.0, 150.0, 30.0],
            [-20.4, -5.2, 2.9, 200.0, 28.0],
            [4.6, 16.2, 2.9, -70.0, 36.0],
            [2.4, -20.2, 2.8, 80.0, 26.0],
        ],
        6.0,
        0.8,
    );
    let keep = &(&(&(&room - &CrossSection::circle(8.4, 48 as i32).translate(f[0], f[1]))
        - &CrossSection::circle(8.4, 48 as i32).translate(s[0], s[1]))
        - &CrossSection::circle(4.4, 48 as i32).translate(3.8, -3.6))
        - &CrossSection::circle(3.6, 48 as i32).translate(-3.6, -14.6);
    let mut parts = vec![
        tile,
        column_stand(cfg, a[0], a[1], 12.0, &mut rng, 12.6, 3.0, &keep),
        // the column under the water is broken off lower, so that it does not hide the hand behind it
        &column_stand(cfg, b[0], b[1], 6.0, &mut rng, 5.4, COL_R, &keep) - &extrude(&hexagon(SPILL), SPILL[2] - 0.1, 9.0),
    ];
    let (v_, zt) = vent(cfg, f[0], f[1], &mut rng, 6.5, 6.6, 2.7);
    parts.extend([
        v_,
        flame(cfg, f[0], f[1], zt - 0.3, 19.0, 2.9, &mut rng, 6),
        flame(cfg, f[0], f[1], zt - 0.3, 11.0, 3.3, &mut rng, 7),
    ]);
    let (v_, zt) = vent(cfg, s[0], s[1], &mut rng, 4.6, 6.4, 2.5);
    parts.extend([v_, steam(cfg, s[0], s[1], zt + 0.2, 20.0, &mut rng)]);
    parts.extend([reaching_hand(cfg, 3.8, -3.6, LAVA, 15.0), horned_skull(cfg, -3.6, -14.6, LAVA - 0.8, 1.9, -20.0, true)]);
    parts.extend([column(cfg, PERCH), column(cfg, SPILL), paying_hand(cfg), wings(cfg)]);
    for ops in [imp(cfg), water(cfg), keg(cfg), salamander(cfg)] {
        parts.push(solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6)));
    }
    Ok(Built { pieces: vec![("tile", &union(&parts) ^ &bx(-G, G, -G, G, 0.0, 99.0))], info: Vec::new() })
}

/// Basalt columns whose tops are level over a circle of radius r_top at z, with lower broken ones round them.
/// room: CrossSection the columns keep inside.
fn column_stand(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, r_top: f64, r: f64, room: &CrossSection) -> Manifold {
    let p = r * 3.0_f64.sqrt();
    let gap = cfg.pick(0.4, 0.6);
    let hexa =
        (0..6).map(|k| [r * (60.0 * k as f64).to_radians().cos(), r * (60.0 * k as f64).to_radians().sin()]).collect::<Vec<_>>();
    let (mut full, mut m) = (Vec::new(), Vec::new());
    for i in -6..7 {
        for j in -6..7 {
            let (cx, cy) = (1.5 * r * i as f64, p * (j as f64 + 0.5 * modulo(i as f64, 2.0)));
            let d = cx.hypot(cy);
            if d > r_top + 2.2 * r {
                continue;
            }
            let cs = section(&ccw(&hexa.iter().copied().map(|[a, b]| [x + cx + a, y + cy + b]).collect::<Vec<_>>()));
            let cs = &cs ^ room;
            if cs.area() < 5.0 {
                continue;
            }
            let q = cs.offset(-gap / 2.0, JoinType::Miter, 2.0, 0);
            if d < r_top + 0.55 * r {
                full.push(cs);
                m.push(hull(&[extrude(&q, 0.6, z - 0.35), extrude(&q.offset(-0.3, JoinType::Miter, 2.0, 0), 0.6, z)]));
            } else if rng.unit() < 0.8 {
                let h = LAVA + (z - LAVA) * rng.uniform(0.25, 0.8);
                let t = [rng.uniform(-0.22, 0.22), rng.uniform(-0.22, 0.22)];
                let o = q.to_polygons()[0].clone();
                m.push(hull_points(
                    &[
                        o.iter().copied().map(|[a, b]| v(a, b, 0.6)).collect::<Vec<_>>(),
                        o.iter()
                            .copied()
                            .map(|[a, b]| v(a, b, h + t[0] * (a - x - cx) + t[1] * (b - y - cy)))
                            .collect::<Vec<_>>(),
                    ]
                    .concat(),
                ));
            }
        }
    }
    let core = CrossSection::batch_union(&full).offset(0.02, JoinType::Round, 2.0, 0).offset(-0.75, JoinType::Miter, 2.0, 0);
    m.push(extrude(&core, 0.5, z - 0.8));
    union(&m)
}

/// Spatter cone with a glowing throat: overlapping tongues of lava that ran down from the rim and froze at different
/// lengths, clots thrown on top. Returns (solid, throat z).
fn vent(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, h: f64, r: f64, rc: f64) -> (Manifold, f64) {
    let zt = PH + h;
    // radius at the fraction t of the way down
    let prof = |t: f64| rc + 0.7 + (r - rc - 0.7) * t.powf(1.5);
    let mut m = vec![lathe(
        cfg,
        &[
            vec![[0.0, 0.6]],
            linspace(1.0, 0.0, 9).map(|t| [prof(t), zt - 0.4 - (h + 0.4) * t]).collect::<Vec<_>>(),
            vec![[0.0, zt - 0.4]],
        ]
        .concat(),
        x,
        y,
        0.0,
        36,
    )];
    let n = 15;
    for k in 0..n {
        let a = 360.0 * k as f64 / n as f64 + rng.uniform(-9.0, 9.0);
        let e = if k % 5 == 0 { 1.08 } else { rng.uniform(0.35, 1.0) };
        let w = rng.uniform(0.75, 1.15);
        let big_t = linspace(0.0, e, 7).collect::<Vec<_>>();
        let b = big_t
            .iter()
            .copied()
            .map(|t| {
                ball(
                    cfg,
                    polar(x, y, prof(t) - w * 0.25, a + 9.0 * (5.0 * t + k as f64).sin())[0],
                    polar(x, y, prof(t) - w * 0.25, a + 9.0 * (5.0 * t + k as f64).sin())[1],
                    (PH - 0.4).max(zt - 0.4 - (h + 0.2) * t),
                    w * (0.85 + 0.45 * t / e),
                    [1.0, 1.0, 1.0],
                    12,
                )
            })
            .collect::<Vec<_>>();
        for (p, q) in b.windows(2).map(|w| (&w[0], &w[1])) {
            m.push(hull(&[p.clone(), q.clone()]));
        }
    }
    for _ in 0..9 {
        let t = rng.uniform(0.1, 0.95);
        let [bx_, by] = polar(x, y, prof(t), rng.uniform(0.0, 360.0));
        m.push(ball(cfg, bx_, by, zt - 0.4 - h * t, rng.uniform(0.9, 1.5), [1.2, 1.0, 0.75], 9));
    }
    (diff(&union(&m), &[cone(x, y, zt - 2.0, rc - 0.8, rc + 1.0, 6.0, 28)]), zt - 2.0)
}

/// A burnt hand and forearm rising out of the lava.
fn reaching_hand(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.7);
    let mut m = vec![
        lay(cfg, &[v(0.0, 0.0, -1.0), v(0.2, 0.0, 2.6), v(0.0, -0.1, 5.0)], 1.15, 12),
        ball(cfg, 0.0, -0.1, 5.8, 1.45, [1.05, 0.7, 1.05], 14),
    ];
    for (_, [a, l]) in [[-34.0, 2.4_f64], [-12.0, 3.1], [9.0, 3.2], [30.0, 2.7]].into_iter().enumerate() {
        let (s, c) = (a.to_radians().sin(), a.to_radians().cos());
        m.push(lay(
            cfg,
            &[
                v(s * 1.1, -0.1, 5.8 + c * 1.0),
                v(s * (1.1 + l * 0.55), -0.4, 5.8 + c * (1.0 + l * 0.55)),
                v(s * (1.1 + l * 0.8), -1.5, 5.8 + c * (1.0 + l * 0.85)),
            ],
            r,
            10,
        ));
    }
    m.push(lay(cfg, &[v(-1.0, 0.0, 5.2), v(-2.3, -0.5, 5.9), v(-2.7, -1.4, 6.9)], r, 10));
    union(&m).rotate(0.0, 0.0, ang).translate(x, y, z)
}

// ---------------------------------------------------------------- the water stand

/// Outline of a basalt column round c.
fn hexagon(c: V3) -> CrossSection {
    let p = (0..6).map(|k| {
        let (s, q) = (60.0 * k as f64).to_radians().sin_cos();
        [c[0] + COL_R * q, c[1] + COL_R * s]
    });
    section(&ccw(&p.collect::<Vec<_>>()))
}

/// One basalt column with a level top at c, like those of `column_stand`.
fn column(cfg: &Cfg, c: V3) -> Manifold {
    let q = hexagon(c).offset(-cfg.pick(0.4, 0.6) / 2.0, JoinType::Miter, 2.0, 0);
    hull(&[extrude(&q, 0.6, c[2] - 0.35), extrude(&q.offset(-0.3, JoinType::Miter, 2.0, 0), 0.6, c[2])])
}

fn imp_frame() -> Local {
    Local::new(PERCH - UP * 0.25, M3::ID, 1.0)
}

/// The second burnt hand, with a coin between thumb and forefinger.
fn paying_hand(cfg: &Cfg) -> Manifold {
    let z = LAVA + PAYER_UP;
    let arm = lay(cfg, &[v(-0.3, 0.3, -PAYER_UP - 0.8), v(0.0, 0.0, 0.0)], 1.25, 12).translate(PAYER[0], PAYER[1], z);
    let half = cfg.pick(0.4, 0.55);
    let k = Local::new(v(PAYER[0], PAYER[1], z), M3::ID, 1.0);
    let c = k.at(COIN);
    let y = v(0.0, 1.0, 0.0);
    let mut o = vec![add(k.disc((COIN - y * half).0, (COIN + y * half).0, 1.5, 1.5, 0.1), 0.0)];
    if !cfg.fdm {
        // raised rim and a horned head on the face
        o.push(add(Ring(c - y * half, y, 1.28, 0.17), 0.03));
        o.push(add(Ellipsoid(c - y * half, v(0.45, 0.22, 0.55), M3::ID), 0.03));
        for s in [-1.0, 1.0] {
            o.push(add(Cone(c + v(0.25 * s, -half, 0.35), c + v(0.6 * s, -half, 0.85), 0.2, 0.14), 0.03));
        }
    }
    let coin = solid(Field::from_ops(&o, cfg.vox(0.08), 0.5));
    union(&[arm, reaching_hand(cfg, PAYER[0], PAYER[1], z, 0.0), coin])
}

/// The imp: its right hand has the jug, its left one is under the coin.
fn imp(cfg: &Cfg) -> Vec<Op> {
    let k = imp_frame();
    let t = Trunk::new(k);
    let thin = cfg.r_haft(0.5);
    let mut o = vec![
        add(k.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), 0.0),
        add(k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), 0.5),
        add(k.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0)), 0.5),
        add(k.cone([0.0, 0.0, 8.8], [0.0, -0.4, 10.4], 1.05, 0.95), 0.4),
    ];
    let mut detail = Vec::new();
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = ([0.8 * s, 0.4, 4.2], [1.35 * s, -0.7, 2.6], [1.05 * s, 0.6, 0.95]);
        o.push(add(k.cone(hip, knee, 1.05, 0.68), 0.35));
        o.push(add(k.cone(knee, ankle, 0.66, thin), 0.15));
        let shin = k.at(V3(knee)) - k.at(V3(ankle));
        let (foot, toes) = foot_ops(cfg, k.at(V3(ankle)), v(0.12 * s, -1.0, 0.0), k.c[2], s, 0.0, 0.65, shin);
        o.extend(foot);
        detail.extend(toes);
        // shoulder, collarbone, chest
        o.push(add(k.sphere([1.85 * s, 0.0, 8.6], 0.85), 0.3));
        if !cfg.fdm {
            o.push(add(k.cone([0.3 * s, -1.25, 8.9], [1.6 * s, -0.7, 9.1], 0.2, 0.25), 0.15));
        }
    }

    // right arm: the fist round the handle of the jug
    let axis = (JUG[1] - JUG[0]).unit();
    let out = v(axis[1], -axis[0], 0.0).unit();
    let grip = handle_mid();
    let wrist = grip + out * 1.35;
    let elbow = v(8.7, -3.9, 12.7);
    let shoulder = k.p(-1.85, 0.0, 8.6);
    o.push(add(Cone(shoulder, elbow, 0.78, 0.56), 0.2));
    o.push(add(Cone(elbow, wrist, 0.56, thin), 0.1));
    o.extend(grip_hand_ops(cfg, grip, axis, out, handle_r(cfg), 1.0, 235.0));

    // left arm: the open hand under the coin, its fingertips on the rim
    let coin = v(PAYER[0], PAYER[1], LAVA + PAYER_UP) + COIN;
    let palm = coin + v(0.2, -1.9, -1.35);
    let elbow = v(17.0, -5.3, 12.7);
    o.push(add(Cone(k.p(1.85, 0.0, 8.6), elbow, 0.78, 0.56), 0.2));
    o.push(add(Cone(elbow, palm + v(0.25, -0.5, 0.05), 0.56, thin), 0.1));
    o.push(add(Ellipsoid(palm, v(0.95, 0.95, 0.42), rot(12.0, 0.0, 0.0)), 0.15));
    let (n, r) = cfg.choose((4, 0.3), (3, 0.5));
    for i in 0..n {
        let x = (f64::from(i) - 0.5 * f64::from(n - 1)) * cfg.pick(0.52, 0.8);
        let tip = v(coin[0] + 0.1 + 0.8 * x, coin[1] - 0.35, coin[2] - 0.95);
        o.push(add(vine(&[palm + v(x, 0.6, 0.0), palm + v(1.1 * x, 1.2, 0.0), tip], &[r, r, r]), 0.05));
    }
    o.push(add(vine(&[palm + v(-0.6, -0.1, 0.1), palm + v(-1.3, 0.3, 0.4), palm + v(-1.35, 0.8, 0.9)], &[0.4, 0.36, r]), 0.08));

    // head, turned to its left: it does not look where it pours
    let h = Local::new(k.p(0.0, -0.5, 11.2), rot(0.0, 0.0, 20.0), 0.95);
    o.extend(head(cfg, &h, Mood::Grin, [3.9, -0.3, 1.3]));
    let tip = cfg.r_feature(0.3);
    for s in [-1.0, 1.0] {
        let horn = [[0.9 * s, -0.6, 1.7], [1.5 * s, -0.8, 2.7], [1.6 * s, -0.4, 3.6], [1.2 * s, 0.1, 4.3]];
        o.push(add(h.vine(&horn, &[0.62, 0.52, 0.44, tip]), 0.12));
    }
    o.push(add(h.vine(&[[0.0, -1.5, -2.1], [0.0, -1.8, -2.8], [0.1, -1.7, -3.4]], &[0.5, 0.42, tip]), 0.12)); // goatee

    // tail with a barb
    let r = cfg.r_haft(0.45);
    let tail = [[0.0, 1.4, 4.2], [-0.8, 2.8, 3.2], [-2.2, 3.3, 3.5], [-3.2, 2.9, 4.8], [-3.1, 2.5, 6.0]];
    o.push(add(k.vine(&tail, &[0.7, r, r, r, r]), 0.2));
    o.push(add(k.cone([-3.1, 2.5, 6.0], [-3.0, 2.3, 7.5], 0.85, tip), 0.08));

    // belt, apron, and a purse that is already full
    let belt: Vec<V3> = linspace(0.0, std::f64::consts::TAU, 17).map(|w| t.on(w, 4.9, 0.05)).collect();
    o.push(add(vine(&belt, &[cfg.r_feature(0.34); 17]), 0.05));
    o.push(add(k.cone([0.0, -1.15, 4.7], [0.0, -1.35, 2.7], 0.75, 0.9), 0.1));
    let purse = t.on(-0.95, 4.0, 0.45);
    o.push(add(Sphere(purse, 0.95), 0.05));
    o.push(add(Cone(purse, t.on(-0.95, 4.9, 0.3), 0.5, 0.42), 0.12));
    o.extend(detail);
    o
}

/// Half-raised bat wings: three fingers from the wrist, a scalloped web between them.
fn wings(cfg: &Cfg) -> Manifold {
    let k = imp_frame();
    let (web, bone) = (cfg.pick(0.4, 0.55), cfg.pick(0.5, 0.65));
    let mut m = Vec::new();
    for s in [-1.0, 1.0] {
        let p = |x: f64, y: f64, z: f64| k.p(x * s, y, z);
        let dot = |q: V3, r: f64| at(&sphere(r, cfg.seg(12)), q);
        let (root, wrist) = (p(0.9, 1.1, 8.2), p(4.0, 3.4, 13.0));
        let tips = [p(6.4, 3.9, 12.4), p(5.4, 3.6, 10.4), p(3.3, 3.0, 9.0)];
        m.push(hull(&[dot(root, 0.75), dot(wrist, 0.6)]));
        m.push(hull(&[dot(wrist, 0.6), dot(p(4.3, 3.2, 14.2), cfg.tip(0.3))])); // thumb claw
        for t in tips {
            m.push(hull(&[dot(wrist, bone), dot(t, bone)]));
        }
        for (a, b) in [(tips[0], tips[1]), (tips[1], tips[2]), (tips[2], root)] {
            // the web is cut back between two fingers
            let mid = a.lerp(b, 0.5).lerp(wrist, 0.22);
            for (q, r) in [(a, mid), (mid, b)] {
                m.push(hull(&[dot(wrist, web), dot(q, web), dot(r, web)]));
            }
        }
    }
    union(&m)
}

/// Radius of the handle of the jug.
fn handle_r(cfg: &Cfg) -> f64 {
    cfg.r_haft(0.45)
}

/// Middle of the handle of the jug, on the side of the imp.
fn handle_mid() -> V3 {
    let axis = (JUG[1] - JUG[0]).unit();
    JUG[0].lerp(JUG[1], 0.5) + v(axis[1], -axis[0], 0.0).unit() * 2.4
}

/// The jug, the water that carries it, and the steam where the water lands.
fn water(cfg: &Cfg) -> Vec<Op> {
    let [bottom, mouth] = JUG;
    let axis = (mouth - bottom).unit();
    let to = |t: f64| bottom + axis * t;
    let d = |a: f64, b: f64, ra: f64, rb: f64| crate::kits::place::Disc::new(to(a), to(b), ra, rb);
    let l = (mouth - bottom).len();
    let mut o = vec![
        add(d(0.0, 1.5, 1.15, 1.65), 0.0),
        add(d(1.5, 2.8, 1.65, 1.0), 0.25),
        add(d(2.8, l, 1.0, 1.35), 0.2),
        sub(d(2.7, l + 0.6, 0.55, 0.95), 0.05),
    ];
    if !cfg.fdm {
        o.push(add(Ring(to(1.5), axis, 1.62, 0.2), 0.05));
    }
    let (r, g) = (handle_r(cfg), handle_mid());
    let side = (g - to(0.5 * l)).unit();
    o.push(add(
        vine(&[to(0.5) + side * 1.0, g - axis * 1.45, g, g + axis * 1.45, to(l - 0.3) + side * 0.9], &[r; 5]),
        0.1,
    ));
    // out of the mouth, over the lip and straight down
    let w = cfg.pick(0.7, 0.85);
    let x = SPILL[0] + 0.6;
    let y = SPILL[1] + 0.9;
    o.push(add(vine(&[to(2.6), to(l) - UP * 0.15, v(x + 0.25, y + 0.1, 12.2), v(x, y, 10.0)], &[0.6, w, w, w]), 0.05));
    o.push(add(vine(&[v(x, y, 10.0), v(x + 0.05, y, 6.5), v(x, y, 2.6)], &[w, w, w + 0.2]), 0.05));
    o.push(add(Ellipsoid(v(x - 0.4, y - 0.7, SPILL[2]), v(1.9, 1.6, 0.45), M3::ID), 0.3));
    // billows round the foot of the stream, higher on the side away from the hand
    for (dx, dy, dz, q) in [
        (-1.1, -0.2, 0.5, 0.95),
        (-0.3, -1.2, 0.5, 1.0),
        (0.9, -0.9, 0.4, 0.85),
        (1.2, 0.2, 0.5, 0.75),
        (-1.5, -0.9, 1.5, 0.9),
        (-0.8, -1.3, 2.2, 0.8),
        (-1.6, -1.1, 3.0, 0.7),
    ] {
        o.push(add(Sphere(v(x + dx, y - 0.4 + dy, SPILL[2] + dz), q), 0.12));
    }
    o
}

/// The keg on two chocks, with ice on it, the open tap, and what the imp has earned today.
fn keg(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(KEG, M3::ID, 1.0);
    let floor = 6.0 - KEG[2];
    let mut o = vec![
        add(k.disc([0.0, 0.0, 0.0], [0.0, -2.6, 0.0], 2.1, 1.7, 0.1), 0.0),
        add(k.disc([0.0, 0.0, 0.0], [0.0, 2.6, 0.0], 2.1, 1.7, 0.1), 0.2),
        sub(k.disc([0.0, -2.35, 0.0], [0.0, -3.2, 0.0], 1.25, 1.25, 0.05), 0.03),
    ];
    let y = v(0.0, 1.0, 0.0);
    if !cfg.fdm {
        for a in 0..12 {
            // joints between the staves
            let (s, c) = (30.0 * a as f64 + 15.0).to_radians().sin_cos();
            o.push(sub(k.vine(&[[1.78 * c, -2.7, 1.78 * s], [2.17 * c, 0.0, 2.17 * s], [1.78 * c, 2.7, 1.78 * s]], &[0.13; 3]), 0.02));
        }
    }
    for q in [-2.1, -1.0, 1.0, 2.1] {
        o.push(add(Ring(k.p(0.0, q, 0.0), y, 2.1 - 0.4 * f64::abs(q) / 2.6, cfg.pick(0.24, 0.32)), 0.03));
    }
    for q in [-1.55, 1.55] {
        o.push(add(k.cuboid([0.0, q, 0.5 * floor - 0.75], [1.75, 0.45, -0.5 * floor - 0.6], 0.1), 0.05));
    }
    // tap: barrel, spout, cross handle
    let bung = v(TAP[0], KEG[1] - 2.2, TAP[2] + 0.7);
    let bend = v(TAP[0], TAP[1], TAP[2] + 0.7);
    o.push(add(Cone(bung, bend, 0.55, 0.55), 0.08));
    o.push(add(Cone(bend, TAP, 0.55, 0.5), 0.08));
    let r = cfg.r_haft(0.42);
    o.push(add(Cone(bend, bend + UP * 1.2, r, r), 0.05));
    o.push(add(Cone(bend + v(-0.8, 0.0, 1.3), bend + v(0.8, 0.0, 1.3), r, r), 0.05));
    // lumps of ice that melt over the staves
    for (c, e, turn) in [([-0.5, -0.9, 2.45], 0.95, [8.0, -10.0, 20.0]), ([0.55, 0.9, 2.35], 0.85, [-6.0, 14.0, 52.0])] {
        o.push(add(k.cuboid_r(c, [e, e, 0.8 * e], 0.12, rot(turn[0], turn[1], turn[2])), 0.15));
    }
    for (a, y0, z1) in [(-1.0, -0.9, -0.3), (1.0, 0.9, 0.2)] {
        let run = [[0.7 * a, y0, 1.95], [1.75 * a, y0, 1.1], [2.1 * a, y0 + 0.1, z1]];
        o.push(add(k.vine(&run, &[0.42, 0.4, 0.45]), 0.1));
    }
    // coins, stacked badly
    let h = cfg.pick(0.5, 0.65);
    for (i, (dx, dy)) in [(0.0, 0.0), (0.2, -0.1), (-0.05, 0.15), (0.15, 0.05)].into_iter().enumerate() {
        let c = v(18.0 + dx, -15.6 + dy, 5.85 + h * i as f64);
        o.push(add(crate::kits::place::Disc::new(c, c + UP * (h + 0.05), 1.05, 1.05), 0.0));
        if !cfg.fdm && i > 0 {
            o.push(sub(Ring(c, UP, 1.15, 0.12), 0.02));
        }
    }
    o
}

/// A salamander that lies round the keg with its mouth under the tap.
fn salamander(cfg: &Cfg) -> Vec<Op> {
    let body = [
        v(12.9, -17.9, 6.95),
        v(11.9, -17.8, 6.7),
        v(10.5, -17.0, 6.65),
        v(9.6, -15.4, 6.6),
        v(9.7, -13.6, 6.35),
        v(10.8, -12.3, 6.3),
        v(11.0, -11.4, 6.8),
    ];
    let end = cfg.r_feature(0.3);
    let mut o = vec![add(vine(&body, &[0.62, 0.66, 0.9, 0.85, 0.58, 0.45, end]), 0.0)];
    // legs: hip, foot, and where the toes point
    let r = cfg.r_haft(0.42);
    for (hip, foot, toes) in [
        (v(11.4, -17.5, 6.6), v(11.7, -19.0, 6.15), v(0.5, -0.9, 0.0)),
        (v(11.4, -17.4, 6.6), v(12.1, -16.3, 6.15), v(0.7, 0.6, 0.0)),
        (v(9.8, -15.8, 6.6), v(8.3, -16.4, 6.15), v(-0.6, -0.8, 0.0)),
        (v(9.8, -15.2, 6.6), v(11.0, -14.5, 6.15), v(0.8, 0.5, 0.0)),
    ] {
        let knee = hip.lerp(foot, 0.55) + UP * 0.35;
        o.push(add(vine(&[hip, knee, foot], &[0.5, r, r]), 0.15));
        let toes = toes.unit();
        for a in [-0.6, 0.0, 0.6] {
            let d = toes + UP.cross(toes) * a;
            o.push(add(Cone(foot, foot + d.unit() * 0.75, r, cfg.r_feature(0.26)), 0.06));
        }
    }
    // head: -Y of its frame is the snout, which points at the tap and up
    let h = Local::new(v(13.0, -17.9, 7.05), rot(0.0, 0.0, 90.0) * rot(-16.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.1, 0.1], [0.92, 0.85, 0.66]), 0.15));
    o.push(add(h.ell_r([0.0, -0.75, 0.5], [0.72, 0.95, 0.34], rot(-24.0, 0.0, 0.0)), 0.1)); // upper jaw
    o.push(add(h.ell_r([0.0, -0.75, -0.5], [0.66, 0.95, 0.32], rot(16.0, 0.0, 0.0)), 0.1)); // lower jaw
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.6 * s, -0.1, 0.62], cfg.pick(0.36, 0.5)), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.86 * s, -0.28, 0.78], 0.13), 0.02));
        }
    }
    // the tongue licks the spout
    let root = h.p(0.0, -0.3, -0.1);
    o.push(add(vine(&[root, root.lerp(TAP, 0.5) - UP * 0.12, TAP - UP * 0.2], &[cfg.r_feature(0.36); 3]), 0.05));
    // small flames along the back
    for (i, t) in [0.2, 0.36, 0.5, 0.64].into_iter().enumerate() {
        let f = t * 6.0;
        let j = f as usize;
        let q = body[j].lerp(body[j + 1], f - j as f64) + UP * 0.55;
        let lean = body[j + 1] - body[j];
        let l = [0.9, 1.2, 1.15, 0.8][i];
        o.push(add(Cone(q, q + UP * l + lean.unit() * 0.5, 0.4, end), 0.1));
    }
    o
}
