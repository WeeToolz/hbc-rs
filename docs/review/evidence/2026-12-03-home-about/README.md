# HOME About return

In local Reborn C at `90025e8fe503`,
`channel/channelapp/source/main.c` opens About from the HOME overlay. A
new A or B press closes About, restores the cursor, and returns to the
browser. The normal Rust build now returns to the browser on those same
inputs. The optional legacy menu keeps its earlier close behavior.

The host regression checks that both buttons preserve the selected app.
It failed with the old return to MainMenu and passed after the change.
The legacy menu navigation test also passed.

The Rust DOL used `hbck-diagnostics` and the local SDK at `e8db414f`.
The existing remote input runner opened HOME and About through the
production receiver in a private Dolphin profile. It observed the next
screen change directly from About to Browser. The C behavior above was
read from source. This run measured the Rust path in Dolphin.

- [Run record](result.json)
- [Screen transitions](transitions.log.txt)
