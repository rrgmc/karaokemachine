import KmRemoteNative

// What the host's presses do. Each is answered with the lists that the machine then has.
extension RemoteStore {
    /// Refuses a request, or lets it into the queue before its singer's turn.
    func decide(_ request: Int64, _ change: RequestChange) async {
        let expected = host.map { lists in
            HostLists(
                kept: lists.kept, accepting: lists.accepting, singers: lists.singers,
                waiting: lists.waiting.filter { $0.id != request })
        }
        await changeEvening(expecting: expected) {
            try await $0.changeRequest(request: request, change: change)
        }
    }

    func changeSinger(_ singer: Int64, _ change: SingerChange) async {
        await changeEvening { try await $0.changeSinger(singer: singer, change: change) }
    }

    /// Takes a singer from its phone, and says what the guest does next: on the other phone, and not here.
    func moveToAnotherPhone(_ singer: HostSinger) async {
        let answer = await changeEvening { try await $0.changeSinger(singer: singer.id, change: .reissue) }
        if let answer, answer.said == nil {
            say(Said(tone: .info, text: words("native-singer-moved", ["name": .text(text: singer.label)])))
        }
    }

    func acceptRequests(_ accepting: Bool) async {
        let expected = host.map { lists in
            HostLists(
                kept: lists.kept, accepting: accepting, singers: lists.singers, waiting: lists.waiting)
        }
        await changeEvening(expecting: expected) { try await $0.acceptRequests(accepting: accepting) }
    }

    func continueEvening() async { await changeEvening { try await $0.continueEvening() } }

    func startNewEvening() async { await changeEvening { try await $0.newEvening() } }

    /// Opens the host's form with a song of the Songs tab in it.
    func addForSinger(_ song: SongRecord) {
        songForHost = song
        tab = .host
    }
}
