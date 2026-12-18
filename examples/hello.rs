//! # Hello
//!
//! A coroutine timing a nap on the host's clock, run on an application
//! whose time module answers from a canned clock. README.md shows this file
//! as is.

use std::time::Duration;

use io_free::{app, io::Io, run::Run};
use io_time::{TimeAsk, TimeInterrupted, TimeIo};

/// The protocol: no clock, no runtime, only requests.
async fn nap<V: TimeIo>(io: Io<V>, length: Duration) -> Result<Duration, TimeInterrupted> {
    let start = io.now().await;
    io.sleep(length).await?;
    Ok(io.now().await - start)
}

/// The time module: a canned clock here, `Instant` and `thread::sleep`
/// (io-time-std) or a tokio timer elsewhere.
mod canned {
    use std::time::Duration;

    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };
    use io_time::{Time, TimeNow, TimeSleep, TimeSlot, TimeWall, TimeYield};

    pub struct Canned(Duration);

    impl app::Module<'_> for Canned {
        type Vocab = Time;
        type View = ();

        fn new((): ()) -> Self {
            Self(Duration::from_secs(1_000))
        }
    }

    impl<V: Yields<TimeNow> + Yields<TimeSleep> + Yields<TimeWall>> Serve<Time, V> for Canned {
        fn serve<B: HostBuffers>(&mut self, ask: TimeYield, answer: Answer<'_, V, B>) {
            match ask {
                TimeYield::Now(()) => {
                    answer.reply(<V as Yields<TimeNow>>::reply(self.0));
                }
                TimeYield::Wall(()) => {
                    let wall = Duration::from_secs(1_797_552_000) + self.0;
                    answer.reply(<V as Yields<TimeWall>>::reply(wall));
                }
                TimeYield::Sleep(length) => {
                    println!("> sleep {length:?}");
                    self.0 += length;
                    answer.reply(<V as Yields<TimeSleep>>::reply(Ok(())));
                }
            }
        }
    }

    pub type Module<'a> = Canned;
    pub type Slot = TimeSlot;
}

app! {
    time: canned;
}

fn main() {
    let mut app = App::new(&());
    let slept = app.run(|io| nap(io, Duration::from_millis(250)));
    println!("< slept {:?}", slept.unwrap());
}
