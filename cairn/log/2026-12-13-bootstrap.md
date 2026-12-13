---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free's time module (io-free 6888fc1, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`. This is the time domain. The repository held the io-socket era's io-time (timer, client and server coroutines, runtimes), replaced whole on master; its history stays in git.

The requests, their parameters, replies and errors came over unchanged in behaviour. What changed is the shape around them:

- paths: `io_free::time::*` became `io_time::*`, everything at the crate root;
- the `Io` methods `now` and `sleep` became the extension trait `TimeAsk`: io-free can no longer hold them as inherent methods;
- `TimeSleep` implements io-free's `Fallible` (`type Error = TimeInterrupted`), new: a host interrupts it with `Answer::fail`, as any fallible request of the family;
- `io_free::slot::Time` became `TimeSlot`;
- the `Time` group gained a `time_group!` macro answering io-free's group protocol, `(@embed $io, ...)`, so a vocabulary embeds it as `Time(group io_time::time_group)`; io-free had the vocabulary only.

io-free tested time only within its machinery tests (an interrupted sleep in tests/api.rs, a forwarded clock in tests/macros.rs); the suite here is new and covers that behaviour: each request through `TimeAsk`, the interruption, the group embedded and forwarded, each request forwarded alone.

Capabilities recorded: time.
