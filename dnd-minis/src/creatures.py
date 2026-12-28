"""Non-humanoid monsters and special undead. All models face -Y with feet at z=0.

They are modeled in Rust: dnd-models/src/models/baseline_KEY.rs, shared shapes in kits/baseline.rs, humanoid.rs and skull.rs.
catalog.py scales them to their base and puts them on it."""
from detailkit import rustmodel


def figure(key):
    """Builder of a baseline figure without its base."""
    return lambda: rustmodel.pieces("baseline_" + key)["figure"]


def dire_wolf():
    return figure("wolf")().scale((1.75, 1.75, 1.75))
