//!
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bed, bowl, chest, felt_roof, felt_rug, hearth_ring, low_table, pot_tripod, roof_profile, rope_coil, saddle, saddle_blanket,
    tent_wall, tents_clip,
};
use crate::kits::village::{bx, cyl, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(163);
    let hp = G;
    let (r, hw, dw, dh) = (22.6, 34.0, 13.0, 30.2);
    let (ri, zt) = (r - T, GP + hw);
    let [wall, _] = tent_wall(cfg, r, hw, dw, dh, 6, &[0.22, 0.52, 0.82], true);
    let keep = &cyl(0.0, 0.0, -1.0, r + 1.0, 60.0, cfg.seg(64)) + &bx(-dw / 2.0 - 2.5, dw / 2.0 + 2.5, -r - 2.2, 0.0, -1.0, 60.0);
    let plate = grass_plate(
        cfg,
        hp,
        hp,
        &mut rng,
        &keep,
        12,
        3,
        &[[-20.5, -20.5, 3.6, 3.6], [20.0, 20.5, 3.4, 3.2]],
        &[[-24.0, -16.5, -16.5, -24.0], [17.0, 24.0, 24.2, 17.0]],
    );
    let z = GP;
    let inside = vec![
        hearth_ring(cfg, 0.0, 0.0, z, 2.6, &mut rng, 8),
        pot_tripod(cfg, 0.0, 0.0, z, 7.0, 1.6),
        bed(cfg, -13.6, 1.5, z, 12.0, 5.4, 0.0),
        bed(cfg, 13.6, 1.5, z, 12.0, 5.4, 0.0),
        chest(cfg, -5.4, 14.6, z, 7.0, 3.6, 4.6, 0.0, "horse"),
        chest(cfg, 5.4, 14.6, z, 7.0, 3.6, 4.6, 0.0, "horse"),
        low_table(cfg, 0.0, 8.6, z, 6.0, 3.4, 2.8, 0.0),
        bowl(cfg, -1.6, 8.6, z + 2.8, 1.0, 0.8),
        bowl(cfg, 1.4, 8.9, z + 2.8, 0.9, 0.8),
        felt_rug(cfg, -10.4, -4.6, -4.5, 6.5, z, true),
        felt_rug(cfg, 4.6, 10.4, -4.5, 6.5, z, true),
        felt_rug(cfg, -5.5, 5.5, -16.0, -8.0, z, true),
        saddle(cfg, 12.4, -9.4, z, 60.0, 1.0),
        saddle_blanket(cfg, -12.4, -9.6, z, 5.0, 4.0, -30.0),
        rope_coil(cfg, -15.6, -4.6, z, 1.6, 3),
    ];
    let base = tents_clip(&union(&[vec![plate, wall], inside].concat()), hp);
    let prof = roof_profile(ri, zt, 5.7, [56.0, 45.0], None);
    let (roof, _, _) = felt_roof(cfg, ri, r, zt, &prof, 2.0, 1.4, 8, 24, 8, true);
    Ok(Built { pieces: vec![("base", base), ("roof", tents_clip(&roof, hp))], info: Vec::new() })
}
