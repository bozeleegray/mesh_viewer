"""Mountain Stone Town (#167): Mead Hall (`mtn_mead_hall`, #177).

A low, thick-walled stone feasting hall with carved timber beams, 3x2 squares. Two prints:

    hall  - dry-stone rubble walls with big long-and-short corner quoins on a flagstone floor.
            The front has a wide double door in a heavy carved timber frame (posts and a lintel
            beam incised with a chevron band) with both plank leaves folded back against the wall,
            a worn threshold step outside. The roof's tie beams run through the long walls: outside,
            eight carved beam ends project under the eaves (a ringed neck, an eye on each cheek and
            a notched snout, the underside cut back at 45 degrees so they print without supports);
            inside, each beam stub rests on the wall at the same height. Three small high windows in
            the back wall, one in each end wall.
            Inside: a long stone-kerbed hearth down the middle of the floor with logs, embers and a
            cauldron on three stones; a long table with two benches along the back, two shorter
            tables with benches along the front either side of the door path, set with tankards and
            platters; a raised dais at the west end carrying a carved high seat; ale casks (two
            standing, one on a cradle with a spigot) at the east end; round shields hung on the walls.
            Detail pass: a boar roasting on a spit (forked posts, crank) over the west end of the hearth;
            a stag's antlers on a plaque over the door; two spears crossed behind a round shield hung
            on the front wall either side of the door.
    roof  - removable 45-degree stone-slab roof with a deep eave overhang that shades the beam
            ends, dry-stone gables, joined ridge stones, crossed barge boards at both gables that rise
            above the ridge in carved horns, and a small slab-capped smoke louvre over the hearth;
            it drops in on a locating lip

Frame: front = -Y, x along the front, z up.
"""
from detailkit import rustmodel


def mead_hall():
    """Mead Hall (#177), 3x2. See the module docstring."""
    return rustmodel.pieces("mtn_mead_hall")


mead_hall.open_view = (("roof",),)
mead_hall.open_el = 72.0

MEAD_HALL = {
    "mtn_mead_hall": ("Mead Hall", (3, 2), mead_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_mead_hall.py",
#  "items": [
#   {"id": "village:mtn_mead_hall", "name": "Mead Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_mead_hall.jpg", "function": "mead_hall",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
