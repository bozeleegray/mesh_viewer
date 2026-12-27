-- Tables of a D&D catalog file. Used by dnd/build_index.py and, for imported files, by src/import.rs.
CREATE TABLE items (
    id            TEXT PRIMARY KEY,   -- <script>:<key>
    script        TEXT NOT NULL,      -- catalog | detail | heroes | village | maps: what builds it
    key           TEXT NOT NULL,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL,      -- monster | npc | hero | building | prop | map
    size          TEXT,               -- S | M | L
    base_mm       REAL,
    height_mm     REAL,
    grid_w        INTEGER,            -- footprint in 1 in squares (buildings, props)
    grid_h        INTEGER,
    source        TEXT NOT NULL,      -- Python or YAML file, relative to dnd/
    preview       TEXT,               -- image, relative to dnd/; NULL: a model in Rust, drawn by the viewer
    description   TEXT,
    superseded_by TEXT REFERENCES items(id),  -- baseline figure that has a detailed version
    hp            INTEGER,            -- standard hit points, as engraved under the base (detailkit/engrave.py)
    hp_note       TEXT,               -- why there are none: Folklore, Myth, Player character, ...
    armor_class   INTEGER,            -- from stat_block
    challenge     REAL,               -- challenge rating, from stat_block
    stat_block    TEXT                -- SRD stat block the numbers and damage tags come from: "Wolf (SRD 5.1)"
);
CREATE TABLE tags (id INTEGER PRIMARY KEY, facet TEXT NOT NULL, value TEXT NOT NULL, UNIQUE (facet, value));
CREATE TABLE item_tags (
    item_id TEXT NOT NULL REFERENCES items(id),
    tag_id  INTEGER NOT NULL REFERENCES tags(id),
    source  TEXT NOT NULL,            -- where the tag comes from
    PRIMARY KEY (item_id, tag_id)
) WITHOUT ROWID;
CREATE INDEX item_tags_by_tag ON item_tags (tag_id, item_id);
CREATE TABLE map_items (              -- what each battle map places on the table
    map_id   TEXT NOT NULL REFERENCES items(id),
    item_id  TEXT NOT NULL REFERENCES items(id),
    quantity INTEGER NOT NULL,
    PRIMARY KEY (map_id, item_id)
) WITHOUT ROWID;
CREATE VIEW tagged AS
    SELECT i.id, i.name, i.kind, t.facet, t.value, it.source
    FROM items i JOIN item_tags it ON it.item_id = i.id JOIN tags t ON t.id = it.tag_id;
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);
CREATE TABLE files (                  -- sources the build unpacks, and the preview pictures
    path TEXT PRIMARY KEY,            -- relative to the source tree, as items.source and items.preview
    kind TEXT NOT NULL,               -- source | preview
    zlib INTEGER NOT NULL,            -- 1: data is zlib-compressed
    size INTEGER NOT NULL,            -- bytes after decompression
    data BLOB NOT NULL
) WITHOUT ROWID;
