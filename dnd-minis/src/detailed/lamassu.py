"""Lamassu, Large, 50 mm base: the winged, human-headed bull that guards the gates of Assyria, standing on its
inscribed plinth.

Detail pass: a figure of its own after the gate statues of Khorsabad, no longer the Horse kit with a bare neck, a
small head and the Gynosphinx's wings.
- Body: a heavy bull with shoulder, forearm and thigh muscles, engraved ribs, cloven hooves with dewclaws, and
  the statues' five legs: two forelegs side by side from the front, a third behind them, so that it strides
  when seen from its left.
- Fleece: rows of spiral curls on the breast, along the belly, the spine and the haunches; a plaited, tufted tail.
- Wings: upright and swept back, three tiers of separate feathers with quills and barbs, scales over the shoulder.
- Head: joined brows, lidded almond eyes, a curved nose, a moustache and a faint smile; a squared beard of plaits
  and curl rows; hair falling to a roll of curls on each shoulder; bull's ears with pendants; a tall crown with
  three pairs of horns, a band of rosettes and a row of feathers on top.

Base (flagstone): a plinth with a line of cuneiform round it and one broken corner, a clay tablet, an offering
bowl and a fallen block carved with a rosette.

Mythological guardian (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Lamassu", "diam": 50.0, "size": "L", "height": 44.0, "color": (196, 176, 136)}
TAGS = {"category": "monster", "race": "lamassu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["hooves"], "gear": ["horned crown"], "armor": "none",
        "features": ["feathered wings", "human head", "curled beard", "horned crown", "five legs", "cuneiform plinth"],
        "pose": "standing guard"}
INFO = {}


def build():
    return rustmodel.build("lamassu", INFO)  # dnd-models/src/models/lamassu.rs


def measure_height(m):
    """Top of the head above the base top (crown and wings excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamassu.py",
#  "items": [
#   {"id": "detail:lamassu", "name": "Lamassu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "urban"],
#     "features": ["cuneiform plinth", "curled beard", "feathered wings", "five legs", "horned crown", "human head"],
#     "gear": ["horned crown"],
#     "origin": ["mesopotamian"],
#     "pose": ["standing guard"],
#     "race": ["lamassu"],
#     "role": ["guardian"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
