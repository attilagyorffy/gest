# Blocked Availability Semantics Design

## Context

Gest uses task lifecycle status (`open`, `in-progress`, `done`, `cancelled`) and task
relationships (`blocks`, `blocked-by`) to coordinate agent work. The current code mixes
two different meanings of "blocked":

- a durable dependency edge exists
- the task is currently unavailable because at least one dependency is unfinished

This causes resolved dependencies to keep rendering as `blocked`, and lets some
availability paths disagree with the documented agent workflow.

## Goals

- Preserve parallel execution for independent tasks in the same active phase.
- Treat a task as currently blocked only when at least one blocker is non-terminal.
- Keep durable dependency edges visible after blockers are done.
- Make `iteration next`, `iteration graph`, `iteration show`, and web task views agree.
- Keep the change narrowly focused on blocked-state and availability semantics.

## Non-Goals

- Do not remove `blocked-by` or `blocks` relationships when blockers finish.
- Do not redesign the task relationship model.
- Do not change task lifecycle statuses.
- Do not add a new persisted task status named `blocked`.

## Semantics

Relationship edges answer "what depends on what." Availability answers "what can an
agent work on now."

A task is currently blocked when:

1. it has a `blocked-by` relationship, or the inverse `blocks` relationship points to
   it; and
2. at least one blocker task is not terminal (`done` or `cancelled`).

Resolved dependencies remain visible as dependency indicators, but they must not
override the lifecycle status badge.

The active phase is the lowest phase that still has non-terminal tasks. `iteration next`
must select open, unblocked tasks only from that phase. This preserves same-phase
parallelism: multiple independent open tasks in the active phase remain claimable by
different agents, while later phases wait until the active phase is terminal.

## Implementation Shape

Add a shared iteration-task availability representation near `IterationTaskRow`.
The row should expose both:

- all blocker IDs for graph display
- current unfinished blocker IDs for availability decisions

Callers should use the unfinished blocker list, or an explicit helper derived from it,
when deciding whether to display a `blocked` status or offer a task through
`iteration next`.

The graph can continue showing all `blocked-by` indicators so users can inspect the
dependency graph. It should render the `blocked` badge only for tasks with unfinished
blockers.

Web task list/detail should resolve blocker task statuses before showing the `blocked`
badge. A dependency on a completed task can still appear in links, but not as current
blocked state.

`iteration list --has-available` should use the same availability rules as
`iteration next`, including active-phase gating.

`iteration show` should compute the blocked count from unfinished blockers, not from
cancelled tasks.

## Test Plan

Use red-green-break-refactor:

1. Add failing tests that reproduce the current incorrect behavior.
2. Make the minimal shared availability change.
3. Refactor duplicate blocked-state logic to the shared representation.

Required coverage:

- graph renders `open` or `done` for tasks whose blockers are terminal
- graph still renders `blocked` when a blocker is open or in-progress
- graph still shows `blocked-by <id>` dependency indicators for resolved dependencies
- `iteration next` does not offer phase 2 while phase 1 has incomplete work
- `iteration next` can still offer multiple same-phase independent tasks after claims
- `iteration list --has-available` agrees with `iteration next`
- `iteration show` reports blocked count from unfinished dependencies, not cancelled
  task count
- web task detail/list do not show `BLOCKED` for resolved dependencies

## Residual Risk

Relationships to blocker tasks outside the current iteration should remain conservative
for scheduling. If gest cannot cheaply resolve an external blocker status in a given
path, the safe default is to treat that dependency as unfinished for `iteration next`.
Display-only surfaces may still show the dependency edge without claiming the task is
currently available.
