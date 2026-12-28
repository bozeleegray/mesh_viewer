"""Tzitzimitl, Medium, 25 mm base: a star demon of Aztec myth, crawling head first down the stone of an eclipsed sun.

The Tzitzimimeh were the stars seen round the sun in an eclipse, skeletal women with clawed hands and feet, in skirts
bordered with skulls and crossed bones. If the bow fire of the New Fire ceremony could not be lit at the end of a 52-year
round, they would climb down head first out of the sky and devour the last of men.

Detail pass, sculpted from scratch:
- Pose: she comes over the rim of a standing sun stone like a spider, spine to the viewer, knees splayed above it, one
  foot still on the rim and the other gripping the face. Her head is craned back to look out, the jaws gaping. One hand
  closes on the fire board and puts the new fire out, the other rakes forward.
- Body: skull with a flint knife for a tongue, a brow band of star eyes and dishevelled curling hair; a knobbed spine, shoulder
  blades and separate ribs; small skulls at the knees and elbows, as the codices draw them; talons for hands and feet.
- Dress: a necklace of hearts and a severed hand; a skirt that trails over the rim and down the back of the stone, with
  skull-and-crossbones panels and a hem of shells, tied by a belt with a skull at the back.
- Sun stone: bands of rays, star eyes and day signs in front; behind, a rayed sun with the moon across it. The rim is
  broken and the stone cracked.
- Base: a stepped plinth on the temple floor, the altar of the new fire with its board and drill, a tipped bowl of
  hearts, an obsidian-edged club and a skull.
In FDM the bones, hair and cloth are thicker, the ribs and fingers fewer and the small skulls simpler.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, the stone faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Tzitzimitl", "diam": 25.0, "size": "M", "height": 24.9, "color": (206, 198, 182)}
TAGS = {"category": "monster", "race": "tzitzimitl", "creature_type": "undead", "role": "star demon",
        "weapons": ["claws", "flint tongue"], "gear": ["skirt", "necklace of hearts"], "armor": "none",
        "features": ["skeleton", "skirt", "skull and crossbones", "claws", "fire drill", "sun stone"],
        "pose": "crawling head first down an eclipsed sun stone, one claw on the new fire"}
INFO = {}


def build():
    return rustmodel.build("tzitzimitl", INFO)  # dnd-models/src/models/tzitzimitl.rs


def measure_height(m):
    """Highest point (the raised knee) above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tzitzimitl.py",
#  "items": [
#   {"id": "detail:tzitzimitl", "name": "Tzitzimitl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.9, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["claws", "fire drill", "skeleton", "skirt", "skull and crossbones", "sun stone"],
#     "gear": ["necklace of hearts", "skirt"],
#     "origin": ["latin american"],
#     "pose": ["crawling head first down an eclipsed sun stone, one claw on the new fire"],
#     "race": ["tzitzimitl"],
#     "region": ["aztec"],
#     "role": ["star demon"],
#     "weapons": ["claws", "flint tongue"]}}
#  ]}
# ///
