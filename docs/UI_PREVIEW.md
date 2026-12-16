# Offline UI preview runner

The native client can render deterministic screenshots of login, character
selection, and gameplay windows without opening a window or connecting to a game
server. Login and character-flow screens use production scene builders. Gameplay
window previews use the original NX window layers and authored origins. The item
inventory frame uses a reusable reference-derived chrome asset; item icons,
quantities, and NX art remain runtime-rendered.

```sh
cargo run -p openstory-client -- \
  --data-dir ../OpenStory/wz \
  --ui-preview all \
  --out target/ui-previews \
  --ui-hitboxes
```

Available previews are `login`, `login-active`, `world-select`, `character-select-empty`,
`character-select-populated`, `character-create-explorer`, `native-keybindings`,
`page-map-name-tags`,
`native-items`, `native-equipment`, `native-skills`, `native-pet-equipment`,
`native-npc-store`, `native-storage`, `native-cash-shop`, `native-monster-book`,
`native-monster-book-detail`, `native-status`,
`native-quest-log`, `native-revive`,
`native-chat`, `native-party`, `native-buddy`, `native-guild`,
`native-alliance`, `native-world-map`, `native-world-map-search`,
`native-world-map-marker`, `native-world-map-result`,
`native-options`, `native-audio-settings`, and `all`. Character creation enters
the Explorer customization scene directly. No server credentials or network
connection are used.

World Map previews use the Victoria region; the search case finds Orbis across regions, the
marker case displays a map detail tooltip, and the result case shows the selected Orbis map.
The map name tag preview shows NPC labels, a cash ring based character label, and a
pet label using the pet's NX name tag style over the live gameplay map backdrop.

Each case writes 1024x768 and 1440x900 PNGs. The widescreen output uses the
client's 1024x768 aspect-ratio-preserving viewport and letterboxing.
Output filenames begin with a `page`, `panel`, or `hud` category, such as
`page-login-1024x768.png` or `panel-items-1024x768.png`. Layout and hitbox
sidecars use the same prefix.
`--ui-hitboxes` also writes a 1024x768 image with colored outlines around
interactive regions for login-flow scenes and NX window bounds for gameplay
previews. Gameplay-window cases use the original NX window art. The Monster
Book detail preview composes the selected Snail card, monster stats, and NX-backed
drop icons over the original NX window. A `*-layout.txt` sidecar reports NX
layer pixels and hitbox bounds that extend beyond the logical canvas; gameplay
reports exclude the map's intentionally off-screen scenery from the window
bounds audit. The 1440x900 output provides a separate aspect-preserving viewport
check.

The preview renderer composites decoded BGRA sprites in software so it can run
without a display server. Texture sampling can differ slightly from WGPU's
linear sampler. These are static composition references, not interactive UI
simulations.

## Windows runtime checks

Use the [Windows x64 build](../README.md#windows-x64-msvc) and point it to the
same version of the NX archives used on macOS. From the repository root in PowerShell,
render a Windows reference using the shared offline runner.

```powershell
$exe = '.\target\x86_64-pc-windows-msvc\release\OpenStoryRS.exe'
$env:OPENSTORY_DATA_DIR = 'C:\Games\OpenStory\wz'
$env:OPENSTORY_LOG_CONSOLE = '1'
& $exe --ui-preview page-character-select-populated --out target/ui-previews --ui-hitboxes
```

Compare the 1024x768 and 1440x900 previews with the macOS outputs for character
placement, controls, and letterboxing. Then launch the client with `--connect`
and a v83 server address. Check keyboard and clipboard input, character entry
with the server's PIC flow, BGM and sound effects, resizing in both canvas
modes, and settings and window placement after restarting. The offline images
exercise the software preview renderer. The live run exercises the Windows
graphics and audio backends.
