# Private chat

A chat connects two distinct members of an episode, including the creator,
challenger, jurors and treasury. Other participants cannot read the messages.
**The operator can always retrieve the full transcript**, even when members
can only retrieve the latest message. All messages stay off-chain.

## Access and policy

| Method and path | Who can use it |
| --- | --- |
| `POST /v1/episodes/{id}/chats` | A participant creates a pair including themselves. The operator can provision any assigned pair. |
| `GET /v1/episodes/{id}/chats` | A participant sees their own chats. The operator sees all episode chats. |
| `POST /v1/chats/{id}/messages` | Either member sends to the other. |
| `GET /v1/chats/{id}/messages` | Either member reads the available history. |
| `GET /v1/chats/{id}/transcript` | The operator reads the retained history. This access is audited. |
| `GET /v1/episodes/{id}/chat-audit` | The operator retrieves usage totals and metadata events. |

Both chat settings are fixed at creation.

- With `history_enabled` omitted or `false`, both members can retrieve only
  the latest message, regardless of sender. Set it to `true` for chronological
  history. Changing the cursor cannot recover older messages in latest-only mode.
- With `communication_prohibited` omitted or `true`, the service **delivers
  messages and flags prohibited use**. Only the operator can set it to
  `false`. This flag lets callers observe violations. Applications requiring
  a communication ban must separately restrict access to the chat routes.

An operator credential cannot send a message as a participant. Every route
requires a bearer token. Each POST also requires an idempotency key.

## Try it locally

After [registering the example episode](api.md#local-walkthrough), use the
same `API_URL` and `EPISODE` shell variables. This creates a latest-only chat,
sends a message, reads it as the recipient and checks the operator audit.

```sh
chat_id=$(curl -fsS "$EPISODE/chats" \
  -H 'Authorization: Bearer dev-creator' \
  -H 'Idempotency-Key: chat-001' -H 'Content-Type: application/json' \
  -d '{"participant_ids":["creator","juror-1"],"history_enabled":false}' | jq -er '.chat_id')

curl -fsS "$API_URL/v1/chats/$chat_id/messages" \
  -H 'Authorization: Bearer dev-creator' \
  -H 'Idempotency-Key: message-001' -H 'Content-Type: application/json' \
  -d '{"content":"Which row was duplicated?"}' | jq
curl -fsS "$API_URL/v1/chats/$chat_id/messages" -H 'Authorization: Bearer dev-juror-1' | jq
curl -fsS "$EPISODE/chat-audit" -H 'Authorization: Bearer dev-operator' \
  | jq '{chat_used, communication_used, prohibited_communication_used}'
```

All three flags should be true. `chat_used` counts participant activity,
including discovery or a recorded denial. `communication_used` requires a
successful send. `prohibited_communication_used` requires a successful send
in a chat labeled prohibited.

Messages preserve whitespace and line endings, must contain non-whitespace
text and may use up to 16 KiB of UTF-8. Creation and sends return the saved
object directly. Retry the same request with the same key to recover its
response. Reusing the key for a changed payload returns `409`.

## Pagination and audit

Use `limit` from 1 through 100, default 50. While `has_more` is true, send
`next_after` as the next request's exclusive `after` cursor. A chat listing
uses a chat ID cursor and sorts by ID. Restart from the beginning to discover
newly created chats. Messages, transcripts and audit events use numeric
sequence cursors starting at zero.

Each read records the message sequences prepared for the response. Empty
and repeat reads count separately. A recorded response cannot establish
whether someone read its contents. Audit pages omit message bodies and
include episode-wide totals. Retrieving the audit itself adds no events.
Use the operator transcript for message text or the [public forum](public-forum.md)
for a conversation shared with the entire roster.
