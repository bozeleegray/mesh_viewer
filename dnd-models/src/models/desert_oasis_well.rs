//! Oasis Well (2x2). Pieces: base (one print; solid scenery).
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::desert::{trough, water, PH};
use crate::kits::village::{arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, jar, rod, sphere, union, G};
use crate::kits::village_terrain::ripple_plate;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(281);
    let hp = G - 0.2;
    let sg = cfg.seg(64);
    let (wx, wy) = (0.0, 2.0);
    let mut parts: Vec<Manifold> = Vec::new();
    // paved apron under the canopy: flagstones with grooved joints
    let apron = cyl(wx, wy, PH - 0.1, 12.0, 0.6, sg);
    let gw = cfg.pick(0.4, 0.6);
    let mut joints = [8.8]
        .into_iter()
        .map(|rr| &cyl(wx, wy, PH + 0.2, rr + gw / 2.0, 1.0, sg) - &cyl(wx, wy, PH, rr - gw / 2.0, 2.0, sg))
        .collect::<Vec<_>>();
    for j in 0..10 {
        let a = 360.0 * j as f64 / 10.0 + 9.0;
        joints.push(bx(7.5, 12.5, -gw / 2.0, gw / 2.0, PH + 0.2, PH + 1.0).rotate(0.0, 0.0, a).translate(wx, wy, 0.0));
    }
    parts.push(diff(&apron, &joints));
    // well curb: coursed stone ring with a 45-degree coping
    let (ro, ri, hc) = (7.2, 5.0, 6.0);
    let curb = &cyl(wx, wy, PH - 0.1, ro, hc, sg) - &cyl(wx, wy, PH + 0.5, ri, 20.0, sg);
    let mut cuts: Vec<Manifold> = Vec::new();
    for (k, z) in arange(PH + 1.6, PH + hc - 1.0, 1.8).into_iter().enumerate() {
        cuts.push(&cyl(wx, wy, z, ro + 1.0, gw, sg) - &cyl(wx, wy, z - 1.0, ro - cfg.pick(0.3, 0.45), 3.0, sg));
        for j in 0..9 {
            let a = 360.0 * (j as f64 + 0.5 * modulo(k as f64, 2.0)) / 9.0;
            cuts.push(bx(ro - 0.4, ro + 1.0, -gw / 2.0, gw / 2.0, z - 1.8 + gw, z).rotate(0.0, 0.0, a).translate(wx, wy, 0.0));
        }
    }
    let curb = diff(&curb, &cuts);
    let coping = &union(&[cone(wx, wy, PH + hc - 0.1, ro, ro + 0.4, 0.4, sg), cyl(wx, wy, PH + hc + 0.3, ro + 0.4, 0.9, sg)])
        - &cyl(wx, wy, PH, ri, 20.0, sg);
    let dark = cyl(wx, wy, PH + 0.4, ri + 0.05, 1.0, sg);
    // FDM: one ripple ring; the outer ring (r 3.6) is sliced near-tangentially by the 7.2 mm clip square (#507)
    parts.extend([curb, coping, dark, water(cfg, wx - 4.0, wx + 4.0, wy - 4.0, wy + 4.0, PH + 1.4, &mut rng, cfg.choose(2, 1))]);
    // pulley frame: two posts with 45-degree knee braces, a cross beam, a grooved wheel, rope and bucket
    let zbm = PH + 26.0;
    let pw = 1.0;
    for sx in [-1.0, 1.0] {
        let px = wx + sx * 8.6;
        parts.push(bx(px - pw, px + pw, wy - pw, wy + pw, PH - 0.1, zbm + 1.2));
        parts.push(rod(v(px, wy, zbm - 4.5), v(px - sx * 4.0, wy, zbm - 0.5), cfg.r_haft(0.6), cfg.seg(24)));
        // overlap the curb (r 7.2) by 0.1 mm instead of touching it along a line
        let pb = pw + 0.5;
        parts.push(bx(px - pb, px + pb, wy - pb, wy + pb, PH - 0.1, PH + 1.6));
    }
    let beam = hull(&[
        cyl_x(wy, zbm, 1.1, wx - 9.8, wx + 9.8, cfg.seg(16)),
        bx(wx - 9.8, wx + 9.8, wy - 0.05, wy + 0.05, zbm - 1.1 * 1.414, zbm - 1.1 * 1.414 + 0.01),
    ]);
    parts.push(beam);
    let wr = 2.6;
    let hw = cfg.pick(0.8, 1.3);
    let wheel = cyl_x(wy, zbm - wr - 0.6, wr, wx - hw, wx + hw, cfg.seg(32));
    let wheel = diff(
        &wheel,
        &[&cyl_x(wy, zbm - wr - 0.6, wr + 1.0, wx - 0.3, wx + 0.3, cfg.seg(32))
            - &cyl_x(wy, zbm - wr - 0.6, wr - 0.5, wx - 1.0, wx + 1.0, cfg.seg(32))],
    );
    let hub = union(&[
        bx(wx - hw - 0.8, wx - hw, wy - 0.6, wy + 0.6, zbm - wr - 1.4, zbm),
        bx(wx + hw, wx + hw + 0.8, wy - 0.6, wy + 0.6, zbm - wr - 1.4, zbm),
        cyl_x(wy, zbm - wr - 0.6, 0.8, wx - hw - 1.0, wx + hw + 1.0, cfg.seg(16)),
    ]);
    parts.extend([wheel, hub]);
    let rr = cfg.r_haft(0.45);
    let zbk = PH + 11.0;
    let ry = wy - wr + 0.4;
    parts.push(rod(v(wx, ry, zbm - wr - 0.6), v(wx, ry, zbk + 3.0), rr, cfg.seg(24)));
    // bucket hanging on the rope (open top, bail handle)
    let bt = cfg.pick(0.7, 1.1);
    let bucket = &cone(wx, ry, zbk, 1.6, 2.0, 2.6, cfg.seg(32))
        - &cone(wx, ry, zbk + 0.7, 1.6 - bt + 0.11, 2.0 - bt + 0.11 + 0.31, 2.6, cfg.seg(32));
    let bail = &rod(v(wx - 1.9, ry, zbk + 2.4), v(wx, ry, zbk + 3.4), rr, cfg.seg(24))
        + &rod(v(wx + 1.9, ry, zbk + 2.4), v(wx, ry, zbk + 3.4), rr, cfg.seg(24));
    parts.extend([bucket, bail]);
    // the other rope end runs to a cleat on the right post
    parts.push(rod(v(wx, wy + wr - 0.4, zbm - wr - 0.6), v(wx + 7.6, wy + 0.6, PH + 13.0), rr, cfg.seg(24)));
    parts.push(bx(wx + 7.4, wx + 8.0, wy - 0.4, wy + 1.4, PH + 12.0, PH + 14.0));
    // shade canopy: a 45-degree pyramid of cloth (1.2 mm thick) on four posts, scalloped valance,
    // hip seams and a knob at the apex
    let ca = 15.0;
    let z0c = PH + 28.0;
    let off = 1.2 * 2.0_f64.sqrt();
    let pyr = |a: f64, z: f64| -> Manifold {
        hull(&[bx(-a, a, -a, a, z, z + 0.001), bx(-0.01, 0.01, -0.01, 0.01, z + a - 0.01, z + a)]).translate(wx, wy, 0.0)
    };
    let canopy = &pyr(ca, z0c) - &pyr(ca, z0c - off);
    let vt = cfg.pick(1.0, 1.2);
    let val = &bx(wx - ca, wx + ca, wy - ca, wy + ca, z0c - 2.6, z0c + 0.05)
        - &bx(wx - ca + vt, wx + ca - vt, wy - ca + vt, wy + ca - vt, z0c - 4.0, z0c + 1.0);
    let mut sc: Vec<Manifold> = Vec::new();
    for u_ in arange(-ca + 2.5, ca - 1.0, 5.0) {
        sc.extend([
            cyl_y(wx + u_, z0c - 2.6, 1.6, wy - ca - 1.0, wy + ca + 1.0, cfg.seg(24)),
            cyl_x(wy + u_, z0c - 2.6, 1.6, wx - ca - 1.0, wx + ca + 1.0, cfg.seg(24)),
        ]);
    }
    let val = diff(&val, &sc);
    let seams = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(rod(
                    v(wx + sx * ca * 0.98, wy + sy * ca * 0.98, z0c + 0.6),
                    v(wx, wy, z0c + ca - 0.2),
                    cfg.r_haft(0.5),
                    cfg.seg(12),
                ));
            }
        }
        list
    };
    let knob = sphere(1.4, cfg.seg(16)).translate(wx, wy, z0c + ca - 0.3);
    parts.extend([canopy, val, knob]);
    parts.extend(seams);
    let cp = 12.6;
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (px, py) = (wx + sx * cp, wy + sy * cp);
            parts.push(cyl(px, py, PH - 0.1, 1.1, z0c - PH + (ca - cp) - 0.2, cfg.seg(20)));
            parts.push(cone(px, py, PH - 0.1, 1.8, 1.1, 1.2, cfg.seg(20)));
        }
    }
    // water troughs, jars, palms
    parts.push(trough(cfg, -9.0, 9.0, -22.0, -16.8, 4.4, &mut rng));
    parts.push(trough(cfg, 18.6, 23.0, -9.0, 9.0, 4.0, &mut rng));
    parts.extend([
        jar(cfg, -12.5, -20.0, PH - 0.1, 1.92, 5.44, false),
        jar(cfg, 13.0, -20.5, PH - 0.1, 2.16, 6.12, false),
        jar(cfg, 15.5, -18.0, PH - 0.1, 1.68, 4.76, false),
    ]);
    let palms = vec![
        palm(cfg, -18.5, 18.0, 44.0, 3.5, 315.0, &mut rng, 8, 6.8),
        palm(cfg, -16.5, -14.5, 34.0, 1.0, 200.0, &mut rng, 8, 6.0),
        palm(cfg, 18.5, 18.0, 40.0, 3.0, 225.0, &mut rng, 8, 7.5),
    ];
    parts.extend(palms);
    let keep = union(
        &[
            vec![
                cyl(wx, wy, 0.0, 12.6, 10.0, sg),
                bx(-10.0, 10.0, -23.0, -16.0, 0.0, 10.0),
                bx(18.0, 24.0, -10.0, 10.0, 0.0, 10.0),
            ],
            [[-18.5, 18.0], [-16.5, -14.5], [18.5, 18.0], [-12.5, -20.0], [13.0, -20.5], [15.5, -18.0]]
                .into_iter()
                .map(|[x, y]| cyl(x, y, 0.0, 4.0, 10.0, cfg.seg(48)))
                .collect::<Vec<_>>(),
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        list.push(cyl(wx + sx * cp, wy + sy * cp, 0.0, 2.6, 10.0, cfg.seg(48)));
                    }
                }
                list
            },
        ]
        .concat(),
    );
    let plate = ripple_plate(cfg, hp, &mut rng, &keep, 16.0);
    let base = &union(&[vec![plate], parts].concat()) ^ &bx(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, 0.0, 200.0);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

fn civic_chain(pts: &[V3], rs: &[f64], seg: usize) -> Manifold {
    crate::kits::village::chain(pts, rs, seg)
}

/// Date palm: a leaning, tapering trunk with leaf-scar rings, a crown of arching fronds (midrib
/// with leaflet plates angled down either side) and a cluster of dates under the crown.
fn palm(cfg: &Cfg, x: f64, y: f64, h: f64, lean: f64, lean_deg: f64, rng: &mut Rng, n_fronds: i64, l: f64) -> Manifold {
    let th = lean_deg.to_radians();
    let (dx, dy) = (th.cos(), th.sin());
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    let n = 12;
    for k in 0..n + 1 {
        let t = k as f64 / n as f64;
        let off = lean * t.powf(1.7);
        pts.push(v(x + off * dx, y + off * dy, PH - 0.3 + h * t));
        rs.push(1.9 - 0.7 * t);
    }
    let mut parts = vec![civic_chain(&pts, &rs, cfg.seg(20)), cone(x, y, PH - 0.3, 3.0, 1.9, 2.2, cfg.seg(24))];
    for k in 1..n {
        let p = pts[k as usize];
        parts.push(at(&sphere(1.0, cfg.seg(16)).scale(rs[k as usize] * 1.2, rs[k as usize] * 1.2, 0.6), p));
    }
    let top = pts[pts.len() - 1];
    parts.push(at(&sphere(2.0, cfg.seg(20)).scale(1.0, 1.0, 0.8), top));
    // dates: a bunch of small spheres hanging below the crown
    for _ in 0..9 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = rng.uniform(0.7, 1.2);
        parts.push(sphere(cfg.pick(0.7, 0.8), cfg.seg(12)).translate(
            top[0] + rr * a.cos(),
            top[1] + rr * a.sin(),
            top[2] - rng.uniform(1.8, 3.0),
        ));
    }
    let lt = cfg.pick(1.0, 1.5);
    let rib_r = cfg.r_haft(0.55);
    for j in 0..n_fronds {
        let a = 2.0 * PI * j as f64 / n_fronds as f64 + rng.uniform(-0.2, 0.2);
        let (ca, sa) = (a.cos(), a.sin());
        let lj = l * rng.uniform(0.85, 1.05);
        let mut fp: Vec<V3> = Vec::new();
        for d in linspace(0.0, lj, 7) {
            let f = d / lj;
            fp.push(top + v(d * ca, d * sa, 2.6 * (PI * f * 0.75).sin() - 4.2 * f * f));
        }
        parts.push(civic_chain(&fp, &vec![rib_r; fp.len()], cfg.seg(12)));
        // FDM: each frond is one continuous blade (1.5 mm plate, 3.6 mm tapering to 1.6 mm wide)
        // following the rib, instead of separate leaflets that leave sub-millimeter slivers
        if cfg.fdm {
            let mut segs: Vec<Manifold> = Vec::new();
            for k in 0..fp.len() {
                let f = k as f64 / (fp.len() as f64 - 1.0);
                segs.push(at(&sphere(1.0, cfg.seg(12)).scale(0.9, 1.8 - 1.0 * f, 0.75).rotate(0.0, 0.0, a.to_degrees()), fp[k]));
            }
            for (p0, p1) in segs.windows(2).map(|w| (&w[0], &w[1])) {
                parts.push(hull(&[p0.clone(), p1.clone()]));
            }
            continue;
        }
        for k in 1..fp.len() {
            let p = fp[k];
            let f = k as f64 / (fp.len() as f64 - 1.0);
            let ll = 3.4 * (1.0 - 0.55 * f);
            let w = cfg.pick(1.3, 1.8) * (1.0 - 0.3 * f);
            for side in [-1.0, 1.0] {
                let leaf = hull(&[
                    bx(0.0, 0.1, -w / 2.0, w / 2.0, -lt / 2.0, lt / 2.0),
                    bx(ll - 0.1, ll, -(w * 0.2).max(cfg.pick(0.4, 0.6)), (w * 0.2).max(cfg.pick(0.4, 0.6)), -lt / 2.0, lt / 2.0),
                ]);
                let ang = a.to_degrees() + side * 70.0;
                parts.push(at(&leaf.rotate(0.0, 35.0, 0.0).rotate(0.0, 0.0, ang), p));
            }
        }
    }
    union(&parts)
}
