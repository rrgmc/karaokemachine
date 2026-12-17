# KaraokeMachine Admin's own pages, in English.
#
# **Plain application language**, which is the rule this file is headed with because every catalog in
# the project is: `What a user reads is written in plain application language`. The reader here is an
# owner setting a machine up on a desktop, so the register is the operator's — plainer than the
# singer's remote and no more technical than the errand needs.
#
# **This program's own half only.** *This machine*, Songs, Pictures and Sound are `km-admin-pages`'
# markup and are drawn from that crate's catalog. What is here is the front door, the picture
# searching and the bank fetching — the half `A fourth program, rather than a fourth tab on the
# owner's page` keeps off the machine.
#
# **The data stays as it arrives.** A bank's *what it is like* note and its license come out of
# `km-banks`; a provider's terms and a photograph's credit come from the provider. Those are values,
# like a song's title on the remote, and translating them is not this file's job.

## The front door ------------------------------------------------------------
#
# Which machine, and then the password for it where one has to be typed. Nothing on the tabs behind
# these two pages can write to a machine until it has been told which one and been let in. The
# password box is labelled from a key of this file's own even though the shared catalog has
# one for the same box, because `Catalogs live beside the words they translate` puts a key where its
# markup is; what keeps the two saying the same thing is the rule, not the file.

door-heading = Which machine?
door-password = Machine password
door-explained = This program sends everything to the machine you choose here. The machine must be turned on so it can check the password.
door-chosen-unnamed = The machine you last chose
door-last-used = last used
door-another = Use another address
door-typed = Use this address
door-address = Machine address
door-address-example = 192.168.1.50
door-library-address = For a song library, include its port: 192.168.1.50:8183.
door-looking = Looking for machines on this network…
door-none-found = No machines or song libraries were found. Turn the machine on and search again, or enter an address.
door-look-again = Search again
door-this-one = selected
door-badge-saved = password saved
door-badge-library = song library
door-badge-logged-in = logged in
door-use = Connect
door-other-password = Enter a different password
door-password-heading = Enter this machine's password
door-log-in = Log in
door-back = Choose another machine
door-saved-for = The password for { $machine } is saved on this computer.
door-saved-here = This machine's password is saved on this computer.
door-remember = Remember this password on this computer
door-remember-open = The password is saved in a file that is protected only by your user account on this computer.
door-forget = Forget password
door-where = Unless someone has changed it, the password is the six-digit code shown on the machine's screen.

# The picker by which somebody sets what language **this program** is in, in the corner of the
# door. The heading is its label for a screen reader, and the note is its tooltip.
#
# **The label says which of two languages it means**, because the Machine tab has the other one:
# that pane sets what the television draws in, and the likeliest misreading of either is that they
# are one thing. The languages inside the control name themselves rather than being translated —
# see `Locale::endonym`.
#
# The note says what the choice reaches and what it does not: these pages, on this computer, and no
# machine anywhere.
door-locale-heading = Program language
door-locale-save = Save
door-locale-note = The language of these pages. To change the language on the machine's screen, use Screen language.
door-locale-changed = These pages are now in this language.
door-needs-an-address = Enter an address or choose a machine.
door-no-machine = That address could not be used.
door-password-refused = The password is incorrect.
door-saved-refused = The password saved on this computer was not accepted. Enter the machine's current password.
door-needs-a-password = Enter this machine's password to use it with this program.
door-unreachable = That machine did not answer. Check that it is turned on and that the address is correct.
send-needs-password = This machine requires its password before you can send anything to it. Enter it here, then send again.
send-needs-machine = Choose a machine before sending.
bank-unknown = That bank is not in the list.
bank-not-here = That bank is not in this program's folder.
bank-remove-failed = { $bank } could not be removed: { $why }
pack-unknown = That pack is not in this program's folder.
pack-remove-failed = { $pack } could not be removed: { $why }
keys-not-remembered = The key could not be saved: { $why }
keys-not-forgotten = The keys could not be deleted: { $why }
job-busy-search = A search is already running.
job-busy-fetch = A download is already in progress.
search-needs-terms = Enter at least one search term.
search-needs-key = { $provider } requires your own API key.

## What a job is doing -------------------------------------------------------
#
# Keys rather than words because a phase is written down where no request is in reach — see
# `job::phase`. Four of the six are `km-wallpaper-pack`'s own phases, mapped at this program's
# boundary by `job::phase_key`.

phase-starting = starting
phase-searching = searching
phase-downloading = downloading
phase-measuring = measuring
phase-building = building
phase-sending = sending

job-stopping = stopping
job-stop = Stop

## The bank table ------------------------------------------------------------

sound-heading = Sound
sound-lead = A sound bank is the set of instruments MIDI songs play with. Download one and send it to the machine.
sound-note = The notes on each bank come from listening to it, and each license is the one stated in the bank's files. Downloads come directly from each publisher.

banks-no-answer = The machine did not answer, so this list cannot show which banks it already has. You can still download banks; they are saved on this computer.

column-bank = Bank
column-size = Size
column-what-its-like = How it sounds
column-license = License

bank-recommended = Recommended
bank-shortlist = shortlist
bank-here = on this computer
bank-on-the-machine = on the machine
bank-by-hand-from-site = download it from its website
bank-by-hand-only = manual download only
bank-too-large = too large to send, but the machine can download it itself

action-get = Download
action-send = Send
action-send-again = Send again
action-remove = Remove

# Composed in Rust: the name is the machine's own, so it arrives as a field. See `words::COMPOSED`.
bank-remove-confirm = Remove { $bank } from this program's folder? Any copy already on the machine is not removed.

## Packs on this computer ----------------------------------------------------

packs-heading = Packs on this computer
packs-empty = No packs yet. Each completed search saves a pack here, and it stays until you remove it.
packs-note = A pack is a zip file you can send to any number of machines. Removing it here does not remove it from machines you already sent it to.

column-pack = Pack
column-pictures = Pictures
column-built = Created

pack-remove-confirm = Remove { $pack } from this program's folder? Machines you already sent it to keep their copy.

## Finding pictures ----------------------------------------------------------

pictures-heading = Pictures
pictures-lead = Find background pictures that keep the lyrics easy to read, and send them to the machine.

providers-heading = Picture source
provider-no-account = no account needed
provider-key-set = API key set
provider-needs-key = needs your API key
provider-get-key = Get an API key at

key-field = API key for the selected source
key-placeholder = leave blank to keep the current key
key-remember = Remember the key on this computer
key-remember-unix = Saved in this program's folder, where only you can read it.
# Two whole sentences rather than a sentence with a hole in it. The second is the emphasised one,
# and it is the `<strong>` in the markup — a message split around its own emphasis would force
# English word order onto every other language.
key-remember-windows-lead = Saved in this program's folder.
key-remember-windows-warning = Windows does not let this program limit the file to your account alone, so it is protected only by the permissions on your user profile folder.

pack-name-field = Pack name
pack-name-hint = The machine shows this name too. Use lowercase letters, digits and dashes.
pack-name-needed = Enter a pack name before searching. It becomes part of the file name, so you can tell packs apart.

terms-field = Search terms, one per line
pages-field = Pages per term
count-field = Pictures in the pack
contrast-field = Minimum contrast
contrast-hint = 7.0 is the WCAG AAA level, which the machine's built-in pack uses.
ask-width-field = Minimum width to request (px)
ask-width-hint = Sent to the picture source, which filters by the width it lists for each photo. The downloaded file can be smaller.
keep-width-field = Minimum width to keep (px)
# `too_small_on_disk` stays inside the sentence and unstyled: it is the exact word the Rejected list
# above shows, so naming it is the point, and pulling it out into its own `<code>` would have split
# the sentence around it.
keep-width-hint = The actual width the downloaded file must have. Lower it if every picture is rejected as too_small_on_disk.

action-save = Save
action-forget-keys = Forget all saved keys

search-heading = Search
search-note = Only the search step downloads pictures. After you change the settings, you can run again without downloading them again.
search-kept = The finished pack is saved on this computer. Send it to a machine from the list below.
action-search = Search, measure and build

review-heading = Results
# Composed in Rust: two counts, and a plural is arithmetic.
review-verdict = { $chosen } of { $looked_at } { $looked_at ->
        [one] picture
       *[other] pictures
    } passed the checks.
review-may-pass-on = this pack can be shared
review-for-this-machine = for your own use only, do not share
review-rejected = Rejected:

# Composed in Rust: the credit is the provider's, and arrives as a field.
picture-alt = a candidate wallpaper by { $author }
picture-contrast = contrast
