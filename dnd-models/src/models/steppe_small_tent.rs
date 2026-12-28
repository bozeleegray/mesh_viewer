//!
use crate::geom::v;
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bedroll, bow, felt_roof, felt_rug, hearth_ring, quiver, roof_profile, saddle, tent_wall, tents_clip, tether,
};
use crate::kits::village::{bx, cone, cyl, cylinder, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(164);
    let hp = G / 2.0;
    let (r, hw, dw, dh) = (9.2, 12.0, 5.0, 10.0);
    let (ri, zt) = (r - T, GP + hw);
    let [wall, _] = tent_wall(cfg, r, hw, dw, dh, 4, &[0.3, 0.75], false);
    // the door frame is taller than this low wall: level under the roof (#1649)
    let wall = &wall ^ &bx(-20.0, 20.0, -20.0, 20.0, -1.0, zt);
    // rolled felt door flap tied up over the opening
    let fr = cfg.pick(1.0, 1.2);
    let flap = cylinder(dw + 1.6, fr, fr, 16).rotate(0.0, 90.0, 0.0).translate(-dw / 2.0 - 0.8, -r - 1.1, GP + dh - 0.6);
    let tw = cfg.pick(0.35, 0.55);
    let ties = [-1.0, 1.0]
        .into_iter()
        .map(|sx| bx(sx * 2.0 - tw, sx * 2.0 + tw, -r - 2.3, -r - 0.6, GP + dh - 1.9, GP + dh + 0.6))
        .collect::<Vec<_>>();
    let keep = &(&cyl(0.0, 0.0, -1.0, r + 1.0, 40.0, cfg.seg(64)) + &bx(-6.5, 8.5, -12.7, -6.0, -1.0, 40.0))
        + &bx(-12.7, 12.7, 9.4, 12.7, -1.0, 40.0);
    let plate = grass_plate(cfg, hp, hp, &mut rng, &keep, 6, 1, &[[-9.0, -9.2, 1.8, 1.8]], &[[-11.6, -5.0, -5.0, -11.6]]);
    let z = GP;
    // bow leaning on the wall left of the door, quiver right of it
    let bp = v(-6.9, -8.4, GP + 4.6);
    let rad = v(bp[0], bp[1], 0.0) / bp[0].hypot(bp[1]);
    let tang = v(rad[1], -rad[0], 0.0);
    let up = v(-rad[0] * 0.28, -rad[1] * 0.28, 1.0);
    let outside = vec![
        bow(cfg, bp, up / up.len(), tang, 8.6),
        quiver(cfg, 6.6, -8.5, GP - 0.3, 6.4, [-14.0, 0.0, 0.0], 37.0),
        tether(cfg, -10.6, 10.6, 10.9),
    ];
    // pot on the hearth stones
    let inside = vec![
        hearth_ring(cfg, 0.2, 1.8, z, 1.5, &mut rng, 6),
        cone(0.2, 1.8, z + 0.6, 0.9, 1.1, 1.6, 16),
        bedroll(cfg, -3.6, 0.4, z, 5.4, 1.0, 90.0),
        saddle(cfg, 3.8, -0.2, z, 90.0, 0.75),
        felt_rug(cfg, -2.2, 2.4, -4.6, -1.4, z, false),
    ];
    let base = tents_clip(&union(&[vec![plate, wall, flap], ties, outside, inside].concat()), hp);
    let prof = roof_profile(ri, zt, 3.0, [50.0, 48.0], None);
    let (roof, _, _) = felt_roof(cfg, ri, r, zt, &prof, 1.6, 1.0, 4, 12, 0, true);
    Ok(Built { pieces: vec![("base", base), ("roof", tents_clip(&roof, hp))], info: Vec::new() })
}
