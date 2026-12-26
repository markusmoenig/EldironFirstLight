# Eldiron: First Light brush catalog

The editor has two project art sets. [First Light artwork](first-light/README.md) is the default. Select Classic under Style → Artwork for the original sheets documented below.

Run `cargo run --example catalog` from the repository root and open `target/catalog.html` in a browser. The generated page contains the three PNGs and both JSON files. It works offline and leaves the source files untouched.

Select **Placement defaults** for the first room, **Needs review** for tentative assignments, or **Animated loops** for automatic previews. Search by name, role or numeric identity such as `#294`. Click a thumbnail under the enlarged preview to pause on a frame. **Play** on a pose sheet lets you inspect the original order. It does not assign gameplay animations.

## How to read an entry

- `brush_index` identifies a brush permanently. Allocate new values from `next_brush_index` and advance it. Never renumber after sorting, fill a gap or reuse a retired number.
- `id` is a readable role such as `Lights.WallTorch`. The editor shows `name` under `group`. These descriptive labels are a first pass based on the drawings.
- `sheet` selects a PNG. Each frame is a zero-based `[column, row, width, height]` rectangle in 16-pixel cells. The viewer uses one-based row and column labels. A multi-cell drawing still has one brush identity. Source size says nothing about world size.
- `frame_ms` opts a brush into looping. The initial 160 ms timing is a preview choice. Character rows include several poses and actions. They remain in source order until clips are identified. Keep repeated frames inside a loop where the artist supplied them.
- `duplicate_frames` records a second identical drawing or sequence for coverage. It adds no extra swatch or playback frames.
- `review` flags uncertain names or groupings. Some are runs of adjacent terrain variations or interface pieces that may need splitting. Check these before offering them in the editor. Interface art belongs in the UI, outside the world palette.

## Meaning and placement

[brush-rules.json](brush-rules.json) assigns a starting placement type to a small set of numeric brush identities. Unlisted brushes have artwork only. The names are suggestions for the initial placement. Runtime state belongs to each placed object. The editor treats `SolidProp` and `Chest` as blocking by default. A fireplace also emits light through its Lights catalog entry. [Tile settings](../docs/how-to/artwork.md#change-tile-blocking) can override these movement defaults.

For example, brush 294 uses R17C9–R17C12 of the world sheet and defaults to a wall light. The torch and lava sequences match the old 3DStarter assignments. The proposed artwork inspector would store an override for a brush and frame in the project. Replacing a flame would update every torch using that artwork while keeping each torch's light settings. The multiplayer simulation can resolve placement defaults without decoding images.

Run `cargo test` to check identities, bounds, nonempty frames, exact duplicates, coverage, overlaps and references from placement defaults. These checks cannot verify artistic intent or actor poses.
