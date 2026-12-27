//! Lava Pool and Vents (#250), 2x2. The notes are in `dnd-minis/src/village/hell_terrain.py`.
use crate::geom::{linspace, modulo, v};
use crate::kits::infernal::{crust_tile, extrude, flame, horned_skull, lay, rect, steam, LAVA, PH};
use crate::kits::underdark::{ball, lathe, polar};
use crate::kits::village::{bx, ccw, cone, diff, hull, hull_points, section, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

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
        column_stand(cfg, b[0], b[1], 6.0, &mut rng, 5.4, 3.0, &keep),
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
