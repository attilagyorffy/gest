use crate::support::helpers::GestCmd;

fn add_task_to_phase(g: &GestCmd, iter_id: &str, task_id: &str, phase: u32) {
  let phase = phase.to_string();
  g.cmd()
    .args(["iteration", "add", iter_id, task_id, "--phase", &phase])
    .assert()
    .success();
}

#[test]
fn given_later_phase_open_work_when_active_phase_is_in_progress_then_has_available_excludes_iteration() {
  let g = GestCmd::new();
  let iter_id = g.create_iteration("gated list sprint");
  let phase_one = g.create_task("phase one claimed");
  let phase_two = g.create_task("phase two open");
  add_task_to_phase(&g, &iter_id, &phase_one, 1);
  add_task_to_phase(&g, &iter_id, &phase_two, 2);
  g.claim_task(&phase_one);

  let output = g
    .cmd()
    .args(["iteration", "list", "--has-available"])
    .output()
    .expect("iteration list failed to run");

  assert!(
    output.status.success(),
    "iteration list --has-available should succeed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(
    !stdout.contains("gated list sprint"),
    "iteration should be hidden until active phase has available work: {stdout}"
  );
}

#[test]
fn it_aliases_list_to_ls() {
  let g = GestCmd::new();
  g.create_iteration("Aliased listable");

  let output = g
    .cmd()
    .args(["iteration", "ls"])
    .output()
    .expect("iteration ls failed to run");

  assert!(output.status.success(), "iteration ls (alias) should succeed");
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("Aliased listable"), "got: {stdout}");
}

#[test]
fn it_lists_iterations() {
  let g = GestCmd::new();
  g.create_iteration("Listable sprint");

  let output = g
    .cmd()
    .args(["iteration", "list"])
    .output()
    .expect("iteration list failed to run");

  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("Listable sprint"), "got: {stdout}");
}
