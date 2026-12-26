# Developing Eldiron: First Light

Run `cargo run` to open the native editor. New Project starts in Plan on the Overland hill above the bridge. New Blank Project starts with one empty map and stock libraries. The desktop host uses winit. The [Xcode project](apple/EldironFirstLight.xcodeproj) uses Swift and a Metal layer for macOS and iPad. Both hosts use the same Rust editor, wgpu renderer and Swash text.

The [First Light interface artwork](assets/first-light-ui.png) includes the lantern, view icons, controls, slate texture and dawn skyline. The editor uses the bundled Cinzel and Roboto fonts on all platforms. The map strip shows each map’s floors, walls and objects. In Plan + 3D, the plan’s upper-right handle resizes both dimensions. This is editor session state, so dragging the handle leaves the project and undo history untouched.

If the lantern changes, run `cargo run --example app_icons` to refresh the [app icons](apple/Assets.xcassets/AppIcon.appiconset) for macOS, iPad and the desktop host.

## Creator’s guide

The [First Light website](https://eldiron.com/) contains the editor manual, an interactive rendering comparison and [News](docs/news/). The [website instructions](docs/README.md#refresh-captures) cover the dusk banner, water and prop comparisons, social card and toolbar logo. Use `cargo test --locked --lib -- --ignored render_overland_header render_starter_props` to preview those scenes before refreshing all captures. Start with [a walk through the starter world](docs/how-to/first-walk.md).

- [Editor controls and saving](docs/how-to/editor.md), [actors, items and spells](docs/how-to/libraries.md) and [behavior graphs](docs/how-to/behavior.md)
- [Terrain](docs/how-to/terrain.md), [floors and stairs](docs/how-to/floors.md), [maps and travel](docs/how-to/maps.md)
- [Lighting](docs/how-to/lighting.md), [styles and palettes](docs/how-to/styles.md), [artwork and animation](docs/how-to/artwork.md)

For changes to an editor workflow, update its chapter in `docs/how-to/`. The [site instructions](docs/README.md) cover local previews, screenshots and link checks.

## Implementation notes

### Starter authoring

Keep the [starter plans](docs/how-to/authoring.md) reproducible through the editor. Run `cargo test --locked --lib authoring` to exercise the [rebuild and pointer tests](src/editor/tests/authoring.rs). The rebuild uses the starter as its reference, begins with the blank project, uses the valley command and editor tools, then saves and reloads before comparing the entire project. A separate check rebuilds Overland by hand, including all 1,152 corner heights, floor materials, objects and lights. The bridge test also walks above and below a crossing made from pointer strokes. Run `npm run refresh-images` in `docs/` to regenerate the plans and screenshots with a GPU.

Keep the valley construction in `Map::valley` shared between the generator and starter. The generator leaves doors local. Link destinations by map ID only after the maps exist. Automatic rail geometry is derived from adjoining spans. Explicit edge overrides live on one side of a shared edge. Movement and interaction checks must consult both sides on the current storey.

The starter and **Build Overland valley** use `Map::valley`. Keep `CRYPT_GATE` and `CRYPT_APPROACH` in [world.rs](src/editor/world.rs) aligned with the [door links](docs/how-to/authoring.md). Check the walk from the tavern to the Crypt and back with `cargo test --locked --lib terrain_walks_from_the_hill`. Keep the Small Tree (`#528`) on the canyon slope clear of the gate. Check the gate sightline from the hill and bridge with `cargo test --locked --lib -- --ignored render_overland_header render_three_views`.

### Terrain and construction

[Water](src/editor/water.rs) stores one source tile and an absolute level in sixteenths per basin. Rebuild the wet triangles with `Map::refill` on load, commit and construction previews. Keep the NE–SW diagonal in sync with `Patch::at`, the Plan shader and the scene mesh. Preserve the bed for collision. Check the surface against upper slabs and keep explicit return points accessible. Run `cargo test --locked --lib water` and `cargo test --locked --lib terrain_walks_from_the_hill`.

Build opens `FloorPage::Tools` in the [floor inspector](src/editor/ui/floors.rs). Keep floor navigation in the viewport toolbar. Show it only when the map has extra storeys. Use `cargo test --locked --lib build_and_floor_selector` to check creation, switching and undo. Keep `FloorPage::Houses` and `FloorPage::Bridges` separate and available only on outdoor Ground. Houses opens in selection mode. Bridges starts in selection mode on maps with a crossing and drawing mode elsewhere.

Keep the [bridge record](src/editor/bridge.rs), deck cells on Floor +1 and saved bank cuts in sync. Run placement, replacement and deletion on draft maps. Use `Map::place_bridge` for the starter valley too. Keep `Map::valid_bridges` in the load, preview and commit checks. Use `Bridge::handles` for drawing and hit testing. Both Plan and the Plan + 3D inset use `BridgeDrag::placement` for preview and release. Keep the project and brush unchanged until a valid drop. Run `cargo test --locked --lib construction_bridge` for both orientations, drag cancellation, material changes, bank restoration, undo, reload and traversal.

[Terrain joins](src/editor/view/terrain.rs) choose which outdoor floor can borrow pixels from each neighbour. Only a level bridge end samples across storeys. Keep the four compass bytes on `Vertex` aligned with `Uint8x4` in `gpu.rs` and `terrain_uv` in `ui.wgsl`. Zero means untouched. The high bit selects Classic and the other seven bits address the world sheet relative to column 16, row 2. Apply the mask before palette and lighting. Leave Plan, picking, collision and saved tiles unchanged. Run `cargo test --locked --lib terrain_joins` and, with a GPU, `cargo test --locked --lib -- --ignored render_terrain_joins render_three_views`.

Put stair creation and editing together on Stairs & ramps. Run `cargo test --locked --lib floor_tools` to check menu visibility, navigation and brush cancellation.

[Construction](src/editor/construction.rs) applies a placement to a draft map for both preview and release. Keep brush settings and the cached preview outside project history. Check the full footprint, upper cuts, authored events, section membership and headroom before committing. Keep terrain on Ground. The foundation field on an upper surface is an offset in sixteenths from its storey datum. A bridge uses the bank height minus one storey. Use `Map::building_cell` for new surfaces inside a house.

House and bridge drags share `construction::PlanDrag`, the draft preview and the commit path. [House handles](src/editor/house.rs) use the selected section’s bounds. Keep sections in creation order within each group. The first moves the whole building. Other sections move individually and keep their adjoining walls. Store the original floor tile and paint flag under walk-in interiors in `Map::house_floors`. Run `cargo test --locked --lib construction_house_drag` for the starter wing, linked entrances, upper rooms and cancellation.

Each rectangular section stores its bounds and style. Wings share the house number and base height. `Map::roof_joints` pairs equal-width gabled arms at the same level and rise when their ends align. Keep the geometry in `view/timber.rs` and the shared rise and material edits in sync. Test the diagonal valley, eaves and open joint with `cargo test --locked --lib construction_elbow`. Door cells retain their own link, fixture and facade. The starter inn uses `Placement::apply` for the hall, cask wing and both doors. Keep the [manual rebuild](src/editor/tests/authoring.rs) and `tavern_wing_walks_both_doors_after_reload` in sync with the starter. The [village tests](src/editor/tests/construction_tools.rs) cover edits to individual sections. Run `cargo test --locked --lib construction` for the pointer, save, movement and safety checks. The GPU test `render_construction` captures the house, bridge and pad tools.

### Architectural materials

[Framed openings](src/editor/opening.rs) use one anchor and up to two side cells. Use `opening::anchor` for door actions, light masks and shared state. Keep collision and floor height checks on each occupied square. A side cell records the wall it replaced so narrowing the opening can restore it. Use `Map::resize_opening` for both starter generation and editor changes. [Masonry](src/editor/view/masonry.rs) builds the frame and door leaves from one profile. Run `cargo test --locked --lib opening` for editing, movement, linked doors and the two-seat view. The guide capture comes from `render_authoring_materials`.

[Material selection](src/editor/materials.rs) keeps temporary edge brushes separate from saved [cell data](src/editor/world.rs). A `CellEdge` stores the boundary kind alone when the materials match its defaults. A custom assignment adds post and board IDs. A `Facade` stores the doorway’s `HouseTiles`. The renderer resolves tile IDs against the current atlas. Keep the default material IDs in the model so the inspector, rendering and reset actions agree.

Run `cargo test --locked --lib material` for pointer, persistence and geometry checks. The ignored `render_authoring_materials` capture shows the live Add wing drag, the finished tavern, its main entrance with custom materials and a fence with separate post and board tiles.

### One crate for First Light

First Light includes [RPGCore](https://github.com/markusmoenig/RPGCore) as three source modules in its single Rust package. A clean checkout can build without a sibling repository or Git dependencies. Change portable code in RPGCore. Run its tests, import it and verify that the generated files match.

```sh
cargo test --manifest-path ../RPGCore/Cargo.toml --workspace --locked
python3 tools/sync_core.py
cargo fmt --all
python3 tools/sync_core.py --check
cargo test --locked --lib
cargo package --locked
```

Use `--core PATH` to choose another checkout. Include the synchronized Rust files and shaders in reviews. The import adjusts Rust module paths. Ultimate RPG Creator retains its own Git pin, UI and saved project format. Test that maker independently before changing its pin. The code license is MIT OR Apache-2.0. Keep the individual artwork and font notices with the assets.

### Play and the development room

Run `cargo test --locked --lib tests::preview` after changing project creation, text input, placement, scripting or Play. [The Brass Seal](src/editor/tests/preview.rs) uses the editor commands, saves and reloads the map and checks the key, door, both choices and dialogue order. Run `cd docs && npm run refresh-images` on a GPU host to regenerate the downloadable project and guide images.

[Play controls](src/editor/playtest.rs) belong to the local session. Keep view mode independent of the launch origin. Enter and Shift+Enter start at the first arrival. Test both modes from a second map using From Here, change a light, switch views, then stop and check the editor camera, undo stack and project bytes. The small plan edits the test copy only.

[Text editing](src/editor/text_edit.rs) uses UTF-8 byte ranges with grapheme movement. Check mouse and Shift selection, cut, copy, paste, undo, redo and cancellation in a graph and a project field. Check Shift+Enter in dialogue. Desktop shortcuts must give the current field priority over graph and artwork commands.

The [gameplay checklist](concepts/gameplay.md) links the authoring surfaces and runtime. Run `cargo test --lib gameplay` for focused tests. The desktop checkpoint stores one slot per SHA-256 digest of the project in `.eldiron-first-light` under LOCALAPPDATA or HOME. The project stays untouched during Play. Local checkpoints and room snapshots are development files and can change before v1.

Run `cargo run --example local_room` in a writable directory with an optional project file after `--`. The host binds two trusted local seats on 127.0.0.1 ports 47301 and 47302. Each connection accepts one line. Read the current state before choosing the next sequence for that seat.

```sh
printf '%s\n' 'view' | nc 127.0.0.1 47301
printf '%s\n' '{"sequence":1,"action":"Forward"}' | nc 127.0.0.1 47301
printf '%s\n' '{"sequence":1,"action":"Interact"}' | nc 127.0.0.1 47302
```

See [Intent](src/editor/room.rs) for the command vocabulary. The host runs the Play adapter on one thread. It determines the target, applies the command and persists the shared map and private records to `first-light.room` before acknowledging. Run `cargo test --lib room::tests -- --include-ignored` to exercise recovery and loopback connections. Use separate working directories for different rooms. Anyone on the local machine can use either seat. Keep this test harness on loopback. The native Play button runs solo. Hosted accounts, authentication, public transport and a networked editor client remain future work.

The starter catalog lives in [provisions.rs](src/editor/provisions.rs). The development host accepts `Continue` for dialogue, `Order` for a companion, `CastAt` for a selected cell and `CastParty` for a spell, caster, recipient and target cell. Member ID 0 means the leader. The host checks visible targets and ownership. A player owns their companion records and active effects. Placement groups, fields and crop timers belong to the room.

### Perspective and cutaways

Use `Project::perspective_for` for each side of a map transition. The setting belongs to the project and its maps. Camera facing and storey still drive simulation. Use `Perspective::ALL` for the project and map choices. The saved options are `FirstPerson`, `TopDown` (2.5D) and `Isometric`. `Editor::view_angle` applies the viewport’s temporary perspective only outside Play. The 2.5D top-down preview uses an oblique parallel projection. Keep X and Z aligned with the screen and project each unit of height half a tile northeast. Anchor upright sprites and their spell markers at the projected floor. Use the same viewing ray for lighting, cutaways and depth. Keep editor and Play zoom separate. Both Apple and desktop hosts send input to the same Rust view.

[Projection](src/editor/view/projection.rs) supplies the basis for geometry, lighting and spell markers. Both overhead views record the projected quad ranges on the canvas for depth and alpha picking. Reset them each frame. Keep cutaways in the renderer so `Map::cap`, movement, sight checks and saves remain independent of the camera.

Run `cargo test --locked --lib perspective -- --include-ignored` on a GPU to check both Play modes, map overrides, picking, zoom and the guide captures. Run `cargo test --locked --lib isometric` for the room geometry checks. Inspect the lower floor under the Tavern gallery and the bridge above the river after changing visibility.

### Graphs and rendering

[Spell and item scripts](src/editor/scripts.rs) extend the native event wire format with typed activation nodes. The project stores edits by definition ID. Untouched spells resolve to a starting graph from the First Light catalog. Keep brush IDs independent of RPGCore preset order. The implicit root is node zero. Only the authoring draft uses a temporary behavior to reuse text and property editing.

[Activation](src/editor/activation.rs) uses RPGCore’s shared draft, magic and payment modules. Encounter Cast cards use Rules::execute_with_cast so a cancelled outer event cannot leak an inner cast. The embedded source matches [RPGCore `4e7c2a7`](https://github.com/markusmoenig/RPGCore/commit/4e7c2a7f5b52c46304c22b7ba4e8d34d5f17efdd). Run the tests in [tests/spells.rs](src/editor/tests/spells.rs) and refresh the library captures when changing the inspector or node vocabulary.

Each behavior maps a trigger to one graph. Node zero is the entry point in each graph. Address a step by behavior ID, trigger and local node ID. The [Events sidebar](src/editor/events.rs) and [graph editor](src/editor/graph.rs) operate on the same steps. Test the round trip with `cargo test --lib sidebar_event`. First Light development projects that used multiple entry cards on one canvas need to be recreated.

The [encounter adapter](src/editor/encounter.rs) binds stable placement IDs to reusable events. Only Play owns player and fixture state. Test the encounter with `cargo test --lib crypt` and capture its inspector and Play view with `cargo test --lib render_crypt_encounter -- --ignored`.

3D, Plan + 3D and Play use the same per-pixel lighting. The renderer uses the 16 nearest active lights within range. Solid cells and closed door cells block direct light. Props and actors have soft contact shadows on the floor. The cool distance fog, ceiling beams and stone door frames are generated by the renderer. Use the Style inspector to adjust the fog. The grade uniform reserves row zero for the style and the next 16 rows for spatial effects. Keep the Rust layout aligned with `ui.wgsl`. Spell icon overrides use the atlas strip below the brush sheets. The [directional pose cache](src/editor/direction.rs) starts at `ART_HEIGHT`. Text uploads start beyond `direction::END`.

The [First Light artwork](assets/first-light/README.md) and Classic sheets share frame indices. The project stores the choice independently of map styles. Resolve artwork through `Library::uv` and use `Library::symbol` for small-creature thumbnails. The editor keeps pasted bytes at their native size and resamples only for display. Item and spell icon brushes live in separate ID ranges. Keep their slots stable when editing starter definitions. The source catalog viewer covers the Classic sheets.

Store compass headings on placements. Resolve the artwork row per viewer with `direction::row`. The [pixel rigs](src/editor/direction/rig.rs) draw native poses on demand. The front stays in the base atlas. Other rows and both grips accept sparse project overrides. Invalidate the cached raw and recolored poses when the art set, replacements or mapping changes. Run `cargo test --locked --lib directional_` for camera, pixel, combat and inspector checks. Run `cargo test --locked --lib -- --ignored render_directions render_actor_directions` for the guide images.

The [humanoid renderer](src/editor/direction/rig/human.rs) uses brush 783 as its common pose and grip template. Keep the hand anchors in final screen coordinates. Resolve equipped item IDs to drawing models before looking up a cached pose. Cache keys include the resolved equipment. A live empty slot overrides the starting item. The [shared rules](src/rpg_rules/encounter/equipment.rs) validate slots, inventory and physical protection. Run `cargo test --locked --lib -- --include-ignored humanoid other_seat_sees` for the inspector, equipment, checkpoint and room checks and both guide captures.

The [Character Creator](src/editor/creator.rs) stages appearance, loadout and project presets outside the map history until Apply. Keep appearance validation in RPGCore and run `python3 tools/sync_core.py` after editing the shared definitions. The [portrait and head patterns](src/editor/direction/rig/identity.rs) use the same ink ramps as the body. The cache distinguishes the eight directions from the portrait and includes appearance and gear in the key. Use `cargo test --locked --lib creator -- --include-ignored` to exercise the controls, reload and Play, verify the native inks and capture both tabs and the lineup.

[Dialogue](src/editor/adventure.rs) keeps the speaker ID on each page. Questions and shops resolve it from the pending behavior. Use the [shared portrait renderer](src/editor/ui/adventure.rs) for short remarks, pages and offers. Keep actor names out of the dialogue body and keep system receipts separate from speech. Run `cargo test --locked --lib -- --include-ignored keeper_ only_the_customer render_libraries` for the Tavern flows, room visibility and guide captures.

Keep brush numbers stable across art sets. Set bulky props to `SolidProp` in [brush-rules.json](assets/brush-rules.json). The walking tests cover both 3D Objects and Billboards. Keep rock and torch tiles passable. `Project::blocking` records changes to the default floor and object rules by brush number. Use `Library::tile_blocked` for movement and destination checks. Preserve structural checks and runtime placement overrides in `passable_at`. Run `cargo test --lib blocking -- --include-ignored` to exercise the inspector, save and reload, undo and runtime overrides, and capture `target/tile-blocking.png`.

[Static props](src/editor/view/props.rs) use the project’s `PropMode` in Style → Artwork. Build fixed meshes from both atlases and rebuild the cache on art changes. Local +Z faces south. The placement’s `Cell::heading` stores north, east, south and west as 0, 2, 4 and 6. Keep tile picking and collision independent of the mesh. Plan draws a flat icon with a facing arrow on selection. Only the torch and brazier flames turn toward the camera.

Run `cargo test --locked --lib props` for atlas and starter coverage and `cargo test --locked --lib quarter_turns` for placement editing. With a GPU, `cargo test --locked --lib -- --ignored render_prop_modes render_starter_props` captures the controls and matched comparisons. The outdoor rock grouping and Crypt still life use disposable copies of the maps.

Run `cargo test --lib artwork -- --include-ignored` to verify both sets and capture the same Crypt view in `target/art-first-light.png` and `target/art-classic.png`. The sheet preview is `target/artwork.png`.

The [sidebar and inspector](src/editor/ui/library.rs) share the main editor canvas, history and keyboard shortcuts. The [library](src/editor/library.rs) uses stable project IDs and First Light brush references. The [Play adapter](src/editor/adventure.rs) resolves targets and handles movement, event dispatch, travel, screen effects and local audio. Linux builds need ALSA development headers (libasound2-dev on Debian). Headless RPGCore has no audio dependency.

## Tests and build tools

- Run `cargo test --lib -- --include-ignored` on a GPU host to include the library, graph and Play captures. Run `cargo check --lib --no-default-features --features editor --target aarch64-apple-ios-sim` to check the Apple simulator library.

- `cargo test --lib graph_` checks graph editing, staged execution and project reloads. Run `cargo test --lib render_event_graph -- --ignored` for the graph capture.
- `cargo test` checks brush coverage, edits, undo, room creation, picking, play isolation and project round trips.
- `cargo test --lib terrain_previews -- --ignored` renders the terrain tools, valley, bridge and tavern exterior under `target/`. Inspect `water-tool.png` and `valley-torchlight.png` at the starter level of 2.25. The hilltop camera faces north at 18:12. The separate `under-bridge.png` example lowers the level to 0.75.
- `cargo test --locked --lib -- --include-ignored ceiling` checks [ceiling defaults and room overrides](src/editor/ceiling.rs) through the editor, including inheritance, beam direction and spacing, openings under solid storeys, undo, serialization and invalid tiles. It renders three guide images on a GPU. The Rust surface cap and the rendered underside must agree. The sky flag is negative for an interior opening, zero for a closed interior and positive for outdoor lighting.
- `cargo test --lib render_tavern -- --ignored` renders both floor plans, the hall, cask room, stairs, gallery, ramp and basement under `target/`.
- `cargo test --lib render_previews -- --ignored` requires a GPU. It checks torch falloff against an unlit render and writes Plan, Plan + 3D, 3D, compact and Play previews under `target/`.
- `cargo test --lib render_project_colors -- --ignored` checks the live grade and undo on the GPU and writes the Artwork and Color FX previews under `target/`.
- `cargo test --lib render_overland -- --ignored` renders the Map inspector, daylight, dusk, night, travel and interior views under `target/`.
- `cargo test --lib render_output_palette -- --ignored` verifies the output colors across all five techniques and compares GPU dithering with the shared software mapper. It writes `target/output.png` and `target/output-picker.png`.
- `cargo test --lib render_style_inspector -- --ignored` checks all technique sliders, custom Woodcut inks and Compare, and writes Style inspector previews under `target/`.
- `cargo test --lib render_styles -- --ignored` renders two fixed Crypt viewpoints at the same animation time in every style and writes comparisons under `target/styles/`.
- `cargo test --no-default-features --lib` tests the catalog and walking surfaces without a window or GPU.
- `cargo run --example catalog` creates the [offline artwork review](assets/README.md).
- For Xcode, install the Rust targets for the destinations you use. On Apple silicon these include `aarch64-apple-darwin`, `aarch64-apple-ios-sim` and `aarch64-apple-ios`. Open the project and select the EldironFirstLight scheme. Device signing is configured locally.

The [concept](concepts/CONCEPT.md) describes the wider design. The bundled Roboto and Cinzel fallback fonts have their OFL notices in [assets/fonts](assets/fonts).

## Desktop distribution

Keep [the changelog](CHANGELOG.md) current for every preview. Use the [News guidelines](docs/README.md#maintain-the-guide) to summarize all changes since the last milestone when the next 0.x.0 ships.

The [release instructions](docs/README.md#publish-desktop-downloads) cover GitHub Actions, signing and Pages. Run `cargo test --lib -- updates::tests menu::tests` to check the updater and keyboard dispatch. The portable Windows and Linux editors check signed releases at startup. Debian installations use APT.

Run `bash packaging/test-clipboard.sh` on Linux as a regular user with xvfb, xauth, xclip, sway and wl-clipboard installed. It exchanges PNG frames and UTF-8 text with other processes on isolated X11 and Wayland displays. Run `FL_VERIFY_LIVE_UPDATES=1 cargo test --locked --lib -- published_updates_match --ignored --nocapture` to verify both published portable binaries against the signed feed without installing them.

Keep [editor commands](src/editor/menu.rs), the Xcode command groups in [EditorApp.swift](apple/EditorApp.swift) and the [shortcut reference](docs/how-to/editor.md#menus-and-shortcuts) together. Use `section` for the first command after a separator and mirror that boundary with `Divider()` in SwiftUI. AppKit and the Windows/Linux menu read `Item::separator_before`. The Swift host sends shortcuts through the same Rust dispatch via `fl_shortcut`.

### Direct Mac distribution

Run `bash packaging/build-mac.sh` from a clean checkout with Xcode and both `aarch64-apple-darwin` and `x86_64-apple-darwin` Rust targets installed. The unsigned universal app is staged in `target/mac-package/`. Move that directory aside before repeating the build. The distribution script pins the [Sparkle release](https://github.com/sparkle-project/Sparkle/releases/tag/2.11.0) and checks its SHA-256 digest before use. Normal Xcode, iPad and Cargo builds do not bundle Sparkle.

[Publishing the Mac download](docs/README.md#publish-the-mac-download) uses a temporary signing keychain on a GitHub-hosted runner. The Apple notary submission ID is logged in the signing step. A failed submission, failed signature check or missing notarization ticket blocks publishing.
