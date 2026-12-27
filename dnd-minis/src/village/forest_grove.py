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
  fairy ring of toadstools and a stepping-stone path.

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


def _coil_target(x, y, face_deg, rng):
    """Round coiled-straw target (radius 6.5) on a tripod, leaning back 12 degrees, its face turned to
    face_deg (direction it looks, degrees from +X). Coil rings and a bullseye; three arrows."""
    R, dep = 6.5, 3.6
    zc = PH + 3.4 + R
    sg = config.seg(48)
    boss = cyl_y(0, 0, R, 0.0, dep, sg)
    gw, gd = fdm_pick(0.5, 0.9), fdm_min(0.4, 0.6)
    rings = [cyl_y(0, 0, r + gw / 2, -1, gd, sg) - cyl_y(0, 0, r - gw / 2, -2, 2, sg) for r in fdm_pick((1.7, 3.3, 4.9), (2.2, 4.4))]
    boss = D(boss, rings)
    if not config.FDM:     # straw ends on the rim
        boss = D(boss, [box(-0.2, 0.2, 0.4, dep - 0.4, R - 0.35, R + 1).rotate((0, 360.0 * k / 40, 0)) for k in range(40)])
    eye = Manifold.sphere(1.0, config.seg(16)).scale((1.2, 0.5, 1.2))
    arrows = [_arrow((ax, 1.5, az), (ax + dx, -6.5, az + dz), rng) for ax, az, dx, dz in
              ((0.6, 0.4, 0.8, 1.2), (-2.8, 2.2, -0.9, 1.6), (3.1, -2.6, 1.4, -0.2))]
    tgt = U([boss, eye] + arrows).rotate((-12.0, 0, 0)).translate((0, 0, zc))
    # tripod: two front legs from the boss rim to the ground, one back leg
    rl = config.r_haft(0.7)
    legs = [rod((sx * 4.6, 1.6, zc - 3.6), (sx * 6.0, -1.0, PH - 0.2), rl, config.seg(10)) for sx in (-1, 1)]
    legs.append(rod((0, 3.6, zc + 3.0), (0, 9.5, PH - 0.2), rl, config.seg(10)))
    legs.append(rod((-5.3, 0.6, PH + 2.2), (5.3, 0.6, PH + 2.2), rl, config.seg(10)))
    t = U([tgt] + legs)
    return t.rotate((0, 0, face_deg + 90.0)).translate((x, y, 0))


def forest_archery_lodge():
    """Archery Range Lodge (3x1). Pieces: base, roof."""
    return rustmodel.pieces("forest_archery_lodge")


forest_archery_lodge.open_view = (("roof",),)


def forest_druid_circle():
    """Druid's Grove (3x3). Pieces: base (one print; solid scenery)."""
    return rustmodel.pieces("forest_druid_circle")


FOREST_GROVE = {
    "forest_council_hall": ("Root Council Hall", (3, 3), forest_council_hall),
    "forest_archery_lodge": ("Archery Range Lodge", (3, 1), forest_archery_lodge),
    "forest_druid_circle": ("Druid's Grove", (3, 3), forest_druid_circle),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_grove.py",
#  "items": [
#   {"id": "village:forest_archery_lodge", "name": "Archery Range Lodge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/forest_archery_lodge.jpg", "function": "forest_archery_lodge",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_council_hall", "name": "Root Council Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/forest_council_hall.jpg", "function": "forest_council_hall",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_druid_circle", "name": "Druid's Grove", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/forest_druid_circle.jpg", "function": "forest_druid_circle",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
