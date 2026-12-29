# evl — reviewer server: one loop for the connections that owe no page

Row = `.agent/deferred.md` "Reviewer server under a connection flood" (security review SEC2 F7). Tier: shell (Intent's trusted software: sockets), fixture-gated, no theorem; severity = availability on one host, no confidentiality or custody effect. Gate = `just ci evl`.

Cause: `serve.rs` accepted a connection only once one of 32 slots was free → 32 idle connections a 50 ms grace = 640 a second; above it the kernel's accept queue (std's fixed 128) fills, a SYN is dropped, its connect waits out the 1 s retry.

Predicates (carriers = `rust/ckc/tests/ui_socket.rs`):
- E1 no connect retry: 8 clients × 125 connects, 8 ms apart (1,000 a second), each silent + open for 400 ms → every connect ends < 1 s, a signed-in page during it < 1 s. Bench `.agent/archive/bench/ui-slots flood`: max <= 1 s behind 1,000 reconnecting clients.
- E2 a head in pieces: a signed-in GET whose head comes in three segments, the last cut inside the closing CRLF CRLF → its page; a decision whose body (14 KB) comes after its head, in two → recorded; a body that the transport checks refuse is never waited for.
- E3 head cap: 64 KiB without a blank line → 400 at once, the connection closed; the loop holds <= 64 KiB a connection before sign-in.
- E4 file limit: 80 connections to a server allowed 28 files (fewer than 32 idle ones: the cap alone never makes room) → the server lives + takes newcomers (<= 40 of the 80 stay open); the clients gone, a signed-in page = 200. Out of files with no connection to give up → the server ends.
- E5 up to 32 idle connections stay, however many come at once. Unchanged (existing cases, unedited): the 10 s head deadline, 32 idle connections past their 50 ms grace, the oldest going first, a refusal whole for a client that sends an unread body or never closes, no body byte before the gate, a page load on a thread of its own.
- E6 32 signed-in requests with a stalled body → a 33rd waits, until one of them ends; 561 of them → 512 connections open; all gone → the server answers.
- E7 no connection open → the loop makes no wait of its own (a blocking accept); one silent client for 1 s → < 500 waits, < 0.2 s of CPU time.
- E8 unit tests of one connection's steps (`serve.rs` `tests`): the lingering close ends at 128 KiB, its time or its client's end; a refusal past both socket buffers goes out whole as its client reads it, with a deadline of its own; a head ends at its cap, a reset connection at once, its half head unread; `parse` reads to the end of its input + joins repeated Cookie headers; `surplus` = the drop rule over ages.

Rulings:
- std alone: no `poll` crate, no `unsafe` → one thread sweeps nonblocking sockets, 0.5–10 ms between two looks while nothing moves, a blocking accept while no connection is open.
- The loop decides one question of a request: does it pass the gate. A signed-in one goes to a thread (<= 32 at a time, the others in order) that reads the body, answers, hands the connection back for the lingering close. `parse` stays as it is, run on the whole head: it reads the end of its input as the end of the headers.
- Order in a sweep = accept all → look at each → hand the signed-in ones over → drop: a request that has come is never dropped.
- 512 open connections in all; at the cap (or out of files) the longest-idle half goes, its grace over or not.
- Kept from contract sec2 F4: 32 idle + 50 ms (a 10 ms or 0 ms grace dropped the reviewer's own requests under a flood).