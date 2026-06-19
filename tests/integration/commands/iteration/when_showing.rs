use crate::support::helpers::GestCmd;

fn add_task_to_phase(g: &GestCmd, iter_id: &str, task_id: &str, phase: u32) {
  let phase = phase.to_string();
  g.cmd()
    .args(["iteration", "add", iter_id, task_id, "--phase", &phase])
    .assert()
    .success();
}

#[test]
fn given_cancelled_task_without_blockers_when_showing_iteration_then_blocked_count_is_zero() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("cancelled count sprint");
  let task_id = g.create_task("cancelled but not blocked");
  add_task_to_phase(&g, &iter_id, &task_id, 1);
  g.cancel_task(&task_id);

  let output = g
    .cmd()
    .args(["--no-pager", "iteration", "show", &iter_id])
    .output()
    .expect("iteration show failed to run");

  assert!(
    output.status.success(),
    "iteration show should succeed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("0 blocked"), "got: {stdout}");
}

#[test]
fn given_open_blocker_when_showing_iteration_then_blocked_count_counts_unfinished_dependencies() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("blocked count sprint");
  let blocker = g.create_task("open blocker");
  let dependent = g.create_task("blocked dependent");
  g.block_task(&blocker, &dependent);
  add_task_to_phase(&g, &iter_id, &blocker, 1);
  add_task_to_phase(&g, &iter_id, &dependent, 1);

  let output = g
    .cmd()
    .args(["--no-pager", "iteration", "show", &iter_id])
    .output()
    .expect("iteration show failed to run");

  assert!(
    output.status.success(),
    "iteration show should succeed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("1 blocked"), "got: {stdout}");
}

#[test]
fn given_done_blocker_when_showing_iteration_then_blocked_count_ignores_resolved_dependency() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("resolved count sprint");
  let blocker = g.create_task("done blocker");
  let dependent = g.create_task("ready dependent");
  g.block_task(&blocker, &dependent);
  g.complete_task(&blocker);
  add_task_to_phase(&g, &iter_id, &blocker, 1);
  add_task_to_phase(&g, &iter_id, &dependent, 1);

  let output = g
    .cmd()
    .args(["--no-pager", "iteration", "show", &iter_id])
    .output()
    .expect("iteration show failed to run");

  assert!(
    output.status.success(),
    "iteration show should succeed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("0 blocked"), "got: {stdout}");
}

#[test]
fn it_aliases_show_to_view() {
  let g = GestCmd::new();
  let id = g.create_iteration("Viewable sprint");

  let output = g
    .cmd()
    .args(["iteration", "view", &id])
    .output()
    .expect("iteration view failed to run");

  assert!(output.status.success(), "iteration view (alias) should succeed");
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("Viewable sprint"), "got: {stdout}");
}

#[test]
fn it_respects_no_pager() {
  let g = GestCmd::new();
  let id = g.create_iteration("Pager-bypassed sprint");

  let output = g
    .cmd()
    .args(["--no-pager", "iteration", "show", &id])
    .output()
    .expect("iteration show --no-pager failed to run");

  assert!(output.status.success(), "iteration show --no-pager exited non-zero");
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("Pager-bypassed sprint"), "got: {stdout}");
}

#[test]
fn it_shows_iteration_status_for_new_iteration() {
  let g = GestCmd::new();
  let id = g.create_iteration("Status sprint");

  let output = g
    .cmd()
    .args(["iteration", "status", &id])
    .output()
    .expect("iteration status failed to run");

  assert!(output.status.success(), "iteration status exited non-zero");
}
