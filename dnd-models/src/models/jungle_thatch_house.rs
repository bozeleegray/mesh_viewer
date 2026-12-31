//! Thatched Pole House (#127), 2x2. Pieces: base (plate, platform, walls, hearth, hammocks), roof.
//!
//! Detail pass (#2770): a giant anteater has fallen asleep on its back in front of the house, and the ants are carrying it
//! away. Its young one rides on the belly and takes it for an outing. An ant with a leaf for a flag leads the way.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::ants::Ant;
use crate::kits::jungle::{
    bowl, broadleaf, door_cut, door_frame, fern, flags, jar, jungle_plate, litter, metate, palm_thatch, pole_daub_wall, root,
    rpath, slab, three_stone_hearth, vine, Surface,
};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{two_bone, Local};
use crate::kits::underdark::{ball, filled, polar, Area, PH};
use crate::kits::village::{bx, cyl_x, diff, hull, hull_points, rod, solid, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op};
use crate::{Built, Cfg, Manifold, Result};

/// The ants' road along the front edge, trodden flat: x0, x1, y0, y1.
const ROAD: [f64; 4] = [-16.0, 17.0, -25.4, -17.5];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 127;
    let mut rng = Rng::new(seed as u64);
    let (cx, cy, ax) = (0.0, 1.5, 5.0);
    let (ri, ro) = (11.0, 14.0);
    // platform top = house floor
    let pz = PH + 3.0;
    let zw = pz + 32.0;
    let plate = jungle_plate(cfg, 2.0, 2.0, seed, &[Area::Rect([-23.4, 23.4, -17.5, 21.0]), Area::Rect(ROAD)], Vec::new(), 0.8, 0.2, &[], 0.3);
    // low stone platform: rounded like the house, rubble courses, a step at the door
    let pr = 3.4;
    let plat = slab(cx, cy, ax, 0.0, ro + pr, PH - 0.3, pz, 8);
    let mut pc = vec![
        &flags(cfg, -24.0, 24.0, -20.0, 22.0, pz, &mut rng, cfg.pick(6.5, 8.0), 0.4)
            - &slab(cx, cy, ax, 0.0, ro - 0.5, 0.0, 50.0, 8),
    ];
    for [x, y, nx, ny] in rpath(cx, cy, ax, 0.0, ro + pr, 4.2) {
        let g = cfg.pick(0.4, 0.55);
        pc.push(hull_points(
            &[-0.4, 1.0]
                .into_iter()
                .flat_map(|e| {
                    [-g / 2.0, g / 2.0].into_iter().flat_map(move |w| {
                        [PH - 0.5, pz - 0.8].into_iter().map(move |z| v(x + nx * e - ny * w, y + ny * e + nx * w, z))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    let step = bx(-6.5, 6.5, cy - ro - pr - 2.6, cy - ro - pr + 0.5, PH - 0.3, PH + 1.6);
    let base = union(&[plate, diff(&plat, &pc), step]);
    // walls, door, kerb
    let yf = cy - ro;
    let (dw, dh) = (11.0, 30.0);
    let wall = pole_daub_wall(
        cfg,
        cx,
        cy,
        ax,
        0.0,
        ri,
        ro,
        pz - 0.2,
        zw,
        &mut rng,
        7.0,
        Some(&|x: f64, y: f64| !(y < cy && x.abs() < dw / 2.0 + 1.6)),
    );
    let wall = diff(&wall, &[door_cut(0.0, yf, dw, dh, yf - 2.0, yf + 4.0).translate(0.0, 0.0, pz)]);
    let (roof, kerb, zr) = palm_thatch(cfg, cx, cy, ax, 0.0, ri, zw, 30.0, &mut rng, 3.0, 4.0, 3.2, cfg.pick(2.4, 3.0));
    let base = union(&[base.clone(), wall, kerb, door_frame(cfg, 0.0, yf, dw, dh, pz, 0.9)]);
    // inside: three-stone hearth, two hammocks, a mat, a jar and a bench
    let zi = pz;
    let mut ins = vec![three_stone_hearth(cfg, -7.5, cy - 2.0, zi, 3.0, &mut rng)];
    // wall points (polar: angle from -Y, clockwise)
    let (a1, a2) = (polar(cx - ax, cy, ri, 300.0), [2.0, cy + ri]);
    ins.push(hammock(cfg, v(a1[0], a1[1], zi + 13.0), v(a2[0], a2[1] - 0.2, zi + 13.0), 8.5, 6.0));
    let (b1, b2) = (polar(cx + ax, cy, ri, 40.0), polar(cx + ax, cy, ri, 135.0));
    ins.push(hammock(cfg, v(b1[0], b1[1], zi + 12.0), v(b2[0], b2[1], zi + 12.0), 7.5, 5.4));
    ins.extend([
        bx(-4.0, 4.0, cy - 9.0, cy - 4.4, zi - 0.2, zi + 0.6),
        jar(cfg, -12.6, cy + 5.6, zi, 2.0, 5.0),
        jar(cfg, 9.0, cy - 7.4, zi, 1.9, 4.4),
        bx(10.0, 15.0, cy - 4.0, cy + 2.0, zi - 0.2, zi + 3.6),
        bowl(cfg, 11.4, cy - 1.0, zi + 3.5, 1.5, 1.3, "fruit"),
        bowl(cfg, -4.0, cy - 2.4, zi, 1.6, 1.4, "fruit"),
    ]);
    // woven mat
    if !cfg.fdm {
        ins = vec![diff(
            &union(&ins),
            &(1..5)
                .map(|k| bx(-4.0 + 1.6 * k as f64 - 0.15, -4.0 + 1.6 * k as f64 + 0.15, cy - 9.5, cy - 4.0, zi + 0.3, zi + 1.0))
                .collect::<Vec<_>>(),
        )];
    }
    // on the ledge of the platform, 3.4 mm wide: water jars by the door, grinding stone, bowl
    let out = vec![
        jar(cfg, -9.6, -13.7, pz, 2.3, 6.0),
        jar(cfg, -13.6, -11.9, pz, 2.0, 5.0),
        bowl(cfg, -9.6, -13.7, pz + 6.0, 1.4, 1.2, "dough"),
        metate(cfg, 11.34, -12.1, pz, 25.0, 7.0),
        bowl(cfg, 16.8, -9.1, pz, 1.8, 1.6, "fruit"),
    ];
    let base = union(&[vec![base.clone()], ins, out].concat());
    let sb = Surface::new(&base);
    let gr = vec![
        vine(cfg, &sb, &[[-18.0, PH + 0.6], [-15.0, PH + 2.4]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(cfg, &sb, &[[17.0, PH + 0.4], [15.0, PH + 2.6]], Some(0.0), 1.3, 0.8, 1.8, 0.25),
        vine(cfg, &sb, &[[12.0, PH + 0.6], [16.0, PH + 2.6]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-6.0, PH + 0.6], [-9.0, PH + 2.6]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        broadleaf(cfg, -21.6, -20.4, PH + 0.2, 3.6, &mut rng, 5, 52.0),
        broadleaf(cfg, 21.4, -20.2, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        broadleaf(cfg, 21.8, 22.0, PH + 0.2, 3.0, &mut rng, 5, 52.0),
        fern(cfg, -21.8, 22.0, PH + 0.2, 3.0, &mut rng, 8),
        litter(
            cfg,
            &sb,
            &[[-24.0, -14.0, -24.0, -19.0], [14.0, 24.0, -24.0, -19.0], [-24.0, 24.0, 21.5, 24.0]],
            14,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    // the procession draws no random numbers
    let base = &union(&[vec![base.clone(), procession(cfg)], gr].concat()) ^ &bx(-25.3, 25.3, -25.3, 25.3, 0.0, 200.0);
    // roof: ridge roll with tied bundles at the ends
    let mut rr = vec![hull(&[
        ball(cfg, cx - ax - 0.6, cy, zr - 0.2, 1.5, [1.0, 1.0, 1.0], 14),
        ball(cfg, cx + ax + 0.6, cy, zr - 0.2, 1.5, [1.0, 1.0, 1.0], 14),
    ])];
    rr.extend([-1.0, 1.0].into_iter().map(|s| ball(cfg, cx + s * (ax + 1.2), cy, zr + 0.2, 1.6, [1.0, 1.0, 1.2], 14)));
    rr.extend(
        [-1.0, 1.0].into_iter().map(|s| cyl_x(cy, zr - 0.2, 1.75, cx + s * (ax - 1.6) - 0.6, cx + s * (ax - 1.6) + 0.6, 16)),
    );
    let roof = union(&[vec![roof.clone()], rr].concat());
    filled(vec![("base", base), ("roof", &roof ^ &bx(-25.3, 25.3, -25.3, 25.3, zw, 200.0))])
}

/// Woven hammock slung between wall points p and q (3D), sagging `sag` mm at the middle: a cupped bed on cords.
fn hammock(cfg: &Cfg, p: V3, q: V3, sag: f64, w: f64) -> Manifold {
    let (p, q) = (p, q);
    let t = linspace(0.18, 0.82, 9).collect::<Vec<_>>();
    let d = q - p;
    let side = d.cross(v(0.0, 0.0, 1.0));
    let side = side / side.len() * w / 2.0;
    let th = cfg.pick(1.2, 1.6);
    let pts = t.iter().copied().map(|s| p + d * s - v(0.0, 0.0, 4.0 * sag * s * (1.0 - s))).collect::<Vec<_>>();
    let mut bed = Vec::new();
    for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        bed.push(hull_points(
            &[a, b]
                .into_iter()
                .flat_map(|c| {
                    [-1.0, 1.0].into_iter().flat_map(move |e| [0.0, th].into_iter().map(move |z| c + side * e + v(0.0, 0.0, z)))
                })
                .collect::<Vec<_>>(),
        ));
    }
    let rc = cfg.r_haft(0.5);
    let mut cords = [-0.8, 0.0, 0.8]
        .into_iter()
        .map(|e| rod(p, pts[0] + side * e + v(0.0, 0.0, th / 2.0), rc, cfg.seg(24)))
        .collect::<Vec<_>>();
    cords.extend(
        [-0.8, 0.0, 0.8].into_iter().map(|e| rod(q, pts[pts.len() - 1] + side * e + v(0.0, 0.0, th / 2.0), rc, cfg.seg(24))),
    );
    let knots =
        vec![ball(cfg, p[0], p[1], p[2], 0.9, [1.0, 1.0, 1.0], 10), ball(cfg, q[0], q[1], q[2], 0.9, [1.0, 1.0, 1.0], 10)];
    union(&[bed, cords, knots].concat())
}

// ---------------------------------------------------------------- the ants' catch
/// The anteater, its young one and the ants, one solid on the road.
fn procession(cfg: &Cfg) -> Manifold {
    let mut o = anteater(cfg);
    o.extend(young(cfg));
    o.extend(ants(cfg));
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))
}

/// Frame of the procession in the middle of the anteater's body: x forward, z up, the ground at z = -3.65.
fn bier() -> Local {
    Local::new(v(-1.5, -21.75, PH + 3.65), M3::ID, 1.0)
}

/// Asleep on its back, head first: paws in the air, the tongue and the tail drag along the ground.
fn anteater(cfg: &Cfg) -> Vec<Op> {
    let k = bier();
    let mut o = vec![
        add(k.ell([2.6, 0.0, 0.0], [3.0, 2.1, 2.1]), 0.0),
        add(k.ell([-1.2, 0.0, 0.2], [3.4, 2.3, 2.2]), 0.8),
        add(k.ell([-4.2, 0.0, -0.1], [2.0, 1.9, 1.9]), 0.8),
        // neck and the long snout, bent down over the first ant
        add(k.cone([4.6, 0.0, 0.0], [7.2, 0.0, -0.3], 1.55, 1.15), 0.6),
        add(k.vine(&[[7.2, 0.0, -0.3], [9.2, 0.0, -0.8], [11.2, 0.0, -1.7], [12.5, 0.0, -2.4]], &[1.15, 0.95, 0.7, 0.58]), 0.2),
    ];
    // the brush of the tail
    let spine = [[-5.4, 0.0, -0.3], [-8.0, 0.0, -0.9], [-10.4, 0.0, -2.1], [-12.2, 0.0, -3.1]];
    o.push(add(k.vine(&spine, &[1.1, 1.5, 1.6, 0.9]), 0.5));
    let hair = cfg.r_feature(0.42);
    for (x, z) in [(-7.2, -0.7), (-8.9, -1.3), (-10.5, -2.1)] {
        for s in [-1.0, 1.0] {
            o.push(add(k.cone([x, 1.0 * s, z + 0.6], [x - 2.4, 1.9 * s, z - 0.7], 0.75, hair), 0.12));
            o.push(add(k.cone([x, 0.9 * s, z - 0.3], [x - 2.2, 1.5 * s, (z - 2.0).max(-3.5)], 0.75, hair), 0.12));
        }
        o.push(add(k.cone([x, 0.0, z + 0.9], [x - 2.5, 0.0, z + 0.7], 0.75, hair), 0.12));
    }
    let claw = cfg.r_feature(0.3);
    for s in [-1.0, 1.0] {
        // small round ear, under the head now that the animal lies on its back
        o.push(add(k.ell([7.3, 1.1 * s, -0.7], [cfg.pick(0.35, 0.5), 0.6, 0.6]), 0.08));
        // stout foreleg: elbow up, the paw hangs with its big claws folded in
        let (shoulder, paw) = (k.p(3.5, 1.4 * s, 0.6), k.p(3.4, 2.3 * s, 3.9));
        let (elbow, wrist) = two_bone(shoulder, paw, 2.3, 2.1, k.dir(1.0, 0.3 * s, 0.2));
        o.push(add(Cone(shoulder, elbow, 1.15, 0.85), 0.4));
        o.push(add(Cone(elbow, wrist, 0.85, 0.8), 0.15));
        o.push(add(k.ell([3.1, 2.3 * s, 4.1], [0.95, 0.75, 0.7]), 0.15));
        for y in cfg.choose(vec![-0.45, 0.0, 0.45], vec![-0.4, 0.4]) {
            o.push(add(k.cone([2.6, 2.3 * s + y, 4.1], [1.8, 2.3 * s + y, 3.2], claw, claw), 0.05));
        }
        // hind leg with the sole to the sky
        let (hip, ankle) = (k.p(-4.3, 1.2 * s, 0.7), k.p(-5.4, 2.2 * s, 3.4));
        let (knee, ankle) = two_bone(hip, ankle, 2.1, 1.9, k.dir(1.0, 0.4 * s, 0.4));
        o.push(add(Cone(hip, knee, 1.1, 0.75), 0.4));
        o.push(add(Cone(knee, ankle, 0.75, 0.6), 0.12));
        o.push(add(Cone(ankle, ankle + k.dir(-0.3, 0.15 * s, 1.0) * 1.2, 0.75, 0.65), 0.12));
        if !cfg.fdm {
            // closed eye, and the edges of the shoulder stripe
            o.push(sub(k.vine(&[[8.0, 1.06 * s, -0.45], [8.35, 1.05 * s, -0.7], [8.7, 0.98 * s, -0.6]], &[0.12; 3]), 0.02));
            for z in [-0.4, 0.4] {
                let line = [[4.7, 1.66 * s, 0.2 + z], [2.6, 2.1 * s, 0.05 + z], [0.4, 2.1 * s, 0.3 * z]];
                o.push(sub(k.vine(&line, &[0.16; 3]), 0.03));
            }
        }
    }
    // the tongue, all the way to the ground
    let r = cfg.r_haft(0.4);
    o.push(add(k.vine(&[[12.2, 0.0, -2.3], [13.1, 0.0, -2.9], [13.6, -0.2, -3.6], [14.6, -0.7, -3.65]], &[r; 4]), 0.08));
    o
}

/// The young one sits on its mother's belly, wide awake, with both arms in the air.
fn young(cfg: &Cfg) -> Vec<Op> {
    let k = bier();
    let mut o = vec![
        add(k.ell([-1.0, 0.0, 3.6], [1.25, 1.2, 1.6]), 0.1),
        add(k.cone([-0.9, 0.0, 4.6], [-0.6, 0.0, 5.5], 0.95, 0.95), 0.3),
        add(k.vine(&[[-0.6, 0.0, 5.5], [0.8, 0.0, 5.7], [2.4, 0.0, 6.1]], &[0.95, 0.72, cfg.r_haft(0.48)]), 0.1),
        // its tail stands up behind it
        add(k.vine(&[[-1.9, 0.0, 2.9], [-3.2, 0.0, 3.5], [-4.0, 0.0, 4.9], [-4.1, 0.0, 6.4]], &[0.6, 0.85, 0.85, 0.5]), 0.15),
    ];
    let limb = cfg.r_haft(0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[-0.7, 0.9 * s, 4.4], [0.0, 1.8 * s, 5.2], [0.2, 2.2 * s, 6.7]], &[0.6, 0.55, limb]), 0.1));
        o.push(add(k.ell([0.25, 2.25 * s, 6.9], [0.6, 0.55, 0.65]), 0.08));
        o.push(add(k.cone([-0.6, 0.8 * s, 2.7], [0.9, 1.0 * s, 2.5], 0.75, 0.6), 0.1));
        o.push(add(k.ell([1.1, 1.0 * s, 2.9], [0.5, 0.55, 0.8]), 0.08));
        o.push(add(k.ell([-0.8, 0.85 * s, 6.25], [cfg.pick(0.35, 0.5), 0.45, 0.55]), 0.08));
        o.push(add(k.sphere([0.3, 0.72 * s, 5.85], cfg.pick(0.26, 0.36)), 0.03));
    }
    o
}

/// Seven bearers, high on their legs, and the one in front with the flag.
fn ants(cfg: &Cfg) -> Vec<Op> {
    let k = bier();
    let ground = PH - 0.1;
    let mut o = Vec::new();
    let mut ant = |x: f64, y: f64, lift: f64, turn: f64, gait: f64| {
        let ant = Ant { at: v(x, y, PH + lift), ahead: v(1.0, turn, 0.0), up: UP, size: 0.8, gait };
        o.extend(ant.parts(cfg, |q| v(q[0], q[1], ground)));
        ant.frame()
    };
    for (i, x) in [3.6, -0.2, -4.0].into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            ant(k.c[0] + x, k.c[1] + 1.2 * s, 0.9, 0.0, if i % 2 == 0 { s } else { -s });
        }
    }
    ant(k.c[0] + 8.3, k.c[1], 0.9, 0.0, 1.0);
    let l = ant(14.9, -22.6, 0.1, -0.1, -1.0);
    // a leaf on its stalk, held in the jaws
    let r = cfg.r_haft(0.4);
    let (jaws, top) = (l.p(v(0.0, 2.1, 0.8)), l.p(v(0.0, 2.3, 4.6)));
    o.push(add(Cone(jaws, top, r, r), 0.1));
    let back = (v(-1.0, 0.0, 0.25)).unit();
    let t = cfg.pick(0.8, 1.1);
    o.push(add(FlatCone::new(top + back * 0.9, top + back * 2.0, 1.25, 1.2, t, UP), 0.08));
    o.push(add(FlatCone::new(top + back * 2.0, top + back * 4.4, 1.2, 0.3, t, UP), 0.05));
    if !cfg.fdm {
        // midrib and veins on the side that faces the viewer
        let on = |a: f64, h: f64| top + back * a + UP * h + v(0.0, -t / 2.0, 0.0);
        let mut lines = vec![(on(0.2, 0.0), on(4.0, 0.0))];
        for (a, h) in [(1.0, 0.8), (1.0, -0.8), (2.1, 0.55), (2.1, -0.55)] {
            lines.push((on(a, 0.0), on(a + 0.7, h)));
        }
        for (a, b) in lines {
            o.push(sub(Cone(a, b, 0.13, 0.13), 0.02));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// The procession is one body with its feet in the road, on the plate and clear of the door step.
    #[test]
    fn the_ants_carry_it() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let m = procession(cfg);
            m.status().unwrap();
            let bodies: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
            assert_eq!(bodies.len(), 1, "fdm {fdm}: {bodies:?}");
            let b = bounds(&m);
            assert!(b.iter().all(|q| q.is_finite()), "{b:?}");
            // tail, feet of the bearers, tongue, feet of the leader
            for (x0, x1) in [(-16.0, -11.0), (-8.0, 4.0), (11.0, 13.0), (13.8, 17.0)] {
                let road = bx(x0, x1, -24.8, -18.0, 0.0, PH);
                assert!((&m ^ &road).volume() > 0.02, "in the air between {x0} and {x1}, fdm {fdm}: {b:?}");
            }
            let outside = &m - &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 60.0);
            assert!(outside.volume() < 1e-6, "beyond the plate, fdm {fdm}: {b:?}");
            let step = bx(-6.5, 6.5, -18.5, -15.4, PH - 0.3, PH + 1.6);
            assert!((&m ^ &step).volume() < 0.05, "in the door step, fdm {fdm}: {b:?}");
        }
    }

    /// Jars, grinding stone and bowl stand on the platform, not beside it.
    #[test]
    fn the_household_stands_on_the_ledge() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let plat = slab(0.0, 1.5, 5.0, 0.0, 17.4, 0.0, 10.0, 8);
            for (name, m, share) in [
                ("jar", jar(cfg, -9.6, -13.7, 10.0, 2.3, 6.0), 0.95),
                ("small jar", jar(cfg, -13.6, -11.9, 10.0, 2.0, 5.0), 0.95),
                ("grinding stone", metate(cfg, 11.34, -12.1, 10.0, 25.0, 7.0), 0.8),
                ("bowl", bowl(cfg, 16.8, -9.1, 10.0, 1.8, 1.6, "fruit"), 0.95),
            ] {
                let foot = &m ^ &bx(-30.0, 30.0, -30.0, 30.0, 9.0, 10.0);
                assert!((&foot ^ &plat).volume() > share * foot.volume(), "{name}: {:?}, fdm {fdm}", bounds(&foot));
            }
        }
    }
}
