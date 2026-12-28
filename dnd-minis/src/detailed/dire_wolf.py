"""Dire Wolf (#68), Large, 50 mm base. Not a scaled wolf: a Pleistocene dire wolf, heavier and
stockier than the grey wolf, with a broad, massive skull and jaw, a thick neck, heavy shoulders and a
deep barrel chest on comparatively short, stout legs; scars (across the left eye, a notched left ear,
three claw scars on the right flank). Lunging pose: hind paws crouched on a boulder, right fore paw
reaching to the ground, left fore paw raised to strike with the pads forward. Rocky 50 mm base.

Realism pass (on the Wolf's realism kit, `wolf.py`): canine legs without joint balls, scaled up and
thickened: upper arm under the triceps, point of the elbow, a forearm with its muscle belly high in
front and feathering behind, a flat carpus with the carpal pad, a short sloping pastern; one smooth
thigh mass with a kneecap, gaskin, Achilles tendon to the point of the hock and a metatarsus. Compact
oval paws (wolf.paw_ops) with four arched toes, claws, dewclaws and pads, broader than the wolf's.
The wolf's wedge head made heavy: a broad skull with a sagittal crest and bulging temporal muscles,
wide zygomatic arches and masseters, a defined stop, a shorter, deeper muzzle, nose leather with comma
nostrils and philtrum, transverse snarl wrinkles, the upper lip curled off long canines, almond eyes
under brow ridges. Short broad cupped ears with rounded tips and guard-hair tufts, laid back, the
left one notched. Directional lock fur (bugbear.LockFur) carved into the coat and graded by region:
velvet on the muzzle, short on the face and lower legs, medium on the body, the coat carried down over
the upper legs, longer feathering behind the forearms and on the breeches, long tiers in the heavy
neck ruff, chest bib and swept-back cheek ruff. The bushy tail brush droops behind the lunge, its
long locks parted by shallow twisting V grooves converging on a pointed tip.

Second realism pass: the raised fore leg is no longer held out straight with the pads forward like a
club; the carpus is flexed and the paw hangs curled back with the pads turned to the rear, as a
lunging canid carries a lifted fore foot. The flank tucks up behind the ribs to the stifle (the belly
line no longer runs straight back from the brisket), the metatarsus is thicker and blends into the
hind paw, and the gaskin and kneecap are smaller so the hind leg tapers into the hock instead of
bulging. FDM: the tail-brush grooves are cut shallower so the locks between them stay printable."""

from detailkit import rustmodel

META = {"name": "Dire Wolf", "diam": 50.0, "size": "L", "height": 32.0, "color": (150, 144, 136)}
TAGS = {"category": "monster", "race": "dire wolf", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["boulder"], "armor": "none", "features": ["snarl", "scars", "tail", "claws", "fur"],
        "pose": "lunging"}
INFO = {}


def build():
    return rustmodel.build("dire_wolf", INFO)  # dnd-models/src/models/dire_wolf.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dire_wolf.py",
#  "items": [
#   {"id": "detail:dire_wolf", "name": "Dire Wolf", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "hp": 37, "armor_class": 14, "challenge": 1.0, "stat_block": "Dire Wolf (SRD 5.1)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "feywild", "forest", "grassland", "hills", "mountain"],
#     "features": ["claws", "fur", "scars", "snarl", "tail"],
#     "gear": ["boulder"],
#     "pose": ["lunging"],
#     "race": ["dire wolf"],
#     "role": ["animal"]}}
#  ]}
# ///
