"""Rustic Town Cooper's Shop (#161, set #146). A barrel-maker's shop: half-timber back and west walls on a
fieldstone plinth, the front and east (yard) sides open between a corner post, a front beam and an end tie
beam, under a removable shingle gable roof. Inside: barrels at three stages (staves raised in a raising
hoop over a cresset fire, a trussed open barrel, finished headed barrels standing and lying on chocks), a
crib-stacked pile of seasoning staves with more leaning on the wall, a hoop rack on the back wall and a
shaving horse with a stave clamped under its head. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""

from detailkit import rustmodel


def cooper():
    """Cooper's shop, 2x2. Half-timber back and west walls on a fieldstone plinth; the front and the east
    (yard) side stand open under a front beam and an end tie beam carried on one corner post with
    45-degree knee braces. A removable 50-degree shingle gable roof with timber gables. Two pieces:
    shop and roof."""
    return rustmodel.pieces("rustic_cooper")


cooper.open_view = (("roof",),)


COOPER = {
    "rustic_cooper": ("Cooper's Shop", (2, 2), cooper),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cooper.py",
#  "items": [
#   {"id": "village:rustic_cooper", "name": "Cooper's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_cooper.jpg", "function": "cooper",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
