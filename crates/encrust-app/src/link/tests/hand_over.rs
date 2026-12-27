use super::*;
use crate::link::hand_over::hand_to;

#[test]
fn files_are_handed_to_the_open_window_without_waiting_for_its_frame() {
    let file = scratch("open");
    let link = Link::start(file.clone(), || {}).expect("a loopback port is free");
    let files = [cube()];

    let handing = hand_to(&file, &files, std::time::Duration::ZERO);

    assert!(matches!(handing, Handing::Taken), "{handing:?}");
    let (line, _) = link
        .listening
        .asked
        .try_recv()
        .expect("the window has them");
    assert!(matches!(line, Line::Open(taken) if taken == files));
}

#[test]
fn of_two_copies_started_together_one_opens_the_window_and_takes_the_others_files() {
    let file = scratch("turn");
    let wait = std::time::Duration::from_secs(20);
    let first = hand_to(&file, &[cube()], wait);
    let Handing::Open(turn) = first else {
        panic!("no window is open yet: {first:?}");
    };
    let second = std::thread::spawn({
        let file = file.clone();
        move || hand_to(&file, &[cube()], wait)
    });
    let _link = Link::start(file, || {}).expect("a loopback port is free");
    drop(turn);
    let handing = second.join().expect("the second copy ends");
    assert!(matches!(handing, Handing::Taken), "{handing:?}");
}

#[test]
fn a_file_left_by_a_window_that_crashed_holds_nobody_up() {
    let file = scratch("crashed");
    let link = Link::start(file.clone(), || {}).expect("a loopback port is free");
    let left = std::fs::read(&file).expect("the window wrote its file");
    let mut stale: Value = serde_json::from_slice(&left).expect("JSON");
    drop(link);
    let free = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("a port is free");
    stale["port"] = json!(free.local_addr().expect("it is bound").port());
    drop(free);
    std::fs::write(&file, stale.to_string()).expect("writable");

    let handing = hand_to(&file, &[cube()], std::time::Duration::ZERO);
    assert!(matches!(handing, Handing::Open(_)), "{handing:?}");
}

#[test]
fn a_window_left_open_is_found_once_a_later_one_closes() {
    let file = scratch("earlier");
    let first = Link::start(file.clone(), || {}).expect("a loopback port is free");
    let later = Link::start(file.clone(), || {}).expect("a loopback port is free");
    drop(later);

    let handing = hand_to(&file, &[cube()], std::time::Duration::ZERO);
    assert!(matches!(handing, Handing::Taken), "{handing:?}");
    assert!(first.listening.asked.try_recv().is_ok(), "the first has it");

    let last = Link::start(file.clone(), || {}).expect("a loopback port is free");
    drop(first);
    assert!(file.exists(), "it names the window still open");
    drop(last);
    assert!(!file.exists(), "no window is open");
}
