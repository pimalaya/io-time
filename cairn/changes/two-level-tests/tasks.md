---
cairn: tasks
change: two-level-tests
---

# Tasks

- [x] Owner rulings on Q1 (family Q6): answered by family ruling 10, the 5 H tests stay in tests/time.rs on `host`.
- [ ] Owner ruling on Q2 (tests/readme.rs): open, the test is left as it is.
- [x] Move every_request_routes_to_the_time_slot into the test module closing src/lib.rs, with a `vocab!` of its own.
- [ ] Move readme_shows_the_hello_example as ruled in Q2; delete tests/readme.rs.
- [x] The 5 H tests and `host` as ruled in Q1: kept in tests/time.rs.
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` (and default features), `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, time 6, readme 1) and after (lib 1, time 5, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q2 is ruled and carried out.

## Moves

| From | To |
| --- | --- |
| tests/time.rs every_request_routes_to_the_time_slot | src/lib.rs tests every_request_routes_to_the_time_slot |
