"""Sea Hag, Medium, 25 mm base: a withered, fish-like crone of the drowned shallows, hunched on a
barnacled tide-rock with one webbed claw raised to cast her dreadful gaze and the other gripping a
gnarled driftwood staff hung with shells, her hair a mass of dripping kelp, her rags of netting and
weed trailing into a tide pool.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), bony and hunched,
with a hump, thin limbs, webbed long-fingered claws (`ghoul._hand`, the raised one spread wide with webs
between the fingers), splayed webbed feet, a pocked hide, and warts and barnacles crusting the face and
shoulders. Head: a long, lank, fish-like face with great bulging eyes in fleshy rims, a wide gaping fish
mouth between thick lips with needle teeth, gill slits on the neck and a ragged fin crest. Hair and rags:
flat, wavy kelp fronds with gas bladders (`kelp_ops`). Clothing: a draped mesh of knotted fishing net over
the shoulders and hump, with loose ends hanging. Staff: a twisted driftwood staff with a crook, hung with
shells.

Base (rocky): a pitted, eroded tide-rock with barnacles, mussel clusters and seaweed draped over it, a tide
pool with flat water and ripples inside a rocky lip, a crab and a starfish.

Engraved HP 52 (SRD 5.1 Sea Hag).

Conventions: millimetres, Z up, the hag faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Sea Hag", "diam": 25.0, "size": "M", "height": 25.0, "color": (96, 120, 100)}
TAGS = {"category": "monster", "race": "sea hag", "creature_type": "fey", "role": "witch",
        "weapons": ["claws", "dreadful gaze", "staff"], "gear": ["staff", "fishing net", "shells"], "armor": "none",
        "features": ["webbed claws", "kelp hair", "bulging eyes", "gills", "fin crest", "barnacles"], "pose": "hunched on a rock, claw raised"}
INFO = {}


def build():
    return rustmodel.build("sea_hag", INFO)  # dnd-models/src/models/sea_hag.rs


def measure_height(m):
    """Crown of the head above the base top (staff and raised claw excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sea_hag.py",
#  "items": [
#   {"id": "detail:sea_hag", "name": "Sea Hag", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 52, "armor_class": 14, "challenge": 2.0, "stat_block": "Sea Hag (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["slashing"],
#     "environment": ["coast", "desert", "feywild", "plane-of-water", "water"],
#     "features": ["barnacles", "bulging eyes", "fin crest", "gills", "kelp hair", "webbed claws"],
#     "gear": ["fishing net", "shells", "staff"],
#     "pose": ["hunched on a rock, claw raised"],
#     "race": ["sea hag"],
#     "role": ["witch"],
#     "weapons": ["claws", "dreadful gaze", "staff"]}}
#  ]}
# ///
