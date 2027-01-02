import SwiftUI

/// One choice of a filter.
struct FilterOption: Identifiable, Equatable {
    let id: String
    /// Such as `English (58)`.
    let title: String
}

/// A filter with one choice at a time: the language, or the first letter. It shows what is chosen, and
/// turns blue while it narrows the list.
struct FilterMenu: View {
    /// What the filter is about, for VoiceOver.
    let name: String
    /// What it shows with nothing chosen, such as *All*. It is also the way back to that.
    let all: String
    let options: [FilterOption]
    @Binding var choice: String?

    var body: some View {
        Menu {
            Picker(name, selection: $choice) {
                Text(verbatim: all).tag(String?.none)
                ForEach(options) { Text(verbatim: $0.title).tag(String?.some($0.id)) }
            }
            .pickerStyle(.inline)
            .labelsHidden()
        } label: {
            FilterLabel(text: shown, isOn: choice != nil)
        }
        .filterMenuStyle(isOn: choice != nil)
        .accessibilityLabel(name)
        .accessibilityValue(shown)
    }

    private var shown: String {
        options.first { $0.id == choice }?.title ?? all
    }
}

/// The menu that adds a tag. Each tag that is on has a chip, so the menu itself never shows one.
struct AddFilterMenu: View {
    /// Such as *Add tag*.
    let title: String
    let options: [FilterOption]
    let add: (String) -> Void

    var body: some View {
        Menu {
            ForEach(options) { option in
                Button { add(option.id) } label: { Text(verbatim: option.title) }
            }
        } label: {
            FilterLabel(text: title, isOn: false)
        }
        .filterMenuStyle(isOn: false)
        .disabled(options.isEmpty)
    }
}

private struct FilterLabel: View {
    let text: String
    let isOn: Bool

    var body: some View {
        HStack(spacing: 6) {
            Text(verbatim: text)
                .foregroundStyle(Color(isOn ? .actionText : .text))
                .multilineTextAlignment(.leading)
            Mark(.folded, size: 14)
        }
    }
}

extension View {
    fileprivate func filterMenuStyle(isOn: Bool) -> some View {
        menuStyle(.button)
            .menuIndicator(.hidden)
            .buttonStyle(.remote(isOn ? .soft : .plain, .field))
    }
}

/// The tags that narrow the list now, each with its way out, and the way out of all of them. With no
/// tag, nothing is drawn.
struct FilterChips: View {
    let tags: [String]
    /// Such as *Remove tag*.
    let removeLabel: String
    /// Such as *Clear all*.
    let clear: String
    let remove: (String) -> Void
    let removeAll: () -> Void

    var body: some View {
        if !tags.isEmpty {
            FlowLayout {
                ForEach(tags, id: \.self) { tag in
                    // The whole chip is the button. Its ✕ alone would be too small to touch.
                    Button { remove(tag) } label: { FilterChip(text: tag) }
                        .buttonStyle(.plain)
                        .accessibilityLabel("\(removeLabel), \(tag)")
                }
                Button(action: removeAll) {
                    Text(verbatim: clear)
                        .font(.detail)
                        .underline()
                        .foregroundStyle(Color(.textDim))
                        .padding(.horizontal, 6)
                        .frame(minWidth: touchTarget, minHeight: touchTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
            }
        }
    }
}

private struct FilterChip: View {
    let text: String

    var body: some View {
        HStack(spacing: 6) {
            Text(verbatim: text)
            Mark(.close, size: 12)
        }
        .font(.detail.weight(.medium))
        .foregroundStyle(Color(.actionText))
        .padding(.horizontal, 12)
        .padding(.vertical, 6)
        // Not a capsule, whose ends would cut into a tag that takes two lines.
        .background(Color(.actionSoft), in: .rect(cornerRadius: 16))
        .overlay(RoundedRectangle(cornerRadius: 16).strokeBorder(Color(.action)))
        .pointed(in: .rect(cornerRadius: 16))
        .frame(minHeight: touchTarget)
        .contentShape(.rect)
    }
}

#if DEBUG
struct FilterSamples: View {
    @State private var language: String? = "pt"
    @State private var letter: String?
    @State private var tags = ["samba", "anos 80", "música para cantar com a família inteira"]

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            FlowLayout {
                FilterMenu(
                    name: "Language", all: "All",
                    options: [
                        .init(id: "en", title: "English (58)"), .init(id: "pt", title: "Português (31)"),
                    ], choice: $language)
                FilterMenu(
                    name: "First letter", all: "All",
                    options: ["A", "B", "C"].map { .init(id: $0, title: $0) }, choice: $letter)
                AddFilterMenu(
                    title: "Adicionar tag", options: [.init(id: "rock", title: "rock (12)")],
                    add: { tags.append($0) })
            }
            FilterChips(
                tags: tags, removeLabel: "Remover tag", clear: "Limpar tudo",
                remove: { tag in tags.removeAll { $0 == tag } }, removeAll: { tags = [] })
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

#Preview("Light") { FilterSamples().sample(.light) }
#Preview("Dark") { FilterSamples().sample(.dark) }
#Preview("Largest text") { FilterSamples().sample(.largest) }
#endif
