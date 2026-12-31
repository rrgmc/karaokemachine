import SwiftUI

/// A singer's name, in the one color that this singer has everywhere.
struct Singer: Equatable {
    let name: String
    /// Which of the eight colors, from 0, as the core says it. None for a name with no singer behind it.
    let color: Int?

    private var ink: Color {
        guard let color, Self.colors.indices.contains(color) else { return Color(.textDim) }
        return Color(Self.colors[color])
    }

    private static let colors: [ColorResource] = [
        .singer0, .singer1, .singer2, .singer3, .singer4, .singer5, .singer6, .singer7,
    ]

    /// The name as part of a longer line.
    var text: Text {
        Text(verbatim: name).foregroundStyle(ink).fontWeight(.semibold)
    }
}

/// One entry of a row's ⋯ menu. The access level decides which entries exist, so a phone is never
/// shown one that it may not use. `unavailable` is for one that is refused now, and says why.
struct RowAction: Identifiable {
    /// What tells two entries of the same title apart, such as two guests with no name.
    var key: Int64?
    let title: String
    /// None for an entry that is a name.
    var icon: ImageResource?
    var isDestructive = false
    /// False for an entry that can do nothing here, where the row itself shows why: the first song cannot
    /// move up.
    var isEnabled = true
    var unavailable: String?
    /// The choices of an entry that opens another menu. `perform` is then never called.
    var choices: [RowAction] = []
    var perform: () -> Void = {}

    var id: String { key.map { "\($0)" } ?? title }
}

/// The entries themselves, for the ⋯ menu and for a long press or a right click.
struct RowActionItems: View {
    let actions: [RowAction]

    var body: some View {
        ForEach(actions) { action in
            if action.choices.isEmpty { button(action) } else { menu(action) }
        }
    }

    private func menu(_ action: RowAction) -> some View {
        Menu {
            // Not `RowActionItems`: a view cannot hold itself.
            ForEach(action.choices) { button($0) }
        } label: {
            Text(verbatim: action.title)
            if let icon = action.icon { Image(icon) }
        }
    }

    private func button(_ action: RowAction) -> some View {
        Button(role: action.isDestructive ? .destructive : nil, action: action.perform) {
            // The system reads a second text as the entry's subtitle.
            Text(verbatim: action.title)
            if let reason = action.unavailable { Text(verbatim: reason) }
            if let icon = action.icon { Image(icon) }
        }
        .disabled(!action.isEnabled || action.unavailable != nil)
    }
}

/// What one of a row's buttons opens: a popover on a wide screen, and a sheet on a phone.
struct RowPopover {
    let isOpen: Binding<Bool>
    let content: () -> AnyView
}

/// The ⋯ at the end of a row. With nothing to offer, it is not drawn.
struct MoreMenu: View {
    let label: String
    let actions: [RowAction]

    var body: some View {
        if !actions.isEmpty {
            Menu {
                RowActionItems(actions: actions)
            } label: {
                Mark(.more)
            }
            .menuStyle(.button)
            .menuIndicator(.hidden)
            .buttonStyle(.remote(.plain, .round))
            .accessibilityLabel(label)
            .help(label)
        }
    }
}

extension View {
    /// The row's ⋯ menu, on a long press or a right click as well.
    @ViewBuilder func rowMenu(_ actions: [RowAction]) -> some View {
        if actions.isEmpty {
            self
        } else {
            contextMenu { RowActionItems(actions: actions) }
        }
    }

    /// The same, by a right click alone: in a list whose rows are dragged, a long press picks one up.
    @ViewBuilder func pointerMenu(_ actions: [RowAction]) -> some View {
        #if os(macOS)
        rowMenu(actions)
        #else
        self
        #endif
    }
}

/// The answer to a press, in the place of the row's buttons.
struct RowBadge: View {
    struct Answer: Equatable {
        enum Level { case plain, good, now }

        let text: String
        var level = Level.good
    }

    /// How long it stays before the buttons come back. Whoever shows it takes it away.
    static let duration = Duration.seconds(3)

    let answer: Answer

    var body: some View {
        Text(verbatim: answer.text)
            .font(.detail.weight(.semibold))
            .foregroundStyle(ink)
            .padding(.horizontal, 12)
            .padding(.vertical, 6)
            .background(ground, in: .capsule)
            // As high as the buttons, so the list does not move under a finger.
            .frame(minHeight: touchTarget)
            .onAppear { AccessibilityNotification.Announcement(answer.text).post() }
    }

    private var ink: Color {
        switch answer.level {
        case .plain: Color(.textDim)
        case .good: Color(.good)
        case .now: Color(.now)
        }
    }

    private var ground: Color {
        switch answer.level {
        case .plain: Color(.surface)
        case .good: Color(.goodSoft)
        case .now: Color(.nowSoft)
        }
    }
}
