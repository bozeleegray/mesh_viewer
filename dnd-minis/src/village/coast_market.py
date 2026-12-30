"""Coastal Fishing Village (#251): Fish Market (#260), Salt Works (#262) and Harbor Tavern (#263).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
The models and their shared parts are in Rust (`dnd-models/`). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def coast_fish_market():
    """Open fish market hall, 3x2. A flagged stone platform with ten square dressed-stone pillars
    carries a timber wall plate with knee braces; all four sides are open between the pillars. In
    the hall two long slate slabs on stone piers are laid with fish, crates of crushed ice with
    fish on top stand by them, and wicker baskets of fish, a gutting barrel and a hanging steelyard
    scale stand between the stalls. Two pieces: hall and a removable 45-degree slate gable roof with
    two louvred vents on the ridge; the roof's lip drops inside the wall plate."""
    return rustmodel.pieces("coast_fish_market")


coast_fish_market.open_view = (("roof",),)
coast_fish_market.open_el = 60.0


# ------------------------------------------------------------------ Salt Works (#262)
def coast_salt_works():
    """Salt works, 2x2. Six shallow clay-walled salt pans on a shingle plot, two holding brine, two
    a crystal crust and two raked into conical salt heaps, with a salt rake left across one of
    them. A wooden brine cistern on a stone footing feeds a trough to the pans. Behind them stands
    the boiling shed: whitewashed rubble walls, a door to the pans and a side window; inside, a
    stone firebox with its flue up the west wall carries a wide iron boiling pan crusted with salt,
    with filled sacks and a shovel. Sacks of salt are stacked by the shed. Nobody works: the salter
    bathes in a brine pan, a sack behind his back, his feet on the rim and a straw hat over his face,
    and his boots stand by the shed. His donkey, loaded with two sacks, stands on the walls between the
    pans and licks away a salt heap. A snail rears back at the edge of the crust. FDM builds have no
    straw plaits, nostrils or shell coil, three fingers and toes, and thicker ears, straps and stalks.
    Two pieces: works and a removable 45-degree slate gable roof whose stone chimney rises over the
    flue."""
    return rustmodel.pieces("coast_salt_works")


coast_salt_works.open_view = (("roof",),)
coast_salt_works.open_el = 70.0


def coast_tavern():
    """Dockside tavern, 3x2. A whitewashed rubble-stone ground floor under a tarred clapboard upper
    floor. On the front: a ship's anchor mounted between the door and the window, a ship's wheel on
    the upper floor between its windows, and a fish sign hung from a wrought bracket by the door; a
    barrel and a rope coil stand outside. Inside the ground floor: a flagged floor, a plank bar
    counter along the east end with tankards and barrels behind it, two tables with stools and
    tankards, a hearth on the west wall, crossed oars on the front wall, a lifebuoy on the west wall
    and two shelves of bottles behind the bar; outside also a bench under the front window and a
    lobster pot by the back door. Upstairs: two beds, a sea chest, a small table with a candle and a
    tankard, two stools, a washstand with basin and jug, and a peg rail with two cloaks and a hat. Three
    pieces: ground floor, removable upper floor and a removable 45-degree slate gable roof with a
    stone chimney over the hearth."""
    return rustmodel.pieces("coast_tavern")


coast_tavern.open_view = (("roof", "upper"), ("roof",))
coast_tavern.open_el = 65.0


COAST_MARKET = {
    "coast_fish_market": ("Fish Market", (3, 2), coast_fish_market),
    "coast_salt_works": ("Salt Works", (2, 2), coast_salt_works),
    "coast_tavern": ("Harbor Tavern", (3, 2), coast_tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_market.py",
#  "items": [
#   {"id": "village:coast_fish_market", "name": "Fish Market", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "coast_fish_market",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_salt_works", "name": "Salt Works", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_salt_works",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_tavern", "name": "Harbor Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "coast_tavern",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
