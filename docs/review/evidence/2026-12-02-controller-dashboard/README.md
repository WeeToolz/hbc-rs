# HBC controller dashboard in Dolphin

The existing input and capture script ran the normal HBC DOL with a private
NAND profile, an emulated Wii Remote, and a GameCube pad in port 3. DOL SHA-256

`d7fae3fc266ce5239a55b394eb6db04e7ac7b8d5af88b7a8329571d52263db49`

| Action | Dashboard open | Wired slots bitmask | Wireless slots bitmask |
| --- | ---: | ---: | ---: |
| Hotkey opened | 1 | 4 | 0 |
| Wii Remote joined | 1 | 4 | 1 |
| Home closed | 0 | 4 | 1 |

Plus and Minus opened the dashboard. Wii Remote 1 and 2 assigned Player 1.
The GameCube pad reserved Player 3 throughout. Down submitted the real
Bluetooth inquiry and HBC logged `accepted=1`. Home closed the dashboard
without clearing either roster entry. See [opened](open.png) and
[joined](joined.png).

The shared standalone lobby probe passed 13 checks with zero failures.
Host tests covered simultaneous wired and wireless input, a wired pad
replacing a wireless assignment in its port, a full wired roster, and the
tap and hold HCI event values. HBC host and Wii target Clippy passed.
The physical console SYNC button, wireless pairing with a new device,
and player assignment after launching a separate DOL remain unverified.
