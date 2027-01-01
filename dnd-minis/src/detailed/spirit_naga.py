"""Spirit Naga, Large, 50 mm base: a great serpent with a cruel, human-like face, its body coiled in a
spiral and its forepart rearing high in a pronounced S-curve, the head striking forward, a fan of ribbed
crest fins flared behind the head, the mouth open to cast a spell, a necrotic orb floating at the tip of
its tail.

Body: a tapering tube along a spiral on the ground (`salamander.tail_curve`-style, a 1.4-turn coil) that
rises from the centre into a reared S-curve neck. Overlapping scales cover it (`_scales`, a displacement
round the body polyline), crossed by raised chevron bands every 5.5 mm; broad overlapping ventral scutes
run up the front of the reared part and a ridge of small dorsal spines down the back. Head (scaled 1.12):
a human-like face set in a serpent's head: arched, scowling brows over a high brow ridge, deep-set eyes
with slit pupils (resin), a long straight nose with flared nostrils, high cheekbones, nasolabial folds
cut into the cheeks, the upper lip drawn up on one side in a sneer, a pointed chin, the jaw dropped open
on two long fangs and a forked tongue; long hair hanging down the neck in clumped locks (a core and three
twisting strands each). Crest: a fan of seven ribbed fins round the back of the head, a thin webbed
membrane between the ribs with a minor ray in each panel, a fin spine at each rib tip. Tail tip raised,
holding a necrotic orb wreathed in a band and three spiralling wisps of energy.

Base (flagstone): a cracked altar stone clear of the coil, carved with runes on its front and topped by
a skull, and scattered bones.

Engraved HP 75 (SRD 5.1 Spirit Naga).

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Spirit Naga", "diam": 50.0, "size": "L", "height": 50.0, "color": (92, 104, 120)}
TAGS = {"category": "monster", "race": "naga", "creature_type": "monstrosity", "role": "spellcaster",
        "weapons": ["bite", "spells"], "gear": ["orb", "altar"], "armor": "none",
        "features": ["serpent body", "human face", "crest fins", "fangs", "coils"], "pose": "rearing from its coils"}
INFO = {}


def build():
    return rustmodel.build("spirit_naga", INFO)  # dnd-models/src/models/spirit_naga.rs


def measure_height(m):
    """Top of the head above the base top (crest excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spirit_naga.py",
#  "items": [
#   {"id": "detail:spirit_naga", "name": "Spirit Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 75, "armor_class": 15, "challenge": 8.0, "stat_block": "Spirit Naga (SRD 5.1)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "desert", "forest", "jungle", "mountain", "ruins", "temple", "underdark"],
#     "features": ["coils", "crest fins", "fangs", "human face", "serpent body"],
#     "gear": ["altar", "orb"],
#     "immunity": ["poison"],
#     "pose": ["rearing from its coils"],
#     "race": ["naga"],
#     "role": ["spellcaster"],
#     "weapons": ["bite", "spells"]}}
#  ]}
# ///
