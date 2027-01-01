"""Beholder, Large, 50 mm base: the floating eye tyrant hovering over its hoard in an Underdark cavern,
leaning forward and glaring down with its great central eye, its fanged maw split in a wide grin,
ten eyestalks writhing off its crown in every direction, one of them loosing a disintegration ray
that is punching a hole through the shield of the last adventurer to come looking for its treasure.

Body: a slightly flattened sphere armoured in overlapping chitin plates (`ChitinBody`: a spherical
Voronoi of plates with sunk seams, a slight dome on each plate and a per-plate tilt so the trailing
edge of each stands proud of the next, shingle-fashion), fading into wrinkled, leathery flesh round
the eye and the mouth. A heavy bony ridge arches over the central eye; two healed gouges with
puckered edges scar the back.

Central eye: a large eyeball in a deep socket between a heavy upper lid and a lower lid (each a
shell hugging the eyeball, `LidCap`), both with rolled rims meeting at fleshy corners; the gaze turned
a little down and to its left, independent of the lids; a raised iris with radial striations and a
sunk limbus ring, a deep round pupil, and swollen veins running over the white from the corners.

Mouth: a wide, grinning maw across the lower front, its corners turned up, cut as a curved slot that
follows the body; rolled lips bunched into cheeks at the corners; an upper and a lower row of irregular, curved teeth with
longer fangs that overlap the lips; a grooved tongue lolling to one side over the lower lip, and
strings of drool between the jaws.

Eyestalks: ten ribbed stalks rising from fleshy collars on the crown, each a cubic curve that rises
off the body and then bends away in its own direction (forward over the brow, to the sides, behind,
and up), tapering to a flared neck and a small eye with its own lids, iris and pupil, each looking a
different way. One stalk on the left is bent down at the floor: its eye fires the ray.

Disintegration ray: a straight core beam wrapped by three helical strands, with four energy rings
along it, striking a round shield lying on the floor. Where it strikes, the shield has a ragged hole
with a scorched crater beneath, shards flung up round it and a ring of dust.

Base (rocky): an Underdark cavern floor. The beholder rests its underside on the snapped tip of a
fluted stalagmite (lopsided, broken flowstone bands, drip knobs, a lobed flowstone skirt and two
smaller sister stalagmites at its foot); a small iron-bound chest with a lock plate lies open at the
back left, heaped with coins, more coins spilling across the floor; the bones of an adventurer
(skull, ribs, long bones) and a dropped sword lie at the front right; a cluster of crystals, a clump of Underdark mushrooms,
low stalagmites and rubble round the edge.

The Beholder has no SRD stat block, so the base carries the name only.

Resolution: the body, eye and maw on a 0.13 mm voxel; the eyestalks on their own 0.16 mm field (the
collars at their roots hide the seam); the ray 0.14 mm; the floor dressing 0.18 mm (FDM: stalks
0.17 mm, floor 0.19 mm), to stay under the 900k triangle limit for Large figures. FDM also thickens
the chest walls and lid, the shield, the flowstone lobes and the stalagmite tips, and drops the
crumbling edge of the shield hole.

Conventions: millimetres, Z up, the beholder faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Beholder", "diam": 50.0, "size": "L", "height": 46.0, "color": (150, 116, 124)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "aberration", "role": "tyrant",
        "weapons": ["eye rays", "bite"], "gear": ["treasure chest", "coins", "shield", "sword", "bones"],
        "armor": "none",
        "features": ["central eye", "ten eyestalks", "fanged maw", "chitin plates", "floating", "eye ray"],
        "pose": "hovering over its hoard, firing a disintegration ray"}
INFO = {}


def build():
    return rustmodel.build("beholder", INFO)  # dnd-models/src/models/beholder.rs


def measure_height(m):
    """Top of the body above the base top (eyestalks excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beholder.py",
#  "items": [
#   {"id": "detail:beholder", "name": "Beholder", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["central eye", "chitin plates", "eye ray", "fanged maw", "floating", "ten eyestalks"],
#     "gear": ["bones", "coins", "shield", "sword", "treasure chest"],
#     "pose": ["hovering over its hoard, firing a disintegration ray"],
#     "race": ["beholder"],
#     "role": ["tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
