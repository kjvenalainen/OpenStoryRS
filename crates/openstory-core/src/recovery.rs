//! Timing and amounts for passive character recovery.

use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct PassiveRecovery {
    hp_elapsed: Duration,
    mp_elapsed: Duration,
    hp_interval: Option<Duration>,
}

pub struct RecoveryConditions {
    pub dead: bool,
    /// None means HP recovery is currently blocked.
    pub hp_interval: Option<Duration>,
    pub level: i32,
    pub mage_mp_skill_level: i32,
    pub warrior_hp_bonus: i32,
    pub mp_skill_bonus: i32,
    pub chair_multiplier: i32,
    pub missing_hp: i32,
    pub missing_mp: i32,
}

impl PassiveRecovery {
    pub fn reset_hp(&mut self) {
        self.hp_elapsed = Duration::ZERO;
        self.hp_interval = None;
    }

    /// Returns amounts to report to the server; the server applies the healing.
    pub fn advance(&mut self, elapsed: Duration, conditions: RecoveryConditions) -> (i16, i16) {
        if conditions.dead {
            self.reset_hp();
            self.mp_elapsed = Duration::ZERO;
            return (0, 0);
        }
        let hp_due = if let Some(interval) = conditions.hp_interval.filter(|v| !v.is_zero()) {
            if self.hp_interval != Some(interval) {
                self.reset_hp();
                self.hp_interval = Some(interval);
            }
            self.hp_elapsed = self.hp_elapsed.saturating_add(elapsed);
            if self.hp_elapsed >= interval {
                self.hp_elapsed = self.hp_elapsed.saturating_sub(interval);
                true
            } else {
                false
            }
        } else {
            self.reset_hp();
            false
        };
        self.mp_elapsed = self.mp_elapsed.saturating_add(elapsed);
        let mp_due = self.mp_elapsed >= INTERVAL;
        if mp_due {
            self.mp_elapsed = self.mp_elapsed.saturating_sub(INTERVAL);
        }
        let multiplier = conditions.chair_multiplier.max(1);
        let hp = if hp_due {
            (10_i32.saturating_add(conditions.warrior_hp_bonus.max(0)))
                .saturating_mul(multiplier)
                .min(conditions.missing_hp.max(0))
                .min(100)
        } else {
            0
        };
        let mp = if mp_due {
            3_i32
                .saturating_add(
                    conditions
                        .level
                        .max(0)
                        .saturating_mul(conditions.mage_mp_skill_level.max(0))
                        / 10,
                )
                .saturating_add(conditions.mp_skill_bonus.max(0))
                .saturating_mul(multiplier)
                .min(conditions.missing_mp.max(0))
                .min(999)
        } else {
            0
        };
        (hp as i16, mp as i16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conditions() -> RecoveryConditions {
        RecoveryConditions {
            dead: false,
            hp_interval: Some(INTERVAL),
            level: 50,
            mage_mp_skill_level: 0,
            warrior_hp_bonus: 0,
            mp_skill_bonus: 0,
            chair_multiplier: 1,
            missing_hp: 1000,
            missing_mp: 1000,
        }
    }

    #[test]
    fn base_recovery_and_independent_inactivity_timer() {
        let mut recovery = PassiveRecovery::default();
        assert_eq!(
            recovery.advance(Duration::from_secs(9), conditions()),
            (0, 0)
        );
        let mut moving = conditions();
        moving.hp_interval = None;
        assert_eq!(recovery.advance(Duration::from_secs(1), moving), (0, 3));
        assert_eq!(
            recovery.advance(Duration::from_secs(9), conditions()),
            (0, 0)
        );
        assert_eq!(
            recovery.advance(Duration::from_secs(1), conditions()),
            (10, 3)
        );
    }

    #[test]
    fn skill_bonuses_and_maxima_are_applied() {
        let mut c = conditions();
        c.warrior_hp_bonus = 50;
        c.mage_mp_skill_level = 16;
        c.mp_skill_bonus = 30;
        assert_eq!(PassiveRecovery::default().advance(INTERVAL, c), (60, 113));
        let mut c = conditions();
        c.chair_multiplier = 3;
        c.warrior_hp_bonus = 50;
        c.missing_hp = 12;
        c.missing_mp = 2;
        assert_eq!(PassiveRecovery::default().advance(INTERVAL, c), (12, 2));
    }

    #[test]
    fn endure_interval_hit_reset_and_death() {
        let mut recovery = PassiveRecovery::default();
        let mut c = conditions();
        c.hp_interval = Some(Duration::from_secs(19));
        assert_eq!(recovery.advance(INTERVAL, c), (0, 3));
        let mut c = conditions();
        c.hp_interval = Some(Duration::from_secs(19));
        assert_eq!(recovery.advance(Duration::from_secs(9), c), (10, 0));
        recovery.reset_hp();
        let mut c = conditions();
        c.dead = true;
        assert_eq!(recovery.advance(INTERVAL, c), (0, 0));
        assert_eq!(recovery.advance(INTERVAL, conditions()), (10, 3));
    }
}
