---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations. This proposal is the inventory; it changes no code.

io-time holds requests only: no host, no I/O, nothing to run against a real implementation. Its integration level lives in io-time-std, whose tests answer these requests with the OS clock. The tests of tests/time.rs drive a `Pump` by hand over vocabularies of the test, each yield answered in process from a frozen clock (`host`, `serve`): hand drivers, not fakes. Their place is the family's open question Q6.

## Summary

Pure unit tests in src/: 0.

Classified: 7 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 2 | time.rs 1, readme.rs 1 |
| H, hand driver in tests/ | 5 | time.rs 5 |
| F, fake module | 0 | |
| C, coroutine by hand needed | 0 | |
| O, orchestration | 0 | |
| P, policy | 0 | |
| G, global instrument | 0 | |
| I, integration | 0 | |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, time 6, readme 1. After, Q6 answered "stay": lib 2, time 5, readme gone. Q6 answered "move": lib 7, the time and readme binaries gone.

## Tables

### tests/time.rs

The driver is `host` (lines 86-106) with `serve` and `Seen` (lines 46-83): 61 lines, a `Pump` over `Clock` resumed by the test.

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| each_request_reaches_the_host_and_its_reply_the_coroutine | H | `nap` over `Clock`, answered by `host`. | Q6 |
| a_request_alone_is_its_own_vocabulary | H | `TimeNow` as its own vocabulary, an inline `Pump` loop. | Q6 |
| an_interrupted_sleep_stops_the_coroutine | H | `Answer::fail` on the sleep, inline loop; pins `TimeInterrupted`'s message and source too. | Q6 |
| the_group_forwards_from_a_vocabulary_embedding_it | H | The `marks` layer (lines 174-192) forwarding the group, under `host`. | Q6 |
| each_request_forwards_through_a_layer | H | The `relay` layer (lines 222-238) forwarding each request, under `host`. | Q6 |
| every_request_routes_to_the_time_slot | U | Type bounds only (`Route`, `Yields`): nothing runs. | src/lib.rs test module, with a vocabulary of its own |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module (`include_str!` paths unchanged); family question Q2 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. `host` is a hand driver; `marks` and `relay` are layers, the code under test.

## Integration gaps

None in this crate: it holds no I/O. The requests against a real clock are io-time-std's tests/time.rs.

## Questions for the owner

- Q1 (family Q6): the 5 H tests stay in tests/time.rs, or move to the test module of src/lib.rs with `host` copied there.
- Q2 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
