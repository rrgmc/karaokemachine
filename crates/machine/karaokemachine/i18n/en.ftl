# What the lyric sync editor says on its own screen. See `src/sync.rs`.
#
# The key caps (Space, Ctrl+S) are in the source, since they are what is printed on the keys.

## The window and the line at its head

sync-window-title = Lyric sync - { $title }
sync-mode-tapping = TAPPING
sync-mode-review = REVIEW
sync-playing = Playing
sync-paused = Paused
sync-status = { $transport }   { $position } / { $length }   tempo { $tempo }%   { $tapped } of { $total } tapped
sync-status-unsaved = { $status }   not saved
sync-channel = channel { $number }
sync-channel-named = channel { $number } ({ $name })
sync-vocal-label = Vocal line: { $channel }
sync-vocal-label-silenced = Vocal line: { $channel }, muted
sync-vocal-label-detecting = Vocal line: detecting from your taps
sync-vocal-label-not-found = Vocal line: not found. Press M to choose one
sync-vocal-label-no-channel = Vocal line: this file has no melodic channel
# The selected word inside its line, and where it starts.
sync-selected-at = { $line }   at { $time }

## Messages

sync-start = Press Enter to start the song, then press Space on each word
# The editor was opened on a file's own words, and on a file to go on tapping.
sync-reopened = Showing the file's words with their current timing. Move words as needed, then press Ctrl+S to save
sync-continued = { $tapped } words already have timing. Press Enter to play from the next word
sync-unsaved-close = Not saved. Press Ctrl+S to save, or close again to quit without saving
sync-unsaved-esc = Not saved. Press Ctrl+S to save, or Esc again to quit without saving
sync-saved = Saved { $tapped } of { $total } words to { $file }
sync-not-saved = Not saved: { $reason }
sync-words-saved = Saved the words as text to { $file }
sync-words-exist = { $file } already exists, so the words were not saved
sync-nothing-to-review = No words are tapped yet, so there is nothing to review
sync-tapping-again = Tapping resumed from the next word
sync-cleared = All taps cleared. Press Enter to play, or Ctrl+Shift+Backspace again to restore them
sync-clear-undone = Taps restored
sync-review-so-far = Reviewing the { $tapped } words tapped so far. Press R to go back to tapping
sync-all-tapped = All words are tapped. Press R to review, or Backspace to undo the last tap
sync-review-all = Reviewing. The song plays again with your timing so you can check it. Press R to go back to tapping
sync-all-tapped-no-vocal = All words are tapped, but your taps do not match any channel. Press M to choose the vocal line
sync-paused-tap = The song is paused. Press Enter to play
sync-word-ends = "{ $word }" ends here
sync-end-refused = E can only end a word after it starts, while the song is playing
sync-vocal-is = The vocal line is { $channel }. Press V to mute it and hear the rest
sync-vocal-is-silenced = The vocal line is { $channel }, and it is muted
sync-no-vocal = No vocal line selected. Press M to choose a channel
sync-silenced = { $channel } is muted. Press V to unmute it
sync-sounds-again = { $channel } is unmuted
sync-taps-follow = Your taps match { $channel }, so it is now the vocal line. Press M to change it
sync-snapped = Moved { $moved } words onto the notes of { $channel }. Press Ctrl+Z to undo
sync-snap-undone = The words are back where you tapped them
sync-no-audio = No audio output. Retrying
sync-audio-back = Audio output restored

## The key list: what a row's keys act on, then what each key does

sync-row-tap = TAP
sync-row-word = WORD
sync-row-song = SONG
sync-row-notes = NOTES
sync-row-file = FILE
sync-key-next-word = next word
sync-key-end-word = end the word
sync-key-undo = undo
sync-key-tap-line-again = tap this line again
sync-key-play-pause = play / pause
sync-key-seek = 5 s
sync-key-tempo = slower / faster
sync-key-vocal-next = next channel as the vocal line (Shift: previous)
sync-key-silence = mute it
sync-key-save = save
sync-key-save-words = save the words as a .txt file, if none exists
sync-key-leave = quit
sync-key-hide-keys = hide these keys
sync-key-show-keys = show keys
sync-key-review-so-far = review what is tapped so far
sync-key-back-to-tapping = back to tapping
sync-key-clear = clear every tap
sync-key-select = select
sync-key-select-sung = select the word being sung
sync-key-end-here = end here
sync-key-move = move 10 ms (Shift 50)
sync-key-play-line = play this line
sync-key-snap = move the words onto the vocal line's notes (Ctrl+Z to undo)
