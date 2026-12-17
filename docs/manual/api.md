# The HTTP API and the network

A program of your own can do everything the remote does, because the remote uses the same API. The
machine serves it at its own address, under `/api/v1/`.

## What it covers

**An HTTP API with a WebSocket event stream** covers search, the queue, playback controls, settings,
packages, wallpapers, demo mode, microphones and audio output. The event stream reports every
change, so a client does not need to poll.

## Permissions

The API uses the same permission levels that [the setup page](setup.md) sets for a phone.

| A route | Requires |
|---|---|
| Any read | Nothing |
| Registering a singer, requesting a song, and canceling a request | The request level |
| Adding a song without a singer, and changing settings with a patch | The queue level |
| The host routes | The host level |
| Every other write outside `/api/v1/admin/` | The control level, which is the default |
| Anything under `/api/v1/admin/` | The machine's password |

**Routes that require the machine's password are under `/api/v1/admin/`.** Every route that changes
the machine's configuration is there. For other routes, the method and the path determine the level.

`POST /api/v1/login` exchanges a code for a token with that code's level, and `GET /api/v1/access`
returns the level the caller has.

The two debug play routes are an exception. When debugging is turned on, they are available without
any permission.

## Singers and their songs

- **`POST /api/v1/singers` registers a singer**, and the response contains the singer's id and
  token. `GET /api/v1/singers/rules` returns whether a name is required, and the queue order.
- **`POST /api/v1/requests` requests a song for that singer**, with `singer`, `token` and `number`.
  The machine queues it according to the queue order the owner chose. `GET /api/v1/requests` lists
  every request and its state.
- **`POST /api/v1/queue` adds a song without a singer**, and takes only `number`. It rejects a body
  that names a singer.
- **The host routes require the host level.** `POST /api/v1/singers/{id}/requests` adds a song for
  any singer. Adding a request to the queue early, declining it, and merging singers each have a
  route under `/api/v1/requests/` or `/api/v1/singers/`, and `POST /api/v1/evening/reset` starts a
  new evening.

## Find the machine on the network

**The machine can be found on the network with mDNS**, and it also answers on a `/discover`
endpoint.

## Packages and the song book

- **`POST /api/v1/admin/packages` installs a package without a restart.** Removing a package through
  the API deletes its `.kmpkg` file.
- **`PUT /api/v1/admin/linked-packages` sets whether
  [linked packages](songs.md#linked-packages) are allowed**, with `{"enabled": true}`.
  `GET /api/v1/linked-packages` returns the setting.
- **`PUT /api/v1/admin/linked-packages/folder` sets the folder that linked packages play from**,
  with `{"dir": "/tunes/karaoke"}`. The path must be an absolute path on the machine, and a blank
  path clears the folder. `GET` on the same path returns it, and requires the admin password.
- **`GET /api/v1/songs/book.pdf` returns the song book**, and accepts `?language=`, `?package=` and
  `?name=`. `km-pack book` creates one from `.kmpkg` files that are not installed on any machine.

## An example: give a package shorter numbers

To set [a package's bank](songs.md#give-a-package-shorter-numbers), sign in first:

```sh
# Songs 1001-1999 instead of 611001-611999, for the package you sing from most.
TOKEN=$(curl -s -H 'content-type: application/json' -d '{"password": "<the machine password>"}' \
        http://127.0.0.1:8177/api/v1/admin/login | jq -r .token)
curl -X PUT -H "authorization: Bearer $TOKEN" -H 'content-type: application/json' \
     -d '{"bank": 1}' http://127.0.0.1:8177/api/v1/admin/packages/brasil/bank
```
