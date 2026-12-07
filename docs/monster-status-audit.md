# Monster status audit

The client consumes Cosmic's two v83 monster-status masks. Status application,
expiry, monster HP, damage-over-time, rewards, and reflected damage remain
server-owned. The client uses the status values for its local combat and mob
movement and plays source skill `mob` art when it exists in the NX archives.
NX effects marked `repeat` loop until their status is removed; other authored
effects play once. Frozen, poisoned, and stunned monsters also use status tints.

| Mask and status | Client behavior and server contract |
| --- | --- |
| First `0x2` Neutralise | Prevents monster damage to the player. |
| First `0x4` Phantom Imprint | Retained and eligible for source-skill art; Cosmic records the value but has no implementation that consumes it. No additional combat effect is inferred. |
| First `0x20000000`, `0x40000000` reflection | The server determines reflected damage and sends player damage; associated immunity and authored monster-skill art are handled separately. |
| Second `0x1`, `0x2`, `0x4`, `0x8` attack and defense | Applied to the corresponding stats. Threaten's physical attack value is a percentage, matching Cosmic. |
| Second `0x10`, `0x20`, `0x40` accuracy, avoidability, speed | Applied to the matching stats and movement. Marksman Blind's accuracy value is a percentage reduction. |
| Second `0x80`, `0x100` stun and freeze | Stops controlled movement and attacks; freeze also holds the hit pose. |
| Second `0x200` poison | Displays the server-provided tick value; Cosmic applies HP changes. Venom also supplies this poison status. |
| Second `0x400`, `0x4000000` seal and skill seal | Suppresses controlled monster skill casts. |
| Second `0x800` Showdown | Cosmic applies its experience and drop-rate effects; its accompanying defense statuses affect client combat. |
| Second `0x1000` through `0x8000` attack and defense buffs | Scale the corresponding stat; attack buffs use Cosmic's 500% maximum. |
| Second `0x10000` Doom | Displays the blue snail, uses its NX contact attack and movement values, and neutralizes elemental resistances. The transformed attack and speed values are inferred from blue-snail data. The updated Cosmic post-reduction validator must be installed before using the revised client. |
| Second `0x20000` Shadow Web | Immobilizes the monster. Cosmic applies and broadcasts its damage ticks. |
| Second `0x40000`, `0x80000` immunities | Reduce the corresponding client-calculated damage to the immunity result. |
| Second `0x200000` Hard Skin | Retained, but Cosmic does not apply this status or define its damage behavior. No damage rule is inferred. |
| Second `0x400000` Ninja Ambush | Cosmic applies and broadcasts damage ticks; source-skill art is used when present. |
| Second `0x800000` Elemental Attribute | Retained, but Cosmic does not apply this status or define its encoding. No elemental rule is inferred. |
| Second `0x1000000` Venomous Weapon | Retained alongside the server's poison status; Cosmic applies the poison ticks. |
| Second `0x2000000` Blind | Supports the dedicated Blind flag when its source is Marksman Blind. Cosmic normally sends Blind as accuracy `0x10`. |
| Second `0x10000000` Inert Mob | Prevents damage to the player; other hypnotized-monster behavior remains server-owned. |

The local server and v83 asset set do not establish complete behavior or artwork
for every possible third-party server status. Unknown mask bits remain retained
until cancellation, without guessing their mechanics.
