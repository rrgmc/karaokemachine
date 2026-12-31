import KmRemoteNative
import SwiftUI

/// Adds a song for somebody: a name, a song, and the + of a song that was found.
struct HostForm: View {
    @Bindable var model: HostModel
    let singers: [HostSinger]

    @Environment(RemoteStore.self) private var store
    @FocusState private var focus: Field?

    private enum Field { case name, song }

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 12) {
            field(words("host-singer")) {
                HStack(spacing: 8) {
                    TextField(
                        words("host-singer"), text: $model.name, prompt: prompt(words("host-singer-placeholder"))
                    )
                    #if os(iOS)
                    .textInputAutocapitalization(.words)
                    #endif
                    .focused($focus, equals: .name)
                    .submitLabel(.next)
                    .onSubmit { focus = .song }
                    .fieldBox()
                    .accessibilityIdentifier("host-name")
                    names
                }
            }
            field(words("host-song")) {
                TextField(words("host-song"), text: $model.text, prompt: prompt(words("host-song-placeholder")))
                    #if os(iOS)
                    .textInputAutocapitalization(.never)
                    #endif
                    .focused($focus, equals: .song)
                    .submitLabel(.search)
                    .fieldBox()
                    .accessibilityIdentifier("host-song")
            }
        }
        .padding(.top, 8)
        .padding(.bottom, 4)
        .listRowSeparator(.hidden)
        // A name that was picked, here or in the list, is followed by its song.
        .onChange(of: model.name) { if focus != .name, !model.name.isEmpty { focus = .song } }
        if let found = model.found {
            if found.isEmpty {
                HostNothing(text: words("host-no-songs"))
            } else {
                ForEach(found, id: \.number) { row($0) }
            }
        }
    }

    private func row(_ song: SongRecord) -> some View {
        let words = store.words
        return SongRow(
            song: .init(
                title: song.title, artist: song.artist, number: "#\(song.number)", length: song.duration),
            labels: .init(
                queue: words("host-add"), favorite: "", favorited: "", more: words("row-actions-extra")),
            queue: {
                Task {
                    let isDone = await model.add(song.number)
                    // Without a name, the name is what is missing.
                    focus = isDone ? .song : model.name.isEmpty ? .name : focus
                }
            })
            .disabled(model.adding != nil)
    }

    /// The evening's singers, so that a name is typed once.
    @ViewBuilder private var names: some View {
        let named = singers.filter(\.named)
        if !named.isEmpty {
            Menu {
                ForEach(named, id: \.id) { singer in
                    Button { model.name = singer.label } label: { Text(verbatim: singer.label) }
                }
            } label: {
                Mark(.person)
            }
            .menuStyle(.button)
            .menuIndicator(.hidden)
            .buttonStyle(.remote(.soft, .round))
            .accessibilityLabel(store.words("host-singers"))
            .accessibilityIdentifier("host-names")
        }
    }

    private func field<Box: View>(_ label: String, @ViewBuilder _ box: () -> Box) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(verbatim: label)
                .font(.subheadline.weight(.medium))
                .foregroundStyle(Color(.text))
                // The box says it.
                .accessibilityHidden(true)
            box()
        }
    }

    private func prompt(_ text: String) -> Text { Text(verbatim: text).foregroundStyle(Color(.textDim)) }
}
