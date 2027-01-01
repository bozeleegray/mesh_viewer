"""Compose one race x class figure. The model is made in Rust (`dnd-models/src/heroes/mod.rs`)."""
from detailkit import rustmodel

from heroes.core import Hero


def build(race, cls, seed=None):
    """Build race x class. Returns (Manifold, Hero). seed is ignored: that of the model follows from its key."""
    for kit, folder in ((race, "races"), (cls, "classes")):
        if not kit.RUST:
            raise ValueError(f"{kit.KEY} is not modeled in Rust: write dnd-models/src/heroes/{folder}/{kit.KEY}.rs first (dnd-models/README.md)")
    hero = Hero(race, cls)
    return rustmodel.build(rustmodel.hero_key(race, cls), hero.info), hero
