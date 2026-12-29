"""Arctic Village (#188): three food-store pieces on snow and ice plates, built on the shared kit
(dnd-models/src/kits/arctic_*.rs).

  arctic_meat_cache   Raised Meat Cache (#194, 1x1): four tall log posts with snow drifts at their feet,
                      side and back braces and a front cross bar carrying a pole ladder. The plank
                      cache box (vertical plank grooves, corner battens, a closed plank hatch with
                      hide hinges and a toggle latch) seats on locating pins on the post tops and
                      holds three cord-bound hide bundles and a round bundle. The low plank gable
                      roof carries a snow layer with drifts along the ridge and lifts off a
                      locating lip. Pieces: base, cache, roof.
  arctic_fish_racks   Fish Drying Racks (#195, 2x1): four forked log posts (raking props on both
                      sides) carry three rails; split fish hang in pairs over the top and middle
                      rails, each half tied at its head to the rail below, with the tail fins over
                      the rail. Snow drifts against the posts and props; a basket of fish and a
                      gutting block with a knife and a fish stand in front. Modular: the rails run
                      to 0.15 mm short of both short edges and the posts stand on a 12.7 mm
                      pitch offset by a quarter square, so racks butt end to end on the grid and
                      the post rhythm and rail line continue across the join. One piece.
                      Detail pass (#2417): in the middle bay a goblin thief hangs by the hood
                      of his coat, tied over the top rail. Eyes shut, he hugs the largest fish
                      with both arms, while an arctic fox on its hind legs pulls at the tail of it,
                      a paw on his foot. His sack lies in the snow with two fish sliding out. The
                      split fish vary in width and have notched tails and scored flesh; snow lies
                      on the top rail. FDM builds leave out the cuts, scales, eye and ear
                      hollows, and have fewer and thicker fingers and toes.
  arctic_ice_shelter  Ice-Fishing Shelter (#196, 1x1): an ice base plate with cracks and snow
                      patches; a four-course snow-block windbreak arc (stepped ends, snow caps,
                      drifts on the windward side) round a fishing hole with a slush rim. A jigging
                      stick rests on a forked prop with its line down into the hole; a three-legged
                      stool and three caught fish lie on the ice. One piece (open scenery).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def meat_cache():
    return rustmodel.pieces("arctic_meat_cache")


def fish_racks():
    return rustmodel.pieces("arctic_fish_racks")


def ice_shelter():
    return rustmodel.pieces("arctic_ice_shelter")


ARCTIC_STORES = {
    "arctic_meat_cache": ("Raised Meat Cache", (1, 1), meat_cache),
    "arctic_fish_racks": ("Fish Drying Racks", (2, 1), fish_racks),
    "arctic_ice_shelter": ("Ice-Fishing Shelter", (1, 1), ice_shelter),
}

meat_cache.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_stores.py",
#  "items": [
#   {"id": "village:arctic_fish_racks", "name": "Fish Drying Racks", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "fish_racks",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_ice_shelter", "name": "Ice-Fishing Shelter", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "ice_shelter",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_meat_cache", "name": "Raised Meat Cache", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "meat_cache",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
