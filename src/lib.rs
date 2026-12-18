#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-time
//!
//! The time requests of [io-free] coroutines: the host's monotonic clock
//! ([`TimeNow`]), its wall clock ([`TimeWall`]) and a sleep the host may
//! interrupt ([`TimeSleep`]), so a coroutine needs no clock of its own and
//! stays `no_std`, with no `Instant`, `SystemTime` nor timer. The requests
//! only: a host performs them (io-time-std, say), a layer may answer them
//! as a coroutine (a frozen clock in a test).
//!
//! The requests belong to the [`Time`] group and to the slot [`TimeSlot`],
//! so one module serves the clock. A coroutine asks them through
//! [`TimeAsk`] on its [`Io`] token, bound by the requests it needs
//! ([`TimeIo`], or [`Yields`]).
//!
//! ## The clocks
//!
//! [`TimeNow`] answers a duration since an origin of the host's own: only
//! differences between two answers of one host mean something.
//!
//! [`TimeWall`] answers the wall-clock time since the Unix epoch, read
//! when the request is answered: a coroutine asks it where it uses the
//! value, so the value never grows stale while the coroutine runs. A wall
//! clock may jump, so a duration is measured with [`TimeNow`]. A host whose
//! clock reads before the epoch answers [`Duration::ZERO`].
//!
//! ## Hosts
//!
//! A host matches the group's sum ([`TimeYield`]) or a vocabulary embedding
//! it, and answers with [`Answer::reply`]. It interrupts a sleep with
//! [`Answer::fail`], [`TimeSleep`] failing with [`TimeInterrupted`]
//! ([`Fallible`]). An interruption means the host wants the coroutine to
//! stop: a coroutine receiving it returns at once, never absorbs it.
//!
//! ## Layers
//!
//! Every request passes one level down ([`Forward`]), its reply going up
//! as is: a layer answering the clock itself forwards the sleep, or the
//! other way round.
//!
//! [io-free]: https://docs.rs/io-free
//! [`Answer::fail`]: io_free::pump::Answer::fail
//! [`Answer::reply`]: io_free::pump::Answer::reply
//! [`Fallible`]: io_free::vocab::Fallible
//! [`Forward`]: io_free::forward::Forward
//! [`Io`]: io_free::io::Io
//! [`Yields`]: io_free::vocab::Yields

use core::{error::Error, fmt, future::Future, time::Duration};

use io_free::{
    buffer::HostBuffers,
    driver::Yielding,
    forward::{Forward, owned},
    io::{AsIs, Io},
    pump::Answer,
    slot::Route,
    vocab,
    vocab::{Fallible, Request, Vocab, Yields},
};

/// The slot of every time request: one module serves the clock.
pub enum TimeSlot {}

/// The host interrupted a sleep: the coroutine stops at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimeInterrupted;

impl fmt::Display for TimeInterrupted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sleep interrupted by the host")
    }
}

impl Error for TimeInterrupted {}

/// Reads the host's monotonic clock: the time since an origin of its own.
///
/// Only differences between two answers of one host mean something.
pub enum TimeNow {}

impl Request for TimeNow {
    type Params = ();
    type Output<'a> = Duration;
}

/// Reads the host's wall clock: the time since the Unix epoch, when the
/// request is answered.
///
/// A clock reading before the epoch answers [`Duration::ZERO`].
pub enum TimeWall {}

impl Request for TimeWall {
    type Params = ();
    type Output<'a> = Duration;
}

/// Sleeps for a duration, which the host may interrupt.
pub enum TimeSleep {}

impl Request for TimeSleep {
    type Params = Duration;
    type Output<'a> = Result<(), TimeInterrupted>;
}

/// A sleep fails with [`TimeInterrupted`].
impl Fallible for TimeSleep {
    type Error = TimeInterrupted;

    fn fail<'a>(err: TimeInterrupted) -> Self::Output<'a> {
        Err(err)
    }
}

/// The monotonic clock and the sleep, what a coroutine timing itself asks;
/// one reading the wall clock also bounds by `Yields<TimeWall>`.
pub trait TimeIo: Yields<TimeNow> + Yields<TimeSleep> {}

impl<V> TimeIo for V where V: Yields<TimeNow> + Yields<TimeSleep> {}

vocab! {
    Time, TimeYield, TimeOutput {
        Now(TimeNow),
        Sleep(TimeSleep),
        Wall(TimeWall),
    }
}

/// The [`Time`] group of requests, for a vocabulary entry: the clocks and
/// the sleep.
///
/// Embedded by an entry written `Time(group io_time::time_group)`.
#[macro_export]
macro_rules! time_group {
    (@yield) => { $crate::TimeYield };
    (@output $a:lifetime) => { $crate::TimeOutput<$a> };
    (@embed $io:tt, $($args:tt)*) => {
        $io::vocab!(@embed $crate::Time, [
            $crate::TimeNow,
            $crate::TimeSleep,
            $crate::TimeWall,
        ], $($args)*);
    };
}

/// Every time request goes to [`TimeSlot`].
macro_rules! time_route {
    ($($q:ty),* $(,)?) => {
        $(
            impl Route for $q {
                type Slot = TimeSlot;
            }
        )*
    };
}

time_route!(TimeNow, TimeSleep, TimeWall);

/// Time replies own their data: they go up as is.
macro_rules! forward_owned {
    ($($q:ty),* $(,)?) => {
        $(
            impl Forward for $q {
                fn forward<V, W, B>(
                    io: Io<V>,
                    ask: Self::Params,
                    answer: Answer<'_, W, B>,
                ) -> impl Future<Output = ()>
                where
                    V: Yields<Self>,
                    W: Yields<Self>,
                    B: HostBuffers,
                {
                    owned::<Self, _, _, _, _>(io, ask, answer)
                }
            }
        )*
    };
}

forward_owned!(TimeNow, TimeSleep, TimeWall);

/// The time requests, asked through the [`Io`] token.
///
/// Implemented for every `Io`: bring it in scope (`use io_time::TimeAsk`)
/// and ask `io.now()`, `io.wall()` or `io.sleep(...)`; each holds when the
/// vocabulary yields its request.
pub trait TimeAsk: Copy {
    /// The vocabulary the token asks over.
    type Vocab: Vocab;

    /// Reads the host's monotonic clock.
    fn now(self) -> Yielding<Self::Vocab, TimeNow, AsIs<Duration>>
    where
        Self::Vocab: Yields<TimeNow>;

    /// Reads the host's wall clock: the time since the Unix epoch.
    fn wall(self) -> Yielding<Self::Vocab, TimeWall, AsIs<Duration>>
    where
        Self::Vocab: Yields<TimeWall>;

    /// Sleeps for `duration`, unless the host interrupts it.
    fn sleep(
        self,
        duration: Duration,
    ) -> Yielding<Self::Vocab, TimeSleep, AsIs<Result<(), TimeInterrupted>>>
    where
        Self::Vocab: Yields<TimeSleep>;
}

impl<V: Vocab> TimeAsk for Io<V> {
    type Vocab = V;

    fn now(self) -> Yielding<V, TimeNow, AsIs<Duration>>
    where
        V: Yields<TimeNow>,
    {
        Yielding::new((), |now| now)
    }

    fn wall(self) -> Yielding<V, TimeWall, AsIs<Duration>>
    where
        V: Yields<TimeWall>,
    {
        Yielding::new((), |wall| wall)
    }

    fn sleep(self, duration: Duration) -> Yielding<V, TimeSleep, AsIs<Result<(), TimeInterrupted>>>
    where
        V: Yields<TimeSleep>,
    {
        Yielding::new(duration, |reply| reply)
    }
}

#[cfg(test)]
mod tests {
    use io_free::{
        slot::Route,
        vocab,
        vocab::{Request, Yields},
    };

    use crate::{Time, TimeIo, TimeNow, TimeSleep, TimeSlot, TimeWall};

    /// A request of this test alone, beside the embedded group.
    enum Mark {}

    impl Request for Mark {
        type Params = &'static str;
        type Output<'a> = ();
    }

    vocab! {
        App, AppYield, AppOutput {
            Time(group time_group),
            Mark(Mark),
        }
    }

    /// Every time request routes to the one time slot.
    #[test]
    fn every_request_routes_to_the_time_slot() {
        fn slot<Q: Route<Slot = TimeSlot>>() {}

        slot::<TimeNow>();
        slot::<TimeSleep>();
        slot::<TimeWall>();

        fn group<V: Yields<TimeNow> + Yields<TimeSleep> + Yields<TimeWall>>() {}

        group::<Time>();
        group::<App>();

        fn capability<V: TimeIo>() {}

        capability::<Time>();
        capability::<App>();
    }
}
