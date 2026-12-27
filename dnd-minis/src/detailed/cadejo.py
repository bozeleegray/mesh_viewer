"""Cadejo, Large, 50 mm base: the night spirit of Central American and Mexican (Latin American) folklore, a
huge, shaggy black dog that wanders isolated roads at night. The black cadejo is described as a large
black dog with red eyes like embers that drags heavy chains; Costa Rican versions add goat legs and
jaguar teeth, and its footsteps sound like a goat's. Here it stalks along a lonely road, head low and
jaws parted, a heavy chain hanging from its neck and trailing behind it in the dust.

Body on the Cù-sìth's frame (`cu_sith.py`): the Dire Wolf's legs and regional lock fur (`dire_wolf.py`)
and the Wolf's long head (`wolf.py`), with the coat shaggy all over (thick, very long black fur).

Built here:
- Head: lowered and thrust forward, the jaws open; long upper fangs (the jaguar teeth) and domed eyes
  standing proud of the sockets (to paint as embers).
- Goat hooves in place of paws: a cloven hoof of two claws with a cleft between them and two dewclaws
  behind, on a slender pastern.
- The chain: a loop of heavy links round the neck, sunk into the ruff; a length of chain hangs from it
  outside the left foreleg to the ground and trails back along the road.
- The tail: thick and shaggy, hanging low behind.
- Ground (earth base): the road, with two cart ruts, cloven goat prints behind the hound, a roadside
  wooden cross on a cairn of stones (in a Costa Rican tale the cross drives the cadejo away) and a dropped
  bottle (in Guatemala and El Salvador the white cadejo guards drunkards on the road).

FDM: shallower lock tiers in the fur, a heavier chain wire, and the chain and bottle sunk a little
deeper into the ground.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cadejo", "diam": 50.0, "size": "L", "height": 30.0, "color": (62, 62, 68)}
TAGS = {"category": "monster", "race": "cadejo", "creature_type": "fiend", "role": "night spirit",
        "weapons": ["bite"], "gear": ["chain"], "armor": "none",
        "features": ["giant dog", "shaggy coat", "ember eyes", "goat hooves", "fangs", "chain", "fur", "road", "cross"],
        "pose": "stalking, head low, jaws parted"}
INFO = {}


def build():
    return rustmodel.build("cadejo", INFO)  # dnd-models/src/models/cadejo.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cadejo.py",
#  "items": [
#   {"id": "detail:cadejo", "name": "Cadejo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/cadejo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["grassland", "hills"],
#     "features": ["chain", "cross", "ember eyes", "fangs", "fur", "giant dog", "goat hooves", "road", "shaggy coat"],
#     "gear": ["chain"],
#     "origin": ["latin american"],
#     "pose": ["stalking, head low, jaws parted"],
#     "race": ["cadejo"],
#     "role": ["night spirit"],
#     "weapons": ["bite"]}}
#  ]}
# ///
