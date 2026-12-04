//! Server-owned boss health and client-side damage rules, without asset or UI dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossHealth {
    pub template_id: i32,
    pub current: i32,
    pub maximum: i32,
    pub color: u8,
    pub background_color: u8,
}

impl BossHealth {
    pub fn fraction(self) -> f64 {
        if self.maximum <= 0 {
            return 0.0;
        }
        f64::from(self.current.clamp(0, self.maximum)) / f64::from(self.maximum)
    }

    pub fn alive(self) -> bool {
        self.current > 0 && self.maximum > 0
    }
}

/// Deadly attacks drain HP to one. The server still owns MP loss and diseases.
pub fn deadly_attack_damage(current_hp: u16, landed: bool) -> i32 {
    if landed {
        i32::from(current_hp.saturating_sub(1))
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadly_hits_leave_one_hp_without_underflow_and_misses_do_not_drain() {
        assert_eq!(deadly_attack_damage(30000, true), 29999);
        assert_eq!(deadly_attack_damage(1, true), 0);
        assert_eq!(deadly_attack_damage(0, true), 0);
        assert_eq!(deadly_attack_damage(30000, false), 0);
    }
    #[test]
    fn boss_health_keeps_sub_percent_health_and_bounds_server_values() {
        let mut hp = BossHealth {
            template_id: 8800000,
            current: 1,
            maximum: 66000000,
            color: 1,
            background_color: 5,
        };
        assert!(hp.alive());
        assert!(hp.fraction() > 0.0);
        hp.current = i32::MAX;
        assert_eq!(hp.fraction(), 1.0);
        hp.maximum = 0;
        assert!(!hp.alive());
        assert_eq!(hp.fraction(), 0.0);
    }
}

/// Short visual recoil for authored monster tremble attacks; never changes physics.
#[derive(Default)]
pub struct BossScreenShake {
    ticks: u8,
}
impl BossScreenShake {
    pub fn trigger(&mut self) {
        self.ticks = 40;
    }
    pub fn advance(&mut self, updates: u8) {
        self.ticks = self.ticks.saturating_sub(updates);
    }
    pub fn offset(&self) -> (f32, f32) {
        if self.ticks == 0 {
            return (0.0, 0.0);
        }
        let amplitude = 4.0 * f32::from(self.ticks) / 40.0;
        (
            if self.ticks % 4 < 2 {
                amplitude
            } else {
                -amplitude
            },
            if self.ticks % 6 < 3 {
                -amplitude * 0.5
            } else {
                amplitude * 0.5
            },
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeducedInput {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub crouch: bool,
}
/// Forced action values carried by the v83 Seduce disease, independent of physical keys.
pub fn seduced_input(value: i16) -> Option<SeducedInput> {
    if value == 0 {
        return None;
    }
    let mut input = SeducedInput::default();
    match value {
        1 => input.left = true,
        2 => input.right = true,
        3 => input.jump = true,
        4 => input.crouch = true,
        6 => {
            input.left = true;
            input.jump = true;
        }
        7 => {
            input.right = true;
            input.jump = true;
        }
        _ => {}
    }
    Some(input)
}

pub fn is_heros_will(skill: i32) -> bool {
    matches!(
        skill,
        1121011
            | 1221012
            | 1321010
            | 2121008
            | 2221008
            | 2321009
            | 3121009
            | 3221008
            | 4121009
            | 4221008
            | 21121008
            | 22171004
    )
}

#[cfg(test)]
mod forced_input_tests {
    use super::*;
    #[test]
    fn seduce_overrides_input_until_cancelled_and_keeps_actions_distinct() {
        assert!(seduced_input(0).is_none());
        assert_eq!(
            seduced_input(1).unwrap(),
            SeducedInput {
                left: true,
                ..Default::default()
            }
        );
        assert_eq!(
            seduced_input(2).unwrap(),
            SeducedInput {
                right: true,
                ..Default::default()
            }
        );
        assert!(seduced_input(3).unwrap().jump);
        assert!(seduced_input(4).unwrap().crouch);
        let left = seduced_input(6).unwrap();
        assert!(left.left && left.jump && !left.right);
        let right = seduced_input(7).unwrap();
        assert!(right.right && right.jump && !right.left);
        assert!(is_heros_will(1121011));
        assert!(!is_heros_will(1121008));
    }
    #[test]
    fn tremble_is_visual_bounded_and_expires() {
        let mut shake = BossScreenShake::default();
        assert_eq!(shake.offset(), (0.0, 0.0));
        shake.trigger();
        let offset = shake.offset();
        assert!(offset.0.abs() <= 4.0 && offset.1.abs() <= 2.0);
        shake.advance(40);
        assert_eq!(shake.offset(), (0.0, 0.0));
    }
}
