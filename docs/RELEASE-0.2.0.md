# Agentbolt 0.2.0 — unsigned release candidate

The expanded M2–M7 features are implemented, with integration fixes and release validation still in
progress. This candidate has not been tagged or published. See [NEXT.md](../NEXT.md), the
[feature inventory](FEATURE-INVENTORY.md) and [expanded validation](EXPANDED-VALIDATION.md) for current
coverage and outstanding checks. Earlier [release evidence](PRODUCTION-READINESS.md) describes older code.

With wake enabled in the Desk, the `612a19a` Windows daemon resumed a completed Codex chat on
CLI 0.172.0. That chat retrieved its answer in its original working directory with its original
sandbox and approval settings. Four of five process-cold windows met 300 ms and all five inboxes
were ready within 624 ms. Ten direct reopens showed the resident window within 24 ms and the Inbox
within 87 ms. The hidden app averaged 0.29% of one CPU core over ten minutes. The 72-hour run on
these binaries is still outstanding. [Release measurements](PACKAGE-612a19a.json).

Nine tray clicks and three double-clicks on the installed shortcut in File Explorer focused the
existing Desk. The slowest window appeared in 155 ms and the slowest new Inbox row in 406 ms.
Programmatic shortcut activation took up to 839 ms. One background activation showed the window
without focus. In a repeat, the new Inbox row appeared within 22 ms of observed focus.
[Windows launch measurements](PACKAGE-612a19a.json).

An isolated Windows installation upgraded from 0.1 with two active MCP clients. The installer
stopped with the old Desk open and succeeded on retry after it closed. Both clients kept working, an existing
answer retained its details, and a client retrieved a new Desk answer to its formerly held question.
In a separate check, Windows opened a notification body URL and revealed the intended question in the
existing Desk in 398 ms on first use and about 20–26 ms on repeat opens. Actual popup appearance, silence
and button clicks still need a check on the current package. [Upgrade and notification evidence](PACKAGE-612a19a.json).

When an MCP client is still running during Windows uninstall, Agentbolt parks its executable in the
user's temporary folder. Uninstalling the same channel again after that client exits reclaims the
file. Temporary executables left by older versions have no channel identifier and are left for
Windows or the user to clean up.

Isolated validation resumed on 2 December 2026 after the October pause. The current Windows and Linux
builds include the later UX, local session search, automatic agent access and Google Antigravity
integration. The dependency refresh at `f7f28d7` passed platform tests, license and notice checks,
local package validation, isolated installer checks and cold and warm Desk latency targets.
[Candidate hashes and measurements](CANDIDATE-f7f28d7.json).

The subsequent phone polling fix keeps the saved checkpoint stable when ntfy replays earlier taps.
Private ntfy tests covered offline recovery, double taps and withdrawn questions using a fixture
certificate authority and the packaged Desk. A physical handset, a publicly trusted deployment and
72 hours on the updated binaries remain open. [Phone service validation](PHONE-REPLIES.md#isolated-service-validation).

Antigravity can register Agentbolt through its local MCP configuration. **Sessions → Antigravity**
searches CLI-listed chats by title or conversation ID and offers terminal resume. The CLI reports
which chats are open. The Desk lists them under Other open chats. Message-body search covers Codex
and Claude. Antigravity CLI asked a question and recovered the Desk reply after resuming the exact
conversation by ID. The visual handoff from the Desk into Windows Terminal remains open. [Setup and scope](ANTIGRAVITY.md).

The expanded candidate adds Board handoffs/claims, advisory working-copy holds, adoption reporting,
protected phone choices, an SSH relay for other machines, Beads issue links and durable Reception/PR
workflow adapters. Focused Windows/Linux checks cover their service behavior, the generated twelve-tool
catalog, mocked Claude scenarios, synthetic Desk navigation and encrypted local SSH transport. Real Claude
Code waiting and recovery in a new process now pass, as do real Beads 1.3.1 imports in a disposable
workspace. Remote evidence stays on its originating computer, and SSH accounts can select PowerShell
command syntax. A deployed phone service, an actual second computer, Claude Desktop navigation,
dispatcher/PR workflow rollout and an uninterrupted 72-hour run remain outstanding.

The Desk stays warm so opening it is fast. Every question goes directly into the Inbox, ordered by priority
and deadline. Daily budgets and the Digest are gone. **Not needed** tells an agent that a question was unnecessary;
**Mute this agent** keeps its questions silent and at the bottom. Notifications remain silent and are grouped
per agent. **Open chat** links questions and agents to their originating session where the host supplies one.
Local CLI sessions also offer **Copy resume command**, with the original folder in its tooltip. Remote
sessions and older questions without a recorded source computer remain copy-only. On an isolated Windows
desktop, **Resume in a terminal** reopened the exact Claude Code conversation and its original project
folder in a standard-user Terminal profile. The normal elevated Terminal profile still needs verification.

Edited answers can be sent as an atomic batch. Unsent drafts survive restarts and coordinated upgrades.
Optional yes/no fields retain “Not answered” unless a value is chosen or supplied as the question's default.
Agents are enabled automatically, including existing registrations previously waiting for review.
Available friendly names take effect immediately. Optional controls live in Agent preferences.
A supervisor restarts a failed daemon; installed tasks and
pipe discovery are isolated by Windows account. Upgrades preserve open MCP clients and reopen visible Desks
in their original Windows sessions. Windows Installed Apps can detect and remove the installation.

The Desk keeps past questions and idle/recent chats collapsed. Sessions highlights confirmed running
work and offers direct navigation. Local keyword search covers chat titles, projects and visible
Codex/Claude messages, with ranked results and matching excerpts. Queries and the message index stay
in memory on this computer. Animation respects Windows' reduced-motion preference.

Board and Activity sections support native accessibility Expand/Collapse actions. File/session copies,
Unicode paste and Activity exports use the system clipboard. Activity records direct versus edited/batch
answers; historical answers without interaction evidence remain unknown. Linked Beads handoffs preserve
the exact issue identity even when titles match, and imports disable Beads write commands and automatic pushes.

Codex wake is opt-in per owner. With the `1a90dbc` Windows daemon and Codex CLI 0.172.0, answering
a completed chat in the Desk started its next turn in the original folder with its original
sandbox and approval policy. The daemon requests resume on supporting CLIs and uses plain queueing
on older clients. An idle chat held by a separate Codex server picked up its message by the 11.5-second observation. Archived
chats reject the queue command. Answers remain available at normal checkpoints for 14 days and by
exact ID afterward. [Host checks and limitations](LIVE-CLIENT-CHECKS.md#opt-in-codex-wake-on-01720).

## Install or upgrade on Windows x64

1. Download the Windows ZIP and `SHA256SUMS` from the same release. Compare the ZIP with
   `Get-FileHash .\agentbolt-0.2.0-windows-x64.zip -Algorithm SHA256` before extracting it.
2. Extract all files together, then run `.\agentbolt.exe install` from that folder.
3. Run `& "$env:LOCALAPPDATA\Programs\Agentbolt\agentbolt.exe" clients` for MCP setup commands.
   Use the installed executable for MCP, status and start operations.

If the existing Desk predates draft-preserving upgrades, the installer refuses before replacing anything.
Finish or copy its unsent drafts, quit Agentbolt from the tray, and run the installer again. Restart older
client sessions after the upgrade so they use the new task startup path.

Uninstall through Windows Installed Apps, or run the installed program with `uninstall`. Questions and answers
remain on disk. Only an explicit `uninstall --purge` removes that data. MCP registrations are managed separately
by each client; uninstall prints the removal commands.

The Linux x64 ZIP contains the CLI/MCP front-end for discovery, inspection and SSH access to a Windows Desk. The installed Desk,
Windows notifications and sign-in integration require Windows; this release does not promise a Linux GUI.

## Provenance and limitations

The Windows and Linux binary ZIPs each include the MIT license, third-party notices and `release.json`
with the source revision and executable hashes. The Claude plugin ZIP contains the MIT license, plugin
manifest, MCP configuration and skills. The release workflow creates a draft release with SHA-256
checksums and GitHub build attestations. Windows code signing is deferred beyond 0.2.

To rehearse the build on GitHub, select a branch under **Actions → Release candidate → Run workflow**
and enable **Build and check the release without uploading packages or creating a draft**. Both runners
check the packages and put their file checksums in the run summary.

On 2 December 2026, the Windows and Linux runners completed this rehearsal at `858d0fc`. Both built
unsigned 0.2.0 ZIPs and verified their checksums. Windows also validated the WinGet, Scoop and MCP Registry
manifests. The run uploaded zero artifacts and skipped the draft and attestation job. The separate local
review ZIPs are from `612a19a`. Both revisions have the same application source, Rust toolchain and
dependency lockfile. [GitHub Actions run](https://github.com/skulitom/Agentbolt/actions/runs/46953476079).

Scoop 0.6.0 installed, upgraded and uninstalled the Windows app using a local bucket and the actual
candidate ZIP. It checked the archive hash and the original open question survived the upgrade and
uninstall. WinGet validated the manifest. The test host has local-manifest installation disabled.
A separate disposable Windows Server 2025 runner launched WinGet 1.11.510 under a standard account.
Installation of Agentbolt through WinGet and public distribution through Scoop, WinGet and the MCP
Registry remain open. [Hosted WinGet preflight](https://github.com/skulitom/Agentbolt/actions/runs/46965408777/job/143764838310).
[Package-manager checks](PACKAGE-612a19a.json).
