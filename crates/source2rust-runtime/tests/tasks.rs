use std::io::Write;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use source2rust_runtime::tasks;

static TEST_LOCK: Mutex<()> = Mutex::new(());
static REGISTRATIONS: AtomicUsize = AtomicUsize::new(0);

fn register() -> Result<(), source2rust_host::ApiError> {
    REGISTRATIONS.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

struct Session;

impl Session {
    fn start() -> Self {
        REGISTRATIONS.store(0, Ordering::Relaxed);
        tasks::initialize(register);
        Self
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        tasks::shutdown();
    }
}

struct CountDrop(Arc<AtomicUsize>);

impl Drop for CountDrop {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

fn receive<T>(receiver: &mpsc::Receiver<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        tasks::dispatch(false);
        tasks::dispatch(true);

        match receiver.try_recv() {
            Ok(value) => return value,
            Err(mpsc::TryRecvError::Disconnected) => panic!("background task did not return a result"),
            Err(mpsc::TryRecvError::Empty) => {}
        }

        assert!(Instant::now() < deadline, "background task timed out");
        thread::sleep(Duration::from_millis(1));
    }
}

async fn read_greeting(address: SocketAddr) -> [u8; 2] {
    let socket = tokio::net::TcpStream::connect(address).await.unwrap();
    let mut bytes = [0; 2];
    let mut length = 0;

    while length < bytes.len() {
        socket.readable().await.unwrap();
        match socket.try_read(&mut bytes[length..]) {
            Ok(0) => panic!("peer closed early"),
            Ok(count) => length += count,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => continue,
            Err(error) => panic!("{error}"),
        }
    }

    bytes
}

#[test]
fn network_work_runs_off_thread_and_game_callbacks_return_values_and_panics() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _session = Session::start();
    assert_eq!(REGISTRATIONS.load(Ordering::Relaxed), 0);

    let game_thread = thread::current().id();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let peer = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket.write_all(b"ok").unwrap();
    });

    let (sender, receiver) = mpsc::channel();
    tasks::run(async move {
        assert_ne!(thread::current().id(), game_thread);
        assert!(!source2rust_host::is_initialized());

        assert_eq!(&read_greeting(address).await, b"ok");
        tasks::sleep(Duration::from_millis(1)).await;

        let value = tasks::on_game_thread(false, move || {
            assert_eq!(thread::current().id(), game_thread);
            42
        })
        .await;

        let world = tasks::on_game_thread(true, move || {
            assert_eq!(thread::current().id(), game_thread);
            value + 1
        })
        .await;

        let failure = tasks::run(async {
            tasks::on_game_thread(true, || panic!("game callback failure")).await;
        })
        .await
        .unwrap_err();
        assert!(failure.is_panic());
        sender.send(world).unwrap();
    });

    assert_eq!(receive(&receiver), 43);
    assert_eq!(REGISTRATIONS.load(Ordering::Relaxed), 1);

    peer.join().unwrap();
}

#[test]
fn async_and_blocking_tasks_preserve_the_original_panic_payload() {
    fn fail() {
        std::panic::panic_any(42_u32);
    }

    let _lock = TEST_LOCK.lock().unwrap();
    let _session = Session::start();

    let future = tasks::run(async { fail() });
    let blocking = tasks::run_blocking(fail);
    let (sender, receiver) = mpsc::channel();
    tasks::run(async move {
        sender.send([future.await.unwrap_err(), blocking.await.unwrap_err()]).unwrap();
    });

    for error in receive(&receiver) {
        assert_eq!(error.into_panic().downcast_ref::<u32>(), Some(&42));
    }
}

#[test]
fn abort_skips_game_callback_and_shutdown_drops_pending_work_before_returning() {
    let _lock = TEST_LOCK.lock().unwrap();
    let session = Session::start();

    let dropped = Arc::new(AtomicUsize::new(0));
    let (started, receiver) = mpsc::channel();
    let token = CountDrop(dropped.clone());
    let handle = tasks::run(async move {
        let _token = token;
        started.send(()).unwrap();
        tasks::on_game_thread(false, || panic!("cancelled callback ran")).await;
    });

    receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    handle.abort();

    let (sender, finished) = mpsc::channel();
    tasks::run(async move {
        sender.send(handle.await.unwrap_err().is_cancelled()).unwrap();
    });

    // Wait for cancellation before pumping the callback queue.
    assert!(finished.recv_timeout(Duration::from_secs(5)).unwrap());
    tasks::dispatch(false);
    assert_eq!(dropped.load(Ordering::Relaxed), 1);

    let token = CountDrop(dropped.clone());
    tasks::run(async move {
        let _token = token;
        std::future::pending::<()>().await;
    });

    let callback_token = CountDrop(dropped.clone());
    let (started, receiver) = mpsc::channel();
    tasks::run(async move {
        started.send(()).unwrap();
        tasks::on_game_thread(true, move || {
            drop(callback_token);
            panic!("unloaded callback ran");
        })
        .await;
    });

    receiver.recv_timeout(Duration::from_secs(5)).unwrap();

    drop(session);
    assert_eq!(dropped.load(Ordering::Relaxed), 3);
    tasks::dispatch(false);
    tasks::dispatch(true);
}

#[test]
fn shutdown_joins_running_blocking_work() {
    let _lock = TEST_LOCK.lock().unwrap();
    let session = Session::start();

    let dropped = Arc::new(AtomicUsize::new(0));
    let token = CountDrop(dropped.clone());
    let (started, receiver) = mpsc::channel();
    tasks::run_blocking(move || {
        started.send(()).unwrap();
        thread::sleep(Duration::from_millis(30));
        drop(token);
    });

    receiver.recv_timeout(Duration::from_secs(5)).unwrap();

    drop(session);
    assert_eq!(dropped.load(Ordering::Relaxed), 1);
}

#[test]
fn concurrent_producers_deliver_all_game_callbacks_once() {
    let _lock = TEST_LOCK.lock().unwrap();
    let _session = Session::start();
    tasks::run(async {});

    let calls = Arc::new((0..4096).map(|_| AtomicUsize::new(0)).collect::<Vec<_>>());
    let (sender, receiver) = mpsc::channel();

    thread::scope(|scope| {
        for producer in 0..4 {
            let calls = calls.clone();
            let sender = sender.clone();
            scope.spawn(move || {
                for index in (producer..calls.len()).step_by(4) {
                    let calls = calls.clone();
                    let sender = sender.clone();
                    tasks::run(async move {
                        tasks::on_game_thread(index % 2 != 0, move || {
                            calls[index].fetch_add(1, Ordering::Relaxed);
                        })
                        .await;
                        sender.send(()).unwrap();
                    });
                }
            });
        }
    });

    for _ in 0..calls.len() {
        receive(&receiver);
    }

    assert!(calls.iter().all(|count| count.load(Ordering::Relaxed) == 1));
}
