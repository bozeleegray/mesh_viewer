"""Kapre, Large, 50 mm base: the cigar-smoking tree giant of Philippine folklore, a huge, dark, hairy man who
lives in balete (strangler fig), acacia and mango trees. He sits up there in the evening with an enormous cigar,
and people passing below see its glow and smell the smoke; he plays tricks on travellers and makes them lose
their way in the woods, but may also befriend someone or follow a woman he loves for all her life. Here he sits
at his ease on a root of his balete with his back against the trunk, one foot drawn up, one hand on his knee,
drawing on the cigar, while the traveller he has just scared off has left a hat and a knife at his feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), long-armed, broad and pot-bellied.
- Coat: overlapping fur locks lying down the body and limbs (`bugbear.LockFur`), with longer free locks on the
  shoulders, upper arms, forearms and shins; bare face, hands and feet.
- Head: heavy brow, small deep eyes, broad flat nose, thick lips closed on the cigar, big ears; a wild mane to
  the shoulders and a full beard.
- Cigar: a fat roll of tobacco leaf with a spiral seam and a ragged, glowing end, held in the right fist.
- Dress: a bahag (loincloth) with a hanging front flap, and the belt that in some tales makes him invisible.

Base (earth): the balete, a hollow lattice of fused roots round the trunk, with buttresses, a limb that has let
down aerial roots to the ground, and a splintered top; a salakot (the wide conical hat), a bolo knife stuck in
the ground, two stubbed-out cigars and stones.

FDM: thicker lock tips, hat brim and knife; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Kapre", "diam": 50.0, "size": "L", "height": 36.0, "color": (98, 78, 62)}
TAGS = {"category": "monster", "race": "kapre", "creature_type": "giant", "role": "tree-dwelling trickster",
        "weapons": ["fists"], "gear": ["cigar", "loincloth", "belt"], "armor": "none",
        "features": ["shaggy hair", "wild mane", "beard", "giant cigar", "balete tree", "aerial roots",
                     "salakot hat", "bolo knife"],
        "pose": "seated on a root against a balete tree, smoking, one foot drawn up"}
INFO = {}


def build():
    return rustmodel.build("kapre", INFO)  # dnd-models/src/models/kapre.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kapre.py",
#  "items": [
#   {"id": "detail:kapre", "name": "Kapre", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["forest", "jungle"],
#     "features": ["aerial roots", "balete tree", "beard", "bolo knife", "giant cigar", "salakot hat", "shaggy hair", "wild mane"],
#     "gear": ["belt", "cigar", "loincloth"],
#     "origin": ["philippine"],
#     "pose": ["seated on a root against a balete tree, smoking, one foot drawn up"],
#     "race": ["kapre"],
#     "role": ["tree-dwelling trickster"],
#     "weapons": ["fists"]}}
#  ]}
# ///
