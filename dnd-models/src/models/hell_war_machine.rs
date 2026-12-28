//! War Machine Yard (#241), 3x3. Pieces: yard, wagon.
use crate::geom::{linspace, v};
use crate::kits::infernal::{
    basalt_face, basalt_plate, bone, bones, claw, cog, disc, fang, flame, flat, horn, horned_merlon, horned_skull, imp,
    iron_chain, jag, mark, pipe, rect, soul_face, spike, tip, tool_board, PH,
};
use crate::kits::underdark::{ball, frustum, lathe, polar, turn};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, cylinder, diff, hull, hull_points, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// height of the trackways above the ground
const TH: f64 = 6.6;
/// wheel track, half
const XT: f64 = 11.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(241);
    let hx = 37.9;
    let lim = bx(-hx, hx, -hx, hx, 0.0, 200.0);
    // the wagon's center
    let (xw, yw) = (-6.0, -1.0);
    // one trackway: |x - xw| from x0 to x1, y from yf to yb
    let (x0, x1, yf, yb) = (7.4, 16.0, -20.0, 21.0);
    let zt = PH + TH;
    let skip = rect(xw - x1 - 0.2, xw + x1 + 0.2, -36.6, yb + 5.2);
    let cr = vec![
        jag([20.0, -30.0], [35.0, -22.0], &mut rng, 7, 1.2),
        jag([-35.0, -30.0], [-23.0, -20.0], &mut rng, 7, 1.2),
        jag([17.0, 6.0], [24.0, -8.0], &mut rng, 6, 1.0),
    ];
    let mut m = vec![basalt_plate(cfg, 3.0, 3.0, &mut rng, &(if cfg.fdm { Vec::new() } else { cr }), Some(&skip), 6.2, 0.2, PH)];
    // trackways with ramps: joints and niches in the sides, cleats on top
    for s in [-1.0, 1.0] {
        let mut t = vec![
            bx(x0, x1, yf, yb, 1.0, zt),
            hull_points(&{
                let mut list = Vec::new();
                for a in [x0, x1] {
                    for [y, z] in [[-36.8, 1.0], [yf + 0.1, 1.0], [-36.8, PH + 0.1], [yf + 0.1, zt]] {
                        list.push(v(a, y, z));
                    }
                }
                list
            }),
        ];
        t.extend([
            bx(x1 - 1.3, x1 + 0.4, yf, yb, zt - 0.6, zt + 1.6),
            bx(x1 - 1.3, x1 + 0.4, yf - 0.4, yf + 1.4, zt - 0.6, zt + 2.6),
            bx(x1 - 1.3, x1 + 0.4, yb - 1.6, yb, zt - 0.6, zt + 2.6),
        ]);
        let mut cu: Vec<Manifold> = Vec::new();
        // blind arches along both sides
        for y in arange(yf + 3.6, yb - 2.0, 5.2) {
            cu.extend([
                turn(&pointed_shape(cfg, 0.0, PH + 0.8, 3.2, 4.6, -9.0, 0.7, 0.0, None), 0.0, 0.0, 90.0).translate(x1, y, 0.0),
                turn(&pointed_shape(cfg, 0.0, PH + 0.8, 3.2, 4.6, -9.0, 0.7, 0.0, None), 0.0, 0.0, -90.0).translate(x0, y, 0.0),
            ]);
        }
        let g = cfg.pick(0.45, 0.6);
        for y in arange(yf + 2.0, yb, 3.0) {
            cu.push(bx(x0 - 1.0, x1 - 1.3, y - g / 2.0, y + g / 2.0, zt - 0.4, zt + 3.0));
        }
        let sl = (zt - PH - 0.1) / (yf + 0.1 + 36.8);
        let mut t = vec![diff(&union(&t), &cu)];
        // cleats on the ramp
        for y in arange(-35.0, yf - 0.8, 2.6) {
            let z = PH + 0.1 + sl * (y + 36.8);
            t.push(hull_points(&{
                let mut list = Vec::new();
                for a in [x0 + 0.5, x1 - 0.5] {
                    for [b, c] in [[-0.6, -0.5], [0.6, -0.3], [-0.45, 0.6], [0.45, 0.6]] {
                        list.push(v(a, y + b, z + c));
                    }
                }
                list
            }));
        }
        // low enough for the hub spikes to pass
        for y in arange(yf + 5.0, yb - 2.0, 5.2) {
            t.push(ball(cfg, x1 + 0.2, y, zt + 1.7, 0.7, [1.0, 1.0, 1.0], 10));
        }
        for y in [yf + 0.5, yb - 0.8] {
            t.push(horn(
                cfg,
                &[v(x1 - 0.5, y, zt + 2.2), v(x1, y, zt + 3.4), v(x1 + 0.7, y, zt + 4.7)],
                1.05,
                tip(cfg),
                0,
                12,
                1.0,
            ));
        }
        m.push(union(&t).scale(s, 1.0, 1.0).translate(xw, 0.0, 0.0));
    }
    // pit between them: floor plates, a grate over a glowing drain, steps up at the back, a rack of tools, an imp at work
    let px = x0;
    m.push(bx(xw - px - 0.5, xw + px + 0.5, -36.4, yb + 5.0, 1.0, PH - 0.1));
    for y in arange(-34.0, 12.0, 6.0) {
        for a in [-3.7, 3.7] {
            m.push(bx(xw + a - 2.8, xw + a + 2.8, y, y + 5.2, PH - 0.4, PH + 0.25));
        }
    }
    for y in arange(-34.0, 12.0, 6.0) {
        for a in [-3.7, 3.7] {
            for b in [-2.0, 2.0] {
                for c in [0.9, 4.3] {
                    m.push(ball(cfg, xw + a + b, y + c, PH + 0.25, 0.55, [1.0, 1.0, 1.0], 8));
                }
            }
        }
    }
    for k in 0..4 {
        m.push(frustum(
            &[xw - px - 0.3, xw + px + 0.3, 13.6 + 2.6 * k as f64, yb + 5.0],
            PH - 0.3,
            &[xw - px - 0.3, xw + px + 0.3, 13.8 + 2.6 * k as f64, yb + 5.0],
            PH + 1.65 * (k as f64 + 1.0),
        ));
    }
    m.extend([bx(xw - x1, xw + x1, yb - 0.1, yb + 5.0, 1.0, zt), bx(xw - x1, xw + x1, yb + 3.4, yb + 5.0, zt - 0.2, zt + 0.9)]);
    for (k, q) in [(0, -11.0), (3, 0.0), (1, 11.0)] {
        m.push(mark(cfg, k, 2.0, -0.6, 0.6, true, None).rotate(0.0, 0.0, 180.0).translate(xw + q, yb + 5.0, PH + 3.3));
    }
    m.extend([
        imp(cfg, xw + 1.6, -13.0, PH + 0.2, 160.0, 1.0, 0.86),
        imp(cfg, xw - 3.0, 3.4, PH + 0.2, 60.0, 0.0, 0.8),
        lathe(cfg, &[[0.0, -0.2], [1.5, -0.2], [1.8, 2.2], [1.1, 2.2], [1.1, 1.6], [0.0, 1.6]], xw - 4.4, -14.6, PH + 0.2, 18),
    ]);
    m.extend([
        rod(v(xw + 5.2, -16.4, PH + 0.9), v(xw + 3.6, -9.6, PH + 0.9), 0.65, 12),
        rod(v(xw - 1.6, -24.0, PH + 0.8), v(xw + 2.0, -21.0, PH + 0.8), 0.7, 12),
    ]);
    // gantry over the engine bay
    let zb = zt + 47.0;
    m.extend([gantry(cfg, xw - 18.0, xw + 18.0, yw + 13.0, zb, xw, 7.6), engine(cfg).translate(xw, yw + 13.0, zb - 7.4)]);
    // walls: the back one along the whole yard, the left one behind the bench; room outside for the claws and faces
    let (h, wy, wl) = (22.0, hx - 5.5, 36.0);
    // middle of the left wall
    let yl = wy + 2.6 - wl / 2.0;
    m.extend([
        yard_wall(cfg, 2.0 * hx, h, &mut rng, 7, PH).translate(0.0, wy, 0.0),
        yard_wall(cfg, wl, h, &mut rng, 4, PH).rotate(0.0, 0.0, 90.0).translate(-wy, yl, 0.0),
    ]);
    m.push(
        union(&[
            bx(-2.4, 2.4, -0.7, 3.3, PH - 0.4, PH + h + 1.0),
            bx(-2.9, 2.9, -1.2, 3.8, PH - 0.4, PH + 2.0),
            horn(cfg, &[v(0.0, 1.3, PH + h), v(0.4, 1.3, PH + h + 4.6), v(-0.8, 1.3, PH + h + 9.0)], 1.8, tip(cfg), 4, 14, 1.0),
            mark(cfg, 2, 1.7, -1.4, -0.4, false, None).translate(0.0, 0.0, PH + 13.0),
        ])
        .rotate(0.0, 0.0, 90.0)
        .translate(-wy, yl - wl / 2.0, 0.0),
    );
    // onto the outer face of the back wall
    let bk = |q: &Manifold| q.rotate(0.0, 0.0, 180.0).translate(0.0, wy + 2.6, 0.0);
    m.push(bk(&union(
        &[
            [-31.0, 0.0, 31.0].into_iter().map(|u_| claw(cfg, 20.0, 2.1, 2.1, 1.0).translate(u_, 0.0, 0.0)).collect::<Vec<_>>(),
            vec![
                cog(cfg, 6.2, -1.9, 0.4, 14, 0.3, 6).translate(-16.4, 0.0, PH + 11.0),
                cog(cfg, 3.4, -1.9, 0.4, 8, 0.3, 4).translate(-7.6, 0.0, PH + 15.6),
                soul_face(cfg, 15.4, PH + 8.6, 1, 1.05, 0.0),
            ],
            [7.0, 24.0].into_iter().map(|u_| ball(cfg, u_, -0.5, PH + 18.0, 1.1, [1.0, 1.0, 1.0], 12)).collect::<Vec<_>>(),
            vec![iron_chain(cfg, v(7.0, -1.4, PH + 18.0), v(24.0, -1.4, PH + 18.0), 1.6, None)],
        ]
        .concat(),
    )));
    // and of the left one
    let lt = |q: &Manifold| q.rotate(0.0, 0.0, -90.0).translate(-wy - 2.6, yl, 0.0);
    m.push(lt(&union(
        &[
            [-8.4, 8.4].into_iter().map(|u_| claw(cfg, 20.0, 2.1, 2.1, 1.0).translate(u_, 0.0, 0.0)).collect::<Vec<_>>(),
            vec![
                soul_face(cfg, 0.0, PH + 10.0, 2, 1.1, 0.0),
                mark(cfg, 2, 3.2, -1.4, 0.4, true, None).translate(-13.4, 0.0, PH + 13.0),
                mark(cfg, 3, 3.2, -1.4, 0.4, true, None).translate(13.4, 0.0, PH + 13.0),
            ],
        ]
        .concat(),
    )));
    // bench and tools on the left wall, a finished wheel leaning in the corner
    // inner face of the left wall
    let li = |q: &Manifold| q.rotate(0.0, 0.0, 90.0).translate(-wy, yl, 0.0);
    m.extend([
        li(&workbench(cfg, 20.0).translate(-5.6, 0.0, PH)),
        li(&tool_board(cfg, 15.0, PH + 19.0).translate(-5.6, 0.0, 0.0)),
    ]);
    m.push(wheel(cfg, 6.2, 3.6).rotate(0.0, 0.0, -90.0).translate(0.0, 0.0, 6.6).rotate(12.0, 0.0, 0.0).translate(
        -24.6,
        wy - 3.4,
        PH,
    ));
    // tanks, their pipes, the pipe rack
    m.extend([fuel_tank(cfg, 25.4, 23.0, 6.6, 25.0, 3, -20.0), fuel_tank(cfg, 31.2, 9.6, 5.2, 18.0, 0, -70.0)]);
    m.extend([
        pipe(cfg, &[v(27.2, 17.0, PH + 21.0), v(29.8, 13.0, PH + 21.0), v(30.8, 10.4, PH + 21.0)], 1.25, 4.0),
        pipe(cfg, &[v(31.0, 25.0, PH + 5.0), v(35.0, 25.0, PH + 5.0), v(35.0, wy + 0.3, PH + 5.0)], 1.25, 5.0),
        pipe(cfg, &[v(35.0, 25.0, PH + 5.0), v(35.0, 25.0, PH + 14.0), v(35.0, wy + 0.3, PH + 14.0)], 1.25, 5.0),
    ]);
    m.push(pipe_rack(cfg, 17.0, &mut rng).translate(36.0, -5.6, PH));
    // drums of pitch, plates waiting for the wagon, scraps; the front right corner stays clear for a 25 mm base
    for [x, y, r, big_h] in [[14.6, 28.9, 2.7, 7.0], [8.2, 28.8, 2.6, 6.4], [-15.4, 28.8, 2.7, 7.0]] {
        m.extend([
            lathe(
                cfg,
                &[
                    [0.0, -0.3],
                    [r, -0.3],
                    [r, 0.6],
                    [r + 0.35, 1.0],
                    [r, 1.4],
                    [r, big_h * 0.5 - 0.4],
                    [r + 0.35, big_h * 0.5],
                    [r, big_h * 0.5 + 0.4],
                    [r, big_h - 1.4],
                    [r + 0.35, big_h - 1.0],
                    [r + 0.35, big_h],
                    [r - 0.7, big_h],
                    [r - 0.7, big_h - 0.6],
                    [0.0, big_h - 0.6],
                ],
                x,
                y,
                PH,
                28,
            ),
            cyl(x + 0.9, y - 0.6, PH + big_h - 0.8, 0.7, 1.0, 12),
        ]);
    }
    for (i, q) in [96.0, 81.0, 104.0].into_iter().enumerate() {
        m.push(bx(-3.6, 3.6, -2.8, 2.8, 0.0, 1.1).rotate(0.0, 0.0, q).translate(-31.4, -10.6, PH - 0.1 + 1.0 * i as f64));
    }
    for a in [-1.9, 1.9] {
        for b in [-2.4, 2.4] {
            m.push(ball(cfg, -31.4 + a, -10.6 + b, PH + 2.95, 0.6, [1.0, 1.0, 1.0], 10));
        }
    }
    m.extend([
        bones(cfg, -31.0, -28.4, &mut rng, PH + 0.1),
        bone(cfg, v(-33.4, -21.6, PH + 0.7), v(-28.4, -19.6, PH + 0.7), 0.7),
    ]);
    let wagon = war_wagon(cfg, &mut rng).translate(xw, yw, zt);
    Ok(Built { pieces: vec![("yard", &union(&m) ^ &lim), ("wagon", wagon)], info: Vec::new() })
}

/// Tool gantry in the plane y: two splayed legs with 45-degree knee braces, a riveted beam with its underside at zb, a trolley at
/// xh with a chain, and what hangs `drop` below the beam. A hand winch sits on the left leg.
fn gantry(cfg: &Cfg, xl: f64, xr: f64, y: f64, zb: f64, xh: f64, drop: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.72);
    let mut m: Vec<Manifold> = Vec::new();
    for [x, s] in [[xl, 1.0], [xr, -1.0]] {
        m.extend([
            hull_points(&{
                let mut list = Vec::new();
                for a in [-1.5, 1.5] {
                    for [b, z] in [
                        [-4.6, PH - 0.3],
                        [4.6, PH - 0.3],
                        [-4.6, PH + 1.2],
                        [4.6, PH + 1.2],
                        [-1.5, PH + 15.0],
                        [1.5, PH + 15.0],
                    ] {
                        list.push(v(x + a, y + b, z));
                    }
                }
                list
            }),
            bx(x - 1.5, x + 1.5, y - 1.5, y + 1.5, PH + 14.0, zb + 1.0),
        ]);
        m.push(hull_points(&{
            let mut list = Vec::new();
            for b in [-1.1, 1.1] {
                for [a, z] in [[0.5, zb - 11.6], [0.5, zb - 8.4], [8.6, zb + 0.3], [11.8, zb + 0.3]] {
                    list.push(v(x + s * a, y + b, z));
                }
            }
            list
        }));
        for z in arange(PH + 17.0, zb, 5.0) {
            m.push(ball(cfg, x, y - 1.5, z, 0.7, [1.0, 1.0, 1.0], 10));
        }
        for z in arange(PH + 17.0, zb, 5.0) {
            m.push(ball(cfg, x, y + 1.5, z, 0.7, [1.0, 1.0, 1.0], 10));
        }
        m.push(horn(
            cfg,
            &[v(x, y, zb + 3.2), v(x - s * 1.0, y, zb + 6.4), v(x - s * 0.2, y, zb + 10.0)],
            1.5,
            tip(cfg),
            3,
            14,
            1.0,
        ));
        m.push(mark(cfg, 1, 1.35, -2.2, -1.0, false, None).translate(x, y, PH + 12.4));
    }
    m.extend([
        bx(xl - 2.4, xr + 2.4, y - 1.6, y + 1.6, zb, zb + 4.0),
        bx(xl - 2.4, xr + 2.4, y - 2.3, y + 2.3, zb + 2.9, zb + 4.4),
    ]);
    for x in linspace(xl, xr, 11) {
        for s in [-1.0, 1.0] {
            m.push(ball(cfg, x, y + s * 1.7, zb + 1.5, 0.7, [1.0, 1.0, 1.0], 10));
        }
    }
    for x in linspace(xl + 8.0, xr - 8.0, 4) {
        m.push(horn(cfg, &[v(x, y, zb + 4.0), v(x + 0.3, y, zb + 6.0), v(x - 0.2, y, zb + 7.6)], 0.95, tip(cfg), 0, 12, 1.0));
    }
    // trolley: two wheels on the beam's flange, a block below, a chain to the load
    m.push(bx(xh - 2.6, xh + 2.6, y - 2.9, y + 2.9, zb - 1.0, zb + 2.0));
    for a in [-1.7, 1.7] {
        m.push(cyl_y(xh + a, zb + 2.0, 1.4, y - 3.5, y + 3.5, 18));
    }
    m.extend([
        cyl_x(y, zb - 1.6, 1.8, xh - 1.3, xh + 1.3, 20),
        iron_chain(cfg, v(xh, y, zb - 2.0), v(xh + 0.01, y, zb - drop - 0.2), 0.0, None),
    ]);
    // winch on the left leg, chain up to the beam
    let z = PH + 21.0;
    m.extend([
        cyl_y(xl, z, 2.0, y - 4.2, y - 1.2, 20),
        cyl_y(xl, z, 2.6, y - 4.8, y - 4.0, 20),
        cog(cfg, 2.9, -0.9, 0.0, 10, 0.3, 0).translate(xl, y - 1.6, z),
        cyl_y(xl, z, 2.4, y - 2.5, y - 1.4, 24),
    ]);
    m.extend([
        rod(v(xl, y - 5.2, z), v(xl - 3.4, y - 5.2, z + 2.2), r + 0.1, 12),
        cyl_y(xl - 3.4, z + 2.2, 0.85, y - 7.2, y - 4.8, 14),
        cyl_y(xl, z, 1.1, y - 5.9, y - 4.0, 14),
    ]);
    m.push(iron_chain(cfg, v(xl + 1.6, y - 2.9, z + 0.6), v(xl + 1.61, y - 2.6, zb + 0.6), 0.0, None));
    union(&m)
}

/// The wagon's engine, 8 mm across, hanging from a ring at (0, 0, 0): an iron heart with four cylinders and glowing seams.
fn engine(cfg: &Cfg) -> Manifold {
    let m = vec![
        ball(cfg, 0.0, 0.0, -5.6, 3.3, [1.0, 0.85, 1.05], 28),
        lathe(cfg, &[[0.0, -2.8], [1.5, -2.8], [1.2, -1.2], [1.2, -0.2], [0.0, 0.2]], 0.0, 0.0, 0.0, 20),
    ];
    let mut m = vec![diff(&union(&m), &[&cyl(0.0, 0.0, -5.8, 9.0, cfg.pick(0.5, 0.7), 12) - &cyl(0.0, 0.0, -6.0, 2.6, 2.0, 24)])];
    for s in [-1.0, 1.0] {
        for y in [-1.4, 1.4] {
            m.push(rod(v(s * 1.6, y, -6.0), v(s * 4.3, y * 1.6, -3.9), 1.15, 16));
        }
        for y in [-1.4, 1.4] {
            m.push(disc(v(s * 4.4, y * 1.6, -3.8), v(s, 0.0, 0.75), 1.6, 1.1));
        }
        m.push(horn(cfg, &[v(s * 1.0, 0.0, -2.2), v(s * 2.6, 0.0, -1.4), v(s * 2.6, 0.0, 0.6)], 0.75, tip(cfg), 0, 10, 1.0));
    }
    m.extend([
        mark(cfg, 3, 1.7, -3.7, -1.8, false, None).translate(0.0, 0.0, -5.6),
        horn(cfg, &[v(0.0, 0.0, -8.6), v(0.6, -0.4, -10.0), v(0.0, 0.0, -11.4)], 1.0, 0.65, 0, 12, 1.0),
    ]);
    union(&m)
}

/// Wall slab along x, L long and 2.6 mm thick, its back at y = 2.6: basalt outside (+y) and inside (-y), a coping with n horned
/// merlons. Local, x centerd on 0.
fn yard_wall(cfg: &Cfg, l: f64, h: f64, rng: &mut Rng, n: i64, z0: f64) -> Manifold {
    let z = z0 + h;
    let mut m = vec![
        bx(-l / 2.0, l / 2.0, 0.0, 2.6, z0 - 0.4, z),
        basalt_face(cfg, l, z0, z - 1.4, rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.45], &[]),
        basalt_face(cfg, l, z0, z - 1.4, rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.5], &[])
            .rotate(0.0, 0.0, 180.0)
            .translate(0.0, 2.6, 0.0),
    ];
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [y, q] in [[0.0, z - 2.0], [2.6, z - 2.0], [-0.7, z - 1.2], [3.1, z - 1.2], [-0.7, z], [3.1, z]] {
                list.push(v(s * l / 2.0, y, q));
            }
        }
        list
    }));
    let p = l / n as f64;
    for i in 0..n {
        m.push(horned_merlon(cfg, -l / 2.0 + p * (i as f64 + 0.5), 1.3, z, (p * 0.6).min(6.4), 2.4, 3.4, 4.6, 0.0));
    }
    for i in 1..n {
        m.push(ball(cfg, -l / 2.0 + p * i as f64, -0.7, z - 0.6, 0.65, [1.0, 1.0, 1.0], 10));
    }
    union(&m)
}

/// Bench against a wall (face-local), L long, 9 mm high: claw legs, a vice, a gear, a hammer, a half-made spike and a skull; below
/// it a chest of rivets and a coil of chain.
fn workbench(cfg: &Cfg, l: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.68);
    let mut m = vec![bx(-l / 2.0, l / 2.0, -6.4, 0.4, 7.6, 9.2), bx(-l / 2.0 + 0.5, l / 2.0 - 0.5, -6.0, 0.4, 6.4, 7.7)];
    for u_ in [-l / 2.0 + 1.4, l / 2.0 - 1.4] {
        m.extend([
            hull_points(&{
                let mut list = Vec::new();
                for a in [-0.9, 0.9] {
                    for [y, z] in [[-5.4, -0.3], [0.4, -0.3], [-5.8, 6.6], [0.4, 6.6]] {
                        list.push(v(u_ + a, y, z));
                    }
                }
                list
            }),
            ball(cfg, u_, -5.6, 0.4, 1.0, [1.1, 1.2, 0.8], 12),
        ]);
    }
    for u_ in linspace(-l / 2.0 + 1.4, l / 2.0 - 1.4, 7) {
        m.push(ball(cfg, u_, -6.4, 8.4, 0.62, [1.0, 1.0, 1.0], 10));
    }
    // vice with a horned jaw
    let u_ = -l / 2.0 + 4.0;
    m.extend([
        bx(u_ - 1.5, u_ + 1.5, -5.0, -3.6, 9.0, 12.4),
        bx(u_ - 1.5, u_ + 1.5, -7.0, -5.8, 9.4, 12.4),
        bx(u_ - 0.8, u_ + 0.8, -7.0, -3.8, 9.1, 10.6),
        cyl_y(u_, 10.4, 0.7, -9.0, -5.0, 14),
        rod(v(u_ - 1.6, -8.8, 10.4), v(u_ + 1.6, -8.8, 10.4), r, 10),
        bx(u_ - 2.6, u_ + 2.6, -5.9, -4.9, 11.0, 12.0),
    ]);
    m.push(flat(&cog(cfg, 2.3, -0.9, 0.3, 9, 0.3, 5)).translate(-l / 2.0 + 9.0, -3.0, 9.1));
    m.extend([
        rod(v(0.6, -5.0, 9.7), v(4.6, -1.8, 9.7), r + 0.1, 12),
        bx(-1.1, 1.1, -1.5, 1.5, 0.0, 2.0).rotate(0.0, 0.0, 38.0).translate(4.6, -1.8, 9.0),
    ]);
    m.extend([
        horned_skull(cfg, l / 2.0 - 2.6, -2.4, 9.0, 1.7, -20.0, true),
        horn(
            cfg,
            &[v(l / 2.0 - 5.6, -5.0, 9.8), v(l / 2.0 - 3.4, -5.2, 9.9), v(l / 2.0 - 1.0, -5.0, 9.9)],
            0.95,
            tip(cfg),
            0,
            12,
            1.0,
        ),
    ]);
    m.extend([
        bx(-l / 2.0 + 3.4, -l / 2.0 + 9.0, -4.8, -0.4, -0.2, 3.6),
        bx(-l / 2.0 + 3.0, -l / 2.0 + 9.4, -5.2, 0.0, 2.9, 4.2),
        bx(-l / 2.0 + 5.6, -l / 2.0 + 6.8, -5.7, -4.6, 2.0, 4.0),
    ]);
    for k in 0..3 {
        m.push(
            &cyl(l / 2.0 - 6.6, -2.8, -0.2 + 1.3 * k as f64, 2.6 - 0.25 * k as f64, 1.35, 24)
                - &cyl(l / 2.0 - 6.6, -2.8, if k == 0 { 0.9 } else { -1.0 }, 1.1, 9.0, 18),
        );
    }
    union(&m)
}

/// Iron wheel in its own frame: axle along x, hub center at (0, 0), outer face towards +x. Studded tread, five claw spokes in
/// relief, a spiked hub.
fn wheel(cfg: &Cfg, r: f64, w: f64) -> Manifold {
    let m = vec![cyl_x(0.0, 0.0, r, -w / 2.0, w / 2.0, 48), cyl_x(0.0, 0.0, r * 0.32, 0.0, w / 2.0 + 1.0, 24)];
    let mut m = vec![diff(&m[0], &[cyl_x(0.0, 0.0, r - 1.5, w / 2.0 - 0.9, w, 40)]), m[1].clone()];
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + 0.2;
        let (c, s) = (a.cos(), a.sin());
        m.push(horn(
            cfg,
            &[
                v(w / 2.0 - 0.5, 0.2 * r * c, 0.2 * r * s),
                v(w / 2.0 - 0.5, 0.55 * r * (a + 0.25).cos(), 0.55 * r * (a + 0.25).sin()),
                v(w / 2.0 - 0.5, (r - 1.2) * c, (r - 1.2) * s),
            ],
            1.15,
            0.85,
            0,
            12,
            1.0,
        ));
    }
    let n = (r * 2.3) as i64;
    for k in 0..n {
        m.push(
            hull_points(&{
                let mut list = Vec::new();
                for x in [-w / 2.0 + 0.3, w / 2.0 - 0.3] {
                    for [y, z] in [[-0.75, r - 0.4], [0.75, r - 0.4], [-0.45, r + 0.75], [0.45, r + 0.75]] {
                        list.push(v(x, y, z));
                    }
                }
                list
            })
            .rotate(360.0 * (k as f64 + 0.5) / n as f64, 0.0, 0.0),
        );
    }
    for t in arange(0.0, 10.0, 1.0).into_iter().map(|x| x * PI).map(|x| x / 5.0) {
        m.push(ball(cfg, w / 2.0 + 0.1, (r - 0.75) * t.cos(), (r - 0.75) * t.sin(), 0.6, [1.0, 1.0, 1.0], 10));
    }
    m.push(spike(cfg, v(w / 2.0 + 0.6, 0.0, 0.0), v(w / 2.0 + 2.4, 0.0, 0.0), 1.0));
    union(&m)
}

/// Valve wheel facing -y on a short stem that starts at y.
fn handwheel(cfg: &Cfg, x: f64, y: f64, z: f64, big_r: f64) -> Manifold {
    let r = cfg.pick(0.45, 0.6);
    let ring = &cyl_y(0.0, 0.0, big_r, -2.4, -2.4 + 2.0 * r, 28) - &cyl_y(0.0, 0.0, big_r - 2.0 * r, -9.0, 9.0, 24);
    union(
        &[
            vec![ring, cyl_y(0.0, 0.0, 0.8, -2.8, 0.4, 14)],
            [0.4_f64, 2.5, 4.6]
                .into_iter()
                .map(|a| rod(v(0.0, -2.4 + r, 0.0), v((big_r - r) * a.cos(), -2.4 + r, (big_r - r) * a.sin()), r, 10))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
    .translate(x, y, z)
}

/// Standing tank on a clawed skirt: riveted bands, a horned dome with a filler cap, a sight gauge and a valve wheel facing the
/// direction `gauge` (degrees from the front).
fn fuel_tank(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64, k: usize, gauge: f64) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[
            [0.0, -0.4],
            [r + 0.6, -0.4],
            [r + 0.6, 1.0],
            [r, 1.6],
            [r, h],
            [r * 0.88, h + r * 0.32],
            [r * 0.55, h + r * 0.56],
            [0.0, h + r * 0.62],
        ],
        0.0,
        0.0,
        0.0,
        48,
    )];
    for z in [h * 0.12 + 1.2, h * 0.5, h - 1.4] {
        m.push(lathe(cfg, &[[0.0, 0.0], [r, 0.0], [r + 0.6, 0.6], [r + 0.6, 1.5], [r, 2.1], [0.0, 2.1]], 0.0, 0.0, z, 48));
        for a in (0..360).step_by(30) {
            m.push(ball(
                cfg,
                polar(0.0, 0.0, r + 0.55, a as f64)[0],
                polar(0.0, 0.0, r + 0.55, a as f64)[1],
                z + 1.05,
                0.62,
                [1.0, 1.0, 1.0],
                10,
            ));
        }
    }
    m.push(lathe(cfg, &[[0.0, 0.0], [1.9, 0.0], [1.9, 1.2], [1.3, 1.8], [0.0, 1.8]], 0.0, 0.0, h + r * 0.55, 20));
    for a in [45.0, 135.0, 225.0, 315.0] {
        m.push(horn(
            cfg,
            &[
                {
                    let pt = polar(0.0, 0.0, r * 0.62, a);
                    v(pt[0], pt[1], h + r * 0.42)
                },
                {
                    let pt = polar(0.0, 0.0, r * 0.95, a);
                    v(pt[0], pt[1], h + r * 0.62)
                },
                {
                    let pt = polar(0.0, 0.0, r * 0.8, a);
                    v(pt[0], pt[1], h + r * 1.1)
                },
            ],
            0.95,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    let mut g = vec![
        handwheel(cfg, 0.0, -r, h * 0.3, 2.5),
        mark(cfg, k, 2.4, -r - 0.9, -r + 1.2, true, None).translate(0.0, 0.0, h * 0.76),
    ];
    if r > 6.0 {
        g.push(bx(3.0, 4.6, -r - 0.2, -r + 3.0, h * 0.2, h * 0.44));
    }
    m.push(turn(&union(&g), 0.0, 0.0, gauge));
    for a in [45.0, 135.0, 225.0, 315.0] {
        m.push(turn(
            &horn(cfg, &[v(0.0, -r + 0.4, 2.0), v(0.0, -r - 1.2, 2.2), v(0.0, -r - 1.7, -0.3)], 1.1, 0.8, 0, 12, 1.0),
            0.0,
            0.0,
            a + gauge,
        ));
    }
    union(&m).translate(x, y, PH)
}

/// Rack of spare pipes along y, 8 mm deep in x, backs together at x = 0: three clawed uprights whose arms rise at 45 degrees, three
/// tiers of pipe; foot at z = 0.
fn pipe_rack(cfg: &Cfg, l: f64, rng: &mut Rng) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    for y in [-l / 2.0 + 2.6, 0.0, l / 2.0 - 2.6] {
        m.extend(
            [
                vec![
                    hull_points(&{
                        let mut list = Vec::new();
                        for b in [-1.1, 1.1] {
                            for [a, z] in [[-5.2, -0.3], [1.2, -0.3], [-5.2, 0.9], [1.2, 0.9], [-1.0, 3.0], [1.2, 3.0]] {
                                list.push(v(a, y + b, z));
                            }
                        }
                        list
                    }),
                    bx(-1.0, 1.2, y - 1.1, y + 1.1, 0.0, 21.0),
                ],
                [4.0, 9.8, 16.2].into_iter().map(|q| ball(cfg, 1.2, y, q, 0.65, [1.0, 1.0, 1.0], 10)).collect::<Vec<_>>(),
                vec![horn(cfg, &[v(0.1, y, 20.4), v(0.6, y, 23.0), v(-0.6, y, 25.2)], 1.1, tip(cfg), 0, 12, 1.0)],
            ]
            .concat(),
        );
        for z in [6.6, 13.0] {
            m.extend([
                hull_points(&{
                    let mut list = Vec::new();
                    for b in [-0.9, 0.9] {
                        for [a, q] in [[0.0, z - 5.6], [0.0, z], [-5.6, z], [-5.6, z - 1.0]] {
                            list.push(v(a, y + b, q));
                        }
                    }
                    list
                }),
                horn(cfg, &[v(-5.2, y, z - 0.6), v(-6.0, y, z + 0.6), v(-5.7, y, z + 2.2)], 0.9, tip(cfg), 0, 12, 1.0),
            ]);
        }
    }
    for (z, rr) in [(0.9, [1.6, 1.6]), (6.6, [1.7, 1.4]), (13.0, [1.45, 1.45])] {
        let mut a = -1.0;
        for (_, r) in rr.into_iter().enumerate() {
            let (y0, y1) = (-l / 2.0 - rng.uniform(-0.6, 0.6), l / 2.0 + rng.uniform(-0.8, 0.5));
            let x = a - r + 0.05;
            a -= 2.0 * r - 0.1;
            m.push(diff(
                &cyl_y(x, z + r - 0.08, r, y0, y1, 20),
                &(if r > 1.5 || !cfg.fdm {
                    [y0, y1]
                        .into_iter()
                        .map(|q| cyl_y(x, z + r - 0.08, r - cfg.pick(0.7, 1.05), q - 1.6, q + 1.6, 16))
                        .collect::<Vec<_>>()
                } else {
                    Vec::new()
                }),
            ));
            for q in [y0 + 1.2, y1 - 1.2] {
                m.push(&cyl_y(x, z + r - 0.08, r + 0.45, q - 0.6, q + 0.6, 20) ^ &bx(-9.0, 1.0, -99.0, 99.0, z - 0.1, 99.0));
            }
        }
    }
    union(&m)
}

/// Overlapping riveted plates on the right flank of the wagon, whose surface runs from (x, z0) to (x1, z1); mirror for the left.
fn armor(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64, z1: f64, x1: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    let l = (y1 - y0) / n as f64;
    for i in 0..n {
        let (a, b) = (y0 + i as f64 * l - 0.25, y0 + (i as f64 + 1.0) * l + 0.45);
        // each plate laps over the next one behind it
        let (t0, t1) = (0.55, 1.15);
        let dz = rng.uniform(-0.5, 0.4);
        m.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for [y, t] in [[a, t1], [b, t0]] {
                        for [q, z] in [[x, z0 + dz], [x1, z1 - 0.3]] {
                            list.push(v(q + t, y, z));
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for y in [a, b] {
                        for [q, z] in [[x, z0 + dz], [x1, z1 - 0.3]] {
                            list.push(v(q - 1.0, y, z));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ));
        for f in [0.16, 0.84] {
            for g in [0.18, 0.8] {
                let y = a + (b - a) * f;
                m.push(ball(cfg, x + (x1 - x) * g + t1 - (t1 - t0) * f, y, z0 + (z1 - z0) * g, 0.62, [1.0, 1.0, 1.0], 10));
            }
        }
        let (y, z) = ((a + b) / 2.0, (z0 + z1) / 2.0);
        m.push(spike(cfg, v((x + x1) / 2.0 + 0.7, y, z), v((x + x1) / 2.0 + 3.1, y, z - 0.2), 0.95));
    }
    union(&m)
}

/// Armored war wagon, nose to -y, 32 x 49 mm over the spikes, wheels on z = 0: a horned skull for a ram, plated casemate over
/// the wheels, turret with a flame cannon, an open engine bay behind it with two exhausts, a door and steps at the back.
fn war_wagon(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // hull between the wheels
    let c = vec![
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for y in [-18.0, 19.0] {
                    for [a, z] in [[5.4, 3.2], [8.2, 6.0], [8.2, 15.0]] {
                        list.push(v(s * a, y, z));
                    }
                }
            }
            list
        }),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [y, a, z] in [
                    [-17.4, 8.0, 13.4],
                    [18.6, 8.0, 13.4],
                    [-18.6, 12.0, 17.4],
                    [19.6, 12.0, 17.4],
                    [-13.4, 10.4, 23.4],
                    [19.6, 10.4, 23.4],
                ] {
                    list.push(v(s * a, y, z));
                }
            }
            list
        }),
    ];
    let bay = bx(-6.0, 6.0, 8.6, 17.4, 14.6, 30.0);
    let mut m = vec![diff(&union(&c), &[bay])];
    // wheels on their axles
    for [y, r] in [[-11.0, 6.4], [12.0, 7.2]] {
        m.push(cyl_x(y, r, 1.5, -XT, XT, 16));
        for s in [-1.0, 1.0] {
            m.push(wheel(cfg, r, 4.4).scale(s, 1.0, 1.0).translate(s * XT, y, r));
        }
    }
    // flanks, glacis, mudguards
    for s in [-1.0, 1.0] {
        m.push(armor(cfg, 12.0, -17.6, 19.4, 17.0, 23.4, 10.4, rng, 4).scale(s, 1.0, 1.0));
        m.push(hull_points(&{
            let mut list = Vec::new();
            for y in [-18.4, 19.4] {
                for [a, z] in [[8.0, 14.4], [12.2, 16.0], [12.9, 17.0], [12.9, 17.9], [8.0, 17.9]] {
                    list.push(v(s * a, y, z));
                }
            }
            list
        }));
        for y in [-2.6, 0.5, 3.6] {
            m.push(ball(cfg, s * 8.2, y, 9.6, 0.7, [1.0, 1.0, 1.0], 10));
        }
        m.push(
            mark(cfg, if s > 0.0 { 2 } else { 0 }, 2.3, -0.9, 0.5, true, None)
                .rotate(0.0, 0.0, 90.0)
                .translate(8.2, 0.5, 9.8)
                .scale(s, 1.0, 1.0),
        );
    }
    let gl = |f: f64, t: f64| [-18.6 + 5.2 * f - t * 0.76, 17.4 + 6.0 * f + t * 0.65];
    // glacis plates and a vision slit
    for [a, b] in [[-10.6, -3.7], [-3.4, 3.4], [3.7, 10.6]] {
        let k = |q: f64, f: f64| q * (1.0 - 0.1 * f);
        m.push(hull_points(&{
            let mut list = Vec::new();
            for q in [a, b] {
                for f in [0.02, 0.96] {
                    for t in [-0.6, 0.75] {
                        list.push({
                            let pt = gl(f, t);
                            v(k(q, f), pt[0], pt[1])
                        });
                    }
                }
            }
            list
        }));
        for q in [a + 0.9, b - 0.9] {
            for f in [0.14, 0.86] {
                m.push(ball(cfg, k(q, f), gl(f, 0.8)[0], gl(f, 0.8)[1], 0.6, [1.0, 1.0, 1.0], 10));
            }
        }
    }
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [f, t] in [[0.4, 0.5], [0.66, 0.5], [0.46, 1.5], [0.6, 1.5]] {
                list.push({
                    let pt = gl(f, t);
                    v(s * 2.6, pt[0], pt[1])
                });
            }
        }
        list
    }));
    // ram: a great skull with horns, on a wedge of plates with tusks
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [a, y, z] in [
                [8.0, -17.0, 3.4],
                [8.0, -17.0, 14.0],
                [6.4, -20.4, 4.4],
                [6.4, -20.4, 13.0],
                [3.0, -22.4, 5.4],
                [3.0, -22.4, 12.0],
            ] {
                list.push(v(s * a, y, z));
            }
        }
        list
    }));
    m.push(horned_skull(cfg, 0.0, -20.8, 5.6, 3.5, 0.0, false));
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * 2.4, -21.0, 11.6), v(s * 5.4, -22.0, 12.6), v(s * 7.4, -23.8, 12.2), v(s * 7.8, -26.0, 13.8)],
            1.5,
            tip(cfg),
            4,
            14,
            1.0,
        ));
    }
    for s in [-1.0, 1.0] {
        for a in [2.0, 5.2] {
            m.push(horn(
                cfg,
                &[v(s * a, -20.0 + 0.3 * a, 4.4), v(s * a, -23.0 + 0.3 * a, 3.6), v(s * a, -25.0 + 0.3 * a, 5.6)],
                1.2,
                tip(cfg),
                0,
                12,
                1.0,
            ));
        }
    }
    // turret and flame cannon
    let zt = 23.2;
    let o = |r0: f64, r1: f64, za: f64, zb: f64| cylinder(zb - za, r0, r1, 8).rotate(0.0, 0.0, 22.5).translate(0.0, -2.4, za);
    m.extend([
        o(7.6, 7.6, zt - 0.3, zt + 0.9),
        o(6.9, 6.1, zt + 0.89, zt + 6.0),
        o(6.1, 6.7, zt + 5.99, zt + 6.6),
        o(6.7, 6.7, zt + 6.59, zt + 7.5),
        o(3.4, 2.8, zt + 7.4, zt + 8.6),
    ]);
    for k in 0..8 {
        m.push(ball(
            cfg,
            polar(0.0, -2.4, 7.1, 45.0 * k as f64 + 22.5)[0],
            polar(0.0, -2.4, 7.1, 45.0 * k as f64 + 22.5)[1],
            zt + 0.9,
            0.65,
            [1.0, 1.0, 1.0],
            10,
        ));
    }
    for a in [112.5, 157.5, 202.5, 247.5] {
        m.push(horn(
            cfg,
            &[
                {
                    let pt = polar(0.0, -2.4, 6.0, a);
                    v(pt[0], pt[1], zt + 7.0)
                },
                {
                    let pt = polar(0.0, -2.4, 6.6, a);
                    v(pt[0], pt[1], zt + 8.8)
                },
                {
                    let pt = polar(0.0, -2.4, 5.8, a);
                    v(pt[0], pt[1], zt + 11.0)
                },
            ],
            1.0,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    for a in [45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        m.push(turn(
            &union(&[
                bx(-1.8, 1.8, -6.9, -5.4, zt + 2.6, zt + 4.0),
                ball(cfg, -1.9, -6.3, zt + 1.8, 0.6, [1.0, 1.0, 1.0], 10),
                ball(cfg, 1.9, -6.3, zt + 1.8, 0.6, [1.0, 1.0, 1.0], 10),
            ]),
            0.0,
            -2.4,
            a,
        ));
    }
    m.extend([
        rod(v(0.0, -6.0, zt + 3.6), v(0.0, -14.4, zt + 4.4), 1.7, 20),
        disc(v(0.0, -10.0, zt + 4.0), v(0.0, -8.4, 0.8), 2.3, 1.2),
        disc(v(0.0, -8.6, zt + 3.85), v(0.0, -8.4, 0.8), 2.3, 1.2),
    ]);
    // muzzle: gaping jaws
    let mut mz = vec![
        hull(&[
            ball(cfg, 0.0, -14.0, zt + 4.4, 1.9, [1.0, 1.0, 1.0], 16),
            ball(cfg, 0.0, -17.0, zt + 5.5, 1.5, [1.0, 1.0, 1.0], 16),
        ]),
        hull(&[
            ball(cfg, 0.0, -14.0, zt + 3.6, 1.5, [1.0, 1.0, 1.0], 16),
            ball(cfg, 0.0, -16.6, zt + 2.7, 1.0, [1.0, 1.0, 1.0], 14),
        ]),
    ];
    for s in [-1.0, 1.0] {
        mz.push(horn(
            cfg,
            &[v(s * 1.3, -13.6, zt + 5.6), v(s * 2.4, -12.6, zt + 6.8), v(s * 2.2, -11.0, zt + 7.8)],
            0.8,
            tip(cfg),
            0,
            10,
            1.0,
        ));
    }
    for s in [-1.0, 1.0] {
        mz.push(fang(cfg, s * 0.75, -17.0, zt + 4.5, 1.5, 0.6, [0.0, 0.0], false));
    }
    m.extend(mz);
    // engine bay: ragged rim, pipes, two exhausts with flames
    // deck: rivets along the edge, louvers beside the turret and a hatch
    for s in [-1.0, 1.0] {
        for y in [-11.8, -7.6, 7.6, 11.0] {
            m.push(ball(cfg, s * 9.5, y, 23.4, 0.62, [1.0, 1.0, 1.0], 10));
        }
    }
    for q in [-6.4, -3.2, 3.2, 6.4] {
        m.push(ball(cfg, q, -12.2, 23.4, 0.62, [1.0, 1.0, 1.0], 10));
    }
    for s in [-1.0, 1.0] {
        for y in [4.9, 6.6] {
            m.push(hull_points(&{
                let mut list = Vec::new();
                for a in [7.2, 9.6] {
                    for [b, z] in [[-0.7, 23.2], [0.7, 23.2], [0.55, 24.3], [-0.1, 24.3]] {
                        list.push(v(s * a, y + b, z));
                    }
                }
                list
            }));
        }
    }
    for y in [8.2, 17.8] {
        m.push(bx(-6.9, 6.9, y - 0.5, y + 0.5, 22.6, 24.4));
    }
    for s in [-1.0, 1.0] {
        m.push(bx(s * 6.4 - 0.5, s * 6.4 + 0.5, 7.8, 18.2, 22.6, 24.4));
    }
    for s in [-1.0, 1.0] {
        for y in [8.2, 11.4, 14.6, 17.8] {
            m.push(ball(cfg, s * 6.4, y, 24.3, 0.7, [1.0, 1.0, 1.0], 10));
        }
    }
    for y in [10.4, 13.0, 15.6] {
        m.push(cyl_x(y, 15.0, 1.2, -6.1, 6.1, 16));
    }
    for q in [-3.4, 0.0, 3.4] {
        for y in [10.4, 13.0, 15.6] {
            m.push(ball(cfg, q, y, 16.0, 0.75, [1.0, 1.0, 1.0], 10));
        }
    }
    for s in [-1.0, 1.0] {
        m.extend([
            pipe(cfg, &[v(s * 8.6, 16.6, 22.8), v(s * 8.6, 16.6, 27.4), v(s * 8.9, 18.0, 31.0)], 1.35, 4.0),
            flame(cfg, s * 8.9, 18.2, 31.4, 3.6, 1.1, rng, 4),
        ]);
    }
    // back: two riveted plates with lamps over a door between straps, two steps
    for s in [-1.0, 1.0] {
        m.push(hull_points(&{
            let mut list = Vec::new();
            for [a, z] in [[0.5, 17.6], [11.0, 17.6], [0.5, 22.6], [9.8, 22.6]] {
                for y in [19.0, 20.5] {
                    list.push(v(s * a, y, z));
                }
            }
            list
        }));
        for [a, z] in [[1.5, 18.5], [9.6, 18.5], [1.5, 21.7], [8.8, 21.7]] {
            m.push(ball(cfg, s * a, 20.5, z, 0.62, [1.0, 1.0, 1.0], 10));
        }
        m.push(lathe(
            cfg,
            &[[0.0, 0.0], [1.1, 0.0], [1.1, 0.7], [0.8, 1.0], [0.8, 2.2], [1.1, 2.5], [1.1, 3.1], [0.5, 3.8], [0.0, 3.8]],
            s * 5.4,
            21.2,
            18.2,
            16,
        ));
    }
    m.extend([
        pointed_shape(cfg, 0.0, 6.4, 7.0, 11.6, -20.4, -18.6, 1.0, None).rotate(0.0, 0.0, 180.0),
        diff(
            &pointed_shape(cfg, 0.0, 7.0, 6.0, 10.6, -21.0, -18.6, 0.0, None),
            &(if !cfg.fdm { vec![bx(-0.17, 0.17, -30.0, -20.6, 0.0, 40.0)] } else { Vec::new() }),
        )
        .rotate(0.0, 0.0, 180.0),
    ]);
    for z in [9.0, 13.4] {
        m.push(bx(-3.0, 3.0, 20.0, 21.6, z, z + 1.0));
    }
    m.push(ball(cfg, 1.7, 21.2, 11.8, 0.75, [1.0, 1.0, 1.0], 10));
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [y, z] in [[18.6, 5.8], [22.6, 5.8], [18.6, 3.4], [20.6, 3.8]] {
                list.push(v(s * 3.4, y, z));
            }
        }
        list
    }));
    &union(&m) ^ &bx(-40.0, 40.0, -40.0, 40.0, 0.12, 99.0)
}
