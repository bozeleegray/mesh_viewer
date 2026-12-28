"""Ettin, Large, 50 mm base: a two-headed giant lumbering forward in mid stride, left leg leading, the
right hand dragging a tree-trunk greatclub whose head scrapes the ground behind it, the left hand
gripping a spiked morningstar upright and cocked forward, ready to swing. Its two heads quarrel even
as it walks: the left head turns out to its left with a heavy scowl, the right head turns the other way
and down, glowering; each has its own thick neck rising out of one massive pair of shoulders.

Built on the Ogre (`ogre.py`) but leaner and shaggier: a deep ribcage and hard, flat belly (linea alba
down the middle) instead of the Ogre's paunch, muscled arms with veins, scars and coarse hair, hair
matted over the chest and belly and down the upper arms, forearms, thighs and shins, broad bare feet.
A fur mantle (a pelt offset over the skin, combed into clumps, its ragged hem low behind and rising
into a collar between the necks) covers the shoulders and hunched back; the hide's forelegs, fur on,
are knotted across the breastbone with the paws hanging. Hide belt with buckle and thongs, two
tattered hide flaps with trophies, the knotted, nailed greatclub, and an ash-hafted morningstar with
iron bands, a knob pommel and a spiked iron ball.

The two heads (scale 1.02) are different people. The left head: nose broken and set crooked with a
lump at the break, long flaring upswept tusks, the scalp shaved but for a bound topknot falling back
over the skull, an old scalp scar. The right head: its outer eye scarred shut by a puckered scar from
brow to cheek, one tusk snapped to a chipped stump and the other a stubby snaggle, a lower tooth
knocked out, a shaggy forked beard and lank hair in matted clumps at the back. Each neck carries its
own nape creases (none across the shared root), and the inner ear of each head is smaller and swept
flat so the two stay apart in the cleft.

Base (flagstone).

Engraved HP 85 (SRD 5.1 Ettin).

Conventions: millimetres, Z up, the ettin faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ettin", "diam": 50.0, "size": "L", "height": 50.0, "color": (142, 128, 104)}
TAGS = {"category": "monster", "race": "ettin", "creature_type": "giant", "role": "brute",
        "weapons": ["greatclub", "morningstar"], "gear": ["belt", "skulls", "bones", "fur mantle"], "armor": "none",
        "features": ["two heads", "tusks", "scars", "hide flaps", "muscular", "hairy", "broken nose", "scarred eye",
                     "topknot", "beard"], "pose": "lumbering, heads turned apart"}
INFO = {}


def build():
    return rustmodel.build("ettin", INFO)  # dnd-models/src/models/ettin.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ettin.py",
#  "items": [
#   {"id": "detail:ettin", "name": "Ettin", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/ettin.jpg", "hp": 85, "armor_class": 12, "challenge": 4.0, "stat_block": "Ettin (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["hills", "mountain", "ruins", "underdark"],
#     "features": ["beard", "broken nose", "hairy", "hide flaps", "muscular", "scarred eye", "scars", "topknot", "tusks", "two heads"],
#     "gear": ["belt", "bones", "fur mantle", "skulls"],
#     "origin": ["germanic", "norse"],
#     "pose": ["lumbering, heads turned apart"],
#     "race": ["ettin"],
#     "role": ["brute"],
#     "weapons": ["greatclub", "morningstar"]}}
#  ]}
# ///
