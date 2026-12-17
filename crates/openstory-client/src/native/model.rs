#[derive(Default)]
struct GameplayInput {
    last_horizontal_tap: Option<(i32, Instant)>,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    pickup: bool,
    pickup_cooldown_ticks: u8,
    suppress_up_until_release: bool,
    sit: bool,
    jump_buffer: u8,
    jump_down_ticks: u8,
    held_bindings: HashMap<PhysicalKey, openstory_protocol::KeyBinding>,
    charged_skill: Option<(i32, Instant)>,
    released_skill_charge: Option<(i32, i32)>,
    chakra: Option<ChakraRecovery>,
}

struct ChakraRecovery {
    level: u8,
    remaining: Duration,
    origin: (f64, f64),
}

#[derive(Debug, PartialEq, Eq)]
enum ChakraProgress { Recovering, Complete, Interrupted }

impl ChakraRecovery {
    fn interrupted(&self, position: (f64, f64), movement: bool, incapacitated: bool) -> bool {
        movement || incapacitated || (position.0 - self.origin.0).abs() > 0.5
            || (position.1 - self.origin.1).abs() > 0.5
    }

    fn advance(&mut self, elapsed: Duration, position: (f64, f64), movement: bool, incapacitated: bool) -> ChakraProgress {
        if self.interrupted(position, movement, incapacitated) {
            return ChakraProgress::Interrupted;
        }
        self.remaining = self.remaining.saturating_sub(elapsed);
        if self.remaining.is_zero() { ChakraProgress::Complete } else { ChakraProgress::Recovering }
    }
}

impl GameplayInput {
    fn horizontal_double_tap(&mut self, direction: i32, now: Instant) -> bool {
        let held = if direction == 200 {
            self.left
        } else {
            self.right
        };
        if held {
            return false;
        }
        let double = self.last_horizontal_tap.is_some_and(|(previous, time)| {
            previous == direction
                && now.saturating_duration_since(time) <= Duration::from_millis(250)
        });
        self.last_horizontal_tap = if double { None } else { Some((direction, now)) };
        double
    }
}

#[cfg(test)]
mod dash_input_tests {
    use super::*;

    #[test]
    fn double_tap_requires_same_direction_release_and_short_interval() {
        let mut input = GameplayInput::default();
        let now = Instant::now();
        assert!(!input.horizontal_double_tap(200, now));
        input.left = true;
        assert!(!input.horizontal_double_tap(200, now + Duration::from_millis(50)));
        input.left = false;
        assert!(input.horizontal_double_tap(200, now + Duration::from_millis(100)));
        assert!(!input.horizontal_double_tap(201, now + Duration::from_millis(200)));
        assert!(!input.horizontal_double_tap(200, now + Duration::from_millis(250)));
        assert!(!input.horizontal_double_tap(200, now + Duration::from_millis(501)));
        assert!(input.horizontal_double_tap(200, now + Duration::from_millis(600)));
    }
}

struct ScrollingNoticeState {
    texture: GpuTexture,
    width: f32,
    x: f32,
}

struct ServerNoticePopup {
    message: String,
    page: usize,
    page_count: usize,
    texture: GpuTexture,
    panel: SpriteRect,
    button: SpriteRect,
}

struct EventListEntry {
    event: openstory_protocol::ServerEventInfo,
    peak_duration: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RpsGamePhase {
    Waiting,
    Selecting,
    Result,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RpsGameButton {
    Start,
    Rock,
    Paper,
    Scissor,
    Continue,
    Retry,
    Exit,
}

struct RpsGameRuntime {
    phase: RpsGamePhase,
    player_choice: Option<i8>,
    opponent_choice: Option<i8>,
    result: Option<i8>,
    wins: i16,
    hovered: Option<RpsGameButton>,
    texture: Option<GpuTexture>,
}

impl RpsGameRuntime {
    fn new() -> Self {
        Self {
            phase: RpsGamePhase::Waiting,
            player_choice: None,
            opponent_choice: None,
            result: None,
            wins: 0,
            hovered: None,
            texture: None,
        }
    }
}

struct AvatarMegaphoneUi {
    animation: MapleTvAnimation,
    text_texture: GpuTexture,
    avatar_draws: Vec<(usize, SpriteRect)>,
    expires_at: Instant,
}

struct MonsterCarnivalUi {
    state: monster_carnival::State,
    texture: Option<GpuTexture>,
    close: monster_carnival::HitRect,
    side: monster_carnival::HitRect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OptionControl {
    GraphicsQuality,
    EffectsQuality,
    Music,
    MuteMusic,
    SoundEffects,
    MuteEffects,
    HpWarning,
    MpWarning,
    MouseSpeed,
    ScreenShake,
    AllowWhisper,
    AllowChatInvite,
    AllowPartyInvite,
    AllowGuildChat,
    AllowAllianceChat,
    AllowFamilyInvite,
    AllowFriendChat,
    AllowTradeRequest,
    AllowExpeditionInvite,
    AllowGuildInvite,
    AllowAllianceInvite,
    AllowFollow,
}

impl OptionControl {
    fn next(self) -> Self {
        match self {
            Self::GraphicsQuality => Self::EffectsQuality,
            Self::EffectsQuality => Self::Music,
            Self::Music => Self::MuteMusic,
            Self::MuteMusic => Self::SoundEffects,
            Self::SoundEffects => Self::MuteEffects,
            Self::MuteEffects => Self::HpWarning,
            Self::HpWarning => Self::MpWarning,
            Self::MpWarning => Self::MouseSpeed,
            Self::MouseSpeed => Self::ScreenShake,
            Self::ScreenShake => Self::AllowWhisper,
            Self::AllowWhisper => Self::AllowChatInvite,
            Self::AllowChatInvite => Self::AllowPartyInvite,
            Self::AllowPartyInvite => Self::AllowGuildChat,
            Self::AllowGuildChat => Self::AllowAllianceChat,
            Self::AllowAllianceChat => Self::AllowFamilyInvite,
            Self::AllowFamilyInvite => Self::AllowFriendChat,
            Self::AllowFriendChat => Self::AllowTradeRequest,
            Self::AllowTradeRequest => Self::AllowExpeditionInvite,
            Self::AllowExpeditionInvite => Self::AllowGuildInvite,
            Self::AllowGuildInvite => Self::AllowAllianceInvite,
            Self::AllowAllianceInvite => Self::AllowFollow,
            Self::AllowFollow => Self::GraphicsQuality,
        }
    }

    fn track_y(self) -> Option<usize> {
        match self {
            Self::GraphicsQuality => Some(45),
            Self::EffectsQuality => Some(269),
            Self::Music => Some(75),
            Self::MuteMusic => None,
            Self::SoundEffects => Some(105),
            Self::MuteEffects => None,
            Self::HpWarning => Some(195),
            Self::MpWarning => Some(225),
            Self::MouseSpeed => Some(165),
            Self::ScreenShake => None,
            Self::AllowWhisper
            | Self::AllowChatInvite
            | Self::AllowPartyInvite
            | Self::AllowGuildChat
            | Self::AllowAllianceChat
            | Self::AllowFamilyInvite
            | Self::AllowFriendChat
            | Self::AllowTradeRequest
            | Self::AllowExpeditionInvite
            | Self::AllowGuildInvite
            | Self::AllowAllianceInvite
            | Self::AllowFollow => None,
        }
    }

    fn track_left(self) -> usize {
        if self == Self::EffectsQuality {
            359
        } else {
            104
        }
    }

    fn system_checkbox_y(self) -> usize {
        match self {
            Self::MuteMusic => 75,
            Self::MuteEffects => 105,
            Self::ScreenShake => 255,
            _ => unreachable!("only system checkboxes have a row center"),
        }
    }

    fn track_width(self) -> usize {
        match self {
            Self::Music | Self::SoundEffects => 95,
            Self::EffectsQuality => 75,
            _ => 130,
        }
    }

    fn is_toggle(self) -> bool {
        self.track_y().is_none()
    }
}

#[derive(Clone, Debug)]
struct SkillUiEntry {
    id: i32,
    name: String,
    level: i32,
    master_level: i32,
    max_level: i32,
    required_weapon: Option<i32>,
    passive: bool,
    attack: bool,
    stat_buff: bool,
    magic_damage: bool,
    attack_count: u8,
    bullet_count: u8,
    mob_count: u8,
    damage_multiplier: f64,
    horizontal_range_multiplier: f64,
    attack_range: Option<[i16; 4]>,
    fixed_damage: Option<i32>,
    mp_cost: u16,
    hp_cost: u16,
    bullet_cost: u16,
    item_requirement: Option<(i32, u16)>,
    requirements: Vec<(i32, i32)>,
}

struct PendingFinalAttack {
    source_skill_id: i32,
    source_skill: Option<SkillUiEntry>,
    target_count: usize,
    has_area_range: bool,
    mortal_id: i32,
    requested_at: Instant,
    map_id: i32,
    facing_right: bool,
    weapon_type: i32,
    target_ids: Vec<i32>,
}

#[derive(Clone, Debug)]
struct KeyConfigAction {
    label: String,
    kind: u8,
    action: i32,
    assignable: bool,
}

#[derive(Clone, Copy)]
struct PendingSkillHitSound {
    object_id: i32,
    skill_id: i32,
    play_at: Instant,
}

#[derive(Clone, Copy)]
struct PendingMobHitSound {
    object_id: i32,
    mob_id: i32,
    play_at: Instant,
}

#[derive(Clone, Copy, Debug, Default)]
struct ForcedEquipmentStats {
    weapon_attack: Option<i16>,
    weapon_defense: Option<i16>,
    magic_attack: Option<i16>,
    magic_defense: Option<i16>,
    accuracy: Option<i16>,
    avoidability: Option<i16>,
    speed: Option<u8>,
    jump: Option<u8>,
}

#[derive(Clone, Copy, Debug)]
struct MapHazard {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    damage: i32,
}

struct MapSceneData {
    map_id: i32,
    view_width: f32,
    underwater: bool,
    field_traction: f64,
    footholds: Option<FootholdTree>,
    spawn: (f64, f64),
    camera_offset: (f32, f32),
    camera_bounds: Option<MapCameraBounds>,
    seats: Vec<(i16, i16)>,
    ladders: Vec<MapLadder>,
    hazards: Vec<MapHazard>,
    world_draw_indices: Vec<usize>,
    map_backgrounds: Vec<MapBackgroundAsset>,
    layer_insert_indices: [usize; 8],
    foreground_start_index: usize,
    map_art_animations: Vec<MapArtAnimationAsset>,
    avatar_frames: Vec<AvatarFrameAsset>,
    shadow_partner_frames: HashMap<AvatarMotion, Vec<ProjectileFrameAsset>>,
    minimap: Option<minimap::MiniMapData>,
    portals: Vec<MapPortalAsset>,
    regular_portal_frames: Vec<SpriteFrameAsset>,
    hidden_portal_frames: Vec<SpriteFrameAsset>,
    door_frames: Vec<SpriteFrameAsset>,
}

#[derive(Clone, Copy, Debug)]
struct MapCameraBounds {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

impl MapCameraBounds {
    fn offset_for(self, world_x: f64, world_y: f64, view_width: f32) -> (f32, f32) {
        let mut x = view_width * 0.5 - world_x as f32;
        let mut y = GAMEPLAY_CAMERA_CENTER_Y - world_y as f32;
        let width = view_width;
        let height = GAMEPLAY_VIEW_HEIGHT;
        if self.right - self.left < width {
            x = (width - (self.right - self.left)) * 0.5 - self.left;
        } else {
            x = x.clamp(width - self.right, -self.left);
        }
        if self.bottom - self.top < height {
            y = height - self.bottom;
        } else {
            y = y.clamp(height - self.bottom, -self.top);
        }
        (x, y)
    }
}

#[cfg(test)]
mod map_camera_bounds_tests {
    use super::*;

    #[test]
    fn narrow_maps_are_centered_independently_of_player_position() {
        let bounds = MapCameraBounds {
            left: -300.0,
            right: 500.0,
            top: -1000.0,
            bottom: 1000.0,
        };
        for view_width in [1024.0, 1365.0] {
            for player_x in [-300.0, 0.0, 500.0] {
                let (x, _) = bounds.offset_for(player_x, 0.0, view_width);
                assert_eq!(bounds.left + x, view_width - (bounds.right + x));
            }
        }
    }

    #[test]
    fn wide_maps_follow_player_and_clamp_to_edges() {
        let bounds = MapCameraBounds {
            left: -1000.0,
            right: 1000.0,
            top: -1000.0,
            bottom: 1000.0,
        };
        assert_eq!(bounds.offset_for(0.0, 0.0, 1024.0).0, 512.0);
        assert_eq!(bounds.offset_for(-1000.0, 0.0, 1024.0).0, 1000.0);
        assert_eq!(bounds.offset_for(1000.0, 0.0, 1024.0).0, 24.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MapLadder {
    x: i16,
    y1: i16,
    y2: i16,
    is_ladder: bool,
}

fn find_climbable_ladder(
    ladders: &[MapLadder],
    x: i16,
    y: i16,
    upwards: bool,
    blocked: Option<MapLadder>,
) -> Option<MapLadder> {
    ladders
        .iter()
        .copied()
        .filter(|ladder| Some(*ladder) != blocked && ladder.in_range(x, y, upwards))
        .min_by_key(|ladder| (i32::from(ladder.x) - i32::from(x)).abs())
}

impl MapLadder {
    fn stop_at_unsupported_top(self, tree: &FootholdTree, body: &mut PhysicsBody) {
        if body.vertical_speed >= 0.0 || body.y > f64::from(self.y1) {
            return;
        }
        let top = f64::from(self.y1);
        let has_platform = tree
            .find_below(f64::from(self.x), top - 5.0)
            .is_some_and(|(_, y)| y <= top + 5.0);
        if !has_platform {
            body.y = top;
            body.vertical_speed = 0.0;
        }
    }

    fn in_range(self, x: i16, y: i16, upwards: bool) -> bool {
        let vertical = if upwards {
            y.saturating_sub(5)
        } else {
            y.saturating_add(5)
        };
        (i32::from(x) - i32::from(self.x)).abs() <= 10 && (self.y1..=self.y2).contains(&vertical)
    }

    fn fell_off(self, y: i16, downwards: bool) -> bool {
        let beyond_end = if downwards {
            y.saturating_add(5) > self.y2
        } else {
            y.saturating_sub(5) > self.y2
        };
        beyond_end || y.saturating_add(5) < self.y1
    }
}

struct MapPortalAsset {
    portal_type: u8,
    name: String,
    target_name: String,
    target_map_id: i32,
    x: f64,
    y: f64,
}

struct SpriteFrameAsset {
    delay_ms: u16,
    sprites: Range<usize>,
}

struct MapArtAnimationAsset {
    frames: Vec<SpriteFrameAsset>,
    environment_name: Option<String>,
    hold_last: bool,
}

struct MapBackgroundAsset {
    sprites: Range<usize>,
    environment_name: Option<String>,
    frames: Vec<MapBackgroundFrame>,
    horizontal_mobile: bool,
    vertical_mobile: bool,
    horizontal_speed: f32,
    vertical_speed: f32,
    horizontal_parallax: f32,
    vertical_parallax: f32,
}

struct MapBackgroundFrame {
    sprites: Range<usize>,
    origin: (f64, f64),
    repeat_x: Option<f32>,
    repeat_y: Option<f32>,
    rows: usize,
}

impl MapBackgroundFrame {
    fn tile_position(&self, start: (f32, f32), index: usize) -> (f32, f32) {
        (
            start.0 + (index / self.rows) as f32 * self.repeat_x.unwrap_or(0.0),
            start.1 + (index % self.rows) as f32 * self.repeat_y.unwrap_or(0.0),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum AvatarMotion {
    Stand,
    Walk,
    Alert,
    Crouch,
    Jump,
    Swim,
    Ladder,
    Rope,
    Sit,
    Attack(u8),
}

const FACE_EXPRESSION_NAMES: [&str; 24] = [
    "default",
    "blink",
    "hit",
    "smile",
    "troubled",
    "cry",
    "angry",
    "bewildered",
    "stunned",
    "blaze",
    "bowing",
    "cheers",
    "chu",
    "dam",
    "despair",
    "glitter",
    "hot",
    "hum",
    "love",
    "oops",
    "pain",
    "shine",
    "vomit",
    "wink",
];

fn face_expression_index(action: i32) -> Option<u8> {
    let index = match action {
        1..=23 => action,
        99..=121 => action - 98,
        _ => return None,
    };
    u8::try_from(index).ok()
}

fn avatar_motion_for_stance(stance: u8) -> AvatarMotion {
    match stance & !1 {
        2 => AvatarMotion::Walk,
        4 | 18 => AvatarMotion::Stand,
        6 => AvatarMotion::Jump,
        8 => AvatarMotion::Alert,
        10 => AvatarMotion::Crouch,
        12 => AvatarMotion::Swim,
        14 => AvatarMotion::Ladder,
        16 => AvatarMotion::Rope,
        20 => AvatarMotion::Sit,
        _ => AvatarMotion::Stand,
    }
}

/// OpenStory advances walking and climbing stances at the character's movement
/// rate, expressed as milliseconds per 8 ms simulation tick.
fn character_movement_animation_elapsed(speed: f64) -> Duration {
    if speed < 1.0 / 8.0 {
        Duration::ZERO
    } else {
        Duration::from_millis((8.0 * speed) as u64)
    }
}

fn first_avatar_frame(frames: &[AvatarFrameRuntime], motion: AvatarMotion) -> Option<usize> {
    frames
        .iter()
        .position(|frame| frame.motion == motion)
        .or_else(|| {
            let fallback = match motion {
                AvatarMotion::Stand => AvatarMotion::Walk,
                AvatarMotion::Sit => AvatarMotion::Stand,
                AvatarMotion::Alert | AvatarMotion::Crouch | AvatarMotion::Swim => {
                    AvatarMotion::Stand
                }
                AvatarMotion::Walk
                | AvatarMotion::Jump
                | AvatarMotion::Ladder
                | AvatarMotion::Rope => AvatarMotion::Stand,
                AvatarMotion::Attack(_) => AvatarMotion::Stand,
            };
            frames.iter().position(|frame| frame.motion == fallback)
        })
        .or_else(|| (!frames.is_empty()).then_some(0))
}

struct AvatarFrameAsset {
    motion: AvatarMotion,
    delay_ms: u16,
    sprites: Range<usize>,
    face_sprite: Option<usize>,
    face_offset: (f32, f32),
    gun_muzzle: Option<(f32, f32)>,
}

struct AvatarFrameRuntime {
    motion: AvatarMotion,
    delay: Duration,
    face_offset: (f32, f32),
    gun_muzzle: Option<(f32, f32)>,
    sprites: Vec<AvatarSpriteRuntime>,
}

struct AvatarSpriteRuntime {
    texture_index: usize,
    draw_index: Option<usize>,
    rect: SpriteRect,
    is_face: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum MountMotion {
    Stand,
    Walk,
    Jump,
    Rope,
    Ladder,
    Prone,
    Fly,
    Attack(u8),
}

struct MountFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
    navel: (f32, f32),
}

struct MountFrameAsset {
    delay_ms: u16,
    sprites: Range<usize>,
    navel: (f32, f32),
}

struct MountAnimationRuntime {
    frames: Vec<MountFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

struct MountLookRuntime {
    animations: HashMap<MountMotion, MountAnimationRuntime>,
}

impl MountLookRuntime {
    fn motion_for_morph(motion: AvatarMotion) -> MountMotion {
        if let AvatarMotion::Attack(stance) = motion {
            MountMotion::Attack(stance)
        } else {
            Self::motion_for_avatar(motion)
        }
    }
    fn motion_for_avatar(motion: AvatarMotion) -> MountMotion {
        match motion {
            AvatarMotion::Walk => MountMotion::Walk,
            AvatarMotion::Jump => MountMotion::Jump,
            AvatarMotion::Swim => MountMotion::Fly,
            AvatarMotion::Rope => MountMotion::Rope,
            AvatarMotion::Ladder => MountMotion::Ladder,
            AvatarMotion::Crouch => MountMotion::Prone,
            AvatarMotion::Stand
            | AvatarMotion::Alert
            | AvatarMotion::Sit
            | AvatarMotion::Attack(_) => MountMotion::Stand,
        }
    }

    fn current_animation(&self, motion: MountMotion) -> Option<&MountAnimationRuntime> {
        self.animations
            .get(&motion)
            .filter(|animation| !animation.frames.is_empty())
            .or_else(|| self.animations.get(&MountMotion::Stand))
    }

    fn current_frame(&self, motion: MountMotion) -> Option<&MountFrameRuntime> {
        let animation = self.current_animation(motion)?;
        animation.frames.get(animation.frame_index)
    }

    fn seat_offset(&self, motion: MountMotion) -> (f32, f32) {
        self.current_frame(motion)
            .map_or((0.0, -16.0), |frame| (frame.navel.0, frame.navel.1 + 14.0))
    }

    fn advance(&mut self, motion: MountMotion, elapsed: Duration) {
        let active_motion = if self.animations.contains_key(&motion) {
            motion
        } else {
            MountMotion::Stand
        };
        let Some(animation) = self.animations.get_mut(&active_motion) else {
            return;
        };
        if animation.frames.len() < 2 {
            return;
        }
        animation.elapsed = animation.elapsed.saturating_add(elapsed);
        loop {
            let Some(frame) = animation.frames.get(animation.frame_index) else {
                animation.frame_index = 0;
                break;
            };
            if animation.elapsed < frame.delay {
                break;
            }
            animation.elapsed -= frame.delay;
            animation.frame_index = (animation.frame_index + 1) % animation.frames.len();
        }
    }
}

struct LocalDeathFrameAsset {
    delay_ms: u16,
    sprites: Range<usize>,
}

struct LocalDeathArtAsset {
    fall_frames: Vec<LocalDeathFrameAsset>,
    landed_sprites: Range<usize>,
    ghost_frames: Vec<LocalDeathFrameAsset>,
}

struct LocalDeathFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

struct LocalDeathArtRuntime {
    fall_frames: Vec<LocalDeathFrameRuntime>,
    landed_sprites: Vec<(usize, SpriteRect)>,
    ghost_frames: Vec<LocalDeathFrameRuntime>,
    tomb_y_offset: f32,
    tomb_landed: bool,
    tomb_frame_index: usize,
    tomb_elapsed: Duration,
    ghost_frame_index: usize,
    ghost_elapsed: Duration,
    ghost_ticks: u64,
}

impl LocalDeathArtRuntime {
    fn reset(&mut self) {
        self.tomb_y_offset = -420.0;
        self.tomb_landed = false;
        self.tomb_frame_index = 0;
        self.tomb_elapsed = Duration::ZERO;
        self.ghost_frame_index = 0;
        self.ghost_elapsed = Duration::ZERO;
        self.ghost_ticks = 0;
    }

    fn advance(&mut self, updates: u8) {
        for _ in 0..updates {
            if !self.tomb_landed {
                self.tomb_y_offset += 9.0;
                self.tomb_elapsed += Duration::from_millis(8);
                if self.tomb_elapsed >= Duration::from_millis(30) {
                    self.tomb_elapsed = Duration::ZERO;
                    if !self.fall_frames.is_empty() {
                        self.tomb_frame_index =
                            (self.tomb_frame_index + 1) % self.fall_frames.len();
                    }
                }
                if self.tomb_y_offset >= 0.0 {
                    self.tomb_y_offset = 0.0;
                    self.tomb_landed = true;
                }
            }
            if let Some(frame) = self.ghost_frames.get(self.ghost_frame_index) {
                self.ghost_ticks = self.ghost_ticks.wrapping_add(1);
                self.ghost_elapsed += Duration::from_millis(8);
                if self.ghost_elapsed >= frame.delay {
                    self.ghost_elapsed = Duration::ZERO;
                    self.ghost_frame_index = (self.ghost_frame_index + 1) % self.ghost_frames.len();
                }
            }
        }
    }

    fn retain_timeline_from(&mut self, previous: &Self) {
        self.tomb_y_offset = previous.tomb_y_offset;
        self.tomb_landed = previous.tomb_landed;
        self.tomb_frame_index = if self.fall_frames.is_empty() {
            0
        } else {
            previous.tomb_frame_index % self.fall_frames.len()
        };
        self.tomb_elapsed = previous.tomb_elapsed;
        self.ghost_frame_index = if self.ghost_frames.is_empty() {
            0
        } else {
            previous.ghost_frame_index % self.ghost_frames.len()
        };
        self.ghost_elapsed = previous.ghost_elapsed;
        self.ghost_ticks = previous.ghost_ticks;
    }
}

#[derive(Clone)]
struct FaceExpressionFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

#[derive(Clone)]
struct FaceExpressionRuntime {
    frames: Vec<FaceExpressionFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
    remaining: Duration,
}

const FACE_EXPRESSION_DURATION: Duration = Duration::from_secs(3);

fn avatar_frames_runtime(
    assets: Vec<AvatarFrameAsset>,
    draws: &[(usize, SpriteRect)],
) -> Vec<AvatarFrameRuntime> {
    assets
        .into_iter()
        .map(|frame| AvatarFrameRuntime {
            motion: frame.motion,
            delay: Duration::from_millis(u64::from(frame.delay_ms.max(1))),
            face_offset: frame.face_offset,
            gun_muzzle: frame.gun_muzzle,
            sprites: frame
                .sprites
                .filter_map(|draw_index| {
                    draws
                        .get(draw_index)
                        .map(|(texture_index, rect)| AvatarSpriteRuntime {
                            texture_index: *texture_index,
                            draw_index: Some(draw_index),
                            rect: *rect,
                            is_face: frame.face_sprite == Some(draw_index),
                        })
                })
                .collect(),
        })
        .collect()
}

fn uploaded_avatar_frames_runtime(
    assets: Vec<AvatarFrameAsset>,
    draws: &[(usize, SpriteRect)],
) -> Vec<AvatarFrameRuntime> {
    assets
        .into_iter()
        .map(|frame| AvatarFrameRuntime {
            motion: frame.motion,
            delay: Duration::from_millis(u64::from(frame.delay_ms.max(1))),
            face_offset: frame.face_offset,
            gun_muzzle: frame.gun_muzzle,
            sprites: frame
                .sprites
                .filter_map(|index| {
                    draws
                        .get(index)
                        .map(|(texture_index, rect)| AvatarSpriteRuntime {
                            texture_index: *texture_index,
                            draw_index: None,
                            rect: *rect,
                            is_face: frame.face_sprite == Some(index),
                        })
                })
                .collect(),
        })
        .collect()
}

fn local_death_art_runtime(
    assets: LocalDeathArtAsset,
    draws: &[(usize, SpriteRect)],
) -> Option<LocalDeathArtRuntime> {
    let convert_frames = |frames: Vec<LocalDeathFrameAsset>| {
        frames
            .into_iter()
            .filter_map(|frame| {
                let sprites = frame
                    .sprites
                    .filter_map(|index| draws.get(index).copied())
                    .collect::<Vec<_>>();
                (!sprites.is_empty()).then_some(LocalDeathFrameRuntime {
                    delay: Duration::from_millis(u64::from(frame.delay_ms.max(1))),
                    sprites,
                })
            })
            .collect::<Vec<_>>()
    };
    let fall_frames = convert_frames(assets.fall_frames);
    let ghost_frames = convert_frames(assets.ghost_frames);
    let landed_sprites = assets
        .landed_sprites
        .filter_map(|index| draws.get(index).copied())
        .collect::<Vec<_>>();
    if fall_frames.is_empty() && ghost_frames.is_empty() && landed_sprites.is_empty() {
        return None;
    }
    Some(LocalDeathArtRuntime {
        tomb_y_offset: -420.0,
        tomb_landed: false,
        fall_frames,
        landed_sprites,
        ghost_frames,
        tomb_frame_index: 0,
        tomb_elapsed: Duration::ZERO,
        ghost_frame_index: 0,
        ghost_elapsed: Duration::ZERO,
        ghost_ticks: 0,
    })
}

fn advance_face_expression(expression: &mut Option<FaceExpressionRuntime>, updates: u8) {
    let Some(expression_state) = expression.as_mut() else {
        return;
    };
    let delta = Duration::from_millis(8 * u64::from(updates));
    expression_state.remaining = expression_state.remaining.saturating_sub(delta);
    if expression_state.remaining.is_zero() || expression_state.frames.is_empty() {
        *expression = None;
        return;
    }
    expression_state.elapsed = expression_state.elapsed.saturating_add(delta);
    while let Some(frame) = expression_state.frames.get(expression_state.frame_index) {
        let delay = frame.delay.max(Duration::from_millis(1));
        if expression_state.elapsed < delay {
            break;
        }
        expression_state.elapsed -= delay;
        expression_state.frame_index =
            (expression_state.frame_index + 1) % expression_state.frames.len();
    }
}

fn projectile_frames_runtime(
    assets: Vec<ProjectileFrameAsset>,
    draws: &[(usize, SpriteRect)],
) -> Vec<ProjectileFrameRuntime> {
    assets
        .into_iter()
        .filter_map(|frame| {
            let sprites = frame
                .sprites
                .filter_map(|index| draws.get(index).copied())
                .collect::<Vec<_>>();
            (!sprites.is_empty()).then_some(ProjectileFrameRuntime {
                delay: Duration::from_millis(u64::from(frame.delay_ms.max(1))),
                sprites,
            })
        })
        .collect()
}

fn reactor_frame_runtime(
    asset: &ReactorFrameAsset,
    draws: &[(usize, SpriteRect)],
) -> Option<ReactorFrameRuntime> {
    let sprites = asset
        .sprites
        .clone()
        .filter_map(|index| draws.get(index).copied())
        .collect::<Vec<_>>();
    (!sprites.is_empty()).then_some(ReactorFrameRuntime {
        delay: Duration::from_millis(u64::from(asset.delay_ms.max(1))),
        sprites,
    })
}

fn portal_frame_runtime(
    asset: &SpriteFrameAsset,
    draws: &[(usize, SpriteRect)],
) -> PortalFrameRuntime {
    PortalFrameRuntime {
        delay: Duration::from_millis(u64::from(asset.delay_ms.max(1))),
        sprites: asset
            .sprites
            .clone()
            .filter_map(|index| draws.get(index).copied())
            .collect(),
    }
}

fn mob_frames_runtime(
    assets: Vec<MobFrameAsset>,
    draws: &[(usize, SpriteRect)],
) -> HashMap<MobMotion, Vec<MobFrameRuntime>> {
    let mut animations: HashMap<MobMotion, Vec<MobFrameRuntime>> = HashMap::new();
    for frame in assets {
        let sprites = frame
            .sprites
            .filter_map(|index| draws.get(index).copied())
            .collect::<Vec<_>>();
        if !sprites.is_empty() {
            animations
                .entry(frame.motion)
                .or_default()
                .push(MobFrameRuntime {
                    delay: Duration::from_millis(u64::from(frame.delay_ms.max(1))),
                    head_offset: frame.head_offset,
                    sprites,
                });
        }
    }
    animations
}

struct MapSceneRuntime {
    screen_shake: openstory_core::boss::BossScreenShake,
    map_id: i32,
    view_width: f32,
    underwater: bool,
    field_traction: f64,
    energy: Option<i32>,
    gm_account: bool,
    gm_hidden: bool,
    camera_offset: (f32, f32),
    camera_bounds: Option<MapCameraBounds>,
    minimap: Option<minimap::MiniMapData>,
    minimap_presentation: minimap::Presentation,
    footholds: Option<FootholdTree>,
    map_seats: Vec<(i16, i16)>,
    map_ladders: Vec<MapLadder>,
    hazards: Vec<MapHazard>,
    local_ladder: Option<MapLadder>,
    climb_cooldown: u8,
    cooldown_ladder: Option<MapLadder>,
    player: PhysicsBody,
    flash_jump_used_in_air: bool,
    world_draw_indices: Vec<usize>,
    map_backgrounds: Vec<MapBackgroundRuntime>,
    map_art_animations: Vec<MapArtAnimationRuntime>,
    map_art_animation_draw_indices: HashSet<usize>,
    active_map_art_draw_indices: HashSet<usize>,
    inactive_environment_draw_indices: HashSet<usize>,
    avatar_frames: Vec<AvatarFrameRuntime>,
    shadow_partner_frames: HashMap<AvatarMotion, Vec<ProjectileFrameRuntime>>,
    avatar_indices: HashSet<usize>,
    active_avatar_frame: Option<usize>,
    local_name_label_draw_index: Option<usize>,
    local_name_label: Option<(usize, SpriteRect)>,
    local_death_art: Option<LocalDeathArtRuntime>,
    local_mount: Option<MountLookRuntime>,
    local_morph: Option<MountLookRuntime>,
    local_morph_id: Option<i32>,
    desired_avatar_motion: AvatarMotion,
    attack_stance: Option<u8>,
    rush_movement: Option<(f64, u16)>,
    wings_glide: Option<(Instant, f64)>,
    homing_target: Option<i32>,
    homing_marker: Option<MapScreenEffect>,
    attack_animation_rate: f64,
    attack_count: u32,
    attack_random_state: u32,
    avatar_elapsed: Duration,
    facing_right: bool,
    last_movement: Option<openstory_protocol::PlayerMovement>,
    remote_players: HashMap<i32, RemotePlayerState>,
    local_item_aura: Option<PersistentItemAuraRuntime>,
    local_face_expression: Option<FaceExpressionRuntime>,
    local_speech_bubble_remaining: Option<Duration>,
    local_chalkboard: Option<String>,
    npcs: HashMap<i32, MapNpcRuntime>,
    hired_merchants: HashMap<i32, MapHiredMerchantRuntime>,
    scriptable_npc_ids: HashSet<i32>,
    drops: HashMap<i32, MapDropRuntime>,
    mobs: HashMap<i32, MapMobRuntime>,
    magnet_pulls: HashMap<i32, MagnetPull>,
    detached_mob_hit_effects: Vec<DetachedMobHitEffect>,
    mists: HashMap<i32, MapMistRuntime>,
    summons: HashMap<i32, MapSummonRuntime>,
    dragons: HashMap<i32, MapDragonRuntime>,
    pets: HashMap<(i32, u8), MapPetRuntime>,
    pet_teleport_effect: Option<Vec<ProjectileFrameRuntime>>,
    pet_loot_cooldown: u8,
    loot_search: LootSearchWorker,
    character_effects: Vec<MapCharacterSkillEffect>,
    screen_effect: Option<MapScreenEffect>,
    reactors: HashMap<i32, MapReactorRuntime>,
    doors: HashMap<i32, MapDoorRuntime>,
    portals: Vec<MapPortalRuntime>,
    regular_portal_frames: Vec<PortalFrameRuntime>,
    hidden_portal_frames: Vec<PortalFrameRuntime>,
    door_frames: Vec<PortalFrameRuntime>,
    portal_frame_indices: HashSet<usize>,
    regular_portal_frame_index: usize,
    regular_portal_elapsed: Duration,
    hidden_portal_frame_index: usize,
    hidden_portal_elapsed: Duration,
    automatic_portal_entry_blocked: bool,
    portal_cooldown: u8,
    teleport_cooldown: u8,
    touch_damage_cooldown: Duration,
    contact_attack_cooldowns: HashMap<i32, Duration>,
    local_invincibility_remaining: Duration,
    passive_recovery: openstory_core::recovery::PassiveRecovery,
    regen_hit_lockout_remaining: Duration,
    local_chair: Option<LocalChairRuntime>,
    local_map_seat: Option<(i16, i16)>,
    damage_numbers: Vec<MobDamageNumber>,
    pending_mob_attack_impacts: Vec<PendingMobAttackImpact>,
    pending_mob_kills: HashMap<i32, PendingMobKill>,
    quest_clear_effect: Option<QuestClearEffectRuntime>,
    projectiles: Vec<MapProjectileRuntime>,
    layer_insert_indices: [usize; 8],
    foreground_start_index: usize,
}

struct QuestClearEffectRuntime {
    frames: Vec<NpcQuestMarkFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

struct MapArtAnimationRuntime {
    frames: Vec<SpriteFrameAsset>,
    environment_name: Option<String>,
    hold_last: bool,
    frame_index: usize,
    elapsed: Duration,
}

fn prepare_map_art_animations(
    animations: Vec<MapArtAnimationAsset>,
) -> (Vec<MapArtAnimationRuntime>, HashSet<usize>, HashSet<usize>) {
    let mut animated_draw_indices = HashSet::new();
    let mut active_draw_indices = HashSet::new();
    let runtimes = animations
        .into_iter()
        .filter_map(|animation| {
            if animation.frames.len() < 2 {
                return None;
            }
            for frame in &animation.frames {
                animated_draw_indices.extend(frame.sprites.clone());
            }
            if let Some(frame) = animation.frames.first() {
                active_draw_indices.extend(frame.sprites.clone());
            }
            Some(MapArtAnimationRuntime {
                frames: animation.frames,
                environment_name: animation.environment_name,
                hold_last: animation.hold_last,
                frame_index: 0,
                elapsed: Duration::ZERO,
            })
        })
        .collect();
    (runtimes, animated_draw_indices, active_draw_indices)
}

struct MapBackgroundRuntime {
    sprites: Range<usize>,
    environment_name: Option<String>,
    active: bool,
    frames: Vec<MapBackgroundFrame>,
    horizontal_mobile: bool,
    vertical_mobile: bool,
    horizontal_speed: f32,
    vertical_speed: f32,
    horizontal_parallax: f32,
    vertical_parallax: f32,
    horizontal_offset: f64,
    vertical_offset: f64,
}

#[derive(Clone)]
struct CharacterSkillEffectAnimation {
    z: i8,
    flip_with_facing: bool,
    frames: Vec<ProjectileFrameRuntime>,
}

struct CharacterSkillEffectAsset {
    z: i8,
    frames: Vec<ProjectileFrameAsset>,
}

#[derive(Clone)]
struct SkillHitEffectAnimation {
    pos: i8,
    z: i8,
    frames: Vec<ProjectileFrameRuntime>,
}

struct SkillHitEffectAsset {
    pos: i8,
    z: i8,
    frames: Vec<ProjectileFrameAsset>,
}

struct MapCharacterSkillEffect {
    disease: Option<(u16, u16)>,
    held_skill_id: Option<i32>,
    held_expiry: Option<Instant>,
    remaining: Duration,
    character_id: Option<i32>,
    point_position: Option<(f64, f64)>,
    z: i8,
    flip_with_facing: bool,
    speed_factor: f32,
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

struct MapScreenEffect {
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

struct MapMobHitEffect {
    z: i8,
    flip_x: bool,
    anchor_x: f32,
    anchor_y: f32,
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
    status: Option<(openstory_protocol::MobStatusMaskGroup, u32)>,
    remaining: Duration,
}

struct DetachedMobHitEffect {
    x: f64,
    y: f64,
    foothold_id: u16,
    object_id: i32,
    effect: MapMobHitEffect,
}

fn advance_mob_hit_effect(effect: &mut MapMobHitEffect, elapsed: Duration) -> bool {
    let active_elapsed = elapsed.saturating_sub(effect.remaining);
    effect.remaining = effect.remaining.saturating_sub(elapsed);
    if !effect.remaining.is_zero() {
        return true;
    }
    effect.elapsed = effect.elapsed.saturating_add(active_elapsed);
    loop {
        let Some(frame) = effect.frames.get(effect.frame_index) else {
            return false;
        };
        let delay = frame.delay.max(Duration::from_millis(1));
        if effect.elapsed < delay {
            return true;
        }
        effect.elapsed -= delay;
        if effect.frame_index + 1 >= effect.frames.len() {
            if effect.status.is_some() {
                effect.frame_index = 0;
            } else {
                return false;
            }
        } else {
            effect.frame_index += 1;
        }
    }
}

struct PendingMobAttackImpact {
    object_id: i32,
    remaining: Duration,
    cancel_if_target_missing: bool,
    hit_effects: Arc<Vec<SkillHitEffectAnimation>>,
    hit_effect_flip: bool,
    knockback_left: bool,
    hit_damage: Option<i32>,
    damage: Option<MobDamageNumber>,
}

struct PendingMobKill {
    animation: i8,
    remaining: Duration,
}

struct MapProjectileRuntime {
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    frame_elapsed: Duration,
    launch_delay: Duration,
    velocity_scale: f64,
    x: f64,
    y: f64,
    target_x: f64,
    target_y: f64,
    facing_left: bool,
    art_faces_left: bool,
}

struct MapMistRuntime {
    spawn: openstory_protocol::MapMistSpawn,
    frames: Vec<ProjectileFrameRuntime>,
    elapsed: Duration,
}

fn mist_tiles(mist: &openstory_protocol::MapMistSpawn) -> Vec<(f64, f64, usize)> {
    let width = i64::from(mist.right) - i64::from(mist.left);
    let height = i64::from(mist.bottom) - i64::from(mist.top);
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    let columns = ((width + 63) / 64).clamp(1, 16) as usize;
    let rows = ((height + 63) / 64).clamp(1, 8) as usize;
    let mut tiles = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        for column in 0..columns {
            let x = f64::from(mist.left) + (column as f64 + 0.5) * width as f64 / columns as f64;
            let y = f64::from(mist.top) + (row as f64 + 0.5) * height as f64 / rows as f64;
            tiles.push((x, y, row * columns + column));
        }
    }
    tiles
}

fn mist_frame_index(frames: &[ProjectileFrameRuntime], elapsed: Duration, tile: usize) -> usize {
    let cycle: u128 = frames
        .iter()
        .map(|frame| frame.delay.as_millis().max(1))
        .sum();
    if cycle == 0 {
        return 0;
    }
    let mut time = (elapsed.as_millis() + tile as u128 * 137) % cycle;
    for (index, frame) in frames.iter().enumerate() {
        let delay = frame.delay.as_millis().max(1);
        if time < delay {
            return index;
        }
        time -= delay;
    }
    0
}

impl MapProjectileRuntime {
    fn flip_x(&self) -> bool {
        self.facing_left != self.art_faces_left
    }
}

fn projectile_horizontal_step(dx: f64) -> f64 {
    if dx > 0.0 {
        (dx / 32.0).clamp(3.0, 6.0)
    } else {
        (dx / 32.0).clamp(-6.0, -3.0)
    }
}

fn projectile_speed_scale(attack_speed: i8) -> f64 {
    (1.7 - f64::from(attack_speed) / 10.0).clamp(0.2, 3.0)
}

fn projectile_flight_duration(source_x: f64, target_x: f64, attack_speed: i8) -> Duration {
    if !source_x.is_finite() || !target_x.is_finite() {
        return Duration::ZERO;
    }
    let velocity_scale = projectile_speed_scale(attack_speed);
    let mut x = source_x + if target_x < source_x { -30.0 } else { 30.0 };
    let max_updates = ((target_x - x).abs() / (3.0 * velocity_scale)).ceil() as u64 + 1;
    let mut updates = 0_u64;
    while updates < max_updates {
        let dx = target_x - x;
        if dx.abs() < 10.0 {
            break;
        }
        x += projectile_horizontal_step(dx) * velocity_scale;
        updates += 1;
    }
    // The projectile is removed on the update after its final movement, when
    // it enters the target's hit radius. Keep impact presentation in step with
    // that terminal update instead of starting it one frame early.
    Duration::from_millis(updates.saturating_add(1).saturating_mul(8))
}

#[derive(Clone)]
struct ProjectileFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

fn combo_visible_orbs(value: i32) -> i32 {
    value.saturating_sub(1).clamp(0, 10)
}

fn combo_orb_art_skill(count: i32, advanced_available: bool) -> i32 {
    if count > 5 && advanced_available {
        SKILL_HERO_ADVANCED_COMBO
    } else {
        SKILL_CRUSADER_COMBO
    }
}

// The skill state sprites are centered on the character. Distribute them
// around the character and advance a shared phase so the effect follows them.
fn combo_orb_frames(art: &[ProjectileFrameRuntime], count: i32) -> Vec<ProjectileFrameRuntime> {
    let count = count.clamp(0, 10) as usize;
    if count == 0 || art.len() < 2 {
        return Vec::new();
    }
    (0..24)
        .map(|phase| {
            let sprites = (0..count)
                .flat_map(|orb| {
                    let angle =
                        std::f32::consts::TAU * (phase as f32 / 24.0 + orb as f32 / count as f32);
                    let source = &art[1 + orb % (art.len() - 1)];
                    source.sprites.iter().map(move |&(texture, mut rect)| {
                        rect.x += angle.cos() * (48.0 + count.saturating_sub(5) as f32 * 5.0);
                        rect.y += angle.sin() * 15.0 - 90.0;
                        (texture, rect)
                    })
                })
                .collect();
            ProjectileFrameRuntime {
                delay: Duration::from_millis(75),
                sprites,
            }
        })
        .collect()
}

#[derive(Clone, Default)]
struct PersistentItemAuraFrames {
    back: Vec<ProjectileFrameRuntime>,
    front: Vec<ProjectileFrameRuntime>,
    split: bool,
}

#[derive(Clone)]
struct PersistentItemAuraRuntime {
    frames: PersistentItemAuraFrames,
    back_index: usize,
    back_elapsed: Duration,
    front_index: usize,
    front_elapsed: Duration,
}

impl PersistentItemAuraRuntime {
    fn new(frames: PersistentItemAuraFrames) -> Option<Self> {
        (!frames.back.is_empty() || !frames.front.is_empty()).then_some(Self {
            frames,
            back_index: 0,
            back_elapsed: Duration::ZERO,
            front_index: 0,
            front_elapsed: Duration::ZERO,
        })
    }

    fn advance(&mut self, elapsed: Duration) {
        advance_looping_frames(
            &self.frames.back,
            &mut self.back_index,
            &mut self.back_elapsed,
            elapsed,
        );
        advance_looping_frames(
            &self.frames.front,
            &mut self.front_index,
            &mut self.front_elapsed,
            elapsed,
        );
    }

    fn below(&self) -> Option<&ProjectileFrameRuntime> {
        if self.frames.split {
            self.frames.back.get(self.back_index)
        } else {
            self.frames.front.get(self.front_index)
        }
    }

    fn above(&self) -> Option<&ProjectileFrameRuntime> {
        self.frames
            .split
            .then(|| self.frames.front.get(self.front_index))
            .flatten()
    }
}

fn advance_looping_frames(
    frames: &[ProjectileFrameRuntime],
    frame_index: &mut usize,
    elapsed: &mut Duration,
    delta: Duration,
) {
    if frames.is_empty() {
        return;
    }
    *elapsed = elapsed.saturating_add(delta);
    while let Some(frame) = frames.get(*frame_index) {
        if *elapsed < frame.delay {
            break;
        }
        *elapsed -= frame.delay;
        *frame_index = (*frame_index + 1) % frames.len();
    }
}

struct ChairAnimationRuntime {
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

struct LocalChairRuntime {
    behind: ChairAnimationRuntime,
    front: ChairAnimationRuntime,
    sit_offset_y: f32,
}

impl LocalChairRuntime {
    fn empty() -> Self {
        Self {
            behind: ChairAnimationRuntime {
                frames: Vec::new(),
                frame_index: 0,
                elapsed: Duration::ZERO,
            },
            front: ChairAnimationRuntime {
                frames: Vec::new(),
                frame_index: 0,
                elapsed: Duration::ZERO,
            },
            sit_offset_y: 0.0,
        }
    }
}

#[derive(Clone)]
struct ProjectileFrameAsset {
    delay_ms: u16,
    sprites: Range<usize>,
}

struct LocalChairAsset {
    behind: Vec<ProjectileFrameAsset>,
    front: Vec<ProjectileFrameAsset>,
    sit_offset_y: f32,
}

#[derive(Default)]
struct PersistentItemAuraAsset {
    back: Vec<ProjectileFrameAsset>,
    front: Vec<ProjectileFrameAsset>,
    split: bool,
}

struct MapPortalRuntime {
    portal_type: u8,
    name: String,
    target_name: String,
    target_map_id: i32,
    x: f64,
    y: f64,
    touched: bool,
}

#[derive(Clone)]
struct PortalFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

struct MapDoorRuntime {
    x: f64,
    y: f64,
    frame_index: usize,
    elapsed: Duration,
}

enum PortalWarp {
    SameMap { x: f64, y: f64 },
    ChangeMap { map_id: i32, portal_name: String },
}

const HELIOS_TOWER_ELEVATOR_REACTOR_ID: i32 = 2_208_004;

struct MapReactorRuntime {
    reactor_id: i32,
    state: i8,
    x: f64,
    y: f64,
    draw_y: f64,
    foothold_layer: u8,
    width: f64,
    height: f64,
    hittable: bool,
    idle_frame: ReactorFrameRuntime,
    state_frames: HashMap<i8, ReactorFrameRuntime>,
    hit_animations: HashMap<i8, Vec<ReactorFrameRuntime>>,
    active_frames: Option<Vec<ReactorFrameRuntime>>,
    frame_index: usize,
    frame_elapsed: Duration,
    dead: bool,
}

impl MapReactorRuntime {
    fn new(
        spawn: openstory_protocol::MapReactorSpawn,
        footholds: Option<&FootholdTree>,
        assets: ReactorArtAssets,
        draws: &[(usize, SpriteRect)],
    ) -> Option<Self> {
        let idle_frame = reactor_frame_runtime(&assets.idle, draws)?;
        let (_, idle_rect) = *idle_frame.sprites.first()?;
        let state_frames = assets
            .state_frames
            .into_iter()
            .filter_map(|(state, frame)| Some((state, reactor_frame_runtime(&frame, draws)?)))
            .collect();
        let hit_animations = assets
            .hits
            .into_iter()
            .filter_map(|(state, frames)| {
                let frames = frames
                    .iter()
                    .filter_map(|frame| reactor_frame_runtime(frame, draws))
                    .collect::<Vec<_>>();
                (!frames.is_empty()).then_some((state, frames))
            })
            .collect();
        let x = f64::from(spawn.x);
        let spawn_y = f64::from(spawn.y);
        let foothold_layer = footholds
            .and_then(|tree| tree.find_below(x, spawn_y).and_then(|(id, _)| tree.get(id)))
            .map_or(0, |foothold| foothold.layer);
        let y = footholds.map_or(spawn_y, |tree| f64::from(tree.y_below(spawn.x, spawn.y)));
        let draw_y = if spawn.reactor_id == HELIOS_TOWER_ELEVATOR_REACTOR_ID {
            // The door is authored as an overlay on the elevator cabin.
            spawn_y
        } else {
            y
        };
        Some(Self {
            reactor_id: spawn.reactor_id,
            state: spawn.state,
            x,
            y,
            draw_y,
            foothold_layer,
            width: f64::from(idle_rect.width),
            height: f64::from(idle_rect.height),
            hittable: assets.hittable,
            idle_frame,
            state_frames,
            hit_animations,
            active_frames: None,
            frame_index: 0,
            frame_elapsed: Duration::ZERO,
            dead: false,
        })
    }

    fn draw_sprites(
        &self,
        camera_anchor: (f64, f64),
    ) -> impl Iterator<Item = (usize, SpriteRect)> + '_ {
        let frame = self
            .active_frames
            .as_ref()
            .and_then(|frames| frames.get(self.frame_index))
            .or_else(|| self.state_frames.get(&self.state))
            .unwrap_or(&self.idle_frame);
        let offset_x = (self.x - camera_anchor.0) as f32;
        let offset_y = (self.draw_y - camera_anchor.1) as f32;
        frame.sprites.iter().map(move |&(index, mut rect)| {
            rect.x += offset_x;
            rect.y += offset_y;
            (index, rect)
        })
    }
}

#[derive(Clone)]
struct ReactorFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

struct ReactorFrameAsset {
    delay_ms: u16,
    sprites: Range<usize>,
}

struct ReactorArtAssets {
    idle: ReactorFrameAsset,
    state_frames: HashMap<i8, ReactorFrameAsset>,
    hits: HashMap<i8, Vec<ReactorFrameAsset>>,
    hittable: bool,
}

struct MobDamageNumber {
    world_x: f64,
    world_y: f64,
    digits: Vec<u8>,
    miss: bool,
    critical: bool,
    heal: bool,
    player_damage: bool,
    lifetime: Duration,
    rise_speed: f32,
    elapsed: Duration,
}

struct ChatLine {
    text: String,
    color: [u8; 3],
}

struct StatusMessageRuntime {
    text: String,
    color: [u8; 3],
    created_at: Instant,
    icon: Option<(u32, u32, Arc<[u8]>)>,
    texture: Option<GpuTexture>,
}

#[derive(Clone, Copy)]
enum CashItemComposeKind {
    Megaphone,
    MapleTv,
    AvatarMegaphone,
    PetNameTag,
    PersonalShop,
    HiredMerchant,
}

impl CashItemComposeKind {
    const fn label(self, item_id: i32) -> &'static str {
        match self {
            Self::Megaphone if (item_id / 1_000) % 10 == 6 => "Item Megaphone",
            Self::Megaphone => "Megaphone",
            Self::MapleTv => "Maple TV",
            Self::AvatarMegaphone => "Avatar Megaphone",
            Self::PetNameTag => "Pet Name Tag",
            Self::PersonalShop => "Personal Shop",
            Self::HiredMerchant => "Hired Merchant",
        }
    }

    const fn max_chars(self) -> usize {
        match self {
            Self::PetNameTag => 12,
            Self::PersonalShop | Self::HiredMerchant => 30,
            _ => 60,
        }
    }

    const fn max_lines(self, item_id: i32) -> usize {
        match self {
            Self::Megaphone if (item_id / 1_000) % 10 == 7 => 3,
            Self::MapleTv => 5,
            Self::AvatarMegaphone => 4,
            _ => 1,
        }
    }

    const fn has_recipient_field(self, item_id: i32) -> bool {
        match self {
            Self::MapleTv => item_id != 5_075_001 && item_id != 5_075_004,
            _ => false,
        }
    }

    const fn uses_item_attachment(self, item_id: i32) -> bool {
        matches!(self, Self::Megaphone) && (item_id / 1_000) % 10 == 6
    }

    const fn has_whisper_toggle(self, item_id: i32) -> bool {
        matches!(self, Self::Megaphone) && matches!((item_id / 1_000) % 10, 2 | 6 | 7)
    }

    const fn is_item_megaphone(self, item_id: i32) -> bool {
        matches!(self, Self::Megaphone) && (item_id / 1_000) % 10 == 6
    }
}

#[derive(Clone)]
struct CashItemCompose {
    slot: i16,
    item_id: i32,
    kind: CashItemComposeKind,
    lines: Vec<String>,
    recipient: String,
    recipient_prompt_pending: bool,
    whisper: bool,
    attached_item: Option<(openstory_protocol::InventoryType, u16, i32)>,
    awaiting_attachment: bool,
}

impl CashItemCompose {
    fn input_max_chars(&self) -> usize {
        if self.recipient_prompt_pending {
            12
        } else {
            self.kind.max_chars()
        }
    }
}

struct WhisperConversation {
    target: String,
    lines: VecDeque<ChatLine>,
    input: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChatTarget {
    Public,
    Buddy,
    Guild,
    Alliance,
    Party,
}

impl ChatTarget {
    fn next(self) -> Self {
        match self {
            Self::Public => Self::Buddy,
            Self::Buddy => Self::Guild,
            Self::Guild => Self::Alliance,
            Self::Alliance => Self::Party,
            Self::Party => Self::Public,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Public => "Public",
            Self::Buddy => "Buddy",
            Self::Guild => "Guild",
            Self::Alliance => "Alliance",
            Self::Party => "Party",
        }
    }

    const fn multi_chat_type(self) -> Option<openstory_protocol::MultiChatType> {
        match self {
            Self::Public => None,
            Self::Buddy => Some(openstory_protocol::MultiChatType::Buddy),
            Self::Guild => Some(openstory_protocol::MultiChatType::Guild),
            Self::Alliance => Some(openstory_protocol::MultiChatType::Alliance),
            Self::Party => Some(openstory_protocol::MultiChatType::Party),
        }
    }
}

enum ChatCommand {
    PetCommand(i8),
    PetChat(String),
    Whisper { target: String, message: String },
    OpenWhisper(String),
    Find { target: String },
    PartyMessage(String),
    Trade(TradeCommand),
    Party(PartyCommand),
    Buddy(BuddyCommand),
    Alliance(AllianceCommand),
    Guild(GuildCommand),
}

enum TradeCommand {
    Invite(String),
    Accept,
    Decline,
}

enum PartyCommand {
    Create,
    Leave,
    Join(i32),
    Invite(String),
    Expel(String),
    Leader(String),
    Accept,
    Deny,
    List,
}

enum BuddyCommand {
    Add(String),
    ChangeGroup { target: String, group: String },
    Filter(Option<String>),
    Remove(String),
    Accept,
    Decline,
    List,
}

enum AllianceCommand {
    Invite(String),
    Expel(String),
    Leave,
    Notice(String),
    RankTitles([String; 5]),
    Accept,
    Deny,
    List,
}

enum GuildCommand {
    Create(String),
    Invite(String),
    Leave,
    Expel(String),
    MemberRank {
        target: String,
        rank: u8,
    },
    RankTitles([String; 5]),
    Emblem {
        background: i16,
        background_color: i8,
        logo: i16,
        logo_color: i8,
    },
    Notice(String),
    List,
}

#[derive(Clone)]
struct GuildMarkChoice {
    id: i16,
    category: String,
    label: String,
    colors: Vec<i8>,
}

#[derive(Clone)]
enum GuildPanelMode {
    Overview,
    Create {
        name: String,
        notice: Option<String>,
    },
    RankTitles {
        titles: [String; 5],
        selected: usize,
        notice: Option<String>,
    },
    Emblem {
        emblem: openstory_protocol::GuildEmblem,
        selected: usize,
        backgrounds: Vec<GuildMarkChoice>,
        marks: Vec<GuildMarkChoice>,
    },
}

fn parse_chat_command(message: &str) -> Result<Option<ChatCommand>, &'static str> {
    let mut parts = message.split_whitespace();
    let Some(command) = parts.next() else {
        return Ok(None);
    };
    match command.to_ascii_lowercase().as_str() {
        "/petcmd" => {
            let Some(id) = parts
                .next()
                .and_then(|value| value.parse::<i8>().ok())
                .filter(|id| *id >= 0)
            else {
                return Err("Usage: /petcmd <command ID>");
            };
            if parts.next().is_some() {
                return Err("Usage: /petcmd <command ID>");
            }
            Ok(Some(ChatCommand::PetCommand(id)))
        }
        "/pet" => {
            let text = parts.collect::<Vec<_>>().join(" ");
            if text.is_empty() {
                return Err("Usage: /pet <message>");
            }
            Ok(Some(ChatCommand::PetChat(text)))
        }
        "/w" | "/whisper" => {
            let Some(target) = parts.next() else {
                return Err("Usage: /w <character> [message]");
            };
            let message = parts.collect::<Vec<_>>().join(" ");
            if message.is_empty() {
                return Ok(Some(ChatCommand::OpenWhisper(target.to_owned())));
            }
            Ok(Some(ChatCommand::Whisper {
                target: target.to_owned(),
                message,
            }))
        }
        "/find" => {
            let Some(target) = parts.next() else {
                return Err("Usage: /find <character>");
            };
            Ok(Some(ChatCommand::Find {
                target: target.to_owned(),
            }))
        }
        "/pt" => {
            let message = parts.collect::<Vec<_>>().join(" ");
            if message.is_empty() {
                return Err("Usage: /pt <message>");
            }
            Ok(Some(ChatCommand::PartyMessage(message)))
        }
        "/trade" => {
            let Some(action) = parts.next() else {
                return Err("Usage: /trade <character>|accept|decline");
            };
            let command = match action.to_ascii_lowercase().as_str() {
                "accept" => TradeCommand::Accept,
                "decline" | "deny" => TradeCommand::Decline,
                "invite" => {
                    let Some(target) = parts.next() else {
                        return Err("Usage: /trade <character>|accept|decline");
                    };
                    TradeCommand::Invite(target.to_owned())
                }
                _ => TradeCommand::Invite(action.to_owned()),
            };
            Ok(Some(ChatCommand::Trade(command)))
        }
        "/party" => {
            let Some(action) = parts.next() else {
                return Err("Usage: /party create|leave|invite|join|expel|leader|accept|deny|list");
            };
            let command = match action.to_ascii_lowercase().as_str() {
                "create" => PartyCommand::Create,
                "leave" => PartyCommand::Leave,
                "join" => {
                    let Some(party_id) = parts.next().and_then(|value| value.parse().ok()) else {
                        return Err("Usage: /party join <party id>");
                    };
                    PartyCommand::Join(party_id)
                }
                "invite" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /party invite <character>");
                    };
                    PartyCommand::Invite(name.to_owned())
                }
                "expel" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /party expel <character>");
                    };
                    PartyCommand::Expel(name.to_owned())
                }
                "leader" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /party leader <character>");
                    };
                    PartyCommand::Leader(name.to_owned())
                }
                "accept" => PartyCommand::Accept,
                "deny" => PartyCommand::Deny,
                "list" => PartyCommand::List,
                _ => {
                    return Err(
                        "Usage: /party create|leave|invite|join|expel|leader|accept|deny|list",
                    );
                }
            };
            Ok(Some(ChatCommand::Party(command)))
        }
        "/buddy" => {
            let Some(action) = parts.next() else {
                return Err("Usage: /buddy add|group|filter|remove|accept|dismiss|list");
            };
            let command = match action.to_ascii_lowercase().as_str() {
                "add" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /buddy add <character>");
                    };
                    BuddyCommand::Add(name.to_owned())
                }
                "group" => {
                    let Some(target) = parts.next() else {
                        return Err("Usage: /buddy group <character> <group name>");
                    };
                    let group = parts.collect::<Vec<_>>().join(" ");
                    if group.is_empty() {
                        return Err("Usage: /buddy group <character> <group name>");
                    }
                    if group.encode_utf16().count() > 16 {
                        return Err("Buddy group names are limited to 16 UTF-16 code units.");
                    }
                    BuddyCommand::ChangeGroup {
                        target: target.to_owned(),
                        group,
                    }
                }
                "filter" => {
                    let filter = parts.collect::<Vec<_>>().join(" ");
                    if filter.is_empty() {
                        return Err("Usage: /buddy filter all|<group name>");
                    }
                    BuddyCommand::Filter(if filter.eq_ignore_ascii_case("all") {
                        None
                    } else {
                        Some(filter)
                    })
                }
                "remove" | "delete" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /buddy remove <character>");
                    };
                    BuddyCommand::Remove(name.to_owned())
                }
                "accept" => BuddyCommand::Accept,
                "decline" | "deny" | "dismiss" => BuddyCommand::Decline,
                "list" => BuddyCommand::List,
                _ => return Err("Usage: /buddy add|group|filter|remove|accept|dismiss|list"),
            };
            Ok(Some(ChatCommand::Buddy(command)))
        }
        "/alliance" => {
            let Some(action) = parts.next() else {
                return Err(
                    "Usage: /alliance list|invite <guild>|expel <guild>|leave|notice <text>|ranks <r1>|<r2>|<r3>|<r4>|<r5>|accept|deny",
                );
            };
            let command = match action.to_ascii_lowercase().as_str() {
                "invite" => {
                    let Some(guild) = parts.next() else {
                        return Err("Usage: /alliance invite <guild>");
                    };
                    AllianceCommand::Invite(guild.to_owned())
                }
                "expel" => {
                    let Some(guild) = parts.next() else {
                        return Err("Usage: /alliance expel <guild name or id>");
                    };
                    AllianceCommand::Expel(guild.to_owned())
                }
                "leave" => AllianceCommand::Leave,
                "notice" => {
                    let notice = parts.collect::<Vec<_>>().join(" ");
                    if notice.is_empty() {
                        return Err("Usage: /alliance notice <text>");
                    }
                    AllianceCommand::Notice(notice)
                }
                "ranks" => {
                    let rank_text = parts.collect::<Vec<_>>().join(" ");
                    let titles = rank_text.split('|').map(str::trim).collect::<Vec<_>>();
                    if titles.len() != 5 {
                        return Err(
                            "Usage: /alliance ranks <rank 1>|<rank 2>|<rank 3>|<rank 4>|<rank 5>",
                        );
                    }
                    AllianceCommand::RankTitles(std::array::from_fn(|index| {
                        titles[index].to_owned()
                    }))
                }
                "accept" => AllianceCommand::Accept,
                "deny" | "decline" => AllianceCommand::Deny,
                "list" => AllianceCommand::List,
                _ => {
                    return Err(
                        "Usage: /alliance list|invite <guild>|expel <guild>|leave|notice <text>|ranks <r1>|<r2>|<r3>|<r4>|<r5>|accept|deny",
                    );
                }
            };
            Ok(Some(ChatCommand::Alliance(command)))
        }
        "/guild" => {
            let Some(action) = parts.next() else {
                return Err(
                    "Usage: /guild list|create|invite|leave|expel|rank|ranks|emblem|notice",
                );
            };
            let command = match action.to_ascii_lowercase().as_str() {
                "list" => GuildCommand::List,
                "create" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /guild create <3-12 letter name>");
                    };
                    if !(3..=12).contains(&name.len())
                        || !name.bytes().all(|byte| byte.is_ascii_alphabetic())
                    {
                        return Err("Guild names must be 3–12 English letters.");
                    }
                    GuildCommand::Create(name.to_owned())
                }
                "invite" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /guild invite <character>");
                    };
                    GuildCommand::Invite(name.to_owned())
                }
                "leave" => GuildCommand::Leave,
                "expel" => {
                    let Some(name) = parts.next() else {
                        return Err("Usage: /guild expel <member>");
                    };
                    GuildCommand::Expel(name.to_owned())
                }
                "rank" => {
                    let Some(target) = parts.next() else {
                        return Err("Usage: /guild rank <member> <1-5>");
                    };
                    let Some(rank) = parts.next().and_then(|value| value.parse::<u8>().ok()) else {
                        return Err("Usage: /guild rank <member> <1-5>");
                    };
                    if !(1..=5).contains(&rank) {
                        return Err("Guild rank must be between 1 and 5.");
                    }
                    GuildCommand::MemberRank {
                        target: target.to_owned(),
                        rank,
                    }
                }
                "ranks" => {
                    let rank_text = parts.collect::<Vec<_>>().join(" ");
                    let titles = rank_text.split('|').map(str::trim).collect::<Vec<_>>();
                    if titles.len() != 5 {
                        return Err(
                            "Usage: /guild ranks <rank 1>|<rank 2>|<rank 3>|<rank 4>|<rank 5>",
                        );
                    }
                    GuildCommand::RankTitles(std::array::from_fn(|index| titles[index].to_owned()))
                }
                "emblem" => {
                    let Some(background) = parts.next().and_then(|value| value.parse().ok()) else {
                        return Err("Usage: /guild emblem <bg> <bg color> <logo> <logo color>");
                    };
                    let Some(background_color) = parts.next().and_then(|value| value.parse().ok())
                    else {
                        return Err("Usage: /guild emblem <bg> <bg color> <logo> <logo color>");
                    };
                    let Some(logo) = parts.next().and_then(|value| value.parse().ok()) else {
                        return Err("Usage: /guild emblem <bg> <bg color> <logo> <logo color>");
                    };
                    let Some(logo_color) = parts.next().and_then(|value| value.parse().ok()) else {
                        return Err("Usage: /guild emblem <bg> <bg color> <logo> <logo color>");
                    };
                    GuildCommand::Emblem {
                        background,
                        background_color,
                        logo,
                        logo_color,
                    }
                }
                "notice" => {
                    let notice = parts.collect::<Vec<_>>().join(" ");
                    if notice.is_empty() {
                        return Err("Usage: /guild notice <text>");
                    }
                    GuildCommand::Notice(notice)
                }
                _ => {
                    return Err(
                        "Usage: /guild list|create|invite|leave|expel|rank|ranks|emblem|notice",
                    );
                }
            };
            Ok(Some(ChatCommand::Guild(command)))
        }
        _ => Ok(None),
    }
}

fn public_chat_color(chat_type: i8, gm: bool) -> [u8; 3] {
    if gm {
        return [255, 255, 255];
    }
    match chat_type {
        2 => [255, 105, 105],
        3 => [132, 190, 255],
        4 => [255, 222, 112],
        5 => [255, 160, 215],
        6 => [150, 220, 255],
        7 => [135, 230, 150],
        8 => [255, 180, 90],
        9 => [185, 240, 170],
        _ => [238, 232, 214],
    }
}

struct ChatBalloonPart {
    width: usize,
    height: usize,
    origin_x: i32,
    origin_y: i32,
    pixels: Arc<[u8]>,
}

struct ChatBalloonSkin {
    parts: HashMap<&'static str, ChatBalloonPart>,
}

#[derive(Clone, Copy)]
struct DamageGlyph {
    uv: [f32; 4],
    width: f32,
    height: f32,
    origin_x: f32,
    origin_y: f32,
}

struct MapNpcRuntime {
    npc_id: i32,
    maple_tv_anchors: Option<MapleTvAnchors>,
    scripted: bool,
    x: f64,
    y: f64,
    foothold: u16,
    body: PhysicsBody,
    flipped: bool,
    animations: HashMap<NpcMotion, Vec<NpcFrameRuntime>>,
    animation_order: Vec<NpcMotion>,
    imitated_look_sprites: Option<Vec<(usize, SpriteRect)>>,
    random_state: u32,
    motion: NpcMotion,
    frame_index: usize,
    elapsed: Duration,
    quest_mark: NpcQuestMark,
    quest_mark_frames: Vec<NpcQuestMarkFrameRuntime>,
    quest_mark_frame_index: usize,
    quest_mark_elapsed: Duration,
    name_label: Option<(usize, SpriteRect)>,
    function_label: Option<(usize, SpriteRect)>,
}

#[derive(Clone, Copy)]
struct MapleTvAnchors {
    message_x: i16,
    message_y: i16,
    ad_x: i16,
    ad_y: i16,
}

struct MapleTvBroadcastRuntime {
    type_id: u8,
    expires_at: Instant,
    // The broadcast persists across maps, which each have their own sprite table.
    avatar_textures: Vec<GpuTexture>,
    avatar_draws: Vec<(usize, SpriteRect)>,
}

struct MapleTvAnimation {
    frames: Vec<MapleTvAnimationFrame>,
    frame_index: usize,
    elapsed: Duration,
}

struct MapleTvAnimationFrame {
    texture: GpuTexture,
    delay: Duration,
    origin: (i16, i16),
}

impl MapleTvAnimation {
    fn empty() -> Self {
        Self {
            frames: Vec::new(),
            frame_index: 0,
            elapsed: Duration::ZERO,
        }
    }

    fn current(&self) -> Option<&MapleTvAnimationFrame> {
        self.frames.get(self.frame_index)
    }

    /// Advances a one-shot reel and returns true when it reaches its last frame.
    fn advance_once(&mut self, elapsed: Duration) -> bool {
        if self.frames.len() < 2 {
            return false;
        }
        self.elapsed = self.elapsed.saturating_add(elapsed);
        loop {
            let delay = self.frames[self.frame_index].delay;
            if self.elapsed < delay {
                return false;
            }
            self.elapsed = self.elapsed.saturating_sub(delay);
            if self.frame_index + 1 == self.frames.len() {
                self.frame_index = 0;
                self.elapsed = Duration::ZERO;
                return true;
            }
            self.frame_index += 1;
        }
    }

    fn advance_loop(&mut self, elapsed: Duration) {
        if self.frames.len() < 2 {
            return;
        }
        let cycle_nanos = self.frames.iter().fold(0_u128, |total, frame| {
            total.saturating_add(frame.delay.as_nanos())
        });
        if cycle_nanos == 0 {
            return;
        }
        let mut phase_nanos =
            self.elapsed.as_nanos().saturating_add(elapsed.as_nanos()) % cycle_nanos;
        self.frame_index = 0;
        for (index, frame) in self.frames.iter().enumerate() {
            let delay_nanos = frame.delay.as_nanos();
            if phase_nanos < delay_nanos {
                self.frame_index = index;
                break;
            }
            phase_nanos -= delay_nanos;
            self.frame_index = (index + 1) % self.frames.len();
        }
        self.elapsed = Duration::new(
            (phase_nanos / 1_000_000_000) as u64,
            (phase_nanos % 1_000_000_000) as u32,
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum NpcMotion {
    Stand,
    Move,
    Say,
    Other(String),
}

impl NpcMotion {
    fn from_state_name(name: String) -> Self {
        match name.as_str() {
            "stand" => Self::Stand,
            "move" => Self::Move,
            "say" => Self::Say,
            _ => Self::Other(name),
        }
    }

    fn is_walking(&self) -> bool {
        match self {
            Self::Move => true,
            Self::Other(name) => name == "walk",
            Self::Stand | Self::Say => false,
        }
    }

    fn state_name(&self) -> &str {
        match self {
            Self::Stand => "stand",
            Self::Move => "move",
            Self::Say => "say",
            Self::Other(name) => name,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum NpcQuestMark {
    #[default]
    None,
    Available,
    InProgress,
    Complete,
}

impl MapNpcRuntime {
    fn frames(&self) -> &[NpcFrameRuntime] {
        self.animations
            .get(&self.motion)
            .or_else(|| self.animations.get(&NpcMotion::Stand))
            .or_else(|| {
                self.animation_order
                    .first()
                    .and_then(|motion| self.animations.get(motion))
            })
            .map_or(&[], Vec::as_slice)
    }

    fn set_motion(&mut self, motion: NpcMotion) {
        if self.motion != motion {
            let walking = motion.is_walking();
            self.motion = motion;
            self.frame_index = 0;
            self.elapsed = Duration::ZERO;
            if walking {
                self.body.horizontal_speed = if self.flipped { 1.0 } else { -1.0 };
                self.body.flags.turn_at_edges = true;
            } else {
                self.body.horizontal_speed = 0.0;
                self.body.flags.turn_at_edges = false;
            }
        }
    }

    fn next_random_motion(&mut self) -> Option<NpcMotion> {
        if self.animation_order.is_empty() {
            return None;
        }
        // Keep the legacy random state changes deterministic per spawned NPC. This
        // avoids syncing or platform-specific RNG while still varying the stance.
        let mut value = self.random_state;
        value ^= value << 13;
        value ^= value >> 17;
        value ^= value << 5;
        self.random_state = value.max(1);
        self.animation_order
            .get(value as usize % self.animation_order.len())
            .cloned()
    }
}

struct NpcFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

struct MapHiredMerchantRuntime {
    object_id: i32,
    x: f64,
    y: f64,
    owner_name: String,
    description: String,
    skin: u8,
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
    sign: Option<(usize, SpriteRect)>,
    label: Option<(usize, SpriteRect)>,
    visitors: i8,
    visitor_capacity: i8,
}

struct NpcQuestMarkFrameRuntime {
    delay: Duration,
    sprites: Vec<(usize, SpriteRect)>,
}

struct NpcFrameAsset {
    motion: NpcMotion,
    delay_ms: u16,
    sprites: Range<usize>,
}

struct NpcQuestMarkFrameAsset {
    delay_ms: u16,
    sprites: Range<usize>,
}

#[derive(Clone, Copy)]
struct NpcTraits {
    scripted: bool,
}

type NpcInlineIcons = HashMap<char, (u32, u32, Arc<[u8]>)>;
static EMPTY_NPC_INLINE_ICONS: std::sync::LazyLock<NpcInlineIcons> =
    std::sync::LazyLock::new(NpcInlineIcons::new);
const UI_GLYPH_CACHE_ENTRIES: usize = 8192;
const UI_GLYPH_CACHE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct UiGlyphKey {
    font_hash: usize,
    character: char,
    size_bits: u32,
}

#[derive(Clone)]
struct UiGlyphRaster {
    metrics: fontdue::Metrics,
    coverage: Arc<[u8]>,
}

#[derive(Default)]
struct UiGlyphCache {
    values: HashMap<UiGlyphKey, UiGlyphRaster>,
    insertion_order: VecDeque<UiGlyphKey>,
    cached_bytes: usize,
}

static UI_GLYPH_CACHE: LazyLock<Mutex<UiGlyphCache>> =
    LazyLock::new(|| Mutex::new(UiGlyphCache::default()));

/// Cache regular and bold faces independently with bounded retained memory.
fn rasterize_ui_glyph(
    font: &fontdue::Font,
    character: char,
    size: f32,
) -> (fontdue::Metrics, Arc<[u8]>) {
    let key = UiGlyphKey {
        font_hash: font.file_hash(),
        character,
        size_bits: size.to_bits(),
    };
    if let Some(glyph) = UI_GLYPH_CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .values
        .get(&key)
        .cloned()
    {
        return (glyph.metrics, glyph.coverage);
    }

    let (metrics, coverage): (_, Vec<u8>) = font.rasterize(character, size);
    let coverage: Arc<[u8]> = coverage.into();
    if coverage.len() <= UI_GLYPH_CACHE_BYTES {
        let mut cache = UI_GLYPH_CACHE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(glyph) = cache.values.get(&key) {
            return (glyph.metrics, glyph.coverage.clone());
        }
        while cache.values.len() >= UI_GLYPH_CACHE_ENTRIES
            || cache.cached_bytes.saturating_add(coverage.len()) > UI_GLYPH_CACHE_BYTES
        {
            let Some(evicted) = cache.insertion_order.pop_front() else {
                break;
            };
            if let Some(glyph) = cache.values.remove(&evicted) {
                cache.cached_bytes = cache.cached_bytes.saturating_sub(glyph.coverage.len());
            }
        }
        if cache.values.len() < UI_GLYPH_CACHE_ENTRIES
            && cache.cached_bytes.saturating_add(coverage.len()) <= UI_GLYPH_CACHE_BYTES
        {
            cache.insertion_order.push_back(key);
            cache.cached_bytes += coverage.len();
            cache.values.insert(
                key,
                UiGlyphRaster {
                    metrics,
                    coverage: coverage.clone(),
                },
            );
        }
    }
    (metrics, coverage)
}

struct NpcDialogueUi {
    state: openstory_protocol::NpcDialogue,
    local_quest: Option<LocalQuestConversation>,
    local_menu: Vec<NpcMenuAction>,
    text: String,
    visible_text_chars: usize,
    reveal_elapsed: Duration,
    text_scroll: usize,
    text_max_scroll: usize,
    text_view_height: usize,
    inline_icons: NpcInlineIcons,
    selections: Vec<(i32, String)>,
    selected_selection: usize,
    first_visible_selection: usize,
    hovered_selection: Option<usize>,
    input: String,
    number_input_selected: bool,
    texture: GpuTexture,
    panel: SpriteRect,
    texture_panel: SpriteRect,
    buttons: Vec<NpcDialogueButton>,
}

#[derive(Clone, Copy)]
enum NpcDialogueScrollTarget {
    Text,
    Selection,
}

#[derive(Clone, Copy)]
struct NpcDialogueScrollDrag {
    target: NpcDialogueScrollTarget,
    grab_offset: f32,
}

struct LocalQuestConversation {
    pages: Vec<String>,
    page: usize,
    request: Option<Vec<u8>>,
    accepted_pages: Vec<String>,
    questions: HashMap<usize, LocalQuestQuestion>,
    feedback: Option<String>,
}

struct LocalQuestQuestion {
    answer: i32,
    incorrect: HashMap<i32, String>,
}

#[derive(Clone, Copy)]
struct NpcQuestChoice {
    quest_id: i16,
    side: u8,
    ready: bool,
}

#[derive(Clone, Copy)]
enum NpcMenuAction {
    Quest(NpcQuestChoice),
    QuestReward(NpcQuestChoice, i16),
    Talk(i32),
}

#[derive(Debug, PartialEq, Eq)]
enum LocalQuestStep {
    Close(Option<Vec<u8>>),
    Show(Option<Vec<u8>>),
}

impl LocalQuestConversation {
    fn message_type(&self) -> i8 {
        if self.feedback.is_some() {
            return 0;
        }
        if self.questions.contains_key(&self.page) {
            return 4;
        }
        if self.page + 1 < self.pages.len() {
            if self.page == 0 { 5 } else { 6 }
        } else if self.request.is_some() {
            12
        } else {
            0
        }
    }

    fn respond(&mut self, response: i8) -> LocalQuestStep {
        self.advance(response, false)
    }

    fn advance(&mut self, response: i8, answered: bool) -> LocalQuestStep {
        if response < 0 || (response == 0 && self.message_type() != 6) {
            return LocalQuestStep::Close(None);
        }
        if self.feedback.take().is_some() || (!answered && self.questions.contains_key(&self.page))
        {
            return LocalQuestStep::Show(None);
        }
        if response == 0 {
            self.page = self.page.saturating_sub(1);
        } else if self.page + 1 < self.pages.len() {
            self.page += 1;
        } else {
            let request = self.request.take();
            if self.accepted_pages.is_empty() {
                return LocalQuestStep::Close(request);
            }
            self.pages = std::mem::take(&mut self.accepted_pages);
            self.questions.clear();
            self.page = 0;
            return LocalQuestStep::Show(request);
        }
        LocalQuestStep::Show(None)
    }

    fn select(&mut self, selection: i32) -> LocalQuestStep {
        let Some(question) = self.questions.get(&self.page) else {
            return LocalQuestStep::Show(None);
        };
        if selection != question.answer {
            self.feedback = Some(
                question
                    .incorrect
                    .get(&selection)
                    .cloned()
                    .unwrap_or_else(|| "Please try that question again.".to_owned()),
            );
            return LocalQuestStep::Show(None);
        }
        self.advance(1, true)
    }
}

struct StorageUi {
    state: openstory_protocol::StorageSnapshot,
    tab: openstory_protocol::InventoryType,
    storage_scroll: usize,
    inventory_scroll: usize,
    selected_storage: Option<(openstory_protocol::InventoryType, u16, i32)>,
    selected_inventory: Option<(openstory_protocol::InventoryType, u16, i32)>,
    meso_input: String,
    meso_focused: bool,
    notice: Option<String>,
    close_when_transfer_finishes: bool,
}

struct HiredMerchantRoomUi {
    state: openstory_protocol::HiredMerchantRoom,
    selected_item: Option<usize>,
    item_scroll: usize,
    chat_input: String,
    chat_focused: bool,
    stock_source: Option<HiredMerchantStockSource>,
    stock_price: String,
    notice: Option<String>,
}

#[derive(Clone, Copy)]
struct HiredMerchantStockSource {
    inventory_type: openstory_protocol::InventoryType,
    slot: u16,
    item_id: i32,
    count: u16,
}

struct TradeRoomUi {
    self_slot: u8,
    partner: Option<openstory_protocol::TradeParticipant>,
    own_items: Vec<Option<TradeRoomItem>>,
    partner_items: Vec<Option<TradeRoomItem>>,
    own_meso: i32,
    partner_meso: i32,
    own_confirmed: bool,
    partner_confirmed: bool,
    chat_lines: VecDeque<String>,
    chat_input: String,
    chat_focused: bool,
    meso_input: String,
    meso_focused: bool,
    pending_item: Option<TradeStockSource>,
    quantity_input: String,
    notice: Option<String>,
}

#[derive(Clone)]
struct TradeRoomItem {
    item_id: i32,
    quantity: i16,
}

struct CharacterInfoUi {
    name: String,
    look: Option<openstory_protocol::CharacterLook>,
    wishlist_offset: usize,
    show_wishlist: bool,
    show_item_panel: bool,
    show_pet_info: bool,
    selected_pet: usize,
    info: openstory_protocol::CharacterInfoReply,
    info_available: bool,
    fame_pending: bool,
}

#[derive(Clone, Copy)]
struct TradeStockSource {
    inventory_type: openstory_protocol::InventoryType,
    inventory_slot: u16,
    trade_slot: u8,
    item_id: i32,
    max_quantity: i16,
}

struct PendingTradeInvite {
    inviter: String,
    room_id: i32,
}

struct OwlSearchUi {
    slot: i16,
    item_id: i32,
    query: String,
    top_item_ids: Vec<i32>,
    top_items_loaded: bool,
    results: Vec<openstory_protocol::OwlShopResult>,
    result_item_id: Option<i32>,
    selected_result: Option<usize>,
    result_offset: usize,
    notice: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InventoryDropStep {
    ConfirmUntradable,
    Quantity,
    Blocked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InventoryQuantityAction {
    Drop,
    DropMesos,
    StorageStore,
    StorageTake,
}

struct InventoryDropPrompt {
    action: InventoryQuantityAction,
    inventory_type: openstory_protocol::InventoryType,
    slot: u16,
    item_id: i32,
    max_quantity: u16,
    quantity: QuantityInput,
    step: InventoryDropStep,
    notice: Option<String>,
}

impl InventoryDropPrompt {
    fn minimum(&self) -> u16 {
        if self.action == InventoryQuantityAction::DropMesos {
            openstory_protocol::MIN_MESO_DROP
        } else {
            1
        }
    }
}

fn meso_drop_maximum(balance: i64) -> u16 {
    balance.clamp(0, i64::from(openstory_protocol::MAX_MESO_DROP)) as u16
}

fn item_drop_maximum(count: u16) -> u16 {
    // The v83 inventory move packet encodes the quantity as a signed short.
    count.min(i16::MAX as u16)
}

struct PendingStorageRestore {
    inventory_type: openstory_protocol::InventoryType,
    item_id: i32,
    full_quantity: u16,
    keep_quantity: u16,
    before_counts: HashMap<u16, u16>,
}

#[derive(Clone, Debug)]
struct CashShopProduct {
    sn: i32,
    item_id: i32,
    name: String,
    price: i32,
    count: u16,
    period: i32,
    gender: i32,
    priority: i32,
}

struct CashShopUi {
    entered: bool,
    view: CashShopView,
    category: usize,
    subcategory: usize,
    inventory_tab: usize,
    preview_background: usize,
    page: usize,
    cash_inventory_scroll_row: usize,
    locker_scroll_row: usize,
    preview_jump_elapsed: Option<Duration>,
    preview_x: f32,
    preview_y: f32,
    preview_facing_right: bool,
    preview_on_ladder: bool,
    preview_motion: AvatarMotion,
    preview_frame_index: usize,
    preview_frame_elapsed: Duration,
    preview_pet_frame_index: usize,
    preview_pet_frame_elapsed: Duration,
    preview_left_held: bool,
    preview_right_held: bool,
    preview_up_held: bool,
    preview_down_held: bool,
    preview_move_direction: i8,
    selected_sn: Option<i32>,
    try_on_items: BTreeMap<i8, i32>,
    try_on_pet_equipment: Option<i32>,
    try_on_pet_label_ring: bool,
    try_on_pet_quote_ring: bool,
    query: String,
    search_focused: bool,
    key_text_for_ime_dedup: Option<String>,
    coupon_code: String,
    coupon_focused: bool,
    coupon_open: bool,
    coupon_pending: bool,
    currency: usize,
    balances: [i32; 3],
    locker: Vec<openstory_protocol::CashShopItem>,
    locker_slots: u16,
    character_slots: u16,
    pending_withdrawal: Option<i64>,
    pending_nx_charge: bool,
    pending_cash_query: bool,
    confirmation: bool,
    expand_slots: Option<usize>,
    preview_remove_all: bool,
    notice: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum CashShopView {
    #[default]
    Catalog,
    Locker,
}

struct GuildBbsUi {
    page: usize,
    total_threads: usize,
    notice: Option<openstory_protocol::BbsThread>,
    threads: Vec<openstory_protocol::BbsThread>,
    thread: Option<openstory_protocol::BbsThreadView>,
    draft: Option<GuildBbsDraft>,
    reply_input: String,
    reply_focused: bool,
    confirm_delete: bool,
    feedback: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GuildBbsDraftFocus {
    Title,
    Content,
}

struct GuildBbsDraft {
    title: String,
    content: String,
    is_notice: bool,
    focus: GuildBbsDraftFocus,
}

#[derive(Default)]
struct FamilyUiState {
    info: Option<openstory_protocol::FamilyInfo>,
    chart: Option<openstory_protocol::FamilyChart>,
    privileges: Vec<openstory_protocol::FamilyPrivilege>,
    selected_ability: usize,
    selected_member: Option<i32>,
    notice: Option<String>,
    input: Option<FamilyInput>,
    confirm_leave: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FamilyInputKind {
    InviteJunior,
    EditPrecepts,
}

struct FamilyInput {
    kind: FamilyInputKind,
    text: String,
    key_text_for_ime_dedup: Option<String>,
}

impl CashShopUi {
    fn new() -> Self {
        Self {
            entered: false,
            view: CashShopView::Catalog,
            category: 0,
            subcategory: 0,
            inventory_tab: 0,
            preview_background: 0,
            page: 0,
            cash_inventory_scroll_row: 0,
            locker_scroll_row: 0,
            preview_jump_elapsed: None,
            preview_x: cash_shop_ui::PREVIEW_START_X,
            preview_y: cash_shop_ui::PREVIEW_FLOOR_Y,
            preview_facing_right: false,
            preview_on_ladder: false,
            preview_motion: AvatarMotion::Stand,
            preview_frame_index: 0,
            preview_frame_elapsed: Duration::ZERO,
            preview_pet_frame_index: 0,
            preview_pet_frame_elapsed: Duration::ZERO,
            preview_left_held: false,
            preview_right_held: false,
            preview_up_held: false,
            preview_down_held: false,
            preview_move_direction: 0,
            selected_sn: None,
            try_on_items: BTreeMap::new(),
            try_on_pet_equipment: None,
            try_on_pet_label_ring: false,
            try_on_pet_quote_ring: false,
            query: String::new(),
            search_focused: false,
            key_text_for_ime_dedup: None,
            coupon_code: String::new(),
            coupon_focused: false,
            coupon_open: false,
            coupon_pending: false,
            currency: 0,
            balances: [0; 3],
            locker: Vec::new(),
            locker_slots: 0,
            character_slots: 0,
            pending_withdrawal: None,
            pending_nx_charge: false,
            pending_cash_query: false,
            confirmation: false,
            expand_slots: None,
            preview_remove_all: false,
            notice: Some("Connecting to the Cash Shop…".to_owned()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum QuestLogTab {
    #[default]
    Active,
    Available,
    Completed,
}

#[derive(Clone, Copy)]
struct NpcDialogueButton {
    rect: SpriteRect,
    action: NpcDialogueAction,
}

#[derive(Clone, Copy)]
enum NpcDialogueAction {
    More(i8),
    Select(i32),
    SubmitText,
    SubmitStyle,
    SubmitNumber,
    AdjustNumber(i32),
}

struct MapDropRuntime {
    item_id: i32,
    owner_id: i32,
    required_level: Option<i64>,
    meso: bool,
    pet_pickup_blocked: bool,
    x: f64,
    y: f64,
    destination_x: f64,
    destination_y: f64,
    body: PhysicsBody,
    frames: Vec<DropFrameRuntime>,
    frame_index: usize,
    frame_elapsed: Duration,
    motion: DropMotion,
    pickup_attempt: Option<Instant>,
    pet_pickup_attempt: Option<Instant>,
}

#[derive(Clone, Copy)]
struct LootDropSnapshot {
    object_id: i32,
    item_id: i32,
    required_level: Option<i64>,
    meso: bool,
    pet_pickup_blocked: bool,
    x: f64,
    y: f64,
    picked_up: bool,
    pickup_attempt: Option<Instant>,
    pet_pickup_attempt: Option<Instant>,
}

#[derive(Clone, Debug, Default)]
struct PetLootFilterSnapshot {
    ignored_item_ids: Arc<HashSet<i32>>,
    ignore_meso: bool,
    ignore_below_level_equipment: bool,
    player_level: u8,
}

impl PetLootFilterSnapshot {
    fn ignores(&self, drop: &LootDropSnapshot) -> bool {
        drop.pet_pickup_blocked
            || (drop.meso && self.ignore_meso)
            || self.ignored_item_ids.contains(&drop.item_id)
            || (self.ignore_below_level_equipment
                && drop
                    .required_level
                    .is_some_and(|required| required < i64::from(self.player_level)))
    }
}

#[derive(Clone)]
struct LootPetSnapshot {
    failed_drops: HashSet<i32>,
    slot: u8,
    unique_id: i32,
    x: f64,
    y: f64,
}

#[derive(Clone, Copy)]
struct PetLootDecision {
    slot: u8,
    unique_id: i32,
    pickup: Option<i32>,
    target: Option<(i32, f64, f64)>,
}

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

enum LootSearchRequest {
    Player {
        player: (f64, f64),
        drops: Vec<LootDropSnapshot>,
        now: Instant,
    },
    Pets {
        player: (f64, f64),
        target_range: f64,
        pets: Vec<LootPetSnapshot>,
        drops: Vec<LootDropSnapshot>,
        inventory_has_space: [bool; 5],
        filter: PetLootFilterSnapshot,
        now: Instant,
    },
}

enum LootSearchResult {
    Player(Option<(i32, (f64, f64))>),
    Pets(Vec<PetLootDecision>),
}

struct LootSearchWorker {
    requests: Option<std::sync::mpsc::Sender<LootSearchRequest>>,
    results: std::sync::mpsc::Receiver<LootSearchResult>,
    player_pending: bool,
    pet_pending: bool,
    pet_result_stale: bool,
    player_result: Option<Option<(i32, (f64, f64))>>,
    pet_result: Option<Vec<PetLootDecision>>,
}

impl LootSearchWorker {
    fn new() -> Self {
        let (request_sender, request_receiver) = std::sync::mpsc::channel();
        let (result_sender, result_receiver) = std::sync::mpsc::channel();
        let request_sender = match std::thread::Builder::new()
            .name("map-loot-search".to_owned())
            .spawn(move || loot_search_worker(request_receiver, result_sender))
        {
            Ok(_) => Some(request_sender),
            Err(error) => {
                eprintln!("OpenStoryRS: could not start loot search worker: {error}");
                None
            }
        };
        Self {
            requests: request_sender,
            results: result_receiver,
            player_pending: false,
            pet_pending: false,
            pet_result_stale: false,
            player_result: None,
            pet_result: None,
        }
    }

    fn poll(&mut self) {
        while let Ok(result) = self.results.try_recv() {
            match result {
                LootSearchResult::Player(candidate) => {
                    self.player_pending = false;
                    self.player_result = Some(candidate);
                }
                LootSearchResult::Pets(decisions) => {
                    self.pet_pending = false;
                    if !std::mem::take(&mut self.pet_result_stale) {
                        self.pet_result = Some(decisions);
                    }
                }
            }
        }
    }

    fn request_player(&mut self, request: LootSearchRequest) {
        if self.player_pending {
            return;
        }
        let Some(requests) = self.requests.as_ref() else {
            return;
        };
        if requests.send(request).is_ok() {
            self.player_pending = true;
        }
    }

    fn request_pets(&mut self, request: LootSearchRequest) -> bool {
        if self.pet_pending {
            return false;
        }
        let Some(requests) = self.requests.as_ref() else {
            return false;
        };
        if requests.send(request).is_ok() {
            self.pet_pending = true;
            true
        } else {
            false
        }
    }

    fn take_player_result(&mut self) -> Option<Option<(i32, (f64, f64))>> {
        self.player_result.take()
    }

    fn take_pet_result(&mut self) -> Option<Vec<PetLootDecision>> {
        self.pet_result.take()
    }

    fn invalidate_pet_search(&mut self) {
        self.pet_result = None;
        self.pet_result_stale = self.pet_pending;
    }
}

fn loot_search_worker(
    requests: std::sync::mpsc::Receiver<LootSearchRequest>,
    results: std::sync::mpsc::Sender<LootSearchResult>,
) {
    while let Ok(request) = requests.recv() {
        let result = match request {
            LootSearchRequest::Player { player, drops, now } => {
                LootSearchResult::Player(search_player_drop(player, &drops, now))
            }
            LootSearchRequest::Pets {
                player,
                target_range,
                pets,
                drops,
                inventory_has_space,
                filter,
                now,
            } => LootSearchResult::Pets(search_pet_drops(
                player,
                target_range,
                &pets,
                &drops,
                inventory_has_space,
                &filter,
                now,
            )),
        };
        if results.send(result).is_err() {
            break;
        }
    }
}

fn drop_can_fit_inventory(drop: &LootDropSnapshot, inventory_has_space: [bool; 5]) -> bool {
    if drop.meso {
        return true;
    }
    let has_space = inventory_has_space.into_iter().any(|available| available);
    // A first request may still merge into an existing stack. If the server
    // leaves the drop on the map, don't keep retrying it while every item tab
    // is full. A changed inventory snapshot makes it eligible again.
    has_space || drop.pet_pickup_attempt.is_none()
}

fn drop_pickup_is_available(drop: &LootDropSnapshot, now: Instant) -> bool {
    !drop.picked_up
        && drop
            .pickup_attempt
            .is_none_or(|last| now.saturating_duration_since(last) >= Duration::from_secs(2))
}

fn search_player_drop(
    player: (f64, f64),
    drops: &[LootDropSnapshot],
    now: Instant,
) -> Option<(i32, (f64, f64))> {
    drops
        .iter()
        .filter(|drop| {
            drop_pickup_is_available(drop, now)
                && player.0 >= drop.x
                && player.0 <= drop.x + 32.0
                && player.1 >= drop.y
                && player.1 <= drop.y + 32.0
        })
        .min_by(|left, right| {
            let left_distance =
                (left.x + 16.0 - player.0).powi(2) + (left.y + 16.0 - player.1).powi(2);
            let right_distance =
                (right.x + 16.0 - player.0).powi(2) + (right.y + 16.0 - player.1).powi(2);
            left_distance
                .total_cmp(&right_distance)
                .then_with(|| left.object_id.cmp(&right.object_id))
        })
        .map(|drop| (drop.object_id, (drop.x, drop.y)))
}

fn search_pet_drops(
    player: (f64, f64),
    target_range: f64,
    pets: &[LootPetSnapshot],
    drops: &[LootDropSnapshot],
    inventory_has_space: [bool; 5],
    filter: &PetLootFilterSnapshot,
    now: Instant,
) -> Vec<PetLootDecision> {
    let mut decisions = Vec::with_capacity(pets.len());
    let mut reserved = HashSet::new();

    for pet in pets {
        let available = drops.iter().filter(|drop| {
            !drop.picked_up
                && !pet.failed_drops.contains(&drop.object_id)
                && !reserved.contains(&drop.object_id)
                && !filter.ignores(drop)
                && drop_can_fit_inventory(drop, inventory_has_space)
                && drop.pet_pickup_attempt.is_none_or(|last| {
                    now.saturating_duration_since(last) >= Duration::from_secs(2)
                })
        });
        let mut pickup: Option<(f64, i32)> = None;
        let mut nearest: Option<(f64, i32, f64, f64)> = None;

        for drop in available {
            let pet_dx = (drop.x - pet.x).abs();
            let pet_dy = (drop.y - pet.y).abs();
            if pet_dx <= PET_PICKUP_HORIZONTAL_RANGE && pet_dy <= PET_PICKUP_VERTICAL_RANGE {
                let distance = pet_dx + pet_dy;
                if pickup.is_none_or(|(best_distance, best_id)| {
                    distance < best_distance
                        || (distance == best_distance && drop.object_id < best_id)
                }) {
                    pickup = Some((distance, drop.object_id));
                }
            }
            if pet_loot_target_in_range(player, drop.x, drop.y, target_range) {
                let distance = pet_dx + pet_dy;
                if nearest.is_none_or(|(best_distance, best_id, _, _)| {
                    distance < best_distance
                        || (distance == best_distance && drop.object_id < best_id)
                }) {
                    nearest = Some((distance, drop.object_id, drop.x, drop.y));
                }
            }
        }

        let (pickup_id, target) = if let Some((_, pickup_id)) = pickup {
            reserved.insert(pickup_id);
            let next_target = drops
                .iter()
                .filter(|drop| {
                    !drop.picked_up
                        && !pet.failed_drops.contains(&drop.object_id)
                        && !reserved.contains(&drop.object_id)
                        && !filter.ignores(drop)
                        && drop_can_fit_inventory(drop, inventory_has_space)
                        && drop.pet_pickup_attempt.is_none_or(|last| {
                            now.saturating_duration_since(last) >= Duration::from_secs(2)
                        })
                        && pet_loot_target_in_range(player, drop.x, drop.y, target_range)
                })
                .min_by(|left, right| {
                    let left_distance = (left.x - pet.x).abs() + (left.y - pet.y).abs();
                    let right_distance = (right.x - pet.x).abs() + (right.y - pet.y).abs();
                    left_distance
                        .total_cmp(&right_distance)
                        .then_with(|| left.object_id.cmp(&right.object_id))
                })
                .map(|drop| (drop.object_id, drop.x, drop.y));
            if let Some((target_id, _, _)) = next_target {
                reserved.insert(target_id);
            }
            (Some(pickup_id), next_target)
        } else if let Some((_, target_id, x, y)) = nearest {
            reserved.insert(target_id);
            (None, Some((target_id, x, y)))
        } else {
            (None, None)
        };

        decisions.push(PetLootDecision {
            slot: pet.slot,
            unique_id: pet.unique_id,
            pickup: pickup_id,
            target,
        });
    }

    decisions
}

fn inventory_has_free_slots(
    inventory: Option<&openstory_protocol::InventorySnapshot>,
) -> [bool; 5] {
    let Some(inventory) = inventory else {
        return [true; 5];
    };
    let mut occupied: [HashSet<u16>; 5] = std::array::from_fn(|_| HashSet::new());
    for item in &inventory.items {
        let index = match item.inventory_type {
            openstory_protocol::InventoryType::Equip => Some(0),
            openstory_protocol::InventoryType::Use => Some(1),
            openstory_protocol::InventoryType::Setup => Some(2),
            openstory_protocol::InventoryType::Etc => Some(3),
            openstory_protocol::InventoryType::Cash => Some(4),
            openstory_protocol::InventoryType::Equipped => None,
        };
        if let Some(index) = index
            && item.slot > 0
            && item.slot <= u16::from(inventory.slot_maxima[index])
        {
            occupied[index].insert(item.slot);
        }
    }
    std::array::from_fn(|index| occupied[index].len() < usize::from(inventory.slot_maxima[index]))
}

struct DropFrameRuntime {
    delay: Duration,
    sprite: (usize, SpriteRect),
}

struct DropFrameAsset {
    delay_ms: u16,
    sprite_index: usize,
}

enum DropMotion {
    Falling {
        elapsed: Duration,
    },
    Floating {
        phase: f64,
    },
    PickedUp {
        mode: i8,
        looter_id: Option<i32>,
        elapsed: Duration,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum MobMotion {
    Move,
    Stand,
    Jump,
    Hit,
    Die,
    Regen,
    Attack(u8),
    Skill(u8),
}

fn mob_motion_for_stance(stance: u8) -> MobMotion {
    match stance & !1 {
        0 | 2 => MobMotion::Move,
        6 => MobMotion::Jump,
        8 => MobMotion::Hit,
        10 => MobMotion::Die,
        _ => MobMotion::Stand,
    }
}

fn mob_motion_for_action(action: i8) -> Option<MobMotion> {
    let action = u8::try_from(action).ok()?;
    match action {
        24..=41 => Some(MobMotion::Attack((action - 24) / 2 + 1)),
        42..=59 => Some(MobMotion::Skill((action - 42) / 2 + 1)),
        _ => None,
    }
}

fn first_mob_motion(
    animations: &HashMap<MobMotion, Vec<MobFrameRuntime>>,
    desired: MobMotion,
) -> Option<MobMotion> {
    if animations
        .get(&desired)
        .is_some_and(|frames| !frames.is_empty())
    {
        return Some(desired);
    }
    [
        MobMotion::Stand,
        MobMotion::Move,
        MobMotion::Jump,
        MobMotion::Hit,
    ]
    .into_iter()
    .find(|motion| {
        animations
            .get(motion)
            .is_some_and(|frames| !frames.is_empty())
    })
}

struct MobFrameRuntime {
    delay: Duration,
    head_offset: Option<(f32, f32)>,
    sprites: Vec<(usize, SpriteRect)>,
}

struct MobFrameAsset {
    motion: MobMotion,
    delay_ms: u16,
    head_offset: Option<(f32, f32)>,
    sprites: Range<usize>,
}

fn mob_head_offset(mob: &MapMobRuntime, frame: &MobFrameRuntime) -> (f32, f32) {
    if let Some((x, y)) = frame.head_offset {
        let flipped = !mob.no_flip && (mob.server_flip != mob.faces_right);
        return (if flipped { -x } else { x }, y);
    }
    frame
        .sprites
        .iter()
        .fold(None, |bounds: Option<(f32, f32, f32)>, (_, rect)| {
            Some(match bounds {
                Some((top, left, right)) => (
                    top.min(rect.y),
                    left.min(rect.x),
                    right.max(rect.x + rect.width),
                ),
                None => (rect.y, rect.x, rect.x + rect.width),
            })
        })
        .map_or((0.0, 0.0), |(top, left, right)| {
            ((left + right) * 0.5 - 512.0, top - GAMEPLAY_CAMERA_CENTER_Y)
        })
}

const MOB_NAMEPLATE_DURATION: Duration = Duration::from_secs(4);

struct MapMobRuntime {
    mob_id: i32,
    x: f64,
    y: f64,
    body: PhysicsBody,
    foothold: u16,
    control_mode: i8,
    server_flip: bool,
    no_flip: bool,
    faces_right: bool,
    traits: MobTraits,
    motion: MobMotion,
    server_stance: u8,
    frame_index: usize,
    elapsed: Duration,
    animations: HashMap<MobMotion, Vec<MobFrameRuntime>>,
    doom_animations: Option<(Arc<HashMap<MobMotion, Vec<MobFrameRuntime>>>, bool, bool)>,
    skill_actions: HashMap<(u8, u8), (u8, i8)>,
    combat: MobCombatRuntime,
    nameplate: Option<(usize, SpriteRect)>,
    hit_effects: Vec<MapMobHitEffect>,
    dying: bool,
    fade_remaining: Option<Duration>,
    fade_in_remaining: Option<Duration>,
    hp_percent: Option<u8>,
    hp_updated_at: Option<Instant>,
    hp_bar_remaining: Duration,
    statuses: HashSet<(openstory_protocol::MobStatusMaskGroup, u32)>,
    control_acked: bool,
    movement_dirty: bool,
    ai_counter: u16,
    pursuit_edge_backoff: u8,
    random_state: u32,
    fly_direction: i8,
    jump_origin_foothold: Option<u16>,
    return_foothold: Option<u16>,
    nameplate_remaining: Duration,
}

struct MagnetPull {
    target_x: f64,
    remaining: Duration,
    report_ticks: u8,
}

struct MapSummonRuntime {
    owner_id: i32,
    skill_id: i32,
    skill_level: i8,
    x: f64,
    y: f64,
    body: PhysicsBody,
    stance: u8,
    movement_type: u8,
    attacks: bool,
    puppet_hit_cooldown: Duration,
    attack_frames: Vec<ProjectileFrameRuntime>,
    attack_hit_effects: Arc<Vec<SkillHitEffectAnimation>>,
    attack_projectile: Vec<ProjectileFrameRuntime>,
    attack_spec: Option<SummonAttackSpec>,
    attack_cooldown: Duration,
    movement_ticks: u8,
    last_sent_movement: Option<(i16, i16, u8)>,
    attack_playing: bool,
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

impl MapSummonRuntime {
    fn active_frames(&self) -> &[ProjectileFrameRuntime] {
        if self.attack_playing && !self.attack_frames.is_empty() {
            &self.attack_frames
        } else {
            &self.frames
        }
    }

    fn start_attack(&mut self, direction: u8) {
        // Summon attack packets use 1 for right and 0 for left, while the
        // stance byte uses even values for a horizontally flipped sprite.
        self.stance = direction ^ 1;
        if !self.attack_frames.is_empty() {
            self.attack_playing = true;
            self.frame_index = 0;
            self.elapsed = Duration::ZERO;
        }
    }
}

struct MapDragonRuntime {
    x: f64,
    y: f64,
    body: PhysicsBody,
    flipped: bool,
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

struct MapPetRuntime {
    owner_id: i32,
    slot: u8,
    item_id: i32,
    unique_id: i32,
    name: String,
    name_label: Option<(usize, SpriteRect)>,
    x: f64,
    y: f64,
    body: PhysicsBody,
    loot_target: Option<(f64, f64)>,
    loot_target_id: Option<i32>,
    failed_loot_drops: HashSet<i32>,
    loot_excursion: bool,
    owner_was_climbing: bool,
    follow_stuck_ticks: u16,
    best_follow_distance: f64,
    loot_progress_target: Option<(f64, f64)>,
    best_loot_distance: f64,
    loot_stuck_ticks: u16,
    movement_ticks: u8,
    last_sent_movement: Option<(i16, i16, u8)>,
    stance: u8,
    animations: HashMap<u8, Vec<ProjectileFrameRuntime>>,
    equipment_animations: PetEquipmentAnimations,
    frame_index: usize,
    elapsed: Duration,
    command_remaining: Duration,
    interaction: Option<PetInteractionRuntime>,
    speech_bubble_remaining: Option<Duration>,
}

struct PetInteractionRuntime {
    action: String,
    frames: Vec<ProjectileFrameRuntime>,
    frame_index: usize,
    elapsed: Duration,
}

#[derive(Clone, Default)]
struct PetEquipmentAnimations {
    stances: HashMap<u8, Vec<ProjectileFrameRuntime>>,
    actions: HashMap<String, Vec<ProjectileFrameRuntime>>,
}

#[derive(Default)]
struct PetEquipmentAnimationAssets {
    stances: HashMap<u8, Vec<ProjectileFrameAsset>>,
    actions: HashMap<String, Vec<ProjectileFrameAsset>>,
}

fn pet_jump_speed_toward(
    body: &PhysicsBody,
    destination: (f64, f64),
    footholds: &FootholdTree,
) -> Option<f64> {
    const TAKEOFF_DISTANCE: f64 = 52.0;
    const EMERGENCY_TAKEOFF_DISTANCE: f64 = 4.0;
    const MIN_TAKEOFF_SPEED: f64 = 2.2;
    const MIN_JUMP_SPEED: f64 = 2.5;
    const MAX_JUMP_SPEED: f64 = 3.5;
    const JUMP_SPEED: f64 = 5.5;
    const GRAVITY: f64 = 0.14;
    const MIN_PLATFORM_GAP: f64 = 12.0;
    const MAX_PLATFORM_HEIGHT: f64 = 90.0;
    const MAX_PLATFORM_DROP: f64 = 80.0;

    if !body.on_ground {
        return None;
    }
    let floor = footholds.get(body.foothold_id)?;
    let (target_floor_id, target_ground_y) = footholds.find_below(destination.0, destination.1)?;
    let takeoff_y = floor.ground_y(body.x)?;
    let going_right = destination.0 > body.x;

    // Walk across connected foothold seams, including ramps, instead of
    // mistaking their height change for a jump target.
    if pet_has_walkable_foothold_continuation(
        floor,
        body.foothold_layer,
        destination.0,
        going_right,
        footholds,
    ) {
        return None;
    }

    // A higher destination can overlap the pet's current floor. In that case
    // there is no platform edge to run toward: jump from here and aim for a
    // reachable point on the target floor.
    if target_floor_id != floor.id
        && let Some(target_floor) = footholds.get(target_floor_id)
    {
        let vertical_delta = target_ground_y - takeoff_y;
        if (-MAX_PLATFORM_HEIGHT..=-1.0).contains(&vertical_delta) {
            let discriminant = JUMP_SPEED * JUMP_SPEED + 2.0 * GRAVITY * vertical_delta;
            if discriminant >= 0.0 {
                let flight_ticks = (JUMP_SPEED + discriminant.sqrt()) / GRAVITY;
                let landing_x = destination.0.clamp(
                    f64::from(target_floor.left()),
                    f64::from(target_floor.right()),
                );
                let horizontal_speed = (landing_x - body.x) / flight_ticks;
                if horizontal_speed.abs() <= MAX_JUMP_SPEED {
                    return Some(horizontal_speed);
                }
            }
        }
    }

    let direction = if going_right { 1.0 } else { -1.0 };
    let edge_x = f64::from(if going_right {
        floor.right()
    } else {
        floor.left()
    });
    let distance_to_edge = (edge_x - body.x) * direction;
    if !(0.0..=TAKEOFF_DISTANCE).contains(&distance_to_edge)
        || (destination.0 - edge_x) * direction <= 0.0
    {
        return None;
    }
    if target_floor_id == floor.id {
        return None;
    }
    let takeoff_y = floor.ground_y(edge_x)?;
    let speed_toward_target = (body.horizontal_speed * direction).clamp(0.0, MAX_JUMP_SPEED);
    let speed_for_range = speed_toward_target.max(MIN_JUMP_SPEED);
    let can_land_toward_target = footholds.footholds().iter().any(|candidate| {
        if candidate.id == floor.id
            || (candidate.layer != floor.layer && candidate.id != target_floor_id)
            || candidate.is_wall()
        {
            return false;
        }
        let landing_x = f64::from(if going_right {
            candidate.left()
        } else {
            candidate.right()
        });
        let gap = (landing_x - edge_x) * direction;
        let remaining = (destination.0 - landing_x) * direction;
        if gap <= MIN_PLATFORM_GAP || remaining < 0.0 {
            return false;
        }
        let Some(landing_y) = candidate.ground_y(landing_x) else {
            return false;
        };
        let vertical_delta = landing_y - takeoff_y;
        if !(-MAX_PLATFORM_HEIGHT..=MAX_PLATFORM_DROP).contains(&vertical_delta) {
            return false;
        }
        let discriminant = JUMP_SPEED * JUMP_SPEED + 2.0 * GRAVITY * vertical_delta;
        if discriminant < 0.0 {
            return false;
        }
        let flight_ticks = (JUMP_SPEED + discriminant.sqrt()) / GRAVITY;
        let jump_distance = distance_to_edge + gap.max(0.0) + 4.0;
        jump_distance <= speed_for_range * flight_ticks
    });
    if !can_land_toward_target {
        return None;
    }

    (speed_toward_target >= MIN_TAKEOFF_SPEED || distance_to_edge <= EMERGENCY_TAKEOFF_DISTANCE)
        .then_some(speed_for_range * direction)
}

fn pet_has_walkable_foothold_continuation(
    floor: &Foothold,
    _foothold_layer: u8,
    target_x: f64,
    going_right: bool,
    footholds: &FootholdTree,
) -> bool {
    footholds
        .floor_across_edge(*floor, !going_right, target_x)
        .is_some()
}

// Follow the same seams as ground physics, rather than treating each slope as
// a separate platform just because the owner is at a different height.
fn pet_can_walk_to_floor(
    tree: &FootholdTree,
    start: u16,
    target: u16,
    target_x: f64,
    start_x: f64,
) -> bool {
    let Some(mut floor) = tree.get(start).copied() else {
        return false;
    };
    let left = target_x < start_x;
    for _ in 0..tree.footholds().len() {
        if floor.id == target {
            return true;
        }
        let Some(next) = tree.floor_across_edge(floor, left, target_x) else {
            return false;
        };
        if next.id == floor.id {
            return false;
        }
        floor = next;
    }
    false
}

impl MapPetRuntime {
    fn state(&self) -> u8 {
        let state = self.stance / 2;
        if state < 8 { state } else { 1 }
    }

    fn frames(&self) -> &[ProjectileFrameRuntime] {
        if let Some(interaction) = self.interaction.as_ref() {
            return &interaction.frames;
        }
        self.animations
            .get(&self.state())
            .or_else(|| self.animations.get(&1))
            .map_or(&[], Vec::as_slice)
    }

    fn equipment_frame(&self) -> Option<&ProjectileFrameRuntime> {
        if let Some(interaction) = self.interaction.as_ref()
            && let Some(frames) = self.equipment_animations.actions.get(&interaction.action)
            && let Some(frame) = frames.get(interaction.frame_index % frames.len())
        {
            return Some(frame);
        }
        let frames = self
            .equipment_animations
            .stances
            .get(&self.state())
            .or_else(|| self.equipment_animations.stances.get(&1))
            .or_else(|| self.equipment_animations.stances.get(&0))?;
        frames.get(self.frame_index % frames.len())
    }

    fn frame_index(&self) -> usize {
        self.interaction
            .as_ref()
            .map_or(self.frame_index, |interaction| interaction.frame_index)
    }

    fn set_stance(&mut self, stance: u8) {
        let previous_state = self.state();
        self.stance = stance;
        if self.state() != previous_state {
            self.frame_index = 0;
            self.elapsed = Duration::ZERO;
        }
    }

    fn set_local_motion(&mut self, state: u8, flipped: bool) {
        self.set_stance(state.saturating_mul(2) + u8::from(flipped));
    }

    fn play_interaction(&mut self, action: String, frames: Vec<ProjectileFrameRuntime>) -> bool {
        if frames.is_empty() {
            return false;
        }
        self.command_remaining = Duration::from_millis(8 * 240);
        self.body.horizontal_force = 0.0;
        self.body.vertical_force = 0.0;
        self.body.mode = PhysicsMode::Normal;
        self.body.flags.no_gravity = false;
        self.interaction = Some(PetInteractionRuntime {
            action,
            frames,
            frame_index: 0,
            elapsed: Duration::ZERO,
        });
        true
    }

    fn play_command(&mut self, animation: i8) {
        self.command_remaining = Duration::from_millis(8 * 240);
        self.interaction = None;
        self.body.horizontal_force = 0.0;
        self.body.vertical_force = 0.0;
        self.body.mode = PhysicsMode::Normal;
        self.body.flags.no_gravity = false;
        let state = if animation == 0 { 3 } else { 2 };
        self.set_local_motion(state, self.stance & 1 == 1);
    }

    fn set_position(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
        self.body.previous_x = x;
        self.body.previous_y = y;
        self.body.x = x;
        self.body.y = y;
    }

    fn teleport_to(
        &mut self,
        destination: (f64, f64),
        foothold_id: u16,
        on_ground: bool,
        footholds: Option<&FootholdTree>,
    ) {
        self.set_position(destination.0, destination.1);
        self.body.horizontal_speed = 0.0;
        self.body.vertical_speed = 0.0;
        self.body.horizontal_force = 0.0;
        self.body.vertical_force = 0.0;
        self.body.foothold_id = foothold_id;
        self.body.foothold_layer = footholds
            .and_then(|tree| tree.get(foothold_id))
            .map_or(0, |floor| floor.layer);
        self.body.on_ground = on_ground;
        self.body.jump_down_enabled = false;
        self.body.mode = PhysicsMode::Normal;
        self.body.flags.no_gravity = false;
    }

    fn jump_teleport(
        &mut self,
        destination: (f64, f64),
        foothold_id: u16,
        footholds: &FootholdTree,
    ) {
        let delta_x = destination.0 - self.body.x;
        let flipped = if delta_x == 0.0 {
            self.stance & 1 == 1
        } else {
            delta_x > 0.0
        };
        self.teleport_to(destination, foothold_id, true, Some(footholds));
        self.body.vertical_speed = -1.5;
        PhysicsEngine.move_body(footholds, &mut self.body);
        self.x = self.body.x;
        self.y = self.body.y;
        self.set_local_motion(2, flipped);
        self.movement_ticks = PET_MOVEMENT_INTERVAL_TICKS;
    }

    fn follow_local(
        &mut self,
        owner: (f64, f64),
        owner_horizontal_speed: f64,
        owner_vertical_speed: f64,
        owner_foothold_id: u16,
        owner_on_ground: bool,
        owner_is_climbing: bool,
        footholds: Option<&FootholdTree>,
    ) -> bool {
        const WALK_FORCE: f64 = 0.35;
        const FLY_FORCE: f64 = 0.2;
        const FOLLOW_START_DEADZONE: f64 = 50.0;
        const FOLLOW_STOP_DEADZONE: f64 = 30.0;
        // Small slope-driven position changes should not make the pet reverse
        // direction every tick while it approaches a drop.
        const LOOT_START_DEADZONE: f64 = 24.0;
        const LOOT_STOP_DEADZONE: f64 = 14.0;
        const WALK_STOP_SPEED: f64 = 0.1;
        const FOLLOW_STUCK_TICKS: u16 = 240;
        const FOLLOW_PROGRESS_DISTANCE: f64 = 8.0;

        let owner_was_climbing = self.owner_was_climbing;
        self.owner_was_climbing = owner_is_climbing;
        if !self.command_remaining.is_zero() {
            self.body.horizontal_force = 0.0;
            self.body.vertical_force = 0.0;
            self.body.mode = PhysicsMode::Normal;
            self.body.flags.no_gravity = false;
            return false;
        }

        if owner_was_climbing && !owner_is_climbing {
            // The player has just jumped or fallen off the ladder. Continue
            // from the same airborne momentum instead of starting from rest.
            self.body.horizontal_speed = owner_horizontal_speed;
            self.body.vertical_speed = owner_vertical_speed;
            self.body.on_ground = false;
            self.body.mode = PhysicsMode::Normal;
            self.body.flags.no_gravity = false;
        }

        if owner_is_climbing {
            self.follow_stuck_ticks = 0;
            self.best_follow_distance = f64::INFINITY;
            self.set_position(owner.0, owner.1);
            self.body.horizontal_speed = 0.0;
            self.body.vertical_speed = 0.0;
            self.body.horizontal_force = 0.0;
            self.body.vertical_force = 0.0;
            self.body.mode = PhysicsMode::Normal;
            self.body.flags.no_gravity = true;
            self.body.flags.turn_at_edges = false;
            self.set_local_motion(6, self.stance & 1 == 1);
            return false;
        }

        let owner_delta_x = owner.0 - self.body.x;
        let owner_delta_y = owner.1 - self.body.y;
        let owner_distance = owner_delta_x.hypot(owner_delta_y);
        // For disconnected footholds, only closing the horizontal gap counts
        // as follow progress. Vertical jump arcs can briefly shrink the full
        // distance while the pet is still jumping in place.
        let owner_follow_distance = owner_delta_x.abs();
        let owner_is_on_higher_foothold = footholds.is_some_and(|tree| {
            let Some(pet_ground) = tree
                .get(self.body.foothold_id)
                .and_then(|floor| floor.ground_y(self.body.x))
            else {
                return false;
            };
            tree.get(owner_foothold_id)
                .and_then(|floor| floor.ground_y(owner.0))
                .is_some_and(|owner_ground| owner_ground < pet_ground - 1.0)
        });
        // While airborne, foothold_id is only the floor below the pet, not a
        // floor the pet has reached. Treating it as the pet's route can clear
        // follow recovery during a jump that never lands on the owner's level.
        let owner_on_walkable_route = self.body.on_ground
            && footholds.is_some_and(|tree| {
                pet_can_walk_to_floor(
                    tree,
                    self.body.foothold_id,
                    owner_foothold_id,
                    owner.0,
                    self.body.x,
                )
            });
        let owner_is_above = self.loot_target.is_none()
            && !owner_on_walkable_route
            && (owner_delta_y < -40.0 || owner_is_on_higher_foothold);
        let owner_is_on_lower_foothold = footholds.is_some_and(|tree| {
            let Some(pet_ground) = tree
                .get(self.body.foothold_id)
                .and_then(|floor| floor.ground_y(self.body.x))
            else {
                return false;
            };
            tree.get(owner_foothold_id)
                .and_then(|floor| floor.ground_y(owner.0))
                .is_some_and(|owner_ground| owner_ground > pet_ground + 1.0)
        });
        let owner_is_on_disconnected_lower_foothold =
            self.loot_target.is_none() && !owner_on_walkable_route && owner_is_on_lower_foothold;
        const NORMAL_OWNER_LEASH: f64 = 150.0;
        const LOOT_OWNER_LEASH: f64 = 800.0;
        const NORMAL_OWNER_VERTICAL_LEASH: f64 = 60.0;
        const LOOT_VERTICAL_LEASH_WITHOUT_FOOTHOLDS: f64 = 160.0;
        self.loot_excursion |= self.loot_target.is_some();
        if self.loot_target.is_none()
            && owner_on_ground
            && owner_on_walkable_route
            && owner_delta_x.abs() <= FOLLOW_START_DEADZONE
            && owner_delta_y.abs() <= NORMAL_OWNER_VERTICAL_LEASH
        {
            self.loot_excursion = false;
        }
        let use_loot_leash =
            self.loot_target.is_some() || (self.loot_excursion && footholds.is_some());
        let (max_owner_distance, max_owner_vertical_distance) = if use_loot_leash {
            (
                LOOT_OWNER_LEASH,
                if footholds.is_some() {
                    LOOT_OWNER_LEASH
                } else {
                    LOOT_VERTICAL_LEASH_WITHOUT_FOOTHOLDS
                },
            )
        } else {
            (NORMAL_OWNER_LEASH, NORMAL_OWNER_VERTICAL_LEASH)
        };
        if owner_distance > max_owner_distance || owner_delta_y.abs() > max_owner_vertical_distance
        {
            self.teleport_to(owner, owner_foothold_id, owner_on_ground, footholds);
            self.loot_target = None;
            self.loot_target_id = None;
            self.loot_excursion = false;
            self.follow_stuck_ticks = 0;
            self.best_follow_distance = f64::INFINITY;
            self.set_local_motion(1, self.stance & 1 == 1);
            return true;
        }
        if self.loot_excursion
            && self.body.on_ground
            && matches!(self.state(), 0..=2)
            && let Some(tree) = footholds
        {
            if let Some((x, y)) = self.loot_target {
                if !pet_loot_in_pickup_range((self.body.x, self.body.y), (x, y))
                    && let Some((floor_id, ground_y)) = tree.find_below(x, y)
                    && ground_y - y <= PET_PICKUP_VERTICAL_RANGE
                    && !pet_can_walk_to_floor(tree, self.body.foothold_id, floor_id, x, self.body.x)
                {
                    self.jump_teleport((x, ground_y), floor_id, tree);
                    return true;
                }
            } else if owner_on_ground
                && !owner_on_walkable_route
                && tree.get(owner_foothold_id).is_some()
            {
                self.jump_teleport(owner, owner_foothold_id, tree);
                self.loot_excursion = false;
                return true;
            }
        }
        let following_disconnected_owner = self.loot_target.is_none()
            && owner_on_ground
            && !owner_on_walkable_route
            // Keep an active recovery window through the jump arc. Vertical
            // motion can briefly put the pet inside the distance deadzone even
            // when it has not closed the horizontal gap or reached the floor.
            && (owner_distance > FOLLOW_STOP_DEADZONE || self.follow_stuck_ticks > 0);
        if following_disconnected_owner {
            if owner_follow_distance + FOLLOW_PROGRESS_DISTANCE < self.best_follow_distance {
                self.best_follow_distance = owner_follow_distance;
                self.follow_stuck_ticks = 0;
            } else {
                self.follow_stuck_ticks = self.follow_stuck_ticks.saturating_add(1);
            }
            if self.follow_stuck_ticks >= FOLLOW_STUCK_TICKS {
                self.teleport_to(owner, owner_foothold_id, owner_on_ground, footholds);
                self.loot_target = None;
                self.loot_excursion = false;
                self.follow_stuck_ticks = 0;
                self.best_follow_distance = f64::INFINITY;
                self.set_local_motion(1, self.stance & 1 == 1);
                if let Some(footholds) = footholds {
                    PhysicsEngine.move_body(footholds, &mut self.body);
                    self.x = self.body.x;
                    self.y = self.body.y;
                }
                return true;
            }
        } else {
            self.follow_stuck_ticks = 0;
            self.best_follow_distance = f64::INFINITY;
        }
        let current_state = self.state();
        self.body.horizontal_force = 0.0;
        self.body.vertical_force = 0.0;
        let mut loot_jump_started = false;

        let jump_target = if owner_is_above || owner_is_on_disconnected_lower_foothold {
            Some(owner)
        } else {
            self.loot_target
        };
        let loot_target_is_reachable_from_floor = !owner_is_above
            && self.loot_target.is_some_and(|(x, y)| {
                footholds
                    .and_then(|tree| tree.get(self.body.foothold_id))
                    .and_then(|floor| floor.ground_y(x))
                    .is_some_and(|ground_y| (y - ground_y).abs() <= PET_PICKUP_VERTICAL_RANGE)
            });
        if !loot_target_is_reachable_from_floor
            && owner_distance <= max_owner_distance
            && matches!(current_state, 0 | 1 | 2)
            && let (Some(target), Some(footholds)) = (jump_target, footholds)
            && let Some(horizontal_speed) = pet_jump_speed_toward(&self.body, target, footholds)
        {
            self.body.horizontal_speed = horizontal_speed;
            self.body.vertical_speed = -5.5;
            loot_jump_started = true;
        }

        // Give up on a stalled drop until it leaves the map. Reset the progress
        // window when the destination changes or the pet reaches pickup range.
        if let Some(target) = self
            .loot_target
            .filter(|&target| !pet_loot_in_pickup_range((self.body.x, self.body.y), target))
        {
            let distance = (target.0 - self.body.x).hypot(target.1 - self.body.y);
            if self
                .loot_progress_target
                .is_none_or(|previous| (target.0 - previous.0).hypot(target.1 - previous.1) > 8.0)
            {
                self.loot_progress_target = Some(target);
                self.best_loot_distance = distance;
                self.loot_stuck_ticks = 0;
            } else if distance + 6.0 < self.best_loot_distance {
                self.best_loot_distance = distance;
                self.loot_stuck_ticks = 0;
            } else {
                self.loot_stuck_ticks = self.loot_stuck_ticks.saturating_add(1);
            }
            if self.loot_stuck_ticks >= 160 {
                if let Some(object_id) = self.loot_target_id.take() {
                    self.failed_loot_drops.insert(object_id);
                }
                self.loot_target = None;
                self.loot_progress_target = None;
                self.best_loot_distance = f64::INFINITY;
                self.loot_stuck_ticks = 0;
            }
        } else {
            self.loot_progress_target = None;
            self.best_loot_distance = f64::INFINITY;
            self.loot_stuck_ticks = 0;
        }

        if current_state == 6 {
            self.set_local_motion(1, self.stance & 1 == 1);
            self.body.on_ground = false;
            self.body.flags.no_gravity = false;
        }

        match self.state() {
            0 | 1 => {
                if self.body.on_ground
                    && !loot_jump_started
                    && owner_is_on_disconnected_lower_foothold
                {
                    // The owner selected a lower foothold by dropping through
                    // the platform. Step off this floor so gravity carries the
                    // pet down to the same level.
                    self.body.y += 1.0;
                    self.body.vertical_speed = 0.0;
                    self.body.on_ground = false;
                    self.body.jump_down_enabled = false;
                    self.set_local_motion(2, self.stance & 1 == 1);
                }
                if owner_distance > max_owner_distance {
                    self.teleport_to(owner, owner_foothold_id, owner_on_ground, footholds);
                    self.loot_target = None;
                    self.loot_excursion = false;
                } else {
                    let destination = if owner_is_above {
                        owner
                    } else {
                        self.loot_target.unwrap_or(owner)
                    };
                    let delta_x = destination.0 - self.body.x;
                    let is_walking =
                        current_state == 0 && self.body.horizontal_speed.abs() >= WALK_STOP_SPEED;
                    let deadzone = if self.loot_target.is_some() && !owner_is_above {
                        if is_walking {
                            LOOT_STOP_DEADZONE
                        } else {
                            LOOT_START_DEADZONE
                        }
                    } else {
                        if is_walking {
                            FOLLOW_STOP_DEADZONE
                        } else {
                            FOLLOW_START_DEADZONE
                        }
                    };
                    if delta_x > deadzone {
                        self.body.horizontal_force = WALK_FORCE;
                        self.set_local_motion(0, true);
                    } else if delta_x < -deadzone {
                        self.body.horizontal_force = -WALK_FORCE;
                        self.set_local_motion(0, false);
                    } else if self.body.horizontal_speed.abs() >= WALK_STOP_SPEED {
                        // Keep the walk clip through deceleration so a short
                        // correction does not flash just one walk pose.
                        self.set_local_motion(0, self.stance & 1 == 1);
                    } else {
                        self.set_local_motion(1, self.stance & 1 == 1);
                    }
                    if !self.body.on_ground {
                        self.set_local_motion(2, self.stance & 1 == 1);
                    }
                }
                self.body.mode = PhysicsMode::Normal;
                self.body.flags.no_gravity = false;
            }
            2 => {
                let destination = if owner_is_above {
                    owner
                } else {
                    self.loot_target.unwrap_or(owner)
                };
                let delta_x = destination.0 - self.body.x;
                if self.body.on_ground {
                    let deadzone = if self.loot_target.is_some() && !owner_is_above {
                        LOOT_START_DEADZONE
                    } else {
                        FOLLOW_START_DEADZONE
                    };
                    if delta_x > deadzone {
                        self.body.horizontal_force = WALK_FORCE;
                        self.set_local_motion(0, true);
                    } else if delta_x < -deadzone {
                        self.body.horizontal_force = -WALK_FORCE;
                        self.set_local_motion(0, false);
                    } else {
                        self.set_local_motion(1, self.stance & 1 == 1);
                    }
                } else if owner_distance > max_owner_distance {
                    self.teleport_to(owner, owner_foothold_id, owner_on_ground, footholds);
                    self.loot_target = None;
                    self.loot_excursion = false;
                } else if delta_x > FOLLOW_START_DEADZONE {
                    self.body.horizontal_force = WALK_FORCE;
                    self.set_local_motion(2, true);
                } else if delta_x < -FOLLOW_START_DEADZONE {
                    self.body.horizontal_force = -WALK_FORCE;
                    self.set_local_motion(2, false);
                }
                self.body.mode = PhysicsMode::Normal;
                self.body.flags.no_gravity = false;
            }
            5 => {
                if owner_distance > 250.0 {
                    self.set_position(owner.0, owner.1);
                } else {
                    if owner_delta_x > 50.0 {
                        self.body.horizontal_force = FLY_FORCE;
                        self.set_local_motion(5, true);
                    } else if owner_delta_x < -50.0 {
                        self.body.horizontal_force = -FLY_FORCE;
                        self.set_local_motion(5, false);
                    }
                    if owner_delta_y > 50.0 {
                        self.body.vertical_force = FLY_FORCE;
                    } else if owner_delta_y < -50.0 {
                        self.body.vertical_force = -FLY_FORCE;
                    }
                }
                self.body.mode = PhysicsMode::Flying;
                self.body.flags.no_gravity = false;
            }
            6 => {
                self.set_position(owner.0, owner.1);
                self.body.horizontal_speed = 0.0;
                self.body.vertical_speed = 0.0;
                self.body.mode = PhysicsMode::Normal;
                self.body.flags.no_gravity = true;
            }
            _ => {
                self.body.mode = PhysicsMode::Normal;
                self.body.flags.no_gravity = false;
            }
        }

        if loot_jump_started {
            self.body.horizontal_force = 0.0;
        }
        if let Some(footholds) = footholds {
            PhysicsEngine.move_body(footholds, &mut self.body);
            self.x = self.body.x;
            self.y = self.body.y;
        }
        false
    }

    fn advance(&mut self, updates: u8) {
        let elapsed = Duration::from_millis(8 * u64::from(updates));
        self.speech_bubble_remaining = self.speech_bubble_remaining.and_then(|remaining| {
            let remaining = remaining.saturating_sub(elapsed);
            (!remaining.is_zero()).then_some(remaining)
        });
        let was_commanding = !self.command_remaining.is_zero();
        self.command_remaining = self.command_remaining.saturating_sub(elapsed);
        if was_commanding && self.command_remaining.is_zero() {
            self.interaction = None;
            self.set_local_motion(1, self.stance & 1 == 1);
        }

        if let Some(interaction) = self.interaction.as_mut() {
            advance_pet_frame_sequence(
                &interaction.frames,
                &mut interaction.frame_index,
                &mut interaction.elapsed,
                elapsed,
            );
        } else {
            let frames = self
                .animations
                .get(&self.state())
                .or_else(|| self.animations.get(&1));
            if let Some(frames) = frames {
                advance_pet_frame_sequence(
                    frames,
                    &mut self.frame_index,
                    &mut self.elapsed,
                    elapsed,
                );
            }
        }
    }
}

fn advance_pet_frame_sequence(
    frames: &[ProjectileFrameRuntime],
    frame_index: &mut usize,
    elapsed: &mut Duration,
    delta: Duration,
) {
    if frames.len() < 2 {
        return;
    }
    *elapsed = elapsed.saturating_add(delta);
    while let Some(delay) = frames.get(*frame_index).map(|frame| frame.delay) {
        if *elapsed < delay {
            break;
        }
        *elapsed -= delay;
        *frame_index = (*frame_index + 1) % frames.len();
    }
}

#[derive(Clone, Copy)]
struct MobTraits {
    can_move: bool,
    can_jump: bool,
    can_fly: bool,
    body_attack: bool,
    boss: bool,
    undead: bool,
    invincible: bool,
    fixed_damage: Option<i32>,
    only_normal_attack: bool,
    hide_hp: bool,
    no_regen: bool,
    self_destruct_action: Option<i8>,
    knockback: i32,
    speed: f64,
    fly_speed: f64,
    physical_attack: i32,
    magic_attack: i32,
    weapon_immune: bool,
    magic_immune: bool,
    elemental_resistances: [u8; 6],
    level: i32,
    accuracy: i32,
    physical_defense: f64,
    magic_defense: f64,
    avoid: f64,
}

#[derive(Clone, Copy)]
struct MobTouchAttack {
    raw_damage: f64,
    mp_burn: i32,
    object_id: i32,
    mob_id: i32,
    damage: i32,
    origin_x: f64,
    attack_index: Option<u8>,
    magic: bool,
    deadly: bool,
    forced_knockback: bool,
}

#[derive(Clone, Copy)]
struct PhysicalDamageBasis {
    strength: i64,
    dexterity: i64,
    luck: i64,
    mastery: f64,
    factor: f64,
}

#[derive(Clone, Copy)]
struct BasicAttackStats {
    physical_basis: Option<PhysicalDamageBasis>,
    is_skill: bool,
    weapon_type: i32,
    attack_type: openstory_protocol::AttackType,
    projectile_id: Option<i32>,
    attack_class: u8,
    speed: i8,
    level: i32,
    minimum_damage: f64,
    maximum_damage: f64,
    magic_total: i64,
    total_intelligence: i64,
    total_luck: i64,
    total_weapon_attack: i64,
    magic_damage: bool,
    element: Option<u8>,
    skill_damage_multiplier: f64,
    fixed_damage: Option<i32>,
    accuracy: i32,
    critical: f64,
    critical_minimum_multiplier: f64,
    critical_multiplier: f64,
}

impl MapMobRuntime {
    // Mobs normally turn at ledges. After landing on a new foothold from a
    // jump, allow a drop only when that ledge can reach the jump's lower floor.
    fn can_drop_to_return_foothold_toward(
        &self,
        footholds: &FootholdTree,
        going_right: bool,
    ) -> bool {
        const MAX_RETURN_DROP: f64 = 600.0;
        const GRAVITY: f64 = 0.14;
        const LANDING_MARGIN: f64 = 8.0;

        if self.traits.can_fly || !self.traits.can_move || !self.body.on_ground {
            return false;
        }
        let Some(return_id) = self.return_foothold else {
            return false;
        };
        let Some(current) = footholds.get(self.body.foothold_id).copied() else {
            return false;
        };
        let Some(destination) = footholds.get(return_id).copied() else {
            return false;
        };
        if current.id == destination.id || destination.is_wall() {
            return false;
        }

        let direction = if going_right { 1.0 } else { -1.0 };
        let edge_x = f64::from(if going_right {
            current.right()
        } else {
            current.left()
        });
        let Some(edge_y) = current.ground_y(edge_x) else {
            return false;
        };

        let destination_x = if going_right {
            edge_x.max(f64::from(destination.left()))
        } else {
            edge_x.min(f64::from(destination.right()))
        };
        if destination_x < f64::from(destination.left())
            || destination_x > f64::from(destination.right())
        {
            return false;
        }
        let Some(destination_y) = destination.ground_y(destination_x) else {
            return false;
        };
        let drop = destination_y - edge_y;
        if drop <= 0.0 || drop >= MAX_RETURN_DROP {
            return false;
        }

        let distance = (destination_x - edge_x) * direction;
        let fall_ticks = (2.0 * drop / GRAVITY).sqrt();
        let horizontal_speed = self
            .body
            .horizontal_speed
            .abs()
            .max(self.traits.speed.abs());
        horizontal_speed > 0.0
            && distance >= 0.0
            && distance <= horizontal_speed * fall_ticks + LANDING_MARGIN
    }

    fn has_reached_return_foothold(&self, footholds: &FootholdTree) -> bool {
        if !self.body.on_ground {
            return false;
        }
        let Some(return_id) = self.return_foothold else {
            return false;
        };
        let Some(return_floor) = footholds.get(return_id) else {
            return false;
        };
        pet_can_walk_to_floor(
            footholds,
            self.body.foothold_id,
            return_id,
            (f64::from(return_floor.left()) + f64::from(return_floor.right())) * 0.5,
            self.body.x,
        )
    }

    fn current_bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let (frame, _, _) = self.display_frame()?;
        frame
            .sprites
            .iter()
            .fold(None, |bounds: Option<(f64, f64, f64, f64)>, (_, rect)| {
                let left = self.x + f64::from(rect.x - 512.0);
                let top = self.y + f64::from(rect.y - GAMEPLAY_CAMERA_CENTER_Y);
                let right = left + f64::from(rect.width);
                let bottom = top + f64::from(rect.height);
                Some(match bounds {
                    Some((min_x, min_y, max_x, max_y)) => (
                        min_x.min(left),
                        min_y.min(top),
                        max_x.max(right),
                        max_y.max(bottom),
                    ),
                    None => (left, top, right, bottom),
                })
            })
    }

    fn is_frozen(&self) -> bool {
        self.statuses
            .contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x100))
    }

    fn is_stunned(&self) -> bool {
        !self.combat.guardian_stun_remaining.is_zero()
            || self
                .statuses
                .contains(&(openstory_protocol::MobStatusMaskGroup::Second, 0x80))
    }

    fn immobilized_motion(&self) -> MobMotion {
        if self.is_frozen() || self.is_stunned() {
            MobMotion::Hit
        } else {
            MobMotion::Stand
        }
    }

    fn apply_immobilized_pose(&mut self) {
        if self.dying {
            return;
        }
        if self.is_frozen() {
            self.body.horizontal_speed = 0.0;
            self.body.vertical_speed = 0.0;
            self.body.horizontal_force = 0.0;
            self.body.vertical_force = 0.0;
            self.body.horizontal_acceleration = 0.0;
            self.body.vertical_acceleration = 0.0;
            self.body.previous_x = self.body.x;
            self.body.previous_y = self.body.y;
            self.set_motion(MobMotion::Hit);
            self.frame_index = 0;
            self.elapsed = Duration::ZERO;
            if self.control_mode > 0 {
                self.movement_dirty = true;
            }
        } else if self.is_immobilized() {
            self.set_motion(self.immobilized_motion());
            if self.is_stunned() {
                self.frame_index = 0;
                self.elapsed = Duration::ZERO;
            }
        }
    }

    fn is_immobilized(&self) -> bool {
        self.is_stunned()
            || [0x100, 0x20000].into_iter().any(|flag| {
                self.statuses
                    .contains(&(openstory_protocol::MobStatusMaskGroup::Second, flag))
            })
    }

    fn status_tint(&self) -> [f32; 3] {
        let group = openstory_protocol::MobStatusMaskGroup::Second;
        let mut tint = [1.0, 1.0, 1.0];
        let mut apply = |color: [f32; 3]| {
            for (channel, factor) in tint.iter_mut().zip(color) {
                *channel *= factor;
            }
        };
        if self.statuses.contains(&(group, 0x100)) {
            apply([0.5, 0.7, 1.0]);
        }
        if self.statuses.contains(&(group, 0x200)) {
            if self
                .combat
                .status_sources
                .get(&(group, 0x200))
                .is_some_and(|source| matches!(source, 1_211_003 | 1_211_004))
            {
                apply([1.0, 0.7, 0.45]);
            } else {
                apply([0.5, 1.0, 0.5]);
            }
        }
        if self.statuses.contains(&(group, 0x80)) || !self.combat.guardian_stun_remaining.is_zero()
        {
            apply([1.0, 1.0, 0.5]);
        }
        if self.statuses.contains(&(group, 0x1)) || self.statuses.contains(&(group, 0x2)) {
            // Weapon attack/defense down includes Page's Threaten status.
            apply([1.0, 0.55, 0.55]);
        }
        tint
    }

    fn random(&mut self) -> u32 {
        let mut value = self.random_state;
        value ^= value << 13;
        value ^= value >> 17;
        value ^= value << 5;
        self.random_state = value.max(1);
        self.random_state
    }

    fn choose_next_move(&mut self) {
        if !self.traits.can_move {
            self.set_motion(MobMotion::Stand);
        } else {
            match self.motion {
                MobMotion::Hit | MobMotion::Stand => {
                    self.set_motion(MobMotion::Move);
                    self.server_flip = self.random() & 1 != 0;
                }
                MobMotion::Move | MobMotion::Jump => {
                    if self.traits.can_jump && self.body.on_ground && self.random() % 4 == 0 {
                        self.set_motion(MobMotion::Jump);
                    } else {
                        match self.random() % 3 {
                            0 => self.set_motion(MobMotion::Stand),
                            1 => {
                                self.set_motion(MobMotion::Move);
                                self.server_flip = false;
                            }
                            _ => {
                                self.set_motion(MobMotion::Move);
                                self.server_flip = true;
                            }
                        }
                    }
                }
                MobMotion::Attack(_) | MobMotion::Skill(_) => {
                    self.set_motion(MobMotion::Stand);
                }
                MobMotion::Die | MobMotion::Regen => {}
            }
            if self.motion == MobMotion::Move && self.traits.can_fly {
                self.fly_direction = (self.random() % 3) as i8 - 1;
            }
        }
        if self.motion == MobMotion::Jump && self.body.on_ground {
            self.jump_origin_foothold = Some(self.body.foothold_id);
        }
        self.refresh_server_stance();
    }

    /// Close in, then keep moving within a short pass of the target.
    fn steer_in_pursuit(&mut self, target: (f64, f64)) -> bool {
        const PASS_DISTANCE: f64 = 20.0;
        const FLY_ALIGNMENT: f64 = 6.0;

        let dx = target.0 - self.x;
        let dy = target.1 - self.y;
        let align_in_air = self.traits.can_fly && dy.abs() > FLY_ALIGNMENT;
        let turn_distance = if align_in_air {
            FLY_ALIGNMENT
        } else {
            PASS_DISTANCE
        };
        if self.pursuit_edge_backoff == 0 {
            if dx > turn_distance {
                self.server_flip = true;
            } else if dx < -turn_distance {
                self.server_flip = false;
            }
        }
        self.pursuit_edge_backoff = self.pursuit_edge_backoff.saturating_sub(1);
        if self.traits.can_fly {
            self.fly_direction = if align_in_air { dy.signum() as i8 } else { 0 };
            if self.fly_direction == 0 {
                self.body.vertical_speed = 0.0;
            }
        }
        self.set_motion(MobMotion::Move);
        self.refresh_server_stance();
        !align_in_air || dx.abs() > FLY_ALIGNMENT
    }

    fn keep_flying_in_bounds(&mut self, footholds: &FootholdTree) {
        let bounds = footholds.bounds();
        let left = f64::from(bounds.left_wall);
        let right = f64::from(bounds.right_wall);
        let top = f64::from(bounds.top);
        let bottom = f64::from(bounds.bottom);
        let previous = (
            self.body.x,
            self.body.y,
            self.server_flip,
            self.fly_direction,
        );
        self.body.x = self.body.x.clamp(left, right);
        self.body.y = self.body.y.clamp(top, bottom);
        if self.body.x <= left && (!self.server_flip || self.body.horizontal_speed < 0.0) {
            self.body.horizontal_speed = 0.0;
            self.server_flip = true;
        } else if self.body.x >= right && (self.server_flip || self.body.horizontal_speed > 0.0) {
            self.body.horizontal_speed = 0.0;
            self.server_flip = false;
        }
        if self.body.y <= top && self.fly_direction < 0 {
            self.body.vertical_speed = 0.0;
            self.fly_direction = 1;
        } else if self.body.y >= bottom && self.fly_direction > 0 {
            self.body.vertical_speed = 0.0;
            self.fly_direction = -1;
        }
        if previous
            != (
                self.body.x,
                self.body.y,
                self.server_flip,
                self.fly_direction,
            )
        {
            self.x = self.body.x;
            self.y = self.body.y;
            self.refresh_server_stance();
            self.movement_dirty = true;
        }
    }

    fn set_motion(&mut self, desired: MobMotion) {
        let Some(motion) = first_mob_motion(&self.animations, desired) else {
            return;
        };
        if self.motion != motion {
            self.motion = motion;
            self.frame_index = 0;
            self.elapsed = Duration::ZERO;
        }
    }

    fn refresh_server_stance(&mut self) {
        let stance = match self.motion {
            MobMotion::Move => 2,
            MobMotion::Stand => 4,
            MobMotion::Jump => 6,
            MobMotion::Hit => 8,
            MobMotion::Die => 10,
            MobMotion::Attack(_) | MobMotion::Skill(_) | MobMotion::Regen => 4,
        };
        self.server_stance = stance + u8::from(!self.server_flip);
    }

    fn set_action_motion(&mut self, desired: MobMotion) -> bool {
        if !self
            .animations
            .get(&desired)
            .is_some_and(|frames| !frames.is_empty())
        {
            return false;
        }
        self.motion = desired;
        self.frame_index = 0;
        self.elapsed = Duration::ZERO;
        true
    }
}

fn advance_mob_animation(mob: &mut MapMobRuntime, elapsed: Duration) -> bool {
    let Some(frame_count) = mob.animations.get(&mob.motion).map(Vec::len) else {
        return false;
    };
    if frame_count == 0 {
        return false;
    }
    mob.elapsed = mob.elapsed.saturating_add(elapsed);
    let mut cycle_ended = false;
    loop {
        let Some(delay) = mob
            .animations
            .get(&mob.motion)
            .and_then(|frames| frames.get(mob.frame_index))
            .map(|frame| frame.delay)
        else {
            return cycle_ended;
        };
        if mob.elapsed < delay {
            break;
        }
        mob.elapsed -= delay;
        if mob.frame_index + 1 == frame_count {
            if mob.dying && (mob.motion == MobMotion::Die || mob.combat.self_destructing) {
                return true;
            }
            if matches!(
                mob.motion,
                MobMotion::Attack(_) | MobMotion::Skill(_) | MobMotion::Regen
            ) {
                let desired = if mob.is_immobilized() {
                    MobMotion::Stand
                } else {
                    mob_motion_for_stance(mob.server_stance)
                };
                mob.set_motion(desired);
                return true;
            }
            mob.frame_index = 0;
            cycle_ended = true;
        } else {
            mob.frame_index += 1;
        }
    }
    cycle_ended
}

fn mob_movement_packet(object_id: i32, mob: &MapMobRuntime, nibble: i8) -> Vec<u8> {
    openstory_protocol::move_mob(
        object_id,
        nibble,
        openstory_protocol::PlayerMovement {
            x: rounded_i16(mob.body.x),
            y: rounded_i16(mob.body.y),
            last_x: rounded_i16(mob.body.previous_x),
            last_y: rounded_i16(mob.body.previous_y),
            foothold: mob.body.foothold_id,
            stance: mob.server_stance,
            duration: 1,
        },
    )
}

struct RemotePlayerState {
    name: String,
    guild_name: String,
    _guild_mark: openstory_protocol::GuildMark,
    level: u8,
    job: u16,
    look: openstory_protocol::CharacterLook,
    x: f64,
    y: f64,
    recoil_offset_x: f64,
    recoil_velocity_x: f64,
    target_x: f64,
    target_y: f64,
    previous_x: f64,
    previous_y: f64,
    foothold: u16,
    stance: u8,
    dead: bool,
    death_art: Option<LocalDeathArtRuntime>,
    facing_left: bool,
    hidden: bool,
    mount: Option<MountLookRuntime>,
    morph: Option<MountLookRuntime>,
    attack_speed: i8,
    attack_animation_rate: f64,
    attack_stance: Option<u8>,
    speech_bubble_remaining: Option<Duration>,
    chalkboard: Option<String>,
    invincibility_remaining: Duration,
    mini_room: Option<openstory_protocol::CharacterMiniRoom>,
    face_expression: Option<FaceExpressionRuntime>,
    item_aura: Option<PersistentItemAuraRuntime>,
    avatar_frames: Vec<AvatarFrameRuntime>,
    active_avatar_frame: Option<usize>,
    desired_avatar_motion: AvatarMotion,
    avatar_elapsed: Duration,
    name_label: Option<(usize, SpriteRect)>,
    guild_label: Option<(usize, SpriteRect)>,
}

impl RemotePlayerState {
    fn snap_to_ground_if_needed(&mut self, footholds: Option<&FootholdTree>) {
        let Some(footholds) = footholds else {
            return;
        };
        let grounded_here = footholds
            .get(self.foothold)
            .and_then(|foothold| foothold.ground_y(self.target_x))
            .is_some_and(|ground_y| (ground_y - self.target_y).abs() <= 2.0);
        if grounded_here {
            return;
        }
        let Some((foothold, ground_y)) = footholds.find_below(self.target_x, self.target_y) else {
            return;
        };
        self.foothold = foothold;
        self.target_y = ground_y;
        self.x = self.target_x;
        self.y = ground_y;
        self.recoil_velocity_x = 0.0;
    }
}

fn rounded_i16(value: f64) -> i16 {
    value
        .round()
        .clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
}

fn advance_portal_animation(
    frames: &[PortalFrameRuntime],
    frame_index: &mut usize,
    elapsed: &mut Duration,
) {
    if frames.len() < 2 {
        return;
    }
    *elapsed = elapsed.saturating_add(Duration::from_millis(8));
    while let Some(frame) = frames.get(*frame_index) {
        if *elapsed < frame.delay {
            break;
        }
        *elapsed -= frame.delay;
        *frame_index = (*frame_index + 1) % frames.len();
    }
}

fn portal_bounds_contains(portal: &MapPortalRuntime, x: f64, y: f64) -> bool {
    (-25.0..=25.0).contains(&(x - portal.x)) && (-100.0..=25.0).contains(&(y - portal.y))
}

fn select_portal<'a>(
    portals: &'a [MapPortalRuntime],
    x: f64,
    y: f64,
    up: bool,
    frames: &[PortalFrameRuntime],
) -> Option<&'a MapPortalRuntime> {
    let eligible = |portal: &&MapPortalRuntime| {
        (up || matches!(portal.portal_type, 3 | 9))
            && portal_activation_contains_in_map(portals, portal, x, y, frames)
    };
    // Prefer a real destination over an overlapping script or tutorial marker.
    portals
        .iter()
        .filter(eligible)
        .find(|portal| portal.target_map_id < 999_999_999)
        .or_else(|| {
            portals
                .iter()
                .filter(eligible)
                .find(|portal| matches!(portal.portal_type, 7..=9 | 11) && !portal.name.is_empty())
        })
}

fn portal_activation_contains(
    portal: &MapPortalRuntime,
    x: f64,
    y: f64,
    regular_frames: &[PortalFrameRuntime],
) -> bool {
    if portal_bounds_contains(portal, x, y) {
        return true;
    }
    if portal.portal_type != 2 || !(-100.0..=25.0).contains(&(y - portal.y)) {
        return false;
    }
    // Animation rectangles are authored around the same logical anchor used
    // by portal drawing. Include the visible glow, whose 87 px width extends
    // beyond the legacy 50 px hitbox. Use all frames to keep entry stable while
    // animating, but retain the vertical bounds so another platform cannot warp.
    let dx = x - portal.x;
    regular_frames.iter().any(|frame| {
        frame.sprites.iter().any(|(_, rect)| {
            let left = f64::from(rect.x - 512.0);
            (left..=left + f64::from(rect.width)).contains(&dx)
        })
    })
}

fn portal_activation_contains_in_map(
    portals: &[MapPortalRuntime],
    portal: &MapPortalRuntime,
    x: f64,
    y: f64,
    regular_frames: &[PortalFrameRuntime],
) -> bool {
    if portal.portal_type == 3 && (-100.0..=25.0).contains(&(y - portal.y)) {
        let mut row_xs = portals
            .iter()
            .filter(|candidate| {
                candidate.portal_type == 3
                    && candidate.target_map_id == portal.target_map_id
                    && candidate.target_name == portal.target_name
                    && (candidate.y - portal.y).abs() <= 1.0
            })
            .map(|candidate| candidate.x)
            .collect::<Vec<_>>();
        row_xs.sort_by(f64::total_cmp);
        row_xs.dedup_by(|left, right| (*left - *right).abs() < 1.0);
        if let Some(index) = row_xs
            .iter()
            .position(|candidate_x| (*candidate_x - portal.x).abs() < 1.0)
        {
            let mut start = index;
            while start > 0 && row_xs[start] - row_xs[start - 1] <= 120.0 {
                start -= 1;
            }
            let mut end = index;
            while end + 1 < row_xs.len() && row_xs[end + 1] - row_xs[end] <= 120.0 {
                end += 1;
            }
            // A regular row of touch portals encodes one wider landing zone.
            // Keep widely separated clusters as independent exits.
            if end > start && (row_xs[start] - 50.0..=row_xs[end] + 50.0).contains(&x) {
                return true;
            }
        }
    }
    portal_activation_contains(portal, x, y, regular_frames)
}

fn nearby_map_seat(seats: &[(i16, i16)], player: &PhysicsBody) -> Option<(i16, i16)> {
    let player_x = rounded_i16(player.x);
    let player_y = rounded_i16(player.y);
    seats
        .iter()
        .copied()
        .find(|(x, y)| player_x.abs_diff(*x) <= 10 && player_y.abs_diff(*y) <= 10)
}

fn place_player_on_map_seat(
    seat: (i16, i16),
    player: &mut PhysicsBody,
    footholds: Option<&FootholdTree>,
) {
    player.x = f64::from(seat.0);
    player.y = f64::from(seat.1);
    player.horizontal_speed = 0.0;
    player.vertical_speed = 0.0;
    player.on_ground = true;
    if let Some((foothold_id, _)) =
        footholds.and_then(|tree| tree.find_below(f64::from(seat.0), f64::from(seat.1)))
    {
        player.foothold_id = foothold_id;
    }
}

fn player_movement(
    player: &PhysicsBody,
    facing_right: bool,
    left: bool,
    right: bool,
    sitting: bool,
    down: bool,
    climbing: Option<bool>,
) -> openstory_protocol::PlayerMovement {
    let base_stance: u8 = if let Some(is_ladder) = climbing {
        if is_ladder { 14 } else { 16 }
    } else if sitting {
        20
    } else if player.on_ground && down {
        10
    } else if !player.on_ground {
        6
    } else if left != right && player.horizontal_speed != 0.0 {
        2
    } else {
        4
    };
    openstory_protocol::PlayerMovement {
        x: rounded_i16(player.x),
        y: rounded_i16(player.y),
        last_x: rounded_i16(player.previous_x),
        last_y: rounded_i16(player.previous_y),
        foothold: player.foothold_id,
        stance: base_stance + u8::from(!facing_right),
        duration: 1,
    }
}

#[cfg(test)]
mod pet_chat_command_tests {
    use super::*;

    #[test]
    fn pet_commands_are_parsed_and_invalid_ids_rejected() {
        assert!(matches!(
            parse_chat_command("/petcmd 3"),
            Ok(Some(ChatCommand::PetCommand(3)))
        ));
        assert!(
            matches!(parse_chat_command("/pet hello"), Ok(Some(ChatCommand::PetChat(text))) if text == "hello")
        );
        for input in [
            "/petcmd",
            "/petcmd -1",
            "/petcmd 128",
            "/petcmd 1 2",
            "/pet",
        ] {
            assert!(parse_chat_command(input).is_err());
        }
    }
}

#[cfg(test)]
mod ladder_endpoint_tests {
    use super::*;

    #[test]
    fn nearby_holds_remain_grabbable_after_releasing_a_rope() {
        let first = MapLadder {
            x: 0,
            y1: 0,
            y2: 100,
            is_ladder: false,
        };
        let second = MapLadder { x: 15, ..first };
        let holds = [first, second];

        assert_eq!(
            find_climbable_ladder(&holds, 5, 50, true, Some(first)),
            Some(second)
        );
        assert_eq!(
            find_climbable_ladder(&holds, 0, 50, true, Some(first)),
            None
        );
        assert_eq!(
            find_climbable_ladder(&holds, 0, 50, true, None),
            Some(first)
        );
        assert_eq!(
            find_climbable_ladder(&holds, 9, 50, true, None),
            Some(second)
        );
        assert_eq!(
            find_climbable_ladder(&holds, 15, 120, true, Some(first)),
            None
        );
    }

    fn floor(x1: i16, x2: i16, y: i16) -> Foothold {
        Foothold {
            id: 1,
            previous: 0,
            next: 0,
            layer: 0,
            x1,
            y1: y,
            x2,
            y2: y,
        }
    }

    #[test]
    fn unsupported_ladder_and_rope_stop_at_top_and_allow_descent() {
        for is_ladder in [true, false] {
            let ladder = MapLadder {
                x: 0,
                y1: 10,
                y2: 100,
                is_ladder,
            };
            // A distant floor or one that does not cross the ladder cannot support an exit.
            for foothold in [floor(-10, 10, 50), floor(1, 10, 10)] {
                let tree = FootholdTree::new(vec![foothold]).unwrap();
                let mut body = PhysicsBody::new(0.0, 10.5);
                body.mode = PhysicsMode::Fixated;
                for _ in 0..20 {
                    body.vertical_speed = -2.0;
                    PhysicsEngine.move_body(&tree, &mut body);
                    ladder.stop_at_unsupported_top(&tree, &mut body);
                    assert_eq!(body.y, 10.0);
                    assert_eq!(body.vertical_speed, 0.0);
                    assert!(!ladder.fell_off(rounded_i16(body.y), false));
                }
                body.vertical_speed = 2.0;
                PhysicsEngine.move_body(&tree, &mut body);
                ladder.stop_at_unsupported_top(&tree, &mut body);
                assert_eq!(body.y, 12.0);
            }
        }
    }

    #[test]
    fn platform_at_top_allows_existing_climb_exit() {
        let ladder = MapLadder {
            x: 0,
            y1: 10,
            y2: 100,
            is_ladder: true,
        };
        let tree = FootholdTree::new(vec![floor(-10, 10, 10)]).unwrap();
        let mut body = PhysicsBody::new(0.0, 10.0);
        body.mode = PhysicsMode::Fixated;
        body.vertical_speed = -2.0;
        for _ in 0..4 {
            PhysicsEngine.move_body(&tree, &mut body);
            ladder.stop_at_unsupported_top(&tree, &mut body);
        }
        assert!(ladder.fell_off(rounded_i16(body.y), false));
    }
}

#[cfg(test)]
mod pet_pathing_tests {
    use super::*;

    #[test]
    fn binoculars_double_the_loot_target_range_with_wing_boots() {
        use openstory_protocol::{InventoryItem, InventorySnapshot, InventoryType};

        let mut inventory = InventorySnapshot {
            items: vec![
                InventoryItem {
                    inventory_type: InventoryType::Equipped,
                    slot: 126,
                    item_id: 1_812_004,
                    ..Default::default()
                },
                InventoryItem {
                    inventory_type: InventoryType::Equip,
                    slot: 1,
                    item_id: 1_812_005,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(pet_loot_target_range(Some(&inventory)), 400.0);
        inventory.items[1].inventory_type = InventoryType::Equipped;
        inventory.items[1].slot = 127;
        let target_range = pet_loot_target_range(Some(&inventory));
        assert_eq!(target_range, 800.0);

        let player = (0.0, 0.0);
        let drop = LootDropSnapshot {
            object_id: 1,
            item_id: 4_000_000,
            required_level: None,
            meso: false,
            pet_pickup_blocked: false,
            x: 799.0,
            y: 0.0,
            picked_up: false,
            pickup_attempt: None,
            pet_pickup_attempt: None,
        };
        let pet = LootPetSnapshot {
            failed_drops: HashSet::new(),
            slot: 0,
            unique_id: 1,
            x: 0.0,
            y: 0.0,
        };
        let search = |range| {
            let decisions = search_pet_drops(
                player,
                range,
                std::slice::from_ref(&pet),
                &[drop],
                [true; 5],
                &PetLootFilterSnapshot::default(),
                Instant::now(),
            );
            decisions[0].target
        };
        assert_eq!(search(PET_LOOT_TARGET_RANGE), None);
        assert_eq!(search(target_range), Some((drop.object_id, drop.x, drop.y)));
        assert!(!pet_loot_target_in_range(player, 800.0, 0.0, target_range));

        inventory.items.remove(0);
        assert_eq!(pet_loot_target_range(Some(&inventory)), 400.0);
    }

    #[test]
    fn pet_selects_next_nearby_drop_after_pickup() {
        let drop = |object_id, x| LootDropSnapshot {
            object_id,
            item_id: 4_000_000,
            required_level: None,
            meso: false,
            pet_pickup_blocked: false,
            x,
            y: 0.0,
            picked_up: false,
            pickup_attempt: None,
            pet_pickup_attempt: None,
        };
        let pet = LootPetSnapshot {
            failed_drops: HashSet::new(),
            slot: 0,
            unique_id: 1,
            x: 200.0,
            y: 0.0,
        };
        let decisions = search_pet_drops(
            (0.0, 0.0),
            400.0,
            &[pet],
            &[drop(1, 200.0), drop(2, 240.0), drop(3, 50.0)],
            [true; 5],
            &PetLootFilterSnapshot::default(),
            Instant::now(),
        );
        assert_eq!(decisions[0].pickup, Some(1));
        assert_eq!(decisions[0].target, Some((2, 240.0, 0.0)));
    }

    #[test]
    fn pet_skips_failed_drops_and_selects_another() {
        let drop = |object_id, x| LootDropSnapshot {
            object_id,
            item_id: 4_000_000,
            required_level: None,
            meso: false,
            pet_pickup_blocked: false,
            x,
            y: 0.0,
            picked_up: false,
            pickup_attempt: None,
            pet_pickup_attempt: None,
        };
        let pet = LootPetSnapshot {
            failed_drops: HashSet::from([1]),
            slot: 0,
            unique_id: 1,
            x: 0.0,
            y: 0.0,
        };
        let search = |drops: &[LootDropSnapshot]| {
            search_pet_drops(
                (0.0, 0.0),
                400.0,
                std::slice::from_ref(&pet),
                drops,
                [true; 5],
                &PetLootFilterSnapshot::default(),
                Instant::now(),
            )
        };
        assert_eq!(
            search(&[drop(1, 40.0), drop(2, 80.0)])[0].target,
            Some((2, 80.0, 0.0))
        );
        assert_eq!(search(&[drop(1, 40.0)])[0].target, None);
        assert_eq!(search(&[drop(1, 10.0)])[0].pickup, None);
    }

    #[test]
    fn connected_uneven_floors_are_a_walkable_route() {
        let floor = |id, previous, next, x1, y1, x2, y2| Foothold {
            id,
            previous,
            next,
            layer: 0,
            x1,
            y1,
            x2,
            y2,
        };
        let tree = FootholdTree::new(vec![
            floor(1, 0, 2, 0, 30, 40, 30),
            floor(2, 1, 3, 40, 30, 80, 10),
            floor(3, 2, 0, 80, 10, 120, 10),
            floor(4, 0, 0, 0, -40, 120, -40),
        ])
        .unwrap();
        assert!(pet_can_walk_to_floor(&tree, 1, 3, 110.0, 10.0));
        assert!(pet_can_walk_to_floor(&tree, 3, 1, 10.0, 110.0));
        assert!(!pet_can_walk_to_floor(&tree, 1, 4, 110.0, 10.0));
    }

    pub(super) fn test_pet() -> MapPetRuntime {
        let body = PhysicsBody::new(0.0, 0.0);
        MapPetRuntime {
            owner_id: 1,
            slot: 0,
            item_id: 0,
            name: String::new(),
            unique_id: 1,
            name_label: None,
            x: 0.0,
            y: 0.0,
            body,
            loot_target: Some((100.0, -50.0)),
            loot_target_id: None,
            failed_loot_drops: HashSet::new(),
            loot_excursion: true,
            owner_was_climbing: false,
            follow_stuck_ticks: 0,
            best_follow_distance: f64::INFINITY,
            loot_progress_target: None,
            best_loot_distance: f64::INFINITY,
            loot_stuck_ticks: 0,
            movement_ticks: 0,
            last_sent_movement: None,
            stance: 4,
            animations: HashMap::new(),
            equipment_animations: PetEquipmentAnimations::default(),
            frame_index: 0,
            elapsed: Duration::ZERO,
            command_remaining: Duration::ZERO,
            interaction: None,
            speech_bubble_remaining: None,
        }
    }

    #[test]
    fn stalled_loot_approach_is_abandoned() {
        let tree = FootholdTree::new(vec![Foothold {
            id: 1,
            previous: 0,
            next: 0,
            layer: 0,
            x1: -200,
            y1: 0,
            x2: 200,
            y2: 0,
        }])
        .unwrap();
        let mut pet = test_pet();
        pet.body.on_ground = true;
        pet.body.foothold_id = 1;
        pet.loot_target = Some((100.0, 0.0));
        pet.loot_target_id = Some(42);
        pet.loot_progress_target = pet.loot_target;
        pet.best_loot_distance = 100.0;
        pet.loot_stuck_ticks = 159;
        pet.follow_local((0.0, 0.0), 0.0, 0.0, 1, true, false, Some(&tree));
        assert_eq!(pet.loot_target, None);
        assert!(pet.failed_loot_drops.contains(&42));
        assert_eq!(pet.loot_stuck_ticks, 0);
    }

    #[test]
    fn loot_progress_and_pickup_range_reset_stall_timer() {
        let mut pet = test_pet();
        pet.loot_target = Some((100.0, 0.0));
        pet.loot_progress_target = pet.loot_target;
        pet.best_loot_distance = 120.0;
        pet.loot_stuck_ticks = 159;
        pet.follow_local((0.0, 0.0), 0.0, 0.0, 0, true, false, None);
        assert_eq!(pet.loot_stuck_ticks, 0);
        pet.loot_stuck_ticks = 159;
        pet.loot_target = Some((20.0, 0.0));
        pet.follow_local((0.0, 0.0), 0.0, 0.0, 0, true, false, None);
        assert_eq!(pet.loot_stuck_ticks, 0);
        assert_eq!(pet.loot_progress_target, None);
    }

    #[test]
    fn pet_jump_teleports_to_loot_and_rechecks_nearby_drops_before_returning() {
        let floor = |id, x1, x2, y| Foothold {
            id,
            previous: 0,
            next: 0,
            layer: 0,
            x1,
            y1: y,
            x2,
            y2: y,
        };
        let tree = FootholdTree::new(vec![floor(1, -80, 80, 0), floor(2, 100, 200, -180)]).unwrap();
        let mut pet = test_pet();
        pet.body.on_ground = true;
        pet.body.foothold_id = 1;
        pet.loot_target = Some((130.0, -184.0));
        let follow = |pet: &mut MapPetRuntime| {
            pet.follow_local((0.0, 0.0), 0.0, 0.0, 1, true, false, Some(&tree))
        };
        assert!(follow(&mut pet));
        assert_eq!(pet.x, 130.0);
        assert_eq!(pet.body.foothold_id, 2);
        assert_eq!(pet.state(), 2);

        let drop = |object_id, x, y| LootDropSnapshot {
            object_id,
            item_id: 100,
            required_level: None,
            meso: false,
            pet_pickup_blocked: false,
            x,
            y,
            picked_up: false,
            pickup_attempt: None,
            pet_pickup_attempt: None,
        };
        let search = |pet: &MapPetRuntime, drops: &[LootDropSnapshot]| {
            search_pet_drops(
                (0.0, 0.0),
                PET_LOOT_TARGET_RANGE,
                &[LootPetSnapshot {
                    failed_drops: HashSet::new(),
                    slot: pet.slot,
                    unique_id: pet.unique_id,
                    x: pet.x,
                    y: pet.y,
                }],
                drops,
                [true; 5],
                &PetLootFilterSnapshot::default(),
                Instant::now(),
            )
        };
        let upper_drop = drop(2, 155.0, -184.0);
        let decisions = search(
            &pet,
            &[drop(1, 130.0, -184.0), drop(3, 40.0, -4.0), upper_drop],
        );
        assert_eq!(decisions[0].pickup, Some(1));
        assert_eq!(decisions[0].target, Some((2, 155.0, -184.0)));
        pet.loot_target = Some((155.0, -184.0));
        for _ in 0..30 {
            assert!(!follow(&mut pet));
        }
        assert_eq!(pet.body.foothold_id, 2);
        assert!(pet.body.on_ground);
        assert_eq!(search(&pet, &[upper_drop])[0].pickup, Some(2));

        pet.loot_target = None;
        assert!(follow(&mut pet));
        assert_eq!(pet.x, 0.0);
        assert_eq!(pet.body.foothold_id, 1);
        assert!(!pet.loot_excursion);
    }

    #[test]
    fn pet_walks_out_and_back_on_connected_footholds() {
        let floor = |id, previous, next, x1, x2| Foothold {
            id,
            previous,
            next,
            layer: 0,
            x1,
            y1: 0,
            x2,
            y2: 0,
        };
        let tree =
            FootholdTree::new(vec![floor(1, 0, 2, -80, 80), floor(2, 1, 0, 80, 250)]).unwrap();
        let mut pet = test_pet();
        pet.body.on_ground = true;
        pet.body.foothold_id = 1;
        pet.loot_target = Some((220.0, -4.0));
        let follow = |pet: &mut MapPetRuntime| {
            pet.follow_local((0.0, 0.0), 0.0, 0.0, 1, true, false, Some(&tree))
        };
        for _ in 0..160 {
            assert!(!follow(&mut pet));
        }
        assert!(pet.x > 190.0);
        assert_eq!(pet.body.foothold_id, 2);

        pet.loot_target = None;
        for _ in 0..160 {
            assert!(!follow(&mut pet));
        }
        assert!(pet.x.abs() <= 50.0);
        assert_eq!(pet.body.foothold_id, 1);
        assert!(!pet.loot_excursion);
    }

    #[test]
    fn teleport_invalidates_only_the_pending_pet_search() {
        let (sender, results) = std::sync::mpsc::channel();
        let mut worker = LootSearchWorker {
            requests: None,
            results,
            player_pending: true,
            pet_pending: true,
            pet_result_stale: false,
            player_result: None,
            pet_result: None,
        };
        worker.invalidate_pet_search();
        assert!(worker.pet_pending);
        sender.send(LootSearchResult::Pets(Vec::new())).unwrap();
        sender.send(LootSearchResult::Player(None)).unwrap();
        worker.poll();
        assert!(!worker.pet_pending);
        assert!(worker.take_pet_result().is_none());
        assert_eq!(worker.take_player_result(), Some(None));

        sender.send(LootSearchResult::Pets(Vec::new())).unwrap();
        worker.poll();
        assert!(worker.take_pet_result().is_some());
    }

    #[test]
    fn stranded_pet_above_owner_recovers() {
        let tree = FootholdTree::new(vec![
            Foothold {
                id: 1,
                previous: 0,
                next: 0,
                layer: 0,
                x1: -100,
                y1: 0,
                x2: 100,
                y2: 0,
            },
            Foothold {
                id: 2,
                previous: 0,
                next: 0,
                layer: 0,
                x1: -100,
                y1: 80,
                x2: 100,
                y2: 80,
            },
        ])
        .unwrap();
        let mut pet = test_pet();
        pet.loot_target = None;
        pet.loot_excursion = false;
        pet.body.on_ground = true;
        pet.body.foothold_id = 1;
        pet.follow_stuck_ticks = 239;
        pet.best_follow_distance = 0.0;
        pet.follow_local((0.0, 80.0), 0.0, 0.0, 2, true, false, Some(&tree));
        assert_eq!(pet.body.foothold_id, 2);
        assert_eq!(pet.body.y, 80.0);
    }

    #[test]
    fn vertical_leash_recovers_pet_on_lower_platform() {
        let mut pet = test_pet();
        pet.loot_target = None;
        pet.follow_local((0.0, -80.0), 0.0, 0.0, 0, true, false, None);
        assert_eq!(pet.body.y, -80.0);
    }

    #[test]
    fn vertical_leash_preserves_horizontal_follow_and_loot_range() {
        let mut pet = test_pet();
        pet.loot_target = None;
        pet.follow_local((100.0, 0.0), 0.0, 0.0, 0, true, false, None);
        assert_eq!(pet.body.x, 0.0);

        let mut pet = test_pet();
        pet.follow_local((0.0, 170.0), 0.0, 0.0, 0, true, false, None);
        assert_eq!(pet.body.y, 170.0);
        assert_eq!(pet.loot_target, None);
    }

    #[test]
    fn landed_pet_returns_after_loot_excursion() {
        let mut pet = test_pet();
        pet.loot_target = None;
        pet.loot_excursion = true;
        pet.body.on_ground = true;
        pet.stance = 4;
        pet.follow_local((200.0, 0.0), 0.0, 0.0, 0, true, false, None);
        assert_eq!(pet.body.x, 200.0);
        assert!(!pet.loot_excursion);
    }

    #[test]
    fn jumping_pet_keeps_chasing_loot_away_from_owner() {
        let mut pet = test_pet();
        pet.body.on_ground = false;
        pet.follow_local((-180.0, -100.0), 0.0, 0.0, 0, false, false, None);
        assert_eq!(pet.body.x, 0.0);
        assert!(pet.body.horizontal_force > 0.0);
    }
}

#[cfg(test)]
mod npc_quest_conversation_tests {
    use super::*;

    fn offer() -> LocalQuestConversation {
        LocalQuestConversation {
            pages: vec![
                "Introduction".into(),
                "Instructions".into(),
                "Accept?".into(),
            ],
            page: 0,
            request: Some(openstory_protocol::start_quest_packet(1035, 2004, false)),
            accepted_pages: vec!["Hunt the Jr. Sentinel.".into()],
            questions: HashMap::new(),
            feedback: None,
        }
    }

    #[test]
    fn npc_quest_pages_do_not_send_actions_until_confirmation() {
        let mut conversation = offer();
        assert_eq!(conversation.message_type(), 5);
        assert_eq!(conversation.respond(1), LocalQuestStep::Show(None));
        assert_eq!(conversation.message_type(), 6);
        assert_eq!(conversation.respond(0), LocalQuestStep::Show(None));
        assert_eq!(conversation.page, 0);
        assert_eq!(conversation.respond(1), LocalQuestStep::Show(None));
        assert_eq!(conversation.respond(1), LocalQuestStep::Show(None));
        assert_eq!(conversation.message_type(), 12);
        assert_eq!(
            conversation.respond(1),
            LocalQuestStep::Show(Some(openstory_protocol::start_quest_packet(
                1035, 2004, false
            )))
        );
        assert_eq!(conversation.pages, ["Hunt the Jr. Sentinel."]);
        assert_eq!(conversation.message_type(), 0);
        assert_eq!(conversation.respond(1), LocalQuestStep::Close(None));
    }

    #[test]
    fn npc_quest_cancel_and_decline_do_not_send_actions() {
        let mut conversation = offer();
        assert_eq!(conversation.respond(-1), LocalQuestStep::Close(None));
        conversation.page = 2;
        assert_eq!(conversation.respond(0), LocalQuestStep::Close(None));
        conversation.accepted_pages.clear();
        assert_eq!(
            conversation.respond(1),
            LocalQuestStep::Close(Some(openstory_protocol::start_quest_packet(
                1035, 2004, false
            )))
        );
    }
}

#[cfg(test)]
mod face_expression_tests {
    use super::*;

    fn expression(delays_ms: &[u64]) -> Option<FaceExpressionRuntime> {
        Some(FaceExpressionRuntime {
            frames: delays_ms
                .iter()
                .map(|delay| FaceExpressionFrameRuntime {
                    delay: Duration::from_millis(*delay),
                    sprites: Vec::new(),
                })
                .collect(),
            frame_index: 0,
            elapsed: Duration::ZERO,
            remaining: FACE_EXPRESSION_DURATION,
        })
    }

    #[test]
    fn single_frame_expression_lasts_three_seconds() {
        let mut face = expression(&[100]);
        advance_face_expression(&mut face, 125);
        advance_face_expression(&mut face, 125);
        assert_eq!(face.as_ref().unwrap().frame_index, 0);
        advance_face_expression(&mut face, 124);
        assert!(face.is_some());
        advance_face_expression(&mut face, 1);
        assert!(face.is_none());
    }

    #[test]
    fn multi_frame_expression_loops_and_expires() {
        let mut face = expression(&[80, 120]);
        advance_face_expression(&mut face, 10);
        assert_eq!(face.as_ref().unwrap().frame_index, 1);
        advance_face_expression(&mut face, 15);
        assert_eq!(face.as_ref().unwrap().frame_index, 0);
        advance_face_expression(&mut face, 255);
        assert!(face.is_some());
        advance_face_expression(&mut face, 95);
        assert!(face.is_none());
    }
}
