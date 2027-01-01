import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// What is hidden until somebody asks for it: the extra buttons of the rows, and the transport of a wide window.
@MainActor
final class SwitchTests: XCTestCase {
    private let session = FakeSession()
    private let store = RemoteStore(languages: ["en"])

    func testTheExtraButtonsAreOffAtFirstAndRemembered() async {
        await store.open { [session] in session }
        XCTAssertFalse(store.showsExtras)
        store.showExtras(true)
        XCTAssertTrue(store.showsExtras, "at once")
        for _ in 0..<100 where !session.showsExtras { try? await Task.sleep(for: .milliseconds(5)) }
        let again = RemoteStore(languages: ["en"])
        await again.open { [session] in session }
        XCTAssertTrue(again.showsExtras)
    }

    /// A phone that may only ask for songs gets no ⋯ that would show it nothing.
    func testTheSwitchIsForAPhoneThatMayUseIt() {
        XCTAssertFalse(Samples.offers(.view).extraSteps)
        XCTAssertFalse(Samples.offers(.request).extraSteps)
        XCTAssertTrue(Samples.offers(.queue).extraSteps)
        XCTAssertTrue(Samples.offers(.control).extraSteps)
        XCTAssertTrue(Samples.offers(.host).extraSteps)
    }

    // MARK: A machine that is away

    private func access(_ level: AccessLevel, remembered: Bool) -> Update {
        .access(access: Samples.access(level, remembered: remembered))
    }

    private func isHere(_ online: Bool, _ store: RemoteStore) async {
        await store.changed(
            update: .connection(
                connection: Connection(
                    online: online, address: "http://192.168.1.5:8177", name: nil, reason: nil, hasDemo: false,
                    hasSongBook: false)))
        await store.changed(update: .now(now: Samples.now(online: online)))
    }

    func testTheButtonsStayAndSayWhyWhileTheMachineIsAway() async throws {
        let store = RemoteStore(languages: ["en"], waits: .init(trying: .milliseconds(60)))
        await store.open { [session] in session }
        XCTAssertFalse(store.offers.askForSongs)
        await isHere(false, store)
        await store.changed(update: access(.request, remembered: true))
        XCTAssertTrue(store.offers.askForSongs, "also before any machine answered")
        XCTAssertNil(store.awayReason, "a short gap changes nothing")

        await isHere(true, store)
        await store.changed(update: access(.host, remembered: false))
        XCTAssertNil(store.awayReason)
        store.tab = .host
        await isHere(false, store)
        await store.changed(update: access(.host, remembered: true))
        XCTAssertNil(store.awayReason)
        XCTAssertEqual(store.access?.remembered, false, "what the machine said counts until it is reported gone")
        for _ in 0..<100 where store.awayReason == nil { try await Task.sleep(for: .milliseconds(10)) }
        XCTAssertEqual(store.awayReason, "The karaoke machine is not reachable.")
        XCTAssertEqual(store.refusal(of: .now), store.awayReason)
        XCTAssertNil(store.refusal(of: .youtube))
        XCTAssertTrue(store.offers.interrupt)
        XCTAssertEqual(store.tab, .host, "the host's tab stays")

        await isHere(true, store)
        XCTAssertNil(store.awayReason, "and they can be pressed again")
        await store.changed(update: access(.view, remembered: false))
        XCTAssertFalse(store.offers.askForSongs, "only looking is an answer")
        XCTAssertEqual(store.tab, .songs)
    }

    // MARK: The transport

    @Observable final class Fold { var isOpen = false }

    private struct Screen: View {
        @Bindable var fold: Fold
        let staysOpen: Duration

        var body: some View {
            WideMiniTransport(
                now: .init(title: "Paper Lanterns", artist: "The Tin Sparrows"),
                transport: Samples.transport(isPlaying: true), show: "Show", hide: "Hide", isOpen: $fold.isOpen,
                staysOpen: staysOpen, act: { _ in }
            )
            .frame(width: 700)
        }
    }

    func testTheTransportFoldsAwayByItself() async throws {
        let fold = Fold()
        let close = show(Screen(fold: fold, staysOpen: .milliseconds(400)))
        defer { close() }
        fold.isOpen = true
        try await Task.sleep(for: .milliseconds(150))
        XCTAssertTrue(fold.isOpen, "not at once")
        for _ in 0..<100 where fold.isOpen { try await Task.sleep(for: .milliseconds(20)) }
        XCTAssertFalse(fold.isOpen)
    }

    /// Neither the queue under it nor the chevron moves: the height is the same.
    func testTheTransportMovesNothing() {
        func height(_ isOpen: Bool, _ now: NowPlaying) -> CGFloat? {
            let renderer = ImageRenderer(
                content: WideMiniTransport(
                    now: now, transport: Samples.transport(isPlaying: true), show: "Show", hide: "Hide",
                    isOpen: .constant(isOpen), act: { _ in }
                ).frame(width: 700))
            return renderer.cgImage.map { CGFloat($0.height) }
        }
        for now in [
            NowPlaying(title: "Paper Lanterns", artist: "The Tin Sparrows"), NowPlaying(title: "Nothing playing"),
            NowPlaying(title: String(repeating: "A very long title ", count: 8), artist: "Copper Lake"),
        ] {
            XCTAssertNotNil(height(true, now))
            XCTAssertEqual(height(true, now), height(false, now), now.title)
        }
    }

    /// Puts a view into a window, and returns what closes it.
    private func show(_ view: some View) -> () -> Void {
        #if os(macOS)
        let window = MacWindow(view)
        return { window.close() }
        #else
        let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
        let window = scene.map(UIWindow.init(windowScene:)) ?? UIWindow()
        window.rootViewController = UIHostingController(rootView: view)
        window.isHidden = false
        return { window.isHidden = true }
        #endif
    }
}
