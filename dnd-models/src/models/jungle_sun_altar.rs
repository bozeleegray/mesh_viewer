//! Sun Altar Platform (#122), 2x2. One piece: two steps, stairs front and back, sun disk altar, four braziers.
//! An eclipse: a sloth hugs the sun disk and covers its face. The high priest lies before the altar in terror, a novice
//! lures the sloth with a leafy branch, a toucan helps itself from an offering bowl.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    bowl, brazier, broadleaf, fern, garland, jungle_plate, litter, root, stair, step_fret, sun_disk, tier, vine, Surface,
};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::underdark::{filled, frustum, inset, polar, turn, up, Area, PH};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull_points, solid, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 122;
    let mut rng = Rng::new(seed as u64);
    let r = vec![[-22.6, 22.6, -19.4, 19.4], [-17.4, 17.4, -14.6, 14.6]];
    let (z1, z2) = (PH + 7.4, PH + 14.8);
    let w = 11.0;
    let sk = w / 2.0 + 2.4 + 1.0;
    let skip = vec![("front", [-sk, sk]), ("back", [-sk, sk])];
    let plate = jungle_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[Area::Rect(inset(r[0], -0.3)), Area::Rect([-9.0, 9.0, -26.0, 26.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let st = stair(cfg, 0.0, w, -24.0, PH, -14.4, z2, 7, 2.4, 1.4);
    let m = union(&[
        plate,
        tier(cfg, r[0], PH, z1, "fret", &mut rng, &skip, 0.4, &["front", "right", "back", "left"]),
        tier(cfg, r[1], z1, z2, "stud", &mut rng, &skip, 0.4, &["front", "right", "back", "left"]),
        st.clone(),
        st.rotate(0.0, 0.0, 180.0),
    ]);
    // floor: flags round a carved ring
    let g = cfg.pick(0.4, 0.55);
    let ring = &cyl(0.0, 0.0, z2 - 0.4, 11.6 + g / 2.0, 2.0, 72) - &cyl(0.0, 0.0, z2 - 1.0, 11.6 - g / 2.0, 4.0, 72);
    let rays = (0..360)
        .step_by(30)
        .map(|a| {
            &turn(&bx(-g / 2.0, g / 2.0, -30.0, -11.6, z2 - 0.4, z2 + 1.0), 0.0, 0.0, a as f64)
                ^ &bx(-15.4, 15.4, -12.6, 12.6, 0.0, 99.0)
        })
        .collect::<Vec<_>>();
    let spot = {
        let mut list = Vec::new();
        for a in (0..360i64).step_by(30) {
            if ((a + 90) % 180 - 90).abs() < 61 {
                list.push(turn(
                    &hull_points(
                        &[z2 - 0.45, z2 + 1.0]
                            .into_iter()
                            .flat_map(|z| [[-1.3, -10.4], [1.3, -10.4], [0.0, -7.8]].into_iter().map(move |[q, y]| v(q, y, z)))
                            .collect::<Vec<_>>(),
                    ),
                    0.0,
                    0.0,
                    a as f64,
                ));
            }
        }
        list
    };
    let m = diff(&m, &[vec![ring], rays, spot].concat());
    // altar: stepped block with a cradle, the sun disk standing in it, faced on both sides
    let mut x = vec![
        bx(-8.0, 8.0, -4.6, 4.6, z2 - 0.3, z2 + 1.3),
        frustum(&[-7.0, 7.0, -3.8, 3.8], z2 + 1.2, &[-6.2, 6.2, -3.2, 3.2], z2 + 4.6),
        bx(-7.4, 7.4, -4.2, 4.2, z2 + 4.5, z2 + 6.0),
    ];
    x.extend(["front", "back"].into_iter().flat_map(|s| {
        [-4.6, 4.6].into_iter().map(move |u| {
            on_side(&step_fret(cfg, u, z2 + 2.9, 1.25, -0.6, 0.7, if u > 0.0 { 1.0 } else { -1.0 }), s, [-6.6, 6.6, -3.5, 3.5])
        })
    }));
    x.extend(
        ["front", "back", "left", "right"]
            .into_iter()
            .map(|s| on_side(&cyl_y(0.0, z2 + 2.9, 1.2, -0.6, 0.7, 20), s, [-6.6, 6.6, -3.5, 3.5])),
    );
    let zc = z2 + 14.6;
    x.extend([
        cyl_y(0.0, zc, 7.6, -1.2, 1.2, cfg.seg(64)),
        sun_disk(cfg, 0.0, zc, 8.8, -2.0, 0.0, 20),
        sun_disk(cfg, 0.0, zc, 8.8, -2.0, 0.0, 20).rotate(0.0, 0.0, 180.0),
    ]);
    x.push(hull_points(
        &[[-5.0, z2 + 5.9], [5.0, z2 + 5.9], [-6.2, z2 + 9.4], [6.2, z2 + 9.4]]
            .into_iter()
            .flat_map(|[q, z]| [-1.6, 1.6].into_iter().map(move |y| v(q, y, z)))
            .collect::<Vec<_>>(),
    ));
    x.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[
                (5.0, -2.2, z2 + 5.9),
                (5.0, 2.2, z2 + 5.9),
                (7.2, -2.2, z2 + 5.9),
                (7.2, 2.2, z2 + 5.9),
                (7.6, -1.5, z2 + 11.4),
                (7.6, 1.5, z2 + 11.4),
                (6.0, -1.5, z2 + 10.0),
                (6.0, 1.5, z2 + 10.0),
            ]
            .into_iter()
            .map(|(a, y, z)| v(s * a, y, z))
            .collect::<Vec<_>>(),
        )
    }));
    // braziers, bowls, garlands
    let (bx_, by) = (14.0, 11.2);
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-1.0, 1.0].into_iter().map(move |t| brazier(cfg, s * bx_, t * by, z2 - 0.1, 7.0, 2.4))),
    );
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-1.0, 1.0].into_iter().map(move |t| bowl(cfg, s * 4.0, t * 3.0, z2 + 5.9, 1.1, 1.2, "fruit"))),
    );
    x.extend([-1.0, 1.0].into_iter().map(|s| bowl(cfg, s * 11.6, 0.0, z2 - 0.1, 2.1, 1.8, "fruit")));
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-1.0, 1.0].into_iter().map(move |t| bowl(cfg, s * 9.8, t * 17.0, z1 - 0.1, 1.7, 1.5, "fruit"))),
    );
    let m = union(&[vec![m.clone()], x].concat());
    let sf = Surface::new(&m);
    let mut ga = Vec::new();
    for (a, lim, _z) in [(0.0, None, 0.0), (90.0, Some(11.4), 0.0), (-90.0, Some(11.4), 0.0)] {
        // swags on the upper step's side panels
        if let Some(lim) = lim {
            for (c, d) in [(-lim, 0.0), (0.0, lim)] {
                let pts =
                    linspace(0.0, 1.0, 7).map(|t| [c + (d - c) * t, z2 - 0.9 - 3.2 * 4.0 * t * (1.0 - t)]).collect::<Vec<_>>();
                let _h_ = {
                    let mut list = Vec::new();
                    for h in sf.side(&pts, a, 80.0) {
                        if h.is_some() {
                            list.push(h);
                        }
                    }
                    list
                };
                let n = up(polar(0.0, 0.0, 1.0, a), 0.0);
                let hits = sf.side(&pts, a, 80.0).into_iter().flatten().map(|h| h.0 + n * 0.1).collect::<Vec<_>>();
                ga.push(garland(cfg, &hits, n, 2));
            }
        }
    }
    for ang in [0.0, 180.0] {
        for [c, d] in [[-16.6, -9.6], [9.6, 16.6]] {
            let pts = linspace(0.0, 1.0, 5).map(|t| [c + (d - c) * t, z2 - 0.9 - 2.4 * 4.0 * t * (1.0 - t)]).collect::<Vec<_>>();
            let n = up(polar(0.0, 0.0, 1.0, ang), 0.0);
            let hits = sf.side(&pts, ang, 80.0).into_iter().flatten().map(|h| h.0 + n * 0.1).collect::<Vec<_>>();
            ga.push(garland(cfg, &hits, n, 2));
        }
    }
    ga.extend([1.0, -1.0].into_iter().map(|f| {
        garland(
            cfg,
            &linspace(-6.6, 6.6, 9).map(|q| v(q, f * -4.25, z2 + 5.3 - 2.6 * (1.0 - (q / 6.6).powi(2)))).collect::<Vec<_>>(),
            v(0.0, -f, 0.0),
            2,
        )
    }));
    let gr = [
        ga,
        vec![
            vine(cfg, &sf, &[[-21.0, 3.0], [-18.0, 7.0], [-19.6, 10.0], [-14.0, 13.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
            vine(cfg, &sf, &[[21.0, 3.0], [19.0, 8.0], [15.0, 12.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
            vine(cfg, &sf, &[[14.0, 3.0], [17.0, 8.0], [12.0, 11.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
            vine(cfg, &sf, &[[-15.0, 3.0], [-11.0, 8.0], [-13.0, 12.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
            root(cfg, &sf, &[[-4.0, 2.6], [-8.0, 6.0], [-6.0, 10.0], [-10.0, 13.0]], Some(90.0), 1.6, 0.9, 1.8, 0.25),
            root(cfg, &sf, &[[15.0, 2.6], [12.0, 7.0], [16.0, 10.0], [13.4, 14.0]], Some(0.0), 1.6, 0.9, 1.8, 0.25),
            broadleaf(cfg, -21.6, -22.4, PH + 0.2, 4.2, &mut rng, 5, 52.0),
            fern(cfg, 21.4, 22.2, PH + 0.2, 4.4, &mut rng, 8),
            fern(cfg, 20.6, -22.4, PH + 0.2, 3.8, &mut rng, 7),
            broadleaf(cfg, -21.4, 22.4, PH + 0.2, 4.0, &mut rng, 5, 52.0),
            litter(
                cfg,
                &sf,
                &[[-24.0, -10.0, -24.2, -20.4], [10.0, 24.0, -24.2, -20.4], [-24.0, -10.0, 20.4, 24.2], [10.0, 24.0, 20.4, 24.2]],
                18,
                &mut rng,
                [2.6, 3.8],
            ),
        ],
    ]
    .concat();
    let sloth_at = Local::new(v(0.0, -1.5, zc), M3::ID, 1.0);
    let scene = [
        sloth(cfg, &sloth_at),
        priest(cfg, &Local::new(v(0.8, -9.4, z2), rot(0.0, 0.0, 176.0), 1.0)),
        crown(cfg, v(6.9, -9.4, z2)),
        novice(cfg, &Local::new(v(-8.0, -8.15, z2), rot(0.0, 0.0, 105.0), 1.0)),
        toucan(cfg, &Local::new(v(11.6, -0.2, z2 + 2.9), rot(0.0, 0.0, -24.0), 1.0)),
    ]
    .iter()
    .map(|ops| solid(Field::from_ops(ops, cfg.vox(0.1), 0.5)))
    .collect::<Vec<_>>();
    filled(vec![("altar", &union(&[vec![m], gr, scene].concat()) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0))])
}

/// The sloth on the front of the sun disk, k at the middle of the disk's face: belly to the stone, the claws over the rim
/// and round the horns of the cradle. The head is turned right round and smiles at the people below.
fn sloth(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let (c, e) = ([0.0, -1.8, -0.6], [3.4, 2.3, 4.3]);
    let mut o = vec![
        add(k.ell(c, e), 0.0),
        add(k.ell([0.0, -1.9, 2.0], [2.7, 1.9, 2.0]), 0.5), // shoulders
        add(k.cone([0.0, -1.9, 2.8], [-0.4, -2.6, 4.4], 1.5, 1.4), 0.4),
    ];
    let claw = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        // long arm up to the rim
        o.push(add(k.cone([2.1 * s, -1.7, 2.6], [4.5 * s, -1.5, 5.0], 1.15, 0.95), 0.4));
        o.push(add(k.cone([4.5 * s, -1.5, 5.0], [2.9 * s, -0.7, 7.6], 0.95, 0.75), 0.15));
        for d in cfg.choose(vec![-0.75, 0.0, 0.75], vec![-0.6, 0.6]) {
            let (x, z) = ((2.75 + d) * s, 8.2 - 0.32 * d);
            let path = [[x, -0.7, z - 0.7], [x, -0.1, z + 0.35], [x, 1.4, z + 0.55], [x, 2.8, z + 0.4], [x, 3.3, z - 0.6]];
            o.push(add(k.vine(&path, &[claw; 5]), 0.05));
        }
        // short leg, the foot on the horn of the cradle
        o.push(add(k.cone([1.9 * s, -1.7, -3.2], [5.0 * s, -2.5, -1.9], 1.35, 1.0), 0.35));
        o.push(add(k.cone([5.0 * s, -2.5, -1.9], [6.4 * s, -0.3, -3.7], 1.0, 0.75), 0.15));
        for d in cfg.choose(vec![-0.72, 0.0, 0.72], vec![-0.6, 0.6]) {
            let path = [[6.5 * s, -0.5, -3.8 + d], [7.5 * s, -0.3, -3.8 + d], [8.0 * s, 0.7, -3.9 + d]];
            o.push(add(k.vine(&path, &[claw; 3]), 0.05));
        }
    }
    if !cfg.fdm {
        // the coat, parted along the back; the bare patch in the middle has the shape of a small sun
        let skin = |x: f64, z: f64| {
            let q = 1.0 - (x / e[0]).powi(2) - ((z - c[2]) / e[2]).powi(2);
            [x, c[1] - 0.06 - e[1] * q.max(0.0).sqrt(), z]
        };
        for i in -5i64..=5 {
            let x = 0.5 * i as f64;
            let top = if i.abs() < 4 { -2.0 } else { 1.0 };
            let low = -3.9 + 0.22 * x * x + if i % 2 == 0 { 0.0 } else { 0.5 };
            let path = linspace(top, low, 5).map(|z| skin(x * (1.0 + 0.05 * (top - z)), z)).collect::<Vec<_>>();
            o.push(sub(k.vine(&path, &[0.1, 0.15, 0.15, 0.14, 0.09]), 0.04));
        }
        let m = skin(0.0, -0.2);
        o.push(sub(Ring(k.p(m[0], m[1], m[2]), k.dir(0.0, 1.0, 0.0), 0.75, 0.15), 0.03));
        for a in (0..360).step_by(45) {
            let (s, c) = (a as f64).to_radians().sin_cos();
            o.push(sub(k.cone(skin(1.1 * c, m[2] + 1.1 * s), skin(1.5 * c, m[2] + 1.5 * s), 0.14, 0.12), 0.03));
        }
    }

    // head: round and flat-faced
    let h = Local::new(k.p(-0.6, -2.9, 4.8), rot(10.0, 10.0, -16.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.95, 1.7, 1.75]), 0.3));
    o.push(add(h.ell([0.0, -1.15, -0.35], [1.15, 0.75, 0.85]), 0.25)); // muzzle
    o.push(add(h.ell([0.0, -1.85, -0.05], [cfg.pick(0.45, 0.55), 0.35, cfg.pick(0.32, 0.45)]), 0.05)); // nose
    for s in [-1.0, 1.0] {
        // the dark stripe through the eye, drooping outward, and the eye in it
        o.push(add(h.ell_r([0.92 * s, -1.2, 0.18], [0.75, 0.38, 0.42], rot(0.0, 22.0 * s, 28.0 * s)), 0.05));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.78 * s, -1.62, 0.22], 0.2), 0.02));
            // the smile
            let path = [[0.0, -1.9, -0.62], [0.5 * s, -1.82, -0.6], [0.85 * s, -1.68, -0.35], [1.15 * s, -1.46, -0.05]];
            o.push(sub(h.vine(&path, &[0.13, 0.13, 0.12, 0.1]), 0.02));
        }
    }
    // tuft of the crown
    for (x, l) in [(-0.55, 0.45), (0.0, 0.7), (0.55, 0.45)] {
        let r = cfg.pick(0.35, 0.5);
        o.push(add(h.cone([x, 0.0, 1.4], [1.3 * x, -0.35, 1.6 + l], r, 0.8 * r), 0.12));
    }
    o
}

/// The high priest on his knees and his face before the altar, the hands on its step, a jaguar skin over his back.
fn priest(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 2.6, 2.9], [1.85, 1.6, 1.6]), 0.0), // seat
        add(k.cone([0.0, 2.2, 3.1], [0.0, -0.9, 2.9], 1.45, 1.5), 0.4),
        add(k.ell([0.0, 0.4, 1.9], [1.6, 2.0, 1.6]), 0.3), // belly, down to the floor
        add(k.cone([-1.5, -1.9, 2.5], [1.5, -1.9, 2.5], 0.85, 0.85), 0.35),
        add(k.cone([0.0, -2.0, 2.4], [0.0, -3.1, 1.7], 0.8, 0.75), 0.2),
        // the bald head, forehead on the floor
        add(k.ell_r([0.0, -3.75, 1.2], [1.2, 1.35, 1.3], rot(60.0, 0.0, 0.0)), 0.12),
    ];
    let fin = cfg.pick(0.27, 0.42);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.2 * s, -3.6, 1.45], [0.3, 0.42, 0.45]), 0.06)); // ear
        // thigh, shin, and the sole turned up
        o.push(add(k.cone([1.1 * s, 2.6, 2.5], [1.6 * s, -0.4, 1.0], 1.1, 0.85), 0.2));
        o.push(add(k.cone([1.6 * s, -0.4, 0.7], [1.2 * s, 3.5, 0.45], 0.8, 0.6), 0.1));
        o.push(add(k.cone([1.2 * s, 3.5, 0.45], [1.05 * s, 4.5, 1.1], 0.58, 0.5), 0.1));
        // arm along the floor, up to the step
        o.push(add(k.cone([1.75 * s, -1.9, 2.5], [2.9 * s, -3.2, 1.2], 0.72, 0.6), 0.2));
        o.push(add(k.cone([2.9 * s, -3.2, 1.2], [2.2 * s, -4.9, 1.75], 0.58, 0.45), 0.08));
        o.push(add(k.ell([2.15 * s, -5.1, 1.7], [0.6, 0.6, 0.42]), 0.08));
        for d in cfg.choose(vec![-0.45, -0.15, 0.15, 0.45], vec![-0.34, 0.34]) {
            o.push(add(k.cone([2.15 * s + 0.8 * d, -5.3, 1.7], [2.1 * s + 1.3 * d, -6.0, 1.75], fin, fin), 0.03));
        }
        // bracelet
        let (a, b) = (v(2.9 * s, -3.2, 1.2), v(2.2 * s, -4.9, 1.75));
        let q = a.lerp(b, 0.75);
        let d = k.dir(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        o.push(add(Ring(k.at(q), d, 0.5, cfg.pick(0.26, 0.4)), 0.03));
    }
    // the skin: over back and seat, its tail on the floor beside him
    o.push(add(k.ell_r([0.0, 0.7, 3.55], [1.95, 3.1, 1.15], rot(4.0, 0.0, 0.0)), 0.08));
    let t = cfg.pick(0.38, 0.5);
    let tail = [[0.0, 3.6, 3.9], [0.0, 4.3, 3.0], [-0.1, 4.45, 1.4], [-0.9, 4.4, 0.3], [-2.1, 4.0, 0.3], [-2.8, 3.2, 0.3]];
    o.push(add(k.vine(&tail, &[t, t, t, t, t, 1.15 * t]), 0.08));
    if !cfg.fdm {
        // spots of the skin
        let spots = [
            (0.0, -1.2),
            (-0.8, -0.4),
            (0.8, -0.3),
            (0.0, 0.5),
            (-1.0, 1.1),
            (1.0, 1.2),
            (0.0, 2.0),
            (-0.7, 2.7),
            (0.7, 2.6),
        ];
        for (x, y) in spots {
            let q: f64 = 1.0 - (x / 1.95f64).powi(2) - ((y - 0.7) / 3.1f64).powi(2);
            let z = 3.6 + 0.07 * (y - 0.7) + 1.15 * q.max(0.0).sqrt();
            o.push(sub(Ring(k.p(x, y, z), k.dir(0.0, 0.0, 1.0), 0.27, 0.11), 0.02));
        }
    }
    o
}

/// His feather crown, lying on the floor at p: the headband with a boss, the feathers fanned out to the front right.
fn crown(cfg: &Cfg, p: V3) -> Vec<Op> {
    let k = Local::new(p, rot(0.0, 0.0, 38.0), 1.0);
    let t = cfg.pick(1.0, 1.2);
    // sunk below the joints of the floor
    let mut o = vec![add(Ring(k.p(0.0, 0.0, 0.25), k.dir(0.0, 0.0, 1.0), 1.25, cfg.pick(0.5, 0.6)), 0.0)];
    for (i, a) in [-60.0, -30.0, 0.0, 30.0, 60.0f64].into_iter().enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let l = if i % 2 == 0 { 4.3 } else { 3.8 };
        let side = k.dir(c, s, 0.0);
        let at = |r: f64| k.p(r * s, -r * c, 0.15);
        // vane, widest near the tip; the quill as a rib
        o.push(add(FlatCone::new(at(l), at(1.4), 0.72, 0.4, t, side), 0.04));
        if !cfg.fdm {
            o.push(add(Cone(at(1.4) + v(0.0, 0.0, 0.45), at(l) + v(0.0, 0.0, 0.45), 0.24, 0.2), 0.04));
        }
    }
    o.push(add(k.sphere([0.0, -1.45, 0.6], cfg.pick(0.55, 0.65)), 0.05));
    o
}

/// The novice on her toes before the sloth, both hands on the branch that ends in its mouth.
fn novice(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        // tunic: chest, waist, skirt to the knee
        add(k.ell([0.0, 0.0, 9.6], [1.45, 1.05, 1.5]), 0.0),
        add(k.cone([-1.1, 0.0, 10.6], [1.1, 0.0, 10.6], 0.68, 0.68), 0.25),
        add(k.cone([0.0, 0.05, 8.6], [0.0, 0.15, 6.6], 1.05, 1.35), 0.3),
        add(k.cone([0.0, 0.15, 6.6], [0.0, 0.2, 4.6], 1.35, 1.8), 0.15),
        add(Ring(k.p(0.0, 0.05, 8.3), k.dir(0.0, 0.0, 1.0), 1.08, cfg.pick(0.34, 0.5)), 0.05), // sash
        add(k.cone([0.0, 0.0, 11.0], [0.0, -0.25, 12.3], 0.68, 0.68), 0.15),
    ];
    for s in [-1.0, 1.0] {
        // legs on tiptoe
        o.push(add(k.cone([0.75 * s, 0.15, 4.6], [0.8 * s, 0.3, 1.3], 0.78, 0.58), 0.1));
        o.push(add(k.cone([0.8 * s, 0.3, 1.2], [0.9 * s, -0.8, 0.4], 0.62, 0.55), 0.12));
    }
    // branch: the butt below the hands, the tip in the sloth's mouth
    let (a, b) = ([0.0, -1.9, 7.4], [0.0, -7.3, 18.5]);
    let at = |t: f64, x: f64| [x, a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];
    o.push(add(k.cone(a, b, cfg.pick(0.48, 0.62), cfg.pick(0.42, 0.55)), 0.0));
    for (t, s) in cfg.choose(vec![(0.5, 1.0), (0.66, -1.0), (0.8, 1.0), (0.88, -1.0)], vec![(0.5, 1.0), (0.72, -1.0)]) {
        // leaves rise steeply along the branch
        let (q, p) = (at(t, 0.2 * s), at(t + 0.13, 1.45 * s));
        let side = k.dir(0.75, 0.0, -0.6 * s);
        let mid = [(q[0] + p[0]) / 2.0, (q[1] + p[1]) / 2.0, (q[2] + p[2]) / 2.0];
        let th = cfg.pick(0.75, 1.1);
        o.push(add(FlatCone::new(k.at(V3(mid)), k.at(V3(p)), 0.72, 0.36, th, side), 0.03));
        o.push(add(FlatCone::new(k.at(V3(mid)), k.at(V3(q)), 0.72, 0.36, th, side), 0.03));
    }
    // arms and the hands round the wood
    let r = cfg.pick(0.27, 0.42);
    for (s, elbow, t) in [(1.0, [2.35, -1.7, 10.0], 0.4), (-1.0, [-2.4, -0.9, 8.7], 0.15)] {
        let hand = at(t, 0.35 * s);
        o.push(add(k.cone([1.3 * s, 0.0, 10.6], elbow, 0.68, 0.55), 0.2));
        o.push(add(k.cone(elbow, hand, 0.52, 0.42), 0.08));
        o.push(add(k.sphere(hand, 0.62), 0.06));
        for d in cfg.choose(vec![-0.036, 0.0, 0.036], vec![-0.03, 0.03]) {
            let q = at(t + d, 0.0);
            let path = [[0.5 * s, q[1] - 0.2, q[2]], [0.0, q[1] - 0.62, q[2] - 0.3], [-0.55 * s, q[1] - 0.2, q[2]]];
            o.push(add(k.vine(&path, &[r; 3]), 0.02));
        }
    }

    // head, looking up at the sloth
    let h = Local::new(k.p(0.0, -0.45, 13.3), rot(-34.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.1], [1.22, 1.3, 1.35]), 0.12));
    o.push(add(h.ell([0.0, -0.65, -0.75], [0.75, 0.6, 0.55]), 0.2)); // jaw
    o.push(add(h.cone([0.0, -1.2, 0.2], [0.0, -1.45, -0.15], cfg.pick(0.2, 0.32), cfg.pick(0.28, 0.38)), 0.08)); // nose
    // hair: cap, headband, and a braid lying on her back
    o.push(add(h.ell([0.0, 0.25, 0.35], [1.38, 1.3, 1.35]), 0.05));
    o.push(add(h.cone([0.0, 1.0, -0.1], [0.0, 1.3, -0.9], 0.75, 0.6), 0.2));
    o.push(add(Ring(h.p(0.0, 0.1, 0.55), h.dir(0.0, -0.25, 1.0), 1.28, cfg.pick(0.26, 0.4)), 0.03));
    for (i, z) in [12.4, 11.6, 10.8, 10.0, 9.2, 8.4].into_iter().enumerate() {
        o.push(add(k.sphere([0.0, if i == 0 { 1.15 } else { 1.05 }, z], cfg.pick(0.58, 0.66) - 0.02 * i as f64), 0.06));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.2 * s, 0.05, -0.15], [0.26, 0.36, 0.42]), 0.05)); // ear
        o.push(add(h.sphere([0.48 * s, -0.95, 0.15], cfg.pick(0.32, 0.38)), 0.03)); // eye
        if !cfg.fdm {
            o.push(sub(h.sphere([0.48 * s, -1.28, 0.2], 0.13), 0.02));
            // smile
            o.push(sub(h.cone([0.0, -1.3, -0.72], [0.4 * s, -1.13, -0.58], 0.1, 0.09), 0.02));
        }
    }
    if !cfg.fdm {
        // hem of the skirt, stepped
        for a in (0..360).step_by(30) {
            let (s, c) = (a as f64).to_radians().sin_cos();
            o.push(sub(k.cone([1.76 * s, 0.2 - 1.76 * c, 4.7], [1.6 * s, 0.18 - 1.6 * c, 5.6], 0.14, 0.12), 0.03));
        }
    }
    o
}

/// The toucan on the fruit of the bowl, its feet at k: the head thrown back, a berry in the tip of the bill.
fn toucan(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell_r([0.0, 0.3, 2.2], [1.35, 1.35, 1.95], rot(-24.0, 0.0, 0.0)), 0.0),
        add(k.cone([0.0, -0.2, 3.2], [0.0, -0.55, 4.6], 1.05, 0.95), 0.3),
        add(k.ell([0.0, -0.65, 4.9], [1.0, 1.1, 0.98]), 0.15),
        // tail down behind the bowl's fruit
        add(FlatCone::new(k.p(0.0, 2.5, 0.2), k.p(0.0, 1.1, 1.6), 0.75, 0.7, cfg.pick(0.75, 1.1), k.dir(1.0, 0.0, 0.0)), 0.15),
    ];
    // bill: deep, narrow, bent down at the tip
    let b = Local::new(k.p(0.0, -1.3, 4.95), rot(-22.0, 0.0, 0.0), 1.0);
    let bill = [
        ([0.0, 0.0, 0.0], [cfg.pick(0.5, 0.6), 0.9, 0.82]),
        ([0.0, -1.2, 0.08], [cfg.pick(0.46, 0.58), 1.1, 0.75]),
        ([0.0, -2.4, 0.0], [cfg.pick(0.42, 0.55), 1.0, 0.6]),
        ([0.0, -3.2, -0.2], [cfg.pick(0.38, 0.52), 0.6, 0.48]),
    ];
    for (q, e) in bill {
        o.push(add(b.ell(q, e), 0.2));
    }
    o.push(add(b.sphere([0.0, -3.85, -0.35], cfg.pick(0.55, 0.65)), 0.02)); // berry
    let toe = cfg.pick(0.3, 0.45);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.15 * s, 0.55, 2.2], [0.5, 1.15, 1.7], rot(-30.0, 0.0, 0.0)), 0.1)); // wing
        o.push(add(k.cone([0.6 * s, 0.1, 1.0], [0.6 * s, -0.1, 0.1], 0.55, 0.42), 0.12));
        for d in cfg.choose(vec![-0.3, 0.3], vec![0.0]) {
            o.push(add(k.cone([0.6 * s, -0.1, 0.05], [0.6 * s + d, -0.85, -0.1], toe, toe), 0.05));
        }
        o.push(add(k.sphere([0.72 * s, -1.0, 5.15], cfg.pick(0.38, 0.45)), 0.03)); // bare ring of the eye
        if !cfg.fdm {
            o.push(sub(k.sphere([1.08 * s, -1.12, 5.18], 0.14), 0.02));
            o.push(sub(b.cone([0.5 * s, -0.4, -0.12], [0.4 * s, -3.2, -0.3], 0.1, 0.09), 0.02)); // edge of the bill
            for (y, z) in [(0.2, 2.2), (0.8, 1.8)] {
                o.push(sub(k.cone([1.66 * s, y - 0.1, z + 0.7], [1.5 * s, y + 0.5, z - 0.7], 0.12, 0.1), 0.03));
            }
        }
    }
    o
}
