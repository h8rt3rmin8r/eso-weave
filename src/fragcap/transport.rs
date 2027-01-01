//! The only dialing code. The reader, UI and hook never perform discovery or I/O.
use super::{
    discovery::{self, Descriptor, Discovery},
    evidence::{Feed, Receipt},
    wire::WireError,
    Control, Status, Target,
};
use futures_util::{SinkExt, StreamExt};
use std::{
    net::Ipv4Addr,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{net::TcpStream, sync::watch, time};
use tokio_tungstenite::{
    client_async_with_config,
    tungstenite::{protocol::WebSocketConfig, Message},
};

#[cfg(test)]
mod tests;

const LOST: Status = Status::Unavailable("Feed disconnected");
const TIMEOUT: Status = Status::Unavailable("Feed did not respond");
const JOIN_TIMEOUT: Duration = Duration::from_secs(3);
const RESCAN: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(200);

trait Environment {
    fn scan(&mut self) -> Result<Descriptor, Status>;
    fn changed(&mut self) -> bool;
    fn target(&mut self) -> Option<Target>;
    fn token_for(&mut self, expected: &Descriptor) -> Result<String, Status>;
}

impl Environment for Discovery {
    fn scan(&mut self) -> Result<Descriptor, Status> {
        self.scan()
    }
    fn changed(&mut self) -> bool {
        self.changed()
    }
    fn target(&mut self) -> Option<Target> {
        discovery::current_target()
    }
    fn token_for(&mut self, expected: &Descriptor) -> Result<String, Status> {
        self.token_for(expected)
    }
}

pub struct Runtime {
    control: Control,
    stopped: std::sync::mpsc::Receiver<()>,
}

impl Runtime {
    pub fn spawn(control: Control, origin: Instant) -> Self {
        let worker = control.clone();
        let wake = control.wake.subscribe();
        let (finished, stopped) = std::sync::mpsc::channel();
        let start = thread::Builder::new()
            .name("fragcap".into())
            .spawn(move || {
                match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt.block_on(run(worker, origin, wake, Discovery::new)),
                    Err(_) => worker.failed(),
                }
                let _ = finished.send(());
            });
        if start.is_err() {
            control.failed();
        }
        Self { control, stopped }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.control.shutdown();
        // A stalled OS query cannot hold up application exit. Shutdown
        // already revoked the revision, including work still in flight.
        let _ = self.stopped.recv_timeout(Duration::from_secs(1));
    }
}

async fn run<E: Environment>(
    control: Control,
    origin: Instant,
    mut wake: watch::Receiver<()>,
    factory: impl Fn() -> E,
) {
    loop {
        wake.borrow_and_update();
        let (closed, status, revision) = {
            let state = control.inbox.lock().unwrap();
            (state.closed, state.status, state.revision)
        };
        if closed {
            return;
        }
        if status == Status::Off {
            let _ = wake.changed().await;
            continue;
        }
        // Dropping serve cancels the socket, pending connect, retries and
        // watcher together. A new opt-in always gets a new cursor.
        tokio::select! {
            biased;
            _ = wake.changed() => {},
            _ = serve(&control, revision, origin, factory()) => {},
        }
    }
}

async fn wait_for_change(env: &mut impl Environment, delay: Duration) {
    let stop = time::Instant::now() + delay;
    while time::Instant::now() < stop && !env.changed() {
        time::sleep_until(stop.min(time::Instant::now() + POLL)).await;
    }
}

async fn serve(control: &Control, revision: u64, origin: Instant, mut env: impl Environment) {
    let mut current: Option<Feed> = None;
    let minimum = Duration::from_millis(250);
    let mut delay = minimum;
    while control.revision() == revision {
        let descriptor = match env.scan() {
            Ok(d) => d,
            Err(status) => {
                control.report(revision, status);
                wait_for_change(&mut env, RESCAN).await;
                continue;
            }
        };
        if control.revision() != revision {
            return;
        }
        if current
            .as_ref()
            .is_none_or(|feed| feed.descriptor != descriptor)
        {
            current = Some(Feed::new(descriptor, control.clone(), revision));
            control.report(revision, Status::Waiting);
            delay = minimum;
        }
        let feed = current.as_mut().unwrap();
        if feed.ended {
            wait_for_change(&mut env, RESCAN).await;
            continue;
        }
        let started = Instant::now();
        let status = match exchange(&mut env, feed, control, revision, origin).await {
            Ok(()) => Status::Unavailable("Feed ended"),
            Err(status) => status,
        };
        control.report(revision, status);
        if started.elapsed() >= Duration::from_secs(8) {
            delay = minimum
        }
        wait_for_change(&mut env, delay).await;
        delay = (delay * 2).min(Duration::from_secs(8));
    }
}

fn problem(error: WireError) -> Status {
    Status::Unavailable(error.reason())
}

async fn exchange(
    env: &mut impl Environment,
    feed: &mut Feed,
    control: &Control,
    revision: u64,
    origin: Instant,
) -> Result<(), Status> {
    let port = feed.descriptor.port;
    let mut socket = time::timeout(JOIN_TIMEOUT, async {
        // No DNS, HTTP redirect handling, remote endpoint or proxy.
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|_| LOST)?;
        let limit = Some(4 * 1024 * 1024);
        let config = WebSocketConfig::default()
            .max_message_size(limit)
            .max_frame_size(limit);
        let (mut socket, _) =
            client_async_with_config(format!("ws://127.0.0.1:{port}"), stream, Some(config))
                .await
                .map_err(|_| LOST)?;
        if control.revision() != revision {
            return Err(Status::Off);
        }
        let token = env.token_for(&feed.descriptor)?;
        if control.revision() != revision {
            return Err(Status::Off);
        }
        feed.rejoin(origin.elapsed().as_millis() as u64);
        socket
            .send(Message::text(feed.subscribe(&token)))
            .await
            .map_err(|_| LOST)?;
        Ok(socket)
    })
    .await
    .map_err(|_| TIMEOUT)??;
    let deadline = time::Instant::now() + JOIN_TIMEOUT;
    let mut next_scan = Instant::now() + RESCAN;
    let mut poll = time::interval_at(time::Instant::now() + POLL, POLL);
    poll.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    let mut target = env.target();
    loop {
        let message = tokio::select! {
            biased;
            _ = time::sleep_until(deadline), if !feed.joined() => return Err(TIMEOUT),
            _ = poll.tick() => {
                if env.changed() || Instant::now() >= next_scan {
                    if env.scan()? != feed.descriptor { return Err(Status::Waiting) }
                    next_scan = Instant::now() + RESCAN;
                }
                target = env.target();
                if feed.joined() {
                    feed.tick(origin.elapsed().as_millis() as u64, target);
                }
                continue
            }
            next = socket.next() => next.ok_or(LOST)?.map_err(|_| LOST)?,
        };
        match message {
            Message::Text(data) => {
                if (!feed.joined() || env.changed()) && env.scan()? != feed.descriptor {
                    return Err(Status::Waiting);
                }
                let wall_ns = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| LOST)?
                    .as_nanos() as u64;
                let receipt = Receipt {
                    ms: origin.elapsed().as_millis() as u64,
                    wall_ns,
                };
                feed.accept(data.as_bytes(), receipt, target)
                    .map_err(problem)?;
                if feed.ended {
                    return Ok(());
                }
            }
            Message::Ping(_) | Message::Pong(_) => continue, // Tungstenite automatically queues Pong.
            Message::Close(Some(frame)) if !frame.reason.is_empty() => {
                let code = WireError::from_code(&frame.reason);
                return Err(if code == WireError::Expired {
                    LOST
                } else {
                    problem(code)
                });
            }
            Message::Close(_) => return Err(LOST),
            _ => return Err(problem(WireError::Invalid)),
        }
    }
}
