"""Tavern Server (#35), Medium, 25 mm base: a tavern server walking through the taproom, a tray held up on
the spread fingers of her right hand at shoulder height, her left fist on her hip.

Walking pose: the left foot stepping forward (the skirt pushed out over the leading knee and swinging
back behind), the right foot trailing on its toes, the hips and shoulders counter-turned. Head: a young
face with full lips and a small nose; hair drawn back in grooved strands to a coiled bun at the back of
the head, with loose strands falling at the temples and the nape. Body: a blouse with a gathered, frilled
neckline and short puffed sleeves (gathered bands above the elbow); a laced bodice (front panel with
eyelets and crossed laces, a pointed lower edge, side seams) over it; a layered skirt - a long underskirt
with tubular folds and a rolled hem, an overskirt with deeper folds hitched up shorter at the sides -
and an apron with a waistband, a pocket and a bow at the back. Tray: a round wooden tray (planks, a raised
rim) resting on the fingertips and palm (fingers spread under it), carrying two tankards (staves, iron
bands, handles, foaming heads) and a plate with a loaf and a wedge of cheese. Shoes peek out under the
hem. Flagstone base (the taproom floor).

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, a small nose with nostril
wings, narrow lips, ears) on a softer, narrower jaw, replacing the heavy-browed face that read older and
stern. The hair now sweeps back over the tops of the ears with a centre parting and a softer hairline,
and the loose locks at the temples are thin, wavy tendrils in front of the ears instead of the thick
side tubes that read as ear flaps. Forearms gain muscle and wrist bones instead of being uniform
sticks. The skirts move: the underskirt swings back behind the walking stride with deeper, irregular
folds, and the overskirt's hitched hem is a lighter rolled edge rather than a shelf. Base: a dropped
dishcloth beside the spilled puddle. FDM drops the parting and keeps the thicker tendrils.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Tavern Server", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 128, 116)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "tavern server", "weapons": [],
        "gear": ["tray", "tankard", "plate", "loaf", "cheese", "apron", "dishcloth"], "armor": "none", "features": ["bun",
        "skirt"], "pose": "walking"}
INFO = {}


def build():
    return rustmodel.build("barmaid", INFO)  # dnd-models/src/models/barmaid.rs


def measure_height(m):
    """Crown of the skull above the base top (the bun sits behind it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barmaid.py",
#  "items": [
#   {"id": "detail:barmaid", "name": "Tavern Server", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/barmaid.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bun", "skirt"],
#     "gear": ["apron", "cheese", "dishcloth", "loaf", "plate", "tankard", "tray"],
#     "pose": ["walking"],
#     "race": ["human"],
#     "role": ["tavern server"]}}
#  ]}
# ///
