# Rust HBC asynchronous DI stop acceptance

This run uses the production `disc::start_stop` and `disc::shutdown` APIs. The current acceptance DOL passed in Dolphin. It reported callback mask `7` (open, stop ioctl, close), successful open and stop ioctl, and a zero shutdown result.

The shutdown path now waits for a deferred completion fence. The SDK runs deferred callbacks serially. The IPC callback queues the fence, returns, and then the IPC layer releases its request before the worker can run the fence. This prevents the app handoff while the callback or its IPC request is still active.

The run verifies emulator behavior only. IOS DI behavior and cache/DMA behavior on a physical Wii remain pending.
