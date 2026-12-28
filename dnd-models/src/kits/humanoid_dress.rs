//! Clothes and armor of the people in `humanoid.rs`: skins of the body and hanging cloth with relief, belts, bags, cloaks.
use super::baseline::SIDES;
use super::held::{bolt, holy_symbol, rivet};
use super::humanoid::{Arm, Dress, Leg, Rig, Tabard, least};
use super::node::*;
use super::relief::{FRONT, mail, quilt, scales};
use crate::geom::{M3, UP, V3, linspace, v};

type Relief = Box<dyn Fn(V3) -> f64 + Send + Sync>;

/// The skirt with a torn hem: all below a ragged line, up to 1.2 mm above its lower edge, is cut away.
fn torn(skirt: Node, hem: f64) -> Node {
    let far = V3::splat(1e3);
    let below = Node::new(-far, far, move |p| p[2] - hem - 0.6 + 1.2 * (value_noise(p * 0.9, 4) - 0.5));
    skirt.minus(vec![below], 0.0)
}

/// Clothes round the torso, the belt and what hangs on it, and what is worn over them.
pub fn clothes(rig: &Rig, core: &Node, arms: &[Arm; 2]) -> Vec<Node> {
    let (cfg, who, g, h) = (rig.cfg, rig.who, rig.g, rig.h);
    let z = |p: V3| p[2] * h;
    let (z_waist, z_neck, z_hip) = (z(rig.waist), z(rig.neck[0]), z(rig.pelvis));
    let o = v(0.0, 0.1 * g, 0.0);
    let y = |y: f64, z: f64| v(0.0, y, z);
    let armored = who.dress.armored();
    let mut out = Vec::new();
    match who.dress {
        Dress::Mail | Dress::ScaleMail => {
            let links = || -> Relief {
                if who.dress == Dress::ScaleMail {
                    Box::new(scales(o, UP, FRONT, 3.2 * g, 1.2, 0.24))
                } else {
                    Box::new(mail(cfg.fdm, o, UP, 3.2 * g, 0.9, 0.14))
                }
            };
            out.push(core.clone().grown(0.3).and(slab(z_hip - 0.9 * h, z_neck + 0.1)).relief(0.26, links()));
            let hem = 7.8 * h;
            let split = block(v(0.0, -3.2 * g, hem), v(0.28, 1.2, 2.2 * h), 0.0);
            let skirt = frustum(y(0.05, hem), y(0.05, z_hip + 0.4), 3.55 * g, 3.05 * g).minus(vec![split], 0.0);
            out.push(skirt.relief(0.26, links()));
            // quilted coat below the mail
            let coat = frustum(y(0.05, hem - 0.8), y(0.05, hem + 0.6), 3.5 * g, 3.4 * g);
            out.push(coat.relief(0.16, quilt(o, UP, 3.4 * g, 1.0, 0.16)));
            out.extend(arms.iter().map(|a| shoulder_plates(rig, a)));
        }
        Dress::Tunic | Dress::Rags | Dress::Gi | Dress::Leather => {
            let layer = core.clone().grown(0.25).and(slab(z_hip - 0.4, z_neck + 0.05));
            let hem = h * match who.dress {
                Dress::Rags => 8.0,
                Dress::Gi => 9.0,
                Dress::Leather => 10.0,
                _ => 9.2,
            };
            let mut skirt = frustum(y(0.05, hem), y(0.05, z_hip + 0.4), 3.5 * g, 3.05 * g);
            if who.dress == Dress::Rags {
                skirt = torn(skirt, hem);
            }
            let cloth = folds(o, UP, 12.0, 0.08, -z_neck, z_neck - z_waist);
            let seams = if who.dress == Dress::Leather { 0.05 } else { 0.0 };
            out.push(layer.relief(0.12, move |p| cloth(p) - if (p[2] * 3.0).sin().abs() < 0.12 { seams } else { 0.0 }));
            out.push(skirt.relief(0.3, folds(o, UP, 10.0, 0.28, -z_waist, z_waist - hem)));
            if who.dress == Dress::Gi {
                let lapel = [rig.at(-2.4, -2.0, 21.0), rig.at(0.0, -2.35, 17.2), rig.at(1.3, -2.3, 14.6)];
                out.push(tube_by(&lapel, 5, |_| 0.38 * g));
            }
            if who.dress == Dress::Leather {
                let line = [rig.at(-3.4, -1.7, 21.2), rig.at(-0.4, -2.45, 17.5), rig.at(2.6, -2.05, 13.6)];
                let buckle = block(rig.at(-0.4, -2.55, 17.5), v(0.45, 0.22, 0.4), 0.08);
                out.push(join(vec![tube_by(&line, 5, |_| 0.36 * g), buckle], 0.0));
                out.extend(arms.iter().map(|a| shoulder_plates(rig, a)));
            }
        }
        Dress::Robe | Dress::Gown => {
            let layer = core.clone().grown(0.28).and(slab(z_waist - 1.0, z_neck + 0.05));
            out.push(layer.relief(0.1, folds(o, UP, 10.0, 0.1, -z_neck, 6.0)));
            // no hollow below: the hem stands on the base, which would close it
            let skirt = frustum(y(0.1, 0.0), y(0.1, z_waist + 0.6), 4.7 * g, 2.95 * g);
            let skirt = skirt.bent(1.0, |p| v(p[0], p[1] / 0.82, p[2]));
            out.push(skirt.relief(0.42, folds(o, UP, 11.0, 0.42, -z_waist, z_waist)));
            if who.dress == Dress::Robe {
                let lapel = |s: f64| [rig.at(s * 1.6, -1.7, 21.9), rig.at(s * 0.9, -2.45, 18.5), rig.at(s * 0.2, -2.5, 15.6)];
                out.extend(SIDES.map(|s| tube_by(&lapel(s), 4, |_| 0.32 * g)));
                out.push(torus(rig.at(0.0, 0.35, 22.2), 1.5 * g, 0.38 * g, UP)); // collar
            }
        }
        Dress::Loincloth => {
            for s in [-1.0, 1.0] {
                let flap = block(rig.at(0.0, s * 2.05, 10.2), v(1.6 * g, 0.22, 2.4 * h), 0.1);
                out.push(flap.relief(0.2, folds(V3::default(), UP, 5.0, 0.2, -12.6 * h, 5.0 * h)));
            }
        }
    }
    out.extend(belt(rig, core));
    if who.apron {
        let cloth = block(rig.at(0.0, -2.4, 12.0), v(2.3 * g, 0.2, 5.4 * h), 0.12);
        out.push(cloth.relief(0.15, folds(V3::default(), UP, 6.0, 0.15, -17.0 * h, 11.0 * h)));
    }
    if who.tabard != Tabard::None {
        out.extend([-1.0, 1.0].into_iter().flat_map(|s| tabard(rig, core, s)));
    }
    if who.necklace {
        out.push(tube_by(&[rig.at(-1.6, -1.8, 21.4), rig.at(0.0, -2.45, 19.6), rig.at(1.6, -1.8, 21.4)], 6, |_| 0.24));
        out.push(ellipsoid(rig.at(0.0, -2.55, 19.4), v(0.45, 0.25, 0.55)));
    }
    if let Some(height) = who.symbol {
        let over = if who.tabard == Tabard::None { 0.0 } else { 0.35 };
        let front = -2.45 * g - if armored { 0.75 } else { 0.35 } - over;
        let c = v(0.0, front - 0.3, height * h);
        out.push(holy_symbol(cfg, 1.05, 0.0).moved(c));
        let top = c + v(0.0, 0.0, 1.05 + 0.45);
        for s in SIDES {
            // links of the chain, every other one on edge
            let line = rig.at(s * 1.55, -1.2, 22.0) + v(0.0, front * 0.15, 0.0) - top;
            let n = ((line.len() / 0.62) as usize).max(3);
            for i in 1..=n {
                let axis = if i % 2 == 1 { line } else { line.cross(v(0.0, 1.0, 0.0)) };
                out.push(torus(top + line * (i as f64 / n as f64), 0.38, least(cfg, 0.3, 0.3), axis));
            }
        }
    }
    if who.quiver {
        out.extend(quiver(rig));
    }
    if who.backpack {
        let (a, b) = (rig.at(-2.5, 2.9, 20.3), rig.at(2.5, 2.9, 20.3));
        let zr = a[2];
        out.push(block(rig.at(0.0, 2.95, 17.0), v(2.3 * g, 1.1 * g, 2.8 * h), 0.4));
        out.push(capsule(a, b, 1.0, 1.0).relief(0.08, move |p| 0.08 * ((p[2] - zr).atan2(p[1]) * 3.0).sin().abs()));
        let strap = |s: f64| [rig.at(s * 1.4, 2.2, 21.5), rig.at(s * 1.6, -1.6, 20.5), rig.at(s * 1.9, -1.3, 15.0)];
        out.extend(SIDES.map(|s| tube_by(&strap(s), 4, |_| 0.25)));
    }
    out
}

/// Belt with a buckle, the ends of a tied belt, pouches.
fn belt(rig: &Rig, core: &Node) -> Vec<Node> {
    let (who, g) = (rig.who, rig.g);
    let armored = who.dress.armored();
    let zb = rig.pelvis[2] * rig.h + 0.15;
    let mut out = vec![core.clone().grown(if armored { 0.65 } else { 0.5 }).and(slab(zb - 0.5, zb + 0.5))];
    let y = -2.25 * g - if armored { 0.45 } else { 0.25 };
    let hole = block(v(0.0, y - 0.4, zb), v(0.38, 0.4, 0.28), 0.0);
    let buckle = block(v(0.0, y - 0.12, zb), v(0.6, 0.18, 0.5), 0.1).minus(vec![hole], 0.0);
    out.push(join(vec![buckle, block(v(0.05, y - 0.1, zb), v(0.08, 0.15, 0.3), 0.0)], 0.0));
    if who.dress == Dress::Gi {
        for s in SIDES {
            let end = [v(0.0, y, zb), v(s * 0.6, y - 0.3, zb - 1.2), v(s * 0.8, y - 0.2, zb - 2.6)];
            out.push(tube_by(&end, 4, |_| 0.3));
        }
    }
    let sides: &[f64] = match who.dress {
        _ if who.pouches => &SIDES,
        Dress::Mail | Dress::ScaleMail | Dress::Leather => &[1.0],
        _ => &[],
    };
    for s in sides {
        let c = v(s * 2.35 * g, -1.45 * g, zb - 0.9);
        let bag = block(c, v(0.62, 0.38, 0.62), 0.25);
        let flap = bag.clone().grown(0.1).and(plane(c + v(0.0, 0.0, 0.15), -UP));
        out.extend([bag, flap, sphere(c + v(0.0, -0.5, 0.1), 0.15)]);
    }
    out
}

fn quiver(rig: &Rig) -> Vec<Node> {
    let r = least(rig.cfg, 0.3, 0.3);
    let (a, b) = (rig.at(2.2, 2.6, 10.5), rig.at(-1.5, 2.9, 22.5));
    let hollow = capsule(b - (b - a) * 0.08, b + (b - a) * 0.2, 0.42, 0.42);
    let bands = |p: V3| if (p[2] * 2.2).sin().abs() < 0.15 { 0.08 } else { 0.0 };
    let mut out = vec![capsule(a, b, 1.0, 1.05).minus(vec![hollow], 0.0).relief(0.08, bands)];
    let vane = [[-0.4, 0.0], [0.4, 0.0], [0.15, 1.2], [-0.15, 1.2]];
    for x in [-0.45, 0.15, 0.6] {
        let end = b + v(x - 0.35, 0.15, 1.6);
        out.push(capsule(b + v(x, 0.05, -1.0), end, r, r));
        let t = 2.0 * least(rig.cfg, 0.32, 0.3);
        out.push(prism(&vane, t, axes(v(1.0, 0.0, 0.0)), end - v(-0.15, 0.0, 0.6), 0.0));
    }
    let strap = [rig.at(-3.0, -1.6, 21.0), rig.at(0.0, -2.4, 17.0), rig.at(2.8, -1.7, 12.0)];
    out.push(tube_by(&strap, 5, |_| 0.3 * rig.g));
    out
}

/// Shoulder guard: one piece of leather, or three plates with rivets.
fn shoulder_plates(rig: &Rig, a: &Arm) -> Node {
    let (cfg, g, s) = (rig.cfg, rig.g, a.side);
    let c = a.shoulder + v(s * 0.15, 0.0, 0.35);
    let steel = rig.who.dress.armored();
    let lame = |i: i32| {
        let i = f64::from(i);
        let c = c + v(s * 0.25 * i, 0.0, -0.62 * i);
        ellipsoid(c, v(2.05 - 0.12 * i, 1.95, 1.4) * g).and(plane(c - v(0.0, 0.0, 0.25), -UP)).grown(-0.04)
    };
    let mut p: Vec<Node> = (0..if steel { 3 } else { 1 }).map(lame).collect();
    if steel {
        p.extend([-0.9, 0.0, 0.9].map(|y| rivet(cfg, c + v(s * 1.55 * g, y, -0.05), 0.15)));
        if rig.who.bolts {
            let r = axes_to(v(s, 0.0, 0.55), v(0.0, -1.0, 0.0));
            let outline = bolt(2.4, 1.6, 0.0, 0.0).map(|q| q.map(|x| x * 0.55));
            let at = c + v(s * 1.45 * g, -0.45, -0.25);
            p.push(prism(&outline, 1.2, M3([r.0[1], r.0[2], r.0[0]]), at, 0.05));
        }
    }
    join(p, 0.0)
}

/// Panel of a tabard in front (s = -1) or behind, and its part on the chest.
fn tabard(rig: &Rig, core: &Node, s: f64) -> [Node; 2] {
    let (g, h, up) = (rig.g, rig.h, rig.who.updraft);
    let (top, hem) = (rig.neck[0][2] * h - 0.6, 6.2 * h);
    let z_hip = rig.pelvis[2] * h;
    let front = -2.45 * g - if rig.who.dress.armored() { 0.4 } else { 0.15 };
    let y0 = if s < 0.0 { front } else { 2.2 * g + 0.4 };
    let window = block(v(0.0, s * 4.0, (top + z_hip) / 2.0), v(1.55 * g, 8.1 - y0.abs(), (top - z_hip) / 2.0), 0.0);
    let mut chest = core.clone().grown(0.72).and(window).and(plane(v(0.0, 0.3 * s, 0.0), v(0.0, -s, 0.0)));

    let l = z_hip - hem;
    let down = move |p: V3| ((z_hip - p[2]) / l).clamp(0.0, 1.0);
    let t = least(rig.cfg, 0.32, 0.32);
    let sheet = block(v(0.0, y0, (z_hip + hem) / 2.0), v(1.45 * g, t, l / 2.0 + 0.3), 0.1);
    let mut p = vec![sheet.relief(0.15, move |p| 0.15 * (p[0] * 2.6 + 0.5).sin() * down(p))];
    // border of small clouds
    let puff = |x: f64, z: f64, a: f64, b: f64, r: f64, round: f64| cylinder(v(x, a, z), v(x, b, z), r, round);
    p.extend(linspace(-1.1 * g, 1.1 * g, 5).map(|x| puff(x, hem + 0.2, y0 - 0.2, y0 + 0.2, 0.48, 0.08)));
    for x in SIDES.map(|q| q * 1.35 * g) {
        p.extend(linspace(hem + 1.0, z_hip - 0.6, 5).map(|z| puff(x, z, y0 + 0.32 * s, y0, 0.32, 0.06)));
    }
    let mut panel = join(p, 0.15);
    if s < 0.0 && rig.who.tabard == Tabard::Storm {
        let mut p = vec![panel, plate(&bolt(4.6 * h, 2.2 * g, -0.1, hem + 1.3), 0.3, y0 - 0.2, 0.06)];
        let cloud = [(-0.6, 1.2, 0.5), (0.1, 1.0, 0.6), (0.75, 1.25, 0.45)];
        p.extend(cloud.map(|(x, z, r)| puff(x, hem + z, y0 - 0.28, y0, r, 0.06)));
        panel = join(p, 0.05);
        let mark = plate(&bolt(3.2, 1.8, -0.1, rig.chest[2] * h - 1.8), 0.9, front - 0.3, 0.06);
        chest = join(vec![chest, mark], 0.0);
    }
    let panel = panel.bent(0.6 + 2.5 * up, move |p| {
        let q = down(p).powi(2);
        p - v(0.0, s * (0.55 + up * 1.8) * q, -up * 1.2 * q)
    });
    [chest, panel]
}

/// Cloak over the back, with collar, clasps and shoulders.
pub fn cloak(rig: &Rig) -> Vec<Node> {
    let (cfg, g, wind, up) = (rig.cfg, rig.g, rig.who.wind, rig.who.updraft);
    let top = rig.neck[0][2] * rig.h - 0.3;
    let hem = 1.0 + 3.0 * up;
    let t = least(cfg, 0.36, 0.33) * cfg.pick(1.0, 1.15); // the folds thin the sheet
    let (r_top, r_hem) = (3.3 * g, 5.4 * g + 1.2 * up);
    let y = |z: f64| v(0.0, 0.5, z);
    let inside = frustum(y(hem - 0.5), y(top - 0.6), r_hem - 2.0 * t, r_top - 2.0 * t - 0.3);
    let sheet = frustum(y(hem), y(top), r_hem, r_top)
        .minus(vec![inside], 0.0)
        .and(plane(v(0.0, 0.9 * g, 0.0), v(0.0, -1.0, 0.0))); // the back half, its edges behind the arms
    let l = top - hem;
    let fold = blown_folds(y(0.0), UP, 7.0, 0.95, -top, l, 0.03 * wind);
    let mut sheet = sheet.bent(wind.abs() + 1.0 + 2.0 * up, move |p| {
        let s = ((top - p[2]) / l).clamp(0.0, 1.0).powi(2);
        let q = p + v(wind * s, 0.6 * up * s, 0.0);
        let out = v(q[0], q[1] - 0.5, 0.0);
        q - out * (fold(q) / (out.len() + 1e-9))
    });
    if cfg.fdm {
        // Near its axis the bent field comes close to 0, and the growth on FDM would leave specks between the legs (#508).
        let slack = wind.abs() + 2.0 * up;
        let free = |r: f64| (0.5 * (r - 2.0 * t - 0.3) - slack).max(0.05);
        sheet = sheet.minus(vec![frustum(y(hem - 1.0), y(top + 1.0), free(r_hem), free(r_top))], 0.0);
    }
    let back = plane(rig.at(0.0, -0.4, 0.0), v(0.0, -1.0, 0.0));
    let mut out = vec![
        sheet.and(block(V3::default(), v(12.0, 12.0, 40.0), 0.0)),
        torus(rig.at(0.0, 0.6, 22.2), 1.75 * g, 0.55 * g, UP).and(back), // collar
    ];
    out.extend(SIDES.map(|s| cylinder(rig.at(s * 1.75, -1.25, 21.6), rig.at(s * 1.75, -1.55, 21.6), 0.48, 0.1)));
    out.extend(SIDES.map(|s| ellipsoid(rig.at(s * 3.3, 0.4, 21.6), v(1.9, 2.0, 1.3) * g).and(plane(rig.at(0.0, 0.0, 21.0), -UP))));
    out
}

/// Sleeve, and the gauntlet or bracer, of one arm.
pub fn sleeves(rig: &Rig, a: &Arm) -> Vec<Node> {
    let who = rig.who;
    let g = rig.g * who.arm_bulk;
    let f = a.fore;
    match who.dress {
        Dress::Loincloth => Vec::new(),
        Dress::Mail | Dress::ScaleMail => {
            let sleeve = capsule(a.shoulder, a.elbow.lerp(a.shoulder, 0.05), 1.5 * g, 1.12 * g);
            let w = a.wrist - f * 0.15;
            let glove = capsule(w - f * (1.6 * rig.g), w, 1.08 * g, 1.22 * g);
            vec![
                sleeve.relief(0.16, quilt(a.shoulder, a.elbow - a.shoulder, 1.2, 0.9, 0.15)),
                join(vec![glove, torus(w, 1.15 * g, 0.2, f)], 0.08),
            ]
        }
        Dress::Robe => {
            let g = rig.g;
            let hollow = capsule(a.wrist - f * 1.4, a.wrist + f * 0.2, 0.6 * g, 0.95 * g);
            let bell = capsule(a.elbow.lerp(a.shoulder, 0.1), a.wrist - f * 0.5, 1.25 * g, 1.65 * g).minus(vec![hollow], 0.0);
            vec![
                capsule(a.shoulder, a.elbow, 1.5 * g, 1.25 * g),
                bell.relief(0.15, folds(a.elbow, -f, 6.0, 0.15, 0.0, 4.0)),
            ]
        }
        _ => {
            let leather = who.dress == Dress::Leather;
            let end = if leather { a.elbow } else { a.elbow.lerp(a.wrist, 0.1) };
            let mut p = vec![capsule(a.shoulder, end, 1.5 * g, 1.15 * g), torus(end, 1.12 * g, 0.26, f)];
            if leather {
                let bracer = capsule(a.wrist - f * (1.9 * rig.g), a.wrist - f * 0.25, 0.98 * g, 0.86 * g);
                p.push(bracer.relief(0.06, |p| if (p[2] * 5.0).sin().abs() < 0.2 { 0.06 } else { 0.0 }));
            }
            p
        }
    }
}

/// Greave and knee plate.
pub fn armor(rig: &Rig, l: &Leg) -> [Node; 4] {
    let g = rig.g;
    let (k, a) = (l.knee, l.ankle);
    let y = |y: f64, z: f64| v(0.0, y, z);
    let front = |c: V3| plane(c, y(1.0, 0.0));
    [
        capsule(k.lerp(a, 0.08), a.lerp(k, 0.22), 1.32 * g, 1.1 * g).and(front(k + y(0.25, 0.0))),
        capsule(k.lerp(a, 0.12) - y(1.25 * g, 0.0), a.lerp(k, 0.3) - y(1.05 * g, 0.0), 0.24, 0.2),
        sphere(k + y(-0.45, 0.1), g).and(front(k)),
        rivet(rig.cfg, k + y(-1.4 * g, 0.1), 0.15),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cloth above the torn line stays; the cut once took that part and left a loose ring (#2145).
    #[test]
    fn torn_skirt_keeps_its_upper_part() {
        let skirt = torn(frustum(v(0.0, 0.0, 8.0), v(0.0, 0.0, 13.0), 3.5, 3.0), 8.0);
        for a in linspace(0.0, 6.0, 13) {
            let at = |z: f64| skirt.at(v(2.5 * a.cos(), 2.5 * a.sin(), z));
            assert!(at(9.4) < 0.0 && at(12.5) < 0.0, "cloth missing at {a}");
            assert!(at(7.9) > 0.0, "cloth below the hem at {a}");
        }
    }
}
