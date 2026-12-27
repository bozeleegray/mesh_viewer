"""Ice Devil (Gelugon), Large, 50 mm base: a towering, insect-like devil of the frozen Hells, striding
over cracked ice with a long spear of jagged ice levelled in both claws, its bulbous, mandibled head
thrust forward, carapace plates down its back, a long spiked tail curling behind it and ice crystals
jutting from the floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), drawn tall and lean with
an insect's segmentation: a ridged thorax, a segmented, pinched abdomen, armoured carapace plates down
the back, layered angular chitin plates cascading over each shoulder (keeled, with pointed rear corners),
and telescoping chitin sections down every limb (`carapace`): each section flares toward its far end, so
a lipped joint shows where the next begins, with a keel down the forearms, thighs and shins, knee-cap
plates, spiked elbows and knees, clawed three-fingered hands (`ghoul._hand`) and two-toed, taloned feet.
Head: a bulbous insect skull with compound eyes domed with facets, two pairs of long, jointed mandibles
with inner teeth and hooked tips, a fanged mouth, and spines sweeping back over the skull. Spear: a
faceted hexagonal ice shaft (`HexCrystal`) with frost-spike growths jutting from it, a jagged crystal
head and a crystal butt. Tail: long and curling, of telescoping lipped plates ringed with spikes, ending
in a venom bulb and a long crystal stinger with barbs.

Base (rocky): a sheet of frosted ice cracked in jagged lines from three impact points, with five big
clusters of hexagonal ice crystals and frost lumps.

Engraved HP 180 (SRD 5.1 Ice Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ice Devil", "diam": 50.0, "size": "L", "height": 50.0, "color": (170, 196, 214)}
TAGS = {"category": "monster", "race": "ice devil", "creature_type": "fiend", "role": "commander",
        "weapons": ["ice spear", "claws", "tail", "bite"], "gear": ["ice spear"], "armor": "none",
        "features": ["insect head", "mandibles", "compound eyes", "carapace", "spiked tail", "ice crystals"],
        "pose": "striding, spear levelled"}
INFO = {}


def build():
    return rustmodel.build("ice_devil", INFO)  # dnd-models/src/models/ice_devil.rs


def measure_height(m):
    """Crown of the head above the base top (spines, spear and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_devil.py",
#  "items": [
#   {"id": "detail:ice_devil", "name": "Ice Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 180, "armor_class": 18, "challenge": 14.0, "stat_block": "Ice Devil (SRD 5.1)", "engraved": "HP 180",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "cold", "piercing", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["carapace", "compound eyes", "ice crystals", "insect head", "mandibles", "spiked tail"],
#     "gear": ["ice spear"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, spear levelled"],
#     "race": ["ice devil"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["commander"],
#     "weapons": ["bite", "claws", "ice spear", "tail"]}}
#  ]}
# ///
