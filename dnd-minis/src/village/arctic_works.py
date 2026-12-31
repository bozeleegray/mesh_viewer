"""Arctic Village (#188): Kayak Boathouse, Ice Wall Gate (with a matching straight wall segment) and
Sauna Hut, built on the shared kit (dnd-models/src/kits/arctic_*.rs).

  arctic_boathouse  Kayak Boathouse (#203, 3x1): a long round-log shed, open along the front, on a
                    snow plate. Two kayaks rest on 45-degree wall brackets on the back wall, a large
                    open hide boat (umiak: flared hull, inner ribs, thwarts, raised bow and stern)
                    sits on two trestles, and three paddles hang on the walls. The low plank gable
                    roof carries a snow layer and lifts off locating rails on the three wall tops.
                    Detail pass (#2790): in the umiak, still on its trestles, the hunter looks out for a
                    walrus, harpoon in one hand, the other over his eyes. The walrus sits behind him,
                    holds a paddle and looks out as he does. Only the puffin on the bow has noticed.
                    Pieces: base, roof.
  arctic_ice_gate   Ice Wall Gate (#204, 3x1): a 14 mm wall of packed snow laid in ice-block courses
                    (staggered head joints, some glassy proud blocks) that corbels out at 45 degrees
                    on both sides to a 25.2 mm plank walkway with a crenellated ice-block parapet on
                    the outer (front) side. The passage (18 mm wide, 30 mm clear under a timber
                    lintel) has a 45-degree corbelled head and a timber frame; two plank gate leaves
                    stand open against the inner face; sled ruts run through it. One piece.
  arctic_ice_wall   Ice Wall Segment (#204, 1x1): the same wall section without the gate. Block
                    joints, plank seams and crenels repeat every 12.7 mm from x = 0, and every piece
                    ends 0.15 mm short of its grid edges with a half crenel, so gate and segments
                    butt end to end on the grid. One piece.
  arctic_sauna      Sauna Hut (#205, 2x1): a round-log hut with notched corners on a snow plate. A
                    plank floor, a door with a timber frame and a plank leaf standing open inward,
                    a vent in the right end wall; inside, a two-tier plank bench with a birch whisk,
                    a fieldstone stove with a fire mouth, logs and a heap of sauna stones, and a
                    water bucket. A snowman leans back on the lower bench in a felt hat and melts:
                    an eye and a button have slid, the carrot droops, meltwater runs down the bench
                    into a puddle (#2544). Two hares want the carrot: one, on a log, empties the
                    ladle over the stones, the other waits below with a napkin round its neck. A
                    leveret lies on a towel with a cloth over its eyes; the snowman's top hat and
                    scarf are beside it. The snow-covered plank gable roof with a smoke vent
                    lifts off a locating lip. Pieces: base, roof.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def boathouse():
    return rustmodel.pieces("arctic_boathouse")


boathouse.open_view = (("roof",),)


def ice_gate():
    return rustmodel.pieces("arctic_ice_gate")


def ice_wall():
    return rustmodel.pieces("arctic_ice_wall")


def sauna():
    return rustmodel.pieces("arctic_sauna")


sauna.open_view = (("roof",),)
sauna.open_el = 80.0


ARCTIC_WORKS = {
    "arctic_boathouse": ("Kayak Boathouse", (3, 1), boathouse),
    "arctic_ice_gate": ("Ice Wall Gate", (3, 1), ice_gate),
    "arctic_ice_wall": ("Ice Wall Segment", (1, 1), ice_wall),
    "arctic_sauna": ("Sauna Hut", (2, 1), sauna),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_works.py",
#  "items": [
#   {"id": "village:arctic_boathouse", "name": "Kayak Boathouse", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "boathouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_ice_gate", "name": "Ice Wall Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "ice_gate",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_ice_wall", "name": "Ice Wall Segment", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "ice_wall",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_sauna", "name": "Sauna Hut", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "sauna",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
