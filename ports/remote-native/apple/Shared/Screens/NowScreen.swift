import KmRemoteNative
import SwiftUI

/// The song that plays and the controls that change how it sounds. What ends somebody's turn is on the
/// Queue tab.
struct NowScreen: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        NavigationStack {
            Group {
                if store.reach == .here, let now = store.now {
                    ScrollView {
                        PlayerCard(
                            model: .init(
                                now, position: store.position ?? now.position, offers: store.offers,
                                words: store.words),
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
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(.screen))
            .navigationTitle(Text(verbatim: store.words("tab-now")))
        }
    }
}
