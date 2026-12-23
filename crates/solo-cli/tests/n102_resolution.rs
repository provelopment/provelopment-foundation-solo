//! `N102-RESOLUTION-01` regression evidence: the probe path must never reach `WriteFailed`.
//!
//! The production Windows supervisor used to write the one-byte probe source unconditionally. A
//! probe child answers its bounded line and exits without ever reading stdin, so a writer thread
//! scheduled after that exit observed a broken pipe and the parent reported
//! `N102ProbeRefusalV1::Worker(ImageWorkerRunRefusalV1::WriteFailed)` although `ChildExited` had
//! already proved a zero exit. `RT-2` drives the real suspended-spawn / job-object / attribute-list
//! path repeatedly and requires every attempt to produce its bounded answer.

#![cfg(windows)]

use std::path::Path;

use solo_adapters::{
    ImageWorkerRunRefusalV1, N102ExtraInheritableV1, N102ProbeRefusalV1, run_n102_event_probe_v1,
};

/// The composition root's own binary, built by Cargo for this integration test.
const BIN: &str = env!("CARGO_BIN_EXE_solo-cli");

/// `RT-2`: 64 consecutive real probes never report `WriteFailed`, and every success preserves the
/// existing answer contract — both booleans true and a non-zero child pid, which the production
/// validation already requires to agree with the parent's own recorded pid, exit and reap.
///
/// The isolation assertions are unchanged and are re-checked afterwards: after 64 reaped children
/// neither the extra inheritable parent event nor the non-inheritable control may be signalled.
#[test]
fn rt2_probe_burst_never_reports_a_write_failure() {
    let extra = N102ExtraInheritableV1::create().expect("extra inheritable parent event");
    let control = N102ExtraInheritableV1::create_control().expect("non-inheritable control event");
    assert_eq!(
        extra.signaled_v1(),
        Some(false),
        "the extra inheritable event was already signaled before the burst"
    );
    assert_eq!(
        control.signaled_v1(),
        Some(false),
        "the control event was already signaled before the burst"
    );

    let mut answered = 0usize;
    let mut write_failures = 0usize;
    let mut other_failures: Vec<String> = Vec::new();
    for iteration in 0..64u32 {
        match run_n102_event_probe_v1(Path::new(BIN), extra.value(), control.value()) {
            Ok(answer) => {
                assert!(
                    answer.attempted,
                    "iteration {iteration}: the child did not execute both SetEvent attempts"
                );
                assert!(
                    answer.witness,
                    "iteration {iteration}: the child could not prove SetEvent plus a zero-timeout wait"
                );
                assert_ne!(
                    answer.pid, 0,
                    "iteration {iteration}: the child reported no pid"
                );
                answered += 1;
            }
            Err(N102ProbeRefusalV1::Worker(ImageWorkerRunRefusalV1::WriteFailed)) => {
                write_failures += 1;
            }
            Err(refusal) => other_failures.push(format!("iteration {iteration}: {refusal:?}")),
        }
    }

    assert_eq!(
        write_failures, 0,
        "the probe path still reaches WriteFailed in {write_failures} of 64 runs"
    );
    assert!(
        other_failures.is_empty(),
        "unexpected probe refusals: {other_failures:?}"
    );
    assert_eq!(
        answered, 64,
        "every probe must answer through the real spawn"
    );

    let extra_signaled = extra.signaled_v1();
    let control_signaled = control.signaled_v1();
    assert_eq!(
        extra_signaled,
        Some(false),
        "the extra inheritable parent event object was signaled by a probe child"
    );
    assert_eq!(
        control_signaled,
        Some(false),
        "the non-inheritable control event object was signaled by a probe child"
    );
    println!(
        "rt2 probes=64 answered={answered} write_failed={write_failures} \
         extra_event_signaled={} control_event_signaled={}",
        extra_signaled == Some(true),
        control_signaled == Some(true)
    );
}
