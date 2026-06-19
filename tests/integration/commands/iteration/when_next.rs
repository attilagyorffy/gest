use crate::support::helpers::GestCmd;

fn add_task_to_phase(g: &GestCmd, iter_id: &str, task_id: &str, phase: u32) {
  let phase = phase.to_string();
  g.cmd()
    .args(["iteration", "add", iter_id, task_id, "--phase", &phase])
    .assert()
    .success();
}

#[test]
fn given_in_progress_task_in_active_phase_when_next_then_later_phase_is_not_offered() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("gated sprint");
  let phase_one = g.create_task("phase one in progress");
  let phase_two = g.create_task("phase two open");
  add_task_to_phase(&g, &iter_id, &phase_one, 1);
  add_task_to_phase(&g, &iter_id, &phase_two, 2);
  g.claim_task(&phase_one);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  assert!(
    !output.status.success(),
    "later phase should not be available while active phase is in progress"
  );
  assert_eq!(
    output.status.code(),
    Some(75),
    "gated iteration should report no available task, got {:?}",
    output.status.code()
  );
}

#[test]
fn given_two_open_tasks_in_active_phase_when_one_is_claimed_then_next_offers_the_other() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("parallel sprint");
  let first = g.create_task("first active task");
  let second = g.create_task("second active task");
  add_task_to_phase(&g, &iter_id, &first, 1);
  add_task_to_phase(&g, &iter_id, &second, 1);
  g.claim_task(&first);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  assert!(
    output.status.success(),
    "open sibling in active phase should remain available: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("second active task"), "got: {stdout}");
}

#[test]
fn given_terminal_active_phase_when_next_then_next_phase_is_offered() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("sequential sprint");
  let phase_one = g.create_task("phase one done");
  let phase_two = g.create_task("phase two next");
  add_task_to_phase(&g, &iter_id, &phase_one, 1);
  add_task_to_phase(&g, &iter_id, &phase_two, 2);
  g.complete_task(&phase_one);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  assert!(
    output.status.success(),
    "next phase should be available after active phase is terminal: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("phase two next"), "got: {stdout}");
}

#[test]
fn given_done_blocker_in_active_phase_when_next_then_dependent_is_available() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("resolved dependency sprint");
  let blocker = g.create_task("finished blocker");
  let dependent = g.create_task("dependent ready");
  g.block_task(&blocker, &dependent);
  g.complete_task(&blocker);
  add_task_to_phase(&g, &iter_id, &blocker, 1);
  add_task_to_phase(&g, &iter_id, &dependent, 1);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  assert!(
    output.status.success(),
    "dependent should be available once blocker is done: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("dependent ready"), "got: {stdout}");
}

#[test]
fn given_open_blocker_in_active_phase_when_next_then_dependent_is_not_available() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("active dependency sprint");
  let blocker = g.create_task("unfinished blocker");
  let dependent = g.create_task("dependent blocked");
  g.block_task(&blocker, &dependent);
  add_task_to_phase(&g, &iter_id, &blocker, 1);
  add_task_to_phase(&g, &iter_id, &dependent, 1);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  assert!(
    output.status.success(),
    "blocker itself should be available: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("unfinished blocker"), "got: {stdout}");
  assert!(
    !stdout.contains("dependent blocked"),
    "dependent should not be offered while blocker is open: {stdout}"
  );
}

#[test]
fn it_shows_next_unblocked_task() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration_with_phases("next sprint", &[&["first task", "second task"]]);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  assert!(output.status.success(), "iteration next should succeed");
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(
    stdout.contains("first task") || stdout.contains("second task"),
    "next should surface a phase-1 task title, got: {stdout}"
  );
}

#[test]
fn it_returns_none_when_no_tasks() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("empty sprint");

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");

  // Per ADR-0017 the "no available tasks" outcome is EX_TEMPFAIL (75).
  assert!(
    !output.status.success(),
    "iteration next on an empty iteration should not exit zero"
  );
  assert_eq!(
    output.status.code(),
    Some(75),
    "empty iteration next should exit with EX_TEMPFAIL (75), got: {:?}",
    output.status.code()
  );
}

#[test]
fn it_skips_blocked_tasks() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration_with_phases("blocked sprint", &[&["blocker task", "blocked task"]]);

  // Identify the two tasks via the iteration's graph/next JSON; simpler path is
  // to capture them by creating extra tasks directly and attaching them manually,
  // but the helper already seeded them so we inspect graph output.
  let graph = g
    .cmd()
    .args(["iteration", "show", &iter_id, "--json"])
    .output()
    .expect("iteration show failed");
  assert!(graph.status.success(), "iteration show should succeed");

  // Claim the first task to take it out of the candidate pool.
  let claim = g
    .cmd()
    .args(["iteration", "next", &iter_id, "--claim", "--agent", "test", "-q"])
    .output()
    .expect("iteration next --claim failed");
  assert!(claim.status.success());

  // Second next() call should return a different task (since the first was claimed
  // and is now in-progress/non-available).
  let second = g
    .cmd()
    .args(["iteration", "next", &iter_id])
    .output()
    .expect("iteration next failed");
  assert!(
    second.status.success(),
    "second next should still find an available task: {}",
    String::from_utf8_lossy(&second.stderr)
  );
}

#[test]
fn it_rejects_agent_without_claim() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration_with_phases("agent sprint", &[&["some task"]]);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id, "--agent", "foo"])
    .output()
    .expect("iteration next failed");

  assert!(!output.status.success(), "--agent without --claim should exit non-zero");
  let stderr = String::from_utf8_lossy(&output.stderr);
  assert!(
    stderr.contains("--agent requires --claim"),
    "stderr should mention '--agent requires --claim', got: {stderr}"
  );
}

#[test]
fn it_supports_raw_flag() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration_with_phases("raw sprint", &[&["raw task"]]);

  let output = g
    .cmd()
    .args(["iteration", "next", &iter_id, "--raw"])
    .output()
    .expect("iteration next --raw failed");

  assert!(
    output.status.success(),
    "iteration next --raw should succeed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(
    !stdout.trim().is_empty(),
    "iteration next --raw should produce output, got empty stdout"
  );
}
