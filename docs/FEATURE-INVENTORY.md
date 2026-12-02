# Full-plan feature inventory

**2 December 2026.** The 0.2.0 candidate implements the v4 plan through M7, local session search,
automatic agent access and Antigravity support. The unsigned `612a19a` review archives include the
Windows uninstall cleanup fix. The earlier `1ce409b` binaries have their own 72-hour run.
[Package evidence](PACKAGE-612a19a.json) · [Release backlog](../NEXT.md).

The observations below name the build or host where that distinction affects the result. Earlier
checks cover workflows that have yet to be repeated on the candidate.
[December integration checks](CANDIDATE-f7f28d7.json) · [Earlier focused checks](EXPANDED-VALIDATION.md).

| Requirement | Implementation | Observations and remaining work |
|---|---|---|
| M0 workspace, IPC, separate daemon and Desk, Linux CLI/MCP | Workspace manifests, channel isolation, daemon lifecycle and installer | Windows workspace and shipped Linux targets passed tests, Clippy and dependency checks. Both packaged CLIs advertised all 12 tools on both supported MCP revisions. [Package evidence](PACKAGE-1a90dbc.json). |
| Fast Desk opening | Supervised hidden Desk and visible Inbox polling | Four of five process-cold windows met 300 ms on `612a19a`. All five inboxes appeared within 624 ms. Ten direct warm reopens showed the window within 24 ms and the Inbox within 87 ms. The hidden app averaged 0.29% of one CPU core over ten minutes. [Candidate measurements](PACKAGE-612a19a.json). |
| Open the originating chat | Immutable ask provenance, validated desktop links and CLI resume commands | Claude Code reopened the originating transcript and project. On `1a90dbc`, the command copied from the Desk reopened the original Codex CLI transcript and its saved answer. Codex Desktop displayed the requested chat using its protocol arguments. Full Windows activation from the Desk to Codex Desktop and Claude Desktop remains open. [Host-by-host results](LIVE-CLIENT-CHECKS.md). |
| Session discovery, search and running state | Local metadata, bounded message indexing and an activity indicator | The packaged Desk showed a native Codex turn while it ran, collapsed it into history after exit and found its exact thread ID using an assistant-message keyword. The running card stayed static with reduced motion. [Session observations](SESSIONS.md#windows-observations-on-the-release-candidate). |
| Direct Inbox and priority/deadline ordering | Paged Inbox, digest migration and legacy wire compatibility | Two 0.1 MCP clients stayed connected through upgrade. A held question moved to the Inbox once, an older answer kept its details, and a surviving client retrieved the new Desk answer. A separate installer check preserved schema 13 data through migration to schema 15. [Upgrade evidence](PACKAGE-612a19a.json). |
| Owner caps, deduplication, defaults and automatic registration | Three open asks per owner, durable names, reversible defaults after display | The workspace suite exercises cap, deduplication and deadline boundaries, including re-registration and pending-owner migration. |
| Batch answers, Not needed, mute and notification batching | Atomic batch answers, saved mute deadlines and per-owner notification cooldown | On `612a19a` the tester answered one owner's question with the keyboard, then dismissed the next owner's question through **Other actions → Mark as not needed**. Both owners received the intended results. Earlier native checks covered batch submission and a saved mute surviving restart. Normal-desktop notification appearance and actions on the current build remain open. [Keyboard checks](PACKAGE-612a19a.json) · [Mute checks](PACKAGE-f707dcc.json) · [Batch checks](PRODUCTION-READINESS.md). |
| Durable answers, evidence, question and delivery history | Core store; owner-scoped reads and cursors; Desk History/search, Inbox paging and delivery browser | Large answers/history, restarts, paging under mutations and retention |
| Agent access and settings | Searchable Agents and Agent preferences, chat and mute controls, automatic registration and available names | On `f707dcc` a new client received its requested available name immediately, posted a question, and received the same ID for a retry. Its existing connection and name worked after the daemon restarted. |
| Drafts survive hiding, upgrade and page navigation | Atomic draft storage and reconciliation after reopening | Packaged `f707dcc` preserved a draft during upgrade. Earlier native checks exercised paging and shutdown. Upgrading from the original 0.1 Desk still requires closing that window after saving any unsent work. |
| Tray, scheduled start, restart and rollback | Tray lifecycle, task ownership and warm-Desk coordination | Three immediate reinstalls and the expanded install, rollback, crash recovery and uninstall checks passed on `f707dcc`. The current binaries still need their 72-hour run. |
| Same-user boundary, separate answer pipe and single-use tokens | IPC image/path checks, protected discovery and Desk handlers | The October review identified two working-copy scanner findings. Both fixes have regression coverage. December package checks covered Windows junction and denied-directory behavior. The fixes still lack a second independent review. [Review scope](SECURITY-EXPANDED-2026-10-19.md). |
| Silent notifications and count-only phone push | Daemon toast/ntfy, eligibility rechecks and handler warning in Desk | Five Windows notification URL opens showed the same resident Desk on `612a19a`. The expected question and answer control were visible. Actual silent popup and button observations are from the earlier `0229139` build. [Current package](PACKAGE-612a19a.json) · [October observations](NORMAL-DESKTOP-2026-10-19.json). |
| Codex delivery and host policy | Opt-in wake on supporting CLIs and durable checkpoint reads | The packaged daemon resumed a completed chat on CLI 0.172.0. Active and idle chats on both the receiving Codex app server and a separate server processed their messages with the original policies. [Live-client results](LIVE-CLIENT-CHECKS.md). |
| Local session search and Antigravity | Sessions searches local Codex/Claude content and inventories CLI-listed Antigravity titles and IDs | A packaged native search found an older Codex title and a Claude message-only match. On `612a19a`, Antigravity CLI recovered a saved answer by conversation ID. Its App and IDE each discovered all 12 tools through global registration. Graphical asks and the visible Antigravity resume handoff remain open. [Search evidence](CANDIDATE-1ce409b.json) · [Antigravity results](ANTIGRAVITY.md). |
| M2: Claude long wait and durable dispatcher/next-run recovery | Configurable ten-minute waits, owner checkpoint reads, relay handoffs and the `relay-notes` adapter | The ten-minute foreground timeout, interactive background reply and fresh-process owner recovery passed in Claude Code. Claude Desktop and live dispatcher rollout remain open. |
| M3: baseline, noise, latency, one-click answers, deadlines, backlog, collisions and verdict | Core `metrics.rs`; Activity tab; submitted-ask noise denominator; first-shown one-click denominator with retained draft interaction evidence; fixed first-14-day observation; immutable baseline | Focused measurement/migration and native direct/edited/restored-draft checks pass; real baseline/adoption, session go-ahead checks where required, and Artem's verdict remain open. [Methodology](ADOPTION.md) |
| M4: explicit working-copy allowlist and exclusions | Desk configuration and reviewed FOCUS import, bounded read-only Git scans, metadata checks, exclusions and allowed linked worktrees | The Windows package passed the ordinary, junction and denied-directory cases at both PR and merge stages. Live repository configuration remains open. |
| Dirty/unpushed/agent holds and PR/merge checks | Core `holds.rs`; complete collision scan with bounded result pages; leases; conservative submodule holds; `holds` and `pr-check` commands | Scanner/glob/lease regressions and actual authorized workflow integration |
| M5: roles/who/doing and matching work at registration/request creation | Core `board.rs`; profile preservation/clearing; public agent IDs, lease ceilings and lapse visibility | Routing/matching, multi-session and lease-boundary cases |
| Routed/threaded/deduplicated messages, references and reads | Board post/read; cursor reads; safe references; immutable sender machine; searchable Desk Board pages | Origin survives sender expiry/retries in focused checks; native remote/unknown copy-only controls, local links and OS clipboard round trip pass. Actual cross-machine use remains open |
| Atomic claim, lease, fencing, cap and terminal outcomes | Board claim, renew, release, complete and cancel operations | Three MCP clients on `612a19a` produced one concurrent winner, recovered a claim after a daemon crash, rejected completion by the former claimant and showed the result to the requester. Cross-machine use remains open. |
| M6: protected phone questions and one-time replies | Private ntfy 2.38.3 and the packaged Desk exercised offline recovery, repeat taps and cancellation with a fixture CA. [Scope and results](PHONE-REPLIES.md#isolated-service-validation). | Deployment with publicly trusted TLS, credential entry on that deployment and physical handset behavior |
| Beads linkage | CLI exact-issue importer creates a linked deduplicated Board handoff; issue identity survives matching titles; write-command and auto-push restrictions passed to Beads | Real Beads 1.3.1 CLI/import/export cases pass in an isolated Windows embedded database; other versions and external configurations remain unverified |
| Claude plugin and integrations | Decision and coordination skills, 12-tool catalog and distribution manifests | Claude Code 2.1.334 passed all 18 plugin-enabled runs across six scenarios with mocked tools. The current plugin changes only pinned README links from the evaluated archive. Hosted acceptance remains open. |
| M7: other machines | SSH-key relay, host-specific config and command shell, verified host keys, MCP-only operations, remote identity, origin-aware evidence and safe-read reconnection | Encrypted loopback, authentication, identity, reconnect/uncertain writes and capacity pass. Local Command Prompt/PowerShell/sh launch and PowerShell Unicode checks pass; actual cross-machine deployment remains open |
| MCP content and discovery | Full text mirrored in structured content and shared host-aware schemas | Both packaged CLIs passed discovery on MCP 2025-06-18 and 2026-07-28. Claude Code returned matching text and structured answers. Antigravity App and IDE cached the schemas. Rendering in each graphical client remains open. |
| Copy references/reports and expand sections accessibly | Native clipboard feature enabled; header adapter handles explicit Expand/Collapse using the actual widget ID | Windows Unicode paste, file/session copy, JSON export and Board/Activity accessibility actions pass; focused regression covers independent same-title headers, repeated actions and disabled controls |

## What implementation does not establish

- No real phone credentials, external SSH account, monitored working copy, dispatcher schedule, baseline or
  adoption period was configured during this work. Those rollout steps have their own external state.
- Dispatcher charter/notes changes belong to the authorized dispatcher workflow. The repository contains
  the adapter and instructions; the live Compass files were not edited. Host-required approvals still
  happen in the originating session. Activity latency measures a recorded answer, not that separate approval.
- Protected phone replies support reversible choose/approve questions with at most three short options.
  Other questions open the Desk. This preserves the plan's token trust restriction; a phone token is not
  stronger authority for irreversible work. Topic write protection also requires correct server ACLs.
- Submodule content is not scanned outside the explicit allowlist. Parent gitlink paths and descendants
  are held conservatively. An excluded subtree makes its containing source unscannable. Unknown is never
  clearance, including missing upstreams, bounded-output overflow and invalid scan times.
- Cancellation, migration, confirmed relay delivery and exact-ID reads retain their distinct semantics.
  Pagination does not consume answers, create permission or authorize a PR action.
- The 14-day adoption comparison and outside traction criteria require actual elapsed observation after
  rollout/publication. Merely implementing their measurement or distribution interface cannot satisfy them.

The named product features now have implementations. Focused core/CLI/MCP/Git checks have begun and
found fixes recorded in the validation report. Historical native synthetic 60-item paging/search and
draft-navigation checks passed; Board sections, delivery browsing and working-copy configuration
remain directly reachable with long lists. Claimant details are resolved independently of directory
paging. Activity distinguishes periods before stored history from observed zero activity.
Isolated release validation resumed in December. The current review packages are unsigned.
Signing is deferred for 0.2. The public MIT repository carries the intermediate source.
