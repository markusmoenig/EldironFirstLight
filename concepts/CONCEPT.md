# Eldiron: First Light

## Handoff for the first prototype

**Eldiron: First Light** is the internal name for the dedicated first-person retro RPG maker in the Eldiron family. Use `EldironFirstLight` for the repository and directory, `eldiron-first-light` for the Cargo package and `eldiron_first_light` for Rust imports.

The goal is to make building a world as enjoyable as exploring it. A creator who can draw pixel art should be able to make an adventure without learning 3D modeling. First person is the default. In 0.3, the same adventure can also be played in 2.5D top-down or isometric view.

**Decision status.** Build a focused first-person maker in a fresh repository. Keep Ultimate RPG Creator’s shared Rust/wgpu editor, thin Xcode host and authoritative multiplayer design. Begin with meaningful brushes, then test construction and exploration together. The [Plan](editor-plan-v1.png) and [Plan + 3D](editor-mixed-v1.png) mockups guide the editor. The grid, rendering details and character art remain open to testing.

**The question that matters most** is whether Markus, after spending an evening making a room, wants to come back tomorrow and build the room behind the next door.

## Why start over?

Markus built Eldiron as a Swiss Army knife for making RPGs. Over five years it grew to cover top-down, isometric, 3D and text games, custom rules, procedural art, networking and many other workflows. It became too cumbersome for him to enjoy making games with it. Asking him to finish a showcase RPG in that editor would leave the central problem unsolved.

Ultimate RPG Creator (URPG) brought the enjoyment back. It picks a particular kind of game, supplies the art and rules, and lets the creator make a small change and experience it immediately. In its first encounter tutorial, you place a villager, write a greeting and talk to them. You can change the line during Play and see the new answer on the next interaction. Aim for that same short distance between an idea and its result.

The two tools have distinct identities.

| Project | Creative experience |
| --- | --- |
| Ultimate RPG Creator | Paint a top-down, party-based adventure in the tradition of Ultima IV and V. |
| Eldiron: First Light | Step inside a world you built, explore it at eye level and change it as you go. |

Take inspiration from the physical interactions of Ultima Underworld, the freedom of Daggerfall, the colorful sprite characters of Might & Magic VI and the atmospheric lighting of Lunacid. Develop an original visual identity from the existing Eldiron artwork.

## Three perspectives on one world in 0.3

Start with a road where the player can see the tavern and the Crypt gate together. Walk into the Crypt and see the lock at eye level. The creator chooses where that change happens. All three views draw the same geometry, including the bridge, the space below it, stairs, lights and actors.

In **Map → View**, choose **First person**, **2.5D top down** or **Isometric** for the project. Each map can inherit that choice or override it with any of the three. For example, use 2.5D for the road, first person for the Crypt and isometric for the Tavern. Both Play modes resolve that choice on entry. Preserve the source view during a blend.

In **3D** and **Plan + 3D**, three icons at the top left of the viewport preview the scene from the same position. The eye shows first person, the grid previews a 2.5D top-down view inspired by Ultima VI and VII, and the cube shows an isometric cutaway. The 2.5D view keeps the ground grid square and draws height diagonally, so you see the faces of walls, doors and steps. Characters stand upright. **Plan** stays flat. The editing tools stay at the bottom left in all three layouts. Previewing an angle never changes the saved game camera. Stop Play to restore the preview and its zoom.

Both overhead cameras follow the player at a fixed angle. A gold marker shows the player's facing, including for single-view artwork. Each viewer resolves the visible sprite angle locally from the world heading and camera. Keep the player's position, facing, interaction range and spell rules the same across views. Zoom is local to the viewer. A multiplayer host can resolve movement and interactions without trusting the camera or what a client can see.

Cut ceilings, beams and foreground walls in the renderer. Keep enough stone to read the boundary. In 2.5D show the active floor and descending stairs. In isometric view reveal the hall and gallery together where the space is open and cut back overhead slabs that cross the player. Preserve outdoor facades and pitched roofs. Climbing upstairs changes the active floor. Collision, light occlusion, headroom and the saved building stay intact. In the editor, a visible object on another storey must never redirect an edit to the floor below.

See [Choosing a perspective](../docs/how-to/perspective.md) for the three starter scenes and the mixed-perspective walkthrough.

## What a first session could feel like

Open the maker on the Overland plan. A path between headstones leads to two burning torches and a stone gate. Switch to 3D and drag the toolbar clock towards evening. Turn with A/D or drag to look. The last daylight fades over the trees. Walk up to the gate in Play and enter Crypt.

1. Explore the lit burial chamber, then follow the west passage to Cellar or the east passage to Vault.
2. Return through the southern gate. The world clock has kept running underground.
3. Stop Play. Move a torch or paint a room and connect it to a corridor.
4. Give the new map its own style and use Replay to see how it feels to arrive.
5. Link a door to it. Play again and walk through.

That is the first creative loop to aim for. It should work with the supplied art and defaults, without a project setup wizard, asset import or scripting.

Imagine where it could lead. Start in a coastal village, enter the tavern, question the innkeeper, find a passage in the cellar and descend into a flooded crypt. A shared clock could govern shop hours, night encounters and locked gates.

## Pixel art

Keep the original silhouettes, uneven edges and strong patches of local color. The red knight, old iron cask, lantern and potion set the scale. Use the shared 49 colors across the set and a few deliberate highlights on each material. Leave room for the torchlight to do the rest.

First Light and Classic are project-wide artwork choices under **Style → Artwork**. The maps keep their own rendering styles and transitions. Changing artwork never changes a brush identity, event, placement, clock or collision. Small creatures share the same baseline with humanoids in a 32 × 64 cell. The editor trims spare space in the picker and Plan. Copy and Paste use the full frame.

## First step — give the artwork meaning

The [brush catalog](../assets/tileset.json) groups the supplied drawings into named brushes. Follow the [catalog guide](../assets/README.md) to inspect the sheets, review provisional assignments and check the [placement defaults](../assets/brush-rules.json). A wall torch is one brush with several flame frames. The same brush can provide the Plan icon and the first-person artwork. The placed torch owns its light settings.

Maps store a permanent brush number. The chest is `#712`, with the catalog role `Props.Chest`. A future tileset importer can match roles while preserving the project’s numbers, placement rules and events. Changing sheets or replacing frames already leaves those references intact.

Choose a brush in **Tiles** to set **Blocking** or **Non-blocking** across the project. A floor and a placed object can each stop movement. A behavior can temporarily override the placement in Play. Returning to **Tile default** restores the project rule. Building materials are visual, and structural walls and gates retain their own movement rules.

## First editor experiment — build and walk through a room

Start in a furnished room. Draw an adjoining room, connect it, place a torch and walk through the result. Test the visuals and the editing experience in this same small project. Use the original artist-made PNGs listed below.

- Build one small room, a short corridor and a door that opens. A hand-authored test map is enough.
- Give the player free first-person movement, mouse look and collision with walls and the closed door.
- Put a flickering torch on the wall. Place one billboard character beyond the doorway and a chest or other recognizable prop nearby. Use an existing animation if its frames are clear.
- Try crisp nearest-neighbor textures, warm local light, distance fog and a low internal rendering resolution. Check the scene in neutral light too. Shadows and ambient occlusion can wait.
- Look at the character from across the room, at combat distance and face to face. Move past it and turn around. Check its silhouette, apparent size, ground contact and how it fits the architecture.

**Review the result with Markus.** Is the room inviting? Can you recognize the character and read the doorway? Do you want to walk farther? If close-ups are weak, compare one carefully redrawn character at a higher resolution in the same scene before committing to a new art pipeline.

## Proposed editor

**Plan**, **3D** and **Plan + 3D** share the same editable world. Plan uses a flat grid with centered symbols and no cast shadows or raised wall edges. In 3D, walk around and decorate at eye level. Plan + 3D anchors the interactive plan at the lower left of the first-person view. Drag its upper-right handle to change width and height independently. Keep the size for the editor session and leave room for the toolbar and touch controls. Keep the brush palette, selected object and inspector consistent across views. Preserve camera position and facing. In 3D, Plan + 3D and Play, W/S walk, A/D turn, Q/E strafe and F uses doors and gates. The arrows and J/L remain available. Plan keeps WASD panning, E for Erase and F for Fit. Both hosts use the same [Rust key bindings](../src/editor/keyboard.rs). Allow players to remap them in future settings.

Walk in 3D to check a scene. Use **Play in Editor** (Enter) or **Full Screen Play** (Shift+Enter) for a real test. Both run one disposable simulation. The first keeps a plan, brush palette, clock, lighting and event controls around the viewport. The second uses the whole application window. Switching views during exploration preserves the session.

**From Start** uses the first map’s saved arrival and facing. **From Here** uses the current editor map, storey and camera. Each new test spawns the project player with their starting inventory. Stop restores the project, camera, preview style and door state. Keep test edits out of authoring history and the saved project. In shared worlds, the server owns travel, spawning and rewards. A local test camera or test brush confers no permission to change the shared world.

 In the Artwork inspector, support copying a selected frame to an external image editor and pasting a replacement. Keep changes in the project, preserve the original sheet and update all views using the brush.

Keep a visual brush palette close at hand. Offer rooms, corridors, stairs, arches, floors, doors, lights, furniture, NPCs, monsters, treasure, switches, traps and atmosphere as the vocabulary grows. Clicking a wall with the door brush should create an opening and a working door. A merchant should be ready to trade. A torch should include its flame and light.

Select an object to change the few properties that matter in the game. A door might show **Appearance** (Oak), **Opening** (Swing), **Locked**, **Requires** (Brass Key) and **Sound** (Creak). Try a second small authoring exercise where the creator places the key in a chest and tests the locked door.

For custom interactions, add an event and edit its steps in the right sidebar. For example, **On Talk → Say** gives an actor a line of dialogue. Keep ordinary tasks independent of graph editing, material authoring and rules configuration. Opening a chest in Play leaves it ready for the next test. Shared events belong to library definitions. **Copy for this placement** separates a placement’s events while retaining the player-facing prompt. Object events follow the object, tile events stay at the location and ground events belong to the floor material.

The [Ink plugin concept](plugins.md) explores how a writer could bring an external story into **On Talk**. Keep visual events as the default workflow. Revisit the idea with a sample conversation before committing to a plugin API.

## A first adventure in 0.2.1

[The Brass Seal](../docs/how-to/brass-seal.md) is the small authoring test. Draw a room, mount two torches on a dividing wall, set an arrival, bind the key chest and door and let the player free the Warden. A torch clicked onto a wall occupies the adjacent exposed square towards the camera. Protect actors, chests and doors on that square. Keep the question readable on the graph. A yes/no choice only shows currency when the player is trading. Show the last dialogue before the completion screen.

The [tutorial test](../src/editor/tests/preview.rs) saves, reopens and plays the authored room. It checks both answers, the locked door and the one-time reward. The website offers the same project for download. Use this path to check the first session after changing a tool.

Text fields open with their existing value selected. Give the user a visible selection, caret, clipboard and local undo history. Apply commits the edit to the active draft or project. Cancel leaves it alone. Dialogue supports explicit line breaks and multiple pages.

## The starter world as an editor test

A creator should be able to start with **New Blank Project** and [rebuild the example](../docs/how-to/authoring.md) without editing a file. The blank world keeps the stock art, libraries and reusable interactions. Its Warden has a neutral greeting and the Innkeeper offers a lantern. **New Project → Starter World** includes the Crypt directions and Warden’s health cost. An empty map can generate the Overland valley with its exact terrain, plants, cemetery, crossing and tavern exterior. The result consists of ordinary editable cells, heights and floors. The Crypt gate and both tavern doors start local so the creator can choose the destination maps.

The [rebuild test](../src/editor/tests/authoring.rs) compares a reopened project against all five original maps, including the eight door links, placement identities, lighting and styles. The guide includes [floor grids and object positions](../docs/static/starter-plans.txt) generated from the example. Extend the controls and the test when a new starter feature needs authoring data.

## Scope of the world

First Light aims for the immediacy of Ultimate RPG Creator, the physical exploration of Ultima Underworld, the atmosphere of Might & Magic VI and the individuality of an Ultima Online player. A creator should be able to make a complete adventure using brushes and supplied artwork.

### What the classics suggest

Dungeon Master and Eye of the Beholder make excellent use of separate dungeon floors and grid movement. [Ultima Underworld’s tile format](https://bootstrike.com/Ultima/Online/uwformat.php) adds floor heights, four directions of slope and special bridge objects. [Daggerfall’s manual](https://downloads.ctfassets.net/rporu91m20dc/64TCuMQANyymi2m88GoYQG/a7bf45a208dca3d23fef1fc8825b0c0e/manual_daggerfall_pc_en-us.pdf#page=51) describes even staircases above staircases, and the resulting challenge of reading an indoor map. Might & Magic VI combines outdoor terrain, ramps and bridges with sprite inhabitants. Take the spatial freedom seriously and keep the floor plan readable.

### Vertical architecture

See the [terrain and buildings audit](terrain-and-buildings-audit.md) for editing issues and proposed workflows for level pads, adjoining houses, stairs and bridges.

**Decision.** A map can contain several walkable surfaces at the same horizontal coordinate. Players walk continuously up a flight of stairs, along a gallery and back under it. An upper room can overlook a common room. A player on a bridge and another beneath it can be in the same map simultaneously. A slope alone or a door that loads a second map cannot express all three situations.

Build on a horizontal grid. A storey supplies a base elevation. Each cell describes the walking surface, local height, headroom, optional slope or steps, materials and contents. Derive faces, edges, stair treads, ceilings and movement from this description. Keep authored objects and open doors independent across storeys. Player and NPC positions need a horizontal position, elevation and supporting surface. Check movement, headroom, interaction reach, projectiles, sight, sound and pathfinding in three dimensions as those systems come online. The same geometry rules must be available to local Play and a headless server.

**Authoring.** Plan shows one editable floor with a faint reference to adjacent space. Preserve alignment when switching floors. In 3D, render adjoining floors together. Creators should be able to raise or lower a surface, set ceiling height, paint a stair or ramp, cut an opening, lay a bridge and add a railing. A flight should find a usable landing. Invalid construction needs clear feedback. Arbitrary mesh editing, vertices and sectors stay outside the normal workflow.

**Implemented in the first pass.** The [surface model](../src/architecture.rs) stores quarter-tile elevation and headroom. Storeys are three tiles apart. A four-cell flight climbs one storey in any cardinal direction. Stairs have sixteen visible treads and the player follows a continuous slope. Movement checks the centre and four corners of the footprint, allows a quarter-tile step and requires 1.75 tiles of clearance. A slab above clips the room below. The [Floors inspector](../src/editor/ui/floors.rs) edits a single storey. Openings and decks shape the spaces between floors. A flight cuts the opening above and creates an upper landing. [Geometry](../src/editor/view/structure.rs) adds rails at exposed drops. Drops block walking for now. Existing maps keep their ground cells and default to level zero. Door state is scoped to map, level and position.

The starter Tavern demonstrates this in local Play. It has its own basement in the same map, separate from the Cellar map reached from Crypt. Geometry and walking primitives compile without a GPU. The editor still provides the occupied cells, door checks and map lookup. Server integration, multiplayer testing and falling remain future work.

**Edges.** Flat exposed edges above a lower open span get automatic plank rails. A matching walking surface keeps the end of a bridge open. In Build → Walls & fences the creator can paint one side of a rectangle with a railing, fence or low wall. A manual barrier blocks movement from either side on that storey. Open suppresses the rail while respecting the height difference. Auto returns control to the geometry. The same inspector can paint a surface as a wall or floor.

**Edge materials.** Choose posts and horizontal boards independently for fences, manual railings and automatic rails. Low walls take a single tile. The brush remembers a separate choice for each kind while editing. Each stroke stores the tile IDs on the painted side of the shared edge. Sample reads the same edge from either tile. Painting a custom automatic rail keeps the drop test intact. Only the boundary kind can change movement. Painting Open clears the materials. Reset changes the brush for the next stroke.

**Dungeon ceilings in 0.2.1.** An interior map sets the default ceiling tile, clear height in quarter tiles and optional beams. The Crypt uses stone #171 without beams. Other interiors start with timber #105. The [ceiling brush](../docs/how-to/floors.md#ceilings) paints a flat ceiling or an opening on existing rooms. Its plan overlay shows local settings in gold and openings in blue. Sample reads a ceiling and Inherit returns the region to its map defaults. Ceiling and beam tiles are independent. Parallel beams run north–south or east–west. Crossed beams run in both directions. Align runs on world coordinates with a spacing of one to eight tiles.

The walking surface supplies the base elevation. A solid storey above limits headroom even when the ceiling is open. Without a slab, an opening reveals the sky while the rest of the dungeon keeps its interior lighting. Changing the finish leaves the floor material, actor, items and events in place. Leave flights clear and preserve the stair geometry. Vaulted ceilings remain a separate task.

**Structures.** [House sections](../src/editor/construction.rs) store explicit rectangular footprints, foundation heights and roof settings. A house and its wings share an identifier. In Plan, dragging inside the first section moves the whole building. Wings can slide along adjoining walls. Drag an edge or corner to resize one section. Each door keeps its own link and behavior. Build opens a task list. A separate floor selector appears on maps with multiple storeys. Houses supports solid exteriors, walk-in rooms, wings and upper floors. [Bridges](../src/editor/bridge.rs) stores the two bank centres, width, height offset, materials, railings and cut ground tiles for each crossing. Drag the deck in Plan to translate the crossing, either endpoint to change length or a side to change width symmetrically. Moving or deleting the span restores its bank cuts. Ordinary Floor +1 cells handle rendering and movement. Stairs & ramps creates and edits whole flights. Level pad and Draw house share an exact height and optional blend. See [Houses, bridges and galleries](../docs/how-to/floors.md).

**Automatic buildings.** Timber Frame #252 is a wall brush. A linked outdoor door with a centered timber frontage and solid rows behind it derives a roof from the footprint. A frontage at least five tiles wide gets windows. A barrel along the front adds a mug sign. Build → Doors & arches can override the entrance type, facing, roof shape and rise, windows and sign per door. The starter tavern joins two explicit footprints under one L-shaped roof. Its main door leads to the hall and its side door opens into the adjoining cask room on the same Tavern map.

**Building materials.** The [Materials panel](../docs/how-to/floors.md#building-materials) assigns tiles to a single doorway. The roof, gable, infill, trim, window, panes, sill, sign, backing, portal stone and arch blocks each have a tile reference. The bright pane inserts can be hidden. Walls and floors retain their individual cell materials. Swapping a door keeps the link, landing, behavior, fixture and appearance settings. The shape and visibility controls still determine which parts appear.

A sign can borrow a potion tile without creating an item or triggering its behavior. Material assignments reuse the first frame of the chosen brush. Copy and paste edit that artwork project-wide. The renderer resolves references against the active art set, including project replacements.

**Acceptance test.** Build a two-storey tavern with a fireplace, an open common room, a stair, a balcony and access to a cellar. Walk beneath the balcony, climb up, look back down and return by the same flight. Test both routes with someone standing at the same plan coordinate on the other floor. Save, reload and check that the room, door states in Play, lighting, arrival floors and collisions agree. A bridge above a path is the smaller regression case.

**Maps and floors.** Use a separate map for a large region, an independent dungeon or an instanced adventure. A tavern can sit within a village, or a gate can link to a dedicated interior with its own style. A floor change within a map keeps the shared simulation and world clock running. Crossing a map boundary can invoke the destination’s entry effect.

**Scope.** The intended core includes hills and valleys, raised and sunken rooms, adjustable ceilings, ramps, stairs, stacked buildings, overlooks, bridges, pits and falling. Add water, swimming, ladders, climbing and moving platforms later. Jumping can be a game option. Prove walking, headroom and stable landings first.

## Outdoor landscapes

**Design target.** Start on a grassy hill. A dirt road winds down to a timber bridge above a stream. At the fork, turn east for a warm tavern or climb north through the graves to a crypt cut into the hillside. Return at dusk and recognize the route by the tavern windows and torchlight through the mist. Sculpt the landscape in Plan and watch the result at eye level in Plan + 3D. Keep the angular silhouettes and painted pixels of the art pack.

### 1. Terrain geometry and sculpting

**First pass implemented.** [Ground elevations](../src/terrain.rs) live on the outdoor map. Adjacent tiles share each corner. A hill can rise many storeys without changing the edited floor. The heights use sixteenths of a tile, with a current range of −64 to +64 tiles. Missing values mean zero. Each cell uses two triangles sharing the northeast to southwest diagonal. Rendering, placement, picking and walking sample the same surface. A cell blocks walking if either triangle rises more than 0.875 tiles per horizontal tile. The editor shades steep rock and offers contours at one-tile intervals.

The [Terrain inspector](../src/editor/ui/terrain_panel.rs) operates on Ground. Use Corner height to set a shared vertex exactly. For sculpting brushes, choose a radius, strength and falloff. Raise and Lower build up or dig out an area. Smooth averages nearby corners. Flatten uses the height under the first click as a target. Cliff makes a steep rock slope. Path lays dirt while smoothing the route. A stroke reads its original terrain and applies the strongest influence at each corner once. A single undo reverses the stroke. Walls, linked entrances, existing inclines and the ends of the starter bridge constrain the brush. Check headroom under structures before committing. Later, add direct 3D sculpting with a projected footprint and a path tool that can plan switchbacks.

**Paint tiles** changes the artwork on existing ground with a separate brush radius. An explicit tile takes precedence over automatic rock on steep slopes in both views. The Auto rock on cliffs option restores slope-based material selection to painted cells. The [printable plans](../docs/static/starter-plans.txt) include every shared corner height for building the valley by hand. Heights, slope rules and objects stay intact.

**Architecture.** Ground elevation and structural floor height are separate. The [starter valley](../src/editor/landscape.rs) demonstrates a deck on Floor +1 meeting raised banks on Ground, with a river reflecting the torches underneath. The terrace, cemetery, gate and tavern use the existing catalog. The tavern is a linked interior with its own gallery and basement. Each direction of travel has a separate walk-in option. The Crypt still requires Use. Map changes use the destination's transition. Switching walking surfaces keeps the player in the same simulation.

The current implementation preserves the ordering of overlapping storeys and rejects conflicting edits. House foundations and bridge decks can now sit at local elevations. Ordering independent surfaces by physical height and carving tunnels through hills remain future work. Keep precision high near the player and retain one source of truth for collision and rendering.

### 2. Ground materials

Give grass, dark grass, dirt, sand, gravel, rock, snow and mud their own editable materials referencing artwork. Blend boundaries with irregular pixel patterns. Let steep slopes expose rock, shores suggest sand or mud and peaks acquire snow. Make thresholds configurable and allow explicit overrides. Preserve the source art and run terrain through the map's palette, Color FX and rendering style.

### 3. Water

[Terrain → Water](../docs/how-to/terrain.md#water) fills connected terrain below an authored level and warns about open edges. The starter river reflects torchlight and the sky in animated ripples. Walkers can wade through shallow water at reduced speed and cross deep water on the bridge. Painted water tiles remain artwork.

Future work could include a river brush that carves a descending channel, flow direction, splashes, swimming and boats.

### 4. Vegetation

Place trees, blocking rocks, interactive bushes, harvestable plants and resources individually with stable identities. Paint decorative grass, flowers, mushrooms, ferns, reeds and pebbles with deterministic scatter. Give each brush artwork variants, density, spacing, size and color variation, material and slope filters and wind response. Try camera-facing sprites for ground cover, crossed planes for shrubs and a simple solid trunk with layered foliage for large trees. Test walking around and under a tree, dappled shade, gentle wind and falling leaves.

### 5. Atmosphere, scale and multiplayer

Build on the shared clock and existing sky. Add low-angle sun shadows from hills, walls and trees, distant haze, mist in valleys, moving clouds, moonlight, stars and eventually rain, snow and storms. Explore chunk streaming, simpler distant geometry and reduced distant foliage to extend outdoor sightlines on desktop and iPad. The first pass uses a bounded outdoor draw radius.

The authoritative simulation needs matching elevation samples, clearance, slope limits, water depth, bridges, caves, solid trunks and resource state. Hills must block sight and projectiles. Felling one tree must change the shared world for everyone. Clients own decorative scatter, wind, leaves, ripple detail, reflections and foam. Verify a player above and below a bridge simultaneously and two players approaching the same harvestable tree.

## Art direction and existing assets

The artist has already supplied a promising, coherent set. The three original PNGs are in this repository.

| Local source | Verified PNG size | First use |
| --- | --- | --- |
| `assets/3DTileset_big_part.png` | 512 × 704, alpha | Stone, brick, wood, doors, torches, props, pickups and environmental details |
| `assets/NPC_sprite_sheet.png` | 576 × 320, alpha | Humanoids, monsters and animation candidates |
| `assets/image.png` | 496 × 464, alpha | Interface frames, buttons and HUD elements |

Preserve the originals. The catalog uses a 16 × 16 source grid and supports multi-cell rectangles. Review the provisional frame boundaries, poses and foot anchors in context before assigning character animation states.

**3D architecture with 2D billboard characters.** The simplest character is a single transparent image anchored at the feet. Four or eight views give the same brush a distinct front, back and sides. The ground line stays fixed while the drawing changes.

Keep world height independent of image resolution. Humanoid dialogue uses a separate 32 × 32 portrait so the eyes, hair and collar remain legible.

The [static prop setting](../docs/how-to/artwork.md#static-props) gives starter furniture, signs, containers, gravestones, rocks and light fixtures textured geometry by default. Creators can rotate individual props in quarter turns or switch to billboards across the project. Torches and braziers use a fixed base and a separate animated flame. Vegetation and actors retain their sprites.

## Character art and equipment

**Decision.** Support complete sprites and modular characters. A creator can paste one finished creature and give it inventory, equipment and behavior. A bat, ghost or custom monster needs no extra layers. The hero is an actor chosen as the player character. The same humanoid body, poses and equipment rules serve the hero, a recruited companion and a placed NPC. Preserve this choice per character. A first-person hand or weapon view, an inventory portrait and the appearance seen by another player are separate representations of the same equipped items.

The older sprite crawlers are useful references for readable silhouettes and attack poses. A character sheet showing gear does not imply dynamic gear on actors in the scene. [Ultima Online’s equipment UI](https://uo.com/wiki/ultima-online-wiki/technical/classic-client-user-guide/the-classic-client-paperdoll/) and [Morrowind’s approach to attaching equipped parts, as implemented by OpenMW](https://github.com/OpenMW/openmw/blob/master/apps/openmw/mwrender/npcanimation.cpp), suggest a richer goal for multiplayer.

**Implemented.** Each placement has a compass heading. First person uses the line from the viewer to the actor. Top down and isometric use the camera direction. In the development room, send world facing and action state so two people can see opposite sides of the same guard. Keep artwork preview local and restore the authored heading after Play.

The original fronts and frame numbers stay intact. All 87 First Light character, monster and animal brushes have seven additional views drawn on demand. The [Artwork inspector](../docs/how-to/artwork.md#preview-character-poses) accepts single frames or whole sheets. Columns are source poses and rows are viewing angles. Humanoids share poses between idle, walk, attack, cast, hurt and fall. A grip records position, angle and depth for each hand, frame and angle. Grip edits are independent of the pixels. A complete sprite keeps any gear painted into the image.

### The first humanoid rig

**Actors → Rig** offers two rendering modes. **Sprite** uses the selected artwork, from a single frame to a directional sheet. **Humanoid** draws an unarmed 32 × 64 body plus equipment. The first rig uses the Traveller’s twelve pose indices and the grips on brush #783. The original sprite remains available as a fallback for Classic. The selector changes the art while the actor keeps its stats, inventory and events.

Weapons and shields follow the grip position, angle and depth on each pose. The shield can pass behind the body on a turn. Torso, arms, head and legs follow the same pose. A hood or helmet covers the hair. The first set contains hand weapons, a bow, thrown items, two shields, five body styles and two head coverings. The [equipment guide](../docs/how-to/libraries.md#equip-a-humanoid) shows the results.

| Slot | Source | Effect |
| --- | --- | --- |
| Main hand | Melee or ranged weapon | Attack power and reach |
| Off hand | Shield or buckler | Protection |
| Body | Tunic, robe, leather, mail or plate | Protection |
| Head | Hood or helmet | Protection |

Each slot references an item definition. Choosing starting equipment also supplies a copy if needed. An empty slot leaves the item in the bag. Each slot replaces only its own item. Armor, shield and head protection add together for physical attacks. Magical wards remain a separate effect. The hero’s Bag changes the live equipment. NPCs use their authored loadout and recruits take that loadout into the party. A placement variant can wear different gear from its source actor.

**Shared mechanics.** RPGCore owns item IDs, inventory, slot compatibility, equipment selection and physical protection. First Light draws the body and attachments. The development room sends equipped IDs and world-facing state so each viewer can render the right angle. Other players’ bags stay private. Persistent choices belong to the authoritative player or placement record. Keep Ultimate RPG Creator free to use complete sprites with the same underlying equipment rules.

### Character Creator

**Actors → Rig → Humanoid → Character Creator** edits the hero, a companion or an NPC. The [native editor](../docs/static/img/character-creator.png) puts a two-column portrait library beside the animated character. Show all eight directions together and keep the current angle when changing appearance, equipment or clip. Use the game renderer’s actual poses and grip points. The portrait next to the actor name updates while editing.

The actor owns a copy of the appearance. The project holds named presets alongside eight built-in looks. Preset selection and randomization affect appearance only. A village guard can share the innkeeper’s face while keeping the guard’s name, events and inventory. Deleting the preset leaves both actors intact. The author can undo within the creator. Apply commits the actor, inventory additions and preset list together.

Two pixel drawings share one appearance. A 32 × 32 bust emphasizes facial features. The 32 × 64 sprite carries the silhouette and hand positions through the twelve poses. Both use the First Light palette. Body, face, skin, hair, facial hair, hair color, garment cut and two dyes are cosmetic. Equipped head and body items cover the corresponding layers. Removing an item reveals the saved look. The [guide](../docs/how-to/libraries.md#character-creator) shows the eight looks and how to make another.

In the development room, clients receive the visible appearance and equipped item IDs. Rendering the portrait, camera-relative sprite and lighting is local. Custom preset names and other players’ inventories stay out of nearby actor updates. The editor defines the starting look. A player-facing creation screen and persistent per-player appearance remain future work.

### Portraits in conversation and trade

The event identifies the speaker. A quick line leaves the player free to move. Longer dialogue carries the speaker through each page, even if the actor has left the scene. Questions, healing offers, single purchases and shop lists use the same portrait. The starter Innkeeper demonstrates the complete path from [character preset](../docs/how-to/libraries.md#character-creator) to [shop](../docs/how-to/libraries.md#try-the-innkeepers-graph).

A humanoid portrait uses the actor’s appearance and current gear. Sprite actors and Classic games use the original sprite. A sign, door or other event without a speaker needs no portrait. In the development room the customer receives the merchant’s visible identity with the pending choice. The shop keeps the existing server-side purchase checks.

### Further character work

- **Weapon poses.** Separate one-handed swings, thrusts, two-handed grips, bows, staffs and held objects. Add compatibility rules for occupied hands. Carry a lantern or torch as a visible light source. Allow custom equipment art with its own grip and directional silhouettes.
- **More clothing layers.** Add independent legs, boots, gloves and cloaks to the appearance preview. Add body templates for other builds, skeletons and other species. Define which layers each garment covers. Keep palette swaps, faction colors, enchanted materials and emission editable. A guard, merchant and mage should be possible from one base set.
- **First person.** Keep the inventory icon, the item seen by other characters and optional first-person hands and weapons as separate drawings for the same item. The current rig covers the external view. Leave an unobstructed first-person view available.
- **Behaviors.** Let a guard draw a weapon when threatened, an innkeeper remove a helmet indoors, or a villager equip a gift. Let a defeated knight drop worn items when the author enables that rule. Store these changes per placement.
- **Character creation and populations.** Let creators expose selected appearance controls to players. Allow village templates to choose from a limited set of hair, skin and clothing options. Resolve the choices once at spawn and persist them across saves, reconnects and different viewers.

## Development order

1. Vertical architecture and a walkable tavern.
2. Outdoor terrain, water, vegetation and sky.
3. Directional characters and artwork conventions.
4. Modular weapons, shields and clothing.
5. Shared items, inventory, actors, behaviors and combat.
6. Dedicated servers, persistence and multiplayer integration.

Apply multiplayer constraints at each stage. The order describes implementation priorities. It does not imply that future character, gameplay or server systems already exist.

## A built-in art pack

A creator should be able to build a complete adventure without making an art decision. Follow URPG’s idea of stable, meaningful roles. The world records a wooden door, a brass key or a skeleton. A replaceable art catalog supplies the corresponding textures, frames, anchors and visual variations. Keep gameplay and placement independent of atlas coordinates. A useful test is to swap the art pack and play the same map without editing it. Changing a door’s appearance must preserve its key requirement and opening behavior.

Give the test room’s brushes placement defaults first. Other catalog entries can remain artwork until a scene needs their behavior. A possible first collection, tentatively **Eldiron Classic**, could eventually cover a village, tavern, castle, crypt and dungeon. We sketched a possible scale of 30 surfaces, 15 architectural pieces, 40 props, 10 monsters, 8 NPCs, 50 inventory items and 10 effects. These numbers are illustrative. Let actual scenes reveal what is missing. Other themes can wait.

## Why make this when AI can generate games?

Building the world is part of the pleasure. Moving a torch a little to the left, seeing the shadows change and discovering a better hiding place for a key are creative decisions worth making by hand. The maker supplies a consistent world in which those decisions work together. A creator can spend the evening designing an adventure without taking on a generated codebase.

AI can help fill proven gaps in the art pack. Use the originals as visual references, match palette and scale, and review every frame for consistency. Later, optional assistance could furnish a crypt or draft books for a monastery. Any result should be ordinary editable content. The core experience should work without an AI account or service.

## Shared encounters

The first working encounter is in the Crypt. The [first walk](../docs/how-to/first-walk.md) covers the two reward chests, brass key, eastern door, Warden and Heal. Selecting the Warden on the map opens Events in the right inspector. On Interact drains HP and gives a hint. On Look describes the bones. Each row has its own Graph button and expands to show the editable steps and branches. Each placed instance has a permanent identity independent of its art. The project owns definitions. Local Play owns current HP, MP, inventory and opened fixtures. Stopping Play discards that session.

Both makers exercise RPGCore’s headless gameplay library. First Light has desktop checkpoints and a [two-seat development room](../DEVELOPMENT.md#play-and-the-development-room). The editor runs solo Play. URPG also runs a private multiplayer host. The left sidebar switches between Tiles, Actors, Items and Spells. Use the right inspector to edit the selection while the map stays visible. Choosing an actor or item makes it available for repeated placement on empty floor tiles. The [project library](../docs/how-to/libraries.md) owns named actors, items, spells and reusable placement graphs. Native brush references supply the visible artwork. Choose a default actor, equip weapons and armor and check the journal in Play. The innkeeper sells a lantern or offers healing. The [graph editor](../docs/how-to/behavior.md) opens one canvas per event and supports conditional branches, player milestones, inventory and spell actions, a quest journal, simple NPC routines and world cues. A behavior shares its events across placements. Copying it for one placement copies all its events. Each event owns its node IDs, connections and layout. Copy and Paste transfer one event. Placement variants create independent actor or item definitions. The [gameplay checklist](gameplay.md) covers the first-person aiming controls, travelling companions, crafting and spatial Color FX. The starter Scout demonstrates recruitment through On Talk. A party belongs to a player and carries individual orders, health and spellbooks across the shared world.

**Spells and item use.** First Light and Ultimate RPG Creator share RPGCore’s magic effects, targeting, parameter bounds and activation runner. First Light keeps its own spell identities, artwork and map rules. The 52 starter spells open as editable On Cast graphs. For example, Fireball starts with seven damage and a radius of two. The shared presets are optional starting points. A new spell starts empty. The same targeting and payment rules apply to the spellbook, party casters and an encounter’s Cast spell node.

An item’s On Use graph belongs to the inventory definition. A nearby fixture’s On Use Item can handle the interaction first. A path can call the built-in item action once or replace it. Failed actions and Cancel discard tentative costs, fixture changes and queued effects. In a shared world the host resolves the target from its own map and commits player and fixture changes together. Clients request a cast or use, never its outcome.

**Local Play.** Crossing a tile advances NPC movement. A hostile actor can retaliate, a guard can approach nearby players and a wanderer can move to a neighboring tile. The current walk command needs a clear route on the same storey. Network scheduling, pathfinding around obstacles, additional clothing layers and a live First Light host remain future work.

## Editable styles and shared RPG systems

**Product direction.** Both First Light and Ultimate RPG Creator should support creator-authored MMORPGs over time. URPG is an independent commercial maker with a top-down audience and an existing private multiplayer prototype. Preserve offline solo Play and independent releases for both products.

### Project styles

**Implemented.** A project has one default style and a library of named copies. First Light, Classic, Gothic, Storybook and Woodcut are the five factory presets. A style combines a rendering technique, its atmosphere and inks, an artwork palette, brush overrides, an RPGCore grade and an optional output palette with ordered dithering. A technique determines how the scene is drawn. A style is the creator’s saved combination of those choices.

Open **Style** beside Brushes. Select the style inside the inspector. The five sections share one live draft. Editing a factory preset automatically makes a copy. Creators can also duplicate a style, click its name to rename it, and try different techniques without losing earlier settings. Hold **Compare** to see the look from before opening the inspector. **Apply** saves the style library and active selection to the project as one undoable change. **Cancel** discards the draft.

Artwork mapping and Color FX affect the Plan, thumbnails, 3D view and Play. Lighting and technique controls act on 3D surfaces. Preserve source pixels for the clipboard, flame emission and material identification. Keep the editor interface outside the color pipeline. Each technique has its own [controls and color ramps](../src/editor/styles.rs).

**Output** maps the completed 3D scene to a palette after lighting, atmosphere and outlines. At 100% strength, every scene pixel uses a palette swatch. Ordered dithering distributes two nearby inks over a screen-aligned pattern. The pattern size, pixel scale and amount can change independently of palette strength. Default output is off. The Plan, overlays, interface and clipboard remain independent of this stage.

**Lospec** search is available for artwork and output. Save the imported palette name, author and swatches in the project so each style can use either palette offline. Only explicit searches require network access.

### Maps, travel and world time

**Implemented.** The [Map inspector](../src/editor/ui/map_panel.rs) edits the map name, environment, style reference, entry transition and arrival. It also exposes the project default style and clock speed. The toolbar Time slider beside Play sets the starting time in five-minute steps, with colored bands for night, dawn, daylight and dusk. An inherited style follows the project default. An explicit reference follows a stable style ID through renames. A shared copy can affect several maps. Duplicate it to make an independent variation. Old maps open as interiors with inherited styles and instant entry.

| Destination | Visual identity | Entry |
| --- | --- | --- |
| Overland | Inherited First Light, hill path, timber bridge, tavern and cemetery gate | Blend over 1.4 s |
| Crypt | First Light, warm torchlight, cold burial chamber and damp stone | Fade through near-black over 1.2 s |
| Cellar | Classic, timber, casks, amber torchlight and ordered pixel shading | Fade through umber over 0.8 s |
| Vault | Gothic, blue-white fire, pillars and a misty altar | Blend over 1.6 s |
| Tavern | Hearthlight, a warm editable copy of First Light with a log fire, timber gallery and cellar ramp | Fade through umber over 0.8 s |

**Map → Manage** reorders maps and protects the last map and referenced maps from deletion. Loading opens the first map. Reordering leaves door targets intact. **Mark door landing** copies a walkable camera location and facing for use on one linked door. The landing editor also offers direct X and Z input, floor selection, facing and reset to the map default.

The inspectors accept exact light radius and intensity, numeric rendering and atmosphere controls, and six-digit RGB for rendering inks and Color FX tints. Hearthlight can be recreated from First Light without importing a palette.

A linked door holds the destination map ID. Creators can set the default arrival floor, cell and facing from the camera. A return link can carry its own arrival to place the player beside the corresponding exit. A blocked arrival falls back to the nearest walkable cell. Travel fails if no such cell exists. Doors on different floors at the same coordinates keep independent state for the Play session.

The destination owns its entry effect. Instant cuts directly. Fade covers the source in a chosen color, switches at full cover and reveals the destination. Blend crossfades a single GPU snapshot of the outgoing scene into the live destination. The renderer applies each style’s output palette before the transition. Intermediate colors can fall outside both palettes. The interface stays live. Replay uses the previous map, or falls back to a linked source or the project look. Switching map cards stays immediate.

The starter clock begins at noon. Play advances one game minute per real second by default. Outdoor ambient light and sky follow dawn from 05:00 to 07:00 and dusk from 17:00 to 19:00. Interior lighting stays independent. The editor previews a fixed start time. Stop restores the editor map, camera, temporary style and preview doors. A saved project contains start settings and stable references. Active timelines and live clock progress belong to the session.

**Later.** Expand the property-driven effects with local areas, weather and style exchange. The [shared RPG systems concept](shared-rpg-systems.md) describes the division between RPGCore and the makers, including future behavior and multiplayer work.

### Masonry and openings

A passage can stand alone, cut through a wall or frame a working door. In [Build → Doors & arches](../docs/how-to/floors.md#openings), choose an arch or a straight lintel and a width of one to three tiles. The second tile extends east or south. The third balances it on the opposite side. The Crypt uses all three at (0, −4). An indoor door on Auto starts with a single arch.

One anchor owns the shape, materials and optional door, lock, event graph and link. The side cells remember the walls they replace. Check occupancy, floor height and clearance before widening. Narrowing restores those walls. Picking either side selects the anchor. Movement, interaction, travel and light use the full width, with a single open state for both leaves. A server can therefore resolve the door action once for every player who sees it.

Use a shared cross section for the jambs, head, underside and door leaves. Match the four stone courses in the default wall tile. Sample one block at a time, turn the joints around the curve and center the keystone. Keep the scale of the surrounding wall above the arch. Another tile assigned to **Arch** supplies a whole block. The door opens away from the selected front face. Check both faces and the underside at walking height. In overhead dungeon views, cut away the head to keep the passage visible.

## Engineering and project boundaries

- **Fresh repository.** `../Eldiron` stays separate and buildable. Its releases rely on the existing repository for updates and on `master` for downloadable examples. Leave the original checkout, history, website and release channels intact.
- **Reference project.** Read `../UltimateRPG/CONCEPT.md` for design intent and `../UltimateRPG/docs/how-to/index.mdx` for the first encounter. Borrow the immediacy, restrained controls and semantic art roles. Keep the products independent.
- **Shared application.** Rust owns the editor, project data, simulation and wgpu rendering. Keep standalone desktop support. Follow URPG’s Xcode model for macOS and iPad, with the same Rust library behind a thin Swift host for the Metal surface, pointer and touch input, lifecycle, file access and clipboard. Keep platform details out of the catalog and simulation. Avoid requiring sibling checkouts to build.
- **Local Play and MMORPGs.** Keep the simulation usable in-process for local Play and on a headless Rust server for shared worlds. Clients submit commands and render authoritative state. Share continuous movement and collision rules, independent of artwork resolution. Keep authored starting state, persistent shared fixtures and per-player progress separate. Identify the world revision and placements independently of atlas coordinates. Test two clients opening one door and claiming one pickup only once before expanding multiplayer features.
- **Scope.** Start with the editor and local testing. Preserve the path to multiplayer and Apple hosts throughout. Managed hosting, general-purpose rules editors, procedural art workspaces and AI integration can wait.
- **Community.** Existing users and patrons matter. Preserve access to the original work and honor existing benefits, including the advertised URPG license offer for patrons who contributed more than $20. Communicate any future change to support, rewards or announced plans before making it. Maintenance cadence, branding, licensing, asset redistribution and public release plans remain separate decisions. No promise of a 1.0 date, migration path or replacement product has been made.

## Open decisions

Use the first scene to decide whether the current sprite resolution works, how large a grid cell feels, and which rendering approach gives the desired atmosphere with the least complexity. Use the first editing experiment to decide how building and exploring should connect. Revisit the permanent format, deeper RPG mechanics and scripting once there is a concrete adventure that needs them.

**Keep asking whether the next change makes it more fun to build another room.**

## Gameplay implementation

See the [gameplay plan and acceptance criteria](gameplay.md) for shared rules, behavior authoring, simulation, multiplayer ownership and single-package distribution.
