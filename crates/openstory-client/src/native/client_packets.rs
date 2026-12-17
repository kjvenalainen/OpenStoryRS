use super::*;

fn inventory_update_touches_slot(
    update: &openstory_protocol::InventoryUpdate,
    inventory_type: openstory_protocol::InventoryType,
    slot: u16,
) -> bool {
    let touches_slot =
        |kind, position: i16| kind == inventory_type && position.unsigned_abs() == slot;
    update
        .modifications
        .iter()
        .any(|modification| match modification {
            openstory_protocol::InventoryModification::Add(item) => {
                item.inventory_type == inventory_type && item.slot == slot
            }
            openstory_protocol::InventoryModification::ChangeCount {
                inventory_type,
                position,
                ..
            }
            | openstory_protocol::InventoryModification::Remove {
                inventory_type,
                position,
            } => touches_slot(*inventory_type, *position),
            openstory_protocol::InventoryModification::Swap {
                inventory_type,
                position,
                other_position,
            } => {
                touches_slot(*inventory_type, *position)
                    || touches_slot(*inventory_type, *other_position)
            }
        })
}

fn inventory_update_touches_equipped(update: &openstory_protocol::InventoryUpdate) -> bool {
    use openstory_protocol::{InventoryModification, InventoryMovement, InventoryType};
    update
        .modifications
        .iter()
        .any(|modification| match modification {
            InventoryModification::Add(item) => item.inventory_type == InventoryType::Equipped,
            InventoryModification::ChangeCount {
                inventory_type,
                position,
                ..
            }
            | InventoryModification::Remove {
                inventory_type,
                position,
            } => *inventory_type == InventoryType::Equipped || *position < 0,
            InventoryModification::Swap {
                inventory_type,
                position,
                ..
            } => match update.movement {
                InventoryMovement::Equip | InventoryMovement::Unequip => true,
                InventoryMovement::Internal => {
                    *inventory_type == InventoryType::Equipped || *position < 0
                }
                InventoryMovement::None => false,
            },
        })
}

#[cfg(test)]
mod equipped_update_tests {
    use super::*;
    use openstory_protocol::{
        InventoryItem, InventoryModification as Modification, InventoryMovement as Movement,
        InventoryType, InventoryUpdate,
    };

    #[test]
    fn equipment_pickup_does_not_refresh_worn_appearance() {
        let update = InventoryUpdate {
            update_tick: false,
            movement: Movement::Internal,
            modifications: vec![Modification::Add(InventoryItem {
                inventory_type: InventoryType::Equip,
                slot: 1,
                ..Default::default()
            })],
        };
        assert!(!inventory_update_touches_equipped(&update));
    }

    #[test]
    fn worn_equipment_changes_refresh_appearance() {
        let mut update = InventoryUpdate {
            update_tick: false,
            movement: Movement::Equip,
            modifications: vec![Modification::Swap {
                inventory_type: InventoryType::Equip,
                position: 1,
                other_position: -5,
            }],
        };
        assert!(inventory_update_touches_equipped(&update));
        update.movement = Movement::Unequip;
        assert!(inventory_update_touches_equipped(&update));
        update.movement = Movement::Internal;
        update.modifications = vec![Modification::Remove {
            inventory_type: InventoryType::Equip,
            position: -5,
        }];
        assert!(inventory_update_touches_equipped(&update));
    }
}

fn inventory_update_touches_move(
    update: &openstory_protocol::InventoryUpdate,
    inventory_type: openstory_protocol::InventoryType,
    source: u16,
    destination: u16,
) -> bool {
    inventory_update_touches_slot(update, inventory_type, source)
        || inventory_update_touches_slot(update, inventory_type, destination)
}

fn inventory_drag_item_matches(
    before: &openstory_protocol::InventoryItem,
    after: &openstory_protocol::InventoryItem,
) -> bool {
    if after.count == 0 {
        return false;
    }
    let mut before = before.clone();
    let mut after = after.clone();
    before.count = 0;
    after.count = 0;
    before == after
}

impl ClientApp {
    pub(super) fn handle_server_packet(&mut self, packet: &[u8]) {
        if packet.len() < 2 {
            eprintln!("OpenStory: ignored packet without an opcode");
            return;
        }
        let opcode = u16::from_le_bytes([packet[0], packet[1]]);
        if matches!(
            opcode,
            openstory_protocol::OPCODE_FAMILY_CHART_RESULT
                | openstory_protocol::OPCODE_FAMILY_INFO
                | openstory_protocol::OPCODE_FAMILY_RESULT
                | openstory_protocol::OPCODE_FAMILY_JOIN_REQUEST
                | openstory_protocol::OPCODE_FAMILY_JOIN_REQUEST_RESULT
                | openstory_protocol::OPCODE_FAMILY_JOIN_ACCEPTED
                | openstory_protocol::OPCODE_FAMILY_PRIVILEGE_LIST
                | openstory_protocol::OPCODE_FAMILY_REP_GAIN
                | openstory_protocol::OPCODE_FAMILY_NOTIFY_LOGIN
                | openstory_protocol::OPCODE_FAMILY_SUMMON_REQUEST
        ) {
            match openstory_protocol::parse_family_packet(packet) {
                Ok(Some(event)) => self.apply_family_event(event),
                Ok(None) => {}
                Err(error) => eprintln!("OpenStoryRS: invalid Family packet: {error}"),
            }
            return;
        }
        match opcode {
            openstory_protocol::OPCODE_RELOG_RESPONSE
            | openstory_protocol::OPCODE_MEMO_RESULT
            | openstory_protocol::OPCODE_SET_GENDER
            | openstory_protocol::OPCODE_SESSION_VALUE
            | openstory_protocol::OPCODE_DATA_CRC_CHECK_FAILED
            | openstory_protocol::OPCODE_ADMIN_RESULT
            | openstory_protocol::OPCODE_GMEVENT_INSTRUCTIONS
            | openstory_protocol::OPCODE_FREDRICK_MESSAGE
            | openstory_protocol::OPCODE_FREDRICK
            | openstory_protocol::OPCODE_PARCEL => {
                match openstory_protocol::parse_misc_server_packet(packet) {
                    Ok(event) => self.apply_misc_server_event(event),
                    Err(error) => eprintln!("OpenStoryRS: invalid legacy server packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_RPS_GAME => {
                match openstory_protocol::parse_rps_game(packet) {
                    Ok(event) => self.apply_rps_game_event(event),
                    Err(error) => eprintln!("OpenStoryRS: invalid RPS_GAME packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_EVENT_INFO => {
                match openstory_protocol::parse_event_info(packet) {
                    Ok(events) => self.apply_event_info(events),
                    Err(error) => eprintln!("OpenStoryRS: invalid EVENT_INFO packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SET_AVATAR_MEGAPHONE => {
                match openstory_protocol::parse_set_avatar_megaphone(packet) {
                    Ok(update) => self.show_avatar_megaphone(update),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid SET_AVATAR_MEGAPHONE packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CLEAR_AVATAR_MEGAPHONE => {
                match openstory_protocol::parse_clear_avatar_megaphone(packet) {
                    Ok(()) => self.clear_avatar_megaphone(),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid CLEAR_AVATAR_MEGAPHONE packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CATCH_MONSTER
            | openstory_protocol::OPCODE_CATCH_MONSTER_WITH_ITEM
            | openstory_protocol::OPCODE_BRIDLE_MOB_CATCH_FAIL => {
                match openstory_protocol::parse_catch_result(packet) {
                    Ok(openstory_protocol::CatchResult::Ordinary { success }) => {
                        let (message, color) = if success {
                            ("You have successfully caught the monster.", [255, 255, 255])
                        } else {
                            ("Failed to catch the monster.", [255, 80, 80])
                        };
                        self.push_chat_line(message.to_owned(), color);
                    }
                    Ok(openstory_protocol::CatchResult::WithItem { success }) => {
                        let (message, color) = if success {
                            ("Monster captured!", [255, 255, 255])
                        } else {
                            ("Failed to capture the monster.", [255, 80, 80])
                        };
                        self.push_chat_line(message.to_owned(), color);
                    }
                    Ok(openstory_protocol::CatchResult::BridleFailure { reason }) => {
                        let message = if reason == 2 {
                            "The monster resisted with an Elemental Rock!"
                        } else {
                            "The monster is too strong to be caught right now."
                        };
                        self.push_chat_line(message.to_owned(), [255, 80, 80]);
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid catch-result packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_WEEK_EVENT_MESSAGE
            | openstory_protocol::OPCODE_BLOCKED_MAP
            | openstory_protocol::OPCODE_BLOCKED_SERVER
            | openstory_protocol::OPCODE_FORCED_MAP_EQUIP
            | openstory_protocol::OPCODE_CONTI_MOVE
            | openstory_protocol::OPCODE_CONTI_STATE
            | openstory_protocol::OPCODE_CLAIM_STATUS_CHANGED
            | openstory_protocol::OPCODE_SUE_CHARACTER_RESULT
            | openstory_protocol::OPCODE_TRADE_MONEY_LIMIT
            | openstory_protocol::OPCODE_VICIOUS_HAMMER
            | openstory_protocol::OPCODE_VEGA_SCROLL
            | openstory_protocol::OPCODE_NEW_YEAR_CARD
            | openstory_protocol::OPCODE_MAPLELIFE_RESULT
            | openstory_protocol::OPCODE_MAPLELIFE_ERROR
            | openstory_protocol::OPCODE_SCRIPT_PROGRESS_MESSAGE
            | openstory_protocol::OPCODE_CANNOT_SPAWN_KITE
            | openstory_protocol::OPCODE_SPAWN_KITE
            | openstory_protocol::OPCODE_REMOVE_KITE
            | openstory_protocol::OPCODE_PING
            | openstory_protocol::OPCODE_CANCEL_NAME_CHANGE
            | openstory_protocol::OPCODE_CANCEL_WORLD_TRANSFER
            | openstory_protocol::OPCODE_INCUBATOR_RESULT
            | openstory_protocol::OPCODE_CS_CHECK_NAME_CHANGE
            | openstory_protocol::OPCODE_CS_NAME_CHANGE_POSSIBLE
            | openstory_protocol::OPCODE_CS_TRANSFER_WORLD
            | openstory_protocol::OPCODE_CS_CASH_GACHAPON_RESULT => {
                match openstory_protocol::parse_server_feedback(packet) {
                    Ok(openstory_protocol::ServerFeedback::WeekEventMessage(mut message)) => {
                        if !message.starts_with("[MapleTip]") {
                            message = format!("[Notice] {message}");
                        }
                        self.push_chat_line(message, [255, 255, 0]);
                    }
                    Ok(openstory_protocol::ServerFeedback::BlockedMap(code)) => {
                        let message = match code {
                            1 => "Equipment limitations prevent entry.",
                            2 => "One-handed weapon required.",
                            3 => "Level requirement not met.",
                            4 => "Skill requirement not met.",
                            5 => "Ground force map.",
                            6 => "Party members only.",
                            7 => "Cash Shop is currently unavailable.",
                            _ => "Cannot enter this map.",
                        };
                        self.push_chat_line(message.to_owned(), [255, 80, 80]);
                    }
                    Ok(openstory_protocol::ServerFeedback::BlockedServer(code)) => {
                        let message = match code {
                            1 => "Cannot change channel right now.",
                            2 => "Cannot access Cash Shop right now.",
                            3 => "Trading shop is unavailable.",
                            4 => "Trading shop user limit reached.",
                            5 => "Level requirement for trading shop not met.",
                            _ => "Action is currently blocked.",
                        };
                        self.push_chat_line(message.to_owned(), [255, 80, 80]);
                    }
                    Ok(openstory_protocol::ServerFeedback::ForcedMapEquip) => self.push_chat_line(
                        "Map equipment restrictions applied.".to_owned(),
                        [255, 255, 255],
                    ),
                    Ok(openstory_protocol::ServerFeedback::ContiMove(Some(4))) => {
                        self.push_chat_line("The ship has departed.".to_owned(), [255, 255, 0])
                    }
                    Ok(openstory_protocol::ServerFeedback::ContiMove(Some(5))) => self
                        .push_chat_line(
                            "The ship has arrived at its destination.".to_owned(),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::ServerFeedback::ContiMove(_)) => {}
                    Ok(openstory_protocol::ServerFeedback::ContiState(state)) => {
                        if let Some(state) = state {
                            let state = match state {
                                0 => "Waiting".to_owned(),
                                1 => "In Transit".to_owned(),
                                2 => "Arrived".to_owned(),
                                value => format!("Unknown ({value})"),
                            };
                            self.push_chat_line(format!("[Ship] Status: {state}"), [255, 255, 0]);
                        }
                    }
                    Ok(openstory_protocol::ServerFeedback::ClaimStatusChanged(_)) => {}
                    Ok(openstory_protocol::ServerFeedback::SueCharacterResult(Some(mode))) => {
                        let message = match mode {
                            0 => "You have successfully reported the user.",
                            1 => "Unable to locate the user.",
                            2 => "You may only report users 10 times a day.",
                            3 => "You have been reported to the GMs by a user.",
                            _ => "Your report request did not go through.",
                        };
                        self.show_server_notice_popup(message);
                    }
                    Ok(openstory_protocol::ServerFeedback::SueCharacterResult(None)) => {}
                    Ok(openstory_protocol::ServerFeedback::TradeMoneyLimit) => self.push_chat_line(
                        "Characters under level 15 have a meso limit on trades.".to_owned(),
                        [255, 80, 80],
                    ),
                    Ok(openstory_protocol::ServerFeedback::ViciousHammerUsed(count)) => self
                        .push_chat_line(
                            format!("[ViciousHammer] Used {count} times."),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::ServerFeedback::ViciousHammerComplete) => self
                        .push_chat_line(
                            "[ViciousHammer] Hammering complete!".to_owned(),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::ServerFeedback::ViciousHammerOther(_)) => {}
                    Ok(openstory_protocol::ServerFeedback::VegaScroll(operation)) => self
                        .push_chat_line(
                            format!("[VegaScroll] Result (op={operation})"),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::ServerFeedback::NewYearCard(mode)) => self
                        .push_chat_line(
                            format!("[NewYearCard] Card update (mode={mode})"),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::ServerFeedback::MapleLifeResult(2)) => self
                        .push_chat_line(
                            "[MapleLife] That name cannot be used.".to_owned(),
                            [255, 80, 80],
                        ),
                    Ok(openstory_protocol::ServerFeedback::MapleLifeResult(_)) => {}
                    Ok(openstory_protocol::ServerFeedback::MapleLifeError(code)) => {
                        self.push_chat_line(format!("[MapleLife] Error {code}."), [255, 80, 80])
                    }
                    Ok(openstory_protocol::ServerFeedback::ScriptProgressMessage(Some(text))) => {
                        self.show_status_message(text, [255, 255, 255]);
                    }
                    Ok(openstory_protocol::ServerFeedback::ScriptProgressMessage(None)) => {}
                    Ok(openstory_protocol::ServerFeedback::CannotSpawnKite) => self
                        .show_status_message("Cannot place a kite here.".to_owned(), [255, 0, 0]),
                    Ok(openstory_protocol::ServerFeedback::KiteSpawn { name, message }) => {
                        self.push_chat_line(format!("[Kite] {name}: {message}"), [255, 255, 0])
                    }
                    Ok(openstory_protocol::ServerFeedback::KiteRemoved) => self.push_chat_line(
                        "[Kite] A kite has been removed.".to_owned(),
                        [255, 255, 0],
                    ),
                    Ok(openstory_protocol::ServerFeedback::Ping) => self.respond_to_server_ping(),
                    Ok(openstory_protocol::ServerFeedback::CancelResult(Some(response))) => {
                        let label = match response.kind {
                            openstory_protocol::CancelRequestKind::NameChange => "Name Change",
                            openstory_protocol::CancelRequestKind::WorldTransfer => {
                                "World Transfer"
                            }
                        };
                        let message = if response.success {
                            format!("[{label}] Your request was cancelled.")
                        } else if let Some(reason) = response.reason.filter(|reason| *reason != 0) {
                            format!("[{label}] The cancellation failed (reason {reason}).")
                        } else {
                            format!("[{label}] The cancellation failed.")
                        };
                        self.push_chat_line(
                            message,
                            if response.success {
                                [255, 255, 0]
                            } else {
                                [255, 0, 0]
                            },
                        );
                    }
                    Ok(openstory_protocol::ServerFeedback::CancelResult(None)) => {}
                    Ok(openstory_protocol::ServerFeedback::IncubatorFinished) => self
                        .push_chat_line(
                            "[Incubator] The incubator finished.".to_owned(),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::ServerFeedback::CashShop(
                        openstory_protocol::CashShopFeedback::NameAvailability { name, in_use },
                    )) => self.show_status_message(
                        if in_use {
                            format!("Name '{name}' is already in use.")
                        } else {
                            format!("Name '{name}' is available!")
                        },
                        if in_use { [255, 0, 0] } else { [255, 255, 255] },
                    ),
                    Ok(openstory_protocol::ServerFeedback::CashShop(
                        openstory_protocol::CashShopFeedback::NameChangePossible(error),
                    )) => {
                        let (message, color) = match error {
                            0 => ("Name change is available.".to_owned(), [255, 255, 255]),
                            1 => (
                                "A name change has already been submitted.".to_owned(),
                                [255, 0, 0],
                            ),
                            2 => (
                                "Must wait at least one month between name changes.".to_owned(),
                                [255, 0, 0],
                            ),
                            3 => (
                                "Cannot change name due to a recent ban.".to_owned(),
                                [255, 0, 0],
                            ),
                            _ => ("Name change is not available.".to_owned(), [255, 0, 0]),
                        };
                        self.show_status_message(message, color);
                    }
                    Ok(openstory_protocol::ServerFeedback::CashShop(
                        openstory_protocol::CashShopFeedback::WorldTransfer { error, worlds },
                    )) => {
                        if let Some(worlds) = worlds {
                            self.push_chat_line(
                                format!("[CashShop] Available worlds: {}", worlds.join(", ")),
                                [255, 255, 0],
                            );
                        } else if error != 0 {
                            self.show_status_message(
                                format!("World transfer failed (error={error})."),
                                [255, 0, 0],
                            );
                        }
                    }
                    Ok(openstory_protocol::ServerFeedback::CashShop(
                        openstory_protocol::CashShopFeedback::GachaponFailed,
                    )) => {
                        self.show_status_message("Gachapon failed to open.".to_owned(), [255, 0, 0])
                    }
                    Ok(openstory_protocol::ServerFeedback::CashShop(
                        openstory_protocol::CashShopFeedback::GachaponOpened { remaining },
                    )) => self.push_chat_line(
                        format!("[Gachapon] Opened! Remaining: {remaining}"),
                        [255, 255, 0],
                    ),
                    Ok(openstory_protocol::ServerFeedback::CashShop(
                        openstory_protocol::CashShopFeedback::GachaponOther(_),
                    )) => {}
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid server-feedback packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_PLAYER_HINT
            | openstory_protocol::OPCODE_BROADCAST_MSG
            | openstory_protocol::OPCODE_OX_QUIZ
            | openstory_protocol::OPCODE_SNOWBALL_STATE
            | openstory_protocol::OPCODE_HIT_SNOWBALL
            | openstory_protocol::OPCODE_SNOWBALL_MESSAGE
            | openstory_protocol::OPCODE_COCONUT_HIT
            | openstory_protocol::OPCODE_COCONUT_SCORE
            | openstory_protocol::OPCODE_ARIANT_ARENA_SHOW_RESULT
            | openstory_protocol::OPCODE_ARIANT_ARENA_USER_SCORE
            | openstory_protocol::OPCODE_PYRAMID_GAUGE
            | openstory_protocol::OPCODE_PYRAMID_SCORE
            | openstory_protocol::OPCODE_DOJO_WARP_UP
            | openstory_protocol::OPCODE_TOURNAMENT
            | openstory_protocol::OPCODE_TOURNAMENT_MATCH_TABLE
            | openstory_protocol::OPCODE_TOURNAMENT_SET_PRIZE
            | openstory_protocol::OPCODE_TOURNAMENT_UEW => {
                match openstory_protocol::parse_event_notification(packet) {
                    Ok(openstory_protocol::EventNotification::PlayerHint(message)) => {
                        self.push_chat_line(message, [255, 255, 0]);
                    }
                    Ok(openstory_protocol::EventNotification::BroadcastMessage {
                        kind: _,
                        message,
                    }) => self.push_chat_line(message, [255, 255, 0]),
                    Ok(openstory_protocol::EventNotification::OxQuiz {
                        asking: true,
                        set,
                        question,
                    }) => self.push_chat_line(
                        format!("[OX Quiz] Question {set}-{question}: Move to O or X!"),
                        [255, 255, 0],
                    ),
                    Ok(openstory_protocol::EventNotification::OxQuiz { asking: false, .. }) => {}
                    Ok(openstory_protocol::EventNotification::SnowballState {
                        team_one_hp,
                        team_two_hp,
                    }) if team_one_hp >= 0 => self.push_chat_line(
                        format!("[Snowball] Team 1 HP: {team_one_hp} | Team 2 HP: {team_two_hp}"),
                        [255, 255, 0],
                    ),
                    Ok(openstory_protocol::EventNotification::SnowballState { .. }) => {}
                    Ok(openstory_protocol::EventNotification::SnowballHit { damage }) => self
                        .push_chat_line(format!("[Snowball] Hit! Damage: {damage}"), [255, 255, 0]),
                    Ok(openstory_protocol::EventNotification::SnowballMessage {
                        team,
                        code: _,
                    }) => {
                        self.push_chat_line(
                            format!("[Snowball] Team {team} event update!"),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::EventNotification::CoconutHit { id, kind }) => self
                        .push_chat_line(
                            format!("[Coconut] Hit id={id} type={kind}"),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::EventNotification::CoconutScore {
                        team_one,
                        team_two,
                    }) => self.push_chat_line(
                        format!("[Coconut] Score: Team 1 = {team_one} | Team 2 = {team_two}"),
                        [255, 255, 0],
                    ),
                    Ok(openstory_protocol::EventNotification::AriantResult) => {
                        self.push_chat_line("[Ariant] Match results!".to_owned(), [255, 255, 0])
                    }
                    Ok(openstory_protocol::EventNotification::AriantScores(scores)) => {
                        let scores = scores
                            .into_iter()
                            .map(|(name, score)| format!("{name}: {score}"))
                            .collect::<Vec<_>>()
                            .join(", ");
                        self.push_chat_line(
                            format!("[Ariant Arena] Scores: {scores}"),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::EventNotification::PyramidGauge(gauge)) => {
                        self.push_chat_line(format!("[Pyramid] Gauge: {gauge}"), [255, 255, 0])
                    }
                    Ok(openstory_protocol::EventNotification::PyramidScore { rank, exp }) => {
                        let rank = match rank {
                            0 => "S",
                            1 => "A",
                            2 => "B",
                            3 => "C",
                            4 => "D",
                            _ => "?",
                        };
                        self.push_chat_line(
                            format!("[Pyramid] Rank {rank} - EXP: {exp}"),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::EventNotification::DojoWarpUp) => self
                        .push_chat_line("[Dojo] Warping to next floor!".to_owned(), [255, 255, 0]),
                    Ok(openstory_protocol::EventNotification::Tournament { state, sub_state }) => {
                        self.push_chat_line(
                            format!("[Tournament] State update: {state}/{sub_state}"),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::EventNotification::TournamentMatchTable) => self
                        .push_chat_line(
                            "[Tournament] Match table received.".to_owned(),
                            [255, 255, 0],
                        ),
                    Ok(openstory_protocol::EventNotification::TournamentPrize {
                        has_prize: true,
                    }) => self
                        .push_chat_line("[Tournament] Prize items set.".to_owned(), [255, 255, 0]),
                    Ok(openstory_protocol::EventNotification::TournamentPrize {
                        has_prize: false,
                    }) => {}
                    Ok(openstory_protocol::EventNotification::TournamentUew(state)) => self
                        .push_chat_line(format!("[Tournament] UEW state: {state}"), [255, 255, 0]),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid event notification packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_MONSTER_CARNIVAL_START
            | openstory_protocol::OPCODE_MONSTER_CARNIVAL_CP
            | openstory_protocol::OPCODE_MONSTER_CARNIVAL_PARTY_CP
            | openstory_protocol::OPCODE_MONSTER_CARNIVAL_SUMMON
            | openstory_protocol::OPCODE_MONSTER_CARNIVAL_MESSAGE
            | openstory_protocol::OPCODE_MONSTER_CARNIVAL_DIED => {
                match openstory_protocol::parse_monster_carnival(packet) {
                    Ok(event) => self.apply_monster_carnival_event(event),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid Monster Carnival packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CLOCK => match openstory_protocol::parse_clock(packet) {
                Ok(update) => self.apply_clock_update(update),
                Err(error) => eprintln!("OpenStoryRS: invalid CLOCK packet: {error}"),
            },
            openstory_protocol::OPCODE_SERVER_MESSAGE => {
                match openstory_protocol::parse_server_message(packet) {
                    Ok(message) => self.apply_server_message(message),
                    Err(error) => eprintln!("OpenStoryRS: invalid SERVER_MESSAGE packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_FAKE_GM_NOTICE => {
                match openstory_protocol::parse_fake_gm_notice(packet) {
                    Ok(message) => self.show_server_notice_popup(&message),
                    Err(error) => eprintln!("OpenStoryRS: invalid FAKE_GM_NOTICE packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SCROLL_RESULT => {
                match openstory_protocol::parse_scroll_result(packet) {
                    Ok(result) => self.apply_scroll_result(result),
                    Err(error) => eprintln!("OpenStoryRS: invalid SCROLL_RESULT packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_MAKER_RESULT => {
                match openstory_protocol::parse_maker_result(packet) {
                    Ok(openstory_protocol::MakerResult::Craft { failed: true, .. }) => {
                        self.push_chat_line("Item creation failed.".to_owned(), [255, 80, 80]);
                    }
                    Ok(openstory_protocol::MakerResult::Craft {
                        failed: false,
                        item: Some((item_id, count)),
                    }) => {
                        let name =
                            item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                        self.push_chat_line(format!("Created: {name} x{count}"), [255, 255, 255]);
                    }
                    Ok(openstory_protocol::MakerResult::Craft { .. }) => {}
                    Ok(openstory_protocol::MakerResult::Crystal {
                        gained_item_id,
                        consumed_item_id,
                    }) => {
                        let gained = item_name(
                            gained_item_id,
                            &self.string_archive,
                            &mut self.item_name_cache,
                        );
                        let consumed = item_name(
                            consumed_item_id,
                            &self.string_archive,
                            &mut self.item_name_cache,
                        );
                        self.push_chat_line(
                            format!("Created: {gained} (used {consumed})"),
                            [255, 255, 255],
                        );
                    }
                    Ok(openstory_protocol::MakerResult::Disassembly { item_id, gained }) => {
                        let item =
                            item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                        let gained = gained
                            .into_iter()
                            .map(|(id, count)| {
                                let name =
                                    item_name(id, &self.string_archive, &mut self.item_name_cache);
                                format!("{name} x{count}")
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let gained = if gained.is_empty() {
                            "nothing".to_owned()
                        } else {
                            gained
                        };
                        self.push_chat_line(
                            format!("Disassembled {item}: {gained}"),
                            [255, 255, 255],
                        );
                    }
                    Ok(openstory_protocol::MakerResult::Unsupported { result: _, mode: _ }) => {}
                    Err(error) => eprintln!("OpenStoryRS: invalid MAKER_RESULT packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_STOP_CLOCK => {
                match openstory_protocol::parse_stop_clock(packet) {
                    Ok(()) => self.apply_clock_update(openstory_protocol::ClockUpdate::Clear),
                    Err(error) => eprintln!("OpenStoryRS: invalid STOP_CLOCK packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_MESSENGER => {
                match openstory_protocol::parse_messenger(packet) {
                    Ok(event) => self.apply_messenger_event(event),
                    Err(error) => eprintln!("OpenStoryRS: invalid Messenger packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_OPEN_UI => match openstory_protocol::parse_open_ui(packet) {
                Ok(request) => self.handle_open_ui_request(request),
                Err(error) => eprintln!("OpenStoryRS: invalid OPEN_UI packet: {error}"),
            },
            openstory_protocol::OPCODE_LOCK_UI | openstory_protocol::OPCODE_DISABLE_UI => {
                match openstory_protocol::parse_ui_disabled(packet) {
                    Ok(disabled) => {
                        self.server_ui_disabled = disabled;
                        if disabled {
                            self.inventory_drag_source = None;
                            self.settings_dragging = None;
                            self.messenger_drag_offset = None;
                            self.npc_dialogue_scroll_dragging = None;
                        }
                        if let Some(window) = self.window.as_ref() {
                            window.request_redraw();
                        }
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid UI lock packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_GUIDE | openstory_protocol::OPCODE_TALK_GUIDE => {
                match openstory_protocol::parse_guide_packet(packet) {
                    Ok(Some(event)) => self.apply_guide_event(event),
                    Ok(None) => {}
                    Err(error) => eprintln!("OpenStoryRS: invalid Maple Guide packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_KEYMAP => match openstory_protocol::parse_keymap(packet) {
                Ok(keymap) => {
                    self.server_keymap = Some(keymap.bindings);
                    self.key_config_actions_dirty = true;
                    self.refresh_key_config_texture();
                    self.refresh_quickslots_texture();
                }
                Err(error) => eprintln!("OpenStoryRS: invalid KEYMAP packet: {error}"),
            },
            openstory_protocol::OPCODE_SKILL_MACROS => {
                match openstory_protocol::parse_skill_macros(packet) {
                    Ok(server_macros) => {
                        let mut macros = vec![
                            openstory_protocol::SkillMacro::default();
                            openstory_protocol::SKILL_MACRO_COUNT
                        ];
                        for (index, macro_entry) in server_macros.into_iter().enumerate() {
                            macros[index] = macro_entry;
                        }
                        self.skill_macros = macros;
                        self.refresh_skill_macro_texture();
                        self.key_config_actions_dirty = true;
                        self.refresh_key_config_texture();
                        self.refresh_quickslots_texture();
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid skill-macro packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_QUICKSLOT_INIT => {
                match openstory_protocol::parse_quickslot_init(packet) {
                    Ok(init) => {
                        if let Some(keys) = init.keys
                            && !self.quickslot_keys_customized
                        {
                            self.quickslot_keys = keys;
                            self.refresh_key_config_texture();
                        }
                        self.refresh_key_config_texture();
                        self.refresh_quickslots_texture();
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid QUICKSLOT_INIT packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SEND_TV => match openstory_protocol::parse_send_tv(packet) {
                Ok(broadcast) => self.start_maple_tv_broadcast(broadcast),
                Err(error) => eprintln!("OpenStoryRS: invalid SEND_TV packet: {error}"),
            },
            openstory_protocol::OPCODE_REMOVE_TV => {
                match openstory_protocol::parse_remove_tv(packet) {
                    Ok(()) => self.stop_maple_tv_broadcast(),
                    Err(error) => eprintln!("OpenStoryRS: invalid REMOVE_TV packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_ENABLE_TV => {
                if let Err(error) = openstory_protocol::parse_enable_tv(packet) {
                    eprintln!("OpenStoryRS: invalid ENABLE_TV packet: {error}");
                }
            }
            openstory_protocol::OPCODE_GATHER_RESULT | openstory_protocol::OPCODE_SORT_RESULT => {}
            openstory_protocol::OPCODE_CHAT_RECEIVED => {
                match openstory_protocol::parse_chat_received(packet) {
                    Ok(chat) => {
                        let message = self.unfurl_chat_mob_references(&chat.message);
                        let name = self
                            .active_character
                            .as_ref()
                            .filter(|character| character.id == chat.character_id)
                            .map(|character| character.stats.name.clone())
                            .or_else(|| {
                                self.map_scene
                                    .as_ref()?
                                    .remote_players
                                    .get(&chat.character_id)
                                    .map(|character| character.name.clone())
                            })
                            .unwrap_or_else(|| format!("Character {}", chat.character_id));
                        self.show_character_speech(chat.character_id, &message);
                        self.push_chat_line(
                            format!("{name}: {message}"),
                            public_chat_color(chat.chat_type, chat.gm),
                        );
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid public chat packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_MULTI_CHAT_RECEIVED => {
                match openstory_protocol::parse_multi_chat(packet) {
                    Ok(chat) => {
                        let allowed = match chat.chat_type {
                            0 => self.social_settings.allow_friend_chat,
                            2 => self.social_settings.allow_guild_chat,
                            3 => self.social_settings.allow_alliance_chat,
                            _ => true,
                        };
                        if !allowed {
                            return;
                        }
                        let (prefix, color) = match chat.chat_type {
                            0 => ("[Buddy]", [255, 180, 90]),
                            1 => ("[Party]", [255, 160, 215]),
                            2 => ("[Guild]", [135, 230, 150]),
                            3 => ("[Alliance]", [185, 240, 170]),
                            _ => ("[Chat]", [238, 232, 214]),
                        };
                        self.push_chat_line(
                            format!("{prefix} {}: {}", chat.from, chat.message),
                            color,
                        );
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid group chat packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_WHISPER_RECEIVED => {
                match openstory_protocol::parse_whisper(packet) {
                    Ok(Some(openstory_protocol::WhisperMessage::Incoming {
                        from,
                        channel: _,
                        from_admin,
                        message,
                    })) => {
                        if !self.social_settings.allow_whisper {
                            return;
                        }
                        let color = if from_admin {
                            [255, 255, 255]
                        } else {
                            [255, 160, 215]
                        };
                        self.push_chat_line(format!("{from} <Whisper>: {message}"), color);
                        self.append_whisper_line(&from, format!("{from}: {message}"), color);
                    }
                    Ok(Some(openstory_protocol::WhisperMessage::FindResult { name, result })) => {
                        let line = match result {
                            -1 => format!("{name} is not online."),
                            0 => format!("{name} is in this channel but on a different map."),
                            channel => format!("{name} is on Channel {channel}."),
                        };
                        self.push_chat_line(line, [255, 222, 112]);
                    }
                    Ok(Some(openstory_protocol::WhisperMessage::DeliveryResult {
                        name,
                        result: 0,
                    })) => {
                        let notice = format!("The user {name} is not logged in.");
                        self.push_chat_line(notice.clone(), [255, 105, 105]);
                        self.append_whisper_line(
                            &name,
                            format!("[Notice] {notice}"),
                            [255, 105, 105],
                        );
                    }
                    Ok(Some(openstory_protocol::WhisperMessage::DeliveryResult { .. }))
                    | Ok(None) => {}
                    Err(error) => eprintln!("OpenStoryRS: invalid whisper packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_PARTY_OPERATION => {
                match openstory_protocol::parse_party_operation(packet) {
                    Ok(Some(event)) => self.apply_party_event(event),
                    Ok(None) => {}
                    Err(error) => eprintln!("OpenStoryRS: invalid party operation: {error}"),
                }
            }
            openstory_protocol::OPCODE_BUDDY_LIST => {
                match openstory_protocol::parse_buddy_list(packet) {
                    Ok(Some(event)) => self.apply_buddy_event(event),
                    Ok(None) => {}
                    Err(error) => eprintln!("OpenStoryRS: invalid buddy-list packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_GUILD_OPERATION => {
                match openstory_protocol::parse_guild_operation(packet) {
                    Ok(Some(event)) => self.apply_guild_event(event),
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid guild operation packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_ALLIANCE_OPERATION => {
                match openstory_protocol::parse_alliance_operation(packet) {
                    Ok(Some(event)) => self.apply_alliance_event(event),
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid alliance operation packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_GUILD_BBS_PACKET => {
                match openstory_protocol::parse_guild_bbs_packet(packet) {
                    Ok(event) => self.apply_guild_bbs_event(event),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid guild BBS packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_UPDATE_PARTY_MEMBER_HP => {
                match openstory_protocol::parse_party_member_hp(packet) {
                    Ok(update) => {
                        if let Some(party) = self.party_state.as_mut()
                            && let Some(member) = party
                                .members
                                .iter_mut()
                                .find(|member| member.character_id == update.character_id)
                        {
                            member.hp = Some((update.hp.max(0), update.max_hp.max(0)));
                            self.refresh_party_texture();
                        }
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid party HP update: {error}"),
                }
            }
            openstory_protocol::OPCODE_SHOW_STATUS_INFO => {
                match openstory_protocol::parse_status_info_update(packet) {
                    Ok(Some(openstory_protocol::StatusInfoUpdate::Item { item_id, quantity })) => {
                        let name =
                            item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                        let sign = if quantity < 0 { "-" } else { "+" };
                        self.show_item_status_message(
                            format!("Gained an item: {name} ({sign}{})", quantity.unsigned_abs()),
                            [255, 255, 255],
                            item_id,
                        );
                    }
                    Ok(Some(openstory_protocol::StatusInfoUpdate::Meso { gain })) => {
                        let sign = if gain < 0 { "-" } else { "+" };
                        self.show_status_message(
                            format!("You have gained mesos ({sign}{})", gain.unsigned_abs()),
                            [255, 255, 255],
                        );
                    }
                    Ok(Some(openstory_protocol::StatusInfoUpdate::Experience {
                        white,
                        gain,
                        in_chat,
                        bonus,
                        wedding_bonus,
                        party_bonus_rate: _,
                        party_bonus,
                        equip_bonus,
                        internet_cafe_bonus,
                        rainbow_week_bonus,
                    })) => {
                        let total_bonus = i64::from(bonus)
                            + i64::from(wedding_bonus)
                            + i64::from(party_bonus)
                            + i64::from(equip_bonus)
                            + i64::from(internet_cafe_bonus)
                            + i64::from(rainbow_week_bonus);
                        let total_gain = i64::from(gain) + total_bonus;
                        self.remember_experience_gain(gain, total_bonus);
                        let sign = if total_gain < 0 { "-" } else { "+" };
                        if in_chat {
                            self.push_chat_line(
                                format!("Gained experience: {sign}{}", total_gain.unsigned_abs()),
                                [128, 190, 255],
                            );
                        }
                        self.show_status_message(
                            format!(
                                "You have gained experience ({sign}{})",
                                total_gain.unsigned_abs()
                            ),
                            if white {
                                [255, 255, 255]
                            } else {
                                [255, 220, 44]
                            },
                        );
                        if total_bonus > 0 {
                            self.show_status_message(
                                format!("+ Bonus EXP (+{total_bonus})"),
                                [255, 220, 44],
                            );
                        }
                    }
                    Ok(Some(openstory_protocol::StatusInfoUpdate::InfoText(text))) => {
                        self.show_status_message(text, [255, 220, 44]);
                    }
                    Ok(None) => match openstory_protocol::parse_quest_status_update(packet) {
                        Ok(Some(update)) => self.apply_quest_update(update),
                        Ok(None) => {}
                        Err(error) => {
                            eprintln!("OpenStory: invalid quest status update: {error}")
                        }
                    },
                    Err(error) => eprintln!("OpenStory: invalid status info update: {error}"),
                }
            }
            openstory_protocol::OPCODE_QUEST_CLEAR => {
                match openstory_protocol::parse_quest_clear(packet) {
                    Ok(quest_id) => {
                        if let Some(name) = quest_info_text(&self.quest_archive, quest_id, "name") {
                            eprintln!("OpenStoryRS: quest completed: {name}");
                        }
                        self.show_quest_clear_effect();
                        if self.show_quest_log {
                            self.refresh_quest_log_texture();
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid quest completion notification: {error}");
                    }
                }
            }
            openstory_protocol::OPCODE_UPDATE_QUEST_INFO => {
                match openstory_protocol::parse_quest_timer_update(packet) {
                    Ok(Some(update)) => self.handle_quest_timer_update(update),
                    Ok(None) => match openstory_protocol::parse_quest_action_failure(packet) {
                        Ok(Some(failure)) => {
                            let message = match failure {
                                openstory_protocol::QuestActionFailure::RequirementsNotMet {
                                    quest_id,
                                } => quest_info_text(&self.quest_archive, quest_id, "name")
                                    .map_or_else(
                                        || {
                                            "[Quest] You don't meet the requirements for this quest."
                                                .to_owned()
                                        },
                                        |name| {
                                            format!(
                                                "[Quest] You don't meet the requirements for '{name}'."
                                            )
                                        },
                                    ),
                                openstory_protocol::QuestActionFailure::NotEnoughMesos => {
                                    "[Quest] You don't have enough mesos.".to_owned()
                                }
                                openstory_protocol::QuestActionFailure::ItemEquipped => {
                                    "[Quest] Item is currently worn by character.".to_owned()
                                }
                                openstory_protocol::QuestActionFailure::MissingRequiredItem => {
                                    "[Quest] You don't have the required item.".to_owned()
                                }
                            };
                            self.push_chat_line(message, [255, 105, 105]);
                        }
                        Ok(None) => match openstory_protocol::parse_expired_quest(packet) {
                            Ok(Some(id)) => {
                                self.apply_quest_update(
                                    openstory_protocol::QuestUpdate::Forfeited { id },
                                );
                            }
                            Ok(None) => {}
                            Err(error) => {
                                eprintln!("OpenStory: invalid quest info update: {error}")
                            }
                        },
                        Err(error) => {
                            eprintln!("OpenStory: invalid quest info update: {error}")
                        }
                    },
                    Err(error) => eprintln!("OpenStory: invalid quest info update: {error}"),
                }
            }
            openstory_protocol::OPCODE_SET_CASH_SHOP => self.handle_cash_shop_packet(packet),
            openstory_protocol::OPCODE_SET_MTS => {
                match openstory_protocol::parse_mts_open(packet) {
                    Ok(snapshot) => self.apply_mts_open_snapshot(snapshot),
                    Err(error) => eprintln!("OpenStoryRS: invalid SET_ITC packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_MTS_CASH => {
                match openstory_protocol::parse_mts_cash(packet) {
                    Ok(balances) => self.mts_balances = Some(balances),
                    Err(error) => eprintln!("OpenStoryRS: invalid MTS balance packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_MTS_OPERATION => {
                match openstory_protocol::parse_mts_operation(packet) {
                    Ok(event) => self.apply_mts_event(event),
                    Err(error) => eprintln!("OpenStoryRS: invalid MTS operation packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_BOT_INVENTORY => {
                match openstory_protocol::parse_bot_inventory(packet) {
                    Ok(event) => self.apply_bot_inventory_event(event),
                    Err(error) => eprintln!("OpenStoryRS: invalid bot inventory packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_CASH_SHOP_OPERATION => {
                self.handle_cash_shop_operation(packet)
            }
            openstory_protocol::OPCODE_QUERY_CASH_RESULT => self.handle_cash_balances(packet),
            openstory_protocol::OPCODE_SHOP_SCANNER_RESULT => self.handle_owl_search_packet(packet),
            openstory_protocol::OPCODE_SHOP_LINK_RESULT => self.handle_owl_link_packet(packet),
            openstory_protocol::OPCODE_ENTRUSTED_SHOP_CHECK_RESULT => {
                self.handle_hired_merchant_check_packet(packet)
            }
            openstory_protocol::OPCODE_PLAYER_INTERACTION_RESULT => {
                self.handle_hired_merchant_room_packet(packet)
            }
            openstory_protocol::OPCODE_DELETE_CHARACTER_RESULT => {
                match openstory_protocol::parse_delete_character_result(packet) {
                    Ok(result)
                        if self
                            .character_creation
                            .as_ref()
                            .is_some_and(|creation| creation.awaiting_create) =>
                    {
                        self.fail_character_creation(&format!(
                            "Character creation failed ({}). Review choices and retry.",
                            result.state
                        ));
                    }
                    Ok(result) if result.state == 0 => {
                        if let Some(characters) = self.character_list.as_mut() {
                            characters
                                .characters
                                .retain(|character| character.id != result.character_id);
                        }
                        self.refresh_character_scene();
                    }
                    Ok(result) if result.state == 20 => {
                        self.begin_pic_entry_for(
                            result.character_id,
                            PicEntryStep::Verify,
                            PicPurpose::DeleteCharacter,
                        );
                        if let Some(entry) = self.pic_entry.as_mut() {
                            entry.notice = Some("Incorrect PIC; try again".to_owned());
                        }
                        self.refresh_pic_dialog_texture();
                    }
                    Ok(result) => {
                        let message = match result.state {
                            6 => "Trouble logging into the game; try again later.".to_owned(),
                            9 => "The server could not delete this character.".to_owned(),
                            10 => {
                                "Too many requests; wait a moment before trying again.".to_owned()
                            }
                            18 => "Birthday verification failed.".to_owned(),
                            22 => "A guild master cannot be deleted.".to_owned(),
                            24 => {
                                "A character with a pending wedding cannot be deleted.".to_owned()
                            }
                            26 => "A character with a pending world transfer cannot be deleted."
                                .to_owned(),
                            29 => "A character who still belongs to a family cannot be deleted."
                                .to_owned(),
                            state => format!("Deletion failed (server state {state})."),
                        };
                        self.show_delete_notice(result.character_id, message);
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid character deletion response: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CHECK_PIC_RESULT => {
                match openstory_protocol::parse_pic_result(packet) {
                    Ok(result) if result.reason == 0 => {
                        if let Some(character_id) =
                            self.active_character.as_ref().map(|character| character.id)
                        {
                            self.begin_pic_entry(character_id, PicEntryStep::Verify);
                            if let Some(entry) = self.pic_entry.as_mut() {
                                entry.notice = Some("Incorrect PIC; try again".to_owned());
                            }
                            self.refresh_pic_dialog_texture();
                        } else {
                            eprintln!("OpenStory: server rejected PIC without an active character");
                        }
                    }
                    Ok(result) => eprintln!("OpenStory: PIC response reason {}", result.reason),
                    Err(error) => eprintln!("OpenStory: invalid PIC response: {error}"),
                }
            }
            openstory_protocol::OPCODE_LOGIN_RESULT => {
                match openstory_protocol::parse_login_result(packet) {
                    Ok(openstory_protocol::LoginResult::Accepted(account)) => {
                        eprintln!("OpenStory: account login accepted");
                        self.accept_tos_pending = false;
                        if self.pending_relog_to_character_select && account.gender != 10 {
                            self.pending_relog_to_character_select = false;
                            self.relog_retry = None;
                            self.request_characters();
                        } else if account.gender != 10 {
                            self.worlds.clear();
                            if let Some(session) = self.session.as_ref() {
                                if let Err(error) =
                                    session.send_packet(openstory_protocol::request_world_list())
                                {
                                    eprintln!("OpenStory: could not request worlds: {error}");
                                }
                            }
                        }
                    }
                    Ok(openstory_protocol::LoginResult::Rejected { reason }) => {
                        eprintln!("OpenStory: login rejected (reason {reason})");
                        if reason == 7 && self.pending_relog_to_character_select {
                            let attempts = self.relog_retry.map_or(0, |(_, attempts)| attempts);
                            if attempts < 10 {
                                self.relog_retry = Some((
                                    Instant::now() + Duration::from_millis(500),
                                    attempts + 1,
                                ));
                                return;
                            }
                        }
                        self.pending_relog_to_character_select = false;
                        self.relog_retry = None;
                        if reason == 23 {
                            self.accept_tos_pending = true;
                            self.show_server_notice_popup(
                                "Server Terms of Service required. Review them first. Click OK or Enter to accept; Escape cancels.",
                            );
                        } else {
                            self.accept_tos_pending = false;
                            self.show_server_notice_popup(&format!(
                                "Login was rejected by the server (code {reason}). Check your account details and server status."
                            ));
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid login response: {error}"),
                }
            }
            openstory_protocol::OPCODE_SERVERLIST_RESULT => {
                match openstory_protocol::parse_server_list(packet) {
                    Ok(batch) => {
                        for world in &batch.worlds {
                            eprintln!(
                                "OpenStory: world {} [{}] has {} channels",
                                world.name,
                                world.id,
                                world.channels.len()
                            );
                        }
                        let complete = batch.complete;
                        self.worlds.extend(batch.worlds);
                        if complete {
                            let worlds = std::mem::take(&mut self.worlds);
                            self.show_world_selection(worlds);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid world list: {error}"),
                }
            }
            openstory_protocol::OPCODE_LAST_CONNECTED_WORLD => {
                match openstory_protocol::parse_last_connected_world(packet) {
                    Ok(world_id) if (0..=i32::from(u8::MAX)).contains(&world_id) => {
                        let world_id = world_id as u8;
                        self.preferred_world = Some(world_id);
                        if self
                            .worlds
                            .iter()
                            .any(|world| world.id == world_id && !world.channels.is_empty())
                        {
                            self.select_world(world_id);
                        }
                    }
                    Ok(_) => self.preferred_world = None,
                    Err(error) => {
                        eprintln!("OpenStory: invalid last-connected-world packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_RECOMMENDED_WORLDS => {
                if let Err(error) = openstory_protocol::parse_recommended_worlds(packet) {
                    eprintln!("OpenStory: invalid recommended-world packet: {error}");
                }
            }
            openstory_protocol::OPCODE_CHARACTER_INFO => {
                match openstory_protocol::parse_character_info(packet) {
                    Ok(info) => self.handle_character_info(info),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid character-info response: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SET_TAMING_MOB_INFO => {
                match openstory_protocol::parse_taming_mob_info(packet) {
                    Ok(update) => self.apply_taming_mob_info(update),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid mount progression update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_FAME_RESPONSE => {
                match openstory_protocol::parse_fame_response(packet) {
                    Ok(response) => self.handle_fame_response(response),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid fame response: {error}");
                        if let Some(ui) = self.character_info.as_mut() {
                            ui.fame_pending = false;
                        }
                        self.push_chat_line(
                            "[Fame] The server returned an invalid response.".to_owned(),
                            [255, 105, 105],
                        );
                        if self.character_info.is_some() {
                            self.refresh_character_info_texture();
                        }
                    }
                }
            }
            openstory_protocol::OPCODE_SKILL_LEARN_ITEM_RESULT => {
                match openstory_protocol::parse_skill_learn_item_result(packet) {
                    Ok(result) => self.handle_skill_learn_item_result(result),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid skill-book result: {error}");
                        self.push_chat_line(
                            "[Skill Book] The server returned an invalid result.".to_owned(),
                            [255, 105, 105],
                        );
                    }
                }
            }
            openstory_protocol::OPCODE_MONSTER_BOOK_SET_CARD => {
                match openstory_protocol::parse_monster_book_set_card(packet) {
                    Ok(update) => {
                        self.monster_book
                            .add_card(update.card_item_id, update.card_level as i8);
                        if self.monster_book.open {
                            self.refresh_monster_book_texture();
                            if let Some(window) = self.window.as_ref() {
                                window.request_redraw();
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid Monster Book card update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_MONSTER_BOOK_SET_COVER => {
                match openstory_protocol::parse_monster_book_set_cover(packet) {
                    Ok(update) => {
                        self.monster_book.set_cover(update.card_item_id);
                        if self.monster_book.open {
                            self.refresh_monster_book_texture();
                            if let Some(window) = self.window.as_ref() {
                                window.request_redraw();
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid Monster Book cover update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CHARLIST_RESULT => {
                match openstory_protocol::parse_character_list(packet) {
                    Ok(characters) => {
                        eprintln!(
                            "OpenStory: received {} character(s) for channel {} ({} slots, PIC state {})",
                            characters.characters.len(),
                            characters.channel_id,
                            characters.slots,
                            characters.pic_state
                        );
                        for character in &characters.characters {
                            eprintln!(
                                "  {} (id {}, level {}, job {}, map {})",
                                character.stats.name,
                                character.id,
                                character.stats.level,
                                character.stats.job,
                                character.stats.map_id
                            );
                            if std::env::var_os("OPENSTORY_DEBUG_CHARACTER_LOOK").is_some() {
                                eprintln!(
                                    "    look equips={:?}, masked_equips={:?}, weapon_sticker_id={}",
                                    character.look.equips,
                                    character.look.masked_equips,
                                    character.look.weapon_sticker_id
                                );
                            }
                        }
                        self.show_character_selection(characters);
                    }
                    Err(error) => eprintln!("OpenStory: invalid character list: {error}"),
                }
            }
            openstory_protocol::OPCODE_AFTER_LOGIN_ERROR => {
                match openstory_protocol::parse_after_login_error(packet) {
                    Ok(reason) => {
                        eprintln!("OpenStory: server refused character entry (reason {reason})");
                        self.show_character_selection_failure(&format!(
                            "The server refused character entry (code {reason}). Check account status and channel availability, then try again."
                        ));
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid character-entry rejection: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CHARACTER_NAME_RESULT => {
                self.handle_character_name_result(packet);
            }
            openstory_protocol::OPCODE_CREATE_CHARACTER_RESULT => {
                self.handle_created_character(packet);
            }
            openstory_protocol::OPCODE_SERVER_IP => {
                match openstory_protocol::parse_server_redirect(packet) {
                    Ok(redirect) => {
                        let address = format!("{}:{}", redirect.address, redirect.port);
                        let login_packet = openstory_protocol::player_login(redirect.character_id);
                        self.post_reduction_damage_opt_in_sent = false;
                        if let Some(session) = self.session.as_ref() {
                            if let Err(error) = session.reconnect(address, login_packet) {
                                eprintln!("OpenStory: could not reconnect to channel: {error}");
                                self.show_character_selection_failure(
                                    "Could not connect to the selected channel. Click Start to retry.",
                                );
                            }
                        } else {
                            self.show_character_selection_failure(
                                "The login connection closed before channel entry. Click Start to retry.",
                            );
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid channel redirect: {error}");
                        self.show_character_selection_failure(
                            "The server returned an invalid channel address. Click Start to retry.",
                        );
                    }
                }
            }
            openstory_protocol::OPCODE_CHANNEL_TRANSFER => {
                match openstory_protocol::parse_channel_transfer(packet) {
                    Ok(transfer) => {
                        let Some(character_id) =
                            self.active_character.as_ref().map(|character| character.id)
                        else {
                            eprintln!(
                                "OpenStoryRS: received a channel transfer without an active character"
                            );
                            return;
                        };
                        let address = format!("{}:{}", transfer.address, transfer.port);
                        let login_packet = openstory_protocol::player_login(character_id);
                        self.post_reduction_damage_opt_in_sent = false;
                        if let Some(session) = self.session.as_ref() {
                            match session.reconnect(address, login_packet) {
                                Ok(()) => {
                                    self.channel_connected = false;
                                    eprintln!("OpenStoryRS: reconnecting to the selected channel");
                                }
                                Err(error) => {
                                    self.channel_connected = false;
                                    eprintln!(
                                        "OpenStoryRS: could not reconnect to selected channel: {error}"
                                    );
                                }
                            }
                        } else {
                            self.channel_connected = false;
                            eprintln!("OpenStoryRS: channel transfer arrived without a session");
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid channel transfer packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SERVERSTATUS_RESULT => {
                match openstory_protocol::parse_server_status(packet) {
                    Ok(status) => eprintln!("OpenStory: server status {status:?}"),
                    Err(error) => eprintln!("OpenStory: invalid server status: {error}"),
                }
            }
            openstory_protocol::OPCODE_CHARACTER_STAT_UPDATE => {
                let current_job = self
                    .active_character
                    .as_ref()
                    .map_or(0, |character| character.stats.job);
                match openstory_protocol::parse_character_stat_update(packet, current_job) {
                    Ok(update) => self.apply_character_stat_update(update),
                    Err(error) => {
                        eprintln!("OpenStory: invalid character stat update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_FORCED_STAT_SET => {
                match openstory_protocol::parse_forced_stat_set(packet) {
                    Ok(update) => self.apply_forced_stat_set(update),
                    Err(error) => eprintln!("OpenStoryRS: invalid forced-stat packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_RECALCULATE_STATS => {
                self.recalculate_forced_stats();
            }
            openstory_protocol::OPCODE_GIVE_BUFF => {
                match openstory_protocol::parse_character_buff_update(packet) {
                    Ok(update) => self.apply_character_buffs(update),
                    Err(error) => {
                        eprintln!("OpenStory: invalid character buff update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CANCEL_BUFF => {
                match openstory_protocol::parse_character_buff_cancel(packet) {
                    Ok(update) => self.cancel_character_buffs(update),
                    Err(error) => {
                        eprintln!("OpenStory: invalid character buff cancellation: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_GIVE_FOREIGN_BUFF => {
                match openstory_protocol::parse_foreign_mob_disease_effect(packet) {
                    Ok(Some(effect)) => self.show_mob_disease_effect(
                        Some(effect.character_id),
                        effect.skill_type,
                        effect.skill_level,
                    ),
                    Ok(None) => match openstory_protocol::parse_foreign_character_buff(packet) {
                        Ok(update) => self.apply_remote_foreign_buff(update),
                        Err(error) => {
                            eprintln!("OpenStoryRS: invalid foreign buff update: {error}")
                        }
                    },
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid foreign mob disease effect: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CANCEL_FOREIGN_BUFF => {
                match openstory_protocol::parse_foreign_character_buff_cancel(packet) {
                    Ok(update) => self.cancel_remote_foreign_buff(update),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid foreign buff cancellation: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_UPDATE_SKILL => {
                match openstory_protocol::parse_skill_update(packet) {
                    Ok(update) => {
                        for skill in update.skills {
                            self.skills.insert(skill.id, skill);
                        }
                        self.key_config_actions_dirty = true;
                        self.refresh_key_config_texture();
                        self.refresh_skill_book_entries();
                        self.refresh_skill_book_texture();
                    }
                    Err(error) => eprintln!("OpenStory: invalid skill update: {error}"),
                }
            }
            openstory_protocol::OPCODE_MODIFY_INVENTORY => {
                match openstory_protocol::parse_inventory_update(packet) {
                    Ok(update) => {
                        let equipped_items_touched = inventory_update_touches_equipped(&update);
                        self.key_config_actions_dirty = true;
                        let inventory_drag_touched = self.inventory_drag_source.is_some_and(
                            |(inventory_type, source, _)| {
                                inventory_update_touches_slot(&update, inventory_type, source)
                            },
                        );
                        let inventory_drag_item_before =
                            self.inventory_drag_source
                                .and_then(|(inventory_type, source, _)| {
                                    self.inventory
                                        .as_ref()?
                                        .items
                                        .iter()
                                        .find(|item| {
                                            item.inventory_type == inventory_type
                                                && item.slot == source
                                        })
                                        .cloned()
                                });
                        let inventory_snapshot_present = self.inventory.is_some();
                        if inventory_snapshot_present {
                            self.prepare_inventory_sell_marks_for_update(&update);
                        }
                        if self.inventory_pending_move.is_some_and(
                            |(inventory_type, source, destination, _)| {
                                inventory_update_touches_move(
                                    &update,
                                    inventory_type,
                                    source,
                                    destination,
                                )
                            },
                        ) {
                            self.inventory_pending_move = None;
                        }
                        let mut refresh_inventory_drag_icon = false;
                        if let Some(inventory) = self.inventory.as_mut() {
                            inventory.apply(update);
                            if inventory_drag_touched {
                                let dragged_item_remains = self.inventory_drag_source.is_some_and(
                                    |(inventory_type, source, _)| {
                                        let Some(before) = inventory_drag_item_before.as_ref()
                                        else {
                                            return false;
                                        };
                                        inventory
                                            .items
                                            .iter()
                                            .find(|item| {
                                                item.inventory_type == inventory_type
                                                    && item.slot == source
                                            })
                                            .is_some_and(|after| {
                                                inventory_drag_item_matches(before, after)
                                            })
                                    },
                                );
                                if dragged_item_remains {
                                    refresh_inventory_drag_icon = true;
                                } else {
                                    self.inventory_drag_source = None;
                                    self.inventory_drag_texture = None;
                                }
                            }
                            if !self.pending_storage_restores.is_empty() {
                                self.resolve_pending_storage_restores();
                            }
                            self.equipped_look_refresh_pending |= equipped_items_touched;
                            self.inventory_ui_refresh_pending = true;
                        } else {
                            eprintln!("OpenStory: received inventory update before field entry");
                        }
                        if refresh_inventory_drag_icon {
                            self.inventory_drag_refresh_pending = true;
                        }
                        if inventory_snapshot_present {
                            self.reconcile_inventory_sell_marks();
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid inventory update: {error}"),
                }
            }
            openstory_protocol::OPCODE_INVENTORY_GROW => {
                match openstory_protocol::parse_inventory_capacity_update(packet) {
                    Ok(update) => {
                        self.inventory_pending_move = None;
                        if let Some(inventory) = self.inventory.as_mut() {
                            inventory
                                .set_slot_capacity(update.inventory_type, update.slot_capacity);
                            let maximum_row = inventory_slot_max(inventory, self.inventory_tab)
                                .div_ceil(INVENTORY_SLOT_COLUMNS as u16)
                                .saturating_sub(INVENTORY_SLOT_ROWS as u16);
                            self.inventory_scroll_row = self.inventory_scroll_row.min(maximum_row);
                            self.update_inventory_hover();
                            self.refresh_inventory_texture();
                            self.push_chat_line(
                                format!(
                                    "Your inventory has been expanded to {} slots.",
                                    update.slot_capacity
                                ),
                                [255, 255, 0],
                            );
                        } else {
                            eprintln!("OpenStoryRS: received INVENTORY_GROW before field entry");
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid INVENTORY_GROW packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SET_EXTRA_PENDANT_SLOT => {
                match openstory_protocol::parse_extra_pendant_slot(packet) {
                    Ok(enabled) => {
                        self.extra_pendant_slot = enabled;
                        let message = if self.extra_pendant_slot {
                            "Extra pendant slot has been activated."
                        } else {
                            "Extra pendant slot has been deactivated."
                        };
                        self.push_chat_line(message.to_owned(), [255, 255, 255]);
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid SET_EXTRA_PENDANT_SLOT packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_STORAGE => {
                match openstory_protocol::parse_storage_response(packet) {
                    Ok(event) => self.apply_storage_event(event),
                    Err(error) => eprintln!("OpenStoryRS: invalid storage packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SET_FIELD => {
                match openstory_protocol::parse_set_field(packet) {
                    Ok(openstory_protocol::SetField::MapChange(change)) => {
                        self.scriptable_npc_ids.clear();
                        self.npc_shop = None;
                        self.npc_shop_texture = None;
                        self.storage = None;
                        self.storage_texture = None;
                        if let Some(character) = self.active_character.as_mut() {
                            character.stats.map_id = change.map_id;
                            character.stats.portal = change.portal;
                        }
                        self.show_map_scene(change.map_id, change.portal)
                    }
                    Ok(openstory_protocol::SetField::CharacterEntry {
                        character_id,
                        mut stats,
                        inventory,
                        skills,
                        cooldowns,
                        quest_log,
                        teleport_rock,
                        monster_book,
                    }) => {
                        self.active_buffs = CharacterBuffs::default();
                        self.show_combo_orbs(None, 0);
                        self.retain_active_disease_visuals();
                        self.scriptable_npc_ids.clear();
                        self.marked_inventory_items.clear();
                        self.npc_shop = None;
                        self.npc_shop_texture = None;
                        self.storage = None;
                        self.storage_texture = None;
                        self.character_selection_status = None;
                        if let Some(initial_inventory) = inventory.as_ref() {
                            stats.meso = i32::try_from(initial_inventory.meso).ok();
                        }
                        self.inventory = inventory;
                        self.inventory_pending_move = None;
                        self.teleport_rock_locations = teleport_rock.unwrap_or_default();
                        self.key_config_actions_dirty = true;
                        self.inventory_texture = None;
                        self.skills = skills.into_iter().map(|skill| (skill.id, skill)).collect();
                        self.skill_cooldowns.clear();
                        for cooldown in cooldowns {
                            self.apply_skill_cooldown(cooldown.skill_id, cooldown.duration_seconds);
                        }
                        self.monster_book.card_updates.clear();
                        self.monster_book.set_cover(0);
                        self.monster_book.clear_selected_card();
                        if let Some(snapshot) = monster_book {
                            self.monster_book.set_cover(snapshot.cover_item_id);
                            for (card_id, level) in snapshot.cards {
                                self.monster_book.add_card(card_id, level);
                            }
                        }
                        self.monster_book.texture = None;
                        if self.monster_book.open {
                            self.refresh_monster_book_texture();
                        }
                        if let Some(quest_log) = quest_log {
                            self.quest_log = quest_log;
                            self.restore_quest_acquisition_order(character_id);
                        } else {
                            self.quest_log = openstory_protocol::QuestLog::default();
                            self.quest_order_character_id = None;
                            self.quest_acquisition_order.clear();
                        }
                        self.reset_quest_helper_tracking();
                        self.quest_log_tab = QuestLogTab::Active;
                        self.quest_log_selected = 0;
                        self.quest_log_scroll = 0;
                        self.quest_detail_scroll = 0;
                        self.quest_reward_selected = 0;
                        self.quest_forfeit_confirmation = None;
                        self.show_status = false;
                        self.status_auto_confirmation = false;
                        self.status_waiting_for_stats = false;
                        self.skill_book_entries.clear();
                        self.skill_book_texture = None;
                        self.active_character = self.character_list.as_ref().and_then(|list| {
                            list.characters
                                .iter()
                                .find(|character| character.id == character_id)
                                .cloned()
                                .map(|mut character| {
                                    character.stats = stats.clone();
                                    character
                                })
                        });
                        self.refresh_map_hud();
                        eprintln!(
                            "OpenStory: entered field as character {character_id} at map {} portal {}",
                            stats.map_id, stats.portal
                        );
                        self.update_equipped_look_data();
                        self.map_entry_refresh_pending = true;
                        self.map_entry_refresh_step = 0;
                        self.show_map_scene(stats.map_id, stats.portal);
                    }
                    Err(error) => eprintln!("OpenStory: invalid SET_FIELD packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_CHARACTER => {
                match openstory_protocol::parse_remote_character_spawn(packet) {
                    Ok(character) => self.add_remote_character(character),
                    Err(error) => eprintln!("OpenStory: invalid character spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_CHARACTER => {
                match openstory_protocol::parse_remote_character_remove(packet) {
                    Ok(id) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.remote_players.remove(&id);
                            scene.pets.retain(|(owner_id, _), _| *owner_id != id);
                        }
                        self.pet_speech_textures
                            .retain(|(owner_id, _), _| *owner_id != id);
                        self.remote_chalkboard_textures.remove(&id);
                    }
                    Err(error) => eprintln!("OpenStory: invalid character removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_PET_RECEIVED => {
                match openstory_protocol::parse_pet_spawn(packet) {
                    Ok(openstory_protocol::PetSpawnEvent::Spawn(spawn)) => {
                        let local = self
                            .active_character
                            .as_ref()
                            .is_some_and(|character| character.id == spawn.character_id);
                        self.spawn_pet(spawn);
                        if local {
                            self.refresh_equipment_pet_slots();
                        }
                    }
                    Ok(openstory_protocol::PetSpawnEvent::Remove {
                        character_id, slot, ..
                    }) => {
                        self.remove_pet(character_id, slot);
                        if self
                            .active_character
                            .as_ref()
                            .is_some_and(|character| character.id == character_id)
                        {
                            self.refresh_equipment_pet_slots();
                        }
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid pet spawn update: {error}"),
                }
            }
            openstory_protocol::OPCODE_MOVE_PET => {
                match openstory_protocol::parse_pet_movement(packet) {
                    Ok(movement) => self.move_pet(movement),
                    Err(error) => eprintln!("OpenStoryRS: invalid pet movement: {error}"),
                }
            }
            openstory_protocol::OPCODE_PET_CHAT_RECEIVED => {
                match openstory_protocol::parse_pet_chat(packet) {
                    Ok(update) => self.show_pet_speech(update),
                    Err(error) => eprintln!("OpenStoryRS: invalid pet chat update: {error}"),
                }
            }
            openstory_protocol::OPCODE_PET_NAME_CHANGE => {
                match openstory_protocol::parse_pet_name_change(packet) {
                    Ok(update) => {
                        self.update_pet_name(update.character_id, &update.name);
                        self.push_chat_line(
                            format!("[Pet] Name changed to: {}", update.name),
                            [255, 255, 0],
                        );
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid pet-name change packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_PET_COMMAND_RECEIVED => {
                match openstory_protocol::parse_pet_command(packet) {
                    Ok(update) => self.handle_pet_command(update),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid pet command update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_PET_EXCEPTION_LIST => {
                match openstory_protocol::parse_pet_exception_list(packet) {
                    Ok(update) => self.push_chat_line(
                        format!(
                            "[Pet] Exception list updated: {} items excluded.",
                            update.count
                        ),
                        [255, 255, 0],
                    ),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid pet exception-list packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_LEFT_KNOCK_BACK => {
                match openstory_protocol::parse_left_knockback(packet) {
                    Ok(()) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.apply_local_player_knockback(-4.0, 0.0);
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid left-knockback packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_NOTIFY_LEVEL_UP
            | openstory_protocol::OPCODE_NOTIFY_JOB_CHANGE
            | openstory_protocol::OPCODE_SPOUSE_CHAT
            | openstory_protocol::OPCODE_MARRIAGE_REQUEST
            | openstory_protocol::OPCODE_MARRIAGE_RESULT
            | openstory_protocol::OPCODE_WEDDING_GIFT_RESULT
            | openstory_protocol::OPCODE_NOTIFY_MARRIED_PARTNER
            | openstory_protocol::OPCODE_NOTIFY_MARRIAGE
            | openstory_protocol::OPCODE_WEDDING_PROGRESS
            | openstory_protocol::OPCODE_WEDDING_CEREMONY_END => {
                match openstory_protocol::parse_social_notification(packet) {
                    Ok(openstory_protocol::SocialNotification::LevelUp { guild, level, name }) => {
                        let group = if guild { "Guild" } else { "Family" };
                        self.push_chat_line(
                            format!("[{group}] {name} has reached level {level}!"),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::SocialNotification::JobChange { guild, name }) => {
                        let group = if guild { "Guild" } else { "Family" };
                        self.push_chat_line(
                            format!("[{group}] {name} has made a job advancement!"),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::SocialNotification::SpouseChat {
                        spouse,
                        name,
                        text,
                    }) => {
                        let group = if spouse { "Spouse" } else { "Fiance" };
                        self.push_chat_line(
                            format!("[{group}] {}: {text}", name.unwrap_or_default()),
                            [255, 0, 0],
                        );
                    }
                    Ok(openstory_protocol::SocialNotification::MarriageRequest {
                        wishlist,
                        name,
                    }) => {
                        let message = if wishlist {
                            "Wishlist prompt received.".to_owned()
                        } else {
                            format!("{} has sent you a proposal!", name.unwrap_or_default())
                        };
                        self.push_chat_line(format!("[Marriage] {message}"), [255, 255, 0]);
                    }
                    Ok(openstory_protocol::SocialNotification::MarriageResult { code }) => {
                        let message = match code {
                            11 => "Marriage ceremony completed!".to_owned(),
                            15 => "You have received a wedding invitation!".to_owned(),
                            36 => "You are now engaged!".to_owned(),
                            _ => format!("Marriage update (code: {code})"),
                        };
                        self.push_chat_line(format!("[Marriage] {message}"), [255, 255, 0]);
                    }
                    Ok(openstory_protocol::SocialNotification::WeddingGiftResult { code }) => {
                        let message = if code == 0x0A {
                            "Gift sent successfully!".to_owned()
                        } else {
                            format!("Gift result: {code}")
                        };
                        self.push_chat_line(format!("[Wedding] {message}"), [255, 255, 0]);
                    }
                    Ok(openstory_protocol::SocialNotification::MarriedPartnerMoved) => {
                        self.push_chat_line(
                            "[Marriage] Your partner has moved to another map.".to_owned(),
                            [255, 255, 0],
                        );
                    }
                    Ok(openstory_protocol::SocialNotification::MarriageNotice { guild, name }) => {
                        let group = if guild { "Guild" } else { "Family" };
                        self.push_chat_line(
                            format!("[{group}] Congratulations on the marriage of {name}!"),
                            [255, 128, 192],
                        );
                    }
                    Ok(openstory_protocol::SocialNotification::WeddingProgress { step }) => {
                        self.show_wedding_progress(step);
                    }
                    Ok(openstory_protocol::SocialNotification::WeddingCeremonyEnd) => {
                        self.end_wedding_ceremony();
                        self.push_chat_line(
                            "[Wedding] The ceremony has ended!".to_owned(),
                            [255, 255, 0],
                        );
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid social notification packet: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CHARACTER_MOVED => {
                match openstory_protocol::parse_remote_character_movement(packet) {
                    Ok(movement) => {
                        let id = movement.id;
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.apply_remote_movement(movement);
                            if std::env::var("OPENSTORY_DEBUG_REMOTE").as_deref() == Ok("1") {
                                if let Some(summary) = scene.remote_summary(id) {
                                    eprintln!("OpenStory: moved remote character {summary}");
                                }
                            }
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid character movement: {error}"),
                }
            }
            openstory_protocol::OPCODE_ATTACKED_CLOSE
            | openstory_protocol::OPCODE_ATTACKED_RANGED
            | openstory_protocol::OPCODE_ATTACKED_MAGIC => {
                match openstory_protocol::parse_remote_character_attack(packet) {
                    Ok(attack) => {
                        if is_release_charged_skill(attack.skill_id)
                            && let Some(scene) = self.map_scene.as_mut()
                        {
                            scene.cancel_charged_skill_effect(
                                Some(attack.attacker_id),
                                attack.skill_id,
                            );
                        }
                        let attack_skill_id = attack.skill_id;
                        let local_id = self.active_character.as_ref().map(|character| character.id);
                        let remote_actor = self.map_scene.as_ref().and_then(|scene| {
                            scene.remote_players.get(&attack.attacker_id).map(|player| {
                                (
                                    player.level,
                                    character_weapon_id(&player.look)
                                        .is_some_and(is_two_handed_weapon),
                                    player.look.clone(),
                                )
                            })
                        });
                        let local_actor = self
                            .active_character
                            .as_ref()
                            .filter(|character| Some(character.id) == local_id)
                            .filter(|character| character.id == attack.attacker_id)
                            .map(|character| {
                                (
                                    character.stats.level,
                                    character_weapon_id(&character.look)
                                        .is_some_and(is_two_handed_weapon),
                                    character.look.clone(),
                                )
                            });
                        let (character_level, two_handed, attacker_look) = remote_actor
                            .or(local_actor)
                            .map_or((0, false, None), |(level, two_handed, look)| {
                                (level, two_handed, Some(look))
                            });
                        let skill_hit_effects = if attack.skill_id > 0
                            && Some(attack.attacker_id) != local_id
                        {
                            match self.load_skill_hit_effects(
                                attack.skill_id,
                                attack.skill_level,
                                character_level,
                                two_handed,
                            ) {
                                Ok(animations) => animations,
                                Err(error) => {
                                    eprintln!(
                                        "OpenStory: could not load remote skill {} hit effect: {error}",
                                        attack.skill_id
                                    );
                                    Vec::new()
                                }
                            }
                        } else {
                            Vec::new()
                        };
                        let hit_count = usize::from(attack.hit_count.max(1));
                        let visual_stance = attacker_look.as_ref().and_then(|look| {
                            character_skill_visual_stance(
                                &self.skill_archive,
                                look,
                                attack.skill_id,
                                attack.skill_level,
                            )
                        });
                        let animation_rate = self.map_scene.as_ref().and_then(|scene| {
                            let player = scene.remote_players.get(&attack.attacker_id)?;
                            let stance = visual_stance
                                .filter(|visual| {
                                    player
                                        .avatar_frames
                                        .iter()
                                        .any(|frame| frame.motion == AvatarMotion::Attack(*visual))
                                })
                                .unwrap_or(attack.stance);
                            let duration = standard_spell_duration(attack.skill_id, attack.speed)?;
                            Some(action_animation_rate(
                                &player.avatar_frames,
                                stance,
                                duration,
                                projectile_speed_scale(attack.speed),
                            ))
                        });
                        let hit_delays = attacker_look.as_ref().map_or_else(
                            || vec![Duration::ZERO; hit_count],
                            |look| {
                                attack_hit_delays(
                                    &self.character_archive,
                                    &self.skill_archive,
                                    look,
                                    attack.skill_id,
                                    attack.skill_level,
                                    attack.stance,
                                    attack.speed,
                                    animation_rate,
                                    hit_count,
                                )
                            },
                        );
                        let mut skill_use_effects = if attack.skill_id > 0
                            && Some(attack.attacker_id) != local_id
                        {
                            match self.load_character_skill_effects(
                                attack.skill_id,
                                attack.skill_level,
                                character_level,
                                two_handed,
                            ) {
                                Ok(animations) => animations,
                                Err(error) => {
                                    eprintln!(
                                        "OpenStory: could not load remote skill {} use effect: {error}",
                                        attack.skill_id
                                    );
                                    Vec::new()
                                }
                            }
                        } else {
                            Vec::new()
                        };
                        let projectile_frames = if Some(attack.attacker_id) != local_id
                            && attack_shows_projectile(attack.skill_id)
                        {
                            let skill_ball = if attack.skill_id > 0 {
                                match self.load_skill_projectile_frames(
                                    attack.skill_id,
                                    attack.skill_level,
                                ) {
                                    Ok(frames) => frames,
                                    Err(error) => {
                                        eprintln!(
                                            "OpenStory: could not load remote skill {} projectile: {error}",
                                            attack.skill_id
                                        );
                                        None
                                    }
                                }
                            } else {
                                None
                            };
                            match skill_ball {
                                Some(frames) => Some(frames),
                                None if attack.bullet_id > 0 => {
                                    match self.load_projectile_frames(attack.bullet_id) {
                                        Ok(frames) => Some(frames),
                                        Err(error) => {
                                            eprintln!(
                                                "OpenStory: could not load remote projectile {}: {error}",
                                                attack.bullet_id
                                            );
                                            None
                                        }
                                    }
                                }
                                None => None,
                            }
                        } else {
                            None
                        };
                        let has_projectile = projectile_frames
                            .as_ref()
                            .is_some_and(|frames| !frames.is_empty())
                            && (attack.attack_type == openstory_protocol::RemoteAttackType::Ranged
                                || attack.bullet_id > 0
                                || attack.skill_id > 0);
                        let attacker_position = self.map_scene.as_ref().and_then(|scene| {
                            scene
                                .remote_players
                                .get(&attack.attacker_id)
                                .map(|player| (player.x, player.y))
                        });
                        let mut mob_hit_sound_events = Vec::new();
                        let mut skill_hit_sound_events = Vec::new();
                        if Some(attack.attacker_id) != local_id {
                            if let Some(scene) = self.map_scene.as_ref() {
                                for target in &attack.targets {
                                    let Some(mob) = scene.mobs.get(&target.object_id) else {
                                        continue;
                                    };
                                    let position = (rounded_i16(mob.x), rounded_i16(mob.y));
                                    let projectile_travel = if has_projectile {
                                        attacker_position.map_or(Duration::ZERO, |(source_x, _)| {
                                            projectile_flight_duration(
                                                source_x,
                                                mob.x,
                                                attack.speed,
                                            )
                                        })
                                    } else {
                                        Duration::ZERO
                                    };
                                    for (hit_index, _) in target.damage_lines.iter().enumerate() {
                                        mob_hit_sound_events.push((
                                            target.object_id,
                                            mob.mob_id,
                                            position,
                                            hit_delays
                                                .get(hit_index)
                                                .copied()
                                                .unwrap_or_default()
                                                .saturating_add(projectile_travel),
                                        ));
                                        if attack.skill_id > 0 {
                                            skill_hit_sound_events.push((
                                                target.object_id,
                                                position,
                                                hit_delays
                                                    .get(hit_index)
                                                    .copied()
                                                    .unwrap_or_default()
                                                    .saturating_add(projectile_travel),
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                        if Some(attack.attacker_id) != local_id
                            && let Some((source_x, source_y)) = attacker_position
                        {
                            if attack.skill_id > 0
                                && let Some(scene) = self.map_scene.as_mut()
                            {
                                if attacker_look
                                    .as_ref()
                                    .and_then(character_weapon_id)
                                    .is_some_and(|id| id / 10_000 == 149)
                                    && let Some(player) =
                                        scene.remote_players.get(&attack.attacker_id)
                                {
                                    align_firearm_use_effect(
                                        attack.skill_id,
                                        &player.avatar_frames,
                                        visual_stance.unwrap_or(attack.stance),
                                        &mut skill_use_effects,
                                    );
                                }
                                let speed_factor = animation_rate
                                    .unwrap_or_else(|| projectile_speed_scale(attack.speed))
                                    as f32;
                                if matches!(attack.skill_id, 3_111_003 | 3_211_003) {
                                    if let Some((_, x, y, _)) =
                                        scene.exploding_arrow_remote_primary(&attack)
                                    {
                                        let delay = hit_delays
                                            .first()
                                            .copied()
                                            .unwrap_or_default()
                                            .saturating_add(projectile_flight_duration(
                                                source_x,
                                                x,
                                                attack.speed,
                                            ));
                                        scene.show_point_character_skill_effect(
                                            (x, y),
                                            skill_use_effects,
                                            speed_factor,
                                            delay,
                                            !attack.to_left,
                                        );
                                    }
                                } else {
                                    scene.show_character_skill_effect(
                                        Some(attack.attacker_id),
                                        skill_use_effects,
                                        speed_factor,
                                    );
                                }
                            }
                            self.audio.play_skill_use(
                                &self.sound_archive,
                                attack.skill_id,
                                (rounded_i16(source_x), rounded_i16(source_y)),
                            );
                        }
                        if Some(attack.attacker_id) != local_id {
                            let knockback_chance = if is_power_knockback(attack.skill_id)
                                || is_ninja_storm(attack.skill_id)
                            {
                                self.skill_archive
                                    .root()
                                    .resolve(&format!(
                                        "{:03}.img/skill/{:07}/level/{}",
                                        attack.skill_id / 10_000,
                                        attack.skill_id,
                                        attack.skill_level.max(1)
                                    ))
                                    .ok()
                                    .flatten()
                                    .and_then(|level| integer_property(&level, "prop"))
                                    .unwrap_or(0)
                                    .clamp(0, 100) as f64
                                    / 100.0
                            } else if attack.skill_id == 0
                                && attack.attack_type == openstory_protocol::RemoteAttackType::Close
                            {
                                attacker_look.as_ref().map_or(0.0, |look| {
                                    bow_swing_knockback_chance(&self.character_archive, look)
                                })
                            } else {
                                0.0
                            };
                            let weakness_duration = demon_weakness_duration(
                                &self.skill_archive,
                                attack.skill_id,
                                attack.skill_level,
                            );
                            if let Some(scene) = self.map_scene.as_mut() {
                                if let Some(duration) = weakness_duration {
                                    let targets: Vec<_> = attack
                                        .targets
                                        .iter()
                                        .map(|target| target.object_id)
                                        .collect();
                                    scene.apply_demon_weakness(attack.skill_id, &targets, duration);
                                }
                                scene.apply_remote_attack(
                                    attack,
                                    projectile_frames,
                                    skill_hit_effects,
                                    hit_delays,
                                    visual_stance,
                                    knockback_chance,
                                );
                            }
                            self.schedule_mob_hit_sounds(&mob_hit_sound_events);
                            if attack_skill_id > 0 {
                                self.schedule_skill_hit_sounds(
                                    attack_skill_id,
                                    &skill_hit_sound_events,
                                );
                            }
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid remote attack: {error}"),
                }
            }
            openstory_protocol::OPCODE_DAMAGE_PLAYER => {
                match openstory_protocol::parse_remote_player_damage(packet) {
                    Ok(damage) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            if self
                                .active_character
                                .as_ref()
                                .is_some_and(|character| character.id == damage.character_id)
                            {
                                // The server has already applied this damage.
                                interrupt_chakra_for_damage(
                                    &mut self.gameplay_input,
                                    scene,
                                    damage.damage,
                                    false,
                                );
                                scene.show_local_player_damage(damage.damage);
                                scene.apply_local_player_touch_knockback(
                                    damage.damage,
                                    0.0,
                                    damage.direction.unwrap_or(0),
                                );
                            } else {
                                scene.show_remote_player_damage(damage);
                            }
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid remote player damage: {error}"),
                }
            }
            openstory_protocol::OPCODE_FACIAL_EXPRESSION => {
                match openstory_protocol::parse_facial_expression(packet) {
                    Ok(expression) => self.show_remote_face_expression(expression),
                    Err(error) => {
                        eprintln!("OpenStory: invalid facial expression: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_UPDATE_CHARACTER_LOOK => {
                match openstory_protocol::parse_remote_character_look(packet) {
                    Ok(update) => {
                        let id = update.id;
                        self.update_remote_character_look(update);
                        if let Some(scene) = self.map_scene.as_mut() {
                            if std::env::var("OPENSTORY_DEBUG_REMOTE").as_deref() == Ok("1") {
                                if let Some(summary) = scene.remote_summary(id) {
                                    eprintln!("OpenStory: updated remote look {summary}");
                                }
                            }
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid character look: {error}"),
                }
            }
            openstory_protocol::OPCODE_GUILD_NAME_CHANGED => {
                match openstory_protocol::parse_remote_guild_name(packet) {
                    Ok(update) => self.update_remote_guild_name(update),
                    Err(error) => eprintln!("OpenStory: invalid guild-name update: {error}"),
                }
            }
            openstory_protocol::OPCODE_GUILD_MARK_CHANGED => {
                match openstory_protocol::parse_remote_guild_mark(packet) {
                    Ok(update) => self.update_remote_guild_mark(update),
                    Err(error) => eprintln!("OpenStory: invalid guild-mark update: {error}"),
                }
            }
            openstory_protocol::OPCODE_SHOW_ITEM_EFFECT => {
                match openstory_protocol::parse_remote_character_item_effect(packet) {
                    Ok(effect) => {
                        self.set_character_item_effect(effect.character_id, effect.item_id);
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid character item effect: {error}");
                    }
                }
            }
            openstory_protocol::OPCODE_UPDATE_CHARACTER_BOX => {
                match openstory_protocol::parse_remote_character_mini_room(packet) {
                    Ok(update) => self.update_remote_mini_room(update),
                    Err(error) => {
                        eprintln!("OpenStory: invalid character mini-room update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_CHALKBOARD => {
                match openstory_protocol::parse_remote_character_chalkboard(packet) {
                    Ok(update) => self.update_character_chalkboard(update),
                    Err(error) => {
                        eprintln!("OpenStory: invalid character chalkboard update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SKILL_EFFECT => {
                match openstory_protocol::parse_foreign_skill_effect(packet) {
                    Ok(effect)
                        if self
                            .active_character
                            .as_ref()
                            .is_none_or(|character| character.id != effect.character_id) =>
                    {
                        if is_release_charged_skill(effect.skill_id) {
                            let frames = self
                                .load_charged_skill_frames(effect.skill_id)
                                .unwrap_or_default();
                            if let Some(scene) = self.map_scene.as_mut()
                                && let Some(player) =
                                    scene.remote_players.get_mut(&effect.character_id)
                            {
                                if effect.direction >= 0 {
                                    player.facing_left = effect.direction == 0;
                                }
                                scene.show_charged_skill_effect(
                                    Some(effect.character_id),
                                    effect.skill_id,
                                    frames,
                                );
                            }
                        } else {
                            self.show_remote_skill_effect(
                                effect.character_id,
                                effect.skill_id,
                                effect.level,
                                effect.speed,
                                effect.direction,
                            );
                        }
                    }
                    Ok(_) => {}
                    Err(error) => eprintln!("OpenStory: invalid foreign skill effect: {error}"),
                }
            }
            openstory_protocol::OPCODE_THROW_GRENADE => {
                match openstory_protocol::parse_grenade_effect(packet) {
                    Ok(effect) => {
                        if self
                            .active_character
                            .as_ref()
                            .is_none_or(|character| character.id != effect.character_id)
                        {
                            self.show_remote_skill_effect(
                                effect.character_id,
                                effect.skill_id,
                                effect.skill_level,
                                0,
                                -1,
                            );
                        }
                        match self.load_skill_point_effect(effect.skill_id) {
                            Ok(Some(frames)) => {
                                if let Some(scene) = self.map_scene.as_mut() {
                                    scene.show_point_skill_effect(
                                        f64::from(effect.x as i16),
                                        f64::from(effect.y as i16),
                                        frames,
                                    );
                                }
                            }
                            Ok(None) => {}
                            Err(error) => eprintln!(
                                "OpenStory: could not load grenade skill {} effect: {error}",
                                effect.skill_id
                            ),
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid grenade effect: {error}"),
                }
            }
            openstory_protocol::OPCODE_SHOW_FOREIGN_EFFECT => {
                match openstory_protocol::parse_show_foreign_effect(packet) {
                    Ok(Some(effect)) => {
                        if let Some(skill_id) = effect.skill_id {
                            if self
                                .active_character
                                .as_ref()
                                .is_none_or(|character| character.id != effect.character_id)
                            {
                                self.show_remote_skill_effect(
                                    effect.character_id,
                                    skill_id,
                                    effect.level,
                                    0,
                                    effect.direction,
                                );
                            }
                        } else {
                            self.show_foreign_character_effect(effect);
                        }
                    }
                    Ok(_) => {}
                    Err(error) => {
                        eprintln!("OpenStory: invalid foreign character effect: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SHOW_ITEM_GAIN_INCHAT => {
                match openstory_protocol::parse_item_gain_in_chat(packet) {
                    Ok(Some(openstory_protocol::ItemGainInChat::Item { item_id, quantity })) => {
                        let name =
                            item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                        let sign = if quantity < 0 { "-" } else { "+" };
                        self.push_chat_line(
                            format!("Gained an item: {name} ({sign}{})", quantity.unsigned_abs()),
                            [128, 190, 255],
                        );
                    }
                    Ok(Some(openstory_protocol::ItemGainInChat::MonsterBookCard)) => {
                        if let Some(character_id) =
                            self.active_character.as_ref().map(|character| character.id)
                        {
                            self.show_foreign_character_effect(
                                openstory_protocol::ForeignCharacterEffect {
                                    character_id,
                                    effect_type: 13,
                                    variant: 0,
                                    heal_amount: None,
                                    skill_id: None,
                                    level: 0,
                                    direction: -1,
                                },
                            );
                        }
                    }
                    Ok(Some(openstory_protocol::ItemGainInChat::SkillUse { skill_id })) => {
                        self.show_local_skill_buff_effect(skill_id);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("OpenStory: invalid item-gain notification: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SHOW_CHAIR => {
                match openstory_protocol::parse_chair_show(packet) {
                    Ok(update) => {
                        if self
                            .active_character
                            .as_ref()
                            .is_none_or(|character| character.id != update.character_id)
                            && let Some(scene) = self.map_scene.as_mut()
                        {
                            scene.set_remote_chair(update.character_id, update.item_id);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid chair state: {error}"),
                }
            }
            openstory_protocol::OPCODE_CANCEL_CHAIR_BROADCAST => {
                match openstory_protocol::parse_chair_cancel(packet) {
                    Ok(update) => {
                        if self
                            .active_character
                            .as_ref()
                            .is_none_or(|character| character.id != update.character_id)
                            && let Some(scene) = self.map_scene.as_mut()
                        {
                            scene.set_remote_chair(update.character_id, 0);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid chair cancel: {error}"),
                }
            }
            openstory_protocol::OPCODE_CANCEL_SKILL_EFFECT => {
                match openstory_protocol::parse_cancel_skill_effect(packet) {
                    Ok((character_id, skill_id)) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.cancel_charged_skill_effect(Some(character_id), skill_id);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid held skill cancellation: {error}"),
                }
            }
            openstory_protocol::OPCODE_NPC_DIALOGUE => {
                match openstory_protocol::parse_npc_dialogue(packet) {
                    Ok(dialogue) => self.show_npc_dialogue(dialogue),
                    Err(error) => eprintln!("OpenStory: invalid NPC dialogue: {error}"),
                }
            }
            openstory_protocol::OPCODE_OPEN_NPC_SHOP => {
                match openstory_protocol::parse_npc_shop(packet) {
                    Ok(shop) => {
                        self.pending_scripted_quest_end = None;
                        self.npc_dialogue = None;
                        let auto_sell_items = self
                            .inventory
                            .as_ref()
                            .map(|inventory| {
                                npc_shop_auto_sell_items(inventory, &self.marked_inventory_items)
                            })
                            .unwrap_or_default();
                        let recharge_slots = self
                            .inventory
                            .as_ref()
                            .map(|inventory| {
                                npc_shop_auto_recharge_slots(&shop, inventory)
                                    .into_iter()
                                    .filter(|slot| {
                                        !self.marked_inventory_items.iter().any(|mark| {
                                            mark.inventory_type
                                                == openstory_protocol::InventoryType::Use
                                                && mark.slot == *slot as u16
                                        })
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .unwrap_or_default();
                        let mut shop_ui = NpcShopUi::new(shop);
                        shop_ui.auto_recharge_slots.extend(recharge_slots);
                        shop_ui.auto_sell_items.extend(auto_sell_items);
                        self.npc_shop = Some(shop_ui);
                        self.start_next_npc_shop_auto_sell();
                        self.refresh_npc_shop_texture();
                        self.update_npc_shop_hover();
                    }
                    Err(error) => eprintln!("OpenStory: invalid NPC shop: {error}"),
                }
            }
            openstory_protocol::OPCODE_CONFIRM_NPC_SHOP_TRANSACTION => {
                match openstory_protocol::parse_npc_shop_transaction_result(packet) {
                    Ok(result) => {
                        let mut auto_recharge_next = false;
                        let mut auto_recharge_notice = false;
                        let mut auto_sold_item = None;
                        if let Some(shop) = self.npc_shop.as_mut() {
                            shop.pending = false;
                            auto_sold_item = shop.auto_sell_in_flight.take();
                            if shop.auto_recharge_in_flight {
                                shop.auto_recharge_in_flight = false;
                                if result == 8 {
                                    if !shop.auto_recharge_notice_sent {
                                        shop.auto_recharge_notice_sent = true;
                                        auto_recharge_notice = true;
                                    }
                                    auto_recharge_next = !shop.auto_recharge_slots.is_empty();
                                } else {
                                    shop.auto_recharge_slots.clear();
                                }
                            }
                        }
                        if let Some(mark) = auto_sold_item
                            && result == 0
                        {
                            self.marked_inventory_items.remove(&mark);
                            self.refresh_inventory_texture();
                        }
                        if auto_recharge_notice {
                            self.push_chat_line(
                                "Throwing stars were automatically recharged.".to_owned(),
                                [255, 222, 112],
                            );
                        }
                        match result {
                            0 | 8 => {}
                            2 => self.show_server_notice_popup("You don't have enough mesos."),
                            3 => self.show_server_notice_popup("Your inventory is full."),
                            5 if auto_sold_item.is_some() => {}
                            5 => self.show_server_notice_popup("You can't sell that item."),
                            9 => self.show_server_notice_popup(
                                "You don't have enough mesos to recharge.",
                            ),
                            _ => self.show_server_notice_popup(&format!(
                                "Shop transaction failed ({result})."
                            )),
                        }
                        if auto_sold_item.is_some() {
                            self.start_next_npc_shop_auto_sell();
                        } else if auto_recharge_next {
                            self.start_next_npc_shop_auto_recharge();
                        }
                        self.refresh_npc_shop_texture();
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid shop result: {error}"),
                }
            }
            openstory_protocol::OPCODE_NPC_ACTION => {
                match openstory_protocol::parse_npc_action(packet) {
                    Ok(action) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.apply_npc_action(action);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid NPC action: {error}"),
                }
            }
            openstory_protocol::OPCODE_SET_NPC_SCRIPTABLE => {
                match openstory_protocol::parse_npc_scriptable(packet) {
                    Ok(npc_ids) => self.mark_npcs_scriptable(&npc_ids),
                    Err(error) => eprintln!("OpenStory: invalid scriptable NPC list: {error}"),
                }
            }
            openstory_protocol::OPCODE_FIELD_EFFECT => {
                match openstory_protocol::parse_field_effect(packet) {
                    Ok(Some(effect)) => self.apply_field_effect(effect),
                    Ok(None) => {}
                    Err(error) => eprintln!("OpenStory: invalid field effect: {error}"),
                }
            }
            openstory_protocol::OPCODE_SET_BACK_EFFECT => {
                match openstory_protocol::parse_set_back_effect(packet) {
                    Ok(Some(path)) => self
                        .apply_field_effect(openstory_protocol::FieldEffect::ScreenAnimation(path)),
                    Ok(None) => {}
                    Err(error) => eprintln!("OpenStory: invalid map effect: {error}"),
                }
            }
            openstory_protocol::OPCODE_AUTO_HP_POT => {
                match openstory_protocol::parse_auto_hp_pot(packet) {
                    Ok(item_id) => {
                        self.apply_auto_potion(openstory_protocol::AutoPotionSlot::Hp, item_id)
                    }
                    Err(error) => eprintln!("OpenStory: invalid auto-HP potion update: {error}"),
                }
            }
            openstory_protocol::OPCODE_AUTO_MP_POT => {
                match openstory_protocol::parse_auto_mp_pot(packet) {
                    Ok(item_id) => {
                        self.apply_auto_potion(openstory_protocol::AutoPotionSlot::Mp, item_id)
                    }
                    Err(error) => eprintln!("OpenStory: invalid auto-MP potion update: {error}"),
                }
            }
            openstory_protocol::OPCODE_BLOW_WEATHER => {
                match openstory_protocol::parse_blow_weather(packet) {
                    Ok(update) => self.apply_blow_weather(update),
                    Err(error) => eprintln!("OpenStoryRS: invalid weather packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SET_TRACTION => {
                match openstory_protocol::parse_set_traction(packet) {
                    Ok(traction) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.set_player_traction(traction);
                        }
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid field traction: {error}"),
                }
            }
            openstory_protocol::OPCODE_ADD_COOLDOWN => {
                match openstory_protocol::parse_add_cooldown(packet) {
                    Ok(cooldown) => {
                        self.apply_skill_cooldown(cooldown.skill_id, cooldown.duration_seconds)
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid skill cooldown update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_MAP_TRANSFER_RESULT => {
                match openstory_protocol::parse_teleport_rock_update(packet) {
                    Ok(Some(update)) => {
                        let locations = if update.vip {
                            &mut self.teleport_rock_locations.vip
                        } else {
                            &mut self.teleport_rock_locations.normal
                        };
                        *locations = update.map_ids;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid Teleport Rock location update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SHOW_COMBO => {
                match openstory_protocol::parse_show_combo(packet) {
                    Ok(count) => self.set_combo_count(count),
                    Err(error) => eprintln!("OpenStoryRS: invalid combo counter: {error}"),
                }
            }
            openstory_protocol::OPCODE_FIELD_OBSTACLE_ONE => {
                match openstory_protocol::parse_field_obstacle_one(packet) {
                    Ok(toggle) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.toggle_environment(&toggle.name, toggle.mode);
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid field obstacle toggle: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_FIELD_OBSTACLE_ONOFF => {
                match openstory_protocol::parse_field_obstacle_list(packet) {
                    Ok(toggles) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            for toggle in toggles {
                                scene.toggle_environment(&toggle.name, toggle.mode);
                            }
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid field obstacle list: {error}"),
                }
            }
            openstory_protocol::OPCODE_DROP_LOOT => {
                match openstory_protocol::parse_drop_spawn(packet) {
                    Ok(spawn) => self.spawn_drop(spawn),
                    Err(error) => eprintln!("OpenStory: invalid drop spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_LOOT => {
                match openstory_protocol::parse_drop_remove(packet) {
                    Ok(update) => {
                        if update.mode > 1 {
                            let pickup_position = update.looter_id.and_then(|looter_id| {
                                self.map_scene.as_ref().and_then(|scene| {
                                    if self
                                        .active_character
                                        .as_ref()
                                        .is_some_and(|character| character.id == looter_id)
                                    {
                                        Some((
                                            rounded_i16(scene.player.x),
                                            rounded_i16(scene.player.y),
                                        ))
                                    } else {
                                        scene.remote_players.get(&looter_id).map(|character| {
                                            (rounded_i16(character.x), rounded_i16(character.y))
                                        })
                                    }
                                })
                            });
                            if let Some(position) = pickup_position {
                                self.audio.play_world_sound(
                                    &self.sound_archive,
                                    "Game.img/PickUpItem",
                                    position,
                                );
                            } else {
                                self.audio
                                    .play_ui_sound(&self.sound_archive, "Game.img/PickUpItem");
                            }
                        }
                        self.remove_drop(update);
                    }
                    Err(error) => eprintln!("OpenStory: invalid drop removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_REACTOR => {
                match openstory_protocol::parse_reactor_spawn(packet) {
                    Ok(spawn) => self.spawn_reactor(spawn),
                    Err(error) => eprintln!("OpenStory: invalid reactor spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_HIT_REACTOR => {
                match openstory_protocol::parse_reactor_hit(packet) {
                    Ok(update) => {
                        let hit_sound = self.map_scene.as_ref().and_then(|scene| {
                            scene
                                .reactors
                                .get(&update.object_id)
                                .map(|reactor| (reactor.reactor_id, reactor.state))
                        });
                        if let Some((reactor_id, state)) = hit_sound {
                            self.audio
                                .play_reactor_hit(&self.sound_archive, reactor_id, state);
                        }
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.set_reactor_state(update.object_id, update.state);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid reactor hit: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_REACTOR => {
                match openstory_protocol::parse_reactor_remove(packet) {
                    Ok(update) => {
                        let break_sound = self.map_scene.as_ref().and_then(|scene| {
                            scene
                                .reactors
                                .get(&update.object_id)
                                .map(|reactor| (reactor.reactor_id, reactor.state))
                        });
                        if let Some((reactor_id, state)) = break_sound {
                            self.audio
                                .play_reactor_break(&self.sound_archive, reactor_id, state);
                        }
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.remove_reactor(update.object_id, update.state);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid reactor removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_DOOR => {
                match openstory_protocol::parse_map_door_spawn(packet) {
                    Ok(spawn) => self.spawn_map_door(spawn),
                    Err(error) => eprintln!("OpenStory: invalid door spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_DOOR => {
                match openstory_protocol::parse_map_door_remove(packet) {
                    Ok(owner_id) => self.remove_map_door(owner_id),
                    Err(error) => eprintln!("OpenStory: invalid door removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_PORTAL => {
                match openstory_protocol::parse_map_town_portal(packet) {
                    Ok(update) => self.update_map_town_portal(update),
                    Err(error) => eprintln!("OpenStoryRS: invalid town portal update: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_NPC => {
                match openstory_protocol::parse_npc_spawn(packet) {
                    Ok(spawn) => self.spawn_npc(spawn),
                    Err(error) => eprintln!("OpenStory: invalid NPC spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_HIRED_MERCHANT => {
                match openstory_protocol::parse_hired_merchant_spawn(packet) {
                    Ok(spawn) => self.spawn_hired_merchant(spawn),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid hired merchant spawn: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_DESTROY_HIRED_MERCHANT => {
                match openstory_protocol::parse_hired_merchant_remove(packet) {
                    Ok(update) => self.remove_hired_merchant(update.owner_id),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid hired merchant removal: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_UPDATE_HIRED_MERCHANT => {
                match openstory_protocol::parse_hired_merchant_update(packet) {
                    Ok(update) => self.update_hired_merchant(update),
                    Err(error) => {
                        eprintln!("OpenStoryRS: invalid hired merchant update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_REMOVE_NPC => {
                match openstory_protocol::parse_npc_remove(packet) {
                    Ok(object_id) => self.remove_npc(object_id),
                    Err(error) => eprintln!("OpenStory: invalid NPC removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_IMITATED_NPC => {
                match openstory_protocol::parse_imitated_npc(packet) {
                    Ok(update) => self.apply_imitated_npc_update(update),
                    Err(error) => eprintln!("OpenStoryRS: invalid IMITATED_NPC packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_NPC_CONTROLLER => {
                match openstory_protocol::parse_npc_controller(packet) {
                    Ok(openstory_protocol::NpcControllerUpdate::Spawn(spawn)) => {
                        self.spawn_npc(spawn)
                    }
                    Ok(openstory_protocol::NpcControllerUpdate::Remove { object_id }) => {
                        self.remove_npc(object_id)
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid NPC controller update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SPAWN_MIST => {
                match openstory_protocol::parse_mist_spawn(packet) {
                    Ok(mist) => {
                        let frames = if mist.skill_id == 2_111_003 {
                            self.load_mist_frames(mist.skill_id)
                                .unwrap_or_else(|error| {
                                    eprintln!(
                                        "OpenStory: could not load mist {}: {error}",
                                        mist.skill_id
                                    );
                                    Vec::new()
                                })
                        } else {
                            Vec::new()
                        };
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.spawn_mist(mist, frames);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid mist spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_MIST => {
                match openstory_protocol::parse_mist_remove(packet) {
                    Ok(object_id) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.remove_mist(object_id);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid mist removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_MOB => {
                match openstory_protocol::parse_mob_spawn(packet) {
                    Ok(spawn) => self.spawn_mob(spawn),
                    Err(error) => eprintln!("OpenStory: invalid mob spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_KILL_MOB => {
                match openstory_protocol::parse_mob_kill(packet) {
                    Ok((object_id, animation)) => {
                        let mob_sound = self.map_scene.as_ref().and_then(|scene| {
                            scene.mobs.get(&object_id).and_then(|mob| {
                                (animation == 1).then_some((
                                    mob.mob_id,
                                    rounded_i16(mob.x),
                                    rounded_i16(mob.y),
                                ))
                            })
                        });
                        let removed_boss = self
                            .map_scene
                            .as_ref()
                            .and_then(|scene| scene.mobs.get(&object_id))
                            .map(|mob| mob.mob_id);
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.kill_mob(object_id, animation);
                        }
                        if self
                            .boss_hp_health
                            .is_some_and(|health| Some(health.template_id) == removed_boss)
                            && self.map_scene.as_ref().is_none_or(|scene| {
                                !scene.mobs.iter().any(|(&id, mob)| {
                                    id != object_id
                                        && Some(mob.mob_id) == removed_boss
                                        && !mob.dying
                                })
                            })
                        {
                            self.clear_boss_hp_gauge();
                        }
                        if let Some((mob_id, x, y)) = mob_sound {
                            self.audio
                                .play_mob_death(&self.sound_archive, mob_id, (x, y));
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid mob kill: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_MOB_CONTROLLER => {
                match openstory_protocol::parse_mob_controller(packet) {
                    Ok(update) => self.handle_mob_controller(update),
                    Err(error) => {
                        eprintln!("OpenStory: invalid mob controller update: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_MOB_MOVED => {
                match openstory_protocol::parse_mob_movement(packet) {
                    Ok(movement) => {
                        let cast = (movement.skill_id != 0)
                            .then(|| {
                                (self.map_scene.as_ref().is_some_and(|scene| {
                                    scene.mobs.get(&movement.object_id).is_some_and(|mob| {
                                        mob.control_mode <= 0 && !mob.is_immobilized() && !mob.dying
                                    })
                                }))
                                .then_some((
                                    movement.object_id,
                                    movement.skill_id,
                                    movement.skill_level,
                                ))
                            })
                            .flatten();
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.apply_mob_movement(movement);
                        }
                        if let Some((object_id, skill, level)) = cast {
                            self.show_mob_skill_cast(object_id, skill, level);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid mob movement: {error}"),
                }
            }
            openstory_protocol::OPCODE_MOVE_MOB_RESPONSE => {
                match openstory_protocol::parse_mob_movement_response(packet) {
                    Ok(response) => {
                        let skill_packet = self
                            .map_scene
                            .as_mut()
                            .and_then(|scene| scene.apply_mob_movement_response(response));
                        if skill_packet.is_some() {
                            self.show_mob_skill_cast(
                                response.object_id,
                                response.skill_id as u8,
                                response.skill_level as u8,
                            );
                        }
                        if let Some(packet) = skill_packet
                            && self.channel_connected
                            && let Some(session) = self.session.as_ref()
                            && let Err(error) = session.send_packet(packet)
                        {
                            eprintln!("OpenStory: could not send mob skill action: {error}");
                            self.channel_connected = false;
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid mob movement response: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SHOW_MOB_HP => {
                match openstory_protocol::parse_mob_hp(packet) {
                    Ok(update) => {
                        let boss_hp = self
                            .map_scene
                            .as_mut()
                            .and_then(|scene| scene.show_mob_hp(update));
                        if let Some((mob_id, percentage)) = boss_hp {
                            self.update_boss_hp_gauge(mob_id, percentage);
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid mob HP update: {error}"),
                }
            }
            openstory_protocol::OPCODE_DAMAGE_MOB => {
                match openstory_protocol::parse_mob_damage_with_hp(packet) {
                    Ok((damage, hp)) => {
                        let mob_sound = (damage.damage > 0)
                            .then(|| {
                                self.map_scene.as_ref().and_then(|scene| {
                                    scene.mobs.get(&damage.object_id).map(|mob| {
                                        (mob.mob_id, rounded_i16(mob.x), rounded_i16(mob.y))
                                    })
                                })
                            })
                            .flatten();
                        let boss_hp = if let Some(scene) = self.map_scene.as_mut() {
                            scene.show_mob_damage(damage);
                            hp.and_then(|hp| scene.show_mob_hp(hp))
                        } else {
                            None
                        };
                        if let Some((mob_id, percent)) = boss_hp {
                            self.update_boss_hp_gauge(mob_id, percent);
                        }
                        if let Some((mob_id, x, y)) = mob_sound {
                            self.audio.play_mob_hit(&self.sound_archive, mob_id, (x, y));
                        }
                    }
                    Err(error) => eprintln!("OpenStory: invalid mob damage packet: {error}"),
                }
            }
            openstory_protocol::OPCODE_APPLY_MOB_STATUS => {
                match openstory_protocol::parse_mob_status(packet) {
                    Ok(update) => {
                        let object_id = update.object_id;
                        let entries = update.entries.clone();
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.apply_mob_status(update);
                        }
                        self.show_mob_status_visuals(object_id, &entries);
                        self.show_player_mob_status_impacts(object_id, &entries, true);
                        self.show_doom_mob_visual(object_id, &entries);
                    }
                    Err(error) => eprintln!("OpenStory: invalid mob status update: {error}"),
                }
            }
            openstory_protocol::OPCODE_CANCEL_MOB_STATUS => {
                match openstory_protocol::parse_mob_status_cancel(packet) {
                    Ok(update) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.cancel_mob_status(update);
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStory: invalid mob status cancellation: {error}")
                    }
                }
            }
            openstory_protocol::OPCODE_SPAWN_SUMMON => {
                match openstory_protocol::parse_summon_spawn(packet) {
                    Ok(spawn) => self.spawn_summon(spawn),
                    Err(error) => eprintln!("OpenStory: invalid summon spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_SUMMON => {
                match openstory_protocol::parse_summon_remove(packet) {
                    Ok(update) => self.remove_summon(update),
                    Err(error) => eprintln!("OpenStory: invalid summon removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_MOVE_SUMMON => {
                match openstory_protocol::parse_summon_movement(packet) {
                    Ok(movement) => self.move_summon(movement),
                    Err(error) => eprintln!("OpenStory: invalid summon movement: {error}"),
                }
            }
            openstory_protocol::OPCODE_SUMMON_SKILL => {
                match openstory_protocol::parse_summon_skill(packet) {
                    Ok(update) => self.update_summon_skill(update),
                    Err(error) => eprintln!("OpenStory: invalid summon skill update: {error}"),
                }
            }
            openstory_protocol::OPCODE_SPAWN_DRAGON => {
                match openstory_protocol::parse_dragon_spawn(packet) {
                    Ok(spawn) => self.spawn_dragon(spawn),
                    Err(error) => eprintln!("OpenStoryRS: invalid dragon spawn: {error}"),
                }
            }
            openstory_protocol::OPCODE_MOVE_DRAGON => {
                match openstory_protocol::parse_dragon_movement(packet) {
                    Ok(movement) => self.move_dragon(movement),
                    Err(error) => eprintln!("OpenStoryRS: invalid dragon movement: {error}"),
                }
            }
            openstory_protocol::OPCODE_REMOVE_DRAGON => {
                match openstory_protocol::parse_dragon_remove(packet) {
                    Ok(owner_id) => self.remove_dragon(owner_id),
                    Err(error) => eprintln!("OpenStoryRS: invalid dragon removal: {error}"),
                }
            }
            openstory_protocol::OPCODE_SUMMON_ATTACK => {
                match openstory_protocol::parse_summon_attack(packet) {
                    Ok(attack) => {
                        if let Some(scene) = self.map_scene.as_mut() {
                            scene.apply_summon_attack(&attack);
                        }
                    }
                    Err(error) => eprintln!("OpenStoryRS: invalid summon attack: {error}"),
                }
            }
            openstory_protocol::OPCODE_DAMAGE_SUMMON => {
                match openstory_protocol::parse_summon_damage(packet) {
                    // The original Summon::apply_damage implementation is a
                    // visual no-op; retain that behavior after validating the
                    // complete packet.
                    Ok(_damage) => {}
                    Err(error) => eprintln!("OpenStoryRS: invalid summon damage: {error}"),
                }
            }
            _ => eprintln!(
                "OpenStory: received packet opcode {opcode} ({} bytes)",
                packet.len()
            ),
        }
    }

    fn apply_server_message(&mut self, message: openstory_protocol::ServerMessage) {
        use openstory_protocol::{ServerMessage as Message, ServerMessageStyle as Style};

        match message {
            Message::Notice { message, popup } => {
                if popup {
                    self.show_server_notice_popup(&message);
                }
                let color = if popup {
                    [255, 222, 112]
                } else {
                    [160, 205, 255]
                };
                self.push_chat_line(format!("[Notice] {message}"), color);
            }
            Message::ChatLine { message, style } => {
                if style == Style::Pink && self.update_visited_towns_from_message(&message) {
                    return;
                }
                let color = match style {
                    Style::Yellow => [255, 222, 112],
                    Style::Megaphone => [135, 195, 255],
                    Style::SuperMegaphone => [255, 160, 215],
                    Style::Pink => [255, 105, 180],
                    Style::LightBlue => [135, 206, 250],
                    Style::ItemMegaphone => [135, 230, 150],
                    Style::TripleMegaphone => [255, 222, 112],
                };
                if style == Style::SuperMegaphone {
                    self.set_scrolling_notice(&message);
                }
                self.push_chat_line(message, color);
            }
            Message::ScrollNotice { message } => self.set_scrolling_notice(&message),
            Message::NpcBroadcast { npc_id, message } => {
                self.show_npc_dialogue(openstory_protocol::NpcDialogue {
                    npc_id,
                    message_type: 0,
                    speaker: 0,
                    text: message.clone(),
                    number_bounds: None,
                    styles: Vec::new(),
                    navigation: None,
                });
                self.push_chat_line(message, [255, 222, 112]);
            }
            Message::ItemMegaphone { message, item_id } => {
                let suffix = item_id.map_or_else(String::new, |item_id| {
                    let name = item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                    format!("  [{name}]")
                });
                let line = format!("{message}{suffix}");
                self.set_scrolling_notice(&line);
                self.push_chat_line(line, [135, 230, 150]);
            }
            Message::TripleMegaphone { lines } => {
                let joined = lines.join("   ");
                self.set_scrolling_notice(&joined);
                for line in lines {
                    self.push_chat_line(line, [255, 222, 112]);
                }
            }
        }
    }

    fn apply_scroll_result(&mut self, result: openstory_protocol::ScrollResult) {
        let Some(local_character_id) = self.active_character.as_ref().map(|value| value.id) else {
            return;
        };
        let local = result.character_id == local_character_id;
        if !local
            && !self
                .map_scene
                .as_ref()
                .is_some_and(|scene| scene.remote_players.contains_key(&result.character_id))
        {
            return;
        }

        let variant = if result.success { 0 } else { 1 };
        let effect_path = if result.success {
            "BasicEff.img/Enchant/Success"
        } else {
            "BasicEff.img/Enchant/Failure"
        };
        let animations = match self.load_character_effect_path((15, variant), effect_path) {
            Ok(animations) => animations,
            Err(error) => {
                eprintln!("OpenStoryRS: could not load scroll-result effect: {error}");
                Vec::new()
            }
        };
        if let Some(scene) = self.map_scene.as_mut() {
            scene.show_character_skill_effect(
                (!local).then_some(result.character_id),
                animations,
                1.0,
            );
        }
        if local {
            let message = if result.success {
                "The scroll lights up and it's mysterious powers have been transferred to the item."
            } else if result.destroyed {
                "The item has been destroyed due to the overwhelming power of the scroll."
            } else {
                "The scroll lights up but the item remains as if nothing happened."
            };
            self.push_chat_line(message.to_owned(), [255, 105, 105]);
        }
    }

    fn apply_mts_event(&mut self, event: openstory_protocol::MtsEvent) {
        let notice = match &event {
            openstory_protocol::MtsEvent::SellConfirmed => {
                Some("[MTS] Item listed for sale.".to_owned())
            }
            openstory_protocol::MtsEvent::TransferConfirmed { .. } => {
                Some("[MTS] Item transfer completed.".to_owned())
            }
            openstory_protocol::MtsEvent::BuyConfirmed => {
                Some("[MTS] Purchase completed.".to_owned())
            }
            openstory_protocol::MtsEvent::BuyFailed => Some("[MTS] Purchase failed.".to_owned()),
            _ => None,
        };
        self.mts_last_event = Some(event);
        if let Some(notice) = notice {
            let color = if notice.ends_with("failed.") {
                [255, 105, 105]
            } else {
                [255, 222, 112]
            };
            self.push_chat_line(notice, color);
        }
    }

    fn apply_mts_open_snapshot(&mut self, snapshot: openstory_protocol::MtsOpenSnapshot) {
        if self
            .active_character
            .as_ref()
            .is_none_or(|character| character.id != snapshot.character_id)
        {
            eprintln!(
                "OpenStoryRS: ignored SET_ITC snapshot for inactive character {}",
                snapshot.character_id
            );
            return;
        }

        let mut stats = snapshot.stats.clone();
        stats.meso = i32::try_from(snapshot.inventory.meso).ok();
        if let Some(character) = self.active_character.as_mut() {
            character.stats = stats.clone();
        }
        if let Some(list) = self.character_list.as_mut()
            && let Some(character) = list
                .characters
                .iter_mut()
                .find(|character| character.id == snapshot.character_id)
        {
            character.stats = stats.clone();
        }

        self.mts_open = true;
        self.mts_open_snapshot = Some(snapshot.clone());
        self.mts_last_event = None;
        self.buddy_capacity = snapshot.buddy_capacity;
        self.inventory = Some(snapshot.inventory.clone());
        self.reconcile_inventory_sell_marks();
        self.inventory_pending_move = None;
        self.teleport_rock_locations = snapshot.teleport_rock.clone();
        self.skills = snapshot
            .skills
            .iter()
            .copied()
            .map(|skill| (skill.id, skill))
            .collect();
        self.skill_cooldowns.clear();
        for cooldown in &snapshot.cooldowns {
            self.apply_skill_cooldown(cooldown.skill_id, cooldown.duration_seconds);
        }
        self.quest_log = snapshot.quest_log.clone();
        self.restore_quest_acquisition_order(snapshot.character_id);
        self.reset_quest_helper_tracking();
        self.quest_log_tab = QuestLogTab::Active;
        self.quest_log_selected = 0;
        self.quest_log_scroll = 0;
        self.quest_detail_scroll = 0;
        self.quest_reward_selected = 0;
        self.quest_forfeit_confirmation = None;
        self.monster_book.card_updates.clear();
        self.monster_book
            .set_cover(snapshot.monster_book.cover_item_id);
        self.monster_book.clear_selected_card();
        for (card_id, level) in &snapshot.monster_book.cards {
            self.monster_book.add_card(*card_id, *level);
        }
        self.monster_book.texture = None;
        if self.monster_book.open {
            self.refresh_monster_book_texture();
        }
        self.skill_book_entries.clear();
        self.key_config_actions_dirty = true;
        self.inventory_texture = None;
        self.skill_book_texture = None;
        self.status_texture = None;
        self.status_detail_texture = None;
        self.status_auto_confirmation = false;
        self.status_waiting_for_stats = false;
        self.sync_equipped_look();
        self.refresh_inventory_texture();
        self.refresh_skill_book_entries();
        self.refresh_skill_book_texture();
        self.refresh_map_hud();
        self.refresh_npc_quest_marks();
        self.refresh_status_texture();
        self.push_chat_line(
            "[MTS] Maple Trading System opened; character data refreshed.".to_owned(),
            [255, 222, 112],
        );
    }

    fn apply_bot_inventory_event(&mut self, event: openstory_protocol::BotInventoryEvent) {
        let notice = match &event {
            openstory_protocol::BotInventoryEvent::Snapshot(snapshot) => {
                self.bot_inventory_snapshot = Some(snapshot.clone());
                Some((
                    format!(
                        "[Bot Inventory] Snapshot received for bot {}.",
                        snapshot.bot_index
                    ),
                    [255, 222, 112],
                ))
            }
            openstory_protocol::BotInventoryEvent::Rejected(response) => Some((
                format!("[Bot Inventory] Server rejected the request ({response})."),
                [255, 105, 105],
            )),
        };
        self.bot_inventory_last_event = Some(event);
        if let Some((notice, color)) = notice {
            self.push_chat_line(notice, color);
        }
    }

    fn apply_misc_server_event(&mut self, event: openstory_protocol::MiscServerEvent) {
        use openstory_protocol::{MemoResult, MiscServerEvent as Event, ParcelEvent};

        match event {
            Event::RelogResponse { success: true } => {
                self.reconnect_for_character_select();
            }
            Event::RelogResponse { success: false } => {
                self.pending_relog_to_character_select = false;
                self.push_chat_line(
                    "[System] The server could not return you to character selection.".to_owned(),
                    [255, 105, 105],
                );
            }
            Event::GenderSet(_) => {}
            Event::MemoResult(MemoResult::Sent) => {
                self.push_chat_line("[Memo] Your note was sent.".to_owned(), [255, 255, 0])
            }
            Event::MemoResult(MemoResult::Failed { error: 2 }) => self.push_chat_line(
                "[Memo] That character does not exist.".to_owned(),
                [255, 80, 80],
            ),
            Event::MemoResult(MemoResult::Failed { error }) => self.push_chat_line(
                format!("[Memo] Your note could not be sent (error {error})."),
                [255, 80, 80],
            ),
            Event::MemoResult(MemoResult::Other(_)) => {}
            Event::SessionValue { label, value } if label == "energy" => {
                if let Ok(energy) = value.parse::<i32>() {
                    self.session_energy = Some(energy);
                    if let Some(scene) = self.map_scene.as_mut() {
                        scene.energy = Some(energy);
                    }
                }
            }
            Event::SessionValue { label, value } => {
                self.push_chat_line(format!("[{label}] {value}"), [255, 255, 0]);
            }
            Event::PoliceNotice(mut message) => {
                if message.is_empty() {
                    message = "You have been disconnected by the server police.".to_owned();
                }
                self.push_chat_line(format!("[Police] {message}"), [255, 80, 80]);
                self.show_status_message(message, [255, 80, 80]);
            }
            Event::AdminResult { command, mode } => {
                self.gm_account = true;
                if command == Some(0x10)
                    && let Some(mode) = mode
                {
                    self.gm_hidden = mode == 1;
                    if let Some(scene) = self.map_scene.as_mut() {
                        scene.gm_hidden = self.gm_hidden;
                    }
                }
            }
            Event::GmEventInstructions => self.push_chat_line(
                "[Event] A GM event is starting - follow the instructions.".to_owned(),
                [255, 255, 0],
            ),
            Event::FredrickMessage(operation) => self.push_chat_line(
                format!("[Fredrick] Message (op={operation})"),
                [255, 255, 0],
            ),
            Event::Fredrick(operation) => self.push_chat_line(
                format!("[Fredrick] Response (op={operation})"),
                [255, 255, 0],
            ),
            Event::Parcel(ParcelEvent::PackagesAvailable { count }) => self.push_chat_line(
                format!("[Duey] You have {count} package(s)."),
                [255, 255, 0],
            ),
            Event::Parcel(ParcelEvent::ActionEnabled) => {}
            Event::Parcel(ParcelEvent::InsufficientMesos) => {
                self.show_status_message("Not enough mesos for delivery.".to_owned(), [255, 80, 80])
            }
            Event::Parcel(ParcelEvent::InvalidRequest) => {
                self.show_status_message("Incorrect delivery request.".to_owned(), [255, 80, 80])
            }
            Event::Parcel(ParcelEvent::RecipientNotFound) => {
                self.show_status_message("That character does not exist.".to_owned(), [255, 80, 80])
            }
            Event::Parcel(ParcelEvent::CannotSendToSelf) => {
                self.show_status_message("Cannot send to yourself.".to_owned(), [255, 80, 80])
            }
            Event::Parcel(ParcelEvent::RecipientStorageFull) => {
                self.show_status_message("Receiver's storage is full.".to_owned(), [255, 80, 80])
            }
            Event::Parcel(ParcelEvent::InsufficientInventorySpace) => {
                self.show_status_message("Not enough inventory space.".to_owned(), [255, 80, 80])
            }
            Event::Parcel(ParcelEvent::Sent) => {
                self.show_status_message("Package sent successfully!".to_owned(), [255, 255, 255])
            }
            Event::Parcel(ParcelEvent::Received) => {
                self.show_status_message("Package received!".to_owned(), [255, 255, 255]);
            }
            Event::Parcel(ParcelEvent::ReceivedFrom { sender, .. }) => self.push_chat_line(
                format!("[Duey] Package received from {sender}!"),
                [255, 255, 0],
            ),
            Event::Parcel(ParcelEvent::ArrivalNotification { quick: true }) => self.push_chat_line(
                "[Duey] Quick delivery package has arrived!".to_owned(),
                [255, 255, 0],
            ),
            Event::Parcel(ParcelEvent::ArrivalNotification { quick: false }) => {
                self.push_chat_line(
                    "[Duey] You have a package waiting!".to_owned(),
                    [255, 255, 0],
                );
            }
            Event::Parcel(ParcelEvent::Other(_)) => {}
        }
    }
}
