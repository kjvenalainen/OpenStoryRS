//! Learned-skill state and v83 skill packets.

use crate::{PacketError, PacketReader, PacketWriter};

pub const OPCODE_UPDATE_SKILL: u16 = 36;
pub const OPCODE_SPEND_SKILL_POINT: u16 = 90;
pub const OPCODE_USE_SKILL: u16 = 91;
pub const OPCODE_CANCEL_BUFF_REQUEST: u16 = 92;
pub const OPCODE_GRENADE_EFFECT_REQUEST: u16 = 109;
pub const OPCODE_SKILL_EFFECT_REQUEST: u16 = 93;
// A skill entry occupies at least 16 bytes, and an encrypted v83 packet has
// a 16-bit length. GM commands can grant far more than a single job's skills.
const MAX_SKILL_ENTRIES: usize = crate::MAX_ENCRYPTED_PACKET_LENGTH / 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkillEntry {
    pub id: i32,
    pub level: i32,
    pub master_level: i32,
    pub expiration: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillUpdate {
    pub enable_actions: bool,
    pub skills: Vec<SkillEntry>,
}

/// Reads the skillbook section of the initial character-entry packet.
pub(crate) fn parse_initial_skillbook(
    packet: &mut PacketReader<'_>,
) -> Result<Vec<SkillEntry>, PacketError> {
    let count = read_count(packet)?;
    let mut skills = Vec::with_capacity(count);
    for _ in 0..count {
        let id = packet.read_i32()?;
        let level = packet.read_i32()?;
        let expiration = packet.read_i64()?;
        let master_level = if (id % 100_000) / 10_000 == 2 {
            packet.read_i32()?
        } else {
            0
        };
        skills.push(SkillEntry {
            id,
            level,
            master_level,
            expiration,
        });
    }
    Ok(skills)
}

/// Parses the v83 `UPDATE_SKILL` packet, including its optional one-byte suffix.
pub fn parse_skill_update(bytes: &[u8]) -> Result<SkillUpdate, PacketError> {
    let mut packet = PacketReader::new(bytes);
    let opcode = packet.read_u16()?;
    if opcode != OPCODE_UPDATE_SKILL {
        return Err(PacketError::UnexpectedOpcode {
            expected: OPCODE_UPDATE_SKILL,
            actual: opcode,
        });
    }
    let enable_actions = packet.read_bool()?;
    let count = read_count(&mut packet)?;
    let mut skills = Vec::with_capacity(count);
    for _ in 0..count {
        skills.push(SkillEntry {
            id: packet.read_i32()?,
            level: packet.read_i32()?,
            master_level: packet.read_i32()?,
            expiration: packet.read_i64()?,
        });
    }
    if !packet.is_empty() {
        packet.read_u8()?;
    }
    Ok(SkillUpdate {
        enable_actions,
        skills,
    })
}

/// Builds a request to raise a skill by one level using one skill point.
pub fn spend_skill_point_packet(skill_id: i32, client_tick: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_SPEND_SKILL_POINT);
    packet.write_i32(client_tick);
    packet.write_i32(skill_id);
    packet.into_bytes()
}

/// Builds a v83 active-skill use request, including the reserved bytes for
/// the beginner-family skill ending in 1004.
pub fn use_skill_packet(skill_id: i32, level: u8, client_tick: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_USE_SKILL);
    packet.write_i32(client_tick);
    packet.write_i32(skill_id);
    packet.write_u8(level);
    if skill_id % 10_000_000 == 1_004 {
        packet.write_u16(0);
    }
    packet.into_bytes()
}

/// Builds a Monster Magnet skill-use request with bounded target results.
pub fn monster_magnet_packet(
    skill_id: i32,
    level: u8,
    client_tick: i32,
    targets: &[(i32, bool)],
    direction: u8,
) -> Result<Vec<u8>, PacketError> {
    if targets.len() > 15 {
        return Err(PacketError::InvalidAttackCounts {
            targets: targets.len(),
            hits: 0,
        });
    }
    let mut packet = use_skill_packet(skill_id, level, client_tick);
    packet.extend_from_slice(&(targets.len() as i32).to_le_bytes());
    for (object_id, success) in targets {
        packet.extend_from_slice(&object_id.to_le_bytes());
        packet.push(u8::from(*success));
    }
    packet.push(direction);
    Ok(packet)
}

/// Builds a summon cast with its placement position, including any skill-specific
/// reserved bytes expected before the position.
pub fn use_summon_packet(skill_id: i32, level: u8, client_tick: i32, x: i16, y: i16) -> Vec<u8> {
    let mut packet = use_skill_packet(skill_id, level, client_tick);
    packet.extend_from_slice(&x.to_le_bytes());
    packet.extend_from_slice(&y.to_le_bytes());
    packet.push(0);
    packet
}

/// Builds a stationary Puppet summon request with its placement position.
pub fn use_puppet_packet(skill_id: i32, level: u8, client_tick: i32, x: i16, y: i16) -> Vec<u8> {
    use_summon_packet(skill_id, level, client_tick, x, y)
}

/// One monster hit in an owned summon's attack report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummonAttackReportTarget {
    pub object_id: i32,
    pub position: (i16, i16),
    pub delay: i16,
    pub damage: i32,
}

/// Builds the summon attack report expected by the v83 channel server.
/// The server accepts a byte count, but the client protocol supports at most
/// fifteen targets per attack.
pub fn summon_attack_packet(
    object_id: i32,
    client_tick: i32,
    direction: u8,
    summon_position: (i16, i16),
    targets: &[SummonAttackReportTarget],
) -> Result<Vec<u8>, PacketError> {
    if targets.len() > 15 {
        return Err(PacketError::InvalidSummonAttackTargetCount(16));
    }
    let mut packet = PacketWriter::new(0x00b0);
    packet.write_i32(object_id);
    packet.write_i32(client_tick);
    packet.write_u8(direction);
    packet.write_u8(targets.len() as u8);
    let first_position = targets
        .first()
        .map_or(summon_position, |target| target.position);
    packet.write_i16(first_position.0);
    packet.write_i16(first_position.1);
    packet.write_i16(summon_position.0);
    packet.write_i16(summon_position.1);
    for target in targets {
        packet.write_i32(target.object_id);
        packet.write_i32(0);
        packet.write_i32(0);
        packet.write_i16(target.position.0);
        packet.write_i16(target.position.1);
        packet.write_i16(target.position.0);
        packet.write_i16(target.position.1);
        packet.write_i16(target.delay);
        packet.write_i32(target.damage);
    }
    Ok(packet.into_bytes())
}

/// Reports damage to an owned summon from a monster.
pub fn damage_summon_packet(object_id: i32, damage: i32, monster_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(0x00b1);
    packet.write_i32(object_id);
    packet.write_u8(0xff);
    packet.write_i32(damage);
    packet.write_i32(monster_id);
    packet.into_bytes()
}

/// Builds a v83 request to cancel an active skill buff.
pub fn cancel_buff_packet(skill_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_CANCEL_BUFF_REQUEST);
    packet.write_i32(skill_id);
    packet.into_bytes()
}

/// Reports a grenade's landing point so the server can show it to other players.
pub fn grenade_effect_packet(x: i32, y: i32, held_ms: i32, skill_id: i32) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_GRENADE_EFFECT_REQUEST);
    packet.write_i32(x);
    packet.write_i32(y);
    packet.write_i32(held_ms);
    packet.write_i32(skill_id);
    packet.into_bytes()
}

/// Announces a held skill to nearby players through the server.
pub fn skill_effect_packet(
    skill_id: i32,
    level: u8,
    flags: u8,
    speed: u8,
    direction: u8,
) -> Vec<u8> {
    let mut packet = PacketWriter::new(OPCODE_SKILL_EFFECT_REQUEST);
    packet.write_i32(skill_id);
    packet.write_u8(level);
    packet.write_u8(flags);
    packet.write_u8(speed);
    packet.write_u8(direction);
    packet.into_bytes()
}

fn read_count(packet: &mut PacketReader<'_>) -> Result<usize, PacketError> {
    let raw_count = packet.read_i16()?;
    if raw_count < 0 {
        return Err(PacketError::InvalidSkillCount(raw_count));
    }
    let count = raw_count as usize;
    if count > MAX_SKILL_ENTRIES {
        return Err(PacketError::TooManySkillEntries(MAX_SKILL_ENTRIES));
    }
    Ok(count)
}

#[cfg(test)]
mod puppet_tests {
    use super::*;

    #[test]
    fn large_initial_skillbook_keeps_following_packet_data_aligned() {
        let count = 700_i16;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&count.to_le_bytes());
        for i in 0..i32::from(count) {
            let id = if i % 2 == 0 {
                1_120_000 + i
            } else {
                1_110_000 + i
            };
            bytes.extend_from_slice(&id.to_le_bytes());
            bytes.extend_from_slice(&30_i32.to_le_bytes());
            bytes.extend_from_slice(&0_i64.to_le_bytes());
            if (id % 100_000) / 10_000 == 2 {
                bytes.extend_from_slice(&30_i32.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&1234_u16.to_le_bytes());
        let mut reader = PacketReader::new(&bytes);
        let skills = parse_initial_skillbook(&mut reader).unwrap();
        assert_eq!(skills.len(), count as usize);
        assert_eq!(skills[0].master_level, 30);
        assert_eq!(skills[1].master_level, 0);
        assert_eq!(reader.read_u16().unwrap(), 1234);
        assert!(
            parse_initial_skillbook(&mut PacketReader::new(&bytes[..bytes.len() - 10])).is_err()
        );
    }

    #[test]
    fn large_skill_update_and_invalid_counts_are_bounded() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&OPCODE_UPDATE_SKILL.to_le_bytes());
        bytes.push(1);
        bytes.extend_from_slice(&700_i16.to_le_bytes());
        for i in 0..700_i32 {
            bytes.extend_from_slice(&i.to_le_bytes());
            bytes.extend_from_slice(&30_i32.to_le_bytes());
            bytes.extend_from_slice(&30_i32.to_le_bytes());
            bytes.extend_from_slice(&0_i64.to_le_bytes());
        }
        assert_eq!(parse_skill_update(&bytes).unwrap().skills.len(), 700);
        assert!(parse_skill_update(&bytes[..bytes.len() - 1]).is_err());
        for count in [-1_i16, (MAX_SKILL_ENTRIES + 1) as i16] {
            assert!(parse_initial_skillbook(&mut PacketReader::new(&count.to_le_bytes())).is_err());
        }
    }

    #[test]
    fn held_skill_effect_request_contains_server_fields() {
        let bytes = skill_effect_packet(3_221_001, 30, 0, 6, 1);
        let mut packet = PacketReader::new(&bytes);
        assert_eq!(packet.read_u16().unwrap(), OPCODE_SKILL_EFFECT_REQUEST);
        assert_eq!(packet.read_i32().unwrap(), 3_221_001);
        assert_eq!(
            [
                packet.read_u8().unwrap(),
                packet.read_u8().unwrap(),
                packet.read_u8().unwrap(),
                packet.read_u8().unwrap()
            ],
            [30, 0, 6, 1]
        );
        assert!(packet.is_empty());
    }

    #[test]
    fn grenade_effect_reports_landing_charge_and_skill_to_server() {
        let bytes = grenade_effect_packet(-150, 240, 725, 5_201_002);
        let mut packet = PacketReader::new(&bytes);
        assert_eq!(packet.read_u16().unwrap(), OPCODE_GRENADE_EFFECT_REQUEST);
        assert_eq!(packet.read_i32().unwrap(), -150);
        assert_eq!(packet.read_i32().unwrap(), 240);
        assert_eq!(packet.read_i32().unwrap(), 725);
        assert_eq!(packet.read_i32().unwrap(), 5_201_002);
        assert!(packet.is_empty());
    }

    #[test]
    fn summon_attack_report_matches_server_fields_and_limits() {
        let target = SummonAttackReportTarget {
            object_id: 22,
            position: (-30, 40),
            delay: 125,
            damage: 456,
        };
        let bytes = summon_attack_packet(11, 123, 1, (50, -60), &[target]).unwrap();
        let mut reader = PacketReader::new(&bytes);
        assert_eq!(reader.read_u16().unwrap(), 0xb0);
        assert_eq!(reader.read_i32().unwrap(), 11);
        assert_eq!(reader.read_i32().unwrap(), 123);
        assert_eq!(reader.read_u8().unwrap(), 1);
        assert_eq!(reader.read_u8().unwrap(), 1);
        assert_eq!(
            (reader.read_i16().unwrap(), reader.read_i16().unwrap()),
            (-30, 40)
        );
        assert_eq!(
            (reader.read_i16().unwrap(), reader.read_i16().unwrap()),
            (50, -60)
        );
        assert_eq!(reader.read_i32().unwrap(), 22);
        assert_eq!(reader.read_i32().unwrap(), 0);
        assert_eq!(reader.read_i32().unwrap(), 0);
        for _ in 0..2 {
            assert_eq!(
                (reader.read_i16().unwrap(), reader.read_i16().unwrap()),
                (-30, 40)
            );
        }
        assert_eq!(reader.read_i16().unwrap(), 125);
        assert_eq!(reader.read_i32().unwrap(), 456);
        assert!(reader.is_empty());
        assert!(summon_attack_packet(11, 0, 0, (0, 0), &[target; 16]).is_err());
    }

    #[test]
    fn summon_damage_packet_matches_v83_layout() {
        assert_eq!(
            damage_summon_packet(99, 100, 1234),
            vec![0xb1, 0, 99, 0, 0, 0, 0xff, 100, 0, 0, 0, 0xd2, 4, 0, 0]
        );
    }

    #[test]
    fn monster_magnet_packet_contains_target_results_and_direction() {
        let bytes = monster_magnet_packet(1_121_001, 3, 99, &[(12, true), (34, false)], 1).unwrap();
        let mut r = PacketReader::new(&bytes);
        assert_eq!(r.read_u16().unwrap(), OPCODE_USE_SKILL);
        assert_eq!(r.read_i32().unwrap(), 99);
        assert_eq!(r.read_i32().unwrap(), 1_121_001);
        assert_eq!(r.read_u8().unwrap(), 3);
        assert_eq!(r.read_i32().unwrap(), 2);
        assert_eq!((r.read_i32().unwrap(), r.read_bool().unwrap()), (12, true));
        assert_eq!((r.read_i32().unwrap(), r.read_bool().unwrap()), (34, false));
        assert_eq!(r.read_u8().unwrap(), 1);
        assert!(r.is_empty());
        assert!(monster_magnet_packet(1_121_001, 3, 99, &[(1, true); 16], 0).is_err());
    }

    #[test]
    fn summon_cast_includes_reserved_bytes_when_required() {
        for id in [2_311_006, 3_111_005, 5_211_001, 5_211_002, 1_321_007, 1_004] {
            let bytes = use_summon_packet(id, 3, 456, -42, 81);
            let prefix = use_skill_packet(id, 3, 456);
            assert_eq!(&bytes[..prefix.len()], prefix);
            let mut expected = Vec::new();
            expected.extend_from_slice(&(-42_i16).to_le_bytes());
            expected.extend_from_slice(&81_i16.to_le_bytes());
            expected.push(0);
            assert_eq!(&bytes[prefix.len()..], expected);
        }
    }

    #[test]
    fn puppet_cast_contains_position_and_trailing_byte() {
        let bytes = use_puppet_packet(3_111_002, 7, 123, -42, 81);
        let mut expected = use_skill_packet(3_111_002, 7, 123);
        expected.extend_from_slice(&(-42_i16).to_le_bytes());
        expected.extend_from_slice(&81_i16.to_le_bytes());
        expected.push(0);
        assert_eq!(bytes, expected);
    }
}
