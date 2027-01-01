import KmRemoteNative
import SwiftUI

/// One license in the list. Two can have the same title, so its place tells them apart.
struct ListedLicense: Identifiable, Hashable {
    let id: Int
    let license: License

    /// They are in the library, so this needs no session and no network.
    static func all() async -> [ListedLicense] {
        await Task.detached { licenses().enumerated().map { ListedLicense(id: $0, license: $1) } }.value
    }
}

/// The text of one license, under every name that it is for.
struct LicenseText: View {
    let license: License

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 12) {
                Text(verbatim: license.names ?? license.title)
                    .font(.headline)
                    .accessibilityAddTraits(.isHeader)
                    .accessibilityIdentifier("license-names")
                ForEach(Array(license.text.components(separatedBy: "\n\n").enumerated()), id: \.offset) { part in
                    Text(verbatim: part.element).font(.detail)
                }
            }
            .foregroundStyle(Color(.text))
            .stepColumn()
        }
        .background(Color(.screen))
    }
}

#if os(iOS)
/// The button that opens the licenses, which push over Setup.
struct LicensesButton: View {
    @Environment(RemoteStore.self) private var store
    @State private var isOpen = false

    var body: some View {
        Button { isOpen = true } label: { Text(verbatim: store.words("licenses-link")) }
            .buttonStyle(.remote(.plain, .field))
            .accessibilityIdentifier("licenses")
            .navigationDestination(isPresented: $isOpen) { LicensesPage() }
    }
}

private struct LicensesPage: View {
    @Environment(RemoteStore.self) private var store
    @State private var licenses: [ListedLicense] = []
    @State private var open: ListedLicense?

    var body: some View {
        let words = store.words
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 0) {
                StepNote(text: words("native-licenses-about")).padding(.bottom, 8)
                ForEach(licenses) { listed in
                    Button { open = listed } label: { row(listed.license) }
                        .buttonStyle(.plain)
                        .accessibilityIdentifier("license-\(listed.id)")
                    RowLine()
                }
            }
            .stepColumn()
        }
        .background(Color(.screen))
        .task { if licenses.isEmpty { licenses = await ListedLicense.all() } }
        .navigationDestination(item: $open) {
            LicenseText(license: $0.license)
                .navigationTitle(Text(verbatim: words("licenses-link")))
                .navigationBarTitleDisplayMode(.inline)
        }
        .navigationTitle(Text(verbatim: words("licenses-link")))
        .navigationBarTitleDisplayMode(.inline)
    }

    private func row(_ license: License) -> some View {
        HStack(spacing: 12) {
            Text(verbatim: license.title)
                .font(.label)
                .foregroundStyle(Color(.text))
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
            Mark(.right, size: 16).foregroundStyle(Color(.textDim))
        }
        .padding(.vertical, 10)
        .frame(minHeight: touchTarget)
        .contentShape(.rect)
    }
}
#else
/// The button that opens the licenses, in a sheet over the Settings window.
struct LicensesButton: View {
    @Environment(RemoteStore.self) private var store
    @State private var isOpen = false

    var body: some View {
        Button { isOpen = true } label: { Text(verbatim: "\(store.words("licenses-link"))…") }
            .buttonStyle(.remote(.plain, .field))
            .accessibilityIdentifier("licenses")
            .sheet(isPresented: $isOpen) { LicensesSheet() }
    }
}

/// The names beside the text of the chosen one.
struct LicensesSheet: View {
    static let size = CGSize(width: 720, height: 480)

    @Environment(RemoteStore.self) private var store
    @Environment(\.dismiss) private var dismiss
    @State private var licenses: [ListedLicense] = []
    @State private var chosen = 0

    var body: some View {
        let words = store.words
        VStack(spacing: 0) {
            StepNote(text: words("native-licenses-about")).padding(16)
            RowLine()
            HStack(spacing: 0) {
                List(licenses, selection: Binding { chosen } set: { chosen = $0 ?? chosen }) { listed in
                    Text(verbatim: listed.license.title)
                        .lineLimit(1)
                        .help(Text(verbatim: listed.license.title))
                }
                .frame(width: 240)
                .accessibilityIdentifier("licenses-list")
                Divider()
                Group {
                    if licenses.indices.contains(chosen) {
                        // Another text starts at its top.
                        LicenseText(license: licenses[chosen].license).id(chosen)
                    } else {
                        Color(.screen)
                    }
                }
                .frame(maxWidth: .infinity)
            }
            RowLine()
            Button { dismiss() } label: { Text(verbatim: words("native-close")) }
                .keyboardShortcut(.cancelAction)
                .accessibilityIdentifier("licenses-close")
                .padding(12)
                .frame(maxWidth: .infinity, alignment: .trailing)
        }
        .frame(width: Self.size.width, height: Self.size.height)
        .background(Color(.screen))
        .task { licenses = await ListedLicense.all() }
    }
}
#endif
