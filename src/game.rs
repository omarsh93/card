use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::config::Language;
use crate::i18n::L;

#[derive(Clone, Copy, PartialEq)]
pub enum CardType {
    Minion { attack: u8, health: u8 },
    Spell { damage: u8 },
}

#[derive(Clone, Copy)]
pub struct CardDef {
    pub name: &'static str,
    pub cost: u8,
    pub card_type: CardType,
}

pub const ALL_CARDS: &[CardDef] = &[
    CardDef {
        name: "Wisp",
        cost: 0,
        card_type: CardType::Minion {
            attack: 1,
            health: 1,
        },
    },
    CardDef {
        name: "Stonetasker",
        cost: 1,
        card_type: CardType::Minion {
            attack: 1,
            health: 2,
        },
    },
    CardDef {
        name: "Grunt",
        cost: 2,
        card_type: CardType::Minion {
            attack: 2,
            health: 2,
        },
    },
    CardDef {
        name: "Yeti",
        cost: 4,
        card_type: CardType::Minion {
            attack: 4,
            health: 5,
        },
    },
    CardDef {
        name: "War Golem",
        cost: 7,
        card_type: CardType::Minion {
            attack: 7,
            health: 7,
        },
    },
    CardDef {
        name: "Fireball",
        cost: 4,
        card_type: CardType::Spell { damage: 4 },
    },
    CardDef {
        name: "Moonfire",
        cost: 0,
        card_type: CardType::Spell { damage: 1 },
    },
];

#[derive(Clone, Copy, PartialEq)]
pub enum PlayerType {
    Human,
    Computer,
}

#[derive(Clone)]
pub struct MinionOnBoard {
    pub def_index: usize,
    pub attack: u8,
    pub health: u8,
    pub can_attack: bool,
}

#[derive(Clone)]
pub struct Player {
    pub health: u8,
    pub max_mana: u8,
    pub current_mana: u8,
    pub deck: Vec<usize>,
    pub hand: Vec<usize>,
    pub board: Vec<MinionOnBoard>,
    pub player_type: PlayerType,
}

impl Player {
    fn new(deck: Vec<usize>, player_type: PlayerType) -> Self {
        Self {
            health: 30,
            max_mana: 0,
            current_mana: 0,
            deck,
            hand: Vec::new(),
            board: Vec::new(),
            player_type,
        }
    }

    pub fn draw(&mut self) -> Option<&'static CardDef> {
        if self.deck.is_empty() {
            return None;
        }
        let idx = self.deck.remove(0);
        self.hand.push(idx);
        Some(&ALL_CARDS[idx])
    }
}

pub enum TurnPhase {
    Main,
    GameOver { winner: usize },
}

pub enum ActionStatus {
    Success(String),
    Failure(String),
}

pub struct Game {
    pub players: [Player; 2],
    pub current_player: usize,
    pub turn_number: u16,
    pub phase: TurnPhase,
    pub log: Vec<String>,
    pub language: Language,
}

impl Game {
    pub fn new(language: Language) -> Self {
        let mut rng = thread_rng();

        let mut deck1: Vec<usize> = (0..ALL_CARDS.len()).cycle().take(20).collect();
        deck1.shuffle(&mut rng);
        let mut deck2: Vec<usize> = (0..ALL_CARDS.len()).cycle().take(20).collect();
        deck2.shuffle(&mut rng);

        let mut player1 = Player::new(deck1, PlayerType::Human);
        let mut player2 = Player::new(deck2, PlayerType::Computer);

        for _ in 0..3 {
            player1.draw();
            player2.draw();
        }

        player2.draw();

        let l = L::new(language);
        Self {
            players: [player1, player2],
            current_player: 0,
            turn_number: 1,
            phase: TurnPhase::Main,
            log: vec![l.game_started().to_string()],
            language,
        }
    }

    pub fn opponent(&self) -> usize {
        1 - self.current_player
    }

    pub fn l(&self) -> L {
        L::new(self.language)
    }

    pub fn start_turn(&mut self) {
        let cp = self.current_player;
        let tn = self.turn_number;
        let l = self.l();

        let p = &mut self.players[cp];
        p.max_mana = (tn as u8).min(10);
        p.current_mana = p.max_mana;

        let drawn = p.draw();
        if let Some(card) = drawn {
            self.log.push(l.turn_drew(tn, card.name));
        }

        for minion in &mut p.board {
            minion.can_attack = true;
        }

        self.log
            .push(l.player_turn(cp + 1, p.current_mana, p.max_mana));
    }

    pub fn play_card(&mut self, hand_index: usize) -> ActionStatus {
        if self.phase.is_game_over() {
            return ActionStatus::Failure(self.l().err_game_over().to_string());
        }

        let cp = self.current_player;
        let opp = self.opponent();
        let l = self.l();

        if hand_index >= self.players[cp].hand.len() {
            return ActionStatus::Failure(l.err_invalid_hand().to_string());
        }

        let card_idx = self.players[cp].hand[hand_index];
        let card = &ALL_CARDS[card_idx];

        if card.cost > self.players[cp].current_mana {
            return ActionStatus::Failure(l.err_not_enough_mana().to_string());
        }

        self.players[cp].current_mana -= card.cost;

        match card.card_type {
            CardType::Minion { attack, health } => {
                let minion = MinionOnBoard {
                    def_index: card_idx,
                    attack,
                    health,
                    can_attack: false,
                };
                self.players[cp].board.push(minion);
                self.players[cp].hand.remove(hand_index);
                ActionStatus::Success(l.played_minion(card.name, attack, health))
            }
            CardType::Spell { damage } => {
                let dmg = damage.min(self.players[opp].health);
                self.players[opp].health -= dmg;
                self.players[cp].hand.remove(hand_index);

                if self.players[opp].health == 0 {
                    self.phase = TurnPhase::GameOver { winner: cp };
                    self.log.push(l.player_wins(cp + 1));
                }

                ActionStatus::Success(l.cast_spell(card.name, dmg))
            }
        }
    }

    pub fn attack_with_minion(&mut self, board_index: usize) -> ActionStatus {
        if self.phase.is_game_over() {
            return ActionStatus::Failure(self.l().err_game_over().to_string());
        }

        let cp = self.current_player;
        let opp = self.opponent();
        let l = self.l();

        if board_index >= self.players[cp].board.len() {
            return ActionStatus::Failure(l.err_invalid_board().to_string());
        }

        if !self.players[cp].board[board_index].can_attack {
            return ActionStatus::Failure(l.err_cannot_attack().to_string());
        }

        let attack = self.players[cp].board[board_index].attack;
        self.players[cp].board[board_index].can_attack = false;

        let minion_name = ALL_CARDS[self.players[cp].board[board_index].def_index].name;

        let dmg = attack.min(self.players[opp].health);
        self.players[opp].health -= dmg;

        self.log.push(l.attacked(minion_name, dmg));

        if self.players[opp].health == 0 {
            self.phase = TurnPhase::GameOver { winner: cp };
            self.log.push(l.player_wins(cp + 1));
        }

        ActionStatus::Success(l.deals_damage(minion_name, dmg))
    }

    pub fn end_turn(&mut self) {
        if self.phase.is_game_over() {
            return;
        }

        if self.current_player == 1 {
            self.turn_number += 1;
        }
        self.current_player = self.opponent();
        self.start_turn();
    }

    pub fn do_computer_turn(&mut self) {
        use std::thread::sleep;
        use std::time::Duration;

        if self.phase.is_game_over() {
            return;
        }

        sleep(Duration::from_millis(600));

        // Play cards from highest cost to lowest
        loop {
            if self.phase.is_game_over() {
                return;
            }
            let cp = self.current_player;
            let mut best_idx = None;
            let mut best_cost = 0u8;
            for (i, &card_idx) in self.players[cp].hand.iter().enumerate() {
                let card = &ALL_CARDS[card_idx];
                if card.cost <= self.players[cp].current_mana && card.cost > best_cost {
                    best_idx = Some(i);
                    best_cost = card.cost;
                }
            }
            match best_idx {
                Some(idx) => match self.play_card(idx) {
                    ActionStatus::Success(msg) => {
                        self.log.push(msg);
                        sleep(Duration::from_millis(300));
                    }
                    _ => break,
                },
                None => break,
            }
        }

        if self.phase.is_game_over() {
            return;
        }

        // Attack with all minions that can attack
        for i in 0..self.players[self.current_player].board.len() {
            if self.phase.is_game_over() {
                return;
            }
            if self.players[self.current_player].board[i].can_attack {
                if let ActionStatus::Success(msg) = self.attack_with_minion(i) {
                    self.log.push(msg);
                    sleep(Duration::from_millis(300));
                }
            }
        }

        if self.phase.is_game_over() {
            return;
        }
        self.end_turn();
    }
}

impl TurnPhase {
    pub fn is_game_over(&self) -> bool {
        matches!(self, TurnPhase::GameOver { .. })
    }
}
