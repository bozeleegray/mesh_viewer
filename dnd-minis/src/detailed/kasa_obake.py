"""Kasa-obake, Small, 25 mm base: the haunted paper umbrella of Japanese folklore, a parasol thrown away after long
service that has come to life. It hides among ordinary umbrellas on wet nights, springs out on its one leg, and gives
whoever is passing a great wet lick.

Detail pass, sculpted from scratch:
- Pose: coming down from a leap in a puddle, pitched forward with its paper billowing. The traveller has fled, so it
  licks the next best thing: the little stone Jizo beside the path.
- Umbrella: sixteen ribs with oil-paper panels sagging between them, a raised ring (the "snake eye" pattern), a hem laced with thread,
  two tears that show the hollow inside, a stitched patch, a snapped rib, and a tied paper cap on the crown. Shaft, runner
  and spreaders show underneath.
- Face: one bulging eye under a heavy, creased lid, and a wide grin with worn teeth, pushed out of the paper. The tongue is a broad,
  grooved ribbon that lies over the statue's head.
- Leg: thigh, kneecap, shin and calf, hairy, with a bare foot in a high two-toothed geta tipped on to its front tooth.
- Base: wet flagstones, the splash standing up round the clog, the Jizo with its bib and jewel on a lotus seat, and what the
  traveller dropped: a paper lantern and one straw sandal. Maple leaves.
In FDM the thin parts are thicker, and the tears, lower teeth, leg hair, wood grain, threads and paper creases are left out.

Folklore yokai (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Kasa-obake", "diam": 25.0, "size": "S", "height": 22.5, "color": (176, 80, 64)}
TAGS = {"category": "monster", "race": "kasa-obake", "creature_type": "fey", "role": "trickster",
        "weapons": ["tongue"], "gear": ["geta"], "armor": "none",
        "features": ["one eye", "long tongue", "umbrella", "one leg", "grin", "torn paper", "stone statue", "paper lantern"],
        "pose": "landing from a leap in a puddle, licking a stone jizo"}
INFO = {}


def build():
    return rustmodel.build("kasa_obake", INFO)  # dnd-models/src/models/kasa_obake.rs


def measure_height(m):
    """Tip of the umbrella above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kasa_obake.py",
#  "items": [
#   {"id": "detail:kasa_obake", "name": "Kasa-obake", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["grin", "long tongue", "one eye", "one leg", "paper lantern", "stone statue", "torn paper", "umbrella"],
#     "gear": ["geta"],
#     "origin": ["japanese"],
#     "pose": ["landing from a leap in a puddle, licking a stone jizo"],
#     "race": ["kasa-obake"],
#     "role": ["trickster"],
#     "weapons": ["tongue"]}}
#  ]}
# ///
