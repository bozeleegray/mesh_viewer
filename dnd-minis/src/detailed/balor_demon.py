"""Balor, Huge in the SRD, on the 50 mm Large base like the other Huge figures (#1102): the demon general of the
Abyss striding over a field of split basalt, wings thrown up, a blade of forked lightning raised in the right fist
and a whip of fire trailing from the left across the ground in front.

The key is `balor_demon`: `balor` is the Fomorian king of Irish mythology, a different creature.

Built here:
- Body: own anatomy from muscle masses (`body`): a deep hunched chest, heavy trapezius, long arms, goat-jointed legs
  on cloven hooves. The hide is cooled lava: `crust` splits it into irregular plates with sunken seams between.
- Head: a horned beast skull with a dropped, roaring jaw, two tooth rows and tusks, a scowling brow over slanted
  eyes, cheek spines and two great ringed horns sweeping out and up.
- Fire: tongues of flame (`flame`) from the crown down the spine, on the shoulders, along the whip and at the hooves.
- Wings: arm, three bowed fingers and a claw each, with billowing scalloped membranes (`membrane.membrane_ops`).
- Lightning blade: one zigzag plate with bevelled edges and a barb thrown off at each kink (`lightning_blade`).
- Base: tilted basalt plates with deep cracks (`basalt`), a broken fluted column under the left hoof, a skull.

FDM: thicker blade, membranes, flame tips and claws; shallower, wider seams.

Statistics: name, size and hit points (HP 287) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull
from detailkit import config, rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, frame

META = {"name": "Balor", "diam": 50.0, "size": "L", "height": 39.0, "color": (150, 62, 40)}
TAGS = {"category": "monster", "race": "balor", "creature_type": "fiend", "role": "demon general",
        "weapons": ["lightning blade", "flame whip"], "gear": ["sword", "whip"], "armor": "none",
        "features": ["bat wings", "horns", "hooves", "tail", "flames", "cracked lava hide", "fangs"],
        "pose": "striding, wings raised, blade high, whip trailing across the ground"}
INFO = {}
A3 = lambda *q: np.array(q, float)  # noqa: E731


def _path(ops, pts, rs, k=0.3, n_per=7):
    """Tapered tube on a spline; rs are radii at the control points."""
    Q = catmull(pts, n_per)
    r = np.interp(np.linspace(0, len(pts) - 1, len(Q)), np.arange(len(pts)), rs)
    for c in tube_chunks(Q, list(r), 10, exact=True):
        ops.append(("add", c, k))
    return Q


def _muscle(ops, a, b, w, t, k=0.6, over=1.12, up=(0, -1, 0)):
    """Belly of a muscle from a to b: half width w, half thickness t."""
    u, v, d = frame(b - a, up)
    ops.append(("add", Ellipsoid((a + b) / 2, (w, t, np.linalg.norm(b - a) / 2 * over), np.column_stack([u, v, d])), k))


def flame(ops, p, d, L, r, curl, k=0.25):
    """A tongue of fire: swells above the root, then draws out into an S-curved point."""
    d, c = _n(d), np.asarray(curl, float)
    c = c - d * (c @ d)
    c = _n(c) if np.linalg.norm(c) > 1e-6 else c
    pts = [p - d * 0.4, p + d * 0.25 * L + c * 0.10 * L, p + d * 0.55 * L + c * 0.12 * L,
           p + d * 0.8 * L - c * 0.02 * L, p + d * L - c * 0.16 * L]
    _path(ops, pts, [0.8 * r, r, 0.8 * r, 0.52 * r, config.fdm_pick(0.34, 0.54)], k)


def leg(ops, hip, kn, hk, ft, sg):
    """Goat-jointed leg on a cloven hoof whose sole is at ft."""
    ops.append(("add", Cone(hip, kn, 2.9, 2.0), 0.7))
    _muscle(ops, hip + A3(sg * 0.9, -0.8, 0.6), kn + (hip - kn) * 0.12, 2.6, 2.9, 0.6)
    _muscle(ops, hip + A3(-sg * 0.3, 1.5, -0.2), kn + (hip - kn) * 0.25 + A3(0, 1.5, 0), 2.3, 2.1, 0.6)
    ops.append(("add", Sphere(kn, 2.05), 0.4))
    ops.append(("add", Cone(kn, hk, 1.95, 1.4), 0.5))
    _muscle(ops, kn + (hk - kn) * 0.05 + A3(0, 0.7, -0.8), kn + (hk - kn) * 0.72 + A3(0, 0.2, -0.3), 2.0, 2.0, 0.5)
    ops.append(("add", Sphere(hk, 1.65), 0.4))
    fet = ft + A3(0, 0.5, 2.5)
    ops.append(("add", Cone(hk, fet, 1.5, 1.45), 0.4))
    ops.append(("add", Sphere(fet + A3(0, -0.1, 0.1), 1.75), 0.35))


def build():
    return rustmodel.build("balor_demon", INFO)  # dnd-models/src/models/balor_demon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns, fire, wings and blade excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/balor_demon.py",
#  "items": [
#   {"id": "detail:balor_demon", "name": "Balor", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.0, "preview": "dnd-minis/previews/detail/balor_demon.jpg", "hp": 287, "armor_class": 19, "challenge": 19.0, "stat_block": "Balor (SRD 5.2)", "engraved": "HP 287",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "force", "lightning"],
#     "environment": ["abyss"],
#     "features": ["bat wings", "cracked lava hide", "fangs", "flames", "hooves", "horns", "tail"],
#     "gear": ["sword", "whip"],
#     "immunity": ["fire", "poison"],
#     "origin": ["irish"],
#     "pose": ["striding, wings raised, blade high, whip trailing across the ground"],
#     "race": ["balor"],
#     "resistance": ["cold", "lightning"],
#     "role": ["demon general"],
#     "weapons": ["flame whip", "lightning blade"]}}
#  ]}
# ///
