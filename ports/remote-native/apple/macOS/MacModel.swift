import AppKit
import KmRemoteNative
import Observation
import UniformTypeIdentifiers

/// What the window, the Settings window and the menu bar share.
@MainActor @Observable
final class MacModel {
    /// The parts of the Settings window.
    enum Pane: Hashable { case machine, singers, packages, backup }

    let store: RemoteStore
    let screens: ScreenModels
    let machine: MachineModel
    let backup: BackupModel
    var pane = Pane.machine
    /// Asks the scene to open the Settings window, which only a view can do.
    var asksForSettings = false

    init(store: RemoteStore) {
        self.store = store
        screens = ScreenModels(store: store)
        machine = MachineModel(store: store)
        backup = BackupModel(store: store)
    }

    /// Searches the network. Several machines are something to choose from, in the Settings window.
    func searchForMachines() async {
        await machine.search()
        guard !machine.others.isEmpty, store.hasSongs else { return }
        pane = .machine
        asksForSettings = true
    }

    // MARK: The menu bar

    /// Does what a command says. **Not under a sheet**, whose folder or song another screen would take away
    /// from it. The player card alone is about no screen, so the commands go on over it.
    func run(_ command: MenuCommand) {
        let isBusy = NSApp.windows.contains { $0.isVisible && $0.attachedSheet != nil }
        guard !isBusy || screens.showsPlayer else {
            NSSound.beep()
            return
        }
        command.perform()
    }

    // MARK: Finding a song

    /// Puts the keyboard in the search field, from whatever screen is open.
    func findSong() {
        store.tab = .songs
        Task {
            // The field comes with the screen.
            for _ in 0..<20 {
                if SearchField.takeKeyboard(in: NSApp.keyWindow ?? NSApp.mainWindow) { return }
                try? await Task.sleep(for: .milliseconds(25))
            }
        }
    }

    // MARK: The backup

    /// Saves the favorites where somebody chooses.
    func saveBackup() async {
        guard await store.ask({ try await $0.backupContents() })?.any == true else {
            store.say(Said(tone: .info, text: store.words("backup-nothing")))
            return
        }
        guard let file = await store.ask({ try await $0.writeBackup() }) else { return }
        let panel = NSSavePanel()
        panel.nameFieldStringValue = file.name
        panel.allowedContentTypes = [.json]
        panel.canCreateDirectories = true
        guard await show(panel), let place = panel.url else { return }
        write(file, to: place)
    }

    /// Apart from the panel, which a test does not open.
    func write(_ file: BackupFile, to place: URL) {
        do {
            try Data(file.text.utf8).write(to: place, options: .atomic)
            store.say(
                Said(
                    tone: .good,
                    text: store.words("native-backup-saved-as", ["file": .text(text: place.lastPathComponent)])))
        } catch {
            // The system's own sentence says what is wrong with the place.
            store.say(Said(tone: .bad, text: error.localizedDescription))
        }
    }

    /// Reads a file that somebody chooses. What came of it is in the Settings window.
    func restoreBackup() async {
        let panel = NSOpenPanel()
        // Any text, because a file that came through a chat may have lost its ending.
        panel.allowedContentTypes = [.json, .text]
        panel.message = store.words("backup-choose-hint")
        guard await show(panel), let file = panel.url else { return }
        // An earlier result would stand in the place of a refusal.
        backup.path = []
        await backup.restore(from: file)
        pane = .backup
        asksForSettings = true
    }

    /// Over the window in front, or alone when there is none.
    private func show(_ panel: NSSavePanel) async -> Bool {
        if let window = NSApp.keyWindow, window.sheetParent == nil, window.attachedSheet == nil {
            return await panel.beginSheetModal(for: window) == .OK
        }
        return await panel.begin() == .OK
    }
}

/// The search field in a window's toolbar.
@MainActor enum SearchField {
    /// SwiftUI can present the field and cannot put the keyboard in it before macOS 15.
    static func takeKeyboard(in window: NSWindow?) -> Bool {
        let fields = window?.toolbar?.items.compactMap { $0 as? NSSearchToolbarItem } ?? []
        guard let field = fields.first else { return false }
        field.beginSearchInteraction()
        return true
    }
}
