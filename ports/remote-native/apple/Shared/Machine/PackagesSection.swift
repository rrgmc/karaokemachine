import KmRemoteNative
import SwiftUI

/// Setup's part about the packages: which of them this phone's lists show.
struct PackagesSection: View {
    @Environment(RemoteStore.self) private var store
    @State private var packages: [PackageSetting]

    /// `packages` for a caller that has read them.
    init(packages: [PackageSetting] = []) { _packages = State(initialValue: packages) }

    var body: some View {
        let words = store.words
        Group {
            // With one package there is nothing to choose.
            if packages.count > 1 {
                VStack(alignment: .leading, spacing: 8) {
                    SectionTitle(text: words("tab-packages"))
                    Text(verbatim: words.packagesHint)
                        .font(.detail)
                        .foregroundStyle(Color(.textDim))
                        .fixedSize(horizontal: false, vertical: true)
                    ForEach(packages, id: \.id) { package in
                        row(package)
                        RowLine()
                    }
                }
            }
        }
        // Again after the machine's list changed.
        .task(id: store.songsVersion) { await read() }
    }

    private func read() async {
        if let packages = await store.ask({ try await $0.packages() }) { self.packages = packages }
    }

    private func row(_ package: PackageSetting) -> some View {
        Toggle(isOn: shown(package)) {
            VStack(alignment: .leading, spacing: 2) {
                Text(verbatim: package.name).font(.body).foregroundStyle(Color(.text))
                Text(verbatim: details(package)).font(.detail).foregroundStyle(Color(.textDim))
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        .tint(Color(.action))
        .frame(minHeight: touchTarget)
    }

    private func details(_ package: PackageSetting) -> String {
        var parts = [package.songs]
        if package.uncurated { parts.append(store.words("package-flag-uncurated")) }
        if package.linked { parts.append(store.words("package-flag-linked")) }
        return parts.joined(separator: " · ")
    }

    private func shown(_ package: PackageSetting) -> Binding<Bool> {
        Binding {
            package.shown
        } set: { shown in
            Task {
                let said = await store.ask { try await $0.showPackage(id: package.id, shown: shown) }
                if let said {
                    store.say(said)
                    store.songsChanged()
                } else {
                    await read()
                }
            }
        }
    }
}
