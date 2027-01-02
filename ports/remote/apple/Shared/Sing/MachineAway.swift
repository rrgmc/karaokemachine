import SwiftUI

/// What *Now* and *Queue* show while there is nothing true to show: the song and the queue are the
/// machine's, and old ones would look like the present.
///
/// The list of songs is on the device, so the Songs tab goes on as before.
struct MachineAway: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        ScrollView {
            if store.reach == .lost {
                EmptyState(
                    icon: .alert, message: store.lostReason,
                    hint: [store.retrying, words("native-lost-hint")].compactMap { $0 }.joined(separator: "\n\n"),
                    offer: .init(title: words("native-try-again")) { store.resume() },
                    tint: Color(.alert))
            } else {
                LoadingState(
                    message: store.connection.address == nil
                        ? words("connection-looking") : words("reconnecting"))
            }
        }
        .padding(.horizontal, 16)
    }
}
