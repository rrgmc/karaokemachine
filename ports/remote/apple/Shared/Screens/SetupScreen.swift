import KmRemoteNative
import SwiftUI

/// The machine, the singers, the access code, the backup, the language, newer releases, and what the app is.
struct SetupScreen: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        SetupStack(store: store) {
            ScrollViewReader { scroller in
                ScrollView {
                    VStack(alignment: .leading, spacing: 28) {
                        MachineSection(store: store)
                        SingerSection()
                        AccessSection()
                        BackupSection()
                        LanguageSection()
                        AboutSection(store: store)
                    }
                    .frame(maxWidth: 640, alignment: .leading)
                    .padding(16)
                    .frame(maxWidth: .infinity)
                }
                .environment(\.scroller, scroller)
            }
            .scrollDismissesKeyboard(.interactively)
            .background(Color(.screen))
            .screenTitle(store.words("tab-setup"))
        }
    }
}

extension EnvironmentValues {
    /// Scrolls the screen that a form is on, so that the form is not under the keyboard.
    @Entry var scroller: ScrollViewProxy?
}

/// The heading of one part of a screen.
struct SectionTitle: View {
    let text: String

    var body: some View {
        Text(verbatim: text)
            .font(.title3.weight(.semibold))
            .foregroundStyle(Color(.text))
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityAddTraits(.isHeader)
    }
}
