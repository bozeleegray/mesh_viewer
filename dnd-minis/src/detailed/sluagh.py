"""Sluagh, Medium, 25 mm base: the host of the unforgiven dead in Scottish and Irish folklore (the sluagh na
marbh), restless souls that fly from the west at night in a great flock like starlings or crows, seeking the
dying. They come in through west-facing windows to carry a soul away, which is why west windows were kept shut
where someone lay ill. Here the host streams up out of the moor in a twisting column of rags, crow-spirits,
faces and reaching arms, and the foremost of them, a gaunt, winged corpse, has hooked its claws over the wall
of a ruined cottage beside the open west window.

Lead figure on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face
details), lean and stooped forward, turned to its right toward the window; it has no legs: below the waist it
is a tattered shroud that streams down into the column.
- Face: a skull-like face with deep, empty eye sockets under a heavy brow, a hollow nose, sunken cheeks and a
  gaping mouth; long lank hair blown back.
- Body: an emaciated chest with the ribs showing, a sunken belly, rags of the shroud over its shoulders.
- Wings: ragged crow wings raised behind it, each a wing bone with a fan of long primaries and secondaries
  joined by a thin vane (`membrane.membrane_ops`) with a scalloped, torn edge, some feathers broken short.
- Hands: the Ghoul's long, taloned hands; the right one hooked over the top of the cottage wall, the left
  reaching forward.
- The host: a whirling column of four twisted strands of rag, with five crow-spirits flying round it, three
  gaunt faces pressing out of it and two thin arms reaching from it.

Base (rocky): the moor, with a ruined drystone cottage wall on its right holding the open west window (stone
sill and lintel, a wooden shutter hanging open from its hinge), and rubble at the foot of the wall.

FDM: thicker vanes, feathers, strands, sill and shutter; the shutter has no plank grooves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Sluagh", "diam": 25.0, "size": "M", "height": 26.0, "color": (92, 96, 108)}
TAGS = {"category": "monster", "race": "sluagh", "creature_type": "undead", "role": "host of the dead",
        "weapons": ["claws"], "gear": ["shroud"], "armor": "none",
        "features": ["crow wings", "skull face", "emaciated", "flock of spirits", "crow spirits", "faces of the dead",
                     "west window", "ruined cottage"],
        "pose": "streaming up from the moor in a column of the host, claws hooked over a cottage wall by the west window"}


def build():
    return rustmodel.build("sluagh")  # dnd-models/src/models/sluagh.rs


def measure_height(m):
    """Top of the raised wings above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sluagh.py",
#  "items": [
#   {"id": "detail:sluagh", "name": "Sluagh", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/sluagh.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "hills", "ruins", "shadowfell"],
#     "features": ["crow spirits", "crow wings", "emaciated", "faces of the dead", "flock of spirits", "ruined cottage", "skull face", "west window"],
#     "gear": ["shroud"],
#     "origin": ["irish", "scottish"],
#     "pose": ["streaming up from the moor in a column of the host, claws hooked over a cottage wall by the west window"],
#     "race": ["sluagh"],
#     "role": ["host of the dead"],
#     "weapons": ["claws"]}}
#  ]}
# ///
