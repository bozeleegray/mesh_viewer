"""Sky Shaman (#1844), human, Medium NPC, 25 mm base: she whirls on one foot, the drum above her head, until the ribbons of
her robe stand straight out. A marmot had its teeth in one of them when it began; it has not let go.

- Pose: turning on the right foot, the left one kicked up behind her; the left hand holds the drum by the bar at its back,
  the right one strikes it with the beater.
- Clothes: side-fastened robe whose skirt has opened to a bell, sewn with bronze mirrors; headband with owl feathers; the
  cords of the mask are blown aside and show one eye and a grin; a plait flies out behind her.
- Base: grass with the ring her heel has worn, a small cairn with three scarves on a pole, a smoking bowl. The smoke
  carries the marmot.

NPC of the Sky Shaman's Tent (`village:steppe_shaman_tent`); the SRD has no sky shaman, so the base carries the Druid
stand-in (HP 27).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Sky Shaman", "diam": 25.0, "size": "M", "height": 23.6, "color": (62, 104, 160)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "shaman", "armor": "none",
        "weapons": [], "gear": ["frame drum", "drum beater", "bronze mirrors", "ribbon robe", "fringed mask"],
        "features": ["flying ribbons", "marmot", "owl feathers", "cairn", "blue scarves", "smoking bowl", "plait"],
        "pose": "whirling on one foot, beating a drum above her head"}
INFO = {}


def build():
    return rustmodel.build("sky_shaman", INFO)  # dnd-models/src/models/sky_shaman.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sky_shaman.py",
#  "items": [
#   {"id": "detail:sky_shaman", "name": "Sky Shaman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "hp": 27, "armor_class": 11, "challenge": 2.0, "stat_block": "Druid (SRD 5.1)", "engraved": "HP 27 (Druid)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["blue scarves", "cairn", "flying ribbons", "marmot", "owl feathers", "plait", "smoking bowl"],
#     "gear": ["bronze mirrors", "drum beater", "frame drum", "fringed mask", "ribbon robe"],
#     "pose": ["whirling on one foot, beating a drum above her head"],
#     "race": ["human"],
#     "role": ["shaman"]}}
#  ]}
# ///
