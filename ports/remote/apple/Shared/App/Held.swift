/// Something that the machine tells, held still while somebody is changing it.
///
/// A press is answered with what the machine then has. An update that left before the press can arrive
/// after that answer, and would put the old value back under a finger. So nothing that is told during a
/// press is shown until the presses are over, and then the newest is.
struct Held<Value> {
    private(set) var shown: Value
    private var told: Value?
    private var presses = 0

    init(_ value: Value) { shown = value }

    /// The machine tells its present state.
    mutating func hear(_ value: Value) {
        if presses > 0 { told = value } else { shown = value }
    }

    /// A press begins. `expected` is what it leads to, where that is known already.
    mutating func press(expecting expected: Value? = nil) {
        presses += 1
        if let expected { shown = expected }
    }

    /// The machine answered a press, with what it has since then.
    mutating func answer(_ value: Value) { shown = value }

    /// A press is over, and every update that was on its way during it has arrived.
    mutating func release() {
        presses -= 1
        if presses == 0, let told {
            shown = told
            self.told = nil
        }
    }
}
