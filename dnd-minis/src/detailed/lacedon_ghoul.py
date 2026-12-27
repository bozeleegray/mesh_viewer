"""Lacedon Ghoul, Medium, 25 mm base: a drowned ghoul of the sea squatting on the keel of a capsized rowing boat, one
webbed claw hooked over the keel between its feet, the other reaching down for whoever is still in the water.

Pose: a gargoyle squat across the hull, knees up and out, the back hunched, the head thrust out past the knees with
the jaw hanging open. The right arm is planted on the keel; the left reaches out and forward, fingers spread.

Anatomy: the swept-section kit of the Ghoul (`ghoul._Seg`, `_foot`, `_head`) and the arm of the Ghast Gravecaller, with
what the sea has done to it: a rayed sail of a fin down the spine, fins on the forearms and calves, a rayed fan in
place of each pointed ear, webbing between the fingers, gill slits on the neck and
barnacles on the shoulder. A net with cork floats is wound round its hips and trails down the strakes, and
strands of kelp hang from the neck.

Base: rippled sea (built here, not one of the textured tops). The boat is clinker-built and lies keel up with a hole
stove in the planking; a drowned sailor's arm reaches out of the water by the bow, and an oar floats alongside.

No SRD stat block: the base carries the name only.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lacedon Ghoul", "diam": 25.0, "size": "M", "height": 17.0, "color": (118, 150, 146)}
TAGS = {"category": "monster", "race": "ghoul", "creature_type": "undead", "role": "monster",
        "weapons": ["claws", "bite"], "gear": ["fishing net", "cork floats", "capsized boat", "oar"], "armor": "none",
        "features": ["bald", "open mouth", "claws", "rot", "hunched", "dorsal fin", "fin ears", "forearm fins",
                     "webbed hands", "gills", "barnacles", "seaweed", "drowned sailor"],
        "pose": "squatting on a capsized boat, reaching down"}
INFO = {}


def build():
    return rustmodel.build("lacedon_ghoul", INFO)  # dnd-models/src/models/lacedon_ghoul.rs


def measure_height(m):
    """Top of the skull above the base top (crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lacedon_ghoul.py",
#  "items": [
#   {"id": "detail:lacedon_ghoul", "name": "Lacedon Ghoul", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["coast", "swamp", "water"],
#     "features": ["bald", "barnacles", "claws", "dorsal fin", "drowned sailor", "fin ears", "forearm fins", "gills", "hunched", "open mouth", "rot", "seaweed", "webbed hands"],
#     "gear": ["capsized boat", "cork floats", "fishing net", "oar"],
#     "pose": ["squatting on a capsized boat, reaching down"],
#     "race": ["ghoul"],
#     "role": ["monster"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
