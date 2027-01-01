import Foundation
import KmRemoteNative
import Observation

/// Everything that the screens read. It holds the one session, and turns each of its updates into
/// state on the main actor.
///
/// **There is one, and every screen reads it** from the environment. A screen that appears asks for
/// nothing that is here. What only one screen shows, such as a page of songs, that screen's own model
/// reads through `ask`.
@MainActor @Observable
final class RemoteStore {
    enum Phase: Equatable {
        case opening
        /// The session did not open, and why.
        case failed(String)
        case open
    }

    /// Whether *Now* and *Queue* have something true to show.
    enum Reach {
        /// The machine answers, or was silent for less than `Waits.trying`.
        case here
        /// Nothing is known yet, or it is tried again after it was lost.
        case trying
        case lost
    }

    /// How long things wait. A test makes them short.
    struct Waits {
        /// Before a machine that does not answer is worth a word. A phone that comes back to the front
        /// is offline for less than a second.
        var trying = Duration.seconds(5)
        /// The reason is shown for this long, and a quiet line after it.
        var lost = Duration.seconds(8)
        var notice = NoticeBanner.duration
        var badge = Duration.seconds(3)
        /// After the answer to a press, for the updates that were on their way. See `Held`.
        var settling = Duration.milliseconds(500)
    }

    private(set) var phase = Phase.opening
    private(set) var session: Session?
    private(set) var words: Wording

    // What the session tells, each the newest.
    private(set) var connection = Connection(
        online: false, address: nil, name: nil, reason: nil, hasDemo: false, hasSongBook: false)
    private var card = Held<NowCard?>(nil)
    var now: NowCard? { card.shown }
    private(set) var position: PositionRecord?
    private var line = Held<[QueueRecord]>([])
    var queue: [QueueRecord] { line.shown }
    private(set) var waiting: [WaitingSong] = []
    private(set) var singers: PhoneSingers?
    private(set) var mySongs: MySongs?
    private var evening = Held<HostLists?>(nil)
    /// The evening as the host sees it. None below the host level.
    var host: HostLists? { evening.shown }
    private(set) var access: AccessState?
    private(set) var copying = CopyProgress.idle

    /// Whether this device holds a song list. Without one, the app shows the first start.
    private(set) var hasSongs = false
    /// Another number whenever a list of songs has to be read again. See `songsChanged()`.
    private(set) var songsVersion = 0
    /// Whether the system refuses this app the local network.
    private(set) var isNetworkDenied = false

    /// The tab on the screen.
    var tab = AppTab.songs {
        didSet { if tab != oldValue { screenOpened() } }
    }
    /// The list that another tab wants on the Songs tab, until it is there.
    var askedMode: BrowseMode?
    /// A song that somebody sent from the Songs tab to the host's form, which takes it from here.
    var songForHost: SongRecord?

    /// Whether the rows of songs show their extra buttons, such as *play now*. The phone remembers it.
    private(set) var showsExtras = false

    private(set) var notice: Notice?
    /// What is said while the machine does not answer, or none while it does.
    private(set) var gap: MachineGap?
    /// The answer on each row that was just pressed, by the song's number.
    private(set) var badges: [Int32: RowBadge.Answer] = [:]
    /// The question on each row whose song is in the queue already. It stays until somebody answers.
    var questions: [Int32: String] = [:]
    /// The songs that are being added, so that a second tap on a row adds nothing twice.
    var adding: Set<Int32> = []
    /// From the moment it is said until the machine answers again.
    private var isLost = false

    private let waits: Waits
    private let network: LocalNetwork?
    private var noticeEnds: Task<Void, Never>?
    private var gapMoves: Task<Void, Never>?
    private var badgesEnd: [Int32: Task<Void, Never>] = [:]

    init(languages: [String], waits: Waits = Waits(), network: LocalNetwork? = nil) {
        words = Wording(languages: languages)
        self.waits = waits
        self.network = network
    }

    // MARK: Opening

    /// Opens the session and follows it. The screens are there before any machine is found.
    func open(_ opening: () async throws -> Session) async {
        phase = .opening
        do {
            let session = try await opening()
            words = Wording(session.words())
            connection = session.connection()
            showsExtras = session.extraActions()
            hasSongs = try await session.hasSongs()
            self.session = session
            try session.follow(listener: self)
            phase = .open
            connectionChanged()
        } catch {
            phase = .failed(sentence(of: error).text)
        }
    }

    /// The app is in front again.
    func resume() {
        guard let session else { return }
        // What was said is as old as the moment the app went away.
        settleGap()
        connectionChanged()
        session.resume()
    }

    /// Another screen is in front. The machine is asked again what this phone may do.
    func screenOpened() { session?.screenOpened() }

    // MARK: Asking

    /// Asks the session for something, and shows the sentence when it fails.
    @discardableResult
    func ask<Answer>(_ work: @MainActor (Session) async throws -> Answer) async -> Answer? {
        guard let session else { return nil }
        do {
            return try await work(session)
        } catch {
            say(sentence(of: error))
            return nil
        }
    }

    /// The sentence of any failure. Every one of the session's has its own.
    func sentence(of error: any Error) -> Said {
        if case SessionError.Failed(_, let said) = error { return said }
        return Said(tone: .bad, text: words("error-failed"))
    }

    /// Makes every list of songs read its rows again: after another favorite or language.
    func songsChanged() { songsVersion += 1 }

    /// Goes to one of the lists of the Songs tab.
    func show(_ mode: BrowseMode) {
        askedMode = mode
        tab = .songs
    }

    /// Chooses the app's language, or follows the device with none. The session tells everything that
    /// holds a sentence again.
    func setLanguage(_ tag: String?) async {
        guard let session, await ask({ try await $0.setLanguage(tag: tag) }) != nil else { return }
        words = Wording(session.words())
        songsChanged()
    }

    /// Shows the extra buttons on every row of songs, or hides them.
    func showExtras(_ shown: Bool) {
        showsExtras = shown
        Task { await ask { try await $0.showExtraActions(shown: shown) } }
    }

    // MARK: Saying

    /// Shows a sentence in the banner. A newer one takes its place.
    func say(_ said: Said) {
        notice = Notice(said)
        noticeEnds?.cancel()
        noticeEnds = after(waits.notice) { $0.notice = nil }
    }

    /// Shows the answer to a press on a song's own row.
    func mark(_ number: Int32, _ answer: RowBadge.Answer) {
        badges[number] = answer
        badgesEnd[number]?.cancel()
        badgesEnd[number] = after(waits.badge) {
            $0.badges[number] = nil
            $0.badgesEnd[number] = nil
        }
    }

    // MARK: Pressing

    /// A press on the key, the tempo, the volume or the melody. The card stands still until it is over.
    func adjust(_ control: Control) async {
        card.press()
        let answer = await ask { try await $0.control(control: control) }
        // A machine that did not answer sends an empty card. `gap` says it better.
        if let now = answer?.now, now.online { card.answer(now) }
        if let said = answer?.said { say(said) }
        release { $0.card.release() }
    }

    /// Moves or removes a song of the queue. `expected` is the queue as somebody dragged it.
    func change(_ entry: Int64, _ change: QueueMove, expecting expected: [QueueRecord]? = nil) async {
        let before = queue
        line.press(expecting: expected)
        let answer = await ask { try await $0.changeQueue(entry: entry, change: change) }
        // No answer, or one from a machine that is gone, leaves the queue as it was.
        line.answer(connection.online ? answer?.queue ?? before : before)
        if let said = answer?.said { say(said) }
        release { $0.line.release() }
    }

    /// A press of the host's. `expected` is the evening that it leads to, where that is known already.
    @discardableResult
    func changeEvening(
        expecting expected: HostLists? = nil, _ work: @MainActor (Session) async throws -> HostAnswer
    ) async -> HostAnswer? {
        let before = host
        evening.press(expecting: expected.map(Optional.some))
        let answer = await ask(work)
        evening.answer(connection.online ? answer?.lists ?? before : before)
        if let said = answer?.said { say(said) }
        release { $0.evening.release() }
        return answer
    }

    private func release(_ held: @escaping @MainActor (RemoteStore) -> Void) {
        _ = after(waits.settling, held)
    }

    // MARK: What this phone may do

    /// While the machine is away, what it offered last. A control then stays in its place, disabled with
    /// `awayReason`.
    var offers: Offers { access?.offers ?? .none }

    /// Why a control that asks the machine can do nothing now, or none. It comes and goes with `gap`, and
    /// not at each short gap in the connection.
    var awayReason: String? { reach == .lost ? words("banner-unreachable") : nil }

    /// The same with the reason that is known, for a sentence of its own on the screen.
    var lostReason: String {
        isNetworkDenied ? words("native-network-denied") : connection.reason ?? words("banner-unreachable")
    }

    /// Which machine is tried again: its name, or its address while it has told no name.
    var retrying: String? {
        guard !isNetworkDenied, let machine = connection.name ?? connection.place else { return nil }
        return "\(words("banner-retrying")) \(machine)"
    }

    /// The tabs that this phone's access level reaches.
    var tabs: [AppTab] { AppTab.allCases.filter { $0 != .host || offers.runTheNight } }

    // MARK: The connection

    var reach: Reach {
        if isLost { return gap == nil ? .trying : .lost }
        return now?.online == true ? .here : gap == nil ? .trying : .lost
    }

    /// The length of the queue, for the mark beside its name. None while the queue itself is not shown.
    var queueCount: Int { reach == .here ? queue.count : 0 }

    private func connectionChanged() {
        if connection.online {
            settleGap()
            isLost = false
            isNetworkDenied = false
            network?.stop()
            return
        }
        network?.watch { [weak self] in self?.networkIs(denied: $0) }
        if gapMoves == nil {
            gapMoves = after(waits.trying) { store in
                store.gap = store.lostGap
                store.isLost = true
                store.gapMoves = store.after(store.waits.lost) { $0.gap = $0.quietGap }
            }
        } else if gap != nil {
            // The reason or the address changed under it.
            gap = if case .lost = gap { lostGap } else { quietGap }
        }
    }

    private func settleGap() {
        gapMoves?.cancel()
        gapMoves = nil
        gap = nil
    }

    private var lostGap: MachineGap {
        if !isNetworkDenied, connection.address == nil { return quietGap }
        return .lost(reason: lostReason, detail: retrying)
    }

    private var quietGap: MachineGap {
        if isNetworkDenied { return .trying(words("native-network-denied")) }
        return .trying(connection.address == nil ? words("connection-looking") : words("reconnecting"))
    }

    private func networkIs(denied: Bool) {
        guard isNetworkDenied != denied else { return }
        isNetworkDenied = denied
        if denied {
            if gap != nil { gap = lostGap }
        } else {
            session?.resume()
        }
    }

    private func after(_ wait: Duration, _ act: @escaping @MainActor (RemoteStore) -> Void)
        -> Task<Void, Never>
    {
        Task { [weak self] in
            try? await Task.sleep(for: wait)
            guard !Task.isCancelled, let self else { return }
            act(self)
        }
    }
}

extension RemoteStore: SessionListener {
    func changed(update: Update) async {
        switch update {
        case .connection(let connection):
            self.connection = connection
            connectionChanged()
        case .now(let now):
            card.hear(now)
            // The card holds a newer position than the last one told.
            position = now.position
        case .position(let position):
            self.position = position
        case .queue(let queue):
            line.hear(queue)
        case .waiting(let waiting):
            self.waiting = waiting
        case .singers(let singers):
            self.singers = singers
        case .mySongs(let mine):
            mySongs = mine
        case .host(let host):
            evening.hear(host)
        case .access(let access):
            // The same as before, from a machine that is away: `reach` says so, after a moment.
            if access.remembered, let held = self.access, !held.remembered, held.level == access.level,
                held.room == access.room
            {
                return
            }
            self.access = access
            if !tabs.contains(tab) { tab = .songs }
        case .copying(let progress):
            copying = progress
            if case .done(_, let changed) = progress {
                hasSongs = true
                if changed { songsChanged() }
            }
        }
    }
}
