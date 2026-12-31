"""Forest Treetop Village (#314): three ground-level 3-square pieces.

- Root Council Hall (#319, `forest_council_hall`, 3x3): a round hall grown inside giant roots. Base: moss
  plate; a round living-wood wall (outer radius 29.5 mm) with grain ridges, eight root pillars with
  buttress feet, and a pointed root arch over each of the eight bays, so the wall reads as a ring of
  arching roots; a lancet doorway at the front, four lancet windows; inside, a floor carved as the cut
  top of a stump (growth rings), a round council table on a root-footed stump pedestal with ring
  grooves and a leaf inlay, and five carved throne seats facing it (the head seat at the back is the
  largest). Canopy: separate print; a 45-degree cone of overlapping leaf shingles with a ring lip that
  drops inside the wall and a sprouting bud finial.
- Archery Range Lodge (#321, `forest_archery_lodge`, 3x1): an open-fronted lodge at the left end of a
  moss plate and a short range at the right. Base: plank-floored shell whose front is an arcade of three
  lancet openings between living-trunk posts, a lancet shooting window in the right end wall facing the
  targets, vertical log cladding, bow racks with hung bows on the back and left walls, a quiver barrel
  of arrows, a log bench, a fletcher's workbench and two quivers hung on pegs; on the range, a log
  shooting line, a tally post, a coiled straw target on a tripod stand and a straw-bale target, both
  stuck with arrows, and a basket of spent arrows. Roof: separate print; 45-degree gable roof with vkit lip rails,
  overlapping leaf shingles on both slopes and a branch ridge.
- Druid's Grove (#323, `forest_druid_circle`, 3x3): one piece of solid scenery. Moss plate; an ancient
  tree with buttress roots, a knot hollow and four spreading leafy limbs at the back of the ring, two
  young trees flanking it, six carved standing stones (forest_moonwell) completing the ring with an open
  entrance at the front, a central altar stone with cut runes, an offering bowl and two candles, a
  fairy ring of toadstools and a stepping-stone path. A wild sow scratches her flank on one of the stones, the
  druid holds it up from behind with his back; one piglet rubs itself on a toadstool, one sits in the bowl.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, D, U, box, cyl_y, rod
from village.vkit_terrain import engrave_key

PH = 2.0                 # moss plate height (top surface)


def forest_council_hall():
    """Root Council Hall (3x3). Pieces: base, canopy."""
    pieces = rustmodel.pieces("forest_council_hall")
    pieces["base"] = engrave_key(pieces["base"], "forest_council_hall", 3 * G, 3 * G)
    return pieces


forest_council_hall.open_view = (("canopy",),)
forest_council_hall.open_el = 60.0


def _arrow(a, b, rng):
    """Arrow shaft from a (point, buried) to b (nock) with three fletching vanes near the nock."""
    r = config.r_haft(fdm_pick(0.4, 0.6))
    a, b = np.asarray(a, float), np.asarray(b, float)
    shaft = rod(tuple(a), tuple(b), r, config.seg(12))
    d = (b - a) / np.linalg.norm(b - a)
    vt = fdm_pick(0.6, 1.2)
    vanes = []
    side = np.cross(d, (0, 0, 1.0))
    if np.linalg.norm(side) < 1e-6:
        side = np.array([1.0, 0, 0])
    side /= np.linalg.norm(side)
    up = np.cross(side, d)
    for k in range(3):
        ang = 2 * math.pi * k / 3
        v = math.cos(ang) * side + math.sin(ang) * up
        p0, p1 = b - d * 3.2, b - d * 0.6
        vanes.append(Manifold.batch_hull([Manifold.sphere(vt / 2, config.seg(12)).translate(tuple(p0 + v * r)),
                                          Manifold.sphere(vt / 2, config.seg(12)).translate(tuple(p1 + v * r)),
                                          Manifold.sphere(vt / 2, config.seg(12)).translate(tuple(p1 + v * (r + 1.0)))]))
    return U([shaft] + vanes)


def forest_archery_lodge():
    """Archery Range Lodge (3x1). Pieces: base, roof."""
    return rustmodel.pieces("forest_archery_lodge")


forest_archery_lodge.open_view = (("roof",),)


def forest_druid_circle():
    """Druid's Grove (3x3): a sow scratches herself on a standing stone, the druid holds it up.
    Pieces: base (one print; solid scenery)."""
    return rustmodel.pieces("forest_druid_circle")


FOREST_GROVE = {
    "forest_council_hall": ("Root Council Hall", (3, 3), forest_council_hall),
    "forest_archery_lodge": ("Archery Range Lodge", (3, 1), forest_archery_lodge),
    "forest_druid_circle": ("Druid's Grove", (3, 3), forest_druid_circle),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_grove.py",
#  "items": [
#   {"id": "village:forest_archery_lodge", "name": "Archery Range Lodge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "forest_archery_lodge",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_council_hall", "name": "Root Council Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "forest_council_hall",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_druid_circle", "name": "Druid's Grove", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "forest_druid_circle",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
