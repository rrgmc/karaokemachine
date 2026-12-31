//! A page of songs, artists or folders, with what narrows it.

use km_song::text::{fold, initial as initial_of};
use km_songcode::SongCode;

use crate::Flows;
use crate::machine::{
    ArtistFilter, ArtistRow, BrowseQuery, FolderRow, LanguageRow, Miss, Order, Reconciliation,
    RemoteError, Resolution, SongPage, SongRef, TagRow,
};
use crate::model::{Mode, SongRow};
use crate::phone::Phone;
use crate::sentences::{empty_text, list_summary, not_here_lines, song_count};
use crate::words;

/// How many rows a page of the catalog holds.
///
/// It is about a screen and a half on a phone, which is enough to be worth scrolling and short
/// enough that the next page arrives before the flick runs out.
pub const PAGE: usize = 50;

/// The largest personal list assembled in memory.
///
/// A favorites folder is filtered and paged in Rust rather than in SQL. See [`BrowseQuery`]'s note.
/// This is the guard on that decision being reasonable: past it the list is truncated and the log
/// says so, rather than the remote quietly reading ten thousand rows into one request.
const MAX_PERSONAL: usize = 2_000;

/// What somebody asked to see.
///
/// An interface without the A–Z filter leaves [`Self::initial`] empty, and one with no favorites
/// never asks for [`Mode::Favorites`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BrowseRequest {
    /// Which list.
    pub mode: Mode,
    /// What is typed in the box, as it is typed.
    pub text: String,
    /// An ISO 639-1 code.
    pub language: Option<String>,
    /// The tags chosen, as slugs. A song with any one of them is shown.
    pub tags: Vec<String>,
    /// An initial in upper case, or `#` for a digit.
    pub initial: Option<char>,
    /// The artist being browsed inside.
    pub artist: Option<String>,
    /// The folder being browsed inside.
    pub folder: Option<i64>,
    /// How many rows to pass over.
    pub offset: usize,
    /// How many rows to answer with. [`PAGE`] is the ordinary figure.
    pub count: usize,
}

impl BrowseRequest {
    /// Whether this narrows to nothing but the text.
    ///
    /// A song number answers with one song, so it must not quietly ignore a filter somebody set:
    /// inside an artist, or with a language chosen, the text stays a search.
    fn is_text_alone(&self) -> bool {
        self.artist.is_none()
            && self.language.is_none()
            && self.tags.is_empty()
            && self.initial.is_none()
    }

    /// Whether nothing narrows the list it asks for.
    fn is_unfiltered(&self) -> bool {
        self.text.trim().is_empty()
            && self.language.is_none()
            && self.tags.is_empty()
            && self.initial.is_none()
    }

    /// Whether anything is typed.
    fn has_text(&self) -> bool {
        !self.text.trim().is_empty()
    }
}

/// One artist, and how many songs that is as a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtistLine {
    /// The artist.
    pub row: ArtistRow,
    /// `12 songs`.
    pub count: String,
}

/// One folder, and how many songs that is as a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderLine {
    /// The folder.
    pub row: FolderRow,
    /// `12 songs`.
    pub count: String,
}

/// The rows of a list, which are one of three things.
#[derive(Debug, Clone, PartialEq)]
pub enum BrowseRows {
    /// Songs: the whole catalog, inside an artist, or inside a folder.
    Songs(Vec<SongRow>),
    /// Artists, each of which opens.
    Artists(Vec<ArtistLine>),
    /// Folders, each of which opens.
    Folders(Vec<FolderLine>),
}

impl BrowseRows {
    /// How many rows there are.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            BrowseRows::Songs(rows) => rows.len(),
            BrowseRows::Artists(rows) => rows.len(),
            BrowseRows::Folders(rows) => rows.len(),
        }
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// One page of a list, and everything drawn around it.
#[derive(Debug, Clone, PartialEq)]
pub struct Browse {
    /// The folder being browsed inside. `None` for an id that no folder has, and the rows are then
    /// the list of folders.
    pub folder: Option<FolderRow>,
    /// The rows.
    pub rows: BrowseRows,
    /// Whether another page follows.
    pub more: bool,
    /// How many match altogether, where that is cheap to know.
    pub total: Option<usize>,
    /// `112 shown`, or `50 of 112`. It counts the rows before this page too.
    pub summary: String,
    /// What to say when there are no rows: which filter emptied the list.
    pub empty: String,
    /// What this folder holds and the machine in hand cannot show, a sentence to a line. Empty
    /// everywhere but in an unfiltered folder.
    pub not_here: Vec<String>,
    /// The languages to choose from. Empty where there is no choice to make.
    pub languages: Vec<LanguageRow>,
    /// The tags that are not chosen yet.
    pub tag_choices: Vec<TagRow>,
    /// Whether the A–Z filter belongs over this list.
    ///
    /// **The songs list and the artists list, and nowhere else.** The folders are few, and so are
    /// the songs of one artist, where the chosen initial still travels.
    pub offers_initials: bool,
    /// Whether the rows are songs, and so have actions to reveal.
    pub offers_song_actions: bool,
    /// Packages the machine refused, one sentence each.
    pub package_problems: Vec<String>,
}

/// A page of songs, and what a folder could not place to produce it.
///
/// **A second field rather than one on [`SongPage`]**, which is what `Songs::search` answers with:
/// every catalog would then carry a vector it has nothing to put in, to serve the one mode that
/// resolves favorites rather than searching.
struct Listing {
    page: SongPage,
    /// The favorites this catalog cannot show, and why. Empty in every mode but a folder.
    unplaced: Vec<(SongRef, Miss)>,
}

impl From<SongPage> for Listing {
    fn from(page: SongPage) -> Self {
        Self {
            page,
            unplaced: Vec::new(),
        }
    }
}

/// What one of the three lists answers with, before what is drawn around it is read.
struct Part {
    rows: BrowseRows,
    more: bool,
    total: Option<usize>,
    empty: String,
    not_here: Vec<String>,
}

impl Flows {
    /// One page of a list.
    pub async fn browse(
        &self,
        phone: &Phone,
        request: &BrowseRequest,
    ) -> Result<Browse, RemoteError> {
        let folder = match (request.folder, &self.favorites) {
            (Some(id), Some(favorites)) => favorites.folder(id).await?,
            _ => None,
        };
        let part = match request.mode {
            Mode::Artists if request.artist.is_none() => self.artists(phone, request).await?,
            Mode::Favorites if folder.is_none() => self.folders(phone, request).await?,
            _ => self.songs_of(phone, request, folder.as_ref()).await?,
        };

        // The language picker is only worth drawing where there is a choice to make. A catalog
        // whose songs are all in one language would otherwise carry a picker with one option in it.
        let mut languages = self
            .songs
            .languages(&phone.hidden_packages)
            .await
            .unwrap_or_default();
        if languages.len() < 2 {
            languages.clear();
        }

        // The tag picker offers what is *not* already chosen, because an option that changes
        // nothing is not a choice. **Not the rule the languages take**, and the difference is real:
        // every song has at most one language, so a catalog with one has no choice to make. A song
        // has many tags, so a catalog with exactly one tag still has two states worth being in.
        let tag_choices = self
            .songs
            .tags(&phone.hidden_packages)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|row| !request.tags.contains(&row.tag))
            .collect();

        let nested = request.artist.is_some() || folder.is_some();
        Ok(Browse {
            // Of the list so far, because the rows of a later page join those before them.
            summary: list_summary(
                words::messages(phone.locale),
                request.offset + part.rows.len(),
                part.total,
            ),
            rows: part.rows,
            more: part.more,
            total: part.total,
            empty: part.empty,
            not_here: part.not_here,
            languages,
            tag_choices,
            offers_initials: !nested && matches!(request.mode, Mode::Songs | Mode::Artists),
            offers_song_actions: nested || request.mode == Mode::Songs,
            package_problems: self.machine.package_problems().await,
            folder,
        })
    }

    /// The artists.
    ///
    /// **The initial is applied here rather than in SQL.** Both catalogs already hand back every
    /// artist, and this pages in Rust. `sort_artist` is a folded *name* and not a folded initial,
    /// so narrowing in SQL would mean either a `LIKE 'a%'` on an unindexed column or a second
    /// indexed column and a migration for each of the two databases. What it costs as written is
    /// one `initial` call per artist over a list that has already been built.
    ///
    /// It reads `km_song::text::initial`, which is the function the mirror stores for song titles.
    /// So an artist files under the letter their name sorts under: `Águas` under `A`, a numbered
    /// name under `#`.
    async fn artists(&self, phone: &Phone, request: &BrowseRequest) -> Result<Part, RemoteError> {
        let words = words::messages(phone.locale);
        let text = request.has_text().then_some(request.text.as_str());
        let artists: Vec<_> = self
            .songs
            .artists(text, &phone.hidden_packages)
            .await?
            .into_iter()
            .filter(|row| {
                request
                    .initial
                    .is_none_or(|want| initial_of(&row.name) == Some(want))
            })
            .collect();
        let total = artists.len();
        let rows: Vec<_> = artists
            .into_iter()
            .skip(request.offset)
            .take(request.count)
            .map(|row| ArtistLine {
                count: song_count(words, row.songs),
                row,
            })
            .collect();
        Ok(Part {
            more: request.offset + rows.len() < total,
            rows: BrowseRows::Artists(rows),
            total: Some(total),
            empty: empty_text(words, Mode::Artists, &request.text, request.initial, None),
            not_here: Vec::new(),
        })
    }

    /// This device's folders, narrowed by name.
    async fn folders(&self, phone: &Phone, request: &BrowseRequest) -> Result<Part, RemoteError> {
        let words = words::messages(phone.locale);
        let folders = match &self.favorites {
            Some(favorites) => favorites.folders().await?,
            None => Vec::new(),
        };
        let needle = fold(&request.text);
        let matching: Vec<_> = folders
            .into_iter()
            .filter(|folder| needle.is_empty() || fold(&folder.name).contains(&needle))
            .collect();
        let total = matching.len();
        let rows: Vec<_> = matching
            .into_iter()
            .skip(request.offset)
            .take(request.count)
            .map(|row| FolderLine {
                count: song_count(words, row.songs),
                row,
            })
            .collect();
        Ok(Part {
            more: request.offset + rows.len() < total,
            rows: BrowseRows::Folders(rows),
            total: Some(total),
            empty: empty_text(words, Mode::Favorites, &request.text, None, None),
            not_here: Vec::new(),
        })
    }

    /// Songs, with a star on each one this device has filed.
    async fn songs_of(
        &self,
        phone: &Phone,
        request: &BrowseRequest,
        folder: Option<&FolderRow>,
    ) -> Result<Part, RemoteError> {
        let words = words::messages(phone.locale);
        let Listing { page, unplaced } = match (request.mode, folder) {
            (Mode::Favorites, Some(folder)) => self.folder_songs(request, folder).await?,
            _ => self.catalog_songs(phone, request).await?,
        };
        // One question for the whole page rather than one per row: one round trip against fifty.
        let starred = match &self.favorites {
            Some(favorites) => {
                let numbers: Vec<SongCode> = page.songs.iter().map(|song| song.number).collect();
                favorites.favorited(&numbers).await.unwrap_or_default()
            }
            None => Default::default(),
        };
        let mut empty = empty_text(
            words,
            Mode::Songs,
            &request.text,
            request.initial,
            folder.map(|folder| folder.name.as_str()),
        );
        // Somebody who hid a package and forgot sees a search come back empty, so the sentence says
        // where the rest went. Not in a folder, which a hide does not narrow.
        if folder.is_none() && !phone.hidden_packages.is_empty() {
            empty = format!("{empty} {}", words.msg("empty-hidden-packages"));
        }
        Ok(Part {
            rows: BrowseRows::Songs(
                page.songs
                    .into_iter()
                    .map(|song| SongRow {
                        starred: starred.contains(&song.number),
                        song,
                    })
                    .collect(),
            ),
            more: page.more,
            total: page.total,
            empty,
            // The count first and the remedies under it, which is the order the restore report
            // reads in: how many, then what to do about the ones something can be done about.
            not_here: not_here_lines(words, &unplaced),
        })
    }

    /// The songs of one folder.
    ///
    /// A folder is a bounded personal list, so its songs are resolved by what each favorite is, and
    /// filtered and paged here. See the note on [`BrowseQuery`]. **A hidden package does not narrow
    /// it**: these are songs somebody chose one by one.
    async fn folder_songs(
        &self,
        request: &BrowseRequest,
        folder: &FolderRow,
    ) -> Result<Listing, RemoteError> {
        let Some(favorites) = &self.favorites else {
            return Ok(SongPage::default().into());
        };
        let mut refs = favorites.song_refs(folder.id).await?;
        if refs.len() > MAX_PERSONAL {
            tracing::warn!(
                held = refs.len(),
                shown = MAX_PERSONAL,
                "this list is longer than the remote assembles in memory; showing the first part"
            );
            refs.truncate(MAX_PERSONAL);
        }
        let resolved = self.songs.resolve(&refs).await?;
        // **The repair, and it lives here because this is where somebody looks.** Drawing a folder
        // is the one thing that happens often and against a fresh mirror. So it is where a favorite
        // filed with a number alone picks up its package and hash, and where one whose package has
        // been re-banked is moved to the number it is under now. Nothing is removed: see
        // `Favorites::reconcile`.
        let repairs: Vec<_> = resolved.iter().filter_map(Reconciliation::of).collect();
        if !repairs.is_empty() {
            let moved = repairs.iter().filter(|row| row.was != row.now).count();
            if moved > 0 {
                tracing::info!(
                    moved,
                    "favorites whose songs are under new numbers; refiling them"
                );
            }
            favorites.reconcile(&repairs).await?;
        }
        // **Collected before the filters below, because they are a fact about the folder rather
        // than about a search.** Narrowed, the folder as a whole is not what is on screen, and a
        // sentence about it would read as a statement about the search.
        let unplaced: Vec<(SongRef, Miss)> = if request.is_unfiltered() {
            resolved
                .iter()
                .filter_map(|row| {
                    row.outcome
                        .as_ref()
                        .err()
                        .map(|miss| (row.asked.clone(), *miss))
                })
                .collect()
        } else {
            Vec::new()
        };
        let needle = fold(&request.text);
        let matching: Vec<_> = resolved
            .iter()
            .filter_map(Resolution::song)
            .filter(|song| {
                if !needle.is_empty() {
                    let haystack = format!(
                        "{} {}",
                        fold(&song.title),
                        song.artist.as_deref().map(fold).unwrap_or_default()
                    );
                    if !haystack.contains(&needle) {
                        return false;
                    }
                }
                if let Some(language) = &request.language
                    && song.language.as_ref() != Some(language)
                {
                    return false;
                }
                if let Some(initial) = request.initial
                    && initial_of(&song.title) != Some(initial)
                {
                    return false;
                }
                // Any tag, not every: the same OR the catalog makes, in memory. No tags at all is
                // no tag filter.
                request.tags.is_empty() || request.tags.iter().any(|tag| song.tags.contains(tag))
            })
            .cloned()
            .collect();
        let total = matching.len();
        let songs: Vec<_> = matching
            .into_iter()
            .skip(request.offset)
            .take(request.count)
            .collect();
        Ok(Listing {
            page: SongPage {
                more: request.offset + songs.len() < total,
                songs,
                total: Some(total),
            },
            unplaced,
        })
    }

    /// The songs of the catalog.
    ///
    /// **A hidden package narrows only the search.** A typed song number names exactly one song, so
    /// it still finds a song whose package this phone hides.
    async fn catalog_songs(
        &self,
        phone: &Phone,
        request: &BrowseRequest,
    ) -> Result<Listing, RemoteError> {
        // **A search that is exactly a song number finds that song**, and only an exact, whole-text
        // match counts. `500` still searches for the word when no song has that number.
        if request.is_text_alone()
            && let Ok(code) = request.text.trim().parse::<SongCode>()
            && let Ok(Some(song)) = self.songs.song(code).await
        {
            return Ok(SongPage {
                songs: vec![song],
                total: Some(1),
                more: false,
            }
            .into());
        }
        self.songs
            .search(&BrowseQuery {
                text: request.has_text().then(|| request.text.clone()),
                artist: request.artist.clone().map(ArtistFilter::Exactly),
                language: request.language.clone(),
                tags: request.tags.clone(),
                initial: request.initial,
                hidden_packages: phone.hidden_packages.clone(),
                order: if request.has_text() {
                    Order::Best
                } else {
                    Order::Title
                },
                limit: request.count,
                offset: request.offset,
            })
            .await
            .map(Listing::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeFavorites, FakeMachine, FakeSongs, Stage, song};

    fn catalog() -> FakeSongs {
        FakeSongs::holding(vec![
            song(1001, "Tempo Perdido", Some("Legião Urbana")),
            song(1002, "Águas de Março", Some("Tom Jobim")),
            song(1003, "Corcovado", Some("Tom Jobim")),
        ])
    }

    fn asking(mode: Mode) -> BrowseRequest {
        BrowseRequest {
            mode,
            count: PAGE,
            ..BrowseRequest::default()
        }
    }

    fn numbers(browse: &Browse) -> Vec<u32> {
        match &browse.rows {
            BrowseRows::Songs(rows) => rows.iter().map(|row| row.number().number()).collect(),
            other => panic!("not songs: {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_page_says_how_many_there_are_and_whether_more_follow() {
        let stage = Stage::new(FakeMachine::default(), catalog());
        let request = BrowseRequest {
            count: 2,
            ..asking(Mode::Songs)
        };
        let page = stage
            .flows
            .browse(&Phone::default(), &request)
            .await
            .expect("a page");
        assert_eq!(page.rows.len(), 2);
        assert!(page.more);
        assert_eq!(page.summary, "2 of 3");
        assert!(page.offers_initials && page.offers_song_actions);

        let rest = BrowseRequest {
            offset: 2,
            ..request
        };
        let page = stage
            .flows
            .browse(&Phone::default(), &rest)
            .await
            .expect("a page");
        assert_eq!(page.rows.len(), 1);
        assert_eq!(page.summary, "3 shown", "with the rows before it");
        assert!(!page.more);
    }

    #[tokio::test]
    async fn a_number_finds_its_song_only_when_nothing_else_narrows() {
        let stage = Stage::new(FakeMachine::default(), catalog());
        let number = BrowseRequest {
            text: " 1003 ".to_owned(),
            ..asking(Mode::Songs)
        };
        let found = stage.flows.browse(&Phone::default(), &number).await;
        assert_eq!(numbers(&found.expect("a page")), [1003]);

        let narrowed = BrowseRequest {
            language: Some("pt".to_owned()),
            ..number
        };
        let found = stage.flows.browse(&Phone::default(), &narrowed).await;
        assert!(found.expect("a page").rows.is_empty());
    }

    #[tokio::test]
    async fn artists_are_counted_and_narrowed_by_their_folded_initial() {
        let stage = Stage::new(FakeMachine::default(), catalog());
        let request = BrowseRequest {
            initial: Some('T'),
            ..asking(Mode::Artists)
        };
        let page = stage
            .flows
            .browse(&Phone::default(), &request)
            .await
            .expect("a page");
        let BrowseRows::Artists(rows) = &page.rows else {
            panic!("not artists: {:?}", page.rows);
        };
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].row.name, "Tom Jobim");
        assert_eq!(rows[0].count, "2 songs");
        assert!(
            !page.offers_song_actions,
            "an artist opens and does nothing else"
        );

        let inside = BrowseRequest {
            artist: Some("Tom Jobim".to_owned()),
            ..asking(Mode::Artists)
        };
        let page = stage
            .flows
            .browse(&Phone::default(), &inside)
            .await
            .expect("a page");
        assert_eq!(numbers(&page), [1002, 1003]);
        assert!(!page.offers_initials);
    }

    #[tokio::test]
    async fn a_folder_lists_its_songs_and_says_what_is_not_here() {
        let favorites = FakeFavorites::default();
        let folder = favorites.file("Bossa", &[1002, 9009]);
        let stage = Stage::new(FakeMachine::default(), catalog()).favorites(favorites);
        let request = BrowseRequest {
            folder: Some(folder),
            ..asking(Mode::Favorites)
        };
        // A hidden package narrows a search, and never a folder.
        let phone = Phone {
            hidden_packages: vec!["vol1".to_owned()],
            ..Phone::default()
        };
        let page = stage.flows.browse(&phone, &request).await.expect("a page");
        assert_eq!(numbers(&page), [1002]);
        assert_eq!(page.not_here.len(), 1, "{:?}", page.not_here);
        assert_eq!(
            page.folder.as_ref().map(|folder| folder.name.as_str()),
            Some("Bossa")
        );
        let BrowseRows::Songs(rows) = &page.rows else {
            unreachable!()
        };
        assert!(rows[0].starred);

        // Narrowed, the folder as a whole is not what is on screen.
        let narrowed = BrowseRequest {
            text: "aguas".to_owned(),
            ..request
        };
        let page = stage.flows.browse(&phone, &narrowed).await.expect("a page");
        assert_eq!(numbers(&page), [1002]);
        assert!(page.not_here.is_empty());
    }

    #[tokio::test]
    async fn a_folder_that_is_gone_is_the_list_of_folders() {
        let favorites = FakeFavorites::default();
        favorites.file("Bossa", &[1002]);
        let stage = Stage::new(FakeMachine::default(), catalog()).favorites(favorites);
        let request = BrowseRequest {
            folder: Some(99),
            ..asking(Mode::Favorites)
        };
        let page = stage
            .flows
            .browse(&Phone::default(), &request)
            .await
            .expect("a page");
        assert_eq!(page.folder, None);
        assert!(matches!(&page.rows, BrowseRows::Folders(rows) if rows.len() == 1));
    }

    #[tokio::test]
    async fn an_empty_list_points_at_the_hidden_packages() {
        let stage = Stage::new(FakeMachine::default(), catalog());
        let phone = Phone {
            hidden_packages: vec!["vol1".to_owned()],
            ..Phone::default()
        };
        let page = stage
            .flows
            .browse(&phone, &asking(Mode::Songs))
            .await
            .expect("a page");
        assert!(page.rows.is_empty());
        let plain = stage
            .flows
            .browse(&Phone::default(), &asking(Mode::Songs))
            .await
            .expect("a page");
        assert!(page.empty.len() > plain.empty.len(), "{}", page.empty);
    }

    #[tokio::test]
    async fn a_picker_is_offered_only_where_there_is_a_choice() {
        let mut held = song(1004, "Garota", None);
        held.tags = vec!["bossa".to_owned(), "brasil".to_owned()];
        let one_language = Stage::new(FakeMachine::default(), FakeSongs::holding(vec![held]));
        let request = BrowseRequest {
            tags: vec!["bossa".to_owned()],
            ..asking(Mode::Songs)
        };
        let page = one_language
            .flows
            .browse(&Phone::default(), &request)
            .await
            .expect("a page");
        assert!(page.languages.is_empty());
        let offered: Vec<_> = page
            .tag_choices
            .iter()
            .map(|row| row.tag.as_str())
            .collect();
        assert_eq!(offered, ["brasil"], "the tag already chosen is not offered");
    }
}
