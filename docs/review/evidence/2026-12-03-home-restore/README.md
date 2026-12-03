# HOME and Controllers Dolphin check

Dolphin 2609a ran the default HBC build at commit `caf5834` with SDK
revision `7b360aaa`. The 4:3 run used the existing HOME and
Controllers runner and its private SD fixture. The DOL SHA-256 was
`c0d572196756c99ec9a869d1f6ec30dcb84eb5386fcc76b6e63475bc05761d89`.

The runner opened HOME, opened Controllers with Plus and Minus, joined a
Wii Remote in Player 1, and kept the GameCube pad in physical port 3 at
Player 3. Down submitted discovery. Home closed Controllers and restored
the same HOME screenshot, verified by SHA-256. Another Home press returned
to the browser. The HBC About action opened its dialog. The screenshot and
event paths are in [result.json](result.json), with [event records](events.log.txt).

A host regression checks that display restoration is attempted after an
overlay error and that both errors are retained when restoration fails.
The Dolphin run exercises normal close. Physical red SYNC, new-device
pairing, the overlay failure path on Wii, and C visual comparison remain
open.
