//! Duplicated code command implementation.
//!
//! This module implements the `mago duplicates` command, which finds code that a PHP
//! codebase holds more than once, as phpcpd does.
//!
//! The files are compared token by token, so comments and formatting make no difference.
//! Only the lexer is needed: no stubs are loaded and no code is parsed.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::ColorChoice;
use clap::Parser;

use mago_database::DatabaseReader;
use mago_database::file::FileType;

use crate::commands::args::baseline_reporting::BaselineReportingArgs;
use crate::commands::outcome::CommandOutcome;
use crate::commands::stdin_input;
use crate::config::Configuration;
use crate::error::Error;
use crate::utils::create_orchestrator;
use crate::utils::drop_in_background;

/// Command for finding duplicated code.
///
/// The `duplicates` command compares every file with all the others, and reports each piece
/// of code that appears more than once along with all of its copies.
#[derive(Parser, Debug, Default)]
#[command(name = "duplicates")]
pub struct DuplicatesCommand {
    /// Specific files or directories to compare instead of using configuration.
    ///
    /// When provided, these paths override the source configuration in mago.toml.
    /// They are compared with each other only: a copy that is outside of them is not found.
    #[arg()]
    pub path: Vec<PathBuf>,

    /// The fewest lines a duplicate spans.
    ///
    /// Overrides `min-lines` in the `[duplicates]` section of mago.toml.
    #[arg(long)]
    pub min_lines: Option<u32>,

    /// The fewest tokens a duplicate holds.
    ///
    /// Overrides `min-tokens` in the `[duplicates]` section of mago.toml.
    #[arg(long)]
    pub min_tokens: Option<u32>,

    /// Take code that differs only in the names of its variables for a duplicate.
    #[arg(long, default_value_t = false)]
    pub fuzzy: bool,

    /// Arguments related to reporting issues with baseline support.
    #[clap(flatten)]
    pub baseline_reporting: BaselineReportingArgs,
}

impl DuplicatesCommand {
    /// Finds the duplicated code and reports it.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] if the files cannot be loaded or the issues cannot be reported.
    pub fn execute(self, mut configuration: Configuration, color_choice: ColorChoice) -> Result<CommandOutcome, Error> {
        let settings = &mut configuration.duplicates.settings;
        settings.min_lines = self.min_lines.unwrap_or(settings.min_lines);
        settings.min_tokens = self.min_tokens.unwrap_or(settings.min_tokens);
        settings.fuzzy |= self.fuzzy;

        let editor_url = configuration.editor_url.take();
        let mut orchestrator = create_orchestrator(&configuration, color_choice, false, true, false);
        orchestrator.add_exclude_patterns(configuration.duplicates.excludes.iter());
        if !self.path.is_empty() {
            stdin_input::set_source_paths_from_paths(&mut orchestrator, &self.path);
        }

        let mut database = orchestrator.load_database(&configuration.source.workspace, false, None, None)?;
        if !database.files().any(|file| file.file_type == FileType::Host) {
            tracing::warn!("No files found to compare.");

            return Ok(ExitCode::SUCCESS.into());
        }

        let issues = orchestrator.get_duplicates_service(database.read_only()).run()?;
        let processor = self.baseline_reporting.get_processor(
            color_choice,
            configuration.duplicates.baseline.as_deref(),
            configuration.duplicates.baseline_variant,
            editor_url,
            configuration.duplicates.minimum_fail_level,
            !self.path.is_empty(),
        );

        let (exit_code, changed_file_ids) = processor.process_issues(&orchestrator, &mut database, issues)?;
        let outcome = CommandOutcome::with_changes(exit_code, &database, changed_file_ids)?;
        drop_in_background(database.into_static());

        Ok(outcome)
    }
}
