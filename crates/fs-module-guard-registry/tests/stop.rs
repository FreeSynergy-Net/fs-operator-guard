//! The stop state the door reads: unreadable until written, written only through the writer, age on the module's own clock.

use std::time::Duration;

use fs_core_door_guard::{StopScope, StopSource, StopState};
use fs_module_guard_registry::stop_pair;

#[test]
fn the_reader_is_unreadable_until_the_first_write() {
    let (_writer, reader) = stop_pair();
    assert!(reader.reading().is_err(), "fail closed at boot");
}

#[test]
fn a_write_is_read_with_a_small_age_and_a_rewrite_resets_it() {
    let (writer, reader) = stop_pair();
    writer.record(StopState::Stopped(StopScope::All));
    let first = reader.reading().unwrap();
    assert_eq!(first.state, StopState::Stopped(StopScope::All));
    std::thread::sleep(Duration::from_millis(30));
    let later = reader.reading().unwrap();
    assert!(later.age >= first.age, "the age only grows");
    assert!(later.age >= Duration::from_millis(30));
    writer.record(StopState::Open);
    let reopened = reader.reading().unwrap();
    assert_eq!(reopened.state, StopState::Open);
    assert!(reopened.age < later.age, "a new write resets the age");
}

#[test]
fn a_clone_of_the_reader_sees_the_same_state() {
    let (writer, reader) = stop_pair();
    let other = reader.clone();
    writer.record(StopState::Stopped(StopScope::Seats));
    assert_eq!(
        other.reading().unwrap().state,
        StopState::Stopped(StopScope::Seats)
    );
}
