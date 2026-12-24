+++
title = "Code dupliqué"
description = "Trouver le code présent plusieurs fois dans un projet."
nav_order = 60
nav_section = "Tools"
nav_subsection = "Duplicated Code"
+++
# Code dupliqué

`mago duplicates` trouve le code présent plusieurs fois dans un projet PHP. Il fait le travail de phpcpd, avec le lexer de Mago.

```sh
mago duplicates
```

Chaque fichier est comparé à tous les autres, token par token. Les commentaires et la mise en forme ne comptent pas. Chaque morceau de code dupliqué est signalé une seule fois, avec toutes ses copies, par une erreur `duplicate-code`.

## Référence de la commande

```sh
Usage: mago duplicates [OPTIONS] [PATHS]...
```

| Argument ou option | Description |
| :--- | :--- |
| `[PATHS]...` | Fichiers ou dossiers à comparer. Ils remplacent les `paths` de `mago.toml` et ne sont comparés qu'entre eux : une copie située ailleurs n'est pas trouvée. |
| `--min-lines <N>` | Nombre minimal de lignes d'un doublon. Remplace `min-lines`. |
| `--min-tokens <N>` | Nombre minimal de tokens d'un doublon. Remplace `min-tokens`. |
| `--fuzzy` | Considère comme doublon un code qui ne diffère que par le nom de ses variables. |
| `-h`, `--help` | Affiche l'aide et quitte. |

Les options de rapport et de baseline sont décrites sur la page des [options de rapport et de correction](/fundamentals/shared-reporting-options/). Rien n'est corrigé automatiquement : `mago fix` ne lance pas cette commande.

## Référence de configuration

```toml
[duplicates]
min-lines = 5
min-tokens = 70
fuzzy = false
excludes = ["src/Generated/**"]
```

| Option | Type | Défaut | Description |
| :--- | :--- | :--- | :--- |
| `min-lines` | entier | `5` | Nombre minimal de lignes d'un doublon. |
| `min-tokens` | entier | `70` | Nombre minimal de tokens d'un doublon. |
| `fuzzy` | booléen | `false` | Considère comme doublon un code qui ne diffère que par le nom de ses variables. |
| `excludes` | liste de chaînes | `[]` | Chemins ou globs à écarter, en plus de `source.excludes`. |
| `baseline` | chaîne | non défini | Chemin d'un fichier de [baseline](/fundamentals/baseline/). |
| `baseline-variant` | chaîne | `"loose"` | Format des nouvelles baselines : `"loose"` ou `"strict"`. |
| `minimum-fail-level` | chaîne | `"error"` | Sévérité minimale qui donne un code de sortie non nul. |

## Différences avec phpcpd

Les seuils ont le même sens et les mêmes valeurs par défaut, et les tokens sont comptés de la même façon : la ponctuation d'un seul caractère, comme `;` ou `(`, ne compte pas. Les résultats diffèrent un peu :

- Mago compare cette ponctuation, même s'il ne la compte pas. phpcpd ne voit pas que `f($a, [$b])` et `f($a, $b)` diffèrent.
- Toutes les copies d'un même code sont dans un seul constat. phpcpd peut les donner en plusieurs clones.
- Les copies qui se suivent, comme les lignes répétées d'un tableau, ne se chevauchent jamais.

Les commentaires `@mago-ignore` et `@mago-expect` n'ont pas d'effet sur cette commande. Utilisez une baseline ou `excludes`.
