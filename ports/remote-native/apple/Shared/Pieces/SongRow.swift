import SwiftUI

/// A song in a list: the title across the row, and its buttons on the line under it.
struct SongRow: View {
    struct Song: Equatable {
        let title: String
        var artist: String?
        /// The song's number, as the person reads it, such as `#1001`.
        var number: String?
        /// Empty for a length that is not known: the row then shows none.
        var length: String?
        /// The language or the tags.
        var tags: [String] = []
        var singer: Singer?
        var isFavorite = false
    }

    /// The words on the row's buttons, the same for every row.
    struct Labels {
        let queue: String
        let favorite: String
        /// The star's label for a song that is in a folder.
        let favorited: String
        /// Its page on YouTube.
        let link: String
    }

    let song: Song
    let labels: Labels
    /// The answer to the last press. It takes the place of `+` and of the extra buttons while it is there.
    var badge: RowBadge.Answer?
    /// Asked after a press, until somebody answers. It takes the place of the whole second line.
    var question: RowQuestion?
    /// None for a phone that may not add songs: the button is then not drawn.
    var queue: (() -> Void)?
    /// Why `+` can do nothing now. It then stays in its place, disabled.
    var queueRefusal: String?
    var star: (() -> Void)?
    /// What the star opened, beside it on a wide screen.
    var filing: RowPopover?
    /// None for a song with no page.
    var link: (() -> Void)?
    /// The steps that only the ⋯ over the list shows, such as *play now*. **The row offers nothing by a long
    /// press or a right click**, so with none of these nothing on it can skip the line.
    var extras: [RowAction] = []
    /// Takes the song out of the list that shows it.
    var removal: RowAction?

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        let isLarge = textSize.isAccessibilitySize
        VStack(alignment: .leading, spacing: isLarge ? 8 : 0) {
            words
            if let question {
                question
            } else {
                DetailsAndButtons(
                    isTogether: extras.isEmpty && !isLarge, isLeading: isLarge,
                    overhang: badge == nil || removal != nil ? 4 : 0
                ) {
                    details
                    buttons
                }
            }
        }
        .padding(.vertical, 6)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var words: some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            Text(verbatim: song.title)
                .font(.headline)
                .foregroundStyle(Color(.text))
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
            if let number = song.number, !textSize.isAccessibilitySize {
                numberText(number)
            }
        }
        // One stop for VoiceOver, with everything the row says.
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(spoken)
    }

    private var details: some View {
        VStack(alignment: .leading, spacing: 1) {
            if textSize.isAccessibilitySize, let number = song.number {
                numberText(number)
            }
            if !firstLine.isEmpty {
                Text(verbatim: firstLine)
            }
            if let secondLine {
                secondLine
            }
        }
        .font(.detail)
        .foregroundStyle(Color(.textDim))
        .lineLimit(textSize.isAccessibilitySize ? nil : 1)
        .accessibilityHidden(true)
    }

    private func numberText(_ number: String) -> some View {
        Text(verbatim: number)
            .font(.detail.monospacedDigit())
            .foregroundStyle(Color(.textDim))
    }

    private var firstLine: String {
        [song.artist, song.length].compactMap(\.self).filter { !$0.isEmpty }.joined(separator: " · ")
    }

    private var secondLine: Text? {
        let tags = song.tags.joined(separator: ", ")
        return switch (tags.isEmpty, song.singer) {
        case (true, nil): nil
        case (false, nil): Text(verbatim: tags)
        case (true, let singer?): singer.text
        case (false, let singer?): Text("\(singer.text) · \(Text(verbatim: tags))")
        }
    }

    private var spoken: String {
        ([song.title, song.artist, song.length, song.singer?.name] + song.tags + [song.number])
            .compactMap(\.self).filter { !$0.isEmpty }.joined(separator: ", ")
    }

    @ViewBuilder private var buttons: some View {
        if let star {
            IconButton(
                label: song.isFavorite ? labels.favorited : labels.favorite,
                icon: song.isFavorite ? .starOn : .star,
                kind: song.isFavorite ? .now : .plain,
                action: star
            )
            .accessibilityAddTraits(song.isFavorite ? .isSelected : [])
            .background {
                if let filing { Color.clear.popover(isPresented: filing.isOpen) { filing.content() } }
            }
        }
        if let link { IconButton(label: labels.link, icon: .youtube, action: link) }
        if let badge {
            RowBadge(answer: badge).padding(.leading, 4)
        } else {
            if let queue {
                IconButton(label: labels.queue, icon: .plus, kind: .main, unavailable: queueRefusal, action: queue)
            }
            ForEach(extras) { ActionButton(action: $0) }
        }
        if let removal { ActionButton(action: removal) }
    }
}

/// *It is in the queue already*, with the two answers. A badge goes away by itself and a question must not:
/// silence is no answer.
struct RowQuestion: View {
    let text: String
    let yes: String
    let no: String
    let answer: (Bool) -> Void

    var body: some View {
        FlowLayout(spacing: 8) {
            Text(verbatim: text)
                .font(.detail.weight(.semibold))
                .foregroundStyle(Color(.now))
                .frame(minHeight: touchTarget)
            HStack(spacing: 4) {
                Button { answer(true) } label: { Text(verbatim: yes) }.buttonStyle(.remote(.soft))
                IconButton(label: no, icon: .close) { answer(false) }
            }
        }
        .onAppear { AccessibilityNotification.Announcement(text).post() }
    }
}

#if DEBUG
struct SongRowSamples: View {
    @State private var isFavorite = true
    @State private var badge: RowBadge.Answer?

    var body: some View {
        VStack(spacing: 0) {
            // This one answers, so that the star and the badge can be tried.
            row(
                SongRow.Song(
                    title: "Paper Lanterns", artist: "The Tin Sparrows", number: "#1001", length: "4:29",
                    tags: ["English"], isFavorite: isFavorite),
                badge: badge, star: { isFavorite.toggle() },
                queue: {
                    badge = .init(text: "queued")
                    Task {
                        try? await Task.sleep(for: RowBadge.duration)
                        badge = nil
                    }
                })
            row(.init(title: "Rua Sem Fim", artist: "Banda Maré Alta", number: "#2044", length: "3:52",
                      tags: ["Português", "samba"], singer: Singer(name: "Marina", color: 3)))
            row(.init(
                title: "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras (Ao Vivo)",
                artist: "Orquestra Popular dos Amigos do Bairro de Cima e Convidados", number: "#10388",
                length: "11:07", tags: ["Português", "romântica", "ao vivo", "anos 80"],
                singer: Singer(name: "Maria Eduarda da Conceição", color: 0), isFavorite: true))
            row(.init(title: "Queued Song", artist: "The Tin Sparrows", number: "#7", length: "2:58"),
                badge: .init(text: "é a próxima", level: .now))
            SongRow(
                song: .init(title: "Glass Mountain", artist: "Copper Lake", number: "#88", length: "4:02"),
                labels: Samples.songLabels,
                question: RowQuestion(
                    text: "Already in the queue.", yes: "Ask anyway", no: "Leave it", answer: { _ in }))
            RowLine()
            // With the ⋯ over the list on, in a folder.
            SongRow(
                song: .init(title: "Kite Season", artist: "Nell Harrow", number: "#1204", length: "3:05"),
                labels: Samples.songLabels, queue: {}, star: {}, link: {}, extras: Samples.songExtras,
                removal: Samples.songRemoval)
            RowLine()
            // No artist and no length, on a phone that may only look.
            SongRow(song: .init(title: "Harbor", number: "#12"), labels: Samples.songLabels)
        }
    }

    private func row(
        _ song: SongRow.Song, badge: RowBadge.Answer? = nil, star: @escaping () -> Void = {},
        queue: @escaping () -> Void = {}
    ) -> some View {
        VStack(spacing: 0) {
            SongRow(
                song: song, labels: Samples.songLabels, badge: badge, queue: queue, star: star,
                link: {})
            RowLine()
        }
    }
}

#Preview("Light") { SongRowSamples().sample(.light) }
#Preview("Dark") { SongRowSamples().sample(.dark) }
#Preview("Largest text") { SongRowSamples().sample(.largest) }
#endif
