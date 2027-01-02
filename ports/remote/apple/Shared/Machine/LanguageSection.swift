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

/// The version, for somebody who reports a fault, the licenses, and the privacy policy in the browser.
struct VersionLine: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 10) {
            if let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String {
                // A name and a number, the same in every language.
                Text(verbatim: "KaraokeMachine \(version)")
                    .font(.detail)
                    .foregroundStyle(Color(.textDim))
                    .accessibilityIdentifier("version")
            }
            FlowLayout(spacing: 8) {
                LicensesButton()
                // The address is a text of the catalog: each language has its own page.
                if let policy = URL(string: words("privacy-url")) {
                    Link(destination: policy) { Text(verbatim: words("privacy-link")) }
                        .buttonStyle(.remote(.plain, .field))
                        .accessibilityIdentifier("privacy")
                }
            }
        }
    }
}
