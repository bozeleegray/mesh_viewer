"""Race x class hero figures (#1320): every first-party playable species with every class.

The figures are modeled in Rust (`dnd-models/src/heroes/`). The files here hold the description, name, size, tags and color
of each race (`races/<race>.py`) and class (`classes/<class>.py`). `compose.py` asks the Rust program for one
combination; `build_heroes.py` builds, validates and renders keys `<race>_<class>`.
"""
