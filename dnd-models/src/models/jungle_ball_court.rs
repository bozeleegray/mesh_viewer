//! Ball Court (#124), 3x2, one piece. Alley along X between two bench-and-slope walls; spectator steps at +X.
//!
//! Detail pass (#2567): somebody has put the ball through the ring at last, and the ball was an armadillo. It has uncurled
//! halfway and is stuck. A monkey on the wall hauls at its tail, another one in the player's helmet and hip yoke pushes at
//! its snout from the bench. The spare ball, a second armadillo, tiptoes off the court, and a sloth in the front row has
//! slept through it all.
use crate::geom::{rot, v, M3, V3};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    broadleaf, cornice, course_joints, fern, flags, jaguar_mask, jungle_plate, litter, root, serpent_band, step_fret, sun_disk,
    vine, Surface,
};
use crate::kits::jungle_beasts::{monkey_head, sloth_head};
use crate::kits::place::Local;
use crate::kits::underdark::{ball, filled, polar, Area, PH};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, hull_points, solid, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 124;
    let mut rng = Rng::new(seed as u64);
    // wall ends
    let (xa, xb) = (-30.0, 24.0);
    // alley half width (alley 26 mm), outer face (reliefs stay on the plate)
    let (ya, yo) = (13.0, 23.8);
    // bench top, slope top, wall top
    let (zb, zs, zt) = (PH + 4.5, PH + 12.0, PH + 26.0);
    // slope foot, upper wall face
    let (ys, yu) = (15.5, 20.0);
    let plate = jungle_plate(cfg, 3.0, 2.0, seed, &[Area::Rect([-37.9, 37.9, -24.0, 24.0])], Vec::new(), 0.8, 0.2, &[], 0.3);
    // +Y wall, mirrored for -Y
    let w = vec![
        bx(xa, xb, ya, yo, PH - 0.3, zb),
        hull_points(
            &[xa, xb]
                .into_iter()
                .flat_map(|x| [[ys, zb - 0.01], [yo, zb - 0.01], [yu, zs], [yo, zs]].into_iter().map(move |[y, z]| v(x, y, z)))
                .collect::<Vec<_>>(),
        ),
        bx(xa, xb, yu, yo, zs - 0.01, zt),
    ];
    let cor = hull_points(
        &[xa, xb]
            .into_iter()
            .flat_map(|x| {
                [[yu, zt - 3.6], [yu - 1.0, zt - 2.6], [yu - 1.0, zt], [yo, zt], [yo, zt - 3.6]]
                    .into_iter()
                    .map(move |[y, z]| v(x, y, z))
            })
            .collect::<Vec<_>>(),
    );
    let (rb, ru, rs) = ([xa, xb, ya, yo], [xa, xb, yu, yo], [xa, xb, ys, yo]);
    let l = xb - xa;
    let cut = vec![
        on_side(&course_joints(cfg, l, zb + 0.01, zs, &mut rng, 99.0, 7.0, 0.35, (yu - ys) / (zs - zb)), "front", rs),
        on_side(&course_joints(cfg, l, zs, zt - 3.6, &mut rng, 4.6, 8.0, 0.35, 0.0), "front", ru),
        on_side(&course_joints(cfg, l, PH, zt, &mut rng, 4.6, 8.0, 0.35, 0.0), "back", rb),
        on_side(&course_joints(cfg, yo - ya, PH, zb, &mut rng, 4.5, 6.0, 0.35, 0.0), "left", rb),
        on_side(&course_joints(cfg, yo - yu, zs, zt, &mut rng, 4.6, 6.0, 0.35, 0.0), "left", ru),
        flags(cfg, xa + 0.6, xb - 0.6, yu + 0.6, yo - 0.6, zt, &mut rng, 5.0, 0.4),
    ];
    let wall = diff(&union(&[w, vec![cor]].concat()), &cut);
    // stone ring on the upper wall
    let (xr, zr) = ((xa + xb) / 2.0, PH + 19.0);
    let yr = yu - 4.6;
    let ring = &cyl_x(yr, zr, 4.2, xr - 1.1, xr + 1.1, cfg.seg(48)) - &cyl_x(yr, zr, 2.3, xr - 2.0, xr + 2.0, cfg.seg(40));
    let ring = union(
        &[
            vec![ring.clone()],
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|q| {
                    (0..360).step_by(45).map(move |a| {
                        let p = polar(yr, zr, 3.25, a as f64);
                        ball(cfg, xr + q * 1.1, p[0], p[1], cfg.pick(0.55, 0.7), [1.0, 1.0, 1.0], 10)
                    })
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let ten = vec![
        bx(xr - 1.1, xr + 1.1, yr + 3.4, yu + 0.5, zr - 2.2, zr + 2.2),
        hull_points(
            &[xr - 1.1, xr + 1.1]
                .into_iter()
                .flat_map(|x| {
                    [[yu + 0.3, zr - 10.0], [yu + 0.3, zr - 2.0], [yr + 0.4, zr - 3.6]].into_iter().map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ];
    let mut det = [vec![ring], ten].concat();
    det.extend(
        [v(xa + 3.0, xr - 6.0, 1.0), v(xr + 6.0, xb - 3.0, -1.0)]
            .into_iter()
            .map(|V3([a, b, f])| on_side(&serpent_band(cfg, a, b, zr, 4.2, -0.9, 0.4, f), "front", [0.0, 0.0, yu, yo])),
    );
    det.extend(arange(xa + 4.0, xb - 3.0, 6.0).into_iter().enumerate().map(|(k, u)| {
        on_side(
            &step_fret(cfg, u, zb / 2.0 + PH / 2.0, cfg.pick(1.4, 1.6), -0.7, 0.4, if k % 2 != 0 { 1.0 } else { -1.0 }),
            "front",
            [0.0, 0.0, ya, yo],
        )
    }));
    det.extend(arange(xa + 3.0, xb - 2.0, 4.5).into_iter().enumerate().map(|(k, u)| {
        on_side(
            &step_fret(cfg, u, zt - 1.4, cfg.pick(1.15, 1.35), -1.7, -0.6, if k % 2 != 0 { 1.0 } else { -1.0 }),
            "front",
            [0.0, 0.0, yu, yo],
        )
    }));
    det.extend([
        on_side(&step_fret(cfg, 0.0, zt - 7.0, 1.5, -0.7, 0.4, 1.0), "left", ru),
        on_side(&step_fret(cfg, 0.0, zb / 2.0 + PH / 2.0, 1.4, -0.7, 0.4, -1.0), "left", rb),
    ]);
    let wall = union(&[vec![wall.clone()], det].concat());
    let walls = union(&[wall.clone(), wall.mirror([0.0, 1.0, 0.0])]);
    // spectator steps across the +X end, up to the wall tops
    // back of the steps, inside the plate edge
    let xe = 35.6;
    let (n, dx) = (4, (xe - xb) / 4.0);
    let dz = (zt - PH) / n as f64;
    let mut steps = Vec::new();
    for k in 0..n {
        let r = [xb + k as f64 * dx, xe, -yo, yo];
        let (z0, z1) = (PH + k as f64 * dz, PH + (k + 1) as f64 * dz);
        let b = bx(r[0], r[1], r[2], r[3], z0 - 0.3, z1);
        let c = vec![
            on_side(&course_joints(cfg, 2.0 * yo, z0, z1 - 2.4, &mut rng, 3.4, 7.0, 0.35, 0.0), "left", r),
            flags(cfg, r[0] + 0.6, r[0] + dx - 0.6, -yo + 0.6, yo - 0.6, z1, &mut rng, 6.0, 0.4),
        ];
        steps.push(diff(&b, &c));
        steps.push(on_side(&cornice(2.0 * yo, z1 - 1.6, 0.6, 1.6, false), "left", r));
        steps.extend(
            arange(-yo + 3.0, yo - 2.0, 4.0)
                .into_iter()
                .map(|u| on_side(&cyl_y(u, z1 - 0.8, cfg.pick(0.55, 0.65), -1.0, -0.4, 12), "left", r)),
        );
    }
    let rs = [xb, xe, -yo, yo];
    let steps = diff(
        &union(&steps),
        &[
            ["back", "front"]
                .into_iter()
                .map(|s| on_side(&course_joints(cfg, xe - xb, PH, zt, &mut rng, 99.0, 6.5, 0.35, 0.0), s, rs))
                .collect::<Vec<_>>(),
            vec![on_side(&course_joints(cfg, 2.0 * yo, PH, zt - 1.6, &mut rng, 4.6, 8.0, 0.35, 0.0), "right", rs)],
        ]
        .concat(),
    );
    let steps = union(
        &[
            vec![
                steps.clone(),
                on_side(&sun_disk(cfg, 0.0, PH + 14.0, 6.4, -1.1, 0.4, 16), "right", rs),
                on_side(&cornice(2.0 * yo, zt - 1.6, 0.6, 1.6, false), "right", rs),
            ],
            [-14.0, 14.0]
                .into_iter()
                .map(|u| on_side(&jaguar_mask(cfg, u, PH + 14.6, 3.6, -1.4, 0.4), "right", rs))
                .collect::<Vec<_>>(),
            [v(-22.0, -3.0, 1.0), v(3.0, 22.0, -1.0)]
                .into_iter()
                .map(|V3([a, b, f])| on_side(&serpent_band(cfg, a, b, PH + 5.0, 4.2, -0.9, 0.4, f), "right", rs))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let m = union(&[plate, walls, steps]);
    // floor: flags, three marker stones on the axis
    let mk = vec![(-20.0, "jaguar"), (xr, "sun"), (14.0, "jaguar")];
    let disc = mk.iter().copied().map(|(x, _)| cyl(x, 0.0, PH - 0.6, 5.4, 1.0, cfg.seg(48))).collect::<Vec<_>>();
    let fl = &flags(cfg, -37.4, xb - 0.4, -ya + 0.4, ya - 0.4, PH, &mut rng, 6.5, 0.4)
        - &union(&mk.iter().copied().map(|(x, _)| cyl(x, 0.0, 0.0, 6.0, 9.0, 40)).collect::<Vec<_>>());
    let fl2 = &flags(cfg, -37.4, xa - 0.4, -yo + 0.4, -ya, PH, &mut rng, 6.0, 0.4)
        + &flags(cfg, -37.4, xa - 0.4, ya, yo - 0.4, PH, &mut rng, 6.0, 0.4);
    let m = diff(&m, &[fl, fl2]);
    let mut mark = Vec::new();
    for (x, kind) in mk.iter().copied() {
        let rim = &cyl(x, 0.0, PH - 0.3, 5.4, 0.9, cfg.seg(48)) - &cyl(x, 0.0, PH + 0.3, 4.4, 1.0, cfg.seg(48));
        if kind == "sun" {
            mark.extend([rim.clone(), flat(&sun_disk(cfg, 0.0, 0.0, 4.0, -0.5, 0.5, 16), x, 0.0, PH + 0.1)]);
        } else {
            mark.extend([
                rim,
                flat(&jaguar_mask(cfg, 0.0, 0.0, 2.2, -0.4, 0.4), x, 0.0, PH + 0.2),
                cyl(x, 0.0, PH - 0.3, 4.6, 0.6, 40),
            ]);
        }
    }
    let m = union(&[vec![m.clone()], disc, mark].concat());
    let sf = Surface::new(&m);
    let gr = vec![
        vine(
            cfg,
            &sf,
            &[[-26.0, PH + 1.0], [-23.0, PH + 8.0], [-25.0, PH + 15.0], [-21.0, PH + 24.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[10.0, PH + 1.0], [13.0, PH + 9.0], [9.0, PH + 17.0], [12.0, PH + 25.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[-14.0, PH + 1.0], [-17.0, PH + 9.0], [-13.0, PH + 18.0], [-16.0, PH + 25.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sf, &[[18.0, PH + 1.0], [15.0, PH + 10.0], [19.0, PH + 18.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(
            cfg,
            &sf,
            &[[-4.0, PH + 0.5], [-1.0, PH + 9.0], [-5.0, PH + 17.0], [-2.0, PH + 26.0]],
            Some(180.0),
            1.8,
            0.9,
            1.8,
            0.25,
        ),
        root(cfg, &sf, &[[6.0, PH + 0.5], [3.0, PH + 10.0], [7.0, PH + 20.0]], Some(0.0), 1.7, 0.9, 1.8, 0.25),
        vine(cfg, &sf, &[[-23.0, PH + 1.0], [-21.0, PH + 9.0], [-24.0, PH + 16.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[18.0, PH + 1.0], [16.0, PH + 7.0], [19.0, PH + 12.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        root(cfg, &sf, &[[28.0, 30.0], [29.0, 20.0], [31.0, 10.0], [30.0, 0.0]], None, 1.6, 0.9, 1.8, 0.25),
        vine(cfg, &sf, &[[26.0, -20.0], [30.0, -14.0], [33.0, -6.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sf, &[[-27.0, 22.6], [-20.0, 21.4], [-12.0, 23.2], [-6.0, 22.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sf, &[[4.0, -22.0], [10.0, -23.2], [17.0, -21.4]], &mut rng, None, 2, 3.0, 1.6),
        vine(
            cfg,
            &sf,
            &[[-26.0, PH + 1.0], [-23.0, PH + 9.0], [-25.6, PH + 17.0], [-22.0, PH + 25.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[14.0, PH + 1.0], [17.0, PH + 10.0], [13.0, PH + 19.0], [16.0, PH + 25.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sf,
            &[[-2.0, PH + 0.5], [1.0, PH + 10.0], [-2.0, PH + 19.0], [1.0, PH + 26.0]],
            Some(90.0),
            1.8,
            0.9,
            1.8,
            0.25,
        ),
        fern(cfg, -34.0, 20.0, PH + 0.2, 3.8, &mut rng, 8),
        broadleaf(cfg, -34.0, -20.0, PH + 0.2, 3.8, &mut rng, 5, 52.0),
        broadleaf(cfg, -33.6, -14.8, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        broadleaf(cfg, -33.8, 14.6, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        litter(
            cfg,
            &sf,
            &[[-36.4, -31.0, -22.6, 22.6], [-29.0, xb - 1.0, -12.6, -10.6], [-29.0, xb - 1.0, 10.6, 12.6]],
            22,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    // the back ring with the armadillo in it: its head points to the open end of the court
    let stuck = Local::new(v(xr, yr, zr), rot(0.0, 0.0, -90.0), 1.0);
    let scene = [
        stuck_ball(cfg, &stuck),
        hauler(cfg, &Local::new(v(xr + 7.6, yu + 1.3, zt), M3::ID, 1.0), &stuck),
        pusher(cfg, &Local::new(v(xr - 13.2, (ya + ys) / 2.0, zb), rot(0.0, 0.0, 90.0), 1.0), &stuck),
        spare_ball(cfg, &Local::new(v(-28.0, -7.5, PH + 3.4), rot(0.0, 0.0, -90.0), 1.0)),
        sleeper(cfg, &Local::new(v(xb + 1.4, -5.5, PH + dz), rot(0.0, 0.0, -90.0), 1.0)),
    ]
    .iter()
    .map(|o| solid(Field::from_ops(o, cfg.vox(0.1), 0.6)))
    .collect::<Vec<_>>();
    filled(vec![("court", &union(&[vec![m], gr, scene].concat()) ^ &bx(-38.0, 38.0, -25.3, 25.3, 0.0, 200.0))])
}

/// Face-local relief (outward -Y) laid flat on a floor, facing up, its face plane at height z.
fn flat(m: &Manifold, x: f64, y: f64, z: f64) -> Manifold {
    m.rotate(-90.0, 0.0, 0.0).translate(x, y, z)
}

// ---------------------------------------------------------------- the armadillos
/// Armor of an armadillo round the Y axis of k: an ellipsoid about [0, y, 0] with the radii r (across) and l (along).
struct Shell {
    y: f64,
    r: f64,
    l: f64,
}

impl Shell {
    /// Radius of the armor at y.
    fn at(&self, y: f64) -> f64 {
        self.r * (1.0 - ((y - self.y) / self.l).powi(2)).max(0.0).sqrt()
    }

    /// The armor with raised hoops at `bands` and rows of pitted plates at `plates`.
    fn ops(&self, cfg: &Cfg, k: &Local, bands: &[f64], plates: &[f64]) -> Vec<Op> {
        let mut o = vec![add(k.ell([0.0, self.y, 0.0], [self.r, self.l, self.r]), 0.3)];
        for &y in bands {
            o.push(add(Ring(k.p(0.0, y, 0.0), k.dir(0.0, 1.0, 0.0), self.at(y) - 0.1, cfg.pick(0.34, 0.5)), 0.04));
        }
        if !cfg.fdm {
            for (i, &y) in plates.iter().enumerate() {
                let r = self.at(y);
                let step = 0.8 / r;
                let n = (1.75 / step) as i64;
                for j in -n..=n {
                    let (s, c) = ((j as f64 + 0.5 * (i % 2) as f64) * step).sin_cos();
                    o.push(sub(k.sphere([(r + 0.04) * s, y, (r + 0.04) * c], 0.2), 0.03));
                }
            }
        }
        o
    }
}

/// Head of an armadillo in the frame h: long snout toward -Y, a plate on the brow, tall ears, eyes wide open.
fn armadillo_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.1, 1.3, 1.05]), 0.3),
        add(h.cone([0.0, -0.7, -0.2], [0.0, -2.3, -0.55], 0.78, 0.52), 0.25),
        add(h.ell([0.0, -0.15, 0.55], [0.95, 1.25, 0.65]), 0.06),
        // mouth, a little open
        sub(h.vine(&[[-0.75, -1.4, -0.75], [-0.45, -2.45, -0.85], [0.0, -2.9, -0.8], [0.45, -2.45, -0.85], [0.75, -1.4, -0.75]], &[cfg.pick(0.13, 0.2); 5]), 0.03),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell_r([0.72 * s, 0.6, 1.5], [0.48, cfg.pick(0.34, 0.5), 1.05], rot(-14.0, 16.0 * s, 0.0)), 0.08));
        o.push(add(h.sphere([0.82 * s, -0.85, 0.22], cfg.pick(0.36, 0.45)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.05 * s, -1.12, 0.26], 0.13), 0.02));
            o.push(sub(h.ell_r([0.76 * s, 0.24, 1.6], [0.24, 0.16, 0.65], rot(-14.0, 16.0 * s, 0.0)), 0.03));
            o.push(sub(h.sphere([0.2 * s, -2.8, -0.45], 0.11), 0.02));
        }
    }
    o
}

/// Leg of an armadillo through three points of the frame k, with claws from its end along `toe`.
fn armadillo_leg(cfg: &Cfg, k: &Local, pts: [[f64; 3]; 3], toe: [f64; 3]) -> Vec<Op> {
    let mut o = vec![add(k.vine(&pts, &[0.95, 0.72, 0.6]), 0.15)];
    let (paw, t) = (k.at(V3(pts[2])), k.dir(toe[0], toe[1], toe[2]));
    let side = k.dir(1.0, 0.0, 0.0).perp(t);
    let claw = cfg.r_feature(0.3);
    for d in cfg.choose(vec![-0.42, 0.0, 0.42], vec![-0.35, 0.35]) {
        o.push(add(Cone(paw + side * d, paw + side * (1.3 * d) + t * 1.05, claw + 0.05, claw), 0.04));
    }
    o
}

/// The armadillo in the ring, whose middle is the origin of k and whose hole runs along Y. +x is the side of the alley.
fn stuck_ball(cfg: &Cfg, k: &Local) -> Vec<Op> {
    // the waist fills the hole, and bulges on both sides of it
    let mut o = vec![add(k.cone([0.0, -1.6, 0.0], [0.0, 1.6, 0.0], 2.42, 2.42), 0.0)];
    for y in [-1.45, 1.45] {
        o.push(add(Ring(k.p(0.0, y, 0.0), k.dir(0.0, 1.0, 0.0), 2.05, 0.62), 0.1));
    }
    o.extend(Shell { y: -2.8, r: 2.6, l: 2.9 }.ops(cfg, k, &[-2.3, -3.1, -4.6], &[-3.6, -4.15]));
    o.extend(Shell { y: 3.0, r: 2.75, l: 2.8 }.ops(cfg, k, &[2.3], &[2.95, 3.55, 4.15, 4.7]));
    // soft belly below the armor
    o.push(add(k.ell([0.0, -3.0, -1.1], [1.75, 2.1, 1.75]), 0.15));
    o.push(add(k.ell([0.0, 3.2, -1.1], [1.85, 2.0, 1.85]), 0.15));
    for s in [-1.0, 1.0] {
        // the forepaws push against the ring, the hind legs kick
        o.extend(armadillo_leg(cfg, k, [[1.5 * s, -3.8, -1.3], [2.9 * s, -3.7, -1.7], [2.85 * s, -1.6, -1.6]], [0.5 * s, 0.15, -1.0]));
        o.extend(armadillo_leg(cfg, k, [[1.4 * s, 3.9, -1.4], [1.9 * s, 4.9, -2.7], [1.9 * s, 6.3, -2.6 - 0.5 * s]], [0.0, 1.0, 0.3]));
    }
    o.push(add(k.cone([0.0, -4.7, 0.0], [0.0, -6.0, 0.1], 1.35, 1.05), 0.2));
    o.extend(armadillo_head(cfg, &Local::new(k.p(0.0, -6.2, 0.2), k.r, 1.0)));
    // the tail, pulled up to the top of the wall
    let line = TAIL.map(|[x, y, z]| k.p(x, y, z));
    let radii = [0.95, 0.8, 0.68, 0.6, 0.55, 0.5];
    o.push(add(k.vine(&TAIL, &radii), 0.2));
    if !cfg.fdm {
        for i in 1..3 {
            o.push(add(Ring(line[i], (line[i + 1] - line[i - 1]).unit(), radii[i], 0.2), 0.04));
        }
    }
    o
}

/// Tail of the armadillo in the ring; the monkey holds it at the points `GRIPS`.
const TAIL: [[f64; 3]; 6] = [[0.0, 5.2, 0.5], [-0.1, 6.6, 1.6], [-0.6, 7.5, 3.8], [-1.3, 7.6, 6.4], [-1.9, 7.55, 7.6], [-2.0, 7.9, 8.8]];
const GRIPS: [usize; 2] = [3, 4];

/// The second armadillo, on the tips of its claws, one forepaw raised. k is the middle of its body, 3.4 mm above the floor;
/// it looks back at the ring.
fn spare_ball(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = Shell { y: 0.0, r: 2.6, l: 4.0 }.ops(
        cfg,
        k,
        &[-2.9, -0.9, 0.0, 0.9],
        &[-2.35, -1.75, 1.6, 2.2, 2.8, 3.3],
    );
    o.push(add(k.ell([0.0, 0.0, -1.0], [1.8, 3.1, 1.9]), 0.15));
    let down = [0.0, -0.35, -1.0];
    for (s, pts, toe) in [
        (1.0, [[1.4, -2.3, -1.2], [1.8, -2.5, -2.2], [1.7, -2.9, -2.75]], down),
        (-1.0, [[-1.4, -2.4, -1.2], [-1.8, -4.1, -1.7], [-1.7, -4.9, -1.1]], [0.0, -0.6, -1.0]),
        (1.0, [[1.4, 2.2, -1.2], [1.9, 1.7, -2.1], [1.75, 1.4, -2.75]], down),
        (-1.0, [[-1.4, 2.3, -1.2], [-1.9, 2.9, -2.1], [-1.75, 3.1, -2.75]], down),
    ] {
        o.push(add(k.ell([1.5 * s, pts[0][1], -1.1], [1.0, 1.2, 1.1]), 0.2));
        o.extend(armadillo_leg(cfg, k, pts, toe));
    }
    o.push(add(k.cone([0.0, -3.0, 0.3], [-0.2, -4.7, 1.0], 1.4, 1.05), 0.25));
    o.extend(armadillo_head(cfg, &Local::new(k.p(-0.3, -5.0, 1.2), k.r * rot(-6.0, 0.0, -78.0), 1.0)));
    // the tail trails on the floor
    let tip = cfg.r_haft(0.45);
    o.push(add(k.vine(&[[0.0, 3.5, -0.3], [0.2, 4.9, -1.6], [0.7, 6.2, -2.85], [0.4, 7.8, -3.1]], &[0.95, 0.75, 0.6, tip]), 0.2));
    o
}

// ---------------------------------------------------------------- the monkeys
/// Joints of a monkey in its frame, which stands on z = 0 and faces -Y. Limbs: right (-x), then left.
struct Pose {
    hip: [f64; 3],
    chest: [f64; 3],
    neck: [f64; 3],
    /// knee, ankle, toes
    legs: [[[f64; 3]; 3]; 2],
    elbows: [[f64; 3]; 2],
    /// in the world
    hands: [V3; 2],
    tail: [[f64; 3]; 6],
}

/// A monkey without its head and hands.
fn monkey(cfg: &Cfg, k: &Local, p: &Pose) -> Vec<Op> {
    let ([hx, hy, hz], [cx, cy, cz]) = (p.hip, p.chest);
    let thin = cfg.pick(0.5, 0.55);
    let mut o = vec![
        add(k.ell(p.hip, [1.35, 1.25, 1.2]), 0.0),
        add(k.cone(p.hip, p.chest, 1.15, 1.1), 0.3),
        add(k.cone([cx - 0.75, cy, cz], [cx + 0.75, cy, cz], 0.85, 0.85), 0.3),
        add(k.cone(p.chest, p.neck, 0.95, 0.85), 0.25),
        add(k.vine(&p.tail, &[0.6, 0.55, thin, thin, thin, thin]), 0.2),
    ];
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        let [knee, ankle, toes] = p.legs[i];
        o.push(add(k.cone([hx + 0.75 * s, hy, hz - 0.2], knee, 0.88, 0.62), 0.2));
        o.push(add(k.cone(knee, ankle, 0.6, thin), 0.1));
        o.push(add(k.cone(ankle, toes, thin, thin), 0.1));
        let (shoulder, elbow) = (k.p(cx + 1.1 * s, cy, cz + 0.1), k.at(V3(p.elbows[i])));
        o.push(add(Cone(shoulder, elbow, 0.75, 0.58), 0.2));
        o.push(add(Cone(elbow, p.hands[i], 0.57, thin), 0.08));
    }
    o
}

/// The monkey on the wall top, its toes over the edge, both hands round the tail of the armadillo `ball`.
fn hauler(cfg: &Cfg, k: &Local, ball: &Local) -> Vec<Op> {
    let hold = GRIPS.map(|i| ball.at(V3(TAIL[i])));
    let along = (hold[1] - hold[0]).unit();
    let leg = |s: f64| [[1.9 * s, -0.9, 2.9], [1.5 * s, -1.3, 0.8], [1.6 * s, -2.1, 0.35]];
    let mut o = monkey(
        cfg,
        k,
        &Pose {
            hip: [0.0, 0.7, 1.6],
            chest: [0.0, -0.7, 4.2],
            neck: [0.0, -1.0, 5.2],
            legs: [leg(-1.0), leg(1.0)],
            elbows: [[-1.8, -2.9, 2.6], [1.8, -2.7, 3.0]],
            hands: hold,
            tail: [[0.0, 1.4, 1.0], [0.0, 2.4, 1.6], [0.0, 2.9, 3.2], [0.0, 2.6, 4.7], [0.0, 1.9, 5.2], [0.0, 1.6, 4.5]],
        },
    );
    for hand in hold {
        o.push(add(Cone(hand - along * 0.3, hand + along * 0.3, 0.85, 0.85), 0.1));
        if !cfg.fdm {
            o.extend([-0.5, 0.0, 0.5].map(|q| add(Ring(hand + along * q, along, 0.72, 0.27), 0.04)));
        }
    }
    o.extend(monkey_head(cfg, &Local::new(k.p(0.0, -1.3, 6.3), k.r * rot(12.0, 0.0, 0.0), 1.0), false));
    o
}

/// The monkey on the bench, leaning into its push at the snout of the armadillo `ball`, in the gear of a player that is too
/// big for it.
fn pusher(cfg: &Cfg, k: &Local, ball: &Local) -> Vec<Op> {
    // palms on both sides of the nose; its right hand is on the side of the alley
    let palms = [1.0, -1.0].map(|s| ball.p(0.6 * s, -8.75, -0.35));
    let hip = [0.0, 0.3, 4.3];
    let mut o = monkey(
        cfg,
        k,
        &Pose {
            hip,
            chest: [0.5, -0.9, 8.2],
            neck: [0.5, -1.3, 9.5],
            legs: [[[-0.85, 1.2, 2.6], [-0.75, 2.1, 0.9], [-0.72, 1.1, 0.4]], [[0.9, -1.3, 3.0], [0.75, -0.9, 0.8], [0.72, -1.9, 0.4]]],
            elbows: [[-2.2, -2.6, 10.9], [3.0, -2.6, 10.9]],
            hands: palms,
            tail: [[0.0, 1.3, 3.9], [0.0, 3.0, 3.2], [0.0, 4.3, 4.0], [0.0, 4.5, 5.6], [0.0, 3.7, 6.4], [0.0, 3.0, 5.8]],
        },
    );
    let finger = cfg.r_feature(0.3);
    for (palm, s) in palms.into_iter().zip([1.0, -1.0]) {
        o.push(add(Sphere(palm, 0.68), 0.1));
        for d in cfg.choose(vec![-0.4, 0.0, 0.4], vec![-0.3, 0.3]) {
            let base = palm + ball.dir(0.0, 0.0, 1.0) * d;
            o.push(add(Cone(base, base + ball.dir(0.25 * s, 1.0, 0.3 * d) * 1.35, finger, finger), 0.05));
        }
    }
    // hip yoke: a padded horseshoe, open at the back, tied with a cord
    let spine = (V3([0.5, -0.9, 8.2]) - V3(hip)).unit();
    let yoke = Local::new(k.at(V3(hip) + spine * 0.4), k.r * rot(16.0, 0.0, 0.0), 1.0);
    let r = cfg.pick(0.72, 0.8);
    let path = [[1.15, 1.2, 0.0], [1.75, 0.3, 0.0], [1.35, -1.2, 0.0], [0.0, -1.75, 0.0], [-1.35, -1.2, 0.0], [-1.75, 0.3, 0.0], [-1.15, 1.2, 0.0]];
    o.push(add(yoke.vine(&path, &[r; 7]), 0.05));
    if !cfg.fdm {
        o.push(add(yoke.cone([-1.15, 1.3, 0.0], [1.15, 1.3, 0.0], 0.32, 0.32), 0.05));
        for i in 1..6 {
            o.push(add(Ring(yoke.at(V3(path[i])), (yoke.at(V3(path[i + 1])) - yoke.at(V3(path[i - 1]))).unit(), r, 0.17), 0.04));
        }
    }
    // the head is thrown back to see what it pushes; quilted helmet with a fan of plumes
    let h = Local::new(k.p(0.5, -1.6, 10.6), k.r * rot(-24.0, 0.0, 0.0), 1.0);
    o.extend(monkey_head(cfg, &h, true));
    o.push(add(h.ell([0.0, 0.35, 0.8], [1.65, 1.6, 1.15]), 0.03));
    o.push(add(Ring(h.p(0.0, 0.3, 0.75), h.dir(0.0, -0.1, 1.0), 1.45, cfg.pick(0.36, 0.5)), 0.05));
    for a in cfg.choose(vec![-60.0, -30.0, 0.0, 30.0, 60.0], vec![-50.0, 0.0, 50.0]) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = [1.9 * s, 0.95, 1.2 + 1.9 * c];
        o.push(add(h.ell_r(q, [0.62, cfg.pick(0.42, 0.55), 1.45], rot(0.0, a, 0.0)), 0.05));
        if !cfg.fdm {
            // quills
            for y in [0.5, 1.4] {
                o.push(sub(h.cone([1.3 * s, y, 1.2 + 1.3 * c], [2.9 * s, y, 1.2 + 2.9 * c], 0.12, 0.1), 0.03));
            }
        }
    }
    o
}

// ---------------------------------------------------------------- the spectator
/// The sloth in the front row. k is the step it sits on, 1.4 mm behind the edge; the next riser is 1.5 mm behind k and
/// 6.5 mm high, and it has laid both arms along the top of it. Head back, mouth open, fast asleep.
fn sleeper(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let claw = cfg.pick(0.34, 0.5);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.6], [2.2, 1.8, 1.8]), 0.0),
        add(k.cone([0.0, 0.1, 2.3], [0.0, 0.3, 5.4], 1.9, 1.55), 0.5),
        add(k.cone([0.0, 0.3, 5.6], [0.0, 0.3, 7.4], 1.35, 1.25), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // the longer arm of the two lies straighter
        let (reach, lift) = if s > 0.0 { (6.2, 0.0) } else { (5.4, 0.15) };
        o.push(add(k.cone([1.2 * s, 0.3, 5.5], [3.6 * s, 1.5, 7.0 + lift], 1.1, 0.9), 0.35));
        o.push(add(k.cone([3.6 * s, 1.5, 7.0 + lift], [reach * s, 1.5, 7.0], 0.9, 0.75), 0.15));
        for d in cfg.choose(vec![-0.72, 0.0, 0.72], vec![-0.6, 0.6]) {
            let x = (reach + 0.1) * s + d;
            // over the edge and against the molding of the riser
            o.push(add(k.vine(&[[x, 1.2, 7.1], [x, 0.4, 7.0], [x, 0.25, 6.0], [x, 0.55, 5.0]], &[claw + 0.08, claw, claw, claw]), 0.05));
        }
        // the legs hang over the front of the step
        let foot = [2.1 * s, -2.75, -1.0 - 0.3 * s];
        o.push(add(k.cone([1.1 * s, -0.5, 1.4], [1.9 * s, -2.2, 1.7], 1.25, 1.0), 0.35));
        o.push(add(k.cone([1.9 * s, -2.2, 1.7], foot, 0.98, 0.75), 0.15));
        for d in cfg.choose(vec![-0.6, 0.0, 0.6], vec![-0.5, 0.5]) {
            let [x, y, z] = foot;
            o.push(add(k.vine(&[[x + d, y, z - 0.3], [x + d, y - 0.25, z - 1.2], [x + d, y + 0.15, z - 1.9]], &[claw; 3]), 0.05));
        }
        if !cfg.fdm {
            // coarse coat: strokes down the chest and the belly
            for (x, z, l) in [(0.3, 5.3, 1.3), (0.85, 4.9, 1.4), (0.35, 3.5, 1.2), (1.0, 3.1, 1.1)] {
                let skin = |z: f64| {
                    let r = 1.9 - 0.35 * ((z - 2.3) / 3.1).clamp(0.0, 1.0);
                    [x * s, 0.1 - f64::sqrt(r * r - x * x), z]
                };
                o.push(sub(k.cone(skin(z), skin(z - l), 0.16, 0.12), 0.04));
            }
        }
    }
    o.extend(sloth_head(cfg, &Local::new(k.p(0.2, 0.5, 8.5), k.r * rot(-34.0, 8.0, 0.0), 1.0), true));
    o
}
