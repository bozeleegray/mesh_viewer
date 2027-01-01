"""Wood Elf Ranger (#29), Medium, 25 mm base: a hooded wood-elf ranger at the low ready, left foot
leading, a recurve longbow held out in the left hand with an arrow nocked and drawn halfway by the
right hand at the chest, the arrow angled forward and down; the head turned sharply to its left,
listening.

Head: an elven face (high cheekbones, almond lids, fine arched brows, narrow nose, pointed chin) inside
a deep hood with a rolled hem round the face opening. Body: layered leather armour (a moulded chest piece with a stitched border, three
overlapping lames round the waist, three stepped lames over each shoulder), a split skirt, a belt with
a buckle and a knife; a laced archer's bracer on the bow (left) forearm; trousers and tall soft boots
with ankle creases. A cloak hangs from the shoulders behind, its hem edged with a row of overlapping
leaves (each with a midrib). A back quiver (mouth over the right shoulder) holding fletched arrows, on a
strap across the chest. Bow: recurve limbs, a leather grip wrap, horn nocks, a string drawn back to the
nock. Earth (forest floor) base.

Realism pass: the naturalistic head of the bandit kit with the elf wizard's fine features (high cheekbones,
narrow pointed chin, slim nose, arched brows), in place of the old blob head whose elf face ops dripped
over it; the long ears now lie folded back under the hood instead of poking through it. Hood: the
hooded stranger's cloth hood a cloth thickness off the skull, its brim overhanging the brow so the face
sits recessed in a rolled-hem opening, a soft point lying down the back on a centre seam, and a cowl over
the shoulders with drape folds down the sides and round the back (none on the chest front), pinned at
the left collarbone by a leaf brooch, in place of the skull-cap hood. The cloak's top is narrowed and
tucked in under the cowl, flaring out below it, so it no longer ends in a flat rim with a collar tube
round the neck. Muscled limbs and soft boots from the bandit kit. The ball-shaped shoulder lames become
two boiled-leather lames per shoulder covering only the top and outside of the upper arm, the upper lapping
over the lower. The bow hand is a knuckled grip wrapped round the bow (thumb on top) and the draw hand has
a shooting glove's cuff. Quiver: a tapering leather tube with a stiffened rim, a bottom cap, a stitched
back seam and a carrying ring; seven arrows fan out of the mouth, each with a nock and three flat
parabolic vanes, in place of the knobbed arrow ends. FDM leaves off the lids (kit), the quiver seam, the
glove cuff, the brooch groove and the leaf midribs, gives each quiver arrow two thick vanes, and
makes the hem leaves blunter, broader and 1.3 mm thick and the cloak 1.45 mm.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Wood Elf Ranger", "diam": 25.0, "size": "M", "height": 32.0, "color": (122, 132, 108)}
TAGS = {"category": "hero", "race": "elf", "creature_type": "humanoid", "role": "ranger",
        "weapons": ["longbow", "knife"], "gear": ["quiver", "arrows", "bracer", "belt"], "armor": "leather",
        "features": ["hood", "pointed ears", "cloak", "boots", "brooch", "spaulders"], "pose": "low ready"}
INFO = {}


def build():
    return rustmodel.build("elf_ranger", INFO)  # dnd-models/src/models/elf_ranger.rs


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elf_ranger.py",
#  "items": [
#   {"id": "detail:elf_ranger", "name": "Wood Elf Ranger", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "brooch", "cloak", "hood", "pointed ears", "spaulders"],
#     "gear": ["arrows", "belt", "bracer", "quiver"],
#     "pose": ["low ready"],
#     "race": ["elf"],
#     "role": ["ranger"],
#     "weapons": ["knife", "longbow"]}}
#  ]}
# ///
