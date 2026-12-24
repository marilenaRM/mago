use std::hash::BuildHasher;
use std::hash::Hash;
use std::hash::Hasher;
use std::sync::Arc;

use foldhash::fast::FixedState;

use mago_database::file::File;
use mago_syntax::error::SyntaxError;
use mago_syntax::lexer::Lexer;
use mago_syntax::settings::LexerSettings;
use mago_syntax::token::TokenKind;
use mago_syntax_core::input::Input;

use crate::settings::Settings;

/// The base of the rolling hash: any large odd number will do.
const BASE: u64 = 0x9E37_79B9_7F4A_7C15;

/// A token that counts towards a duplicate's size.
#[derive(Debug, Clone, Copy)]
struct Token {
    /// The hash of the token alone.
    value: u64,
    /// The hash of the token and of the punctuation before it.
    value_after_punctuation: u64,
    start: u32,
    end: u32,
}

/// The tokens of a file, ready to be compared with those of other files.
#[derive(Debug, Clone)]
pub struct FileTokens {
    pub(crate) file: Arc<File>,
    tokens: Vec<Token>,
    /// The hash of each run of `min_tokens` tokens, by the position of its first token.
    pub(crate) windows: Vec<u64>,
}

impl FileTokens {
    /// Reads the tokens of a file, up to its first syntax error if it has one.
    #[must_use]
    pub fn read(file: Arc<File>, lexer_settings: LexerSettings, settings: &Settings) -> (Self, Option<SyntaxError>) {
        let hasher = FixedState::default();
        let mut tokens = Vec::with_capacity(file.contents.len() / 8);
        let mut punctuation = hasher.build_hasher();
        let mut error = None;

        let mut lexer = Lexer::new(Input::from_file(&file), lexer_settings);
        while let Some(result) = lexer.advance() {
            let token = match result {
                Ok(token) => token,
                Err(syntax_error) => {
                    error = Some(syntax_error);
                    break;
                }
            };

            if is_ignored(token.kind) {
                continue;
            }

            if let [byte] = token.value
                && byte.is_ascii_punctuation()
            {
                punctuation.write_u8(*byte);
                continue;
            }

            let mut value = hasher.build_hasher();
            token.kind.hash(&mut value);
            if !(settings.fuzzy && token.kind == TokenKind::Variable) {
                value.write(token.value);
            }

            let value = value.finish();
            punctuation.write_u64(value);
            tokens.push(Token {
                value,
                value_after_punctuation: punctuation.finish(),
                start: token.start.offset,
                end: token.start.offset + token.value.len() as u32,
            });
            punctuation = hasher.build_hasher();
        }

        let windows = hash_windows(&tokens, settings.min_tokens.max(1) as usize);

        (Self { file, tokens, windows }, error)
    }

    /// The name of the file.
    #[must_use]
    pub fn name(&self) -> &[u8] {
        &self.file.name
    }

    /// Whether the `length` tokens from `start` are those of `other` from `other_start`.
    ///
    /// The punctuation before the first token is not part of either run.
    pub(crate) fn matches(&self, start: usize, other: &Self, other_start: usize, length: usize) -> bool {
        self.tokens[start].value == other.tokens[other_start].value
            && (1..length).all(|index| self.continues(start + index, other, other_start + index))
    }

    /// Whether both files have a token at these positions, and the same one after the same punctuation.
    pub(crate) fn continues(&self, position: usize, other: &Self, other_position: usize) -> bool {
        match (self.tokens.get(position), other.tokens.get(other_position)) {
            (Some(token), Some(other)) => token.value_after_punctuation == other.value_after_punctuation,
            _ => false,
        }
    }

    /// The offsets at which a run of tokens starts and ends.
    pub(crate) fn offsets(&self, start: usize, length: usize) -> (u32, u32) {
        (self.tokens[start].start, self.tokens[start + length - 1].end)
    }

    /// The name of the file and the lines of a run of tokens, for people to read.
    pub(crate) fn describe(&self, start: usize, length: usize) -> String {
        let (start, end) = self.offsets(start, length);
        let name = String::from_utf8_lossy(&self.file.name);

        format!("{name}:{}-{}", self.file.line_number(start) + 1, self.file.line_number(end.saturating_sub(1)) + 1)
    }

    /// The number of lines a run of tokens spans.
    pub(crate) fn line_count(&self, start: usize, length: usize) -> u32 {
        let (start, end) = self.offsets(start, length);

        self.file.line_number(end.saturating_sub(1)) - self.file.line_number(start) + 1
    }
}

/// The tokens that have no part in the comparison: comments and spaces, text outside of PHP, and what `use` adds to a name.
const fn is_ignored(kind: TokenKind) -> bool {
    kind.is_trivia()
        || matches!(
            kind,
            TokenKind::InlineText
                | TokenKind::InlineShebang
                | TokenKind::OpenTag
                | TokenKind::EchoTag
                | TokenKind::ShortOpenTag
                | TokenKind::CloseTag
                | TokenKind::NamespaceSeparator
                | TokenKind::Use
        )
}

/// Hashes every run of `length` tokens. The hash of a run is made from that of the previous one,
/// so the work does not depend on `length`.
fn hash_windows(tokens: &[Token], length: usize) -> Vec<u64> {
    if tokens.len() < length {
        return Vec::new();
    }

    // The first token of a run is hashed without the punctuation before it, apart from the others.
    let rest = length - 1;
    let highest = (0..rest).fold(1u64, |power, _| power.wrapping_mul(BASE));
    let push = |hash: u64, token: &Token| hash.wrapping_mul(BASE).wrapping_add(token.value_after_punctuation);

    let mut windows = Vec::with_capacity(tokens.len() - rest);
    let mut hash = tokens[1..length].iter().fold(0, push);
    windows.push(hash ^ tokens[0].value.rotate_left(1));
    for start in 1..=tokens.len() - length {
        if rest > 0 {
            hash = push(hash, &tokens[start + rest])
                .wrapping_sub(tokens[start].value_after_punctuation.wrapping_mul(highest));
        }

        windows.push(hash ^ tokens[start].value.rotate_left(1));
    }

    windows
}
