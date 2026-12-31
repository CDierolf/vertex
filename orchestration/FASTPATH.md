# The harness fast path

`orchestration/fastpath.py` gives the coordinator advice, and that is all it does. It reads
`orchestration/tasks/board.json` and never writes it. It plans which tasks may run at once. It
keeps claims, rounds of tests and review, and recovery in a SQLite file outside every git
checkout. It evaluates the merge gate of `.claude/skills/vertex-merge/SKILL.md` over evidence it
is handed. It launches no model, starts no process, opens no network connection, writes nothing
to GitHub and merges nothing. The coordinator still chooses, dispatches, verifies and merges as
`orchestration/PLAYBOOK.md` and the skills say. Where the fast path and those documents differ,
they are right. Where its store and `board.json` disagree, `board.json` decides what may start.
A claim whose lease is live still keeps the lane and the paths it was given until it is
reconciled or the lease ends (see "Planning", "How the board and the store fit").

Python's standard library is all it needs. Issue #100 asked for it; VTX-033 built it; the
handoff `docs/handoffs/VTX-033-fastpath.md` says what was kept from the first draft, what
changed, and what was measured.

Each claim below names the test that covers it as `file Class.test_name`. A claim no test covers
says so.

## Running it

Run it from a checkout of `main`, through `orchestration/capped`, like anything else the
repository builds. An unmerged branch that changes it is run only where `GOVERNANCE.md`, "Where
a branch may run", allows it:

```sh
orchestration/capped python3 -I orchestration/fastpath.py validate
orchestration/capped python3 -I orchestration/fastpath.py plan
mkdir -p "$HOME/.local/state/vertex-fastpath"
S="$HOME/.local/state/vertex-fastpath/state.sqlite"
orchestration/capped python3 -I orchestration/fastpath.py --state "$S" plan
orchestration/capped python3 -I orchestration/fastpath.py --state "$S" claim \
  --task VTX-NNN --worker implementer --head FULL_HEAD_SHA --base FULL_BASE_SHA
orchestration/capped python3 -I orchestration/fastpath.py --state "$S" event \
  --task VTX-NNN --token "$TOKEN" --head FULL_HEAD_SHA --kind tests_failed \
  --key VTX-NNN:g1:r1:tests
orchestration/capped python3 -I orchestration/fastpath.py --state "$S" recover --mark
orchestration/capped python3 -I orchestration/fastpath.py --state "$S" release \
  --task VTX-NNN --reason "worktree checked, nothing in flight"
orchestration/capped python3 -I orchestration/fastpath.py --state "$S" status
orchestration/capped python3 -I orchestration/fastpath.py gate --evidence evidence.json
```

- `--board FILE` and `--state FILE` stand before the command, every other option after it.
- **The board** is the file `--board` names. Without that option it is
  `orchestration/tasks/board.json` of the checkout the program's own file lies in, not of the
  current directory. `validate`, `plan`, `claim`, `release` and `status` read it. `event`,
  `recover` and `gate` do not (`test_cli Command.test_validate_and_plan_on_the_frozen_board`,
  `AsAProgram.test_python_runs_it_on_the_live_board`, `Command.test_an_event_reads_no_board`).
  Not covered: another current directory, and that `recover` and `gate` read none.
- **The store** is the file `--state` names. `claim`, `event`, `recover`, `release` and `status`
  need it, `plan` may have it, and `validate` and `gate` pass it over. A command that uses it
  creates it when it is not there. So a mistyped path reads as a store without claims, and the
  plan made with it knows of none.
- `--slots` belongs to `plan` alone and `--ttl` to `claim` alone (`test_cli
  Command.test_ttl_and_slots_on_the_command_line`).
- **What it prints.** A command that succeeds prints one JSON object on standard output and
  exits 0. A refusal prints nothing there. It prints one line on standard error,
  `fastpath: refused: ...`, with no traceback, and exits 2 (`test_cli
  Command.test_refusals_print_one_line_and_no_traceback`). A gate whose advice is BLOCKED is no
  refusal: it prints its JSON object, with the numbered issues, and exits 2, without that line
  (`Command.test_gate_command`). Evidence that cannot be read as JSON is refused. A command line
  that cannot be parsed, such as one with an option of another command, exits 2 as well, with a
  usage message of several lines (`Command.test_ttl_and_slots_on_the_command_line`). Not covered:
  evidence that is not JSON, that a BLOCKED gate leaves standard error empty, and an id or a path
  with a line break in it, which a refusal repeats as it is, so that it is more than one line.
- No action writes `board.json` (`test_cli Command.test_the_live_board_is_never_written`,
  `test_board TheRealBoard.test_live_board_validates_and_is_not_written`).
- `--state` must lie outside this repository and outside every directory that has a `.git`, and
  its directory must already exist (`test_cli StatePath.test_outside_every_checkout`).
- A new store is readable by its owner alone, and the umask is restored afterwards (`test_cli
  Command.test_a_new_store_is_its_owners_alone_and_the_umask_comes_back`). Keep the claim
  token private: anyone holding it can record events for that claim. Only `claim` prints it
  (`test_cli Command.test_only_claim_prints_the_token`).
- The module imports only standard modules that cannot start a process or open a socket. Its
  source names no call that runs code, writes a file or connects anywhere, except one
  `sqlite3.connect`, and it uses `os` for `umask` alone (`test_cli NoSideEffects`, three
  tests). This is a static check of names, not a sandbox. A call spelled some other way would
  pass it, and only a reviewer reading the file would catch that.
- Run as a program with `python3 -I`, it validates the live board (`test_cli
  AsAProgram.test_python_runs_it_on_the_live_board`).

### What each command prints

| Command | The fields of its JSON object |
|---|---|
| `validate` | `board`\*, the file read; `validated`, the number of tasks; `longest_chain` |
| `plan` | `mode`\*, always `advice`; `lanes`, with `limit`, `in_use` and `free`; the lists `held`, `planned`, `queued`, `awaiting_authorization` and `disagreements` |
| `claim` | `task`\*; `claimed`, always true; `token`; `note`\* |
| `event` | `task`\*; `state`, the claim's state after the event; `head`, its head after the event. For a replay both are those recorded then |
| `recover` | the list `claims`, after the parking when `--mark` is given; `warning`\* |
| `release` | `task`\*; `state`, always `released` |
| `status` | the lists `claims`, `disagreements` and `not_available`; `store`, with `claims_by_status`, `events_by_kind` and `failed_rounds`, which has `tests` and `review` for each task; `board`, with `lanes_in_use` and the numbers `ready`\*, `blocked`\*, `planned`\* and `awaiting_authorization`\* |
| `gate` | `advice`, `CANDIDATE_ONLY` or `BLOCKED`; the list `issues`; `warning` |

| List | The fields of an entry |
|---|---|
| `held` | `task`; `board_status`, null\* when the board has no such task; `allowed_paths`; `by`, which is `board` or `store` |
| `planned` | `task`, `title`, `allowed_paths`, `primary`, `reviewer` |
| `queued` | `task`, `reason` |
| `awaiting_authorization` | `task`, `status`, `blocker`, `allowed_paths` |
| `disagreements` | `task`; `store`, the claim's state; `board`, the task's status there, null when the board has no such task; `resolution` |
| `claims` | `task`, `owner`\*, `generation`, `head_sha`, `base_sha`, `status`, `failed_rounds`, `lease_until` in seconds since 1970, `allowed_paths`, `lease_expired` |
| `issues` | `line`, `issue` |

`failed_rounds` of a claim counts its epoch; the one under `store` counts every epoch (see "The
epoch rule"). `events_by_kind` counts the store's own entries too: `claimed`,
`recovery_required` and `released`. A star marks what no test reads.

## The board

`validate` refuses every board that `orchestration/check_board.py` refuses. Today's board
passes both. A corpus of 97 hand-written cases, each with the verdict of both programs written
down before the code, shows this, along with 120 seeded random edits of the real board
(`test_board AgreementWithCheckBoard`, four tests). The live board and a frozen copy taken at
`b8ce4aa` (SHA-256 `91aeeaa1...1ecc`) both pass, and the frozen copy has 33 tasks and a longest
chain of 21 (`test_board TheRealBoard`). The tasks it returns are the board's own objects,
unchanged (`TheRealBoard.test_returned_tasks_are_the_boards_own_and_unchanged`). Every
refusal is a `ValueError`. A refusal about one task names it
(`Limits.test_messages_name_the_task`); a refusal about the whole board, such as its
`schema_version`, names no task.

It refuses more than `check_board.py` does. Of the corpus, 49 cases are refused by the fast path
alone, and the test asserts that these and no others in the corpus split that way
(`AgreementWithCheckBoard.test_beyond_is_exactly_what_only_the_fast_path_refuses`). They are
examples, not every such board: the same defect in another task or field splits the same way.
The table gives each kind:

| Refused only by the fast path | Why |
|---|---|
| a key twice in one object | JSON keeps the last value silently; the fast path will not choose between two |
| `schema_version` missing, `2`, `true`, `1.0` or `NaN` | the fast path knows schema 1 and nothing else |
| `tasks` an empty object or an empty string | check_board.py iterates them as nothing; the fast path wants a list |
| an id that is a number, a fraction, `true`, empty or null; a finished task's id with a lone surrogate | paths, briefs and the store key on text ids; check_board.py reads an id as text only when it prints a startable task |
| `depends_on` an empty string, an object keyed by an id, or a string whose letters are ids | check_board.py iterates any of these; the fast path wants a list of ids |
| `allowed_paths` missing, empty, a string or an object | a task with no declared paths cannot be checked for overlap |
| an allowed path that is a number, a list, empty, absolute, `/`, climbs with `..` anywhere, holds `.`, an empty segment, two trailing slashes, a backslash, a control character (U+0000 to U+001F, DEL, or U+0080 to U+009F) or a lone surrogate | overlap is decided by comparing segments; each of these makes the comparison mean something other than it says (`Limits.test_every_control_character_is_refused_in_a_path`) |
| a primary that is null, a number or empty; a reviewer that is empty; a primary or reviewer with a lone surrogate | a brief names both, as text |
| a finished task with no title; a title that is a number, null or empty, on a startable task too; a finished task whose title has a lone surrogate | check_board.py prints a startable task's title whatever it is, and reads no finished task's title; the fast path wants every title as text |
| a chain of 257 tasks; a chain of 1100 listed root first | the fast path refuses chains longer than 256 (`Limits.test_chain_limit_at_below_and_above`); check_board.py fails with RecursionError only for long chains listed deepest first |

No case is refused by `check_board.py` and accepted by the fast path. Both the corpus and the
random edits check that. The walk over the dependencies ends on a cycle, and refuses it
(`Limits.test_the_walk_round_a_cycle_ends`). JSON nested 100000 deep is refused with a `ValueError`
(`Limits.test_deep_json_is_refused_with_a_value_error`).

The agreement holds under a UTF-8 locale. `check_board.py` fails when it prints a lone surrogate
in a candidate's id or title, and it does so through the encoding of standard output. Not
covered: other locales.

## Planning

`plan` is advice. It says which tasks may start now, and why each other `ready` task may not.

- Only tasks `board.json` marks `ready` are planned, and never one with a dependency that is
  not done or with a `blocker`. A blocker is any value but null: an empty string, `false` and
  `0` block too, and a task without the field has none. `check_board.py` never reads the field,
  so it accepts all of these, and so does `validate` (`test_plan WhatIsNeverPlanned`, three
  tests; four cases of the corpus in `test_board`).
- Tasks in `in_progress`, `independent_review`, `validation` and `awaiting_approval` hold a lane
  and their paths. `blocked`, `backlog`, `spec_required` and `done` hold neither (`test_plan
  Lanes.test_open_tasks_hold_lanes_and_paths`, `Lanes.test_three_open_tasks_leave_no_lane`).
- At most three lanes are in use, and fewer with `plan --slots` 1 or 2. Any other value is
  refused (`Lanes.test_fewer_slots`). It narrows that one plan: `claim` and `status` count with
  three lanes always.
- Ready tasks are taken in id order, whatever the order of the board. Each one is planned when
  a lane is free and its paths overlap nothing that holds a lane or was planned before it
  (`Lanes.test_three_at_most_in_id_order_whatever_the_board_order`). This is greedy. It does
  not search for the largest set of tasks that could run together. Ids are compared as text,
  character by character: `T10` comes before `T2`. The board's own ids are padded with zeros,
  so there it is the order of their numbers (`Lanes.test_ids_are_ordered_as_text`).
- A queued task has one reason, the first of these that applies: `board.json records a blocker`;
  `the store records two failed rounds: escalate`; `no free lane`; `allowed_paths overlap` and a
  task's id. An overlap names one task, the first in this order: the board's open tasks, then
  the claims, then the tasks planned before it, each in id order
  (`Lanes.test_one_reason_is_given_the_first_that_applies`,
  `Lanes.test_an_overlap_names_one_task_open_then_claimed_then_planned`). An open task with a
  claim is one holder and stands among the open tasks, whichever of its paths is met. Not
  covered: one met only through the paths its claim stored.
- Two paths overlap when one is the other or lies under it, compared by whole segments and
  case-sensitively: `docs/rfcs/` overlaps `docs/rfcs/0001.md` and not `docs/rfcs-old/`
  (`test_plan Overlap.test_by_whole_segments`).
- Every task whose dependencies are done but which `board.json` marks `backlog` or
  `spec_required` is listed as `awaiting_authorization`, with its `blocker` as `board.json` has
  it, null when there is none. Making it ready is the coordinator's decision, and a task with a
  blocker waits for that as well. It is listed so that the plan does not hide it: these are the
  tasks `check_board.py` prints, except those already `ready` (`WhatIsNeverPlanned`).
- On the board at `b8ce4aa` nothing is ready and VTX-026 holds one lane (`test_plan
  TheBoardAtTheBase`). If VTX-012, VTX-031 and VTX-033 were made ready, VTX-031 and VTX-033
  would be planned and VTX-012 queued: it comes first in id order, and its
  `docs/specification/` overlaps VTX-026's `docs/specification/language-v0.1.md`
  (`TheBoardAtTheBase.test_if_the_three_candidates_were_ready`). VTX-012 and VTX-031 also
  share `docs/rfcs/` (`TheBoardAtTheBase.test_vtx012_and_vtx031_share_docs_rfcs`).
- The invariants hold on the live board, whatever it says when the tests run, and on the live
  board with every candidate made ready (`test_plan AnyBoard`).

### How the board and the store fit

With `--state`, the store's claims are read too. Two rules fit together.

**`board.json` decides what may start.** Only a task it marks ready, without a blocker and
with its dependencies done, is planned or claimed. No claim makes a task startable, and a
blocked claim runs again only when `board.json` allows it (see "Recovery"). `event` reads no
`board.json` at all: the claim's token, head, state and lease decide whether it is accepted
(`test_cli Command.test_an_event_reads_no_board`).

**A live claim keeps what it was given.** Each claim stores the `allowed_paths` its task had on
the board it was claimed against. While the claim is active (not blocked, not released) and its
lease is live, it holds its lane and those paths, whatever any `board.json` says. Two processes
may read two different boards: an older one, a newer one, or one edited by hand. If a board no
longer marks the task ready or open, or gives it other paths, that is reported as a
disagreement to reconcile. It is not taken as proof that the worker stopped. Once the lease has
ended, `board.json` alone decides whether the claim still holds anything, as in the table.

**Which paths.** Where a claim holds paths, it holds both the ones it stored and the ones
`board.json` gives the task now, since the worker may be writing under either. For an open task
whose lease has ended they are the board's alone (`test_plan
TheStoreAndTheBoard.test_which_paths_a_claim_holds`).

This is shown three ways:
- across boards, one after another and on the plan (`test_store ReservationsAcrossSnapshots`,
  four tests);
- across two processes with two different boards whose tasks overlap: eight rounds, exactly one
  claim each (`test_store Race.test_two_processes_two_snapshots_never_both_claim`);
- on claims handed to `plan` (`test_plan
  TheStoreAndTheBoard.test_a_live_claim_holds_its_lane_and_paths_whatever_the_board_says`).

`plan` judges leases by `now`, the current time unless it is given. A lease has ended when `now`
equals `lease_until` (see "Recovery"). A claim handed to `plan` without `lease_until` is read as
one whose lease has ended.

| The store says | board.json says | Effect |
|---|---|---|
| an active claim, lease live | anything | the claim holds a lane and its stored paths with the board's; the task is not queued. If board.json marks the task done, backlog, spec_required or blocked, or has no such task, or gives it other paths: disagreement "board.json decides what starts; this live lease keeps its paths: reconcile, or let it end" |
| an active claim, lease live | an open status | as above, and the lane is counted once, by the board. A disagreement only if the paths differ |
| an active claim, lease ended | ready | the claim holds a lane and its stored paths with the board's; the task is not also queued |
| an active claim, lease ended | an open status | the task holds its lane once, by the board, with the board's paths |
| an active claim, lease ended | done | the claim holds nothing; no disagreement |
| an active claim, lease ended | backlog, spec_required, blocked, or no such task | the claim holds nothing, parked or not; disagreement: "board.json is right: the claim holds no lane and no path" |
| blocked | ready | queued with "the store records two failed rounds: escalate"; disagreement: "board.json is right about the status; the store advises escalation" |
| blocked | backlog, spec_required, an open status, or no such task | the claim holds nothing; the same disagreement |
| blocked | blocked or done | nothing; no disagreement |
| released | anything | nothing |

An active claim is one in any state but `blocked` and `released`; `needs_reconcile` is active.
The rows are `test_plan TheStoreAndTheBoard` (fourteen tests),
`ReservationsAcrossSnapshots.test_the_lease_s_end_frees_the_paths_unless_the_board_still_says_ready`
and `Recovery.test_a_parked_claim_holds_what_the_board_lets_it_once_its_lease_has_ended`.

## The store

The store is one SQLite file. Each change happens in one `BEGIN IMMEDIATE` transaction, and one
that fails half way is not kept (`test_store
Recovery.test_a_change_that_fails_half_way_is_not_kept`).

- A task may be claimed when it is ready and unblocked, has no claim that is active or blocked,
  one of the three lanes is free, and its paths overlap nothing that holds a lane. The claim
  returns a random token and stores the task's `allowed_paths` (`test_store Claims`, seven tests).
- A claim is judged against what is held, not against what `plan` would start first. The plan's
  id order is advice, and the coordinator chooses. So a task that `plan` queues only behind
  tasks it planned before it may be claimed, and one of those may then find its lane or its
  paths taken (`Claims.test_a_claim_is_judged_by_what_is_held_not_by_the_plan_s_order`).
- A claim on a task `board.json` marks done keeps its lane until its lease ends
  (`Claims.test_three_lanes_then_none_then_one_when_done_and_the_lease_ends`).
- Processes racing for the same file see each other's claims whole (`test_store Race`):
  - twelve rounds of two processes claiming one task give exactly one winner each;
  - four rounds of four processes claiming four tasks on an empty file give exactly three
    claims each;
  - eight rounds of two processes, each with its own board, give exactly one claim each.
- Events are append-only: triggers refuse UPDATE and DELETE on the events table. The triggers
  guard against accidents, not against the file's owner.
- The schema is version 1, and the file carries the application id `0x56545833` in its SQLite
  header. The program accepts an existing file only if the following are exactly its own: the
  version, the application id, and the text of every table, column, constraint and trigger. Any
  other file is refused and left byte for byte as it was. The one exception is an SQLite file in
  WAL mode whose writer left its log beside it: SQLite merges that log into the file when the
  program opens and closes it, and what the database holds stays the same (not covered). An
  empty file is not refused: one of 0 bytes, or an SQLite file of version 0 that holds nothing,
  becomes a new store. A file that was there before keeps its mode, so make no empty file by
  hand that others can read. Not covered: those two, and the mode they keep. What is refused:
  - a later version;
  - a file with other tables;
  - a version-1 file missing a trigger;
  - one with an extra table or index, or another application id;
  - one with an altered constraint;
  - a version-1 file with no tables;
  - a file that is not SQLite.

  (`test_store Schema`, eight tests.)
- Without an injected time, the time a change is judged by is read once `BEGIN IMMEDIATE`
  holds the lock, not before. A worker whose lease ends while it waits for the lock is refused,
  and its lease is not renewed
  (`TheClockIsReadUnderTheLock.test_a_lease_that_ends_while_the_worker_waits_is_not_renewed`).
  `claim`, `recover` and `release` read the clock the same way. Not covered: those three under
  contention.
- A restart loses nothing (`Recovery.test_restart_keeps_everything`).
- `status` reports claims, disagreements, counts by state and by event, failed rounds per task,
  and counts from the board. It lists what it cannot measure under `not_available` (`test_store
  Stats.test_rounds_per_task`, `test_cli Command.test_a_whole_round_through_the_command`).
  What it gives under `store` is read in one transaction, so it is the store at one moment
  (`Stats.test_the_counts_are_of_one_moment`), and reading it takes no write lock
  (`Stats.test_reading_the_counts_takes_no_write_lock`). The claims are read just before, in a
  transaction of their own, which does take the write lock for that moment, as opening the store
  does with every command. So a change between the two shows in the counts and not in the
  claims. Not covered.
- Not covered: two processes waiting on the lock for more than 10 seconds. The second is then
  refused with SQLite's "database is locked". Not covered either: a store on a network file
  system, where SQLite's locking cannot be trusted.

## Rounds

Every event names the claim's token, its current head and an idempotency key. A head, a base
and a next head are full SHAs: 40 characters from `0` to `9` and `a` to `f`, in lower case.
`claim` refuses any other `--head` or `--base` (`test_store Claims.test_arguments`), and `event`
any other `--head`. `--next-head` is needed with `new_revision`, is refused when it is the
current head, and is refused with every other event (`Rounds.test_order_of_events`). Not covered:
an event whose head is no full SHA, and a `new_revision` whose next head is missing or is none.

| Event | Accepted in | State after |
|---|---|---|
| `tests_started` | leased | testing |
| `tests_failed` | leased, testing | rework (blocked at the second failed round) |
| `tests_passed` | leased, testing | review |
| `review_changes_requested` | review, verification | rework (blocked at the second failed round) |
| `review_approved_reported` | review | verification; this records a report and approves nothing |
| `new_revision` with `--next-head` | any working state | testing, at the new head |
| `reconcile_required` | any working state | needs_reconcile |
| `renew` | any working state | unchanged |

- **The working states** are `leased`, `testing`, `rework`, `review` and `verification`.
  `needs_reconcile` is not one of them: a parked claim accepts no new event, and only a release
  takes it further (`Rounds.test_what_every_working_state_accepts_and_a_parked_claim_does_not`).
  `blocked` and `released` accept none either (`Rounds.test_blocked_accepts_nothing`,
  `Recovery.test_a_released_claim_s_token_is_refused_with_an_old_key_too`).
- Two failed rounds, of tests or of review in any mix, end the claim in `blocked`. Blocked
  accepts no event, and while the claim is blocked the task cannot be claimed again
  (`test_store Rounds`, nine tests). The coordinator escalates, as the plan says, and
  `board.json` decides what happens next: see "Recovery".
- A change has two reviews (`GOVERNANCE.md`): the reviewer agent's, then the other vendor's. The
  store does not tell them apart. A request for changes by either is
  `review_changes_requested`, and it is accepted after a reported approval too, so the second
  reviewer's counts as a failed round like the first's
  (`Rounds.test_a_second_review_may_request_changes_after_the_first_approved`).
- An event at an old head is refused as stale, so a new revision voids the report of
  approval made at the old one (`Rounds.test_approval_reported_is_not_a_merge_and_a_new_head_voids_it`).
- An idempotency key belongs to the whole store: once an event has used it, it is spent for
  every task and every later claim. The same key with the same event of the same claim is a
  replay. It returns the state recorded the first time and records nothing new. Any other use
  is refused: another event, another head or next head, another task, or a later claim of the
  same task, also when its event and head are the same. So name keys by the claim's generation,
  which `status` shows: `VTX-NNN:g1:r1:tests`, and `VTX-NNN:g2:r1:tests` for the next claim
  (`test_store Idempotency`, eight tests).
- A replay's answer is the state then, not the state now. It renews no lease. It is given as
  long as the claim is the task's latest and not released: after a new head, once the lease has
  ended, while the claim is parked, and once it is blocked. A worker that wants to know whether
  its claim still stands reads `status`
  (`Idempotency.test_a_replay_is_answered_with_the_state_recorded_then`,
  `Idempotency.test_a_replay_of_the_event_that_blocked_the_claim`). After a release there is no
  replay: see "Recovery".
- A refused event records nothing and uses up no key. The same key may be sent again, with the
  same event or another, and is judged then as if it were new
  (`Idempotency.test_a_refused_event_leaves_its_key_free`). So it is after a change that failed
  half way (`Recovery.test_a_change_that_fails_half_way_is_not_kept`).
- A key is text of 1 to 160 characters. It holds no space (U+0020) and no control character,
  which means what it means in a path: U+0000 to U+001F, DEL, and U+0080 to U+009F. A lone
  surrogate is refused too. Any other character beyond ASCII is taken, a no-break space
  included. A key that starts with `claim:`, `release:` or `recovery:` is reserved
  (`Idempotency.test_keys`,
  `Idempotency.test_a_key_holds_no_control_character_beyond_ascii_either`). Not covered: a lone
  surrogate in a key.

## Recovery

- A claim's lease lasts as many seconds as `claim --ttl` says, 600 without it. The option takes 1
  to 86400 and refuses any other value; it does not clamp it (`Claims.test_arguments`). Each
  accepted event renews the lease by the claim's own length, counted from the event;
  `reconcile_required` does too. An event cannot give another length
  (`Recovery.test_a_lease_is_renewed_by_every_event`).
- Leases are counted in whole seconds of the wall clock, rounded down, and a lease has ended at
  its `lease_until`: one of 10 seconds taken in second 1000 is live through second 1009
  (`Recovery.test_a_lease_is_counted_in_whole_seconds_and_has_ended_at_its_end`).
- Once a lease runs out, the worker's new events are refused; a replay is still answered (see
  "Rounds"). `recover --mark` parks each working claim whose lease has run out as
  `needs_reconcile`. Parked, it keeps its lane and paths while `board.json` marks the task
  `ready`. An open task holds its lane by the board. With any other status, or no such task, it
  holds nothing, as the table says. Nothing takes such a claim over: its task cannot be claimed
  until it is released (`Recovery.test_expired_claims_are_parked_and_never_taken_over`,
  `Recovery.test_a_parked_claim_holds_what_the_board_lets_it_once_its_lease_has_ended`,
  `test_plan TheStoreAndTheBoard.test_a_parked_claim_still_holds`).
- `recover` and `status` report `lease_expired` for active claims, parked ones included. For a
  blocked or released claim it is always false, since its lease decides nothing
  (`Recovery.test_only_an_active_claim_reports_its_lease_run_out`).
- **A release ends the claim.** Its token is refused from then on, whether or not the task has
  been claimed again, and with a key it had already used too. A replay would tell a worker
  whose claim is over that it still stands
  (`Recovery.test_a_released_claim_s_token_is_refused_with_an_old_key_too`).
- `release --reason` ends a claim in two cases, and in no other state
  (`ReleaseFromBlocked.test_only_blocked_or_parked_claims_are_released`):
  - from `needs_reconcile`, after the coordinator has looked at the worktree and at GitHub.
    The task can then be claimed again, under a new token, with its failed rounds kept, and
    the old token is refused (`Recovery.test_release_then_a_new_claim_and_the_stale_worker_is_refused`,
    `Recovery.test_parking_by_hand`, `ReleaseFromBlocked.test_a_parked_claim_keeps_its_failed_round`).
    A lease running out says nothing about the work, so it does not wipe a failed round.
  - from `blocked`, only while `board.json` marks the task `ready` or `in_progress`. Any other
    status, or no such task, refuses it, and the claim stays blocked. So `board.json`, not the
    store, decides whether a blocked task runs again
    (`ReleaseFromBlocked.test_refused_while_the_board_says_otherwise`). The release is recorded
    with its reason (`ReleaseFromBlocked.test_released_while_the_board_marks_it_ready_or_in_progress`,
    `test_cli Command.test_release_from_blocked_follows_the_board`).
- **The epoch rule.** A task's failed rounds count within an epoch. A release from `blocked`
  ends the epoch: the claim's count of failed rounds goes back to 0, and a new claim has two
  rounds again before it is blocked. The old epoch's rounds are not erased. The events keep
  every failed round, with the release and its reason, and `status` counts them all.
  A lease that ran out ends no epoch: a release from `needs_reconcile` keeps the count
  (`ReleaseFromBlocked.test_a_new_claim_after_it_has_two_rounds_again`,
  `ReleaseFromBlocked.test_released_while_the_board_marks_it_ready_or_in_progress`,
  `ReleaseFromBlocked.test_a_parked_claim_keeps_its_failed_round`).
- The reason is required: text of 1 to 120 characters, not only white space, tabs and line
  breaks included. It is counted in characters, not bytes, spaces at its ends included, and kept
  as given; a worker's name follows the same rule (`ReleaseFromBlocked.test_a_reason_is_required`,
  `ReleaseFromBlocked.test_a_reason_is_counted_in_characters_and_kept_as_given`). The command
  reads `board.json` for every release, so a board the fast path refuses refuses a release too
  (`test_cli Command.test_a_board_the_fast_path_refuses_refuses_a_release`).
- Leases follow the wall clock. Not covered: a clock that jumps.

## The merge gate

`gate --evidence FILE` checks the nine lines of the vertex-merge gate against a JSON file the
caller writes. It prints `CANDIDATE_ONLY` (exit 0) or `BLOCKED` (exit 2), with each issue
numbered by its line. That is advice about the evidence given. vertex-merge still checks every
line against GitHub, and this program reads nothing from GitHub (`test_gate TheGate`,
nineteen tests; `test_cli Command.test_gate_command`).

The lines are vertex-merge's as they stand since pull request #90, and vertex-merge is Claude's
gate. So the merger is Claude, and Claude's own review never counts on line 9. Not covered: a
merge by ChatGPT, which goes by `GOVERNANCE.md` and not by that skill. Not covered either:
`GOVERNANCE.md`'s rule that a foundational change needs both vendors' approval even where the
owner reviewed it; line 6 asks for the record and the guardian's report, as the skill does.

**The trust boundary.** The program knows only what the evidence says, and checks nothing
against GitHub or git. `CANDIDATE_ONLY` says the evidence, as given, meets the nine lines. It
is not evidence that the real gate passed. In particular:
- it cannot see what a pull request changed. `changed_files` is the complete list, with both
  names of a renamed file, as `git diff --no-renames --name-only <merge base> <head>` gives it.
  Without `--no-renames` git names only the new file, and a rule of line 6 or 8 for the old
  one is passed over. `after_review.changed_files` is the same list from the verdict's SHA to
  the head;
- it cannot know which jobs CI defines. The caller must hand the full inventory, read from
  GitHub for that head, in `checks.expected`;
- it cannot see which board object a later commit changed. The caller must say so in
  `after_review.board_objects_changed`;
- it cannot see who wrote the change, or which parts. The caller names every author in
  `authors`, and says in `chatgpt_parts_approved` that the pull request names the exact parts
  ChatGPT supplied and that a reviewer agent that wrote none of them approved them in a posted
  verdict;
- it cannot read a review. The caller hands every formal review GitHub lists, oldest first, in
  `formal_reviews`, comments included or not. `login` is the one GitHub's REST API gives
  (`gh api --paginate repos/<owner>/<repository>/pulls/<n>/reviews`), as
  `vertex-chatgpt-bot[bot]`; `gh pr view --json reviews` leaves out `[bot]`. `reviewed_sha` is
  the SHA the review's body names, never GitHub's `commit_id`, which GitHub moves to a later
  head;
- it cannot ask the owner. `confirmed_with_owner` and `owner_approval_recorded` are the caller's
  word that the owner confirmed the review, and that the approval is recorded where
  `GOVERNANCE.md` says.

A caller that hands an incomplete inventory, a wrong list of objects, a wrong author or a
shortened list of files or reviews gets advice that means nothing. Before the tool is wired into
the harness, evidence must be bound to the task, the exact diff, the full check inventory and
the base combination, read fresh. That is the integration PR's business.

```json
{"head_sha": "<40 hex>", "task": "VTX-033", "changed_files": ["orchestration/fastpath.py"],
 "authors": ["claude", "chatgpt"], "chatgpt_parts_approved": true,
 "formal_reviews": [{"login": "vertex-chatgpt-bot[bot]", "state": "APPROVED",
                     "reviewed_sha": "<head>", "covers_whole_change": true}],
 "review": {"agent": "vertex-reviewer", "verdict": "APPROVED", "sha": "<40 hex>", "posted": true,
            "wrote_any_of_change": false, "continued_from_author_context": false},
 "after_review": {"changed_files": ["orchestration/tasks/board.json",
                                    "docs/handoffs/VTX-033-fastpath.md"],
                  "board_objects_changed": ["VTX-033"],
                  "confirmed_by_same_reviewer_for": "<head>", "confirmation_posted": true},
 "checks": {"sha": "<head>", "expected": ["checks"], "jobs": [{"name": "checks", "bucket": "pass"}]},
 "findings": {"open_p0_p1": 0, "open_blocking_p2": 0, "without_disposition": 0},
 "decisions": {"owner_reserved": false, "rfc_or_adr": true, "guardian_report": true,
               "owner_approved_sha": null, "owner_approval_recorded": false},
 "base": {"merges_into_main_without_conflict": true, "ci_ran_on_that_combination": true},
 "code": {"is_code": true, "expected_results_written_first": true,
          "mutation_survivors_argued": true, "second_computation": false,
          "no_second_computation_reason": "..."}}
```

| Line | Holds when |
|---|---|
| 1 | the agent is `vertex-reviewer`, the verdict is APPROVED or APPROVED WITH NONBLOCKING SUGGESTIONS, and it is posted |
| 2 | the reviewer wrote none of the change and was not continued from an author's context |
| 3 | the verdict's SHA is the head; or later commits change nothing but the task's own board object and its own handoff, and the same reviewer confirmed the head in a posted comment. `after_review` and `task` are needed only then. Its own handoff is a file `docs/handoffs/<task>-*.md`. If `board.json` changed, `board_objects_changed` must be exactly `[<task>]`. It is not read when `board.json` did not change. An empty list of later files does not hold. Another task's object or handoff, a name that only begins like the task's, a subdirectory or another extension does not hold (`TheGate.test_a_reviewer_sha_and_a_head_that_differ_by_board_and_handoff_only`) |
| 4 | `checks.sha` is the head. `checks.expected` names every job CI defines, each once. Every one of them is reported, each job reported is one of them, and each is in bucket `pass`. A skipped job does not pass, and a defined job not reported is not a pass. An empty inventory, no job at all, and a job reported twice, though it passed both times, block too (`TheGate.test_one_job_that_does_not_count`, `TheGate.test_each_line`) |
| 5 | all three counts are the integer 0 |
| 6 | a change under `docs/specification/`, `docs/decisions/` or `docs/architecture/` has its RFC or ADR and a guardian's report; a change the caller marks owner-reserved, or one touching `GOVERNANCE.md`, `AGENTS.md`, `CODE_REVIEW.md`, `PILLARS.md`, `LICENSE`, `CLAUDE.md`, the `SKILL.md` of vertex-merge or vertex-review or the vertex-reviewer agent, or one with `outsider` among its `authors`, has the owner's approval of exactly this head: `owner_approved_sha` is the head and `owner_approval_recorded` is true. A rule about review or merging in another file (`orchestration/PLAYBOOK.md`, `.claude/README.md`, the command guard, any other file of those two skills) is the caller's to mark (`TheGate.test_the_owners_approval_is_of_this_head_and_recorded`, `TheGate.test_an_outsiders_change_is_the_owners_to_accept`) |
| 7 | the branch merges into today's `main` without conflict and CI ran on that combination |
| 8 | for code, the handoff says which expected results came first, argues its mutation survivors, and has a second computation or the reason there is none; a change counts as code if any file lies outside `docs/`, is not Markdown, and is neither `LICENSE` nor `board.json`, whatever `is_code` says. `is_code` must be true or false, and true makes documents alone count as code. `second_computation` counts only when it is true; anything else needs the reason, and white space is none (`TheGate.test_code_follows_the_changed_files`, `TheGate.test_each_line`; not covered: a `second_computation` that is neither true nor false) |
| 9 | someone who may approve the change approved it whole, at the head, in their latest formal review, and no latest review by either vendor, the owner or a reviewer the owner brought in requests changes. See below |

**Line 9.** `authors` names who wrote the change: `claude`, `chatgpt`, `owner` or `outsider`,
each at most once, at least one. A reviewer's latest review is the last one in the list that is
neither a comment nor pending; a dismissed one approves nothing and blocks nothing. It counts as
the approval when its state is `APPROVED`, `reviewed_sha` is the head, `covers_whole_change` is
true, and it is by one of these (`TheGate.test_an_approval_that_counts`,
`TheGate.test_an_approval_that_does_not_count`):
- `vertex-chatgpt-bot[bot]`, when ChatGPT wrote none of the change. When it wrote parts of a
  change that others wrote too, its review counts only with `chatgpt_parts_approved`. It never
  counts on a change that is ChatGPT's alone
  (`TheGate.test_a_change_with_parts_by_both_vendors`);
- `CDierolf`, confirmed with the owner, unless the owner is among the authors;
- a reviewer from neither vendor with `brought_in_by_owner`, confirmed with the owner, and
  `wrote_any_of_change` false.

A standing request for changes blocks beside any approval
(`TheGate.test_a_standing_request_for_changes_blocks_beside_an_approval`). A review by anyone
else neither approves nor blocks.

A login that is `vertex-chatgpt-bot[bot]`, `vertex-claude-bot[bot]` or `CDierolf` but for `[bot]`
or for upper and lower case is not anyone else's. It is malformed evidence, whatever the state
of that review: line 9 blocks, with one issue for each such login, which names it, and no other
issue of that line (`TheGate.test_a_known_login_in_another_spelling_is_malformed`,
`TheGate.test_a_login_in_another_spelling_is_named_before_malformed_authors`). Any other
login is a stranger's, however much it looks like one of the three.

Unlike line 3, line 9 makes no exception for later commits that change only the board and the
handoff: the approval names the head as it is now.

Three things are looked at first, in this order, and the first that is wrong is the only issue
given: evidence that is not an object gets line 0, a head that is not a full SHA gets line 3,
and a list of changed files that is missing, empty or holds an invalid path gets line 0
(`TheGate.test_malformed_evidence_is_blocked` shows that each is blocked; not covered: by which
line). A field that a line needs blocks that line if it is missing or of the wrong type
(`TheGate.test_each_line`, `TheGate.test_whole_sections_missing`,
`TheGate.test_line_9_malformed`).

## Limits

- Paths are compared as written. This makes them a lexical lock and not a sandbox: a symlink
  or a different spelling of the same file escapes it. Not covered: symlinks.
- The program trusts its own source and the board it reads. Run it from `main`, never from an
  unreviewed branch.
- Head and base SHAs are not compared with the board's `base_sha`, which the board records
  abbreviated.
- It records no tokens, no time a task spent waiting for an agent, and nothing from GitHub.
  `status` says so under `not_available`.

## Its tests

```sh
TMPDIR=<a scratch directory> VERTEX_SECONDS=300 orchestration/capped \
  python3 -I -B -m unittest discover -s orchestration/tests
```

`orchestration/tests/board-b8ce4aa.json` is the board at `b8ce4aa`, frozen so that the
hand-written plans keep their meaning as the live board moves. The tests compare their
behaviour with `check_board.py`'s by running a copy of it beside each case's board. Every
SQLite file and temporary directory goes under `TMPDIR`.
