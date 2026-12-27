//! Parts shared by the Infernal City.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::steppe_camp::wagons_chain;
use crate::kits::underdark::{ball, frustum, inset, lathe, lava, polar, seat_hole, seat_plate, turn};
use crate::kits::village::{
    add2, arange, at, bx, ccw, chain, cone, cyl, cyl_x, cyl_y, cylinder, diff, face_mut, face_ops, hull, hull_points, len2,
    mean2, minmax, nonzero, revolve, rod, scale2, section, section_bounds, sign, solid, sub2, union, voronoi, G,
};
use crate::kits::village_join::dogbone_clip;
use crate::kits::village_props::skull;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field};
use crate::{Cfg, Manifold};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

pub const C8: f64 = 0.923879532511;
/// ground plate top
pub const PH: f64 = 2.0;
/// wall-walk height of the gatehouse and every wall module
pub const WALK: f64 = 36.0;
/// socket depth below the top
pub const DOG_D: f64 = 3.0;
/// dog-bone bar width (clip, before clearance)
pub const DOG_BAR: f64 = 2.4;
/// dog-bone end radius
pub const DOG_R: f64 = 2.2;
/// end face to the center of the round end
pub const DOG_L: f64 = 4.0;
/// plate top
pub const ZG: f64 = 2.0;
pub const FACES: [&str; 4] = ["front", "back", "left", "right"];
/// stall: width, depth to the back of its wall
pub const SD: f64 = 11.0;
/// back wall
pub const WT: f64 = 2.4;
/// crust seeds along one grid square, all 2.9 mm in, so that the cracks meet the edge square
pub const EDGE: [f64; 4] = [2.9, 10.1, 15.3, 22.5];
/// molten surface; the crust plates along a tile edge stand at PH
pub const LAVA: f64 = 1.25;

/// Octagonal prism or frustum of apothem a (a2 at the top), flat sides to the axes.
pub fn octagon(x: f64, y: f64, z0: f64, z1: f64, a: f64, a2: Option<f64>) -> Manifold {
    let r = a / C8;
    cylinder(
        z1 - z0,
        r,
        match a2 {
            Some(a2) => a2 / C8,
            None => r,
        },
        8,
    )
    .rotate(0.0, 0.0, 22.5)
    .translate(x, y, z0)
}

/// Rectangle as a CrossSection.
pub fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> CrossSection {
    section(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

/// Jagged polyline from p to q for `crack`.
pub fn jag(p: [f64; 2], q: [f64; 2], rng: &mut Rng, n: usize, amp: f64) -> Vec<[f64; 2]> {
    let d = sub2(q, p);
    let u = scale2(d, 1.0 / len2(d));
    (0..=n)
        .map(|i| {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let e = if 0 < i && i < n { rng.uniform(0.4, 1.0) * amp * side } else { 0.0 };
            add2(add2(p, scale2(d, i as f64 / n as f64)), [-u[1] * e, u[0] * e])
        })
        .collect()
}

/// Irregular polygonal cells about `size` across that fill the outline cs, `gap` apart.
pub fn cells(cs: &CrossSection, size: f64, rng: &mut Rng, gap: f64) -> Vec<CrossSection> {
    let [x0, y0, x1, y1] = section_bounds(cs);
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for (j, y) in arange(y0 - 2.0 * size, y1 + 2.0 * size, size * 0.87).into_iter().enumerate() {
        for x in arange(x0 - 2.0 * size + (if j % 2 != 0 { size / 2.0 } else { 0.0 }), x1 + 2.0 * size, size) {
            pts.push([x + rng.uniform(-0.24, 0.24) * size, y + rng.uniform(-0.24, 0.24) * size]);
        }
    }
    let regs = voronoi(&pts);
    let mut out: Vec<CrossSection> = Vec::new();
    for reg in &regs {
        if !!reg.is_empty() {
            continue;
        }
        let q = section(reg);
        let q = &q.offset(-gap / 2.0, JoinType::Miter, 2.0, 0) ^ cs;
        // drop parts under 1.1 mm wide
        let q = &q.offset(-0.55, JoinType::Miter, 2.0, 0).offset(0.55, JoinType::Miter, 2.0, 0) ^ cs;
        if q.area() > 1.6 {
            out.push(q);
        }
    }
    out
}

pub fn extrude(cs: &CrossSection, z0: f64, z1: f64) -> Manifold {
    Manifold::extrude(cs, z1 - z0).translate(0.0, 0.0, z0)
}

/// Basalt cells standing on a bed 0.45 mm below z, their tops from z to z + rise.
pub fn pave(cfg: &Cfg, cs: &CrossSection, z: f64, rng: &mut Rng, size: f64, rise: f64) -> Manifold {
    let gap = cfg.pick(0.4, 0.6);
    union(&cells(cs, size, rng, gap).into_iter().map(|q| extrude(&q, z - 0.6, z + rng.uniform(0.0, rise))).collect::<Vec<_>>())
}

/// Cutter: a jagged glowing crack of half-round section along pts in a floor at z, tapering to both ends.
pub fn crack(pts: &[[f64; 2]], z: f64, w: f64, dep: f64) -> Manifold {
    let n = pts.len();
    let r = (0..n).map(|i| (w / 2.0 * (PI * (i as f64 + 0.6) / (n as f64 + 0.2)).sin()).max(0.35)).collect::<Vec<_>>();
    let b = pts
        .iter()
        .copied()
        .zip(r.iter().copied())
        .map(|([x, y], q)| cone(x, y, z - dep, q * 0.7, q * 1.25, dep + 1.5, 10))
        .collect::<Vec<_>>();
    union(&b.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Ground plate of nx x ny squares paved with basalt cells. cracks: polylines for `crack`; skip: CrossSection
/// left unpaved (the plate bed there is 0.45 mm lower), for walls and pools.
pub fn basalt_plate(
    cfg: &Cfg,
    nx: f64,
    ny: f64,
    rng: &mut Rng,
    cracks: &[Vec<[f64; 2]>],
    skip: Option<&CrossSection>,
    size: f64,
    inset: f64,
    top: f64,
) -> Manifold {
    let (hx, hy) = (nx * G / 2.0 - inset, ny * G / 2.0 - inset);
    let b = 0.6;
    let slab = hull(&[bx(-hx, hx, -hy, hy, 0.0, top - 0.45 - b), bx(-hx + b, hx - b, -hy + b, hy - b, 0.0, top - 0.45)]);
    let mut area = rect(-hx + b + 0.2, hx - b - 0.2, -hy + b + 0.2, hy - b - 0.2);
    if let Some(skip) = skip {
        area = &area - &skip;
    }
    diff(
        &union(&[slab, pave(cfg, &area, top, rng, size, 0.25)]),
        &cracks.iter().map(|c| crack(c, top + 0.1, 1.3, 0.9)).collect::<Vec<_>>(),
    )
}

/// Columnar-basalt relief for a face of length L from z0 to z1: upright prismatic columns, broken across at
/// irregular heights, each length standing proud by its own amount. cuts: solids taken out of it.
pub fn basalt_face(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    width: [f64; 2],
    seg: [f64; 2],
    proud: [f64; 2],
    cuts: &[Manifold],
) -> Manifold {
    let gap = cfg.pick(0.35, 0.5);
    let mut out: Vec<Manifold> = Vec::new();
    let mut x = -l / 2.0;
    while x < l / 2.0 - 0.01 {
        let mut w = rng.uniform(width[0], width[1]);
        if l / 2.0 - x - w < width[0] * 0.7 {
            w = l / 2.0 - x;
        }
        let (a, b) = (x + gap / 2.0, x + w - gap / 2.0);
        let mut z = z0;
        while z < z1 - 0.01 {
            let mut h = rng.uniform(seg[0], seg[1]);
            if z1 - z - h < seg[0] * 0.6 {
                h = z1 - z;
            }
            let p = rng.uniform(proud[0], proud[1]);
            let k = (b - a) * rng.uniform(0.18, 0.32);
            let prof = vec![[a, 0.3], [a, -0.35 * p], [a + k, -p], [b - k, -p], [b, -0.35 * p], [b, 0.3]];
            out.push(extrude(&section(&ccw(&prof)), z + gap / 2.0, z + h - gap / 2.0));
            z += h;
        }
        x += w;
    }
    if !cuts.is_empty() {
        diff(&union(&out), &cuts.to_vec())
    } else {
        union(&out)
    }
}

/// basalt_face on the sides of an octagonal tower of apothem a (side k faces k * 45 degrees from the front).
pub fn oct_faces(
    cfg: &Cfg,
    x: f64,
    y: f64,
    a: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    skip: &[f64],
    width: [f64; 2],
    seg: [f64; 2],
    proud: [f64; 2],
) -> Manifold {
    let l = 2.0 * a * (PI / 8.0).tan();
    union(
        &(0..8)
            .filter(|&k| !skip.contains(&(k as f64)))
            .map(|k| {
                turn(&basalt_face(cfg, l, z0, z1, rng, width, seg, proud, &[]).translate(0.0, -a, 0.0), x, y, 45.0 * k as f64)
            })
            .collect::<Vec<_>>(),
    )
}

/// Talon-shaped buttress on a wall foot, face-local (wall at y = 0, ground z = 0): a knuckled finger that comes
/// out of the wall at height h and hooks into the ground `reach` mm in front of it.
pub fn claw_buttress(h: f64, reach: f64, w: f64) -> Manifold {
    let k = vec![
        [0.0, h],
        [-reach * 0.42, h * 0.8],
        [-reach * 0.62, h * 0.62],
        [-reach * 0.55, h * 0.5],
        [-reach * 0.88, h * 0.34],
        [-reach * 0.78, h * 0.22],
        [-reach, h * 0.1],
        [-reach, 0.0],
    ];
    let ws = vec![0.42, 0.82, 1.0, 0.8, 1.05, 0.82, 0.8, 0.62];
    let mut out: Vec<Manifold> = Vec::new();
    for ((([y0, z0], [y1, z1]), a), b) in k[..k.len() - 1]
        .iter()
        .copied()
        .zip(k[1..].iter().copied())
        .zip(ws[..ws.len() - 1].iter().copied())
        .zip(ws[1..].iter().copied())
    {
        out.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [yy, zz, f] in [[0.6, z0, a], [y0 * 0.55, z0, a], [0.6, z1, b], [y1 * 0.55, z1, b]] {
                            list.push(v(s * w * f / 2.0, yy, zz));
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [yy, zz, f] in [[y0, z0, a], [y1, z1, b]] {
                            list.push(v(s * w * f * 0.22, yy, zz));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ));
    }
    union(&out)
}

/// Cutter: the joints of columnar basalt in a flat face (face-local), for faces that must stay flush, such as the
/// ends of wall modules and the sides of a passage.
pub fn basalt_joints(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, dep: f64) -> Manifold {
    let g = cfg.pick(0.35, 0.5);
    let (mut out, mut x) = (Vec::new(), -l / 2.0);
    while x < l / 2.0 - 1.8 {
        let mut w = rng.uniform(3.0, 4.6).min(l / 2.0 - x);
        if l / 2.0 - x - w < 1.8 {
            w = l / 2.0 - x;
        } else {
            out.push(bx(x + w - g / 2.0, x + w + g / 2.0, -1.0, dep, z0, z1));
        }
        let mut z = z0 + rng.uniform(4.0, 11.0);
        while z < z1 - 2.0 {
            out.push(bx(x - g / 2.0, x + w + g / 2.0, -1.0, dep, z - g / 2.0, z + g / 2.0));
            z += rng.uniform(6.0, 13.0);
        }
        x += w;
    }
    &union(&out) ^ &bx(-l / 2.0, l / 2.0, -2.0, dep + 1.0, z0, z1)
}

/// Cutters: basalt joints in the flush end faces at x = +-x, from y0 to y1.
pub fn ends(cfg: &Cfg, x: f64, y0: f64, y1: f64, z1: f64, rng: &mut Rng, sides: [f64; 2]) -> Manifold {
    let yc = (y0 + y1) / 2.0;
    union(
        &sides
            .into_iter()
            .map(|s| turn(&basalt_joints(cfg, y1 - y0, PH + 1.0, z1, rng, 0.4).translate(s * yc, -x, 0.0), 0.0, 0.0, 90.0 * s))
            .collect::<Vec<_>>(),
    )
}

/// Pointed alcove in a front (-Y) face at y: (frame, cutter).
pub fn niche(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, y: f64, dep: f64) -> [Manifold; 2] {
    // the sill reaches down into the ground plate
    let b = 1.4;
    let f = union(&[
        pointed_shape(cfg, u_, z0 - b, w, h + b, y - 0.9, y + 1.0, 1.4, None),
        pointed_shape(cfg, u_, z0 - b, w, h + b, y - 0.5, y + 1.0, 2.6, None),
    ]);
    [f, pointed_shape(cfg, u_, z0, w, h, y - 5.0, y + dep, 0.0, None)]
}

/// Polearm rack against a back wall (wall at +y): rail, foot block and n glaives.
pub fn rack(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, n: i64, h: f64) -> Manifold {
    let mut out = vec![
        bx(x - w / 2.0, x + w / 2.0, y - 1.8, y + 0.4, z - 0.3, z + 1.4),
        bx(x - w / 2.0, x + w / 2.0, y - 1.4, y + 0.4, z + h * 0.56, z + h * 0.56 + 1.4),
    ];
    let r = cfg.pick(0.5, 0.6);
    for i in 0..n {
        let u_ = x + (i as f64 - (n as f64 - 1.0) / 2.0) * (w - 2.4) / (n - 1).max(1) as f64;
        out.push(cyl(u_, y - 0.9, z, r, h * 0.8, 12));
        out.push(hull_points(&{
            let mut list = Vec::new();
            for b in [-1.35, -0.45] {
                for [a, c] in [[-0.5, h * 0.74], [0.5, h * 0.74], [1.3, h * 0.84], [0.9, h * 0.93], [0.0, h], [-0.5, h * 0.9]] {
                    list.push(v(u_ + a, y + b, z + c));
                }
            }
            list
        }));
    }
    union(&out)
}

/// Strokes of the invented mark k in a square of half-size 1.
pub fn mark_lines(k: usize) -> Vec<Vec<[f64; 2]>> {
    match k % 4 {
        //slit eye over three falling drops
        0 => vec![
            vec![
                [-1.0, 0.3],
                [-0.45, 0.72],
                [0.0, 0.85],
                [0.45, 0.72],
                [1.0, 0.3],
                [0.45, -0.1],
                [0.0, -0.22],
                [-0.45, -0.1],
                [-1.0, 0.3],
            ],
            vec![[0.0, 0.5], [0.0, 0.1]],
            vec![[-0.5, -0.55], [-0.5, -0.75]],
            vec![[0.0, -0.65], [0.0, -0.95]],
            vec![[0.5, -0.55], [0.5, -0.75]],
        ],
        //trident over a hanging hook
        1 => vec![
            vec![[0.0, 1.0], [0.0, -0.9]],
            vec![[-0.8, 0.95], [-0.8, 0.4], [-0.45, 0.05], [0.0, -0.05], [0.45, 0.05], [0.8, 0.4], [0.8, 0.95]],
            vec![[-0.55, -0.45], [0.0, -0.9], [0.55, -0.45]],
        ],
        //horned head: two horns on a lozenge
        2 => vec![
            vec![[-0.62, 1.0], [-0.95, 0.55], [-0.75, 0.1], [0.0, -0.05], [0.75, 0.1], [0.95, 0.55], [0.62, 1.0]],
            vec![[0.0, -0.05], [0.42, -0.5], [0.0, -1.0], [-0.42, -0.5], [0.0, -0.05]],
        ],
        //flame in a bowl
        _ => vec![
            vec![[0.0, 1.0], [0.42, 0.35], [0.3, -0.12], [0.0, -0.25], [-0.3, -0.12], [-0.42, 0.35], [0.0, 1.0]],
            vec![[-0.95, -0.1], [-0.65, -0.65], [0.0, -0.88], [0.65, -0.65], [0.95, -0.1]],
        ],
    }
}

/// Invented infernal mark k (0-3) of radius r about (0, 0), face-local relief from y0 to y1; ring: a rim round it.
pub fn mark(cfg: &Cfg, k: usize, r: f64, y0: f64, y1: f64, ring: bool, w: Option<f64>) -> Manifold {
    let w = w.unwrap_or((0.2 * r).max(cfg.pick(0.7, 1.05)));
    let mut out: Vec<Manifold> = Vec::new();
    let q = r * (if ring { 0.68 } else { 1.0 });
    for line in mark_lines(k) {
        let d = line.iter().copied().map(|[a, b]| cyl_y(a * q, b * q, w / 2.0, y0, y1, 12)).collect::<Vec<_>>();
        for (a, b) in d.windows(2).map(|w| (&w[0], &w[1])) {
            out.push(hull(&[a.clone(), b.clone()]));
        }
    }
    if ring {
        out.push(&cyl_y(0.0, 0.0, r, y0, y1, cfg.seg(40)) - &cyl_y(0.0, 0.0, r - w, y0 - 1.0, y1 + 1.0, cfg.seg(40)));
    }
    union(&out)
}

/// Horned heater shield with a mark, hung on a back wall (wall at +y).
pub fn shield(cfg: &Cfg, x: f64, y: f64, z: f64, k: usize, r: f64) -> Manifold {
    let s = vec![
        [-0.9, 0.7],
        [-0.75, 1.15],
        [-0.3, 0.85],
        [0.0, 1.0],
        [0.3, 0.85],
        [0.75, 1.15],
        [0.9, 0.7],
        [0.7, -0.4],
        [0.0, -1.3],
        [-0.7, -0.4],
    ];
    let cs = section(&s.iter().rev().cloned().map(|[a, b]| [a * r, b * r]).collect::<Vec<_>>());
    let m = Manifold::extrude(&cs, 1.3).rotate(90.0, 0.0, 0.0).translate(x, y + 0.4, z);
    union(&[m, mark(cfg, k, r * 0.62, y - 1.4, y, false, None).translate(x, 0.0, z)])
}

/// Horn along a smooth curve through pts, tapering from r0 to r1; rings: growth rings on the lower part.
pub fn horn(cfg: &Cfg, pts: &[V3], r0: f64, r1: f64, rings: usize, seg: usize, power: f64) -> Manifold {
    let last = pts.len() - 1;
    let n = if cfg.draft { 3 } else { 5 } * last;
    let mut q = vec![pts[0] * 2.0 - pts[1]];
    q.extend(pts);
    q.push(pts[last] * 2.0 - pts[last - 1]);
    let c: Vec<V3> = (0..=n)
        .map(|k| {
            let u = last as f64 * k as f64 / n as f64;
            let i = (u as usize).min(last - 1);
            let f = u - i as f64;
            let [a, b, c, d] = [q[i], q[i + 1], q[i + 2], q[i + 3]];
            let curve =
                b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * f.powi(2) + (b * 3.0 - a - c * 3.0 + d) * f.powi(3);
            curve * 0.5
        })
        .collect();
    let r: Vec<f64> = (0..=n).map(|k| r0 + (r1 - r0) * (k as f64 / n as f64).powf(power)).collect();
    let b: Vec<Manifold> = c.iter().zip(&r).map(|(p, &r)| ball(cfg, p[0], p[1], p[2], r, [1.0; 3], seg)).collect();
    let mut out: Vec<Manifold> = b.windows(2).map(hull).collect();
    for k in 0..rings {
        let f = 0.12 + 0.62 * k as f64 / rings.max(1) as f64;
        let i = ((f * n as f64) as usize).min(n - 1);
        let d = c[i + 1] - c[i];
        let d = d / d.len();
        let w = cfg.pick(0.35, 0.55);
        let m = union(&[
            cylinder(w, r[i] * 0.95, r[i] + 0.32, seg),
            cylinder(w, r[i] + 0.32, r[i] * 0.95, seg).translate(0.0, 0.0, w - 0.01),
        ]);
        let m = m.rotate(0.0, d[2].clamp(-1.0, 1.0).acos().to_degrees(), d[1].atan2(d[0]).to_degrees());
        out.push(at(&m, c[i]));
    }
    union(&out)
}

/// Horned skull resting on z, facing the front, about 2 s wide. Resin: grooves part the 1.24 s wide jaw into up to five equal
/// teeth, as many as stay as wide as the minimum feature, and none below three.
pub fn horned_skull(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64, horns: bool) -> Manifold {
    let m = vec![
        ball(cfg, 0.0, 0.15 * s, 1.25 * s, s, [0.92, 1.05, 0.92], 24),
        hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for [yy, zz] in [[-0.95, 0.85], [-0.95, 0.12], [0.2, 0.9], [0.1, 0.0]] {
                    list.push(v(q * s * 0.62, yy * s, zz * s));
                }
            }
            list
        }),
        hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for [yy, zz] in [[-0.82, 1.5], [-0.7, 1.75], [0.1, 1.6], [0.1, 1.0], [-0.75, 1.15]] {
                    list.push(v(q * s * 0.8, yy * s, zz * s));
                }
            }
            list
        }),
    ];
    let mut cut = [
        [-1.0, 1.0]
            .into_iter()
            .map(|q| ball(cfg, q * s * 0.4, -s * 0.98, s * 1.18, s * 0.27, [1.0, 1.2, 0.9], 14))
            .collect::<Vec<_>>(),
        vec![hull_points(&{
            let mut list = Vec::new();
            for yy in [-1.5, -0.8] {
                for [a, zz] in [[-0.14, 0.66], [0.14, 0.66], [0.0, 0.95]] {
                    list.push(v(a * s, yy * s, zz * s));
                }
            }
            list
        })],
    ]
    .concat();
    if !cfg.fdm {
        let n = ((1.24 * s / (cfg.min_feature() + 0.24)) as i64).min(5);
        if n > 2 {
            for a in (1..n).map(|i| 1.24 * s * (i as f64 / n as f64 - 0.5)) {
                cut.push(bx(a - 0.12, a + 0.12, -1.2 * s, -0.85 * s, 0.05 * s, 0.42 * s));
            }
        }
    }
    let mut m = diff(&union(&m), &cut);
    if horns {
        m = union(
            &[
                vec![m],
                [-1.0, 1.0]
                    .into_iter()
                    .map(|q| {
                        horn(
                            cfg,
                            &[
                                v(q * s * 0.7, 0.0, 1.7 * s),
                                v(q * s * 1.25, -0.1 * s, 2.0 * s),
                                v(q * s * 1.35, -0.15 * s, 2.6 * s),
                                v(q * s * 1.05, -0.1 * s, 3.2 * s),
                            ],
                            s * 0.3,
                            cfg.pick(0.35, 0.5),
                            0,
                            12,
                            1.0,
                        )
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    m.rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Fire: one tall twisting tongue among n - 1 shorter ones that lean outward from a common root.
pub fn flame(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64, rng: &mut Rng, n: i64) -> Manifold {
    let tip = cfg.pick(0.35, 0.5);
    let mut out = vec![ball(cfg, x, y, z + r * 0.35, r, [1.0, 1.0, 0.8], 16)];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..n {
        let a = a0 + 360.0 * k as f64 / (n - 1).max(1) as f64;
        let [q, big_h, s] = if k == 0 { [0.0, h, r * 0.62] } else { [r * 0.55, h * rng.uniform(0.45, 0.72), r * 0.42] };
        let b = a + rng.uniform(60.0, 120.0);
        let w = r * 0.42;
        let p = |d: f64, z_: f64, m: f64| {
            let pt = add2(polar(x, y, d, a), polar(0.0, 0.0, w * m, b));
            [pt[0], pt[1], z + z_]
        };
        out.push(horn(
            cfg,
            &[
                V3(p(q, 0.2, 0.0)),
                V3(p(q * 1.35, big_h * 0.35, 0.8)),
                V3(p(q * 1.3, big_h * 0.68, -0.5)),
                V3(p(q * 1.1, big_h, 0.35)),
            ],
            s.max(tip + 0.2),
            tip,
            0,
            12,
            1.0,
        ));
    }
    union(&out)
}

/// Iron fire bowl on a clawed pedestal, with three horns on the rim and a fire.
pub fn brazier(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, h: f64, r: f64, fire: f64) -> Manifold {
    let b = lathe(
        cfg,
        &[
            [0.0, -0.4],
            [r * 0.75, -0.4],
            [r * 0.6, 0.9],
            [r * 0.32, 1.8],
            [r * 0.32, h - r * 0.9 - 0.6],
            [r * 0.5, h - r * 0.9],
            [r, h - r * 0.4],
            [r, h],
            [0.0, h],
        ],
        x,
        y,
        z,
        32,
    );
    let hs = [60.0, 180.0, 300.0]
        .into_iter()
        .map(|a| {
            horn(
                cfg,
                &[
                    {
                        let pt = polar(x, y, r - 0.5, a);
                        v(pt[0], pt[1], z + h - 1.0)
                    },
                    {
                        let pt = polar(x, y, r + 0.1, a);
                        v(pt[0], pt[1], z + h + 1.2)
                    },
                    {
                        let pt = polar(x, y, r - 0.5, a);
                        v(pt[0], pt[1], z + h + 3.0)
                    },
                ],
                0.75,
                cfg.pick(0.4, 0.5),
                0,
                10,
                1.0,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![b, flame(cfg, x, y, z + h - 0.5, fire, r * 0.72, rng, 5)], hs].concat())
}

/// Merlon block w x d x h standing on z whose top corners run out into two horns, a groove down its face.
pub fn horned_merlon(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d_: f64, h: f64, hl: f64, ang: f64) -> Manifold {
    let r = (d_ * 0.42).max(1.0);
    let b = hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                for [q, zz] in [[0.0, -0.4], [0.0, h * 0.75], [0.7, h]] {
                    list.push(v(s * (w / 2.0 - q), t * (d_ / 2.0 - q * 0.4), zz));
                }
            }
        }
        list
    });
    let b = diff(
        &b,
        &vec![
            bx(-0.35, 0.35, -d_, -d_ / 2.0 + 0.4, 0.6, h + 1.0),
            hull_points(&{
                let mut list = Vec::new();
                for t in [-d_, d_] {
                    for [q, zz] in [[-1.1, h + 0.1], [1.1, h + 0.1], [0.0, h - 1.6]] {
                        list.push(v(q, t, zz));
                    }
                }
                list
            }),
        ],
    );
    let horns = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            horn(
                cfg,
                &[
                    v(s * (w / 2.0 - r), 0.0, h - 1.2),
                    v(s * (w / 2.0 - r * 0.75), 0.0, h + hl * 0.35),
                    v(s * (w / 2.0 - r * 1.1), 0.0, h + hl * 0.72),
                    v(s * (w / 2.0 - r * 2.1), 0.0, h + hl),
                ],
                r,
                cfg.pick(0.4, 0.55),
                0,
                14,
                1.0,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![b], horns].concat()).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Parapet along X with its outer face at y - reach: a 45-degree corbel table, a breast wall and n horned merlons.
pub fn horned_parapet(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y: f64,
    z: f64,
    n: i64,
    t: f64,
    breast: f64,
    corbel: f64,
    reach: f64,
    hl: f64,
    h: f64,
) -> Manifold {
    let yo = y - reach;
    let mut out = vec![bx(x0, x1, yo, yo + t, z - 0.3, z + breast)];
    if reach > 0.0 {
        out.push(hull_points(&{
            let mut list = Vec::new();
            for x in [x0, x1] {
                for [yy, zz] in
                    [[y + 0.4, z - corbel - reach], [y, z - corbel - reach], [yo, z - corbel], [yo, z + 0.1], [y + 0.4, z + 0.1]]
                {
                    list.push(v(x, yy, zz));
                }
            }
            list
        }));
    }
    let p = (x1 - x0) / n as f64;
    for i in 0..n {
        out.push(horned_merlon(cfg, x0 + (i as f64 + 0.5) * p, yo + t / 2.0, z + breast, (p * 0.62).min(7.0), t, h, hl, 0.0));
    }
    let m = (((x1 - x0) / 4.2) as i64).max(3);
    let q = (x1 - x0) / m as f64;
    // a tooth under every bay of the corbel table
    if reach > 0.0 {
        for i in 0..m {
            out.push(hull_points(
                &[
                    {
                        let mut list = Vec::new();
                        for a in [-0.7, 0.7] {
                            for [yy, zz] in [[yo + 0.05, z - corbel + 0.6], [y + 0.4, z - corbel + 0.6]] {
                                list.push(v(x0 + (i as f64 + 0.5) * q + a, yy, zz));
                            }
                        }
                        list
                    },
                    {
                        let mut list = Vec::new();
                        for a in [-0.4, 0.4] {
                            for b in [0.0, 0.7] {
                                list.push(v(x0 + (i as f64 + 0.5) * q + a, y - 0.3 + b, z - corbel - reach - 1.8));
                            }
                        }
                        list
                    },
                ]
                .concat(),
            ));
        }
    }
    union(&out)
}

/// Point (x, z) of the right half of a vkit.pointed_shape outline at t degrees (0 springing, 60 apex).
pub fn arch_point(w: f64, z0: f64, h: f64, t: f64) -> [f64; 2] {
    let zs = z0 + h - w * 3.0_f64.sqrt() / 2.0;
    [-w / 2.0 + w * t.to_radians().cos(), zs + w * t.to_radians().sin()]
}

/// Tooth with its root at (x, y, z), L long, pointing down (or up); lean: shift of the tip in x and y.
pub fn fang(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64, lean: [f64; 2], up: bool) -> Manifold {
    let s = if up { 1 } else { -1 };
    let tip = cfg.pick(0.35, 0.5);
    horn(
        cfg,
        &[
            v(x, y, z - s as f64 * 0.8),
            v(x + lean[0] * 0.25, y + lean[1] * 0.25, z + s as f64 * l * 0.5),
            v(x + lean[0], y + lean[1], z + s as f64 * (l - tip)),
        ],
        r,
        tip,
        0,
        12,
        1.0,
    )
}

/// `steppe_wagons.chain`; s: link size. The default keeps every wire well above the resin minimum of 0.6 mm.
pub fn iron_chain(cfg: &Cfg, p0: V3, p1: V3, sag: f64, s: Option<f64>) -> Manifold {
    wagons_chain(cfg, p0, p1, sag, s.unwrap_or(cfg.pick(1.75, 1.15)))
}

/// Forged spike from p to q with a collar at its foot and a blunt point.
pub fn spike(cfg: &Cfg, p: V3, q: V3, r: f64) -> Manifold {
    let (p, q) = (p, q);
    let d = (q - p) / (q - p).len();
    union(&[
        horn(cfg, &[p - d * 0.6, (p + q) / 2.0, q - d * 0.4], cfg.fdm_min(r, 0.95), cfg.pick(0.35, 0.5), 0, 12, 1.0),
        ball(cfg, (p + d * 0.5)[0], (p + d * 0.5)[1], (p + d * 0.5)[2], r + 0.5, [1.0, 1.0, 1.0], 14),
    ])
}

/// Octagonal spire on a tower of apothem a: a 45-degree flare to a + over, concave ribbed faces with stepped courses,
/// a crown of horns at the eave, four crockets higher up and a barbed iron tip. Flat underside at z; add a plug below.
pub fn horned_spire(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, h: f64, over: f64, horns: i64, rows: usize) -> Manifold {
    let big_a = a + over;
    let zz = vec![0.0, over, over + 1.6];
    let mut out = vec![octagon(x, y, z, z + over, a, Some(big_a)), octagon(x, y, z + over - 0.01, z + over + 1.6, big_a, None)];
    // apothem at the fraction f of the height, concave
    let prof = |f: f64| big_a * ((1.0 - f).powf(1.25) * 0.92 + 0.08);
    let zb = z + zz[2];
    let st = cfg.pick(0.45, 0.55);
    for i in 0..rows {
        let (f0, f1) = (i as f64 / rows as f64, (i as f64 + 1.0) / rows as f64);
        let (a0, a1) = (prof(f0), prof(f1));
        out.push(octagon(x, y, zb + h * f0 - 0.01, zb + h * f1, a0, Some(a1)));
        // course edge: 45-degree step under each course
        if i != 0 {
            out.push(union(&[
                octagon(x, y, zb + h * f0 - st, zb + h * f0, a0, Some(a0 + st)),
                octagon(x, y, zb + h * f0 - 0.01, zb + h * f0 + h / rows as f64 * 0.5, a0 + st, Some((a0 + a1) / 2.0)),
            ]));
        }
    }
    let rr = cfg.pick(0.55, 0.65);
    // ridge ribs
    for k in 0..8 {
        let ang = 45.0 * k as f64 + 22.5;
        let big_p = linspace(0.0, 1.0, rows + 1)
            .map(|f| {
                let pt = polar(x, y, prof(f) / C8 - 0.1, ang);
                [pt[0], pt[1], zb + h * f]
            })
            .collect::<Vec<_>>();
        let b = big_p.iter().copied().map(|p| ball(cfg, p[0], p[1], p[2], rr, [1.0, 1.0, 1.0], 10)).collect::<Vec<_>>();
        for (p, q) in b.windows(2).map(|w| (&w[0], &w[1])) {
            out.push(hull(&[p.clone(), q.clone()]));
        }
    }
    for k in 0..horns {
        let ang = 360.0 * k as f64 / horns as f64 + 22.5;
        let e = |q: f64, w: f64| {
            let pt = polar(x, y, q, ang);
            [pt[0], pt[1], z + w]
        };
        let big_r = big_a / C8;
        out.push(horn(
            cfg,
            &[
                V3(e(big_r - 1.7, over + 0.9)),
                V3(e(big_r - 1.35, over + 3.2)),
                V3(e(big_r - 1.0, over + 5.6)),
                V3(e(big_r - 1.7, over + 8.2)),
            ],
            1.25,
            cfg.pick(0.4, 0.55),
            0,
            12,
            1.0,
        ));
    }
    for k in 0..4 {
        let ang = 90.0 * k as f64 + 22.5;
        let f = 0.45;
        let q0 = prof(f) / C8;
        out.push(horn(
            cfg,
            &[
                {
                    let pt = polar(x, y, q0 - 0.5, ang);
                    v(pt[0], pt[1], zb + h * f)
                },
                {
                    let pt = polar(x, y, q0 + 0.9, ang);
                    v(pt[0], pt[1], zb + h * f + 2.0)
                },
                {
                    let pt = polar(x, y, q0 + 0.8, ang);
                    v(pt[0], pt[1], zb + h * f + 4.4)
                },
            ],
            1.0,
            cfg.pick(0.4, 0.55),
            0,
            12,
            1.0,
        ));
    }
    let zt = zb + h;
    let r = cfg.pick(0.6, 0.75);
    out.extend([ball(cfg, x, y, zt + 0.6, big_a * 0.08 + 0.9, [1.0, 1.0, 1.0], 20), cone(x, y, zt, r, 0.4, 6.4, 14)]);
    for b in [0.0, 90.0, 180.0, 270.0] {
        out.push(horn(
            cfg,
            &[
                v(x, y, zt + 1.4),
                {
                    let pt = polar(x, y, 1.9, b);
                    v(pt[0], pt[1], zt + 2.6)
                },
                {
                    let pt = polar(x, y, 2.0, b);
                    v(pt[0], pt[1], zt + 4.6)
                },
            ],
            r,
            cfg.pick(0.35, 0.5),
            0,
            10,
            1.0,
        ));
    }
    union(&out)
}

pub fn citadel_clip(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    // shown lying on the walk
    dogbone_clip(cfg, x, y, WALK + 0.3, 0.0, DOG_D, DOG_BAR, DOG_R, DOG_L)
}

/// Pointed door surround in the plane y0 running back to y1: two stepped rings, fangs at (angle, length) under the
/// arch and a tusk on each side of the foot. Returns (solid, cutter); union the solid after cutting.
pub fn fanged_arch(
    cfg: &Cfg,
    w: f64,
    h: f64,
    y0: f64,
    y1: f64,
    z0: f64,
    u_: f64,
    teeth: &[[f64; 2]],
    tusks: bool,
    rings: &[f64],
) -> [Manifold; 2] {
    let c = pointed_shape(cfg, u_, z0, w, h, y0 - 8.0, y1 + 3.0, 0.0, None);
    let out = rings
        .iter()
        .copied()
        .enumerate()
        .map(|(i, g)| pointed_shape(cfg, u_, z0 - 0.3, w, h + 0.3, y0 + 0.8 * i as f64, y1, g, None))
        .collect::<Vec<_>>();
    let mut out = vec![diff(&union(&out), &[c.clone()])];
    let r = cfg.pick(1.0, 1.15);
    for [t, l] in teeth.iter().copied() {
        let [x, z] = arch_point(w, z0, h, t);
        for s in [-1.0, 1.0] {
            out.push(fang(cfg, u_ + s * (x + 0.3), y0 + 1.5, z + 0.5, l, r * (0.8 + l * 0.06), [-s * 0.5, -0.2], false));
        }
    }
    if tusks {
        for s in [-1.0, 1.0] {
            let q = |a: f64| u_ + s * (w / 2.0 + a);
            out.push(horn(
                cfg,
                &[
                    v(q(2.0), y0 + 1.2, z0 - 0.3),
                    v(q(3.0), y0 + 0.2, z0 + 3.5),
                    v(q(2.6), y0 + 0.1, z0 + 7.5),
                    v(q(1.5), y0 + 0.3, z0 + 10.5),
                ],
                1.6,
                cfg.pick(0.45, 0.6),
                0,
                14,
                1.0,
            ));
        }
    }
    [union(&out), c]
}

/// Crusted lava filling the outline cs: molten surface at z with drifting plates, solid down to z0.
pub fn lava_pool(cs: &CrossSection, z: f64, rng: &mut Rng, z0: f64) -> Manifold {
    let [x0, y0, x1, y1] = section_bounds(cs);
    // ud_deepworks.lava expects a surface above the plate
    let zl = PH + 0.4;
    union(&[&lava(x0, x1, y0, y1, zl, rng).translate(0.0, 0.0, z - zl) ^ &extrude(cs, z - 0.3, z + 3.0), extrude(cs, z0, z)])
}

/// Iron ring hanging flat against a front face at y from a square boss.
pub fn ring_bolt(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let t = cfg.pick(0.42, 0.6);
    let ring = revolve(&CrossSection::circle(t, 10 as i32).translate(r, 0.0), 24).rotate(90.0, 0.0, 0.0).translate(
        x,
        y - t * 0.7,
        z - r,
    );
    union(&[
        ring,
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for a in [-1.0, 1.0] {
                    for [q, yy] in [[1.2, 0.4], [1.2, -0.4], [0.7, -1.1]] {
                        list.push(v(x + s * q, y + yy, z + a * q));
                    }
                }
            }
            list
        }),
    ])
}

/// Cluster of n six-sided basalt columns touching side to side, the tallest (h) first, with sloping broken tops.
pub fn columns(x: f64, y: f64, z: f64, rng: &mut Rng, n: f64, h: f64, r: f64) -> Manifold {
    let p = r * 3.0_f64.sqrt() * 0.96;
    let ring = [
        vec![[0.0, 0.0]],
        (0..6)
            .map(|k| [p * (60.0 * k as f64 + 30.0).to_radians().cos(), p * (60.0 * k as f64 + 30.0).to_radians().sin()])
            .collect::<Vec<_>>(),
    ]
    .concat();
    let mut out: Vec<Manifold> = Vec::new();
    for (i, [dx, dy]) in ring[..n as usize].iter().copied().enumerate() {
        let q = h * (if i == 0 { 1.0 } else { rng.uniform(0.35, 0.85) });
        let t = [rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25)];
        let hexa = (0..6)
            .map(|k| [r * (60.0 * k as f64).to_radians().cos(), r * (60.0 * k as f64).to_radians().sin()])
            .collect::<Vec<_>>();
        out.push(hull_points(
            &[
                hexa.iter().copied().map(|[a, b]| v(x + dx + a, y + dy + b, z - 0.5)).collect::<Vec<_>>(),
                hexa.iter().copied().map(|[a, b]| v(x + dx + a, y + dy + b, z + q + t[0] * a + t[1] * b)).collect::<Vec<_>>(),
            ]
            .concat(),
        ));
    }
    union(&out)
}

/// Tendon along pts: a strand that swells at `knots` places.
pub fn sinew(cfg: &Cfg, pts: &[V3], r: f64, knots: i64) -> Manifold {
    let r = r.max(cfg.pick(0.45, 0.6));
    let p = pts.to_vec();
    let mut m = vec![horn(cfg, &p, r, r, 0, 12, 1.0)];
    for k in 0..knots {
        let t = (k as f64 + 0.5) / knots as f64 * (p.len() as f64 - 1.0);
        let i = (t as i64).min((p.len() - 2) as i64);
        m.push(ball(
            cfg,
            (p[i as usize] + (p[(i + 1) as usize] - p[i as usize]) * (t - i as f64))[0],
            (p[i as usize] + (p[(i + 1) as usize] - p[i as usize]) * (t - i as f64))[1],
            (p[i as usize] + (p[(i + 1) as usize] - p[i as usize]) * (t - i as f64))[2],
            r * 1.5,
            [1.0, 1.0, 1.4],
            14,
        ));
    }
    union(&m)
}

/// Long bone from p to q with two knuckles at each end.
pub fn bone(cfg: &Cfg, p: V3, q: V3, r: f64) -> Manifold {
    let (p, q) = (p, q);
    let d = (q - p) / (q - p).len();
    let e = d.cross(v(0.3, 0.9, 0.2));
    let e = e / e.len();
    let r = r.max(cfg.pick(0.45, 0.6));
    union(
        &[vec![rod(p, q, r, 14)], {
            let mut list = Vec::new();
            for c in [p, q] {
                for s in [-1.0, 1.0] {
                    list.push(ball(
                        cfg,
                        (c + e * s * r * 0.75)[0],
                        (c + e * s * r * 0.75)[1],
                        (c + e * s * r * 0.75)[2],
                        r * 1.25,
                        [1.0, 1.0, 1.0],
                        14,
                    ));
                }
            }
            list
        }]
        .concat(),
    )
}

/// Jittered-grid Voronoi cells of a rectangle, as convex polygons.
pub fn kit_cells(x0: f64, x1: f64, y0: f64, y1: f64, pitch: f64, rng: &mut Rng) -> Vec<Vec<[f64; 2]>> {
    let nx = (((x1 - x0) / pitch).round_ties_even() as i64).max(2);
    let ny = (((y1 - y0) / pitch).round_ties_even() as i64).max(2);
    let (px, py) = ((x1 - x0) / nx as f64, (y1 - y0) / ny as f64);
    let mut p = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let x = x0 + (i as f64 + 0.5 + rng.uniform(-0.34, 0.34)) * px;
            p.push([x, y0 + (j as f64 + 0.5 + rng.uniform(-0.34, 0.34)) * py]);
        }
    }
    // the seeds mirrored in the four sides give the cells straight edges there
    let n = p.len();
    for (x, y) in [(Some(x0), None), (Some(x1), None), (None, Some(y0)), (None, Some(y1))] {
        for i in 0..n {
            p.push([x.map_or(p[i][0], |x| 2.0 * x - p[i][0]), y.map_or(p[i][1], |y| 2.0 * y - p[i][1])]);
        }
    }
    let mut out = voronoi(&p);
    out.truncate(n);
    out
}

/// Plate of 2 hx by 2 hy: dark crust slabs over a glowing lava bed, the cracks between them cut 0.8 mm down to the bed.
/// The slabs reach the grid line, so that tiles meet without a trench. keep: solid under the building, where the slabs
/// give way to a flat floor. For ground that burns; `basalt_plate` is the paved ground.
pub fn lava_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, pitch: f64, keep: &Manifold) -> Manifold {
    let gap = cfg.pick(0.7, 0.9);
    let mut m = vec![bx(-hx, hx, -hy, hy, 0.0, PH - 0.8)];
    for c in kit_cells(-hx, hx, -hy, hy, pitch, rng) {
        let mid = mean2(&c);
        let near = c.iter().copied().map(|[x, y]| (x - mid[0]).hypot(y - mid[1])).fold(f64::INFINITY, f64::min);
        let k = 1.0 - 0.5 * gap / near.max(1.2);
        let a = c
            .iter()
            .copied()
            .map(|[x, y]| {
                [
                    if (x.abs() - hx).abs() < 1e-06 { x } else { mid[0] + (x - mid[0]) * k },
                    if (y.abs() - hy).abs() < 1e-06 { y } else { mid[1] + (y - mid[1]) * k },
                ]
            })
            .collect::<Vec<_>>();
        let b = a.iter().copied().map(|[x, y]| [mid[0] + (x - mid[0]) * 0.86, mid[1] + (y - mid[1]) * 0.86]).collect::<Vec<_>>();
        let h = rng.uniform(-0.05, 0.45);
        m.push(hull_points(
            &[
                a.iter().copied().map(|p| v(p[0], p[1], PH - 0.9)).collect::<Vec<_>>(),
                a.iter().copied().map(|p| v(p[0], p[1], PH - 0.25)).collect::<Vec<_>>(),
                b.iter().copied().map(|p| v(p[0], p[1], PH + h)).collect::<Vec<_>>(),
            ]
            .concat(),
        ));
    }
    let m = union(&m);
    let k = keep ^ &bx(-hx, hx, -hy, hy, 0.0, 99.0);
    let m = &diff(&m, &[&k ^ &bx(-99.0, 99.0, -99.0, 99.0, PH, PH + 3.0)]) + &(&k ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, PH));
    m
}

/// Cutter: cracked floor slabs, 0.35 mm deep. A joint is cut where the outline of a slab climbs. The slabs named by the
/// bits of cw run clockwise, which leaves some joints out: each floor keeps the joints it was drawn with.
pub fn flags(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, pitch: f64, cw: u128) -> Manifold {
    let g = cfg.pick(0.3, 0.6);
    let mut m: Vec<Manifold> = Vec::new();
    for (i, c) in kit_cells(x0, x1, y0, y1, pitch, rng).into_iter().enumerate() {
        for k in 0..c.len() {
            let (p, q) = (c[k], c[(k + 1) % c.len()]);
            let [a, b] = if cw >> i & 1 == 1 { [q, p] } else { [p, q] };
            if (a[0] - b[0]).hypot(a[1] - b[1]) > 0.3 && a[0] + a[1] * 1.7 < b[0] + b[1] * 1.7 {
                m.push(rod(v(a[0], a[1], z), v(b[0], b[1], z), g / 2.0 + 0.05, 8));
            }
        }
    }
    &union(&m) ^ &bx(x0, x1, y0, y1, z - 0.35, z + 1.0)
}

pub fn slab_floor(cfg: &Cfg, r: [f64; 4], rng: &mut Rng, cw: u128) -> Manifold {
    flags(cfg, r[0] + 0.3, r[1] - 0.3, r[2] + 0.3, r[3] - 0.3, ZG, rng, 5.4, cw)
}

/// Place a face-local solid on the inner face of the wall `face` of a room r (outward -y = into the room).
pub fn inner(m: &Manifold, face: &str, r: [f64; 4]) -> Manifold {
    let (xc, yc) = ((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    if face == "back" {
        return m.translate(xc, r[3], 0.0);
    }
    if face == "front" {
        return m.rotate(0.0, 0.0, 180.0).translate(xc, r[2], 0.0);
    }
    if face == "right" {
        return m.rotate(0.0, 0.0, -90.0).translate(r[1], yc, 0.0);
    }
    m.rotate(0.0, 0.0, 90.0).translate(r[0], yc, 0.0)
}

/// Cutter: joints of the block courses on the inner faces of a room r, 0.35 mm deep (FDM: courses only).
pub fn wall_joints(cfg: &Cfg, r: [f64; 4], z0: f64, z1: f64, rng: &mut Rng, faces: [&'static str; 4], course: f64) -> Manifold {
    let g = cfg.pick(0.18, 0.3);
    let mut m: Vec<Manifold> = Vec::new();
    for f in faces {
        let l = if matches!(f, "front" | "back") { r[1] - r[0] } else { r[3] - r[2] };
        let zs = arange(z0 + course, z1 - 1.5, course);
        let mut c = zs.iter().copied().map(|z| bx(-l / 2.0 + 0.6, l / 2.0 - 0.6, -0.2, 0.35, z - g, z + g)).collect::<Vec<_>>();
        for (i, z) in if cfg.fdm { Vec::new() } else { [vec![z0], zs].concat() }.into_iter().enumerate() {
            let mut u_ = -l / 2.0 + (if i % 2 != 0 { 3.0 } else { 6.0 }) + rng.uniform(-0.8, 0.8);
            while u_ < l / 2.0 - 1.5 {
                c.push(bx(u_ - g, u_ + g, -0.2, 0.35, z, (z + course).min(z1)));
                u_ += rng.uniform(6.0, 8.4);
            }
        }
        m.push(inner(&union(&c), f, r));
    }
    union(&m)
}

pub fn tip(cfg: &Cfg) -> f64 {
    // radius of horn and spike tips
    cfg.pick(0.42, 0.58)
}

/// Point of the Bezier curve with the control points pts.
pub fn bezier(pts: &[V3], t: f64) -> V3 {
    let mut q = pts.to_vec();
    while q.len() > 1 {
        q = q.windows(2).map(|w| w[0] * (1.0 - t) + w[1] * t).collect();
    }
    q[0]
}

/// Horn or claw along the Bezier curve with the control points pts (3: quadratic, 4: cubic), tapering from r0 to r1. The
/// curve only leans towards the inner points; `horn` passes through them.
pub fn hook(cfg: &Cfg, pts: &[V3], r0: f64, r1: f64, n: usize, seg: usize) -> Manifold {
    let r1 = nonzero(r1, cfg.pick(0.45, 0.6));
    chain(
        &linspace(0.0, 1.0, n).map(|t| bezier(pts, t)).collect::<Vec<_>>(),
        &linspace(r0, r1, n).collect::<Vec<_>>(),
        cfg.seg(seg),
    )
}

/// Doorway shaped as a fanged mouth, foot at ZG. Returns (dress, cutter): two stepped jaws round the pointed opening,
/// fangs in the head, tusks at the threshold and (horns) a brow with eyes and two horns above it.
pub fn maw(cfg: &Cfg, w: f64, h: f64, t: f64, y1: f64, l: f64, horns: bool, u_: f64) -> [Manifold; 2] {
    let c = pointed_shape(cfg, u_, ZG, w, h, -9.0, t + 3.0, 0.0, None);
    let mut m = vec![
        pointed_shape(cfg, u_, ZG - 0.5, w, h + 0.5, -1.6, y1, 1.3, None),
        pointed_shape(cfg, u_, ZG - 0.5, w, h + 0.5, -0.9, y1, 2.8, None),
    ];
    let zs = ZG + h - w * 3.0_f64.sqrt() / 2.0;
    // gum folds down the jambs
    for s in [-1.0, 1.0] {
        for z in arange(ZG + 3.0, zs - 0.5, 3.6) {
            m.push(ball(cfg, u_ + s * (w / 2.0 + 1.9), -1.1, z, 1.05, [0.9, 0.75, 1.3], 14));
        }
    }
    let mut m = vec![diff(&union(&m), &[c.clone()])];
    for s in [-1.0, 1.0] {
        for [a, k] in [[10.0_f64, 0.8], [24.0, 1.15], [38.0, 0.8], [51.0, 0.95]] {
            let q = a.to_radians();
            let (x, z) = (u_ + s * (-w / 2.0 + w * q.cos()), zs + w * q.sin());
            let (nx, nz) = (-s * q.cos() * 0.55, -q.sin() * 0.4 - 0.75);
            m.push(chain(
                &[
                    v(x - nx * 1.0, -0.4, z - nz * 0.8),
                    v(x + nx * l * k * 0.5, -0.7, z + nz * l * k * 0.55),
                    v(x + nx * l * k * 0.7, -0.4, z + nz * l * k),
                ],
                &[1.25, 0.85, tip(cfg)],
                12,
            ));
        }
        m.push(hook(
            cfg,
            &[
                v(u_ + s * (w / 2.0 + 1.5), -1.5, ZG - 0.3),
                v(u_ + s * (w / 2.0 + 2.3), -2.2, ZG + 4.0),
                v(u_ + s * (w / 2.0 + 0.6), -1.7, ZG + 7.6),
            ],
            1.25,
            tip(cfg),
            8,
            12,
        ));
    }
    if horns {
        let z = ZG + h;
        for s in [-1.0, 1.0] {
            m.push(diff(
                &ball(cfg, u_ + s * 3.0, -0.5, z + 2.7, 1.9, [1.15, 0.85, 0.8], 20),
                &[hull_points(&{
                    let mut list = Vec::new();
                    for [y, _] in [[-3.0, 1.0], [-1.55, 1.0]] {
                        for [a, b] in [[1.7, 2.1], [4.3, 3.2], [3.0, 3.3], [2.8, 1.9]] {
                            list.push(v(u_ + s * a, y, z + b));
                        }
                    }
                    list
                })],
            ));
            m.push(chain(
                &[v(u_ + s * 0.6, -1.3, z + 3.0), v(u_ + s * 2.8, -1.9, z + 4.2), v(u_ + s * 5.0, -1.1, z + 5.4)],
                &[0.9, 0.95, 0.7],
                14,
            ));
            m.push(hook(
                cfg,
                &[v(u_ + s * 4.2, 0.2, z + 4.0), v(u_ + s * 11.0, -1.9, z + 3.6), v(u_ + s * 9.4, -1.2, z + 10.5)],
                1.6,
                tip(cfg),
                11,
                14,
            ));
        }
        m.push(hull_points(
            &[
                [-1.4, 0.4, z + 0.8],
                [1.4, 0.4, z + 0.8],
                [0.0, -2.0, z + 1.2],
                [-1.0, 0.4, z + 5.2],
                [1.0, 0.4, z + 5.2],
                [0.0, -1.7, z + 3.6],
            ]
            .into_iter()
            .map(|[a, y, zz]| v(u_ + a, y, zz))
            .collect::<Vec<_>>(),
        ));
    }
    [union(&m), c]
}

/// Place a face-local solid on an outer face of the rectangle r = (x0, x1, y0, y1).
pub fn outer(m: &Manifold, face: &str, r: [f64; 4]) -> Manifold {
    let (xc, yc) = ((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    if face == "front" {
        return m.translate(xc, r[2], 0.0);
    }
    if face == "back" {
        return m.rotate(0.0, 0.0, 180.0).translate(xc, r[3], 0.0);
    }
    if face == "left" {
        return m.rotate(0.0, 0.0, -90.0).translate(r[0], yc, 0.0);
    }
    m.rotate(0.0, 0.0, 90.0).translate(r[1], yc, 0.0)
}

/// Pointed barred window with a stepped frame, a claw sill and one bar. Returns (frame, cutter).
pub fn slit(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, t: f64) -> [Manifold; 2] {
    let c = pointed_shape(cfg, u_, z0, w, h, -5.0, t + 3.0, 0.0, None);
    let r = cfg.pick(0.6, 0.7);
    let f = vec![
        pointed_shape(cfg, u_, z0, w, h, -1.3, 0.6, 1.3, None),
        pointed_shape(cfg, u_, z0, w, h, -0.8, 0.6, 2.3, None),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, y, z] in [
                    [w / 2.0 + 2.6, -1.8, z0 - 1.3],
                    [w / 2.0 + 2.6, -1.8, z0 + 0.03],
                    [w / 2.0 + 2.6, 0.6, z0 + 0.03],
                    [w / 2.0 + 1.6, 0.6, z0 - 3.6],
                ] {
                    list.push(v(u_ + s * a, y, z));
                }
            }
            list
        }),
    ];
    let mut f = [
        vec![diff(&union(&f), &[c.clone()])],
        [-1.0, 1.0]
            .into_iter()
            .map(|s| {
                hook(
                    cfg,
                    &[
                        v(u_ + s * (w / 2.0 + 1.4), -1.4, z0 - 1.0),
                        v(u_ + s * (w / 2.0 + 1.6), -1.9, z0 - 3.0),
                        v(u_ + s * (w / 2.0 + 0.6), -1.0, z0 - 5.0),
                    ],
                    0.9,
                    tip(cfg),
                    6,
                    10,
                )
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    let xs = if w < 4.4 { vec![0.0] } else { vec![-w / 6.0, w / 6.0] };
    for q in xs.iter().copied() {
        f.push(cyl(u_ + q, t / 2.0, z0 - 0.4, r, h * 0.96, 12));
    }
    for f0 in [0.3, 0.62] {
        f.push(cyl_x(t / 2.0, z0 + h * f0, r, u_ - w / 2.0 - 0.4, u_ + w / 2.0 + 0.4, 12));
    }
    [union(&f), c]
}

/// Barred furnace vent in a face: recess with a fire in it behind a riveted frame. Returns (solid, cutter).
pub fn fire_grate(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, rng: &mut Rng) -> [Manifold; 2] {
    let r = cfg.pick(0.55, 0.65);
    let c = pointed_shape(cfg, u_, z0, w, h, -9.0, 1.5, 0.0, None);
    let mut f = vec![diff(&pointed_shape(cfg, u_, z0 - 1.3, w, h + 1.3, -1.1, 0.6, 1.5, None), &[c.clone()])];
    for s in [-1.0, 1.0] {
        for z in [0.4, 3.2] {
            f.push(ball(cfg, u_ + s * (w / 2.0 + 0.75), -1.1, z0 + z, 0.6, [1.0, 1.0, 1.0], 10));
        }
    }
    for [a, b] in [[-1.0, 0.55], [0.0, 0.85], [1.0, 0.6]] {
        f.push(&flame(cfg, u_ + a * w / 3.2, 1.1, z0 - 0.4, h * b, 0.95, rng, 3) ^ &bx(-99.0, 99.0, -0.5, 2.2, z0 - 0.6, z0 + h));
    }
    for a in [-1.0, 0.0, 1.0] {
        f.push(cyl(u_ + a * w / 4.0, -0.5, z0 - 0.5, r, h * (if a == 0.0 { 0.98 } else { 0.88 }), 12));
    }
    [union(&f), c]
}

/// Strokes of the invented letter k, x from -0.5 to 0.5 and z from 0 to 1.
pub fn glyph_lines(k: usize) -> Vec<Vec<[f64; 2]>> {
    match k % 8 {
        0 => vec![vec![[-0.5, 1.0], [0.0, 0.55], [0.5, 1.0]], vec![[0.0, 0.55], [0.0, 0.0]], vec![[-0.35, 0.2], [0.35, 0.2]]],
        1 => vec![vec![[-0.45, 0.0], [-0.45, 1.0], [0.45, 0.6], [-0.1, 0.35], [0.45, 0.0]]],
        2 => vec![
            vec![[0.0, 0.0], [0.0, 1.0]],
            vec![[-0.5, 0.75], [0.0, 0.45], [0.5, 0.75]],
            vec![[-0.5, 0.3], [0.0, 0.0], [0.5, 0.3]],
        ],
        3 => vec![vec![[-0.5, 1.0], [0.5, 0.7], [-0.5, 0.4], [0.5, 0.1]], vec![[0.5, 1.0], [0.5, 0.7]]],
        4 => vec![vec![[-0.5, 0.5], [0.0, 1.0], [0.5, 0.5], [0.0, 0.0], [-0.5, 0.5]], vec![[0.0, 0.7], [0.0, 0.3]]],
        5 => vec![vec![[-0.5, 0.0], [-0.2, 1.0], [0.2, 0.0], [0.5, 1.0]], vec![[-0.5, 0.5], [0.5, 0.5]]],
        6 => vec![
            vec![[-0.5, 1.0], [-0.5, 0.45], [0.5, 0.45], [0.5, 1.0]],
            vec![[0.0, 1.0], [0.0, 0.0]],
            vec![[-0.3, 0.0], [0.3, 0.0]],
        ],
        _ => vec![vec![[0.45, 1.0], [-0.45, 0.75], [0.45, 0.5], [-0.45, 0.25], [0.1, 0.0]]],
    }
}

/// Mark k as a flat solid in the face frame (x, z), thick from y0 to y1, w wide and h tall, foot at z = 0. Marks
/// 8 to 15 are the first eight mirrored.
pub fn glyph(cfg: &Cfg, k: usize, w: f64, h: f64, y0: f64, y1: f64, lw: Option<f64>) -> Manifold {
    let lw = lw.unwrap_or(cfg.pick(0.8, 1.15));
    let s = if k / 8 % 2 != 0 { -1 } else { 1 };
    let mut m: Vec<Manifold> = Vec::new();
    for line in glyph_lines(k) {
        for ([xa, za], [xb, zb]) in line.windows(2).map(|w| (w[0], w[1])) {
            m.push(hull(
                &[[xa, za], [xb, zb]]
                    .into_iter()
                    .map(|[x, q]| cyl_y(s as f64 * x * (w - lw), lw / 2.0 + q * (h - lw), lw / 2.0, y0, y1, 12))
                    .collect::<Vec<_>>(),
            ));
        }
    }
    union(&m)
}

/// Band under the wall head: iron strips above and below a row of invented marks.
pub fn frieze(cfg: &Cfg, l: f64, z: f64, k0: f64, h: f64, pitch: f64, p: f64) -> Manifold {
    let n = ((l / pitch) as i64).max(2);
    let lw = cfg.pick(0.75, 1.1);
    let mut m = vec![
        bx(-l / 2.0, l / 2.0, -0.55, 0.4, z, z + h + 2.4),
        bx(-l / 2.0, l / 2.0, -1.15, 0.4, z - 0.6, z + 0.5),
        bx(-l / 2.0, l / 2.0, -1.15, 0.4, z + h + 1.9, z + h + 3.0),
    ];
    for k in 0..n {
        m.push(glyph(cfg, (k0 + 3.0 * k as f64) as usize, h * 0.78, h, -0.55 - p, 0.0, Some(lw)).translate(
            -l / 2.0 + l * (k as f64 + 0.5) / n as f64,
            0.0,
            z + 1.2,
        ));
    }
    for k in 1..n {
        m.push(ball(cfg, -l / 2.0 + l * k as f64 / n as f64, -0.55, z + 1.2 + h / 2.0, 0.75, [1.0, 0.9, 1.0], 12));
    }
    union(&m)
}

/// Claw buttress on a face: a thick talon with knuckles that hugs the wall and curls away at its tip (height H).
pub fn claw(cfg: &Cfg, h: f64, r: f64, out: f64, w: f64) -> Manifold {
    let mut m = vec![hook(
        cfg,
        &[v(0.0, -out * 0.95, ZG - 0.6), v(0.0, -out * 1.1, h * 0.35), v(0.0, 0.9, h * 0.75), v(0.0, -out * 0.9, h)],
        r,
        tip(cfg),
        14,
        12,
    )];
    m.extend([
        ball(cfg, 0.0, -out * 0.9, ZG + 0.4, r * 1.0, [1.25, 0.95, 0.9], 14),
        ball(cfg, 0.0, -out * 0.72, h * 0.26, r * 0.98, [1.1, 1.0, 0.6], 14),
        ball(cfg, 0.0, -out * 0.4, h * 0.47, r * 0.86, [1.1, 1.0, 0.6], 14),
    ]);
    for s in [-1.0, 1.0] {
        m.push(hook(
            cfg,
            &[v(s * 0.9, -out * 0.9, ZG + 1.6), v(s * 2.6, -out, ZG + 1.4), v(s * 3.2, -out * 1.0, ZG - 0.4)],
            0.95,
            0.6,
            6,
            10,
        ));
    }
    &union(&m).scale(w, 1.0, 1.0) ^ &bx(-9.0, 9.0, -9.0, 1.6, 0.0, 99.0)
}

/// Riveted iron angles on the four outer corners of the wall rectangle r.
pub fn edge_irons(cfg: &Cfg, r: [f64; 4], z0: f64, z1: f64, e: f64) -> Manifold {
    let e = cfg.fdm_min(e, 1.1);
    let mut m: Vec<Manifold> = Vec::new();
    for i in [0, 1] {
        for j in [2, 3] {
            let (sx, sy) = (if i == 0 { 1 } else { -1 }, if j == 2 { 1 } else { -1 });
            let (x, y) = (r[i as usize], r[j as usize]);
            m.extend([
                bx(
                    minmax(x - sx as f64 * e, x + sx as f64 * 1.6)[0],
                    minmax(x - sx as f64 * e, x + sx as f64 * 1.6)[1],
                    minmax(y - sy as f64 * e, y + sy as f64 * 3.0)[0],
                    minmax(y - sy as f64 * e, y + sy as f64 * 3.0)[1],
                    z0,
                    z1,
                ),
                bx(
                    minmax(x - sx as f64 * e, x + sx as f64 * 3.0)[0],
                    minmax(x - sx as f64 * e, x + sx as f64 * 3.0)[1],
                    minmax(y - sy as f64 * e, y + sy as f64 * 1.6)[0],
                    minmax(y - sy as f64 * e, y + sy as f64 * 1.6)[1],
                    z0,
                    z1,
                ),
            ]);
            for z in arange(z0 + 3.0, z1 - 1.0, 5.6) {
                m.extend([
                    ball(cfg, x - sx as f64 * e, y + sy as f64 * 1.4, z, 0.65, [1.0, 1.0, 1.0], 10),
                    ball(cfg, x + sx as f64 * 1.4, y - sy as f64 * e, z, 0.65, [1.0, 1.0, 1.0], 10),
                ]);
            }
        }
    }
    union(&m)
}

/// Walls of a hall in the manner of the Soul Prison: cracked lava plate, basalt faces, fanged door (u, w, h), barred windows
/// (face, u, z0, w, h), fire grates (same), claw buttresses (face, u, height), band of marks, riveted corners. clear: {face: solids
/// kept free of basalt}. Returns (solids that the openings cut, cutters, solids added after the cut).
pub fn shell(
    cfg: &Cfg,
    r: [f64; 4],
    zw: f64,
    rng: &mut Rng,
    door: [f64; 3],
    wins: &[(&'static str, f64, f64, f64, f64)],
    grates: &[(&'static str, f64, f64, f64, f64)],
    clear: &[(&str, Vec<Manifold>)],
    claws: &[(&'static str, f64, f64)],
    k0: f64,
    plate: [f64; 2],
    cw: u128,
) -> [Vec<Manifold>; 3] {
    let inn = inset(r, 3.0);
    let mut m = vec![
        lava_plate(cfg, plate[0], plate[1], rng, 5.6, &bx(r[0], r[1], r[2], r[3], 0.0, 9.0)),
        bx(r[0], r[1], r[2], r[3], 0.0, zw),
    ];
    let mut cut = [
        seat_hole(inn, PH, zw, 1.7),
        vec![slab_floor(cfg, inn, rng, cw), wall_joints(cfg, inn, PH, zw - 2.5, rng, ["front", "back", "left", "right"], 5.0)],
    ]
    .concat();
    let mut fc = ["front", "back", "left", "right"].map(|f| (f, face_ops(clear, f).to_vec())).to_vec();
    let [u, w, h] = door;
    let [mut a, mut c] = maw(cfg, w, h, 3.0, 0.6, 3.4, false, u);
    let mut ins = vec![outer(&a, "front", r)];
    cut.push(outer(&c, "front", r));
    face_mut(&mut fc, "front").push(pointed_shape(cfg, u, PH - 1.0, w, h + 1.0, -9.0, 9.0, 2.6, None));
    for (f, u, z0, w, h) in wins.iter().copied() {
        [a, c] = slit(cfg, u, z0, w, h, 3.0);
        ins.push(outer(&a, f, r));
        cut.push(outer(&c, f, r));
        face_mut(&mut fc, f).extend([
            pointed_shape(cfg, u, z0, w, h, -9.0, 9.0, 2.2, None),
            bx(u - w / 2.0 - 1.7, u + w / 2.0 + 1.7, -9.0, 9.0, z0 - 3.0, z0 + 0.1),
        ]);
    }
    for (f, u, z0, w, h) in grates.iter().copied() {
        [a, c] = fire_grate(cfg, u, z0, w, h, rng);
        ins.push(outer(&a, f, r));
        cut.push(outer(&c, f, r));
        face_mut(&mut fc, f).push(pointed_shape(cfg, u, z0 - 1.2, w, h + 1.2, -9.0, 9.0, 1.4, None));
    }
    for (i, f) in FACES.into_iter().enumerate() {
        let l = if matches!(f, "front" | "back") { r[1] - r[0] } else { r[3] - r[2] };
        m.extend([
            outer(&basalt_face(cfg, l, PH, zw - 7.0, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], face_ops(&fc, f)), f, r),
            outer(&frieze(cfg, l, zw - 6.65, k0 + 5.0 * i as f64, 3.6, 5.2, 0.6), f, r),
        ]);
    }
    for (f, u, h) in claws.iter().copied() {
        m.push(outer(&claw(cfg, h, 2.1, 2.1, 1.0).translate(u, 0.0, 0.0), f, r));
    }
    m.push(edge_irons(cfg, r, PH - 0.3, zw - 0.02, 0.9));
    [m, cut, ins]
}

/// Damned soul in high relief on a face (y = 0, outward -Y), kneeling with both arms dragged up by chains; feet at
/// z = 0, wrists at z = 12.6, 9.6 mm wide. pose: lean of the head and body.
pub fn chained_figure(cfg: &Cfg, pose: i64) -> Manifold {
    let s = [-1.0, 1.0][pose.rem_euclid(2) as usize];
    let r = cfg.pick(0.75, 0.85);
    let (hip, chest) = ([0.3 * s, -1.0, 4.0], [-0.3 * s, -1.6, 8.0]);
    let mut m = vec![
        hull(&[
            ball(cfg, hip[0], hip[1], hip[2], 1.45, [1.0, 0.9, 0.9], 16),
            ball(cfg, chest[0], chest[1], chest[2], 1.75, [1.05, 0.8, 1.0], 18),
        ]),
        ball(cfg, chest[0] - 0.95, chest[1] - 0.95, 8.4, 0.85, [1.0, 1.0, 1.0], 12),
        ball(cfg, chest[0] + 0.95, chest[1] - 0.95, 8.4, 0.85, [1.0, 1.0, 1.0], 12),
    ];
    let hd = [chest[0] + 0.5 * s, -2.7, 10.5];
    m.extend([ball(cfg, hd[0], hd[1], hd[2], 1.35, [0.88, 1.0, 1.12], 18), chain(&[V3(chest), V3(hd)], &[0.8], 12)]);
    for q in if pose >= 2 { vec![-1.0, 1.0] } else { Vec::new() } {
        m.push(hook(
            cfg,
            &[v(hd[0] + q * 0.8, -2.6, 11.3), v(hd[0] + q * 1.8, -2.4, 11.8), v(hd[0] + q * 1.8, -1.6, 13.0)],
            0.5,
            cfg.pick(0.35, 0.5),
            5,
            10,
        ));
    }
    for q in [-1.0, 1.0] {
        let kn = [q * 2.7, -2.7, if q == s { 3.2 } else { 1.0 }];
        let ft = [q * (if q == s { 2.4 } else { 3.0 }), if q != s { -1.4 } else { -2.4 }, 0.6];
        m.extend([
            chain(&[v(q * 0.8, -1.0, 3.9), V3(kn)], &[1.1, 0.9], 14),
            chain(&[V3(kn), V3(ft)], &[0.9, r], 14),
            ball(cfg, ft[0], ft[1] - 0.5, 0.5, 0.8, [0.8, 1.3, 0.75], 12),
        ]);
        let el = [q * 3.5, -1.8, 9.2 + 0.8 * (q == s) as i64 as f64];
        let wr = [q * 4.1, -0.9, 12.2];
        m.extend([
            chain(&[v(chest[0] + q * 1.6, -1.6, 9.0), V3(el), V3(wr)], &[0.95, r, r - 0.1], 14),
            ball(cfg, wr[0], wr[1], wr[2] + 0.8, 0.8, [1.0, 1.0, 1.0], 12),
        ]);
        m.push(rod(v(wr[0] - 0.1, wr[1], wr[2] - 0.5), v(wr[0], wr[1] + 0.1, wr[2] + 0.2), 1.05, 14));
        m.push(union(
            &(0..3)
                .map(|i| {
                    ball(
                        cfg,
                        wr[0] + q * 0.12 * i as f64,
                        -0.35,
                        wr[2] + 1.8 + 1.35 * i as f64,
                        0.95,
                        if i % 2 != 0 { [0.6, 0.9, 1.05] } else { [1.0, 0.75, 1.0] },
                        12,
                    )
                })
                .collect::<Vec<_>>(),
        ));
    }
    // chain across the waist, over the thighs
    for i in 0..7 {
        m.push(ball(
            cfg,
            -3.6 + 1.2 * i as f64,
            -1.9 - 0.75 * (PI * i as f64 / 6.0).sin(),
            5.0 - 0.5 * (PI * i as f64 / 6.0).sin(),
            0.8,
            if i % 2 != 0 { [1.1, 0.8, 0.6] } else { [0.95, 0.8, 1.0] },
            12,
        ));
    }
    union(&m)
}

/// Devil mask in relief on a face (y = 0, outward -Y), centerd on the bridge of the nose: horns, brow, tusks.
pub fn horned_mask(cfg: &Cfg, s: f64) -> Manifold {
    let mut m = vec![
        ball(cfg, 0.0, 0.2, -0.6, 3.2, [0.85, 0.75, 1.1], 28),
        hull(&[ball(cfg, 0.0, -1.2, -2.6, 1.6, [1.0, 1.0, 1.0], 16), ball(cfg, 0.0, -1.2, -4.6, 0.9, [1.0, 1.0, 1.0], 14)]),
        hull(&[ball(cfg, 0.0, -2.3, 0.6, 0.6, [1.0, 1.0, 1.0], 12), ball(cfg, 0.0, -3.0, -1.4, 0.75, [1.0, 1.0, 1.0], 12)]),
    ];
    for q in [-1.0, 1.0] {
        m.extend([
            hull(&[
                ball(cfg, q * 0.4, -2.3, 0.6, 0.65, [1.0, 1.0, 1.0], 12),
                ball(cfg, q * 2.6, -1.5, 1.9, 0.7, [1.0, 1.0, 1.0], 12),
            ]),
            hook(cfg, &[v(q * 1.7, -0.7, 2.0), v(q * 4.8, -1.4, 2.6), v(q * 5.4, -1.0, 6.4)], 1.2, cfg.pick(0.45, 0.6), 9, 14),
            hook(
                cfg,
                &[v(q * 0.9, -2.0, -3.5), v(q * 1.6, -2.9, -3.3), v(q * 1.5, -2.7, -1.7)],
                0.55,
                cfg.pick(0.35, 0.5),
                5,
                10,
            ),
            hull(&[
                ball(cfg, q * 2.2, -0.6, -0.8, 0.8, [1.0, 1.0, 1.0], 12),
                ball(cfg, q * 4.4, -0.2, 0.6, 0.45, [1.0, 1.0, 1.0], 10),
            ]),
        ]);
    }
    let cut = [-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 1.25, -2.35, -0.05, 0.62, [1.3, 1.0, 0.7], 12)).collect::<Vec<_>>();
    diff(&union(&m), &cut).scale(s, s, s)
}

/// Screaming face that presses out of a wall, about 7 mm tall, centerd on z = 0. kind 0: face alone, 1: with both hands
/// clawing beside it, 2: face turned, one hand.
pub fn punishment_soul_face(cfg: &Cfg, kind: i64) -> Manifold {
    let yaw = match kind {
        0 => 0.0,
        1 => 0.0,
        2 => 0.7,
        _ => unreachable!(),
    };
    let q = cfg.pick(1.0, 1.15);
    let mut ops = vec![
        add(Cuboid(v(0.0, 1.0, 0.0), v(3.6, 0.9, 4.6), 0.4, M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 0.0, 0.5), v(2.5, 2.3, 3.0), M3::ID), 1.2),
        add(Ellipsoid(v(yaw * 0.5, -0.5, -2.0), v(1.6, 1.7, 2.3), M3::ID), 1.0),
        add(Cone(v(yaw - 1.7, -1.75, 1.75), v(yaw - 0.35, -2.25, 1.15), 0.5, 0.5), 0.4),
        add(Cone(v(yaw + 1.7, -1.75, 1.75), v(yaw + 0.35, -2.25, 1.15), 0.5, 0.5), 0.4),
        add(Cone(v(yaw, -2.05, 1.2), v(yaw, -2.5, -0.1), 0.4, 0.55), 0.35),
        add(Ellipsoid(v(yaw - 1.45, -1.6, -0.1), v(0.7, 0.6, 0.7), M3::ID), 0.5),
        add(Ellipsoid(v(yaw + 1.45, -1.6, -0.1), v(0.7, 0.6, 0.7), M3::ID), 0.5),
        sub(Ellipsoid(v(yaw - 1.0, -2.3, 0.75), v(0.68 * q, 0.95, 0.55 * q), M3::ID), 0.2),
        sub(Ellipsoid(v(yaw + 1.0, -2.3, 0.75), v(0.68 * q, 0.95, 0.55 * q), M3::ID), 0.2),
        sub(Ellipsoid(v(yaw * 0.9, -2.3, -2.0), v(0.85 * q, 1.5, 1.35 * q), M3::ID), 0.25),
    ];
    let r = cfg.pick(0.42, 0.6);
    for s in [-1.0_f64, 1.0][..[0, 2, 1][kind as usize]].to_vec() {
        let (x0, z0) = (s * 4.6, if s < 0.0 { -1.6 } else { -0.6 });
        ops.extend([
            add(Cuboid(v(x0, 1.0, z0), v(1.7, 0.9, 2.6), 0.4, M3::ID), 0.8),
            add(Ellipsoid(v(x0, -0.2, z0 - 0.9), v(1.25, 0.95, 1.25), M3::ID), 0.6),
        ]);
        let n = cfg.choose(4, 3);
        // fingers splayed against the stone
        for k in 0..n {
            let u = (k as f64 - (n as f64 - 1.0) / 2.0) * cfg.pick(0.85, 1.35);
            let (a, b, c) = (
                [x0 + u * 0.75, -0.7, z0 - 0.1],
                [x0 + u * 1.1, -1.25, z0 + 1.1],
                [x0 + u * 1.25, -0.4, z0 + 2.2 - 0.25 * u.abs()],
            );
            ops.extend([add(Cone(V3(a), V3(b), r + 0.08, r), 0.15), add(Cone(V3(b), V3(c), r, r - 0.04), 0.15)]);
        }
        ops.push(add(Cone(v(x0 - s * 0.9, -0.5, z0 - 1.0), v(x0 - s * 1.9, -0.7, z0 + 0.1), r + 0.06, r), 0.2));
    }
    &solid(Field::from_ops(&ops, cfg.vox(0.16), 0.6)) ^ &bx(-9.0, 9.0, -9.0, 1.2, -9.0, 9.0)
}

pub fn soul_face(cfg: &Cfg, x: f64, z: f64, kind: i64, s: f64, tilt: f64) -> Manifold {
    punishment_soul_face(cfg, kind).scale(s, s.min(1.0), s).rotate(0.0, tilt, 0.0).translate(x, 0.0, z)
}

/// Damned soul: a ragged spirit whose lower body thins into a drifting tail, about 17 mm tall, facing -y.
/// kind 0: arms stretched forward, 1: hands clutching the head, 2: hunched, small enough for a cage (8 mm).
pub fn punishment_wraith(cfg: &Cfg, kind: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.62);
    if kind == 2.0 {
        let mut ops = vec![
            add(Ellipsoid(v(0.0, 0.5, 2.4), v(1.7, 1.5, 2.4), M3::ID), 0.0),
            add(Ellipsoid(v(0.0, -0.4, 5.6), v(1.35, 1.4, 1.7), M3::ID), 0.5),
            sub(Ellipsoid(v(-0.55, -1.75, 5.9), v(0.38, 0.5, 0.35), M3::ID), 0.1),
            sub(Ellipsoid(v(0.55, -1.75, 5.9), v(0.38, 0.5, 0.35), M3::ID), 0.1),
            sub(Ellipsoid(v(0.0, -1.7, 4.8), v(0.42, 0.6, 0.62), M3::ID), 0.1),
        ];
        for s in [-1.0, 1.0] {
            ops.extend([
                add(Cone(v(s * 1.3, 0.2, 3.9), v(s * 1.9, -1.2, 2.2), r, r), 0.3),
                add(Cone(v(s * 1.9, -1.2, 2.2), v(s * 0.5, -1.8, 3.0), r, r), 0.3),
                add(Cone(v(s * 0.8, 0.0, 0.9), v(s * 1.2, -1.7, 1.2), 0.8, 0.8), 0.5),
            ]);
        }
        ops.push(add(Ellipsoid(v(0.0, 0.0, 0.5), v(2.0, 2.0, 0.9), M3::ID), 0.6));
        return solid(Field::from_ops(&ops, cfg.vox(0.18), 0.6));
    }
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 0.0, 0.0), v(3.3, 2.7, 1.2), M3::ID), 0.0),
        add(Cone(v(0.5, 0.5, 0.5), v(-0.6, 0.2, 4.4), 1.7, 1.3), 1.0),
        add(Cone(v(-0.6, 0.2, 4.4), v(0.0, 0.0, 9.4), 1.3, 1.75), 0.8),
        add(Ellipsoid(v(0.0, 0.0, 10.6), v(2.4, 1.6, 1.9), M3::ID), 0.7),
        add(Cone(v(0.0, -0.3, 11.6), v(0.0, -0.7, 13.0), 0.8, 0.8), 0.5),
        add(Ellipsoid(v(0.0, -0.9, 14.6), v(1.55, 1.7, 2.1), M3::ID), 0.4),
        add(Cone(v(-1.2, -1.9, 15.6), v(0.0, -2.45, 15.0), 0.35, 0.35), 0.25),
        add(Cone(v(1.2, -1.9, 15.6), v(0.0, -2.45, 15.0), 0.35, 0.35), 0.25),
        sub(Ellipsoid(v(-0.68, -2.5, 14.8), v(0.46, 0.7, 0.42), M3::ID), 0.12),
        sub(Ellipsoid(v(0.68, -2.5, 14.8), v(0.46, 0.7, 0.42), M3::ID), 0.12),
        sub(Ellipsoid(v(0.0, -2.4, 13.3), v(0.52, 0.9, 0.85), M3::ID), 0.12),
    ];
    // tatters winding down from the chest
    for k in 0..7 {
        let a = 2.0 * PI * k as f64 / 7.0;
        let p = [0.0, 0.35, 0.7, 1.0]
            .into_iter()
            .map(|f| [(2.0 - 0.9 * f) * (a + 1.3 * f).cos(), (1.4 - 0.5 * f + 0.2) * (a + 1.3 * f).sin(), 9.6 - 7.6 * f])
            .collect::<Vec<_>>();
        for (b, c) in p.windows(2).map(|w| (w[0], w[1])) {
            ops.push(add(Cone(V3(b), V3(c), 0.65, 0.6), 0.45));
        }
    }
    for s in [-1.0, 1.0] {
        let sh = [s * 2.0, -0.1, 11.4];
        let [el, ha] = if kind == 0.0 {
            [[s * 2.9, -2.4, 9.8], [s * 1.9, -4.8, 11.4]]
        } else {
            [[s * 3.6, -1.6, 12.6], [s * 1.75, -1.5, 15.4]]
        };
        ops.extend([
            add(Cone(V3(sh), V3(el), 0.75, r + 0.05), 0.4),
            add(Cone(V3(el), V3(ha), r + 0.05, r), 0.3),
            add(Ellipsoid(V3(ha), v(0.75, 0.75, 0.95), M3::ID), 0.3),
        ]);
    }
    &solid(Field::from_ops(&ops, cfg.vox(0.2), 0.6)) ^ &bx(-9.0, 9.0, -9.0, 9.0, -0.6, 30.0)
}

pub fn wraith(cfg: &Cfg, x: f64, y: f64, ang: f64, kind: f64, z: f64, s: f64) -> Manifold {
    turn(&punishment_wraith(cfg, kind).scale(s, s, s).translate(0.0, 0.0, z), x, y, ang)
}

/// Face-local wall sconce: a clawed bracket under a cup of flame.
pub fn torch(cfg: &Cfg, z: f64) -> Manifold {
    let mut rng = Rng::new((z * 7.0) as i64 as u64);
    let mut m = vec![
        bx(-1.0, 1.0, -0.7, 0.6, z - 3.0, z + 1.6),
        hook(cfg, &[v(0.0, 0.2, z - 2.6), v(0.0, -2.6, z - 2.4), v(0.0, -2.4, z + 0.6)], 0.95, 0.8, 7, 12),
    ];
    m.push(lathe(cfg, &[[0.0, -0.8], [0.7, -0.8], [1.6, 0.6], [1.6, 1.5], [0.0, 1.5]], 0.0, -2.4, z + 0.3, 20));
    union(&[m, vec![flame(cfg, 0.0, -2.4, z + 1.6, 5.4, 1.5, &mut rng, 4)]].concat())
}

/// Lift-off roof over the wall rectangle r and room inn, wall head at z. It seats in the 45-degree wall head cut by
/// `seat_hole(inn, z0, z, g)`, and its hollow underside is steeper than 45 degrees, so it prints upright without supports.
/// ridge: (x0, x1, y0, y1) of the flat top at z + rise + 3. Overlapping basalt slabs, iron ribs with rivets on the hips and
/// at the x (long sides) and y (ends) positions of ribs. Returns (roof, core), core = the cutter of the hollow.
pub fn hip_cover(
    cfg: &Cfg,
    r: [f64; 4],
    inn: [f64; 4],
    z: f64,
    rise: f64,
    ridge: [f64; 4],
    rng: &mut Rng,
    layers: usize,
    g: f64,
    eave: f64,
    ribs: [Vec<f64>; 2],
) -> [Manifold; 2] {
    let (zb, zt) = (z + eave + 1.4, z + rise + 3.0);
    let e = inset(r, -eave + 0.6);
    let at_ = |f: f64| {
        [e[0] + (ridge[0] - e[0]) * f, e[1] + (ridge[1] - e[1]) * f, e[2] + (ridge[2] - e[2]) * f, e[3] + (ridge[3] - e[3]) * f]
    };
    let mut m = vec![
        seat_plate(inn, z, g),
        frustum(&r, z, &inset(r, -eave), z + eave),
        frustum(&inset(r, -eave), z + eave - 0.01, &inset(r, -eave), zb),
        frustum(&e, zb - 0.01, &ridge, zt),
    ];
    let lap = cfg.pick(0.75, 0.95);
    let gw = cfg.pick(0.22, 0.35);
    let (mut cu, zs) = (Vec::new(), linspace(zb, zt - 0.6, layers + 1).collect::<Vec<_>>());
    let f = |q: f64| (q - zb) / (zt - zb);
    for (_, (a, b)) in zs.windows(2).map(|w| (w[0], w[1])).enumerate() {
        let (ra, rb) = (inset(at_(f(a)), -lap), inset(at_(f(b)), -0.12));
        // blunt butt
        let bt = cfg.pick(0.75, 1.15).min((b - a) * 0.4);
        // rock face under the butt, reached at 45 degrees
        let lo_ = at_(f(a));
        m.extend([frustum(&lo_, a - lap, &ra, a + 0.01), frustum(&ra, a, &ra, a + bt), frustum(&ra, a + bt - 0.01, &rb, b)]);
        let (ca, cb) = (inset(ra, 0.5), inset(rb, 0.5));
        let o = inset(lo_, -9.0);
        let lim = &(&(&bx(o[0], o[1], o[2], o[3], a - lap, b + 3.0) - &frustum(&inset(lo_, 0.5), a - lap - 0.01, &ca, a + 0.01))
            - &frustum(&ca, a, &ca, a + bt))
            - &frustum(&ca, a + bt - 0.01, &cb, b + 0.01);
        // clear of the hips, where a joint would shave the next face
        for [lo, hi, ax] in [[rb[0], rb[1], 0.0], [rb[2], rb[3], 1.0]] {
            let mut u_ = lo + rng.uniform(1.2, 4.6);
            while u_ < hi - 1.2 {
                let c = if ax == 0.0 {
                    &bx(u_ - gw, u_ + gw, -99.0, 99.0, a - lap, b) - &bx(-99.0, 99.0, cb[2], cb[3], 0.0, 199.0)
                } else {
                    &bx(-99.0, 99.0, u_ - gw, u_ + gw, a - lap, b) - &bx(cb[0], cb[1], -99.0, 99.0, 0.0, 199.0)
                };
                cu.push(&c ^ &lim);
                u_ += rng.uniform(4.6, 7.4);
            }
        }
    }
    let mut m = vec![diff(&union(&m), &cu)];
    // iron ribs: half width, height over the slope
    let (w, p) = (1.1, 1.25);
    let rib = |a: [f64; 3], b: [f64; 3], n: i64| -> Vec<Manifold> {
        let (a, b) = (V3(a), V3(b));
        let d_ = (b - a) / (b - a).len();
        let s = d_.cross(v(0.0, 0.0, 1.0));
        let s = s / s.len();
        let up = s.cross(d_);
        let up = if up[2] > 0.0 { up } else { -up };
        let q = vec![hull_points(&{
            let mut list = Vec::new();
            for c in [a, b] {
                for i in [-1, 1] {
                    for [k, j] in [[1.0, -1.0], [1.0, p - 0.4], [0.6, p + 0.2]] {
                        list.push(c + s * (i as f64 * w * k) + up * j);
                    }
                }
            }
            list
        })];
        [
            q,
            (0..n)
                .map(|k| {
                    ball(
                        cfg,
                        (a + (b - a) * (k as f64 + 0.5) / n as f64 + up * (p + 0.15))[0],
                        (a + (b - a) * (k as f64 + 0.5) / n as f64 + up * (p + 0.15))[1],
                        (a + (b - a) * (k as f64 + 0.5) / n as f64 + up * (p + 0.15))[2],
                        0.72,
                        [1.0, 1.0, 1.0],
                        10,
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat()
    };
    let ez = zb + 0.4;
    let l = rise.hypot(10.0);
    for i in [0, 1] {
        for j in [2, 3] {
            m.extend(rib(
                [e[i as usize], e[j as usize], ez],
                [ridge[i as usize], ridge[j as usize], zt],
                ((l / 3.6) as i64).max(4),
            ));
            let (sx, sy) = (if i != 0 { 1 } else { -1 }, if j == 3 { 1 } else { -1 });
            m.push(hook(
                cfg,
                &[
                    v(e[i as usize] - sx as f64 * 1.2, e[j as usize] - sy as f64 * 1.2, zb - 0.6),
                    v(e[i as usize] + sx as f64 * 0.7, e[j as usize] + sy as f64 * 0.7, zb + 3.4),
                    v(e[i as usize] - sx as f64 * 0.9, e[j as usize] - sy as f64 * 0.9, zb + 8.6),
                ],
                1.6,
                tip(cfg),
                9,
                12,
            ));
        }
    }
    for x in ribs[0].iter().copied() {
        let xr = x.max(ridge[0]).min(ridge[1]);
        for j in [2, 3] {
            m.extend(rib([x, e[j as usize], ez], [xr, ridge[j as usize], zt], ((l / 3.8) as i64).max(4)));
        }
    }
    for y in ribs[1].iter().copied() {
        let yr = y.max(ridge[2]).min(ridge[3]);
        for i in [0, 1] {
            m.extend(rib([e[i as usize], y, ez], [ridge[i as usize], yr, zt], ((l / 3.8) as i64).max(4)));
        }
    }
    // hollow, 2.7 mm of rock (measured level) over it at every height
    let t = 2.7;
    let zi = z - g;
    let (a0, _) = (inset(inn, 1.9), inset(ridge, 0.9));
    let top = zt - 3.6;
    let fi = (top - zb) / (zt - zb);
    let b1 = inset(at_(fi), t + 0.4);
    let b1 = [
        b1[0].min(-0.4 + (r[0] + r[1]) / 2.0),
        b1[1].max(0.4 + (r[0] + r[1]) / 2.0),
        b1[2].min(-0.4 + (r[2] + r[3]) / 2.0),
        b1[3].max(0.4 + (r[2] + r[3]) / 2.0),
    ];
    let core = frustum(&a0, zi - 0.1, &b1, top);
    // eave studs
    let q = inset(r, -eave);
    let mut st = {
        let mut list = Vec::new();
        for y in [q[2], q[3]] {
            for x in linspace(q[0] + 2.0, q[1] - 2.0, ((q[1] - q[0]) / 4.6) as i64 as usize) {
                list.push(ball(cfg, x, y, z + eave + 0.75, 0.72, [1.0, 1.0, 1.0], 10));
            }
        }
        list
    };
    for x in [q[0], q[1]] {
        for y in linspace(q[2] + 2.0, q[3] - 2.0, ((q[3] - q[2]) / 4.6) as i64 as usize) {
            st.push(ball(cfg, x, y, z + eave + 0.75, 0.72, [1.0, 1.0, 1.0], 10));
        }
    }
    [&diff(&union(&m), &[core.clone()]) + &union(&st), core]
}

/// Gear wheel in the face plane, centerd on (0, 0): toothed rim, spokes, hub with a pin.
pub fn cog(cfg: &Cfg, r: f64, y0: f64, y1: f64, n: i64, hub: f64, spokes: i64) -> Manifold {
    let w = (0.2 * r).max(cfg.pick(1.0, 1.2));
    let d = cfg.pick(1.3, 1.5);
    let mut m = vec![
        &cyl_y(0.0, 0.0, r, y0, y1, 48) - &cyl_y(0.0, 0.0, r - w, y0 - 9.0, y1 + 9.0, 48),
        cyl_y(0.0, 0.0, r * hub, y0 - 0.4, y1, 24),
        cyl_y(0.0, 0.0, (r * hub * 0.45).max(0.6), y0 - 1.1, y1, 14),
    ];
    let t = PI * r / n as f64;
    for k in 0..n {
        m.push(
            hull_points(&{
                let mut list = Vec::new();
                for s in [-1.0, 1.0] {
                    for y in [y0, y1] {
                        for [a, z] in [[t * 0.62, r - 0.5], [t * 0.36, r + d]] {
                            list.push(v(s * a, y, z));
                        }
                    }
                }
                list
            })
            .rotate(0.0, 360.0 * k as f64 / n as f64, 0.0),
        );
    }
    let b = (0.13 * r).max(cfg.pick(0.45, 0.6));
    for k in 0..spokes {
        m.push(bx(-b, b, y0 + 0.2, y1, 0.0, r - w * 0.5).rotate(0.0, 360.0 * k as f64 / spokes as f64 + 15.0, 0.0));
    }
    union(&m)
}

pub fn flat(m: &Manifold) -> Manifold {
    // lays a face-local relief on its back: (x, 0, z) -> (x, z, 0), relief up
    m.rotate(-90.0, 0.0, 0.0)
}

/// Flat round plate at p, thickness t along the unit vector d, centerd.
pub fn disc(p: V3, d: V3, r: f64, t: f64) -> Manifold {
    let d = d / d.len();
    let p = p;
    rod(p - d * t / 2.0, p + d * t / 2.0, r, 20)
}

/// Riveted pipe through pts with a flange at each end and about every `every` mm.
pub fn pipe(cfg: &Cfg, pts: &[V3], r: f64, every: f64) -> Manifold {
    let p = pts.to_vec();
    let mut m = vec![chain(&p, &[r], 16)];
    let (f, t) = (r + cfg.pick(0.5, 0.6), cfg.pick(0.9, 1.1));
    for (a, b) in p.windows(2).map(|w| (w[0], w[1])) {
        let l = (b - a).len();
        let d = (b - a) / l;
        let n = ((l / every) as i64).max(1);
        for k in 0..n {
            m.push(disc(a + d * l * (k as f64 + 0.5) / n as f64, d, f, t));
        }
    }
    union(&m)
}

/// Face-local wall board with hanging tools: tongs, hook, saw and key ring.
pub fn tool_board(cfg: &Cfg, l: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.62);
    let y = -1.1;
    let mut m = vec![bx(-l / 2.0, l / 2.0, -0.8, 0.5, z, z + 1.8), bx(-l / 2.0, l / 2.0, -0.8, 0.5, z - 9.0, z - 7.6)];
    let us = linspace(-l / 2.0 + 1.8, l / 2.0 - 1.8, 4).collect::<Vec<_>>();
    for u_ in us.iter().copied() {
        m.push(cyl_y(u_, z + 0.9, 0.75, -1.9, 0.2, 12));
    }
    // tongs
    let u_ = us[0];
    m.extend([
        chain(&[v(u_ - 0.5, y, z + 0.6), v(u_ + 0.75, y, z - 4.0), v(u_ - 0.5, y, z - 7.4)], &[r], 10),
        chain(&[v(u_ + 0.5, y, z + 0.6), v(u_ - 0.75, y, z - 4.0), v(u_ + 0.5, y, z - 7.4)], &[r], 10),
    ]);
    // hook on a chain
    let u_ = us[1];
    for k in 0..4 {
        m.push(ball(
            cfg,
            u_,
            -0.75,
            z - 0.6 - 1.3 * k as f64,
            0.9,
            if k % 2 != 0 { [0.65, 0.9, 1.05] } else { [1.0, 0.75, 1.0] },
            10,
        ));
    }
    m.push(chain(
        &[v(u_, y, z - 5.0), v(u_, y, z - 7.4), v(u_ + 0.9, y, z - 8.6), v(u_ + 1.9, y, z - 7.4)],
        &[r, r, r, r - 0.05],
        10,
    ));
    // saw
    let u_ = us[2];
    m.extend([
        hull_points(&{
            let mut list = Vec::new();
            for b in [-1.3, 0.1] {
                for [a, c] in [[-0.6, 0.2], [0.6, 0.2], [-1.2, -7.6], [0.9, -7.6]] {
                    list.push(v(u_ + a, b, z + c));
                }
            }
            list
        }),
        bx(u_ - 1.6, u_ + 1.5, -1.6, 0.1, z - 9.8, z - 7.5),
    ]);
    for k in 0..4 {
        m.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for b in [-1.2, 0.1] {
                        for c in [0.0, -1.2] {
                            list.push(v(u_ - 0.8 - 0.07 * k as f64, b, z - 1.0 - 1.4 * k as f64 + c));
                        }
                    }
                    list
                },
                [-1.2, 0.1].into_iter().map(|b| v(u_ - 1.65 - 0.07 * k as f64, b, z - 1.6 - 1.4 * k as f64)).collect::<Vec<_>>(),
            ]
            .concat(),
        ));
    }
    // ring of keys
    let u_ = us[3];
    m.extend([
        &cyl_y(u_, z - 1.4, 2.0, -1.5, -0.2, 24) - &cyl_y(u_, z - 1.4, 2.0 - cfg.pick(0.9, 1.05), -3.0, 1.0, 20),
        cyl_y(u_, z - 1.4, 1.3, -0.4, 0.3, 14),
    ]);
    for [d, e] in [[-1.0, 0.0], [0.7, 0.9]] {
        m.push(bx(u_ + d - 0.45, u_ + d + 0.45, -1.4, 0.2, z - 7.0 + e, z - 2.6));
    }
    for [d, e] in [[-1.0, 0.0], [0.7, 0.9]] {
        m.push(bx(u_ + d - 0.4, u_ + d + 1.3, -1.4, 0.2, z - 7.0 + e, z - 5.9 + e));
    }
    union(&m)
}

/// Smokestack: a tapering octagonal shaft with iron bands, a crown of claws and fire in its mouth.
pub fn forge_stack(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, a: f64, rng: &mut Rng) -> Manifold {
    let q = a / (PI / 8.0).cos();
    let o = |r0: f64, r1: f64, za: f64, zb: f64| cylinder(zb - za, r0, r1, 8).rotate(0.0, 0.0, 22.5).translate(x, y, za);
    let h = z1 - z0;
    let m = vec![
        o(q * 1.25, q, z0, z0 + h * 0.75),
        o(q, q * 1.24, z0 + h * 0.75 - 0.01, z0 + h * 0.87),
        o(q * 1.24, q * 1.24, z0 + h * 0.87 - 0.01, z1),
    ];
    let mut m = vec![diff(&union(&m), &[cylinder(9.0, q * 0.8, q * 0.95, 8).rotate(0.0, 0.0, 22.5).translate(x, y, z1 - 2.2)])];
    for f in [0.36, 0.6] {
        let r = q * (1.25 - 0.25 * f / 0.75) + 0.5;
        m.push(o(r, r, z0 + h * f, z0 + h * f + 1.5));
        for k in 0..8 {
            m.push(ball(
                cfg,
                polar(x, y, r * 0.96, 45.0 * k as f64)[0],
                polar(x, y, r * 0.96, 45.0 * k as f64)[1],
                z0 + h * f + 0.75,
                0.62,
                [1.0, 1.0, 1.0],
                10,
            ));
        }
    }
    for k in 0..4 {
        let e = |d_: f64, zz: f64| {
            let pt = polar(x, y, d_, 90.0 * k as f64 + 45.0);
            [pt[0], pt[1], zz]
        };
        m.push(horn(
            cfg,
            &[V3(e(q * 1.12, z1 - 1.4)), V3(e(q * 1.42, z1 + 1.4)), V3(e(q * 1.36, z1 + 4.2)), V3(e(q * 1.0, z1 + 6.6))],
            1.2,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    m.push(flame(cfg, x, y, z1 - 2.6, 8.4, q * 0.62, rng, 6));
    union(&m)
}

/// Imp about 9 mm tall facing -y. 0: squats and grips the bars, 1: perched, one hand raised.
pub fn life_imp(cfg: &Cfg, kind: f64) -> Manifold {
    let r = cfg.pick(0.48, 0.6);
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 0.3, 2.3), v(1.35, 1.2, 1.7), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 0.1, 3.7), v(1.25, 1.0, 1.0), M3::ID), 0.4),
        add(Ellipsoid(v(0.0, -0.4, 5.7), v(1.6, 1.4, 1.35), M3::ID), 0.3),
        add(Cone(v(0.0, -1.5, 5.4), v(0.0, -2.3, 5.2), 0.5, 0.42), 0.2),
        sub(Ellipsoid(v(-0.65, -1.7, 6.0), v(0.36, 0.5, 0.3), M3::ID), 0.08),
        sub(Ellipsoid(v(0.65, -1.7, 6.0), v(0.36, 0.5, 0.3), M3::ID), 0.08),
        sub(Ellipsoid(v(0.0, -1.75, 4.75), v(0.7, 0.5, 0.2), M3::ID), 0.08),
    ];
    for s in [-1.0, 1.0] {
        ops.extend([
            add(Cone(v(s * 0.8, 0.2, 1.6), v(s * 2.0, -1.0, 2.7), 0.85, 0.65), 0.3),
            add(Cone(v(s * 2.0, -1.0, 2.7), v(s * 1.6, -0.7, 0.5), 0.62, r), 0.2),
            add(Cone(v(s * 1.6, -0.6, 0.4), v(s * 1.8, -1.8, 0.3), 0.58, 0.55), 0.2),
            add(Cone(v(s * 1.3, -0.2, 6.0), v(s * 2.7, 0.3, 6.6), 0.6, r * 0.95), 0.2),
        ]);
        let ha = if kind == 0.0 || s < 0.0 { [s * 1.2, -2.6, 4.0] } else { [s * 3.2, -1.2, 7.2] };
        let el = if kind == 0.0 || s < 0.0 { [s * 2.2, -1.0, 3.2] } else { [s * 2.7, -0.4, 4.6] };
        ops.extend([
            add(Cone(v(s * 1.1, 0.0, 4.1), V3(el), 0.62, r), 0.25),
            add(Cone(V3(el), V3(ha), r, r), 0.2),
            add(Ellipsoid(V3(ha), v(0.72, 0.72, 0.72), M3::ID), 0.2),
        ]);
    }
    let mut m = vec![solid(Field::from_ops(&ops, cfg.vox(0.17), 0.6))];
    let t = cfg.pick(0.38, 0.54);
    for s in [-1.0, 1.0] {
        m.push(horn(cfg, &[v(s * 0.8, -0.5, 6.6), v(s * 1.3, -0.5, 7.7), v(s * 0.9, -0.9, 8.9)], 0.58, t, 0, 10, 1.0));
        let w = cfg.pick(0.42, 0.55);
        let (k, a, b, c) = ([s * 1.9, 1.7, 6.4], [s * 3.3, 1.9, 2.8], [s * 2.0, 2.2, 1.6], [s * 0.5, 1.1, 2.6]);
        m.extend([
            hull(&[k, a, b].into_iter().map(|q| ball(cfg, q[0], q[1], q[2], w, [1.0, 1.0, 1.0], 8)).collect::<Vec<_>>()),
            hull(&[k, b, c].into_iter().map(|q| ball(cfg, q[0], q[1], q[2], w, [1.0, 1.0, 1.0], 8)).collect::<Vec<_>>()),
            chain(&[v(s * 0.6, 0.7, 4.0), V3(k), V3(a)], &[0.65, 0.6, 0.5], 10),
        ]);
    }
    m.push(horn(
        cfg,
        &[v(0.0, 1.0, 1.0), v(0.6, 2.4, 0.7), v(2.2, 2.8, 0.8), v(3.2, 1.8, 1.6)],
        0.6,
        cfg.pick(0.45, 0.58),
        0,
        10,
        1.0,
    ));
    union(&m)
}

pub fn imp(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, kind: f64, s: f64) -> Manifold {
    turn(&life_imp(cfg, kind).scale(s, s, s).translate(0.0, 0.0, z - 0.15), x, y, ang)
}

/// Skull and crossed bones on a floor.
pub fn bones(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, z: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.72);
    let mut m = vec![skull(cfg, x, y, z + 1.4, 2.9, rng.uniform(-50.0, 50.0))];
    for k in 0..2 {
        let a = rng.uniform(0.0, 180.0).to_radians();
        let (px, py) = (x + rng.uniform(1.6, 2.6) * (if k != 0 { 1.0 } else { -1.0 }), y + rng.uniform(-1.4, 1.4));
        let (p, q) = ([px - 2.1 * a.cos(), py - 2.1 * a.sin(), z + 0.35], [px + 2.1 * a.cos(), py + 2.1 * a.sin(), z + 0.35]);
        m.push(rod(V3(p), V3(q), r, 12));
        for e in [p, q] {
            for d in [-0.45, 0.45] {
                m.push(ball(cfg, e[0] + d * a.sin(), e[1] - d * a.cos(), e[2], r + 0.2, [1.0, 1.0, 1.0], 12));
            }
        }
    }
    union(&m)
}

/// Shield of the legion hung on a face (face-local): horned heater shield; FDM: octagonal, without thin points.
pub fn life_shield(cfg: &Cfg, u_: f64, z: f64, k: usize, r: f64) -> Manifold {
    let b = vec![cyl_y(u_, z, r * 0.6, -1.1, 0.4, 16)];
    if cfg.fdm {
        return union(
            &[
                b.clone(),
                vec![
                    cyl_y(u_, z, r, -1.6, 0.4, 8),
                    mark(cfg, k, r * 0.74, -2.4, -1.4, false, None).translate(u_, 0.0, z),
                    ball(cfg, u_, -1.5, z + r * 0.8, 0.62, [1.0, 1.0, 1.0], 10),
                ],
            ]
            .concat(),
        );
    }
    union(&[b, vec![shield(cfg, u_, -0.7, z, k, r)]].concat())
}

/// Glaive flat on a face, foot at the origin, turned by ang degrees; k: side of the blade's hook.
pub fn glaive(cfg: &Cfg, l: f64, ang: f64, k: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.65);
    let b = hull_points(&{
        let mut list = Vec::new();
        for y in [-1.7, -0.7] {
            for [a, c] in [[-0.6, l * 0.76], [0.6, l * 0.76], [1.7, l * 0.84], [1.3, l * 0.93], [0.1, l], [-0.6, l * 0.9]] {
                list.push(v(k * a, y, c));
            }
        }
        list
    });
    let m = vec![
        rod(v(0.0, -1.2, 0.0), v(0.0, -1.2, l * 0.8), r, 12),
        b,
        cyl(0.0, -1.2, l * 0.74, r + 0.45, 1.1, 14),
        ball(cfg, 0.0, -1.2, 0.2, r + 0.35, [1.0, 1.0, 1.0], 12),
    ];
    union(&m).rotate(0.0, ang, 0.0)
}

/// Shelf on the inner face of the back wall; 45-degree underside.
pub fn shelf(z: f64, w: f64, d: f64) -> Manifold {
    let y = SD - WT;
    hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [a, b] in [[y + 0.3, z], [y - d, z], [y - d, z - 1.0], [y + 0.3, z - 1.0 - d]] {
                list.push(v(s * w / 2.0, a, b));
            }
        }
        list
    })
}

/// Stoppered soul bottle: 0 round flask, 1 tall phial, 2 square jar.
pub fn bottle(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, kind: f64) -> Manifold {
    let n = cfg.pick(0.62, 0.85).max(0.42 * r);
    let b: Manifold;
    if kind == 2.0 {
        b = hull_points(&{
            let mut list = Vec::new();
            for i in [-1.0, 1.0] {
                for j in [-1.0, 1.0] {
                    for [a, q] in [[r * 0.85, -0.2], [r * 0.85, h * 0.6], [n, h * 0.78]] {
                        list.push(v(i * a, j * a, q));
                    }
                }
            }
            list
        });
    } else {
        let prof = if kind == 0.0 {
            vec![[0.0, -0.2], [r * 0.7, -0.2], [r, h * 0.2], [r, h * 0.42], [n, h * 0.7], [0.0, h * 0.7]]
        } else {
            vec![[0.0, -0.2], [r * 0.9, -0.2], [r * 0.9, h * 0.6], [n, h * 0.76], [0.0, h * 0.76]]
        };
        b = lathe(cfg, &prof, 0.0, 0.0, 0.0, 20);
    }
    union(&[b, cyl(0.0, 0.0, h * 0.6, n, h * 0.32, 16), cyl(0.0, 0.0, h * 0.88, n + 0.3, cfg.pick(0.8, 1.1).max(h * 0.14), 16)])
        .translate(x, y, z)
}

/// Billowing steam: a leaning column of rolling puffs that widens upwards and breaks into three heads.
pub fn steam(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, rng: &mut Rng) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    let n = 9;
    for (i, t) in linspace(0.0, 1.0, n).enumerate() {
        let (cx, cy) = (x + 2.6 * (2.6 * t).sin() * t, y + 1.6 * (4.0 * t).sin());
        let q = 1.5 + 1.9 * t.powf(0.8) * (if t < 0.85 { 1.0 } else { 0.85 });
        let cz = z + (h - 3.0) * t;
        m.push(ball(cfg, cx, cy, cz, q, [1.0, 1.0, 1.0], 20));
        let a0 = 47 * i;
        for k in 0..if i != 0 { 4 } else { 0 } {
            let a = a0 as f64 + 90.0 * k as f64 + rng.uniform(-14.0, 14.0);
            m.push(ball(
                cfg,
                polar(cx, cy, q * 0.6, a)[0],
                polar(cx, cy, q * 0.6, a)[1],
                cz + rng.uniform(-0.5, 0.7),
                q * rng.uniform(0.6, 0.78),
                [1.0, 1.0, 1.0],
                16,
            ));
        }
    }
    let (cx, cy, cz) = (x + 2.6 * 2.6_f64.sin(), y + 1.6 * 4.0_f64.sin(), z + h - 3.0);
    for [a, d, u_, q] in [[40.0, 2.2, 1.4, 2.0], [170.0, 2.0, 2.4, 1.7], [285.0, 2.4, 0.6, 1.8]] {
        m.push(ball(cfg, polar(cx, cy, d, a)[0], polar(cx, cy, d, a)[1], cz + u_, q, [1.0, 1.0, 1.0], 18));
    }
    union(&m)
}

/// Bent rod through pts, with ball joints.
pub fn lay(cfg: &Cfg, pts: &[V3], r: f64, seg: usize) -> Manifold {
    let b = pts.iter().copied().map(|p| ball(cfg, p[0], p[1], p[2], r, [1.0, 1.0, 1.0], seg)).collect::<Vec<_>>();
    union(&b.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Lava tile of nx x ny squares, edge to edge. pools: (x, y, r) left molten, with ripples; swells: (x, y, r, h)
/// where the crust is pushed up by h; slabs: (x, y, r, turn, tilt) broken plates heaved up on edge.
/// The crust plates along an edge repeat with each grid square and are symmetric about its middle, so that cracks and heights
/// run on from tile to tile.
pub fn crust_tile(
    cfg: &Cfg,
    nx: usize,
    ny: usize,
    rng: &mut Rng,
    pools: &[[f64; 3]],
    swells: &[[f64; 4]],
    slabs: &[[f64; 5]],
    pitch: f64,
    lift: f64,
) -> Manifold {
    let (hx, hy) = (nx as f64 * G / 2.0, ny as f64 * G / 2.0);
    let mut seeds: Vec<[f64; 2]> = Vec::new();
    for (n, a, b, swap) in [(nx, hx, hy, false), (ny, hy, hx, true)] {
        for i in 0..n {
            for u in EDGE {
                for s in [-1.0, 1.0] {
                    let p = [-a + i as f64 * G + u, s * (b - 2.9)];
                    let p = if swap { [p[1], p[0]] } else { p };
                    // the corner seed belongs to both edges
                    if seeds.iter().all(|&q| len2(sub2(p, q)) > 1.5) {
                        seeds.push(p);
                    }
                }
            }
        }
    }
    let rim = seeds.len();
    let (mx, my) = (hx - 7.6, hy - 7.6);
    let kx = ((2.0 * mx / pitch).round_ties_even() as i64).max(1);
    let ky = ((2.0 * my / pitch).round_ties_even() as i64).max(1);
    for i in 0..kx {
        for j in 0..ky {
            let x = -mx + (i as f64 + 0.5 + rng.uniform(-0.3, 0.3)) * 2.0 * mx / kx as f64;
            seeds.push([x, -my + (j as f64 + 0.5 + rng.uniform(-0.3, 0.3)) * 2.0 * my / ky as f64]);
        }
    }
    let count = seeds.len();
    for [sx, sy, ox, oy] in
        [[-1.0, 1.0, -2.0 * hx, 0.0], [-1.0, 1.0, 2.0 * hx, 0.0], [1.0, -1.0, 0.0, -2.0 * hy], [1.0, -1.0, 0.0, 2.0 * hy]]
    {
        for i in 0..count {
            seeds.push([seeds[i][0] * sx + ox, seeds[i][1] * sy + oy]);
        }
    }
    let gap = cfg.pick(0.75, 0.95);
    let mut out = vec![bx(-hx, hx, -hy, hy, 0.0, LAVA)];
    for (i, c) in voronoi(&seeds).iter().take(count).enumerate() {
        let mid = mean2(c);
        if i >= rim && pools.iter().any(|q| len2(sub2(mid, [q[0], q[1]])) < q[2]) {
            continue;
        }
        // run on over the grid line, then trimmed
        let on = |a: f64, h: f64| if (a.abs() - h).abs() < 1e-6 { a + sign(a) * 2.0 } else { a };
        let far: Vec<[f64; 2]> = c.iter().map(|q| [on(q[0], hx), on(q[1], hy)]).collect();
        let cs = section(&ccw(&far)).offset(-gap / 2.0, JoinType::Miter, 2.0, 0);
        let ct = cs.offset(-cfg.pick(0.3, 0.35), JoinType::Miter, 2.0, 0);
        if ct.is_empty() {
            continue;
        }
        let (a, b) = (cs.to_polygons().swap_remove(0), ct.to_polygons().swap_remove(0));
        let (mut h, mut tilt) = (0.0, [0.0; 2]);
        if i >= rim {
            let swell = |q: &[f64; 4]| q[3] * (1.0 - (len2(sub2(mid, [q[0], q[1]])) / q[2]).powi(2)).max(0.0);
            h = rng.uniform(0.0, lift) + swells.iter().map(swell).sum::<f64>();
            tilt = [rng.uniform(-0.09, 0.09), rng.uniform(-0.09, 0.09)];
        }
        let mut p: Vec<V3> = a.iter().flat_map(|q| [LAVA - 0.4, PH - 0.35 + h * 0.6].map(|z| v(q[0], q[1], z))).collect();
        p.extend(b.iter().map(|q| v(q[0], q[1], PH + h + tilt[0] * (q[0] - mid[0]) + tilt[1] * (q[1] - mid[1]))));
        out.push(hull_points(&p));
    }
    for &[x, y, r, a, t] in slabs {
        let q: Vec<[f64; 2]> = (0..5)
            .map(|k| {
                let d = r * rng.uniform(0.8, 1.1);
                polar(0.0, 0.0, d, 72.0 * k as f64 + rng.uniform(-12.0, 12.0))
            })
            .collect();
        let s = hull_points(&q.iter().flat_map(|c| [v(c[0], c[1], -0.8), v(c[0] * 0.9, c[1] * 0.9, 0.7)]).collect::<Vec<_>>());
        let s = s.rotate(t, 0.0, 0.0).translate(0.0, 0.0, LAVA + 0.62 * r * t.to_radians().sin());
        out.push(s.rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    let w = cfg.pick(0.5, 0.65);
    for &[x, y, r] in pools {
        // slow folds in the molten surface, and gas bubbles
        let a0 = rng.uniform(0.0, 360.0);
        for (k, q) in arange(1.6, r - 0.6, 1.9).into_iter().enumerate() {
            let st = a0 + 75.0 * k as f64;
            let fold = |t: f64| {
                let p = polar(x, y, q * (1.0 + 0.12 * (3.0 * t.to_radians()).sin()), t);
                v(p[0], p[1], LAVA - 0.05)
            };
            out.push(lay(cfg, &linspace(st, st + 250.0, 14).map(fold).collect::<Vec<_>>(), w, 8));
        }
        for _ in 0..3 {
            let d = rng.uniform(0.2, 0.8) * r;
            let q = polar(x, y, d, rng.uniform(0.0, 360.0));
            out.push(ball(cfg, q[0], q[1], LAVA, rng.uniform(0.8, 1.3), [1.0, 1.0, 0.8], 16));
        }
    }
    &union(&out) ^ &bx(-hx, hx, -hy, hy, 0.0, 99.0)
}

pub fn pol(r: f64, deg: f64) -> [f64; 2] {
    let a = deg.to_radians();
    [r * a.cos(), r * a.sin()]
}

/// Square frustum about (x, y): half-size a at z0, b at z1.
pub fn square_frustum(a: f64, z0: f64, b: f64, z1: f64, x: f64, y: f64) -> Manifold {
    hull_points(&{
        let mut list = Vec::new();
        for [h, z] in [[a, z0], [b, z1]] {
            for i in [-1.0, 1.0] {
                for j in [-1.0, 1.0] {
                    list.push(v(x + i * h, y + j * h, z));
                }
            }
        }
        list
    })
}

/// Iron angle on each corner of a square tower of half-size W, over the ends of the basalt columns, with a rivet
/// every 6 mm.
pub fn corner_irons(cfg: &Cfg, w: f64, z0: f64, z1: f64) -> Manifold {
    let e = cfg.pick(0.9, 1.1);
    let mut m = vec![
        &(&(&bx(-w - e, w + e, -w - e, w + e, z0, z1) - &bx(-w - 2.0, w + 2.0, -w + 1.3, w - 1.3, z0 - 1.0, z1 + 1.0))
            - &bx(-w + 1.3, w - 1.3, -w - 2.0, w + 2.0, z0 - 1.0, z1 + 1.0))
            - &bx(-w + 0.5, w - 0.5, -w + 0.5, w - 0.5, z0 - 1.0, z1 + 1.0),
    ];
    for z in arange(z0 + 3.0, z1 - 1.5, 6.0) {
        for i in [-1.0, 1.0] {
            for j in [-1.0, 1.0] {
                for [a, b] in [[w + e, w - 0.2], [w - 0.2, w + e]] {
                    m.push(ball(cfg, i * a, j * b, z, 0.6, [1.0, 1.0, 1.0], 12));
                }
            }
        }
    }
    union(&m)
}
