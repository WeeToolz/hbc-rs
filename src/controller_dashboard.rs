//! HBC controller dashboard state. The application owns scanning and drawing.

use ogc_controller::{
    Buttons, ControllerKind, ControllerRoster, ControllerSnapshot, ControllerSource, RosterAction,
};

#[derive(Default)]
pub struct ControllerDashboard {
    roster: ControllerRoster,
    open: bool,
    status: Option<&'static str>,
}

impl ControllerDashboard {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn slots(&self) -> &[Option<ogc_controller::RosterPlayer>; 4] {
        self.roster.slots()
    }

    pub fn status(&self) -> Option<&'static str> {
        self.status
    }

    pub fn set_status(&mut self, status: Option<&'static str>) {
        self.status = status;
    }

    /// Returns whether input belongs to the dashboard and whether to start discovery.
    pub fn update(
        &mut self,
        snapshot: &ControllerSnapshot,
        sync_pressed: bool,
        can_open: bool,
    ) -> (bool, bool) {
        let connected = snapshot.controllers().iter().filter_map(|state| {
            snapshot
                .controller_id(state.source)
                .filter(|_| state.connected)
                .map(|id| (id, *state))
        });
        if !self.open {
            self.roster.sync_presence(connected);
            if can_open && (sync_pressed || opens_dashboard(snapshot)) {
                self.open = true;
                self.status = None;
                return (true, sync_pressed && self.can_search());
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
                    || matches!(action, RosterAction::FindRemotes | RosterAction::FindPads);
                (true, search && self.can_search())
            }
        }
    }

    fn can_search(&mut self) -> bool {
        if self.slots().iter().all(Option::is_some) {
            self.set_status(Some("All four player slots are in use."));
            false
        } else {
            true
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
                ControllerSource::GameCube(_) => Buttons::Z | Buttons::START,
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
    use ogc_controller::ControllerState;

    fn gamecube(held: Buttons, down: Buttons) -> ControllerSnapshot {
        let mut snapshot = ControllerSnapshot::empty();
        snapshot.push(ControllerState {
            kind: ControllerKind::GameCube,
            source: ControllerSource::GameCube(0),
            connected: true,
            buttons: held,
            buttons_down: down,
            ..ControllerState::empty()
        });
        snapshot
    }

    #[test]
    fn hotkey_requires_a_same_controller_edge_and_safe_screen() {
        let chord = Buttons::Z | Buttons::START;
        let held = gamecube(chord, Buttons::empty());
        let pressed = gamecube(chord, Buttons::START);
        let mut dashboard = ControllerDashboard::default();
        assert_eq!(dashboard.update(&held, false, true), (false, false));
        assert_eq!(dashboard.update(&pressed, false, false), (false, false));
        assert_eq!(dashboard.update(&pressed, false, true), (true, false));
        assert!(dashboard.is_open());
    }

    #[test]
    fn sync_opens_dashboard_and_requests_one_scan() {
        let mut dashboard = ControllerDashboard::default();
        let empty = ControllerSnapshot::empty();
        assert_eq!(dashboard.update(&empty, true, true), (true, true));
        assert_eq!(dashboard.update(&empty, false, true), (true, false));
    }
}
