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
            case .alert: Mark(.close, size: 18).foregroundStyle(edge)
            case .plain, .now: EmptyView()
            }
            Text(verbatim: notice.text)
                .font(.subheadline)
                .foregroundStyle(Color(.text))
                .fixedSize(horizontal: false, vertical: true)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        // The shadow is the card's. On the whole view it would be under each letter too.
        .background(
            Color(.raised).shadow(.drop(color: .black.opacity(0.18), radius: 8, y: 4)),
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

/// The strip across the top while the machine does not answer.
struct ConnectionStrip: View {
    enum State: Equatable {
        /// The first seconds. Most gaps end here, so it raises no alarm.
        case trying(String)
        case lost(reason: String, detail: String?)
    }

    let state: State

    var body: some View {
        Group {
            switch state {
            case .trying(let text):
                HStack(spacing: 8) {
                    ProgressView().controlSize(.small)
                    Text(verbatim: text)
                }
                .foregroundStyle(Color(.textDim))
            case .lost(let reason, let detail):
                VStack(alignment: .leading, spacing: 1) {
                    Text(verbatim: reason).foregroundStyle(Color(.alert)).fontWeight(.medium)
                    if let detail { Text(verbatim: detail).foregroundStyle(Color(.text)) }
                }
            }
        }
        .font(.footnote)
        .fixedSize(horizontal: false, vertical: true)
        .padding(.horizontal, 16)
        .padding(.vertical, 8)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(ground, ignoresSafeAreaEdges: [.top, .horizontal])
        .overlay(alignment: .bottom) { Rectangle().fill(line).frame(height: 1) }
        .accessibilityElement(children: .combine)
    }

    private var ground: Color {
        switch state {
        case .trying: Color(.screen)
        case .lost: Color(.alertSoft)
        }
    }

    private var line: Color {
        switch state {
        case .trying: Color(.divider)
        case .lost: Color(.alert)
        }
    }
}

extension View {
    /// Both banners, over a whole screen. The strip pushes the screen down, because it can stay for
    /// long; the notice covers the top for its few seconds, and a touch passes through it.
    func banners(connection: ConnectionStrip.State?, notice: Notice?) -> some View {
        modifier(Banners(connection: connection, notice: notice))
    }
}

private struct Banners: ViewModifier {
    let connection: ConnectionStrip.State?
    let notice: Notice?

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        // Above the screen and not an inset of it: a list under a navigation title does not follow an inset
        // that grows with the text, and the strip would cover the title.
        VStack(spacing: 0) {
            if let connection { ConnectionStrip(state: connection) }
            content
        }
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
        .animation(.easeOut(duration: 0.25), value: connection)
        .onChange(of: notice, initial: true) { announce(notice?.text) }
        .onChange(of: connection, initial: true) {
            if case .lost(let reason, _) = connection { announce(reason) }
        }
    }

    private func announce(_ text: String?) {
        guard let text else { return }
        AccessibilityNotification.Announcement(text).post()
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
            ConnectionStrip(state: .trying("Reconnecting…"))
            ConnectionStrip(state: .lost(
                reason: "A máquina de karaokê não está acessível.", detail: "tentando karaoke.example:8177"))
        }
    }
}

#Preview("Light") { BannerSamples().sample(.light) }
#Preview("Dark") { BannerSamples().sample(.dark) }
#Preview("Largest text") { BannerSamples().sample(.largest) }
#Preview("On a screen") {
    ScrollView { SongRowSamples().padding() }
        .banners(
            connection: .lost(reason: "The karaoke machine cannot be reached.", detail: nil),
            notice: .init(text: "Queued: Paper Lanterns", level: .good))
}
#endif
