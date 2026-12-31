"""Arctic Village (#188): three log-built pieces on snow plates, built on the shared kit
(dnd-models/src/kits/arctic_*.rs).

  arctic_kennel        Sled Kennel and Shed (#197, 2x2): a row of four plank dog kennels under one
                       snow-covered gable roof (arched doors, divider battens, bowls in front) and an
                       open plank shed (back and right walls, three posts) holding a dog sled with a
                       lashed bundle; harness pegs on the shed's back wall carry harness loops and
                       traces. The shed roof is a flat-bottomed lean-to slab under a snow blanket that
                       lifts off locating pins on the posts and wall corners. The dogs have the day off,
                       because the musher has crept into the second kennel, where it is warm: only his legs
                       stick out, one booted, one bare (#2525). A pup licks the bare sole, the lead dog sits in
                       front with the missing boot in its jaws, the neighbor in the first kennel cannot sleep
                       for the snoring, and one dog is curled up on the furs of the sled.
                       Pieces: base, shed_roof.
  arctic_smokehouse    Smokehouse (#198, 2x1): a small round-log hut (courses interleaved at the
                       corners) with a low door and an open plank door leaf; inside a hearth under two
                       smoking poles hung with split fish and meat haunches. A stacked firewood pile
                       with a snow cap stands against the plate beside it. The removable shingle gable
                       roof is covered by the snow-cover pass (`detailkit.snow`, #139): rounded drifts over
                       both slopes and the ridge, a cap on the smoke-hole curb, icicles under both eaves,
                       and a framed smoke hole through the ridge above the hearth. A polar bear cub has found
                       the warmest seat in the village and sits on that hole, eyes shut (#2708). The smoke comes
                       out of the door instead, and with it the fish smoker, on her knees and coughing. A second
                       cub on the woodpile complains that it is its turn, and an arctic fox trots off with a
                       fish. Pieces: base, roof.
  arctic_trading_post  Trading Post (#199, 3x2): a log cabin with saddle-notched corners (round logs
                       running 3 mm past every corner, courses interleaved), a 30 mm door with an open
                       leaf, side windows, pelts nailed to the front wall and inside a counter with
                       furs and a balance scale, barrels, shelves of trade goods, antlers and
                       snowshoes. A plank porch on four log posts carries two display poles
                       hung with furs, a crate of folded furs and a hanging sign (coin and fish) on a
                       bracket. The cabin roof (shingle gable under snow) and the porch roof
                       (flat-bottomed lean-to slab on post pins and a wall ledger) lift off.
                       Pieces: base, porch_roof, roof (in this order).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def smokehouse():
    return rustmodel.pieces("arctic_smokehouse")


def trading_post():
    return rustmodel.pieces("arctic_trading_post")


def kennel():
    return rustmodel.pieces("arctic_kennel")


ARCTIC_LOGS = {
    "arctic_kennel": ("Sled Kennel and Shed", (2, 2), kennel),
    "arctic_smokehouse": ("Smokehouse", (2, 1), smokehouse),
    "arctic_trading_post": ("Trading Post", (3, 2), trading_post),
}

kennel.open_view = (("shed_roof",),)
smokehouse.open_view = (("roof",),)
trading_post.open_view = (("roof", "porch_roof"),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_logs.py",
#  "items": [
#   {"id": "village:arctic_kennel", "name": "Sled Kennel and Shed", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "kennel",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_smokehouse", "name": "Smokehouse", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "smokehouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_trading_post", "name": "Trading Post", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "trading_post",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
