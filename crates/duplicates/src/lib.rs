//! Finds code that a project holds more than once.
//!
//! The files are compared token by token, as phpcpd does: comments and formatting make no
//! difference. [`FileTokens::read`] prepares one file and can run in parallel; [`find_duplicates`]
//! then compares them all.

use foldhash::HashMap;
use foldhash::fast::RandomState;

use mago_reporting::Annotation;
use mago_reporting::Issue;
use mago_span::Position;
use mago_span::Span;

pub mod settings;
mod tokens;

pub use crate::tokens::FileTokens;

use crate::settings::Settings;

/// The code of the issues this crate reports.
pub const DUPLICATE_CODE: &str = "duplicate-code";

/// Code found in several places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duplicate {
    /// Every copy, in the order of the files.
    pub copies: Vec<Span>,
    /// Where the copies are, as `file:first line-last line`.
    pub locations: Vec<String>,
    /// The number of lines of the first copy.
    pub lines: u32,
    /// The number of tokens of each copy.
    pub tokens: usize,
}

/// A position in one of the files.
type Place = (usize, usize);

/// A copy that is being read, along with the code it copies.
#[derive(Debug, Clone, Copy)]
struct Run {
    start: usize,
    original: Place,
    length: usize,
    /// The length at which the copy ends even if the same code goes on.
    limit: usize,
}

/// Finds the code that appears more than once, in one file or in several.
///
/// The files are compared in the order given: sort them for a result that is always the same.
#[must_use]
pub fn find_duplicates(files: &[FileTokens], settings: &Settings) -> Vec<Duplicate> {
    let window = settings.min_tokens.max(1) as usize;
    let mut finder =
        Finder { files, min_lines: settings.min_lines, groups: Vec::new(), by_original: HashMap::default() };

    // Where each run of `window` tokens appears first.
    let mut first_places: HashMap<u64, Place> =
        HashMap::with_capacity_and_hasher(files.iter().map(|file| file.windows.len()).sum(), RandomState::default());

    for (file_index, file) in files.iter().enumerate() {
        let mut current: Option<Run> = None;
        // The last of the copies that follow each other, which the next one has to be as long as.
        let mut previous: Option<Run> = None;
        let mut next = 0;
        for (start, hash) in file.windows.iter().enumerate() {
            if start < next {
                continue;
            }

            if let Some(run) = &mut current {
                let (original_file, original_start) = run.original;
                // Code repeated in a row is several copies, not one that overlaps its original.
                let is_whole =
                    run.length == run.limit || original_file == file_index && original_start + run.length == run.start;
                if !is_whole
                    && file.continues(run.start + run.length, &files[original_file], original_start + run.length)
                {
                    run.length += 1;
                    continue;
                }

                finder.add(file_index, *run);
                previous = is_whole.then_some(*run);
                current = None;
                if let Some(run) = previous
                    && start < run.start + run.length
                {
                    next = run.start + run.length;
                    continue;
                }
            }

            let Some(&original) = first_places.get(hash) else {
                first_places.insert(*hash, (file_index, start));
                continue;
            };

            let overlaps = original.0 == file_index && original.1 + window > start;
            if !overlaps && file.matches(start, &files[original.0], original.1, window) {
                let limit = previous
                    .filter(|run| run.original == original && run.start + run.length == start)
                    .map_or(usize::MAX, |run| run.length);
                current = Some(Run { start, original, length: window, limit });
            }
        }

        if let Some(run) = current {
            finder.add(file_index, run);
        }
    }

    finder.groups.into_iter().map(|group| group.into_duplicate(files)).collect()
}

struct Finder<'files> {
    files: &'files [FileTokens],
    min_lines: u32,
    groups: Vec<Group>,
    /// The index of the group of an original, by its place and length.
    by_original: HashMap<(Place, usize), usize>,
}

impl Finder<'_> {
    fn add(&mut self, file: usize, run: Run) {
        if self.files[file].line_count(run.start, run.length) < self.min_lines {
            return;
        }

        let index = *self.by_original.entry((run.original, run.length)).or_insert_with(|| {
            self.groups.push(Group { places: vec![run.original], length: run.length });

            self.groups.len() - 1
        });
        self.groups[index].places.push((file, run.start));
    }
}

struct Group {
    places: Vec<Place>,
    length: usize,
}

impl Group {
    fn into_duplicate(self, files: &[FileTokens]) -> Duplicate {
        let (file, start) = self.places[0];
        let lines = files[file].line_count(start, self.length);
        let locations = self.places.iter().map(|(file, start)| files[*file].describe(*start, self.length)).collect();
        let copies = self
            .places
            .into_iter()
            .map(|(file, start)| {
                let (from, to) = files[file].offsets(start, self.length);

                Span::new(files[file].file.id, Position::new(from), Position::new(to))
            })
            .collect();

        Duplicate { copies, locations, lines, tokens: self.length }
    }
}

impl From<&Duplicate> for Issue {
    fn from(duplicate: &Duplicate) -> Self {
        let mut issue =
            Issue::error(format!("The same {} lines of code appear {} times", duplicate.lines, duplicate.copies.len()))
                .with_code(DUPLICATE_CODE)
                .with_note(format!("The copies have {} tokens in common.", duplicate.tokens))
                // Several reporting formats show only the primary annotation.
                .with_note(format!("The other copies are at {}.", duplicate.locations[1..].join(", ")))
                .with_help("Move the code to one place, such as a function or a method, and call it from the others.");

        for (index, copy) in duplicate.copies.iter().enumerate() {
            issue = issue.with_annotation(if index == 0 {
                Annotation::primary(*copy).with_message("This code is duplicated")
            } else {
                Annotation::secondary(*copy).with_message("It is copied here")
            });
        }

        issue
    }
}
