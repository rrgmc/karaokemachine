import KmRemoteNative
import SwiftUI

/// Setup's part about the language of the app, which follows the device until somebody chooses one.
struct LanguageSection: View {
    @Environment(RemoteStore.self) private var store
    @State private var chosen: String?

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 14) {
            SectionTitle(text: words("language-picker"))
            FilterMenu(
                name: words("language-picker"), all: words("native-language-device"),
                options: languages().map { .init(id: $0.tag, title: $0.name) }, choice: choice
            )
            .accessibilityIdentifier("language")
        }
        .onAppear { chosen = store.session?.chosenLanguage() }
    }

    private var choice: Binding<String?> {
        Binding { chosen } set: { tag in
            chosen = tag
            Task { await store.setLanguage(tag) }
        }
    }
}

/// The version, at the end of Setup, for somebody who reports a fault.
struct VersionLine: View {
    var body: some View {
        if let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String {
            // A name and a number, the same in every language.
            Text(verbatim: "KaraokeMachine \(version)")
                .font(.footnote)
                .foregroundStyle(Color(.textDim))
                .accessibilityIdentifier("version")
        }
    }
}
