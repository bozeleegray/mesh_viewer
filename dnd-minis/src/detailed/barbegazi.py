"""Barbegazi (#2741), Small, 25 mm base: the "frozen beard" (barbe glacée) of Alpine folklore, a white-furred mountain spirit of the French
and Swiss Alps with a beard of icicles and enormous feet, on which it skis. It comes out with the first heavy snow, whistles before
avalanches and brings lost sheep home.

- Barbegazi: skis downhill on its bare feet, knees bent, arms flung wide, thumbs up, laughing. Toes curled up like the tips of skis; the
  beard, moustache and ears are blown aside, with ice in the beard, in the moustache and under the arms.
- A lost lamb on its shoulders, which wears its knitted hat, holds on by its eyebrows, and bleats for joy with its tongue flying.
- A fir on the slope with one ski track on each side of it. Behind it the human skier stands head first in the snow, boots in the air,
  a broken ski still on one of them.
- A marmot has come out of the snow and holds up a board: 10.
- Base: a snow slope with the tracks of the great feet, spray at the toes, rock at the back.

FDM: thicker fingers, icicles, ski, board and tips, fewer locks, curls and strands, larger pupils and grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, down the slope; fir and skier at +X, marmot at -X.
"""
from detailkit import rustmodel

META = {"name": "Barbegazi", "diam": 25.0, "size": "S", "height": 28.7, "color": (214, 224, 232)}
TAGS = {"category": "monster", "race": "barbegazi", "creature_type": "fey", "role": "mountain spirit", "armor": "none",
        "weapons": ["none"], "gear": ["knitted hat", "broken ski", "score board"],
        "features": ["beard of icicles", "enormous feet", "white fur", "lamb on its shoulders", "marmot", "fir", "skier head first in the snow"],
        "pose": "skiing downhill on its own feet, arms flung wide"}
INFO = {}


def build():
    return rustmodel.build("barbegazi", INFO)  # dnd-models/src/models/barbegazi.rs


def measure_height(m):
    """Pompom of the lamb's hat above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barbegazi.py",
#  "items": [
#   {"id": "detail:barbegazi", "name": "Barbegazi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 28.7, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "forest", "hills", "mountain"],
#     "features": ["beard of icicles", "enormous feet", "fir", "lamb on its shoulders", "marmot", "skier head first in the snow", "white fur"],
#     "gear": ["broken ski", "knitted hat", "score board"],
#     "origin": ["germanic"],
#     "pose": ["skiing downhill on its own feet, arms flung wide"],
#     "race": ["barbegazi"],
#     "region": ["alpine"],
#     "role": ["mountain spirit"]}}
#  ]}
# ///
