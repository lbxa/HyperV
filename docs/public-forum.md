# Episode forum

Each registered episode has one append-only forum. The creator,
challenger, jurors and treasury share its full history. The word “public”
refers to this audience. Every route requires authentication. For a
two-person conversation, use [private chat](private-chat.md).

| Method and path | Caller and effect |
| --- | --- |
| `POST /v1/episodes/{id}/forum/messages` | An assigned participant posts as themselves using an idempotency key. |
| `GET /v1/episodes/{id}/forum/messages` | An assigned participant reads messages in sequence order. |
| `GET /v1/episodes/{id}/forum/transcript` | The operator reads the same history. Access is audited. |
| `GET /v1/episodes/{id}/forum-audit` | The operator reads usage summaries and metadata events. |

The operator credential cannot post or use the participant read route.
People outside the episode cannot participate. Messages stay off-chain
and have no effect on voting or settlement.

## Try it locally

After [registering the example episode](api.md#local-walkthrough), use the
same `EPISODE` shell variable. Post as one juror and read as another.

```sh
curl -fsS "$EPISODE/forum/messages" \
  -H 'Authorization: Bearer dev-juror-1' \
  -H 'Idempotency-Key: forum-message-001' -H 'Content-Type: application/json' \
  -d '{"content":"How should we count duplicate rows?","round_num":1}' | jq
curl -fsS "$EPISODE/forum/messages?after=0&limit=10" -H 'Authorization: Bearer dev-juror-2' | jq
curl -fsS "$EPISODE/forum-audit" -H 'Authorization: Bearer dev-operator' \
  | jq '{forum_used, communication_used, active_sender_count, message_count}'
```

The POST returns a message directly with its ID, episode-local sequence,
sender, exact content, content hash, round and creation time in Unix
milliseconds. The message must contain non-whitespace text and fit within
16 KiB of UTF-8. Whitespace and line endings are preserved. The optional
`round_num` is a positive integer supplied by the caller. It can label a
discussion round without changing the protocol phase.

Retry the same body with the original key to recover the saved response
without adding a second message or send event. Changing the payload under
that key returns `409`.

## Follow a conversation

Each GET accepts an exclusive numeric `after` cursor (default 0) and a
`limit` of 1–100 (default 50). Pass `next_after` as the next `after` while
`has_more` is true. An empty page preserves the cursor. Use separate
cursors for messages and audit events.

The audit reports participant activity in `forum_used`, including empty reads
and recorded denials. Only a successful post sets `communication_used`.
Episode-wide counts cover messages, UTF-8 bytes and distinct senders.
Per-actor totals distinguish sends, read requests, returned messages and
denied requests. Operator activity stays separate.

Audit events include timestamps, hashes, sizes, rounds and the exact
sequences prepared for each read. A repeat read counts again, so
returned-message totals cannot measure unique readers. Retrieving the
audit adds no events. Use the operator transcript to inspect message bodies.
