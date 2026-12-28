//! Pottery and kiln, 2x2. The shed (west half) has half-timber west and back walls on a fieldstone
//! plinth, an open front and an open east side toward the kiln under a front beam and wall plate on a
//! corner post with knee braces, and a removable 50-degree thatched gable roof with its ridge running
//! front to back. The bottle kiln stands in the east half. Two pieces: pottery (base, shed and kiln)
//! and roof.
use crate::geom::{V3, interp, linspace, v};
use crate::kits::rustic_village::{earth, ell};
use crate::kits::village::{Opening, T, arange, bx, cone, cyl, cyl_y, diff, hull, on_face, revolve, rod, section, union};
use crate::kits::village_walls::{gable_roof, opening_cut, opening_dress, stone_texture, timber_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// packed-earth base slab
const BASE: f64 = 3.0;
/// Control points (r, z) of a pot: foot, belly, shoulder, neck, rim (z as a fraction of the height).
fn profile(kind: &str) -> &'static [[f64; 2]] {
    match kind {
        "jar" => &[[0.55, 0.0], [1.0, 0.45], [0.8, 0.8], [0.55, 0.9], [0.62, 1.0]],
        "jug" => &[[0.6, 0.0], [1.0, 0.35], [0.75, 0.7], [0.5, 0.88], [0.58, 1.0]],
        "bowl" => &[[0.5, 0.0], [0.85, 0.45], [1.0, 0.85], [1.0, 1.0]],
        "crock" => &[[0.85, 0.0], [1.0, 0.3], [1.0, 0.8], [0.92, 1.0]],
        _ => &[[0.5, 0.0], [0.95, 0.3], [0.6, 0.65], [0.45, 0.85], [0.7, 1.0]], // vase
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 162;
    let mut rng = Rng::new(seed as u64);
    // base slab
    let (x0, x1, y0, y1) = (-24.4, 24.4, -22.0, 22.0);
    let z0 = BASE;
    // wall top / beam top; the beams' undersides clear a Medium mini by 31 mm
    let hw = z0 + 35.0;
    // plinth top
    let zp = z0 + 6.0;
    // beam depth (>= the roof's 3 mm lip)
    let bd = 3.4;
    // shed walls
    let (sx0, sx1) = (-22.6, -0.6);
    let (sw, sd) = (sx1 - sx0, 40.0);
    let cx = (sx0 + sx1) / 2.0;
    let (y0_, y1_) = (-sd / 2.0, sd / 2.0);
    // base slab with packed earth
    let base = bx(x0, x1, y0, y1, 0.0, z0);
    let (cuts, adds) = earth(
        cfg,
        x0 + 0.8,
        x1 - 0.8,
        y0 + 0.8,
        y1 - 0.8,
        z0,
        &mut rng,
        &[[sx0 - 1.0, sx0 + T + 1.0, y0_, y1_], [sx0, sx1, y1_ - T - 6.0, y1_ + 1.0], [2.0, 23.5, -8.5, 14.5]],
    );
    let mut parts = [vec![diff(&base, &cuts)], adds].concat();
    // shed walls: back (behind the pot rack) and west (window over the wedging bench)
    parts.push(on_face(&wall(cfg, sw, hw, zp, &[], &mut rng), "back", sw, sd).translate(cx, 0.0, 0.0));
    parts.push(
        on_face(
            &wall(
                cfg,
                sd,
                hw,
                zp,
                &[Opening { kind: "window", u: -5.5, z0: z0 + 15.0, w: 8.0, h: 9.0, ..Default::default() }],
                &mut rng,
            ),
            "left",
            sw,
            sd,
        )
        .translate(cx, 0.0, 0.0),
    );
    // open frame: corner post, front beam, east wall plate, sills, knee braces
    let post = bx(sx1 - T, sx1 + 0.6, y0_ - 0.6, y0_ + T, 0.0, hw);
    let beam = bx(sx0, sx1 + 0.6, y0_ - 0.6, y0_ + T, hw - bd, hw);
    let plate = bx(sx1 - T, sx1 + 0.6, y0_ - 0.6, y1_, hw - bd, hw);
    let sill = &bx(sx1 - T, sx1 + 0.6, y0_ - 0.6, y1_, 0.0, z0 + 0.8) + &bx(sx0, sx1 + 0.6, y0_ - 0.6, y0_ + T, 0.0, z0 + 0.8);
    let (bl, bh) = (7.0, 0.8);
    let zb = hw - bd;
    let braces = vec![
        hull(&[
            bx(sx1 - T - bh, sx1 - T, y0_ - 0.3, y0_ + T - 0.3, zb - bl - bh, zb - bl + bh),
            bx(sx1 - T - bl - bh, sx1 - T - bl + bh, y0_ - 0.3, y0_ + T - 0.3, zb - bh, zb),
        ]),
        hull(&[
            bx(sx0 + T, sx0 + T + bh, y0_ - 0.3, y0_ + T - 0.3, zb - bl - bh, zb - bl + bh),
            bx(sx0 + T + bl - bh, sx0 + T + bl + bh, y0_ - 0.3, y0_ + T - 0.3, zb - bh, zb),
        ]),
        hull(&[
            bx(sx1 - T + 0.3, sx1 + 0.3, y0_ + T, y0_ + T + bh, zb - bl - bh, zb - bl + bh),
            bx(sx1 - T + 0.3, sx1 + 0.3, y0_ + T + bl - bh, y0_ + T + bl + bh, zb - bh, zb),
        ]),
        hull(&[
            bx(sx1 - T + 0.3, sx1 + 0.3, y1_ - T - bh, y1_ - T, zb - bl - bh, zb - bl + bh),
            bx(sx1 - T + 0.3, sx1 + 0.3, y1_ - T - bl - bh, y1_ - T - bl + bh, zb - bh, zb),
        ]),
    ];
    let mut frame = union(&[vec![post, beam, plate, sill], braces].concat());
    // adze marks along the outer faces of the beams
    if !cfg.fdm {
        frame = diff(
            &frame,
            &[
                [hw - 2.4, hw - 1.1]
                    .into_iter()
                    .map(|z| bx(sx0 + 1.0, sx1 - 1.0, y0_ - 0.7, y0_ - 0.45, z, z + 0.25))
                    .collect::<Vec<_>>(),
                [hw - 2.4, hw - 1.1]
                    .into_iter()
                    .map(|z| bx(sx1 + 0.45, sx1 + 0.7, y0_ + 1.0, y1_ - 3.0, z, z + 0.25))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    parts.push(frame);
    // shed fittings: pot rack on the back wall, kick wheel, wedging bench on the west wall
    parts.push(pot_rack(cfg, sx0 + T + 0.4, sx1 - T - 0.6, y1_ - T, z0, &mut rng));
    parts.push(kick_wheel(cfg, -9.0, -9.0, z0));
    parts.push(wedging_bench(cfg, sx0 + T, -2.0, 11.0, z0));
    // a few pots set down on the floor to dry by the wheel
    parts.push(pot(cfg, "bowl", -3.4, -15.5, z0 - 0.05, 1.9, 1.9, None));
    parts.push(pot(cfg, "jar", -3.6, -11.6, z0 - 0.05, 1.5, 5.0, None));
    // bottle kiln, its log pile and finished storage jars
    let (kx, ky) = (12.4, 3.0);
    parts.push(kiln(cfg, kx, ky, z0, &mut rng));
    parts.push(log_pile(cfg, 16.0, -20.8, -11.6, z0, &mut rng));
    for [jx, jy, jr, jh] in [[4.2, 18.6, 2.3, 6.8], [9.6, 19.0, 2.1, 6.0], [20.6, 17.4, 2.2, 6.4]] {
        parts.push(pot(cfg, "jar", jx, jy, z0 - 0.05, jr, jh, None));
    }
    let pottery_piece = union(&parts);
    // roof: 50-degree thatch, timber gables front and back, ridge running front to back
    let (roof, _) = gable_roof(
        cfg,
        sd,
        sw,
        hw,
        &mut Rng::new((seed + 1) as u64),
        50.0,
        "thatch",
        2.6,
        2.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    let roof = roof.rotate(0.0, 0.0, 90.0).translate(cx, 0.0, 0.0);
    Ok(Built { pieces: vec![("pottery", pottery_piece), ("roof", roof)], info: Vec::new() })
}

/// The solid of revolution of a profile.
fn turned(cfg: &Cfg, prof: &[[f64; 2]], seg: i64) -> Manifold {
    revolve(&section(prof), cfg.seg(seg as usize))
}

/// Thrown pot standing at (x, y, z): a smooth body of revolution through the kind's control points
/// (radius scaled by r, height by h) with a dished mouth, a throwing-ring groove (resin) and, for
/// handle = angle in degrees, a strap handle from the shoulder to the belly on that side.
fn pot(cfg: &Cfg, kind: &'static str, x: f64, y: f64, z: f64, r: f64, h: f64, handle: Option<f64>) -> Manifold {
    let pts = profile(kind);
    let zs = linspace(0.0, 1.0, 14).collect::<Vec<_>>();
    let (hs, ws): (Vec<f64>, Vec<f64>) = pts.iter().map(|p| (p[1], p[0])).unzip();
    let raw = zs.iter().map(|&z| interp(z, &hs, &ws)).collect::<Vec<_>>();
    // soften the corners
    let mut rs = (0..raw.len())
        .map(|i| 0.25 * raw[i.saturating_sub(1)] + 0.5 * raw[i] + 0.25 * raw[(i + 1).min(raw.len() - 1)])
        .collect::<Vec<_>>();
    (rs[0], rs[13]) = (pts[0][0], pts[pts.len() - 1][0]);
    let mut prof = vec![[0.0, 0.0]];
    prof.extend(rs.iter().zip(&zs).map(|(rr, zz)| [(rr * r).max(0.5), zz * h]));
    prof.push([0.0, h]);
    let body = turned(cfg, &prof, 48);
    let wall = cfg.fdm_min(0.7, 1.1);
    let rim = pts[pts.len() - 1][0] * r;
    let mut cuts = Vec::new();
    // dished mouth, tapering down so the floor and lower walls stay thick
    if rim - wall > 0.45 {
        let depth = (h * 0.4).min(0.6 + (rim - wall) * 1.0);
        let rm = rim - wall;
        cuts.push(
            &cone(0.0, 0.0, h - depth, (rm * 0.55).max(0.3), rm, depth + 0.01, cfg.seg(32))
                + &cyl(0.0, 0.0, h, rm, 1.0, cfg.seg(32)),
        );
    }
    // one throwing ring round the belly
    if !cfg.fdm && r > 1.4 {
        let zr = h * 0.5;
        let rr = interp(0.5, &zs, &rs) * r;
        cuts.push(&cyl(0.0, 0.0, zr - 0.12, rr + 1.0, 0.24, cfg.seg(48)) - &cyl(0.0, 0.0, zr - 1.0, rr - 0.2, 2.0, cfg.seg(48)));
    }
    let mut parts = vec![diff(&body, &cuts)];
    if let Some(handle) = handle {
        let hw = cfg.fdm_min(0.9, 1.1);
        let rb = interp(0.4, &zs, &rs) * r;
        let ro = (h * 0.24).max(hw + 0.5);
        let ring = &cyl(0.0, 0.0, -hw / 2.0, ro, hw, cfg.seg(24)) - &cyl(0.0, 0.0, -1.0, ro - hw, hw + 2.0, cfg.seg(24));
        let ring = ring.rotate(90.0, 0.0, 0.0).translate(rb + 0.1, 0.0, h * 0.58);
        let ring = &ring - &cyl(0.0, 0.0, -1.0, rb - 0.2, h + 2.0, cfg.seg(48));
        parts.push(ring.rotate(0.0, 0.0, handle));
    }
    union(&parts).translate(x, y, z)
}

/// Radius of the bottle kiln at height zr above the plinth foot.
fn kiln_r(zr: f64) -> f64 {
    if zr <= 12.0 {
        return 10.0 - 0.4 * zr / 12.0;
    }
    if zr <= 36.0 {
        let t = (zr - 12.0) / 24.0;
        return 3.6 + 6.0 * (0.5 + 0.5 * (PI * t).cos());
    }
    3.6 - 0.3 * ((zr - 36.0) / 14.0).min(1.0)
}

/// Bottle kiln: a brick bottle of revolution (slightly battered hovel, a long eased shoulder, a tall
/// neck with a flared lip and an open flue) on a fieldstone plinth ring. Brick courses with staggered
/// joints (resin), three iron bands round the shoulder, an arched firing door facing -y with brick
/// voussoirs, coals and flames inside and its iron door swung open against the wall, and two small fire
/// mouths with coals.
fn kiln(cfg: &Cfg, kx: f64, ky: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let h = 50.0;
    let zs = arange(0.0, h + 0.01, 1.0).into_iter().collect::<Vec<_>>();
    let mut prof = [vec![[0.0, 0.0]], zs.iter().copied().map(|z| [kiln_r(z), z]).collect::<Vec<_>>()].concat();
    // 45-degree flared lip
    prof.extend([[4.2, h + 0.9], [4.2, h + 2.0], [0.0, h + 2.0]]);
    let body = turned(cfg, &prof, 96);
    // open flue
    let mut cuts = vec![cyl(0.0, 0.0, h - 4.0, 2.3, 8.0, cfg.seg(32))];
    // brick courses: ring grooves, and staggered head joints in every course
    if !cfg.fdm {
        let mut cz = 2.0;
        let mut k = 0;
        while cz < h - 0.6 {
            let (r_lo, r_hi) = (kiln_r(cz), kiln_r((cz + 2.0).min(h)));
            cuts.push(
                &cyl(0.0, 0.0, cz - 0.13, r_lo.max(r_hi) + 1.0, 0.26, cfg.seg(96))
                    - &cyl(0.0, 0.0, cz - 1.0, kiln_r(cz) - 0.22, 2.0, cfg.seg(96)),
            );
            // head joints on the upright hovel
            let n = if cz < 12.0 { ((2.0 * PI * r_lo / 3.6).round_ties_even() as i64).max(6) } else { 0 };
            for j in 0..n {
                let a = 360.0 * (j as f64 + 0.5 * (k % 2) as f64) / n as f64;
                let rr = r_lo.min(r_hi);
                cuts.push(bx(rr - 0.22, rr + 2.0, -0.12, 0.12, cz, cz + 2.0).rotate(0.0, 0.0, a));
            }
            cz += 2.0;
            k += 1;
        }
    }
    let mut parts = Vec::new();
    // iron bands round the shoulder
    let bh = 1.2;
    // 45-degree chamfered underside, so no flat ledge hangs out
    for zb in [15.0, 21.0, 27.0] {
        let (r_top, r_bot) = (kiln_r(zb + bh), kiln_r(zb));
        parts.push(turned(
            cfg,
            &[
                [r_bot - 0.4, zb],
                [r_bot - 0.1, zb],
                [kiln_r(zb + 0.5) + 0.4, zb + 0.5],
                [r_top + 0.4, zb + bh],
                [r_top - 0.4, zb + bh],
            ],
            96,
        ));
    }
    // firing door (facing -y): arched recess with coals and flames, brick voussoirs, iron door swung open
    let (dw, dh, zd) = (6.6, 10.5, 2.5);
    let rd = 10.0;
    let dep = 4.0;
    let rect_top = zd + dh - dw / 2.0;
    let door_cut = &bx(-dw / 2.0, dw / 2.0, -rd - 2.0, -rd + dep, zd, rect_top)
        + &cyl_y(0.0, rect_top, dw / 2.0, -rd - 2.0, -rd + dep, cfg.seg(48));
    cuts.push(door_cut);
    let vous = &(&cyl_y(0.0, rect_top, dw / 2.0 + 1.4, -rd - 0.5, -rd + 3.0, cfg.seg(48))
        - &cyl_y(0.0, rect_top, dw / 2.0, -rd - 1.0, -rd + 4.0, cfg.seg(48)))
        - &bx(-10.0, 10.0, -rd - 2.0, -rd + 4.0, rect_top - 10.0, rect_top);
    let mut vous = &(&vous + &bx(-dw / 2.0 - 1.4, -dw / 2.0, -rd - 0.5, -rd + 3.0, zd, rect_top))
        + &bx(dw / 2.0, dw / 2.0 + 1.4, -rd - 0.5, -rd + 3.0, zd, rect_top);
    if !cfg.fdm {
        // voussoir joints
        for a in linspace(12.0, 168.0, 9) {
            vous = &vous
                - &bx(-0.12, 0.12, -rd - 1.0, -rd + 2.0, dw / 2.0 - 0.2, dw / 2.0 + 2.0)
                    .rotate(0.0, a - 90.0, 0.0)
                    .translate(0.0, 0.0, rect_top);
        }
    }
    parts.push(vous);
    // back of the recess
    let yb = -rd + dep;
    for _ in 0..7 {
        parts.push(ell(
            cfg,
            rng.uniform(-2.3, 2.3),
            yb - rng.uniform(0.6, 2.4),
            zd + 0.2,
            rng.uniform(0.7, 1.1),
            rng.uniform(0.6, 0.9),
            rng.uniform(0.5, 0.8),
            12,
        ));
    }
    for [fx, fh] in [[-1.3, 4.0], [0.4, 5.5], [1.7, 3.6]] {
        parts.push(hull(&[
            ell(cfg, fx, yb - 1.2, zd + 0.9, 1.0, 0.9, 0.6, 16),
            ell(cfg, fx * 0.7, yb - 0.8, zd + fh, 0.3, 0.3, 0.3, 12),
        ]));
    }
    // iron door: hinged on the west jamb and swung open flat against the wall (a plate with straps and rivets)
    let dt = cfg.fdm_min(0.8, 1.1);
    let l = dw + 0.6;
    let rs = rd - 0.35;
    let leaf = bx(-l / 2.0, l / 2.0, -rs - dt, -rs, zd + 0.3, rect_top + 1.6);
    let mut straps = [zd + 1.6, rect_top - 0.6]
        .into_iter()
        .map(|z| bx(-l / 2.0 + 0.3, l / 2.0 - 0.3, -rs - dt - 0.35, -rs - dt + 0.01, z, z + 0.9))
        .collect::<Vec<_>>();
    // hinge knuckles
    straps.extend([zd + 1.2, rect_top - 0.8].into_iter().map(|z| cyl(l / 2.0 - 0.2, -rs - dt / 2.0, z, 0.7, 1.6, cfg.seg(16))));
    if !cfg.fdm {
        straps.extend([zd + 1.6, rect_top - 0.6].into_iter().flat_map(|z| {
            [-2.4, 0.0, 2.4].into_iter().map(move |x| ell(cfg, x, -rs - dt - 0.35, z + 0.45, 0.35, 0.3, 0.35, 10))
        }));
    }
    let hinge = (dw / 2.0 + 0.3).atan2(rd).to_degrees() + (l / 2.0 / rd).to_degrees();
    parts.push(union(&[vec![leaf], straps].concat()).rotate(0.0, 0.0, -hinge));
    // two small fire mouths with coals
    for ang in [-35.0, 215.0] {
        let (mw, mh) = (3.8, 4.6);
        let mt = 2.5 + mh - mw / 2.0;
        let mc = &bx(-mw / 2.0, mw / 2.0, -rd - 2.0, -rd + 2.8, 2.5, mt)
            + &cyl_y(0.0, mt, mw / 2.0, -rd - 2.0, -rd + 2.8, cfg.seg(24));
        let mouth_rot = ang + 90.0;
        cuts.push(mc.rotate(0.0, 0.0, mouth_rot));
        let coals = union(
            &(0..3)
                .map(|_| ell(cfg, rng.uniform(-1.0, 1.0), -rd + 2.2 - rng.uniform(0.0, 1.0), 2.7, 0.7, 0.6, 0.5, 12))
                .collect::<Vec<_>>(),
        );
        parts.push(coals.rotate(0.0, 0.0, mouth_rot));
        let arch = &(&cyl_y(0.0, mt, mw / 2.0 + 1.0, -rd - 0.3, -rd + 1.0, cfg.seg(24))
            - &cyl_y(0.0, mt, mw / 2.0, -rd - 1.0, -rd + 2.0, cfg.seg(24)))
            - &bx(-6.0, 6.0, -rd - 2.0, -rd + 2.0, mt - 6.0, mt);
        parts.push(arch.rotate(0.0, 0.0, mouth_rot));
    }
    let kiln = diff(&body, &cuts);
    // plinth: a ring of fieldstones round the foot
    let mut plinth = &cyl(0.0, 0.0, 0.0, 10.8, 2.5, cfg.seg(96)) - &bx(-dw / 2.0, dw / 2.0, -12.0, -rd + dep, 2.4, 3.0);
    if !cfg.fdm {
        let mut st = Vec::new();
        let n = 22;
        for j in 0..n {
            let a = 360.0 * j as f64 / n as f64 + rng.uniform(-3.0, 3.0);
            st.push(bx(-0.15, 0.15, 10.0, 11.5, 0.3, 2.8).rotate(0.0, 0.0, a));
        }
        st.push(&cyl(0.0, 0.0, 1.15, 11.5, 0.26, cfg.seg(96)) - &cyl(0.0, 0.0, 0.0, 10.5, 3.0, cfg.seg(96)));
        plinth = diff(&plinth, &st);
    }
    union(&[vec![kiln, plinth], parts].concat()).translate(kx, ky, z0)
}

/// Kick wheel: a heavy flywheel on a step bearing, an upright shaft, a wheel head with a pot being
/// thrown on it, a square splash tray round the head on four legs and the potter's seat plank on the
/// -x side.
fn kick_wheel(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let mut fly = cyl(x, y, z0 + 1.4, 5.0, cfg.fdm_min(1.4, 1.6), cfg.seg(48));
    // spokes in relief on the flywheel top
    if !cfg.fdm {
        fly = &fly
            + &union(
                &[0.0, 60.0, 120.0]
                    .into_iter()
                    .map(|a| bx(-4.6, 4.6, -0.4, 0.4, 0.0, 0.35).rotate(0.0, 0.0, a).translate(x, y, z0 + 2.8))
                    .collect::<Vec<_>>(),
            );
        fly = &fly + &(&cyl(x, y, z0 + 2.8, 5.0, 0.35, cfg.seg(48)) - &cyl(x, y, z0, 4.3, 5.0, cfg.seg(48)));
    }
    let bearing = cyl(x, y, z0 - 0.1, 1.6, 1.6, cfg.seg(24));
    let shaft = cyl(x, y, z0, cfg.fdm_min(0.7, 0.8), 11.2, cfg.seg(16));
    let head = cyl(x, y, z0 + 11.0, 3.0, 1.0, cfg.seg(48));
    // tray: a plank frame on four legs, with a crossbar that steadies the shaft
    let tz = z0 + 8.6;
    let tt = cfg.fdm_min(1.0, 1.2);
    let tray = &bx(x - 5.5, x + 5.5, y - 5.5, y + 5.5, tz, tz + tt) - &cyl(x, y, tz - 1.0, 3.8, 3.0, cfg.seg(32));
    let ri = 5.5 - cfg.fdm_min(0.9, 1.2);
    let rim = &bx(x - 5.5, x + 5.5, y - 5.5, y + 5.5, tz, tz + tt + 1.4)
        - &bx(x - ri, x + ri, y - ri, y + ri, tz + tt - 0.01, tz + 5.0);
    let rl = cfg.r_haft(0.55);
    let legs = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0].into_iter().map(move |sy| {
                rod(v(x + sx * 4.8, y + sy * 4.8, tz + 0.2), v(x + sx * 5.4, y + sy * 5.4, z0 - 0.3), rl, cfg.seg(24))
            })
        })
        .collect::<Vec<_>>();
    let bar = &bx(x - 5.0, x + 5.0, y - 0.6, y + 0.6, tz - 0.05, tz + tt) + &cyl(x, y, tz - 0.05, 1.2, tt, cfg.seg(16));
    let seat = bx(x - 11.5, x - 6.2, y - 2.4, y + 2.4, z0 + 7.0, z0 + 7.0 + cfg.fdm_min(1.2, 1.4));
    let seat_legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x - 10.0, y + s * 1.6, z0 + 7.2), v(x - 10.6, y + s * 2.2, z0 - 0.3), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    let clay = pot(cfg, "crock", x, y, z0 + 11.9, 1.7, 4.0, None);
    union(&[vec![fly, bearing, shaft, head, tray, rim, bar, seat, clay], legs, seat_legs].concat())
}

/// Plank rack on the back wall's inner face (y_wall, room at -y): three shelf boards on four
/// uprights, each shelf lined with drying pots of several shapes and sizes.
fn pot_rack(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let dep = 4.6;
    let bt = cfg.fdm_min(1.0, 1.2);
    let ups = linspace(x0 + 0.6, x1 - 0.6, 4)
        .map(|x| bx(x - 0.6, x + 0.6, y_wall - dep, y_wall - dep + 1.2, z0 - 0.05, z0 + 24.0))
        .collect::<Vec<_>>();
    let mut parts = ups[..].to_vec();
    let kinds = vec!["jar", "bowl", "jug", "vase", "crock"];
    for (k, zs) in [z0 + 7.0, z0 + 15.0, z0 + 23.0].into_iter().enumerate() {
        parts.push(bx(x0, x1, y_wall - dep, y_wall + 0.05, zs - bt, zs));
        let mut x = x0 + 1.4;
        let mut j = k;
        loop {
            let kind = kinds[j % kinds.len()];
            let r = match kind {
                "bowl" => 1.9,
                "crock" => 1.6,
                _ => 1.5,
            } * rng.uniform(0.85, 1.05);
            let mut h = match kind {
                "bowl" => 1.9,
                "crock" => 3.4,
                "jar" => 5.2,
                "jug" => 4.8,
                _ => 5.6,
            } * rng.uniform(0.85, 1.05);
            if k == 2 {
                h = f64::min(h, 4.0);
            }
            if x + r > x1 - 0.6 {
                break;
            }
            parts.push(pot(
                cfg,
                kind,
                x + r,
                y_wall - dep / 2.0,
                zs - 0.05,
                r,
                h,
                if kind == "jug" { Some(-90.0) } else { None },
            ));
            x += 2.0 * r + 0.8;
            j += 1;
        }
    }
    union(&parts)
}

/// Wedging bench along the west wall (inner face x_wall, room at +x): a thick plank top on legs with
/// lumps of wedged clay, a stack of clay balls and a cutting wire with toggles.
fn wedging_bench(cfg: &Cfg, x_wall: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let zt = z0 + 9.0;
    let tt = cfg.fdm_min(1.6, 1.8);
    let dep = 5.4;
    let top = bx(x_wall - 0.05, x_wall + dep, y0, y1, zt - tt, zt);
    let rl = cfg.r_haft(0.6);
    let legs = [y0 + 1.0, y1 - 1.0]
        .into_iter()
        .map(|y| rod(v(x_wall + dep - 1.0, y, zt - tt + 0.2), v(x_wall + dep - 0.6, y, z0 - 0.3), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    let clay = vec![
        ell(cfg, x_wall + 2.8, y0 + 4.0, zt - 0.2, 2.2, 1.7, 1.4, 20),
        ell(cfg, x_wall + 2.6, y0 + 8.6, zt - 0.2, 1.6, 1.5, 1.2, 20),
    ];
    let balls = [v(0.0, 0.0, 0.6), v(1.8, 0.2, 0.6), v(0.9, -1.4, 0.6), v(0.9, -0.4, 2.0)]
        .into_iter()
        .map(|V3([dx, dy, dz])| ell(cfg, x_wall + 2.0 + dx, y1 - 2.4 + dy, zt + dz, 1.0, 1.0, 0.9, 16))
        .collect::<Vec<_>>();
    let mut wire =
        [-1.0, 1.0].into_iter().map(|s| cyl(x_wall + 4.6, y0 + 6.0 + s * 2.6, zt - 0.05, 0.6, 0.9, 12)).collect::<Vec<_>>();
    wire.push(bx(x_wall + 4.6 - 0.3, x_wall + 4.6 + 0.3, y0 + 3.4, y0 + 8.6, zt - 0.05, zt + 0.45));
    // clay bags under the bench
    let under =
        (0..3).map(|k| ell(cfg, x_wall + 2.6, y0 + 3.5 + 3.3 * k as f64, z0 + 1.0, 1.6, 1.5, 1.2, 16)).collect::<Vec<_>>();
    union(&[vec![top], legs, clay, balls, wire, under].concat())
}

/// Kiln firewood: round logs along Y stacked three, two, one, the upper rows bedded in the hollows
/// of the row below.
fn log_pile(cfg: &Cfg, x0: f64, y0: f64, y1: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let r = 1.3;
    let mut parts = Vec::new();
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for j in 0..n {
            let x = x0 + r + j as f64 * (2.0 * r - 0.3) + row as f64 * (r - 0.15);
            let zc = z0 + r - 0.2 + row as f64 * (2.0 * r - 0.9);
            let l = y1 - y0 - rng.uniform(0.0, 1.2);
            let yc = (y0 + y1) / 2.0 + rng.uniform(-0.4, 0.4);
            let rr = r * rng.uniform(0.95, 1.0);
            let lg = cyl_y(x, zc, rr, yc - l / 2.0, yc + l / 2.0, cfg.seg(24));
            parts.push(lg);
        }
    }
    union(&parts)
}

/// Half-timber wall on a fieldstone plinth, in face-local coordinates (outer face at y = 0).
fn wall(cfg: &Cfg, l: f64, hw: f64, zp: f64, ops: &[Opening], rng: &mut Rng) -> Manifold {
    let lc = ops.iter().copied().map(|o| opening_cut(cfg, &o, 2.4)).collect::<Vec<_>>();
    let tex = vec![
        stone_texture(l, 0.0, zp, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], false, 0.0),
        timber_texture(cfg, l, zp, hw, &lc, rng),
    ];
    let wall = diff(&bx(-l / 2.0, l / 2.0, 0.0, T, 0.0, hw), &lc);
    union(
        &[
            vec![wall, diff(&union(&tex), &lc)],
            ops.iter().copied().map(|o| opening_dress(cfg, &o, "timber", 2.4)).collect::<Vec<_>>(),
        ]
        .concat(),
    )
}
