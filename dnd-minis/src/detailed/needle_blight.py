"""Needle Blight, Medium, 25 mm base: a dead fir that hunts, caught in the middle of a volley.

Detail pass, sculpted from scratch:
- Pose: one root-foot up on a fallen trunk, the other dug in behind, its body wound up. The left arm is cocked back over
  the shoulder with a handful of needles, the right claw reaches out along the throw, the head is thrust forward, howling.
- Body: twisted fir wood (`twig_blight.Bark`): furrowed bark that runs along every limb, knotholes, snapped branch stubs,
  sinewy side strands on the trunk, long twig claws and gripping root toes.
- Needles: real fir boughs (`_bough`): a stem with rows of stiff needles raked toward its tip. They lie in tiers down its
  hunched back like hackles, hang from both arms as ragged sleeves and stand up as a crest. Fir cones hang among them.
- Face: a splintered mask with beads of resin for eyes deep in slanted hollows, heavy brows that fork into twigs, a snapped twig for a nose, a maw of splinters and a
  beard of needles.
- Base: forest floor with needle litter, a rotten trunk with a splintered end, year rings and bracket fungus, toadstools, a fallen cone, and the round
  shield of the last traveller, dug into the ground and shot full of needles.
In FDM the needles are thicker, fewer and further apart, the hands have three fingers, and the litter is left out.

Engraved HP 11 (Needle Blight, Monster Manual 2014).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Needle Blight", "diam": 25.0, "size": "M", "height": 22.0, "color": (166, 150, 116)}
TAGS = {"category": "monster", "race": "needle blight", "creature_type": "plant", "role": "skirmisher",
        "weapons": ["claws", "needles"], "gear": [], "armor": "none",
        "features": ["needles", "fir boughs", "fir cones", "bark", "resin eyes", "root feet"],
        "pose": "one foot on a fallen trunk, arm cocked back to hurl needles"}
INFO = {}


def build():
    return rustmodel.build("needle_blight", INFO)  # dnd-models/src/models/needle_blight.rs


def measure_height(m):
    """Top of the head stump above the base top (crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/needle_blight.py",
#  "items": [
#   {"id": "detail:needle_blight", "name": "Needle Blight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/needle_blight.jpg", "hp": 11, "armor_class": 12, "challenge": 0.25, "stat_block": "Needle Blight (Monster Manual 2014)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["bark", "fir boughs", "fir cones", "needles", "resin eyes", "root feet"],
#     "pose": ["one foot on a fallen trunk, arm cocked back to hurl needles"],
#     "race": ["needle blight"],
#     "role": ["skirmisher"],
#     "weapons": ["claws", "needles"]}}
#  ]}
# ///
