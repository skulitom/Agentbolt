# Google Antigravity

Antigravity connects to Agentbolt through its local MCP server. An agent can register, ask a question,
read your saved reply and use the Board tools. You answer in the Desk. The Sessions tab also lets you
find a conversation by title or ID and resume it with Antigravity CLI.

## Connect on Windows

With Agentbolt installed, run the following in PowerShell to add it to Antigravity's global MCP config.
This command uses the installed Agentbolt executable even if your Windows profile path contains spaces.

```powershell
agy mcp add agentbolt -- "$env:LOCALAPPDATA\Programs\Agentbolt\agentbolt.exe" mcp --client antigravity
```

In Antigravity CLI, open `/mcp` and refresh the servers. In the Antigravity App or IDE, open the MCP server
settings and refresh or reopen the client. Look for **agentbolt**. Its tools include `desk_register`,
`desk_ask` and `desk_answers`. To remove the registration, run `agy mcp remove agentbolt`.

If you use the App or IDE without the CLI, open its raw MCP config from Settings or Manage MCP Servers.
Add the following entry inside your existing `mcpServers` object. Replace the example executable path
with your actual installed path.

```json
"agentbolt": {
  "command": "C:\\Users\\YOUR_NAME\\AppData\\Local\\Programs\\Agentbolt\\agentbolt.exe",
  "args": ["mcp", "--client", "antigravity"]
}
```

The global file, `~/.gemini/config/mcp_config.json`, worked in the CLI, App and IDE. For a
project-only CLI setup, use `.agents/mcp_config.json` in the workspace. In CLI 1.5.22,
`agy mcp list` showed the global entry only. A chat started in the workspace connected to both
entries and registered with the Desk through each one.
For an isolated Agentbolt channel, `agentbolt clients --channel NAME` prints the matching
registration and removal commands.
[Google's MCP configuration guide](https://antigravity.google/docs/mcp).

## Find a chat or pick up a reply

- In **Sessions → Antigravity**, search by title or conversation ID. **Resume in a terminal** runs
  `agy --conversation <id>` in Windows Terminal. Details also offers a command to copy.
- The Desk requests up to 5,000 rows from `agy conversations list` about every 30 seconds while Sessions
  is in use. It looks for the standard Windows CLI at `%LOCALAPPDATA%\agy\bin\agy.exe`. Only conversations
  that this CLI lists are discoverable. Its “active” status means a conversation is open, so those chats
  appear under **Other open chats**. Antigravity message bodies and turn progress are outside this integration.
- An agent reads your reply through `desk_answers`. Automatic wake-up is unavailable. A question can offer
  terminal resume when the host supplies a valid conversation identifier with its MCP request. When the host
  omits that identifier, the Sessions tab can still find CLI-listed chats independently.
- Without a host session ID, the default identity belongs to the MCP process. For a dedicated agent
  that needs its own replies across restarts, add `--owner` and a unique stable name to **that agent's**
  server arguments. A global owner would share that identity across every chat using the entry.

## Verified on Windows

The PowerShell commands printed by the packaged `612a19a` CLI added and removed a global
Antigravity registration in a fresh profile. The executable path contained spaces and an accented
character. Running the add command twice kept one entry, and removal preserved an unrelated server.
[Package and host checks](PACKAGE-612a19a.json).

Antigravity CLI 1.5.22 asked a question using the standard registration above on a throwaway channel.
The tester chose **Test B** in the native Desk. The active CLI conversation then read **Test B** through
`desk_answers`. A second check used a dedicated owner across two MCP processes. Resuming that
conversation by ID retrieved the exact saved choice after the first CLI process had exited.
The latest Windows package repeated that round trip with CLI 1.5.22. The first process asked and
exited while the reply was pending. After the Desk saved **Test B**, a second process resumed the
same conversation ID and reported **Test B**. [Current package evidence](PACKAGE-612a19a.json).
In a fresh CLI 1.5.22 conversation, the CLI listed the exact ID while **Open chat** on the question
was disabled. If that happens, use **Sessions → Antigravity** in your normal Desk to find the chat.
Named test channels skip the Antigravity conversation list to keep ordinary chats out of test fixtures.

On December 2, 2026, Antigravity App 2.35.1 and Antigravity IDE 2.8.0 each connected to the
`f707dcc` Windows package in a fresh profile. Each client sent `server/discover` and `tools/list`,
received all 12 Agentbolt tools and cached their schemas. The IDE workspace contained only fixture
files and was marked trusted. The same synthetic server entry was present at both configuration
locations, so this check establishes client discovery without identifying which file took precedence.
An ask and reply initiated from each graphical client still need verification.
[Packaged-client evidence](PACKAGE-f707dcc.json).

On `612a19a`, the global and project files used different server names. The App discovered all 12
tools from the global entry during onboarding. In the IDE, the tester trusted the fixture
workspace, and the global entry returned all 12 tools. Project-entry discovery in the IDE
was still unobserved after 65 seconds. The CLI registered through both entries. Use the global
entry for the verified graphical setup. [Configuration checks](PACKAGE-612a19a.json).

A separate Windows Terminal launch passed the exact conversation ID to Antigravity. Google's first-run
terms and data-use prompt appeared before the transcript. Opening the intended transcript through
the Desk's **Resume in a terminal** button remains unverified.
[Candidate evidence](CANDIDATE-f7f28d7.json) · [Google's conversation commands](https://antigravity.google/docs/cli/conversations).
