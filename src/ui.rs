use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::solana::WalletInfo;

pub fn draw(frame: &mut Frame, wallet: &WalletInfo) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .split(frame.area());

    // top block — address + balance
    let info_text = vec![
        Line::from(vec![
            Span::styled("  address : ", Style::default().fg(Color::DarkGray)),
            Span::styled(&wallet.address, Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::styled("  balance : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.4} SOL", wallet.balance_sol),
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    let info_block = Paragraph::new(info_text).block(
        Block::default()
            .title(" ◎ SoLazy ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta)),
    );

    frame.render_widget(info_block, chunks[0]);

    // bottom block — last 5 transactions
    let items: Vec<ListItem> = wallet
        .transactions
        .iter()
        .enumerate()
        .map(|(i, sig)| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("  {} ", i + 1),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(sig, Style::default().fg(Color::Yellow)),
            ]))
        })
        .collect();

    let tx_list = List::new(items).block(
        Block::default()
            .title(" recent transactions ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );

    frame.render_widget(tx_list, chunks[1]);
}
