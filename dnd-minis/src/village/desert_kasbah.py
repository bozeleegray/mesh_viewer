"""Desert Oasis Town (#272): Fortified Tower House (#284, `desert_kasbah_tower`, 2x2), built on the shared
desert kit (village/desert_kit.py, #466).

A tall mud-brick tower house whose walls lean inwards as they rise (34 mm square at the sand, 29.2 mm at
the 74 mm wall top), with an engaged square turret on each corner that tapers faster than the walls and
rises 12 mm above them. The upper storey and the turret heads carry recessed brick patterns: a band of
lozenges with a saw-tooth course above it on each wall, columns of lozenges and blind pointed niches on
the turrets. Small windows with palm-log lintels, palm-trunk beam ends at the upper floor, patches of
bare brick, and a 31 mm pointed doorway at the front.

Three prints: base (sand plate and ground storey, open at the top), upper (the upper storey with its own
floor, which locates on a lip round the ground-storey wall top) and roof (flat walkable roof with a
stepped parapet, a hatch and the crenellated turret heads; it locates on a lip round the upper wall top).
Every lid prints flat on its underside; the lip grooves have 45-degree peaked roofs.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def desert_kasbah_tower():
    """Fortified tower house, 2x2, three prints: base (sand plate and ground storey with stores, a
    ladder, a door leaf, a shelf of pots, a quern and a basket), upper (upper storey with its floor, rug,
    cushions, table with a tea tray, wall rug, wall lamp and folded rugs) and roof (flat roof with a
    stepped parapet, a hatch and the four crenellated turret heads)."""
    return rustmodel.pieces("desert_kasbah_tower")


desert_kasbah_tower.open_view = (("roof",), ("roof", "upper"))
desert_kasbah_tower.open_el = 62.0


DESERT_KASBAH = {
    "desert_kasbah_tower": ("Fortified Tower House", (2, 2), desert_kasbah_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_kasbah.py",
#  "items": [
#   {"id": "village:desert_kasbah_tower", "name": "Fortified Tower House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_kasbah_tower.jpg", "function": "desert_kasbah_tower",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
