//! Rustic Town Palisade (#166, set #146): Palisade Segment, corner (`rustic_palisade_corner`, 1x1).
//!
//! A square corner of the palisade: two runs of logs meeting at a taller corner post, with a corner brace on the
//! inner side. Frame: one run along x to the west of the post, one along y to the south.
use crate::geom::v;
use crate::kits::palisade::{log, strip, wall_run, Log, Run, BASE};
use crate::kits::village::{rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1662);
    let z0 = BASE;
    let mut parts: Vec<Manifold> = strip(cfg, -12.6, 12.6, -12.6, 12.6, &mut rng, &[]);
    parts.extend(wall_run(cfg, 'x', -11.0, 0.0, 0.0, z0 - 0.2, 30.2, &mut rng, Run { side: 1.0, ..Run::default() }));
    parts.extend(wall_run(cfg, 'y', 0.0, 11.0, 0.0, z0 - 0.2, 30.2, &mut rng, Run { side: -1.0, ..Run::default() }));
    parts.push(log(cfg, 0.0, 0.0, z0 - 0.2, 33.2, 2.2, &mut rng, Log { vary: false, ..Log::default() }));
    parts.push(rod(v(-6.0, 6.0, z0 - 0.2), v(-1.2, 1.2, z0 + 20.0), 0.9, cfg.seg(24)));
    Ok(Built { pieces: vec![("corner", union(&parts))], info: Vec::new() })
}
