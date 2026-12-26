use super::*;
use crate::local_control::uuid;

fn test_endpoint() -> PathBuf {
    PathBuf::from(format!("{}test-{}", prefix().unwrap(), uuid().as_str()))
}

#[test]
fn real_sid_bound_pipe_roundtrip_and_single_owner() {
    let path = test_endpoint();
    let (server, incoming) = Server::start(&path).unwrap();
    assert!(Server::start(&path).is_err());
    let client = thread::spawn(move || {
        request(
            &path,
            b"request bytes",
            Instant::now() + Duration::from_secs(3),
        )
        .unwrap()
    });
    let delivery = incoming.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(delivery.request, b"request bytes");
    delivery
        .reply
        .send(Reply::failure(None, Failure::new("stale")))
        .unwrap();
    assert_eq!(client.join().unwrap().error.unwrap().code, "stale");
    drop(server);
}

#[test]
fn malformed_frames_and_partial_io_respect_deadlines_and_stop() {
    let path = test_endpoint();
    let (server, incoming) = Server::start(&path).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut pipe = connect(&path, deadline).unwrap();
    let stop = AtomicBool::new(false);
    transfer(
        &pipe,
        &mut ((MAX_REQUEST + 1) as u32).to_be_bytes(),
        true,
        deadline,
        &stop,
    )
    .unwrap();
    let raw = read_frame(&mut pipe, MAX_REPLY, deadline, &stop).unwrap();
    let reply: Reply = serde_json::from_slice(&raw).unwrap();
    assert_eq!(reply.error.unwrap().code, "invalidRequest");
    assert!(incoming.try_recv().is_err());

    let deadline = Instant::now() + Duration::from_millis(100);
    let mut partial = connect(&path, deadline).unwrap();
    transfer(&partial, &mut [0], true, deadline, &stop).unwrap();
    assert!(read_frame(&mut partial, MAX_REPLY, deadline, &stop).is_err());
    let start = Instant::now();
    drop(server);
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn rejected_names_cannot_redirect_a_request_to_a_different_sid_or_network() {
    for path in [
        r"\\server\pipe\fastra-control-any",
        r"\\.\pipe\fastra-control-S-1-1-0-test",
        r"\\.\pipe\fastra-control-other\subpath",
    ] {
        assert!(pipe_name(Path::new(path)).is_err());
    }
}

#[test]
fn absent_endpoint_returns_before_the_delivery_deadline() {
    let path = test_endpoint();
    let deadline = Instant::now() + Duration::from_secs(3);
    let error = request(&path, b"request", deadline).unwrap_err();
    assert_eq!(error.code, "endpointMissing");
    assert!(Instant::now() < deadline);
}

#[test]
fn early_disconnects_leave_all_connection_workers_available() {
    let path = test_endpoint();
    let name = pipe_name(&path).unwrap();
    let descriptor = security::UserSecurity::new(false).unwrap();
    let pipes: Vec<_> = (0..INSTANCES)
        .map(|index| instance(&name, &descriptor, index == 0).unwrap())
        .collect();
    let deadline = Instant::now() + Duration::from_secs(5);
    let raw_client = || loop {
        let client = unsafe {
            CreateFileW(
                name.as_ptr(),
                FILE_READ_DATA | FILE_WRITE_DATA,
                0,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if client != INVALID_HANDLE_VALUE {
            return unsafe { OwnedHandle::from_raw_handle(client) };
        }
        assert_eq!(
            io::Error::last_os_error().raw_os_error(),
            Some(ERROR_PIPE_BUSY as i32)
        );
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    };
    // Jede Instanz erhält sicher einen Abbruch, bevor ihr Worker Connect aufruft.
    let clients: Vec<_> = (0..INSTANCES).map(|_| raw_client()).collect();
    drop(clients);
    let (sender, receiver) = mpsc::sync_channel(4);
    let mut server = Server {
        admission: Arc::default(),
        stop: Arc::default(),
        workers: Vec::new(),
    };
    for pipe in pipes {
        let stop = server.stop.clone();
        let admission = server.admission.clone();
        let sender = sender.clone();
        server.workers.push(thread::spawn(move || {
            serve(
                pipe,
                &stop,
                &admission,
                sender,
                encode_reply,
                |failure| Reply::failure(None, failure),
            );
        }));
    }
    for _ in 0..INSTANCES * 2 {
        drop(raw_client());
    }
    let client = thread::spawn(move || request(&path, b"still available", deadline).unwrap());
    let delivery = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(delivery.request, b"still available");
    delivery.reply.send(Reply::new(None)).unwrap();
    assert!(client.join().unwrap().error.is_none());
}
