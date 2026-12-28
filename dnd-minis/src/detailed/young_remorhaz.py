"""Young Remorhaz, Large, 50 mm base: it has come up through the ice of a frozen lake under a loaded sled.

Detail pass, sculpted from scratch:
- Pose: one long body stitched through the ice. The front bursts out of the largest hole and bends over to strike, a hump of the
  back arches out behind it, and the tail whips up through a third hole at its left side.
- Body: a flattened centipede. Every segment has a back plate that overlaps the next one, with a raised rim, a keel and two
  sutures; soft, wrinkled flanks with a breathing pore; and a belly plate. Two rows of ribbed heat plates stand along the back.
- Legs: a long, jointed, dagger-tipped pair on every segment, moving in a wave; those near the ice are planted on it.
- Head: a broad shield with budding frill spines, faceted eyes under hooded brows, saw-edged sickle mandibles thrown wide, a gaping
  mouth with teeth in three rows, feelers under the jaw and long beaded antennae.
- Base: a sheet of ice with real thickness, broken through to rippled water, slabs heaved up round the holes, cracks and snow. A
  sled stands on end in a crack with its load still lashed on, and the driver's boot prints run off the edge.
The FDM build has thicker plates, legs, teeth and antennae, and leaves out the finest relief.

Engraved HP 93 (Young Remorhaz, Monster Manual 2014). The adult is in remorhaz.py; no geometry is shared.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Young Remorhaz", "diam": 50.0, "size": "L", "height": 33.2, "color": (190, 110, 70)}
TAGS = {"category": "monster", "race": "remorhaz", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "mandibles"], "gear": ["sled"], "armor": "none",
        "features": ["segmented body", "many legs", "heat plates", "mandibles", "antennae", "broken ice"],
        "pose": "breaching through lake ice in three places, bending down to strike"}
INFO = {}


def build():
    return rustmodel.build("young_remorhaz", INFO)  # dnd-models/src/models/young_remorhaz.rs


def measure_height(m):
    """Top of the head shield above the base top (antennae excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_remorhaz.py",
#  "items": [
#   {"id": "detail:young_remorhaz", "name": "Young Remorhaz", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.2, "preview": "dnd-minis/previews/detail/young_remorhaz.jpg", "hp": 93, "armor_class": 14, "challenge": 5.0, "stat_block": "Young Remorhaz (Monster Manual 2014)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["fire", "piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["antennae", "broken ice", "heat plates", "mandibles", "many legs", "segmented body"],
#     "gear": ["sled"],
#     "immunity": ["cold", "fire"],
#     "pose": ["breaching through lake ice in three places, bending down to strike"],
#     "race": ["remorhaz"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "mandibles"]}}
#  ]}
# ///
