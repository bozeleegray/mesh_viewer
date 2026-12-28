"""Camazotz, Medium, 25 mm base: the "death bat" of Maya (Latin American) mythology, a bat spirit in the service of the
lords of the underworld, Xibalba. In the Popol Vuh the Hero Twins spend a night in the House of Bats squeezed into their
blowguns; when Hunahpu puts his head out to see whether the sun has risen, Camazotz snatches it off, and it is carried
to the ballcourt.

Detail pass, sculpted from scratch:
- Pose: squatting like a gargoyle on the edge of a temple platform, wings mantled behind it, a flint knife drawn back in
  its right fist, and Hunahpu's head held out by the topknot in its left.
- Head: a leaf-nosed bat's, as in Classic Maya art: a tall ribbed nose leaf over a horseshoe pad, a wrinkled muzzle,
  the jaws wide open on long fangs, small eyes under a scowl, and huge cupped ears with cross ridges.
- Body: a barrel chest in shaggy fur with a ruff of separate locks, sinewy bare forearms and shins, and long-toed feet
  whose talons hook over the edge of the stone.
- Regalia: the collar of torn-out eyes that the bats of Maya vase painting wear, wristlets, and a loincloth with
  crossed bones.
- Wings: arm, wrist with thumb claw and three fingers; billowing membranes with tension ridges and torn, scalloped edges.
- Hunahpu's head: a sloping Maya forehead, shut eyes, slack mouth, ear flares, a bound topknot, a torn neck.
- Base: a two-stepped platform with a rack of carved skulls on its upper riser and stepped frets on the lower, chipped
  and cracked; the twin's blowgun and the rubber ball of the ballgame lie in front of it.
In FDM the fingers, claws, locks, membranes and blade are thicker, and the fine relief of the carving is simpler.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Camazotz", "diam": 25.0, "size": "M", "height": 20.7, "color": (112, 96, 90)}
TAGS = {"category": "monster", "race": "camazotz", "creature_type": "fiend", "role": "death bat",
        "weapons": ["flint knife", "bite", "claws"], "gear": ["severed head", "eyeball collar", "loincloth"], "armor": "none",
        "features": ["bat wings", "leaf nose", "enormous ears", "fangs", "claws", "severed head", "eyeball collar",
                     "blowgun", "rubber ball", "skull rack", "temple platform"],
        "pose": "squatting on a temple platform, knife drawn back, holding out a head"}
INFO = {}


def build():
    return rustmodel.build("camazotz", INFO)  # dnd-models/src/models/camazotz.rs


def measure_height(m):
    """Crown of the skull above the base top (ears and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camazotz.py",
#  "items": [
#   {"id": "detail:camazotz", "name": "Camazotz", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.7, "preview": "dnd-minis/previews/detail/camazotz.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["caves", "underdark"],
#     "features": ["bat wings", "blowgun", "claws", "enormous ears", "eyeball collar", "fangs", "leaf nose", "rubber ball", "severed head", "skull rack", "temple platform"],
#     "gear": ["eyeball collar", "loincloth", "severed head"],
#     "origin": ["latin american"],
#     "pose": ["squatting on a temple platform, knife drawn back, holding out a head"],
#     "race": ["camazotz"],
#     "role": ["death bat"],
#     "weapons": ["bite", "claws", "flint knife"]}}
#  ]}
# ///
