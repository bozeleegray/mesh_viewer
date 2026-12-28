"""Merchant (#38), Medium, 25 mm base: a prosperous halfling pedlar on the road, holding a fat coin purse
out in his right hand and a ledger clamped under his left arm, his left hand under its corner, a huge
overstuffed pack on his back.

Halfling proportions (a big head, short limbs, a round belly). Head: a round, cheerful face (full cheeks,
a button nose, a broad smile with dimples, raised brows), slightly pointed ears, a mop of tight curls
(ringlets laid all over the scalp and spilling onto the neck and temples), a feathered cap (a soft,
puffed crown slouched to his left, a rolled band, a long feather swept back). Body: a fine doublet whose
buttons strain over the belly (a row of domed buttons with pull creases fanning out between them, a
standing collar, a short skirt of tabs below the waist), puffed upper sleeves slashed with panes, a belt
under the belly with a buckle; knee breeches with a cuff and a button; bare shins; bare halfling feet with
hairy tops. Pack: a sack bulging with goods (drawstring top with a flap, seams and stuffed lumps), a
striped rug rolled up and strapped across the top, a cooking pot with a bail handle and a frying pan
hanging from its sides, a lantern (cap, ring, corner posts, glass, base) swinging from a hook at the
bottom, a ladle and a rolled map poking out of the top; broad shoulder straps over the shoulders with
buckles. Purse: a drawstring pouch hanging from his fist, coin edges pressing through the cloth, string
tails. Ledger: a thick book (boards, page block with page lines, metal corner caps, a strap and buckle).
Cobblestone base (the road).

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips, human
ears) given a round, good-humoured face: plump cheeks, a soft double chin, a rounded nose tip, raised brows,
a closed smile with upturned corners and dimples, laughter lines and small pointed tips on the ears; short,
thick hair of strand clumps in place of the ringlet tori. Soft leather travelling shoes (welted soles, an
instep strap with a buckle) in place of the bare feet with blob toes; woollen stockings with knitted ribs,
tied below the knee cuffs by garters with a knot and two tails; cloth-covered cuff buttons. The egg-shaped
sack becomes a canvas pack: a boxy bag bellied out by its load, corner seams, a stitched patch, a hemmed
top flap falling down the back face, two straps with buckles and keepers; a bedroll bound by two buckled
straps replaces the striped, fringed rug; the frying pan hangs with its bottom outward. Base: a slatted
crate of wares (bundles and a bottle) and three coins dropped under the purse. FDM leaves off the laughter
lines, stocking ribs, shoe straps, garter tails, pack seams and patch, bedroll creases and spiral ends
and the crate's plank joints, closes the crate (wares on its lid) and thickens the garters, flap and
buckles.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Merchant", "diam": 25.0, "size": "M", "height": 20.0, "color": (146, 128, 108)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "merchant",
        "weapons": [], "gear": ["purse", "ledger", "backpack", "cooking pot", "frying pan", "lantern", "bedroll", "map", "crate", "coins"],
        "armor": "none", "features": ["cap", "pointed ears", "curly hair", "shoes", "stockings", "plump"],
        "pose": "holding purse"}
INFO = {}


def build():
    return rustmodel.build("merchant", INFO)  # dnd-models/src/models/merchant.rs


def measure_height(m):
    """Crown of the skull above the base top (the curls and cap rise above it, the pack higher still)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merchant.py",
#  "items": [
#   {"id": "detail:merchant", "name": "Merchant", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/merchant.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cap", "curly hair", "plump", "pointed ears", "shoes", "stockings"],
#     "gear": ["backpack", "bedroll", "coins", "cooking pot", "crate", "frying pan", "lantern", "ledger", "map", "purse"],
#     "pose": ["holding purse"],
#     "race": ["halfling"],
#     "role": ["merchant"]}}
#  ]}
# ///
