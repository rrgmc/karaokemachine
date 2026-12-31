#if DEBUG
import KmRemoteNative

/// What a machine tells about singing, for `FakeSession`.
extension Samples {
    nonisolated static func offers(_ level: AccessLevel) -> Offers {
        let queue = level == .queue || level == .control || level == .host
        let control = level == .control || level == .host
        return Offers(
            askForSongs: level != .view, addWithoutASinger: queue, adjustTheSong: queue, interrupt: control,
            changeTheQueue: control, transport: control, runTheNight: level == .host)
    }

    nonisolated static func access(
        _ level: AccessLevel, takesACode: Bool = true, remembered: Bool = false
    ) -> AccessState {
        AccessState(
            level: level, label: "", room: level, offers: offers(level), takesACode: takesACode,
            remembered: remembered)
    }

    /// A song that is played, or a machine at rest with an empty `title`.
    nonisolated static func now(
        _ title: String = "Paper Lanterns", key: String = "0", tempo: Int32 = 100, volume: Int32 = 80,
        melody: Bool = true, elapsed: Int32 = 60_000, hint: String? = nil, online: Bool = true,
        canStartDemo: Bool = false
    ) -> NowCard {
        let isPlaying = !title.isEmpty
        return NowCard(
            playing: isPlaying
                ? Playing(title: title, artist: "The Tin Sparrows", singer: "Ana", demo: false) : nil,
            heading: isPlaying ? title : "Nothing playing",
            position: PositionRecord(
                elapsed: "1:00", total: "3:44", elapsedMs: isPlaying ? elapsed : 0,
                totalMs: isPlaying ? 224_000 : 0),
            isPlaying: isPlaying, online: online, playerAway: false, offersDemo: true,
            canStartDemo: canStartDemo, key: key, canChangeKey: hint == nil, keyHint: hint,
            tempoPercent: tempo, canChangeTempo: hint == nil, tempoHint: hint, melodyOn: melody,
            canSwitchMelody: hint == nil, melodyHint: hint, volumePercent: volume)
    }

    /// A queue of these titles, whose entries are numbered from 10.
    nonisolated static func queue(_ titles: String...) -> [QueueRecord] {
        titles.enumerated().map { index, title in
            QueueRecord(
                id: Int64(index + 10), place: Int32(index + 1), title: title, artist: "The Tin Sparrows",
                singer: "Ana", singerId: 1, singerColor: 1, wait: "~\(index * 4) min", canMoveUp: index > 0,
                canMoveDown: index < titles.count - 1, canRemove: true)
        }
    }

    nonisolated static func singers(_ names: String..., current: Int64 = 1) -> PhoneSingers {
        PhoneSingers(
            singers: names.enumerated().map { index, name in
                PhoneSinger(
                    id: Int64(index + 1), label: name, current: Int64(index + 1) == current,
                    color: Int32(index + 1))
            }, singingAs: names.isEmpty ? "" : names[Int(current) - 1])
    }

    /// An evening as the host sees it: three singers, and a request for each number of `waiting`.
    nonisolated static func evening(
        waiting: [Int64] = [1, 2], accepting: Bool = true, kept: Bool = false
    ) -> HostLists {
        let titles = ["Second Hand Moon", "Neon Orchard", "Kite Season"]
        return HostLists(
            kept: kept, accepting: accepting,
            singers: [
                HostSinger(
                    id: 1, label: "Ana", color: 1, phone: true, named: true,
                    counts: "1 sung, 1 in the queue, 1 waiting"),
                HostSinger(
                    id: 2, label: "Otto", color: 2, phone: false, named: true,
                    counts: "0 sung, 1 in the queue, 1 waiting"),
                HostSinger(
                    id: 3, label: "Guest 4", color: 3, phone: true, named: false,
                    counts: "0 sung, 0 in the queue, 0 waiting"),
            ],
            waiting: waiting.map { id in
                WaitingSong(
                    id: id, title: titles[Int(id - 1) % titles.count], singer: id % 2 == 1 ? "Ana" : "Otto",
                    singerId: id % 2 == 1 ? 1 : 2, singerColor: id % 2 == 1 ? 1 : 2)
            })
    }
}
#endif
