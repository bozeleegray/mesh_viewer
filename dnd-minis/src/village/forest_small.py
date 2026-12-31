"""Forest Treetop Village (#314): the three 1x1 pieces.

- Mushroom House (#331, `forest_mushroom_house`): a fey house in the hollow stalk of a giant mushroom.
  Base: moss plate, flared hollow stalk with a round-topped door, two round windows with raised frames,
  a stool and a bedroll on a rug inside, a sleeping loft with a chest and a ladder, two bracket-fungus
  shelves with jars and a book, a glow-mushroom lamp, a stepping-stone path and a cluster of small
  mushrooms. Cap: separate
  print; a plug drops into the stalk mouth; flat seat ring, 45-degree gill skirt with radial gills, domed
  top with raised spots.
- Hanging Pod Dwelling (#317, `forest_pod_dwelling`): a woven pod hung from a branch. Stand: moss plate,
  a barked trunk in the back-right corner with buttress roots and a branch arm sweeping over the plate,
  knots on the branch either side of the hanger seat, leaf sprays. Pod: separate print; egg-shaped hollow
  shell wrapped in crossing woven strands, a round door with a rim and a twig perch, a 45-degree cone
  underneath ending in a bound tassel knob, and a rope hanger that ends in a hook laid over the branch.
- Ranger's Lookout (#322, `forest_ranger_lookout`): a slender trunk that forks into four limbs under a
  square plank deck. Base: moss plate, buttress roots, trunk with bark ridges and snapped branch stubs,
  four limbs with locating pins on their tips, a cross bar under the deck front and a rope ladder hung
  from it; a bear has climbed the trunk after a wild bees' nest. Lookout: separate print, 25.0 mm square deck (one 25 mm base stands on it), corner posts with
  splayed rails kept outside the 25 mm circle, and a lantern on a bracket.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel
from village.vkit_organic import bark_trunk as _bark_trunk, buttress_roots as _roots, chain as _chain


def mushroom_house():
    """Mushroom House (1x1). Pieces: base, cap.

    Detail pass (#2777): a fat caterpillar with a napkin round its neck lies on the cap and eats the roof; three bites are
    missing from the rim and it holds the fourth. The owner, a gnome in nightshirt and nightcap, stands in the doorway and
    offers it a lettuce on a hay fork instead. A small caterpillar has started on the toadstools beside the house."""
    return rustmodel.pieces("forest_mushroom_house")


mushroom_house.open_view = (("cap",),)
mushroom_house.open_el = 75.0


# ------------------------------------------------------------------ Hanging Pod Dwelling (#317)
def pod_dwelling():
    """Hanging Pod Dwelling (1x1). Pieces: stand, pod."""
    return rustmodel.pieces("forest_pod_dwelling")


# ------------------------------------------------------------------ Ranger's Lookout (#322)
def ranger_lookout():
    """Ranger's Lookout (1x1): a bear has climbed the trunk after a wild bees' nest. Pieces: base, lookout."""
    return rustmodel.pieces("forest_ranger_lookout")


ranger_lookout.open_view = (("lookout",),)

FOREST_SMALL = {
    "forest_mushroom_house": ("Mushroom House", (1, 1), mushroom_house),
    "forest_pod_dwelling": ("Hanging Pod Dwelling", (1, 1), pod_dwelling),
    "forest_ranger_lookout": ("Ranger's Lookout", (1, 1), ranger_lookout),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_small.py",
#  "items": [
#   {"id": "village:forest_mushroom_house", "name": "Mushroom House", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "mushroom_house",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"],
#     "theme": ["mushroom"]}},
#   {"id": "village:forest_pod_dwelling", "name": "Hanging Pod Dwelling", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "pod_dwelling",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_ranger_lookout", "name": "Ranger's Lookout", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "ranger_lookout",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
