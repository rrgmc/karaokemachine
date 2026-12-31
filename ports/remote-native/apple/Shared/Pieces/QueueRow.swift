import SwiftUI

/// A song in the queue: its place, whose it is, and how long until its turn.
struct QueueRow: View {
    struct Entry: Equatable {
        /// The place, from 1. None for a request that waits for a turn and has no place yet.
        var place: Int?
        let title: String
        var artist: String?
        var singer: Singer?
        /// Such as `~7 min`. None when the machine does not know.
        var wait: String?
        /// For a song that this phone added: the words VoiceOver says for the amber mark.
        var mine: String?
    }

    let entry: Entry
    /// The buttons for somebody who corrects the queue now. With none, the row only says something.
    var actions: [RowAction] = []

    @Environment(\.dynamicTypeSize) private var textSize
    @ScaledMetric(relativeTo: .body) private var placeWidth: CGFloat = 24

    private var isLarge: Bool { textSize.isAccessibilitySize }

    var body: some View {
        HStack(alignment: .center, spacing: 10) {
            if let place = entry.place, !isLarge {
                placeText(place).frame(minWidth: placeWidth, alignment: .trailing)
            }
            VStack(alignment: .leading, spacing: actions.isEmpty ? 2 : 0) {
                title
                if actions.isEmpty {
                    details
                } else {
                    DetailsAndButtons(isTogether: !isLarge, isLeading: isLarge) {
                        // Something at all times, because the first view is what the row says.
                        ZStack { details }
                        // Each names its song for VoiceOver, because every row has the same three.
                        ForEach(actions) { ActionButton(action: $0, spoken: "\($0.title), \(entry.title)") }
                    }
                }
            }
        }
        .padding(.vertical, 6)
        .frame(maxWidth: .infinity, minHeight: rowHeight, alignment: .leading)
        .overlay(alignment: .leading) {
            if entry.mine != nil {
                // In the margin, so that every title starts at the same place.
                Capsule().fill(Color(.nowMark)).frame(width: 3).padding(.vertical, 6).offset(x: -9)
            }
        }
        .contentShape(.rect)
        .pointerMenu(actions)
    }

    /// The title with the wait after it, or under both at the largest sizes, which leave no room beside it. One
    /// stop for VoiceOver, with everything the row says.
    private var title: some View {
        VStack(alignment: .leading, spacing: 2) {
            if isLarge {
                FlowLayout(spacing: 12) {
                    if let place = entry.place { placeText(place) }
                    if let wait = entry.wait { waitText(wait) }
                }
            }
            HStack(alignment: .firstTextBaseline, spacing: 10) {
                Text(verbatim: entry.title)
                    .font(.headline)
                    .foregroundStyle(Color(.text))
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 0)
                if let wait = entry.wait, !isLarge { waitText(wait).fixedSize() }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(spoken)
    }

    @ViewBuilder private var details: some View {
        if let secondLine {
            secondLine
                .font(.detail)
                .foregroundStyle(Color(.textDim))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityHidden(true)
        }
    }

    private func placeText(_ place: Int) -> some View {
        Text(verbatim: "\(place)")
            .font(.body.monospacedDigit())
            .foregroundStyle(Color(.textDim))
            .accessibilityHidden(true)
    }

    private func waitText(_ wait: String) -> some View {
        Text(verbatim: wait)
            .font(.detail)
            .foregroundStyle(Color(.textDim))
            .accessibilityHidden(true)
    }

    private var secondLine: Text? {
        switch (entry.artist, entry.singer) {
        case (nil, nil): nil
        case (let artist?, nil): Text(verbatim: artist)
        case (nil, let singer?): singer.text
        case (let artist?, let singer?): Text("\(Text(verbatim: artist)) · \(singer.text)")
        }
    }

    private var spoken: String {
        [
            entry.place.map(String.init), entry.title, entry.artist, entry.singer?.name, entry.mine,
            entry.wait,
        ].compactMap(\.self).joined(separator: ", ")
    }
}

#if DEBUG
struct QueueRowSamples: View {
    var body: some View {
        VStack(spacing: 0) {
            row(.init(place: 1, title: "Paper Lanterns", artist: "The Tin Sparrows",
                      singer: Singer(name: "Ana", color: 1), wait: "< 1 min"))
            row(.init(place: 2, title: "Rua Sem Fim", artist: "Banda Maré Alta",
                      singer: Singer(name: "Beto", color: 2), wait: "~7 min", mine: "Suas músicas"))
            row(.init(place: 3, title: "Harbor", artist: "Copper Lake", wait: "~10 min"))
            row(.init(
                place: 114,
                title: "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras (Ao Vivo)",
                artist: "Orquestra Popular dos Amigos do Bairro de Cima e Convidados",
                singer: Singer(name: "Maria Eduarda da Conceição", color: 4), wait: "~135 min"))
            ListHead(text: "Your songs")
            MySongRow(
                title: "Paper Lanterns", singer: "Nina", state: "In the queue, place 2",
                cancelLabel: "Cancel this song", cancel: {})
            RowLine()
            MySongRow(title: "Harbor", state: "Playing now", cancelLabel: "")
            ListHead(text: "Waiting for a turn (1)", isOpen: .constant(true))
            // A request that waits for its turn, and a phone that may not change the queue.
            QueueRow(
                entry: .init(title: "Glass Mountain", singer: Singer(name: "Nina", color: 5)))
            // Every color a singer can have.
            FlowLayout(spacing: 12) {
                ForEach(0..<8, id: \.self) { color in
                    Singer(name: "Singer \(color + 1)", color: color).text.font(.detail)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, 12)
        }
    }

    private func row(_ entry: QueueRow.Entry) -> some View {
        VStack(spacing: 0) {
            QueueRow(entry: entry, actions: entry.place == 1 ? [] : Samples.queueActions)
            RowLine()
        }
    }
}

#Preview("Light") { QueueRowSamples().sample(.light) }
#Preview("Dark") { QueueRowSamples().sample(.dark) }
#Preview("Largest text") { QueueRowSamples().sample(.largest) }
#endif
