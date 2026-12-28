"""Swamp Stilt Village (#293): Eel and Frog Pens (#310), Ferry Landing (#312) and Bog-Iron Forge
(#313). Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS. The models and their shared parts are in Rust (`dnd-models/`).
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def swamp_pens():
    """Eel and Frog Pens (2x2): two round woven-reed pens standing in a water base, an eel pen with
    four eels swimming at the surface (one rearing its head) and a frog pen under a flat net lid
    weighted with stones, with frogs on lily pads inside and on its rim; a wicker eel trap lies half
    sunk between them. A feeding platform on four braced log piles (separate print) carries a drying
    rack with a hanging net, a scoop net, sacks of feed, a bucket and baskets of bait fish, a jar and
    a side handrail; a pole ladder climbs from the water. A mud bank with reeds fills the back-right
    corner. Pieces: base, platform."""
    return rustmodel.pieces("swamp_pens")


swamp_pens.open_view = (("platform",),)
swamp_pens.open_el = 70.0


def swamp_ferry():
    """Ferry Landing (2x1): a landing stage of planks on a log crib pier, built out from a mud bank
    at the west end of a water base, and a flat ferry raft (separate print) floating beside it. A
    rope winch post (capstan with a three-turn drum, crossing bars and a pawl) on the stage hauls a
    rope that runs east over the water to a tall post at the far end; the raft's two guide posts end
    in open forks that ride the rope, so the raft lifts straight off. The stage also has a bell post,
    mooring bollards at its front corners, a barrel and a crate. The raft is five half-sunk logs under
    a plank deck, with a side rail, a punting pole, a rope coil and a small crate. Pieces: base, raft."""
    return rustmodel.pieces("swamp_ferry")


def swamp_bog_forge():
    """Bog-Iron Forge (2x2): a smithy on a raised mud island that fills the back of a water base.
    A wattle smithy with a wide 30 mm doorway holds a raised clay smithing hearth with glowing coals,
    worked by a foot bellows, an anvil on a hooped log stump, a quench tub with tongs, a tool board of
    hammer, tongs and fuller, a basket of charcoal and a stack of blooms and bars. In the yard a clay
    bloomery furnace (open shaft, tapping arch with a slag puddle) is blown through a clay tuyere by a
    second foot bellows; a heap of raked bog ore with a shovel in it, a basket of ore and a woodpile
    stand on the bank; a punt loaded with ore and a rake is drawn up in the water at the front. The
    reed-thatch roof lifts off and carries a ridge smoke vent over the hearth. Pieces: base, roof."""
    return rustmodel.pieces("swamp_bog_forge")


swamp_bog_forge.open_view = (("roof",),)
swamp_bog_forge.open_el = 70.0


SWAMP_WORKS = {
    "swamp_pens": ("Eel and Frog Pens", (2, 2), swamp_pens),
    "swamp_ferry": ("Ferry Landing", (2, 1), swamp_ferry),
    "swamp_bog_forge": ("Bog-Iron Forge", (2, 2), swamp_bog_forge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_works.py",
#  "items": [
#   {"id": "village:swamp_bog_forge", "name": "Bog-Iron Forge", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_bog_forge.jpg", "function": "swamp_bog_forge",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_ferry", "name": "Ferry Landing", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_ferry.jpg", "function": "swamp_ferry",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_pens", "name": "Eel and Frog Pens", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_pens.jpg", "function": "swamp_pens",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
