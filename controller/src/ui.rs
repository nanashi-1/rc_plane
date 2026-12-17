use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Text},
    widgets::{Block, List, ListState, Paragraph},
};

use crate::{
    app::{App, Focus, Tab},
    gamepad::{GamepadInfo, GamepadInput},
    output::{Output, generate_output},
    sender::Sender,
};

const SELECT_FOOTER: &str = "Quit: q | Switch focus: <tab> | Down: j | Up: k | Connect: <enter>";
const IO_FOOTER: &str = "Quit: q | Switch focus: <tab>";

/// Renders the entire TUI frame for the current application state.
pub fn render(frame: &mut Frame, app: &App) {
    let main_layout = Layout::vertical([Constraint::Fill(1), Constraint::Max(1)]);
    let [main, footer] = frame.area().layout(&main_layout);

    let focus = app.focus();
    let footer_text = match focus.tab() {
        Tab::Select => {
            render_select_tab(
                frame,
                main,
                focus,
                app.gamepads(),
                app.senders(),
                app.selected_gamepad_index(),
                app.selected_sender_index(),
                app.connected_sender_index(),
            );
            SELECT_FOOTER
        }
        Tab::Io => {
            render_io_tab(
                frame,
                main,
                focus,
                app.selected_gamepad(),
                app.gamepad_input(),
            );
            IO_FOOTER
        }
    };

    match app.error_msg() {
        Some(msg) => frame.render_widget(Paragraph::new(msg).red().bold(), footer),
        None => frame.render_widget(Paragraph::new(footer_text), footer),
    }
}

fn render_select_tab(
    frame: &mut Frame,
    area: Rect,
    focus: Focus,
    gamepads: &[GamepadInfo],
    senders: &[Sender],
    selected_gamepad: Option<usize>,
    selected_sender: Option<usize>,
    connected_sender: Option<usize>,
) {
    let layout = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]);
    let [left, right] = area.layout(&layout);

    let gamepad_block = focused_block(focus, Focus::Gamepad, "Gamepads");
    let sender_block = focused_block(focus, Focus::Sender, "Senders");

    let gamepad_infos = gamepads.iter().map(|info| {
        format!(
            "{} (Id: {}, Power Info: {:?})",
            info.name, info.id, info.power_info
        )
    });
    let gamepad_list = List::new(gamepad_infos)
        .block(gamepad_block)
        .highlight_style(Style::new().yellow())
        .highlight_symbol("> ".red());

    let mut gamepad_state = ListState::default().with_selected(selected_gamepad);

    let sender_infos = senders.iter().enumerate().map(|(idx, info)| {
        if let Some(connected_sender) = connected_sender
            && idx == connected_sender
        {
            return Text::from(format!("(*) {} (Type: {:?})", info.name, info.type_)).green();
        }

        Text::from(format!("{} (Type: {:?})", info.name, info.type_))
    });
    let sender_list = List::new(sender_infos)
        .block(sender_block)
        .highlight_style(Style::new().yellow())
        .highlight_symbol("> ".red());

    let mut sender_state = ListState::default().with_selected(selected_sender);

    frame.render_stateful_widget(gamepad_list, left, &mut gamepad_state);
    frame.render_stateful_widget(sender_list, right, &mut sender_state);
}

fn render_io_tab(
    frame: &mut Frame,
    area: Rect,
    focus: Focus,
    selected_gamepad: Option<&GamepadInfo>,
    gamepad_input: &GamepadInput,
) {
    let layout = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]);
    let [left, right] = area.layout(&layout);

    let input_block = focused_block(focus, Focus::Input, "Input");
    let output_block = focused_block(focus, Focus::Output, "Output");

    let infos = match selected_gamepad {
        Some(selected) => {
            Paragraph::new(format_gamepad_status(selected, gamepad_input)).block(input_block)
        }
        None => Paragraph::new("Please connect to a controller first.").block(input_block),
    };

    let out = match selected_gamepad {
        Some(_) => {
            let output = generate_output(gamepad_input);

            Paragraph::new(format_out(&output)).block(output_block)
        }
        None => Paragraph::new("Please connect to a controller first.").block(output_block),
    };

    frame.render_widget(infos, left);
    frame.render_widget(out, right);
}

fn format_gamepad_status(selected: &GamepadInfo, input: &GamepadInput) -> Text<'static> {
    Text::from(vec![
        Line::from(format!("Device: {}", selected.name)),
        Line::from(format!("Id: {}", selected.id)),
        Line::raw(""),
        Line::from(format!("North: {}", input.north)),
        Line::from(format!("East: {}", input.east)),
        Line::from(format!("West: {}", input.west)),
        Line::from(format!("South: {}", input.south)),
        Line::raw(""),
        Line::raw("D-Pad:"),
        Line::from(format!("    Left: {}", input.left)),
        Line::from(format!("    Right: {}", input.right)),
        Line::from(format!("    Up: {}", input.up)),
        Line::from(format!("    Down: {}", input.down)),
        Line::raw(""),
        Line::raw("Triggers:"),
        Line::from(format!("    Left: {}", input.left_trigger)),
        Line::from(format!("    Right: {}", input.right_trigger)),
        Line::raw(""),
        Line::raw("Sticks:"),
        Line::from(format!("    Left: ({}, {})", input.left_x, input.left_y)),
        Line::from(format!("    Right: ({}, {})", input.right_x, input.right_y)),
    ])
}

fn format_out(output: &Output) -> Text<'static> {
    Text::from(vec![
        Line::from(format!("Thrust: {}", output.thrust)),
        Line::from(format!("Pitch: {}", output.pitch)),
        Line::from(format!("Yaw: {}", output.yaw)),
        Line::from(format!("Roll: {}", output.roll)),
    ])
}

fn focused_block(focus: Focus, target: Focus, title: &str) -> Block<'_> {
    let block = Block::bordered().title(title);
    if focus == target {
        block.border_style(Style::default().fg(ratatui::style::Color::Green))
    } else {
        block
    }
}
