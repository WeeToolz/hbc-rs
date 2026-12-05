//! HBC controller dashboard state. The application owns scanning and drawing.

use ogc_controller::{
    Buttons, ControllerId, ControllerKind, ControllerRoster, ControllerSnapshot, ControllerSource,
    ControllerState, RosterAction,
};

use crate::app::Input;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HomeRosterPage {
    #[default]
    PairControllers,
    PairInfoButton,
    PairInfo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HomeRosterAction {
    Pass,
    Consumed,
    Scan,
}

impl HomeRosterPage {
    /// Pair Info owns input until the user returns to the roster.
    pub fn update(&mut self, pressed: &[Input], confirm: Option<Self>) -> HomeRosterAction {
        if *self == Self::PairInfo {
            if confirm.is_some() || pressed.contains(&Input::Back) || pressed.contains(&Input::Home)
            {
                *self = Self::PairInfoButton;
            }
            return HomeRosterAction::Consumed;
        }
        match confirm {
            Some(Self::PairControllers) => {
                *self = Self::PairControllers;
                return HomeRosterAction::Scan;
            }
            Some(Self::PairInfoButton) => {
                *self = Self::PairInfo;
                return HomeRosterAction::Consumed;
            }
            _ => {}
        }
        if pressed.contains(&Input::Left) {
            *self = Self::PairControllers;
        } else if pressed.contains(&Input::Right) {
            *self = Self::PairInfoButton;
        }
        HomeRosterAction::Pass
    }
}

#[derive(Default)]
pub struct ControllerDashboard {
    roster: ControllerRoster,
    open: bool,
    discovery: Discovery,
}

#[derive(Default)]
enum Discovery {
    #[default]
    Idle,
    Scanning {
        command_failures: u32,
    },
    Ended,
    Failed,
}

impl ControllerDashboard {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn slots(&self) -> &[Option<ogc_controller::RosterPlayer>; 4] {
        self.roster.slots()
    }

    pub fn is_full(&self) -> bool {
        self.slots().iter().all(Option::is_some)
    }

    pub fn status(&self) -> Option<&'static str> {
        if self.is_full() {
            return Some("All slots in use");
        }
        match self.discovery {
            Discovery::Idle => None,
            Discovery::Scanning { .. } => Some("Scanning. Put the controller in pairing mode."),
            Discovery::Ended => Some("Scan ended"),
            Discovery::Failed => Some("Scan failed. Try again."),
        }
    }

    pub fn discovery_requested(&mut self, accepted: bool, command_failures: u32) {
        if accepted && matches!(self.discovery, Discovery::Scanning { .. }) {
            return;
        }
        self.discovery = if accepted {
            Discovery::Scanning { command_failures }
        } else {
            Discovery::Failed
        };
    }

    pub fn observe_discovery(
        &mut self,
        searching: bool,
        command_failures: u32,
        inquiry_failed: bool,
    ) {
        if let Discovery::Scanning {
            command_failures: initial_failures,
        } = self.discovery
        {
            if inquiry_failed && command_failures != initial_failures {
                self.discovery = Discovery::Failed;
            } else if !searching {
                self.discovery = Discovery::Ended;
            }
        }
    }

    /// Returns whether input belongs to the dashboard and whether to start discovery.
    pub fn update(
        &mut self,
        snapshot: &ControllerSnapshot,
        sync_pressed: bool,
        can_open: bool,
        allow_find_shortcuts: bool,
    ) -> (bool, bool) {
        let connected = snapshot.controllers().iter().filter_map(|state| {
            snapshot
                .controller_id(state.source)
                .filter(|_| state.connected)
                .map(|id| (id, *state))
        });
        self.update_roster(
            connected,
            sync_pressed,
            can_open && (sync_pressed || opens_dashboard(snapshot)),
            allow_find_shortcuts,
        )
    }

    fn update_roster(
        &mut self,
        connected: impl Iterator<Item = (ControllerId, ControllerState)> + Clone,
        sync_pressed: bool,
        open_requested: bool,
        allow_find_shortcuts: bool,
    ) -> (bool, bool) {
        if !self.open {
            self.roster.sync_presence(connected);
            if open_requested {
                self.open = true;
                if !matches!(self.discovery, Discovery::Scanning { .. }) {
                    self.discovery = Discovery::Idle;
                }
                return (true, sync_pressed && !self.is_full());
            }
            return (false, false);
        }

        match self.roster.update(connected) {
            RosterAction::Ready | RosterAction::Back => {
                self.open = false;
                (true, false)
            }
            action => {
                let search = sync_pressed
                    || (allow_find_shortcuts
                        && matches!(action, RosterAction::FindRemotes | RosterAction::FindPads));
                (true, search && !self.is_full())
            }
        }
    }
}

fn opens_dashboard(snapshot: &ControllerSnapshot) -> bool {
    snapshot
        .controllers()
        .iter()
        .filter(|state| state.connected)
        .any(|state| {
            let chord = match state.source {
                ControllerSource::GameCube(_) | ControllerSource::UsbGameCube { .. } => {
                    return false;
                }
                _ if matches!(
                    state.kind,
                    ControllerKind::JoyConLeft | ControllerKind::JoyConRight
                ) =>
                {
                    Buttons::SL | Buttons::SR
                }
                // Wii Plus and Minus use the normalized Start and Select bits.
                _ => Buttons::START | Buttons::SELECT,
            };
            (state.buttons & chord) == chord && state.buttons_down.contains(chord)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_pair_button_starts_scan_without_opening_help() {
        let mut page = HomeRosterPage::default();
        assert_eq!(page.update(&[], Some(page)), HomeRosterAction::Scan);
        assert_eq!(page, HomeRosterPage::PairControllers);
        assert_eq!(page.update(&[Input::Right], None), HomeRosterAction::Pass);
        assert_eq!(page, HomeRosterPage::PairInfoButton);
        assert_eq!(page.update(&[], Some(page)), HomeRosterAction::Consumed);
        assert_eq!(page, HomeRosterPage::PairInfo);
    }

    #[test]
    fn home_roster_pair_info_returns_to_the_roster_and_consumes_back() {
        let mut page = HomeRosterPage::default();
        assert_eq!(page.update(&[Input::Down], None), HomeRosterAction::Pass);
        assert_eq!(
            page.update(&[], Some(HomeRosterPage::PairInfoButton)),
            HomeRosterAction::Consumed
        );
        assert_eq!(page, HomeRosterPage::PairInfo);
        assert_eq!(
            page.update(&[Input::Down], None),
            HomeRosterAction::Consumed
        );
        assert_eq!(page, HomeRosterPage::PairInfo);
        assert_eq!(
            page.update(&[Input::Back], None),
            HomeRosterAction::Consumed
        );
        assert_eq!(page, HomeRosterPage::PairInfoButton);
        assert_eq!(page.update(&[Input::Home], None), HomeRosterAction::Pass);
    }

    fn controller(source: ControllerSource, held: Buttons, down: Buttons) -> ControllerState {
        ControllerState {
            kind: match source {
                ControllerSource::GameCube(_) => ControllerKind::GameCube,
                _ => ControllerKind::WiiRemote,
            },
            source,
            connected: true,
            buttons: held,
            buttons_down: down,
            ..ControllerState::empty()
        }
    }

    fn gamecube(held: Buttons, down: Buttons) -> ControllerSnapshot {
        let mut snapshot = ControllerSnapshot::empty();
        snapshot.push(controller(ControllerSource::GameCube(0), held, down));
        snapshot
    }

    #[test]
    fn gamecube_home_chord_does_not_open_dashboard() {
        let chord = Buttons::Z | Buttons::START;
        let held = gamecube(chord, Buttons::empty());
        let pressed = gamecube(chord, Buttons::START);
        let simultaneous = gamecube(chord, chord);
        let mut dashboard = ControllerDashboard::default();
        assert_eq!(dashboard.update(&held, false, true, true), (false, false));
        assert_eq!(
            dashboard.update(&pressed, false, false, true),
            (false, false)
        );
        assert_eq!(
            dashboard.update(&pressed, false, true, true),
            (false, false)
        );
        assert_eq!(
            dashboard.update(&simultaneous, false, true, true),
            (false, false)
        );
        assert!(!dashboard.is_open());
    }

    #[test]
    fn sync_opens_dashboard_and_requests_one_scan() {
        let mut dashboard = ControllerDashboard::default();
        let empty = ControllerSnapshot::empty();
        assert_eq!(dashboard.update(&empty, true, true, true), (true, true));
        assert_eq!(dashboard.update(&empty, false, true, true), (true, false));
    }

    #[test]
    fn full_roster_blocks_sync_and_down_until_a_port_opens() {
        let mut dashboard = ControllerDashboard::default();
        let pad = |port| {
            let source = ControllerSource::GameCube(port);
            (
                ControllerId {
                    source,
                    generation: 1,
                },
                controller(source, Buttons::DOWN, Buttons::DOWN),
            )
        };
        let full = (0..4).map(pad);
        assert_eq!(
            dashboard.update_roster(full.clone(), true, true, true),
            (true, false)
        );
        assert_eq!(
            dashboard.update_roster(full, false, false, true),
            (true, false)
        );
        assert_eq!(dashboard.status(), Some("All slots in use"));

        let open = [0, 2, 3].into_iter().map(pad);
        assert_eq!(
            dashboard.update_roster(open, false, false, true),
            (true, true)
        );
        assert_eq!(dashboard.status(), None);
        assert!(dashboard.slots()[1].is_none());
        assert_eq!(
            dashboard.slots()[2].unwrap().id.source,
            ControllerSource::GameCube(2)
        );
    }

    #[test]
    fn discovery_status_tracks_backend_state() {
        let mut dashboard = ControllerDashboard::default();
        dashboard.observe_discovery(true, 3, false);
        dashboard.observe_discovery(false, 3, false);
        assert_eq!(dashboard.status(), None);

        dashboard.discovery_requested(true, 3);
        dashboard.observe_discovery(true, 3, true);
        assert_eq!(
            dashboard.status(),
            Some("Scanning. Put the controller in pairing mode.")
        );
        dashboard.observe_discovery(false, 3, true);
        assert_eq!(dashboard.status(), Some("Scan ended"));

        dashboard.discovery_requested(true, 3);
        dashboard.observe_discovery(true, 4, true);
        assert_eq!(dashboard.status(), Some("Scan failed. Try again."));
        dashboard.discovery_requested(false, 4);
        assert_eq!(dashboard.status(), Some("Scan failed. Try again."));
    }
}
