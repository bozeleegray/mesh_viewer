"""Skeleton Mage, Medium, 25 mm base: a long-dead sorcerer still working its last ritual, raising the dead under its feet.

Detail pass, sculpted from scratch:
- Pose: striding out of the ritual circle, leaning on its staff, the other hand thrust out palm up. Grave-fire stands on
  the palm and pours down from it into a skeleton that claws its way up through the flagstones.
- Skeleton: skull with a parted jaw in a deep, peaked cowl; spine, ribs and breastbone bare in the open robe; the leading
  leg bare to the hip (femur, kneecap, tibia and fibula, toes); hands of separate finger bones.
- Dress: a rotted robe, open in front and blown back in tatters, wide torn sleeves, a rope belt with a scroll and a flask.
- Staff: a backbone threaded on a rod, topped with a ram-horned skull; finger-bone charms hang from it.
- Base: flagstones with the circle and its runes cut in them, slabs heaved up round the rising skeleton, the grimoire lying
  open, and candles burnt down in pools of wax.
In FDM the bones, fire and cloth are thicker and the ribs, fingers and runes fewer.

Generic undead spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

from detailed.rusalka import _limb
from detailkit import config, rustmodel
from detailkit.sdf import OpList, rot_matrix

META = {"name": "Skeleton Mage", "diam": 25.0, "size": "M", "height": 25.1, "color": (128, 118, 104)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "caster",
        "weapons": ["bone staff", "necrotic fire"], "gear": ["robes", "grimoire", "candles"], "armor": "none",
        "features": ["skull", "bones", "tattered robes", "rising skeleton"],
        "pose": "striding out of a ritual circle, raising a skeleton from the floor"}
INFO = {}


def _skull(f, L):
    """Skull facing -y in L, 3.4 wide and 4.9 tall, the jaw dropped in speech."""
    pick = config.fdm_pick
    fr = lambda q: max(q * L.s, pick(0.33, 0.4 if L.s > 0.9 else 0.32))  # noqa: E731  (all of it lies against solid bone)
    lb = lambda P, q: _limb([L.p(v) for v in P], [fr(v) for v in q], 5)  # noqa: E731
    o = OpList()
    o.add(L.ell((0, 0.4, 0.7), (1.62, 1.9, 1.6)), 0.0)
    o.add(L.ell((0, -0.6, 0.35), (1.3, 1.05, 1.15)), 0.3)
    o.add(L.ell((0, -1.05, -0.75), (0.86, 0.75, 0.78)), 0.25)  # upper jaw
    for s in (-1, 1):
        o.sub(L.ell((s * 1.75, -0.65, 0.35), (0.42, 0.65, 0.75)), 0.2)  # temple
        o.add(L.ell((s * 0.7, -1.22, 0.66), (0.72, 0.42, 0.25), rot_matrix(0, -s * 10, s * 20)), 0.15)  # brow
        o.add(lb([(s * 0.75, -1.4, -0.42), (s * 1.22, -1.05, -0.4), (s * 1.52, -0.3, -0.25), (s * 1.5, 0.5, -0.2)], [0.27, 0.32, 0.26, 0.26]), pick(0.1, 0.35))  # cheekbone
        o.add(lb([(s * 1.28, 0.1, -0.7), (s * 1.22, -0.1, -1.75), (s * 0.8, -1.05, -2.45), (0, -1.55, -2.65)], [0.33, 0.4, 0.4, 0.44]), pick(0.12, 0.35))  # jaw
    o.add(L.ell((0, -0.4, -1.6), (1.05, 0.95, 1.1)), 0.15)  # solid behind the teeth
    if L.s > 0.9 and not config.FDM:
        o.sub(L.ell((0, -1.1, -1.72), (0.8, 0.8, 0.3)), 0.08)
    else:  # gums filling the gap, with a groove for the mouth
        o.add(L.ell((0, -1.0, -1.7), (0.85, pick(0.55, 0.72), 0.9)), 0.2)
    for s in (-1, 1):
        o.sub(L.ell((s * pick(0.69, 0.76), -1.5, 0.12), (pick(0.45, 0.42), pick(0.7, 0.6), 0.5), rot_matrix(0, -s * 14, 0)), 0.08)
        if not config.FDM:
            o.sub(L.cone((s * 0.68, -1.3, 0.12), (s * 0.62, -0.2 if L.s > 0.9 else -1.0, 0.1), 0.38, 0.28), 0.05)
        o.sub(L.cone((s * 0.17, -1.95, -0.68), (s * 0.02, pick(-1.35, -1.6), -0.2), pick(0.17, 0.2), 0.12), 0.04)  # nose
    if config.FDM:  # teeth as grooves in the solid jaw
        g = 0.13 / L.s ** 0.5
        o.sub(_limb([L.p((-0.8, -1.4, -1.72)), L.p((0, -1.8, -1.76)), L.p((0.8, -1.4, -1.72))], [g * L.s] * 3, 5), 0.05)
        for x in (-0.36, 0.0, 0.36):
            o.sub(L.cone((x, -1.76 + 0.4 * x * x, -1.3), (x, -1.76 + 0.4 * x * x, -2.15), g * 0.85), 0.05)
    else:
        n = 6 if L.s > 0.9 else 5
        r = max(0.19, 0.17 / L.s)
        for i in range(n):
            b = (i - (n - 1) / 2) * 0.32
            y = -1.62 + 0.42 * b * b
            o.add(L.cone((b, y, -1.1), (b, y - 0.02, -1.5), r), 0.02)
            o.add(L.cone((b * 0.95, y + 0.12, -2.4), (b * 0.95, y + 0.06, -2.0), r * 1.15), 0.02)
    if L.s > 0.9 and not config.FDM:  # a crack over the brow
        P = [on_skull(L, x, z) for x, z in ((0.35, 1.2), (0.6, 1.45), (0.5, 1.75), (0.85, 2.0))]
        o.sub(_limb(P, [0.05, 0.1, 0.09, 0.05], 3), 0.03)
    f.apply_ops(o.ops)


def on_skull(L, x, z):
    """Point on the front of the cranium."""
    return L.p((x, 0.4 - 1.9 * math.sqrt(max(1 - (x / 1.62) ** 2 - ((z - 0.7) / 1.6) ** 2, 0)), z))


def build():
    return rustmodel.build("skeleton_mage", INFO)  # dnd-models/src/models/skeleton_mage.rs


def measure_height(m):
    """Top of the cowl above the base top (staff and fire excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_mage.py",
#  "items": [
#   {"id": "detail:skeleton_mage", "name": "Skeleton Mage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.1, "hp_note": "Undead caster", "engraved": "Undead caster",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "rising skeleton", "skull", "tattered robes"],
#     "gear": ["candles", "grimoire", "robes"],
#     "pose": ["striding out of a ritual circle, raising a skeleton from the floor"],
#     "race": ["skeleton"],
#     "role": ["caster"],
#     "weapons": ["bone staff", "necrotic fire"]}}
#  ]}
# ///
