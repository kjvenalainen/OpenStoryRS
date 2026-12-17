# OpenStoryRS

This repository is the Rust port of the OpenStory v83 MapleStory game client for
macOS and Windows. The implementation roadmap is in [PORT_PLAN.md](PORT_PLAN.md).

The client reads the existing NX assets in place. `UI.nx` is the version 83 UI archive
and the client resolves UI asset paths from it. Keep the files in the existing
`OpenStory/wz` directory; point
the client at them with
`OPENSTORY_DATA_DIR=/path/to/wz` or `--data-dir /path/to/wz`.

## Build and run

Use a current stable Rust toolchain. Both desktop targets use the same client,
v83 server protocol, and existing NX archives.

### macOS

```sh
cargo run --locked -p openstory-client -- --data-dir ../OpenStory/wz
scripts/package-macos.sh
```

The packaging script writes `target/OpenStoryRS.app` and signs the bundle ad hoc
for development. The renderer uses Metal.

### Windows x64 (MSVC)

Install the Rust MSVC toolchain and the Visual Studio C++ build tools with a
Windows SDK. From the repository root in PowerShell, build and run the client
with your existing NX directory and v83 server address.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc build --locked --release -p openstory-client --bin OpenStoryRS --target x86_64-pc-windows-msvc
$env:OPENSTORY_LOG_CONSOLE = '1'
.\target\x86_64-pc-windows-msvc\release\OpenStoryRS.exe --data-dir 'C:\Games\OpenStory\wz' --connect 127.0.0.1:8484
```

The release executable is the portable build and uses Direct3D 12 or Vulkan. To
launch it from Explorer, set `OPENSTORY_DATA_DIR` as a Windows user environment
variable pointing to the existing `wz` folder. The executable and macOS bundle
both use the icon in `assets/icon.png`.

The [Windows CI workflow](.github/workflows/windows.yml) builds the release
executable, runs the workspace tests and `--help` smoke test, and uploads the
executable and license as `OpenStoryRS-windows-x64`. See the
[Windows runtime checks](docs/UI_PREVIEW.md#windows-runtime-checks) for testing
with local NX files and a v83 server.

## Client features

Core in-game panels use their v83 frames and controls from `UI.nx`, including
stats, inventory and equipment, skills, quests, chat, map windows, and options.
Live character and server data is rendered over the NX artwork. NPC shops use the
v83 NX shop frame, item lists, category tabs, quantity dialog, and transaction controls.
Their Recommended tab checks the character's job, gender, stats, and fame, and shows gear
from the closest lower multiple of five through the next multiple (levels 15–20 at level 17).
Item and meso balances change only when confirmed by server updates.

The native client opens v83 login and world/channel artwork in a resizable GPU-backed
window, uses a 1365x768 logical canvas by default, and offers a 1024x768 classic mode
in System Options. Widescreen mode widens the gameplay view while keeping sprites and
UI at their authored size; the bottom HUD stays centered and docked HUD elements move
toward the outer edges. A resolution change takes effect after restarting the client.
The client remembers the last windowed size and position, and avoids restoring a position
on a disconnected display.
Both modes scale with letterboxing. Frames render at a 2x or 3x integer scale with sharp bilinear sprite sampling, then
use linear-light Lanczos-2 filtering to fit the window while keeping bitmap text and
sprite edges crisp. The client softens baked dithering in login scenery, parchment,
and map backgrounds before scaling. The
account and password fields accept text; the password is masked. The selected world and channel
can be used to request a character list. Characters display name, level, job, and map.
In the field, the camera keeps the player above the status bar and uses the visible
field area for map limits. When no other window is open, Escape opens the game menu;
Back to Character Select returns to the character list, and Quit Game opens the quit
confirmation.
The login background's six light beams animate independently using their NX frame delays;
login buttons use their NX disabled, mouse-over, and pressed art. Keyboard focus uses NX
focus art when available and a gold outline otherwise. Tab cycles through the account field,
password field, and enabled actions; arrows move among actions, and Enter or Space activates
the focused action. Login and Guest are enabled while the session connects; clicking either
queues the request until the Maple handshake and login-start packet complete. Login also
requires an account of 1–12 characters and a password of 5–12 characters.
If the server reports that its Terms of Service have not been accepted, the client
asks the player to review them; clicking OK or pressing Enter sends acceptance, while
Escape cancels.
The selection screen follows the legacy three-slot layout and pages through all characters returned by the server.
Character stats and rankings align to the cells of the selected character's parchment scroll.
Character previews render server-supplied masked cash equipment, weapon stickers, and equipped
pets alongside the saved skin, face, and hair appearance.
Click a character's avatar or the Start sign to enter; Enter also selects the highlighted character. Character
selection supports PIC registration, verification, and the disabled-PIC path;
PIC entry is masked and accepts 6–16 letters or numbers from the keyboard. Each row
also has a Delete action with confirmation and optional PIC verification. Set
`OPENSTORY_MACS` and `OPENSTORY_HWID` to override the legacy selection hardware strings.
The defaults use network adapter addresses and a platform-derived serial in the
legacy v83 format. macOS derives the serial from the platform UUID. Windows uses
the system volume serial and prefers the first adapter for the HWID and the
second for the MAC string when available. These values are sent only as part of
character selection and PIC requests to the configured Maple server.
When a character slot is free, Create Character opens Explorer customization directly;
Explorer is the only class family supported by this client and server. The customization
page uses the Maple Island login scenery from `Map.nx` and the character boards and
controls from `UI.nx`. It reads gender-specific face, hair, color, skin, clothing, shoe,
and weapon pools from `Etc.nx`, previews the selected avatar on the platform, and checks
forbidden names locally. The page opens with appearance choices on the left and the NX
name board on the right. The Check button requests name
availability, then the hanging OK button sends the v83 creation request. Stats and dice
are omitted because character stats are generated automatically. The server's new
character entry is added to the current selection list.

Set `OPENSTORY_FONT_PATH` to select a TrueType font and optionally
`OPENSTORY_BOLD_FONT_PATH` for its bold face. The UI prefers system Arial and
falls back to bundled Roboto when Arial is unavailable. Proprietary fonts are
not bundled. The client connects to
`127.0.0.1:8484` by default so the packaged app can reach a local v83 server without
command-line arguments. Set `OPENSTORY_SERVER=HOST:PORT` to choose another default, or
use `--connect HOST:PORT` to override it. The client completes the Maple handshake and
sends the login-start packet before any queued login request. The login button submits the
fields. Set `OPENSTORY_ACCOUNT` and `OPENSTORY_PASSWORD` to prefill them, or set
`OPENSTORY_AUTO_LOGIN=1` to submit them
after the handshake. The Save Login ID checkbox remembers the account name only; the
password is never written to settings. `OPENSTORY_MACHINE_ID` optionally supplies the legacy machine
serial as hexadecimal and defaults to zero.
Set `OPENSTORY_DEBUG_NETWORK=1` to log connection stages and packet opcodes for diagnosis;
packet contents are not logged. Release builds also write console diagnostics to
`~/Library/Logs/OpenStoryRS/OpenStoryRS.log` on macOS or
`%LOCALAPPDATA%\OpenStoryRS\Logs\OpenStoryRS.log` on Windows. Logs rotate at 1 MiB,
keeping two previous files. Set `OPENSTORY_LOG_FILE=/path/to/file` to choose another
log destination (`OPENSTORY_DEBUG_LOG` remains an alias). Debug builds keep console
output by default and write a log file when either path variable is set. Set
`OPENSTORY_LOG_CONSOLE=1` for console output in release builds. Set `OPENSTORY_BGM_VOLUME`
or `OPENSTORY_SFX_VOLUME` to a percentage from 0 to 100.

The NX reader, fixed-step clock, logical viewport, foothold physics, bounded packet
primitives, v83 Maple encryption, partial-frame decoder, and login, world-list,
character-list, server-status, redirect, compact map-change, and movement-fragment
parsers are in place. The client builds v83 `MOVE_PLAYER` snapshots and sends them when
the local movement state changes.
`openstory-assets` reads through a platform-neutral random-access source: native builds
open NX archives lazily from files, and browser hosts can supply a memory-backed source
after fetching or range-caching archive data. Browser fetch, persistence, and range-cache
policy remain part of the future WASM adapter.
After channel selection, the client loads map backgrounds, objects, tiles, and environments
from the same NX archives, caches repeated art textures, and advances animated object and
background frames using their NX delays. Scene images share bounded GPU atlas pages to
reduce texture changes while preserving authored draw order. Background entries honor
their parallax, tiling,
and horizontal or vertical motion type; server obstacle packets toggle map environments.
Map friction is read from NX data, and the v83 `SET_TRACTION` update can change it.
Equipped snowshoes and spike-scroll shoes restore normal traction on slippery fields. The
server controls periodic field HP loss, including cold-map damage and equipment protection;
the client applies the resulting HP updates. Support depends on the connected server.
The v83 `SHOW_COMBO` packet updates the Aran combo counter overlay, including its
three-second display after a reset.
The first `SET_FIELD` transition
uses the selected character's map and portal from the character list. The map scene shows
the selected character's body, head, face, hair, and equipped items. Character selection
shows a compact equipped-avatar preview beside each character row. Use Left/Right
to walk. Jump defaults to Option on macOS and Alt on Windows. NPC interaction
defaults to Space and talks to the nearest nearby NPC. Movement
acceleration and jump force use equipped and buffed SPEED/JUMP with the legacy stat caps;
hold Up to activate map portals. The avatar uses NX-authored one-handed or two-handed
stand/walk frames and jump frames, including the legacy body arm and hand z layers.
Press F1–F7 to play and broadcast the matching facial expression; NX-authored face
frames animate locally and for other visible players for three seconds.
Press Backslash to open the key bindings panel. The client loads the v83 server key map,
uses bound skills, items, and gameplay actions, and lets you rebind 44 supported built-in
menu, gameplay, and face actions. It preserves unsupported saved actions so they remain
visible and can be cleared. The Family shortcut uses the v83 action 26. The panel names bound skills and items when selected. Stale skill and item bindings
stay visible so they can be cleared; skills and inventory items are assigned from their
respective panels and do not appear in the keyboard tray.
Click a bound key or an action in the two-row tray, then click or press the replacement
key. You can drag an action or inventory item onto a key. Drag a bound action into the tray
or press Backspace to clear the selected binding. Designated tray slots stay open when
their settings are bound. Inventory item icons appear on their assigned keys.
The mouse wheel and Up/Down scroll additional tray rows. Keys 1–8 select the first eight
visible unbound actions.
**OK**, Enter, Escape, and the close button save edits when they close the panel.
**Cancel** discards the draft. **Default** restores the
classic layout and quick-slot keys, and **Clear All** clears the binding draft. Click
**Change Quick Slots** or press F12 inside this panel to open the original quick-slot editor;
select a slot and press its new key, or click a visible key outside the editor. Reusing a key
swaps its previous slot. Click **Change Quick Slots** again or press Escape to return to the keyboard. Escape remains
reserved for closing dialogs. Equipment opens the worn-equipment window, Messenger opens
the Messenger panel. The displayed default layout also drives gameplay until the server
provides a key map; cleared or rebound keys never fall back to hard-coded shortcuts.
In the field, drag the quickslot panel by its outer frame to move it. The client remembers its position.
The default Z key picks up nearby items. The default U and V keys open Alliance and Guild BBS. Pet equipment and Events are also
assignable from the tray. The client extensions use menu action IDs 43–45 for Guild BBS,
Alliance, and pet equipment; existing v83 action IDs are unchanged. Saved quick-slot edits use
the legacy `QuickSlotKeys` setting and override the server's login-time layout. The Macro
button opens the Sword, Book, and Shield rows on the right of the Skills window. Drag learned
skills from the book into the three slots in each row, or right-click a slot to clear it.
Changes save to the server as you edit. Click a macro icon or use its binding to cast the
assigned skills from left to right. The Quick Slots action opens the
eight-slot bar above the HUD; it shows bound skill, item, cash, macro, and action icons with
the configured key labels. Bound stackable items show their total quantity across matching
inventory stacks. Click a filled slot to run its binding, or drag a Use, Setup, or
Cash inventory item onto a slot to update that key on the server. The minimap
loads its map bitmap and portals from `Map.nx`, shows the player,
NPCs, mobs, and other characters, and cycles through collapsed, normal, and expanded views.
Use **Search NPCs** next to the title in expanded view to filter current-map NPCs by name.
Click a result or use the arrow keys and Enter to put a World Map pin above the NPC's
blinking pink minimap dot. The pin stays when the minimap is collapsed or the map changes,
and reappears on its original map. Click **×** in the search field to clear the selection.
Town maps open expanded, and the max-size button is disabled at its limit. It can also open
the World Map. Messenger handles
server invitations, three v83 room slots, chat, invite/decline, and dragging the window.
The server-requested World Map opens the NX-backed regional panel containing the current map, when available, shows the current-map
marker, and lets you navigate regional links. The overview also links to a custom Zipangu
panel for Mushroom Shrine, Showa Town, and the fields connected to them by portals in the
installed v83 map data. The Zipangu artwork retains extra detail when the window is enlarged.
Dotted routes connect the pins for directly linked fields. Its pins support search, current-position highlighting, and
visited-town travel. The search field filters regional markers by full or partial map
name, description, or ID as you type. It also searches the localized
map catalog across regions, ranks exact and prefix name matches first, and shows a scrollable
list with long names wrapped. Selecting a result opens its regional map and highlights the matching marker;
this is map browsing, not character travel. A marked location stays selected across map
navigation and closing the World Map. Click the
selected marker again to clear it. Hovered markers show their map details and
optional NX route image. Automatic travel remains open work.
The client sends v83 movement snapshots when position, prior position, foothold, or
stance changes. Remote spawn, removal, movement, and look updates now drive visible
characters using NX body, face, hair, and equipped item art, aligned through attachment
points and ordered by equipment z layers, with name labels, stance-based facing, and
smoothed server positions. NPC spawn, controller, and removal packets draw art from
`Npc.nx`, including linked NPC definitions and animated stand, move, and say states
selected by server `NPC_ACTION` packets. Town Maple TV boards use their NX screen positions
to show messages and character portraits from legacy and Cosmic `SEND_TV` broadcasts. The
board returns to its idle screen on `REMOVE_TV` or when the broadcast expires. Mob spawn,
controller, movement, and kill packets update map entities using `Mob.nx` stance art.
Summon spawn, movement, stance, and removal packets load stand/fly frames from
`Skill.nx`, falling back to skill effect frames when needed; summons are ordered with map
actors by depth. Owned following summons move with the player and report their position to
the server. Attacking summons use their NX attack animation, range, target count, and hit
timing, and report their damage to the server; remote summon attacks animate and display
their reported damage. The interval between attacks and following movement are approximations. Remote `SKILL_EFFECT` and skill-type `SHOW_FOREIGN_EFFECT` packets
play NX-authored skill-use effects, update remote facing and attack stance, and use the
legacy teleport effect for supported teleport skills. `SHOW_FOREIGN_EFFECT` level-up and
monster-card events play their matching `Effect.nx/BasicEff.img` animations over the local
or remote character.
`FIELD_EFFECT` packets play the legacy map and screen animation paths from `Map.nx`, switch
background music, or resolve field sounds through the `Sound.nx` category fallbacks.
Server-driven Maple Guide appearances and messages now use the v83 `tutorial.img` text
when present in the active UI archive, with the legacy hint-ID fallback when that archive
contains only tutorial artwork.
`LOCK_UI` and `DISABLE_UI` packets pause mouse-driven UI actions until the server unlocks them.
Supported `SHOW_ITEM_GAIN_INCHAT` item-gain notifications now display the localized item
name and signed quantity in blue chat, skill/buff echoes show their NX effect without
duplicating a just-rendered local cast, and MonsterBook card notifications play the local
card effect.
The Monster Book window loads its cover and collected cards from the initial character state,
then applies server card updates, with category filters, card details,
name search, and a set-effect page that shows collected-card progress and set bonuses from
the legacy client data. Select a card to browse the collection alongside its Overview,
Loot, and Habitat tabs. Overview shows level, HP, MP, and EXP. Loot lists item names and
available icons. Habitat lists map names and regions from the local Monster Book data.
Use the arrow buttons or scroll over either list to browse more entries. Click the monster
sprite to cycle through stand, move, and die animations. The client follows NX frame
delays, opacity, and scale, and the die
animation returns to stand when it finishes.
`DROP_LOOT` and `REMOVE_LOOT` update map drops with item or meso icons from the existing
NX archives. Drops animate while falling, float after landing, and fade or move to a looter
when collected; meso icons animate from their NX frame data. Press Z near a drop to send
`PICKUP_ITEM`. Reactor spawn, hit, and removal packets load art from `Reactor.nx`, including
linked reactor definitions, place reactors on map footholds using their artwork anchors, and play their state-specific hit animations.
The Helios Tower elevator doors use their authored anchors and display the server's door state. Basic attacks
send server-authoritative `DAMAGE_REACTOR` requests when a hittable reactor intersects the
attack arc. Regular portals animate from `MapHelper.img`; hidden portals reveal their
animation when approached. Hold Up or W in a portal to request a server map change;
same-map portals move the player to their named destination after the legacy cooldown.
Visible portal entry covers the authored glow horizontally while retaining the legacy
vertical bounds, so standing on another platform does not activate it.
Click an NPC to request dialogue, including NPCs whose scripts are supplied by the server.
NPC clicks and the bound NPC Chat key also open available quest conversations.
Unscripted tutorial quests read their pages from `Quest.nx/Say.img` and send the v83
quest action only after confirmation; scripted quests keep their server-authored dialogue.
The NPC menu lists every available or active quest alongside Talk, so normal server
scripts and services remain reachable. Repeatable quests can be requested again after
completion; the server enforces any repeat cooldown. Local quizzes use the NX answer and feedback
branches; Rain's quizzes and Robin's multi-page quiz must be answered before turn-in.
Pio's recycling returns to its starting NPC when the end NPC is omitted. Lucas's
training turn-in checks all prerequisite quests. NPC scripts and services stay
server-authoritative.
The dialogue panel handles selection lists, yes/no and accept/decline prompts, text and
number input, and page navigation. Its frame and standard controls use the NX
`UIWindow.img/UtilDlgEx` artwork. Long dialogue pages scroll inside their panel with the
mouse wheel or Page Up/Down.
Press Space or click to reveal a line as it types; press Space again to advance
or accept the current choice. On text-entry prompts, Space reveals the prompt first and then
remains available for spaces in the answer; Enter submits it. Up/Down moves the selection
highlight through long lists, which also scroll with the mouse wheel. Space submits number
prompts. Outside dialogue, Space requests a conversation with the nearest NPC within
legacy interaction range. Either Option key on macOS or Alt key on Windows jumps by default.
NPC shops show server-provided buy and sell
lists, with a Recommended view that checks equipment against job, gender, stats, and fame,
and keeps required levels from the closest lower multiple of five through the next multiple
(15–20 at level 17). Inventory
category tabs, scrolling, and hover details work on
their respective lists. Hovering shop equipment also shows a comparison with the currently
worn item for that slot. Double-click an equipment row or select it and use the matching
button to buy or sell one piece. Double-clicking a stackable offer or selling a stack
opens a quantity prompt when multiple units are available. Recharge is available for
supported projectile stacks below their charge limit. Item and currency changes remain
server-authoritative, and transaction replies unlock the controls and show failures.
Right-click a bag item to mark it with a red X; marked items are automatically sold the next
time an NPC shop opens. The bottom HUD uses the stock v83 `StatusBar.img` background, gauge, and toolbar sprites, with
live HP, MP, and EXP fills plus character level, name, job, and resource values. HP updates
display a two-second bar, and positive HP deltas float the legacy blue healing digits from
`Effect.nx` above the character. The native toolbar opens Status, Use/Equip inventory,
Skills, key settings, quick slots, Cash Shop, Options, and a menu for quests, social panels,
the Monster Book, and World Map. Its Trade button opens the `/trade` composer. Stun and shadow-web hold mobs in their stand animation. Freeze stops mobs in place
and holds their hit-reaction pose until the server cancels the status. `DAMAGE_MONSTER` packets float the legacy digits
from `Effect.nx` above the mob with a 1.5-second rise and fade.
Poison status also displays its server-provided tick value once per second; actual HP
changes remain server-authoritative, and the last displayed value can differ from the
server's damage when poison leaves a mob at 1 HP. Controlled mobs use the
shared foothold physics and v83 `MOVE_MONSTER` updates, while remote movement remains
server-authoritative. Controlled mobs follow the upstream timed roaming, pause, and
jump choices, including in aggressive control mode; player proximity and successful hits
do not make them stop beside the player. The normal hit reaction remains. Static map obstacles such as
thorns use their NX collision bounds and damage values and report hits to the server.
Animated obstacle hazards are not yet supported. In a field, press Enter to open
the public chat composer, type a message, and press Enter to send. After sending, gameplay
keys control the character again while the chat panel may remain open; press Enter to type
another message. Escape closes the panel. Server chat broadcasts appear in a scrolling HUD
panel, with GM messages highlighted. Server popup
notices and Fake GM notices use the v83 login notice panel and can be dismissed with Enter,
Escape, or its OK button.
Visible speakers show four-second
speech balloons drawn
from the v83 `ChatBalloon.img` frame assets. While the composer is open, Tab cycles public,
buddy, guild, alliance, and party chat. `/w <character> <message>` sends a whisper,
`/find <character>` requests the player's channel, and `/pt <message>` sends directly to
party chat. `/party create`, `/party invite <character>`, `/party join <id>`, `/party accept`,
`/party deny`, `/party leave`, `/party expel <character>`, and `/party leader <character>`
manage party membership; `/party list` toggles the party panel. Press O to show party
members, channels, and server-reported HP.

Select System Menu in the game menu to open Options. The panel exposes graphics and
effects quality, music and sound volume with mute controls, mouse speed, HP/MP warning
thresholds, screen shake, and the v83 social permissions for whispers, messenger/party/guild/
alliance/family invitations, buddy/guild/alliance chat, trade and expedition requests, and
follow requests. Drag a slider or use Tab and the arrow keys. Space toggles the selected
checkbox. Click OK or press Enter to save. Cancel or Escape restores the saved values. Incoming
whispers, group chat, and the implemented party, guild, alliance, messenger, family, and trade
request flows honor their corresponding setting. On Windows, mouse speed uses the legacy
system pointer-speed mapping; other platforms follow the C++ no-op behavior. Settings
are stored in `~/Library/Application Support/OpenStoryRS/settings.ini` on macOS and
`%APPDATA%\OpenStoryRS\settings.ini` on Windows. The file also stores the Save
Login ID choice and account name. Saving options preserves these values and removes any
legacy saved-password entry. Missing social permission settings default to allow, matching
the v83 client. Expedition and follow settings are saved for compatibility, though those
request flows are not implemented yet. Mute choices are session-only, matching the C++ client.
Missing or invalid music and sound effect volumes default to 50 percent.
Incoming group chat, whisper delivery errors, and find replies appear in the colored HUD
history. Incoming whispers also open a dedicated conversation window. Press H to start a
new whisper, type a character name, press Tab to enter a message, and press Enter to send;
`/w <character>` opens or switches conversations, while `/w <character> <message>` sends
directly. Conversation histories and drafts are kept per character. Press B to show the
scrollable buddy list; `/buddy add <character>`,
`/buddy group <character> <group name>`, `/buddy filter <group name>` (or `all`),
`/buddy remove <character>`, `/buddy accept`, and `/buddy dismiss` manage buddies; the list
shows each buddy's server-assigned group. Re-adding
an existing buddy is blocked locally so it cannot silently reset their group to Default Group.
Click a buddy or a nearby player to open character information. Character details depend on
the server's reply; servers that only answer for players in the same map leave unavailable
details marked with question marks. The item list shows equipment visible in the player's
appearance, which can differ from their full equipment inventory.
Dismissing hides the pending invite locally, matching the legacy client behavior.
`/trade <visible character>` creates a v83 trade room and invites that player; use
`/trade accept` or `/trade decline` for incoming invitations. In the trade room, press I and
drag inventory stacks onto your offer grid, enter a quantity when prompted, set a meso offer,
chat, and confirm or cancel. Server updates control both sides of the trade and the final result.
The v83 under-level meso-trade restriction and Vicious Hammer/Vega Scroll result packets also
show their legacy notices; report-result packets open a dismissible OK notice.
Click a visible character to request their v83 character-info panel; Escape or its close button
dismisses the panel. Its Party, Trade, and Guild buttons send the corresponding invites. The
Raise Fame and Lower Fame buttons send v83 fame requests, enforce the level-15 requirement,
show server rejection reasons, and update the open panel when the server confirms a change.
Clicking a visible personal-shop owner opens their shop.
Press G to open the scrollable guild roster and accept or decline pending guild invites
with Y or N. When not in a guild, click **Create Guild**, enter a 3–12 letter name, and
submit it to start the server's nearby-cofounder confirmation flow. Guild members can open
the **Ranks** editor to change all five rank titles, or the **Emblem** editor to choose
valid backgrounds, colors, and marks from `UI.nx/GuildMark.img` with a live asset preview.
The Guild and Alliance windows also use the v83 `UIWindow.img/UserList/Guild` and
`GuildUnion` panel art from `UI.nx`.
`/guild create <name>` is the equivalent chat shortcut. When another player asks you to
cofound, press Y/N to agree or decline. `/guild invite <character>`,
`/guild leave`, `/guild expel <member>`,
`/guild rank <member> <1-5>`, `/guild ranks <r1>|<r2>|<r3>|<r4>|<r5>`,
`/guild emblem <bg> <bg color> <logo> <logo color>`, and `/guild notice <text>` send
server-authoritative guild management requests. Press V to browse the guild bulletin board, write posts and notices, reply to
threads, and delete selected posts. Press U for the alliance panel; `/alliance invite <guild>`,
`/alliance expel <guild>`, `/alliance leave`, `/alliance notice <text>`, and
`/alliance ranks <r1>|<r2>|<r3>|<r4>|<r5>` manage alliance settings. `/alliance accept` and
`/alliance deny` answer invitations, and Y/N also works for pending alliance invitations. The panel uses server-sent alliance roster
broadcasts and shows the local alliance ID while a roster is unavailable; rank-title and
alliance-member updates are consumed from the server. Assign **Family** in the key bindings
panel to open the server-backed family window and pedigree list. The panel shows reputation,
motto and junior capacity; click the motto to edit it, invite a junior by name, use the selected
family ability, or leave with confirmation. Click a family-tree row to view that member; Y/N
answers incoming family-join and summon prompts. Press Left Control to
send a one-hit regular attack; guild/family level-up and job-advancement broadcasts appear
in yellow chat notices, spouse/fiance messages appear in red, and v83 ship departure,
arrival, and transit status messages appear in yellow. The client
uses the equipped weapon data, plays its NX stance, and targets the nearest mob ahead.
Weapon attacks also render the NX afterimage on its authored attack frames.
Normal close attacks use the equipped weapon's NX `Afterimage` range for the selected
stance, matching the legacy client; ranged attacks use the standard projectile range.
Bow, crossbow, claw, and gun attacks select a compatible projectile stack, add any NX
attack bonus it provides, use the v83 ranged packet and range, and animate the projectile.
When a mob is inside the bow or crossbow's close attack range, a regular attack or aimed
archer skill becomes a one-hit melee attack. Bows alternate between two swings, and
crossbows alternate between a swing and a forward poke. Both use the equipped weapon's NX
knockback chance and send a close attack without spending ammo or casting the requested skill.
Character-centered skills such as Arrow Rain and Arrow Eruption, and the dedicated
Power Knock-Back skill, keep their own attacks at close range.
Remote ranged attacks also animate their server-reported projectile; the server owns ammo
consumption. Fighter, Page, Spearman, Hunter, and Crossbowman Final Attack
can follow a damaging non-area skill when the matching weapon is equipped, using the learned NX chance
and damage. Ranger and Sniper Mortal Blow can turn a point-blank regular attack into a
ranged shot, using its learned success chance and damage. Its instant-kill effect can follow a regular attack or single-target
skill against a non-boss monster within 140 pixels in front of the character.
The client checks Mortal Blow's learned kill chance before Final Attack and schedules at most
one follow-up. To account for whole-percent HP reports, Mortal Blow requires reported HP
below the learned threshold (49% or less for a 50% threshold). The server applies its
damage sent by the client and determines the outcome of attacks. Mortal Blow and Snipe
roll between 995,000 and 999,999 damage per hit.
Dawn Warrior and Wind Archer Final Attack also require their active buff. Incoming attack broadcasts animate remote characters with weapon-specific NX
stances and show normal, critical, or miss feedback above mobs. `DAMAGE_PLAYER` packets
show bounded damage/miss indicators and server-directed recoil above remote characters;
`LEFT_KNOCK_BACK` applies the v83 leftward movement impulse to the local player.
Body and skill attacks use the monster's NX physical or magic attack, Threaten and attack buffs,
then subtract 75% of the player's matching defense before sending v83 `TAKE_DAMAGE`.
The client applies Invincible, Power Guard, Combo Barrier, Achilles, High Defense and Meso Guard
before reporting damage. Cosmic must use the coordinated post-reduction packet contract described
in `docs/damage-formula-server-compatibility.md`; older servers otherwise reduce damage twice.
Local hits show damage/miss feedback with recoil. Reports are
limited to one per 500 ms of continuous overlap while HP remains server-authoritative.
Frozen, poisoned, and stunned mobs receive the legacy blue, green, and yellow tints.
Player-applied monster statuses play their authored NX effects, including repeating effects
while the server keeps the status active. Doom uses the blue snail's appearance, contact attack
power, and movement speed, and neutralizes elemental resistances. Doom damage requires the
matching Cosmic validation described in `docs/damage-formula-server-compatibility.md`.
Seal and Crash prevent monster skill casts, and neutralized or hypnotized monsters
cannot damage the player. See `docs/monster-status-audit.md` for status coverage and
server-owned effects. When
the server authorizes a controlled mob skill, the client sends the action selected from the
mob's ordered `info/skill` entries and plays its matching NX animation and timed cast effect.
Controlled mobs also select NX-authored attacks, with mirrored ranges, windup, projectiles,
warning and hit art, damage/miss numbers, and player recoil. Multi-area attacks share their
selected area mask across movement packets, warning placement, and hit detection. Magic hits use MDEF and report
their attack index so the server can apply diseases, MP burn, and deadly attacks. Mob buff
values affect attack, defense, accuracy, avoidance, and immunity; persistent buff and disease
visuals clear on cancellation. Server-reported mob healing shows healing numbers, and local
server-directed damage (including reflection) shows player feedback. `SPAWN_MIST` and
`REMOVE_MIST` create and clear area effects. Poison Mist uses its animated NX tiles;
smoke-screen and mob-skill areas use translucent placeholders.

Boss encounters use the server's dedicated HP packet, keeping exact current/max HP and both
NX gauge colors. The gauge persists until the boss dies, a replacement phase updates it,
or the map changes; a living boss below one percent still has a visible bar. Bosses without
a dedicated gauge portrait use a scaled idle sprite from their monster data. New spawns
play their NX `regen` animation when available, respecting `noregen`. Fake bodies cannot be
targeted or attack until the server makes them real. Linked phases wait for their parent to
finish dying, and a reused object ID reloads the replacement template instead of retaining
old art or statuses. Zakum's eight-arm/body activation and three body stages follow these
server events; the client does not manufacture arm deaths or phase spawns.
NX `deadlyAttack` hits bypass ordinary defense reduction and report current HP minus one;
the server owns MP burn, diseases, summons, banishment, and loot. `doFirst` openers,
additional lightning effect layers, forced knockback, optional screen shake, fixed-damage
and normal-attack-only targets, and invincible or hidden-HP actors share the same handling
across bosses. Seduce overrides movement and blocks attacks and item use, with Hero's Will
remaining available; Weakness blocks voluntary jumping. NX self-destruct action 3 plays the
bomb's attack, reports its timed explosion once, and removes the actor, including fake
Papulatus bombs.

The offline boss audit decodes every boss-flagged template in the existing v83 `Mob.nx`
and checks its animations, attack ranges, and skill references. Run it with
`OPENSTORY_DATA_DIR=/path/to/wz cargo test -p openstory-client audit_all_boss_assets -- --ignored --nocapture`.
It writes `target/ui-previews/boss-audit.csv` and an error report. The
`render_boss_encounter_previews` ignored test renders Zakum's spawn, arms, body stages and
deadly hit, plus Horntail, Papulatus, Pink Bean and Pianus at 1024x768 and 1440x900.
Asset and packet tests do not establish that every encounter has been played through on a
live server; custom server scripts and non-v83 boss mechanics remain outside that evidence.

NPC storage uses a compact five-column All view with native item icons,
store/take actions, and meso transfers. All stored item categories share its
selection and scrolling order. Clicking a stack opens a quantity prompt for partial
deposits and withdrawals; withdrawals retrieve the v83 stack and return the unselected
remainder to storage after the inventory update. Inventory and storage contents remain
server-authoritative. Press K to open a class-tabbed skill book built from `Skill.nx` and `String.nx`.
Hover a skill to see its description, current-level costs and effects, and next-level
effects when below its mastery cap. Tooltips follow the pointer and stay inside the logical canvas.
Passive recovery reports 10 HP per 10 seconds while inactive and 3 MP per 10 seconds,
with learned warrior HP recovery, mage MP recovery, and Crusader, White Knight, and Dawn
Warrior MP recovery bonuses. Warrior Endure also permits HP recovery on ropes and ladders. Recovery remains server-authoritative.
Learned levels update from server packets, skill points can be spent, active skills can be
used, and attack skills use their NX damage type, scaling, hit count, and target count in the
attack request path. Pirate knuckle attacks use the authored attack animations; Double Shot
requires a gun and bullets. Hold Grenade's assigned key and release it to throw; longer
holds reach farther, with the throw distance currently approximated over one second.
Gun firing effects use the equipped weapon's muzzle position for local and remote characters.
Blank Shot uses its authored flag animation and the skill's NX target area.
Knuckler Booster requires a knuckler, and Gun Booster requires a gun.
Backspin Blow, Corkscrew Blow, and Recoil Shot move the character during their
attacks; their travel distances are approximations and respect grounded walls and
edges. Wings limits falling speed using its NX level data. Oak Barrel shows the
disguise after the server grants or broadcasts its morph buff.
Using a keybound timed buff toggles automatic recasting, including
Magic Guard, Soul Arrow, and other class buffs. Pirate and Thunder Breaker Dash activate
by tapping the same horizontal direction twice, and their bonuses appear in movement stats.
Weapon charges are cast individually and
must be reapplied after Charged Blow consumes them. Using an automatic buff again disables
recasting while the current buff lasts until it expires or is canceled; holding the key does
not repeatedly toggle it. Cleric Heal sends its healing cast and a separate magic attack
against nearby undead, using the authored hit effect. The caster and reached party members
take priority within six shared target slots, and undead damage uses the combined target count. Skill use checks the legacy job, weapon, HP, MP, and ammunition costs
before sending a request; v83 `ADD_COOLDOWN` updates block casts until the server-provided
cooldown expires. Inventory consumption remains server-authoritative. Attack target
selection uses the skill level's NX hit rectangle and
horizontal range multiplier for both mobs and reactors. Skill hit animations follow the NX
character-level, skill-level, and weapon-hand variants and attach to each mob in the attack
broadcast. Local casts also play the selected NX use effect and skill action, including
level and weapon-hand variants. Observed Fire Demon and Ice Demon attacks update the target's
opposite-element weakness for local damage calculation using Cosmic's expiry rules; weaknesses
already present when entering a map cannot be reconstructed from the server's packets.
Armor Crash plays its NX monster effect on targets whose
status the server confirms. Explorer-specific body actions such as Rush, Assaulter,
Savage Blow, and Assassinate use their authored sequences. Assassinate requires an active
Dark Sight buff. Disorder sends a targeted status attack. Chakra can start below half HP;
its one-second recovery ends on movement or a damaging hit, and the client requests the
server's healing only after an uninterrupted recovery. Its level-dependent damage penalty
applies to map hazards; the server validates monster damage independently and does not apply
that penalty. Interrupted casts do not consume MP because no skill-use request is sent.
Meso Explosion uses the level's authored meso limit, up to 20. Thief skills with missing NX
weapon metadata enforce their claw or dagger requirements. Ninja Ambush uses the
server's area-status cast, and Ninja Storm uses a close-range attack without throwing a
basic star. Rush moves toward the last targeted monster along connected ground, stopping
at walls and edges. Active Crusader Combo and White Knight or Paladin charges contribute
their learned damage values to attacks; charges also apply their element. Arrow Rain and Arrow Eruption use their own hit effects without an extra basic
weapon projectile. Projectile skills load
their root or per-level `ball` frames from `Skill.nx` for local and remote attacks, and fly
toward each reported target; ordinary
ranged attacks continue to use the equipped ammo art. Snipe uses the ranged attack path and
sends its locally rolled damage to the server. Learned Eye of Amazon and Keen Eyes
extend matching bow, crossbow, and claw attack ranges from their NX level values. Close skills
that use the regular weapon action and lack a custom hit rectangle use the equipped weapon's
afterimage range. Hit effects and hit sounds follow each attack delay and projectile flight;
server mob-death animations and sounds apply immediately when `KILL_MOB` arrives. Attack skills
play their authored Use sound before the attack action. Skills that fall back to the regular
weapon action also play the weapon attack sound, matching the upstream client. Custom-action
skills do not add the regular weapon sound. Skills without an authored Use sound retain the
weapon sound when they use the regular weapon action. Teleport uses its learned NX range and
stops at foothold walls; airborne horizontal teleports aim over a reachable side platform and
continue the character's jump or fall. Mage attack ranges are centered around the character's
torso, and Thunder Bolt targets twice its NX horizontal range and 1.5 times its vertical range.
Flash Jump plays a movement effect and carries its momentum onto the ground, where traction
gradually slows the character. It can be used once in the air and resets upon landing.
Using a skill or mastery book now parses the v83 result and shows a success or failure
message; learned skill levels still come from the server's skill update.
Press J to open the available/active/completed quest log; its state
comes from the initial character packet and server quest updates, while names, eligibility,
and descriptions come from `Quest.nx`. In-progress and completed quests keep their
acquisition order per character; existing quests initially use the order supplied by the server.
Talk to the quest NPC to start an available quest. Ready active quests can be turned in through v83 quest actions. Objective rows show held item counts and
server-reported monster progress, and nearby NPCs show available, active, or ready markers.
The field Quest Helper shows up to five active quests with their current item and monster counts.
Click **Quest Helper** in the quest log footer to reopen it.
A quest with non-scripted selectable rewards offers an item chooser during its NPC
turn-in, and the selected reward is sent to the server. Quests marked with `startscript` or `endscript` use the corresponding
scripted v83 action and the existing server-driven NPC dialogue. Use the mouse wheel to scroll
longer dialogue or lists of choices. A quest must be explicitly confirmed before forfeiting it.
Server quest-clear packets play the completion sound and NX light-pillar effect. Learned
weapon mastery, Bow Expert, Marksman Boost, Angel's Blessing, and Berserk contribute their
NX values to local attacks. Explorer accuracy and avoidability passives, critical skills,
Sharp Eyes, Stun Mastery, and mage Element Amplification also use their level or buff values.
Weapon charges add their element and damage multiplier to physical attacks, and Charged
Blow uses the active element's NX animation. Monster statuses and charge consumption on
hits remain server-authoritative; elemental burn, freeze, and lightning effects require
server support. Charged Blow uses the learned Advanced Charge damage percentage, and
fire-charge burn uses a looping fire effect, while ordinary poison uses a green tint and
looping poison artwork, including for sources without their own mob effect.
Monsters affected by Marksman's Blind have their accuracy reduced by the
server-provided percentage and show its looping NX effect until the status ends. The client
requests charge cancellation after an empty Charged Blow when
Advanced Charge is not learned, or when the equipped weapon type changes.
Guardian and Shadow Shifter can block incoming hits. Guardian contact blocks report a versioned
stun marker and predict the mob stun locally; authoritative stun and reconciliation require
the coordinated server changes in `docs/damage-formula-server-compatibility.md`. Incoming
damage reductions are applied by the client before reporting damage; Magic Guard's HP/MP
split remains server-owned.
Energy Charge tracks the server's gauge for Marauder and Thunder Breaker, applies full-charge
stat and knockback-resistance bonuses, and reports body-contact attacks with a separate per-monster cooldown.
Transformation displays its local NX morph, and Shockwave requires an active transformation.
Burst Fire upgrades Double Shot for Outlaws with a gun. Homing Beacon marks and prioritizes
the server-reported target when it is within attack range. Gaviota seeks nearby monsters.
Flamethrower and Ice Splitter require their matching elemental capsule to precede other
eligible bullets in the USE inventory, matching the server's projectile selection. Body
Pressure also reports contact attacks. Energy skills are gated until the gauge is full. The Thief Taunt skills
send the targeted status attack expected by the server. Monster Magnet includes a
bounded target list in its skill request and pulls successful targets once the server
assigns monster control. Its search area and pull speed are approximate.
`GIVE_BUFF` and `CANCEL_BUFF` use bounded v83 mask
decoding, retain timed statuses, and apply Maple Warrior, Weapon Attack, Accuracy, and
Hyper Body HP/MP effects to local combat and HUD values, with its HP bonus capped at 30,000.
Booster combines with equipped
weapon speed for local attacks and remote attack animations. Player ailments now show in the
HUD; stun blocks movement and attacks, confusion reverses horizontal input, slow reduces
movement acceleration, and seal blocks skill use. Darkness does not reduce hit chance in the
upstream attack formula.
Poison HP changes remain server-driven.
Other active-buff effects and combat mitigation, special projectile variants and skill
damage formula cases, character-creation
polish, birthday verification for character deletion, and
most other game UI remain under development. Mobs controlled by your client follow the
server's aggro updates. Aggressive mobs close in and keep moving near you between attacks.
Ground mobs turn back at ledges, while flyers can pursue along both axes. Mob movement uses
server-reported attack and skill actions to play one-shot `attack1`–`attack9` and `skill1`–`skill9` animations when
those frames exist in the mob assets. When the server grants a controlled mob a skill, the
client sends its matching indexed action and renders its authored cast and status effects.
Additional character expressions remain open.
Music, UI, movement, portal, attack, mob, and skill-use sounds now play through the native
audio mixer with world-distance attenuation and a 64 MiB least-recently-used cache; a browser audio backend
remains future work.

Initial character entry now parses the legacy meso amount, inventory slot capacities,
equipped items, equipment bag, and stack items. `MODIFY_INVENTORY` add, count, remove,
and swap packets update that snapshot, including equip/unequip moves. `INVENTORY_GROW`
updates the server-authoritative capacity and the inventory grid immediately;
`SET_EXTRA_PENDANT_SLOT` records the pendant-slot entitlement and reports activation changes.
Press `I` in the
field to open a letterbox-scaled inventory with five category tabs, a scrollable four-column
slot grid, cached NX icons, stack counts, meso, and slot capacity. Dropping a stack opens a
quantity selector with a slider and numeric field. Click the coin icon to use the same
selector for mesos. The slider follows the current stack count or meso balance.
Double-click an inventory item to activate it, including chairs and scrolls; dragging items
continues to work as before.
Each meso drop is limited to 10–50,000 mesos.
Ordinary Use items send
the legacy `USE_ITEM` request and play their one-shot `Effect.nx/ItemEff.img` animation when
one exists; item consumption and effects on character stats remain server-authoritative.
Pet food sends the v83 `PET_FOOD` request so the server feeds the hungriest summoned pet.
Use `/petcmd <command ID>` to send an interaction to the first summoned pet, or
`/pet <message>` to send pet chat. Closeness and pet level are determined by the server.
In public chat, address a summoned pet by name followed by one of its commands,
such as `Kitty sit`; available phrases and level ranges come from the NX assets.
Key-bound Use, Setup, and Cash items share the inventory activation path, including
pet-food handling, chair sit/stand, and special cash actions. Activating a Cash pet sends
the v83 `SPAWN_PET` toggle request. Pet spawn/removal and movement packets update map pets
using their NX stance art and distinct name labels; a pet label is hidden when it repeats
its owner's character name, and server pet-name changes refresh the visible label.
Local pets walk along connected footholds and jump-teleport across gaps or between platforms
when following their owner, collecting drops, or returning. They stay with the owner on ladders
and ropes. Pets claim separate settled drops within the owner's loot range, favor nearby pickups
and walking routes, and keep a target until pickup or until it becomes ineligible. After a pickup
request they briefly wait for another nearby assignment before returning. The teleport flash
plays at the arrival point, and pets report their movement before requesting `PET_LOOT`.
The server remains authoritative over pickup eligibility. Server pet-chat packets display timed
speech bubbles above the correct pet, while pet command packets play the NX success/failure interaction art, legacy alert/jump fallback, and
matching pet sound category. `PET_EXCEPTION_LIST` packets consume the pet serial and excluded
item IDs and report the server's exclusion count in yellow chat.
Equip the **Item Ignore Pendant**, then click its slot in the Equipment Inventory's **Pet** tab to
open the client Exception List beside it. Registered item IDs are skipped by local pet pickup;
type an item name and choose a search result to add it while keeping the results open, or **Add All**
to add the displayed results and close the results list. Choose **Register** to add the closest match.
`*` matches any sequence of characters in an item name and registers all matching items, or drag an item from inventory into
the list. Select an entry and choose **Delete** to remove it. **Meso** separately toggles meso
pickup, and **Low Lvl** skips equipment whose NX required level is below the current character
level. Red toggle buttons mean the filter is on; green means those pickups are allowed. These
settings are saved in the per-user `pet-item-filter.ini` file and only limit client pet pickup
requests; server pickup rules remain authoritative.
Clicking an Equip item sends `MOVE_ITEM` to its legacy equipment slot, and clicking a worn
item sends the unequip request to the first free Equip slot. Dragging between slots in the
same bag sends a server-authoritative `MOVE_ITEM`;
inventory updates confirm changes and rebuild the local avatar from NX art. Equipment
scrolls can be selected from Use and applied to a chosen equipped slot. Equip actions check
gender, job class, level, fame, and total stat requirements from `Character.nx` and the
currently equipped gear before sending the move. The server's scroll-result packet plays the
NX enchant success/failure animation on the affected character and reports the result in local
chat. Dragging an item outside the inventory
drops it; stack drops open a quantity prompt, cash items are blocked, and untradable items
require confirmation. Hovering an occupied slot shows its String.nx name, description,
required level, and NX equipment bonuses. Gather merges compatible stacks and closes gaps;
Sort applies the v83 server ordering for the active bag. Supported cash megaphones, Maple TV,
avatar megaphones, and pet name tags open the chat composer and send their v83
`USE_CASH_ITEM` payloads. Item megaphones accept an optional inventory attachment: enter a
message, press Enter, click an inventory item, then press Enter to send. Click the selected item
again to clear it, or press Enter on a blank line to send without an attachment. Press I to reopen
the inventory while choosing an attachment. On megaphone types that support the whisper flag, Tab
toggles it. Maple TV items with the legacy target control prompt for an optional recipient name
(up to 12 characters).
The composer accepts up to three triple-megaphone lines,
five Maple TV lines, and four avatar-megaphone lines; an empty submission sends the lines
already entered. Incoming v83 avatar-megaphones show the sender look and message in matching
Map.nx banner art for ten seconds. A 514 store permit prompts for a shop name and sends the legacy personal-shop
creation packet. A 523 Owl of Minerva opens a search panel with the server's popular items,
item-name or ID search, paged shop listings, and a warp action. A 503 hired-merchant permit
requests the server's deployment check, then prompts for a name and sends the merchant-room
creation packet when approved. Hired merchants spawn from server map packets with their NX
employee animation and sign, can be clicked to request a room visit, and update their
descriptions and visitor counts from status packets. The room screen supports visitor purchases
and chat, plus owner stocking from inventory, withdrawals, organization, meso collection,
starting the store, maintenance exit, and store closure. Cash and `tradeBlock` items are
rejected before listing and checked again before submission. Stocking posts one bundle
containing the selected stack. Server-opened personal-shop rooms use the same resizable catalog and chat
panel, with visitor purchases, owner stocking and withdrawals, sale notifications, and store
start/exit actions. The client reads mini-room metadata from character spawn and update
packets; clicking a visible personal-shop owner opens that shop. Other targeted cash actions
and consumable-specific visuals remain open work.
The v83 move request does not support partial
stack moves within a bag, while drop and storage quantity prompts remain available. The
legacy client rejects drags between inventory categories, so slot moves stay within the
selected bag.
Equipment Inventory has four tabs. **Equip** shows base gear, **Deco** shows equipped cash
overlays, and **Beauty** shows the character's current hair, eyes, and skin. **Pet** shows worn pet
gear. On both **Equip** and **Pet**, the summoned pet sits beside the rightmost potion slots.
**Auto MP** is above **Auto HP**. Each assigned potion shows its total quantity in the Use bag.
Drag a matching restorative item from **Use** onto a potion slot to assign it. Right-click the
slot to clear the server binding.
When a pet is summoned, assigned potions trigger at 10 percentage points above the
corresponding HP or MP warning setting, with a minimum threshold of 50% and a maximum
of 100%. Potion use still depends on availability, cooldown, and server response.
The **Pet** tab shows the summoned pet's portrait, name, type, level, closeness and fullness.
Equip pet gear from the item inventory and right-click a worn pet gear slot to remove it.
Assign the Pet equipment shortcut in Keyboard Settings to open the tab directly.
Use the Stats binding (`S` in the default layout) in the field to open Character Stats. Spend AP with the `+` buttons or use Auto
to confirm allocation to the character's primary stat; each point is sent to the server and
the panel waits for the authoritative stat update. Server `FORCED_STAT_SET` updates also
apply to combat and movement totals, appear in the stats panel, and are cleared by the
server's `RECALCULATE_STATS` packet. Use the Cash Shop binding or the HUD Cash Shop button to enter the
rebuilt Cash Shop. Its resizable catalog reads only
on-sale products with a valid commodity SN from `Etc.nx/Commodity.img`; experience cards and
Gachapon tickets appear in the Use section. The catalog groups pet supplies and other
cash items into the corresponding sections, and on-sale packages with valid contents appear
in Package. The shop supports search, category and equipment-slot filters, item icons,
background selection, and avatar try-on previews. The preview supports movement and jumping.
Hold Up or Down on the ladder to climb at the same pace as in the field.
Server scrolling notices remain visible above the shop. The shop also provides
inventory tabs, slot-expansion purchases, currency balance refresh, purchase confirmation, and a scrollable
server-backed cash locker. Click an item in the locker strip or locker list to move it into the
character inventory. Charge feedback confirms when NX increases and explains when the server
does not grant it. Single-item and package purchase results appear in the cash inventory. Server
responses show reason-specific notices for purchase failures and stock availability. The
catalog's coupon field sends the legacy v83 coupon request and reports invalid, expired, used,
and wrong-server responses. Resizing the window recomputes the logical pointer position so clicks
stay aligned with the 1024×768 canvas.

To inspect a decoded field without connecting to a server, run
`OpenStoryRS --data-dir /path/to/wz --inspect-map 100000000`. The renderer culls
off-canvas sprites, supports atlas UV regions with per-sprite tint and opacity, and
batches adjacent draws that share a texture. Runtime map-art pixels use a least-recently-used
cache bounded to 128 MiB and 16,384 entries; decoded NX string bytes and bitmap pixels
use separate bounded least-recently-used caches per archive. GPU textures are reused for
the active scene. To inspect the stand, walk, and jump frames for a base appearance, run
`OpenStoryRS --data-dir /path/to/wz --inspect-avatar 0 20000 30000`.

### Offline UI rebuild previews

Run `cargo run -p openstory-client -- --ui-preview all --ui-hitboxes` to render
canonical reference cases and retained secondary screens under
`target/ui-previews`. Use `--help` for the current case names; the previous
`native-*` names and friendly aliases have been removed. Reference cases produce
native-size crops, comparisons and differences in addition to full logical and
resized compositions. The live client does not use the reference screenshots.
See [UI_REBUILD.md](UI_REBUILD.md) for implemented changes and outstanding work;
the complete UI rebuild is still in progress.
