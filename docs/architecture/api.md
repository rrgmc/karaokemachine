# The HTTP API

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

The API is `axum` + `tokio`, and it speaks JSON. **The default bind is `0.0.0.0:8177`**, because a
phone acting as the remote is the intended use. A machine nobody can reach is the broken case rather
than the safe one.

**`km_api::routes::SURFACE` is the route table in code**, and it is the index. This file does not
keep a second copy. A hand-written list of fifty routes goes stale between the day it is written and
the day somebody trusts it. Three tests hold the surface to `SURFACE`:

- one drives a request at every entry;
- one asserts that every path under `/admin/` refuses a tokenless caller, and every path outside it
  does not;
- one checks the table's own shape.

So the answer to *what routes are there?* is one `grep`, and the answer to *is that still true?* is
`cargo test`.

The areas it covers are discovery and connect, and songs: search, one song, lyrics, export and the
printed book. They also include the queue, transport, settings, mics, audio outputs and SoundFont
banks. Then come wallpapers, the machine's name, demo mode and packages. Last are admin login,
password and sessions, the debugging switch, and a WebSocket at `/api/v1/events`. `DEBUG_SURFACE`
holds the two routes mounted only in debugging mode.

**`GET /api/v1/demo` and `PUT /api/v1/admin/demo` are the same resource in two prefixes.** Every
read/write pair here now uses that arrangement. Reading is a guest's business, and switching it on is
an owner's. See the decision in
[`api-and-network.md`](../decisions/api-and-network.md#turning-demo-mode-on-is-an-owners-act-knowing-it-is-on-is-not).

**A third path sits beside them: `POST /api/v1/demo/start`, and it is public.** It starts one song
rather than a mode. The reasoning is
[`Starting one demo song is anybody's`](../decisions/api-and-network.md#starting-one-demo-song-is-anybodys-turning-demo-mode-on-is-not).
It is a path of its own rather than a third method on `/demo`. `POST /demo` would read as creating
demo mode, and the `PUT` already does that with a body.

**A new route needs nothing listed anywhere.** The prefix it is declared under is the whole of its permission. Adding a row to `SURFACE`
is what puts it in the sweep.

**A fourth, `PUT /api/v1/admin/demo/delay`, sets how long the quiet has to last.** It is a route under
the switch rather than a field in its body. `PUT /admin/demo` is *for tonight or for good*, and a
delay is always written down. The argument is
[`The demo delay is a route of its own`](../decisions/api-and-network.md#the-demo-delay-is-a-route-of-its-own-and-it-is-always-written-down).
It is where `Controller::set_demo_delay` and `MAX_DEMO_DELAY_SECS` live. Past the cap it answers 400
rather than clamping.

**`PUT /api/v1/admin/playback/end-on-silence` says whether a silent tail ends a song**, and
`GET /api/v1/playback/end-on-silence` reads it. `Controller::set_end_on_silence` writes
`playback.end_on_silence` and sends `Command::SetEndOnSilence` to the player. The argument is
[`Ending a song on silence is a route of its own`](../decisions/api-and-network.md#ending-a-song-on-silence-is-a-route-of-its-own-and-it-is-always-written-down).

**`PUT /api/v1/admin/playback/adjust-recordings` says whether a recorded song changes key and
tempo**, and `GET /api/v1/playback/adjust-recordings` reads it. The pair has the shape of the pair
above. `Controller::set_adjust_recordings` writes `playback.adjust_recordings` and sends the player
nothing, because a song takes its stretcher when it loads.

**`PUT /api/v1/admin/evening/keep` says whether the evening outlives the machine's process**, and
`GET /api/v1/evening/keep` reads it. The pair has the shape of the pair above.
`Controller::set_keep_evening` writes `singers.keep_evening` and brings `evening.json` into line.
[`The evening a machine keeps`](persistence.md#the-evening-a-machine-keeps) has the file.

**`GET /api/v1/updates` says whether a newer release is out**, and three owner routes act on it.
`POST /api/v1/admin/updates/check` looks now, on a thread of its own, and answers at once with
`checking` set. `PUT /api/v1/admin/updates/automatic` moves the daily check, which
`Controller::set_update_check` writes as `updates.check`. `PUT /api/v1/admin/updates/skipped`
hides one version. Each answers the same `UpdatesDto`. `supported: false` is a host with no checker,
and the default every `Controller` gets. The checker is `km-updates`, over the shared
`update-check` crate. The decision is
[`The machine and the remote say when a newer release is out`](../decisions/distribution.md#the-machine-and-the-remote-say-when-a-newer-release-is-out).

**`PUT /api/v1/admin/linked-packages` says whether the machine takes linked packages**, and
`GET /api/v1/linked-packages` reads it. Both answer `enabled` and `folder`, which is `unset`,
`missing` or `ready`. The folder's path is in neither answer, and the request takes `enabled` alone.
`Controller::set_linked_packages` writes `linked_packages.enabled` and scans the packages again.
The path is not under `/packages/`, where it would take the place of a package whose id is
`linked`.

**`PUT /api/v1/admin/linked-packages/folder` names the folder**, with `{"dir": "<path>"}`, and `GET`
on the same path reads it. Both are admin, and both answer `dir` and `folder`. A blank `dir` or
`null` names none. `km_api::machine::linked_folder_typed` refuses a relative path with a 400, on the
machine, so the HTTP route and the in-process page refuse the same paths.

**`PUT /api/v1/admin/display/window-menu` says whether a Windows or macOS window shows its Menu
button**, and `GET /api/v1/display/window-menu` reads it. Both answer `enabled` and `available`.
`available` is false where the machine draws no such window, and a page then draws no switch.
`Controller::set_window_menu` writes `display.window_menu` and tells the display nothing. The window
reads the stored value when the mouse moves.

**`NowPlaying::adjustable` is what a client reads, and not the kind.** It is true for a MIDI song,
and for a recorded song the machine gave a stretcher. `transpose_available` and `tempo_available`
carry it on the wire. `km_api::machine` names `MAX_TRANSPOSE`, `MIN_TEMPO_RATIO` and
`MAX_TEMPO_RATIO`, so a client clamps to the range `PUT /settings` accepts.

**`GET /api/v1/announcement` and `PUT /api/v1/admin/announcement` are one resource in two prefixes
as well.** The `PUT` takes `enabled` and `length_secs` together and always writes both down, so it
has no `persist` and no second route under it. It answers 400 for a length of zero or one above
`MAX_ANNOUNCEMENT_SECS`. The decision is
[`The machine announces a song before it starts`](../decisions/interface.md#the-machine-announces-a-song-before-it-starts).

**A song held behind its card reports `transport: stopped` with `now_playing` set.** `Machine::start`
loads the song and withholds `Command::Play`, and `Machine::settle_announcement` sends it from the
`km-poll` thread when the hold is over. `song_started` goes out when the song is loaded, which is
when the queue changed. The arithmetic is `machine/announce.rs`. The hold is the card's length less
the time to the song's first line. A song with no word times waits for the whole card.

All three writes are **synchronous**, unlike every other route that can result in a song starting.
`PUT /demo` and `PUT /admin/demo/delay` move a deadline, and `POST /demo/start` sets
`State::demo_once`. Either way, `Machine::poll` on the `km-poll` thread starts the song up to 50 ms
later. So neither needs `ops::off_runtime`: the work that could block a runtime thread is already off
it by construction.

For the trigger, that is not only an economy but a correctness property. Every demo start happens on
that one thread. That makes `maybe_start_demo`'s check-then-start safe, with no lock spanning the
load. A start issued from a request thread would race it into loading two songs.
`arm_demo(DemoEvent::Somebody)` clears `demo_once`. That call is both the attempt that spends it and
the deliberate act that cancels it.

`POST /transport/skip` reaches that same flag on a machine with an empty deck and the mode on. That
makes it the fourth write that can end in a demo song starting. `Machine::transport` arms `Somebody`
before the match and sets the flag inside it. The arrangement rests on that order: the arm clears a
pending trigger, so the arm would wipe a flag set any earlier.

The wire gained `OriginDto::Demo { number }`, a third variant on `now_playing.origin`. It carries no
`entry_id`, because nobody ever queued a demo song. Every client in the workspace parses `km_api::dto`
types directly rather than mirroring them. So the compiler checks the addition, rather than a parse
failing silently somewhere.

**A route may have two widths and one id.** `GET /audio/soundfonts` answers with the nine banks the
machine offers. When asked `?all=true`, it answers with the whole sixty-odd-row survey. It is the same
`audio.read`, with no second entry in `SURFACE`. What changes is how much of one answer is drawn,
rather than what a caller is allowed to do.

Query parameters are `Deserialize` structs without
`deny_unknown_fields`. So a client built against a later version can pass a key this one has not
heard of, and still get its answer.

## Access: six levels, one predicate

**The admin permission is the URL.** `routes::needs_admin_token` tests the request path against
`/api/v1/admin/`, with the trailing slash, so `/api/v1/adminfoo` is not one. It exempts
`admin/login`.

**`routes::required_access` answers the rest from the method and the path.** It returns
`Access::Admin` wherever `needs_admin_token` says so. It returns `View` for a read, for the two login
routes, for the two debug play routes and for any path outside `/api/v1/`. `POST /queue` and `PUT /settings` are `Queue`. The host's routes are `Host`, which
`is_host_route` matches, and every other write is `Control`. `ApiState::authorize` takes the method, the path and the headers, and
nothing else: not the peer address, not a map.

**`Access` has a fifth variant, `Request`, ordered between `View` and `Queue`.** `required_access`
returns it for `POST /singers` and `POST /requests`. It also returns it for
`PUT /singers/{id}/name` and `POST /requests/{id}/withdraw`, which `is_one_of` matches by their two
ends. `Access::ROOM` holds it, and `has_code` is false for it.

**`Control` is the default**, so `ApiConfig::default()` and a new `settings.json` both start a room
there.

**`Access` has a `Host` variant, ordered between `Control` and `Admin`.** `Access::ROOM` leaves it
out, and `has_code` is true for it. `AdminAuth` holds its code hash beside the other two, and
`login_any` tries the host code before the control code.

**`Access::as_room` reads a stored `host` or `admin` as `Control`.** `ApiState` takes the room level through
it at start and at each change. The remote's stylesheet hides `needs-request` under `access-view`,
and `needs-queue` and `needs-control` under `access-request`. It hides `needs-host` under every
room level.

**`POST /queue` takes a number and nothing else.** `AddToQueueRequest` refuses an unknown field, so
a body that names a singer is a 400. `ops::enqueue` queues a song with no seat.

**`ApiState::evening` is a random word, new at each start.** `SingersDto` and `SingerIssuedDto`
carry it, and a phone drops its seats when the word differs.

**The caller's level is the higher of the room's and the token's.** `ApiState` holds the room level
behind a lock, because the owner changes it while the machine runs. `AdminAuth` holds the admin hash
and the three code hashes. A token is `v2.<level>.<expiry>.<nonce>.<mac>`. The MAC is keyed on the admin
hash and taken over the level, that level's code hash, the epoch, the expiry and the nonce. So a code
changed or cleared ends that level's tokens, and a relabelled level breaks the MAC.

**401 and 403 mean different things.** A 401 says a token would help: there is none, or it does not
verify. A 403 says the token is valid and too low. The decision is
[`Six access levels`](../decisions/api-and-network.md#six-access-levels-and-the-method-and-path-decide-them).

**One middleware, on the *outer* router, and the placement is the only one that works.** Inside
`nest(API_PREFIX, api)`, axum has already stripped `/api/v1` from the path a layer sees. So a
middleware there would test `/admin/demo` against a rule written about `/api/v1/admin/demo`. Out here
the path is whole. It is harmless to the HTML pages, which live at `/admin/` and `/`, outside the API prefix,
and carry their own checks.

A 46-entry route-id map and three rules that overrode it held this job before. The map cost a table
that could disagree with the router. It bought a configurability nobody used. The decision
is [`The URL prefix is the
permission`](../decisions/api-and-network.md#the-url-prefix-is-the-permission).

**A machine with no password refuses every admin route rather than opening every one.** That is the
inversion: the old rule made an `admin` route public when no password was set. Settings generate a
PIN at first start, so the state does not arise. If it somehow does, as with a hand-edited file,
refusing is the safe answer.

### The same surface again, where nothing is gated

`router_with` mounts `api_router` twice. It mounts it under `API_PREFIX`. It also mounts it under
`DEV_API_PREFIX`, `/dev/api/v1`, while `routes::dev_console_served` says both developer switches are
on. It is a function called twice rather than a clone. So the code says there is one definition of
the surface and two places it is mounted.

**The middleware needs no exception, and that is the mechanism rather than a happy accident.**
`/dev/api/v1/admin/password` does not begin with `/api/v1/admin`. So the `strip_prefix` in
`needs_admin_token` misses it, and the whole mirror is open. `routes.rs`' own tests sweep every
`SURFACE` entry under `DEV_API_PREFIX` and assert that none of them wants a token. A later edit could
loosen that predicate, to a `contains`, say. It would close the mirror with everything else still
green.

`/dev/api/{*rest}` is mounted **unconditionally**, mirroring `/api/{*rest}`. Without it, a path under
a mirror that is not mounted fell through to the root fallback. It answered a JSON client with the
HTML landing page and a 200.

The decision, including what bounds the cost, is [`The development console has an API that needs no
password`](../decisions/api-and-network.md#the-development-console-has-an-api-that-needs-no-password).

### The password, and the token

There is one shared password, hashed with **`argon2`**, and this leaves it unchanged. The salt is
`argon2`'s own. From argon2 0.6 on the hasher draws it, so `AdminAuth::hash_password` does not
generate one to hand in. That upgrade also took `rand_core` out of the crate. Its 0.10 line had moved
`OsRng` back to `getrandom`, where the bytes always came from.

The stored string is a PHC
`$argon2id$v=19$…` either way. `a_hash_written_by_argon2_0_5_still_opens` holds real 0.5.3 output. It
proves that a settings file written by an older build still lets its owner in.

**A token is not stored anywhere.** It is

```
v1.<expiry unix seconds>.<nonce>.<mac>
mac = HMAC-SHA256(key = the stored argon2 hash, msg = "km-admin-v1|<epoch>|<expiry>|<nonce>")[..16]
```

and `verify` recomputes it. There is no token table and nothing in memory. **A restart keeps
everybody logged in**, which is what the whole shape is for.

Two properties fall out of the construction rather than being written:

* **Changing the password ends every session**, because the hash is the key, and a different key
  cannot produce the same MAC. The old implementation cleared a `HashMap` to achieve this.
* **A token from one machine does not open another**, because every machine's argon2 salt differs.

**`api.session_epoch` is the revocation that would otherwise be lost.** It is inside the signed
message. So bumping it invalidates every outstanding token without touching the password. That is
*sign out everywhere*, for a phone left in a taxi. The epoch is persisted, and it has to be. An epoch
that lived only in memory would come back as the old one after a power cut and un-revoke everything.

**Logout cannot revoke one session, and the route says so** rather than implying otherwise. It clears
the browser's cookie. A token copied off the wire lives until it expires or the epoch moves.

**Expiry is wall-clock, and that is forced.** `Instant` is monotonic since boot, so it resets on the
restart that the token now has to survive. The cost is a machine whose clock jumps, keeping tokens
too long or too briefly, because the appliance may have no RTC. The epoch is the bound that no clock
can move.

**Rate limiting is per address *and* whole-machine.** Five failures a minute from one address was the
whole of it. Against a six-digit PIN, that is now the only gate. Addresses are free on a LAN, so a
per-address budget alone scales linearly with an attacker's patience. A whole-machine budget of
twenty closes that.

A success forgives that address's failures, and deliberately **not** the global count. One correct
login does not vouch for the hundred wrong ones that came from elsewhere.

### The PIN a machine gives itself

`Settings::load` generates a six-digit PIN and argon2-hashes it into `api.admin_password_hash`. It
keeps the plain text in `api.admin_factory_pin`. Plain text is what lets the connect panel draw it.
The data directory is `0700`, and anyone who can read that file can read the hash beside it.

`admin_factory_pin.is_some()` *is* "still on the factory password". It reaches `ApiConfig` as
`factory_password`, and `GET /discover` reports that one bit. It never reports the PIN. The bit is
deliberately not in the mDNS TXT record, because that record is broadcast unasked.

**The bit does not reach the display.** `karaokemachine::connect::to_display` carries the PIN across
and drops `factory_password`. So the connect panel draws `· PIN 482913` or nothing at all.
`generate_factory_pin` refuses a leading zero, because `012345` is mangled the moment anything treats
a six-digit code as a number.

**The floor is `km_api::MIN_PASSWORD_CHARS` and is read rather than repeated.** Three surfaces refuse
a short password: the JSON route, the owner's page at `/admin/`, and `km-admin` before it sends.
Three copies of `4` disagree the moment one counts *bytes* where the API counts characters. A
two-character CJK password is then stored by one surface and refused by the other, with nothing
anywhere reporting it.

The constant lives beside `FACTORY_PIN_DIGITS`. What a machine gives itself and the least it will
accept are halves of one policy. `minlength="4"` in the two templates is the one place the number is
still written a second time, because a template cannot read a Rust constant. Each says so in a
comment beside it.

### Debugging mode decides what is mounted

`debug.enabled` reaches `ApiConfig::debug_enabled`. `router_with` mounts `debug/play-file` and
`debug/play-upload` **only when it is true**. Off, they answer 404. They are genuinely absent, rather
than carrying a disabled handler, and every `debug.` setting is ignored with them.

That is why the switch takes effect at the next start: the router decides the routes when it is
built. `PUT /api/v1/admin/debug` persists it and says so. `GET /api/v1/debug` reports it and is
public, because a curation tool has to ask before it offers a Play button.

### The lesson from an ACL change that did not survive a restart

The decision this documented is gone, and the finding is not. Setting a route to `admin` over the LAN
made the API report `admin`, and a restart put it back to `public`. The write mutated the map inside
the API state and stopped there. There was **no path from the crate that enforced it to the crate
that stored it**. The thing lost was a *restriction*, reported as applied.

**What made it invisible: every test drove the API and asserted on the API's own answer, which was
correct at every moment.** Nothing restarted a machine and looked again. That shape is the
transferable part: a test that checks what arrived rather than what it is worth. It is why
`Controller::set_session_epoch` and `set_debug_enabled` both persist at once. Both deliberately have
**no default implementation**, because a default would be a no-op, and a silent no-op is the bug
itself. `a_token_outlives_the_state_that_issued_it` and
`a_token_survives_the_process_that_issued_it` are the tests that would now notice.

## The routes that take a body worth measuring

`POST /debug/play-upload` carries a song rather than a path, for a curator whose machine is in another
room. It was the first upload endpoint here. For a long time it was **the only `DefaultBodyLimit` in
the tree**. axum puts 2 MB on every request, which would refuse every MP3+G pair and every video. So
the layer sits on this route at a gigabyte.

**An UltraStar or LRC song crosses both debug routes as its MP3 and a `lyrics` field**, the JSON
timeline a package stores. A `lyrics_kind` field says `ultrastar` or `lrc`, and absent is
`ultrastar`. The package builder reads the `.txt` or the `.lrc`, because the machine never reads
either. Neither extension is among those an upload may be staged under.

**There are four now**, and the other three are the owner's uploads: `POST /admin/packages/upload`,
`POST /admin/wallpapers` and `POST /admin/audio/soundfonts`. They are the same shape with the
audition-specific parts removed. The sanitising below is shared rather than copied: `audition_stem`
became `safe_stem` when the second caller arrived.

Each route carries its own cap and its own extension list, chosen by kind in one table. Both the JSON
routes and `/admin/`'s forms read that table. `km_api::uploads::receive` is the front door for the
forms. So the page cannot grow multipart handling of its own and come to disagree about what a
wallpaper is.

**`km_api::uploads::path_for` is the same front door for a client on the wire**, and it exists
because it did not. `km-admin` read the field name, the cap and the extension list from that module.
It wrote the *path* itself, without the `/admin` that all three moved behind. So every file it ever
sent reached nothing. A package got the fallback's 404. A picture and a bank got a bare 405 from the
public `GET` twins at those paths.

It was invisible, because its tests mounted their `wiremock` on the client's own strings. That is a
client agreeing with itself. `km-admin` and `km-package-builder` both read `path_for` now. Two tests
compare it to `routes::SURFACE`: one in this crate, and one in `km-admin`. The second is the only
thing in that program that consults the machine's table.

The package cap is **2 GiB minus one**, and the number is a consequence rather than a judgment.
`DefaultBodyLimit` takes a `usize`, and this workspace builds for a 32-bit Android target. The
obvious change is to raise the cap. That change does not fail here. It fails on a platform nobody was
thinking about.

### There are two caps per route, and sharing one of them is not sharing the other

**This is the correction to the paragraph above, and it cost the owner's page every upload it
existed for.** The paragraph says "Each carries its own cap and its own extension list, chosen by
kind in one table". That was true of the cap `km_api::uploads::receive` *validates* against. It said
nothing about the `DefaultBodyLimit` **layer**, which is a different mechanism on a different router.

The JSON routes in `routes.rs` had theirs. The four routes in `km-admin-pages`' own `Router` had
none. So every one of them ran on axum's 2 MB default. That is a limit nobody wrote, against payloads
of tens or hundreds of megabytes.

Three things about how that hid, each of which will hide the next one:

- **The failure names a parser, not a size.** axum's `Multipart` reads the body itself, so an
  overflow mid-stream is **not** a `413`. It arrives as *"Error parsing `multipart/form-data`
  request"*, about a file that is perfectly well formed. Nothing in the message, and nothing in the
  code, says 2 MB.
- **A small file works.** A 29 KB package installed happily from the same form that stopped an 85 MB
  one at 2,162,688 bytes. So every quick test passes.
- **A test over the response body proves nothing here**, because these forms answer `303` and put
  the outcome in `Location`. Two versions of the regression test passed with the bug present for
  that reason alone.

The rule this leaves: **a router that takes uploads sets its own limits, and nesting does not inherit
them.** `km-admin-pages`' router now names the same `km_api::handlers::MAX_*` constants. So the
transport limit and the validated cap cannot drift apart per kind.

The body streams to disk a chunk at a time through `Field::chunk`, and is never buffered. A route
with a gigabyte limit that read its body into memory first would be a gigabyte of memory. The staging
folder comes from `Controller::open_audition`, because this crate does the HTTP and the
implementation says where. `play_file` makes the same division about allowed folders, and for the
same reason.

The owner's uploads use `open_upload` and `accept_upload`, which take that division one step
further. **What happens after the bytes land is the machine's business too**, and it differs per
kind:

- A package is installed into the catalog.
- A SoundFont needs nothing at all, because `soundfont::installed` reads the directory on every call.
- A wallpaper has to make the *display* re-resolve which folder it is watching. That is a piece of
  machine knowledge this crate should never have held.

**`Controller::play_audition` takes a bare name, not a path.** That keeps the containment rule in one
place and makes it trivially correct. A name with no separator cannot escape a join, so there is
nothing to canonicalise and compare. The name is built here from a `stem` **form field** and an
extension allow-listed against `km_kmpkg`'s own constants.

It is never built from a part's filename. That is a client-written header, and it carries `..`,
separators, Windows-illegal characters and an encoding that neither end can rely on. Both halves of
an MP3+G pair get the same stem, so `pair_for` hits its fast path.

A `Staged` guard removes the folder on every early return. So a refused stem, an oversized body and a
client that hung up all leave nothing behind. **It covers only the failures before playback starts.**
Once the song is playing, the folder belongs to the machine, which reclaims it when the song is
displaced. So ownership passes at exactly the moment `keep()` is called, and neither side is ever
holding the other's.

Axum's own multipart rejection is plain text with no code in it. So the handler takes
`Result<Multipart, MultipartRejection>` and maps it. Every failure on this surface carries an `error`
and a `message`, and a wrong content type should not be the one exception.

## What a page may not know for itself

Two flags exist so that a page can leave a control out, rather than offer one that is always refused.
The machine answers both: `PackageDto::removable` and `SoundFontBankDto::removable`. The product rule
is
[`A page asks before it deletes a file; the API does not`](../decisions/api-and-network.md#a-page-asks-before-it-deletes-a-file-the-api-does-not);
what this note records is the shape it takes in the code.

**The trait methods take the row, not an id.** `Catalog::why_not_removable(&InstalledPackage)` and
`package_bytes(&InstalledPackage)` take the thing the caller already holds as their key. The
archive's path *is* the whole input. Asking by id would make the implementation read the package
list again, once per row. It would do so under a lock that a page load takes care to stay off.

Both are **defaulted**. So `km-api`'s
test double needs to know nothing about `debug.` sections or packages folders.

**They return the sentence, and only a boolean ships.** `not_mine_to_delete` in `karaokemachine` is
one function that both `Catalog::uninstall` and `why_not_removable` call. So the refusal a route gives
and the reason a page prints cannot drift apart. Every one of those sentences names a full path, so
`PackageDto` carries `removable` alone. `/admin/` reads the sentence in-process, and a remote gets the
flag. The bank half is `Machine::bank_not_mine_to_delete`, reported on `SoundFontBank`.

**A package's flags ship as a word and as names.** `PackageDto::flags` is the header's `u32`, and
`flag_names` lists the set bits `PackageFlags::names` knows. A page prints a badge per name. Both
default when absent, so a newer page reads an older machine. The rule is
[`A package's header carries flags, and an unknown one is kept`](../decisions/packaging.md#a-packages-header-carries-flags-and-an-unknown-one-is-kept).

**Size is read at the moment of asking.** It is not a column on `InstalledPackage`. That is a row out
of an index of songs and has never counted bytes. A stored number goes stale. A `metadata` call inside
`Catalog::packages` would put one filesystem touch per package on a read path that has none. The
confirmation is a page a person just asked for, so one `metadata` there is free.

### `DELETE /packages/{id}` answered 404 for everything

This was found while building the confirmation, and fixed in the same change. The handler mapped its
error with `|_| ApiError::not_found(…)`. That shape reads as careful and is the opposite. It collapses
three different failures into the one status that means *it is not here*. It also discards the
machine's own sentence explaining which of them happened. A package the machine refuses to delete
and a disk that would not release the file both answered `404 package '<id>'`.

It is now the same `match` that `set_package_bank` twelve lines below already used. `NotFound` is
spelled out, so the id stays in the sentence. Everything else goes through `From<CatalogError>`,
which already maps `Rejected` to 400 and `Failed` to 500. **The lesson is about the idiom, not this
route.** A `map_err(|_| …)` on a typed error is a decision to throw information away. It should have
to be argued for at the call site.

## Discovery and events

Discovery is `_karaokemachine._tcp.local` over mDNS/DNS-SD with `mdns-sd` (pure Rust, works on
desktop and Android), through songmachine-lib's `sm-discover`. The advertiser, the browse, the
watcher and the `known` record are that crate's, shared with the library server and PianoMachine.
`km_api::discover` keeps the karaoke half: `SERVICE` (the service type, port 8177 and `KM_NO_MDNS`),
the `Discovery` payload and its TXT records, and it is the one module here that names
`sm_discover`. Its TXT records carry the instance id, name and API prefix. They deliberately
carry nothing about the password. `GET /api/v1/discover` answers that to a client that asks, rather
than broadcasting it to a segment that did not.

**Because mDNS is blocked on plenty of networks**, the always-public `GET /api/v1/discover` returns
the same payload, and the display shows the URL and a QR code.

**The HTTP payload also carries `features`**, three flags for the optional parts of the API: `demo`,
`song_book` and `web_control`. This machine sends all three `true`. They are for another server that
serves this API and lacks some of them. A missing flag reads as `true`, and the remote leaves out a
control whose flag is `false`. The flags are not in the TXT records. See
[`Discovery says which optional features a server has`](../decisions/api-and-network.md#discovery-says-which-optional-features-a-server-has-and-a-missing-flag-means-yes).

**The browse side is a `watch::Watcher` held open rather than a `browse(timeout)` per question.**
There is one daemon and one thread for the life of the process. It folds announcements into a
`Registry` that answers instantly. A `ServiceRemoved` marks a row *absent* rather than removing it.
On Android, silence means the multicast lock was released, and not that anything moved.

The registry is a type apart from the daemon, so every test drives one and nothing opens a socket.
There are two clocks: `Instant` in the registry, and `SystemTime` in `known::Known`. That is the
record a client writes down: id, address, name, and when the machine last answered. Nothing on the
advertising side changed.

WebSocket events: `state`, `queue_changed`, `requests_changed`, `singers_changed`, `song_started`,
`song_ended`, `lyric_line`, `settings_changed`, `mics_changed`, `wallpaper_changed` and `desync`. **Playback position rides on
`state` at about 4 Hz, and per-syllable position is never streamed.** The display reads it from the
shared atomic, and remotes interpolate locally from the lyric timeline.

**A queue entry carries half of its wait.** `QueueEntry` holds the song's `duration_ms`, which
`ops::enqueue` and the keypad copy from the catalog row they already read. `QueueDto::new` gives
each `QueueEntryDto` that length and `ahead_ms`, the sum of the lengths before it. The other half is
the time left in the playing song, which a client takes from `state`. The split means no event
fires for a wait that counts down. `ahead_ms` is optional on the wire, and a client shows no wait
for an entry without one.

### The machine's own log

A second WebSocket, `GET /api/v1/admin/logs/stream`, carries `record` and `lagged` frames.
`GET /api/v1/admin/logs` answers the same records as a tail. The decision is
[`The machine's own log is a route, and it is the owner's`](../decisions/api-and-network.md#the-machines-own-log-is-a-route-and-it-is-the-owners);
what follows is how it is wired.

**`km-logtap` holds the ring and `km-api` holds no channel of its own.** That is the difference from
`events`. That module owns the `Events` channel as well as the wire type. Here the buffer belongs to a
platform crate, and only the wire half is in `dto.rs`.

`ApiState` keeps a `OnceLock<LogTap>` beside the one holding `Power`. `router_with` reads it while it
builds the router. So a tap has to be installed before serving, exactly as a power capability does.
It is a concrete type rather than a trait. What powering a box off *does* varies per host. A ring of
records behaves the same everywhere and has one implementation.

**`api_router` takes a `Capabilities`, not a pair of bools.** Power and logs are read from the same
state and mounted differently: the dev mirror gets the log routes and not the power ones. So the call
sites name their two fields, rather than leaving a reader to count arguments.

**`LogTap::tail_and_subscribe` takes both under the ring's lock**, which `push` also holds while it
appends. A record therefore lands in the tail, on the reader, or in both where a push had appended
and not yet sent. `pump_logs` drops the overlap by `seq`. The test that protects it uses two real
threads and a barrier. A `#[tokio::test]` gets a single-threaded runtime, and a task spawned there
never runs beside the test body. Such a test passes whichever way round the snapshot is taken.

**Nothing in `pump_logs` or its send helper emits a `tracing` event.** That is why it does not reuse
`send_event`, which reports a serialization failure at `error!`. The tap would take a line said while
feeding a reader and send it straight back to that reader.


## The routes a library shares

**`routes::shared_public` and `routes::shared_admin` are one table, mounted by two hosts.** They
hold discovery, the whole catalog surface, the package and wallpaper install, list and remove
routes, the logins, the password and the rename at `PUT /admin/machine/name`. The machine's
`api_router` merges them in where they always were. `routes::SHARED_SURFACE` lists them, and a test
drives each through `shared_router`, so a tool can sweep the calls it makes of a library against it.
`/discover` on a host advertising `LIBRARY_SERVICE` says `app: "km-library"`
(`Discovery::is_library`), which is how a tool tells a typed library address from a machine's.
`km-library` serves them through `routes::shared_router`, with the prefix, the unknown-route answer
and `ApiState::authorize`, and binds with `bind_router`. Both answer from `km_install::HostCatalog`.
`library_parity` in the machine crate sends the same requests to both routers and compares the
answers.

| | Machine | `km-library` |
|---|---|---|
| Controller | `Machine` | `LibraryHost`: wallpaper packs, uploads, the admin password and name; everything else is a 409 |
| Wallpaper listing | the display's `Playlist`, and the cycle | the packs in `wallpapers/`, counted by `km_install::wallpapers::pictures_in`; no cycle |
| Its own routes | the rest of `api_router` | `/library/v1/catalog` (every column, for a machine's copy), `/library/v1/packages/{id}` (`sm-range`), `…/linked/{path}` (`linked::open_in` first), `/library/v1/wallpapers` (`sm-mirror`), `POST /library/v1/login`, `PUT /library/v1/admin/read-password`, `GET /library/v1/admin/summary`, and the owner's page at `/admin/` ([`admin.md`](admin.md#the-third-host-a-song-library)) |
| Advert | `SERVICE`, `_karaokemachine._tcp` | `LIBRARY_SERVICE`, `_kmlibrary._tcp`, with an `auth` TXT record through `HostAdvert` |
| Admin password | the factory PIN on the display | a PIN generated at the first start, printed to stdout and logged at every start until changed |

**`km_api::library` holds both ends of the library's own routes**: the paths, the version header and
the bodies, `CopiedSongDto`, `ReadToken` and `PasswordRequest`. The library serves them and the
machine reads them, and neither crate may depend on the other.

**The read password is a layer over the whole router**, `sm_web_guard::PasswordGate::read()`. With
none set every request passes. With one set, discovery, both logins, the admin routes and the
owner's page stay open, and a read token or an admin token passes the rest. The library's `auth` TXT record says
whether one is set. That is the one place the machine's rule about TXT records and passwords does
not apply, by `docs/decisions/library.md`.

### What the library takes from songmachine-lib

**The parts that know nothing about karaoke are songmachine-lib's**, because PianoMachine's library,
planned in its own repository, is to use the same ones. That repository takes a crate only when two
applications use it. The catalog, its copy, the banks, the queue-time fetch and the owner's pages
stay here.

| Piece | Crate | Here |
|---|---|---|
| Advertising and finding a service, `Known`, `choose`, the `url` TXT check | `sm-discover` | `km_api::discover`, with the service type as a parameter |
| Opening a package from any seekable source, not only a `File` | `sm-pkg` | `km_kmpkg::Package::open_source` |
| A file served by HTTP `Range`, and a `Read + Seek` client with read-ahead and a bounded disk cache | `sm-range` | `/library/v1/packages/{id}`, and a machine's `cache/` |
| The optional read password and the token it issues | `sm-web-guard` | `PasswordGate::read()` |
| A folder kept in step with a server's list, by name and checksum | `sm-mirror` | `/library/v1/wallpapers`, and a machine's `wallpapers/` copy |

**`km-library` depends on neither the machine's crate nor SDL nor the audio engine.** It installs
through `km-install` and serves through `km-api`. Its window is the remote's and the package
builder's shell (`tao`, `wry`, `km-tray`) behind the `desktop` feature, showing its own `/admin/`;
see [`desktop-shell.md`](desktop-shell.md).

## Singers

**`km_queue::seats::Seats` is the registry, and it is pure state.** It draws no randomness and
folds no text. `ops::register_singer` hands it a token from `auth::random_hex` and a name already
folded by `km_song::text::fold`. So `km-queue` keeps its two dependencies, and every rule has a
test with fixed values.

**The registry lives in `km_queue::Evening`, beside the queue and the requests.** Whether a name is
free depends on what its seat has queued or waiting, so `Seats::register` takes a predicate and
`Evening::register` answers it. `QueueEntry`, `QueueRequest` and `QueueEntryDto` each carry `seat`,
the id of the entry's singer.

**`Controller` has four methods for it**: `seats`, `seat_register`, `seat_rename` and
`seat_open`. Each returns `SeatError`, and `From<SeatError> for ApiError` maps it once. The
machine reads `singers.name_required` and `singers.max_per_device` from its settings at each
registration, before it locks the state.

| Route | Level | Proof |
|---|---|---|
| `GET /singers` | `view` | none |
| `POST /singers` | `request` | none, and it answers with the token |
| `PUT /singers/{id}/name` | `request` | the seat's token, in the body |
| `POST /singers/{id}/reissue` | `control` | none, because the level is enough |
| `POST /singers/hosted` | `control` | none |
| `POST /singers/{id}/merge` | `control` | none |
| `DELETE /singers/{id}` | `control` | none |

**A seat with no phone has no token and no device.** `Seats::create` makes one for an operator, and
`Seats::open` turns a phone's seat into one and sets `open`. `Seats::register` lets a name through
to an open seat whatever it holds, and clears the mark. `Seat::phone` says which kind a seat is,
and `SingerDto` carries it.

**`Controller::singer_rules` and `set_singer_rules` carry the owner's three answers.**
`GET /singers/rules` reads them at the `view` level, and `PUT /admin/singers/rules` sets them. The
owner's page posts one form to `/admin/machine/singers`, on the Singers and queue pane. `SwitchState::singers`
is an `Option`, because `km-admin` may be talking to a machine that has no such route. That page
then draws no singers card, where a failed read would have taken the whole pane down.

The decision is
[`A singer is a seat, and a token proves it`](../decisions/api-and-network.md#a-singer-is-a-seat-and-a-token-proves-it).

## Requests, and the one place the rule runs

**`km_queue::Evening` owns the queue, the seats and the requests, and every change goes through
it.** The rule reads the queue and the request list together. A change made to one behind the
other's back would leave a singer with two songs or with none. So `Machine` and `TestMachine` hold
one `Evening` each, and neither holds a `Queue` of its own.

**Each change ends in `Evening::settle`.** `pop`, `remove`, `clear`, `request`, `withdraw` and
`set_order` all call it. It walks the requests oldest first, while the queue has room. In
`QueueOrder::Turns` it accepts each waiting one whose seat has no entry in the queue. In
`QueueOrder::Arrival` it accepts every waiting one. `add` takes a song with no singer and calls
nothing, because such a song passes the rule.

**The `Evening` holds the order, and the machine hands it in from the settings.** `with_order`
builds the evening, `restore` takes it beside the snapshot, and `set_singer_rules` calls
`set_order`. So a song that starts runs the rule in the right order with no settings in reach.

**The caller hands in the time.** A finished request stays for `FINISHED_FOR`, and `requests(now)`
leaves an expired one out whether or not `sweep` has dropped it. So the test for it moves a clock
and waits for nothing.

**A request that goes into the queue starts an idle machine.** `Machine::request_add` calls
`a_song_was_queued` when the answer reads `Queued`, which is what `queue_add` calls. A request that
waits put nothing in the queue, so it starts nothing.

**`requests_changed` goes out wherever `queue_changed` does.** `ops::publish_queue` and
`Machine::publish_queue` each publish the pair, so no caller has to remember the second.
`RequestsDto::new` takes the queue to look up each queued request's position.

| Route | Level | Proof |
|---|---|---|
| `GET /requests` | `view` | none |
| `POST /requests` | `request` | the singer's token, in the body |
| `POST /requests/{id}/withdraw` | `request` | the singer's token, in the body |
| `POST /singers/{id}/requests` | `control` | none, because the level is enough |
| `POST /requests/{id}/decline` | `control` | none |
| `POST /requests/{id}/accept` | `control` | none |
| `PUT /requests/accepting` | `control` | none |
| `POST /evening/reset` | `control` | none |

**`Evening` holds the record and the accepting switch too.** `pop` pushes a `Sung` for each song
that starts. `request` refuses `Proof::Token` while accepting is off and takes `Proof::Level`.
`Controller::evening` reads both, and `RequestsDto::new` puts them in `accepting` and `sung`. So
they travel on `requests_changed`, and no third event exists.

**`waiting_for_host` travels the same way.** It is true while a machine holds an evening that it
kept across a restart, and has started no song. A client at the `control` level then offers two
routes that exist already. `POST /transport/play` continues the evening, and `POST /evening/reset`
empties it. The pop that starts a song publishes `requests_changed`, so every client sees the wait
end.

**`ops::reset_evening` does two things.** It calls `Controller::evening_reset`, which is
`Evening::reset`, and `ApiState::renew_evening`, which takes a new word.
`Machine::start_new_evening` does both for the television's keyboard, which has no `ApiState`. Seat ids and request ids
go on counting through a reset, so nothing a phone kept names anything of the new evening.

The decision is
[`The queue holds one song for each singer`](../decisions/api-and-network.md#the-queue-holds-one-song-for-each-singer).

## Refusal codes

`Refusal { code: Option<&'static str>, message: String }` rides inside `ControlError::Unavailable`
and `CatalogError::Unavailable`. `ApiError::unavailable` puts the code in the body's `error` field,
falling back to `unavailable`. So a client that knows none of the finer codes gets the generic
refusal rather than nothing.

| Code | Raised by | What a surface says |
|---|---|---|
| `no_key_<kind>` | a key change on a recorded song, with `playback.adjust_recordings` off | `error-no-key`, selecting on the kind |
| `no_tempo_<kind>` | a tempo change on such a song | `error-no-tempo` |
| `no_melody_<kind>` | a melody toggle on a song that has none | `error-no-melody` |
| `no_melody_channel` | a MIDI song where detection abstained | `error-no-melody-channel` |
| `nothing_playing` | pause with nothing playing, and skip with nothing playing and demo mode off | `error-nothing-playing` |
| `nothing_loaded` | seek or restart with nothing loaded | `error-nothing-loaded` |
| `nothing_queued` | play with an empty machine and an empty queue | `error-nothing-queued` |
| `no_sound` | the engine cannot play at all | `error-no-sound` |
| `queue_full` | the queue is at `MAX_QUEUED` | `error-queue-full` |
| `library_offline` | queueing, requesting or accepting a song on a machine whose song library does not answer, unless the song is wholly in the cache | `error-library-offline` |
| `player_offline` | never this machine: another server whose separate player is not connected | `error-player-offline` |
| `library_owns_banks` | moving a package to another bank on a machine using a library | none: owner-only, read by a tool to send the move to the library |
| `unavailable` | everything else, including anything owner-only | `error-unavailable` |

**`library_offline` is raised before the queue changes.** `Controller::prepare_song` runs ahead of
every road into it, `ops::enqueue`, `ops::add_request` and `ops::accept_request`. The television's
keypad calls it too, through `Machine::queue_keyed` on a thread of its own, because the display
thread never waits on the network. On a library it fetches the song into the cache, so the wait is at the
phone that asked and never at the microphone. On the machine's own songs it does nothing. See
[`A song's bytes are fetched when it is queued`](../decisions/library.md#a-songs-bytes-are-fetched-when-it-is-queued).

**`library_owns_banks` is the one owner-only refusal with a code.** Moving a bank on a machine that
uses a library can never succeed there, and a tool reads the code to send the move to the library
instead. No remote page moves a bank, so no surface has a sentence for it. See
[`The library assigns the banks`](../decisions/library.md#the-library-assigns-the-banks).

**`player_offline` is the one code this machine never sends.** It is there for another server that
serves this API in front of a separate player. Such a server also sends `player_online: false` in
`state` while the player is away, which this machine always sends `true`, and the remote's player card
says so. See
[`A server whose player is separate says so`](../decisions/api-and-network.md#a-server-whose-player-is-separate-says-so-and-the-remote-tells-the-two-absences-apart).

**The kind is in the code rather than beside it**, because a sentence the machine composed cannot be
taken apart again. `article_name()` bakes English's article agreement in, and Portuguese needs its
own. `km-remote-flows` strips the suffix to find the message family. It reads the code again to pick
the Fluent variant.

**The two vocabularies are not one dependency.** The machine links `km-remote-flows`, so the codes are spelled
on both sides. `every_refusal_this_machine_sends_is_a_sentence_the_remote_has`, in `karaokemachine`,
is the one place where both spellings can be seen at once. It is what stops them drifting.
