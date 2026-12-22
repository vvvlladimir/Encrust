use super::*;
use std::net::IpAddr;

fn a_printer() -> Printer {
    Printer {
        name: "Saturn".into(),
        model: "Saturn 4 Ultra".into(),
        brand: "ELEGOO".into(),
        address: IpAddr::from([192, 168, 1, 42]),
        mainboard_id: "000000000001d354".into(),
        brand_id: "6b1c4a2e6b1c4a2e6b1c4a2e6b1c4a2e".into(),
        firmware: "V1.2.3".into(),
        protocol: "V3.0.0".into(),
        transport: Transport::WebSocket,
    }
}

fn an_older_printer() -> Printer {
    Printer {
        protocol: "V1.0.0".into(),
        transport: Transport::Mqtt,
        ..a_printer()
    }
}

#[test]
fn a_request_carries_the_board_id_in_its_topic_and_its_body() {
    let (request, id) = Request::new(&a_printer(), 128, serde_json::json!({"StartLayer": 0}));
    let text = serde_json::to_string(&request).expect("the request serialises");
    assert!(text.contains(r#""Topic":"sdcp/request/000000000001d354""#));
    assert!(text.contains(r#""MainboardID":"000000000001d354""#));
    assert!(text.contains(&format!(r#""RequestID":"{id}""#)));
    assert!(text.contains(r#""From":0"#));
}

#[test]
fn a_request_published_over_mqtt_carries_no_topic_field() {
    let (request, _) = Request::new(&an_older_printer(), 0, ());
    let text = serde_json::to_string(&request).expect("the request serialises");
    assert!(!text.contains("Topic"), "got {text}");
    assert_eq!(
        request_topic(&an_older_printer()),
        "/sdcp/request/000000000001d354",
        "the older spelling carries a leading slash"
    );
}

#[test]
fn two_requests_never_share_an_id() {
    let (_, first) = Request::new(&a_printer(), 0, ());
    let (_, second) = Request::new(&a_printer(), 0, ());
    assert_eq!(first.len(), 32, "the protocol asks for a 32-character ID");
    assert_ne!(first, second);
}

#[test]
fn a_response_is_read_as_its_ack() {
    let text = r#"{"Id":"x","Data":{"Cmd":128,"Data":{"Ack":2},
        "RequestID":"abc","MainboardID":"ffffffff","TimeStamp":1},
        "Topic":"sdcp/response/ffffffff"}"#;
    let Incoming::Response {
        request_id, ack, ..
    } = Incoming::parse(text, None).expect("valid JSON")
    else {
        panic!("the response topic decides");
    };
    assert_eq!(request_id, "abc");
    assert_eq!(ack, Some(2));
}

#[test]
fn a_response_with_no_topic_of_its_own_is_sorted_by_the_one_it_arrived_on() {
    let text = r#"{"Id":"x","Data":{"Cmd":1,"Data":{"Ack":0},
        "RequestID":"130f","MainboardID":"ABCD1234","TimeStamp":8567213}}"#;
    let Incoming::Response {
        request_id, ack, ..
    } = Incoming::parse(text, Some("/sdcp/response/ABCD1234")).expect("valid JSON")
    else {
        panic!("the topic the message came on decides");
    };
    assert_eq!(request_id, "130f");
    assert_eq!(ack, Some(0));
}

#[test]
fn status_and_attributes_are_told_apart_by_topic() {
    let status = r#"{"Status":{"CurrentStatus":[1],"PrintInfo":{"CurrentLayer":3,
        "TotalLayer":6}},"MainboardID":"ff","Topic":"sdcp/status/ff"}"#;
    let attributes = r#"{"Attributes":{"Name":"Saturn","MachineName":"Saturn 4 Ultra",
        "SupportFileType":["GOO"]},"MainboardID":"ff","Topic":"sdcp/attributes/ff"}"#;
    assert!(matches!(
        Incoming::parse(status, None).expect("valid JSON"),
        Incoming::Status(_)
    ));
    assert!(matches!(
        Incoming::parse(attributes, None).expect("valid JSON"),
        Incoming::Attributes(_)
    ));
}

/// Version 1 wraps its unprompted reports in `Data` as well, so the transfer counters
/// are one level deeper than they are over a WebSocket.
#[test]
fn a_version_one_status_is_read_out_of_its_data_block() {
    let text = r#"{"Id":"f252","Data":{"Status":{"CurrentStatus":1,"PreviousStatus":0,
        "PrintInfo":{"Status":0,"CurrentLayer":0,"TotalLayer":0},
        "FileTransferInfo":{"Status":0,"DownloadOffset":1024,"CheckOffset":0,
        "FileTotalSize":4096,"Filename":"model.goo"}},
        "MainboardID":"ABCD1234","TimeStamp":8629636}}"#;
    let Incoming::Status(status) =
        Incoming::parse(text, Some("/sdcp/status/ABCD1234")).expect("valid JSON")
    else {
        panic!("a status message is a status message either way round");
    };
    assert_eq!(status.file_transfer_info.download_offset, 1024);
    assert_eq!(status.file_transfer_info.file_total_size, 4096);
}

#[test]
fn an_error_message_keeps_its_code() {
    let text = r#"{"Id":"x","Data":{"Data":{"ErrorCode":"1"},"MainboardID":"ff"},
        "Topic":"sdcp/error/ff"}"#;
    let Incoming::Error(code) = Incoming::parse(text, None).expect("valid JSON") else {
        panic!("the error topic decides");
    };
    assert_eq!(code, "1");
}

#[test]
fn a_board_is_named_by_the_topic_it_reports_on() {
    let mut named = Named::default();
    named.learn("pong");
    assert_eq!(named.board, "", "a heartbeat names nobody");
    named.learn(r#"{"Status":{},"Topic":"sdcp/status/000000000001d354"}"#);
    assert_eq!(named.board, "000000000001d354");
    named.learn(r#"{"Id":"6b1c","Data":{},"Topic":"sdcp/response/"}"#);
    assert_eq!(named.board, "000000000001d354", "an empty name is no name");
    assert_eq!(named.brand, "6b1c");
}

#[test]
fn a_topic_we_do_not_act_on_is_ignored() {
    let text = r#"{"Data":{"Data":{"Message":"hi","Type":1}},"Topic":"sdcp/notice/ff"}"#;
    assert!(matches!(
        Incoming::parse(text, None).expect("valid JSON"),
        Incoming::Other
    ));
}
