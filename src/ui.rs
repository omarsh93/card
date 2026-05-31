use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{block::Title, Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::game::{CardType, Game, Player, ALL_CARDS};

fn l(game: &Game) -> crate::i18n::L {
    crate::i18n::L::new(game.language)
}

fn render_player_info(
    frame: &mut Frame,
    area: Rect,
    player: &Player,
    label: &str,
    is_active: bool,
    game: &Game,
) {
    let block = Block::default()
        .title(format!(" {} ", label))
        .borders(Borders::ALL)
        .border_style(if is_active {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(inner);

    let i = l(game);

    let hp_style = if player.health <= 10 {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Green)
    };

    let hp_text = Line::from(vec![
        Span::styled(
            format!("{} ", i.hp()),
            Style::default().fg(Color::White),
        ),
        Span::styled(format!("{}", player.health), hp_style),
        Span::raw("  "),
        Span::styled(
            format!("{} ", i.mana()),
            Style::default().fg(Color::White),
        ),
        Span::styled(
            format!("{}/{}", player.current_mana, player.max_mana),
            Style::default().fg(Color::Cyan),
        ),
    ]);
    frame.render_widget(Paragraph::new(hp_text), chunks[0]);

    let hand_text = Line::from(vec![
        Span::styled(
            format!("{} ", i.hand()),
            Style::default().fg(Color::White),
        ),
        Span::styled(
            format!("{} {}", player.hand.len(), i.cards()),
            Style::default().fg(Color::Magenta),
        ),
        Span::raw("  "),
        Span::styled(
            format!("{} ", i.board()),
            Style::default().fg(Color::White),
        ),
        Span::styled(
            format!("{} {}", player.board.len(), i.minions()),
            Style::default().fg(Color::Magenta),
        ),
    ]);
    frame.render_widget(Paragraph::new(hand_text), chunks[1]);
}

fn render_minion_card(frame: &mut Frame, area: Rect, def_index: usize, attack: u8, health: u8, can_attack: bool) {
    let card = &ALL_CARDS[def_index];

    let border_style = if can_attack {
        Style::default().fg(Color::Green)
    } else {
        Style::default().fg(Color::White)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(Title::from(card.name));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let atk_color = if can_attack {
        Color::Green
    } else {
        Color::DarkGray
    };

    let stats = vec![
        Span::styled(
            format!("{}", attack),
            Style::default().fg(atk_color).add_modifier(Modifier::BOLD),
        ),
        Span::raw("/"),
        Span::styled(
            format!("{}", health),
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
    ];
    frame.render_widget(Paragraph::new(Line::from(stats)).centered(), inner);
}

fn render_hand_card(frame: &mut Frame, area: Rect, def_index: usize, can_afford: bool, game: &Game) {
    let card = &ALL_CARDS[def_index];
    let border_style = if can_afford {
        Style::default().fg(Color::White)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(Title::from(card.name));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let cost_style = if can_afford {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let i = l(game);
    let top = Line::from(vec![
        Span::styled(format!("{}", card.cost), cost_style),
        Span::styled(i.mana_suffix(), cost_style),
    ]);
    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(inner);
    frame.render_widget(Paragraph::new(top).centered(), inner_chunks[0]);

    match card.card_type {
        CardType::Minion { attack, health } => {
            let stats = Line::from(vec![
                Span::styled(
                    format!("{}", attack),
                    Style::default().fg(Color::Green),
                ),
                Span::raw("/"),
                Span::styled(
                    format!("{}", health),
                    Style::default().fg(Color::Red),
                ),
            ]);
            frame.render_widget(Paragraph::new(stats).centered(), inner_chunks[1]);
        }
        CardType::Spell { damage } => {
            let text = Line::from(vec![Span::styled(
                format!("{} {}", damage, i.dmg_suffix()),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]);
            frame.render_widget(Paragraph::new(text).centered(), inner_chunks[1]);
        }
    }
}

pub fn render_game(frame: &mut Frame, game: &Game) {
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // [0] P2 info
            Constraint::Length(5),  // [1] P2 board
            Constraint::Length(1),  // [2] battlefield
            Constraint::Min(3),     // [3] log
            Constraint::Length(3),  // [4] P1 info
            Constraint::Length(5),  // [5] P1 board
            Constraint::Length(5),  // [6] P1 hand
            Constraint::Length(4),  // [7] controls
        ])
        .split(frame.area());

    let i = l(game);

    let p1 = &game.players[0];
    let p2 = &game.players[1];

    render_player_info(
        frame,
        areas[0],
        p2,
        &i.player_label(2),
        game.current_player == 1,
        game,
    );

    render_board(frame, areas[1], p2, true, game);

    let divider = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(Title::from(i.battlefield()));
    frame.render_widget(divider, areas[2]);

    render_log(frame, areas[3], game);

    render_player_info(
        frame,
        areas[4],
        p1,
        &i.player_label(1),
        game.current_player == 0,
        game,
    );

    render_board(frame, areas[5], p1, game.current_player != 0, game);

    render_hand(frame, areas[6], p1, game);

    render_controls(frame, areas[7], game);
}

fn render_board(frame: &mut Frame, area: Rect, player: &Player, is_opponent: bool, game: &Game) {
    if player.board.is_empty() {
        let i = l(game);
        let text = if is_opponent {
            i.empty_board()
        } else {
            i.empty_board_you()
        };
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                text,
                Style::default().fg(Color::DarkGray),
            ))),
            area,
        );
        return;
    }

    let constraints: Vec<Constraint> = (0..player.board.len())
        .map(|_| Constraint::Ratio(1, player.board.len() as u32))
        .collect();

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    for (i, minion) in player.board.iter().enumerate() {
        if i >= chunks.len() {
            break;
        }
        let can_attack = minion.can_attack && !is_opponent;
        render_minion_card(
            frame,
            chunks[i],
            minion.def_index,
            minion.attack,
            minion.health,
            can_attack,
        );
    }
}

fn render_hand(frame: &mut Frame, area: Rect, player: &Player, game: &Game) {
    if player.hand.is_empty() {
        let i = l(game);
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                i.no_cards(),
                Style::default().fg(Color::DarkGray),
            ))),
            area,
        );
        return;
    }

    let constraints: Vec<Constraint> = (0..player.hand.len())
        .map(|_| Constraint::Ratio(1, player.hand.len() as u32))
        .collect();

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    for (i, &card_idx) in player.hand.iter().enumerate() {
        if i >= chunks.len() {
            break;
        }
        let can_afford = ALL_CARDS[card_idx].cost <= player.current_mana;
        render_hand_card(frame, chunks[i], card_idx, can_afford, game);
    }
}

fn render_log(frame: &mut Frame, area: Rect, game: &Game) {
    let i = l(game);
    let block = Block::default()
        .title(i.log_label())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let start = if game.log.len() > 4 {
        game.log.len() - 4
    } else {
        0
    };

    let items: Vec<ListItem> = game.log[start..]
        .iter()
        .map(|s| ListItem::new(Line::from(Span::raw(s))))
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}

fn render_controls(frame: &mut Frame, area: Rect, game: &Game) {
    let i = l(game);

    if game.phase.is_game_over() {
        let winner = match game.phase {
            crate::game::TurnPhase::GameOver { winner } => winner,
            _ => 0,
        };
        let text = Text::from(vec![
            Line::from(Span::styled(
                i.player_wins_title(winner + 1),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                i.quit_restart(),
                Style::default().fg(Color::DarkGray),
            )),
        ]);
        frame.render_widget(Paragraph::new(text).centered(), area);
        return;
    }

    let controls = Text::from(vec![
        Line::from(Span::styled(
            i.turn_header(game.turn_number, game.current_player + 1),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            i.controls_line1(),
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(Span::styled(
            i.controls_line2(),
            Style::default().fg(Color::DarkGray),
        )),
    ]);
    frame.render_widget(Paragraph::new(controls), area);
}
