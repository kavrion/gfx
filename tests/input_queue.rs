//! Host tests for the bounded neutral input event queue.

use kernel_gfx::input::{
    EVENT_QUEUE_CAPACITY, EventQueue, EventRecord, EventType, InputEvent, Modifiers, PushOutcome,
    button, key, key_state, modifier_for_key, syn,
};

fn key_event(code: u16, value: i32) -> InputEvent {
    InputEvent::new(EventType::Key, code, value)
}

fn report() -> InputEvent {
    InputEvent::new(EventType::Syn, syn::SYN_REPORT, 0)
}

#[test]
fn syn_report_batches_reads() {
    let mut queue = EventQueue::new();
    assert_eq!(
        queue.push(key_event(key::A, key_state::PRESS)),
        PushOutcome::Queued
    );
    assert!(queue.pending_batch());
    assert_eq!(queue.push(report()), PushOutcome::Queued);
    assert!(!queue.pending_batch());
    assert_eq!(queue.batches(), 1);

    assert_eq!(
        queue.push(key_event(key::A, key_state::RELEASE)),
        PushOutcome::Queued
    );
    assert_eq!(queue.push(report()), PushOutcome::Queued);

    let mut out = [EventRecord::EMPTY; 8];
    let first = queue.read(&mut out);
    assert_eq!(first.count, 2);
    assert!(first.batch_complete);
    assert!(!first.syn_dropped);
    assert_eq!(out[0].event.code, key::A);
    assert_eq!(out[1].event.code, syn::SYN_REPORT);

    let second = queue.read(&mut out);
    assert_eq!(second.count, 2);
    assert!(second.batch_complete);
    assert!(queue.is_empty());
    assert_eq!(queue.batches(), 2);

    let mut empty = [EventRecord::EMPTY; 4];
    let partial = queue.read(&mut empty);
    assert_eq!(partial.count, 0);
    assert!(!partial.batch_complete);
}

#[test]
fn partial_batch_is_visible() {
    let mut queue = EventQueue::new();
    queue.push(key_event(key::B, key_state::PRESS));
    let mut out = [EventRecord::EMPTY; 4];
    let read = queue.read(&mut out);
    assert_eq!(read.count, 1);
    assert!(!read.batch_complete);
    assert!(queue.pending_batch(), "no SYN_REPORT closed the batch");
}

#[test]
fn overflow_drops_new_events_and_marks_syn_dropped() {
    let mut queue = EventQueue::with_who(7);
    queue.set_now(12, 34);
    assert_eq!(
        queue.push(key_event(key::SHIFT_LEFT, key_state::PRESS)),
        PushOutcome::Queued
    );
    assert!(queue.modifiers().contains(Modifiers::SHIFT));
    for index in 0..EVENT_QUEUE_CAPACITY - 1 {
        let event = key_event((index & 0x7fff) as u16, key_state::PRESS);
        assert_eq!(queue.push(event), PushOutcome::Queued);
    }
    assert!(queue.is_full());
    assert_eq!(queue.dropped(), 0);

    assert_eq!(
        queue.push(key_event(key::A, key_state::PRESS)),
        PushOutcome::Dropped
    );
    assert_eq!(queue.dropped(), 1);
    assert_eq!(queue.len(), EVENT_QUEUE_CAPACITY);
    assert_eq!(queue.modifiers(), Modifiers::NONE);

    let mut out = [EventRecord::EMPTY; 4];
    let read = queue.read(&mut out);
    assert_eq!(read.count, 1);
    assert!(read.syn_dropped);
    assert_eq!(out[0].who, 7);
    assert_eq!(out[0].event.kind, EventType::Syn);
    assert_eq!(out[0].event.code, syn::SYN_DROPPED);
    assert_eq!(out[0].event.sec, 12);
    assert_eq!(out[0].event.usec, 34);
    assert_eq!(queue.len(), EVENT_QUEUE_CAPACITY);

    let first = queue.pop().expect("queued event");
    assert_eq!(first.event.code, key::SHIFT_LEFT);
}

#[test]
fn timestamp_and_who_are_preserved() {
    let mut queue = EventQueue::with_who(3);
    queue.set_now(11, 22);

    queue.push(key_event(key::A, key_state::PRESS).stamped(5, 6));
    queue.push_at(7, 8, key_event(key::B, key_state::PRESS));
    queue.push_with_who(9, key_event(key::C, key_state::PRESS));
    queue.push_now(key_event(key::D, key_state::PRESS));

    let first = queue.pop().expect("first");
    assert_eq!((first.who, first.event.sec, first.event.usec), (3, 5, 6));
    let second = queue.pop().expect("second");
    assert_eq!((second.who, second.event.sec, second.event.usec), (3, 7, 8));
    let third = queue.pop().expect("third");
    assert_eq!((third.who, third.event.sec, third.event.usec), (9, 0, 0));
    let fourth = queue.pop().expect("fourth");
    assert_eq!(
        (fourth.who, fourth.event.sec, fourth.event.usec),
        (3, 11, 22)
    );
    assert!(queue.pop().is_none());
}

#[test]
fn modifiers_track_press_release_and_caps() {
    let mut queue = EventQueue::with_who(1);
    queue.push(key_event(key::SHIFT_LEFT, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::SHIFT));
    queue.push(key_event(key::CTRL_LEFT, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::CTRL));
    queue.push(key_event(key::ALT_RIGHT, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::ALT));
    queue.push(key_event(key::SHIFT_LEFT, key_state::RELEASE));
    assert!(!queue.modifiers().contains(Modifiers::SHIFT));
    queue.push(key_event(key::SHIFT_LEFT, key_state::REPEAT));
    assert!(!queue.modifiers().contains(Modifiers::SHIFT));

    queue.push(key_event(key::CAPS_LOCK, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::CAPS));
    queue.push(key_event(key::CAPS_LOCK, key_state::RELEASE));
    assert!(queue.modifiers().contains(Modifiers::CAPS));
    queue.push(key_event(key::CAPS_LOCK, key_state::PRESS));
    assert!(!queue.modifiers().contains(Modifiers::CAPS));

    assert_eq!(modifier_for_key(key::SHIFT_RIGHT), Some(Modifiers::SHIFT));
    assert_eq!(modifier_for_key(key::A), None);
}

#[test]
fn hardware_code_space_remains_stable_for_protocol_translation() {
    assert_eq!(key::A, 30);
    assert_eq!(key::KEYBOARD_LAST, 0x7f);
    assert_eq!(button::BASE, 0x100);
    assert_eq!(button::LEFT, 0x110);
    assert_eq!(button::TOUCH, 0x14a);
}
