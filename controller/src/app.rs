use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use gilrs::{EventType, Gilrs};
use ratatui::DefaultTerminal;

use crate::{
    gamepad::{GamepadInfo, GamepadInput},
    output::generate_output,
    sender::{OpenSender, Sender},
    ui,
};

const POLL_INTERVAL: Duration = Duration::from_millis(1);
const PORT_POLL_INTERVAL: Duration = Duration::from_millis(500);
const ERROR_MSG_INTERVAL: Duration = Duration::from_millis(1000);

/// Top-level views in the TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Select,
    Io,
}

/// Active panel focus across both tabs.
///
/// Combining tab and section into one enum ensures invalid tab/section
/// combinations cannot be represented.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    #[default]
    Gamepad,
    Sender,
    Input,
    Output,
}

impl Focus {
    /// Returns the tab that owns this focus section.
    pub const fn tab(self) -> Tab {
        match self {
            Self::Gamepad | Self::Sender => Tab::Select,
            Self::Input | Self::Output => Tab::Io,
        }
    }

    /// Advances focus to the next section in tab order.
    pub const fn next(self) -> Self {
        match self {
            Self::Gamepad => Self::Sender,
            Self::Sender => Self::Input,
            Self::Input => Self::Output,
            Self::Output => Self::Gamepad,
        }
    }
}

/// Application state for the controller TUI.
pub struct App {
    gilrs: Gilrs,
    gamepads: Vec<GamepadInfo>,
    senders: Vec<Sender>,
    focus: Focus,
    selected_gamepad: Option<usize>,
    selected_sender: Option<usize>,
    connected_sender: Option<(usize, OpenSender)>,
    gamepad_input: GamepadInput,

    error_msg: Option<(String, Instant)>,
}

impl App {
    /// Initializes `gilrs` and populates the initial list of connected gamepads.
    pub fn new() -> color_eyre::Result<Self> {
        let gilrs = Gilrs::new()
            .map_err(|err| color_eyre::eyre::eyre!("failed to initialize gilrs: {err}"))?;
        let gamepads = GamepadInfo::list_connected(&gilrs);
        let selected_gamepad = reconcile_selection(None, gamepads.len());
        let senders = Sender::list_senders()?;
        let selected_sender = reconcile_selection(None, senders.len());

        Ok(Self {
            gilrs,
            gamepads,
            senders,
            focus: Focus::default(),
            selected_gamepad,
            selected_sender,
            connected_sender: None,
            gamepad_input: GamepadInput::default(),
            error_msg: None,
        })
    }

    /// Runs the main event and rendering loop until the user quits.
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        let mut last_port_poll = Instant::now() - PORT_POLL_INTERVAL;
        loop {
            self.poll_gamepad_events();

            match self.write_msg_to_sender() {
                Ok(_) => (),
                Err(e) => {
                    self.connected_sender = None;
                    self.error_msg = Some((e.to_string(), Instant::now()));
                }
            }

            if last_port_poll.elapsed() >= PORT_POLL_INTERVAL {
                self.poll_senders().map_err(std::io::Error::other)?;
                last_port_poll = Instant::now();
            }

            self.clear_error_msg();

            terminal.draw(|frame| ui::render(frame, self))?;

            if self.poll_terminal_events()? {
                return Ok(());
            }
        }
    }

    pub fn clear_error_msg(&mut self) {
        if let Some((_, instant)) = self.error_msg
            && instant.elapsed() >= ERROR_MSG_INTERVAL
        {
            self.error_msg = None;
        }
    }

    fn write_msg_to_sender(&mut self) -> color_eyre::Result<()> {
        let gamepad_input = self.gamepad_input;
        if let Some((_, sender)) = &mut self.connected_sender {
            sender.write(generate_output(&gamepad_input).as_bytes())?;
        }

        Ok(())
    }

    pub const fn focus(&self) -> Focus {
        self.focus
    }

    pub fn senders(&self) -> &[Sender] {
        &self.senders
    }

    pub const fn selected_gamepad_index(&self) -> Option<usize> {
        self.selected_gamepad
    }

    pub const fn selected_sender_index(&self) -> Option<usize> {
        self.selected_sender
    }

    pub fn connected_sender_index(&self) -> Option<usize> {
        self.connected_sender.as_ref().map(|(idx, _)| *idx)
    }

    pub fn connected_sender(&self) -> Option<&Sender> {
        self.connected_sender_index()
            .and_then(|idx| self.senders().get(idx))
    }

    pub fn selected_gamepad(&self) -> Option<&GamepadInfo> {
        self.selected_gamepad.and_then(|idx| self.gamepads.get(idx))
    }

    pub const fn gamepad_input(&self) -> &GamepadInput {
        &self.gamepad_input
    }

    pub fn error_msg(&self) -> Option<&str> {
        self.error_msg.as_ref().map(|(msg, _)| msg.as_str())
    }

    fn poll_gamepad_events(&mut self) {
        let mut topology_changed = false;

        while let Some(ev) = self.gilrs.next_event() {
            match ev.event {
                EventType::Connected | EventType::Disconnected => topology_changed = true,
                other => self.gamepad_input.apply_event(&other),
            }
        }

        if topology_changed {
            self.gamepads = GamepadInfo::list_connected(&self.gilrs);
            self.selected_gamepad = reconcile_selection(self.selected_gamepad, self.gamepads.len());
        }
    }

    fn poll_senders(&mut self) -> color_eyre::Result<()> {
        self.senders = Sender::list_senders()?;

        Ok(())
    }

    fn poll_terminal_events(&mut self) -> std::io::Result<bool> {
        if event::poll(POLL_INTERVAL)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            return Ok(self.handle_key_event(key));
        }

        Ok(false)
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Tab => self.focus = self.focus.next(),
            KeyCode::Char('j') if self.focus == Focus::Gamepad => {
                self.selected_gamepad = next_selection(self.selected_gamepad, self.gamepads.len());
            }
            KeyCode::Char('k') if self.focus == Focus::Gamepad => {
                self.selected_gamepad = prev_selection(self.selected_gamepad);
            }
            KeyCode::Char('j') if self.focus == Focus::Sender => {
                self.selected_sender = next_selection(self.selected_sender, self.senders.len());
            }
            KeyCode::Char('k') if self.focus == Focus::Sender => {
                self.selected_sender = prev_selection(self.selected_sender);
            }
            KeyCode::Enter if self.focus == Focus::Sender => {
                let selected_index = self.selected_sender.unwrap_or(0);
                let sender = self.senders().get(selected_index);

                if sender.is_none() {
                    return false;
                }

                match sender.unwrap().open() {
                    Ok(open_sender) => self.connected_sender = Some((selected_index, open_sender)),
                    Err(e) => self.error_msg = Some((e.to_string(), Instant::now())),
                }
            }
            _ => {}
        }

        false
    }
}

fn reconcile_selection(selected: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        None
    } else {
        Some(selected.filter(|&idx| idx < count).unwrap_or(0))
    }
}

fn next_selection(selected: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    selected.map(|idx| (idx + 1).min(last))
}

fn prev_selection(selected: Option<usize>) -> Option<usize> {
    selected.map(|idx| idx.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_cycles_through_all_sections_and_tabs() {
        let focus = Focus::Gamepad;
        assert_eq!(focus.tab(), Tab::Select);

        let focus = focus.next();
        assert_eq!(focus, Focus::Sender);
        assert_eq!(focus.tab(), Tab::Select);

        let focus = focus.next();
        assert_eq!(focus, Focus::Input);
        assert_eq!(focus.tab(), Tab::Io);

        let focus = focus.next();
        assert_eq!(focus, Focus::Output);
        assert_eq!(focus.tab(), Tab::Io);

        let focus = focus.next();
        assert_eq!(focus, Focus::Gamepad);
        assert_eq!(focus.tab(), Tab::Select);
    }

    #[test]
    fn reconcile_selection_handles_empty_and_out_of_bounds() {
        assert_eq!(reconcile_selection(Some(0), 0), None);
        assert_eq!(reconcile_selection(None, 2), Some(0));
        assert_eq!(reconcile_selection(Some(1), 2), Some(1));
        assert_eq!(reconcile_selection(Some(2), 2), Some(0));
        assert_eq!(reconcile_selection(Some(3), 2), Some(0));
    }

    #[test]
    fn selection_movement_clamps_to_valid_bounds() {
        assert_eq!(next_selection(None, 3), None);
        assert_eq!(next_selection(Some(0), 0), None);
        assert_eq!(next_selection(Some(0), 2), Some(1));
        assert_eq!(next_selection(Some(1), 2), Some(1));

        assert_eq!(prev_selection(None), None);
        assert_eq!(prev_selection(Some(0)), Some(0));
        assert_eq!(prev_selection(Some(2)), Some(1));
    }
}
