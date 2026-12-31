#if DEBUG
import SwiftUI

/// Every shared piece with its samples. A debug build alone has it.
///
/// **A new piece gets a case here**, and then the pictures and the accessibility audit include it.
enum GalleryPage: String, CaseIterable, Identifiable {
    case buttons, songs, queue, names, filters, banners, player, transport, bar, states, qr, folders, steps, camera, screen

    var id: Self { self }

    @MainActor @ViewBuilder var samples: some View {
        switch self {
        case .buttons: ButtonSamples()
        case .songs: SongRowSamples()
        case .queue: QueueRowSamples()
        case .names: NameRowSamples()
        case .filters: FilterSamples()
        case .banners: BannerSamples()
        case .player: PlayerSamples()
        case .transport: MiniTransportSamples()
        case .bar: PlayerBarSamples()
        case .states: StateSamples()
        case .qr: QRSamples()
        case .folders: FolderPickerSamples()
        case .steps: StepSamples()
        case .camera: CameraSamples()
        case .screen: ScreenSample().frame(height: 640)
        }
    }
}

struct Gallery: View {
    var body: some View {
        NavigationStack {
            List(GalleryPage.allCases) { page in
                NavigationLink(page.rawValue, value: page)
            }
            .navigationTitle(Text(verbatim: "Gallery"))
            .navigationDestination(for: GalleryPage.self) { page in
                GalleryPageView(page: page).navigationTitle(page.rawValue)
            }
        }
    }
}

struct GalleryPageView: View {
    let page: GalleryPage

    var body: some View {
        ScrollView { page.samples.padding(16) }
            .background(Color(.screen))
    }
}

/// Some of the pieces together, in the system's own list and bars, as a screen will hold them.
struct ScreenSample: View {
    var body: some View {
        NavigationStack {
            List {
                Section {
                    SongRow(
                        song: .init(
                            title: "Paper Lanterns", artist: "The Tin Sparrows", number: "#1001", length: "4:29",
                            tags: ["English"], isFavorite: true),
                        labels: Samples.songLabels, queue: {}, star: {}, actions: Samples.songActions)
                    SongRow(
                        song: .init(
                            title: "Rua Sem Fim", artist: "Banda Maré Alta", number: "#2044", length: "3:52",
                            tags: ["Português", "samba"]),
                        labels: Samples.songLabels, badge: .init(text: "na fila"), queue: {}, star: {},
                        actions: Samples.songActions)
                    NavigationLink(value: "artist") {
                        NameRow(kind: .artist, name: "Copper Lake", count: "12 songs")
                    }
                    NavigationLink(value: "folder") {
                        NameRow(kind: .folder, name: "Para cantar em dupla", count: "8 músicas")
                    }
                }
                // The rows bring space of their own above and below.
                .listRowInsets(EdgeInsets(top: 2, leading: 16, bottom: 2, trailing: 16))
                .listRowBackground(Color(.screen))
                .listRowSeparatorTint(Color(.divider))
            }
            .listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(Color(.screen))
            .navigationTitle(Text(verbatim: "Songs"))
        }
        .banners(
            connection: .lost(reason: "The karaoke machine cannot be reached.", detail: nil), notice: nil)
    }
}
#endif
