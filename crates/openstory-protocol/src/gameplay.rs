//! v83 gameplay packet builders.

use crate::login::{expect_opcode, read_character_look};
use crate::quest::SkillCooldown;
use crate::{CharacterLook, PacketError, PacketReader, PacketWriter};

pub const OPCODE_MOVE_PLAYER: u16 = 41;
pub const OPCODE_CLOCK: u16 = 147;
pub const OPCODE_STOP_CLOCK: u16 = 154;
pub const OPCODE_SET_BACK_EFFECT: u16 = 128;
/// Requests a channel change; the response is a channel transfer packet (opcode 16).
pub const OPCODE_CHANGE_CHANNEL: u16 = 39;
pub const OPCODE_FIELD_EFFECT: u16 = 138;
pub const OPCODE_BLOW_WEATHER: u16 = 142;
pub const OPCODE_SHOW_ITEM_GAIN_INCHAT: u16 = 206;
pub const OPCODE_GENERAL_CHAT: u16 = 49;
pub const OPCODE_SPEND_ABILITY_POINT: u16 = 87;
pub const OPCODE_HEAL_OVER_TIME: u16 = 89;
/// Requests a v83 character to drop mesos onto the field.
pub const OPCODE_DROP_MESO: u16 = 94;
pub const OPCODE_MULTI_CHAT_SEND: u16 = 119;
pub const OPCODE_WHISPER_SEND: u16 = 120;
pub const OPCODE_PARTY_OPERATION: u16 = 62;
pub const OPCODE_BUDDY_LIST: u16 = 63;
pub const OPCODE_MULTI_CHAT_RECEIVED: u16 = 134;
pub const OPCODE_WHISPER_RECEIVED: u16 = 135;
pub const OPCODE_SEND_TV: u16 = 341;
pub const OPCODE_REMOVE_TV: u16 = 342;
pub const OPCODE_ENABLE_TV: u16 = 343;
pub const OPCODE_AUTO_HP_POT: u16 = 336;
pub const OPCODE_AUTO_MP_POT: u16 = 337;
pub const OPCODE_SERVER_MESSAGE: u16 = 68;
pub const OPCODE_SET_AVATAR_MEGAPHONE: u16 = 111;
pub const OPCODE_CLEAR_AVATAR_MEGAPHONE: u16 = 112;
pub const OPCODE_BROADCAST_MSG: u16 = 212;
pub const OPCODE_PLAYER_HINT: u16 = 214;
pub const OPCODE_OX_QUIZ: u16 = 145;
pub const OPCODE_SNOWBALL_STATE: u16 = 281;
pub const OPCODE_HIT_SNOWBALL: u16 = 282;
pub const OPCODE_SNOWBALL_MESSAGE: u16 = 283;
pub const OPCODE_COCONUT_HIT: u16 = 285;
pub const OPCODE_COCONUT_SCORE: u16 = 286;
pub const OPCODE_ARIANT_ARENA_SHOW_RESULT: u16 = 155;
pub const OPCODE_ARIANT_ARENA_USER_SCORE: u16 = 297;
pub const OPCODE_PYRAMID_GAUGE: u16 = 157;
pub const OPCODE_PYRAMID_SCORE: u16 = 158;
pub const OPCODE_DOJO_WARP_UP: u16 = 207;
pub const OPCODE_TOURNAMENT: u16 = 315;
pub const OPCODE_TOURNAMENT_MATCH_TABLE: u16 = 316;
pub const OPCODE_TOURNAMENT_SET_PRIZE: u16 = 317;
pub const OPCODE_TOURNAMENT_UEW: u16 = 318;
pub const OPCODE_FAKE_GM_NOTICE: u16 = 116;
pub const OPCODE_SCROLL_RESULT: u16 = 167;
pub const OPCODE_MONSTER_CARNIVAL_START: u16 = 289;
pub const OPCODE_MONSTER_CARNIVAL_CP: u16 = 290;
pub const OPCODE_MONSTER_CARNIVAL_PARTY_CP: u16 = 291;
pub const OPCODE_MONSTER_CARNIVAL_SUMMON: u16 = 292;
pub const OPCODE_MONSTER_CARNIVAL_MESSAGE: u16 = 293;
pub const OPCODE_MONSTER_CARNIVAL_DIED: u16 = 294;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvatarMegaphone {
    pub item_id: i32,
    pub sender: String,
    pub lines: Vec<String>,
    pub sender_look: CharacterLook,
}

pub fn parse_set_avatar_megaphone(bytes: &[u8]) -> Result<AvatarMegaphone, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SET_AVATAR_MEGAPHONE)?;
    let item_id = packet.read_i32()?;
    let sender = packet.read_string()?;
    let mut lines = Vec::with_capacity(4);
    for _ in 0..4 {
        lines.push(packet.read_string()?);
    }
    packet.read_i32()?; // channel index
    packet.read_i8()?; // whisper flag
    let sender_look = read_character_look(&mut packet)?;
    Ok(AvatarMegaphone {
        item_id,
        sender,
        lines,
        sender_look,
    })
}

pub fn parse_clear_avatar_megaphone(bytes: &[u8]) -> Result<(), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CLEAR_AVATAR_MEGAPHONE)?;
    packet.read_i8()?; // mode
    Ok(())
}

/// Parses the plain message string carried by the v83 FAKE_GM_NOTICE packet.
pub fn parse_fake_gm_notice(bytes: &[u8]) -> Result<String, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FAKE_GM_NOTICE)?;
    packet.read_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MonsterCarnivalEvent {
    Start {
        team: i8,
        cp: i16,
        total_cp: i16,
        enemy_cp: i16,
        enemy_total_cp: i16,
    },
    Cp {
        cp: i16,
        total_cp: i16,
    },
    PartyCp {
        team: i8,
        cp: i16,
        total_cp: i16,
    },
    Summon {
        category: i8,
        count: i8,
        name: String,
    },
    Message {
        code: i8,
    },
    Died {
        team: i8,
        name: String,
        lost_cp: i8,
    },
}

/// Parses one of the six v83 Monster Carnival event packets.
pub fn parse_monster_carnival(bytes: &[u8]) -> Result<MonsterCarnivalEvent, PacketError> {
    let mut packet = PacketReader::new(bytes);
    let opcode = packet.read_u16()?;
    match opcode {
        OPCODE_MONSTER_CARNIVAL_START => {
            let team = packet.read_i8()?;
            let cp = packet.read_i16()?;
            let total_cp = packet.read_i16()?;
            packet.read_i16()?; // team CP (unused by the legacy panel)
            packet.read_i16()?; // team total CP
            let enemy_cp = packet.read_i16()?;
            let enemy_total_cp = packet.read_i16()?;
            packet.read_i16()?; // unused
            packet.read_i64()?; // unused timestamp / padding
            Ok(MonsterCarnivalEvent::Start {
                team,
                cp,
                total_cp,
                enemy_cp,
                enemy_total_cp,
            })
        }
        OPCODE_MONSTER_CARNIVAL_CP => Ok(MonsterCarnivalEvent::Cp {
            cp: packet.read_i16()?,
            total_cp: packet.read_i16()?,
        }),
        OPCODE_MONSTER_CARNIVAL_PARTY_CP => Ok(MonsterCarnivalEvent::PartyCp {
            team: packet.read_i8()?,
            cp: packet.read_i16()?,
            total_cp: packet.read_i16()?,
        }),
        OPCODE_MONSTER_CARNIVAL_SUMMON => Ok(MonsterCarnivalEvent::Summon {
            category: packet.read_i8()?,
            count: packet.read_i8()?,
            name: packet.read_string()?,
        }),
        OPCODE_MONSTER_CARNIVAL_MESSAGE => Ok(MonsterCarnivalEvent::Message {
            code: packet.read_i8()?,
        }),
        OPCODE_MONSTER_CARNIVAL_DIED => Ok(MonsterCarnivalEvent::Died {
            team: packet.read_i8()?,
            name: packet.read_string()?,
            lost_cp: packet.read_i8()?,
        }),
        _ => Err(PacketError::UnexpectedOpcode {
            expected: OPCODE_MONSTER_CARNIVAL_START,
            actual: opcode,
        }),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventNotification {
    PlayerHint(String),
    BroadcastMessage {
        kind: i8,
        message: String,
    },
    OxQuiz {
        asking: bool,
        set: i8,
        question: i16,
    },
    SnowballState {
        team_one_hp: i32,
        team_two_hp: i32,
    },
    SnowballHit {
        damage: i32,
    },
    SnowballMessage {
        team: i8,
        code: i32,
    },
    CoconutHit {
        id: i16,
        kind: i8,
    },
    CoconutScore {
        team_one: i16,
        team_two: i16,
    },
    AriantResult,
    AriantScores(Vec<(String, i32)>),
    PyramidGauge(i32),
    PyramidScore {
        rank: i8,
        exp: i32,
    },
    DojoWarpUp,
    Tournament {
        state: i8,
        sub_state: i8,
    },
    TournamentMatchTable,
    TournamentPrize {
        has_prize: bool,
    },
    TournamentUew(i8),
}

/// Parses v83 event announcements and score updates that the C++ client reports in chat.
pub fn parse_event_notification(bytes: &[u8]) -> Result<EventNotification, PacketError> {
    let mut packet = PacketReader::new(bytes);
    let opcode = packet.read_u16()?;
    match opcode {
        OPCODE_PLAYER_HINT => Ok(EventNotification::PlayerHint(packet.read_string()?)),
        OPCODE_BROADCAST_MSG => Ok(EventNotification::BroadcastMessage {
            kind: packet.read_i8()?,
            message: packet.read_string()?,
        }),
        OPCODE_OX_QUIZ => Ok(EventNotification::OxQuiz {
            asking: packet.read_i8()? != 0,
            set: packet.read_i8()?,
            question: packet.read_i16()?,
        }),
        OPCODE_SNOWBALL_STATE => {
            let state = packet.read_i8()?;
            if state == 0 {
                packet.skip(20)?;
                Ok(EventNotification::SnowballState {
                    team_one_hp: -1,
                    team_two_hp: -1,
                })
            } else {
                let team_one_hp = packet.read_i32()?;
                let team_two_hp = packet.read_i32()?;
                packet.read_i16()?; // team one position
                packet.read_i8()?; // sentinel
                packet.read_i16()?; // team two position
                packet.read_i8()?; // sentinel
                Ok(EventNotification::SnowballState {
                    team_one_hp,
                    team_two_hp,
                })
            }
        }
        OPCODE_HIT_SNOWBALL => {
            packet.read_i8()?; // snowball selector
            Ok(EventNotification::SnowballHit {
                damage: packet.read_i32()?,
            })
        }
        OPCODE_SNOWBALL_MESSAGE => Ok(EventNotification::SnowballMessage {
            team: packet.read_i8()?,
            code: packet.read_i32()?,
        }),
        OPCODE_COCONUT_HIT => {
            let id = packet.read_i16()?;
            packet.read_i16()?; // animation delay
            Ok(EventNotification::CoconutHit {
                id,
                kind: packet.read_i8()?,
            })
        }
        OPCODE_COCONUT_SCORE => Ok(EventNotification::CoconutScore {
            team_one: packet.read_i16()?,
            team_two: packet.read_i16()?,
        }),
        OPCODE_ARIANT_ARENA_SHOW_RESULT => Ok(EventNotification::AriantResult),
        OPCODE_ARIANT_ARENA_USER_SCORE => {
            let count = packet.read_i8()?.max(0) as usize;
            let mut scores = Vec::with_capacity(count);
            for _ in 0..count {
                scores.push((packet.read_string()?, packet.read_i32()?));
            }
            Ok(EventNotification::AriantScores(scores))
        }
        OPCODE_PYRAMID_GAUGE => Ok(EventNotification::PyramidGauge(packet.read_i32()?)),
        OPCODE_PYRAMID_SCORE => Ok(EventNotification::PyramidScore {
            rank: packet.read_i8()?,
            exp: packet.read_i32()?,
        }),
        OPCODE_DOJO_WARP_UP => {
            packet.read_i8()?;
            packet.read_i8()?;
            Ok(EventNotification::DojoWarpUp)
        }
        OPCODE_TOURNAMENT => Ok(EventNotification::Tournament {
            state: packet.read_i8()?,
            sub_state: packet.read_i8()?,
        }),
        OPCODE_TOURNAMENT_MATCH_TABLE => Ok(EventNotification::TournamentMatchTable),
        OPCODE_TOURNAMENT_SET_PRIZE => {
            packet.read_i8()?; // prize set
            let has_prize = packet.read_i8()? != 0;
            if has_prize {
                packet.read_i32()?;
                packet.read_i32()?;
            }
            Ok(EventNotification::TournamentPrize { has_prize })
        }
        OPCODE_TOURNAMENT_UEW => Ok(EventNotification::TournamentUew(packet.read_i8()?)),
        _ => Err(PacketError::UnexpectedOpcode {
            expected: OPCODE_PLAYER_HINT,
            actual: opcode,
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollResult {
    pub character_id: i32,
    pub success: bool,
    pub destroyed: bool,
    pub legendary_spirit: i16,
}

/// Parses the result broadcast sent after attempting to scroll equipment.
pub fn parse_scroll_result(bytes: &[u8]) -> Result<ScrollResult, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SCROLL_RESULT)?;
    Ok(ScrollResult {
        character_id: packet.read_i32()?,
        success: packet.read_bool()?,
        destroyed: packet.read_bool()?,
        legendary_spirit: packet.read_i16()?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerMessageStyle {
    Yellow,
    Megaphone,
    SuperMegaphone,
    Pink,
    LightBlue,
    ItemMegaphone,
    TripleMegaphone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerMessage {
    Notice {
        message: String,
        popup: bool,
    },
    ChatLine {
        message: String,
        style: ServerMessageStyle,
    },
    ScrollNotice {
        message: String,
    },
    NpcBroadcast {
        npc_id: i32,
        message: String,
    },
    ItemMegaphone {
        message: String,
        item_id: Option<i32>,
    },
    TripleMegaphone {
        lines: Vec<String>,
    },
}

/// Parses v83 SERVER_MESSAGE packets, including the optional marker byte used
/// by some server broadcasts and the distinct megaphone payload trailers.
pub fn parse_server_message(bytes: &[u8]) -> Result<ServerMessage, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SERVER_MESSAGE)?;
    let kind = packet.read_i8()?;
    // The legacy client peeks at the next byte and skips it only when it is 1.
    if bytes.get(packet.position()) == Some(&1) {
        packet.skip(1)?;
    }
    let message = packet.read_string()?;

    Ok(match kind {
        0 => ServerMessage::Notice {
            message,
            popup: false,
        },
        1 => ServerMessage::Notice {
            message,
            popup: true,
        },
        2 => ServerMessage::ChatLine {
            message,
            style: ServerMessageStyle::Megaphone,
        },
        3 => {
            packet.read_u8()?; // channel
            packet.read_bool()?; // megaphone ear
            ServerMessage::ChatLine {
                message,
                style: ServerMessageStyle::SuperMegaphone,
            }
        }
        4 => ServerMessage::ScrollNotice { message },
        5 => ServerMessage::ChatLine {
            message,
            style: ServerMessageStyle::Pink,
        },
        6 => ServerMessage::ChatLine {
            message,
            style: ServerMessageStyle::LightBlue,
        },
        7 => ServerMessage::NpcBroadcast {
            npc_id: packet.read_i32()?,
            message,
        },
        8 => {
            packet.read_u8()?; // channel
            packet.read_bool()?; // megaphone ear
            let item_id = if packet.remaining() > 0 && packet.read_bool()? {
                (packet.remaining() >= 4)
                    .then(|| packet.read_i32())
                    .transpose()?
            } else {
                None
            };
            ServerMessage::ItemMegaphone { message, item_id }
        }
        10 => {
            let extra_lines = if packet.remaining() > 0 {
                packet.read_i8()?.max(0)
            } else {
                0
            };
            let mut lines = Vec::with_capacity(usize::from(extra_lines as u8) + 1);
            lines.push(message);
            for _ in 0..extra_lines {
                if packet.is_empty() {
                    break;
                }
                lines.push(packet.read_string()?);
            }
            if packet.remaining() > 0 {
                packet.read_u8()?; // channel
            }
            if packet.remaining() > 0 {
                packet.read_bool()?; // megaphone ear
            }
            ServerMessage::TripleMegaphone { lines }
        }
        _ => ServerMessage::ChatLine {
            message,
            style: ServerMessageStyle::Yellow,
        },
    })
}

fn parse_auto_potion_item(bytes: &[u8], opcode: u16) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, opcode)?;
    packet.read_i32()
}

/// Parses the server-selected automatic HP potion item ID.
pub fn parse_auto_hp_pot(bytes: &[u8]) -> Result<i32, PacketError> {
    parse_auto_potion_item(bytes, OPCODE_AUTO_HP_POT)
}

/// Parses the server-selected automatic MP potion item ID.
pub fn parse_auto_mp_pot(bytes: &[u8]) -> Result<i32, PacketError> {
    parse_auto_potion_item(bytes, OPCODE_AUTO_MP_POT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockUpdate {
    Time { hour: u8, minute: u8, second: u8 },
    Countdown { seconds: i32 },
    Clear,
}

/// Parses the v83 CLOCK packet. Type 1 carries HH:MM:SS, type 2 carries an
/// `i32` countdown in seconds, and type 3 removes the active timer.
pub fn parse_clock(bytes: &[u8]) -> Result<ClockUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CLOCK)?;
    match packet.read_u8()? {
        1 => Ok(ClockUpdate::Time {
            hour: packet.read_u8()?,
            minute: packet.read_u8()?,
            second: packet.read_u8()?,
        }),
        2 => Ok(ClockUpdate::Countdown {
            seconds: packet.read_i32()?,
        }),
        3 => Ok(ClockUpdate::Clear),
        kind => Err(PacketError::InvalidClockType(kind)),
    }
}

/// Parses STOP_CLOCK, whose v83 payload contains one marker byte.
pub fn parse_stop_clock(bytes: &[u8]) -> Result<(), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_STOP_CLOCK)?;
    packet.read_u8()?;
    Ok(())
}

const MAPLE_TV_LINE_COUNT: usize = 5;
const MAX_MAPLE_TV_LINE_BYTES: usize = 256;
const MAPLE_TV_DEFAULT_MS: u32 = 15_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapleTvBroadcast {
    pub has_partner: bool,
    pub type_id: u8,
    pub sender_look: CharacterLook,
    pub partner_look: Option<CharacterLook>,
    pub lines: Vec<String>,
    pub remaining_ms: u32,
}

/// Parses the legacy and Cosmic layouts of the v83 world-wide Maple TV broadcast.
pub fn parse_send_tv(bytes: &[u8]) -> Result<MapleTvBroadcast, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SEND_TV)?;
    let has_partner = packet.read_u8()? == 3;
    let type_id = packet.read_u8()?;
    let sender_look = read_character_look(&mut packet)?;
    let (partner_look, lines, remaining_ms) =
        match read_cosmic_maple_tv(packet.clone(), has_partner) {
            Ok(content) => content,
            Err(_) => {
                let partner_look = has_partner
                    .then(|| read_character_look(&mut packet))
                    .transpose()?;
                let lines = read_maple_tv_lines(&mut packet)?;
                let duration = match packet.remaining() {
                    0 => 0,
                    4 => packet.read_i32()?,
                    remaining => return Err(PacketError::InvalidFrameLength(remaining)),
                };
                (partner_look, lines, duration)
            }
        };
    Ok(MapleTvBroadcast {
        has_partner,
        type_id,
        sender_look,
        partner_look,
        lines,
        remaining_ms: u32::try_from(remaining_ms)
            .ok()
            .filter(|&duration| duration > 0)
            .unwrap_or(MAPLE_TV_DEFAULT_MS),
    })
}

fn read_cosmic_maple_tv(
    mut packet: PacketReader<'_>,
    has_partner: bool,
) -> Result<(Option<CharacterLook>, Vec<String>, i32), PacketError> {
    // Cosmic puts two names before the message and the partner look at the end.
    for has_name in [true, has_partner] {
        let length = usize::from(packet.read_u16()?);
        if length > 13 || (length != 0) != has_name {
            return Err(PacketError::InvalidFrameLength(length));
        }
        packet.skip(length)?;
    }
    let lines = read_maple_tv_lines(&mut packet)?;
    let duration = packet.read_i32()?;
    let partner_look = has_partner
        .then(|| read_character_look(&mut packet))
        .transpose()?;
    if !packet.is_empty() {
        return Err(PacketError::InvalidFrameLength(packet.remaining()));
    }
    // Cosmic writes a fixed 1337 marker and sends REMOVE_TV after 15, 30, or 60
    // seconds. Allow the longest broadcast in case REMOVE_TV is missed.
    let duration = if duration == 1337 { 60_000 } else { duration };
    Ok((partner_look, lines, duration))
}

fn read_maple_tv_lines(packet: &mut PacketReader<'_>) -> Result<Vec<String>, PacketError> {
    (0..MAPLE_TV_LINE_COUNT)
        .map(|_| {
            let length = usize::from(packet.read_u16()?);
            if length > MAX_MAPLE_TV_LINE_BYTES {
                return Err(PacketError::StringTooLong(length));
            }
            packet.read_string_bytes(length)
        })
        .collect()
}

pub fn parse_remove_tv(bytes: &[u8]) -> Result<(), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_TV)
}

/// The v83 client currently has no visual action for ENABLE_TV, but consumes
/// its full payload so malformed/truncated packets are still detected.
pub fn parse_enable_tv(bytes: &[u8]) -> Result<(i32, u8), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_ENABLE_TV)?;
    Ok((packet.read_i32()?, packet.read_u8()?))
}

/// Builds the v83 in-game channel switch request: `channel: u8`, `tick: i32`.
/// The legacy client sends a zero tick for this transition.
pub fn change_channel_packet(channel: u8) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_CHANGE_CHANNEL);
    packet.write_u8(channel);
    packet.write_i32(0);
    packet.into_bytes()
}
const MAX_PET_SLOTS: u8 = 3;
const MAX_CHARACTER_INFO_PETS: usize = 3;
const MAX_CHARACTER_WISHLIST: usize = 10;
const MAX_CHARACTER_MEDAL_QUESTS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityStat {
    Hp,
    Mp,
    Strength,
    Dexterity,
    Intelligence,
    Luck,
}

impl AbilityStat {
    const fn maple_stat_mask(self) -> u32 {
        match self {
            Self::Hp => 0x0000_0400,
            Self::Mp => 0x0000_1000,
            Self::Strength => 0x0000_0040,
            Self::Dexterity => 0x0000_0080,
            Self::Intelligence => 0x0000_0100,
            Self::Luck => 0x0000_0200,
        }
    }
}

/// Builds a v83 `SPEND_AP` request for one server-authoritative stat point.
pub fn spend_ability_point_packet(stat: AbilityStat, client_tick: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_SPEND_ABILITY_POINT);
    packet.write_i32(client_tick);
    packet.write_u32(stat.maple_stat_mask());
    packet.into_bytes()
}
pub const OPCODE_PARTY_OPERATION_SEND: u16 = 124;
pub const OPCODE_BUDDY_LIST_MODIFY: u16 = 130;
pub const OPCODE_DENY_PARTY_INVITE: u16 = 125;
pub const OPCODE_CHANGE_MAP: u16 = 38;
pub const OPCODE_SPAWN_CHARACTER: u16 = 160;
pub const OPCODE_REMOVE_CHARACTER: u16 = 161;
pub const OPCODE_CHAT_RECEIVED: u16 = 162;
pub const OPCODE_CHALKBOARD: u16 = 164;
pub const OPCODE_CHARACTER_MOVED: u16 = 185;
pub const OPCODE_GIVE_BUFF: u16 = 32;
pub const OPCODE_CANCEL_BUFF: u16 = 33;
pub const OPCODE_GIVE_FOREIGN_BUFF: u16 = 199;
pub const OPCODE_CANCEL_FOREIGN_BUFF: u16 = 200;
pub const OPCODE_DAMAGE_PLAYER: u16 = 192;
pub const OPCODE_TAKE_DAMAGE: u16 = 48;
/// Cosmic's custom-packet handler uses this client-to-server opcode.
pub const OPCODE_CUSTOM_PACKET: u16 = 0x3713;
pub const OPCODE_ATTACKED_CLOSE: u16 = 186;
pub const OPCODE_ATTACKED_RANGED: u16 = 187;
pub const OPCODE_ATTACKED_MAGIC: u16 = 188;
pub const OPCODE_UPDATE_CHARACTER_LOOK: u16 = 197;
pub const OPCODE_SHOW_ITEM_EFFECT: u16 = 194;
pub const OPCODE_UPDATE_CHARACTER_BOX: u16 = 165;
pub const OPCODE_CHARACTER_INFO: u16 = 61;
pub const OPCODE_CHARACTER_INFO_REQUEST: u16 = 97;
/// Server-to-client opcode 48; the client-to-server direction uses 48 for TAKE_DAMAGE.
pub const OPCODE_SET_TAMING_MOB_INFO: u16 = 48;
pub const OPCODE_FAME_RESPONSE: u16 = 38;
pub const OPCODE_GIVE_FAME: u16 = 95;
pub const OPCODE_SKILL_LEARN_ITEM_RESULT: u16 = 51;
pub const OPCODE_FORCED_STAT_SET: u16 = 34;
pub const OPCODE_RECALCULATE_STATS: u16 = 35;
pub const OPCODE_FACIAL_EXPRESSION: u16 = 193;
pub const OPCODE_FACE_EXPRESSION: u16 = 51;
pub const OPCODE_SHOW_FOREIGN_EFFECT: u16 = 198;
pub const OPCODE_SHOW_CHAIR: u16 = 196;
pub const OPCODE_CANCEL_CHAIR_BROADCAST: u16 = 205;
pub const OPCODE_SKILL_EFFECT: u16 = 190;
pub const OPCODE_CANCEL_SKILL_EFFECT: u16 = 191;
pub const OPCODE_THROW_GRENADE: u16 = 204;
pub const OPCODE_SPAWN_NPC: u16 = 257;
pub const OPCODE_REMOVE_NPC: u16 = 258;
pub const OPCODE_SPAWN_NPC_CONTROLLER: u16 = 259;
pub const OPCODE_IMITATED_NPC: u16 = 81;
pub const OPCODE_SPAWN_PORTAL: u16 = 67;
pub const OPCODE_SPAWN_DOOR: u16 = 275;
pub const OPCODE_REMOVE_DOOR: u16 = 276;
pub const OPCODE_SPAWN_MOB: u16 = 236;
pub const OPCODE_KILL_MOB: u16 = 237;
pub const OPCODE_SPAWN_MOB_CONTROLLER: u16 = 238;
pub const OPCODE_MOB_MOVED: u16 = 239;
pub const OPCODE_MOVE_MOB_RESPONSE: u16 = 240;
pub const OPCODE_APPLY_MOB_STATUS: u16 = 242;
pub const OPCODE_CANCEL_MOB_STATUS: u16 = 243;
pub const OPCODE_DAMAGE_MOB: u16 = 246;
pub const OPCODE_SHOW_MOB_HP: u16 = 250;
pub const OPCODE_SPAWN_SUMMON: u16 = 175;
pub const OPCODE_REMOVE_SUMMON: u16 = 176;
pub const OPCODE_MOVE_SUMMON: u16 = 177;
pub const OPCODE_SPAWN_DRAGON: u16 = 181;
pub const OPCODE_MOVE_DRAGON: u16 = 182;
pub const OPCODE_REMOVE_DRAGON: u16 = 183;
pub const OPCODE_SPAWN_PET_RECEIVED: u16 = 168;
pub const OPCODE_MOVE_PET: u16 = 170;
pub const OPCODE_SEND_MOVE_PET: u16 = 167;
pub const OPCODE_PET_LOOT: u16 = 170;
pub const OPCODE_PET_CHAT_RECEIVED: u16 = 171;
pub const OPCODE_PET_NAME_CHANGE: u16 = 172;
pub const OPCODE_PET_EXCEPTION_LIST: u16 = 173;
pub const OPCODE_PET_COMMAND_RECEIVED: u16 = 174;
pub const OPCODE_SUMMON_ATTACK: u16 = 178;
pub const OPCODE_DAMAGE_SUMMON: u16 = 179;
pub const OPCODE_SUMMON_SKILL: u16 = 180;
pub const OPCODE_SPAWN_MIST: u16 = 273;
pub const OPCODE_REMOVE_MIST: u16 = 274;
pub const OPCODE_MOVE_MOB: u16 = 188;
pub const OPCODE_PICKUP_ITEM: u16 = 202;
pub const OPCODE_DROP_LOOT: u16 = 268;
pub const OPCODE_REMOVE_LOOT: u16 = 269;
pub const OPCODE_HIT_REACTOR: u16 = 277;
pub const OPCODE_SPAWN_REACTOR: u16 = 279;
pub const OPCODE_REMOVE_REACTOR: u16 = 280;
pub const OPCODE_DAMAGE_REACTOR: u16 = 205;
pub const OPCODE_UPDATE_PARTY_MEMBER_HP: u16 = 201;
pub const OPCODE_TALK_TO_NPC: u16 = 58;
pub const OPCODE_NPC_TALK_MORE: u16 = 60;
pub const OPCODE_NPC_SHOP_ACTION: u16 = 61;
pub const OPCODE_NPC_ACTION: u16 = 260;
pub const OPCODE_SET_NPC_SCRIPTABLE: u16 = 263;
pub const OPCODE_FIELD_OBSTACLE_ONE: u16 = 139;
pub const OPCODE_FIELD_OBSTACLE_ONOFF: u16 = 140;
pub const OPCODE_SET_TRACTION: u16 = 141;
pub const OPCODE_ADD_COOLDOWN: u16 = 234;
pub const OPCODE_SHOW_COMBO: u16 = 225;
pub const OPCODE_NPC_DIALOGUE: u16 = 304;
pub const OPCODE_OPEN_NPC_SHOP: u16 = 305;
pub const OPCODE_CONFIRM_NPC_SHOP_TRANSACTION: u16 = 306;
pub const OPCODE_CHARACTER_STAT_UPDATE: u16 = crate::login::OPCODE_CHARACTER_STAT_UPDATE;
pub const OPCODE_GUILD_NAME_CHANGED: u16 = 202;
pub const OPCODE_GUILD_MARK_CHANGED: u16 = 203;
const BUFFSTAT_BATTLESHIP: u64 = 0x0000_000A_0000_0040;
const SKILL_MESO_EXPLOSION: i32 = 4_211_006;
const SKILL_RAPID_FIRE: i32 = 5_221_004;
const SKILL_PIERCE: i32 = 5_721_001;
const SKILL_PIERCE_ARROW: i32 = 4_341_002;
const SKILL_RAPID_FIRE_CROSSBOW: i32 = 4_341_003;

pub const OPCODE_CLOSE_ATTACK: u16 = 44;
pub const OPCODE_RANGED_ATTACK: u16 = 45;
pub const OPCODE_MAGIC_ATTACK: u16 = 46;
pub const OPCODE_TOUCH_MONSTER_ATTACK: u16 = 47;
pub const OPCODE_LEFT_KNOCK_BACK: u16 = 284;

/// Validates the empty v83 response that applies the legacy left-knockback impulse.
pub fn parse_left_knockback(bytes: &[u8]) -> Result<(), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_LEFT_KNOCK_BACK)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackType {
    Close,
    Ranged,
    Magic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttackDamageTarget {
    pub object_id: i32,
    pub damage_lines: Vec<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerAttackPacket {
    pub attack_type: AttackType,
    pub hit_count: u8,
    pub skill_id: i32,
    pub charge: i32,
    pub display: u8,
    pub to_left: bool,
    pub stance: u8,
    /// Signed attack-speed modifier encoded as one byte by the v83 protocol.
    pub speed: i8,
    pub targets: Vec<AttackDamageTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MesoExplosionTarget {
    pub object_id: i32,
    pub current_x: i16,
    pub current_y: i16,
    pub next_x: i16,
    pub next_y: i16,
    pub damage_lines: Vec<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCharacterSpawn {
    pub id: i32,
    pub name: String,
    pub guild_name: String,
    pub guild_mark: GuildMark,
    pub level: u8,
    pub job: u16,
    pub look: CharacterLook,
    pub item_effect_id: i32,
    pub x: i16,
    pub y: i16,
    pub stance: u8,
    /// Mount item ID sent in the v83 foreign-character spawn body, or zero when unmounted.
    pub riding_mount: i32,
    pub morph_id: Option<i16>,
    pub combo: Option<u8>,
    pub pets: Vec<MapPetSpawn>,
    pub mini_room: Option<CharacterMiniRoom>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuildMark {
    pub background: i16,
    pub background_color: i8,
    pub emblem: i16,
    pub emblem_color: i8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteGuildNameUpdate {
    pub character_id: i32,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoteGuildMarkUpdate {
    pub character_id: i32,
    pub mark: Option<GuildMark>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterMiniRoom {
    pub room_type: i8,
    pub object_id: i32,
    pub description: String,
    pub skin: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCharacterMiniRoomUpdate {
    pub character_id: i32,
    pub mini_room: Option<CharacterMiniRoom>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCharacterChalkboardUpdate {
    pub character_id: i32,
    pub text: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoteCharacterItemEffect {
    pub character_id: i32,
    /// Zero clears the persistent `Effect.nx/ItemEff.img` aura.
    pub item_id: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterInfoPet {
    pub item_id: i32,
    pub name: String,
    pub level: u8,
    pub closeness: i16,
    pub fullness: u8,
    pub label_ring_item_id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterMountInfo {
    pub level: i32,
    pub experience: i32,
    pub tiredness: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TamingMobInfo {
    pub character_id: i32,
    pub mount: CharacterMountInfo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterMedalInfo {
    pub item_id: i32,
    pub quest_ids: Vec<i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterMonsterBookInfo {
    pub level: i32,
    pub normal_cards: i32,
    pub special_cards: i32,
    pub total_cards: i32,
    pub cover_item_id: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterInfoReply {
    pub character_id: i32,
    pub level: u8,
    pub job: u16,
    pub fame: i16,
    pub married: bool,
    pub guild: String,
    pub alliance: String,
    pub pets: Vec<CharacterInfoPet>,
    pub mount: Option<CharacterMountInfo>,
    pub wishlist: Vec<i32>,
    pub monster_book: CharacterMonsterBookInfo,
    pub medal: Option<CharacterMedalInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FameResponse {
    Success {
        character_name: String,
        raised: bool,
        fame: i16,
    },
    CannotFameSelf,
    AlreadyFamed,
    TargetLevelTooLow,
    PlayerLevelTooLow,
    Unknown(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillLearnItemResult {
    pub character_id: i32,
    pub marker: u8,
    pub skill_id: i32,
    pub max_level: i32,
    pub can_use: bool,
    pub success: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForcedStatSet {
    pub strength: Option<u16>,
    pub dexterity: Option<u16>,
    pub intelligence: Option<u16>,
    pub luck: Option<u16>,
    pub weapon_attack: Option<i16>,
    pub weapon_defense: Option<i16>,
    pub magic_attack: Option<i16>,
    pub magic_defense: Option<i16>,
    pub accuracy: Option<i16>,
    pub avoidability: Option<i16>,
    pub speed: Option<u8>,
    pub jump: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapPetSpawn {
    pub character_id: i32,
    pub slot: u8,
    pub item_id: i32,
    pub name: String,
    pub unique_id: i32,
    pub x: i16,
    pub y: i16,
    pub stance: u8,
    pub foothold: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PetSpawnEvent {
    Spawn(MapPetSpawn),
    Remove {
        character_id: i32,
        slot: u8,
        hunger: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapPetMovement {
    pub character_id: i32,
    pub slot: u8,
    pub pet_id: i32,
    pub fragments: Vec<MovementFragment>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetChatUpdate {
    pub character_id: i32,
    pub slot: u8,
    pub act: i8,
    pub text: String,
    pub balloon_type: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetNameChange {
    pub character_id: i32,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetExceptionList {
    pub character_id: i32,
    pub pet_index: i8,
    pub pet_id: i64,
    pub count: i8,
    pub excluded_item_ids: Vec<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PetCommandUpdate {
    pub character_id: i32,
    pub slot: u8,
    pub interaction_type: i8,
    pub animation: i8,
    pub talk: bool,
    pub balloon_type: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub character_id: i32,
    pub gm: bool,
    pub message: String,
    pub chat_type: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiChatType {
    Buddy,
    Party,
    Guild,
    Alliance,
}

impl MultiChatType {
    const fn wire_value(self) -> i8 {
        match self {
            Self::Buddy => 0,
            Self::Party => 1,
            Self::Guild => 2,
            Self::Alliance => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiChatMessage {
    pub chat_type: i8,
    pub from: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartyMember {
    pub character_id: i32,
    pub name: String,
    pub job: i32,
    pub level: i32,
    /// A nonnegative value is the server channel; a negative value means offline.
    pub channel: i32,
    pub map_id: i32,
    pub hp: Option<(i32, i32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartySnapshot {
    pub party_id: i32,
    pub leader_id: i32,
    pub members: Vec<PartyMember>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartyEvent {
    Invite {
        party_id: i32,
        from: String,
    },
    Created {
        party_id: i32,
    },
    Snapshot(PartySnapshot),
    Removed {
        party_id: i32,
        character_id: i32,
        disbanded: bool,
        expelled: bool,
        name: String,
        snapshot: Option<PartySnapshot>,
    },
    MemberJoined {
        party_id: i32,
        name: String,
        snapshot: Option<PartySnapshot>,
    },
    LeaderChanged {
        character_id: i32,
    },
    Status {
        code: i8,
        name: Option<String>,
    },
    DoorUpdated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartyMemberHp {
    pub character_id: i32,
    pub hp: i32,
    pub max_hp: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuddyEntry {
    pub character_id: i32,
    pub name: String,
    pub status: i8,
    /// A nonnegative value is the zero-based server channel; negative is offline.
    pub channel: i32,
    pub group: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuddyEvent {
    FullList(Vec<BuddyEntry>),
    Invite { character_id: i32, name: String },
    Channel { character_id: i32, channel: i32 },
    Capacity(u8),
    Error(i8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhisperMessage {
    Incoming {
        from: String,
        channel: i8,
        from_admin: bool,
        message: String,
    },
    FindResult {
        name: String,
        result: i8,
    },
    DeliveryResult {
        name: String,
        result: i8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCharacterMovement {
    pub id: i32,
    pub fragments: Vec<MovementFragment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoteFacialExpression {
    pub character_id: i32,
    pub expression: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteAttackType {
    Close,
    Ranged,
    Magic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoteAttackDamage {
    pub damage: i32,
    pub critical: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemotePlayerDamage {
    pub character_id: i32,
    pub skill: i8,
    pub damage: i32,
    pub monster_id: Option<i32>,
    pub direction: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteAttackTarget {
    pub object_id: i32,
    pub damage_lines: Vec<RemoteAttackDamage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCharacterAttack {
    pub attacker_id: i32,
    pub attack_type: RemoteAttackType,
    pub skill_level: u8,
    pub skill_id: i32,
    pub display: u8,
    pub to_left: bool,
    pub stance: u8,
    pub speed: i8,
    pub bullet_id: i32,
    pub hit_count: u8,
    pub targets: Vec<RemoteAttackTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForeignSkillEffect {
    pub character_id: i32,
    pub skill_id: i32,
    pub level: i8,
    pub flags: i8,
    pub speed: i8,
    pub direction: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrenadeEffect {
    pub character_id: i32,
    pub x: i32,
    pub y: i32,
    pub skill_id: i32,
    pub skill_level: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForeignCharacterEffect {
    pub character_id: i32,
    pub effect_type: i8,
    /// Maker result: zero is success, nonzero is failure. Other effects use zero.
    pub variant: i8,
    /// Positive recovery amount for foreign character effect type 10.
    pub heal_amount: Option<i8>,
    pub skill_id: Option<i32>,
    pub level: i8,
    pub direction: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemGainInChat {
    Item { item_id: i32, quantity: i32 },
    MonsterBookCard,
    SkillUse { skill_id: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteCharacterLookUpdate {
    pub id: i32,
    pub look: CharacterLook,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapNpcSpawn {
    pub object_id: i32,
    pub npc_id: i32,
    pub x: i16,
    pub y: i16,
    pub flipped: bool,
    pub foothold: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImitatedNpcUpdate {
    Remove { object_id: i32 },
    SetPlayerLook { npc_id: i32, look: CharacterLook },
    Ignore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapDoorSpawn {
    pub owner_id: i32,
    pub x: i16,
    pub y: i16,
    pub launched: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapTownPortalUpdate {
    Spawn {
        town_map_id: i32,
        target_map_id: i32,
        x: i16,
        y: i16,
    },
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapChairShow {
    pub character_id: i32,
    pub item_id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapChairCancel {
    pub character_id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapDropSpawn {
    pub object_id: i32,
    pub item_id: i32,
    pub meso: bool,
    pub owner_id: i32,
    pub pickup_type: i8,
    pub destination_x: i16,
    pub destination_y: i16,
    pub source_x: i16,
    pub source_y: i16,
    pub mode: i8,
    pub player_drop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapDropRemove {
    pub object_id: i32,
    pub mode: i8,
    pub looter_id: Option<i32>,
    pub looted_by_pet: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapReactorSpawn {
    pub object_id: i32,
    pub reactor_id: i32,
    pub state: i8,
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapReactorState {
    pub object_id: i32,
    pub state: i8,
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NpcControllerUpdate {
    Remove { object_id: i32 },
    Spawn(MapNpcSpawn),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcDialogue {
    pub npc_id: i32,
    pub message_type: i8,
    pub speaker: i8,
    pub text: String,
    pub number_bounds: Option<(i32, i32, i32)>,
    pub styles: Vec<i32>,
    /// Previous/next buttons on a normal v83 dialogue page.
    pub navigation: Option<(bool, bool)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcShopItem {
    pub item_id: i32,
    pub price: i32,
    pub pitch: i32,
    pub time: i32,
    pub charge_price: i16,
    pub buyable: i16,
    pub rechargeable: bool,
    pub slot: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcShop {
    pub npc_id: i32,
    pub items: Vec<NpcShopItem>,
    pub currency_item_id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcAction {
    pub object_id: i32,
    pub action: Option<i8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldObstacleToggle {
    pub name: String,
    pub mode: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldEffect {
    BossHp {
        template_id: i32,
        current: i32,
        maximum: i32,
        color: u8,
        background_color: u8,
    },
    ScreenAnimation(String),
    Sound(String),
    Music(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlowWeatherUpdate {
    /// v83 uses 0 to clear weather, 1 for snow, and 2 for rain.
    pub kind: i8,
    /// Cash weather item ID. Zero means there is no weather item.
    pub item_id: i32,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CharacterStatChange {
    Skin(u8),
    Face(i32),
    Hair(i32),
    Level(u8),
    Job(u16),
    Strength(u16),
    Dexterity(u16),
    Intelligence(u16),
    Luck(u16),
    Hp(u16),
    MaxHp(u16),
    Mp(u16),
    MaxMp(u16),
    AbilityPoints(u16),
    SkillPoints(u16),
    SkillPointTable(Vec<(u8, u8)>),
    Experience(i32),
    Fame(u16),
    Meso(i32),
    Pet(i32),
    GachaExperience(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterStatUpdate {
    pub enable_actions: bool,
    pub changes: Vec<CharacterStatChange>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuffMaskGroup {
    First,
    Second,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuffStatKey {
    pub group: BuffMaskGroup,
    pub flag: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterBuffEntry {
    pub key: BuffStatKey,
    pub value: i16,
    pub skill_id: i32,
    pub duration_ms: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterBuffUpdate {
    pub entries: Vec<CharacterBuffEntry>,
    pub homing_target: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterBuffCancel {
    pub first_mask: u64,
    pub second_mask: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForeignMobDiseaseEffect {
    pub character_id: i32,
    pub skill_type: u16,
    pub skill_level: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForeignCharacterBuffUpdate {
    pub character_id: i32,
    /// `Some(true)` marks Dark Sight active; unrelated buff updates leave it unchanged.
    pub hidden: Option<bool>,
    /// Present for Monster Riding's custom foreign-buff payload.
    pub mount_item_id: Option<i32>,
    pub combo: Option<i16>,
    pub morph_id: Option<i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForeignCharacterBuffCancel {
    pub character_id: i32,
    pub first_mask: u64,
    pub second_mask: u64,
    /// `true` when the cancellation mask removes Dark Sight.
    pub cancel_hidden: bool,
    /// `true` when the cancellation mask removes Monster Riding.
    pub cancel_mount: bool,
}

/// Parses v83 foreign-character buffs. Dark Sight visibility and Monster Riding
/// mount IDs are retained; other values are consumed to keep the payload aligned.
pub fn parse_foreign_character_buff(
    bytes: &[u8],
) -> Result<ForeignCharacterBuffUpdate, PacketError> {
    const MONSTER_RIDING: u64 = 0x0020_0000_0000_0000;
    const DARK_SIGHT: u64 = 0x0000_0400_0000_0000;

    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_GIVE_FOREIGN_BUFF)?;
    let character_id = packet.read_i32()?;
    let first_mask = packet.read_u64()?;
    let second_mask = packet.read_u64()?;

    if first_mask & MONSTER_RIDING != 0 {
        packet.read_i16()?;
        let mount_item_id = packet.read_i32()?;
        packet.skip(packet.remaining())?;
        return Ok(ForeignCharacterBuffUpdate {
            character_id,
            hidden: None,
            mount_item_id: Some(mount_item_id),
            combo: None,
            morph_id: None,
        });
    }
    for bit in 0..64 {
        if first_mask & (1_u64 << bit) != 0 {
            packet.read_i16()?;
        }
    }
    let mut combo = None;
    let mut morph_id = None;
    for bit in 0..64 {
        if second_mask & (1_u64 << bit) != 0 {
            let value = packet.read_i16()?;
            if bit == 53 {
                combo = Some(value);
            }
            if bit == 1 {
                morph_id = Some(value);
            }
        }
    }
    packet.skip(packet.remaining())?;
    Ok(ForeignCharacterBuffUpdate {
        character_id,
        hidden: (second_mask & DARK_SIGHT != 0).then_some(true),
        mount_item_id: None,
        combo,
        morph_id,
    })
}

/// Parses v83 foreign-buff cancellations and identifies Dark Sight removal.
pub fn parse_foreign_character_buff_cancel(
    bytes: &[u8],
) -> Result<ForeignCharacterBuffCancel, PacketError> {
    const MONSTER_RIDING: u64 = 0x0020_0000_0000_0000;
    const DARK_SIGHT: u64 = 0x0000_0400_0000_0000;

    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CANCEL_FOREIGN_BUFF)?;
    let character_id = packet.read_i32()?;
    let first_mask = packet.read_u64()?;
    let second_mask = packet.read_u64()?;
    packet.skip(packet.remaining())?;
    Ok(ForeignCharacterBuffCancel {
        character_id,
        first_mask,
        second_mask,
        cancel_hidden: second_mask & DARK_SIGHT != 0,
        cancel_mount: first_mask & MONSTER_RIDING != 0,
    })
}

/// Reads the mob-skill identity from a disease-only `GIVE_FOREIGN_BUFF`.
/// Cosmic encodes the disease source as two shorts (mob skill type, level);
/// Poison also carries its damage value first. Its special persisted Slow
/// packet uses the legacy first-mask bit instead of Disease::SLOW's usual bit.
/// Other foreign buffs have different payload layouts, so they return `None`.
pub fn parse_foreign_mob_disease_effect(
    bytes: &[u8],
) -> Result<Option<ForeignMobDiseaseEffect>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_GIVE_FOREIGN_BUFF)?;
    let character_id = packet.read_i32()?;
    let first_mask = packet.read_u64()?;
    let second_mask = packet.read_u64()?;

    let slow_first_mask = 0x0000_0800_0000_0000;
    let slow_first_only = first_mask == slow_first_mask && second_mask == 0;
    let disease_mask = 0xC01E_0000_0008_4081_u64;
    if !slow_first_only && (first_mask != 0 || second_mask == 0 || second_mask & !disease_mask != 0)
    {
        return Ok(None);
    }

    let mut mask = if slow_first_only { 1 } else { second_mask };
    let mut effect = None;
    while mask != 0 {
        let flag = 1_u64 << mask.trailing_zeros();
        mask &= !flag;

        // Disease::POISON (0x4000000000000) serializes one extra short value.
        if !slow_first_only && flag == 0x0004_0000_0000_0000 {
            let _damage = packet.read_i16()?;
        }
        let skill_type = packet.read_u16()?;
        let skill_level = packet.read_u16()?;
        let expected_skill_type = match flag {
            0x0000_0000_0000_0001 => 126, // Slow.
            0x0000_0000_0000_0080 => 128, // Seduce.
            0x0000_0000_0000_4000 => 133, // Zombify/Undead.
            0x0000_0000_0008_0000 => 132, // Confuse.
            0x0002_0000_0000_0000 => 123, // Stun.
            0x0004_0000_0000_0000 => 125, // Poison.
            0x0008_0000_0000_0000 => 120, // Seal.
            0x0010_0000_0000_0000 => 121, // Darkness.
            0x4000_0000_0000_0000 => 122, // Weaken.
            0x8000_0000_0000_0000 => 124, // Curse.
            _ if slow_first_only => 126,
            _ => 0,
        };
        if skill_type == expected_skill_type && skill_level != 0 {
            effect = Some(ForeignMobDiseaseEffect {
                character_id,
                skill_type,
                skill_level,
            });
        }
    }
    if packet.remaining() != 4 || packet.read_i16()? != 0 || packet.read_i16()? != 900 {
        return Ok(None);
    }
    Ok(effect)
}

pub fn parse_character_buff_update(bytes: &[u8]) -> Result<CharacterBuffUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_GIVE_BUFF)?;
    let first_mask = packet.read_u64()?;
    let second_mask = packet.read_u64()?;
    let mut entries =
        Vec::with_capacity(first_mask.count_ones() as usize + second_mask.count_ones() as usize);

    // Pirate Dash uses a distinct wire layout: a two-byte prefix followed by
    // 32-bit values and a duration in seconds for each first-mask flag.
    const DASH_FLAGS: u64 = 0x0018_0000_0000_0000;
    if first_mask != 0 && first_mask & !DASH_FLAGS == 0 && second_mask == 0 {
        packet.skip(2)?;
        let mut mask = first_mask;
        while mask != 0 {
            let flag = 1_u64 << mask.trailing_zeros();
            let value = packet.read_i32()?;
            let skill_id = packet.read_i32()?;
            packet.skip(5)?;
            let duration_ms = i32::from(packet.read_u16()?).saturating_mul(1000);
            entries.push(CharacterBuffEntry {
                key: BuffStatKey {
                    group: BuffMaskGroup::First,
                    flag,
                },
                value: value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
                skill_id,
                duration_ms,
            });
            mask &= !flag;
        }
        return Ok(CharacterBuffUpdate {
            entries,
            homing_target: None,
        });
    }

    // Battleship is represented by three overlapping server bits, but carries
    // one record. The legacy client treats this exact mask as a special case.
    if second_mask == BUFFSTAT_BATTLESHIP {
        entries.push(read_character_buff_entry(
            &mut packet,
            BuffMaskGroup::Second,
            BUFFSTAT_BATTLESHIP,
        )?);
    } else {
        read_character_buff_entries(&mut packet, BuffMaskGroup::First, first_mask, &mut entries)?;
        read_character_buff_entries(
            &mut packet,
            BuffMaskGroup::Second,
            second_mask,
            &mut entries,
        )?;
    }

    let homing_target = if first_mask & 0x0080_0000_0000_0000 != 0 {
        packet.skip(5)?;
        Some(packet.read_i32()?)
    } else {
        None
    };
    Ok(CharacterBuffUpdate {
        entries,
        homing_target,
    })
}

pub fn parse_character_buff_cancel(bytes: &[u8]) -> Result<CharacterBuffCancel, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CANCEL_BUFF)?;
    Ok(CharacterBuffCancel {
        first_mask: packet.read_u64()?,
        second_mask: packet.read_u64()?,
    })
}

fn read_character_buff_entries(
    packet: &mut PacketReader<'_>,
    group: BuffMaskGroup,
    mut mask: u64,
    entries: &mut Vec<CharacterBuffEntry>,
) -> Result<(), PacketError> {
    // Consume in bit order so every set bit maps to exactly one 10-byte record,
    // including bits that currently have no gameplay effect in this port.
    while mask != 0 {
        let bit = 1_u64 << mask.trailing_zeros();
        entries.push(read_character_buff_entry(packet, group, bit)?);
        mask &= !bit;
    }
    Ok(())
}

fn read_character_buff_entry(
    packet: &mut PacketReader<'_>,
    group: BuffMaskGroup,
    flag: u64,
) -> Result<CharacterBuffEntry, PacketError> {
    Ok(CharacterBuffEntry {
        key: BuffStatKey { group, flag },
        value: packet.read_i16()?,
        skill_id: packet.read_i32()?,
        duration_ms: packet.read_i32()?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapMobSpawn {
    pub object_id: i32,
    pub mob_id: i32,
    pub control_mode: i8,
    pub x: i16,
    pub y: i16,
    pub stance: u8,
    pub foothold: u16,
    pub team: i8,
    pub is_new_spawn: bool,
    pub spawn_effect: i8,
    pub parent_object_id: Option<i32>,
    pub targetable: bool,
    pub statuses: Vec<MobStatusEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MobControllerUpdate {
    Control { object_id: i32, mode: i8 },
    Spawn(MapMobSpawn),
    NoSpawnData { object_id: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapMobMovement {
    pub object_id: i32,
    pub skill_possible: bool,
    pub action: i8,
    pub skill_id: u8,
    pub skill_level: u8,
    pub option: i16,
    pub start_x: i16,
    pub start_y: i16,
    pub fragments: Vec<MovementFragment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapMistSpawn {
    pub object_id: i32,
    pub mist_type: i32,
    pub owner_id: i32,
    pub skill_id: i32,
    pub skill_level: i8,
    pub delay: i16,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapSummonSpawn {
    pub owner_id: i32,
    pub object_id: i32,
    pub skill_id: i32,
    pub skill_level: i8,
    pub x: i16,
    pub y: i16,
    pub stance: u8,
    pub movement_type: u8,
    pub attacks: bool,
    pub animated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapDragonSpawn {
    pub owner_id: i32,
    pub x: i16,
    pub y: i16,
    pub stance: u8,
    pub job: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapDragonMovement {
    pub owner_id: i32,
    pub start_x: i16,
    pub start_y: i16,
    pub fragments: Vec<MovementFragment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapSummonRemove {
    pub owner_id: i32,
    pub object_id: i32,
    pub animation: i8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapSummonMovement {
    pub owner_id: i32,
    pub object_id: i32,
    pub start_x: i16,
    pub start_y: i16,
    pub fragments: Vec<MovementFragment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummonSkillUpdate {
    pub owner_id: i32,
    pub skill_id: i32,
    pub stance: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummonAttackTarget {
    pub object_id: i32,
    pub damage: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummonAttack {
    pub owner_id: i32,
    pub summon_object_id: i32,
    pub character_level: u8,
    pub direction: u8,
    pub targets: Vec<SummonAttackTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummonDamage {
    pub owner_id: i32,
    pub object_id: i32,
    pub damage: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobHpUpdate {
    pub object_id: i32,
    pub percentage: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobDamage {
    pub object_id: i32,
    pub damage: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobMovementResponse {
    pub object_id: i32,
    pub move_id: i16,
    /// Controller aggro on v83 servers such as Cosmic. Also gates the skill offer.
    pub use_skills: bool,
    pub current_mp: u16,
    pub skill_id: i8,
    pub skill_level: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobStatusMaskGroup {
    First,
    Second,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobStatusEntry {
    pub group: MobStatusMaskGroup,
    pub flag: u32,
    pub value: i16,
    pub skill_id: i32,
    pub duration: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobStatusUpdate {
    pub object_id: i32,
    pub first_mask: u32,
    pub second_mask: u32,
    pub entries: Vec<MobStatusEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobStatusCancel {
    pub object_id: i32,
    pub first_mask: u32,
    pub second_mask: u32,
}

pub fn parse_mob_hp(bytes: &[u8]) -> Result<MobHpUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SHOW_MOB_HP)?;
    Ok(MobHpUpdate {
        object_id: packet.read_i32()?,
        percentage: packet.read_i8()?,
    })
}

pub fn parse_drop_spawn(bytes: &[u8]) -> Result<MapDropSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_DROP_LOOT)?;
    let mode = packet.read_i8()?;
    let object_id = packet.read_i32()?;
    let meso = packet.read_bool()?;
    let item_id = packet.read_i32()?;
    let owner_id = packet.read_i32()?;
    let pickup_type = packet.read_i8()?;
    let (destination_x, destination_y) = packet.read_point_i16()?;
    packet.skip(4)?;
    let (source_x, source_y) = if mode != 2 {
        let point = packet.read_point_i16()?;
        packet.skip(2)?;
        point
    } else {
        (destination_x, destination_y)
    };
    if !meso {
        packet.skip(8)?;
    }
    let player_drop = !packet.read_bool()?;
    Ok(MapDropSpawn {
        object_id,
        item_id,
        meso,
        owner_id,
        pickup_type,
        destination_x,
        destination_y,
        source_x,
        source_y,
        mode,
        player_drop,
    })
}

pub fn parse_drop_remove(bytes: &[u8]) -> Result<MapDropRemove, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_LOOT)?;
    let mode = packet.read_i8()?;
    let object_id = packet.read_i32()?;
    let looter_id = if mode > 1 {
        Some(packet.read_i32()?)
    } else {
        None
    };
    // The trailing byte is the pet slot. Slot zero is valid, so its value
    // cannot be used as a boolean; legacy clients treat the byte's presence
    // as the pet-pickup marker.
    let looted_by_pet = if mode > 1 && !packet.is_empty() {
        packet.read_u8()?;
        true
    } else {
        false
    };
    Ok(MapDropRemove {
        object_id,
        mode,
        looter_id,
        looted_by_pet,
    })
}

/// Parses the public-chat broadcast emitted by the v83 channel server.
pub fn parse_chat_received(bytes: &[u8]) -> Result<ChatMessage, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CHAT_RECEIVED)?;
    Ok(ChatMessage {
        character_id: packet.read_i32()?,
        gm: packet.read_bool()?,
        message: packet.read_string()?,
        chat_type: packet.read_i8()?,
    })
}

/// Builds the legacy public-chat request packet.
pub fn general_chat_packet(message: &str, show: bool) -> Result<Vec<u8>, PacketError> {
    let mut packet = PacketWriter::new(OPCODE_GENERAL_CHAT);
    packet.write_string(message)?;
    packet.write_bool(show);
    Ok(packet.into_bytes())
}

/// Builds a group chat packet. Buddy chat requires recipient character IDs;
/// party, guild, and alliance membership is resolved by the server.
pub fn multi_chat_packet(
    chat_type: MultiChatType,
    recipients: &[i32],
    message: &str,
) -> Result<Vec<u8>, PacketError> {
    let count = i8::try_from(recipients.len())
        .map_err(|_| PacketError::TooManyChatRecipients(recipients.len()))?;
    let mut packet = PacketWriter::new(OPCODE_MULTI_CHAT_SEND);
    packet.write_i8(chat_type.wire_value());
    packet.write_i8(count);
    for recipient in recipients {
        packet.write_i32(*recipient);
    }
    packet.write_string(message)?;
    Ok(packet.into_bytes())
}

pub fn parse_multi_chat(bytes: &[u8]) -> Result<MultiChatMessage, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_MULTI_CHAT_RECEIVED)?;
    Ok(MultiChatMessage {
        chat_type: packet.read_i8()?,
        from: packet.read_string()?,
        message: packet.read_string()?,
    })
}

/// Parses incoming whispers and the two v83 whisper/find result forms.
/// Unknown mode bytes are safely ignored by returning `None`.
pub fn parse_whisper(bytes: &[u8]) -> Result<Option<WhisperMessage>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_WHISPER_RECEIVED)?;
    let mode = packet.read_i8()?;
    let message = match mode {
        0x12 => Some(WhisperMessage::Incoming {
            from: packet.read_string()?,
            channel: packet.read_i8()?,
            from_admin: packet.read_bool()?,
            message: packet.read_string()?,
        }),
        0x09 => Some(WhisperMessage::FindResult {
            name: packet.read_string()?,
            result: packet.read_i8()?,
        }),
        0x0A => Some(WhisperMessage::DeliveryResult {
            name: packet.read_string()?,
            result: packet.read_i8()?,
        }),
        _ => None,
    };
    Ok(message)
}

pub fn whisper_packet(target: &str, message: &str) -> Result<Vec<u8>, PacketError> {
    let mut packet = PacketWriter::new(OPCODE_WHISPER_SEND);
    packet.write_u8(0x06);
    packet.write_string(target)?;
    packet.write_string(message)?;
    Ok(packet.into_bytes())
}

pub fn find_player_packet(target: &str) -> Result<Vec<u8>, PacketError> {
    let mut packet = PacketWriter::new(OPCODE_WHISPER_SEND);
    packet.write_u8(0x05);
    packet.write_string(target)?;
    Ok(packet.into_bytes())
}

const PARTY_MEMBER_COUNT: usize = 6;
const PARTY_SNAPSHOT_BYTES: usize =
    PARTY_MEMBER_COUNT * 4 + PARTY_MEMBER_COUNT * 13 + PARTY_MEMBER_COUNT * 4 * 4 + 4;

/// Parses the v83 server party-operation result. The fixed six-member block is
/// length-checked before any fields are read, avoiding the legacy reader's
/// partial-block underflow on disband and leave responses.
pub fn parse_party_operation(bytes: &[u8]) -> Result<Option<PartyEvent>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_PARTY_OPERATION)?;
    let operation = packet.read_i8()?;
    let event = match operation {
        4 => Some(PartyEvent::Invite {
            party_id: packet.read_i32()?,
            from: packet.read_string()?,
        }),
        7 => {
            let party_id = packet.read_i32()?;
            Some(PartyEvent::Snapshot(read_party_snapshot(
                &mut packet,
                party_id,
            )?))
        }
        8 => {
            let party_id = packet.read_i32()?;
            packet.skip(16)?; // Door town/map and position.
            Some(PartyEvent::Created { party_id })
        }
        0x0C => {
            let party_id = packet.read_i32()?;
            let character_id = packet.read_i32()?;
            let status = packet.read_i8()?;
            if status == 0 {
                if packet.remaining() >= 4 {
                    packet.read_i32()?; // Repeated party ID in disband result.
                }
                Some(PartyEvent::Removed {
                    party_id,
                    character_id,
                    disbanded: true,
                    expelled: false,
                    name: String::new(),
                    snapshot: None,
                })
            } else {
                let expelled = packet.read_u8()? != 0;
                let name = packet.read_string()?;
                let snapshot = read_optional_party_snapshot(&mut packet, party_id)?;
                Some(PartyEvent::Removed {
                    party_id,
                    character_id,
                    disbanded: false,
                    expelled,
                    name,
                    snapshot,
                })
            }
        }
        0x0F => {
            let party_id = packet.read_i32()?;
            let name = packet.read_string()?;
            Some(PartyEvent::MemberJoined {
                party_id,
                name,
                snapshot: read_optional_party_snapshot(&mut packet, party_id)?,
            })
        }
        0x1B => {
            let character_id = packet.read_i32()?;
            packet.skip(1)?;
            Some(PartyEvent::LeaderChanged { character_id })
        }
        0x23 => {
            if packet.remaining() >= 2 {
                packet.skip(2)?;
            }
            Some(PartyEvent::DoorUpdated)
        }
        code => {
            let name = if matches!(code, 22 | 23) && !packet.is_empty() {
                Some(packet.read_string()?)
            } else {
                None
            };
            Some(PartyEvent::Status { code, name })
        }
    };
    Ok(event)
}

fn read_optional_party_snapshot(
    packet: &mut PacketReader<'_>,
    party_id: i32,
) -> Result<Option<PartySnapshot>, PacketError> {
    if packet.is_empty() {
        Ok(None)
    } else {
        read_party_snapshot(packet, party_id).map(Some)
    }
}

fn read_party_snapshot(
    packet: &mut PacketReader<'_>,
    party_id: i32,
) -> Result<PartySnapshot, PacketError> {
    if packet.remaining() < PARTY_SNAPSHOT_BYTES {
        packet.skip(PARTY_SNAPSHOT_BYTES)?;
    }
    let mut character_ids = [0; PARTY_MEMBER_COUNT];
    for character_id in &mut character_ids {
        *character_id = packet.read_i32()?;
    }
    let mut names = Vec::with_capacity(PARTY_MEMBER_COUNT);
    for _ in 0..PARTY_MEMBER_COUNT {
        names.push(packet.read_string_bytes(13)?);
    }
    let mut jobs = [0; PARTY_MEMBER_COUNT];
    for job in &mut jobs {
        *job = packet.read_i32()?;
    }
    let mut levels = [0; PARTY_MEMBER_COUNT];
    for level in &mut levels {
        *level = packet.read_i32()?;
    }
    let mut channels = [0; PARTY_MEMBER_COUNT];
    for channel in &mut channels {
        *channel = packet.read_i32()?;
    }
    let leader_id = packet.read_i32()?;
    let mut map_ids = [0; PARTY_MEMBER_COUNT];
    for map_id in &mut map_ids {
        *map_id = packet.read_i32()?;
    }
    let members = (0..PARTY_MEMBER_COUNT)
        .filter(|index| character_ids[*index] != 0)
        .map(|index| PartyMember {
            character_id: character_ids[index],
            name: std::mem::take(&mut names[index]),
            job: jobs[index],
            level: levels[index],
            channel: channels[index],
            map_id: map_ids[index],
            hp: None,
        })
        .collect();
    Ok(PartySnapshot {
        party_id,
        leader_id,
        members,
    })
}

pub fn parse_party_member_hp(bytes: &[u8]) -> Result<PartyMemberHp, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_UPDATE_PARTY_MEMBER_HP)?;
    Ok(PartyMemberHp {
        character_id: packet.read_i32()?,
        hp: packet.read_i32()?,
        max_hp: packet.read_i32()?,
    })
}

fn party_operation(operation: i8) -> PacketWriter {
    let mut packet = PacketWriter::new(OPCODE_PARTY_OPERATION_SEND);
    packet.write_i8(operation);
    packet
}

pub fn create_party_packet() -> Vec<u8> {
    party_operation(1).into_bytes()
}

pub fn leave_party_packet() -> Vec<u8> {
    party_operation(2).into_bytes()
}

pub fn join_party_packet(party_id: i32) -> Vec<u8> {
    let mut packet = party_operation(3);
    packet.write_i32(party_id);
    packet.into_bytes()
}

pub fn invite_to_party_packet(name: &str) -> Result<Vec<u8>, PacketError> {
    let mut packet = party_operation(4);
    packet.write_string(name)?;
    Ok(packet.into_bytes())
}

pub fn expel_party_member_packet(character_id: i32) -> Vec<u8> {
    let mut packet = party_operation(5);
    packet.write_i32(character_id);
    packet.into_bytes()
}

pub fn change_party_leader_packet(character_id: i32) -> Vec<u8> {
    let mut packet = party_operation(6);
    packet.write_i32(character_id);
    packet.into_bytes()
}

pub fn deny_party_invite_packet(inviter: &str) -> Result<Vec<u8>, PacketError> {
    let mut packet = PacketWriter::new(OPCODE_DENY_PARTY_INVITE);
    packet.write_i8(0);
    packet.write_string(inviter)?;
    Ok(packet.into_bytes())
}

/// Parses server buddy-list snapshots, invitations, online updates, capacity,
/// and the legacy operation-coded errors.
pub fn parse_buddy_list(bytes: &[u8]) -> Result<Option<BuddyEvent>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_BUDDY_LIST)?;
    let operation = packet.read_i8()?;
    let event = match operation {
        7 => {
            let count = usize::from(packet.read_u8()?);
            let mut entries = Vec::with_capacity(count);
            for _ in 0..count {
                entries.push(BuddyEntry {
                    character_id: packet.read_i32()?,
                    name: packet.read_string_bytes(13)?,
                    status: packet.read_i8()?,
                    channel: packet.read_i32()?,
                    group: packet.read_string_bytes(13)?,
                });
                packet.read_i32()?; // Entry map-id/padding field.
            }
            for _ in 0..count {
                packet.read_i32()?; // Current map IDs are not shown in this window.
            }
            Some(BuddyEvent::FullList(entries))
        }
        9 => Some(BuddyEvent::Invite {
            character_id: packet.read_i32()?,
            name: packet.read_string()?,
        }),
        0x14 => {
            let character_id = packet.read_i32()?;
            packet.skip(1)?;
            Some(BuddyEvent::Channel {
                character_id,
                channel: packet.read_i32()?,
            })
        }
        0x15 => Some(BuddyEvent::Capacity(packet.read_u8()?)),
        0x0B | 0x0C | 0x0D | 0x0F => Some(BuddyEvent::Error(operation)),
        _ => None,
    };
    Ok(event)
}

pub fn add_buddy_packet(name: &str) -> Result<Vec<u8>, PacketError> {
    set_buddy_group_packet(name, "Default Group")
}

/// Adds a buddy or changes the group of an existing entry using the v83
/// BUDDYLIST_MODIFY add operation.
pub fn set_buddy_group_packet(name: &str, group: &str) -> Result<Vec<u8>, PacketError> {
    let group_length = group.encode_utf16().count();
    if group_length > 16 {
        return Err(PacketError::InvalidBuddyGroupLength(group_length));
    }
    let mut packet = PacketWriter::new(OPCODE_BUDDY_LIST_MODIFY);
    packet.write_u8(1);
    packet.write_string(name)?;
    packet.write_string(group)?;
    Ok(packet.into_bytes())
}

pub fn accept_buddy_packet(character_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_BUDDY_LIST_MODIFY);
    packet.write_u8(2);
    packet.write_i32(character_id);
    packet.into_bytes()
}

pub fn delete_buddy_packet(character_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_BUDDY_LIST_MODIFY);
    packet.write_u8(3);
    packet.write_i32(character_id);
    packet.into_bytes()
}

pub fn parse_reactor_spawn(bytes: &[u8]) -> Result<MapReactorSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_REACTOR)?;
    let object_id = packet.read_i32()?;
    let reactor_id = packet.read_i32()?;
    let state = packet.read_i8()?;
    let (x, y) = packet.read_point_i16()?;
    packet.skip(3)?;
    Ok(MapReactorSpawn {
        object_id,
        reactor_id,
        state,
        x,
        y,
    })
}

pub fn parse_reactor_hit(bytes: &[u8]) -> Result<MapReactorState, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_HIT_REACTOR)?;
    let object_id = packet.read_i32()?;
    let state = packet.read_i8()?;
    let (x, y) = packet.read_point_i16()?;
    packet.read_i16()?; // Stance.
    packet.skip(2)?; // Padding and animation delay.
    Ok(MapReactorState {
        object_id,
        state,
        x,
        y,
    })
}

pub fn parse_reactor_remove(bytes: &[u8]) -> Result<MapReactorState, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_REACTOR)?;
    Ok(MapReactorState {
        object_id: packet.read_i32()?,
        state: packet.read_i8()?,
        x: packet.read_i16()?,
        y: packet.read_i16()?,
    })
}

pub fn pickup_item(object_id: i32, x: i16, y: i16) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_PICKUP_ITEM);
    packet.write_i32(0);
    packet.write_u8(0);
    packet.write_point_i16(x, y);
    packet.write_i32(object_id);
    packet.into_bytes()
}

/// Requests pickup of a drop by the pet identified by its cash serial number.
pub fn pet_loot_packet(pet_id: i32, object_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_PET_LOOT);
    packet.write_i32(pet_id);
    packet.write_bytes(&[0; 13]);
    packet.write_i32(object_id);
    packet.into_bytes()
}

/// Reports an absolute pet movement to the channel server.
pub fn move_pet(pet_id: i32, movement: PlayerMovement) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_SEND_MOVE_PET);
    packet.write_i32(pet_id);
    packet.write_bytes(&[0; 8]);
    packet.write_u8(1);
    packet.write_u8(0);
    packet.write_point_i16(movement.x, movement.y);
    packet.write_point_i16(movement.last_x, movement.last_y);
    packet.write_u16(movement.foothold);
    packet.write_u8(movement.stance);
    packet.write_i16(movement.duration);
    packet.into_bytes()
}

/// Reports an owned summon's position and one absolute movement fragment.
pub fn move_summon(object_id: i32, movement: PlayerMovement) -> Vec<u8> {
    let mut packet = PacketWriter::new(0x00af);
    packet.write_i32(object_id);
    packet.write_point_i16(movement.last_x, movement.last_y);
    packet.write_u8(1);
    packet.write_u8(0);
    packet.write_point_i16(movement.x, movement.y);
    packet.write_point_i16(0, 0);
    packet.write_u16(movement.foothold);
    packet.write_u8(movement.stance);
    packet.write_i16(movement.duration);
    packet.into_bytes()
}

#[cfg(test)]
mod pet_movement_packet_tests {
    use super::*;

    #[test]
    fn summon_movement_matches_channel_handler_layout() {
        let movement = PlayerMovement {
            x: 12,
            y: -7,
            last_x: 2,
            last_y: 3,
            foothold: 9,
            stance: 4,
            duration: 80,
        };
        let bytes = move_summon(123, movement);
        let mut reader = PacketReader::new(&bytes);
        assert_eq!(reader.read_u16().unwrap(), 0xaf);
        assert_eq!(reader.read_i32().unwrap(), 123);
        assert_eq!(reader.read_point_i16().unwrap(), (2, 3));
        let fragments = parse_movements(&mut reader).unwrap();
        assert_eq!(fragments.len(), 1);
        assert_eq!(
            (
                fragments[0].x,
                fragments[0].y,
                fragments[0].foothold,
                fragments[0].stance,
                fragments[0].duration
            ),
            (12, -7, 9, 4, 80)
        );
        assert!(reader.is_empty());
    }

    #[test]
    fn pet_movement_matches_channel_handler_layout() {
        let movement = PlayerMovement {
            x: 12,
            y: -7,
            last_x: 2,
            last_y: 3,
            foothold: 9,
            stance: 4,
            duration: 80,
        };
        let bytes = move_pet(123, movement);
        let mut reader = PacketReader::new(&bytes);
        assert_eq!(reader.read_u16().unwrap(), 167);
        assert_eq!(reader.read_i32().unwrap(), 123);
        reader.skip(8).unwrap();
        let fragments = parse_movements(&mut reader).unwrap();
        assert_eq!(fragments.len(), 1);
        assert_eq!(
            (
                fragments[0].x,
                fragments[0].y,
                fragments[0].foothold,
                fragments[0].stance,
                fragments[0].duration
            ),
            (12, -7, 9, 4, 80)
        );
        assert!(reader.is_empty());
    }
}

pub fn face_expression(expression: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_FACE_EXPRESSION);
    packet.write_i32(expression);
    packet.into_bytes()
}

pub fn change_map_packet(
    died: bool,
    target_id: i32,
    target_portal: &str,
    use_wheel: bool,
) -> Result<Vec<u8>, PacketError> {
    change_map_packet_with_marker(died, target_id, target_portal, use_wheel, 0)
}

/// Requests a return to a previously visited map after loading an unusable field.
/// The marker uses the reserved byte in CHANGE_MAP; ordinary warp packets remain unchanged.
pub fn return_to_previous_map_packet(target_map_id: i32) -> Result<Vec<u8>, PacketError> {
    change_map_packet_with_marker(false, target_map_id, "", false, 1)
}

fn change_map_packet_with_marker(
    died: bool,
    target_id: i32,
    target_portal: &str,
    use_wheel: bool,
    marker: u8,
) -> Result<Vec<u8>, PacketError> {
    let mut packet = PacketWriter::new(OPCODE_CHANGE_MAP);
    packet.write_bool(died);
    packet.write_i32(target_id);
    packet.write_string(target_portal)?;
    packet.write_u8(marker);
    packet.write_i16(if use_wheel { 1 } else { 0 });
    Ok(packet.into_bytes())
}

pub fn damage_reactor_packet(
    object_id: i32,
    x: i16,
    y: i16,
    stance: i16,
    skill_id: i32,
) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_DAMAGE_REACTOR);
    packet.write_i32(object_id);
    packet.write_point_i16(x, y);
    packet.write_i16(stance);
    packet.write_bytes(&[0; 4]);
    packet.write_i32(skill_id);
    packet.into_bytes()
}

/// Opts into Cosmic's post-reduction TAKE_DAMAGE contract for this channel session.
pub fn post_reduction_damage_capability_packet() -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_CUSTOM_PACKET);
    packet.write_bytes(b"COSMIC:DAMAGE:POST_REDUCTION:1");
    packet.into_bytes()
}

/// Builds the v83 client report for a local character hit by a mob.
pub fn take_damage_packet(
    timestamp: u32,
    damage: i32,
    mob_id: i32,
    mob_object_id: i32,
    direction: u8,
) -> Vec<u8> {
    mob_attack_damage_packet(timestamp, damage, mob_id, mob_object_id, direction, -1)
}

/// Attack indices are zero-based; -1 is reserved for body contact.
pub fn mob_attack_damage_packet(
    timestamp: u32,
    damage: i32,
    mob_id: i32,
    mob_object_id: i32,
    direction: u8,
    attack_index: i8,
) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_TAKE_DAMAGE);
    packet.write_u32(timestamp);
    packet.write_i8(attack_index);
    packet.write_u8(0); // Element.
    packet.write_i32(damage);
    packet.write_i32(mob_id);
    packet.write_i32(mob_object_id);
    packet.write_u8(direction);
    packet.into_bytes()
}

/// Guardian contact-block extension, appended to an otherwise unchanged v83
/// TAKE_DAMAGE packet. A coordinated server must validate and apply the stun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardianSkill {
    Hero,
    Paladin,
}

pub fn guardian_block_damage_packet(
    timestamp: u32,
    mob_id: i32,
    mob_object_id: i32,
    direction: u8,
    skill: GuardianSkill,
) -> Vec<u8> {
    let mut packet = take_damage_packet(timestamp, 0, mob_id, mob_object_id, direction);
    packet.extend_from_slice(b"GRD\x01");
    let skill_id: i32 = match skill {
        GuardianSkill::Hero => 1_120_005,
        GuardianSkill::Paladin => 1_220_006,
    };
    packet.extend_from_slice(&skill_id.to_le_bytes());
    packet
}

/// Builds a v83 environmental obstacle damage report (no monster fields).
pub fn environmental_damage_packet(timestamp: u32, damage: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_TAKE_DAMAGE);
    packet.write_u32(timestamp);
    packet.write_i8(-3);
    packet.write_u8(0);
    packet.write_i32(damage);
    packet.into_bytes()
}

/// Builds the v83 client report for passive HP/MP recovery.
pub fn heal_over_time_packet(heal_hp: i16, heal_mp: i16) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_HEAL_OVER_TIME);
    packet.write_bytes(&[0; 8]);
    packet.write_i16(heal_hp);
    packet.write_i16(heal_mp);
    packet.into_bytes()
}

pub const MIN_MESO_DROP: u16 = 10;
pub const MAX_MESO_DROP: u16 = 50_000;

/// Builds the legacy v83 meso-drop request. The server accepts drops from 10
/// through 50,000 mesos, limited by the character's current balance.
pub fn drop_meso_packet(client_tick: i32, amount: i32) -> Option<Vec<u8>> {
    if !(i32::from(MIN_MESO_DROP)..=i32::from(MAX_MESO_DROP)).contains(&amount) {
        return None;
    }
    let mut packet = PacketWriter::new(OPCODE_DROP_MESO);
    packet.write_i32(client_tick);
    packet.write_i32(amount);
    Some(packet.into_bytes())
}

pub fn parse_mob_damage(bytes: &[u8]) -> Result<MobDamage, PacketError> {
    parse_mob_damage_with_hp(bytes).map(|(damage, _)| damage)
}

/// Extended v83 DAMAGE_MONSTER packets include authoritative HP after healing.
/// Older servers may omit the HP pair entirely.
pub fn parse_mob_damage_with_hp(
    bytes: &[u8],
) -> Result<(MobDamage, Option<MobHpUpdate>), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_DAMAGE_MOB)?;
    let object_id = packet.read_i32()?;
    packet.skip(1)?;
    let damage = MobDamage {
        object_id,
        damage: packet.read_i32()?,
    };
    let hp = if packet.is_empty() {
        None
    } else {
        let current = packet.read_i32()?.max(0);
        let maximum = packet.read_i32()?;
        (maximum > 0).then(|| MobHpUpdate {
            object_id,
            percentage: (i64::from(current) * 100 / i64::from(maximum)).clamp(0, 100) as i8,
        })
    };
    Ok((damage, hp))
}

pub fn parse_mob_movement_response(bytes: &[u8]) -> Result<MobMovementResponse, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_MOVE_MOB_RESPONSE)?;
    Ok(MobMovementResponse {
        object_id: packet.read_i32()?,
        move_id: packet.read_i16()?,
        use_skills: packet.read_bool()?,
        current_mp: packet.read_u16()?,
        skill_id: packet.read_i8()?,
        skill_level: packet.read_i8()?,
    })
}

/// Builds the legacy MOVE_MONSTER absolute-position claim/update packet.
pub fn move_mob(object_id: i32, movement_nibble: i8, movement: PlayerMovement) -> Vec<u8> {
    move_mob_action(object_id, movement_nibble, 0, 0, 0, 0, movement)
}

/// Builds a legacy mob movement packet carrying an attack or mob-skill action.
pub fn move_mob_action(
    object_id: i32,
    movement_nibble: i8,
    action: i8,
    skill_id: u8,
    skill_level: u8,
    option: i16,
    movement: PlayerMovement,
) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_MOVE_MOB);
    packet.write_i32(object_id);
    packet.write_i16(1); // Mob movement type.
    packet.write_i8(movement_nibble);
    packet.write_i8(action);
    packet.write_u8(skill_id);
    packet.write_u8(skill_level);
    packet.write_i16(option);
    packet.write_bytes(&[0; 13]);
    packet.write_point_i16(movement.x, movement.y);
    packet.write_u8(1);
    packet.write_u8(0); // Absolute movement fragment.
    packet.write_point_i16(movement.x, movement.y);
    packet.write_point_i16(movement.last_x, movement.last_y);
    packet.write_u16(movement.foothold);
    packet.write_u8(movement.stance);
    packet.write_i16(movement.duration);
    packet.into_bytes()
}

pub fn parse_mob_status(bytes: &[u8]) -> Result<MobStatusUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_APPLY_MOB_STATUS)?;
    let object_id = packet.read_i32()?;
    packet.skip(8)?;
    let first_mask = packet.read_u32()?;
    let second_mask = packet.read_u32()?;
    let mut entries =
        Vec::with_capacity(first_mask.count_ones() as usize + second_mask.count_ones() as usize);
    read_status_entries(
        &mut packet,
        MobStatusMaskGroup::First,
        first_mask,
        &mut entries,
    )?;
    read_status_entries(
        &mut packet,
        MobStatusMaskGroup::Second,
        second_mask,
        &mut entries,
    )?;
    Ok(MobStatusUpdate {
        object_id,
        first_mask,
        second_mask,
        entries,
    })
}

pub fn parse_mob_status_cancel(bytes: &[u8]) -> Result<MobStatusCancel, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CANCEL_MOB_STATUS)?;
    let object_id = packet.read_i32()?;
    packet.skip(8)?;
    Ok(MobStatusCancel {
        object_id,
        first_mask: packet.read_u32()?,
        second_mask: packet.read_u32()?,
    })
}

fn read_status_entries(
    packet: &mut PacketReader<'_>,
    group: MobStatusMaskGroup,
    mask: u32,
    entries: &mut Vec<MobStatusEntry>,
) -> Result<(), PacketError> {
    for bit in 0..u32::BITS {
        let flag = 1_u32 << bit;
        if mask & flag != 0 {
            entries.push(MobStatusEntry {
                group,
                flag,
                value: packet.read_i16()?,
                skill_id: packet.read_i32()?,
                duration: packet.read_i16()?,
            });
        }
    }
    Ok(())
}

pub fn parse_mob_spawn(bytes: &[u8]) -> Result<MapMobSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_MOB)?;
    let object_id = packet.read_i32()?;
    parse_mob_spawn_fields(&mut packet, object_id, 0)
}

pub fn parse_mob_kill(bytes: &[u8]) -> Result<(i32, i8), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_KILL_MOB)?;
    Ok((packet.read_i32()?, packet.read_i8()?))
}

pub fn parse_mob_controller(bytes: &[u8]) -> Result<MobControllerUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_MOB_CONTROLLER)?;
    let mode = packet.read_i8()?;
    let object_id = packet.read_i32()?;
    if mode == 0 {
        return Ok(MobControllerUpdate::Control { object_id, mode });
    }
    if packet.is_empty() {
        return Ok(MobControllerUpdate::NoSpawnData { object_id });
    }
    parse_mob_spawn_fields(&mut packet, object_id, mode).map(MobControllerUpdate::Spawn)
}

pub fn parse_mob_movement(bytes: &[u8]) -> Result<MapMobMovement, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_MOB_MOVED)?;
    let object_id = packet.read_i32()?;
    packet.skip(1)?; // v83 padding.
    let skill_possible = packet.read_u8()? != 0;
    let action = packet.read_i8()?;
    let skill_id = packet.read_u8()?;
    let skill_level = packet.read_u8()?;
    let option = packet.read_i16()?;
    let (start_x, start_y) = packet.read_point_i16()?;
    let fragments = parse_movements(&mut packet)?;
    Ok(MapMobMovement {
        object_id,
        skill_possible,
        action,
        skill_id,
        skill_level,
        option,
        start_x,
        start_y,
        fragments,
    })
}

pub fn parse_mist_spawn(bytes: &[u8]) -> Result<MapMistSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_MIST)?;
    let object_id = packet.read_i32()?;
    let mist_type = packet.read_i32()?;
    let owner_id = packet.read_i32()?;
    let skill_id = packet.read_i32()?;
    let skill_level = packet.read_i8()?;
    let delay = packet.read_i16()?;
    let left = packet.read_i32()?;
    let top = packet.read_i32()?;
    let right = packet.read_i32()?;
    let bottom = packet.read_i32()?;
    packet.skip(4)?; // Reserved.
    Ok(MapMistSpawn {
        object_id,
        mist_type,
        owner_id,
        skill_id,
        skill_level,
        delay,
        left,
        top,
        right,
        bottom,
    })
}

pub fn parse_mist_remove(bytes: &[u8]) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_MIST)?;
    packet.read_i32()
}

pub fn parse_summon_spawn(bytes: &[u8]) -> Result<MapSummonSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_SUMMON)?;
    let owner_id = packet.read_i32()?;
    let object_id = packet.read_i32()?;
    let skill_id = packet.read_i32()?;
    packet.skip(1)?; // v83 summon marker (0x0A).
    let skill_level = packet.read_i8()?;
    let (x, y) = packet.read_point_i16()?;
    let stance = packet.read_u8()?;
    packet.skip(2)?; // Padding.
    let movement_type = packet.read_u8()?;
    let attacks = packet.read_bool()?;
    let animated = packet.read_bool()?;
    Ok(MapSummonSpawn {
        owner_id,
        object_id,
        skill_id,
        skill_level,
        x,
        y,
        stance,
        movement_type,
        attacks,
        animated,
    })
}

pub fn parse_summon_remove(bytes: &[u8]) -> Result<MapSummonRemove, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_SUMMON)?;
    Ok(MapSummonRemove {
        owner_id: packet.read_i32()?,
        object_id: packet.read_i32()?,
        animation: packet.read_i8()?,
    })
}

pub fn parse_summon_movement(bytes: &[u8]) -> Result<MapSummonMovement, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_MOVE_SUMMON)?;
    let owner_id = packet.read_i32()?;
    let object_id = packet.read_i32()?;
    let (start_x, start_y) = packet.read_point_i16()?;
    let fragments = parse_movements(&mut packet)?;
    Ok(MapSummonMovement {
        owner_id,
        object_id,
        start_x,
        start_y,
        fragments,
    })
}

pub fn parse_summon_skill(bytes: &[u8]) -> Result<SummonSkillUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SUMMON_SKILL)?;
    Ok(SummonSkillUpdate {
        owner_id: packet.read_i32()?,
        skill_id: packet.read_i32()?,
        stance: packet.read_u8()?,
    })
}

/// Parses the summon attack notification and its bounded damage tuples.
pub fn parse_summon_attack(bytes: &[u8]) -> Result<SummonAttack, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SUMMON_ATTACK)?;
    let owner_id = packet.read_i32()?;
    let summon_object_id = packet.read_i32()?;
    let character_level = packet.read_u8()?;
    let direction = packet.read_u8()?;
    let target_count = packet.read_i8()?;
    if !(0..=15).contains(&target_count) {
        return Err(PacketError::InvalidSummonAttackTargetCount(target_count));
    }
    let mut targets = Vec::with_capacity(target_count as usize);
    for _ in 0..target_count {
        let object_id = packet.read_i32()?;
        packet.skip(1)?; // legacy hit marker
        let damage = packet.read_i32()?;
        targets.push(SummonAttackTarget { object_id, damage });
    }
    Ok(SummonAttack {
        owner_id,
        summon_object_id,
        character_level,
        direction,
        targets,
    })
}

/// Parses summon damage. The original client's `Summon::apply_damage` is an
/// intentional visual no-op, but the complete fixed-size packet is validated.
pub fn parse_summon_damage(bytes: &[u8]) -> Result<SummonDamage, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_DAMAGE_SUMMON)?;
    let owner_id = packet.read_i32()?;
    let object_id = packet.read_i32()?;
    packet.skip(1)?; // legacy damage marker
    Ok(SummonDamage {
        owner_id,
        object_id,
        damage: packet.read_i32()?,
    })
}

pub fn parse_dragon_spawn(bytes: &[u8]) -> Result<MapDragonSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_DRAGON)?;
    let owner_id = packet.read_i32()?;
    let x = packet.read_i16()?;
    packet.skip(2)?;
    let y = packet.read_i16()?;
    packet.skip(2)?;
    let stance = packet.read_u8()?;
    packet.skip(1)?;
    let job = packet.read_i16()?;
    Ok(MapDragonSpawn {
        owner_id,
        x,
        y,
        stance,
        job,
    })
}

pub fn parse_dragon_movement(bytes: &[u8]) -> Result<MapDragonMovement, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_MOVE_DRAGON)?;
    let owner_id = packet.read_i32()?;
    let (start_x, start_y) = packet.read_point_i16()?;
    let fragments = parse_movements(&mut packet)?;
    Ok(MapDragonMovement {
        owner_id,
        start_x,
        start_y,
        fragments,
    })
}

pub fn parse_dragon_remove(bytes: &[u8]) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_DRAGON)?;
    packet.read_i32()
}

fn parse_mob_spawn_fields(
    packet: &mut PacketReader<'_>,
    object_id: i32,
    control_mode: i8,
) -> Result<MapMobSpawn, PacketError> {
    let marker = packet.read_u8()?;
    let mob_id = packet.read_i32()?;
    // Controller spawns may contain temporary statuses. Cosmic duplicates each
    // 32-bit mask into both halves of its long; consume each status only once.
    let first_mask = packet.read_u64()? as u32;
    let second_mask = packet.read_u64()? as u32;
    let mut statuses = Vec::new();
    read_status_entries(packet, MobStatusMaskGroup::First, first_mask, &mut statuses)?;
    read_status_entries(
        packet,
        MobStatusMaskGroup::Second,
        second_mask,
        &mut statuses,
    )?;
    let reflection = first_mask & 0x60000000;
    if reflection != 0 {
        packet.skip(reflection.count_ones() as usize * 4 + 4)?;
    }
    let (x, y) = packet.read_point_i16()?;
    let stance = packet.read_u8()?;
    packet.skip(2)?;
    let foothold = packet.read_u16()?;
    let effect = packet.read_i8()?;
    let mut parent_object_id = if effect == -3 {
        Some(packet.read_i32()?)
    } else {
        None
    };
    let mut spawn_effect = effect;
    if effect > 0 && packet.remaining() == 8 {
        packet.skip(3)?; // Original v83 positive-effect layout.
    } else if effect > 0 {
        // A positive spawn effect carries either a linked parent int or three
        // padding bytes followed by the parent's normal appearance marker.
        let payload = packet.read_bytes(4)?;
        if effect == 15 && packet.remaining() == 6 {
            spawn_effect = packet.read_i8()?;
        } else if payload[..3] == [0, 0, 0] && (payload[3] as i8) < 0 {
            spawn_effect = payload[3] as i8;
        } else if payload != [0, 0, 0, 0] {
            parent_object_id = Some(i32::from_le_bytes(
                payload.try_into().expect("four-byte spawn payload"),
            ));
        }
    }
    let fake = control_mode > 0 && marker == 5;
    if fake {
        packet.skip(1)?;
    }
    let mut team = packet.read_i8()?;
    // Cosmic's make-real packet writes a short -1 in place of effect/team.
    if control_mode == 0 && marker == 5 && effect == -1 && team == -1 {
        team = 0;
    }
    packet.skip(4)?;
    Ok(MapMobSpawn {
        object_id,
        mob_id,
        control_mode: if fake { 0 } else { control_mode },
        x,
        y,
        stance,
        foothold,
        team,
        is_new_spawn: spawn_effect == -2 || spawn_effect > 0,
        spawn_effect,
        parent_object_id,
        targetable: !fake && spawn_effect != -4,
        statuses,
    })
}

pub fn parse_npc_spawn(bytes: &[u8]) -> Result<MapNpcSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_NPC)?;
    let object_id = packet.read_i32()?;
    parse_npc_spawn_fields(&mut packet, object_id)
}

pub fn parse_npc_remove(bytes: &[u8]) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_NPC)?;
    packet.read_i32()
}

pub fn parse_imitated_npc(bytes: &[u8]) -> Result<ImitatedNpcUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_IMITATED_NPC)?;
    match packet.read_i8()? {
        0 => Ok(ImitatedNpcUpdate::Remove {
            object_id: packet.read_i32()?,
        }),
        1 => {
            let npc_id = packet.read_i32()?;
            packet.read_string()?; // legacy display name is not used by the handler
            let look = read_character_look(&mut packet)?;
            Ok(ImitatedNpcUpdate::SetPlayerLook { npc_id, look })
        }
        _ => Ok(ImitatedNpcUpdate::Ignore),
    }
}

pub fn parse_npc_controller(bytes: &[u8]) -> Result<NpcControllerUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_NPC_CONTROLLER)?;
    let mode = packet.read_i8()?;
    let object_id = packet.read_i32()?;
    if mode == 0 {
        return Ok(NpcControllerUpdate::Remove { object_id });
    }
    parse_npc_spawn_fields(&mut packet, object_id).map(NpcControllerUpdate::Spawn)
}

pub fn parse_map_door_spawn(bytes: &[u8]) -> Result<MapDoorSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_DOOR)?;
    let launched = packet.read_bool()?;
    let owner_id = packet.read_i32()?;
    let (x, y) = packet.read_point_i16()?;
    packet.skip(packet.remaining())?;
    Ok(MapDoorSpawn {
        owner_id,
        x,
        y,
        launched,
    })
}

pub fn parse_map_door_remove(bytes: &[u8]) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_DOOR)?;
    packet.read_u8()?; // Reserved marker, always zero on v83.
    let owner_id = packet.read_i32()?;
    packet.skip(packet.remaining())?;
    Ok(owner_id)
}

pub fn parse_map_town_portal(bytes: &[u8]) -> Result<MapTownPortalUpdate, PacketError> {
    const MAP_ID_NONE: i32 = 999_999_999;

    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_PORTAL)?;
    let town_map_id = packet.read_i32()?;
    let target_map_id = packet.read_i32()?;
    if town_map_id == MAP_ID_NONE && target_map_id == MAP_ID_NONE {
        packet.skip(packet.remaining())?;
        return Ok(MapTownPortalUpdate::Remove);
    }
    let (x, y) = packet.read_point_i16()?;
    packet.skip(packet.remaining())?;
    Ok(MapTownPortalUpdate::Spawn {
        town_map_id,
        target_map_id,
        x,
        y,
    })
}

pub fn parse_npc_dialogue(bytes: &[u8]) -> Result<NpcDialogue, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_NPC_DIALOGUE)?;
    packet.skip(1)?;
    let npc_id = packet.read_i32()?;
    let message_type = packet.read_i8()?;
    let speaker = packet.read_i8()?;
    let text = packet.read_string()?;
    let number_bounds = if message_type == 3 {
        Some((packet.read_i32()?, packet.read_i32()?, packet.read_i32()?))
    } else {
        None
    };
    let styles = if message_type == 7 {
        let count = packet.read_u8()? as usize;
        (0..count)
            .map(|_| packet.read_i32())
            .collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };
    let navigation = if message_type == 0 {
        Some((packet.read_u8()? != 0, packet.read_u8()? != 0))
    } else {
        None
    };
    Ok(NpcDialogue {
        npc_id,
        message_type,
        speaker,
        text,
        number_bounds,
        styles,
        navigation,
    })
}

/// Parse the v83 OPEN_NPC_SHOP payload. Shops omit the final currency item ID
/// on older servers, so an absent trailer means mesos (zero).
pub fn parse_npc_shop(bytes: &[u8]) -> Result<NpcShop, PacketError> {
    const MAX_SHOP_ITEMS: i16 = 2048;
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_OPEN_NPC_SHOP)?;
    let npc_id = packet.read_i32()?;
    let count = packet.read_i16()?;
    if !(0..=MAX_SHOP_ITEMS).contains(&count) {
        return Err(PacketError::InvalidNpcShopCount(count));
    }
    let mut items = Vec::with_capacity(usize::from(count as u16));
    for slot in 0..count {
        let item_id = packet.read_i32()?;
        let price = packet.read_i32()?;
        let pitch = packet.read_i32()?;
        let time = packet.read_i32()?;
        packet.skip(4)?;
        let rechargeable = packet.read_i16()? != 1;
        let (charge_price, buyable) = if rechargeable {
            packet.skip(4)?;
            (packet.read_i16()?, packet.read_i16()?)
        } else {
            (0, packet.read_i16()?)
        };
        items.push(NpcShopItem {
            item_id,
            price,
            pitch,
            time,
            charge_price,
            buyable,
            rechargeable,
            slot,
        });
    }
    let currency_item_id = match packet.remaining() {
        0 => 0,
        4 => packet.read_i32()?,
        remaining => {
            return Err(PacketError::InvalidFrameLength(remaining));
        }
    };
    Ok(NpcShop {
        npc_id,
        items,
        currency_item_id,
    })
}

pub fn parse_npc_shop_transaction_result(bytes: &[u8]) -> Result<i8, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CONFIRM_NPC_SHOP_TRANSACTION)?;
    packet.read_i8()
}

pub fn parse_npc_action(bytes: &[u8]) -> Result<NpcAction, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_NPC_ACTION)?;
    let object_id = packet.read_i32()?;
    let action = (!packet.is_empty()).then(|| packet.read_i8()).transpose()?;
    Ok(NpcAction { object_id, action })
}

pub fn parse_chair_show(bytes: &[u8]) -> Result<MapChairShow, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SHOW_CHAIR)?;
    Ok(MapChairShow {
        character_id: packet.read_i32()?,
        item_id: packet.read_i32()?,
    })
}

pub fn parse_chair_cancel(bytes: &[u8]) -> Result<MapChairCancel, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CANCEL_CHAIR_BROADCAST)?;
    Ok(MapChairCancel {
        character_id: packet.read_i32()?,
    })
}

pub fn parse_character_stat_update(
    bytes: &[u8],
    current_job: u16,
) -> Result<CharacterStatUpdate, PacketError> {
    const PET_MASK: u32 = 0x180008;
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CHARACTER_STAT_UPDATE)?;
    let enable_actions = packet.read_bool()?;
    let mask = packet.read_u32()?;
    let has_pet_update = mask & PET_MASK == PET_MASK;
    let mut job = current_job;
    let mut changes = Vec::with_capacity(20);

    if mask & 0x000001 != 0 {
        changes.push(CharacterStatChange::Skin(packet.read_u8()?));
    }
    if mask & 0x000002 != 0 {
        changes.push(CharacterStatChange::Face(packet.read_i32()?));
    }
    if mask & 0x000004 != 0 {
        changes.push(CharacterStatChange::Hair(packet.read_i32()?));
    }
    if mask & 0x000010 != 0 {
        changes.push(CharacterStatChange::Level(packet.read_u8()?));
    }
    if mask & 0x000020 != 0 {
        job = packet.read_u16()?;
        changes.push(CharacterStatChange::Job(job));
    }
    if mask & 0x000040 != 0 {
        changes.push(CharacterStatChange::Strength(packet.read_u16()?));
    }
    if mask & 0x000080 != 0 {
        changes.push(CharacterStatChange::Dexterity(packet.read_u16()?));
    }
    if mask & 0x000100 != 0 {
        changes.push(CharacterStatChange::Intelligence(packet.read_u16()?));
    }
    if mask & 0x000200 != 0 {
        changes.push(CharacterStatChange::Luck(packet.read_u16()?));
    }
    if mask & 0x000400 != 0 {
        changes.push(CharacterStatChange::Hp(packet.read_u16()?));
    }
    if mask & 0x000800 != 0 {
        changes.push(CharacterStatChange::MaxHp(packet.read_u16()?));
    }
    if mask & 0x001000 != 0 {
        changes.push(CharacterStatChange::Mp(packet.read_u16()?));
    }
    if mask & 0x002000 != 0 {
        changes.push(CharacterStatChange::MaxMp(packet.read_u16()?));
    }
    if mask & 0x004000 != 0 {
        changes.push(CharacterStatChange::AbilityPoints(packet.read_u16()?));
    }
    if mask & 0x008000 != 0 && !has_pet_update {
        if has_sp_table(job) {
            let count = usize::from(packet.read_u8()?);
            let mut table = Vec::with_capacity(count);
            for _ in 0..count {
                table.push((packet.read_u8()?, packet.read_u8()?));
            }
            changes.push(CharacterStatChange::SkillPointTable(table));
        } else {
            changes.push(CharacterStatChange::SkillPoints(packet.read_u16()?));
        }
    }
    if mask & 0x010000 != 0 {
        changes.push(CharacterStatChange::Experience(packet.read_i32()?));
    }
    if mask & 0x020000 != 0 {
        changes.push(CharacterStatChange::Fame(packet.read_u16()?));
    }
    if mask & 0x040000 != 0 {
        changes.push(CharacterStatChange::Meso(packet.read_i32()?));
    }
    if has_pet_update {
        changes.push(CharacterStatChange::Pet(packet.read_i32()?));
    }
    if mask & 0x200000 != 0 {
        changes.push(CharacterStatChange::GachaExperience(packet.read_i32()?));
    }

    Ok(CharacterStatUpdate {
        enable_actions,
        changes,
    })
}

fn has_sp_table(job: u16) -> bool {
    job == 2001 || job == 2200 || (2210..=2218).contains(&job)
}

pub fn parse_npc_scriptable(bytes: &[u8]) -> Result<Vec<i32>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SET_NPC_SCRIPTABLE)?;
    let count = usize::from(packet.read_u8()?);
    let mut npc_ids = Vec::with_capacity(count);
    for _ in 0..count {
        npc_ids.push(packet.read_i32()?);
        packet.read_string()?;
        packet.skip(8)?;
    }
    Ok(npc_ids)
}

/// Parses v83 field effects, including the type-5 authoritative boss HP gauge.
pub fn parse_field_effect(bytes: &[u8]) -> Result<Option<FieldEffect>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FIELD_EFFECT)?;
    if packet.is_empty() {
        return Ok(None);
    }
    let effect_type = packet.read_i8()?;
    let effect = match effect_type {
        0 | 2 | 3 => Some(FieldEffect::ScreenAnimation(packet.read_string()?)),
        4 => Some(FieldEffect::Sound(packet.read_string()?)),
        5 => Some(FieldEffect::BossHp {
            template_id: packet.read_i32()?,
            current: packet.read_i32()?,
            maximum: packet.read_i32()?,
            color: packet.read_u8()?,
            background_color: packet.read_u8()?,
        }),
        6 => Some(FieldEffect::Music(packet.read_string()?)),
        _ => None,
    };
    packet.skip(packet.remaining())?;
    Ok(effect)
}

/// Parses the v83 `SET_BACK_EFFECT` packet, which carries a map effect path.
/// An empty body or empty path means the server did not request an effect.
pub fn parse_set_back_effect(bytes: &[u8]) -> Result<Option<String>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SET_BACK_EFFECT)?;
    if packet.is_empty() {
        return Ok(None);
    }
    let path = packet.read_string()?;
    Ok((!path.is_empty()).then_some(path))
}

/// Parses the v83 `BLOW_WEATHER` packet. The final message is optional.
pub fn parse_blow_weather(bytes: &[u8]) -> Result<BlowWeatherUpdate, PacketError> {
    const MAX_WEATHER_MESSAGE_BYTES: usize = 512;
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_BLOW_WEATHER)?;
    let kind = packet.read_i8()?;
    let item_id = packet.read_i32()?;
    let message = if packet.is_empty() {
        String::new()
    } else {
        let message = packet.read_string()?;
        if message.len() > MAX_WEATHER_MESSAGE_BYTES {
            return Err(PacketError::StringTooLong(message.len()));
        }
        message
    };
    packet.skip(packet.remaining())?;
    Ok(BlowWeatherUpdate {
        kind,
        item_id,
        message,
    })
}

pub fn parse_field_obstacle_one(bytes: &[u8]) -> Result<FieldObstacleToggle, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FIELD_OBSTACLE_ONE)?;
    Ok(FieldObstacleToggle {
        name: packet.read_string()?,
        mode: packet.read_i32()?,
    })
}

pub fn parse_field_obstacle_list(bytes: &[u8]) -> Result<Vec<FieldObstacleToggle>, PacketError> {
    const MAX_FIELD_OBSTACLES: i32 = 4096;
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FIELD_OBSTACLE_ONOFF)?;
    let count = packet.read_i32()?;
    if !(0..=MAX_FIELD_OBSTACLES).contains(&count) {
        return Err(PacketError::InvalidFieldObstacleCount(count));
    }
    let mut toggles = Vec::with_capacity(count as usize);
    for _ in 0..count {
        toggles.push(FieldObstacleToggle {
            name: packet.read_string()?,
            mode: packet.read_i32()?,
        });
    }
    Ok(toggles)
}

/// Parses the v83 `SET_TRACTION` field update, whose payload is one IEEE-754
/// double controlling the local player's ground friction.
pub fn parse_set_traction(bytes: &[u8]) -> Result<f64, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SET_TRACTION)?;
    let traction = f64::from_bits(packet.read_u64()?);
    if !traction.is_finite() {
        return Err(PacketError::InvalidTraction);
    }
    Ok(traction)
}

/// Parses the v83 `SHOW_COMBO` update carrying the authoritative combo count.
pub fn parse_show_combo(bytes: &[u8]) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SHOW_COMBO)?;
    Ok(packet.read_i32()?)
}

/// Parses the v83 skill cooldown update: skill ID and cooldown duration in seconds.
pub fn parse_add_cooldown(bytes: &[u8]) -> Result<SkillCooldown, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_ADD_COOLDOWN)?;
    Ok(SkillCooldown {
        skill_id: packet.read_i32()?,
        duration_seconds: packet.read_i16()?,
    })
}

pub fn talk_to_npc(object_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_TALK_TO_NPC);
    packet.write_i32(object_id);
    packet.into_bytes()
}

/// Buy or sell an item from the server's shop list. `buy` selects action 0;
/// `false` selects action 1. Shop inventory remains server-authoritative.
pub fn npc_shop_item_action(
    slot: i16,
    item_id: i32,
    quantity: i16,
    buy: bool,
) -> Result<Vec<u8>, PacketError> {
    if slot < 0 || item_id <= 0 || quantity <= 0 {
        return Err(PacketError::InvalidNpcShopAction {
            slot,
            item_id,
            quantity,
        });
    }
    let mut packet = PacketWriter::new(OPCODE_NPC_SHOP_ACTION);
    packet.write_i8(if buy { 0 } else { 1 });
    packet.write_i16(slot);
    packet.write_i32(item_id);
    packet.write_i16(quantity);
    Ok(packet.into_bytes())
}

pub fn npc_shop_recharge(slot: i16) -> Result<Vec<u8>, PacketError> {
    if slot < 0 {
        return Err(PacketError::InvalidNpcShopAction {
            slot,
            item_id: 0,
            quantity: 0,
        });
    }
    let mut packet = PacketWriter::new(OPCODE_NPC_SHOP_ACTION);
    packet.write_i8(2);
    packet.write_i16(slot);
    Ok(packet.into_bytes())
}

pub fn npc_shop_leave() -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_NPC_SHOP_ACTION);
    packet.write_i8(3);
    packet.into_bytes()
}

pub fn npc_talk_more(message_type: i8, response: i8) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_NPC_TALK_MORE);
    packet.write_i8(message_type);
    packet.write_i8(response);
    packet.into_bytes()
}

pub fn npc_talk_selection(selection: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_NPC_TALK_MORE);
    packet.write_i8(4);
    packet.write_i8(1);
    packet.write_i32(selection);
    packet.into_bytes()
}

pub fn npc_talk_style(selection: u8) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_NPC_TALK_MORE);
    packet.write_i8(7);
    packet.write_i8(1);
    packet.write_u8(selection);
    packet.into_bytes()
}

pub fn npc_talk_number(value: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_NPC_TALK_MORE);
    packet.write_i8(3);
    packet.write_i8(1);
    packet.write_i32(value);
    packet.into_bytes()
}

pub fn npc_talk_text(value: &str) -> Result<Vec<u8>, PacketError> {
    let mut packet = PacketWriter::new(OPCODE_NPC_TALK_MORE);
    packet.write_i8(2);
    packet.write_i8(1);
    packet.write_string(value)?;
    Ok(packet.into_bytes())
}

fn parse_npc_spawn_fields(
    packet: &mut PacketReader<'_>,
    object_id: i32,
) -> Result<MapNpcSpawn, PacketError> {
    let npc_id = packet.read_i32()?;
    let (x, y) = packet.read_point_i16()?;
    let flipped = packet.read_bool()?;
    let foothold = packet.read_u16()?;
    packet.skip(5)?; // Talk range and minimap visibility.
    Ok(MapNpcSpawn {
        object_id,
        npc_id,
        x,
        y,
        flipped,
        foothold,
    })
}

pub fn parse_remote_character_spawn(bytes: &[u8]) -> Result<RemoteCharacterSpawn, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_CHARACTER)?;
    let id = packet.read_i32()?;
    let level = packet.read_u8()?;
    let name = packet.read_string()?;
    let guild_name = packet.read_string()?;
    let guild_mark = GuildMark {
        background: packet.read_i16()?,
        background_color: packet.read_i8()?,
        emblem: packet.read_i16()?,
        emblem_color: packet.read_i8()?,
    };
    packet.skip(8)?;

    let morphed = packet.read_i32()? == 2;
    let buff_mask = packet.read_u32()?;
    let mut morph_id = None;
    let combo = if morphed {
        morph_id = Some(packet.read_i16()?);
        None
    } else if buff_mask & 0x0020_0000 != 0 {
        Some(packet.read_u8()?)
    } else {
        None
    };
    packet.skip(4)?; // Second foreign buff mask.
    packet.skip(43)?;
    let riding_mount = packet.read_i32()?;
    packet.skip(61)?;

    let job = packet.read_i16()? as u16;
    let look = read_character_look(&mut packet)?;
    packet.read_i32()?; // Count of item 5110000.
    let item_effect_id = packet.read_i32()?;
    packet.read_i32()?; // Chair.
    let (x, y) = packet.read_point_i16()?;
    let stance = packet.read_u8()?;
    packet.skip(3)?; // Pet list marker padding.
    let mut pets = Vec::with_capacity(3);
    for slot in 0..3 {
        if packet.is_empty() || packet.read_i8()? != 1 {
            break;
        }
        pets.push(read_character_pet_spawn(&mut packet, id, slot)?);
    }

    // The spawn tail is mount state followed by the character's mini-room
    // sign (personal shop, trade box, etc). Older or truncated variants may
    // omit the tail; only parse it when the complete mount prefix and type byte
    // are present so pet parsing remains compatible with those packets.
    let mini_room = if packet.remaining() >= 13 {
        packet.skip(12)?; // Mount level, experience, and tiredness.
        read_character_mini_room(&mut packet, true)?
    } else {
        None
    };

    Ok(RemoteCharacterSpawn {
        morph_id,
        id,
        name,
        guild_name,
        guild_mark,
        level,
        job,
        look,
        item_effect_id,
        x,
        y,
        stance,
        riding_mount,
        combo,
        pets,
        mini_room,
    })
}

/// Parses the v83 guild-name refresh sent for a character already in the map.
pub fn parse_remote_guild_name(bytes: &[u8]) -> Result<RemoteGuildNameUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_GUILD_NAME_CHANGED)?;
    let character_id = packet.read_i32()?;
    let name = if packet.is_empty() {
        String::new()
    } else {
        packet.read_string()?
    };
    Ok(RemoteGuildNameUpdate { character_id, name })
}

/// Parses the v83 guild-mark refresh; truncated mark data leaves the current mark intact.
pub fn parse_remote_guild_mark(bytes: &[u8]) -> Result<RemoteGuildMarkUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_GUILD_MARK_CHANGED)?;
    let character_id = packet.read_i32()?;
    let mark = if packet.remaining() >= 6 {
        Some(GuildMark {
            background: packet.read_i16()?,
            background_color: packet.read_i8()?,
            emblem: packet.read_i16()?,
            emblem_color: packet.read_i8()?,
        })
    } else {
        None
    };
    Ok(RemoteGuildMarkUpdate { character_id, mark })
}

pub fn parse_remote_character_item_effect(
    bytes: &[u8],
) -> Result<RemoteCharacterItemEffect, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SHOW_ITEM_EFFECT)?;
    Ok(RemoteCharacterItemEffect {
        character_id: packet.read_i32()?,
        item_id: packet.read_i32()?,
    })
}

pub fn parse_remote_character_mini_room(
    bytes: &[u8],
) -> Result<RemoteCharacterMiniRoomUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_UPDATE_CHARACTER_BOX)?;
    let character_id = packet.read_i32()?;
    let mini_room = read_character_mini_room(&mut packet, false)?;
    Ok(RemoteCharacterMiniRoomUpdate {
        character_id,
        mini_room,
    })
}

pub fn parse_remote_character_chalkboard(
    bytes: &[u8],
) -> Result<RemoteCharacterChalkboardUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CHALKBOARD)?;
    let character_id = packet.read_i32()?;
    let text = if packet.read_bool()? {
        Some(packet.read_string()?)
    } else {
        None
    };
    Ok(RemoteCharacterChalkboardUpdate { character_id, text })
}

fn read_character_mini_room(
    packet: &mut PacketReader<'_>,
    spawn_tail: bool,
) -> Result<Option<CharacterMiniRoom>, PacketError> {
    let room_type = packet.read_i8()?;
    if room_type == 0 {
        return Ok(None);
    }
    let object_id = packet.read_i32()?;
    let description = packet.read_string()?;
    let skin = if packet.remaining() >= 2 {
        packet.skip(1)?; // Chalkboard/sign visibility flag.
        packet.read_u8()?
    } else {
        0
    };
    if spawn_tail && packet.remaining() >= 3 {
        packet.skip(3)?;
    }
    Ok(Some(CharacterMiniRoom {
        room_type,
        object_id,
        description,
        skin,
    }))
}

/// Builds the legacy request, including its four-byte request nonce.
pub fn character_info_request_packet(character_id: i32) -> Option<Vec<u8>> {
    if character_id <= 0 {
        return None;
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos()
        & 0x7fff_ffff;
    let mut packet = PacketWriter::new(OPCODE_CHARACTER_INFO_REQUEST);
    packet.write_i32(nonce as i32);
    packet.write_i32(character_id);
    Some(packet.into_bytes())
}

/// Builds the v83 fame request for a visible character.
pub fn give_fame_packet(character_id: i32, raise: bool) -> Option<Vec<u8>> {
    if character_id <= 0 {
        return None;
    }
    let mut packet = PacketWriter::new(OPCODE_GIVE_FAME);
    packet.write_i32(character_id);
    packet.write_u8(u8::from(raise));
    Some(packet.into_bytes())
}

/// Parses the v83 fame response, including the updated target fame on success.
pub fn parse_fame_response(bytes: &[u8]) -> Result<FameResponse, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FAME_RESPONSE)?;
    let response = match packet.read_u8()? {
        0 => {
            let character_name = packet.read_string()?;
            let raised = packet.read_u8()? != 0;
            let fame = if packet.remaining() >= 2 {
                packet.read_i16()?
            } else {
                0
            };
            if !packet.is_empty() {
                packet.read_i16()?; // Legacy padding.
            }
            FameResponse::Success {
                character_name,
                raised,
                fame,
            }
        }
        1 => FameResponse::CannotFameSelf,
        2 => FameResponse::AlreadyFamed,
        3 => FameResponse::TargetLevelTooLow,
        5 => FameResponse::PlayerLevelTooLow,
        mode => FameResponse::Unknown(mode),
    };
    Ok(response)
}

/// Parses the v83 result sent after using a skill book or mastery book.
pub fn parse_skill_learn_item_result(bytes: &[u8]) -> Result<SkillLearnItemResult, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SKILL_LEARN_ITEM_RESULT)?;
    Ok(SkillLearnItemResult {
        character_id: packet.read_i32()?,
        marker: packet.read_u8()?,
        skill_id: packet.read_i32()?,
        max_level: packet.read_i32()?,
        can_use: packet.read_u8()? != 0,
        success: packet.read_u8()? != 0,
    })
}

/// Parses the v83 forced-stat bitmask used for server-provided character totals.
pub fn parse_forced_stat_set(bytes: &[u8]) -> Result<ForcedStatSet, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FORCED_STAT_SET)?;
    let mask = packet.read_u32()?;
    if mask & !0x0fff != 0 {
        return Err(PacketError::InvalidForcedStatMask(mask));
    }

    let mut stats = ForcedStatSet::default();
    if mask & (1 << 0) != 0 {
        stats.strength = Some(packet.read_i16()? as u16);
    }
    if mask & (1 << 1) != 0 {
        stats.dexterity = Some(packet.read_i16()? as u16);
    }
    if mask & (1 << 2) != 0 {
        stats.intelligence = Some(packet.read_i16()? as u16);
    }
    if mask & (1 << 3) != 0 {
        stats.luck = Some(packet.read_i16()? as u16);
    }
    if mask & (1 << 4) != 0 {
        stats.weapon_attack = Some(packet.read_i16()?);
    }
    if mask & (1 << 5) != 0 {
        stats.weapon_defense = Some(packet.read_i16()?);
    }
    if mask & (1 << 6) != 0 {
        stats.magic_attack = Some(packet.read_i16()?);
    }
    if mask & (1 << 7) != 0 {
        stats.magic_defense = Some(packet.read_i16()?);
    }
    if mask & (1 << 8) != 0 {
        stats.accuracy = Some(packet.read_i16()?);
    }
    if mask & (1 << 9) != 0 {
        stats.avoidability = Some(packet.read_i16()?);
    }
    if mask & (1 << 10) != 0 {
        stats.speed = Some(packet.read_u8()?);
    }
    if mask & (1 << 11) != 0 {
        stats.jump = Some(packet.read_u8()?);
    }
    Ok(stats)
}

/// Parses the bounded v83 character-info response used by the map character window.
pub fn parse_character_info(bytes: &[u8]) -> Result<CharacterInfoReply, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CHARACTER_INFO)?;
    let character_id = packet.read_i32()?;
    let level = packet.read_u8()?;
    let job = packet.read_i16()? as u16;
    let fame = packet.read_i16()?;
    let married = packet.read_bool()?;
    let guild = packet.read_string()?;
    let alliance = packet.read_string()?;
    packet.read_u8()?; // Medal visibility information.

    let mut pets = Vec::new();
    loop {
        let available = packet.read_u8()?;
        if available == 0 {
            break;
        }
        if pets.len() >= MAX_CHARACTER_INFO_PETS {
            return Err(PacketError::InvalidCharacterInfoCount {
                section: "pets",
                count: i32::try_from(pets.len() + 1).unwrap_or(i32::MAX),
            });
        }
        pets.push(CharacterInfoPet {
            item_id: packet.read_i32()?,
            name: packet.read_string()?,
            level: packet.read_u8()?,
            closeness: packet.read_i16()?,
            fullness: packet.read_u8()?,
            // The packet also contains an unknown short before the ring ID.
            // It has no UI meaning but must be consumed to keep alignment.
            label_ring_item_id: {
                packet.read_i16()?;
                packet.read_i32()?
            },
        });
    }

    let mount = if packet.read_u8()? != 0 {
        Some(CharacterMountInfo {
            level: packet.read_i32()?,
            experience: packet.read_i32()?,
            tiredness: packet.read_i32()?,
        })
    } else {
        None
    };

    let wishlist_count = packet.read_i8()?;
    let wishlist_count =
        usize::try_from(wishlist_count).map_err(|_| PacketError::InvalidCharacterInfoCount {
            section: "wishlist",
            count: i32::from(wishlist_count),
        })?;
    if wishlist_count > MAX_CHARACTER_WISHLIST {
        return Err(PacketError::InvalidCharacterInfoCount {
            section: "wishlist",
            count: i32::try_from(wishlist_count).unwrap_or(i32::MAX),
        });
    }
    let mut wishlist = Vec::with_capacity(wishlist_count);
    for _ in 0..wishlist_count {
        wishlist.push(packet.read_i32()?);
    }

    let monster_book = CharacterMonsterBookInfo {
        level: packet.read_i32()?,
        normal_cards: packet.read_i32()?,
        special_cards: packet.read_i32()?,
        total_cards: packet.read_i32()?,
        cover_item_id: packet.read_i32()?,
    };

    let medal = if packet.is_empty() {
        None
    } else {
        let item_id = packet.read_i32()?;
        let count = packet.read_i16()?;
        let count = usize::try_from(count).map_err(|_| PacketError::InvalidCharacterInfoCount {
            section: "medal quests",
            count: i32::from(count),
        })?;
        if count > MAX_CHARACTER_MEDAL_QUESTS {
            return Err(PacketError::InvalidCharacterInfoCount {
                section: "medal quests",
                count: i32::try_from(count).unwrap_or(i32::MAX),
            });
        }
        let mut quest_ids = Vec::with_capacity(count);
        for _ in 0..count {
            quest_ids.push(packet.read_i16()?);
        }
        Some(CharacterMedalInfo { item_id, quest_ids })
    };

    Ok(CharacterInfoReply {
        character_id,
        level,
        job,
        fame,
        married,
        guild,
        alliance,
        pets,
        mount,
        wishlist,
        monster_book,
        medal,
    })
}

/// Parses the v83 local mount progression update.
pub fn parse_taming_mob_info(bytes: &[u8]) -> Result<TamingMobInfo, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SET_TAMING_MOB_INFO)?;
    let character_id = packet.read_i32()?;
    let level = packet.read_i32()?;
    let experience = packet.read_i32()?;
    let tiredness = packet.read_i32()?;
    packet.read_u8()?; // level-up flag; the C++ handler currently ignores it.
    Ok(TamingMobInfo {
        character_id,
        mount: CharacterMountInfo {
            level,
            experience,
            tiredness,
        },
    })
}

fn read_character_pet_spawn(
    packet: &mut PacketReader<'_>,
    character_id: i32,
    slot: u8,
) -> Result<MapPetSpawn, PacketError> {
    let item_id = packet.read_i32()?;
    let name = packet.read_string()?;
    let unique_id = packet.read_i32()?;
    packet.skip(4)?; // High half of the unique id.
    let (x, y) = packet.read_point_i16()?;
    let stance = packet.read_u8()?;
    let foothold = packet.read_i32()?;
    Ok(MapPetSpawn {
        character_id,
        slot,
        item_id,
        name,
        unique_id,
        x,
        y,
        stance,
        foothold,
    })
}

pub fn parse_pet_spawn(bytes: &[u8]) -> Result<PetSpawnEvent, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SPAWN_PET_RECEIVED)?;
    let character_id = packet.read_i32()?;
    let slot = packet.read_u8()?;
    if slot >= MAX_PET_SLOTS {
        return Err(PacketError::InvalidPetSlot(slot));
    }
    let mode = packet.read_i8()?;
    match mode {
        1 => {
            packet.skip(1)?;
            Ok(PetSpawnEvent::Spawn(read_character_pet_spawn(
                &mut packet,
                character_id,
                slot,
            )?))
        }
        0 => Ok(PetSpawnEvent::Remove {
            character_id,
            slot,
            hunger: packet.read_bool()?,
        }),
        _ => Err(PacketError::InvalidPetSpawnMode(mode)),
    }
}

pub fn parse_pet_movement(bytes: &[u8]) -> Result<MapPetMovement, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_MOVE_PET)?;
    let character_id = packet.read_i32()?;
    let slot = packet.read_u8()?;
    if slot >= MAX_PET_SLOTS {
        return Err(PacketError::InvalidPetSlot(slot));
    }
    let pet_id = packet.read_i32()?;
    let fragments = parse_movements(&mut packet)?;
    Ok(MapPetMovement {
        character_id,
        slot,
        pet_id,
        fragments,
    })
}

pub fn parse_pet_chat(bytes: &[u8]) -> Result<PetChatUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_PET_CHAT_RECEIVED)?;
    let character_id = packet.read_i32()?;
    let slot = packet.read_u8()?;
    if slot >= MAX_PET_SLOTS {
        return Err(PacketError::InvalidPetSlot(slot));
    }
    packet.skip(1)?; // Reserved byte.
    let act = packet.read_i8()?;
    let text = packet.read_string()?;
    let balloon_type = packet.read_u8()?;
    Ok(PetChatUpdate {
        character_id,
        slot,
        act,
        text,
        balloon_type,
    })
}

pub fn parse_pet_name_change(bytes: &[u8]) -> Result<PetNameChange, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_PET_NAME_CHANGE)?;
    let character_id = packet.read_i32()?;
    packet.skip(1)?; // Reserved zero byte.
    let name = packet.read_string()?;
    packet.skip(1)?; // Reserved zero byte.
    Ok(PetNameChange { character_id, name })
}

pub fn parse_pet_exception_list(bytes: &[u8]) -> Result<PetExceptionList, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_PET_EXCEPTION_LIST)?;
    let character_id = packet.read_i32()?;
    let pet_index = packet.read_i8()?;
    let pet_id = packet.read_i64()?;
    let count = packet.read_i8()?;
    let mut excluded_item_ids = Vec::with_capacity(count.max(0) as usize);
    for _ in 0..count.max(0) {
        excluded_item_ids.push(packet.read_i32()?);
    }
    Ok(PetExceptionList {
        character_id,
        pet_index,
        pet_id,
        count,
        excluded_item_ids,
    })
}

pub fn parse_pet_command(bytes: &[u8]) -> Result<PetCommandUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_PET_COMMAND_RECEIVED)?;
    let character_id = packet.read_i32()?;
    let slot = packet.read_u8()?;
    if slot >= MAX_PET_SLOTS {
        return Err(PacketError::InvalidPetSlot(slot));
    }
    let interaction_type = packet.read_i8()?;
    let animation = packet.read_i8()?;
    let talk = !packet.read_bool()?;
    // Some servers append the balloon style, while the v83 reference client
    // documents that this byte may be absent.
    let balloon_type = if packet.is_empty() {
        None
    } else {
        Some(packet.read_u8()?)
    };
    Ok(PetCommandUpdate {
        character_id,
        slot,
        interaction_type,
        animation,
        talk,
        balloon_type,
    })
}

pub fn parse_remote_character_remove(bytes: &[u8]) -> Result<i32, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_REMOVE_CHARACTER)?;
    packet.read_i32()
}

pub fn parse_foreign_skill_effect(bytes: &[u8]) -> Result<ForeignSkillEffect, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SKILL_EFFECT)?;
    let effect = ForeignSkillEffect {
        character_id: packet.read_i32()?,
        skill_id: packet.read_i32()?,
        level: packet.read_i8()?,
        flags: packet.read_i8()?,
        speed: packet.read_i8()?,
        direction: packet.read_i8()?,
    };
    packet.skip(packet.remaining())?;
    Ok(effect)
}

/// Reads the character and skill whose held effect has ended.
pub fn parse_cancel_skill_effect(bytes: &[u8]) -> Result<(i32, i32), PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CANCEL_SKILL_EFFECT)?;
    Ok((packet.read_i32()?, packet.read_i32()?))
}

/// Parses the v83 server-authoritative grenade blast position and skill.
pub fn parse_grenade_effect(bytes: &[u8]) -> Result<GrenadeEffect, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_THROW_GRENADE)?;
    let character_id = packet.read_i32()?;
    let x = packet.read_i32()?;
    let y = packet.read_i32()?;
    packet.read_i32()?; // key-down duration
    let skill_id = packet.read_i32()?;
    let skill_level = packet.read_i32()? as i8;
    packet.skip(packet.remaining())?;
    Ok(GrenadeEffect {
        character_id,
        x,
        y,
        skill_id,
        skill_level,
    })
}

pub fn parse_show_foreign_effect(
    bytes: &[u8],
) -> Result<Option<ForeignCharacterEffect>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SHOW_FOREIGN_EFFECT)?;
    let character_id = packet.read_i32()?;
    let effect_type = packet.read_i8()?;
    let effect = match effect_type {
        // Level-up and monster-card animations have no additional payload.
        0 | 13 => Some(ForeignCharacterEffect {
            character_id,
            effect_type,
            variant: 0,
            heal_amount: None,
            skill_id: None,
            level: 0,
            direction: -1,
        }),
        // Job-change and quest-clear effects carry an optional legacy marker
        // byte. Their presentation is determined by effect_type.
        6 | 7 => Some(ForeignCharacterEffect {
            character_id,
            effect_type,
            variant: 0,
            heal_amount: None,
            skill_id: None,
            level: 0,
            direction: -1,
        }),
        // Cosmic's v83 server IDs: job change, quest clear, and successful
        // scroll feedback are sent as plain effect bytes.
        8 | 9 | 15 => Some(ForeignCharacterEffect {
            character_id,
            effect_type,
            variant: 0,
            heal_amount: None,
            skill_id: None,
            level: 0,
            direction: -1,
        }),
        // Cosmic sends a 32-bit 0/1 result for foreign Maker effects.
        16 => Some(ForeignCharacterEffect {
            character_id,
            effect_type,
            variant: i8::from(packet.read_i32()? != 0),
            heal_amount: None,
            skill_id: None,
            level: 0,
            direction: -1,
        }),
        // Cosmic's recovery broadcast carries the signed HP amount as one byte.
        10 => Some(ForeignCharacterEffect {
            character_id,
            effect_type,
            variant: 0,
            heal_amount: Some(packet.read_i8()?),
            skill_id: None,
            level: 0,
            direction: -1,
        }),
        // Skill use/affected layouts have either a trailing direction or the
        // Cosmic 5-argument layout with a zero marker, level, and direction.
        1 | 2 => {
            let skill_id = packet.read_i32()?;
            let mut level = 0;
            let mut direction = packet.read_i8()?;
            if direction == 0 && packet.remaining() >= 2 {
                level = packet.read_i8()?;
                direction = packet.read_i8()?;
            }
            Some(ForeignCharacterEffect {
                character_id,
                effect_type,
                variant: 0,
                heal_amount: None,
                skill_id: Some(skill_id),
                level,
                direction,
            })
        }
        _ => None,
    };
    packet.skip(packet.remaining())?;
    Ok(effect)
}

/// Parses the supported v83 item-gain notifications. Other legacy feedback
/// modes are safely consumed and ignored until their presentation is ported.
pub fn parse_item_gain_in_chat(bytes: &[u8]) -> Result<Option<ItemGainInChat>, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_SHOW_ITEM_GAIN_INCHAT)?;
    let mode = packet.read_i8()?;
    let effect = match mode {
        1 => {
            let skill_id = packet.read_i32()?;
            (skill_id > 0).then_some(ItemGainInChat::SkillUse { skill_id })
        }
        3 => {
            let subtype = packet.read_i8()?;
            if subtype == 1 {
                let item_id = packet.read_i32()?;
                let quantity = packet.read_i32()?;
                (item_id > 0).then_some(ItemGainInChat::Item { item_id, quantity })
            } else {
                None
            }
        }
        13 => Some(ItemGainInChat::MonsterBookCard),
        _ => None,
    };
    packet.skip(packet.remaining())?;
    Ok(effect)
}

pub fn parse_remote_player_damage(bytes: &[u8]) -> Result<RemotePlayerDamage, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_DAMAGE_PLAYER)?;
    let character_id = packet.read_i32()?;
    let skill = packet.read_i8()?;
    if skill == -3 {
        packet.skip(4)?; // DamagePlayer's trap/mine padding.
    }
    let damage = packet.read_i32()?;
    let (monster_id, direction) = if skill != -4 && packet.remaining() >= 5 {
        (Some(packet.read_i32()?), Some(packet.read_u8()?))
    } else {
        (None, None)
    };
    Ok(RemotePlayerDamage {
        character_id,
        skill,
        damage,
        monster_id,
        direction,
    })
}

pub fn parse_remote_character_movement(
    bytes: &[u8],
) -> Result<RemoteCharacterMovement, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_CHARACTER_MOVED)?;
    let id = packet.read_i32()?;
    packet.skip(4)?;
    let fragments = parse_movements(&mut packet)?;
    Ok(RemoteCharacterMovement { id, fragments })
}

/// Builds the v83 client-to-server packet emitted for a player attack.
///
/// The reserved fields and ranged-attack suffix follow the legacy packet layout;
/// counts and per-target line lengths are validated before any bytes are emitted.
pub fn build_player_attack_packet(attack: &PlayerAttackPacket) -> Result<Vec<u8>, PacketError> {
    let target_count = attack.targets.len();
    let hit_count = usize::from(attack.hit_count);
    if target_count > 15 || !(1..=15).contains(&hit_count) {
        return Err(PacketError::InvalidAttackCounts {
            targets: target_count,
            hits: hit_count,
        });
    }
    for target in &attack.targets {
        if target.damage_lines.len() != hit_count {
            return Err(PacketError::InvalidAttackDamageCount {
                expected: hit_count,
                actual: target.damage_lines.len(),
            });
        }
        if let Some(damage) = target.damage_lines.iter().find(|damage| **damage < 0) {
            return Err(PacketError::InvalidAttackDamage(*damage));
        }
    }

    let opcode = match attack.attack_type {
        AttackType::Close => OPCODE_CLOSE_ATTACK,
        AttackType::Ranged => OPCODE_RANGED_ATTACK,
        AttackType::Magic => OPCODE_MAGIC_ATTACK,
    };
    let mut packet = PacketWriter::new(opcode);
    packet.write_u8(0);
    packet.write_u8(((target_count as u8) << 4) | attack.hit_count);
    packet.write_i32(attack.skill_id);
    // Cosmic reads this field based on the skill, including zero-charge casts.
    if matches!(
        attack.skill_id,
        2_121_001
            | 2_221_001
            | 2_321_001
            | 5_101_004
            | 5_201_002
            | 15_101_003
            | 14_111_006
            | 22_121_000
            | 22_151_001
    ) {
        packet.write_i32(attack.charge);
    }
    write_zeros(&mut packet, 8);
    packet.write_u8(attack.display);
    packet.write_bool(attack.to_left);
    packet.write_u8(attack.stance);
    packet.write_u8(0);
    packet.write_i8(attack.speed);

    if attack.attack_type == AttackType::Ranged {
        packet.write_u8(0);
        packet.write_bool(attack.to_left);
        write_zeros(&mut packet, 7);
        if matches!(
            attack.skill_id,
            SKILL_RAPID_FIRE
                | SKILL_PIERCE
                | SKILL_PIERCE_ARROW
                | SKILL_RAPID_FIRE_CROSSBOW
                | 3_121_004
                | 3_221_001
                | 13_111_002
        ) {
            write_zeros(&mut packet, 4);
        }
    } else {
        write_zeros(&mut packet, 4);
    }

    for target in &attack.targets {
        packet.write_i32(target.object_id);
        write_zeros(&mut packet, 14);
        for damage in &target.damage_lines {
            packet.write_i32(*damage);
        }
        // Cosmic's damage parser skips this field for every attack, including Rapid Fire.
        write_zeros(&mut packet, 4);
    }

    Ok(packet.into_bytes())
}

/// Builds a contact-triggered attack using the close-attack payload and the
/// dedicated v83 touch-monster opcode. The server resolves the skill level.
pub fn build_touch_monster_attack_packet(
    attack: &PlayerAttackPacket,
) -> Result<Vec<u8>, PacketError> {
    let mut contact = attack.clone();
    contact.attack_type = AttackType::Close;
    let mut packet = build_player_attack_packet(&contact)?;
    packet[..2].copy_from_slice(&OPCODE_TOUCH_MONSTER_ATTACK.to_le_bytes());
    Ok(packet)
}

/// Builds the v83 Meso Explosion attack packet. Unlike ordinary attacks, each
/// target carries its own damage-line count and the packet lists the meso drop
/// object IDs consumed by the cast.
pub fn build_meso_explosion_packet(
    attack: &PlayerAttackPacket,
    targets: &[MesoExplosionTarget],
    exploded_meso_ids: &[i32],
    delay: i16,
) -> Result<Vec<u8>, PacketError> {
    if attack.skill_id != SKILL_MESO_EXPLOSION || targets.len() > 15 || exploded_meso_ids.len() > 20
    {
        return Err(PacketError::InvalidAttackCounts {
            targets: targets.len(),
            hits: exploded_meso_ids.len(),
        });
    }
    for target in targets {
        if target.damage_lines.len() > 20 {
            return Err(PacketError::InvalidAttackCounts {
                targets: targets.len(),
                hits: target.damage_lines.len(),
            });
        }
        if let Some(damage) = target.damage_lines.iter().find(|damage| **damage < 0) {
            return Err(PacketError::InvalidAttackDamage(*damage));
        }
    }

    let mut packet = PacketWriter::new(OPCODE_CLOSE_ATTACK);
    packet.write_u8(0);
    packet.write_u8(((targets.len() as u8) << 4) | 1);
    packet.write_i32(attack.skill_id);
    write_zeros(&mut packet, 8);
    packet.write_u8(attack.display);
    packet.write_bool(attack.to_left);
    packet.write_u8(attack.stance);
    packet.write_u8(0);
    packet.write_i8(attack.speed);
    write_zeros(&mut packet, 4);
    // The six bytes above are the Meso Explosion preamble consumed after stance.

    for target in targets {
        packet.write_i32(target.object_id);
        write_zeros(&mut packet, 4);
        packet.write_point_i16(target.current_x, target.current_y);
        packet.write_point_i16(target.next_x, target.next_y);
        packet.write_u8(target.damage_lines.len() as u8);
        for damage in &target.damage_lines {
            packet.write_i32(*damage);
        }
        write_zeros(&mut packet, 4);
    }

    write_zeros(&mut packet, 4);
    packet.write_u8(exploded_meso_ids.len() as u8);
    for object_id in exploded_meso_ids {
        packet.write_i32(*object_id);
        packet.write_u8(0);
    }
    packet.write_i16(delay);
    Ok(packet.into_bytes())
}

#[cfg(test)]
mod contact_attack_packet_tests {
    use super::*;

    #[test]
    fn contact_opcode_keeps_the_validated_close_attack_payload() {
        let attack = PlayerAttackPacket {
            attack_type: AttackType::Close,
            hit_count: 1,
            skill_id: 5_110_001,
            charge: 0,
            display: 0,
            to_left: false,
            stance: 0,
            speed: 6,
            targets: vec![AttackDamageTarget {
                object_id: 42,
                damage_lines: vec![123],
            }],
        };
        let normal = build_player_attack_packet(&attack).unwrap();
        let contact = build_touch_monster_attack_packet(&attack).unwrap();
        assert_eq!(&contact[..2], &47_u16.to_le_bytes());
        assert_eq!(&contact[2..], &normal[2..]);
        let mut malformed = attack;
        malformed.targets[0].damage_lines.clear();
        assert!(build_touch_monster_attack_packet(&malformed).is_err());
    }
}

#[cfg(test)]
mod meso_explosion_packet_tests {
    use super::*;

    #[test]
    fn held_skill_cancellation_requires_character_and_skill_ids() {
        let mut packet = PacketWriter::new(OPCODE_CANCEL_SKILL_EFFECT);
        packet.write_i32(123);
        packet.write_i32(3_221_001);
        let bytes = packet.into_bytes();
        assert_eq!(parse_cancel_skill_effect(&bytes).unwrap(), (123, 3_221_001));
        for end in 0..bytes.len() {
            assert!(parse_cancel_skill_effect(&bytes[..end]).is_err());
        }
    }

    #[test]
    fn explorer_special_attacks_include_server_required_fields() {
        for (skill_id, attack_type, charged, ranged_extra) in [
            (2_121_001, AttackType::Magic, true, false),
            (2_221_001, AttackType::Magic, true, false),
            (2_321_001, AttackType::Magic, true, false),
            (5_101_004, AttackType::Close, true, false),
            (5_201_002, AttackType::Ranged, true, false),
            (3_121_004, AttackType::Ranged, false, true),
            (3_221_001, AttackType::Ranged, false, true),
            (5_221_004, AttackType::Ranged, false, true),
        ] {
            let attack = PlayerAttackPacket {
                attack_type,
                hit_count: 1,
                skill_id,
                charge: 0,
                display: 7,
                to_left: false,
                stance: 8,
                speed: 6,
                targets: vec![AttackDamageTarget {
                    object_id: 1234,
                    damage_lines: vec![567],
                }],
            };
            let bytes = build_player_attack_packet(&attack).unwrap();
            let mut packet = PacketReader::new(&bytes);
            packet.skip(4).unwrap();
            assert_eq!(packet.read_i32().unwrap(), skill_id);
            if charged {
                assert_eq!(packet.read_i32().unwrap(), 0);
            }
            packet.skip(8).unwrap();
            assert_eq!(packet.read_u8().unwrap(), 7);
            packet.skip(2).unwrap();
            if attack_type == AttackType::Ranged {
                packet.skip(11 + if ranged_extra { 4 } else { 0 }).unwrap();
            } else {
                packet.skip(6).unwrap();
            }
            assert_eq!(packet.read_i32().unwrap(), 1234);
            packet.skip(14).unwrap();
            assert_eq!(packet.read_i32().unwrap(), 567);
            packet.skip(4).unwrap();
            assert_eq!(packet.remaining(), 0);
        }
    }

    #[test]
    fn target_records_follow_the_six_byte_preamble() {
        let attack = PlayerAttackPacket {
            attack_type: AttackType::Close,
            hit_count: 1,
            skill_id: SKILL_MESO_EXPLOSION,
            charge: 0,
            display: 0,
            to_left: false,
            stance: 0,
            speed: 6,
            targets: vec![],
        };
        let target = MesoExplosionTarget {
            object_id: 1234,
            current_x: 1,
            current_y: 2,
            next_x: 3,
            next_y: 4,
            damage_lines: vec![567, 890],
        };
        let bytes = build_meso_explosion_packet(&attack, &[target], &[4321], 7).unwrap();
        let mut packet = PacketReader::new(&bytes);
        packet.skip(3).unwrap();
        assert_eq!(packet.read_u8().unwrap(), 0x11);
        packet.skip(4 + 8 + 3 + 6).unwrap();
        assert_eq!(packet.read_i32().unwrap(), 1234);
        packet.skip(4 + 8).unwrap();
        assert_eq!(packet.read_u8().unwrap(), 2);
        assert_eq!(packet.read_i32().unwrap(), 567);
        assert_eq!(packet.read_i32().unwrap(), 890);
        packet.skip(8).unwrap();
        assert_eq!(packet.read_u8().unwrap(), 1);
        assert_eq!(packet.read_i32().unwrap(), 4321);
        packet.skip(1).unwrap();
        assert_eq!(packet.read_i16().unwrap(), 7);
    }
}

fn write_zeros(packet: &mut PacketWriter, count: usize) {
    packet.write_bytes(&[0; 14][..count.min(14)]);
    if count > 14 {
        let remaining = count - 14;
        for _ in 0..remaining {
            packet.write_u8(0);
        }
    }
}

/// Decodes the bounded v83 attack broadcast used to animate another character
/// and display its damage lines.
pub fn parse_remote_character_attack(bytes: &[u8]) -> Result<RemoteCharacterAttack, PacketError> {
    let mut packet = PacketReader::new(bytes);
    let opcode = packet.read_u16()?;
    let attack_type = match opcode {
        OPCODE_ATTACKED_CLOSE => RemoteAttackType::Close,
        OPCODE_ATTACKED_RANGED => RemoteAttackType::Ranged,
        OPCODE_ATTACKED_MAGIC => RemoteAttackType::Magic,
        actual => {
            return Err(PacketError::UnexpectedOpcode {
                expected: OPCODE_ATTACKED_CLOSE,
                actual,
            });
        }
    };
    let attacker_id = packet.read_i32()?;
    let counts = packet.read_u8()?;
    packet.skip(1)?;
    let skill_level = packet.read_u8()?;
    let skill_id = if skill_level > 0 {
        packet.read_i32()?
    } else {
        0
    };
    let display = packet.read_u8()?;
    let to_left = packet.read_bool()?;
    let stance = packet.read_u8()?;
    let speed = packet.read_i8()?;
    packet.skip(1)?;
    let bullet_id = packet.read_i32()?;
    let target_count = usize::from(counts >> 4);
    let hit_count = usize::from(counts & 0x0f);
    let mut targets = Vec::with_capacity(target_count);
    for _ in 0..target_count {
        let object_id = packet.read_i32()?;
        packet.skip(1)?;
        let damage_count = if skill_id == SKILL_MESO_EXPLOSION {
            usize::from(packet.read_u8()?)
        } else {
            hit_count
        };
        let mut damage_lines = Vec::with_capacity(damage_count);
        for _ in 0..damage_count {
            let raw_damage = packet.read_u32()?;
            damage_lines.push(RemoteAttackDamage {
                damage: (raw_damage & 0x7fff_ffff) as i32,
                critical: raw_damage & 0x8000_0000 != 0,
            });
        }
        targets.push(RemoteAttackTarget {
            object_id,
            damage_lines,
        });
    }
    Ok(RemoteCharacterAttack {
        attacker_id,
        attack_type,
        skill_level,
        skill_id,
        display,
        to_left,
        stance,
        speed,
        bullet_id,
        hit_count: hit_count as u8,
        targets,
    })
}

#[cfg(test)]
mod mp_eater_packet_tests {
    use super::*;

    #[test]
    fn parses_server_mp_recovery_and_passive_effect() {
        let mut stats = PacketWriter::new(OPCODE_CHARACTER_STAT_UPDATE);
        stats.write_bool(false);
        stats.write_u32(0x1000);
        stats.write_u16(1234);
        let update = parse_character_stat_update(&stats.into_bytes(), 230).unwrap();
        assert_eq!(update.changes, vec![CharacterStatChange::Mp(1234)]);

        let mut effect = PacketWriter::new(OPCODE_SHOW_ITEM_GAIN_INCHAT);
        effect.write_u8(1);
        effect.write_i32(2_300_000);
        effect.write_u8(0xa9);
        effect.write_u8(1);
        assert_eq!(
            parse_item_gain_in_chat(&effect.into_bytes()).unwrap(),
            Some(ItemGainInChat::SkillUse {
                skill_id: 2_300_000
            })
        );
    }
}

#[cfg(test)]
mod field_hp_update_tests {
    use super::*;

    #[test]
    fn server_hp_updates_accept_damage_and_reject_truncation() {
        let mut packet = PacketWriter::new(OPCODE_CHARACTER_STAT_UPDATE);
        packet.write_bool(false);
        packet.write_u32(0x400);
        packet.write_u16(73);
        let bytes = packet.into_bytes();
        let update = parse_character_stat_update(&bytes, 0).unwrap();
        assert_eq!(update.changes, vec![CharacterStatChange::Hp(73)]);
        assert!(parse_character_stat_update(&bytes[..bytes.len() - 1], 0).is_err());
    }
}

#[cfg(test)]
mod remote_character_attack_tests {
    use super::*;

    #[test]
    fn parses_hit_count_from_the_attack_count_nibble() {
        let mut packet = PacketWriter::new(OPCODE_ATTACKED_CLOSE);
        packet.write_i32(17);
        packet.write_u8(0x12); // one mob, two hits
        packet.write_u8(0);
        packet.write_u8(0); // no skill
        packet.write_u8(1);
        packet.write_bool(false);
        packet.write_u8(3);
        packet.write_i8(6);
        packet.write_u8(0);
        packet.write_i32(0);
        packet.write_i32(31);
        packet.write_u8(0);
        packet.write_u32(123);
        packet.write_u32(0x8000_0020);

        let attack = parse_remote_character_attack(&packet.into_bytes()).unwrap();
        assert_eq!(attack.hit_count, 2);
        assert_eq!(attack.targets.len(), 1);
        assert_eq!(attack.targets[0].damage_lines[0].damage, 123);
        assert_eq!(attack.targets[0].damage_lines[1].damage, 32);
        assert!(attack.targets[0].damage_lines[1].critical);
    }
}

pub fn parse_remote_character_look(bytes: &[u8]) -> Result<RemoteCharacterLookUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_UPDATE_CHARACTER_LOOK)?;
    let id = packet.read_i32()?;
    packet.skip(1)?;
    let look = read_character_look(&mut packet)?;
    Ok(RemoteCharacterLookUpdate { id, look })
}

pub fn parse_facial_expression(bytes: &[u8]) -> Result<RemoteFacialExpression, PacketError> {
    let mut packet = PacketReader::new(bytes);
    expect_opcode(&mut packet, OPCODE_FACIAL_EXPRESSION)?;
    Ok(RemoteFacialExpression {
        character_id: packet.read_i32()?,
        expression: packet.read_i32()?,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MovementKind {
    #[default]
    None,
    Absolute,
    Relative,
    JumpDown,
    Teleport,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MovementFragment {
    pub command: u8,
    pub kind: MovementKind,
    pub x: i16,
    pub y: i16,
    pub last_x: i16,
    pub last_y: i16,
    pub foothold: u16,
    pub stance: u8,
    pub duration: i16,
}

/// Absolute player state carried by the v83 MOVE_PLAYER fragment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerMovement {
    pub x: i16,
    pub y: i16,
    pub last_x: i16,
    pub last_y: i16,
    pub foothold: u16,
    /// Legacy character state byte, including the low bit used for facing left.
    pub stance: u8,
    pub duration: i16,
}

/// Builds the one-fragment absolute movement update emitted by the legacy client.
pub fn move_player(movement: PlayerMovement) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_MOVE_PLAYER);
    packet.write_bytes(&[0; 9]);
    packet.write_u8(1);
    packet.write_u8(0); // Absolute movement fragment.
    packet.write_point_i16(movement.x, movement.y);
    packet.write_point_i16(movement.last_x, movement.last_y);
    packet.write_u16(movement.foothold);
    packet.write_u8(movement.stance);
    packet.write_i16(movement.duration);
    packet.into_bytes()
}

/// Builds the absolute, duration-free movement fragment used by Assaulter.
pub fn move_player_assaulter(movement: PlayerMovement) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_MOVE_PLAYER);
    packet.write_bytes(&[0; 9]);
    packet.write_u8(1);
    packet.write_u8(7); // Assaulter instant reposition.
    packet.write_point_i16(movement.x, movement.y);
    packet.write_point_i16(movement.last_x, movement.last_y);
    packet.write_u8(movement.stance);
    packet.into_bytes()
}

/// Parses a movement-fragment count and its command-specific v83 layouts.
///
/// Unknown commands fail the entire parse because their unrecognized payload size
/// would make later fragments unsafe to interpret.
pub fn parse_movements(
    packet: &mut PacketReader<'_>,
) -> Result<Vec<MovementFragment>, PacketError> {
    let count = usize::from(packet.read_u8()?);
    let mut movements = Vec::with_capacity(count);
    for _ in 0..count {
        let command = packet.read_u8()?;
        let mut fragment = MovementFragment {
            command,
            ..Default::default()
        };
        match command {
            0 | 5 | 17 => {
                fragment.kind = MovementKind::Absolute;
                fragment.x = packet.read_i16()?;
                fragment.y = packet.read_i16()?;
                fragment.last_x = packet.read_i16()?;
                fragment.last_y = packet.read_i16()?;
                fragment.foothold = packet.read_u16()?;
                fragment.stance = packet.read_u8()?;
                fragment.duration = packet.read_i16()?;
            }
            1 | 2 | 6 | 12 | 13 | 16 | 18 | 19 | 20 | 22 => {
                fragment.kind = MovementKind::Relative;
                fragment.x = packet.read_i16()?;
                fragment.y = packet.read_i16()?;
                fragment.stance = packet.read_u8()?;
                fragment.duration = packet.read_i16()?;
            }
            3 | 4 | 7 | 8 | 9 | 11 => {
                fragment.kind = if command == 3 || command == 4 {
                    MovementKind::Teleport
                } else {
                    MovementKind::Absolute
                };
                fragment.x = packet.read_i16()?;
                fragment.y = packet.read_i16()?;
                fragment.last_x = packet.read_i16()?;
                fragment.last_y = packet.read_i16()?;
                fragment.stance = packet.read_u8()?;
            }
            15 => {
                fragment.kind = MovementKind::JumpDown;
                fragment.x = packet.read_i16()?;
                fragment.y = packet.read_i16()?;
                fragment.last_x = packet.read_i16()?;
                fragment.last_y = packet.read_i16()?;
                fragment.foothold = packet.read_u16()?;
                packet.skip(2)?;
                fragment.stance = packet.read_u8()?;
                fragment.duration = packet.read_i16()?;
            }
            10 => packet.skip(1)?,
            14 => packet.skip(9)?,
            21 => packet.skip(3)?,
            _ => return Err(PacketError::InvalidMovementCommand(command)),
        }
        movements.push(fragment);
    }
    Ok(movements)
}

#[cfg(test)]
mod maple_tv_packet_tests {
    use super::*;

    fn write_look(packet: &mut PacketWriter, face: i32, hair: i32) {
        packet.write_bytes(&[0, 0]); // Gender and skin.
        packet.write_i32(face);
        packet.write_u8(1);
        packet.write_i32(hair);
        packet.write_bytes(&[0xff, 0xff]); // Equipped and masked slot terminators.
        packet.write_bytes(&[0; 16]); // Weapon sticker and three pet slots.
    }

    #[test]
    fn cosmic_maple_tv_reads_all_five_lines_and_the_trailing_partner() {
        let lines = ["First line", "", "Third line", "Fourth line", "Fifth line"];
        for partnered in [false, true] {
            let mut packet = PacketWriter::new(OPCODE_SEND_TV);
            packet.write_bytes(&[if partnered { 3 } else { 1 }, 2]);
            write_look(&mut packet, 20_000, 30_030);
            packet.write_string("Mapler").unwrap();
            packet
                .write_string(if partnered { "Partner" } else { "" })
                .unwrap();
            for line in lines {
                packet.write_string(line).unwrap();
            }
            packet.write_i32(1337);
            if partnered {
                write_look(&mut packet, 20_005, 30_020);
            }

            let bytes = packet.into_bytes();
            let broadcast = parse_send_tv(&bytes).unwrap();
            assert_eq!(broadcast.has_partner, partnered);
            assert_eq!(broadcast.type_id, 2);
            assert_eq!(broadcast.sender_look.hair_id, 30_030);
            assert_eq!(
                broadcast.partner_look.map(|look| look.hair_id),
                partnered.then_some(30_020)
            );
            assert_eq!(broadcast.lines, lines);
            assert_eq!(broadcast.remaining_ms, 60_000);
            assert!(parse_send_tv(&bytes[..bytes.len() - 1]).is_err());
        }
    }

    #[test]
    fn legacy_maple_tv_keeps_its_optional_duration_and_inline_partner() {
        let mut packet = PacketWriter::new(OPCODE_SEND_TV);
        packet.write_bytes(&[3, 1]);
        write_look(&mut packet, 20_000, 30_030);
        write_look(&mut packet, 20_005, 30_020);
        for line in ["Hello", "from", "Maple", "TV", "!"] {
            packet.write_string(line).unwrap();
        }
        let mut bytes = packet.into_bytes();
        let broadcast = parse_send_tv(&bytes).unwrap();
        assert_eq!(broadcast.remaining_ms, 15_000);
        assert_eq!(broadcast.partner_look.unwrap().hair_id, 30_020);
        assert_eq!(broadcast.lines, ["Hello", "from", "Maple", "TV", "!"]);

        bytes.extend_from_slice(&8_000_i32.to_le_bytes());
        assert_eq!(parse_send_tv(&bytes).unwrap().remaining_ms, 8_000);
        assert!(parse_send_tv(&bytes[..bytes.len() - 1]).is_err());
    }
}

#[cfg(test)]
mod summon_packet_tests {
    use super::*;

    #[test]
    fn parses_summon_attack_target_tuples() {
        let mut packet = PacketWriter::new(OPCODE_SUMMON_ATTACK);
        packet.write_i32(17);
        packet.write_i32(29);
        packet.write_u8(80);
        packet.write_u8(1);
        packet.write_i8(1);
        packet.write_i32(31);
        packet.write_u8(6);
        packet.write_i32(456);

        assert_eq!(
            parse_summon_attack(&packet.into_bytes()).unwrap(),
            SummonAttack {
                owner_id: 17,
                summon_object_id: 29,
                character_level: 80,
                direction: 1,
                targets: vec![SummonAttackTarget {
                    object_id: 31,
                    damage: 456,
                }],
            }
        );
    }

    #[test]
    fn parses_summon_damage_and_rejects_truncated_or_invalid_packets() {
        let mut packet = PacketWriter::new(OPCODE_DAMAGE_SUMMON);
        packet.write_i32(17);
        packet.write_i32(29);
        packet.write_u8(12);
        packet.write_i32(456);
        assert_eq!(
            parse_summon_damage(&packet.into_bytes()).unwrap(),
            SummonDamage {
                owner_id: 17,
                object_id: 29,
                damage: 456,
            }
        );

        let mut truncated = PacketWriter::new(OPCODE_SUMMON_ATTACK);
        truncated.write_i32(17);
        truncated.write_i32(29);
        truncated.write_u8(80);
        truncated.write_u8(1);
        truncated.write_i8(1);
        assert!(matches!(
            parse_summon_attack(&truncated.into_bytes()),
            Err(PacketError::Truncated { .. })
        ));

        let mut invalid_count = PacketWriter::new(OPCODE_SUMMON_ATTACK);
        invalid_count.write_i32(17);
        invalid_count.write_i32(29);
        invalid_count.write_u8(80);
        invalid_count.write_u8(1);
        invalid_count.write_i8(16);
        assert_eq!(
            parse_summon_attack(&invalid_count.into_bytes()),
            Err(PacketError::InvalidSummonAttackTargetCount(16))
        );
        assert!(matches!(
            parse_summon_damage(&[0xb3, 0, 1]),
            Err(PacketError::Truncated { .. })
        ));
    }
}

#[cfg(test)]
mod npc_dialogue_packet_tests {
    use super::*;

    fn normal_page(previous: u8, next: u8) -> Vec<u8> {
        let mut packet = PacketWriter::new(OPCODE_NPC_DIALOGUE);
        packet.write_u8(4);
        packet.write_i32(22000);
        packet.write_i8(0);
        packet.write_i8(0);
        packet.write_string("Off to Victoria Island!").unwrap();
        packet.write_u8(previous);
        packet.write_u8(next);
        packet.into_bytes()
    }

    #[test]
    fn style_dialogue_reads_options_and_sends_the_selected_index() {
        let mut packet = PacketWriter::new(OPCODE_NPC_DIALOGUE);
        packet.write_u8(4);
        packet.write_i32(1012100);
        packet.write_i8(7);
        packet.write_i8(0);
        packet.write_string("Choose a style").unwrap();
        packet.write_u8(2);
        packet.write_i32(30030);
        packet.write_i32(30040);
        let bytes = packet.into_bytes();
        assert_eq!(
            parse_npc_dialogue(&bytes).unwrap().styles,
            vec![30030, 30040]
        );
        for length in 0..bytes.len() {
            assert!(parse_npc_dialogue(&bytes[..length]).is_err());
        }
        assert_eq!(
            npc_talk_style(1),
            vec![OPCODE_NPC_TALK_MORE as u8, 0, 7, 1, 1]
        );
    }

    #[test]
    fn npc_dialogue_retains_server_previous_next_buttons() {
        for (previous, next) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let page = parse_npc_dialogue(&normal_page(previous, next)).unwrap();
            assert_eq!(page.npc_id, 22000);
            assert_eq!(page.navigation, Some((previous != 0, next != 0)));
            assert_eq!(page.message_type, 0);
        }
    }

    #[test]
    fn npc_dialogue_rejects_every_truncated_normal_page() {
        let packet = normal_page(1, 1);
        for length in 0..packet.len() {
            assert!(
                parse_npc_dialogue(&packet[..length]).is_err(),
                "length {length}"
            );
        }
    }
}

#[cfg(test)]
mod group_chat_packet_tests {
    use super::*;

    #[test]
    fn sends_group_chat_in_v83_format() {
        for (kind, value, recipients) in [
            (MultiChatType::Buddy, 0, vec![10, 30]),
            (MultiChatType::Party, 1, vec![]),
            (MultiChatType::Guild, 2, vec![]),
            (MultiChatType::Alliance, 3, vec![]),
        ] {
            let packet = multi_chat_packet(kind, &recipients, "hello").unwrap();
            let mut reader = PacketReader::new(&packet);
            assert_eq!(reader.read_u16().unwrap(), OPCODE_MULTI_CHAT_SEND);
            assert_eq!(reader.read_i8().unwrap(), value);
            assert_eq!(reader.read_i8().unwrap() as usize, recipients.len());
            for id in recipients {
                assert_eq!(reader.read_i32().unwrap(), id);
            }
            assert_eq!(reader.read_string().unwrap(), "hello");
        }
        assert!(multi_chat_packet(MultiChatType::Buddy, &vec![1; 128], "hello").is_err());
    }

    #[test]
    fn parses_group_messages_and_rejects_truncation() {
        for kind in 0..=3 {
            let mut packet = PacketWriter::new(OPCODE_MULTI_CHAT_RECEIVED);
            packet.write_i8(kind);
            packet.write_string("Mapler").unwrap();
            packet.write_string("hello").unwrap();
            let bytes = packet.into_bytes();
            assert_eq!(
                parse_multi_chat(&bytes).unwrap(),
                MultiChatMessage {
                    chat_type: kind,
                    from: "Mapler".into(),
                    message: "hello".into()
                }
            );
            for end in 0..bytes.len() {
                assert!(parse_multi_chat(&bytes[..end]).is_err());
            }
        }
    }
}

#[cfg(test)]
mod environmental_damage_tests {
    use super::*;

    #[test]
    fn obstacle_damage_uses_environmental_packet_layout() {
        assert_eq!(
            environmental_damage_packet(0x0102_0304, 10),
            vec![48, 0, 4, 3, 2, 1, 253, 0, 10, 0, 0, 0]
        );
    }

    #[test]
    fn post_reduction_opt_in_uses_cosmic_custom_packet_payload() {
        let packet = post_reduction_damage_capability_packet();
        assert_eq!(&packet[..2], &OPCODE_CUSTOM_PACKET.to_le_bytes());
        assert_eq!(&packet[2..], b"COSMIC:DAMAGE:POST_REDUCTION:1");
    }
}

#[cfg(test)]
mod mob_combat_packet_tests {
    use super::*;

    #[test]
    fn scripted_attack_reports_preserve_attack_index_and_touch_layout() {
        let touch = take_damage_packet(123, 456, 9300012, 42, 1);
        let magic = mob_attack_damage_packet(123, 456, 9300012, 42, 1, 2);
        assert_eq!(touch.len(), 21);
        assert_eq!(touch[6], 255);
        assert_eq!(magic[6], 2);
        assert_eq!(&magic[..6], &touch[..6]);
        assert_eq!(&magic[7..], &touch[7..]);
    }

    #[test]
    fn guardian_block_extension_only_appends_version_and_skill() {
        for (skill, id) in [
            (GuardianSkill::Hero, 1_120_005_i32),
            (GuardianSkill::Paladin, 1_220_006_i32),
        ] {
            let normal = take_damage_packet(123, 0, 9_300_012, 42, 1);
            let packet = guardian_block_damage_packet(123, 9_300_012, 42, 1, skill);
            assert_eq!(&packet[..normal.len()], normal.as_slice());
            assert_eq!(&packet[21..25], b"GRD\x01");
            assert_eq!(&packet[25..29], &id.to_le_bytes());
            assert_eq!(packet.len(), 29);
        }
    }

    #[test]
    fn demon_status_packet_preserves_freeze_and_poison() {
        for skill_id in [2_121_003, 2_221_003] {
            let mut packet = PacketWriter::new(OPCODE_APPLY_MOB_STATUS);
            packet.write_i32(42);
            packet.write_bytes(&[0; 8]);
            packet.write_u32(0);
            packet.write_u32(0x100 | 0x200);
            for value in [1, 7] {
                packet.write_i16(value);
                packet.write_i32(skill_id);
                packet.write_i16(-1);
            }
            let bytes = packet.into_bytes();
            let update = parse_mob_status(&bytes).unwrap();
            assert_eq!(
                update
                    .entries
                    .iter()
                    .map(|entry| (entry.flag, entry.value, entry.skill_id))
                    .collect::<Vec<_>>(),
                vec![(0x100, 1, skill_id), (0x200, 7, skill_id)]
            );
            for end in 0..bytes.len() {
                assert!(parse_mob_status(&bytes[..end]).is_err());
            }
        }
    }

    #[test]
    fn mob_status_and_healing_packets_reject_every_truncated_required_field() {
        let mut status = PacketWriter::new(OPCODE_APPLY_MOB_STATUS);
        status.write_i32(42);
        status.write_bytes(&[0; 8]);
        status.write_u32(0);
        status.write_u32(0x4000);
        status.write_i16(150);
        status.write_u16(101);
        status.write_u16(1);
        status.write_i16(-1);
        let bytes = status.into_bytes();
        assert_eq!(parse_mob_status(&bytes).unwrap().entries[0].value, 150);
        for end in 0..bytes.len() {
            assert!(parse_mob_status(&bytes[..end]).is_err());
        }
        let mut heal = PacketWriter::new(OPCODE_DAMAGE_MOB);
        heal.write_i32(42);
        heal.write_u8(0);
        heal.write_i32(-1234);
        let bytes = heal.into_bytes();
        assert_eq!(parse_mob_damage(&bytes).unwrap().damage, -1234);
        for end in 0..bytes.len() {
            assert!(parse_mob_damage(&bytes[..end]).is_err());
        }
    }
}

#[cfg(test)]
mod mob_healing_hp_tests {
    use super::*;
    #[test]
    fn healing_retains_server_hp_and_rejects_partial_hp_pairs() {
        let mut packet = PacketWriter::new(OPCODE_DAMAGE_MOB);
        packet.write_i32(42);
        packet.write_u8(0);
        packet.write_i32(-100);
        let short = packet.into_bytes();
        assert!(parse_mob_damage_with_hp(&short).unwrap().1.is_none());
        let mut bytes = short.clone();
        bytes.extend_from_slice(&750_i32.to_le_bytes());
        bytes.extend_from_slice(&1000_i32.to_le_bytes());
        let (damage, hp) = parse_mob_damage_with_hp(&bytes).unwrap();
        assert_eq!(damage.damage, -100);
        assert_eq!(hp.unwrap().percentage, 75);
        for end in short.len() + 1..bytes.len() {
            assert!(parse_mob_damage_with_hp(&bytes[..end]).is_err());
        }
    }
}

#[cfg(test)]
mod boss_encounter_packet_tests {
    use super::*;
    fn mob_packet(
        controller: bool,
        fake: bool,
        effect: i8,
        parent: Option<i32>,
        buffed: bool,
    ) -> Vec<u8> {
        let mut p = PacketWriter::new(if controller {
            OPCODE_SPAWN_MOB_CONTROLLER
        } else {
            OPCODE_SPAWN_MOB
        });
        if controller {
            p.write_i8(1);
        }
        p.write_i32(42);
        p.write_u8(if fake { 5 } else { 1 });
        p.write_i32(8800000);
        p.write_i64(0);
        p.write_i64(if buffed { 0x0000_4000_0000_4000 } else { 0 });
        if buffed {
            p.write_i16(150);
            p.write_i32(101 | (1 << 16));
            p.write_i16(-1);
        }
        p.write_point_i16(123, 456);
        p.write_u8(4);
        p.write_i16(0);
        p.write_u16(7);
        p.write_i8(effect);
        if let Some(parent) = parent {
            p.write_i32(parent);
        } else if fake {
            p.write_u8(255);
        }
        p.write_i8(0);
        p.write_i32(0);
        p.into_bytes()
    }
    #[test]
    fn boss_hp_packets_keep_full_health_and_colors_and_reject_every_short_packet() {
        let mut p = PacketWriter::new(OPCODE_FIELD_EFFECT);
        p.write_i8(5);
        p.write_i32(8800000);
        p.write_i32(1);
        p.write_i32(66000000);
        p.write_u8(1);
        p.write_u8(5);
        let bytes = p.into_bytes();
        assert_eq!(
            parse_field_effect(&bytes).unwrap(),
            Some(FieldEffect::BossHp {
                template_id: 8800000,
                current: 1,
                maximum: 66000000,
                color: 1,
                background_color: 5
            })
        );
        for end in 0..bytes.len() {
            if end == 2 {
                continue;
            }
            assert!(parse_field_effect(&bytes[..end]).is_err(), "prefix {end}");
        }
    }
    #[test]
    fn fake_zakum_body_and_make_real_packets_preserve_targetability() {
        let bytes = mob_packet(true, true, -2, None, false);
        let MobControllerUpdate::Spawn(fake) = parse_mob_controller(&bytes).unwrap() else {
            panic!("expected spawn")
        };
        assert!(!fake.targetable);
        assert_eq!(fake.control_mode, 0);
        assert_eq!((fake.x, fake.y, fake.foothold), (123, 456, 7));
        for end in 0..bytes.len() {
            if end == 7 {
                continue;
            }
            assert!(parse_mob_controller(&bytes[..end]).is_err(), "prefix {end}");
        }
        let mut real = PacketWriter::new(OPCODE_SPAWN_MOB);
        real.write_i32(42);
        real.write_u8(5);
        real.write_i32(8800000);
        real.write_bytes(&[0; 16]);
        real.write_point_i16(123, 456);
        real.write_u8(4);
        real.write_i16(0);
        real.write_u16(7);
        real.write_i16(-1);
        real.write_i32(0);
        let real = parse_mob_spawn(&real.into_bytes()).unwrap();
        assert!(real.targetable);
        assert!(!real.is_new_spawn);
        assert_eq!(real.team, 0);
    }
    #[test]
    fn linked_revive_packets_retain_parent_and_controller_statuses_stay_aligned() {
        let bytes = mob_packet(false, false, -3, Some(41), false);
        let spawn = parse_mob_spawn(&bytes).unwrap();
        assert_eq!(spawn.parent_object_id, Some(41));
        for end in 0..bytes.len() {
            assert!(parse_mob_spawn(&bytes[..end]).is_err(), "prefix {end}");
        }
        let bytes = mob_packet(true, false, -1, None, true);
        let MobControllerUpdate::Spawn(spawn) = parse_mob_controller(&bytes).unwrap() else {
            panic!("expected spawn")
        };
        assert_eq!(spawn.statuses.len(), 1);
        assert_eq!(spawn.statuses[0].value, 150);
        assert_eq!(spawn.statuses[0].flag, 0x4000);
        assert_eq!((spawn.x, spawn.y, spawn.foothold), (123, 456, 7));
        assert!(spawn.targetable);
    }
}

#[cfg(test)]
mod boss_positive_spawn_effect_tests {
    use super::*;
    #[test]
    fn positive_effects_accept_original_v83_and_cosmic_appearances_and_linked_parents() {
        for kind in 0..3 {
            let mut p = PacketWriter::new(OPCODE_SPAWN_MOB);
            p.write_i32(2);
            p.write_u8(1);
            p.write_i32(8500002);
            p.write_bytes(&[0; 16]);
            p.write_point_i16(120, 340);
            p.write_u8(4);
            p.write_i16(0);
            p.write_u16(9);
            p.write_i8(3);
            match kind {
                0 => p.write_bytes(&[0; 3]),
                1 => {
                    p.write_bytes(&[0; 3]);
                    p.write_i8(-2);
                }
                _ => p.write_i32(1234),
            }
            p.write_i8(1);
            p.write_i32(0);
            let spawn = parse_mob_spawn(&p.into_bytes()).unwrap();
            assert_eq!(spawn.team, 1);
            assert_eq!(spawn.foothold, 9);
            if kind == 2 {
                assert_eq!(spawn.parent_object_id, Some(1234));
            } else {
                assert!(spawn.parent_object_id.is_none());
                assert!(spawn.is_new_spawn);
            }
        }
    }
}

#[cfg(test)]
mod combo_foreign_tests {
    use super::*;

    #[test]
    fn foreign_combo_value_is_bounded_and_keeps_other_values_aligned() {
        let mut packet = PacketWriter::new(OPCODE_GIVE_FOREIGN_BUFF);
        packet.write_i32(42);
        packet.write_i64(0);
        packet.write_i64((1_i64 << 53) | (1_i64 << 54));
        packet.write_i16(4);
        packet.write_i16(99);
        let bytes = packet.into_bytes();
        assert_eq!(parse_foreign_character_buff(&bytes).unwrap().combo, Some(4));
        for length in 0..bytes.len() {
            assert!(parse_foreign_character_buff(&bytes[..length]).is_err());
        }
    }
}

#[cfg(test)]
mod dash_packet_tests {
    use super::*;

    #[test]
    fn parses_pirate_dash_and_rejects_truncation() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&OPCODE_GIVE_BUFF.to_le_bytes());
        bytes.extend_from_slice(&0x0018_0000_0000_0000_u64.to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        for value in [40_i32, 20] {
            bytes.extend_from_slice(&value.to_le_bytes());
            bytes.extend_from_slice(&5_001_005_i32.to_le_bytes());
            bytes.extend_from_slice(&[0; 5]);
            bytes.extend_from_slice(&30_u16.to_le_bytes());
        }
        let update = parse_character_buff_update(&bytes).unwrap();
        assert_eq!(update.entries.len(), 2);
        assert_eq!(update.entries[0].key.flag, 0x0008_0000_0000_0000);
        assert_eq!(update.entries[0].value, 40);
        assert_eq!(update.entries[1].key.flag, 0x0010_0000_0000_0000);
        assert_eq!(update.entries[1].value, 20);
        assert_eq!(update.entries[1].skill_id, 5_001_005);
        assert_eq!(update.entries[1].duration_ms, 30_000);
        for length in 0..bytes.len() {
            assert!(parse_character_buff_update(&bytes[..length]).is_err());
        }
    }
}

#[cfg(test)]
mod first_job_pirate_packet_tests {
    use super::*;

    #[test]
    fn first_job_attacks_encode_expected_v83_target_and_hit_fields() {
        for (skill_id, attack_type, hits) in [
            (5_001_001, AttackType::Close, 1),
            (5_001_002, AttackType::Close, 1),
            (5_001_003, AttackType::Ranged, 2),
        ] {
            let attack = PlayerAttackPacket {
                attack_type,
                hit_count: hits,
                skill_id,
                charge: 0,
                display: 7,
                to_left: true,
                stance: 8,
                speed: 6,
                targets: vec![AttackDamageTarget {
                    object_id: 1234,
                    damage_lines: (0..hits).map(|n| 100 + i32::from(n)).collect(),
                }],
            };
            let bytes = build_player_attack_packet(&attack).unwrap();
            let mut packet = PacketReader::new(&bytes);
            assert_eq!(
                packet.read_u16().unwrap(),
                if attack_type == AttackType::Ranged {
                    OPCODE_RANGED_ATTACK
                } else {
                    OPCODE_CLOSE_ATTACK
                }
            );
            assert_eq!(packet.read_u8().unwrap(), 0);
            assert_eq!(packet.read_u8().unwrap(), 0x10 | hits);
            assert_eq!(packet.read_i32().unwrap(), skill_id);
            packet.skip(8).unwrap();
            assert_eq!(packet.read_u8().unwrap(), 7);
            assert_eq!(packet.read_u8().unwrap(), 1);
            assert_eq!(packet.read_u8().unwrap(), 8);
            assert_eq!(packet.read_u8().unwrap(), 0);
            assert_eq!(packet.read_u8().unwrap(), 6);
            packet
                .skip(if attack_type == AttackType::Ranged {
                    9
                } else {
                    4
                })
                .unwrap();
            assert_eq!(packet.read_i32().unwrap(), 1234);
            packet.skip(14).unwrap();
            for hit in 0..hits {
                assert_eq!(packet.read_i32().unwrap(), 100 + i32::from(hit));
            }
            assert_eq!(packet.read_i32().unwrap(), 0);
            assert!(packet.read_u8().is_err());
        }
    }
}

#[cfg(test)]
mod second_job_pirate_packet_tests {
    use super::*;

    #[test]
    fn second_job_pirate_attacks_keep_target_data_aligned() {
        for (id, attack_type, hits, charged) in [
            (5_101_002, AttackType::Close, 1, false),
            (5_101_003, AttackType::Close, 2, false),
            (5_101_004, AttackType::Close, 1, true),
            (5_201_001, AttackType::Ranged, 1, false),
            (5_201_002, AttackType::Ranged, 1, true),
            (5_201_004, AttackType::Ranged, 1, false),
            (5_201_006, AttackType::Ranged, 1, false),
        ] {
            let bytes = build_player_attack_packet(&PlayerAttackPacket {
                attack_type,
                hit_count: hits,
                skill_id: id,
                charge: 725,
                display: 0,
                to_left: false,
                stance: 1,
                speed: 6,
                targets: vec![AttackDamageTarget {
                    object_id: 42,
                    damage_lines: vec![123; usize::from(hits)],
                }],
            })
            .unwrap();
            let mut packet = PacketReader::new(&bytes);
            assert_eq!(
                packet.read_u16().unwrap(),
                if attack_type == AttackType::Close {
                    OPCODE_CLOSE_ATTACK
                } else {
                    OPCODE_RANGED_ATTACK
                }
            );
            packet.skip(1).unwrap();
            assert_eq!(packet.read_u8().unwrap(), 0x10 | hits);
            assert_eq!(packet.read_i32().unwrap(), id);
            if charged {
                assert_eq!(packet.read_i32().unwrap(), 725);
            }
            packet
                .skip(
                    13 + if attack_type == AttackType::Close {
                        4
                    } else {
                        9
                    },
                )
                .unwrap();
            assert_eq!(packet.read_i32().unwrap(), 42, "skill {id}");
            packet.skip(14).unwrap();
            for _ in 0..hits {
                assert_eq!(packet.read_i32().unwrap(), 123);
            }
            assert_eq!(packet.read_i32().unwrap(), 0);
            assert!(packet.read_u8().is_err());
        }
    }

    #[test]
    fn second_job_pirate_nonattack_skills_use_standard_cast_layout() {
        for id in [5_101_005, 5_101_006, 5_101_007, 5_201_003, 5_201_005] {
            let bytes = crate::use_skill_packet(id, 10, 1234);
            let mut packet = PacketReader::new(&bytes);
            assert_eq!(packet.read_u16().unwrap(), crate::skills::OPCODE_USE_SKILL);
            assert_eq!(packet.read_i32().unwrap(), 1234);
            assert_eq!(packet.read_i32().unwrap(), id);
            assert_eq!(packet.read_u8().unwrap(), 10);
            assert!(packet.read_u8().is_err());
        }
    }
}

#[cfg(test)]
mod third_job_pirate_packet_tests {
    use super::*;

    #[test]
    fn third_job_pirate_attack_packets_match_server_field_order() {
        for (id, attack_type) in [
            (5_111_002, AttackType::Close),
            (5_111_004, AttackType::Close),
            (5_111_006, AttackType::Close),
            (5_211_004, AttackType::Ranged),
            (5_211_005, AttackType::Ranged),
            (5_211_006, AttackType::Ranged),
            (5_210_000, AttackType::Ranged),
        ] {
            let hit_count = if id == 5_210_000 { 3 } else { 1 };
            let bytes = build_player_attack_packet(&PlayerAttackPacket {
                attack_type,
                hit_count,
                skill_id: id,
                charge: 0,
                display: 0,
                to_left: false,
                stance: 1,
                speed: 6,
                targets: vec![AttackDamageTarget {
                    object_id: 42,
                    damage_lines: vec![123; usize::from(hit_count)],
                }],
            })
            .unwrap();
            let mut packet = PacketReader::new(&bytes);
            assert_eq!(
                packet.read_u16().unwrap(),
                if attack_type == AttackType::Close {
                    OPCODE_CLOSE_ATTACK
                } else {
                    OPCODE_RANGED_ATTACK
                }
            );
            packet.skip(1).unwrap();
            assert_eq!(packet.read_u8().unwrap(), 0x10 | hit_count);
            assert_eq!(packet.read_i32().unwrap(), id);
            packet
                .skip(
                    13 + if attack_type == AttackType::Close {
                        4
                    } else {
                        9
                    },
                )
                .unwrap();
            assert_eq!(packet.read_i32().unwrap(), 42, "skill {id}");
            packet.skip(14).unwrap();
            for _ in 0..hit_count {
                assert_eq!(packet.read_i32().unwrap(), 123);
            }
            assert_eq!(packet.read_i32().unwrap(), 0);
            assert!(packet.read_u8().is_err());
        }
    }
}

#[cfg(test)]
mod homing_beacon_packet_tests {
    use super::*;

    #[test]
    fn homing_buff_preserves_full_object_id_and_rejects_short_packets() {
        let mut packet = PacketWriter::new(OPCODE_GIVE_BUFF);
        packet.write_i64(0x0080_0000_0000_0000);
        packet.write_i64(0);
        packet.write_i16(0x5678);
        packet.write_i32(1);
        packet.write_i32(5_211_006);
        packet.write_i32(0);
        packet.write_u8(0);
        packet.write_i32(0x1234_5678);
        packet.write_u8(0);
        packet.write_u8(0);
        packet.write_u8(0);
        let bytes = packet.into_bytes();
        assert_eq!(
            parse_character_buff_update(&bytes).unwrap().homing_target,
            Some(0x1234_5678)
        );
        for end in 0..bytes.len() - 3 {
            assert!(
                parse_character_buff_update(&bytes[..end]).is_err(),
                "truncated at {end}"
            );
        }
    }
}

#[cfg(test)]
mod foreign_morph_packet_tests {
    use super::*;

    #[test]
    fn foreign_transformation_buff_preserves_morph_and_cancel_mask() {
        let mut packet = PacketWriter::new(OPCODE_GIVE_FOREIGN_BUFF);
        packet.write_i32(42);
        packet.write_i64(0);
        packet.write_i64(2);
        packet.write_i16(1100);
        let bytes = packet.into_bytes();
        let update = parse_foreign_character_buff(&bytes).unwrap();
        assert_eq!(update.character_id, 42);
        assert_eq!(update.morph_id, Some(1100));
        for end in 0..bytes.len() {
            assert!(parse_foreign_character_buff(&bytes[..end]).is_err());
        }
        let mut packet = PacketWriter::new(OPCODE_CANCEL_FOREIGN_BUFF);
        packet.write_i32(42);
        packet.write_i64(0);
        packet.write_i64(2);
        assert_eq!(
            parse_foreign_character_buff_cancel(&packet.into_bytes())
                .unwrap()
                .second_mask
                & 2,
            2
        );
    }
}
