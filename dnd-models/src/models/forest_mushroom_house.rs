//! Mushroom House (1x1). Pieces: base, cap.
use crate::geom::{linspace, v};
use crate::kits::forest::{small_plate, small_toadstool, SMALL_HP};
use crate::kits::village::{bx, cone, cyl, cyl_y, cylinder, diff, hull, revolve, rod, section, sphere, union, CLEAR};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(331);
    // stalk mouth = cap seat
    let z_top = 40.0;
    // hollow radius
    let r_in = 7.0;
    let r_out = |z: f64| -> f64 { 9.6 + 1.6 * (-(z - PH) / 3.0).exp() };
    let zs = linspace(PH - 0.3, z_top, 20).collect::<Vec<_>>();
    let outer = revolve(
        &section(
            &[vec![[0.0, zs[0]]], zs.iter().copied().map(|z| [r_out(z), z]).collect::<Vec<_>>(), vec![[0.0, z_top]]].concat(),
        ),
        cfg.seg(72),
    );
    let hollow = cyl(0.0, 0.0, PH, r_in, z_top, cfg.seg(64));
    let stalk = &outer - &hollow;
    // round-topped front door (width 11, 31 tall) with a raised frame, two round windows
    let (dw, dh) = (11.0, 31.0);
    let arch = |w: f64, h: f64, z0: f64, y0: f64, y1: f64| -> Manifold {
        let r = w / 2.0;
        union(&[bx(-r, r, y0, y1, z0, z0 + h - r), cyl_y(0.0, z0 + h - r, r, y0, y1, cfg.seg(40))])
    };
    let grown = &revolve(
        &section(
            &[vec![[0.0, PH]], zs[1..].iter().copied().map(|z| [r_out(z) + 1.0, z]).collect::<Vec<_>>(), vec![[0.0, z_top]]]
                .concat(),
        ),
        cfg.seg(72),
    ) - &cyl(0.0, 0.0, PH - 1.0, r_in + 0.01, 60.0, cfg.seg(64));
    let frame = &arch(dw + 4.0, dh + 2.0, PH, -20.0, 0.0) ^ &grown;
    // door and window cuts splay radially, so the jambs meet the curved stalk square-on (no thin wedges)
    let rs = r_out(PH + 15.0);
    let door_cut =
        hull(&[arch(dw * 5.0 / rs, dh + 0.5, PH - 0.5, -5.01, -5.0), arch(dw * 16.0 / rs, dh + 0.5, PH - 0.5, -16.0, -15.99)]);
    let ray_cone = |r: f64, zw: f64, a: f64| -> Manifold {
        cylinder(16.0, 0.05, r * 16.0 / rs, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, zw).rotate(0.0, 0.0, a)
    };
    let (mut wins, mut win_cuts) = (Vec::new(), Vec::new());
    // left and right sides, a little forward of center
    for a in [75.0, -75.0] {
        let zw = PH + 21.0;
        let ring = &ray_cone(3.9, zw, a) ^ &grown;
        let cut = ray_cone(2.7, zw, a);
        let bar = &bx(-0.45, 0.45, -20.0, 0.0, zw - 3.6, zw + 3.6).rotate(0.0, 0.0, a)
            ^ &(&cyl(0.0, 0.0, PH, r_out(zw) - 0.3, 40.0, cfg.seg(64)) - &cyl(0.0, 0.0, PH, r_in + 0.3, 40.0, cfg.seg(64)));
        wins.push(ring);
        win_cuts.push(cut);
        // cross mullion left after the cut
        wins.push(bar);
    }
    let stalk = diff(
        &union(&[vec![stalk, frame], wins[0..].iter().step_by(2).cloned().map(|w| w).collect::<Vec<_>>()].concat()),
        &[vec![door_cut], win_cuts].concat(),
    );
    let stalk = union(&[vec![stalk], wins[1..].iter().step_by(2).cloned().collect::<Vec<_>>()].concat());
    // furnishings: stool and bedroll on the floor
    // 45-degree seat underside
    let stool = union(&[
        cone(2.6, 2.4, PH + 3.0, 0.8, 2.0, 1.2, cfg.seg(24)),
        cyl(2.6, 2.4, PH + 4.2, 2.0, 0.7, cfg.seg(24)),
        cyl(2.6, 2.4, PH - 0.1, cfg.r_haft(0.8), 3.3, cfg.seg(12)),
    ]);
    let bed = sphere(1.0, cfg.seg(24)).scale(4.2, 2.2, 1.3).rotate(0.0, 0.0, 20.0).translate(-1.8, 3.8, PH + 0.6);
    // a round rug, a sleeping loft over the back half on a 45-degree conical bracket with a ladder and a
    // chest, two bracket-fungus shelves with jars and a book, a glow-mushroom lamp by the wall
    let rt = cfg.pick(0.5, 0.8);
    let mut rug = cyl(0.6, 1.2, PH - 0.1, 4.2, rt + 0.1, cfg.seg(40));
    if !cfg.fdm {
        rug = diff(&rug, &[&cyl(0.6, 1.2, PH + rt - 0.25, 3.6, 1.0, cfg.seg(40)) - &cyl(0.6, 1.2, PH, 3.2, 2.0, cfg.seg(40))]);
    }
    let zl = PH + 27.0;
    let half = bx(-r_in - 1.0, r_in + 1.0, 0.5, r_in + 1.0, zl - 9.0, zl + 0.01);
    let loft = &union(&[
        cyl(0.0, 0.0, zl - 1.4, r_in + 0.3, 1.4, cfg.seg(64)),
        cone(0.0, 0.0, zl - 7.4, 0.6, r_in + 0.3, 6.01, cfg.seg(64)),
    ]) ^ &half;
    // chest
    let loft_items = vec![bx(-4.0, 0.0, 2.6, 5.4, zl - 0.01, zl + 2.4), hull_lid(-4.0, 0.0, 2.6, 5.4, zl + 2.39)];
    let lad = ladder(cfg, [3.6, -4.0, PH - 0.1], [3.6, 0.7, zl], 3.0, 7, 0.55, 0.45, 2.0);
    let shelves = [[180.0, PH + 11.0], [130.0, PH + 17.0]]
        .into_iter()
        .map(|[a, zz]| fungus_shelf(cfg, a, zz, r_in, 3.2))
        .collect::<Vec<_>>();
    let sh_items = vec![
        jar_small(cfg, wall_pt(180.0, r_in - 1.4, -0.9)[0], wall_pt(180.0, r_in - 1.4, -0.9)[1], PH + 11.0),
        jar_small(cfg, wall_pt(180.0, r_in - 1.4, 0.9)[0], wall_pt(180.0, r_in - 1.4, 0.9)[1], PH + 11.0),
        bx(-0.8, 0.8, -0.6, 0.6, 0.0, 1.0).rotate(0.0, 0.0, 40.0).translate(
            wall_pt(130.0, r_in - 1.3, 0.0)[0],
            wall_pt(130.0, r_in - 1.3, 0.0)[1],
            PH + 16.99,
        ),
    ];
    let lamp = small_toadstool(cfg, wall_pt(250.0, r_in - 1.6, 0.0)[0], wall_pt(250.0, r_in - 1.6, 0.0)[1], PH - 0.2, 3.4, 1.4);
    // stepping stones and a little cluster of toadstools
    let stones = [[-0.5, -11.0, 1.6], [2.6, -11.6, 1.2]]
        .into_iter()
        .map(|[x, y, r]| cone(x, y, PH - 0.4, r, r - 0.4, 0.9, cfg.seg(16)))
        .collect::<Vec<_>>();
    let shrooms = vec![
        small_toadstool(cfg, -9.8, -9.4, PH - 0.2, 3.0, 1.8),
        small_toadstool(cfg, -11.0, -7.4, PH - 0.2, 1.8, 1.2),
        small_toadstool(cfg, 10.1, -9.0, PH - 0.2, 2.4, 1.5),
        small_toadstool(cfg, 9.6, 10.0, PH - 0.2, 3.4, 2.0),
        small_toadstool(cfg, -10.0, 9.8, PH - 0.2, 2.2, 1.4),
    ];
    let plate = small_plate(cfg, &mut rng, &[[0.0, 0.0, 11.5], [0.0, -11.3, 2.6]]);
    let base =
        &union(&[vec![plate, stalk, stool, bed, rug, loft, lad, lamp], loft_items, shelves, sh_items, stones, shrooms].concat())
            ^ &bx(-SMALL_HP, SMALL_HP, -SMALL_HP, SMALL_HP, -1.0, 200.0);
    // cap: plug, seat disc, 45-degree gill skirt, domed top with raised spots
    let rc = 12.45;
    let r_seat = 9.6;
    let z_rim = z_top + (rc - r_seat);
    let plug = cyl(0.0, 0.0, z_top - 2.0, r_in - CLEAR, 2.05, cfg.seg(64));
    let t_dome = linspace(0.0, PI / 2.0, 14).collect::<Vec<_>>();
    let dome = t_dome.iter().copied().map(|t| [rc * t.cos(), z_rim + 0.8 + 11.5 * t.sin()]).collect::<Vec<_>>();
    let prof = [
        vec![[0.0, z_top], [r_seat, z_top], [rc, z_rim], [rc, z_rim + 0.8]],
        dome[1..dome.len() - 1].to_vec(),
        vec![[0.0, z_rim + 12.3]],
    ]
    .concat();
    let cap = revolve(&section(&prof), cfg.seg(96));
    // gills: radial ribs standing 0.6 mm proud of the 45-degree skirt
    let gr = cfg.r_haft(0.45);
    let out = (0.6 - gr) / 2.0_f64.sqrt();
    let mut gills: Vec<Manifold> = Vec::new();
    for k in 0..36 {
        let a = 2.0 * PI * k as f64 / 36.0;
        let (ra, za, rb, zb) = (r_seat + 0.5 + out, z_top + 0.5 - out, rc - 0.4 + out, z_rim - 0.4 - out);
        gills.push(rod(v(ra * a.cos(), ra * a.sin(), za), v(rb * a.cos(), rb * a.sin(), zb), gr, cfg.seg(12)));
    }
    let mut spots: Vec<Manifold> = Vec::new();
    for k in 0..11 {
        let t = if k != 0 { rng.uniform(0.25, 1.25) } else { 1.5 };
        let a = rng.uniform(0.0, 2.0 * PI);
        let r_s = if k != 0 { rng.uniform(1.1, 2.0) } else { 1.8 };
        let rr = rc * t.cos();
        let z = z_rim + 0.8 + 11.5 * t.sin();
        spots.push(
            ({
                let q = if k != 0 { [0.0, (PI / 2.0 - t).to_degrees(), a.to_degrees()] } else { [0.0, 0.0, 0.0] };
                sphere(r_s, cfg.seg(20)).scale(1.0, 1.0, 0.45).rotate(q[0], q[1], q[2])
            })
            .translate(rr * a.cos() * 0.985, rr * a.sin() * 0.985, z - 0.1),
        );
    }
    let cap = &union(&[vec![cap, plug], spots, gills].concat()) ^ &bx(-SMALL_HP, SMALL_HP, -SMALL_HP, SMALL_HP, 0.0, 200.0);
    Ok(Built { pieces: vec![("base", base), ("cap", cap)], info: Vec::new() })
}

/// Rounded chest lid: a hull of the chest top and a narrower ridge.
fn hull_lid(x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    hull(&[bx(x0, x1, y0, y1, z, z + 0.01), bx(x0, x1, y0 + 0.6, y1 - 0.6, z + 0.9, z + 0.91)])
}

/// Bracket-fungus shelf growing from the inner stalk wall at polar angle a: a half-disc top at z
/// with a 45-degree conical underside, trimmed to the hollow.
fn fungus_shelf(cfg: &Cfg, a: f64, z: f64, r_in: f64, r: f64) -> Manifold {
    let (cx, cy) = (r_in * a.to_radians().cos(), r_in * a.to_radians().sin());
    let body =
        union(&[cyl(cx, cy, z - 1.0, r, 1.0, cfg.seg(32)), cone(cx, cy, z - 1.0 - r + 0.4, 0.4, r, r - 0.4 + 0.01, cfg.seg(32))]);
    &body ^ &cyl(0.0, 0.0, z - 10.0, r_in + 0.6, 20.0, cfg.seg(64))
}

/// Point at polar angle a (degrees from +x) and radius r, moved t mm along the tangent.
fn wall_pt(a: f64, r: f64, t: f64) -> [f64; 2] {
    let ar = a.to_radians();
    [r * ar.cos() - t * ar.sin(), r * ar.sin() + t * ar.cos()]
}

/// Small lidded jar standing on z.
fn jar_small(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.7, 0.8);
    union(&[
        cyl(x, y, z - 0.05, r, 1.4, cfg.seg(16)),
        cyl(x, y, z + 1.3, r * 0.6, 0.5, cfg.seg(12)),
        sphere(r * 0.5, cfg.seg(12)).translate(x, y, z + 1.9),
    ])
}
