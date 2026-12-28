"""Assassin (#1100), Medium, 25 mm base: a hooded killer crouched astride the ridge of a tiled roof, a light crossbow
levelled at someone in the street below, a poisoned shortsword held up and back in the other hand. The gull on
the chimney has seen it all and shrieks for the whole street to hear.

- Pose: a deep crouch, left foot forward, both soles flat on the tiles, the body leaning out over the gable.
- Head: the bandits' deep hood and cloth mask, brows drawn down; a seam and creases over the crown of the hood, its cowl
  sagging in two rolls below the chin.
- Armour: a studded leather jerkin with a split skirt, three-lame shoulder guards, laced bracers and shin guards.
- Gear: a bandolier with four stoppered poison vials, a belt with a buckle and a pouch, a bolt case on the right hip,
  a thigh sheath with two throwing knives whose blades show through the leather.
- Cloak: caught by the wind, streaming back and to the right, with deep folds and a torn hem, a seam down the back and two
  stitched-on patches.
- Weapons: the crossbow has a laminated bow, a string drawn to the nut, a loaded bolt and a stirrup; the shortsword a
  fullered blade with poison running down it.
- Base: a gabled roof cut out by the base: rows of round-ended tiles, ridge caps, a brick gable with bargeboards and a
  round window, a brick chimney with a pot, and the climbing rope made fast round it. The order for the murder, a sheet
  with the target's crowned head crossed out, is pinned to the tiles with a third throwing knife. One tile has slipped
  out of its row. The gull stands in her nest on the chimney pot, beak wide open.

FDM: thicker blades, bow, string, straps and studs; the finest grooves, the creases of the hood and the stitches
left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); shortsword, light crossbow and poison from its stat block, studded
leather from the SRD 5.1 one. The sculpt is an original design.

Conventions: millimetres, Z up, the assassin faces -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Assassin", "diam": 25.0, "size": "M", "height": 31.0, "color": (104, 108, 122)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "assassin",
        "weapons": ["shortsword", "light crossbow", "throwing knives"],
        "gear": ["hood", "mask", "cloak", "poison vials", "bandolier", "belt pouch", "bolt case", "climbing rope",
                 "murder contract"],
        "armor": "leather", "features": ["tiled roof", "brick gable", "chimney", "wind-blown cloak", "patched cloak", "shrieking gull",
                                         "slipped tile"],
        "pose": "crouched astride a roof ridge, crossbow levelled, shortsword raised behind"}
INFO = {}


def build():
    return rustmodel.build("assassin", INFO)  # dnd-models/src/models/assassin.rs


def measure_height(m):
    """Crown of the skull above the base top (the hood and the sword rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/assassin.py",
#  "items": [
#   {"id": "detail:assassin", "name": "Assassin", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 97, "armor_class": 16, "challenge": 8.0, "stat_block": "Assassin (SRD 5.2)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "jungle", "sewer", "urban"],
#     "features": ["brick gable", "chimney", "patched cloak", "shrieking gull", "slipped tile", "tiled roof", "wind-blown cloak"],
#     "gear": ["bandolier", "belt pouch", "bolt case", "climbing rope", "cloak", "hood", "mask", "murder contract", "poison vials"],
#     "pose": ["crouched astride a roof ridge, crossbow levelled, shortsword raised behind"],
#     "race": ["human"],
#     "resistance": ["poison"],
#     "role": ["assassin"],
#     "weapons": ["light crossbow", "shortsword", "throwing knives"]}}
#  ]}
# ///
