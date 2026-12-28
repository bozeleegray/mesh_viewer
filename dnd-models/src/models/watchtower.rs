//! `watchtower` (2x2): square stone tower with arrow slits and a ladder; the crenelated platform lifts off.
use crate::geom::v;
use crate::kits::capital::{chest, stool, table};
use crate::kits::village::{FLOOR, Opening, T, arange, bx, cone, cyl, diff, hull, rod, sphere, union};
use crate::kits::village_base::door;
use crate::kits::village_walls::{floorboards, lip_frame, stone_texture, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Guard's table and stool by the door and a weapon chest on the tower floor.
fn tower_floor(cfg: &Cfg, d: f64) -> Vec<Manifold> {
    // local: avoids an import cycle
    let iy = d / 2.0 - T;
    let z = FLOOR;
    let mut out = vec![table(cfg, -11.0, -8.0, z, 7.0, 4.6, 6.5)];
    // FDM: table only (the tower was already near the thin limit)
    if !cfg.fdm {
        out.extend([stool(cfg, -11.0, -3.6, z, 4.5), chest(cfg, 9.0, 16.0, iy - 9.0, iy - 5.6, z, 3.6)]);
    }
    out
}

/// Platform-local (deck top at z = 2.4): a brazier with coals, a spear rack against the back
/// parapet, a barrel of arrows and a bench, clear of the trap.
fn platform_kit(cfg: &Cfg, p: f64) -> Vec<Manifold> {
    let z = 2.4;
    let yi = p - T;
    let mut parts = Vec::new();
    let lr = cfg.r_haft(0.55);
    let (bx_, by) = (9.0, -9.0);
    // brazier legs, bowl, coals
    for a in [0.0_f64, 120.0, 240.0] {
        let (c, s_) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(rod(v(bx_ + 3.0 * c, by + 3.0 * s_, z - 0.1), v(bx_ + 1.8 * c, by + 1.8 * s_, z + 5.0), lr, cfg.seg(24)));
    }
    let mut bowl = cone(bx_, by, z + 4.8, 1.6, 2.6, 2.0, 24);
    // FDM: solid bowl under the coals
    if !cfg.fdm {
        bowl = &bowl - &cone(bx_, by, z + 5.8, 1.6, 2.0, 2.0, 24);
    }
    parts.push(bowl);
    let cs = cfg.pick(0.8, 1.0);
    parts.extend(
        [[-0.8, 0.0], [0.8, 0.2], [0.0, 0.9], [0.0, -0.8]]
            .into_iter()
            .map(|[dx, dy]| sphere(cs, 12).scale(1.1, 1.0, 0.75).translate(bx_ + dx, by + dy, z + cfg.pick(6.0, 6.6)))
            .collect::<Vec<_>>(),
    );
    // spear rack against the back parapet: two rails, four spears leaning in it
    let rt = cfg.pick(0.9, 1.2);
    parts.extend([2.0, 8.0].into_iter().map(|zz| bx(2.0, 14.0, yi - 1.6, yi + 0.01, z + zz, z + zz + rt)).collect::<Vec<_>>());
    parts.extend(
        [2.6, 13.4].into_iter().map(|x| bx(x - 0.6, x + 0.6, yi - 1.6, yi + 0.01, z - 0.1, z + 8.0 + rt)).collect::<Vec<_>>(),
    );
    let sr = cfg.r_haft(0.45);
    for x in [4.6, 7.0, 9.4, 11.8] {
        parts.push(rod(v(x, yi - 2.6, z - 0.1), v(x, yi - 0.6, z + 13.0), sr, cfg.seg(24)));
        // spear heads (resin only: the points are below the FDM line)
        if !cfg.fdm {
            parts.push(hull(&[
                bx(x - 0.15, x + 0.15, yi - 0.95, yi - 0.25, z + 12.9, z + 13.0),
                bx(x - 0.05, x + 0.05, yi - 0.45, yi - 0.35, z + 15.2, z + 15.21),
            ]));
        }
    }
    // barrel of arrows
    let (ax, ay) = (-10.0, -11.0);
    let keg = cyl(ax, ay, z - 0.1, 1.8, 4.6, 24);
    // FDM: solid, arrows in its top
    parts.push(if cfg.fdm { keg.clone() } else { &keg - &cyl(ax, ay, z + 3.6, 1.3, 2.0, 24) });
    parts.extend(
        [[0.6, 0.0], [-0.5, 0.5], [0.0, -0.7]]
            .into_iter()
            .map(|[dx, dy]| {
                rod(v(ax + dx * 0.4, ay + dy * 0.4, z + 3.4), v(ax + dx, ay + dy, z + 8.0), cfg.r_haft(0.4), cfg.seg(24))
            })
            .collect::<Vec<_>>(),
    );
    // bench along the west parapet
    let st = cfg.pick(0.9, 1.2);
    parts.extend([bx(-yi, -yi + 2.4, -6.0, 3.0, z + 3.4 - st, z + 3.4)]);
    parts.extend(
        [-5.4, 1.4]
            .into_iter()
            .map(|y| bx(-yi, -yi + 2.1, y, y + cfg.pick(1.0, 1.2), z - 0.1, z + 3.4 - st + 0.01))
            .collect::<Vec<_>>(),
    );
    parts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(6);
    let d = 40.0;
    let w = 40.0;
    let hw = 58.0;
    let ch = 1.4;
    let sl = |u: f64, z0: f64| Opening { kind: "slit", u, z0, w: 2.0, h: 9.0, ..Opening::default() };
    let faces = [
        ("front", vec![door(0.0, 15.0, 31.0, "", "door"), sl(0.0, 42.0)]),
        ("right", vec![sl(0.0, 20.0), sl(-6.0, 44.0)]),
        ("left", vec![sl(0.0, 24.0), sl(6.0, 44.0)]),
        ("back", vec![sl(-8.0, 30.0), sl(8.0, 46.0)]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "stone", &mut rng, 0.0, ch, T, FLOOR);
    let body = &body - &floorboards(w, d, FLOOR, T, 3.0);
    // ladder on the inner back wall
    let yi = d / 2.0 - T;
    // up to the lip of the platform
    let rails = [-4.0, 4.0].into_iter().map(|x| bx(x - 0.6, x + 0.6, yi - 1.4, yi + 0.1, FLOOR, hw - 3.1)).collect::<Vec<_>>();
    let rungs = arange(FLOOR + 4.0, hw - 3.8, 4.5)
        .into_iter()
        .map(|z| rod(v(-4.0, yi - 0.8, z), v(4.0, yi - 0.8, z), cfg.r_haft(0.5), cfg.seg(24)))
        .collect::<Vec<_>>();
    let body = &body + &union(&[rails, rungs].concat());
    let body = union(&[vec![body.clone()], tower_floor(cfg, d)].concat());
    // the corbels of the platform reach 2 mm down, 0.2 mm off the wall: stones stand no more than 0.1 mm proud there (#1649)
    let body = &body
        ^ &(&bx(-w, w, -d, d, -1.0, hw - 2.05)
            + &bx(-w / 2.0 - 0.1, w / 2.0 + 0.1, -d / 2.0 - 0.1, d / 2.0 + 0.1, hw - 2.1, hw + 1.0));
    // platform
    let p = 22.0;
    let plate = bx(-p, p, -p, p, 0.0, 2.4);
    // corbel band: wall at its foot = cb - 0.2
    let cb = cfg.pick(1.0, 1.4);
    let corb = &hull(&[bx(-w / 2.0 - cb, w / 2.0 + cb, -d / 2.0 - cb, d / 2.0 + cb, -2.0, -1.99), bx(-p, p, -p, p, 0.0, 0.01)])
        - &bx(-w / 2.0 - 0.2, w / 2.0 + 0.2, -d / 2.0 - 0.2, d / 2.0 + 0.2, -3.0, 1.0);
    let corb = diff(
        &corb,
        &[
            arange(-p + 2.0, p, 4.0)
                .into_iter()
                .map(|x| bx(x - 0.25, x + 0.25, -p - 1.0, p + 1.0, -2.1, -0.4))
                .collect::<Vec<_>>(),
            arange(-p + 2.0, p, 4.0)
                .into_iter()
                .map(|y| bx(-p - 1.0, p + 1.0, y - 0.25, y + 0.25, -2.1, -0.4))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let par = &bx(-p, p, -p, p, 2.4, 14.4) - &bx(-p + T, p - T, -p + T, p - T, 2.0, 15.0);
    let mut crenels = Vec::new();
    for x in arange(-p + 8.0, p - 4.0, 8.0) {
        crenels.extend([bx(x - 2.0, x + 2.0, -p - 1.0, p + 1.0, 9.4, 15.0), bx(-p - 1.0, p + 1.0, x - 2.0, x + 2.0, 9.4, 15.0)]);
    }
    let par = diff(&par, &crenels);
    // stone courses break at the crenel sills (z = 9.4), so no sliver of a course is left under a crenel
    let par = &par
        + &union(
            &[0.0, 90.0, 180.0, -90.0]
                .into_iter()
                .map(|a| {
                    (&stone_texture(2.0 * p, 2.4, 9.4, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.1, 0.3], false, 0.0)
                        + &stone_texture(2.0 * p, 9.4, 14.4, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.1, 0.3], false, 0.0))
                        .rotate(0.0, 0.0, a)
                        .translate(
                            p * (-a).to_radians().sin() * 0.0 + (if a == 90.0 { p } else { if a == -90.0 { -p } else { 0.0 } }),
                            if a == 0.0 { -p } else { if a == 180.0 { p } else { 0.0 } },
                            0.0,
                        )
                })
                .collect::<Vec<_>>(),
        );
    let par = diff(&par, &crenels);
    let planks = union(
        &arange(-p + T + 3.0, p - T, 3.0)
            .into_iter()
            .map(|y| bx(-p + T, p - T, y - 0.15, y + 0.15, 2.1, 2.6))
            .collect::<Vec<_>>(),
    );
    let trap = &bx(-12.0, -5.0, 5.0, 12.0, 2.4, 2.75) + &bx(-11.2, -10.2, 6.0, 11.0, 2.75, 3.0);
    let lip = lip_frame(w, d, 0.0, 3.0, T, 1.6, ch);
    let platform = union(&[vec![diff(&union(&[plate, corb, par, trap, lip]), &[planks])], platform_kit(cfg, p)].concat())
        .translate(0.0, 0.0, hw);
    Ok(Built { pieces: vec![("tower", body), ("platform", platform)], info: Vec::new() })
}
