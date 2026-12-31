import KmRemoteNative
import SwiftUI

/// The Settings window, which is what *Setup* is on a phone. Each part of that long screen has a pane here.
struct MacSettings: View {
    @Bindable var app: MacModel

    static let size = CGSize(width: 580, height: 500)

    @State private var packages: [PackageSetting] = []

    var body: some View {
        let store = app.store
        let words = store.words
        Group {
            if store.phase == .open {
                TabView(selection: $app.pane) {
                    pane(.machine, words("tab-machine"), .gear) {
                        MachineSection(store: store, model: app.machine)
                        LanguageSection()
                        VersionLine()
                    }
                    pane(.singers, words("host-singers"), .person) {
                        SingerSection()
                        AccessSection()
                    }
                    // With one package there is nothing to choose.
                    if packages.count > 1 {
                        pane(.packages, words("tab-packages"), .folder) {
                            PackagesSection(packages: packages)
                        }
                    }
                    pane(.backup, words("backup-title"), .download) { BackupPane(app: app) }
                }
            } else {
                Color.clear
            }
        }
        .frame(width: Self.size.width, height: Self.size.height)
        .background(Color(.screen))
        .banners(connection: nil, notice: store.notice)
        .tint(Color(.action))
        .environment(store)
        .task(id: store.songsVersion) {
            // Not `ask`: the pane itself says why it cannot be read.
            packages = (try? await store.session?.packages()) ?? []
        }
    }

    private func pane(
        _ pane: MacModel.Pane, _ title: String, _ icon: ImageResource, @ViewBuilder content: () -> some View
    ) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 28) { content() }
                .padding(20)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .background(Color(.screen))
        .tabItem { Label { Text(verbatim: title) } icon: { Image(icon) } }
        .tag(pane)
    }
}

/// The backup with the Mac's own save and open panels, and what a restore came to.
struct BackupPane: View {
    let app: MacModel

    @Environment(RemoteStore.self) private var store
    @State private var contents: BackupContents?
    @State private var isPasting = false

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 16) {
            if app.backup.path.last == .done, let restored = app.backup.restored {
                Outcome(name: restored.added, detail: restored.detail)
                ForEach(restored.notes, id: \.self) { StepNote(text: $0) }
                StepNote(text: words("backup-unchanged"))
                Button { app.backup.path = [] } label: { Text(verbatim: words("folder-done")) }
                    .buttonStyle(.remote(.main, .field))
            } else {
                choices
            }
        }
        .task(id: store.songsVersion) { contents = await store.ask { try await $0.backupContents() } }
    }

    @ViewBuilder private var choices: some View {
        let words = store.words
        if let problem = app.backup.problem, !isPasting { StepNote(text: problem, isWarning: true) }
        if let contents, contents.any {
            Button { Task { await app.saveBackup() } } label: {
                BigChoice(icon: .download, name: "\(words("backup-save"))…", detail: contents.holds)
            }
            .buttonStyle(.plain)
        } else if contents != nil {
            StepNote(text: words("backup-nothing"))
        }
        Button { Task { await app.restoreBackup() } } label: {
            BigChoice(
                icon: .upload, name: "\(words("backup-restore"))…", detail: words("backup-restore-sub"))
        }
        .buttonStyle(.plain)
        StepNote(text: words("backup-add-only"))
        Fallback(title: words("backup-paste"), isOpen: $isPasting) {
            PasteBox(
                hint: words("backup-paste-hint"), button: words("backup-restore-button"),
                problem: app.backup.problem
            ) { text in
                Task { await app.backup.restore(text) }
            }
        }
    }
}
