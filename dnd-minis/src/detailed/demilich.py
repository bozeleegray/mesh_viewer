"""Demilich, Tiny (on a 25 mm base): the skull of a lich so old that the rest of it has gone to dust. A halfling tomb
robber has prised one of its gem teeth out; it has risen howling from its burst reliquary and draws the soul out of the
kneeling thief, who still holds the tooth up in one fist.

Skull: about twice the size of the Flameskull's and bare bone, with no fire. Slanting brow ridges, deep orbits with a
faceted gem in each, a pear-shaped nasal opening, cheekbones and arches that stand off hollow temples, and a dropped jaw.
A great gem in a beaded bezel on the forehead with sigils engraved round it; the canines are gems, but for
the stolen upper right one; the soul goes in through the gap. Zigzag sutures (resin), jagged cracks, and a shard broken out of the left side of the cranium.

Soul: a shade with hollow eyes, drawn out of the thief's mouth in winding streaks. It looks and reaches back toward the
body while its hair already streams between the teeth.

Dust: billows of grave dust climb out of the reliquary and carry the skull, with a few of its old bones whirled along.

Base (flagstone): the stone reliquary, a small skull and crossed bones in each niche (resin), one corner burst and dust
pouring out; one half of its lid leans on the end, a piece lies in front; crowbar, coins, burnt-down candles.

Sources: Tiny undead, listed as such by World Anvil and Monster Almanac; gems and arcane sigils on the skull
follow the published descriptions. The sculpt is original. No stat block in SRD 5.1 or SRD 5.2, so the base
carries the name only.

Conventions: millimetres, Z up, the skull faces -Y and a little to its right, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Demilich", "diam": 25.0, "size": "S", "height": 23.6, "color": (206, 196, 172)}
TAGS = {"category": "monster", "race": "demilich", "creature_type": "undead", "role": "spellcaster",
        "weapons": ["howl", "life drain"], "gear": ["gems", "reliquary", "crowbar", "coins", "candles", "bones"], "armor": "none",
        "features": ["skull", "gem eyes", "gem teeth", "sigils", "open jaw", "floating", "dust", "soul", "halfling victim"],
        "pose": "hovering on a whirl of grave dust, drawing the soul out of a tomb robber"}
INFO = {}


def build():
    return rustmodel.build("demilich", INFO)  # dnd-models/src/models/demilich.rs


def measure_height(m):
    """Top of the cranium above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/demilich.py",
#  "items": [
#   {"id": "detail:demilich", "name": "Demilich", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.6, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["dust", "floating", "gem eyes", "gem teeth", "halfling victim", "open jaw", "sigils", "skull", "soul"],
#     "gear": ["bones", "candles", "coins", "crowbar", "gems", "reliquary"],
#     "pose": ["hovering on a whirl of grave dust, drawing the soul out of a tomb robber"],
#     "race": ["demilich"],
#     "role": ["spellcaster"],
#     "weapons": ["howl", "life drain"]}}
#  ]}
# ///
