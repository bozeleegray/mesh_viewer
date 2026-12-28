"""Dwarf Fighter (#23), Medium, 25 mm base: a stocky axe-and-shield fighter in an aggressive broad stance, left
foot forward, a bearded axe raised up and back over the right shoulder ready to strike, a round shield
held forward on the left forearm.

Head: a rounded riveted iron helm (brow band with rivets, no nasal bar) with a notched crest running front
to back over the top, and a short cheek flap beside each cheek; the whole face stays open. Face: a heavy
brow ridge, deep-set eyes under bushy eyebrows, a big bulbous nose, broad cheekbones; thick drooping
moustache with hair grooves over a full beard (strand grooves down the front) that falls in one broad
tapering mass down the chest and is tucked through the belt, a small bulge of it showing below. Body: a mail
hauberk (ring relief on the chest, the sleeves and the skirt to the knee); plate pauldrons of a dome and
three lames, each with a rolled edge; a rune-etched bracer on each forearm (rims at both ends, four runes
cut along the outer face); a wide belt with a large buckle; heavy boots with a reinforced toe cap and an
instep strap.
Axe: a bearded axe (a wrapped haft, a pommel knob, a socket with two bands, a bevelled blade with a long
lower beard point and rivets, a back spike). Shield: a planked round shield with iron rim, nails, a
domed boss. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostrils, lips, human ears) with
the Dwarf Cleric's dwarven features (broad fleshy nose, heavy brow, strand-drawn bushy brows). The beard, which
was five stacked lumps with short random scratches, is a flowing mass over the cheeks and jaw under a parted,
drooping moustache, falling in one broad sweep down the chest: fourteen overlapping sections sampled off the
chest before any is added (placed one by one, each sat on the last and the beard walked out from the body),
narrowing toward the belt and drifting a little to one side, parted into three hanks, with unbroken strand
grooves from the chin to the belt and a combed texture; its forked end shows below the belt as two tapering
hanks. The notched fin crest is a low forged comb (at most 0.75 mm proud, rounded top edge), a nasal bar
hangs from the brow band, and plate greaves with poleyns (from the Dwarf Cleric) cover the shins. The axe
socket is slimmer and tapered, the haft end peened over it. FDM leaves off the beard and moustache grooves and
texture and the brow line, and thickens the comb and the nasal bar.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Dwarf Fighter", "diam": 25.0, "size": "M", "height": 23.0, "color": (128, 126, 122)}
TAGS = {"category": "hero", "race": "dwarf", "creature_type": "humanoid", "role": "fighter", "weapons": ["axe"],
        "gear": ["round shield", "bracer", "belt"], "armor": "mixed", "features": ["helm", "nasal", "moustache", "beard",
        "boots", "greaves"], "pose": "broad stance"}
INFO = {}


def build():
    return rustmodel.build("dwarf_fighter", INFO)  # dnd-models/src/models/dwarf_fighter.rs


def measure_height(m):
    """Crown of the skull above the base top (the crest and the axe rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dwarf_fighter.py",
#  "items": [
#   {"id": "detail:dwarf_fighter", "name": "Dwarf Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/dwarf_fighter.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "greaves", "helm", "moustache", "nasal"],
#     "gear": ["belt", "bracer", "round shield"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["fighter"],
#     "weapons": ["axe"]}}
#  ]}
# ///
