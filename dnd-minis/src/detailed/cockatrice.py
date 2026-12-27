"""Cockatrice, Small, 25 mm base: a rooster-serpent hissing over a victim it has turned to stone.

A plump bird body stands on two scaly legs, breast out and tilted nose-up. Its plumage is laid as
overlapping, shingled contour feathers: broad rounded teardrops lying flat on the breast and flanks,
smaller ones on the thighs, and long narrow lanceolate hackles streaming down the neck. The neck rises
in an S to a small head with a short, deep, hooked rooster beak (gaping lower mandible, tongue,
nostrils), a serrated blade comb, two pendulous wattles, earlobes, and round eyes under a brow ridge.
Two leathery wings are raised and half-spread: a feathered arm (humerus, forearm, wrist, rows of covert
feathers along the leading edge), a hooked thumb claw and four finger bones tapering to points, with
billowed membranes and a scalloped trailing edge. From the rump laterally flattened sickle feathers
and shorter coverts arch back over a long serpent tail that tapers smoothly to the ground and curls
round the figure's left side, covered in overlapping scales with a low dorsal ridge, ending in a
leaf-shaped barb. Each leg has scutate scales down the front of the tarsus, a backward-curving spur,
and jointed toes (three forward, one hind) with knuckle pads and curved claws. On an earth base: a rat
petrified mid-flight (cracked, a chip missing from its ear), a hatched eggshell with a jagged rim and
shell fragments, and pebbles.

Conventions: millimetres, Z up, the cockatrice faces -Y, x > 0 is its left side.
"""
import math
import numpy as np

from detailkit import config, rustmodel
from detailed.canine import FlatCone
from detailed.undead import Tube

META = {"name": "Cockatrice", "diam": 25.0, "size": "S", "height": 22.0, "color": (176, 150, 104)}
TAGS = {"category": "monster", "race": "cockatrice", "creature_type": "monstrosity", "role": "monster", "weapons": [],
        "gear": ["petrified rat", "eggshell", "pebbles"], "armor": "none", "features": ["beak", "tail", "wings",
        "claws", "feathers", "scales"], "pose": "hissing"}
INFO = {}
T_PLATE = None  # thickness of a feather / scale plate, set in build()


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _grad(f, p):
    """Unit outward normal of the field at p (central differences)."""
    p = np.asarray(p, float)
    o = np.eye(3) * f.h
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def _bump(u, c, w):
    return math.exp(-((u - c) / w) ** 2)


def _seam(ops, pts, rfun, k=0.06):
    """Seamless tube (one Tube primitive) along pts with radius rfun(u), u the normalised arc length."""
    pts = np.asarray(pts, float)
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    u = L / L[-1]
    ops.add(Tube(pts, [float(rfun(x)) for x in u]), k)


def _plate(ops, p, nrm, flow, length, w_root, w_tip, lift=0.18, k=0.03, rr=0.45, sink=0.12):
    """A flat feather or scale lying on the surface at p: root tucked in, the free end lifted along
    flow so it overlaps the row below (shingled)."""
    flow = flow - nrm * np.dot(flow, nrm)
    if np.linalg.norm(flow) < 1e-3:
        return
    flow = _n(flow)
    side = np.cross(nrm, flow)
    a = p - flow * length * 0.3 - nrm * sink
    b = p + flow * length * 0.7 + nrm * lift
    ops.add(FlatCone(a, b, _rf(w_root), _rf(w_tip), T_PLATE, side=side, rr=rr * T_PLATE), k)


def _blade(ops, path, widths, t, normal, k=0.04):
    """A flat blade (sickle feather, comb, barb) along path in the plane perpendicular to `normal`."""
    for i in range(len(path) - 1):
        seg = path[i + 1] - path[i]
        side = np.cross(normal, seg)
        if np.linalg.norm(side) < 1e-6:
            continue
        ops.add(FlatCone(path[i], path[i + 1], widths[i], widths[i + 1], t, side=side, rr=0.4 * t), k)


def build():
    return rustmodel.build("cockatrice", INFO)  # dnd-models/src/models/cockatrice.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cockatrice.py",
#  "items": [
#   {"id": "detail:cockatrice", "name": "Cockatrice", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/cockatrice.jpg", "hp": 27, "armor_class": 11, "challenge": 0.5, "stat_block": "Cockatrice (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp"],
#     "features": ["beak", "claws", "feathers", "scales", "tail", "wings"],
#     "gear": ["eggshell", "pebbles", "petrified rat"],
#     "origin": ["britannic"],
#     "pose": ["hissing"],
#     "race": ["cockatrice"],
#     "role": ["monster"]}}
#  ]}
# ///
