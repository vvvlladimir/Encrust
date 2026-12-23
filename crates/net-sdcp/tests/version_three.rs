//! A version 3 board, played against the real client over its WebSocket: it acknowledges a
//! command first and reports its status afterwards, on a topic of its own, as the
//! specification describes; see `docs/formats/sdcp.md`.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::thread::JoinHandle;
use std::time::Duration;

use net_sdcp::{Control, Machine, Printer, SdcpError, Stage, Transport};
use serde_json::{Value, json};
use tungstenite::Message;

/// The port the protocol fixes the control socket on.
const CONTROL_PORT: u16 = 3030;

/// Every test plays a board on that one port, so they take it in turns.
static PORT: std::sync::Mutex<()> = std::sync::Mutex::new(());

const BOARD: &str = "ABCD1234ABCD1234";

/// How late the status report trails the acknowledgement of the command that asked for it.
const REPORT_LAG: Duration = Duration::from_millis(300);

fn a_printer() -> Printer {
    Printer {
        name: "Saturn4Ultra".into(),
        model: "ELEGOO Saturn 4 Ultra".into(),
        brand: "ELEGOO".into(),
        address: IpAddr::from(Ipv4Addr::LOCALHOST),
        mainboard_id: BOARD.into(),
        brand_id: "0a69ee780fbd40d7bfb95b312250bf46".into(),
        firmware: "V1.2.3".into(),
        protocol: "V3.0.0".into(),
        transport: Transport::WebSocket,
    }
}

/// What the board reports the `n`th time it is asked, and what it answers a start with.
#[derive(Clone, Copy)]
struct Script {
    status: fn(usize) -> Value,
    start_ack: fn(usize) -> u32,
    /// What the board answers any other command with, `Ack` included.
    reply: fn(u64) -> Value,
    /// Whether it reports, and so names itself, on a request addressed to nobody.
    names_itself: bool,
}

/// A board that takes every other command and says nothing more.
fn accepts(_: u64) -> Value {
    json!({"Ack": 0})
}

/// Plays one connection of a board on the control port, and returns the acks it gave
/// each start command once the client hangs up.
fn a_board(script: Script) -> (std::sync::MutexGuard<'static, ()>, JoinHandle<Vec<u32>>) {
    let held = PORT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, CONTROL_PORT)).unwrap_or_else(|error| {
        panic!(
            "TCP port {CONTROL_PORT} on loopback is taken ({error}); the protocol fixes it there"
        )
    });
    let board = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the client connects");
        let mut socket = tungstenite::accept(stream).expect("the client opens a WebSocket");
        let (mut asked, mut starts) = (0, Vec::new());
        while let Ok(message) = socket.read() {
            let Message::Text(text) = message else {
                continue;
            };
            let request: Value = serde_json::from_str(&text).expect("a request is JSON");
            let cmd = request["Data"]["Cmd"]
                .as_u64()
                .expect("a request has a command");
            let data = match cmd {
                0 | 1 => json!({"Ack": 0}),
                128 => {
                    let ack = (script.start_ack)(starts.len());
                    starts.push(ack);
                    json!({"Ack": ack})
                }
                other => (script.reply)(other),
            };
            // As a board that answers only to its own name.
            if request["Data"]["MainboardID"] != BOARD {
                if script.names_itself {
                    let report = json!({"Status": {}, "Topic": format!("sdcp/status/{BOARD}")});
                    socket
                        .send(Message::text(report.to_string()))
                        .expect("listening");
                }
                continue;
            }
            let response = json!({"Id": "x", "Data": {"Cmd": cmd, "Data": data,
                "RequestID": request["Data"]["RequestID"], "MainboardID": BOARD,
                "TimeStamp": 0}, "Topic": format!("sdcp/response/{BOARD}")});
            socket
                .send(Message::text(response.to_string()))
                .expect("the client is listening");
            if cmd == 1 {
                let attributes = json!({"Attributes": {"Name": "Bench A",
                    "MachineName": "Saturn 4 Ultra", "BrandName": "ELEGOO",
                    "ProtocolVersion": "V3.0.0", "FirmwareVersion": "V1.5.2",
                    "MainboardID": BOARD}, "Topic": format!("sdcp/attributes/{BOARD}")});
                socket
                    .send(Message::text(attributes.to_string()))
                    .expect("listening");
            }
            if cmd == 0 {
                std::thread::sleep(REPORT_LAG);
                let status = json!({"Status": (script.status)(asked), "MainboardID": BOARD,
                    "TimeStamp": 0, "Topic": format!("sdcp/status/{BOARD}")});
                asked += 1;
                socket
                    .send(Message::text(status.to_string()))
                    .expect("the client is listening");
            }
        }
        starts
    });
    (held, board)
}

fn connected() -> Control {
    Control::connect(&a_printer(), Duration::from_secs(5)).expect("the board is listening")
}

#[test]
fn a_status_is_the_report_that_follows_the_acknowledgement() {
    let (_held, board) = a_board(Script {
        status: |_| {
            json!({"CurrentStatus": [1], "PrintInfo": {"Status": 3,
            "CurrentLayer": 3, "TotalLayer": 6, "Filename": "cube.goo"}})
        },
        start_ack: |_| 0,
        reply: accepts,
        names_itself: true,
    });
    let mut control = connected();
    let status = control.refresh_status().expect("the board reports");
    assert_eq!(
        status.machine(),
        Machine::Printing,
        "the board said it prints"
    );
    assert_eq!(status.print_info.stage(), Stage::Exposing);
    assert_eq!(status.print_info.current_layer, 3);
    drop(control);
    board.join().expect("the board ran to the end");
}

#[test]
fn a_print_starts_once_the_board_has_checked_the_file_it_was_sent() {
    let (_held, board) = a_board(Script {
        status: |asked| match asked {
            0 => json!({"CurrentStatus": [0], "PrintInfo": {"Status": 10}}),
            _ => json!({"CurrentStatus": [0], "PrintInfo": {"Status": 0}}),
        },
        // Settled by its own report, the board still refuses the first start once.
        start_ack: |tried| u32::from(tried == 0),
        reply: accepts,
        names_itself: true,
    });
    let mut control = connected();
    control
        .start_print("cube.goo", 0)
        .expect("the board starts once it is free");
    drop(control);
    let starts = board.join().expect("the board ran to the end");
    assert_eq!(
        starts,
        vec![1, 0],
        "no start while it checks, one more after busy"
    );
}

#[test]
fn a_board_printing_something_else_refuses_at_once() {
    let (_held, board) = a_board(Script {
        status: |_| json!({"CurrentStatus": [1], "PrintInfo": {"Status": 3}}),
        start_ack: |_| 1,
        reply: accepts,
        names_itself: true,
    });
    let mut control = connected();
    let refused = control.start_print("cube.goo", 0);
    assert!(
        matches!(refused, Err(SdcpError::PrintRefused { ack: 1, .. })),
        "{refused:?}"
    );
    drop(control);
    let starts = board.join().expect("the board ran to the end");
    assert_eq!(starts, vec![1], "asked once, not until the window closes");
}

fn idle(_: usize) -> Value {
    json!({"CurrentStatus": [0]})
}

#[test]
fn the_history_is_a_list_of_ids_and_each_is_described_on_request() {
    let (_held, board) = a_board(Script {
        status: idle,
        start_ack: |_| 0,
        reply: |cmd| match cmd {
            320 => json!({"Ack": 0, "HistoryData": ["0e8a", "3add"]}),
            321 => json!({"Ack": 0, "HistoryDetailList": [{"TaskId": "0e8a",
                "TaskName": "/media/mmcblk0p3/dragon.goo", "TaskStatus": 1,
                "Thumbnail": "http://127.0.0.1:3030/media/0e8a.bmp"}]}),
            _ => json!({"Ack": 0}),
        },
        names_itself: true,
    });
    let mut control = connected();
    let ids = control.history().expect("the board lists its prints");
    assert_eq!(ids, ["0e8a", "3add"]);
    let tasks = control
        .tasks(&ids[..1])
        .expect("the board describes a print");
    assert_eq!(tasks[0].file_name(), "dragon.goo");
    assert_eq!(tasks[0].ending(), net_sdcp::Ending::Finished);
    drop(control);
    board.join().expect("the board ran to the end");
}

#[test]
fn a_command_the_board_refuses_is_an_error_naming_what_was_asked() {
    let (_held, board) = a_board(Script {
        status: idle,
        start_ack: |_| 0,
        reply: |_| json!({"Ack": 1}),
        names_itself: true,
    });
    let mut control = connected();
    let refused = control.pause();
    assert!(
        matches!(
            refused,
            Err(SdcpError::CommandRefused {
                what: "pause",
                ack: 1,
                ..
            })
        ),
        "{refused:?}"
    );
    drop(control);
    board.join().expect("the board ran to the end");
}

#[test]
fn the_camera_answers_where_its_stream_is() {
    let (_held, board) = a_board(Script {
        status: idle,
        start_ack: |_| 0,
        reply: |_| json!({"Ack": 0, "VideoUrl": "rtsp://127.0.0.1:554/video"}),
        names_itself: true,
    });
    let mut control = connected();
    let url = control.video(true).expect("the board streams");
    assert_eq!(url.as_deref(), Some("rtsp://127.0.0.1:554/video"));
    drop(control);
    board.join().expect("the board ran to the end");
}

#[test]
fn a_board_without_a_camera_says_so() {
    let (_held, board) = a_board(Script {
        status: idle,
        start_ack: |_| 0,
        reply: |_| json!({"Ack": 2}),
        names_itself: true,
    });
    let mut control = connected();
    let refused = control.video(true);
    assert!(
        matches!(&refused, Err(SdcpError::CommandRefused { ack: 2, reason, .. })
            if reason.contains("no camera")),
        "{refused:?}"
    );
    drop(control);
    board.join().expect("the board ran to the end");
}

#[test]
fn a_board_known_only_by_its_address_says_who_it_is() {
    let (_held, board) = a_board(Script {
        status: idle,
        start_ack: |_| 0,
        reply: accepts,
        names_itself: true,
    });
    let window = Duration::from_secs(5);
    let printer = net_sdcp::introduce(Ipv4Addr::LOCALHOST.into(), window).expect("it answers");
    assert_eq!(printer.mainboard_id, BOARD);
    assert_eq!(printer.name, "Bench A");
    assert_eq!(printer.model, "Saturn 4 Ultra");
    assert_eq!(printer.brand_id, "x", "the Id its answers carry");
    assert_eq!(printer.transport, Transport::WebSocket);
    board.join().expect("the board ran to the end");
}

#[test]
fn a_board_that_never_names_itself_is_an_error_not_a_nameless_printer() {
    let (_held, board) = a_board(Script {
        status: idle,
        start_ack: |_| 0,
        reply: accepts,
        names_itself: false,
    });
    let window = Duration::from_millis(500);
    let asked = net_sdcp::introduce(Ipv4Addr::LOCALHOST.into(), window);
    assert!(
        matches!(asked, Err(SdcpError::Nameless { .. })),
        "{asked:?}"
    );
    board.join().expect("the board ran to the end");
}

/// The list the specification draws: paths, with folders among them.
fn lists_a_cube(cmd: u64) -> Value {
    match cmd {
        258 => json!({"Ack": 0, "FileList": [{"name": "/local/cube.goo", "type": 1},
            {"name": "/local/old", "type": 0}]}),
        _ => json!({"Ack": 0}),
    }
}

#[test]
fn a_file_is_on_the_board_once_it_is_checked_and_listed() {
    let (_held, board) = a_board(Script {
        status: |asked| match asked {
            0 => json!({"CurrentStatus": [2]}),
            _ => json!({"CurrentStatus": [0]}),
        },
        start_ack: |_| 0,
        reply: lists_a_cube,
        names_itself: true,
    });
    let mut control = connected();
    assert_eq!(control.files().expect("a list"), ["cube.goo", "old"]);
    let window = Duration::from_secs(10);
    control
        .wait_for_file("cube.goo", window)
        .expect("the board has it");
    let missing = control.wait_for_file("dragon.goo", Duration::ZERO);
    assert!(
        matches!(&missing, Err(SdcpError::NotKept { filename }) if filename == "dragon.goo"),
        "{missing:?}"
    );
    drop(control);
    board.join().expect("the board ran to the end");
}
