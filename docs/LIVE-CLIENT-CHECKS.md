# Isolated live-client checks

These are synthetic test conversations, not messages to existing working chats. Each Agentbolt installation
uses a fresh non-main channel. No publication, merge, spending or external messaging is part of a test.

## Proposed conversations and messages

Create three temporary Codex chats named **Agentbolt test — active**, **Agentbolt test — idle** and
**Agentbolt test — finished**, plus one temporary Claude desktop chat named **Agentbolt test — navigation**.
The initial prompt explains that this is a transport test and instructs the agent to use only the isolated
Agentbolt connection, ask the synthetic question below, and stop after reporting the result. It must not
change files, publish, send messages outside these test chats, or treat the answer as permission for any action.

Question: **“Synthetic Agentbolt check: choose Test A or Test B.”** The tester selects **Test B** in the test
Desk. The delivered message must be labeled **“Synthetic Agentbolt test answer — no real-world authorization.”**
No real user preference is inferred from this value.

## Evidence to collect

For both hosts, inspect actual tool discovery and the full text/structured result, then check that **Open chat**
from the question and Agents row reaches this exact test conversation. Record whether Claude's MCP process
receives `CLAUDE_CODE_HOST_SESSION_ID`, whether it also receives the CLI session ID, and whether Codex actually
supplies per-call `_meta.threadId`; do not infer those transport facts from a unit test or a generated link.

For Codex, answer once while the test turn is active, once while the target is idle, and once after it has
finished. Let the real daemon invoke the configured queue command. Record receipt, retained durable answer,
and the original versus resumed sandbox and approval policy. Record a missing/unsupported host capability
as a failure or limitation, never as a pass from exit code alone. Keep automatic wake permission restricted
to explicitly marked codex-interactive test owners during this verification.

After collecting evidence, close/archive only these temporary conversations and uninstall/purge the fresh
test channel, including task, shortcut and per-user registration. Existing working conversations and the
main-channel installation stay outside the fixture.

Artem authorized this checklist through Desk answer `ask_8f5aedf0b2f55197` at 2026-10-18 21:32:13 UTC.

## Observed Codex results, 2026-10-18

The installed candidate at `e7e1ff0` ran on `client-1792359530619`. A byte-preserving stdio relay logged actual
host JSON-RPC; it supplied no session metadata. Codex Desktop 0.163.0-alpha.10.2 supplied per-call
`_meta.threadId`. All five tools had no `outputSchema`, and real calls exposed both full text and structured
results. The daemon invoked native Codex CLI 0.160.0, with no sandbox, approval or profile overrides.

| Case | Result |
|---|---|
| Idle, loaded chat | Pass. Desk answer at 21:41:38 UTC started the next turn, which read Test B and the exact synthetic note. |
| Answer during an active turn | Pass. Queued at 21:42:08 UTC; received after the original turn finished, in a new turn starting 21:45:51 UTC. |
| Completed, unloaded, unarchived chat | Limitation. Queue exited 0 at 21:43:05 UTC, but the chat stayed unloaded for over five minutes. A later explicit test follow-up could read the durable answer. That follow-up is not an automatic-wake pass. |
| Archived chat | Queue exited 1. The answer remained durable and was readable after unarchiving. |

The idle and active chats' original and automatically resumed `turn_context` records both specify
`danger-full-access` and approval policy `never`; equality was checked independently of the agents' reports.
This checks preservation of the tested policy, not every possible host policy configuration.
`CODEX-LIVE-2026-10-18.json` contains bounded trace summaries, trace hashes and those policy records.

Invoking Open chat on the unloaded chat's Agents row returned no Desk error, but no destination window appeared
on the isolated desktop and the target stayed unloaded. Correct visible navigation is therefore still
unverified. Claude Desktop runs in the main session and was not moved or controlled through the test desktop.
Its actual MCP environment and visible navigation still need a normal-session check.

The three temporary Codex chats were archived after testing. The project-only MCP override was removed.
The installed test channel uninstalled/purged successfully, including its task, registrations, shortcut,
programs and data; the main connection and global client configuration were unchanged.

## Packaged Codex CLI checks, 2 December 2026

Codex CLI 0.172.0 opened two chats in a disposable profile using a deterministic model on loopback.
The first chat registered and asked a question through the packaged `f707dcc` MCP server. Agentbolt
recorded the same chat UUID and project directory that the CLI used. The second chat had a different
UUID and was the more recently opened chat. Both CLI processes exited before the answer arrived.

On a separate Windows desktop, the first question showed an enabled **Open chat** button, and the
tester chose **Test B** in the native Desk. A new `codex exec resume <id>` process for the first chat
called `desk_answers` and received the original ask ID and saved Desk choice. Resuming the second
chat returned zero answers. Interactive `codex resume <id>` then rendered the first chat's unique
transcript marker, ask ID and **Test B** in a Windows pseudoconsole. The second marker was absent.
The loopback model supplied fixed tool calls. The installed Codex CLI managed the conversations.
The MCP server, daemon and Desk came from the Windows review package.

The installed Codex Desktop package `26.1120.6357.0` declares the `codex` protocol and contains
the `codex://threads/` route used by Agentbolt. The destination window after a Desk click still needs
direct observation. The terminal check used an explicit resume command. [Candidate evidence](PACKAGE-f707dcc.json).

On the current Windows binaries (`1a90dbc`), the tester expanded **Source and notifications** on
the original Inbox question and chose **Copy resume command**. The Windows clipboard contained
`codex resume` followed by the original chat's ID. After selecting **Test B** in the native Desk,
the fixture ran the copied arguments in an interactive Codex terminal in the recorded project.
The transcript displayed the original marker, ask ID and saved answer. The newer chat's marker
was absent, and its separate answer check returned zero results. [Current review package](PACKAGE-dd88039.json).

## Codex Desktop protocol destination

In two separate Windows profiles, Codex Desktop 26.1120.6357.0 displayed the intended conversation.
Each run created two native Codex CLI chats with distinct prompts and assistant replies using a
loopback model. The older chat asked through the packaged Agentbolt MCP server. Its saved question
identified the same UUID that Codex had assigned to it.

The tester skipped optional profile setup, then reopened the installed desktop app using the Windows
manifest's `--single-argument` and `codex://threads/<id>` arguments. The original assistant reply
appeared both times. In the second run, the original prompt and reply were separately visible in the
conversation pane. Neither marker from the newer chat appeared. Agentbolt's **Open chat** button still
needs an observed click through the default Windows handler. These runs launched the executable
directly to keep the profile isolated. [Package evidence](PACKAGE-dd88039.json).

## Opt-in Codex wake on 0.172.0

The packaged `1a90dbc` daemon delivered a native Desk answer to a **completed, unloaded** Codex
chat. The test used two disposable chats, a loopback model and a local Codex app server with a
private control socket. After the original CLI exited, the tester enabled wake for its owner under
**Settings → Agent preferences** and chose **Test B** in the Desk. Codex started one new turn in the
original chat. Its call to `desk_answers` returned the matching ask ID and choice. The new turn kept
the original read-only sandbox, approval policy and working directory even though the app server
had different defaults. Agentbolt recorded one accepted, unconfirmed delivery.

Separate CLI checks on 0.172.0 compared the host states below. Each model request contained a unique
marker so that receipt, timing and destination could be checked independently of the queue exit code.

| Chat at submission | Observed result |
|---|---|
| Completed and unloaded | A plain queue request returned success and the chat stayed unloaded during observation. With `--resume`, the chat loaded and processed its message. |
| Idle on the delivery app server | One new turn received the message with the original sandbox, approval policy and folder. |
| Active on the delivery app server | The running turn finished before the queued message reached the next turn. Its policy and folder matched. |
| Active on a separate app server sharing the fixture profile | The original server retained the chat. One turn received the message after the active turn finished. |
| Idle on that separate server | The first check found no new turn. With longer observation, the original server retained the chat and processed its message once by the 11.5-second sample. The sandbox, approval policy and folder matched. |
| Archived | The queue returned failure. The chat stayed unloaded and the model received no message. |

The official Windows CLI 0.160.0 accepted `queue --help` and rejected `queue --resume --help`.
Agentbolt uses plain queueing when that probe fails. [Package and fixture evidence](PACKAGE-1a90dbc.json).

## Claude Desktop in an isolated profile

Claude Desktop 18.19841.1 opened its **Get started** screen on a separate Windows desktop with fresh
profile directories and a disposable MCP entry. The recorder saw no server launch or discovery
request during the 38-second onboarding observation. Tool discovery, a Desk reply and the destination
of **Open chat** from a signed-in Claude Desktop Code session still need direct verification.

## Observed Claude Code CLI results, 2026-10-19

Runtime `10bc4ad` was built locally and run on `claude-wait-107156` in Anode session 4. Claude Code
2.1.302 used a strict temporary MCP configuration and a byte-preserving logging bridge to the real
server. Built-in tools, hooks and session persistence were disabled; only registration, asking and
answer reads were allowed. No host session metadata was injected by the fixture.

- Both fresh client processes used `server/discover` and discovered all twelve tools without an
  `outputSchema`. The complete JSON in text and structured results matched for every actual call.
- The first process registered, asked once, then requested `desk_answers` with `wait_ms: 600000`.
  It received Test B and the exact synthetic note after 53.862 seconds, following a native Desk click.
- The second process had a new CLI session ID and recovered the same answer in registration and a
  no-ID answer read. It did not ask again or act on the synthetic value.
- Both MCP processes inherited `CLAUDE_CODE_SESSION_ID`, with no `CLAUDE_CODE_HOST_SESSION_ID`. The
  Desk displayed Resume in a terminal. It was not invoked for these non-persistent print sessions.

[CLAUDE-LIVE-2026-10-19.json](CLAUDE-LIVE-2026-10-19.json) records timing, hashes, host metadata and
bounded results with bearer handles omitted. The fixture job exited 0; its processes stopped and no
Agentbolt window remained in the seat. The desktop lease was released. Automatic approval review
rejected cleanup of `C:\Users\artem\AppData\Local\Agentbolt\claude-wait-107156` before execution
with “blocked by policy”; the stopped data folder remains and removal was not retried another way.
No installation or per-user registration was created.

The full ten-minute timeout/background transition, Claude Desktop's actual environment/navigation and
live Reception/advisor workflow remain unverified. This fixture does not use the still-unused
authorization for the proposed temporary Claude Desktop navigation chat.

## Packaged Claude Code checks, 2 December 2026

With Agentbolt `f7f28d7`, Claude Code 2.1.333 completed a 600-second unanswered wait. In a separate
persistent conversation, the question's **Resume in a terminal** button opened the same chat in its
original project directory. The session ID, working directory and unique visible transcript marker matched.

Interactive Claude Code 2.1.334 requested a 300-second `desk_answers` wait. Its transcript recorded
the move to a background task after 120.1 seconds. The native Desk then submitted **Test B**. The
server returned after 153.375 seconds, the host recorded a task notification, and Claude reported
**Test B** in the same chat. No follow-up prompt was needed after the answer. The text and structured
tool results matched. The test used a throwaway channel, and the synthetic project history was purged.
[Candidate evidence](CANDIDATE-f7f28d7.json) · [Claude Code's MCP background behavior](https://code.claude.com/docs/en/mcp#automatic-backgrounding-of-long-tool-calls).
