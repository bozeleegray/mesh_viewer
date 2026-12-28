"""Cat-sìth, Medium, 25 mm base: the fairy cat of Scottish folklore (and of the Irish, as the cat sídhe), a
black cat as large as a dog with one white spot on its breast. It was said to steal the soul of a corpse before the
gods could claim it, so the dead were watched night and day (the Feill Fadalach) until burial, with music and games
to keep the cat's mind off its errand; on Samhain a saucer of milk left by the door earned its blessing. Here the
watchers have fled: it stands on the breast of the dead, back arched and every hair on end, drawing the soul out of
the open mouth.

Cat: lofted trunk (`ahuizotl.Loft`) bent into a high arch over legs drawn together, a broad, short-muzzled head turned
to its left with the ears flat and the jaws wide. Coat: pointed locks (`ahuizotl._lock`) lying down the flanks and
legs, rising toward the spine into a standing crest, and flaring off the bottle-brush tail. The white spot is a
bib of broad smooth locks on the breast, raised so it can be picked out in paint.

Base (flagstone): a panelled kist with iron straps; the corpse on it in a winding sheet tied at neck, knees and ankles, the
sheet hanging in folds over the sides; the soul, a wisp with a small wailing face; a saucer of milk, a candlestick
knocked over, and the watchers' fiddle left leaning on a creepie stool.

FDM: thicker lock tips, teeth, ears, claws, ties and fiddle neck; no nail heads on the straps.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up. Modelled facing -Y, x > 0 its left side, then the whole scene is turned TURN degrees,
so that the arch of the back shows from the front.
"""
from detailkit import rustmodel

META = {"name": "Cat-sith", "diam": 25.0, "size": "M", "height": 16.0, "color": (92, 92, 106)}
TAGS = {"category": "monster", "race": "cat-sith", "creature_type": "fey", "role": "fairy cat",
        "weapons": ["bite", "claws"], "gear": ["saucer of milk", "fiddle", "candlestick"], "armor": "none",
        "features": ["black cat", "white breast spot", "arched back", "bristling fur", "raised tail", "fangs",
                     "laid-back ears", "shrouded corpse", "stolen soul", "coffin chest"],
        "pose": "arched on a corpse, hair on end, drawing out its soul"}
INFO = {}


def build():
    return rustmodel.build("cat_sith", INFO)  # dnd-models/src/models/cat_sith.rs


def measure_height(m):
    """Top of the arched back above the base top (crest and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cat_sith.py",
#  "items": [
#   {"id": "detail:cat_sith", "name": "Cat-sith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/cat_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills"],
#     "features": ["arched back", "black cat", "bristling fur", "coffin chest", "fangs", "laid-back ears", "raised tail", "shrouded corpse", "stolen soul", "white breast spot"],
#     "gear": ["candlestick", "fiddle", "saucer of milk"],
#     "origin": ["irish", "scottish"],
#     "pose": ["arched on a corpse, hair on end, drawing out its soul"],
#     "race": ["cat-sith"],
#     "role": ["fairy cat"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
