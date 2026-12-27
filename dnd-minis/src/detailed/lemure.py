"""Lemure (new monster), Medium, 25 mm base: the lowest of devils, a shapeless mass of molten flesh
dragging itself across the cinder rock of the Nine Hells, a vaguely human head sunk into its
shoulders and two long, boneless arms reaching forward.

Body: no legs; a sagging, melting mass that slumps from a hunched upper body into a wide pool of
flesh on the ground, hung with heavy folds and lobes that droop and pile on one another, with drops
hanging from the folds. Head: a bald, lumpy, half-melted human head pushed forward, the brow sagging
over sunken eyes, a drooping nose, a slack mouth hanging open, and one cheek slumping lower than
the other. Arms: too long and boneless, drooping in a curve
to clawed hands (`raised_claw_hand`), one dragging on the ground, the other reaching up; drips
hang from the elbows and chin.

Surface: a slow, lumpy flesh noise and a few blisters.

Base (rocky, the hells): cinder lumps, a broken chain with a shackle, a horn shard and a bone.

Realism pass (#654). Melting: the pool spreads flat and its edge rolls over into a standing meniscus
(a tube round the rim) instead of thinning to nothing, with a tongue of flesh running out under the
dragging hand; the round lobes are replaced by fat rolls of flesh that cling to the mass at their ends
and sag between them, overlapping with undercuts, and teardrop lobes that hang from their top end and
draw out downward. Head: the left eye has slid lower than the right, the brow skin sliding down over it
with a bag of skin beneath; the cheek has slid below the jaw line; the slack mouth shows a lower gum
ridge with ruined stumps of teeth and two teeth hanging from the upper gum. Arms: no longer the Gnoll's
muscled kit but one seamless tube each (`undead.Tube`) sagging through the elbow, with soft wrinkle
rolls on the inside of the elbow and a pouch of skin hanging under it; the dragging hand lies palm down,
half sunk in the pool. Things sinking into the flesh: a half-melted helmet tipped on its side (rim band,
comb, metal running off the rim), a femur and two ribs arching out of the back of the pool, the chain
running from its shackle on the rock into the pool, its last links sinking. Base: fire cracks cut into
the base manifold itself (not the ground field), five jagged radial fissures with side branches running
out from under the pool across the rock. The cut also opens the pool's edge where the flesh drains
into each crack, and clears the rock texture standing over the groove; both had left thin skins
bridging it. On the rock each crack runs between low crusted lips whose inner faces are blended back
from the cut, so no thin serrated walls are left. Brimstone crystal clusters and pits.

Engraved HP 13 (SRD 5.1 Lemure).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lemure", "diam": 25.0, "size": "M", "height": 18.0, "color": (150, 104, 96)}
TAGS = {"category": "monster", "race": "lemure", "creature_type": "fiend", "role": "horde",
        "weapons": ["claws"], "gear": ["chain", "bone", "helmet"], "armor": "none",
        "features": ["melting flesh", "folds", "drips", "claws", "devil"], "pose": "dragging forward"}
INFO = {}


def build():
    return rustmodel.build("lemure", INFO)  # dnd-models/src/models/lemure.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lemure.py",
#  "items": [
#   {"id": "detail:lemure", "name": "Lemure", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/lemure.jpg", "hp": 13, "armor_class": 7, "challenge": 0.0, "stat_block": "Lemure (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "devil", "drips", "folds", "melting flesh"],
#     "gear": ["bone", "chain", "helmet"],
#     "immunity": ["fire", "poison"],
#     "origin": ["roman"],
#     "pose": ["dragging forward"],
#     "race": ["lemure"],
#     "resistance": ["cold"],
#     "role": ["horde"],
#     "weapons": ["claws"]}}
#  ]}
# ///
