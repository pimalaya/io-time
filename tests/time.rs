//! # Time requests
//!
//! The clocks and the sleep: each reaches the host with what it asks and
//! its reply the coroutine, the wall clock is read when asked, an
//! interrupted sleep stops the coroutine with its error, the group embeds
//! in a vocabulary of this test, and every request forwards through a
//! layer.

use std::{
    error::Error,
    future::Future,
    pin::{Pin, pin},
    time::Duration,
};

use io_free::{
    buffer::ReadBufferNone,
    forward::Forward,
    io::Io,
    pump::{Pump, PumpState},
    vocab,
    vocab::{Fallible, Request, Yields},
};
use io_time::*;

/// Marks a step of the coroutine, a request of this test alone.
pub enum Mark {}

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

vocab! {
    Clock, ClockYield, ClockOutput {
        Time(group time_group),
    }
}

/// What a scripted host saw.
#[derive(Debug, Default, Eq, PartialEq)]
struct Seen {
    nows: usize,
    walls: usize,
    sleeps: Vec<Duration>,
}

/// The wall clock of the scripted host when its monotonic clock reads
/// zero: 2026-12-18 at midnight UTC.
const EPOCH_OFFSET: Duration = Duration::from_secs(1_797_552_000);

/// Times a nap through a vocabulary bound by the capability only.
async fn nap<V: TimeIo>(io: Io<V>, length: Duration) -> Result<Duration, TimeInterrupted> {
    let start = io.now().await;
    io.sleep(length).await?;
    Ok(io.now().await - start)
}

/// Answers each request of the group from a clock starting at `clock`,
/// moved forward by each sleep, interrupting sleeps longer than `max`.
fn serve(
    ask: TimeYield,
    clock: &mut Duration,
    max: Duration,
    seen: &mut Seen,
) -> TimeOutput<'static> {
    match ask {
        TimeYield::Now(()) => {
            seen.nows += 1;
            TimeOutput::Now(*clock)
        }
        TimeYield::Wall(()) => {
            seen.walls += 1;
            TimeOutput::Wall(EPOCH_OFFSET + *clock)
        }
        TimeYield::Sleep(length) if length > max => {
            seen.sleeps.push(length);
            TimeOutput::Sleep(TimeSleep::fail(TimeInterrupted))
        }
        TimeYield::Sleep(length) => {
            seen.sleeps.push(length);
            *clock += length;
            TimeOutput::Sleep(Ok(()))
        }
    }
}

/// Runs `coroutine` over [`Clock`], answering as [`serve`] does.
fn host<F: Future>(coroutine: F, max: Duration) -> (F::Output, Seen) {
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<Clock, _, _>::new(coroutine, ReadBufferNone::default());
    let mut clock = Duration::from_secs(100);
    let mut seen = Seen::default();

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ClockYield::Time(ask),
                answer,
            } => {
                let reply = serve(ask, &mut clock, max, &mut seen);
                answer.reply(ClockOutput::Time(reply));
            }
            PumpState::Complete(output) => break output,
        }
    };

    (output, seen)
}

#[test]
fn each_request_reaches_the_host_and_its_reply_the_coroutine() {
    let coroutine = nap(Io::<Clock>::new(), Duration::from_millis(250));
    let (output, seen) = host(coroutine, Duration::MAX);

    assert_eq!(output, Ok(Duration::from_millis(250)));
    assert_eq!(seen.nows, 2);
    assert_eq!(seen.sleeps, [Duration::from_millis(250)]);
}

/// Reads the wall clock before and after a nap: a wall clock given as a
/// parameter would read the same twice.
async fn stamps<V: TimeIo + Yields<TimeWall>>(
    io: Io<V>,
    length: Duration,
) -> Result<(Duration, Duration), TimeInterrupted> {
    let before = io.wall().await;
    io.sleep(length).await?;
    Ok((before, io.wall().await))
}

#[test]
fn the_wall_clock_is_read_when_asked() {
    let coroutine = stamps(Io::<Clock>::new(), Duration::from_secs(30));
    let (output, seen) = host(coroutine, Duration::MAX);

    let before = EPOCH_OFFSET + Duration::from_secs(100);
    let after = before + Duration::from_secs(30);
    assert_eq!(output, Ok((before, after)));
    assert_eq!(seen.walls, 2);
    assert_eq!(seen.nows, 0);
}

#[test]
fn a_request_alone_is_its_own_vocabulary() {
    let coroutine = async { Io::<TimeNow>::new().now().await };
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<TimeNow, _, _>::new(coroutine, ReadBufferNone::default());

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: (),
                answer,
            } => answer.reply(Duration::from_secs(7)),
            PumpState::Complete(output) => break output,
        }
    };

    assert_eq!(output, Duration::from_secs(7));
}

/// The host interrupts through `Answer::fail`, whatever the vocabulary.
#[test]
fn an_interrupted_sleep_stops_the_coroutine() {
    let coroutine = async {
        let io = Io::<Clock>::new();
        io.sleep(Duration::from_secs(60)).await?;
        io.now().await;
        Ok::<_, TimeInterrupted>(())
    };

    let coroutine = pin!(coroutine);
    let mut pump = Pump::<Clock, _, _>::new(coroutine, ReadBufferNone::default());
    let mut asked = 0;

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ClockYield::Time(TimeYield::Sleep(_)),
                answer,
            } => {
                asked += 1;
                answer.fail::<TimeSleep>(TimeInterrupted);
            }
            PumpState::Yielded { .. } => panic!("unexpected request"),
            PumpState::Complete(output) => break output,
        }
    };

    let err = output.unwrap_err();
    assert_eq!(asked, 1);
    assert_eq!(err, TimeInterrupted);
    assert_eq!(err.to_string(), "Sleep interrupted by the host");
    assert!(err.source().is_none());
}

/// A layer over `App` answering the marks itself and passing the time
/// group down with the group's own `forward`, `inner` pinned by the caller.
async fn marks<F: Future>(inner: Pin<&mut F>, seen: &mut Vec<&'static str>) -> F::Output {
    let mut pump = Pump::<App, _, _>::new(inner, ReadBufferNone::default());

    loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ask,
                answer,
            } => match ask {
                AppYield::Time(ask) => ask.forward(Io::<Clock>::new(), answer).await,
                AppYield::Mark(mark) => {
                    seen.push(mark);
                    answer.reply(AppOutput::Mark(()));
                }
            },
            PumpState::Complete(output) => break output,
        }
    }
}

#[test]
fn the_group_forwards_from_a_vocabulary_embedding_it() {
    let inner = async {
        let io = Io::<App>::new();
        io.r#yield::<Mark, _, _>("start", |()| ()).await;
        let napped = nap(io, Duration::from_secs(2)).await;
        let interrupted = nap(io, Duration::from_secs(9)).await;
        io.r#yield::<Mark, _, _>("end", |()| ()).await;
        (napped, interrupted)
    };

    let mut marked = Vec::new();
    let inner = pin!(inner);
    let coroutine = marks(inner, &mut marked);
    let ((napped, interrupted), seen) = host(coroutine, Duration::from_secs(5));

    assert_eq!(napped, Ok(Duration::from_secs(2)));
    assert_eq!(interrupted, Err(TimeInterrupted));
    assert_eq!(marked, ["start", "end"]);
    assert_eq!(seen.nows, 3);
    assert_eq!(
        seen.sleeps,
        [Duration::from_secs(2), Duration::from_secs(9)]
    );
}

/// A layer over `Clock` passing each request down on its own, picked out
/// of the group's sum.
async fn relay<F: Future>(inner: Pin<&mut F>) -> F::Output {
    let mut pump = Pump::<Clock, _, _>::new(inner, ReadBufferNone::default());

    loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ClockYield::Time(TimeYield::Now(ask)),
                answer,
            } => TimeNow::forward(Io::<Clock>::new(), ask, answer).await,
            PumpState::Yielded {
                request: ClockYield::Time(TimeYield::Sleep(ask)),
                answer,
            } => TimeSleep::forward(Io::<Clock>::new(), ask, answer).await,
            PumpState::Yielded {
                request: ClockYield::Time(TimeYield::Wall(ask)),
                answer,
            } => TimeWall::forward(Io::<Clock>::new(), ask, answer).await,
            PumpState::Complete(output) => break output,
        }
    }
}

#[test]
fn each_request_forwards_through_a_layer() {
    let inner = async {
        let io = Io::<Clock>::new();
        let napped = nap(io, Duration::from_secs(1)).await;
        (napped, io.wall().await)
    };

    let inner = pin!(inner);
    let ((napped, wall), seen) = host(relay(inner), Duration::MAX);

    assert_eq!(napped, Ok(Duration::from_secs(1)));
    assert_eq!(wall, EPOCH_OFFSET + Duration::from_secs(101));
    assert_eq!(seen.nows, 2);
    assert_eq!(seen.walls, 1);
    assert_eq!(seen.sleeps, [Duration::from_secs(1)]);
}
