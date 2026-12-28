//! Panther, Medium, 25 mm base: a lithe black panther stalking low over a rocky ledge, a forepaw raised, snarling. The
//! animal is `kits::panther::stalking` with the panther's own head.
use crate::bases::{Style, base_dims, on_base};
use crate::kits::quadruped::lion_stance;
use crate::kits::{beast, lion, panther};
use crate::{Built, Cfg, Result, figure};

const SEED: u64 = 13;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let g = base_dims(25.0).1 + 0.15;
    let s = lion_stance(g);
    let mut head = beast::cat_head_ops(cfg, s.head, s.head_r, 1.0, 30.0);
    head.1.extend(lion::head_ops(cfg, s.head, s.head_r, 1.0, 30.0).2); // the lion's ears
    let (animal, top) = panther::stalking(cfg, SEED, &s, head, |_| {})?;
    figure(on_base(cfg, 25.0, Style::Rocky, SEED, &[animal])?, &[("top", top)])
}
