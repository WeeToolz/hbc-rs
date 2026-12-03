# Theme startup order

Reborn at `90025e8fe503` calls `theme_init` before `controls_init`.
`theme_init` decodes the installed textures and fills missing textures from
the built-in artwork. Rust now finishes those operations before it starts
Wii Remote services. Theme fallback and the input error notice still use
their existing paths.

Dolphin 2609a ran the release DOL from the C Reborn app browser with the
default theme. The existing `probe_hbc_reference_input_dolphin.py` runner
verified the loaded entry, checked the caller stack at `0x80158968`, and
observed entry to and return from `sys_init` at `0x80111cc0`. The log shows
theme completion and the first framebuffer submission. The screenshot shows
the Rust browser.

The build used SDK commit `e8db414f` with existing local argument validation
edits. Those edits and the local runner extensions are separate from the
theme change. The run used the runner's existing entry and system checks.
It did not exercise an installed custom theme or physical Wii input.

- [Run record](result.json)
- [Startup log](startup.log.txt)
- [Browser capture](browser.png)
