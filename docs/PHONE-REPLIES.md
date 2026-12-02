# Phone replies

Phone replies are off until configured in **Desk → Settings → Phone replies**. They use your chosen
HTTPS ntfy server, two private topics and access tokens. Nothing creates an account, subscribes your
phone or opens a network listener. The existing count-only push is a separate setting.

Configure the server's access controls before enabling:

- A questions topic that only your Desk account and phone subscriber can read. The Desk publishes here.
- A different replies topic that the Desk can read. Deny anonymous reading **and publishing** on both topics.
- A Desk account token with read/write permission on both topics.
- A separate phone publisher account/token with write permission only on the replies topic. This token
  travels inside action buttons; do not use an administrator token for it.

Enter the HTTPS origin (no path), both topic names and tokens in Settings. Subscribe to the questions
topic in the ntfy app using an account allowed to read it. Blank password fields preserve saved tokens;
**Disable and forget credentials** removes them. Changing the server requires both credentials again.
The Desk does not return saved tokens through its status response. Credentials live in the local
user's database; this is the same-user trust boundary described in the README, not protection from
other programs already running as that user. Keep database backups private.

Before sending, and once a minute while enabled, Agentbolt checks both topics' ntfy authentication
endpoints: anonymous reads must be refused and its configured account must be accepted. It never
publishes an anonymous probe. Publishing ACLs remain the server administrator's responsibility.
All requests use HTTPS, refuse redirects, have deadlines and bounded response sizes. Errors shown
in the Desk contain no upstream response bodies, credentials or answer tokens.
If the system clock moves backward, the previous protection check is treated as unknown and must be
repeated before another question can be sent.

Questions include the owner, full question, suggested answer, options, evidence, deadline and stable
ask ID when this fits the phone message. Reversible choose/approve questions with at most three short
options receive buttons. Irreversible decisions, long questions/options, text and forms direct you to
the Desk. No truncated question has actionable buttons. This preserves the existing restriction on
notification tokens: they are same-user credentials, not a stronger identity check for irreversible work.

Questions respect owner mute, notification pause, priority and the ten-minute owner interval. P2 waits
until due within two hours. At most one new question is published per minute globally. Messages request
ntfy's low priority; keep the app's corresponding notification channel silent. The phone OS and any
custom channel settings control the final sound behavior. [ntfy publishing reference](https://docs.ntfy.sh/publish/).

A button sends a single-use token to the protected reply topic. The daemon verifies its MAC, saves the
receipt and polling checkpoint in one transaction, then starts the installed Desk with only the receipt
ID. The Desk consumes it through its verified pipe. Neither the MCP pipe nor the network worker can
write a human answer. Phone and Windows-toast tokens have different purposes and cannot substitute
for one another. Another answer, cancellation, disabling/reconfiguring phone replies or seven days'
expiry invalidates an outstanding token. Replays cannot change an answer.

The tap confirms only that ntfy accepted the reply. Wait for **Answer recorded** on the questions topic
to know the Desk committed it. A closed/expired question gets a rejection acknowledgement. Receipts
already saved locally survive a restart; a failed Desk start is retried. Unknown/invalid tokens are
ignored. Publication may repeat after an uncertain network failure; repeated buttons remain single-use.
Sequence IDs let supporting ntfy versions replace retry notifications.

Remote messages still depend on the ntfy server's retention period. If the PC stays offline beyond that
period, a phone reply can expire before Agentbolt reads it; the question remains answerable in the Desk.
Oversized/truncated reply history stops advancement and shows an error rather than silently skipping it.
[ntfy subscription API](https://docs.ntfy.sh/subscribe/api/). Refresh phone status in Settings to see the
last protection check, publication, reply check and pending receipts.

## Isolated service validation

On December 2, 2026, a private ntfy 2.38.3 server ran on loopback with persistent message storage.
It denied anonymous reads on both topics (HTTP 403), allowed the Desk account to read both, and
allowed the subscriber to read the questions. The phone publisher could post its button action and
received HTTP 403 when checking read access to the replies topic.

The Windows MCP client submitted a reversible question. With the daemon stopped, a scripted subscriber
used the notification's **Test B** HTTP action twice. Both taps survived an ntfy restart. After the
daemon resumed, the packaged Desk recorded one answer. The originating MCP owner read **Test B** and
the subscriber received **Answer recorded**. A second run withdrew the question before the taps.
The Desk kept it cancelled, saved zero answers and sent a rejection acknowledgement.

ntfy can replay earlier messages from the same second as its polling marker. Agentbolt now remembers
up to 501 recent message IDs with the receipts. On a repeat-only poll it keeps the last marker. Both
live runs kept the checkpoint on the second tap. Existing stores resume from their saved message ID.
[ntfy 2.38.3 cache implementation](https://github.com/binwiederhier/ntfy/blob/v2.38.3/message/cache_sqlite.go).

The packaged daemon refused the fixture's private certificate and published nothing. The positive
runs used the packaged CLI and Desk with a disposable daemon build that trusted the fixture CA.
The setup helper saved credentials through the core settings function before daemon startup. A
publicly trusted deployment, setup through its Settings screen and a physical handset still need validation. [Core and mock checks](EXPANDED-VALIDATION.md).

## Android notification actions

On an Android 14 emulator, the signed ntfy 1.25.2 app subscribed to a private test topic.
Android placed the question under **Silent** and showed **Test A** and **Test B** on the same
notification. Tapping **Test B** saved exactly one answer. The requesting agent retrieved it,
and the phone showed **Answer recorded: Test B** with the original question ID.

In a second run, the question was withdrawn after Android displayed its buttons. Tapping **Test B**
then produced **This reply was not applied** on the phone. The Desk saved zero answers.
Both runs used the packaged CLI and Desk. A test build of the daemon trusted the private
certificate authority. The emulator ran with audio disabled. Physical-device sound, background
delivery and a deployment with a publicly trusted certificate remain open. [Package evidence](PACKAGE-612a19a.json).
