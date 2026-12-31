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
        let more: String
    }

    let song: Song
    let labels: Labels
    /// The answer to the last press. It takes the place of `+` and ⋯ while it is there.
    var badge: RowBadge.Answer?
    /// Asked after a press, until somebody answers. It takes the place of the whole second line.
    var question: RowQuestion?
    /// None for a phone that may not add songs: the button is then not drawn.
    var queue: (() -> Void)?
    var star: (() -> Void)?
    /// What the star opens, beside it on a wide screen.
    var filing: RowPopover?
    var actions: [RowAction] = []

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        VStack(alignment: .leading, spacing: textSize.isAccessibilitySize ? 8 : 0) {
            words
            if let question {
                question
            } else if textSize.isAccessibilitySize {
                details
                buttons
            } else {
                HStack(spacing: 8) {
                    details.accessibilityHidden(true)
                    Spacer(minLength: 0)
                    buttons
                }
            }
        }
        .padding(.vertical, 6)
        .frame(maxWidth: .infinity, alignment: .leading)
        .contentShape(.rect)
        .rowMenu(actions)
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
        .font(.footnote)
        .foregroundStyle(Color(.textDim))
        .lineLimit(textSize.isAccessibilitySize ? nil : 1)
        .accessibilityHidden(true)
    }

    private func numberText(_ number: String) -> some View {
        Text(verbatim: number)
            .font(.footnote.monospacedDigit())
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

    private var buttons: some View {
        // No space between them: each is drawn smaller than the area it answers in. At the largest sizes
        // it fills that area.
        HStack(spacing: textSize.isAccessibilitySize ? 8 : 0) {
            if let star {
                IconButton(
                    label: song.isFavorite ? labels.favorited : labels.favorite,
                    icon: song.isFavorite ? .starOn : .star,
                    kind: song.isFavorite ? .now : .plain,
                    action: star
                )
                .accessibilityAddTraits(song.isFavorite ? .isSelected : [])
                .popover(isPresented: filing?.isOpen ?? .constant(false)) { filing?.content() }
            }
            if let badge {
                RowBadge(answer: badge).padding(.leading, 4)
            } else {
                if let queue {
                    IconButton(label: labels.queue, icon: .plus, kind: .main, action: queue)
                }
                MoreMenu(label: labels.more, actions: actions)
            }
        }
        // The last circle then ends where the number above it ends.
        .padding(.trailing, badge == nil ? -4 : 0)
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
                .font(.footnote.weight(.semibold))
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
                actions: Samples.songActions)
            RowLine()
        }
    }
}

#Preview("Light") { SongRowSamples().sample(.light) }
#Preview("Dark") { SongRowSamples().sample(.dark) }
#Preview("Largest text") { SongRowSamples().sample(.largest) }
#endif
