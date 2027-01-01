import Combine
import SwiftUI

#if os(macOS)
import AppKit
#else
import UIKit
#endif

/// Where a long `List` stands: which row is at its top, and the way to another one.
///
/// SwiftUI has no exact answer for a `List`, so this reads the system's own view behind it. **Nothing here is
/// observed, and nothing runs for a row that goes by.** A place that a view watches draws the whole screen
/// again with each row, and an old iPad then shows ten frames a second.
///
/// **The list has exactly one row above the first song**, which `ListFinder` stands in.
@MainActor
final class ListScroll {
    /// The place above the first row.
    nonisolated static let header = -1

    /// Called when the list stands still after it moved.
    var settled: () -> Void = {}

    private weak var view: SystemList?
    private var moves: AnyCancellable?
    /// The row that was at the top when the list was last read. It is what is left of a list whose screen is
    /// gone.
    private var last = header
    /// The row that the list is on its way to.
    private var goal: Int?
    /// Watches over a row that the list just reached.
    private var watch: Task<Void, Never>?

    /// The row at the top now: the first one of which at least half is seen.
    var top: Int {
        if let goal { return goal }
        if let row = view?.topRow { last = max(row - 1, Self.header) }
        return last
    }

    fileprivate func found(_ view: SystemList) {
        guard view !== self.view else { return }
        // A window that changes between the tabs and the sidebar draws the list anew.
        let row = top
        self.view = view
        moves = view.moves
            .debounce(for: .milliseconds(400), scheduler: DispatchQueue.main)
            .sink { [weak self] in
                guard let self else { return }
                _ = top
                settled()
            }
        if row > Self.header { Task { await go(to: row) } }
    }

    /// Goes to a row as soon as the list has it, and answers whether it is there. The rows reach the system's
    /// view a moment after the model has them.
    @discardableResult
    func go(to row: Int) async -> Bool {
        watch?.cancel()
        goal = row
        last = row
        for _ in 0..<50 {
            if view?.bring(row + 1) == true {
                goal = nil
                #if os(iOS)
                watchOver(row + 1)
                #endif
                return true
            }
            try? await Task.sleep(for: .milliseconds(10))
            // Somebody searches, or wants another row.
            if Task.isCancelled || goal != row { return false }
        }
        goal = nil
        return false
    }

    /// Goes to the top of the list, with everything above the first row.
    func goToTheTop() {
        watch?.cancel()
        goal = nil
        last = Self.header
        view?.bring(0)
    }

    #if os(macOS)
    /// Moves the list as little as it takes to show a row.
    func reveal(_ row: Int) {
        guard let view, let clip = view.enclosingScrollView?.contentView, row + 1 < view.numberOfRows else { return }
        // Twice, because the height of a row is a guess until it is drawn.
        for _ in 0..<2 {
            let place = view.rect(ofRow: row + 1)
            let seen = view.visibleRect
            guard place.minY < seen.minY || place.maxY > seen.maxY else { return }
            let y = place.minY < seen.minY ? place.minY : place.maxY - seen.height
            clip.setBoundsOrigin(CGPoint(x: clip.bounds.minX, y: y))
            view.enclosingScrollView?.reflectScrolledClipView(clip)
            view.layoutSubtreeIfNeeded()
        }
    }
    #endif

    #if os(iOS)
    /// Brings an item back that leaves the top in the first moments there. The heights above it are guesses, and
    /// the system can still correct them then, such as when the next page comes. A list that a finger moves is left
    /// alone.
    private func watchOver(_ item: Int) {
        watch = Task { [weak self, weak view] in
            for _ in 0..<10 {
                try? await Task.sleep(for: .milliseconds(50))
                guard !Task.isCancelled, let self, goal == nil, let view, !view.isMovedByHand else { return }
                view.bring(item)
            }
        }
    }

    /// Keeps every row in its place while something above the list comes or goes.
    ///
    /// The system then measures rows that it had only guessed, and now and then the list stands half a row off
    /// afterwards. A list that a finger moves is left alone.
    func stay() {
        guard goal == nil, let view, top > Self.header else { return }
        let row = top + 1
        guard let before = view.distance(to: row) else { return }
        Task { [weak self, weak view] in
            // Until the strip has moved in.
            try? await Task.sleep(for: .milliseconds(400))
            guard let self, goal == nil, let view, !view.isMovedByHand, let now = view.distance(to: row),
                abs(now - before) >= 1
            else { return }
            view.contentOffset.y += now - before
        }
    }
    #endif

    /// Keeps the row at the top there while the space around the list changes.
    func hold() {
        guard goal == nil, last > Self.header else { return }
        let row = last
        Task { await go(to: row) }
    }
}

/// Finds the system's view of the `List` whose first row it stands in.
@MainActor struct ListFinder {
    let scroll: ListScroll

    fileprivate func find(from view: PlatformView) {
        var above = view.superview
        while let next = above {
            if let list = next as? SystemList { return scroll.found(list) }
            above = next.superview
        }
    }
}

#if os(macOS)
private typealias PlatformView = NSView
private typealias SystemList = NSTableView

extension ListFinder: NSViewRepresentable {
    func makeNSView(context: Context) -> NSView { Finder(finder: self) }
    func updateNSView(_ view: NSView, context: Context) {}

    private final class Finder: NSView {
        private let finder: ListFinder

        init(finder: ListFinder) {
            self.finder = finder
            super.init(frame: .zero)
        }

        required init?(coder: NSCoder) { nil }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if window != nil { finder.find(from: self) }
        }
    }
}

extension NSTableView {
    /// Where the rows begin that nothing covers, in this view's own points.
    private var line: CGFloat { visibleRect.minY + (enclosingScrollView?.contentInsets.top ?? 0) }

    fileprivate var topRow: Int? {
        guard numberOfRows > 0, visibleRect.height > 0 else { return nil }
        let row = row(at: NSPoint(x: bounds.midX, y: max(line, 0) + 1))
        guard row >= 0 else { return nil }
        return rect(ofRow: row).midY < line ? min(row + 1, numberOfRows - 1) : row
    }

    fileprivate var moves: AnyPublisher<Void, Never> {
        enclosingScrollView?.contentView.postsBoundsChangedNotifications = true
        return NotificationCenter.default
            .publisher(for: NSView.boundsDidChangeNotification, object: enclosingScrollView?.contentView)
            .map { _ in }.eraseToAnyPublisher()
    }

    @discardableResult
    fileprivate func bring(_ row: Int) -> Bool {
        guard let scroll = enclosingScrollView, row < numberOfRows, visibleRect.height > 0 else { return false }
        // More than once, because the height of a row is a guess until it is drawn.
        for _ in 0..<8 {
            let above = scroll.contentInsets.top
            let end = max(bounds.height + scroll.contentInsets.bottom - scroll.contentView.bounds.height, -above)
            scroll.contentView.scroll(to: NSPoint(x: 0, y: min(rect(ofRow: row).minY - above, end)))
            scroll.reflectScrolledClipView(scroll.contentView)
            layoutSubtreeIfNeeded()
            if abs(rect(ofRow: row).minY - line) < 1 { return true }
        }
        // The list may end before the row can stand at the top.
        return visibleRect.maxY >= bounds.height - 1
    }
}
#else
private typealias PlatformView = UIView
private typealias SystemList = UICollectionView

extension ListFinder: UIViewRepresentable {
    func makeUIView(context: Context) -> UIView { Finder(finder: self) }
    func updateUIView(_ view: UIView, context: Context) {}

    private final class Finder: UIView {
        private let finder: ListFinder

        init(finder: ListFinder) {
            self.finder = finder
            super.init(frame: .zero)
            isUserInteractionEnabled = false
        }

        required init?(coder: NSCoder) { nil }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            if window != nil { finder.find(from: self) }
        }
    }
}

extension UICollectionView {
    /// Where the rows begin that no bar covers, in this view's own points.
    private var line: CGFloat { contentOffset.y + adjustedContentInset.top }

    /// How far under that line a row begins.
    fileprivate func distance(to row: Int) -> CGFloat? {
        guard numberOfSections > 0, row < numberOfItems(inSection: 0) else { return nil }
        return layoutAttributesForItem(at: IndexPath(item: row, section: 0)).map { $0.frame.minY - line }
    }

    fileprivate var topRow: Int? {
        guard numberOfSections > 0, bounds.height > 0 else { return nil }
        guard let path = indexPathForItem(at: CGPoint(x: bounds.midX, y: max(line, 0) + 1)),
            let place = layoutAttributesForItem(at: path)
        else { return nil }
        return place.frame.midY < line ? min(path.item + 1, numberOfItems(inSection: 0) - 1) : path.item
    }

    fileprivate var moves: AnyPublisher<Void, Never> {
        publisher(for: \.contentOffset).map { _ in }.eraseToAnyPublisher()
    }

    @discardableResult
    fileprivate func bring(_ row: Int) -> Bool {
        guard numberOfSections > 0, row < numberOfItems(inSection: 0), bounds.height > 0 else { return false }
        // More than once, because the height of a row is a guess until it is drawn.
        for _ in 0..<8 {
            if let distance = distance(to: row), abs(distance) < 1 { return true }
            scrollToItem(at: IndexPath(item: row, section: 0), at: .top, animated: false)
            layoutIfNeeded()
        }
        if let distance = distance(to: row), abs(distance) < 1 { return true }
        // The list may end before the row can stand at the top.
        return contentOffset.y >= contentSize.height + adjustedContentInset.bottom - bounds.height - 1
    }

    fileprivate var isMovedByHand: Bool { isTracking || isDragging || isDecelerating }
}
#endif
