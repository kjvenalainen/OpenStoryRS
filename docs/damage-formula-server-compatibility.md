# Coordinated Cosmic damage changes

OpenStoryRS sends **post-reduction monster-hit damage** in the existing v83
`TAKE_DAMAGE` damage field and opts in once per channel session with the exact
custom payload `COSMIC:DAMAGE:POST_REDUCTION:1`. Cosmic recognizes that payload
through its custom-packet handler and keeps the legacy path for clients that do
not opt in. The exchange has no server acknowledgment or other compatibility
signal, so this client assumes it is connecting to the updated Cosmic server.
An older server may treat post-reduction values as pre-reduction and reduce them
again. The Cosmic source named below was inspected but has not been modified as
part of this client change.

## 1. Monster hits: change the `TAKE_DAMAGE` contract

In `src/main/java/net/server/channel/handlers/TakeDamageHandler.java`:

1. For the new client capability, interpret `damage` read immediately after
   timestamp, `damagefrom`, and element as **final hit damage after damage
   reduction**, not the raw monster attack. Keep the packet layout, monster ID,
   object ID, direction, negative miss/Shadow Shifter sentinel, and attack index
   unchanged. `damagefrom == -3/-4` environmental packets and all old-client
   sessions must keep their existing handling. A deadly attack must still leave
   the player at 1 HP and follow the existing deadly/MP-burn rules.
2. Reconstruct and validate the pre-reduction hit from server-owned mob and
   character state: apply Threaten's percentage to PAD (or use MAD for a magic
   hit), apply monster attack buffs and attack-specific power, clamp power to
   [1, 29999], set `min = 0.85 * power`, compute
   `base = power + (min - power) * min / 9_999_999`, then subtract
   `floor(matching WDEF or MDEF * 0.75)` and clamp successful hits to at least 1.
   Apply the same miss/avoidance and target eligibility checks; never accept an
   arbitrary client-reported reduction without a server-side bound.
3. Apply the client order to that reconstructed value to validate the reported
   result: physical Invincible; Power Guard on body contact only (bosses use
   half the rate, reflection capped at 10% of mob max HP); Combo Barrier;
   Achilles; Aran High Defense; then Meso Guard when Magic Guard is absent or
   the hit burns MP. Truncate after each percentage; Meso Guard rounds the
   positive result up when halving it. Use current, unexpired buff sources and
   learned NX skill levels. Divine Body prevents the hit; preserve misses and
   `-1` Shadow Shifter without turning them into positive damage.
4. In the new-client branch, **remove the damage-subtraction/multiplication**
   currently performed for Power Guard, Combo Barrier, Achilles, and High Defense,
   and remove `damage = Math.round(damage / 2)` for Meso Guard. Use the validated
   final `damage` once for HP, recoil/broadcast and battleship HP. Keep reflected
   mob damage/aggro, Body Pressure, Mana Reflection, monster status effects,
   item loss, MP burn, and their packets. Compute Power Guard reflection from
   the reconstructed pre-Power-Guard hit, not the already-reduced packet field.
5. Preserve the existing Magic Guard HP/MP split and Meso Guard meso debit and
   cancellation, but do not reduce the reported value a second time. With Magic
   Guard and `mpattack == 0`, split the validated final hit between MP and HP,
   moving any unpaid MP loss to HP. Otherwise, if Meso Guard is active, charge
   `floor(final_damage * mesoguard_value / 100)` mesos, cancel it when funds are
   insufficient, and deduct final damage from HP. Preserve the separate MP-burn
   charge. Gate hit side effects against the validated hit outcome, including a
   positive hit reduced to zero, rather than accidentally treating it as a miss.

Example: PAD 100, WDEF 100 produces pre-buff damage 24. With 20% Invincible,
40% Power Guard on a non-boss, 80% Combo Barrier, 90% Achilles, 95% High Defense,
and Meso Guard, apply each step with integer truncation and report 4. A separate
core test uses input 1000 and these modifiers and expects 164 (219 on a boss).

### Doom contact damage

When a monster has the server-owned `DOOM` status, OpenStoryRS uses the existing
blue snail (`Mob.nx/0100101.img`) for its contact attack power and movement speed.
Cosmic's post-reduction validation must likewise use the blue snail's WZ
`PADamage` as the base before applying the monster's attack statuses and player
defenses. Apply this only to sessions that negotiated the post-reduction client
contract; legacy sessions retain their existing validation. Without the matching
server change, Cosmic can reject a valid Doom hit and raise a damage-hack alert.
Doom's precise attack and movement behavior is inferred from the transformed
monster's existing data; Cosmic does not currently supply separate values.

### Shield Guardian block and stun

The client now implements Hero Guardian `1120005` and Paladin Guardian
`1220006`: a learned skill and an actual shield in equipped inventory slot 10
are required; NX `prop` is in tenths of a percent (`5` = 0.5%). A successful,
non-deadly physical **body-contact** block reports zero damage. It appends a
versioned extension only for this specific result; misses, Shadow Shifter,
scripted/ranged/magic attacks and ordinary hits keep the original packet layout.

The client currently sends this trailer unconditionally on qualifying blocks;
it does not negotiate a Guardian capability. The server may identify the
extension by its exact length and version marker. Any session-level capability
negotiation must be added on both sides before relying on it.

Wire format, including the two-byte opcode (all integers little-endian):

| Byte offsets | Field |
| --- | --- |
| 0–1 | `TAKE_DAMAGE` opcode 0x0030 |
| 2–5 | client timestamp, u32 |
| 6 | attack index, i8: -1 for body contact |
| 7 | element, u8: 0 |
| 8–11 | damage, i32: 0 for Guardian block |
| 12–15 | monster ID, i32 |
| 16–19 | monster object ID, i32 |
| 20 | direction, u8 |
| 21–24 | bytes `47 52 44 01` (`GRD`, version 1) |
| 25–28 | Guardian skill ID, i32: 1120005 or 1220006 |

The base packet is 21 bytes; the Guardian packet is exactly 29 bytes. The
client predicts an immobilized yellow-tinted mob locally for the learned NX
`time` in seconds (normally two); it cancels pending local mob attacks. It does
not predict a stun for a boss, dead or untargetable mob. An authoritative mob
STUN status replaces the prediction; a server STUN cancel clears it. Prediction
also expires on its own, map change, respawn, or mob removal. A successful block
against a scripted attack still reports an ordinary zero without a stun marker,
because the current client only identifies body contact as close-range.

Required Cosmic changes, in `TakeDamageHandler.handlePacket` and the existing
monster-status path:

1. Retain the unextended v83 and old-client paths. After reading the direction
   byte for a monster hit, accept no trailing bytes as legacy; recognize exactly
   8 remaining bytes as this extension only when `damagefrom == -1`, `damage == 0`, and
   element is 0. Read four bytes and require `GRD\x01`, then read the little-
   endian i32 skill ID. Reject truncated, extra, unknown-version or invalid-skill
   trailers without reading past the packet. The opcode has already been consumed
   when `InPacket` enters the handler, so `p.available()` is 8 at this point.
2. Confirm the attacking object exists in the current map, matches the reported
   monster ID, is alive, in body-contact range, and is not untargetable. Check the
   character is alive, is a Hero/Paladin eligible for that exact skill, has a
   nonzero learned level, and has a real shield item type 109 at server equipped
   slot -10 (not just a cosmetic slot). Validate hit timing/anti-replay and the
   established 500 ms contact grace period. Keep the original zero HP damage and
   do not apply Power Guard or other on-damage effects for a blocked hit.
3. For a valid non-boss, stun-eligible mob, create a `MonsterStatusEffect` with
   `MonsterStatus.STUN` (mask 0x80), value 1 and the learned Guardian `Skill`,
   then call the authoritative monster status application using the Guardian
   level's NX `time * 1000` milliseconds. Ensure the existing elemental/boss/status
   immunity checks and status replacement rules accept or reject it deliberately.
   Broadcast the normal apply-status packet to nearby players and the controller;
   schedule its ordinary cancel-status packet when the duration ends. Do not
   apply an independent second damage hit or duplicate an existing stun timer.
4. On validation rejection or immunity, explicitly reconcile the predicting
   client immediately: send an authoritative STUN status/cancel snapshot for
   that object, preserving any independently active stun. Do not blindly cancel
   an unrelated server-owned stun. No marker means miss or another zero-damage
   result and must never cause a Guardian stun.
5. A client-supplied marker proves only what the client claims; it does not prove
   the random Guardian roll. At minimum enforce skill, equipment, range, timing,
   replay and rate checks and monitor observed proc rates. If the server requires
   authoritative randomness, add a separately negotiated synchronized roll or
   server decision/acknowledgement and rejection correction; independently
   rolling again on each marker would square the proc chance and is incorrect.

The sibling Cosmic source already handles this extension. The local stun
prediction remains bounded and is replaced by the authoritative status packet.

## 2. Player attack validation

In `src/main/java/net/server/channel/handlers/AbstractDealDamageHandler.java`,
replace the current approximate `calcDmgMax`/`hitDmgMax` calculation with a
per-target, per-line bound computed from the same player stats, equipment,
active buff sources and expiry, skill level, stance, target defense, element,
and level difference as the client, including Blaze Wizard Element Amplification
`12110001`. Keep the server's independent validation;
do not simply disable damage checks. Specifically:

- Include equipped/consumable WATK/MATK and stat buffs, Maple Warrior INT in
  both total INT and magic, Echo of Hero's percentage, Energy Charge, weapon
  mastery/expert/Beholder, Berserk's HP threshold, Combo/Advanced Combo and
  finisher orbs, weapon charges and their element, Elemental Reset, elemental
  amplification, Elemental Boost for Flamethrower/Ice Splitter, Sharp Eyes and
  Stun Mastery, and Shadow Partner lines. Avoid counting a stat buff twice when
  the same buff already arrives as WATK/MATK. Energy Charge's NX `damage`
  describes its body-contact hit; do not multiply ordinary player attacks by
  `(100 + damage)/100` as the current handler does. Its `pad` still adds WATK.
- Match weapon-specific swing/stab multipliers and bare-hand, Lucky Seven/Triple
  Throw, Dragon Roar, Power Knockback, claw punching, Heal and fixed-damage
  paths. Apply element and other pre-defense modifiers before WDEF/MDEF, then
  skill and additive critical multipliers. Preserve immunity and miss behavior.
- Compute target/hit-specific after-modifiers after the [1, 99999] clamp: Iron
  Arrow 0.9^target, Pierce 1.2^target, Chain Lightning 0.7^target, Energy Orb
  (2/3)^target, Barrage's final two hits, and Slash Blast's Final Attack. Do not
  clamp again to 99999: e.g. a 1.2 modifier can legitimately report 119998.
  Validate Arrow Bomb's impact and splash critical rules separately. The server
  already has a Barrage branch; ensure it is applied exactly once.
- Replace Heal's current special cap `(INT*4.8 + LUK*4)*magic/1000*heal%`.
  Heal has six shared slots. Reserve them for the caster and each reached,
  living party member first; select undead only for remaining slots. Let
  `characters` include the caster, `undead` be the number selected, and
  `t = max(2, characters + undead)` (at most six). For each undead target use
  `r` uniformly in [0.1, 1.2], `S = RecoveryRate/100`,
  `pool = ((TotalINT*r + TotalLUK)/1000 + 2.5)*MagicTotal*S`, and
  `damage_before_defense = pool*(1 + 0.5*(t-1))/t/1.5`. Validate the endpoints
  with `r = 0.1` and `r = 1.2`, followed by the same magic defense, hit and cap
  rules as the client. `t=2..6` gives pool factors 1/2, 4/9, 5/12, 2/5, 7/18.
  Align the cast snapshot and actual in-range targets with the server's Heal
  application; the client currently counts visible, in-range party members.
  Do not apply this undead branch to ally HP recovery without separately
  agreeing its receiver-side rules.

## 3. Summon attacks

In `src/main/java/net/server/channel/handlers/SummonDamageHandler.java`, replace
`calcMaxDamage` and its clamp with bounds for the summoned skill and target.
For Phoenix 3121006, Frostprey 3221005, Octopus 5211001, and Gaviota 5211002,
use max `(DEX*2.5 + STR)*attack_rate/100`, min
`(DEX*2.5*0.7 + STR)*attack_rate/100`, and ignore target defense. Account for
elements, relevant buffs, hit chance and target immunity consistently. Keep
ownership, target, skill, delay and anti-cheat checks. The client no longer
clips reports to Cosmic's `0.054/0.077` weapon-based or magic-based cap.

## 4. Authoritative periodic damage and side effects

In `src/main/java/server/life/Monster.java`, update `applyStatus`/`DamageTask`:

- Poison Brace/Mist and Fire/Ice Demon: monster maximum HP/(70-skill level) per
  second, with explicitly agreed rounding, caps, and the nonlethal-poison rule.
- Venom: roll between `(8*(STR+LUK)+DEX*2)/100*basic_attack` and
  `(18.5*(STR+LUK)+DEX*2)/100*basic_attack` per second, handling stacks and
  immunity. Current code instead uses LUK and skill MATK.
- Ninja Ambush: `2*(STR+LUK)*skill_damage_percentage` per second; current code
  uses 3.7. Shadow Web: HP/(50-level) per three seconds; its current branch is
  commented out. Implement server ownership, duration, cancellation and tick
  packets without also applying client-side ticks to HP.
- Flamethrower: initial hit times `(0.05 + Elemental Boost DoT percentage)` per
  second. Carry the actual initial hit, owner and learned bonus into the status;
  do not substitute a fresh attack roll. Keep existing server poison stacking,
  damage attribution and status synchronization consistent.

## 5. Energy Charge and Body Pressure contact attacks

`src/main/java/net/server/channel/handlers/TouchMonsterDamageHandler.java` already
parses opcode `0x2f` through the close-attack parser. Keep that layout and make the
following contract explicit:

1. Accept Marauder Energy Charge `5110001` only while its owner has learned the
   skill and the server Energy Charge gauge is full (`energybar == 15000` in
   current Cosmic). Accept Thunder Breaker `15100004` under the same rule and
   the corresponding learned skill. Accept Aran Body Pressure `21101003` only
   while its matching buff is active and learned. Reject another skill ID,
   expired buff, unknown/dead mob, invalid map, and out-of-range contact.
2. The client sends one non-ranged, one-line `TOUCH_MONSTER_ATTACK` per mob,
   uses its active avatar/mob rectangle overlap and a **500 ms per-object**
   cooldown, independently of incoming contact-damage immunity. Validate the
   contact and enforce the same per-player/per-mob cooldown server-side. This
   500 ms interval is an implementation choice and should be verified against
   the desired legacy behavior before treating it as an established v83 value.
3. Resolve the correct skill level from server state; calculate the same
   player's physical damage range, active WATK/stat/mastery/critical buffs,
   skill-level NX `damage` percentage, target WDEF/level/avoidance, and active
   lightning or holy charge element as the client. Preserve misses and
   immunity. Do not interpret Energy Charge's `damage` field as a blanket
   normal-attack damage buff. Keep any server-owned Body Pressure neutralization
   and damage attribution, without generating a second body-contact hit.
4. Preserve Energy Charge's existing gauge lifecycle: Cosmic may send an interim
   gauge value of 10000 before setting the full server value to 15000. The client
   treats only the active 15000 value as full for contact attacks and full-charge
   skills. Send an explicit cancellation/reset on expiry. Register the correct
   source skill by character job. In `AbstractDealDamageHandler.applyAttack`, skip the
   skill's MP-consumption/autoban check for these passive contact reports (Body
   Pressure's NX level has a cast MP cost, but its contact hit is not a cast).
   Do not let processing a contact hit recast, refresh, consume MP for, or charge
   the Energy Charge or Body Pressure buff.
5. Include Thunder Breaker Critical Punch `15110000`, Lightning Charge
   `15101006`, Dawn Warrior Soul Charge `11111007`, and Dawn Warrior Combo /
   Advanced Combo `11111001` / `11110005` in server bounds and buff ownership.
   On replacement, remove the previous weapon-charge element. Match the client
   charge-element resistance multipliers and do not apply the normal elemental
   weakness factor a second time.

For regression coverage, test entering, staying in, leaving, and re-entering
contact; two simultaneous mobs; 499/500 ms boundaries; player invincibility;
expired/uncharged gauge; both pirate jobs; skill replacement; monster death,
weapon immunity, resistance and avoidability; and disconnection/map changes.
Compare each accepted server HP update to the one local damage line.

## 6. Verification before joint deployment

Add handler-level tests for each client capability, old-client compatibility,
physical/magic defenses and Threaten, each reduction individually and stacked,
MP burn plus simultaneous Magic/Meso Guard, Power Guard boss/cap/reflection,
zero/miss/deadly hits, expired buffs, Maple Warrior/Echo/Elemental Reset, Heal
recipient counts, summon bounds, each after-modifier and server-owned ticks.
Check that one accepted hit changes HP/MP/mesos and reflected monster HP exactly
once, and that remote broadcasts show the same final damage the client reports.

Blank Shot's no-bullet/no-mastery rule and uncharged Big Bang/Pierce/Screw Punch
are speculative in the supplied material; ally Heal recovery may include
additional receiver-side rules. Do not claim parity for them until measured.
The client also cannot independently resolve server-owned monster status ticks or every monster-card-specific effect;
these require their own explicit data and protocol review.
