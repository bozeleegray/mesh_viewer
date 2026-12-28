"""Hero state, proportion-independent stance solving and the race / class kit base classes.

Stances are written once per class in proportion-free units and solved for each race:
- `feet`: {side: (x, y)} ankle positions in units of s (x also times the race's span), relative to the
  world origin (the base centre); `crouch`: hip-to-ankle distance as a fraction of the full leg length.
- `hands`: {side: (x, y, z)} hand positions relative to that side's shoulder, in the chest frame, in units
  of s * arm_mul (a straight arm is 10.8 units long), so a stance keeps its gesture on every race.
- `pelvis_rot`, `chest_rot`, `head_rot`, `toe`, `knee_pole`, `elbow_pole`: as in `detailed.human`.
The pelvis height follows from the feet, the crouch and the race's leg length, so the crown lands where
the race's proportions put it (a dwarf's at about 23 mm, a halfling's at about 20 mm, a goliath's higher).
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import rot_matrix
from detailed.canine import _basis, _n
from detailed.human import boot_ops, fist_ops, solve_pose

BODY_DEFAULTS = {
    "scale": 1.0,        # overall size (1.0: a human standing about 31.5 mm to the crown)
    "head_scale": 1.14,  # head size relative to the body scale
    "torso_mul": 1.0, "leg_mul": 1.0, "arm_mul": 1.0, "span_mul": 1.0,  # proportion multipliers
    "bulk": 1.0,         # limb and torso thickness
    "chest_mul": 1.0, "belly": 0.0,
    "ankle": 1.35,       # ankle height above the sole, units of s
    "size": "M", "diam": 25.0,
}


def merged_body(race):
    b = dict(BODY_DEFAULTS)
    b.update(getattr(race, "BODY", {}))
    return b


class Hero:
    """Everything one figure's build shares: race and class kits, base, stance, joints, frames, flags."""

    def __init__(self, race, cls, seed):
        self.race, self.cls, self.seed = race, cls, int(seed)
        self.rng = np.random.default_rng(self.seed)
        self.body = merged_body(race)
        self.D = float(cls.base_diam(self) or self.body["diam"])
        self.R_b, self.H, self.R_top = base_dims(self.D)
        self.g = self.H - 0.15  # sole bottom, sunk a little into the base top
        g_race = race.ground(self) if hasattr(race, "ground") else None
        if g_race is not None:  # e.g. a taur's humanoid half stands at the withers of its animal body
            self.g = float(g_race)
        self.flags = set(getattr(race, "FLAGS", ())) | set(getattr(cls, "FLAGS", ()))
        self.extents = []  # extra points the field must reach (weapon tips, tails, wings)
        self.info = {}
        self.anchor = {}   # named points shared between kits (e.g. "back" for quivers and tails)

    # ------------------------------------------------------------------ stance
    def solve(self, spec):
        if hasattr(self.race, "adjust_stance"):
            spec = self.race.adjust_stance(self, dict(spec))
        b = self.body
        s = b["scale"]
        lm, am, sm = b["leg_mul"], b["arm_mul"], b["span_mul"]
        Rp = rot_matrix(*spec.get("pelvis_rot", (0, 0, 0)))
        pxy = np.asarray(spec.get("pelvis_xy", (0.0, 0.0)), float) * s
        za = self.g + b["ankle"] * s
        ank = {sx: np.array([fx * s * sm, fy * s, za]) for sx, (fx, fy) in spec["feet"].items()}
        L = (7.3 + 7.1) * s * lm * spec.get("crouch", 0.97)
        zs = []
        for sx in (-1, 1):
            off = Rp @ (np.array([sx * 1.85 * sm, 0.0, -0.55]) * s)
            dxy = float(np.linalg.norm(ank[sx][:2] - (pxy + off[:2])))
            dz = math.sqrt(max(L * L - dxy * dxy, (0.4 * L) ** 2))
            zs.append(za + dz - off[2])
        p = {"scale": s, "head_scale": b["head_scale"], "torso_mul": b["torso_mul"], "leg_mul": lm, "arm_mul": am,
             "span_mul": sm, "pelvis": (pxy[0], pxy[1], min(zs)),
             "pelvis_rot": spec.get("pelvis_rot", (0, 0, 0)), "chest_rot": spec.get("chest_rot", (0, 0, 0)),
             "head_rot": spec.get("head_rot", (0, 0, 0)), "ankle": ank,
             "toe": spec.get("toe", {1: (0.25, -1.0, 0), -1: (-0.25, -1.0, 0)}),
             "knee_pole": spec.get("knee_pole", {1: (0.15, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)}),
             "elbow_pole": spec.get("elbow_pole", {1: (0.4, 0.6, -0.6), -1: (-0.4, 0.6, -0.6)}),
             "hand": {1: (0, 0, 0), -1: (0, 0, 0)}}
        J0 = solve_pose(p)
        hands = {}
        lim = self.R_top - 2.6 * s  # keep hands (and what they hold) over the base
        for sx in (-1, 1):
            off = np.asarray(spec["hands"][sx], float)
            h = J0[("sh", sx)] + J0["Rc"] @ (off * s * am)
            r = float(np.hypot(h[0], h[1]))
            if r > lim:
                h[:2] *= lim / r
            hands[sx] = h
        p["hand"] = hands
        self.pose = p
        self.set_joints(solve_pose(p))
        return self.J

    def set_joints(self, J):
        self.J = J
        self.s, self.hs = J["s"], J["hs"]
        self.Rp, self.Rc, self.Rh = J["Rp"], J["Rc"], J["Rh"]
        self.up_c = self.Rc @ np.array([0, 0, 1.0])
        self.fwd_c = self.Rc @ np.array([0, -1.0, 0])
        self.side_c = self.Rc @ np.array([1.0, 0, 0])  # toward the figure's left
        self.fwd_p = self.Rp @ np.array([0, -1.0, 0])
        self.girth = self.body["bulk"] * self.body["span_mul"]

    def Pc(self, q):
        """Chest-frame point (units of s) to world."""
        return self.J["chest"] + self.Rc @ (np.asarray(q, float) * self.s)

    def Pp(self, q):
        """Pelvis-frame point (units of s) to world."""
        return self.J["pelvis"] + self.Rp @ (np.asarray(q, float) * self.s)

    def Ph(self, q):
        """Head-frame point (units of hs) to world."""
        return self.J["head"] + self.Rh @ (np.asarray(q, float) * self.hs)

    def has(self, flag):
        return flag in self.flags


class RaceKit:
    """Defaults for a race: a human-proportioned, human-headed biped. Race modules subclass this."""
    KEY = "race"
    NAME = "Race"
    RUST = False         # True: its parts are in dnd-models/src/heroes/races/, and the file has only the data below
    BODY = {}
    FLAGS = ()           # e.g. "tail", "wings", "shell", "no_cloak", "horns", "taur", "four_arms"
    FEET = None          # None: the class's footwear; else "bare", "paw", "hoof", "talon", "webbed"
    HEADGEAR = ("helm", "skullcap", "hood", "hat", "cap", "circlet", "goggles", "none")  # kinds the head can wear
    TAGS = {"race": "race", "creature_type": "humanoid", "features": []}
    BASE = None          # base texture override (None: the class's)

    def ground(self, hero):
        """Z the humanoid part stands on (None: the base top)."""
        return None

    def adjust_stance(self, hero, spec):
        """Race-specific changes to a class stance (a taur keeps its feet together on its withers)."""
        return spec

    def head(self, hero, cover):
        """Head ops for headgear kind `cover`. Returns (body ops, detail ops, P) with P(local) -> world."""
        raise NotImplementedError

    def head_detail(self, f, hero, P, cover):
        """Field passes on the head after its ops (fur, scales, hair texture)."""

    def body_ops(self, hero):
        """Extra skin ops added with the body (muscle, a shell, wing roots). Returns ops."""
        return []

    def extras(self, f, hero):
        """Field passes after the outfit (tail, wings, shell detail, skin texture on bare limbs)."""

    def feet(self, f, hero):
        """Race feet when FEET is set (paws, hooves, talons). Applied to the field."""

    def fist(self, hero, c, axis, back, rh=0.45):
        """Hand gripping a haft. Returns (body, detail) ops."""
        return fist_ops(c, axis, back, s=hero.s * 1.05 * hero.body.get("hand_mul", 1.0), rh=rh)

    def hand_detail(self, f, hero, c, axis, back):
        """Field pass on a gripping hand (claws, fur)."""

    def skull(self, hero):
        """(centre offset, radii) of the cranium in head units, for fitting headgear."""
        return (0.0, 0.3, 0.2), (1.85, 2.2, 2.15)


class ClassKit:
    """Defaults for a class. Class modules subclass this."""
    KEY = "class"
    NAME = "Class"
    RUST = False          # True: also in dnd-models/src/heroes/classes/; this one dresses the races that are still in Python
    FLAGS = ()
    HEADGEAR = ("none",)  # preferred headgear kinds, first one the race can wear wins
    BASE = "flagstone"
    TAGS = {"role": "class", "weapons": [], "gear": [], "armor": "none", "features": [], "pose": "standing"}

    def base_diam(self, hero):
        return None

    def stance(self, hero):
        raise NotImplementedError

    def pick_headgear(self, hero):
        for k in self.HEADGEAR:
            if k in hero.race.HEADGEAR:
                return k
        return "none"

    def setup(self, hero):
        """Garment primitives and weapon extents (append weapon tips to hero.extents)."""

    def body_ops(self, hero):
        """(body ops, detail ops): torso, limbs and footwear."""
        raise NotImplementedError

    def prims(self, hero):
        """Large garment primitives, as ops, so the field's bounding box covers them."""
        return []

    def dress(self, f, hero):
        """Outfit and armour passes."""

    def headgear_under(self, f, hero, P):
        """Headgear parts the head must sit inside (a mail coif)."""

    def headgear(self, f, hero, P):
        """Headgear over the head."""

    def hands(self, f, hero):
        """Hands, weapons and held items."""

    def base_props(self, hero):
        """Manifold of loose props on the base, or None."""
        return None


def boots(hero, sx, cuff=True, top=0.42):
    """Class footwear: boot ops from `detailed.human`. Returns (body, detail) ops."""
    return boot_ops(hero.J, sx, cuff=cuff, top=top, ground=hero.g)


def frame_on(f_normal, up_hint):
    """Columns (u, v, n) of a frame with n along f_normal."""
    return _basis(f_normal, up_hint)


__all__ = ["Hero", "RaceKit", "ClassKit", "boots", "frame_on", "merged_body", "_n", "_basis", "config"]
