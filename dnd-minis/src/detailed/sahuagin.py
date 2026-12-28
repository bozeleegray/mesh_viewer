"""Sahuagin, Medium, 25 mm base: a shark-headed sea devil come ashore on a tide-pool rock, hunched
forward and snarling, a bone-and-coral trident in its right hand and its webbed left claw raised.

Body: a deep, forward-leaning trunk (pelvis, belly, deep chest, a humped upper back with shoulder
blades), pectorals and heavy deltoids; plantigrade legs with the left foot leading; webbed feet with four
clawed toes, scalloped webbing between them and a dewclaw. A short, thick tail sweeps back from the
pelvis and drops to the rock, ending in a shark's caudal fin: a tall upper lobe and a short lower lobe
resting on the ground. A tall dorsal fin rises from the spine between the shoulder blades, raked back;
each forearm carries a raked fin along its outer edge past the elbow, each calf a small swept-back fin.

Realism pass. Limbs are swept elliptical sections with a radius profile (imp `_Limb`) instead of
tubes meeting at ball joints: deltoid caps, a biceps belly and a triceps mass over a bony olecranon, a
flexor belly wasting to a flat wrist; a quadriceps belly with vastus medialis over a kneecap, a shin
crest, a calf belly high behind the shin wasting to an ankle with malleoli. Hands and feet have
knuckled, waisted phalanges (imp `_digit` style) ending in tapering hooked claws, with scalloped webbing
spanned between the digits to the second knuckle. Every fin (dorsal, caudal lobes, forearm, calf,
crown) is a thin membrane stretched between tapering fin rays, fluted (each panel bowed alternately to
either side) with its trailing edge scalloped between the ray tips. The skin is countershaded: a
denticle-rough dark back raised a fraction over a smoother pale belly, with a soft boundary along the
flanks (and along the jaw line on the head).

Head: a shark's head on a thick, short neck. A flattened conical snout (one swept section tapering to
a blunt point) peppered with ampullae pores (resin); nostrils under the snout near the tip, each a
sunken slit with an anterior skin flap; eyes set laterally in sockets, the lower half of each eyeball
covered by a nictitating membrane, a flattened supraorbital ridge above. The jaws are thrust forward
and hang open: an underslung upper dental arch and a dropped mandible, both with exposed gums, a front
row of erect triangular teeth and a second, smaller row folded back behind it (resin); labial furrows at
the corners of the mouth, jaw muscles; a low raked crest along the crown. Five curved gill slits each
side behind the jaw, each overhung by the overlapping skin flap in front of it (resin; shallow slits in
FDM). Healed scars on the chest and right thigh.

Gear: the trident (straight grained shaft, cord wound in a spiral above and below the hand, a ferrule
of cockle shells tied on by cord runs between two wrapped cord collars, a gnarled coral crossbar
X-lashed to the shaft with polyp bumps, three barbed bone tines, the outer two bound at the root); a twisted kelp-rope belt with a knot and a
sharkskin loincloth with a torn hem; a cord necklace hung with shark teeth. Rocky base: a branching
coral stand, a starfish, a cockle shell, two rocks and pebbles.

Engraved HP 22 (SRD 5.1 Sahuagin).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sahuagin", "diam": 25.0, "size": "M", "height": 30.0, "color": (92, 128, 132)}
TAGS = {"category": "monster", "race": "sahuagin", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["trident"], "gear": ["kelp rope belt", "shark tooth necklace", "coral", "starfish", "cockle shell"],
        "armor": "none", "features": ["loincloth", "fins", "gills", "shark head", "teeth", "webbed hands",
                                      "webbed feet", "claws", "tail", "scars"],
        "pose": "snarling, claw raised"}
INFO = {}


def build():
    return rustmodel.build("sahuagin", INFO)  # dnd-models/src/models/sahuagin.rs


def measure_height(m):
    """Top of the dorsal fin or head above the base top (the trident rises higher)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sahuagin.py",
#  "items": [
#   {"id": "detail:sahuagin", "name": "Sahuagin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/sahuagin.jpg", "hp": 22, "armor_class": 12, "challenge": 0.5, "stat_block": "Sahuagin (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "water"],
#     "features": ["claws", "fins", "gills", "loincloth", "scars", "shark head", "tail", "teeth", "webbed feet", "webbed hands"],
#     "gear": ["cockle shell", "coral", "kelp rope belt", "shark tooth necklace", "starfish"],
#     "pose": ["snarling, claw raised"],
#     "race": ["sahuagin"],
#     "role": ["warrior"],
#     "weapons": ["trident"]}}
#  ]}
# ///
