# Wiiload executable handoff result

Reborn C calls `devnet_upload_result("launched", NULL, NULL)` in
`loader_load_executable` after relocation succeeds. Rust now records the same
result after it stages the executable and saves settings, before the
application handoff closes the listener. The result applies only to Wiiload
uploads. If Rust fails to clean up its services, it replaces its launch record
with an error at the same sequence number if that record is still current.

The existing `tools/test_remote_input_dolphin.py --wiiload-no-args` test ran
with Dolphin 2609a in single core mode. Use `target/hbc-rs-launch-result.dol`
as `--dol` and `target/hbc-rs-upload-order.dol` as `--app-dol`, with a private
copy of the same source NAND as the [C control](../2026-12-03-wiiload-no-args/README.md).
The runner sent the same child DOL with no argument bytes.

The host test checked the HBCS JSON result and replacement at the same
sequence number after a cleanup error. In Dolphin the production parent log
recorded result 1 as `launched` before the network cleanup step. The child
reached video initialization. The TCP poll missed the short interval before
the listener closed in both the C control and the revised Rust run.
Host tests (506), host Clippy, and Wii-target Clippy passed.

[Run record](rust.json) · [Handoff log](handoff.log.txt)
