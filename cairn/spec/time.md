---
cairn: spec
capability: time
status: current
---

# Time

The time requests of io-time, how a coroutine asks them, how they fail and how they pass through a layer. A host performs them (io-time-std), a layer may answer them as a coroutine (a frozen clock); io-free knows none of them.

### Requirement: Requests live at the crate root

`TimeNow`, `TimeWall`, `TimeSleep`, the error `TimeInterrupted`, the `Time` group with its `time_group!` macro, the `TimeIo` capability and `TimeSlot` SHALL live at the crate root. A coroutine SHALL ask them through `TimeAsk` (`now`, `wall`, `sleep`), implemented for every `io_free::io::Io`, bound by `TimeIo` or by `io_free::vocab::Yields` of the requests it asks. `TimeIo` SHALL hold `TimeNow` and `TimeSleep`; a coroutine reading the wall clock SHALL also bound by `Yields<TimeWall>`, so a vocabulary timing itself needs no wall clock. Every request SHALL route to `TimeSlot`, so one module serves the clocks, and the group SHALL embed in a vocabulary as `Time(group io_time::time_group)`. No module SHALL re-export another's items.

#### Scenario: A sleep imported
- GIVEN a coroutine sleeping
- WHEN it imports the request
- THEN it names `io_time::TimeSleep`, and `sleep` comes with `io_time::TimeAsk` in scope

### Requirement: Time is asked of the host

`TimeNow` SHALL answer a monotonic duration since an origin of the host's own, only differences between two answers of one host meaning something. `TimeWall` SHALL answer the wall-clock time since the Unix epoch as a `Duration`, read when the host answers it; a host whose clock reads before the epoch SHALL answer `Duration::ZERO`, never fail. `TimeSleep` SHALL ask a duration to sleep, which the host MAY interrupt. Coroutines SHALL need no clock of their own: a wall clock SHALL be asked through `TimeWall` where its value is used, never given to the coroutine as a parameter, which grows stale while the coroutine runs (owner ruling of 2026-12-18, io-free cairn/changes/family-migration). A duration SHALL be measured with `TimeNow`, the wall clock being free to jump.

#### Scenario: A nap timed
- GIVEN a coroutine reading the clock, sleeping 250 ms, then reading the clock again
- WHEN its host answers each request
- THEN the host sees two clock reads and one sleep of 250 ms, and the coroutine gets the difference of the two reads

#### Scenario: The wall clock read when asked
- GIVEN a coroutine reading the wall clock, sleeping 30 s, then reading the wall clock again
- WHEN its host answers each request from a clock its sleeps move forward
- THEN the host sees two wall-clock reads, and the second answer is 30 s past the first

#### Scenario: A clock before the epoch
- GIVEN a host whose wall clock reads before 1970-01-01
- WHEN a coroutine asks `TimeWall`
- THEN it gets `Duration::ZERO`

### Requirement: An interruption stops the coroutine

`TimeSleep` SHALL implement `io_free::vocab::Fallible` with `TimeInterrupted`, so a host interrupts it with `Answer::fail`. `TimeInterrupted` SHALL mean that the host wants the coroutine to stop: a coroutine receiving it SHALL return at once, never absorb it and go on.

#### Scenario: A sleep interrupted
- GIVEN a coroutine sleeping
- WHEN the host interrupts it
- THEN the coroutine gets `TimeInterrupted` and asks nothing more

### Requirement: Every time request forwards

`TimeNow`, `TimeWall` and `TimeSleep` SHALL implement `io_free::forward::Forward`, their replies going up as is, so the group's sum forwards from any vocabulary embedding it.

#### Scenario: A layer over a timed coroutine
- GIVEN a layer answering requests of its own and forwarding the time group below
- WHEN its inner coroutine reads the clocks and sleeps, once interrupted
- THEN each request reaches the host below with what it asked, and each reply, the interruption included, the inner coroutine as the host gave it
