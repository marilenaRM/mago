use mago_database::ReadDatabase;
use mago_duplicates::FileTokens;
use mago_duplicates::find_duplicates;
use mago_duplicates::settings::Settings;
use mago_reporting::Issue;
use mago_reporting::IssueCollection;
use mago_syntax::error::SyntaxError;
use mago_syntax::settings::LexerSettings;

use crate::error::OrchestratorError;
use crate::service::pipeline::StatelessParallelPipeline;
use crate::service::pipeline::StatelessReducer;

/// Service responsible for finding duplicated code.
#[derive(Debug)]
pub struct DuplicatesService {
    /// The read-only database containing the source files to compare.
    database: ReadDatabase,

    /// What counts as a duplicate.
    settings: Settings,

    /// The lexer settings to read the files with.
    lexer_settings: LexerSettings,

    /// Whether to display a progress bar while the files are read.
    use_progress_bars: bool,
}

impl DuplicatesService {
    /// Creates a new instance of the `DuplicatesService`.
    #[must_use]
    pub const fn new(
        database: ReadDatabase,
        settings: Settings,
        lexer_settings: LexerSettings,
        use_progress_bars: bool,
    ) -> Self {
        Self { database, settings, lexer_settings, use_progress_bars }
    }

    /// Reads the files in parallel, then compares them all with each other.
    ///
    /// # Errors
    ///
    /// Returns [`OrchestratorError`] when the pipeline fails.
    pub fn run(self) -> Result<IssueCollection, OrchestratorError> {
        const DUPLICATES_PROGRESS_PREFIX: &str = "👯 Comparing";

        StatelessParallelPipeline::new(
            DUPLICATES_PROGRESS_PREFIX,
            self.database,
            (self.settings, self.lexer_settings),
            Box::new(DuplicatesReducer { settings: self.settings }),
            self.use_progress_bars,
        )
        .run(|(settings, lexer_settings), _arena, file| Ok(FileTokens::read(file, lexer_settings, &settings)))
    }
}

/// The "reduce" step, which compares the files.
#[derive(Debug, Clone)]
struct DuplicatesReducer {
    settings: Settings,
}

impl StatelessReducer<(FileTokens, Option<SyntaxError>), IssueCollection> for DuplicatesReducer {
    fn reduce(&self, results: Vec<(FileTokens, Option<SyntaxError>)>) -> Result<IssueCollection, OrchestratorError> {
        let mut issues = IssueCollection::new();
        let mut files = Vec::with_capacity(results.len());
        for (file, error) in results {
            issues.extend(error.as_ref().map(Issue::from));
            files.push(file);
        }

        files.sort_unstable_by(|a, b| a.name().cmp(b.name()));
        issues.extend(find_duplicates(&files, &self.settings).iter().map(Issue::from));

        Ok(issues)
    }
}
