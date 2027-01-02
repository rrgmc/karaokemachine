use km_remote_flows::browse::{self, PAGE};
use km_remote_flows::model::Mode;

use super::{count, from_count};
use crate::preferences::Place;

/// Which list the Songs tab shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, uniffi::Enum)]
pub enum BrowseMode {
    /// Every song.
    #[default]
    Songs,
    /// The artists, each of which opens.
    Artists,
    /// This device's folders, each of which opens.
    Favorites,
}

impl From<BrowseMode> for Mode {
    fn from(mode: BrowseMode) -> Self {
        match mode {
            BrowseMode::Songs => Self::Songs,
            BrowseMode::Artists => Self::Artists,
            BrowseMode::Favorites => Self::Favorites,
        }
    }
}

impl From<Mode> for BrowseMode {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Songs => Self::Songs,
            Mode::Artists => Self::Artists,
            Mode::Favorites => Self::Favorites,
        }
    }
}

/// What to show in a list.
///
/// Every field but the mode has a default, so a screen writes only what it narrows by. For the next
/// page, send the same request with `offset` set to the number of rows that the screen holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct BrowseRequest {
    /// Which list.
    pub mode: BrowseMode,
    /// What is typed in the search box, as it is typed. A song number finds that song.
    #[uniffi(default = "")]
    pub text: String,
    /// A language's code, from [`Browse::languages`].
    #[uniffi(default = None)]
    pub language: Option<String>,
    /// The tags chosen, from [`Browse::tag_choices`]. A song with any one of them is shown.
    #[uniffi(default = [])]
    pub tags: Vec<String>,
    /// A letter from A to Z, or `#` for the names that start with a digit.
    #[uniffi(default = None)]
    pub initial: Option<String>,
    /// The artist who was opened, from [`ArtistRow::name`].
    #[uniffi(default = None)]
    pub artist: Option<String>,
    /// The folder that was opened, from [`FolderRow::id`].
    #[uniffi(default = None)]
    pub folder: Option<i64>,
    /// How many rows to pass over.
    #[uniffi(default = 0)]
    pub offset: i32,
    /// How many rows to answer with. 0 is a page of the ordinary size. A list that returns to a row
    /// asks for everything down to that row at once.
    #[uniffi(default = 0)]
    pub count: i32,
}

impl From<BrowseRequest> for browse::BrowseRequest {
    fn from(request: BrowseRequest) -> Self {
        let some = |value: Option<String>| value.filter(|value| !value.is_empty());
        Self {
            mode: request.mode.into(),
            text: request.text,
            language: some(request.language),
            tags: request.tags,
            initial: some(request.initial)
                .and_then(|initial| initial.chars().next())
                .map(|initial| initial.to_ascii_uppercase()),
            artist: some(request.artist),
            folder: request.folder,
            offset: from_count(request.offset),
            count: match from_count(request.count) {
                0 => PAGE,
                rows => rows,
            },
        }
    }
}

/// A place in a list, to return to.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ListPlace {
    /// The list and its filters. Its `count` already reaches past the row.
    pub request: BrowseRequest,
    /// The first row on the screen, counted from the top of the list.
    pub row: i32,
}

impl From<Place> for ListPlace {
    fn from(place: Place) -> Self {
        let request = place.request;
        Self {
            row: count(place.row),
            request: BrowseRequest {
                mode: request.mode.into(),
                text: request.text,
                language: request.language,
                tags: request.tags,
                initial: request.initial.map(String::from),
                artist: request.artist,
                folder: request.folder,
                offset: 0,
                // Whole pages, so that the next page starts where these rows end.
                count: count((place.row / PAGE + 1) * PAGE),
            },
        }
    }
}

/// One song.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SongRow {
    /// Its number, for [`Session::add_song`](crate::Session::add_song). It is also what the row
    /// draws, as the machine's own screen does.
    pub number: i32,
    /// Its title.
    pub title: String,
    /// Who made it famous.
    pub artist: Option<String>,
    /// Its length, such as `3:45`, where the package says one.
    pub duration: Option<String>,
    /// Its language's code.
    pub language: Option<String>,
    /// Its tags.
    pub tags: Vec<String>,
    /// Whether it is in one of this device's folders.
    pub starred: bool,
    /// A search for it on YouTube.
    pub youtube_url: Option<String>,
}

impl From<km_remote_flows::model::SongRow> for SongRow {
    fn from(row: km_remote_flows::model::SongRow) -> Self {
        Self {
            number: count(row.number().number() as usize),
            duration: row.has_duration().then(|| row.duration()),
            youtube_url: row.searchable().then(|| row.youtube_url()),
            starred: row.starred,
            title: row.song.title,
            artist: row.song.artist,
            language: row.song.language,
            tags: row.song.tags,
        }
    }
}

/// One artist.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ArtistRow {
    /// The name, which [`BrowseRequest::artist`] takes.
    pub name: String,
    /// How many songs, as a sentence.
    pub count: String,
}

/// One folder of favorites.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderRow {
    /// Which, for [`BrowseRequest::folder`].
    pub id: i64,
    /// Its name.
    pub name: String,
    /// How many songs, as a sentence.
    pub count: String,
}

/// The rows of a list, which are one of three kinds.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum Rows {
    /// Songs: every song, or the ones of an artist or a folder.
    Songs {
        /// The rows.
        songs: Vec<SongRow>,
    },
    /// Artists.
    Artists {
        /// The rows.
        artists: Vec<ArtistRow>,
    },
    /// Folders.
    Folders {
        /// The rows.
        folders: Vec<FolderRow>,
    },
}

/// A language to narrow the list by.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LanguageChoice {
    /// Its code, which [`BrowseRequest::language`] takes.
    pub code: String,
    /// Its name.
    pub name: String,
    /// How many songs it has.
    pub songs: i32,
}

/// A tag to narrow the list by.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TagChoice {
    /// The tag, which [`BrowseRequest::tags`] takes.
    pub tag: String,
    /// How many songs it has.
    pub songs: i32,
}

/// One page of a list, and everything drawn around it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Browse {
    /// The rows.
    pub rows: Rows,
    /// Whether another page follows.
    pub more: bool,
    /// How many match altogether, where that is cheap to know.
    pub total: Option<i32>,
    /// `112 shown`, or `50 of 112`. It counts the rows before this page too.
    pub summary: String,
    /// What to say when there are no rows: which filter emptied the list.
    pub empty: String,
    /// The name of the folder that was opened. `None` for a folder that is gone, and the rows are
    /// then the folders.
    pub folder_name: Option<String>,
    /// What the folder holds and this machine cannot play, a sentence to a line.
    pub not_here: Vec<String>,
    /// The languages to choose from. Empty where there is no choice to make.
    pub languages: Vec<LanguageChoice>,
    /// The tags that are not chosen yet.
    pub tag_choices: Vec<TagChoice>,
    /// Whether the A to Z filter belongs over this list.
    pub offers_initials: bool,
    /// Packages that the machine refused, a sentence to a line.
    pub package_problems: Vec<String>,
}

impl From<browse::Browse> for Browse {
    fn from(page: browse::Browse) -> Self {
        Self {
            rows: match page.rows {
                browse::BrowseRows::Songs(rows) => Rows::Songs {
                    songs: rows.into_iter().map(Into::into).collect(),
                },
                browse::BrowseRows::Artists(rows) => Rows::Artists {
                    artists: rows
                        .into_iter()
                        .map(|line| ArtistRow {
                            name: line.row.name,
                            count: line.count,
                        })
                        .collect(),
                },
                browse::BrowseRows::Folders(rows) => Rows::Folders {
                    folders: rows
                        .into_iter()
                        .map(|line| FolderRow {
                            id: line.row.id,
                            name: line.row.name,
                            count: line.count,
                        })
                        .collect(),
                },
            },
            more: page.more,
            total: page.total.map(count),
            summary: page.summary,
            empty: page.empty,
            folder_name: page.folder.map(|folder| folder.name),
            not_here: page.not_here,
            languages: page
                .languages
                .into_iter()
                .map(|language| LanguageChoice {
                    code: language.code,
                    name: language.name,
                    songs: count(language.songs),
                })
                .collect(),
            tag_choices: page
                .tag_choices
                .into_iter()
                .map(|tag| TagChoice {
                    tag: tag.tag,
                    songs: count(tag.songs),
                })
                .collect(),
            offers_initials: page.offers_initials,
            package_problems: page.package_problems,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_asks_for_whole_pages_down_to_its_row() {
        let rows = |row| {
            ListPlace::from(Place {
                request: browse::BrowseRequest::default(),
                row,
            })
            .request
            .count
        };
        assert_eq!(rows(0), 50);
        assert_eq!(rows(49), 50);
        assert_eq!(rows(50), 100);
    }

    #[test]
    fn a_request_with_nothing_but_a_mode_asks_for_one_page() {
        let asked = browse::BrowseRequest::from(BrowseRequest {
            initial: Some("a".to_owned()),
            language: Some(String::new()),
            count: -5,
            ..BrowseRequest::default()
        });
        assert_eq!(asked.count, PAGE);
        assert_eq!(asked.initial, Some('A'));
        assert_eq!(asked.language, None);
    }
}
