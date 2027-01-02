import KmRemoteNative
import SwiftUI

// What a press on a song, on the player or on this phone's singers does. Each says what the machine
// answered.
extension RemoteStore {
    // MARK: Adding a song

    /// Adds a song in one of the four ways. A song that is in the queue already is asked about on its row,
    /// and `answerQuestion` sends the same call with `sure`.
    func add(_ number: Int32, _ action: SongAction = .ask, sure: Bool = false) async {
        guard adding.insert(number).inserted else { return }
        defer { adding.remove(number) }
        switch await ask({ try await $0.addSong(number: number, action: action, sure: sure) }) {
        case .askAgain(let question)?:
            questions[number] = question
        case .added(let mark, let label, let said)?:
            // A color on a song that the machine never confirmed would claim something nobody knows.
            self.mark(number, .init(text: label, level: mark == .sent ? .plain : .good))
            say(said)
        case .refused(let said)?:
            say(said)
        case nil:
            break
        }
    }

    func answerQuestion(_ number: Int32, _ isSure: Bool) {
        questions[number] = nil
        if isSure { Task { await add(number, sure: true) } }
    }

    // MARK: The player

    func press(_ action: PlayerAction) async {
        switch action {
        case .keyDown: await adjust(.keyDown)
        case .keyUp: await adjust(.keyUp)
        case .keyReset: await adjust(.keyReset)
        case .tempoDown: await adjust(.tempoDown)
        case .tempoUp: await adjust(.tempoUp)
        case .tempoReset: await adjust(.tempoReset)
        case .volume(let percent): await adjust(.volume(percent: Int32(percent)))
        case .melody(let on):
            if now?.melodyOn != on { await adjust(.melody) }
        case .play: await command(.play)
        case .pause: await command(.pause)
        case .restart: await command(.restart)
        case .skip: await command(.skip)
        case .stop: await command(.stop)
        case .demo: await command(.demo)
        }
    }

    /// The machine obeys these a moment after it answers, so its next update shows the change and the answer
    /// does not.
    private func command(_ control: Control) async {
        if let said = await ask({ try await $0.control(control: control) })?.said { say(said) }
    }

    // MARK: The queue

    /// Moves a song that somebody dragged. `offset` counts the rows as they were before.
    func dragQueue(from offsets: IndexSet, to offset: Int) {
        guard let from = offsets.first, queue.indices.contains(from) else { return }
        let entry = queue[from].id
        var expected = queue
        expected.move(fromOffsets: offsets, toOffset: offset)
        expected = expected.enumerated().map { $1.at(place: Int32($0 + 1)) }
        guard let place = expected.first(where: { $0.id == entry })?.place, Int(place) != from + 1 else {
            return
        }
        Task { await change(entry, .to(place: place), expecting: expected) }
    }

    /// Takes back a song that a singer of this phone asked for.
    func withdraw(_ request: Int64) async {
        guard let answer = await ask({ try await $0.withdraw(request: request) }) else { return }
        await changed(update: .mySongs(mine: answer.mine))
        if let said = answer.said { say(said) }
    }

    // MARK: Who sings, and what this phone may do

    /// Names the one who is singing. It answers whether the box is done with.
    func nameSinger(_ name: String) async -> Bool {
        await named(await ask { try await $0.nameSinger(name: name) })
    }

    func addSinger(_ name: String) async -> Bool {
        await named(await ask { try await $0.addSinger(name: name) })
    }

    private func named(_ answer: NamingAnswer?) async -> Bool {
        guard let answer else { return false }
        await changed(update: .singers(singers: answer.singers))
        say(answer.said)
        return answer.said.tone == .good || answer.said.tone == .info
    }

    func chooseSinger(_ id: Int64) async {
        guard let singers = await ask({ try await $0.chooseSinger(id: id) }) else { return }
        await changed(update: .singers(singers: singers))
    }

    /// Enters an access code, or forgets the one that was entered with an empty text. It answers whether the
    /// code was taken.
    func enterCode(_ code: String) async -> Bool {
        guard let answer = await ask({ try await $0.enterCode(code: code) }) else { return false }
        await changed(update: .access(access: answer.access))
        if let refused = answer.refused { say(refused) }
        return answer.refused == nil
    }
}
