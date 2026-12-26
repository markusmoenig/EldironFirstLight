# Eldiron: First Light changelog

## Unreleased

## 0.4.0 · 2026-12-26

[News for 0.4](docs/news/2026-12-26-first-light-0-4.md)

- [Compare the dry canyon and river, then switch between Billboards and 3D Objects](https://eldiron.com/#comparisons) below **One scene, three views** on the homepage.

- Starter furniture, containers, gravestones, rocks and light fixtures now have depth by default. [Turn a selected prop](docs/how-to/artwork.md#rotate-prop) in 90° steps or choose Billboards in Style → Artwork.
- [Large props block movement by default](docs/how-to/artwork.md#change-tile-blocking), including tables, bookshelves, casks and gravestones. Small rocks and torches remain passable in both 3D Objects and Billboards.

- [Terrain → Water](docs/how-to/terrain.md#water) fills connected ground at a level you choose. Preview the shoreline, wade through shallows and watch the bridge torches reflect in the starter canyon at dusk.

- The starter path uses borderless clay through the bends and forks after the bridge. Follow the left path through the graves to the Crypt or turn right for the tavern. A small tree stands on the canyon slope, clear of the torchlit gate.

- Outdoor paths now meet moss, sand, gravel and rock along irregular pixel edges. The bank extends onto the first planks of a level bridge in [all three views](docs/how-to/terrain.md#joins).

- [Drag a house or wing in Plan](docs/how-to/floors.md#edit-house) to move it, or pull an edge or corner to resize it. The [homepage preview](https://eldiron.com/#construction) shows the new Terrain and Build tools.

- **Houses** and **Bridges** now have separate tools in Build. [Drag a bridge in Plan](docs/how-to/floors.md#edit-bridge) to move it, pull an endpoint to change its length or drag a side to adjust its width. Preview the crossing in 3D before releasing.

- [Build](docs/how-to/floors.md) opens a short list of building tasks beside Terrain. A separate floor selector appears only on maps with multiple floors.

- Join a wing to a hall under [one L-shaped roof](docs/how-to/authoring.md#build-the-tavern-exterior). Try it in the starter tavern and walk through the cask room to the hall.

- [Draw houses and wings](docs/how-to/floors.md#houses) with individually adjustable roofs, movable doors and walk-in upper rooms on raised sites. Preview the footprint in Plan + 3D.
- [Level a pad](docs/how-to/terrain.md#pad), blend its edges, [span two banks](docs/how-to/floors.md#span) with a bridge or move a whole stair flight in one edit.
- Construction protects scripted tiles, linked doors and framed passages. Smoothing preserves flat map edges, outdoor ceilings follow raised ground and NPCs check the shared edge of a step.

- The website’s Ultimate RPG Creator link now uses its blue Moongate icon.

- [Edit the On Cast graph](docs/how-to/libraries.md#edit-a-spell-graph) for all 52 spells, start with an empty graph or use a shared RPGCore preset. Select a target and combine actions with editable parameters.
- [Script items in the bag](docs/how-to/libraries.md#script-an-item) with On Use. Keep or replace the built-in action. Cancel rolls back the path, and a successful use or cast pays once.

## 0.3.3 · 2026-12-21

- The [animated rigging demo](https://eldiron.com/#characters) shows six equipment sets on eight characters. The homepage follows the Innkeeper from character creation into dialogue and trade. Screenshot captions link to the corresponding guides.
- [Dialogue and shops](docs/how-to/behavior.md#dialogue-portraits) now show the speaker’s portrait and name. The starter Innkeeper uses his Character Creator preset. Single-item offers show the item, price and available gold before purchase.
- [Character Creator](docs/how-to/libraries.md#character-creator) adds eight starting looks, matching portraits and animated sprites for heroes and NPCs. Edit faces, hair, clothing and dyes, try equipment and save your own project presets.
- All 87 First Light characters, monsters and animals have eight views. Choose one, four or eight per brush and turn individual actors on the map. Walking, combat and spellcasting use the available poses in Play.
- [Edit a single pose or a whole character sheet](docs/how-to/artwork.md#preview-character-poses). Set the main and off hand positions, angles and drawing order per pose.
- [Equip heroes, companions and NPCs](docs/how-to/libraries.md#equip-a-humanoid) with visible weapons, shields, clothing and armor. Preview the humanoid in **Actors → Rig**. A shield, body armor and head covering can now protect the same character.

## 0.3.2 · 2026-12-20

- Build [arches and straight lintels](docs/how-to/floors.md#openings) on a bare floor, in a wall or around an existing door. Choose a width of one to three tiles and set the facing and stone tiles in **Floors → Building**.
- Leave the passage open or fit it with a door. Wide doors have two leaves that share a lock, events and a map link. Narrowing the passage restores the side walls.
- The Crypt entrance at (0, −4) now spans three tiles. Its stone courses line up with the wall, with individual wedge stones around the curve and a keystone at the top. [See the entrance in the editor](docs/static/img/openings.png).

## 0.3.1 · 2026-12-20

- Fixed copying and pasting text and artwork on Linux under Wayland. X11 remains supported.
- Moved the website and update feeds to eldiron.com. Windows and portable Linux users on 0.3.0 or earlier need to [download a newer build once](docs/how-to/updates.md) to resume automatic updates.

## 0.3.0 · 2026-12-20

[News for 0.3](docs/news/2026-12-20-first-light-0-3.md)

- Choose first person, 2.5D top down or isometric for the game, with an override for each map. The viewport buttons preview all three without changing the saved settings.
- Overhead views automatically hide ceilings and cut away walls that obscure the player.
- Set blocking per tile across the project. An individual object can override the setting through its events.

## 0.2.1 · 2026-12-20

[News for 0.2.1](docs/news/2026-12-20-first-light-0-2-1.md)

- Start with the starter world or a blank map. [The Brass Seal](docs/how-to/brass-seal.md) walks through building a small adventure from scratch.
- Play in the editor or full screen, starting at the camera or the saved arrival point.
- Set default ceilings per map and paint individual rooms with different materials, beams, heights and skylights. The Crypt gained a stone ceiling.
- Added text selection and multiline dialogue editing. Fixed copied event prompts, dialogue dismissal and the Save panel for new projects on Mac.

## 0.2.0 · 2026-12-20

[News for 0.2](docs/news/2026-12-19-first-light-0-2.md)

- Added actor, item and spell libraries, a separate graph for each event and party play.
- Switch between Classic and higher-resolution First Light artwork. Replace individual frames in either set.
- Resize the plan in **Plan + 3D**. Choose building materials per entrance and separate tiles for fence posts and boards.
- Added [starter plans](docs/how-to/authoring.md) and the editor tools to rebuild the starter world.

## 0.1.2 · 2026-12-19

- Fixed the disabled **Check for Updates…** command on macOS. Press **⌘U** to check manually.

## 0.1.1 · 2026-12-19

- Added native Mac menus and signed, notarized builds for Apple silicon and Intel Macs.
- Fixed pasting a palette name or URL into the Lospec search field through the Edit menu.

## 0.1.0 · 2026-12-19

[News for the first desktop builds](docs/news/2026-12-19-first-desktop-builds.md)

- First Windows and Linux previews with the plan and first-person editor, desktop menus and signed updates. The Debian package uses APT.
