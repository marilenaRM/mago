use schemars::JsonSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, JsonSchema)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default, rename_all = "kebab-case", deny_unknown_fields))]
pub struct Settings {
    /// The fewest lines a duplicate spans. Defaults to `5`.
    pub min_lines: u32,

    /// The fewest tokens a duplicate holds. Defaults to `70`.
    ///
    /// Punctuation of one character, such as `;` or `(`, is compared but not counted.
    pub min_tokens: u32,

    /// Take code that differs only in the names of its variables for a duplicate.
    pub fuzzy: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { min_lines: 5, min_tokens: 70, fuzzy: false }
    }
}
