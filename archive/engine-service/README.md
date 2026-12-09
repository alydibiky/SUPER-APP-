# Engine as a Windows background task (archived 2026-12-09)

Helper Task 22: the engine (or the whole app) started by Windows at sign-in, as a per-user Scheduled Task, with a
Run-key fallback, undo by receipt, and the same restart rules as the supervisor. Tested: 5/5, 10,000 + held-out
10,000 cases (see the helper notes on branch `helper/engine-service`).

**Why archived:** Ali (2026-12-09): "No, I want it to open when I open it, not when Windows starts." He had picked SA1
(the whole app hidden by the clock) + ST1 (a Settings switch that asks first) on
https://claude.ai/artifact/UHPyLYnzxwSJjnkKTVE48k, then said no after the plain-words explanation on
https://claude.ai/artifact/AuEjsUPNs4gL7sLLRV7Q6J.

**To bring it back (one prompt):**
1. Move `service.rs` back to `app/engine/src/service.rs`, and `service_test.rs` to `app/engine/tests/service.rs`.
2. Add `pub mod service;` (and its line in the module list comment) to `app/engine/src/lib.rs`.
3. Add to `app/engine/Cargo.toml`: `[dev-dependencies] quick-xml = "=0.42.0"` (MIT, tests only).
4. Run `cargo test --release --test service` in `app/engine`.
