"""Forest Treetop Village (#314): Bowyer and Fletcher, Elk Stables and Overgrown Ruins.

- Bowyer and Fletcher (#332, `forest_bowyer`, 2x2): a round living-wood workshop on a moss plate.
  Base: curved wall (2.4 mm) with living-wood ribs, an arched 13 x 31 mm door with a branch frame,
  two round windows with mullions and a plank floor. Inside: a workbench with an unstrung stave, two
  arrows and a glue pot; three strung bows leaning on a wall rail; a barrel of arrows; two feather
  bins heaped with feathers. Outside: a stave drying rack on forked posts with four staves leaning on
  it, and a straw archery target on a tripod with two arrows in it. Roof: separate print; a cone of
  overlapping leaf shingles with a locating lip inside the wall and a curled-twig finial.
- Elk Stables (#333, `forest_elk_stables`, 3x2): an open-fronted living-wood stable. Base: wall shell
  with three arched stall openings framed in branches, barked trunk posts at the corners and between
  the stalls, ribbed side and back walls, a round window in each end wall. Inside: two branch-frame
  stall dividers (posts, two crooked rails, a crossed brace, lashings), a slatted hay rack heaped with
  hay in each stall, straw on the floor and a saddle on the left divider. Outside: a hollow-log water
  trough and a fence rail with a second saddle. Roof: separate print; a gable of leaf shingles with a
  barked ridge pole, branch barge boards, a lip inside the walls and elk antlers on the left gable.
- Overgrown Ruins (#334, `forest_overgrown_ruins`, 2x2, one piece of solid scenery): ashlar ruins with
  ragged broken tops on a moss plate. A corner tower stub carries a tree whose roots pour down its faces
  to the ground; the back wall has an intact round arch, a free-standing arch at the front right is
  broken (one pillar and a half arch stand, a voussoir lies on the ground). A flagstone floor with
  missing flags; a plinth with the broken feet of a statue, the fallen robed torso (hands clasped on a
  carved leaf) and the hooded head rolled away. Vines with leaves climb the walls; moss cushions sit
  on the wall tops; rubble lies at the wall feet.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ Bowyer and Fletcher (#332)
def forest_bowyer():
    """Bowyer and Fletcher (2x2). Pieces: base, roof."""
    return rustmodel.pieces("forest_bowyer")


forest_bowyer.open_view = (("roof",),)
forest_bowyer.open_el = 65.0


def forest_elk_stables():
    """Elk Stables (3x2). Pieces: base, roof."""
    return rustmodel.pieces("forest_elk_stables")


forest_elk_stables.open_view = (("roof",),)
forest_elk_stables.open_el = 60.0


def forest_overgrown_ruins():
    """Overgrown Ruins (2x2). Pieces: base (one print; solid scenery)."""
    return rustmodel.pieces("forest_overgrown_ruins")


FOREST_CRAFTS = {
    "forest_bowyer": ("Bowyer and Fletcher", (2, 2), forest_bowyer),
    "forest_elk_stables": ("Elk Stables", (3, 2), forest_elk_stables),
    "forest_overgrown_ruins": ("Overgrown Ruins", (2, 2), forest_overgrown_ruins),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_crafts.py",
#  "items": [
#   {"id": "village:forest_bowyer", "name": "Bowyer and Fletcher", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_bowyer.jpg", "function": "forest_bowyer",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_elk_stables", "name": "Elk Stables", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_elk_stables.jpg", "function": "forest_elk_stables",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_overgrown_ruins", "name": "Overgrown Ruins", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_overgrown_ruins.jpg", "function": "forest_overgrown_ruins",
#    "tags": {
#     "environment": ["forest", "ruins"],
#     "set": ["forest"]}}
#  ]}
# ///
