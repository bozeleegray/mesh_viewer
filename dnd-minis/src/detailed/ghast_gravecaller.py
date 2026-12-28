"""Ghast Gravecaller, Medium, 25 mm base: a gaunt, pot-bellied ghast-priest in a rotting burial shroud, calling the
dead out of the ground. Its right fist holds a staff of fused bone, topped with a horned skull and a crook from
which a grave bell hangs; its left hand is held out palm up with a lick of grave-fire on it, and below that hand a
corpse is hauling itself out of its grave.

Body: the swept-section anatomy of the Ghoul (`ghoul._Seg`, `_hand`, `_foot`, `_head`) on an upright, stooped
skeleton: standing ribs over a swollen belly, a knobbly spine, wasted limbs, a jaw hanging open on needle teeth
with a long tongue lolling out of it. The left hand is the right-hand kit reflected (`_Mirror`), so the thumbs
are on the correct sides. Dress: a torn shroud hanging from a rolled cowl on the shoulders to the calves, a rope
belt with a front rag, and a skull on the hip.

Base (earth): a burst grave with clods heaped round it and the risen corpse (skull, shoulders, one arm reaching up,
one hand clawing at the edge), a leaning headstone behind, a long bone.

No SRD stat block: the base carries the name only.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.ghoul import _Seg, _bend_out, _frame, _hand
from detailed.imp import _n, _perp
from detailkit import config, rustmodel
from detailkit.sdf import Cone, Displace, Ellipsoid, OpList, Prim

META = {"name": "Ghast Gravecaller", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 156, 128)}
TAGS = {"category": "monster", "race": "ghast", "creature_type": "undead", "role": "caster",
        "weapons": ["bone staff", "claws", "bite"], "gear": ["grave bell", "shroud", "rope", "skull", "headstone"],
        "armor": "none", "features": ["bloated belly", "long tongue", "pointed ears", "open mouth", "claws", "rot",
                                      "grave-fire", "rising corpse"],
        "pose": "casting, staff planted"}
INFO = {}


class _Mirror(Prim):
    """A primitive reflected in the plane x = 0."""

    def __init__(self, p):
        self.p = p

    def bbox(self):
        lo, hi = self.p.bbox()
        return np.array([-hi[0], lo[1], lo[2]]), np.array([-lo[0], hi[1], hi[2]])

    def __call__(self, X, Y, Z):
        return self.p(-X, Y, Z)


def _sturdy(ops, rmin):
    """Blunt the needle tips of the shared kit's talons: no cone end thinner than rmin."""
    for _op, p, _k in ops:
        if isinstance(p, Cone):
            p.ra, p.rb = max(p.ra, rmin), max(p.rb, rmin)


def _left_hand(ops, wrist, fwd, palm_n, **kw):
    """`_hand` models a right hand; build it at the mirrored place and reflect it."""
    m = np.array([-1.0, 1.0, 1.0])
    o = OpList()
    _hand(o, np.asarray(wrist, float) * m, np.asarray(fwd, float) * m, np.asarray(palm_n, float) * m, **kw)
    _sturdy(o.ops, config.fdm_pick(0.26, 0.5))
    ops.ops += [(op, _Mirror(p), k) for op, p, k in o.ops]


def _arm(ops, s0, e, w, skin, lat_ref, s=1.0):
    """Wasted arm from shoulder s0 over elbow e to wrist w (section profiles as on the Ghoul)."""
    ad, fd = _n(e - s0), _n(w - e)
    out = _bend_out(s0, e, w)
    sc = lambda rows: [(t, a * s, b * s, o * s) for t, a, b, o in rows]  # noqa: E731
    ops.add(Displace(_Seg(s0, e, -out, sc([(0.0, 0.62, 0.62, 0.0), (0.2, 0.56, 0.56, 0.0), (0.48, 0.45, 0.48, 0.04),
                                           (0.82, 0.36, 0.38, 0.0), (1.0, 0.45, 0.36, -0.04)])), skin, 0.05), 0.25)
    lat = _perp(lat_ref, ad)
    ops.add(Ellipsoid(s0 + ad * 0.55 * s + lat * 0.2 * s, np.array([0.55, 0.45, 0.95]) * s, _frame(ad, lat)), 0.3)
    ops.add(Displace(_Seg(e, w, -out, sc([(0.0, 0.45, 0.42, 0.0), (0.2, 0.54, 0.47, 0.06), (0.5, 0.42, 0.38, 0.02),
                                          (0.85, 0.34, 0.31, 0.0), (1.0, 0.36, 0.31, 0.0)])), skin, 0.05), 0.2)
    oc = _perp(out, fd)
    ops.add(Ellipsoid(e + oc * 0.3 * s, np.array([0.24, 0.22, 0.36]) * s, _frame(_n(fd - ad), oc)), 0.1)
    ops.add(Cone(e + oc * 0.3 * s + fd * 0.4, w + oc * 0.22 * s - fd * 0.25, config.fdm_pick(0.14, 0.42),
                 config.fdm_pick(0.13, 0.4)), 0.12)


def build():
    return rustmodel.build("ghast_gravecaller", INFO)  # dnd-models/src/models/ghast_gravecaller.rs


def measure_height(m):
    """Top of the head above the base top (staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghast_gravecaller.py",
#  "items": [
#   {"id": "detail:ghast_gravecaller", "name": "Ghast Gravecaller", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["abyss", "arctic", "caves", "desert", "forest", "grassland", "hills", "mountain", "ruins", "sewer", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban"],
#     "features": ["bloated belly", "claws", "grave-fire", "long tongue", "open mouth", "pointed ears", "rising corpse", "rot"],
#     "gear": ["grave bell", "headstone", "rope", "shroud", "skull"],
#     "pose": ["casting, staff planted"],
#     "race": ["ghast"],
#     "role": ["caster"],
#     "weapons": ["bite", "bone staff", "claws"]}}
#  ]}
# ///
