"""Mountain Stone Town (#167): Forge Hall (`mtn_forge_hall`, #172).

A large stone smithy with twin hearths, 3x2 squares. Two prints:

    hall  - thick dry-stone walls with big corner quoins on a flagstone floor; a large arched
            double door with a dressed voussoir ring and a carved chevron lintel in the front,
            two small windows each side of it and two high in the back wall. Inside, a forge
            hearth at each end: a waist-high stone hearth table with a firepot of coals, set
            against a chimney breast with an arched fire recess and a corbelled smoke hood, and
            a foot bellows feeding the firepot. Each hearth has its own anvil on a stone block and
            a stone quench trough. A tool rack with hanging tongs and hammers on the back wall,
            a coal bin and a stack of bar iron complete the room; the middle of the floor is left
            clear for figures.
    roof  - removable 45-degree slate roof with dry-stone gables, dressed ridge stones and the two
            stone chimney stacks that continue the breasts, dropping in on a locating lip

Frame: front = -Y, x along the front, z up. The west half is built and mirrored to the east.
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def forge_hall():
    """Forge Hall (#172), 3x2. See the module docstring."""
    return rustmodel.pieces("mtn_forge_hall")


forge_hall.open_view = (("roof",),)

FORGE_HALL = {
    "mtn_forge_hall": ("Forge Hall", (3, 2), forge_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_forge_hall.py",
#  "items": [
#   {"id": "village:mtn_forge_hall", "name": "Forge Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_forge_hall.jpg", "function": "forge_hall",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
