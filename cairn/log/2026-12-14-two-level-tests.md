---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) carried out here, the change left active on one owner question.

- every_request_routes_to_the_time_slot, a type-level check with nothing to run, moved from tests/time.rs to the test module closing src/lib.rs, with a vocabulary of its own embedding the group.
- The 5 hand-driven tests of tests/time.rs stay there on their one driver `host` (family ruling 10).
- tests/readme.rs is left as it is: its place is the family-wide question Q2 of the change.
- The vocabularies of the tests name the group by its bare macro, `Time(group time_group)`, the macro in scope through `use io_time::*` (GUIDELINES crate-004); the spec form `Time(group io_time::time_group)` still holds for a crate not importing it.

Counts per binary, before and after: lib 0 to 1, time 6 to 5, readme 1 to 1. No test disappeared.
