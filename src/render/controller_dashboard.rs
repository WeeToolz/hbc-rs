//! Controller dashboard layout and original controller silhouettes.

use ogc_controller::{ControllerKind, ControllerSource, RosterPlayer};

use super::{Color, Frame, Rect, rect};
use crate::controller_dashboard::{ControllerDashboard, HomeRosterPage};

const WHITE: Color = Color::rgb(249, 253, 255);
const INK: Color = Color::rgb(17, 46, 66);
const BLUE: Color = Color::rgb(9, 91, 137);
const MUTED: Color = Color::rgb(60, 87, 107);
const PALE: Color = Color::rgb(230, 241, 247);
const BORDER: Color = Color::rgb(133, 162, 179);
const NAVY: Color = Color::rgb(8, 28, 45);
const KEY: Color = Color::rgb(27, 63, 85);
const ROSTER_MUTED: Color = Color::rgb(163, 191, 208);
const PANEL_WIDTH: f32 = 568.0;
const PANEL_TOP: f32 = 128.0;
const PADDING: f32 = 12.0;
const GAP: f32 = 12.0;
const COLUMN: f32 = (PANEL_WIDTH - 2.0 * PADDING - GAP) / 2.0;

fn panel_left(width: u16) -> f32 {
    ((f32::from(width) - PANEL_WIDTH) / 2.0).max(0.0)
}

pub fn home_roster_button_bounds(width: u16, page: HomeRosterPage) -> Rect {
    let left = panel_left(width);
    match page {
        HomeRosterPage::PairControllers => rect(left + PADDING, PANEL_TOP + 137.0, COLUMN, 30.0),
        HomeRosterPage::PairInfoButton => rect(
            left + PADDING + COLUMN + GAP,
            PANEL_TOP + 137.0,
            COLUMN,
            30.0,
        ),
        HomeRosterPage::PairInfo => rect(left + PADDING, PANEL_TOP + 195.0, COLUMN, 30.0),
    }
}

pub fn home_roster_button_at(
    width: u16,
    page: HomeRosterPage,
    x: f32,
    y: f32,
) -> Option<HomeRosterPage> {
    let buttons: &[HomeRosterPage] = if page == HomeRosterPage::PairInfo {
        &[HomeRosterPage::PairInfo]
    } else {
        &[
            HomeRosterPage::PairControllers,
            HomeRosterPage::PairInfoButton,
        ]
    };
    buttons.iter().copied().find(|&button| {
        let rect = home_roster_button_bounds(width, button);
        (rect.x..rect.right()).contains(&x) && (rect.y..rect.bottom()).contains(&y)
    })
}

/// Draw the roster or its pairing instructions over the HOME backdrop.
pub fn draw_controller_roster_panel(
    frame: &mut Frame,
    dashboard: &ControllerDashboard,
    page: HomeRosterPage,
) {
    let x = panel_left(frame.logical_width);
    let y = PANEL_TOP;
    let left_column = x + PADDING;
    let right_column = left_column + COLUMN + GAP;
    super::draw_home_gradient(
        frame,
        rect(x, y, PANEL_WIDTH, 244.0),
        [
            super::Rgba(31, 70, 92, 255),
            super::Rgba(19, 39, 51, 255),
            super::Rgba(4, 10, 15, 255),
            super::Rgba(18, 41, 55, 255),
        ],
    );
    if page == HomeRosterPage::PairInfo {
        label(frame, left_column, y + 6.0, "Pair Info", 1.5, WHITE);
        pairing_section(
            frame,
            left_column,
            y + 44.0,
            "Bluetooth controller",
            &[
                "Select Pair Controllers to start the scan.",
                "Put the controller in pairing mode.",
            ],
        );
        pairing_section(
            frame,
            left_column,
            y + 109.0,
            "Wii Remote",
            &[
                "On Controllers, press the red SYNC button on the Wii.",
                "Then press the SYNC button on the Wii Remote.",
            ],
        );
        home_roster_button(
            frame,
            home_roster_button_bounds(frame.logical_width, page),
            "Back",
            true,
        );
        return;
    }
    label(frame, left_column, y + 6.0, "Controllers", 1.5, WHITE);
    for (index, slot) in dashboard.slots().iter().enumerate() {
        let left = [left_column, right_column][index % 2];
        let top = y + 35.0 + (index / 2) as f32 * 43.0;
        let connected = slot.is_some();
        super::draw_home_gradient(
            frame,
            rect(left, top, COLUMN, 38.0),
            if connected {
                [
                    super::Rgba(83, 121, 143, 245),
                    super::Rgba(58, 94, 115, 245),
                    super::Rgba(42, 73, 91, 245),
                    super::Rgba(71, 105, 124, 245),
                ]
            } else {
                [
                    super::Rgba(88, 111, 125, 190),
                    super::Rgba(64, 85, 99, 190),
                    super::Rgba(43, 62, 75, 190),
                    super::Rgba(72, 94, 108, 190),
                ]
            },
        );
        super::draw_home_gradient(
            frame,
            rect(left + 1.0, top + 1.0, COLUMN - 2.0, 36.0),
            if connected {
                [
                    super::Rgba(0, 5, 10, 200),
                    super::Rgba(0, 4, 8, 205),
                    super::Rgba(0, 3, 7, 210),
                    super::Rgba(0, 5, 10, 205),
                ]
            } else {
                [
                    super::Rgba(0, 5, 10, 135),
                    super::Rgba(0, 4, 8, 140),
                    super::Rgba(0, 3, 7, 145),
                    super::Rgba(0, 5, 10, 140),
                ]
            },
        );
        let player = ["Player 1", "Player 2", "Player 3", "Player 4"][index];
        label(frame, left + 10.0, top + 3.0, player, 1.0, ROSTER_MUTED);
        let name = slot.map_or("Not connected", |player| device_art(player.kind).0);
        label(
            frame,
            left + 10.0,
            top + 19.0,
            name,
            1.0,
            if connected { WHITE } else { ROSTER_MUTED },
        );
    }
    if let Some(status) = dashboard.status() {
        label(frame, left_column, y + 119.0, status, 1.0, PALE);
    }
    for (target, caption) in [
        (HomeRosterPage::PairControllers, "Pair Controllers"),
        (HomeRosterPage::PairInfoButton, "Pair Info"),
    ] {
        home_roster_button(
            frame,
            home_roster_button_bounds(frame.logical_width, target),
            caption,
            page == target,
        );
    }
    label(
        frame,
        right_column,
        y + 173.0,
        "Press HOME to close Controllers.",
        1.0,
        ROSTER_MUTED,
    );
    pairing_section(
        frame,
        left_column,
        y + 195.0,
        "Already paired?",
        &["Press L+R on your Bluetooth controller to reconnect."],
    );
}

fn home_roster_button(frame: &mut Frame, bounds: Rect, value: &str, focused: bool) {
    let shades = if focused {
        super::draw_home_focus_glow(frame, bounds);
        [138, 104, 85, 64]
    } else {
        [74, 54, 38, 26]
    };
    super::draw_home_gradient(frame, bounds, shades.map(|s| super::Rgba(s, s, s, 255)));
    centered(
        frame,
        bounds.x + bounds.width / 2.0,
        bounds.y + 7.0,
        value,
        1.0,
        if focused { WHITE } else { ROSTER_MUTED },
    );
}

fn pairing_section(frame: &mut Frame, x: f32, y: f32, heading: &str, lines: &[&str]) {
    frame.fill(rect(x, y + 2.0, 2.0, 7.0), BLUE);
    label(frame, x + 8.0, y, heading, 1.0, WHITE);
    for (index, line) in lines.iter().enumerate() {
        label(
            frame,
            x + 8.0,
            y + 15.0 + index as f32 * 13.0,
            line,
            1.0,
            PALE,
        );
    }
}

const REMOTE: &[&str] = &[
    ".#####.", "#######", "###+###", "##+++##", "###+###", "#######", "###++##", "#######",
    "##+#+##", "#######", "###++##", "###++##", "#######", "#++####", ".#####.",
];
const JOY_CON: &[&str] = &[
    ".#####", "######", "##++##", "#++++#", "##++##", "######", "###++#", "##+##+", "###++#",
    "######", "####+#", ".#####",
];
const GAMEPAD: &[&str] = &[
    "..####............####..",
    ".######################.",
    ".##################+###.",
    "####++##########+###+###",
    "###++++###########++####",
    "####++###++#############",
    "########++++###++#######",
    "#####.###++###++++.#####",
    "####...........++...####",
    ".##..................##.",
];
const GAMECUBE: &[&str] = &[
    "...........##...........",
    "...........##...........",
    "..#####....##....#####..",
    ".######################.",
    ".###+++#########+##+###.",
    "###+++++##########+++###",
    "####+++##########+++++##",
    "#######+###++#####+++###",
    "######+++#######++######",
    "#####..+.......++++#####",
    "####............++..####",
    ".##..................##.",
];

/// Draw the roster in the browser's logical coordinates.
pub fn controller_dashboard_frame(width: u16, dashboard: &ControllerDashboard) -> Frame {
    let mut frame = Frame {
        logical_width: width,
        ..Frame::default()
    };
    let full = f32::from(width);
    let content = (full - 64.0).min(640.0);
    let left = (full - content) / 2.0;
    let right = left + content;

    frame.fill(rect(0.0, 0.0, full, 480.0), NAVY);
    label(&mut frame, left, 48.0, "Controllers", 3.0, WHITE);
    for (distance, art) in [(125.0, REMOTE), (84.0, JOY_CON), (29.0, GAMEPAD)] {
        silhouette(&mut frame, right - distance, 58.0, art, 2.0, WHITE, BLUE);
    }

    frame.fill(rect(0.0, 101.0, full, 247.0), PALE);
    frame.fill(rect(0.0, 101.0, full, 2.0), BORDER);

    let gap = 10.0;
    let card_width = (content - gap * 3.0) / 4.0;
    for (index, player) in dashboard.slots().iter().enumerate() {
        let x = left + index as f32 * (card_width + gap);
        let center = x + card_width / 2.0;
        match index {
            0 => join_hint(&mut frame, center, "Wii Remote", ["1", "2"]),
            1 => join_hint(&mut frame, center, "Wireless Pad", ["L", "R"]),
            2 => join_hint(&mut frame, center, "Single Joy-Con", ["SL", "SR"]),
            _ => {
                centered(&mut frame, center, 116.0, "GameCube", 1.5, INK);
                centered(&mut frame, center, 137.0, "Auto by port", 1.5, MUTED);
            }
        }
        player_card(&mut frame, x, card_width, index + 1, *player);
    }
    let full_roster = dashboard.is_full();
    if let Some(status) = dashboard.status() {
        centered(&mut frame, full / 2.0, 327.0, status, 1.5, INK);
    }

    let ready = dashboard.slots().iter().any(Option::is_some);
    let mid = full / 2.0;
    frame.fill(rect(0.0, 348.0, full, 67.0), NAVY);
    frame.fill(rect(0.0, 348.0, full, 2.0), BLUE);
    frame.fill(
        rect(left, 359.0, 164.0, 48.0),
        if ready { BLUE } else { KEY },
    );
    action(&mut frame, left + 82.0, "Ready", "Start / Plus / SL");
    action(
        &mut frame,
        mid + 22.0,
        "Find Controllers",
        if full_roster {
            "Roster full"
        } else {
            "Down / Up / Red Wii SYNC"
        },
    );
    action(&mut frame, right - 70.0, "Back", "Home / Wired B");
    pairing_summary(&mut frame, left + 10.0, 420.0);
    frame
}

fn pairing_summary(frame: &mut Frame, x: f32, y: f32) {
    label(frame, x, y, "Bluetooth: Find, then hold Pair.", 1.0, PALE);
    label(
        frame,
        x,
        y + 13.0,
        "Wii Remote: red SYNC on Wii and remote.",
        1.0,
        PALE,
    );
    label(
        frame,
        x,
        y + 26.0,
        "Paired: press L+R to reconnect.",
        1.0,
        PALE,
    );
}

fn player_card(frame: &mut Frame, x: f32, width: f32, player: usize, entry: Option<RosterPlayer>) {
    let center = x + width / 2.0;
    let y = 166.0;
    let height = 150.0;
    let wired = entry.is_some_and(|entry| matches!(entry.id.source, ControllerSource::GameCube(_)));
    let outline = if entry.is_some() { BLUE } else { BORDER };
    frame.fill(rect(x, y, width, height), outline);
    frame.fill(rect(x + 2.0, y + 2.0, width - 4.0, height - 4.0), WHITE);

    if let Some(entry) = entry {
        let (device, art) = device_art(entry.kind);
        frame.fill(rect(x + 7.0, y + 7.0, 32.0, 17.0), BLUE);
        centered(
            frame,
            x + 23.0,
            y + 10.0,
            &alloc::format!("P{player}"),
            1.5,
            WHITE,
        );
        silhouette(frame, center, y + 61.0, art, 3.0, INK, PALE);
        centered(frame, center, y + 99.0, device, 1.5, INK);

        let status = if wired {
            frame.fill(rect(x + 2.0, y + 123.0, width - 4.0, 25.0), KEY);
            ("Wired Port", WHITE)
        } else {
            frame.fill(rect(x + 2.0, y + 123.0, width - 4.0, 25.0), PALE);
            ("Joined", BLUE)
        };
        centered(frame, center, y + 130.0, status.0, 1.5, status.1);
    } else {
        centered(
            frame,
            center,
            y + 42.0,
            &alloc::format!("{player}"),
            7.0,
            MUTED,
        );
        centered(frame, center, y + 130.0, "Open", 1.5, MUTED);
    }
}

fn device_art(kind: ControllerKind) -> (&'static str, &'static [&'static str]) {
    match kind {
        ControllerKind::GameCube => ("GameCube", GAMECUBE),
        ControllerKind::WiiRemote => ("Wii Remote", REMOTE),
        ControllerKind::WiiClassic => ("Classic", GAMEPAD),
        ControllerKind::WiiUPro => ("Wii U Pro", GAMEPAD),
        ControllerKind::SwitchPro => ("Switch Pro", GAMEPAD),
        ControllerKind::JoyConLeft | ControllerKind::JoyConRight => ("Joy-Con", JOY_CON),
        ControllerKind::JoyConPair => ("Joy-Con Pair", GAMEPAD),
        ControllerKind::XboxOne => ("Xbox Pad", GAMEPAD),
        _ => ("Gamepad", GAMEPAD),
    }
}

fn join_hint(frame: &mut Frame, x: f32, device: &str, buttons: [&str; 2]) {
    centered(frame, x, 116.0, device, 1.5, INK);
    centered(frame, x, 137.0, "+", 1.5, INK);
    for (offset, button) in [-21.0, 21.0].into_iter().zip(buttons) {
        let center = x + offset;
        frame.fill(rect(center - 13.0, 132.0, 26.0, 21.0), BLUE);
        centered(frame, center, 137.0, button, 1.5, WHITE);
    }
}

fn action(frame: &mut Frame, x: f32, name: &str, controls: &str) {
    centered(frame, x, 364.0, name, 2.0, WHITE);
    centered(frame, x, 386.0, controls, 1.5, PALE);
}

fn label(frame: &mut Frame, x: f32, y: f32, value: &str, scale: f32, color: Color) {
    frame.text(x, y, value, scale, color, value.chars().count());
}

fn centered(frame: &mut Frame, x: f32, y: f32, value: &str, scale: f32, color: Color) {
    if frame.text_file.is_some() {
        label(frame, x, y, value, scale, color);
        if let Some(run) = frame.text_runs.last_mut() {
            run.center_align = true;
        }
    } else {
        let width = (value.chars().count() as f32 * 6.0 - 1.0) * scale;
        label(frame, x - width / 2.0, y, value, scale, color);
    }
}

fn silhouette(
    frame: &mut Frame,
    x: f32,
    y: f32,
    rows: &[&str],
    scale: f32,
    body: Color,
    detail: Color,
) {
    let x = x - rows[0].len() as f32 * scale / 2.0;
    let y = y - rows.len() as f32 * scale / 2.0;
    for (row, pixels) in rows.iter().enumerate() {
        let mut column = 0;
        for run in pixels.as_bytes().chunk_by(|a, b| a == b) {
            let color = match run[0] {
                b'#' => Some(body),
                b'+' => Some(detail),
                _ => None,
            };
            if let Some(color) = color {
                frame.fill(
                    rect(
                        x + column as f32 * scale,
                        y + row as f32 * scale,
                        run.len() as f32 * scale,
                        scale,
                    ),
                    color,
                );
            }
            column += run.len();
        }
    }
}

#[cfg(test)]
mod overlay_tests {
    use super::*;

    #[test]
    fn home_roster_separates_pairing_help_from_reconnect() {
        let mut dashboard = ControllerDashboard::default();
        dashboard.discovery_requested(true, 0);
        let face = crate::font::ThemeFontFace::parse(
            "droidbold.ttf".into(),
            include_bytes!("../../assets/droidbold.ttf").to_vec(),
        )
        .unwrap();
        for page in [
            HomeRosterPage::PairControllers,
            HomeRosterPage::PairInfoButton,
            HomeRosterPage::PairInfo,
        ] {
            let mut frame = Frame {
                logical_width: 640,
                text_file: Some("droidbold.ttf".into()),
                ..Frame::default()
            };
            draw_controller_roster_panel(&mut frame, &dashboard, page);
            let has = |label| frame.text_runs.iter().any(|run| run.value == label);
            let is_roster = page != HomeRosterPage::PairInfo;
            for player in ["Player 1", "Player 2", "Player 3", "Player 4"] {
                assert_eq!(has(player), is_roster);
            }
            assert_eq!(has("Already paired?"), is_roster);
            assert_eq!(
                has("Press L+R on your Bluetooth controller to reconnect."),
                is_roster
            );
            assert_eq!(has("Pair Controllers"), is_roster);
            assert!(!has("Press Down to scan."));
            assert_eq!(has("Put the controller in pairing mode."), !is_roster);
            assert_eq!(
                has("Then press the SYNC button on the Wii Remote."),
                !is_roster
            );
            let button = home_roster_button_bounds(frame.logical_width, page);
            let caption = match page {
                HomeRosterPage::PairControllers => "Pair Controllers",
                HomeRosterPage::PairInfoButton => "Pair Info",
                HomeRosterPage::PairInfo => "Back",
            };
            let run = frame
                .text_runs
                .iter()
                .find(|run| run.value == caption && run.center_align)
                .unwrap();
            assert_eq!(run.x, button.x + button.width / 2.0);
            assert_eq!(
                home_roster_button_at(frame.logical_width, page, run.x, run.y),
                Some(page)
            );
            for run in &frame.text_runs {
                let width = face.measure_width(&run.value, run.size) * run.scale;
                let right = run.x + if run.center_align { width / 2.0 } else { width };
                assert!(right <= 604.0, "clipped label: {}", run.value);
            }
        }
    }
}

// A dot is transparent. A plus sign is a button, stick, or indicator.
