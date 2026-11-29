# Reborn HBCH Rust Dolphin check

The isolated Dolphin check passed for Rust DOL SHA-256
`d0cb21e86a95d6762bf0e12eb44a71779ffa7515716940b7961fd8b34e54ffc1`.
The machine result is in [result.json](result.json). The test checked the
zero mask (all five pages), each page bit by itself, a combined Video and
Network mask, and an unknown-only mask. It parsed each reply as JSON and
checked page selection and the System IOS field.

System reports the console model and serial, region, IOS and AHBPROT, console
ID, Wii Menu, boot2, CPU, Hollywood revision, and language. Video reports all
Reborn fields. Storage reports app mount state and NAND statistics. USB
reports IOS device enumeration and known device descriptions. Network reports
the assigned IP and MAC.

The first run exposed an unaligned MAC output buffer. Rust now uses a
32-byte-aligned buffer. Dolphin also exposed that setting.txt contains bytes
after the C-string terminator that are not UTF-8. Rust now parses the setting
fields as bounded bytes and stops at the first NUL, matching Reborn's C string
behavior.

This check proves the Rust protocol and current Dolphin API results. It does
not prove full Reborn parity: Wii U mode identification, mounted-volume
capacity and GameCube card sizes, and Network netmask/gateway/DNS/connection
settings remain open. A matched C/Rust System-page comparison and real Wii
device values remain open. The local C channel DOL did not start its listener
in the same Dolphin check, so it supplied no comparison result.

The raw Dolphin process log is preserved in [process.log](process.log).
