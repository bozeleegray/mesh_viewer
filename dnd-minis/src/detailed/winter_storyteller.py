"""Winter Storyteller (#1793), Medium NPC, 25 mm base: an old woman hooks her hands over the oil lamp to make a monster on the
wall, and the monster has stood up. It leans over her from behind with the same hooked hands and a grin of its own. She has
not noticed. The two carvings that act out the story have: the hunter and the bear cling to each other.

Tattooed chin, lined face, white hair in two beaded braids, blanket with a zigzag border, fur collar and cuffs. The shadow is
a sheet that grows out of the blanket's hem, its eyes and mouth cut right through. Base: a fur rug on trodden snow, a half-moon
soapstone lamp with a row of flames, a string of story charms, a cup.

NPC of the Communal Snow Dome (`village:arctic_great_dome`); the SRD has no storyteller, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Winter Storyteller", "diam": 25.0, "size": "M", "height": 37.0, "color": (142, 150, 164)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "storyteller", "armor": "none", "weapons": [],
        "gear": ["soapstone lamp", "story string", "blanket", "carved figures", "cup"],
        "features": ["living shadow", "tattooed chin", "beaded braids", "fur rug", "carved bear", "carved hunter"],
        "pose": "sitting with hands hooked over a lamp, her shadow rising behind her"}


def build():
    return rustmodel.build("winter_storyteller")  # dnd-models/src/models/winter_storyteller.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/winter_storyteller.py",
#  "items": [
#   {"id": "detail:winter_storyteller", "name": "Winter Storyteller", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 37.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["beaded braids", "carved bear", "carved hunter", "fur rug", "living shadow", "tattooed chin"],
#     "gear": ["blanket", "carved figures", "cup", "soapstone lamp", "story string"],
#     "pose": ["sitting with hands hooked over a lamp, her shadow rising behind her"],
#     "race": ["human"],
#     "role": ["storyteller"]}}
#  ]}
# ///
