import KmRemoteNative
import SwiftUI

/// One command of the menu bar.
///
/// **Every command has a shortcut, and is in its menu at all times.** One that can do nothing now is
/// disabled, so that a menu has the same shape each time it is opened.
struct MenuCommand: Identifiable {
    let title: String
    let shortcut: KeyboardShortcut
    let isEnabled: Bool
    let perform: @MainActor () -> Void

    var id: String { title }

    init(
        _ title: String, _ key: KeyEquivalent, _ modifiers: EventModifiers = .command, isEnabled: Bool = true,
        perform: @escaping @MainActor () -> Void
    ) {
        self.title = title
        shortcut = KeyboardShortcut(key, modifiers: modifiers)
        self.isEnabled = isEnabled
        self.perform = perform
    }
}

/// What the menu bar holds, made from the present state of the app. Each menu is its groups, with a line
/// between two of them.
///
/// **No shortcut is one of the system's own for text**, such as `⌘←` or `⌘⌫`: the menu bar answers before a
/// text field does, and somebody who corrects a word would skip a song. The commands that end somebody's
/// turn take `⌃⌘`, which no single slip of a finger presses.
@MainActor struct MenuBar {
    let app: MacModel

    private var store: RemoteStore { app.store }
    private var screens: ScreenModels { app.screens }
    private var words: Wording { store.words }

    /// The window with the lists is there, which the first start does not have.
    private var isOpen: Bool { store.phase == .open && store.hasSongs }
    private var isHere: Bool { isOpen && store.reach == .here }

    var file: [[MenuCommand]] {
        [
            [
                MenuCommand("\(words("backup-save"))…", "s", [.command, .shift], isEnabled: isOpen) {
                    Task { await app.saveBackup() }
                },
                MenuCommand("\(words("backup-restore"))…", "o", isEnabled: isOpen) {
                    Task { await app.restoreBackup() }
                },
            ]
        ]
    }

    var find: [[MenuCommand]] {
        [[MenuCommand("\(words("native-find-song"))…", "f", isEnabled: isOpen) { app.findSong() }]]
    }

    var view: [[MenuCommand]] {
        func show(_ mode: BrowseMode, _ key: KeyEquivalent) -> MenuCommand {
            MenuCommand(mode.title(words), key, isEnabled: isOpen) { store.show(mode) }
        }
        return [
            [
                show(.songs, "1"), show(.artists, "2"), show(.favorites, "3"),
                MenuCommand(words("tab-now"), "4", isEnabled: isOpen) { store.tab = .now },
                MenuCommand(words("tab-queue"), "5", isEnabled: isOpen) { store.tab = .queue },
                MenuCommand(words("tab-host"), "6", isEnabled: isOpen && store.tabs.contains(.host)) {
                    store.tab = .host
                },
            ],
            [
                MenuCommand(
                    words("native-back"), "[",
                    isEnabled: isOpen && store.tab == .songs && screens.songs?.path.isEmpty == false
                ) { screens.songs?.path.removeLast() },
                MenuCommand(
                    words("native-player-show"), "p", [.command, .shift], isEnabled: isHere && store.tab != .now
                ) {
                    screens.showsPlayer.toggle()
                },
            ],
        ]
    }

    /// What can be done with the selected row of the list on the screen.
    var song: [[MenuCommand]] {
        let list = isOpen && store.tab == .songs ? screens.shownList : nil
        let song = list?.selectedSong
        func press(_ press: SongPress, _ key: KeyEquivalent, _ modifiers: EventModifiers) -> MenuCommand {
            let isOffered = song.map { store.offers(press, for: $0, in: list?.folder) } ?? false
            return MenuCommand(
                press.title(words), key, modifiers, isEnabled: isOffered && store.refusal(of: press) == nil
            ) {
                if let song, let list { store.press(press, on: song, in: list) { NSWorkspace.shared.open($0) } }
            }
        }
        return [
            [
                MenuCommand(
                    words("song-queue"), .return,
                    isEnabled: song != nil && store.offers.askForSongs && store.awayReason == nil
                ) {
                    if let song { Task { await store.add(song.number) } }
                },
                press(.next, .return, [.command, .option]),
                press(.now, .return, [.command, .control]),
                press(.plain, .return, [.command, .shift]),
                press(.forSinger, .return, [.command, .option, .shift]),
            ],
            [
                MenuCommand("\(words("song-favorite"))…", "d", isEnabled: song != nil) { list?.filing = song },
                press(.unfile, "d", [.command, .shift]),
            ],
            [press(.youtube, "y", .command)],
        ]
    }

    /// What can be done with the selected song of the queue.
    var queue: [[MenuCommand]] {
        let isShown = isHere && (store.tab == .queue || store.tab == .host)
        let entry = isShown ? store.queue.first { $0.id == screens.queueEntry?.id } : nil
        let entries = store.offers.changeTheQueue ? entry : nil
        func change(
            _ title: String, _ key: KeyEquivalent, _ change: QueueMove, _ can: KeyPath<QueueRecord, Bool>
        ) -> MenuCommand {
            MenuCommand(title, key, [.command, .option], isEnabled: entries?[keyPath: can] ?? false) {
                if let entries { Task { await store.change(entries.id, change) } }
            }
        }
        return [
            [
                change(words("queue-move-up"), .upArrow, .up, \.canMoveUp),
                change(words("queue-move-down"), .downArrow, .down, \.canMoveDown),
            ],
            [change(words("queue-remove"), .delete, .remove, \.canRemove)],
        ]
    }

    var player: [[MenuCommand]] {
        let now = isHere ? store.now : nil
        let isSong = now?.playing != nil
        let transports = now != nil && store.offers.transport
        let adjusts = now != nil && store.offers.adjustTheSong
        func press(
            _ title: String, _ key: KeyEquivalent, _ modifiers: EventModifiers = [.command, .control],
            if isEnabled: Bool, _ action: PlayerAction
        ) -> MenuCommand {
            MenuCommand(title, key, modifiers, isEnabled: isEnabled) { Task { await store.press(action) } }
        }
        let isPlaying = now?.isPlaying == true
        let key = adjusts && isSong && now?.canChangeKey == true
        let tempo = adjusts && isSong && now?.canChangeTempo == true
        let volume = Int(now?.volumePercent ?? 0)
        return [
            [
                press(
                    isPlaying ? words("transport-pause") : words("transport-play"), "p", .command, if: transports,
                    isPlaying ? .pause : .play),
                press(words("transport-restart"), .leftArrow, if: transports && isSong, .restart),
                press(words("transport-skip"), .rightArrow, if: transports, .skip),
                press(words("transport-stop"), ".", if: transports && isSong, .stop),
                press(
                    words("nobody-singing"), "g",
                    if: transports && !isSong && now?.offersDemo == true && now?.canStartDemo == true, .demo),
            ],
            [
                press(words("control-key-up"), .upArrow, if: key, .keyUp),
                press(words("control-key-down"), .downArrow, if: key, .keyDown),
                press(words("native-key-reset"), "k", if: key, .keyReset),
            ],
            [
                press(words("control-faster"), "=", if: tempo, .tempoUp),
                press(words("control-slower"), "-", if: tempo, .tempoDown),
                press(words("native-tempo-reset"), "0", if: tempo, .tempoReset),
            ],
            [
                press(
                    words("native-volume-up"), "]", if: adjusts && volume < 100, .volume(min(volume + 5, 100))),
                press(
                    words("native-volume-down"), "[", if: adjusts && volume > 0, .volume(max(volume - 5, 0))),
                press(
                    words("control-melody"), "m", if: adjusts && isSong && now?.canSwitchMelody == true,
                    .melody(now?.melodyOn != true)),
            ],
        ]
    }

    var host: [[MenuCommand]] {
        let evening = isHere && store.offers.runTheNight ? store.host : nil
        let isAccepting = evening?.accepting != false
        return [
            [
                MenuCommand(
                    isAccepting ? words("host-accepting-stop") : words("host-accepting-start"), "r",
                    [.command, .option], isEnabled: evening != nil
                ) { Task { await store.acceptRequests(!isAccepting) } }
            ],
            [
                MenuCommand(
                    words("host-kept-continue"), "e", [.command, .option], isEnabled: evening?.kept == true
                ) { Task { await store.continueEvening() } },
                MenuCommand("\(words("host-reset"))…", "n", [.command, .option], isEnabled: evening != nil) {
                    screens.asksForNewEvening = true
                },
            ],
        ]
    }

    var machine: [[MenuCommand]] {
        let card = app.machine.card
        let isIdle = app.machine.work == nil
        func page(_ title: String, _ key: KeyEquivalent, _ address: String?) -> MenuCommand {
            let link = store.connection.online ? address.flatMap(URL.init(string:)) : nil
            return MenuCommand(title, key, [.command, .shift], isEnabled: link != nil) {
                if let link { NSWorkspace.shared.open(link) }
            }
        }
        return [
            [
                MenuCommand(words("machine-refresh"), "r", isEnabled: isOpen && isIdle) {
                    Task { await app.machine.copySongs() }
                },
                MenuCommand(
                    words("machine-rescan-button"), "r", [.command, .shift],
                    isEnabled: store.phase == .open && isIdle && app.machine.canSearch
                ) { Task { await app.searchForMachines() } },
            ],
            [
                page(words("machine-open-browser"), "b", card?.webPage),
                page(words("book-link"), "l", card?.songBook),
            ],
        ]
    }

    /// Every menu, for a test.
    var all: [[[MenuCommand]]] { [file, find, view, song, queue, player, host, machine] }
}

/// One menu's commands. It is a view of its own, so that a change of the app draws the menus again.
struct MenuItems: View {
    let app: MacModel
    let menu: KeyPath<MenuBar, [[MenuCommand]]>

    var body: some View {
        let groups = MenuBar(app: app)[keyPath: menu]
        ForEach(groups.indices, id: \.self) { index in
            if index > 0 { Divider() }
            ForEach(groups[index]) { command in
                Button { app.run(command) } label: { Text(verbatim: command.title) }
                    .keyboardShortcut(command.shortcut)
                    .disabled(!command.isEnabled)
            }
        }
    }
}

struct RemoteCommands: Commands {
    let app: MacModel

    var body: some Commands {
        let words = app.store.words
        // One window, so there is no other one to open.
        CommandGroup(replacing: .newItem) {}
        CommandGroup(replacing: .importExport) { MenuItems(app: app, menu: \.file) }
        CommandGroup(after: .textEditing) { MenuItems(app: app, menu: \.find) }
        CommandGroup(before: .sidebar) {
            MenuItems(app: app, menu: \.view)
            Divider()
        }
        SidebarCommands()
        // A group, because Xcode 26 takes ten entries and no more.
        Group {
            CommandMenu(Text(verbatim: words("host-song"))) { MenuItems(app: app, menu: \.song) }
            CommandMenu(Text(verbatim: words("tab-queue"))) { MenuItems(app: app, menu: \.queue) }
            CommandMenu(Text(verbatim: words("native-menu-player"))) { MenuItems(app: app, menu: \.player) }
            CommandMenu(Text(verbatim: words("tab-host"))) { MenuItems(app: app, menu: \.host) }
            CommandMenu(Text(verbatim: words("tab-machine"))) { MenuItems(app: app, menu: \.machine) }
        }
        // The menu stays for the system's own search through the commands. The app has no help book.
        CommandGroup(replacing: .help) {}
    }
}
