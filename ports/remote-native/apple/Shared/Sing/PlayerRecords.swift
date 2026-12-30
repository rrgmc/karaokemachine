import KmRemoteNative

// The core's player card, as the pieces that draw it take it.

extension NowPlaying {
    init(_ now: NowCard, words: Wording) {
        self.init(
            title: now.heading, artist: now.playing?.artist,
            singer: now.playing?.singer.map { "\(words("now-singer-for")) \($0)" },
            hint: now.playing?.demo == true ? words("demo-hint") : nil,
            warning: now.playerAway ? words("error-player-offline") : nil)
    }
}

extension Position {
    init(_ position: PositionRecord, words: Wording) {
        self.init(
            fraction: position.totalMs > 0 ? Double(position.elapsedMs) / Double(position.totalMs) : 0,
            elapsed: position.elapsed, total: position.total, label: words("song-position"))
    }
}

extension PlayerCard.Model {
    init(_ now: NowCard, position: PositionRecord, offers: Offers, words: Wording) {
        self.init(now: NowPlaying(now, words: words), position: Position(position, words: words))
        if now.offersDemo, now.playing == nil, offers.transport {
            demo = .init(
                label: words("nobody-singing"), button: words("play-something"),
                unavailable: now.canStartDemo ? nil : words("native-demo-busy"))
        }
        guard offers.adjustTheSong else { return }
        key = .init(
            label: words("control-key"), value: now.key, down: words("control-key-down"),
            up: words("control-key-up"), reset: words("reset"), unavailable: now.keyHint)
        tempo = .init(
            label: words("control-tempo"), value: "\(now.tempoPercent)%", down: words("control-slower"),
            up: words("control-faster"), reset: words("reset"), unavailable: now.tempoHint)
        volume = .init(
            label: words("control-music"), spoken: words("control-volume"), value: Int(now.volumePercent))
        melody = .init(label: words("control-melody"), isOn: now.melodyOn, unavailable: now.melodyHint)
        noSong = now.playing == nil ? words("error-nothing-playing") : nil
    }
}

extension Transport {
    /// None for a phone that may not use it.
    init?(_ now: NowCard, offers: Offers, words: Wording) {
        guard offers.transport else { return nil }
        self.init(
            isPlaying: now.isPlaying,
            play: .init(short: words("transport-play"), long: words("transport-play")),
            pause: .init(short: words("transport-pause"), long: words("transport-pause")),
            restart: .init(short: words("transport-restart-short"), long: words("transport-restart")),
            skip: .init(short: words("transport-skip-short"), long: words("transport-skip")),
            stop: .init(short: words("transport-stop"), long: words("transport-stop")),
            noSong: now.playing == nil ? words("error-nothing-playing") : nil)
    }
}
