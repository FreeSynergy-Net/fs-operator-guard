# Plan: the guard moves onto the core door (fs-core-door-guard)

Status: PLAN ONLY, no code until Advisor1 and Advisor2 have read it (order of Strategy, 27.12.2026). AI-written (Claude Sonnet 5.5, C4).
Facts read: `fs-core-door-guard` on the door chain head `c1/door-time030` (ac68cc7f): `Guard` (positive bases, AND/OR/k-of-n, no NOT), `GuardRegistry`, `Evaluator` -> `Passed`, `Chain` (the door's own step, then `ModuleOperators` that only tighten, see only `RequestFacts` = target + `ActingKind`, answer `Yes` or anything else = refused). This repo today (heads `unreviewed/c4-guard-read` 54132eb, `unreviewed/c4-actors-rename` d8c05c0): crate `fs-guard` = engine (`Gate::check` Allow/Ask/Refuse, risk table, secret-name rule, marks, destinations), state document (releases, invitations, consent book, questions, stop) and a Turso repository; plus `fs-module-guard-read` (read side of the module contract). It depends on `fs-kernel-types`, `fs-objects`, `fs-kernel-interfaces` only; nothing of `fs-core-*`.

## The cut (what goes where)
1. DECISION shape (pure): the risk table per capability, `can_be_released`, the secret-name rule, "nothing without a release", "a read of a marked object asks every time" become guards and a module operator of the door. The door already owns: allow-lists only, three values, refuse wins, one equal refusal to the caller. The guard module stops being a second decider.
2. STATE (the person's records): releases, invitations, the consent book, open questions, the stop latch and the activity log STAY in this module (fs-module-guard) as its state document. The door reads them only through the module operator's read-only facts.
3. HUMAN steps (invite, release, revoke, decide a question, stop, reopen) stay module verbs behind the door's human-only seat rule; the signed device proof stays (it is the person's proof, not a door matter).

## Steps (each its own head, rows asked per step)
1. READ: map every public item of `fs-guard` (api, engine, risk, secret_name, sensitivity, table, state, repo) to one of: door guard / module operator / module state / deleted. Output: a table in this file. No code.
2. ASK the door owner (C1) three things in one message (see Questions): the `Ask` verdict, the facts a release lookup needs, the operator's access to a module's own state.
3. NEW pure crate `fs-module-guard-rules` (in this repo): the risk table, secret-name and release rules as DATA + pure functions with the door's `Truth` as answer; no repository, no clock, no Turso. Rows with mutants (a rule removed -> a row goes red).
4. MODULE OPERATOR `GuardOperator` (implements the door's module-operator trait for the words and kinds this module owns): reads the state document through a read-only port, answers `Yes` or refuses; define-once: the table the operator enforces is the table `declared()` of `fs-module-guard-read` prints.
5. STATE crate keeps `fs-guard`'s state/consent/stop/log/repository, renamed `fs-operators-guard-actors` as already prepared on `c4-actors-rename` (no logic change there); `Gate`/`CallCheck` and `GuardEngine::check*` are DELETED when the door calls the operator (no wrapper, no old path kept).
6. CONSUMERS in the SAME wave (no shim): every caller of `Gate::check`/`check_object` (message module, tool layers) is moved to the door call; list made in step 1 from a grep of the workspace and the registry index; each consumer's change goes through its own controller.
7. TESTS: the existing decision rows (decisions, refusal_reasons, no_release_reads, secret_names, stop races) move with their rule; the door's chain row "operator can only tighten" is shown with a guard operator that tries to loosen (must stay refused).
8. Gates per head: fmt, pedantic clippy, rules script, win-check, tests of the touched crate; pins last (pin round).

## Questions (for Advisor1 and Advisor2)
1. `Ask`: the guard today answers Allow, Ask or Refuse; the door's operator answers only Yes or refuse. Does an `Ask` become a refusal with a coded reason that the module turns into a question for the person (my lean), or does the door get a fourth answer? (A fourth answer widens the door: I lean no.)
2. `RequestFacts` has only target and `ActingKind`; a release is per participant, class AND program, and a mark lookup needs the object. Do these facts get widened (door change, C1), or does the operator read program/object from the target (my lean, if `Target` carries them)?
3. May the operator read this module's own state through a port, or must the state be pushed to the door as a bound guard at one revision (the registry model)? Pushing makes a release take effect only at the next revision: is that acceptable for the brake and the stop (they must act at once)?
4. The stop and the brake must never wait on the door's time bound (1 ms to 2 s): do they stay a module-side latch that the operator reads, so a slow state read refuses (fail shut)?
5. Order: this plan waits for the door chain to land (C1) and the registry 0.3.0; may steps 1 to 3 start before that as local work only?

## Step 1: mapping of `fs-guard` (from the file list of `c4-guard-read`; file-level, to be refined by reading each file at step 3/4)
Joint answer of A1+A2 (27.12.): DESIGN YES. M1 Ask = refusal with a code, the question for the person is made from the audit event. M2 a release per participant, class and program is a DOOR GUARD over ActorFacts (a module operator judges only its own module's words and kinds). M3 a revoke raises revision and epoch BEFORE it answers ok; a failed raise leaves the release refused. M4 the stop is a door-level guard at the front of the chain (door change, asked of C1). K2 the step-3 rules are a DATA file with the typed TOML reader (format key first, deny_unknown_fields) plus pure functions. K3 three rows: an operator that tries to loosen stays refused; a revoke is refused on the very next call after its ok; a stop raised while a call is in the chain refuses that call. K1 new crate names need S and the user before any release.

| Part of `fs-guard` | Goes to |
|---|---|
| `risk.rs`, `table.rs` (risk table, capability rule), `secret_name.rs`, `sensitivity.rs`/`no_marks.rs` (marks), `engine/sensitive.rs`, `engine/decide.rs` rule parts, `program.rs` | RULES: data file + pure functions (new pure crate, step 3), used by door guards; no repository |
| `api.rs` (`Gate`, `Guard`), `engine/gate.rs`, `engine/core.rs` check paths | DELETED when the door calls the guards (no wrapper); `Guard` (the person's device side) becomes module verbs |
| `state/releases.rs`, `state/standing.rs` (release lookup) | pushed to the door as bound guards at a revision (M2, M3); the record itself stays module state |
| `state/*` (doc, admin, calls, decide, proof, stage), `consent.rs`, `consent_book.rs`, `engine/questions.rs`, `engine/admin.rs`, `engine/marker.rs`, `log.rs` | STAY: module state (invitations, releases, consent, questions, activity log); the question is made from the audit event (M1) |
| `engine/stop*.rs`, `permission.rs` (`StopPermission`) | the latch effect moves to a door-level stop guard (M4, C1); the person's stop verb, its proof and the record stay module |
| `device.rs`, `enrol.rs`, `signed.rs`, `arguments.rs`, `digest.rs`, `identity.rs` (signed device proof) | STAY (the person's proof, not a door matter); check against the door's signing port (`fs-core-door-signing`) before step 5 |
| `destination.rs`, `no_destinations.rs`, `engine/destination.rs`, `engine/lookup_once.rs` | STAY (where the question text goes), unless step 4 shows the door's audit event carries it |
| `repo/*` (Turso repository, `STATE_ID`) | STAY (module state storage) |
| `error.rs`, `model.rs`, `words.rs` | split by owner of each item at step 4; coded refusals follow the door's `GuardProblem` codes |
| `fs-module-guard-read` (read side of the module contract) | STAYS; `declared()` and the door rules read the same table (define once) |
Consumers (step 6): to list by grep of the workspace and the registry index at that step (callers of `Gate::check`, `check_object`, `admit_message`); NOT done yet.

## Door facts from C1 (27.12., door head d44ee6f6, read in `c1/door-v2`) and what they change
1. The door takes no pushed guards: the MODULE is the registry, it implements `GuardRegistry` (revision, bound_count, digest, guards; `fs-core-door-guard/src/registry.rs`), read at ONE revision per step. So M3 "raise the revision before answering ok" means: my registry already answers with the new revision (the digest comes from the bound rows at every read). Build only against `GuardRegistry` until C1 reports.
2. `PositiveRef` (base.rs) is Human, MemberOf(GroupName), ActiveMemberOf(GroupName) or Listed(Vec<ActorId>): NO program or class field. `ActorFacts` has `actor()`, `origin_acting()`, `is_run()`, `holds(rev, &PositiveRef)`. A release per participant, class AND program must therefore be written as `Listed(...)`/group references (one bound guard per program and class) or as a module operator (own words only, tighten only). M2 of the joint answer ("a door guard over ActorFacts") needs the advisors' decision on this: OPEN QUESTION to A1+A2.
3. Marks and the object id come only from `Target::object(cap, kind, id, marks)`; `Target::capability(cap, kind)` has none.
4. M4: today only `Switches::stop_ai` (`fs-core-door-session/src/switches.rs`) exists: live, closes AI seats only, no epoch. An all-actor stop at the FRONT of the chain (fs-core-door-guard chain.rs, before the Evaluator) is a new door change, security class (rows A1, A2, A3), accepted by C1 as a card, head after the OS wave. The epoch raise is `EpochRaiser::raise` (door wiring, `Minter::raise_epoch`); there is no module-facing call, C1 asks A1+A2 whether a narrow raise port beside `MarkSource` or the human-only command is the way.

## Decisions of A1 on C1's facts (27.12., message to C4)
1. M3: the module is the `GuardRegistry`; a revoke answers ok only after BOTH succeed: the registry answers with the new revision, then the revoke verb calls the narrow `EpochRequest` port (proposed by A1 to C1).
2. M2 = option (a): one bound guard per (program, class) with `Listed(participants)`, rebuilt at each release or revoke under a new revision. An empty `Listed` means nobody; `Listed` gets a size ceiling (door change to confirm with C1).
3. Epoch: a narrow, tighten-only `EpochRequest` port of the door: no argument, the door signs with its own `EpochRaiser`; only this module's human-only verbs (revoke, stop) call it, at a bounded rate. The stop state is a read-only `StopSource` that only the human-only verbs write; the stop guard is the door's, at the front of the chain (M4).
Consequence for the steps: step 4 is not a `GuardOperator` for releases but a `GuardRegistry` implementation (release guards rebuilt per revision) plus the `StopSource`; the operator remains only for this module's own words.

## Later facts (27.12.)
1. K3 addition (A1+A2): the rate bound of `EpochRequest` never drops or delays a STOP; a revoke over the rate is folded into the next raise, never lost, and the release reads refused until that raise is done. Rows: N revokes in a burst are all refused on the next call; a stop during a rate-limited burst still raises at once.
2. C1 door head d0c87acd (c1/door-time030, `fs-core-door-guard/src/stop.rs`): this module implements `trait StopSource: Send + Sync { fn reading(&self) -> Result<StopReading, StopUnreadable>; }`, `StopReading { state: StopState, age: Duration }` (age on my own clock), `StopState::{Open, Stopped(StopScope)}`, `StopScope::{All, Seats}`. The door refuses when the read fails or the age is over its ceiling; only the reopen word of a person acting alone passes while stopped. `EpochRequest`, the fold of `Switches::stop_ai`, the break-glass reopen file are door cards, not built.
3. Step 3 done as local code on branch `unreviewed/c4-guard-rules2` (base `c4-actors-rename`, because `c4-guard-read` needs kernel 0.8.7, not indexed): crate `fs-module-guard-rules`.
