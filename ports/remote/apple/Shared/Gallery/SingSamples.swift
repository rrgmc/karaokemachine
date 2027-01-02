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

    nonisolated static func songCount(_ songs: Int, _ language: String) -> String {
        let word = language == "en" ? "song" : "música"
        return "\(songs) \(word)\(songs == 1 ? "" : "s")"
    }

    /// Invented songs, for a picture that looks like an evening.
    nonisolated private static let songs: [SongRecord] = [
        ("A Lantern for Tuesday", "Copper Lake", "3:41", "en"), ("Águas de Setembro", "Marina Valadão", "4:05", "pt"),
        ("Borrowed Umbrella", "The Tin Sparrows", "3:12", "en"), ("Canção do Bonde", "Trio Laranjeira", "2:58", "pt"),
        ("Cardboard Crown", "Nell Harrow", "3:27", "en"), ("Estrela de Papel", "Marina Valadão", "3:50", "pt"),
        ("Half Past Summer", "Copper Lake", "4:18", "en"), ("Harbor", "The Tin Sparrows", "3:44", "en"),
        ("Kite Season", "Nell Harrow", "3:05", "en"), ("Neon Orchard", "Velvet Static", "4:32", "en"),
        ("Paper Lanterns", "The Tin Sparrows", "3:44", "en"), ("Quintal de Casa", "Trio Laranjeira", "3:16", "pt"),
        ("Second Hand Moon", "Velvet Static", "3:59", "en"), ("Slow Train Home", "Copper Lake", "5:02", "en"),
    ].enumerated().map { index, song in
        SongRecord(
            number: Int32(1021 + index * 37), title: song.0, artist: song.1, duration: song.2, language: song.3,
            tags: [], starred: index % 4 == 2, youtubeUrl: index % 3 == 0 ? "https://www.youtube.com/watch?v=x" : nil)
    }

    nonisolated static func library(_ request: BrowseRequest, _ language: String) -> Browse {
        func count(_ songs: Int) -> String { songCount(songs, language) }
        func browse(_ rows: Rows, folder: String? = nil) -> Browse {
            Browse(
                rows: rows, more: false, total: nil, summary: "", empty: "", folderName: folder, notHere: [],
                languages: [], tagChoices: [], offersInitials: true, packageProblems: [])
        }
        switch request.mode {
        case .songs: return browse(.songs(songs: songs))
        case .artists:
            let rows = Set(songs.compactMap(\.artist)).sorted().map { name in
                ArtistRow(name: name, count: count(songs.filter { $0.artist == name }.count))
            }
            return browse(.artists(artists: rows))
        case .favorites:
            guard request.folder == nil else {
                return browse(.songs(songs: songs.filter(\.starred)), folder: "Duets")
            }
            return browse(
                .folders(folders: [
                    FolderRow(id: 1, name: "Duets", count: count(4)),
                    FolderRow(id: 2, name: "Sexta-feira", count: count(11)),
                ]))
        }
    }
}
#endif
