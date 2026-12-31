"""Swamp Stilt Village (#293): Swamp Herbalist (#306), Floating Raft House (#307) and Sunken
Shrine (#308). Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS. The models and their shared parts are in Rust (`dnd-models/`).
Units mm, Z up, front = -Y."""

from detailkit import rustmodel


def swamp_apothecary():
    """Swamp Herbalist (2x2): a wattle hut on six braced log piles in a water base. The plank
    platform (separate print) carries the hut and an open front porch with a pole drying rack hung
    with herb bundles and strings of dried mushrooms, a shelf cabinet of corked bottles and jars
    against the front wall, a large jar and a basket by the door and a side handrail. Inside: a
    hearth with a cauldron, a worktable with a mortar and pestle and bottles, a shelf cabinet of
    bottles and jars along the back wall, a pole of drying herbs across the room and a sleeping
    mat. The reed-thatch roof lifts off. A pole ladder climbs from the water; a punt is moored at
    the front; toadstools grow on the mud bank in the back corner. Pieces: base, hut, roof.

    Detail pass (#2780): a giant toad has come by punt and says "aah". The herbalist, an old gnome, holds out a spoonful
    of medicine, but the toad's tongue has her by the hat: it was after the dragonfly, which sits on the toad's own head. A
    small frog, the next patient, watches from the edge of the porch."""
    return rustmodel.pieces("swamp_apothecary")


swamp_apothecary.open_view = (("roof",),)
swamp_apothecary.open_el = 70.0


def raft_house():
    """Floating Raft House (2x2): a wattle cabin on a raft of nine lashed logs floating in a water
    base. Two cross logs bind the raft at the bow and stern with rope lashings; a split-plank deck
    covers the middle. At the stern a steering oar rests in a forked crutch post, its blade in the
    water; a punting pole lies along the deck on two pegs. A mooring stake stands in the water with
    a rope to the bow. The open front deck holds a sand-box cook fire with a pot, a barrel, a crate
    and a rope coil. The cabin has a doorway with a rolled reed mat, barred windows and, inside, a
    small hearth, a sleeping mat, a jar and a sack. The reed-thatch roof lifts off. Pieces: base
    (water plate, raft and cabin in one print), roof.

    Detail pass (#2774): a snapping turtle has bitten the blade of the steering oar and pulls it down, so the
    raftman, a halfling, hangs from the handle with his feet in the air. His dog holds him by the shirt, a duck
    holds the dog by the tail. A frog uses his straw hat as a boat."""
    return rustmodel.pieces("swamp_raft_house")


raft_house.open_view = (("roof",),)
raft_house.open_el = 70.0


def sunken_shrine():
    """Sunken Shrine (2x2, one print): a ruined two-tier stone shrine platform tipped into the
    swamp, its front-left corner under the water. On the upper tier, a gateway of two tall pillars
    carries a cracked lintel; four more pillars stand round it, three broken off at jagged tops and
    each leaning its own way. An original idol sits on a pedestal in the middle: a squat hooded
    figure with three eyes and a crest of horns, holding a bowl in its lap. Vines spiral up the
    pillars and hang from the lintel; moss cushions the tops, steps and the idol. A fallen pillar
    lies in two drums half-sunk in the water, stepping stones lead in from the front-right corner,
    and reeds and lily pads grow round the ruin. Piece: base.

    Detail pass (#2812): a goblin dressed up as the idol kneels before it and offers it a possum on a lily pad. The possum is
    only playing dead; one of its young sits in the idol's bowl, another clings to the goblin's back."""
    return rustmodel.pieces("swamp_sunken_shrine")


SWAMP_WATER = {
    "swamp_apothecary": ("Swamp Herbalist", (2, 2), swamp_apothecary),
    "swamp_raft_house": ("Floating Raft House", (2, 2), raft_house),
    "swamp_sunken_shrine": ("Sunken Shrine", (2, 2), sunken_shrine),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_water.py",
#  "items": [
#   {"id": "village:swamp_apothecary", "name": "Swamp Herbalist", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "swamp_apothecary",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_raft_house", "name": "Floating Raft House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "raft_house",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_sunken_shrine", "name": "Sunken Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "sunken_shrine",
#    "tags": {
#     "environment": ["swamp", "temple"],
#     "set": ["swamp"]}}
#  ]}
# ///
