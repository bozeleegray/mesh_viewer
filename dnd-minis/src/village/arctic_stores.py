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
  arctic_ice_shelter  Ice-Fishing Shelter (#196, detail pass #2414, 1x1): an ice base plate with cracks and
                      snow patches; a four-course snow-block windbreak arc (stepped ends, snow caps,
                      drifts on the windward side) round a fishing hole with a slush rim. A polar bear
                      sits on the three-legged stool and fishes, a seal in a second hole takes the
                      best fish, the fisherman peeks over the wall. One piece (open scenery).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def meat_cache():
    return rustmodel.pieces("arctic_meat_cache")


def fish_racks():
    return rustmodel.pieces("arctic_fish_racks")


def ice_shelter():
    """Ice-Fishing Shelter (1x1): a polar bear has taken over the fishing. It sits on the fisherman's stool in the lee of the
    windbreak, elbows on its knees and the stick in both paws, and has eyes only for the line; the tip of its tongue shows
    in the corner of its mouth. Beside it a seal has broken through the ice and makes off with the best fish of the catch,
    with a straight face. The fisherman peeks over the wall, both mittens on the top course. His ice chisel and his bait
    box lie where he dropped them. FDM builds have two toes to a forepaw instead of three, no tongue and no mouth line on
    the bear, no gills on the seal's fish, no brows on the fisherman, no saw marks on the snow blocks and no cracks in the
    ice. One piece."""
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
