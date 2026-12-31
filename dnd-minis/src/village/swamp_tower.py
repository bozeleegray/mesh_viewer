"""Swamp Stilt Village (#293): Swamp Watchtower (#305, `swamp_watchtower`, 1x1).

A tall lookout on four braced log piles. The base print carries the water plate, the piles (two tiers of
lashed X braces on every side) and a pole ladder up the front, tied to the braces; the lookout deck is a separate print that
seats on the pile-top pins; the square reed-thatch roof is a third print that seats on pins on the four
corner posts. The deck fills the whole square (25.0 mm), so one 25 mm base stands on it: the corner posts
and rail stubs stand in the corners, outside the 25 mm circle. Detail pass: a spear bundle and a hanging lantern in
the front deck corners; a moored dugout canoe and a wicker fish trap on the water.
Second detail pass (#2809): the relief is on its way. The watchman looks out for him from the roof, a hand at his brow, with an
hourglass, a beard that hangs down the thatch and tally marks on the eave beam. The relief is a sloth halfway up the ladder,
a toadstool on his helmet; a snail is overtaking him. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def watchtower():
    """Swamp Watchtower (1x1). Pieces: base, lookout, roof."""
    return rustmodel.pieces("swamp_watchtower")


TOWER = {
    "swamp_watchtower": ("Swamp Watchtower", (1, 1), watchtower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_tower.py",
#  "items": [
#   {"id": "village:swamp_watchtower", "name": "Swamp Watchtower", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "watchtower",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
