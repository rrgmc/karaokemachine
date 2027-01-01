import SwiftUI

/// What just happened, in a sentence. It floats over the top of the screen and goes away by itself.
struct Notice: Equatable {
    enum Level { case plain, good, now, alert }

    let text: String
    var level = Level.plain
}

struct NoticeBanner: View {
    /// How long it stays. Whoever shows it takes it away.
    nonisolated static let duration = Duration.seconds(4)

    let notice: Notice

    var body: some View {
        HStack(spacing: 10) {
            // A mark as well as a color for the two that matter most.
            switch notice.level {
            case .good: Mark(.check, size: 18).foregroundStyle(edge)
            case .alert: Mark(.alert, size: 18).foregroundStyle(edge)
            case .plain, .now: EmptyView()
            }
            Text(verbatim: notice.text)
                .font(.label)
                .foregroundStyle(Color(.text))
                .fixedSize(horizontal: false, vertical: true)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        // The shadow is the card's. On the whole view it would be under each letter too.
        .background(
            Color(notice.level == .alert ? .alertSoft : .raised).shadow(.drop(color: .black.opacity(0.18), radius: 8, y: 4)),
            in: .rect(cornerRadius: 12))
        .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(edge))
        .frame(maxWidth: 420)
        .accessibilityElement(children: .combine)
    }

    private var edge: Color {
        switch notice.level {
        case .plain: Color(.divider)
        case .good: Color(.good)
        case .now: Color(.nowMark)
        case .alert: Color(.alert)
        }
    }
}

extension View {
    /// The notice, over a whole screen. It covers the top for its few seconds, and a touch passes through it.
    func banner(_ notice: Notice?) -> some View { modifier(Banner(notice: notice)) }
}

private struct Banner: ViewModifier {
    let notice: Notice?

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        content
            .overlay(alignment: .top) {
                if let notice {
                    NoticeBanner(notice: notice)
                        .accessibilityIdentifier("notice")
                        .padding(.horizontal, 14)
                        .padding(.top, 8)
                        .transition(reduceMotion ? .opacity : .move(edge: .top).combined(with: .opacity))
                        .allowsHitTesting(false)
                }
            }
            .animation(.easeOut(duration: 0.25), value: notice)
            .onChange(of: notice, initial: true) {
                if let notice { AccessibilityNotification.Announcement(notice.text).post() }
            }
    }
}

#if DEBUG
struct BannerSamples: View {
    var body: some View {
        VStack(spacing: 14) {
            NoticeBanner(notice: .init(text: "Queued: Paper Lanterns", level: .good))
            NoticeBanner(notice: .init(
                text: "“Quando a Chuva Voltar Pela Janela da Cozinha” entrou na fila, mas não foi possível adiantá-la.",
                level: .now))
            NoticeBanner(notice: .init(text: "The queue is full.", level: .alert))
            NoticeBanner(notice: .init(text: "Você está cantando como Marina."))
            PlayerAwayBar(gap: .trying("Reconnecting…"))
            PlayerAwayBar(gap: .lost(
                reason: "A máquina de karaokê não está respondendo.", detail: "tentando Sala de Estar"))
        }
    }
}

#Preview("Light") { BannerSamples().sample(.light) }
#Preview("Dark") { BannerSamples().sample(.dark) }
#Preview("Largest text") { BannerSamples().sample(.largest) }
#Preview("On a screen") {
    ScrollView { SongRowSamples().padding() }
        .banner(.init(text: "Queued: Paper Lanterns", level: .good))
}
#endif
