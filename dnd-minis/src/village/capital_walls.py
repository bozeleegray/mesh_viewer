"""Royal Capital (#211, #212): curtain walls, wall tower and castle gatehouse.

Three buildings on the 25.4 mm grid that line up along a wall run (front = -Y, Z up, mm).
The wall-walk top is Z_WALK = 40 everywhere, so wall segments, towers and the gatehouse chain
together, locked by separate dog-bone clips that sit in half-sockets at the segment ends.

`capital_curtain_wall` (3x1) - two prints:
    wall         - a 75.9 mm run of dressed-ashlar wall with a battered plinth, a proud cornice under
                   the walk, a flagstone wall-walk 23 mm wide behind a crenellated outer parapet
                   and three blind cross arrow loops in dressed frames. Half dog-bone sockets
                   in the walk at both ends.
    clip         - the loose dog-bone clip, shown lying on the walk; it fills the two sockets of
                   abutting pieces.

`capital_wall_tower` (2x2) - three prints:
    tower        - a 38 mm round ashlar tower, 76 mm tall, on a battered plinth, with an open
                   32 mm bore (a 25 mm base stands inside), flagstone floor at wall-walk height,
                   a corbelled cornice, blind arrow loops, through loops into the chamber and two
                   arched doorways from the wall-walks of the two 25 mm wall stubs that run off
                   left and right along the front row.
    roof         - removable slate cone on a 45-degree eave with a lead finial; a plug locates it in
                   the bore.
    clip         - the dog-bone clip.

`capital_gatehouse` (3x2) - four prints:
    gate         - a plate with a cobbled road through a 28 mm arched passage in a 60 mm wide
                   gate block, ashlar with quoins, a voussoir arch ring with keystone on both
                   faces, a carved string course and a royal crest (a shield bearing a tower) over
                   the front arch, chain eye bolts, drawbridge hinge blocks with open pin notches,
                   a portcullis slot and a roof recess. Wall stubs run off both sides at the back
                   row so curtain walls line up.
    portcullis   - an iron-shod grid with spiked feet and a heavy top beam; drops into the slot.
    drawbridge   - a plank leaf with iron straps, hinge pegs and chain eyes, raised against the
                   front arch (the pegs sit in the hinge blocks on the plate).
    roof         - the removable battlemented roof platform: a flagstone deck with a crenellated
                   parapet on pointed-arch machicolations along the front and both sides (open
                   slots between the corbels), a windlass over the portcullis slot, a plank hatch
                   and a plug that drops into the recess.

Frame: x across, y along the road, z up; everything stays inside its footprint box."""
from detailkit import rustmodel


# ------------------------------------------------------------------ curtain wall
def curtain_wall():
    """Curtain Wall (#212), 3x1: the wall run and a loose clip."""
    return rustmodel.pieces("capital_curtain_wall")


def wall_tower():
    """Curtain Wall Tower (#212), 2x2."""
    return rustmodel.pieces("capital_wall_tower")


wall_tower.open_view = (("roof",),)
wall_tower.open_el = 60.0


def gatehouse():
    """Castle Gatehouse (#211), 3x2. See the module docstring."""
    return rustmodel.pieces("capital_gatehouse")


gatehouse.open_view = (("roof", "portcullis", "drawbridge"),)
gatehouse.open_el = 60.0

CAPITAL_WALLS = {
    "capital_gatehouse": ("Castle Gatehouse", (3, 2), gatehouse),
    "capital_curtain_wall": ("Curtain Wall", (3, 1), curtain_wall),
    "capital_wall_tower": ("Curtain Wall Tower", (2, 2), wall_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_walls.py",
#  "items": [
#   {"id": "village:capital_curtain_wall", "name": "Curtain Wall", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/capital_curtain_wall.jpg", "function": "curtain_wall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_gatehouse", "name": "Castle Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_gatehouse.jpg", "function": "gatehouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_wall_tower", "name": "Curtain Wall Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_wall_tower.jpg", "function": "wall_tower",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
