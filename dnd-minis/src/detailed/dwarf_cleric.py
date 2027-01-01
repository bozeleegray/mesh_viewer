"""Dwarf Cleric (#22), Medium, 25 mm base: a stout battle-priest in a broad stance, a flanged mace raised upright
beside the right shoulder, a heater shield with a hammer-and-anvil emblem held forward on the left forearm.

Head: a rounded riveted iron helm (brow band with rivets, no nasal bar) with a short curved horn on each
side (ridged, with a metal collar at the root) and a cheek guard hinged at the brow band beside each cheek,
so the whole face stays open. Face: a heavy brow ridge, deep-set eyes under bushy eyebrows, a big bulbous
nose, broad cheekbones; thick drooping moustache with hair grooves over a full beard (strand grooves down
the front) that parts into two braids running down the chest to the belt, each bound with a two-band metal
ring at two heights. Body: a mail hauberk (ring relief on the skirt and the upper sleeves) to the knee under
a plate breastplate with a raised central ridge and a holy symbol (a hammer in relief on a disc, hung on a
chain of small links round the neck); plate pauldrons of a dome and three lames, each with a rolled edge;
gauntlets with flared cuffs and lames over the back of the hand; a wide belt with a large buckle; heavy
boots with a reinforced toe cap and an instep strap.
Mace: a flanged mace (a wrapped haft, a pommel, a head of six radial flanges on a collared core and a top
spike). Shield: a heater shield, slightly bowed, with a rolled rim and a raised emblem of an anvil and a
hammer, held against the forearm. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostrils, lips, human ears)
with dwarven character: a broad, fleshy nose, a heavy brow and bushy strand-drawn brows. The noisy beard
becomes a flowing mass over the cheeks and jaw with strand grooves, a combed texture and a forked point,
under a parted, drooping moustache; two three-strand plaits run out to either side of the chest down to the
belt, each bound by a pair of metal rings. The blocky breastplate panels give way to a domed, barrel-chested
cuirass (front and back plates, a plackart over the belly, a rolled neck edge) with mail over the shoulders,
and a cleric's tabard hangs over it front and back from the neck to below the belt (raised cloth edges
widening to the hem, a hem bead, slanting drape folds, an anvil embroidered on the front skirt). The holy
symbol is now a domed medallion with a rolled rim, a hammer above an anvil in high relief and a bail, on a
chain of alternating links round the neck, hung below the beard between the plaits. Helm: four riveted
spangenhelm ridges and a finial boss on the skull, a nasal bar with a flared tip, thicker horns tapering to a
point. Plate greaves (rolled edges, a front ridge) and poleyns with fan wings over the knees above the heavy
boots. The mace leans further out from the horn: collars at the pommel and both ends of the head, six
bevelled flanges and a top spike. Base: a closed prayer book (boards, page block, clasp, a cross on the
cover) behind his right heel. FDM leaves off the beard and moustache grooves and texture, the brow line, the
helm-ridge rivets, the tabard folds and the book's page lines and cover cross, turns the chain into a 1 mm
cord and thickens the nasal bar, the tabard, the medallion relief and the flanges.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""


from detailkit import rustmodel

META = {"name": "Dwarf Cleric", "diam": 25.0, "size": "M", "height": 23.0, "color": (138, 130, 120)}
TAGS = {"category": "hero", "race": "dwarf", "creature_type": "humanoid", "role": "cleric", "weapons": ["mace"],
        "gear": ["heater shield", "holy symbol", "chain", "belt", "tabard", "prayer book"], "armor": "mixed",
        "features": ["helm", "horns", "nasal", "moustache", "beard", "braids", "boots", "greaves"], "pose": "broad stance"}
INFO = {}


def build():
    return rustmodel.build("dwarf_cleric", INFO)  # dnd-models/src/models/dwarf_cleric.rs


def measure_height(m):
    """Crown of the skull above the base top (the horns and the mace rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dwarf_cleric.py",
#  "items": [
#   {"id": "detail:dwarf_cleric", "name": "Dwarf Cleric", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "braids", "greaves", "helm", "horns", "moustache", "nasal"],
#     "gear": ["belt", "chain", "heater shield", "holy symbol", "prayer book", "tabard"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["cleric"],
#     "weapons": ["mace"]}}
#  ]}
# ///
