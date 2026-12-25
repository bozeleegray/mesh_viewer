"""Goblin: Small (17 mm to the crown), with a wide head (a heavy brow, a wide jaw and muzzle with a broad
nose and a wide mouth with small fangs, deep-set eyes) and big, long, notched ears sticking out to the
sides; long arms and big hands and feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.canine import _n
from detailed.goblin import CRANIUM as GOB_CRANIUM, head_ops as goblin_head_ops
from detailed.human import Diff, Union


def solid_ear(P, R, sx, s=1.0, droop=0.0, back=0.0, notch=False):
    """Large bat-like ear as a solid leaf: a broad flattened lobe with a rolled rim drawn out to a blunt,
    drooping point, its front face only shallowly dished (the goblin kit's hollowed bowl and bitten
    notches measured as thin walls at hero scale). Returns ops."""
    rf = config.r_feature
    root = P((sx * 1.95, 0.2, 0.15))
    tip = P((sx * (1.95 + 3.8 * s), 0.6 + back + 0.3 * s, 1.7 * s - droop))
    ax = _n(tip - root)
    fwd = R @ np.array([0, -1.0, 0.0])
    nrm = _n(fwd - ax * (fwd @ ax))
    wid = np.cross(nrm, ax)
    if wid @ (R @ np.array([0, 0, 1.0])) < 0:
        wid = -wid
    M = np.stack([ax, wid, nrm], 1)
    Lc = root + ax * 1.45 * s + wid * 0.1
    th = 0.48
    leaf = [Ellipsoid(Lc, (1.8 * s, 1.05 * s, th), M), Cone(Lc + ax * 0.7 * s, tip, 0.8 * s, 0.34)]
    rim = [Lc + ax * 1.75 * s * math.cos(a) + wid * 1.0 * s * math.sin(a) + nrm * 0.12 for a in np.radians(np.arange(-150, 151, 15))]
    leaf += [Cone(p0, p1, rf(0.36)) for p0, p1 in zip(rim[:-1], rim[1:])]
    dish = Ellipsoid(Lc + nrm * (th + 0.32) + ax * 0.25 * s, (1.3 * s, 0.7 * s, 0.5), M)
    ops = [("add", Ellipsoid(root - ax * 0.1, (0.85, 0.75, 0.6), M), 0.3), ("add", Diff(Union(leaf, k=0.12), dish, k=0.15), 0.25)]
    if notch:  # one broad, shallow nick in the rim
        ops.append(("sub", Ellipsoid(Lc + ax * 0.6 * s + wid * 1.05 * s, (0.45, 0.45, 0.8), M), 0.1))
    return ops

from heroes.core import RaceKit

BODY = {"scale": 0.72, "head_scale": 1.4, "torso_mul": 0.92, "leg_mul": 0.9, "arm_mul": 1.1, "bulk": 0.92, "size": "S",
        "hand_mul": 1.15, "foot_mul": 1.15, "ankle": 1.3}
TAGS = {"race": "goblin", "creature_type": "humanoid", "features": ["big ears", "fangs"]}


class Goblin(RaceKit):
    KEY = "goblin"
    NAME = "Goblin"
    BODY = BODY
    FLAGS = ("muzzle",)
    HEADGEAR = ("skullcap", "hat", "cap", "circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (128, 136, 112)
    TORN = -1
    DROOP = (0.0, 0.0)

    def head_centre(self, hero):
        return hero.J["head"] + hero.Rh @ np.array([0, 0.05, -0.15]) * hero.hs

    def head(self, hero, cover):
        c = self.head_centre(hero)
        body, det, _kit_ears = goblin_head_ops(c, hero.Rh, torn_ear=self.TORN, ear_droop=self.DROOP, ear_scale=1.0)
        P = lambda q: c + hero.Rh @ np.asarray(q, float)
        # the kit's row of needle teeth measures as thin features at hero scale: keep the grinning mouth,
        # replace the teeth by two blunt lower fangs
        def needle(op):
            q = op[1]
            return op[0] == "add" and isinstance(q, Cone) and min(q.ra, q.rb) < 0.2
        def cavity(op):  # the hollow mouth leaves knife-thin lips: a grooved mouth line instead
            q = op[1]
            return op[0] == "sub" and isinstance(q, Ellipsoid) and float(np.max(q.rad)) > 0.8
        def lip_chain(op):  # the deep grin channel undercuts the mouth corners into thin flaps
            q = op[1]
            return op[0] == "sub" and isinstance(q, Cone) and abs(q.ra - 0.3) < 1e-6 and abs(q.rb - 0.3) < 1e-6
        def nose_tip(op):  # the tapering nose tip: replaced by a blunter one
            q = op[1]
            return op[0] == "add" and isinstance(q, Cone) and abs(q.ra - 0.24) < 1e-6 and abs(q.rb - 0.17) < 1e-6
        det = [op for op in det if not (needle(op) or cavity(op) or lip_chain(op) or nose_tip(op))]
        det.append(("add", Cone(P((0.0, -2.8, -0.35)), P((0.0, -2.65, -0.8)), 0.32, 0.3), 0.12))
        det.append(("sub", Cone(P((-0.95, -1.95, -0.95)), P((0.95, -1.95, -0.95)), 0.1), 0.05))
        for sx in (-1, 1):
            det.append(("add", Cone(P((sx * 0.62, -1.8, -1.35)), P((sx * 0.68, -1.95, -0.85)), 0.32, 0.3), 0.05))
        ears = []
        for sx in (-1, 1):
            ears += solid_ear(P, hero.Rh, sx, droop=self.DROOP[0 if sx < 0 else 1], notch=(sx == self.TORN))
        return body, det + ears, P

    def skull(self, hero):
        c, r = GOB_CRANIUM
        hs = hero.hs
        return (c[0] / hs, (c[1] + 0.05 * hs) / hs, (c[2] - 0.15 * hs) / hs), tuple(x / hs for x in r)


KIT = Goblin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/goblin.py", "race": {"key": "goblin", "name": "Goblin"}}
# ///
