# Controllers drawer: card layout

Dolphin 2609a ran the Rust Wii DOL in a private 4:3 profile with one emulated
Wii Remote. The DOL SHA-256 is recorded in [result.json](result.json). The
[drawer capture](dolphin-20261204-153508-80039949328500.png) shows one
connected card and three disconnected cards. The first capture showed labels
extending beyond the cards; this run uses shorter visible button labels.

The probe opened the speaker test, completed its ADPCM, PCM, and WAV
submissions, and returned from HOME. These results do not establish audible
output or physical Wii behavior. The reference C control was not repeated;
the visual comparison used the C source and the earlier
[HOME control record](../2026-12-03-reborn-home-upload/README.md). That
record predates the current C revision and does not prove exact visual parity.

This is a partial visual update. Per-card Find and More, battery indicators,
the Reborn Settings page, and physical controller validation remain open.
