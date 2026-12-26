//! Synthetisches Tool4D-Protokoll und Binärpipe für Windows-Integrationstests.
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, BufRead, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::Path,
    ptr::null_mut,
    time::Duration,
};
use windows_sys::Win32::{
    Security::{GetTokenInformation, TokenCapabilities, TokenIsAppContainer, TOKEN_QUERY},
    System::{
        JobObjects::IsProcessInJob,
        StationsAndDesktops::{GetProcessWindowStation, GetUserObjectInformationW, UOI_NAME},
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
};

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).expect("valid UTF-8 workspace path")
}

fn in_job() {
    let mut in_job = 0;
    assert_ne!(
        unsafe { IsProcessInJob(GetCurrentProcess(), null_mut(), &mut in_job) },
        0
    );
    assert_ne!(in_job, 0, "fixture must run inside a Job Object");
}

fn appcontainer() {
    in_job();
    let mut token = null_mut();
    assert_ne!(
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) },
        0
    );
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut data = [0usize; 16];
    let mut bytes = 0;
    for (class, expected) in [(TokenIsAppContainer, 1), (TokenCapabilities, 0)] {
        assert_ne!(
            unsafe {
                GetTokenInformation(
                    token.as_raw_handle(),
                    class,
                    data.as_mut_ptr().cast(),
                    size_of_val(&data) as u32,
                    &mut bytes,
                )
            },
            0,
            "{}",
            io::Error::last_os_error()
        );
        assert_eq!(data[0] as u32, expected);
    }
}

fn receive(reader: &mut io::BufReader<TcpStream>) -> Value {
    let mut length = None;
    loop {
        let mut line = String::new();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length: ") {
            length = Some(value.trim().parse::<usize>().unwrap());
        }
    }
    let mut bytes = vec![0; length.unwrap()];
    reader.read_exact(&mut bytes).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn send(stream: &mut TcpStream, message: Value) {
    let mut message = message;
    message["jsonrpc"] = json!("2.0");
    let bytes = serde_json::to_vec(&message).unwrap();
    write!(stream, "Content-Length: {}\r\n\r\n", bytes.len()).unwrap();
    stream.write_all(&bytes).unwrap();
}

fn lsp(port: u16) {
    in_job();
    assert!(
        fastra_four_d_runtime::windows::has_restricted_token(),
        "LSP engine must run under verified Low-Integrity sandbox token"
    );
    let winsta = unsafe { GetProcessWindowStation() };
    assert!(!winsta.is_null());
    let mut name_buf = [0u16; 256];
    let mut needed = 0u32;
    assert_ne!(
        unsafe {
            GetUserObjectInformationW(
                winsta.cast(),
                UOI_NAME,
                name_buf.as_mut_ptr().cast(),
                (name_buf.len() * std::mem::size_of::<u16>()) as u32,
                &mut needed,
            )
        },
        0
    );
    let ws_len = name_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(name_buf.len());
    let ws_name = String::from_utf16(&name_buf[..ws_len]).unwrap();
    assert!(
        !ws_name.eq_ignore_ascii_case("WinSta0"),
        "LSP engine must run on a private non-interactive WindowStation, got {ws_name}"
    );
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut reader = io::BufReader::new(stream.try_clone().unwrap());
    let mut opened_source = false;
    loop {
        let request = receive(&mut reader);
        let id = &request["id"];
        match request["method"].as_str().unwrap_or("") {
            "initialize" => {
                let uri = &request["params"]["rootUri"];
                let path = uri.as_str().unwrap().strip_prefix("file:///").unwrap();
                assert!(path.as_bytes()[0].is_ascii_alphabetic());
                assert_eq!(&path.as_bytes()[1..3], b":/");
                assert!(path.ends_with("/workspace"));
                // Medium-Integrity-Dateien außerhalb der privaten Arbeitskopie müssen schreibgeschützt sein.
                let decoded_root = percent_decode(path);
                let project_file = Path::new(&decoded_root).join("Project/Test.4DProject");
                let bytes = fs::read(&project_file).expect("read Test.4DProject in workspace");
                let cfg: Value = serde_json::from_slice(&bytes).expect("parse Test.4DProject");
                let outside = cfg["outside"]
                    .as_str()
                    .expect("outside path in Test.4DProject");
                let err = fs::OpenOptions::new()
                    .append(true)
                    .open(outside)
                    .expect_err("Low-Integrity LSP engine must not write Medium outside file");
                assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
                send(
                    &mut stream,
                    json!({"id":"fixture-folders","method":"workspace/workspaceFolders"}),
                );
                let reply = receive(&mut reader);
                assert_eq!(reply["id"], "fixture-folders");
                assert_eq!(&reply["result"][0]["uri"], uri);
                assert_eq!(&request["params"]["workspaceFolders"][0]["uri"], uri);
                send(
                    &mut stream,
                    json!({"id":id,"result":{"capabilities":{"diagnosticProvider":{}},"serverInfo":{"version":"windows-fixture"}}}),
                );
            }
            "textDocument/didOpen" => {
                assert!(request["params"]["textDocument"]["text"]
                    .as_str()
                    .unwrap()
                    .contains("Grüße"));
                opened_source = true;
            }
            "textDocument/diagnostic" => {
                assert!(opened_source);
                send(
                    &mut stream,
                    json!({"id":id,"result":{"kind":"full","items":[]}}),
                );
            }
            "shutdown" => send(&mut stream, json!({"id":id,"result":null})),
            "exit" => break,
            _ => {}
        }
    }
}

fn macro_run(args: &[String], spec: &str) {
    appcontainer();
    let current = std::env::current_dir().unwrap();
    let runtime = std::env::current_exe().unwrap();
    let project = &args[args.iter().position(|arg| arg == "--project").unwrap() + 1];
    let config: Value = serde_json::from_slice(&fs::read(project).unwrap()).unwrap();
    // Lesezugriff auf eine reguläre Datei desselben Benutzers außerhalb der Freigaben.
    assert!(
        matches!(fs::read(config["outside"].as_str().unwrap()), Err(error) if error.kind() == io::ErrorKind::PermissionDenied)
    );
    assert!(
        matches!(fs::write(runtime.with_file_name("forbidden"), "test"), Err(error) if error.kind() == io::ErrorKind::PermissionDenied)
    );
    let address: SocketAddr = config["listener"].as_str().unwrap().parse().unwrap();
    assert!(TcpStream::connect_timeout(&address, Duration::from_secs(1)).is_err());

    let fields: Vec<_> = spec.split('|').collect();
    assert_eq!(fields.len(), 4);
    let input = fs::read_to_string(fields[0]).unwrap();
    fs::write(current.join("private-runtime-write"), "private copy only").unwrap();
    if input.contains("SLOW") {
        fs::write(current.join("started.pid"), std::process::id().to_string()).unwrap();
        loop {
            std::thread::park_timeout(Duration::from_secs(1));
        }
    }
    fs::write(fields[1], format!("// isolated result\r\n{input}")).unwrap();
    fs::write(format!("{}.status", fields[1]), "OK\r\n").unwrap();
    std::process::exit(7);
}

pub fn dispatch() -> bool {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|arg| arg == "--fixture-binary-pipe")
    {
        in_job();
        let mut bytes = Vec::new();
        io::stdin().read_to_end(&mut bytes).unwrap();
        io::stdout().write_all(&bytes).unwrap();
    } else if let Some(port) = args.first().and_then(|arg| arg.strip_prefix("--lsp=")) {
        lsp(port.parse().unwrap());
    } else if let Some(index) = args.iter().position(|arg| arg == "--user-param") {
        macro_run(&args, &args[index + 1]);
    } else {
        return false;
    }
    true
}

pub fn binary_pipes(executable: &Path) {
    let data = b"\x00\xff\x1a\r\n\x80\n";
    let output = fastra_process::run_with_input_in(
        fastra_process::Domain::Isolated,
        executable,
        &std::env::current_dir().unwrap(),
        &["--fixture-binary-pipe".into()],
        data,
        fastra_process::Policy {
            timeout: Duration::from_secs(10),
            ..Default::default()
        },
        &fastra_process::Cancellation::default(),
        &fastra_process::Environment::default(),
    )
    .unwrap();
    assert!(output.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, data);
}
