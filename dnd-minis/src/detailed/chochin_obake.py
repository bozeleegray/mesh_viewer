"""Chochin-obake, Medium, 25 mm base: the paper-lantern ghost of Japanese folklore, one of the tsukumogami
(household things that come alive after a hundred years). An old paper lantern hangs from a bent bamboo pole
on a night street; its paper has split along the ribs into a wide grinning mouth, one great eye has opened
above the split while a second, small one stays squeezed shut, and a long tongue lolls out of the tear and
down to lick the cobbles. The candle still burns inside the mouth.

Built directly as one signed-distance field in the 25 mm frame: the barrel-shaped lantern body with raised
bamboo ribs, the paper sagging slightly between them with a fibrous grain, pasted repair patches and a small
tear; flat lacquered hoop bands top and bottom, closed by a flat lid with a handle boss and a base board; a
ragged mouth cut through the paper with torn corners curling outward, torn strips hanging from the upper lip
and a candle flame inside; one bulging eye with a lid, a crease, veins and a pupil, and a second small eye
squeezed shut; the tongue, a smooth tapered sweep that reaches the ground and carries the lantern's weight for
printing; and a node-ringed bamboo pole with branch stubs and fibre grooves, planted behind and bent over with
a hook.

Base (cobblestone): a night street with a dropped straw sandal (plaited sole, thong post, straps).

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Chochin-obake", "diam": 25.0, "size": "M", "height": 19.0, "color": (222, 176, 112)}
TAGS = {"category": "monster", "race": "chochin-obake", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["bamboo pole", "candle"], "armor": "none",
        "features": ["paper lantern", "one great eye", "squinting eye", "split mouth", "long tongue", "tsukumogami"],
        "pose": "hanging from a bent pole, tongue lolling to the ground"}
INFO = {}


def build():
    return rustmodel.build("chochin_obake", INFO)  # dnd-models/src/models/chochin_obake.rs


def measure_height(m):
    """Top of the bent bamboo pole above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chochin_obake.py",
#  "items": [
#   {"id": "detail:chochin_obake", "name": "Chochin-obake", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/chochin_obake.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["long tongue", "one great eye", "paper lantern", "split mouth", "squinting eye", "tsukumogami"],
#     "gear": ["bamboo pole", "candle"],
#     "origin": ["japanese"],
#     "pose": ["hanging from a bent pole, tongue lolling to the ground"],
#     "race": ["chochin-obake"],
#     "role": ["haunt"]}}
#  ]}
# ///
