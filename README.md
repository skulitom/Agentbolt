# Agentbolt

**A desk on your PC where any AI agent can ask you something, and get your answer back.**

You run agents everywhere: Claude Code in a terminal, Claude chats, Codex threads, Google Antigravity, scheduled jobs. When one of them needs
you, the question gets lost in a session you'll never reopen. Agentbolt gives them one place to ask: a tray icon and a
window, like an inbox. Each ask comes with its evidence, the options, a recommended default and a deadline. You answer
in one click, and the answer stays available for the agent's next checkpoint, even if its session has ended since.

Local by default, with no account or API key for the Desk. Optional phone delivery uses your ntfy account;
remote machines use your SSH setup. [MIT licensed](LICENSE). The desktop targets Windows; Linux CLI/MCP
builds are available from source. macOS support has not been validated.

> **0.2.0 release candidate, 2 December 2026.** The M2–M7 features, session search and automatic agent
> access are implemented. The updated Windows and Linux CLI packages passed isolated checks. The
> 72-hour qualification for the current `612a19a` binaries is outstanding. [Candidate evidence](docs/PACKAGE-612a19a.json).

**Google Antigravity** connects to the local Desk over MCP. The App and IDE each discovered all 12
tools through a global registration in fresh profiles. A project-only entry also worked in the CLI.
An Antigravity CLI chat asked a question and retrieved the saved Desk answer
after resuming by conversation ID. **Sessions → Antigravity** finds CLI-listed chats by title or ID.
An ask initiated from the App or IDE and the visual handoff into Windows Terminal still need
verification. [Antigravity setup and limits](docs/ANTIGRAVITY.md).

## Known gaps and unfinished work

The Windows and Linux ZIPs include a `release.json` with their exact source revision and executable hashes.
The current review archives were packaged from `612a19a`. Windows uninstall now cleans up locked
executables by channel, so removing a test installation leaves other channels' files alone.
With Codex wake enabled, a completed chat retrieved its Desk reply once and retained its project
and permissions. [Current archive hashes and checks](docs/PACKAGE-612a19a.json).
In the packaged Desk, mute survived a restart and kept new questions from that agent at the bottom.
Two other agents received their batch answers only after **Send answers**. A separate real-time check
confirmed the ten-minute notification cooldown survived a daemon restart. [Inbox and timing checks](docs/PACKAGE-612a19a.json).

The Windows workspace and shipped Linux CLI pass advisory and license checks. The optional Linux
desktop build still pulls in three unmaintained accessibility dependencies.
[Updated archive hashes and evidence](docs/CANDIDATE-f7f28d7.json).

| Area | Current implementation and remaining gap |
|---|---|
| Chat navigation and replies | The Desk reopened the exact Claude Code conversation. Codex CLI resumed the original chat using the command copied from the Desk, and opt-in wake delivered its answer. Codex Desktop displayed the original chat when launched with its registered protocol arguments. The full Windows handoff from **Open chat** to Codex Desktop and Claude Desktop still needs observation. [Live-client results](docs/LIVE-CLIENT-CHECKS.md). |
| Claude delivery (M2) | Claude Code completed a ten-minute unanswered wait. In an interactive terminal, it moved a waiting call to the background after two minutes and reported the exact choice when the Desk answered. Claude Desktop and live dispatcher delivery still need verification. |
| Activity and adoption (M3) | Baseline and 14-day reporting are implemented. A real baseline, observation period and maintainer verdict have not been completed. No adoption or productivity benefit has been established. |
| Working-copy holds (M4) | The packaged Windows PR and merge checks reported a collision for a changed file and returned unknown for a directory junction and a folder Windows denied permission to list. Rollout to real repositories and workflows remains open. |
| Agent Board (M5) | Three local MCP clients verified that only one concurrent claim succeeded, a claimed request survived a daemon crash, and the old claimant could no longer complete it after reassignment. Board coordination between two physical machines still needs validation. |
| Phone replies and integrations (M6) | A private local ntfy server retained replies while Agentbolt was offline. The packaged Desk recorded a double tap once and rejected a withdrawn question. In an Android 14 emulator, ntfy displayed both choices under **Silent**. A tap on the alternative answered the open question. Tapping a question after withdrawal produced a rejection on the phone. These checks used a test certificate authority. A physical handset, a publicly trusted deployment and external workflow configurations still need validation. Phone buttons support simple reversible questions with up to three short choices. [Phone setup and validation](docs/PHONE-REPLIES.md). |
| Other machines (M7) | The current build passed encrypted SSH loopback. Deployment to an actual second computer remains unverified. Remote sessions use copy controls. |
| Session discovery and search | Discovery covers local Windows Codex, Claude Code, Claude Desktop Code and Antigravity CLI-listed chats. Antigravity supports title and ID search. Codex and Claude also support bounded local message search. On the packaged Desk, a keyword unique to one Codex reply found the originating chat and its exact thread ID. Browser chats, Cowork VM sessions, remote sessions and archived Codex chats are outside discovery. [Full limits](docs/SESSIONS.md). |
| Desktop polish and automatic access | In the packaged Windows Desk, a live Codex card animated under **Running now**. Once the CLI exited, the chat moved to collapsed **Recent chats** and stayed still when expanded. Reduced motion kept the **Running** label and a static background. NVDA’s speech log identified the selected question, recommended choice and **Mark as not needed** during a keyboard reply and dismissal. Audible output still needs a listening check. Automatic naming and deduplication passed. [Desktop checks](docs/PACKAGE-612a19a.json). |

Windows workspace tests, Linux core/CLI/IPC/daemon tests, all-target Clippy on those packages and both
target license checks passed. The packaged Windows app passed installation, upgrade with an open MCP
client, rollback, draft preservation, scheduler migration, crash recovery and uninstall checks.
In an upgrade from 0.1, two running MCP clients kept their connections. A held question appeared in
the new Inbox and an earlier answer kept its choice, note and timestamp.
Four of five process-cold windows met the 300 ms target. The slowest took 574 ms and had its Inbox
ready in 624 ms. Ten direct reopens, including five after ten minutes idle, showed the resident
window within 24 ms and the Inbox within 87 ms. In nine clicks on the installed tray icon, the Desk
opened in 19–42 ms and showed each new question within 268 ms. Three double-clicks on its installed
shortcut in File Explorer opened the Desk in 105–155 ms. A programmatic shortcut launch took up to
839 ms. The app averaged 0.29% of one CPU core while idle.
Windows took 398 ms to open a newly registered notification URL
the first time and about 20–26 ms on four repeat opens. The resident Desk showed the intended question.
[Measurements on `612a19a`](docs/PACKAGE-612a19a.json).

- **Reliability is still open for this build.** The observation started on 2 December at 12:40 UTC
  uses the earlier `1ce409b` binaries. That revision has outstanding dependency advisories. The
  updated binaries require their own uninterrupted 72-hour observation. [Earlier record](docs/CANDIDATE-1ce409b.json).
- Silent toast appearance, button activation and exact destination windows still need current-build
  verification on a desktop that supports them. The full candidate security review is also outstanding.
- Scoop installed, upgraded and uninstalled the Windows app from a local bucket. The original question
  stayed open through upgrade and uninstall. WinGet validated the manifest. WinGet installation, public
  distribution and registry acceptance remain open. [Package-manager checks](docs/PACKAGE-612a19a.json).
- GitHub Actions built and checksum-verified the Windows and Linux release packages. The Windows runner also
  validated the WinGet, Scoop and MCP Registry manifests. Tag-triggered drafts and build attestations remain
  unverified. Windows code signing is deferred beyond 0.2. [GitHub Actions run](https://github.com/skulitom/Agentbolt/actions/runs/46953476079).

See [the feature inventory](docs/FEATURE-INVENTORY.md), [implementation tracker](docs/FULL-PLAN.md)
and [remaining work](NEXT.md) for detailed evidence and scope. These are recorded gaps, not claims
that the features have passed production validation.

## How it works
```
agent ──stdio──► agentbolt mcp ──user-only pipe──► agentbolt-daemon ──► SQLite (the daemon is the only writer)
                                                        │   tray icon, silent toasts, optional phone delivery
                                                        ▼
                                                   agentbolt-desk (the window, opened from the tray)
```
- **Human decisions** use five MCP tools:
  - `desk_register` says who they are and returns any answers waiting for them;
  - `desk_ask` asks you a question;
  - `desk_answers` reads your answers;
  - `desk_cancel` retires a question that no longer matters;
  - `desk_relay` lets one configured relay agent deliver answers to sessions that can't be reached directly.
- **You** see a count in the tray. Open the Desk and click an option, or answer straight from a toast for simple,
  reversible questions.
- **Answers are durable.** An agent that ended its session gets the answer at its next start. Silence is never a yes. A
  question can take its default at the deadline only if it can be undone and you've been shown it, and an answer
  applied that way carries no authority of yours.
- **Inbox:** every question appears immediately, ordered by priority and then deadline. Each owner can have
  three open questions; duplicates are merged. There is no daily budget or Digest.
- **Noise control:** one silent toast popup per owner per ten minutes; additional eligible questions update
  the same notification with “N more waiting”. P2 questions notify when due within two hours. Mark a question
  **Not needed** to tell the agent it was unnecessary, or **Mute this agent** to keep its questions silently at
  the bottom for one hour, four hours, one day, or until unmuted. Timed mutes survive a restart and expire
  automatically. The Desk counts unnecessary questions per owner.
  Muted questions also stay out of phone notification counts.
- **Agents connect automatically:** no approval or owner review is needed. Optional notification and
  reply-delivery controls live in Settings → Agent preferences. Agents can set an available name using
  `requested_owner` in `desk_register`; their questions, answers and preferences follow the name immediately.
  Names cannot claim another agent's answers or enable relay/wake permissions. To share an existing identity
  across sessions, configure `agentbolt mcp --owner NAME` in the host. An unconfigured process without a host
  session ID gets a new identity when it restarts.
- **Codex delivery:** waking a chat is opt-in per owner. Agentbolt requests a resume when the local
  CLI supports `codex queue --resume`. Older CLIs receive a plain queue request. A queue command can
  succeed while the chat stays idle, so the answer remains in `desk_answers` and `desk_register` checkpoint reads.
  Repeated reads return the same answer ID; agents should avoid acting twice on the same answer.
- **Question history:** answered and withdrawn questions keep their evidence, answer notes, delivery history
  and Open chat, including when the Inbox is empty.
- **Chat navigation:** open the originating chat, or copy a validated Claude/Codex resume command for an
  existing terminal. Remote sessions and older questions with no recorded source computer stay copy-only.
- **Sessions:** find open local Codex and Claude Code sessions, including Claude Desktop Code chats,
  even when they haven't connected to Agentbolt. Search local chat messages, titles and projects, then
  open a desktop chat directly. Running sessions have an activity animation; idle and recent chats stay
  collapsed. Terminal sessions offer resume. [Discovery and limits](docs/SESSIONS.md).
- **Agent Board:** roles and current work, routed messages, deduplicated handoffs, one claimant per request,
  and renewable leases with fencing tokens. A stale claimant cannot overwrite a later claimant's result.
- **Work holds:** explicitly allowlisted working copies expose dirty/unpushed paths; agents can check for
  overlaps before opening or merging a PR. Scans are read-only. Missing, failed or stale scans stay unknown.
  See [Board and work holds](docs/BOARD-AND-HOLDS.md) for tools and configuration.
- **Activity:** a saved baseline and 14-day reporting show answer times, missed deadlines, unnecessary
  questions, one-click answer share, old unanswered questions and collision checks. Older unmeasured
  answers stay unknown. You can record your verdict in the Desk. [Measurement details](docs/ADOPTION.md).
- **Claude replies:** configurable long waits and prepared relay handoff records support live sessions and
  the next run of a stable owner. See [Claude delivery](docs/CLAUDE-DELIVERY.md).
- **Phone replies:** opt-in protected ntfy topics carry simple reversible choices. Replies are saved and
  processed by the installed Desk, with a confirmation back to your phone. [Setup and limits](docs/PHONE-REPLIES.md).
- **Other machines:** use the same Desk through SSH with verified host keys and explicit machine identity.
  Remote answers remain available through durable reads. [Remote setup](docs/REMOTE-MACHINES.md).
- **Integrations:** link an existing Beads issue to a Board handoff; give Reception durable notes delivery;
  derive PR paths from Git for work-hold checks. [Beads](docs/BEADS.md), [workflow adapters](docs/WORKFLOW-INTEGRATION.md).

## Build and install this snapshot

There is no published binary release for this snapshot. With Rust/rustup and the Windows C++ build
tools installed, build the pinned source from this repository:

```powershell
git clone https://github.com/skulitom/Agentbolt.git
cd Agentbolt
cargo build --release --locked -p agentbolt -p agentbolt-daemon -p agentbolt-desk
.\target\release\agentbolt.exe install
```

The repository pins its Rust toolchain in [rust-toolchain.toml](rust-toolchain.toml). On Linux,
`cargo build --release --locked -p agentbolt` builds the CLI/MCP executable; the Desk is Windows-only.

If using a separately prepared Windows ZIP, extract it, keep its three programs together, and run
`agentbolt.exe install`.
For subsequent commands and MCP setup, use the installed copy in `%LOCALAPPDATA%\Programs\Agentbolt`.

```powershell
agentbolt install          # copies the three programs, registers the tray at sign-in, starts it
agentbolt clients          # prints registration commands for Claude Code, Codex and Google Antigravity
agentbolt status
agentbolt uninstall        # removes it again (add --purge to delete your answers too)
```

Upgrades preserve unsent Desk drafts and reopen visible windows in their original Windows sessions.
If an older Desk cannot prepare its drafts, the installer stops before replacing programs and asks you
to finish or copy those drafts, quit Agentbolt from the tray, then retry. Open MCP sessions can reconnect
after replacement; restart older client sessions after upgrading so they also use the current startup path.

The sign-in task is per Windows account and channel. Installation migrates an earlier task only after
verifying its account, executable, arguments and working folder; unrelated tasks are left untouched.
The 0.2 candidate is unsigned; code signing is deferred to a later release.
Windows Installed Apps lists its version and can uninstall it while retaining questions and answers.
See [release preparation](docs/RELEASING.md) for archives, checksums, notices and distribution manifests.

## What it does and doesn't promise
- Only the installed Desk and its activation handlers can answer: no MCP tool can. The pipes accept only this Windows user, the
  programs check each other's identity, and toast buttons carry single-use tokens.
- **Same-user limit:** every agent on your PC runs as you. An agent with a shell can rewrite the database, or read a
  live toast token, without Agentbolt being able to tell. Agentbolt stops forged answers coming through its own
  interfaces; it can't stop a program that already has your permissions.
- **Not a permission bypass:** an answer arrives at the agent as data. For actions a host gates (publishing, merging,
  spending), Agentbolt gives you a link to open that session, so you approve it there.

## Develop
See [AGENTS.md](AGENTS.md). The old Node and C# AgentUI code is on the `legacy` branch.

## License

Agentbolt source is available under the [MIT License](LICENSE), copyright © 2026 Artem Skulimovskiy.
Third-party dependencies retain their own licenses; packaged builds include their notices.
