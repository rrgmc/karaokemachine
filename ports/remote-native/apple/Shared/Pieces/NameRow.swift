import SwiftUI

/// An artist or a favorites folder: a name, and how many songs it holds.
///
/// It draws no arrow. In a `List`, the `NavigationLink` around it does.
struct NameRow: View {
    enum Kind { case artist, folder }

    let kind: Kind
    let name: String
    /// Such as `12 songs`.
    let count: String

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        HStack(spacing: 10) {
            if kind == .folder {
                Mark(.folder, size: 22).foregroundStyle(Color(.nowMark))
            }
            let layout =
                textSize.isAccessibilitySize
                ? AnyLayout(VStackLayout(alignment: .leading, spacing: 2))
                : AnyLayout(HStackLayout(spacing: 8))
            layout {
                Text(verbatim: name)
                    .font(.headline)
                    .foregroundStyle(Color(.text))
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Text(verbatim: count)
                    .font(.footnote)
                    .foregroundStyle(Color(.textDim))
            }
        }
        .frame(minHeight: touchTarget)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }
}

#if DEBUG
struct NameRowSamples: View {
    var body: some View {
        VStack(spacing: 0) {
            row(.artist, "The Tin Sparrows", "12 songs")
            row(.artist, "Orquestra Popular dos Amigos do Bairro de Cima e Convidados", "1 música")
            row(.folder, "Para cantar em dupla", "8 músicas")
            row(.folder, "Songs that everybody at the table knows by heart", "134 songs")
        }
    }

    private func row(_ kind: NameRow.Kind, _ name: String, _ count: String) -> some View {
        VStack(spacing: 0) {
            NameRow(kind: kind, name: name, count: count).padding(.vertical, 4)
            Divider().overlay(Color(.divider))
        }
    }
}

#Preview("Light") { NameRowSamples().sample(.light) }
#Preview("Dark") { NameRowSamples().sample(.dark) }
#Preview("Largest text") { NameRowSamples().sample(.largest) }
#endif
