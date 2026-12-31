//! Family Felt Tent (#163, 2x2): round felt tent with a lattice wall and a painted door with leaves opened inward; inside a
//! hearth with a pot on a tripod, two beds, two chests, a low table, rugs, a saddle and a folded blanket in a ring. Pieces: base,
//! roof.
//!
//! Detail pass (#2737): a kid has climbed the cooking tripod and bleats, all four hooves on its tip. Its mother stands on the
//! roof and looks down at it through the smoke hole. The grandmother on her bed holds out a hand and swings the ladle, the
//! child on the other bed throws up its arms, and the cat sleeps on a chest.
use crate::geom::{basis, linspace, rot, v, M3};
use crate::kits::folk::{kerchief_head, shoe, sleeping_cat, two_bone, Local};
use crate::kits::goat;
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bed, bowl, chest, felt_roof, felt_rug, hearth_ring, low_table, pot_tripod, roof_profile, rope_coil, saddle, saddle_blanket,
    tent_wall, tents_clip,
};
use crate::kits::steppe_folk::{sleeve, sleeve_on};
use crate::kits::village::{bx, chain, cyl, solid, union, G, T};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Ring};
use crate::{Built, Cfg, Manifold, Result};

/// Outer radius and height of the wall.
const WALL: (f64, f64) = (22.6, 34.0);
/// Height of the tripod over the hearth, which is in the middle of the tent.
const TRIPOD: f64 = 7.0;
/// Middle of the long sides of the beds: the beds stand at -BED and BED.
const BED: f64 = 13.6;
/// Top of the bedding.
const MATTRESS: f64 = GP + 4.1;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(163);
    let hp = G;
    let ((r, hw), dw, dh) = (WALL, 13.0, 30.2);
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
        pot_tripod(cfg, 0.0, 0.0, z, TRIPOD, 1.6),
        bed(cfg, -BED, 1.5, z, 12.0, 5.4, 0.0),
        bed(cfg, BED, 1.5, z, 12.0, 5.4, 0.0),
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
    // they draw no random numbers, so everything else stays as it was
    let family = [kid(cfg), grandmother(cfg), child(cfg), cat(cfg)].map(|o| sculpted(cfg, &o));
    let base = tents_clip(&union(&[vec![plate, wall], inside, family.to_vec()].concat()), hp);
    let (roof, crown) = roof(cfg);
    let roof = roof.union(&nanny(cfg, crown));
    Ok(Built { pieces: vec![("base", base), ("roof", tents_clip(&roof, hp))], info: Vec::new() })
}

/// The felt roof and the height of the felt at its crown; the wooden ring round the smoke hole (radius 4.5 to 6.7) is 1.2 higher.
fn roof(cfg: &Cfg) -> (Manifold, f64) {
    let (ri, zt) = (WALL.0 - T, GP + WALL.1);
    let prof = roof_profile(ri, zt, 5.7, [56.0, 45.0], None);
    let (roof, crown, _) = felt_roof(cfg, ri, WALL.0, zt, &prof, 2.0, 1.4, 8, 24, 8, true);
    (roof, crown)
}

// ---------------------------------------------------------------- the kid on the tripod
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The mother on the east side of the roof: front hooves on the ring of the smoke hole, hind hooves down on the felt, astride
/// a rope. `crown`: height of the felt at the crown.
fn nanny(cfg: &Cfg, crown: f64) -> Manifold {
    let s = cfg.seg(18);
    let thin = cfg.pick(0.42, 0.55);
    // built facing -Y, the axis of the tent at the origin, z = 0 at the crown; the felt falls off at 45 to 47 degrees
    let mut out = vec![
        chain(&[v(0.0, 6.9, 5.6), v(0.0, 9.0, 4.0), v(0.0, 11.0, 2.2)], &[1.75, 1.9, 1.7], cfg.seg(28)),
        chain(&[v(0.0, 6.3, 6.4), v(0.0, 3.4, 7.0)], &[1.35, 0.95], s),
        chain(&[v(0.0, 12.2, 3.2), v(0.0, 13.2, 4.7)], &[0.65, thin], s),
        // nose down into the hole
        goat::head(cfg).rotate(60.0, 0.0, 0.0).translate(0.0, 3.4, 7.0),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q, 6.9, 4.9), v(q * 1.15, 6.0, 3.4), v(q * 1.1, 5.6, 2.1)], &[0.95, 0.62, 0.55], s));
        out.push(goat::lump(cfg, [q * 1.1, 5.5, 1.6], [0.65, 0.75, 0.6]));
        let hind = [v(q, 11.0, 1.7), v(q * 1.2, 10.0, 0.3), v(q * 1.15, 11.8, -1.2), v(q * 1.1, 11.3, -2.4)];
        out.push(chain(&hind, &[1.15, 0.8, 0.58, 0.55], s));
        out.push(goat::lump(cfg, [q * 1.1, 11.2, -2.95], [0.65, 0.75, 0.6]));
    }
    union(&out).rotate(0.0, 0.0, -90.0).translate(0.0, 0.0, crown)
}

/// The kid, its hooves together on the cord that ties the tripod, looking up at its mother.
fn kid(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, 0.0, GP + TRIPOD + 0.65), M3::ID, 1.0);
    let mut o = vec![
        // the cord round the three poles
        add(k.ell([0.0, 0.0, -0.55], [1.45, 1.45, 0.85]), 0.0),
        add(k.vine(&[[0.0, -1.6, 4.0], [0.0, 0.1, 3.8], [0.0, 1.8, 4.1]], &[1.35, 1.45, 1.3]), 0.1),
        add(k.cone([0.0, -2.0, 4.6], [0.0, -2.7, 6.8], 1.0, 0.8), 0.3),
        add(k.cone([0.0, 2.7, 4.8], [0.0, 3.4, 6.0], 0.52, cfg.r_feature(0.36)), 0.15),
        // collar and bell
        add(Ring(k.p(0.0, -2.35, 5.7), k.dir(0.0, -0.3, 0.95), 0.92, cfg.pick(0.27, 0.4)), 0.04),
        add(k.sphere([0.0, -3.35, 5.0], cfg.pick(0.5, 0.58)), 0.06),
    ];
    let shank = cfg.r_haft(0.46);
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[0.75 * s, -1.5, 3.7], [0.85 * s, -1.4, 2.0], [0.62 * s, -0.75, 0.4]], &[0.85, 0.52, shank]), 0.12));
        o.push(add(k.vine(&[[0.75 * s, 1.7, 3.8], [0.95 * s, 1.3, 2.7], [0.85 * s, 1.95, 1.7], [0.62 * s, 0.75, 0.4]], &[1.05, 0.7, 0.5, shank]), 0.12));
        for y in [-0.78, 0.78] {
            o.push(add(k.ell([0.62 * s, y, 0.35], [0.56, 0.6, 0.55]), 0.04));
        }
    }
    let h = Local::new(k.p(0.0, -2.8, 7.4), rot(-40.0, 0.0, 0.0), 1.05);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [0.95, 1.05, 0.95]), 0.15),
        add(h.cone([0.0, -0.6, -0.05], [0.0, -2.0, -0.2], 0.62, 0.46), 0.15),
        // it bleats
        add(h.cone([0.0, -0.4, -0.55], [0.0, -1.55, -1.25], 0.45, cfg.r_feature(0.33)), 0.08),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.ell_r([1.35 * s, 0.2, 0.2], [0.85, cfg.pick(0.36, 0.48), 0.46], rot(0.0, 18.0 * s, 0.0)), 0.08));
        o.push(add(h.sphere([0.66 * s, -0.6, 0.32], cfg.pick(0.27, 0.36)), 0.02));
        o.push(add(h.cone([0.4 * s, 0.05, 0.7], [0.48 * s, 0.25, 1.35], 0.4, cfg.r_feature(0.3)), 0.06));
    }
    o
}

/// The grandmother on the edge of the east bed, facing the hearth: left hand out to the kid, the ladle in the right one.
fn grandmother(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(BED, 1.8, MATTRESS), rot(0.0, 0.0, -90.0), 1.0);
    let trim = cfg.pick(0.3, 0.42);
    let mut o = vec![
        // robe: seat, body, bosom, shoulders
        add(k.ell([0.0, 0.2, 1.3], [2.9, 2.5, 1.8]), 0.0),
        add(k.cone([0.0, 0.2, 1.8], [0.0, -0.1, 6.2], 2.45, 2.1), 0.5),
        add(k.ell([0.0, -1.0, 5.4], [2.1, 1.35, 1.35]), 0.5),
        add(k.ell([0.0, 0.0, 7.1], [3.0, 1.65, 1.4]), 0.6),
        add(k.cone([0.0, -0.2, 7.6], [0.0, -0.6, 9.4], 1.15, 1.0), 0.3),
        // the skirt falls from the knees nearly to the rug
        add(k.ell([0.0, -4.3, -0.2], [2.9, 1.45, 2.6]), 0.6),
        // sash
        add(Ring(k.p(0.0, 0.1, 3.3), k.dir(0.0, -0.06, 1.0), 2.35, cfg.pick(0.42, 0.5)), 0.08),
        add(Ring(k.p(0.0, 0.05, 3.95), k.dir(0.0, -0.06, 1.0), 2.3, cfg.pick(0.42, 0.5)), 0.08),
    ];
    let toes = k.dir(0.0, -1.0, 0.0);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.3 * s, -0.2, 1.5], [1.7 * s, -4.0, 2.0], 1.9, 1.7), 0.5));
        o.extend(shoe(k.p(1.4 * s, -4.9, -2.1), toes, 0.95));
    }
    // folds of the skirt, the trim of its hem
    if !cfg.fdm {
        for x in [-1.7, -0.6, 0.5, 1.6] {
            let bulge = |z: f64| -4.3 - 1.45 * (1.0 - (x / 2.9_f64).powi(2) - ((z + 0.2) / 2.6_f64).powi(2)).max(0.0).sqrt();
            let fold: Vec<[f64; 3]> = linspace(1.0, -1.7, 5).map(|z| [x, bulge(z), z]).collect();
            o.push(sub(k.tube(&fold, &[0.13, 0.2]), 0.12));
        }
    }
    // edge of the robe from the throat to the right armpit
    let edge = [[0.5, -1.35, 8.0], [-0.4, -2.05, 6.9], [-1.4, -2.0, 5.9], [-2.1, -1.2, 5.0]];
    o.push(add(k.tube(&edge, &[trim]), 0.06));

    // left arm: palm up, under the nose of the kid
    let sh = k.p(2.6, -0.1, 7.0);
    let (elbow, wrist) = two_bone(sh, k.p(1.9, -6.7, 6.6), 4.1, 3.9, k.dir(0.4, 0.0, -1.0));
    o.extend(sleeve_on(cfg, [sh, elbow, wrist]));
    let (ahead, side) = (k.dir(-0.12, -1.0, 0.05), k.dir(1.0, -0.12, 0.0));
    let up = side.cross(ahead);
    let palm = wrist + ahead * 1.0;
    o.push(add(Cone(wrist, palm, 0.62, 0.6), 0.1));
    o.push(add(Ellipsoid(palm, v(0.9, 1.0, 0.5), M3([side, ahead, up])), 0.2));
    let r = cfg.r_feature(0.3);
    for f in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.85, 0.0, 0.85]) {
        let knuckle = palm + ahead * 1.35 + side * (0.95 * f);
        o.push(add(Cone(palm + ahead * 0.4 + side * (0.8 * f), knuckle, r, r), 0.08));
        // finger tips curled up
        o.push(add(Cone(knuckle, knuckle + ahead * 0.6 + side * (0.12 * f) + v(0.0, 0.0, 0.4), r, r), 0.05));
    }
    o.push(add(Cone(palm - side * 0.5, palm - side * 1.2 + ahead * 0.6 + v(0.0, 0.0, 0.3), r, r), 0.1));

    // right arm: the ladle, swung back over the shoulder
    let haft = cfg.r_haft(0.45);
    let (hold, along) = (k.p(-4.6, -2.0, 11.6), k.dir(-0.1, 0.45, 0.9));
    o.extend(sleeve(cfg, -1.0, k.p(-2.6, -0.1, 7.0), hold, -along, haft, k.dir(-1.0, 0.2, -0.5), (4.1, 3.9)));
    let (end, bowl) = (hold + along * 4.4, hold + along * 5.4);
    o.push(add(Cone(hold - along * 1.7, end, haft, haft), 0.04));
    let open = k.dir(0.0, -0.9, 0.45); // the hollow of the bowl faces the kid
    let m = basis(open, along);
    o.push(add(Ellipsoid(bowl, v(1.4, 1.4, 1.05), m), 0.1));
    o.push(sub(Ellipsoid(bowl + open * 0.75, v(0.9, 0.9, 0.85), m), 0.05));

    // the head, eyebrows up, mouth open to scold
    let h = Local::new(k.p(0.0, -0.8, 11.1), k.r * rot(-3.0, 0.0, 4.0), 0.88);
    o.extend(kerchief_head(cfg, &h, (0.0, 0.03), [(0.62, 0.3), (0.62, 0.3)], &[[-0.3, -2.1, -1.36], [0.05, -2.12, -1.34], [0.4, -2.1, -1.36]]));
    o.push(sub(h.ell([0.05, -2.15, -1.36], [0.34, 0.4, cfg.pick(0.2, 0.26)]), 0.04));
    o
}

/// The child kneeling on the west bed, both arms up, laughing.
fn child(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-BED, 2.0, MATTRESS), rot(0.0, 0.0, 90.0), 1.0);
    let mut o = vec![
        // robe spread over the shins
        add(k.ell([0.0, 0.5, 0.8], [2.0, 2.2, 1.25]), 0.0),
        add(k.cone([0.0, 0.2, 1.2], [0.0, 0.0, 4.5], 1.8, 1.3), 0.4),
        add(k.cone([0.0, 0.0, 4.6], [0.0, -0.2, 5.8], 0.85, 0.8), 0.2),
        add(Ring(k.p(0.0, 0.1, 2.9), k.dir(0.0, 0.0, 1.0), 1.55, cfg.pick(0.36, 0.46)), 0.06),
    ];
    let r = cfg.r_feature(0.28);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.75 * s, 2.7, 0.45], [0.6, 0.85, 0.7]), 0.1)); // sole of a boot
        let (elbow, hand) = ([2.8 * s, -0.4, 5.6], [3.5 * s, -0.9, 8.2]);
        o.push(add(k.cone([1.0 * s, 0.0, 4.3], elbow, 0.95, 0.85), 0.25));
        o.push(add(k.cone(elbow, [3.3 * s, -0.75, 7.4], 0.85, 0.8), 0.15));
        o.push(add(k.sphere(hand, 0.62), 0.1));
        for (dx, dy) in cfg.choose(vec![(-0.55, 0.0), (0.0, 0.0), (0.55, 0.0)], vec![(-0.5, 0.0), (0.5, 0.0)]) {
            o.push(add(k.cone(hand, [hand[0] + dx, hand[1] + dy, hand[2] + 1.15], r, r), 0.05));
        }
    }
    // the head: eyes shut with laughing, tufts of hair tied up on both sides
    let h = Local::new(k.p(0.0, -0.3, 7.3), k.r * rot(-10.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.8, 1.85, 1.85]), 0.1),
        add(h.ell([0.0, -0.7, -0.7], [1.45, 1.15, 1.05]), 0.3),
        add(h.sphere([0.0, -1.95, -0.2], cfg.pick(0.32, 0.4)), 0.08),
        sub(h.ell([0.0, -1.85, -0.95], [0.68, 0.6, 0.38]), 0.06),
        // hair, cut straight over the forehead
        add(h.ell([0.0, 0.25, 0.45], [1.92, 1.9, 1.75]), 0.03),
    ]);
    for s in [-1.0, 1.0] {
        let eye = [[0.35 * s, -1.75, 0.0], [0.72 * s, -1.68, 0.25], [1.08 * s, -1.45, 0.0]];
        o.push(sub(h.tube(&eye, &[cfg.pick(0.12, 0.18)]), 0.03));
        o.push(add(h.sphere([1.0 * s, -1.3, -0.5], 0.5), 0.15));
        o.push(add(h.cone([0.95 * s, 0.35, 1.6], [1.45 * s, 0.5, 2.9], 0.6, cfg.r_feature(0.38)), 0.05));
        o.push(add(h.sphere([1.05 * s, 0.4, 2.05], 0.66), 0.03));
    }
    o
}

/// The cat, asleep on the west chest.
fn cat(cfg: &Cfg) -> Vec<Op> {
    // the lid is 5.1 above the floor
    sleeping_cat(cfg, &Local::new(v(-5.4, 14.6, GP + 4.95), M3::ID, 0.7))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::{bounds, sphere};

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Everyone is one body, touches what carries them and nothing else; the mother has all four hooves on the roof and her nose
    /// over the smoke hole.
    #[test]
    fn the_kid_is_on_the_tripod() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [kid, gran, child, cat] = [kid(cfg), grandmother(cfg), child(cfg), cat(cfg)].map(|o| sculpted(cfg, &o));
            let tripod = pot_tripod(cfg, 0.0, 0.0, GP, TRIPOD, 1.6);
            let [west, east] = [-BED, BED].map(|x| bed(cfg, x, 1.5, GP, 12.0, 5.4, 0.0));
            let lid = chest(cfg, -5.4, 14.6, GP, 7.0, 3.6, 4.6, 0.0, "horse");
            let rug = felt_rug(cfg, 4.6, 10.4, -4.5, 6.5, GP, true);
            for (name, m) in [("kid", &kid), ("grandmother", &gran), ("child", &child), ("cat", &cat)] {
                assert_eq!(bodies(m), 1, "{name}, fdm {fdm}");
                // clear of the lattice on the wall
                let room = cyl(0.0, 0.0, 0.0, 18.6, GP + WALL.1, 64);
                assert!((m - &room).is_empty(), "{name} {:?}, fdm {fdm}", bounds(m));
            }
            for (name, a, b) in
                [("kid", &kid, &tripod), ("seat", &gran, &east), ("feet", &gran, &rug), ("child", &child, &west), ("cat", &cat, &lid)]
            {
                assert!((a ^ b).volume() > 0.05, "{name}, fdm {fdm}");
            }
            for (name, a, b) in [("reach", &gran, &kid), ("child and kid", &child, &kid), ("grandmother and tripod", &gran, &tripod)] {
                assert!((a ^ b).is_empty(), "{name}, fdm {fdm}");
            }

            let (roof, crown) = roof(cfg);
            let goat = nanny(cfg, crown);
            assert_eq!(bodies(&goat), 1, "fdm {fdm}");
            assert_eq!(bodies(&(&goat ^ &roof)), 4, "hooves, fdm {fdm}");
            let nose = sphere(1.0, 12).translate(2.2, 0.0, crown + 4.8);
            assert!(!(&goat ^ &nose).is_empty(), "fdm {fdm}");
        }
    }
}
