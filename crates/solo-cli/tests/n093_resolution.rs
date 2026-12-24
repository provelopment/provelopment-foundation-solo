//! `N093-RESOLUTION-01`: bounded concurrent Linux owned-group termination regression.
//!
//! This target exists for exactly one reason. `n093_01` in the byte-frozen smoke suite proves the
//! owned-group teardown **once**; a single run cannot distinguish a proof from a coincidence when
//! the decision depends on two adjacent `/proc` syscalls. Every invocation here must still
//! terminate the group it owns, reap its own leader, observe the same descendant non-running, and
//! decide itself strictly inside the fixed 15 000 ms deadline — with the exact accepted schema and
//! an empty stderr — while several workers drive that path at once on the same host.
//!
//! Nothing here re-runs a failed invocation, retries until green, relaxes a bound, filters a case,
//! or converts a refusal into a pass. The count is fixed and bounded, so the check is a proof of the
//! mechanism under contention and not a search for a green sample.
//!
//! On a host that is not Linux the body is platform-inapplicable: nothing is asserted, and no Linux
//! proof is either claimed or falsified.

#[cfg(target_os = "linux")]
mod linux {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    /// The compiled binary under test. Never a `PATH` lookup, never a caller-supplied executable.
    const BIN: &str = env!("CARGO_BIN_EXE_solo-cli");

    /// The one fixed deadline the binary itself enforces, in milliseconds.
    const GROUP_DEADLINE_MS: u64 = 15_000;

    /// The fixed total number of bounded invocations. Inside the authorised 32–64 range.
    const TOTAL: usize = 32;

    /// The fixed number of concurrent workers driving those invocations.
    const WORKERS: usize = 4;

    /// The outer budget one invocation gets before this harness kills and reaps it. It exceeds the
    /// binary's own deadline only so that a genuine timeout is observed as the binary's refusal
    /// rather than as a harness kill.
    const CASE_TIMEOUT_MS: u64 = 20_000;

    /// The cap on the whole check. Exceeding it fails the check; it is never raised.
    const STRESS_CAP_MS: u64 = 180_000;

    /// One bounded observation of one real invocation.
    struct Run {
        index: usize,
        exit_code: Option<i32>,
        stdout: String,
        stderr: String,
        timed_out: bool,
    }

    /// Runs the compiled binary once for the owned-group proof, under the fixed case budget.
    fn run_one(index: usize) -> Run {
        let mut child = Command::new(BIN)
            .args(["--internal-media-host-probe-v1", "group-parent"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the compiled solo-cli binary must launch");

        let mut stdout_pipe = child.stdout.take().expect("stdout must be piped");
        let mut stderr_pipe = child.stderr.take().expect("stderr must be piped");
        let stdout_reader = thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stdout_pipe.by_ref().take(4096).read_to_end(&mut buffer);
            buffer
        });
        let stderr_reader = thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stderr_pipe.by_ref().take(4096).read_to_end(&mut buffer);
            buffer
        });

        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => {}
                Err(error) => panic!("invocation {index} must stay observable: {error}"),
            }
            if started.elapsed() >= Duration::from_millis(CASE_TIMEOUT_MS) {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            thread::sleep(Duration::from_millis(5));
        };

        let stdout =
            String::from_utf8_lossy(&stdout_reader.join().expect("stdout reader")).into_owned();
        let stderr =
            String::from_utf8_lossy(&stderr_reader.join().expect("stderr reader")).into_owned();
        let (exit_code, timed_out) = match status {
            Some(status) => (status.code(), false),
            None => (None, true),
        };

        Run {
            index,
            exit_code,
            stdout,
            stderr,
            timed_out,
        }
    }

    /// Splits one accepted evidence line into `(key, value)` pairs, refusing anything surprising.
    fn evidence_fields(line: &str) -> Vec<(String, String)> {
        line.trim_end_matches('\n')
            .split(' ')
            .map(|token| {
                let (key, value) = token
                    .split_once('=')
                    .unwrap_or_else(|| panic!("every evidence token is key=value: {token:?}"));
                (key.to_owned(), value.to_owned())
            })
            .collect()
    }

    /// Reads one numeric field, refusing an absent, duplicated or non-numeric one.
    fn numeric(fields: &[(String, String)], key: &str) -> u64 {
        let mut values = fields
            .iter()
            .filter(|(field, _)| field.as_str() == key)
            .map(|(_, value)| value);
        let value = values.next().unwrap_or_else(|| panic!("missing `{key}`"));
        assert!(values.next().is_none(), "`{key}` must appear exactly once");
        value
            .parse::<u64>()
            .unwrap_or_else(|_| panic!("`{key}` must be a plain decimal: {value:?}"))
    }

    /// Emits one bounded observation line straight to file descriptor 2.
    ///
    /// libtest captures the `print!`/`eprintln!` sink for a passing test, so a captured line would
    /// never reach the CI log. Writing to descriptor 2 does, which is how the reviewer reads the
    /// real values this check asserted, without any workflow change and without weakening anything.
    fn emit(label: &str, line: &str) {
        use std::io::Write;

        let mut stderr = std::io::stderr();
        let _ = writeln!(stderr, "{label}={}", line.trim_end());
    }

    /// The whole requirement for one invocation, asserted exactly and without slack.
    fn check(run: &Run) {
        let index = run.index;
        assert!(
            !run.timed_out,
            "invocation {index} must decide itself inside the fixed budget: stdout={:?} \
             stderr={:?}",
            run.stdout, run.stderr
        );
        assert_eq!(
            run.exit_code,
            Some(0),
            "invocation {index} must succeed under contention: stdout={:?} stderr={:?}",
            run.stdout,
            run.stderr
        );
        assert!(
            run.stderr.is_empty(),
            "invocation {index} must say nothing on stderr: {:?}",
            run.stderr
        );
        assert!(
            run.stdout.starts_with("media_host_group=terminated "),
            "invocation {index} must emit the exact accepted marker: {:?}",
            run.stdout
        );
        assert_eq!(
            run.stdout.matches('\n').count(),
            1,
            "invocation {index} must emit exactly one evidence line: {:?}",
            run.stdout
        );

        let fields = evidence_fields(&run.stdout);
        assert_eq!(
            fields.len(),
            9,
            "invocation {index} must carry the marker plus eight fixed fields: {fields:?}"
        );
        assert_eq!(fields[0].0, "media_host_group");
        assert_eq!(fields[0].1, "terminated");

        let leader = numeric(&fields, "leader_pid");
        let descendant = numeric(&fields, "descendant_pid");
        assert!(
            leader > 1,
            "invocation {index}: a real leader has a positive pid"
        );
        assert!(
            descendant > 1,
            "invocation {index}: a real descendant has a positive pid"
        );
        assert_ne!(
            descendant, leader,
            "invocation {index}: the descendant is a different process from its leader"
        );
        assert_eq!(
            numeric(&fields, "pgid"),
            leader,
            "invocation {index}: the group is the leader's own pid"
        );
        assert_eq!(
            numeric(&fields, "sid"),
            leader,
            "invocation {index}: the session is the leader's own pid"
        );
        assert_eq!(
            numeric(&fields, "signal"),
            9,
            "invocation {index}: the one signal is SIGKILL"
        );
        assert_eq!(
            numeric(&fields, "leader_reaped"),
            1,
            "invocation {index}: the leader was reaped by a checked wait"
        );
        assert_eq!(
            numeric(&fields, "descendant_nonrunning"),
            1,
            "invocation {index}: the same descendant was observed non-running"
        );

        let wall_ms = numeric(&fields, "wall_ms");
        assert!(
            wall_ms > 0 && wall_ms < GROUP_DEADLINE_MS,
            "invocation {index} must decide itself strictly inside its 15 000 ms deadline: \
             {wall_ms}"
        );
    }

    /// `N093-R01-04`: the owned-group proof holds for every one of a fixed, bounded number of
    /// invocations driven concurrently, and every one of them still decides itself strictly inside
    /// the unchanged deadline.
    #[test]
    fn n093_r01_04_the_owned_group_proof_holds_under_bounded_concurrency() {
        let started = Instant::now();
        let next = AtomicUsize::new(0);
        let results = Mutex::new(Vec::with_capacity(TOTAL));

        thread::scope(|scope| {
            for _ in 0..WORKERS {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= TOTAL {
                            break;
                        }
                        let run = run_one(index);
                        results
                            .lock()
                            .expect("the result set must stay usable")
                            .push(run);
                    }
                });
            }
        });

        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let mut runs = results
            .into_inner()
            .expect("the result set must stay usable");
        runs.sort_by_key(|run| run.index);
        assert_eq!(
            runs.len(),
            TOTAL,
            "every fixed invocation must be accounted for, with none added or dropped"
        );

        for run in &runs {
            check(run);
        }

        assert!(
            elapsed_ms < STRESS_CAP_MS,
            "the whole bounded check must finish inside {STRESS_CAP_MS} ms, not {elapsed_ms} ms"
        );

        let worst = runs
            .iter()
            .map(|run| numeric(&evidence_fields(&run.stdout), "wall_ms"))
            .max()
            .expect("at least one invocation");
        emit(
            "n093_concurrency",
            &format!(
                "invocations={TOTAL} workers={WORKERS} elapsed_ms={elapsed_ms} \
                 worst_wall_ms={worst} deadline_ms={GROUP_DEADLINE_MS}"
            ),
        );
    }
}
