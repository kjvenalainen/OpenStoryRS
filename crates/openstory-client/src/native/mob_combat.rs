// Persistent status effects must not be displaced by short-lived hit animations.
fn make_room_for_mob_effect(effects: &mut Vec<MapMobHitEffect>, persistent: bool) -> bool {
    if effects.len() < 32 {
        return true;
    }
    if let Some(index) = effects.iter().position(|effect| effect.status.is_none()) {
        effects.remove(index);
        true
    } else {
        persistent
    }
}

// NX-authored monster attacks and server-owned monster buffs.
#[derive(Default)]
struct MobCombatRuntime {
    untargetable: bool,
    self_destructing: bool,
    parent_object_id: Option<i32>,
    attacks: BTreeMap<u8, MobAttackRuntime>,
    skill_delays: HashMap<(u8, u8), Duration>,
    status_values: HashMap<(openstory_protocol::MobStatusMaskGroup, u32), i16>,
    status_sources: HashMap<(openstory_protocol::MobStatusMaskGroup, u32), i32>,
    demon_weakness_until: [Option<Instant>; 2],
    doom_traits: Option<MobTraits>,
    poison_tick_remaining: Option<Duration>,
    guardian_stun_remaining: Duration,
    pending_attack: Option<(u8, Duration, f64, f64, bool)>,
    cooldown: Duration,
    current_mp: Option<u16>,
    first_attack_done: bool,
    attack_visuals_pending: bool,
    projectile_aim: Option<(f64, f64)>,
    attack_option: u16,
}

#[derive(Clone)]
struct MobAttackRuntime {
    magic: bool,
    deadly: bool,
    do_first: bool,
    tremble: bool,
    forced_knockback: bool,
    mp_cost: u16,
    mp_burn: i32,
    damage: Option<i32>,
    delay: Duration,
    cooldown: Duration,
    range: MobAttackRange,
    hit_frames: Vec<ProjectileFrameRuntime>,
    effect_frames: Vec<ProjectileFrameRuntime>,
    warning_frames: Vec<ProjectileFrameRuntime>,
    ball_frames: Vec<ProjectileFrameRuntime>,
    effect_delay: Duration,
    projectile_speed: i8,
    origin: (f64, f64),
    extra_effects: Vec<MobAttackExtraEffect>,
}

#[derive(Clone)]
struct MobAttackExtraEffect {
    frames: Vec<ProjectileFrameRuntime>,
    delay: Duration,
    offset: (f64, f64),
}

struct MobAttackExtraEffectAsset {
    frames: Vec<ProjectileFrameAsset>,
    delay: Duration,
    offset: (f64, f64),
}

#[derive(Default)]
struct MobAttackFrameAssets {
    hit: Vec<ProjectileFrameAsset>,
    effect: Vec<ProjectileFrameAsset>,
    warning: Vec<ProjectileFrameAsset>,
    ball: Vec<ProjectileFrameAsset>,
    extra: Vec<MobAttackExtraEffectAsset>,
}

#[derive(Clone, Copy)]
enum MobAttackRange {
    Rect(f64, f64, f64, f64),
    Circle(f64, f64, f64),
    Areas {
        bounds: [f64; 4],
        start: i8,
        count: u8,
        attack_count: u8,
    },
}

impl MobAttackRange {
    fn area(self, index: u8) -> Self {
        if let Self::Areas {
            bounds: [left, top, right, bottom],
            start,
            ..
        } = self
        {
            let offset = (right - left) * f64::from(i16::from(start) + i16::from(index));
            Self::Rect(left + offset, top, right + offset, bottom)
        } else {
            self
        }
    }

    fn overlaps_selected(
        self,
        origin: (f64, f64),
        facing_right: bool,
        target: (f64, f64),
        option: u16,
    ) -> bool {
        if let Self::Areas { count, .. } = self {
            (0..count).any(|index| {
                option & (1 << index) != 0
                    && self.area(index).overlaps(origin, facing_right, target)
            })
        } else {
            self.overlaps(origin, facing_right, target)
        }
    }

    fn overlaps(self, origin: (f64, f64), facing_right: bool, target: (f64, f64)) -> bool {
        // NX attack ranges face left, independently of the mob's artwork flags.
        let dx = (target.0 - origin.0) * if facing_right { -1.0 } else { 1.0 };
        let dy = target.1 - origin.1;
        match self {
            Self::Areas { count, .. } => {
                (0..count).any(|index| self.area(index).overlaps(origin, facing_right, target))
            }
            Self::Rect(left, top, right, bottom) => {
                dx + 10.0 >= left && dx - 10.0 <= right && dy >= top && dy - 46.0 <= bottom
            }
            Self::Circle(x, y, radius) => {
                let nearest_x = x.clamp(dx - 10.0, dx + 10.0);
                let nearest_y = y.clamp(dy - 46.0, dy);
                (nearest_x - x).powi(2) + (nearest_y - y).powi(2) <= radius.powi(2)
            }
        }
    }
}

impl MapMobRuntime {
    fn display_frame(&self) -> Option<(&MobFrameRuntime, bool, bool)> {
        let doomed = self.statuses.contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x10000)) && !self.dying;
        if doomed && let Some((animations, no_flip, faces_right)) = &self.doom_animations {
            let motion = if matches!(self.motion, MobMotion::Move | MobMotion::Jump) { MobMotion::Move } else { MobMotion::Stand };
            if let Some(frames) = animations.get(&motion).or_else(|| animations.get(&MobMotion::Stand))
                && !frames.is_empty()
            {
                return Some((&frames[self.frame_index % frames.len()], *no_flip, *faces_right));
            }
        }
        self.animations.get(&self.motion).and_then(|frames| frames.get(self.frame_index))
            .map(|frame| (frame, self.no_flip, self.faces_right))
    }

    fn prevents_player_damage(&self) -> bool {
        self.statuses.contains(&(openstory_protocol::MobStatusMaskGroup::First, 0x2))
            || self.statuses.contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x1000_0000))
    }

    fn prevents_mob_skills(&self) -> bool {
        let group = openstory_protocol::MobStatusMaskGroup::Second;
        self.statuses.contains(&(group, 0x400)) || self.statuses.contains(&(group, 0x0400_0000)) || self.is_doomed()
    }

    fn is_doomed(&self) -> bool {
        self.statuses.contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x10000))
    }

    fn buffed_attack_power(&self, power: i32, magic: bool) -> i32 {
        let group = openstory_protocol::MobStatusMaskGroup::Second;
        let value = |flag| i32::from(*self.combat.status_values.get(&(group, flag)).unwrap_or(&0));
        let flag = if magic { 4 } else { 1 };
        let flat = value(flag);
        let threaten = !magic && self.combat.status_sources.get(&(group, flag)) == Some(&1_201_006);
        let power = if threaten {
            (i64::from(power.max(0)) * i64::from((100 + flat).clamp(0, 100)) / 100) as i32
        } else {
            power.saturating_add(flat).max(0)
        };
        let buff = if magic { 0x4000 } else { 0x1000 };
        let percent = if self.statuses.contains(&(group, buff)) {
            value(buff).clamp(0, 500)
        } else {
            100
        };
        (i64::from(power) * i64::from(percent) / 100)
            .clamp(0, i64::from(i32::MAX)) as i32
    }

    fn combat_traits(&self) -> MobTraits {
        let value = |flag| {
            i32::from(
                *self
                    .combat
                    .status_values
                    .get(&(openstory_protocol::MobStatusMaskGroup::Second, flag))
                    .unwrap_or(&0),
            )
        };
        let scale = |base: i32, flat, percent| {
            let base = base.saturating_add(value(flat)).max(0);
            let percent = if self
                .statuses
                .contains(&(openstory_protocol::MobStatusMaskGroup::Second, percent))
            {
                value(percent).max(0)
            } else {
                100
            };
            (i64::from(base) * i64::from(percent) / 100).clamp(0, i64::from(i32::MAX)) as i32
        };
        let mut traits = self.traits;
        if self.is_doomed() && let Some(snail) = self.combat.doom_traits {
            traits.physical_attack = snail.physical_attack;
            traits.magic_attack = snail.magic_attack;
            traits.speed = snail.speed;
            traits.fly_speed = snail.fly_speed;
            traits.body_attack = snail.body_attack;
        }
        traits.physical_attack = self.buffed_attack_power(traits.physical_attack, false);
        traits.magic_attack = self.buffed_attack_power(traits.magic_attack, true);
        traits.physical_defense = f64::from(scale(traits.physical_defense as i32, 2, 0x2000));
        traits.magic_defense = f64::from(scale(traits.magic_defense as i32, 8, 0x8000));
        let group = openstory_protocol::MobStatusMaskGroup::Second;
        let blind = |flag| {
            self.statuses.contains(&(group, flag))
                && self.combat.status_sources.get(&(group, flag)) == Some(&3_221_006)
        };
        let accuracy_modifier = if blind(0x10) { 0 } else { value(0x10) };
        let accuracy = traits.accuracy.saturating_add(accuracy_modifier).max(0);
        let blind_percent = if blind(0x10) {
            value(0x10)
        } else if blind(0x0200_0000) {
            value(0x0200_0000)
        } else {
            0
        };
        traits.accuracy = (i64::from(accuracy) * i64::from(100 - blind_percent.clamp(0, 100))
            / 100) as i32;
        traits.avoid = (traits.avoid + f64::from(value(0x20))).max(0.0);
        let speed = f64::from(100_i32.saturating_add(value(0x40)).clamp(0, 300)) / 100.0;
        traits.speed *= speed;
        traits.fly_speed *= speed;
        traits.weapon_immune = self
            .statuses
            .contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x40000));
        traits.magic_immune = self
            .statuses
            .contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x80000));
        let now = Instant::now();
        for (index, expiry) in self.combat.demon_weakness_until.iter().enumerate() {
            if expiry.is_some_and(|expiry| expiry > now) {
                traits.elemental_resistances[index] = 3;
            }
        }
        if self.statuses.contains(&(group, 0x10000)) {
            traits.elemental_resistances = [0; 6];
        }
        traits
    }

    fn schedule_attack(&mut self, index: u8) {
        if let Some(attack) = self.combat.attacks.get(&index) {
            self.combat.attack_visuals_pending = true;
            self.combat.projectile_aim = None;
            self.combat.pending_attack =
                Some((index, attack.delay, self.x, self.y, self.server_flip));
            self.combat.cooldown = attack.cooldown.max(Duration::from_secs(2));
        }
    }

    fn try_start_attack(
        &mut self,
        object_id: i32,
        player: (f64, f64),
        packets: &mut Vec<Vec<u8>>,
    ) -> bool {
        if self.control_mode <= 0
            || !self.can_act()
            || self.ai_counter < 200
            || !self.combat.cooldown.is_zero()
            || self.is_immobilized()
            || self.is_doomed()
            || self.dying
            || matches!(
                self.motion,
                MobMotion::Attack(_) | MobMotion::Skill(_) | MobMotion::Hit | MobMotion::Jump
            )
        {
            return false;
        }
        let facing_right = player.0 >= self.x;
        let choices: Vec<_> = self
            .combat
            .attacks
            .iter()
            .filter_map(|(&index, attack)| {
                (self.combat.current_mp.is_none_or(|mp| mp >= attack.mp_cost)
                    && attack
                        .range
                        .overlaps((self.x, self.y), facing_right, player)
                    && self.animations.contains_key(&MobMotion::Attack(index)))
                .then_some(index)
            })
            .collect();
        if choices.is_empty() {
            return false;
        }
        let first = (!self.combat.first_attack_done)
            .then(|| {
                choices
                    .iter()
                    .copied()
                    .find(|index| self.combat.attacks[index].do_first)
            })
            .flatten();
        let index = first.unwrap_or_else(|| choices[self.random() as usize % choices.len()]);
        self.combat.first_attack_done = true;
        self.server_flip = facing_right;
        self.set_action_motion(MobMotion::Attack(index));
        self.combat.attack_option = 0;
        if let MobAttackRange::Areas {
            count,
            attack_count,
            ..
        } = self.combat.attacks[&index].range
        {
            let mut remaining: Vec<_> = (0..count).collect();
            for _ in 0..attack_count {
                let selected = remaining.swap_remove(self.random() as usize % remaining.len());
                self.combat.attack_option |= 1 << selected;
            }
        }
        self.schedule_attack(index);
        self.combat.projectile_aim = Some((player.0, player.1 - 24.0));
        if let Some(mp) = self.combat.current_mp.as_mut() {
            *mp = mp.saturating_sub(self.combat.attacks[&index].mp_cost);
        }
        self.ai_counter = 0;
        packets.push(openstory_protocol::move_mob_action(
            object_id,
            0,
            (24 + (index as i8 - 1) * 2) * 2 + i8::from(!self.server_flip),
            0,
            0,
            self.combat.attack_option as i16,
            openstory_protocol::PlayerMovement {
                x: rounded_i16(self.x),
                y: rounded_i16(self.y),
                last_x: rounded_i16(self.body.previous_x),
                last_y: rounded_i16(self.body.previous_y),
                foothold: self.body.foothold_id,
                stance: self.server_stance,
                duration: 1,
            },
        ));
        true
    }
}

impl MapSceneRuntime {
    // Cosmic does not send a separate effectiveness update. Track observed
    // demon casts, retaining the original expiry if the target is already weak.
    fn apply_demon_weakness(&mut self, skill_id: i32, targets: &[i32], duration: Duration) {
        let index = match skill_id {
            2_121_003 => 1, // Fire Demon makes the target weak to ice.
            2_221_003 => 0, // Ice Demon makes the target weak to fire.
            _ => return,
        };
        let now = Instant::now();
        let Some(expiry) = now.checked_add(duration) else {
            return;
        };
        for id in targets {
            let Some(mob) = self.mobs.get_mut(id) else {
                continue;
            };
            if mob.traits.elemental_resistances[index] != 3
                && mob.combat.demon_weakness_until[index].is_none_or(|old| old <= now)
            {
                mob.combat.demon_weakness_until[index] = Some(expiry);
            }
        }
    }
}

impl MapSceneRuntime {
    // Only the owner reports damage; the server owns the summon's HP and removal.
    fn puppet_damage_packets(&mut self, elapsed: Duration, owner: Option<i32>) -> Vec<Vec<u8>> {
        let mut packets = Vec::new();
        for (&object_id, summon) in &mut self.summons {
            if Some(summon.owner_id) != owner
                || !client_cash_skills::is_puppet_skill(summon.skill_id)
            {
                continue;
            }
            summon.puppet_hit_cooldown = summon.puppet_hit_cooldown.saturating_sub(elapsed);
            if !summon.puppet_hit_cooldown.is_zero() {
                continue;
            }
            let target = (summon.x, summon.y);
            let hit =
                self.mobs
                    .values()
                    .filter(|mob| mob.control_mode > 0 && mob.can_act() && !mob.is_immobilized())
                    .filter_map(|mob| {
                        let attack_damage = mob.combat.pending_attack.and_then(
                            |(index, remaining, x, y, facing)| {
                                if remaining > elapsed {
                                    return None;
                                }
                                let attack = mob.combat.attacks.get(&index)?;
                                let overlaps = attack.range.overlaps_selected(
                                    (x, y),
                                    facing,
                                    target,
                                    mob.combat.attack_option,
                                );
                                overlaps.then(|| {
                                    mob.buffed_attack_power(
                                        attack.damage.unwrap_or(if attack.magic {
                                            mob.traits.magic_attack
                                        } else {
                                            mob.traits.physical_attack
                                        }),
                                        attack.magic,
                                    )
                                })
                            },
                        );
                        let touch_damage =
                            mob.current_bounds().and_then(|(left, top, right, bottom)| {
                                (mob.combat_traits().body_attack
                                    && target.0 - 10.0 < right
                                    && target.0 + 10.0 > left
                                    && target.1 - 46.0 < bottom
                                    && target.1 > top)
                                    .then(|| mob.combat_traits().physical_attack)
                            });
                        attack_damage
                            .or(touch_damage)
                            .map(|damage| (mob.mob_id, damage.max(1)))
                    })
                    .next();
            if let Some((mob_id, damage)) = hit {
                packets.push(openstory_protocol::damage_summon_packet(
                    object_id, damage, mob_id,
                ));
                summon.puppet_hit_cooldown = Duration::from_millis(500);
            }
        }
        packets
    }

    fn check_mob_attack_hits(
        &mut self,
        elapsed: Duration,
        protected: bool,
        darksight: bool,
        level: i32,
        avoid: i32,
    ) -> Option<MobTouchAttack> {
        let mut hits = Vec::new();
        for (&object_id, mob) in &mut self.mobs {
            let Some((index, mut remaining, x, y, facing)) = mob.combat.pending_attack.take()
            else {
                continue;
            };
            remaining = remaining.saturating_sub(elapsed);
            if !remaining.is_zero() {
                mob.combat.pending_attack = Some((index, remaining, x, y, facing));
                continue;
            }
            if (mob.can_act() || mob.combat.self_destructing)
                && mob
                    .combat
                    .attacks
                    .get(&index)
                    .is_some_and(|attack| attack.tremble)
            {
                self.screen_shake.trigger();
            }
            if (mob.can_act() || mob.combat.self_destructing)
                && !mob.is_immobilized()
                && !mob.prevents_player_damage()
                && !protected
                && self.local_invincibility_remaining.is_zero()
                && self.touch_damage_cooldown.is_zero()
            {
                let attack = mob.combat.attacks.get(&index).cloned();
                if let Some(mut attack) = attack.filter(|attack| {
                    (!darksight || attack.magic)
                        && attack.range.overlaps_selected(
                            (x, y),
                            facing,
                            (self.player.x, self.player.y),
                            mob.combat.attack_option,
                        )
                }) {
                    attack.damage = attack
                        .damage
                        .map(|power| mob.buffed_attack_power(power, attack.magic));
                    hits.push((object_id, mob.mob_id, mob.combat_traits(), index, x, attack));
                }
            }
            mob.combat.pending_attack = None;
        }
        // A simultaneous area attack consumes the same damage grace period as contact damage.
        hits.sort_by_key(|hit| hit.0);
        let (object_id, mob_id, traits, index, origin_x, attack) = hits.into_iter().next()?;
        let hit = self.next_attack_random()
            < combat_hit_chance(traits.accuracy, traits.level, level, f64::from(avoid));
        let power = attack.damage.unwrap_or(if attack.magic {
            traits.magic_attack
        } else {
            traits.physical_attack
        });
        let raw_damage = if hit && attack.deadly {
            1.0
        } else if hit {
            f64::from(power.max(1))
        } else {
            0.0
        };
        let damage = raw_damage as i32;
        if damage > 0 && !attack.hit_frames.is_empty() {
            self.show_character_skill_effect(
                None,
                vec![CharacterSkillEffectAnimation {
                    z: 1,
                    flip_with_facing: false,
                    frames: attack.hit_frames,
                }],
                1.0,
            );
        }
        self.touch_damage_cooldown = Duration::from_millis(500);
        Some(MobTouchAttack {
            raw_damage,
            mp_burn: attack.mp_burn,
            object_id,
            mob_id,
            damage,
            origin_x,
            attack_index: Some(index - 1),
            magic: attack.magic,
            deadly: attack.deadly,
            forced_knockback: attack.forced_knockback,
        })
    }

    fn show_mob_skill_visual(
        &mut self,
        object_id: i32,
        frames: Vec<ProjectileFrameRuntime>,
        pos: i8,
        status: Option<(openstory_protocol::MobStatusMaskGroup, u32)>,
    ) {
        let Some(mob) = self.mobs.get_mut(&object_id) else {
            return;
        };
        if frames.is_empty() || mob.dying {
            return;
        }
        if let Some(status) = status {
            mob.hit_effects
                .retain(|effect| effect.status != Some(status));
        }
        if !make_room_for_mob_effect(&mut mob.hit_effects, status.is_some()) {
            return;
        }
        let head = mob
            .animations
            .get(&mob.motion)
            .and_then(|frames| frames.get(mob.frame_index))
            .map(|frame| mob_head_offset(mob, frame))
            .unwrap_or((0.0, -40.0));
        let (anchor_x, anchor_y) = match pos {
            1 => (head.0, head.1 * 0.5),
            2 | 3 => head,
            _ => (0.0, 0.0),
        };
        mob.hit_effects.push(MapMobHitEffect {
            z: 1,
            flip_x: false,
            anchor_x,
            anchor_y,
            frames,
            frame_index: 0,
            elapsed: Duration::ZERO,
            status,
            remaining: Duration::ZERO,
        });
    }
}

fn append_mob_attack_assets(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    mob_id: i32,
    cache: &mut MapArtCache,
) -> Result<Vec<(u8, MobAttackRuntime, MobAttackFrameAssets)>, String> {
    let (mob, _, _) = resolve_mob_source(archive, mob_id)?;
    let mut attacks = Vec::new();
    for index in 1..=9 {
        let path = format!("attack{index}/info");
        let Some(info) = mob.resolve(&path).map_err(|error| error.to_string())? else {
            continue;
        };
        let range = if let (Some(lt), Some(rb)) = (
            vector_path(&info, "range/lt"),
            vector_path(&info, "range/rb"),
        ) {
            let bounds = [
                f64::from(lt.0),
                f64::from(lt.1),
                f64::from(rb.0),
                f64::from(rb.1),
            ];
            if let Some(range) = info
                .resolve("range")
                .ok()
                .flatten()
                .filter(|range| integer_property(range, "areaCount").is_some())
            {
                let count = integer_property(&range, "areaCount")
                    .unwrap_or(1)
                    .clamp(1, 15) as u8;
                MobAttackRange::Areas {
                    bounds,
                    start: integer_property(&range, "start")
                        .unwrap_or(0)
                        .clamp(-127, 127) as i8,
                    count,
                    attack_count: integer_property(&range, "attackCount")
                        .unwrap_or(1)
                        .clamp(1, i64::from(count)) as u8,
                }
            } else {
                MobAttackRange::Rect(bounds[0], bounds[1], bounds[2], bounds[3])
            }
        } else if let Some(radius) = info
            .resolve("range")
            .ok()
            .flatten()
            .and_then(|range| integer_property(&range, "r"))
        {
            let (x, y) = vector_path(&info, "range/sp").unwrap_or((0.0, 0.0));
            MobAttackRange::Circle(f64::from(x), f64::from(y), radius.max(0) as f64)
        } else {
            continue;
        };
        let magic = integer_property(&info, "magic").unwrap_or(0) != 0;
        let mut load = |name: &str| -> Result<Vec<ProjectileFrameAsset>, String> {
            if let Some(node) = info.child(name).map_err(|error| error.to_string())? {
                append_animation_frames_from_node_at(
                    sprites,
                    &node,
                    &format!("mob-attack:{mob_id}/{path}/{name}"),
                    if name == "ball" { 0.0 } else { 512.0 },
                    if name == "ball" {
                        0.0
                    } else {
                        GAMEPLAY_CAMERA_CENTER_Y
                    },
                    cache,
                )
            } else {
                Ok(Vec::new())
            }
        };
        let visual_assets = MobAttackFrameAssets {
            hit: load("hit")?,
            effect: load("effect")?,
            warning: load("areaWarning")?,
            ball: load("ball")?,
            extra: Vec::new(),
        };
        let mut visual_assets = visual_assets;
        for layer in 0..=9 {
            let Some(node) = info
                .child(&format!("effect{layer}"))
                .map_err(|e| e.to_string())?
            else {
                continue;
            };
            let variants = numeric_children(&node)?;
            let left = vector_path(&node, "lt").unwrap_or((-300.0, 0.0));
            let right = vector_path(&node, "rb").unwrap_or((300.0, 0.0));
            let spacing = integer_property(&node, "effectDistance")
                .unwrap_or(300)
                .clamp(1, 2000) as f64;
            let delay = Duration::from_millis(
                integer_property(&node, "delay")
                    .unwrap_or(0)
                    .clamp(0, 60000) as u64,
            );
            let count = (((f64::from(right.0) - f64::from(left.0)).max(0.0) / spacing).floor()
                as usize
                + 1)
            .min(16);
            for (variant, source) in variants.iter().take(count).enumerate() {
                let frames = append_summon_frames_from_node(
                    sprites,
                    source,
                    &format!("mob-attack:{mob_id}/{path}/effect{layer}/{variant}"),
                    cache,
                )?;
                if !frames.is_empty() {
                    visual_assets.extra.push(MobAttackExtraEffectAsset {
                        frames,
                        delay,
                        offset: (f64::from(left.0) + spacing * (variant as f64 + 0.5), 0.0),
                    });
                }
            }
        }
        let origin = vector_path(&info, "range/sp").unwrap_or((0.0, -30.0));
        attacks.push((
            index,
            MobAttackRuntime {
                magic,
                deadly: integer_property(&info, "deadlyAttack").unwrap_or(0) != 0,
                do_first: integer_property(&info, "doFirst").unwrap_or(0) != 0,
                tremble: integer_property(&info, "tremble").unwrap_or(0) != 0,
                forced_knockback: integer_property(&info, "knockback").unwrap_or(0) != 0,
                mp_cost: integer_property(&info, "conMP")
                    .or_else(|| integer_property(&info, "comMP"))
                    .unwrap_or(0)
                    .clamp(0, u16::MAX as i64) as u16,
                mp_burn: integer_property(&info, "mpBurn").unwrap_or(0).clamp(0, i32::MAX as i64) as i32,
                damage: integer_property(&info, if magic { "MADamage" } else { "PADamage" })
                    .or_else(|| integer_property(&info, if magic { "MADamge" } else { "PADamge" }))
                    .map(|damage| damage.clamp(0, i32::MAX as i64) as i32),
                delay: Duration::from_millis(
                    integer_property(&info, "attackAfter")
                        .unwrap_or(0)
                        .clamp(0, 60_000) as u64,
                ),
                cooldown: Duration::from_millis(
                    integer_property(&info, "cooltime")
                        .unwrap_or(0)
                        .clamp(0, 3_600) as u64
                        * 1000,
                ),
                range,
                hit_frames: Vec::new(),
                effect_frames: Vec::new(),
                warning_frames: Vec::new(),
                ball_frames: Vec::new(),
                effect_delay: Duration::from_millis(
                    integer_property(&info, "effectAfter")
                        .unwrap_or(0)
                        .clamp(0, 60_000) as u64,
                ),
                projectile_speed: (17
                    - integer_property(&info, "bulletSpeed")
                        .unwrap_or(100)
                        .clamp(20, 300)
                        / 10) as i8,
                origin: (f64::from(origin.0), f64::from(origin.1)),
                extra_effects: Vec::new(),
            },
            visual_assets,
        ));
    }
    Ok(attacks)
}

fn player_mob_status_visual(entry: &openstory_protocol::MobStatusEntry) -> Option<(i32, Option<(openstory_protocol::MobStatusMaskGroup, u32)>)> {
    if entry.group == openstory_protocol::MobStatusMaskGroup::Second
        && entry.flag == 0x200
        && matches!(entry.skill_id, 1_211_003 | 1_211_004)
    {
        // Cosmic sends fire charge burn as POISON with the charge as its source.
        // Flame Gear has an authored looping fire effect attached to monsters.
        return Some((12_111_005, Some((entry.group, entry.flag))));
    }
    let source = entry.skill_id as u32;
    let mob_skill = (100..=255).contains(&(source & 0xffff))
        && (1..=255).contains(&(source >> 16));
    if !mob_skill && entry.group == openstory_protocol::MobStatusMaskGroup::Second && entry.flag == 0x200
        && !(10_000..=99_999_999).contains(&entry.skill_id)
    {
        return Some((2_101_005, Some((entry.group, entry.flag))));
    }
    (!mob_skill && (10_000..=99_999_999).contains(&entry.skill_id))
        .then_some((entry.skill_id, Some((entry.group, entry.flag))))
}

fn append_player_mob_status_impact(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    cache: &mut MapArtCache,
) -> Result<Option<(Vec<ProjectileFrameAsset>, i8, bool)>, String> {
    let path = format!("{:03}.img/skill/{skill_id:07}/mob", skill_id / 10_000);
    let Some(node) = archive.root().resolve(&path).map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    let pos = integer_property(&node, "pos").unwrap_or(0).clamp(-128, 127) as i8;
    let repeat = integer_property(&node, "repeat").unwrap_or(0) != 0;
    let frames = append_summon_frames_from_node(sprites, &node, &format!("skill:{path}"), cache)?;
    Ok((!frames.is_empty()).then_some((frames, pos, repeat)))
}

impl ClientApp {
    fn show_doom_mob_visual(&mut self, object_id: i32, entries: &[openstory_protocol::MobStatusEntry]) {
        if !entries.iter().any(|entry| entry.group == openstory_protocol::MobStatusMaskGroup::Second && entry.flag == 0x10000) {
            return;
        }
        if self.doom_mob_visual_cache.is_none() {
            let result = (|| -> Result<_, String> {
                let mut sprites = Vec::new();
                let (frames, no_flip, faces_right, traits, _) = append_mob_animations(
                    &mut sprites, &self.mob_archive, 100_101, &mut self.remote_art_cache,
                )?;
                let draws = self.upload_dynamic_sprites(sprites)?;
                Ok((Arc::new(mob_frames_runtime(frames, &draws)), no_flip, faces_right, traits))
            })();
            match result {
                Ok(visual) => self.doom_mob_visual_cache = Some(visual),
                Err(error) => { eprintln!("OpenStory: could not load Doom monster appearance: {error}"); return; }
            }
        }
        if let Some(mob) = self.map_scene.as_mut().and_then(|scene| scene.mobs.get_mut(&object_id)) {
            if let Some((frames, no_flip, faces_right, traits)) = &self.doom_mob_visual_cache {
                mob.doom_animations = Some((Arc::clone(frames), *no_flip, *faces_right));
                mob.combat.doom_traits = Some(*traits);
            }
        }
    }

    fn show_player_mob_status_impacts(
        &mut self,
        object_id: i32,
        entries: &[openstory_protocol::MobStatusEntry],
        include_impacts: bool,
    ) {
        let mut seen = HashSet::new();
        for (skill_id, status) in entries.iter().filter_map(player_mob_status_visual) {
            if !seen.insert((skill_id, status)) { continue; }
            let result = self.load_player_mob_visual(skill_id).and_then(|visual| {
                if visual.is_none()
                    && status == Some((openstory_protocol::MobStatusMaskGroup::Second, 0x200))
                {
                    // Some poison sources (such as the demons) have no mob artwork.
                    // Use Poison Breath's shared poison animation in that case.
                    self.load_player_mob_visual(2_101_005)
                } else {
                    Ok(visual)
                }
            });
            match result {
                Ok(visual) => {
                    if let Some((frames, pos, repeat)) = visual
                        && (include_impacts || repeat)
                        && let Some(scene) = self.map_scene.as_mut()
                    {
                        scene.show_mob_skill_visual(object_id, frames, pos, if repeat { status } else { None });
                    }
                }
                Err(error) => eprintln!("OpenStory: could not load skill {skill_id} monster effect: {error}"),
            }
        }
    }

    fn load_player_mob_visual(
        &mut self,
        skill_id: i32,
    ) -> Result<Option<(Vec<ProjectileFrameRuntime>, i8, bool)>, String> {
        if let Some(cached) = self.player_mob_visual_cache.get(&skill_id) {
            return Ok(cached.clone());
        }
        let mut sprites = Vec::new();
        let assets = append_player_mob_status_impact(
            &mut sprites, &self.skill_archive, skill_id, &mut self.remote_art_cache,
        )?;
        let visual = if let Some((frames, pos, repeat)) = assets {
            let draws = self.upload_dynamic_sprites(sprites)?;
            Some((projectile_frames_runtime(frames, &draws), pos, repeat))
        } else {
            None
        };
        if self.player_mob_visual_cache.len() >= 64 {
            self.player_mob_visual_cache.clear();
        }
        self.player_mob_visual_cache.insert(skill_id, visual.clone());
        Ok(visual)
    }

    fn show_mob_skill_cast(&mut self, object_id: i32, skill: u8, level: u8) {
        self.show_mob_skill_asset(object_id, skill, level, "effect", None);
    }

    fn show_mob_skill_asset(
        &mut self,
        object_id: i32,
        skill: u8,
        level: u8,
        kind: &str,
        status: Option<(openstory_protocol::MobStatusMaskGroup, u32)>,
    ) {
        let key = (skill, level, kind == "mob");
        let result = if let Some(cached) = self.mob_skill_visual_cache.get(&key) {
            Ok(cached.clone())
        } else {
            (|| -> Result<_, String> {
                let path = format!("MobSkill.img/{skill}/level/{level}/{kind}");
                let Some(node) = self
                    .skill_archive
                    .root()
                    .resolve(&path)
                    .map_err(|error| error.to_string())?
                else {
                    return Ok(None);
                };
                let pos = integer_property(&node, "pos").unwrap_or(0) as i8;
                let mut sprites = Vec::new();
                let frames = append_summon_frames_from_node(
                    &mut sprites,
                    &node,
                    &format!("mob-skill:{path}"),
                    &mut self.remote_art_cache,
                )?;
                if frames.is_empty() {
                    return Ok(None);
                }
                let draws = self.upload_dynamic_sprites(sprites)?;
                Ok(Some((projectile_frames_runtime(frames, &draws), pos)))
            })()
        };
        if let Ok(visual) = &result {
            self.mob_skill_visual_cache.insert(key, visual.clone());
        }
        match result {
            Ok(Some((frames, pos))) => {
                if let Some(scene) = self.map_scene.as_mut() {
                    scene.show_mob_skill_visual(object_id, frames, pos, status);
                    if kind == "effect"
                        && let Some(mob) = scene.mobs.get_mut(&object_id)
                    {
                        let delay = mob
                            .combat
                            .skill_delays
                            .get(&(skill, level))
                            .copied()
                            .unwrap_or_default();
                        if let Some(effect) = mob.hit_effects.last_mut() {
                            effect.remaining = delay;
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                eprintln!("OpenStory: could not load monster skill {skill}/{level}/{kind}: {error}")
            }
        }
    }
}

fn mob_motion_for_movement(
    mob: &MapMobRuntime,
    movement: &openstory_protocol::MapMobMovement,
) -> Option<MobMotion> {
    if movement.skill_id != 0 {
        return mob
            .skill_actions
            .get(&(movement.skill_id, movement.skill_level))
            .map(|(slot, _)| MobMotion::Skill(*slot))
            .or_else(|| mob_motion_for_action(movement.action));
    }
    // Some legacy servers echo the packed activity rather than shifting it.
    let action = if movement.action >= 48 {
        movement.action >> 1
    } else {
        movement.action
    };
    mob_motion_for_action(action)
}

fn load_mob_skill_delays(archive: &NxArchive, mob_id: i32) -> HashMap<(u8, u8), Duration> {
    let mut delays = HashMap::new();
    let Ok((_, _, Some(info))) = resolve_mob_source(archive, mob_id) else {
        return delays;
    };
    if let Some(skills) = info.child("skill").ok().flatten() {
        for entry in numeric_children(&skills).unwrap_or_default() {
            if let (Some(skill), Some(level)) = (
                integer_property(&entry, "skill").and_then(|id| u8::try_from(id).ok()),
                integer_property(&entry, "level").and_then(|id| u8::try_from(id).ok()),
            ) {
                delays.insert(
                    (skill, level),
                    Duration::from_millis(
                        integer_property(&entry, "effectAfter")
                            .unwrap_or(0)
                            .clamp(0, 60_000) as u64,
                    ),
                );
            }
        }
    }
    delays
}

impl MapSceneRuntime {
    fn prepare_mob_attack_visuals(&mut self) {
        let target = (self.player.x, self.player.y - 24.0);
        let mut projectiles = Vec::new();
        let mut warnings = Vec::new();
        let mut extra_effects = Vec::new();
        for mob in self.mobs.values_mut() {
            if !std::mem::take(&mut mob.combat.attack_visuals_pending)
                || (mob.dying && !mob.combat.self_destructing)
            {
                continue;
            }
            let Some((index, remaining, x, y, facing)) = mob.combat.pending_attack.as_mut() else {
                continue;
            };
            let Some(attack) = mob.combat.attacks.get(index) else {
                continue;
            };
            for extra in &attack.extra_effects {
                extra_effects.push((
                    *x + extra.offset.0 * if *facing { -1.0 } else { 1.0 },
                    *y + extra.offset.1,
                    extra.frames.clone(),
                    extra.delay,
                ));
            }
            if !attack.effect_frames.is_empty()
                && make_room_for_mob_effect(&mut mob.hit_effects, false)
            {
                mob.hit_effects.push(MapMobHitEffect {
                    z: 1,
                    flip_x: *facing,
                    anchor_x: 0.0,
                    anchor_y: 0.0,
                    frames: attack.effect_frames.clone(),
                    frame_index: 0,
                    elapsed: Duration::ZERO,
                    status: None,
                    remaining: attack.effect_delay,
                });
            }
            if !attack.warning_frames.is_empty() {
                let cells: Vec<_> = if let MobAttackRange::Areas { count, .. } = attack.range {
                    (0..count)
                        .filter(|index| mob.combat.attack_option & (1 << index) != 0)
                        .map(|index| attack.range.area(index))
                        .collect()
                } else {
                    vec![attack.range]
                };
                for cell in cells {
                    let (center_x, center_y) = match cell {
                        MobAttackRange::Rect(l, _, r, b) => ((l + r) * 0.5, b),
                        MobAttackRange::Circle(x, y, _) => (x, y),
                        MobAttackRange::Areas { .. } => {
                            unreachable!("area cells resolve to rectangles")
                        }
                    };
                    warnings.push((
                        *x + center_x * if *facing { -1.0 } else { 1.0 },
                        *y + center_y,
                        attack.warning_frames.clone(),
                    ));
                }
            }
            if !attack.ball_frames.is_empty() {
                let target = mob.combat.projectile_aim.unwrap_or(target);
                let source_x = *x + attack.origin.0 * if *facing { -1.0 } else { 1.0 };
                let source_y = *y + attack.origin.1;
                // launch_projectile_from offsets the character hand by 30/-26;
                // compensate so mob projectiles use the authored spawn point.
                let anchor_x = source_x + if target.0 < source_x { 30.0 } else { -30.0 };
                let flight =
                    projectile_flight_duration(anchor_x, target.0, attack.projectile_speed);
                *remaining = remaining.saturating_add(flight);
                projectiles.push((
                    attack.ball_frames.clone(),
                    anchor_x,
                    source_y + 26.0,
                    target,
                    attack.projectile_speed,
                    attack.delay,
                ));
            }
        }
        for (frames, x, y, target, speed, delay) in projectiles {
            // Mob attack balls are authored facing left in NX.
            self.launch_projectile_from(frames, x, y, target.0, target.1, speed, delay, true);
        }
        for (x, y, frames) in warnings {
            self.show_point_skill_effect(x, y, frames);
        }
        for (x, y, frames, delay) in extra_effects {
            let previous = self.character_effects.len();
            self.show_point_skill_effect(x, y, frames);
            if self.character_effects.len() > previous {
                self.character_effects.last_mut().unwrap().remaining = delay;
            }
        }
    }
}

fn mob_disease_cancelled(skill: u16, first_mask: u64, second_mask: u64) -> bool {
    let flag = match skill {
        120 => 0x0008_0000_0000_0000,
        121 => 0x0010_0000_0000_0000,
        122 => 0x4000_0000_0000_0000,
        123 => 0x0002_0000_0000_0000,
        124 => 0x8000_0000_0000_0000,
        125 => 0x0004_0000_0000_0000,
        126 => return second_mask & STATUS_SLOW != 0 || first_mask & 0x0000_0800_0000_0000 != 0,
        128 => STATUS_SEDUCE,
        132 => 0x0000_0000_0008_0000,
        133 => STATUS_ZOMBIFY,
        _ => 0,
    };
    second_mask & flag != 0
}

impl MapMobRuntime {
    fn can_act(&self) -> bool {
        !self.dying
            && !self.combat.untargetable
            && self.combat.parent_object_id.is_none()
            && self.motion != MobMotion::Regen
    }
    fn can_target(&self) -> bool {
        self.can_act() && !self.traits.invincible
    }
    fn start_regen(&mut self) {
        if !self.traits.no_regen
            && self.combat.parent_object_id.is_none()
            && self.set_action_motion(MobMotion::Regen)
        {
            self.body.horizontal_speed = 0.0;
            self.body.vertical_speed = 0.0;
        }
    }
}

impl MapSceneRuntime {
    fn activate_linked_mobs(&mut self) {
        let present: HashSet<_> = self.mobs.keys().copied().collect();
        for mob in self.mobs.values_mut() {
            if mob
                .combat
                .parent_object_id
                .is_some_and(|id| !present.contains(&id))
            {
                mob.combat.parent_object_id = None;
                mob.start_regen();
            }
        }
    }
}

impl ClientApp {
    fn show_mob_status_visuals(
        &mut self,
        object_id: i32,
        entries: &[openstory_protocol::MobStatusEntry],
    ) {
        let mut seen = HashSet::new();
        for entry in entries {
            let skill = entry.skill_id as u16;
            let level = (entry.skill_id as u32 >> 16) as u16;
            if (100..=255).contains(&skill)
                && (1..=255).contains(&level)
                && seen.insert((skill, level, entry.group, entry.flag))
            {
                self.show_mob_skill_asset(
                    object_id,
                    skill as u8,
                    level as u8,
                    "mob",
                    Some((entry.group, entry.flag)),
                );
            }
        }
    }
}
