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

/// One thing that a row offers, as a button on it or as an entry of a menu. The access level decides which
/// ones exist, so a phone is never shown one that it may not use. `unavailable` is for one that is refused now, and says why.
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

/// The entries themselves, for the ⋯ menu and for a right click.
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

/// What one of a row's buttons opens: a popover on a wide screen, and a sheet on a phone. **Only the row whose
/// button was pressed gets one**: each row pays for a popover while it scrolls in, although nobody opens it.
struct RowPopover {
    let isOpen: Binding<Bool>
    let content: () -> AnyView
}

/// The ⋯ menu of one singer in the host's list. With nothing to offer, it is not drawn. The rows of songs have
/// none: see `ExtraSwitch`.
struct MoreMenu: View {
    let label: String
    let actions: [RowAction]

    var body: some View {
        if !actions.isEmpty {
            Menu {
                RowActionItems(actions: actions)
            } label: {
                ButtonMark(.more)
            }
            .menuStyle(.button)
            .menuIndicator(.hidden)
            .buttonStyle(.round(.plain))
            .accessibilityLabel(label)
            .help(label)
        }
    }
}

extension View {
    /// The row's actions by a right click. On a phone a long press opens nothing: in a list whose rows are
    /// dragged, it picks one up.
    @ViewBuilder func pointerMenu(_ actions: [RowAction]) -> some View {
        #if os(macOS)
        if actions.isEmpty { self } else { contextMenu { RowActionItems(actions: actions) } }
        #else
        self
        #endif
    }
}

/// The second line of a row: what the row says as the first view, and its buttons after it, at the end of the
/// line. Unless they stand `isTogether`, the buttons have a line of their own in a narrow row, and as many
/// lines as they need.
struct DetailsAndButtons: Layout {
    var isTogether = true
    /// With the largest text everything begins at the leading edge.
    var isLeading = false
    /// How far the first or the last circle goes over the edge, so that it is the circle that stands under the
    /// words, and not the area around it.
    var overhang: CGFloat = 4

    /// The narrowest row that has many buttons beside the words.
    private static let roomForAll: CGFloat = 480
    private static let gap: CGFloat = 8

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.replacingUnspecifiedDimensions(by: CGSize(width: Self.roomForAll, height: 0)).width
        return CGSize(width: width, height: arrange(subviews, width: width).height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (subview, place) in zip(subviews, arrange(subviews, width: bounds.width).places) {
            subview.place(
                at: CGPoint(x: bounds.minX + place.minX, y: bounds.minY + place.minY),
                proposal: ProposedViewSize(place.size))
        }
    }

    private func arrange(_ subviews: Subviews, width: CGFloat) -> (places: [CGRect], height: CGFloat) {
        guard let details = subviews.first else { return ([], 0) }
        let buttons = subviews.dropFirst().map { $0.sizeThatFits(.unspecified) }
        let all = buttons.map(\.width).reduce(0, +)
        if isTogether || width >= Self.roomForAll {
            let said = details.sizeThatFits(.init(width: max(width + overhang - all - Self.gap, 0), height: nil))
            let height = max(said.height, buttons.map(\.height).max() ?? 0)
            var places = [CGRect(origin: CGPoint(x: 0, y: (height - said.height) / 2), size: said)]
            var x = width + overhang - all
            for size in buttons {
                places.append(CGRect(origin: CGPoint(x: x, y: (height - size.height) / 2), size: size))
                x += size.width
            }
            return (places, height)
        }
        let said = details.sizeThatFits(.init(width: width, height: nil))
        var places = [CGRect(origin: .zero, size: said)]
        var y = said.height
        var line = 0..<0
        while line.upperBound < buttons.count {
            // One at least, or a very narrow row would never end.
            var end = line.upperBound + 1
            var used = buttons[end - 1].width
            while end < buttons.count, used + buttons[end].width <= width + 2 * overhang {
                used += buttons[end].width
                end += 1
            }
            line = line.upperBound..<end
            let height = buttons[line].map(\.height).max() ?? 0
            var x = isLeading ? -overhang : width + overhang - used
            for size in buttons[line] {
                places.append(CGRect(origin: CGPoint(x: x, y: y + (height - size.height) / 2), size: size))
                x += size.width
            }
            y += height
        }
        return (places, y)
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
