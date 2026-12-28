//! Hanging Pod Dwelling (1x1). Pieces: stand, pod.
use crate::geom::{linspace, v, V3};
use crate::kits::forest::{small_plate, small_toadstool, SMALL_HP};
use crate::kits::village::{bx, chain, cone, cyl, cyl_y, diff, revolve, section, sphere, union, T};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf_spray};
use crate::kits::village_props::stilts_lashing;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(317);
    // trunk axis (back-right corner)
    let (tx, ty) = (8.6, 8.8);
    // pod axis
    let (xp, yp) = (-1.8, -1.6);
    // branch axis height over the pod
    let zb = 47.0;
    // branch radius at the hanger seat
    let rb = 1.9;
    let tr = |z: f64| -> f64 { 2.9 + 1.8 * (-(z - PH) / 3.0).exp() - 0.012 * (z - 10.0).max(0.0) };
    let z_tt = zb + 6.0;
    let trunk = bark_trunk(cfg, tx, ty, PH - 0.3, z_tt, &tr, &mut rng, 9, Some([PH + 1.0, z_tt - 2.0]));
    let crown = sphere(tr(z_tt), cfg.seg(32)).scale(1.0, 1.0, 0.8).translate(tx, ty, z_tt);
    let roots_ = buttress_roots(cfg, tx, ty, 3.6, &[150.0, 215.0, 260.0, 95.0], &mut rng, 5.5, 4.2, 2.0);
    // branch arm: leaves the trunk, rises over the plate and runs level along X over the pod
    let path = vec![
        v(tx - 1.0, ty - 1.0, zb - 9.0),
        v(5.0, 3.6, zb - 3.4),
        v(2.2, yp, zb - 0.3),
        v(xp, yp, zb),
        v(-7.6, yp, zb + 0.4),
        v(-10.6, yp + 0.6, zb + 1.5),
    ];
    let radii = vec![2.5, 2.2, 2.0, rb, 1.6, cfg.r_haft(0.9)];
    let branch = chain(&path, &radii, cfg.seg(24));
    let knots = [-1.0, 1.0]
        .into_iter()
        .map(|s| sphere(1.0, cfg.seg(16)).scale(0.9, 1.15, 1.0).translate(xp + s * 3.0, yp, zb + rb - 0.2))
        .collect::<Vec<_>>();
    let twig =
        chain(&[v(5.0, 3.6, zb - 3.4), v(4.0, 1.2, zb + 3.5), v(3.4, 0.0, zb + 6.0)], &[1.2, 0.8, cfg.r_haft(0.55)], cfg.seg(20));
    let sprays = vec![
        leaf_spray(cfg, v(-10.4, yp + 0.6, zb + 2.0), 180.0, &mut rng, 6, 1.9),
        leaf_spray(cfg, v(3.4, 0.0, zb + 6.2), 120.0, &mut rng, 5, 1.9),
        leaf_spray(cfg, v(tx - 0.5, ty - 0.5, z_tt + 1.5), 200.0, &mut rng, 6, 1.9),
    ];
    let shrooms = vec![
        small_toadstool(cfg, -9.6, 9.6, PH - 0.2, 2.6, 1.6),
        small_toadstool(cfg, -11.0, 7.6, PH - 0.2, 1.6, 1.1),
        small_toadstool(cfg, 10.4, -9.6, PH - 0.2, 2.0, 1.3),
    ];
    let plate = small_plate(cfg, &mut rng, &[[tx, ty, 7.0], [xp, yp, 3.0]]);
    let stand = &union(&[vec![plate, trunk, crown, roots_, branch, twig], knots, sprays, shrooms].concat())
        ^ &bx(-SMALL_HP, SMALL_HP, -SMALL_HP, SMALL_HP, -1.0, 200.0);
    // pod: revolved egg shell, 45-degree cone below, woven strands, round door, rope hanger
    // pod knob bottom (hangs 5 mm above the moss)
    let z0 = PH + 5.0;
    let rk = 1.3;
    let rmax = 8.6;
    // top of the 45-degree under-cone
    let z_cone = z0 + 1.6 + (rmax - rk);
    let z_belly = z_cone + 6.5;
    let z_top = z_belly + 11.5;
    let r_top = 2.3;
    let pod_r = |z: f64| -> f64 {
        if z <= z0 + 1.6 {
            return rk;
        }
        if z <= z_cone {
            return rk + (z - z0 - 1.6);
        }
        if z <= z_belly {
            return rmax;
        }
        let u_ = (z - z_belly) / (z_top - z_belly);
        r_top + (rmax - r_top) * (u_ * PI / 2.0).cos().powf(0.8)
    };
    let zs = [
        vec![z0],
        linspace(z0 + 1.6, z_cone, 6).collect::<Vec<_>>(),
        linspace(z_cone, z_top, 18).collect::<Vec<_>>()[1..].to_vec(),
    ]
    .concat();
    let shell = revolve(
        &section(&[vec![[0.0, z0]], zs.iter().copied().map(|z| [pod_r(z), z]).collect::<Vec<_>>(), vec![[0.0, z_top]]].concat()),
        cfg.seg(64),
    );
    // inside floor
    let zf = z_cone + 1.0;
    let zi = linspace(zf, z_top - 2.6, 14).collect::<Vec<_>>();
    let inner = revolve(
        &section(
            &[
                vec![[0.0, zf]],
                zi.iter().copied().map(|z| [(pod_r(z) - T).max(0.6), z]).collect::<Vec<_>>(),
                vec![[0.0, zi[zi.len() - 1]]],
            ]
            .concat(),
        ),
        cfg.seg(64),
    );
    // inner roof must stay at 45 degrees or steeper: cone it off above the last ring
    let rl = (pod_r(zi[zi.len() - 1]) - T).max(0.6);
    let inner = union(&[inner, cone(0.0, 0.0, zi[zi.len() - 1] - 0.01, rl, 0.05, rl, cfg.seg(64))]);
    // woven strands: two families of helices crossing at about 70 degrees
    let sr = cfg.r_haft(0.5);
    let mut strands: Vec<Manifold> = Vec::new();
    let nh = 10;
    for fam in [1.0, -1.0] {
        for k in 0..nh {
            let a0 = 2.0 * PI * k as f64 / nh as f64;
            let mut pts: Vec<V3> = Vec::new();
            for z in linspace(z0 + 1.8, z_top - 0.6, 22) {
                let a = a0 + fam * (z - z0) * 0.16;
                let r = pod_r(z) + sr * 0.55;
                pts.push(v(r * a.cos(), r * a.sin(), z));
            }
            strands.push(chain(&pts, &[sr], cfg.seg(12)));
        }
    }
    let bands =
        vec![stilts_lashing(cfg, 0.0, 0.0, z_top - 1.4, r_top + 0.2, 2), stilts_lashing(cfg, 0.0, 0.0, z0 + 0.3, rk + 0.1, 1)];
    // round door at the front with a rim and a twig perch under it
    let zd = z_belly - 0.5;
    let rd = 3.6;
    let rim = &(&cyl_y(0.0, zd, rd + 1.2, -12.0, 0.0, cfg.seg(32)) - &cyl_y(0.0, zd, rd, -12.0, 0.0, cfg.seg(32)))
        ^ &(&revolve(
            &section(
                &[vec![[0.0, z0]], zs.iter().copied().map(|z| [pod_r(z) + 1.0, z]).collect::<Vec<_>>(), vec![[0.0, z_top]]]
                    .concat(),
            ),
            cfg.seg(64),
        ) - &cyl(0.0, 0.0, zd - 10.0, rmax - 1.0, 20.0, cfg.seg(64)));
    let door = cyl_y(0.0, zd, rd, -12.0, 0.0, cfg.seg(32));
    let perch = chain(
        &[v(-2.4, -(rmax - 0.4), zd - rd - 1.6), v(0.0, -(rmax + 1.0), zd - rd - 1.4), v(2.6, -(rmax - 0.3), zd - rd - 1.7)],
        &[cfg.r_haft(0.55)],
        cfg.seg(20),
    );
    let pod = diff(&union(&[vec![shell], strands, bands, vec![rim, perch]].concat()), &[inner, door]);
    // rope hanger: up from the crown knot, round behind the branch (+Y) and hooked over it
    let hr = cfg.r_haft(0.6);
    // hook leg offset from the branch axis
    let off = rb + 0.45 + hr;
    // hook bar height
    let z_hk = zb + rb + 0.45 + hr;
    // pod hangs from the branch it is under
    let rel_b = yp;
    let knot = sphere(1.5, cfg.seg(20)).scale(1.0, 1.0, 0.8).translate(0.0, 0.0, z_top + 0.4);
    let hook = chain(
        &[
            v(0.0, 0.0, z_top),
            v(0.0, 0.6, z_top + 4.0),
            v(0.0, off, zb - rb - 1.0),
            v(0.0, off, z_hk),
            v(0.0, -off, z_hk),
            v(0.0, -off, zb - 0.6),
        ],
        &[hr],
        cfg.seg(16),
    );
    let pod = union(&[pod, knot, hook]).translate(xp, rel_b, 0.0);
    Ok(Built { pieces: vec![("stand", stand), ("pod", pod)], info: Vec::new() })
}
