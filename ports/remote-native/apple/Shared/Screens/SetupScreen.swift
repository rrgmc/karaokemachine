import KmRemoteNative
import SwiftUI

/// The machine and the packages. Milestone 6 adds the rest of Setup, a section each.
struct SetupScreen: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        SetupStack(store: store) {
            ScrollView {
                VStack(alignment: .leading, spacing: 28) {
                    MachineSection(store: store)
                    PackagesSection()
                    BackupSection()
                }
                .frame(maxWidth: 640, alignment: .leading)
                .padding(16)
                .frame(maxWidth: .infinity)
            }
            .scrollDismissesKeyboard(.interactively)
            .background(Color(.screen))
            .screenTitle(store.words("tab-setup"))
        }
    }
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
