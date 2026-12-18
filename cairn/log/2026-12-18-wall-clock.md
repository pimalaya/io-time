---
cairn: log
change: wall-clock
landed: 2026-12-18
---

# The wall clock is a request

The owner's ruling of 2026-12-18 (P3 revised, io-free cairn/changes/family-migration/proposal.md) makes the wall clock a request asked where its value is used: a wall clock given as a parameter grows stale while its coroutine runs (io-mbox judged a dotlock's age from a `now` taken before a long copy or wait, io-mbox cairn/log/2026-12-06-coroutine-v2.md). No change folder: the ruling is the owner's, recorded in io-free.

- `TimeWall`, `Params = ()`, answers the time since the Unix epoch as a `Duration`, read when the host answers. It joins the `Time` group (variant `Wall`), the `time_group!` embed list, `TimeSlot` and `Forward`, not `TimeIo`, so a vocabulary timing itself needs no wall clock; `TimeAsk::wall` asks it.
- A clock reading before the epoch answers `Duration::ZERO`: a broken clock is no reason to stop a coroutine, and an error would be one more case for every caller to handle with nothing useful to do. It is documented on the request and in the spec, not enforced here (the hosts do it).
- Spec: "Time is asked of the host" no longer says a wall clock is given as a parameter; it asks it through `TimeWall` and measures durations with `TimeNow`. Two scenarios added (the wall clock read when asked, a clock before the epoch).
- Breaking for every host matching `TimeYield` exhaustively: io-time-std is moved in the same round. Vocabularies bound by `TimeIo` without embedding the group are untouched.
- examples/hello.rs and README.md answer `Wall` from the canned clock.

Counts per binary, before and after: lib 1 to 1, time 5 to 6 (the_wall_clock_is_read_when_asked; each_request_forwards_through_a_layer also forwards a wall read), readme 1 to 1.
