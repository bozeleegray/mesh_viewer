use crate::geom::{M3, V3, interp, linspace, v};
use crate::kits::ruin::{PH, SEWER_CLIP, STOREY, block, creeper, flags, gap, halfspace_cut, mound, rubble};
use crate::kits::ruin_props::fracture;
use crate::kits::village::{G, arange, bx, ccw, cyl_y, diff, hull, prism, prism_on, relief_slab, section, sphere, union};
use crate::kits::village_arch::voussoirs;
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// wall walk and bridge deck
pub const WALK_Z: f64 = PH + STOREY;
/// half depth of the wall body
pub const WALL_B: f64 = 11.2;
/// socket line of the wall walk
pub const JOINT_Y: f64 = 1.0;
/// outer faces of parapet and walk edge (blocks stand up to 0.4 mm proud)
pub const EDGE: f64 = 12.3;
/// parapet thickness
pub const PT: f64 = 2.4;
/// depth of the facing courses in front of the core
pub const FT: f64 = 3.0;
pub const AL: f64 = 3.0 * G;
/// half depth of piers and arches
pub const AB: f64 = 10.4;
/// arch centres and half width: piers 8.1 mm, half piers at the joints
pub const AW: f64 = 15.0;
/// arch centres and half width: piers 8.1 mm, half piers at the joints
pub const AX: f64 = 19.05;
/// springing: the crown is 38 mm above the paving
pub const AZS: f64 = PH + 23.0;
/// height of the ashlar body
pub const AH: f64 = 41.4;
/// foot of the corbelled string course
pub const AZC: f64 = PH + AH;
/// channel bed
pub const ABED: f64 = AZC + 3.2;
/// top of the channel kerbs
pub const RIM: f64 = ABED + 5.4;
/// half width of the channel (that of the sewer tiles)
pub const CHW: f64 = 6.3;
/// socket lines in the kerbs
pub const RIM_Y: f64 = 9.4;
/// outer faces of the channel
pub const AE: f64 = 12.2;

/// Face-local solid onto the front (side -1, outer face y = -b) or the back (side 1, y = b; mirrored in x).
pub fn face(m: &Manifold, side: f64, b: f64, xc: f64) -> Manifold {
    if side < 0.0 { m.translate(xc, -b, 0.0) } else { m.rotate(0.0, 0.0, 180.0).translate(xc, b, 0.0) }
}

/// Round arch opening: half width w, springing zs, from z0 up.
pub fn arch(cfg: &Cfg, u: f64, w: f64, zs: f64, z0: f64, y0: f64, y1: f64, grow: f64) -> Manifold {
    union(&[bx(u - w - grow, u + w + grow, y0, y1, z0, zs), cyl_y(u, zs, w + grow, y0, y1, cfg.seg(128))])
}

/// Solid wall, length L centered on xc, faces at y = -b and b, n ashlar courses from z0 over the height h. arches: (x, w, zs)
/// round arches of half width w springing at zs, with a voussoir ring on both faces and jointed reveals.
/// clear: face-local (u0, u1, z0, z1, side) windows kept free of blocks. top: height left off for a paving.
pub fn mass(
    cfg: &Cfg,
    l: f64,
    b: f64,
    z0: f64,
    h: f64,
    n: f64,
    rng: &mut Rng,
    arches: &[V3],
    ring: f64,
    clear: &[[f64; 5]],
    xc: f64,
    top: f64,
) -> Manifold {
    let c = h / n;
    let m = bx(-l / 2.0, l / 2.0, -b, b, z0, z0 + h);
    let mut adds = Vec::new();
    let mut cuts = Vec::new();
    for s in [-1.0, 1.0] {
        let t = ashlar_texture(cfg, l, z0, z0 + h, rng, 0, false, true, Some([c, c]), cfg.choose([6.0, 9.0], [8.5, 12.0]));
        let ar = arches.iter().copied().map(|V3([x, w, zs])| v(-s * (x - xc), w, zs)).collect::<Vec<_>>();
        let mut t = diff(
            &t,
            &[
                ar.iter()
                    .copied()
                    .map(|V3([u, w, zs])| arch(cfg, u, w, zs, z0 - 1.0, -3.0, 3.0, ring + 0.25))
                    .collect::<Vec<_>>(),
                {
                    let mut list = Vec::new();
                    for [a, q, zc, zd, sd] in clear.iter().copied() {
                        if sd == s {
                            list.push(bx(a, q, -3.0, 3.0, zc, zd));
                        }
                    }
                    list
                },
            ]
            .concat(),
        );
        for V3([u, w, zs]) in ar.iter().copied() {
            let jamb = &arch(cfg, u, w, zs, z0, -0.45, 0.3, ring) - &bx(-99.0, 99.0, -9.0, 9.0, zs, 99.0);
            let jamb = diff(
                &jamb,
                &arange(z0 + c, zs - 1.0, c)
                    .into_iter()
                    .map(|z| bx(-99.0, 99.0, -9.0, -0.05, z - gap(cfg) / 2.0, z + gap(cfg) / 2.0))
                    .collect::<Vec<_>>(),
            );
            t = union(&[
                t.clone(),
                jamb,
                voussoirs(
                    cfg,
                    "round",
                    u,
                    z0,
                    2.0 * w,
                    zs + w - z0,
                    ring,
                    -0.55,
                    0.3,
                    Some(((PI * (w + ring / 2.0) / 3.6).round_ties_even() as i64 | 1) as f64),
                    true,
                    false,
                    None,
                ),
            ]);
        }
        adds.push(face(&t, s, b, 0.0));
    }
    let m = union(&[vec![m.clone()], adds].concat());
    for V3([x, w, zs]) in arches.iter().copied() {
        let x = x - xc;
        cuts.push(arch(cfg, x, w, zs, z0 - 5.0, -30.0, 30.0, 0.0));
        // joints of the reveals and of the soffit
        if !cfg.fdm {
            let (g, k) = (gap(cfg), (PI * (w + ring / 2.0) / 3.6).round_ties_even() as i64 | 1);
            let mut js = arange(z0 + c, zs + 0.1, c)
                .into_iter()
                .map(|z| bx(x - w - 9.0, x + w + 9.0, -b + 0.8, b - 0.8, z - g / 2.0, z + g / 2.0))
                .collect::<Vec<_>>();
            js.extend((1..k).map(|i| {
                bx(0.0, w + 9.0, -b + 0.8, b - 0.8, -g / 2.0, g / 2.0)
                    .rotate(0.0, -180.0 * i as f64 / k as f64, 0.0)
                    .translate(x, 0.0, zs)
            }));
            js.extend((0..((zs - z0) / c) as i64).flat_map(|i| {
                (if i % 2 != 0 { [-4.2, 4.2].to_vec() } else { vec![0.0] }).into_iter().map(move |y| {
                    bx(x - w - 9.0, x + w + 9.0, y - g / 2.0, y + g / 2.0, z0 + i as f64 * c, z0 + (i + 1) as f64 * c)
                })
            }));
            cuts.push(&union(&js) ^ &arch(cfg, x, w, zs, z0, -30.0, 30.0, 0.3));
        }
    }
    // room for the paving, which has open joints
    if top != 0.0 {
        cuts.push(bx(-l, l, -b - 3.0, b + 3.0, z0 + h - top, z0 + h + 1.0));
    }
    diff(&m, &cuts).translate(xc, 0.0, 0.0)
}

/// Broken end of a `mass`: (cutter, core stones). Material beyond the line prof [(z, x), ...] is taken away toward xlim
/// (sgn 1: x > line). zs: course heights. The two facings and the core, in strips, step back by different
/// amounts in every course; loose core stones stick out between them.
pub fn broken(
    cfg: &Cfg,
    prof: &[[f64; 2]],
    xlim: f64,
    sgn: f64,
    zs: &[f64],
    b: f64,
    rng: &mut Rng,
    amp: f64,
) -> (Manifold, Manifold) {
    let mut line = prof.to_vec();
    line.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let (z, x): (Vec<f64>, Vec<f64>) = line.iter().map(|p| (p[0], p[1])).unzip();
    let nc = cfg.choose(4, 2);
    let ys = [
        vec![-b - 6.0, -b + FT],
        linspace(-b + FT, b - FT, (nc + 1) as usize).collect::<Vec<_>>()[1..].iter().copied().collect::<Vec<_>>(),
        vec![b + 6.0],
    ]
    .concat();
    let mut cuts = Vec::new();
    let mut stones_ = Vec::new();
    for (za, zb) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()) {
        let x_ = interp((za + zb) / 2.0, &z, &x);
        for (k, (ya, yb)) in ys[..ys.len() - 1].iter().copied().zip(ys[1..].iter().copied()).enumerate() {
            let core = 0 < k as i64 && (k as i64) < ys.len() as i64 - 2;
            let q = x_ + (if !core { rng.uniform(-amp, amp) } else { -sgn * rng.uniform(0.2, 2.0) });
            cuts.push(bx(
                q.min(xlim),
                q.max(xlim),
                ya - 0.01,
                yb + 0.01,
                za - (if za > zs[0] { 0.01 } else { 0.0 }),
                zb + (if zb == zs[zs.len() - 1] { 30.0 } else { 0.01 }),
            ));
            if core && zb < zs[zs.len() - 1] && rng.unit() < 0.8 {
                stones_.push(block(
                    cfg,
                    q - sgn * 0.5,
                    (ya + yb) / 2.0 + rng.uniform(-0.8, 0.8),
                    (za + zb) / 2.0,
                    rng.uniform(2.6, 3.8),
                    rng,
                    35.0,
                ));
            }
        }
    }
    (union(&cuts), union(&stones_))
}

/// Missing facing stone, w wide in course k at u: (cutter, rubble core in the pocket). World frame.
pub fn robbed(cfg: &Cfg, u: f64, k: f64, w: f64, side: f64, b: f64, z0: f64, c: f64, rng: &mut Rng) -> (Manifold, Manifold) {
    let (za, zb) = (z0 + k * c, z0 + (k + 1.0) * c);
    let x = -side * u;
    let cut =
        bx(x - w / 2.0, x + w / 2.0, (side * (b - 1.5)).min(side * (b + 3.0)), (side * (b - 1.5)).max(side * (b + 3.0)), za, zb);
    let n = ((w / 2.2) as i64).max(2);
    let core = union(
        &(0..n)
            .map(|i| {
                block(
                    cfg,
                    x + (i as f64 + 0.5) * w / n as f64 - w / 2.0,
                    side * (b - 1.7),
                    (za + zb) / 2.0 + rng.uniform(-0.3, 0.3),
                    (c * 0.62).min(2.6),
                    rng,
                    40.0,
                )
            })
            .collect::<Vec<_>>(),
    );
    (cut, &core ^ &bx(x - w / 2.0, x + w / 2.0, -b, b, za - 0.1, zb + 0.1))
}

pub fn rob(cfg: &Cfg, m: &Manifold, spots: &[[f64; 4]], b: f64, z0: f64, c: f64, rng: &mut Rng) -> Manifold {
    let ps = spots.iter().copied().map(|s| robbed(cfg, s[0], s[1], s[2], s[3], b, z0, c, rng)).collect::<Vec<_>>();
    union(
        &[
            vec![diff(m, &ps.iter().cloned().map(|p| p.0.clone()).collect::<Vec<_>>())],
            ps.iter().cloned().map(|p| p.1.clone()).collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Paved ground strip one square deep, bevelled in front and behind and flat at the joints.
pub fn plate(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, size: f64, h: f64) -> Manifold {
    let y = G / 2.0 - 0.1;
    union(&[
        prism(&[[-y, 0.0], [y, 0.0], [y, h - 0.9], [y - 0.7, h - 0.2], [-y + 0.7, h - 0.2], [-y, h - 0.9]], x0, x1),
        flags(cfg, x0, x1, -y + 0.8, y - 0.8, h - 1.0, h, rng, size, 0.12, 0.25, None),
    ])
}

pub fn stones(cfg: &Cfg, pts: &[[f64; 2]], rng: &mut Rng, z: f64, s: [f64; 2], tilt: f64) -> Vec<Manifold> {
    pts.iter().copied().map(|[x, y]| block(cfg, x, y, z + 0.2, rng.uniform(s[0], s[1]), rng, tilt)).collect::<Vec<_>>()
}

pub fn ivy(cfg: &Cfg, path: &[[f64; 2]], side: f64, b: f64, rng: &mut Rng) -> Manifold {
    face(&creeper(cfg, path, rng, None, None, 1.7), side, b, 0.0)
}

pub fn spill(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    h: f64,
    rng: &mut Rng,
    n: i64,
    spots: &[[f64; 4]],
    lim: [f64; 2],
    z: f64,
    size: [f64; 2],
) -> Manifold {
    let y = G / 2.0 - 0.2;
    let b = [(cx - rx).max(lim[0]), (cx + rx).min(lim[1]), (cy - ry).max(-y), (cy + ry).min(y)];
    rubble(cfg, &mound(cx, cy, rx, ry, h), b, rng, n as usize, size, z, spots, 0.35, &[])
}

pub fn wn(cfg: &Cfg) -> i64 {
    cfg.choose(10, 8)
}

/// Parapet along the front edge of a walk, with a crenel on every 12.7 mm grid line. merlons: (x, state), state =
/// 'whole', 'low' (half of its top course gone), 'gone' (breast only), 'out' (breast gone too) or 'left' / 'right' (whole,
/// and closed on that side, where it turns the corner).
pub fn parapet(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, merlons: &[(f64, &'static str)]) -> Manifold {
    let zw = WALK_Z;
    let [c, n] = cfg.choose([3.6, 3.0], [4.5, 2.0]);
    let (zb, zt) = (zw + c, zw + n * c);
    let tex = ashlar_texture(cfg, x1 - x0, zw, zt, rng, 0, false, false, Some([c, c]), cfg.choose([5.0, 7.5], [8.5, 12.0]));
    let xm = (x0 + x1) / 2.0;
    let par = union(&[
        bx(x0, x1, -EDGE, -EDGE + PT, zw - 0.5, zt),
        face(&tex, -1.0, EDGE, xm),
        tex.rotate(0.0, 0.0, 180.0).translate(xm, -EDGE + PT, 0.0),
    ]);
    let mut cuts = Vec::new();
    for (x, st) in merlons.iter().copied() {
        cuts.extend({
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                if st != (if s > 0.0 { "right" } else { "left" }) {
                    list.push(bx(
                        x + s * 6.36 - (if s > 0.0 { 3.0 } else { 0.0 }),
                        x + s * 6.36 + (if s > 0.0 { 0.0 } else { 3.0 }),
                        -20.0,
                        -8.0,
                        zb,
                        80.0,
                    ));
                }
            }
            list
        });
        if matches!(st, "left" | "right") {
            continue;
        }
        let s = rng.choice(&[-1.0, 1.0]);
        if st == "low" {
            let q = x + s * rng.uniform(-0.8, 0.8);
            cuts.push(bx(q.min(x + s * 7.0), q.max(x + s * 7.0), -20.0, -8.0, zt - c, 80.0));
            cuts.push(chip(v(x - s * 2.9, -EDGE, zt - 0.6), v(-s * 0.8, -0.7, 1.0), 3.4));
        } else if st == "gone" {
            cuts.push(bx(x - 7.0, x + 7.0, -20.0, -8.0, zb, 80.0));
        } else if st == "out" {
            let q = rng.uniform(4.4, 5.6);
            cuts.extend([bx(x - 7.0, x + 7.0, -20.0, -8.0, zb, 80.0), bx(x - q, x + q, -20.0, -8.0, zw + 0.02, 80.0)]);
        } else {
            cuts.push(chip(v(x + s * 2.6, -EDGE, zt - 0.5), v(s * 0.7, -0.7, 1.0), 3.4));
        }
    }
    diff(&par, &cuts)
}

/// Walk and parapet of a wall run x0..x1: a corbelled string course on both sides, flags, and the parapet.
pub fn wall_top(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, merlons: &[(f64, &'static str)]) -> Manifold {
    let zw = WALK_Z;
    let lip = vec![
        [-WALL_B + 0.5, zw - 3.2],
        [-WALL_B, zw - 3.2],
        [-EDGE, zw - 2.1],
        [-EDGE, zw],
        [EDGE, zw],
        [EDGE, zw - 2.1],
        [WALL_B, zw - 3.2],
        [WALL_B - 0.5, zw - 3.2],
    ];
    let slab = &prism(&lip, x0, x1) - &bx(x0 - 1.0, x1 + 1.0, -EDGE + PT - 0.2, EDGE + 1.0, zw - 1.0, zw + 1.0);
    union(&[
        slab,
        flags(cfg, x0, x1, -EDGE + PT - 0.3, EDGE, zw - 1.6, zw, rng, 6.0, 0.12, 0.25, None),
        parapet(cfg, x0, x1, rng, merlons),
    ])
}

/// Corner knocked off: the half-space above the plane through p with normal n, within r of p.
pub fn chip(p: V3, n: V3, r: f64) -> Manifold {
    &halfspace_cut(p, n, 8.0) ^ &bx(p[0] - r, p[0] + r, p[1] - r, p[1] + r, p[2] - r, p[2] + r)
}

pub fn wall_sockets(cfg: &Cfg, ends: &[V3]) -> Manifold {
    union(&ends.iter().copied().map(|e| dogbone_socket(cfg, e.0, WALK_Z, 3.0, 2.4, 2.2, 4.0)).collect::<Vec<_>>())
}

/// Blind cross arrow loop in a dressed frame, face-local: (frame, cutter).
pub fn slit(cfg: &Cfg, u: f64, z: f64) -> (Manifold, Manifold) {
    let w = cfg.pick(1.3, 1.6);
    let fr = bx(u - 3.6, u + 3.6, -0.75, 0.4, z - 2.0, z + 11.6);
    (
        diff(
            &fr,
            &[hull(&[bx(u - 2.0, u + 2.0, -2.0, -0.74, z - 0.6, z + 10.0), bx(u - w / 2.0, u + w / 2.0, -0.1, 0.0, z, z + 9.4)])],
        ),
        union(&[bx(u - w / 2.0, u + w / 2.0, -2.0, 2.6, z, z + 9.4), bx(u - 2.1, u + 2.1, -2.0, 2.6, z + 4.2, z + 4.2 + w)]),
    )
}

pub fn tri(p: &[[f64; 2]]) -> CrossSection {
    section(&ccw(p))
}

pub fn an(cfg: &Cfg) -> i64 {
    cfg.choose(12, 9)
}

/// Battered buttress on both faces of a pier: courses that step back upward, and an impost block.
pub fn buttress(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng) -> Manifold {
    let n = cfg.choose(6, 5);
    let z1 = AZS - 1.8;
    let (c, g) = ((z1 - PH) / n as f64, gap(cfg) / 2.0);
    let mut out = Vec::new();
    for k in 0..n {
        let y = AE + 0.3 - 0.95 * k as f64 / (n - 1) as f64;
        out.extend([-1.0, 1.0].into_iter().map(|s| {
            bx(
                x0,
                x1,
                (s * (AB - 0.4)).min(s * (y - 0.35)),
                (s * (AB - 0.4)).max(s * (y - 0.35)),
                PH + k as f64 * c - 0.01,
                PH + (k + 1) as f64 * c,
            )
        }));
        let xs = if x1 - x0 > 6.0 && k % 2 != 0 { vec![x0, (x0 + x1) / 2.0 + rng.uniform(-0.8, 0.8), x1] } else { vec![x0, x1] };
        out.extend({
            let mut list = Vec::new();
            for (a, b) in xs[..xs.len() - 1].iter().copied().zip(xs[1..].iter().copied()) {
                for s in [-1.0, 1.0] {
                    list.push(bx(
                        a + (if a > x0 { g } else { 0.0 }),
                        b - (if b < x1 { g } else { 0.0 }),
                        (s * (AB - 0.4)).min(s * y),
                        (s * (AB - 0.4)).max(s * y),
                        PH + k as f64 * c + g,
                        PH + (k + 1) as f64 * c - g,
                    ));
                }
            }
            list
        });
    }
    let y = AE + 0.3;
    let imp = hull(&[
        bx(x0, x1, -y + 0.9, y - 0.9, z1 - 0.01, z1 + 0.1),
        bx(x0, x1, -y, y, z1 + 0.9, z1 + 1.8),
        bx(x0, x1, -AB, AB, z1 + 1.8, z1 + 3.4),
    ]);
    union(&[out, vec![imp]].concat())
}

/// Water channel on the arches: string course, coursed kerbs, plastered bed with water, and cover slabs let in
/// flush with the kerbs at the places in slabs.
pub fn channel(cfg: &Cfg, rng: &mut Rng, x0: f64, x1: f64, slabs: &[[f64; 2]]) -> Manifold {
    let g = gap(cfg);
    let (l, xm) = (x1 - x0, (x0 + x1) / 2.0);
    let prof = vec![[-AB, AZC - 0.01], [AB, AZC - 0.01], [AE, AZC + 1.8], [AE, RIM], [-AE, RIM], [-AE, AZC + 1.8]];
    let mut m = prism(&prof, x0, x1);
    for s in [-1.0, 1.0] {
        let c = (RIM - AZC - 2.4) / 2.0;
        let t = ashlar_texture(cfg, l, AZC + 2.4, RIM, rng, 1, false, false, Some([c, c]), cfg.choose([7.0, 10.0], [9.0, 13.0]));
        m = union(&[m.clone(), face(&t, s, AE, xm)]);
    }
    let mut cuts = vec![bx(x0 - 1.0, x1 + 1.0, -CHW, CHW, ABED, RIM + 1.0)];
    let mut x = x0 + rng.uniform(4.0, 7.0);
    while x < x1 - 3.0 {
        cuts.push(bx(x - g / 2.0, x + g / 2.0, -20.0, 20.0, RIM - 0.4, RIM + 1.0));
        x += rng.uniform(6.0, 9.0);
    }
    let m = diff(&m, &cuts);
    let st = if cfg.draft { 1.2 } else { 0.5 };
    let (xs, ys) = (
        linspace(x0, x1, ((l / st) as i64 + 1) as usize).collect::<Vec<_>>(),
        linspace(-CHW - 0.4, CHW + 0.4, ((13.4 / st) as i64 + 1) as usize).collect::<Vec<_>>(),
    );
    let water = relief_slab(&xs, &ys, ABED - 0.5, |x, y| {
        let env = ((l / 2.0 - (x - xm).abs()) / 2.0).clamp(0.0, 1.0);
        let wave = (y * 1.7 + (x * 0.8).sin()).sin() * (x * 1.1 + 0.6 * (y * 0.7).sin()).cos();
        ABED + 1.7 + env * cfg.pick(0.2, 0.28) * wave
    });
    let mut m = union(&[m.clone(), water]);
    let th = cfg.pick(1.8, 2.0);
    for [x, w] in slabs.iter().copied() {
        m = diff(&m, &[bx(x - w / 2.0 - g, x + w / 2.0 + g, -CHW - 2.2 - g, CHW + 2.2 + g, RIM - 0.5, RIM + 1.0)]);
        m = union(&[m.clone(), bx(x - w / 2.0, x + w / 2.0, -CHW - 2.2, CHW + 2.2, RIM - th, RIM)]);
    }
    m
}

pub fn aq_sockets(cfg: &Cfg, ends: &[[f64; 2]]) -> Manifold {
    let mut out = Vec::new();
    for [x, ang] in ends.iter().copied() {
        out.extend(
            [-1.0, 1.0]
                .into_iter()
                .map(|s| dogbone_socket(cfg, [x, s * RIM_Y, ang], RIM, 3.0, SEWER_CLIP[0], SEWER_CLIP[1], SEWER_CLIP[2])),
        );
    }
    union(&out)
}

/// Water or lime running along pts [(x, y, z, half width, half depth), ...]: hulls of flattened balls.
pub fn flow(pts: &[[f64; 5]]) -> Manifold {
    let b = pts
        .iter()
        .copied()
        .map(|[x, y, z, w, d]| sphere(1.0, 20).scale(w, d, w.max(d) * 0.8).translate(x, y, z))
        .collect::<Vec<_>>();
    union(&b[..b.len() - 1].iter().zip(&b[1..]).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Lime crust where the channel leaks: a run of thin drips down a face, thickest under the string course.
pub fn stains(cfg: &Cfg, side: f64, u: f64, z0: f64, ln: f64, rng: &mut Rng, b: f64) -> Manifold {
    let mut out = Vec::new();
    for [o, f] in [[-2.9, 0.4], [-1.7, 0.8], [-0.4, 0.55], [0.8, 1.0], [2.1, 0.5]] {
        let (x, y, z1) = (-side * (u + o), side * (b + 0.1), z0 - ln * f * rng.uniform(0.9, 1.1));
        out.push(flow(&[
            [x, y, z0, 1.05, 0.75],
            [x + rng.uniform(-0.3, 0.3), y, (2.0 * z0 + z1) / 3.0, 0.8, 0.65],
            [x, y, z1, cfg.pick(0.45, 0.6), 0.55],
        ]));
    }
    union(&out)
}

/// Drop crumbs that a break leaves in the air: keep the bodies over 50 mm3.
pub fn no_crumbs(m: &Manifold) -> Manifold {
    union(&{
        let mut list = Vec::new();
        for p in m.decompose() {
            if p.volume() > 50.0 {
                list.push(p.clone());
            }
        }
        list
    })
}

/// Fallen arch stone: a wedge, 7 mm deep, tooled on its face.
pub fn voussoir(rng: &mut Rng, s: f64) -> Manifold {
    let p = [[-1.6, 0.0], [1.6, 0.0], [2.2, 5.0], [-2.2, 5.0]];
    let xz = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
    let m = prism_on(&p.map(|[x, z]| [x * s, z * s]), -3.5, 3.5, xz, V3::splat(0.0));
    diff(&m, &fracture(v(1.8, -3.2, 4.6), v(1.0, -1.0, 1.0), rng, 1, 0.45, 0.8))
}
