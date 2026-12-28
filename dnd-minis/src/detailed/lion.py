"""Lion, Large, 50 mm base: a male lion stalking low across a rocky ledge, head lowered into its mane,
jaws open in a snarl, the left forepaw lifted mid-step.

Modelled at Medium scale on the Panther's body (`panther.py`: wolf leg kit, big-cat forearms and paws,
coiled hind legs, snarling feline head) and scaled up 1.9x onto a 50 mm base. The lion adds a heavy
mane of layered, swept locks (noise-displaced ellipsoid masses with directional ridges) framing the
head, over the shoulders and under the chest; a long tail; a broad rocky ledge base with a boulder, a gnawed
bone, grass tufts and pebbles.

Realism pass (#698): every feature-size clamp (`config.r_feature`, `config.r_haft`) is divided by the 1.9x
scale while the lion is built (`_true_scale`), so whisker roots, claws, teeth and grass blades come out at
the printer minimum instead of 1.9 times it. The tail is a lion's tail, not a hose: about a third as thick
at the root, tapering, hanging from the rump to the ground and lifting at the end into a black tuft (a
pointed brush scored into strands). The mane locks are swept and irregular instead of evenly spaced
radial ridges: the lock phase is warped by noise and runs back along the neck, the lock depth and width
vary from clump to clump, and pointed lock ends break the mane's outline at the cheeks, throat and
shoulders. The boulder is a fractured rock (an ellipsoid cut by tilted planes into flat facets with
rounded arrises, a crack and spalled chips at its foot) instead of a blob.

Engraved HP 26 (SRD 5.1 Lion).

Conventions: millimetres, Z up, the lion faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Lion", "diam": 50.0, "size": "L", "height": 22.0, "color": (196, 160, 98)}
TAGS = {"category": "monster", "race": "lion", "creature_type": "beast", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["bone"], "armor": "none",
        "features": ["mane", "snarl", "fangs", "whiskers", "tail tuft"], "pose": "stalking low, paw raised"}
INFO = {}


def build():
    return rustmodel.build("lion", INFO)  # dnd-models/src/models/lion.rs


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lion.py",
#  "items": [
#   {"id": "detail:lion", "name": "Lion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "hp": 26, "armor_class": 12, "challenge": 1.0, "stat_block": "Lion (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain"],
#     "features": ["fangs", "mane", "snarl", "tail tuft", "whiskers"],
#     "gear": ["bone"],
#     "pose": ["stalking low, paw raised"],
#     "race": ["lion"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
