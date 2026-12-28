"""Dragonborn Paladin (#27), Medium, 25 mm base: a dragonborn paladin standing square in salute, a longsword
held vertically before the face in the right fist, a heater shield with a dragon emblem on the left forearm
at the side, the thick tail curving out from under the cloak to rest on the base.

Head: the lizardfolk kit's reptile head (skull table, long scaled snout with a rostrum, a separate lower jaw,
lip line, a row of upper and lower teeth, raised nostrils, brow ridges over lidded eyes, tympana), with two
long horns swept back from the skull table and a frill of three spines on each side behind the jaw.
Graded scales on the head, the neck and the bare clawed hands, and on the tail.

Armour: a breastplate grown over the torso with a medial ridge, a rolled trim at the waist and the neck
and an engraved line along each trim; a two-lame gorget; pauldrons of a dome and three lames with rolled,
bevelled edges; vambrace cuffs; cuisses, poleyns with side wings, greaves with a front ridge and sabatons
with lames over the feet. Over it a belt with a buckle and a tabard hanging front and back from the belt
to below the knees, with a raised diamond badge on the front panel; a cloak from both shoulders with a
clasp on each shoulder.

Longsword: the arms kit's blade (bevelled edges, a fuller on both faces, ricasso, cross-guard with
quillons, wrapped grip, wheel pommel) with an ornate guard (swept wing tips on the quillons and a raised
langet). Heater shield: a flat-topped shield curving to a point, a rolled rim, and a raised rampant dragon
head emblem (horn, brow, open jaw, neck) with a sunken eye. Tail: thick at the root, tapering, with a
row of ridge scales along its top. Flagstone base.

Realism pass: the figure no longer floats on its feet: raising the whole body for the lower lizard skull
had left the ankles about 1.3 mm above the boots, so the body now stands on its legs and the head rides
up on a longer, scaled dragon neck. Pauldrons: a flatter cap cut square at its lower edge with a rolled
rim, and four lames covering only the top and outside of the arm, each flaring to a proud lower edge that
overlaps the next, with small rivets, in place of the dome and stacked full rings; a rounded cop over each
elbow. Cuisses: a plate shell over the front and outside of each thigh with a rolled lower edge, in place
of the lumpy ellipsoids; greaves are smooth closed tubes with a rolled lower edge (the front ridge line,
which read as a bar, is gone); sabatons: four overlapping lames laid on the top of each foot, stepping
down to the toe, in place of rings. Cloak: irregular folds of three frequencies that deepen toward the
hem (the stranger's cloak) in place of an even ripple, a rolled hem following the hem line, and a yoke
that slopes up over the shoulders to a rolled collar round the base of the neck in place of the flat
rim and the cone ring with a gap. Hands: knuckled hands wrapped round the sword grip and the shield's
enarme (bandit kit), each finger ending in a curved talon that hooks over the haft, in place of the
lumpy fists with stub claws. The tabard panels hang in deeper folds. Scales: shingled scales (each
raised toward its lower edge) on the neck and the tail root, fine granules on the head and the tail tip;
the armour and cloth stay smooth. FDM leaves off the cap rims, the rivets and the elbow cops and uses
coarser scales, thicker sabaton lames and three fingers per hand.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.lizardfolk import _smoothstep, _voronoi
from detailkit import config
from detailkit import rustmodel

META = {"name": "Dragonborn Paladin", "diam": 25.0, "size": "M", "height": 33.0, "color": (138, 126, 112)}
TAGS = {"category": "hero", "race": "dragonborn", "creature_type": "humanoid", "role": "paladin",
        "weapons": ["longsword"], "gear": ["heater shield", "tabard", "belt"], "armor": "plate", "features": ["horns",
        "cloak", "tail", "claws", "scales", "pauldrons"], "pose": "saluting"}
INFO = {}


def build():
    return rustmodel.build("dragonborn_paladin", INFO)  # dnd-models/src/models/dragonborn_paladin.rs


# used by other Python models

def scale_skin(f, w_big, w_fine, seed, band=0.4):
    """Scales on the bare skin only: domed, overlapping-looking scales on the neck and the tail root
    (each a dome raised toward its lower edge, so the rows read as shingled), fine granules on the head,
    the hands and the tail tip. Weights in [0, 1]; zero leaves the surface untouched (armour, cloth)."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    wb, wf = w_big(X), w_fine(X)
    keep = (wb > 0) | (wf > 0)
    idx, X, wb, wf = tuple(i[keep] for i in idx), X[keep], wb[keep], wf[keep]
    if len(X) == 0:
        return
    sp_b, sp_f = config.fdm_pick((0.78, 0.45), (1.1, 0.85))
    gap, rel, _hv = _voronoi(X, sp_b, 0.3, seed + 11)
    rr = np.linalg.norm(rel, axis=1) / (0.6 * sp_b)
    shingle = np.clip(1 - rr * rr, 0, 1) ** 0.6 * (1 + 0.5 * np.clip(-rel[:, 2] / (0.5 * sp_b), -1, 1))
    hb = 0.08 * shingle * _smoothstep(0.0, 0.22 * sp_b, gap) - 0.045
    gap, rel, _hv = _voronoi(X, sp_f, 0.38, seed + 12)
    dome = np.clip(1 - (np.linalg.norm(rel, axis=1) / (0.62 * sp_f)) ** 2, 0, 1) ** 0.5
    hf = 0.06 * dome * _smoothstep(0.0, 0.25 * sp_f, gap) - 0.03
    w_f = np.maximum(wf, 0.0)
    w_b = np.clip(wb - w_f, 0.0, 1.0)
    f.d[idx] = (f.d[idx] - hb * w_b - hf * w_f).astype(np.float32)


def measure_height(m):
    """Top of the skull table above the base top (the horns and the sword rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dragonborn_paladin.py",
#  "items": [
#   {"id": "detail:dragonborn_paladin", "name": "Dragonborn Paladin", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/dragonborn_paladin.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "horns", "pauldrons", "scales", "tail"],
#     "gear": ["belt", "heater shield", "tabard"],
#     "pose": ["saluting"],
#     "race": ["dragonborn"],
#     "role": ["paladin"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
