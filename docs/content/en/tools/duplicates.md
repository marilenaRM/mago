+++
title = "Duplicated code"
description = "Finding code that a project holds more than once."
nav_order = 60
nav_section = "Tools"
nav_subsection = "Duplicated Code"
+++
# Duplicated code

`mago duplicates` finds code that a PHP project holds more than once. It does the work of phpcpd, on Mago's lexer.

```sh
mago duplicates
```

Every file is compared with all the others, token by token. Comments and formatting make no difference. Each piece of duplicated code is reported once, with all of its copies, as a `duplicate-code` error.

## Command reference

```sh
Usage: mago duplicates [OPTIONS] [PATHS]...
```

| Argument or flag | Description |
| :--- | :--- |
| `[PATHS]...` | Files or directories to compare. They replace the `paths` from `mago.toml`, and are compared with each other only: a copy outside of them is not found. |
| `--min-lines <N>` | The fewest lines a duplicate spans. Overrides `min-lines`. |
| `--min-tokens <N>` | The fewest tokens a duplicate holds. Overrides `min-tokens`. |
| `--fuzzy` | Take code that differs only in the names of its variables for a duplicate. |
| `-h`, `--help` | Print help and exit. |

The flags for reporting and baselines are on the [reporting and fixing options](/fundamentals/shared-reporting-options/) page. There is nothing to fix automatically: `mago fix` does not run this command.

## Configuration reference

```toml
[duplicates]
min-lines = 5
min-tokens = 70
fuzzy = false
excludes = ["src/Generated/**"]
```

| Option | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `min-lines` | integer | `5` | The fewest lines a duplicate spans. |
| `min-tokens` | integer | `70` | The fewest tokens a duplicate holds. |
| `fuzzy` | boolean | `false` | Take code that differs only in the names of its variables for a duplicate. |
| `excludes` | string list | `[]` | Paths or globs to leave out, in addition to `source.excludes`. |
| `baseline` | string | unset | Path to a [baseline](/fundamentals/baseline/) file. |
| `baseline-variant` | string | `"loose"` | Format for newly generated baselines: `"loose"` or `"strict"`. |
| `minimum-fail-level` | string | `"error"` | Minimum severity that causes a non-zero exit. |

## Differences from phpcpd

The limits have the same meaning and the same defaults, and tokens are counted the same way: punctuation of one character, such as `;` or `(`, does not count. The results differ a little:

- Mago compares that punctuation, although it does not count it. phpcpd does not see that `f($a, [$b])` and `f($a, $b)` differ.
- All the copies of the same code are in one issue. phpcpd may list them as several clones.
- Copies that follow each other, such as the repeated rows of a table, never overlap.

`@mago-ignore` and `@mago-expect` comments have no effect on this command. Use a baseline or `excludes`.
