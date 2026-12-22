# synth-ops

This offline pilot simulates a local job queue with explicit interruptions before or after a benign in-memory effect. Resuming records each fixture job's effect once and marks each job complete. It executes no system commands and uses no network, credentials, persistence, or external services.

The typed toy fixtures are project-authored synthetic data. Seed 7 generates four jobs; the independently specified expected effects are `(0, 7), (1, 0), (2, 3), (3, 6)`, and completed IDs are `0, 1, 2, 3`. The test runs the seed twice and compares both outcomes with those expectations.

Run `cargo test`, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.

This is a deterministic single-threaded model, not a durable queue or real recovery mechanism. It does not model concurrency, crashes, storage failures, or arbitrary input validation; job IDs in the fixture are unique. No datasets or training eligibility are established.
