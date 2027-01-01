"""Baseline figures. All models face -Y with feet at z=0.

They are modeled in Rust: dnd-models/src/models/baseline_KEY.rs, shared shapes in kits/baseline.rs and humanoid.rs.
catalog.py puts them on their base."""
from detailkit import rustmodel


def figure(key):
    """Builder of a baseline figure without its base."""
    return lambda: rustmodel.pieces("baseline_" + key)["figure"]
