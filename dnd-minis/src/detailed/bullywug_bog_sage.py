"""Bullywug Bog Sage, Medium, 25 mm base: a fat old toad-mystic holding court on a giant toadstool, calling a
spout of bog water up out of its open left palm.

Body: the Bullywug's anatomy kit (`detailed/bullywug.py`: swept frog legs, webbed feet, wide toad head, warty
skin displaced into the surface) in a new, seated and much heavier build: a great belly resting on the thighs,
knees up beside it, both webbed feet flat on the mud. A wispy moss beard hangs from the chin down the belly.

Dress: a tilted lily-pad hat, notched and veined with a turned-up rim and an open lotus on it; a mantle of two
tiers of overlapping reed strips over the back, falling onto the toadstool; a rope belt with a loincloth.

Right hand: a driftwood staff planted in the mud, a vine winding up it, three root claws closed round a
will-o'-wisp orb. Left hand: palm up with splayed, padded fingers under a twisting funnel of water that breaks into a splash crown.

Base: earth, with the toadstool (warted cap, gills, skirted stem), a small frog on a lily pad listening to the
lesson, a reed bed, two young toadstools and pebbles.

No SRD stat block, so the base carries the name only.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bullywug Bog Sage", "diam": 25.0, "size": "M", "height": 19.6, "color": (104, 132, 92)}
TAGS = {"category": "monster", "race": "bullywug", "creature_type": "fey", "role": "caster",
        "weapons": ["driftwood staff"],
        "gear": ["lily-pad hat", "lotus", "reed mantle", "rope belt", "wisp orb", "toadstool",
                 "lily pad", "reed bed"],
        "armor": "none",
        "features": ["warts", "moss beard", "pot belly", "webbed feet", "bulging eyes", "throat sac", "wide mouth",
                     "water spout", "small frog"],
        "pose": "seated on a toadstool, conjuring water"}
INFO = {}


def build():
    return rustmodel.build("bullywug_bog_sage", INFO)  # dnd-models/src/models/bullywug_bog_sage.rs


def measure_height(m):
    """Top of the eyes above the base top (hat and staff rise higher)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bullywug_bog_sage.py",
#  "items": [
#   {"id": "detail:bullywug_bog_sage", "name": "Bullywug Bog Sage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.6, "preview": "dnd-minis/previews/detail/bullywug_bog_sage.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["swamp", "water"],
#     "features": ["bulging eyes", "moss beard", "pot belly", "small frog", "throat sac", "warts", "water spout", "webbed feet", "wide mouth"],
#     "gear": ["lily pad", "lily-pad hat", "lotus", "reed bed", "reed mantle", "rope belt", "toadstool", "wisp orb"],
#     "pose": ["seated on a toadstool, conjuring water"],
#     "race": ["bullywug"],
#     "role": ["caster"],
#     "weapons": ["driftwood staff"]}}
#  ]}
# ///
