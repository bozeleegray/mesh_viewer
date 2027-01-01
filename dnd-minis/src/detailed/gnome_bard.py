"""Gnome Bard (#28), Small, 25 mm base: a cheerful gnome bard playing a lute, the weight on the right
leg, the left heel raised with only the ball of the pointed shoe on the ground, hips cocked, the
shoulders leaning back a little and the head tilted, grinning.

Head: a big rounded nose, round rosy cheeks, a wide upturned smile, a short rounded beard with a curled
moustache, small pointed ears; a soft floppy cap with a band round the brow, the crown slumped to the
right, and a long feather rising from the band on the left side, sweeping back and curling at the tip
(barbs grooved on both faces).

Body: a doublet with a raised placket down the front carrying a row of buttons, quilted panes either side
(seams down the chest), padded wings round the armholes and a peascod point over the belt, a short flared skirt below the belt, puffed upper
sleeves with slashes showing puffs of the shirt beneath, fitted forearms with turned cuffs; a short cape
over the shoulders, fastened at each shoulder; hose and long pointed shoes with curled-up toes.

Lute: a pear-shaped bowl with a flat soundboard, a sound hole with a rosette ring, a bridge, a neck with
a raised fingerboard and fret lines, a pegbox bent sharply back with three tuning pegs on each side, and
four strings as 0.3 mm ridges from the bridge to the nut. The left hand wraps the neck from behind, its
fingers curling over the edge onto the strings; the right hand strums over the sound hole.
Cobblestone base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Gnome Bard", "diam": 25.0, "size": "S", "height": 19.0, "color": (150, 128, 118)}
TAGS = {"category": "hero", "race": "gnome", "creature_type": "humanoid", "role": "bard", "weapons": [],
        "gear": ["lute"], "armor": "none", "features": ["cap", "beard", "moustache", "pointed ears", "cape"],
        "pose": "playing music"}
INFO = {}


def build():
    return rustmodel.build("gnome_bard", INFO)  # dnd-models/src/models/gnome_bard.rs


def measure_height(m):
    """Crown of the skull above the base top (the cap and feather rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnome_bard.py",
#  "items": [
#   {"id": "detail:gnome_bard", "name": "Gnome Bard", "kind": "hero", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "cap", "cape", "moustache", "pointed ears"],
#     "gear": ["lute"],
#     "pose": ["playing music"],
#     "race": ["gnome"],
#     "role": ["bard"]}}
#  ]}
# ///
