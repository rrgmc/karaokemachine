//! What changes, told to the screen at the pace of the screen.

use std::collections::VecDeque;
use std::mem::discriminant;
use std::sync::{Mutex, MutexGuard};

use tokio::sync::Notify;

use crate::records::{
    AccessState, Connection, CopyProgress, HostLists, MySongs, NowCard, PhoneSingers, Position,
    QueueRow, WaitingSong,
};

/// Something changed. **Each update holds the whole of what it names**, so a screen replaces what it
/// had and never adds to it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum Update {
    /// The machine came, went, or became another one.
    Connection {
        /// It, and whether it answers.
        connection: Connection,
    },
    /// The song or one of its controls changed.
    Now {
        /// The player card.
        now: NowCard,
    },
    /// The song moved on. Once a second while it plays, and nothing else about the card changed.
    Position {
        /// How far it is.
        position: Position,
    },
    /// The queue changed, or a wait on it reads differently.
    Queue {
        /// The songs that wait, first to last.
        queue: Vec<QueueRow>,
    },
    /// The songs that wait for their singer's turn changed.
    Waiting {
        /// The songs, oldest first.
        waiting: Vec<WaitingSong>,
    },
    /// The singers on this phone changed.
    Singers {
        /// The singers.
        singers: PhoneSingers,
    },
    /// The songs that this phone's singers asked for changed.
    MySongs {
        /// The songs.
        mine: MySongs,
    },
    /// The Host tab changed. Only a phone at the host's level is told.
    Host {
        /// The lists.
        host: HostLists,
    },
    /// What this phone may do changed.
    Access {
        /// The level, and which controls to show.
        access: AccessState,
    },
    /// The copy of the song list moved on. `Done` with `changed` is when a list reads its rows
    /// again.
    Copying {
        /// How it stands.
        progress: CopyProgress,
    },
}

/// The one listener of a session, which an app writes.
///
/// It is called from a background thread, one update at a time and in order. **The next one waits
/// until this returns**, so return only when the update is applied. An update that a newer one of
/// its kind replaced in the meantime is never sent. A phone that comes back to the front therefore
/// hears the present once, and not everything it missed.
///
/// Move to the main thread inside it, and wait there:
///
/// ```swift
/// @MainActor @Observable final class RemoteStore: SessionListener {
///     func changed(update: Update) async { … }   // the actor is the move and the wait
/// }
/// ```
///
/// ```kotlin
/// override suspend fun changed(update: Update) = withContext(Dispatchers.Main) { … }
/// ```
#[uniffi::export(foreign)]
#[async_trait::async_trait]
pub trait SessionListener: Send + Sync {
    /// Something changed.
    async fn changed(&self, update: Update);
}

/// The updates that wait for the screen: the newest of each kind, in the order the kinds changed.
#[derive(Debug, Default)]
pub(crate) struct Outbox {
    waiting: Mutex<VecDeque<Update>>,
    filled: Notify,
}

impl Outbox {
    fn waiting(&self) -> MutexGuard<'_, VecDeque<Update>> {
        self.waiting
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Adds an update, in the place of an older one of its kind.
    pub fn put(&self, update: Update) {
        let mut waiting = self.waiting();
        if matches!(update, Update::Now { .. }) {
            // The card holds a newer position than the one that waits.
            waiting.retain(|held| !matches!(held, Update::Position { .. }));
        }
        let kind = discriminant(&update);
        match waiting.iter_mut().find(|held| discriminant(*held) == kind) {
            Some(held) => *held = update,
            None => waiting.push_back(update),
        }
        drop(waiting);
        self.filled.notify_one();
    }

    /// Takes the next update, and waits for one.
    pub async fn next(&self) -> Update {
        loop {
            if let Some(update) = self.waiting().pop_front() {
                return update;
            }
            // `notify_one` leaves a permit, so an update put between the two lines wakes this.
            self.filled.notified().await;
        }
    }

    /// Forgets what waits, for a listener that is about to be told everything.
    pub fn clear(&self) {
        self.waiting().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(elapsed_ms: i32) -> Update {
        Update::Position {
            position: Position {
                elapsed: String::new(),
                total: String::new(),
                elapsed_ms,
                total_ms: 0,
            },
        }
    }

    fn queue() -> Update {
        Update::Queue { queue: Vec::new() }
    }

    #[tokio::test]
    async fn a_slow_screen_gets_the_newest_of_each_kind_in_order() {
        let outbox = Outbox::default();
        outbox.put(at(1));
        outbox.put(queue());
        outbox.put(at(2));
        outbox.put(at(3));
        assert_eq!(outbox.next().await, at(3));
        outbox.put(at(4));
        assert_eq!(outbox.next().await, queue());
        assert_eq!(outbox.next().await, at(4));
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(20), outbox.next())
                .await
                .is_err(),
            "nothing is left"
        );
    }
}
