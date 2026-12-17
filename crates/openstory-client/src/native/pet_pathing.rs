const PET_LOOT_TARGET_RANGE: f64 = 400.0;
const PET_PICKUP_HORIZONTAL_RANGE: f64 = 30.0;
const PET_PICKUP_VERTICAL_RANGE: f64 = 25.0;
const PET_MOVEMENT_INTERVAL_TICKS: u8 = 10;

fn pet_loot_target_range(inventory: Option<&openstory_protocol::InventorySnapshot>) -> f64 {
    const WING_BOOTS_ID: i32 = 1_812_004;
    const BINOCULAR_ID: i32 = 1_812_005;

    if inventory.is_some_and(|inventory| {
        inventory
            .equipped()
            .any(|item| item.item_id == WING_BOOTS_ID)
            && inventory
                .equipped()
                .any(|item| item.item_id == BINOCULAR_ID)
    }) {
        PET_LOOT_TARGET_RANGE * 2.0
    } else {
        PET_LOOT_TARGET_RANGE
    }
}

fn pet_loot_target_in_range(player: (f64, f64), drop_x: f64, drop_y: f64, range: f64) -> bool {
    (drop_x - player.0).abs() + (drop_y - player.1).abs() < range
}

fn pet_loot_in_pickup_range(pet: (f64, f64), drop: (f64, f64)) -> bool {
    (drop.0 - pet.0).abs() <= PET_PICKUP_HORIZONTAL_RANGE
        && (drop.1 - pet.1).abs() <= PET_PICKUP_VERTICAL_RANGE
}

const PET_FOLLOW_LEASH: f64 = 150.0;
const PET_FOLLOW_VERTICAL_LEASH: f64 = 60.0;
const PET_LOOT_RECHECK_TICKS: u8 = 20;
const PET_LOOT_STALL_TICKS: u16 = 160;

#[derive(Clone, Copy, Debug, PartialEq)]
struct PetLanding {
    position: (f64, f64),
    foothold: u16,
}

impl PetLanding {
    fn for_drop(position: (f64, f64), tree: &FootholdTree) -> Option<Self> {
        let (foothold, y) = tree.find_below(position.0, position.1)?;
        (y - position.1 <= PET_PICKUP_VERTICAL_RANGE).then_some(Self {
            position: (position.0, y),
            foothold,
        })
    }

    fn can_walk_from(self, body: &PhysicsBody, tree: &FootholdTree) -> bool {
        body.on_ground
            && tree.can_walk_between(body.foothold_id, body.x, self.foothold, self.position.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PetLootTarget {
    object_id: i32,
    position: (f64, f64),
    landing: Option<PetLanding>,
}

#[derive(Clone, Copy)]
enum PetPath {
    Follow,
    Loot {
        target: PetLootTarget,
        best_distance: f64,
        stalled_ticks: u16,
    },
    Return {
        recheck_ticks: u8,
    },
}

struct LootPetSnapshot {
    failed_drops: HashSet<i32>,
    slot: u8,
    unique_id: i32,
    path_revision: u32,
    body: PhysicsBody,
    flying: bool,
    target_id: Option<i32>,
    available: bool,
}

struct PetLootDecision {
    slot: u8,
    unique_id: i32,
    path_revision: u32,
    target: PetLootTarget,
}

impl LootDropSnapshot {
    fn pet_loot_position(
        &self,
        owner: (f64, f64),
        target_range: f64,
        inventory_has_space: [bool; 5],
        filter: &PetLootFilterSnapshot,
        now: Instant,
    ) -> Option<(f64, f64)> {
        let (x, y) = self.settled_position?;
        (!self.picked_up
            && !filter.ignores(self)
            && drop_can_fit_inventory(self, inventory_has_space)
            && self.pet_pickup_attempt.is_none_or(|last| {
                now.saturating_duration_since(last) >= Duration::from_secs(2)
            })
            && pet_loot_target_in_range(owner, x, y, target_range))
        .then_some((x, y))
    }
}

fn search_pet_drops(
    owner: (f64, f64),
    target_range: f64,
    pets: &[LootPetSnapshot],
    footholds: Option<&FootholdTree>,
    drops: &[LootDropSnapshot],
    inventory_has_space: [bool; 5],
    filter: &PetLootFilterSnapshot,
    now: Instant,
) -> Vec<PetLootDecision> {
    let mut reserved: HashSet<_> = pets.iter().filter_map(|pet| pet.target_id).collect();
    let candidates: Vec<_> = drops
        .iter()
        .filter_map(|drop| {
            let position =
                drop.pet_loot_position(owner, target_range, inventory_has_space, filter, now)?;
            Some(PetLootTarget {
                object_id: drop.object_id,
                position,
                landing: footholds.and_then(|tree| PetLanding::for_drop(position, tree)),
            })
        })
        .collect();
    let mut idle: Vec<_> = pets.iter().filter(|pet| pet.available).collect();
    let mut decisions = Vec::with_capacity(idle.len());
    while !idle.is_empty() {
        let reserved_ids = &reserved;
        let best = idle
            .iter()
            .enumerate()
            .flat_map(|(index, pet)| {
                candidates.iter().filter_map(move |target| {
                    if reserved_ids.contains(&target.object_id)
                        || pet.failed_drops.contains(&target.object_id)
                    {
                        return None;
                    }
                    let cost = pet_loot_travel_cost(pet, target, footholds)?;
                    Some((index, *pet, *target, cost))
                })
            })
            .min_by(|left, right| {
                left.3
                    .total_cmp(&right.3)
                    .then_with(|| left.1.slot.cmp(&right.1.slot))
                    .then_with(|| left.2.object_id.cmp(&right.2.object_id))
            });
        let Some((index, pet, target, _)) = best else {
            break;
        };
        decisions.push(PetLootDecision {
            slot: pet.slot,
            unique_id: pet.unique_id,
            path_revision: pet.path_revision,
            target,
        });
        reserved.insert(target.object_id);
        idle.swap_remove(index);
    }
    decisions
}

fn pet_loot_travel_cost(
    pet: &LootPetSnapshot,
    target: &PetLootTarget,
    footholds: Option<&FootholdTree>,
) -> Option<f64> {
    let dx = (target.position.0 - pet.body.x).abs();
    let dy = (target.position.1 - pet.body.y).abs();
    if pet_loot_in_pickup_range((pet.body.x, pet.body.y), target.position) {
        return Some((dx + dy) * 0.01);
    }
    if pet.flying && footholds.is_some() {
        return Some(1.0 + dx + dy);
    }
    let (tree, landing) = (footholds?, target.landing?);
    // Account for the hop and landing time while still favoring nearby platforms.
    Some(if landing.can_walk_from(&pet.body, tree) {
        1.0 + dx
    } else {
        96.0 + (dx + dy) * 0.15
    })
}

impl MapPetRuntime {
    fn loot_target(&self) -> Option<PetLootTarget> {
        match self.path {
            PetPath::Loot { target, .. } => Some(target),
            _ => None,
        }
    }

    fn start_loot(&mut self, target: PetLootTarget) {
        self.path = PetPath::Loot {
            target,
            best_distance: f64::INFINITY,
            stalled_ticks: 0,
        };
    }

    fn finish_loot(&mut self, picked_up: bool) {
        self.path = PetPath::Return {
            recheck_ticks: if picked_up { PET_LOOT_RECHECK_TICKS } else { 0 },
        };
    }

    fn report_local_movement(&mut self, force: bool) -> Option<Vec<u8>> {
        self.movement_ticks = self.movement_ticks.saturating_add(1);
        if !force && self.movement_ticks < PET_MOVEMENT_INTERVAL_TICKS {
            return None;
        }
        self.movement_ticks = 0;
        let position = (
            rounded_i16(self.body.x),
            rounded_i16(self.body.y),
            self.body.foothold_id,
            self.stance,
        );
        if self.last_sent_movement == Some(position) {
            return None;
        }
        self.last_sent_movement = Some(position);
        Some(openstory_protocol::move_pet(
            self.unique_id,
            openstory_protocol::PlayerMovement {
                x: position.0,
                y: position.1,
                last_x: rounded_i16(self.body.previous_x),
                last_y: rounded_i16(self.body.previous_y),
                foothold: position.2,
                stance: position.3,
                duration: 80,
            },
        ))
    }

    fn teleport_to(
        &mut self,
        position: (f64, f64),
        foothold: u16,
        on_ground: bool,
        tree: Option<&FootholdTree>,
    ) {
        self.set_position(position.0, position.1);
        self.body.horizontal_speed = 0.0;
        self.body.vertical_speed = 0.0;
        self.body.horizontal_force = 0.0;
        self.body.vertical_force = 0.0;
        self.body.foothold_id = foothold;
        self.body.foothold_layer = tree
            .and_then(|tree| tree.get(foothold))
            .map_or(0, |floor| floor.layer);
        self.body.on_ground = on_ground;
        self.body.jump_down_enabled = false;
        self.body.mode = PhysicsMode::Normal;
        self.body.flags.no_gravity = false;
    }

    fn jump_teleport(&mut self, landing: PetLanding, tree: &FootholdTree) -> (f64, f64) {
        let dx = landing.position.0 - self.body.x;
        let flipped = if dx == 0.0 { self.stance & 1 != 0 } else { dx > 0.0 };
        self.teleport_to(landing.position, landing.foothold, true, Some(tree));
        self.path_revision = self.path_revision.wrapping_add(1);
        self.movement_ticks = PET_MOVEMENT_INTERVAL_TICKS;
        self.body.vertical_speed = -1.5;
        self.set_local_motion(2, flipped);
        self.step_pet_physics(tree);
        landing.position
    }

    fn step_pet_physics(&mut self, tree: &FootholdTree) {
        PhysicsEngine.move_body(tree, &mut self.body);
        self.x = self.body.x;
        self.y = self.body.y;
        if self.body.mode == PhysicsMode::Normal && !self.body.on_ground {
            self.set_local_motion(2, self.stance & 1 != 0);
        }
    }

    fn follow_local(
        &mut self,
        owner: &PhysicsBody,
        owner_is_climbing: bool,
        loot_range: f64,
        tree: Option<&FootholdTree>,
    ) -> Option<(f64, f64)> {
        let owner_position = (owner.x, owner.y);
        let was_climbing = self.owner_was_climbing;
        self.owner_was_climbing = owner_is_climbing;

        if owner_is_climbing {
            if !was_climbing {
                self.path_revision = self.path_revision.wrapping_add(1);
            }
            self.path = PetPath::Follow;
            self.teleport_to(owner_position, owner.foothold_id, false, tree);
            self.body.flags.no_gravity = true;
            self.set_local_motion(6, self.stance & 1 != 0);
            return None;
        }
        if was_climbing {
            self.body.horizontal_speed = owner.horizontal_speed;
            self.body.vertical_speed = owner.vertical_speed;
            self.body.on_ground = owner.on_ground;
            self.set_local_motion(2, self.stance & 1 != 0);
        }

        if !self.command_remaining.is_zero() {
            if self.loot_target().is_some() {
                self.finish_loot(false);
            }
            return None;
        }

        let owner_dx = owner.x - self.body.x;
        let owner_dy = owner.y - self.body.y;
        let excursion = !matches!(self.path, PetPath::Follow);
        let leash = if excursion && (tree.is_some() || self.loot_target().is_some()) {
            loot_range + PET_PICKUP_HORIZONTAL_RANGE
        } else {
            PET_FOLLOW_LEASH
        };
        let vertical_leash = if tree.is_none() && !excursion {
            PET_FOLLOW_VERTICAL_LEASH
        } else {
            leash
        };
        let flying = self.state() == 5;
        if owner_dx.hypot(owner_dy) > leash || owner_dy.abs() > vertical_leash {
            self.path = PetPath::Follow;
            self.teleport_to(owner_position, owner.foothold_id, owner.on_ground, tree);
            self.path_revision = self.path_revision.wrapping_add(1);
            self.movement_ticks = PET_MOVEMENT_INTERVAL_TICKS;
            self.set_local_motion(if flying { 5 } else { 1 }, self.stance & 1 != 0);
            return Some(owner_position);
        }
        let target = self.loot_target();
        let mut hold = false;
        let mut destination = owner_position;
        let mut landing = None;
        if let Some(target) = target {
            destination = target.position;
            landing = target.landing;
            hold = pet_loot_in_pickup_range((self.body.x, self.body.y), destination);
        } else if let PetPath::Return { recheck_ticks } = &mut self.path {
            hold = *recheck_ticks > 0;
            *recheck_ticks = recheck_ticks.saturating_sub(1);
        }

        if target.is_none() && !hold && owner.on_ground {
            landing = tree
                .and_then(|tree| tree.get(owner.foothold_id))
                .and_then(|floor| floor.ground_y(owner.x))
                .map(|y| PetLanding {
                    position: (owner.x, y),
                    foothold: owner.foothold_id,
                });
        }

        // An airborne pet finishes its jump before choosing another takeoff.
        if !hold && !flying && self.body.on_ground
            && let (Some(tree), Some(landing)) = (tree, landing)
            && !landing.can_walk_from(&self.body, tree)
        {
            if target.is_none() {
                self.path = PetPath::Follow;
            }
            return Some(self.jump_teleport(landing, tree));
        }

        if target.is_none()
            && !hold
            && owner_dx.abs() <= 50.0
            && owner_dy.abs() <= PET_FOLLOW_VERTICAL_LEASH
            && (flying || self.body.on_ground)
        {
            self.path = PetPath::Follow;
        }

        let dx = destination.0 - self.body.x;
        let dy = destination.1 - self.body.y;
        if let PetPath::Loot { target, best_distance, stalled_ticks } = &mut self.path {
            if hold || !flying && !self.body.on_ground {
                *stalled_ticks = 0;
            } else {
                let distance = if flying { dx.hypot(dy) } else { dx.abs() };
                if distance + 4.0 < *best_distance {
                    *best_distance = distance;
                    *stalled_ticks = 0;
                } else {
                    *stalled_ticks += 1;
                }
            }
            if *stalled_ticks >= PET_LOOT_STALL_TICKS {
                if let (Some(tree), Some(landing)) = (tree, target.landing)
                    && !flying
                {
                    *best_distance = f64::INFINITY;
                    *stalled_ticks = 0;
                    return Some(self.jump_teleport(landing, tree));
                }
                self.failed_loot_drops.insert(target.object_id);
                self.finish_loot(false);
                hold = true;
            }
        }

        let was_walking = self.state() == 0 && self.body.horizontal_speed.abs() >= 0.1;
        let deadzone = if target.is_some() { 8.0 } else if was_walking { 30.0 } else { 50.0 };
        self.body.horizontal_force = if !hold && dx.abs() > deadzone {
            dx.signum() * if flying { 0.2 } else { 0.35 }
        } else {
            0.0
        };
        self.body.vertical_force = if flying && !hold && dy.abs() > deadzone {
            dy.signum() * 0.2
        } else {
            0.0
        };
        self.body.flags.no_gravity = false;
        self.body.flags.turn_at_edges = !flying && self.body.on_ground;
        self.body.mode = if flying { PhysicsMode::Flying } else { PhysicsMode::Normal };

        let flipped = if self.body.horizontal_force == 0.0 {
            self.stance & 1 != 0
        } else {
            dx > 0.0
        };
        let stance = if flying {
            5
        } else if !self.body.on_ground {
            2
        } else if self.body.horizontal_force != 0.0 || was_walking {
            0
        } else {
            1
        };
        self.set_local_motion(stance, flipped);
        if let Some(tree) = tree {
            self.step_pet_physics(tree);
        }
        None
    }
}

impl MapDropRuntime {
    fn loot_snapshot(&self, object_id: i32) -> LootDropSnapshot {
        LootDropSnapshot {
            object_id,
            item_id: self.item_id,
            required_level: self.required_level,
            meso: self.meso,
            pet_pickup_blocked: self.pet_pickup_blocked,
            x: self.x,
            y: self.y,
            picked_up: matches!(self.motion, DropMotion::PickedUp { .. }),
            settled_position: matches!(self.motion, DropMotion::Floating { .. })
                .then_some((self.destination_x, self.destination_y)),
            pickup_attempt: self.pickup_attempt,
            pet_pickup_attempt: self.pet_pickup_attempt,
        }
    }
}

#[cfg(test)]
mod pet_pathing_tests {
    use super::*;

    pub(super) fn test_pet() -> MapPetRuntime {
        MapPetRuntime {
            owner_id: 1,
            slot: 0,
            item_id: 5_000_000,
            unique_id: 1,
            name: String::new(),
            name_label: None,
            x: 0.0,
            y: 0.0,
            body: grounded_body(0.0, 0.0, 1),
            path: PetPath::Follow,
            path_revision: 0,
            failed_loot_drops: HashSet::new(),
            owner_was_climbing: false,
            movement_ticks: 0,
            last_sent_movement: None,
            stance: 2,
            animations: HashMap::new(),
            equipment_animations: PetEquipmentAnimations::default(),
            frame_index: 0,
            elapsed: Duration::ZERO,
            command_remaining: Duration::ZERO,
            interaction: None,
            speech_bubble_remaining: None,
        }
    }

    fn grounded_body(x: f64, y: f64, foothold: u16) -> PhysicsBody {
        let mut body = PhysicsBody::new(x, y);
        body.on_ground = true;
        body.foothold_id = foothold;
        body
    }

    fn snapshot(pet: &MapPetRuntime) -> LootPetSnapshot {
        let target_id = pet.loot_target().map(|target| target.object_id);
        LootPetSnapshot {
            failed_drops: pet.failed_loot_drops.clone(),
            slot: pet.slot,
            unique_id: pet.unique_id,
            path_revision: pet.path_revision,
            body: pet.body.clone(),
            flying: pet.state() == 5,
            target_id,
            available: target_id.is_none(),
        }
    }

    fn floor(id: u16, previous: u16, next: u16, endpoints: [(i16, i16); 2]) -> Foothold {
        let [(x1, y1), (x2, y2)] = endpoints;
        Foothold { id, previous, next, layer: 0, x1, y1, x2, y2 }
    }

    pub(super) fn test_terrain() -> FootholdTree {
        FootholdTree::new(vec![
            floor(1, 0, 2, [(-80, 0), (80, 0)]),
            floor(2, 1, 3, [(80, 0), (125, -25)]),
            floor(3, 2, 0, [(125, -25), (245, -25)]),
            floor(4, 0, 0, [(100, -160), (245, -160)]),
        ]).unwrap()
    }

    fn drop(object_id: i32, x: f64, y: f64) -> LootDropSnapshot {
        LootDropSnapshot {
            object_id,
            item_id: 4_000_000,
            required_level: None,
            meso: false,
            pet_pickup_blocked: false,
            x,
            y,
            picked_up: false,
            settled_position: Some((x, y)),
            pickup_attempt: None,
            pet_pickup_attempt: None,
        }
    }

    fn target(drop: LootDropSnapshot, tree: &FootholdTree) -> PetLootTarget {
        let position = drop.settled_position.unwrap();
        PetLootTarget {
            object_id: drop.object_id,
            position,
            landing: PetLanding::for_drop(position, tree),
        }
    }

    #[test]
    fn gear_extends_the_owner_radius_for_settled_drops() {
        use openstory_protocol::{InventoryItem, InventorySnapshot, InventoryType};

        let inventory = |items: &[i32]| InventorySnapshot {
            items: items.iter().enumerate().map(|(slot, &item_id)| InventoryItem {
                inventory_type: InventoryType::Equipped,
                slot: 126 + slot as u16,
                item_id,
                ..Default::default()
            }).collect(),
            ..Default::default()
        };
        let normal_range = pet_loot_target_range(Some(&inventory(&[1_812_004])));
        let extended_range = pet_loot_target_range(Some(&inventory(&[1_812_004, 1_812_005])));
        let mut far = drop(1, 779.0, -9.0);
        // The animated position does not change the leash calculation.
        far.x = 10.0;
        assert_eq!(normal_range, 400.0);
        assert_eq!(extended_range, 800.0);
        let eligible = |range| far.pet_loot_position(
            (0.0, 0.0), range, [true; 5], &PetLootFilterSnapshot::default(), Instant::now(),
        );
        assert_eq!(eligible(normal_range), None);
        assert_eq!(eligible(extended_range), Some((779.0, -9.0)));
        assert!(!pet_loot_target_in_range((0.0, 0.0), 800.0, 0.0, extended_range));
    }

    #[test]
    fn assignments_reserve_active_drops_and_match_nearby_pets_first() {
        let tree = test_terrain();
        let mut first = test_pet();
        let mut second = test_pet();
        second.slot = 1;
        second.unique_id = 2;
        second.body = grounded_body(160.0, -160.0, 4);
        let ground_drop = drop(1, 55.0, -4.0);
        let upper_drop = drop(2, 160.0, -164.0);
        let mut falling = drop(3, 0.0, 0.0);
        falling.settled_position = None;
        let unsupported = drop(4, 0.0, -85.0);
        let search = |pets: &[LootPetSnapshot]| search_pet_drops(
            (0.0, 0.0), PET_LOOT_TARGET_RANGE, pets, Some(&tree),
            &[ground_drop, upper_drop, falling, unsupported],
            [true; 5], &PetLootFilterSnapshot::default(), Instant::now(),
        );
        let decisions = search(&[snapshot(&first), snapshot(&second)]);
        assert_eq!(decisions.len(), 2);
        assert_eq!((decisions[0].slot, decisions[0].target.object_id), (1, 2));
        assert_eq!((decisions[1].slot, decisions[1].target.object_id), (0, 1));

        first.start_loot(target(ground_drop, &tree));
        second.failed_loot_drops.insert(2);
        assert!(search(&[snapshot(&first), snapshot(&second)]).is_empty());
    }

    #[test]
    fn pets_walk_connected_slopes_and_jump_to_a_disconnected_owner() {
        let tree = test_terrain();
        let mut pet = test_pet();
        let owner = grounded_body(0.0, 0.0, 1);
        pet.start_loot(target(drop(1, 210.0, -29.0), &tree));
        for _ in 0..160 {
            assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), None);
        }
        assert_eq!(pet.body.foothold_id, 3);
        assert!(pet_loot_in_pickup_range((pet.x, pet.y), (210.0, -29.0)));

        pet.finish_loot(false);
        for _ in 0..160 {
            assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), None);
        }
        assert_eq!(pet.body.foothold_id, 1);
        assert!(pet.x <= 50.0);
        assert!(matches!(pet.path, PetPath::Follow));

        let disconnected = FootholdTree::new(vec![
            floor(1, 0, 0, [(-80, 0), (80, 0)]),
            floor(2, 0, 0, [(-80, -42), (80, -42)]),
        ]).unwrap();
        let owner_above = grounded_body(0.0, -42.0, 2);
        assert_eq!(
            pet.follow_local(&owner_above, false, 400.0, Some(&disconnected)),
            Some((0.0, -42.0)),
        );
        assert_eq!(pet.state(), 2);
        assert_eq!(pet.body.foothold_id, 2);
    }

    #[test]
    fn pet_hops_to_loot_then_waits_for_the_next_assignment() {
        let tree = test_terrain();
        let owner = grounded_body(0.0, 0.0, 1);
        let mut pet = test_pet();
        pet.start_loot(target(drop(1, 135.0, -164.0), &tree));
        assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), Some((135.0, -160.0)));
        assert_eq!(pet.state(), 2);
        for _ in 0..30 {
            assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), None);
        }
        assert!(pet.body.on_ground);
        assert_eq!(pet.body.foothold_id, 4);
        pet.finish_loot(true);
        for _ in 0..PET_LOOT_RECHECK_TICKS {
            assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), None);
        }

        pet.start_loot(target(drop(2, 178.0, -164.0), &tree));
        for _ in 0..80 {
            assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), None);
        }
        assert!(pet.x > 150.0);
        pet.finish_loot(false);
        assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), Some((0.0, 0.0)));
    }

    #[test]
    fn ladder_follow_releases_loot_and_carries_exit_momentum() {
        let tree = test_terrain();
        let mut pet = test_pet();
        pet.start_loot(target(drop(1, 135.0, -164.0), &tree));
        let mut owner = grounded_body(12.0, -32.0, 1);
        owner.on_ground = false;
        assert_eq!(pet.follow_local(&owner, true, 400.0, Some(&tree)), None);
        assert!(pet.loot_target().is_none());
        assert_eq!((pet.x, pet.y, pet.state()), (12.0, -32.0, 6));

        owner.horizontal_speed = 2.0;
        owner.vertical_speed = -3.0;
        assert_eq!(pet.follow_local(&owner, false, 400.0, Some(&tree)), None);
        assert!(pet.x > 12.0 && pet.y < -32.0);
        assert_eq!(pet.state(), 2);
    }
}
