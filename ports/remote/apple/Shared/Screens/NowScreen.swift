import KmRemoteNative
import SwiftUI

/// The song that plays and the controls that change how it sounds. What ends somebody's turn is on the
/// Queue tab.
struct NowScreen: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        NavigationStack {
            NowCardView()
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(Color(.screen))
                .screenTitle(store.words("tab-now"))
        }
    }
}

/// The player card of the machine, for a screen and for the sheet over the sidebar.
struct NowCardView: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        if store.reach == .here, let now = store.now {
            ScrollView {
                PlayerCard(
                    model: .init(
                        now, next: store.queue.first, position: store.position ?? now.position,
                        offers: store.offers, words: store.words),
                    act: store.press
                )
                .frame(maxWidth: 560)
                .padding(16)
                .frame(maxWidth: .infinity)
            }
        } else {
            MachineAway()
        }
    }
}
