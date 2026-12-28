"""Innkeeper (#34), Medium, 25 mm base: a jovial, portly innkeeper standing on his tavern's flagstones,
leaning back a little behind a big belly, raising a foaming tankard in his right hand in a toast, his
left fist planted on his hip, a towel thrown over his left shoulder.

Head: bald crown with a horseshoe fringe of short hair round the back and sides; a broad, laughing face
(the forehead runs smoothly into a soft brow, so the brow no longer reads as goggles; raised, bushy
eyebrows; apple cheeks pushed up into crow's feet; a bulbous nose; an open, laughing mouth with the upper
teeth showing); a bushy moustache whose ends sweep up, and a full, bushy beard of strand clumps down to
the collarbones; fleshy ears. Body: a shirt with an open neck and lacing, its sleeves rolled up above the
elbows (two thick rolls) over thick forearms with hair streaking along them; a waistcoat over the shirt
(its edges stand proud of the shirt, an open V at the neck, four domed buttons straining across the
belly with pull creases fanning between them, front points at the hem); a long waist apron tied under
the belly, hanging straight off the belly to below the knee (soft vertical folds, a rolled hem, a pocket
with a wooden spoon in it), its ties running round the waist to a bow with two hanging tails at the
back; a ring of keys on the right hip. Breeches with folds at the knee, low boots. Tankard: wooden
staves (grooves between them), three iron hoops, a foot ring, a handle through his fist, a head of
foam overflowing the rim with a drip running down the side. Towel: a cloth strip over the shoulder,
woven stripes and a rolled hem at each end, a fold along it. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, temples, cheekbones, a
defined jaw, ears) in place of the cartoon face, keeping a fleshy nose tip, apple cheeks, crow's feet,
forehead creases and finer, lifted brows; a smile with the lower lip showing under the moustache instead
of the open mouth with teeth. The beard is a rounded, trimmed mass with eleven combed locks of uneven
width and length curving in to the chin (the pitted noise texture and the loose clumps are gone); the
moustache is smooth with curled-up ends. The horseshoe fringe is grown out of the scalp as a thin layer
that feathers out at its upper edge, at the nape and round the ears, with combed strand grooves, instead
of a ring of strand clumps that read as a roll. The apron drapes: small pleats gathered at the ties open
into a few deep, slanting folds toward a hem that rises over each fold (the straight grooves are gone).
The towel is a soft, cupped cloth with ripples along it, its ends lifting off the body, a rolled hem and
woven stripes at each end. The tankard's foam is a low cap rolling over the rim in an uneven lip, a few
merged bubbles on top and two runs spilling down the side (instead of a heap of spheres). The lacing
eyelets at the neck give way to two small placket buttons; the pitting groove in the rolled sleeves is
gone. Base: a small ale keg on its side (bulging staves, four hoops, a bung, a wooden tap in the head)
and a dropped cork. FDM leaves off the crow's feet and forehead creases, the hair grooves, the stave joints, the
placket buttons and the keg's chime (a flat head), and thickens the apron (1.3 mm), the foam runs and
the bung.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Innkeeper", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 132, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "innkeeper",
        "weapons": [], "gear": ["tankard", "towel", "keys", "apron", "wooden spoon", "keg", "cork"], "armor": "none",
        "features": ["bald", "moustache", "beard", "boots", "plump"], "pose": "toasting"}
INFO = {}


def build():
    return rustmodel.build("innkeeper", INFO)  # dnd-models/src/models/innkeeper.rs


def measure_height(m):
    """Crown of the bald head above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/innkeeper.py",
#  "items": [
#   {"id": "detail:innkeeper", "name": "Innkeeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/innkeeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bald", "beard", "boots", "moustache", "plump"],
#     "gear": ["apron", "cork", "keg", "keys", "tankard", "towel", "wooden spoon"],
#     "pose": ["toasting"],
#     "race": ["human"],
#     "role": ["innkeeper"]}}
#  ]}
# ///
