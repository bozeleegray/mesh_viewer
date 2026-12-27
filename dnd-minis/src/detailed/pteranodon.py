"""Pteranodon (#2047), Medium, 25 mm base: a tug-of-war over a fish. The pteranodon has landed on a sea stack with its catch, wings
thrown open, braced against the rock. An octopus in the surf below has one arm wound round its beak and another round the
fish's tail, and hauls the other way. A shore crab with raised claws looks on.

Pteranodon: a short, deep trunk with a pelt of short fibers, an S-bent neck; a long toothless beak with horny edges, the eye
under a scowling lid, the sunken opening before it, a tall blade of a crest. Wings: skin from the arm and the long, jointed
wing finger to the flank and the ankle, with stiffening fibers fanning out to a hollowed free edge; a small skin before the
elbow; three clawed fingers. Four clawed toes on each foot, laid on the rock.
Fish: scales, gill covers, back and tail fins. Octopus: warty mantle, slit pupils, eight arms with two rows of suckers.

Base: layered rock with barnacles, mussels and a starfish, waves running round it.

Engraved HP 13 (SRD 5.1 Pteranodon).

Conventions: millimeters, Z up, the pteranodon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pteranodon", "diam": 25.0, "size": "M", "height": 25.2, "color": (150, 132, 112)}
TAGS = {"category": "monster", "race": "pteranodon", "creature_type": "beast", "role": "beast",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["pterosaur", "dinosaur", "crest", "toothless beak", "spread wings", "wing membranes",
                     "fish", "octopus", "crab", "sea stack", "barnacles", "mussels", "starfish", "waves"],
        "pose": "braced on a sea stack with wings thrown open, in a tug-of-war with an octopus over a fish"}
_INFO = {}


def build():
    return rustmodel.build("pteranodon", _INFO)


def measure_height(m):
    """Top of the crest above the base top."""
    return _INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pteranodon.py",
#  "items": [
#   {"id": "detail:pteranodon", "name": "Pteranodon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.6, "preview": "dnd-minis/previews/detail/pteranodon.jpg", "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Pteranodon (SRD 5.2)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast"],
#     "features": ["crest", "dinosaur", "fish", "folded wings", "kelp", "pebbles", "pterosaur", "rock", "scallop shells", "toothless beak", "wing membranes"],
#     "pose": ["landed on all fours with wings folded, neck raised, head turned, a fish in its beak"],
#     "race": ["pteranodon"],
#     "role": ["beast"],
#     "weapons": ["bite"]}}
#  ]}
# ///
