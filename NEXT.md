# Next: from 0.1 to production

The design and milestones are in Compass's `work/2026-10-18-agentbolt/PLAN.md` (v4). 0.1 was M0 plus most of M1.
The current 0.2 source includes M2–M7 and the later UX work. This list tracks what remains before production readiness.

**Current review build, `612a19a`.** Windows uninstall now reclaims only executables parked by
the same channel. An isolated install with an open MCP client parked its executable and a later
uninstall reclaimed it. The packaged daemon woke the intended completed Codex chat, and Antigravity
CLI recovered an answer after resuming by conversation ID. Windows and Linux checks passed.
The current binaries still need their own uninterrupted 72 hours. [Package and release checks](docs/PACKAGE-612a19a.json).

On Windows, the original 0.1 installer and two 0.1 MCP clients upgraded to this package on a
throwaway channel. The installer stopped safely with the old Desk open. After the Desk closed,
both clients stayed connected, a held question moved into the Inbox exactly once and an existing
answer retained its choice, note and timestamp. An old client retrieved the new Desk's answer.
The registered notification URL revealed the existing Desk in 398 ms on the first activation and
about 20–26 ms on repeats. The slowest of five process-cold starts took 574 ms, with its Inbox ready in
624 ms. All ten direct warm reopens showed the window within 24 ms. A real popup, its sound and
its button still need observation on this build. [Windows evidence](docs/PACKAGE-612a19a.json).

Nine tray clicks showed the resident Desk in 19–42 ms, with each fresh Inbox row visible within
268 ms. Double-clicking the installed shortcut in File Explorer took 105–155 ms to show the window
and at most 406 ms to show the row. All twelve clicks focused the original Desk. A programmatic
shortcut launch took up to 839 ms. In one 672 ms activation, Windows created the launcher at 642 ms.
On a separate first launch from a background caller, the Desk became visible without focus and the
new Inbox row was still absent after six seconds. On a repeat run the new row appeared within 22 ms
of the observer detecting focus. [Installed launch checks](docs/PACKAGE-612a19a.json).

The packaged Sessions page identified a live Codex CLI turn and moved it to collapsed history after exit.
Searching for a word unique to its saved answer found the original thread ID. With Windows animations
enabled, the running card’s background animated and the same card stayed still in expanded history. With reduced motion
enabled, the running card stayed still and retained its **Running** label.
[Session checks](docs/SESSIONS.md#windows-observations-on-the-release-candidate).

In the packaged Inbox, NVDA 2026.3.2 reported the selected question as pressed and the other as
not pressed. It identified the recommended choice, the alternative and the dismissal action.
One agent received the alternative. The other received **Not needed** with no choice attached.
The hidden desktop had no audio output device, so listening quality remains open.
[Screen-reader evidence](docs/PACKAGE-612a19a.json).

The daemon now requests `codex queue --resume` for owners with wake enabled when the installed CLI
recognizes the option. The permission check runs after capability detection and before sending the
answer. With `1a90dbc` and Codex 0.172.0, enabling wake in the packaged Desk and answering a completed
chat started its next turn with the original project directory, sandbox and approval policy. It
retrieved the exact reply. An idle chat held by another app server picked up its message by the
11.5-second observation. CLI 0.160.0 uses the plain queue fallback. Queue acceptance leaves the answer available for
checkpoint reads. [Host observations](docs/LIVE-CLIENT-CHECKS.md#opt-in-codex-wake-on-01720) · [Earlier package](docs/PACKAGE-1a90dbc.json).

**2 December 2026 — Codex chat recovery.** On `f707dcc`, a fresh Codex CLI process resumed the
older of two synthetic chats and retrieved the exact saved Desk reply. The other chat's checkpoint was
empty. On the `1a90dbc` binaries, **Copy resume command** from the original Inbox question
put that chat's exact resume command on the Windows clipboard. The interactive CLI displayed the
original transcript and Desk answer when launched with the copied arguments. The installed Codex
desktop app also displayed the intended conversation in two separate profiles when launched with its
registered protocol arguments. [Desktop observations](docs/LIVE-CLIENT-CHECKS.md#codex-desktop-protocol-destination).
The remaining navigation check is the visible destination after clicking **Open chat** in the Desk for Codex Desktop
and Claude Desktop. [Codex setup and observations](docs/LIVE-CLIENT-CHECKS.md#packaged-codex-cli-checks-2-december-2026).

Antigravity App 2.35.1 and IDE 2.8.0 each discovered all 12 tools from the global entry on
`612a19a`. A CLI chat registered through both global and project-only entries. The graphical IDE's
project-only entry, asks from either graphical client and the visible Desk resume destination
remain unverified. [Antigravity setup and host checks](docs/ANTIGRAVITY.md#verified-on-windows).

**2 December 2026 — phone reply recovery.** A private ntfy service replayed two taps made in the same
second while the PC daemon was offline. The packaged Desk recorded one answer for an open question
and rejected a withdrawn question. The updated polling code retained the latest checkpoint in both
cases. The positive runs used a disposable daemon with a private test CA. A physical phone, a publicly
trusted deployment and an uninterrupted run on the new binaries remain open.
In Android 14 emulator checks, a tap on a non-default option saved one answer for an open question.
After withdrawal, a tap saved zero answers. The native phone app displayed both acknowledgements.
[Phone validation and limits](docs/PHONE-REPLIES.md#android-notification-actions).

On the `9c7818b` Windows package, an immediate reinstall found a running Desk before its control
pipe was available and stopped before replacing files. The installer now waits up to three seconds
for that exact process to accept a connection or exit. Preparation still has to save any drafts
before the upgrade can proceed. On the same package the first process-cold window took 486 ms and
the next four took 241–246 ms. All five inboxes appeared within 510 ms. The cold window target is
300 ms. The warm fallback reopened the window in 13–17 ms in all five trials, with inboxes ready
within 62 ms. The same Desk and daemon binaries ship in `f707dcc`. That package passed three immediate
reinstalls and the expanded upgrade, rollback, draft preservation, crash recovery and uninstall checks.
[Package hashes and measurements](docs/PACKAGE-f707dcc.json).

**2 December 2026 — isolated release validation resumed.** The dependency-updated packages are
`f7f28d7`. Live Antigravity reply and CLI resume, Claude's full wait, Board recovery, installer,
idle CPU and startup checks passed. This build needs its own 72-hour observation.
[Updated candidate evidence](docs/CANDIDATE-f7f28d7.json).

The review archives from `8aa88f3` include the toolchain file linked in the README. All four
executables match the tested `f7f28d7` binaries. Each binary ZIP passed an offline check of 97
relative documentation links. The packaged plugin passed all 18 plugin-enabled runs across
six cases on Claude Code 2.1.334. The refreshed plugin ZIP differs only in its README's pinned
documentation URLs and passed strict validation with an optional icon warning.
[Package contents and hashes](docs/PACKAGE-8aa88f3.json).

Interactive Claude Code moved a waiting Desk call to a background task after 120.1 seconds. The native
Desk answered at about 153 seconds and the same chat reported the exact choice from the task notification.
[Live client checks](docs/LIVE-CLIENT-CHECKS.md).

The packaged Windows working-copy checks passed on three disposable repositories. Both PR and
merge checks flagged the edited file, cleared an unrelated file, and returned unknown for an
NTFS junction and a directory with denied listing permission. Live repository rollout is still open.

The earlier December package is `1ce409b`. The normal Windows installation is on the Antigravity integration commit `cf4e258`.
The later code changes resolve lint findings in icon generation and search. The October pause and
earlier runs below are historical. [December candidate evidence and archive hashes](docs/CANDIDATE-1ce409b.json).

- Windows workspace and Linux CLI/core/IPC/daemon tests, Clippy, target license checks and generated
  notices passed. Both packaged CLIs exposed all 12 tools on both supported MCP revisions. The plugin
  passed strict host validation. Package manifest schemas and Windows Package Manager validation passed.
- On a separate Windows desktop the packaged installer preserved drafts and live MCP connections,
  recovered a crashed daemon in 2.0 seconds, rolled back a failed copy and retained schema 13 data
  through migration to 15. Isolated uninstall and historical-task migration passed.
- All five cold opens and five warm opens met the latency targets. During a ten-minute idle sample the
  hidden Desk, daemon and supervisor averaged 0.32% of one CPU core combined.
- The scheduled 72-hour check started on 2 December at 12:40 UTC. Check the original process identities
  and event chain through **5 December 12:41 UTC** before recording a pass.
- A separate RustSec advisory scan flagged the locked dependency graph on both release targets.
  This blocks shipping `1ce409b`. The local archives preserve the tested code. Any updated binaries
  need their own package, test and 72-hour evidence.
- The dependency update passes Windows workspace and Linux CLI advisory and license checks.
  It also preserves local Antigravity timestamp handling across daylight-saving transitions and
  Unix executable permissions in archives written on Windows. The wider Linux desktop workspace
  still reports maintenance advisories for `zbus_names`, `zvariant` and `zvariant_derive`.
- Antigravity CLI asked a synthetic question. The Desk submitted Test B, and the same CLI conversation
  resumed and retrieved Test B using a dedicated owner. Claude Code completed a ten-minute unanswered
  wait on another channel. The packaged Desk also reopened the exact Claude Code chat in Windows
  Terminal. The resumed process used the registered project path, including spaces and an accented
  character. Its visible transcript contained the original fixture marker. Exact Claude Desktop
  and Codex navigation, Antigravity Sessions-to-Terminal handoff, normal notification behavior,
  real remote/phone deployments and adoption evidence remain open.

**Public intermediate source snapshot (2026-10-23):** Artem requested publication on the public
`skulitom/Agentbolt` repository under MIT, with the gaps stated in the [README](README.md).
This authorizes source publication only; no binary release is tagged or published by this step.
Testing paused at his request in October. He resumed isolated release validation in December.

**October test pause.** On 19 October Artem stopped testing. The normal-desktop fixture and the
`0229139` reliability fixture were uninstalled and purged, and the hourly monitor was paused.
The December authorization resumed isolated validation. Current desktop and reliability gaps
are recorded above.

**UX polish (2026-10-19):** the Desk now has consistent spacing and typography, organized Settings,
readable agent/owner cards, clearer answer controls and a shared window/taskbar/executable icon.
See the [UX implementation and review record](docs/UX-POLISH-2026-10-19.md). This development pass does
not resume the paused release tests. A follow-up Inbox refinement keeps past questions collapsed by
default, separates them from active selection, labels closed outcomes “No reply needed” and makes batch
selection an explicit mode. App-wide decluttering also puts routine permissions, phone setup, delivery
records and detailed reports behind named disclosures, while approvals and problems stay visible.
Secondary pages are available through More; paging controls appear only when needed.
Interaction animations now respect Windows' reduced-motion setting. Session navigation and review
shortcuts are direct, feedback no longer resizes the page, and unsaved notification edits survive
navigation. The new [Sessions view](docs/SESSIONS.md) discovers local Codex and Claude Code sessions
without requiring an Agentbolt connection, with title/project search and collapsed recent chats.
Sessions now separates confirmed running work from loaded-but-idle chats. Only running cards have an
amber background animation; other open chats and recent chats start collapsed. Reduced motion uses
a static highlight. These are UI improvements; the broader testing pause remains in effect.
Keyword search now ranks title/project matches, accepts partial words and small spelling mistakes,
and shows older matching chats directly while searching. Quotes and exclusions narrow results.
Ranking runs off the UI thread. At Artem's request, search also reads local Codex and Claude messages,
with matching excerpts and an in-memory index. [Search scope and bounds](docs/SESSIONS.md) are explicit.

All agents are now enabled automatically, including existing pending registrations. The owner-review
queue and approval prompts are removed; Settings → Agent preferences contains optional notifications
and reply delivery. Available friendly names apply immediately without changing access to other chats.
A 2026-10-23 source audit found that rendering Sessions could bypass its visibility gate. That path
is removed: discovery and indexing schedule only while Sessions is focused and visible; search-progress
repaints and animations pause when inactive. Reopening requests fresh metadata. The December package averaged
0.29% of one core at idle. Ten warm reopens displayed the window within 24 ms. [Package measurements](docs/PACKAGE-612a19a.json).

**Current scope (Artem, 2026-10-18): implement the full plan, including M2–M7.** This overrides the older
handoff's M0/M1 limit and the evidence gate before building the Board. Finish all features before heavy
testing, licensing or release validation. [Full feature work](docs/FULL-PLAN.md) tracks the expanded scope.

The expanded implementation now includes selectable question history, Board tools and Desk tab,
working-copy/agent holds, Activity reporting and saved baselines, Claude long waits, protected phone
replies, Beads links and authenticated SSH access for remote agents. Concrete `relay-notes` and `pr-check`
commands implement durable Reception handoffs and PR/merge hold checks. These additions now have
[focused local validation](docs/EXPANDED-VALIDATION.md). No phone account, live workflow, scan configuration or baseline has been activated.
Earlier test results below predate these additions.

Timed mute, partial Board profile updates, Inbox/History/Board/hold navigation, filtered relay and answer
paging, linked Board messages and failed handoff outcomes are implemented. The twelve-tool plugin
catalog now comes from the server schema source. Agents/Owners directories, closed-draft reconciliation,
complete delivery history and fixed-period adoption reporting are implemented too. The
[feature inventory](docs/FEATURE-INVENTORY.md) maps the full plan to code. Implementation coverage is
recorded; Windows workspace tests and Linux core/MCP/IPC/daemon checks pass, including phone HTTP mocks.
All-target Clippy passes on both platforms, and native ordinary/warm Desk lifecycle checks pass in Anode.
Native 60-item paging/search and draft navigation now pass. Board sections and working-copy settings
are directly accessible; delivery history and Activity breakdowns are bounded. Off-page/inactive
claimants retain their name and chat context, and pre-install Activity periods show unknown history.
Remote MCP hosts can now select their own SSH configuration file. A real encrypted loopback relay
passes authentication, origin, durable-state, reconnect, uncertain-write and concurrency checks, including
the MCP command and matching text/structured results. Actual cross-machine deployment remains open.
`--remote-shell powershell` now supports SSH accounts using PowerShell; Command Prompt and Unix shell
launches retain their existing syntax. Real local shell checks cover paths with spaces and a PowerShell
Unicode registration/Board round trip.
Remote evidence paths and chat links now stay on the originating computer, with copy controls. Board
messages retain their original machine after sender expiry or retries; legacy origins remain unknown.
The Claude plugin now covers saved-answer recovery, bounded waits, fenced handoffs and stale work scans
in six mocked behavioral scenarios, repeated three times with and without the plugin. Manual review caught
a changed numeric meaning in a recorded result; the tool/skill guidance now preserves supplied wording,
and three focused reruns pass. See the [evaluation evidence](docs/PLUGIN-EVAL-2026-10-19.json).
Real Claude Code CLI waiting and fresh-process owner recovery now pass: a ten-minute requested wait
returned the native Desk answer after 53.862 seconds, and a new CLI session recovered it without another
ask. The real host used all twelve tool schemas and matching text/structured results. See
[the live-client evidence](docs/CLAUDE-LIVE-2026-10-19.json). A full wait timeout/background transition,
Claude Desktop navigation and authorized dispatcher/workflow rollout remain open.
Phone delivery now rechecks topic privacy after a backward clock change; a future-dated check cannot
authorize a new notification.
The expanded security review found two scanner issues: configured filter execution and metadata reads
into excluded folders. Both are fixed with metadata/configuration preflight, isolated Git settings
and conservative unknown results for unsupported repositories. Allowed linked worktrees remain supported.
See [the security record](docs/SECURITY-EXPANDED-2026-10-19.md). Final-candidate and live host validation remain open.
The full-plan audit also added the missing one-click adoption measure. Activity now distinguishes direct,
edited/batch and unmeasured answers, includes older backlog first shown during the period, and preserves
unknown evidence in older drafts, answers and saved baselines. See [Activity methodology](docs/ADOPTION.md).
Native interaction checks now confirm direct choice/form/reply/Not needed submissions, retained edits
after a restart or clearing a note, and the Activity total. An installed schema-13-shaped fixture now
migrates to schema 15, preserving old answers, unknown origins/interaction evidence and the exact saved
baseline through reinstall. This does not replace an actual older-release binary upgrade check.
Native origin checks found and fixed missing system clipboard support. File/session copies, Unicode
paste and Activity JSON export now reach the Windows clipboard. Remote/unknown references remain
copy-only. Board and Activity sections now honor native accessibility Expand/Collapse commands;
the same adapter covers recent questions, handoffs, agents and work holds.
No phone account, scan, adoption period or live workflow has been activated.

Local Claude/Codex chats now offer **Copy resume command**, including the recorded folder in its tooltip.
An older question without a source computer stays copy-only even when it retains a session ID. Native
clipboard/origin checks pass. Actual Claude terminal resume encountered this PC's administrator Terminal
profile and remains unverified; no consent or settings change was made. See
[the navigation evidence](docs/CLAUDE-NAVIGATION-2026-10-19.json).

Beads imports now keep different issue IDs separate even when their titles match, and cannot reuse an
unlinked handoff. The adapter invokes Beads with write-command and automatic-push restrictions. A real
Beads 1.3.1 disposable workspace confirms repeat/export deduplication, Unicode preservation and unchanged
source issue data. See [the adapter record](docs/EXPANDED-VALIDATION.md#beads-issue-identity-and-real-cli-import-2026-10-19).


**Implementation order remains all features first, then validation.** The full-plan source inventory
is recorded and the expanded local/package checks below have run. The October pause ended both
reliability fixtures. The December validation uses fresh channels.
See [the implementation audit](docs/IMPLEMENTATION-AUDIT.md). It found and fixed queue acceptance hiding
unread answers, phone counts including muted owners, and stale toasts bypassing mute/pause. Legacy Digest
wording was removed from notification code; older-client wire compatibility remains.

**0.2 work in progress:** isolated formatting commit `729fc82`; measured warm Desk startup now passes
five Anode reopen cycles (11–13 ms window, 27–58 ms Inbox), including hidden-ask safety and crash cleanup.
Validated chat navigation, direct Inbox, Not needed, persistent mute and per-owner toast batching are implemented.
Dedicated Codex delivery workers and execution-time wake-permission checks are implemented.
Batch answering passed live GUI checks for edited choices, replies and required numeric forms, including
disabled Send on invalid input and atomic delivery of all answers.
The older owner-review flow passed a live reject/approve MCP/GUI check. It was superseded by automatic
agent access on 2026-10-19; names now apply immediately while preserving state and identity isolation.
That older GUI result does not validate the current automatic-access behavior.
The installed supervisor recovers from a killed daemon in 2 seconds; install, MCP-open upgrade and uninstall
passed on a throwaway channel. Open-Desk upgrade now passes; the 72-hour soak remains pending.
Mute, unmute, Not needed, its count and draft retention passed live GUI checks; live-client navigation remains
unverified. Notification registration is rechecked per toast and flagged on the Desk. The full ten-minute CPU/reopen probe now
passes after a foreground-permission fix (0.276% of one core; 10–14 ms window, 23–61 ms Inbox afterward).
See [the verification log](docs/PRODUCTION-READINESS.md) for commands, baseline and remaining evidence.
The release is not yet ready; the rest of this checklist remains open unless explicitly recorded there.
The independent security review found two medium Windows issues; fixes now use absolute OS utility paths,
private instance locks and protected discovery of fresh pipe addresses. Regression and compatibility tests
pass. Per-user scheduler task names, verified legacy migration, live open-Desk upgrade coordination and
mixed-version MCP exchanges now pass. A follow-up review found two rollback races; both were fixed and
covered by live regression fixtures. The follow-up review found no remaining actionable security issues.

## From Artem's first use (2026-10-18; PLAN.md v4, "Status, and Artem's feedback")
1. **The Desk opens fast.** His words: "It took a while for the window to load."
   - Instrument process start, window shown, first frame and the first `List` answer.
   - Targets on this PC, cold: the window within 300 ms of the click, and the Inbox filled within 1 s.
   - Measure the suspects before changing anything: glow/OpenGL start-up, accesskit, the font atlas, and anything
     that runs before the first frame.
   - If a cold start can't meet the target, keep one warm Desk process that the daemon starts at sign-in, and the tray
     shows and hides it. Test it against egui #5229 and #8459. A hidden warm Desk must still list the Inbox (which
     marks asks shown) only while its window is visible and focused, or it would start default clocks unseen.
2. **Open chat: jump to the agent that asked.** His words: "a way to navigate to the correct chat (for the agent that
   sent the request either to the specific Claude code chat (in the desktop application) or codex chat)". Add an
   **Open chat** button to every ask and every Agents row.
   - **Claude desktop sessions:** the MCP server builds the link itself, `claude://claude.ai/epitaxy/local_<uuid>`,
     from the host's `CLAUDE_CODE_HOST_SESSION_ID` (`local_<uuid>`), and doesn't trust a link an agent passes.
     - First check that MCP server processes inherit that variable.
     - `get_session("self").link` gives the same link, but the app leaves it out when the organisation turns app
       links off.
     - A desktop session is recognised by the presence of the host id, not by `CLAUDE_CODE_SESSION_ID`: that
       variable is set in desktop sessions too, with a different UUID.
   - **Claude Code CLI** (no host id): "Resume in a terminal" runs `claude --resume <CLAUDE_CODE_SESSION_ID>`.
   - **Codex:** first verify that Codex really sends `_meta.threadId`; main reads it, but nobody has checked. Then use
     the app's deep link, if it has one (research it), or else `codex resume <thread id>`.
   - **Terminal launch rules (security):**
     - The command is built only from ids the Desk validates (UUID or hex), never from agent text.
     - The working folder may be the agent's `cwd` only if it is an existing absolute local folder containing no `;`,
       quotes or control characters. Otherwise use the user's home folder.
     - Pass everything as separate arguments (`wt.exe -d <folder> -- claude --resume <id>`), never as a shell
       string: `wt.exe` treats `;` as a command separator.
   - **Links** keep the existing link filter's character checks for `claude://`, and for `codex://` if added.
3. **Remove the daily budget, the digest and the fair share.** His words: "not sure about the inbox budget per day,
   that doesn't seem like a reasonable metric to measure."
   - Every ask goes straight to the Inbox, sorted by priority, then deadline.
   - Keep the owner cap (3 open asks), dedupe, defaults and deadlines.
   - Toasts: at most one per owner per 10 minutes, the rest folded into "N more waiting". P2 asks toast only when
     due within 2 hours, as today (rules.rs).
   - Add a **"Not needed"** answer for any ask (the agent learns it shouldn't have asked; the Desk counts it per
     owner) and **"Mute this agent"** (its asks land silently at the bottom).
   - Remove the Digest tab and the `daily_budget` setting.
   - P0 stays as a priority with nothing to skip. The later automatic-agent change removes provisional-owner demotion; P0 still requires a reason.
   - Update the tests, the tool descriptions and the README's "Noise control" paragraph to match.

## M1 validation

1. **Clients.** Claude Code and Codex supplied live tool results. Codex's host metadata, tools and both
   result branches passed. The desktop protocol opened the exact Codex conversation in an isolated profile.
   Claude Desktop still needs a signed-in ask, answer and inspection of both result branches. The Windows
   handoff after clicking **Open chat** in the normal Desk remains open for both desktop hosts.
   [Host checks and synthetic-chat authorization](docs/LIVE-CLIENT-CHECKS.md).
2. **Codex delivery:** `codex queue --thread --message` (CLI 0.160) on an active, an idle and a finished thread, run
   from the daemon. Confirm the resumed turn's sandbox and approval policy equal the original's. Until confirmed, only
   owners marked codex-interactive on the Desk get it. Active and loaded-idle cases now pass, with matching
   original/resumed policies. A completed unloaded chat did not resume despite queue exit 0; an archived chat
   rejected the command. Both answers remained durable. On CLI 0.172.0, Agentbolt's opt-in
   `queue --resume` also woke the completed chat with its original policy. [New CLI results](docs/LIVE-CLIENT-CHECKS.md#opt-in-codex-wake-on-01720).
   The implementation audit also fixed successful queue attempts removing answers from no-ID checkpoint
   reads. Queue acceptance and confirmed relay delivery are now separate, including database migration.
3. **The sign-in task:** `/Run` from Anode and recovery from a killed worker pass. The isolated 72-hour
   `PT0S` probe started 2026-10-18 19:53 UTC but was interrupted by a logged tray Quit at 20:45 UTC.
   It does not count as a pass; a fresh uninterrupted run on the final candidate is required. The stopped
   fixture remains installed because automatic approval review rejected its cleanup (“blocked by policy”).
   On 2026-10-19 Artem reported duplicate instances: this old task had started again at Windows sign-in.
   Its exact task is now disabled and stopped, and its Start-menu shortcut is parked under
   `target/duplicate-instance-1019`. Only the main Desk and its normal helpers remain running. The old
   fixture's files/data are retained; do not re-enable its task or count this uptime as validation.
   See `docs/SOAK-2026-10-18.json`; do not restart or count later uptime toward that interrupted run.
   A fresh candidate run started at 21:56:49 UTC on 2026-10-18, channel `soak-7e4d081-1018`, in Anode session 4.
   It was stopped at Artem's implementation-first instruction; its fixture uninstalled and purged successfully.
   The hourly monitor is paused. See `docs/SOAK-CANDIDATE-7e4d081.json`; this is not a reliability pass.
   The expanded `0229139` run started 2026-10-19 11:15:31 UTC in Anode, then stopped a few minutes later
   when Artem requested all testing stop. Its task, registrations, programs and data were removed;
   see [the stopped run](docs/SOAK-CANDIDATE-0229139.json). It is not a pass and must not be resumed.
4. **Idle CPU and warm opening pass on the final expanded archive:** `0229139` measured
   **0.437% of one core over 600.186 seconds**, including supervisor, daemon and hidden Desk.
   Five reopen cycles took **15.18–36.76 ms window / 52.46–78.41 ms Inbox**. Hidden-question/default-clock
   and child-cleanup checks passed. [Pinned evidence](docs/CANDIDATE-0229139.json).
5. **Toasts live:** they appear silently. A button answers through the `agentbolt://` handler with its single-use
   token, a used or wrong-option token is refused, and the body click opens the Desk.
   **Normal-session appearance, silence, body and button checks pass on `0229139`.** Artem confirmed
   the notification was silent and opened the test Desk; a later direct Blue button produced `via: toast`.
   The first attempt exposed different effective registry views between the shell host and background
   app. Running the same installer in the app's context repaired the test registration. Core tests cover
   replay/wrong-option refusal; those were not replayed live. [Evidence](docs/NORMAL-DESKTOP-2026-10-19.json).
   The current Desk opens the registered notification URL to the intended question. Full Windows navigation from **Open chat** to the intended Claude Desktop or Codex Desktop window remains open. [Current package](docs/PACKAGE-612a19a.json).
6. **The native remake's scenarios** (`native/verification.md` on the `legacy-native-2026-10-18` tag), run against
   Agentbolt. Mapped in `docs/NATIVE-SCENARIO-AUDIT.md`; fresh GUI checks now pass focus preservation, blank
   required validation, 860 × 620 layout, one restored Desk/draft, exact numeric submission with untouched
   optional boolean omitted, and a zero-TCP/UDP snapshot. Host/toast rows retain their explicit limitations.

## Known gaps
- **Done — restart on failure:** installed supervision recovered a killed worker in 2 seconds without a client
  start. Children are contained before they run. The interrupted 72-hour check must be replaced.
- **Resolved — day boundary:** daily budgets, digest and fair-share day rollover were removed per Artem's feedback;
  the former DST calculation no longer controls admission.
- **Done — blocking threads:** Codex deliveries have two dedicated workers and a bounded queue, with execution-time
  permission checks. Actual active/idle/finished-host delivery checks remain above.
- **Verified on the packaged Windows Desk.** With three newly registered agents, the Inbox sorted questions by
  priority and then deadline. Muting an agent moved its questions to the bottom and survived a daemon restart.
  An edited choice and a default choice stayed pending until the user selected **Send answers**, then reached
  their respective owners. The muted agent's three questions stayed open. [Inbox checks](docs/PACKAGE-612a19a.json).
- **Notification timing.** After a daemon restart, a routine question became eligible 56 ms after entering its
  two-hour window. One owner's update at 594.001 seconds requested a silent count update. At 601.070 seconds,
  its next eligible ask requested a new popup. The event chain recorded the scheduling decisions on a headless
  channel. Banner and sound checks on this candidate remain open. [Timing evidence](docs/PACKAGE-612a19a.json).
- **Done — open-Desk upgrade:** the installer prepares every verified installed Desk before replacing
  files, waits for actual old processes and reopens visible windows in their original sessions. Live warm-Desk
  and cross-session tests preserve drafts and exchange MCP requests through an already-open old client.
  Third-file copy failure restores all original files without stopping existing processes. An older Desk
  without lifecycle support is refused before mutation. Startup and changed-task rollback races are covered.
- **Done — handler-key check:** the Desk displays it and the daemon rechecks registration before every toast.
  A live installed fixture now verifies the warning appears after a changed command and clears after repair.
- **Done — formatting:** isolated commit `729fc82`; format and lint checks pass.
- **Done — Windows scheduler isolation:** task names include the token's user SID. Start, stop, delete and
  migration verify the account, executable, arguments and working folder; changed task snapshots are refused.

## Release work
- **Historical packaged review candidate — `753f12d` (2026-10-23):** replaces `85c66d2` with the Sessions
  visibility-gate repair. Windows, Linux CLI/MCP and Claude-plugin archives are in `target/dist-753f12d`.
  The Desk and both package builds succeeded; archive checksums and binary manifests match. The normal
  app was updated through the supported draft-preserving installer (exit 0); all three installed programs
  match the Windows archive. [Candidate record](docs/CANDIDATE-753f12d.json).
  This normal update does not replace isolated installer/upgrade checks. No test, Clippy, licensing,
  UI fixture, performance or reliability run was started. Idle CPU and reopening targets on this repair
  were measured on the December candidate. [Startup and idle results](docs/PACKAGE-612a19a.json).
- **Previous packaged review candidate — `85c66d2` (2026-10-23):** current Windows, Linux CLI/MCP and
  Claude-plugin archives are in `target/dist-85c66d2`. Both locked release builds completed, and the
  packager recorded source revision and binary hashes. Archive checksums and embedded binary hashes
  match. The release notes include the later UI/session/message-search and automatic-agent changes.
  [Candidate record and remaining requirements](docs/CANDIDATE-85c66d2.json).
  This is packaging progress only: no tests, Clippy, licensing run, live-client/UI fixture, installer
  check, performance measurement or reliability run was resumed. Earlier target notices were retained;
  locked package names/versions/sources/checksums are unchanged. The existing main installation was
  left untouched and still matches the automatic-agent build recorded in the UX log. Nothing was tagged
  or published. Final-candidate verification remains required before production readiness can be claimed.
- **Historical packaged review candidate — `0229139`:** Windows, Linux and Claude-plugin ZIPs are in
  `target/dist-0229139`, with checksums, source/binary manifests and complete current notices. Both
  extracted CLIs pass twelve-tool discovery under the 2025 and 2026 protocols without output schemas.
  Official winget/Scoop/MCP Registry schemas, `winget validate` and extracted-plugin strict validation
  pass. [Candidate hashes and scope](docs/CANDIDATE-0229139.json). The first expanded package attempt
  exposed an overlong Registry description; the generator is fixed and these archives replace it.
  This predates the later UI, session/search and automatic-agent changes installed on the desktop. These exact
  older archives pass installed open-Desk/MCP upgrade, older-schema preservation and clean uninstall in
  Anode on `insttest-186943b533b40` (8.87 seconds), final warm startup/idle checks and normal-session
  silent notification/body/button checks. Remaining live integrations and 72-hour evidence are unverified;
  testing was paused at that checkpoint. The December checks are recorded above.
- **Full local preflight passes (2026-10-19):** Windows workspace tests and Linux core/IPC/daemon/MCP/
  packaging tests pass, with all-target Clippy on both platforms. Current target-specific license policy
  and notice reports pass too. The release workflow now rejects generic notice fallbacks and uncovered
  crates, and Linux CI covers the expanded daemon/IPC/packager code. [Scope and exclusions](docs/EXPANDED-VALIDATION.md#full-local-preflight-and-current-notices-2026-10-19).
- **Desktop updated at Artem's request (2026-10-19):** the real installed app was 0.1.0. Its old open
  Desk could not prepare drafts, so the installer refused before replacing files. After Artem confirmed
  he had closed it, the remaining Desk process was closed and a private SQLite backup passed its integrity
  check. The normal installer then upgraded the main installation to the `d33c261` 0.2.0 build, migrated
  its historical sign-in task and started the supervisor, daemon and warm Desk. All three installed hashes
  match the preserved build; status reports an intact event chain, and the existing MCP connection still
  reads its durable answers. This was the requested app update, not a synthetic main-channel test. Older
  connected MCP hosts may need reconnection to discover the expanded tool catalog. Final release checks
  remain outstanding; the original working clones were not changed.
  The later normal-desktop check found the Installed Apps entry visible only in the shell-host registry
  view. Re-running the same preserved `d33c261` installer through Anode repaired the normal Windows
  registration; it now reports 0.2.0 there too. All three program hashes still match the requested build,
  and supervisor, worker and Desk remain in Artem's normal session 1. This completed the requested
  real app update, independently of the synthetic test fixtures.
- **Historical implementation build — `d33c261`:** all three Windows release programs and the Linux CLI
  compile from the locked dependency graph. Both CLIs report version 0.2.0. Copies and checksums are preserved
  under `target/prepared-d33c261`; [the build record](docs/BUILD-d33c261.json) pins their source and scope.
  These are raw unsigned binaries, not new release ZIPs. The named feature implementation is present;
  local checks and current notices now pass; next comes packaging, followed by packaged/native/live
  checks and a fresh idle/reliability run. Existing archives below remain historical evidence.
- **Deferred by Artem (Desk answer, 2026-10-18 20:33 UTC):** code signing may wait until after 0.2.
  Label the 0.2 candidate unsigned; do not claim signed-build validation.
- **Release tooling.** Version 0.2.0 includes Installed Apps registration, a locked-build ZIP packager,
  checksums and cargo-about notices. A version tag can create a draft release for human review. Both ZIPs,
  official schemas, winget validation and workflow lint pass. The extracted Windows ZIP passes live install,
  upgrade, rollback, held-MCP and uninstall tests. The current Linux CLI lists all 12 MCP tools.
  The hosted Windows and Linux release jobs passed on `858d0fc`, including packaging and file checksum
  verification. Windows also validated the three distribution manifests. A tag-triggered draft and its build
  attestations remain unverified. [GitHub Actions run](https://github.com/skulitom/Agentbolt/actions/runs/46953476079).
- **Distribution manifests.** Scoop 0.6.0 installed the earlier Windows ZIP, upgraded to the
  `612a19a` archive and uninstalled it through a local bucket. The original open question survived
  upgrade and uninstall. WinGet validated the manifest. Local-manifest installation is disabled on the
  test host. WinGet installation, public downloads, Registry acceptance and Glama scoring remain
  open. [Package-manager checks](docs/PACKAGE-612a19a.json).
- **Done — Claude Code plugin and behavioral eval:** strict validation passes. Three repeated publishing
  runs each call `desk_ask` exactly once with `reversible: false` and report pending approval; three routine
  calculation runs answer directly with no ask. Fixed mocks keep tests off the real Desk. The no-plugin
  comparison and full evidence are in `docs/PLUGIN-EVAL-2026-10-18.json`. The release includes a plugin ZIP.
- **Done — independent security review:** the original two medium Windows findings and two subsequent upgrade
  rollback findings were fixed and tested. Follow-up review of lifecycle, task migration, rollback and uninstall
  found no remaining actionable issue. Review later changes if they affect these boundaries.
- **Original handoff boundary, superseded by Artem's full-plan instruction above:** M2 to M7 in PLAN.md (answers back to Claude sessions, Compass use, holds, the
  agent Board, phone answers, other machines).

## Rules that stay
See AGENTS.md:
- test channels only;
- no MCP tool may answer;
- no `outputSchema`;
- the repo guard;
- never read MCP Agent Mail.
