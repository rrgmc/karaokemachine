import KmRemoteNative
import SwiftUI

/// What a song's ⋯ menu offers, in its order. The Mac's menu bar has the same commands.
enum SongPress: CaseIterable {
    case next, now, plain, forSinger, youtube, unfile

    var icon: ImageResource {
        switch self {
        case .next: .up
        case .now: .play
        case .plain: .plusRing
        case .forSinger: .person
        case .youtube: .youtube
        case .unfile: .close
        }
    }

    func title(_ words: Wording) -> String {
        switch self {
        case .next: words("song-play-next")
        case .now: words("song-play-now")
        case .plain: words("song-plain")
        case .forSinger: words("song-for-singer")
        case .youtube: words("youtube-link")
        case .unfile: words("song-unfavorite")
        }
    }

    /// Whether the machine is asked. The others need only the song.
    fileprivate var asksTheMachine: Bool {
        switch self {
        case .next, .now, .plain, .forSinger: true
        case .youtube, .unfile: false
        }
    }
}

extension RemoteStore {
    /// Whether this phone may do it with this song. `folder` is the folder that lists the song.
    func offers(_ press: SongPress, for song: SongRecord, in folder: Int64?) -> Bool {
        switch press {
        case .next, .now: offers.interrupt
        case .plain: offers.addWithoutASinger
        case .forSinger: offers.runTheNight
        case .youtube: song.youtubeUrl.flatMap(URL.init) != nil
        case .unfile: folder != nil
        }
    }

    /// Why it can do nothing at this moment, or none.
    func refusal(of press: SongPress) -> String? {
        press.asksTheMachine && reach == .lost ? words("banner-unreachable") : nil
    }

    func press(
        _ press: SongPress, on song: SongRecord, in list: BrowseList, open: @MainActor (URL) -> Void
    ) {
        switch press {
        case .next: Task { await add(song.number, .next) }
        case .now: Task { await add(song.number, .now) }
        case .plain: Task { await add(song.number, .plain) }
        case .forSinger: addForSinger(song)
        case .youtube: if let link = song.youtubeUrl.flatMap(URL.init) { open(link) }
        case .unfile: list.removing = song
        }
    }
}
