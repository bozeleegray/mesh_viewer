//! Curtain Wall Tower (#212), 2x2.
use crate::kits::capital::{conical_roof, dogbone, round_ashlar, wall_run, Z_WALK};
use crate::kits::mountain::flag_joints;
use crate::kits::village::{bx, cyl, cyl_x, cylinder, diff, minmax, section, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const RT: f64 = 19.0;
const ZTT: f64 = 76.0;
const RI: f64 = 16.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(213);
    let seg = cfg.seg(96);
    let body = union(&[
        cyl(0.0, 0.0, 0.0, RT, ZTT, seg),
        cyl(0.0, 0.0, 0.0, RT + 1.0, 4.0, seg),
        cylinder(1.0, RT + 1.0, RT, seg).translate(0.0, 0.0, 4.0),
    ]);
    let body = diff(&body, &round_ashlar(cfg, 0.0, 0.0, RT, 5.0, ZTT, &mut rng, cfg.pick(3.5, 5.0), cfg.pick(9.0, 18.0)));
    let stubs = vec![
        wall_run(cfg, -25.25, 0.0, -12.7, &mut rng, [true, false], &[], false),
        wall_run(cfg, 0.0, 25.25, -12.7, &mut rng, [false, true], &[], false),
    ];
    let m = union(&[vec![body], stubs].concat());
    let chamber = cyl(0.0, 0.0, Z_WALK, RI, ZTT - Z_WALK + 1.0, seg);
    let mut cuts = vec![chamber.clone()];
    let fl = cyl(0.0, 0.0, Z_WALK - 1.0, RI - 0.5, 3.0, seg);
    for c in flag_joints(cfg, -RI, RI, -RI, RI, Z_WALK, &mut rng, 5.0, &[]) {
        cuts.push(&c ^ &fl);
    }
    for s in [1.0, -1.0] {
        let [x0, x1] = minmax(s * 8.0, s * (RT + 1.0));
        // the front jamb is cut square to the curved wall, or it would end in a 60-degree edge (#1410)
        let yi = -(RI.powi(2) - 8.0_f64.powi(2)).sqrt();
        let q = (RT + 1.5) / RI;
        let jamb = section(&[[8.0, yi], [8.0, yi * q], [8.0 * q, yi * q]]).extrude(40.0).translate(0.0, 0.0, Z_WALK - 1.0);
        cuts.push(
            &(&bx(x0, x1, -11.7 - 6.0, -11.7 + 6.0, Z_WALK, Z_WALK + 25.0)
                + &cyl_x(-11.7, Z_WALK + 25.0, 6.0, x0, x1, cfg.seg(48)))
                - &(if s > 0.0 { jamb.clone() } else { jamb.mirror([1.0, 0.0, 0.0]) }),
        );
    }
    for a in [90.0, 30.0, 150.0] {
        cuts.push(loop_cut(cfg, RT - 1.0, 15.0, a, 9.0));
        cuts.push(loop_cut(cfg, RI - 0.5, Z_WALK + 10.0, a, 9.0));
    }
    cuts.push(loop_cut(cfg, RI - 0.5, Z_WALK + 14.0, -90.0, 9.0));
    let m = diff(&m, &cuts);
    let corn =
        union(&[cylinder(1.2, RT, RT + 1.2, seg).translate(0.0, 0.0, ZTT - 5.2), cyl(0.0, 0.0, ZTT - 4.0, RT + 1.2, 4.0, seg)]);
    let m = diff(&union(&[m, corn]), &[chamber]);
    Ok(Built {
        pieces: vec![
            ("tower", m),
            ("roof", conical_roof(cfg, 0.0, 0.0, RT + 1.2, ZTT, 30.0, RI, 1.6, 3.0, cfg.pick(3.2, 4.0))),
            ("clip", dogbone(cfg, 12.0, -11.7, Z_WALK + 0.01)),
        ],
        info: Vec::new(),
    })
}

fn loop_cut(cfg: &Cfg, r0: f64, z0: f64, ang: f64, h: f64) -> Manifold {
    let w = cfg.pick(1.2, 1.5);
    let zc = z0 + h * 0.55;
    let c = union(&[bx(r0, RT + 1.0, -w / 2.0, w / 2.0, z0, z0 + h), bx(r0, RT + 1.0, -1.9, 1.9, zc - w / 2.0, zc + w / 2.0)]);
    c.rotate(0.0, 0.0, ang)
}
