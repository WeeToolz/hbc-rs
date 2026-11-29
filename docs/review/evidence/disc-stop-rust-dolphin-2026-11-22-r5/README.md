# Async DI startup request in Dolphin

The `disc-stop` production acceptance case passed in Dolphin 2609a. The
acceptance DOL hash is recorded in `build.manifest.json`; its source revision
is `a013929cad778a4fa545b6c8b2d6e93d9943fbe8`. The result JSON records
callback mask `7` (open, ioctl, close), successful `/dev/di` open, successful
stop ioctl, and a zero result from the drain API. The named case result is zero.

Build command, from the SDK checkout:

```sh
cargo xtask build-dol hbc-rs --bin emulator-acceptance \
  --manifest-path ../hbc-rs/Cargo.toml \
  --probe-features emulator-acceptance \
  --output ../hbc-rs/target/disc-stop-api/rust-r4.dol
```

Run command, from the HBC checkout:

```sh
python3 tools/test_production_acceptance_dolphin.py \
  --dol target/disc-stop-api/rust-r4.dol \
  --elf ../libogc-rs/target/xtask/custom-dol-build/powerpc-nintendo-none/release/emulator-acceptance \
  --output docs/review/evidence/disc-stop-rust-dolphin-2026-11-22-r5 \
  --cases disc-stop
```

The matching C behavior is `WiiDVD_StopMotorAsync` and its callback chain in
the local HBC Reborn `source/dvd.c`. This test exercises the Rust async open,
ioctl `0xe3`, close, and drain path. The separate [startup capture](../disc-startup-rust-async-2026-11-22-r2/README.md)
shows the standard Rust HBC DOL reaching the browser with the shared Pipe input
sequence. A known-good C HBC input control is in
[`disc-startup-c-control-2026-11-22/result.json`](../disc-startup-c-control-2026-11-22/result.json);
its DOL hash is `a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`.

Dolphin evidence does not prove Broadway or IOS behavior on a physical Wii.
Physical validation remains pending.
