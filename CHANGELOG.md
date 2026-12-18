# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the time requests, carved out of io-free's `time` module: the monotonic clock (`TimeNow`) and the interruptible sleep (`TimeSleep`, failing with `TimeInterrupted`), with the `Time` group, its new `time_group!` macro, the `TimeIo` capability and the `TimeSlot` slot.

  Paths `io_free::time::*` become `io_time::*`, and `io_free::slot::Time` becomes `io_time::TimeSlot`. The `Io` methods `now` and `sleep` come with the `TimeAsk` trait, and `TimeSleep` implements io-free's `Fallible`, so a host interrupts it with `Answer::fail`.

  This 0.1.0 replaces the crate's former io-socket era model (timer, client and server coroutines, runtimes) entirely.

- Added the wall clock request `TimeWall`, answering the time since the Unix epoch when asked (`Duration::ZERO` for a clock before the epoch), asked with `TimeAsk::wall`. It belongs to the `Time` group, so a host serving the group answers it too; `TimeIo` keeps the monotonic clock and the sleep, a coroutine reading the wall clock bounding by `Yields<TimeWall>`.

## [0.0.1] - 2026-02-11

### Added

- Init timer, client and server coroutines

[0.0.1]: https://github.com/pimalaya/io-timer/compare/root..0.0.1
[unreleased]: https://github.com/pimalaya/io-time/compare/0.0.1..HEAD
