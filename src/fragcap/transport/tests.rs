//! Real loopback WebSockets. Only discovery, credentials and process identity
//! are simulated. Each test owns its listener and an isolated client runtime.
use super::*;
use crate::fragcap::wire::{
    tests::{envelope, position, snapshot},
    Wire, WireError,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::{future::Future, sync::Arc, time::Duration};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{watch, Notify},
};
use tokio_tungstenite::{accept_async, client_async, tungstenite::Message, WebSocketStream};

type Peer = WebSocketStream<TcpStream>;

async fn bounded<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(6), future)
        .await
        .expect("no loopback progress")
}

#[derive(Clone)]
struct Fake {
    published: watch::Receiver<Option<Descriptor>>,
    scanned: Arc<Notify>,
}

impl Environment for Fake {
    fn scan(&mut self) -> Result<Descriptor, Status> {
        self.scanned.notify_one();
        self.published
            .borrow_and_update()
            .clone()
            .ok_or(Status::Waiting)
    }

    fn token_for(&mut self, d: &Descriptor) -> Result<String, Status> {
        if self.published.borrow().as_ref() != Some(d) {
            return Err(Status::Waiting);
        }
        Ok(format!("fixture-{}", d.generation))
    }

    fn changed(&mut self) -> bool {
        self.published.has_changed().unwrap()
    }

    fn target(&mut self) -> Option<Target> {
        Some(Target {
            pid: 7,
            creation_time_100ns: 134000000000000001,
        })
    }
}

struct Host {
    origin: Instant,
    listener: TcpListener,
    published: watch::Sender<Option<Descriptor>>,
    control: Control,
    task: tokio::task::JoinHandle<()>,
}

impl Host {
    async fn start(host_first: bool) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let descriptor = Descriptor {
            plugin_id: "sample".into(),
            host_session_id: "host".into(),
            run_id: "run".into(),
            generation: "0".repeat(32),
            port: listener.local_addr().unwrap().port(),
        };
        let (published, source) = watch::channel(host_first.then_some(descriptor.clone()));
        let scanned = Arc::new(Notify::new());
        let fake = Fake {
            published: source,
            scanned: scanned.clone(),
        };
        let control = Control::default();
        let wake = control.wake.subscribe();
        let origin = Instant::now() - Duration::from_millis(100);
        let task = tokio::spawn(run(control.clone(), origin, wake, move || fake.clone()));
        tokio::task::yield_now().await;
        assert_eq!(control.status(), Status::Off);
        assert!(tokio::time::timeout(Duration::ZERO, scanned.notified())
            .await
            .is_err());
        control.set_enabled(true);
        if !host_first {
            bounded(scanned.notified()).await;
            published.send_replace(Some(descriptor));
        }
        Self {
            origin,
            listener,
            published,
            control,
            task,
        }
    }

    async fn subscriber(&self, cursor: Option<u64>) -> Peer {
        let (stream, _) = bounded(self.listener.accept()).await.unwrap();
        let mut peer = bounded(accept_async(stream)).await.unwrap();
        let request = receive(&mut peer).await;
        let current = self.published.borrow();
        let d = current.as_ref().unwrap();
        assert_eq!(request["type"], "subscribe");
        assert!(request["token"] == format!("fixture-{}", d.generation));
        assert_eq!(request.get("from_seq"), cursor.map(Value::from).as_ref());
        peer
    }

    async fn expect(&self, status: Status) {
        bounded(async {
            while self.control.status() != status {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await;
    }

    async fn catch_up(&self, peer: &mut Peer) {
        send(peer, snapshot()).await;
        self.expect(Status::CatchingUp).await;
        send(peer, envelope("progress", json!({"next_cursor":6}))).await;
        self.expect(Status::Waiting).await;
    }

    async fn stop(self) {
        self.control.shutdown();
        bounded(self.task).await.unwrap();
    }
}

async fn send(peer: &mut Peer, row: Value) {
    bounded(peer.send(Message::text(row.to_string())))
        .await
        .unwrap();
}

async fn receive(peer: &mut Peer) -> Value {
    let message = bounded(peer.next()).await.unwrap().unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

async fn disconnected(mut peer: Peer) {
    assert!(matches!(
        bounded(peer.next()).await,
        None | Some(Err(_) | Ok(Message::Close(_)))
    ));
}

async fn refuse(peer: &mut Peer, reason: &'static str) {
    use tokio_tungstenite::tungstenite::protocol::{frame::coding::CloseCode, CloseFrame};
    bounded(peer.close(Some(CloseFrame {
        code: CloseCode::Library(4000),
        reason: reason.into(),
    })))
    .await
    .unwrap();
}

#[tokio::test]
async fn a_close_reason_alone_cannot_reset_a_verified_cursor() {
    let host = Host::start(true).await;
    let mut peer = host.subscriber(None).await;
    host.catch_up(&mut peer).await;
    refuse(&mut peer, "cursor_expired").await;
    let next = host.subscriber(Some(6)).await;
    host.stop().await;
    disconnected(next).await;
}

#[tokio::test]
async fn absent_host_appears_and_busy_retry_leaves_another_viewer_running() {
    let host = Host::start(false).await;
    // A full host can refuse before it reads the subscription.
    let mut refused = bounded(accept_async(
        bounded(host.listener.accept()).await.unwrap().0,
    ))
    .await
    .unwrap();
    let addr = host.listener.local_addr().unwrap();
    let viewer = async {
        let stream = TcpStream::connect(addr).await.unwrap();
        let (mut peer, _) = client_async(format!("ws://{addr}"), stream).await.unwrap();
        let request = {
            let current = host.published.borrow();
            let d = current.as_ref().unwrap();
            Wire::new(d, None).subscribe(&format!("fixture-{}", d.generation))
        };
        peer.send(Message::text(request)).await.unwrap();
        peer
    };
    let (mut viewer, mut other) =
        bounded(async { tokio::join!(viewer, host.subscriber(None)) }).await;
    send(&mut other, snapshot()).await;
    assert_eq!(receive(&mut viewer).await, snapshot());
    refuse(&mut refused, "consumer_limit_reached").await;
    host.expect(Status::Unavailable(WireError::Busy.reason()))
        .await;
    drop(refused);
    let mut ours = host.subscriber(None).await;
    host.catch_up(&mut ours).await;
    host.control.set_enabled(false);
    assert_eq!(host.control.status(), Status::Off);
    disconnected(ours).await;
    host.stop().await;
    let progress = envelope("progress", json!({"next_cursor":6}));
    send(&mut other, progress.clone()).await;
    assert_eq!(receive(&mut viewer).await, progress);
}

#[tokio::test]
async fn same_run_resumes_filtered_progress_but_expiry_requires_a_new_baseline() {
    let host = Host::start(true).await;
    let mut initial = host.subscriber(None).await;
    host.catch_up(&mut initial).await;
    drop(initial);

    let mut resumed = host.subscriber(Some(6)).await;
    let mut reply = snapshot();
    reply["accepted_from_seq"] = json!(6);
    reply["next_seq"] = json!(8);
    send(&mut resumed, reply).await;
    host.expect(Status::CatchingUp).await;
    send(&mut resumed, position(6, 1800000000000000001)).await;
    send(&mut resumed, position(7, 1800000000000000002)).await;
    host.expect(Status::Waiting).await;
    assert!(host.control.inbox.lock().unwrap().queue.is_empty());
    drop(resumed);

    let mut expired = host.subscriber(Some(8)).await;
    send(&mut expired, envelope("error", json!({
        "code":"cursor_expired","requested_from_seq":8,"earliest_available_seq":10,"next_seq":12
    }))).await;
    host.expect(Status::Unavailable(WireError::Expired.reason()))
        .await;
    disconnected(expired).await;
    let mut fresh = host.subscriber(None).await;
    let mut reply = snapshot();
    reply["earliest_available_seq"] = json!(10);
    reply["accepted_from_seq"] = json!(10);
    reply["next_seq"] = json!(12);
    send(&mut fresh, reply).await;
    host.expect(Status::CatchingUp).await;
    host.stop().await;
    disconnected(fresh).await;
}

#[tokio::test]
async fn replacing_generation_on_the_same_port_retires_the_socket_and_cursor() {
    let host = Host::start(true).await;
    let mut first = host.subscriber(None).await;
    host.catch_up(&mut first).await;
    // Miss the change notification. Periodic reconciliation must still replace the socket.
    host.published.send_if_modified(|d| {
        d.as_mut().unwrap().generation = "1".repeat(32);
        false
    });
    disconnected(first).await;
    let mut replacement = host.subscriber(None).await;
    host.catch_up(&mut replacement).await;
    host.stop().await;
    disconnected(replacement).await;
}

#[tokio::test]
async fn opt_out_and_shutdown_interrupt_a_pending_authentication_reply() {
    let host = Host::start(true).await;
    let pending = host.subscriber(None).await;
    host.control.set_enabled(false);
    assert_eq!(host.control.status(), Status::Off);
    disconnected(pending).await;
    host.control.set_enabled(true);
    let pending = host.subscriber(None).await;
    host.stop().await;
    disconnected(pending).await;
}

#[tokio::test]
async fn loopback_to_reader_then_disconnect_revokes_only_position() {
    use crate::game::observations::Kind;
    let host = Host::start(true).await;
    let mut peer = host.subscriber(None).await;
    host.catch_up(&mut peer).await;
    let mut local = crate::fragcap::tests::local();
    let now = || host.origin.elapsed().as_millis() as u64;
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    send(&mut peer, position(6, wall)).await;
    bounded(async {
        loop {
            host.control.drain(&mut local, now());
            if host.control.status() == Status::Live {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
    assert_eq!(local.view().position_evidence(now()).unwrap().seq, 6);
    drop(peer);
    host.expect(LOST).await;
    assert!(local.view().get(Kind::Position, now()).is_none());
    assert!(local.view().get(Kind::World, now()).is_some());
    host.stop().await;
}
