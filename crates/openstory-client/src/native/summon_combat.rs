// Summon attack parameters come from the same NX animation used for rendering.
#[derive(Clone, Copy, Debug)]
struct SummonAttackSpec {
    skill_id: i32,
    bounds: Option<[f64; 4]>,
    radius: Option<f64>,
    target_count: usize,
    hit_delay: Duration,
    power: i64,
    magic: bool,
    mastery: i64,
    element: Option<u8>,
}

fn summon_attack_spec(archive: &NxArchive, skill_id: i32, level: i8) -> Option<SummonAttackSpec> {
    if level <= 0 {
        return None;
    }
    let path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    let skill = archive.root().resolve(&path).ok()??;
    let info = skill.resolve("summon/attack1/info").ok()??;
    let range = info.child("range").ok()??;
    let level = skill.resolve(&format!("level/{level}")).ok()??;
    let point = |name| match range.child(name).ok()??.value().ok()? {
        NodeValue::Vector { x, y } => Some((f64::from(x), f64::from(y))),
        _ => None,
    };
    let bounds = point("lt")
        .zip(point("rb"))
        .map(|((x1, y1), (x2, y2))| [x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2)]);
    let radius = integer_property(&range, "r")
        .filter(|r| *r > 0)
        .map(|r| r as f64);
    if bounds.is_none() && radius.is_none() {
        return None;
    }
    let physical = integer_property(&level, "pad").unwrap_or(0);
    let magic = integer_property(&level, "mad").unwrap_or(0);
    let (power, is_magic) = if physical > 0 {
        (physical, false)
    } else {
        (magic, true)
    };
    if power <= 0 {
        return None;
    }
    Some(SummonAttackSpec {
        skill_id,
        bounds,
        radius,
        target_count: integer_property(&info, "mobCount")
            .unwrap_or(1)
            .clamp(1, 15) as usize,
        hit_delay: Duration::from_millis(
            integer_property(&info, "attackAfter")
                .unwrap_or(0)
                .clamp(0, 30_000) as u64,
        ),
        power,
        magic: is_magic,
        mastery: integer_property(&level, "mastery").unwrap_or(0),
        element: string_property(&skill, "elemAttr").and_then(|value| value.bytes().next()),
    })
}

impl MapSceneRuntime {
    fn advance_owned_summon_attacks(
        &mut self,
        elapsed: Duration,
        owner_id: i32,
        character_level: u8,
        client_tick: i32,
        attack_stats: BasicAttackStats,
    ) -> Vec<Vec<u8>> {
        let mut ready = Vec::new();
        for (&object_id, summon) in &mut self.summons {
            summon.attack_cooldown = summon.attack_cooldown.saturating_sub(elapsed);
            if summon.owner_id == owner_id
                && summon.attacks
                && summon.attack_cooldown.is_zero()
                && !summon.attack_playing
                && !summon.attack_frames.is_empty()
                && let Some(spec) = summon.attack_spec
            {
                ready.push((object_id, summon.x, summon.y, spec));
            }
        }
        let mut packets = Vec::new();
        for (object_id, x, y, spec) in ready {
            let mut candidates = self
                .mobs
                .iter()
                .filter(|(_, mob)| mob.can_target())
                .filter_map(|(&id, mob)| {
                    let (left, top, right, bottom) = mob.current_bounds()?;
                    let dx = mob.x - x;
                    let dy = mob.y - y;
                    let in_range = if let Some(radius) = spec.radius {
                        dx * dx + dy * dy <= radius * radius
                    } else if let Some([l, r, t, b]) = spec.bounds {
                        let (l, r) = if dx >= 0.0 { (-r, -l) } else { (l, r) };
                        x + l <= right && x + r >= left && y + t <= bottom && y + b >= top
                    } else {
                        false
                    };
                    in_range.then_some((id, mob.combat_traits(), (mob.x, mob.y), dx * dx + dy * dy))
                })
                .collect::<Vec<_>>();
            candidates.sort_by(|a, b| a.3.total_cmp(&b.3).then_with(|| a.0.cmp(&b.0)));
            let Some(first) = candidates.first().copied() else {
                continue;
            };
            let right = first.2.0 >= x;
            if spec.radius.is_none() {
                candidates.retain(|candidate| (candidate.2.0 >= x) == right);
            } else if let Some([left, right, top, bottom]) = spec.bounds {
                candidates.retain(|candidate| {
                    candidate.2.0 >= first.2.0 + left
                        && candidate.2.0 <= first.2.0 + right
                        && candidate.2.1 >= first.2.1 + top
                        && candidate.2.1 <= first.2.1 + bottom
                });
            }
            candidates.truncate(spec.target_count);
            let mut stats = attack_stats;
            stats.is_skill = true;
            stats.critical = 0.0;
            stats.magic_damage = spec.magic;
            stats.fixed_damage = None;
            stats.element = spec.element;
            if matches!(spec.skill_id, 3_121_006 | 3_221_005 | 5_211_001 | 5_211_002)
                && let Some(basis) = stats.physical_basis
            {
                let primary = basis.dexterity.max(0) as f64 * 2.5;
                let secondary = basis.strength.max(0) as f64;
                let rate = spec.power as f64 / 100.0;
                stats.minimum_damage = (primary * 0.7 + secondary) * rate;
                stats.maximum_damage = (primary + secondary) * rate;
                stats.skill_damage_multiplier = 1.0;
            } else if spec.magic {
                stats.attack_type = openstory_protocol::AttackType::Magic;
                (stats.minimum_damage, stats.maximum_damage) = v83_spell_damage_range(
                    stats.magic_total, stats.total_intelligence, spec.power, spec.mastery,
                );
                stats.skill_damage_multiplier = 1.0;
            } else {
                stats.skill_damage_multiplier = spec.power as f64 / 100.0;
            }
            let mut report_targets = Vec::new();
            let mut visible_targets = Vec::new();
            for (id, mut mob, (mx, my), _) in candidates {
                if matches!(spec.skill_id, 3_121_006 | 3_221_005 | 5_211_001 | 5_211_002) {
                    mob.physical_defense = 0.0;
                    mob.magic_defense = 0.0;
                    mob.level = stats.level;
                }
                let (damage, _) = basic_attack_damage(self, stats, mob);
                report_targets.push(openstory_protocol::SummonAttackReportTarget {
                    object_id: id,
                    position: (rounded_i16(mx), rounded_i16(my)),
                    delay: spec.hit_delay.as_millis().min(i16::MAX as u128) as i16,
                    damage,
                });
                visible_targets.push(openstory_protocol::SummonAttackTarget {
                    object_id: id,
                    damage,
                });
            }
            let direction = if right { 1 } else { 0 };
            let Ok(packet) = openstory_protocol::summon_attack_packet(
                object_id,
                client_tick,
                direction,
                (rounded_i16(x), rounded_i16(y)),
                &report_targets,
            ) else {
                continue;
            };
            if let Some(summon) = self.summons.get_mut(&object_id) {
                let duration: Duration = summon.attack_frames.iter().map(|frame| frame.delay).sum();
                // The archive gives hit timing, but no interval between successive attacks.
                summon.attack_cooldown = duration.max(Duration::from_millis(1500));
            }
            self.apply_summon_attack(&openstory_protocol::SummonAttack {
                owner_id,
                summon_object_id: object_id,
                character_level,
                direction,
                targets: visible_targets,
            });
            packets.push(packet);
        }
        packets
    }
}

impl MapSceneRuntime {
    fn advance_owned_summon_follow(&mut self, updates: u8, owner_id: i32) -> Vec<Vec<u8>> {
        let mut packets = Vec::new();
        for _ in 0..updates {
            for (&object_id, summon) in &mut self.summons {
                if summon.owner_id != owner_id || summon.movement_type == 0 {
                    continue;
                }
                let target = (summon.skill_id == 5_211_002).then(|| {
                    self.mobs.values().filter(|mob| mob.can_target())
                        .filter_map(|mob| {
                            let dx = mob.x - summon.x;
                            let dy = mob.y - summon.y;
                            let distance = dx * dx + dy * dy;
                            (distance <= 400.0 * 400.0).then_some((distance, mob.x, mob.y - 40.0))
                        })
                        .min_by(|left, right| left.0.total_cmp(&right.0))
                }).flatten();
                let target_x = target.map_or(self.player.x + if self.facing_right { -40.0 } else { 40.0 }, |target| target.1);
                let target_y = target.map_or(self.player.y - if summon.movement_type == 3 { 55.0 } else { 0.0 }, |target| target.2);
                let dx = target_x - summon.x;
                let dy = target_y - summon.y;
                if !summon.attack_playing {
                    if matches!(summon.movement_type, 2 | 4) {
                        if dx.abs() > 180.0 || dy.abs() > 150.0 {
                            summon.x = target_x;
                            summon.y = target_y;
                        }
                    } else if matches!(summon.movement_type, 1 | 3) {
                        if dx.abs() > 35.0 {
                            summon.x += dx.clamp(-2.0, 2.0);
                        }
                        if dy.abs() > 20.0 {
                            summon.y += dy.clamp(-2.0, 2.0);
                        }
                    }
                    // Hovering summons should turn with their owner, even when
                    // they are already within the follow dead zone. Even
                    // stance bytes are flipped by the summon renderer.
                    summon.stance = if target.is_some() { u8::from(dx < 0.0) } else if self.facing_right { 0 } else { 1 };
                    summon.body.x = summon.x;
                    summon.body.y = summon.y;
                    summon.body.horizontal_speed = 0.0;
                    summon.body.vertical_speed = 0.0;
                    summon.body.foothold_id = self.player.foothold_id;
                }
                summon.movement_ticks = summon.movement_ticks.saturating_add(1);
                if summon.movement_ticks < 10 {
                    continue;
                }
                summon.movement_ticks = 0;
                let position = (rounded_i16(summon.x), rounded_i16(summon.y), summon.stance);
                if summon.last_sent_movement == Some(position) {
                    continue;
                }
                let previous = summon.last_sent_movement.unwrap_or(position);
                packets.push(openstory_protocol::move_summon(
                    object_id,
                    openstory_protocol::PlayerMovement {
                        x: position.0,
                        y: position.1,
                        last_x: previous.0,
                        last_y: previous.1,
                        foothold: summon.body.foothold_id,
                        stance: position.2,
                        duration: 80,
                    },
                ));
                summon.last_sent_movement = Some(position);
            }
        }
        packets
    }
}
