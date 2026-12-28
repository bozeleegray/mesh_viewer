//! Spider Temple (#103), 3x3. Pieces: base, roof.
use crate::geom::{interp, linspace, v, V3};
use crate::kits::cavern::path;
use crate::kits::underdark::{
    ball, cave_plate, crescent, crystal, crystals, filled, fungi, glow_lamp, lathe, portal, shear, spider, turn, urn, web_panel,
    Area, PH,
};
use crate::kits::village::{bx, cone, cylinder, diff, hull, union, CLEAR};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 103;
    let mut rng = Rng::new(seed as u64);
    let (ao, t, zw) = (21.0, 2.8, 42.0);
    let ai = ao - t;
    let legs = (0..8).map(|k| 22.5 + (45 * k) as f64).collect::<Vec<_>>();
    let lim = bx(-37.9, 37.9, -37.9, 37.9, 0.0, 200.0);
    let plate = cave_plate(
        cfg,
        3.0,
        3.0,
        seed,
        &[Area::Disc([0.0, 0.0, 25.5]), Area::Rect([-6.5, 6.5, -38.0, -22.0])],
        &[[-31.5, 0.5, 4.6, 6.0], [18.5, 33.0, 7.0, 3.6]],
        &[
            [-34.5, -34.0, 15.0, 2.8],
            [-29.0, -35.5, 7.0, 1.7],
            [-35.4, -28.4, 9.0, 1.9],
            [34.6, 33.6, 17.0, 2.9],
            [35.4, 27.2, 8.0, 1.8],
            [-34.0, 35.0, 9.0, 2.0],
            [35.2, -35.0, 10.0, 2.1],
            [1.5, 35.5, 8.0, 1.9],
        ],
        Vec::new(),
        0.7,
        0.2,
    );
    let platf = union(&[oct(24.4, PH - 0.5, 1.7, None), oct(24.4, PH + 1.19, 0.6, Some(23.8))]);
    let fz = PH + 1.8;
    let (mut parts, mut cuts) = (vec![plate, platf, oct(ao, fz - 0.2, zw - fz + 0.2, None)], Vec::new());
    // string course, base moulding and cornice
    parts.extend([
        oct(ao + 0.9, fz - 0.1, 2.2, None),
        oct(ao + 0.9, fz + 2.09, 0.9, Some(ao)),
        oct(ao, zw - 4.2, 1.0, Some(ao + 1.0)),
        oct(ao + 1.0, zw - 3.21, 3.21, None),
    ]);
    cuts.extend([oct(ai, fz, 50.0, None), oct(ai, zw - 1.8, 1.81, Some(ai + 1.8))]);
    let (ps, pc) = portal(cfg, 12.0, 31.0, -ao - 2.2, -ao + 1.0, fz, 0.0, "none");
    parts.push(&ps ^ &bx(-50.0, 50.0, -50.0, 50.0, 0.0, zw));
    cuts.push(pc);
    let mut webs = Vec::new();
    // web tracery windows with a blind order round them
    for a in [45, 90, 135, 180, 225, 270, 315] {
        let (w, h, z) = (8.6, 25.0, fz + 8.0);
        let fr = pointed_shape(cfg, 0.0, z, w, h, -ao - 0.7, -ai, 1.5, None);
        let sill = hull(&[
            bx(-w / 2.0 - 2.2, w / 2.0 + 2.2, -ao - 1.5, -ai, z - 1.6, z + 0.05),
            bx(-w / 2.0 - 1.4, w / 2.0 + 1.4, -ao + 0.3, -ai, z - 3.6, z - 3.5),
        ]);
        parts.push(turn(&union(&[fr, sill]), 0.0, 0.0, a as f64));
        parts.push(if a % 90 != 0 {
            turn(&spider(cfg, 1.9, -0.8, 0.5).translate(0.0, -ao, z - 5.6 + 0.2), 0.0, 0.0, a as f64)
        } else {
            turn(&crescent(cfg, 1.6, -0.8, 0.5, 90.0).translate(0.0, -ao, z - 5.2), 0.0, 0.0, a as f64)
        });
        cuts.push(turn(&pointed_shape(cfg, 0.0, z, w, h, -ao - 5.0, -ai + 3.0, 0.0, None), 0.0, 0.0, a as f64));
        webs.push(turn(&web_panel(cfg, w, h, z, -ao + 0.5, -ao + 1.9, 0.0, 11, 3, 0.4, Some(z + h * 0.52)), 0.0, 0.0, a as f64));
    }
    let base = diff(&union(&parts), &cuts);
    // floor: a web inlay
    let g = cfg.pick(0.35, 0.5);
    let mut inlay = (0..8)
        .map(|k| turn(&bx(-g / 2.0, g / 2.0, -ai - 1.0, -1.8, fz - 0.4, fz + 1.0), 0.0, 0.0, 22.5 + (45 * k) as f64))
        .collect::<Vec<_>>();
    inlay.extend(
        [2.6, 6.2, 9.8, 13.4]
            .into_iter()
            .map(|q| &oct(q + g / 2.0, fz - 0.4, 2.0, None) - &oct(q - g / 2.0, fz - 1.0, 4.0, None)),
    );
    let mut base = diff(&base, &[union(&inlay)]);
    // tibiae: lower part of the eight leg buttresses, standing on claw feet
    for a in legs.iter().copied() {
        let low = leg(&[v(36.2, PH - 0.4, 2.0), v(35.2, 6.0, 1.5), v(33.8, 22.0, 1.9), v(31.2, zw, 2.4)], 3.8);
        let toes = union(
            &[-1.0, 1.0]
                .into_iter()
                .map(|s| {
                    hull(&[
                        ball(cfg, 0.0, -35.4, PH + 2.0, 1.6, [1.0, 1.0, 1.0], 14),
                        ball(cfg, s * 2.8, -36.4, PH + 0.3, 0.9, [1.0, 1.0, 1.0], 12),
                    ])
                })
                .collect::<Vec<_>>(),
        );
        let spur = union(
            &[0.0, 8.0, 16.0]
                .into_iter()
                .map(|dz| {
                    hull(&[
                        bx(-0.8, 0.8, -34.4 + dz * 0.12, -31.8 + dz * 0.12, 13.0 + dz, 16.0 + dz),
                        bx(-0.45, 0.45, -36.6 + dz * 0.12, -36.0 + dz * 0.12, 16.6 + dz, 17.2 + dz),
                    ])
                })
                .collect::<Vec<_>>(),
        );
        // flying strut
        let tie = hull(&[bx(-1.3, 1.3, -ao - 2.4, -ao - 0.6, 17.0, 22.0), bx(-1.3, 1.3, -33.4, -31.8, 28.0, 32.6)]);
        base = union(&[base.clone(), turn(&union(&[low, toes, spur, tie]), 0.0, 0.0, a)]);
        base = union(&[
            base.clone(),
            turn(
                &hull(&[bx(-1.9, 1.9, -ao - 2.6, -ao - 0.6, fz, 20.0), bx(-1.3, 1.3, -ao - 2.6, -ao - 0.6, 23.0, 23.5)]),
                0.0,
                0.0,
                a,
            ),
        ]);
    }
    // altar, idol, kneeling stones, braziers
    let (ax, ay) = (0.0, 10.2);
    let mut inside = vec![
        oct(6.6, fz - 0.2, 1.7, None).translate(ax, ay, 0.0),
        bx(-7.0, 7.0, ay - 3.0, ay + 4.4, fz + 1.3, fz + 6.4),
        hull(&[bx(-7.0, 7.0, ay - 3.0, ay + 4.4, fz + 5.6, fz + 5.7), bx(-7.8, 7.8, ay - 3.8, ay + 5.2, fz + 6.4, fz + 7.4)]),
        idol(cfg, ax, ay + 1.2, fz + 7.4),
        &web_panel(cfg, 8.0, 7.6, fz + 1.4, ay - 3.5, ay - 2.8, 0.0, 8, 2, 0.0, None)
            ^ &bx(-6.0, 6.0, -50.0, 50.0, fz + 1.3, fz + 6.2),
    ];
    for s in [-1.0, 1.0] {
        for y in [-7.6, -2.0, 3.6] {
            inside.push(hull(&[
                bx(s * 8.4 - 3.0, s * 8.4 + 3.0, y - 1.7, y + 1.7, fz - 0.2, fz + 1.9),
                bx(s * 8.4 - 2.4, s * 8.4 + 2.4, y - 1.1, y + 1.1, fz + 2.5, fz + 2.6),
            ]));
            inside.push(crescent(cfg, 1.0, 0.0, 0.9, 90.0).rotate(90.0, 0.0, 0.0).translate(s * 8.4, y - 0.1, fz + 2.3));
        }
        inside.push(glow_lamp(cfg, s * 10.4, 11.0, fz, 10.0));
        inside.push(urn(cfg, s * 13.6, 6.0, fz, 1.6, 4.6));
    }
    let grow = vec![
        fungi(cfg, -28.0, 17.5, PH + 0.2, &mut rng, 6, 1.0, 3.2),
        crystals(cfg, 27.5, 17.0, PH, 7, 12.0, &mut rng, 1.5, 2.4, 26.0),
        crystals(cfg, -15.0, 34.4, PH, 6, 9.0, &mut rng, 1.3, 2.4, 26.0),
        fungi(cfg, 31.0, -4.0, PH + 0.2, &mut rng, 6, 1.0, 3.2),
        glow_lamp(cfg, -10.0, -34.2, PH, 12.0),
        glow_lamp(cfg, 10.0, -34.2, PH, 12.0),
        crystals(cfg, 26.8, -30.4, PH, 5, 8.0, &mut rng, 1.3, 2.4, 26.0),
        fungi(cfg, -21.0, -33.2, PH + 0.2, &mut rng, 5, 0.9, 3.2),
        bx(-7.4, 7.4, -27.4, -23.0, PH - 0.3, PH + 0.9),
        path(&[[0.0, -31.0], [-1.2, -35.0], [2.4, -33.6]], &mut rng, PH, [1.9, 2.7]),
    ];
    let base = &union(&[vec![base.clone()], webs, inside, grow].concat()) ^ &lim;
    // roof: vaulted abdomen, head over the door, thighs of the eight legs
    let out = vec![
        [ao + 1.0, zw],
        [ao + 1.0, zw + 1.4],
        [ao - 0.2, zw + 2.6],
        [19.6, 52.0],
        [16.8, 60.0],
        [12.0, 67.5],
        [6.4, 74.0],
        [2.0, 79.0],
        [1.0, 84.0],
    ];
    let inn = vec![
        [ai - 2.6, zw - 3.1],
        [ai - 2.6, zw - 0.3],
        [ai - 0.8, zw + 3.4],
        [16.6, 52.0],
        [13.6, 60.0],
        [8.8, 66.6],
        [3.4, 72.4],
        [0.1, 75.8],
    ];
    let lip = union(&[oct(ai - CLEAR, zw - 3.0, 3.01, None), oct(ai - CLEAR, zw - 1.8, 1.81, Some(ai - CLEAR + 1.8))]);
    let shell = union(&[oct_loft(&out), lip]);
    let r_at = |z: f64| {
        interp(z, &out.iter().copied().map(|p| p[1]).collect::<Vec<_>>(), &out.iter().copied().map(|p| p[0]).collect::<Vec<_>>())
    };
    let k8 = 1.0 / (PI / 8.0).cos();
    let mut add_ = Vec::new();
    // ridge ribs up the angles
    for a in legs.iter().copied() {
        let pts = linspace(zw + 3.0, 82.0, 12).map(|z| [r_at(z) * k8, z]).collect::<Vec<_>>();
        add_.push(turn(
            &union(
                &pts[..pts.len() - 1]
                    .iter()
                    .copied()
                    .zip(pts[1..].iter().copied())
                    .map(|([r0, z0], [r1, z1])| {
                        hull(&[
                            bx(-0.9, 0.9, -r0 - 0.7, -r0 + 1.4, z0, z0 + 0.02),
                            bx(-0.9, 0.9, -r1 - 0.7, -r1 + 1.4, z1, z1 + 0.02),
                        ])
                    })
                    .collect::<Vec<_>>(),
            ),
            0.0,
            0.0,
            a,
        ));
        let up = leg(&[v(31.2, zw, 2.4), v(29.0, 56.0, 2.5), v(27.4, 65.0, 2.7), v(25.0, 70.0, 1.6)], 3.8);
        let r0 = r_at(57.0) * k8 - 1.0;
        let fem = hull(&[bx(-1.9, 1.9, -r0 - 0.4, -r0 + 1.2, 53.0, 60.0), bx(-1.5, 1.5, -28.6, -26.4, 63.0, 70.0)]);
        let fem = &fem + &hull(&[bx(-1.0, 1.0, -r0 - 0.4, -r0 + 1.2, 53.0, 61.2), bx(-0.8, 0.8, -28.6, -26.4, 63.0, 71.2)]);
        let kn = union(&[
            ball(cfg, 0.0, -27.0, 67.0, 3.0, [0.8, 1.0, 1.1], 20),
            hull(&[bx(-0.8, 0.8, -28.6, -26.4, 68.0, 70.0), bx(-0.45, 0.45, -28.6, -28.0, 73.6, 74.2)]),
        ]);
        add_.push(turn(&union(&[up, fem, kn]), 0.0, 0.0, a));
    }
    // abdomen bands
    for [z, d] in [[49.5, 0.6], [57.0, 0.6], [64.0, 0.6]] {
        let r = r_at(z);
        add_.push(union(&[oct(r + 0.1, z - 0.8, 0.8, Some(r + d)), oct(r + d, z - 0.01, 0.9, Some(r_at(z + 0.9) - 0.1))]));
    }
    // chevron marks and blind crescents between the ribs
    for a in (0..360).step_by(45) {
        for [z, s] in [[53.5, cfg.pick(1.0, 1.25)], [60.8, cfg.pick(0.85, 1.1)]] {
            if a == 0 {
                continue;
            }
            let sl = (r_at(z - 2.0) - r_at(z + 2.0)) / 4.0;
            let m = shear(&crescent(cfg, 2.6 * s, -0.9, 1.2, -90.0), sl, 0.0);
            add_.push(turn(&m.translate(0.0, -r_at(z), z), 0.0, 0.0, a as f64));
        }
    }
    let head = union(&[
        lathe(
            cfg,
            &[[0.0, zw], [5.6, zw], [7.6, zw + 2.4], [8.0, zw + 6.0], [6.8, zw + 10.5], [4.0, zw + 13.6], [0.0, zw + 14.6]],
            0.0,
            0.0,
            0.0,
            48,
        )
        .scale(1.0, 0.95, 1.0)
        .translate(0.0, -21.0, 0.0),
        hull(&[
            ball(cfg, 0.0, -19.0, zw + 9.0, 5.0, [1.0, 1.0, 1.0], 20),
            ball(cfg, 0.0, -10.0, zw + 14.0, 5.0, [1.0, 1.0, 1.0], 20),
        ]),
    ]);
    let mut eyes = Vec::new();
    for V3([q, dz, r]) in [v(1.5, 5.2, 1.25), v(4.1, 6.4, 1.0), v(1.4, 9.2, 0.9), v(3.6, 9.6, 0.8)] {
        for s in [-1.0, 1.0] {
            let rr = if dz < 8.0 { 7.55 } else { 6.7 };
            let y = -21.0 - (rr * rr - q * q).max(0.1).sqrt() * 0.95;
            eyes.push(ball(cfg, s * q, y, zw + dz, r, [1.0, 1.0, 1.0], 20));
        }
    }
    let jaws = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull(&[
                bx(s * 2.0 - 1.4, s * 2.0 + 1.4, -27.6, -24.0, zw, zw + 3.4),
                bx(s * 2.0 - 1.0, s * 2.0 + 1.0, -29.2, -24.0, zw, zw + 1.4),
            ])
        })
        .collect::<Vec<_>>();
    let roof = diff(
        &union(&[vec![shell], add_, vec![head], eyes, jaws].concat()),
        &[oct_loft(&[vec![[ai - 2.6, zw - 9.0]], inn[..1].to_vec(), inn[1..].to_vec()].concat())],
    );
    // vault ribs inside
    let mut ribs = Vec::new();
    let ri = |z: f64| {
        interp(z, &inn.iter().copied().map(|p| p[1]).collect::<Vec<_>>(), &inn.iter().copied().map(|p| p[0]).collect::<Vec<_>>())
    };
    for a in legs.iter().copied() {
        let pts = linspace(zw - 1.0, 76.6, 11).map(|z| [ri(z) * k8, z]).collect::<Vec<_>>();
        ribs.push(turn(
            &union(
                &pts[..pts.len() - 1]
                    .iter()
                    .copied()
                    .zip(pts[1..].iter().copied())
                    .map(|([r0, z0], [r1, z1])| {
                        hull(&[
                            bx(-0.8, 0.8, -r0 - 1.0, -r0 + 1.0, z0, z0 + 0.02),
                            bx(-0.8, 0.8, -r1 - 1.0, -(r1 - 1.0).min(r1), z1, z1 + 0.02),
                        ])
                    })
                    .collect::<Vec<_>>(),
            ),
            0.0,
            0.0,
            a,
        ));
    }
    let crown = [
        vec![crystal(cfg, 0.0, 0.0, 83.0, 1.5, 9.0, 0.0, 0.0, 0.0)],
        [30, 150, 270]
            .into_iter()
            .map(|a| turn(&crystal(cfg, 0.0, -1.0, 81.5, 1.0, 5.5, 24.0, 0.0, 0.0), 0.0, 0.0, a as f64))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let roof = union(&[vec![roof.clone()], crown, vec![&union(&ribs) ^ &oct_loft(&out)]].concat());
    // fangs hang on the portal below the head
    let fangs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull(&[
                bx(s * 6.4 - 1.0, s * 6.4 + 1.0, -ao - 3.4, -ao - 1.0, 36.0, 39.6),
                bx(s * 5.2 - 0.5, s * 5.2 + 0.5, -ao - 3.4, -ao - 2.2, 30.4, 31.0),
            ])
        })
        .collect::<Vec<_>>();
    let base = union(&[vec![base.clone()], fangs].concat());
    filled(vec![("base", base), ("roof", &roof ^ &lim)])
}

/// Regular octagonal prism or frustum about the z axis by apothem, one flat face to the front.
fn oct(ap: f64, z: f64, h: f64, ap2: Option<f64>) -> Manifold {
    let k = 1.0 / (PI / 8.0).cos();
    cylinder(h, ap * k, ap2.unwrap_or(ap) * k, 8).rotate(0.0, 0.0, 22.5).translate(0.0, 0.0, z)
}

/// Octagonal solid through [(apothem, z), ...].
fn oct_loft(prof: &[[f64; 2]]) -> Manifold {
    union(
        &prof[..prof.len() - 1]
            .iter()
            .copied()
            .zip(prof[1..].iter().copied())
            .map(|([a, z], [b, zb])| oct(a, z, zb - z + 0.01, Some(b)))
            .collect::<Vec<_>>(),
    )
}

/// Spider leg in the plane y < 0, x = 0: nodes [(radius, z, half depth), ...] joined by faceted limbs.
fn leg(nodes: &[V3], w: f64) -> Manifold {
    let node = |r: f64, z: f64, d: f64, k: f64| {
        return hull(&[
            bx(-w / 2.0 * k, w / 2.0 * k, -r - d * 0.55, -r + d * 0.55, z - 0.02, z + 0.02),
            bx(-w / 2.0 * k * 0.55, w / 2.0 * k * 0.55, -r - d, -r + d, z - 0.02, z + 0.02),
        ]);
    };
    union(
        &nodes[..nodes.len() - 1]
            .iter()
            .copied()
            .zip(nodes[1..].iter().copied())
            .map(|(a, b)| hull(&[node(a[0], a[1], a[2], 1.0), node(b[0], b[1], b[2], 1.0)]))
            .collect::<Vec<_>>(),
    )
}

/// Altar idol: a spider rearing on eight legs, a crescent on its back.
fn idol(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.75);
    let mut out = vec![
        ball(cfg, 0.0, 1.6, z + 9.0, 3.4, [0.85, 0.8, 1.2], 20),
        ball(cfg, 0.0, -1.0, z + 5.6, 2.2, [1.0, 1.0, 1.05], 20),
        ball(cfg, 0.0, -2.4, z + 4.2, 1.3, [1.0, 1.0, 1.0], 20),
        cone(0.0, 0.8, z - 0.2, 1.7, 1.4, 6.0, 24),
        crescent(cfg, 1.9, -0.9, 0.6, 90.0).translate(0.0, -0.9, z + 10.2),
    ];
    out.extend([-1.0, 1.0].into_iter().flat_map(|s| {
        [[0.45, 0.0], [0.8, 0.55]]
            .into_iter()
            .map(move |[q, dz]| ball(cfg, s * q, -3.3 + 0.35 * (s * q).abs(), z + 4.6 + dz, 0.42, [1.0, 1.0, 1.0], 10))
    }));
    for s in [-1.0, 1.0] {
        out.push(hull(&[
            ball(cfg, s * 0.7, -3.0, z + 3.6, 0.6, [1.0, 1.0, 1.0], 10),
            ball(cfg, s * 0.5, -3.4, z + 2.0, 0.4, [1.0, 1.0, 1.0], 10),
        ]));
        for [kx, ky, kz, fx, fy] in
            [[4.2, -3.4, 9.0, 5.2, -4.4], [5.4, -1.4, 10.0, 6.8, -1.8], [5.4, 1.2, 10.0, 6.8, 1.6], [4.2, 3.2, 9.0, 5.4, 3.6]]
        {
            let (a, k, f) = (v(s * 1.4, -0.8 + 0.25 * ky, z + 5.8), v(s * kx, ky, z + kz), v(s * fx, fy, z - 0.2));
            out.extend([
                hull(&[
                    ball(cfg, a[0], a[1], a[2], r * 1.25, [1.0, 1.0, 1.0], 12),
                    ball(cfg, k[0], k[1], k[2], r * 1.1, [1.0, 1.0, 1.0], 12),
                ]),
                hull(&[
                    ball(cfg, k[0], k[1], k[2], r * 1.1, [1.0, 1.0, 1.0], 12),
                    ball(cfg, f[0], f[1], f[2], r, [1.0, 1.0, 1.0], 12),
                ]),
            ]);
        }
    }
    union(&out).translate(x, y, 0.0)
}
