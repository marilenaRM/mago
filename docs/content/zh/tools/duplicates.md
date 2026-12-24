+++
title = "重复代码"
description = "查找项目中多次出现的代码。"
nav_order = 60
nav_section = "Tools"
nav_subsection = "Duplicated Code"
+++
# 重复代码

`mago duplicates` 查找 PHP 项目中多次出现的代码。它基于 Mago 的词法分析器,完成 phpcpd 的工作。

```sh
mago duplicates
```

每个文件都会与其他所有文件逐个 token 比较。注释和格式不影响结果。每段重复代码只报告一次,并列出它的所有副本,问题代码为 `duplicate-code`,级别为错误。

## 命令参考

```sh
Usage: mago duplicates [OPTIONS] [PATHS]...
```

| 参数或选项 | 说明 |
| :--- | :--- |
| `[PATHS]...` | 要比较的文件或目录。它们会替换 `mago.toml` 中的 `paths`,并且只在彼此之间比较:位于其他位置的副本不会被找到。 |
| `--min-lines <N>` | 重复代码的最少行数。覆盖 `min-lines`。 |
| `--min-tokens <N>` | 重复代码的最少 token 数。覆盖 `min-tokens`。 |
| `--fuzzy` | 将仅变量名不同的代码视为重复代码。 |
| `-h`, `--help` | 打印帮助并退出。 |

报告和基线选项见[报告与修复选项](/fundamentals/shared-reporting-options/)页面。此命令没有自动修复:`mago fix` 不会运行它。

## 配置参考

```toml
[duplicates]
min-lines = 5
min-tokens = 70
fuzzy = false
excludes = ["src/Generated/**"]
```

| 选项 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `min-lines` | 整数 | `5` | 重复代码的最少行数。 |
| `min-tokens` | 整数 | `70` | 重复代码的最少 token 数。 |
| `fuzzy` | 布尔值 | `false` | 将仅变量名不同的代码视为重复代码。 |
| `excludes` | 字符串列表 | `[]` | 除 `source.excludes` 之外还要排除的路径或 glob。 |
| `baseline` | 字符串 | 未设置 | [基线](/fundamentals/baseline/)文件的路径。 |
| `baseline-variant` | 字符串 | `"loose"` | 新生成基线的格式:`"loose"` 或 `"strict"`。 |
| `minimum-fail-level` | 字符串 | `"error"` | 导致非零退出码的最低严重级别。 |

## 与 phpcpd 的差异

阈值的含义和默认值相同,token 的计数方式也相同:单字符标点(如 `;` 或 `(`)不计数。结果略有不同:

- Mago 会比较这些标点,尽管不计数。phpcpd 看不出 `f($a, [$b])` 与 `f($a, $b)` 的区别。
- 同一段代码的所有副本都在一个问题中。phpcpd 可能将它们列为多个克隆。
- 连续出现的副本(例如表格中重复的行)不会相互重叠。

`@mago-ignore` 和 `@mago-expect` 注释对此命令无效。请使用基线或 `excludes`。
