//! People of the baseline figures (`dnd-minis/src/humanoid.py`): posed skeleton, body, hands and what they hold, as `Node`s.
//! Clothes are in `humanoid_dress.rs`, heads in `humanoid_head.rs`, weapons and tools in `held.rs`.
//!
//! Feet at z = 0, front toward -Y, the right hand at -X. The pose is set in the measures of a human; the factors of the race
//! (w, w, h) then move the joints, and the parts are built round them.
use super::baseline::{SIDES, without_base};
use super::held::{self, Blade};
use super::humanoid_dress::{armor, cloak, clothes, sleeves};
use super::humanoid_head::head;
use super::node::*;
use super::relief::{FRONT, fur, scales, spots};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Human,
    Orc,
    Goblin,
    Cat,
    Dragon,
    Bear,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ears {
    None,
    Human,
    /// The point of the left ear.
    Pointed(V3),
    Goblin,
    Cat,
    Bear,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tail {
    None,
    Cat,
    Devil,
    Lizard,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Skin {
    Smooth,
    Fur,
    Scales,
}

pub struct Race {
    /// Factors on breadth, height and head.
    pub build: [f64; 3],
    pub face: Face,
    pub ears: Ears,
    pub tail: Tail,
    pub skin: Skin,
}

impl Race {
    const fn new(build: [f64; 3], face: Face, ears: Ears) -> Race {
        Race { build, face, ears, tail: Tail::None, skin: Skin::Smooth }
    }

    pub const HUMAN: Race = Race::new([1.0; 3], Face::Human, Ears::Human);
    pub const CHILD: Race = Race::new([0.8, 0.6, 0.92], Face::Human, Ears::Human);
    pub const ELF: Race = Race::new([0.92, 1.05, 0.95], Face::Human, Ears::Pointed(v(4.9, 1.3, 1.3)));
    pub const HALF_ELF: Race = Race::new([0.96, 1.02, 0.97], Face::Human, Ears::Pointed(v(4.0, 0.9, 0.9)));
    pub const DWARF: Race = Race::new([1.22, 0.7, 1.02], Face::Human, Ears::Human);
    pub const HALFLING: Race = Race::new([0.92, 0.64, 0.92], Face::Human, Ears::Human);
    pub const GNOME: Race = Race::new([0.86, 0.58, 0.98], Face::Human, Ears::Pointed(v(4.3, 1.0, 0.6)));
    pub const HALF_ORC: Race = Race::new([1.15, 1.05, 1.04], Face::Orc, SMALL_POINT);
    pub const ORC: Race = Race::new([1.22, 1.08, 1.06], Face::Orc, SMALL_POINT);
    pub const TIEFLING: Race = Race { tail: Tail::Devil, ..Race::new([0.96, 1.02, 0.97], Face::Human, SMALL_POINT) };
    pub const DRAGONBORN: Race =
        Race { tail: Tail::Lizard, skin: Skin::Scales, ..Race::new([1.15, 1.08, 1.0], Face::Dragon, Ears::None) };
    pub const KOBOLD: Race =
        Race { tail: Tail::Lizard, skin: Skin::Scales, ..Race::new([0.78, 0.55, 0.92], Face::Dragon, Ears::None) };
    pub const TABAXI: Race = Race { tail: Tail::Cat, skin: Skin::Fur, ..Race::new([0.95, 1.04, 0.98], Face::Cat, Ears::Cat) };
    pub const GOBLIN: Race = Race::new([0.8, 0.58, 1.02], Face::Goblin, Ears::Goblin);
    pub const BUGBEAR: Race = Race { skin: Skin::Fur, ..Race::new([1.3, 1.18, 1.12], Face::Bear, Ears::Bear) };
}

const SMALL_POINT: Ears = Ears::Pointed(v(3.8, 0.9, 0.7));

/// Angles of an arm in degrees: flexion, abduction, elbow, twist.
pub type Pose = [f64; 4];

pub const DOWN: Pose = [-7.0, 7.0, 21.0, 0.0];
pub const FORWARD: Pose = [0.0, 3.0, 78.0, 5.0];
pub const FORWARD_LOW: Pose = [-5.0, -2.0, 60.0, 13.0];
pub const UPWARD: Pose = [160.0, 20.0, 30.0, 0.0];
pub const CHEST: Pose = [-19.0, -40.0, 111.0, 5.0];
pub const HIP: Pose = [-22.0, 55.0, 88.0, -63.0];
pub const OUTWARD: Pose = [25.0, 42.0, 100.0, -15.0];
/// Holding a staff that stands on the ground.
pub const STAFF: Pose = [-40.0, 16.0, 116.0, 11.0];
/// Both hands at one weapon in front of the chest.
pub const TWO_HANDED: Pose = [-6.0, -37.0, 85.0, 17.0];

/// What a hand holds.
#[derive(Clone, Copy, PartialEq)]
pub enum Held {
    /// Nothing, the hand hangs open.
    Open,
    /// Nothing, the hand is a fist.
    Fist,
    Weapon(Blade),
    Scimitar,
    Warhammer,
    SmithHammer,
    Mace,
    Axe,
    GreatAxe,
    GreatClub,
    Sickle,
    Bow,
    Crossbow,
    Orb,
    Wand,
    Torch,
    Lantern,
    Tankard,
    Purse,
    Basket,
    Tray,
    // standing on the ground
    Staff,
    Crook,
    DruidStaff,
    Spear,
    Halberd,
    Pitchfork,
    // not in the axes of the hand
    RoundShield,
    HeaterShield,
    StormShield,
    HolySymbol,
    /// A bolt of this height over the open hand.
    Lightning(f64),
    Book,
    Lute,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Dress {
    Tunic,
    Leather,
    Rags,
    Gi,
    Loincloth,
    Robe,
    Gown,
    Mail,
    ScaleMail,
}

impl Dress {
    pub fn armored(self) -> bool {
        matches!(self, Dress::Mail | Dress::ScaleMail)
    }
    /// Whether it falls to the ground.
    pub fn long(self) -> bool {
        matches!(self, Dress::Robe | Dress::Gown)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Hat {
    None,
    Helm,
    ClosedHelm,
    Hood,
    /// A hood with a hanging point.
    Cowl,
    Wizard,
    Straw,
    Cap,
    Bandana,
    Kerchief,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Hair {
    None,
    Short,
    Long,
    Wild,
    Bun,
    Plaits,
    Mohawk,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Beard {
    None,
    Short,
    Long,
    Plaits,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tabard {
    None,
    Plain,
    /// With a cloud and a bolt.
    Storm,
}

pub struct Person {
    pub race: Race,
    /// Further factor on the breadth and the height of the race.
    pub size: f64,
    pub dress: Dress,
    pub hat: Hat,
    pub hair: Hair,
    pub beard: Beard,
    /// Pose of the right and of the left arm.
    pub arms: [Pose; 2],
    /// What the right and the left hand hold.
    pub held: [Held; 2],
    /// Direction of what the right hand holds, if not the one that follows from the arm.
    pub aim: Option<V3>,
    pub arm_bulk: f64,
    /// The side of the leg that carries the weight.
    pub weight: f64,
    pub stance: f64,
    pub stride: f64,
    /// How far the back is bent.
    pub hunch: f64,
    pub barefoot: bool,
    /// Claws at the toes of the boots.
    pub toe_claws: bool,
    pub belly: bool,
    pub bust: bool,
    /// Uneven dead skin.
    pub rotten: bool,
    pub fur: f64,
    pub head_forward: f64,
    pub head_tilt: f64,
    pub head_turn: f64,
    pub mouth_open: bool,
    /// Horns of a tiefling.
    pub horns: bool,
    pub mask: bool,
    pub helm_crest: bool,
    pub helm_horns: bool,
    pub cloak: bool,
    /// Sideways sweep of the cloak at its hem (mm), and how much the air lifts the clothes.
    pub wind: f64,
    pub updraft: f64,
    pub tabard: Tabard,
    /// Bolts on the shoulder plates.
    pub bolts: bool,
    pub apron: bool,
    pub pouches: bool,
    pub necklace: bool,
    /// Height of a medallion on the chest.
    pub symbol: Option<f64>,
    pub quiver: bool,
    pub backpack: bool,
}

impl Person {
    pub const PLAIN: Person = Person {
        race: Race::HUMAN,
        size: 1.0,
        dress: Dress::Tunic,
        hat: Hat::None,
        hair: Hair::Short,
        beard: Beard::None,
        arms: [DOWN; 2],
        held: [Held::Open; 2],
        aim: None,
        arm_bulk: 1.0,
        weight: -1.0,
        stance: 1.0,
        stride: 0.0,
        hunch: 0.0,
        barefoot: false,
        toe_claws: false,
        belly: false,
        bust: false,
        rotten: false,
        fur: 1.0,
        head_forward: 0.0,
        head_tilt: 0.0,
        head_turn: 0.0,
        mouth_open: false,
        horns: false,
        mask: false,
        helm_crest: false,
        helm_horns: false,
        cloak: false,
        wind: 0.0,
        updraft: 0.0,
        tabard: Tabard::None,
        bolts: false,
        apron: false,
        pouches: false,
        necklace: false,
        symbol: None,
        quiver: false,
        backpack: false,
    };
}

/// Radius of a thin part: at least 0.5 mm on FDM, else at least m.
pub fn least(cfg: &Cfg, r: f64, m: f64) -> f64 {
    r.max(cfg.pick(m, 0.5))
}

fn bump(t: f64, at: f64, width: f64) -> f64 {
    (-((t - at) / width).powi(2)).exp()
}

pub struct Arm {
    pub side: f64,
    pub shoulder: V3,
    pub elbow: V3,
    pub wrist: V3,
    pub hand: V3,
    /// Directions of the forearm and of the held thing.
    pub fore: V3,
    pub grip: V3,
}

pub struct Leg {
    pub side: f64,
    pub hip: V3,
    pub knee: V3,
    pub ankle: V3,
}

/// The joints of a person. `g` and `h` are the factors on breadth and height.
pub struct Rig<'a> {
    pub cfg: &'a Cfg,
    pub who: &'a Person,
    pub g: f64,
    pub h: f64,
    // before the factors
    pub pelvis: V3,
    pub waist: V3,
    pub chest: V3,
    pub neck: [V3; 2],
}

/// Knee of a leg from a to c that bends toward -Y.
fn knee(a: V3, c: V3, l1: f64, l2: f64) -> V3 {
    let d = c - a;
    let l = d.len().min(l1 + l2 - 1e-3);
    let x = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
    a + d.unit() * x + v(0.0, -1.0, 0.05).perp(d.unit()) * (l1 * l1 - x * x).max(0.0).sqrt()
}

impl<'a> Rig<'a> {
    fn new(cfg: &'a Cfg, who: &'a Person) -> Rig<'a> {
        let [w, h, _] = who.race.build;
        let shift = 0.35 * who.weight;
        Rig {
            cfg,
            who,
            g: w * who.size,
            h: h * who.size * 1.06,
            pelvis: v(shift, 0.0, 12.9),
            waist: v(shift * 0.6, 0.05, 15.6),
            chest: v(shift * 0.2, 0.15, 19.4),
            neck: [v(0.0, 0.35, 22.3), v(0.0, 0.25, 24.1)],
        }
    }

    /// A place or a size with the factors of the race.
    pub fn w(&self, p: V3) -> V3 {
        p.zip(v(self.g, self.g, self.h), |a, b| a * b)
    }
    pub fn at(&self, x: f64, y: f64, z: f64) -> V3 {
        self.w(v(x, y, z))
    }
    fn ell(&self, c: V3, r: V3) -> Node {
        ellipsoid(self.w(c), self.w(r))
    }

    fn arm(&self, s: f64) -> Arm {
        let side = usize::from(s > 0.0);
        let [flex, abd, elbow, twist] = self.who.arms[side];
        let up = turn(v(1.0, 0.0, 0.0), -flex) * turn(v(0.0, 1.0, 0.0), -s * abd);
        let u = up * -UP;
        let hinge = u.cross(turn(u, -s * twist) * (up * v(0.0, -1.0, 0.0))).unit();
        let f = turn(hinge, elbow) * u;
        let a = v(s * 3.85, 0.3, 21.2 - 0.22 * self.who.weight * s);
        let e = a + u * 5.3;
        let [shoulder, el, wrist] = [a, e, e + f * 4.7].map(|p| self.w(p));
        let fore = (wrist - el).unit();
        let thumb = turn(hinge, 90.0) * f;
        let grip = match (self.who.held[side], self.who.aim) {
            (Held::Staff | Held::Crook | Held::DruidStaff | Held::Spear | Held::Halberd | Held::Pitchfork, _) => UP,
            (_, Some(d)) if s < 0.0 => d.unit(),
            // things are held a little more upright than the thumb
            _ => (self.w(thumb).unit() + v(0.0, 0.0, 0.6)).unit(),
        };
        Arm { side: s, shoulder, elbow: el, wrist, hand: wrist + fore * (0.85 * self.g), fore, grip }
    }

    fn leg(&self, s: f64) -> Leg {
        let who = self.who;
        let free = f64::from(u8::from(s != who.weight));
        let hip = v(s * 1.6 + 0.35 * who.weight, 0.05, 12.4 + 0.3 * who.weight * s);
        let ankle = v(s * (1.75 * who.stance + 0.35 * free), -s * who.stride / 2.0 - 0.5 * free, 1.45);
        let [hip, knee, ankle] = [hip, knee(hip, ankle, 6.0, 5.4), ankle].map(|p| self.w(p));
        Leg { side: s, hip, knee, ankle }
    }

    fn torso(&self) -> Node {
        let g = self.g;
        let mut p = vec![
            self.ell(self.pelvis + v(0.0, 0.05, 0.0), v(2.95, 2.0, 1.9)),
            self.ell(self.waist, v(2.7, 1.85, 2.0)),
            self.ell(self.chest, v(3.45, 2.2, 2.6)),
            self.ell(self.chest + v(0.0, 0.9, 1.9), v(3.0, 1.35, 1.25)), // upper back
        ];
        p.extend(SIDES.map(|s| self.ell(self.chest + v(s * 1.45, -1.55, 0.7), v(1.55, 0.8, 1.15))));
        p.extend(SIDES.map(|s| self.ell(self.pelvis + v(s * 1.2, 1.25, -0.5), v(1.45, 1.15, 1.5))));
        p.push(capsule(self.w(self.neck[0]), self.w(self.neck[1]), 1.25 * g, 1.05 * g));
        if self.who.belly {
            p.push(self.ell(self.waist + v(0.0, -0.9, 0.3), v(3.3, 2.8, 3.0)));
        }
        if self.who.bust {
            p.extend(SIDES.map(|s| self.ell(self.chest + v(s * 1.15, -1.65, -0.2), v(1.25, 1.05, 1.1))));
        }
        join(p, 1.1 * g)
    }

    fn arm_flesh(&self, a: &Arm) -> Node {
        let g = self.g * self.who.arm_bulk;
        let mid = |a: V3, b: V3| (a + b) / 2.0;
        let upper =
            tube_by(&[a.shoulder, mid(a.shoulder, a.elbow), a.elbow], 5, |t| g * (1.38 - 0.55 * t + 0.25 * bump(t, 0.62, 0.16)));
        let fore = tube_by(&[a.elbow, mid(a.elbow, a.wrist), a.wrist], 5, |t| g * (0.92 + 0.22 * bump(t, 0.3, 0.2) - 0.25 * t));
        let along = a.elbow - a.shoulder;
        let c = a.shoulder + along * 0.18 + v(a.side * 0.35 * g, 0.0, 0.2);
        join(vec![upper, fore, ellipsoid_on(c, v(1.25, 1.35, 1.6) * g, axes(along))], 0.45 * g)
    }

    fn leg_flesh(&self, l: &Leg) -> Node {
        let g = self.g;
        let (hip, kn, ank) = (l.hip, l.knee, l.ankle);
        let thigh = tube_by(&[hip, (hip + kn) / 2.0, kn], 5, |t| g * (1.75 - 0.6 * t));
        let shin = tube_by(&[kn, (kn + ank) / 2.0, ank], 5, |t| g * (1.08 + 0.18 * bump(t, 0.3, 0.18) - 0.33 * t));
        let calf = ellipsoid_on(kn.lerp(ank, 0.32) + v(0.0, 0.45 * g, 0.0), v(0.85, 0.85, 1.9) * g, axes(kn - ank));
        join(vec![thigh, shin, calf, sphere(kn - v(0.0, 0.6 * g, 0.0), 0.62 * g)], 0.4 * g)
    }

    fn foot(&self, l: &Leg) -> Node {
        let g = self.g;
        let low = self.h.min(1.0);
        let a = l.ankle.with_z(1.45 * low);
        let length = 2.3 * g;
        let toe = v(a[0] + l.side * 0.25 * g, a[1] - length, 0.55 * g);
        let heel = v(a[0], a[1] + 0.7 * g, 0.5 * g);
        if self.who.barefoot {
            let sole = capsule(heel + v(0.0, 0.0, 0.15), toe + v(0.0, 0.25, 0.05), 0.75 * g, 0.62 * g);
            let mut foot = vec![join(vec![sole, capsule(a, heel + v(0.0, -0.2, 0.3), 0.85 * g, 0.7 * g)], 0.3)];
            for (i, x) in [-0.48, -0.16, 0.16, 0.48].into_iter().enumerate() {
                let r = (0.3 - 0.03 * (i as f64 - 1.0).abs()) * g;
                foot.push(sphere(toe + v(x * g * 1.3, -0.15, -0.05), r));
            }
            return join(foot, 0.2 * g);
        }
        let sole = block_on(
            ((toe + heel) / 2.0).with_z(0.28 * g),
            v(1.05 * g, (length + 0.9 * g) / 2.0 + 0.1, 0.28 * g),
            turn(UP, (toe[0] - heel[0]).atan2(heel[1] - toe[1]).to_degrees()),
            0.2 * g,
        );
        let vamp = capsule(a + v(0.0, -0.1, -0.2), toe + v(0.0, 0.3 * g, 0.35 * g), 1.12 * g, 0.85 * g);
        let claws = self.who.toe_claws;
        // over claws the heel is high and the leg of the boot leans, as on an animal that walks on its toes
        let (heel, a) = if claws {
            let block = block(heel + v(0.0, 0.15, 0.45), v(0.8, 0.6, 0.85) * g, 0.25 * g);
            (block, a + v(0.0, 0.35 * g, 0.25))
        } else {
            (block(heel + v(0.0, 0.0, 0.1), v(0.85, 0.55, 0.5) * g, 0.2 * g), a)
        };
        let top = a + v(0.0, 0.05, 3.0 * low);
        let cuff = torus(top - v(0.0, 0.0, 0.1), 1.3 * g, 0.32 * g, UP);
        let mut p = vec![sole, vamp, heel, capsule(a, top, 1.2 * g, 1.28 * g), cuff];
        if claws {
            p.extend([-0.55, 0.0, 0.55].map(|x| {
                let b = toe + v(x, 0.35, 0.45) * g;
                let line = [b, b + v(0.0, -0.75 * g, -0.1), b + v(0.0, -1.15 * g, -0.42 * g)];
                tube(&line, &[0.32 * g, 0.24 * g, 0.1], 3)
            }));
        }
        join(p, 0.2 * g)
    }

    fn tail(&self) -> Vec<Node> {
        let g = self.g;
        let line = |p: &[V3]| -> Vec<V3> { p.iter().map(|&q| self.w(q)).collect() };
        match self.who.race.tail {
            Tail::None => Vec::new(),
            Tail::Cat => {
                let mut p = line(&[
                    v(0.0, 2.0, 12.4),
                    v(0.7, 4.1, 10.6),
                    v(2.5, 5.3, 6.4),
                    v(4.4, 4.0, 2.3),
                    v(4.9, 1.2, 0.85),
                    v(3.9, -1.3, 0.62),
                    v(2.2, -2.7, 0.62),
                ]);
                for q in &mut p[4..] {
                    q[2] = (q[2] / self.h).max(0.55); // the end lies on the ground
                }
                let r = least(self.cfg, 0.75, 0.6);
                let tail = tube_by(&p, 6, |t| r * (1.2 - 0.25 * t) + 0.125 * (t * PI).sin());
                let (hair, spot) = (fur(-UP, 0.2, 0.4, 5), spots(1.0, 0.1, 31, 0.58));
                vec![tail.relief(0.3, move |p| hair(p) + spot(p))]
            }
            Tail::Devil => {
                let mut p = line(&[v(0.0, 1.9, 12.2), v(0.0, 4.4, 9.0), v(1.4, 6.4, 3.6), v(3.4, 6.2, 0.9)]);
                p[3][2] = 0.6;
                let spade = [[-0.8, 0.0], [0.0, 1.6], [0.8, 0.0], [0.0, -0.4]];
                vec![tube(&p, &[0.75, 0.6, 0.5, 0.42], 6), prism(&spade, 0.4, M3::ID, p[3] + v(0.8, 0.4, 0.0), 0.0)]
            }
            Tail::Lizard => {
                let mut p = line(&[v(0.0, 1.8, 12.0), v(0.0, 4.4, 8.0), v(0.8, 6.6, 3.0), v(2.4, 7.6, 0.9)]);
                p[3][2] = 0.6;
                let skin = scales(V3::default(), v(0.0, 1.0, -0.5), FRONT, 1.5, 0.8, 0.14);
                vec![tube(&p, &[1.6 * g, 1.25 * g, 0.85 * g, 0.42], 6).relief(0.14, skin)]
            }
        }
    }

    /// Ruff of fur round the neck.
    fn ruff(&self) -> Node {
        let g = self.g;
        let neck = (self.w(self.neck[0]) + self.w(self.neck[1])) / 2.0;
        let tuft = |i: i32| {
            let (sin, cos) = (f64::from(i) * 2.0 * PI / 14.0).sin_cos();
            let d = v(sin, -cos, 0.0);
            let b = neck + d * 1.05 * g;
            let tip = b + d * 0.9 * g + v(0.0, 0.0, -0.9 + 0.9 * self.who.updraft);
            tube(&[b, (b + tip) / 2.0 + d * 0.2, tip], &[0.62 * g, 0.42 * g, 0.12], 3)
        };
        join((0..14).map(tuft).collect(), 0.3).relief(0.2, fur(-UP, 0.18, 0.4, 8))
    }

    /// The hand of an arm with what it holds, if anything.
    fn hand_and_item(&self, a: &Arm) -> Vec<Node> {
        let (cfg, s) = (self.cfg, a.side);
        let furry = self.who.race.skin == Skin::Fur;
        let scale = (self.g * self.h / 1.06).sqrt().clamp(0.9, 1.35);
        let k = self.g * if self.who.race.ears == Ears::Cat { 1.15 } else { 1.0 };
        let hold = |grip: f64, claws: bool| hand_of(cfg, a, a.grip, Hold::Grip(grip), k, claws);
        let ground = (a.hand[2] - 0.25) / scale;
        let (item, grip) = match self.who.held[usize::from(s > 0.0)] {
            Held::Open => return vec![hand_of(cfg, a, a.grip, Hold::Open, self.g, furry)],
            Held::Fist => return vec![hand_of(cfg, a, a.grip, Hold::Grip(FIST), self.g, furry)],
            kind @ (Held::RoundShield | Held::HeaterShield | Held::StormShield) => {
                let shield = match kind {
                    Held::RoundShield => held::round_shield(cfg),
                    _ => held::heater_shield(cfg, kind == Held::StormShield),
                };
                return vec![self.shield(a, shield, scale.min(1.0)), hold(FIST, false)];
            }
            Held::HolySymbol => {
                let chain = 1.8;
                let c = a.hand + v(0.0, -0.4, -0.2 - (1.35 + 0.75 + chain));
                return vec![held::holy_symbol(cfg, 1.35, chain).moved(c), hold(0.15, false)];
            }
            Held::Lightning(height) => {
                let bolt = held::lightning(cfg, height).placed(axes(v(0.0, -0.15, 1.0)), a.hand + v(0.0, -0.2, 0.9));
                return vec![bolt, hand_of(cfg, a, v(s * 0.3, 0.0, 1.0).unit(), Hold::Spread, k, furry)];
            }
            Held::Book => return vec![held::book().moved(a.hand + v(-0.9 * s, -1.0, 0.6)), hold(0.35, false)],
            Held::Lute => {
                let lute = held::lute(cfg).placed(turn(v(0.0, 1.0, 0.0), 35.0), self.at(0.0, -3.6, 16.2));
                return vec![lute, hold(0.35, false)];
            }
            Held::Weapon(kind) => held::sword(cfg, kind),
            Held::Scimitar => held::scimitar(cfg),
            Held::Warhammer => held::warhammer(cfg),
            Held::SmithHammer => held::smith_hammer(cfg),
            Held::Mace => held::mace(cfg),
            Held::Axe => held::axe(cfg, false),
            Held::GreatAxe => held::axe(cfg, true),
            Held::GreatClub => held::great_club(),
            Held::Sickle => held::sickle(cfg),
            Held::Bow => held::bow(cfg),
            Held::Crossbow => held::crossbow(cfg),
            Held::Orb => held::orb(),
            Held::Wand => held::wand(),
            Held::Torch => held::torch(cfg),
            Held::Lantern => held::lantern(),
            Held::Tankard => held::tankard(),
            Held::Purse => held::purse(),
            Held::Basket => held::basket(cfg),
            Held::Tray => held::tray(cfg),
            Held::Staff => held::staff(cfg, ground),
            Held::Crook => held::crook(cfg, ground),
            Held::DruidStaff => held::druid_staff(ground),
            Held::Spear => held::spear(cfg, ground),
            Held::Halberd => held::halberd(cfg, ground),
            Held::Pitchfork => held::pitchfork(cfg, ground),
        };
        vec![item.scaled(scale).placed(axes_to(a.grip, a.fore), a.hand), hold(grip * scale, furry)]
    }

    /// A shield in front of the arm, with its handle and the strap round the forearm.
    fn shield(&self, a: &Arm, shield: Node, scale: f64) -> Node {
        let n = v(a.side * 0.15, -1.0, 0.0).unit();
        let c = a.hand + n * (1.55 * self.g + 0.5) + v(0.0, 0.0, 0.4);
        let back = c - n * (0.3 * scale);
        let m = (a.elbow + a.wrist) / 2.0;
        let r = 0.9 * self.g;
        let strap = vec![capsule(m, m + n * 0.4, r, r), capsule(m + n * 0.3, back + (m - a.hand) * 0.8, 0.45, 0.5)];
        let shield = shield.scaled(scale).placed(M3([UP.cross(n), -n, UP]), c);
        join(vec![shield, capsule(a.hand + n * 0.2, back, 0.5, 0.65), join(strap, 0.0)], 0.0)
    }
}

/// How a hand is closed.
enum Hold {
    /// Round a thing of this radius.
    Grip(f64),
    Open,
    /// Open with the fingers apart.
    Spread,
}

/// Radius of the hollow in an empty fist.
const FIST: f64 = 0.12;

/// Hand in its own axes: a grip runs along z through the origin, y goes from the wrist to the knuckles, x to the back of
/// the hand.
fn hand(cfg: &Cfg, hold: Hold, k: f64, claws: bool) -> Node {
    let rf = least(cfg, 0.3 * k, 0.3);
    let rows = [0.47, 0.16, -0.16, -0.47];
    let palm = v(0.33, 0.72, 0.66) * k;
    let mut p = Vec::new();
    if let Hold::Grip(rh) = hold {
        let px = rh + 0.36 * k;
        p.push(block(v(px, -0.45 * k, 0.0), palm, 0.25 * k));
        let rho = rh + rf;
        let round = |r: f64, a: f64, z: f64| v(r * a.cos(), r * a.sin(), z);
        for (z, len) in rows.map(|z| z * k).into_iter().zip([1.9, 2.1, 1.95, 1.55]) {
            let a0 = (0.25 * k).atan2(px);
            let sweep = (len * k / rho).min(4.4);
            let mut pts = vec![v(px + 0.05 * k, 0.35 * k, z)];
            pts.extend(linspace(0.15, 1.0, 5).map(|t| round(rho, a0 + sweep * t, z)));
            p.push(tube(&pts, &[1.08, 1.0, 0.95, 0.9, 0.85, 0.8].map(|r| r * rf), 3));
            p.push(sphere(pts[0], rf * 1.12)); // knuckle
        }
        // the thumb lies over the index finger
        let (rt, a1) = (rho + rf * 0.9, 0.2_f64.atan2(1.0));
        let thumb = [v(px - 0.05 * k, -0.65 * k, 0.62 * k), round(rt, a1, 0.78 * k), round(rt, a1 + 1.3, 0.62 * k)];
        p.push(tube(&thumb, &[1.25, 1.05, 0.9].map(|r| r * rf), 4));
    } else {
        let apart = if matches!(hold, Hold::Spread) { 0.28 } else { 0.08 };
        p.push(block(v(0.0, 0.2 * k, 0.0), palm, 0.25 * k));
        for (i, (z, len)) in rows.into_iter().zip([1.8, 2.0, 1.9, 1.5]).enumerate() {
            let fan = (i as f64 - 1.5) * apart;
            let base = v(0.0, 0.9, z) * k;
            let d = v(-0.25, fan.cos(), fan.sin()) * (len * k);
            let pts = [base, base + d * 0.5 + v(-0.15 * k, 0.0, 0.0), base + d + v(-0.45 * k, 0.0, 0.0)];
            p.push(tube(&pts, &[rf, rf * 0.9, rf * 0.75], 3));
            if claws {
                p.push(capsule(pts[2], pts[2] + v(-0.45, 0.25, 0.0) * k, rf * 0.65, 0.07));
            }
        }
        let b = v(0.1, -0.2, 0.65) * k;
        let thumb = [b, b + v(-0.2, 0.6, 0.6) * k, b + v(-0.4, 1.0, 0.9) * k];
        p.push(tube(&thumb, &[1.2, 1.0, 0.85].map(|r| r * rf), 3));
    }
    join(p, 0.12 * k)
}

/// The hand of an arm, with the axis of its grip along `z`.
fn hand_of(cfg: &Cfg, a: &Arm, z: V3, hold: Hold, k: f64, claws: bool) -> Node {
    let y = a.fore.perp(z);
    hand(cfg, hold, k, claws).placed(M3([y.cross(z) * -a.side, y, z]), a.hand)
}

/// The whole person in one solid.
pub fn person(cfg: &Cfg, who: &Person, large: bool) -> Result<Manifold> {
    let rig = Rig::new(cfg, who);
    let g = rig.g;
    let core = rig.torso();
    let arms = SIDES.map(|s| rig.arm(s));
    let legs = SIDES.map(|s| rig.leg(s));
    let mut flesh = vec![core.clone()];
    flesh.extend(arms.iter().map(|a| rig.arm_flesh(a)));
    for l in &legs {
        if !who.dress.long() {
            flesh.push(rig.leg_flesh(l));
        }
        flesh.push(rig.foot(l));
    }
    let mut body = join(flesh, 0.55 * g);
    match who.race.skin {
        Skin::Smooth => {}
        Skin::Fur => {
            let (hair, spot) = (fur(-UP, 0.22 * who.fur, 0.5, 3), spots(1.3, 0.1, 17, 0.6));
            body = body.relief(0.3, move |p| hair(p) + spot(p));
        }
        Skin::Scales => body = body.relief(0.3, scales(V3::default(), UP, FRONT, 3.0, 0.9, 0.15)),
    }
    if who.rotten {
        body = body.relief(0.3, |p| 0.18 * fractal(p * 0.9, 3, 13) - 0.06);
    }
    let mut p = vec![body];
    p.extend(clothes(&rig, &core, &arms));
    p.extend(arms.iter().flat_map(|a| sleeves(&rig, a)));
    if who.dress.armored() {
        p.extend(legs.iter().flat_map(|l| armor(&rig, l)));
    }
    if who.cloak {
        p.extend(cloak(&rig));
    }
    if who.race.skin == Skin::Fur {
        p.push(rig.ruff());
    }
    p.extend(rig.tail());
    p.extend(arms.iter().flat_map(|a| rig.hand_and_item(a)));

    let big = who.race.build[2] * 1.12;
    let place = rig.w(rig.neck[1]) + v(0.0, -who.head_forward, 1.7 * big);
    p.push(head(cfg, who).scaled(big).placed(rot(who.head_tilt, 0.0, who.head_turn), place));
    let mut all = join(p, 0.04);
    if who.hunch > 0.0 {
        let (bend, from) = (who.hunch / 120.0, 12.0 * rig.h);
        all = all.bent(who.hunch * 4.0, move |p| p + v(0.0, bend * (p[2] - from).max(0.0).powi(2), 0.0));
    }
    all.solid(cfg, voxel(cfg, large))
}

/// A person of Small or Medium size as a figure without its base.
pub fn figure(cfg: &Cfg, who: &Person) -> Result<Built> {
    without_base(person(cfg, who, false)?)
}

/// Voxel edge of the baseline figures.
pub fn voxel(cfg: &Cfg, large: bool) -> f64 {
    match (cfg.draft, large) {
        (true, false) => 0.22,
        (true, true) => 0.3,
        (false, false) => 0.085,
        (false, true) => 0.14,
    }
}
